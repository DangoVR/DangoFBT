use dangofbt_domain::{
    Bone, BoneSpace, FallbackFrameMeta, Point, PoseFrame, Rotation, SkeletonProportions, Vector,
    WorldSpace,
};

/// Minimum valid single-arm shoulder-to-controller reach (metres).
pub const ARM_MEASURE_MIN_REACH_M: f32 = 0.25;
/// Maximum valid single-arm shoulder-to-controller reach (metres).
pub const ARM_MEASURE_MAX_REACH_M: f32 = 1.25;
/// Soft warning threshold for bilateral reach asymmetry (metres).
pub const ARM_MEASURE_WARN_ASYMMETRY_M: f32 = 0.04;
/// Hard ceiling for bilateral reach asymmetry (metres), matching engine validation.
pub const ARM_MEASURE_MAX_ASYMMETRY_M: f32 = 0.18;
/// Soft warning threshold for controller vertical offset from shoulder height (metres).
pub const ARM_MEASURE_WARN_LEVEL_M: f32 = 0.18;
/// Soft repeatability spread threshold across multi-frame arm samples (metres).
pub const ARM_MEASURE_WARN_SPREAD_M: f32 = 0.015;
/// Hard repeatability spread ceiling across multi-frame arm samples (metres).
pub const ARM_MEASURE_MAX_SPREAD_M: f32 = 0.035;

/// Ideal controller tilt drift from the reference grip (degrees).
/// Natural vertical grips within 20 deg keep vertical cosine projection error under ~0.5 cm.
pub const QUICK_MEASURE_WARN_TILT_DEG: f32 = 20.0;
/// Maximum allowable controller tilt drift before rejecting as an inverted or flipped grip (degrees).
/// Tilts in `(20, 35]` succeed with `tilt_warning = true` so users can review and apply without retrying.
pub const QUICK_MEASURE_MAX_TILT_DEG: f32 = 35.0;
/// Ideal repeatability spread (max - min) across captures at one landmark (metres).
pub const QUICK_MEASURE_WARN_SPREAD_M: f32 = 0.015;
/// Maximum allowable repeatability spread before rejecting a landmark's captures (metres).
pub const QUICK_MEASURE_MAX_SPREAD_M: f32 = 0.030;
const QUICK_MEASURE_MIN_SHIN_M: f32 = 0.15;
const QUICK_MEASURE_MIN_THIGH_M: f32 = 0.15;
const QUICK_MEASURE_MIN_TORSO_M: f32 = 0.18;

/// One controller height + gravity-axis sample in controller local space.
///
/// Using `gravity_local = R_ctrl^-1 * world_up` makes grip comparison invariant to world yaw:
/// any fixed local contact offset cancels out of `y_b - y_a` whenever `gravity_local` matches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuickMeasureSample {
    pub side: u8,
    pub y_metres: f32,
    pub gravity_local: [f32; 3],
}

/// Eye-height-conserving lower-body estimate derived from Floor, Knee, and Hip samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuickMeasureResult {
    pub hip_height_metres: f32,
    pub knee_height_metres: f32,
    pub lower_leg_metres: f32,
    pub upper_leg_metres: f32,
    pub inferred_torso_metres: f32,
    pub max_tilt_deg: f32,
    pub tilt_warning: bool,
    pub knee_spread_metres: f32,
    pub hip_spread_metres: f32,
    pub spread_warning: bool,
    pub knee_samples: usize,
    pub hip_samples: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QuickMeasureError {
    InvalidSample,
    MismatchedController,
    GripTiltExceeded { max_tilt_deg: f32 },
    KneeSpreadExceeded { spread_metres: f32 },
    HipSpreadExceeded { spread_metres: f32 },
    ImplausibleGeometry,
}

fn normalized_gravity(
    v: [f32; 3],
) -> Result<Vector<dangofbt_domain::WorldSpace>, QuickMeasureError> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(QuickMeasureError::InvalidSample);
    }
    let len_sq = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if len_sq <= 1e-6 {
        return Err(QuickMeasureError::InvalidSample);
    }
    let inv = len_sq.sqrt().recip();
    Ok(Vector::new(v[0] * inv, v[1] * inv, v[2] * inv))
}

/// Yaw-invariant grip tilt difference between two controller samples in degrees.
pub fn quick_measure_tilt_deg(
    reference_gravity: [f32; 3],
    sample_gravity: [f32; 3],
) -> Result<f32, QuickMeasureError> {
    let a = normalized_gravity(reference_gravity)?;
    let b = normalized_gravity(sample_gravity)?;
    Ok(a.dot(b).clamp(-1.0, 1.0).acos().to_degrees())
}

fn median_and_spread(samples: &[QuickMeasureSample]) -> Result<(f32, f32), QuickMeasureError> {
    if samples.is_empty() {
        return Err(QuickMeasureError::InvalidSample);
    }
    let mut ys: Vec<f32> = samples.iter().map(|s| s.y_metres).collect();
    if ys.iter().any(|y| !y.is_finite()) {
        return Err(QuickMeasureError::InvalidSample);
    }
    ys.sort_by(f32::total_cmp);
    let spread = ys[ys.len() - 1] - ys[0];
    let mid = ys.len() / 2;
    let median = if ys.len() % 2 == 1 {
        ys[mid]
    } else {
        0.5 * (ys[mid - 1] + ys[mid])
    };
    Ok((median, spread))
}

