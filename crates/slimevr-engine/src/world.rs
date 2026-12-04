//! Deterministic session state and its projections onto solver inputs and subscribers.

mod autobone;
mod commands;
mod relaxed_pose;
mod tap_detection;

use std::collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, Bone, BoneSpace, CaptureTime, ChannelIndex, DongleId, IngressEvent,
    LiveChannel, MonoTime, Point, PoseTime, ProfileEpoch, RawRotation, RawSample, Revision,
    Rotation, SensorSpace, SessionId, StayAlignedPreset, TrackerHardwareMeta, TrackerIdentity,
    TrackerKey, TrackerStatus, TransportOrigin, Vector, WorldSpace,
};
use slimevr_solver::{
    HeightCalibration, HeightObservation, RelaxedPoses, ResetTracker, ResetsManager,
    SkeletonSolver, StayAlignedTrackerState, TrackerCalibration, YawMotion, YawNeighbor,
    YawObservation, has_yaw, tracker_yaw,
};
use slimevr_state::{
    BridgeTopology, ChecklistContext, DevicesConfig, DongleRegistry, DongleSummary, GlobalConfig,
    IMU_TYPE_BMI160, OverviewBuilder, OverviewSnapshot, PersistentSnapshot, ResetFeedbackEvent,
    ResetFeedbackKind, SettingsProfile, TrackerFacts, TrackerRegistry, TrackerSummary,
    TrackerWarmupState, TrackingChecklist, UserProfile,
};

use crate::topology::empty_topology;
use crate::{
    BridgeTopologyLog, ConnectionEventReason, ConnectionEventSnapshot, ConnectionHealthSnapshot,
    EngineEffect, EngineSink, MAX_CONNECTION_EVENTS, StampedWorldInput, TrackerConnectionHealth,
    WorldInput,
};

const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).expect("positive topology capacity");
const UDP_TIMEOUT: Duration = Duration::from_secs(5);
const HID_TIMEOUT: Duration = Duration::from_secs(2);
const WOM_WINDOW: Duration = Duration::from_secs(3);
const PACKET_LOSS_WINDOW: Duration = Duration::from_secs(5);
const MAX_PACKET_LOSS_SAMPLES: usize = 512;
const OK: TrackerStatus = TrackerStatus::Active(ActiveStatus::Ok);
const TEMP_HISTORY_LEN: usize = 24;
const TEMP_SAMPLE_MIN_INTERVAL: Duration = Duration::from_secs(10);
const WARMUP_STARTUP_HOLD: Duration = Duration::from_secs(25);
const WARMUP_COLD_START_BMI160_C: f32 = 15.0;
const WARMUP_STABLE_WINDOW: Duration = Duration::from_secs(180);
const WARMUP_MIN_SPAN: Duration = Duration::from_secs(120);
const WARMUP_STALE_AFTER: Duration = Duration::from_secs(60);
const WARMUP_MAX_SPREAD_C: f32 = 0.5;
const WARMUP_EVAL_INTERVAL: Duration = Duration::from_secs(1);
const FREEZE_SILENCE_THRESHOLD: Duration = Duration::from_secs(2);
const RELOCK_MAX_ATTITUDE_DELTA_RAD: f32 = 5.0_f32.to_radians();
const DRIFT_MIN_INTERVAL: Duration = Duration::from_secs(60);
const DRIFT_MAX_INTERVAL: Duration = Duration::from_secs(900);
const DRIFT_EMA_ALPHA: f32 = 0.3;
const DRIFT_SLIP_FACTOR: f32 = 4.0;
const DRIFT_SLIP_MIN_ABS_DEG_PER_MIN: f32 = 5.0;
const DRIFT_MAX_CONSECUTIVE_SLIPS: u8 = 2;
const DRIFT_HISTORY_LEN: usize = 6;

