use std::collections::BTreeMap;
use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, Bone, BoneSpace, CaptureTime, ChannelIndex, DongleId, LiveChannel, MonoTime,
    Point, PoseTime, RawRotation, Rotation, SensorSpace, TrackerHardwareMeta, TrackerKey,
    TrackerStatus, TransportOrigin, Vector, WorldSpace,
};
use slimevr_solver::{StayAlignedTrackerState, TrackerCalibration, YawMotion};

use super::telemetry::{PacketLossHistory, PacketRate, TempWarmupHistory};
use super::{Mounting, OK, Orientation};

pub(super) const UDP_TIMEOUT: Duration = Duration::from_secs(5);
const HID_TIMEOUT: Duration = Duration::from_secs(2);
const WOM_WINDOW: Duration = Duration::from_secs(3);
const RELOCK_MAX_ATTITUDE_DELTA_RAD: f32 = 5.0_f32.to_radians();

#[derive(Debug)]
pub(super) struct Session {
    pub(super) origin: TransportOrigin,
    pub(super) dongle: Option<DongleId>,
    pub(super) channels: BTreeMap<ChannelIndex, TrackerKey>,
}

#[derive(Debug)]
pub(super) struct TrackerInput {
    pub(super) channel: LiveChannel,
    pub(super) origin: TransportOrigin,
    pub(super) first_seen: MonoTime,
    pub(super) last_seen: MonoTime,
    pub(super) wom_deadline: Option<MonoTime>,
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
    pub(super) yaw_smoothing: Option<slimevr_solver::YawResetSmoothing>,
    pub(super) manual_mounting: Mounting,
    pub(super) yaw: StayAlignedTrackerState,
    pub(super) motion: TrackerMotion,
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

    pub(super) fn effective_position(
        &self,
        bone: Option<Bone>,
    ) -> Option<(PoseTime, Point<WorldSpace>)> {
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

    pub(super) fn status(&self) -> TrackerStatus {
        if self.occluded && self.transport_status.is_present() {
            TrackerStatus::Occluded
        } else {
            self.transport_status
        }
    }

    pub(super) fn watchdog_at(&self, udp_disconnect: Duration) -> Option<MonoTime> {
        let delay = match (self.origin, self.transport_status) {
            (TransportOrigin::Udp, OK) => UDP_TIMEOUT,
            (TransportOrigin::Udp, TrackerStatus::Active(ActiveStatus::TimedOut)) => udp_disconnect,
            (TransportOrigin::HidLegacy | TransportOrigin::HidV3, OK) => HID_TIMEOUT,
            _ => return None,
        };
        Some(MonoTime::from_elapsed(self.last_seen.as_duration() + delay))
    }

    pub(super) fn watch_status(&self) -> TrackerStatus {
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

    pub(super) fn yaw_correction(&self, enabled: bool) -> f32 {
        if enabled && self.yaw_rate != 0.0 {
            self.yaw.accumulated_yaw_rad()
        } else {
            0.0
        }
    }

    pub(super) fn stay_aligned_locked(&self) -> bool {
        self.status().is_present() && matches!(self.motion.motion, YawMotion::Resting(_))
    }

    pub(super) fn stay_aligned_yaw_deg(&self, enabled: bool) -> Option<f32> {
        self.status().is_present().then(|| {
            let deg = self.yaw_correction(enabled).to_degrees();
            if deg == 0.0 { 0.0 } else { deg }
        })
    }

    pub(super) fn recalibrate(&mut self, stay_aligned: bool) {
        self.calibrated = self.raw.map(|(_, raw)| {
            self.calibration
                .calibrated(raw, self.yaw_correction(stay_aligned))
        });
    }

    pub(super) fn world_acceleration(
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
pub(super) struct TrackerMotion {
    anchor: Option<(CaptureTime, RawRotation)>,
    move_started: Option<CaptureTime>,
    preserved_rest: Option<Orientation>,
    pub(super) motion: YawMotion,
}

impl TrackerMotion {
    pub(super) fn observe(&mut self, at: CaptureTime, raw: RawRotation, calibrated: Orientation) {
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
