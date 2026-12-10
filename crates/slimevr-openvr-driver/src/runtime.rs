//! Background worker lifecycle (IPC RX/reconnect + async feeder serializer) and nonblocking `RunFrame`.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use slimevr_domain::{BONE_COUNT, Bone};

use crate::chaperone::{default_chaperone_path_from, default_openvrpaths_path, search_universes};
use crate::core::{
    CoreActions, DriverCore, DriverHost, DriverPose, FallbackHookSync, FeederDeviceMeta,
    FeederPoseSample,
};
use crate::fallback::{NativePoseSample, os_monotonic_ns};
use crate::ipc::{IpcReader, IpcWriter, candidate_socket_paths};
use crate::log::{DriverLogger, LOG_INFO, LOG_WARN};
use crate::math::{FullDriverPose, UniverseTranslation};

const RECONNECT_BACKOFF: Duration = Duration::from_millis(100);
/// Minimum interval between main-thread `RunFrame` feeder pose snapshots (caps tight spin loops
/// at 250 Hz while capturing 1:1 on 72/80/90/120/144 Hz SteamVR frames without background OpenVR contention).
const MIN_MAIN_FEED_INTERVAL: Duration = Duration::from_millis(4);
/// Standby background poll interval used ONLY when `RunFrame` has not fired for >= 50 ms.
const STANDBY_FEED_INTERVAL: Duration = Duration::from_millis(50);
const MAX_MAILBOX_SAMPLES: usize = 64;

struct FeederSnapshot {
    poses: Vec<FeederPoseSample>,
    universe_id: Option<u64>,
    chaperone_sources: Option<(Option<String>, Option<PathBuf>)>,
    fetched_metas: HashMap<u32, FeederDeviceMeta>,
    captured_at: Instant,
    captured_ns: u64,
}

#[derive(Default)]
struct FeederInbox {
    pending: Option<FeederSnapshot>,
    recycled_poses: Vec<FeederPoseSample>,
    last_main_capture_at: Option<Instant>,
    in_flight_universe_probe: Option<(u64, Instant)>,
    wake_seq: u64,
}

struct PendingVirtualUpdates {
    poses: [Option<DriverPose>; BONE_COUNT],
    batteries: [Option<(f32, bool)>; BONE_COUNT],
    dirty: bool,
}

impl Default for PendingVirtualUpdates {
    fn default() -> Self {
        Self {
            poses: [None; BONE_COUNT],
            batteries: [None; BONE_COUNT],
            dirty: false,
        }
    }
}

struct SharedState {
    host: Arc<dyn DriverHost>,
    logger: DriverLogger,
    core: Mutex<DriverCore>,
    /// Coalesced virtual tracker pose & battery updates staged by background threads and flushed
    /// exclusively on `vrserver.exe`'s main `RunFrame` thread once per SteamVR frame.
    pending_virtual: Mutex<PendingVirtualUpdates>,
    /// Leaf lock exclusively for C++ hook -> `RunFrame` native pose handoff.
    /// Never acquired while holding `core`, and never calls back into OpenVR.
    fallback_mailbox: Mutex<Vec<NativePoseSample>>,
    mailbox_has_samples: AtomicBool,
    feeder_inbox: Mutex<FeederInbox>,
    feeder_cv: Condvar,
    native_seq: AtomicU64,
    stop: AtomicBool,
    wake_lock: Mutex<u64>,
    wake_cv: Condvar,
    active_writer: Mutex<Option<IpcWriter>>,
    outbound_queue: Mutex<VecDeque<Vec<u8>>>,
    socket_override: Option<PathBuf>,
    default_chap_path: Option<PathBuf>,
}

impl SharedState {
    fn log(&self, level: u8, message: &str) {
        self.logger.write_line(level, message);
        self.host.log(level, message);
    }

    fn wake_all(&self) {
        if let Ok(mut seq) = self.wake_lock.lock() {
            *seq = seq.wrapping_add(1);
            self.wake_cv.notify_all();
        }
        self.wake_feeder();
    }