/// Evaluates same-grip 3-point vertical height captures (Floor -> Lateral Knee -> Lateral Hip)
/// into eye-height-conserving hip/knee heights and inferred torso length.
pub fn evaluate_quick_leg_measure(
    floor: QuickMeasureSample,
    knee_samples: &[QuickMeasureSample],
    hip_samples: &[QuickMeasureSample],
    eye_height_metres: f32,
    neck_metres: f32,
    foot_distance_metres: f32,
) -> Result<QuickMeasureResult, QuickMeasureError> {
    if !floor.y_metres.is_finite()
        || !eye_height_metres.is_finite()
        || !neck_metres.is_finite()
        || !foot_distance_metres.is_finite()
        || knee_samples.is_empty()
        || hip_samples.is_empty()
    {
        return Err(QuickMeasureError::InvalidSample);
    }
    let _ = normalized_gravity(floor.gravity_local)?;
    let mut max_tilt_deg = 0.0_f32;
    for sample in knee_samples.iter().chain(hip_samples.iter()) {
        if sample.side != floor.side {
            return Err(QuickMeasureError::MismatchedController);
        }
        let tilt = quick_measure_tilt_deg(floor.gravity_local, sample.gravity_local)?;
        max_tilt_deg = max_tilt_deg.max(tilt);
    }
    if max_tilt_deg > QUICK_MEASURE_MAX_TILT_DEG + 1e-4 {
        return Err(QuickMeasureError::GripTiltExceeded { max_tilt_deg });
    }

    let (knee_y, knee_spread) = median_and_spread(knee_samples)?;
    if knee_spread > QUICK_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(QuickMeasureError::KneeSpreadExceeded {
            spread_metres: knee_spread,
        });
    }
    let (hip_y, hip_spread) = median_and_spread(hip_samples)?;
    if hip_spread > QUICK_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(QuickMeasureError::HipSpreadExceeded {
            spread_metres: hip_spread,
        });
    }

    let knee_height_metres = knee_y - floor.y_metres;
    let hip_height_metres = hip_y - floor.y_metres;
    let lower_leg_metres = knee_height_metres - foot_distance_metres;
    let upper_leg_metres = hip_height_metres - knee_height_metres;
    let inferred_torso_metres = eye_height_metres - neck_metres - hip_height_metres;

    if lower_leg_metres < QUICK_MEASURE_MIN_SHIN_M
        || upper_leg_metres < QUICK_MEASURE_MIN_THIGH_M
        || inferred_torso_metres < QUICK_MEASURE_MIN_TORSO_M
    {
        return Err(QuickMeasureError::ImplausibleGeometry);
    }

    let tilt_warning = max_tilt_deg > QUICK_MEASURE_WARN_TILT_DEG + 1e-4;
    let spread_warning = knee_spread > QUICK_MEASURE_WARN_SPREAD_M + 1e-6
        || hip_spread > QUICK_MEASURE_WARN_SPREAD_M + 1e-6;

    Ok(QuickMeasureResult {
        hip_height_metres,
        knee_height_metres,
        lower_leg_metres,
        upper_leg_metres,
        inferred_torso_metres,
        max_tilt_deg,
        tilt_warning,
        knee_spread_metres: knee_spread,
        hip_spread_metres: hip_spread,
        spread_warning,
        knee_samples: knee_samples.len(),
        hip_samples: hip_samples.len(),
    })
}

/// Active pose stage for multi-pose arm-length calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmMeasurePose {
    /// Required Step 1: T-pose, arms straight out to sides at shoulder height.
    TPose,
    /// Optional Step 2: arms straight forward at shoulder height with relaxed shoulders (solves shoulder width).
    ForwardReach,
    /// Optional Step 3: upper arms hanging vertically at sides with elbows bent 90 deg and forearms forward (solves upper/lower arm split).
    BentElbows,
}

/// Active controller coverage for live arm-length inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmMeasureMode {
    None,
    Left,
    Right,
    Both,
}

/// Posture or tracking condition blocking or degrading live arm-length measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmMeasureIssue {
    NoHead,
    NoController,
    HeadTilted,
    Crossed,
    NotOutward,
    NotForward,
    NotBent,
    Asymmetric,
    OutOfRange,
    HandsOffLevel,
}

/// One canonical torso-frame wrist sample captured for multi-pose arm evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmPoseSample {
    /// Symmetrically folded outward lateral coordinate from spine centerline (metres, positive outward).
    pub x_outward_m: f32,
    /// Wrist vertical coordinate relative to `neck_tail` (metres, negative below neck).
    pub y_rel_m: f32,
    /// Wrist front-back coordinate relative to `neck_tail` (metres, negative is forward in OpenVR).
    pub z_rel_m: f32,
    /// Direct 3D distance from current shoulder pivot to wrist target (metres).
    pub reach_m: f32,
}

/// Live read-only inspection of arm posture from the active HMD and wrist/controller poses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmMeasureInspection {
    pub pose: ArmMeasurePose,
    pub available: bool,
    pub ready: bool,
    pub issue: Option<ArmMeasureIssue>,
    pub mode: ArmMeasureMode,
    /// True when the offset wrist target (`game_wrists`, matching `SkeletonSolver` IK) was used.
    pub using_wrist_target: bool,
    pub left_shoulder: Option<[f32; 3]>,
    pub right_shoulder: Option<[f32; 3]>,
    pub left_controller: Option<[f32; 3]>,
    pub right_controller: Option<[f32; 3]>,
    pub left_reach_metres: Option<f32>,
    pub right_reach_metres: Option<f32>,
    pub asymmetry_metres: Option<f32>,
    pub asymmetry_warning: bool,
    pub level_offset_metres: Option<f32>,
    pub level_warning: bool,
    pub estimated_total_metres: Option<f32>,
    pub estimated_upper_metres: Option<f32>,
    pub estimated_lower_metres: Option<f32>,
    pub sample: Option<ArmPoseSample>,
    pub current_upper_metres: f32,
    pub current_lower_metres: f32,
    pub current_shoulders_width_metres: f32,
}

/// Evaluated multi-frame median arm-length result ready for preview and atomic apply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmMeasureResult {
    pub total_arm_metres: f32,
    pub upper_arm_metres: f32,
    pub lower_arm_metres: f32,
    pub shoulders_width_metres: f32,
    pub shoulders_measured: bool,
    pub shoulders_clamped: bool,
    pub ratio_measured: bool,
    pub ratio_clamped: bool,
    pub current_upper_metres: f32,
    pub current_lower_metres: f32,
    pub current_shoulders_width_metres: f32,
    pub spread_metres: f32,
    pub spread_warning: bool,
    pub samples: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArmMeasureError {
    InvalidSample,
    SpreadExceeded { spread_metres: f32 },
    OutOfRange,
}

