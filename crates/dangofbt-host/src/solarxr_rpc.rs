use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU16;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, AutoBoneCommand, BONE_COUNT, Bone, BoneSpace, CaptureTime, ChannelIndex, Command,
    DriverSettingsPatch, FallbackChainTier, FallbackFrameMeta, FallbackHandAvailability,
    FallbackReducedHandMeta, HardwareTrackerId, ImuModelKind, IngressEvent, JobId, LiveChannel,
    MonoTime, Point, PoseTime, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT, RawRotation, RawSample,
    ResetKind, Rotation, RoutingOutput as StateRoutingOutput, SensorSpace, SessionId,
    TrackerHardwareMeta, TrackerIdentity, TrackerStatus, TrackerUpdate, Vector, WorldSpace,
};
use dangofbt_engine::{AutoBonePhase, AutoBoneStatusSnapshot};
use dangofbt_protocol::solarxr::{
    self, AddTrackerStatus, AutoBoneProcessType, BoneMask, BoneRouteData, BoneRoutingSettingsData,
    ChangeDriverSettingsFallback, DRIVER_EXT_FALLBACK_V1, DRIVER_EXT_POSE_TIME_V2, DataFeedConfig,
    DriverExtensions, DriverIncoming, DriverMessage, DriverOutgoing, DriverPoseMeta, DriverRequest,
    DriverSettingsData, FallbackAvailability, FallbackCalibrationTicket,
    FallbackEligibilityUpdateData, FallbackHandReason, FallbackHandState, FallbackHookStatus,
    FeedRequest, HandFallbackEligibility, HandshakeStatus, Request, Requests, ResetStatus,
    ResetType, Response, RoutingOutput, RoutingOutputState, RoutingOutputStatusData, RpcResponse,
    SkeletonPartData, SkeletonSyncMeta, TrackerData, WireVersion,
};
use dangofbt_state::{
    DRIVER_SUPPORTED_BONES, MountingMethod, OVERRIDABLE_BONES, VMC_SUPPORTED_BONES,
    VRC_OSC_SUPPORTED_BONES, required_bones,
};

use crate::{EngineHandle, IngressPort};

const MIN_FEED_INTERVAL: Duration = Duration::from_millis(16);
const MAX_RESET_DELAY: Duration = Duration::from_secs(30);
const AUTOBONE_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Shared registry enforcing unique driver names and hardware-ID ownership across
/// all driver sessions (both `AF_UNIX` desktop IPC and WebSocket).
#[derive(Debug, Default)]
pub(crate) struct DriverRegistry {
    next_peer_id: AtomicU64,
    active_drivers: Mutex<HashMap<u64, String>>,
    hw_owners: Mutex<HashMap<Box<str>, u64>>,
}

impl DriverRegistry {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn alloc_peer_id(&self) -> u64 {
        self.next_peer_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub(crate) fn has_other_driver(&self, peer_id: u64, name: &str) -> bool {
        self.active_drivers
            .lock()
            .expect("driver registry lock poisoned")
            .iter()
            .any(|(&id, existing)| id != peer_id && existing == name)
    }

    pub(crate) fn register_driver(&self, peer_id: u64, name: String) {
        self.active_drivers
            .lock()
            .expect("driver registry lock poisoned")
            .insert(peer_id, name);
    }

    pub(crate) fn claim_hardware_id(&self, peer_id: u64, hw_id: &str) -> bool {
        let mut owners = self.hw_owners.lock().expect("hw owners lock poisoned");
        match owners.get(hw_id) {
            Some(&owner) if owner != peer_id => false,
            Some(_) => true,
            None => {
                owners.insert(hw_id.into(), peer_id);
                true
            }
        }
    }

    pub(crate) fn release_peer(&self, peer_id: u64) {
        self.active_drivers
            .lock()
            .expect("driver registry lock poisoned")
            .remove(&peer_id);
        self.hw_owners
            .lock()
            .expect("hw owners lock poisoned")
            .retain(|_, owner| *owner != peer_id);
    }

