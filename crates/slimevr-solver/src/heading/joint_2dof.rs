use slimevr_domain::Bone;

use super::Orientation;
use super::filter::{CONTINUOUS_MAX_STEP_RAD, HeadingFilter, MAX_SLOTS};

const DT_50HZ_S: f64 = 0.02;
const MIN_CROSS_NORM: f64 = 0.25;
const MIN_REL_OMEGA_RAD_S: f64 = 0.50;
const MAX_OMEGA_JUMP_RAD_S: f64 = 15.0;
const SIGMA_OMEGA_RAD_S: f64 = 0.45;
const ANKLE_SIGMA_OMEGA_RAD_S: f64 = 0.60;
const MIN_J_DELTA: f64 = 0.22;
const MIN_FISHER_ACC: f64 = 0.45;
const HUBER_C: f64 = 1.5;

const AXIS_BUF_CAP: usize = 120;
const AXIS_MIN_SAMPLES: usize = 80;
const AXIS_MIN_SPREAD_RAD: f64 = 20.0_f64.to_radians();
const AXIS_MAX_OFFSET_RAD: f64 = 15.0_f64.to_radians();
const DIAG_MAX_OFFSET_RAD: f64 = 45.0_f64.to_radians();
const AXIS_MAX_COND: f64 = 500.0;
const AXIS_MIN_NOMINAL_RMS: f64 = 0.08;
const AXIS_REFINE_IMPROVE_RATIO: f64 = 0.65;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum JointKind {
    LeftKnee,
    RightKnee,
    LeftElbow,
    RightElbow,
    LeftAnkle,
    RightAnkle,
}

impl JointKind {
    pub(super) const ALL: [Self; 6] = [
        Self::LeftKnee,
        Self::RightKnee,
        Self::LeftElbow,
        Self::RightElbow,
        Self::LeftAnkle,
        Self::RightAnkle,
    ];

    pub(super) const fn index(self) -> usize {
        self as usize
    }

    pub(super) const fn bones(self) -> (Bone, Bone) {
        match self {
            Self::LeftKnee => (Bone::LeftUpperLeg, Bone::LeftLowerLeg),
            Self::RightKnee => (Bone::RightUpperLeg, Bone::RightLowerLeg),
            Self::LeftElbow => (Bone::LeftUpperArm, Bone::LeftLowerArm),
            Self::RightElbow => (Bone::RightUpperArm, Bone::RightLowerArm),
            Self::LeftAnkle => (Bone::LeftLowerLeg, Bone::LeftFoot),
            Self::RightAnkle => (Bone::RightLowerLeg, Bone::RightFoot),
        }
    }

    const fn nominal_axes(self) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::LeftKnee | Self::RightKnee => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Self::LeftElbow => ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
            Self::RightElbow => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            // Talocrural pitch (+X) + subtalar inversion/eversion (+Z); j1 x j2 = -Y blocks horizontal yaw twist.
            Self::LeftAnkle | Self::RightAnkle => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        }
    }

    const fn sigma_omega_rad_s(self) -> f64 {
        match self {
            Self::LeftAnkle | Self::RightAnkle => ANKLE_SIGMA_OMEGA_RAD_S,
            _ => SIGMA_OMEGA_RAD_S,
        }
    }
}

/// 2nd-order Butterworth low-pass filter (`fc = 5 Hz` at `fs = 50 Hz`), Direct Form II Transposed.
#[derive(Debug, Clone, Copy, Default)]
struct BiquadVec3 {
    initialized: bool,
    z1: [f64; 3],
    z2: [f64; 3],
}

impl BiquadVec3 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn filter(&mut self, x: [f64; 3]) -> [f64; 3] {
        // Pre-computed exact 2nd-order Butterworth coefficients for fc = 5 Hz, fs = 50 Hz:
        // w0 = tan(pi * 5 / 50), k1 = sqrt(2)*w0, k2 = w0^2, a0 = 1 + k1 + k2
        const W0: f64 = 0.324_919_696_232_906_3;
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
            // Initialize delay state at steady-state DC so step 0 has zero transient ring.
            for c in 0..3 {
                self.z1[c] = (B1 + B2 - A1 - A2) * x[c];
                self.z2[c] = (B2 - A2) * x[c];
            }
            return x;
        }
        let mut y = [0.0_f64; 3];
        for c in 0..3 {
            let yi = B0 * x[c] + self.z1[c];
            self.z1[c] = B1 * x[c] - A1 * yi + self.z2[c];
            self.z2[c] = B2 * x[c] - A2 * yi;
            y[c] = yi;
        }
        y
    }
}