fn round_mm(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

fn split_arm_total(arm_total: f32, current_upper: f32, current_lower: f32) -> (f32, f32, f32) {
    let cur_total = current_upper + current_lower;
    let default_ratio = SkeletonProportions::DEFAULT.upper_arm
        / (SkeletonProportions::DEFAULT.upper_arm + SkeletonProportions::DEFAULT.lower_arm);
    let upper_ratio = if cur_total > 0.05 && current_upper > 0.01 && current_lower > 0.01 {
        (current_upper / cur_total).clamp(0.30, 0.70)
    } else {
        default_ratio
    };
    let total_rounded = round_mm(arm_total);
    let next_upper = round_mm(total_rounded * upper_ratio).clamp(0.05, 1.50);
    let next_lower = round_mm((total_rounded - next_upper).max(0.05)).clamp(0.05, 1.50);
    (total_rounded, next_upper, next_lower)
}

/// Inspects the current HMD + wrist target geometry for T-pose arm-length measurement.
#[must_use]
pub fn inspect_arm_length_from_pose(
    pose: &PoseFrame,
    meta: &FallbackFrameMeta,
    props: &SkeletonProportions,
) -> ArmMeasureInspection {
    inspect_arm_pose(pose, meta, props, ArmMeasurePose::TPose)
}

/// Inspects the current HMD + wrist target geometry for the requested calibration pose.
///
/// Always prefers `meta.game_wrists` (the exact `bone_offsets`-adjusted wrist joint targeted by
/// `SkeletonSolver` and `game_arm`) over raw controller tracking centers so controller grip angle
/// cannot bias arm length or prevent arms from straightening in T-pose.
#[must_use]
pub fn inspect_arm_pose(
    pose: &PoseFrame,
    meta: &FallbackFrameMeta,
    props: &SkeletonProportions,
    target_pose: ArmMeasurePose,
) -> ArmMeasureInspection {
    let base = ArmMeasureInspection {
        pose: target_pose,
        available: false,
        ready: false,
        issue: None,
        mode: ArmMeasureMode::None,
        using_wrist_target: false,
        left_shoulder: None,
        right_shoulder: None,
        left_controller: None,
        right_controller: None,
        left_reach_metres: None,
        right_reach_metres: None,
        asymmetry_metres: None,
        asymmetry_warning: false,
        level_offset_metres: None,
        level_warning: false,
        estimated_total_metres: None,
        estimated_upper_metres: None,
        estimated_lower_metres: None,
        sample: None,
        current_upper_metres: props.upper_arm,
        current_lower_metres: props.lower_arm,
        current_shoulders_width_metres: props.shoulders_width,
    };

    let Some(head_pos) = pose
        .head_position
        .filter(|p| p.0.iter().all(|v| v.is_finite()))
    else {
        return ArmMeasureInspection {
            issue: Some(ArmMeasureIssue::NoHead),
            ..base
        };
    };

    let mut using_wrist_target = false;
    let ctrl_positions: [Option<Point<WorldSpace>>; 2] = [0, 1].map(|side| {
        if let Some(w) = meta.game_wrists[side]
            && w.position.0.iter().all(|v| v.is_finite())
        {
            using_wrist_target = true;
            Some(w.position)
        } else {
            meta.room_controllers[side]
                .map(|c| c.position)
                .filter(|p| p.0.iter().all(|v| v.is_finite()))
        }
    });

    let mode = match ctrl_positions {
        [Some(_), Some(_)] => ArmMeasureMode::Both,
        [Some(_), None] => ArmMeasureMode::Left,
        [None, Some(_)] => ArmMeasureMode::Right,
        [None, None] => ArmMeasureMode::None,
    };
    if mode == ArmMeasureMode::None {
        return ArmMeasureInspection {
            issue: Some(ArmMeasureIssue::NoController),
            ..base
        };
    }

    let head_rot = pose.bones[Bone::Head.index()].rotation;
    let head_up_y = head_rot.rotate_vector(Vector::Y).0[1];
    let head_yaw: Rotation<WorldSpace, WorldSpace> = head_rot.project_yaw().into_space();
    let head_tilted = head_up_y < 0.78;

    let mut crossed = false;
    let optical_yaw = match (target_pose, ctrl_positions) {
        (ArmMeasurePose::TPose, [Some(cl), Some(cr)]) => {
            let span_xz = (cr - cl).project_xz();
            if span_xz.length() >= 0.30 {
                let right_xz = span_xz.normalize_or_zero();
                if head_yaw.rotate_vector(Vector::X).dot(right_xz) <= 0.15 {
                    crossed = true;
                    head_yaw
                } else {
                    Rotation::from_two_vectors(Vector::X, right_xz)
                }
            } else {
                head_yaw
            }
        }
        _ => head_yaw,
    };

    let optical_torso: Rotation<BoneSpace, WorldSpace> = optical_yaw.into_space();
    let optical_right = optical_yaw.rotate_vector(Vector::X);
    let neck_tail = head_pos + head_rot.rotate_vector(props.tail_offset(Bone::Neck));

    let solver_shoulders_aligned = pose.bones[Bone::Head.index()].head.distance(head_pos) <= 0.03
        && {
            let s_span = pose.bones[Bone::RightUpperArm.index()].head
                - pose.bones[Bone::LeftUpperArm.index()].head;
            let s_xz = s_span.project_xz();
            s_span.0[1].abs() <= 0.08
                && s_xz.length() >= 0.15
                && s_xz.normalize_or_zero().dot(optical_right) >= 0.966
        };

    let shoulder_pivot = |side: usize| {
        let (shoulder_bone, upper_arm_bone) = if side == 0 {
            (Bone::LeftShoulder, Bone::LeftUpperArm)
        } else {
            (Bone::RightShoulder, Bone::RightUpperArm)
        };
        if solver_shoulders_aligned {
            pose.bones[upper_arm_bone.index()].head
        } else {
            neck_tail + optical_torso.rotate_vector(props.tail_offset(shoulder_bone))
        }
    };
    let left_sh = shoulder_pivot(0);
    let right_sh = shoulder_pivot(1);

    let inv_yaw = optical_yaw.inverse();
    let rels: [Option<Vector<WorldSpace>>; 2] =
        ctrl_positions.map(|p| p.map(|pos| inv_yaw.rotate_vector(pos - neck_tail)));
    if target_pose != ArmMeasurePose::TPose
        && let [Some(rl), Some(rr)] = rels
        && (rr.0[0] - rl.0[0]) < -0.05
    {
        crossed = true;
    }

    let mut reaches = [None; 2];
    let mut max_level_offset = 0.0_f32;
    let mut has_level = false;
    let mut not_outward = false;
    let mut not_forward = false;
    let mut not_bent = false;

    for (side, ((ctrl, rel), sh)) in ctrl_positions
        .into_iter()
        .zip(rels)
        .zip([left_sh, right_sh])
        .enumerate()
    {
        let (Some(ctrl_pos), Some(rel)) = (ctrl, rel) else {
            continue;
        };
        let dist = ctrl_pos.distance(sh);
        if dist.is_finite() {
            reaches[side] = Some(dist);
        }
        let outward = if side == 0 { -rel.0[0] } else { rel.0[0] };
        let forward = -rel.0[2];
        let drop_from_sh = sh.0[1] - ctrl_pos.0[1];
        match target_pose {
            ArmMeasurePose::TPose => {
                if outward < 0.12 {
                    not_outward = true;
                }
                max_level_offset = max_level_offset.max((ctrl_pos.0[1] - sh.0[1]).abs());
                has_level = true;
            }
            ArmMeasurePose::ForwardReach => {
                if forward < 0.25 {
                    not_forward = true;
                }
                max_level_offset = max_level_offset.max((ctrl_pos.0[1] - sh.0[1]).abs());
                has_level = true;
            }
            ArmMeasurePose::BentElbows => {
                if drop_from_sh < 0.12 || !(0.10..=0.60).contains(&forward) {
                    not_bent = true;
                }
            }
        }
    }

    let asymmetry = match (target_pose, rels, reaches) {
        (ArmMeasurePose::TPose, _, [Some(l), Some(r)]) => Some((l - r).abs()),
        (ArmMeasurePose::ForwardReach, [Some(rl), Some(rr)], _) => {
            let dz = (rl.0[2] - rr.0[2]).abs();
            let center_off = 0.5 * (rl.0[0] + rr.0[0]).abs();
            Some(dz.max(center_off))
        }
        (ArmMeasurePose::BentElbows, [Some(rl), Some(rr)], _) => {
            let dz = (rl.0[2] - rr.0[2]).abs();
            let dy = (rl.0[1] - rr.0[1]).abs();
            Some(dz.max(dy))
        }
        _ => None,
    };

    let raw_total = match reaches {
        [Some(l), Some(r)] => Some(0.5 * (l + r)),
        [Some(d), None] | [None, Some(d)] => Some(d),
        [None, None] => None,
    };

    let sample = match (rels, raw_total) {
        ([Some(rl), Some(rr)], Some(reach_m)) => Some(ArmPoseSample {
            x_outward_m: 0.5 * (-rl.0[0] + rr.0[0]),
            y_rel_m: 0.5 * (rl.0[1] + rr.0[1]),
            z_rel_m: 0.5 * (rl.0[2] + rr.0[2]),
            reach_m,
        }),
        ([Some(rl), None], Some(reach_m)) => Some(ArmPoseSample {
            x_outward_m: -rl.0[0],
            y_rel_m: rl.0[1],
            z_rel_m: rl.0[2],
            reach_m,
        }),
        ([None, Some(rr)], Some(reach_m)) => Some(ArmPoseSample {
            x_outward_m: rr.0[0],
            y_rel_m: rr.0[1],
            z_rel_m: rr.0[2],
            reach_m,
        }),
        _ => None,
    };

    let in_range = match target_pose {
        ArmMeasurePose::BentElbows => raw_total.is_some_and(|d| (0.15..=1.00).contains(&d)),
        ArmMeasurePose::TPose | ArmMeasurePose::ForwardReach => raw_total
            .is_some_and(|d| (ARM_MEASURE_MIN_REACH_M..=ARM_MEASURE_MAX_REACH_M).contains(&d)),
    };
    let asym_limit = match target_pose {
        ArmMeasurePose::TPose => ARM_MEASURE_MAX_ASYMMETRY_M,
        ArmMeasurePose::ForwardReach => 0.14,
        ArmMeasurePose::BentElbows => 0.12,
    };
    let level_warning = has_level && max_level_offset > ARM_MEASURE_WARN_LEVEL_M;
    let asymmetry_warning = asymmetry.is_some_and(|diff| diff > ARM_MEASURE_WARN_ASYMMETRY_M);

    let hard_issue = if crossed {
        Some(ArmMeasureIssue::Crossed)
    } else if head_tilted {
        Some(ArmMeasureIssue::HeadTilted)
    } else if not_outward {
        Some(ArmMeasureIssue::NotOutward)
    } else if not_forward {
        Some(ArmMeasureIssue::NotForward)
    } else if not_bent {
        Some(ArmMeasureIssue::NotBent)
    } else if asymmetry.is_some_and(|diff| diff > asym_limit) {
        Some(ArmMeasureIssue::Asymmetric)
    } else if !in_range {
        Some(ArmMeasureIssue::OutOfRange)
    } else {
        None
    };

    let (est_total, est_upper, est_lower) =
        match raw_total.filter(|_| in_range && target_pose != ArmMeasurePose::BentElbows) {
            Some(total) => {
                let (t, u, l) = split_arm_total(total, props.upper_arm, props.lower_arm);
                (Some(t), Some(u), Some(l))
            }
            None => (raw_total, None, None),
        };

    let issue = hard_issue.or_else(|| level_warning.then_some(ArmMeasureIssue::HandsOffLevel));

    ArmMeasureInspection {
        pose: target_pose,
        available: true,
        ready: hard_issue.is_none(),
        issue,
        mode,
        using_wrist_target,
        left_shoulder: Some(left_sh.0),
        right_shoulder: Some(right_sh.0),
        left_controller: ctrl_positions[0].map(|p| p.0),
        right_controller: ctrl_positions[1].map(|p| p.0),
        left_reach_metres: reaches[0],
        right_reach_metres: reaches[1],
        asymmetry_metres: asymmetry,
        asymmetry_warning,
        level_offset_metres: has_level.then_some(max_level_offset),
        level_warning,
        estimated_total_metres: est_total,
        estimated_upper_metres: est_upper,
        estimated_lower_metres: est_lower,
        sample,
        current_upper_metres: props.upper_arm,
        current_lower_metres: props.lower_arm,
        current_shoulders_width_metres: props.shoulders_width,
    }
}

fn median_spread_f32(values: &[f32]) -> Result<(f32, f32), ArmMeasureError> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        return Err(ArmMeasureError::InvalidSample);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f32::total_cmp);
    let spread = sorted[sorted.len() - 1] - sorted[0];
    let mid = sorted.len() / 2;
    let median = if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        0.5 * (sorted[mid - 1] + sorted[mid])
    };
    Ok((median, spread))
}