    fn wake_feeder(&self) {
        if let Ok(mut inbox) = self.feeder_inbox.lock() {
            inbox.wake_seq = inbox.wake_seq.wrapping_add(1);
            self.feeder_cv.notify_one();
        }
    }

    fn wait_or_stop(&self, timeout: Duration) -> bool {
        let Ok(guard) = self.wake_lock.lock() else {
            return true;
        };
        if self.stop.load(Ordering::Acquire) {
            return true;
        }
        let _ = self.wake_cv.wait_timeout(guard, timeout);
        self.stop.load(Ordering::Acquire)
    }

    fn enqueue_outbound(&self, bundle: Vec<u8>) {
        if bundle.is_empty() {
            return;
        }
        if let Ok(mut queue) = self.outbound_queue.lock() {
            queue.push_back(bundle);
        }
        self.wake_feeder();
    }

    fn flush_outbound(&self, writer: &IpcWriter) -> Result<(), String> {
        loop {
            let next = self
                .outbound_queue
                .lock()
                .ok()
                .and_then(|mut q| q.pop_front());
            let Some(bundle) = next else {
                return Ok(());
            };
            writer.send_bundle(&bundle)?;
        }
    }

    fn stage_actions(&self, actions: CoreActions, writer: Option<&IpcWriter>) {
        for bundle in actions.outbound_bundles {
            if let Some(w) = writer {
                let _ = w.send_bundle(&bundle);
            } else {
                self.enqueue_outbound(bundle);
            }
        }
        if (!actions.pose_updates.is_empty() || !actions.battery_updates.is_empty())
            && let Ok(mut pending) = self.pending_virtual.lock()
        {
            for (bone, pose) in actions.pose_updates {
                pending.poses[bone.index()] = Some(pose);
                pending.dirty = true;
            }
            for (bone, pct, charging) in actions.battery_updates {
                pending.batteries[bone.index()] = Some((pct, charging));
                pending.dirty = true;
            }
        }
    }

    fn flush_pending_virtual_on_main_thread(&self) {
        let (poses, batteries) = {
            let Ok(mut pending) = self.pending_virtual.lock() else {
                return;
            };
            if !pending.dirty {
                return;
            }
            pending.dirty = false;
            (
                std::mem::replace(&mut pending.poses, [None; BONE_COUNT]),
                std::mem::replace(&mut pending.batteries, [None; BONE_COUNT]),
            )
        };
        for (idx, pose) in poses.into_iter().enumerate() {
            if let Some(pose) = pose {
                self.host.update_virtual_pose(Bone::ALL[idx], &pose);
            }
        }
        for (idx, bat) in batteries.into_iter().enumerate() {
            if let Some((pct, charging)) = bat {
                self.host
                    .update_virtual_battery(Bone::ALL[idx], pct, charging);
            }
        }
    }
}

/// Manages the OpenVR driver's background IPC and feeder threads.
pub struct DriverRuntime {
    shared: Arc<SharedState>,
    ipc_thread: Option<JoinHandle<()>>,
    feeder_thread: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for DriverRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DriverRuntime")
            .field("ipc_running", &self.ipc_thread.is_some())
            .field("feeder_running", &self.feeder_thread.is_some())
            .finish()
    }
}

