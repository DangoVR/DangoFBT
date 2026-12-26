//! Pure-Rust OpenVR tracker driver state machine (no blocking I/O).

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use dangofbt_domain::Bone;
use dangofbt_protocol::solarxr::{
    self, AddTrackerStatus, BoneMask, DRIVER_EXT_FALLBACK_V1, DRIVER_EXT_POSE_TIME_V2,
    DecodedBoneRouting, DecodedDriverMessage, DecodedDriverOutgoing, DriverExtensions,
    DriverIncoming, DriverPoseMeta, DriverRequest, FallbackHookStatus, HandshakeStatus,
    RoutingOutput,
};

use crate::fallback::{
    ArmAnchorSample, ControllerCandidate, ControllerPoseSubmission, FallbackEngine, HandBoneSample,
    NativePoseSample,
};
use crate::math::{
    FullDriverPose, RigidPose, UniverseTranslation, matrix34_to_position,
    matrix34_to_rotation_xyzw, quat_normalize, sanitize_f64,
};
use crate::roles::{
    DEVICE_CLASS_CONTROLLER, DEVICE_CLASS_GENERIC_TRACKER, DEVICE_CLASS_INVALID, feeder_body_part,
    is_blacklisted_tracking_system, openvr_tracker_role, serial_for_bone,
};
use crate::skeletal_output::{HANDS, HandOutput};
use crate::{HANDSHAKE_DRIVER_NAME, HandFrame, MAX_TRACKED_DEVICES};

/// OpenVR `ETrackingResult` values matching `openvr_driver.h`.
pub const TRACKING_RESULT_UNINITIALIZED: i32 = 1;
pub const TRACKING_RESULT_CALIBRATING_OUT_OF_RANGE: i32 = 101;
pub const TRACKING_RESULT_RUNNING_OK: i32 = 200;

/// Retry interval before re-probing chaperone sources for the same unresolved non-zero
/// `Prop_CurrentUniverseId_Uint64` so streaming HMDs do not trigger disk reads on every poll.
const UNRESOLVED_UNIVERSE_RETRY_INTERVAL: Duration = Duration::from_secs(3);
// Keep stationary poses fresh for calibration and the host's 20 ms velocity estimator.
const POSE_KEEPALIVE: Duration = Duration::from_millis(20);
pub const TRACKING_RESULT_RUNNING_OUT_OF_RANGE: i32 = 201;
pub const TRACKING_RESULT_FALLBACK_ROTATION_ONLY: i32 = 300;

/// SolarXR `TrackerStatus` wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TrackerStatus {
    Disconnected = 1,
    Ok = 2,
    Busy = 3,
    Error = 4,
    Occluded = 5,
}

/// Plain driver pose matching `vr::DriverPose_t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverPose {
    pub pos: [f64; 3],
    pub rot_wxyz: [f64; 4],
    pub vel: [f64; 3],
    pub ang_vel: [f64; 3],
    pub world_from_driver_pos: [f64; 3],
    pub world_from_driver_rot_wxyz: [f64; 4],
    pub pose_time_offset: f64,
    pub tracking_result: i32,
    pub pose_is_valid: bool,
    pub device_is_connected: bool,
    pub will_drift_in_yaw: bool,
    pub should_apply_head_model: bool,
}

impl Default for DriverPose {
    fn default() -> Self {
        Self {
            pos: [0.0; 3],
            rot_wxyz: [1.0, 0.0, 0.0, 0.0],
            vel: [0.0; 3],
            ang_vel: [0.0; 3],
            world_from_driver_pos: [0.0; 3],
            world_from_driver_rot_wxyz: [1.0, 0.0, 0.0, 0.0],
            pose_time_offset: 0.0,
            tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
            pose_is_valid: false,
            device_is_connected: false,
            will_drift_in_yaw: true,
            should_apply_head_model: false,
        }
    }
}

/// Raw pose sample for one OpenVR physical device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeederPoseSample {
    pub device_index: u32,
    pub device_class: i32,
    pub tracking_result: i32,
    pub device_is_connected: bool,
    pub pose_is_valid: bool,
    pub has_battery: bool,
    pub is_charging: bool,
    pub battery_percentage: f32,
    pub matrix_3x4: [f32; 12],
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub retrieved_at_ns: u64,
    pub reference_generation: u64,
}

/// Metadata queried once when a physical OpenVR device first appears.
#[derive(Debug, Clone, PartialEq)]
pub struct FeederDeviceMeta {
    pub device_index: u32,
    pub device_class: i32,
    pub controller_role_hint: i32,
    pub tracking_system: String,
    pub serial: String,
    pub model: String,
    pub manufacturer: String,
    pub controller_type: String,
    pub device_from_hand: Option<[f32; 4]>,
}

/// Synchronization parameters for the C++ `TrackedDevicePoseUpdated` mailbox/suppression hook.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FallbackHookSync {
    pub arm_hook: bool,
    pub managed_indices: [Option<u32>; 2],
    /// Sides actively in `Overriding` or `Recovering` — suppress forwarding native poses.
    pub suppress_native: [bool; 2],
    /// Sides in `Armed` (calibrated & ready) — suppress native loss/disconnect frames immediately
    /// inside the hook so SteamVR sees zero disconnect flicker before `RunFrame` takes over.
    pub intercept_loss: [bool; 2],
}

/// Host abstraction implemented by `FfiHost` (C++ OpenVR adapter) and test mocks.
pub trait DriverHost: Send + Sync {
    fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool;
    fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose);
    /// `None` restores the native skeleton or disconnects the standalone hand.
    fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>);
    /// Returns the sides whose selected controller still needs to register a skeleton.
    fn sync_native_hands(&self, _configured: u8, _controllers: [Option<u32>; 2]) -> u8 {
        0
    }
    fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool);
    fn update_tracker_models(&self, models: solarxr::TrackerModels);
    fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64>;
    fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta>;
    fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>);
    fn log(&self, level: u8, message: &str);

    /// Submits a controller pose via the original pre-hook `TrackedDevicePoseUpdated` pointer.
    fn submit_controller_pose(&self, _device_index: u32, _pose: &FullDriverPose) {}

    /// Arms/disarms and updates capture/suppression masks for the native controller pose hook.
    fn sync_fallback_hook(&self, _sync: FallbackHookSync) -> FallbackHookStatus {
        FallbackHookStatus::Disabled
    }

    /// Enumerates active connected physical controllers (left/right) on `RunFrame`.
    fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
        Vec::new()
    }
}

/// Pre-decoded server `MessageBundle` parsed outside the `DriverCore` mutex.
#[derive(Debug, Default)]
pub struct DecodedServerBundle {
    routings: Vec<DecodedBoneRouting>,
    pub(crate) messages: Vec<DecodedDriverOutgoing>,
}

/// Owned feeder requests prepared under `DriverCore` lock for off-lock FlatBuffer encoding.
#[derive(Debug, Default)]
pub struct PreparedFeederBatch {
    add_metas: Vec<(u32, FeederDeviceMeta, u8)>,
    status_updates: Vec<(u16, u8)>,
    pose_updates: Vec<PreparedFeederPose>,
    battery_updates: Vec<(u16, u8, bool)>,
}

#[derive(Debug, Clone, Copy)]
struct PreparedFeederPose {
    tracker_id: u16,
    rotation: [f32; 4],
    position: [f32; 3],
    angular_velocity: [f32; 3],
    linear_velocity: [f32; 3],
    sample: Option<DriverPoseMeta>,
}

impl PreparedFeederBatch {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.add_metas.is_empty()
            && self.status_updates.is_empty()
            && self.pose_updates.is_empty()
            && self.battery_updates.is_empty()
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        if self.is_empty() {
            return Vec::new();
        }
        let mut requests = Vec::with_capacity(
            self.add_metas.len()
                + self.status_updates.len()
                + self.pose_updates.len()
                + self.battery_updates.len(),
        );
        for (tx_id, meta, body_part) in &self.add_metas {
            requests.push(DriverIncoming {
                tx_id: Some(*tx_id),
                message: DriverRequest::AddTrackerRequest {
                    hardware_identifier: &meta.serial,
                    display_name: Some(&meta.model),
                    manufacturer: Some(&meta.manufacturer),
                    body_part: *body_part,
                    device_from_hand: meta.device_from_hand,
                },
            });
        }
        for &(tracker_id, status) in &self.status_updates {
            requests.push(DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerStatus { tracker_id, status },
            });
        }
        for p in &self.pose_updates {
            requests.push(DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerPosition {
                    tracker_id: p.tracker_id,
                    rotation: Some(p.rotation),
                    position: Some(p.position),
                    angular_velocity: Some(p.angular_velocity),
                    linear_velocity: Some(p.linear_velocity),
                    linear_acceleration: None,
                    sample: p.sample,
                },
            });
        }
        for &(tracker_id, battery_level, charging) in &self.battery_updates {
            requests.push(DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerBattery {
                    tracker_id,
                    battery_level,
                    charging,
                },
            });
        }
        solarxr::encode_driver_requests(&requests)
    }
}

/// Side effects produced by `DriverCore` to be executed outside the `DriverCore` lock.
#[derive(Debug, Default)]
pub struct CoreActions {
    pub outbound_bundles: Vec<Vec<u8>>,
    pub pose_updates: Vec<(Bone, DriverPose)>,
    pub battery_updates: Vec<(Bone, f32, bool)>,
}