#[derive(Debug, Clone, Copy)]
struct AxisSample {
    q1: [f64; 4],
    q2: [f64; 4],
    w1: [f64; 3],
    w2: [f64; 3],
}

impl Default for AxisSample {
    fn default() -> Self {
        Self {
            q1: [0.0, 0.0, 0.0, 1.0],
            q2: [0.0, 0.0, 0.0, 1.0],
            w1: [0.0; 3],
            w2: [0.0; 3],
        }
    }
}

#[derive(Debug, Clone)]
struct JointTracker {
    kind: JointKind,
    j1: [f64; 3],
    j2: [f64; 3],
    refined: bool,
    prev_q1: Option<[f64; 4]>,
    prev_q2: Option<[f64; 4]>,
    q1_delay: [[f64; 4]; 2],
    q2_delay: [[f64; 4]; 2],
    delay_count: u8,
    lpf1: BiquadVec3,
    lpf2: BiquadVec3,
    tick_phase: u8,
    fisher_acc: f64,
    first_q1: Option<[f64; 4]>,
    first_q2: Option<[f64; 4]>,
    max_spread1: f64,
    max_spread2: f64,
    axis_buf: Box<[AxisSample]>,
    axis_len: usize,
    axis_cursor: usize,
    diag_parent_deg: Option<f32>,
    diag_child_deg: Option<f32>,
    diag_done: bool,
}

impl JointTracker {
    fn new(kind: JointKind) -> Self {
        let (j1, j2) = kind.nominal_axes();
        Self {
            kind,
            j1,
            j2,
            refined: false,
            prev_q1: None,
            prev_q2: None,
            q1_delay: [[0.0, 0.0, 0.0, 1.0]; 2],
            q2_delay: [[0.0, 0.0, 0.0, 1.0]; 2],
            delay_count: 0,
            lpf1: BiquadVec3::default(),
            lpf2: BiquadVec3::default(),
            tick_phase: 0,
            fisher_acc: 0.0,
            first_q1: None,
            first_q2: None,
            max_spread1: 0.0,
            max_spread2: 0.0,
            axis_buf: vec![AxisSample::default(); AXIS_BUF_CAP].into_boxed_slice(),
            axis_len: 0,
            axis_cursor: 0,
            diag_parent_deg: None,
            diag_child_deg: None,
            diag_done: false,
        }
    }

    fn reset(&mut self) {
        let (j1, j2) = self.kind.nominal_axes();
        self.j1 = j1;
        self.j2 = j2;
        self.refined = false;
        self.prev_q1 = None;
        self.prev_q2 = None;
        self.q1_delay = [[0.0, 0.0, 0.0, 1.0]; 2];
        self.q2_delay = [[0.0, 0.0, 0.0, 1.0]; 2];
        self.delay_count = 0;
        self.lpf1.reset();
        self.lpf2.reset();
        self.tick_phase = 0;
        self.fisher_acc = 0.0;
        self.first_q1 = None;
        self.first_q2 = None;
        self.max_spread1 = 0.0;
        self.max_spread2 = 0.0;
        self.axis_len = 0;
        self.axis_cursor = 0;
        self.diag_parent_deg = None;
        self.diag_child_deg = None;
        self.diag_done = false;
    }

