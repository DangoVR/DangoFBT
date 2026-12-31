use dangofbt_domain::{
    Angle, BONE_COUNT, Bone, BoneRegion, BoneSide, BoneSpace, BoneState, Metres, Rotation,
    SkeletonProportions, Vector, WorldSpace,
};

use super::colliders::{BoneCollider, knee_radius};
use super::input::InputSample;
use super::{
    Displacement, JointConstraintMode, LocalRotation, Orientation, Position, Targets,
    scale_rotation, twist_about,
};

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub(super) struct Geometry {
    pub(super) head: Vector<BoneSpace>,
    pub(super) tail: Vector<BoneSpace>,
    pub(super) length: Metres,
    pub(super) orientation_offset: LocalRotation,
    pub(super) output_orientation_offset: LocalRotation,
    pub(super) collider: BoneCollider,
    preferred: Option<LocalRotation>,
}

impl Geometry {
    pub(super) fn new(proportions: SkeletonProportions, bone: Bone) -> Self {
        let tail = proportions.tail_offset(bone);
        let orientation_offset = LocalRotation::from_two_vectors(Vector::Y.scale(-1.0), tail);
        // Keep Foot output_orientation horizontal (+90 deg X) for OpenVR, 3D viewport, and legacy compatibility.
        let output_orientation_offset = if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            LocalRotation::from_two_vectors(Vector::Y.scale(-1.0), Vector::Z.scale(-1.0))
        } else {
            orientation_offset
        };
        Self {
            head: proportions.head_offset(bone).into_space(),
            tail,
            length: Metres(tail.length()),
            orientation_offset,
            output_orientation_offset,
            collider: BoneCollider::for_bone(bone, proportions),
            preferred: preferred_rotation(bone),
        }
    }
}

pub(super) fn build_all(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    root: Position,
) {
    for bone in Bone::ALL {
        build_bone(bones, geometry, inputs, root, bone);
    }
}

/// Builds only the Head -> Neck -> UpperChest -> Shoulder -> Arm -> Hand chain (11 bones)
/// needed for fallback hand/arm anchors without recomputing legs, toes, or fingers.
pub(super) fn build_fallback_arms(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    root: Position,
) {
    use Bone::*;
    const CHAIN: [Bone; 11] = [
        Head,
        Neck,
        UpperChest,
        LeftShoulder,
        LeftUpperArm,
        LeftLowerArm,
        LeftHand,
        RightShoulder,
        RightUpperArm,
        RightLowerArm,
        RightHand,
    ];
    for bone in CHAIN {
        build_bone(bones, geometry, inputs, root, bone);
    }
}

pub(super) fn build_subtree(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    root: Position,
    bone: Bone,
) {
    build_bone(bones, geometry, inputs, root, bone);
    for &child in bone.children() {
        build_subtree(bones, geometry, inputs, root, child);
    }
}

fn build_bone(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    root: Position,
    bone: Bone,
) {
    let index = bone.index();
    let offsets = &geometry[index];
    let rotation = inputs[index].rotation;
    let head = bone.parent().map_or(root, |parent| {
        let parent = parent.index();
        let tail = bones[parent].tail;
        if offsets.head == Vector::ZERO {
            tail
        } else {
            tail + inputs[parent].rotation.rotate_vector(offsets.head)
        }
    });
    let tail = if offsets.tail == Vector::ZERO {
        head
    } else {
        head + rotation.rotate_vector(offsets.tail)
    };
    let geometric_orientation = rotation * offsets.orientation_offset;
    let output_orientation = rotation * offsets.output_orientation_offset;
    let state = &mut bones[index];
    state.head = head;
    state.tail = tail;
    state.length = offsets.length;
    state.rotation = rotation;
    state.geometric_orientation = geometric_orientation;
    state.output_orientation = output_orientation;
}

pub(super) fn positional_targets(inputs: &[InputSample; BONE_COUNT], enabled: bool) -> Targets {
    let mut targets = [None; BONE_COUNT];
    if !enabled {
        return targets;
    }
    for [shoulder, upper, lower, hand] in super::FALLBACK_ARMS {
        if [shoulder, upper, lower]
            .into_iter()
            .any(|bone| inputs[bone.index()].rotation_active)
        {
            continue;
        }
        targets[lower.index()] = inputs[hand.index()].position;
    }
    for [thigh, shin, foot] in super::LEGS {
        targets[thigh.index()] = inputs[thigh.index()].position;
        targets[shin.index()] = inputs[foot.index()]
            .position
            .or(inputs[shin.index()].position);
    }
    targets
}

pub(super) fn ease_extended_knees(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &super::SkeletonOptions,
    lying: f32,
    seated: f32,
) {
    if !options.enforce_constraints || (lying == 0.0 && seated == 0.0) {
        return;
    }
    let hip = inputs[Bone::Hip.index()].rotation;
    let right = hip.rotate_vector(Vector::X);
    let facing = hip.rotate_vector(Vector::Z).0[1].abs();
    for (side, leg) in [-1.0, 1.0].into_iter().zip(super::LEGS) {
        let [i, j, _] = leg.map(Bone::index);
        if !inputs[i].rotation_active
            || !inputs[j].rotation_active
            || (options.use_tracker_positions
                && leg.iter().any(|b| inputs[b.index()].position.is_some()))
        {
            continue;
        }
        let thigh = inputs[i].rotation;
        let shin = inputs[j].rotation;
        let hinge = thigh.rotate_vector(Vector::X);
        let lower = shin.rotate_vector(Vector::Y);
        let Some((axis, half)) = knee_bend_relief(hinge, lower) else {
            continue;
        };
        let upper = thigh.rotate_vector(Vector::Y);
        let inward = side * right.dot(upper + lower) * 0.5;
        let raised = upper.0[1].abs().max(lower.0[1].abs());
        let supine = super::fade(inward, 0.02, 0.12)
            * super::fade(raised, 0.12, 0.45)
            * super::fade(upper.dot(lower), 0.94, 0.80)
            * super::fade(facing.min(axis.0[1].abs()), 0.95, 0.65);
        let weight = lying * supine + (1.0 - lying) * seated;
        if weight == 0.0 {
            continue;
        }
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(axis, weight * half);
        inputs[i].rotation = turn * thigh;
        inputs[j].rotation = turn.inverse() * shin;
    }
}

fn knee_bend_relief(
    hinge: Vector<WorldSpace>,
    lower: Vector<WorldSpace>,
) -> Option<(Vector<WorldSpace>, f32)> {
    let lateral = -hinge.dot(lower);
    let excess = lateral.abs().min(1.0).asin() - 6.0_f32.to_radians();
    if excess <= 0.0 {
        return None;
    }
    // In the knee's X-flexion, Z-bend, Y-twist frame this axis changes only the Z bend.
    let half = lateral.signum() * (0.25 * excess).min(3.0_f32.to_radians());
    Some((hinge.cross(lower).normalize_or_zero(), half))
}

pub(super) fn ease_seated_rise(inputs: &mut [InputSample; BONE_COUNT], pitch: f32) {
    if pitch == 0.0 {
        return;
    }
    for [thigh, shin, _] in super::LEGS {
        let i = thigh.index();
        let j = shin.index();
        if !inputs[i].rotation_active || !inputs[j].rotation_active {
            continue;
        }
        let along = inputs[i].rotation.rotate_vector(Vector::Y)
            + inputs[j].rotation.rotate_vector(Vector::Y);
        let axis = along.cross(Vector::Y);
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            axis,
            pitch * super::fade(axis.length_sq(), 2.0, 0.5),
        );
        inputs[i].rotation = turn * inputs[i].rotation;
        inputs[j].rotation = turn * inputs[j].rotation;
    }
}

const TARGET_CHAINS: &[(Bone, &[Bone])] = {
    use Bone::*;
    &[
        (LeftUpperLeg, &[LeftUpperLeg]),
        (LeftLowerLeg, &[LeftUpperLeg, LeftLowerLeg]),
        (RightUpperLeg, &[RightUpperLeg]),
        (RightLowerLeg, &[RightUpperLeg, RightLowerLeg]),
        (LeftLowerArm, &[LeftUpperArm, LeftLowerArm]),
        (RightLowerArm, &[RightUpperArm, RightLowerArm]),
    ]
};

pub(super) struct IkState<'a> {
    pub(super) floor_only: [bool; 2],
    pub(super) constrained: bool,
    pub(super) constraint_mode: JointConstraintMode,
    pub(super) dt: f32,
    pub(super) knee_bends: &'a mut [Option<(f32, f32)>; 2],
    pub(super) last_poles: &'a mut [Option<Vector<WorldSpace>>; 4],
    pub(super) raw_hand_rotations: [Option<Orientation>; 2],
}

pub(super) fn solve_targets(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    targets: &Targets,
    root: Position,
    ik: IkState<'_>,
) {
    // Compact active goals so the inner CCD loop touches only branches we need to solve.
    let mut goals = [None; TARGET_CHAINS.len()];
    let mut count = 0;
    for &(end, chain) in TARGET_CHAINS {
        if let Some(target) = targets[end.index()] {
            goals[count] = Some((end, chain, target));
            count += 1;
        }
    }
    let mut ccd = Ccd {
        bones,
        geometry,
        inputs,
        root,
        constrained: ik.constrained,
        constraint_mode: ik.constraint_mode,
        dt: ik.dt,
        knee_bends: ik.knee_bends,
        last_poles: ik.last_poles,
        raw_hand_rotations: ik.raw_hand_rotations,
    };
    ccd.solve(
        goals[..count].iter().flatten().copied(),
        0.002,
        ik.floor_only,
    );
}

fn limb_pole_index(upper: Bone) -> Option<usize> {
    match upper {
        Bone::LeftUpperLeg => Some(0),
        Bone::RightUpperLeg => Some(1),
        Bone::LeftUpperArm => Some(2),
        Bone::RightUpperArm => Some(3),
        _ => None,
    }
}

pub(super) const ANKLE_TOLERANCE: f32 = 1e-5;
const STRAIGHT_KNEE_TRAVEL_PER_COMPRESSION: f32 = 10.0;
const HYPEREXTENDED_KNEE_TRAVEL_PER_COMPRESSION: f32 = 18.0;
const FULL_EXTENSION_CUSP_WIDTH: f32 = 0.004;
const IK_POLE_ENTRY_BLEND_M: f32 = 0.008;
const KNEE_POLE_TAU_SLOW_S: f32 = 0.085;
const KNEE_POLE_TAU_FAST_S: f32 = 0.025;
const KNEE_FLEXION_DEG: f32 = 165.0;

/// Keeps `last_pole` tracking a leg whose IK did not run this frame without resetting
/// temporal pole smoothing when a hovering foot flickers across the floor threshold.
pub(super) fn track_idle_leg_pole(
    last_pole: &mut Option<Vector<WorldSpace>>,
    upper: &BoneState,
    lower: &BoneState,
    lower_geo: &Geometry,
    dt: f32,
) {
    let h_pos = upper.head;
    let k_pos = upper.tail;
    let neutral_e = if lower_geo.tail.0[2].abs() > 1e-6 {
        k_pos
            + lower.rotation.rotate_vector(Vector::new(
                lower_geo.tail.0[0],
                lower_geo.tail.0[1],
                0.0,
            ))
    } else {
        lower.tail
    };
    let chord = neutral_e - h_pos;
    let reach = chord.length();
    let dir = if reach > 1e-4 {
        chord.scale(reach.recip())
    } else {
        Vector::ZERO
    };
    let fk_bend = if reach > 1e-4 {
        let femur = k_pos - h_pos;
        femur - dir.scale(femur.dot(dir))
    } else {
        Vector::ZERO
    };
    let kneecap = upper.rotation.rotate_vector(Vector::new(0.0, 0.0, -1.0));
    let kneecap_proj = kneecap - dir.scale(kneecap.dot(dir));
    let fallback = if kneecap_proj.length_sq() > 1e-6 {
        kneecap_proj.normalize_or_zero()
    } else {
        kneecap
    };
    let bend = fk_bend.dot(fallback);
    let trust_t = ((bend - 0.01) / 0.04).clamp(0.0, 1.0);
    let trust = trust_t * trust_t * (3.0 - 2.0 * trust_t);
    let raw_hint = if trust <= 0.0 {
        fallback
    } else if trust >= 1.0 {
        fk_bend.normalize_or_zero()
    } else {
        let fk_dir = fk_bend.normalize_or_zero();
        let dot = fallback.dot(fk_dir).clamp(-1.0, 1.0);
        let angle = if dot < -0.98 {
            dot.acos()
        } else {
            dir.dot(fallback.cross(fk_dir)).atan2(dot)
        };
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(dir, angle * trust)
            .rotate_vector(fallback)
            .normalize_or_zero()
    };
    if raw_hint.length_sq() <= 1e-6 {
        return;
    }
    *last_pole = Some(
        if dt > 0.0
            && dt <= 0.1
            && let Some(prev) = *last_pole
        {
            let dot = prev.dot(raw_hint).clamp(-1.0, 1.0);
            if dot < -0.95 {
                raw_hint
            } else {
                let angle = dot.acos();
                let turn_mag =
                    super::remap(angle, 6.0_f32.to_radians(), 30.0_f32.to_radians(), 0.0, 1.0);
                let tau =
                    KNEE_POLE_TAU_SLOW_S + (KNEE_POLE_TAU_FAST_S - KNEE_POLE_TAU_SLOW_S) * turn_mag;
                let alpha = 1.0 - (-dt / tau).exp();
                let axis = prev.cross(raw_hint);
                if axis.length_sq() > 1e-10 {
                    Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                        axis.normalize_or_zero(),
                        angle * alpha,
                    )
                    .rotate_vector(prev)
                    .normalize_or_zero()
                } else {
                    raw_hint
                }
            }
        } else {
            raw_hint
        },
    );
}
const ANATOMICAL_KNEE_EXTENSION_DEG: f32 = 10.0;
const CLASSIC_KNEE_EXTENSION_DEG: f32 = 6.0;

// A seated heel can reach the floor with both segments sloping down from the hip.
pub(super) fn heel_lift_weight(upper: &BoneState, lower: &BoneState) -> f32 {
    let thigh = upper.tail - upper.head;
    let shin = lower.tail - lower.head;
    if thigh.0[1].abs() >= 0.8 * upper.length.0 || shin.0[1].abs() >= 0.9 * lower.length.0 {
        return 0.0;
    }
    let alignment = thigh.dot(shin) / (upper.length.0 * lower.length.0);
    let weight = super::remap(thigh.0[1].abs() / upper.length.0, 0.6, 0.8, 1.0, 0.0)
        * super::remap(shin.0[1].abs() / lower.length.0, 0.6, 0.9, 1.0, 0.0)
        * super::remap(alignment, 0.5, 30.0_f32.to_radians().cos(), 0.0, 1.0);
    weight * weight * (3.0 - 2.0 * weight)
}

pub(super) fn folded_leg_weight(upper: &BoneState, lower: &BoneState) -> f32 {
    let shin = lower.tail - lower.head;
    if shin.0[1].abs() >= 0.65 * lower.length.0 || upper.length.0 <= 0.0 {
        return 0.0;
    }
    let alignment = (upper.tail - upper.head).dot(shin) / (upper.length.0 * lower.length.0);
    let weight = super::remap(-alignment, 0.15, 0.55, 0.0, 1.0)
        * super::remap(shin.0[1].abs() / lower.length.0, 0.3, 0.65, 1.0, 0.0);
    weight * weight * (3.0 - 2.0 * weight)
}

/// Weight for seated knee-hugging postures (thighs raised at/above horizontal with shins folded
/// back tightly toward the hips), where weight rests on the pelvis rather than the tucked feet.
pub(super) fn seated_hug_weight(upper: &BoneState, lower: &BoneState) -> f32 {
    let thigh = (upper.tail - upper.head).normalize_or_zero();
    let shin = (lower.tail - lower.head).normalize_or_zero();
    let leg_len = upper.length.0 + lower.length.0;
    if thigh.length_sq() < 1e-6 || shin.length_sq() < 1e-6 || leg_len <= 1e-4 {
        return 0.0;
    }
    let fold = super::remap(-thigh.dot(shin), 0.70, 0.89, 0.0, 1.0);
    let lift = super::remap(thigh.0[1], 0.32, 0.44, 0.0, 1.0);
    let low_pelvis = super::remap(
        (upper.head.0[1] - lower.tail.0[1]) / leg_len,
        0.20,
        0.165,
        0.0,
        1.0,
    );
    let weight = fold * lift * low_pelvis;
    weight * weight * (3.0 - 2.0 * weight)
}

fn deep_fold_weight(upper: &BoneState, lower: &BoneState, folded: f32) -> f32 {
    let thigh = upper.tail - upper.head;
    let shin = lower.tail - lower.head;
    let bend = -thigh.dot(shin) / (upper.length.0 * lower.length.0);
    let deep = super::remap(bend, 0.55, std::f32::consts::FRAC_1_SQRT_2, 0.0, 1.0);
    deep * (2.0 * folded).min(1.0)
}

pub(super) fn support_folded_knees(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    root: Position,
    floor: f32,
    mode: JointConstraintMode,
    targets: &Targets,
) {
    let mut bilateral = 1.0_f32;
    let lifts = super::LEGS.map(|[thigh, shin, _]| {
        let (i, j) = (thigh.index(), shin.index());
        if !inputs[i].rotation_active
            || !inputs[j].rotation_active
            || targets[i].is_some()
            || targets[j].is_some()
        {
            bilateral = 0.0;
            return (0.0, 0.0);
        }
        let (upper, lower) = (&bones[i], &bones[j]);
        let weight = folded_leg_weight(upper, lower);
        if weight == 0.0 {
            bilateral = 0.0;
            return (0.0, 0.0);
        }
        let BoneCollider::Capsule { radius } = geometry[i].collider else {
            unreachable!()
        };
        let radius = knee_radius(radius, upper, lower);
        let depth = (floor + radius - upper.tail.0[1]).max(0.0);
        // Both folded knee centres below the floor justify lifting past the single-leg cap.
        bilateral = bilateral
            .min(depth / radius)
            .min(deep_fold_weight(upper, lower, weight));
        (weight * depth.min(0.35 * upper.length.0), depth)
    });
    for (leg, (limited, depth)) in super::LEGS.into_iter().zip(lifts) {
        if depth == 0.0 {
            continue;
        }
        let upper = &bones[leg[0].index()];
        let span = upper.tail - upper.head;
        let y = span.0[1] + limited + bilateral * (depth - limited);
        if let Some(lift) = lift_to_height(span, y) {
            lift_knee(bones, geometry, inputs, root, mode, leg, lift);
        }
    }
}

