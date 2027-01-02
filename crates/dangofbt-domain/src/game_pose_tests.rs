use super::*;
use crate::{Bone, BoneSpace, GameOffsets, game_arm};
use std::f32::consts::FRAC_PI_2;

const PLANTED: GameSupport = GameSupport {
    foot: 1.0,
    knee: 0.0,
};
const FREE: GameSupport = GameSupport {
    foot: 0.0,
    knee: 0.0,
};

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

fn segment(head: Position, down: f32, shift: f32, pitch: f32) -> BoneState {
    let rotation = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::X, pitch);
    let span = rotation.rotate_vector(Vector::new(0.0, -down, -shift));
    let aligned = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), span);
    BoneState::new(head, head + span, aligned).with_rotation(rotation)
}

fn rig(torso: [f32; 4], legs: [[f32; 2]; 2], shift: f32) -> [BoneState; BONE_COUNT] {
    let mut bones = [BoneState::DEFAULT; BONE_COUNT];
    let neck = Position::new(0.0, 1.42, 0.0);
    let mut root = neck;
    for ((bone, length), pitch) in [UpperChest, LowerChest, UpperWaist, LowerWaist]
        .into_iter()
        .zip([0.18, 0.12, 0.14, 0.06])
        .zip(torso)
    {
        let part = segment(root, length, 0.0, pitch);
        bones[bone.index()] = part;
        root = part.tail;
    }
    let hip = segment(root, 0.05, 0.0, 0.0);
    bones[Hip.index()] = hip;
    for (side, [upper, lower, foot]) in [
        [LeftUpperLeg, LeftLowerLeg, LeftFoot],
        [RightUpperLeg, RightLowerLeg, RightFoot],
    ]
    .into_iter()
    .enumerate()
    {
        let socket = hip.tail + Vector::X.scale(if side == 0 { -0.10 } else { 0.10 });
        let thigh = segment(socket, 0.4, 0.0, legs[side][0]);
        let shin = segment(thigh.tail, 0.4, shift, legs[side][1]);
        bones[upper.index()] = thigh;
        bones[lower.index()] = shin;
        bones[foot.index()] = segment(shin.tail, 0.07, 0.12, 0.0);
    }
    let shoulder = neck + Vector::new(-0.2, -0.05, 0.0);
    bones[LeftShoulder.index()] = BoneState::new(neck, shoulder, Rotation::IDENTITY);
    let arm = segment(shoulder, 0.3, 0.0, 0.0);
    bones[LeftUpperArm.index()] = arm;
    bones[LeftLowerArm.index()] = segment(arm.tail, 0.25, 0.0, FRAC_PI_2);
    bones
}

fn length(leg_percent: u8) -> GameProportions {
    GameProportions {
        leg_percent,
        ..Default::default()
    }
}

#[test]
fn neutral_and_isolated_adjustments_keep_existing_outputs() {
    let bones = rig([0.0; 4], [[0.8, -0.7]; 2], -0.02);
    let wrist = Some(bones[LeftLowerArm.index()].tail);
    let defaults = GameProportions::default();
    assert_eq!(defaults.chest_anchor, ChestOutputAnchor::Center);
    assert_eq!(defaults.chest_rotation_percent, 50);
    assert!(!defaults.is_physical_identity());
    let mut p = GameProportions::PHYSICAL_IDENTITY;
    assert!(p.is_physical_identity());
    let neutral = game_pose(&bones, [None; 2], [PLANTED; 2], p);
    assert_eq!(neutral.points, GAME_OFFSET_BONES.map(|b| bones[b.index()]));
    for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
        assert_eq!(
            neutral.output_reference(&bones, slot, p),
            bones[bone.index()]
        );
    }
    assert_eq!(neutral.limbs, [Ok(None); 4]);
    assert_eq!(neutral.spine, None);
    p.knee_shift = Metres(0.04);
    let physical = |b: Bone| &bones[b.index()];
    let planted_knee = game_pose(&bones, [None; 2], [PLANTED; 2], p);
    assert_eq!(planted_knee.spine, None);
    near(
        planted_knee.points[1]
            .head
            .distance(physical(LeftFoot).head),
        0.0,
    );
    near(
        planted_knee.points[1]
            .tail
            .distance(physical(LeftFoot).tail),
        0.0,
    );
    let [lh, lk, la] = planted_knee.limbs[2].unwrap().unwrap();
    near(lh.distance(lk), 0.36);
    near(lk.distance(la), 0.44_f32.hypot(0.02));
    near(la.distance(physical(LeftLowerLeg).tail), 0.0);
    let free_knee = game_pose(&bones, [None; 2], [FREE; 2], p);
    let [fh, fk, fa] = free_knee.limbs[2].unwrap().unwrap();
    near(fh.distance(fk), 0.36);
    near(fk.distance(fa), 0.44_f32.hypot(0.02));
    assert!(
        fa.distance(physical(LeftLowerLeg).tail) > 0.03,
        "free bent leg should move its ankle when knee height shifts"
    );
    near(free_knee.points[1].head.distance(fa), 0.0);
    p = GameProportions {
        arm_percent: 110,
        ..Default::default()
    };
    let elbow = game_pose(&bones, [wrist, None], [FREE; 2], p);
    assert_eq!(
        elbow.points[6],
        game_arm(
            physical(LeftUpperArm),
            physical(LeftLowerArm),
            wrist,
            110,
            Metres(0.0)
        )
        .unwrap()
    );
    assert_eq!(elbow.limbs[1], Err(ArmReachError::MissingWrist));
    assert_eq!(elbow.points[3], *physical(LeftUpperLeg));
}

#[test]
fn hip_references_follow_the_bent_game_spine_without_moving_the_legs() {
    let mut bones = rig([0.2, 0.3, 0.5, 0.8], [[0.8, -0.7]; 2], 0.0);
    let pitch = |angle| Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::X, angle);
    bones[LowerWaist.index()].output_orientation = pitch(0.4);
    bones[Hip.index()].rotation = pitch(-0.2);
    for torso_percent in [100, 112] {
        let mut p = GameProportions {
            torso_percent,
            ..Default::default()
        };
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
        let hip = pose.points[0];
        p.hip_anchor = HipOutputAnchor::Pelvis;
        let pelvis = pose.output_reference(&bones, 0, p);
        assert_eq!(pelvis.tail, hip.head);
        assert_eq!(pelvis.rotation, hip.rotation);
        assert_eq!(pelvis.output_orientation, hip.output_orientation);
        p.hip_anchor = HipOutputAnchor::Waist;
        assert_eq!(game_pose(&bones, [None; 2], [FREE; 2], p), pose);
        let waist = pose.output_reference(&bones, 0, p);
        let half_span = pitch(0.8)
            .rotate_vector(Vector::Y)
            .scale(0.03 * f32::from(torso_percent) / 100.0);
        near(waist.tail.distance(hip.head + half_span), 0.0);
        let mut previous = hip.tail;
        for percent in 0..=100 {
            p.hip_anchor = HipOutputAnchor::from_percent(percent).unwrap();
            let reference = pose.output_reference(&bones, 0, p);
            let above = f32::from(percent.saturating_sub(50)) / 50.0;
            let below = f32::from(50_u8.saturating_sub(percent)) / 50.0;
            let target = hip.head + (hip.tail - hip.head).scale(below) + half_span.scale(above);
            near(reference.tail.distance(target), 0.0);
            assert!(reference.tail.distance(previous) < 0.0012);
            previous = reference.tail;
            near(
                reference
                    .rotation
                    .rotate_vector(Vector::Z)
                    .distance(pitch(-0.2 + 0.5 * above).rotate_vector(Vector::Z)),
                0.0,
            );
        }
        for (rotation, angle) in [
            (waist.rotation, 0.3),
            (waist.geometric_orientation, 0.4),
            (waist.output_orientation, 0.2),
        ] {
            near(
                rotation
                    .rotate_vector(Vector::Y)
                    .distance(pitch(angle).rotate_vector(Vector::Y)),
                0.0,
            );
        }
    }
    bones[LowerWaist.index()] = BoneState::DEFAULT;
    let p = GameProportions {
        hip_anchor: HipOutputAnchor::Waist,
        ..Default::default()
    };
    let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
    let waist = pose.output_reference(&bones, 0, p);
    assert_eq!(waist.tail, bones[Hip.index()].head);
    assert_eq!(waist.rotation, bones[Hip.index()].rotation);
}

#[test]
fn chest_position_and_rotation_are_independent_on_physical_and_game_spines() {
    let bones = rig([0.0, FRAC_PI_2, 0.4, 0.2], [[0.8, -0.7]; 2], 0.0);
    let binding = BindingOffset {
        up: Metres(0.03),
        forward: Metres(0.15),
    };
    for torso_percent in [100, 112] {
        let mut p = GameProportions {
            torso_percent,
            ..Default::default()
        };
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
        let upper = pose.points[5].tail;
        let span = Vector::new(0.0, 0.0, -0.12 * f32::from(torso_percent) / 100.0);
        for (anchor, fraction) in [
            (ChestOutputAnchor::Upper, 0.0),
            (ChestOutputAnchor::Center, 0.5),
            (ChestOutputAnchor::Lower, 1.0),
        ] {
            p.chest_anchor = anchor;
            let target = upper + span.scale(fraction);
            for weight in [0, 25, 50, 100] {
                p.chest_rotation_percent = weight;
                assert_eq!(game_pose(&bones, [None; 2], [FREE; 2], p), pose);
                let chest = pose.output_reference(&bones, 5, p);
                near(chest.tail.distance(target), 0.0);
                let (sin, cos) = (FRAC_PI_2 * f32::from(weight) / 100.0).sin_cos();
                let offset = Vector::new(0.0, 0.03 * cos + 0.15 * sin, 0.03 * sin - 0.15 * cos);
                near(binding.position(&chest).distance(target + offset), 0.0);
                for rotation in [chest.geometric_orientation, chest.output_orientation] {
                    near(
                        rotation
                            .rotate_vector(Vector::Y)
                            .distance(Vector::new(0.0, cos, sin)),
                        0.0,
                    );
                }
            }
        }
    }
}

#[test]
fn chest_rotation_follows_the_solved_lower_segment_and_ignores_missing_input() {
    let mut bones = rig([0.2, 0.7, 0.3, 0.2], [[0.8, -0.7]; 2], 0.0);
    let p = GameProportions {
        chest_anchor: ChestOutputAnchor::Lower,
        chest_rotation_percent: 100,
        ..Default::default()
    };
    let mut pose = game_pose(&bones, [None; 2], [FREE; 2], p);
    let mut spine = [pose.points[5].tail; 6];
    spine[2] = spine[1] + Vector::Y.scale(-0.12);
    pose.spine = Some(spine);
    let chest = pose.output_reference(&bones, 5, p);
    assert_eq!(chest.tail, spine[2]);
    near(
        chest.rotation.rotate_vector(Vector::Y).distance(Vector::Y),
        0.0,
    );

    bones[LowerChest.index()] = BoneState::DEFAULT;
    for torso_percent in [100, 112] {
        let p = GameProportions { torso_percent, ..p };
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
        assert_eq!(pose.output_reference(&bones, 5, p), pose.points[5]);
    }
}