    fn step(
        &mut self,
        q1_base: Orientation,
        q2_base: Orientation,
        parent_slot: Option<usize>,
        child_slot: Option<usize>,
        filter: &mut HeadingFilter,
    ) {
        let q1 = q1_base.xyzw().map(f64::from);
        let q2 = q2_base.xyzw().map(f64::from);

        let (Some(pq1), Some(pq2)) = (self.prev_q1, self.prev_q2) else {
            self.prev_q1 = Some(q1);
            self.prev_q2 = Some(q2);
            return;
        };
        self.prev_q1 = Some(q1);
        self.prev_q2 = Some(q2);

        let w1_raw = world_omega_from_quats(pq1, q1, DT_50HZ_S);
        let w2_raw = world_omega_from_quats(pq2, q2, DT_50HZ_S);
        if norm3(w1_raw) > MAX_OMEGA_JUMP_RAD_S || norm3(w2_raw) > MAX_OMEGA_JUMP_RAD_S {
            self.lpf1.reset();
            self.lpf2.reset();
            self.delay_count = 0;
            return;
        }

        // Anti-aliasing order: compute angular rate and 5 Hz LPF on every 50 Hz tick first,
        // and pair against 2-tick (40 ms) delayed midpoint orientations to match the ~45 ms LPF lag.
        let w1 = self.lpf1.filter(w1_raw);
        let w2 = self.lpf2.filter(w2_raw);
        let q1_mid = midpoint_quat(pq1, q1);
        let q2_mid = midpoint_quat(pq2, q2);
        let q1_aligned = self.q1_delay[0];
        let q2_aligned = self.q2_delay[0];
        self.q1_delay = [self.q1_delay[1], q1_mid];
        self.q2_delay = [self.q2_delay[1], q2_mid];
        if self.delay_count < 2 {
            self.delay_count += 1;
            return;
        }

        // Decimate to 25 Hz (every 2nd 50 Hz tick = 40 ms) so each sample is linearized once.
        self.tick_phase ^= 1;
        if self.tick_phase != 0 {
            return;
        }

        let delta_p = parent_slot.map_or(0.0, |s| f64::from(filter.delta_rad(s)));
        let delta_c = child_slot.map_or(0.0, |s| f64::from(filter.delta_rad(s)));
        let d_delta = delta_c - delta_p;

        if !self.refined || !self.diag_done {
            self.record_axis_sample(q1_aligned, q2_aligned, w1, w2, d_delta);
        }

        let Some((res, j_delta)) =
            eval_constraint_2dof(q1_aligned, q2_aligned, w1, w2, self.j1, self.j2, d_delta)
        else {
            self.fisher_acc *= 0.985;
            return;
        };

        let mut sigma_omega = self.kind.sigma_omega_rad_s();
        if self.diag_done {
            let max_mismatch = self
                .diag_parent_deg
                .unwrap_or(0.0)
                .max(self.diag_child_deg.unwrap_or(0.0));
            if max_mismatch > 15.0 {
                sigma_omega *= f64::from(max_mismatch / 15.0).clamp(1.0, 3.0);
            }
        }
        let fisher_sample = (j_delta * j_delta) / (sigma_omega * sigma_omega);
        self.fisher_acc = 0.985 * self.fisher_acc + fisher_sample;

        if j_delta.abs() < MIN_J_DELTA || self.fisher_acc < MIN_FISHER_ACC {
            return;
        }

        let mut h = [0.0_f64; MAX_SLOTS];
        if let Some(c_slot) = child_slot {
            h[c_slot] = j_delta;
        }
        if let Some(p_slot) = parent_slot {
            h[p_slot] = -j_delta;
        }
        filter.update_scalar(
            &h,
            res,
            sigma_omega * sigma_omega,
            HUBER_C,
            CONTINUOUS_MAX_STEP_RAD,
        );
    }

    fn record_axis_sample(
        &mut self,
        q1: [f64; 4],
        q2: [f64; 4],
        w1: [f64; 3],
        w2: [f64; 3],
        current_d_delta: f64,
    ) {
        let fq1 = *self.first_q1.get_or_insert(q1);
        let fq2 = *self.first_q2.get_or_insert(q2);
        self.max_spread1 = self.max_spread1.max(quat_angle(fq1, q1));
        self.max_spread2 = self.max_spread2.max(quat_angle(fq2, q2));

        // Store only samples with meaningful relative excitation so the 120-slot buffer is informative.
        let rel_speed = norm3(sub3(w1, w2));
        if rel_speed < 0.35 {
            return;
        }
        self.axis_buf[self.axis_cursor] = AxisSample { q1, q2, w1, w2 };
        self.axis_cursor = (self.axis_cursor + 1) % AXIS_BUF_CAP;
        self.axis_len = (self.axis_len + 1).min(AXIS_BUF_CAP);

        if self.axis_len >= AXIS_MIN_SAMPLES
            && self.max_spread1 >= AXIS_MIN_SPREAD_RAD
            && self.max_spread2 >= AXIS_MIN_SPREAD_RAD
        {
            self.try_refine_axes(current_d_delta);
        }
    }