    #[allow(dead_code, reason = "used by driver parity tests and diagnostics")]
    pub(crate) fn active_driver_names(&self) -> HashSet<String> {
        self.active_drivers
            .lock()
            .expect("driver registry lock poisoned")
            .values()
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ActiveFeed {
    index: u8,
    interval: Duration,
    next_due: Instant,
    config: DataFeedConfig,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingReset {
    version: WireVersion,
    tx_id: Option<u32>,
    kind: ResetType,
    body_parts: Vec<u8>,
    due_at: Instant,
}

impl PendingReset {
    pub(crate) fn due_at(&self) -> Instant {
        self.due_at
    }

    pub(crate) fn execute(self, engine: &EngineHandle) {
        let _ = execute_reset_command(engine, self.version, self.kind, &self.body_parts);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AutoBoneStatusKey {
    process_type: AutoBoneProcessType,
    current: u32,
    total: u32,
    completed: bool,
    success: bool,
}

#[derive(Default)]
struct AutoBoneRpcState {
    watching: bool,
    next_poll: Option<Instant>,
    last_status: Option<AutoBoneStatusKey>,
    last_epoch_job: Option<JobId>,
}

/// Remembers the schema, active streaming feeds, pending delayed resets,
/// and live routing subscriptions for subsequent bundles.
#[derive(Default)]
pub(crate) struct Session {
    version: WireVersion,
    active_feeds: Vec<ActiveFeed>,
    pending_reset: Option<PendingReset>,
    reset_activity: bool,
    subscribe_routing: bool,
    last_routing: Option<OwnedBoneRouting>,
    subscribe_driver_settings: bool,
    mask_fallback_settings: bool,
    last_driver_settings: Option<DriverSettingsData>,
    telemetry_active: bool,
    autobone: AutoBoneRpcState,
}

impl Session {
    pub(crate) fn set_allow_fallback_settings(&mut self, allow: bool) {
        self.mask_fallback_settings = !allow;
    }

    pub(crate) fn handle_bundle(&mut self, payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
        let driver_connected = engine.calibration_status().driver_connected;
        self.handle_bundle_with_driver(payload, engine, driver_connected)
    }

    pub(crate) fn handle_bundle_with_driver(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        driver_connected: bool,
    ) -> Vec<u8> {
        self.handle_bundle_at(payload, engine, driver_connected, Instant::now())
    }

    pub(crate) fn handle_bundle_at(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        driver_connected: bool,
        now: Instant,
    ) -> Vec<u8> {
        let version = match solarxr::wire_version(payload) {
            Ok(Some(version)) => {
                self.version = version;
                version
            }
            Ok(None) if self.version == WireVersion::Legacy => self.version,
            Ok(None) => self.version,
            Err(_) => return Vec::new(),
        };
        let Ok(requests) = solarxr::decode_requests(payload) else {
            return Vec::new();
        };
        let version = requests.version.unwrap_or(version);
        self.dispatch_requests(requests, engine, version, driver_connected, now)
    }

    pub(crate) fn take_pending_reset(&mut self) -> Option<PendingReset> {
        self.pending_reset.take()
    }

    pub(crate) fn take_reset_activity(&mut self) -> bool {
        std::mem::take(&mut self.reset_activity)
    }

    pub(crate) fn next_feed_wait(&self, now: Instant) -> Option<Duration> {
        let feed_wait = self
            .active_feeds
            .iter()
            .map(|feed| feed.next_due.saturating_duration_since(now))
            .min();
        let reset_wait = self
            .pending_reset
            .as_ref()
            .map(|pending| pending.due_at.saturating_duration_since(now));
        let autobone_wait =
            (self.autobone.watching && self.version == WireVersion::Rewrite).then(|| {
                self.autobone
                    .next_poll
                    .map_or(Duration::ZERO, |due| due.saturating_duration_since(now))
            });
        [feed_wait, reset_wait, autobone_wait]
            .into_iter()
            .flatten()
            .min()
    }

    #[cfg(test)]
    pub(crate) fn poll_due_feeds(&mut self, engine: &EngineHandle, now: Instant) -> Vec<u8> {
        let driver_connected = engine.calibration_status().driver_connected;
        self.poll_due_with_driver(engine, driver_connected, now)
    }

    pub(crate) fn poll_due_with_driver(
        &mut self,
        engine: &EngineHandle,
        driver_connected: bool,
        now: Instant,
    ) -> Vec<u8> {
        let mut due_feeds = Vec::new();
        for feed in &mut self.active_feeds {
            if now >= feed.next_due {
                due_feeds.push((feed.index, feed.config));
                feed.next_due = now + feed.interval;
            }
        }
        let completed_reset = self
            .pending_reset
            .as_ref()
            .is_some_and(|pending| now >= pending.due_at)
            .then(|| self.pending_reset.take())
            .flatten()
            .and_then(|pending| {
                let status =
                    execute_reset_command(engine, self.version, pending.kind, &pending.body_parts)?;
                Some((pending, status))
            });
        let routing_update = (self.subscribe_routing && self.version == WireVersion::Rewrite)
            .then(|| OwnedBoneRouting::capture(engine, driver_connected))
            .filter(|captured| self.last_routing.as_ref() != Some(captured));
        if let Some(ref captured) = routing_update {
            self.last_routing = Some(captured.clone());
        }
        let routing_entries = routing_update.as_ref().map(OwnedBoneRouting::route_entries);
        let route_refs: Vec<BoneRouteData<'_>> = routing_entries
            .as_ref()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(bone, outs)| BoneRouteData {
                        bone: *bone,
                        outputs: outs.as_slice(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let routing_outputs = routing_update.as_ref().map(OwnedBoneRouting::outputs);
        let driver_settings_update = (self.subscribe_driver_settings
            && self.version == WireVersion::Rewrite)
            .then(|| capture_driver_settings(engine, !self.mask_fallback_settings))
            .filter(|captured| self.last_driver_settings != Some(*captured));
        if let Some(captured) = driver_settings_update {
            self.last_driver_settings = Some(captured);
        }

        let mut autobone_parts: Vec<SkeletonPartData> = Vec::new();
        let mut autobone_status_reply: Option<(AutoBoneProcessType, u32, u32, bool, bool, f32)> =
            None;
        let mut autobone_epoch_reply: Option<(u32, u32, f32)> = None;
        if self.autobone.watching
            && self.version == WireVersion::Rewrite
            && self.autobone.next_poll.is_none_or(|due| now >= due)
        {
            self.autobone.next_poll = Some(now + AUTOBONE_POLL_INTERVAL);
            let ab = engine.calibration_status().autobone;
            let (status_tuple, epoch_data) = snapshot_to_autobone_rpc(&ab);
            let key = AutoBoneStatusKey {
                process_type: status_tuple.0,
                current: status_tuple.1,
                total: status_tuple.2,
                completed: status_tuple.3,
                success: status_tuple.4,
            };
            if self.autobone.last_status.as_ref() != Some(&key) {
                self.autobone.last_status = Some(key);
                autobone_status_reply = Some(status_tuple);
            }
            if let Some((cur, tot, err, parts)) = epoch_data
                && self.autobone.last_epoch_job != ab.job_id
            {
                self.autobone.last_epoch_job = ab.job_id;
                autobone_parts = parts;
                autobone_epoch_reply = Some((cur, tot, err));
            }
            if matches!(
                ab.phase,
                AutoBonePhase::Idle | AutoBonePhase::Ready | AutoBonePhase::Failed
            ) {
                self.autobone.watching = false;
                self.autobone.next_poll = None;
            }
        }

        let mut replies = Vec::new();
        if let Some((ref pending, status)) = completed_reset {
            replies.push(RpcResponse {
                reply_to: pending.tx_id,
                message: Response::Reset {
                    kind: pending.kind,
                    status,
                    body_parts: &pending.body_parts,
                },
            });
        }
        if let Some((current_epoch, total_epochs, epoch_error)) = autobone_epoch_reply {
            replies.push(RpcResponse {
                reply_to: None,
                message: Response::AutoBoneEpoch {
                    current_epoch,
                    total_epochs,
                    epoch_error,
                    adjusted_skeleton_parts: &autobone_parts,
                },
            });
        }
        if let Some((process_type, current, total, completed, success, eta)) = autobone_status_reply
        {
            replies.push(RpcResponse {
                reply_to: None,
                message: Response::AutoBoneProcessStatus {
                    process_type,
                    current,
                    total,
                    completed,
                    success,
                    eta,
                },
            });
        }
        if let (Some(captured), Some(outputs)) = (routing_update.as_ref(), routing_outputs.as_ref())
        {
            replies.push(RpcResponse {
                reply_to: None,
                message: Response::BoneRoutingSettings(BoneRoutingSettingsData {
                    automatic: captured.automatic,
                    routes: &route_refs,
                    outputs,
                }),
            });
        }
        if let Some(settings) = driver_settings_update {
            replies.push(RpcResponse {
                reply_to: None,
                message: Response::DriverSettings(settings),
            });
        }
        if due_feeds.is_empty() && replies.is_empty() {
            return Vec::new();
        }
        if due_feeds.is_empty() {
            return solarxr::encode_responses(self.version, &replies, &[], [], None);
        }
        encode_feed_update(self.version, &replies, &due_feeds, engine)
    }

    pub(crate) fn has_routing_subscription(&self) -> bool {
        self.subscribe_routing && self.version == WireVersion::Rewrite
    }
}

/// Maps an `AutoBoneBoneEstimate::bone_key` to its SolarXR `SkeletonBone` enum value.
fn skeleton_bone_id(bone_key: &str) -> Option<u8> {
    match bone_key {
        "NECK" => Some(1),
        "UPPER_CHEST" => Some(2),
        "LOWER_CHEST" => Some(3),
        "UPPER_WAIST" => Some(4),
        "LOWER_WAIST" => Some(5),
        "HIP" => Some(6),
        "HIPS_WIDTH" => Some(7),
        "UPPER_LEG" => Some(8),
        "LOWER_LEG" => Some(9),
        _ => None,
    }
}

type AutoBoneStatusTuple = (AutoBoneProcessType, u32, u32, bool, bool, f32);
type AutoBoneEpochTuple = (u32, u32, f32, Vec<SkeletonPartData>);

fn snapshot_to_autobone_rpc(
    snapshot: &AutoBoneStatusSnapshot,
) -> (AutoBoneStatusTuple, Option<AutoBoneEpochTuple>) {
    match snapshot.phase {
        AutoBonePhase::Recording => {
            let (cur, tot, eta) = snapshot.recording.as_ref().map_or((0, 100, -1.0), |rec| {
                let cur = (rec.progress_ratio.clamp(0.0, 1.0) * 100.0).round() as u32;
                let eta = (rec.total_secs - rec.elapsed_secs).max(0.0);
                (cur, 100, eta)
            });
            (
                (AutoBoneProcessType::Record, cur, tot, false, true, eta),
                None,
            )
        }
        AutoBonePhase::Processing => {
            let (cur, tot) = snapshot.processing.map_or((0, 100), |p| {
                (u32::from(p.step), u32::from(p.total_steps.max(1)))
            });
            (
                (AutoBoneProcessType::Process, cur, tot, false, true, -1.0),
                None,
            )
        }
        AutoBonePhase::Ready => {
            let epoch = snapshot.result.as_ref().map(|res| {
                let parts = res
                    .estimates
                    .iter()
                    .filter_map(|est| {
                        Some(SkeletonPartData {
                            bone: skeleton_bone_id(est.bone_key)?,
                            value: est.estimated_metres,
                            min_value: 0.0,
                            max_value: 0.0,
                        })
                    })
                    .collect();
                (1, 1, res.ankle_slide_rms_after_m, parts)
            });
            ((AutoBoneProcessType::Process, 1, 1, true, true, 0.0), epoch)
        }
        AutoBonePhase::Failed => (
            (
                AutoBoneProcessType::Process,
                u32::MAX,
                u32::MAX,
                true,
                false,
                -1.0,
            ),
            None,
        ),
        AutoBonePhase::Idle => (
            (
                AutoBoneProcessType::None,
                u32::MAX,
                u32::MAX,
                true,
                false,
                -1.0,
            ),
            None,
        ),
    }
}

/// Handles a standalone bundle, using the rewrite schema if it has no RPC header.
#[allow(dead_code, reason = "stateless helper retained for bundle unit tests")]
pub(crate) fn handle_bundle(payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
    let mut session = Session::default();
    session.handle_bundle(payload, engine)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnedBoneRouting {
    automatic: bool,
    route_masks: [u8; BONE_COUNT],
    driver_state: RoutingOutputState,
    vrc_state: RoutingOutputState,
    vmc_state: RoutingOutputState,
}

impl OwnedBoneRouting {
    fn capture(engine: &EngineHandle, driver_connected: bool) -> Self {
        let snapshot = engine.persistent_snapshot();
        let settings = snapshot.settings();
        let driver_enabled = settings.driver_enabled() && settings.driver_tracker_output();
        let vrc_enabled = settings.vrchat_osc_enabled();
        let vmc_enabled = settings.vmc_enabled();
        let driver_active = driver_enabled && driver_connected;
        let vrc_active = vrc_enabled && engine.vrchat_osc_output().is_some();
        let vmc_status = engine.vmc_status();
        let vmc_active = vmc_enabled
            && vmc_status.output_error.is_none()
            && (vmc_status.output_state == "active" || vmc_status.output_address.is_some());
        let tracked = engine.calibration_status().routing_bones;
        let route_masks = settings.effective_routes(tracked, driver_active, vrc_active, vmc_active);
        Self {
            automatic: settings.automatic_routing(),
            route_masks,
            driver_state: if !driver_enabled {
                RoutingOutputState::Inactive
            } else if driver_connected {
                RoutingOutputState::Active
            } else {
                RoutingOutputState::Enabled
            },
            vrc_state: if !vrc_enabled {
                RoutingOutputState::Inactive
            } else if vrc_active {
                RoutingOutputState::Active
            } else {
                RoutingOutputState::Enabled
            },
            vmc_state: if !vmc_enabled {
                RoutingOutputState::Inactive
            } else if vmc_active {
                RoutingOutputState::Active
            } else {
                RoutingOutputState::Enabled
            },
        }
    }

    fn route_entries(&self) -> Vec<(Bone, Vec<RoutingOutput>)> {
        Bone::ALL
            .into_iter()
            .map(|bone| {
                let mask = self.route_masks[bone.index()];
                let mut outs = Vec::with_capacity(3);
                if mask & ROUTE_DRIVER != 0 {
                    outs.push(RoutingOutput::Driver);
                }
                if mask & ROUTE_VRCHAT != 0 {
                    outs.push(RoutingOutput::VrcOsc);
                }
                if mask & ROUTE_VMC != 0 {
                    outs.push(RoutingOutput::Vmc);
                }
                (bone, outs)
            })
            .collect()
    }

    fn outputs(&self) -> [RoutingOutputStatusData<'static>; 3] {
        [
            RoutingOutputStatusData {
                output: RoutingOutput::Driver,
                accepts_bones: DRIVER_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::Driver),
                conflicting_outputs: &[RoutingOutput::VrcOsc],
                state: self.driver_state,
                overridable_bones: OVERRIDABLE_BONES,
            },
            RoutingOutputStatusData {
                output: RoutingOutput::VrcOsc,
                accepts_bones: VRC_OSC_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::VrChat),
                conflicting_outputs: &[RoutingOutput::Driver],
                state: self.vrc_state,
                overridable_bones: &[],
            },
            RoutingOutputStatusData {
                output: RoutingOutput::Vmc,
                accepts_bones: VMC_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::Vmc),
                conflicting_outputs: &[],
                state: self.vmc_state,
                overridable_bones: &[],
            },
        ]
    }
}

const MIN_VELOCITY_WINDOW: Duration = Duration::from_millis(20);
const MAX_VELOCITY_GAP: Duration = Duration::from_millis(500);
const MAX_DRIVER_ACCEL_MPS2: f32 = 50.0;
const VELOCITY_EMA_ALPHA: f32 = 0.35;
const STATIONARY_SPEED_MPS: f32 = 0.03;
const STATIONARY_ACCEL_MPS2: f32 = 0.12;

#[derive(Debug, Clone, Default)]
struct DriverVelocityTracker {
    anchor: Option<(Instant, [f32; 3])>,
    smoothed: [f32; 3],
}

impl DriverVelocityTracker {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn observe(&mut self, now: Instant, velocity: [f32; 3]) -> Option<Vector<SensorSpace>> {
        if !velocity.iter().all(|axis| axis.is_finite()) {
            return None;
        }
        let Some((prev_at, prev_v)) = self.anchor else {
            self.anchor = Some((now, velocity));
            self.smoothed = [0.0; 3];
            return Some(Vector::ZERO);
        };
        let elapsed = now.saturating_duration_since(prev_at);
        if elapsed < MIN_VELOCITY_WINDOW {
            return Some(Vector::new(
                self.smoothed[0],
                self.smoothed[1],
                self.smoothed[2],
            ));
        }
        if elapsed > MAX_VELOCITY_GAP {
            self.anchor = Some((now, velocity));
            self.smoothed = [0.0; 3];
            return Some(Vector::ZERO);
        }
        let dt = elapsed.as_secs_f32();
        self.anchor = Some((now, velocity));
        // Match upstream remapVelocity(z, y, x).
        let raw = [
            ((velocity[2] - prev_v[2]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
            ((velocity[1] - prev_v[1]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
            ((velocity[0] - prev_v[0]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
        ];
        for (smoothed, sample) in self.smoothed.iter_mut().zip(raw) {
            *smoothed += VELOCITY_EMA_ALPHA * (sample - *smoothed);
        }
        let speed_sq =
            velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2];
        let accel_sq = self.smoothed[0] * self.smoothed[0]
            + self.smoothed[1] * self.smoothed[1]
            + self.smoothed[2] * self.smoothed[2];
        if speed_sq < STATIONARY_SPEED_MPS * STATIONARY_SPEED_MPS
            && accel_sq < STATIONARY_ACCEL_MPS2 * STATIONARY_ACCEL_MPS2
        {
            self.smoothed = [0.0; 3];
        }
        Some(Vector::new(
            self.smoothed[0],
            self.smoothed[1],
            self.smoothed[2],
        ))
    }
}

#[derive(Debug, Clone, Default)]
struct DriverPoseClock {
    last: Option<DriverPoseMeta>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriverPoseTiming {
    Pose { at: PoseTime, gap: bool },
    Stale,
    Invalid,
}

impl DriverPoseClock {
    fn observe(
        &mut self,
        sample: Option<DriverPoseMeta>,
        captured_at: CaptureTime,
        epoch_os_ns: u64,
    ) -> DriverPoseTiming {
        let Some(sample) = sample else {
            return DriverPoseTiming::Pose {
                at: PoseTime(captured_at.0),
                gap: self.last.take().is_some(),
            };
        };
        let Some(elapsed) = sample.retrieved_at_ns.checked_sub(epoch_os_ns) else {
            self.last = None;
            return DriverPoseTiming::Invalid;
        };
        let at = PoseTime(MonoTime::from_elapsed(Duration::from_nanos(elapsed)));
        if epoch_os_ns == 0 || sample.retrieved_at_ns == 0 || at.0 > captured_at.0 {
            self.last = None;
            return DriverPoseTiming::Invalid;
        }
        let gap = self
            .last
            .is_some_and(|old| old.reference_generation != sample.reference_generation);
        if !gap
            && self
                .last
                .is_some_and(|old| sample.retrieved_at_ns <= old.retrieved_at_ns)
        {
            return DriverPoseTiming::Stale;
        }
        self.last = Some(sample);
        DriverPoseTiming::Pose { at, gap }
    }
}

fn push_driver_gap(ingress: &IngressPort, channel: LiveChannel) {
    let _ = ingress.push_lifecycle(IngressEvent::ContinuityGap {
        session: channel.session,
        channel: Some(channel),
        dropped_packets: NonZeroU16::MIN,
    });
}

#[derive(Debug, Clone)]
struct DriverTrackerState {
    channel: LiveChannel,
    hardware_id: Box<str>,
    display_name: Option<Box<str>>,
    manufacturer: Option<Box<str>>,
    intended_role: Option<Bone>,
    intended_bone_offset: Option<[f32; 3]>,
    rotation_offset: Rotation<WorldSpace, WorldSpace>,
    registered: bool,
    online: bool,
    pending_battery_level: Option<u8>,
    velocity: DriverVelocityTracker,
    clock: DriverPoseClock,
}

#[derive(Debug, Clone, Default)]
struct DriverReportedHandState {
    state: FallbackHandState,
    reason: FallbackHandReason,
    active_mode: solarxr::FallbackActiveMode,
    controller_hardware_id: Option<Box<str>>,
    virtual_hand_suppressed: bool,
    divergence_m: Option<f32>,
}

#[derive(Clone, Copy)]
struct DriverPollSettings {
    generation: u64,
    tracker_output: bool,
    vrc_enabled: bool,
    driver: DriverSettingsData,
}

/// Per-IPC-connection SolarXR `driver_protocol` state (SteamVR / Monado / OpenXR drivers).
pub(crate) struct DriverPeer {
    peer_id: u64,
    registry: Arc<DriverRegistry>,
    ingress: IngressPort,
    engine_cleanup: Option<EngineHandle>,
    allow_extensions: bool,
    negotiated_extensions: DriverExtensions,
    driver_name: Option<String>,
    bone_mask: Option<BoneMask>,
    session: Option<SessionId>,
    announced_enabled: Option<bool>,
    poll_settings: Option<DriverPollSettings>,
    last_pose: (u64, crate::bridges::GameRouting),
    next_tracker_id: u16,
    trackers: HashMap<u16, DriverTrackerState>,
    tracker_by_hw: HashMap<Box<str>, u16>,
    last_bone_battery: HashMap<Bone, (u8, bool)>,
    last_models: solarxr::TrackerModels,
    skeletal_hands: Option<[u16; 2]>,
    native_hand_key: Option<(u64, dangofbt_domain::Revision, u64, bool)>,
    native_hand_sides: u8,
    native_hand_missing: u8,
    last_battery_overview_rev: Option<dangofbt_domain::Revision>,
    last_routing: Option<OwnedBoneRouting>,
    last_routing_key: Option<(u64, dangofbt_domain::Revision, u64, bool)>,
    last_driver_settings: Option<DriverSettingsData>,
    fallback_revision: u64,
    last_fallback_eligibility: Option<FallbackEligibilityUpdateData>,
    driver_binding_revision: u64,
    driver_hook_status: FallbackHookStatus,
    driver_reported_hands: [DriverReportedHandState; 2],
    last_engine_availability: [FallbackHandAvailability; 2],
    last_reduced_tier: [FallbackChainTier; 2],
    last_reduced_availability: [FallbackHandAvailability; 2],
}

impl DriverPeer {
    pub(crate) fn with_registry(ingress: IngressPort, registry: Arc<DriverRegistry>) -> Self {
        Self::with_registry_and_extensions(ingress, registry, false)
    }

    pub(crate) fn with_registry_and_extensions(
        ingress: IngressPort,
        registry: Arc<DriverRegistry>,
        allow_extensions: bool,
    ) -> Self {
        let peer_id = registry.alloc_peer_id();
        Self {
            peer_id,
            registry,
            ingress,
            engine_cleanup: None,
            allow_extensions,
            negotiated_extensions: DriverExtensions::NONE,
            driver_name: None,
            bone_mask: None,
            session: None,
            announced_enabled: None,
            poll_settings: None,
            last_pose: Default::default(),
            next_tracker_id: 1,
            trackers: HashMap::new(),
            tracker_by_hw: HashMap::new(),
            last_bone_battery: HashMap::new(),
            last_models: solarxr::TrackerModels::default(),
            skeletal_hands: None,
            native_hand_key: None,
            native_hand_sides: 0,
            native_hand_missing: 0,
            last_battery_overview_rev: None,
            last_routing: None,
            last_routing_key: None,
            last_driver_settings: None,
            fallback_revision: 0,
            last_fallback_eligibility: None,
            driver_binding_revision: 0,
            driver_hook_status: FallbackHookStatus::Disabled,
            driver_reported_hands: [
                DriverReportedHandState::default(),
                DriverReportedHandState::default(),
            ],
            last_engine_availability: [FallbackHandAvailability::Unknown; 2],
            last_reduced_tier: [FallbackChainTier::None; 2],
            last_reduced_availability: [FallbackHandAvailability::Unknown; 2],
        }
    }

    pub(crate) fn driver_name(&self) -> Option<&str> {
        self.driver_name.as_deref()
    }

    pub(crate) fn exposes_fallback_settings(&self) -> bool {
        self.driver_name.is_none() || self.negotiated_extensions.has_fallback_v1()
    }

    /// Emits `HandshakeAvailable` on startup/re-enable or `RejectedDisabled` when disabled.
    pub(crate) fn sync_enabled(&mut self, enabled: bool) -> Vec<u8> {
        if self.announced_enabled.replace(enabled) == Some(enabled) {
            return Vec::new();
        }
        let message = if enabled {
            if self.driver_name.is_some() {
                return Vec::new();
            }
            DriverMessage::HandshakeAvailable
        } else {
            // A desktop driver may have armed a saved pairing before connecting to this host.
            if self.driver_name.is_none() && !self.allow_extensions {
                return Vec::new();
            }
            self.last_routing = None;
            self.last_routing_key = None;
            self.last_driver_settings = None;
            self.close_session();
            DriverMessage::HandshakeResponse {
                status: HandshakeStatus::RejectedDisabled,
                extensions: DriverExtensions::NONE,
            }
        };
        solarxr::encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message,
        }])
    }

    /// Processes incoming `MessageBundle.driver_msgs` and returns any replies to frame.
    pub(crate) fn handle_incoming(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        other_driver_names: impl Fn(&str) -> bool,
    ) -> Vec<u8> {
        self.handle_incoming_at(payload, engine, Instant::now(), other_driver_names)
    }

    pub(crate) fn handle_incoming_at(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        now: Instant,
        other_driver_names: impl Fn(&str) -> bool,
    ) -> Vec<u8> {
        let captured_at = self.ingress.now();
        if self.engine_cleanup.is_none() {
            self.engine_cleanup = Some(engine.clone());
        }
        let Ok(requests) = solarxr::decode_requests(payload) else {
            return Vec::new();
        };
        if requests.driver.is_empty() {
            return Vec::new();
        }
        let mut replies = Vec::new();
        for DriverIncoming { tx_id, message } in requests.driver {
            match message {
                DriverRequest::HandshakeRequest {
                    driver_name,
                    bone_mask,
                    extensions,
                } => {
                    let name = driver_name.trim();
                    let mut negotiated = DriverExtensions::NONE;
                    let status = if name.is_empty() {
                        HandshakeStatus::RejectedUnnamed
                    } else if !engine.persistent_snapshot().settings().driver_enabled() {
                        HandshakeStatus::RejectedDisabled
                    } else if other_driver_names(name)
                        || self.registry.has_other_driver(self.peer_id, name)
                    {
                        HandshakeStatus::RejectedDuplicate
                    } else if let Some(session) =
                        self.session.or_else(|| self.ingress.open_session().ok())
                    {
                        self.session = Some(session);
                        self.announced_enabled = Some(true);
                        self.driver_name = Some(name.to_owned());
                        self.registry.register_driver(self.peer_id, name.to_owned());
                        self.bone_mask = bone_mask;
                        if self.allow_extensions {
                            negotiated = DriverExtensions::dangofbt(
                                DRIVER_EXT_FALLBACK_V1
                                    | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION
                                    | DRIVER_EXT_POSE_TIME_V2
                                    | solarxr::DRIVER_EXT_TRACKER_MODELS_V1
                                    | solarxr::DRIVER_EXT_SKELETAL_HANDS_V1
                                    | solarxr::DRIVER_EXT_NATIVE_HANDS_V1,
                            )
                            .negotiate(extensions);
                        }
                        self.negotiated_extensions = negotiated;
                        self.last_pose = Default::default();
                        self.last_bone_battery.clear();
                        self.last_models = solarxr::TrackerModels::default();
                        self.skeletal_hands = None;
                        self.reset_native_hands();
                        self.last_battery_overview_rev = None;
                        self.last_routing = None;
                        self.last_routing_key = None;
                        self.last_driver_settings = None;
                        self.last_fallback_eligibility = None;
                        self.driver_binding_revision = 0;
                        self.driver_hook_status = if negotiated.has_fallback_v1() {
                            FallbackHookStatus::Disabled
                        } else {
                            FallbackHookStatus::PeerUnsupported
                        };
                        self.driver_reported_hands = [
                            DriverReportedHandState::default(),
                            DriverReportedHandState::default(),
                        ];
                        self.reset_fallback_availability();
                        engine.with_latest_pose_and_fallback(|opt| {
                            if let Some((_, fb)) = opt {
                                self.last_engine_availability = [
                                    self.effective_availability(&fb.left),
                                    self.effective_availability(&fb.right),
                                ];
                                if negotiated.has_fallback_short_occlusion() {
                                    self.update_reduced_availability(0, &fb.left_reduced);
                                    self.update_reduced_availability(1, &fb.right_reduced);
                                }
                            }
                        });
                        self.publish_fallback_status(engine);
                        HandshakeStatus::Accepted
                    } else {
                        HandshakeStatus::RejectedDisabled
                    };
                    if status != HandshakeStatus::Accepted {
                        self.close_session();
                    }
                    replies.push(DriverOutgoing {
                        reply_to: tx_id,
                        message: DriverMessage::HandshakeResponse {
                            status,
                            extensions: negotiated,
                        },
                    });
                }
                DriverRequest::AddTrackerRequest {
                    hardware_identifier,
                    display_name,
                    manufacturer,
                    body_part,
                } => {
                    let hw_trimmed = hardware_identifier.trim();
                    let Some(session) = self.session.filter(|_| {
                        self.driver_name.is_some()
                            && !hw_trimmed.is_empty()
                            && !is_own_virtual_tracker(hw_trimmed, display_name)
                            && self.registry.claim_hardware_id(self.peer_id, hw_trimmed)
                    }) else {
                        replies.push(DriverOutgoing {
                            reply_to: tx_id,
                            message: DriverMessage::AddTrackerResponse {
                                status: AddTrackerStatus::Error,
                                tracker_id: 0,
                            },
                        });
                        continue;
                    };
                    let intended_role = WireVersion::Rewrite.bone(body_part);
                    let (intended_bone_offset, rotation_offset) =
                        driver_tracker_offsets(display_name, intended_role);
                    if let Some(&existing_id) = self.tracker_by_hw.get(hw_trimmed) {
                        if let Some(state) = self.trackers.get_mut(&existing_id) {
                            state.display_name =
                                display_name.filter(|s| !s.is_empty()).map(Into::into);
                            state.manufacturer =
                                manufacturer.filter(|s| !s.is_empty()).map(Into::into);
                            state.intended_role = intended_role;
                            state.intended_bone_offset = intended_bone_offset;
                            state.rotation_offset = rotation_offset;
                            if state.registered {
                                let _ = register_driver_tracker(&self.ingress, state);
                            }
                        }
                        replies.push(DriverOutgoing {
                            reply_to: tx_id,
                            message: DriverMessage::AddTrackerResponse {
                                status: AddTrackerStatus::AlreadyExists,
                                tracker_id: existing_id,
                            },
                        });
                        continue;
                    }
                    let tracker_id = self.next_tracker_id;
                    self.next_tracker_id = self.next_tracker_id.saturating_add(1).max(1);
                    let channel = LiveChannel {
                        session,
                        channel: ChannelIndex(tracker_id),
                    };
                    let state = DriverTrackerState {
                        channel,
                        hardware_id: hw_trimmed.into(),
                        display_name: display_name.filter(|s| !s.is_empty()).map(Into::into),
                        manufacturer: manufacturer.filter(|s| !s.is_empty()).map(Into::into),
                        intended_role,
                        intended_bone_offset,
                        rotation_offset,
                        registered: false,
                        online: false,
                        pending_battery_level: None,
                        velocity: DriverVelocityTracker::default(),
                        clock: DriverPoseClock::default(),
                    };
                    self.tracker_by_hw
                        .insert(state.hardware_id.clone(), tracker_id);
                    self.trackers.insert(tracker_id, state);
                    replies.push(DriverOutgoing {
                        reply_to: tx_id,
                        message: DriverMessage::AddTrackerResponse {
                            status: AddTrackerStatus::Created,
                            tracker_id,
                        },
                    });
                }
                DriverRequest::UpdateTrackerStatus { tracker_id, status } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    match status {
                        // NONE / DISCONNECTED
                        0 | 1 => {
                            state.velocity.reset();
                            state.online = false;
                            if state.registered {
                                let _ = self.ingress.push_lifecycle(
                                    IngressEvent::TrackerStatusUpdated {
                                        channel: state.channel,
                                        status: dangofbt_domain::TrackerStatus::Disconnected,
                                        completed_rest_calibration: None,
                                    },
                                );
                            }
                        }
                        // OK
                        2 => {
                            let was_online = state.online;
                            ensure_driver_tracker_registered(&self.ingress, state);
                            if state.registered {
                                state.online = true;
                                let _ = self.ingress.push_lifecycle(
                                    IngressEvent::TrackerStatusUpdated {
                                        channel: state.channel,
                                        status: dangofbt_domain::TrackerStatus::Active(
                                            dangofbt_domain::ActiveStatus::Ok,
                                        ),
                                        completed_rest_calibration: None,
                                    },
                                );
                                if !was_online && let Some(level) = state.pending_battery_level {
                                    push_driver_battery(&self.ingress, state.channel, level);
                                }
                            }
                        }
                        // OCCLUDED
                        5 => {
                            let was_online = state.online;
                            ensure_driver_tracker_registered(&self.ingress, state);
                            if state.registered {
                                state.online = true;
                                let _ = self.ingress.push_lifecycle(
                                    IngressEvent::TrackerStatusUpdated {
                                        channel: state.channel,
                                        status: dangofbt_domain::TrackerStatus::Occluded,
                                        completed_rest_calibration: None,
                                    },
                                );
                                if !was_online && let Some(level) = state.pending_battery_level {
                                    push_driver_battery(&self.ingress, state.channel, level);
                                }
                            }
                        }
                        // BUSY / ERROR / TIMED_OUT / SLEEPING / UPDATE_REQUIRED
                        3 | 4 | 6..=8 if state.registered && state.online => {
                            let _ = self.ingress.push_lifecycle(IngressEvent::OcclusionChanged {
                                channel: state.channel,
                                occluded: true,
                            });
                        }
                        _ => {}
                    }
                }
                DriverRequest::UpdateTrackerBattery {
                    tracker_id,
                    battery_level,
                    charging: _,
                } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    let clamped = battery_level.min(100);
                    state.pending_battery_level = Some(clamped);
                    if !state.registered || !state.online {
                        continue;
                    }
                    push_driver_battery(&self.ingress, state.channel, clamped);
                }
                DriverRequest::UpdateTrackerPosition {
                    tracker_id,
                    rotation,
                    position,
                    linear_velocity,
                    linear_acceleration,
                    sample,
                    ..
                } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    if (rotation.is_some() || position.is_some()) && !state.registered {
                        ensure_driver_tracker_registered(&self.ingress, state);
                    }
                    if !state.registered {
                        continue;
                    }
                    if rotation.is_some() || position.is_some() {
                        if !state.online {
                            state.online = true;
                            if let Some(level) = state.pending_battery_level {
                                push_driver_battery(&self.ingress, state.channel, level);
                            }
                        }
                    } else if !state.online {
                        continue;
                    }
                    let sample = sample.filter(|_| self.negotiated_extensions.has_pose_time_v2());
                    let pose_time = match state.clock.observe(
                        sample,
                        captured_at,
                        engine.mono_to_os_ns(MonoTime::ZERO),
                    ) {
                        DriverPoseTiming::Pose { at, gap } => {
                            if gap {
                                state.velocity.reset();
                                push_driver_gap(&self.ingress, state.channel);
                            }
                            at
                        }
                        DriverPoseTiming::Stale => continue,
                        DriverPoseTiming::Invalid => {
                            state.velocity.reset();
                            push_driver_gap(&self.ingress, state.channel);
                            continue;
                        }
                    };
                    let age = captured_at
                        .0
                        .as_duration()
                        .saturating_sub(pose_time.0.as_duration());
                    let estimated = now.checked_sub(age).and_then(|sample_at| {
                        linear_velocity
                            .and_then(|velocity| state.velocity.observe(sample_at, velocity))
                    });
                    let accel_mps2 = linear_acceleration
                        .filter(|axes| axes.iter().all(|v| v.is_finite()))
                        .map(|[x, y, z]| Vector::new(x, y, z))
                        .or(estimated);
                    let rot = rotation
                        .and_then(|q| RawRotation::from_driver_xyzw(q, state.rotation_offset).ok());
                    let pos = position.map(|p| Point::new(p[0], p[1], p[2]));
                    let _ = self.ingress.try_push_sample(
                        state.channel,
                        RawSample {
                            captured_at,
                            pose_time,
                            rotation: rot,
                            position: pos,
                            accel_mps2,
                            mag_ut: None,
                        },
                    );
                }
                DriverRequest::NativeHandStatus { missing } => {
                    if self.negotiated_extensions.has_native_hands_v1() {
                        self.set_native_hand_missing(missing);
                    }
                }
                DriverRequest::FallbackStatusUpdate(status) => {
                    if self.driver_name.is_none() || !self.negotiated_extensions.has_fallback_v1() {
                        continue;
                    }
                    self.driver_binding_revision = status.binding_revision;
                    self.driver_hook_status = status.hook_status;
                    let map_hand = |hand: solarxr::HandRuntimeStatus<'_>| DriverReportedHandState {
                        state: hand.state,
                        reason: hand.reason,
                        active_mode: hand.active_mode,
                        controller_hardware_id: hand
                            .controller_hardware_id
                            .filter(|s| !s.is_empty())
                            .map(Into::into),
                        virtual_hand_suppressed: hand.virtual_hand_suppressed,
                        divergence_m: hand.divergence_m.filter(|v| v.is_finite()),
                    };
                    self.driver_reported_hands = [map_hand(status.left), map_hand(status.right)];
                    self.publish_fallback_status(engine);
                }
            }
        }
        solarxr::encode_driver_messages(&replies)
    }

    fn set_native_hand_missing(&mut self, missing: u8) {
        let missing = missing & self.native_hand_sides;
        if self.native_hand_missing != missing {
            self.native_hand_missing = missing;
            if let Some(engine) = &self.engine_cleanup {
                engine.update_native_hand_missing(self.peer_id, missing);
            }
        }
    }

    fn reset_native_hands(&mut self) {
        self.native_hand_key = None;
        self.native_hand_sides = 0;
        self.set_native_hand_missing(0);
    }

    fn publish_fallback_status(&self, engine: &EngineHandle) {
        let make_hand = |side: usize| crate::DriverFallbackHandStatus {
            availability: self.last_engine_availability[side],
            active_mode: self.driver_reported_hands[side].active_mode,
            reduced_chain_tier: self.last_reduced_tier[side],
            reduced_availability: self.last_reduced_availability[side],
            state: self.driver_reported_hands[side].state,
            reason: self.driver_reported_hands[side].reason,
            controller_hardware_id: self.driver_reported_hands[side]
                .controller_hardware_id
                .as_deref()
                .map(str::to_owned),
            virtual_hand_suppressed: self.driver_reported_hands[side].virtual_hand_suppressed,
            divergence_m: self.driver_reported_hands[side].divergence_m,
        };
        engine.update_driver_fallback_status(crate::DriverFallbackStatusSnapshot {
            peer_id: Some(self.peer_id),
            hook_status: self.driver_hook_status,
            negotiated: self.negotiated_extensions.has_fallback_v1(),
            left: make_hand(0),
            right: make_hand(1),
        });
    }

    fn effective_availability(
        &self,
        hand: &dangofbt_domain::FallbackHandMeta,
    ) -> FallbackHandAvailability {
        if self.dependency_hits_candidate_controller(
            &hand.dependency_driver_channels,
            hand.dependency_driver_overflow,
        ) {
            FallbackHandAvailability::DependsOnController
        } else {
            hand.availability
        }
    }

    fn reset_fallback_availability(&mut self) {
        self.last_engine_availability = [FallbackHandAvailability::Unknown; 2];
        self.last_reduced_tier = [FallbackChainTier::None; 2];
        self.last_reduced_availability = [FallbackHandAvailability::Unknown; 2];
    }

    fn update_reduced_availability(&mut self, side: usize, reduced: &FallbackReducedHandMeta) {
        let (tier, availability) = if self.reduced_dependency_hits_candidate_controller(reduced) {
            (
                FallbackChainTier::None,
                FallbackHandAvailability::DependsOnController,
            )
        } else {
            (reduced.chain_tier, reduced.availability)
        };
        self.last_reduced_tier[side] = tier;
        self.last_reduced_availability[side] = availability;
    }

    fn reduced_dependency_hits_candidate_controller(
        &self,
        reduced: &FallbackReducedHandMeta,
    ) -> bool {
        self.dependency_hits_candidate_controller(
            &reduced.dependency_driver_channels,
            reduced.dependency_driver_overflow,
        )
    }

    fn dependency_hits_candidate_controller(
        &self,
        channels: &[Option<LiveChannel>],
        overflow: bool,
    ) -> bool {
        if overflow {
            return true;
        }
        let candidate_ids = [
            self.driver_reported_hands[0]
                .controller_hardware_id
                .as_deref(),
            self.driver_reported_hands[1]
                .controller_hardware_id
                .as_deref(),
        ];
        if candidate_ids[0].is_none() && candidate_ids[1].is_none() {
            return false;
        }
        for &channel in channels.iter().flatten() {
            if let Some(tracker) = self.trackers.values().find(|t| t.channel == channel) {
                let hw = tracker.hardware_id.as_ref();
                if candidate_ids.contains(&Some(hw)) {
                    return true;
                }
            }
        }
        false
    }

    fn append_skeleton<'a>(
        &mut self,
        engine: &EngineHandle,
        wire_driver_settings: DriverSettingsData,
        (pose_sequence, solved_at, pose): (u64, PoseTime, Option<&'a dangofbt_domain::PoseFrame>),
        mask: BoneMask,
        fallback: &'a FallbackFrameMeta,
        outgoing: &mut Vec<DriverOutgoing<'a>>,
    ) {
        let mut sync_meta = None;
        let mut fallback_hands = [None; 2];
        let mut fallback_arms: [Option<&'a dangofbt_domain::FallbackArmAnchor>; 2] = [None; 2];
        if self.negotiated_extensions.has_fallback_v1() {
            let ext_short_occlusion = self.negotiated_extensions.has_fallback_short_occlusion();
            let prev_avail = self.last_engine_availability;
            let prev_tier = self.last_reduced_tier;
            let prev_reduced = self.last_reduced_availability;
            let mut map_hand = |side: usize, meta: &dangofbt_domain::FallbackHandMeta| {
                let eff_avail = self.effective_availability(meta);
                self.last_engine_availability[side] = eff_avail;
                let ticket = if eff_avail == FallbackHandAvailability::Ready {
                    meta.calibration_window.map(|w| FallbackCalibrationTicket {
                        full_generation: w.full_generation,
                        opened_at_ns: engine.mono_to_os_ns(w.opened_at),
                        expires_at_ns: engine.mono_to_os_ns(w.expires_at),
                    })
                } else {
                    None
                };
                HandFallbackEligibility {
                    source_epoch: meta.source_epoch,
                    availability: domain_to_wire_availability(eff_avail),
                    calibration_ticket: ticket,
                }
            };
            let left_elig = map_hand(0, &fallback.left);
            let right_elig = map_hand(1, &fallback.right);
            let mut map_reduced = |side: usize, reduced: &FallbackReducedHandMeta| {
                if !ext_short_occlusion {
                    return None;
                }
                self.update_reduced_availability(side, reduced);
                let chain_tier = self.last_reduced_tier[side];
                let availability = self.last_reduced_availability[side];
                if wire_driver_settings.controller_tracking_fallback
                    && availability == FallbackHandAvailability::Ready
                    && chain_tier != FallbackChainTier::None
                {
                    fallback_arms[side] = fallback.fallback_arms[side].as_ref();
                }
                Some(solarxr::ReducedHandEligibility {
                    chain_tier,
                    availability: domain_to_wire_availability(availability),
                    source_epoch: reduced.source_epoch,
                    has_torso_observation: reduced.has_torso_observation,
                })
            };
            let left_reduced = map_reduced(0, &fallback.left_reduced);
            let right_reduced = map_reduced(1, &fallback.right_reduced);
            if self.last_engine_availability != prev_avail
                || self.last_reduced_tier != prev_tier
                || self.last_reduced_availability != prev_reduced
            {
                self.publish_fallback_status(engine);
            }

            let candidate = FallbackEligibilityUpdateData {
                revision: self.fallback_revision,
                effective_from_pose_sequence: pose_sequence,
                calibration_generation: fallback.full_reset_generation,
                binding_revision: self.driver_binding_revision,
                tracking_paused: fallback.tracking_paused,
                fallback_enabled: wire_driver_settings.controller_tracking_fallback,
                pose_deadzone_m: wire_driver_settings.controller_tracking_fallback_pose_deadzone,
                interpolation: wire_driver_settings.controller_tracking_fallback_interpolation,
                interpolation_range_m: wire_driver_settings
                    .controller_tracking_fallback_interpolation_range,
                left: left_elig,
                right: right_elig,
                left_reduced,
                right_reduced,
            };
            let changed = self.last_fallback_eligibility.is_none_or(|prev| {
                prev.calibration_generation != candidate.calibration_generation
                    || prev.binding_revision != candidate.binding_revision
                    || prev.tracking_paused != candidate.tracking_paused
                    || prev.fallback_enabled != candidate.fallback_enabled
                    || (prev.pose_deadzone_m - candidate.pose_deadzone_m).abs() > 1e-6
                    || prev.interpolation != candidate.interpolation
                    || (prev.interpolation_range_m - candidate.interpolation_range_m).abs() > 1e-6
                    || prev.left != candidate.left
                    || prev.right != candidate.right
                    || prev.left_reduced != candidate.left_reduced
                    || prev.right_reduced != candidate.right_reduced
            });
            if changed {
                self.fallback_revision = self.fallback_revision.wrapping_add(1).max(1);
                let mut updated = candidate;
                updated.revision = self.fallback_revision;
                self.last_fallback_eligibility = Some(updated);
                outgoing.push(DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::FallbackEligibilityUpdate(updated),
                });
            }
            // Carry pure-IMU un-leaded FK hands in the dedicated trailing field without
            // mutating the main skeleton `pose` (which may reflect a live 6DoF controller).
            if wire_driver_settings.controller_tracking_fallback {
                fallback_hands = fallback.fallback_hands;
            }
            sync_meta = Some(SkeletonSyncMeta {
                pose_sequence,
                calibration_generation: fallback.full_reset_generation,
                solved_at_ns: engine.mono_to_os_ns(solved_at.0),
                fallback_revision: self.fallback_revision,
            });
        }
        if pose.is_some() || wire_driver_settings.controller_tracking_fallback {
            outgoing.push(DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate {
                    pose,
                    mask,
                    sync: sync_meta,
                    fallback_hands,
                    fallback_arms,
                },
            });
        }
    }

    /// Pushes `BoneRoutingSettingsResponse`, `DriverSettingsResponse`, `FallbackEligibilityUpdate`,
    /// `SkeletonUpdate`, and changed `BoneBatteryUpdate` frames when a driver is active.
    pub(crate) fn poll_outgoing(&mut self, engine: &EngineHandle) -> Vec<u8> {
        if self.engine_cleanup.is_none() {
            self.engine_cleanup = Some(engine.clone());
        }
        let generation = engine.persisted_generation();
        let settings = match self.poll_settings {
            Some(settings) if settings.generation == generation => settings,
            _ => {
                let snapshot = engine.persistent_snapshot();
                let profile = snapshot.settings();
                let settings = DriverPollSettings {
                    generation,
                    tracker_output: profile.driver_tracker_output(),
                    vrc_enabled: profile.vrchat_osc_enabled(),
                    driver: driver_settings(profile, true),
                };
                self.poll_settings = Some(settings);
                settings
            }
        };
        let state_frame = self.sync_enabled(settings.driver.enabled);
        if !state_frame.is_empty() {
            return state_frame;
        }
        let native_hands = self.negotiated_extensions.has_native_hands_v1();
        if self.driver_name.is_none() || (self.bone_mask.is_none() && !native_hands) {
            return Vec::new();
        }
        let tracker_output = settings.tracker_output;
        let (overview_rev, overview, urgent) = engine.driver_overview();
        let tracked = engine.calibration_status().routing_bones;
        let vrc_active = settings.vrc_enabled && engine.vrchat_osc_output().is_some();
        let routing_key = (generation, overview_rev, tracked, vrc_active);
        let native_key = (generation, urgent, tracked, vrc_active);
        let check_routing = self.bone_mask.is_some() && self.last_routing_key != Some(routing_key);
        let check_native = native_hands && self.native_hand_key != Some(native_key);
        let mut routing_changed = false;
        let mut native_update = None;
        if check_routing || check_native {
            let routing = OwnedBoneRouting::capture(engine, true);
            routing_changed = check_routing && self.last_routing.as_ref() != Some(&routing);
            if check_native || (native_hands && routing_changed) {
                let sides = configured_native_hands(
                    engine.persistent_snapshot().devices(),
                    &overview.trackers,
                    &routing.route_masks,
                );
                if self.native_hand_key.is_none() || self.native_hand_sides != sides {
                    self.native_hand_sides = sides;
                    self.set_native_hand_missing(self.native_hand_missing);
                    native_update = Some(DriverOutgoing {
                        reply_to: None,
                        message: DriverMessage::NativeHandConfig { sides },
                    });
                }
                self.native_hand_key = Some(native_key);
            }
            if check_routing {
                self.last_routing_key = Some(routing_key);
                if routing_changed {
                    self.last_routing = Some(routing);
                }
            }
        }
        let Some(raw_mask) = self.bone_mask else {
            return solarxr::encode_driver_messages(native_update.as_slice());
        };
        let ext_fallback = self.negotiated_extensions.has_fallback_v1();
        let mut wire_driver_settings = settings.driver;
        wire_driver_settings.controller_tracking_fallback &= ext_fallback;
        let settings_rpc = if self.last_driver_settings != Some(wire_driver_settings) {
            self.last_driver_settings = Some(wire_driver_settings);
            Some(RpcResponse {
                reply_to: None,
                message: Response::DriverSettings(wire_driver_settings),
            })
        } else {
            None
        };
        let mut mask = if wire_driver_settings.send_velocity {
            raw_mask
        } else {
            raw_mask.without_velocity()
        };
        let route_entries = routing_changed
            .then(|| {
                self.last_routing
                    .as_ref()
                    .map(OwnedBoneRouting::route_entries)
            })
            .flatten();
        let route_refs: Vec<BoneRouteData<'_>> = route_entries
            .as_ref()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(bone, outs)| BoneRouteData {
                        bone: *bone,
                        outputs: outs.as_slice(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let outputs = routing_changed
            .then(|| self.last_routing.as_ref().map(OwnedBoneRouting::outputs))
            .flatten();
        let mut rpc_msgs = Vec::new();
        if routing_changed {
            rpc_msgs.push(RpcResponse {
                reply_to: None,
                message: Response::BoneRoutingSettings(BoneRoutingSettingsData {
                    automatic: self.last_routing.as_ref().is_some_and(|r| r.automatic),
                    routes: &route_refs,
                    outputs: outputs.as_ref().map_or(&[][..], |o| o.as_slice()),
                }),
            });
        }
        if let Some(settings_msg) = settings_rpc {
            rpc_msgs.push(settings_msg);
        }

        let latest = if tracker_output || ext_fallback {
            engine.vrc_osc().with_game(|state, _| {
                let game = state.effective();
                let (sequence, solved_at, mut skeleton, fallback) = engine
                    .with_latest_pose_and_fallback(|entry| {
                        let (pose, fallback) = entry?;
                        if (pose.sequence, game) == self.last_pose && !routing_changed {
                            return None;
                        }
                        self.last_pose = (pose.sequence, game);
                        let skeleton = if tracker_output { Some(*pose) } else { None };
                        Some((pose.sequence, pose.solved_at, skeleton, *fallback))
                    })?;
                if let (Some(frame), Some(routing)) = (&mut skeleton, &self.last_routing) {
                    let key = game.frame_key(frame, &fallback);
                    state.map_frame(frame, &routing.route_masks, StateRoutingOutput::Driver, key);
                }
                Some((sequence, solved_at, skeleton, fallback))
            })
        } else {
            None
        };

        let mut hands_update = None;
        if self.negotiated_extensions.has_skeletal_hands_v1()
            && let Some(routing) = &self.last_routing
        {
            let coverage = routed_hand_coverage(
                latest.as_ref().map(|(_, _, _, frame)| frame.hand_coverage),
                self.skeletal_hands.unwrap_or_default(),
                &routing.route_masks,
                tracker_output && !overview.tracking_paused,
            );
            let sides = u8::from(coverage[0] != 0) | (u8::from(coverage[1] != 0) << 1);
            if self.skeletal_hands != Some(coverage) {
                self.skeletal_hands = Some(coverage);
                hands_update = Some(DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::SkeletalHands { sides, coverage },
                });
            }
            if sides != 0 {
                mask.rotation = true;
                mask.head_position = true;
            }
        }

        if let Some((pose_sequence, solved_at, pose, fallback)) = latest {
            let mut battery_updates = Vec::new();
            let mut models = None;
            if tracker_output && self.last_battery_overview_rev != Some(overview_rev) {
                self.last_battery_overview_rev = Some(overview_rev);
                let current = collect_bone_metadata(
                    &overview,
                    &mut self.last_bone_battery,
                    &mut battery_updates,
                    self.negotiated_extensions.has_tracker_models_v1(),
                );
                if current != self.last_models {
                    self.last_models = current;
                    models = Some(current);
                }
            }
            let send_skeleton = tracker_output || wire_driver_settings.controller_tracking_fallback;
            let mut outgoing = if send_skeleton {
                Vec::with_capacity(
                    2 + battery_updates.len()
                        + usize::from(native_update.is_some())
                        + usize::from(hands_update.is_some()),
                )
            } else {
                Vec::new()
            };
            outgoing.extend(native_update);
            outgoing.extend(hands_update);
            if let Some(models) = models {
                outgoing.push(DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::TrackerModels(models),
                });
            }
            self.append_skeleton(
                engine,
                wire_driver_settings,
                (pose_sequence, solved_at, pose.as_ref()),
                mask,
                &fallback,
                &mut outgoing,
            );
            for &(bone, battery_level, charging) in &battery_updates {
                outgoing.push(DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::BoneBatteryUpdate {
                        bone,
                        battery_level,
                        charging,
                    },
                });
            }
            return if !rpc_msgs.is_empty() {
                solarxr::encode_driver_bundle(WireVersion::Rewrite, &rpc_msgs, &outgoing)
            } else if !outgoing.is_empty() {
                solarxr::encode_driver_messages(&outgoing)
            } else {
                Vec::new()
            };
        }
        let updates: &[DriverOutgoing<'_>] = match (native_update, hands_update) {
            (Some(config), Some(hands)) => &[config, hands],
            (Some(update), None) | (None, Some(update)) => &[update],
            (None, None) => &[],
        };
        solarxr::encode_driver_bundle(WireVersion::Rewrite, &rpc_msgs, updates)
    }

    fn close_session(&mut self) {
        self.reset_native_hands();
        self.driver_name = None;
        self.bone_mask = None;
        self.registry.release_peer(self.peer_id);
        if let Some(engine) = self.engine_cleanup.as_ref() {
            engine.clear_driver_fallback_status(self.peer_id);
        }
        if let Some(session) = self.session.take() {
            let _ = self
                .ingress
                .push_lifecycle(IngressEvent::SessionClosed { session });
        }
        self.trackers.clear();
        self.tracker_by_hw.clear();
        self.last_bone_battery.clear();
        self.negotiated_extensions = DriverExtensions::NONE;
        self.last_fallback_eligibility = None;
        self.reset_fallback_availability();
    }
}

impl Drop for DriverPeer {
    fn drop(&mut self) {
        self.close_session();
    }
}

fn is_own_virtual_tracker(hardware_id: &str, display_name: Option<&str>) -> bool {
    hardware_id.starts_with("human://")
        || matches!(
            display_name,
            Some(
                "DangoFBT Virtual Tracker"
                    | "SlimeVR Virtual Tracker"
                    | "SlimeVR-Rust Virtual Tracker"
            )
        )
}

fn push_driver_battery(ingress: &IngressPort, channel: LiveChannel, battery_level: u8) {
    let _ = ingress.push_lifecycle(IngressEvent::Telemetry {
        channel,
        captured_at: ingress.now(),
        battery_pct: Some(f32::from(battery_level) / 100.0),
        // `driver_protocol.UpdateTrackerBattery` carries only percentage + charging flag,
        // never cell voltage; avoid fabricating LiPo voltages on VR headsets/controllers.
        volts: None,
        temp_c: None,
        rssi_dbm: None,
    });
}

fn ensure_driver_tracker_registered(ingress: &IngressPort, state: &mut DriverTrackerState) {
    if state.registered {
        return;
    }
    state.registered = register_driver_tracker(ingress, state);
    if state.registered {
        state.online = true;
        if let Some(level) = state.pending_battery_level {
            push_driver_battery(ingress, state.channel, level);
        }
    }
}

fn register_driver_tracker(ingress: &IngressPort, state: &DriverTrackerState) -> bool {
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel: state.channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: state.hardware_id.clone(),
            }),
            meta: TrackerHardwareMeta {
                manufacturer: Some(
                    state
                        .manufacturer
                        .clone()
                        .unwrap_or_else(|| "External".into()),
                ),
                model: state.display_name.clone(),
                protocol_version: Some(0),
                intended_role: state.intended_role,
                intended_bone_offset: state.intended_bone_offset,
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        })
        .is_ok()
}

