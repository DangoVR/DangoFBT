use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Angle, BONE_COUNT, Bone, MonoTime, RawRotation, SensorSpace, Vector,
};

use super::Orientation;
use crate::TrackerCalibration;

const ENTRY_ATTITUDE_DELTA_RAD: f32 = 2.0_f32.to_radians();
const ENTRY_TORSO_ATTITUDE_DELTA_RAD: f32 = 4.2_f32.to_radians();
const ENTRY_MAX_ACCEL_MPS2: f32 = 0.35;
const ENTRY_DWELL: Duration = Duration::from_secs(1);
const FIRMWARE_REST_ENTRY_DWELL: Duration = Duration::from_millis(400);
const MAX_ABSORB_DT: Duration = Duration::from_millis(1500);
const REST_EXIT_ACCEL_MPS2: f32 = 0.45;
const REST_EXIT_TILT_RAD: f32 = 2.0_f32.to_radians();
const REST_TORSO_EXIT_TILT_RAD: f32 = 4.5_f32.to_radians();
const REST_TORSO_FW_EXIT_TILT_RAD: f32 = 5.2_f32.to_radians();
const REST_RATE_WINDOW_MIN_S: f32 = 0.16;
const REST_MIN_EXIT_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const REST_MAX_ABSORB_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const REST_MAX_RESIDUAL_RAD: f32 = 3.5_f32.to_radians();
const LYING_SMOOTH_S: f32 = 4.0;
const LYING_COMMON_DWELL: Duration = Duration::from_millis(2250);
const HEAD_MOTION_WINDOW: Duration = Duration::from_secs(1);
const HEAD_MOTION_MIN_RAD: f32 = 0.25_f32.to_radians();
const RELOCK_MAX_TILT_RAD: f32 = 5.0_f32.to_radians();
const RELOCK_BRIEF_WINDOW: Duration = Duration::from_secs(3);
const COMMON_MODE_MIN_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const COMMON_MODE_SLOW_RATE_RAD_S: f32 = 0.2_f32.to_radians();
const COMMON_MODE_MIN_RATE_TOL_RAD_S: f32 = 1.0_f32.to_radians();
const COMMON_MODE_REL_RATE_TOL: f32 = 0.45;

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct RestReference {
    at: MonoTime,
    tilt_ref: Orientation,
    corrected_heading_rad: f32,
    axis: usize,
}

