use std::time::Duration;

use slimevr_domain::{ActiveStatus, Angle, Bone, MonoTime, RawRotation, SensorSpace, Vector};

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
const RELOCK_MAX_TILT_RAD: f32 = 5.0_f32.to_radians();
const RELOCK_BRIEF_WINDOW: Duration = Duration::from_secs(3);
const KEYFRAME_COUNT: usize = 8;
const COMMON_MODE_MIN_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const COMMON_MODE_MIN_RATE_TOL_RAD_S: f32 = 1.0_f32.to_radians();
const COMMON_MODE_REL_RATE_TOL: f32 = 0.45;

#[derive(Debug, Clone, Copy)]
struct RestKeyframe {
    at: MonoTime,
    tilt_ref: Orientation,
    raw_heading_rad: f32,
    axis: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum RestMotion {
    #[default]
    Moving,
    Resting,
}

/// Hardened Factor A rest detector with common-mode spin guard, drift-envelope keyframe
/// relock, and incremental raw-heading absorption (`delta_i -= wrap(h_k - h_{k-1})`).
#[derive(Debug, Clone)]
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
    last_resting_frame: Option<(MonoTime, Orientation, Orientation)>,
    rate_window_anchor: Option<(MonoTime, f32)>,
    move_started_at: Option<MonoTime>,
    keyframes: [Option<RestKeyframe>; KEYFRAME_COUNT],
    keyframe_cursor: usize,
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
            last_resting_frame: None,
            rate_window_anchor: None,
            move_started_at: None,
            keyframes: [None; KEYFRAME_COUNT],
            keyframe_cursor: 0,
        }
    }
}

