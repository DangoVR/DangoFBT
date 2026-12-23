//! IPC and SteamVR pose workers, plus the nonblocking `RunFrame` hook.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_domain::{BONE_COUNT, Bone};
use dangofbt_protocol::solarxr::{self, DecodedDriverMessage, DriverIncoming, DriverRequest};
use openvr_chaperone::{
    StandingOrigin, default_chaperone_path_from, default_openvrpaths_path, search_universes,
};

use crate::capture::ObservationRecorder;
use crate::core::{
    CoreActions, DriverCore, DriverHost, DriverPose, FallbackHookSync, FeederPoseSample,
};
use crate::fallback::{ControllerPoseSubmission, NativePoseSample, os_monotonic_ns};
use crate::ipc::{ConnectedEndpoint, IpcWriter, connect_any};
use crate::log::{DriverLogger, LOG_INFO, LOG_WARN};
use crate::math::{FullDriverPose, UniverseTranslation};

const RECONNECT_BACKOFF: Duration = Duration::from_millis(100);
const FEED_INTERVAL: Duration = Duration::from_millis(2);
const MAX_MAILBOX_SAMPLES: usize = 64;

impl From<StandingOrigin> for UniverseTranslation {
    fn from(origin: StandingOrigin) -> Self {
        Self {
            translation: origin.translation,
            yaw: origin.yaw,
        }
    }
}

struct PendingVirtualBatteries {
    batteries: [Option<(f32, bool)>; BONE_COUNT],
    dirty: bool,
}

impl Default for PendingVirtualBatteries {
    fn default() -> Self {
        Self {
            batteries: [None; BONE_COUNT],
            dirty: false,
        }
    }
}

struct SharedState {
    host: Arc<dyn DriverHost>,
    logger: DriverLogger,
    core: Mutex<DriverCore>,
    /// Coalesced battery updates are written on the main `RunFrame` thread.
    pending_batteries: Mutex<PendingVirtualBatteries>,
    /// Leaf lock exclusively for C++ hook -> `RunFrame` native pose handoff.
    /// Never acquired while holding `core`, and never calls back into OpenVR.
    fallback_mailbox: Mutex<Vec<NativePoseSample>>,
    mailbox_has_samples: AtomicBool,
    native_seq: AtomicU64,
    recorder: Option<ObservationRecorder>,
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

    fn apply_local_actions(&self, actions: &CoreActions) {
        for &(bone, ref pose) in &actions.pose_updates {
            self.host.update_virtual_pose(bone, pose);
        }
        if !actions.battery_updates.is_empty()
            && let Ok(mut pending) = self.pending_batteries.lock()
        {
            for &(bone, pct, charging) in &actions.battery_updates {
                pending.batteries[bone.index()] = Some((pct, charging));
                pending.dirty = true;
            }
        }
    }

    fn dispatch_actions(&self, actions: CoreActions) {
        self.apply_local_actions(&actions);
        for bundle in actions.outbound_bundles {
            self.enqueue_outbound(bundle);
        }
    }

    fn dispatch_actions_with_writer(
        &self,
        actions: CoreActions,
        writer: &IpcWriter,
    ) -> Result<(), String> {
        self.apply_local_actions(&actions);
        for bundle in actions.outbound_bundles {
            if let Err(err) = writer.send_bundle(&bundle) {
                self.log(LOG_WARN, &format!("IPC outbound send error: {err}"));
                writer.shutdown();
                return Err(err);
            }
        }
        Ok(())
    }

