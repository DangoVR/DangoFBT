use std::f64::consts::PI;

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, Bone, Point, SkeletonProportions, Vector, WorldSpace,
};

use super::filter::{HeadingFilter, MAX_SLOTS, SPARSE_MAX_STEP_RAD};
use super::{HeadingTrackerSnapshot, Orientation};

const TORSO_BONES: [Bone; 5] = [
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];

const HP_FC_HZ: f64 = 0.5;
const MAX_STEP_DT_S: f64 = 0.10;
const MAX_HEAD_OMEGA_RAD_S: f64 = 1.2;
const MIN_UPRIGHT_Y: f32 = 0.5;
const MIN_HMD_SPEED_MPS: f64 = 0.26;
const MIN_IMU_SPEED_MPS: f64 = 0.16;
const MIN_WINDOW_SAMPLES: u32 = 18;
const MAX_REJECT_SAMPLES: u32 = 40;
const MIN_HMD_ENERGY: f64 = 1.1;
const MIN_CORRELATION: f64 = 0.82;
const MIN_AMP_RATIO: f64 = 0.60;
const MAX_AMP_RATIO: f64 = 1.65;
// Let the 0.5 Hz filters settle before interpreting startup motion as heading evidence.
const FILTER_WARMUP_S: f64 = 1.0;
// Retain at least 4% of yaw information after allowing an unknown timing offset.
const MIN_YAW_TIME_INFORMATION: f64 = 0.04;
const HUBER_C: f64 = 2.0;

/// 2nd-order Butterworth low-pass filter (`fc = 3.0 Hz` at `fs = 50 Hz`), Direct Form II Transposed.
#[derive(Debug, Clone, Copy, Default)]
struct BiquadVec2 {
    initialized: bool,
    z1: [f64; 2],
    z2: [f64; 2],
}

