use dangofbt_domain::{BONE_COUNT, Bone, RawRotation};

use super::filter::HeadingFilter;
use super::{JointSensorAxes, Orientation};
use crate::TrackerCalibration;

const DT_50HZ_S: f64 = 0.02;
const MIN_KINEMATICS_DT_S: f64 = 0.005;
const MAX_KINEMATICS_DT_S: f64 = 0.10;
const MIN_CROSS_NORM: f64 = 0.25;
const MIN_REL_OMEGA_RAD_S: f64 = 0.50;
const ELBOW_MIN_REL_OMEGA_RAD_S: f64 = 0.85;
const ELBOW_MIN_FLEX_OMEGA_RAD_S: f64 = 0.45;
const MAX_OMEGA_JUMP_RAD_S: f64 = 15.0;
const SIGMA_OMEGA_RAD_S: f64 = 0.50;
const ANKLE_SIGMA_OMEGA_RAD_S: f64 = 0.65;
const ELBOW_SIGMA_OMEGA_RAD_S: f64 = 0.70;
const MIN_J_DELTA: f64 = 0.22;
const MIN_FISHER_ACC: f64 = 0.45;
const HUBER_C: f64 = 1.5;

const AXIS_BUF_CAP: usize = 120;
const AXIS_MIN_SAMPLES: usize = 75;
const AXIS_RETRY_SAMPLES: usize = 5;
const AXIS_MIN_REL_SPREAD_RAD: f64 = 25.0_f64.to_radians();
const AXIS_MAX_OFFSET_RAD: f64 = 25.0_f64.to_radians();
const KNEE_PARENT_MAX_HORIZ_AZ_RAD: f64 = 42.0_f64.to_radians();
const DIAG_MAX_OFFSET_RAD: f64 = 45.0_f64.to_radians();
const AXIS_MAX_MOVING_WINDOW_S: f64 = 45.0;
const AXIS_PRIOR_REG: f64 = 0.02;
const AXIS_MAX_FIT_CONDITION: f64 = 10_000.0;
const MIN_AXIS_OBSERVABILITY: f64 = 0.60;
const ANKLE_MIN_SUBTALAR_OBSERVABILITY: f64 = 0.18;
const AXIS_MAX_FIT_RMS: f64 = 0.18;
const RAW_RING_CAP: usize = 300;
const RAW_RING_MIN_REPLAY: usize = 10;
const VERIFY_MIN_SAMPLES: usize = 50;
const VERIFY_MAX_RMS: f64 = 0.28;

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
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
            Self::LeftElbow | Self::RightElbow => ELBOW_SIGMA_OMEGA_RAD_S,
            _ => SIGMA_OMEGA_RAD_S,
        }
    }

    const fn is_elbow(self) -> bool {
        matches!(self, Self::LeftElbow | Self::RightElbow)
    }

    const fn is_ankle(self) -> bool {
        matches!(self, Self::LeftAnkle | Self::RightAnkle)
    }

    const fn is_knee(self) -> bool {
        matches!(self, Self::LeftKnee | Self::RightKnee)
    }

    const fn elbow_sign_ref(self) -> [f64; 3] {
        // Bisector of forward (+X, palms-to-thighs Full Reset) and inward (∓Z, palms-forward T-pose),
        // keeping a smooth positive sign across the entire natural humeral flexion quadrant.
        const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
        match self {
            Self::RightElbow => [S, 0.0, S],
            _ => [S, 0.0, -S],
        }
    }
}

/// 2nd-order Butterworth low-pass filter (`fc = 5 Hz` at `fs = 50 Hz`), Direct Form II Transposed.
#[derive(Debug, Clone, Copy, Default, bincode::Encode, bincode::Decode)]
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

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct AxisSample {
    q1: [f64; 4],
    q2: [f64; 4],
    w1: [f64; 3],
    w2: [f64; 3],
}

impl AxisSample {
    fn align_child(&mut self, relative_yaw: f64) {
        if relative_yaw != 0.0 {
            // Rotate after differentiation so a filter update never becomes angular velocity.
            let (s, c) = (0.5 * relative_yaw).sin_cos();
            let yaw = [0.0, s, 0.0, c];
            self.q2 = mul_quat(yaw, self.q2);
            self.w2 = rotate_vec_q(yaw, self.w2);
        }
    }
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

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct RawPairSample {
    raw1: RawRotation,
    raw2: RawRotation,
    dt_s: f64,
}

impl Default for RawPairSample {
    fn default() -> Self {
        let id = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
        Self {
            raw1: id,
            raw2: id,
            dt_s: DT_50HZ_S,
        }
    }
}

pub(super) struct JointStepInput {
    pub q1_base: Orientation,
    pub q2_base: Orientation,
    pub raw1: RawRotation,
    pub raw2: RawRotation,
    pub cal1: TrackerCalibration,
    pub cal2: TrackerCalibration,
    pub persisted_j1: Option<[f32; 3]>,
    pub persisted_j2: Option<[f32; 3]>,
    pub parent_slot: Option<usize>,
    pub child_slot: Option<usize>,
    pub dt_s: f64,
    pub global_enabled: bool,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct JointTracker {
    kind: JointKind,
    /// Calibrated functional axes in each tracker's sensor PCB frame (`(A * H) * j_bone`).
    j1_sensor: Option<[f64; 3]>,
    j2_sensor: Option<[f64; 3]>,
    loaded_from_persisted: bool,
    verify_loaded: bool,
    verify_sum_sq: f64,
    verify_count: usize,
    stale_cleared_pending: bool,
    armed_after_mounting: bool,
    cal_failed_permanent: bool,
    use_nominal: bool,
    moving_time_s: f64,
    raw_ring: Box<[RawPairSample]>,
    raw_ring_len: usize,
    raw_ring_cursor: usize,
    prev_q1: Option<[f64; 4]>,
    prev_q2: Option<[f64; 4]>,
    q1_delay: [[f64; 4]; 2],
    q2_delay: [[f64; 4]; 2],
    delay_count: u8,
    lpf1: BiquadVec3,
    lpf2: BiquadVec3,
    tick_phase: u8,
    fisher_acc: f64,
    first_rel_q: Option<[f64; 4]>,
    max_rel_spread: f64,
    axis_buf: Box<[AxisSample]>,
    axis_len: usize,
    axis_cursor: usize,
    diag_parent_deg: Option<f32>,
    diag_child_deg: Option<f32>,
}

impl JointTracker {
    fn new(kind: JointKind) -> Self {
        Self {
            kind,
            j1_sensor: None,
            j2_sensor: None,
            loaded_from_persisted: false,
            verify_loaded: false,
            verify_sum_sq: 0.0,
            verify_count: 0,
            stale_cleared_pending: false,
            armed_after_mounting: false,
            cal_failed_permanent: false,
            use_nominal: false,
            moving_time_s: 0.0,
            raw_ring: vec![RawPairSample::default(); RAW_RING_CAP].into_boxed_slice(),
            raw_ring_len: 0,
            raw_ring_cursor: 0,
            prev_q1: None,
            prev_q2: None,
            q1_delay: [[0.0, 0.0, 0.0, 1.0]; 2],
            q2_delay: [[0.0, 0.0, 0.0, 1.0]; 2],
            delay_count: 0,
            lpf1: BiquadVec3::default(),
            lpf2: BiquadVec3::default(),
            tick_phase: 0,
            fisher_acc: 0.0,
            first_rel_q: None,
            max_rel_spread: 0.0,
            axis_buf: vec![AxisSample::default(); AXIS_BUF_CAP].into_boxed_slice(),
            axis_len: 0,
            axis_cursor: 0,
            diag_parent_deg: None,
            diag_child_deg: None,
        }
    }

    fn is_calibrated(&self) -> bool {
        self.j1_sensor.is_some() && self.j2_sensor.is_some()
    }

    fn reset_filter_edge(&mut self) {
        self.prev_q1 = None;
        self.prev_q2 = None;
        self.q1_delay = [[0.0, 0.0, 0.0, 1.0]; 2];
        self.q2_delay = [[0.0, 0.0, 0.0, 1.0]; 2];
        self.delay_count = 0;
        self.lpf1.reset();
        self.lpf2.reset();
        self.tick_phase = 0;
        self.fisher_acc = 0.0;
    }

    fn reset_phase1_window(&mut self) {
        self.cal_failed_permanent = false;
        self.use_nominal = false;
        self.moving_time_s = 0.0;
        self.first_rel_q = None;
        self.max_rel_spread = 0.0;
        self.axis_len = 0;
        self.axis_cursor = 0;
    }

    /// Resets transient derivative/filter state while preserving calibrated sensor-frame axes.
    fn reset_runtime(&mut self, clear_raw_ring: bool) {
        self.reset_filter_edge();
        if clear_raw_ring {
            self.raw_ring_len = 0;
            self.raw_ring_cursor = 0;
        }
        if !self.is_calibrated() {
            self.reset_phase1_window();
        }
    }

    fn on_full_reset(&mut self) {
        self.reset_runtime(true);
        if self.is_calibrated() && self.loaded_from_persisted {
            self.verify_loaded = true;
            self.verify_sum_sq = 0.0;
            self.verify_count = 0;
        }
    }

    /// Clears calibrated sensor-frame axes and restarts mounting calibration.
    fn reset_mounting(&mut self, clear_raw_ring: bool) {
        self.j1_sensor = None;
        self.j2_sensor = None;
        self.loaded_from_persisted = false;
        self.verify_loaded = false;
        self.verify_sum_sq = 0.0;
        self.verify_count = 0;
        self.stale_cleared_pending = false;
        self.armed_after_mounting = !clear_raw_ring;
        self.diag_parent_deg = None;
        self.diag_child_deg = None;
        self.reset_filter_edge();
        self.reset_phase1_window();
        if clear_raw_ring {
            self.raw_ring_len = 0;
            self.raw_ring_cursor = 0;
        }
    }