pub(super) fn support_raised_knees(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    root: Position,
    floor: f32,
    (height, load): (f32, f32),
    mode: JointConstraintMode,
) {
    let right = inputs[Bone::Hip.index()]
        .rotation
        .rotate_vector(Vector::X)
        .project_xz()
        .normalize_or_zero();
    for leg @ [thigh, shin, _] in super::LEGS {
        let (upper, lower) = (&bones[thigh.index()], &bones[shin.index()]);
        let BoneCollider::Capsule { radius } = geometry[thigh.index()].collider else {
            unreachable!()
        };
        let underside = upper.tail.0[1] - knee_radius(radius, upper, lower);
        // Both knees unload together. A per-knee depth fade amplifies vertical noise.
        let limit = (0.22 * upper.length.0).min(underside - floor);
        let compression = (height - underside - 0.020).min(limit);
        if compression <= 0.0 {
            continue;
        }
        // Pitch around the hip axis: radial expansion would spread the knees as they rise.
        let span = upper.tail - upper.head;
        let span = span - right.scale(span.dot(right));
        let reach = span.dot(Vector::Y.cross(right));
        let weight =
            folded_leg_weight(upper, lower) * super::fade(reach / upper.length.0, 0.50, 0.15);
        if weight > 0.0
            && let Some(lift) = lift_to_height(span, span.0[1] + compression * load * weight)
        {
            lift_knee(bones, geometry, inputs, root, mode, leg, lift);
        }
    }
}

fn lift_knee(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    root: Position,
    mode: JointConstraintMode,
    [thigh, shin, _]: [Bone; 3],
    lift: Rotation<WorldSpace, WorldSpace>,
) {
    let hip = inputs[Bone::Hip.index()].rotation;
    let (i, j) = (thigh.index(), shin.index());
    let raised = constrain(thigh, hip, lift * bones[i].rotation, mode);
    inputs[i].rotation = raised;
    inputs[j].rotation = constrain(shin, raised, bones[j].rotation, mode);
    build_subtree(bones, geometry, inputs, root, thigh);
}

pub(super) fn lift_to_height(
    span: Displacement,
    y: f32,
) -> Option<Rotation<WorldSpace, WorldSpace>> {
    let length = span.length();
    let radius_sq = (length - y) * (length + y);
    if radius_sq < 0.0 {
        return None;
    }
    let goal = span
        .project_xz()
        .normalize_or_zero()
        .scale(radius_sq.sqrt())
        + Vector::Y.scale(y);
    Some(Rotation::from_two_vectors(span, goal))
}

struct Ccd<'a> {
    bones: &'a mut [BoneState; BONE_COUNT],
    geometry: &'a [Geometry; BONE_COUNT],
    inputs: &'a mut [InputSample; BONE_COUNT],
    root: Position,
    constrained: bool,
    constraint_mode: JointConstraintMode,
    dt: f32,
    knee_bends: &'a mut [Option<(f32, f32)>; 2],
    last_poles: &'a mut [Option<Vector<WorldSpace>>; 4],
    raw_hand_rotations: [Option<Orientation>; 2],
}

impl Ccd<'_> {
    fn solve<'a>(
        &mut self,
        goals: impl Iterator<Item = (Bone, &'a [Bone], Position)> + Clone,
        threshold: f32,
        floor_only: [bool; 2],
    ) {
        let mut goals = goals.peekable();
        if goals.peek().is_none() {
            return;
        }
        let mut left_knee_hint = None;
        let mut right_knee_hint = None;
        let mut has_left_arm = false;
        let mut has_right_arm = false;
        for (end, chain, target) in goals.clone() {
            if chain.len() == 1 {
                match end {
                    Bone::LeftUpperLeg => left_knee_hint = Some(target),
                    Bone::RightUpperLeg => right_knee_hint = Some(target),
                    _ => {}
                }
            } else if end == Bone::LeftLowerArm {
                has_left_arm = true;
            } else if end == Bone::RightLowerArm {
                has_right_arm = true;
            }
        }

        let mut ccd_goals = [None; TARGET_CHAINS.len()];
        let mut ccd_count = 0;
        let mut left_lower_solved = false;
        let mut right_lower_solved = false;
        for (end, chain, target) in goals.clone() {
            if chain.len() == 2 {
                let (knee_hint, floor_lift) = match end {
                    Bone::LeftLowerLeg => (left_knee_hint, floor_only[0]),
                    Bone::RightLowerLeg => (right_knee_hint, floor_only[1]),
                    _ => (None, false),
                };
                if floor_lift && knee_hint.is_none() && self.lift_shin(chain[0], end, target) {
                    continue;
                }
                if self.solve_two_bone_analytical(chain[0], chain[1], target, knee_hint) {
                    match end {
                        Bone::LeftLowerLeg => left_lower_solved = true,
                        Bone::RightLowerLeg => right_lower_solved = true,
                        _ => {}
                    }
                    continue;
                }
                if ccd_count < ccd_goals.len() {
                    ccd_goals[ccd_count] = Some((end, chain, target));
                    ccd_count += 1;
                }
            }
        }
        for (end, chain, target) in goals {
            if chain.len() != 2 {
                if (end == Bone::LeftUpperLeg && left_lower_solved)
                    || (end == Bone::RightUpperLeg && right_lower_solved)
                {
                    continue;
                }
                if ccd_count < ccd_goals.len() {
                    ccd_goals[ccd_count] = Some((end, chain, target));
                    ccd_count += 1;
                }
            }
        }
        let ccd_slice = &ccd_goals[..ccd_count];
        if !ccd_slice.iter().all(Option::is_none) {
            for (end, chain, target) in ccd_slice.iter().flatten().copied() {
                let distance = self.bones[end.index()].tail.distance(target);
                let length = chain
                    .iter()
                    .map(|bone| self.geometry[bone.index()].length.0)
                    .sum::<f32>();
                if distance == 0.0 || length == 0.0 {
                    continue;
                }
                let bias = (62.0 + (distance / length).min(1.0) * 3782.0).log(62.0) - 1.0;
                for &bone in chain {
                    if let Some(preferred) = self.geometry[bone.index()].preferred {
                        let proposed =
                            self.inputs[bone.index()].rotation * scale_rotation(preferred, bias);
                        self.inputs[bone.index()].rotation =
                            self.constrained_rotation(bone, proposed);
                    }
                }
                build_subtree(self.bones, self.geometry, self.inputs, self.root, chain[0]);
            }
            for iteration in 0..100 {
                let mut finished = true;
                for (end, chain, target) in ccd_slice.iter().flatten().copied() {
                    if (self.bones[end.index()].tail - target).length_sq() <= threshold * threshold
                    {
                        continue;
                    }
                    finished = false;
                    let index = chain.len() - 1 - iteration % chain.len();
                    if self.adjust(end, &chain[index..], target) {
                        let pivot = chain[index];
                        build_subtree(self.bones, self.geometry, self.inputs, self.root, pivot);
                    }
                }
                if finished {
                    break;
                }
            }
        }
        for (side_idx, has_arm, lower, hand) in [
            (0, has_left_arm, Bone::LeftLowerArm, Bone::LeftHand),
            (1, has_right_arm, Bone::RightLowerArm, Bone::RightHand),
        ] {
            if !has_arm {
                continue;
            }
            if !self.inputs[hand.index()].rotation_active {
                self.inputs[hand.index()].rotation = self.inputs[lower.index()].rotation;
                super::fingers::impute_hand_fingers(self.inputs, hand);
                build_subtree(self.bones, self.geometry, self.inputs, self.root, hand);
            } else {
                let base_hand =
                    self.raw_hand_rotations[side_idx].unwrap_or(self.inputs[hand.index()].rotation);
                self.inputs[hand.index()].rotation = self.constrained_rotation(hand, base_hand);
                super::fingers::impute_hand_fingers(self.inputs, hand);
                if self.constrained {
                    for &proximal in hand.children() {
                        let intermediate = proximal.children()[0];
                        let distal = intermediate.children()[0];
                        for finger_bone in [proximal, intermediate, distal] {
                            if self.inputs[finger_bone.index()].rotation_active {
                                self.inputs[finger_bone.index()].rotation = self
                                    .constrained_rotation(
                                        finger_bone,
                                        self.inputs[finger_bone.index()].rotation,
                                    );
                            }
                        }
                    }
                }
                build_subtree(self.bones, self.geometry, self.inputs, self.root, hand);
            }
        }
    }

    fn lift_shin(&mut self, thigh: Bone, shin: Bone, target: Position) -> bool {
        let upper = &self.bones[thigh.index()];
        let lower = &self.bones[shin.index()];
        let delta = target - lower.tail;
        if !self.inputs[thigh.index()].rotation_active || delta.0[1] <= 0.0 {
            return false;
        }
        let mut folded = if self.inputs[shin.index()].rotation_active {
            folded_leg_weight(upper, lower)
        } else {
            0.0
        };
        let foot = shin.children()[0].index();
        let mut support = 0.0;
        if folded > 0.0 && self.constrained {
            let BoneCollider::Capsule { radius } = self.geometry[thigh.index()].collider else {
                unreachable!()
            };
            let radius = knee_radius(radius, upper, lower);
            let geo = &self.geometry[foot];
            let contact = geo.collider.lowest_contact(&self.bones[foot], geo.tail);
            let floor = target.0[1] + (contact.min_y - lower.tail.0[1]).min(0.0);
            let clearance = upper.tail.0[1] - floor - radius;
            support = super::remap(clearance, 0.0, 0.25 * radius, 1.0, 0.0);
            // A rising heel shortens the hip-ankle axis. Keep the grounded knee as the pivot,
            // unless a horizontal skate target is still blending out.
            if lower.tail.0[1] > lower.head.0[1] && delta.project_xz() == Vector::ZERO {
                folded = folded.max(support * deep_fold_weight(upper, lower, folded));
            }
        }
        let seated_hug = if self.inputs[shin.index()].rotation_active {
            seated_hug_weight(upper, lower)
        } else {
            0.0
        };
        let weight = heel_lift_weight(upper, lower).max(folded);
        if seated_hug > weight {
            return self.lift_seated_hug(thigh, shin, target, seated_hug);
        }
        if weight == 0.0 && delta.project_xz() != Vector::ZERO {
            return false;
        }
        if weight == 0.0
            && ((upper.tail - upper.head).0[1].abs() > 0.5 * upper.length.0
                || (lower.tail - lower.head).0[1].abs() > 0.5 * lower.length.0
                || self.inputs[Bone::UpperChest.index()]
                    .rotation
                    .rotate_vector(Vector::Y)
                    .0[1]
                    .abs()
                    > 0.5)
        {
            return false;
        }

        // Blend out the fixed ankle XZ goal as the shin approaches horizontal.
        if weight > 0.0 && weight < 1.0 {
            // Skating has already faded its horizontal correction by the same weight.
            let mut partial = target;
            partial.0[1] = lower.tail.0[1] + delta.0[1] * (1.0 - weight);
            if !self.solve_two_bone_analytical(thigh, shin, partial, None) {
                return false;
            }
        }
        let upper = &self.bones[thigh.index()];
        let lower = &self.bones[shin.index()];
        let remaining = target.0[1] - lower.tail.0[1];
        if remaining <= 0.0 {
            return true;
        }
        // An inherited foot pivots with the shin, so lift the heel rather than the ankle.
        let mut lever = self.geometry[shin.index()].tail;
        if !self.inputs[foot].rotation_active
            && self.bones[foot].rotation.angle_between(lower.rotation) < 1e-4
        {
            let geo = &self.geometry[foot];
            let contact = geo.collider.lowest_contact(&self.bones[foot], geo.tail);
            if contact.min_y < lower.tail.0[1] {
                lever = lever + contact.local_contact;
            }
        }
        let span = lower.rotation.rotate_vector(lever);
        let y = span.0[1] + remaining;
        let Some(swing) = lift_to_height(span, y) else {
            return false;
        };
        let mut proposed = swing * lower.rotation;
        if weight > 0.0 && folded == 0.0 && self.constrained {
            // Prone, lifting the toes at the knee invents flexion. Let the hip take the lift.
            let chest = self.inputs[Bone::UpperChest.index()].rotation;
            let face_down = chest.rotate_vector(Vector::Z).0[1]
                .min(upper.rotation.rotate_vector(Vector::Z).0[1]);
            if face_down > 0.65 && delta.project_xz() == Vector::ZERO {
                let prone = super::fade(face_down, 0.95, 0.65);
                proposed = proposed.nlerp(lower.rotation, prone * weight);
            }
            // Stop on the vertical lift arc. Clamping flexion alone on a turned-out
            // knee would send the remaining swing sideways. At the limit, x/w = tan(limit/2).
            let limit = match self.constraint_mode {
                JointConstraintMode::Anatomical => ANATOMICAL_KNEE_EXTENSION_DEG,
                JointConstraintMode::Classic => CLASSIC_KNEE_EXTENSION_DEG,
            };
            let half_tan = (0.5 * limit.to_radians()).tan();
            let excess = |rotation: Orientation| {
                let [x, _, _, w] = (upper.rotation.inverse() * rotation).xyzw();
                (x - w * half_tan) * w.signum()
            };
            let over = excess(proposed);
            if over > 0.0 {
                let room = (-excess(lower.rotation)).max(0.0);
                proposed = lower.rotation.nlerp(proposed, room / (room + over));
            }
        }
        let mut rotation = self.constrained_rotation(shin, proposed);
        if support > 0.0 && rotation.rotate_vector(lever).0[1] < y - 1e-5 {
            // A resting knee can compress a little farther when the heel meets the thigh.
            rotation = upper.rotation
                * constrain_knee(
                    upper.rotation.inverse() * proposed,
                    self.constraint_mode,
                    KNEE_FLEXION_DEG + 7.0 * folded * support,
                );
        }
        let lifted = rotation.rotate_vector(lever);
        let pivot = if folded == 0.0 && lifted.0[1] < y - 1e-5 {
            if weight == 0.0 {
                return false;
            }
            // Only height is constrained. Pivot the remaining lift around the hip.
            let femur = upper.tail - upper.head;
            let Some(lift) = lift_to_height(femur + lifted, femur.0[1] + y) else {
                return false;
            };
            let raised = self.constrained_rotation(thigh, lift * upper.rotation);
            let applied = raised * upper.rotation.inverse();
            self.inputs[thigh.index()].rotation = raised;
            self.inputs[shin.index()].rotation = applied * rotation;
            thigh
        } else {
            self.inputs[shin.index()].rotation = rotation;
            shin
        };
        build_subtree(self.bones, self.geometry, self.inputs, self.root, pivot);
        true
    }

    fn lift_seated_hug(&mut self, thigh: Bone, shin: Bone, target: Position, weight: f32) -> bool {
        let lower = &self.bones[shin.index()];
        let delta = target - lower.tail;
        if weight < 1.0 {
            let mut partial = target;
            partial.0[1] = lower.tail.0[1] + delta.0[1] * (1.0 - weight);
            if !self.solve_two_bone_analytical(thigh, shin, partial, None) {
                return false;
            }
        }
        let upper = &self.bones[thigh.index()];
        let lower = &self.bones[shin.index()];
        let remaining = target.0[1] - lower.tail.0[1];
        if remaining <= 0.0 {
            return true;
        }
        // Keep floor clearance inside the thigh's vertical plane instead of pinning a tiny
        // hip-ankle chord in 2-bone IK, which swings knees sideways or across the midline.
        let femur = upper.tail - upper.head;
        let max_femur_y = (upper.length.0 * 0.999).max(femur.0[1]);
        if let Some(lift) = lift_to_height(femur, (femur.0[1] + remaining).min(max_femur_y)) {
            let raised = self.constrained_rotation(thigh, lift * upper.rotation);
            let applied = raised * upper.rotation.inverse();
            self.inputs[thigh.index()].rotation = raised;
            self.inputs[shin.index()].rotation =
                self.constrained_rotation(shin, applied * lower.rotation);
            build_subtree(self.bones, self.geometry, self.inputs, self.root, thigh);
        }
        let lower = &self.bones[shin.index()];
        let remaining = target.0[1] - lower.tail.0[1];
        if remaining > 1e-4 {
            let span = lower.tail - lower.head;
            let max_shin_y = (lower.length.0 * 0.999).max(span.0[1]);
            if let Some(lift) = lift_to_height(span, (span.0[1] + remaining).min(max_shin_y)) {
                self.inputs[shin.index()].rotation =
                    self.constrained_rotation(shin, lift * lower.rotation);
                build_subtree(self.bones, self.geometry, self.inputs, self.root, shin);
            }
        }
        true
    }

    fn solve_two_bone_analytical(
        &mut self,
        upper: Bone,
        lower: Bone,
        target: Position,
        knee_hint: Option<Position>,
    ) -> bool {
        let h_pos = self.bones[upper.index()].head;
        let k_pos = self.bones[upper.index()].tail;
        let e_pos = self.bones[lower.index()].tail;
        let l1 = self.geometry[upper.index()].length.0;
        let l2 = self.geometry[lower.index()].length.0;
        if l1 <= 1e-5 || l2 <= 1e-5 || self.bones[lower.index()].head.distance(k_pos) > 1e-4 {
            return false;
        }
        let orig_lower = self.inputs[lower.index()].rotation;
        let fk_upper = k_pos - h_pos;

        let d_vec = target - h_pos;
        let d_raw = d_vec.length();
        if d_raw <= 1e-5 {
            return false;
        }
        let d_dir = d_vec.scale(1.0 / d_raw);
        let hint_perp = knee_hint.and_then(|hint| {
            let v = hint - h_pos;
            let proj = v - d_dir.scale(v.dot(d_dir));
            (proj.length_sq() > 1e-6).then(|| proj.normalize_or_zero())
        });
        let knee_aligned = hint_perp.is_none_or(|hint_dir| {
            let cur_perp = (fk_upper - d_dir.scale(fk_upper.dot(d_dir))).normalize_or_zero();
            cur_perp.length_sq() > 1e-6 && cur_perp.dot(hint_dir) > 0.9995
        });
        let ankle = matches!(lower, Bone::LeftLowerLeg | Bone::RightLowerLeg);
        let error = e_pos.distance(target);
        let tolerance = if ankle { ANKLE_TOLERANCE } else { 0.002 };
        if knee_aligned && error <= tolerance {
            return true;
        }

        let min_reach = if ankle && self.constrained {
            let max_flex = KNEE_FLEXION_DEG.to_radians();
            (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * max_flex.cos())
                .max(0.0)
                .sqrt()
                .max((l1 - l2).abs() + 1e-4)
        } else {
            (l1 - l2).abs() + 1e-4
        };
        let outer = l1 + l2;
        let max_reach = (outer - 1e-4).max(min_reach);
        let horiz = (target - e_pos).project_xz().length();
        // Round the square-root cusp near full leg extension when a horizontal ankle
        // target overrides small-compression cusp damping, so sub-millimeter hip/ankle
        // jitter around `l1 + l2` cannot trigger 10-15 mm single-frame knee pops.
        let cusp_width = if ankle && knee_hint.is_none() {
            super::remap(horiz, 0.005, 0.015, 0.0, FULL_EXTENSION_CUSP_WIDTH)
        } else {
            0.0
        };
        let cusp_softened = cusp_width > 0.0 && d_raw > outer - cusp_width;
        let d_soft = if cusp_softened {
            let slack = (outer - d_raw + cusp_width).max(0.0);
            outer - (slack * slack) / (4.0 * cusp_width)
        } else {
            d_raw
        };
        let d = d_soft.clamp(min_reach, max_reach);
        let a = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
        let h = (l1 * l1 - a * a).max(0.0).sqrt();

        let side = if upper.side() == BoneSide::Left {
            1.0
        } else {
            -1.0
        };
        let anatomical_pole = match upper {
            Bone::LeftUpperLeg | Bone::RightUpperLeg => {
                let kneecap = self.inputs[upper.index()]
                    .rotation
                    .rotate_vector(Vector::new(0.0, 0.0, -1.0));
                let upper_dir = fk_upper.scale(l1.recip());
                let lower_dir = (e_pos - k_pos).scale(l2.recip());
                let flexion = super::remap(-lower_dir.dot(kneecap), 0.0, 0.15, 0.0, 1.0);
                if flexion > 0.0 {
                    // On deeply folded legs the kneecap normal approaches -d_dir and becomes
                    // singular; blend smoothly toward the knee-apex bisector.
                    let fold =
                        flexion * super::remap(-upper_dir.dot(lower_dir), 0.0, 0.6, 0.0, 1.0);
                    let apex = (upper_dir - lower_dir).normalize_or_zero();
                    (kneecap.scale(1.0 - fold) + apex.scale(fold)).normalize_or_zero()
                } else {
                    kneecap
                }
            }
            Bone::LeftUpperArm | Bone::RightUpperArm => self.inputs[Bone::UpperChest.index()]
                .rotation
                .rotate_vector(Vector::new(-0.7 * side, -0.5, 0.5)),
            _ => return false,
        };

        let pole_idx = limb_pole_index(upper);
        let prev_perp = pole_idx.and_then(|idx| {
            self.last_poles[idx].and_then(|prev| {
                let proj = prev - d_dir.scale(prev.dot(d_dir));
                (proj.length_sq() > 1e-6).then(|| proj.normalize_or_zero())
            })
        });

        let fallback_proj = anatomical_pole - d_dir.scale(anatomical_pole.dot(d_dir));
        let fallback_proj_len = fallback_proj.length();
        let fallback_perp = if let Some(prev) = prev_perp {
            if fallback_proj_len <= 0.05 {
                prev
            } else {
                let fb = fallback_proj.scale(1.0 / fallback_proj_len);
                let dot = prev.dot(fb).clamp(-1.0, 1.0);
                if dot < -0.2 && fallback_proj_len < 0.5 {
                    prev
                } else {
                    let blend_w = ((fallback_proj_len - 0.05) / 0.20).clamp(0.0, 1.0);
                    if blend_w >= 1.0 {
                        fb
                    } else {
                        let angle = if dot < -0.98 {
                            dot.acos()
                        } else {
                            d_dir.dot(prev.cross(fb)).atan2(dot)
                        };
                        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(d_dir, angle * blend_w)
                            .rotate_vector(prev)
                            .normalize_or_zero()
                    }
                }
            }
        } else if fallback_proj_len > 1e-4 {
            fallback_proj.scale(1.0 / fallback_proj_len)
        } else {
            let ortho = if d_dir.0[0].abs() < 0.9 {
                Vector::X
            } else {
                Vector::Z
            };
            d_dir.cross(ortho).normalize_or_zero()
        };

        let fk_chord = e_pos - h_pos;
        let fk_reach = fk_chord.length();
        let fk_bend = if fk_reach > 1e-4 {
            let chord_dir = fk_chord.scale(1.0 / fk_reach);
            fk_upper - chord_dir.scale(fk_upper.dot(chord_dir))
        } else {
            Vector::ZERO
        };
        let fk_bend_perp = fk_bend - d_dir.scale(fk_bend.dot(d_dir));
        let pole_bend_perp = if ankle && self.geometry[lower.index()].tail.0[2].abs() > 1e-6 {
            // Non-zero `foot_shift` offsets `LowerLeg.tail` along local Z, biasing `fk_bend_perp`
            // even on a straight or slightly flexed knee. Measure pole trust and direction from
            // the `foot_shift`-neutral shin axis so straight legs stay anchored to the kneecap
            // and slightly flexed legs keep their true IMU plane, while leaving `fk_bend_perp`
            // exact for the geometric `(x, forward)` triangle below.
            let lower_tail = self.geometry[lower.index()].tail;
            let neutral_e = k_pos
                + orig_lower.rotate_vector(Vector::new(lower_tail.0[0], lower_tail.0[1], 0.0));
            let neutral_chord = neutral_e - h_pos;
            let neutral_reach = neutral_chord.length();
            let neutral_bend = if neutral_reach > 1e-4 {
                let chord_dir = neutral_chord.scale(1.0 / neutral_reach);
                fk_upper - chord_dir.scale(fk_upper.dot(chord_dir))
            } else {
                Vector::ZERO
            };
            neutral_bend - d_dir.scale(neutral_bend.dot(d_dir))
        } else {
            fk_bend_perp
        };
        let raw_pole = if let Some(hint_dir) = hint_perp {
            hint_dir
        } else {
            // Hyperextension points opposite the knee pole. Blending toward it swings
            // the knee sideways when floor contact shortens an almost straight leg.
            let bend = if ankle {
                pole_bend_perp.dot(fallback_perp)
            } else {
                pole_bend_perp.length()
            };
            let trust_t = ((bend - 0.01) / 0.04).clamp(0.0, 1.0);
            let trust = trust_t * trust_t * (3.0 - 2.0 * trust_t);
            if trust <= 0.0 {
                fallback_perp
            } else if trust >= 1.0 {
                pole_bend_perp.normalize_or_zero()
            } else {
                let fk_dir = pole_bend_perp.normalize_or_zero();
                let dot = fallback_perp.dot(fk_dir).clamp(-1.0, 1.0);
                let angle = if dot < -0.98 {
                    let sign = prev_perp.map_or(1.0, |p| {
                        if d_dir.dot(fallback_perp.cross(p)) >= 0.0 {
                            1.0
                        } else {
                            -1.0
                        }
                    });
                    sign * dot.acos()
                } else {
                    d_dir.dot(fallback_perp.cross(fk_dir)).atan2(dot)
                };
                Rotation::<WorldSpace, WorldSpace>::from_axis_angle(d_dir, angle * trust)
                    .rotate_vector(fallback_perp)
                    .normalize_or_zero()
            }
        };
        let pole = if ankle
            && hint_perp.is_none()
            && self.dt > 0.0
            && self.dt <= 0.1
            && let Some(prev) = prev_perp
        {
            let leg_idx = usize::from(upper.side() == BoneSide::Right);
            if self.knee_bends[leg_idx].is_some() {
                prev
            } else {
                let dot = prev.dot(raw_pole).clamp(-1.0, 1.0);
                let angle = if dot < -0.98 {
                    dot.acos()
                } else {
                    d_dir.dot(prev.cross(raw_pole)).atan2(dot)
                };
                // Damp high-frequency swivel noise near straight legs while staying snappy
                // on deep knee bends or fast intentional turns.
                let bend_depth = super::remap(h, 0.04, 0.16, 0.0, 1.0);
                let turn_mag = super::remap(
                    angle.abs(),
                    6.0_f32.to_radians(),
                    30.0_f32.to_radians(),
                    0.0,
                    1.0,
                );
                let tau = KNEE_POLE_TAU_SLOW_S
                    + (KNEE_POLE_TAU_FAST_S - KNEE_POLE_TAU_SLOW_S) * bend_depth.max(turn_mag);
                let alpha = 1.0 - (-self.dt / tau).exp();
                let smoothed =
                    Rotation::<WorldSpace, WorldSpace>::from_axis_angle(d_dir, angle * alpha)
                        .rotate_vector(prev)
                        .normalize_or_zero();
                // Blend smoothly from FK's `raw_pole` into temporal pole damping as ankle
                // correction grows from 0 to 8 mm so touching floor_clip or finishing a
                // skating fade never snaps the knee sideways by 10 mm in a single frame.
                let entry_t = super::remap(error, 0.0, IK_POLE_ENTRY_BLEND_M, 0.0, 1.0);
                let entry_w = entry_t * entry_t * (3.0 - 2.0 * entry_t);
                if entry_w >= 1.0 {
                    smoothed
                } else if entry_w <= 0.0 {
                    raw_pole
                } else {
                    let sdot = raw_pole.dot(smoothed).clamp(-1.0, 1.0);
                    let sangle = if sdot < -0.98 {
                        sdot.acos()
                    } else {
                        d_dir.dot(raw_pole.cross(smoothed)).atan2(sdot)
                    };
                    Rotation::<WorldSpace, WorldSpace>::from_axis_angle(d_dir, sangle * entry_w)
                        .rotate_vector(raw_pole)
                        .normalize_or_zero()
                }
            }
        } else {
            raw_pole
        };
        if let Some(idx) = pole_idx {
            self.last_poles[idx] = Some(pole);
        }

        let mut bend = pole.scale(h);
        let mut damped_cusp = false;
        if ankle && knee_hint.is_none() {
            // Turning the hip-ankle axis alone does not require a new knee bend.
            // Decompose `fk_bend_perp` in the raw pole basis so temporal pole damping takes effect.
            let radius = fk_bend_perp.length();
            let raw_lateral = d_dir.cross(raw_pole);
            let lateral = d_dir.cross(pole);
            let x = fk_bend_perp.dot(raw_lateral) * (h / radius.max(h).max(1e-5));
            let z = (h * h - x * x).max(0.0).sqrt();
            // Measure both floor passes from FK so the second cannot amplify the first,
            // unless Pass 1 already bent the knee forward for a horizontal skating target.
            let index = usize::from(upper.side() == BoneSide::Right);
            let (reach, forward) =
                *self.knee_bends[index].get_or_insert((fk_reach, fk_bend_perp.dot(raw_pole)));
            let travel = (reach - d_raw).max(0.0) + horiz;
            let hyper_t = super::remap(forward, 0.0, -0.015, 0.0, 1.0);
            let hyper_w = hyper_t * hyper_t * (3.0 - 2.0 * hyper_t);
            let max_travel = STRAIGHT_KNEE_TRAVEL_PER_COMPRESSION
                + (HYPEREXTENDED_KNEE_TRAVEL_PER_COMPRESSION
                    - STRAIGHT_KNEE_TRAVEL_PER_COMPRESSION)
                    * hyper_w;
            let adjusted = (forward + max_travel * travel).clamp(-z, z);
            damped_cusp = adjusted.abs() < z - 1e-4 || cusp_softened;
            if horiz > ANKLE_TOLERANCE {
                self.knee_bends[index] = Some((d_raw, adjusted));
            }
            bend = lateral.scale(x) + pole.scale(adjusted);
        }
        let k_target = h_pos + d_dir.scale(a) + bend;
        let old_upper = self.inputs[upper.index()].rotation;
        let mut new_upper =
            Rotation::<WorldSpace, WorldSpace>::from_two_vectors(fk_upper, k_target - h_pos)
                * old_upper;
        if !self.inputs[upper.index()].rotation_active && h > 1e-4 {
            let local_bend_axis = match upper {
                Bone::LeftUpperLeg | Bone::RightUpperLeg => Vector::X.scale(-1.0),
                Bone::LeftUpperArm => Vector::Z,
                Bone::RightUpperArm => Vector::Z.scale(-1.0),
                _ => Vector::X,
            };
            let upper_dir = (k_target - h_pos).normalize_or_zero();
            let world_bend_axis = pole.cross(d_dir).normalize_or_zero();
            let cur_axis = new_upper.rotate_vector(local_bend_axis);
            let cur_proj =
                (cur_axis - upper_dir.scale(cur_axis.dot(upper_dir))).normalize_or_zero();
            let dst_proj = (world_bend_axis - upper_dir.scale(world_bend_axis.dot(upper_dir)))
                .normalize_or_zero();
            if cur_proj.length_sq() > 1e-6 && dst_proj.length_sq() > 1e-6 {
                let twist_angle = upper_dir
                    .dot(cur_proj.cross(dst_proj))
                    .atan2(cur_proj.dot(dst_proj));
                let twist_align =
                    Rotation::<WorldSpace, WorldSpace>::from_axis_angle(upper_dir, twist_angle);
                new_upper = twist_align * new_upper;
            }
        }
        let adjusted_u = self.constrained_rotation(upper, new_upper);
        let delta_u = adjusted_u * old_upper.inverse();
        let chain = [upper, lower];
        rotate_chain(self.inputs, &chain, delta_u);
        build_bone(self.bones, self.geometry, self.inputs, self.root, upper);

        let k_actual = self.bones[upper.index()].tail;
        let tracked_dir = self.inputs[lower.index()]
            .rotation_active
            .then(|| (e_pos - k_pos).normalize_or_zero())
            .filter(|dir| dir.length_sq() > 1e-6);
        let (direction, rotation) = if let Some(dir) = tracked_dir {
            (dir, orig_lower)
        } else {
            build_bone(self.bones, self.geometry, self.inputs, self.root, lower);
            (
                self.bones[lower.index()].tail - k_actual,
                self.inputs[lower.index()].rotation,
            )
        };
        let proposed_lower =
            Rotation::<WorldSpace, WorldSpace>::from_two_vectors(direction, target - k_actual)
                * rotation;
        self.inputs[lower.index()].rotation = self.constrained_rotation(lower, proposed_lower);
        build_bone(self.bones, self.geometry, self.inputs, self.root, lower);

        if !damped_cusp
            && self.bones[lower.index()].tail.distance(target) > 0.002
            && d_raw > min_reach
            && d_raw < l1 + l2
        {
            for iteration in 0..20 {
                if (self.bones[lower.index()].tail - target).length_sq() <= 0.002 * 0.002 {
                    break;
                }
                let index = chain.len() - 1 - iteration % chain.len();
                let moving = &chain[index..];
                if self.adjust(lower, moving, target) {
                    for &bone in moving {
                        build_bone(self.bones, self.geometry, self.inputs, self.root, bone);
                    }
                }
            }
        }
        // Heel lift reads the solved foot immediately. Hands rebuild after wrist constraints.
        if ankle {
            let foot = lower.children()[0];
            build_subtree(self.bones, self.geometry, self.inputs, self.root, foot);
        }
        true
    }

    fn constrained_rotation(&self, bone: Bone, proposed: Orientation) -> Orientation {
        if !self.constrained {
            return proposed;
        }
        let parent = constraint_parent(bone)
            .map_or(Orientation::IDENTITY, |p| self.inputs[p.index()].rotation);
        constrain(bone, parent, proposed, self.constraint_mode)
    }

    fn adjust(&mut self, end: Bone, chain: &[Bone], target: Position) -> bool {
        let bone = chain[0];
        let joint = self.bones[bone.index()].head;
        let working = self.bones[end.index()].tail - joint;
        let goal = target - joint;
        if working.length_sq().min(goal.length_sq()) <= f32::EPSILON {
            return false;
        }
        let old = self.inputs[bone.index()].rotation;
        let mut offset = Rotation::<WorldSpace, WorldSpace>::from_two_vectors(working, goal);
        if offset.xyzw()[3] == 0.0 {
            let half_turn = LocalRotation::from_axis_angle(Vector::X, std::f32::consts::PI);
            offset = old * half_turn * old.inverse();
        }
        if self.constrained
            && let Some(cone) = offset_cone(bone)
        {
            let local = old.inverse() * offset * old;
            let twist = twist_about(local, Vector::X);
            offset = old * limit_angle(local * twist.inverse(), cone) * twist * old.inverse();
        }
        let adjusted = self.constrained_rotation(bone, offset * old);
        let offset = adjusted * old.inverse();
        rotate_chain(self.inputs, chain, offset);
        true
    }
}

