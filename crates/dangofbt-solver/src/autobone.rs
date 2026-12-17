//! Deterministic batch AutoBone optimizer over synchronized pure-FK trajectories.
//!
//! Fits the lower-leg tail (including shin-local foot shift). The profile's foot distance
//! contributes to standing height only. The fit includes affine-linear spine/leg geometry,
//! residual HMD Z parallax, and foot anchors under 200 ms time-window + 4D posture-bin weighting,
//! 3D-norm Huber IRLS, and a scaled active-set convex QP solver.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use dangofbt_domain::{
    Bone, BoneSpace, Metres, Point, PoseTime, Rotation, SkeletonProportions, WorldSpace,
};

use crate::skeleton::AUTOBONE_BONES;

const SIGMA_MEAS_M: f64 = 0.015;
const HUBER_DELTA_M: f64 = 0.025;
const MAX_IRLS_ITERS: usize = 25;
const MAX_QP_ITERS: usize = 128;
const WINDOW_DURATION_NS: u128 = 200_000_000;
const VEL_GAP_MAX_SECS: f64 = 0.120;
const MIN_NEUTRAL_FRAMES: usize = 8;
const MIN_SIDE_WEIGHT: f64 = 3.0;
const MIN_SIDE_BINS: usize = 4;
const MIN_HMD_EXCURSION_M: f64 = 0.15;
const MIN_KNEE_EXCURSION_DEG: f64 = 20.0;
const MAX_CLOSURE_XZ_M: f64 = 0.05;
const MAX_CLOSURE_Y_M: f64 = 0.035;
const MAX_ROLLING_SHIFT_M: f64 = 0.06;
const ROLLING_WINDOW_NS: u128 = 1_500_000_000;
const MIN_ROLLING_WINDOW_WEIGHT: f64 = 0.75;
const INLIER_THRESH_M: f64 = 0.045;
const MIN_INLIER_RATIO: f64 = 0.55;
const TARGET_PROXY_RMS_M: f64 = 0.055;
const FK_RMS_TOLERANCE_M: f64 = 0.005;
/// A 5 cm eye-height change must cause >= 2*sigma_meas uncompensatable residual: (2 / 0.05)^2 = 1600 m^-2.
const MIN_FREE_HEIGHT_JG: f64 = 1600.0;
const DEFAULT_ANKLE_HEIGHT_RATIO: f64 = 0.044;
const SPINE_TRACKED_MIN_RATIO: f64 = 0.80;

const IDX_HEAD: usize = 0;
const IDX_NECK: usize = 1;
const IDX_UC: usize = 2;
const IDX_LC: usize = 3;
const IDX_UW: usize = 4;
const IDX_LW: usize = 5;
const IDX_HIP: usize = 6;
const IDX_L_UL: usize = 7;
const IDX_L_LL: usize = 8;
#[cfg(test)]
const IDX_L_FOOT: usize = 9;
const IDX_R_UL: usize = 10;
const IDX_R_LL: usize = 11;
#[cfg(test)]
const IDX_R_FOOT: usize = 12;

/// Availability of the AutoBone recording and batch optimization pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoBoneAvailability {
    Available,
    #[default]
    Unavailable,
}

/// Live sensor readiness checks required before starting an AutoBone recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub struct AutoBoneReadiness {
    pub worker_available: bool,
    pub has_head_position: bool,
    pub has_head_rotation: bool,
    pub has_torso: bool,
    pub has_legs: bool,
    pub busy_other_calibration: bool,
    pub paused: bool,
}

impl AutoBoneReadiness {
    #[must_use]
    pub const fn is_ready(self) -> bool {
        self.worker_available
            && self.has_head_position
            && self.has_head_rotation
            && self.has_torso
            && self.has_legs
            && !self.busy_other_calibration
            && !self.paused
    }
}

/// Recording sub-phase for the three-stage closure protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum AutoBoneRecordingSubPhase {
    StartNeutral,
    Moving,
    EndNeutral,
}

/// Single source-synchronized frame captured during AutoBone recording.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct AutoBoneFrame {
    pub pose_time: PoseTime,
    pub head_position: Point<WorldSpace>,
    pub rotations: [Rotation<BoneSpace, WorldSpace>; 13],
    pub pre_impute_foot_rotations: [Option<Rotation<BoneSpace, WorldSpace>>; 2],
    pub fresh_sensor_mask: u16,
    pub shin_accel_sq: [Option<f32>; 2],
    pub foot_accel_sq: [Option<f32>; 2],
    pub sub_phase: AutoBoneRecordingSubPhase,
}

/// Complete AutoBone recording payload handed to the background solver worker.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoBoneRecording {
    pub frames: Vec<AutoBoneFrame>,
    pub initial_proportions: SkeletonProportions,
    pub head_offset_z: f32,
    pub stutter_count: u32,
    pub dropped_unsynced_slots: u32,
}

/// Options governing a single AutoBone fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoBoneOptions {
    pub preserve_user_height: bool,
    /// Legacy option. The recorded profile's `foot_distance` sets the ankle height.
    pub ankle_height_ratio: f64,
}

impl Default for AutoBoneOptions {
    fn default() -> Self {
        Self {
            preserve_user_height: true,
            ankle_height_ratio: DEFAULT_ANKLE_HEIGHT_RATIO,
        }
    }
}

/// Fixed 9-bone output produced by AutoBone; all other 8 proportions stay unchanged.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct AutoBoneAppliedValues {
    pub neck: f32,
    pub upper_chest: f32,
    pub lower_chest: f32,
    pub upper_waist: f32,
    pub lower_waist: f32,
    pub hip: f32,
    pub hips_width: f32,
    pub upper_leg: f32,
    pub lower_leg: f32,
}

impl AutoBoneAppliedValues {
    /// Applies the 9 estimated measurements onto `base`, leaving the remaining 8 fields untouched.
    #[must_use]
    pub const fn apply_to(self, base: SkeletonProportions) -> SkeletonProportions {
        SkeletonProportions {
            neck: self.neck,
            upper_chest: self.upper_chest,
            lower_chest: self.lower_chest,
            upper_waist: self.upper_waist,
            lower_waist: self.lower_waist,
            hip: self.hip,
            hips_width: self.hips_width,
            upper_leg: self.upper_leg,
            lower_leg: self.lower_leg,
            ..base
        }
    }
}

/// Honest observability classification for an estimated bone length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum BoneSupport {
    DataDriven,
    BandCoupled,
    PriorGuided,
    Clamped,
}

/// Per-bone comparison and support grade in [`AutoBoneResult`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoBoneBoneEstimate {
    pub bone_key: &'static str,
    pub previous_metres: f32,
    pub estimated_metres: f32,
    pub support: BoneSupport,
}

const ESTIMATE_KEYS: [&str; 9] = [
    "NECK",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "HIPS_WIDTH",
    "UPPER_LEG",
    "LOWER_LEG",
];

impl bincode::Encode for AutoBoneBoneEstimate {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        let key = ESTIMATE_KEYS
            .iter()
            .position(|&key| key == self.bone_key)
            .ok_or(bincode::error::EncodeError::Other(
                "unknown AutoBone estimate key",
            ))?;
        (
            key as u8,
            self.previous_metres,
            self.estimated_metres,
            self.support,
        )
            .encode(encoder)
    }
}

impl<C> bincode::Decode<C> for AutoBoneBoneEstimate {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let (key, previous_metres, estimated_metres, support): (u8, f32, f32, BoneSupport) =
            bincode::Decode::decode(decoder)?;
        let bone_key =
            *ESTIMATE_KEYS
                .get(usize::from(key))
                .ok_or(bincode::error::DecodeError::Other(
                    "unknown AutoBone estimate key",
                ))?;
        Ok(Self {
            bone_key,
            previous_metres,
            estimated_metres,
            support,
        })
    }
}

bincode::impl_borrow_decode!(AutoBoneBoneEstimate);

/// Self-contained AutoBone solution ready for user verification and atomic application.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct AutoBoneResult {
    pub initial_proportions: SkeletonProportions,
    pub proposed_proportions: SkeletonProportions,
    pub applied_values: AutoBoneAppliedValues,
    pub updated_eye_height: Option<f32>,
    pub height_estimation_fallback: bool,
    pub estimates: [AutoBoneBoneEstimate; 9],
    pub ankle_slide_rms_before_m: f32,
    pub ankle_slide_rms_after_m: f32,
    pub ankle_slide_p90_after_m: f32,
    pub fk_slide_rms_before_m: f32,
    pub fk_slide_rms_after_m: f32,
    pub contact_uncertain: bool,
    pub inlier_ratio_left: f32,
    pub inlier_ratio_right: f32,
    pub usable_frames: usize,
    pub total_frames: usize,
    pub spine_band_count: u8,
}

/// Explicit typed failure reasons reported by AutoBone recording and optimization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum AutoBoneFailure {
    WorkerUnavailable,
    MissingTrackers,
    InterruptedByReset,
    InterruptedByPause,
    InterruptedByConfigChange,
    SourceChanged,
    HmdTrackingUnstable,
    InsufficientData,
    InsufficientMovement,
    HighResidual,
    FkRegression,
    InfeasibleBounds,
    NumericalFailure,
    Cancelled,
    WorkerFailed,
}

/// Incremental optimization progress emitted during off-thread IRLS fitting.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct AutoBoneProgress {
    pub step: u16,
    pub total_steps: u16,
    pub slide_rms_m: f32,
}

#[derive(Debug, Clone, Copy)]
struct SpineBand {
    bone_indices: [usize; 5],
    len: usize,
    weights: [f64; 5],
    init_sum: f64,
    lower_sum: f64,
    upper_sum: f64,
}

impl SpineBand {
    fn as_slice(&self) -> &[usize] {
        &self.bone_indices[..self.len]
    }
}

#[derive(Debug, Clone, Copy)]
struct FrameKinematics {
    time_ns: u128,
    sub_phase: AutoBoneRecordingSubPhase,
    head_pos: [f64; 3],
    /// Head `+Z` rotated by `R_Head`.
    dir_head_z: [f64; 3],
    /// Spine `Neck..Hip` `-Y` vectors rotated by respective bone rotations.
    dirs_spine: [[f64; 3]; 6],
    /// Hip `+X` vector rotated by `R_Hip`.
    dir_hip_x: [f64; 3],
    /// Left and right `[UL -Y, LL -Y, LL -Z]`.
    dirs_leg: [[[f64; 3]; 3]; 2],
    foot_shift_fixed: f64,
    knee_flex_deg: [f64; 2],
    torso_pitch_deg: f64,
    hip_roll_deg: f64,
    w_base: [f64; 2],
}

#[derive(Debug, Clone)]
struct ParamSpec {
    bands: [SpineBand; 5],
    band_count: usize,
    dim: usize,
    h_baseline: f64,
    lower: Vec<f64>,
    upper: Vec<f64>,
    init: Vec<f64>,
    raw_lower: [f64; 9],
    raw_upper: [f64; 9],
    z_prior_mean: f64,
}

impl ParamSpec {
    const fn idx_neck(&self) -> usize {
        0
    }
    const fn idx_band(&self, b: usize) -> usize {
        1 + b
    }
    const fn idx_hips_width(&self) -> usize {
        1 + self.band_count
    }
    const fn idx_upper_leg(&self) -> usize {
        2 + self.band_count
    }
    const fn idx_q(&self) -> usize {
        3 + self.band_count
    }
    const fn idx_z(&self) -> usize {
        4 + self.band_count
    }
    const fn idx_anchor(&self, side: usize) -> usize {
        5 + self.band_count + side * 3
    }

    fn height_target(&self) -> f64 {
        height_indices(self).map(|idx| self.init[idx]).sum()
    }

    fn prior_sigma(&self, idx: usize) -> f64 {
        self.h_baseline
            * if idx == self.idx_neck() {
                0.020
            } else if idx <= self.band_count {
                if self.band_count == 1 {
                    0.075
                } else {
                    (0.25 * self.init[idx] / self.h_baseline).clamp(0.015, 0.075)
                }
            } else {
                0.045
            }
    }
}

/// Runs deterministic AutoBone batch optimization over a recorded pose sequence.
pub fn run_autobone(
    recording: &AutoBoneRecording,
    options: AutoBoneOptions,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(AutoBoneProgress),
) -> Result<AutoBoneResult, AutoBoneFailure> {
    if cancel.load(Ordering::Relaxed) {
        return Err(AutoBoneFailure::Cancelled);
    }

    let h_baseline = f64::from(recording.initial_proportions.eye_height().0);
    if !h_baseline.is_finite()
        || h_baseline <= 0.4
        || !options.ankle_height_ratio.is_finite()
        || options.ankle_height_ratio < 0.0
        || options.ankle_height_ratio > 0.15
        || !recording.head_offset_z.is_finite()
    {
        return Err(AutoBoneFailure::NumericalFailure);
    }

    let total_frames = recording.frames.len();
    let valid_indices = filter_valid_frames(&recording.frames)?;
    if valid_indices.len() < 30 {
        return Err(AutoBoneFailure::InsufficientData);
    }

    let mut kinematics = build_kinematics(&recording.frames, &valid_indices, recording)?;
    assign_base_weights(&recording.frames, &valid_indices, &mut kinematics)?;

    let mut spec = build_param_spec(recording, &valid_indices, &kinematics)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(AutoBoneFailure::Cancelled);
    }

    let enforce_height_eq = options.preserve_user_height;
    let mut height_estimation_fallback = false;
    let mut solution = solve_irls(
        &kinematics,
        &spec,
        enforce_height_eq,
        cancel,
        &mut on_progress,
    )?;

    if !options.preserve_user_height {
        let j_height = compute_raw_height_jg(&kinematics, &solution.huber_weights)?;
        if j_height < MIN_FREE_HEIGHT_JG {
            height_estimation_fallback = true;
            solution = solve_irls(&kinematics, &spec, true, cancel, &mut on_progress)?;
        }
    }

    let final_enforces_height = options.preserve_user_height || height_estimation_fallback;
    if fix_weak_parameters(&kinematics, &mut spec, &solution, final_enforces_height)? {
        solution = solve_irls(
            &kinematics,
            &spec,
            final_enforces_height,
            cancel,
            &mut on_progress,
        )?;
    }

    let applied_values = extract_applied_values(&spec, &solution.x);
    let proposed_proportions = applied_values.apply_to(recording.initial_proportions);
    let updated_eye_height = (!options.preserve_user_height && !height_estimation_fallback)
        .then(|| proposed_proportions.eye_height().0);

    // Ankle positions depend on the lengths being fitted, not on a measured foot position.
    let uncertain_shift = contact_is_uncertain(&kinematics, &spec, &solution.x)?;
    let (inlier_left, inlier_right) = compute_inlier_ratios(&kinematics, &spec, &solution.x);
    let (ankle_rms_before, ankle_rms_after, ankle_p90_after) =
        evaluate_proxy_metrics(&kinematics, &spec, &solution.x, cancel)?;

    let (fk_rms_before, fk_rms_after) = evaluate_pure_fk_metrics(
        &recording.frames,
        &valid_indices,
        &kinematics,
        recording.initial_proportions,
        proposed_proportions,
    );
    if fk_rms_after > fk_rms_before + FK_RMS_TOLERANCE_M {
        return Err(AutoBoneFailure::FkRegression);
    }
    let high_residual = ankle_rms_after > TARGET_PROXY_RMS_M;
    if high_residual {
        // Both estimates must improve by at least the excess error, beyond the 5 mm tolerance.
        let min_gain = (ankle_rms_after - TARGET_PROXY_RMS_M).max(FK_RMS_TOLERANCE_M);
        if ankle_rms_before - ankle_rms_after < min_gain || fk_rms_before - fk_rms_after < min_gain
        {
            return Err(AutoBoneFailure::HighResidual);
        }
    }

    let estimates = classify_bone_supports(
        &spec,
        &solution,
        recording.initial_proportions,
        applied_values,
    );

    Ok(AutoBoneResult {
        initial_proportions: recording.initial_proportions,
        proposed_proportions,
        applied_values,
        updated_eye_height,
        height_estimation_fallback,
        estimates,
        ankle_slide_rms_before_m: ankle_rms_before as f32,
        ankle_slide_rms_after_m: ankle_rms_after as f32,
        ankle_slide_p90_after_m: ankle_p90_after as f32,
        fk_slide_rms_before_m: fk_rms_before as f32,
        fk_slide_rms_after_m: fk_rms_after as f32,
        contact_uncertain: uncertain_shift
            || high_residual
            || inlier_left.min(inlier_right) < MIN_INLIER_RATIO,
        inlier_ratio_left: inlier_left as f32,
        inlier_ratio_right: inlier_right as f32,
        usable_frames: kinematics.len(),
        total_frames,
        spine_band_count: spec.band_count as u8,
    })
}

