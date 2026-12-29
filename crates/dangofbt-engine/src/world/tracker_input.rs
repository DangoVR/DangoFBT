use std::collections::BTreeMap;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, BoneSpace, CaptureTime, ChannelIndex, DongleId, FusionBackend, LiveChannel,
    MonoTime, Point, PoseTime, RawRotation, RawSample, SensorSpace, TrackerHardwareMeta,
    TrackerKey, TrackerStatus, TransportOrigin, Vector, WatchdogPolicy, WorldSpace,
};
use dangofbt_solver::{JointSensorAxes, TrackerCalibration};
use dangofbt_state::{TrackerCalibrationSummary, TrackerFirmwareState};

use super::telemetry::{PacketLossHistory, PacketRate, TempWarmupHistory};
use super::timed_history::TimedHistory;
use super::{Mounting, OK, Orientation};

pub(super) const UDP_TIMEOUT: Duration = Duration::from_secs(5);
pub(super) const HID_TIMEOUT: Duration = Duration::from_secs(2);
pub(super) const WOM_WINDOW: Duration = Duration::from_secs(3);
pub(super) const WOM_ROLLOVER_GRACE: Duration = Duration::from_secs(15);
pub(super) const UNANNOUNCED_WAKE_NONCE_WINDOW: Duration = Duration::from_secs(5);
pub(super) const FIRMWARE_NOTICE_TTL: Duration = Duration::from_secs(3);

const ACCEL_ANOMALY_ROT_WINDOW_SECS: f32 = 0.10;
const ACCEL_ANOMALY_MAX_GAP_SECS: f32 = 0.50;
const ACCEL_ANOMALY_STILL_OMEGA_DEG_PER_SEC: f32 = 12.0;
const ACCEL_ANOMALY_FAST_STEP_DEG: f32 = 3.0;
const ACCEL_ANOMALY_FAST_RATE_DEG_PER_SEC: f32 = 60.0;
const ACCEL_ANOMALY_FAST_RATE_MIN_STEP_DEG: f32 = 0.25;
const ACCEL_ANOMALY_EMA_TAU_SECS: f32 = 0.20;
const ACCEL_ANOMALY_THRESHOLD_MPS2: f32 = 1.2;
const ACCEL_ANOMALY_MIN_DURATION_SECS: f32 = 0.8;

/// Zero-allocation rolling detector for sustained linear acceleration while an IMU tracker is
/// rotationally stationary — the signature of a bad 6-sided accelerometer calibration.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct AccelCalibrationAnomalyDetector {
    rot_anchor: Option<(PoseTime, RawRotation)>,
    last_rot: Option<(PoseTime, RawRotation)>,
    still: bool,
    last_accel_at: Option<PoseTime>,
    accel_vec_ema: [f32; 3],
    accel_ema_initialized: bool,
    anomaly_secs: f32,
    latched_mps2: Option<f32>,
}

// Transient live-session diagnostic state; omitted from DANGO v3 checkpoints so existing
// recordings remain readable and recompute diagnostics directly from raw samples.
impl bincode::Encode for AccelCalibrationAnomalyDetector {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        Ok(())
    }
}

impl<C> bincode::Decode<C> for AccelCalibrationAnomalyDetector {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        _decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self::default())
    }
}

bincode::impl_borrow_decode!(AccelCalibrationAnomalyDetector);

const HEAD_REWIND_VEL_EMA_TAU_SECS: f32 = 0.016;
const HEAD_REWIND_MAX_VEL_GAP_SECS: f32 = 0.050;
const HEAD_REWIND_SPIKE_MIN_DIST_M: f32 = 0.004;
const HEAD_REWIND_SPIKE_MAX_SPEED_MPS: f32 = 2.5;
const HEAD_REWIND_TELEPORT_DIST_M: f32 = 0.060;
const HEAD_REWIND_MAX_TRACKED_SPEED_MPS: f32 = 2.0;
const HEAD_REWIND_STATIC_SPEED_MPS: f32 = 0.015;
const HEAD_REWIND_COAST_TAU_SECS: f32 = 0.025;
const HEAD_REWIND_MAX_COAST_DIST_M: f32 = 0.025;
const HEAD_REWIND_MAX_COAST_HOLD_SECS: f32 = 0.150;