fn rotate_chain(
    inputs: &mut [InputSample; BONE_COUNT],
    chain: &[Bone],
    offset: Rotation<WorldSpace, WorldSpace>,
) {
    for &bone in chain {
        let rotation = &mut inputs[bone.index()].rotation;
        *rotation = offset * *rotation;
    }
}

fn preferred_rotation(bone: Bone) -> Option<LocalRotation> {
    use Bone::*;
    let rad = f32::to_radians;
    let side = if bone.side() == BoneSide::Left {
        1.0
    } else {
        -1.0
    };
    let axis = match bone {
        LeftUpperArm | RightUpperArm => {
            Vector::new(rad(-45.0), side * rad(90.0), side * rad(-100.0))
        }
        LeftLowerArm | RightLowerArm => Vector::Y.scale(side * rad(70.0)),
        LeftUpperLeg | RightUpperLeg => Vector::X.scale(rad(35.0)),
        LeftLowerLeg | RightLowerLeg => Vector::X.scale(rad(-20.0)),
        _ => return None,
    };
    Some(LocalRotation::from_axis_angle(axis, axis.length()))
}

fn offset_cone(bone: Bone) -> Option<f32> {
    use Bone::*;
    match bone {
        LeftLowerLeg | RightLowerLeg => Some(0.2_f32.to_radians()),
        LeftUpperLeg | RightUpperLeg | LeftUpperArm | RightUpperArm | LeftLowerArm
        | RightLowerArm => Some(5.0_f32.to_radians()),
        _ => None,
    }
}
pub(super) fn limit_angle(rotation: LocalRotation, max: f32) -> LocalRotation {
    if max >= std::f32::consts::PI {
        return rotation;
    }
    let [x, y, z, w] = rotation.xyzw();
    let v = Vector::<BoneSpace>::new(x, y, z);
    let magnitude = (max.clamp(0.0, std::f32::consts::PI) * 0.5).sin();
    if v.length_sq() <= magnitude * magnitude {
        rotation
    } else {
        let [x, y, z] = v.normalize_or_zero().scale(magnitude).0;
        let w_mag = (1.0 - magnitude * magnitude).max(0.0).sqrt();
        LocalRotation::try_from_xyzw([x, y, z, w_mag.copysign(w)])
            .unwrap_or(LocalRotation::IDENTITY)
    }
}

fn hinge(
    local: LocalRotation,
    axis: Vector<BoneSpace>,
    min: f32,
    max: f32,
    deviation: f32,
) -> LocalRotation {
    let twist = twist_about(local, axis);
    let swing = local * twist.inverse();
    let [x, y, z, w] = twist.xyzw();
    let angle = Angle::from_radians(2.0 * Vector::new(x, y, z).dot(axis).atan2(w));
    let min = Angle::from_degrees(min);
    let max = Angle::from_degrees(max);
    let twist = if (min.radians()..=max.radians()).contains(&angle.radians()) {
        twist
    } else {
        let limit = if angle.signed_radians_to(min).abs() < angle.signed_radians_to(max).abs() {
            min
        } else {
            max
        };
        LocalRotation::from_axis_angle(axis, limit.radians())
    };
    limit_angle(swing, deviation) * twist
}

fn swing_twist(local: LocalRotation, max_twist: f32, max_swing: f32) -> LocalRotation {
    let (swing, twist) = local.swing_twist_y();
    limit_angle(swing, max_swing.to_radians()) * limit_angle(twist, max_twist.to_radians())
}