fn driver_tracker_offsets(
    display_name: Option<&str>,
    body_part: Option<Bone>,
) -> (Option<[f32; 3]>, Rotation<WorldSpace, WorldSpace>) {
    let rot_xz = |x_deg: f32, z_deg: f32| {
        let rx = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::new(1.0, 0.0, 0.0),
            x_deg.to_radians(),
        );
        let rz = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::new(0.0, 0.0, 1.0),
            z_deg.to_radians(),
        );
        rx * rz
    };
    match display_name {
        Some("Knuckles Left") => (Some([-0.02, 0.07, 0.13]), rot_xz(26.0, 16.0)),
        Some("Knuckles Right") => (Some([0.02, 0.07, 0.13]), rot_xz(26.0, -16.0)),
        Some("Meta Quest 3 (Left Controller)" | "Oculus Quest3 (Left Controller)") => {
            (Some([-0.02, 0.07, 0.13]), rot_xz(24.5, 16.0))
        }
        Some("Meta Quest 3 (Right Controller)" | "Oculus Quest3 (Right Controller)") => {
            (Some([0.02, 0.07, 0.13]), rot_xz(24.5, -16.0))
        }
        Some("PICO 4 (Left Controller)" | "Pico Phoenix Controller left") => {
            (Some([0.01, 0.11, 0.11]), rot_xz(24.5, 8.6))
        }
        Some("PICO 4 (Right Controller)" | "Pico Phoenix Controller right") => {
            (Some([-0.01, 0.11, 0.11]), rot_xz(24.5, -8.6))
        }
        _ => match body_part {
            Some(Bone::Head) => (Some([0.0, 0.0, 0.1]), Rotation::IDENTITY),
            Some(Bone::LeftHand) => (Some([-0.02, 0.07, 0.13]), rot_xz(24.5, 16.0)),
            Some(Bone::RightHand) => (Some([0.02, 0.07, 0.13]), rot_xz(24.5, -16.0)),
            _ => (None, Rotation::IDENTITY),
        },
    }
}

