//! Background worker lifecycle (IPC RX/reconnect + 2 ms feeder loop) and nonblocking `RunFrame`.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use slimevr_domain::{BONE_COUNT, Bone};

use crate::chaperone::{default_chaperone_path_from, default_openvrpaths_path, search_universes};
use crate::core::{CoreActions, DriverCore, DriverHost, DriverPose, FallbackHookSync};
use crate::fallback::{NativePoseSample, os_monotonic_ns};
use crate::ipc::{IpcReader, IpcWriter, candidate_socket_paths};
use crate::log::{DriverLogger, LOG_INFO, LOG_WARN};
use crate::math::{FullDriverPose, UniverseTranslation};

const RECONNECT_BACKOFF: Duration = Duration::from_millis(100);
const FEEDER_INTERVAL: Duration = Duration::from_millis(2);
const MAX_MAILBOX_SAMPLES: usize = 64;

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

    fn sleep_duration_or_stop(&self, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        let Ok(mut guard) = self.wake_lock.lock() else {
            return true;
        };
        loop {
            if self.stop.load(Ordering::Acquire) {
                return true;
            }
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return false;
            };
            if remaining.is_zero() {
                return false;
            }
            let Ok((next_guard, _)) = self.wake_cv.wait_timeout(guard, remaining) else {
                return true;
            };
            guard = next_guard;
        }
    }

    fn enqueue_outbound(&self, bundle: Vec<u8>) {
        if bundle.is_empty() {
            return;
        }
        if let Ok(mut queue) = self.outbound_queue.lock() {
            queue.push_back(bundle);
        }
        self.wake_all();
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
        }
    }

    /// Nonblocking main-thread `IServerTrackedDeviceProvider::RunFrame` hook.
    ///
    /// Performs zero socket I/O. Signals SteamVR readiness, drains pending `TrackedDeviceAdded`
    /// registrations, steps the controller fallback state machine, and submits controller poses
    /// outside all locks.
    pub fn run_frame(&self, hmd_ready: bool) {
        let drained_native = self
            .shared
            .fallback_mailbox
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();

        let (handshake_bundle, wants_candidates) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let handshake = if hmd_ready {
                core.on_steamvr_ready()
            } else {
                None
            };
            (handshake, hmd_ready && core.wants_fallback_hook())
        };

        let candidates = if wants_candidates {
            self.shared.host.get_controller_candidates()
        } else {
            Vec::new()
        };

        let pre_hook = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            if wants_candidates {
                core.update_controller_candidates(&candidates);
            }
            core.fallback_hook_sync()
        };

        let hook_status = self.shared.host.sync_fallback_hook(pre_hook);

        let now_ns = os_monotonic_ns();
        let (submissions, fb_actions, pending_adds, post_hook) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let (subs, acts) = core.step_fallback(now_ns, hook_status, &drained_native);
            // Drain pending adds AFTER stepping fallback so virtual hand suppression is
            // already in effect before any `TrackedDeviceAdded` call runs.
            let adds = core.take_pending_adds();
            let next_hook = core.fallback_hook_sync();
            (subs, acts, adds, next_hook)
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
                let (actions, became_ready) = {
                    let Ok(mut core) = shared.core.lock() else {
                        break;
                    };
                    let was_ready = core.is_handshake_accepted();
                    let actions = core.handle_server_bundle(&frame);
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

fn run_feeder_loop(shared: Arc<SharedState>) {
    let mut poses = Vec::with_capacity(crate::MAX_TRACKED_DEVICES);
    while !shared.stop.load(Ordering::Acquire) {
        let ready = shared
            .core
            .lock()
            .is_ok_and(|c| c.is_steamvr_ready() && c.is_handshake_accepted());
        if !ready {
            if shared.wait_or_stop(Duration::from_millis(25)) {
                break;
            }
            continue;
        }

        let tick_start = Instant::now();
        poses.clear();
        let universe_id = shared.host.get_raw_poses(&mut poses);

        if let Some(uid) = universe_id {
            let needs_lookup = shared
                .core
                .lock()
                .is_ok_and(|c| c.current_universe_id() != Some(uid));
            if needs_lookup {
                let (driver_json, driver_path) = shared.host.get_chaperone_sources();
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
                        core.clear_current_universe();
                    }
                }
            }
        }

        let now = Instant::now();
        // Query OpenVR metadata OUTSIDE the `core` mutex so host calls never nest under locks.
        let need_meta_indices = shared
            .core
            .lock()
            .map(|c| c.feeder_indices_needing_meta(&poses, now))
            .unwrap_or_default();
        let mut fetched_metas = HashMap::with_capacity(need_meta_indices.len());
        for idx in need_meta_indices {
            if let Some(meta) = shared.host.get_device_meta(idx) {
                fetched_metas.insert(idx, meta);
            }
        }

        let now_ns = os_monotonic_ns();
        let bundle = {
            let Ok(mut core) = shared.core.lock() else {
                break;
            };
            core.fallback_mut().observe_feeder_raw_poses(&poses);
            core.process_feeder_poses_at(&poses, now, now_ns, |idx| {
                fetched_metas.get(&idx).cloned()
            })
        };

        if !bundle.is_empty()
            && let Ok(guard) = shared.active_writer.lock()
            && let Some(writer) = guard.as_ref()
        {
            let _ = writer.send_bundle(&bundle);
        }

        let elapsed = tick_start.elapsed();
        if let Some(remaining) = FEEDER_INTERVAL.checked_sub(elapsed)
            && !remaining.is_zero()
            && shared.sleep_duration_or_stop(remaining)
        {
            break;
        }
    }
}
