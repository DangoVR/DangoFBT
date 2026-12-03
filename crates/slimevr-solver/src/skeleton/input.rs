use slimevr_domain::{BONE_COUNT, Bone, BoneSpace, PoseTime, Vector};

use super::{
    Displacement, LEGS, Orientation, Position, SkeletonOptions, remap, scale_rotation, twist_about,
};

const PREDICTION_CARRYOVER_TIME_SECS: f32 = 0.025;
const MAX_PREDICTION_CARRYOVER_RATIO: f32 = 0.5;
const MIN_PREDICTION_DT_SECS: f32 = 0.004;
const MAX_PREDICTION_ANGLE_RAD: f32 = 25.0_f32.to_radians();
const PREDICTION_RETRACT_GRACE_SECS: f32 = 0.020;
const PREDICTION_RETRACT_WINDOW_SECS: f32 = 0.120;

#[derive(Debug, Clone, Copy)]
pub(super) struct InputSample {
    pub(super) rotation: Orientation,
    pub(super) rotation_active: bool,
    pub(super) acceleration: Displacement,
    pub(super) acceleration_active: bool,
    pub(super) position: Option<Position>,
}

impl Default for InputSample {
    fn default() -> Self {
        Self {
            rotation: Orientation::IDENTITY,
            rotation_active: false,
            acceleration: Vector::ZERO,
            acceleration_active: false,
            position: None,
        }
    }
}

#[derive(Debug)]
struct Filter {
    source_at: PoseTime,
    start_at: PoseTime,
    from: Option<InputSample>,
    target: InputSample,
    running: InputSample,
    predicted: Orientation,
    interval: f32,
    remaining: f32,
}

#[derive(Debug, Default)]
pub(super) struct Input {
    source: InputSample,
    sample_time: Option<PoseTime>,
    dirty: bool,
    filter: Option<Filter>,
}

impl Input {
    pub(super) fn set_rotation(&mut self, at: PoseTime, rotation: Orientation) {
        self.source.rotation = rotation;
        self.source.rotation_active = true;
        self.set_time(at);
    }

    pub(super) fn set_time(&mut self, at: PoseTime) {
        self.sample_time = Some(at);
        self.dirty = true;
    }

    pub(super) fn set_position(&mut self, position: Position) {
        self.source.position = Some(position);
        self.dirty = true;
    }

    pub(super) fn set_acceleration(&mut self, acceleration: Displacement) {
        self.source.acceleration = acceleration;
        self.source.acceleration_active = true;
        self.dirty = true;
    }

    pub(super) fn position(&self) -> Option<Position> {
        self.source.position
    }

    pub(super) fn active_rotation(&self) -> Option<Orientation> {
        self.source.rotation_active.then_some(self.source.rotation)
    }

    pub(super) fn reset_filter(&mut self) {
        self.filter = None;
    }