impl RestReference {
    fn new(at: MonoTime, corrected: Orientation) -> Self {
        let axis = least_vertical_axis(corrected);
        Self {
            at,
            tilt_ref: corrected,
            corrected_heading_rad: planar_angle(corrected.to_mat3(), axis).radians(),
            axis,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub(super) enum RestMotion {
    #[default]
    Moving,
    Resting,
}

/// Factor A drift absorption with a one-shot corrected rest reference and motion vetoes.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct RestDetector {
    anchor: Option<(MonoTime, RawRotation)>,
    prev_step_base: Option<Orientation>,
    last_obs_at: Option<MonoTime>,
    motion: RestMotion,
    resting_axis: usize,
    last_raw_heading_rad: f32,
    pending_absorb_rad: f32,
    last_absorb_at: Option<MonoTime>,
    rest_tilt_ref: Option<Orientation>,
    recent_reference: Option<RestReference>,
    rate_window_anchor: Option<(MonoTime, f32)>,
    move_started_at: Option<MonoTime>,
    common_motion: Option<(MonoTime, f32)>,
    head_motion_anchor: Option<(MonoTime, Orientation, Orientation)>,
    head_motion: bool,
}

impl Default for RestDetector {
    fn default() -> Self {
        Self {
            anchor: None,
            prev_step_base: None,
            last_obs_at: None,
            motion: RestMotion::Moving,
            resting_axis: 0,
            last_raw_heading_rad: 0.0,
            pending_absorb_rad: 0.0,
            last_absorb_at: None,
            rest_tilt_ref: None,
            recent_reference: None,
            rate_window_anchor: None,
            move_started_at: None,
            common_motion: None,
            head_motion_anchor: None,
            head_motion: false,
        }
    }
}

impl RestDetector {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn on_continuity_gap(&mut self) {
        // WOM preserves the displayed lock, but no observation may bridge the gap.
        self.last_absorb_at = None;
        self.pending_absorb_rad = 0.0;
        self.rate_window_anchor = None;
        self.anchor = None;
        self.prev_step_base = None;
        self.last_obs_at = None;
        self.recent_reference = None;
        self.move_started_at = None;
        self.common_motion = None;
        self.head_motion_anchor = None;
        self.head_motion = false;
    }

    #[inline]
    pub(super) const fn is_resting(&self) -> bool {
        matches!(self.motion, RestMotion::Resting)
    }

    /// Updates rest state and returns any incremental raw-heading drift absorption `d_delta_rad`
    /// to subtract from the tracker's heading state when stationary.
    #[allow(
        clippy::too_many_arguments,
        reason = "updates rest detector from pre-resolved sample attributes without extra allocations"
    )]
    pub(super) fn update(
        &mut self,
        bone: Bone,
        step_at: MonoTime,
        at: MonoTime,
        raw: RawRotation,
        calibration: TrackerCalibration,
        accel_mps2: Option<Vector<SensorSpace>>,
        status: ActiveStatus,
        rotation_fresh: bool,
        firmware_moving: bool,
        firmware_resting: bool,
        lying: bool,
        prior_rate_rad_s: f32,
        common_mode_yaw_rate_rad_s: Option<f32>,
        reliable_head: Option<(MonoTime, Orientation)>,
        step_dt_s: f32,
        current_delta_rad: f32,
    ) -> f32 {
        if status == ActiveStatus::Sleeping {
            self.on_continuity_gap();
            return 0.0;
        }
        // Explicit hardware NotRest must unlock immediately even if no new rotation arrived on
        // this tick, without manufacturing a keyframe from a stale or repeated held pose.
        if status == ActiveStatus::Ok
            && firmware_moving
            && (!rotation_fresh || self.last_obs_at.is_some_and(|prev| at <= prev))
        {
            self.on_continuity_gap();
            self.motion = RestMotion::Moving;
            self.rest_tilt_ref = None;
            self.move_started_at = Some(at);
            return 0.0;
        }
        if status == ActiveStatus::TimedOut || !rotation_fresh {
            self.on_continuity_gap();
            return 0.0;
        }
        if self.last_obs_at.is_some_and(|prev| {
            at.checked_since(prev)
                .is_some_and(|elapsed| elapsed > MAX_ABSORB_DT)
        }) {
            self.on_continuity_gap();
        }
        let low_accel =
            !firmware_moving && accel_mps2.is_none_or(|a| a.length() <= ENTRY_MAX_ACCEL_MPS2);
        // Symmetric to NotRest above: when on-tracker 400 Hz rest detection explicitly confirms
        // stationary rest during a 1 Hz pose-suppression hold, lock once the held pose has aged
        // at least `FIRMWARE_REST_ENTRY_DWELL` without re-locking a pose that just exited rest.
        if !self.is_resting()
            && status == ActiveStatus::Ok
            && firmware_resting
            && low_accel
            && self.last_obs_at.is_some_and(|prev| {
                at <= prev
                    && self.move_started_at != Some(prev)
                    && step_at
                        .checked_since(prev)
                        .is_some_and(|held| held >= FIRMWARE_REST_ENTRY_DWELL)
            })
        {
            let base_world = calibration.calibrated(raw, 0.0);
            let calibrated = calibration.calibrated(raw, current_delta_rad);
            return self.enter_resting(at, raw, base_world, calibrated, prior_rate_rad_s);
        }
        // Repeated held sample from a low-TPS tracker (same PoseTime): preserve current state
        // without advancing dwell, absorption, or derivative anchors.
        if self.last_obs_at.is_some_and(|prev| at <= prev) {
            return 0.0;
        }
        let previous_observed_at = self.last_obs_at;
        let obs_dt_s = previous_observed_at
            .and_then(|prev| at.checked_since(prev))
            .map_or(step_dt_s, |d| d.as_secs_f32())
            .max(1e-3);
        self.last_obs_at = Some(at);

        let base_world = calibration.calibrated(raw, 0.0);
        let calibrated = calibration.calibrated(raw, current_delta_rad);
        let prev_base = self.prev_step_base.replace(base_world);
        let torso = matches!(
            bone,
            Bone::UpperChest | Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist
        );
        let lying_leg = lying && super::LEG_BONES.contains(&bone);
        let lying_rest = (lying && torso) || lying_leg;
        // Only hardware-confirmed rest permits the wider tilt band below the knee.
        let breathing = torso
            || (lying_leg
                && (firmware_resting || matches!(bone, Bone::LeftUpperLeg | Bone::RightUpperLeg)));

        let possible_head_turn = if lying_rest {
            // A fresh HMD sample can be newer than a held leg observation.
            self.head_turn(step_at, base_world, reliable_head)
        } else {
            self.head_motion_anchor = None;
            self.head_motion = false;
            false
        };
        let matching_common = common_mode_yaw_rate_rad_s
            .zip(prev_base)
            .map(|(rate, prev)| {
                let self_rate = world_yaw_delta(prev, base_world) / obs_dt_s;
                (rate, (self_rate - rate).abs())
            })
            .filter(|&(rate, error)| error <= common_rate_tolerance(rate, lying_rest));
        let common_turn = if lying_rest {
            if let Some((rate, _)) = matching_common
                && rate.abs() >= COMMON_MODE_SLOW_RATE_RAD_S
            {
                // A 0.25 Hz breath reverses within two seconds, including at 1 Hz reporting.
                let interval_start = previous_observed_at.unwrap_or(at);
                let (since, _) = *self.common_motion.get_or_insert((interval_start, rate));
                if self
                    .common_motion
                    .is_some_and(|(_, prev_rate)| prev_rate.signum() != rate.signum())
                {
                    self.common_motion = Some((interval_start, rate));
                    false
                } else {
                    at.checked_since(since)
                        .is_some_and(|elapsed| elapsed >= LYING_COMMON_DWELL)
                }
            } else {
                self.common_motion = None;
                false
            }
        } else {
            self.common_motion = None;
            matching_common.is_some_and(|(rate, _)| rate.abs() >= COMMON_MODE_MIN_RATE_RAD_S)
        };
        if firmware_moving || self.head_motion || common_turn {
            self.exit_resting(at, raw, false);
            return 0.0;
        }

        if !self.is_resting() {
            let Some((since, anchor_raw)) = self.anchor else {
                self.anchor = Some((at, raw));
                return 0.0;
            };
            let max_entry_delta = if torso || (lying_rest && firmware_resting) {
                ENTRY_TORSO_ATTITUDE_DELTA_RAD
            } else {
                ENTRY_ATTITUDE_DELTA_RAD
            };
            let delta_angle = anchor_raw.attitude().angle_between(raw.attitude());
            if delta_angle > max_entry_delta || !low_accel {
                self.recent_reference = None;
                self.anchor = Some((at, raw));
                return 0.0;
            }
            let held = at.checked_since(since).unwrap_or_default();
            let required_dwell = if firmware_resting {
                FIRMWARE_REST_ENTRY_DWELL
            } else {
                ENTRY_DWELL
            };
            if held >= required_dwell && low_accel {
                return self.enter_resting(at, raw, base_world, calibrated, prior_rate_rad_s);
            }
            return 0.0;
        }

        // Resting exit checks: never slide the tilt reference or absorb genuine human motion.
        let high_accel = accel_mps2.is_some_and(|a| a.length() > REST_EXIT_ACCEL_MPS2);
        let max_exit_tilt = if breathing {
            if firmware_resting {
                REST_TORSO_FW_EXIT_TILT_RAD
            } else {
                REST_TORSO_EXIT_TILT_RAD
            }
        } else {
            REST_EXIT_TILT_RAD
        };
        let tilted = self
            .rest_tilt_ref
            .is_some_and(|tref| tilt_angle_between(tref, calibrated) > max_exit_tilt);
        if high_accel || tilted {
            self.exit_resting(at, raw, !high_accel);
            return 0.0;
        }

        self.anchor = Some((at, raw));
        let matrix = base_world.to_mat3();
        let heading = planar_angle(matrix, self.resting_axis);
        let prev_heading = Angle::from_radians(self.last_raw_heading_rad);
        self.last_raw_heading_rad = heading.radians();

        let Some(prev_at) = self.last_absorb_at.replace(at) else {
            self.rate_window_anchor = Some((at, heading.radians()));
            self.recent_reference = Some(RestReference::new(at, calibrated));
            return 0.0;
        };
        let dt = at
            .checked_since(prev_at)
            .unwrap_or_default()
            .min(MAX_ABSORB_DT);
        if dt.is_zero() {
            return 0.0;
        }
        let dt_s = dt.as_secs_f32();
        let d_raw = prev_heading.signed_radians_to(heading);
        let exit_rate = (3.5 * prior_rate_rad_s).max(REST_MIN_EXIT_RATE_RAD_S);
        // Include physiological step-jitter floor (`0.15°` limb / `0.45°` breathing torso) and
        // `160 ms` windowed jitter floor (`0.35°` limb / `0.75°` breathing torso) so 50 Hz (`dt = 20 ms`)
        // interpolated packets at 9..50 TPS never falsely unlock on `< 0.15°` heartbeat, breathing,
        // or quantization ripple while immediately exiting on real `> 10°/s` motion.
        let (step_jitter_tol, win_jitter_tol) = if breathing {
            (0.45_f32.to_radians(), 0.75_f32.to_radians())
        } else {
            (0.15_f32.to_radians(), 0.35_f32.to_radians())
        };
        if d_raw.abs() > exit_rate * 1.5 * dt_s + step_jitter_tol {
            self.exit_resting(at, raw, false);
            return 0.0;
        }

        if let Some((win_at, win_heading)) = self.rate_window_anchor {
            if let Some(win_dur) = at.checked_since(win_at) {
                let win_dt = win_dur.as_secs_f32();
                if win_dt >= REST_RATE_WINDOW_MIN_S {
                    let win_dyaw = Angle::from_radians(win_heading)
                        .signed_radians_to(heading)
                        .abs();
                    if win_dyaw > exit_rate * win_dt + win_jitter_tol {
                        self.exit_resting(at, raw, false);
                        return 0.0;
                    }
                    self.rate_window_anchor = Some((at, heading.radians()));
                }
            }
        } else {
            self.rate_window_anchor = Some((at, heading.radians()));
        }

        let max_absorb =
            (3.0 * prior_rate_rad_s).clamp(0.4_f32.to_radians(), REST_MAX_ABSORB_RATE_RAD_S) * dt_s;
        self.pending_absorb_rad -= d_raw;
        // Clipping only the faster half of a tremor turns a closed cycle into lasting yaw.
        let horizontal_leg = matches!(
            bone,
            Bone::LeftUpperLeg | Bone::RightUpperLeg | Bone::LeftLowerLeg | Bone::RightLowerLeg
        ) && matrix[1][1].abs() < super::LEG_HORIZONTAL_MAX_UP_Y;
        let smooth =
            horizontal_leg || (lying && breathing) || (lying_leg && reliable_head.is_some());
        if self.pending_absorb_rad.abs() > REST_MAX_RESIDUAL_RAD {
            self.exit_resting(at, raw, false);
            return 0.0;
        }
        // Hold coherent leg yaw in the residual until the motion window resolves. A turn
        // discards it on exit; a reversal leaves the net drift available for absorption.
        if lying_leg
            && (possible_head_turn
                || matching_common.is_some_and(|(_, error)| error <= prior_rate_rad_s))
        {
            return 0.0;
        }
        let requested = if smooth {
            self.pending_absorb_rad * dt_s / (LYING_SMOOTH_S + dt_s)
        } else {
            self.pending_absorb_rad
        };
        let step = requested.clamp(-max_absorb, max_absorb);
        self.pending_absorb_rad -= step;
        self.recent_reference = Some(RestReference::new(
            at,
            calibration.calibrated(raw, current_delta_rad + step),
        ));
        step
    }