impl DriverRuntime {
    /// Starts background IPC and feeder worker threads.
    #[must_use]
    pub fn start(host: Arc<dyn DriverHost>, socket_override: Option<PathBuf>) -> Self {
        let default_chap_path =
            default_openvrpaths_path().and_then(|p| default_chaperone_path_from(&p));
        let shared = Arc::new(SharedState {
            host,
            logger: DriverLogger::open_default(),
            core: Mutex::new(DriverCore::new()),
            pending_virtual: Mutex::new(PendingVirtualUpdates::default()),
            fallback_mailbox: Mutex::new(Vec::with_capacity(16)),
            mailbox_has_samples: AtomicBool::new(false),
            feeder_inbox: Mutex::new(FeederInbox {
                pending: None,
                recycled_poses: Vec::with_capacity(crate::MAX_TRACKED_DEVICES),
                last_main_capture_at: None,
                in_flight_universe_probe: None,
                wake_seq: 0,
            }),
            feeder_cv: Condvar::new(),
            native_seq: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            wake_lock: Mutex::new(0),
            wake_cv: Condvar::new(),
            active_writer: Mutex::new(None),
            outbound_queue: Mutex::new(VecDeque::new()),
            socket_override,
            default_chap_path,
        });

        shared.log(LOG_INFO, "slimevr-openvr-driver runtime starting");

        let ipc_shared = Arc::clone(&shared);
        let ipc_thread = thread::Builder::new()
            .name("slimevr-drv-rx".to_owned())
            .spawn(move || run_ipc_loop(ipc_shared))
            .ok();

        let feeder_shared = Arc::clone(&shared);
        let feeder_thread = thread::Builder::new()
            .name("slimevr-drv-feed".to_owned())
            .spawn(move || run_feeder_loop(feeder_shared))
            .ok();

        Self {
            shared,
            ipc_thread,
            feeder_thread,
        }
    }

    /// Enqueues a pre-hook native controller pose sample from the C++ hook callback.
    ///
    /// Acquires only the leaf `fallback_mailbox` mutex (never `core`, never OpenVR APIs).
    pub fn push_native_controller_pose(&self, device_index: u32, pose: FullDriverPose, rx_ns: u64) {
        let seq = self.shared.native_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let sample = NativePoseSample {
            device_index,
            seq,
            rx_ns,
            pose,
        };
        if let Ok(mut box_vec) = self.shared.fallback_mailbox.lock() {
            if box_vec.len() >= MAX_MAILBOX_SAMPLES {
                // Keep disconnects/invalid poses; drop oldest normal sample for this device if full.
                if let Some(pos) = box_vec
                    .iter()
                    .position(|s| s.device_index == device_index && s.pose.device_is_connected)
                {
                    box_vec.remove(pos);
                } else {
                    box_vec.remove(0);
                }
            }
            box_vec.push(sample);
            self.shared
                .mailbox_has_samples
                .store(true, Ordering::Release);
        }
    }

    /// Nonblocking main-thread `IServerTrackedDeviceProvider::RunFrame` hook.
    ///
    /// Performs zero socket I/O and zero FlatBuffer serialization. Signals SteamVR readiness,
    /// drains pending `TrackedDeviceAdded` registrations, flushes coalesced virtual tracker
    /// updates, steps the controller fallback state machine, and snapshots raw feeder poses on
    /// `vrserver.exe`'s main thread so background threads never hammer OpenVR APIs.
    pub fn run_frame(&self, hmd_ready: bool) {
        let drained_native = if self
            .shared
            .mailbox_has_samples
            .swap(false, Ordering::AcqRel)
        {
            self.shared
                .fallback_mailbox
                .lock()
                .map(|mut q| std::mem::take(&mut *q))
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let now = Instant::now();
        let (handshake_bundle, wants_candidates, fast_idle) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let handshake = if hmd_ready {
                core.on_steamvr_ready()
            } else {
                None
            };
            let wants_cand = hmd_ready && core.wants_fallback_hook();
            if !wants_cand && drained_native.is_empty() && core.fallback().has_idle_fast_path() {
                let adds = core.take_pending_adds();
                let feed_meta =
                    (core.is_steamvr_ready() && core.is_handshake_accepted()).then(|| {
                        (
                            core.known_or_throttled_universe_id(now),
                            core.feeder_eligible_meta_mask(now),
                        )
                    });
                (handshake, false, Some((adds, feed_meta)))
            } else {
                (handshake, wants_cand, None)
            }
        };

        if let Some((pending_adds, feed_meta)) = fast_idle {
            let _ = self
                .shared
                .host
                .sync_fallback_hook(FallbackHookSync::default());
            if let Some(bundle) = handshake_bundle {
                self.shared.enqueue_outbound(bundle);
            }
            for (bone, serial, role) in pending_adds {
                self.shared.host.add_virtual_tracker(bone, serial, role);
            }
            self.shared.flush_pending_virtual_on_main_thread();
            if let Some((known_uid, eligible_meta_mask)) = feed_meta {
                self.capture_main_thread_feeder_if_due(now, known_uid, eligible_meta_mask);
            }
            return;
        }

        let candidates = if wants_candidates {
            self.shared.host.get_controller_candidates()
        } else {
            Vec::new()
        };

        let now_ns = os_monotonic_ns();
        let pre_hook = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            if wants_candidates {
                core.update_controller_candidates_with_native(&candidates, &drained_native, now_ns);
            }
            core.fallback_hook_sync()
        };