    fn flush_hands(
        &self,
        controllers: [Option<u32>; 2],
        now: Instant,
        hook: FallbackHookSync,
        submissions: &mut [ControllerPoseSubmission],
    ) {
        let (updates, configured, previous) = {
            let Ok(mut core) = self.core.lock() else {
                return;
            };
            let fallback = core.fallback().is_fallback_enabled();
            let updates = std::array::from_fn::<_, 2, _>(|side| {
                let hand = &mut core.hands[side];
                let update = hand.take_update(controllers[side], fallback, now);
                // A full-chain override can keep a sleeping controller connected.
                if controllers[side].is_none()
                    && hand.connected()
                    && hook.suppress_native[side]
                    && let Some(sub) = submissions
                        .iter_mut()
                        .find(|sub| Some(sub.device_index) == hook.managed_indices[side])
                {
                    sub.pose.device_is_connected = false;
                    sub.pose.pose_is_valid = false;
                }
                update
            });
            let configured = core.native_hand_config;
            if configured == Some(0) {
                core.native_hand_config = None;
            }
            (updates, configured, core.native_hand_missing)
        };
        if let Some(sides) = configured {
            let missing = self.host.sync_native_hands(sides, controllers);
            if previous.is_some_and(|mask| mask != missing)
                && let Ok(mut core) = self.core.lock()
                && core.native_hand_missing == previous
            {
                core.native_hand_missing = Some(missing);
                drop(core);
                self.enqueue_outbound(solarxr::encode_driver_requests(&[DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::NativeHandStatus { missing },
                }]));
            }
        }
        // Retire the old device before publishing its replacement in either direction.
        for sub in submissions.iter().filter(|s| !s.pose.device_is_connected) {
            self.host
                .submit_controller_pose(sub.device_index, &sub.pose);
        }
        for (side, update) in updates.iter().enumerate() {
            if let Some(frame) = update {
                self.host.update_skeletal_hand(side, frame.as_ref());
            }
        }
    }

    fn flush_pending_batteries_on_main_thread(&self) {
        let batteries = {
            let Ok(mut pending) = self.pending_batteries.lock() else {
                return;
            };
            if !pending.dirty {
                return;
            }
            pending.dirty = false;
            std::mem::replace(&mut pending.batteries, [None; BONE_COUNT])
        };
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
        Self::start_inner(host, socket_override, ObservationRecorder::from_env())
    }

    #[must_use]
    pub fn start_with_capture(host: Arc<dyn DriverHost>, capture_path: Option<PathBuf>) -> Self {
        Self::start_inner(
            host,
            None,
            capture_path.and_then(|path| ObservationRecorder::open(path).ok()),
        )
    }

    fn start_inner(
        host: Arc<dyn DriverHost>,
        socket_override: Option<PathBuf>,
        recorder: Option<ObservationRecorder>,
    ) -> Self {
        let mut core = DriverCore::new();
        core.set_observation_capture(recorder.is_some());
        let default_chap_path =
            default_openvrpaths_path().and_then(|p| default_chaperone_path_from(&p));
        let shared = Arc::new(SharedState {
            host,
            logger: DriverLogger::open_default(),
            core: Mutex::new(core),
            recorder,
            pending_batteries: Mutex::new(PendingVirtualBatteries::default()),
            fallback_mailbox: Mutex::new(Vec::with_capacity(16)),
            mailbox_has_samples: AtomicBool::new(false),
            native_seq: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            wake_lock: Mutex::new(0),
            wake_cv: Condvar::new(),
            active_writer: Mutex::new(None),
            outbound_queue: Mutex::new(VecDeque::new()),
            socket_override,
            default_chap_path,
        });

        shared.log(LOG_INFO, "dangofbt-openvr-driver runtime starting");

        let ipc_shared = Arc::clone(&shared);
        let ipc_thread = thread::Builder::new()
            .name("dangofbt-drv-rx".to_owned())
            .spawn(move || run_ipc_loop(ipc_shared))
            .ok();

        let feeder_shared = Arc::clone(&shared);
        let feeder_thread = thread::Builder::new()
            .name("dangofbt-drv-feed".to_owned())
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
        self.push_native_controller_pose_tagged(device_index, pose, rx_ns, false);
    }

    pub fn push_native_controller_pose_tagged(
        &self,
        device_index: u32,
        pose: FullDriverPose,
        rx_ns: u64,
        is_deactivation_synthetic: bool,
    ) {
        let seq = self.shared.native_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let sample = NativePoseSample {
            device_index,
            seq,
            rx_ns,
            pose,
        };
        if let Ok(mut box_vec) = self.shared.fallback_mailbox.lock() {
            let full = box_vec.len() >= MAX_MAILBOX_SAMPLES;
            if let Some(recorder) = &self.shared.recorder {
                recorder.record_native_callback(sample, is_deactivation_synthetic, full);
            }
            if full {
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
    /// Signals SteamVR readiness, registers devices, writes batteries and steps controller
    /// fallback. Pose sampling and socket I/O run on the workers.
    pub fn run_frame(&self, hmd_ready: bool) {
        self.run_frame_with_clock(hmd_ready, os_monotonic_ns);
    }

    fn run_frame_with_clock(&self, hmd_ready: bool, clock: impl FnOnce() -> u64) {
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

        let (handshake_bundle, wants_candidates, hands_pending, scan_hands, fast_idle) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let handshake = if hmd_ready {
                core.on_steamvr_ready()
            } else {
                None
            };
            let wants_cand = hmd_ready && core.wants_fallback_hook();
            let adds =
                (!wants_cand && drained_native.is_empty() && core.fallback().has_idle_fast_path())
                    .then(|| (core.pending_models.take(), core.take_pending_adds()));
            let scan_hands = core.native_hand_config.is_some_and(|sides| sides != 0)
                || core.hands.iter().any(|hand| hand.needs_frame());
            (
                handshake,
                wants_cand,
                scan_hands || core.native_hand_config == Some(0),
                scan_hands,
                adds,
            )
        };

        let candidates = if wants_candidates || scan_hands {
            self.shared.host.get_controller_candidates()
        } else {
            Vec::new()
        };
        let mut controllers = (hands_pending && !wants_candidates).then(|| {
            std::array::from_fn(|side| {
                candidates
                    .iter()
                    .find(|c| c.side == side && c.connected)
                    .map(|c| c.device_index)
            })
        });

        if let Some((models, pending_adds)) = fast_idle {
            if let Some(controllers) = controllers {
                self.shared.flush_hands(
                    controllers,
                    Instant::now(),
                    FallbackHookSync::default(),
                    &mut [],
                );
            }
            if let Some(models) = models {
                self.shared.host.update_tracker_models(models);
            }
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
            self.shared.flush_pending_batteries_on_main_thread();
            return;
        }

        let now_ns = clock();
        let pre_hook = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            if wants_candidates {
                core.update_controller_candidates_with_native(&candidates, &drained_native, now_ns);
                if hands_pending {
                    controllers = Some(core.fallback().connected_controller_indices());
                }
                if let Some(recorder) = &self.shared.recorder {
                    core.capture_bindings.update(recorder, now_ns, candidates);
                }
            }
            core.fallback_hook_sync()
        };

        let hook_status = self.shared.host.sync_fallback_hook(pre_hook);

        let (mut submissions, fb_actions, models, pending_adds, post_hook) = {
            let Ok(mut core) = self.shared.core.lock() else {
                return;
            };
            let (subs, acts) = core.step_fallback(now_ns, hook_status, &drained_native);
            // Drain pending adds AFTER stepping fallback so virtual hand suppression is
            // already in effect before any `TrackedDeviceAdded` call runs.
            let adds = core.take_pending_adds();
            let next_hook = core.fallback_hook_sync();
            (subs, acts, core.pending_models.take(), adds, next_hook)
        };

        if let Some(bundle) = handshake_bundle {
            self.shared.enqueue_outbound(bundle);
        }
        self.shared.dispatch_actions(fb_actions);
        if let Some(models) = models {
            self.shared.host.update_tracker_models(models);
        }

        for (bone, serial, role) in pending_adds {
            self.shared.host.add_virtual_tracker(bone, serial, role);
        }
        self.shared.flush_pending_batteries_on_main_thread();

        // Phase 1 handoff serialization: engage suppression (and drain in-flight native forwards)
        // for any side ENTERING override/recovery BEFORE submitting the first synthetic pose,
        // while keeping suppression closed for sides EXITING override (including same-side
        // controller replacement) until their handback finishes.
        let entry_managed = |side: usize| {
            if pre_hook.suppress_native[side] {
                pre_hook.managed_indices[side].or(post_hook.managed_indices[side])
            } else {
                post_hook.managed_indices[side].or(pre_hook.managed_indices[side])
            }
        };
        let entry_hook = FallbackHookSync {
            arm_hook: pre_hook.arm_hook || post_hook.arm_hook,
            managed_indices: [entry_managed(0), entry_managed(1)],
            suppress_native: [
                pre_hook.suppress_native[0] || post_hook.suppress_native[0],
                pre_hook.suppress_native[1] || post_hook.suppress_native[1],
            ],
            intercept_loss: post_hook.intercept_loss,
        };
        if entry_hook != pre_hook {
            let _ = self.shared.host.sync_fallback_hook(entry_hook);
        }

        if let Some(controllers) = controllers {
            self.shared
                .flush_hands(controllers, Instant::now(), post_hook, &mut submissions);
        }
        for sub in submissions {
            if controllers.is_none() || sub.pose.device_is_connected {
                self.shared
                    .host
                    .submit_controller_pose(sub.device_index, &sub.pose);
            }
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
        if let Ok(mut pending) = self.shared.pending_batteries.lock() {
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
        self.shutdown();
    }

    pub fn shutdown(&mut self) {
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
        if let Ok(mut core) = self.shared.core.lock() {
            for hand in &mut core.hands {
                hand.withdraw();
            }
        }
        self.shared.flush_hands(
            [None; 2],
            Instant::now(),
            FallbackHookSync::default(),
            &mut [],
        );
        if let Some(shared) = Arc::get_mut(&mut self.shared)
            && let Some(mut recorder) = shared.recorder.take()
            && let Err(err) = recorder.shutdown()
        {
            shared.log(LOG_WARN, &format!("capture flush error: {err}"));
        }
        self.shared
            .log(LOG_INFO, "dangofbt-openvr-driver runtime stopped");
    }
}

impl Drop for DriverRuntime {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn run_ipc_loop(shared: Arc<SharedState>) {
    while !shared.stop.load(Ordering::Acquire) {
        let Some((mut reader, writer, connected_endpoint)) =
            connect_any(shared.socket_override.as_deref())
        else {
            if shared.wait_or_stop(RECONNECT_BACKOFF) {
                break;
            }
            continue;
        };

        match &connected_endpoint {
            ConnectedEndpoint::Path(path) => {
                shared.log(LOG_INFO, &format!("connected to IPC at {}", path.display()))
            }
            #[cfg(target_os = "linux")]
            ConnectedEndpoint::Abstract(name) => {
                shared.log(LOG_INFO, &format!("connected to abstract IPC @{name}"))
            }
        }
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
                    shared.log(LOG_INFO, "DangoFBT IPC closed by server");
                    break;
                }
                Err(err) => {
                    if !shared.stop.load(Ordering::Acquire) {
                        shared.log(LOG_WARN, &format!("IPC read error: {err}"));
                    }
                    break;
                }
            }

            let mut send_failed = false;
            for frame in received_frames {
                // Decode incoming FlatBuffer outside `core.lock()` so `RunFrame` never blocks on parsing.
                let rx_ns = shared.recorder.as_ref().map(|_| os_monotonic_ns());
                let decoded = DriverCore::decode_server_bundle(&frame);
                if let (Some(recorder), Some(rx_ns)) = (&shared.recorder, rx_ns) {
                    for message in &decoded.messages {
                        if let DecodedDriverMessage::SkeletonUpdate {
                            sync,
                            fallback_arms,
                            ..
                        } = &message.message
                        {
                            for &arm in fallback_arms {
                                recorder.record_arm_anchor(rx_ns, *sync, arm);
                            }
                        }
                    }
                }
                let (actions, became_ready) = {
                    let Ok(mut core) = shared.core.lock() else {
                        send_failed = true;
                        break;
                    };
                    let was_ready = core.is_handshake_accepted();
                    let actions = core.apply_decoded_server_bundle(decoded);
                    let now_ready = core.is_handshake_accepted();
                    (actions, !was_ready && now_ready)
                };
                if shared
                    .dispatch_actions_with_writer(actions, &writer)
                    .is_err()
                {
                    send_failed = true;
                    break;
                }
                if became_ready {
                    shared.wake_all();
                }
            }
            if send_failed {
                break;
            }
        }

        writer.shutdown();
        if let Ok(mut guard) = shared.active_writer.lock() {
            *guard = None;
        }
        if let Ok(mut q) = shared.outbound_queue.lock() {
            q.clear();
        }
        let keep_output = match &connected_endpoint {
            ConnectedEndpoint::Path(path) => path.with_extension("keep_output").exists(),
            #[cfg(target_os = "linux")]
            ConnectedEndpoint::Abstract(_) => false,
        };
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
        shared.dispatch_actions(disconnect_actions);

        if shared.wait_or_stop(RECONNECT_BACKOFF) {
            break;
        }
    }
}