    fn try_refine_axes(&mut self, initial_d_delta: f64) {
        let samples = &self.axis_buf[..self.axis_len];
        let (nom1, nom2) = self.kind.nominal_axes();
        // Optimize 1D relative delta under nominal axes first so unconverged d_delta never makes
        // corrupted axes appear artificially better than nominal anatomy.
        let nom_delta = optimize_nominal_delta(samples, nom1, nom2, initial_d_delta);
        let baseline_rms = rms_residual(samples, nom1, nom2, nom_delta);
        if !baseline_rms.is_finite() {
            return;
        }

        let mut p1 = AxisChart::from_vec(nom1);
        let mut p2 = AxisChart::from_vec(nom2);
        let mut delta = nom_delta;

        // Check condition number and iterate damped 5D Gauss-Newton (Laidig 2022 Fig. 4 + App. B.1).
        for _ in 0..8 {
            p1.recenter_if_singular();
            p2.recenter_if_singular();
            let j1 = p1.to_vec();
            let j2 = p2.to_vec();

            let mut jtj = [[0.0_f64; 5]; 5];
            let mut jte = [0.0_f64; 5];
            let mut valid_rows = 0_usize;

            for s in samples {
                let Some((e, j_delta)) =
                    eval_constraint_2dof(s.q1, s.q2, s.w1, s.w2, j1, j2, delta)
                else {
                    continue;
                };
                let (dj1_t, dj1_p) = p1.partials();
                let (dj2_t, dj2_p) = p2.partials();
                let [Some(r0), Some(r1), Some(r2), Some(r3), Some(r4)] = [
                    eval_axis_deriv(s, j1, j2, delta, true, dj1_t),
                    eval_axis_deriv(s, j1, j2, delta, true, dj1_p),
                    eval_axis_deriv(s, j1, j2, delta, false, dj2_t),
                    eval_axis_deriv(s, j1, j2, delta, false, dj2_p),
                    Some(j_delta),
                ] else {
                    continue;
                };
                let row = [r0, r1, r2, r3, r4];
                valid_rows += 1;
                for r in 0..5 {
                    jte[r] += row[r] * e;
                    for c in r..5 {
                        jtj[r][c] += row[r] * row[c];
                    }
                }
            }
            if valid_rows < AXIS_MIN_SAMPLES / 2 {
                return;
            }
            for r in 0..5 {
                for c in 0..r {
                    jtj[r][c] = jtj[c][r];
                }
            }

            // Add Levenberg-Marquardt damping for safe step and check conditioning.
            if !well_conditioned_5x5(&jtj, AXIS_MAX_COND) {
                return;
            }
            for (i, row) in jtj.iter_mut().enumerate() {
                row[i] += 1e-3;
            }
            let Some(step) = solve_5x5(jtj, jte.map(|v| -v)) else {
                return;
            };
            p1.theta += step[0].clamp(-0.2, 0.2);
            p1.phi += step[1].clamp(-0.2, 0.2);
            p2.theta += step[2].clamp(-0.2, 0.2);
            p2.phi += step[3].clamp(-0.2, 0.2);
            delta += step[4].clamp(-0.2, 0.2);

            if norm5(step) < 1e-4 {
                break;
            }
        }

        let cand1 = ensure_positive_sign(p1.to_vec(), nom1);
        let cand2 = ensure_positive_sign(p2.to_vec(), nom2);
        let diag1 = clamp_axis_offset(cand1, nom1, DIAG_MAX_OFFSET_RAD);
        let diag2 = clamp_axis_offset(cand2, nom2, DIAG_MAX_OFFSET_RAD);
        let clamped1 = clamp_axis_offset(cand1, nom1, AXIS_MAX_OFFSET_RAD);
        let clamped2 = clamp_axis_offset(cand2, nom2, AXIS_MAX_OFFSET_RAD);

        let diag_rms = rms_residual(samples, diag1, diag2, delta);
        let refined_rms = rms_residual(samples, clamped1, clamped2, delta);

        if baseline_rms >= AXIS_MIN_NOMINAL_RMS {
            if diag_rms.is_finite() && diag_rms <= baseline_rms * AXIS_REFINE_IMPROVE_RATIO {
                self.diag_parent_deg = Some(axis_angle_deg(diag1, nom1));
                self.diag_child_deg = Some(axis_angle_deg(diag2, nom2));
                self.diag_done = true;
            }
            if refined_rms.is_finite() && refined_rms <= baseline_rms * AXIS_REFINE_IMPROVE_RATIO {
                self.j1 = clamped1;
                self.j2 = clamped2;
                self.refined = true;
            }
        } else {
            let parent_deg = if diag_rms.is_finite() && diag_rms <= baseline_rms * 0.85 {
                axis_angle_deg(diag1, nom1).min(5.0)
            } else {
                0.0
            };
            let child_deg = if diag_rms.is_finite() && diag_rms <= baseline_rms * 0.85 {
                axis_angle_deg(diag2, nom2).min(5.0)
            } else {
                0.0
            };
            self.diag_parent_deg = Some(parent_deg);
            self.diag_child_deg = Some(child_deg);
            self.diag_done = true;
            self.refined = true;
        }
    }
}

/// Dual-chart spherical parametrization from Laidig 2022 Fig. 4 (`|sin(theta)| >= 0.5`).
#[derive(Debug, Clone, Copy)]
struct AxisChart {
    alt: bool,
    theta: f64,
    phi: f64,
}

impl AxisChart {
    fn from_vec(v: [f64; 3]) -> Self {
        let v = normalize3(v);
        if v[2].abs() <= 0.866_025_4 {
            Self {
                alt: false,
                theta: v[2].clamp(-1.0, 1.0).acos(),
                phi: v[1].atan2(v[0]),
            }
        } else {
            Self {
                alt: true,
                theta: v[0].clamp(-1.0, 1.0).acos(),
                phi: v[2].atan2(v[1]),
            }
        }
    }