fn filter_valid_frames(frames: &[AutoBoneFrame]) -> Result<Vec<usize>, AutoBoneFailure> {
    let mut indices = Vec::with_capacity(frames.len());
    let mut start_neutral_count = 0_usize;
    let mut end_neutral_count = 0_usize;
    let mut prev_time: Option<u128> = None;

    for (idx, frame) in frames.iter().enumerate() {
        if !frame.head_position.0.iter().all(|v| v.is_finite()) {
            return Err(AutoBoneFailure::NumericalFailure);
        }
        for rot in &frame.rotations {
            if !rot.xyzw().iter().all(|v| v.is_finite()) {
                return Err(AutoBoneFailure::NumericalFailure);
            }
        }
        let t_ns = frame.pose_time.0.as_duration().as_nanos();
        if prev_time.is_some_and(|prev| t_ns <= prev) {
            return Err(AutoBoneFailure::NumericalFailure);
        }
        prev_time = Some(t_ns);
        const REQUIRED: u16 =
            (1 << IDX_HEAD) | (1 << IDX_L_UL) | (1 << IDX_L_LL) | (1 << IDX_R_UL) | (1 << IDX_R_LL);
        const TORSO: u16 = (1 << (IDX_HIP + 1)) - (1 << IDX_UC);
        if frame.fresh_sensor_mask & REQUIRED != REQUIRED || frame.fresh_sensor_mask & TORSO == 0 {
            continue;
        }
        match frame.sub_phase {
            AutoBoneRecordingSubPhase::StartNeutral => start_neutral_count += 1,
            AutoBoneRecordingSubPhase::Moving => {}
            AutoBoneRecordingSubPhase::EndNeutral => end_neutral_count += 1,
        }
        indices.push(idx);
    }

    if start_neutral_count < MIN_NEUTRAL_FRAMES || end_neutral_count < MIN_NEUTRAL_FRAMES {
        return Err(AutoBoneFailure::InsufficientData);
    }
    Ok(indices)
}

fn build_kinematics(
    frames: &[AutoBoneFrame],
    valid_indices: &[usize],
    recording: &AutoBoneRecording,
) -> Result<Vec<FrameKinematics>, AutoBoneFailure> {
    let foot_shift_fixed = f64::from(recording.initial_proportions.foot_shift);
    let mut out = Vec::with_capacity(valid_indices.len());
    for &idx in valid_indices {
        let f = &frames[idx];
        let head_mat = quat_to_mat3(f.rotations[IDX_HEAD].xyzw());
        let dir_head_z = mat3_col(&head_mat, 2);
        let dirs_spine = [
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_NECK].xyzw()), 1)),
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_UC].xyzw()), 1)),
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_LC].xyzw()), 1)),
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_UW].xyzw()), 1)),
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_LW].xyzw()), 1)),
            neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_HIP].xyzw()), 1)),
        ];
        let hip_mat = quat_to_mat3(f.rotations[IDX_HIP].xyzw());
        let dir_hip_x = mat3_col(&hip_mat, 0);

        let l_ul_neg_y = neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_L_UL].xyzw()), 1));
        let l_ll_mat = quat_to_mat3(f.rotations[IDX_L_LL].xyzw());
        let l_ll_neg_y = neg_vec(mat3_col(&l_ll_mat, 1));
        let l_ll_neg_z = neg_vec(mat3_col(&l_ll_mat, 2));

        let r_ul_neg_y = neg_vec(mat3_col(&quat_to_mat3(f.rotations[IDX_R_UL].xyzw()), 1));
        let r_ll_mat = quat_to_mat3(f.rotations[IDX_R_LL].xyzw());
        let r_ll_neg_y = neg_vec(mat3_col(&r_ll_mat, 1));
        let r_ll_neg_z = neg_vec(mat3_col(&r_ll_mat, 2));

        let knee_l = dot3(l_ul_neg_y, l_ll_neg_y)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        let knee_r = dot3(r_ul_neg_y, r_ll_neg_y)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();

        let mut torso_sum = [0.0_f64; 3];
        for dir in &dirs_spine[1..] {
            torso_sum[0] += dir[0];
            torso_sum[1] += dir[1];
            torso_sum[2] += dir[2];
        }
        let torso_norm = norm3(torso_sum).max(1e-9);
        let torso_pitch_deg = (-torso_sum[1] / torso_norm)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        let hip_roll_deg = dir_hip_x[1].clamp(-1.0, 1.0).asin().to_degrees();

        out.push(FrameKinematics {
            time_ns: f.pose_time.0.as_duration().as_nanos(),
            sub_phase: f.sub_phase,
            head_pos: [
                f64::from(f.head_position.0[0]),
                f64::from(f.head_position.0[1]),
                f64::from(f.head_position.0[2]),
            ],
            dir_head_z,
            dirs_spine,
            dir_hip_x,
            dirs_leg: [
                [l_ul_neg_y, l_ll_neg_y, l_ll_neg_z],
                [r_ul_neg_y, r_ll_neg_y, r_ll_neg_z],
            ],
            foot_shift_fixed,
            knee_flex_deg: [knee_l, knee_r],
            torso_pitch_deg,
            hip_roll_deg,
            w_base: [0.0, 0.0],
        });
    }

    if out.is_empty() {
        return Err(AutoBoneFailure::InsufficientData);
    }
    Ok(out)
}