// Only torso and leg chains can stay routed via sibling fallback; arms/elbows hand back to game IK.
const FALLBACK_GROUPS: [&[Bone]; 3] = [
    &[
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
    ],
    &[Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
    &[Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
];

fn fallback_group_index(bone: Bone) -> Option<usize> {
    FALLBACK_GROUPS
        .iter()
        .position(|group| group.contains(&bone))
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct DriftEstimator {
    last_reset_at: Option<MonoTime>,
    ema_deg_per_min: Option<f32>,
    consecutive_slips: u8,
    samples: [f32; DRIFT_HISTORY_LEN],
    sample_count: u8,
    sample_cursor: u8,
}

impl DriftEstimator {
    fn on_disconnect(&mut self) {
        self.last_reset_at = None;
        self.consecutive_slips = 0;
    }

    fn record(&mut self, at: MonoTime, raw_delta_deg: f32) -> bool {
        let prev = self.last_reset_at.replace(at);
        let Some(prev) = prev else {
            return false;
        };
        let Some(elapsed) = at.checked_since(prev) else {
            return false;
        };
        if elapsed < DRIFT_MIN_INTERVAL || elapsed > DRIFT_MAX_INTERVAL {
            return false;
        }
        let sample_rate = raw_delta_deg / (elapsed.as_secs_f32() / 60.0);
        if !sample_rate.is_finite() || sample_rate < 0.0 {
            return false;
        }
        if let Some(ema) = self.ema_deg_per_min {
            let looks_like_slip = sample_rate - ema > DRIFT_SLIP_MIN_ABS_DEG_PER_MIN
                && sample_rate > ema * DRIFT_SLIP_FACTOR;
            if looks_like_slip && self.consecutive_slips < DRIFT_MAX_CONSECUTIVE_SLIPS {
                self.consecutive_slips += 1;
                return false;
            }
            self.ema_deg_per_min = Some(if looks_like_slip {
                sample_rate
            } else {
                ema + (sample_rate - ema) * DRIFT_EMA_ALPHA
            });
        } else {
            self.ema_deg_per_min = Some(sample_rate);
        }
        self.consecutive_slips = 0;
        self.samples[self.sample_cursor as usize] = sample_rate;
        self.sample_cursor = (self.sample_cursor + 1) % (DRIFT_HISTORY_LEN as u8);
        if (self.sample_count as usize) < DRIFT_HISTORY_LEN {
            self.sample_count += 1;
        }
        true
    }

    fn rate_deg_per_min(&self) -> Option<f32> {
        self.ema_deg_per_min
    }

    fn stability_deg_per_min(&self) -> Option<f32> {
        let n = self.sample_count as usize;
        if n < 2 {
            return None;
        }
        let slice = &self.samples[..n];
        let mean = slice.iter().copied().sum::<f32>() / (n as f32);
        let variance = slice
            .iter()
            .map(|&s| {
                let d = s - mean;
                d * d
            })
            .sum::<f32>()
            / (n as f32);
        Some(variance.sqrt())
    }
}

#[derive(Debug, Clone, Copy)]
struct ConnectionEventRecord {
    seq: u64,
    at: MonoTime,
    key: TrackerKey,
    reason: ConnectionEventReason,
}

#[derive(Debug, Clone, Copy, Default)]
struct TrackerConnectionState {
    last_rotation_at: Option<MonoTime>,
    is_frozen: bool,
    was_down: bool,
    drop_count: u32,
    eligible: bool,
}

#[derive(Debug)]
struct ConnectionHealthTracker {
    events: [Option<ConnectionEventRecord>; MAX_CONNECTION_EVENTS],
    head: usize,
    len: usize,
    next_seq: u64,
    revision: u64,
    session_started_at: MonoTime,
    trackers: BTreeMap<TrackerKey, TrackerConnectionState>,
}

impl Default for ConnectionHealthTracker {
    fn default() -> Self {
        Self {
            events: [None; MAX_CONNECTION_EVENTS],
            head: 0,
            len: 0,
            next_seq: 1,
            revision: 0,
            session_started_at: MonoTime::ZERO,
            trackers: BTreeMap::new(),
        }
    }
}

impl ConnectionHealthTracker {
    fn register(&mut self, key: TrackerKey, eligible: bool) {
        let entry = self.trackers.entry(key).or_default();
        entry.eligible = eligible;
        entry.last_rotation_at = None;
        entry.is_frozen = false;
        self.revision = self.revision.wrapping_add(1);
    }

    fn remove(&mut self, key: TrackerKey) {
        if self.trackers.remove(&key).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    fn push_event(&mut self, at: MonoTime, key: TrackerKey, reason: ConnectionEventReason) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let idx = (self.head + self.len) % MAX_CONNECTION_EVENTS;
        self.events[idx] = Some(ConnectionEventRecord {
            seq,
            at,
            key,
            reason,
        });
        if self.len < MAX_CONNECTION_EVENTS {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % MAX_CONNECTION_EVENTS;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn note_rotation(&mut self, at: MonoTime, key: TrackerKey) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        state.last_rotation_at = Some(at);
        if state.is_frozen {
            state.is_frozen = false;
            state.was_down = false;
            if state.eligible {
                self.push_event(at, key, ConnectionEventReason::Reconnected);
            } else {
                self.revision = self.revision.wrapping_add(1);
            }
        }
    }

    fn on_status(&mut self, at: MonoTime, key: TrackerKey, status: TrackerStatus) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        if !state.eligible {
            return;
        }
        let down_reason = match status {
            TrackerStatus::Disconnected => Some(ConnectionEventReason::Disconnected),
            TrackerStatus::Active(ActiveStatus::TimedOut) => Some(ConnectionEventReason::TimedOut),
            TrackerStatus::Error => Some(ConnectionEventReason::Error),
            TrackerStatus::Occluded => Some(ConnectionEventReason::Occluded),
            _ => None,
        };
        if let Some(reason) = down_reason {
            state.is_frozen = false;
            if !state.was_down {
                state.was_down = true;
                state.drop_count = state.drop_count.saturating_add(1);
                self.push_event(at, key, reason);
            }
        } else if status == OK && state.was_down && !state.is_frozen {
            state.was_down = false;
            self.push_event(at, key, ConnectionEventReason::Reconnected);
        }
    }

    fn check_freeze(&mut self, at: MonoTime, key: TrackerKey, status: TrackerStatus) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        if !state.eligible || state.is_frozen || status != OK {
            return;
        }
        let Some(last) = state.last_rotation_at else {
            return;
        };
        if at
            .checked_since(last)
            .is_some_and(|dt| dt >= FREEZE_SILENCE_THRESHOLD)
        {
            state.is_frozen = true;
            if !state.was_down {
                state.was_down = true;
                state.drop_count = state.drop_count.saturating_add(1);
            }
            self.push_event(at, key, ConnectionEventReason::Frozen);
        }
    }

    fn clear(&mut self, at: MonoTime) {
        self.events = [None; MAX_CONNECTION_EVENTS];
        self.head = 0;
        self.len = 0;
        self.session_started_at = at;
        for state in self.trackers.values_mut() {
            state.drop_count = 0;
            state.was_down = state.is_frozen;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn snapshot(
        &self,
        trackers: &TrackerRegistry,
        devices: &DevicesConfig,
    ) -> ConnectionHealthSnapshot {
        let tracker_health = self
            .trackers
            .iter()
            .filter(|(_, state)| state.eligible)
            .map(|(&key, state)| TrackerConnectionHealth {
                key,
                is_frozen: state.is_frozen,
                drop_count: state.drop_count,
            })
            .collect();
        let mut events = Vec::with_capacity(self.len);
        for offset in 0..self.len {
            let idx = (self.head + offset) % MAX_CONNECTION_EVENTS;
            if let Some(record) = self.events[idx] {
                let tracker_name = trackers.get(record.key).map_or_else(
                    || format!("Tracker #{}", record.key.slot + 1).into_boxed_str(),
                    |row| tracker_display_name(row, devices),
                );
                events.push(ConnectionEventSnapshot {
                    seq: record.seq,
                    at: record.at,
                    key: record.key,
                    tracker_name,
                    reason: record.reason,
                });
            }
        }
        ConnectionHealthSnapshot {
            revision: self.revision,
            session_started_at: self.session_started_at,
            tracker_health,
            events: events.into_boxed_slice(),
        }
    }
}

fn tracker_display_name(row: &TrackerSummary, devices: &DevicesConfig) -> Box<str> {
    if let TrackerIdentity::Persistent(id) = &row.identity
        && let Some(custom) = devices
            .tracker(id)
            .and_then(|cfg| cfg.custom_name.as_deref())
            .filter(|name| !name.trim().is_empty())
    {
        return custom.into();
    }
    match &row.identity {
        TrackerIdentity::Ephemeral { name, .. } => name.clone(),
        TrackerIdentity::Persistent(id) => match id {
            slimevr_domain::HardwareTrackerId::Driver { hardware_id } => row
                .hardware
                .as_deref()
                .and_then(|meta| meta.model.as_deref())
                .filter(|m| !m.trim().is_empty())
                .unwrap_or(hardware_id.as_ref())
                .into(),
            _ => format!("Tracker #{}", row.key.slot + 1).into_boxed_str(),
        },
    }
}

#[derive(Debug, Default)]
struct TempWarmupHistory {
    samples: [Option<(MonoTime, f32)>; TEMP_HISTORY_LEN],
    head: usize,
    last_recorded: Option<MonoTime>,
    latest_genuine: Option<(MonoTime, f32)>,
}

impl TempWarmupHistory {
    fn clear(&mut self) {
        self.samples = [None; TEMP_HISTORY_LEN];
        self.head = 0;
        self.last_recorded = None;
        self.latest_genuine = None;
    }

    fn record(&mut self, at: MonoTime, temp_c: f32) {
        if !temp_c.is_finite() {
            return;
        }
        // Break any pre-gap stability history when genuine readings resume after a stale pause.
        if self.last_recorded.is_some_and(|last| {
            at.checked_since(last)
                .is_some_and(|dt| dt > WARMUP_STALE_AFTER)
        }) {
            self.samples = [None; TEMP_HISTORY_LEN];
            self.head = 0;
        }
        // Keep every genuine reading for immediate threshold & freshness checks (before 10 s decimation).
        self.latest_genuine = Some((at, temp_c));
        if let Some(last) = self.last_recorded
            && at
                .checked_since(last)
                .is_none_or(|dt| dt < TEMP_SAMPLE_MIN_INTERVAL)
        {
            return;
        }
        self.samples[self.head] = Some((at, temp_c));
        self.head = (self.head + 1) % TEMP_HISTORY_LEN;
        self.last_recorded = Some(at);
    }

    fn evaluate(
        &self,
        now: MonoTime,
        first_seen: MonoTime,
        present: bool,
        reliable_reference: bool,
        imu_type: Option<u16>,
    ) -> TrackerWarmupState {
        if !present || reliable_reference {
            return TrackerWarmupState::Unknown;
        }
        let latest_temp = self.latest_genuine.filter(|&(sample_at, _)| {
            now.checked_since(sample_at)
                .is_some_and(|age| age <= WARMUP_STALE_AFTER)
        });
        let mut min_t = f32::INFINITY;
        let mut max_t = f32::NEG_INFINITY;
        let mut oldest_in_window: Option<MonoTime> = None;
        let mut newest_in_window: Option<MonoTime> = None;

        for (sample_at, temp_c) in self.samples.iter().flatten().copied() {
            if let Some(age) = now.checked_since(sample_at)
                && age <= WARMUP_STABLE_WINDOW
            {
                min_t = min_t.min(temp_c);
                max_t = max_t.max(temp_c);
                oldest_in_window = Some(oldest_in_window.map_or(sample_at, |o| o.min(sample_at)));
                newest_in_window = Some(newest_in_window.map_or(sample_at, |n| n.max(sample_at)));
            }
        }

        if imu_type == Some(IMU_TYPE_BMI160)
            && latest_temp.is_some_and(|(_, t)| t < WARMUP_COLD_START_BMI160_C)
        {
            return TrackerWarmupState::ColdStart;
        }

        if let Some(elapsed) = now.checked_since(first_seen)
            && elapsed < WARMUP_STARTUP_HOLD
        {
            let rem = WARMUP_STARTUP_HOLD
                .saturating_sub(elapsed)
                .as_secs()
                .clamp(1, 25);
            return TrackerWarmupState::StartupHold {
                remaining_secs: rem as u8,
            };
        }

        if latest_temp.is_none() {
            return TrackerWarmupState::Unknown;
        }

        if let (Some(oldest), Some(newest)) = (oldest_in_window, newest_in_window)
            && newest
                .checked_since(oldest)
                .is_some_and(|span| span >= WARMUP_MIN_SPAN)
            && (max_t - min_t) < WARMUP_MAX_SPREAD_C
        {
            return TrackerWarmupState::Stable;
        }

        let elapsed_mins = now
            .checked_since(first_seen)
            .map_or(0, |d| u16::try_from(d.as_secs() / 60).unwrap_or(u16::MAX));
        TrackerWarmupState::WarmingUp { elapsed_mins }
    }
}

type Orientation = Rotation<BoneSpace, WorldSpace>;
type Mounting = Rotation<SensorSpace, BoneSpace>;

#[derive(Debug)]
struct Session {
    origin: TransportOrigin,
    dongle: Option<DongleId>,
    channels: BTreeMap<ChannelIndex, TrackerKey>,
}

#[derive(Debug)]
struct TrackerInput {
    channel: LiveChannel,
    origin: TransportOrigin,
    first_seen: MonoTime,
    last_seen: MonoTime,
    wom_deadline: Option<MonoTime>,
    occluded: bool,
    transport_status: TrackerStatus,
    temp_history: TempWarmupHistory,
    raw: Option<(PoseTime, RawRotation)>,
    last_rotation_at: Option<CaptureTime>,
    last_raw_position_at: Option<CaptureTime>,
    last_accel_at: Option<CaptureTime>,
    raw_position: Option<(PoseTime, Point<WorldSpace>)>,
    position: Option<(PoseTime, Point<WorldSpace>)>,
    bone_offsets: BTreeMap<Bone, [f32; 3]>,
    is_reliable_reference: bool,
    intended_role: Option<Bone>,
    calibrated: Option<Orientation>,
    calibration: TrackerCalibration,
    pub(super) yaw_smoothing: Option<slimevr_solver::YawResetSmoothing>,
    manual_mounting: Mounting,
    yaw: StayAlignedTrackerState,
    motion: TrackerMotion,
    yaw_rate: f32,
    tps: PacketRate,
    packet_loss: PacketLossHistory,
    last_raw_rotation_xyzw: Option<[f32; 4]>,
    last_sent_rotation: Option<Orientation>,
    last_sent_position: Option<Point<WorldSpace>>,
    last_sent_acceleration: Option<Vector<WorldSpace>>,
}

impl TrackerInput {
    fn new(
        channel: LiveChannel,
        origin: TransportOrigin,
        at: MonoTime,
        meta: &TrackerHardwareMeta,
        mounting: Mounting,
    ) -> Self {
        Self {
            channel,
            origin,
            first_seen: at,
            last_seen: at,
            wom_deadline: None,
            occluded: false,
            transport_status: OK,
            temp_history: TempWarmupHistory::default(),
            raw: None,
            last_rotation_at: None,
            last_raw_position_at: None,
            last_accel_at: None,
            raw_position: None,
            position: None,
            bone_offsets: BTreeMap::new(),
            is_reliable_reference: meta.reliable_reference,
            intended_role: meta.intended_role,
            calibrated: None,
            calibration: TrackerCalibration {
                heading_alignment: mounting.into_space(),
                reliable_reference: false,
                ..TrackerCalibration::default()
            },
            yaw_smoothing: None,
            manual_mounting: mounting,
            yaw: StayAlignedTrackerState::default(),
            motion: TrackerMotion::default(),
            yaw_rate: effective_yaw_rate(meta),
            tps: PacketRate {
                since: at,
                count: 0,
            },
            packet_loss: PacketLossHistory::default(),
            last_raw_rotation_xyzw: None,
            last_sent_rotation: None,
            last_sent_position: None,
            last_sent_acceleration: None,
        }
    }

    fn sync_reliable_reference(&mut self, assigned_bone: Option<Bone>) {
        self.calibration.reliable_reference = self.is_reliable_reference
            && assigned_bone.is_some()
            && assigned_bone == self.intended_role;
    }

    fn clear_last_sent(&mut self) {
        self.last_sent_rotation = None;
        self.last_sent_position = None;
        self.last_sent_acceleration = None;
    }

    fn effective_position(&self, bone: Option<Bone>) -> Option<(PoseTime, Point<WorldSpace>)> {
        let (pose_time, raw_pos) = self.raw_position?;
        let Some(offset) = bone.and_then(|bone| self.bone_offsets.get(&bone).copied()) else {
            return Some((pose_time, raw_pos));
        };
        let Some(rotation) = self.calibrated else {
            return Some((pose_time, raw_pos));
        };
        let local = Vector::<BoneSpace>::new(offset[0], offset[1], offset[2]);
        let world_offset = rotation.rotate_vector(local);
        Some((
            pose_time,
            Point::new(
                raw_pos.0[0] + world_offset.0[0],
                raw_pos.0[1] + world_offset.0[1],
                raw_pos.0[2] + world_offset.0[2],
            ),
        ))
    }

    fn status(&self) -> TrackerStatus {
        if self.occluded && self.transport_status.is_present() {
            TrackerStatus::Occluded
        } else {
            self.transport_status
        }
    }

    fn watchdog_at(&self, udp_disconnect: Duration) -> Option<MonoTime> {
        let delay = match (self.origin, self.transport_status) {
            (TransportOrigin::Udp, OK) => UDP_TIMEOUT,
            (TransportOrigin::Udp, TrackerStatus::Active(ActiveStatus::TimedOut)) => udp_disconnect,
            (TransportOrigin::HidLegacy | TransportOrigin::HidV3, OK) => HID_TIMEOUT,
            _ => return None,
        };
        Some(MonoTime::from_elapsed(self.last_seen.as_duration() + delay))
    }

    fn watch_status(&self) -> TrackerStatus {
        if self.origin == TransportOrigin::Udp && self.transport_status != OK {
            return TrackerStatus::Disconnected;
        }
        if self.origin != TransportOrigin::Udp
            && self.wom_deadline.is_some_and(|deadline| {
                self.last_seen.as_duration() >= deadline.as_duration().saturating_sub(WOM_WINDOW)
            })
        {
            return TrackerStatus::Active(ActiveStatus::Sleeping);
        }
        TrackerStatus::Active(ActiveStatus::TimedOut)
    }

    fn yaw_correction(&self, enabled: bool) -> f32 {
        if enabled && self.yaw_rate != 0.0 {
            self.yaw.accumulated_yaw_rad()
        } else {
            0.0
        }
    }

    fn stay_aligned_locked(&self) -> bool {
        self.status().is_present() && matches!(self.motion.motion, YawMotion::Resting(_))
    }

    fn stay_aligned_yaw_deg(&self, enabled: bool) -> Option<f32> {
        self.status().is_present().then(|| {
            let deg = self.yaw_correction(enabled).to_degrees();
            if deg == 0.0 { 0.0 } else { deg }
        })
    }

    fn recalibrate(&mut self, stay_aligned: bool) {
        self.calibrated = self.raw.map(|(_, raw)| {
            self.calibration
                .calibrated(raw, self.yaw_correction(stay_aligned))
        });
    }

    fn world_acceleration(
        &self,
        acceleration: Vector<SensorSpace>,
        stay_aligned: bool,
    ) -> Vector<WorldSpace> {
        if !matches!(
            self.origin,
            TransportOrigin::Udp | TransportOrigin::HidLegacy | TransportOrigin::HidV3
        ) {
            return acceleration.into_space();
        }
        let raw: Rotation<SensorSpace, WorldSpace> = self
            .raw
            .map_or(Rotation::IDENTITY, |(_, raw)| raw.attitude().into_space());
        let yaw = self.yaw_correction(stay_aligned);
        let corrected = if yaw == 0.0 {
            raw
        } else {
            Rotation::from_euler_yxz(0.0, yaw, 0.0) * raw
        };
        let calibration = self.calibration;
        (calibration.heading_alignment.inverse() * calibration.heading_correction * corrected)
            .rotate_vector(acceleration)
    }
}

#[derive(Debug, Default)]
struct TrackerMotion {
    anchor: Option<(CaptureTime, RawRotation)>,
    move_started: Option<CaptureTime>,
    preserved_rest: Option<Orientation>,
    motion: YawMotion,
}

impl TrackerMotion {
    fn observe(&mut self, at: CaptureTime, raw: RawRotation, calibrated: Orientation) {
        let Some((since, anchor)) = self.anchor else {
            self.anchor = Some((at, raw));
            return;
        };
        let moving = anchor.attitude().angle_between(raw.attitude()) > 2_f32.to_radians();
        if moving {
            self.anchor = Some((at, raw));
            match self.motion {
                YawMotion::Resting(locked) => {
                    self.preserved_rest = Some(locked);
                    self.move_started = Some(at);
                    self.motion = YawMotion::StartedRotating;
                }
                YawMotion::StartedRotating
                    if self.move_started.is_some_and(|start| {
                        at.0.checked_since(start.0) > Some(Duration::from_secs(3))
                    }) =>
                {
                    self.preserved_rest = None;
                    self.motion = YawMotion::Rotating;
                }
                _ => {}
            }
        } else if !matches!(self.motion, YawMotion::Resting(_))
            && at.0.checked_since(since.0) > Some(Duration::from_secs(1))
        {
            self.anchor = Some((at, raw));
            let baseline = self
                .preserved_rest
                .take()
                .filter(|prev| prev.angle_between(calibrated) <= RELOCK_MAX_ATTITUDE_DELTA_RAD)
                .unwrap_or(calibrated);
            self.motion = YawMotion::Resting(baseline);
        }
    }
}

#[derive(Debug)]
struct PacketRate {
    since: MonoTime,
    count: u32,
}

impl PacketRate {
    fn sample(&mut self, at: MonoTime) -> Option<u16> {
        self.count += 1;
        let dt = at.checked_since(self.since)?;
        if dt < Duration::from_secs(1) {
            return None;
        }
        let rate = (self.count as f64 / dt.as_secs_f64()).round() as u16;
        self.since = at;
        self.count = 0;
        Some(rate)
    }
}

#[derive(Debug, Clone, Copy)]
struct PacketLossSample {
    at: MonoTime,
    received: u32,
    lost: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PacketLossSnapshot {
    window_received: u32,
    window_lost: u32,
    total_received: u32,
    total_lost: u32,
    fraction: Option<f32>,
}

#[derive(Debug, Default)]
struct PacketLossHistory {
    samples: VecDeque<PacketLossSample>,
    cumulative_received: u32,
    cumulative_lost: u32,
}

impl PacketLossHistory {
    fn record(&mut self, at: MonoTime, received: u32, lost: u32) -> PacketLossSnapshot {
        self.cumulative_received = self.cumulative_received.saturating_add(received);
        self.cumulative_lost = self.cumulative_lost.saturating_add(lost);
        self.samples
            .push_back(PacketLossSample { at, received, lost });
        while self.samples.len() > 1 {
            let expired = self
                .samples
                .front()
                .and_then(|oldest| at.checked_since(oldest.at))
                .is_some_and(|age| age >= PACKET_LOSS_WINDOW);
            if expired || self.samples.len() > MAX_PACKET_LOSS_SAMPLES {
                self.samples.pop_front();
            } else {
                break;
            }
        }
        let mut window_received = 0u32;
        let mut window_lost = 0u32;
        for sample in &self.samples {
            window_received = window_received.saturating_add(sample.received);
            window_lost = window_lost.saturating_add(sample.lost);
        }
        let total = f64::from(window_received) + f64::from(window_lost);
        let fraction = (total != 0.0).then(|| (f64::from(window_lost) / total) as f32);
        PacketLossSnapshot {
            window_received,
            window_lost,
            total_received: self.cumulative_received,
            total_lost: self.cumulative_lost,
            fraction,
        }
    }
}

// SolarXR ImuType codes. Unknown IMUs use the upstream default of 0.20°/s.
fn yaw_rate(imu: u16) -> f32 {
    let degrees: f32 = match imu {
        1 | 18 => 0.0,
        3 | 4 | 7 | 13 | 15..=17 | 19 => 0.15,
        2 | 5 | 6 | 8 | 9 | 12 => 0.40,
        _ => 0.20,
    };
    degrees.to_radians()
}

fn effective_yaw_rate(meta: &TrackerHardwareMeta) -> f32 {
    if meta.mag_enabled || meta.reliable_reference {
        0.0
    } else {
        yaw_rate(meta.imu_type)
    }
}

#[derive(Debug)]
pub(crate) struct World {
    trackers: TrackerRegistry,
    dongles: DongleRegistry,
    sessions: BTreeMap<SessionId, Session>,
    inputs: BTreeMap<TrackerKey, TrackerInput>,
    manually_unassigned_head: BTreeSet<TrackerKey>,
    overview_revision: Revision,
    urgent_overview_revision: Revision,
    accepted_revision: Revision,
    durable_revision: Revision,
    save_revision: Revision,
    epoch: ProfileEpoch,
    global: GlobalConfig,
    settings: SettingsProfile,
    stay_aligned_enabled: bool,
    stay_aligned_pause_not_upright: bool,
    udp_disconnect_after: Duration,
    user: UserProfile,
    devices: DevicesConfig,
    settings_profiles: BTreeMap<String, SettingsProfile>,
    user_profiles: BTreeMap<String, UserProfile>,
    profile_edits: BTreeMap<std::num::NonZeroU64, commands::PendingProfileEdit>,
    topology: BridgeTopologyLog,
    topology_dirty: bool,
    active_inputs: u64,
    tracked_physical_bones: u64,
    fallback_physical_bones: u64,
    connection_health: ConnectionHealthTracker,
    drift_estimators: BTreeMap<TrackerKey, DriftEstimator>,
    orientations: [Option<Orientation>; BONE_COUNT],
    last_rotation_at: [Option<CaptureTime>; BONE_COUNT],
    neighbor_scratch: [YawNeighbor; BONE_COUNT],
    paused: bool,
    bvh_active: bool,
    next_watchdog: Option<MonoTime>,
    checklist: TrackingChecklist,
    host_checklist: crate::HostChecklistFacts,
    resets: ResetsManager,
    last_full_reset: Option<MonoTime>,
    last_reset: Option<ResetFeedbackEvent>,
    mounting_available: bool,
    reset_scratch: Vec<ResetTracker>,
    reset_keys: Vec<TrackerKey>,
    height: HeightCalibration,
    height_in_progress: bool,
    relaxed: RelaxedPoses,
    relaxed_recording: Option<relaxed_pose::Recording>,
    tap_detector: tap_detection::TapDetector,
    cached_posture: Option<StayAlignedPreset>,
    posture_facing: [Option<relaxed_pose::Facing>; BONE_COUNT],
    posture_dirty: bool,
    calibration_status_rev: u64,
    autobone: autobone::AutoBoneWorldState,
    autobone_worker_available: bool,
    autobone_readiness_cache: Option<slimevr_solver::AutoBoneReadiness>,
    autobone_idle_checked_at: Option<MonoTime>,
    next_autobone_job_id: u64,
    last_engine_at: MonoTime,
    last_warmup_eval_at: Option<MonoTime>,
}

impl World {
    pub(crate) fn new(snapshot: &PersistentSnapshot) -> Self {
        let revision = snapshot.revision();
        let settings = snapshot.settings();
        let initial_topology = BridgeTopology {
            active_routes: settings.effective_routes(
                0,
                false,
                settings.vrchat_osc_enabled(),
                settings.vmc_enabled(),
            ),
            ..empty_topology()
        };
        Self {
            trackers: TrackerRegistry::default(),
            dongles: DongleRegistry::default(),
            sessions: BTreeMap::new(),
            inputs: BTreeMap::new(),
            overview_revision: revision,
            urgent_overview_revision: revision,
            accepted_revision: revision,
            durable_revision: revision,
            save_revision: revision,
            epoch: ProfileEpoch(0),
            global: snapshot.global().clone(),
            settings: snapshot.settings().clone(),
            stay_aligned_enabled: snapshot.settings().stay_aligned_enabled(),
            stay_aligned_pause_not_upright: snapshot
                .settings()
                .stay_aligned_pause_centering_when_not_upright(),
            udp_disconnect_after: configured_udp_disconnect(snapshot.settings()),
            user: snapshot.user().clone(),
            devices: snapshot.devices().clone(),
            settings_profiles: BTreeMap::new(),
            user_profiles: BTreeMap::new(),
            profile_edits: BTreeMap::new(),
            topology: BridgeTopologyLog::new(TOPOLOGY_CAPACITY, initial_topology),
            topology_dirty: false,
            active_inputs: 0,
            tracked_physical_bones: 0,
            fallback_physical_bones: 0,
            connection_health: ConnectionHealthTracker::default(),
            drift_estimators: BTreeMap::new(),
            orientations: [None; BONE_COUNT],
            last_rotation_at: [None; BONE_COUNT],
            neighbor_scratch: [YawNeighbor {
                bone: Bone::Head,
                status: ActiveStatus::Ok,
                calibrated_world: Rotation::IDENTITY,
                age: Duration::ZERO,
            }; BONE_COUNT],
            paused: false,
            bvh_active: false,
            next_watchdog: None,
            checklist: TrackingChecklist::default(),
            host_checklist: crate::HostChecklistFacts::default(),
            resets: ResetsManager::default(),
            last_full_reset: None,
            last_reset: None,
            mounting_available: false,
            reset_scratch: Vec::new(),
            reset_keys: Vec::new(),
            height: HeightCalibration::default(),
            height_in_progress: false,
            relaxed: relaxed_pose::configured(snapshot.user()),
            relaxed_recording: None,
            tap_detector: tap_detection::TapDetector::default(),
            cached_posture: None,
            posture_facing: [None; BONE_COUNT],
            posture_dirty: false,
            calibration_status_rev: 0,
            autobone: autobone::AutoBoneWorldState::default(),
            autobone_worker_available: true,
            autobone_readiness_cache: None,
            autobone_idle_checked_at: None,
            next_autobone_job_id: 1,
            last_engine_at: MonoTime::ZERO,
            last_warmup_eval_at: None,
            manually_unassigned_head: BTreeSet::new(),
        }
    }

    pub(crate) const fn bvh_active(&self) -> bool {
        self.bvh_active
    }
    pub(crate) const fn has_active_inputs(&self) -> bool {
        self.active_inputs != 0
    }
    pub(crate) const fn next_watchdog(&self) -> Option<MonoTime> {
        self.next_watchdog
    }
    pub(crate) const fn overview_revision(&self) -> Revision {
        self.overview_revision
    }
    pub(crate) const fn urgent_overview_revision(&self) -> Revision {
        self.urgent_overview_revision
    }
    pub(crate) const fn profile_epoch(&self) -> ProfileEpoch {
        self.epoch
    }
    pub(crate) const fn topology(&self) -> &BridgeTopologyLog {
        &self.topology
    }
    pub(crate) const fn calibration_status_revision(&self) -> u64 {
        self.calibration_status_rev
    }
    pub(crate) const fn connection_health_revision(&self) -> u64 {
        self.connection_health.revision
    }
    pub(crate) fn connection_health(&self) -> ConnectionHealthSnapshot {
        self.connection_health
            .snapshot(&self.trackers, &self.devices)
    }

    pub(crate) fn skeleton_proportions(&self) -> slimevr_domain::SkeletonProportions {
        self.user.skeleton_proportions()
    }

    pub(crate) fn profile_catalog(&self) -> crate::ProfileCatalog {
        crate::ProfileCatalog {
            settings: sorted_profile_names(
                &self.global.selected_settings_profile,
                &self.settings_profiles,
            ),
            user: sorted_profile_names(&self.global.selected_user_profile, &self.user_profiles),
        }
    }

    pub(crate) fn apply(
        &mut self,
        event: &StampedWorldInput,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let at = event.stamp.at;
        self.last_engine_at = at;
        match &event.input {
            WorldInput::Ingress(ingress) => self.ingress(at, ingress, solver, sink),
            WorldInput::Command { ticket_id, command } => {
                self.command(at, *ticket_id, command, solver, sink)
            }
            WorldInput::AsyncCompleted(outcome) => self.async_completed(outcome, sink),
            WorldInput::ImportConfig { ticket_id, payload } => {
                self.handle_import_config(*ticket_id, payload, sink);
            }
            WorldInput::ConfigImported { ticket_id, ok } => {
                self.handle_config_imported(at, *ticket_id, *ok, solver, sink);
            }
        }
    }

    fn changed(&mut self) -> Revision {
        self.overview_revision.0 += 1;
        self.urgent_overview_revision = self.overview_revision;
        self.bump_calibration_status();
        self.overview_revision
    }

    pub(super) fn bump_calibration_status(&mut self) {
        self.calibration_status_rev = self.calibration_status_rev.wrapping_add(1);
    }

    pub(super) fn refresh_posture(&mut self) {
        if !self.posture_dirty {
            return;
        }
        let next = self.detect_stay_aligned_posture_stable();
        self.posture_dirty = false;
        if self.cached_posture != next {
            self.cached_posture = next;
            self.bump_calibration_status();
        }
    }

    pub(super) fn record_reset_feedback(&mut self, kind: ResetFeedbackKind) {
        let seq = self
            .last_reset
            .map_or(1, |event| event.seq.saturating_add(1));
        self.last_reset = Some(ResetFeedbackEvent { seq, kind });
        self.changed();
    }

    fn telemetry_changed(&mut self) -> Revision {
        self.overview_revision.0 += 1;
        self.overview_revision
    }

    fn ingress(
        &mut self,
        at: MonoTime,
        event: &IngressEvent,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        match event {
            IngressEvent::SessionOpened { session, origin } => {
                if let Entry::Vacant(entry) = self.sessions.entry(*session) {
                    entry.insert(Session {
                        origin: *origin,
                        dongle: None,
                        channels: BTreeMap::new(),
                    });
                    self.topology_dirty |= is_output_transport(*origin);
                    self.changed();
                }
            }
            IngressEvent::SessionClosed { session } => self.close(*session, solver),
            IngressEvent::DongleAttached {
                session,
                dongle,
                meta,
            } => {
                let Some(state) = self.sessions.get_mut(session) else {
                    return;
                };
                if state.dongle.as_ref() != Some(dongle) {
                    let old = state.dongle.replace(dongle.clone());
                    self.overview_revision.0 += 1;
                    self.urgent_overview_revision = self.overview_revision;
                    for &key in state.channels.values() {
                        let row = self
                            .trackers
                            .telemetry_mut(key)
                            .expect("registered dongle tracker");
                        *row.dongle_id = Some(dongle.clone());
                        *row.row_revision = self.overview_revision;
                    }
                    if let Some(old) = old {
                        self.update_dongle(&old, None);
                    }
                }
                self.update_dongle(dongle, Some(meta));
            }
            IngressEvent::TrackerRegistered {
                channel,
                identity,
                meta,
            } => self.register(at, *channel, identity, meta, solver),
            IngressEvent::TrackerUnpaired { channel } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.detach(key, true, solver);
                    self.update_session_dongle(channel.session);
                }
            }
            IngressEvent::TrackerStatusUpdated {
                channel,
                status,
                completed_rest_calibration,
            } => {
                if let Some(key) = self.channel_key(*channel)
                    && let Some(input) = self.inputs.get_mut(&key)
                {
                    if *status == TrackerStatus::Occluded {
                        input.transport_status = OK;
                        input.occluded = true;
                    } else {
                        input.transport_status = *status;
                        input.occluded = false;
                    }
                    if status.is_present() {
                        input.last_seen = input.last_seen.max(at);
                    }
                    let deadline = input.watchdog_at(self.udp_disconnect_after);
                    self.note_watchdog(deadline);
                    if let Some(completed) = completed_rest_calibration {
                        self.trackers
                            .set_rest_calibration(key, Some(*completed))
                            .expect("registered status-updated tracker");
                        self.changed();
                    }
                    self.sync_status(key, solver);
                }
            }
            IngressEvent::Sample { channel, sample } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.sample(at, key, sample, solver, sink);
                }
            }
            IngressEvent::WakeOnMotion {
                channel,
                captured_at,
                deadline,
            } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.inputs
                        .get_mut(&key)
                        .expect("bound WOM tracker")
                        .wom_deadline = *deadline;
                    self.touch(key, *captured_at);
                    self.sync_status(key, solver);
                }
            }
            IngressEvent::OcclusionChanged { channel, occluded } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.inputs
                        .get_mut(&key)
                        .expect("bound occlusion tracker")
                        .occluded = *occluded;
                    self.sync_status(key, solver);
                }
            }
            IngressEvent::Telemetry {
                channel,
                captured_at,
                battery_pct,
                volts,
                temp_c,
                rssi_dbm,
            } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.touch(key, *captured_at);
                    self.sync_status(key, solver);
                    if let Some(temp) = *temp_c
                        && let Some(input) = self.inputs.get_mut(&key)
                        && input.status().is_present()
                    {
                        input.temp_history.record(captured_at.0, temp);
                    }
                    let row = self
                        .trackers
                        .get(key)
                        .expect("registered telemetry tracker");
                    let next_battery_pct = battery_pct.or(row.battery_pct);
                    let next_battery_volts = volts.or(row.battery_volts);
                    let next_temp_c = temp_c.or(row.temp_c);
                    let next_rssi_dbm = rssi_dbm.or(row.rssi_dbm);
                    if opt_f32_changed(row.battery_pct, next_battery_pct, 0.005)
                        || opt_f32_changed(row.battery_volts, next_battery_volts, 0.005)
                        || opt_f32_changed(row.temp_c, next_temp_c, 0.05)
                        || opt_i8_changed(row.rssi_dbm, next_rssi_dbm, 2)
                    {
                        let revision = self.telemetry_changed();
                        let row = self
                            .trackers
                            .telemetry_mut(key)
                            .expect("registered telemetry tracker");
                        *row.row_revision = revision;
                        *row.battery_pct = next_battery_pct;
                        *row.battery_volts = next_battery_volts;
                        *row.temp_c = next_temp_c;
                        *row.rssi_dbm = next_rssi_dbm;
                    }
                    if temp_c.is_some() {
                        self.refresh_warmup_for(key, captured_at.0.max(self.last_engine_at));
                    }
                }
            }
            IngressEvent::PacketLoss {
                channel,
                captured_at,
                received,
                lost,
            } => {
                if let Some(key) = self.channel_key(*channel)
                    && let Some(tracker) = self.inputs.get_mut(&key)
                {
                    let stats = tracker.packet_loss.record(captured_at.0, *received, *lost);
                    let row = self
                        .trackers
                        .get(key)
                        .expect("registered packet-loss tracker");
                    if row.packet_loss_pct != stats.fraction
                        || row.packets_received != Some(stats.window_received)
                        || row.packets_lost != Some(stats.window_lost)
                        || row.total_packets_received != Some(stats.total_received)
                        || row.total_packets_lost != Some(stats.total_lost)
                    {
                        let revision = self.telemetry_changed();
                        let row = self
                            .trackers
                            .telemetry_mut(key)
                            .expect("registered packet-loss tracker");
                        *row.packet_loss_pct = stats.fraction;
                        *row.packets_received = Some(stats.window_received);
                        *row.packets_lost = Some(stats.window_lost);
                        *row.total_packets_received = Some(stats.total_received);
                        *row.total_packets_lost = Some(stats.total_lost);
                        *row.row_revision = revision;
                    }
                }
            }
            IngressEvent::PingRtt {
                channel,
                captured_at,
                rtt_ms,
            } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.touch(key, *captured_at);
                    self.sync_status(key, solver);
                    let row = self.trackers.get(key).expect("registered ping tracker");
                    if row.ping_ms != Some(*rtt_ms) {
                        let revision = self.telemetry_changed();
                        let row = self
                            .trackers
                            .telemetry_mut(key)
                            .expect("registered ping tracker");
                        *row.ping_ms = Some(*rtt_ms);
                        *row.row_revision = revision;
                    }
                }
            }
            IngressEvent::BatteryRuntime {
                channel,
                captured_at,
                runtime_us,
            } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.touch(key, *captured_at);
                    self.sync_status(key, solver);
                    let row = self.trackers.get(key).expect("registered runtime tracker");
                    if row.battery_runtime_us != *runtime_us {
                        let revision = self.telemetry_changed();
                        let row = self
                            .trackers
                            .telemetry_mut(key)
                            .expect("registered runtime tracker");
                        *row.battery_runtime_us = *runtime_us;
                        *row.row_revision = revision;
                    }
                }
            }
            IngressEvent::ButtonAction {
                channel,
                captured_at,
                ..
            } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.touch(key, *captured_at);
                    self.sync_status(key, solver);
                    let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
                    let config = self.settings.tracker_action_config();
                    let prev_tap = self.tap_detector.last_setup_tap();
                    self.tap_detector.on_button(
                        key,
                        captured_at.0,
                        bone,
                        config,
                        self.tracked_physical_bones,
                    );
                    if self.tap_detector.last_setup_tap() != prev_tap {
                        self.bump_calibration_status();
                    }
                }
            }
            IngressEvent::ContinuityGap {
                session, channel, ..
            } => {
                let mut session_keys = Vec::new();
                if let Some(channel) = channel {
                    if let Some(key) = self.channel_key(*channel)
                        && let Some(tracker) = self.inputs.get_mut(&key)
                    {
                        tracker.yaw.on_continuity_gap();
                    }
                } else if let Some(state) = self.sessions.get(session) {
                    for key in state.channels.values() {
                        session_keys.push(*key);
                        if let Some(tracker) = self.inputs.get_mut(key) {
                            tracker.yaw.on_continuity_gap();
                        }
                    }
                }
                self.on_autobone_continuity_gap(*channel, &session_keys);
            }
        }
    }

    fn channel_key(&self, channel: LiveChannel) -> Option<TrackerKey> {
        self.sessions
            .get(&channel.session)?
            .channels
            .get(&channel.channel)
            .copied()
    }

    fn close(&mut self, session: SessionId, solver: &mut SkeletonSolver) {
        let Some(state) = self.sessions.remove(&session) else {
            return;
        };
        self.topology_dirty |= is_output_transport(state.origin);
        for key in state.channels.into_values() {
            self.detach(key, false, solver);
        }
        if let Some(dongle) = state.dongle {
            self.update_dongle(&dongle, None);
        }
        self.changed();
    }

    fn detach(&mut self, key: TrackerKey, remove: bool, solver: &mut SkeletonSolver) {
        self.tap_detector.remove_tracker(key);
        if let Some(input) = self.inputs.remove(&key)
            && let Some(session) = self.sessions.get_mut(&input.channel.session)
        {
            session.channels.remove(&input.channel.channel);
        }
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let bone = row.assigned_bone;
        let remove = remove || matches!(row.identity, TrackerIdentity::Ephemeral { .. });
        if remove {
            self.manually_unassigned_head.remove(&key);
            self.connection_health.remove(key);
            self.drift_estimators.remove(&key);
        } else {
            self.connection_health
                .on_status(self.last_engine_at, key, TrackerStatus::Disconnected);
            if let Some(drift) = self.drift_estimators.get_mut(&key) {
                drift.on_disconnect();
            }
        }
        let revision = self.changed();
        if remove {
            self.trackers.remove(key);
        } else {
            self.trackers
                .set_status(key, TrackerStatus::Disconnected, revision)
                .expect("registered closing tracker");
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered closing tracker");
            *row.tps = 0;
            *row.ping_ms = None;
            *row.packet_loss_pct = None;
            *row.packets_received = None;
            *row.packets_lost = None;
            *row.stay_aligned_yaw_deg = None;
            *row.stay_aligned_locked = false;
            *row.warmup_state = TrackerWarmupState::Unknown;
        }
        self.topology_dirty = true;
        self.recompute_fallback(solver);
        self.sync_bone(bone, solver);
        if bone == Some(Bone::Head) {
            self.try_restore_head(solver);
        }
    }

    fn register(
        &mut self,
        at: MonoTime,
        channel: LiveChannel,
        identity: &TrackerIdentity,
        meta: &TrackerHardwareMeta,
        solver: &mut SkeletonSolver,
    ) {
        let Some(origin) = self
            .sessions
            .get(&channel.session)
            .map(|state| state.origin)
        else {
            return;
        };
        if let Some(old_key) = self.channel_key(channel) {
            if let Some(row) = self.trackers.get(old_key)
                && &row.identity == identity
            {
                let assigned_bone = row.assigned_bone;
                if row.hardware.as_deref() != Some(meta) {
                    if matches!(identity, TrackerIdentity::Persistent(_)) {
                        let revision = self.changed();
                        self.trackers
                            .set_hardware(old_key, meta, revision)
                            .expect("registered tracker");
                    }
                    let next_imu = (!meta.reliable_reference).then_some(meta.imu_type);
                    if let Some(mut facts) = self.trackers.facts(old_key)
                        && facts.imu_type != next_imu
                    {
                        facts.imu_type = next_imu;
                        self.trackers
                            .set_facts(old_key, facts)
                            .expect("registered tracker");
                        self.changed();
                    }
                    let new_rate = effective_yaw_rate(meta);
                    if let Some(input) = self.inputs.get_mut(&old_key)
                        && input.yaw_rate != new_rate
                    {
                        input.yaw_rate = new_rate;
                        if new_rate == 0.0 {
                            input.yaw.reset_calibration();
                        } else {
                            input.yaw.on_continuity_gap();
                        }
                        input.recalibrate(self.stay_aligned_enabled);
                        let locked = input.stay_aligned_locked();
                        let yaw_deg = input.stay_aligned_yaw_deg(self.stay_aligned_enabled);
                        let row = self
                            .trackers
                            .telemetry_mut(old_key)
                            .expect("registered tracker");
                        if *row.stay_aligned_locked != locked
                            || *row.stay_aligned_yaw_deg != yaw_deg
                        {
                            let revision = Revision(self.overview_revision.0 + 1);
                            *row.stay_aligned_locked = locked;
                            *row.stay_aligned_yaw_deg = yaw_deg;
                            *row.row_revision = revision;
                            self.overview_revision = revision;
                            self.urgent_overview_revision = revision;
                        }
                        self.sync_bone(assigned_bone, solver);
                    }
                }
                return;
            }
            self.detach(old_key, false, solver);
        }
        let config = match identity {
            TrackerIdentity::Persistent(id) => self.devices.tracker(id),
            TrackerIdentity::Ephemeral { .. } => None,
        };
        let mounting = config
            .and_then(|config| Mounting::try_from_xyzw(config.mounting_orientation).ok())
            .unwrap_or(Mounting::IDENTITY);
        let saved_alignment = config
            .and_then(|config| config.mounting_reset_orientation)
            .filter(|_| self.settings.save_mounting_reset())
            .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
        let saved_body_part = config.and_then(|config| config.body_part);
        let method = if saved_alignment.is_some() {
            slimevr_state::MountingMethod::Pose
        } else {
            slimevr_state::MountingMethod::Manual
        };
        let revision = self.changed();
        let key = self.trackers.register(identity.clone(), revision);
        let bone = saved_body_part.or_else(|| match origin {
            TransportOrigin::Driver | TransportOrigin::VrChatOsc | TransportOrigin::Vmc => {
                meta.intended_role.filter(|&role| {
                    role != Bone::Head || !self.manually_unassigned_head.contains(&key)
                })
            }
            _ => None,
        });
        if let Some(previous) = self.inputs.get(&key).map(|input| input.channel) {
            self.detach(key, false, solver);
            self.update_session_dongle(previous.session);
        }
        if matches!(identity, TrackerIdentity::Persistent(_)) {
            self.trackers
                .set_hardware(key, meta, revision)
                .expect("registered tracker");
        }
        self.trackers
            .set_facts(
                key,
                TrackerFacts {
                    origin,
                    intended_bone: meta.intended_role,
                    imu_type: (!meta.reliable_reference).then_some(meta.imu_type),
                    has_position: false,
                    completed_rest_calibration: None,
                },
            )
            .expect("newly registered tracker");
        let prev_occupant = bone.and_then(|b| self.trackers.assigned_to(b));
        if let Some(bone) = bone
            && self
                .trackers
                .restore_placement(key, bone, method, revision)
                .expect("registered tracker placement")
            && let Some(occ_key) = prev_occupant
            && occ_key != key
            && let Some(occ_input) = self.inputs.get_mut(&occ_key)
        {
            occ_input.sync_reliable_reference(None);
            occ_input.clear_last_sent();
            occ_input.position = occ_input.effective_position(None);
        }
        let mut tracker = TrackerInput::new(channel, origin, at, meta, mounting);
        tracker.sync_reliable_reference(bone);
        if let (Some(role), Some(offset)) = (meta.intended_role, meta.intended_bone_offset) {
            tracker.bone_offsets.insert(role, offset);
        }
        if let TrackerIdentity::Persistent(id) = identity
            && let Some(config) = self.devices.tracker(id)
        {
            for (&bone, &offset) in &config.bone_offsets {
                tracker.bone_offsets.insert(bone, offset);
            }
        }
        if let Some(alignment) = saved_alignment {
            tracker.calibration.heading_alignment = alignment;
        }
        let deadline = tracker.watchdog_at(self.udp_disconnect_after);
        self.note_watchdog(deadline);
        self.inputs.insert(key, tracker);
        self.connection_health.register(
            key,
            !is_output_transport(origin) && !meta.reliable_reference,
        );
        self.drift_estimators.entry(key).or_default();
        let session = self
            .sessions
            .get_mut(&channel.session)
            .expect("session was open");
        session.channels.insert(channel.channel, key);
        let row = self
            .trackers
            .telemetry_mut(key)
            .expect("registered tracker");
        row.dongle_id.clone_from(&session.dongle);
        *row.stay_aligned_yaw_deg = Some(0.0);
        *row.stay_aligned_locked = false;
        self.sync_status(key, solver);
        self.refresh_warmup_for(key, at);
        self.topology_dirty = true;
        self.update_session_dongle(channel.session);
    }

    fn update_session_dongle(&mut self, session: SessionId) {
        if let Some(id) = self
            .sessions
            .get(&session)
            .and_then(|session| session.dongle.clone())
        {
            self.update_dongle(&id, None);
        }
    }

    fn update_dongle(&mut self, id: &DongleId, meta: Option<&slimevr_domain::DongleHardwareMeta>) {
        let mut active = self
            .sessions
            .values()
            .filter(|session| session.dongle.as_ref() == Some(id))
            .peekable();
        let connected = active.peek().is_some();
        let count = active.map(|session| session.channels.len()).sum::<usize>();
        let paired_count = if connected {
            u16::try_from(count).unwrap_or(u16::MAX)
        } else {
            self.dongles
                .by_id(id)
                .and_then(|key| self.dongles.get(key))
                .map_or(0, |row| row.paired_count)
        };
        let current = self.dongles.by_id(id).and_then(|key| self.dongles.get(key));
        if current.is_some_and(|row| {
            row.connected == connected
                && row.paired_count == paired_count
                && meta.is_none_or(|meta| meta == row.hardware.as_ref())
        }) {
            return;
        }
        if connected || current.is_some() {
            let hardware = match (current, meta) {
                (Some(row), None) => Arc::clone(&row.hardware),
                (_, Some(meta)) => Arc::new(meta.clone()),
                (None, None) => Arc::default(),
            };
            self.dongles.upsert(DongleSummary {
                id: id.clone(),
                hardware,
                connected,
                paired_count,
            });
            self.changed();
        }
    }

    fn touch(&mut self, key: TrackerKey, at: CaptureTime) {
        let input = self.inputs.get_mut(&key).expect("known channel");
        if at.0 < input.last_seen && input.transport_status != OK {
            return;
        }
        input.last_seen = input.last_seen.max(at.0);
        input.transport_status = OK;
        let deadline = input.watchdog_at(self.udp_disconnect_after);
        self.note_watchdog(deadline);
    }

    fn note_watchdog(&mut self, deadline: Option<MonoTime>) {
        if let Some(deadline) = deadline {
            self.next_watchdog = Some(
                self.next_watchdog
                    .map_or(deadline, |next| next.min(deadline)),
            );
        }
    }

    pub(crate) fn expire(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        let udp_disconnect = self.udp_disconnect_after;
        self.next_watchdog = None;
        // Each expired row is synchronized before deciding the next deadline.
        // A single sensor can pass multiple watchdog boundaries during a host stall.
        let mut after = None;
        loop {
            use std::ops::Bound::{Excluded, Unbounded};
            let start = after.map_or(Unbounded, Excluded);
            let Some((&key, input)) = self.inputs.range_mut((start, Unbounded)).next() else {
                break;
            };
            after = Some(key);
            let mut expired = false;
            while input
                .watchdog_at(udp_disconnect)
                .is_some_and(|deadline| deadline <= at)
            {
                input.transport_status = input.watch_status();
                expired = true;
            }
            if expired {
                let keep_resting = input.transport_status
                    == TrackerStatus::Active(ActiveStatus::Sleeping)
                    && matches!(input.motion.motion, YawMotion::Resting(_));
                if !keep_resting {
                    input.motion = TrackerMotion::default();
                }
                let locked = keep_resting && input.stay_aligned_locked();
                let disconnected = input.transport_status == TrackerStatus::Disconnected;
                if disconnected {
                    input.temp_history.clear();
                }
                let revision = self.changed();
                let telemetry = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("watchdog tracker exists");
                *telemetry.row_revision = revision;
                *telemetry.tps = 0;
                *telemetry.stay_aligned_locked = locked;
                if disconnected {
                    *telemetry.ping_ms = None;
                    *telemetry.stay_aligned_yaw_deg = None;
                    *telemetry.warmup_state = TrackerWarmupState::Unknown;
                }
                self.sync_status(key, solver);
            }
            let deadline = self.inputs[&key].watchdog_at(udp_disconnect);
            self.note_watchdog(deadline);
        }
    }

    fn sync_status(&mut self, key: TrackerKey, solver: &mut SkeletonSolver) {
        let status = self.inputs[&key].status();
        let row = self
            .trackers
            .get(key)
            .expect("all active inputs have a tracker row");
        if row.status == status {
            return;
        }
        let prev_present = row.status.is_present();
        let now_present = status.is_present();
        let present_changed = prev_present != now_present;
        let active_changed = row.status.active().is_some() != status.active().is_some();
        let bone = row.assigned_bone;
        let revision = self.changed();
        self.trackers
            .set_status(key, status, revision)
            .expect("all active inputs have a tracker row");
        self.topology_dirty = true;
        if let Some(input) = self.inputs.get_mut(&key) {
            if !now_present {
                input.clear_last_sent();
                input.temp_history.clear();
            } else if !prev_present {
                input.first_seen = self.last_engine_at;
                input.temp_history.clear();
            }
        }
        if !now_present && let Some(telemetry) = self.trackers.telemetry_mut(key) {
            *telemetry.tps = 0;
            *telemetry.stay_aligned_locked = false;
            *telemetry.stay_aligned_yaw_deg = None;
            *telemetry.warmup_state = TrackerWarmupState::Unknown;
        } else if present_changed {
            self.refresh_warmup_for(key, self.last_engine_at);
        }
        self.connection_health
            .on_status(self.last_engine_at, key, status);
        if let Some(drift) = self.drift_estimators.get_mut(&key)
            && !status.is_present()
        {
            drift.on_disconnect();
        }
        self.recompute_fallback(solver);
        if present_changed || active_changed {
            self.sync_bone(bone, solver);
        }
        if present_changed {
            self.try_restore_head(solver);
        }
    }

    fn try_restore_head(&mut self, solver: &mut SkeletonSolver) {
        let head_occupied = self.trackers.assigned_to(Bone::Head).is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        if head_occupied {
            return;
        }
        let candidate = self
            .trackers
            .iter()
            .filter(|row| row.status.is_present() && row.assigned_bone.is_none())
            .filter_map(|row| {
                let input = self.inputs.get(&row.key)?;
                if input.intended_role != Some(Bone::Head)
                    || self.manually_unassigned_head.contains(&row.key)
                {
                    return None;
                }
                let priority = match input.origin {
                    TransportOrigin::Driver => 0_u8,
                    TransportOrigin::VrChatOsc => 1_u8,
                    TransportOrigin::Vmc => 2_u8,
                    _ => 3_u8,
                };
                Some((priority, row.key.slot, row.key))
            })
            .min()
            .map(|(_, _, key)| key);
        let Some(cand_key) = candidate else {
            return;
        };
        let prev_occupant = self.trackers.assigned_to(Bone::Head);
        let method = self
            .trackers
            .calibration(cand_key)
            .map_or(slimevr_state::MountingMethod::Manual, |cal| {
                cal.last_mounting_method
            });
        let revision = self.changed();
        if self
            .trackers
            .restore_placement(cand_key, Bone::Head, method, revision)
            != Ok(true)
        {
            return;
        }
        if let Some(occ_key) = prev_occupant
            && occ_key != cand_key
            && let Some(occ_input) = self.inputs.get_mut(&occ_key)
        {
            occ_input.sync_reliable_reference(None);
            occ_input.clear_last_sent();
            occ_input.position = occ_input.effective_position(None);
        }
        let stay_aligned = self.stay_aligned_enabled;
        if let Some(cand_input) = self.inputs.get_mut(&cand_key) {
            cand_input.sync_reliable_reference(Some(Bone::Head));
            cand_input.recalibrate(stay_aligned);
            cand_input.clear_last_sent();
            cand_input.position = cand_input.effective_position(Some(Bone::Head));
        }
        self.sync_bone(Some(Bone::Head), solver);
        self.topology_dirty = true;
    }

    fn refresh_warmup_for(&mut self, key: TrackerKey, now: MonoTime) {
        let Some(input) = self.inputs.get(&key) else {
            return;
        };
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let imu_type = self.trackers.facts(key).and_then(|f| f.imu_type);
        let next = input.temp_history.evaluate(
            now,
            input.first_seen,
            row.status.is_present(),
            input.is_reliable_reference,
            imu_type,
        );
        if row.warmup_state != next {
            let revision = self.telemetry_changed();
            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                *telemetry.warmup_state = next;
                *telemetry.row_revision = revision;
            }
        }
    }

    pub(super) fn refresh_warmup_states(&mut self, at: MonoTime) {
        if self.last_warmup_eval_at.is_some_and(|last| {
            at.checked_since(last)
                .is_none_or(|dt| dt < WARMUP_EVAL_INTERVAL)
        }) {
            return;
        }
        self.last_warmup_eval_at = Some(at);
        for (&key, input) in &self.inputs {
            let Some(row) = self.trackers.get(key) else {
                continue;
            };
            let status = row.status;
            let imu_type = self.trackers.facts(key).and_then(|f| f.imu_type);
            let next = input.temp_history.evaluate(
                at,
                input.first_seen,
                status.is_present(),
                input.is_reliable_reference,
                imu_type,
            );
            if row.warmup_state != next {
                self.overview_revision.0 += 1;
                let revision = self.overview_revision;
                if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                    *telemetry.warmup_state = next;
                    *telemetry.row_revision = revision;
                }
            }
            self.connection_health.check_freeze(at, key, status);
        }
    }

    pub(super) fn recompute_fallback(&mut self, solver: &mut SkeletonSolver) {
        let enabled = self.settings.fallback_tracking();
        let mut live_in_group = [false; FALLBACK_GROUPS.len()];
        let mut group_counts = [0u8; FALLBACK_GROUPS.len()];
        for row in self.trackers.iter() {
            let Some(bone) = row.assigned_bone else {
                continue;
            };
            let Some(group_idx) = fallback_group_index(bone) else {
                continue;
            };
            let Some(facts) = self.trackers.facts(row.key) else {
                continue;
            };
            if is_output_transport(facts.origin) {
                continue;
            }
            group_counts[group_idx] = group_counts[group_idx].saturating_add(1);
            if matches!(
                row.status,
                TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
            ) {
                live_in_group[group_idx] = true;
            }
        }

        let mut next_fallback_bones = 0u64;
        let mut updates: Vec<(TrackerKey, Option<Bone>, bool, bool)> = Vec::new();
        for row in self.trackers.iter() {
            let is_dead = matches!(
                row.status,
                TrackerStatus::Disconnected
                    | TrackerStatus::Error
                    | TrackerStatus::Active(ActiveStatus::TimedOut)
            );
            let is_physical = self
                .trackers
                .facts(row.key)
                .is_some_and(|facts| !is_output_transport(facts.origin));
            let active_fallback = enabled
                && is_physical
                && is_dead
                && row.assigned_bone.is_some_and(|bone| {
                    fallback_group_index(bone).is_some_and(|group_idx| {
                        live_in_group[group_idx] && group_counts[group_idx] > 1
                    })
                });
            if active_fallback && let Some(bone) = row.assigned_bone {
                next_fallback_bones |= 1 << bone.index();
            }
            if row.fallback_active != active_fallback {
                updates.push((
                    row.key,
                    row.assigned_bone,
                    active_fallback,
                    row.status.is_present(),
                ));
            }
        }

        if next_fallback_bones != self.fallback_physical_bones {
            self.fallback_physical_bones = next_fallback_bones;
            self.topology_dirty = true;
        }
        if !updates.is_empty() {
            let revision = self.changed();
            for (key, bone, active_fallback, is_present) in updates {
                if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                    *telemetry.fallback_active = active_fallback;
                    *telemetry.row_revision = revision;
                }
                if is_present {
                    self.sync_bone(bone, solver);
                }
            }
        }
    }

    fn sync_bone(&mut self, bone: Option<Bone>, solver: &mut SkeletonSolver) {
        let Some(bone) = bone else {
            return;
        };
        let assigned_key = self.trackers.assigned_to(bone).filter(|&key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        let input = assigned_key.and_then(|key| self.inputs.get(&key));
        let bit = 1 << bone.index();
        let prev_physical = self.tracked_physical_bones;
        if input.is_some_and(|input| !is_output_transport(input.origin)) {
            self.tracked_physical_bones |= bit;
        } else {
            self.tracked_physical_bones &= !bit;
        }
        let mut cal_changed = self.tracked_physical_bones != prev_physical;
        if input.is_some_and(|input| input.raw.is_some() || input.position.is_some()) {
            self.active_inputs |= bit;
        } else {
            self.active_inputs &= !bit;
        }
        let next_orientation = input.and_then(|input| input.calibrated);
        let next_rotation_at = input
            .filter(|_| next_orientation.is_some())
            .and_then(|input| input.last_rotation_at);
        let prev_orientation = self.orientations[bone.index()];
        self.last_rotation_at[bone.index()] = next_rotation_at;
        if prev_orientation != next_orientation {
            self.orientations[bone.index()] = next_orientation;
            if relaxed_pose::is_posture_bone(bone) {
                self.posture_dirty = true;
                if prev_orientation.is_some() != next_orientation.is_some() {
                    cal_changed = true;
                }
            }
        }
        let is_fallback = assigned_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.fallback_active)
        });
        let is_active = assigned_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.active().is_some() && !row.fallback_active)
        });
        if let Some(key) = assigned_key
            && !is_fallback
            && let Some(input) = self.inputs.get_mut(&key)
        {
            if let (Some((at, _)), Some(rotation)) = (input.raw, input.calibrated)
                && input.last_sent_rotation != Some(rotation)
            {
                solver.set_rotation(bone, at, rotation);
                input.last_sent_rotation = Some(rotation);
            }
            if is_active {
                if let Some((at, position)) = input.position
                    && input.last_sent_position != Some(position)
                {
                    solver.set_position_at(bone, at, position);
                    input.last_sent_position = Some(position);
                }
            } else if bone != Bone::Head {
                solver.clear_position(bone);
                input.last_sent_position = None;
            }
        } else {
            if let Some(key) = assigned_key
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.clear_last_sent();
            }
            solver.clear_input(bone);
        }
        if cal_changed {
            self.bump_calibration_status();
        }
    }

    fn sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        sample: &RawSample,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let row = self.trackers.get(key).expect("registered sample tracker");
        let bone = row.assigned_bone;
        let old_status = row.status;
        let was_active = old_status.active().is_some();
        let waking =
            self.inputs[&key].transport_status == TrackerStatus::Active(ActiveStatus::Sleeping);
        self.touch(key, sample.captured_at);
        if sample.rotation.is_some() {
            self.connection_health.note_rotation(at, key);
        }
        let tracker = self
            .inputs
            .get_mut(&key)
            .expect("registered sample tracker");
        if waking
            || tracker
                .wom_deadline
                .is_some_and(|deadline| sample.captured_at.0 > deadline)
        {
            tracker.wom_deadline = None;
        }
        if let Some(position) = sample.position {
            tracker.raw_position = Some((sample.pose_time, position));
            tracker.last_raw_position_at = Some(sample.captured_at);
        }
        if sample.accel_mps2.is_some() {
            tracker.last_accel_at = Some(sample.captured_at);
        }
        let mut yaw = None;
        if let Some(raw) = sample.rotation {
            let prior = tracker.yaw.accumulated_yaw_rad();
            let calibration = tracker.calibration;
            let rate = if self.stay_aligned_enabled {
                tracker.yaw_rate
            } else {
                0.0
            };
            let unadjusted = calibration.calibrated(raw, if rate == 0.0 { 0.0 } else { prior });
            if tracker
                .raw
                .is_none_or(|(_, previous)| raw.is_distinct_from(previous))
            {
                tracker.motion.observe(sample.captured_at, raw, unadjusted);
            }
            let observation = YawObservation {
                bone,
                motion: tracker.motion.motion,
                calibration: tracker.calibration,
                poses: self.relaxed,
                pause_centering_when_not_upright: self.stay_aligned_pause_not_upright,
            };
            // Only the sampled, moving branch gathers calibrated tracker observations.
            let neighbors = &mut self.neighbor_scratch;
            let orientations = &self.orientations;
            let rotation_times = &self.last_rotation_at;
            let keys = &self.trackers;
            let sample_time = sample.captured_at;
            let current =
                tracker
                    .yaw
                    .on_observation(sample.captured_at, raw, rate, observation, || {
                        let mut len = 0;
                        for row in keys.iter() {
                            let (Some(other_bone), Some(status)) =
                                (row.assigned_bone, row.status.active())
                            else {
                                continue;
                            };
                            let (calibrated, age) = if row.key == key {
                                (Some(unadjusted), Duration::ZERO)
                            } else {
                                (
                                    orientations[other_bone.index()],
                                    rotation_times[other_bone.index()].map_or(Duration::MAX, |t| {
                                        if let Some(age) = sample_time.0.checked_since(t.0) {
                                            age
                                        } else if t.0.checked_since(sample_time.0)
                                            <= Some(Duration::from_millis(50))
                                        {
                                            Duration::ZERO
                                        } else {
                                            Duration::MAX
                                        }
                                    }),
                                )
                            };
                            if let Some(calibrated_world) = calibrated {
                                neighbors[len] = YawNeighbor {
                                    bone: other_bone,
                                    status,
                                    calibrated_world,
                                    age,
                                };
                                len += 1;
                            }
                        }
                        &neighbors[..len]
                    });
            tracker.raw = Some((sample.pose_time, raw));
            tracker.last_rotation_at = Some(sample.captured_at);
            tracker.calibrated = Some(if current == prior || rate == 0.0 {
                unadjusted
            } else {
                calibration.calibrated(raw, current)
            });
            yaw = (current != prior).then_some(current.to_degrees());
        }
        let position_updated = sample.position.is_some()
            || (sample.rotation.is_some() && tracker.raw_position.is_some());
        if position_updated {
            tracker.position = tracker.effective_position(bone);
        }
        let tps = tracker.tps.sample(sample.captured_at.0);
        let status = tracker.status();
        let calibrated = tracker.calibrated;
        let resolved_position = tracker.position;
        let prev_raw_xyzw = tracker.last_raw_rotation_xyzw;
        let latest_raw_attitude = tracker.raw.map(|(_, raw)| raw.attitude());
        let raw_orientation = sample.rotation.map(|raw| raw.attitude().into_space());
        let display_orientation = raw_orientation.map(|raw_orientation| {
            if bone.is_some() {
                calibrated.unwrap_or(raw_orientation)
            } else {
                raw_orientation
            }
        });
        let rotation_xyzw = display_orientation
            .map(Rotation::xyzw)
            .filter(|q| q.iter().all(|v| v.is_finite()));
        let raw_rotation_xyzw = raw_orientation
            .map(Rotation::xyzw)
            .filter(|q| q.iter().all(|v| v.is_finite()));
        let accel_mps2 = sample
            .accel_mps2
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let position_m = resolved_position
            .filter(|_| position_updated)
            .map(|(_, point)| point.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let mag_ut = sample
            .mag_ut
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let stay_aligned_locked = tracker.stay_aligned_locked();
        let stay_aligned_yaw_deg =
            match yaw.filter(|_| self.stay_aligned_enabled && tracker.yaw_rate != 0.0) {
                Some(deg) => {
                    tracker
                        .status()
                        .is_present()
                        .then_some(if deg == 0.0 { 0.0 } else { deg })
                }
                None => tracker.stay_aligned_yaw_deg(self.stay_aligned_enabled),
            };
        let has_position = resolved_position.is_some();
        let bone = bone.filter(|_| status.active().is_some());
        let origin = tracker.origin;
        let linear_accel = sample
            .accel_mps2
            .map(|value| tracker.world_acceleration(value, self.stay_aligned_enabled));
        let step_accel = sample
            .accel_mps2
            .map(|value| tracker.world_acceleration(value, false));
        let linear_accel_mps2 = linear_accel
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let acceleration = bone.and(linear_accel);
        let (diag_adjusted_rotation_deg, diag_raw_rotation_deg) =
            match (display_orientation, raw_orientation) {
                (Some(disp), Some(_)) if rotation_xyzw == raw_rotation_xyzw => {
                    let deg = orientation_to_deg(disp);
                    (deg, deg)
                }
                _ => (
                    display_orientation.and_then(orientation_to_deg),
                    raw_orientation.and_then(orientation_to_deg),
                ),
            };
        if diag_raw_rotation_deg.is_some()
            || diag_adjusted_rotation_deg.is_some()
            || accel_mps2.is_some()
            || linear_accel_mps2.is_some()
        {
            sink.on_tracker_imu(crate::TrackerImuSample {
                key,
                captured_at: sample.captured_at,
                raw_rotation_deg: diag_raw_rotation_deg,
                adjusted_rotation_deg: diag_adjusted_rotation_deg,
                raw_accel_mps2: accel_mps2,
                linear_accel_mps2,
            });
        }
        let (prev_rotation_xyzw, prev_rotation_deg, prev_raw_rotation_deg) = {
            let row = self.trackers.get(key).expect("registered sample tracker");
            (row.rotation_xyzw, row.rotation_deg, row.raw_rotation_deg)
        };
        let display_moved = prev_rotation_deg.is_none()
            || quat_moved_past_euler_deadband(prev_rotation_xyzw, rotation_xyzw);
        let raw_moved = prev_raw_rotation_deg.is_none()
            || quat_moved_past_euler_deadband(prev_raw_xyzw, raw_rotation_xyzw);
        let rotation_deg = if display_moved {
            diag_adjusted_rotation_deg
        } else {
            None
        };
        let raw_rotation_deg = if raw_moved {
            diag_raw_rotation_deg
        } else {
            None
        };
        if let Some(raw_accel) = accel_mps2 {
            let config = self.settings.tracker_action_config();
            let prev_tap = self.tap_detector.last_setup_tap();
            self.tap_detector.on_accel(
                tap_detection::TapContext {
                    key,
                    origin,
                    bone,
                    active_bones: self.tracked_physical_bones,
                    rotation: latest_raw_attitude,
                },
                sample.captured_at.0,
                raw_accel,
                config,
            );
            if self.tap_detector.last_setup_tap() != prev_tap {
                self.bump_calibration_status();
            }
        }
        if status != old_status {
            self.sync_status(key, solver);
        }
        if let Some(bone) = bone {
            if sample.rotation.is_some() {
                self.last_rotation_at[bone.index()] = Some(sample.captured_at);
            }
            let prev_orientation = self.orientations[bone.index()];
            if prev_orientation != calibrated {
                self.orientations[bone.index()] = calibrated;
                if relaxed_pose::is_posture_bone(bone) {
                    self.posture_dirty = true;
                    if prev_orientation.is_some() != calibrated.is_some() {
                        self.bump_calibration_status();
                    }
                }
            }
            if sample.rotation.is_some() || sample.position.is_some() {
                self.active_inputs |= 1 << bone.index();
            }
            if was_active {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered sample tracker");
                if let Some(rotation) = calibrated.filter(|_| sample.rotation.is_some())
                    && input.last_sent_rotation != Some(rotation)
                {
                    solver.set_rotation(bone, sample.pose_time, rotation);
                    input.last_sent_rotation = Some(rotation);
                }
                if let Some((pose_time, position)) = resolved_position.filter(|_| position_updated)
                    && input.last_sent_position != Some(position)
                {
                    solver.set_position_at(bone, pose_time, position);
                    input.last_sent_position = Some(position);
                }
            }
            if let Some(acceleration) = acceleration {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered sample tracker");
                if input.last_sent_acceleration != Some(acceleration) {
                    solver.set_acceleration(bone, acceleration);
                    input.last_sent_acceleration = Some(acceleration);
                }
            }
            self.observe_calibration(
                key,
                bone,
                sample,
                resolved_position.map(|(_, position)| position),
                calibrated,
                step_accel,
                has_position,
            );
            let ab_raw_pos = sample.position.map(|pos| (sample.pose_time, pos));
            let ab_rot = calibrated
                .filter(|_| sample.rotation.is_some())
                .map(|r| (sample.pose_time, r));
            let ab_accel_sq = sample.accel_mps2.and_then(|v| {
                let sq = v.length_sq();
                sq.is_finite().then_some((sample.pose_time, sq))
            });
            self.on_autobone_sample(at, key, Some(bone), ab_raw_pos, ab_rot, ab_accel_sq);
        } else if !has_position
            && status.active().is_some()
            && self.resets.step_mounting.has_selected_trackers()
            && let Some(raw_accel) = sample.accel_mps2
        {
            let accel = self.inputs[&key].world_acceleration(raw_accel, false);
            self.resets.step_mounting.observe_tracker_acceleration(
                tracker_key_id(key),
                slimevr_solver::AccelerationSample {
                    at: sample.captured_at.0,
                    acceleration: accel,
                },
            );
        }
        if sample.position.is_some() {
            let mut facts = self
                .trackers
                .facts(key)
                .expect("registered positional tracker");
            if !facts.has_position {
                facts.has_position = true;
                self.trackers
                    .set_facts(key, facts)
                    .expect("registered positional tracker");
                self.changed();
            }
        }
        let row = self.trackers.get(key).expect("registered sample tracker");
        let rotation_deg = rotation_deg.or(row.rotation_deg);
        let raw_rotation_deg = raw_rotation_deg.or(row.raw_rotation_deg);
        let rotation_xyzw = rotation_xyzw.or(row.rotation_xyzw);
        let accel_mps2 = accel_mps2.or(row.accel_mps2);
        let position_m = position_m.or(row.position_m);
        let mag_ut = mag_ut.or(row.mag_ut);
        // Apply sub-visual display deadbands before advancing overview/row revisions so
        // stationary IMU noise does not churn UI snapshots hundreds of times per second.
        if tps.is_some_and(|rate| rate != row.tps)
            || opt_f32_changed(row.stay_aligned_yaw_deg, stay_aligned_yaw_deg, 0.05)
            || opt_array_changed(row.rotation_deg, rotation_deg, 0.05)
            || opt_array_changed(row.raw_rotation_deg, raw_rotation_deg, 0.05)
            || opt_quat_changed(row.rotation_xyzw, rotation_xyzw, 5e-4)
            || opt_array_changed(row.accel_mps2, accel_mps2, 0.05)
            || opt_array_changed(row.position_m, position_m, 5e-4)
            || opt_array_changed(row.mag_ut, mag_ut, 0.15)
            || stay_aligned_locked != row.stay_aligned_locked
        {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered sample tracker");
            *row.row_revision = revision;
            *row.rotation_deg = rotation_deg;
            *row.raw_rotation_deg = raw_rotation_deg;
            *row.rotation_xyzw = rotation_xyzw;
            *row.accel_mps2 = accel_mps2;
            *row.position_m = position_m;
            *row.mag_ut = mag_ut;
            *row.stay_aligned_locked = stay_aligned_locked;
            *row.stay_aligned_yaw_deg = stay_aligned_yaw_deg;
            if let Some(rate) = tps {
                *row.tps = rate;
            }
            if raw_moved
                && let Some(raw_xyzw) = raw_rotation_xyzw
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.last_raw_rotation_xyzw = Some(raw_xyzw);
            }
        }
    }

    fn connected(&self, origin: TransportOrigin) -> bool {
        self.sessions
            .values()
            .any(|session| session.origin == origin)
    }

    #[cfg(test)]
    pub(crate) fn tracker_facts(&self, key: TrackerKey) -> Option<TrackerFacts> {
        self.trackers.facts(key)
    }

    pub(crate) fn calibration_status(&self) -> crate::CalibrationStatusSnapshot {
        crate::CalibrationStatusSnapshot {
            mounting_available: self.mounting_available,
            height_status: self.height.status(),
            height_result_metres: self.height.result().map(|height| height.0),
            step_mounting_lifecycle: self.resets.lifecycle(),
            step_mounting_status: self.resets.step_mounting.status(),
            driver_connected: self.connected(TransportOrigin::Driver),
            tracked_physical_bones: self.tracked_physical_bones,
            stay_aligned_recording: self
                .relaxed_recording
                .as_ref()
                .map(relaxed_pose::Recording::snapshot),
            stay_aligned_detected_pose: if self.posture_dirty {
                self.detect_stay_aligned_posture()
            } else {
                self.cached_posture
            },
            stay_aligned_missing_parts: self.stay_aligned_missing_parts(),
            last_tap_setup: self.tap_detector.last_setup_tap(),
            autobone: self.autobone.snapshot(
                self.autobone_worker_available,
                self.autobone_readiness(self.last_engine_at),
            ),
        }
    }

    pub(crate) fn flush_topology(&mut self, sink: &mut impl EngineSink) {
        if !std::mem::take(&mut self.topology_dirty) {
            return;
        }
        let driver_active =
            self.settings.driver_enabled() && self.connected(TransportOrigin::Driver);
        let routing_bones = self.tracked_physical_bones
            | if self.settings.fallback_tracking() {
                self.fallback_physical_bones
            } else {
                0
            };
        // The host can also explicitly start OSC bridges independently of the profile.
        let mut routes = self.settings.effective_routes(
            routing_bones,
            driver_active,
            self.settings.vrchat_osc_enabled() || self.connected(TransportOrigin::VrChatOsc),
            self.settings.vmc_enabled() || self.connected(TransportOrigin::Vmc),
        );
        if driver_active
            && let Some(key) = self.trackers.assigned_to(Bone::Head)
            && self.inputs.get(&key).is_some_and(|input| {
                input.origin == TransportOrigin::Driver && input.status().active().is_some()
            })
        {
            routes[Bone::Head.index()] |= slimevr_domain::ROUTE_DRIVER;
        }
        let latest = self.topology.latest();
        let rows = || {
            self.trackers
                .iter()
                .map(|r| (r.key, r.assigned_bone, r.status))
        };
        if latest.active_routes == routes && rows().eq(latest.driver_trackers.iter().copied()) {
            return;
        }
        let hand_route_mask = slimevr_domain::ROUTE_DRIVER;
        let prev_hands_routed = (latest.active_routes[Bone::LeftHand.index()]
            | latest.active_routes[Bone::RightHand.index()])
            & hand_route_mask
            != 0;
        let next_hands_routed = (routes[Bone::LeftHand.index()] | routes[Bone::RightHand.index()])
            & hand_route_mask
            != 0;
        let topology = BridgeTopology {
            topology_revision: Revision(latest.topology_revision.0 + 1),
            active_routes: routes,
            driver_trackers: rows().collect(),
        };
        self.topology.publish(topology.clone());
        if prev_hands_routed != next_hands_routed {
            self.changed();
        }
        sink.on_effect(EngineEffect::TopologyChanged(topology));
    }

    pub(crate) fn evaluate_checklist(&self) -> crate::ChecklistSnapshot {
        let driver_connected = self.connected(TransportOrigin::Driver);
        let routes = &self.topology.latest().active_routes;
        let public_refs: Option<Vec<Option<&str>>> = self
            .host_checklist
            .public_networks
            .as_ref()
            .map(|list| list.iter().map(|entry| entry.as_deref()).collect());
        let context = ChecklistContext {
            steamvr_driver_connected: driver_connected,
            can_do_mounting_reset: self.mounting_available,
            left_hand_routed_to_driver: routes[Bone::LeftHand.index()]
                & slimevr_domain::ROUTE_DRIVER
                != 0,
            right_hand_routed_to_driver: routes[Bone::RightHand.index()]
                & slimevr_domain::ROUTE_DRIVER
                != 0,
            osc_tracking_disabled_in_vrchat: self.host_checklist.osc_tracking_disabled_in_vrchat,
            vrchat_settings_valid: self.host_checklist.vrchat_settings_valid,
            public_networks: public_refs.as_deref(),
        };
        let report = self
            .checklist
            .evaluate(&self.trackers, &self.settings, context);
        let mut enabled_bits = report
            .steps
            .iter()
            .filter(|step| step.enabled)
            .fold(0u32, |bits, step| bits | step.step.bit());
        let mut pending_bits = report.pending_bits();
        if self.host_checklist.desktop_steamvr_supported && self.settings.driver_enabled() {
            enabled_bits |= crate::CHECKLIST_STEAMVR_DISCONNECTED_BIT
                | crate::CHECKLIST_STANDABLE_INSTALLED_BIT;
            if !driver_connected && !self.settings.checklist_step_muted("STEAMVR_DISCONNECTED") {
                pending_bits |= crate::CHECKLIST_STEAMVR_DISCONNECTED_BIT;
            }
            if self.host_checklist.standable_installed
                && !self.settings.checklist_step_muted("STANDABLE_INSTALLED")
            {
                pending_bits |= crate::CHECKLIST_STANDABLE_INSTALLED_BIT;
            }
        }
        let affected_trackers = report
            .steps
            .into_iter()
            .filter(|step| !step.affected_trackers.is_empty())
            .map(|step| (step.step, step.affected_trackers.into_boxed_slice()))
            .collect();
        crate::ChecklistSnapshot {
            enabled_bits,
            pending_bits,
            public_adapters: report.public_adapters,
            affected_trackers,
            steamvr_driver_connected: driver_connected,
            steamvr_driver_installed: self.host_checklist.steamvr_driver_installed,
            steamvr_driver_blocked: self.host_checklist.steamvr_driver_blocked,
            steamvr_driver_enabled_in_steamvr: self
                .host_checklist
                .steamvr_driver_enabled_in_steamvr,
            standable_installed: self.host_checklist.standable_installed,
        }
    }

    pub(crate) fn project_overview(&self) -> (OverviewSnapshot, crate::ChecklistSnapshot) {
        let checklist = self.evaluate_checklist();
        let overview = OverviewBuilder {
            accepted_revision: self.accepted_revision,
            applied_revision: self.accepted_revision,
            durable_revision: self.durable_revision,
            profile_epoch: self.epoch,
            selected_settings_profile: &self.global.selected_settings_profile,
            selected_user_profile: &self.global.selected_user_profile,
            tracking_paused: self.paused,
            checklist_bits: checklist.pending_bits,
            last_reset: self.last_reset,
        }
        .build(&self.trackers, &self.dongles);
        (overview, checklist)
    }

    fn lowest_hand_observation(&self) -> Option<(Bone, HeightObservation)> {
        [Bone::LeftHand, Bone::RightHand]
            .into_iter()
            .filter_map(|hand| {
                let key = self.trackers.assigned_to(hand)?;
                let row = self.trackers.get(key)?;
                row.status.active()?;
                let input = self.inputs.get(&key)?;
                let (_, position) = input.position?;
                let rotation = input.calibrated?;
                Some((hand, HeightObservation { position, rotation }))
            })
            .min_by(|(_, a), (_, b)| a.position.0[1].total_cmp(&b.position.0[1]))
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "forwards precomputed sample calibration inputs"
    )]
    fn observe_calibration(
        &mut self,
        key: TrackerKey,
        bone: Bone,
        sample: &RawSample,
        adjusted_position: Option<Point<WorldSpace>>,
        rotation: Option<Orientation>,
        acceleration: Option<Vector<WorldSpace>>,
        has_position: bool,
    ) {
        if bone == Bone::Head {
            if let (Some(position), Some(rotation)) = (adjusted_position, rotation) {
                let observation = HeightObservation { position, rotation };
                self.height.observe_head(sample.captured_at.0, observation);
                self.resets
                    .step_mounting
                    .observe_head(sample.captured_at.0, position);
            }
        } else if matches!(bone, Bone::LeftHand | Bone::RightHand)
            && let Some((lowest_bone, observation)) = self.lowest_hand_observation()
            && lowest_bone == bone
        {
            self.height
                .observe_controller(sample.captured_at.0, observation);
        }
        if !has_position && let Some(acceleration) = acceleration {
            let accel_sample = slimevr_solver::AccelerationSample {
                at: sample.captured_at.0,
                acceleration,
            };
            if self.resets.step_mounting.has_selected_trackers() {
                self.resets
                    .step_mounting
                    .observe_tracker_acceleration(tracker_key_id(key), accel_sample);
            } else {
                self.resets
                    .step_mounting
                    .observe_acceleration(bone, accel_sample);
            }
        }
    }
}