fn run_feeder_loop(shared: Arc<SharedState>) {
    let mut poses = Vec::with_capacity(crate::MAX_TRACKED_DEVICES);
    let mut next = Instant::now();
    let mut observed = 0;
    while !shared.stop.load(Ordering::Acquire) {
        let active = shared.active_writer.lock().ok().and_then(|g| g.clone());
        if let Some(writer) = active {
            if let Err(err) = shared.flush_outbound(&writer) {
                shared.log(LOG_WARN, &format!("IPC outbound flush error: {err}"));
                writer.shutdown();
            } else if shared
                .core
                .lock()
                .is_ok_and(|core| core.is_steamvr_ready() && core.is_handshake_accepted())
            {
                feed_poses(&shared, &writer, &mut poses);
                next += FEED_INTERVAL;
                let now = Instant::now();
                // Skip missed polls after a slow callback instead of sending a burst.
                if next <= now {
                    next = now + FEED_INTERVAL;
                }
                thread::sleep(next - now);
                continue;
            }
        }

        // A handshake or queued request may have arrived since we checked the writer.
        let Ok(guard) = shared.wake_lock.lock() else {
            break;
        };
        let Ok(seq) = shared.wake_cv.wait_while(guard, |seq| {
            *seq == observed && !shared.stop.load(Ordering::Acquire)
        }) else {
            break;
        };
        observed = *seq;
        next = Instant::now();
    }
}

