//! Offline short-occlusion estimators. The caller owns observation validity and outage budgets.

use crate::fallback::compute_two_imu_anchored_pose;
use crate::math::{
    Quat, RigidPose, Vec3, quat_exp_so3, quat_inv, quat_mul, quat_normalize, quat_rotate, vec3_add,
    vec3_cross, vec3_finite, vec3_norm, vec3_scale, vec3_sub,
};

pub const DEFAULT_FLEXION_DECAY_TAU_S: f64 = 0.08;
pub const ELBOW_MAX_FLEXION_RAD: f64 = 165.0_f64.to_radians();
pub const MIN_REACH_RATIO: f64 = 0.50;
pub const MAX_REACH_RATIO: f64 = 1.50;
pub const MIN_PLANE_SIN: f64 = 0.08;
pub const ONE_IMU_DEFAULT_BUDGET_S: f64 = 0.20;
const MAX_RATE_RAD_S: f64 = 8.0;
const EXTENDED: Vec3 = [0.0, -1.0, 0.0];

#[derive(Debug, Clone, Copy)]
pub struct OneImuHistorySample {
    pub time_ns: u64,
    pub elbow_pos: Vec3,
    pub upper_arm_rot: Quat,
    pub controller_pose: RigidPose,
    pub forearm_length_m: f64,
}

