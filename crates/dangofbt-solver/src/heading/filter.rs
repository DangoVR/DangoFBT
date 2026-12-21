use std::f64::consts::PI;

use dangofbt_domain::{BONE_COUNT, Bone};

use super::joint_2dof::JointKind;

const LEGS: [[Bone; 3]; 2] = [
    [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
    [Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
];
const ARMS: [[Bone; 2]; 2] = [
    [Bone::LeftUpperArm, Bone::LeftLowerArm],
    [Bone::RightUpperArm, Bone::RightLowerArm],
];

const INIT_SIGMA_RAD: f64 = 8.0_f64.to_radians();
const MAX_SIGMA_RAD: f64 = 45.0_f64.to_radians();
const MIN_SIGMA_RAD: f64 = 0.25_f64.to_radians();
const REST_DRIFT_SIGMA_RAD_S: f64 = 0.01_f64.to_radians();
// Effective correlation time (36 s -> sqrt = 6.0 s^0.5) so systematic gyro bias
// tracks 0.3 deg/s ramp drift smoothly without overreacting to soft-tissue noise.
const DRIFT_CORR_SQRT_S: f64 = 6.0;
const SCALE_FACTOR_SIGMA: f64 = 0.005;
const CONTINUOUS_MAX_STEP_RAD: f64 = 0.08_f64.to_radians();
const SPARSE_MAX_STEP_RAD: f64 = 1.2_f64.to_radians();
// A relative joint error cannot identify which of two free sensors drifted.
const MAX_UNANCHORED_RAD: f64 = 5.0_f64.to_radians();

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
struct HeadingState {
    delta: f64,
    variance: f64,
    // Limb joint budget already in delta, or a chest pose offset excluded from delta.
    unanchored: f64,
    active: bool,
    held: bool,
}

impl Default for HeadingState {
    fn default() -> Self {
        Self {
            delta: 0.0,
            variance: INIT_SIGMA_RAD * INIT_SIGMA_RAD,
            unanchored: 0.0,
            active: false,
            held: false,
        }
    }
}

/// Only bones on the same knee/ankle or elbow chain can develop cross-covariance.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub(super) struct HeadingFilter {
    states: [HeadingState; BONE_COUNT],
    legs: [[[f64; 3]; 3]; 2],
    arms: [[[f64; 2]; 2]; 2],
}

impl Default for HeadingFilter {
    fn default() -> Self {
        Self {
            states: [HeadingState::default(); BONE_COUNT],
            legs: [[[0.0; 3]; 3]; 2],
            arms: [[[0.0; 2]; 2]; 2],
        }
    }
}

impl HeadingFilter {
    pub(super) fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub(super) fn is_active(&self, slot: usize) -> bool {
        self.states[slot].active
    }

    pub(super) fn is_held(&self, slot: usize) -> bool {
        self.states[slot].held
    }

    pub(super) fn set_held(&mut self, slot: usize, held: bool) {
        self.states[slot].held = held;
    }

    pub(super) fn ensure_slot(&mut self, slot: usize, reset_cov: bool) {
        if reset_cov && self.is_active(slot) {
            self.clear_slot(slot);
        }
        self.states[slot].active = true;
    }

    pub(super) fn clear_slot(&mut self, slot: usize) {
        self.states[slot] = HeadingState::default();
        let bone = Bone::ALL[slot];
        for (bones, matrix) in LEGS.iter().zip(&mut self.legs) {
            clear_cross(bone, bones, matrix);
        }
        for (bones, matrix) in ARMS.iter().zip(&mut self.arms) {
            clear_cross(bone, bones, matrix);
        }
    }

    pub(super) fn clear_chest_offsets(&mut self) {
        for bone in [Bone::UpperChest, Bone::LowerChest] {
            self.states[bone.index()].unanchored = 0.0;
        }
    }

    pub(super) fn update_chest_offset(
        &mut self,
        chest: Bone,
        target: Option<(f32, f64)>,
        dt_s: f64,
    ) {
        debug_assert!(matches!(chest, Bone::UpperChest | Bone::LowerChest));
        let offset = &mut self.states[chest.index()].unanchored;
        let (goal, limit) = match target {
            Some((angle, elapsed)) if angle != 0.0 => {
                (f64::from(angle), 0.2_f64.to_radians() * elapsed)
            }
            _ => (0.0, 8.0_f64.to_radians() * dt_s),
        };
        *offset += (goal - *offset).clamp(-limit, limit);
    }

    pub(super) fn pose_yaw_rad(&self, bone: Bone) -> f32 {
        let state = &self.states[bone.index()];
        if matches!(bone, Bone::UpperChest | Bone::LowerChest) {
            (state.delta + state.unanchored) as f32
        } else {
            state.delta as f32
        }
    }

    pub(super) fn apply_rest_absorption(&mut self, slot: usize, d_delta_rad: f64) {
        let state = &mut self.states[slot];
        if state.active && d_delta_rad.is_finite() {
            state.delta = wrap_pi(state.delta + d_delta_rad);
        }
    }

    pub(super) fn predict_slot(
        &mut self,
        slot: usize,
        dt_s: f64,
        is_resting: bool,
        sigma_bias_rad_s: f64,
        abs_turn_rad: f64,
    ) {
        let state = &mut self.states[slot];
        if !state.active || dt_s <= 0.0 {
            return;
        }
        let q = if is_resting {
            REST_DRIFT_SIGMA_RAD_S * REST_DRIFT_SIGMA_RAD_S * dt_s
        } else {
            let eff_bias = sigma_bias_rad_s * DRIFT_CORR_SQRT_S;
            let bias_var = eff_bias * eff_bias * dt_s;
            let scale_var =
                (SCALE_FACTOR_SIGMA * abs_turn_rad) * (SCALE_FACTOR_SIGMA * abs_turn_rad);
            bias_var + scale_var
        };
        let max_var = MAX_SIGMA_RAD * MAX_SIGMA_RAD;
        state.variance = (state.variance + q).min(max_var);
    }

    pub(super) fn update_joint(
        &mut self,
        kind: JointKind,
        slots: [Option<usize>; 2],
        derivative: f64,
        residual: f64,
        meas_var: f64,
        huber_c: f64,
    ) {
        use JointKind::*;
        let side = match kind {
            LeftKnee | LeftAnkle | LeftElbow => 0,
            RightKnee | RightAnkle | RightElbow => 1,
        };
        let [parent, child] = slots;
        let observation = Observation {
            residual,
            meas_var,
            huber_c,
            max_step_rad: CONTINUOUS_MAX_STEP_RAD,
        };
        match kind {
            LeftElbow | RightElbow => {
                Self::update_scalar(
                    &mut self.states,
                    slots,
                    [-derivative, derivative],
                    &mut self.arms[side],
                    observation,
                );
            }
            LeftKnee | RightKnee | LeftAnkle | RightAnkle => {
                // A knee observation can change the shin-foot covariance and vice versa.
                let (slots, h) = if matches!(kind, LeftKnee | RightKnee) {
                    (
                        [parent, child, Some(LEGS[side][2].index())],
                        [-derivative, derivative, 0.0],
                    )
                } else {
                    (
                        [Some(LEGS[side][0].index()), parent, child],
                        [0.0, -derivative, derivative],
                    )
                };
                Self::update_scalar(
                    &mut self.states,
                    slots,
                    h,
                    &mut self.legs[side],
                    observation,
                );
            }
        }
    }

    pub(super) fn update_absolute(
        &mut self,
        slot: usize,
        residual: f64,
        meas_var: f64,
        huber_c: f64,
    ) {
        Self::update_scalar(
            &mut self.states,
            [Some(slot)],
            [1.0],
            &mut [[0.0]],
            Observation {
                residual,
                meas_var,
                huber_c,
                max_step_rad: SPARSE_MAX_STEP_RAD,
            },
        );
    }

    fn update_scalar<const N: usize>(
        states: &mut [HeadingState; BONE_COUNT],
        slots: [Option<usize>; N],
        h: [f64; N],
        p: &mut [[f64; N]; N],
        observation: Observation,
    ) {
        let Observation {
            residual,
            meas_var,
            huber_c,
            max_step_rad,
        } = observation;
        if !residual.is_finite() || !meas_var.is_finite() || meas_var <= 0.0 {
            return;
        }

        let slots = slots.map(|slot| slot.filter(|&s| states[s].active));
        let mut ph = [0.0_f64; N];
        let mut hph = 0.0_f64;
        for (i, slot) in slots.iter().enumerate() {
            let Some(s) = *slot else { continue };
            p[i][i] = states[s].variance;
            for j in 0..N {
                if slots[j].is_some() && h[j] != 0.0 {
                    ph[i] += p[i][j] * h[j];
                }
            }
            hph += h[i] * ph[i];
        }
        if hph <= 1e-18 || !hph.is_finite() {
            return;
        }

        let s_nominal = hph + meas_var;
        let abs_z = residual.abs() / s_nominal.sqrt();
        let huber_w = if abs_z > huber_c {
            (huber_c / abs_z).max(0.05)
        } else {
            1.0
        };
        let r_eff = meas_var / huber_w;
        let denom = hph + r_eff;
        if denom <= 1e-18 || !denom.is_finite() {
            return;
        }

        let mut k = [0.0_f64; N];
        let innov = -residual;
        // A fixed reference has no state, so its joint observation has just one nonzero term.
        let relative = (0..N)
            .filter(|&i| slots[i].is_some() && h[i] != 0.0)
            .nth(1)
            .is_some();
        let mut scale = 1.0_f64;
        for (i, slot) in slots.iter().enumerate() {
            let Some(s) = *slot else { continue };
            if states[s].held || h[i] == 0.0 {
                continue;
            }
            k[i] = ph[i] / denom;
            let step = k[i] * innov;
            let mut limit = max_step_rad;
            if relative {
                limit = limit.min(MAX_UNANCHORED_RAD - states[s].unanchored * step.signum());
            }
            if step.abs() > limit {
                scale = scale.min(limit / step.abs());
            }
        }
        if scale <= 0.0 {
            return;
        }
        let r_eff = denom / scale - hph;
        for (i, gain) in k.iter_mut().enumerate() {
            let Some(s) = slots[i] else { continue };
            *gain *= scale;
            let step = *gain * innov;
            if relative {
                states[s].unanchored += step;
            }
            states[s].delta = wrap_pi(states[s].delta + step);
        }

        // Joseph-form covariance update: P' = (I - K h^T) P (I - K h^T)^T + R_eff K K^T.
        let min_var = MIN_SIGMA_RAD * MIN_SIGMA_RAD;
        let max_var = MAX_SIGMA_RAD * MAX_SIGMA_RAD;
        for i in 0..N {
            let Some(s) = slots[i] else { continue };
            for j in i..N {
                if slots[j].is_none() {
                    continue;
                }
                let p_ij = p[i][j] - k[i] * ph[j] - ph[i] * k[j] + (hph + r_eff) * k[i] * k[j];
                if i == j {
                    states[s].variance = p_ij.clamp(min_var, max_var);
                } else {
                    p[i][j] = p_ij;
                    p[j][i] = p_ij;
                }
            }
        }
    }

    #[inline]
    pub(super) fn delta_rad(&self, slot: usize) -> f32 {
        self.states[slot].delta as f32
    }

    #[inline]
    pub(super) fn sigma_deg(&self, slot: usize) -> Option<f32> {
        let state = &self.states[slot];
        state
            .active
            .then(|| state.variance.sqrt().to_degrees() as f32)
    }
}

struct Observation {
    residual: f64,
    meas_var: f64,
    huber_c: f64,
    max_step_rad: f64,
}

fn clear_cross<const N: usize>(bone: Bone, bones: &[Bone; N], matrix: &mut [[f64; N]; N]) {
    if let Some(i) = bones.iter().position(|&b| b == bone) {
        matrix[i].fill(0.0);
        for row in matrix {
            row[i] = 0.0;
        }
    }
}

#[test]
fn repeated_joint_measurements_use_cross_covariance_with_all_bones_active() {
    let variance = INIT_SIGMA_RAD.powi(2);
    for kind in JointKind::ALL {
        let mut filter = HeadingFilter::default();
        for bone in Bone::ALL {
            filter.ensure_slot(bone.index(), false);
        }
        let (parent, child) = kind.bones();
        let slots = [Some(parent.index()), Some(child.index())];
        filter.update_joint(kind, slots, 1.0, 0.0, variance, 1.5);
        filter.update_joint(kind, slots, 1.0, -0.003, variance, 1.5);
        // Two observations with R = prior variance give gains ±1/5 and posterior variance 3R/5.
        for bone in Bone::ALL {
            let (delta, sigma) = if bone == parent || bone == child {
                let step = if bone == parent { -0.0006 } else { 0.0006 };
                (step, 8.0 * 0.6_f32.sqrt())
            } else {
                (0.0, 8.0)
            };
            assert!(
                (filter.delta_rad(bone.index()) - delta).abs() < 1e-6,
                "{kind:?} {bone:?}"
            );
            assert!(
                (filter.sigma_deg(bone.index()).unwrap() - sigma).abs() < 1e-5,
                "{kind:?} {bone:?}"
            );
        }
        filter.clear_slot(child.index());
        filter.ensure_slot(child.index(), false);
        filter.update_joint(kind, slots, 1.0, -0.003, variance, 1.5);
        assert!(
            (filter.delta_rad(child.index()) - 0.003 / 2.6).abs() < 1e-6,
            "{kind:?}"
        );
    }
}

#[test]
fn torso_translation_has_scalar_gain_and_never_changes_a_joint_state() {
    let mut filter = HeadingFilter::default();
    let hip = Bone::Hip.index();
    let shin = Bone::LeftLowerLeg.index();
    filter.ensure_slot(hip, true);
    filter.ensure_slot(shin, true);
    let before = filter.sigma_deg(shin);
    filter.update_absolute(hip, 0.02, INIT_SIGMA_RAD.powi(2), 1.5);
    assert!((filter.delta_rad(hip) + 0.01).abs() < 1e-6);
    assert!((filter.sigma_deg(hip).unwrap() - 8.0 / std::f32::consts::SQRT_2).abs() < 1e-5);
    assert!(filter.delta_rad(shin).abs() < 1e-6);
    assert_eq!(filter.sigma_deg(shin), before);
    filter.set_held(hip, true);
    let held = filter.clone();
    filter.update_absolute(hip, -0.03, INIT_SIGMA_RAD.powi(2), 1.5);
    assert_eq!(filter, held);
}

#[test]
fn a_correlated_leg_cannot_pull_a_locked_foot() {
    let mut filter = HeadingFilter::default();
    let shin = Bone::LeftLowerLeg.index();
    let foot = Bone::LeftFoot.index();
    filter.ensure_slot(shin, true);
    filter.ensure_slot(foot, true);
    filter.update_joint(
        JointKind::LeftAnkle,
        [Some(shin), Some(foot)],
        -1.0,
        0.0,
        0.01,
        1.5,
    );
    filter.set_held(foot, true);
    for _ in 0..10 {
        filter.update_joint(JointKind::LeftKnee, [None, Some(shin)], 1.0, 0.1, 0.01, 1.5);
    }
    assert!(filter.delta_rad(shin) < -0.01);
    assert!(filter.delta_rad(foot).abs() < 1e-6);
}

#[test]
fn an_unanchored_joint_cannot_accumulate_unbounded_yaw_or_consume_rest_correction() {
    let mut filter = HeadingFilter::default();
    filter.ensure_slot(0, true);
    filter.ensure_slot(1, true);
    filter.apply_rest_absorption(0, 14_f64.to_radians());
    let slots = [Some(0), Some(1)];
    for _ in 0..500 {
        filter.update_joint(JointKind::LeftKnee, slots, -1.0, -0.5, 0.01, 1.5);
    }
    assert!((filter.delta_rad(0).to_degrees() - 19.0).abs() < 0.01);
    assert!((filter.delta_rad(1).to_degrees() + 5.0).abs() < 0.01);
    filter.update_joint(JointKind::LeftKnee, slots, -1.0, 0.5, 0.01, 1.5);
    assert!(filter.delta_rad(1).to_degrees() > -4.99);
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