#[derive(Debug, Clone)]
struct VirtualTrackerState {
    activated: bool,
    status: TrackerStatus,
    fresh_pose_staged: bool,
    staged_pose: DriverPose,
    pending_battery: Option<(f32, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct RawMotion {
    matrix: [f32; 12],
    velocity: [f32; 3],
    angular_velocity: [f32; 3],
    reference_generation: u64,
    tracking_result: i32,
    valid: bool,
    timed: bool,
}

#[derive(Debug, Clone)]
struct FeederDeviceSlot {
    blacklisted: bool,
    sent_add_message: bool,
    controller: bool,
    add_tx_base: u32,
    needs_retry_backoff: bool,
    retry_add_after: Option<Instant>,
    tracker_id: u16,
    status: TrackerStatus,
    last_battery_pct: Option<f32>,
    battery_sent_at: Option<Instant>,
    last_native_feeder_seq: u64,
    last_raw_motion: Option<(Instant, RawMotion)>,
}

impl Default for FeederDeviceSlot {
    fn default() -> Self {
        Self {
            blacklisted: false,
            sent_add_message: false,
            controller: false,
            add_tx_base: 0,
            needs_retry_backoff: false,
            retry_add_after: None,
            tracker_id: 0,
            status: TrackerStatus::Disconnected,
            last_battery_pct: None,
            battery_sent_at: None,
            last_native_feeder_seq: 0,
            last_raw_motion: None,
        }
    }
}

/// Core driver state machine owning routing, virtual tracker staging, fallback, and feeder state.
#[derive(Debug)]
pub struct DriverCore {
    steamvr_ready: bool,
    pending_handshake_available: bool,
    handshake_accepted: bool,
    body_part_mask: u64,
    virtual_trackers: HashMap<Bone, VirtualTrackerState>,
    pending_adds: Vec<(Bone, &'static str, &'static str)>,
    queued_bone_battery: HashMap<Bone, (f32, bool)>,
    feeder_devices: [FeederDeviceSlot; MAX_TRACKED_DEVICES],
    current_universe: Option<(u64, UniverseTranslation)>,
    unresolved_universe: Option<(u64, Instant)>,
    source_reference_generation: Option<u64>,
    reference_generation: u64,
    pose_time_negotiated: bool,
    hand_rotation_negotiated: bool,
    models_negotiated: bool,
    skeletal_negotiated: bool,
    skeletal_sides: u8,
    // No config yet: keep the startup registration until the host sends its first snapshot.
    pub(crate) native_hand_config: Option<u8>,
    // Only negotiated peers receive registration feedback.
    pub(crate) native_hand_missing: Option<u8>,
    pub(crate) hands: [HandOutput; 2],
    pub(crate) pending_models: Option<solarxr::TrackerModels>,
    fallback: FallbackEngine,
    capture_enabled: bool,
    pub(crate) capture_bindings: crate::capture::CaptureBindings,
}

impl Default for DriverCore {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverCore {
    #[must_use]
    pub fn new() -> Self {
        Self {
            steamvr_ready: false,
            pending_handshake_available: false,
            handshake_accepted: false,
            body_part_mask: 0,
            virtual_trackers: HashMap::new(),
            pending_adds: Vec::new(),
            queued_bone_battery: HashMap::new(),
            feeder_devices: std::array::from_fn(|_| FeederDeviceSlot::default()),
            current_universe: None,
            unresolved_universe: None,
            source_reference_generation: None,
            reference_generation: 0,
            pose_time_negotiated: false,
            hand_rotation_negotiated: false,
            models_negotiated: false,
            skeletal_negotiated: false,
            skeletal_sides: 0,
            native_hand_config: None,
            native_hand_missing: None,
            hands: Default::default(),
            pending_models: None,
            fallback: FallbackEngine::new(),
            capture_enabled: false,
            capture_bindings: Default::default(),
        }
    }

    #[must_use]
    pub const fn fallback(&self) -> &FallbackEngine {
        &self.fallback
    }

    pub fn fallback_mut(&mut self) -> &mut FallbackEngine {
        &mut self.fallback
    }

    pub fn set_observation_capture(&mut self, enabled: bool) {
        self.capture_enabled = enabled;
    }

    #[must_use]
    pub const fn is_observation_capture_enabled(&self) -> bool {
        self.capture_enabled
    }

    #[must_use]
    pub const fn wants_fallback_hook(&self) -> bool {
        self.steamvr_ready
            && (self.capture_enabled
                || (self.handshake_accepted && self.fallback.is_fallback_enabled()))
    }

    #[must_use]
    pub fn fallback_hook_sync(&self) -> FallbackHookSync {
        if !self.wants_fallback_hook() && !self.fallback.has_pending_revocations() {
            return FallbackHookSync::default();
        }
        if self.capture_enabled
            && !self.fallback.is_fallback_enabled()
            && !self.fallback.has_pending_revocations()
        {
            return FallbackHookSync {
                arm_hook: true,
                managed_indices: self.fallback.managed_device_indices(),
                ..FallbackHookSync::default()
            };
        }
        FallbackHookSync {
            arm_hook: true,
            managed_indices: self.fallback.managed_device_indices(),
            suppress_native: self.fallback.suppress_native_sides(),
            intercept_loss: self.fallback.intercept_loss_sides(),
        }
    }

    #[must_use]
    pub fn is_steamvr_ready(&self) -> bool {
        self.steamvr_ready
    }

    #[must_use]
    pub fn is_handshake_accepted(&self) -> bool {
        self.handshake_accepted
    }

    #[must_use]
    pub fn current_universe_id(&self) -> Option<u64> {
        self.current_universe.map(|(id, _)| id)
    }

    /// Returns true if `uid` is neither resolved nor throttled in the unresolved backoff window.
    #[must_use]
    pub fn needs_universe_lookup(&self, uid: u64, now: Instant) -> bool {
        if self.current_universe_id() == Some(uid) {
            return false;
        }
        !self
            .unresolved_universe
            .is_some_and(|(failed_id, retry_after)| failed_id == uid && now < retry_after)
    }

    pub fn set_current_universe(&mut self, id: u64, translation: UniverseTranslation) {
        if self.current_universe != Some((id, translation)) {
            self.reference_generation = self.reference_generation.wrapping_add(1);
        }
        self.current_universe = Some((id, translation));
        self.unresolved_universe = None;
        self.fallback.update_universe(Some(translation));
    }

    /// Clears the cached universe transform (for example when HMD reports an unknown non-zero
    /// universe ID) and invalidates controller fallback calibration.
    pub fn clear_current_universe(&mut self) {
        if self.current_universe.take().is_some() {
            self.reference_generation = self.reference_generation.wrapping_add(1);
        }
        self.unresolved_universe = None;
        self.fallback.update_universe(None);
    }

    pub(crate) fn observe_feeder_reference(&mut self, generation: u64) {
        if self
            .source_reference_generation
            .replace(generation)
            .is_some_and(|old| old != generation)
        {
            self.reference_generation = self.reference_generation.wrapping_add(1);
            self.clear_current_universe();
        }
    }

    /// Records a failed chaperone lookup for non-zero `uid`, clearing any resolved transform
    /// while throttling subsequent chaperone probes for `UNRESOLVED_UNIVERSE_RETRY_INTERVAL`.
    pub fn record_unresolved_universe(&mut self, uid: u64, now: Instant) {
        self.clear_current_universe();
        if uid != 0 {
            self.unresolved_universe = Some((uid, now + UNRESOLVED_UNIVERSE_RETRY_INTERVAL));
        }
    }

    /// Updates physical controller candidates discovered on `RunFrame`.
    pub fn update_controller_candidates(&mut self, candidates: &[ControllerCandidate]) {
        self.fallback.update_candidates(candidates);
    }

    /// Updates physical controller candidates while folding in drained pre-hook native samples so
    /// deactivated/removed slots never emit stale `device_is_connected = true` revocation poses.
    pub fn update_controller_candidates_with_native(
        &mut self,
        candidates: &[ControllerCandidate],
        drained_native: &[NativePoseSample],
        now_ns: u64,
    ) {
        self.fallback
            .update_candidates_with_native(candidates, drained_native, now_ns);
    }

    /// Steps the controller fallback state machine on `RunFrame` and returns pose submissions
    /// plus side effects (virtual-hand suppression updates and `FallbackStatusUpdate(241)`).
    pub fn step_fallback(
        &mut self,
        now_ns: u64,
        hook_status: FallbackHookStatus,
        drained_native: &[NativePoseSample],
    ) -> (Vec<ControllerPoseSubmission>, CoreActions) {
        self.fallback.set_hook_status(hook_status);
        let submissions = self.fallback.step(now_ns, drained_native);
        let mut actions = CoreActions::default();
        self.sync_virtual_hand_suppression(&mut actions);
        if self.handshake_accepted
            && let Some(status) = self.fallback.poll_status_report(now_ns)
        {
            actions
                .outbound_bundles
                .push(solarxr::encode_driver_requests(&[DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::FallbackStatusUpdate(status),
                }]));
        }
        (submissions, actions)
    }

    /// Returns a 64-bit mask of physical device indices eligible for a one-time `get_device_meta`
    /// lookup on the feeder thread.
    #[must_use]
    pub fn feeder_eligible_meta_mask(&self, now: Instant) -> u64 {
        if !self.handshake_accepted {
            return 0;
        }
        let mut mask = 0u64;
        for (idx, slot) in self.feeder_devices.iter().enumerate() {
            if idx >= 64 {
                break;
            }
            if slot.blacklisted || slot.sent_add_message {
                continue;
            }
            if slot.needs_retry_backoff || slot.retry_add_after.is_some_and(|due| now < due) {
                continue;
            }
            mask |= 1u64 << idx;
        }
        mask
    }

    /// Returns physical device indices that currently need a one-time `get_device_meta` lookup.
    #[must_use]
    pub fn feeder_indices_needing_meta(
        &self,
        samples: &[FeederPoseSample],
        now: Instant,
    ) -> Vec<u32> {
        let mask = self.feeder_eligible_meta_mask(now);
        if mask == 0 {
            return Vec::new();
        }
        let mut needed = Vec::new();
        for sample in samples {
            if sample.device_is_connected
                && sample.device_index < 64
                && (mask & (1u64 << sample.device_index)) != 0
            {
                needed.push(sample.device_index);
            }
        }
        needed
    }

    /// Marks SteamVR initialized; if `HandshakeAvailable` already arrived, returns a
    /// `HandshakeRequest` bundle to send.
    pub fn on_steamvr_ready(&mut self) -> Option<Vec<u8>> {
        if self.steamvr_ready {
            return None;
        }
        self.steamvr_ready = true;
        if self.pending_handshake_available && !self.handshake_accepted {
            self.pending_handshake_available = false;
            return Some(build_handshake_request());
        }
        None
    }

    /// Drains virtual trackers queued for `TrackedDeviceAdded` on `RunFrame`.
    /// Never emits virtual hand trackers while controller tracking fallback is enabled.
    pub fn take_pending_adds(&mut self) -> Vec<(Bone, &'static str, &'static str)> {
        let mut adds = std::mem::take(&mut self.pending_adds);
        if self.fallback.is_fallback_enabled() {
            adds.retain(|(bone, _, _)| !matches!(bone, Bone::LeftHand | Bone::RightHand));
            self.virtual_trackers.retain(|bone, state| {
                state.activated || !matches!(bone, Bone::LeftHand | Bone::RightHand)
            });
        }
        adds
    }

    /// Marks `bone` activated and returns its staged pose + any pending battery to replay.
    pub fn on_device_activated(&mut self, bone: Bone) -> (Option<DriverPose>, Option<(f32, bool)>) {
        let Some(entry) = self.virtual_trackers.get_mut(&bone) else {
            return (None, None);
        };
        entry.activated = true;
        let pose = Some(entry.staged_pose);
        let battery = entry.pending_battery.take();
        (pose, battery)
    }

    /// Marks `bone` deactivated.
    pub fn on_device_deactivated(&mut self, bone: Bone) {
        if let Some(entry) = self.virtual_trackers.get_mut(&bone) {
            entry.activated = false;
        }
    }

    /// Returns the latest staged pose for `bone` (used by `ITrackedDeviceServerDriver::GetPose`).
    #[must_use]
    pub fn staged_pose(&self, bone: Bone) -> DriverPose {
        self.virtual_trackers
            .get(&bone)
            .map(|e| e.staged_pose)
            .unwrap_or_default()
    }

    /// Handles a desktop IPC disconnect: resets handshake/routing/feeder state and
    /// marks all virtual trackers disconnected.
    pub fn on_disconnected(&mut self) -> CoreActions {
        self.on_disconnected_with_hold(false)
    }

    /// Handles a desktop IPC disconnect. When `keep_output` is true, virtual trackers
    /// remain connected at their last valid pose with zeroed velocities so SteamVR games do
    /// not drop FBT calibration across an app restart.
    pub fn on_disconnected_with_hold(&mut self, keep_output: bool) -> CoreActions {
        self.handshake_accepted = false;
        self.pose_time_negotiated = false;
        self.hand_rotation_negotiated = false;
        self.models_negotiated = false;
        self.reset_skeletal_hands(false);
        self.pending_models = None;
        self.pending_handshake_available = false;
        self.body_part_mask = 0;
        self.unresolved_universe = None;
        self.fallback.set_negotiated(false);
        self.fallback.on_disconnected();
        for slot in &mut self.feeder_devices {
            *slot = FeederDeviceSlot::default();
        }
        let mut actions = CoreActions::default();
        if keep_output {
            for (&bone, state) in &mut self.virtual_trackers {
                if state.staged_pose.device_is_connected
                    && (state.staged_pose.vel != [0.0; 3] || state.staged_pose.ang_vel != [0.0; 3])
                {
                    state.staged_pose.vel = [0.0; 3];
                    state.staged_pose.ang_vel = [0.0; 3];
                    if state.activated {
                        actions.pose_updates.push((bone, state.staged_pose));
                    }
                }
            }
        } else {
            for (&bone, state) in &mut self.virtual_trackers {
                if apply_tracker_status(state, TrackerStatus::Disconnected) && state.activated {
                    actions.pose_updates.push((bone, state.staged_pose));
                }
            }
        }
        actions
    }

    /// Parses both `rpc_msgs` (`BoneRoutingSettingsResponse`) and `driver_msgs` from a raw
    /// server `MessageBundle` without holding any driver mutex.
    #[must_use]
    pub fn decode_server_bundle(payload: &[u8]) -> DecodedServerBundle {
        DecodedServerBundle {
            routings: solarxr::decode_bone_routing_responses(payload).unwrap_or_default(),
            messages: solarxr::decode_driver_messages(payload).unwrap_or_default(),
        }
    }

    /// Decodes both `rpc_msgs` (`BoneRoutingSettingsResponse`) and `driver_msgs` from a
    /// server `MessageBundle`.
    pub fn handle_server_bundle(&mut self, payload: &[u8]) -> CoreActions {
        let decoded = Self::decode_server_bundle(payload);
        self.apply_decoded_server_bundle(decoded)
    }

    /// Applies a pre-decoded [`DecodedServerBundle`] to the state machine.
    pub fn apply_decoded_server_bundle(&mut self, decoded: DecodedServerBundle) -> CoreActions {
        let mut actions = CoreActions::default();

        for routing in decoded.routings {
            self.body_part_mask = 0;
            for (bone, outputs) in routing.routes {
                let enabled = outputs.contains(&RoutingOutput::Driver);
                if enabled {
                    let bit = u64::from(bone.solarxr_body_part_id());
                    if bit < 64 {
                        self.body_part_mask |= 1u64 << bit;
                    }
                }
                let suppressed = self.is_virtual_hand_suppressed_bone(bone);
                if let Some(state) = self.virtual_trackers.get_mut(&bone) {
                    let target = if enabled && !suppressed {
                        TrackerStatus::Ok
                    } else {
                        TrackerStatus::Disconnected
                    };
                    if !enabled || suppressed {
                        state.fresh_pose_staged = false;
                        if apply_tracker_status(state, TrackerStatus::Disconnected)
                            && state.activated
                        {
                            actions.pose_updates.push((bone, state.staged_pose));
                        }
                    } else if state.fresh_pose_staged
                        && apply_tracker_status(state, target)
                        && state.activated
                    {
                        actions.pose_updates.push((bone, state.staged_pose));
                    }
                }
            }
            let mask = self.body_part_mask;
            for (&bone, state) in &mut self.virtual_trackers {
                let bit = u64::from(bone.solarxr_body_part_id());
                let enabled = bit < 64 && (mask & (1u64 << bit)) != 0;
                if !enabled {
                    state.fresh_pose_staged = false;
                    if apply_tracker_status(state, TrackerStatus::Disconnected) && state.activated {
                        actions.pose_updates.push((bone, state.staged_pose));
                    }
                }
            }
            self.pending_adds.retain(|(bone, _, _)| {
                let Some(state) = self.virtual_trackers.get(bone) else {
                    return false;
                };
                if state.activated {
                    return false;
                }
                if state.fresh_pose_staged {
                    return true;
                }
                if let Some(battery) = state.pending_battery {
                    self.queued_bone_battery.insert(*bone, battery);
                }
                self.virtual_trackers.remove(bone);
                false
            });
            self.sync_virtual_hand_suppression(&mut actions);
        }

        for msg in decoded.messages {
            match msg.message {
                DecodedDriverMessage::HandshakeAvailable => {
                    self.hand_rotation_negotiated = false;
                    self.reset_skeletal_hands(false);
                    self.fallback.set_negotiated(false);
                    if self.steamvr_ready {
                        actions.outbound_bundles.push(build_handshake_request());
                    } else {
                        self.pending_handshake_available = true;
                    }
                }
                DecodedDriverMessage::HandshakeResponse { status, extensions } => {
                    self.reset_skeletal_hands(
                        status == HandshakeStatus::Accepted && extensions.has_skeletal_hands_v1(),
                    );
                    self.hand_rotation_negotiated =
                        status == HandshakeStatus::Accepted && extensions.has_hand_rotation_v1();
                    self.models_negotiated =
                        status == HandshakeStatus::Accepted && extensions.has_tracker_models_v1();
                    self.pending_models = Some(solarxr::TrackerModels::default());
                    if status == HandshakeStatus::Accepted {
                        self.handshake_accepted = true;
                        self.native_hand_missing = extensions.has_native_hands_v1().then_some(0);
                        self.pose_time_negotiated = extensions.has_pose_time_v2();
                        self.fallback.set_negotiated(extensions.has_fallback_v1());
                        self.fallback.set_short_occlusion_negotiated(
                            extensions.has_fallback_short_occlusion(),
                        );
                        actions
                            .outbound_bundles
                            .push(solarxr::encode_bone_routing_request(None));
                    } else {
                        if status == HandshakeStatus::RejectedDisabled {
                            self.native_hand_config = Some(0);
                        }
                        self.handshake_accepted = false;
                        self.pose_time_negotiated = false;
                        self.fallback.set_negotiated(false);
                        self.fallback.on_disconnected();
                        for slot in &mut self.feeder_devices {
                            *slot = FeederDeviceSlot::default();
                        }
                        for (&bone, state) in &mut self.virtual_trackers {
                            if apply_tracker_status(state, TrackerStatus::Disconnected)
                                && state.activated
                            {
                                actions.pose_updates.push((bone, state.staged_pose));
                            }
                        }
                    }
                }
                DecodedDriverMessage::NativeHandConfig { sides } => {
                    if self.native_hand_missing.is_some() {
                        self.native_hand_config = Some(sides);
                    }
                }
                DecodedDriverMessage::SkeletalHands { sides, coverage } => {
                    if self.skeletal_negotiated {
                        self.skeletal_sides = sides & 3;
                        if self.native_hand_missing.is_none() {
                            // Older hosts only announce fingers when a sensor is live.
                            let measured = u8::from(coverage[0] & 0x7fff != 0)
                                | (u8::from(coverage[1] & 0x7fff != 0) << 1);
                            self.native_hand_config = Some(sides & measured);
                        }
                        for (hand, measured) in self.hands.iter_mut().zip(coverage) {
                            hand.set_coverage(measured);
                        }
                        self.sync_virtual_hand_suppression(&mut actions);
                    }
                }
                DecodedDriverMessage::TrackerModels(models) => {
                    if self.models_negotiated {
                        self.pending_models = Some(models);
                    }
                }
                DecodedDriverMessage::FallbackEligibilityUpdate(update) => {
                    let enabled = self.fallback.is_fallback_enabled();
                    self.fallback.on_eligibility_update(update);
                    if enabled != self.fallback.is_fallback_enabled() {
                        for hand in &mut self.hands {
                            hand.withdraw();
                        }
                    }
                    self.sync_virtual_hand_suppression(&mut actions);
                }
                DecodedDriverMessage::AddTrackerResponse { status, tracker_id } => {
                    let Some(reply_to) = msg.reply_to else {
                        continue;
                    };
                    let idx = reply_to as usize % MAX_TRACKED_DEVICES;
                    let slot = &mut self.feeder_devices[idx];
                    if !slot.sent_add_message || slot.add_tx_base + idx as u32 != reply_to {
                        continue;
                    }
                    slot.last_raw_motion = None;
                    if status != AddTrackerStatus::Error && tracker_id != 0 {
                        slot.tracker_id = tracker_id;
                        slot.needs_retry_backoff = false;
                        slot.retry_add_after = None;
                    } else {
                        slot.tracker_id = 0;
                        slot.sent_add_message = false;
                        slot.needs_retry_backoff = true;
                    }
                }
                DecodedDriverMessage::SkeletonUpdate {
                    bones,
                    sync,
                    fallback_hands,
                    fallback_arms,
                } => {
                    let universe = self.current_universe.map(|(_, u)| u);
                    // Feed dedicated pure-IMU FK hand poses into fallback only when enabled.
                    if self.fallback.is_fallback_enabled()
                        && let Some(sync) = sync
                    {
                        if self.fallback.is_short_occlusion_negotiated() {
                            self.fallback.set_send_velocity(
                                bones
                                    .iter()
                                    .chain(&fallback_hands)
                                    .any(|b| b.linear_velocity.is_some()),
                            );
                            for solarxr::DriverArmAnchorPose { side, anchor } in fallback_arms {
                                let normalize = |[x, y, z, w]: [f32; 4]| {
                                    quat_normalize([w, x, y, z].map(f64::from))
                                };
                                let (Some(upper_arm_rot), Some(lower_arm_rot)) = (
                                    normalize(anchor.upper_arm_rot_xyzw),
                                    normalize(anchor.lower_arm_rot_xyzw),
                                ) else {
                                    continue;
                                };
                                if ![anchor.shoulder_pos, anchor.elbow_pos, anchor.wrist_pos]
                                    .into_iter()
                                    .flatten()
                                    .all(f32::is_finite)
                                    || ![anchor.upper_arm_length_m, anchor.lower_arm_length_m]
                                        .into_iter()
                                        .all(|m| m.is_finite() && m > 0.0)
                                {
                                    continue;
                                }
                                self.fallback.on_arm_anchor(
                                    usize::from(side),
                                    ArmAnchorSample {
                                        shoulder_pos: anchor.shoulder_pos.map(f64::from),
                                        elbow_pos: anchor.elbow_pos.map(f64::from),
                                        wrist_pos: anchor.wrist_pos.map(f64::from),
                                        upper_arm_rot,
                                        lower_arm_rot,
                                        upper_arm_length_m: f64::from(anchor.upper_arm_length_m),
                                        lower_arm_length_m: f64::from(anchor.lower_arm_length_m),
                                        direct_obs_mask: anchor.direct_obs_mask,
                                        max_arm_obs_age_ms: anchor.max_arm_obs_age_ms,
                                        pose_sequence: sync.pose_sequence,
                                        calibration_generation: sync.calibration_generation,
                                        solved_at_ns: sync.solved_at_ns,
                                        fallback_revision: sync.fallback_revision,
                                    },
                                );
                            }
                        }
                        for bone_pose in fallback_hands.as_slice() {
                            if let Some(side) = hand_side_for_bone(bone_pose.bone)
                                && let (Some(tail), Some(rot)) =
                                    (bone_pose.tail, bone_pose.orientation.or(bone_pose.rotation))
                                && let Some(q) = quat_normalize([
                                    sanitize_f64(f64::from(rot[3])),
                                    sanitize_f64(f64::from(rot[0])),
                                    sanitize_f64(f64::from(rot[1])),
                                    sanitize_f64(f64::from(rot[2])),
                                ])
                            {
                                let vel = bone_pose.linear_velocity.map(|v| {
                                    [
                                        sanitize_f64(f64::from(v[0])),
                                        sanitize_f64(f64::from(v[1])),
                                        sanitize_f64(f64::from(v[2])),
                                    ]
                                });
                                let ang_vel = bone_pose.angular_velocity.map(|w| {
                                    [
                                        sanitize_f64(f64::from(w[0])),
                                        sanitize_f64(f64::from(w[1])),
                                        sanitize_f64(f64::from(w[2])),
                                    ]
                                });
                                self.fallback.on_hand_bone(
                                    side,
                                    HandBoneSample {
                                        pose: RigidPose {
                                            pos: [
                                                sanitize_f64(f64::from(tail[0])),
                                                sanitize_f64(f64::from(tail[1])),
                                                sanitize_f64(f64::from(tail[2])),
                                            ],
                                            rot: q,
                                        },
                                        vel,
                                        ang_vel,
                                        pose_sequence: sync.pose_sequence,
                                        calibration_generation: sync.calibration_generation,
                                        solved_at_ns: sync.solved_at_ns,
                                        fallback_revision: sync.fallback_revision,
                                    },
                                );
                            }
                        }
                    }
                    if self.skeletal_sides != 0 {
                        for (side, hand) in HANDS.into_iter().enumerate() {
                            if self.skeletal_enabled(side, hand) {
                                self.hands[side].stage(hand, &bones, universe);
                            }
                        }
                    }
                    for bone_pose in bones {
                        if bone_pose.bone == Bone::Head || !self.is_bone_enabled(bone_pose.bone) {
                            continue;
                        }
                        if self.is_virtual_hand_suppressed_bone(bone_pose.bone) {
                            if let Some(state) = self.virtual_trackers.get_mut(&bone_pose.bone) {
                                state.fresh_pose_staged = false;
                                if apply_tracker_status(state, TrackerStatus::Disconnected)
                                    && state.activated
                                {
                                    actions
                                        .pose_updates
                                        .push((bone_pose.bone, state.staged_pose));
                                }
                            }
                            continue;
                        }
                        let Some(serial) = serial_for_bone(bone_pose.bone) else {
                            continue;
                        };
                        let Some(role) = openvr_tracker_role(bone_pose.bone) else {
                            continue;
                        };

                        let state =
                            self.virtual_trackers
                                .entry(bone_pose.bone)
                                .or_insert_with(|| {
                                    self.pending_adds.push((bone_pose.bone, serial, role));
                                    let queued = self.queued_bone_battery.remove(&bone_pose.bone);
                                    let mut initial = VirtualTrackerState {
                                        activated: false,
                                        status: TrackerStatus::Disconnected,
                                        fresh_pose_staged: false,
                                        staged_pose: DriverPose::default(),
                                        pending_battery: queued,
                                    };
                                    apply_tracker_status(&mut initial, TrackerStatus::Ok);
                                    initial
                                });

                        let pose = &mut state.staged_pose;
                        if let Some(tail) = bone_pose.tail {
                            pose.pos = [
                                sanitize_f64(f64::from(tail[0])),
                                sanitize_f64(f64::from(tail[1])),
                                sanitize_f64(f64::from(tail[2])),
                            ];
                        }
                        if let Some(rot) = bone_pose.orientation.or(bone_pose.rotation) {
                            pose.rot_wxyz = [
                                sanitize_f64(f64::from(rot[3])),
                                sanitize_f64(f64::from(rot[0])),
                                sanitize_f64(f64::from(rot[1])),
                                sanitize_f64(f64::from(rot[2])),
                            ];
                        }
                        if let Some(vel) = bone_pose.linear_velocity {
                            pose.vel = [
                                sanitize_f64(f64::from(vel[0])),
                                sanitize_f64(f64::from(vel[1])),
                                sanitize_f64(f64::from(vel[2])),
                            ];
                        } else {
                            pose.vel = [0.0; 3];
                        }
                        if let Some(ang) = bone_pose.angular_velocity {
                            pose.ang_vel = [
                                sanitize_f64(f64::from(ang[0])),
                                sanitize_f64(f64::from(ang[1])),
                                sanitize_f64(f64::from(ang[2])),
                            ];
                        } else {
                            pose.ang_vel = [0.0; 3];
                        }
                        if let Some(uni) = universe {
                            let (wfd_pos, wfd_rot) = uni.world_from_driver();
                            pose.world_from_driver_pos = wfd_pos;
                            pose.world_from_driver_rot_wxyz = wfd_rot;
                        }
                        state.fresh_pose_staged = true;
                        let _ = apply_tracker_status(state, TrackerStatus::Ok);

                        if state.activated {
                            actions
                                .pose_updates
                                .push((bone_pose.bone, state.staged_pose));
                        }
                    }
                }
                DecodedDriverMessage::BoneBatteryUpdate {
                    bone,
                    battery_level,
                    charging,
                } => {
                    let pct = f32::from(battery_level.min(100)) / 100.0;
                    if let Some(state) = self.virtual_trackers.get_mut(&bone) {
                        if state.activated {
                            actions.battery_updates.push((bone, pct, charging));
                        } else {
                            state.pending_battery = Some((pct, charging));
                        }
                    } else {
                        self.queued_bone_battery.insert(bone, (pct, charging));
                    }
                }
            }
        }

        actions
    }

    /// Processes one tick of physical OpenVR device poses and returns an encoded SolarXR
    /// `driver_msgs` bundle (or empty `Vec` if nothing to send).
    pub fn process_feeder_poses(
        &mut self,
        samples: &[FeederPoseSample],
        now: Instant,
        get_meta: impl FnMut(u32) -> Option<FeederDeviceMeta>,
    ) -> Vec<u8> {
        self.process_feeder_poses_at(samples, now, crate::fallback::os_monotonic_ns(), get_meta)
    }

    /// Deterministic timestamp variant of [`Self::process_feeder_poses`].
    pub fn process_feeder_poses_at(
        &mut self,
        samples: &[FeederPoseSample],
        now: Instant,
        now_ns: u64,
        get_meta: impl FnMut(u32) -> Option<FeederDeviceMeta>,
    ) -> Vec<u8> {
        self.prepare_feeder_batch_at(samples, now, now_ns, get_meta)
            .encode()
    }

    /// Updates per-slot feeder state and collects outbound requests without FlatBuffer encoding
    /// so `dangofbt-drv-feed` can serialize outside `DriverCore`'s mutex.
    pub fn prepare_feeder_batch_at(
        &mut self,
        samples: &[FeederPoseSample],
        now: Instant,
        now_ns: u64,
        mut get_meta: impl FnMut(u32) -> Option<FeederDeviceMeta>,
    ) -> PreparedFeederBatch {
        if !self.handshake_accepted {
            return PreparedFeederBatch::default();
        }

        if let Some(sample) = samples.first() {
            self.observe_feeder_reference(sample.reference_generation);
        }
        let universe = self.current_universe.map(|(_, u)| u);
        let reference_generation = self.reference_generation;
        let pose_time_negotiated = self.pose_time_negotiated;
        let mut batch = PreparedFeederBatch::default();
        let mut connected_mask = 0u64;

        for sample in samples {
            let idx = sample.device_index as usize;
            if idx < 64 && sample.device_is_connected {
                connected_mask |= 1u64 << idx;
            }
            let Some(slot) = self.feeder_devices.get_mut(idx) else {
                continue;
            };
            if slot.blacklisted {
                continue;
            }

            if !slot.sent_add_message {
                if !sample.device_is_connected {
                    continue;
                }
                if slot.needs_retry_backoff {
                    slot.needs_retry_backoff = false;
                    slot.retry_add_after = Some(now + Duration::from_millis(500));
                    continue;
                }
                if slot.retry_add_after.is_some_and(|due| now < due) {
                    continue;
                }
                slot.retry_add_after = None;
                let Some(mut meta) = get_meta(sample.device_index) else {
                    slot.retry_add_after = Some(now + Duration::from_millis(500));
                    continue;
                };
                let class_blacklisted = meta.device_class <= DEVICE_CLASS_INVALID
                    || meta.device_class > DEVICE_CLASS_GENERIC_TRACKER;
                let driver_blacklisted = is_blacklisted_tracking_system(&meta.tracking_system);
                if class_blacklisted || driver_blacklisted {
                    slot.blacklisted = true;
                    continue;
                }
                if meta.serial.trim().is_empty() {
                    slot.retry_add_after = Some(now + Duration::from_millis(500));
                    continue;
                }
                if meta.model.is_empty() {
                    meta.model = format!("Device {}", sample.device_index);
                }
                if meta.manufacturer.is_empty() {
                    meta.manufacturer = "OpenVR".to_owned();
                }
                let body_part = feeder_body_part(
                    meta.device_class,
                    meta.controller_role_hint,
                    &meta.controller_type,
                );
                slot.controller = meta.device_class == DEVICE_CLASS_CONTROLLER;
                if !self.hand_rotation_negotiated || !slot.controller || body_part == 0 {
                    meta.device_from_hand = None;
                }
                let tx_id = slot.add_tx_base + sample.device_index;
                batch.add_metas.push((tx_id, meta, body_part));
                slot.sent_add_message = true;
                continue;
            }

            let tracker_id = slot.tracker_id;
            if tracker_id == 0 {
                continue;
            }

            if let Some(ov) = self
                .fallback
                .feeder_native_override(sample.device_index, now_ns)
            {
                slot.last_raw_motion = None;
                if !ov.device_is_connected {
                    if slot.status != TrackerStatus::Disconnected {
                        slot.status = TrackerStatus::Disconnected;
                        batch
                            .status_updates
                            .push((tracker_id, TrackerStatus::Disconnected as u8));
                    }
                } else if ov.pose_is_valid && ov.tracking_result == TRACKING_RESULT_RUNNING_OK {
                    if slot.status != TrackerStatus::Ok {
                        slot.status = TrackerStatus::Ok;
                        batch
                            .status_updates
                            .push((tracker_id, TrackerStatus::Ok as u8));
                    }
                    if ov.seq > slot.last_native_feeder_seq {
                        slot.last_native_feeder_seq = ov.seq;
                        let mut pos = ov.pos_raw;
                        let mut rot = ov.rot_raw_xyzw;
                        let mut lin_vel = ov.vel_raw;
                        let mut ang_vel = ov.ang_vel_raw;
                        if let Some(uni) = universe {
                            uni.apply_to_feeder(&mut pos, &mut rot);
                            uni.apply_velocity_to_feeder(&mut lin_vel, &mut ang_vel);
                        }
                        batch.pose_updates.push(PreparedFeederPose {
                            tracker_id,
                            rotation: rot,
                            position: pos,
                            angular_velocity: ang_vel,
                            linear_velocity: lin_vel,
                            sample: pose_time_negotiated.then_some(DriverPoseMeta {
                                retrieved_at_ns: ov.retrieved_at_ns,
                                reference_generation,
                            }),
                        });
                    }
                } else if slot.status != TrackerStatus::Occluded {
                    slot.status = TrackerStatus::Occluded;
                    batch
                        .status_updates
                        .push((tracker_id, TrackerStatus::Occluded as u8));
                }
            } else if sample.device_is_connected
                && (sample.pose_is_valid
                    || sample.tracking_result == TRACKING_RESULT_FALLBACK_ROTATION_ONLY)
            {
                let status = if sample.pose_is_valid
                    && sample.tracking_result == TRACKING_RESULT_RUNNING_OK
                {
                    TrackerStatus::Ok
                } else {
                    TrackerStatus::Occluded
                };
                if slot.status != status {
                    slot.status = status;
                    batch.status_updates.push((tracker_id, status as u8));
                }

                let motion = RawMotion {
                    matrix: sample.matrix_3x4,
                    velocity: sample.velocity,
                    angular_velocity: sample.angular_velocity,
                    reference_generation,
                    tracking_result: sample.tracking_result,
                    valid: sample.pose_is_valid,
                    timed: pose_time_negotiated && sample.retrieved_at_ns != 0,
                };
                if slot.last_raw_motion.as_ref().is_none_or(|(sent, last)| {
                    motion != *last || now.saturating_duration_since(*sent) >= POSE_KEEPALIVE
                }) {
                    slot.last_raw_motion = Some((now, motion));
                    let mut pos = matrix34_to_position(&motion.matrix);
                    let mut rot = matrix34_to_rotation_xyzw(&motion.matrix);
                    let mut lin_vel = motion.velocity;
                    let mut ang_vel = motion.angular_velocity;
                    if let Some(uni) = universe {
                        uni.apply_to_feeder(&mut pos, &mut rot);
                        uni.apply_velocity_to_feeder(&mut lin_vel, &mut ang_vel);
                    }
                    batch.pose_updates.push(PreparedFeederPose {
                        tracker_id,
                        rotation: rot,
                        position: pos,
                        angular_velocity: ang_vel,
                        linear_velocity: lin_vel,
                        sample: motion.timed.then_some(DriverPoseMeta {
                            retrieved_at_ns: sample.retrieved_at_ns,
                            reference_generation,
                        }),
                    });
                }
            } else {
                slot.last_raw_motion = None;
                let status = if sample.device_is_connected
                    && sample.tracking_result == TRACKING_RESULT_CALIBRATING_OUT_OF_RANGE
                {
                    TrackerStatus::Occluded
                } else {
                    TrackerStatus::Disconnected
                };
                if slot.status != status {
                    slot.status = status;
                    batch.status_updates.push((tracker_id, status as u8));
                }
            }

            let battery_due = slot.status != TrackerStatus::Disconnected
                && slot
                    .battery_sent_at
                    .is_none_or(|t| now.saturating_duration_since(t) > Duration::from_millis(100));
            if battery_due {
                if sample.has_battery {
                    let changed = slot
                        .last_battery_pct
                        .is_none_or(|prev| (prev - sample.battery_percentage).abs() > f32::EPSILON);
                    if changed {
                        let level = (sample.battery_percentage.clamp(0.0, 1.0) * 100.0) as u8;
                        batch
                            .battery_updates
                            .push((tracker_id, level, sample.is_charging));
                        slot.last_battery_pct = Some(sample.battery_percentage);
                    }
                }
                slot.battery_sent_at = Some(now);
            }
        }

        // Any previously registered feeder slot omitted from the raw-pose snapshot (for example
        // after `VREvent_TrackedDeviceDeactivated`) must transition cleanly to `Disconnected`
        // rather than leaving the server in an `Ok` or `Occluded` (`TPS 0`) state.
        for (idx, slot) in self.feeder_devices.iter_mut().enumerate() {
            if connected_mask & (1u64 << idx) != 0 {
                continue;
            }
            let registered_controller = slot.controller && slot.sent_add_message;
            if !registered_controller && slot.status == TrackerStatus::Disconnected {
                continue;
            }
            let still_connected_in_override = self
                .fallback
                .feeder_native_override(idx as u32, now_ns)
                .is_some_and(|ov| ov.device_is_connected);
            slot.last_raw_motion = None;
            if still_connected_in_override {
                continue;
            }
            if slot.status != TrackerStatus::Disconnected {
                slot.status = TrackerStatus::Disconnected;
                batch
                    .status_updates
                    .push((slot.tracker_id, TrackerStatus::Disconnected as u8));
            }
            if slot.controller {
                // A late AddTrackerResponse must not bind the next controller in this slot.
                *slot = FeederDeviceSlot {
                    add_tx_base: slot.add_tx_base.wrapping_add(MAX_TRACKED_DEVICES as u32),
                    ..FeederDeviceSlot::default()
                };
            }
        }

        batch
    }

    fn is_bone_enabled(&self, bone: Bone) -> bool {
        let bit = u64::from(bone.solarxr_body_part_id());
        bit < 64 && (self.body_part_mask & (1u64 << bit)) != 0
    }

    fn reset_skeletal_hands(&mut self, negotiated: bool) {
        self.skeletal_negotiated = negotiated;
        self.skeletal_sides = 0;
        // A disable may arrive just before IPC closes, between two RunFrame calls.
        self.native_hand_config = self.native_hand_config.filter(|&sides| sides == 0);
        self.native_hand_missing = None;
        for hand in &mut self.hands {
            hand.set_coverage(0);
            hand.withdraw();
        }
    }

    fn skeletal_enabled(&self, side: usize, hand: Bone) -> bool {
        self.skeletal_sides & (1 << side) != 0
            && self.is_bone_enabled(hand)
            && !self.fallback.tracking_paused()
            && (!self.fallback.is_fallback_enabled() || self.hands[side].has_measured_fingers())
    }

    fn is_virtual_hand_suppressed_bone(&self, bone: Bone) -> bool {
        hand_side_for_bone(bone).is_some_and(|side| {
            self.fallback.is_virtual_hand_suppressed(side)
                || self.skeletal_sides & (1 << side) != 0
                || self.hands[side].connected()
        })
    }

    fn sync_virtual_hand_suppression(&mut self, actions: &mut CoreActions) {
        for (side, bone) in HANDS.into_iter().enumerate() {
            if !self.skeletal_enabled(side, bone) {
                self.hands[side].withdraw();
            }
            if !self.is_virtual_hand_suppressed_bone(bone) {
                continue;
            }
            if let Some(index) = self.pending_adds.iter().position(|(b, _, _)| *b == bone) {
                self.pending_adds.remove(index);
                if let Some(battery) = self
                    .virtual_trackers
                    .remove(&bone)
                    .and_then(|state| state.pending_battery)
                {
                    self.queued_bone_battery.insert(bone, battery);
                }
            }
            if let Some(state) = self.virtual_trackers.get_mut(&bone) {
                state.fresh_pose_staged = false;
                if apply_tracker_status(state, TrackerStatus::Disconnected) && state.activated {
                    actions.pose_updates.push((bone, state.staged_pose));
                }
            }
        }
    }
}

const fn hand_side_for_bone(bone: Bone) -> Option<usize> {
    match bone {
        Bone::LeftHand => Some(0),
        Bone::RightHand => Some(1),
        _ => None,
    }
}

fn build_handshake_request() -> Vec<u8> {
    solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::HandshakeRequest {
            driver_name: HANDSHAKE_DRIVER_NAME,
            bone_mask: Some(BoneMask {
                body_part: true,
                bone_length: false,
                rotation: false,
                orientation: true,
                head_position: false,
                tail_position: true,
                linear_velocity: true,
                angular_velocity: true,
            }),
            extensions: DriverExtensions::dangofbt(
                DRIVER_EXT_FALLBACK_V1
                    | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION
                    | DRIVER_EXT_POSE_TIME_V2
                    | solarxr::DRIVER_EXT_TRACKER_MODELS_V1
                    | solarxr::DRIVER_EXT_SKELETAL_HANDS_V1
                    | solarxr::DRIVER_EXT_NATIVE_HANDS_V1
                    | solarxr::DRIVER_EXT_HAND_ROTATION_V1,
            ),
        },
    }])
}