fn aggregate_pose_samples(
    samples: &[ArmPoseSample],
) -> Result<(ArmPoseSample, f32), ArmMeasureError> {
    if samples.is_empty() {
        return Err(ArmMeasureError::InvalidSample);
    }
    let xs: Vec<f32> = samples.iter().map(|s| s.x_outward_m).collect();
    let ys: Vec<f32> = samples.iter().map(|s| s.y_rel_m).collect();
    let zs: Vec<f32> = samples.iter().map(|s| s.z_rel_m).collect();
    let rs: Vec<f32> = samples.iter().map(|s| s.reach_m).collect();
    let (x, sx) = median_spread_f32(&xs)?;
    let (y, sy) = median_spread_f32(&ys)?;
    let (z, sz) = median_spread_f32(&zs)?;
    let (r, sr) = median_spread_f32(&rs)?;
    let spread = sx.max(sy).max(sz).max(sr);
    if spread > ARM_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(ArmMeasureError::SpreadExceeded {
            spread_metres: spread,
        });
    }
    Ok((
        ArmPoseSample {
            x_outward_m: x,
            y_rel_m: y,
            z_rel_m: z,
            reach_m: r,
        },
        spread,
    ))
}

/// Evaluates 1..N captured single-arm reach samples into median upper/lower arm lengths.
pub fn evaluate_arm_length_samples(
    samples: &[f32],
    current_upper: f32,
    current_lower: f32,
) -> Result<ArmMeasureResult, ArmMeasureError> {
    if samples.is_empty()
        || !current_upper.is_finite()
        || !current_lower.is_finite()
        || samples.iter().any(|v| !v.is_finite())
    {
        return Err(ArmMeasureError::InvalidSample);
    }
    let (median, spread) = median_spread_f32(samples)?;
    if spread > ARM_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(ArmMeasureError::SpreadExceeded {
            spread_metres: spread,
        });
    }
    if !(ARM_MEASURE_MIN_REACH_M..=ARM_MEASURE_MAX_REACH_M).contains(&median) {
        return Err(ArmMeasureError::OutOfRange);
    }
    let (total_arm_metres, upper_arm_metres, lower_arm_metres) =
        split_arm_total(median, current_upper, current_lower);
    let sw = SkeletonProportions::DEFAULT.shoulders_width;
    Ok(ArmMeasureResult {
        total_arm_metres,
        upper_arm_metres,
        lower_arm_metres,
        shoulders_width_metres: sw,
        shoulders_measured: false,
        shoulders_clamped: false,
        ratio_measured: false,
        ratio_clamped: false,
        current_upper_metres: current_upper,
        current_lower_metres: current_lower,
        current_shoulders_width_metres: sw,
        spread_metres: spread,
        spread_warning: spread > ARM_MEASURE_WARN_SPREAD_M + 1e-6,
        samples: samples.len(),
    })
}

