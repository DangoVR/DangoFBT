use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, Angle, Bone, MonoTime, RawRotation, SensorSpace, Vector, WorldSpace,
};

use super::{Orientation, has_yaw, tracker_yaw, yaw_rotation};
use crate::TrackerCalibration;

const ENTRY_ATTITUDE_DELTA_RAD: f32 = 2.0_f32.to_radians();
const ENTRY_MAX_ACCEL_MPS2: f32 = 0.35;
const ENTRY_DWELL: Duration = Duration::from_secs(1);
const MAX_ABSORB_DT: Duration = Duration::from_millis(500);
const REST_EXIT_ACCEL_MPS2: f32 = 0.45;
const REST_EXIT_TILT_RAD: f32 = 2.0_f32.to_radians();
const REST_RATE_WINDOW_MIN_S: f32 = 0.16;
const REST_MIN_EXIT_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const REST_MAX_ABSORB_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const RELOCK_MAX_TILT_RAD: f32 = 5.0_f32.to_radians();
const RELOCK_BRIEF_WINDOW: Duration = Duration::from_secs(3);
const KEYFRAME_COUNT: usize = 8;
const COMMON_MODE_MIN_RATE_RAD_S: f32 = 1.5_f32.to_radians();
const COMMON_MODE_MATCH_TOL_RAD: f32 = 1.0_f32.to_radians();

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
    motion: RestMotion,
    resting_axis: usize,
    last_raw_heading_rad: f32,
    last_absorb_at: Option<MonoTime>,
    rest_tilt_ref: Option<Orientation>,
    rate_window_anchor: Option<(MonoTime, f32)>,
    move_started_at: Option<MonoTime>,
    keyframes: [Option<RestKeyframe>; KEYFRAME_COUNT],
    keyframe_cursor: usize,
}