#[test]
fn tracker_ankle_offsets_translate_both_foot_endpoints_in_each_foot_frame() {
    let mut bones = rig([0.0; 4], [[0.8, -0.7]; 2], -0.02);
    for (foot, pitch) in [(LeftFoot, FRAC_PI_2), (RightFoot, -FRAC_PI_2)] {
        bones[foot.index()].rotation = Rotation::from_axis_angle(Vector::X, pitch);
    }
    for leg_percent in [100, 110] {
        let base = length(leg_percent);
        let pose = game_pose(&bones, [None; 2], [PLANTED; 2], base);
        let mut p = GameProportions {
            ankle_height: Metres(0.03),
            ankle_shift: Metres(0.04),
            ankle_mode: AnkleOffsetMode::Tracker,
            ..base
        };
        let tracker = game_pose(&bones, [None; 2], [PLANTED; 2], p);
        assert_eq!(tracker, pose);
        for (slot, sign) in [(1, 1.0), (2, -1.0)] {
            let foot = tracker.output_reference(&bones, slot, p);
            let delta = Vector::new(0.0, 0.04 * sign, 0.03 * sign);
            near(foot.head.distance(pose.points[slot].head + delta), 0.0);
            near(foot.tail.distance(pose.points[slot].tail + delta), 0.0);
            assert_eq!(foot.rotation, pose.points[slot].rotation);
        }
        p.ankle_mode = AnkleOffsetMode::Skeleton;
        let skeleton = game_pose(&bones, [None; 2], [PLANTED; 2], p);
        for slot in [1, 2] {
            let foot = skeleton.output_reference(&bones, slot, p);
            assert_eq!(foot, skeleton.points[slot]);
            assert!(foot.head.distance(pose.points[slot].head) > 0.01);
        }
    }
}

#[test]
fn standing_preserves_height_signed_shin_shift_and_foot_output() {
    for shift in [-0.06, 0.0, 0.05] {
        let bones = rig([0.0; 4], [[0.0; 2]; 2], shift);
        for percent in [75, 90, 110, 125] {
            let p = GameProportions {
                knee_shift: Metres(0.03),
                ..length(percent)
            };
            let pose = game_pose(&bones, [None; 2], [PLANTED; 2], p);
            let half = f32::from(percent) * 0.004;
            near(pose.points[0].tail.0[1], 0.07 + half * 2.0);
            near(pose.points[0].head.distance(pose.points[0].tail), 0.05);
            for (i, foot) in [LeftFoot, RightFoot].into_iter().enumerate() {
                let [root, knee, ankle] = pose.limbs[i + 2].unwrap().unwrap();
                near(root.distance(knee), half - 0.03);
                near(knee.0[2], 0.0);
                near(knee.0[1] - ankle.0[1], half + 0.03);
                near(ankle.0[2], -shift);
                near(ankle.distance(pose.points[1 + i].head), 0.0);
                near(
                    pose.points[1 + i].tail.distance(bones[foot.index()].tail),
                    0.0,
                );
                assert_eq!(
                    pose.points[1 + i].output_orientation,
                    bones[foot.index()].output_orientation
                );
            }
        }
    }
}

#[test]
fn torso_edits_keep_the_raised_ankle_target_when_knee_height_is_set() {
    let bones = rig([0.0; 4], [[FRAC_PI_2, 0.0], [0.0; 2]], -0.02);
    let mut p = GameProportions {
        knee_shift: Metres(0.04),
        ..Default::default()
    };
    let original = game_pose(&bones, [None; 2], [FREE, PLANTED], p);
    p.chest_shift = Metres(0.001);
    let adjusted = game_pose(&bones, [None; 2], [FREE, PLANTED], p);
    near(
        adjusted.points[1].tail.distance(original.points[1].tail),
        0.0,
    );
    assert!(adjusted.points[3].tail.distance(original.points[3].tail) < 0.001);
    p.leg_percent = 105;
    let scaled = game_pose(&bones, [None; 2], [FREE, PLANTED], p);
    let [root, knee, ankle] = scaled.limbs[2].unwrap().unwrap();
    near(root.distance(knee), 0.38);
    near((ankle - root).distance(Vector::new(0.0, -0.46, -0.36)), 0.0);
}

fn butterfly(gap: f32) -> [BoneState; BONE_COUNT] {
    let mut bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let inward = 0.37 - gap * 0.5;
    let forward = (0.37 * 0.37 + 0.15 * 0.15 - inward * inward).sqrt();
    for (side, [upper, lower]) in LEGS.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let socket = bones[upper.index()].head;
        let knee = socket + Vector::new(sign * 0.34, 0.0, -0.21);
        let ankle = knee + Vector::new(-sign * inward, 0.0, -forward);
        for (bone, head, tail) in [(upper, socket, knee), (lower, knee, ankle)] {
            let rot = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), tail - head);
            bones[bone.index()] = BoneState::new(head, tail, rot);
        }
        let roll = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Z, -sign * FRAC_PI_2);
        let ball = ankle + roll.rotate_vector(Vector::new(0.0, -0.07, -0.14));
        bones[[LeftFoot, RightFoot][side].index()] = bone_from_endpoints(ankle, ball, roll);
    }
    bones
}

#[test]
fn free_opposing_soles_keep_the_measured_gap_without_snapping_together() {
    for gap in [0.0, 0.01] {
        let bones = butterfly(gap);
        for (leg_percent, hip_percent) in [(106, 93), (94, 107)] {
            let p = GameProportions {
                hip_percent,
                ..length(leg_percent)
            };
            let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
            let left = pose.points[1];
            let right = pose.points[2];
            near((right.tail - left.tail).dot(Vector::X), gap);
            near(right.tail.distance(left.tail), gap);
            near((right.head - left.head).dot(Vector::X), gap + 0.14);
            for side in 0..2 {
                let [root, _, ankle] = pose.limbs[2 + side].unwrap().unwrap();
                near(ankle.distance(pose.points[1 + side].head), 0.0);
                near(root.0[0].abs(), 0.10 * f32::from(hip_percent) / 100.0);
            }
        }
    }
}

#[test]
fn separated_soles_and_parallel_feet_follow_leg_and_hip_scaling() {
    let p = GameProportions {
        hip_percent: 93,
        ..length(106)
    };
    let wide = game_pose(&butterfly(0.18), [None; 2], [FREE; 2], p);
    let gap = (wide.points[2].tail - wide.points[1].tail).dot(Vector::X);
    near(gap, 0.20 * 0.93 + (0.32 - 0.20) * 1.06 - 0.14);

    let mut parallel = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    for (side, [upper, lower]) in LEGS.into_iter().enumerate() {
        let delta = Vector::X.scale(if side == 0 { 0.095 } else { -0.095 });
        for bone in [upper, lower, [LeftFoot, RightFoot][side]] {
            let state = &mut parallel[bone.index()];
            state.head = state.head + delta;
            state.tail = state.tail + delta;
        }
    }
    let pose = game_pose(
        &parallel,
        [None; 2],
        [FREE; 2],
        GameProportions {
            hip_percent: 107,
            ..p
        },
    );
    near(
        pose.points[1].tail.distance(pose.points[2].tail),
        0.01 * 1.07,
    );
}

#[test]
fn knee_height_keeps_opposing_soles_paired_while_shifting_knees_and_ankles() {
    let bones = butterfly(0.0);
    let p = GameProportions {
        hip_percent: 93,
        chest_shift: Metres(0.039),
        ..length(106)
    };
    let base = game_pose(&bones, [None; 2], [FREE; 2], p);
    for shift in [-0.015, 0.015] {
        let shifted = game_pose(
            &bones,
            [None; 2],
            [FREE; 2],
            GameProportions {
                knee_shift: Metres(shift),
                ..p
            },
        );
        // Soles pressed together in butterfly pose must preserve their exact 0 mm gap.
        near(shifted.points[1].tail.distance(shifted.points[2].tail), 0.0);
        for side in 0..2 {
            let knee = shifted.points[3 + side].tail;
            assert!(knee.distance(base.points[3 + side].tail) > 0.005);
            let [_, _, ankle] = shifted.limbs[2 + side].unwrap().unwrap();
            near(ankle.distance(shifted.points[1 + side].head), 0.0);
        }
    }
}

#[test]
fn a_knee_shift_cannot_invert_a_short_segment() {
    let mut bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let thigh = &mut bones[LeftUpperLeg.index()];
    *thigh = segment(thigh.head, 0.04, 0.0, 0.0);
    let p = GameProportions {
        knee_shift: Metres(0.05),
        ..length(90)
    };
    let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
    assert_eq!(pose.points, GAME_OFFSET_BONES.map(|b| bones[b.index()]));
    assert_eq!(pose.limbs[2], Err(ArmReachError::Ambiguous));
}

#[test]
fn leaning_rebuilds_each_torso_span_and_transfers_chest_length_after_scaling() {
    let bones = rig([0.9, 0.6, 0.25, -0.1], [[0.0; 2]; 2], 0.0);
    let p = GameProportions {
        chest_shift: Metres(0.04),
        ..length(110)
    };
    let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
    let spine = pose.spine.unwrap();
    assert_eq!(spine[0], bones[UpperChest.index()].head);
    for (i, (bone, expected)) in [UpperChest, LowerChest, UpperWaist, LowerWaist]
        .into_iter()
        .zip([0.292 * 0.6, 0.292 * 0.4, 0.128 * 0.7, 0.128 * 0.3])
        .enumerate()
    {
        let actual = spine[i + 1] - spine[i];
        near(actual.length(), expected);
        near(
            actual
                .normalize_or_zero()
                .dot(bones[bone.index()].rotation.rotate_vector(Vector::Y)),
            -1.0,
        );
    }
    assert_eq!(pose.points[5].tail, spine[1]);
    assert_eq!(pose.points[0].tail, spine[5]);
}

#[test]
fn deep_squat_keeps_both_supports_and_transports_twist_with_the_knee() {
    let mut bones = rig([0.0; 4], [[1.45, -1.05]; 2], 0.0);
    let upper = &mut bones[LeftUpperLeg.index()];
    let twist = Rotation::from_axis_angle(Vector::Y, 0.45);
    upper.rotation = upper.rotation * twist;
    upper.output_orientation = upper.output_orientation * twist;
    let pose = game_pose(&bones, [None; 2], [PLANTED; 2], length(110));
    for (i, foot) in [LeftFoot, RightFoot].into_iter().enumerate() {
        let [hip, knee, ankle] = pose.limbs[2 + i].unwrap().unwrap();
        near(ankle.distance(bones[foot.index()].head), 0.0);
        near(hip.distance(knee), 0.44);
        near(knee.distance(ankle), 0.44);
        assert!(knee.0[2] < hip.0[2] - 0.3);
    }
    let thigh = pose.points[3];
    near(
        (thigh.geometric_orientation * twist).angle_between(thigh.output_orientation),
        0.0,
    );
    near(thigh.rotation.angle_between(thigh.output_orientation), 0.0);
}

#[test]
fn raised_leg_and_lying_follow_their_own_rotations_without_ground_pinning() {
    for (angle, load) in [(0.0, PLANTED), (FRAC_PI_2, FREE)] {
        let bones = rig([angle; 4], [[FRAC_PI_2, 0.0], [angle; 2]], -0.03);
        let pose = game_pose(&bones, [None; 2], [FREE, load], length(110));
        let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
        near((knee - hip).distance(Vector::new(0.0, 0.0, -0.44)), 0.0);
        near((ankle - knee).distance(Vector::new(0.0, -0.44, 0.03)), 0.0);
        near(
            (pose.points[0].tail - bones[Hip.index()].tail).0[2],
            0.08 * angle.sin(),
        );
        near(
            (pose.points[1].tail - ankle).distance(Vector::new(0.0, -0.07, -0.12)),
            0.0,
        );
    }
}

#[test]
fn seated_extension_uses_torso_travel_without_inventing_a_bend() {
    for noise in [-0.0001, 0.0, 0.0001] {
        let bones = rig([0.0; 4], [[FRAC_PI_2 + noise, FRAC_PI_2 - noise]; 2], 0.0);
        let pose = game_pose(&bones, [None; 2], [PLANTED; 2], length(98));
        let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
        assert!(pose.points[0].tail.0[2] < -0.012);
        assert!(ankle.distance(bones[LeftFoot.index()].head) < 0.00051);
        assert!(knee.distance(hip.lerp(ankle, 0.5)) < 0.0002);
        near(hip.distance(knee), 0.392);
    }
}