const DRIVER_BATTERY_CHAINS: &[(Bone, &[Bone])] = &[
    (Bone::UpperChest, &[Bone::UpperChest, Bone::LowerChest]),
    (
        Bone::Hip,
        &[
            Bone::Hip,
            Bone::LowerWaist,
            Bone::UpperWaist,
            Bone::LowerChest,
            Bone::UpperChest,
        ],
    ),
    (Bone::LeftUpperLeg, &[Bone::LeftUpperLeg]),
    (Bone::RightUpperLeg, &[Bone::RightUpperLeg]),
    (Bone::LeftFoot, &[Bone::LeftFoot, Bone::LeftLowerLeg]),
    (Bone::RightFoot, &[Bone::RightFoot, Bone::RightLowerLeg]),
    (
        Bone::LeftShoulder,
        &[Bone::LeftShoulder, Bone::LeftUpperArm, Bone::LeftLowerArm],
    ),
    (
        Bone::RightShoulder,
        &[
            Bone::RightShoulder,
            Bone::RightUpperArm,
            Bone::RightLowerArm,
        ],
    ),
    (
        Bone::LeftUpperArm,
        &[Bone::LeftUpperArm, Bone::LeftShoulder, Bone::LeftLowerArm],
    ),
    (
        Bone::RightUpperArm,
        &[
            Bone::RightUpperArm,
            Bone::RightShoulder,
            Bone::RightLowerArm,
        ],
    ),
    (Bone::LeftHand, &[Bone::LeftHand, Bone::LeftLowerArm]),
    (Bone::RightHand, &[Bone::RightHand, Bone::RightLowerArm]),
];

fn configured_native_hands(
    devices: &dangofbt_state::DevicesConfig,
    trackers: &[dangofbt_state::TrackerSummary],
    routes: &[u8; BONE_COUNT],
) -> u8 {
    use dangofbt_domain::BoneRegion;
    use dangofbt_state::HandSlotClass;

    let routed = u8::from(routes[Bone::LeftHand.index()] & ROUTE_DRIVER != 0)
        | (u8::from(routes[Bone::RightHand.index()] & ROUTE_DRIVER != 0) << 1);
    if routed == 0 {
        return 0;
    }
    let saved = devices.trackers.iter().filter_map(|(id, config)| {
        if id.starts_with("hid:") || id.starts_with("udp:") {
            config.body_part
        } else {
            None
        }
    });
    let session = trackers
        .iter()
        .filter(|row| HandSlotClass::for_identity(&row.identity) == HandSlotClass::Physical)
        .filter_map(|row| row.assigned_bone);
    let mut sides = 0;
    for bone in saved.chain(session) {
        sides |= match bone.region() {
            BoneRegion::LeftHand if bone != Bone::LeftHand => 1,
            BoneRegion::RightHand if bone != Bone::RightHand => 2,
            _ => continue,
        };
        if sides & routed == routed {
            break;
        }
    }
    sides & routed
}

fn routed_hand_coverage(
    measured: Option<[u16; 2]>,
    previous: [u16; 2],
    routes: &[u8; BONE_COUNT],
    enabled: bool,
) -> [u16; 2] {
    if !enabled {
        return [0; 2];
    }
    // Without a new pose we can withdraw a side, but never activate one.
    let mut coverage = measured.unwrap_or(previous);
    for (bits, hand) in coverage.iter_mut().zip([Bone::LeftHand, Bone::RightHand]) {
        if *bits & 0x7fff == 0 || routes[hand.index()] & ROUTE_DRIVER == 0 {
            *bits = 0;
        }
    }
    coverage
}

fn collect_bone_metadata(
    overview: &dangofbt_state::OverviewSnapshot,
    cache: &mut HashMap<Bone, (u8, bool)>,
    out: &mut Vec<(Bone, u8, bool)>,
    include_models: bool,
) -> solarxr::TrackerModels {
    let mut models = solarxr::TrackerModels::default();
    let mut seen = 0u64;
    let mut by_part: HashMap<Bone, (f32, Option<f32>)> = HashMap::new();
    for tracker in &overview.trackers {
        // Unlike battery fallback chains, only an unambiguous direct assignment identifies hardware.
        if include_models
            && tracker.status.active().is_some()
            && let Some(bone) = tracker.assigned_bone
        {
            let bit = 1u64 << bone.solarxr_body_part_id();
            if seen & bit != 0 {
                models.wifi &= !bit;
                models.hid &= !bit;
            } else {
                seen |= bit;
                match tracker.model_kind() {
                    ImuModelKind::Hid => models.hid |= bit,
                    ImuModelKind::Wifi => models.wifi |= bit,
                    ImuModelKind::Generic => {}
                }
            }
        }
        if matches!(
            tracker.identity,
            TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. })
                | TrackerIdentity::Ephemeral {
                    origin: dangofbt_domain::EphemeralOrigin::VrChatOsc
                        | dangofbt_domain::EphemeralOrigin::Vmc,
                    ..
                }
        ) {
            continue;
        }
        let (Some(bone), Some(pct)) = (tracker.assigned_bone, tracker.battery_pct) else {
            continue;
        };
        by_part.entry(bone).or_insert((pct, tracker.battery_volts));
    }
    for &(bone, chain) in DRIVER_BATTERY_CHAINS {
        let Some(&(pct, volts)) = chain.iter().find_map(|part| by_part.get(part)) else {
            continue;
        };
        let level = (pct.clamp(0.0, 1.0) * 100.0).round() as u8;
        let charging = volts.is_some_and(|v| v >= 4.3);
        if cache.insert(bone, (level, charging)) != Some((level, charging)) {
            out.push((bone, level, charging));
        }
    }
    models
}

fn capture_driver_settings(engine: &EngineHandle, allow_fallback: bool) -> DriverSettingsData {
    driver_settings(engine.persistent_snapshot().settings(), allow_fallback)
}

fn driver_settings(
    s: &dangofbt_state::SettingsProfile,
    allow_fallback: bool,
) -> DriverSettingsData {
    DriverSettingsData {
        enabled: s.driver_enabled(),
        send_velocity: s.driver_send_velocity(),
        controller_tracking_fallback: allow_fallback && s.driver_controller_tracking_fallback(),
        controller_tracking_fallback_pose_deadzone: s
            .driver_controller_tracking_fallback_pose_deadzone(),
        controller_tracking_fallback_interpolation: s
            .driver_controller_tracking_fallback_interpolation(),
        controller_tracking_fallback_interpolation_range: s
            .driver_controller_tracking_fallback_interpolation_range(),
    }
}