fn constrain_ankle_local_quat(
    local: LocalRotation,
    z_min: f32,
    z_max: f32,
    max_y_rad: f32,
) -> LocalRotation {
    let flex = twist_about(local, Vector::X);
    let [fx, fy, fz, fw] = flex.xyzw();
    let x_angle = Angle::from_radians(
        2.0 * Vector::<BoneSpace>::new(fx, fy, fz)
            .dot(Vector::X)
            .atan2(fw),
    );
    // Allow up to +110° dorsiflexion (+X) so deep squats and floor kneeling (where `floor_clip`
    // lifts the ankle above the knee and pitches the shin past horizontal `-95°..-108°`) never
    // gimbal-flip or force a physically flat foot tracker downward onto its toes.
    let x_min = Angle::from_degrees(-60.0);
    let x_max = Angle::from_degrees(110.0);
    let x_clamped = if (x_min.radians()..=x_max.radians()).contains(&x_angle.radians()) {
        x_angle
    } else if x_angle.signed_radians_to(x_min).abs() < x_angle.signed_radians_to(x_max).abs() {
        x_min
    } else {
        x_max
    };
    let flex_out = LocalRotation::from_axis_angle(Vector::X, x_clamped.radians());

    // During deep dorsiflexion (`+35°..+85°`, half-squats and floor kneeling), knee-flexed shin
    // tibial twist (`±45°`) maps onto the foot's residual Z/Y axes; widen the tighter 30° eversion
    // and twist bounds smoothly so physically flat feet never pitch onto their toes (`显示点地`).
    let rad = f32::to_radians;
    let x_deg = x_clamped.radians().to_degrees();
    let dorsi_t = ((x_deg - 35.0) / 50.0).clamp(0.0, 1.0);
    let dorsi_w = dorsi_t * dorsi_t * (3.0 - 2.0 * dorsi_t);
    let dorsi_roll = rad(30.0 + 20.0 * dorsi_w);
    let z_min_eff = z_min.min(-dorsi_roll);
    let z_max_eff = z_max.max(dorsi_roll);
    let max_y_eff = max_y_rad + dorsi_w * (rad(42.0) - max_y_rad).max(0.0);

    // Residual subtalar roll (+Z) and internal/external twist (+Y) in the foot's pitched frame.
    let rem = flex.inverse() * local;
    let roll_z = twist_about(rem, Vector::Z);
    let [zx, zy, zz, zw] = roll_z.xyzw();
    let z_angle = Angle::from_radians(
        2.0 * Vector::<BoneSpace>::new(zx, zy, zz)
            .dot(Vector::Z)
            .atan2(zw),
    )
    .radians();
    let roll_out = LocalRotation::from_axis_angle(Vector::Z, z_angle.clamp(z_min_eff, z_max_eff));

    let rem_y = rem * roll_z.inverse();
    let y_out = limit_angle(rem_y, max_y_eff);
    flex_out * y_out * roll_out
}

fn constrain_ankle_anatomical(parent: Orientation, child: Orientation, side: f32) -> Orientation {
    let rad = f32::to_radians;
    let (z_min, z_max) = if side > 0.0 {
        // LeftFoot (-X side): +Z tilts sole (-Y) toward +X (inward = inversion), -Z is eversion.
        (rad(-30.0), rad(55.0))
    } else {
        // RightFoot (+X side): -Z tilts sole (-Y) toward -X (inward = inversion), +Z is eversion.
        (rad(-55.0), rad(30.0))
    };

    let local = parent.inverse() * child;
    // At -155° the nearest flexion limit switches from -60° to +110°.
    let confidence = super::fade(local.xyzw()[3].abs(), rad(60.0).cos(), rad(72.5).cos());
    if confidence == 0.0 {
        return parent;
    }
    let q_quat = constrain_ankle_local_quat(local, z_min, z_max, rad(25.0));

    // Work strictly in the intrinsic shin-local joint frame (`local = parent^-1 * child`) so
    // external/internal leg rotation or lying supine never hits a world-+Y projection singularity
    // or flips hemisphere sign. In plantarflexion (`l_zy > 0`) while forward-facing (`l_zz > 0.15`),
    // decouple shin-axis yaw (`±25°`) first so cross-legged twist does not alias into inversion;
    // in dorsiflexion (`l_zy <= 0`, squats and floor kneeling up to `+110°`), `q_quat` extracts
    // sagittal pitch first without any ±90° Euler gimbal flip. Both agree identically at `l_zy == 0`.
    let [[_, _, l_zx], [_, _, l_zy], [_, _, l_zz]] = local.to_mat3();
    let constrained = if l_zy > 0.0 && l_zz > 0.15 {
        let w_plantar = (l_zy / 0.25).clamp(0.0, 1.0);
        let w_zz = ((l_zz - 0.15) / 0.25).clamp(0.0, 1.0);
        let t = w_plantar * w_zz;
        let w = t * t * (3.0 - 2.0 * t);
        let y_rel = l_zx.atan2(l_zz);
        let y_clamped = y_rel.clamp(rad(-25.0), rad(25.0));
        let strip_y = LocalRotation::from_axis_angle(Vector::Y, -y_rel);
        let tilt_local = strip_y * local;
        let tilt_out = constrain_ankle_local_quat(tilt_local, z_min, z_max, rad(15.0));
        let apply_y = LocalRotation::from_axis_angle(Vector::Y, y_clamped);
        let q_ydec = apply_y * tilt_out;
        q_quat.slerp(q_ydec, w)
    } else {
        q_quat
    };
    if confidence < 1.0 {
        parent * LocalRotation::IDENTITY.slerp(constrained, confidence)
    } else {
        parent * constrained
    }
}

fn constrain_knee(
    local: LocalRotation,
    mode: JointConstraintMode,
    max_flexion_deg: f32,
) -> LocalRotation {
    let rad = f32::to_radians;
    if mode == JointConstraintMode::Classic {
        return hinge(
            local,
            Vector::X,
            -max_flexion_deg,
            CLASSIC_KNEE_EXTENSION_DEG,
            rad(65.0),
        );
    }
    // Extract primary sagittal flexion (`Vector::X`) FIRST so deep knee flexion
    // (`-135°..-165°` when kneeling or folding legs) never hits `swing_twist_y()`'s 180° pole
    // or magnifies small varus offsets by `1 / cos(flex / 2)`.
    let flex = twist_about(local, Vector::X);
    let [x, y, z, w] = flex.xyzw();
    let angle =
        Angle::from_radians(2.0 * Vector::<BoneSpace>::new(x, y, z).dot(Vector::X).atan2(w));
    let min = Angle::from_degrees(-max_flexion_deg);
    let max = Angle::from_degrees(ANATOMICAL_KNEE_EXTENSION_DEG);
    let clamped_angle = if (min.radians()..=max.radians()).contains(&angle.radians()) {
        angle
    } else if angle.signed_radians_to(min).abs() < angle.signed_radians_to(max).abs() {
        min
    } else {
        max
    };
    let flex_clamped = LocalRotation::from_axis_angle(Vector::X, clamped_angle.radians());
    let rem = flex.inverse() * local;
    let (varus, twist_y) = rem.swing_twist_y();
    let raw_flex_deg = (-clamped_angle.radians().to_degrees()).max(0.0);
    let flex_deg = raw_flex_deg.min(90.0);
    // Above 90° flexion, smoothly widen varus (22°->36°) and tibial yaw (45°->60°)
    // to absorb cross-legged thigh-strap skin-twist lag while keeping 0°..=90° unchanged.
    let deep_u = super::remap(raw_flex_deg, 90.0, 140.0, 0.0, 1.0);
    let deep_t = deep_u * deep_u * (3.0 - 2.0 * deep_u);
    let max_varus = 22.0 + 14.0 * deep_t;
    let max_yaw = 20.0 + (45.0 - 20.0) * (flex_deg / 90.0) + 15.0 * deep_t;
    flex_clamped * limit_angle(varus, rad(max_varus)) * limit_angle(twist_y, rad(max_yaw))
}

fn project_elbow_for_axis(
    local: LocalRotation,
    true_pronation: LocalRotation,
    axis: Vector<BoneSpace>,
    swing_angle_along_axis: f32,
    max_carry: f32,
) -> LocalRotation {
    let rad = f32::to_radians;
    let max_flex = rad(165.0);
    // Extract positive flexion `[0°, 165°]` from the pronation-invariant forearm bone direction
    // (`local * -Y`). Within the physiological carrying cone (`carry <= 35°`), `rem.swing_twist_y()`
    // recovers exact intrinsic forearm pronation; when out-of-plane `carry` approaches `180°`
    // (`carry >= 110°`), blend axial twist to `true_pronation` so `rem.swing_twist_y()` never wraps
    // across `±180°` or triggers a discrete `alpha` jump.
    let (flex_clamped, flex_for_rem) = if swing_angle_along_axis <= 0.0 {
        (LocalRotation::IDENTITY, LocalRotation::IDENTITY)
    } else if swing_angle_along_axis <= max_flex {
        let flex = LocalRotation::from_axis_angle(axis, swing_angle_along_axis);
        (flex, flex)
    } else {
        (
            LocalRotation::from_axis_angle(axis, max_flex),
            LocalRotation::from_axis_angle(axis, swing_angle_along_axis),
        )
    };
    let neg_y = Vector::Y.scale(-1.0);
    let rem = flex_for_rem.inverse() * local;
    let carry = LocalRotation::from_two_vectors(neg_y, rem.rotate_vector(neg_y));
    let carry_angle = carry.angle_between(LocalRotation::IDENTITY);
    let pronation = if carry_angle >= rad(72.0) {
        true_pronation
    } else {
        let rem_pronation = carry.inverse() * rem;
        if carry_angle <= rad(24.0) {
            rem_pronation
        } else {
            let w = (carry_angle - rad(24.0)) / rad(48.0);
            rem_pronation.slerp(true_pronation, w)
        }
    };
    flex_clamped * limit_angle(carry, max_carry) * limit_angle(pronation, rad(95.0))
}

fn constrain_elbow_anatomical(local: LocalRotation, side: f32) -> LocalRotation {
    let rad = f32::to_radians;
    let neg_y = Vector::Y.scale(-1.0);
    let target_dir = local.rotate_vector(neg_y);
    let full_swing = LocalRotation::from_two_vectors(neg_y, target_dir);
    let true_pronation = full_swing.inverse() * local;
    let [dx, dy, dz] = target_dir.0;
    let horiz = dx.hypot(dz);
    let theta = horiz.atan2(-dy);
    let scale = if horiz > 1e-6 { theta / horiz } else { 1.0 };
    let vx = -dz * scale;
    let vz = side * dx * scale;
    // Near extension, reverse swing can masquerade as carry. Leave deep hinge selection intact.
    let extension_carry = vx.max(vz).clamp(0.0, rad(22.0));
    let t = ((theta - rad(45.0)) / rad(45.0)).clamp(0.0, 1.0);
    let max_carry = extension_carry + (rad(22.0) - extension_carry) * t * t * (3.0 - 2.0 * t);
    let carry_hi = rad(25.0).sin();
    let carry_lo = rad(46.0).sin();

    let eval = |alpha: f32| -> (LocalRotation, f32, f32) {
        let (s, c) = alpha.sin_cos();
        let axis = Vector::new(c, 0.0, side * s);
        let log_along = vx * c + vz * s;
        // Project onto the great-circle flexion plane orthogonal to `axis` (`f_dot = target_dir · (axis × -Y)`)
        // so lateral cubitus-valgus carrying angle (`<= 22°`) at deep flexion (`130°..165°`) is not
        // foreshortened by tangent-space log distortion, blending smoothly back to `log_along`
        // outside the carrying cone or as `az_off -> 90°`.
        let f_dot = side * s * dx - c * dz;
        let axis_abs = (c * dx + side * s * dz).abs();
        let swing_along = if f_dot <= 0.0 {
            log_along
        } else {
            let az_off = axis_abs.atan2(f_dot);
            let taper = if az_off <= rad(72.0) {
                1.0
            } else if az_off >= rad(88.0) {
                0.0
            } else {
                let u = (rad(88.0) - az_off) / rad(16.0);
                u * u * (3.0 - 2.0 * u)
            };
            let base_along = if axis_abs < carry_lo {
                let sph_along = f_dot.atan2(-dy);
                let w_carry = if axis_abs <= carry_hi {
                    1.0
                } else {
                    (carry_lo - axis_abs) / (carry_lo - carry_hi)
                };
                let az_hi = rad(41.0);
                let w_az = if az_off <= az_hi {
                    1.0
                } else {
                    (std::f32::consts::FRAC_PI_2 - az_off) / (std::f32::consts::FRAC_PI_2 - az_hi)
                };
                let w = w_carry * w_az;
                log_along + w * (sph_along - log_along)
            } else {
                log_along
            };
            taper * base_along
        };
        let out = project_elbow_for_axis(local, true_pronation, axis, swing_along, max_carry);
        let rot_err = local.angle_between(out);
        let out_dir = out.rotate_vector(neg_y);
        let dir_err = target_dir.dot(out_dir).clamp(-1.0, 1.0).acos();
        // Weight forearm bone-axis deflection heavily over axial `+Y` pronation clamping so
        // spherical holonomy never deflects the forearm off its true 3D bend plane just to shave
        // excess pronation when `|twist_y| > 95°`.
        (out, rot_err, 4.0 * dir_err + rot_err)
    };
    // Project onto the active `f_dot >= 0` sub-interval `[lo_alpha, hi_alpha]` of the physiological
    // anterior-medial humeral hinge sector `α ∈ [0°, 90°]` (`+X` palms-to-thighs forward flexion
    // through `45°` neutral hang to `+side * Z` medial flexion) so narrow boundary wedges near
    // `az = ±180°` or `-90°` never get stranded on the flat `f_dot <= 0` plateau.
    let az = (side * dx).atan2(-dz);
    let lo_alpha = (az - std::f32::consts::FRAC_PI_2).max(0.0);
    let hi_alpha = (az + std::f32::consts::FRAC_PI_2).min(std::f32::consts::FRAC_PI_2);
    if horiz <= 1e-6 || lo_alpha >= hi_alpha {
        return eval(0.0).0;
    }
    let span = hi_alpha - lo_alpha;
    let step = span / 6.0;
    let mut best_alpha = lo_alpha;
    let (mut best_out, mut best_rot_err, mut best_cost) = eval(lo_alpha);
    if best_rot_err <= 1e-5 {
        return best_out;
    }
    for k in 1..=6 {
        let alpha = lo_alpha + (k as f32) * step;
        let (out, rot_err, cost) = eval(alpha);
        if cost < best_cost {
            best_cost = cost;
            best_rot_err = rot_err;
            best_alpha = alpha;
            best_out = out;
            if best_rot_err <= 1e-5 {
                return best_out;
            }
        }
    }
    let mut half_span = 0.5 * step;
    for _ in 0..8 {
        for cand in [
            (best_alpha - half_span).max(lo_alpha),
            (best_alpha + half_span).min(hi_alpha),
        ] {
            let (out, rot_err, cost) = eval(cand);
            if cost < best_cost {
                best_cost = cost;
                best_rot_err = rot_err;
                best_alpha = cand;
                best_out = out;
            }
        }
        if best_rot_err <= 1e-5 {
            break;
        }
        half_span *= 0.5;
    }
    best_out
}

fn constrain(
    bone: Bone,
    parent: Orientation,
    child: Orientation,
    mode: JointConstraintMode,
) -> Orientation {
    use Bone::*;
    let local = parent.inverse() * child;
    let rad = f32::to_radians;
    let side = if bone.side() == BoneSide::Left {
        1.0
    } else {
        -1.0
    };
    let anatomical = mode == JointConstraintMode::Anatomical;
    let result = match bone {
        LeftShoulder | RightShoulder => {
            if anatomical {
                swing_twist(local, 60.0, 55.0)
            } else {
                swing_twist(local, 105.0, 70.0)
            }
        }
        LeftUpperArm | RightUpperArm => hinge(
            local,
            Vector::Y.scale(side),
            -40.0,
            125.0,
            std::f32::consts::PI,
        ),
        LeftLowerArm | RightLowerArm => {
            if anatomical {
                constrain_elbow_anatomical(local, side)
            } else {
                hinge(local, Vector::Z.scale(-side), -160.0, 0.0, rad(90.0))
            }
        }
        LeftHand | RightHand => swing_twist(local, 70.0, 95.0),
        UpperChest => {
            if anatomical {
                swing_twist(local, 90.0, 85.0)
            } else {
                swing_twist(local, 95.0, 105.0)
            }
        }
        LowerChest => swing_twist(local, 30.0, 40.0),
        UpperWaist => swing_twist(local, 35.0, 60.0),
        LowerWaist => swing_twist(local, 35.0, 55.0),
        Hip => {
            if anatomical {
                swing_twist(local, 45.0, 70.0)
            } else {
                swing_twist(local, 50.0, 80.0)
            }
        }
        LeftUpperLeg | RightUpperLeg => hinge(local, Vector::X, -50.0, 165.0, rad(90.0)),
        LeftLowerLeg | RightLowerLeg => constrain_knee(local, mode, KNEE_FLEXION_DEG),
        LeftFoot | RightFoot => {
            if anatomical {
                return constrain_ankle_anatomical(parent, child, side);
            } else {
                hinge(local, Vector::X, -45.0, 110.0, rad(55.0))
            }
        }
        LeftThumbMetacarpal | RightThumbMetacarpal => {
            hinge(local, Vector::X.scale(-1.0), -80.0, 100.0, rad(55.0))
        }
        LeftThumbProximal | LeftThumbDistal | RightThumbProximal | RightThumbDistal => {
            hinge(local, Vector::X.scale(-1.0), -5.0, 100.0, rad(3.0))
        }
        _ if bone.region() == BoneRegion::Toes => {
            hinge(local, Vector::X.scale(-1.0), -70.0, 90.0, rad(30.0))
        }
        _ if matches!(bone.region(), BoneRegion::LeftHand | BoneRegion::RightHand) => {
            if matches!(bone.parent(), Some(LeftHand | RightHand)) {
                hinge(local, Vector::Z.scale(side), -65.0, 110.0, rad(30.0))
            } else {
                hinge(local, Vector::Z.scale(side), -5.0, 110.0, rad(3.0))
            }
        }
        _ => return child,
    };
    parent * result
}

fn constraint_parent(bone: Bone) -> Option<Bone> {
    match bone {
        // Keep topological attachment at Neck.tail (C7/T1) while constraining against UpperChest
        // so turning the head does not drag active shoulder trackers.
        Bone::LeftShoulder | Bone::RightShoulder => Some(Bone::UpperChest),
        _ => bone.parent(),
    }
}

pub(super) fn constrain_observations(
    inputs: &mut [InputSample; BONE_COUNT],
    mode: JointConstraintMode,
) {
    constrain_bone_list(inputs, mode, &Bone::ALL);
}

pub(super) fn constrain_head_neck_observations(
    inputs: &mut [InputSample; BONE_COUNT],
    mode: JointConstraintMode,
) {
    constrain_bone_list(inputs, mode, &[Bone::Head, Bone::Neck]);
}