#[test]
fn kneeling_holds_the_loaded_knee_while_the_free_shin_follows() {
    let bones = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], 0.0);
    let kneel = GameSupport {
        knee: 1.0,
        foot: 0.0,
    };
    let split = GameProportions {
        knee_shift: Metres(0.03),
        ..Default::default()
    };
    let shifted = game_pose(&bones, [None; 2], [kneel; 2], split);
    assert!(
        shifted.points[3]
            .tail
            .distance(bones[LeftUpperLeg.index()].tail)
            < 0.00051
    );
    let pose = game_pose(&bones, [None; 2], [kneel; 2], length(110));
    let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
    assert!(knee.distance(bones[LeftUpperLeg.index()].tail) < CONTACT_TOLERANCE + 1e-5);
    near(hip.distance(knee), knee.distance(ankle));
    near((ankle - knee).normalize_or_zero().dot(Vector::Z), 1.0);
    near(ankle.distance(pose.points[1].head), 0.0);
}

#[test]
fn knee_height_shifts_free_foot_pins_planted_foot_and_blends_smoothly_on_kneel() {
    for (side, shift) in [(0, 0.04), (1, -0.04)] {
        let mut legs = [[1.31, -1.48]; 2];
        legs[side] = [0.0, -FRAC_PI_2];
        let bones = rig([0.3; 4], legs, -0.043);
        let p = GameProportions {
            knee_shift: Metres(shift),
            ..Default::default()
        };
        let free = game_pose(&bones, [None; 2], [FREE; 2], p);
        let physical = bones[LEGS[side][0].index()];
        let phys_ankle = bones[LEGS[side][1].index()].tail;
        let split = free.points[3 + side].tail;
        assert!(split.distance(physical.tail) > 0.03);
        assert!(
            free.points[1 + side].head.distance(phys_ankle) > 0.05,
            "90-deg bent free leg should shift ankle by sqrt(2)*|shift|"
        );
        assert!(free.limbs[3 - side].unwrap().is_some());
        for foot in [0.0, 1.0] {
            let mut prev_joint = None::<Position>;
            let mut prev_ankle = None::<Position>;
            for step in 0..=100 {
                let knee = step as f32 / 100.0;
                let mut support = [PLANTED; 2];
                support[side] = GameSupport { knee, foot };
                let pose = game_pose(&bones, [None; 2], support, p);
                let [hip, joint, ankle] = pose.limbs[2 + side].unwrap().unwrap();
                near(hip.distance(physical.head), 0.0);
                near(joint.distance(pose.points[3 + side].tail), 0.0);
                near(ankle.distance(pose.points[1 + side].head), 0.0);
                if foot == 1.0 {
                    if knee == 0.0 || knee == 1.0 {
                        near(ankle.distance(phys_ankle), 0.0);
                    } else {
                        assert!(ankle.distance(phys_ankle) < CONTACT_TOLERANCE);
                    }
                }
                if knee == 1.0 {
                    near(joint.distance(physical.tail), 0.0);
                    near(ankle.distance(phys_ankle), 0.0);
                }
                if let (Some(pj), Some(pa)) = (prev_joint, prev_ankle) {
                    assert!(joint.distance(pj) < 0.002, "knee step {step} foot={foot}");
                    assert!(ankle.distance(pa) < 0.002, "ankle step {step} foot={foot}");
                }
                prev_joint = Some(joint);
                prev_ankle = Some(ankle);
            }
        }
    }

    // Standing straight with non-zero foot_shift (-0.9 cm) and isolated knee_shift must
    // shift the knee cleanly without Ambiguous dropout while pinning feet on the floor.
    let straight = rig([0.0; 4], [[0.0; 2]; 2], -0.009);
    let pose = game_pose(
        &straight,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            knee_shift: Metres(-0.05),
            ..Default::default()
        },
    );
    for side in 0..2 {
        let [hip, knee, ankle] = pose.limbs[2 + side].unwrap().unwrap();
        near(hip.distance(knee), 0.45);
        near(ankle.distance(straight[LEGS[side][1].index()].tail), 0.0);
        near(knee.0[1], straight[LEGS[side][0].index()].tail.0[1] - 0.05);
    }

    // Kneeling with both torso_percent and knee_shift must not collapse torso scaling.
    let kneel_rig = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], -0.02);
    let kneel = GameSupport {
        knee: 1.0,
        foot: 0.0,
    };
    let kneeling = game_pose(
        &kneel_rig,
        [None; 2],
        [kneel; 2],
        GameProportions {
            torso_percent: 90,
            knee_shift: Metres(-0.05),
            ..Default::default()
        },
    );
    let expected_pelvis_lift = 0.55 * 0.10;
    near(
        kneeling.points[0].tail.0[1] - kneel_rig[Hip.index()].tail.0[1],
        expected_pelvis_lift,
    );

    // Near-straight standing leg with slight lateral roll noise stays anchored near the sagittal
    // plane when game leg scaling / knee_shift is active, avoiding sideways knee jitter.
    let mut prev_knee = None::<Position>;
    for step in -10..=10 {
        let roll = step as f32 * 0.002;
        let mut bones = rig([0.0; 4], [[0.02, -0.02]; 2], -0.009);
        let swing = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, roll);
        let upper = &mut bones[LeftUpperLeg.index()];
        let knee = upper.head + swing.rotate_vector(upper.tail - upper.head);
        *upper = redirected(*upper, upper.head, knee);
        let lower = &mut bones[LeftLowerLeg.index()];
        *lower = redirected(*lower, knee, lower.tail);
        let pose = game_pose(
            &bones,
            [None; 2],
            [PLANTED; 2],
            GameProportions {
                leg_percent: 105,
                knee_shift: Metres(-0.02),
                ..Default::default()
            },
        );
        let [_, game_knee, _] = pose.limbs[2].unwrap().unwrap();
        if let Some(prev) = prev_knee {
            assert!(
                game_knee.distance(prev) < 0.003,
                "near-straight game knee jumped {:.4} m at roll step {step}",
                game_knee.distance(prev)
            );
        }
        prev_knee = Some(game_knee);
    }
}

#[test]
fn short_thigh_falls_back_without_canceling_the_other_knee_split() {
    let mut bones = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], 0.02);
    let thigh = segment(bones[LeftUpperLeg.index()].head, 0.03, 0.0, 0.0);
    let shin = segment(thigh.tail, 0.4, 0.02, -FRAC_PI_2);
    bones[LeftUpperLeg.index()] = thigh;
    bones[LeftLowerLeg.index()] = shin;
    bones[LeftFoot.index()] = segment(shin.tail, 0.07, 0.12, 0.0);
    let p = GameProportions {
        knee_shift: Metres(0.04),
        ..Default::default()
    };
    let right = game_pose(&bones, [None; 2], [FREE; 2], p).points[4];
    assert_ne!(right.tail, bones[RightUpperLeg.index()].tail);
    for knee in [0.0, 0.5, 1.0] {
        let support = [GameSupport { knee, foot: 1.0 }, FREE];
        let pose = game_pose(&bones, [None; 2], support, p);
        assert_eq!(pose.limbs[2], Err(ArmReachError::Ambiguous));
        assert_eq!(pose.points[3], thigh);
        assert_eq!(pose.points[4], right);
    }
}

#[test]
fn unloading_the_foot_in_a_deep_kneel_only_releases_the_shin() {
    let bones = rig([0.0; 4], [[1.1, -1.68]; 2], -0.043);
    let p = GameProportions {
        hip_percent: 91,
        chest_shift: Metres(0.06),
        knee_shift: Metres(-0.005),
        ..length(102)
    };
    let pose_at = |foot| game_pose(&bones, [None; 2], [GameSupport { knee: 1.0, foot }; 2], p);
    let planted = pose_at(1.0);
    let physical = bones[LeftLowerLeg.index()];
    for percent in (0..=100).rev() {
        let foot = percent as f32 / 100.0;
        let pose = pose_at(foot);
        let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
        assert!(knee.distance(physical.head) < 0.00051);
        // At ~159° fold, knee_shift is attenuated by fold_weight so only the +2% leg scale remains.
        assert!((hip.distance(knee) - 0.408).abs() < 0.00051);
        let released = 0.008 * (1.0 - foot);
        let expected = physical.tail + physical.rotation.rotate_vector(Vector::Y).scale(-released);
        assert!(ankle.distance(expected) < 0.00051, "foot {foot}");
        for i in [0, 5] {
            assert!(pose.points[i].tail.distance(planted.points[i].tail) < 0.00051);
        }
    }
}

#[test]
fn transferring_weight_interpolates_the_supported_ankle_not_the_foot_tip() {
    let bones = rig([0.4; 4], [[1.1, -0.6], [0.5, -0.4]], -0.04);
    let free = game_pose(&bones, [None; 2], [FREE; 2], length(105));
    let ankle = bones[LeftLowerLeg.index()].tail;
    assert!(free.points[1].head.distance(ankle) > 0.01);
    for foot in [0.25, 0.5, 0.75, 1.0] {
        let load = GameSupport { foot, knee: 0.0 };
        let pose = game_pose(&bones, [None; 2], [load, FREE], length(105));
        let expected = free.points[1].head.lerp(ankle, foot);
        near(pose.points[1].head.distance(expected), 0.0);
        near(pose.points[2].head.distance(free.points[2].head), 0.0);
    }
}

#[test]
fn loading_one_foot_keeps_the_torso_and_opposite_leg_continuous() {
    let p = GameProportions {
        hip_percent: 91,
        chest_shift: Metres(0.06),
        knee_shift: Metres(-0.005),
        ..length(102)
    };
    for (lean, leg, knee, other) in [
        (0.6, [0.0, -0.05], 0.0, PLANTED),
        (0.0, [0.9, -1.48], 1.0, FREE),
    ] {
        let bones = rig([lean, lean, 0.0, 0.0], [leg; 2], -0.043);
        let mut previous = None::<GamePose>;
        for frame in 0..=100 {
            let load = GameSupport {
                foot: frame as f32 / 100.0,
                knee,
            };
            let pose = game_pose(&bones, [None; 2], [load, other], p);
            if let Some(last) = previous {
                for i in [0, 2, 4, 5] {
                    let motion = pose.points[i].tail.distance(last.points[i].tail);
                    assert!(motion < 0.001, "frame {frame}, point {i}: {motion}");
                }
            }
            if other == PLANTED {
                assert!(
                    pose.points[2].head.distance(bones[RightFoot.index()].head)
                        < CONTACT_TOLERANCE + 1e-5
                );
            } else {
                assert!(
                    pose.points[3]
                        .tail
                        .distance(bones[LeftUpperLeg.index()].tail)
                        < CONTACT_TOLERANCE + 1e-5
                );
            }
            previous = Some(pose);
        }
    }
}

#[test]
fn extending_into_contact_keeps_the_knee_continuous_and_the_ankle_on_target() {
    let bones = rig([1.0, 1.0, 0.0, 0.0], [[0.0, -0.05]; 2], -0.043);
    let p = GameProportions {
        hip_percent: 91,
        chest_shift: Metres(0.06),
        knee_shift: Metres(-0.005),
        ..length(102)
    };
    let free = game_pose(&bones, [None; 2], [FREE; 2], p).points[1].head;
    let target = bones[LeftFoot.index()].head;
    let mut previous = None::<Position>;
    for frame in 0..=100 {
        let foot = frame as f32 / 100.0;
        let load = GameSupport { foot, knee: 0.0 };
        let pose = game_pose(&bones, [None; 2], [load, FREE], p);
        let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
        if let Some(last) = previous {
            assert!(knee.distance(last) < 0.003, "frame {frame}");
        }
        if frame <= 9 {
            near(ankle.distance(free.lerp(target, foot)), 0.0);
            assert!((hip.distance(knee) - 0.413).abs() < 0.0003);
            assert!((knee.distance(ankle) - 0.403_f32.hypot(0.043)).abs() < 0.0003);
        }
        if frame == 100 {
            assert!(ankle.distance(target) < CONTACT_TOLERANCE + 1e-5);
        }
        previous = Some(knee);
    }
}