const fn domain_to_wire_availability(value: FallbackHandAvailability) -> FallbackAvailability {
    match value {
        FallbackHandAvailability::Unknown => FallbackAvailability::Unknown,
        FallbackHandAvailability::Ready => FallbackAvailability::Ready,
        FallbackHandAvailability::MissingHandImu => FallbackAvailability::MissingHandImu,
        FallbackHandAvailability::MissingArmImu => FallbackAvailability::MissingArmImu,
        FallbackHandAvailability::NeedsImuCalibration => FallbackAvailability::NeedsImuCalibration,
        FallbackHandAvailability::SourceUnavailable => FallbackAvailability::SourceUnavailable,
        FallbackHandAvailability::NoPositionalHead => FallbackAvailability::NoPositionalHead,
        FallbackHandAvailability::DependsOnController => FallbackAvailability::DependsOnController,
        FallbackHandAvailability::Paused => FallbackAvailability::Paused,
        FallbackHandAvailability::ResetInProgress => FallbackAvailability::ResetInProgress,
    }
}

fn execute_reset_command(
    engine: &EngineHandle,
    version: WireVersion,
    kind: ResetType,
    body_parts: &[u8],
) -> Option<ResetStatus> {
    let command = match kind {
        ResetType::Yaw => ResetKind::Yaw,
        ResetType::Full => ResetKind::Full,
        ResetType::Mounting => {
            if body_parts.is_empty()
                && engine.persistent_snapshot().settings().mounting_method() == MountingMethod::Step
            {
                ResetKind::MountingStep
            } else {
                let parts = if body_parts.is_empty() {
                    None
                } else {
                    let parts = body_parts
                        .iter()
                        .map(|&body_part| version.bone(body_part))
                        .collect::<Option<Box<[Bone]>>>()?;
                    Some(parts)
                };
                ResetKind::MountingPose { parts }
            }
        }
    };
    let result = engine
        .submit_command(Command::Reset(command))
        .and_then(|ticket| ticket.wait_blocking());
    if result.is_ok() {
        Some(ResetStatus::Finished)
    } else if version == WireVersion::Rewrite {
        Some(ResetStatus::Failed)
    } else {
        None
    }
}

