use std::f64::consts::PI;

pub(super) const MAX_SLOTS: usize = 16;

const INIT_SIGMA_RAD: f64 = 8.0_f64.to_radians();
const MAX_SIGMA_RAD: f64 = 45.0_f64.to_radians();
const MIN_SIGMA_RAD: f64 = 0.25_f64.to_radians();
const REST_DRIFT_SIGMA_RAD_S: f64 = 0.01_f64.to_radians();
// Effective correlation time (36 s -> sqrt = 6.0 s^0.5) so systematic gyro bias
// tracks 0.3 deg/s ramp drift smoothly without overreacting to soft-tissue noise.
const DRIFT_CORR_SQRT_S: f64 = 6.0;
const SCALE_FACTOR_SIGMA: f64 = 0.005;
pub(super) const CONTINUOUS_MAX_STEP_RAD: f64 = 0.08_f64.to_radians();
pub(super) const SPARSE_MAX_STEP_RAD: f64 = 1.2_f64.to_radians();
// A relative joint error cannot identify which of two free sensors drifted.
const MAX_UNANCHORED_RAD: f64 = 5.0_f64.to_radians();

/// Fixed-capacity (`MAX_SLOTS = 16`) 1-state recursive EKF / Joseph-form SPD heading filter.
#[derive(Debug, Clone)]
pub(super) struct HeadingFilter {
    pub(super) delta: [f64; MAX_SLOTS],
    unanchored: [f64; MAX_SLOTS],
    pub(super) cov: [[f64; MAX_SLOTS]; MAX_SLOTS],
    active: [bool; MAX_SLOTS],
    pub(super) held: [bool; MAX_SLOTS],
}

impl Default for HeadingFilter {
    fn default() -> Self {
        let mut filter = Self {
            delta: [0.0; MAX_SLOTS],
            unanchored: [0.0; MAX_SLOTS],
            cov: [[0.0; MAX_SLOTS]; MAX_SLOTS],
            active: [false; MAX_SLOTS],
            held: [false; MAX_SLOTS],
        };
        for (i, row) in filter.cov.iter_mut().enumerate().take(MAX_SLOTS) {
            row[i] = INIT_SIGMA_RAD * INIT_SIGMA_RAD;
        }
        filter
    }
}

impl HeadingFilter {
    pub(super) fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub(super) fn ensure_slot(&mut self, slot: usize, reset_cov: bool) {
        if slot >= MAX_SLOTS {
            return;
        }
        if !self.active[slot] || reset_cov {
            self.active[slot] = true;
            self.delta[slot] = 0.0;
            self.unanchored[slot] = 0.0;
            for j in 0..MAX_SLOTS {
                self.cov[slot][j] = 0.0;
                self.cov[j][slot] = 0.0;
            }
            self.cov[slot][slot] = INIT_SIGMA_RAD * INIT_SIGMA_RAD;
        }
    }

    pub(super) fn clear_slot(&mut self, slot: usize) {
        if slot >= MAX_SLOTS {
            return;
        }
        self.active[slot] = false;
        self.delta[slot] = 0.0;
        for j in 0..MAX_SLOTS {
            self.cov[slot][j] = 0.0;
            self.cov[j][slot] = 0.0;
        }
        self.cov[slot][slot] = INIT_SIGMA_RAD * INIT_SIGMA_RAD;
    }