    fn record_raw_pair(&mut self, raw1: RawRotation, raw2: RawRotation, dt_s: f64) {
        if dt_s > MAX_KINEMATICS_DT_S {
            self.raw_ring_len = 0;
            self.raw_ring_cursor = 0;
        }
        self.raw_ring[self.raw_ring_cursor] = RawPairSample { raw1, raw2, dt_s };
        self.raw_ring_cursor = (self.raw_ring_cursor + 1) % RAW_RING_CAP;
        self.raw_ring_len = (self.raw_ring_len + 1).min(RAW_RING_CAP);
    }

    fn maybe_load_sensor_axes(
        &mut self,
        s1: Option<[f32; 3]>,
        s2: Option<[f32; 3]>,
        cal1: TrackerCalibration,
        cal2: TrackerCalibration,
    ) {
        if self.is_calibrated()
            || self.cal_failed_permanent
            || self.armed_after_mounting
            || self.stale_cleared_pending
        {
            return;
        }
        let (Some(v1), Some(v2)) = (s1, s2) else {
            return;
        };
        let a1 = v1.map(f64::from);
        let a2 = v2.map(f64::from);
        if !a1.iter().all(|v| v.is_finite())
            || !a2.iter().all(|v| v.is_finite())
            || norm3(a1) < 0.5
            || norm3(a2) < 0.5
        {
            return;
        }
        let (j1_s, j2_s) = (normalize3(a1), normalize3(a2));
        let (_, err1_deg) = parent_sensor_to_bone_and_err(self.kind, cal1, j1_s);
        let (_, err2_deg) = child_sensor_to_bone_and_err(self.kind, cal2, j2_s);
        self.j1_sensor = Some(j1_s);
        self.j2_sensor = Some(j2_s);
        self.loaded_from_persisted = true;
        self.verify_loaded = true;
        self.verify_sum_sq = 0.0;
        self.verify_count = 0;
        self.diag_parent_deg = Some(err1_deg);
        self.diag_child_deg = Some(err2_deg);
    }

    fn advance_kinematics(
        &mut self,
        q1_base: Orientation,
        q2_base: Orientation,
        dt_s: f64,
    ) -> Option<AxisSample> {
        let q1 = q1_base.xyzw().map(f64::from);
        let q2 = q2_base.xyzw().map(f64::from);

        let (Some(pq1), Some(pq2)) = (self.prev_q1, self.prev_q2) else {
            self.prev_q1 = Some(q1);
            self.prev_q2 = Some(q2);
            return None;
        };
        self.prev_q1 = Some(q1);
        self.prev_q2 = Some(q2);

        if !(MIN_KINEMATICS_DT_S..=MAX_KINEMATICS_DT_S).contains(&dt_s) {
            self.lpf1.reset();
            self.lpf2.reset();
            self.delay_count = 0;
            self.tick_phase = 0;
            return None;
        }

        let w1_raw = world_omega_from_quats(pq1, q1, dt_s);
        let w2_raw = world_omega_from_quats(pq2, q2, dt_s);
        if norm3(w1_raw) > MAX_OMEGA_JUMP_RAD_S || norm3(w2_raw) > MAX_OMEGA_JUMP_RAD_S {
            self.lpf1.reset();
            self.lpf2.reset();
            self.delay_count = 0;
            return None;
        }

        // Anti-aliasing order: compute angular rate and 5 Hz LPF on every tick first,
        // and pair against 2-tick delayed midpoint orientations to match the LPF lag.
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
            return None;
        }

        // Decimate to every 2nd tick so each sample is linearized once.
        self.tick_phase ^= 1;
        if self.tick_phase != 0 {
            return None;
        }
        Some(AxisSample {
            q1: q1_aligned,
            q2: q2_aligned,
            w1,
            w2,
        })
    }

    fn calibrate_from_raw_history(&mut self, cal1: TrackerCalibration, cal2: TrackerCalibration) {
        if !self.armed_after_mounting
            || self.is_calibrated()
            || self.raw_ring_len < RAW_RING_MIN_REPLAY
        {
            return;
        }
        self.reset_filter_edge();
        self.reset_phase1_window();
        let len = self.raw_ring_len;
        let start = if len == RAW_RING_CAP {
            self.raw_ring_cursor
        } else {
            0
        };
        let mut last_fit_cursor = None;
        for offset in 0..len {
            let sample = self.raw_ring[(start + offset) % RAW_RING_CAP];
            let q1_base = cal1.calibrated(sample.raw1, 0.0);
            let q2_base = cal2.calibrated(sample.raw2, 0.0);
            if let Some(pair) = self.advance_kinematics(q1_base, q2_base, sample.dt_s)
                && self.record_axis_sample(pair, sample.dt_s, cal1, cal2)
            {
                last_fit_cursor = Some(self.axis_cursor);
                if self.is_calibrated() || self.cal_failed_permanent {
                    break;
                }
            }
        }
        // A mounting replay can end between retries, including on a run of still samples.
        if self.axis_fit_ready() && last_fit_cursor != Some(self.axis_cursor) {
            self.try_calibrate_axes_4d(cal1, cal2);
        }
        self.reset_filter_edge();
        self.raw_ring_len = 0;
        self.raw_ring_cursor = 0;
    }

    fn step(&mut self, input: JointStepInput, filter: &mut HeadingFilter) {
        self.record_raw_pair(input.raw1, input.raw2, input.dt_s);
        self.maybe_load_sensor_axes(
            input.persisted_j1,
            input.persisted_j2,
            input.cal1,
            input.cal2,
        );

        let delta_p = input
            .parent_slot
            .map_or(0.0, |s| f64::from(filter.delta_rad(s)));
        let delta_c = input
            .child_slot
            .map_or(0.0, |s| f64::from(filter.delta_rad(s)));
        let d_delta = delta_c - delta_p;

        if !self.is_calibrated() && !self.use_nominal {
            if !self.cal_failed_permanent
                && (input.global_enabled || self.armed_after_mounting)
                && let Some(mut sample) =
                    self.advance_kinematics(input.q1_base, input.q2_base, input.dt_s)
            {
                sample.align_child(d_delta);
                self.record_axis_sample(sample, input.dt_s, input.cal1, input.cal2);
            }
            return;
        }

        if !input.global_enabled {
            return;
        }
        // Keep mounting observations above even when neither side can accept yaw updates.
        if input.parent_slot.is_none_or(|s| filter.is_held(s))
            && input.child_slot.is_none_or(|s| filter.is_held(s))
        {
            self.reset_filter_edge();
            return;
        }

        let (j1_bone, j2_bone) = if let (Some(j1_s), Some(j2_s)) = (self.j1_sensor, self.j2_sensor)
        {
            let (j1, err1) = parent_sensor_to_bone_and_err(self.kind, input.cal1, j1_s);
            let (j2, err2) = child_sensor_to_bone_and_err(self.kind, input.cal2, j2_s);
            self.diag_parent_deg = Some(err1);
            self.diag_child_deg = Some(err2);
            if !parent_axis_acceptable(self.kind, j1, err1)
                || err2 > AXIS_MAX_OFFSET_RAD.to_degrees() as f32
            {
                return;
            }
            (j1, j2)
        } else {
            self.kind.nominal_axes()
        };

        let Some(mut sample) = self.advance_kinematics(input.q1_base, input.q2_base, input.dt_s)
        else {
            return;
        };
        // Post-Full-Reset residual sanity check for persisted axes loaded from disk.
        if self.verify_loaded {
            sample.align_child(d_delta);
            let AxisSample { q1, q2, w1, w2 } = sample;
            let w_rel = sub3(w1, w2);
            let j2_w = rotate_vec_q(q2, j2_bone);
            // Require non-axial flexion excitation (`|w_rel x j2_w| >= 0.35`) so pure forearm
            // pronation or tibial twist (`w_rel || j2_w`, where `e == 0` for any `j1_bone`) cannot
            // falsely validate a corrupted persisted `j1_sensor`.
            let ortho_speed = norm3(cross3(w_rel, j2_w));
            if norm3(w_rel) >= 0.35
                && ortho_speed >= 0.35
                && let Some((e, _)) = eval_constraint_2dof(q1, q2, w1, w2, j1_bone, j2_bone, 0.0)
            {
                self.verify_sum_sq += e * e;
                self.verify_count += 1;
                if self.verify_count >= VERIFY_MIN_SAMPLES {
                    let rms = (self.verify_sum_sq / self.verify_count as f64).sqrt();
                    self.verify_loaded = false;
                    if !rms.is_finite() || rms > VERIFY_MAX_RMS {
                        self.j1_sensor = None;
                        self.j2_sensor = None;
                        self.loaded_from_persisted = false;
                        self.cal_failed_permanent = true;
                        self.stale_cleared_pending = true;
                        return;
                    }
                    self.loaded_from_persisted = false;
                }
            }
            return;
        }

        // Phase 2 evaluates the uncorrected sample at d_delta to estimate the yaw derivative.
        let (q1_aligned, q2_aligned, w1, w2) = (sample.q1, sample.q2, sample.w1, sample.w2);

        // Elbows require genuine active flexion/extension excitation rather than stationary
        // wrist/forearm pronation or desk micro-tremor, preventing soft-tissue biceps strap slip
        // from pulling forearm yaw while the arm is mostly at rest.
        if self.kind.is_elbow() {
            let w2_w = rotate_y(d_delta, w2);
            let w_rel = sub3(w1, w2_w);
            if norm3(w_rel) < ELBOW_MIN_REL_OMEGA_RAD_S {
                self.fisher_acc *= 0.985;
                return;
            }
            let j1_w = rotate_vec_q(q1_aligned, j1_bone);
            if dot3(w_rel, j1_w).abs() < ELBOW_MIN_FLEX_OMEGA_RAD_S {
                self.fisher_acc *= 0.985;
                return;
            }
        }

        let Some((res, j_delta)) =
            eval_constraint_2dof(q1_aligned, q2_aligned, w1, w2, j1_bone, j2_bone, d_delta)
        else {
            self.fisher_acc *= 0.985;
            return;
        };

        let sigma_omega = self.kind.sigma_omega_rad_s();
        let fisher_sample = (j_delta * j_delta) / (sigma_omega * sigma_omega);
        self.fisher_acc = 0.985 * self.fisher_acc + fisher_sample;

        if j_delta.abs() < MIN_J_DELTA || self.fisher_acc < MIN_FISHER_ACC {
            return;
        }

        filter.update_joint(
            self.kind,
            [input.parent_slot, input.child_slot],
            j_delta,
            res,
            sigma_omega * sigma_omega,
            HUBER_C,
        );
    }