#[test]
fn opposing_extended_legs_reduce_together_as_contact_builds() {
    let bones = rig([0.0; 4], [[FRAC_PI_2; 2], [-FRAC_PI_2; 2]], 0.0);
    let mut previous = None::<Position>;
    for frame in 0..=100 {
        let load = GameSupport {
            foot: frame as f32 / 100.0,
            knee: 0.0,
        };
        let pose = game_pose(&bones, [None; 2], [load; 2], length(90));
        let pelvis = pose.points[0].tail;
        if let Some(last) = previous {
            assert!(pelvis.distance(last) < 0.005);
        } else {
            near(pelvis.0[1], 0.79);
        }
        previous = Some(pelvis);
        for (i, foot) in [LeftFoot, RightFoot].into_iter().enumerate() {
            let [hip, knee, ankle] = pose.limbs[2 + i].unwrap().unwrap();
            near(hip.distance(pelvis), 0.1);
            near(hip.distance(knee), knee.distance(ankle));
            near(ankle.distance(pose.points[1 + i].head), 0.0);
            if frame == 100 {
                assert!(ankle.distance(bones[foot.index()].head) < CONTACT_TOLERANCE + 1e-5);
                assert!(pelvis.distance(bones[Hip.index()].tail) < CONTACT_TOLERANCE + 1e-5);
            }
        }
    }
}

fn rotate_rig(bones: &mut [BoneState; BONE_COUNT], rotation: Rotation<WorldSpace, WorldSpace>) {
    for bone in bones {
        bone.head = rotation.rotate_point(bone.head);
        bone.tail = rotation.rotate_point(bone.tail);
        bone.rotation = rotation * bone.rotation;
        bone.geometric_orientation = rotation * bone.geometric_orientation;
        bone.output_orientation = rotation * bone.output_orientation;
    }
}

#[test]
fn widths_follow_local_lateral_axes_and_leave_the_tracked_wrist_fixed() {
    let mut bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    rotate_rig(&mut bones, Rotation::from_axis_angle(Vector::Y, FRAC_PI_2));
    let wrist = bones[LeftLowerArm.index()].tail + Vector::Y.scale(0.03);
    let p = GameProportions {
        hip_percent: 80,
        shoulder_percent: 120,
        arm_percent: 110,
        elbow_shift: Metres(0.02),
        ..Default::default()
    };
    let pose = game_pose(&bones, [Some(wrist), None], [FREE; 2], p);
    let [shoulder, elbow, target] = pose.limbs[0].unwrap().unwrap();
    assert_eq!(target, wrist);
    near(shoulder.0[2], 0.24);
    near(shoulder.0[1], 1.37);
    near(shoulder.distance(elbow), 0.31);
    near(elbow.distance(target), 0.295);
    near(pose.points[3].head.0[2], 0.08);
    near(pose.points[4].head.0[2], -0.08);
    assert_eq!(pose.points[7], bones[RightUpperArm.index()]);
}

#[test]
fn wide_leg_scale_and_hip_width_preserve_displacement_in_natural_standing() {
    // Realistic standing stances with slight torso tilt or wide stance produce 1.5-5 mm
    // geometric reach mismatches; a realistic contact tolerance preserves >90% of the
    // intended hip/knee displacement instead of collapsing back toward the physical pose.
    let stance_rig = |torso_pitch: [f32; 4], leg_roll: f32, socket_x: f32| {
        let mut bones = rig(torso_pitch, [[0.0; 2]; 2], -0.02);
        let hip = bones[Hip.index()];
        for (side, [upper, lower, foot]) in [
            [LeftUpperLeg, LeftLowerLeg, LeftFoot],
            [RightUpperLeg, RightLowerLeg, RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let roll =
                Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Z, -sign * leg_roll);
            let socket = hip.tail + Vector::X.scale(sign * socket_x);
            let thigh_span = roll.rotate_vector(Vector::new(0.0, -0.40, 0.0));
            let thigh_align = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), thigh_span);
            let thigh =
                BoneState::new(socket, socket + thigh_span, thigh_align).with_rotation(roll);
            let shin_span = roll.rotate_vector(Vector::new(0.0, -0.40, 0.02));
            let shin_align = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), shin_span);
            let shin =
                BoneState::new(thigh.tail, thigh.tail + shin_span, shin_align).with_rotation(roll);
            bones[upper.index()] = thigh;
            bones[lower.index()] = shin;
            bones[foot.index()] = segment(shin.tail, 0.07, 0.12, 0.0);
        }
        bones
    };

    let cases = [
        // Upright with shoulder-width stance + narrower avatar hips (~1.6 mm mismatch).
        (
            stance_rig([0.0; 4], 0.15, 0.15),
            GameProportions {
                leg_percent: 120,
                hip_percent: 85,
                ..Default::default()
            },
        ),
        // Slight upper-back slouch + chest shift + long legs and narrow hips (~4 mm mismatch).
        (
            stance_rig([0.30, 0.30, 0.0, 0.0], 0.12, 0.115),
            GameProportions {
                leg_percent: 120,
                hip_percent: 85,
                chest_shift: Metres(0.03),
                ..Default::default()
            },
        ),
        // Slight forward torso pitch + shorter avatar legs and wider hips (~4 mm mismatch).
        (
            stance_rig([0.22; 4], -0.05, 0.115),
            GameProportions {
                leg_percent: 80,
                hip_percent: 115,
                ..Default::default()
            },
        ),
    ];

    for (bones, p) in cases {
        let physical_pelvis = bones[Hip.index()].tail;
        let physical_left_knee = bones[LeftUpperLeg.index()].tail;
        let physical_left_hip = bones[LeftUpperLeg.index()].head;
        let free = game_pose(&bones, [None; 2], [FREE; 2], p);
        let planted = game_pose(&bones, [None; 2], [PLANTED; 2], p);

        let free_pelvis_dy = (free.points[0].tail.0[1] - physical_pelvis.0[1]).abs();
        let planted_pelvis_dy = (planted.points[0].tail.0[1] - physical_pelvis.0[1]).abs();
        assert!(
            free_pelvis_dy > 0.14,
            "expected large intended hip shift for leg={}%, got {free_pelvis_dy}",
            p.leg_percent
        );
        assert!(
            planted_pelvis_dy > 0.75 * free_pelvis_dy,
            "leg={}% hip={}% collapsed hip shift: {planted_pelvis_dy} vs {free_pelvis_dy}",
            p.leg_percent,
            p.hip_percent
        );

        let free_knee_dy = (free.points[3].tail.0[1] - physical_left_knee.0[1]).abs();
        let planted_knee_dy = (planted.points[3].tail.0[1] - physical_left_knee.0[1]).abs();
        assert!(
            planted_knee_dy > 0.75 * free_knee_dy,
            "leg={}% hip={}% collapsed knee shift: {planted_knee_dy} vs {free_knee_dy}",
            p.leg_percent,
            p.hip_percent
        );

        let free_hip_dx = (free.points[3].head.0[0] - physical_left_hip.0[0]).abs();
        let planted_hip_dx = (planted.points[3].head.0[0] - physical_left_hip.0[0]).abs();
        assert!(
            planted_hip_dx > 0.75 * free_hip_dx,
            "leg={}% hip={}% collapsed hip width: {planted_hip_dx} vs {free_hip_dx}",
            p.leg_percent,
            p.hip_percent
        );

        for (i, foot) in [LeftFoot, RightFoot].into_iter().enumerate() {
            assert!(
                planted.points[1 + i]
                    .head
                    .distance(bones[foot.index()].head)
                    < CONTACT_TOLERANCE + 1e-5
            );
        }
    }
}

#[test]
fn wide_leg_scale_keeps_torso_segments_non_inverted_and_falls_back_when_torso_collapses() {
    let bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    for percent in [GameOffsets::MIN_LEG_PERCENT, GameOffsets::MAX_LEG_PERCENT] {
        let pose = game_pose(&bones, [None; 2], [PLANTED; 2], length(percent));
        let spine = pose.spine.unwrap();
        for i in 0..4 {
            assert!(
                (spine[i + 1] - spine[i]).0[1] < 0.0,
                "torso span {i} inverted at leg={percent}%"
            );
        }
    }

    // Short torso with max leg scaling and chest shift drives waist_ratio <= 0 and must fall back.
    let mut short_torso = bones;
    let neck = Position::new(0.0, 1.42, 0.0);
    let mut root = neck;
    for (bone, len) in [
        (UpperChest, 0.12),
        (LowerChest, 0.08),
        (UpperWaist, 0.06),
        (LowerWaist, 0.04),
    ] {
        let part = segment(root, len, 0.0, 0.0);
        short_torso[bone.index()] = part;
        root = part.tail;
    }
    let p = GameProportions {
        leg_percent: GameOffsets::MAX_LEG_PERCENT,
        chest_shift: Metres(0.10),
        ..Default::default()
    };
    let collapsed = game_pose(&short_torso, [None; 2], [PLANTED; 2], p);
    assert_eq!(collapsed.spine, None);
    assert_eq!(collapsed.limbs[2], Err(ArmReachError::Ambiguous));
    assert_eq!(collapsed.limbs[3], Err(ArmReachError::Ambiguous));
    assert_eq!(
        collapsed.points,
        GAME_OFFSET_BONES.map(|b| short_torso[b.index()])
    );
}

#[test]
fn hugging_knees_keeps_legs_uncrossed_across_leg_scales_and_knee_shifts() {
    let mut bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let hip = bones[Hip.index()];
    let dir_bone = |head: Position, dir: [f32; 3], len: f32| {
        let unit = Vector::new(dir[0], dir[1], dir[2]).normalize_or_zero();
        let rot =
            Rotation::<BoneSpace, WorldSpace>::from_two_vectors(Vector::new(0.0, -1.0, 0.0), unit);
        BoneState::new(head, head + unit.scale(len), rot)
    };
    for (side, [upper, lower, foot]) in [
        [LeftUpperLeg, LeftLowerLeg, LeftFoot],
        [RightUpperLeg, RightLowerLeg, RightFoot],
    ]
    .into_iter()
    .enumerate()
    {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let socket = hip.tail + Vector::X.scale(sign * 0.115);
        // Slightly longer real thighs tucked tightly in a seated knee-hug with knees close together.
        let thigh = dir_bone(socket, [-sign * 0.12, 0.65, -0.75], 0.46);
        let shin = dir_bone(thigh.tail, [sign * 0.06, -0.86, 0.51], 0.40);
        bones[upper.index()] = thigh;
        bones[lower.index()] = shin;
        bones[foot.index()] = segment(shin.tail, 0.07, 0.12, 0.0);
    }
    let phys_thigh_dir =
        (bones[LeftUpperLeg.index()].tail - bones[LeftUpperLeg.index()].head).normalize_or_zero();

    for support in [[FREE; 2], [PLANTED; 2]] {
        for leg_percent in [75, 80, 90, 100, 110, 120, 125] {
            for knee_shift in [-0.05_f32, 0.0, 0.05] {
                let p = GameProportions {
                    leg_percent,
                    knee_shift: Metres(knee_shift),
                    ..Default::default()
                };
                let pose = game_pose(&bones, [None; 2], support, p);
                assert!(
                    pose.limbs[2].is_ok() && pose.limbs[3].is_ok(),
                    "support={support:?} leg={leg_percent}% shift={knee_shift}: {:?}",
                    pose.limbs
                );
                let lk = pose.points[3].tail;
                let rk = pose.points[4].tail;
                assert!(
                    rk.0[0] - lk.0[0] > 0.04,
                    "support={support:?} leg={leg_percent}% shift={knee_shift}: knees crossed lk={lk:?} rk={rk:?}"
                );
                let out_dir = (pose.points[3].tail - pose.points[3].head).normalize_or_zero();
                let delta_deg = phys_thigh_dir
                    .dot(out_dir)
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees();
                assert!(
                    delta_deg < 2.0,
                    "support={support:?} leg={leg_percent}% shift={knee_shift}: thigh flipped {delta_deg}°"
                );
            }
        }
    }
}