        let hook_status = self.shared.host.sync_fallback_hook(pre_hook);

        let (submissions, fb_actions, pending_adds, post_hook, feed_meta) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let (subs, acts) = core.step_fallback(now_ns, hook_status, &drained_native);
            // Drain pending adds AFTER stepping fallback so virtual hand suppression is
            // already in effect before any `TrackedDeviceAdded` call runs.
            let adds = core.take_pending_adds();
            let next_hook = core.fallback_hook_sync();
            let feed = (core.is_steamvr_ready() && core.is_handshake_accepted()).then(|| {
                (
                    core.known_or_throttled_universe_id(now),
                    core.feeder_eligible_meta_mask(now),
                )
            });
            (subs, acts, adds, next_hook, feed)
        };

        if let Some(bundle) = handshake_bundle {
            self.shared.enqueue_outbound(bundle);
        }
        self.shared.stage_actions(fb_actions, None);

        for (bone, serial, role) in pending_adds {
            self.shared.host.add_virtual_tracker(bone, serial, role);
        }
        self.shared.flush_pending_virtual_on_main_thread();

        // Phase 1 handoff serialization: engage suppression (and drain in-flight native forwards)
        // for any side ENTERING override/recovery BEFORE submitting the first synthetic pose,
        // while keeping suppression closed for sides EXITING override until their handback finishes.
        let entry_hook = FallbackHookSync {
            arm_hook: pre_hook.arm_hook || post_hook.arm_hook,
            managed_indices: [
                post_hook.managed_indices[0].or(pre_hook.managed_indices[0]),
                post_hook.managed_indices[1].or(pre_hook.managed_indices[1]),
            ],
            suppress_native: [
                pre_hook.suppress_native[0] || post_hook.suppress_native[0],
                pre_hook.suppress_native[1] || post_hook.suppress_native[1],
            ],
            intercept_loss: post_hook.intercept_loss,
        };
        if entry_hook != pre_hook {
            let _ = self.shared.host.sync_fallback_hook(entry_hook);
        }

        for sub in submissions {
            self.shared
                .host
                .submit_controller_pose(sub.device_index, &sub.pose);
        }

        // Phase 2 handoff serialization: AFTER final handback poses have been submitted,
        // reopen native forwarding (or disarm hook) to match `post_hook`.
        if post_hook != entry_hook {
            let _ = self.shared.host.sync_fallback_hook(post_hook);
        }

        if let Some((known_uid, eligible_meta_mask)) = feed_meta {
            self.capture_main_thread_feeder_if_due(now, known_uid, eligible_meta_mask);
        }
    }

    fn capture_main_thread_feeder_if_due(
        &self,
        now: Instant,
        known_uid: Option<u64>,
        eligible_meta_mask: u64,
    ) {
        let (mut poses, in_flight_uid, mut carry_chap) = {
            let Ok(mut inbox) = self.shared.feeder_inbox.lock() else {
                return;
            };
            if inbox
                .last_main_capture_at
                .is_some_and(|prev| now.saturating_duration_since(prev) < MIN_MAIN_FEED_INTERVAL)
            {
                return;
            }
            inbox.last_main_capture_at = Some(now);
            let in_flight_uid = inbox.in_flight_universe_probe.and_then(|(uid, at)| {
                (now.saturating_duration_since(at) < Duration::from_millis(250)).then_some(uid)
            });
            let (mut buf, prev_chap) = if let Some(prev) = inbox.pending.take() {
                (prev.poses, prev.universe_id.zip(prev.chaperone_sources))
            } else {
                (std::mem::take(&mut inbox.recycled_poses), None)
            };
            buf.clear();
            (buf, in_flight_uid, prev_chap)
        };

        let mut snap = capture_feeder_snapshot(
            self.shared.host.as_ref(),
            &mut poses,
            now,
            known_uid,
            in_flight_uid,
            eligible_meta_mask,
        );
        if snap.chaperone_sources.is_none()
            && let Some((prev_uid, sources)) = carry_chap.take()
            && snap.universe_id == Some(prev_uid)
        {
            snap.chaperone_sources = Some(sources);
        }

        if let Ok(mut inbox) = self.shared.feeder_inbox.lock() {
            if let (Some(uid), true) = (snap.universe_id, snap.chaperone_sources.is_some()) {
                inbox.in_flight_universe_probe = Some((uid, now));
            }
            inbox.pending = Some(snap);
            inbox.wake_seq = inbox.wake_seq.wrapping_add(1);
            self.shared.feeder_cv.notify_one();
        }
    }

    /// Invoked from `ITrackedDeviceServerDriver::Activate`; replays staged pose & battery.
    pub fn on_device_activated(&self, bone: Bone) {
        let (pose, battery) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            core.on_device_activated(bone)
        };
        if let Ok(mut pending) = self.shared.pending_virtual.lock() {
            pending.poses[bone.index()] = None;
            pending.batteries[bone.index()] = None;
        }
        if let Some(pose) = pose {
            self.shared.host.update_virtual_pose(bone, &pose);
        }
        if let Some((pct, charging)) = battery {
            self.shared.host.update_virtual_battery(bone, pct, charging);
        }
    }

    /// Invoked from `ITrackedDeviceServerDriver::Deactivate`.
    pub fn on_device_deactivated(&self, bone: Bone) {
        if let Ok(mut core) = self.shared.core.lock() {
            core.on_device_deactivated(bone);
        }
    }

    /// Returns the latest staged pose for `bone`.
    #[must_use]
    pub fn get_staged_pose(&self, bone: Bone) -> DriverPose {
        self.shared
            .core
            .lock()
            .map(|c| c.staged_pose(bone))
            .unwrap_or_default()
    }

    /// Stops all worker threads, shuts down the active socket, and joins before returning.
    pub fn cleanup(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        if let Ok(guard) = self.shared.active_writer.lock()
            && let Some(writer) = guard.as_ref()
        {
            writer.shutdown();
        }
        self.shared.wake_all();

        if let Some(handle) = self.feeder_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.ipc_thread.take() {
            let _ = handle.join();
        }
        self.shared
            .log(LOG_INFO, "slimevr-openvr-driver runtime stopped");
    }
}