fn feed_poses(shared: &SharedState, writer: &IpcWriter, poses: &mut Vec<FeederPoseSample>) {
    poses.clear();
    let universe_id = shared.host.get_raw_poses(poses);
    let now = Instant::now();
    let now_ns = os_monotonic_ns();
    let (lookup, indices) = {
        let Ok(mut core) = shared.core.lock() else {
            return;
        };
        if let Some(sample) = poses.first() {
            core.observe_feeder_reference(sample.reference_generation);
        }
        (
            universe_id.filter(|&uid| core.needs_universe_lookup(uid, now)),
            core.feeder_indices_needing_meta(poses, now),
        )
    };

    let universe = lookup.map(|uid| {
        let (driver_json, driver_path) = shared.host.get_chaperone_sources();
        let found = search_universes(
            uid,
            driver_json.as_deref(),
            driver_path.as_deref(),
            shared.default_chap_path.as_deref(),
        );
        (uid, found)
    });
    let mut metas = HashMap::new();
    for index in indices {
        if let Some(meta) = shared.host.get_device_meta(index) {
            metas.insert(index, meta);
        }
    }

    let prepared = {
        let Ok(mut core) = shared.core.lock() else {
            return;
        };
        if !core.is_handshake_accepted() {
            return;
        }
        match universe {
            Some((uid, Some(origin))) => core.set_current_universe(uid, origin.into()),
            Some((0, None)) => core.set_current_universe(0, UniverseTranslation::default()),
            Some((uid, None)) => core.record_unresolved_universe(uid, now),
            None => {}
        }
        if core.fallback().is_fallback_enabled() {
            core.fallback_mut().observe_feeder_raw_poses(poses);
        }
        core.prepare_feeder_batch_at(poses, now, now_ns, |idx| metas.remove(&idx))
    };

    let bundle = prepared.encode();
    if !bundle.is_empty()
        && let Err(err) = writer.send_bundle(&bundle)
    {
        shared.log(LOG_WARN, &format!("IPC feeder send error: {err}"));
        writer.shutdown();
    }
}