    pub(super) fn resample(
        &mut self,
        at: PoseTime,
        frame_dt: f32,
        bone: Bone,
        seed: Orientation,
        options: &SkeletonOptions,
    ) -> InputSample {
        if !self.source.rotation_active
            && !self.source.acceleration_active
            && self.source.position.is_none()
        {
            return InputSample {
                rotation: seed,
                ..self.source
            };
        }
        if self.dirty || self.filter.is_none() {
            let source_at = self.sample_time.take().unwrap_or(at);
            let target = InputSample {
                rotation: if self.source.rotation_active {
                    self.source.rotation
                } else {
                    seed
                },
                ..self.source
            };
            let previous = self.filter.as_ref();
            let pose_dt = previous
                .and_then(|p| source_at.0.checked_since(p.source_at.0))
                .map_or(0.0, |dt| dt.as_secs_f32());
            let carryover = remap(options.smoothing_strength, 0.0, 1.0, 0.6, 0.92);
            let interval =
                (pose_dt + previous.map_or(0.0, |p| p.remaining.min(0.9) * carryover)).max(0.0);
            let prediction =
                options.prediction_strength * 0.03 * if is_fast_arm(bone) { 1.4 } else { 1.0 };
            let predicted = if let Some(previous) =
                previous.filter(|_| prediction > 0.0 && target.rotation_active)
            {
                let previous_delta = previous.target.rotation.inverse() * previous.predicted;
                let carryover_ratio = if pose_dt > 0.0 {
                    (PREDICTION_CARRYOVER_TIME_SECS / pose_dt).min(MAX_PREDICTION_CARRYOVER_RATIO)
                } else {
                    MAX_PREDICTION_CARRYOVER_RATIO
                };
                let target_delta = previous.target.rotation.inverse() * target.rotation;
                let extrapolated = if pose_dt > 0.0 {
                    let effective_dt = pose_dt.max(MIN_PREDICTION_DT_SECS);
                    scale_rotation(target_delta, prediction / effective_dt)
                } else {
                    super::LocalRotation::IDENTITY
                };
                let delta = super::kinematics::limit_angle(
                    scale_rotation(previous_delta, carryover_ratio) * extrapolated,
                    MAX_PREDICTION_ANGLE_RAD,
                );
                target.rotation * delta
            } else {
                target.rotation
            };
            self.filter = Some(Filter {
                source_at,
                start_at: at,
                from: previous.map(|p| p.running),
                target,
                running: target,
                predicted,
                interval,
                remaining: 0.0,
            });
            self.dirty = false;
        }
        let Some(filter) = &mut self.filter else {
            return self.source;
        };
        let Some(from) = filter.from else {
            return filter.target;
        };
        let elapsed =
            at.0.checked_since(filter.start_at.0)
                .map_or(frame_dt, |dt| dt.as_secs_f32() + frame_dt);
        let upsample = if filter.interval > 0.0 {
            (elapsed / filter.interval).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let mut out = filter.target;
        if out.rotation_active {
            let rot_interval = filter.interval + options.smoothing_strength * 0.05;
            out.rotation = if rot_interval > 0.0 && elapsed < rot_interval {
                from.rotation
                    .slerp(filter.predicted, elapsed / rot_interval)
            } else {
                let overdue = (elapsed - rot_interval).max(0.0);
                if overdue <= PREDICTION_RETRACT_GRACE_SECS {
                    filter.predicted
                } else {
                    let retract = ((overdue - PREDICTION_RETRACT_GRACE_SECS)
                        / PREDICTION_RETRACT_WINDOW_SECS)
                        .clamp(0.0, 1.0);
                    filter.predicted.slerp(filter.target.rotation, retract)
                }
            };
        }
        if out.acceleration_active {
            out.acceleration = from.acceleration.lerp(out.acceleration, upsample);
        }
        if let Some((previous, target)) = from.position.zip(out.position) {
            out.position = Some(previous.lerp(target, upsample));
        }
        filter.remaining = (filter.interval - elapsed).max(0.0);
        filter.running = out;
        out
    }
}

fn is_fast_arm(bone: Bone) -> bool {
    use Bone::*;
    matches!(
        bone,
        LeftShoulder | RightShoulder | LeftUpperArm | RightUpperArm | LeftLowerArm | RightLowerArm
    )
}

pub(super) fn impute(inputs: &mut [InputSample; BONE_COUNT], options: &SkeletonOptions) {
    fallback(inputs);
    impute_spine(inputs, options);
    impute_neck(inputs);
    for (bone, source) in [
        (Bone::Head, Bone::Neck),
        (Bone::LeftFoot, Bone::LeftLowerLeg),
        (Bone::RightFoot, Bone::RightLowerLeg),
    ] {
        inherit(inputs, bone, source);
    }
    impute_arms(inputs);
    impute_fingers(inputs);
    impute_toes(inputs);
    if options.enforce_constraints {
        super::kinematics::constrain_observations(inputs, options.constraint_mode);
    }
}

fn inherit(inputs: &mut [InputSample; BONE_COUNT], bone: Bone, source: Bone) {
    let source = inputs[source.index()];
    let bone = &mut inputs[bone.index()];
    if !bone.rotation_active {
        bone.rotation = source.rotation;
    }
    if !bone.acceleration_active {
        bone.acceleration = source.acceleration;
    }
}

fn fallback(inputs: &mut [InputSample; BONE_COUNT]) {
    use super::SPINE;
    use Bone::*;
    let mut active_rotation = [None; BONE_COUNT];
    let mut active_acceleration = [None; BONE_COUNT];
    for bone in Bone::ALL {
        let index = bone.index();
        let parent_rotation = bone.parent().and_then(|p| active_rotation[p.index()]);
        let parent_acceleration = bone.parent().and_then(|p| active_acceleration[p.index()]);
        let child_fallbacks = match bone {
            Head | Neck | UpperChest | LowerChest | UpperWaist | LowerWaist => &SPINE[index + 1..],
            LeftUpperLeg => &LEGS[0][1..],
            RightUpperLeg => &LEGS[1][1..],
            LeftLowerLeg => &LEGS[0][2..],
            RightLowerLeg => &LEGS[1][2..],
            _ => &[],
        };
        active_rotation[index] = if inputs[index].rotation_active {
            Some(bone)
        } else {
            if let Some(source) = parent_rotation.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].rotation_active)
            }) {
                inputs[index].rotation =
                    inputs[source.index()].rotation.euler_heading().into_space();
            }
            parent_rotation
        };
        active_acceleration[index] = if inputs[index].acceleration_active {
            Some(bone)
        } else {
            if let Some(source) = parent_acceleration.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].acceleration_active)
            }) {
                inputs[index].acceleration = inputs[source.index()].acceleration;
            }
            parent_acceleration
        };
    }
}