impl Session {
    fn dispatch_requests(
        &mut self,
        requests: Requests<'_>,
        engine: &EngineHandle,
        version: WireVersion,
        driver_connected: bool,
        now: Instant,
    ) -> Vec<u8> {
        let routing_data = requests
            .rpc
            .iter()
            .any(|request| matches!(request.message, Request::BoneRoutingSettings))
            .then(|| {
                let captured = OwnedBoneRouting::capture(engine, driver_connected);
                let entries = captured.route_entries();
                (captured, entries)
            });
        let route_refs: Vec<BoneRouteData<'_>> = routing_data
            .as_ref()
            .map(|(_, entries)| {
                entries
                    .iter()
                    .map(|(bone, outs)| BoneRouteData {
                        bone: *bone,
                        outputs: outs.as_slice(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let routing_outputs = routing_data
            .as_ref()
            .map(|(captured, _)| captured.outputs());
        let local_ip_str = requests
            .rpc
            .iter()
            .any(|request| matches!(request.message, Request::ServerInfos))
            .then(|| engine.local_ip().map(|ip| ip.to_string()))
            .flatten();
        let checklist_data = requests
            .rpc
            .iter()
            .any(|request| matches!(request.message, Request::TrackingChecklist))
            .then(|| {
                let snap = engine.checklist_snapshot();
                let mut steps = Vec::new();
                for bit in 0u8..16 {
                    let mask = 1u32 << bit;
                    if snap.enabled_bits & mask != 0 {
                        let valid = snap.pending_bits & mask == 0;
                        steps.push((bit + 1, valid));
                    }
                }
                let ignored: Vec<u8> = Vec::new();
                (steps, ignored)
            });
        let mut canceled_resets: Vec<(Option<u32>, ResetType, Vec<u8>)> = Vec::new();
        let mut replies = Vec::with_capacity(requests.rpc.len());
        for request in requests.rpc {
            let message = match request.message {
                Request::Heartbeat => Response::Heartbeat,
                Request::Reset {
                    kind,
                    body_parts,
                    delay,
                } => {
                    self.reset_activity = true;
                    if let Some(delay_secs) = delay.filter(|d| d.is_finite() && *d > 0.0) {
                        let wait = Duration::from_secs_f32(delay_secs).min(MAX_RESET_DELAY);
                        if let Some(prev) = self.pending_reset.replace(PendingReset {
                            version,
                            tx_id: request.tx_id,
                            kind,
                            body_parts: body_parts.to_vec(),
                            due_at: now + wait,
                        }) {
                            canceled_resets.push((prev.tx_id, prev.kind, prev.body_parts));
                        }
                        Response::Reset {
                            kind,
                            status: ResetStatus::Started,
                            body_parts,
                        }
                    } else {
                        if let Some(prev) = self.pending_reset.take() {
                            canceled_resets.push((prev.tx_id, prev.kind, prev.body_parts));
                        }
                        let Some(status) = execute_reset_command(engine, version, kind, body_parts)
                        else {
                            continue;
                        };
                        Response::Reset {
                            kind,
                            status,
                            body_parts,
                        }
                    }
                }
                Request::CancelReset => {
                    self.reset_activity = true;
                    if let Some(prev) = self.pending_reset.take() {
                        canceled_resets.push((
                            request.tx_id.or(prev.tx_id),
                            prev.kind,
                            prev.body_parts,
                        ));
                    }
                    continue;
                }
                Request::AssignTracker {
                    tracker_id,
                    body_part,
                    mounting,
                    force_manual_mounting,
                    name,
                    bone_offset,
                } => {
                    let overview = engine.overview_snapshot();
                    if let Some(tracker) = overview
                        .trackers
                        .iter()
                        .find(|t| t.key.slot == u32::from(tracker_id))
                    {
                        let _ = engine.submit_command(Command::UpdateTracker(TrackerUpdate {
                            tracker: tracker.key,
                            epoch: overview.profile_epoch,
                            bone: version.bone(body_part),
                            mounting: mounting.and_then(|q| {
                                Rotation::<SensorSpace, BoneSpace>::try_from_xyzw(q).ok()
                            }),
                            fixed: (version == WireVersion::Rewrite)
                                .then_some(force_manual_mounting),
                            name: name.map(Into::into),
                            bone_offset,
                        }));
                    }
                    continue;
                }
                Request::ResetTrackerAssignments => {
                    let overview = engine.overview_snapshot();
                    let _ = engine.submit_command(Command::ResetTrackerAssignments {
                        epoch: overview.profile_epoch,
                    });
                    continue;
                }
                Request::SetPauseTracking(paused) => {
                    let _ = engine.submit_command(Command::SetPauseTracking(paused));
                    Response::TrackingPauseState { paused }
                }
                Request::TrackingPauseState => {
                    let paused = engine.overview_snapshot().tracking_paused;
                    Response::TrackingPauseState { paused }
                }
                Request::ClearMountingReset => {
                    let _ = engine.submit_command(Command::Reset(ResetKind::ClearMounting));
                    continue;
                }
                Request::AddUnknownDevice { mac_address, add } => {
                    if !mac_address.is_empty() {
                        if add {
                            let _ = engine
                                .allow_wifi_device(Some(mac_address), Duration::from_secs(60));
                        } else {
                            engine.dismiss_wifi_device(mac_address);
                        }
                    }
                    continue;
                }
                Request::ForgetDevice { mac_address } => {
                    if !mac_address.is_empty() {
                        let _ = engine.submit_command(Command::ForgetWifiDevice {
                            mac_or_host: mac_address.into(),
                        });
                    }
                    continue;
                }
                Request::ServerInfos => Response::ServerInfos {
                    local_ip: local_ip_str.as_deref(),
                },
                Request::ResetsSettings => {
                    let snap = engine.persistent_snapshot();
                    let s = snap.settings();
                    let arms_mode = match s.arms_mounting_reset_mode() {
                        "FORWARD" => 1,
                        "TPOSE_UP" | "TPOSE_DOWN" | "SIDE" => 2,
                        _ => 0,
                    };
                    let mounting_method = mounting_method_id(s.mounting_method());
                    Response::ResetsSettings {
                        reset_mounting_feet: s.reset_mounting_feet(),
                        arms_mounting_reset_mode: arms_mode,
                        yaw_reset_smooth_time: s.yaw_reset_smooth_time(),
                        save_mounting_reset: s.save_mounting_reset(),
                        reset_hmd_attitude: s.reset_hmd_attitude(),
                        mounting_method,
                    }
                }
                Request::TrackingChecklist => {
                    let Some((steps, ignored)) = checklist_data.as_ref() else {
                        continue;
                    };
                    Response::TrackingChecklist {
                        steps: steps.as_slice(),
                        ignored_steps: ignored.as_slice(),
                    }
                }
                Request::StatusSystem => Response::StatusSystem,
                Request::BoneRoutingSettings => {
                    let Some((captured, _)) = routing_data.as_ref() else {
                        continue;
                    };
                    let Some(outputs) = routing_outputs.as_ref() else {
                        continue;
                    };
                    self.subscribe_routing = true;
                    self.last_routing = Some(captured.clone());
                    Response::BoneRoutingSettings(BoneRoutingSettingsData {
                        automatic: captured.automatic,
                        routes: &route_refs,
                        outputs,
                    })
                }
                Request::DriverSettings => {
                    let current = capture_driver_settings(engine, !self.mask_fallback_settings);
                    self.subscribe_driver_settings = true;
                    self.last_driver_settings = Some(current);
                    Response::DriverSettings(current)
                }
                Request::ChangeDriverSettings(change) => {
                    let patch = match change.fallback {
                        ChangeDriverSettingsFallback::Preserve => DriverSettingsPatch {
                            enabled: Some(change.enabled),
                            send_velocity: Some(change.send_velocity),
                            ..Default::default()
                        },
                        ChangeDriverSettingsFallback::ToggleOnly(fb) => DriverSettingsPatch {
                            enabled: Some(change.enabled),
                            send_velocity: Some(change.send_velocity),
                            controller_tracking_fallback: Some(fb),
                            ..Default::default()
                        },
                        ChangeDriverSettingsFallback::Full {
                            enabled: fb,
                            pose_deadzone,
                            interpolation,
                            interpolation_range,
                        } => DriverSettingsPatch {
                            enabled: Some(change.enabled),
                            send_velocity: Some(change.send_velocity),
                            controller_tracking_fallback: Some(fb),
                            controller_tracking_fallback_pose_deadzone: Some(pose_deadzone),
                            controller_tracking_fallback_interpolation: Some(interpolation),
                            controller_tracking_fallback_interpolation_range: Some(
                                interpolation_range,
                            ),
                        },
                        ChangeDriverSettingsFallback::InvalidPartial => {
                            // Reject malformed partial writes atomically without fake success.
                            continue;
                        }
                    };
                    let applied = engine
                        .submit_command(Command::UpdateDriverSettings { epoch: None, patch })
                        .and_then(|ticket| ticket.wait_blocking());
                    if applied.is_err() {
                        continue;
                    }
                    let updated = capture_driver_settings(engine, !self.mask_fallback_settings);
                    self.last_driver_settings = Some(updated);
                    Response::DriverSettings(updated)
                }
                Request::StartTelemetry => {
                    self.telemetry_active = true;
                    let overview = engine.overview_snapshot();
                    let tracker_count = overview.trackers.len().min(usize::from(u16::MAX)) as u16;
                    let active_trackers = overview
                        .trackers
                        .iter()
                        .filter(|t| t.status.is_present())
                        .count()
                        .min(usize::from(u16::MAX))
                        as u16;
                    Response::TelemetryUpdate {
                        tracker_count,
                        active_trackers,
                    }
                }
                Request::StopTelemetry => {
                    self.telemetry_active = false;
                    continue;
                }
                Request::AutoBoneProcess { process_type } => match process_type {
                    AutoBoneProcessType::Record => {
                        let epoch = engine.overview_snapshot().profile_epoch;
                        let accepted = engine
                            .submit_command(Command::AutoBone(AutoBoneCommand::StartRecording {
                                preserve_user_height: true,
                                epoch,
                            }))
                            .is_ok();
                        if accepted {
                            self.autobone.watching = true;
                            self.autobone.next_poll = Some(now + AUTOBONE_POLL_INTERVAL);
                            self.autobone.last_status = None;
                            self.autobone.last_epoch_job = None;
                            Response::AutoBoneProcessStatus {
                                process_type: AutoBoneProcessType::Record,
                                current: 0,
                                total: 100,
                                completed: false,
                                success: true,
                                eta: -1.0,
                            }
                        } else {
                            Response::AutoBoneProcessStatus {
                                process_type: AutoBoneProcessType::Record,
                                current: u32::MAX,
                                total: u32::MAX,
                                completed: true,
                                success: false,
                                eta: -1.0,
                            }
                        }
                    }
                    AutoBoneProcessType::Process => {
                        let ab = engine.calibration_status().autobone;
                        match ab.phase {
                            AutoBonePhase::Recording => {
                                let accepted = ab.job_id.is_some_and(|job| {
                                    engine
                                        .submit_command(Command::AutoBone(
                                            AutoBoneCommand::FinishRecording { job },
                                        ))
                                        .is_ok()
                                });
                                if accepted {
                                    self.autobone.watching = true;
                                    self.autobone.next_poll = Some(now + AUTOBONE_POLL_INTERVAL);
                                    Response::AutoBoneProcessStatus {
                                        process_type: AutoBoneProcessType::Process,
                                        current: 0,
                                        total: 100,
                                        completed: false,
                                        success: true,
                                        eta: -1.0,
                                    }
                                } else {
                                    Response::AutoBoneProcessStatus {
                                        process_type: AutoBoneProcessType::Process,
                                        current: u32::MAX,
                                        total: u32::MAX,
                                        completed: true,
                                        success: false,
                                        eta: -1.0,
                                    }
                                }
                            }
                            AutoBonePhase::Processing => {
                                self.autobone.watching = true;
                                self.autobone.next_poll = Some(now + AUTOBONE_POLL_INTERVAL);
                                let (cur, tot) = ab.processing.map_or((0, 100), |p| {
                                    (u32::from(p.step), u32::from(p.total_steps.max(1)))
                                });
                                Response::AutoBoneProcessStatus {
                                    process_type: AutoBoneProcessType::Process,
                                    current: cur,
                                    total: tot,
                                    completed: false,
                                    success: true,
                                    eta: -1.0,
                                }
                            }
                            AutoBonePhase::Ready => {
                                self.autobone.watching = true;
                                self.autobone.next_poll = Some(now);
                                self.autobone.last_epoch_job = None;
                                Response::AutoBoneProcessStatus {
                                    process_type: AutoBoneProcessType::Process,
                                    current: 1,
                                    total: 1,
                                    completed: true,
                                    success: true,
                                    eta: 0.0,
                                }
                            }
                            AutoBonePhase::Idle | AutoBonePhase::Failed => {
                                Response::AutoBoneProcessStatus {
                                    process_type: AutoBoneProcessType::Process,
                                    current: u32::MAX,
                                    total: u32::MAX,
                                    completed: true,
                                    success: false,
                                    eta: -1.0,
                                }
                            }
                        }
                    }
                    AutoBoneProcessType::Save | AutoBoneProcessType::None => {
                        Response::AutoBoneProcessStatus {
                            process_type,
                            current: u32::MAX,
                            total: u32::MAX,
                            completed: true,
                            success: false,
                            eta: -1.0,
                        }
                    }
                },
                Request::AutoBoneStopRecording => {
                    let ab = engine.calibration_status().autobone;
                    if ab.phase == AutoBonePhase::Recording
                        && let Some(job) = ab.job_id
                        && engine
                            .submit_command(Command::AutoBone(AutoBoneCommand::FinishRecording {
                                job,
                            }))
                            .is_ok()
                    {
                        self.autobone.watching = true;
                        self.autobone.next_poll = Some(now + AUTOBONE_POLL_INTERVAL);
                    }
                    continue;
                }
                Request::AutoBoneCancelRecording => {
                    let ab = engine.calibration_status().autobone;
                    if let Some(job) = ab.job_id {
                        let _ = engine
                            .submit_command(Command::AutoBone(AutoBoneCommand::Cancel { job }));
                    }
                    self.autobone.watching = false;
                    self.autobone.next_poll = None;
                    Response::AutoBoneProcessStatus {
                        process_type: AutoBoneProcessType::Record,
                        current: u32::MAX,
                        total: u32::MAX,
                        completed: true,
                        success: false,
                        eta: -1.0,
                    }
                }
                Request::AutoBoneApply => {
                    let ab = engine.calibration_status().autobone;
                    if ab.phase == AutoBonePhase::Ready
                        && let Some(job) = ab.job_id
                    {
                        let epoch = engine.overview_snapshot().profile_epoch;
                        let _ = engine.submit_command(Command::AutoBone(AutoBoneCommand::Apply {
                            job,
                            epoch,
                        }));
                    }
                    continue;
                }
                Request::Settings
                | Request::ChangeSettings
                | Request::StartWifiProvisioning { .. }
                | Request::StopWifiProvisioning => continue,
            };
            replies.push(RpcResponse {
                reply_to: request.tx_id,
                message,
            });
        }
        for &(tx_id, kind, ref parts) in &canceled_resets {
            replies.push(RpcResponse {
                reply_to: tx_id,
                message: Response::Reset {
                    kind,
                    status: ResetStatus::Canceled,
                    body_parts: parts.as_slice(),
                },
            });
        }
        let mut feeds: Vec<(u8, DataFeedConfig)> = Vec::new();
        let mut start_idx = 0usize;
        let mut poll_idx = 0usize;
        for request in requests.feeds {
            match request {
                FeedRequest::PollDataFeed => {
                    let config = requests
                        .poll_configs
                        .get(poll_idx)
                        .copied()
                        .unwrap_or_else(|| DataFeedConfig::full(0));
                    poll_idx += 1;
                    feeds.push((0, config));
                }
                FeedRequest::StartDataFeed { count } => {
                    let intervals = requests
                        .feed_intervals_ms
                        .get(start_idx)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let configs = requests
                        .feed_configs
                        .get(start_idx)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    start_idx += 1;
                    self.active_feeds.clear();
                    for i in 0..count {
                        let ms = intervals.get(usize::from(i)).copied().unwrap_or(0);
                        let config = configs
                            .get(usize::from(i))
                            .copied()
                            .unwrap_or_else(|| DataFeedConfig::full(ms));
                        let interval = Duration::from_millis(u64::from(ms)).max(MIN_FEED_INTERVAL);
                        feeds.push((i as u8, config));
                        self.active_feeds.push(ActiveFeed {
                            index: i as u8,
                            interval,
                            next_due: now + interval,
                            config,
                        });
                    }
                }
                FeedRequest::CloseDataFeed => {
                    self.active_feeds.clear();
                }
            }
        }
        if feeds.is_empty() {
            return if replies.is_empty() {
                Vec::new()
            } else {
                solarxr::encode_responses(version, &replies, &[], [], None)
            };
        }
        encode_feed_update(version, &replies, &feeds, engine)
    }
}

fn mounting_method_id(method: MountingMethod) -> u8 {
    match method {
        MountingMethod::Unknown => 0,
        MountingMethod::Manual => 1,
        MountingMethod::Pose => 2,
        MountingMethod::Step => 3,
    }
}

fn encode_feed_update(
    version: WireVersion,
    replies: &[RpcResponse<'_>],
    feeds: &[(u8, DataFeedConfig)],
    engine: &EngineHandle,
) -> Vec<u8> {
    let overview = engine.overview_snapshot();
    let settings = (version == WireVersion::Rewrite
        && feeds.iter().any(|(_, feed)| {
            feed.data_mask
                .and_then(|mask| mask.tracker_data)
                .is_some_and(|mask| mask.info)
        }))
    .then(|| engine.persistent_snapshot());
    engine.with_latest_pose(|pose| {
        let trackers: Vec<TrackerData<'_>> = overview
            .trackers
            .iter()
            .filter_map(|tracker| {
                let id = u16::try_from(tracker.key.slot).ok()?;
                let bone = pose
                    .zip(tracker.assigned_bone)
                    .filter(|_| tracker.status.is_present())
                    .map(|(pose, bone)| &pose.bones[bone.index()]);
                let name = match &tracker.identity {
                    TrackerIdentity::Persistent(id) => Cow::Owned(id.to_string()),
                    TrackerIdentity::Ephemeral { name, .. } => Cow::Borrowed(name.as_ref()),
                };
                let config = match &tracker.identity {
                    TrackerIdentity::Persistent(_) => settings
                        .as_ref()
                        .and_then(|s| s.devices().tracker_by_key(&name)),
                    TrackerIdentity::Ephemeral { .. } => None,
                };
                Some(TrackerData {
                    id,
                    status: match tracker.status {
                        TrackerStatus::Active(ActiveStatus::Ok) => 2,
                        TrackerStatus::Active(ActiveStatus::Sleeping)
                            if version == WireVersion::Rewrite =>
                        {
                            7
                        }
                        TrackerStatus::Active(ActiveStatus::Sleeping | ActiveStatus::TimedOut) => 6,
                        TrackerStatus::Occluded => 5,
                        TrackerStatus::Disconnected => 1,
                        TrackerStatus::Busy => 3,
                        TrackerStatus::Error => 4,
                    },
                    is_imu: matches!(
                        tracker.identity,
                        TrackerIdentity::Persistent(
                            HardwareTrackerId::Udp { .. }
                                | HardwareTrackerId::HidRadio { .. }
                                | HardwareTrackerId::HidRadioV3 { .. }
                        )
                    ),
                    name,
                    custom_name: config
                        .and_then(|c| c.custom_name.as_deref())
                        .map(Cow::Borrowed),
                    assigned_bone: tracker.assigned_bone,
                    mounting_orientation: tracker
                        .mounting_orientation
                        .or_else(|| config.map(|c| c.mounting_orientation)),
                    mounting_reset_orientation: tracker.mounting_reset_orientation.or_else(|| {
                        config
                            .filter(|_| !tracker.mounting_fixed)?
                            .mounting_reset_orientation
                    }),
                    force_manual_mounting: tracker.mounting_fixed,
                    last_mounting_method: mounting_method_id(tracker.last_mounting_method),
                    magnetometer: tracker
                        .hardware
                        .as_ref()
                        .filter(|meta| meta.has_mag)
                        .map_or(0, |meta| 1 + u8::from(meta.mag_enabled)),
                    bone_offset: tracker
                        .bone_offset
                        .or_else(|| config?.bone_offsets.get(&tracker.assigned_bone?).copied()),
                    tps: tracker.tps,
                    temperature: tracker.temp_c,
                    battery_pct: tracker.battery_pct,
                    battery_volts: tracker.battery_volts,
                    raw_rotation: tracker.rotation_xyzw,
                    linear_acceleration: tracker.accel_mps2,
                    position: tracker.position_m.or_else(|| bone.map(|bone| bone.head.0)),
                    adjusted_rotation: bone.map(|bone| bone.rotation.xyzw()),
                })
            })
            .collect();
        solarxr::encode_responses_with_configs(version, replies, feeds, &trackers, pose)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_pose_clock_preserves_snapshot_spacing_in_one_receive_burst() {
        let epoch = 10_000_000_000;
        let captured_at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(2)));
        let received_at = Instant::now();
        let mut clock = DriverPoseClock::default();
        let mut velocity = DriverVelocityTracker::default();
        let mut accel = Vector::ZERO;
        for tick in 0..=6u64 {
            let elapsed = Duration::from_millis(500 + tick * 25);
            let sample = DriverPoseMeta {
                retrieved_at_ns: epoch + elapsed.as_nanos() as u64,
                reference_generation: 4,
            };
            let DriverPoseTiming::Pose { at, gap } =
                clock.observe(Some(sample), captured_at, epoch)
            else {
                panic!("fresh snapshot {tick} was rejected");
            };
            assert_eq!(at.0.as_duration(), elapsed);
            assert!(!gap);
            let age = captured_at.0.as_duration() - at.0.as_duration();
            accel = velocity
                .observe(received_at - age, [0.0, 0.0, 0.15 * tick as f32])
                .unwrap();
        }
        assert!(accel.0[0] > 3.5 && accel.0[0] <= 6.0, "{accel:?}");
    }

    #[test]
    fn driver_pose_clock_rejects_skew_and_duplicates_and_signals_reference_gaps() {
        let epoch = 10_000_000_000;
        let captured_at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(2)));
        let mut clock = DriverPoseClock::default();
        let sample = DriverPoseMeta {
            retrieved_at_ns: epoch + 1_000_000_000,
            reference_generation: 3,
        };
        let expected = PoseTime(MonoTime::from_elapsed(Duration::from_secs(1)));
        assert_eq!(
            clock.observe(Some(sample), captured_at, epoch),
            DriverPoseTiming::Pose {
                at: expected,
                gap: false
            }
        );
        assert_eq!(
            clock.observe(Some(sample), captured_at, epoch),
            DriverPoseTiming::Stale
        );
        assert_eq!(
            clock.observe(
                Some(DriverPoseMeta {
                    retrieved_at_ns: sample.retrieved_at_ns - 1,
                    ..sample
                }),
                captured_at,
                epoch
            ),
            DriverPoseTiming::Stale
        );
        assert_eq!(
            clock.observe(
                Some(DriverPoseMeta {
                    reference_generation: 4,
                    ..sample
                }),
                captured_at,
                epoch
            ),
            DriverPoseTiming::Pose {
                at: expected,
                gap: true
            }
        );
        assert_eq!(
            clock.observe(None, captured_at, epoch),
            DriverPoseTiming::Pose {
                at: PoseTime(captured_at.0),
                gap: true
            }
        );
        assert_eq!(
            clock.observe(None, captured_at, epoch),
            DriverPoseTiming::Pose {
                at: PoseTime(captured_at.0),
                gap: false
            }
        );
        for retrieved_at_ns in [0, epoch - 1, epoch + 2_000_000_001] {
            assert_eq!(
                clock.observe(
                    Some(DriverPoseMeta {
                        retrieved_at_ns,
                        ..sample
                    }),
                    captured_at,
                    epoch
                ),
                DriverPoseTiming::Invalid
            );
        }
    }

    #[test]
    fn velocity_tracker_rejects_microsecond_ipc_bursts_and_settles_to_zero() {
        let mut tracker = DriverVelocityTracker::default();
        let t0 = Instant::now();

        // Initial packet anchors at zero acceleration.
        assert_eq!(
            tracker.observe(t0, [0.001, -0.002, 0.0005]),
            Some(Vector::ZERO)
        );

        // Queued 414 Hz poses drained from one IPC socket read (`dt = 4..28 µs`) must NOT
        // divide float jitter by microseconds to produce ~74 m/s² spikes.
        for step in 1..=8u64 {
            let jitter = (step as f32) * 0.0004;
            let accel = tracker
                .observe(
                    t0 + Duration::from_micros(step * 4),
                    [0.001 + jitter, -0.002 - jitter, 0.0005 + jitter],
                )
                .unwrap();
            assert_eq!(accel.0, [0.0, 0.0, 0.0]);
        }

        // Stationary 414 Hz updates over 200 ms with ±2 mm/s wireless pose jitter stay at exact 0.
        for tick in 1..=80u64 {
            let sign = if tick % 2 == 0 { 1.0 } else { -1.0 };
            let accel = tracker
                .observe(
                    t0 + Duration::from_micros(tick * 2_400),
                    [0.002 * sign, -0.0015 * sign, 0.002 * sign],
                )
                .unwrap();
            assert_eq!(accel.0, [0.0, 0.0, 0.0]);
        }

        // Real physical acceleration along OpenVR Z (6.0 m/s² -> remapped X) builds smoothly
        // across 25 ms windows and remains bounded.
        let base = t0 + Duration::from_millis(250);
        let _ = tracker.observe(base, [0.0, 0.0, 0.0]);
        let mut latest = [0.0f32; 3];
        for step in 1..=6u32 {
            latest = tracker
                .observe(
                    base + Duration::from_millis(u64::from(step) * 25),
                    [0.0, 0.0, 0.15 * (step as f32)],
                )
                .unwrap()
                .0;
        }
        assert!(
            latest[0] > 3.5 && latest[0] <= 6.0,
            "unexpected remapped X accel: {latest:?}"
        );
        assert!(latest[1].abs() < 1e-5 && latest[2].abs() < 1e-5);
    }

    #[test]
    fn start_and_close_data_feed_schedule_and_clear_periodic_updates() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_solarxr_feed_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = crate::RunningServer::start(crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let mut session = Session::default();

        // Real StartDataFeed bundle (interval = 20ms, 2 feeds) + CloseDataFeed bundle.
        let mut start_only = Vec::new();
        let hex = "04000000b6ffffff0400000002000000300000000c00000008000c0007000800080000000000000204000000deffffff040000000000000008000e000700080008000000000000020c00000000000600080004000600000004000000020000001c0000000c00000000000600060004000600000015000600080006000600000000001400";
        for i in (0..hex.len()).step_by(2) {
            start_only.push(u8::from_str_radix(&hex[i..i + 2], 16).unwrap());
        }
        // First inspect `decode_requests` on a StartDataFeed bundle without the trailing CloseDataFeed.
        let parsed = solarxr::decode_requests(&start_only).unwrap();
        assert_eq!(parsed.feed_intervals_ms, vec![vec![20, 21]]);
        // Dispatching start+close clears active feeds.
        let _ = session.handle_bundle(&start_only, &engine);
        assert!(session.next_feed_wait(Instant::now()).is_none());

        // Manually seed active feeds via dispatch_requests on a StartDataFeed-only request to test polling.
        let requests = solarxr::Requests {
            version: Some(WireVersion::Rewrite),
            rpc: Vec::new(),
            feeds: vec![FeedRequest::StartDataFeed { count: 2 }],
            feed_intervals_ms: vec![vec![25, 50]],
            feed_configs: vec![vec![DataFeedConfig::full(25), DataFeedConfig::full(50)]],
            poll_configs: Vec::new(),
            driver: Vec::new(),
        };
        let initial = session.dispatch_requests(
            requests,
            &engine,
            WireVersion::Rewrite,
            false,
            Instant::now(),
        );
        assert!(!initial.is_empty());
        assert!(session.next_feed_wait(Instant::now()).is_some());

        let t_future = Instant::now() + Duration::from_millis(30);
        let due_one = session.poll_due_feeds(&engine, t_future);
        assert!(!due_one.is_empty());
        let t_later = Instant::now() + Duration::from_millis(60);
        let due_two = session.poll_due_feeds(&engine, t_later);
        assert!(!due_two.is_empty());

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tracking_pause_state_and_nonblocking_delayed_reset_with_cancel() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_solarxr_rpc_pause_reset_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = crate::RunningServer::start(crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let mut session = Session::default();

        // TrackingPauseStateRequest returns a non-empty TrackingPauseStateResponse.
        let pause_req = solarxr::encode_tracking_pause_state_request(Some(7));
        let pause_resp = session.handle_bundle(&pause_req, &engine);
        assert!(!pause_resp.is_empty());

        // Delayed reset must return immediately (nonblocking) and schedule a pending reset.
        let t0 = Instant::now();
        let reset_req = solarxr::encode_reset_request(Some(9), ResetType::Yaw, &[], Some(2.0));
        let started = session.handle_bundle_at(&reset_req, &engine, false, t0);
        assert!(!started.is_empty());
        assert!(session.next_feed_wait(t0).is_some());

        // Canceling the pending reset emits a Canceled response and clears the timer.
        let cancel_req = solarxr::encode_cancel_reset_request(Some(10));
        let canceled = session.handle_bundle_at(&cancel_req, &engine, false, t0);
        assert!(!canceled.is_empty());
        assert!(session.next_feed_wait(t0).is_none());

        // A second delayed reset finishes when polled past due_at.
        let _ = session.handle_bundle_at(&reset_req, &engine, false, t0);
        assert!(
            session
                .poll_due_with_driver(&engine, false, t0 + Duration::from_millis(500))
                .is_empty()
        );
        let finished = session.poll_due_with_driver(&engine, false, t0 + Duration::from_secs(3));
        assert!(!finished.is_empty());
        assert!(
            session
                .next_feed_wait(t0 + Duration::from_secs(3))
                .is_none()
        );

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn routing_server() -> (std::path::PathBuf, crate::RunningServer) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_solarxr_routing_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let server = crate::RunningServer::start(crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        (dir, server)
    }

    fn handshake(name: &str, extensions: DriverExtensions) -> Vec<u8> {
        solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::HandshakeRequest {
                driver_name: name,
                bone_mask: Some(BoneMask::all()),
                extensions,
            },
        }])
    }

    #[test]
    fn driver_settings_mask_only_unnegotiated_driver_replies_and_pushes() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let mut gui = Session::default();
        let mut driver = Session::default();
        let fallback = |payload: Vec<u8>| {
            solarxr::decode_driver_settings_responses(&payload).unwrap()[0]
                .1
                .controller_tracking_fallback
        };
        let mut settings = capture_driver_settings(&engine, true);
        settings.controller_tracking_fallback = true;
        let enable = solarxr::encode_change_driver_settings_request(Some(1), settings);
        assert!(fallback(gui.handle_bundle(&enable, &engine)));

        peer.handle_incoming(
            &handshake("SteamVR", DriverExtensions::NONE),
            &engine,
            |_| false,
        );
        assert_eq!(peer.driver_name(), Some("SteamVR"));
        driver.set_allow_fallback_settings(peer.exposes_fallback_settings());
        let query = solarxr::encode_driver_settings_request(Some(2));
        assert!(!fallback(
            driver.handle_bundle_with_driver(&query, &engine, true)
        ));
        assert!(fallback(gui.handle_bundle(&query, &engine)));

        let change = solarxr::encode_legacy_change_driver_settings_request(
            Some(3),
            true,
            !settings.send_velocity,
        );
        assert!(!fallback(
            driver.handle_bundle_with_driver(&change, &engine, true)
        ));
        assert!(fallback(gui.poll_due_feeds(&engine, Instant::now())));
        assert!(fallback(gui.handle_bundle(&enable, &engine)));
        assert!(!fallback(driver.poll_due_with_driver(
            &engine,
            true,
            Instant::now()
        )));
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn driver_peer_gates_reduced_arms_by_extension_and_controller_dependency() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let mut settings = capture_driver_settings(&engine, true);
        settings.controller_tracking_fallback = true;
        let mut frame = FallbackFrameMeta {
            left_reduced: FallbackReducedHandMeta {
                chain_tier: FallbackChainTier::TwoImuArm,
                availability: FallbackHandAvailability::Ready,
                source_epoch: 7,
                has_torso_observation: true,
                ..Default::default()
            },
            fallback_arms: [Some(Default::default()); 2],
            ..Default::default()
        };
        frame.left.availability = FallbackHandAvailability::MissingHandImu;
        let send = |peer: &mut DriverPeer, sequence, frame: &FallbackFrameMeta| {
            let mut outgoing = Vec::new();
            peer.append_skeleton(
                &engine,
                settings,
                (sequence, PoseTime(MonoTime::ZERO), None),
                BoneMask::all(),
                frame,
                &mut outgoing,
            );
            let messages =
                solarxr::decode_driver_messages(&solarxr::encode_driver_messages(&outgoing))
                    .unwrap();
            let solarxr::DecodedDriverMessage::FallbackEligibilityUpdate(update) =
                &messages[0].message
            else {
                panic!("expected eligibility change");
            };
            let solarxr::DecodedDriverMessage::SkeletonUpdate {
                fallback_arms,
                fallback_hands,
                sync,
                ..
            } = &messages[1].message
            else {
                panic!("expected matching skeleton");
            };
            assert_eq!(sync.unwrap().fallback_revision, update.revision);
            assert_eq!(
                update.left.availability,
                FallbackAvailability::MissingHandImu
            );
            assert!(update.left.calibration_ticket.is_none());
            assert!(fallback_hands.is_empty());
            (*update, fallback_arms.clone())
        };
        let v1 = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
        peer.handle_incoming(&handshake("SteamVR", v1), &engine, |_| false);
        let (legacy, arms) = send(&mut peer, 1, &frame);
        assert!(legacy.left_reduced.is_none() && legacy.right_reduced.is_none());
        assert!(arms.is_empty());

        let ext = DriverExtensions::slimevr_rust(
            DRIVER_EXT_FALLBACK_V1 | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION,
        );
        peer.handle_incoming(&handshake("SteamVR", ext), &engine, |_| false);
        let add = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: Some(1),
            message: DriverRequest::AddTrackerRequest {
                hardware_identifier: "LHR-CTRL-R",
                display_name: None,
                manufacturer: None,
                body_part: 1,
            },
        }]);
        peer.handle_incoming(&add, &engine, |_| false);
        frame.left_reduced.dependency_driver_channels[0] =
            Some(peer.trackers.values().next().unwrap().channel);
        let (ready, arms) = send(&mut peer, 2, &frame);
        assert_eq!(
            ready.left_reduced,
            Some(solarxr::ReducedHandEligibility {
                chain_tier: FallbackChainTier::TwoImuArm,
                availability: FallbackAvailability::Ready,
                source_epoch: 7,
                has_torso_observation: true,
            })
        );
        assert_eq!(arms.len(), 1);
        assert_eq!(arms[0].side, 0);
        let status = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::FallbackStatusUpdate(solarxr::FallbackStatusUpdateData {
                left: solarxr::HandRuntimeStatus {
                    active_mode: solarxr::FallbackActiveMode::TwoImuAnchored,
                    ..Default::default()
                },
                right: solarxr::HandRuntimeStatus {
                    controller_hardware_id: Some("LHR-CTRL-R"),
                    ..Default::default()
                },
                ..Default::default()
            }),
        }]);
        peer.handle_incoming(&status, &engine, |_| false);
        assert_eq!(
            engine.driver_fallback_status().left.active_mode,
            solarxr::FallbackActiveMode::TwoImuAnchored
        );
        let (blocked, arms) = send(&mut peer, 3, &frame);
        assert!(blocked.revision > ready.revision);
        let reduced = blocked.left_reduced.unwrap();
        assert_eq!(reduced.chain_tier, FallbackChainTier::None);
        assert_eq!(
            reduced.availability,
            FallbackAvailability::DependsOnController
        );
        assert!(arms.is_empty());
        assert_eq!(
            engine.driver_fallback_status().left.reduced_availability,
            FallbackHandAvailability::DependsOnController
        );
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejected_rehandshake_clears_negotiated_driver() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let ext = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
        for (name, status) in [
            (" ", HandshakeStatus::RejectedUnnamed),
            ("SteamVR", HandshakeStatus::RejectedDisabled),
        ] {
            peer.handle_incoming(&handshake("SteamVR", ext), &engine, |_| false);
            assert!(peer.negotiated_extensions.has_fallback_v1());
            if status == HandshakeStatus::RejectedDisabled {
                let disable =
                    solarxr::encode_legacy_change_driver_settings_request(None, false, false);
                Session::default().handle_bundle(&disable, &engine);
            }
            let reply = peer.handle_incoming(&handshake(name, ext), &engine, |_| false);
            assert_eq!(
                solarxr::decode_driver_messages(&reply).unwrap()[0].message,
                solarxr::DecodedDriverMessage::HandshakeResponse {
                    status,
                    extensions: DriverExtensions::NONE,
                }
            );
            assert!(peer.driver_name().is_none());
            assert!(peer.bone_mask.is_none());
            assert!(peer.session.is_none());
            assert_eq!(peer.negotiated_extensions, DriverExtensions::NONE);
            assert!(engine.driver_fallback_status().peer_id.is_none());
        }
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn skeletal_hands_update_segments_and_withdraw_without_a_pose() {
        let mut routes = [0; BONE_COUNT];
        routes[Bone::LeftHand.index()] = ROUTE_DRIVER;
        routes[Bone::RightHand.index()] = ROUTE_DRIVER;
        let previous = [0xffff, 0x0004];
        let mixed = routed_hand_coverage(Some([0x8008, 0x0010]), previous, &routes, true);
        assert_eq!(mixed, [0x8008, 0x0010]);
        assert_eq!(
            routed_hand_coverage(Some([0x8000, 0]), mixed, &routes, true),
            [0; 2]
        );
        assert_eq!(routed_hand_coverage(None, mixed, &routes, false), [0; 2]);
        routes[Bone::LeftHand.index()] = ROUTE_VMC;
        let right = routed_hand_coverage(None, mixed, &routes, true);
        assert_eq!(right, [0, 0x0010]);
        routes[Bone::LeftHand.index()] = ROUTE_DRIVER;
        assert_eq!(routed_hand_coverage(None, right, &routes, true), right);
    }

    #[test]
    fn native_hands_use_saved_physical_fingers_without_live_trackers() {
        let mut devices = dangofbt_state::DevicesConfig::default();
        let mut routes = [0; BONE_COUNT];
        routes[Bone::LeftHand.index()] = ROUTE_DRIVER;
        routes[Bone::RightHand.index()] = ROUTE_DRIVER;
        let assign = |devices: &mut dangofbt_state::DevicesConfig, id: &str, bone| {
            devices.set_assignment(&id.parse().unwrap(), Some(bone));
        };
        assign(&mut devices, "driver:controller", Bone::LeftThumbDistal);
        assign(&mut devices, "hid:001122334455", Bone::RightHand);
        assert_eq!(configured_native_hands(&devices, &[], &routes), 0);
        assign(&mut devices, "udp:glove:1", Bone::RightLittleDistal);
        assert_eq!(configured_native_hands(&devices, &[], &routes), 2);
        assign(&mut devices, "hid:001122334455", Bone::LeftThumbMetacarpal);
        assert_eq!(configured_native_hands(&devices, &[], &routes), 3);
        routes[Bone::RightHand.index()] = ROUTE_VMC;
        assert_eq!(configured_native_hands(&devices, &[], &routes), 1);
    }

    #[test]
    fn native_hands_follow_session_assignments_routes_and_negotiated_peer_lifetime() {
        use dangofbt_domain::{EphemeralOrigin, TransportOrigin};

        let (dir, server) = routing_server();
        let engine = server.handle();
        let epoch = engine.overview_snapshot().profile_epoch;
        let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
        let route = |bone, enabled| {
            apply(Command::SetBoneRouting {
                bones: Box::new([bone]),
                output: StateRoutingOutput::Driver,
                enabled,
                epoch,
            });
        };
        let set = |key: &str, enabled: bool| {
            apply(Command::SetEngineSetting {
                key: key.into(),
                json: enabled.to_string().into(),
            });
        };
        let registry = Arc::new(DriverRegistry::new());
        let connect = |name, flags| {
            let mut peer = DriverPeer::with_registry_and_extensions(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::clone(&registry),
                true,
            );
            let request = handshake(name, DriverExtensions::dangofbt(flags));
            peer.handle_incoming(&request, &engine, |_| false);
            peer
        };
        let poll = |peer: &mut DriverPeer| {
            let bytes = peer.poll_outgoing(&engine);
            if bytes.is_empty() {
                return None;
            }
            solarxr::decode_driver_messages(&bytes)
                .unwrap()
                .into_iter()
                .find_map(|m| match m.message {
                    solarxr::DecodedDriverMessage::NativeHandConfig { sides } => Some(sides),
                    _ => None,
                })
        };
        let report = |peer: &mut DriverPeer, missing| {
            let payload = solarxr::encode_driver_requests(&[DriverIncoming {
                tx_id: None,
                message: DriverRequest::NativeHandStatus { missing },
            }]);
            peer.handle_incoming(&payload, &engine, |_| false);
        };
        let flags = solarxr::DRIVER_EXT_SKELETAL_HANDS_V1 | solarxr::DRIVER_EXT_NATIVE_HANDS_V1;
        apply(Command::CreateProfile {
            user: false,
            name: "no-hands".into(),
        });
        route(Bone::RightHand, true);
        let mut peer = connect("SteamVR", flags);
        peer.bone_mask = None;
        assert_eq!(poll(&mut peer), Some(0));
        peer.bone_mask = Some(BoneMask::all());
        let initial = peer.poll_outgoing(&engine);
        assert!(
            !solarxr::decode_bone_routing_responses(&initial)
                .unwrap()
                .is_empty()
        );
        let hid = server.mint_ingress(TransportOrigin::HidV3);
        let session = hid.open_session().unwrap();
        for i in 1..=2 {
            hid.push_lifecycle(IngressEvent::TrackerRegistered {
                channel: LiveChannel {
                    session,
                    channel: ChannelIndex(i),
                },
                identity: TrackerIdentity::Ephemeral {
                    origin: EphemeralOrigin::SessionOnlyHardware,
                    name: format!("sensor-{i}").into(),
                },
                meta: TrackerHardwareMeta::default(),
            })
            .unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        let rows = loop {
            let overview = engine.overview_snapshot();
            if overview.trackers.len() == 2 {
                break overview;
            }
            assert!(Instant::now() < deadline, "expected session trackers");
            std::thread::sleep(Duration::from_millis(2));
        };
        let assign = |index: usize, bone| {
            apply(Command::AssignTracker {
                tracker: rows.trackers[index].key,
                epoch,
                bone,
            });
        };
        assign(0, Some(Bone::LeftThumbDistal));
        assert_eq!(poll(&mut peer), None);
        route(Bone::LeftHand, true);
        assert_eq!(poll(&mut peer), Some(1));
        assign(1, Some(Bone::RightIndexIntermediate));
        assert_eq!(poll(&mut peer), Some(3));
        let mut legacy = connect("legacy", solarxr::DRIVER_EXT_SKELETAL_HANDS_V1);
        assert_eq!(poll(&mut legacy), None);
        report(&mut legacy, 3);
        assert_eq!(engine.native_hand_missing(), 0);
        report(&mut peer, 1);
        let mut second = connect("second", flags);
        assert_eq!(poll(&mut second), Some(3));
        report(&mut second, 2);
        assert_eq!(engine.native_hand_missing(), 3);
        drop(second);
        assert_eq!(engine.native_hand_missing(), 1);
        apply(Command::SetPauseTracking(true));
        assert_eq!(poll(&mut peer), None);
        assert_eq!(engine.native_hand_missing(), 1);
        report(&mut peer, 3);
        route(Bone::LeftHand, false);
        assert_eq!(poll(&mut peer), Some(2));
        assert_eq!(engine.native_hand_missing(), 2);
        set("driverTrackerOutput", false);
        assert_eq!(poll(&mut peer), Some(0));
        report(&mut peer, 3);
        assert_eq!(engine.native_hand_missing(), 0);
        set("driverTrackerOutput", true);
        assert_eq!(poll(&mut peer), Some(2));
        assign(1, None);
        assert_eq!(poll(&mut peer), Some(0));
        route(Bone::LeftHand, true);
        assert_eq!(poll(&mut peer), Some(1));
        report(&mut peer, 1);
        apply(Command::SwitchSettingsProfile("no-hands".into()));
        assert_eq!(poll(&mut peer), Some(0));
        assert_eq!(engine.native_hand_missing(), 0);
        apply(Command::SwitchSettingsProfile("default".into()));
        assert_eq!(poll(&mut peer), Some(1));
        report(&mut peer, 1);
        set("driverEnabled", false);
        assert_eq!(poll(&mut peer), None);
        assert_eq!(peer.driver_name(), None);
        assert_eq!(engine.native_hand_missing(), 0);
        let mut cold = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(TransportOrigin::Driver),
            Arc::clone(&registry),
            true,
        );
        assert!(matches!(
            solarxr::decode_driver_messages(&cold.poll_outgoing(&engine)).unwrap()[0].message,
            solarxr::DecodedDriverMessage::HandshakeResponse {
                status: HandshakeStatus::RejectedDisabled,
                ..
            }
        ));
        assert!(cold.poll_outgoing(&engine).is_empty());
        set("driverEnabled", true);
        assert!(matches!(
            solarxr::decode_driver_messages(&cold.poll_outgoing(&engine)).unwrap()[0].message,
            solarxr::DecodedDriverMessage::HandshakeAvailable
        ));
        drop(cold);
        drop(legacy);
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn skeletal_hands_require_negotiation_a_live_finger_and_the_matching_hand_route() {
        use solarxr::DecodedDriverMessage::{SkeletalHands, SkeletonUpdate};

        let (dir, server) = routing_server();
        let engine = server.handle();
        let epoch = engine.latest_overview().profile_epoch;
        let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
        let route = |bone, enabled| {
            apply(Command::SetBoneRouting {
                bones: Box::new([bone]),
                output: StateRoutingOutput::Driver,
                enabled,
                epoch,
            });
        };
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let connect = |peer: &mut DriverPeer, extensions| {
            let request = solarxr::encode_driver_requests(&[DriverIncoming {
                tx_id: None,
                message: DriverRequest::HandshakeRequest {
                    driver_name: "SteamVR",
                    bone_mask: Some(BoneMask {
                        body_part: true,
                        orientation: true,
                        tail_position: true,
                        ..BoneMask::default()
                    }),
                    extensions,
                },
            }]);
            peer.handle_incoming(&request, &engine, |_| false);
        };
        let poll = |peer: &mut DriverPeer| {
            let bytes = peer.poll_outgoing(&engine);
            if bytes.is_empty() {
                Vec::new()
            } else {
                solarxr::decode_driver_messages(&bytes).unwrap()
            }
        };
        let sides = |messages: &[solarxr::DecodedDriverOutgoing]| {
            messages.iter().find_map(|m| match m.message {
                SkeletalHands { sides, .. } => Some(sides),
                _ => None,
            })
        };
        let ext = DriverExtensions::dangofbt(solarxr::DRIVER_EXT_SKELETAL_HANDS_V1);
        route(Bone::RightHand, true);
        connect(&mut peer, ext);
        assert_eq!(sides(&poll(&mut peer)), Some(0));

        let hid = server.mint_ingress(dangofbt_domain::TransportOrigin::HidV3);
        let channel = LiveChannel {
            session: hid.open_session().unwrap(),
            channel: ChannelIndex(1),
        };
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [7; 8],
            }),
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
        let now = hid.now();
        hid.try_push_sample(
            channel,
            RawSample {
                captured_at: now,
                pose_time: PoseTime(now.0),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.1, 0.995])),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let tracker = loop {
            if let Some(row) = engine.overview_snapshot().trackers.first()
                && row.rotation_xyzw.is_some()
            {
                break row.key;
            }
            assert!(Instant::now() < deadline, "expected a live HID finger");
            std::thread::sleep(Duration::from_millis(2));
        };
        apply(Command::AssignTracker {
            tracker,
            epoch,
            bone: Some(Bone::LeftThumbDistal),
        });
        assert_eq!(sides(&poll(&mut peer)), None);
        route(Bone::LeftHand, true);
        loop {
            let messages = poll(&mut peer);
            if let Some(index) = messages.iter().position(|m| {
                matches!(
                    m.message,
                    SkeletalHands {
                        sides: 1,
                        coverage: [4, 0]
                    }
                )
            }) {
                assert!(messages[index + 1..].iter().any(|m| matches!(&m.message,
                    SkeletonUpdate { bones, .. } if bones.iter().any(|b|
                        b.bone == Bone::LeftThumbDistal && b.head.is_some() && b.rotation.is_some()))));
                break;
            }
            assert!(Instant::now() < deadline, "expected left thumb geometry");
            std::thread::sleep(Duration::from_millis(2));
        }
        apply(Command::AssignTracker {
            tracker,
            epoch,
            bone: Some(Bone::LeftIndexProximal),
        });
        loop {
            let messages = poll(&mut peer);
            if let Some(index) = messages.iter().position(|m| {
                matches!(
                    m.message,
                    SkeletalHands {
                        sides: 1,
                        coverage: [8, 0]
                    }
                )
            }) {
                assert!(
                    messages[index + 1..]
                        .iter()
                        .any(|m| matches!(m.message, SkeletonUpdate { .. }))
                );
                break;
            }
            assert!(
                Instant::now() < deadline,
                "expected changed coverage on the same side"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        route(Bone::LeftHand, false);
        assert_eq!(sides(&poll(&mut peer)), Some(0));
        route(Bone::LeftHand, true);
        connect(&mut peer, DriverExtensions::NONE);
        assert_eq!(sides(&poll(&mut peer)), None);
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn driver_peer_retracts_virtual_trackers_without_losing_input_or_fallback() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
        let set = |key: &str, value: bool| {
            apply(Command::SetEngineSetting {
                key: key.into(),
                json: value.to_string().into(),
            });
        };
        set("automaticRouting", false);
        apply(Command::SetBoneRouting {
            bones: Box::new([Bone::Hip]),
            output: StateRoutingOutput::Driver,
            enabled: true,
            epoch: engine.latest_overview().profile_epoch,
        });
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let handshake = handshake(
            "SteamVR",
            DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1),
        );
        peer.handle_incoming(&handshake, &engine, |_| false);
        let hip_active = |payload: &[u8]| {
            let routing = solarxr::decode_bone_routing_responses(payload).unwrap();
            routing[0].routes.iter().any(|(bone, outputs)| {
                *bone == Bone::Hip && outputs.contains(&RoutingOutput::Driver)
            })
        };
        assert!(hip_active(&peer.poll_outgoing(&engine)));
        set("driverTrackerOutput", false);
        let withdrawal = peer.poll_outgoing(&engine);
        let routing = solarxr::decode_bone_routing_responses(&withdrawal).unwrap();
        assert_eq!(routing[0].routes.len(), BONE_COUNT);
        assert!(
            routing[0]
                .routes
                .iter()
                .all(|(_, outputs)| !outputs.contains(&RoutingOutput::Driver))
        );
        assert!(
            routing[0]
                .output_states
                .contains(&(RoutingOutput::Driver, RoutingOutputState::Inactive))
        );
        assert!(
            routing[0]
                .output_states
                .contains(&(RoutingOutput::VrcOsc, RoutingOutputState::Inactive))
        );
        assert_eq!(peer.driver_name(), Some("SteamVR"));
        let add = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: Some(1),
            message: DriverRequest::AddTrackerRequest {
                hardware_identifier: "LHR-HMD",
                display_name: Some("HMD"),
                manufacturer: None,
                body_part: 1,
            },
        }]);
        let reply = peer.handle_incoming(&add, &engine, |_| false);
        assert!(matches!(
            solarxr::decode_driver_messages(&reply).unwrap()[0].message,
            solarxr::DecodedDriverMessage::AddTrackerResponse {
                status: AddTrackerStatus::Created,
                ..
            }
        ));
        set("driverControllerTrackingFallback", true);
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let bytes = peer.poll_outgoing(&engine);
            if !bytes.is_empty() && solarxr::decode_driver_messages(&bytes).unwrap().iter().any(|m| matches!(&m.message,
                solarxr::DecodedDriverMessage::SkeletonUpdate { bones, sync: Some(_), .. } if bones.is_empty())) {
                break;
            }
            assert!(Instant::now() < deadline, "expected fallback-only skeleton");
            std::thread::sleep(Duration::from_millis(2));
        }
        set("driverTrackerOutput", true);
        assert!(hip_active(&peer.poll_outgoing(&engine)));
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn driver_routing_defers_a_new_physical_hip_until_resume() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            true,
        );
        let request = handshake("SteamVR", DriverExtensions::NONE);
        peer.handle_incoming(&request, &engine, |_| false);
        apply(Command::SetPauseTracking(true));
        let hid = server.mint_ingress(dangofbt_domain::TransportOrigin::HidV3);
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session: hid.open_session().unwrap(),
                channel: ChannelIndex(1),
            },
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            }),
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
        let wait_until = |ready: &dyn Fn() -> bool| {
            let deadline = Instant::now() + Duration::from_secs(2);
            while !ready() {
                assert!(Instant::now() < deadline, "routing snapshot did not update");
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        wait_until(&|| !engine.overview_snapshot().trackers.is_empty());
        let overview = engine.overview_snapshot();
        apply(Command::AssignTracker {
            tracker: overview.trackers[0].key,
            epoch: overview.profile_epoch,
            bone: Some(Bone::Hip),
        });
        wait_until(&|| engine.calibration_status().tracked_physical_bones != 0);
        let hip_active = |peer: &mut DriverPeer| {
            let bytes = peer.poll_outgoing(&engine);
            let routing = solarxr::decode_bone_routing_responses(&bytes).unwrap();
            routing[0].routes.iter().any(|(bone, outputs)| {
                *bone == Bone::Hip && outputs.contains(&RoutingOutput::Driver)
            })
        };
        assert!(!hip_active(&mut peer));
        apply(Command::SetPauseTracking(false));
        wait_until(&|| engine.calibration_status().routing_bones != 0);
        assert!(hip_active(&mut peer));
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn routing_query_includes_empty_rows_and_broadcasts_live_changes() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let mut session = Session::default();

        let req = solarxr::encode_bone_routing_request(Some(42));
        let resp = session.handle_bundle_with_driver(&req, &engine, false);
        let decoded = solarxr::decode_bone_routing_responses(&resp).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].routes.len(), BONE_COUNT);
        assert!(decoded[0].routes.iter().all(|(_, outs)| outs.is_empty()));
        assert!(session.has_routing_subscription());

        // No change -> no broadcast.
        assert!(
            session
                .poll_due_with_driver(&engine, false, Instant::now())
                .is_empty()
        );

        // Driver connects -> live broadcast emitted to ordinary RPC session.
        let bcast = session.poll_due_with_driver(&engine, true, Instant::now());
        let decoded_bcast = solarxr::decode_bone_routing_responses(&bcast).unwrap();
        assert_eq!(decoded_bcast.len(), 1);
        assert!(
            decoded_bcast[0]
                .output_states
                .contains(&(RoutingOutput::Driver, RoutingOutputState::Active))
        );

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn driver_registry_enforces_hardware_id_ownership_across_sessions() {
        let registry = Arc::new(DriverRegistry::new());
        let peer_a = registry.alloc_peer_id();
        let peer_b = registry.alloc_peer_id();

        assert!(registry.claim_hardware_id(peer_a, "LHR-12345"));
        assert!(registry.claim_hardware_id(peer_a, "LHR-12345"));
        assert!(!registry.claim_hardware_id(peer_b, "LHR-12345"));

        registry.release_peer(peer_a);
        assert!(registry.claim_hardware_id(peer_b, "LHR-12345"));
    }

    #[test]
    fn rewrite_tracker_update_persists_and_feeds_the_same_assignment() {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let hid = server.mint_ingress(dangofbt_domain::TransportOrigin::HidV3);
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [7; 8],
        };
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session: hid.open_session().unwrap(),
                channel: ChannelIndex(1),
            },
            identity: TrackerIdentity::Persistent(id.clone()),
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
        let wait_until = |ready: &dyn Fn() -> bool| {
            let deadline = Instant::now() + Duration::from_secs(2);
            while !ready() {
                assert!(Instant::now() < deadline, "tracker update timed out");
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        wait_until(&|| !engine.overview_snapshot().trackers.is_empty());
        let tracker_id = engine.overview_snapshot().trackers[0].key.slot as u16;
        let mut session = Session::default();
        let rotation = [0.0, 1.0, 0.0, 0.0];
        let offset = [0.1, 0.0, -0.2];
        for (version, mounting, force, expected) in [
            (WireVersion::Rewrite, Some(rotation), true, true),
            (WireVersion::Legacy, None, false, true),
            (WireVersion::Rewrite, None, false, false),
            (WireVersion::Rewrite, None, true, true),
        ] {
            let name = if version == WireVersion::Legacy {
                "Legacy"
            } else {
                "Hip"
            };
            session.dispatch_requests(
                Requests {
                    version: Some(version),
                    rpc: vec![solarxr::RpcRequest {
                        tx_id: None,
                        message: Request::AssignTracker {
                            tracker_id,
                            body_part: match version {
                                WireVersion::Rewrite => Bone::Hip.solarxr_body_part_id(),
                                WireVersion::Legacy => 5,
                            },
                            mounting,
                            force_manual_mounting: force,
                            name: Some(name),
                            bone_offset: mounting.map(|_| offset),
                        },
                    }],
                    ..Requests::default()
                },
                &engine,
                version,
                false,
                Instant::now(),
            );
            wait_until(&|| {
                engine
                    .persistent_snapshot()
                    .devices()
                    .tracker(&id)
                    .is_some_and(|c| {
                        c.custom_name.as_deref() == Some(name) && c.mounting_fixed == expected
                    })
                    && engine.overview_snapshot().trackers[0].mounting_fixed == expected
            });
            let bytes = encode_feed_update(
                WireVersion::Rewrite,
                &[],
                &[(0, DataFeedConfig::full(20))],
                &engine,
            );
            let response = solarxr::decode_responses(&bytes, WireVersion::Rewrite).unwrap();
            let tracker = &response.feeds[0].trackers[0];
            assert_eq!(tracker.assigned_bone, Some(Bone::Hip));
            assert_eq!(tracker.custom_name.as_deref(), Some(name));
            assert_eq!(tracker.force_manual_mounting, expected);
            assert_eq!(tracker.mounting_orientation, Some(rotation));
            assert_eq!(tracker.mounting_reset_orientation, Some(rotation));
            assert_eq!(tracker.bone_offset, Some(offset));
        }
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn data_feed_field_masks_omit_unrequested_sections() {
        let tracker = TrackerData {
            id: 1,
            status: 2,
            is_imu: true,
            name: Cow::Borrowed("imu-1"),
            custom_name: Some(Cow::Borrowed("Left Foot")),
            assigned_bone: Some(Bone::LeftFoot),
            mounting_orientation: None,
            mounting_reset_orientation: None,
            force_manual_mounting: false,
            last_mounting_method: 0,
            magnetometer: 0,
            bone_offset: None,
            tps: 100,
            temperature: Some(29.5),
            battery_pct: Some(0.85),
            battery_volts: Some(4.05),
            raw_rotation: Some([0.0, 0.0, 0.0, 1.0]),
            linear_acceleration: Some([0.1, 0.2, 0.3]),
            position: Some([0.0, 0.1, 0.0]),
            adjusted_rotation: Some([0.0, 0.0, 0.0, 1.0]),
        };
        let empty_cfg = DataFeedConfig {
            minimum_time_since_last: 20,
            data_mask: None,
            bone_mask: None,
        };
        let full_cfg = DataFeedConfig::full(20);
        let empty_bytes = solarxr::encode_responses_with_configs(
            WireVersion::Rewrite,
            &[],
            &[(0, empty_cfg)],
            std::slice::from_ref(&tracker),
            None,
        );
        let full_bytes = solarxr::encode_responses_with_configs(
            WireVersion::Rewrite,
            &[],
            &[(0, full_cfg)],
            &[tracker],
            None,
        );
        assert!(empty_bytes.len() < full_bytes.len());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_socket_path_falls_back_to_temp_dir_when_env_unset() {
        let config_dir = std::path::Path::new("/nonexistent/config");
        if std::env::var_os("DANGOFBT_SOCKET_DIR").is_none()
            && std::env::var_os("SLIMEVR_SOCKET_DIR").is_none()
            && std::env::var_os("PRESSURE_VESSEL_RUNTIME").is_none()
            && std::env::var_os("XDG_RUNTIME_DIR").is_none()
        {
            let resolved = crate::bridges::desktop_ipc_socket_path(config_dir);
            assert_eq!(
                resolved,
                std::env::temp_dir().join(dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME)
            );
        }
    }

    #[test]
    fn driver_peer_disconnect_keeps_hmd_row_and_caches_battery_until_reconnect() {
        use crate::{HostOptions, RunningServer};
        use dangofbt_domain::TransportOrigin;

        let dir = std::env::temp_dir().join(format!(
            "dangofbt_drv_peer_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let registry = Arc::new(DriverRegistry::new());
        let mut peer = DriverPeer::with_registry(
            server.mint_ingress(TransportOrigin::Driver),
            Arc::clone(&registry),
        );

        let hs = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::HandshakeRequest {
                driver_name: "SteamVR",
                bone_mask: None,
                extensions: DriverExtensions::NONE,
            },
        }]);
        let _ = peer.handle_incoming(&hs, &engine, |_| false);

        let add = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: Some(0),
            message: DriverRequest::AddTrackerRequest {
                hardware_identifier: "LHR-HMD-TEST",
                display_name: Some("Test HMD"),
                manufacturer: Some("Valve"),
                body_part: 1, // HEAD
            },
        }]);
        let _ = peer.handle_incoming(&add, &engine, |_| false);

        let online_pose = solarxr::encode_driver_requests(&[
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerStatus {
                    tracker_id: 1,
                    status: 2, // OK
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerPosition {
                    tracker_id: 1,
                    rotation: Some([0.0, 0.0, 0.0, 1.0]),
                    position: Some([0.0, 1.7, 0.0]),
                    linear_velocity: None,
                    linear_acceleration: None,
                    angular_velocity: None,
                    sample: None,
                },
            },
        ]);
        let _ = peer.handle_incoming(&online_pose, &engine, |_| false);
        let accel_only = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerPosition {
                tracker_id: 1,
                rotation: None,
                position: None,
                linear_velocity: None,
                linear_acceleration: Some([0.5, -1.0, 2.0]),
                angular_velocity: None,
                sample: None,
            },
        }]);
        let _ = peer.handle_incoming(&accel_only, &engine, |_| false);

        let mut registered_head = false;
        for _ in 0..50 {
            let ov = engine.overview_snapshot();
            if ov.trackers.iter().any(|t| {
                t.assigned_bone == Some(Bone::Head)
                    && t.accel_mps2 == Some([0.5, -1.0, 2.0])
                    && t.status
                        == dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::Ok)
            }) {
                registered_head = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(registered_head);

        // Disconnect (status=1), then send battery 42% while offline -> must remain Disconnected.
        let offline_then_batt = solarxr::encode_driver_requests(&[
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerStatus {
                    tracker_id: 1,
                    status: 1, // DISCONNECTED
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerBattery {
                    tracker_id: 1,
                    battery_level: 42,
                    charging: false,
                },
            },
        ]);
        let _ = peer.handle_incoming(&offline_then_batt, &engine, |_| false);

        // Motion without a pose must not wake the disconnected HMD row.
        let motion_only = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerPosition {
                tracker_id: 1,
                rotation: None,
                position: None,
                linear_velocity: Some([0.1, 0.0, 0.0]),
                linear_acceleration: Some([1.0, 2.0, 3.0]),
                angular_velocity: None,
                sample: None,
            },
        }]);
        let _ = peer.handle_incoming(&motion_only, &engine, |_| false);

        let mut stayed_disconnected = false;
        for _ in 0..50 {
            let ov = engine.overview_snapshot();
            if let Some(row) = ov.trackers.first()
                && row.status == dangofbt_domain::TrackerStatus::Disconnected
                && row.assigned_bone == Some(Bone::Head)
            {
                assert!(
                    row.battery_pct.is_none(),
                    "offline battery must be cached until HMD comes back online"
                );
                stayed_disconnected = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(stayed_disconnected);

        // Reconnect (status=2) -> cached battery 42% flushes and Head remains assigned.
        let reconnect = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerStatus {
                tracker_id: 1,
                status: 2,
            },
        }]);
        let _ = peer.handle_incoming(&reconnect, &engine, |_| false);

        let mut restored_with_batt = false;
        for _ in 0..50 {
            let ov = engine.overview_snapshot();
            if let Some(row) = ov.trackers.first()
                && row.status
                    == dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::Ok)
                && row.assigned_bone == Some(Bone::Head)
                && row.battery_pct.is_some_and(|b| (b - 0.42).abs() < 1e-3)
            {
                restored_with_batt = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(restored_with_batt);

        drop(peer);
        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn autobone_rpc_session_handles_record_cancel_and_unsupported_save() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-autobone-rpc-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = crate::RunningServer::start(crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let mut session = Session::default();

        // Save is unsupported -> completes immediately with success = false.
        let save_req = solarxr::encode_autobone_process_request(Some(1), AutoBoneProcessType::Save);
        let save_reply = session.handle_bundle(&save_req, &engine);
        let save_decoded = solarxr::decode_autobone_responses(&save_reply).unwrap();
        assert_eq!(
            save_decoded,
            vec![(
                Some(1),
                solarxr::DecodedAutoBoneResponse::ProcessStatus {
                    process_type: AutoBoneProcessType::Save,
                    current: u32::MAX,
                    total: u32::MAX,
                    completed: true,
                    success: false,
                    eta: -1.0,
                }
            )]
        );

        // Record starts watching and replies in-progress status.
        let rec_req =
            solarxr::encode_autobone_process_request(Some(2), AutoBoneProcessType::Record);
        let rec_reply = session.handle_bundle(&rec_req, &engine);
        let rec_decoded = solarxr::decode_autobone_responses(&rec_reply).unwrap();
        assert_eq!(rec_decoded.len(), 1);
        assert_eq!(rec_decoded[0].0, Some(2));
        assert!(matches!(
            rec_decoded[0].1,
            solarxr::DecodedAutoBoneResponse::ProcessStatus {
                process_type: AutoBoneProcessType::Record,
                completed: false,
                success: true,
                ..
            }
        ));

        // Cancel stops watching and emits completed=true, success=false.
        let cancel_req = solarxr::encode_autobone_cancel_recording_request(Some(3));
        let cancel_reply = session.handle_bundle(&cancel_req, &engine);
        let cancel_decoded = solarxr::decode_autobone_responses(&cancel_reply).unwrap();
        assert_eq!(
            cancel_decoded,
            vec![(
                Some(3),
                solarxr::DecodedAutoBoneResponse::ProcessStatus {
                    process_type: AutoBoneProcessType::Record,
                    current: u32::MAX,
                    total: u32::MAX,
                    completed: true,
                    success: false,
                    eta: -1.0,
                }
            )]
        );
        assert!(session.next_feed_wait(Instant::now()).is_none());

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