fn tracker_key_id(key: TrackerKey) -> u64 {
    (u64::from(key.generation) << 32) | u64::from(key.slot)
}

fn is_output_transport(origin: TransportOrigin) -> bool {
    matches!(
        origin,
        TransportOrigin::Driver | TransportOrigin::VrChatOsc | TransportOrigin::Vmc
    )
}

fn sorted_profile_names<T>(active: &str, inactive: &BTreeMap<String, T>) -> Vec<String> {
    let mut names = Vec::with_capacity(inactive.len() + 1);
    names.push(active.to_owned());
    names.extend(inactive.keys().cloned());
    names.sort();
    names.dedup();
    names
}

fn configured_udp_disconnect(settings: &SettingsProfile) -> Duration {
    let delay = Duration::try_from_secs_f32(settings.udp_timeout_delay().max(0.0))
        .unwrap_or(Duration::from_secs(15));
    UDP_TIMEOUT.saturating_add(delay)
}

#[inline]
fn orientation_to_deg(orientation: Orientation) -> Option<[f32; 3]> {
    let degrees = orientation
        .to_euler_yxz()
        .map(|angle| (angle.to_degrees() * 100.0).round() / 100.0);
    degrees
        .iter()
        .all(|angle| angle.is_finite())
        .then_some(degrees)
}