    fn exit_resting(&mut self, at: MonoTime, raw: RawRotation, retain_reference: bool) {
        if !retain_reference {
            self.recent_reference = None;
        }
        self.motion = RestMotion::Moving;
        self.move_started_at = Some(at);
        self.last_absorb_at = None;
        self.pending_absorb_rad = 0.0;
        self.rest_tilt_ref = None;
        self.rate_window_anchor = None;
        self.anchor = Some((at, raw));
    }

    // Report a possible turn immediately, but only latch head_motion after a full window.
    fn head_turn(
        &mut self,
        step_at: MonoTime,
        base: Orientation,
        head: Option<(MonoTime, Orientation)>,
    ) -> bool {
        let Some((head_at, head)) = head.filter(|(head_at, _)| {
            step_at
                .checked_since(*head_at)
                .is_some_and(|age| age <= MAX_ABSORB_DT)
        }) else {
            self.head_motion_anchor = None;
            self.head_motion = false;
            return false;
        };
        let Some((since, prev_head, prev_base)) = self.head_motion_anchor else {
            self.head_motion_anchor = Some((head_at, head, base));
            return false;
        };
        let Some(elapsed) = head_at.checked_since(since) else {
            self.head_motion_anchor = None;
            self.head_motion = false;
            return false;
        };
        if elapsed < HEAD_MOTION_WINDOW && self.head_motion {
            return true;
        }
        let head_yaw = world_yaw_delta(prev_head, head);
        if elapsed < HEAD_MOTION_WINDOW && head_yaw == 0.0 {
            return false;
        }
        let self_yaw = world_yaw_delta(prev_base, base);
        let error = (self_yaw - head_yaw).abs();
        let tolerance = head_yaw.abs() * COMMON_MODE_REL_RATE_TOL;
        if elapsed < HEAD_MOTION_WINDOW {
            return error <= tolerance;
        }
        self.head_motion_anchor = Some((head_at, head, base));
        self.head_motion =
            head_yaw.abs() >= HEAD_MOTION_MIN_RAD && error <= tolerance.max(HEAD_MOTION_MIN_RAD);
        self.head_motion
    }