    pub(super) fn apply_rest_absorption(&mut self, slot: usize, d_delta_rad: f64) {
        if slot < MAX_SLOTS && self.active[slot] && d_delta_rad.is_finite() {
            self.delta[slot] = wrap_pi(self.delta[slot] + d_delta_rad);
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
        if slot >= MAX_SLOTS || !self.active[slot] || dt_s <= 0.0 {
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
        self.cov[slot][slot] = (self.cov[slot][slot] + q).min(max_var);
    }

    /// Scalar measurement update: residual `r ≈ h^T * d_delta` with innovation `y = -r`
    /// (`r + h^T * step = 0`), measurement variance `meas_var`, and Huber threshold `huber_c`.
    pub(super) fn update_scalar(
        &mut self,
        h: &[f64; MAX_SLOTS],
        residual: f64,
        meas_var: f64,
        huber_c: f64,
        max_step_rad: f64,
    ) -> bool {
        if !residual.is_finite() || !meas_var.is_finite() || meas_var <= 0.0 {
            return false;
        }

        let mut ph = [0.0_f64; MAX_SLOTS];
        let mut hph = 0.0_f64;
        for i in 0..MAX_SLOTS {
            if !self.active[i] {
                continue;
            }
            let mut sum = 0.0_f64;
            for j in 0..MAX_SLOTS {
                if self.active[j] && h[j] != 0.0 {
                    sum += self.cov[i][j] * h[j];
                }
            }
            ph[i] = sum;
            hph += h[i] * sum;
        }
        if hph <= 1e-18 || !hph.is_finite() {
            return false;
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
            return false;
        }

        let mut k = [0.0_f64; MAX_SLOTS];
        let innov = -residual;
        // A fixed reference has no state, so its joint observation has just one nonzero term.
        let relative = h.iter().filter(|&&v| v != 0.0).nth(1).is_some();
        let mut scale = 1.0_f64;
        for i in 0..MAX_SLOTS {
            if !self.active[i] || self.held[i] || h[i] == 0.0 {
                continue;
            }
            k[i] = ph[i] / denom;
            let step = k[i] * innov;
            let mut limit = max_step_rad;
            if relative {
                limit = limit.min(MAX_UNANCHORED_RAD - self.unanchored[i] * step.signum());
            }
            if step.abs() > limit {
                scale = scale.min(limit / step.abs());
            }
        }
        if scale <= 0.0 {
            return false;
        }
        let r_eff = denom / scale - hph;
        for (i, gain) in k.iter_mut().enumerate() {
            *gain *= scale;
            let step = *gain * innov;
            if relative {
                self.unanchored[i] += step;
            }
            self.delta[i] = wrap_pi(self.delta[i] + step);
        }

        // Joseph-form covariance update: P' = (I - K h^T) P (I - K h^T)^T + R_eff K K^T.
        let min_var = MIN_SIGMA_RAD * MIN_SIGMA_RAD;
        let max_var = MAX_SIGMA_RAD * MAX_SIGMA_RAD;
        for i in 0..MAX_SLOTS {
            if !self.active[i] {
                continue;
            }
            for j in i..MAX_SLOTS {
                if !self.active[j] {
                    continue;
                }
                let p_ij =
                    self.cov[i][j] - k[i] * ph[j] - ph[i] * k[j] + (hph + r_eff) * k[i] * k[j];
                let clamped = if i == j {
                    p_ij.clamp(min_var, max_var)
                } else {
                    p_ij
                };
                self.cov[i][j] = clamped;
                self.cov[j][i] = clamped;
            }
        }
        true
    }

    #[inline]
    pub(super) fn delta_rad(&self, slot: usize) -> f32 {
        if slot < MAX_SLOTS && self.active[slot] {
            self.delta[slot] as f32
        } else {
            0.0
        }
    }

    #[inline]
    pub(super) fn sigma_deg(&self, slot: usize) -> Option<f32> {
        (slot < MAX_SLOTS && self.active[slot])
            .then(|| (self.cov[slot][slot].max(0.0).sqrt().to_degrees()) as f32)
    }
}

#[test]
fn a_correlated_leg_cannot_pull_a_locked_foot() {
    let mut filter = HeadingFilter::default();
    filter.ensure_slot(0, true);
    filter.ensure_slot(1, true);
    let mut h = [0.0; MAX_SLOTS];
    h[0] = 1.0;
    h[1] = -1.0;
    filter.update_scalar(&h, 0.0, 0.01, 1.5, SPARSE_MAX_STEP_RAD);
    filter.held[1] = true;
    h[1] = 0.0;
    filter.update_scalar(&h, 0.1, 0.01, 1.5, SPARSE_MAX_STEP_RAD);
    assert!(filter.delta_rad(0) < -0.01);
    assert!(filter.delta_rad(1).abs() < 1e-6);
}

#[test]
fn an_unanchored_joint_cannot_accumulate_unbounded_yaw_or_consume_rest_correction() {
    let mut filter = HeadingFilter::default();
    filter.ensure_slot(0, true);
    filter.ensure_slot(1, true);
    filter.apply_rest_absorption(0, 14_f64.to_radians());
    let mut h = [0.0; MAX_SLOTS];
    h[0] = 1.0;
    h[1] = -1.0;
    for _ in 0..500 {
        filter.update_scalar(&h, -0.5, 0.01, 1.5, CONTINUOUS_MAX_STEP_RAD);
    }
    assert!((filter.delta_rad(0).to_degrees() - 19.0).abs() < 0.01);
    assert!((filter.delta_rad(1).to_degrees() + 5.0).abs() < 0.01);
    filter.update_scalar(&h, 0.5, 0.01, 1.5, CONTINUOUS_MAX_STEP_RAD);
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