    fn axis_fit_ready(&self) -> bool {
        self.axis_len >= AXIS_MIN_SAMPLES && self.max_rel_spread >= AXIS_MIN_REL_SPREAD_RAD
    }

    /// Returns whether this window was fitted, including unsuccessful attempts.
    fn record_axis_sample(
        &mut self,
        sample: AxisSample,
        dt_s: f64,
        cal1: TrackerCalibration,
        cal2: TrackerCalibration,
    ) -> bool {
        if norm3(sub3(sample.w1, sample.w2)) < 0.35 {
            return false;
        }
        let was_ready = self.axis_fit_ready();
        let AxisSample { q1, q2, .. } = sample;
        let rel_q = mul_quat([-q1[0], -q1[1], -q1[2], q1[3]], q2);
        let first_rel = *self.first_rel_q.get_or_insert(rel_q);
        self.max_rel_spread = self.max_rel_spread.max(quat_angle(first_rel, rel_q));
        // Only charge the Phase-1 moving-window budget once joint spread exceeds minor standing
        // fidgeting (`15°`), preventing 30 s of idle conversation/micro-pronation from permanently
        // disabling 2-DoF calibration before the user starts walking or bending limbs.
        if self.max_rel_spread >= 15.0_f64.to_radians() {
            self.moving_time_s += (dt_s * 2.0).min(0.20);
        }

        self.axis_buf[self.axis_cursor] = sample;
        self.axis_cursor = (self.axis_cursor + 1) % AXIS_BUF_CAP;
        self.axis_len = (self.axis_len + 1).min(AXIS_BUF_CAP);

        let expired = self.moving_time_s > AXIS_MAX_MOVING_WINDOW_S;
        let fit = self.axis_fit_ready()
            && (!was_ready || self.axis_cursor.is_multiple_of(AXIS_RETRY_SAMPLES) || expired);
        if fit {
            self.try_calibrate_axes_4d(cal1, cal2);
        }
        if expired && !self.is_calibrated() {
            self.cal_failed_permanent = true;
            self.armed_after_mounting = false;
        }
        fit
    }

    fn try_calibrate_axes_4d(&mut self, cal1: TrackerCalibration, cal2: TrackerCalibration) {
        let samples = &self.axis_buf[..self.axis_len];
        let (default_nom1, default_nom2) = self.kind.nominal_axes();
        let default_nom_rms = rms_residual(samples, default_nom1, default_nom2, 0.0);
        // For elbows, select the horizontal XZ humeral hinge seed matching the user's actual
        // Full Reset palm azimuth (palms-forward ∓Z, 45° neutral, or palms-to-thighs +X).
        // For ankles, seed across natural external tibial torsion (±22° in XZ) and Inman ~35°
        // inclined subtalar axes so natural human ankle anatomy converges accurately.
        let (seed1, seed2, nom_rms) = if self.kind.is_elbow() {
            let z = default_nom1[2];
            let s = std::f64::consts::FRAC_1_SQRT_2;
            let seeds = [
                default_nom1,
                [1.0, 0.0, 0.0],
                [s, 0.0, s * z],
                [-s, 0.0, s * z],
            ];
            let mut best_seed = default_nom1;
            let mut best_rms = default_nom_rms;
            for cand_seed in seeds.into_iter().skip(1) {
                let r = rms_residual(samples, cand_seed, default_nom2, 0.0);
                if r < best_rms {
                    best_rms = r;
                    best_seed = cand_seed;
                }
            }
            (best_seed, default_nom2, best_rms)
        } else if self.kind.is_ankle() {
            let (st, ct) = 22.0_f64.to_radians().sin_cos();
            let (ss, cs) = 35.0_f64.to_radians().sin_cos();
            let j1_seeds = [default_nom1, [ct, 0.0, -st], [ct, 0.0, st]];
            let j2_seeds = [default_nom2, [0.0, ss, cs], [0.0, -ss, cs]];
            let mut best_s1 = default_nom1;
            let mut best_s2 = default_nom2;
            let mut best_rms = default_nom_rms;
            for (i, cand1) in j1_seeds.into_iter().enumerate() {
                for (j, cand2) in j2_seeds.into_iter().enumerate() {
                    if i == 0 && j == 0 {
                        continue;
                    }
                    let r = rms_residual(samples, cand1, cand2, 0.0);
                    if r < best_rms {
                        best_rms = r;
                        best_s1 = cand1;
                        best_s2 = cand2;
                    }
                }
            }
            (best_s1, best_s2, best_rms)
        } else if self.kind.is_knee() {
            let (sk, ck) = 24.0_f64.to_radians().sin_cos();
            let seeds = [default_nom1, [ck, 0.0, -sk], [ck, 0.0, sk]];
            let mut best_s1 = default_nom1;
            let mut best_rms = default_nom_rms;
            for cand1 in seeds.into_iter().skip(1) {
                let r = rms_residual(samples, cand1, default_nom2, 0.0);
                if r < best_rms {
                    best_rms = r;
                    best_s1 = cand1;
                }
            }
            (best_s1, default_nom2, best_rms)
        } else {
            (default_nom1, default_nom2, default_nom_rms)
        };
        if !nom_rms.is_finite() {
            return;
        }
        let nom1 = seed1;
        let nom2 = seed2;

        let mut p1 = AxisChart::from_vec(nom1);
        let mut p2 = AxisChart::from_vec(nom2);

        // 4D damped Gauss-Newton with `delta = 0.0` fixed (eliminates gauge ambiguity with yaw
        // drift during normal planar walking/squatting) and mild prior toward nominal anatomy.
        for _ in 0..10 {
            p1.recenter_if_singular();
            p2.recenter_if_singular();
            let j1 = p1.to_vec();
            let j2 = p2.to_vec();
            let (dj1_t, dj1_p) = p1.partials();
            let (dj2_t, dj2_p) = p2.partials();
            let Some((mut jtj, mut jte)) = axis_normal_equations(samples, p1, p2) else {
                return;
            };

            // Gentle Tikhonov regularization toward nominal axes stabilizes the fit.
            let err1 = sub3(j1, nom1);
            let err2 = sub3(j2, nom2);
            jte[0] += AXIS_PRIOR_REG * dot3(err1, dj1_t);
            jte[1] += AXIS_PRIOR_REG * dot3(err1, dj1_p);
            jte[2] += AXIS_PRIOR_REG * dot3(err2, dj2_t);
            jte[3] += AXIS_PRIOR_REG * dot3(err2, dj2_p);
            for (i, row) in jtj.iter_mut().enumerate() {
                row[i] += AXIS_PRIOR_REG;
            }

            let Some(step) = solve_4x4(jtj, jte.map(|v| -v)) else {
                return;
            };
            p1.theta += step[0].clamp(-0.25, 0.25);
            p1.phi += step[1].clamp(-0.25, 0.25);
            p2.theta += step[2].clamp(-0.25, 0.25);
            p2.phi += step[3].clamp(-0.25, 0.25);

            if norm4(step) < 1e-4 {
                break;
            }
        }

        let sign_ref1 = if self.kind.is_elbow() {
            self.kind.elbow_sign_ref()
        } else {
            default_nom1
        };
        let cand1 = ensure_positive_sign(p1.to_vec(), sign_ref1);
        let cand2 = ensure_positive_sign(p2.to_vec(), default_nom2);
        let ankle_diag_max1 = DIAG_MAX_OFFSET_RAD + 35.0_f64.to_radians();
        let ankle_diag_max2 = DIAG_MAX_OFFSET_RAD + 48.0_f64.to_radians();
        let diag1 = if self.kind.is_elbow() {
            clamp_elbow_parent_tilt(cand1, DIAG_MAX_OFFSET_RAD)
        } else if self.kind.is_ankle() {
            clamp_axis_offset(cand1, default_nom1, ankle_diag_max1)
        } else if self.kind.is_knee() {
            clamp_axis_offset(
                cand1,
                default_nom1,
                DIAG_MAX_OFFSET_RAD + 15.0_f64.to_radians(),
            )
        } else {
            clamp_axis_offset(cand1, nom1, DIAG_MAX_OFFSET_RAD)
        };
        let diag2 = if self.kind.is_ankle() {
            clamp_axis_offset(cand2, default_nom2, ankle_diag_max2)
        } else {
            clamp_axis_offset(cand2, nom2, DIAG_MAX_OFFSET_RAD)
        };
        let diag_rms = rms_residual(samples, diag1, diag2, 0.0);
        if !diag_rms.is_finite() || diag_rms > AXIS_MAX_FIT_RMS {
            return;
        }

        let parent_err_deg = parent_bone_axis_err_deg(self.kind, diag1);
        let child_err_deg = child_bone_axis_err_deg(self.kind, diag2);
        let snap_nom_rms = if self.kind.is_knee() {
            default_nom_rms
        } else {
            nom_rms
        };

        let snap_nominal = snap_nom_rms < 0.05 && diag_rms > snap_nom_rms * 0.85;
        let (j1_bone, j2_bone) = if snap_nominal {
            let snap1 = if self.kind.is_knee() {
                default_nom1
            } else {
                nom1
            };
            (
                ensure_positive_sign(snap1, sign_ref1),
                ensure_positive_sign(nom2, default_nom2),
            )
        } else {
            let j1_bone = if self.kind.is_elbow() {
                clamp_elbow_parent_tilt(cand1, AXIS_MAX_OFFSET_RAD)
            } else if self.kind.is_ankle() {
                clamp_axis_offset(
                    cand1,
                    default_nom1,
                    AXIS_MAX_OFFSET_RAD + 35.0_f64.to_radians(),
                )
            } else if self.kind.is_knee() {
                clamp_axis_offset(cand1, default_nom1, KNEE_PARENT_MAX_HORIZ_AZ_RAD)
            } else {
                clamp_axis_offset(cand1, nom1, AXIS_MAX_OFFSET_RAD)
            };
            let j2_bone = if self.kind.is_ankle() {
                clamp_axis_offset(
                    cand2,
                    default_nom2,
                    AXIS_MAX_OFFSET_RAD + 48.0_f64.to_radians(),
                )
            } else {
                clamp_axis_offset(cand2, nom2, AXIS_MAX_OFFSET_RAD)
            };
            (j1_bone, j2_bone)
        };
        let acceptable = snap_nominal
            || (parent_axis_acceptable(self.kind, diag1, parent_err_deg)
                && child_err_deg <= AXIS_MAX_OFFSET_RAD.to_degrees() as f32);
        let (check1, check2) = if acceptable {
            (j1_bone, j2_bone)
        } else {
            (diag1, diag2)
        };
        let Some((information, _)) = axis_normal_equations(
            samples,
            AxisChart::from_vec(check1),
            AxisChart::from_vec(check2),
        ) else {
            return;
        };
        let min_obs2 = if self.kind.is_ankle() {
            ANKLE_MIN_SUBTALAR_OBSERVABILITY
        } else {
            MIN_AXIS_OBSERVABILITY
        };
        // Per-axis traces alone miss coupled null directions between the two axes.
        if information[0][0] + information[1][1] < MIN_AXIS_OBSERVABILITY
            || information[2][2] + information[3][3] < min_obs2
        {
            return;
        }
        if !axis_fit_observable(information) {
            // Coupled flexion can validate the nominal hinge for yaw without identifying
            // four mounting parameters. Never save that assumption as measured axes.
            self.use_nominal = default_nom_rms < 0.05 && !self.armed_after_mounting;
            return;
        }

        self.diag_parent_deg = Some(if snap_nominal {
            parent_bone_axis_err_deg(self.kind, j1_bone)
        } else {
            parent_err_deg
        });
        self.diag_child_deg = Some(if snap_nominal {
            child_bone_axis_err_deg(self.kind, j2_bone)
        } else {
            child_err_deg
        });
        self.armed_after_mounting = false;
        if acceptable {
            self.j1_sensor = Some(bone_to_sensor(cal1, j1_bone));
            self.j2_sensor = Some(bone_to_sensor(cal2, j2_bone));
            self.loaded_from_persisted = false;
            self.verify_loaded = false;
            self.stale_cleared_pending = false;
        } else {
            // Severely misaligned strap (> 25 deg): surface diagnostic warning, stay silent.
            self.cal_failed_permanent = true;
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
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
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
            j.reset_mounting(true);
        }
    }