    fn enter_resting(
        &mut self,
        at: MonoTime,
        raw: RawRotation,
        base_world: Orientation,
        calibrated: Orientation,
        prior_rate_rad_s: f32,
    ) -> f32 {
        let axis = least_vertical_axis(base_world);
        let current_heading = planar_angle(base_world.to_mat3(), axis);
        let mut relock_d_delta = 0.0_f32;

        // Consume the corrected reference once; raw yaw would count prior absorption again.
        if let Some(reference) = self.recent_reference.take()
            && self
                .move_started_at
                .and_then(|start| at.checked_since(start))
                .is_some_and(|dur| dur <= RELOCK_BRIEF_WINDOW)
            && reference.axis == axis
            && let Some(elapsed) = at.checked_since(reference.at)
            && elapsed <= RELOCK_BRIEF_WINDOW
            && tilt_angle_between(reference.tilt_ref, calibrated) <= RELOCK_MAX_TILT_RAD
        {
            let signed_dyaw = Angle::from_radians(reference.corrected_heading_rad)
                .signed_radians_to(planar_angle(calibrated.to_mat3(), axis));
            let envelope =
                2.5 * prior_rate_rad_s.max(0.10_f32.to_radians()) * elapsed.as_secs_f32()
                    + 0.5_f32.to_radians();
            if signed_dyaw.abs() <= envelope {
                relock_d_delta = -signed_dyaw;
            }
        }

        self.anchor = Some((at, raw));
        self.motion = RestMotion::Resting;
        self.resting_axis = axis;
        self.last_raw_heading_rad = current_heading.radians();
        self.last_absorb_at = Some(at);
        self.rest_tilt_ref = Some(calibrated);
        self.recent_reference = Some(RestReference::new(
            at,
            (super::yaw_rotation(relock_d_delta) * calibrated).into_space(),
        ));
        self.rate_window_anchor = Some((at, current_heading.radians()));
        self.move_started_at = None;
        relock_d_delta
    }
}