fn apply_tracker_status(state: &mut VirtualTrackerState, status: TrackerStatus) -> bool {
    if state.status == status {
        return false;
    }
    state.status = status;
    let pose = &mut state.staged_pose;
    match status {
        TrackerStatus::Ok => {
            pose.device_is_connected = true;
            pose.pose_is_valid = true;
            pose.tracking_result = TRACKING_RESULT_RUNNING_OK;
        }
        TrackerStatus::Disconnected => {
            pose.device_is_connected = false;
            pose.pose_is_valid = false;
            pose.tracking_result = TRACKING_RESULT_UNINITIALIZED;
        }
        TrackerStatus::Busy | TrackerStatus::Occluded => {
            pose.device_is_connected = true;
            pose.pose_is_valid = true;
            pose.tracking_result = TRACKING_RESULT_CALIBRATING_OUT_OF_RANGE;
        }
        TrackerStatus::Error => {
            pose.device_is_connected = true;
            pose.pose_is_valid = false;
            pose.tracking_result = TRACKING_RESULT_UNINITIALIZED;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_without_handshake_observes_loss_without_overriding() {
        let mut core = DriverCore::new();
        assert!(!core.is_observation_capture_enabled());
        core.set_observation_capture(true);
        assert!(!core.wants_fallback_hook());
        core.on_steamvr_ready();
        core.update_controller_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "left".into(),
            connected: true,
        }]);
        let mut sample = crate::fallback::tests::native(1, 100);
        for connected in [true, false] {
            sample.pose.device_is_connected = connected;
            sample.pose.pose_is_valid = connected;
            let (subs, _) = core.step_fallback(sample.rx_ns, FallbackHookStatus::Active, &[sample]);
            assert!(subs.is_empty());
            assert_eq!(
                core.fallback_hook_sync(),
                FallbackHookSync {
                    arm_hook: true,
                    managed_indices: [Some(1), None],
                    suppress_native: [false; 2],
                    intercept_loss: [false; 2],
                }
            );
            for side in 0..2 {
                assert!(!core.fallback().is_virtual_hand_suppressed(side));
            }
            assert!(
                core.fallback()
                    .feeder_native_override(1, sample.rx_ns)
                    .is_none()
            );
            sample.seq += 1;
            sample.rx_ns += 1;
        }
    }

    #[test]
    fn fallback_requires_dedicated_hands_and_disables_only_after_handback() {
        use crate::fallback::tests::{native, pairing_engine, ready_eligibility};

        let open = 1_000_000_000;
        let mut core = DriverCore::new();
        core.steamvr_ready = true;
        core.handshake_accepted = true;
        core.fallback = pairing_engine(open);
        for i in 0..6 {
            let t = open + i * 25_000_000;
            let hand = solarxr::DriverBonePose {
                bone: Bone::LeftHand,
                length: None,
                rotation: None,
                orientation: Some([0.0, 0.0, 0.0, 1.0]),
                head: None,
                tail: Some([0.0; 3]),
                linear_velocity: None,
                angular_velocity: None,
            };
            let (bones, fallback_hands) = if i < 3 {
                (vec![hand], vec![])
            } else {
                (vec![], vec![hand])
            };
            core.apply_decoded_server_bundle(DecodedServerBundle {
                routings: vec![],
                messages: vec![DecodedDriverOutgoing {
                    reply_to: None,
                    message: DecodedDriverMessage::SkeletonUpdate {
                        bones,
                        sync: Some(solarxr::SkeletonSyncMeta {
                            pose_sequence: i + 1,
                            solved_at_ns: t,
                            calibration_generation: 1,
                            fallback_revision: 1,
                        }),
                        fallback_hands,
                        fallback_arms: vec![],
                    },
                }],
            });
            core.step_fallback(t, FallbackHookStatus::Active, &[native(i + 1, t)]);
            assert_eq!(core.fallback_hook_sync().intercept_loss[0], i == 5);
        }
        let t = open + 140_000_000;
        let mut lost = native(7, t);
        lost.pose.pose_is_valid = false;
        core.step_fallback(t, FallbackHookStatus::Active, &[lost]);
        assert!(core.fallback_hook_sync().suppress_native[0]);

        let mut disabled = ready_eligibility(2, 1, open);
        disabled.fallback_enabled = false;
        core.fallback.on_eligibility_update(disabled);
        let pre = core.fallback_hook_sync();
        assert!(pre.arm_hook && pre.suppress_native[0]);
        let healthy = native(8, t + 1);
        let (subs, _) = core.step_fallback(t + 1, FallbackHookStatus::Active, &[healthy]);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].pose, healthy.pose);
        assert_eq!(core.fallback_hook_sync(), FallbackHookSync::default());
    }

    #[test]
    fn tracker_models_require_negotiation_and_clear_on_legacy_reconnect() {
        let mut core = DriverCore::new();
        let send = |core: &mut DriverCore, message| {
            core.handle_server_bundle(&solarxr::encode_driver_messages(&[
                solarxr::DriverOutgoing {
                    reply_to: None,
                    message,
                },
            ]));
        };
        let handshake = |extensions| solarxr::DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions,
        };
        let models = solarxr::TrackerModels {
            wifi: 1 << Bone::Hip.solarxr_body_part_id(),
            hid: 1 << Bone::RightFoot.solarxr_body_part_id(),
        };
        let update = solarxr::DriverMessage::TrackerModels(models);
        send(&mut core, update);
        assert_eq!(core.pending_models, None);
        send(
            &mut core,
            handshake(DriverExtensions::dangofbt(
                solarxr::DRIVER_EXT_TRACKER_MODELS_V1,
            )),
        );
        send(&mut core, update);
        assert_eq!(core.pending_models.take(), Some(models));
        core.on_disconnected();
        send(&mut core, handshake(DriverExtensions::NONE));
        send(&mut core, update);
        assert_eq!(core.pending_models, Some(solarxr::TrackerModels::default()));
    }

    #[test]
    fn withdrawn_route_cancels_pending_add_and_reconnects_on_fresh_pose() {
        let mut core = DriverCore::new();
        let route = |core: &mut DriverCore, routes| {
            core.apply_decoded_server_bundle(DecodedServerBundle {
                routings: vec![DecodedBoneRouting {
                    reply_to: None,
                    automatic: false,
                    routes,
                    output_states: vec![],
                }],
                messages: vec![],
            })
        };
        let enable =
            |core: &mut DriverCore| route(core, vec![(Bone::Hip, vec![RoutingOutput::Driver])]);
        let send = |core: &mut DriverCore, message| {
            core.apply_decoded_server_bundle(DecodedServerBundle {
                routings: vec![],
                messages: vec![DecodedDriverOutgoing {
                    reply_to: None,
                    message,
                }],
            })
        };
        let pose = |y| DecodedDriverMessage::SkeletonUpdate {
            bones: vec![solarxr::DriverBonePose {
                bone: Bone::Hip,
                length: None,
                rotation: None,
                orientation: None,
                head: None,
                tail: Some([0.0, y, 0.0]),
                linear_velocity: None,
                angular_velocity: None,
            }],
            sync: None,
            fallback_hands: vec![],
            fallback_arms: vec![],
        };

        enable(&mut core);
        send(&mut core, pose(1.0));
        send(
            &mut core,
            DecodedDriverMessage::BoneBatteryUpdate {
                bone: Bone::Hip,
                battery_level: 50,
                charging: false,
            },
        );
        route(&mut core, vec![(Bone::Hip, vec![])]);
        assert!(core.take_pending_adds().is_empty());

        enable(&mut core);
        send(&mut core, pose(2.0));
        assert!(matches!(
            core.take_pending_adds().as_slice(),
            [(Bone::Hip, _, _)]
        ));
        let (activated, battery) = core.on_device_activated(Bone::Hip);
        assert_eq!(activated.unwrap().pos[1], 2.0);
        assert_eq!(battery, Some((0.5, false)));

        let off = route(&mut core, vec![]);
        assert!(!off.pose_updates[0].1.device_is_connected);
        assert!(enable(&mut core).pose_updates.is_empty());
        let resumed = send(&mut core, pose(3.0));
        assert!(resumed.pose_updates[0].1.device_is_connected);
        assert_eq!(resumed.pose_updates[0].1.pos[1], 3.0);
        assert!(core.take_pending_adds().is_empty());
    }

    #[test]
    fn on_disconnected_with_hold_keeps_connected_pose_and_zeroes_velocities() {
        let mut core = DriverCore::new();
        let pose = DriverPose {
            pos: [0.1, 1.0, -0.2],
            rot_wxyz: [1.0, 0.0, 0.0, 0.0],
            vel: [0.5, -0.2, 0.1],
            ang_vel: [0.3, 0.4, -0.1],
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            pose_is_valid: true,
            device_is_connected: true,
            ..DriverPose::default()
        };
        core.virtual_trackers.insert(
            Bone::Hip,
            VirtualTrackerState {
                activated: true,
                status: TrackerStatus::Ok,
                fresh_pose_staged: true,
                staged_pose: pose,
                pending_battery: None,
            },
        );

        let actions = core.on_disconnected_with_hold(true);
        assert_eq!(actions.pose_updates.len(), 1);
        let (bone, updated) = actions.pose_updates[0];
        assert_eq!(bone, Bone::Hip);
        assert!(updated.device_is_connected);
        assert!(updated.pose_is_valid);
        assert_eq!(updated.tracking_result, TRACKING_RESULT_RUNNING_OK);
        assert_eq!(updated.pos, [0.1, 1.0, -0.2]);
        assert_eq!(updated.vel, [0.0; 3]);
        assert_eq!(updated.ang_vel, [0.0; 3]);

        // Standard disconnect still marks the virtual tracker disconnected.
        let off = core.on_disconnected();
        assert_eq!(off.pose_updates.len(), 1);
        assert!(!off.pose_updates[0].1.device_is_connected);
        assert!(!off.pose_updates[0].1.pose_is_valid);
    }

    fn tracked_pose() -> FeederPoseSample {
        FeederPoseSample {
            device_index: 0,
            device_class: crate::roles::DEVICE_CLASS_HMD,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            device_is_connected: true,
            pose_is_valid: true,
            has_battery: false,
            is_charging: false,
            battery_percentage: 0.0,
            matrix_3x4: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.7, 0.0, 0.0, 1.0, 0.0],
            velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            retrieved_at_ns: 100_000_000,
            reference_generation: 4,
        }
    }

    fn hand_meta(serial: &str) -> FeederDeviceMeta {
        FeederDeviceMeta {
            device_index: 2,
            device_class: DEVICE_CLASS_CONTROLLER,
            controller_role_hint: crate::roles::CONTROLLER_ROLE_LEFT_HAND,
            tracking_system: "lighthouse".into(),
            serial: serial.into(),
            model: String::new(),
            manufacturer: String::new(),
            controller_type: String::new(),
            device_from_hand: Some([0.6, 0.0, 0.0, 0.8]),
        }
    }

    #[test]
    fn hand_rotation_requires_negotiation_and_a_physical_hand_controller() {
        use crate::roles::{
            CONTROLLER_ROLE_LEFT_HAND, CONTROLLER_ROLE_RIGHT_HAND, DEVICE_CLASS_HMD,
        };

        let mut core = DriverCore::new();
        let supported = DriverExtensions::dangofbt(solarxr::DRIVER_EXT_HAND_ROTATION_V1);
        for extensions in [supported, DriverExtensions::NONE] {
            core.handle_server_bundle(&solarxr::encode_driver_messages(&[
                solarxr::DriverOutgoing {
                    reply_to: None,
                    message: solarxr::DriverMessage::HandshakeResponse {
                        status: HandshakeStatus::Accepted,
                        extensions,
                    },
                },
            ]));
            let enabled = extensions.has_hand_rotation_v1();
            for (index, (class, role, hand)) in [
                (DEVICE_CLASS_CONTROLLER, CONTROLLER_ROLE_LEFT_HAND, true),
                (DEVICE_CLASS_CONTROLLER, CONTROLLER_ROLE_RIGHT_HAND, true),
                (DEVICE_CLASS_CONTROLLER, 0, false),
                (DEVICE_CLASS_HMD, CONTROLLER_ROLE_LEFT_HAND, false),
                (
                    DEVICE_CLASS_GENERIC_TRACKER,
                    CONTROLLER_ROLE_LEFT_HAND,
                    false,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let sample = FeederPoseSample {
                    device_index: index as u32,
                    device_class: class,
                    ..tracked_pose()
                };
                let bytes = core.process_feeder_poses(&[sample], Instant::now(), |device_index| {
                    Some(FeederDeviceMeta {
                        device_index,
                        device_class: class,
                        controller_role_hint: role,
                        controller_type: "vive_tracker_handed".into(),
                        ..hand_meta("CTRL")
                    })
                });
                let requests = solarxr::decode_requests(&bytes).unwrap();
                let DriverRequest::AddTrackerRequest {
                    device_from_hand, ..
                } = requests.driver[0].message
                else {
                    panic!("expected registration")
                };
                assert_eq!(
                    device_from_hand,
                    (enabled && hand).then_some([0.6, 0.0, 0.0, 0.8])
                );
            }
            core.on_disconnected();
        }
    }

    #[test]
    fn replacement_controller_refreshes_metadata_and_ignores_stale_registration() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.hand_rotation_negotiated = true;
        let now = Instant::now();
        let sample = FeederPoseSample {
            device_index: 2,
            device_class: DEVICE_CLASS_CONTROLLER,
            ..tracked_pose()
        };
        let register = |core: &mut DriverCore, meta: FeederDeviceMeta| {
            assert_eq!(core.feeder_indices_needing_meta(&[sample], now), [2]);
            let mut meta = Some(meta);
            let batch = core.prepare_feeder_batch_at(&[sample], now, 0, |_| meta.take());
            assert!(batch.pose_updates.is_empty());
            batch.add_metas.into_iter().next().unwrap()
        };
        let reply = |core: &mut DriverCore, tx_id, tracker_id| {
            core.handle_server_bundle(&solarxr::encode_driver_messages(&[
                solarxr::DriverOutgoing {
                    reply_to: Some(tx_id),
                    message: solarxr::DriverMessage::AddTrackerResponse {
                        status: AddTrackerStatus::Created,
                        tracker_id,
                    },
                },
            ]));
        };
        let (first, _, _) = register(&mut core, hand_meta("first"));
        reply(&mut core, first, 7);
        let poll = |core: &mut DriverCore, samples: &[FeederPoseSample]| {
            core.prepare_feeder_batch_at(samples, now, 0, |_| panic!("unexpected metadata lookup"))
        };
        let pose = poll(&mut core, &[sample]).pose_updates[0];
        assert_eq!(pose.tracker_id, 7);
        assert_eq!(pose.rotation, [0.0, 0.0, 0.0, 1.0]);
        let disconnected = FeederPoseSample {
            device_is_connected: false,
            ..sample
        };
        assert_eq!(
            poll(&mut core, &[disconnected]).status_updates,
            [(7, TrackerStatus::Disconnected as u8)]
        );
        let (pending, _, _) = register(&mut core, hand_meta("pending"));
        assert!(poll(&mut core, &[]).is_empty());
        let (replacement, meta, _) = register(
            &mut core,
            FeederDeviceMeta {
                device_from_hand: None,
                ..hand_meta("replacement")
            },
        );
        assert_eq!(meta.serial, "replacement");
        assert_eq!(meta.device_from_hand, None);
        reply(&mut core, pending, 8);
        assert!(poll(&mut core, &[sample]).is_empty());
        reply(&mut core, replacement, 9);
        assert_eq!(poll(&mut core, &[sample]).pose_updates[0].tracker_id, 9);
    }

    #[test]
    fn repeated_polls_send_only_changed_devices_and_timed_keepalives() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.pose_time_negotiated = true;
        for (idx, slot) in core.feeder_devices[..2].iter_mut().enumerate() {
            slot.sent_add_message = true;
            slot.tracker_id = idx as u16 + 1;
        }
        let start = Instant::now();
        let mut head = tracked_pose();
        let mut tracker = FeederPoseSample {
            device_index: 1,
            device_class: DEVICE_CLASS_GENERIC_TRACKER,
            ..head
        };
        let mut sent = [0; 2];
        for poll in 0..500 {
            let elapsed = Duration::from_millis(poll * 2);
            head.retrieved_at_ns += 2_000_000;
            tracker.retrieved_at_ns = head.retrieved_at_ns;
            tracker.matrix_3x4[3] = (poll / 2) as f32 * 0.001;
            let batch = core.prepare_feeder_batch_at(
                &[head, tracker],
                start + elapsed,
                head.retrieved_at_ns,
                |_| None,
            );
            for pose in &batch.pose_updates {
                sent[usize::from(pose.tracker_id - 1)] += 1;
                assert_eq!(pose.sample.unwrap().retrieved_at_ns, head.retrieved_at_ns);
            }
            if poll % 2 == 1 {
                assert!(batch.encode().is_empty());
            }
        }
        assert_eq!(sent, [50, 250]);
    }

    #[test]
    fn duplicate_filter_preserves_velocity_battery_and_recovery() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.feeder_devices[0].sent_add_message = true;
        core.feeder_devices[0].tracker_id = 7;
        let start = Instant::now();
        let mut poll = |ms, samples: &[FeederPoseSample]| {
            core.prepare_feeder_batch_at(samples, start + Duration::from_millis(ms), 0, |_| None)
        };
        let mut pose = tracked_pose();
        pose.has_battery = true;
        pose.battery_percentage = 0.5;
        assert_eq!(poll(0, &[pose]).pose_updates.len(), 1);
        pose.velocity[0] = 0.1;
        assert_eq!(
            poll(2, &[pose]).pose_updates[0].linear_velocity,
            pose.velocity
        );
        pose.angular_velocity[2] = 0.2;
        assert_eq!(
            poll(4, &[pose]).pose_updates[0].angular_velocity,
            pose.angular_velocity
        );
        assert_eq!(poll(100, &[pose]).pose_updates.len(), 1);
        pose.battery_percentage = 0.75;
        let battery = poll(102, &[pose]);
        assert!(battery.pose_updates.is_empty());
        assert_eq!(battery.battery_updates, [(7, 75, false)]);
        assert_eq!(
            poll(104, &[]).status_updates,
            [(7, TrackerStatus::Disconnected as u8)]
        );
        assert_eq!(poll(106, &[pose]).pose_updates.len(), 1);
        pose.pose_is_valid = false;
        pose.tracking_result = TRACKING_RESULT_CALIBRATING_OUT_OF_RANGE;
        assert_eq!(
            poll(108, &[pose]).status_updates,
            [(7, TrackerStatus::Occluded as u8)]
        );
        pose.pose_is_valid = true;
        pose.tracking_result = TRACKING_RESULT_RUNNING_OK;
        assert_eq!(poll(110, &[pose]).pose_updates.len(), 1);
    }

    #[test]
    fn feeder_retrieval_time_is_negotiated_and_reference_changes_break_continuity() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.feeder_devices[0].sent_add_message = true;
        core.feeder_devices[0].tracker_id = 7;
        let now = Instant::now();
        let mut sample = tracked_pose();
        let legacy = core.prepare_feeder_batch_at(&[sample], now, 180_000_000, |_| None);
        assert!(legacy.pose_updates[0].sample.is_none());

        let handshake = solarxr::encode_driver_messages(&[solarxr::DriverOutgoing {
            reply_to: None,
            message: solarxr::DriverMessage::HandshakeResponse {
                status: HandshakeStatus::Accepted,
                extensions: DriverExtensions::dangofbt(DRIVER_EXT_POSE_TIME_V2),
            },
        }]);
        core.handle_server_bundle(&handshake);
        let timed = core.prepare_feeder_batch_at(&[sample], now, 200_000_000, |_| None);
        let first = timed.pose_updates[0].sample.unwrap();
        assert_eq!(
            first.retrieved_at_ns, 100_000_000,
            "serialization must not retime a snapshot"
        );

        core.set_current_universe(42, UniverseTranslation::default());
        let changed = core.prepare_feeder_batch_at(&[sample], now, 210_000_000, |_| None);
        let universe_generation = changed.pose_updates[0].sample.unwrap().reference_generation;
        assert_ne!(first.reference_generation, universe_generation);
        sample.reference_generation += 1;
        let recentered = core.prepare_feeder_batch_at(&[sample], now, 220_000_000, |_| None);
        assert_ne!(
            recentered.pose_updates[0]
                .sample
                .unwrap()
                .reference_generation,
            universe_generation
        );
    }

    #[test]
    fn valid_but_out_of_range_head_keeps_realtime_pose_without_ok_status() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.feeder_devices[0].sent_add_message = true;
        core.feeder_devices[0].tracker_id = 7;
        let mut sample = FeederPoseSample {
            device_index: 0,
            device_class: crate::roles::DEVICE_CLASS_HMD,
            tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
            device_is_connected: true,
            pose_is_valid: true,
            has_battery: false,
            is_charging: false,
            battery_percentage: 0.0,
            matrix_3x4: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.7, 0.0, 0.0, 1.0, 0.0],
            velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            retrieved_at_ns: 100_000_000,
            reference_generation: 0,
        };
        let now = Instant::now();
        let occluded = core.prepare_feeder_batch_at(&[sample], now, 100_000_000, |_| None);
        assert_eq!(
            occluded.status_updates,
            vec![(7, TrackerStatus::Occluded as u8)]
        );
        assert_eq!(occluded.pose_updates[0].position, [0.0, 1.7, 0.0]);

        sample.tracking_result = TRACKING_RESULT_RUNNING_OK;
        let recovered = core.prepare_feeder_batch_at(&[sample], now, 110_000_000, |_| None);
        assert_eq!(recovered.status_updates, vec![(7, TrackerStatus::Ok as u8)]);
        assert_eq!(recovered.pose_updates[0].position, [0.0, 1.7, 0.0]);
    }

    #[test]
    fn deactivated_feeder_slot_omitted_from_snapshot_transitions_to_disconnected() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        core.feeder_devices[2].sent_add_message = true;
        core.feeder_devices[2].tracker_id = 7;
        core.feeder_devices[2].status = TrackerStatus::Occluded;

        let t0 = Instant::now();
        let batch = core.prepare_feeder_batch_at(&[], t0, 100_000_000, |_| None);
        assert_eq!(
            batch.status_updates,
            vec![(7, TrackerStatus::Disconnected as u8)]
        );
        assert_eq!(core.feeder_devices[2].status, TrackerStatus::Disconnected);

        // Subsequent empty snapshots do not spam duplicate status updates.
        let batch2 =
            core.prepare_feeder_batch_at(&[], t0 + Duration::from_millis(10), 110_000_000, |_| {
                None
            });
        assert!(batch2.status_updates.is_empty());
    }

    #[test]
    fn feeder_meta_missing_or_empty_serial_backs_off_before_retrying() {
        let mut core = DriverCore::new();
        core.handshake_accepted = true;
        let t0 = Instant::now();
        let sample = FeederPoseSample {
            device_index: 3,
            device_class: DEVICE_CLASS_GENERIC_TRACKER,
            ..tracked_pose()
        };

        let mut calls = 0;
        let _ = core.prepare_feeder_batch_at(&[sample], t0, 100_000_000, |_| {
            calls += 1;
            None
        });
        assert_eq!(calls, 1);
        assert!(
            core.feeder_indices_needing_meta(&[sample], t0 + Duration::from_millis(100))
                .is_empty()
        );
        let _ = core.prepare_feeder_batch_at(
            &[sample],
            t0 + Duration::from_millis(100),
            200_000_000,
            |_| {
                calls += 1;
                None
            },
        );
        assert_eq!(calls, 1);

        // After 500 ms, empty serial also backs off rather than retrying on the next 2 ms tick.
        let t1 = t0 + Duration::from_millis(500);
        assert_eq!(core.feeder_indices_needing_meta(&[sample], t1), vec![3]);
        let _ = core.prepare_feeder_batch_at(&[sample], t1, 600_000_000, |_| {
            calls += 1;
            Some(FeederDeviceMeta {
                device_index: 3,
                device_class: DEVICE_CLASS_GENERIC_TRACKER,
                controller_role_hint: 0,
                tracking_system: "lighthouse".to_owned(),
                serial: "   ".to_owned(),
                model: "Tracker".to_owned(),
                manufacturer: "Valve".to_owned(),
                controller_type: String::new(),
                device_from_hand: None,
            })
        });
        assert_eq!(calls, 2);
        assert!(
            core.feeder_indices_needing_meta(&[sample], t1 + Duration::from_millis(499))
                .is_empty()
        );
        assert_eq!(
            core.feeder_indices_needing_meta(&[sample], t1 + Duration::from_millis(500)),
            vec![3]
        );
    }
}