    pub(super) fn reset_runtime_all(&mut self, clear_raw_ring: bool) {
        for j in &mut self.joints {
            j.reset_runtime(clear_raw_ring);
        }
    }

    pub(super) fn on_full_reset(&mut self) {
        for j in &mut self.joints {
            j.on_full_reset();
        }
    }

    pub(super) fn reset_bone_runtime(&mut self, bone: Bone, clear_raw_ring: bool) {
        for j in &mut self.joints {
            let (p, c) = j.kind.bones();
            if p == bone || c == bone {
                j.reset_runtime(clear_raw_ring);
            }
        }
    }

    pub(super) fn reset_bone_mounting(&mut self, bone: Bone, clear_raw_ring: bool) {
        for j in &mut self.joints {
            let (p, c) = j.kind.bones();
            if p == bone || c == bone {
                j.reset_mounting(clear_raw_ring);
            }
        }
    }

    pub(super) fn calibrate_from_raw_history(
        &mut self,
        cals: &[Option<TrackerCalibration>; BONE_COUNT],
    ) -> [JointSensorAxes; BONE_COUNT] {
        for j in &mut self.joints {
            let (p, c) = j.kind.bones();
            if let (Some(cal1), Some(cal2)) = (cals[p.index()], cals[c.index()]) {
                j.calibrate_from_raw_history(cal1, cal2);
            }
        }
        let mut out = [JointSensorAxes::default(); BONE_COUNT];
        for bone in Bone::ALL {
            out[bone.index()] = self.bone_sensor_axes(bone);
        }
        out
    }

    pub(super) fn step_joint(
        &mut self,
        kind: JointKind,
        input: Option<JointStepInput>,
        filter: &mut HeadingFilter,
    ) {
        let tracker = &mut self.joints[kind.index()];
        let Some(input) = input else {
            tracker.reset_filter_edge();
            tracker.raw_ring_len = 0;
            tracker.raw_ring_cursor = 0;
            return;
        };
        tracker.step(input, filter);
    }

    pub(super) fn bone_sensor_axes(&self, bone: Bone) -> JointSensorAxes {
        let mut axes = JointSensorAxes::default();
        for j in &self.joints {
            let (p, c) = j.kind.bones();
            if p == bone
                && let Some(v) = j.j1_sensor
            {
                axes.distal = Some(v.map(|x| x as f32));
            }
            if c == bone
                && let Some(v) = j.j2_sensor
            {
                axes.proximal = Some(v.map(|x| x as f32));
            }
        }
        axes
    }