impl OneImuHistorySample {
    fn direction(&self, lever: Vec3) -> Option<Vec3> {
        let length = self.forearm_length_m;
        let wrist = vec3_sub(
            self.controller_pose.pos,
            quat_rotate(quat_normalize(self.controller_pose.rot)?, lever),
        );
        let offset = vec3_sub(wrist, self.elbow_pos);
        let reach = vec3_norm(offset);
        if length <= 0.0 || !(MIN_REACH_RATIO..=MAX_REACH_RATIO).contains(&(reach / length)) {
            return None;
        }
        Some(quat_rotate(
            quat_inv(quat_normalize(self.upper_arm_rot)?),
            vec3_scale(offset, reach.recip()),
        ))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OneImuHingeState {
    pub u_0: Vec3,
    pub t_0_ns: u64,
    pub c_t0: Vec3,
    pub w_pred_t0: Vec3,
    pub q_u0: Quat,
    pub q_c0: Quat,
    pub forearm_length_m: f64,
    pub grip_lever_local: Vec3,
    pub bend_axis_local: Vec3,
    pub theta_dot_0: f64,
    pub tau_s: f64,
    pub abstained_rate: bool,
}

pub use OneImuHingeState as OneImuHingePredictor;

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn flexion(u: Vec3) -> f64 {
    (-u[1]).clamp(-1.0, 1.0).acos()
}

impl OneImuHingeState {
    #[must_use]
    pub fn init(
        history: &[OneImuHistorySample],
        grip_lever_local: Vec3,
        tau_s: f64,
    ) -> Option<Self> {
        if !tau_s.is_finite() || tau_s <= 0.0 || !vec3_finite(grip_lever_local) {
            return None;
        }
        let (last, earlier) = history.split_last()?;
        let u_0 = last.direction(grip_lever_local)?;
        let q_u0 = quat_normalize(last.upper_arm_rot)?;
        let q_c0 = quat_normalize(last.controller_pose.rot)?;
        let forearm_length_m = last.forearm_length_m;
        let w_pred_t0 = vec3_add(
            last.elbow_pos,
            quat_rotate(q_u0, vec3_scale(u_0, forearm_length_m)),
        );

        // Adjacent 100 Hz samples rarely span a conditioned angle. Search back from the newest
        // direction, retaining an older plane even when the final few frames are stationary.
        let mut plane = None;
        let mut previous_plane = None;
        let mut newer = u_0;
        let mut newer_time = last.time_ns;
        let mut min_rate = f64::INFINITY;
        let mut max_rate = f64::NEG_INFINITY;
        let mut span_s = 0.0;
        let mut change = 0.0;
        for sample in earlier.iter().rev() {
            let elapsed = last.time_ns.checked_sub(sample.time_ns)?;
            if elapsed > 250_000_000 {
                break;
            }
            let step = newer_time.checked_sub(sample.time_ns)?;
            if step == 0 {
                return None;
            }
            let u = sample.direction(grip_lever_local)?;
            if plane.is_none() {
                let conditioned = |end| {
                    let normal = vec3_cross(u, end);
                    let sin = vec3_norm(normal);
                    if sin < MIN_PLANE_SIN {
                        return None;
                    }
                    let reference = if end[1] > u[1] { end } else { u };
                    let sign = dot(normal, vec3_cross(EXTENDED, reference)).signum();
                    Some(vec3_scale(normal, sign / sin))
                };
                plane = conditioned(u_0);
                if plane.is_none() && previous_plane.is_none() {
                    previous_plane = conditioned(newer);
                }
            }
            if elapsed <= 80_000_000 {
                let delta = flexion(newer) - flexion(u);
                let rate = delta / (step as f64 * 1e-9);
                min_rate = min_rate.min(rate);
                max_rate = max_rate.max(rate);
                change += delta;
                span_s = elapsed as f64 * 1e-9;
            } else if plane.is_some() {
                break;
            }
            newer = u;
            newer_time = sample.time_ns;
        }
        let plane = plane.or(previous_plane);
        let abstained_rate = plane.is_none()
            || span_s < 0.02
            || (min_rate < -0.1 && max_rate > 0.1)
            || max_rate - min_rate > MAX_RATE_RAD_S;
        let theta_dot_0 = if abstained_rate {
            0.0
        } else {
            (change / span_s).clamp(-MAX_RATE_RAD_S, MAX_RATE_RAD_S)
        };
        Some(Self {
            u_0,
            t_0_ns: last.time_ns,
            c_t0: last.controller_pose.pos,
            w_pred_t0,
            q_u0,
            q_c0,
            forearm_length_m,
            grip_lever_local,
            bend_axis_local: plane.unwrap_or([1.0, 0.0, 0.0]),
            theta_dot_0,
            tau_s,
            abstained_rate,
        })
    }

    #[must_use]
    pub fn predict(
        &self,
        now_ns: u64,
        elbow_pos: Vec3,
        upper_arm_rot: Quat,
        live_native_rot: Option<Quat>,
    ) -> RigidPose {
        let anchor = RigidPose {
            pos: self.c_t0,
            rot: self.q_c0,
        };
        let Some(upper) = quat_normalize(upper_arm_rot).filter(|_| vec3_finite(elbow_pos)) else {
            return anchor;
        };
        let dt_s = now_ns.saturating_sub(self.t_0_ns) as f64 * 1e-9;
        let theta = flexion(self.u_0);
        let advance = self.theta_dot_0 * damped_time(dt_s, self.tau_s);
        let delta = advance.clamp(-theta, ELBOW_MAX_FLEXION_RAD - theta);
        let u = quat_rotate(
            quat_exp_so3(vec3_scale(self.bend_axis_local, delta)),
            self.u_0,
        );
        let wrist = vec3_add(
            elbow_pos,
            quat_rotate(upper, vec3_scale(u, self.forearm_length_m)),
        );
        compute_two_imu_anchored_pose(
            anchor,
            self.w_pred_t0,
            self.q_u0,
            self.grip_lever_local,
            wrist,
            upper,
            live_native_rot.and_then(quat_normalize),
        )
        .unwrap_or(anchor)
    }
}

fn damped_time(dt_s: f64, tau_s: f64) -> f64 {
    if tau_s > 0.0 && tau_s.is_finite() {
        -tau_s * (-dt_s.max(0.0) / tau_s).exp_m1()
    } else {
        0.0
    }
}

#[must_use]
pub const fn predict_hold(anchor_pose: RigidPose) -> RigidPose {
    anchor_pose
}

#[must_use]
pub fn predict_damped_velocity(
    anchor_pose: RigidPose,
    vel: Vec3,
    ang_vel: Vec3,
    dt_s: f64,
    damp_tau_s: f64,
) -> RigidPose {
    let t = damped_time(dt_s, damp_tau_s);
    RigidPose {
        pos: vec3_add(anchor_pose.pos, vec3_scale(vel, t)),
        rot: quat_mul(quat_exp_so3(vec3_scale(ang_vel, t)), anchor_pose.rot),
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MetricsSummary {
    pub median_pos_err_m: f64,
    pub p95_pos_err_m: f64,
    pub median_ang_err_deg: f64,
    pub p95_ang_err_deg: f64,
    pub max_entry_jump_m: f64,
    pub max_exit_jump_m: f64,
    pub coverage_frac: f64,
    pub abstentions: usize,
    pub false_takeovers: usize,
    pub samples: usize,
}

/// Linearly interpolated sample quantile (type 7) for ascending values and p in [0, 1].
#[must_use]
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if !(0.0..=1.0).contains(&p) {
        return None;
    }
    let rank = sorted.len().checked_sub(1)? as f64 * p;
    let lo = sorted[rank.floor() as usize];
    Some(lo + (sorted[rank.ceil() as usize] - lo) * rank.fract())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{QUAT_IDENTITY, quat_angle, quat_y};

    fn sample(i: usize, angle: f64) -> OneImuHistorySample {
        OneImuHistorySample {
            time_ns: i as u64 * 10_000_000,
            elbow_pos: [0.; 3],
            upper_arm_rot: QUAT_IDENTITY,
            controller_pose: RigidPose {
                pos: quat_rotate(quat_exp_so3([angle, 0., 0.]), [0., -0.27, 0.]),
                rot: QUAT_IDENTITY,
            },
            forearm_length_m: 0.27,
        }
    }

    #[test]
    fn rejects_inconsistent_reach_and_invalid_history() {
        let init = |history: &[OneImuHistorySample]| OneImuHingeState::init(history, [0.; 3], 0.08);
        assert!(init(&[]).is_none());
        assert!(init(&[sample(1, 0.), sample(0, 0.)]).is_none());
        for y in [0., 0.13, 0.41, f64::NAN] {
            let mut s = sample(0, 0.);
            s.controller_pose.pos[1] = y;
            assert!(init(&[s]).is_none());
        }
    }

    #[test]
    fn hinge_stops_at_extension_and_maximum_and_abstains_on_reversal() {
        let state = |angles: [f64; 4]| {
            let mut i = 0;
            let samples = angles.map(|a| {
                i += 1;
                sample(i, a)
            });
            OneImuHingeState::init(&samples, [0.; 3], 0.08).unwrap()
        };
        let extending = state([0.15, 0.10, 0.05, 0.01]);
        assert!(extending.bend_axis_local[0] > 0.999 && extending.theta_dot_0 < -4.);
        let flexing = state([2.70, 2.75, 2.80, 2.85]);
        for (s, limit) in [(extending, 0.), (flexing, ELBOW_MAX_FLEXION_RAD)] {
            let pred = s.predict(240_000_000, [0.; 3], QUAT_IDENTITY, None);
            assert!((flexion(vec3_scale(pred.pos, 1. / 0.27)) - limit).abs() < 1e-7);
        }
        let reversing = state([0.2, 0.28, 0.35, 0.31]);
        assert!(reversing.abstained_rate);
        let pred = reversing.predict(240_000_000, [0.; 3], QUAT_IDENTITY, Some(quat_y(1.0)));
        assert_eq!(pred.pos, reversing.c_t0);
        assert!(quat_angle(pred.rot, quat_y(1.0)) < 1e-7);
    }

    #[test]
    fn damped_velocity_integrates_world_space_rotation_and_translation() {
        let pose = RigidPose {
            pos: [1., 0., 0.],
            rot: quat_exp_so3([1., 0., 0.]),
        };
        let pred = predict_damped_velocity(
            pose,
            [2., 0., 0.],
            [0., 3., 0.],
            0.1 * std::f64::consts::LN_2,
            0.1,
        );
        assert!((pred.pos[0] - 1.1).abs() < 1e-9);
        assert!(quat_angle(pred.rot, quat_mul(quat_y(0.15), pose.rot)) < 1e-7);
        assert_eq!(percentile(&[0., 1., 2., 3.], 0.5), Some(1.5));
        assert!((percentile(&[0., 1., 2., 3.], 0.95).unwrap() - 2.85).abs() < 1e-9);
    }
}