#[derive(Clone, Copy)]
struct Reliability {
    forward: f32,
    side: Option<f32>,
    fraction: f32,
}

const fn r(forward: f32, side: f32, fraction: f32) -> Reliability {
    Reliability {
        forward,
        side: Some(side),
        fraction,
    }
}

const fn f(forward: f32) -> Reliability {
    Reliability {
        forward,
        side: None,
        fraction: 1.0,
    }
}

// Rows are the five imputed bones; columns are the same five references, then both thighs.
const SPINE_RELIABILITY: [[Reliability; 6]; 5] = [
    [
        r(-11.5, -20.0, 1.0),
        r(-6.0, -15.0, 0.0),
        r(1.5, 4.0, 0.44),
        r(2.0, 5.0, 0.4),
        r(4.0, 6.25, 0.4),
        r(4.0, 5.0, 1.0),
    ],
    [
        r(-18.0, 40.0, 1.0),
        f(30.0),
        r(1.5, 10.0, 0.44),
        r(2.0, 8.0, 0.4),
        r(4.0, 7.25, 0.4),
        r(4.0, 6.0, 1.0),
    ],
    [
        f(10.5),
        f(11.5),
        f(40.0),
        r(16.0, 18.0, 0.85),
        r(4.5, 13.5, 0.88),
        r(0.25, 12.0, 1.0),
    ],
    [
        f(6.0),
        f(6.75),
        f(25.0),
        f(38.0),
        r(5.25, 13.0, 0.88),
        r(1.75, 11.0, 1.0),
    ],
    [
        r(9.5, 9.0, 1.0),
        r(9.75, 9.25, 1.0),
        r(13.0, 20.0, 1.0),
        r(14.0, 30.0, 1.0),
        r(38.0, 60.0, 1.0),
        r(7.0, 17.0, 1.0),
    ],
];
const SPINE_BONES: [Bone; 5] = [
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];

fn nearest_sources(
    indices: impl Iterator<Item = usize>,
    active: &[bool; 6],
    reliability: &[Reliability; 6],
    buffer: &mut [usize; 6],
) -> usize {
    let mut count = 0;
    let mut weight = 0.0;
    for index in indices.filter(|&i| active[i]) {
        buffer[count] = index;
        count += 1;
        weight += reliability[index].fraction;
        if weight >= 1.0 {
            break;
        }
    }
    count
}

fn weights<'a>(
    parts: &'a [usize],
    reliability: &'a [Reliability; 6],
) -> impl Iterator<Item = (usize, f32)> + 'a {
    let mut used = 0.0;
    parts.iter().enumerate().map(move |(i, &part)| {
        let ratio = if i + 1 == parts.len() {
            1.0 - used
        } else {
            reliability[part].fraction
        };
        used += ratio;
        (part, ratio)
    })
}

fn average_reliability(parts: &[usize], reliability: &[Reliability; 6]) -> (f32, Option<f32>) {
    let mut forward = 0.0;
    let mut side = None;
    for (part, weight) in weights(parts, reliability) {
        forward += reliability[part].forward * weight;
        if let Some(value) = reliability[part].side {
            *side.get_or_insert(0.0) += value * weight;
        }
    }
    (forward, side)
}