/// Transient optical-rewind velocity-coast and lockstep-corroboration state.
/// Omitted from DANGO checkpoints so recorded streams recompute it from raw samples.
#[derive(Debug, Clone, Copy)]
pub(super) struct HeadRewindState {
    last_good_pos: Option<(PoseTime, Point<WorldSpace>)>,
    vel_ema: Vector<WorldSpace>,
    rewind_started_at: Option<PoseTime>,
    last_rewind_at: Option<PoseTime>,
}

impl Default for HeadRewindState {
    fn default() -> Self {
        Self {
            last_good_pos: None,
            vel_ema: Vector::ZERO,
            rewind_started_at: None,
            last_rewind_at: None,
        }
    }
}

impl bincode::Encode for HeadRewindState {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        Ok(())
    }
}

impl<C> bincode::Decode<C> for HeadRewindState {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        _decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self::default())
    }
}

bincode::impl_borrow_decode!(HeadRewindState);

impl HeadRewindState {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn observe_good_position(&mut self, at: PoseTime, pos: Point<WorldSpace>) {
        self.rewind_started_at = None;
        if let Some((prev_at, prev_pos)) = self.last_good_pos {
            if let Some(dt_dur) = at.0.checked_since(prev_at.0) {
                let dt = dt_dur.as_secs_f32();
                if dt > HEAD_REWIND_MAX_VEL_GAP_SECS {
                    self.vel_ema = Vector::ZERO;
                } else if dt >= 0.0005 {
                    let delta = pos - prev_pos;
                    let dist = delta.length();
                    if dist > HEAD_REWIND_TELEPORT_DIST_M {
                        self.vel_ema = Vector::ZERO;
                    } else {
                        let v_inst = delta.scale(dt.recip());
                        let speed = v_inst.length();
                        if !(dist > HEAD_REWIND_SPIKE_MIN_DIST_M
                            && speed > HEAD_REWIND_SPIKE_MAX_SPEED_MPS)
                        {
                            let v_clamped = if speed > HEAD_REWIND_MAX_TRACKED_SPEED_MPS {
                                v_inst.scale(HEAD_REWIND_MAX_TRACKED_SPEED_MPS / speed)
                            } else {
                                v_inst
                            };
                            let alpha = 1.0 - (-dt / HEAD_REWIND_VEL_EMA_TAU_SECS).exp();
                            self.vel_ema = self.vel_ema + (v_clamped - self.vel_ema).scale(alpha);
                            if self.vel_ema.length_sq() < 1e-6 {
                                self.vel_ema = Vector::ZERO;
                            }
                        }
                    }
                }
            } else {
                self.vel_ema = Vector::ZERO;
            }
        }
        self.last_good_pos = Some((at, pos));
    }

    pub(super) fn note_companion_rewind(&mut self, at: PoseTime) {
        self.last_rewind_at = Some(at);
    }

    pub(super) fn recent_rewind(&self, at: PoseTime, window: Duration) -> bool {
        self.last_rewind_at
            .and_then(|last| at.0.checked_since(last.0))
            .is_some_and(|age| age <= window)
    }

    pub(super) fn coast_during_rewind(&mut self, at: PoseTime) -> Option<Point<WorldSpace>> {
        self.last_rewind_at = Some(at);
        let (anchor_at, anchor_pos) = self.last_good_pos?;
        let start = *self.rewind_started_at.get_or_insert(anchor_at);
        let t_held =
            at.0.checked_since(start.0)?
                .as_secs_f32()
                .clamp(0.0, HEAD_REWIND_MAX_COAST_HOLD_SECS);
        if self.vel_ema.length_sq() < HEAD_REWIND_STATIC_SPEED_MPS * HEAD_REWIND_STATIC_SPEED_MPS {
            return None;
        }
        let eff_dt =
            HEAD_REWIND_COAST_TAU_SECS * (1.0 - (-t_held / HEAD_REWIND_COAST_TAU_SECS).exp());
        let mut offset = self.vel_ema.scale(eff_dt);
        let dist = offset.length();
        if dist > HEAD_REWIND_MAX_COAST_DIST_M {
            offset = offset.scale(HEAD_REWIND_MAX_COAST_DIST_M / dist);
        }
        Some(anchor_pos + offset)
    }
}