impl Default for RestDetector {
    fn default() -> Self {
        Self {
            anchor: None,
            motion: RestMotion::Moving,
            resting_axis: 0,
            last_raw_heading_rad: 0.0,
            last_absorb_at: None,
            rest_tilt_ref: None,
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
        // but drop timing anchors so resumed samples never absorb a stale gap.
        self.last_absorb_at = None;
        self.rate_window_anchor = None;
        self.anchor = None;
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
        at: MonoTime,
        raw: RawRotation,
        calibration: TrackerCalibration,
        accel_mps2: Option<Vector<SensorSpace>>,
        status: ActiveStatus,
        prior_rate_rad_s: f32,
        common_mode_yaw_delta_rad: Option<f32>,
        common_mode_dt_s: f32,
        current_delta_rad: f32,
    ) -> f32 {
        // HID WOM Sleeping keeps the tracker locked without advancing absorption.
        if status == ActiveStatus::Sleeping {
            return 0.0;
        }
        if status == ActiveStatus::TimedOut {
            self.last_absorb_at = None;
            return 0.0;
        }

        let base_world = calibration.calibrated(raw, 0.0);
        let calibrated = calibration.calibrated(raw, current_delta_rad);
        let low_accel = accel_mps2.is_none_or(|a| a.length() <= ENTRY_MAX_ACCEL_MPS2);

        // Common-mode chair-spin guard: if Head + multiple trackers rotate cohesively in yaw,
        // treat matching yaw motion as genuine body/chair rotation rather than drift.
        if let Some(cm_delta) = common_mode_yaw_delta_rad
            && common_mode_dt_s > 0.0
            && (cm_delta.abs() / common_mode_dt_s) >= COMMON_MODE_MIN_RATE_RAD_S
            && let Some((_, prev_raw)) = self.anchor
        {
            let prev_cal = calibration.calibrated(prev_raw, current_delta_rad);
            if has_yaw(prev_cal) && has_yaw(calibrated) {
                let self_dyaw = tracker_yaw(prev_cal).signed_radians_to(tracker_yaw(calibrated));
                if (self_dyaw - cm_delta).abs() <= COMMON_MODE_MATCH_TOL_RAD {
                    if self.is_resting() {
                        self.exit_resting(at, raw, base_world, calibrated);
                    } else {
                        self.anchor = Some((at, raw));
                    }
                    return 0.0;
                }
            }
        }

        if !self.is_resting() {
            let Some((since, anchor_raw)) = self.anchor else {
                self.anchor = Some((at, raw));
                return 0.0;
            };
            let delta_angle = anchor_raw.attitude().angle_between(raw.attitude());
            if delta_angle > ENTRY_ATTITUDE_DELTA_RAD || !low_accel {
                self.anchor = Some((at, raw));
                return 0.0;
            }
            let held = at.checked_since(since).unwrap_or_default();
            if held >= ENTRY_DWELL && low_accel {
                return self.enter_resting(at, raw, base_world, calibrated, prior_rate_rad_s);
            }
            return 0.0;
        }

        // Resting exit checks: never slide the tilt reference or absorb genuine human motion.
        let high_accel = accel_mps2.is_some_and(|a| a.length() > REST_EXIT_ACCEL_MPS2);
        let tilted = self
            .rest_tilt_ref
            .is_some_and(|tref| tilt_angle_between(tref, calibrated) > REST_EXIT_TILT_RAD);
        if high_accel || tilted {
            self.exit_resting(at, raw, base_world, calibrated);
            return 0.0;
        }

        // Keep `anchor` updated only for common-mode chair-spin comparison; motion exit is
        // governed by fixed `rest_tilt_ref`, `high_accel`, and bounded yaw-rate checks below.
        self.anchor = Some((at, raw));
        let heading = planar_angle(base_world.to_mat3(), self.resting_axis);
        let prev_heading = Angle::from_radians(self.last_raw_heading_rad);
        self.last_raw_heading_rad = heading.radians();

        let Some(prev_at) = self.last_absorb_at.replace(at) else {
            self.rate_window_anchor = Some((at, heading.radians()));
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
        if (d_raw.abs() / dt_s) > exit_rate * 1.5 {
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
                    if win_dyaw > exit_rate * win_dt + 0.35_f32.to_radians() {
                        self.exit_resting(at, raw, base_world, calibrated);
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
        -d_raw.clamp(-max_absorb, max_absorb)
    }

    fn exit_resting(
        &mut self,
        at: MonoTime,
        raw: RawRotation,
        base_world: Orientation,
        calibrated: Orientation,
    ) {
        self.push_keyframe(at, base_world, calibrated);
        self.motion = RestMotion::Moving;
        self.move_started_at = Some(at);
        self.last_absorb_at = None;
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

/// Estimates cohesive common-mode world yaw delta across active devices (`Head` + free trackers)
/// to distinguish turning in a swivel chair from single-tracker gyro drift.
pub(super) fn detect_common_mode_yaw_delta(
    samples: &[(Bone, Orientation, Orientation)],
) -> Option<f32> {
    if samples.len() < 2 {
        return None;
    }
    let mut deltas = [0.0_f32; 24];
    let mut count = 0_usize;
    for &(bone, prev, curr) in samples {
        if count >= deltas.len() {
            break;
        }
        if has_yaw(prev) && has_yaw(curr) {
            let d = tracker_yaw(prev).signed_radians_to(tracker_yaw(curr));
            deltas[count] = d;
            count += 1;
            // Give Head slightly stronger vote without unbounded allocation.
            if bone == Bone::Head && count < deltas.len() {
                deltas[count] = d;
                count += 1;
            }
        }
    }
    if count < 2 {
        return None;
    }
    deltas[..count].sort_by(f32::total_cmp);
    Some(deltas[count / 2])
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
    // Compare gravity-up alignment (+Y of world mapped into local or world +Y components)
    // plus full pitch/roll by stripping world +Y yaw from both before angle_between.
    let strip_yaw = |q: Orientation| -> Orientation {
        if has_yaw(q) {
            let y = tracker_yaw(q).radians();
            (yaw_rotation(-y) * q.into_space::<WorldSpace, WorldSpace>()).into_space()
        } else {
            q
        }
    };
    strip_yaw(a).angle_between(strip_yaw(b))
}