impl Drop for DriverRuntime {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn connect_any(override_path: Option<&PathBuf>) -> Option<(IpcReader, IpcWriter, PathBuf)> {
    if let Some(path) = override_path {
        return IpcReader::connect(path)
            .ok()
            .map(|(r, w)| (r, w, path.clone()));
    }
    for path in candidate_socket_paths() {
        if let Ok((r, w)) = IpcReader::connect(&path) {
            return Some((r, w, path));
        }
    }
    None
}

fn run_ipc_loop(shared: Arc<SharedState>) {
    while !shared.stop.load(Ordering::Acquire) {
        let Some((mut reader, writer, connected_path)) =
            connect_any(shared.socket_override.as_ref())
        else {
            if shared.wait_or_stop(RECONNECT_BACKOFF) {
                break;
            }
            continue;
        };

        shared.log(
            LOG_INFO,
            &format!("connected to SlimeVRRpc at {}", connected_path.display()),
        );
        if let Ok(mut guard) = shared.active_writer.lock() {
            *guard = Some(writer.clone());
        }
        shared.wake_all();

        while !shared.stop.load(Ordering::Acquire) {
            if let Err(err) = shared.flush_outbound(&writer) {
                shared.log(LOG_WARN, &format!("IPC outbound flush error: {err}"));
                break;
            }

            let mut received_frames: Vec<Vec<u8>> = Vec::new();
            match reader.poll_frames(|frame| received_frames.push(frame.to_vec())) {
                Ok(true) => {}
                Ok(false) => {
                    shared.log(LOG_INFO, "SlimeVRRpc closed by server");
                    break;
                }
                Err(err) => {
                    if !shared.stop.load(Ordering::Acquire) {
                        shared.log(LOG_WARN, &format!("IPC read error: {err}"));
                    }
                    break;
                }
            }

            for frame in received_frames {
                // Decode incoming FlatBuffer outside `core.lock()` so `RunFrame` never blocks on parsing.
                let decoded = DriverCore::decode_server_bundle(&frame);
                let (actions, became_ready) = {
                    let Ok(mut core) = shared.core.lock() else {
                        break;
                    };
                    let was_ready = core.is_handshake_accepted();
                    let actions = core.apply_decoded_server_bundle(decoded);
                    let now_ready = core.is_handshake_accepted();
                    (actions, !was_ready && now_ready)
                };
                shared.stage_actions(actions, Some(&writer));
                if became_ready {
                    shared.wake_all();
                }
            }
        }

        writer.shutdown();
        if let Ok(mut guard) = shared.active_writer.lock() {
            *guard = None;
        }
        if let Ok(mut q) = shared.outbound_queue.lock() {
            q.clear();
        }
        if let Ok(mut inbox) = shared.feeder_inbox.lock() {
            inbox.in_flight_universe_probe = None;
            if let Some(mut stale) = inbox.pending.take() {
                stale.poses.clear();
                inbox.recycled_poses = stale.poses;
            }
        }
        let keep_output = connected_path.with_extension("keep_output").exists();
        if keep_output {
            shared.log(
                LOG_INFO,
                "keeping SteamVR virtual tracker poses across server disconnect",
            );
        }
        let disconnect_actions = shared
            .core
            .lock()
            .map(|mut core| core.on_disconnected_with_hold(keep_output))
            .unwrap_or_default();
        shared.stage_actions(disconnect_actions, None);

        if shared.wait_or_stop(RECONNECT_BACKOFF) {
            break;
        }
    }
}

fn capture_feeder_snapshot(
    host: &dyn DriverHost,
    poses_buf: &mut Vec<FeederPoseSample>,
    now: Instant,
    known_uid: Option<u64>,
    in_flight_uid: Option<u64>,
    eligible_meta_mask: u64,
) -> FeederSnapshot {
    poses_buf.clear();
    let universe_id = host.get_raw_poses(poses_buf);
    let chaperone_sources = universe_id
        .filter(|&uid| Some(uid) != known_uid && Some(uid) != in_flight_uid)
        .map(|_| host.get_chaperone_sources());
    let mut fetched_metas = HashMap::new();
    if eligible_meta_mask != 0 {
        for sample in poses_buf.iter() {
            if sample.device_is_connected
                && sample.device_index < 64
                && (eligible_meta_mask & (1u64 << sample.device_index)) != 0
                && let Some(meta) = host.get_device_meta(sample.device_index)
            {
                fetched_metas.insert(sample.device_index, meta);
            }
        }
    }
    FeederSnapshot {
        poses: std::mem::take(poses_buf),
        universe_id,
        chaperone_sources,
        fetched_metas,
        captured_at: now,
        captured_ns: os_monotonic_ns(),
    }
}

fn process_feeder_snapshot(shared: &SharedState, mut snap: FeederSnapshot) {
    if let Some(uid) = snap.universe_id {
        let needs_lookup = shared
            .core
            .lock()
            .is_ok_and(|c| c.needs_universe_lookup(uid, snap.captured_at));
        if needs_lookup {
            let (driver_json, driver_path) = snap
                .chaperone_sources
                .take()
                .unwrap_or_else(|| shared.host.get_chaperone_sources());
            let found = search_universes(
                uid,
                driver_json.as_deref(),
                driver_path.as_deref(),
                shared.default_chap_path.as_deref(),
            );
            if let Ok(mut core) = shared.core.lock() {
                if let Some(uni) = found {
                    core.set_current_universe(uid, uni);
                } else if uid == 0 {
                    core.set_current_universe(0, UniverseTranslation::default());
                } else {
                    core.record_unresolved_universe(uid, snap.captured_at);
                }
            }
            if let Ok(mut inbox) = shared.feeder_inbox.lock()
                && inbox
                    .in_flight_universe_probe
                    .is_some_and(|(probed_uid, _)| probed_uid == uid)
            {
                inbox.in_flight_universe_probe = None;
            }
        }
    }

    let prepared = {
        let Ok(mut core) = shared.core.lock() else {
            return;
        };
        if core.fallback().is_fallback_enabled() {
            core.fallback_mut().observe_feeder_raw_poses(&snap.poses);
        }
        core.prepare_feeder_batch_at(&snap.poses, snap.captured_at, snap.captured_ns, |idx| {
            snap.fetched_metas.remove(&idx)
        })
    };

    // Recycle `poses` capacity back to `feeder_inbox` for the next `RunFrame` snapshot.
    snap.poses.clear();
    if let Ok(mut inbox) = shared.feeder_inbox.lock()
        && inbox.recycled_poses.capacity() < snap.poses.capacity()
    {
        inbox.recycled_poses = snap.poses;
    }

    // Encode FlatBuffer outside `core.lock()` and send over IPC.
    let bundle = prepared.encode();
    if !bundle.is_empty() {
        let active = shared.active_writer.lock().ok().and_then(|g| g.clone());
        if let Some(writer) = active {
            let _ = writer.send_bundle(&bundle);
        }
    }
}

fn run_feeder_loop(shared: Arc<SharedState>) {
    let mut standby_poses = Vec::with_capacity(crate::MAX_TRACKED_DEVICES);
    while !shared.stop.load(Ordering::Acquire) {
        // Immediately drain any outbound control bundles (`HandshakeRequest`, `FallbackStatusUpdate`)
        // without waiting on `IpcReader`'s 50 ms `SO_RCVTIMEO`.
        let active_writer = shared.active_writer.lock().ok().and_then(|g| g.clone());
        if let Some(writer) = active_writer.as_ref() {
            let _ = shared.flush_outbound(writer);
        }

        let (maybe_snap, main_stalled) = {
            let Ok(mut inbox) = shared.feeder_inbox.lock() else {
                break;
            };
            if inbox.pending.is_none() && !shared.stop.load(Ordering::Acquire) {
                let Ok((next_inbox, _)) =
                    shared.feeder_cv.wait_timeout(inbox, STANDBY_FEED_INTERVAL)
                else {
                    break;
                };
                inbox = next_inbox;
            }
            if shared.stop.load(Ordering::Acquire) {
                break;
            }
            let snap = inbox.pending.take();
            let stalled = snap.is_none()
                && inbox.last_main_capture_at.is_none_or(|prev| {
                    Instant::now().saturating_duration_since(prev) >= STANDBY_FEED_INTERVAL
                });
            (snap, stalled)
        };

        // Re-check outbound queue right after wakeup in case `enqueue_outbound` woke us.
        let active_writer = shared.active_writer.lock().ok().and_then(|g| g.clone());
        if let Some(writer) = active_writer.as_ref() {
            let _ = shared.flush_outbound(writer);
        }

        if let Some(snap) = maybe_snap {
            process_feeder_snapshot(&shared, snap);
        } else if main_stalled {
            let now = Instant::now();
            let standby_meta = shared.core.lock().ok().and_then(|c| {
                (c.is_steamvr_ready() && c.is_handshake_accepted()).then(|| {
                    (
                        c.known_or_throttled_universe_id(now),
                        c.feeder_eligible_meta_mask(now),
                    )
                })
            });
            if let Some((known_uid, eligible_meta_mask)) = standby_meta {
                let snap = capture_feeder_snapshot(
                    shared.host.as_ref(),
                    &mut standby_poses,
                    now,
                    known_uid,
                    None,
                    eligible_meta_mask,
                );
                standby_poses = Vec::with_capacity(crate::MAX_TRACKED_DEVICES);
                process_feeder_snapshot(&shared, snap);
            }
        }
    }
}