/// Finds a consensus among distinct devices' timed world-Y yaw rates in radians per second.
pub(super) fn detect_common_mode_yaw_rate(samples: &[(Bone, f32)]) -> Option<f32> {
    let mut seen = [false; BONE_COUNT];
    let mut device_rates = [0.0_f32; BONE_COUNT];
    let mut device_count = 0_usize;
    let mut votes = [0.0_f32; BONE_COUNT + 1];
    let mut vote_count = 0_usize;
    for &(bone, rate) in samples {
        if seen[bone.index()] {
            continue;
        }
        seen[bone.index()] = true;
        device_rates[device_count] = rate;
        device_count += 1;
        votes[vote_count] = rate;
        vote_count += 1;
        if bone == Bone::Head {
            votes[vote_count] = rate;
            vote_count += 1;
        }
    }
    if device_count < 2 {
        return None;
    }
    votes[..vote_count].sort_unstable_by(f32::total_cmp);
    let median = if vote_count.is_multiple_of(2) {
        (votes[vote_count / 2 - 1] + votes[vote_count / 2]) * 0.5
    } else {
        votes[vote_count / 2]
    };
    if median.abs() < COMMON_MODE_SLOW_RATE_RAD_S {
        return None;
    }
    let rate_tol = common_rate_tolerance(median, median.abs() < COMMON_MODE_MIN_RATE_RAD_S);
    let agreeing = device_rates[..device_count]
        .iter()
        .filter(|&&rate| (rate - median).abs() <= rate_tol)
        .count();
    (agreeing >= 2).then_some(median)
}

fn common_rate_tolerance(rate: f32, slow: bool) -> f32 {
    let floor = if slow {
        0.10_f32.to_radians()
    } else {
        COMMON_MODE_MIN_RATE_TOL_RAD_S
    };
    (rate.abs() * COMMON_MODE_REL_RATE_TOL).max(floor)
}

pub(super) fn world_yaw_delta(prev: Orientation, curr: Orientation) -> f32 {
    let [_, y, _, w] = (curr * prev.inverse()).xyzw();
    Angle::from_radians(0.0).signed_radians_to(Angle::from_radians(2.0 * y.atan2(w)))
}

fn least_vertical_axis(rot: Orientation) -> usize {
    let [x, y, z] = rot.to_mat3()[1].map(f32::abs);
    if x <= y && x <= z {
        0
    } else if y <= z {
        1
    } else {
        2
    }
}

pub(super) fn planar_angle(matrix: [[f32; 3]; 3], axis: usize) -> Angle {
    // Right-handed rotation R_y(+theta) moves +Z toward +X, so atan2(x, z) increases with +yaw.
    Angle::from_radians(matrix[0][axis].atan2(matrix[2][axis]))
}

pub(super) fn tilt_angle_between(a: Orientation, b: Orientation) -> f32 {
    // Express world +Y in each bone's local frame (`q^-1 * Y_world`); strictly invariant to any
    // left-multiplied world-Y yaw rotation and free of Euler/pole discontinuities during side-lying.
    let ga = a.inverse().rotate_vector(Vector::Y);
    let gb = b.inverse().rotate_vector(Vector::Y);
    ga.cross(gb).length().atan2(ga.dot(gb))
}

#[cfg(test)]
mod tests {
    use dangofbt_domain::{Rotation, WorldSpace};

    use super::*;

    struct Rig {
        detector: RestDetector,
        bone: Bone,
        lying: bool,
        delta: f32,
        status: ActiveStatus,
        rotation_fresh: bool,
        firmware_moving: bool,
        firmware_resting: bool,
        observed_ms: Option<u64>,
        accel: Vector<SensorSpace>,
    }

    impl Rig {
        fn new(bone: Bone, lying: bool) -> Self {
            Self {
                detector: RestDetector::default(),
                bone,
                lying,
                delta: 0.0,
                status: ActiveStatus::Ok,
                rotation_fresh: true,
                firmware_moving: false,
                firmware_resting: false,
                observed_ms: None,
                accel: Vector::ZERO,
            }
        }