impl AccelCalibrationAnomalyDetector {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) const fn latched_mps2(&self) -> Option<f32> {
        self.latched_mps2
    }

    pub(super) fn observe(
        &mut self,
        pose_time: PoseTime,
        rotation: Option<RawRotation>,
        accel_mps2: Option<Vector<SensorSpace>>,
    ) {
        if let Some(rot) = rotation {
            let mut gap_reset = false;
            if let Some((last_at, last_rot)) = self.last_rot {
                let Some(dt_dur) = pose_time.0.checked_since(last_at.0) else {
                    return;
                };
                let dt = dt_dur.as_secs_f32();
                if dt > ACCEL_ANOMALY_MAX_GAP_SECS {
                    self.rot_anchor = Some((pose_time, rot));
                    self.still = false;
                    self.anomaly_secs = 0.0;
                    self.accel_ema_initialized = false;
                    gap_reset = true;
                } else if dt > 0.001 {
                    let step_deg = last_rot
                        .attitude()
                        .angle_between(rot.attitude())
                        .to_degrees();
                    if step_deg > ACCEL_ANOMALY_FAST_STEP_DEG
                        || (step_deg / dt > ACCEL_ANOMALY_FAST_RATE_DEG_PER_SEC
                            && step_deg > ACCEL_ANOMALY_FAST_RATE_MIN_STEP_DEG)
                    {
                        self.still = false;
                        self.anomaly_secs = 0.0;
                        self.rot_anchor = Some((pose_time, rot));
                    }
                }
            }
            self.last_rot = Some((pose_time, rot));
            if !gap_reset {
                if let Some((anchor_at, anchor_rot)) = self.rot_anchor {
                    if let Some(dt_anchor) = pose_time.0.checked_since(anchor_at.0) {
                        let dt_anchor = dt_anchor.as_secs_f32();
                        if dt_anchor > ACCEL_ANOMALY_MAX_GAP_SECS {
                            self.still = false;
                            self.anomaly_secs = 0.0;
                            self.rot_anchor = Some((pose_time, rot));
                        } else if dt_anchor >= ACCEL_ANOMALY_ROT_WINDOW_SECS {
                            let omega_deg_s = anchor_rot
                                .attitude()
                                .angle_between(rot.attitude())
                                .to_degrees()
                                / dt_anchor;
                            if omega_deg_s < ACCEL_ANOMALY_STILL_OMEGA_DEG_PER_SEC {
                                self.still = true;
                            } else {
                                self.still = false;
                                self.anomaly_secs = 0.0;
                            }
                            self.rot_anchor = Some((pose_time, rot));
                        }
                    }
                } else {
                    self.rot_anchor = Some((pose_time, rot));
                }
            }
        }

        if let Some(accel) = accel_mps2
            && accel.0.iter().all(|axis| axis.is_finite())
        {
            let dt = match self.last_accel_at {
                Some(prev) => match pose_time.0.checked_since(prev.0) {
                    Some(dur) => Some(dur.as_secs_f32()),
                    None => return,
                },
                None => None,
            };
            self.last_accel_at = Some(pose_time);
            if !self.accel_ema_initialized || dt.is_none_or(|d| d > ACCEL_ANOMALY_MAX_GAP_SECS) {
                self.accel_vec_ema = accel.0;
                self.accel_ema_initialized = true;
                self.anomaly_secs = 0.0;
            } else if let Some(dt) = dt
                && dt > 0.0
            {
                let alpha = 1.0 - (-dt / ACCEL_ANOMALY_EMA_TAU_SECS).exp();
                for i in 0..3 {
                    self.accel_vec_ema[i] += (accel.0[i] - self.accel_vec_ema[i]) * alpha;
                }
                let rot_fresh = self.last_rot.is_some_and(|(rot_at, _)| {
                    pose_time
                        .0
                        .checked_since(rot_at.0)
                        .is_some_and(|gap| gap.as_secs_f32() <= ACCEL_ANOMALY_MAX_GAP_SECS)
                });
                if self.still && rot_fresh {
                    let vmag = (self.accel_vec_ema[0] * self.accel_vec_ema[0]
                        + self.accel_vec_ema[1] * self.accel_vec_ema[1]
                        + self.accel_vec_ema[2] * self.accel_vec_ema[2])
                        .sqrt();
                    if vmag >= ACCEL_ANOMALY_THRESHOLD_MPS2 {
                        self.anomaly_secs += dt;
                        if self.anomaly_secs >= ACCEL_ANOMALY_MIN_DURATION_SECS {
                            self.latched_mps2 =
                                Some(self.latched_mps2.map_or(vmag, |prev| prev.max(vmag)));
                        }
                    } else {
                        self.anomaly_secs = 0.0;
                    }
                } else {
                    self.anomaly_secs = 0.0;
                }
            }
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct Session {
    pub(super) origin: TransportOrigin,
    pub(super) dongle: Option<DongleId>,
    pub(super) channels: BTreeMap<ChannelIndex, TrackerKey>,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct TrackerInput {
    pub(super) channel: LiveChannel,
    pub(super) origin: TransportOrigin,
    pub(super) first_seen: MonoTime,
    pub(super) last_seen: MonoTime,
    pub(super) wom_deadline: Option<MonoTime>,
    pub(super) wom_rollover_until: Option<MonoTime>,
    pub(super) wom_slept: bool,
    pub(super) shutdown_announced: bool,
    pub(super) silent_timeout_wake: bool,
    pub(super) pending_unannounced_nonce: Option<(u32, MonoTime)>,
    pub(super) power_notice_expires_at: Option<MonoTime>,
    pub(super) calibration_notice_expires_at: Option<MonoTime>,
    pub(super) last_firmware_calibration: Option<TrackerCalibrationSummary>,
    pub(super) occluded: bool,
    pub(super) transport_status: TrackerStatus,
    pub(super) temp_history: TempWarmupHistory,
    pub(super) raw: Option<(PoseTime, RawRotation)>,
    pub(super) last_rotation_at: Option<CaptureTime>,
    pub(super) last_raw_position_at: Option<CaptureTime>,
    pub(super) last_accel_at: Option<CaptureTime>,
    pub(super) raw_position: Option<(PoseTime, Point<WorldSpace>)>,
    pub(super) position: Option<(PoseTime, Point<WorldSpace>)>,
    pub(super) bone_offsets: BTreeMap<Bone, [f32; 3]>,
    pub(super) is_reliable_reference: bool,
    pub(super) intended_role: Option<Bone>,
    pub(super) calibrated: Option<Orientation>,
    pub(super) calibration: TrackerCalibration,
    pub(super) yaw_smoothing: Option<dangofbt_solver::YawResetSmoothing>,
    pub(super) manual_mounting: Mounting,
    pub(super) raw_rot_history: TimedHistory<RawRotation>,
    pub(super) accel_history: TimedHistory<Vector<SensorSpace>>,
    pub(super) pos_history: TimedHistory<Point<WorldSpace>>,
    pub(super) heading_yaw_rad: f32,
    pub(super) heading_sigma_deg: Option<f32>,
    pub(super) heading_mounting_mismatch_deg: Option<f32>,
    pub(super) accel_anomaly: AccelCalibrationAnomalyDetector,
    pub(super) head_rewind: HeadRewindState,
    pub(super) heading_locked: bool,
    pub(super) heading_gap_pending: bool,
    pub(super) firmware_rest: Option<bool>,
    pub(super) fusion_backend: Option<FusionBackend>,
    pub(super) joint_axes: JointSensorAxes,
    pub(super) yaw_rate: f32,
    pub(super) tps: PacketRate,
    pub(super) packet_loss: PacketLossHistory,
    pub(super) last_raw_rotation_xyzw: Option<[f32; 4]>,
    pub(super) last_sent_rotation: Option<Orientation>,
    pub(super) last_sent_position: Option<Point<WorldSpace>>,
    pub(super) last_sent_acceleration: Option<Vector<WorldSpace>>,
}

impl TrackerInput {
    pub(super) fn new(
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
            wom_rollover_until: None,
            wom_slept: false,
            shutdown_announced: false,
            silent_timeout_wake: false,
            pending_unannounced_nonce: None,
            power_notice_expires_at: None,
            calibration_notice_expires_at: None,
            last_firmware_calibration: None,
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
            raw_rot_history: TimedHistory::default(),
            accel_history: TimedHistory::default(),
            pos_history: TimedHistory::default(),
            heading_yaw_rad: 0.0,
            heading_sigma_deg: None,
            heading_mounting_mismatch_deg: None,
            accel_anomaly: AccelCalibrationAnomalyDetector::default(),
            head_rewind: HeadRewindState::default(),
            heading_locked: false,
            heading_gap_pending: false,
            firmware_rest: None,
            fusion_backend: None,
            joint_axes: JointSensorAxes::default(),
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

    pub(super) fn is_mountable_imu(&self) -> bool {
        !self.origin.policy().is_external_output()
            && !self.is_reliable_reference
            && self.raw_position.is_none()
    }

    pub(super) fn sync_reliable_reference(&mut self, assigned_bone: Option<Bone>) {
        self.calibration.reliable_reference = self.is_reliable_reference
            && assigned_bone.is_some()
            && assigned_bone == self.intended_role;
    }

    pub(super) fn clear_last_sent(&mut self) {
        self.last_sent_rotation = None;
        self.last_sent_position = None;
        self.last_sent_acceleration = None;
    }

    pub(super) fn clear_firmware_notices(&mut self, state: &mut TrackerFirmwareState) {
        self.power_notice_expires_at = None;
        self.calibration_notice_expires_at = None;
        state.power_phase = None;
        if state
            .calibration
            .is_some_and(|calibration| !calibration.is_active())
        {
            state.calibration = None;
        }
    }

    pub(super) fn clear_ankle_position(&mut self) {
        self.position = None;
        self.raw_position = None;
        self.last_raw_position_at = None;
        self.last_sent_position = None;
        self.head_rewind.clear();
    }

    pub(super) fn effective_position(
        &self,
        bone: Option<Bone>,
    ) -> Option<(PoseTime, Point<WorldSpace>)> {
        let (pose_time, raw_pos) = self.raw_position?;
        Some((
            pose_time,
            self.offset_position(bone, raw_pos, self.calibrated),
        ))
    }

    pub(super) fn offset_position(
        &self,
        bone: Option<Bone>,
        raw_pos: Point<WorldSpace>,
        rotation: Option<Orientation>,
    ) -> Point<WorldSpace> {
        let Some(rotation) = rotation else {
            return raw_pos;
        };
        let Some(offset) = bone.and_then(|bone| self.bone_offsets.get(&bone)) else {
            return raw_pos;
        };
        let local = Vector::<BoneSpace>::new(offset[0], offset[1], offset[2]);
        raw_pos + rotation.rotate_vector(local)
    }

    // OpenVR can return an older pose with a fresh retrieval timestamp, sometimes
    // holding on that stale buffer across one or more SSW/wireless frames before snapping back.
    pub(super) fn is_head_rewind(
        &self,
        sample: &RawSample,
        applying: bool,
        corroborated: bool,
    ) -> bool {
        let (max_dt, max_age, max_pos_err, max_rot_err) = if corroborated {
            (
                Duration::from_millis(120),
                Duration::from_millis(220),
                0.0035,
                1.5_f32.to_radians(),
            )
        } else {
            (
                Duration::from_millis(65),
                Duration::from_millis(150),
                0.0025,
                0.5_f32.to_radians(),
            )
        };
        self.matches_pose_rewind(
            sample,
            applying,
            Some(Bone::Head),
            0.0025,
            max_dt,
            max_age,
            max_pos_err,
            max_rot_err,
        )
    }

    pub(super) fn is_companion_rewind(
        &self,
        sample: &RawSample,
        applying: bool,
        bone: Option<Bone>,
    ) -> bool {
        self.matches_pose_rewind(
            sample,
            applying,
            bone,
            0.0035,
            Duration::from_millis(65),
            Duration::from_millis(220),
            0.0035,
            1.5_f32.to_radians(),
        )
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "shared rewind history matcher for HMD and companion controller corroboration"
    )]
    fn matches_pose_rewind(
        &self,
        sample: &RawSample,
        applying: bool,
        bone: Option<Bone>,
        base_min_jump: f32,
        max_dt: Duration,
        max_age: Duration,
        max_pos_err: f32,
        max_rot_err: f32,
    ) -> bool {
        let (Some((last, previous)), Some(position), Some(raw)) =
            (self.raw_position, sample.position, sample.rotation)
        else {
            return false;
        };
        let Some(dt) = sample.pose_time.0.checked_since(last.0) else {
            return false;
        };
        let poll_dt = sample
            .captured_at
            .0
            .checked_since(self.last_seen)
            .unwrap_or(dt);
        if dt.is_zero() || dt > max_dt || poll_dt > Duration::from_millis(8) {
            return false;
        }
        let min_jump = if dt <= Duration::from_millis(6) {
            base_min_jump.max(1.5 * (poll_dt.as_secs_f32() - 0.002).max(0.0))
        } else {
            base_min_jump
        };
        if (position - previous).length_sq() <= min_jump * min_jump {
            return false;
        }

        let rotation = self
            .calibration
            .calibrated(raw, self.yaw_correction(applying));
        let candidate = self.offset_position(bone, position, Some(rotation));
        let max_pos_err_sq = max_pos_err * max_pos_err;
        let rotations = &self.raw_rot_history.samples;
        for &(time, past) in self.pos_history.samples.iter().rev() {
            let Some(age) = sample.pose_time.0.checked_since(time.0) else {
                continue;
            };
            if age > max_age {
                break;
            }
            let Some(back) = last.0.checked_since(time.0) else {
                continue;
            };
            if back >= Duration::from_millis(5)
                && (candidate - past).length_sq() <= max_pos_err_sq
                && let Ok(i) = rotations.binary_search_by_key(&time, |&(t, _)| t)
                && raw.attitude().angle_between(rotations[i].1.attitude()) <= max_rot_err
            {
                return true;
            }
        }
        false
    }

    pub(super) fn status(&self) -> TrackerStatus {
        if self.occluded && self.transport_status.is_present() {
            TrackerStatus::Occluded
        } else {
            self.transport_status
        }
    }

    pub(super) fn watchdog_at(&self, udp_disconnect: Duration) -> Option<MonoTime> {
        let delay = match (self.origin.policy().watchdog(), self.transport_status) {
            (WatchdogPolicy::UdpTwoStage, OK) => UDP_TIMEOUT,
            (WatchdogPolicy::UdpTwoStage, TrackerStatus::Active(ActiveStatus::TimedOut)) => {
                udp_disconnect
            }
            (WatchdogPolicy::RadioFixed2s, OK) => HID_TIMEOUT,
            _ => return None,
        };
        Some(MonoTime::from_elapsed(self.last_seen.as_duration() + delay))
    }

    pub(super) fn watch_status(&self) -> TrackerStatus {
        let policy = self.origin.policy();
        if policy.watchdog() == WatchdogPolicy::UdpTwoStage && self.transport_status != OK {
            return TrackerStatus::Disconnected;
        }
        if policy.supports_wom_sleep()
            && self.wom_deadline.is_some_and(|deadline| {
                let last = self.last_seen.as_duration();
                let target = deadline.as_duration();
                last >= target.saturating_sub(WOM_WINDOW) && last <= target + WOM_WINDOW
            })
        {
            return TrackerStatus::Active(ActiveStatus::Sleeping);
        }
        TrackerStatus::Active(ActiveStatus::TimedOut)
    }

    pub(super) const fn firmware_moving(&self) -> bool {
        matches!(self.firmware_rest, Some(false))
    }

    pub(super) const fn firmware_resting(&self) -> bool {
        matches!(self.firmware_rest, Some(true))
    }

    pub(super) fn clear_heading_histories(&mut self) {
        self.raw_rot_history.clear();
        self.accel_history.clear();
        self.pos_history.clear();
        self.heading_yaw_rad = 0.0;
        self.heading_sigma_deg = None;
        self.heading_mounting_mismatch_deg = None;
        self.heading_locked = false;
        self.heading_gap_pending = false;
        self.firmware_rest = None;
        self.head_rewind.clear();
    }

    pub(super) fn yaw_correction(&self, applying: bool) -> f32 {
        if applying && !self.calibration.reliable_reference && self.yaw_rate != 0.0 {
            self.heading_yaw_rad
        } else {
            0.0
        }
    }

    pub(super) fn continuous_calibration_locked(&self, applying: bool) -> bool {
        applying && self.status().is_present() && self.heading_locked
    }

    pub(super) fn continuous_calibration_yaw_deg(&self, enabled: bool) -> Option<f32> {
        self.status().is_present().then(|| {
            let deg = self.yaw_correction(enabled).to_degrees();
            if deg == 0.0 { 0.0 } else { deg }
        })
    }

    pub(super) fn continuous_calibration_sigma_deg(&self, enabled: bool) -> Option<f32> {
        (enabled
            && self.status().is_present()
            && !self.calibration.reliable_reference
            && self.yaw_rate != 0.0)
            .then_some(self.heading_sigma_deg)
            .flatten()
    }

    pub(super) fn continuous_calibration_mounting_mismatch_deg(
        &self,
        enabled: bool,
    ) -> Option<f32> {
        (enabled
            && self.status().is_present()
            && !self.calibration.reliable_reference
            && self.yaw_rate != 0.0)
            .then_some(self.heading_mounting_mismatch_deg)
            .flatten()
    }

    pub(super) fn clear_accel_anomaly(&mut self) {
        self.accel_anomaly.clear();
    }

    pub(super) fn accel_calibration_anomaly_mps2(&self) -> Option<f32> {
        (self.status().is_present()
            && !self.is_reliable_reference
            && self.origin.policy().accel_in_sensor_space())
        .then_some(self.accel_anomaly.latched_mps2())
        .flatten()
    }

    pub(super) fn recalibrate(&mut self, applying: bool) {
        self.calibrated = self.raw.map(|(_, raw)| {
            self.calibration
                .calibrated(raw, self.yaw_correction(applying))
        });
    }

    pub(super) fn world_acceleration(
        &self,
        acceleration: Vector<SensorSpace>,
        applying: bool,
    ) -> Vector<WorldSpace> {
        if !self.origin.policy().accel_in_sensor_space() {
            return acceleration.into_space();
        }
        let raw = self.raw.map_or(
            RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]),
            |(_, raw)| raw,
        );
        let yaw = self.yaw_correction(applying);
        self.calibration.world_acceleration(raw, yaw, acceleration)
    }
}

// SolarXR ImuType codes. Unknown IMUs use the upstream default of 0.20°/s.
fn yaw_rate(imu: u16) -> f32 {
    let degrees: f32 = match imu {
        1 | 18 => 0.0,
        3 | 4 | 7 | 13 | 15..=17 | 19 | 20 => 0.15,
        2 | 5 | 6 | 8 | 9 | 12 => 0.40,
        _ => 0.20,
    };
    degrees.to_radians()
}

pub(super) fn effective_yaw_rate(meta: &TrackerHardwareMeta) -> f32 {
    if meta.mag_enabled || meta.reliable_reference {
        0.0
    } else {
        yaw_rate(meta.imu_type)
    }
}

#[inline]
pub(super) fn orientation_to_deg(orientation: Orientation) -> Option<[f32; 3]> {
    let degrees = orientation
        .to_euler_yxz()
        .map(|angle| (angle.to_degrees() * 100.0).round() / 100.0);
    degrees
        .iter()
        .all(|angle| angle.is_finite())
        .then_some(degrees)
}

#[inline]
pub(super) fn opt_f32_changed(old: Option<f32>, new: Option<f32>, eps: f32) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => !b.is_finite() || (a - b).abs() >= eps,
        _ => true,
    }
}

#[inline]
pub(super) fn opt_i8_changed(old: Option<i8>, new: Option<i8>, eps: i8) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => (i16::from(a) - i16::from(b)).abs() >= i16::from(eps),
        _ => true,
    }
}

#[inline]
pub(super) fn opt_array_changed<const N: usize>(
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
pub(super) fn opt_quat_changed(old: Option<[f32; 4]>, new: Option<[f32; 4]>, eps: f32) -> bool {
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
pub(super) fn quat_moved_past_euler_deadband(old: Option<[f32; 4]>, new: Option<[f32; 4]>) -> bool {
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
