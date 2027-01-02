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
    Asymmetric,
    OutOfRange,
    HandsOffLevel,
}

/// Live read-only inspection of T-pose arm reach from the active HMD and controller poses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmMeasureInspection {
    pub available: bool,
    pub ready: bool,
    pub issue: Option<ArmMeasureIssue>,
    pub mode: ArmMeasureMode,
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
    pub current_upper_metres: f32,
    pub current_lower_metres: f32,
}

/// Evaluated multi-frame median arm-length result ready for preview and atomic apply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmMeasureResult {
    pub total_arm_metres: f32,
    pub upper_arm_metres: f32,
    pub lower_arm_metres: f32,
    pub current_upper_metres: f32,
    pub current_lower_metres: f32,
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

fn split_arm_total(arm_total: f32, current_upper: f32, current_lower: f32) -> (f32, f32, f32) {
    let cur_total = current_upper + current_lower;
    let default_ratio = SkeletonProportions::DEFAULT.upper_arm
        / (SkeletonProportions::DEFAULT.upper_arm + SkeletonProportions::DEFAULT.lower_arm);
    let upper_ratio = if cur_total > 0.05 && current_upper > 0.01 && current_lower > 0.01 {
        (current_upper / cur_total).clamp(0.30, 0.70)
    } else {
        default_ratio
    };
    let round_mm = |v: f32| (v * 1000.0).round() / 1000.0;
    let total_rounded = round_mm(arm_total);
    let next_upper = round_mm(total_rounded * upper_ratio).clamp(0.05, 1.50);
    let next_lower = round_mm((total_rounded - next_upper).max(0.05)).clamp(0.05, 1.50);
    (total_rounded, next_upper, next_lower)
}

/// Inspects the current HMD + controller geometry for T-pose arm-length measurement without mutating state.
#[must_use]
pub fn inspect_arm_length_from_pose(
    pose: &PoseFrame,
    meta: &FallbackFrameMeta,
    props: &SkeletonProportions,
) -> ArmMeasureInspection {
    let base = ArmMeasureInspection {
        available: false,
        ready: false,
        issue: None,
        mode: ArmMeasureMode::None,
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
        current_upper_metres: props.upper_arm,
        current_lower_metres: props.lower_arm,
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

    let ctrl_positions: [Option<Point<WorldSpace>>; 2] = [0, 1].map(|side| {
        meta.room_controllers[side]
            .map(|c| c.position)
            .or_else(|| meta.game_wrists[side].map(|w| w.position))
            .filter(|p| p.0.iter().all(|v| v.is_finite()))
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

    let mut crossed = false;
    let optical_yaw = match ctrl_positions {
        [Some(cl), Some(cr)] => {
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

    let mut not_outward = false;
    let mut reaches = [None; 2];
    let mut max_level_offset = 0.0_f32;
    let mut has_level = false;
    for (side, (ctrl, sh)) in ctrl_positions
        .into_iter()
        .zip([left_sh, right_sh])
        .enumerate()
    {
        let Some(ctrl_pos) = ctrl else {
            continue;
        };
        let outward_xz = if side == 0 {
            optical_right.scale(-1.0)
        } else {
            optical_right
        };
        let lateral = (ctrl_pos - neck_tail).project_xz().dot(outward_xz);
        if lateral < 0.12 {
            not_outward = true;
        }
        let dist = ctrl_pos.distance(sh);
        if dist.is_finite() {
            reaches[side] = Some(dist);
        }
        max_level_offset = max_level_offset.max((ctrl_pos.0[1] - sh.0[1]).abs());
        has_level = true;
    }

    let asymmetry = match reaches {
        [Some(l), Some(r)] => Some((l - r).abs()),
        _ => None,
    };
    let raw_total = match reaches {
        [Some(l), Some(r)] => Some(0.5 * (l + r)),
        [Some(d), None] | [None, Some(d)] => Some(d),
        [None, None] => None,
    };
    let in_range =
        raw_total.is_some_and(|d| (ARM_MEASURE_MIN_REACH_M..=ARM_MEASURE_MAX_REACH_M).contains(&d));
    let head_tilted = head_up_y < 0.78;
    let level_warning = has_level && max_level_offset > ARM_MEASURE_WARN_LEVEL_M;
    let asymmetry_warning = asymmetry.is_some_and(|diff| diff > ARM_MEASURE_WARN_ASYMMETRY_M);

    let hard_issue = if crossed {
        Some(ArmMeasureIssue::Crossed)
    } else if head_tilted {
        Some(ArmMeasureIssue::HeadTilted)
    } else if not_outward {
        Some(ArmMeasureIssue::NotOutward)
    } else if asymmetry.is_some_and(|diff| diff > ARM_MEASURE_MAX_ASYMMETRY_M) {
        Some(ArmMeasureIssue::Asymmetric)
    } else if !in_range {
        Some(ArmMeasureIssue::OutOfRange)
    } else {
        None
    };

    let (est_total, est_upper, est_lower) = match raw_total.filter(|_| in_range) {
        Some(total) => {
            let (t, u, l) = split_arm_total(total, props.upper_arm, props.lower_arm);
            (Some(t), Some(u), Some(l))
        }
        None => (raw_total, None, None),
    };

    let issue = hard_issue.or_else(|| level_warning.then_some(ArmMeasureIssue::HandsOffLevel));

    ArmMeasureInspection {
        available: true,
        ready: hard_issue.is_none(),
        issue,
        mode,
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
        current_upper_metres: props.upper_arm,
        current_lower_metres: props.lower_arm,
    }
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
    let mut sorted: Vec<f32> = samples.to_vec();
    sorted.sort_by(f32::total_cmp);
    let spread = sorted[sorted.len() - 1] - sorted[0];
    if spread > ARM_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(ArmMeasureError::SpreadExceeded {
            spread_metres: spread,
        });
    }
    let mid = sorted.len() / 2;
    let median = if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        0.5 * (sorted[mid - 1] + sorted[mid])
    };
    if !(ARM_MEASURE_MIN_REACH_M..=ARM_MEASURE_MAX_REACH_M).contains(&median) {
        return Err(ArmMeasureError::OutOfRange);
    }
    let (total_arm_metres, upper_arm_metres, lower_arm_metres) =
        split_arm_total(median, current_upper, current_lower);
    Ok(ArmMeasureResult {
        total_arm_metres,
        upper_arm_metres,
        lower_arm_metres,
        current_upper_metres: current_upper,
        current_lower_metres: current_lower,
        spread_metres: spread,
        spread_warning: spread > ARM_MEASURE_WARN_SPREAD_M + 1e-6,
        samples: sorted.len(),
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
}