        fn observe(
            &mut self,
            ms: u64,
            yaw_deg: f32,
            tilt_deg: f32,
            common_rate_deg_s: Option<f32>,
            head_yaw_deg: Option<f32>,
        ) -> f32 {
            let at = time(ms);
            let observed_at = time(self.observed_ms.unwrap_or(ms));
            let pitch_deg = if self.lying { 85.0 } else { 0.0 };
            let pose = pose(yaw_deg, pitch_deg + tilt_deg);
            let step = self.detector.update(
                self.bone,
                at,
                observed_at,
                RawRotation::from_wire_xyzw(pose.xyzw()),
                TrackerCalibration::default(),
                Some(self.accel),
                self.status,
                self.rotation_fresh,
                self.firmware_moving,
                self.firmware_resting,
                self.lying,
                0.12_f32.to_radians(),
                common_rate_deg_s.map(f32::to_radians),
                head_yaw_deg.map(|yaw| (at, pose_head(yaw))),
                0.02,
                self.delta,
            );
            self.delta += step;
            step
        }

        fn warm(&mut self, period_ms: u64, head: bool) {
            for tick in 0..=2000 / period_ms {
                self.observe(tick * period_ms, 0.0, 0.0, None, head.then_some(0.0));
            }
            assert!(self.detector.is_resting(), "warmup did not establish rest");
        }
    }

    fn time(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    fn pose(yaw_deg: f32, pitch_deg: f32) -> Orientation {
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            0.0,
        )
        .into_space()
    }

    fn pose_head(yaw_deg: f32) -> Orientation {
        pose(yaw_deg, 0.0)
    }

    #[test]
    fn opposite_sleep_drift_survives_synchronous_breathing_at_sparse_and_normal_rates() {
        for period_ms in [20_u64, 1000] {
            for head in [false, true] {
                let mut chest = Rig::new(Bone::UpperChest, true);
                let mut thigh = Rig::new(Bone::LeftUpperLeg, true);
                chest.warm(period_ms, head);
                thigh.warm(period_ms, head);
                let mut previous = [0.0_f32; 2];
                for tick in 1..=180_000 / period_ms {
                    let t = (tick * period_ms) as f32 / 1000.0;
                    let breath = (std::f32::consts::TAU * 0.25 * t).sin();
                    let yaw = [0.12 * t + 1.3 * breath, -0.12 * t + 0.65 * breath];
                    let dt = period_ms as f32 / 1000.0;
                    let rates = [
                        (Bone::UpperChest, ((yaw[0] - previous[0]) / dt).to_radians()),
                        (
                            Bone::LeftUpperLeg,
                            ((yaw[1] - previous[1]) / dt).to_radians(),
                        ),
                        (Bone::Head, 0.0),
                    ];
                    let common =
                        detect_common_mode_yaw_rate(if head { &rates } else { &rates[..2] })
                            .map(f32::to_degrees);
                    let at = 2000 + tick * period_ms;
                    chest.observe(at, yaw[0], 0.0, common, head.then_some(0.0));
                    thigh.observe(at, yaw[1], 0.0, common, head.then_some(0.0));
                    assert!(
                        chest.detector.is_resting() && thigh.detector.is_resting(),
                        "breathing unlocked rest: period={period_ms} head={head} t={t}"
                    );
                    previous = yaw;
                }
                for (name, correction, drift) in [
                    ("chest", chest.delta.to_degrees(), 21.6),
                    ("thigh", thigh.delta.to_degrees(), -21.6),
                ] {
                    assert!(
                        (correction + drift).abs() < 0.85,
                        "{name} drift not recovered: period={period_ms} head={head} correction={correction}"
                    );
                }
            }
        }
    }

    #[test]
    fn sustained_coherent_lying_turns_stop_absorption_and_resume_after_settling() {
        for period_ms in [20_u64, 1000] {
            for rate in [0.5_f32, 1.0, 3.0] {
                let mut rig = Rig::new(Bone::UpperChest, true);
                rig.warm(period_ms, false);
                let common = detect_common_mode_yaw_rate(&[
                    (Bone::UpperChest, rate.to_radians()),
                    (Bone::LeftUpperLeg, rate.to_radians()),
                ])
                .map(f32::to_degrees);
                for tick in 1..=20_000 / period_ms {
                    let t = (tick * period_ms) as f32 / 1000.0;
                    rig.observe(2000 + tick * period_ms, rate * t, 0.0, common, None);
                    assert!(
                        rig.delta.to_degrees().abs() < 0.85,
                        "lying turn was absorbed: period={period_ms} rate={rate} t={t} delta={}",
                        rig.delta.to_degrees()
                    );
                }
                assert!(!rig.detector.is_resting(), "sustained turn stayed locked");
                let turn = rate * 20.0;
                for tick in 1..=2000 / period_ms {
                    rig.observe(22_000 + tick * period_ms, turn, 0.0, None, None);
                }
                assert!(rig.detector.is_resting(), "settled turn did not relock");
                let settled_delta = rig.delta;
                for tick in 1..=30_000 / period_ms {
                    let t = (tick * period_ms) as f32 / 1000.0;
                    rig.observe(24_000 + tick * period_ms, turn + 0.12 * t, 0.0, None, None);
                }
                assert!(
                    ((rig.delta - settled_delta).to_degrees() + 3.6).abs() < 0.65,
                    "drift after settling was not recovered: period={period_ms} rate={rate}"
                );
            }
        }
    }