pub(super) fn constrain_upper_body_observations(
    inputs: &mut [InputSample; BONE_COUNT],
    mode: JointConstraintMode,
) {
    use Bone::*;
    const UPPER: [Bone; 15] = [
        Head,
        Neck,
        UpperChest,
        LowerChest,
        UpperWaist,
        LowerWaist,
        Hip,
        LeftShoulder,
        LeftUpperArm,
        LeftLowerArm,
        LeftHand,
        RightShoulder,
        RightUpperArm,
        RightLowerArm,
        RightHand,
    ];
    constrain_bone_list(inputs, mode, &UPPER);
}

fn constrain_bone_list(
    inputs: &mut [InputSample; BONE_COUNT],
    mode: JointConstraintMode,
    bones: &[Bone],
) {
    for &bone in bones {
        let index = bone.index();
        if !inputs[index].rotation_active {
            let [_, upper, _, hand] = match bone {
                Bone::LeftLowerArm => super::FALLBACK_ARMS[0],
                Bone::RightLowerArm => super::FALLBACK_ARMS[1],
                _ => continue,
            };
            if mode != JointConstraintMode::Anatomical
                || !inputs[upper.index()].rotation_active
                || !inputs[hand.index()].rotation_active
            {
                continue;
            }
        }
        if bone == Bone::UpperChest && !inputs[Bone::Neck.index()].rotation_active {
            if inputs[Bone::Head.index()].rotation_active {
                // Without a physical Neck tracker, constrain UpperChest against Head using the
                // full head-to-chest ROM so deep look-down never drags an upright chest forward.
                let head = inputs[Bone::Head.index()].rotation;
                let chest = inputs[index].rotation;
                let limited = constrain(bone, head, chest, JointConstraintMode::Classic);
                let confidence = super::head_chest_confidence(chest.inverse() * head);
                inputs[index].rotation = if confidence < 1.0 {
                    chest.slerp(limited, confidence)
                } else {
                    limited
                };
            }
            continue;
        }
        if let Some(parent) = constraint_parent(bone) {
            inputs[index].rotation = constrain(
                bone,
                inputs[parent.index()].rotation,
                inputs[index].rotation,
                mode,
            );
        }
    }
}

pub(super) fn constrain_feet(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    raw_foot_rotations: [Option<Orientation>; 2],
    root: Position,
    mode: JointConstraintMode,
) {
    for (side_idx, [_, shin, foot]) in super::LEGS.into_iter().enumerate() {
        let foot_idx = foot.index();
        if inputs[foot_idx].rotation_active {
            let base_foot = raw_foot_rotations[side_idx].unwrap_or(inputs[foot_idx].rotation);
            inputs[foot_idx].rotation =
                constrain(foot, inputs[shin.index()].rotation, base_foot, mode);
            build_subtree(bones, geometry, inputs, root, foot);
        }
    }
}

pub(super) fn adjust_knee_separation(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    root: Position,
    angle: f32,
    positional_legs: [bool; 2],
    targets: &Targets,
) {
    let right = bones[Bone::Hip.index()].rotation.rotate_vector(Vector::X);
    let offset = right.scale(angle.tan());
    for (i, [thigh, shin, _]) in super::LEGS.into_iter().enumerate() {
        let upper = thigh.index();
        let lower = shin.index();
        let fixed = positional_legs[i];
        if targets[upper].is_some() || (!fixed && !inputs[upper].rotation_active) {
            continue;
        }
        let hip = bones[upper].head;
        let knee = bones[upper].tail;
        let ankle = bones[lower].tail;
        let femur = knee - hip;
        let side = if i == 0 { -1.0 } else { 1.0 };
        let shift = offset.scale(side * geometry[upper].length.0);
        // With the ankle fixed, the knee can swivel on a circle around the hip-ankle axis.
        let axis = (ankle - hip).normalize_or_zero();
        let center = axis.scale(femur.dot(axis));
        let spoke = femur - center;
        let desired = femur + shift;
        // Near extension or pure adduction, swiveling cannot move the knee laterally.
        let leverage = spoke.cross(axis).dot(right).abs();
        let distance = shift.length();
        let target = if leverage > distance {
            let radial = desired - axis.scale(desired.dot(axis));
            let weight = super::remap(leverage, distance, 2.0 * distance, 0.0, 1.0);
            if fixed {
                center
                    + spoke
                        .lerp(radial, weight)
                        .normalize_or_zero()
                        .scale(spoke.length())
            } else {
                let swivel = center + radial.normalize_or_zero().scale(spoke.length());
                desired.lerp(swivel, weight)
            }
        } else if fixed {
            continue;
        } else {
            desired
        };
        inputs[upper].rotation =
            Rotation::<WorldSpace, WorldSpace>::from_two_vectors(femur, target)
                * inputs[upper].rotation;
        let new_knee = hip + inputs[upper].rotation.rotate_vector(geometry[upper].tail);
        inputs[lower].rotation =
            Rotation::<WorldSpace, WorldSpace>::from_two_vectors(ankle - knee, ankle - new_knee)
                * inputs[lower].rotation;
        build_subtree(bones, geometry, inputs, root, thigh);
    }
}