    pub(super) fn take_stale_cleared_flags(&mut self) -> [(bool, bool); BONE_COUNT] {
        let mut flags = [(false, false); BONE_COUNT];
        for j in &mut self.joints {
            if j.stale_cleared_pending {
                j.stale_cleared_pending = false;
                let (p, c) = j.kind.bones();
                flags[p.index()].1 = true;
                flags[c.index()].0 = true;
            }
        }
        flags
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
        let (nom1, nom2) = kind.nominal_axes();
        (
            j.j1_sensor.unwrap_or(nom1),
            j.j2_sensor.unwrap_or(nom2),
            j.is_calibrated(),
        )
    }
}

fn bone_to_sensor(cal: TrackerCalibration, j_bone: [f64; 3]) -> [f64; 3] {
    let m = cal.bone_to_sensor_basis().xyzw().map(f64::from);
    normalize3(rotate_vec_q(m, j_bone))
}

fn sensor_to_bone(cal: TrackerCalibration, j_sensor: [f64; 3], nominal: [f64; 3]) -> [f64; 3] {
    let m = cal.bone_to_sensor_basis().xyzw().map(f64::from);
    let m_inv = [-m[0], -m[1], -m[2], m[3]];
    ensure_positive_sign(normalize3(rotate_vec_q(m_inv, j_sensor)), nominal)
}

fn parent_axis_acceptable(kind: JointKind, j1_bone: [f64; 3], err1_deg: f32) -> bool {
    let max_offset_deg = AXIS_MAX_OFFSET_RAD.to_degrees() as f32;
    if kind.is_knee() {
        // Anterolateral thigh straps sit up to ~42° in horizontal XZ while keeping frontal tilt
        // within 25°; accept and calibrate `j1_sensor` while still surfacing `err1_deg` in UI.
        let v = normalize3(j1_bone);
        let tilt_rad = v[1].clamp(-1.0, 1.0).abs().asin();
        let horiz = v[0].hypot(v[2]);
        let az_rad = if horiz > 1e-9 {
            v[2].abs().atan2(v[0])
        } else {
            0.0
        };
        tilt_rad <= AXIS_MAX_OFFSET_RAD && az_rad <= KNEE_PARENT_MAX_HORIZ_AZ_RAD
    } else {
        err1_deg <= max_offset_deg
    }
}

fn parent_bone_axis_err_deg(kind: JointKind, j1_bone: [f64; 3]) -> f32 {
    if kind.is_elbow() {
        let v = normalize3(j1_bone);
        v[1].clamp(-1.0, 1.0).abs().asin().to_degrees() as f32
    } else if kind.is_ankle() {
        // Human bimalleolar talocrural hinge naturally exhibits up to ~35° external tibial torsion
        // in horizontal XZ and ~12° frontal malleolar slope; report only excess deviation beyond
        // normal anatomy so properly side-mounted shins never show false 22°–33° warnings.
        let v = normalize3(j1_bone);
        let tilt = v[1].clamp(-1.0, 1.0).abs().asin();
        let excess_tilt = (tilt - 12.0_f64.to_radians()).max(0.0);
        let horiz = v[0].hypot(v[2]);
        let az = if horiz > 1e-9 {
            v[2].abs().atan2(v[0])
        } else {
            0.0
        };
        let excess_az = (az - 35.0_f64.to_radians()).max(0.0);
        excess_tilt.hypot(excess_az).to_degrees() as f32
    } else {
        let (nom1, _) = kind.nominal_axes();
        axis_angle_deg(j1_bone, nom1)
    }
}

fn child_bone_axis_err_deg(kind: JointKind, j2_bone: [f64; 3]) -> f32 {
    if kind.is_ankle() {
        // Human Henke subtalar axis is inclined ~42° upward in the sagittal YZ plane and ~16°–22°
        // medially; report only excess deviation outside that anatomical cone.
        let v = normalize3(j2_bone);
        let lat = v[0].clamp(-1.0, 1.0).abs().asin();
        let excess_lat = (lat - 22.0_f64.to_radians()).max(0.0);
        let yz = v[1].hypot(v[2]);
        let pitch = if yz > 1e-9 {
            v[1].abs().atan2(v[2])
        } else {
            0.0
        };
        let excess_pitch = (pitch - 48.0_f64.to_radians()).max(0.0);
        excess_lat.hypot(excess_pitch).to_degrees() as f32
    } else {
        let (_, nom2) = kind.nominal_axes();
        axis_angle_deg(j2_bone, nom2)
    }
}

fn child_sensor_to_bone_and_err(
    kind: JointKind,
    cal2: TrackerCalibration,
    j2_sensor: [f64; 3],
) -> ([f64; 3], f32) {
    let (_, nom2) = kind.nominal_axes();
    let j2_bone = sensor_to_bone(cal2, j2_sensor, nom2);
    let err_deg = child_bone_axis_err_deg(kind, j2_bone);
    (j2_bone, err_deg)
}

fn parent_sensor_to_bone_and_err(
    kind: JointKind,
    cal1: TrackerCalibration,
    j1_sensor: [f64; 3],
) -> ([f64; 3], f32) {
    let sign_ref = if kind.is_elbow() {
        kind.elbow_sign_ref()
    } else {
        kind.nominal_axes().0
    };
    let j1_bone = sensor_to_bone(cal1, j1_sensor, sign_ref);
    let err_deg = parent_bone_axis_err_deg(kind, j1_bone);
    (j1_bone, err_deg)
}

fn clamp_elbow_parent_tilt(v: [f64; 3], max_tilt_rad: f64) -> [f64; 3] {
    let v = normalize3(v);
    let max_y = max_tilt_rad.sin();
    if v[1].abs() <= max_y {
        return v;
    }
    let y = v[1].signum() * max_y;
    let xz_len = (v[0] * v[0] + v[2] * v[2]).sqrt();
    let target_xz = (1.0 - y * y).max(0.0).sqrt();
    if xz_len > 1e-9 {
        let s = target_xz / xz_len;
        normalize3([v[0] * s, y, v[2] * s])
    } else {
        normalize3([target_xz, y, 0.0])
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

fn axis_normal_equations(
    samples: &[AxisSample],
    p1: AxisChart,
    p2: AxisChart,
) -> Option<([[f64; 4]; 4], [f64; 4])> {
    let j1 = p1.to_vec();
    let j2 = p2.to_vec();
    let (dj1_t, dj1_p) = p1.partials();
    let (dj2_t, dj2_p) = p2.partials();
    let mut jtj = [[0.0; 4]; 4];
    let mut jte = [0.0; 4];
    let mut valid_rows = 0;
    for s in samples {
        let Some((e, _)) = eval_constraint_2dof(s.q1, s.q2, s.w1, s.w2, j1, j2, 0.0) else {
            continue;
        };
        let [Some(r0), Some(r1), Some(r2), Some(r3)] = [
            eval_axis_deriv(s, j1, j2, 0.0, true, dj1_t),
            eval_axis_deriv(s, j1, j2, 0.0, true, dj1_p),
            eval_axis_deriv(s, j1, j2, 0.0, false, dj2_t),
            eval_axis_deriv(s, j1, j2, 0.0, false, dj2_p),
        ] else {
            continue;
        };
        let row = [r0, r1, r2, r3];
        valid_rows += 1;
        for r in 0..4 {
            jte[r] += row[r] * e;
            for c in r..4 {
                jtj[r][c] += row[r] * row[c];
            }
        }
    }
    if valid_rows < AXIS_MIN_SAMPLES / 2 {
        return None;
    }
    for r in 0..4 {
        for c in 0..r {
            jtj[r][c] = jtj[c][r];
        }
    }
    Some((jtj, jte))
}

fn axis_fit_observable(information: [[f64; 4]; 4]) -> bool {
    let matrix_norm = information
        .iter()
        .map(|row| row.iter().map(|v| v.abs()).sum::<f64>())
        .fold(0.0_f64, f64::max);
    let mut inverse_norm = 0.0_f64;
    for col in 0..4 {
        let mut unit = [0.0; 4];
        unit[col] = 1.0;
        let Some(inverse_col) = solve_4x4(information, unit) else {
            return false;
        };
        inverse_norm = inverse_norm.max(inverse_col.iter().map(|v| v.abs()).sum());
    }
    // The weakest data direction must outweigh the prior, before regularization masks its rank.
    matrix_norm * inverse_norm <= AXIS_MAX_FIT_CONDITION && inverse_norm * AXIS_PRIOR_REG <= 1.0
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

fn solve_4x4(mut a: [[f64; 4]; 4], mut b: [f64; 4]) -> Option<[f64; 4]> {
    for col in 0..4 {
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
        for r in (col + 1)..4 {
            let factor = a[r][col] * inv;
            for c in col..4 {
                a[r][c] -= factor * a[col][c];
            }
            b[r] -= factor * b[col];
        }
    }
    let mut x = [0.0_f64; 4];
    for r in (0..4).rev() {
        let mut sum = b[r];
        for c in (r + 1)..4 {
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

fn norm4(a: [f64; 4]) -> f64 {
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

    use dangofbt_domain::{Rotation, WorldSpace};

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

    fn step_input(q1: Basis, q2: Basis) -> JointStepInput {
        let q1_o: Orientation = q1.into_space();
        let q2_o: Orientation = q2.into_space();
        JointStepInput {
            q1_base: q1_o,
            q2_base: q2_o,
            raw1: RawRotation::from_wire_xyzw(q1_o.xyzw()),
            raw2: RawRotation::from_wire_xyzw(q2_o.xyzw()),
            cal1: TrackerCalibration::default(),
            cal2: TrackerCalibration::default(),
            persisted_j1: None,
            persisted_j2: None,
            parent_slot: Some(0),
            child_slot: Some(1),
            dt_s: 0.02,
            global_enabled: true,
        }
    }

    fn axis_samples(independent_twist: f64, mount_offset: f64) -> [AxisSample; AXIS_BUF_CAP] {
        std::array::from_fn(|i| {
            let t = i as f64 * 0.04;
            let flex = 0.7 * (1.7 * t).sin();
            let flex_rate = 0.7 * 1.7 * (1.7 * t).cos();
            let twist = flex + independent_twist * 0.4 * (2.6 * t + 0.5).sin();
            let twist_rate = flex_rate + independent_twist * 0.4 * 2.6 * (2.6 * t + 0.5).cos();
            let (sf, cf) = (0.5 * flex).sin_cos();
            let (st, ct) = (0.5 * twist).sin_cos();
            let (sm, cm) = (0.5 * mount_offset).sin_cos();
            AxisSample {
                q1: [0.0, sm, 0.0, cm],
                q2: mul_quat([sf, 0.0, 0.0, cf], [0.0, st, 0.0, ct]),
                w1: [0.0; 3],
                w2: [flex_rate, twist_rate * flex.cos(), twist_rate * flex.sin()],
            }
        })
    }

    #[test]
    fn coupled_axis_motion_never_saves_prior_only_axes() {
        for (mount_deg, independent_twist) in [(0.0_f64, 0.0), (18.0, 0.0), (18.0, 0.0001)] {
            let mount_offset = mount_deg.to_radians();
            let samples = axis_samples(independent_twist, mount_offset);
            let (information, _) = axis_normal_equations(
                &samples,
                AxisChart::from_vec(rotate_y(-mount_offset, [1.0, 0.0, 0.0])),
                AxisChart::from_vec([0.0, 1.0, 0.0]),
            )
            .expect("coupled motion supplies enough valid kinematic rows");
            assert!(
                information[0][0] + information[1][1] > MIN_AXIS_OBSERVABILITY
                    && information[2][2] + information[3][3] > MIN_AXIS_OBSERVABILITY,
                "coupled motion must excite both per-axis traces"
            );

            let mut mgr = Joint2DofManager::default();
            let joint = &mut mgr.joints[JointKind::LeftKnee.index()];
            joint.axis_buf.copy_from_slice(&samples);
            joint.axis_len = samples.len();
            joint.try_calibrate_axes_4d(
                TrackerCalibration::default(),
                TrackerCalibration::default(),
            );

            assert!(
                !mgr.joint_axes(JointKind::LeftKnee).2,
                "coupled motion cannot identify four independent axis parameters"
            );
            assert!(
                mgr.bone_sensor_axes(Bone::LeftUpperLeg).is_empty()
                    && mgr.bone_sensor_axes(Bone::LeftLowerLeg).is_empty(),
                "unobserved axes must not reach persistence"
            );
        }
    }

    #[test]
    fn unobservable_motion_retries_on_new_evidence_and_at_window_end() {
        let mut joint = JointTracker::new(JointKind::LeftKnee);
        joint.reset_mounting(false);
        let cal = TrackerCalibration::default();
        let coupled = axis_samples(0.0, 0.0);
        for _ in 0..AXIS_MIN_SAMPLES {
            assert!(!joint.record_axis_sample(coupled[0], DT_50HZ_S, cal, cal));
        }
        // Spread first becomes sufficient between scheduled retries.
        assert!(joint.record_axis_sample(coupled[10], DT_50HZ_S, cal, cal));
        let mut retries = 0;
        for _ in 0..AXIS_BUF_CAP {
            if joint.record_axis_sample(coupled[10], DT_50HZ_S, cal, cal) {
                retries += 1;
            }
        }
        assert_eq!(retries, AXIS_BUF_CAP / AXIS_RETRY_SAMPLES);
        assert!(!joint.is_calibrated());
        joint.moving_time_s = AXIS_MAX_MOVING_WINDOW_S;
        assert!(joint.record_axis_sample(coupled[10], DT_50HZ_S, cal, cal));
        assert!(joint.cal_failed_permanent);
    }

    #[test]
    fn independent_flexion_and_twist_save_observed_personalized_axes() {
        let mount_offset = 18.0_f64.to_radians();
        let samples = axis_samples(1.0, mount_offset);
        let mut mgr = Joint2DofManager::default();
        let joint = &mut mgr.joints[JointKind::LeftKnee.index()];
        joint.axis_buf.copy_from_slice(&samples);
        joint.axis_len = samples.len();
        joint.try_calibrate_axes_4d(TrackerCalibration::default(), TrackerCalibration::default());

        let (j1, j2, calibrated) = mgr.joint_axes(JointKind::LeftKnee);
        assert!(
            calibrated,
            "independent flexion and twist must identify both axes"
        );
        assert!(
            axis_angle_deg(j1, rotate_y(-mount_offset, [1.0, 0.0, 0.0])) < 2.0
                && axis_angle_deg(j2, [0.0, 1.0, 0.0]) < 2.0,
            "personalized axes should recover the 18 degree strap offset: {j1:?}, {j2:?}"
        );
        assert!(
            mgr.bone_sensor_axes(Bone::LeftUpperLeg).distal.is_some()
                && mgr.bone_sensor_axes(Bone::LeftLowerLeg).proximal.is_some(),
            "observed axes must remain available for persistence"
        );
    }

    #[test]
    fn trusted_nominal_axes_recover_heading_from_flexion_without_axis_refitting() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(1, true);
        let drift = 16.0_f32.to_radians();
        for tick in 0..1_200 {
            let t = tick as f32 * 0.02;
            let q_thigh = rot_x(0.25 * (1.1 * t).sin());
            let q_shin_true = q_thigh * rot_x(-0.8 + 0.5 * (2.1 * t).sin());
            let q_shin = if tick < 200 {
                q_shin_true
            } else {
                rot_y(drift) * q_shin_true
            };
            let mut input = step_input(q_thigh, q_shin);
            input.parent_slot = None;
            input.persisted_j1 = Some([1.0, 0.0, 0.0]);
            input.persisted_j2 = Some([0.0, 1.0, 0.0]);
            filter.predict_slot(1, 0.02, false, 0.20_f64.to_radians(), 0.01);
            mgr.step_joint(JointKind::LeftKnee, Some(input), &mut filter);
        }
        assert!(
            mgr.joint_axes(JointKind::LeftKnee).2,
            "trusted nominal axes must not require a new four-parameter fit"
        );
        let residual_deg = (filter.delta_rad(1) + drift).to_degrees().abs();
        assert!(
            residual_deg < 3.0,
            "trusted nominal axes should recover 16 degree shin drift from flexion: {residual_deg:.2}"
        );
    }

    #[test]
    fn ankle_2dof_recovers_drifted_foot_and_tolerates_clean_inversion() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(1, true);
        let drift = 16.0_f32.to_radians();

        // Phase 1 (0..4 s): clean post-reset motion calibrates ankle axes at delta = 0.
        // Phase 2 (4..24 s): inject 16 deg foot drift and verify Factor B recovers it.
        for tick in 0..1_200 {
            let t = tick as f32 * 0.02;
            let q_shin = rot_x(0.45 * (TAU * 0.45 * t).sin());
            let plantar = 0.48 * (TAU * 0.65 * t).sin();
            let invert = 0.28 * (TAU * 0.4 * t + 0.6).sin();
            // Anatomical 2-DoF ankle: talocrural pitch (X) followed by subtalar roll (Z).
            let q_foot_true = q_shin * rot_x(plantar) * rot_z(invert);
            let q_foot = if tick < 200 {
                q_foot_true
            } else {
                rot_y(drift) * q_foot_true
            };
            let mut input = step_input(q_shin, q_foot);
            input.parent_slot = None;
            mgr.step_joint(JointKind::LeftAnkle, Some(input), &mut filter);
        }

        let err_deg = (filter.delta_rad(1) + drift).to_degrees().abs();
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
                Some(step_input(q_shin, q_foot)),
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
    fn laidig_4d_diagnoses_mounting_mismatch_without_false_yaw_pull() {
        let mut bad_mgr = Joint2DofManager::default();
        let mut bad_filter = HeadingFilter::default();
        bad_filter.ensure_slot(0, true);
        bad_filter.ensure_slot(1, true);
        let mount_offset = 18.0_f32.to_radians();

        let mut clean_mgr = Joint2DofManager::default();
        let mut clean_filter = HeadingFilter::default();
        clean_filter.ensure_slot(0, true);
        clean_filter.ensure_slot(1, true);

        let mut drifted_mgr = Joint2DofManager::default();
        let mut drifted_filter = HeadingFilter::default();
        let parent_drift = -9.0_f32.to_radians();
        let child_drift = 15.0_f32.to_radians();
        for (slot, drift) in [(0, parent_drift), (1, child_drift)] {
            drifted_filter.ensure_slot(slot, true);
            drifted_filter.apply_rest_absorption(slot, -f64::from(drift));
        }

        for tick in 0..500 {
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
                Some(step_input(q_thigh_misaligned, q_shin_true)),
                &mut bad_filter,
            );
            clean_mgr.step_joint(
                JointKind::LeftKnee,
                Some(step_input(q_thigh_true, q_shin_true)),
                &mut clean_filter,
            );
            drifted_mgr.step_joint(
                JointKind::LeftKnee,
                Some(step_input(
                    rot_y(parent_drift) * q_thigh_misaligned,
                    rot_y(child_drift) * q_shin_true,
                )),
                &mut drifted_filter,
            );
        }

        let (parent, child, calibrated) = drifted_mgr.joint_axes(JointKind::LeftKnee);
        let (expected_parent, expected_child, _) = bad_mgr.joint_axes(JointKind::LeftKnee);
        assert!(calibrated);
        assert!(axis_angle_deg(parent, expected_parent) < 1.0);
        assert!(axis_angle_deg(child, expected_child) < 1.0);

        let bad_deg = bad_mgr
            .bone_mounting_mismatch_deg(Bone::LeftUpperLeg)
            .expect("misaligned thigh should complete 4D diagnosis");
        assert!(
            (14.0..=22.0).contains(&bad_deg),
            "expected ~18 deg mounting mismatch, got {bad_deg:.2} deg"
        );
        let false_pull_deg = (bad_filter.delta_rad(1) - bad_filter.delta_rad(0))
            .to_degrees()
            .abs();
        assert!(
            false_pull_deg < 1.5,
            "18 deg misaligned strap with 0 drift must not pull yaw, got {false_pull_deg:.2} deg"
        );
        let clean_deg = clean_mgr
            .bone_mounting_mismatch_deg(Bone::LeftUpperLeg)
            .expect("clean thigh should complete 4D diagnosis");
        assert!(
            clean_deg < 4.0,
            "clean mount should diagnose < 4 deg, got {clean_deg:.2} deg"
        );
    }

    #[test]
    fn sensor_frame_axes_survive_yaw_and_full_reset_with_attitude_change() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(1, true);
        let mount_offset = 18.0_f32.to_radians();
        let cal1_init = TrackerCalibration {
            heading_alignment: rot_y(0.45),
            attitude_alignment: rot_x(0.12) * rot_z(-0.08),
            heading_correction: rot_y(-0.30),
            reliable_reference: false,
        };
        let cal2_init = TrackerCalibration {
            heading_alignment: rot_y(-0.25),
            attitude_alignment: rot_x(-0.09) * rot_z(0.06),
            heading_correction: rot_y(0.20),
            reliable_reference: false,
        };
        let inv_raw = |cal: TrackerCalibration, q_bone: Basis| -> RawRotation {
            let m = cal.bone_to_sensor_basis();
            let raw =
                cal.heading_correction.inverse() * cal.heading_alignment * q_bone * m.inverse();
            RawRotation::from_wire_xyzw(raw.xyzw())
        };

        // Phase 1: Calibrate on misaligned thigh strap at delta = 0.
        for tick in 0..250 {
            let t = tick as f32 * 0.02;
            let q_thigh_true =
                rot_y(0.35 * (TAU * 0.22 * t).cos()) * rot_x(0.50 * (TAU * 0.35 * t).sin());
            let flex = -0.90 * (0.5 - 0.5 * (TAU * 0.55 * t).cos());
            let ie = 0.18 * (TAU * 0.75 * t).sin();
            let q_shin_true = q_thigh_true * rot_x(flex) * rot_y(ie);
            let q_thigh_bone = q_thigh_true * rot_y(mount_offset);
            let raw1 = inv_raw(cal1_init, q_thigh_bone);
            let raw2 = inv_raw(cal2_init, q_shin_true);
            mgr.step_joint(
                JointKind::LeftKnee,
                Some(JointStepInput {
                    q1_base: cal1_init.calibrated(raw1, 0.0),
                    q2_base: cal2_init.calibrated(raw2, 0.0),
                    raw1,
                    raw2,
                    cal1: cal1_init,
                    cal2: cal2_init,
                    persisted_j1: None,
                    persisted_j2: None,
                    parent_slot: None,
                    child_slot: Some(1),
                    dt_s: 0.02,
                    global_enabled: true,
                }),
                &mut filter,
            );
        }
        assert!(mgr.joint_axes(JointKind::LeftKnee).2);

        // Apply Yaw Reset (+73 deg) + Full Reset attitude change (+10 deg pitch/roll) without
        // moving the physical strap. Sensor-frame axes must remain calibrated and track 14 deg drift.
        mgr.on_full_reset();
        filter.reset_all();
        filter.ensure_slot(1, true);
        assert!(mgr.joint_axes(JointKind::LeftKnee).2);

        let cal1_after = TrackerCalibration {
            heading_alignment: cal1_init.heading_alignment,
            attitude_alignment: cal1_init.attitude_alignment * rot_x(10.0_f32.to_radians()),
            heading_correction: rot_y(73.0_f32.to_radians()) * cal1_init.heading_correction,
            reliable_reference: false,
        };
        let cal2_after = TrackerCalibration {
            heading_alignment: cal2_init.heading_alignment,
            attitude_alignment: cal2_init.attitude_alignment * rot_z(-8.0_f32.to_radians()),
            heading_correction: rot_y(73.0_f32.to_radians()) * cal2_init.heading_correction,
            reliable_reference: false,
        };
        let drift = 14.0_f32.to_radians();
        for tick in 0..900 {
            let t = tick as f32 * 0.02;
            let q_thigh_true =
                rot_y(0.35 * (TAU * 0.22 * t).cos()) * rot_x(0.50 * (TAU * 0.35 * t).sin());
            let flex = -0.90 * (0.5 - 0.5 * (TAU * 0.55 * t).cos());
            let ie = 0.18 * (TAU * 0.75 * t).sin();
            let q_shin_true = q_thigh_true * rot_x(flex) * rot_y(ie);
            let q_thigh_bone = q_thigh_true * rot_y(mount_offset);
            let raw1 = inv_raw(cal1_init, q_thigh_bone);
            let raw2 = inv_raw(cal2_init, rot_y(drift) * q_shin_true);
            mgr.step_joint(
                JointKind::LeftKnee,
                Some(JointStepInput {
                    q1_base: cal1_after.calibrated(raw1, 0.0),
                    q2_base: cal2_after.calibrated(raw2, 0.0),
                    raw1,
                    raw2,
                    cal1: cal1_after,
                    cal2: cal2_after,
                    persisted_j1: None,
                    persisted_j2: None,
                    parent_slot: None,
                    child_slot: Some(1),
                    dt_s: 0.02,
                    global_enabled: true,
                }),
                &mut filter,
            );
        }
        let err_deg = (filter.delta_rad(1) + drift).to_degrees().abs();
        assert!(
            err_deg < 3.5,
            "sensor-frame axes should recover 14 deg drift after Full+Yaw reset, residual={err_deg:.2} deg"
        );
    }

    #[test]
    fn raw_history_replay_calibrates_joint_axes_when_continuous_calibration_disabled() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        let mount_offset = 16.0_f32.to_radians();
        let cal_solved = TrackerCalibration::default();

        // Record 5 s of flexion while Continuous Calibration is OFF (global_enabled = false).
        for tick in 0..250 {
            let t = tick as f32 * 0.02;
            let q_thigh_true =
                rot_y(0.35 * (TAU * 0.22 * t).cos()) * rot_x(0.50 * (TAU * 0.35 * t).sin());
            let flex = -0.90 * (0.5 - 0.5 * (TAU * 0.55 * t).cos());
            let ie = 0.18 * (TAU * 0.75 * t).sin();
            let q_shin_true = q_thigh_true * rot_x(flex) * rot_y(ie);
            let q_thigh_mis = q_thigh_true * rot_y(mount_offset);
            let mut input = step_input(q_thigh_mis, q_shin_true);
            input.global_enabled = false;
            input.parent_slot = None;
            input.child_slot = None;
            mgr.step_joint(JointKind::LeftKnee, Some(input), &mut filter);
        }
        assert!(!mgr.joint_axes(JointKind::LeftKnee).2);

        // Mounting completes -> preserve raw_ring and replay with newly solved calibration.
        mgr.reset_bone_mounting(Bone::LeftUpperLeg, false);
        let mut cals = [None; BONE_COUNT];
        cals[Bone::LeftUpperLeg.index()] = Some(cal_solved);
        cals[Bone::LeftLowerLeg.index()] = Some(cal_solved);
        let axes = mgr.calibrate_from_raw_history(&cals);
        assert!(mgr.joint_axes(JointKind::LeftKnee).2);
        assert!(axes[Bone::LeftUpperLeg.index()].distal.is_some());
        assert!(axes[Bone::LeftLowerLeg.index()].proximal.is_some());
    }

    #[test]
    fn stale_persisted_axes_are_rejected_without_false_pull() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(0, true);
        filter.ensure_slot(1, true);

        // Persisted axis from an old +20 deg strap, now user re-strapped at -20 deg (40 deg mismatch).
        let old_j1 = {
            let (s, c) = (-20.0_f32.to_radians()).sin_cos();
            [c, 0.0, -s]
        };
        let old_j2 = [0.0, 1.0, 0.0];
        let new_mount_offset = (-20.0_f32).to_radians();

        for tick in 0..300 {
            let t = tick as f32 * 0.02;
            let q_thigh_true =
                rot_y(0.35 * (TAU * 0.22 * t).cos()) * rot_x(0.55 * (TAU * 0.35 * t).sin());
            let flex = -0.95 * (0.5 - 0.5 * (TAU * 0.55 * t).cos());
            let ie = 0.22 * (TAU * 0.8 * t).sin();
            let q_shin_true = q_thigh_true * rot_x(flex) * rot_y(ie);
            let q_thigh_new = q_thigh_true * rot_y(new_mount_offset);
            let mut input = step_input(q_thigh_new, q_shin_true);
            input.persisted_j1 = Some(old_j1);
            input.persisted_j2 = Some(old_j2);
            mgr.step_joint(JointKind::LeftKnee, Some(input), &mut filter);
        }

        let flags = mgr.take_stale_cleared_flags();
        assert!(
            flags[Bone::LeftUpperLeg.index()].1 && flags[Bone::LeftLowerLeg.index()].0,
            "stale persisted axes must be flagged for removal"
        );
        assert!(!mgr.joint_axes(JointKind::LeftKnee).2);
        let pull_deg = (filter.delta_rad(1) - filter.delta_rad(0))
            .to_degrees()
            .abs();
        assert!(
            pull_deg < 0.05,
            "stale persisted axes must never pull yaw before verification, got {pull_deg:.3} deg"
        );
    }

    #[test]
    fn pure_wrist_pronation_does_not_falsely_validate_corrupted_persisted_elbow_hinge() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(1, true);

        // Corrupted persisted elbow j1_sensor (`-Z` T-pose prior saved from pure pronation)
        // while the user actually performed a palms-to-thighs Full Reset (`+X` forward hinge).
        let corrupted_j1 = [0.0_f32, 0.0, -1.0];
        let persisted_j2 = [0.0_f32, 1.0, 0.0];

        // 1. 4 seconds (200 ticks) of pure forearm pronation/supination around +Y (`w_rel || j2_w`):
        //    must NOT advance `verify_loaded` to approval despite `|w_rel| > 1.0 rad/s` and `e == 0`.
        for tick in 0..200 {
            let t = tick as f32 * 0.02;
            let q_upper = rot_x(25.0_f32.to_radians());
            let pronation = 0.85 * (TAU * 0.7 * t).sin();
            let q_lower = q_upper * rot_x(70.0_f32.to_radians()) * rot_y(pronation);
            let mut input = step_input(q_upper, q_lower);
            input.parent_slot = None; // Magnetometer upper arm (`0.0 deg`), 6-axis forearm (`slot 1`).
            input.child_slot = Some(1);
            input.persisted_j1 = Some(corrupted_j1);
            input.persisted_j2 = Some(persisted_j2);
            mgr.step_joint(JointKind::LeftElbow, Some(input), &mut filter);
        }

        // 2. Subsequent forward elbow flexion around `+X` must test & REJECT the 90-deg-wrong
        //    persisted `j1_sensor` with zero false forearm yaw pull!
        for tick in 200..450 {
            let t = (tick - 200) as f32 * 0.02;
            let q_upper = rot_x(20.0_f32.to_radians()) * rot_z(-15.0_f32.to_radians());
            let flex = 0.35 + 0.85 * (0.5 - 0.5 * (TAU * 0.65 * t).cos());
            let pronation = 0.25 * (TAU * 0.8 * t).sin();
            let q_lower = q_upper * rot_x(flex) * rot_y(pronation);
            let mut input = step_input(q_upper, q_lower);
            input.parent_slot = None;
            input.child_slot = Some(1);
            input.persisted_j1 = Some(corrupted_j1);
            input.persisted_j2 = Some(persisted_j2);
            mgr.step_joint(JointKind::LeftElbow, Some(input), &mut filter);
        }

        let flags = mgr.take_stale_cleared_flags();
        assert!(
            flags[Bone::LeftUpperArm.index()].1 && flags[Bone::LeftLowerArm.index()].0,
            "corrupted persisted elbow axes must be rejected and cleared on flexion"
        );
        let forearm_pull_deg = filter.delta_rad(1).to_degrees().abs();
        assert!(
            forearm_pull_deg < 0.1,
            "corrupted persisted elbow axes must not pull forearm yaw, got {forearm_pull_deg:.2} deg"
        );
    }

    #[test]
    fn anatomical_ankle_tibial_torsion_and_subtalar_inclination_calibrate_without_false_warning() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(1, true);

        // Side-mounted shin with natural 31 deg external tibial torsion + 7 deg malleolar slope,
        // and foot with 40 deg upward-inclined, 16 deg medial Henke subtalar axis.
        let j1_true = {
            let (st, ct) = 31.0_f32.to_radians().sin_cos();
            let (sm, cm) = 7.0_f32.to_radians().sin_cos();
            dangofbt_domain::Vector::<WorldSpace>::new(ct * cm, sm, st * cm).normalize_or_zero()
        };
        let j2_true = {
            let (sp, cp) = 40.0_f32.to_radians().sin_cos();
            let (sl, cl) = 16.0_f32.to_radians().sin_cos();
            dangofbt_domain::Vector::<WorldSpace>::new(-sl * cp, sp, cl * cp).normalize_or_zero()
        };

        for tick in 0..320 {
            let t = tick as f32 * 0.02;
            let q_shin =
                rot_y(0.30 * (TAU * 0.25 * t).cos()) * rot_x(0.35 * (TAU * 0.40 * t).sin());
            let pf = 0.55 * (TAU * 0.70 * t).sin();
            let sub = 0.45 * (TAU * 0.52 * t + 0.5).sin();
            let q_foot =
                q_shin * Basis::from_axis_angle(j1_true, pf) * Basis::from_axis_angle(j2_true, sub);
            let mut input = step_input(q_shin, q_foot);
            input.parent_slot = None;
            mgr.step_joint(JointKind::LeftAnkle, Some(input), &mut filter);
        }

        assert!(
            mgr.joint_axes(JointKind::LeftAnkle).2,
            "ankle with 31 deg tibial torsion + 40 deg subtalar axis must calibrate in Phase 1"
        );
        let shin_mismatch = mgr
            .bone_mounting_mismatch_deg(Bone::LeftLowerLeg)
            .unwrap_or(0.0);
        let foot_mismatch = mgr
            .bone_mounting_mismatch_deg(Bone::LeftFoot)
            .unwrap_or(0.0);
        assert!(
            shin_mismatch < 2.0 && foot_mismatch < 2.0,
            "natural tibial torsion / subtalar anatomy must not trigger false 22/33 deg warnings: shin={shin_mismatch:.2} deg, foot={foot_mismatch:.2} deg"
        );

        // Phase 2: apply +18 deg foot yaw drift over 20 s with runtime EKF process noise and verify recovery.
        let drift = 18.0_f32.to_radians();
        for tick in 320..1_320 {
            let t = tick as f32 * 0.02;
            filter.predict_slot(1, 0.02, false, 0.20_f64.to_radians(), 0.01);
            let q_shin = rot_x(0.35 * (TAU * 0.45 * t).sin());
            let pf = 0.55 * (TAU * 0.70 * t).sin();
            let sub = 0.45 * (TAU * 0.52 * t + 0.5).sin();
            let q_foot_true =
                q_shin * Basis::from_axis_angle(j1_true, pf) * Basis::from_axis_angle(j2_true, sub);
            let q_foot_drifted = rot_y(drift) * q_foot_true;
            let mut input = step_input(q_shin, q_foot_drifted);
            input.parent_slot = None;
            mgr.step_joint(JointKind::LeftAnkle, Some(input), &mut filter);
        }
        let residual_deg = (filter.delta_rad(1) + drift).to_degrees().abs();
        assert!(
            residual_deg < 3.0,
            "calibrated anatomical ankle must recover 18 deg yaw drift, residual={residual_deg:.2} deg"
        );

        // Severely misaligned shin strap (65 deg azimuth > 35 deg tibial torsion bound) still emits warning.
        let mut bad_mgr = Joint2DofManager::default();
        let mut bad_filter = HeadingFilter::default();
        bad_filter.ensure_slot(0, true);
        bad_filter.ensure_slot(1, true);
        let strap_err = 65.0_f32.to_radians();
        for tick in 0..320 {
            let t = tick as f32 * 0.02;
            let q_shin_true =
                rot_y(0.30 * (TAU * 0.25 * t).cos()) * rot_x(0.35 * (TAU * 0.40 * t).sin());
            let pf = 0.55 * (TAU * 0.70 * t).sin();
            let sub = 0.45 * (TAU * 0.52 * t + 0.5).sin();
            let q_foot = q_shin_true * rot_x(pf) * rot_z(sub);
            let q_shin_mis = q_shin_true * rot_y(strap_err);
            bad_mgr.step_joint(
                JointKind::LeftAnkle,
                Some(step_input(q_shin_mis, q_foot)),
                &mut bad_filter,
            );
        }
        let bad_shin_deg = bad_mgr
            .bone_mounting_mismatch_deg(Bone::LeftLowerLeg)
            .unwrap_or(0.0);
        assert!(
            bad_shin_deg >= 20.0,
            "65 deg misaligned shin strap must still surface mismatch warning, got {bad_shin_deg:.2} deg"
        );
    }