#[inline]
fn opt_f32_changed(old: Option<f32>, new: Option<f32>, eps: f32) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => !b.is_finite() || (a - b).abs() >= eps,
        _ => true,
    }
}

#[inline]
fn opt_i8_changed(old: Option<i8>, new: Option<i8>, eps: i8) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => (i16::from(a) - i16::from(b)).abs() >= i16::from(eps),
        _ => true,
    }
}

#[inline]
fn opt_array_changed<const N: usize>(
    old: Option<[f32; N]>,
    new: Option<[f32; N]>,
    eps: f32,
) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => a
            .iter()
            .zip(b.iter())
            .any(|(&x, &y)| !y.is_finite() || (x - y).abs() >= eps),
        _ => true,
    }
}

#[inline]
fn opt_quat_changed(old: Option<[f32; 4]>, new: Option<[f32; 4]>, eps: f32) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => {
            if b.iter().any(|v| !v.is_finite()) {
                return true;
            }
            let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs();
            (1.0 - dot) >= eps
        }
        _ => true,
    }
}

/// Returns `true` when the quaternion moved enough to potentially exceed the 0.05° Euler deadband.
#[inline]
fn quat_moved_past_euler_deadband(old: Option<[f32; 4]>, new: Option<[f32; 4]>) -> bool {
    const COMPONENT_EPS: f32 = 1e-5;
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => {
            if b.iter().any(|v| !v.is_finite()) {
                return true;
            }
            let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
            let sign = if dot < 0.0 { -1.0 } else { 1.0 };
            (0..4).any(|i| (a[i] - sign * b[i]).abs() >= COMPONENT_EPS)
        }
        _ => true,
    }
}

#[cfg(test)]
pub(crate) struct TrackerMotionTestAccess(TrackerMotion);

#[cfg(test)]
impl TrackerMotionTestAccess {
    pub(crate) fn new() -> Self {
        Self(TrackerMotion::default())
    }

    pub(crate) fn observe(&mut self, at: CaptureTime, raw: RawRotation, calibrated: Orientation) {
        self.0.observe(at, raw, calibrated);
    }

    pub(crate) fn locked_orientation(&self) -> Option<Orientation> {
        match self.0.motion {
            YawMotion::Resting(q) => Some(q),
            _ => None,
        }
    }

    pub(crate) fn is_started_rotating(&self) -> bool {
        matches!(self.0.motion, YawMotion::StartedRotating)
    }
}