impl BiquadVec2 {
    fn filter(&mut self, x: [f64; 2]) -> [f64; 2] {
        // Pre-computed exact 2nd-order Butterworth coefficients for fc = 3 Hz, fs = 50 Hz:
        // w0 = tan(pi * 3 / 50), k1 = sqrt(2)*w0, k2 = w0^2, a0 = 1 + k1 + k2
        const W0: f64 = 0.190_760_202_214_786_5;
        const K1: f64 = std::f64::consts::SQRT_2 * W0;
        const K2: f64 = W0 * W0;
        const A0: f64 = 1.0 + K1 + K2;
        const B0: f64 = K2 / A0;
        const B1: f64 = 2.0 * B0;
        const B2: f64 = B0;
        const A1: f64 = 2.0 * (K2 - 1.0) / A0;
        const A2: f64 = (1.0 - K1 + K2) / A0;

        if !self.initialized {
            self.initialized = true;
            for c in 0..2 {
                self.z1[c] = (B1 + B2 - A1 - A2) * x[c];
                self.z2[c] = (B2 - A2) * x[c];
            }
            return x;
        }
        let mut y = [0.0_f64; 2];
        for c in 0..2 {
            let yi = B0 * x[c] + self.z1[c];
            self.z1[c] = B1 * x[c] - A1 * yi + self.z2[c];
            self.z2[c] = B2 * x[c] - A2 * yi;
            y[c] = yi;
        }
        y
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct TorsoState {
    prev_a_xz: Option<[f64; 2]>,
    prev_v_hmd_bp: Option<[f64; 2]>,
    v_hp: [f64; 2],
    lpf: BiquadVec2,
    warmup_s: f64,
    s_acc: f64,
    c_acc: f64,
    eu_acc: f64,
    ew_acc: f64,
    yaw_energy: f64,
    time_energy: f64,
    yaw_time_acc: f64,
    count: u32,
}

impl TorsoState {
    fn reset_all(&mut self) {
        *self = Self::default();
    }

    fn reset_window(&mut self) {
        self.s_acc = 0.0;
        self.c_acc = 0.0;
        self.eu_acc = 0.0;
        self.ew_acc = 0.0;
        self.yaw_energy = 0.0;
        self.time_energy = 0.0;
        self.yaw_time_acc = 0.0;
        self.count = 0;
    }
}

/// Factor D: Isomorphic `[0.5 Hz, 3.0 Hz]` velocity-domain 2D Procrustes alignment between
/// neck-lever-arm-compensated 6DoF HMD motion and midline torso IMU linear acceleration.
#[derive(Debug, Clone, Default)]
pub(super) struct AccelProcrustesManager {
    prev_p_ref: Option<[f64; 3]>,
    prev_head_q: Option<[f64; 4]>,
    prev_v_hmd_raw: [f64; 2],
    v_hmd_hp: [f64; 2],
    hmd_lpf: BiquadVec2,
    torso: [TorsoState; TORSO_BONES.len()],
}

impl AccelProcrustesManager {
    pub(super) fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub(super) fn reset_bone(&mut self, bone: Bone) {
        if bone == Bone::Head {
            self.reset_all();
            return;
        }
        if let Some(idx) = torso_index(bone) {
            self.torso[idx].reset_all();
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "velocity-domain Procrustes reads pre-built solver slices without allocations"
    )]
    pub(super) fn step(
        &mut self,
        dt_s: f64,
        head_pos: Option<Point<WorldSpace>>,
        head_rot: Option<Orientation>,
        proportions: SkeletonProportions,
        snap_by_bone: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        base_rots: &[Option<Orientation>; BONE_COUNT],
        bone_slots: &[Option<usize>; BONE_COUNT],
        kinematics_fresh: &[bool; BONE_COUNT],
        resting_bones: &[bool; BONE_COUNT],
        filter: &mut HeadingFilter,
    ) {
        let (Some(head_pos), Some(head_rot)) = (head_pos, head_rot) else {
            self.reset_all();
            return;
        };
        if !kinematics_fresh[Bone::Head.index()] {
            self.reset_all();
            return;
        }

        let head_q = head_rot.xyzw().map(f64::from);
        let neck_offset = head_rot.rotate_vector(Vector::new(0.0, -proportions.neck, 0.0));
        let p_ref = [
            f64::from(head_pos.0[0] + neck_offset.0[0]),
            f64::from(head_pos.0[1] + neck_offset.0[1]),
            f64::from(head_pos.0[2] + neck_offset.0[2]),
        ];

        let (Some(prev_p), Some(prev_q)) = (self.prev_p_ref, self.prev_head_q) else {
            self.prev_p_ref = Some(p_ref);
            self.prev_head_q = Some(head_q);
            return;
        };
        if dt_s <= 1e-4 || dt_s > MAX_STEP_DT_S {
            self.reset_all();
            self.prev_p_ref = Some(p_ref);
            self.prev_head_q = Some(head_q);
            return;
        }

        let head_omega = quat_angle(prev_q, head_q) / dt_s;
        if head_omega >= MAX_HEAD_OMEGA_RAD_S {
            self.reset_all();
            self.prev_p_ref = Some(p_ref);
            self.prev_head_q = Some(head_q);
            return;
        }
        let v_hmd_raw = [(p_ref[0] - prev_p[0]) / dt_s, (p_ref[2] - prev_p[2]) / dt_s];
        self.prev_p_ref = Some(p_ref);
        self.prev_head_q = Some(head_q);

        // Isomorphic 0.5 Hz high-pass on HMD velocity (`s / (s + w_hp)`) + 3.0 Hz Butterworth LPF.
        let alpha_hp = (-2.0 * PI * HP_FC_HZ * dt_s).exp();
        self.v_hmd_hp = [
            alpha_hp * (self.v_hmd_hp[0] + (v_hmd_raw[0] - self.prev_v_hmd_raw[0])),
            alpha_hp * (self.v_hmd_hp[1] + (v_hmd_raw[1] - self.prev_v_hmd_raw[1])),
        ];
        self.prev_v_hmd_raw = v_hmd_raw;
        let v_hmd_bp = self.hmd_lpf.filter(self.v_hmd_hp);
        let hmd_speed = v_hmd_bp[0].hypot(v_hmd_bp[1]);

        for (t_idx, bone) in TORSO_BONES.into_iter().enumerate() {
            let b_idx = bone.index();
            let (Some(snap), Some(base_rot), Some(slot)) =
                (snap_by_bone[b_idx], base_rots[b_idx], bone_slots[b_idx])
            else {
                self.torso[t_idx].reset_all();
                continue;
            };
            let Some(accel_sensor) = snap.accel_mps2 else {
                self.torso[t_idx].reset_all();
                continue;
            };
            let upright = base_rot.rotate_vector(Vector::Y).0[1] > MIN_UPRIGHT_Y;
            if snap.status != ActiveStatus::Ok
                || !kinematics_fresh[b_idx]
                || !snap.kinematics_fresh
                || !upright
                || resting_bones[b_idx]
            {
                self.torso[t_idx].reset_all();
                continue;
            }

            // Isomorphic 0.5 Hz leaky integrator on `a(t_{k-1})` matching
            // `v_hmd_raw[k] - v_hmd_raw[k-1] = a_true(t_{k-1}) * dt` with zero phase skew,
            // followed by the identical 3.0 Hz Butterworth LPF.
            let a_world = snap
                .calibration
                .world_acceleration(snap.raw, 0.0, accel_sensor);
            let a_xz = [f64::from(a_world.0[0]), f64::from(a_world.0[2])];
            let st = &mut self.torso[t_idx];
            let prev_a = st.prev_a_xz.replace(a_xz);
            let prev_w = st.prev_v_hmd_bp.replace(v_hmd_bp);
            let (Some(prev_a), Some(prev_w)) = (prev_a, prev_w) else {
                continue;
            };
            st.v_hp = [
                alpha_hp * (st.v_hp[0] + prev_a[0] * dt_s),
                alpha_hp * (st.v_hp[1] + prev_a[1] * dt_s),
            ];
            let v_imu_bp = st.lpf.filter(st.v_hp);
            let imu_speed = v_imu_bp[0].hypot(v_imu_bp[1]);

            st.warmup_s += dt_s;
            if st.warmup_s < FILTER_WARMUP_S
                || hmd_speed < MIN_HMD_SPEED_MPS
                || imu_speed < MIN_IMU_SPEED_MPS
            {
                st.reset_window();
                continue;
            }

            let (ux, uz) = (v_imu_bp[0], v_imu_bp[1]);
            let (wx, wz) = (v_hmd_bp[0], v_hmd_bp[1]);
            st.c_acc += ux * wx + uz * wz;
            st.s_acc += uz * wx - ux * wz;
            st.eu_acc += ux * ux + uz * uz;
            st.ew_acc += wx * wx + wz * wz;

            // Midpoint differencing keeps a circle's timing derivative exactly tangent.
            let mid_w = [0.5 * (wx + prev_w[0]), 0.5 * (wz + prev_w[1])];
            let dw = [(wx - prev_w[0]) / dt_s, (wz - prev_w[1]) / dt_s];
            st.yaw_energy += mid_w[0] * mid_w[0] + mid_w[1] * mid_w[1];
            st.time_energy += dw[0] * dw[0] + dw[1] * dw[1];
            st.yaw_time_acc += mid_w[0] * dw[1] - mid_w[1] * dw[0];
            st.count += 1;

            if st.count < MIN_WINDOW_SAMPLES || st.ew_acc < MIN_HMD_ENERGY {
                continue;
            }

            let denom = (st.eu_acc * st.ew_acc).sqrt();
            if denom <= 1e-9 {
                st.reset_window();
                continue;
            }
            let rho = st.s_acc.hypot(st.c_acc) / denom;
            let amp_ratio = (st.eu_acc / st.ew_acc).sqrt();
            let timing_distinct = st.time_energy <= 1e-9
                || st.yaw_time_acc * st.yaw_time_acc
                    < (1.0 - MIN_YAW_TIME_INFORMATION) * st.yaw_energy * st.time_energy;
            if timing_distinct
                && rho >= MIN_CORRELATION
                && (MIN_AMP_RATIO..=MAX_AMP_RATIO).contains(&amp_ratio)
            {
                let theta_obs = st.s_acc.atan2(st.c_acc);
                let cur_delta = f64::from(filter.delta_rad(slot));
                let residual = wrap_pi(cur_delta - theta_obs);
                let sigma_rad = (5.0 + 15.0 * (1.0 - rho)).to_radians();
                let mut h = [0.0_f64; MAX_SLOTS];
                h[slot] = 1.0;
                filter.update_scalar(
                    &h,
                    residual,
                    sigma_rad * sigma_rad,
                    HUBER_C,
                    SPARSE_MAX_STEP_RAD,
                );
                st.reset_window();
            } else if st.count >= MAX_REJECT_SAMPLES {
                st.reset_window();
            }
        }
    }
}

fn torso_index(bone: Bone) -> Option<usize> {
    TORSO_BONES.iter().position(|&b| b == bone)
}

fn quat_angle(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos()
}

fn wrap_pi(mut rad: f64) -> f64 {
    if rad.abs() <= PI {
        return rad;
    }
    rad %= 2.0 * PI;
    if rad > PI {
        rad -= 2.0 * PI;
    } else if rad <= -PI {
        rad += 2.0 * PI;
    }
    rad
}

#[cfg(test)]
mod tests {
    use slimevr_domain::{RawRotation, Rotation, SensorSpace};

    use super::*;
    use crate::TrackerCalibration;

    const DT_S: f64 = 0.02;

    struct Rig {
        manager: AccelProcrustesManager,
        filter: HeadingFilter,
        torso: HeadingTrackerSnapshot,
        head_rot: Orientation,
        head_fresh: bool,
        resting: bool,
    }

    impl Rig {
        fn new(drift_rad: f32) -> Self {
            let mut filter = HeadingFilter::default();
            filter.ensure_slot(0, true);
            Self {
                manager: AccelProcrustesManager::default(),
                filter,
                torso: HeadingTrackerSnapshot {
                    bone: Bone::UpperChest,
                    status: ActiveStatus::Ok,
                    raw: RawRotation::from_wire_xyzw(
                        Rotation::<slimevr_domain::BoneSpace, WorldSpace>::from_euler_yxz(
                            0.0, drift_rad, 0.0,
                        )
                        .xyzw(),
                    ),
                    calibration: TrackerCalibration::default(),
                    accel_mps2: None,
                    position: None,
                    prior_rate_rad_s: 0.2_f32.to_radians(),
                    enabled: true,
                    rotation_fresh: true,
                    kinematics_fresh: true,
                    impact: false,
                    observed_at: None,
                    firmware_moving: false,
                    firmware_resting: false,
                    joint_axes: Default::default(),
                },
                head_rot: Orientation::IDENTITY,
                head_fresh: true,
                resting: false,
            }
        }

        fn step(
            &mut self,
            head_pos: Option<Point<WorldSpace>>,
            accel: Option<Vector<SensorSpace>>,
        ) {
            self.torso.accel_mps2 = accel;
            let mut snap_by_bone = [None; BONE_COUNT];
            let mut base_rots = [None; BONE_COUNT];
            let mut bone_slots = [None; BONE_COUNT];
            let mut kinematics_fresh = [false; BONE_COUNT];
            let mut resting = [false; BONE_COUNT];
            let chest = Bone::UpperChest.index();
            snap_by_bone[chest] = Some(&self.torso);
            base_rots[chest] = Some(self.torso.calibration.calibrated(self.torso.raw, 0.0));
            bone_slots[chest] = Some(0);
            kinematics_fresh[Bone::Head.index()] = self.head_fresh;
            kinematics_fresh[chest] = true;
            resting[chest] = self.resting;
            self.manager.step(
                DT_S,
                head_pos,
                Some(self.head_rot),
                SkeletonProportions::DEFAULT,
                &snap_by_bone,
                &base_rots,
                &bone_slots,
                &kinematics_fresh,
                &resting,
                &mut self.filter,
            );
        }
    }

    fn walking_sample(t: f64) -> (Point<WorldSpace>, Vector<SensorSpace>) {
        let omega = 2.0 * PI * 0.8;
        (
            Point::new(
                (0.35 * (omega * t).sin()) as f32,
                1.6,
                (0.25 * (omega * t).cos()) as f32,
            ),
            Vector::new(
                (-0.35 * omega * omega * (omega * t).sin()) as f32,
                0.0,
                (-0.25 * omega * omega * (omega * t).cos()) as f32,
            ),
        )
    }

    #[test]
    fn factor_d_recovers_drifted_torso_yaw_during_translation() {
        let drift_rad = 20.0_f32.to_radians();
        let mut rig = Rig::new(drift_rad);
        for tick in 0..700 {
            let (position, accel) = walking_sample(f64::from(tick) * DT_S);
            rig.step(Some(position), Some(accel));
        }

        let err_deg = (rig.filter.delta_rad(0) + drift_rad).to_degrees().abs();
        assert!(
            err_deg < 3.0,
            "expected Factor D to recover 20 deg torso drift, residual={err_deg:.2} deg"
        );
    }

    #[test]
    fn factor_d_recovers_drift_during_straight_walking_with_speed_zero_crossings() {
        let drift_rad = 20.0_f32.to_radians();
        let mut rig = Rig::new(drift_rad);
        let omega = 2.0 * PI * 0.8;
        for tick in 0..1_000 {
            let phase = omega * f64::from(tick) * DT_S;
            rig.step(
                Some(Point::new((0.35 * phase.sin()) as f32, 1.6, 0.0)),
                Some(Vector::new(
                    (-0.35 * omega * omega * phase.sin()) as f32,
                    0.0,
                    0.0,
                )),
            );
        }

        let err_deg = (rig.filter.delta_rad(0) + drift_rad).to_degrees().abs();
        assert!(
            err_deg < 3.0,
            "straight walking did not recover torso drift: {err_deg:.2} deg"
        );
    }

    #[test]
    fn factor_d_rejects_circular_motion_with_ambiguous_timing() {
        for delay_s in [0.0, 0.08, -0.12] {
            let mut rig = Rig::new(0.0);
            let initial_cov = rig.filter.cov;
            let omega = 2.0 * PI * 0.8;
            for tick in 0..700 {
                let t = f64::from(tick) * DT_S;
                let phase = omega * t;
                let accel_phase = omega * (t - delay_s);
                rig.step(
                    Some(Point::new(
                        (0.35 * phase.sin()) as f32,
                        1.6,
                        (0.35 * phase.cos()) as f32,
                    )),
                    Some(Vector::new(
                        (-0.35 * omega * omega * accel_phase.sin()) as f32,
                        0.0,
                        (-0.35 * omega * omega * accel_phase.cos()) as f32,
                    )),
                );
                assert!(
                    rig.filter.delta_rad(0).abs() < 1e-6,
                    "circular motion with {delay_s}s timing offset changed heading at tick {tick}"
                );
            }
            assert_eq!(
                rig.filter.cov, initial_cov,
                "ambiguous circular motion must not reduce heading uncertainty"
            );
        }
    }

    #[test]
    fn factor_d_discards_partial_windows_on_dropout_and_recovers_from_fresh_samples() {
        for dropout in 0..5 {
            let drift_rad = 20.0_f32.to_radians();
            let mut rig = Rig::new(drift_rad);
            let mut tick = 0;
            while rig.manager.torso[0].count < MIN_WINDOW_SAMPLES - 1 {
                assert!(tick < 200, "walking did not start a window");
                let (position, accel) = walking_sample(f64::from(tick) * DT_S);
                rig.step(Some(position), Some(accel));
                tick += 1;
            }
            let initial_cov = rig.filter.cov;
            let (position, accel) = walking_sample(f64::from(tick) * DT_S);
            rig.head_fresh = dropout != 2;
            rig.torso.kinematics_fresh = dropout != 3;
            rig.resting = dropout == 4;
            rig.step(
                (dropout != 0).then_some(position),
                (dropout != 1).then_some(accel),
            );
            rig.head_fresh = true;
            rig.torso.kinematics_fresh = true;
            rig.resting = false;
            tick += 1;

            // A new location after loss must seed a derivative, not connect to the old position.
            for fresh_tick in 0..MIN_WINDOW_SAMPLES - 1 {
                let (mut position, accel) = walking_sample(f64::from(tick) * DT_S);
                position.0[0] += 2.0;
                rig.step(Some(position), Some(accel));
                assert!(
                    rig.filter.delta_rad(0).abs() < 1e-6,
                    "dropout {dropout} reused a partial window after {fresh_tick} fresh samples"
                );
                tick += 1;
            }
            assert_eq!(
                rig.filter.cov, initial_cov,
                "dropout {dropout} reduced uncertainty before a complete fresh window"
            );

            for _ in 0..700 {
                let (mut position, accel) = walking_sample(f64::from(tick) * DT_S);
                position.0[0] += 2.0;
                rig.step(Some(position), Some(accel));
                tick += 1;
            }
            let err_deg = (rig.filter.delta_rad(0) + drift_rad).to_degrees().abs();
            assert!(
                err_deg < 3.0,
                "dropout {dropout} did not recover from fresh translation: {err_deg:.2} deg"
            );
        }
    }

    #[test]
    fn factor_d_rejects_stationary_head_whip_with_neck_lever_arm() {
        let mut rig = Rig::new(0.0);
        let proportions = SkeletonProportions::DEFAULT;
        let neck_base = Point::<WorldSpace>::new(0.0, 1.48, 0.0);
        for tick in 0..150 {
            let t = f64::from(tick) * DT_S;
            let pitch = (0.65 * (2.0 * PI * 0.9 * t).sin()) as f32;
            let yaw = (0.75 * (2.0 * PI * 0.7 * t).cos()) as f32;
            rig.head_rot = Orientation::from_euler_yxz(pitch, yaw, 0.0);
            let neck_vec = rig
                .head_rot
                .rotate_vector(Vector::new(0.0, -proportions.neck, 0.0));
            rig.step(
                Some(Point::new(
                    neck_base.0[0] - neck_vec.0[0],
                    neck_base.0[1] - neck_vec.0[1],
                    neck_base.0[2] - neck_vec.0[2],
                )),
                Some(Vector::ZERO),
            );
        }

        let err_deg = rig.filter.delta_rad(0).to_degrees().abs();
        assert!(
            err_deg < 0.5,
            "stationary head whip should not induce torso yaw error, got {err_deg:.2} deg"
        );
    }
}