    fn to_vec(self) -> [f64; 3] {
        let (st, ct) = self.theta.sin_cos();
        let (sp, cp) = self.phi.sin_cos();
        if !self.alt {
            [st * cp, st * sp, ct]
        } else {
            [ct, st * cp, st * sp]
        }
    }

    fn partials(self) -> ([f64; 3], [f64; 3]) {
        let (st, ct) = self.theta.sin_cos();
        let (sp, cp) = self.phi.sin_cos();
        if !self.alt {
            ([ct * cp, ct * sp, -st], [-st * sp, st * cp, 0.0])
        } else {
            ([-st, ct * cp, ct * sp], [0.0, -st * sp, st * cp])
        }
    }

    fn recenter_if_singular(&mut self) {
        if self.theta.sin().abs() < 0.5 {
            let v = self.to_vec();
            self.alt = !self.alt;
            if !self.alt {
                self.theta = v[2].clamp(-1.0, 1.0).acos();
                self.phi = v[1].atan2(v[0]);
            } else {
                self.theta = v[0].clamp(-1.0, 1.0).acos();
                self.phi = v[2].atan2(v[1]);
            }
        }
    }
}

/// Manages 2-DoF kinematic constraints for Left/Right Knee, Elbow, and Ankle.
#[derive(Debug, Clone)]
pub(super) struct Joint2DofManager {
    joints: [JointTracker; 6],
}

impl Default for Joint2DofManager {
    fn default() -> Self {
        Self {
            joints: JointKind::ALL.map(JointTracker::new),
        }
    }
}

impl Joint2DofManager {
    pub(super) fn reset_all(&mut self) {
        for j in &mut self.joints {
            j.reset();
        }
    }

    pub(super) fn reset_bone(&mut self, bone: Bone) {
        for j in &mut self.joints {
            let (p, c) = j.kind.bones();
            if p == bone || c == bone {
                j.reset();
            }
        }
    }

    pub(super) fn step_joint(
        &mut self,
        kind: JointKind,
        q1_base: Option<Orientation>,
        q2_base: Option<Orientation>,
        parent_slot: Option<usize>,
        child_slot: Option<usize>,
        filter: &mut HeadingFilter,
    ) {
        let tracker = &mut self.joints[kind.index()];
        let (Some(q1), Some(q2)) = (q1_base, q2_base) else {
            tracker.prev_q1 = None;
            tracker.prev_q2 = None;
            tracker.lpf1.reset();
            tracker.lpf2.reset();
            return;
        };
        if parent_slot.is_none() && child_slot.is_none() {
            return;
        }
        tracker.step(q1, q2, parent_slot, child_slot, filter);
    }

    pub(super) fn bone_mounting_mismatch_deg(&self, bone: Bone) -> Option<f32> {
        let mut worst: Option<f32> = None;
        for j in &self.joints {
            let (p, c) = j.kind.bones();
            if p == bone
                && let Some(deg) = j.diag_parent_deg
            {
                worst = Some(worst.map_or(deg, |w| w.max(deg)));
            }
            if c == bone
                && let Some(deg) = j.diag_child_deg
            {
                worst = Some(worst.map_or(deg, |w| w.max(deg)));
            }
        }
        worst
    }

    #[cfg(test)]
    pub(crate) fn joint_axes(&self, kind: JointKind) -> ([f64; 3], [f64; 3], bool) {
        let j = &self.joints[kind.index()];
        (j.j1, j.j2, j.refined)
    }
}

/// Evaluates Laidig 2022 Eq. 7 in SlimeVR world (`+Y` up) coordinates and analytical
/// derivative `de / d(delta_c - delta_p)`.
fn eval_constraint_2dof(
    q1: [f64; 4],
    q2: [f64; 4],
    w1: [f64; 3],
    w2: [f64; 3],
    j1_local: [f64; 3],
    j2_local: [f64; 3],
    d_delta: f64,
) -> Option<(f64, f64)> {
    let j1_w = rotate_vec_q(q1, j1_local);
    let j2_e2 = rotate_vec_q(q2, j2_local);
    let j2_w = rotate_y(d_delta, j2_e2);
    let w2_w = rotate_y(d_delta, w2);
    let w_rel = sub3(w1, w2_w);
    if norm3(w_rel) < MIN_REL_OMEGA_RAD_S {
        return None;
    }

    let jn = cross3(j1_w, j2_w);
    let jn_norm = norm3(jn);
    if jn_norm < MIN_CROSS_NORM {
        return None;
    }
    let inv = 1.0 / jn_norm;
    let jn_hat = scale3(jn, inv);

    let e = dot3(w_rel, jn_hat);

    // d/d(d_delta) R_y(d_delta) v = y_hat x (R_y(d_delta) v) = [v'_z, 0, -v'_x].
    let dw_rel = scale3(d_ry_v(w2_w), -1.0);
    let djn = cross3(j1_w, d_ry_v(j2_w));
    let djn_hat = scale3(sub3(djn, scale3(jn_hat, dot3(jn_hat, djn))), inv);
    let j_delta = dot3(dw_rel, jn_hat) + dot3(w_rel, djn_hat);

    (e.is_finite() && j_delta.is_finite()).then_some((e, j_delta))
}