pub(super) fn upper_legs_twist(
    bones: &mut [BoneState; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    ratio: f32,
) {
    if ratio == 0.0 {
        return;
    }
    for [thigh, shin, _] in super::LEGS {
        let upper = thigh.index();
        let lower = shin.index();
        let ratio = if inputs[upper].rotation_active && inputs[lower].rotation_active {
            ratio * (1.0 - folded_leg_weight(&bones[upper], &bones[lower]))
        } else {
            ratio
        };
        if ratio == 0.0 {
            continue;
        }
        let from = inputs[upper].rotation;
        let to = inputs[lower].rotation;
        let local_heading = (from.inverse() * to).euler_heading();
        let twisted = from * scale_rotation(local_heading, ratio);
        bones[upper].rotation = twisted;
        bones[upper].output_orientation = twisted * geometry[upper].output_orientation_offset;
    }
}

#[derive(Clone, Copy, Debug, bincode::Encode, bincode::Decode)]
struct VelocitySample {
    position: Position,
    orientation: Orientation,
    linear: Displacement,
    angular: Displacement,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct VelocityHistory([Option<VelocitySample>; BONE_COUNT]);

impl Default for VelocityHistory {
    fn default() -> Self {
        Self([None; BONE_COUNT])
    }
}

impl VelocityHistory {
    pub(super) const fn has_sample(&self, bone_idx: usize) -> bool {
        self.0[bone_idx].is_some()
    }

    pub(super) fn update(&mut self, bones: &mut [BoneState; BONE_COUNT], dt: f32) {
        let scale = if dt > 0.0 { dt.recip() } else { 0.0 };
        let smoothing = (dt / 0.020).min(1.0);
        for (previous, bone) in self.0.iter_mut().zip(bones) {
            let mut current = VelocitySample {
                position: bone.tail,
                orientation: bone.rotation,
                linear: Vector::ZERO,
                angular: Vector::ZERO,
            };
            if let Some(previous) = *previous {
                let linear = (current.position - previous.position).scale(scale);
                let delta = current.orientation * previous.orientation.inverse();
                let [x, y, z, w] = delta.xyzw();
                let axis = Vector::<WorldSpace>::new(x, y, z);
                let len = axis.length();
                let angular = if len <= f32::EPSILON {
                    axis.scale(2.0 * w.signum() * scale)
                } else {
                    axis.scale(2.0 * len.atan2(w.abs()) * w.signum() * scale / len)
                };
                current.linear = previous.linear.lerp(linear, smoothing);
                current.angular = previous.angular.lerp(angular, smoothing);
            }
            bone.linear_velocity = current.linear;
            bone.angular_velocity = current.angular;
            *previous = Some(current);
        }
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct HandVelocityHistory([Option<VelocitySample>; 2]);

impl HandVelocityHistory {
    pub(super) fn clear_side(&mut self, side: usize) {
        if let Some(slot) = self.0.get_mut(side) {
            *slot = None;
        }
    }

    pub(super) fn update(&mut self, hands: &mut [BoneState; 2], dt: f32) {
        let scale = if dt > 0.0 { dt.recip() } else { 0.0 };
        let smoothing = (dt / 0.020).min(1.0);
        for (previous, bone) in self.0.iter_mut().zip(hands) {
            let mut current = VelocitySample {
                position: bone.tail,
                orientation: bone.rotation,
                linear: Vector::ZERO,
                angular: Vector::ZERO,
            };
            if let Some(previous) = *previous {
                let linear = (current.position - previous.position).scale(scale);
                let delta = current.orientation * previous.orientation.inverse();
                let [x, y, z, w] = delta.xyzw();
                let axis = Vector::<WorldSpace>::new(x, y, z);
                let len = axis.length();
                let angular = if len <= f32::EPSILON {
                    axis.scale(2.0 * w.signum() * scale)
                } else {
                    axis.scale(2.0 * len.atan2(w.abs()) * w.signum() * scale / len)
                };
                current.linear = previous.linear.lerp(linear, smoothing);
                current.angular = previous.angular.lerp(angular, smoothing);
            }
            bone.linear_velocity = current.linear;
            bone.angular_velocity = current.angular;
            *previous = Some(current);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lying_leg(
        torso: Orientation,
        thigh: Orientation,
        shin: Orientation,
        constraints: bool,
    ) -> [Orientation; 2] {
        use super::super::SkeletonSolver;
        use dangofbt_domain::{MonoTime, PoseTime};
        use std::time::Duration;

        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        solver.options.floor_clip = false;
        solver.options.skating_correction = false;
        solver.options.foot_plant = false;
        solver.options.toe_snap = false;
        solver.options.enforce_constraints = constraints;
        let at = PoseTime(MonoTime::from_elapsed(Duration::ZERO));
        for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
            solver.set_rotation(bone, at, torso);
        }
        solver.set_rotation(Bone::LeftUpperLeg, at, thigh);
        solver.set_rotation(Bone::LeftLowerLeg, at, shin);
        let pose = solver.step(at, Duration::from_millis(4));
        [Bone::LeftUpperLeg, Bone::LeftLowerLeg].map(|bone| pose[bone.index()].rotation)
    }

    #[test]
    fn lying_knee_shares_opposing_heading_errors_without_turning_the_leg() {
        let supine = Orientation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        let heading = |deg: f32| LocalRotation::from_axis_angle(Vector::Z, deg.to_radians());
        let leg = supine * heading(-18.0);
        let thigh = leg * heading(-9.0);
        let shin = leg * heading(9.0);
        let [upper, lower] = lying_leg(supine, thigh, shin, true);
        let bend = upper.angle_between(lower).to_degrees();
        assert!((8.0..15.0).contains(&bend), "{bend}");
        assert!(upper.slerp(lower, 0.5).angle_between(leg) < 0.001);
        let [upper, lower] = lying_leg(supine, thigh, shin, false);
        assert!(upper.angle_between(thigh) < 0.001 && lower.angle_between(shin) < 0.001);
    }

    #[test]
    fn lying_knee_preserves_crossing_flexion_twist_and_side_lying() {
        let supine = Orientation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        let roll = |deg: f32| LocalRotation::from_axis_angle(Vector::Z, deg.to_radians());
        let flex = |deg: f32| LocalRotation::from_axis_angle(Vector::X, deg.to_radians());
        let twist = LocalRotation::from_axis_angle(Vector::Y, 0.25);
        let side = supine * LocalRotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2);
        for (torso, thigh, shin) in [
            (supine, supine * roll(-28.0), supine * roll(-24.0) * twist),
            (supine, supine * roll(21.0), supine * roll(9.0)),
            (supine, supine * flex(38.0), supine * roll(-12.0)),
            (
                supine,
                supine * flex(50.0),
                supine * flex(50.0) * roll(-12.0),
            ),
            (side, side, side * roll(-12.0)),
        ] {
            let [upper, lower] = lying_leg(torso, thigh, shin, true);
            let [free_upper, free_lower] = lying_leg(torso, thigh, shin, false);
            assert!(upper.angle_between(free_upper) < 0.002, "{thigh:?}");
            assert!(lower.angle_between(free_lower) < 0.002, "{shin:?}");
        }
    }

    fn solve_targets(
        bones: &mut [BoneState; BONE_COUNT],
        geometry: &[Geometry; BONE_COUNT],
        inputs: &mut [InputSample; BONE_COUNT],
        targets: &Targets,
        root: Position,
        constrained: bool,
        constraint_mode: JointConstraintMode,
    ) {
        let mut last_poles = [None; 4];
        super::solve_targets(
            bones,
            geometry,
            inputs,
            targets,
            root,
            IkState {
                floor_only: [false; 2],
                constrained,
                constraint_mode,
                dt: 0.0,
                knee_bends: &mut [None; 2],
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
    }

    fn solve_fixture(
        chain: &[Bone],
        target: Position,
        constrained: bool,
    ) -> ([BoneState; BONE_COUNT], [InputSample; BONE_COUNT]) {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        for &part in chain {
            geometry[part.index()].tail = Vector::Y.scale(-1.0);
            geometry[part.index()].length = Metres(1.0);
            geometry[part.index()].head = Vector::ZERO;
        }
        build_subtree(&mut bones, &geometry, &inputs, Position::ORIGIN, Bone::Head);
        let end = *chain.last().expect("a non-empty chain");
        let root = bones[chain[0].index()].head;
        Ccd {
            bones: &mut bones,
            geometry: &geometry,
            inputs: &mut inputs,
            root: Position::ORIGIN,
            constrained,
            constraint_mode: JointConstraintMode::Anatomical,
            dt: 0.0,
            knee_bends: &mut [None; 2],
            last_poles: &mut [None; 4],
            raw_hand_rotations: [None; 2],
        }
        .solve(
            std::iter::once((end, chain, root + (target - Position::ORIGIN))),
            0.01,
            [false; 2],
        );
        assert!(
            bones[end.index()]
                .tail
                .distance(root + (target - Position::ORIGIN))
                <= 0.01,
            "{chain:?}: {target:?}, tail {:?}",
            bones[end.index()].tail
        );
        (bones, inputs)
    }

    #[test]
    fn ccd_solves_the_upstream_spine_chain_fixture() {
        use Bone::*;
        solve_fixture(
            &[Neck, UpperChest, LowerChest, UpperWaist, LowerWaist, Hip],
            Position::new(3.0, 0.0, 0.0),
            true,
        );
    }

    #[test]
    fn ccd_bends_arms_and_legs_to_reachable_targets() {
        use Bone::*;
        solve_fixture(
            &[LeftUpperLeg, LeftLowerLeg],
            Position::new(0.0, -1.5, 0.0),
            true,
        );
        solve_fixture(
            &[RightUpperLeg, RightLowerLeg],
            Position::new(0.0, -1.5, 0.0),
            true,
        );
        solve_fixture(
            &[LeftUpperArm, LeftLowerArm],
            Position::new(0.0, -1.5, 0.0),
            true,
        );
        solve_fixture(
            &[RightUpperArm, RightLowerArm],
            Position::new(0.0, -1.5, 0.0),
            true,
        );
    }

    #[test]
    fn rotate_chain_preserves_relative_rotations() {
        use Bone::*;
        let chain = [Neck, UpperChest, LowerChest, UpperWaist, LowerWaist, Hip];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        for (i, part) in chain.into_iter().enumerate() {
            inputs[part.index()].rotation = Orientation::from_euler_yxz(i as f32 * 0.3, 0.4, -0.2);
        }
        let previous = inputs;
        rotate_chain(
            &mut inputs,
            &chain,
            Rotation::from_euler_yxz(0.0, std::f32::consts::FRAC_PI_4, 0.0),
        );
        for pair in chain.windows(2) {
            let p = pair[0].index();
            let c = pair[1].index();
            let original = previous[p].rotation.inverse() * previous[c].rotation;
            let rotated = inputs[p].rotation.inverse() * inputs[c].rotation;
            assert!(rotated.angle_between(original) < 1e-6, "{pair:?}");
        }
    }

    #[test]
    fn classic_forearm_allows_pronation_up_to_ninety_degrees() {
        for bone in [Bone::LeftLowerArm, Bone::RightLowerArm] {
            for (input, expected) in [(80.0_f32, 80.0), (110.0, 90.0)] {
                let proposed = Orientation::from_axis_angle(Vector::Y, input.to_radians());
                let limited = constrain(
                    bone,
                    Orientation::IDENTITY,
                    proposed,
                    JointConstraintMode::Classic,
                );
                assert!(
                    (limited.angle_between(Orientation::IDENTITY).to_degrees() - expected).abs()
                        < 1e-3
                );
            }
        }
    }

    #[test]
    fn constraints_limit_knee_hyperextension() {
        let proposed = Orientation::from_axis_angle(Vector::X, 40.0_f32.to_radians());
        let limited = constrain(
            Bone::LeftLowerLeg,
            Orientation::IDENTITY,
            proposed,
            JointConstraintMode::Anatomical,
        );
        assert!((limited.angle_between(Orientation::IDENTITY).to_degrees() - 10.0).abs() < 1e-4);
    }

    #[test]
    fn anatomical_ankle_clamps_yaw_while_preserving_cross_legged_inversion() {
        let rad = f32::to_radians;
        // 45° plantarflexion, 45° unnatural yaw, 30° inversion (+Z tilts LeftFoot sole toward +X inward).
        let proposed = Orientation::from_euler_yxz(rad(-45.0), rad(45.0), rad(30.0));
        let sole_after = proposed.rotate_vector(Vector::new(0.0, -1.0, 0.0));
        assert!(
            sole_after.0[0] > 0.3,
            "LeftFoot +Z inversion must tilt sole inward (+X), got {sole_after:?}"
        );
        let anatomical = constrain(
            Bone::LeftFoot,
            Orientation::IDENTITY,
            proposed,
            JointConstraintMode::Anatomical,
        );
        let [x, y, z] = anatomical.to_euler_yxz();
        assert!((x.to_degrees() - (-45.0)).abs() < 0.1);
        assert!((y.to_degrees() - 25.0).abs() < 0.1);
        assert!((z.to_degrees() - 30.0).abs() < 0.1);

        // Deep inversion (+Z on LeftFoot, -Z on RightFoot) is preserved up to 55°; eversion clamps at 30°.
        let left_inversion = constrain(
            Bone::LeftFoot,
            Orientation::IDENTITY,
            Orientation::from_euler_yxz(0.0, 0.0, rad(50.0)),
            JointConstraintMode::Anatomical,
        );
        assert!((left_inversion.to_euler_yxz()[2].to_degrees() - 50.0).abs() < 0.1);

        let left_eversion = constrain(
            Bone::LeftFoot,
            Orientation::IDENTITY,
            Orientation::from_euler_yxz(0.0, 0.0, rad(-45.0)),
            JointConstraintMode::Anatomical,
        );
        assert!((left_eversion.to_euler_yxz()[2].to_degrees() - (-30.0)).abs() < 0.1);

        let right_inversion = constrain(
            Bone::RightFoot,
            Orientation::IDENTITY,
            Orientation::from_euler_yxz(0.0, 0.0, rad(-50.0)),
            JointConstraintMode::Anatomical,
        );
        assert!((right_inversion.to_euler_yxz()[2].to_degrees() - (-50.0)).abs() < 0.1);

        let right_eversion = constrain(
            Bone::RightFoot,
            Orientation::IDENTITY,
            Orientation::from_euler_yxz(0.0, 0.0, rad(45.0)),
            JointConstraintMode::Anatomical,
        );
        assert!((right_eversion.to_euler_yxz()[2].to_degrees() - 30.0).abs() < 0.1);

        // Classic mode allows 45° yaw inside its 55° cone.
        let classic = constrain(
            Bone::LeftFoot,
            Orientation::IDENTITY,
            proposed,
            JointConstraintMode::Classic,
        );
        let [_, classic_y, _] = classic.to_euler_yxz();
        assert!(classic_y.to_degrees() > 35.0);
    }

    #[test]
    fn anatomical_ankle_preserves_flat_foot_in_squat_and_side_lunge() {
        let rad = f32::to_radians;
        // Half/deep squat: shin leans forward 45° (-X), foot remains flat on the floor (IDENTITY).
        let squat_shin = Orientation::from_axis_angle(Vector::X, rad(-45.0));
        let squat_foot = constrain(
            Bone::LeftFoot,
            squat_shin,
            Orientation::IDENTITY,
            JointConstraintMode::Anatomical,
        );
        assert!(
            squat_foot.angle_between(Orientation::IDENTITY).to_degrees() < 0.1,
            "squat flat foot should not tip onto toes, delta={} deg",
            squat_foot.angle_between(Orientation::IDENTITY).to_degrees()
        );

        // Side lunge: right leg extends 50° out to +X (R_z(+50°)), right foot stays flat on floor.
        let side_lunge_shin = Orientation::from_axis_angle(Vector::Z, rad(50.0));
        let side_lunge_foot = constrain(
            Bone::RightFoot,
            side_lunge_shin,
            Orientation::IDENTITY,
            JointConstraintMode::Anatomical,
        );
        assert!(
            side_lunge_foot
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
                < 0.1,
            "side-lunge flat foot should stay flat, delta={} deg",
            side_lunge_foot
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
        );

        // Floor kneeling (`floor_clip` pitches shin past horizontal to `-104°`) with 22° toe-out:
        // flat foot must NOT gimbal-flip at 90° or pitch downward onto tiptoes.
        let kneel_shin = Orientation::from_axis_angle(Vector::X, rad(-104.0));
        let kneel_flat_foot = Orientation::from_axis_angle(Vector::Y, rad(22.0));
        let kneel_out = constrain(
            Bone::LeftFoot,
            kneel_shin,
            kneel_flat_foot,
            JointConstraintMode::Anatomical,
        );
        assert!(
            kneel_out.angle_between(kneel_flat_foot).to_degrees() < 1.0,
            "kneeling flat foot past 90° shin tilt gimbal-flipped: delta={} deg",
            kneel_out.angle_between(kneel_flat_foot).to_degrees()
        );

        // Seiza kneeling (`正坐`: shin `-95°`, foot topside-down `-152°` = `-57°` plantarflexion
        // with 10° yaw): must NOT flip yaw by 180° across the ±90° Euler boundary.
        let seiza_foot = Orientation::from_axis_angle(Vector::Y, rad(10.0))
            * LocalRotation::from_axis_angle(Vector::X, rad(-152.0));
        let seiza_out = constrain(
            Bone::LeftFoot,
            Orientation::from_axis_angle(Vector::X, rad(-95.0)),
            seiza_foot,
            JointConstraintMode::Anatomical,
        );
        assert!(
            seiza_out.angle_between(seiza_foot).to_degrees() < 2.0,
            "seiza plantarflexed foot flipped yaw: delta={} deg",
            seiza_out.angle_between(seiza_foot).to_degrees()
        );
    }

    #[test]
    fn anatomical_knee_couples_tibial_yaw_to_flexion_without_gimbal_lock() {
        let rad = f32::to_radians;
        // Flexed 100° with 30° tibial twist: allowed in cross-legged pose.
        let flexed = Orientation::from_axis_angle(Vector::X, rad(-100.0))
            * LocalRotation::from_axis_angle(Vector::Y, rad(30.0));
        let out_flexed = constrain(
            Bone::LeftLowerLeg,
            Orientation::IDENTITY,
            flexed,
            JointConstraintMode::Anatomical,
        );
        assert!(out_flexed.angle_between(flexed).to_degrees() < 0.5);

        // Straight knee with 30° twist: clamped to 20°.
        let straight = Orientation::from_axis_angle(Vector::Y, rad(30.0));
        let out_straight = constrain(
            Bone::LeftLowerLeg,
            Orientation::IDENTITY,
            straight,
            JointConstraintMode::Anatomical,
        );
        assert!(
            (out_straight
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
                - 20.0)
                .abs()
                < 0.1
        );

        // Sideways varus 35°: clamped to 22°.
        let varus = Orientation::from_axis_angle(Vector::Z, rad(35.0));
        let out_varus = constrain(
            Bone::LeftLowerLeg,
            Orientation::IDENTITY,
            varus,
            JointConstraintMode::Anatomical,
        );
        assert!((out_varus.angle_between(Orientation::IDENTITY).to_degrees() - 22.0).abs() < 0.1);
    }

    #[test]
    fn anatomical_knee_deep_flexion_ramps_varus_and_yaw_for_cross_legged_postures() {
        let rad = f32::to_radians;
        let eval_varus = |flex_deg: f32, varus_deg: f32| {
            let base = Orientation::from_axis_angle(Vector::X, rad(-flex_deg));
            let proposed = base * LocalRotation::from_axis_angle(Vector::Z, rad(varus_deg));
            let solved = constrain(
                Bone::LeftLowerLeg,
                Orientation::IDENTITY,
                proposed,
                JointConstraintMode::Anatomical,
            );
            (base.inverse() * solved)
                .angle_between(LocalRotation::IDENTITY)
                .to_degrees()
        };
        let eval_yaw = |flex_deg: f32, yaw_deg: f32| {
            let base = Orientation::from_axis_angle(Vector::X, rad(-flex_deg));
            let proposed = base * LocalRotation::from_axis_angle(Vector::Y, rad(yaw_deg));
            let solved = constrain(
                Bone::LeftLowerLeg,
                Orientation::IDENTITY,
                proposed,
                JointConstraintMode::Anatomical,
            );
            (base.inverse() * solved)
                .angle_between(LocalRotation::IDENTITY)
                .to_degrees()
        };

        // 0°..=90° remains strictly unchanged (22° varus, 20°..45° yaw).
        assert!((eval_varus(0.0, 35.0) - 22.0).abs() < 0.1);
        assert!((eval_yaw(0.0, 35.0) - 20.0).abs() < 0.1);
        assert!((eval_varus(90.0, 35.0) - 22.0).abs() < 0.1);
        assert!((eval_yaw(90.0, 55.0) - 45.0).abs() < 0.1);

        // Smoothstep midpoint at 115° flexion: varus -> 29°, yaw -> 52.5°.
        assert!((eval_varus(115.0, 45.0) - 29.0).abs() < 0.1);
        assert!((eval_yaw(115.0, 70.0) - 52.5).abs() < 0.1);

        // Deep cross-legged flexion (140°) preserves 35° varus and 58° tibial yaw,
        // while still capping extreme offsets at 36° / 60° to prevent flips.
        assert!((eval_varus(140.0, 35.0) - 35.0).abs() < 0.1);
        assert!((eval_yaw(140.0, 58.0) - 58.0).abs() < 0.1);
        assert!((eval_varus(140.0, 55.0) - 36.0).abs() < 0.1);
        assert!((eval_yaw(140.0, 80.0) - 60.0).abs() < 0.1);

        // Combined cross-legged pose (140° flex + 30° varus + 50° tibial twist) stays intact.
        let cross_legged = Orientation::from_axis_angle(Vector::X, rad(-140.0))
            * LocalRotation::from_axis_angle(Vector::Z, rad(30.0))
            * LocalRotation::from_axis_angle(Vector::Y, rad(50.0));
        let solved_cross = constrain(
            Bone::LeftLowerLeg,
            Orientation::IDENTITY,
            cross_legged,
            JointConstraintMode::Anatomical,
        );
        let delta_cross = solved_cross.angle_between(cross_legged).to_degrees();
        assert!(
            delta_cross < 0.5,
            "combined cross-legged pose was clipped: delta={delta_cross} deg"
        );
    }

    #[test]
    fn anatomical_elbow_allows_pronation_forward_and_medial_flexion_and_blocks_lateral_and_hyperextension()
     {
        let rad = f32::to_radians;
        for (bone, side) in [
            (Bone::LeftLowerArm, 1.0_f32),
            (Bone::RightLowerArm, -1.0_f32),
        ] {
            let pronated = Orientation::from_axis_angle(Vector::Y, rad(75.0 * side));
            let out_pronated = constrain(
                bone,
                Orientation::IDENTITY,
                pronated,
                JointConstraintMode::Anatomical,
            );
            assert!(out_pronated.angle_between(pronated).to_degrees() < 0.5);

            // Palms-to-thighs (+X) forward elbow flexion across 40°..162° with BOTH medial tilt
            // (`+10° * side`) AND physiological lateral cubitus-valgus carrying angle (`-15° * side`)
            // plus forearm pronation must pass unclamped instead of being crushed.
            for carry_deg in [10.0_f32, -15.0_f32] {
                for flex_deg in [40.0_f32, 65.0, 95.0, 130.0, 155.0, 162.0] {
                    let forward_flex = Orientation::from_axis_angle(Vector::X, rad(flex_deg))
                        * LocalRotation::from_axis_angle(Vector::Z, rad(carry_deg * side))
                        * LocalRotation::from_axis_angle(Vector::Y, rad(65.0 * side));
                    let out_forward = constrain(
                        bone,
                        Orientation::IDENTITY,
                        forward_flex,
                        JointConstraintMode::Anatomical,
                    );
                    assert!(
                        out_forward.angle_between(forward_flex).to_degrees() < 0.5,
                        "{bone:?} crushed palms-to-thighs +X forward elbow flexion at flex={flex_deg} deg, carry={carry_deg} deg: err={:.2} deg",
                        out_forward.angle_between(forward_flex).to_degrees()
                    );
                }
            }

            for axis in [Vector::X.scale(-1.0), Vector::Z.scale(-side)] {
                let reverse = Orientation::from_axis_angle(axis, rad(40.0));
                let solved = constrain(
                    bone,
                    Orientation::IDENTITY,
                    reverse,
                    JointConstraintMode::Anatomical,
                );
                assert!(solved.angle_between(Orientation::IDENTITY) < 1e-4);
            }
        }
    }

    #[test]
    fn finger_intermediate_clamps_sideways_to_three_degrees_in_both_modes() {
        let rad = f32::to_radians;
        let sideways = Orientation::from_axis_angle(Vector::X, rad(45.0));
        for mode in [
            JointConstraintMode::Anatomical,
            JointConstraintMode::Classic,
        ] {
            let out = constrain(
                Bone::LeftIndexIntermediate,
                Orientation::IDENTITY,
                sideways,
                mode,
            );
            assert!(
                (out.angle_between(Orientation::IDENTITY).to_degrees() - 3.0).abs() < 0.1,
                "{mode:?}"
            );
        }
    }

    #[test]
    fn head_turn_does_not_drag_shoulder_constraint_against_upper_chest() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        inputs[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        inputs[Bone::Neck.index()].rotation =
            Orientation::from_axis_angle(Vector::Y, 80.0_f32.to_radians());
        inputs[Bone::LeftShoulder.index()].rotation = Orientation::IDENTITY;
        inputs[Bone::LeftShoulder.index()].rotation_active = true;

        constrain_observations(&mut inputs, JointConstraintMode::Anatomical);
        assert!(
            inputs[Bone::LeftShoulder.index()]
                .rotation
                .angle_between(Orientation::IDENTITY)
                < 1e-5
        );

        // Extreme twist relative to UpperChest is still clamped to 60 deg.
        inputs[Bone::LeftShoulder.index()].rotation =
            Orientation::from_axis_angle(Vector::Y, 90.0_f32.to_radians());
        constrain_observations(&mut inputs, JointConstraintMode::Anatomical);
        let clamped_deg = inputs[Bone::LeftShoulder.index()]
            .rotation
            .angle_between(Orientation::IDENTITY)
            .to_degrees();
        assert!((clamped_deg - 60.0).abs() < 0.5, "clamped={clamped_deg}");
    }

    #[test]
    fn extra_knee_flexion_requires_floor_support_in_both_modes() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let [thigh, shin, foot] = super::super::LEGS[0].map(Bone::index);
        for mode in [
            JointConstraintMode::Classic,
            JointConstraintMode::Anatomical,
        ] {
            for (pitch, supported) in [(83.0_f32, true), (94.0, false)] {
                let mut bones = [BoneState::DEFAULT; BONE_COUNT];
                let mut inputs = [InputSample::default(); BONE_COUNT];
                for (i, angle) in [(thigh, pitch), (shin, pitch - 165.0), (foot, pitch - 210.0)] {
                    inputs[i].rotation =
                        Orientation::from_axis_angle(Vector::X, angle.to_radians());
                    inputs[i].rotation_active = true;
                }
                build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
                let knee = bones[thigh].tail;
                let target = bones[shin].tail + Vector::Y.scale(0.05);
                let mut targets = [None; BONE_COUNT];
                targets[shin] = Some(target);
                super::solve_targets(
                    &mut bones,
                    &geometry,
                    &mut inputs,
                    &targets,
                    Position::ORIGIN,
                    IkState {
                        floor_only: [true, false],
                        constrained: true,
                        constraint_mode: mode,
                        dt: 0.0,
                        knee_bends: &mut [None; 2],
                        last_poles: &mut [None; 4],
                        raw_hand_rotations: [None; 2],
                    },
                );
                assert_eq!(bones[thigh].tail, knee);
                let flexion = bones[thigh].rotation.angle_between(bones[shin].rotation);
                if supported {
                    assert!((bones[shin].tail.0[1] - target.0[1]).abs() < 1e-4);
                    assert!((165.0..=172.0).contains(&flexion.to_degrees()));
                } else {
                    assert!((flexion.to_degrees() - 165.0).abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn extended_floor_lift_keeps_tracked_knee_but_position_goals_preserve_reach() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();
        let supine = Orientation::from_axis_angle(Vector::X, 90.0_f32.to_radians());
        for (lying, floor_only) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            if lying {
                inputs[Bone::UpperChest.index()].rotation = supine;
                inputs[Bone::Hip.index()].rotation = supine;
            }
            for bone in [Bone::LeftUpperLeg, Bone::LeftLowerLeg] {
                inputs[bone.index()].rotation = supine;
                inputs[bone.index()].rotation_active = true;
            }
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, 78.0_f32.to_radians());
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let knee = bones[thigh].tail;
            let target = bones[shin].tail + Vector::Y.scale(0.06);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [floor_only, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut [None; 4],
                    raw_hand_rotations: [None; 2],
                },
            );
            let ankle = bones[shin].tail;
            if floor_only {
                assert_eq!(bones[thigh].tail, knee);
                assert!((ankle.0[1] - target.0[1]).abs() < 1e-5);
                assert!((ankle.distance(knee) - geometry[shin].length.0).abs() < 1e-5);
            } else {
                assert!(ankle.distance(target) < 0.002);
            }
        }
    }

    #[test]
    fn mixed_leg_targets_prefer_foot_and_fall_back_to_shin_with_active_imus() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        for [thigh, shin, foot] in super::super::LEGS {
            inputs[thigh.index()].rotation_active = true;
            inputs[shin.index()].rotation_active = true;
            let ankle = shin.index();
            assert_eq!(positional_targets(&inputs, true)[ankle], None);
            let shin_position = Position::new(0.1, 0.3, -0.1);
            inputs[ankle].position = Some(shin_position);
            assert_eq!(
                positional_targets(&inputs, true)[ankle],
                Some(shin_position)
            );
            inputs[foot.index()].position = Some(Position::ORIGIN);
            assert_eq!(
                positional_targets(&inputs, true)[ankle],
                Some(Position::ORIGIN)
            );
            assert_eq!(positional_targets(&inputs, false)[ankle], None);
        }
    }

    #[test]
    fn analytical_two_bone_leg_ik_preserves_outward_imu_knee_plane() {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        // Outward-turned thigh (+35 deg yaw, -50 deg pitch forward) and flexed shin.
        let thigh_rot =
            Orientation::from_euler_yxz(50.0_f32.to_radians(), 35.0_f32.to_radians(), 0.0);
        let shin_rot =
            Orientation::from_euler_yxz((-35.0_f32).to_radians(), 35.0_f32.to_radians(), 0.0);
        inputs[Bone::LeftUpperLeg.index()].rotation = thigh_rot;
        inputs[Bone::LeftUpperLeg.index()].rotation_active = true;
        inputs[Bone::LeftLowerLeg.index()].rotation = shin_rot;
        inputs[Bone::LeftLowerLeg.index()].rotation_active = true;

        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let target = bones[Bone::LeftLowerLeg.index()].tail + Vector::new(0.0, 0.04, 0.0);
        inputs[Bone::LeftFoot.index()].position = Some(target);
        let targets = positional_targets(&inputs, true);

        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );

        let solved_ankle = bones[Bone::LeftLowerLeg.index()].tail;
        assert!(solved_ankle.distance(target) < 0.003);
        // Knee must stay turned outward (-X for LeftUpperLeg when yaw=+35 deg) rather than snapping inward.
        let knee = bones[Bone::LeftUpperLeg.index()].tail;
        let hip = bones[Bone::LeftUpperLeg.index()].head;
        assert!(knee.0[0] - hip.0[0] < -0.05, "knee X collapsed: {:?}", knee);
    }

    #[test]
    fn hand_position_only_targets_an_arm_without_tracked_rotations() {
        for [shoulder, upper, lower, hand] in super::super::FALLBACK_ARMS {
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let position = Position::new(0.1, 1.3, -0.4);
            inputs[hand.index()].position = Some(position);
            inputs[hand.index()].rotation_active = true;
            assert_eq!(positional_targets(&inputs, false)[lower.index()], None);
            assert_eq!(
                positional_targets(&inputs, true)[lower.index()],
                Some(position)
            );
            for tracked in [shoulder, upper, lower] {
                inputs[tracked.index()].rotation_active = true;
                assert_eq!(
                    positional_targets(&inputs, true)[lower.index()],
                    None,
                    "{tracked:?} must exclude the hand position"
                );
                inputs[tracked.index()].rotation_active = false;
            }
        }
    }

    #[test]
    fn small_ankle_sway_preserves_the_tracked_knee_offset() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();
        for (index, roll) in [(thigh, -0.04), (shin, 0.04)] {
            inputs[index].rotation = Orientation::from_axis_angle(Vector::Z, roll);
            inputs[index].rotation_active = true;
        }
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let knee = bones[thigh].tail;
        let target = bones[shin].tail + Vector::X.scale(0.0011);
        let mut targets = [None; BONE_COUNT];
        targets[shin] = Some(target);
        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );
        assert!(bones[shin].tail.distance(target) < 0.0001);
        assert!(bones[thigh].tail.distance(knee) < 0.001);
    }

    #[test]
    fn a_small_floor_lift_under_the_hip_does_not_kick_the_ankle_out() {
        let geometry = Bone::ALL.map(|b| {
            Geometry::new(
                SkeletonProportions {
                    foot_shift: 0.0,
                    ..SkeletonProportions::DEFAULT
                },
                b,
            )
        });
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();
        for (index, pitch) in [(thigh, -0.04), (shin, 0.04)] {
            inputs[index].rotation = Orientation::from_axis_angle(Vector::X, pitch);
            inputs[index].rotation_active = true;
        }
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let target = bones[shin].tail + Vector::Y.scale(0.001);
        let length = geometry[thigh].length.0 + geometry[shin].length.0;
        let max_depth = length - (bones[thigh].head - target).0[1];
        let mut targets = [None; BONE_COUNT];
        targets[shin] = Some(target);
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            IkState {
                floor_only: [true, false],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.0,
                knee_bends: &mut [None; 2],
                last_poles: &mut [None; 4],
                raw_hand_rotations: [None; 2],
            },
        );
        let error = bones[shin].tail - target;
        assert!(error.project_xz().length() < 0.001, "{error:?}");
        assert!(error.0[1].abs() <= max_depth, "{error:?}");
    }

    #[test]
    fn simultaneous_knee_and_ankle_targets_both_converge_cleanly() {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));

        inputs[Bone::LeftUpperLeg.index()].rotation =
            Orientation::from_axis_angle(Vector::X, 55.0_f32.to_radians());
        inputs[Bone::LeftLowerLeg.index()].rotation =
            Orientation::from_axis_angle(Vector::X, (-20.0_f32).to_radians());
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let knee_target = bones[Bone::LeftUpperLeg.index()].tail;
        let ankle_target = bones[Bone::LeftLowerLeg.index()].tail;

        // Reset leg pose to resting straight leg and solve both simultaneous knee + ankle targets.
        inputs[Bone::LeftUpperLeg.index()].rotation = Orientation::IDENTITY;
        inputs[Bone::LeftLowerLeg.index()].rotation = Orientation::IDENTITY;
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);

        let mut targets = [None; BONE_COUNT];
        targets[Bone::LeftUpperLeg.index()] = Some(knee_target);
        targets[Bone::LeftLowerLeg.index()] = Some(ankle_target);
        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );

        assert!(
            bones[Bone::LeftUpperLeg.index()].tail.distance(knee_target) < 0.005,
            "knee error={}",
            bones[Bone::LeftUpperLeg.index()].tail.distance(knee_target)
        );
        assert!(
            bones[Bone::LeftLowerLeg.index()]
                .tail
                .distance(ankle_target)
                < 0.005,
            "ankle target moved away by knee CCD: err={}",
            bones[Bone::LeftLowerLeg.index()]
                .tail
                .distance(ankle_target)
        );
    }

    #[test]
    fn hanging_arm_lateral_target_sweep_has_continuous_elbow_pole() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        for (upper, lower) in [
            (Bone::LeftUpperArm, Bone::LeftLowerArm),
            (Bone::RightUpperArm, Bone::RightLowerArm),
        ] {
            let mut prev_elbow: Option<Position> = None;
            for step in -10..=10 {
                let mut bones = [BoneState::DEFAULT; BONE_COUNT];
                let mut inputs = [InputSample::default(); BONE_COUNT];
                build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
                let shoulder = bones[upper.index()].head;
                let target = shoulder + Vector::new(step as f32 * 0.01, -0.50, -0.05);
                let mut targets = [None; BONE_COUNT];
                targets[lower.index()] = Some(target);
                solve_targets(
                    &mut bones,
                    &geometry,
                    &mut inputs,
                    &targets,
                    Position::ORIGIN,
                    true,
                    JointConstraintMode::Anatomical,
                );
                assert!(bones[lower.index()].tail.distance(target) < 0.005);
                let elbow = bones[upper.index()].tail;
                if let Some(prev) = prev_elbow {
                    assert!(
                        elbow.distance(prev) < 0.04,
                        "{upper:?} elbow flipped during sweep at step {step}: jump={}",
                        elbow.distance(prev)
                    );
                }
                prev_elbow = Some(elbow);
            }
        }
    }

    #[test]
    fn untracked_arm_180_twist_aligns_hinge_without_moving_upper_tail() {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        inputs[Bone::LeftUpperArm.index()].rotation =
            Orientation::from_axis_angle(Vector::Y, std::f32::consts::PI);
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let target = bones[Bone::LeftUpperArm.index()].head + Vector::new(-0.15, -0.35, -0.20);
        let mut targets = [None; BONE_COUNT];
        targets[Bone::LeftLowerArm.index()] = Some(target);
        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );
        assert!(
            bones[Bone::LeftLowerArm.index()].tail.distance(target) < 0.005,
            "wrist err={}",
            bones[Bone::LeftLowerArm.index()].tail.distance(target)
        );
        // Verify elbow landed on the anatomical side (-X/+Z plane relative to shoulder) rather than drifting.
        let shoulder = bones[Bone::LeftUpperArm.index()].head;
        let elbow = bones[Bone::LeftUpperArm.index()].tail;
        assert!(elbow.0[0] - shoulder.0[0] < -0.10, "elbow={elbow:?}");
        assert!(elbow.0[2] - shoulder.0[2] > -0.05, "elbow={elbow:?}");
    }

    #[test]
    fn position_only_hand_follows_solved_forearm() {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let shoulder = bones[Bone::LeftUpperArm.index()].head;
        let in_reach = shoulder + Vector::new(-0.20, -0.25, -0.25);
        inputs[Bone::LeftHand.index()].position = Some(in_reach);
        let targets = positional_targets(&inputs, true);
        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );
        let forearm = bones[Bone::LeftLowerArm.index()];
        assert!(forearm.tail.distance(in_reach) < 0.005);
        assert!(
            bones[Bone::LeftHand.index()]
                .rotation
                .angle_between(forearm.rotation)
                < 1e-4,
            "untracked hand must follow solved forearm rotation"
        );
    }

    #[test]
    fn fixed_ankle_and_rotated_knee_hint_moves_knee_without_moving_ankle() {
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));

        // Initial pose has ankle already at target (within < 2 mm), knee pointed straight forward (-Z).
        inputs[Bone::LeftUpperLeg.index()].rotation =
            Orientation::from_axis_angle(Vector::X, 45.0_f32.to_radians());
        inputs[Bone::LeftLowerLeg.index()].rotation =
            Orientation::from_axis_angle(Vector::X, (-45.0_f32).to_radians());
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let ankle_target = bones[Bone::LeftLowerLeg.index()].tail;
        let initial_knee = bones[Bone::LeftUpperLeg.index()].tail;
        // Swivel knee outward (-X) while keeping ankle_target identical.
        let knee_target = initial_knee + Vector::new(-0.18, 0.0, 0.0);

        let mut targets = [None; BONE_COUNT];
        targets[Bone::LeftUpperLeg.index()] = Some(knee_target);
        targets[Bone::LeftLowerLeg.index()] = Some(ankle_target);
        solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            true,
            JointConstraintMode::Anatomical,
        );
        assert!(
            bones[Bone::LeftLowerLeg.index()]
                .tail
                .distance(ankle_target)
                < 0.005,
            "ankle moved off target"
        );
        assert!(
            bones[Bone::LeftUpperLeg.index()].tail.0[0] < initial_knee.0[0] - 0.05,
            "compatible knee hint was swallowed while ankle was already at target"
        );
    }

    #[test]
    fn multi_frame_straight_arm_sweep_across_anatomical_pole_stays_continuous() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let mut last_poles = [None; 4];
        let mut prev_elbow: Option<Position> = None;
        let pole_axis = Vector::new(-0.7, -0.5, 0.5).normalize_or_zero();
        // Sweep arm near full extension across the UpperChest anatomical pole ray (-0.7, -0.5, 0.5).
        let base_dir = pole_axis;
        let reach = geometry[Bone::LeftUpperArm.index()].length.0
            + geometry[Bone::LeftLowerArm.index()].length.0
            - 0.03;
        for step in -10..=10 {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let shoulder = bones[Bone::LeftUpperArm.index()].head;
            let sweep_dir =
                (base_dir + Vector::new(0.0, step as f32 * 0.025, 0.0)).normalize_or_zero();
            let target = shoulder + sweep_dir.scale(reach);
            let mut targets = [None; BONE_COUNT];
            targets[Bone::LeftLowerArm.index()] = Some(target);
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [false; 2],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
            let elbow = bones[Bone::LeftUpperArm.index()].tail;
            if let Some(prev) = prev_elbow {
                assert!(
                    elbow.distance(prev) < 0.05,
                    "straight-arm sweep across anatomical pole jumped at step {step}: {}",
                    elbow.distance(prev)
                );
            }
            prev_elbow = Some(elbow);
        }
    }

    #[test]
    fn deep_look_down_without_neck_tracker_keeps_physical_upper_chest_upright() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        inputs[Bone::Head.index()].rotation =
            Orientation::from_axis_angle(Vector::X, (-80.0_f32).to_radians());
        inputs[Bone::Head.index()].rotation_active = true;
        inputs[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        inputs[Bone::UpperChest.index()].rotation_active = true;

        constrain_observations(&mut inputs, JointConstraintMode::Anatomical);
        let drift = inputs[Bone::UpperChest.index()]
            .rotation
            .angle_between(Orientation::IDENTITY);
        assert!(
            drift < 1e-4,
            "deep look-down dragged physical UpperChest forward by {} deg",
            drift.to_degrees()
        );
    }

    #[test]
    fn a_reversed_foot_does_not_jump_between_opposite_ankle_limits() {
        for bone in [Bone::LeftFoot, Bone::RightFoot] {
            let shin = Orientation::from_axis_angle(Vector::Y, 0.7);
            let solve = |pitch: f32| {
                let foot = shin * LocalRotation::from_axis_angle(Vector::X, pitch.to_radians());
                constrain(bone, shin, foot, JointConstraintMode::Anatomical)
            };
            let mut previous = solve(-125.0);
            for step in 1..=220 {
                let current = solve(-125.0 - step as f32 * 0.5);
                assert!(
                    previous.angle_between(current).to_degrees() < 4.0,
                    "{bone:?} step {step}"
                );
                previous = current;
            }
        }
    }

    #[test]
    fn anatomical_ankle_external_and_internal_rotation_sweeps_are_smooth_without_folding() {
        let rad = f32::to_radians;
        for (bone, outward_sign) in [(Bone::LeftFoot, 1.0_f32), (Bone::RightFoot, -1.0_f32)] {
            // Sweep both upright external/internal leg rotation and supine butterfly leg rotation
            // (where `child * Vector::Y` crosses world horizontal `y = 0`).
            for (supine_pitch_deg, splay_roll_deg) in [(0.0_f32, 0.0_f32), (78.0_f32, 42.0_f32)] {
                for foot_pitch_deg in [-25.0_f32, 0.0, 22.0] {
                    let mut prev_out: Option<Orientation> = None;
                    for rot_step in -60..=60 {
                        let leg_rot_deg = (rot_step * 2) as f32;
                        let base_pose =
                            Orientation::from_axis_angle(Vector::X, rad(supine_pitch_deg))
                                * LocalRotation::from_axis_angle(
                                    Vector::Z,
                                    rad(outward_sign * splay_roll_deg),
                                );
                        let shin = base_pose
                            * LocalRotation::from_axis_angle(
                                Vector::Y,
                                rad(outward_sign * leg_rot_deg),
                            );
                        let raw_foot = shin
                            * LocalRotation::from_axis_angle(Vector::X, rad(foot_pitch_deg))
                            * LocalRotation::from_axis_angle(Vector::Y, rad(outward_sign * 18.0));
                        let solved =
                            constrain(bone, shin, raw_foot, JointConstraintMode::Anatomical);

                        if let Some(prev) = prev_out {
                            let step_deg = prev.angle_between(solved).to_degrees();
                            assert!(
                                step_deg < 5.0,
                                "{bone:?} stuttered/jumped {step_deg:.2} deg at rot={leg_rot_deg} deg (supine={supine_pitch_deg}, foot_pitch={foot_pitch_deg})"
                            );
                        }
                        let shin_to_foot_deg = shin.angle_between(solved).to_degrees();
                        assert!(
                            shin_to_foot_deg < 45.0,
                            "{bone:?} folded onto shin ({shin_to_foot_deg:.2} deg) at rot={leg_rot_deg} deg (supine={supine_pitch_deg}, foot_pitch={foot_pitch_deg})"
                        );
                        prev_out = Some(solved);
                    }
                }
            }
        }
    }

    #[test]
    fn anatomical_deep_knee_and_elbow_flexion_avoid_swing_twist_pole_and_squat_keeps_feet_flat() {
        let rad = f32::to_radians;

        // 1. Deep knee flexion (`-155°`) + physiological `12°` varus + `18°` tibial twist must not
        //    blow up `swing_twist_y()` by `1 / cos(flex / 2)` or snap tibial twist.
        let thigh = Orientation::IDENTITY;
        let deep_shin = thigh
            * LocalRotation::from_axis_angle(Vector::X, rad(-155.0))
            * LocalRotation::from_axis_angle(Vector::Y, rad(18.0))
            * LocalRotation::from_axis_angle(Vector::Z, rad(12.0));
        let solved_shin = constrain(
            Bone::LeftLowerLeg,
            thigh,
            deep_shin,
            JointConstraintMode::Anatomical,
        );
        assert!(
            solved_shin.angle_between(deep_shin).to_degrees() < 2.0,
            "deep knee flexion (-155 deg) suffered swing_twist_y pole distortion: {:.2} deg",
            solved_shin.angle_between(deep_shin).to_degrees()
        );

        // 2. Deep elbow flexion (`-155°`) + `12°` carrying angle + `70°` forearm pronation must
        //    stay smooth without `swing_twist_y()` singularity clamping.
        let upper_arm = Orientation::IDENTITY;
        let deep_forearm = upper_arm
            * LocalRotation::from_axis_angle(Vector::Z.scale(-1.0), rad(-155.0))
            * LocalRotation::from_axis_angle(Vector::X, rad(12.0))
            * LocalRotation::from_axis_angle(Vector::Y, rad(70.0));
        let solved_forearm = constrain(
            Bone::LeftLowerArm,
            upper_arm,
            deep_forearm,
            JointConstraintMode::Anatomical,
        );
        assert!(
            solved_forearm.angle_between(deep_forearm).to_degrees() < 2.0,
            "deep elbow flexion (-155 deg) suffered swing_twist_y pole distortion: {:.2} deg",
            solved_forearm.angle_between(deep_forearm).to_degrees()
        );

        // 3. Deep half-squat / kneeling dorsiflexion (`shin` pitched forward `-78°` with `-38°`
        //    tibial twist while `LeftFoot` and `RightFoot` are physically flat on the floor):
        //    solved foot sole must remain flat (`< 1.5°` from floor normal) without tiptoeing.
        for (foot_bone, sign) in [(Bone::LeftFoot, 1.0_f32), (Bone::RightFoot, -1.0_f32)] {
            let squat_shin = Orientation::from_axis_angle(Vector::X, rad(-78.0))
                * LocalRotation::from_axis_angle(Vector::Y, rad(-38.0 * sign));
            let flat_foot = Orientation::IDENTITY;
            let solved_foot = constrain(
                foot_bone,
                squat_shin,
                flat_foot,
                JointConstraintMode::Anatomical,
            );
            let tilt_deg = solved_foot.angle_between(flat_foot).to_degrees();
            assert!(
                tilt_deg < 1.5,
                "{foot_bone:?} pitched onto toes ({tilt_deg:.2} deg) during deep squat with flat physical foot"
            );
        }
    }

    #[test]
    fn anatomical_elbow_360_azimuth_sweep_at_moderate_and_deep_flexion_is_continuous() {
        let rad = f32::to_radians;
        for (bone, side) in [
            (Bone::LeftLowerArm, 1.0_f32),
            (Bone::RightLowerArm, -1.0_f32),
        ] {
            for (swing_deg, step_deg, max_step) in [
                (15.0_f32, 0.5_f32, 1.0_f32),
                (55.0, 0.5, 2.5),
                (125.0, 0.5, 2.5),
                (155.0, 0.1, 1.0),
            ] {
                let steps = (360.0 / step_deg).round() as i32;
                let mut prev: Option<Orientation> = None;
                let mut first: Option<Orientation> = None;
                for az_step in 0..=steps {
                    let az = az_step as f32 * step_deg;
                    let (s, c) = az.to_radians().sin_cos();
                    let axis = Vector::new(c, 0.0, side * s);
                    let raw = Orientation::from_axis_angle(axis, rad(swing_deg))
                        * LocalRotation::from_axis_angle(Vector::Y, rad(35.0 * side));
                    let solved = constrain(
                        bone,
                        Orientation::IDENTITY,
                        raw,
                        JointConstraintMode::Anatomical,
                    );
                    if let Some(p) = prev {
                        let jump = p.angle_between(solved).to_degrees();
                        assert!(
                            jump < max_step,
                            "{bone:?} jumped {jump:.2} deg during {step_deg}-deg 360-deg elbow sweep at swing={swing_deg} deg, az={az} deg"
                        );
                    } else {
                        first = Some(solved);
                    }
                    prev = Some(solved);
                }
                assert!(
                    prev.unwrap().angle_between(first.unwrap()).to_degrees() < 1e-3,
                    "360-deg sweep must close continuously"
                );
            }
        }
    }

    #[test]
    fn bent_and_hyperextended_leg_skating_targets_hit_ankle_without_backward_bend() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();
        for (thigh_deg, shin_deg, offset, expect_forward_knee) in [
            (25.0_f32, -25.0_f32, Vector::new(0.04, 0.0, 0.07), true),
            (-6.0_f32, 6.0_f32, Vector::new(0.03, 0.0, -0.04), true),
        ] {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation =
                Orientation::from_axis_angle(Vector::X, thigh_deg.to_radians());
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, shin_deg.to_radians());
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let target = bones[shin].tail + offset;
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                true,
                JointConstraintMode::Anatomical,
            );
            let err = bones[shin].tail.distance(target);
            assert!(
                err < 0.0005,
                "thigh={thigh_deg} shin={shin_deg} ankle missed skating target by {err:.5} m"
            );
            if expect_forward_knee {
                let hip = bones[thigh].head;
                let knee = bones[thigh].tail;
                let ankle = bones[shin].tail;
                let mid_z = 0.5 * (hip.0[2] + ankle.0[2]);
                assert!(
                    knee.0[2] < mid_z,
                    "knee bent backward on skating target: knee_z={}, mid_z={mid_z}",
                    knee.0[2]
                );
            }
        }

        // Pass 1 horizontal skating on a hyperextended leg followed by Pass 2 vertical floor lift
        // sharing `knee_bends` must keep the knee forward (no same-frame flip) and hit target.
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        inputs[thigh].rotation = Orientation::from_axis_angle(Vector::X, (-6.0_f32).to_radians());
        inputs[thigh].rotation_active = true;
        inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, 6.0_f32.to_radians());
        inputs[shin].rotation_active = true;
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let mut knee_bends = [None; 2];
        let mut last_poles = [None; 4];
        let skate_target = bones[shin].tail + Vector::new(0.03, 0.0, -0.04);
        let mut targets = [None; BONE_COUNT];
        targets[shin] = Some(skate_target);
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            IkState {
                floor_only: [false; 2],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.0,
                knee_bends: &mut knee_bends,
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
        let pass1_knee = bones[thigh].tail;
        let floor_target = bones[shin].tail + Vector::Y.scale(0.002);
        let mut post_targets = [None; BONE_COUNT];
        post_targets[shin] = Some(floor_target);
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &post_targets,
            Position::ORIGIN,
            IkState {
                floor_only: [true; 2],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.0,
                knee_bends: &mut knee_bends,
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
        let pass2_knee = bones[thigh].tail;
        assert!(
            pass2_knee.0[2] < 0.5 * (bones[thigh].head.0[2] + bones[shin].tail.0[2]),
            "Pass 2 flipped knee backward: pass1={pass1_knee:?}, pass2={pass2_knee:?}"
        );
        assert!(
            pass2_knee.distance(pass1_knee) < 0.02,
            "Pass 2 jumped knee from {pass1_knee:?} to {pass2_knee:?}"
        );
        assert!(bones[shin].tail.distance(floor_target) < 0.0005);

        // Pass 1 damped-hyperextended target (adjusted < 0) followed by Pass 2 vertical floor
        // lift must preserve `knee_bends` instead of snapping back to FK.
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        inputs[thigh].rotation = Orientation::from_axis_angle(Vector::X, (-6.0_f32).to_radians());
        inputs[thigh].rotation_active = true;
        inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, 6.0_f32.to_radians());
        inputs[shin].rotation_active = true;
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let mut knee_bends = [None; 2];
        let mut last_poles = [None; 4];
        let small_horiz = bones[shin].tail + Vector::new(0.001, 0.0, 0.0);
        let mut targets = [None; BONE_COUNT];
        targets[shin] = Some(small_horiz);
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            IkState {
                floor_only: [false; 2],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.002,
                knee_bends: &mut knee_bends,
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
        let p1_knee = bones[thigh].tail;
        let p2_target = bones[shin].tail + Vector::Y.scale(0.0005);
        let mut post_targets = [None; BONE_COUNT];
        post_targets[shin] = Some(p2_target);
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &post_targets,
            Position::ORIGIN,
            IkState {
                floor_only: [true; 2],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.002,
                knee_bends: &mut knee_bends,
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
        let p2_knee = bones[thigh].tail;
        assert!(
            p2_knee.distance(p1_knee) < 0.012,
            "Pass 2 reverted damped hyperextended knee: p1={p1_knee:?}, p2={p2_knee:?}"
        );

        // Sweeping target reach continuously across full extension (l1 + l2 +/- 3 mm) with an
        // active horizontal skating offset must soften the square-root cusp without >5 mm pops.
        let l1 = geometry[thigh].length.0;
        let l2 = geometry[shin].length.0;
        let outer = l1 + l2;
        let mut last_poles = [None; 4];
        let mut prev_cusp_knee: Option<Position> = None;
        for step in 0..=12 {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let hip = bones[thigh].head;
            let desired_d = outer + 0.003 - step as f32 * 0.0005;
            let horiz_x = 0.025_f32;
            let dy = (desired_d * desired_d - horiz_x * horiz_x).sqrt();
            let target = hip + Vector::new(horiz_x, -dy, 0.0);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [false; 2],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.002,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
            let knee = bones[thigh].tail;
            if let Some(prev) = prev_cusp_knee {
                assert!(
                    knee.distance(prev) < 0.005,
                    "full-extension cusp popped {:.4} m across 0.5 mm reach step {step}",
                    knee.distance(prev)
                );
            }
            prev_cusp_knee = Some(knee);
        }

        // Sub-millimeter horizontal jitter on a hyperextended leg must not pop the knee.
        let mut prev_knee: Option<Position> = None;
        for step in 0..=10 {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation =
                Orientation::from_axis_angle(Vector::X, (-4.0_f32).to_radians());
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, 4.0_f32.to_radians());
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let target = bones[shin].tail + Vector::new(step as f32 * 0.0002, 0.001, 0.0);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                true,
                JointConstraintMode::Anatomical,
            );
            let knee = bones[thigh].tail;
            if let Some(prev) = prev_knee {
                assert!(
                    knee.distance(prev) < 0.010,
                    "knee popped {:.4} m across 0.2 mm horizontal step {step}",
                    knee.distance(prev)
                );
            }
            prev_knee = Some(knee);
        }
    }

    #[test]
    fn positive_foot_shift_preserves_outward_pole_and_avoids_straight_leg_floor_pop() {
        let pos_shift_geo = Bone::ALL.map(|b| {
            Geometry::new(
                SkeletonProportions {
                    foot_shift: 0.05,
                    ..SkeletonProportions::DEFAULT
                },
                b,
            )
        });
        let zero_shift_geo = Bone::ALL.map(|b| {
            Geometry::new(
                SkeletonProportions {
                    foot_shift: 0.0,
                    ..SkeletonProportions::DEFAULT
                },
                b,
            )
        });
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();

        // 1. Slightly flexed (~10°), outward-turned leg with `foot_shift = +0.05`:
        // pole trust/direction must use the `foot_shift`-neutral shin axis so the outward
        // IMU knee pole matches `foot_shift = 0.0` instead of collapsing inward.
        let solve_outward = |geometry: &[Geometry; BONE_COUNT]| {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let rad = f32::to_radians;
            inputs[thigh].rotation = Orientation::from_axis_angle(Vector::Z, rad(-6.0))
                * LocalRotation::from_axis_angle(Vector::X, rad(5.0));
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::Z, rad(6.0))
                * LocalRotation::from_axis_angle(Vector::X, rad(-5.0));
            inputs[shin].rotation_active = true;
            build_all(&mut bones, geometry, &inputs, Position::ORIGIN);
            let target = bones[shin].tail + Vector::Y.scale(0.02);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            let mut last_poles = [None; 4];
            super::solve_targets(
                &mut bones,
                geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [true, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
            (
                last_poles[0].expect("left knee pole recorded"),
                bones[thigh].tail,
                bones[shin].tail.distance(target),
            )
        };
        let (pos_pole, pos_knee, pos_err) = solve_outward(&pos_shift_geo);
        let (zero_pole, zero_knee, zero_err) = solve_outward(&zero_shift_geo);
        assert!(pos_err < 0.0005, "pos_shift ankle err={pos_err}");
        assert!(zero_err < 0.0005, "zero_shift ankle err={zero_err}");
        assert!(
            pos_pole.0[0] < -0.4 && (pos_pole.0[0] - zero_pole.0[0]).abs() < 0.05,
            "outward knee pole collapsed with foot_shift=+0.05: pos={pos_pole:?}, ref={zero_pole:?}"
        );
        assert!(
            pos_knee.0[0] < zero_knee.0[0] + 0.015,
            "knee X drifted inward with foot_shift=+0.05: pos={pos_knee:?}, ref={zero_knee:?}"
        );

        // 2. Straight standing leg with `foot_shift = +0.05` under tiny `0.1 mm` floor lift
        // (and smooth progression across sub-millimetre steps): geometric `forward < 0` travel
        // limiting must keep the knee moving smoothly without snapping ~4.9 cm across the
        // toggle-clamp dead zone.
        let mut prev_knee: Option<Position> = None;
        for step in 0..=10 {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &pos_shift_geo, &inputs, Position::ORIGIN);
            let fk_knee = bones[thigh].tail;
            let dy = step as f32 * 0.0001;
            let target = bones[shin].tail + Vector::Y.scale(dy);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            super::solve_targets(
                &mut bones,
                &pos_shift_geo,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [true, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut [None; 4],
                    raw_hand_rotations: [None; 2],
                },
            );
            let knee = bones[thigh].tail;
            if step == 1 {
                let lift_move = knee.distance(fk_knee);
                assert!(
                    lift_move < 0.005,
                    "0.1 mm floor lift snapped straight foot_shift=+0.05 knee by {lift_move:.4} m"
                );
            }
            if let Some(prev) = prev_knee {
                let delta = knee.distance(prev);
                assert!(
                    delta < 0.005,
                    "knee popped {delta:.4} m across 0.1 mm floor step {step}"
                );
            }
            prev_knee = Some(knee);
        }
    }

    #[test]
    fn straight_leg_floor_cusp_has_no_forward_zero_cliff_and_caps_jitter() {
        let geometry = Bone::ALL.map(|b| {
            Geometry::new(
                SkeletonProportions {
                    foot_shift: 0.0,
                    ..SkeletonProportions::DEFAULT
                },
                b,
            )
        });
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();

        // Sweep thigh/shin pitch continuously across hyperextension -> straight -> slight flexion
        // under a 0.5 mm floor lift: there must be no step cliff across `forward == 0`, and knee
        // travel stays bounded below the raw sqrt(2 L Δd) cusp spike (~14 mm).
        let mut prev_knee: Option<Position> = None;
        for step in -10..=10 {
            let deg = step as f32 * 0.03;
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation = Orientation::from_axis_angle(Vector::X, deg.to_radians());
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, (-deg).to_radians());
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let fk_knee = bones[thigh].tail;
            let target = bones[shin].tail + Vector::Y.scale(0.0005);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [true, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut [None; 4],
                    raw_hand_rotations: [None; 2],
                },
            );
            let knee = bones[thigh].tail;
            assert!(
                knee.distance(fk_knee) < 0.006,
                "0.5 mm floor lift pumped knee by {:.4} m at deg={deg}",
                knee.distance(fk_knee)
            );
            if let Some(prev) = prev_knee {
                let jump = knee.distance(prev);
                assert!(
                    jump < 0.0015,
                    "knee jumped {jump:.4} m across forward==0 sweep at step {step} (deg={deg})"
                );
            }
            prev_knee = Some(knee);
        }
    }

    #[test]
    fn negative_foot_shift_and_temporal_pole_damping_reduce_knee_ik_jitter() {
        let thigh = Bone::LeftUpperLeg.index();
        let shin = Bone::LeftLowerLeg.index();
        let rad = f32::to_radians;

        // 1. Negative foot_shift (-2 cm default and -3.9 cm) on a straight leg with shin yaw/roll
        // noise must keep the pole anchored to the kneecap instead of triggering false bend trust.
        for foot_shift in [-0.02_f32, -0.039] {
            let geometry = Bone::ALL.map(|b| {
                Geometry::new(
                    SkeletonProportions {
                        foot_shift,
                        ..SkeletonProportions::DEFAULT
                    },
                    b,
                )
            });
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::Y, rad(15.0))
                * LocalRotation::from_axis_angle(Vector::Z, rad(1.5));
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let target = bones[shin].tail + Vector::Y.scale(0.001);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            let mut last_poles = [None; 4];
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [true, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.0,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
            let pole = last_poles[0].expect("pole recorded");
            assert!(
                pole.0[0].abs() < 0.05 && pole.0[2] < -0.99,
                "negative foot_shift={foot_shift} biased straight-leg pole sideways: {pole:?}"
            );
        }

        // 2. Multi-frame noisy slight knee bend (~10°): temporal pole damping cuts single-frame
        // lateral knee jitter dramatically while preserving exact ankle reach and fast intentional turns.
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let run_jitter_sim = |dt: f32| {
            let mut last_poles = [None; 4];
            let mut prev_knee: Option<Position> = None;
            let mut max_step = 0.0_f32;
            let mut max_ankle_err = 0.0_f32;
            for frame in 0..120 {
                let sign = if frame % 2 == 0 { 1.0 } else { -1.0 };
                let roll_noise = sign * 1.5_f32;
                let mut bones = [BoneState::DEFAULT; BONE_COUNT];
                let mut inputs = [InputSample::default(); BONE_COUNT];
                inputs[thigh].rotation = Orientation::from_axis_angle(Vector::Z, rad(roll_noise))
                    * LocalRotation::from_axis_angle(Vector::X, rad(5.0));
                inputs[thigh].rotation_active = true;
                inputs[shin].rotation = Orientation::from_axis_angle(Vector::Z, rad(-roll_noise))
                    * LocalRotation::from_axis_angle(Vector::X, rad(-5.0));
                inputs[shin].rotation_active = true;
                build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
                let target = bones[shin].tail + Vector::Y.scale(0.015);
                let mut targets = [None; BONE_COUNT];
                targets[shin] = Some(target);
                super::solve_targets(
                    &mut bones,
                    &geometry,
                    &mut inputs,
                    &targets,
                    Position::ORIGIN,
                    IkState {
                        floor_only: [true, false],
                        constrained: true,
                        constraint_mode: JointConstraintMode::Anatomical,
                        dt,
                        knee_bends: &mut [None; 2],
                        last_poles: &mut last_poles,
                        raw_hand_rotations: [None; 2],
                    },
                );
                let knee = bones[thigh].tail;
                if frame >= 10
                    && let Some(prev) = prev_knee
                {
                    max_step = max_step.max(knee.distance(prev));
                }
                max_ankle_err = max_ankle_err.max(bones[shin].tail.distance(target));
                prev_knee = Some(knee);
            }
            (max_step, max_ankle_err)
        };
        let (undamped_step, _) = run_jitter_sim(0.0);
        let (damped_step, damped_ankle_err) = run_jitter_sim(0.004);
        assert!(
            damped_ankle_err < 0.0005,
            "temporal pole damping degraded ankle reach: {damped_ankle_err:.5} m"
        );
        assert!(
            damped_step < undamped_step * 0.35,
            "temporal pole damping did not sufficiently reduce knee jitter: damped={damped_step:.5} m vs undamped={undamped_step:.5} m"
        );

        // 3. Intentional 45° outward knee turn over 200 ms tracks cleanly without sluggish lag.
        let mut last_poles = [None; 4];
        for frame in 0..50 {
            let turn = rad(45.0 * (frame as f32 / 49.0));
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let yaw = Orientation::from_axis_angle(Vector::Y, turn);
            inputs[thigh].rotation = yaw * LocalRotation::from_axis_angle(Vector::X, rad(20.0));
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = yaw * LocalRotation::from_axis_angle(Vector::X, rad(-20.0));
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let target = bones[shin].tail + Vector::Y.scale(0.01);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(target);
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [true, false],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.004,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
        }
        let expected = Orientation::from_axis_angle(Vector::Y, rad(45.0))
            .rotate_vector(Vector::new(0.0, 0.0, -1.0));
        let final_pole = last_poles[0].expect("pole recorded");
        let lag_deg = final_pole
            .dot(expected)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        assert!(
            lag_deg < 8.0,
            "intentional 45° knee turn lagged by {lag_deg:.2}°"
        );
    }

    #[test]
    fn ik_pole_entry_and_idle_tracking_avoid_sideways_knee_snaps() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let thigh = Bone::RightUpperLeg.index();
        let shin = Bone::RightLowerLeg.index();
        let rad = f32::to_radians;

        // 1. Barely brushing an IK target (0.05 mm error) with a 35° lagged `last_poles` must
        // blend smoothly from FK's `raw_pole` instead of snapping the knee sideways.
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        inputs[thigh].rotation = Orientation::from_axis_angle(Vector::X, rad(14.0));
        inputs[thigh].rotation_active = true;
        inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, rad(-14.0));
        inputs[shin].rotation_active = true;
        build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
        let fk_knee = bones[thigh].tail;
        let fk_ankle = bones[shin].tail;

        let lagged_pole = Orientation::from_axis_angle(Vector::Y, rad(35.0))
            .rotate_vector(Vector::new(0.0, 0.0, -1.0));
        let mut last_poles = [None, Some(lagged_pole), None, None];
        let mut targets = [None; BONE_COUNT];
        targets[shin] = Some(fk_ankle + Vector::Y.scale(0.00005));
        super::solve_targets(
            &mut bones,
            &geometry,
            &mut inputs,
            &targets,
            Position::ORIGIN,
            IkState {
                floor_only: [false, true],
                constrained: true,
                constraint_mode: JointConstraintMode::Anatomical,
                dt: 0.002,
                knee_bends: &mut [None; 2],
                last_poles: &mut last_poles,
                raw_hand_rotations: [None; 2],
            },
        );
        let entry_jump = bones[thigh].tail.distance(fk_knee);
        assert!(
            entry_jump < 0.001,
            "tiny ankle IK onset snapped knee sideways by {entry_jump:.5} m"
        );

        // 2. Smoothly ramping ankle correction from 0 to 10 mm stays continuous every step.
        let mut prev_knee = fk_knee;
        let mut last_poles = [None, Some(lagged_pole), None, None];
        for step in 1..=20 {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation = Orientation::from_axis_angle(Vector::X, rad(14.0));
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, rad(-14.0));
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let mut targets = [None; BONE_COUNT];
            targets[shin] = Some(bones[shin].tail + Vector::Y.scale(step as f32 * 0.0005));
            super::solve_targets(
                &mut bones,
                &geometry,
                &mut inputs,
                &targets,
                Position::ORIGIN,
                IkState {
                    floor_only: [false, true],
                    constrained: true,
                    constraint_mode: JointConstraintMode::Anatomical,
                    dt: 0.002,
                    knee_bends: &mut [None; 2],
                    last_poles: &mut last_poles,
                    raw_hand_rotations: [None; 2],
                },
            );
            let jump = bones[thigh].tail.distance(prev_knee);
            assert!(
                jump < 0.003,
                "step {step}: knee jumped {jump:.5} m during IK pole ramp-in"
            );
            prev_knee = bones[thigh].tail;
        }

        // 3. `track_idle_leg_pole` transitions smoothly as FK bend crosses 3 cm without a step.
        let mut prev_idle = None::<Vector<WorldSpace>>;
        for step in 0..=30 {
            let flex = rad(step as f32 * 0.5);
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[thigh].rotation = Orientation::from_axis_angle(Vector::Y, rad(20.0))
                * LocalRotation::from_axis_angle(Vector::X, flex);
            inputs[thigh].rotation_active = true;
            inputs[shin].rotation = Orientation::from_axis_angle(Vector::X, -flex);
            inputs[shin].rotation_active = true;
            build_all(&mut bones, &geometry, &inputs, Position::ORIGIN);
            let mut pole = None;
            super::track_idle_leg_pole(
                &mut pole,
                &bones[thigh],
                &bones[shin],
                &geometry[shin],
                0.0,
            );
            let cur = pole.expect("idle pole tracked");
            if let Some(prev) = prev_idle {
                let delta_deg = prev.dot(cur).clamp(-1.0, 1.0).acos().to_degrees();
                assert!(
                    delta_deg < 3.0,
                    "step {step}: idle pole jumped {delta_deg:.2}° across straight-leg blend"
                );
            }
            prev_idle = Some(cur);
        }
    }
}