    #[test]
    fn reliable_head_preserves_slow_lying_turn_without_other_free_devices() {
        for period_ms in [20_u64, 1000] {
            let mut rig = Rig::new(Bone::LeftUpperLeg, true);
            rig.warm(period_ms, true);
            for tick in 1..=20_000 / period_ms {
                let yaw = (tick * period_ms) as f32 / 1000.0 * 0.5;
                rig.observe(2000 + tick * period_ms, yaw, 0.0, None, Some(yaw));
                assert!(
                    rig.delta.to_degrees().abs() < 0.15,
                    "head-supported turn was absorbed: period={period_ms} yaw={yaw} delta={}",
                    rig.delta.to_degrees()
                );
            }
            assert!(
                !rig.detector.is_resting(),
                "head-supported turn stayed locked"
            );
        }
    }

    #[test]
    fn repeated_slow_turns_and_returns_do_not_pull_lying_legs_in_or_out() {
        for bone in super::super::LEG_BONES {
            for direction in [-1.0, 1.0] {
                let mut rig = Rig::new(bone, true);
                rig.warm(1000, true);
                for second in 1_u64..=180 {
                    let phase = second % 30;
                    let turn = direction * 0.5 * phase.saturating_sub(4).min(16) as f32;
                    let yaw = if phase < 21 { turn } else { 0.0 };
                    rig.firmware_moving = phase == 21;
                    rig.observe(2000 + second * 1000, yaw, 0.0, None, Some(yaw));
                    assert!(rig.delta.to_degrees().abs() < 0.1, "{bone:?} at {second}s");
                }
            }
        }
    }

    #[test]
    fn short_coherent_turns_do_not_leave_a_leg_bias_after_not_rest_returns() {
        for period in [20_u64, 1000] {
            for (leg_lag_ms, common, head_present) in [
                (0, false, true),
                (5, false, true),
                (0, true, true),
                (0, true, false),
            ] {
                let mut rig = Rig::new(Bone::LeftUpperLeg, true);
                rig.warm(period, head_present);
                for tick in 1..=24 * 6000 / period {
                    let t = tick * period;
                    let phase = t % 6000;
                    let turning = (1..=3000).contains(&phase);
                    let yaw = if turning { 0.0005 * phase as f32 } else { 0.0 };
                    rig.firmware_moving = phase == 3000 + period;
                    rig.observed_ms = Some(2000 + t - leg_lag_ms);
                    rig.observe(
                        2000 + t,
                        yaw,
                        0.0,
                        (common && turning).then_some(0.5),
                        head_present.then_some(if common { 0.0 } else { yaw }),
                    );
                    assert!(
                        rig.delta.to_degrees().abs() < 0.1,
                        "period={period} lag={leg_lag_ms} common={common} head={head_present} t={t}: {}°",
                        rig.delta.to_degrees()
                    );
                }
            }
        }
    }

    #[test]
    fn six_hours_of_opposite_drift_preserve_both_straight_and_deliberately_crossed_legs() {
        for bone in super::super::LEG_BONES {
            for direction in [-1.0, 1.0] {
                let mut rig = Rig::new(bone, true);
                for second in 0..=21_600 {
                    rig.firmware_moving = second == 10_800;
                    rig.firmware_resting = !rig.firmware_moving;
                    let pose = if second < 10_800 {
                        0.0
                    } else {
                        -15.0 * direction
                    };
                    let tilt = [0.0, 2.1, 0.0, -2.1][second as usize % 4];
                    let drift = direction * 0.05 * second as f32 / 60.0;
                    rig.observe(second * 1000, pose + drift, tilt, None, Some(0.0));
                    let error = drift + rig.delta.to_degrees();
                    assert!(error.abs() < 0.1, "{bone:?} at {second}s: {error}°");
                }
            }
        }
    }