fn bone_from_endpoints(
    head: Position,
    tail: Position,
    rotation: Rotation<BoneSpace, WorldSpace>,
) -> BoneState {
    let aligned = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), tail - head);
    BoneState::new(head, tail, aligned).with_rotation(rotation)
}

#[test]
fn straight_leg_microsway_preserves_the_knee_with_a_signed_shin_offset() {
    for shift in [-0.05, 0.05] {
        let p = GameProportions {
            knee_shift: Metres(0.03),
            ..length(125)
        };
        for tilt in [-0.0005, 0.0, 0.0005] {
            let bones = rig([tilt; 4], [[0.0; 2]; 2], shift);
            let pose = game_pose(&bones, [None; 2], [PLANTED; 2], p);
            let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
            assert!(
                (knee.0[2] - hip.0[2]).abs() < 0.001,
                "shift={shift} tilt={tilt}"
            );
            near(hip.distance(knee), 0.47);
            near(knee.distance(ankle), 0.53_f32.hypot(shift));
            near(ankle.distance(bones[LeftFoot.index()].head), 0.0);
        }
    }
}

#[test]
fn opposing_knee_poles_do_not_flip_as_the_leg_extends() {
    let mut previous = None::<Position>;
    for step in -5..=5 {
        let pitch = 0.91_f32.acos() + step as f32 * 0.001;
        let bones = rig([0.0; 4], [[0.0, pitch]; 2], 0.0);
        let pose = game_pose(&bones, [None; 2], [PLANTED; 2], length(125));
        let [hip, knee, ankle] = pose.limbs[2].unwrap().unwrap();
        if let Some(last) = previous {
            assert!(
                knee.distance(last) < 0.002,
                "pitch={pitch} {last:?} -> {knee:?}"
            );
        }
        previous = Some(knee);
        near(hip.distance(knee), 0.50);
        near(knee.distance(ankle), 0.50);
        near(ankle.distance(bones[LeftFoot.index()].head), 0.0);
    }
}