/// Evaluates progressive multi-pose wrist captures (`TPose` required, `ForwardReach` and `BentElbows` optional).
///
/// - Step 1 (`tpose`): measures total arm length directly to the wrist target so T-pose arms straighten cleanly.
/// - Step 2 (`forward`): intersects the T-pose and straight-forward wrist circles to separate `SHOULDERS_WIDTH`
///   from arm length, then recomputes total arm length against the resolved shoulder pivot to preserve exact T-pose straightening.
/// - Step 3 (`bent`): uses 90-degree bent-elbow retraction (canceling unknown headset Z-offset and shoulder drop)
///   to refine the `UPPER_ARM` / `LOWER_ARM` split while conserving total arm length.
pub fn evaluate_arm_measure_poses(
    tpose_samples: &[ArmPoseSample],
    forward_samples: Option<&[ArmPoseSample]>,
    bent_samples: Option<&[ArmPoseSample]>,
    props: &SkeletonProportions,
) -> Result<ArmMeasureResult, ArmMeasureError> {
    let (tpose, mut max_spread) = aggregate_pose_samples(tpose_samples)?;
    let mut total_count = tpose_samples.len();

    let forward = match forward_samples.filter(|s| !s.is_empty()) {
        Some(samples) => {
            let (agg, sp) = aggregate_pose_samples(samples)?;
            max_spread = max_spread.max(sp);
            total_count += samples.len();
            Some(agg)
        }
        None => None,
    };
    let bent = match bent_samples.filter(|s| !s.is_empty()) {
        Some(samples) => {
            let (agg, sp) = aggregate_pose_samples(samples)?;
            max_spread = max_spread.max(sp);
            total_count += samples.len();
            Some(agg)
        }
        None => None,
    };

    let d = props.shoulders_distance;
    let default_props = SkeletonProportions::for_eye_height(props.eye_height());
    let w_ref = default_props.shoulders_width;
    let w_min = (0.72 * w_ref).clamp(0.22, 0.30);
    let w_max = (1.28 * w_ref).clamp(0.40, 0.50);

    let (shoulders_width_metres, shoulders_measured, shoulders_clamped, arm_total) =
        if let Some(fwd) = forward {
            let dx = tpose.x_outward_m - fwd.x_outward_m;
            if dx < 0.20 {
                return Err(ArmMeasureError::OutOfRange);
            }
            let r1_sq = tpose.x_outward_m * tpose.x_outward_m
                + (tpose.y_rel_m + d) * (tpose.y_rel_m + d)
                + tpose.z_rel_m * tpose.z_rel_m;
            let r2_sq = fwd.x_outward_m * fwd.x_outward_m
                + (fwd.y_rel_m + d) * (fwd.y_rel_m + d)
                + fwd.z_rel_m * fwd.z_rel_m;
            let w_raw = (r1_sq - r2_sq) / (2.0 * dx);
            let sw_raw = 2.0 * w_raw;
            if !sw_raw.is_finite() {
                return Err(ArmMeasureError::InvalidSample);
            }
            let sw = round_mm(sw_raw.clamp(w_min, w_max));
            let clamped = sw_raw < w_min - 0.005 || sw_raw > w_max + 0.005;
            let half_sw = 0.5 * sw;
            // Recompute exact 3D distance from the resolved shoulder pivot to T-pose wrist so T-pose straightens cleanly.
            let reach = ((tpose.x_outward_m - half_sw).powi(2)
                + (tpose.y_rel_m + d).powi(2)
                + tpose.z_rel_m.powi(2))
            .sqrt();
            (sw, true, clamped, reach)
        } else {
            (round_mm(props.shoulders_width), false, false, tpose.reach_m)
        };

    if !(ARM_MEASURE_MIN_REACH_M..=ARM_MEASURE_MAX_REACH_M).contains(&arm_total) {
        return Err(ArmMeasureError::OutOfRange);
    }

    let total_rounded = round_mm(arm_total);
    let (upper_arm_metres, lower_arm_metres, ratio_measured, ratio_clamped) = if let Some(b) = bent
    {
        let half_sw = 0.5 * shoulders_width_metres;
        let upper_raw = if let Some(fwd) = forward {
            // Estimate any residual HMD Z-offset from straight-forward reach, then measure forearm length in bent-elbow pose.
            let fwd_planar_sq = (fwd.x_outward_m - half_sw).powi(2) + (fwd.y_rel_m + d).powi(2);
            let fwd_expected_z = -(arm_total * arm_total - fwd_planar_sq).max(0.0).sqrt();
            let s_z = fwd.z_rel_m - fwd_expected_z;
            let lower_raw = ((b.x_outward_m - half_sw).powi(2) + (b.z_rel_m - s_z).powi(2)).sqrt();
            arm_total - lower_raw
        } else {
            // Fallback when Step 2 was skipped: vertical drop from T-pose compensated for ~2 cm scapula lowering.
            (tpose.y_rel_m - b.y_rel_m - 0.02).max(0.05)
        };
        if !upper_raw.is_finite() {
            return Err(ArmMeasureError::InvalidSample);
        }
        let ratio_raw = upper_raw / arm_total;
        let ratio = ratio_raw.clamp(0.42, 0.60);
        let clamped = !(0.42..=0.60).contains(&ratio_raw);
        let u = round_mm(total_rounded * ratio).clamp(0.05, 1.50);
        let l = round_mm((total_rounded - u).max(0.05)).clamp(0.05, 1.50);
        (u, l, true, clamped)
    } else {
        let (_, u, l) = split_arm_total(total_rounded, props.upper_arm, props.lower_arm);
        (u, l, false, false)
    };

    Ok(ArmMeasureResult {
        total_arm_metres: total_rounded,
        upper_arm_metres,
        lower_arm_metres,
        shoulders_width_metres,
        shoulders_measured,
        shoulders_clamped,
        ratio_measured,
        ratio_clamped,
        current_upper_metres: props.upper_arm,
        current_lower_metres: props.lower_arm,
        current_shoulders_width_metres: props.shoulders_width,
        spread_metres: max_spread,
        spread_warning: max_spread > ARM_MEASURE_WARN_SPREAD_M + 1e-6,
        samples: total_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Rotation, WorldSpace};

    fn sample_with_tip(
        side: u8,
        tip_y: f32,
        tip_local: [f32; 3],
        rot: Rotation<WorldSpace, WorldSpace>,
    ) -> QuickMeasureSample {
        let tip_world = rot.rotate_vector(Vector::new(tip_local[0], tip_local[1], tip_local[2]));
        let origin_y = tip_y - tip_world.0[1];
        let g = rot.inverse().rotate_vector(Vector::Y);
        QuickMeasureSample {
            side,
            y_metres: origin_y,
            gravity_local: g.0,
        }
    }

    #[test]
    fn same_grip_cancels_unknown_tip_offset_across_world_yaw() {
        let tip = [0.02, -0.08, -0.05];
        let floor_rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.2, -0.3, 0.15);
        // Rotate 95 degrees in world yaw while holding the exact same pitch/roll tilt.
        let yaw_95 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 95_f32.to_radians(), 0.0);
        let knee_rot = yaw_95 * floor_rot;
        let yaw_180 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 180_f32.to_radians(), 0.0);
        let hip_rot = yaw_180 * floor_rot;

        let floor = sample_with_tip(1, 0.03, tip, floor_rot);
        let knee = [
            sample_with_tip(1, 0.03 + 0.50, tip, knee_rot),
            sample_with_tip(1, 0.03 + 0.504, tip, knee_rot),
        ];
        let hip = [
            sample_with_tip(1, 0.03 + 0.92, tip, hip_rot),
            sample_with_tip(1, 0.03 + 0.916, tip, hip_rot),
        ];
        let res = evaluate_quick_leg_measure(floor, &knee, &hip, 1.60, 0.10, 0.07).unwrap();
        assert!((res.knee_height_metres - 0.502).abs() < 1e-4);
        assert!((res.hip_height_metres - 0.918).abs() < 1e-4);
        assert!((res.lower_leg_metres - 0.432).abs() < 1e-4);
        assert!((res.upper_leg_metres - 0.416).abs() < 1e-4);
        assert!((res.inferred_torso_metres - (1.60 - 0.10 - 0.918)).abs() < 1e-4);
        assert!(res.max_tilt_deg < 1e-3);
        assert!(!res.tilt_warning);
        assert!(!res.spread_warning);
    }

    #[test]
    fn accepts_moderate_tilt_and_spread_with_warning_and_rejects_extreme_drift() {
        let floor = QuickMeasureSample {
            side: 0,
            y_metres: 0.08,
            gravity_local: [0.0, 1.0, 0.0],
        };
        let ok_hip = QuickMeasureSample {
            side: 0,
            y_metres: 0.98,
            gravity_local: [0.0, 1.0, 0.0],
        };

        // 25 deg tilt is accepted with a soft warning rather than blocking the user.
        let warn_tilt_rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(25_f32.to_radians(), 0.0, 0.0);
        let warn_tilt = QuickMeasureSample {
            side: 0,
            y_metres: 0.58,
            gravity_local: warn_tilt_rot.inverse().rotate_vector(Vector::Y).0,
        };
        let warn_res =
            evaluate_quick_leg_measure(floor, &[warn_tilt], &[ok_hip], 1.60, 0.10, 0.07).unwrap();
        assert!(warn_res.tilt_warning);
        assert!(!warn_res.spread_warning);

        // 40 deg tilt exceeds the 35 deg hard ceiling and is rejected.
        let extreme_rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(40_f32.to_radians(), 0.0, 0.0);
        let bad_tilt = QuickMeasureSample {
            side: 0,
            y_metres: 0.58,
            gravity_local: extreme_rot.inverse().rotate_vector(Vector::Y).0,
        };
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &[bad_tilt], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::GripTiltExceeded { .. })
        ));

        // 2.2 cm spread succeeds with a soft warning; 3.5 cm exceeds 3.0 cm and is rejected.
        let warn_spread_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.55,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.572,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        let spread_res =
            evaluate_quick_leg_measure(floor, &warn_spread_knee, &[ok_hip], 1.60, 0.10, 0.07)
                .unwrap();
        assert!(!spread_res.tilt_warning);
        assert!(spread_res.spread_warning);

        let bad_spread_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.55,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.585,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &bad_spread_knee, &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::KneeSpreadExceeded { .. })
        ));

        let wrong_side = QuickMeasureSample {
            side: 1,
            y_metres: 0.58,
            gravity_local: [0.0, 1.0, 0.0],
        };
        assert_eq!(
            evaluate_quick_leg_measure(floor, &[wrong_side], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::MismatchedController)
        );
    }

    #[test]
    fn accepts_exact_spread_and_tilt_boundaries_and_rejects_invalid_inputs() {
        let floor = QuickMeasureSample {
            side: 0,
            y_metres: 0.02,
            gravity_local: [0.0, 1.0, 0.0],
        };
        // Exact decimal 3.0 cm spread must be accepted (with warning); 20 deg has no warning.
        let exact_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.520,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.550,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        let tilt_35 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(35.0_f32.to_radians(), 0.0, 0.0)
                .inverse()
                .rotate_vector(Vector::Y)
                .0;
        let ok_hip = QuickMeasureSample {
            side: 0,
            y_metres: 0.92,
            gravity_local: tilt_35,
        };
        let boundary =
            evaluate_quick_leg_measure(floor, &exact_knee, &[ok_hip], 1.60, 0.10, 0.07).unwrap();
        assert!(boundary.tilt_warning);
        assert!(boundary.spread_warning);

        // Hip spread above 3.0 cm is rejected with HipSpreadExceeded.
        let bad_hip = [
            ok_hip,
            QuickMeasureSample {
                side: 0,
                y_metres: 0.955,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &exact_knee, &bad_hip, 1.60, 0.10, 0.07),
            Err(QuickMeasureError::HipSpreadExceeded { .. })
        ));

        // Empty, non-finite, zero-gravity, and implausible geometry inputs are rejected cleanly.
        assert_eq!(
            evaluate_quick_leg_measure(floor, &[], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::InvalidSample)
        );
        assert_eq!(
            evaluate_quick_leg_measure(
                QuickMeasureSample {
                    gravity_local: [0.0, 0.0, 0.0],
                    ..floor
                },
                &exact_knee,
                &[ok_hip],
                1.60,
                0.10,
                0.07
            ),
            Err(QuickMeasureError::InvalidSample)
        );
        assert_eq!(
            evaluate_quick_leg_measure(
                floor,
                &[QuickMeasureSample {
                    side: 0,
                    y_metres: 0.95,
                    gravity_local: [0.0, 1.0, 0.0],
                }],
                &[ok_hip],
                1.60,
                0.10,
                0.07
            ),
            Err(QuickMeasureError::ImplausibleGeometry)
        );
    }

    #[test]
    fn arm_length_inspection_and_median_evaluation_detect_posture_issues() {
        use dangofbt_domain::{
            BONE_COUNT, BoneState, MonoTime, PoseTime, ProfileEpoch, Revision, RoomController,
        };

        let props = SkeletonProportions::DEFAULT;
        let head_pos = Point::<WorldSpace>::new(0.0, 1.60, 0.0);
        let neck_tail = head_pos + props.tail_offset(Bone::Neck).into_space();
        let left_sh = neck_tail + props.tail_offset(Bone::LeftShoulder).into_space();
        let right_sh = neck_tail + props.tail_offset(Bone::RightShoulder).into_space();

        let pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: Some(head_pos),
        };
        let make_ctrl = |p: Point<WorldSpace>| {
            Some(RoomController {
                position: p,
                rotation: Rotation::IDENTITY,
            })
        };

        // Clean symmetric T-pose passes with exact bilateral reach.
        let mut meta = FallbackFrameMeta {
            room_head: true,
            room_controllers: [
                make_ctrl(Point::new(left_sh.0[0] - 0.56, left_sh.0[1], left_sh.0[2])),
                make_ctrl(Point::new(
                    right_sh.0[0] + 0.56,
                    right_sh.0[1],
                    right_sh.0[2],
                )),
            ],
            ..FallbackFrameMeta::default()
        };
        let ok = inspect_arm_length_from_pose(&pose, &meta, &props);
        assert!(ok.available && ok.ready);
        assert_eq!(ok.mode, ArmMeasureMode::Both);
        assert_eq!(ok.issue, None);
        assert!((ok.estimated_total_metres.unwrap() - 0.56).abs() < 1e-3);

        // Crossed controllers are flagged cleanly.
        meta.room_controllers = [
            make_ctrl(Point::new(
                right_sh.0[0] + 0.35,
                right_sh.0[1],
                right_sh.0[2],
            )),
            make_ctrl(Point::new(left_sh.0[0] - 0.35, left_sh.0[1], left_sh.0[2])),
        ];
        let crossed = inspect_arm_length_from_pose(&pose, &meta, &props);
        assert!(!crossed.ready);
        assert_eq!(crossed.issue, Some(ArmMeasureIssue::Crossed));

        // Hands dropped far below shoulder level still allow measurement with a soft level cue.
        meta.room_controllers = [
            make_ctrl(Point::new(
                left_sh.0[0] - 0.50,
                left_sh.0[1] - 0.30,
                left_sh.0[2],
            )),
            make_ctrl(Point::new(
                right_sh.0[0] + 0.50,
                right_sh.0[1] - 0.30,
                right_sh.0[2],
            )),
        ];
        let low = inspect_arm_length_from_pose(&pose, &meta, &props);
        assert!(low.ready && low.level_warning);
        assert_eq!(low.issue, Some(ArmMeasureIssue::HandsOffLevel));

        // Multi-sample median evaluation rejects high jitter and accepts stable samples.
        let eval =
            evaluate_arm_length_samples(&[0.558, 0.562, 0.560, 0.561, 0.559], 0.26, 0.26).unwrap();
        assert!((eval.total_arm_metres - 0.560).abs() < 1e-4);
        assert!((eval.upper_arm_metres - 0.280).abs() < 1e-4);
        assert!((eval.lower_arm_metres - 0.280).abs() < 1e-4);
        assert!(!eval.spread_warning);

        assert!(matches!(
            evaluate_arm_length_samples(&[0.50, 0.56], 0.26, 0.26),
            Err(ArmMeasureError::SpreadExceeded { .. })
        ));
    }

    #[test]
    fn arm_inspection_prefers_wrist_target_over_raw_controller_eliminating_grip_angle_bias() {
        use dangofbt_domain::{
            BONE_COUNT, BoneState, GameWrist, MonoTime, PoseTime, ProfileEpoch, Revision,
            RoomController, TrackerKey,
        };

        let props = SkeletonProportions::DEFAULT;
        let head_pos = Point::<WorldSpace>::new(0.0, 1.60, 0.0);
        let neck_tail = head_pos + props.tail_offset(Bone::Neck).into_space();
        let left_sh = neck_tail + props.tail_offset(Bone::LeftShoulder).into_space();
        let right_sh = neck_tail + props.tail_offset(Bone::RightShoulder).into_space();

        let pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: Some(head_pos),
        };

        // True wrist target is 0.56 m from each shoulder, while raw controller tracking center
        // protrudes +13 cm further outward when controllers are held horizontally outward.
        let left_wrist = Point::new(left_sh.0[0] - 0.56, left_sh.0[1], left_sh.0[2]);
        let right_wrist = Point::new(right_sh.0[0] + 0.56, right_sh.0[1], right_sh.0[2]);
        let make_wrist = |p: Point<WorldSpace>, slot: u32| {
            Some(GameWrist {
                position: p,
                source: TrackerKey {
                    slot,
                    generation: std::num::NonZeroU64::new(1).unwrap(),
                },
                at: PoseTime(MonoTime::ZERO),
            })
        };
        let meta = FallbackFrameMeta {
            room_head: true,
            room_controllers: [
                Some(RoomController {
                    position: Point::new(left_wrist.0[0] - 0.13, left_wrist.0[1], left_wrist.0[2]),
                    rotation: Rotation::IDENTITY,
                }),
                Some(RoomController {
                    position: Point::new(
                        right_wrist.0[0] + 0.13,
                        right_wrist.0[1],
                        right_wrist.0[2],
                    ),
                    rotation: Rotation::IDENTITY,
                }),
            ],
            game_wrists: [make_wrist(left_wrist, 1), make_wrist(right_wrist, 2)],
            ..FallbackFrameMeta::default()
        };

        let inspected = inspect_arm_pose(&pose, &meta, &props, ArmMeasurePose::TPose);
        assert!(inspected.ready);
        assert!(inspected.using_wrist_target);
        assert!(
            (inspected.estimated_total_metres.unwrap() - 0.56).abs() < 1e-3,
            "expected 0.56 m wrist reach (not 0.69 m raw controller), got {:?}",
            inspected.estimated_total_metres
        );
    }

    #[test]
    fn multi_pose_arm_solver_recovers_shoulder_width_and_upper_lower_split_with_tpose_invariant() {
        // True user anatomy differs from profile defaults: wider shoulders (40 cm vs 35 cm),
        // longer upper arm (31 cm) and shorter forearm (25 cm), total single arm 56 cm.
        let true_w = 0.20_f32; // half of 0.40 m shoulder width
        let true_u = 0.31_f32;
        let true_l = 0.25_f32;
        let true_arm = true_u + true_l; // 0.56 m
        let d = SkeletonProportions::DEFAULT.shoulders_distance;
        // Include arbitrary hand separation in ForwardReach (hands narrower at x=0.10)
        // and BentElbows (forearms slightly inward at x=0.14) to verify geometric invariance.
        let tpose = ArmPoseSample {
            x_outward_m: true_w + true_arm,
            y_rel_m: -d,
            z_rel_m: 0.0,
            reach_m: (true_w + true_arm) - 0.5 * SkeletonProportions::DEFAULT.shoulders_width,
        };
        let x2 = 0.10_f32;
        let z2 = -(true_arm * true_arm - (x2 - true_w).powi(2)).sqrt();
        let forward = ArmPoseSample {
            x_outward_m: x2,
            y_rel_m: -d,
            z_rel_m: z2,
            reach_m: true_arm,
        };
        let x3 = 0.14_f32;
        let z3 = -(true_l * true_l - (x3 - true_w).powi(2)).sqrt();
        let bent = ArmPoseSample {
            x_outward_m: x3,
            y_rel_m: -d - true_u,
            z_rel_m: z3,
            reach_m: 0.40,
        };

        // Step 1 + Step 2: solves shoulder width + exact total arm length.
        let two_pose = evaluate_arm_measure_poses(
            &[tpose, tpose],
            Some(&[forward, forward]),
            None,
            &SkeletonProportions::DEFAULT,
        )
        .unwrap();
        assert!(two_pose.shoulders_measured);
        assert!(!two_pose.shoulders_clamped);
        assert!(!two_pose.ratio_measured);
        assert!((two_pose.shoulders_width_metres - 0.40).abs() < 0.002);
        assert!((two_pose.total_arm_metres - 0.56).abs() < 0.002);

        // Step 1 + Step 2 + Step 3: also recovers exact upper/lower arm split (0.31 / 0.25).
        let three_pose = evaluate_arm_measure_poses(
            &[tpose, tpose],
            Some(&[forward, forward]),
            Some(&[bent, bent]),
            &SkeletonProportions::DEFAULT,
        )
        .unwrap();
        assert!(three_pose.shoulders_measured);
        assert!(three_pose.ratio_measured);
        assert!(!three_pose.ratio_clamped);
        assert!((three_pose.shoulders_width_metres - 0.40).abs() < 0.002);
        assert!((three_pose.upper_arm_metres - 0.31).abs() < 0.003);
        assert!((three_pose.lower_arm_metres - 0.25).abs() < 0.003);
        // Exact T-pose straightening invariant: half_shoulder + upper + lower == tpose.x_outward_m.
        let solved_half_span = 0.5 * three_pose.shoulders_width_metres
            + three_pose.upper_arm_metres
            + three_pose.lower_arm_metres;
        assert!(
            (solved_half_span - tpose.x_outward_m).abs() < 0.003,
            "T-pose invariant violated: {solved_half_span} vs {}",
            tpose.x_outward_m
        );
    }
}