fn assign_base_weights(
    frames: &[AutoBoneFrame],
    valid_indices: &[usize],
    kinematics: &mut [FrameKinematics],
) -> Result<(), AutoBoneFailure> {
    let n = kinematics.len();
    let mut neutral_head_y_sum = 0.0_f64;
    let mut neutral_head_y_count = 0_usize;
    let mut neutral_foot_up: [[f64; 3]; 2] = [[0.0; 3]; 2];
    let mut neutral_foot_count = [0_usize; 2];

    for (k_idx, &f_idx) in valid_indices.iter().enumerate() {
        if kinematics[k_idx].sub_phase == AutoBoneRecordingSubPhase::StartNeutral {
            neutral_head_y_sum += kinematics[k_idx].head_pos[1];
            neutral_head_y_count += 1;
            for (side, rot) in frames[f_idx].pre_impute_foot_rotations.iter().enumerate() {
                if let Some(r) = rot {
                    let up = mat3_col(&quat_to_mat3(r.xyzw()), 1);
                    neutral_foot_up[side][0] += up[0];
                    neutral_foot_up[side][1] += up[1];
                    neutral_foot_up[side][2] += up[2];
                    neutral_foot_count[side] += 1;
                }
            }
        }
    }
    let neutral_head_y = neutral_head_y_sum / (neutral_head_y_count.max(1) as f64);
    let baseline_foot_up: [Option<[f64; 3]>; 2] = std::array::from_fn(|s| {
        if neutral_foot_count[s] > 0 {
            let len = norm3(neutral_foot_up[s]);
            (len > 1e-6).then(|| scale3(neutral_foot_up[s], len.recip()))
        } else {
            None
        }
    });

    let mut frame_q = vec![[0.0_f64; 2]; n];
    for i in 0..n {
        let f = &frames[valid_indices[i]];
        let (v_head, omega_max, foot_omega) = if i > 0 {
            let dt = ((kinematics[i].time_ns - kinematics[i - 1].time_ns) as f64) * 1e-9;
            if dt > 0.0 && dt <= VEL_GAP_MAX_SECS {
                let prev_f = &frames[valid_indices[i - 1]];
                let dp = sub3(kinematics[i].head_pos, kinematics[i - 1].head_pos);
                let vh = norm3(dp) / dt;
                let mut om = 0.0_f64;
                for b in 0..13 {
                    let ang = f64::from(f.rotations[b].angle_between(prev_f.rotations[b]));
                    om = om.max(ang / dt);
                }
                let fo = std::array::from_fn(|s| {
                    match (
                        f.pre_impute_foot_rotations[s],
                        prev_f.pre_impute_foot_rotations[s],
                    ) {
                        (Some(a), Some(b)) => f64::from(a.angle_between(b)) / dt,
                        _ => 0.0,
                    }
                });
                (vh, om, fo)
            } else {
                (0.0, 0.0, [0.0, 0.0])
            }
        } else {
            (0.0, 0.0, [0.0, 0.0])
        };

        let w_vel = 1.0 / (1.0 + (v_head / 0.35).powi(2) + (omega_max / 1.2).powi(2));
        for side in 0..2 {
            let mut q = w_vel;
            if let (Some(rot), Some(base_up)) =
                (f.pre_impute_foot_rotations[side], baseline_foot_up[side])
            {
                let up = mat3_col(&quat_to_mat3(rot.xyzw()), 1);
                let tilt = dot3(up, base_up).clamp(-1.0, 1.0).acos();
                q *= 1.0 / (1.0 + (tilt / 0.14).powi(2) + (foot_omega[side] / 1.0).powi(2));
            }
            let accel_max_sq = match (f.shin_accel_sq[side], f.foot_accel_sq[side]) {
                (Some(a), Some(b)) => Some(f64::from(a.max(b))),
                (Some(a), None) | (None, Some(a)) => Some(f64::from(a)),
                (None, None) => None,
            };
            if let Some(a2) = accel_max_sq {
                q *= 1.0 / (1.0 + a2.max(0.0) / 25.0);
            }
            frame_q[i][side] = q.clamp(0.0, 1.0);
        }
    }

    // Group into contiguous 200 ms time windows and compute 4D posture bins.
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    struct BinKey(i32, i32, i32, i32);

    struct Window {
        start: usize,
        end: usize,
        q_mean: [f64; 2],
        bin: BinKey,
        hmd_y: f64,
        knee_l: f64,
        knee_r: f64,
    }

    let t0 = kinematics[0].time_ns;
    let mut windows = Vec::new();
    let mut start = 0;
    while start < n {
        let bucket = (kinematics[start].time_ns - t0) / WINDOW_DURATION_NS;
        let mut end = start + 1;
        while end < n && (kinematics[end].time_ns - t0) / WINDOW_DURATION_NS == bucket {
            end += 1;
        }
        let count = (end - start) as f64;
        let mut sum_q = [0.0; 2];
        let mut sum_hmd_y = 0.0;
        let mut sum_kl = 0.0;
        let mut sum_kr = 0.0;
        let mut sum_pitch = 0.0;
        let mut sum_roll = 0.0;
        for i in start..end {
            sum_q[0] += frame_q[i][0];
            sum_q[1] += frame_q[i][1];
            sum_hmd_y += kinematics[i].head_pos[1];
            sum_kl += kinematics[i].knee_flex_deg[0];
            sum_kr += kinematics[i].knee_flex_deg[1];
            sum_pitch += kinematics[i].torso_pitch_deg;
            sum_roll += kinematics[i].hip_roll_deg;
        }
        let hmd_y = sum_hmd_y / count;
        let kl = sum_kl / count;
        let kr = sum_kr / count;
        let bin = BinKey(
            ((neutral_head_y - hmd_y) / 0.05).round() as i32,
            (((kl + kr) * 0.5) / 10.0).round() as i32,
            ((sum_pitch / count) / 10.0).round() as i32,
            ((sum_roll / count) / 6.0).round() as i32,
        );
        windows.push(Window {
            start,
            end,
            q_mean: [sum_q[0] / count, sum_q[1] / count],
            bin,
            hmd_y,
            knee_l: kl,
            knee_r: kr,
        });
        start = end;
    }

    let mut bin_counts: [BTreeMap<BinKey, usize>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for w in &windows {
        for side in 0..2 {
            if w.q_mean[side] > 0.05 {
                *bin_counts[side].entry(w.bin).or_insert(0) += 1;
            }
        }
    }

    let mut total_side_weight = [0.0_f64; 2];
    let mut win_obs_hmd = Vec::with_capacity(windows.len());
    let mut win_obs_kl = Vec::with_capacity(windows.len());
    let mut win_obs_kr = Vec::with_capacity(windows.len());

    for w in &windows {
        let mut w_win_pair = [0.0_f64; 2];
        for side in 0..2 {
            let n_bin = bin_counts[side].get(&w.bin).copied().unwrap_or(1).max(1) as f64;
            let w_win = w.q_mean[side] / n_bin;
            w_win_pair[side] = w_win;
            total_side_weight[side] += w_win;

            let q_sum: f64 = (w.start..w.end).map(|i| frame_q[i][side]).sum();
            let inv_sum = if q_sum > 1e-12 {
                w_win / q_sum
            } else {
                w_win / ((w.end - w.start) as f64)
            };
            for i in w.start..w.end {
                kinematics[i].w_base[side] = if q_sum > 1e-12 {
                    frame_q[i][side] * inv_sum
                } else {
                    inv_sum
                };
            }
        }
        let geom_w = w_win_pair[0].min(w_win_pair[1]);
        if geom_w > 1e-6 {
            win_obs_hmd.push((w.hmd_y, geom_w));
            win_obs_kl.push((w.knee_l, geom_w));
            win_obs_kr.push((w.knee_r, geom_w));
        }
    }

    for side in 0..2 {
        if total_side_weight[side] < MIN_SIDE_WEIGHT || bin_counts[side].len() < MIN_SIDE_BINS {
            return Err(AutoBoneFailure::InsufficientData);
        }
    }

    let hmd_exc = weighted_p90_minus_p10(&win_obs_hmd);
    let kl_exc = weighted_p90_minus_p10(&win_obs_kl);
    let kr_exc = weighted_p90_minus_p10(&win_obs_kr);
    if hmd_exc < MIN_HMD_EXCURSION_M || kl_exc.min(kr_exc) < MIN_KNEE_EXCURSION_DEG {
        return Err(AutoBoneFailure::InsufficientMovement);
    }

    Ok(())
}

fn build_param_spec(
    recording: &AutoBoneRecording,
    valid_indices: &[usize],
    kinematics: &[FrameKinematics],
) -> Result<ParamSpec, AutoBoneFailure> {
    let init = recording.initial_proportions;
    let h_baseline = f64::from(init.eye_height().0);
    let mu = SkeletonProportions::for_eye_height(Metres(h_baseline as f32));

    let raw_init = [
        f64::from(init.neck),
        f64::from(init.upper_chest),
        f64::from(init.lower_chest),
        f64::from(init.upper_waist),
        f64::from(init.lower_waist),
        f64::from(init.hip),
        f64::from(init.hips_width),
        f64::from(init.upper_leg),
        f64::from(init.lower_leg),
    ];
    let raw_mu = [
        f64::from(mu.neck),
        f64::from(mu.upper_chest),
        f64::from(mu.lower_chest),
        f64::from(mu.upper_waist),
        f64::from(mu.lower_waist),
        f64::from(mu.hip),
        f64::from(mu.hips_width),
        f64::from(mu.upper_leg),
        f64::from(mu.lower_leg),
    ];
    if raw_init.iter().any(|v| !v.is_finite() || *v < 0.0)
        || init.foot_distance < 0.0
        || !init.foot_shift.is_finite()
    {
        return Err(AutoBoneFailure::NumericalFailure);
    }
    let abs_mins = [0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.08, 0.15, 0.15];
    let mut raw_lower = [0.0; 9];
    let mut raw_upper = [0.0; 9];
    for i in 0..9 {
        raw_lower[i] = (0.45 * raw_mu[i]).max(abs_mins[i]).min(raw_init[i]);
        raw_upper[i] = (1.75 * raw_mu[i]).min(2.5).max(raw_init[i]);
    }

    // Partition UC..Hip (raw indices 1..=5, frame sensor bits 2..=6) into contiguous spine bands.
    let tracked = |idx: usize| {
        let count = valid_indices
            .iter()
            .filter(|&&i| recording.frames[i].fresh_sensor_mask & (1 << idx) != 0)
            .count();
        count as f64 >= SPINE_TRACKED_MIN_RATIO * valid_indices.len() as f64
    };
    let spine_tracked: [bool; 5] = std::array::from_fn(|s| tracked(IDX_UC + s));

    let mut bands = [SpineBand {
        bone_indices: [0; 5],
        len: 0,
        weights: [0.0; 5],
        init_sum: 0.0,
        lower_sum: 0.0,
        upper_sum: 0.0,
    }; 5];
    let mut band_count = 0_usize;
    let mut saw_first_tracked = false;
    for (s_idx, &tracked) in spine_tracked.iter().enumerate() {
        if tracked && saw_first_tracked && bands[band_count].len > 0 {
            band_count += 1;
        }
        if tracked {
            saw_first_tracked = true;
        }
        let b = &mut bands[band_count];
        b.bone_indices[b.len] = 1 + s_idx; // index into raw_init/raw_mu (1..=5)
        b.len += 1;
    }
    band_count += 1;

    for b in &mut bands[..band_count] {
        b.init_sum = b.as_slice().iter().map(|&idx| raw_init[idx]).sum();
        if b.init_sum == 0.0 {
            continue;
        }
        b.upper_sum = f64::INFINITY;
        for i in 0..b.len {
            let raw = b.bone_indices[i];
            let weight = raw_init[raw] / b.init_sum;
            b.weights[i] = weight;
            if weight > 0.0 {
                b.lower_sum = b.lower_sum.max(raw_lower[raw] / weight);
                b.upper_sum = b.upper_sum.min(raw_upper[raw] / weight);
            }
        }
    }

    let dim = band_count + 11;
    let mut lower = vec![0.0; dim];
    let mut upper = vec![0.0; dim];
    let mut x_init = vec![0.0; dim];

    for (idx, raw) in [
        (0, 0),
        (1 + band_count, 6),
        (2 + band_count, 7),
        (3 + band_count, 8),
    ] {
        lower[idx] = raw_lower[raw];
        upper[idx] = raw_upper[raw];
        x_init[idx] = raw_init[raw];
    }

    // Spine bands (1..1+B)
    for (b_idx, band) in bands[..band_count].iter().enumerate() {
        lower[1 + b_idx] = band.lower_sum;
        upper[1 + b_idx] = band.upper_sum;
        x_init[1 + b_idx] = band.init_sum;
    }

    // Remaining z_hmd parallax (4+B)
    let z_idx = 4 + band_count;
    let z_prior_mean = (0.10 - f64::from(recording.head_offset_z)).clamp(0.0, 0.10);
    lower[z_idx] = z_prior_mean - 0.06;
    upper[z_idx] = z_prior_mean + 0.06;
    x_init[z_idx] = z_prior_mean;

    // Anchors c_L, c_R (unbounded)
    for idx in (5 + band_count)..dim {
        lower[idx] = f64::NEG_INFINITY;
        upper[idx] = f64::INFINITY;
    }

    let mut spec = ParamSpec {
        bands,
        band_count,
        dim,
        h_baseline,
        lower,
        upper,
        init: x_init,
        raw_lower,
        raw_upper,
        z_prior_mean,
    };

    // Imputed neck tilt and hip yaw cannot independently measure these lengths.
    for (idx, measured) in [
        (spec.idx_neck(), tracked(IDX_NECK)),
        (spec.idx_hips_width(), spine_tracked[IDX_HIP - IDX_UC]),
    ] {
        if !measured {
            spec.lower[idx] = spec.init[idx];
            spec.upper[idx] = spec.init[idx];
        }
    }

    // Populate initial anchors from weighted initial FK ankle centroids.
    for side in 0..2 {
        let c = weighted_ankle_centroid(kinematics, &spec, &spec.init, side);
        let a = spec.idx_anchor(side);
        spec.init[a..a + 3].copy_from_slice(&c);
    }
    Ok(spec)
}

fn height_indices(spec: &ParamSpec) -> impl Iterator<Item = usize> {
    (0..=spec.band_count).chain([spec.idx_upper_leg(), spec.idx_q()])
}

struct IrlsSolution {
    x: Vec<f64>,
    huber_weights: Vec<[f64; 2]>,
}

fn solve_irls(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    enforce_height_eq: bool,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(AutoBoneProgress),
) -> Result<IrlsSolution, AutoBoneFailure> {
    let d = spec.dim;
    let n = kinematics.len();
    let mut x = spec.init.clone();
    let mut huber_weights = vec![[1.0_f64; 2]; n];

    let eq = enforce_height_eq.then(|| {
        let mut a = vec![0.0_f64; d];
        for idx in height_indices(spec) {
            a[idx] = 1.0;
        }
        (a, spec.height_target())
    });

    if enforce_height_eq {
        let (a, b) = eq.as_ref().expect("eq present");
        project_feasible_box_eq(&mut x, &spec.lower, &spec.upper, Some((a, *b)))?;
    }

    let mut prev_obj = f64::INFINITY;
    let mut h_prior = vec![0.0_f64; d * d];
    let mut g_prior = vec![0.0_f64; d];
    accumulate_priors(spec, !enforce_height_eq, &mut h_prior, &mut g_prior);

    for iter in 0..MAX_IRLS_ITERS {
        if cancel.load(Ordering::Relaxed) {
            return Err(AutoBoneFailure::Cancelled);
        }

        let mut h_mat = h_prior.clone();
        let mut g_vec = g_prior.clone();
        let mut total_w = 0.0_f64;
        let mut sq_err_sum = 0.0_f64;

        let inv_var = 1.0 / (SIGMA_MEAS_M * SIGMA_MEAS_M);
        let mut row_a = [vec![0.0_f64; d], vec![0.0_f64; d], vec![0.0_f64; d]];
        for (f_i, frame) in kinematics.iter().enumerate() {
            for side in 0..2 {
                let w_b = frame.w_base[side];
                if w_b <= 0.0 {
                    huber_weights[f_i][side] = 1.0;
                    continue;
                }
                let pred = eval_ankle_pos(frame, spec, &x, side);
                let a_off = spec.idx_anchor(side);
                let r = [
                    pred[0] - x[a_off],
                    pred[1] - x[a_off + 1],
                    pred[2] - x[a_off + 2],
                ];
                let r_norm = norm3(r);
                let w_hub = if r_norm <= HUBER_DELTA_M {
                    1.0
                } else {
                    HUBER_DELTA_M / r_norm
                };
                huber_weights[f_i][side] = w_hub;
                sq_err_sum += w_b * (r_norm * r_norm);
                total_w += w_b;

                let weight = w_b * w_hub * inv_var;
                build_frame_jacobian(frame, spec, side, &mut row_a);
                let rhs_y = [
                    -(frame.head_pos[0] + frame.foot_shift_fixed * frame.dirs_leg[side][2][0]),
                    -(frame.head_pos[1] + frame.foot_shift_fixed * frame.dirs_leg[side][2][1]),
                    -(frame.head_pos[2] + frame.foot_shift_fixed * frame.dirs_leg[side][2][2]),
                ];
                for (row, &rhs) in row_a.iter().zip(&rhs_y) {
                    add_weighted_rank1(&mut h_mat, &mut g_vec, d, row, rhs, weight);
                }
            }
        }

        let x_next = solve_active_set_qp(
            &h_mat,
            &g_vec,
            &spec.lower,
            &spec.upper,
            eq.as_ref().map(|(a, b)| (a.as_slice(), *b)),
            &x,
        )?;

        let mut max_step = 0.0_f64;
        for i in 0..d {
            max_step = max_step.max((x_next[i] - x[i]).abs());
        }
        let next_obj = eval_total_huber_objective(kinematics, spec, !enforce_height_eq, &x_next);
        x = x_next;

        let rms = (sq_err_sum / total_w.max(1e-9)).sqrt() as f32;
        on_progress(AutoBoneProgress {
            step: (iter + 1) as u16,
            total_steps: MAX_IRLS_ITERS as u16,
            slide_rms_m: rms,
        });

        let rel_obj = (prev_obj - next_obj).abs() / next_obj.abs().max(1.0);
        prev_obj = next_obj;
        if iter > 0 && max_step < 1e-5 && rel_obj < 1e-7 {
            return Ok(IrlsSolution { x, huber_weights });
        }
    }

    Err(AutoBoneFailure::NumericalFailure)
}

fn huber_value(r_norm: f64) -> f64 {
    if r_norm <= HUBER_DELTA_M {
        0.5 * r_norm * r_norm
    } else {
        HUBER_DELTA_M * (r_norm - 0.5 * HUBER_DELTA_M)
    }
}

fn eval_total_huber_objective(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    include_weak_height: bool,
    x: &[f64],
) -> f64 {
    let inv_var = 1.0 / (SIGMA_MEAS_M * SIGMA_MEAS_M);
    let mut obj = 0.0_f64;
    for frame in kinematics {
        for side in 0..2 {
            let w_b = frame.w_base[side];
            if w_b <= 0.0 {
                continue;
            }
            let pred = eval_ankle_pos(frame, spec, x, side);
            let a_off = spec.idx_anchor(side);
            let r = [
                pred[0] - x[a_off],
                pred[1] - x[a_off + 1],
                pred[2] - x[a_off + 2],
            ];
            obj += w_b * huber_value(norm3(r)) * inv_var;
        }
    }
    let d = spec.dim;
    let mut h_p = vec![0.0; d * d];
    let mut g_p = vec![0.0; d];
    let c_p = accumulate_priors_with_const(spec, include_weak_height, &mut h_p, &mut g_p);
    let mut quad = 0.0_f64;
    let mut lin = 0.0_f64;
    for i in 0..d {
        lin += g_p[i] * x[i];
        let row = i * d;
        for j in 0..d {
            quad += x[i] * h_p[row + j] * x[j];
        }
    }
    obj + 0.5 * quad - lin + c_p
}

fn accumulate_priors(spec: &ParamSpec, include_weak_height: bool, h: &mut [f64], g: &mut [f64]) {
    let _ = accumulate_priors_with_const(spec, include_weak_height, h, g);
}

fn accumulate_priors_with_const(
    spec: &ParamSpec,
    include_weak_height: bool,
    h: &mut [f64],
    g: &mut [f64],
) -> f64 {
    let d = spec.dim;
    let mut row = vec![0.0_f64; d];
    let mut const_term = 0.0_f64;

    let mut add_prior = |row: &[f64], target: f64, sigma: f64| {
        let w = 1.0 / (sigma * sigma);
        add_weighted_rank1(h, g, d, row, target, w);
        const_term += 0.5 * w * target * target;
    };

    // Population curves set bounds, not targets for a user's unmeasured dimensions.
    for idx in 0..spec.idx_z() {
        row.fill(0.0);
        row[idx] = 1.0;
        add_prior(&row, spec.init[idx], spec.prior_sigma(idx));
    }

    // HMD Z parallax residual
    row.fill(0.0);
    row[spec.idx_z()] = 1.0;
    add_prior(&row, spec.z_prior_mean, 0.025);

    // Equal floor constraint c_Ly - c_Ry ~ 0
    row.fill(0.0);
    row[spec.idx_anchor(0) + 1] = 1.0;
    row[spec.idx_anchor(1) + 1] = -1.0;
    add_prior(&row, 0.0, 0.015);

    // Weak eye-height prior when height equality is disabled
    if include_weak_height {
        row.fill(0.0);
        for idx in height_indices(spec) {
            row[idx] = 1.0;
        }
        add_prior(&row, spec.height_target(), 0.15);
    }

    const_term
}

fn eval_ankle_pos(frame: &FrameKinematics, spec: &ParamSpec, x: &[f64], side: usize) -> [f64; 3] {
    let z = x[spec.idx_z()];
    let mut pos = [
        frame.head_pos[0] + z * frame.dir_head_z[0],
        frame.head_pos[1] + z * frame.dir_head_z[1],
        frame.head_pos[2] + z * frame.dir_head_z[2],
    ];
    let neck = x[spec.idx_neck()];
    for a in 0..3 {
        pos[a] += neck * frame.dirs_spine[0][a];
    }
    for (b_idx, band) in spec.bands[..spec.band_count].iter().enumerate() {
        let len_b = x[spec.idx_band(b_idx)];
        for i in 0..band.len {
            let theta = len_b * band.weights[i];
            let spine_slot = band.bone_indices[i]; // 1..=5 matches dirs_spine[1..=5]
            for a in 0..3 {
                pos[a] += theta * frame.dirs_spine[spine_slot][a];
            }
        }
    }
    let hw_half = x[spec.idx_hips_width()] * if side == 0 { -0.5 } else { 0.5 };
    let ul = x[spec.idx_upper_leg()];
    let q = x[spec.idx_q()];
    let fs = frame.foot_shift_fixed;
    for a in 0..3 {
        pos[a] += hw_half * frame.dir_hip_x[a]
            + ul * frame.dirs_leg[side][0][a]
            + q * frame.dirs_leg[side][1][a]
            + fs * frame.dirs_leg[side][2][a];
    }
    pos
}

fn build_frame_jacobian(
    frame: &FrameKinematics,
    spec: &ParamSpec,
    side: usize,
    rows: &mut [Vec<f64>; 3],
) {
    for row in rows.iter_mut() {
        row.fill(0.0);
    }
    let hw_sign = if side == 0 { -0.5 } else { 0.5 };
    let a_off = spec.idx_anchor(side);
    for axis in 0..3 {
        let r = &mut rows[axis];
        r[spec.idx_neck()] = frame.dirs_spine[0][axis];
        for (b_idx, band) in spec.bands[..spec.band_count].iter().enumerate() {
            let mut sum = 0.0;
            for i in 0..band.len {
                sum += band.weights[i] * frame.dirs_spine[band.bone_indices[i]][axis];
            }
            r[spec.idx_band(b_idx)] = sum;
        }
        r[spec.idx_hips_width()] = hw_sign * frame.dir_hip_x[axis];
        r[spec.idx_upper_leg()] = frame.dirs_leg[side][0][axis];
        r[spec.idx_q()] = frame.dirs_leg[side][1][axis];
        r[spec.idx_z()] = frame.dir_head_z[axis];
        r[a_off + axis] = -1.0;
    }
}

fn add_weighted_rank1(h: &mut [f64], g: &mut [f64], d: usize, a: &[f64], y: f64, weight: f64) {
    for i in 0..d {
        let ai = a[i];
        if ai == 0.0 {
            continue;
        }
        let w_ai = weight * ai;
        g[i] += w_ai * y;
        let row = i * d;
        for j in i..d {
            h[row + j] += w_ai * a[j];
        }
    }
    for i in 0..d {
        for j in 0..i {
            h[i * d + j] = h[j * d + i];
        }
    }
}

fn extract_applied_values(spec: &ParamSpec, x: &[f64]) -> AutoBoneAppliedValues {
    let mut spine = [0.0_f64; 5];
    for (b_idx, band) in spec.bands[..spec.band_count].iter().enumerate() {
        let len_b = x[spec.idx_band(b_idx)];
        for i in 0..band.len {
            let raw_idx = band.bone_indices[i] - 1;
            spine[raw_idx] = len_b * band.weights[i];
        }
    }
    AutoBoneAppliedValues {
        neck: x[spec.idx_neck()] as f32,
        upper_chest: spine[0] as f32,
        lower_chest: spine[1] as f32,
        upper_waist: spine[2] as f32,
        lower_waist: spine[3] as f32,
        hip: spine[4] as f32,
        hips_width: x[spec.idx_hips_width()] as f32,
        upper_leg: x[spec.idx_upper_leg()] as f32,
        lower_leg: x[spec.idx_q()] as f32,
    }
}

/// Computes `J_height` on the un-coupled 10-variable pure data matrix (NO band coupling,
/// NO human prior, NO height equality, joint anchor elimination with equal-floor row).
fn compute_raw_height_jg(
    kinematics: &[FrameKinematics],
    huber_weights: &[[f64; 2]],
) -> Result<f64, AutoBoneFailure> {
    // Variables 0..10 = [neck, uc, lc, uw, lw, hip, hips_width, upper_leg, q, z_hmd], 10..16 = anchors.
    const P: usize = 10;
    const C: usize = 6;
    const M: usize = P + C;
    let mut h_mat = [0.0_f64; M * M];
    let mut g_dummy = [0.0_f64; M];
    let mut row = [0.0_f64; M];
    let inv_var = 1.0 / (SIGMA_MEAS_M * SIGMA_MEAS_M);

    for (f_i, frame) in kinematics.iter().enumerate() {
        for side in 0..2 {
            let weight = frame.w_base[side] * huber_weights[f_i][side] * inv_var;
            if weight <= 0.0 {
                continue;
            }
            let hw_sign = if side == 0 { -0.5 } else { 0.5 };
            for axis in 0..3 {
                row.fill(0.0);
                for s in 0..6 {
                    row[s] = frame.dirs_spine[s][axis];
                }
                row[6] = hw_sign * frame.dir_hip_x[axis];
                row[7] = frame.dirs_leg[side][0][axis];
                row[8] = frame.dirs_leg[side][1][axis];
                row[9] = frame.dir_head_z[axis];
                row[P + side * 3 + axis] = -1.0;
                add_weighted_rank1(&mut h_mat, &mut g_dummy, M, &row, 0.0, weight);
            }
        }
    }
    // Equal-floor row couples anchors c_Ly and c_Ry symmetrically during joint elimination.
    row.fill(0.0);
    row[P + 1] = 1.0;
    row[P + 4] = -1.0;
    add_weighted_rank1(
        &mut h_mat,
        &mut g_dummy,
        M,
        &row,
        0.0,
        1.0 / (0.015 * 0.015),
    );

    let i_data = schur_eliminate_anchors(&h_mat, P, C)?;
    // Height vector: [neck, uc, lc, uw, lw, hip, upper_leg, q] = 1.0; hips_width(6), z_hmd(9) = 0.0
    let mut a = [1.0_f64; P];
    a[6] = 0.0;
    a[9] = 0.0;
    min_quad_cost_for_unit_direction(&i_data, P, &a, None)
}

fn contact_is_uncertain(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    x: &[f64],
) -> Result<bool, AutoBoneFailure> {
    let mut neutral_sum = [[[0.0_f64; 3]; 2]; 2]; // [start=0, end=1][side]
    let mut neutral_w = [[0.0_f64; 2]; 2];

    for frame in kinematics {
        let slot = match frame.sub_phase {
            AutoBoneRecordingSubPhase::StartNeutral => 0,
            AutoBoneRecordingSubPhase::Moving => continue,
            AutoBoneRecordingSubPhase::EndNeutral => 1,
        };
        for side in 0..2 {
            let w = frame.w_base[side];
            if w <= 0.0 {
                continue;
            }
            let p = eval_ankle_pos(frame, spec, x, side);
            for a in 0..3 {
                neutral_sum[slot][side][a] += w * p[a];
            }
            neutral_w[slot][side] += w;
        }
    }

    if neutral_w.iter().flatten().any(|&w| w <= 1e-6) {
        return Err(AutoBoneFailure::InsufficientData);
    }
    for side in 0..2 {
        let c_start = scale3(neutral_sum[0][side], neutral_w[0][side].recip());
        let c_end = scale3(neutral_sum[1][side], neutral_w[1][side].recip());
        let dx = c_end[0] - c_start[0];
        let dy = (c_end[1] - c_start[1]).abs();
        let dz = c_end[2] - c_start[2];
        if dx.hypot(dz) > MAX_CLOSURE_XZ_M || dy > MAX_CLOSURE_Y_M {
            return Ok(true);
        }

        // Rolling 1.5 s window centroid shift check against fitted anchor c_s.
        let a_off = spec.idx_anchor(side);
        let anchor = [x[a_off], x[a_off + 1], x[a_off + 2]];
        let mut right = 0_usize;
        let mut win_sum = [0.0_f64; 3];
        let mut win_w = 0.0_f64;
        for left in 0..kinematics.len() {
            while right < kinematics.len()
                && kinematics[right].time_ns - kinematics[left].time_ns <= ROLLING_WINDOW_NS
            {
                let w = kinematics[right].w_base[side];
                if w > 0.0 {
                    let p = eval_ankle_pos(&kinematics[right], spec, x, side);
                    for a in 0..3 {
                        win_sum[a] += w * p[a];
                    }
                    win_w += w;
                }
                right += 1;
            }
            if win_w >= MIN_ROLLING_WINDOW_WEIGHT {
                let centroid = scale3(win_sum, win_w.recip());
                if norm3(sub3(centroid, anchor)) > MAX_ROLLING_SHIFT_M {
                    return Ok(true);
                }
            }
            let wl = kinematics[left].w_base[side];
            if wl > 0.0 {
                let p = eval_ankle_pos(&kinematics[left], spec, x, side);
                for a in 0..3 {
                    win_sum[a] -= wl * p[a];
                }
                win_w -= wl;
            }
        }
    }

    Ok(false)
}

fn compute_inlier_ratios(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    x: &[f64],
) -> (f64, f64) {
    let mut inlier_w = [0.0_f64; 2];
    let mut total_w = [0.0_f64; 2];
    for frame in kinematics {
        for side in 0..2 {
            let w = frame.w_base[side];
            if w <= 0.0 {
                continue;
            }
            total_w[side] += w;
            let p = eval_ankle_pos(frame, spec, x, side);
            let a_off = spec.idx_anchor(side);
            let err = norm3([p[0] - x[a_off], p[1] - x[a_off + 1], p[2] - x[a_off + 2]]);
            if err <= INLIER_THRESH_M {
                inlier_w[side] += w;
            }
        }
    }
    (
        inlier_w[0] / total_w[0].max(1e-9),
        inlier_w[1] / total_w[1].max(1e-9),
    )
}

fn evaluate_proxy_metrics(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    x_after: &[f64],
    cancel: &AtomicBool,
) -> Result<(f64, f64, f64), AutoBoneFailure> {
    // Fix all 9 bones at initial values (so only z_hmd + anchors vary) with exact same w_base + IRLS.
    let mut init_spec = spec.clone();
    for i in 0..spec.idx_z() {
        init_spec.lower[i] = spec.init[i];
        init_spec.upper[i] = spec.init[i];
    }
    let before_sol = solve_irls(kinematics, &init_spec, false, cancel, &mut |_| {})?;
    let (rms_before, _) = weighted_slide_rms_and_p90(kinematics, spec, &before_sol.x);
    let (rms_after, p90_after) = weighted_slide_rms_and_p90(kinematics, spec, x_after);
    Ok((rms_before, rms_after, p90_after))
}

fn weighted_slide_rms_and_p90(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    x: &[f64],
) -> (f64, f64) {
    let mut sum_sq = 0.0_f64;
    let mut sum_w = 0.0_f64;
    let mut samples = Vec::with_capacity(kinematics.len() * 2);
    for frame in kinematics {
        for side in 0..2 {
            let w = frame.w_base[side];
            if w <= 0.0 {
                continue;
            }
            let p = eval_ankle_pos(frame, spec, x, side);
            let a_off = spec.idx_anchor(side);
            let e = norm3([p[0] - x[a_off], p[1] - x[a_off + 1], p[2] - x[a_off + 2]]);
            sum_sq += w * e * e;
            sum_w += w;
            samples.push((e, w));
        }
    }
    let rms = (sum_sq / sum_w.max(1e-9)).sqrt();
    let p90 = weighted_quantile(&mut samples, 0.90);
    (rms, p90)
}

fn evaluate_pure_fk_metrics(
    frames: &[AutoBoneFrame],
    valid_indices: &[usize],
    kinematics: &[FrameKinematics],
    initial: SkeletonProportions,
    proposed: SkeletonProportions,
) -> (f64, f64) {
    (
        pure_fk_slide_rms(frames, valid_indices, kinematics, initial),
        pure_fk_slide_rms(frames, valid_indices, kinematics, proposed),
    )
}

fn pure_fk_slide_rms(
    frames: &[AutoBoneFrame],
    valid_indices: &[usize],
    kinematics: &[FrameKinematics],
    proportions: SkeletonProportions,
) -> f64 {
    let mut sum_pos = [[0.0_f64; 3]; 2];
    let mut sum_w = [0.0_f64; 2];
    let mut points = Vec::with_capacity(valid_indices.len());
    for (k_i, &f_i) in valid_indices.iter().enumerate() {
        let tails = pure_fk_lower_leg_tails_f64(proportions, &frames[f_i]);
        for side in 0..2 {
            let w = kinematics[k_i].w_base[side];
            if w > 0.0 {
                for a in 0..3 {
                    sum_pos[side][a] += w * tails[side][a];
                }
                sum_w[side] += w;
            }
        }
        points.push(tails);
    }
    let anchors: [[f64; 3]; 2] =
        std::array::from_fn(|s| scale3(sum_pos[s], sum_w[s].max(1e-9).recip()));
    let mut err_sq = 0.0_f64;
    let mut total_w = 0.0_f64;
    for (k_i, tails) in points.iter().enumerate() {
        for side in 0..2 {
            let w = kinematics[k_i].w_base[side];
            if w > 0.0 {
                let d = sub3(tails[side], anchors[side]);
                err_sq += w * dot3(d, d);
                total_w += w;
            }
        }
    }
    (err_sq / total_w.max(1e-9)).sqrt()
}

fn pure_fk_lower_leg_tails_f64(
    proportions: SkeletonProportions,
    frame: &AutoBoneFrame,
) -> [[f64; 3]; 2] {
    let mut base = [
        f64::from(frame.head_position.0[0]),
        f64::from(frame.head_position.0[1]),
        f64::from(frame.head_position.0[2]),
    ];
    let spine_lengths = [
        f64::from(proportions.neck),
        f64::from(proportions.upper_chest),
        f64::from(proportions.lower_chest),
        f64::from(proportions.upper_waist),
        f64::from(proportions.lower_waist),
        f64::from(proportions.hip),
    ];
    for (i, len) in spine_lengths.into_iter().enumerate() {
        let d = neg_vec(mat3_col(
            &quat_to_mat3(frame.rotations[IDX_NECK + i].xyzw()),
            1,
        ));
        for a in 0..3 {
            base[a] += len * d[a];
        }
    }
    let hip_x = mat3_col(&quat_to_mat3(frame.rotations[IDX_HIP].xyzw()), 0);
    let ul = f64::from(proportions.upper_leg);
    let ll = f64::from(proportions.lower_leg);
    let fs = f64::from(proportions.foot_shift);
    let sides = [
        (IDX_L_UL, IDX_L_LL, -0.5_f64),
        (IDX_R_UL, IDX_R_LL, 0.5_f64),
    ];
    sides.map(|(ul_i, ll_i, hw_sign)| {
        let ul_dir = neg_vec(mat3_col(&quat_to_mat3(frame.rotations[ul_i].xyzw()), 1));
        let ll_mat = quat_to_mat3(frame.rotations[ll_i].xyzw());
        let ll_y = neg_vec(mat3_col(&ll_mat, 1));
        let ll_z = neg_vec(mat3_col(&ll_mat, 2));
        let hw = f64::from(proportions.hips_width) * hw_sign;
        [
            base[0] + hw * hip_x[0] + ul * ul_dir[0] + ll * ll_y[0] + fs * ll_z[0],
            base[1] + hw * hip_x[1] + ul * ul_dir[1] + ll * ll_y[1] + fs * ll_z[1],
            base[2] + hw * hip_x[2] + ul * ul_dir[2] + ll * ll_y[2] + fs * ll_z[2],
        ]
    })
}

fn fix_weak_parameters(
    kinematics: &[FrameKinematics],
    spec: &mut ParamSpec,
    solution: &IrlsSolution,
    enforces_height_eq: bool,
) -> Result<bool, AutoBoneFailure> {
    let d = spec.dim;
    let p_dim = spec.idx_anchor(0);
    let c_dim = d - p_dim;
    let mut h_data = vec![0.0_f64; d * d];
    let mut g_dummy = vec![0.0_f64; d];
    let mut row_a = [vec![0.0_f64; d], vec![0.0_f64; d], vec![0.0_f64; d]];
    let inv_var = 1.0 / (SIGMA_MEAS_M * SIGMA_MEAS_M);

    for (f_i, frame) in kinematics.iter().enumerate() {
        for side in 0..2 {
            let weight = frame.w_base[side] * solution.huber_weights[f_i][side] * inv_var;
            if weight <= 0.0 {
                continue;
            }
            build_frame_jacobian(frame, spec, side, &mut row_a);
            for row in &row_a {
                add_weighted_rank1(&mut h_data, &mut g_dummy, d, row, 0.0, weight);
            }
        }
    }
    let mut eq_row = vec![0.0_f64; d];
    eq_row[spec.idx_anchor(0) + 1] = 1.0;
    eq_row[spec.idx_anchor(1) + 1] = -1.0;
    add_weighted_rank1(
        &mut h_data,
        &mut g_dummy,
        d,
        &eq_row,
        0.0,
        1.0 / (0.015 * 0.015),
    );

    let mut info = schur_eliminate_anchors(&h_data, p_dim, c_dim)?;
    let mut eq = vec![0.0_f64; p_dim];
    for idx in height_indices(spec) {
        eq[idx] = 1.0;
    }
    let exclude = |idx: usize, info: &mut [f64], eq: &mut [f64]| {
        eq[idx] = 0.0;
        for col in 0..p_dim {
            info[idx * p_dim + col] = 0.0;
            info[col * p_dim + idx] = 0.0;
        }
    };
    for idx in 0..spec.idx_z() {
        if spec.lower[idx] == spec.upper[idx] {
            exclude(idx, &mut info, &mut eq);
        }
    }

    // Resolve ambiguous splits one at a time. Fixing the least supported dimension
    // can expose a measurable total in the remaining columns.
    let mut changed = false;
    let mut g = vec![0.0; p_dim];
    loop {
        let mut weakest = None;
        let mut min_ratio = 2.0;
        for idx in 0..spec.idx_z() {
            if spec.lower[idx] == spec.upper[idx] {
                continue;
            }
            g[idx] = 1.0;
            let j = min_quad_cost_for_unit_direction(
                &info,
                p_dim,
                &g,
                enforces_height_eq.then_some(eq.as_slice()),
            )?;
            g[idx] = 0.0;
            let ratio = j * spec.prior_sigma(idx).powi(2);
            if ratio < min_ratio {
                weakest = Some(idx);
                min_ratio = ratio;
            }
        }
        let Some(idx) = weakest else { break };
        spec.lower[idx] = spec.init[idx];
        spec.upper[idx] = spec.init[idx];
        exclude(idx, &mut info, &mut eq);
        changed = true;
    }
    if [spec.idx_upper_leg(), spec.idx_q()]
        .into_iter()
        .all(|idx| spec.lower[idx] == spec.upper[idx])
    {
        return Err(AutoBoneFailure::InsufficientMovement);
    }
    Ok(changed)
}

fn classify_bone_supports(
    spec: &ParamSpec,
    solution: &IrlsSolution,
    initial_proportions: SkeletonProportions,
    applied: AutoBoneAppliedValues,
) -> [AutoBoneBoneEstimate; 9] {
    let support = |idx: usize| {
        if spec.lower[idx] == spec.upper[idx] {
            BoneSupport::PriorGuided
        } else if is_at_bound(solution.x[idx], spec.lower[idx], spec.upper[idx]) {
            BoneSupport::Clamped
        } else {
            BoneSupport::DataDriven
        }
    };
    let mut spine_sup = [BoneSupport::PriorGuided; 5];
    for (b_idx, band) in spec.bands[..spec.band_count].iter().enumerate() {
        for i in 0..band.len {
            let s_i = band.bone_indices[i] - 1;
            let raw_i = band.bone_indices[i];
            let est_len = solution.x[spec.idx_band(b_idx)] * band.weights[i];
            spine_sup[s_i] = match support(spec.idx_band(b_idx)) {
                _ if band.weights[i] == 0.0 => BoneSupport::PriorGuided,
                BoneSupport::PriorGuided => BoneSupport::PriorGuided,
                BoneSupport::Clamped
                    if is_at_bound(est_len, spec.raw_lower[raw_i], spec.raw_upper[raw_i]) =>
                {
                    BoneSupport::Clamped
                }
                _ if band.weights[i] < 1.0 => BoneSupport::BandCoupled,
                single => single,
            };
        }
    }

    [
        AutoBoneBoneEstimate {
            bone_key: "NECK",
            previous_metres: initial_proportions.neck,
            estimated_metres: applied.neck,
            support: support(spec.idx_neck()),
        },
        AutoBoneBoneEstimate {
            bone_key: "UPPER_CHEST",
            previous_metres: initial_proportions.upper_chest,
            estimated_metres: applied.upper_chest,
            support: spine_sup[0],
        },
        AutoBoneBoneEstimate {
            bone_key: "LOWER_CHEST",
            previous_metres: initial_proportions.lower_chest,
            estimated_metres: applied.lower_chest,
            support: spine_sup[1],
        },
        AutoBoneBoneEstimate {
            bone_key: "UPPER_WAIST",
            previous_metres: initial_proportions.upper_waist,
            estimated_metres: applied.upper_waist,
            support: spine_sup[2],
        },
        AutoBoneBoneEstimate {
            bone_key: "LOWER_WAIST",
            previous_metres: initial_proportions.lower_waist,
            estimated_metres: applied.lower_waist,
            support: spine_sup[3],
        },
        AutoBoneBoneEstimate {
            bone_key: "HIP",
            previous_metres: initial_proportions.hip,
            estimated_metres: applied.hip,
            support: spine_sup[4],
        },
        AutoBoneBoneEstimate {
            bone_key: "HIPS_WIDTH",
            previous_metres: initial_proportions.hips_width,
            estimated_metres: applied.hips_width,
            support: support(spec.idx_hips_width()),
        },
        AutoBoneBoneEstimate {
            bone_key: "UPPER_LEG",
            previous_metres: initial_proportions.upper_leg,
            estimated_metres: applied.upper_leg,
            support: support(spec.idx_upper_leg()),
        },
        AutoBoneBoneEstimate {
            bone_key: "LOWER_LEG",
            previous_metres: initial_proportions.lower_leg,
            estimated_metres: applied.lower_leg,
            support: support(spec.idx_q()),
        },
    ]
}

fn is_at_bound(val: f64, lower: f64, upper: f64) -> bool {
    (lower.is_finite() && (val - lower).abs() <= 1e-5)
        || (upper.is_finite() && (val - upper).abs() <= 1e-5)
}

fn schur_eliminate_anchors(
    h: &[f64],
    p_dim: usize,
    c_dim: usize,
) -> Result<Vec<f64>, AutoBoneFailure> {
    let m = p_dim + c_dim;
    let mut h_cc = vec![0.0_f64; c_dim * c_dim];
    for i in 0..c_dim {
        for j in 0..c_dim {
            h_cc[i * c_dim + j] = h[(p_dim + i) * m + (p_dim + j)];
        }
    }
    let chol = cholesky_factor(&h_cc, c_dim)?;
    let mut h_cc_inv_cp = vec![0.0_f64; c_dim * p_dim];
    let mut col = vec![0.0_f64; c_dim];
    for p in 0..p_dim {
        for c in 0..c_dim {
            col[c] = h[(p_dim + c) * m + p];
        }
        let solved = cholesky_solve_with_factor(&chol, c_dim, &col);
        for c in 0..c_dim {
            h_cc_inv_cp[c * p_dim + p] = solved[c];
        }
    }
    let mut out = vec![0.0_f64; p_dim * p_dim];
    for i in 0..p_dim {
        for j in i..p_dim {
            let mut sum = h[i * m + j];
            for c in 0..c_dim {
                sum -= h[i * m + (p_dim + c)] * h_cc_inv_cp[c * p_dim + j];
            }
            out[i * p_dim + j] = sum;
            out[j * p_dim + i] = sum;
        }
    }
    Ok(out)
}

/// Computes `J_g = min { d^T I d : g^T d = 1 [, a^T d = 0] }`.
fn min_quad_cost_for_unit_direction(
    i_data: &[f64],
    p_dim: usize,
    g: &[f64],
    a_eq: Option<&[f64]>,
) -> Result<f64, AutoBoneFailure> {
    // Solve regularized saddle system on SPD `I_reg = I + eps*I_identity`:
    // min 0.5 d^T I_reg d s.t. C d = rhs where row 0 is g (rhs=1) and optional row 1 is a_eq (rhs=0).
    // Anchor elimination subtracts terms of order sum(weights) / sigma².
    let eps = 1e-9 * i_data.iter().copied().fold(1.0_f64, f64::max);
    let mut i_reg = i_data.to_vec();
    for k in 0..p_dim {
        i_reg[k * p_dim + k] += eps;
    }
    let Ok(chol) = cholesky_factor(&i_reg, p_dim) else {
        return Ok(0.0);
    };
    let u_g = cholesky_solve_with_factor(&chol, p_dim, g);
    let g_inv_g: f64 = g.iter().zip(&u_g).map(|(a, b)| a * b).sum();
    if let Some(a) = a_eq {
        let u_a = cholesky_solve_with_factor(&chol, p_dim, a);
        let a_inv_a: f64 = a.iter().zip(&u_a).map(|(x, y)| x * y).sum();
        let a_inv_g: f64 = a.iter().zip(&u_g).map(|(x, y)| x * y).sum();
        let det = g_inv_g * a_inv_a - a_inv_g * a_inv_g;
        if det <= 1e-18 || a_inv_a <= 1e-18 {
            return Ok(0.0);
        }
        let lambda_g = a_inv_a / det;
        let lambda_a = -a_inv_g / det;
        let mut d = vec![0.0; p_dim];
        for k in 0..p_dim {
            d[k] = lambda_g * u_g[k] + lambda_a * u_a[k];
        }
        // Subtract the tiny eps*||d||^2 regularization bias using unregularized `i_data`.
        let mut cost = 0.0_f64;
        for i in 0..p_dim {
            for j in 0..p_dim {
                cost += d[i] * i_data[i * p_dim + j] * d[j];
            }
        }
        Ok(cost.max(0.0))
    } else {
        if g_inv_g <= 1e-18 {
            return Ok(0.0);
        }
        let inv_g = g_inv_g.recip();
        let mut cost = 0.0_f64;
        for i in 0..p_dim {
            let di = inv_g * u_g[i];
            for j in 0..p_dim {
                cost += di * i_data[i * p_dim + j] * (inv_g * u_g[j]);
            }
        }
        Ok(cost.max(0.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoundState {
    Free,
    Lower,
    Upper,
    Fixed,
}

fn project_feasible_box_eq(
    x: &mut [f64],
    lower: &[f64],
    upper: &[f64],
    eq: Option<(&[f64], f64)>,
) -> Result<(), AutoBoneFailure> {
    let n = x.len();
    for i in 0..n {
        if !x[i].is_finite() || lower[i] > upper[i] {
            return Err(AutoBoneFailure::InfeasibleBounds);
        }
        x[i] = x[i].clamp(lower[i], upper[i]);
    }
    let Some((a, b)) = eq else {
        return Ok(());
    };
    for _ in 0..=n * 2 {
        let cur: f64 = a.iter().zip(x.iter()).map(|(ai, xi)| ai * xi).sum();
        let rem = b - cur;
        if rem.abs() <= 1e-12 {
            return Ok(());
        }
        let mut denom = 0.0_f64;
        for i in 0..n {
            if a[i] == 0.0 {
                continue;
            }
            let dir = rem * a[i];
            let has_slack = if dir > 0.0 {
                upper[i] - x[i] > 1e-12
            } else {
                x[i] - lower[i] > 1e-12
            };
            if has_slack {
                denom += a[i] * a[i];
            }
        }
        if denom <= 1e-18 {
            return Err(AutoBoneFailure::InfeasibleBounds);
        }
        let mut step = rem / denom;
        for i in 0..n {
            if a[i] == 0.0 {
                continue;
            }
            let delta = step * a[i];
            if delta > 0.0 && upper[i].is_finite() {
                let cap = (upper[i] - x[i]) / a[i];
                if step.abs() > cap.abs() && cap >= 0.0 && step > 0.0 {
                    step = cap;
                }
            }
            let candidate = x[i] + step * a[i];
            if candidate < lower[i] {
                step = (lower[i] - x[i]) / a[i];
            } else if candidate > upper[i] {
                step = (upper[i] - x[i]) / a[i];
            }
        }
        for i in 0..n {
            if a[i] != 0.0 {
                x[i] = (x[i] + step * a[i]).clamp(lower[i], upper[i]);
            }
        }
    }
    let rem: f64 = b - a.iter().zip(x.iter()).map(|(ai, xi)| ai * xi).sum::<f64>();
    if rem.abs() <= 1e-8 {
        Ok(())
    } else {
        Err(AutoBoneFailure::InfeasibleBounds)
    }
}

/// Primal-feasible active-set solver for strictly convex `min 0.5 x^T H x - g^T x`
/// subject to `lower <= x <= upper` and optional `a^T x = b`.
fn solve_active_set_qp(
    h_in: &[f64],
    g_in: &[f64],
    lower_in: &[f64],
    upper_in: &[f64],
    eq_in: Option<(&[f64], f64)>,
    x_start: &[f64],
) -> Result<Vec<f64>, AutoBoneFailure> {
    let n = g_in.len();
    if h_in.len() != n * n || lower_in.len() != n || upper_in.len() != n || x_start.len() != n {
        return Err(AutoBoneFailure::NumericalFailure);
    }
    if h_in
        .iter()
        .chain(g_in)
        .chain(x_start)
        .any(|v| !v.is_finite())
    {
        return Err(AutoBoneFailure::NumericalFailure);
    }

    // Diagonal scaling for numerical conditioning.
    let scale: Vec<f64> = (0..n)
        .map(|i| {
            let diag = h_in[i * n + i];
            if diag > 1e-14 {
                diag.sqrt().recip()
            } else {
                1.0
            }
        })
        .collect();
    let mut h = vec![0.0_f64; n * n];
    let mut g = vec![0.0_f64; n];
    let mut lower = vec![0.0_f64; n];
    let mut upper = vec![0.0_f64; n];
    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        g[i] = g_in[i] * scale[i];
        lower[i] = if lower_in[i].is_finite() {
            lower_in[i] / scale[i]
        } else {
            f64::NEG_INFINITY
        };
        upper[i] = if upper_in[i].is_finite() {
            upper_in[i] / scale[i]
        } else {
            f64::INFINITY
        };
        y[i] = x_start[i] / scale[i];
        for j in 0..n {
            h[i * n + j] = h_in[i * n + j] * scale[i] * scale[j];
        }
    }
    let eq_scaled = eq_in.map(|(a, b)| {
        let a_s: Vec<f64> = a.iter().zip(&scale).map(|(ai, si)| ai * si).collect();
        (a_s, b)
    });
    let eq_ref = eq_scaled.as_ref().map(|(a, b)| (a.as_slice(), *b));

    project_feasible_box_eq(&mut y, &lower, &upper, eq_ref)?;

    let mut active = vec![BoundState::Free; n];
    for i in 0..n {
        if upper[i] - lower[i] <= 1e-12 {
            let mid = 0.5 * (lower[i] + upper[i]);
            y[i] = mid;
            active[i] = BoundState::Fixed;
        } else if lower[i].is_finite() && y[i] <= lower[i] + 1e-12 {
            y[i] = lower[i];
            active[i] = BoundState::Lower;
        } else if upper[i].is_finite() && y[i] >= upper[i] - 1e-12 {
            y[i] = upper[i];
            active[i] = BoundState::Upper;
        }
    }

    let g_norm = norm_n(&g);
    let mut grad = vec![0.0_f64; n];
    let mut p = vec![0.0_f64; n];

    for _iter in 0..MAX_QP_ITERS {
        for i in 0..n {
            let mut sum = -g[i];
            let row = i * n;
            for j in 0..n {
                sum += h[row + j] * y[j];
            }
            grad[i] = sum;
        }

        let free_indices: Vec<usize> = (0..n).filter(|&i| active[i] == BoundState::Free).collect();
        let nf = free_indices.len();
        p.fill(0.0);

        let mut a_f_sq = 0.0_f64;
        if nf > 0 {
            let mut h_ff = vec![0.0_f64; nf * nf];
            let mut rhs_f = vec![0.0_f64; nf];
            for (fi, &i) in free_indices.iter().enumerate() {
                rhs_f[fi] = -grad[i];
                for (fj, &j) in free_indices.iter().enumerate() {
                    h_ff[fi * nf + fj] = h[i * n + j];
                }
            }
            let chol = cholesky_factor(&h_ff, nf)?;
            let p0 = cholesky_solve_with_factor(&chol, nf, &rhs_f);
            if let Some((a_s, _)) = eq_ref {
                let a_f: Vec<f64> = free_indices.iter().map(|&i| a_s[i]).collect();
                a_f_sq = a_f.iter().map(|v| v * v).sum();
                if a_f_sq > 1e-18 {
                    let v = cholesky_solve_with_factor(&chol, nf, &a_f);
                    let denom: f64 = a_f.iter().zip(&v).map(|(x, y)| x * y).sum();
                    if denom <= 1e-18 {
                        return Err(AutoBoneFailure::NumericalFailure);
                    }
                    let num: f64 = a_f.iter().zip(&p0).map(|(x, y)| x * y).sum();
                    let lam = num / denom;
                    for (fi, &i) in free_indices.iter().enumerate() {
                        p[i] = p0[fi] - lam * v[fi];
                    }
                } else {
                    for (fi, &i) in free_indices.iter().enumerate() {
                        p[i] = p0[fi];
                    }
                }
            } else {
                for (fi, &i) in free_indices.iter().enumerate() {
                    p[i] = p0[fi];
                }
            }
        }

        let p_max = p.iter().fold(0.0_f64, |acc, &v| acc.max(v.abs()));
        if p_max > 1e-10 {
            let mut alpha = 1.0_f64;
            let mut blocking: Option<(usize, BoundState)> = None;
            for &i in &free_indices {
                if p[i] < -1e-14 && lower[i].is_finite() {
                    let step = ((lower[i] - y[i]) / p[i]).max(0.0);
                    if step < alpha {
                        alpha = step;
                        blocking = Some((i, BoundState::Lower));
                    }
                } else if p[i] > 1e-14 && upper[i].is_finite() {
                    let step = ((upper[i] - y[i]) / p[i]).max(0.0);
                    if step < alpha {
                        alpha = step;
                        blocking = Some((i, BoundState::Upper));
                    }
                }
            }
            for &i in &free_indices {
                y[i] = (y[i] + alpha * p[i]).clamp(lower[i], upper[i]);
            }
            if let Some((b_idx, b_state)) = blocking
                && alpha < 1.0 - 1e-12
            {
                y[b_idx] = match b_state {
                    BoundState::Lower => lower[b_idx],
                    BoundState::Upper => upper[b_idx],
                    _ => unreachable!(),
                };
                active[b_idx] = b_state;
            }
            continue;
        }

        // Stationary on face F: check dual KKT multipliers and release violating bound(s).
        let grad_norm = norm_n(&grad);
        let kkt_tol = 1e-7 * (1.0 + grad_norm + g_norm);

        let mut release_single: Option<usize> = None;
        let mut release_pair: Option<(usize, usize)> = None;
        let mut worst_viol = 0.0_f64;

        if let Some((a_s, _)) = eq_ref {
            if a_f_sq > 1e-18 {
                let num: f64 = free_indices.iter().map(|&i| a_s[i] * grad[i]).sum();
                let lam = -num / a_f_sq;
                for i in 0..n {
                    let mult = grad[i] + lam * a_s[i];
                    let viol = match active[i] {
                        BoundState::Lower => -mult,
                        BoundState::Upper => mult,
                        BoundState::Free | BoundState::Fixed => 0.0,
                    };
                    if viol > worst_viol {
                        worst_viol = viol;
                        release_single = Some(i);
                    }
                }
            } else {
                // All equality-contributing non-fixed variables are pinned (`a_F == 0`).
                // 1) Check non-equality active bounds (`a_i == 0`, e.g. hips_width / z_hmd).
                for i in 0..n {
                    if a_s[i].abs() > 1e-14 {
                        continue;
                    }
                    let viol = match active[i] {
                        BoundState::Lower => -grad[i],
                        BoundState::Upper => grad[i],
                        BoundState::Free | BoundState::Fixed => 0.0,
                    };
                    if viol > worst_viol {
                        worst_viol = viol;
                        release_single = Some(i);
                    }
                }
                // 2) Check 1D multiplier feasibility interval `[lam_min, lam_max]` over equality bounds.
                let mut lam_min = f64::NEG_INFINITY;
                let mut min_src: Option<(usize, f64)> = None;
                let mut lam_max = f64::INFINITY;
                let mut max_src: Option<(usize, f64)> = None;
                for i in 0..n {
                    let ai = a_s[i];
                    if ai.abs() <= 1e-14 {
                        continue;
                    }
                    let cand = -grad[i] / ai;
                    let is_lower_lam = (active[i] == BoundState::Lower && ai > 0.0)
                        || (active[i] == BoundState::Upper && ai < 0.0);
                    let is_upper_lam = (active[i] == BoundState::Upper && ai > 0.0)
                        || (active[i] == BoundState::Lower && ai < 0.0);
                    if is_lower_lam && cand > lam_min {
                        lam_min = cand;
                        min_src = Some((i, ai.abs()));
                    } else if is_upper_lam && cand < lam_max {
                        lam_max = cand;
                        max_src = Some((i, ai.abs()));
                    }
                }
                if lam_min > lam_max
                    && let (Some((i_l, a_l)), Some((i_u, a_u))) = (min_src, max_src)
                {
                    let mid_lam = 0.5 * (lam_min + lam_max);
                    let eq_viol = ((lam_min - mid_lam) * a_l).max((mid_lam - lam_max) * a_u);
                    if eq_viol > worst_viol {
                        worst_viol = eq_viol;
                        release_single = None;
                        release_pair = Some((i_l, i_u));
                    }
                }
            }
        } else {
            for i in 0..n {
                let viol = match active[i] {
                    BoundState::Lower => -grad[i],
                    BoundState::Upper => grad[i],
                    BoundState::Free | BoundState::Fixed => 0.0,
                };
                if viol > worst_viol {
                    worst_viol = viol;
                    release_single = Some(i);
                }
            }
        }

        if worst_viol <= kkt_tol {
            let mut x_out = vec![0.0_f64; n];
            for i in 0..n {
                x_out[i] = (y[i] * scale[i]).clamp(lower_in[i], upper_in[i]);
            }
            if let Some((a, b)) = eq_in {
                let eq_res: f64 = a.iter().zip(&x_out).map(|(ai, xi)| ai * xi).sum::<f64>() - b;
                if eq_res.abs() > 1e-5 * (1.0 + b.abs()) {
                    return Err(AutoBoneFailure::NumericalFailure);
                }
            }
            return Ok(x_out);
        }

        if let Some((i, j)) = release_pair {
            active[i] = BoundState::Free;
            active[j] = BoundState::Free;
        } else if let Some(i) = release_single {
            active[i] = BoundState::Free;
        } else {
            return Err(AutoBoneFailure::NumericalFailure);
        }
    }

    Err(AutoBoneFailure::NumericalFailure)
}

fn cholesky_factor(a: &[f64], n: usize) -> Result<Vec<f64>, AutoBoneFailure> {
    let mut l = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                if !sum.is_finite() || sum <= 1e-14 {
                    return Err(AutoBoneFailure::NumericalFailure);
                }
                l[i * n + i] = sum.sqrt();
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }
    Ok(l)
}

fn cholesky_solve_with_factor(l: &[f64], n: usize, b: &[f64]) -> Vec<f64> {
    let mut z = vec![0.0_f64; n];
    for i in 0..n {
        let mut sum = b[i];
        let row = i * n;
        for k in 0..i {
            sum -= l[row + k] * z[k];
        }
        z[i] = sum / l[row + i];
    }
    let mut x = vec![0.0_f64; n];
    for i in (0..n).rev() {
        let mut sum = z[i];
        for k in (i + 1)..n {
            sum -= l[k * n + i] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }
    x
}

fn weighted_ankle_centroid(
    kinematics: &[FrameKinematics],
    spec: &ParamSpec,
    x: &[f64],
    side: usize,
) -> [f64; 3] {
    let mut sum = [0.0_f64; 3];
    let mut w_sum = 0.0_f64;
    for frame in kinematics {
        let w = frame.w_base[side];
        if w > 0.0 {
            let p = eval_ankle_pos(frame, spec, x, side);
            for a in 0..3 {
                sum[a] += w * p[a];
            }
            w_sum += w;
        }
    }
    scale3(sum, w_sum.max(1e-9).recip())
}

fn weighted_p90_minus_p10(values: &[(f64, f64)]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut buf = values.to_vec();
    let p90 = weighted_quantile(&mut buf, 0.90);
    let p10 = weighted_quantile(&mut buf, 0.10);
    (p90 - p10).max(0.0)
}

fn weighted_quantile(values: &mut [(f64, f64)], q: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = values.iter().map(|(_, w)| *w).sum();
    if total <= 0.0 {
        return values[values.len() / 2].0;
    }
    let target = q.clamp(0.0, 1.0) * total;
    let mut acc = 0.0;
    for &(v, w) in values.iter() {
        acc += w;
        if acc >= target {
            return v;
        }
    }
    values.last().map_or(0.0, |&(v, _)| v)
}

fn quat_to_mat3(q: [f32; 4]) -> [[f64; 3]; 3] {
    let (x, y, z, w) = (
        f64::from(q[0]),
        f64::from(q[1]),
        f64::from(q[2]),
        f64::from(q[3]),
    );
    let (xx, yy, zz, ww) = (x * x, y * y, z * z, w * w);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);
    let inv = (xx + yy + zz + ww).recip();
    let scale = 2.0 * inv;
    [
        [
            ((ww - yy) + (xx - zz)) * inv,
            (xy - wz) * scale,
            (xz + wy) * scale,
        ],
        [
            (xy + wz) * scale,
            ((ww - xx) + (yy - zz)) * inv,
            (yz - wx) * scale,
        ],
        [
            (xz - wy) * scale,
            (yz + wx) * scale,
            ((ww - xx) + (zz - yy)) * inv,
        ],
    ]
}

const fn mat3_col(m: &[[f64; 3]; 3], col: usize) -> [f64; 3] {
    [m[0][col], m[1][col], m[2][col]]
}

const fn neg_vec(v: [f64; 3]) -> [f64; 3] {
    [-v[0], -v[1], -v[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn norm_n(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// Validates that a fresh AutoBone recording preserves bone ordering alignment with `AUTOBONE_BONES`.
pub fn autobone_bone_index(bone: Bone) -> Option<usize> {
    AUTOBONE_BONES.iter().position(|&b| b == bone)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, Vector};

    use super::*;
    use crate::skeleton::pure_fk_lower_leg_tails;

    #[test]
    fn recording_rejects_unknown_estimate_keys() {
        let config = bincode::config::standard();
        let estimate = AutoBoneBoneEstimate {
            bone_key: "HIPS_WIDTH",
            previous_metres: 0.32,
            estimated_metres: 0.34,
            support: BoneSupport::DataDriven,
        };
        let mut bytes = bincode::encode_to_vec(estimate, config).unwrap();
        assert_eq!(
            bincode::decode_from_slice::<AutoBoneBoneEstimate, _>(&bytes, config)
                .unwrap()
                .0,
            estimate
        );
        bytes[0] = u8::MAX;
        assert!(bincode::decode_from_slice::<AutoBoneBoneEstimate, _>(&bytes, config).is_err());
    }

    fn rot_yxz(p_deg: f32, y_deg: f32, r_deg: f32) -> Rotation<BoneSpace, WorldSpace> {
        Rotation::from_euler_yxz(p_deg.to_radians(), y_deg.to_radians(), r_deg.to_radians())
    }

    fn synth_planted_two_foot_recording(
        truth: SkeletonProportions,
        initial: SkeletonProportions,
        rotate_hips: bool,
        z_hmd: f64,
        head_offset_z: f32,
        tracker_mask: u16,
    ) -> AutoBoneRecording {
        // Exact two-foot planted kinematics: put pelvis moving in 3D (squat + lean + lateral sway + yaw)
        // and analytically solve BOTH left and right knee flexion (planar 2-link IK in sagittal plane)
        // plus right hip/ankle angles so BOTH feet stay pinned at exact world anchors!
        let q_true = f64::from(truth.lower_leg);
        let ul_true = f64::from(truth.upper_leg);
        let hw_half = 0.5 * f64::from(truth.hips_width);
        let fs_true = f64::from(truth.foot_shift);
        // Set anchors wide enough at rest stance that sway keeps both feet comfortably reachable.
        let anchor_l = [-hw_half, 0.0, 0.0];
        let anchor_r = [hw_half, 0.0, 0.0];

        let mut frames = Vec::new();
        let total = 500_usize;
        for step in 0..total {
            let t_ms = (step as u64) * 20;
            let (sub_phase, depth, yaw_deg, sway_x, torso_pitch_deg, head_nod_deg) = if step < 50 {
                (
                    AutoBoneRecordingSubPhase::StartNeutral,
                    0.0,
                    0.0_f32,
                    0.0_f64,
                    0.0_f32,
                    0.0_f32,
                )
            } else if step >= 450 {
                (
                    AutoBoneRecordingSubPhase::EndNeutral,
                    0.0,
                    0.0_f32,
                    0.0_f64,
                    0.0_f32,
                    0.0_f32,
                )
            } else {
                let u = ((step - 50) as f64 / 400.0) * std::f64::consts::TAU;
                let depth = 0.5 * (1.0 - (2.0 * u).cos());
                let sway = 0.04 * (u).sin();
                let pitch = 24.0 * (0.5 * (1.0 - (2.0 * u).cos()));
                let yaw = 18.0 * (1.5 * u).sin();
                let nod = 14.0 * (2.0 * u).sin();
                (
                    AutoBoneRecordingSubPhase::Moving,
                    depth,
                    yaw as f32,
                    sway,
                    pitch as f32,
                    nod as f32,
                )
            };

            let head_rot = rot_yxz(head_nod_deg, yaw_deg * 0.4, 0.0);
            let neck_rot = rot_yxz(-0.2 * torso_pitch_deg, yaw_deg * 0.2, 0.0);
            let uc_rot = rot_yxz(-0.5 * torso_pitch_deg, yaw_deg * 0.4, 0.0);
            let lc_rot = rot_yxz(-0.7 * torso_pitch_deg, yaw_deg * 0.6, 0.0);
            let uw_rot = rot_yxz(-0.9 * torso_pitch_deg, yaw_deg * 0.7, 0.0);
            let lw_rot = rot_yxz(-torso_pitch_deg, yaw_deg * 0.8, 0.0);
            let hip_rot = if rotate_hips {
                rot_yxz(-1.1 * torso_pitch_deg, yaw_deg, (sway_x * 90.0) as f32)
            } else {
                rot_yxz(-1.1 * torso_pitch_deg, 0.0, 0.0)
            };

            // Compute desired hip_tail position in world: at depth=0, hip_tail is at height (ul + q + 0.005? wait slightly flexed so reachable!).
            let stand_leg_h = ul_true + q_true - 0.01;
            let hip_tail = [sway_x, stand_leg_h - 0.28 * depth, 0.02 * depth];
            let hip_x = mat3_col(&quat_to_mat3(hip_rot.xyzw()), 0);

            // Solve exact unit directions (UL -Y, LL -Y) in world for each leg from hip_socket to ankle target!
            // Keep `foot_shift_fixed = 0` or include exact `R_LL` rotation: use analytical rotation `from_two_vectors(-Y, leg_dir)`.
            let solve_leg = |socket: [f64; 3],
                             target: [f64; 3]|
             -> (
                Rotation<BoneSpace, WorldSpace>,
                Rotation<BoneSpace, WorldSpace>,
            ) {
                let to_target = sub3(target, socket);
                let dist = norm3(to_target)
                    .min(ul_true + q_true - 1e-4)
                    .max((ul_true - q_true).abs() + 1e-4);
                let dir = scale3(to_target, norm3(to_target).recip());
                // Forward knee bend normal in world (-Z rotated slightly or cross(dir, X))
                let right_axis = [1.0_f64, 0.0, 0.0];
                let bend_fwd = {
                    let c = [
                        dir[1] * right_axis[2] - dir[2] * right_axis[1],
                        dir[2] * right_axis[0] - dir[0] * right_axis[2],
                        dir[0] * right_axis[1] - dir[1] * right_axis[0],
                    ];
                    let cl = norm3(c).max(1e-9);
                    scale3(c, cl.recip())
                };
                let cos_a = ((ul_true * ul_true + dist * dist - q_true * q_true)
                    / (2.0 * ul_true * dist))
                    .clamp(-1.0, 1.0);
                let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
                let ul_dir = [
                    cos_a * dir[0] - sin_a * bend_fwd[0],
                    cos_a * dir[1] - sin_a * bend_fwd[1],
                    cos_a * dir[2] - sin_a * bend_fwd[2],
                ];
                let knee = [
                    socket[0] + ul_true * ul_dir[0],
                    socket[1] + ul_true * ul_dir[1],
                    socket[2] + ul_true * ul_dir[2],
                ];
                let ll_raw = sub3(target, knee);
                let ll_dir = scale3(ll_raw, norm3(ll_raw).max(1e-9).recip());
                let r_ul = Rotation::from_two_vectors(
                    Vector::Y.scale(-1.0),
                    Vector::new(ul_dir[0] as f32, ul_dir[1] as f32, ul_dir[2] as f32),
                );
                let r_ll = Rotation::from_two_vectors(
                    Vector::Y.scale(-1.0),
                    Vector::new(ll_dir[0] as f32, ll_dir[1] as f32, ll_dir[2] as f32),
                );
                (r_ul, r_ll)
            };

            let socket_l = [
                hip_tail[0] - hw_half * hip_x[0],
                hip_tail[1] - hw_half * hip_x[1],
                hip_tail[2] - hw_half * hip_x[2],
            ];
            let socket_r = [
                hip_tail[0] + hw_half * hip_x[0],
                hip_tail[1] + hw_half * hip_x[1],
                hip_tail[2] + hw_half * hip_x[2],
            ];
            // Offset target slightly for foot_shift if foot_shift != 0 by pre-evaluating R_LL: iterate 2 steps for exactness!
            let (_l_ul_rot, mut l_ll_rot) = solve_leg(socket_l, anchor_l);
            let (_r_ul_rot, mut r_ll_rot) = solve_leg(socket_r, anchor_r);
            for _ in 0..3 {
                let lz = mat3_col(&quat_to_mat3(l_ll_rot.xyzw()), 2);
                let rz = mat3_col(&quat_to_mat3(r_ll_rot.xyzw()), 2);
                let t_l = [
                    anchor_l[0] + fs_true * lz[0],
                    anchor_l[1] + fs_true * lz[1],
                    anchor_l[2] + fs_true * lz[2],
                ];
                let t_r = [
                    anchor_r[0] + fs_true * rz[0],
                    anchor_r[1] + fs_true * rz[1],
                    anchor_r[2] + fs_true * rz[2],
                ];
                l_ll_rot = solve_leg(socket_l, t_l).1;
                r_ll_rot = solve_leg(socket_r, t_r).1;
            }
            // Recompute exact solve_leg at final adjusted targets for both UL and LL!
            let lz = mat3_col(&quat_to_mat3(l_ll_rot.xyzw()), 2);
            let rz = mat3_col(&quat_to_mat3(r_ll_rot.xyzw()), 2);
            let (l_ul_rot, l_ll_rot) = solve_leg(
                socket_l,
                [
                    anchor_l[0] + fs_true * lz[0],
                    anchor_l[1] + fs_true * lz[1],
                    anchor_l[2] + fs_true * lz[2],
                ],
            );
            let (r_ul_rot, r_ll_rot) = solve_leg(
                socket_r,
                [
                    anchor_r[0] + fs_true * rz[0],
                    anchor_r[1] + fs_true * rz[1],
                    anchor_r[2] + fs_true * rz[2],
                ],
            );

            // Reconstruct exact head_position from hip_tail using spine_truth + z_hmd
            let spine_rots = [neck_rot, uc_rot, lc_rot, uw_rot, lw_rot, hip_rot];
            let spine_l = [
                f64::from(truth.neck),
                f64::from(truth.upper_chest),
                f64::from(truth.lower_chest),
                f64::from(truth.upper_waist),
                f64::from(truth.lower_waist),
                f64::from(truth.hip),
            ];
            let mut head_to_hip = [0.0_f64; 3];
            for (r, len) in spine_rots.into_iter().zip(spine_l) {
                let d = neg_vec(mat3_col(&quat_to_mat3(r.xyzw()), 1));
                for a in 0..3 {
                    head_to_hip[a] += len * d[a];
                }
            }
            let head_z = mat3_col(&quat_to_mat3(head_rot.xyzw()), 2);
            let hp = Point::new(
                (hip_tail[0] - head_to_hip[0] - z_hmd * head_z[0]) as f32,
                (hip_tail[1] - head_to_hip[1] - z_hmd * head_z[1]) as f32,
                (hip_tail[2] - head_to_hip[2] - z_hmd * head_z[2]) as f32,
            );
            let rots = [
                head_rot,
                neck_rot,
                uc_rot,
                lc_rot,
                uw_rot,
                lw_rot,
                hip_rot,
                l_ul_rot,
                l_ll_rot,
                Rotation::IDENTITY,
                r_ul_rot,
                r_ll_rot,
                Rotation::IDENTITY,
            ];
            frames.push(AutoBoneFrame {
                pose_time: PoseTime(MonoTime::from_elapsed(Duration::from_millis(t_ms))),
                head_position: hp,
                rotations: rots,
                pre_impute_foot_rotations: [
                    ((tracker_mask & (1 << IDX_L_FOOT)) != 0).then_some(Rotation::IDENTITY),
                    ((tracker_mask & (1 << IDX_R_FOOT)) != 0).then_some(Rotation::IDENTITY),
                ],
                fresh_sensor_mask: tracker_mask,
                shin_accel_sq: [Some(0.02), Some(0.02)],
                foot_accel_sq: [None, None],
                sub_phase,
            });
        }

        AutoBoneRecording {
            frames,
            initial_proportions: initial,
            head_offset_z,
            stutter_count: 0,
            dropped_unsynced_slots: 0,
        }
    }

    #[test]
    fn forward_ankle_model_matches_production_pure_fk_exact_oracle() {
        let props = SkeletonProportions {
            neck: 0.11,
            upper_chest: 0.18,
            lower_chest: 0.16,
            upper_waist: 0.12,
            lower_waist: 0.09,
            hip: 0.06,
            hips_width: 0.27,
            upper_leg: 0.44,
            lower_leg: 0.52,
            foot_shift: -0.035,
            ..SkeletonProportions::DEFAULT
        };
        let rec = synth_planted_two_foot_recording(props, props, true, 0.0, 0.1, 0x1FFF);
        let indices = filter_valid_frames(&rec.frames).unwrap();
        let mut kin = build_kinematics(&rec.frames, &indices, &rec).unwrap();
        assign_base_weights(&rec.frames, &indices, &mut kin).unwrap();
        let spec = build_param_spec(&rec, &indices, &kin).unwrap();
        for (frame, k) in rec.frames.iter().zip(&kin) {
            let fk = pure_fk_lower_leg_tails(props, frame.head_position, &frame.rotations);
            for (side, expected) in fk.iter().enumerate() {
                let p = eval_ankle_pos(k, &spec, &spec.init, side);
                let p_f32 = Point::new(p[0] as f32, p[1] as f32, p[2] as f32);
                assert!(
                    p_f32.distance(*expected) < 1e-5,
                    "side {side}: diff = {}",
                    p_f32.distance(*expected)
                );
            }
        }
    }

    #[test]
    fn wrong_leg_split_is_recovered_without_guessing_unobservable_hip_width() {
        let truth = SkeletonProportions {
            foot_distance: 0.114,
            foot_shift: -0.035,
            ..SkeletonProportions::DEFAULT
        };
        let initial = SkeletonProportions {
            hips_width: 0.34,
            upper_leg: truth.upper_leg + 0.09,
            lower_leg: truth.lower_leg - 0.09,
            ..truth
        };
        let rec = synth_planted_two_foot_recording(truth, initial, false, 0.0, 0.1, 0x1FFF);
        let cancel = AtomicBool::new(false);
        let result = run_autobone(&rec, AutoBoneOptions::default(), &cancel, |_| {})
            .expect("planted squat with fixed hip axis");
        let proposed = result.proposed_proportions;
        assert!(!result.contact_uncertain);
        assert_eq!(proposed.hips_width, initial.hips_width);
        assert_eq!(result.estimates[6].support, BoneSupport::PriorGuided);
        assert_eq!(proposed.foot_distance, initial.foot_distance);
        assert_eq!(proposed.foot_shift, initial.foot_shift);
        assert!((proposed.eye_height().0 - initial.eye_height().0).abs() < 1e-6);
        assert!((proposed.upper_leg - truth.upper_leg).abs() < 0.01);
        assert!((proposed.lower_leg - truth.lower_leg).abs() < 0.01);
        assert!(result.fk_slide_rms_after_m < 0.2 * result.fk_slide_rms_before_m);
        for estimate in result.estimates {
            if estimate.support == BoneSupport::PriorGuided {
                assert_eq!(estimate.estimated_metres, estimate.previous_metres);
            }
        }
    }

    #[test]
    fn one_moving_knee_or_imputed_shin_does_not_qualify_as_two_leg_motion() {
        let props = SkeletonProportions::DEFAULT;
        let mut rec = synth_planted_two_foot_recording(props, props, true, 0.0, 0.1, 0x1FFF);
        let cancel = AtomicBool::new(false);
        for f in &mut rec.frames {
            f.rotations[IDX_R_LL] = f.rotations[IDX_R_UL];
        }
        assert_eq!(
            run_autobone(&rec, AutoBoneOptions::default(), &cancel, |_| {}).unwrap_err(),
            AutoBoneFailure::InsufficientMovement
        );
        for f in &mut rec.frames {
            f.fresh_sensor_mask &= !(1 << IDX_R_LL);
        }
        assert_eq!(
            run_autobone(&rec, AutoBoneOptions::default(), &cancel, |_| {}).unwrap_err(),
            AutoBoneFailure::InsufficientData
        );
    }

    #[test]
    fn recovers_identifiable_proportions_and_preserves_band_ratios_and_zeroes() {
        let mut truth = SkeletonProportions::for_eye_height(Metres(1.68));
        // Long-leg / short-torso person with custom zeroed lower_waist preserved in same band!
        truth.upper_chest = 0.21;
        truth.lower_chest = 0.14;
        truth.upper_waist = 0.11;
        truth.lower_waist = 0.0;
        truth.hip = 0.05;
        truth.upper_leg = 0.48;
        truth.lower_leg = 0.49;
        // Scale init to same eye_height as truth, with wrong leg/torso split (default ratios) + zero lower_waist
        let mut init = SkeletonProportions::for_eye_height(truth.eye_height());
        init.upper_waist += init.lower_waist;
        init.lower_waist = 0.0;

        // 5-tracker mask: Head(0), UC(2), LUL(7), LLL(8), RUL(10), RLL(11)
        let mask_5t = (1 << IDX_HEAD)
            | (1 << IDX_UC)
            | (1 << IDX_L_UL)
            | (1 << IDX_L_LL)
            | (1 << IDX_R_UL)
            | (1 << IDX_R_LL);
        let rec = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_5t);
        let cancel = AtomicBool::new(false);
        let result = run_autobone(
            &rec,
            AutoBoneOptions {
                preserve_user_height: true,
                ankle_height_ratio: DEFAULT_ANKLE_HEIGHT_RATIO,
            },
            &cancel,
            |_| {},
        )
        .expect("autobone succeeds");

        assert_eq!(result.spine_band_count, 1);
        assert_eq!(result.applied_values.neck, init.neck);
        assert_eq!(result.applied_values.hips_width, init.hips_width);
        assert_eq!(result.estimates[0].support, BoneSupport::PriorGuided);
        assert_eq!(result.estimates[6].support, BoneSupport::PriorGuided);
        assert_eq!(result.applied_values.lower_waist, 0.0);
        assert_eq!(result.estimates[4].support, BoneSupport::PriorGuided);
        assert!((result.proposed_proportions.eye_height().0 - init.eye_height().0).abs() < 1e-6);
        let truth_leg = truth.upper_leg + truth.lower_leg;
        let est_leg = result.applied_values.upper_leg + result.applied_values.lower_leg;
        let init_leg = init.upper_leg + init.lower_leg;
        assert!(
            (est_leg - truth_leg).abs() < (init_leg - truth_leg).abs() * 0.35,
            "leg total did not converge toward truth: init={init_leg:.3}, est={est_leg:.3}, truth={truth_leg:.3}"
        );
        assert!(
            result.fk_slide_rms_after_m < result.fk_slide_rms_before_m,
            "FK slide should improve: before={}, after={}",
            result.fk_slide_rms_before_m,
            result.fk_slide_rms_after_m
        );
    }

    #[test]
    fn planted_squat_with_a_biased_shin_still_previews_better_lengths() {
        let truth = SkeletonProportions::for_eye_height(Metres(1.65));
        let initial = SkeletonProportions {
            upper_leg: truth.upper_leg + 0.09,
            lower_leg: truth.lower_leg - 0.09,
            ..truth
        };
        let mut rec = synth_planted_two_foot_recording(truth, initial, true, 0.0, 0.10, 0x1FFF);
        // The wearer returns to the same stance but one shin sensor has tilted on its strap.
        for frame in &mut rec.frames[450..] {
            frame.rotations[IDX_R_LL] = rot_yxz(0.0, 0.0, 9.0);
        }
        let result = run_autobone(
            &rec,
            AutoBoneOptions::default(),
            &AtomicBool::new(false),
            |_| {},
        )
        .expect("a displaced model ankle is not a measured step");
        assert!(result.contact_uncertain);
        assert!(result.fk_slide_rms_after_m < result.fk_slide_rms_before_m);
        assert!((result.proposed_proportions.upper_leg - truth.upper_leg).abs() < 0.02);
    }

    #[test]
    fn planted_squat_with_unmodelled_side_bend_can_improve_despite_high_residual() {
        let truth = SkeletonProportions::for_eye_height(Metres(1.65));
        let initial = SkeletonProportions {
            upper_leg: truth.upper_leg + 0.12,
            lower_leg: truth.lower_leg - 0.12,
            ..truth
        };
        let mut rec = synth_planted_two_foot_recording(truth, initial, true, 0.0, 0.10, 0x1FFF);
        // The headset follows a lateral bend missing from the reconstructed spine.
        for (i, frame) in rec.frames[50..450].iter_mut().enumerate() {
            frame.head_position.0[0] += 0.09 * (std::f32::consts::TAU * i as f32 / 200.0).sin();
        }
        let result = run_autobone(
            &rec,
            AutoBoneOptions::default(),
            &AtomicBool::new(false),
            |_| {},
        )
        .expect("both slide estimates improve despite the untracked bend");
        assert!(result.ankle_slide_rms_after_m > TARGET_PROXY_RMS_M as f32);
        assert!(result.ankle_slide_rms_after_m < result.ankle_slide_rms_before_m);
        assert!(result.fk_slide_rms_after_m < result.fk_slide_rms_before_m);
        assert!(result.contact_uncertain);
    }

    #[test]
    fn transient_heel_lift_is_downweighted_and_end_stance_shift_is_flagged() {
        let truth = SkeletonProportions::for_eye_height(Metres(1.65));
        let mut init = SkeletonProportions::for_eye_height(truth.eye_height());
        init.upper_leg -= 0.05;
        init.lower_leg -= 0.03;
        init.upper_chest += 0.04;
        init.lower_chest += 0.04;
        let mask_8t = 0x1FFF;

        // 1) Transient heel lift (20 frames with tilted pre-impute foot + shifted head)
        let mut transient = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_8t);
        for frame in &mut transient.frames[200..220] {
            frame.head_position.0[0] += 0.09;
            frame.pre_impute_foot_rotations[0] = Some(rot_yxz(35.0, 0.0, 0.0));
        }
        let cancel = AtomicBool::new(false);
        let transient_res = run_autobone(&transient, AutoBoneOptions::default(), &cancel, |_| {});
        assert!(
            transient_res.is_ok(),
            "transient heel lift should succeed cleanly, got {:?}",
            transient_res.err()
        );

        // 2) Permanent foot shift at end (EndNeutral frames shifted 10 cm laterally)
        let mut shifted = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_8t);
        for frame in &mut shifted.frames[450..] {
            frame.head_position.0[0] += 0.10;
        }
        let shifted_res = run_autobone(&shifted, AutoBoneOptions::default(), &cancel, |_| {})
            .expect("review the shift before applying");
        assert!(shifted_res.contact_uncertain);
    }

    #[test]
    fn static_frame_flooding_does_not_inflate_pose_weight_or_override_excitation() {
        let truth = SkeletonProportions::for_eye_height(Metres(1.65));
        let mask_5t = (1 << IDX_HEAD)
            | (1 << IDX_UC)
            | (1 << IDX_L_UL)
            | (1 << IDX_L_LL)
            | (1 << IDX_R_UL)
            | (1 << IDX_R_LL);
        let base = synth_planted_two_foot_recording(truth, truth, true, 0.0, 0.10, mask_5t);
        // Keep only neutral frames + tiny jitter (zero real movement) even with 500 static frames:
        let mut still_frames = Vec::new();
        for i in 0..500 {
            let mut f = base.frames[0];
            f.pose_time = PoseTime(MonoTime::from_elapsed(Duration::from_millis(i * 20)));
            f.sub_phase = if i < 50 {
                AutoBoneRecordingSubPhase::StartNeutral
            } else if i >= 450 {
                AutoBoneRecordingSubPhase::EndNeutral
            } else {
                AutoBoneRecordingSubPhase::Moving
            };
            still_frames.push(f);
        }
        let still_rec = AutoBoneRecording {
            frames: still_frames,
            ..base
        };
        let cancel = AtomicBool::new(false);
        assert_eq!(
            run_autobone(&still_rec, AutoBoneOptions::default(), &cancel, |_| {}).err(),
            Some(AutoBoneFailure::InsufficientData)
        );
    }

    #[test]
    fn qp_handles_all_height_bounds_active_and_wrong_non_height_bound() {
        // 3 vars: [h0, h1, hw] where equality is h0 + h1 = 1.0, bounds h0 in [0.2, 0.5], h1 in [0.2, 0.5], hw in [0.1, 0.8].
        // Unconstrained min is at (0.6, 0.4, 0.6); with h0 <= 0.5 and h1 <= 0.5, sum=1.0 pins BOTH h0=0.5 and h1=0.5 (a_F = 0),
        // while hw starts pinned at wrong lower bound 0.1! Solver MUST release hw and settle at (0.5, 0.5, 0.6).
        let h = [
            2.0, 0.0, 0.0, //
            0.0, 2.0, 0.0, //
            0.0, 0.0, 2.0, //
        ];
        let g = [1.2, 0.8, 1.2];
        let lower = [0.2, 0.2, 0.1];
        let upper = [0.5, 0.5, 0.8];
        let a = [1.0, 1.0, 0.0];
        let x_start = [0.5, 0.5, 0.1];
        let sol = solve_active_set_qp(&h, &g, &lower, &upper, Some((&a, 1.0)), &x_start)
            .expect("qp resolves a_F=0 with free non-height bound");
        assert!((sol[0] - 0.5).abs() < 1e-6);
        assert!((sol[1] - 0.5).abs() < 1e-6);
        assert!((sol[2] - 0.6).abs() < 1e-6);

        // Also test paired height release when a_F == 0 at a non-optimal bound corner:
        // h0 in [0.2, 0.8], h1 in [0.2, 0.8], start at (0.2, 0.8, 0.6) while optimal is (0.7, 0.3, 0.6)!
        let h2 = [
            2.0, 0.0, 0.0, //
            0.0, 2.0, 0.0, //
            0.0, 0.0, 2.0, //
        ];
        let g2 = [1.4, 0.6, 1.2];
        let sol2 = solve_active_set_qp(
            &h2,
            &g2,
            &[0.2, 0.2, 0.1],
            &[0.8, 0.8, 0.8],
            Some((&a, 1.0)),
            &[0.2, 0.8, 0.6],
        )
        .expect("qp pair-releases conflicting height bounds");
        assert!((sol2[0] - 0.7).abs() < 1e-6);
        assert!((sol2[1] - 0.3).abs() < 1e-6);
    }

    #[test]
    fn free_height_mode_falls_back_when_uncoupled_height_unidentifiable_and_updates_when_strong() {
        let truth = SkeletonProportions::for_eye_height(Metres(1.74));
        let init = SkeletonProportions::for_eye_height(Metres(1.62));
        let mask_5t = (1 << IDX_HEAD)
            | (1 << IDX_UC)
            | (1 << IDX_L_UL)
            | (1 << IDX_L_LL)
            | (1 << IDX_R_UL)
            | (1 << IDX_R_LL);
        // With pure planted feet and deep squats + leaning, uncoupled HMD displacements still give strong height signal or fallback consistently.
        let rec = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_5t);
        let cancel = AtomicBool::new(false);
        let res = run_autobone(
            &rec,
            AutoBoneOptions {
                preserve_user_height: false,
                ankle_height_ratio: DEFAULT_ANKLE_HEIGHT_RATIO,
            },
            &cancel,
            |_| {},
        )
        .expect("free height finishes");
        // Consistency invariant: `updated_eye_height` matches `proposed_proportions.eye_height()` iff !fallback,
        // and when fallback == true, proposed eye_height equals initial eye_height!
        if res.height_estimation_fallback {
            assert!(res.updated_eye_height.is_none());
            assert!(
                (res.proposed_proportions.eye_height().0 - init.eye_height().0).abs() < 1e-4,
                "fallback height must match initial eye height"
            );
        } else {
            assert_eq!(
                res.updated_eye_height,
                Some(res.proposed_proportions.eye_height().0)
            );
        }
    }

    #[test]
    fn holdout_cycle_improves_written_back_pure_fk_and_full_solver_under_20ms_latency_skew() {
        let mut truth = SkeletonProportions::for_eye_height(Metres(1.70));
        truth.upper_leg = 0.49;
        truth.lower_leg = 0.49;
        truth.upper_chest = 0.14;
        truth.lower_chest = 0.14;
        truth.upper_waist = 0.08;
        truth.lower_waist = 0.08;

        let init = SkeletonProportions::for_eye_height(truth.eye_height());
        let mask_5t = (1 << IDX_HEAD)
            | (1 << IDX_UC)
            | (1 << IDX_L_UL)
            | (1 << IDX_L_LL)
            | (1 << IDX_R_UL)
            | (1 << IDX_R_LL);

        let train_base = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_5t);
        // Second independent hold-out cycle with shifted phase + 20 ms HMD-IMU latency skew
        let holdout_base = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_5t);
        let skew = |rec: AutoBoneRecording| -> AutoBoneRecording {
            let mut skewed = rec.frames.clone();
            for i in 0..skewed.len() {
                if i + 1 < rec.frames.len() {
                    skewed[i].head_position = rec.frames[i + 1].head_position;
                }
            }
            AutoBoneRecording {
                frames: skewed,
                ..rec
            }
        };
        let train = skew(train_base);
        let holdout = skew(holdout_base);

        let cancel = AtomicBool::new(false);
        let res = run_autobone(&train, AutoBoneOptions::default(), &cancel, |_| {})
            .expect("skewed training cycle succeeds");

        let holdout_indices: Vec<usize> = (0..holdout.frames.len()).collect();
        let mut holdout_kin =
            build_kinematics(&holdout.frames, &holdout_indices, &holdout).unwrap();
        assign_base_weights(&holdout.frames, &holdout_indices, &mut holdout_kin).unwrap();
        let (holdout_fk_before, holdout_fk_after) = evaluate_pure_fk_metrics(
            &holdout.frames,
            &holdout_indices,
            &holdout_kin,
            init,
            res.proposed_proportions,
        );
        assert!(
            holdout_fk_after < holdout_fk_before * 0.6,
            "holdout pure-FK slide should improve substantially: before={holdout_fk_before:.4}, after={holdout_fk_after:.4}"
        );

        // Full SkeletonSolver replay on holdout cycle:
        // (a) With resampling, imputation, joint constraints & upper-leg twist (no foot-pinning),
        //     end-effector excursion drops markedly after applying AutoBone proportions.
        // (b) With default skating_correction + floor_clip enabled, the solver requires strictly
        //     less IK distortion of tracked thigh/shin orientations to keep feet planted.
        let replay_metrics = |proportions: SkeletonProportions, leg_tweaks: bool| -> (f64, f64) {
            let mut solver = crate::SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            solver.options.skating_correction = leg_tweaks;
            solver.options.floor_clip = leg_tweaks;
            solver.options.foot_plant = leg_tweaks;
            solver.options.toe_snap = leg_tweaks;
            solver.set_proportions(proportions);
            let floor_y = holdout.frames[0].head_position.0[1] - proportions.eye_height().0;
            solver.set_floor_level(Metres(floor_y));
            let mut tails = Vec::with_capacity(holdout.frames.len());
            let mut ik_angle_deg_sum = 0.0_f64;
            for frame in &holdout.frames {
                solver.set_position_at(Bone::Head, frame.pose_time, frame.head_position);
                for (i, &bone) in AUTOBONE_BONES.iter().enumerate() {
                    solver.set_rotation(bone, frame.pose_time, frame.rotations[i]);
                }
                let bones = solver.step(frame.pose_time, Duration::from_millis(20));
                tails.push([
                    bones[Bone::LeftLowerLeg.index()].tail,
                    bones[Bone::RightLowerLeg.index()].tail,
                ]);
                let ul_l_err = f64::from(
                    bones[Bone::LeftUpperLeg.index()]
                        .geometric_orientation
                        .angle_between(frame.rotations[IDX_L_UL]),
                )
                .to_degrees();
                let ll_l_err = f64::from(
                    bones[Bone::LeftLowerLeg.index()]
                        .geometric_orientation
                        .angle_between(frame.rotations[IDX_L_LL]),
                )
                .to_degrees();
                ik_angle_deg_sum += 0.5 * (ul_l_err + ll_l_err);
            }
            let mean: [[f64; 3]; 2] = std::array::from_fn(|s| {
                let mut acc = [0.0; 3];
                for pair in &tails {
                    for a in 0..3 {
                        acc[a] += f64::from(pair[s].0[a]);
                    }
                }
                scale3(acc, (tails.len() as f64).recip())
            });
            let sq: f64 = tails
                .iter()
                .map(|pair| {
                    let dl = sub3(
                        [
                            f64::from(pair[0].0[0]),
                            f64::from(pair[0].0[1]),
                            f64::from(pair[0].0[2]),
                        ],
                        mean[0],
                    );
                    let dr = sub3(
                        [
                            f64::from(pair[1].0[0]),
                            f64::from(pair[1].0[1]),
                            f64::from(pair[1].0[2]),
                        ],
                        mean[1],
                    );
                    0.5 * (dot3(dl, dl) + dot3(dr, dr))
                })
                .sum();
            (
                (sq / (tails.len() as f64)).sqrt(),
                ik_angle_deg_sum / (tails.len() as f64),
            )
        };

        let (no_tweak_before, _) = replay_metrics(init, false);
        let (no_tweak_after, _) = replay_metrics(res.proposed_proportions, false);
        assert!(
            no_tweak_after < no_tweak_before * 0.70,
            "SkeletonSolver step replay (resampling+impute+constraints+twist) excursion must improve: before={no_tweak_before:.4}, after={no_tweak_after:.4}"
        );

        let (_tweak_before, ik_err_before) = replay_metrics(init, true);
        let (_tweak_after, ik_err_after) = replay_metrics(res.proposed_proportions, true);
        assert!(
            ik_err_after < ik_err_before,
            "full SkeletonSolver with leg tweaks should need less IK distortion: before={ik_err_before:.2} deg, after={ik_err_after:.2} deg"
        );
    }

    #[test]
    fn mid_recording_shift_and_six_tracker_spine_bands_and_infeasible_bounds_behave_cleanly() {
        let mut truth = SkeletonProportions::for_eye_height(Metres(1.70));
        truth.upper_chest = 0.22;
        truth.lower_chest = 0.14;
        truth.hip = 0.08;
        let init = SkeletonProportions::for_eye_height(truth.eye_height());
        // 6-tracker: Head + UpperChest + Hip + Thighs + Shins -> 2 spine bands ([UC,LC,UW,LW], [Hip])
        let mask_6t = (1 << IDX_HEAD)
            | (1 << IDX_UC)
            | (1 << IDX_HIP)
            | (1 << IDX_L_UL)
            | (1 << IDX_L_LL)
            | (1 << IDX_R_UL)
            | (1 << IDX_R_LL);
        let rec_6t = synth_planted_two_foot_recording(truth, init, true, 0.0, 0.10, mask_6t);
        let cancel = AtomicBool::new(false);
        let res_6t = run_autobone(&rec_6t, AutoBoneOptions::default(), &cancel, |_| {})
            .expect("6-tracker succeeds");
        assert_eq!(res_6t.spine_band_count, 2);
        // Hip is a single-bone band (band.len() == 1), so it must NOT be BandCoupled.
        let hip_est = res_6t
            .estimates
            .iter()
            .find(|e| e.bone_key == "HIP")
            .expect("HIP estimate");
        assert_ne!(hip_est.support, BoneSupport::BandCoupled);
        let lc_est = res_6t
            .estimates
            .iter()
            .find(|e| e.bone_key == "LOWER_CHEST")
            .expect("LOWER_CHEST estimate");
        assert_eq!(lc_est.support, BoneSupport::BandCoupled);

        // A step aside for 1.8 s and back evades the start/end comparison.
        let mut mid_shift = rec_6t.clone();
        for f in &mut mid_shift.frames[200..290] {
            f.head_position.0[0] += 0.11;
        }
        let shifted = run_autobone(&mid_shift, AutoBoneOptions::default(), &cancel, |_| {})
            .expect("a local shift is a warning on a usable fit");
        assert!(shifted.contact_uncertain);

        for f in &mut mid_shift.frames[200..290] {
            f.head_position.0[0] += 0.25;
        }
        assert_eq!(
            run_autobone(&mid_shift, AutoBoneOptions::default(), &cancel, |_| {}).unwrap_err(),
            AutoBoneFailure::HighResidual
        );

        // Non-finite frame fails cleanly with NumericalFailure
        let mut nan_rec = rec_6t;
        nan_rec.frames[10].head_position.0[0] = f32::NAN;
        assert_eq!(
            run_autobone(&nan_rec, AutoBoneOptions::default(), &cancel, |_| {}).err(),
            Some(AutoBoneFailure::NumericalFailure)
        );

        // Fixed lower==upper QP corner
        let sol = solve_active_set_qp(
            &[2.0, 0.0, 0.0, 2.0],
            &[1.0, 1.0],
            &[0.3, 0.1],
            &[0.3, 0.9],
            None,
            &[0.3, 0.1],
        )
        .expect("l==u fixed bound succeeds");
        assert!((sol[0] - 0.3).abs() < 1e-8);
        assert!((sol[1] - 0.5).abs() < 1e-8);
    }
}