#[test]
fn standing_knees_together_with_narrow_hips_bends_forward_without_medial_collapse() {
    for shin_shift in [-0.02_f32, 0.0] {
        let mut bones = rig([0.0; 4], [[0.0; 2]; 2], shin_shift);
        let hip = bones[Hip.index()];
        for (side, [upper, lower, foot]) in [
            [LeftUpperLeg, LeftLowerLeg, LeftFoot],
            [RightUpperLeg, RightLowerLeg, RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let socket = hip.tail + Vector::X.scale(sign * 0.115);
            // Knees together (6 cm separation) with anatomical inward femur Q-angle.
            let thigh_dx = -sign * 0.085;
            let thigh_dy = -(0.40_f32 * 0.40 - thigh_dx * thigh_dx).sqrt();
            let knee = socket + Vector::new(thigh_dx, thigh_dy, 0.0);
            let ankle = knee + Vector::new(0.0, -0.40, -shin_shift);
            let thigh_rot = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(
                Vector::Z,
                thigh_dx.atan2(-thigh_dy),
            );
            bones[upper.index()] = bone_from_endpoints(socket, knee, thigh_rot);
            bones[lower.index()] = bone_from_endpoints(knee, ankle, Rotation::IDENTITY);
            bones[foot.index()] = segment(ankle, 0.07, 0.12, 0.0);
        }

        let baseline = game_pose(&bones, [None; 2], [FREE; 2], length(125));
        for shift in [-0.001, 0.001] {
            let p = GameProportions {
                knee_shift: Metres(shift),
                ..length(125)
            };
            let shifted = game_pose(&bones, [None; 2], [FREE; 2], p);
            assert!(shifted.points[3].tail.distance(baseline.points[3].tail) < 0.002);
            near(shifted.points[3].length.0, 0.50 - shift);
        }

        for leg_percent in [100, 110] {
            let p = GameProportions {
                hip_percent: 80,
                leg_percent,
                ..Default::default()
            };
            let pose = game_pose(&bones, [None; 2], [PLANTED; 2], p);
            let [l_hip, l_knee, l_ankle] = pose.limbs[2].unwrap().unwrap();
            let [r_hip, r_knee, r_ankle] = pose.limbs[3].unwrap().unwrap();
            let game_ksep = r_knee.0[0] - l_knee.0[0];
            assert!(
                game_ksep >= 0.06,
                "shin_shift={shin_shift} leg={leg_percent}%: knees collapsed medially (sep={game_ksep}, lk={l_knee:?}, rk={r_knee:?})"
            );
            // Knees bend naturally forward (-Z), not medially inward.
            assert!(
                l_knee.0[2] < l_hip.0[2] - 0.02 && r_knee.0[2] < r_hip.0[2] - 0.02,
                "shin_shift={shin_shift} leg={leg_percent}%: expected forward knee bend, got lk={l_knee:?} rk={r_knee:?}"
            );
            // Ankles stay grounded and segment lengths stay exact.
            assert!(l_ankle.distance(bones[LeftFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
            assert!(r_ankle.distance(bones[RightFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
            let scale = f32::from(leg_percent) / 100.0;
            near(l_hip.distance(l_knee), 0.40 * scale);
            near(r_hip.distance(r_knee), 0.40 * scale);
            near(l_knee.distance(l_ankle), (0.40 * scale).hypot(shin_shift));
            near(r_knee.distance(r_ankle), (0.40 * scale).hypot(shin_shift));
        }
    }
}

#[test]
fn anti_knee_crossing_preserves_uncrossed_legs_and_leaves_physical_crossing_intact() {
    let seated_rig = |knee_x: f32, ankle_x: f32, yaw_rad: f32| {
        let mut bones = rig([0.0; 4], [[FRAC_PI_2, 0.0]; 2], 0.0);
        let hip = bones[Hip.index()];
        for (side, [upper, lower, foot]) in [
            [LeftUpperLeg, LeftLowerLeg, LeftFoot],
            [RightUpperLeg, RightLowerLeg, RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let socket = hip.tail + Vector::X.scale(sign * 0.115);
            let knee_dx = sign * knee_x - sign * 0.115;
            let knee_dz = -(0.40_f32 * 0.40 - knee_dx * knee_dx).sqrt();
            let knee = socket + Vector::new(knee_dx, 0.0, knee_dz);
            let shin_dx = sign * ankle_x - sign * knee_x;
            let shin_dy = -(0.40_f32 * 0.40 - shin_dx * shin_dx).sqrt();
            let ankle = knee + Vector::new(shin_dx, shin_dy, 0.0);
            let thigh_rot =
                Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::X, FRAC_PI_2);
            bones[upper.index()] = bone_from_endpoints(socket, knee, thigh_rot);
            bones[lower.index()] = bone_from_endpoints(knee, ankle, Rotation::IDENTITY);
            bones[foot.index()] = segment(ankle, 0.07, 0.12, 0.0);
        }
        if yaw_rad != 0.0 {
            rotate_rig(&mut bones, Rotation::from_axis_angle(Vector::Y, yaw_rad));
        }
        bones
    };

    let narrow = GameProportions {
        hip_percent: 80,
        ..Default::default()
    };

    // (1) Lifted/seated uncrossed knees stay uncrossed across world yaw and support transitions.
    for yaw_rad in [0.0, FRAC_PI_2] {
        let bones = seated_rig(0.015, 0.015, yaw_rad);
        let hip_right = bones[Hip.index()].rotation.rotate_vector(Vector::X);
        let phys_ksep =
            hip_right.dot(bones[RightUpperLeg.index()].tail - bones[LeftUpperLeg.index()].tail);
        near(phys_ksep, 0.03);

        let mut prev_left_knee = None::<Position>;
        for step in 0..=20 {
            let foot = step as f32 / 20.0;
            let support = [GameSupport { foot, knee: 0.0 }; 2];
            let pose = game_pose(&bones, [None; 2], support, narrow);
            let [l_hip, l_knee, l_ankle] = pose.limbs[2].unwrap().unwrap();
            let [r_hip, r_knee, r_ankle] = pose.limbs[3].unwrap().unwrap();
            let game_ksep = hip_right.dot(r_knee - l_knee);
            assert!(
                game_ksep >= phys_ksep - 1e-4,
                "yaw={yaw_rad} foot={foot}: game knees crossed or closed past physical ({game_ksep} < {phys_ksep})"
            );
            if let Some(last) = prev_left_knee {
                assert!(
                    l_knee.distance(last) < 0.005,
                    "yaw={yaw_rad} foot={foot}: knee jumped {} m",
                    l_knee.distance(last)
                );
            }
            prev_left_knee = Some(l_knee);
            near(l_hip.distance(l_knee), 0.40);
            near(r_hip.distance(r_knee), 0.40);
            near(l_knee.distance(l_ankle), 0.40);
            near(r_knee.distance(r_ankle), 0.40);
            if step == 20 {
                assert!(l_ankle.distance(bones[LeftFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
                assert!(r_ankle.distance(bones[RightFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
            }
        }
    }

    // (2) Planted legs with crossed ankles but uncrossed flexed knees swivel outward without
    // detaching ankles or changing segment lengths.
    let planted_bones = seated_rig(0.015, -0.04, 0.0);
    let planted_pose = game_pose(&planted_bones, [None; 2], [PLANTED; 2], narrow);
    let [l_hip, l_knee, l_ankle] = planted_pose.limbs[2].unwrap().unwrap();
    let [r_hip, r_knee, r_ankle] = planted_pose.limbs[3].unwrap().unwrap();
    assert!(
        r_knee.0[0] - l_knee.0[0] >= 0.03 - 1e-4,
        "planted swivel failed to restore knee sep: lk={l_knee:?} rk={r_knee:?}"
    );
    near(l_hip.distance(l_knee), 0.40);
    near(r_hip.distance(r_knee), 0.40);
    near(l_knee.distance(l_ankle), 0.40);
    near(r_knee.distance(r_ankle), 0.40);
    assert!(l_ankle.distance(planted_bones[LeftFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
    assert!(r_ankle.distance(planted_bones[RightFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);

    for support in [[FREE; 2], [PLANTED; 2]] {
        let mut previous = None::<Position>;
        for step in -50..=5 {
            let x = step as f32 * 0.0005;
            let bones = seated_rig(x, x, 0.0);
            let pose = game_pose(&bones, [None; 2], support, narrow);
            let [lh, lk, la] = pose.limbs[2].unwrap().unwrap();
            let [rh, rk, ra] = pose.limbs[3].unwrap().unwrap();
            near(lk.0[0], -rk.0[0]);
            if let Some(last) = previous {
                assert!(
                    lk.distance(last) < 0.002,
                    "knee jump at x={x}: {last:?} -> {lk:?}"
                );
            }
            previous = Some(lk);
            if step < 0 {
                assert!(rk.0[0] < 0.0);
            } else {
                near(rk.0[0], x);
            }
            for (hip, knee, ankle, foot) in [(lh, lk, la, LeftFoot), (rh, rk, ra, RightFoot)] {
                near(hip.distance(knee), 0.40);
                near(knee.distance(ankle), 0.40);
                if support == [PLANTED; 2] {
                    near(ankle.distance(bones[foot.index()].head), 0.0);
                }
            }
        }
    }

    // (3) Genuinely crossed physical legs (phys_ksep < 0) must stay crossed untouched.
    let crossed_bones = seated_rig(-0.04, -0.04, 0.0);
    let hip_right = crossed_bones[Hip.index()].rotation.rotate_vector(Vector::X);
    let phys_ksep = hip_right
        .dot(crossed_bones[RightUpperLeg.index()].tail - crossed_bones[LeftUpperLeg.index()].tail);
    assert!(phys_ksep < -0.07);
    for support in [[FREE; 2], [PLANTED; 2]] {
        let pose = game_pose(&crossed_bones, [None; 2], support, narrow);
        let l_knee = pose.points[3].tail;
        let r_knee = pose.points[4].tail;
        let game_ksep = hip_right.dot(r_knee - l_knee);
        assert!(
            game_ksep < -0.05,
            "support={support:?}: physically crossed legs should remain crossed (sep={game_ksep})"
        );
    }
}

#[test]
fn planted_deep_squat_attenuates_knee_shift_while_seated_90_keeps_full_shift() {
    // Deep squat (~135° knee flexion: 1.35 + 1.00 = 2.35 rad ≈ 134.6°).
    let squat = rig([0.0; 4], [[1.35, -1.00]; 2], -0.02);
    let base_p = length(110);
    let shifted_p = GameProportions {
        knee_shift: Metres(-0.04),
        ..base_p
    };
    let squat_base = game_pose(&squat, [None; 2], [PLANTED; 2], base_p);
    let squat_shifted = game_pose(&squat, [None; 2], [PLANTED; 2], shifted_p);
    let [_, base_knee, _] = squat_base.limbs[2].unwrap().unwrap();
    let [hip, shifted_knee, ankle] = squat_shifted.limbs[2].unwrap().unwrap();
    let vertical_delta = (shifted_knee.0[1] - base_knee.0[1]).abs();
    let total_delta = shifted_knee.distance(base_knee);
    assert!(
        vertical_delta < 0.015 && total_delta < 0.02,
        "deep squat knee_shift overshot: dy={vertical_delta} total={total_delta} base={base_knee:?} shifted={shifted_knee:?}"
    );
    assert!(ankle.distance(squat[LeftFoot.index()].head) < CONTACT_TOLERANCE + 1e-5);
    assert!(shifted_knee.0[2] < hip.0[2] - 0.25);

    // 90°-seated pose has fold_weight == 0 so the full -4 cm knee_shift stays exact.
    let seated = rig([0.0; 4], [[FRAC_PI_2, 0.0]; 2], 0.0);
    for support in [[FREE; 2], [PLANTED; 2]] {
        let pose = game_pose(&seated, [None; 2], support, shifted_p);
        let [s_hip, s_knee, s_ankle] = pose.limbs[2].unwrap().unwrap();
        near(s_hip.distance(s_knee), 0.48);
        near(s_knee.distance(s_ankle), 0.40);
    }
}

#[test]
fn torso_percent_scales_torso_and_hip_independently_across_standing_bowing_and_w_sitting() {
    let p = GameProportions {
        torso_percent: 82,
        ..Default::default()
    };
    let k = 0.82_f32;
    let w_sit_support = [GameSupport {
        knee: 1.0,
        foot: 1.0,
    }; 2];
    for (torso, legs, support) in [
        ([0.0; 4], [[0.0; 2]; 2], [PLANTED; 2]),
        ([0.7, 0.5, 0.3, 0.1], [[0.15, -0.15]; 2], [FREE; 2]),
        ([0.7, 0.5, 0.3, 0.1], [[0.15, -0.15]; 2], [PLANTED; 2]),
        ([0.1; 4], [[0.0, -FRAC_PI_2]; 2], w_sit_support),
    ] {
        let bones = rig(torso, legs, -0.02);
        let phys_pelvis = bones[Hip.index()].tail;
        let torso_delta = [UpperChest, LowerChest, UpperWaist, LowerWaist, Hip]
            .into_iter()
            .map(|b| bones[b.index()].tail - bones[b.index()].head)
            .fold(Span::ZERO, |a, b| a + b)
            .scale(k - 1.0);
        let torso_lift = Vector::new(0.0, torso_delta.0[1], 0.0);
        let pose = game_pose(&bones, [None; 2], support, p);
        let spine = pose.spine.unwrap();
        near(pose.points[0].head.distance(pose.points[0].tail), 0.05 * k);
        near(pose.points[0].length.0, 0.05 * k);
        if support[0].knee == 0.0 && support[0].foot == 0.0 {
            near(spine[5].distance(phys_pelvis + torso_delta), 0.0);
            near(pose.points[0].tail.distance(phys_pelvis + torso_delta), 0.0);
            for (i, [upper, lower]) in LEGS.into_iter().enumerate() {
                let [hip, knee, ankle] = pose.limbs[2 + i].unwrap().unwrap();
                near(hip.distance(bones[upper.index()].head + torso_delta), 0.0);
                near(knee.distance(bones[upper.index()].tail + torso_delta), 0.0);
                near(ankle.distance(bones[lower.index()].tail + torso_delta), 0.0);
                near(ankle.distance(pose.points[1 + i].head), 0.0);
            }
        } else {
            for (i, [upper, lower]) in LEGS.into_iter().enumerate() {
                let [hip, knee, ankle] = pose.limbs[2 + i].unwrap().unwrap();
                near(hip.distance(knee), bones[upper.index()].length.0);
                near(knee.distance(ankle), bones[lower.index()].length.0);
                near(ankle.distance(pose.points[1 + i].head), 0.0);
                // Grounded feet (and grounded knees in W-sitting) stay horizontally pinned.
                assert!(
                    (ankle - (bones[lower.index()].tail + torso_lift)).length() < 0.001,
                    "planted ankle drifted horizontally: {ankle:?} vs {:?}",
                    bones[lower.index()].tail + torso_lift
                );
                if support[i].knee > 0.5 {
                    assert!(
                        (knee - (bones[upper.index()].tail + torso_lift)).length() < 0.001,
                        "planted knee drifted horizontally: {knee:?} vs {:?}",
                        bones[upper.index()].tail + torso_lift
                    );
                }
            }
        }
    }

    // Combines cleanly with leg_percent: standing ankles stay shifted only by torso_delta while
    // legs scale by leg_percent and pelvis rises by both.
    let standing = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let combined = game_pose(
        &standing,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            torso_percent: 85,
            leg_percent: 110,
            ..Default::default()
        },
    );
    let torso_lift = 0.55 * 0.15;
    let leg_lift = 0.80 * 0.10;
    near(
        combined.points[0].tail.0[1] - standing[Hip.index()].tail.0[1],
        torso_lift + leg_lift,
    );
    let [hip, knee, ankle] = combined.limbs[2].unwrap().unwrap();
    near(hip.distance(knee), 0.44);
    near(knee.distance(ankle), 0.44);
    near(
        ankle.0[1] - standing[LeftLowerLeg.index()].tail.0[1],
        torso_lift,
    );
}

#[test]
fn planted_feet_do_not_skate_horizontally_when_bowing_or_squatting_with_scaled_torso() {
    // Regression: bowing or squatting with torso_percent != 100% must not drag planted game feet
    // horizontally by torso_delta.xz across the full valid range (75%..=125%).
    let poses = [
        ("bow_45_straight", [0.8, 0.8, 0.8, 0.8], [[0.0, 0.0]; 2]),
        ("bow_70_straight", [1.22, 1.22, 1.22, 1.22], [[0.0, 0.0]; 2]),
        ("bow_45_bent", [0.8, 0.8, 0.8, 0.8], [[0.2, -0.2]; 2]),
        ("deep_squat_lean", [0.7, 0.7, 0.6, 0.5], [[1.85, -0.60]; 2]),
    ];
    for torso_percent in [75_u8, 89, 90, 110, 125] {
        let p = GameProportions {
            torso_percent,
            ..Default::default()
        };
        for (label, torso, legs) in poses {
            let bones = rig(torso, legs, 0.0);
            let pose = game_pose(&bones, [None; 2], [PLANTED; 2], p);
            for (side, [_, lower]) in LEGS.into_iter().enumerate() {
                let [_, _, ankle] = pose.limbs[2 + side].unwrap().unwrap();
                let phys_ankle = bones[lower.index()].tail;
                let xz_err = (ankle - phys_ankle).project_xz().length();
                assert!(
                    xz_err < 0.001,
                    "{label} torso={torso_percent}% side={side}: planted foot skated {xz_err:.4} m"
                );
            }
        }
    }

    // Lifting a foot while bowing blends smoothly from pinned XZ to the scaled-spine FK pose.
    let bow = rig([0.8; 4], [[0.15, -0.15]; 2], 0.0);
    let p = GameProportions {
        torso_percent: 89,
        ..Default::default()
    };
    let mut prev_ankle: Option<Position> = None;
    for step in (0..=20).rev() {
        let foot = step as f32 / 20.0;
        let pose = game_pose(
            &bow,
            [None; 2],
            [GameSupport { foot, knee: 0.0 }, PLANTED],
            p,
        );
        let [_, _, ankle] = pose.limbs[2].unwrap().unwrap();
        if let Some(prev) = prev_ankle {
            assert!(
                ankle.distance(prev) < 0.004,
                "lift step {step} jumped {:.4} m",
                ankle.distance(prev)
            );
        }
        prev_ankle = Some(ankle);
    }
}

#[test]
fn ankle_height_and_shift_move_ankle_and_foot_along_shin_local_axes() {
    let p = GameProportions {
        ankle_height: Metres(0.05),
        ankle_shift: Metres(0.03),
        ..Default::default()
    };
    for (legs, support) in [
        ([[0.0; 2]; 2], [PLANTED; 2]),
        ([[0.5, -0.8]; 2], [FREE; 2]),
        (
            [[0.0, -FRAC_PI_2]; 2],
            [GameSupport {
                knee: 1.0,
                foot: 1.0,
            }; 2],
        ),
    ] {
        let bones = rig([0.0; 4], legs, -0.02);
        let pose = game_pose(&bones, [None; 2], support, p);
        near(pose.points[0].tail.distance(bones[Hip.index()].tail), 0.0);
        for (i, [upper, lower, foot]) in [
            [LeftUpperLeg, LeftLowerLeg, LeftFoot],
            [RightUpperLeg, RightLowerLeg, RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let expected_offset = bones[lower.index()]
                .rotation
                .rotate_vector(Vector::new(0.0, 0.05, -0.03));
            let [hip, knee, ankle] = pose.limbs[2 + i].unwrap().unwrap();
            near(hip.distance(bones[upper.index()].head), 0.0);
            near(knee.distance(bones[upper.index()].tail), 0.0);
            near(
                ankle.distance(bones[lower.index()].tail + expected_offset),
                0.0,
            );
            near(pose.points[1 + i].head.distance(ankle), 0.0);
            near(
                pose.points[1 + i]
                    .tail
                    .distance(bones[foot.index()].tail + expected_offset),
                0.0,
            );
        }
    }

    // Raising ankle_height past the remaining shin length falls back cleanly.
    let mut short_shin = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let shin = &mut short_shin[LeftLowerLeg.index()];
    *shin = segment(shin.head, 0.06, 0.0, 0.0);
    let collapsed = game_pose(
        &short_shin,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            ankle_height: Metres(0.08),
            ..Default::default()
        },
    );
    assert_eq!(collapsed.limbs[2], Err(ArmReachError::Ambiguous));
    assert_eq!(collapsed.points[1], short_shin[LeftFoot.index()]);
    assert_eq!(collapsed.points[3], short_shin[LeftUpperLeg.index()]);
    assert!(collapsed.limbs[3].unwrap().is_some());
}

fn side_rest(roll: f32, ankle_gap: f32) -> [BoneState; BONE_COUNT] {
    let mut bones = rig([0.0; 4], [[0.0; 2]; 2], 0.0);
    let hip = bones[Hip.index()].tail;
    for (side, [upper, lower]) in LEGS.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let socket = hip + Vector::X.scale(sign * 0.12);
        // Stagger the knees along the shin axis, so the closest calf points are at different heights.
        let span = |dx: f32, pitch: f32| {
            let yz = (0.4 * 0.4 - dx * dx).sqrt();
            Vector::new(dx, -yz * pitch.cos(), -yz * pitch.sin())
        };
        let knee = socket + span(-sign * 0.03, 1.09 + sign * 0.18);
        let ankle = knee + span(sign * (0.5 * ankle_gap - 0.09), 1.09 - FRAC_PI_2);
        for (bone, head, tail) in [(upper, socket, knee), (lower, knee, ankle)] {
            let rot = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), tail - head);
            bones[bone.index()] = BoneState::new(head, tail, rot);
        }
        bones[[LeftFoot, RightFoot][side].index()] = segment(ankle, 0.07, 0.12, 0.0);
    }
    let yaw = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.83);
    rotate_rig(&mut bones, yaw * Rotation::from_axis_angle(Vector::Z, roll));
    bones
}

#[test]
fn narrow_hips_keep_free_side_rest_knees_and_staggered_calves_apart() {
    let p = GameProportions {
        hip_percent: 80,
        torso_percent: 81,
        ..length(96)
    };
    for roll in [-1.05, 1.05] {
        let bones = side_rest(roll, 0.12);
        let lateral = bones[Hip.index()].rotation.rotate_vector(Vector::X);
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
        let [lh, lk, la] = pose.limbs[2].unwrap().unwrap();
        let [rh, rk, ra] = pose.limbs[3].unwrap().unwrap();
        near(lateral.dot(rh - lh), 0.24 * 0.80);
        for length in [
            lh.distance(lk),
            lk.distance(la),
            rh.distance(rk),
            rk.distance(ra),
        ] {
            near(length, 0.40 * 0.96);
        }
        let gap = lateral.dot(rk - lk);
        assert!((gap - 0.18).abs() < 0.015, "roll={roll} knee gap={gap}");
        let shin = la - lk;
        let nearest = lk + shin.scale(((ra - lk).dot(shin) / shin.length_sq()).clamp(0.0, 1.0));
        assert!(nearest.distance(ra) > 0.11, "roll={roll} calves too close");
    }
}

#[test]
fn rolling_onto_one_side_preserves_loaded_contacts() {
    let p = GameProportions {
        hip_percent: 80,
        ..Default::default()
    };
    let kneeling = GameSupport {
        knee: 1.0,
        foot: 0.0,
    };
    for (support, joint) in [(PLANTED, 2), (kneeling, 1)] {
        for roll in [0.0, 0.6, 1.05] {
            let bones = side_rest(roll, 0.12);
            let pose = game_pose(&bones, [None; 2], [support, FREE], p);
            let measured = bones[LEGS[0][joint - 1].index()].tail;
            let mapped = pose.limbs[2].unwrap().unwrap()[joint];
            assert!(mapped.distance(measured) <= CONTACT_TOLERANCE + 1e-5);
        }
    }
}

#[test]
fn side_rest_releases_smoothly_as_the_ankles_cross() {
    let p = GameProportions {
        hip_percent: 80,
        ..length(96)
    };
    let mut previous: Option<[Position; 4]> = None;
    for mm in (-140_i16..=120).rev() {
        let bones = side_rest(1.05, f32::from(mm) * 0.001);
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p);
        let [_, lk, la] = pose.limbs[2].unwrap().unwrap();
        let [_, rk, ra] = pose.limbs[3].unwrap().unwrap();
        let joints = [lk, la, rk, ra];
        if let Some(last) = previous {
            for (a, b) in joints.into_iter().zip(last) {
                assert!(a.distance(b) < 0.003, "jump at ankle gap {mm} mm");
            }
        }
        previous = Some(joints);
        if mm == -140 {
            let lateral = bones[Hip.index()].rotation.rotate_vector(Vector::X);
            assert!(lateral.dot(ra - la) < -0.10);
        }
    }
}

#[test]
fn lifted_side_by_side_legs_stay_uncrossed_at_ankles_while_crossed_and_kicks_remain_intact() {
    let supine_lift = |knee_x: f32, ankle_x: f32, knee_bend: f32, yaw_rad: f32| {
        let mut bones = rig([-FRAC_PI_2; 4], [[0.0; 2]; 2], 0.0);
        let hip = bones[Hip.index()];
        for (side, [upper, lower, foot]) in [
            [LeftUpperLeg, LeftLowerLeg, LeftFoot],
            [RightUpperLeg, RightLowerLeg, RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let socket = hip.tail + Vector::X.scale(sign * 0.105);
            let thigh_dx = sign * knee_x - sign * 0.105;
            let thigh_yz = (0.40_f32 * 0.40 - thigh_dx * thigh_dx).sqrt();
            let knee = socket + Vector::new(thigh_dx, thigh_yz * 0.85, -thigh_yz * 0.526_782_7);
            let shin_dx = sign * ankle_x - sign * knee_x;
            let shin_yz = (0.40_f32 * 0.40 - shin_dx * shin_dx).sqrt();
            let pitch = 0.526_782_7_f32.atan2(0.85) + knee_bend;
            let ankle = knee + Vector::new(shin_dx, shin_yz * pitch.cos(), -shin_yz * pitch.sin());
            let thigh_rot = Rotation::<BoneSpace, WorldSpace>::from_two_vectors(
                Vector::new(0.0, -1.0, 0.0),
                knee - socket,
            );
            let shin_rot = Rotation::<BoneSpace, WorldSpace>::from_two_vectors(
                Vector::new(0.0, -1.0, 0.0),
                ankle - knee,
            );
            bones[upper.index()] = bone_from_endpoints(socket, knee, thigh_rot);
            bones[lower.index()] = bone_from_endpoints(knee, ankle, shin_rot);
            bones[foot.index()] = segment(ankle, 0.07, 0.12, 0.0);
        }
        if yaw_rad != 0.0 {
            rotate_rig(&mut bones, Rotation::from_axis_angle(Vector::Y, yaw_rad));
        }
        bones
    };

    let long_narrow = GameProportions {
        leg_percent: 120,
        hip_percent: 85,
        ..Default::default()
    };

    // (1) Straight and lightly bent lifted legs with feet pressed side-by-side stay uncrossed,
    // preserve exact thigh/shin lengths and knee flexion angle, and work at arbitrary world yaw.
    for (knee_bend, yaw_rad) in [(0.0, 0.0), (0.35, 0.0), (0.25, FRAC_PI_2)] {
        let bones = supine_lift(0.055, 0.035, knee_bend, yaw_rad);
        let hip_right = bones[Hip.index()].rotation.rotate_vector(Vector::X);
        let phys_asep =
            hip_right.dot(bones[RightLowerLeg.index()].tail - bones[LeftLowerLeg.index()].tail);
        near(phys_asep, 0.07);
        let phys_bend = (bones[LeftUpperLeg.index()].tail - bones[LeftUpperLeg.index()].head)
            .normalize_or_zero()
            .dot(
                (bones[LeftLowerLeg.index()].tail - bones[LeftLowerLeg.index()].head)
                    .normalize_or_zero(),
            );

        let pose = game_pose(&bones, [None; 2], [FREE; 2], long_narrow);
        let [lh, lk, la] = pose.limbs[2].unwrap().unwrap();
        let [rh, rk, ra] = pose.limbs[3].unwrap().unwrap();
        let game_asep = hip_right.dot(ra - la);
        assert!(
            game_asep >= phys_asep - 1e-4,
            "bend={knee_bend} yaw={yaw_rad}: lifted ankles crossed/closed ({game_asep} < {phys_asep})"
        );
        near(lh.distance(lk), 0.48);
        near(lk.distance(la), 0.48);
        near(rh.distance(rk), 0.48);
        near(rk.distance(ra), 0.48);
        let game_bend = (lk - lh)
            .normalize_or_zero()
            .dot((la - lk).normalize_or_zero());
        near(game_bend, phys_bend);
        near(pose.points[1].head.distance(la), 0.0);
        near(pose.points[2].head.distance(ra), 0.0);
    }

    // (2) Genuinely crossed physical ankles in mid-air stay crossed untouched.
    let crossed = supine_lift(0.02, -0.05, 0.1, 0.0);
    let pose = game_pose(&crossed, [None; 2], [FREE; 2], long_narrow);
    let [_, _, la] = pose.limbs[2].unwrap().unwrap();
    let [_, _, ra] = pose.limbs[3].unwrap().unwrap();
    assert!(
        ra.0[0] - la.0[0] < -0.08,
        "crossed ankles should stay crossed: la={la:?} ra={ra:?}"
    );

    // (3) Single-leg kick (large sagittal separation between ankles) gets no lateral ankle push.
    let mut kick = rig([0.0; 4], [[FRAC_PI_2, 0.0], [0.0; 2]], 0.0);
    let hip = kick[Hip.index()];
    let socket = hip.tail + Vector::X.scale(-0.105);
    let knee = socket + Vector::new(0.09, 0.0, -(0.40_f32 * 0.40 - 0.09 * 0.09).sqrt());
    let ankle = knee + Vector::new(0.03, -(0.40_f32 * 0.40 - 0.03 * 0.03).sqrt(), 0.0);
    kick[LeftUpperLeg.index()] = bone_from_endpoints(
        socket,
        knee,
        Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), knee - socket),
    );
    kick[LeftLowerLeg.index()] = bone_from_endpoints(
        knee,
        ankle,
        Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), ankle - knee),
    );
    kick[LeftFoot.index()] = segment(ankle, 0.07, 0.12, 0.0);
    let kick_pose = game_pose(&kick, [None; 2], [FREE, PLANTED], long_narrow);
    let [lh, _, la] = kick_pose.limbs[2].unwrap().unwrap();
    let expected_x = lh.0[0] + (0.09 + 0.03) * 1.20;
    near(la.0[0], expected_x);
}

#[test]
fn upright_kneeling_with_longer_game_legs_keeps_hip_steady_as_knee_support_loads() {
    // Reproduces kneeling hip twitch: upright kneeling with leg_percent=110%..120%
    // must not collapse the game hip back onto the physical hip as knee support varies 0..1.
    let bones = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], 0.0);
    let phys_hip_y = bones[Hip.index()].tail.0[1];
    let phys_knee = bones[LeftUpperLeg.index()].tail;
    for percent in [110_u8, 120] {
        let p = length(percent);
        let expected_thigh_gain = 0.40 * (f32::from(percent) - 100.0) / 100.0;
        let mut prev_hip_y = None::<f32>;
        for step in 0..=20 {
            let knee = step as f32 / 20.0;
            let support = [GameSupport { knee, foot: 0.0 }; 2];
            let pose = game_pose(&bones, [None; 2], support, p);
            let hip_y = pose.points[0].tail.0[1];
            let lift = hip_y - phys_hip_y;
            assert!(
                (lift - expected_thigh_gain).abs() < 0.005,
                "leg={percent}% knee={knee:.2}: expected steady thigh lift {expected_thigh_gain:.4}, got {lift:.4}"
            );
            if let Some(prev) = prev_hip_y {
                assert!(
                    (hip_y - prev).abs() < 0.003,
                    "leg={percent}% knee={knee:.2}: hip jumped {:.4} m",
                    (hip_y - prev).abs()
                );
            }
            if step == 20 {
                let [_, game_knee, _] = pose.limbs[2].unwrap().unwrap();
                assert!(
                    game_knee.distance(phys_knee) < CONTACT_TOLERANCE,
                    "leg={percent}% loaded knee drifted {:.4} m",
                    game_knee.distance(phys_knee)
                );
            }
            prev_hip_y = Some(hip_y);
        }
    }
}

#[test]
fn single_leg_bend_half_kneeling_combined_shift_and_torso_boundary_stay_continuous() {
    // 1. Single-leg standing with the lifted knee bending 0..90 deg must not collapse the hip.
    let p_120 = GameProportions {
        leg_percent: 120,
        ..Default::default()
    };
    let single_support = [
        GameSupport {
            foot: 0.0,
            knee: 0.0,
        },
        PLANTED,
    ];
    let straight_bones = rig([0.0; 4], [[0.0, 0.0], [0.0, 0.0]], 0.0);
    let base_lift = game_pose(&straight_bones, [None; 2], single_support, p_120).points[0]
        .tail
        .0[1]
        - straight_bones[Hip.index()].tail.0[1];
    for deg in (0..=90).step_by(5) {
        let bones = rig(
            [0.0; 4],
            [[0.0, -(deg as f32).to_radians()], [0.0, 0.0]],
            0.0,
        );
        let lift = game_pose(&bones, [None; 2], single_support, p_120).points[0]
            .tail
            .0[1]
            - bones[Hip.index()].tail.0[1];
        assert!(
            (lift - base_lift).abs() < 0.002,
            "single-leg bend {deg} deg collapsed hip lift: {lift:.4} vs {base_lift:.4}"
        );
    }

    // 2. Half-kneeling (left knee down, right front foot planted) stays steady as knee loads 0..1.
    let half_kneel = rig([0.0; 4], [[0.0, -FRAC_PI_2], [FRAC_PI_2, 0.0]], 0.0);
    let mut prev_hk = None::<f32>;
    for step in 0..=20 {
        let k = step as f32 / 20.0;
        let support = [
            GameSupport { foot: 0.0, knee: k },
            GameSupport {
                foot: 1.0,
                knee: 0.0,
            },
        ];
        let lift = game_pose(&half_kneel, [None; 2], support, p_120).points[0]
            .tail
            .0[1]
            - half_kneel[Hip.index()].tail.0[1];
        if let Some(prev) = prev_hk {
            assert!(
                (lift - prev).abs() < 0.003,
                "half-kneeling k={k:.2}: hip jumped {prev:.4} -> {lift:.4}"
            );
        }
        assert!(
            (lift - 0.08).abs() < 0.005,
            "half-kneeling k={k:.2}: unexpected hip lift {lift:.4}"
        );
        prev_hk = Some(lift);
    }

    // 3. Combined leg_percent=120% + knee_shift=+40 mm in upright kneeling has no mid-load dip.
    let kneel_bones = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], 0.0);
    let p_combo = GameProportions {
        leg_percent: 120,
        knee_shift: Metres(0.04),
        ..Default::default()
    };
    let mut min_lift = f32::INFINITY;
    let mut max_lift = f32::NEG_INFINITY;
    for step in 0..=20 {
        let k = step as f32 / 20.0;
        let support = [GameSupport { foot: 0.0, knee: k }; 2];
        let lift = game_pose(&kneel_bones, [None; 2], support, p_combo).points[0]
            .tail
            .0[1]
            - kneel_bones[Hip.index()].tail.0[1];
        min_lift = min_lift.min(lift);
        max_lift = max_lift.max(lift);
    }
    assert!(
        max_lift - min_lift < 0.004,
        "combined leg+knee_shift kneeling dipped {:.1} mm ({min_lift:.4}..{max_lift:.4})",
        (max_lift - min_lift) * 1000.0
    );

    // 4. Invalid standing torso proportions stay invalid across knee flexion (no 1-deg snap).
    let p_edge = GameProportions {
        leg_percent: 125,
        torso_percent: 80,
        chest_shift: Metres(0.09),
        ..Default::default()
    };
    for deg in [0_u32, 58, 59, 60, 90] {
        let bones = rig([0.0; 4], [[FRAC_PI_2, -(deg as f32).to_radians()]; 2], 0.0);
        let pose = game_pose(&bones, [None; 2], [FREE; 2], p_edge);
        assert!(
            pose.limbs[2].is_err() && pose.limbs[3].is_err(),
            "deg={deg}: invalid torso proportions snapped active"
        );
    }

    // 5. Deep 102-deg squat keeps full game foot support (not zeroed by seated_hug).
    let squat_bones = rig(
        [0.0; 4],
        [[102.0_f32.to_radians(), (-38.0_f32).to_radians()]; 2],
        0.0,
    );
    let squat_pose = game_pose(
        &squat_bones,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            leg_percent: 110,
            ..Default::default()
        },
    );
    let [_, _, game_ankle] = squat_pose.limbs[2].unwrap().unwrap();
    let phys_ankle = squat_bones[LeftLowerLeg.index()].tail;
    assert!(
        (game_ankle.0[1] - phys_ankle.0[1]).abs() < 0.005,
        "deep squat game ankle floated: game={:.4} phys={:.4}",
        game_ankle.0[1],
        phys_ankle.0[1]
    );
}

#[test]
fn forward_ankle_shift_keeps_straight_leg_virtual_knee_non_inverted_and_continuous() {
    let p = GameProportions {
        torso_percent: 87,
        ankle_height: Metres(-0.032),
        ankle_shift: Metres(0.024),
        ..Default::default()
    };

    for (label, torso, support) in [
        ("lying_straight", [-FRAC_PI_2; 4], [FREE; 2]),
        ("standing_straight", [0.0; 4], [PLANTED; 2]),
    ] {
        let mut prev_dir: Option<Vector<WorldSpace>> = None;
        for step in 0..=40 {
            let knee_flex_deg = step as f32 * 0.5;
            let bones = rig(torso, [[0.0, -knee_flex_deg.to_radians()]; 2], 0.0);
            let pose = game_pose(&bones, [None; 2], support, p);
            let [socket, limb_knee, ankle] = pose.limbs[3].unwrap().unwrap();
            let knee_tracker = pose.points[4].tail;
            let foot_anchor = pose.points[2].head;
            near(ankle.distance(foot_anchor), 0.0);

            // Anatomical joint chain still applies ankle_height/ankle_shift along shin axes.
            let expected_shift = bones[RightLowerLeg.index()]
                .rotation
                .rotate_vector(Vector::new(0.0, -0.032, -0.024));
            let base_ankle = ankle + expected_shift.scale(-1.0);
            assert!(
                (limb_knee.distance(socket) - 0.4).abs() < 0.005
                    && (base_ankle.distance(limb_knee) - 0.4).abs() < 0.005,
                "{label} flex={knee_flex_deg}: limb lengths drifted"
            );

            // Virtual knee tracker must stay on the kneecap side of the hip->ankle chord.
            let chord = (ankle - socket).normalize_or_zero();
            let femur = knee_tracker - socket;
            let radial = femur - chord.scale(femur.dot(chord));
            let kneecap = bones[RightUpperLeg.index()]
                .rotation
                .rotate_vector(Vector::new(0.0, 0.0, -1.0));
            let cap_perp = (kneecap - chord.scale(kneecap.dot(chord))).normalize_or_zero();
            let fwd = radial.dot(cap_perp);
            assert!(
                fwd >= -1e-4,
                "{label} flex={knee_flex_deg}: virtual knee inverted behind chord ({fwd:.5} m)"
            );
            if radial.length() > 0.003 {
                let dir = radial.normalize_or_zero();
                if let Some(prev) = prev_dir {
                    let swing = prev.dot(dir).clamp(-1.0, 1.0).acos().to_degrees();
                    assert!(
                        swing < 10.0,
                        "{label} flex={knee_flex_deg}: virtual knee pole jumped {swing:.1} deg"
                    );
                }
                prev_dir = Some(dir);
            }
        }
    }

    // Backward ankle_shift or loaded knee support leaves the virtual knee equal to limb_knee.
    let straight_bones = rig([0.0; 4], [[0.0, 0.0]; 2], 0.0);
    let neg_shift = game_pose(
        &straight_bones,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            ankle_shift: Metres(-0.024),
            ..Default::default()
        },
    );
    let [_, neg_limb_knee, _] = neg_shift.limbs[3].unwrap().unwrap();
    near(neg_shift.points[4].tail.distance(neg_limb_knee), 0.0);

    let kneel_bones = rig([0.0; 4], [[0.0, -FRAC_PI_2]; 2], 0.0);
    let kneel_pose = game_pose(
        &kneel_bones,
        [None; 2],
        [GameSupport {
            foot: 0.0,
            knee: 1.0,
        }; 2],
        p,
    );
    let [_, kneel_limb_knee, _] = kneel_pose.limbs[3].unwrap().unwrap();
    near(kneel_pose.points[4].tail.distance(kneel_limb_knee), 0.0);

    // Small forward ankle_shift (+4 mm) must also stay non-inverted on a straight leg.
    let small_shift = game_pose(
        &straight_bones,
        [None; 2],
        [PLANTED; 2],
        GameProportions {
            ankle_shift: Metres(0.004),
            ..Default::default()
        },
    );
    let [ss_socket, _, ss_ankle] = small_shift.limbs[3].unwrap().unwrap();
    let ss_chord = (ss_ankle - ss_socket).normalize_or_zero();
    let ss_femur = small_shift.points[4].tail - ss_socket;
    let ss_radial = ss_femur - ss_chord.scale(ss_femur.dot(ss_chord));
    let ss_cap = straight_bones[RightUpperLeg.index()]
        .rotation
        .rotate_vector(Vector::new(0.0, 0.0, -1.0));
    let ss_cap_perp = (ss_cap - ss_chord.scale(ss_cap.dot(ss_chord))).normalize_or_zero();
    assert!(
        ss_radial.dot(ss_cap_perp) >= -1e-4,
        "small +4 mm ankle_shift inverted straight knee ({:.5} m)",
        ss_radial.dot(ss_cap_perp)
    );

    // Deep knee flexion (140..165 deg) with ankle_shift must never jump or activate
    // straight-leg compensation when the hip-ankle chord crosses the kneecap axis.
    let mut prev_deep_knee: Option<Position> = None;
    for step in 0..=50 {
        let flex_deg = 140.0 + step as f32 * 0.5;
        let deep = rig([0.0; 4], [[0.0, -flex_deg.to_radians()]; 2], 0.0);
        let pose = game_pose(&deep, [None; 2], [FREE; 2], p);
        let [_, limb_knee, _] = pose.limbs[3].unwrap().unwrap();
        let knee_tracker = pose.points[4].tail;
        near(knee_tracker.distance(limb_knee), 0.0);
        if let Some(prev) = prev_deep_knee {
            assert!(
                knee_tracker.distance(prev) < 0.005,
                "deep flexion {flex_deg} deg jumped {:.4} m",
                knee_tracker.distance(prev)
            );
        }
        prev_deep_knee = Some(knee_tracker);
    }

    // Opposing touching soles (butterfly) stay paired when ankle_height shifts along shin.
    let touching = butterfly(0.0);
    let bf_pose = game_pose(
        &touching,
        [None; 2],
        [FREE; 2],
        GameProportions {
            ankle_height: Metres(0.05),
            ..Default::default()
        },
    );
    let [_, _, bf_l] = bf_pose.limbs[2].unwrap().unwrap();
    let [_, _, bf_r] = bf_pose.limbs[3].unwrap().unwrap();
    let phys_gap = touching[LeftLowerLeg.index()]
        .tail
        .distance(touching[RightLowerLeg.index()].tail);
    assert!(
        (bf_l.distance(bf_r) - phys_gap).abs() < 0.005,
        "butterfly soles separated under ankle_height: game={:.4} phys={phys_gap:.4}",
        bf_l.distance(bf_r)
    );

    // Leg::bend stays continuous as hip_percent moves relative reach across adjustment = 0..3 mm.
    let straight = rig([0.0; 4], [[0.0, -0.015]; 2], 0.0);
    let mut prev_knee: Option<Position> = None;
    for pct in [100_u8, 101, 102, 103] {
        let pose = game_pose(
            &straight,
            [None; 2],
            [PLANTED; 2],
            GameProportions {
                hip_percent: pct,
                ..Default::default()
            },
        );
        let knee = pose.points[4].tail;
        if let Some(prev) = prev_knee {
            assert!(
                knee.distance(prev) < 0.005,
                "hip_percent={pct}: discontinuous knee jump {:.4} m",
                knee.distance(prev)
            );
        }
        prev_knee = Some(knee);
    }
}