fn eval_axis_deriv(
    sample: &AxisSample,
    j1_local: [f64; 3],
    j2_local: [f64; 3],
    d_delta: f64,
    vary_axis1: bool,
    daxis_local: [f64; 3],
) -> Option<f64> {
    let j1_w = rotate_vec_q(sample.q1, j1_local);
    let j2_w = rotate_y(d_delta, rotate_vec_q(sample.q2, j2_local));
    let w_rel = sub3(sample.w1, rotate_y(d_delta, sample.w2));
    let jn = cross3(j1_w, j2_w);
    let jn_norm = norm3(jn);
    if jn_norm < MIN_CROSS_NORM {
        return None;
    }
    let inv = 1.0 / jn_norm;
    let jn_hat = scale3(jn, inv);
    let djn = if vary_axis1 {
        cross3(rotate_vec_q(sample.q1, daxis_local), j2_w)
    } else {
        cross3(
            j1_w,
            rotate_y(d_delta, rotate_vec_q(sample.q2, daxis_local)),
        )
    };
    let djn_hat = scale3(sub3(djn, scale3(jn_hat, dot3(jn_hat, djn))), inv);
    let res = dot3(w_rel, djn_hat);
    res.is_finite().then_some(res)
}

fn rms_residual(samples: &[AxisSample], j1: [f64; 3], j2: [f64; 3], delta: f64) -> f64 {
    let mut sum_sq = 0.0_f64;
    let mut count = 0_usize;
    for s in samples {
        if let Some((e, _)) = eval_constraint_2dof(s.q1, s.q2, s.w1, s.w2, j1, j2, delta) {
            sum_sq += e * e;
            count += 1;
        }
    }
    if count == 0 {
        f64::INFINITY
    } else {
        (sum_sq / count as f64).sqrt()
    }
}

fn axis_angle_deg(a: [f64; 3], b: [f64; 3]) -> f32 {
    dot3(normalize3(a), normalize3(b))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees() as f32
}

fn ensure_positive_sign(v: [f64; 3], nominal: [f64; 3]) -> [f64; 3] {
    if dot3(v, nominal) < 0.0 {
        [-v[0], -v[1], -v[2]]
    } else {
        v
    }
}

fn clamp_axis_offset(v: [f64; 3], nominal: [f64; 3], max_rad: f64) -> [f64; 3] {
    let v = normalize3(v);
    let nom = normalize3(nominal);
    let d = dot3(v, nom).clamp(-1.0, 1.0);
    let angle = d.acos();
    if angle <= max_rad || angle <= 1e-9 {
        return v;
    }
    let ortho = normalize3(sub3(v, scale3(nom, d)));
    let (s, c) = max_rad.sin_cos();
    normalize3(add3(scale3(nom, c), scale3(ortho, s)))
}

fn well_conditioned_5x5(a: &[[f64; 5]; 5], max_cond: f64) -> bool {
    let mut l = [[0.0_f64; 5]; 5];
    let mut min_d = f64::INFINITY;
    let mut max_d = 0.0_f64;
    for i in 0..5 {
        let mut sum = a[i][i];
        for &val in l[i].iter().take(i) {
            sum -= val * val;
        }
        if sum <= 1e-12 || !sum.is_finite() {
            return false;
        }
        let diag = sum.sqrt();
        l[i][i] = diag;
        min_d = min_d.min(diag * diag);
        max_d = max_d.max(a[i][i]);
        for j in (i + 1)..5 {
            let mut s = a[j][i];
            for k in 0..i {
                s -= l[j][k] * l[i][k];
            }
            l[j][i] = s / diag;
        }
    }
    min_d > 0.0 && (max_d / min_d) <= max_cond
}