fn average_spine_rotation(
    parts: &[usize],
    reliability: &[Reliability; 6],
    rotations: &[Orientation; 5],
    thighs: [Orientation; 2],
    parent: Orientation,
) -> Orientation {
    let mut sum = [0.0; 4];
    let mut anchor = None;
    for (part, weight) in weights(parts, reliability).filter(|(_, weight)| *weight != 0.0) {
        let rotation = if part < rotations.len() {
            rotations[part]
        } else {
            average_thighs(thighs, parent)
        };
        let q = rotation.xyzw();
        let basis = *anchor.get_or_insert(q);
        let sign = if q.into_iter().zip(basis).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
            -1.0
        } else {
            1.0
        };
        for (component, q) in sum.iter_mut().zip(q) {
            *component += q * weight * sign;
        }
    }
    Orientation::try_from_xyzw(sum).unwrap_or(Orientation::IDENTITY)
}

fn average_thighs([left, right]: [Orientation; 2], parent: Orientation) -> Orientation {
    let weight = |orientation| {
        let local = parent.inverse() * orientation;
        let roll = twist_about(local, Vector::Z);
        let rest = local * roll.inverse();
        3.0 + (roll.angle_between(super::LocalRotation::IDENTITY) * 16.0).powf(1.8)
            + rest.angle_between(super::LocalRotation::IDENTITY) * 10.0
    };
    let (l, r) = (weight(left), weight(right));
    left.nlerp(right, l / (l + r))
}

fn impute_spine(inputs: &mut [InputSample; BONE_COUNT], options: &SkeletonOptions) {
    let thighs = [
        inputs[Bone::LeftUpperLeg.index()],
        inputs[Bone::RightUpperLeg.index()],
    ];
    let rotations = SPINE_BONES.map(|part| inputs[part.index()].rotation);
    let active: [bool; 6] = std::array::from_fn(|i| {
        if i < SPINE_BONES.len() {
            inputs[SPINE_BONES[i].index()].rotation_active
        } else {
            thighs.iter().all(|it| it.rotation_active)
        }
    });
    for (i, bone) in SPINE_BONES.into_iter().enumerate() {
        let reliability = &SPINE_RELIABILITY[i];
        let mut to = [0; 6];
        let mut from = [0; 6];
        let mut to_count = nearest_sources(i + 1..6, &active, reliability, &mut to);
        if to_count == 0 {
            continue;
        }
        let from_count = nearest_sources((0..=i).rev(), &active, reliability, &mut from);
        let from_rotations = if from_count == 0 {
            from[0] = to[0];
            let next = to[0];
            if next >= SPINE_RELIABILITY.len() {
                continue;
            }
            to_count = nearest_sources(next + 1..6, &active, &SPINE_RELIABILITY[next], &mut to);
            if to_count == 0 {
                continue;
            }
            &from[..1]
        } else {
            &from[..from_count]
        };
        // `from_reliability` uses the source bone itself if there is no higher reference.
        let from_reliability = if from_count == 0 {
            std::slice::from_ref(&i)
        } else {
            &from[..from_count]
        };
        let (forward_a, side_a) = average_reliability(from_reliability, reliability);
        let (forward_b, side_b) = average_reliability(&to[..to_count], reliability);
        let thighs = thighs.map(|part| part.rotation);
        let a = average_spine_rotation(
            from_rotations,
            reliability,
            &rotations,
            thighs,
            Orientation::IDENTITY,
        );
        let b = average_spine_rotation(&to[..to_count], reliability, &rotations, thighs, a);
        let ratio = |from: f32, to: f32| {
            let reliability = 0.5 * to / from;
            let curvature = options.spine_curvature;
            if active[i] || from_count == 0 {
                reliability * curvature
            } else {
                let base = options.spine_upper_to_lower;
                let adjusted = if base <= 0.5 {
                    base * 2.0 * reliability
                } else {
                    reliability + (base - 0.5) * 2.0 * (1.0 - reliability)
                };
                base + (adjusted - base) * curvature
            }
        };
        let forward = ratio(forward_a, forward_b);
        let blended = if side_a.is_some() || side_b.is_some() {
            let side = ratio(side_a.unwrap_or(forward_a), side_b.unwrap_or(forward_b));
            blend_swing_twist(a, b, Vector::X, forward, side)
        } else {
            a.slerp(b, forward)
        };
        inputs[bone.index()].rotation = if active[i] {
            const MAX_ACTIVE_SPINE_RELAXATION_RAD: f32 = 12.0_f32.to_radians();
            let measured = rotations[i];
            let delta = super::kinematics::limit_angle(
                measured.inverse() * blended,
                MAX_ACTIVE_SPINE_RELAXATION_RAD,
            );
            measured * delta
        } else {
            blended
        };
    }
}