impl RestDetector {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn on_continuity_gap(&mut self) {
        // Keep Resting classification and tilt ref across brief continuity gaps/WOM,
        // but drop timing/keyframe anchors so resumed samples never absorb or relock across a gap.
        self.last_absorb_at = None;
        self.pending_absorb_rad = 0.0;
        self.rate_window_anchor = None;
        self.anchor = None;
        self.prev_step_base = None;
        self.last_obs_at = None;
        self.last_resting_frame = None;
        self.move_started_at = None;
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
        prior_rate_rad_s: f32,
        common_mode_yaw_rate_rad_s: Option<f32>,
        step_dt_s: f32,
        current_delta_rad: f32,
    ) -> f32 {
        // HID WOM Sleeping keeps the tracker locked without advancing absorption.
        if status == ActiveStatus::Sleeping {
            self.last_absorb_at = None;
            self.pending_absorb_rad = 0.0;
            self.rate_window_anchor = None;
            self.prev_step_base = None;
            self.last_obs_at = None;
            return 0.0;
        }
        // Explicit hardware NotRest must unlock immediately even if no new rotation arrived on
        // this tick, without manufacturing a keyframe from a stale or repeated held pose.
        if status == ActiveStatus::Ok
            && firmware_moving
            && (!rotation_fresh || self.last_obs_at.is_some_and(|prev| at <= prev))
        {
            self.motion = RestMotion::Moving;
            self.last_absorb_at = None;
            self.pending_absorb_rad = 0.0;
            self.rest_tilt_ref = None;
            self.rate_window_anchor = None;
            self.anchor = None;
            self.prev_step_base = None;
            self.last_resting_frame = None;
            return 0.0;
        }
        if status == ActiveStatus::TimedOut || !rotation_fresh {
            self.on_continuity_gap();
            return 0.0;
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
        let obs_dt_s = self
            .last_obs_at
            .and_then(|prev| at.checked_since(prev))
            .map_or(step_dt_s, |d| d.as_secs_f32())
            .max(1e-3);
        self.last_obs_at = Some(at);

        let base_world = calibration.calibrated(raw, 0.0);
        let calibrated = calibration.calibrated(raw, current_delta_rad);
        let prev_base = self.prev_step_base.replace(base_world);
        let is_breathing_torso = matches!(
            bone,
            Bone::UpperChest | Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist
        );

        // Common-mode chair-spin guard: if multiple fresh devices rotate cohesively in yaw
        // angular velocity, treat matching yaw motion as genuine body/chair rotation rather than drift.
        if let Some(cm_rate) = common_mode_yaw_rate_rad_s
            && obs_dt_s > 0.0
            && cm_rate.abs() >= COMMON_MODE_MIN_RATE_RAD_S
            && let Some(prev_base) = prev_base
            && let Some(self_dyaw) = planar_yaw_delta(prev_base, base_world)
        {
            let self_rate = self_dyaw / obs_dt_s;
            let rate_tol =
                (cm_rate.abs() * COMMON_MODE_REL_RATE_TOL).max(COMMON_MODE_MIN_RATE_TOL_RAD_S);
            if (self_rate - cm_rate).abs() <= rate_tol {
                if self.is_resting() {
                    self.exit_resting(at, raw, base_world, calibrated);
                } else {
                    self.anchor = Some((at, raw));
                }
                return 0.0;
            }
        }

        if !self.is_resting() {
            let Some((since, anchor_raw)) = self.anchor else {
                self.anchor = Some((at, raw));
                return 0.0;
            };
            let max_entry_delta = if is_breathing_torso {
                ENTRY_TORSO_ATTITUDE_DELTA_RAD
            } else {
                ENTRY_ATTITUDE_DELTA_RAD
            };
            let delta_angle = anchor_raw.attitude().angle_between(raw.attitude());
            if delta_angle > max_entry_delta || !low_accel {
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
        let max_exit_tilt = if is_breathing_torso {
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
        if firmware_moving || high_accel || tilted {
            self.exit_resting(at, raw, base_world, calibrated);
            return 0.0;
        }

        self.anchor = Some((at, raw));
        let heading = planar_angle(base_world.to_mat3(), self.resting_axis);
        let prev_heading = Angle::from_radians(self.last_raw_heading_rad);
        self.last_raw_heading_rad = heading.radians();

        let Some(prev_at) = self.last_absorb_at.replace(at) else {
            self.rate_window_anchor = Some((at, heading.radians()));
            self.last_resting_frame = Some((at, base_world, calibrated));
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
        let (step_jitter_tol, win_jitter_tol) = if is_breathing_torso {
            (0.45_f32.to_radians(), 0.75_f32.to_radians())
        } else {
            (0.15_f32.to_radians(), 0.35_f32.to_radians())
        };
        if d_raw.abs() > exit_rate * 1.5 * dt_s + step_jitter_tol {
            self.exit_resting(at, raw, base_world, calibrated);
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
                        self.exit_resting(at, raw, base_world, calibrated);
                        return 0.0;
                    }
                    self.rate_window_anchor = Some((at, heading.radians()));
                }
            }
        } else {
            self.rate_window_anchor = Some((at, heading.radians()));
        }

        self.last_resting_frame = Some((at, base_world, calibrated));
        let max_absorb =
            (3.0 * prior_rate_rad_s).clamp(0.4_f32.to_radians(), REST_MAX_ABSORB_RATE_RAD_S) * dt_s;
        // Buffer zero-mean respiratory/pulse yaw micro-ripple without asymmetric per-tick
        // rectification loss so steady drift is absorbed completely while sudden turns discard
        // any unabsorbed residual on `exit_resting`.
        self.pending_absorb_rad =
            (self.pending_absorb_rad - d_raw).clamp(-win_jitter_tol, win_jitter_tol);
        let step = self.pending_absorb_rad.clamp(-max_absorb, max_absorb);
        self.pending_absorb_rad -= step;
        step
    }

    fn exit_resting(
        &mut self,
        at: MonoTime,
        raw: RawRotation,
        base_world: Orientation,
        calibrated: Orientation,
    ) {
        if let Some((kf_at, kf_base, kf_cal)) = self.last_resting_frame.take() {
            self.push_keyframe(kf_at, kf_base, kf_cal);
        } else {
            self.push_keyframe(at, base_world, calibrated);
        }
        self.motion = RestMotion::Moving;
        self.move_started_at = Some(at);
        self.last_absorb_at = None;
        self.pending_absorb_rad = 0.0;
        self.rest_tilt_ref = None;
        self.rate_window_anchor = None;
        self.anchor = Some((at, raw));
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

        // Drift-envelope relock: only snap back to a recent stationary keyframe when the brief
        // excursion (< 3s) stayed within tilt tolerance and the yaw change falls inside the
        // tracker's drift envelope.
        if self
            .move_started_at
            .and_then(|start| at.checked_since(start))
            .is_some_and(|dur| dur <= RELOCK_BRIEF_WINDOW)
        {
            for kf in self.keyframes.iter().flatten() {
                if kf.axis != axis {
                    continue;
                }
                let Some(elapsed) = at.checked_since(kf.at) else {
                    continue;
                };
                if elapsed > RELOCK_BRIEF_WINDOW {
                    continue;
                }
                if tilt_angle_between(kf.tilt_ref, calibrated) > RELOCK_MAX_TILT_RAD {
                    continue;
                }
                let signed_dyaw =
                    Angle::from_radians(kf.raw_heading_rad).signed_radians_to(current_heading);
                let envelope =
                    2.5 * prior_rate_rad_s.max(0.10_f32.to_radians()) * elapsed.as_secs_f32()
                        + 0.5_f32.to_radians();
                if signed_dyaw.abs() <= envelope {
                    relock_d_delta = -signed_dyaw;
                    break;
                }
            }
        }

        self.anchor = Some((at, raw));
        self.motion = RestMotion::Resting;
        self.resting_axis = axis;
        self.last_raw_heading_rad = current_heading.radians();
        self.last_absorb_at = Some(at);
        self.rest_tilt_ref = Some(calibrated);
        self.last_resting_frame = Some((at, base_world, calibrated));
        self.rate_window_anchor = Some((at, current_heading.radians()));
        self.move_started_at = None;
        relock_d_delta
    }

    fn push_keyframe(&mut self, at: MonoTime, base_world: Orientation, calibrated: Orientation) {
        let axis = least_vertical_axis(base_world);
        let raw_heading_rad = planar_angle(base_world.to_mat3(), axis).radians();
        self.keyframes[self.keyframe_cursor] = Some(RestKeyframe {
            at,
            tilt_ref: calibrated,
            raw_heading_rad,
            axis,
        });
        self.keyframe_cursor = (self.keyframe_cursor + 1) % KEYFRAME_COUNT;
    }
}

/// Estimates cohesive common-mode world yaw angular velocity (`rad/s`) across fresh active
/// devices (`Head` + free trackers) using uncorrected base orientations, requiring at least two
/// distinct devices to agree within velocity tolerance.
pub(super) fn detect_common_mode_yaw_rate(
    samples: &[(Bone, Orientation, Orientation)],
    dt_s: f32,
) -> Option<f32> {
    if samples.len() < 2 || dt_s <= 0.0 {
        return None;
    }
    let mut device_rates = [0.0_f32; 24];
    let mut device_count = 0_usize;
    let mut votes = [0.0_f32; 25];
    let mut vote_count = 0_usize;
    for &(bone, prev, curr) in samples {
        if device_count >= device_rates.len() {
            break;
        }
        if let Some(d) = planar_yaw_delta(prev, curr) {
            let rate = d / dt_s;
            device_rates[device_count] = rate;
            device_count += 1;
            votes[vote_count] = rate;
            vote_count += 1;
            // Give Head slightly stronger vote without unbounded allocation.
            if bone == Bone::Head && vote_count < votes.len() {
                votes[vote_count] = rate;
                vote_count += 1;
            }
        }
    }
    if device_count < 2 {
        return None;
    }
    votes[..vote_count].sort_by(f32::total_cmp);
    let median = votes[vote_count / 2];
    if median.abs() < COMMON_MODE_MIN_RATE_RAD_S {
        return None;
    }
    let rate_tol = (median.abs() * COMMON_MODE_REL_RATE_TOL).max(COMMON_MODE_MIN_RATE_TOL_RAD_S);
    let agreeing = device_rates[..device_count]
        .iter()
        .filter(|&&r| (r - median).abs() <= rate_tol)
        .count();
    (agreeing >= 2).then_some(median)
}

fn planar_yaw_delta(prev: Orientation, curr: Orientation) -> Option<f32> {
    let axis = least_vertical_axis(prev);
    let m_prev = prev.to_mat3();
    let m_curr = curr.to_mat3();
    let horiz_prev = m_prev[0][axis].hypot(m_prev[2][axis]);
    let horiz_curr = m_curr[0][axis].hypot(m_curr[2][axis]);
    if horiz_prev < 0.25 || horiz_curr < 0.25 {
        return None;
    }
    let a = planar_angle(m_prev, axis);
    let b = planar_angle(m_curr, axis);
    Some(a.signed_radians_to(b))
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

fn planar_angle(matrix: [[f32; 3]; 3], axis: usize) -> Angle {
    // Right-handed rotation R_y(+theta) moves +Z toward +X, so atan2(x, z) increases with +yaw.
    Angle::from_radians(matrix[0][axis].atan2(matrix[2][axis]))
}

fn tilt_angle_between(a: Orientation, b: Orientation) -> f32 {
    // Express world +Y in each bone's local frame (`q^-1 * Y_world`); strictly invariant to any
    // left-multiplied world-Y yaw rotation and free of Euler/pole discontinuities during side-lying.
    let ga = a.inverse().rotate_vector(Vector::Y);
    let gb = b.inverse().rotate_vector(Vector::Y);
    ga.cross(gb).length().atan2(ga.dot(gb))
}