fn solve_5x5(mut a: [[f64; 5]; 5], mut b: [f64; 5]) -> Option<[f64; 5]> {
    for col in 0..5 {
        let mut best_row = col;
        let mut best_val = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            if row[col].abs() > best_val {
                best_val = row[col].abs();
                best_row = r;
            }
        }
        if best_val < 1e-12 {
            return None;
        }
        if best_row != col {
            a.swap(col, best_row);
            b.swap(col, best_row);
        }
        let inv = 1.0 / a[col][col];
        for r in (col + 1)..5 {
            let factor = a[r][col] * inv;
            for c in col..5 {
                a[r][c] -= factor * a[col][c];
            }
            b[r] -= factor * b[col];
        }
    }
    let mut x = [0.0_f64; 5];
    for r in (0..5).rev() {
        let mut sum = b[r];
        for c in (r + 1)..5 {
            sum -= a[r][c] * x[c];
        }
        x[r] = sum / a[r][r];
        if !x[r].is_finite() {
            return None;
        }
    }
    Some(x)
}

/// Computes world-frame angular velocity from `dq = q_curr * conj(q_prev)` in `[x, y, z, w]`,
/// canonicalized to `w >= 0` before `acos` so twin-polarity flips never spike.
fn world_omega_from_quats(q_prev: [f64; 4], q_curr: [f64; 4], dt_s: f64) -> [f64; 3] {
    let conj_prev = [-q_prev[0], -q_prev[1], -q_prev[2], q_prev[3]];
    let mut dq = mul_quat(q_curr, conj_prev);
    if dq[3] < 0.0 {
        dq = dq.map(|v| -v);
    }
    let v_norm = (dq[0] * dq[0] + dq[1] * dq[1] + dq[2] * dq[2]).sqrt();
    if v_norm < 1e-9 || dt_s <= 0.0 {
        return [0.0; 3];
    }
    let angle = 2.0 * v_norm.atan2(dq[3]);
    let scale = (angle / dt_s) / v_norm;
    [dq[0] * scale, dq[1] * scale, dq[2] * scale]
}

fn optimize_nominal_delta(
    samples: &[AxisSample],
    j1: [f64; 3],
    j2: [f64; 3],
    init_delta: f64,
) -> f64 {
    let mut delta = init_delta;
    for _ in 0..8 {
        let mut sum_jj = 1e-4_f64;
        let mut sum_je = 0.0_f64;
        for s in samples {
            if let Some((e, jd)) = eval_constraint_2dof(s.q1, s.q2, s.w1, s.w2, j1, j2, delta) {
                sum_jj += jd * jd;
                sum_je += jd * e;
            }
        }
        let step = (-sum_je / sum_jj).clamp(-0.3, 0.3);
        delta += step;
        if step.abs() < 1e-4 {
            break;
        }
    }
    delta
}

fn midpoint_quat(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let sum = [
        a[0] + sign * b[0],
        a[1] + sign * b[1],
        a[2] + sign * b[2],
        a[3] + sign * b[3],
    ];
    let n = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2] + sum[3] * sum[3]).sqrt();
    if n > 1e-12 { sum.map(|v| v / n) } else { b }
}

fn quat_angle(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos()
}

fn rotate_y(angle: f64, v: [f64; 3]) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

fn d_ry_v(v_rot: [f64; 3]) -> [f64; 3] {
    [v_rot[2], 0.0, -v_rot[0]]
}

fn rotate_vec_q(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let qv = [q[0], q[1], q[2]];
    let t = scale3(cross3(qv, v), 2.0);
    add3(add3(v, scale3(t, q[3])), cross3(qv, t))
}