fn blend_swing_twist(
    a: Orientation,
    b: Orientation,
    axis: Vector<BoneSpace>,
    twist_ratio: f32,
    swing_ratio: f32,
) -> Orientation {
    let local = a.inverse() * b;
    let twist = twist_about(local, axis);
    a * scale_rotation(local * twist.inverse(), swing_ratio) * scale_rotation(twist, twist_ratio)
}

fn impute_neck(inputs: &mut [InputSample; BONE_COUNT]) {
    use Bone::*;
    if !inputs[Neck.index()].rotation_active {
        let chest = inputs[UpperChest.index()].rotation;
        let head = inputs[Head.index()].rotation;
        let pitch = twist_about(chest.inverse() * head, Vector::X);
        let [x, _, _, w] = pitch.xyzw();
        let ratio = if x * w < 0.0 { 1.25 } else { 0.74 };
        inputs[Neck.index()].rotation = blend_swing_twist(chest, head, Vector::X, ratio, 1.0);
    }
}

fn impute_arms(inputs: &mut [InputSample; BONE_COUNT]) {
    use Bone::*;
    let chest = inputs[UpperChest.index()];
    for [shoulder, upper_arm, lower_arm, hand] in [
        [LeftShoulder, LeftUpperArm, LeftLowerArm, LeftHand],
        [RightShoulder, RightUpperArm, RightLowerArm, RightHand],
    ] {
        let [s, u, l, h] = [shoulder, upper_arm, lower_arm, hand].map(|part| inputs[part.index()]);
        for (bone, direct, secondary, fallback_ratio) in [
            (shoulder, None, u.rotation_active.then_some(u), 0.04),
            (
                upper_arm,
                [l, h].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.4,
            ),
            (
                lower_arm,
                [h, u].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.2,
            ),
            (
                hand,
                [l, u].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.25,
            ),
        ] {
            let out = &mut inputs[bone.index()];
            if !out.rotation_active {
                out.rotation = direct.map(|it| it.rotation).unwrap_or_else(|| {
                    secondary.map_or(chest.rotation, |other| {
                        chest.rotation.nlerp(other.rotation, fallback_ratio)
                    })
                });
            }
            if !out.acceleration_active {
                out.acceleration = direct.map(|it| it.acceleration).unwrap_or_else(|| {
                    secondary.map_or(chest.acceleration, |other| {
                        chest.acceleration.lerp(other.acceleration, fallback_ratio)
                    })
                });
            }
        }
    }
}

fn impute_fingers(inputs: &mut [InputSample; BONE_COUNT]) {
    const CURL: [f32; 3] = [1.0, 2.12, 3.03];
    const SIDE: [f32; 3] = [1.0, 1.04, 1.10];
    const ORDER: [[usize; 2]; 3] = [[1, 2], [2, 0], [1, 0]];
    for (hand, sign) in [(Bone::LeftHand, 1.0), (Bone::RightHand, -1.0)] {
        let hand_rotation = inputs[hand.index()].rotation;
        for (finger, &proximal) in hand.children().iter().enumerate() {
            let axis = if finger == 0 {
                Vector::X.scale(-1.0)
            } else {
                Vector::Z.scale(sign)
            };
            let intermediate = proximal.children()[0];
            let distal = intermediate.children()[0];
            let chain = [proximal, intermediate, distal];
            for (i, bone) in chain.into_iter().enumerate() {
                if inputs[bone.index()].rotation_active {
                    continue;
                }
                let other = ORDER[i]
                    .into_iter()
                    .find(|&j| inputs[chain[j].index()].rotation_active);
                inputs[bone.index()].rotation = if let Some(j) = other {
                    let target = inputs[chain[j].index()].rotation;
                    let local = hand_rotation.inverse() * target;
                    let [x, y, z, w] = local.xyzw();
                    let bend = Vector::new(x, y, z).dot(axis) * w;
                    if bend < 0.0 {
                        hand_rotation.slerp(target, SIDE[i] / SIDE[j])
                    } else {
                        blend_swing_twist(
                            hand_rotation,
                            target,
                            axis,
                            CURL[i] / CURL[j],
                            SIDE[i] / SIDE[j],
                        )
                    }
                } else {
                    hand_rotation * super::LocalRotation::from_axis_angle(axis, 0.15 * CURL[i])
                };
            }
        }
    }
}