    #[test]
    fn anterolateral_thigh_knee_and_flat_floor_walking_ankle_calibrate_after_standing_fidget() {
        let mut mgr = Joint2DofManager::default();
        let mut filter = HeadingFilter::default();
        filter.ensure_slot(0, true);
        filter.ensure_slot(1, true);

        // 1. 30 seconds of low-amplitude (`< 10°`) standing fidgeting (`> 25 s` old give-up cap)
        //    must not latch `cal_failed_permanent` before the user begins walking.
        for tick in 0..1_500 {
            let t = tick as f32 * 0.02;
            let q_thigh = rot_x(0.08 * (TAU * 0.6 * t).sin());
            let q_shin = q_thigh * rot_x(-0.10 * (TAU * 0.7 * t).sin());
            let q_foot = q_shin * rot_x(0.08 * (TAU * 0.8 * t).cos());
            mgr.step_joint(
                JointKind::LeftKnee,
                Some(step_input(q_thigh, q_shin)),
                &mut filter,
            );
            mgr.step_joint(
                JointKind::LeftAnkle,
                Some(step_input(q_shin, q_foot)),
                &mut filter,
            );
        }

        // 2. Normal flat-floor walking with a `32°` anterolateral thigh strap (`> 25°` old knee
        //    rejection limit) and `28°` tibial torsion + subtle `11°` flat-floor subtalar roll
        //    (`last_obs_tr2 < 0.60` old ankle gate). Both joints must calibrate cleanly.
        let thigh_strap_az = 32.0_f32.to_radians();
        let (st, ct) = 28.0_f32.to_radians().sin_cos();
        let (ss, cs) = 36.0_f32.to_radians().sin_cos();
        let j1_ankle = dangofbt_domain::Vector::<WorldSpace>::new(ct, 0.0, -st);
        let j2_ankle = dangofbt_domain::Vector::<WorldSpace>::new(0.0, ss, cs);

        for tick in 1_500..2_000 {
            let t = (tick - 1_500) as f32 * 0.02;
            let q_thigh_true =
                rot_y(0.20 * (TAU * 0.30 * t).sin()) * rot_x(0.45 * (TAU * 0.85 * t).sin());
            let knee_flex = -0.55 - 0.50 * (TAU * 0.85 * t + 0.6).sin();
            let shin_twist = 0.22 * (TAU * 0.65 * t).cos();
            let q_shin = q_thigh_true * rot_x(knee_flex) * rot_y(shin_twist);
            let q_thigh_mounted = q_thigh_true * rot_y(thigh_strap_az);

            let ankle_pf = 0.48 * (TAU * 0.90 * t).sin();
            let ankle_sub = 0.20 * (TAU * 0.58 * t + 0.4).sin();
            let q_foot = q_shin
                * Basis::from_axis_angle(j1_ankle, ankle_pf)
                * Basis::from_axis_angle(j2_ankle, ankle_sub);

            mgr.step_joint(
                JointKind::LeftKnee,
                Some(step_input(q_thigh_mounted, q_shin)),
                &mut filter,
            );
            mgr.step_joint(
                JointKind::LeftAnkle,
                Some(step_input(q_shin, q_foot)),
                &mut filter,
            );
        }

        assert!(
            mgr.joint_axes(JointKind::LeftKnee).2,
            "LeftKnee with 32 deg anterolateral thigh strap failed to calibrate after standing fidget"
        );
        assert!(
            mgr.joint_axes(JointKind::LeftAnkle).2,
            "LeftAnkle failed to calibrate during flat-floor walking after standing fidget"
        );
        let shin_mismatch = mgr
            .bone_mounting_mismatch_deg(Bone::LeftLowerLeg)
            .unwrap_or(0.0);
        assert!(
            shin_mismatch < 3.0,
            "calibrated LeftLowerLeg reported false mounting mismatch: {shin_mismatch:.2} deg"
        );
    }
}