fn mul_quat(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn norm5(a: [f64; 5]) -> f64 {
    a.iter().map(|v| v * v).sum::<f64>().sqrt()
}

fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let n = norm3(a);
    if n > 1e-12 {
        scale3(a, 1.0 / n)
    } else {
        [1.0, 0.0, 0.0]
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use slimevr_domain::{Rotation, WorldSpace};

    use super::*;

    type Basis = Rotation<WorldSpace, WorldSpace>;

    fn rot_x(rad: f32) -> Basis {
        Basis::from_euler_yxz(rad, 0.0, 0.0)
    }

    fn rot_y(rad: f32) -> Basis {
        Basis::from_euler_yxz(0.0, rad, 0.0)
    }

    fn rot_z(rad: f32) -> Basis {
        Basis::from_euler_yxz(0.0, 0.0, rad)
    }

    #[test]
    fn ankle_2dof_recovers_drifted_foot_and_tolerates_clean_inversion() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(0, true);
        filter.ensure_slot(1, true);
        let drift = 16.0_f32.to_radians();

        for tick in 0..450 {
            let t = tick as f32 * 0.02;
            let q_shin = rot_x(0.45 * (TAU * 0.45 * t).sin());
            let plantar = 0.48 * (TAU * 0.65 * t).sin();
            let invert = 0.28 * (TAU * 0.4 * t + 0.6).sin();
            // Anatomical 2-DoF ankle: talocrural pitch (X) followed by subtalar roll (Z).
            let q_foot_true = q_shin * rot_x(plantar) * rot_z(invert);
            let q_foot_drifted = rot_y(drift) * q_foot_true;
            mgr.step_joint(
                JointKind::LeftAnkle,
                Some(q_shin.into_space()),
                Some(q_foot_drifted.into_space()),
                Some(0),
                Some(1),
                &mut filter,
            );
        }

        let rel_delta = filter.delta_rad(1) - filter.delta_rad(0);
        let err_deg = (rel_delta + drift).to_degrees().abs();
        assert!(
            err_deg < 3.0,
            "ankle 2-DoF should recover 16 deg foot drift, residual={err_deg:.2} deg"
        );

        // Clean inversion + plantarflexion with 0 drift must not self-induce > 1.5 deg bias.
        let mut clean_mgr = Joint2DofManager::default();
        let mut clean_filter = HeadingFilter::default();
        clean_filter.ensure_slot(0, true);
        clean_filter.ensure_slot(1, true);
        let mut max_err_deg = 0.0_f32;
        for tick in 0..400 {
            let t = tick as f32 * 0.02;
            let q_shin = rot_x(0.35 * (TAU * 0.4 * t).sin());
            let plantar = 0.45 * (TAU * 0.6 * t).sin();
            let invert = 0.40 * (TAU * 0.5 * t + 0.5).sin();
            let q_foot = q_shin * rot_x(plantar) * rot_z(invert);
            clean_mgr.step_joint(
                JointKind::LeftAnkle,
                Some(q_shin.into_space()),
                Some(q_foot.into_space()),
                Some(0),
                Some(1),
                &mut clean_filter,
            );
            let rel = (clean_filter.delta_rad(1) - clean_filter.delta_rad(0))
                .to_degrees()
                .abs();
            max_err_deg = max_err_deg.max(rel);
        }
        assert!(
            max_err_deg < 1.5,
            "clean ankle inversion/plantarflexion induced {max_err_deg:.2} deg"
        );
    }

    #[test]
    fn laidig_5d_diagnoses_mounting_mismatch_and_clears_on_clean_mount() {
        let mut bad_mgr = Joint2DofManager::default();
        let mut bad_filter = HeadingFilter::default();
        bad_filter.ensure_slot(0, true);
        bad_filter.ensure_slot(1, true);
        let mount_offset = 18.0_f32.to_radians();

        let mut clean_mgr = Joint2DofManager::default();
        let mut clean_filter = HeadingFilter::default();
        clean_filter.ensure_slot(0, true);
        clean_filter.ensure_slot(1, true);

        for tick in 0..400 {
            let t = tick as f32 * 0.02;
            let hip_pitch = 0.55 * (TAU * 0.35 * t).sin();
            let hip_yaw = 0.40 * (TAU * 0.22 * t).cos();
            let q_thigh_true = rot_y(hip_yaw) * rot_x(hip_pitch);
            let flex = -0.9 * (0.5 - 0.5 * (TAU * 0.55 * t).cos());
            let ie = 0.22 * (TAU * 0.8 * t).sin();
            let q_shin_true = q_thigh_true * rot_x(flex) * rot_y(ie);
            // Misaligned thigh mount rotates the bone's local frame by `mount_offset` around +Y.
            let q_thigh_misaligned = q_thigh_true * rot_y(mount_offset);

            bad_mgr.step_joint(
                JointKind::LeftKnee,
                Some(q_thigh_misaligned.into_space()),
                Some(q_shin_true.into_space()),
                Some(0),
                Some(1),
                &mut bad_filter,
            );
            clean_mgr.step_joint(
                JointKind::LeftKnee,
                Some(q_thigh_true.into_space()),
                Some(q_shin_true.into_space()),
                Some(0),
                Some(1),
                &mut clean_filter,
            );
        }

        let bad_deg = bad_mgr
            .bone_mounting_mismatch_deg(Bone::LeftUpperLeg)
            .expect("misaligned thigh should complete 5D diagnosis");
        assert!(
            (12.0..=24.0).contains(&bad_deg),
            "expected ~18 deg mounting mismatch, got {bad_deg:.2} deg"
        );
        let clean_deg = clean_mgr
            .bone_mounting_mismatch_deg(Bone::LeftUpperLeg)
            .expect("clean thigh should complete 5D diagnosis");
        assert!(
            clean_deg < 4.0,
            "clean mount should diagnose < 4 deg, got {clean_deg:.2} deg"
        );
    }
}