    #[test]
    fn asymmetric_foot_rocking_does_not_ratchet_rest_heading() {
        for lying in [false, true] {
            for (bone, sign) in [(Bone::LeftFoot, 1.0), (Bone::RightFoot, -1.0)] {
                let mut rig = Rig::new(bone, lying);
                rig.warm(20, false);
                for tick in 1_u64..=1000 {
                    // A fast push and slower release return to the same heading every two seconds.
                    let phase = tick % 100;
                    let rock = if phase <= 12 {
                        0.64 * phase as f32 / 12.0
                    } else {
                        0.64 * 60_u64.saturating_sub(phase) as f32 / 48.0
                    };
                    let drift = 0.12 * tick as f32 * 0.02;
                    rig.observe(2000 + tick * 20, sign * rock + drift, 0.0, None, None);
                    if phase == 0 {
                        assert!(rig.detector.is_resting());
                        let error = rig.delta.to_degrees() + drift;
                        assert!(error.abs() < 0.02, "{bone:?} lying={lying}: {error} deg");
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_short_tilt_exits_do_not_reapply_absorbed_yaw() {
        let mut rig = Rig::new(Bone::UpperChest, false);
        rig.warm(20, false);
        for tick in 1_u64..=1500 {
            let t = tick as f32 * 0.02;
            let tilt = if (tick / 60).is_multiple_of(2) {
                0.0
            } else {
                4.8
            };
            rig.observe(2000 + tick * 20, 0.12 * t, tilt, None, None);
            assert!(
                (rig.delta.to_degrees() + 0.12 * t).abs() < 0.3,
                "a rest interval was counted twice: t={t} correction={}",
                rig.delta.to_degrees()
            );
        }
    }

    #[test]
    fn sleep_stale_and_observation_gaps_never_relock_to_an_old_reference() {
        for interruption in 0..4 {
            let mut rig = Rig::new(Bone::UpperChest, false);
            rig.warm(20, false);
            for tick in 1..=100 {
                rig.observe(2000 + tick * 20, 0.12 * tick as f32 * 0.02, 0.0, None, None);
            }
            let before = rig.delta;
            match interruption {
                0 => {
                    rig.status = ActiveStatus::Sleeping;
                    rig.observe(4020, 10.0, 0.0, None, None);
                    rig.status = ActiveStatus::Ok;
                }
                1 => {
                    rig.rotation_fresh = false;
                    rig.observe(4020, 10.0, 0.0, None, None);
                    rig.rotation_fresh = true;
                }
                2 => rig.detector.on_continuity_gap(),
                _ => {}
            }
            for tick in 0..=100 {
                rig.observe(6000 + tick * 20, 10.0, 0.0, None, None);
            }
            assert!(
                (rig.delta - before).abs() < 1e-5,
                "old reference crossed interruption {interruption}: before={} after={}",
                before.to_degrees(),
                rig.delta.to_degrees()
            );
        }
    }

    #[test]
    fn firmware_motion_vetoes_held_and_new_samples_without_relock() {
        for held in [false, true] {
            let mut rig = Rig::new(Bone::UpperChest, false);
            rig.warm(20, false);
            rig.firmware_moving = true;
            rig.observed_ms = held.then_some(2000);
            rig.observe(2020, 0.25, 0.0, None, None);
            assert!(!rig.detector.is_resting(), "firmware motion did not unlock");
            rig.firmware_moving = false;
            rig.observed_ms = None;
            for tick in 0..=60 {
                rig.observe(2040 + tick * 20, 0.25, 0.0, None, None);
            }
            assert!(
                rig.detector.is_resting(),
                "stationary tracker did not relock"
            );
            assert!(
                rig.delta.abs() < 1e-5,
                "firmware motion was absorbed on reentry"
            );
        }
    }

    #[test]
    fn individual_acceleration_and_rotation_veto_rest() {
        for acceleration in [false, true] {
            let mut rig = Rig::new(Bone::LeftUpperLeg, true);
            rig.warm(20, false);
            if acceleration {
                rig.accel = Vector::new(0.6, 0.0, 0.0);
            }
            let yaw = if acceleration { 0.0 } else { 8.0 };
            rig.observe(2020, yaw, 0.0, None, None);
            assert!(
                !rig.detector.is_resting(),
                "individual movement stayed locked"
            );
            assert!(rig.delta.abs() < 1e-5, "individual movement was absorbed");
        }
    }

    #[test]
    fn common_motion_uses_the_entire_skeleton_in_any_order() {
        let turn = 3.0_f32.to_radians();
        let mut samples = Bone::ALL.map(|bone| (bone, if bone.index() < 24 { 0.0 } else { turn }));
        assert_eq!(detect_common_mode_yaw_rate(&samples), Some(turn));
        samples.reverse();
        assert_eq!(detect_common_mode_yaw_rate(&samples), Some(turn));
    }

    #[test]
    fn standing_small_common_rates_and_duplicate_devices_do_not_veto_drift() {
        assert!(
            detect_common_mode_yaw_rate(&[
                (Bone::UpperChest, 2.0_f32.to_radians()),
                (Bone::UpperChest, 2.0_f32.to_radians()),
            ])
            .is_none(),
            "one device supplied multiple consensus votes"
        );
        assert!(
            detect_common_mode_yaw_rate(&[
                (Bone::UpperChest, 0.12_f32.to_radians()),
                (Bone::LeftUpperLeg, -0.12_f32.to_radians()),
            ])
            .is_none(),
            "opposite drift became common motion"
        );
        let mut rig = Rig::new(Bone::UpperChest, false);
        rig.warm(20, false);
        for tick in 1..=500 {
            let t = tick as f32 * 0.02;
            rig.observe(2000 + tick * 20, 0.12 * t, 0.0, Some(0.4), None);
        }
        assert!(
            rig.detector.is_resting(),
            "tiny common rate blocked standing rest"
        );
        assert!(
            (rig.delta.to_degrees() + 1.2).abs() < 0.05,
            "standing drift was not absorbed"
        );
    }
}
