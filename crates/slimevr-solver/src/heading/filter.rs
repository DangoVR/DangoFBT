use std::f64::consts::PI;

pub(super) const MAX_SLOTS: usize = 16;

const INIT_SIGMA_RAD: f64 = 12.0_f64.to_radians();
const MAX_SIGMA_RAD: f64 = 45.0_f64.to_radians();
const MIN_SIGMA_RAD: f64 = 0.25_f64.to_radians();
const REST_DRIFT_SIGMA_RAD_S: f64 = 0.01_f64.to_radians();
// Effective correlation time (100 s -> sqrt = 10.0 s^0.5) so systematic gyro bias
// keeps dynamic process variance large enough to track 0.3 deg/s ramp drift without lag.
const DRIFT_CORR_SQRT_S: f64 = 10.0;
const SCALE_FACTOR_SIGMA: f64 = 0.005;
pub(super) const CONTINUOUS_MAX_STEP_RAD: f64 = 0.50_f64.to_radians();
pub(super) const SPARSE_MAX_STEP_RAD: f64 = 3.0_f64.to_radians();
pub(super) const GUARD_MAX_STEP_RAD: f64 = 0.80_f64.to_radians();

/// Fixed-capacity (`MAX_SLOTS = 16`) 1-state recursive EKF / Joseph-form SPD heading filter.
#[derive(Debug, Clone)]
pub(super) struct HeadingFilter {
    pub(super) delta: [f64; MAX_SLOTS],
    pub(super) cov: [[f64; MAX_SLOTS]; MAX_SLOTS],
    active: [bool; MAX_SLOTS],
}

impl Default for HeadingFilter {
    fn default() -> Self {
        let mut filter = Self {
            delta: [0.0; MAX_SLOTS],
            cov: [[0.0; MAX_SLOTS]; MAX_SLOTS],
            active: [false; MAX_SLOTS],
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
        let mut max_raw_step = 0.0_f64;
        for i in 0..MAX_SLOTS {
            if self.active[i] {
                let ki = ph[i] / denom;
                k[i] = ki;
                max_raw_step = max_raw_step.max((ki * innov).abs());
            }
        }
        let (k_scale, r_eff) = if max_raw_step > max_step_rad {
            let gamma = max_step_rad / max_raw_step;
            let scaled_r = (denom / gamma - hph).max(r_eff);
            (gamma, scaled_r)
        } else {
            (1.0, r_eff)
        };
        for i in 0..MAX_SLOTS {
            if self.active[i] {
                k[i] *= k_scale;
                self.delta[i] = wrap_pi(self.delta[i] + k[i] * innov);
            }
        }

        // Joseph-form covariance update: P' = (I - K h^T) P (I - K h^T)^T + R_eff K K^T.
        // Compute M = (I - K h^T) P = P - K (P h)^T first, then P' = M - (M h) K^T + R_eff K K^T.
        let mut m = [[0.0_f64; MAX_SLOTS]; MAX_SLOTS];
        for i in 0..MAX_SLOTS {
            if !self.active[i] {
                continue;
            }
            let ki = k[i];
            for j in 0..MAX_SLOTS {
                if self.active[j] {
                    m[i][j] = self.cov[i][j] - ki * ph[j];
                }
            }
        }
        let mut mh = [0.0_f64; MAX_SLOTS];
        for i in 0..MAX_SLOTS {
            if !self.active[i] {
                continue;
            }
            let mut sum = 0.0_f64;
            for j in 0..MAX_SLOTS {
                if self.active[j] && h[j] != 0.0 {
                    sum += m[i][j] * h[j];
                }
            }
            mh[i] = sum;
        }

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
                let p_ij = 0.5 * ((m[i][j] - mh[i] * k[j]) + (m[j][i] - mh[j] * k[i]))
                    + r_eff * k[i] * k[j];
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