fn impute_toes(inputs: &mut [InputSample; BONE_COUNT]) {
    const ORDER: [[usize; 4]; 5] = [
        [1, 2, 3, 4],
        [2, 3, 4, 0],
        [1, 3, 4, 0],
        [2, 1, 4, 0],
        [3, 2, 1, 0],
    ];
    for [_, _, foot] in LEGS {
        let toes = foot.children();
        for (&toe, order) in toes.iter().zip(ORDER) {
            if !inputs[toe.index()].rotation_active {
                let source = order
                    .into_iter()
                    .map(|i| toes[i])
                    .find(|t| inputs[t.index()].rotation_active)
                    .unwrap_or(foot);
                inputs[toe.index()].rotation = inputs[source.index()].rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use slimevr_domain::MonoTime;

    use super::*;

    fn pose_time(ms: u64) -> PoseTime {
        PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms)))
    }

    fn yaw(rad: f32) -> Orientation {
        Orientation::from_axis_angle(Vector::Y, rad)
    }

    fn carryover_angle_after(second_gap_ms: u64) -> f32 {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        let motion = yaw(0.1);
        input.set_rotation(pose_time(0), Orientation::IDENTITY);
        input.resample(
            pose_time(0),
            0.0,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );

        input.set_rotation(pose_time(10), motion);
        input.resample(
            pose_time(10),
            0.0,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );

        let third = pose_time(10 + second_gap_ms);
        input.set_rotation(third, motion);
        input.resample(third, 0.0, Bone::Hip, Orientation::IDENTITY, &options);

        let predicted = input.filter.expect("filter initialized").predicted;
        motion.angle_between(predicted)
    }

    #[test]
    fn prediction_carryover_scales_with_pose_dt_and_caps_at_half() {
        let fast = carryover_angle_after(10);
        let boundary = carryover_angle_after(50);
        let medium = carryover_angle_after(100);
        let slow = carryover_angle_after(250);

        assert!((fast - 0.15).abs() < 1e-4, "fast={fast}");
        assert!((boundary - 0.15).abs() < 1e-4, "boundary={boundary}");
        assert!((medium - 0.075).abs() < 1e-4, "medium={medium}");
        assert!((slow - 0.03).abs() < 1e-4, "slow={slow}");
        assert!(medium > slow);
    }

    #[test]
    fn impute_neck_is_invariant_to_quaternion_twin_polarity() {
        for (pitch_deg, yaw_deg, roll_deg) in [
            (-30.0_f32, 0.0_f32, 0.0_f32),
            (30.0, 0.0, 0.0),
            (-25.0, 40.0, -15.0),
            (180.0, 0.0, 0.0),
        ] {
            let head = Orientation::from_euler_yxz(
                pitch_deg.to_radians(),
                yaw_deg.to_radians(),
                roll_deg.to_radians(),
            );
            let twin =
                Orientation::try_from_xyzw(head.xyzw().map(|c| -c)).expect("negated unit quat");

            let mut a = [InputSample::default(); BONE_COUNT];
            let mut b = [InputSample::default(); BONE_COUNT];
            a[Bone::Head.index()].rotation = head;
            a[Bone::Head.index()].rotation_active = true;
            b[Bone::Head.index()].rotation = twin;
            b[Bone::Head.index()].rotation_active = true;

            impute_neck(&mut a);
            impute_neck(&mut b);

            let diff = a[Bone::Neck.index()]
                .rotation
                .angle_between(b[Bone::Neck.index()].rotation);
            assert!(
                diff < 1e-5,
                "twin mismatch at ({pitch_deg}, {yaw_deg}, {roll_deg}): diff={diff}"
            );
        }
    }

    #[test]
    fn prediction_is_bounded_on_burst_dt_and_retracts_after_stall() {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        // Initial sample and a tiny 0.5 ms burst arrival with a 2 degree step.
        input.set_rotation(pose_time(0), Orientation::IDENTITY);
        input.resample(
            pose_time(0),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        let target = yaw(2.0_f32.to_radians());
        input.set_time(PoseTime(slimevr_domain::MonoTime::from_elapsed(
            Duration::from_micros(500),
        )));
        input.set_rotation(
            PoseTime(slimevr_domain::MonoTime::from_elapsed(
                Duration::from_micros(500),
            )),
            target,
        );
        let at_burst = input.resample(
            PoseTime(slimevr_domain::MonoTime::from_elapsed(
                Duration::from_micros(500),
            )),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        // Lead must stay well under MAX_PREDICTION_ANGLE_RAD (25 deg) instead of 84x amplification.
        assert!(
            at_burst.rotation.angle_between(target) <= MAX_PREDICTION_ANGLE_RAD + 1e-4,
            "burst lead too large: {}",
            at_burst.rotation.angle_between(target).to_degrees()
        );

        // Now feed a large 12 deg step at 10 ms so prediction hits the 25 deg cap, then stall.
        let large_target = yaw(14.0_f32.to_radians());
        input.set_rotation(pose_time(11), large_target);
        input.resample(
            pose_time(11),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        let lead = input
            .filter
            .as_ref()
            .expect("filter initialized")
            .predicted
            .angle_between(large_target);
        assert!(lead <= MAX_PREDICTION_ANGLE_RAD + 1e-4);

        // After 200 ms of silence, rotation must retract cleanly back to target instead of overshooting.
        let stalled = input.resample(
            pose_time(211),
            0.002,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        assert!(
            stalled.rotation.angle_between(large_target) < 1e-5,
            "stalled rotation did not retract to target: {}",
            stalled.rotation.angle_between(large_target)
        );
    }

    #[test]
    fn position_and_acceleration_do_not_overshoot_on_delayed_packets() {
        let mut input = Input::default();
        let options = SkeletonOptions::default();
        let p0 = Position::new(0.0, 1.0, 0.0);
        let p1 = Position::new(0.0, 1.5, 0.0);
        input.set_position(p0);
        input.set_acceleration(Vector::ZERO);
        input.set_time(pose_time(0));
        input.resample(
            pose_time(0),
            0.0,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        input.set_position(p1);
        input.set_acceleration(Vector::new(0.0, 2.0, 0.0));
        input.set_time(pose_time(20));
        input.resample(
            pose_time(20),
            0.0,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        let delayed = input.resample(
            pose_time(250),
            0.002,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        assert_eq!(delayed.position, Some(p1));
        assert_eq!(delayed.acceleration, Vector::new(0.0, 2.0, 0.0));
    }

    #[test]
    fn active_hip_relaxation_is_capped_when_thighs_swing_sharply() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let hip_measured = Orientation::IDENTITY;
        inputs[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        inputs[Bone::UpperChest.index()].rotation_active = true;
        inputs[Bone::Hip.index()].rotation = hip_measured;
        inputs[Bone::Hip.index()].rotation_active = true;
        // Both thighs pitched sharply forward/upward by 90 deg.
        let thigh_up = Orientation::from_axis_angle(Vector::X, 90.0_f32.to_radians());
        inputs[Bone::LeftUpperLeg.index()].rotation = thigh_up;
        inputs[Bone::LeftUpperLeg.index()].rotation_active = true;
        inputs[Bone::RightUpperLeg.index()].rotation = thigh_up;
        inputs[Bone::RightUpperLeg.index()].rotation_active = true;

        let options = SkeletonOptions {
            spine_curvature: 1.0,
            ..SkeletonOptions::default()
        };
        impute_spine(&mut inputs, &options);
        let drift_deg = inputs[Bone::Hip.index()]
            .rotation
            .angle_between(hip_measured)
            .to_degrees();
        assert!(
            drift_deg <= 12.05,
            "active hip relaxed too far: {drift_deg}"
        );
    }
}