#[cfg(test)]
mod skeletal_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ControllerCandidate, FeederDeviceMeta};
    use dangofbt_protocol::solarxr::{FallbackHookStatus, TrackerModels};

    #[test]
    fn standing_to_raw_matrix_matches_driver_pose() {
        let origin = StandingOrigin {
            translation: [0.45, -0.12, 1.3],
            yaw: 0.87,
        };
        let matrix = origin.to_raw();
        let (offset, rotation) = UniverseTranslation::from(origin).world_from_driver();
        for axis in 0..3 {
            let mut basis = [0.0; 3];
            basis[axis] = 1.0;
            let rotated = crate::math::quat_rotate(rotation, basis);
            for (row, expected) in matrix.iter().zip(rotated) {
                assert!((f64::from(row[axis]) - expected).abs() < 1e-6);
            }
            assert_eq!(f64::from(matrix[axis][3]), offset[axis]);
        }
    }

    struct CaptureHost;

    impl DriverHost for CaptureHost {
        fn add_virtual_tracker(&self, _: Bone, _: &str, _: &str) -> bool {
            false
        }
        fn update_virtual_pose(&self, _: Bone, _: &DriverPose) {}
        fn update_skeletal_hand(&self, _: usize, _: Option<&crate::HandFrame>) {
            panic!("observation submitted a skeletal hand");
        }
        fn update_virtual_battery(&self, _: Bone, _: f32, _: bool) {}
        fn update_tracker_models(&self, _: TrackerModels) {}
        fn get_raw_poses(&self, _: &mut Vec<FeederPoseSample>) -> Option<u64> {
            None
        }
        fn get_device_meta(&self, _: u32) -> Option<FeederDeviceMeta> {
            None
        }
        fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
            (None, None)
        }
        fn log(&self, _: u8, _: &str) {}
        fn submit_controller_pose(&self, _: u32, _: &FullDriverPose) {
            panic!("observation submitted a pose");
        }
        fn sync_fallback_hook(&self, sync: FallbackHookSync) -> FallbackHookStatus {
            assert!(sync.arm_hook);
            assert_eq!(sync.managed_indices, [Some(1), None]);
            assert_eq!(sync.suppress_native, [false; 2]);
            assert_eq!(sync.intercept_loss, [false; 2]);
            FallbackHookStatus::Active
        }
        fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
            vec![ControllerCandidate {
                side: 0,
                device_index: 1,
                serial: "A\"\\\n".into(),
                connected: true,
            }]
        }
    }

    #[test]
    fn capture_burst_before_run_frame_keeps_every_callback_and_marks_placeholder() {
        let path =
            std::env::temp_dir().join(format!("dangofbt-capture-{}.jsonl", std::process::id()));
        let mut runtime = DriverRuntime::start_inner(
            Arc::new(CaptureHost),
            Some(path.with_extension("unused-socket")),
            Some(ObservationRecorder::open(&path).expect("capture file")),
        );
        runtime.run_frame(true);
        let pose = crate::fallback::tests::native(1, 1).pose;
        for t in 1..=MAX_MAILBOX_SAMPLES as u64 {
            runtime.push_native_controller_pose(1, pose, t);
        }
        runtime.push_native_controller_pose_tagged(1, FullDriverPose::default(), 100, true);
        runtime.run_frame(true);
        runtime.shutdown();
        let json = std::fs::read_to_string(&path).expect("flushed capture");
        std::fs::remove_file(path).expect("remove capture");
        let mut lines = json.lines();
        let meta = lines.next().expect("candidates");
        assert!(meta.contains(r#""binding_revision":1"#));
        assert!(meta.contains(r#""serial":"A\"\\\u000a""#));
        for seq in 1..=MAX_MAILBOX_SAMPLES {
            let line = lines.next().expect("provider callback");
            assert!(line.contains(&format!(
                r#""rx_ns":{seq},"seq":{seq},"device_index":1,"is_deactivation_synthetic":false"#
            )));
        }
        let disc = lines.next().expect("deactivation");
        assert!(disc.contains(
            r#""is_deactivation_synthetic":true,"dropped_total":0,"mailbox_dropped_total":1"#
        ));
        assert_eq!(lines.next(), None);
    }
}
