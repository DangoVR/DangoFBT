use super::*;

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

#[test]
fn topology_is_strictly_topological_and_has_consistent_children() {
    assert_eq!(Bone::ALL.len(), 61);
    assert_eq!(Bone::Head.parent(), None);
    let mut edges = 0;
    for (idx, bone) in Bone::ALL.into_iter().enumerate() {
        assert_eq!(bone.index(), idx);
        if let Some(parent) = bone.parent() {
            assert!(parent.index() < idx, "{parent:?} must precede {bone:?}");
            assert!(parent.children().contains(&bone));
        } else {
            assert_eq!(bone, Bone::Head);
        }
        for child in bone.children() {
            assert_eq!(child.parent(), Some(bone));
            edges += 1;
        }
    }
    assert_eq!(edges, 60);
    assert_eq!(
        Bone::Neck.children(),
        [Bone::UpperChest, Bone::LeftShoulder, Bone::RightShoulder]
    );
    assert_eq!(Bone::LeftHand.children().len(), 5);
    assert_eq!(Bone::RightFoot.children().len(), 5);
}

#[test]
fn every_bilateral_bone_has_a_symmetric_mirror_and_parent() {
    let mut region_counts = [0; 10];
    for bone in Bone::ALL {
        region_counts[bone.region() as usize] += 1;
        match (bone.side(), bone.mirror()) {
            (BoneSide::Center, None) => assert!(matches!(
                bone.region(),
                BoneRegion::Head | BoneRegion::Torso
            )),
            (side, Some(other)) => {
                assert_ne!(bone, other);
                assert_eq!(other.mirror(), Some(bone));
                let opposite = match side {
                    BoneSide::Left => BoneSide::Right,
                    BoneSide::Right => BoneSide::Left,
                    BoneSide::Center => panic!("midline bone {bone:?} has a mirror"),
                };
                assert_eq!(other.side(), opposite);
                let mirrored_parent = bone
                    .parent()
                    .map(|parent| parent.mirror().unwrap_or(parent));
                assert_eq!(other.parent(), mirrored_parent);
            }
            _ => panic!("missing mirror for {bone:?}"),
        }
    }
    assert_eq!(region_counts, [2, 5, 2, 2, 3, 3, 16, 16, 2, 10]);
}

#[test]
fn solarxr_body_part_ids_follow_the_protocol_not_the_topological_order() {
    let nontrivial_ids = [
        1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 9, 11, 13, 20, 14, 16, 18, 21, 15, 17, 19,
    ];
    for (index, bone) in Bone::ALL.into_iter().enumerate() {
        let expected = nontrivial_ids
            .get(index)
            .copied()
            .unwrap_or(index as u8 + 1);
        assert_eq!(bone.solarxr_body_part_id(), expected, "{bone:?}");
        assert_eq!(Bone::from_solarxr_body_part_id(expected), Some(bone));
    }
    assert_eq!(Bone::from_solarxr_body_part_id(0), None);
    for id in 62..=u8::MAX {
        assert_eq!(Bone::from_solarxr_body_part_id(id), None);
    }
}

#[test]
fn default_ratios_and_rest_geometry_match_anthropometry() {
    use Bone::*;

    let p = SkeletonProportions::default();
    near(p.eye_height().0, 1.596);
    assert_eq!(p.bone_length(Head), Metres(0.0));
    assert_eq!(p.tail_offset(LeftLowerLeg).0, [0.0, -0.43, 0.02]);
    assert_eq!(p.tail_offset(LeftFoot).0, [0.0, -0.07, -0.115]);
    assert_eq!(p.head_offset(RightUpperLeg).0, [0.115, 0.0, 0.0]);
    near(p.bone_length(LeftShoulder).0, 0.175_f32.hypot(0.05));
    near(p.bone_length(LeftThumbMetacarpal).0, 0.073 * 0.72 * 0.5);
    let expected = Vector::<BoneSpace>::new(0.05, -1.0, -0.7)
        .normalize_or_zero()
        .scale(0.073 * 0.72 * 0.5);
    near(p.tail_offset(LeftThumbMetacarpal).distance(expected), 0.0);
    near(
        p.bone_length(RightMiddleIntermediate).0,
        0.073 * 0.92 * 0.283,
    );
    near(p.bone_length(LeftLittleDistal).0, 0.073 * 0.67 * 0.217);
    near(p.bone_length(LeftBigToe).0, 0.115 * 0.27);
    near(p.bone_length(RightLittleToe).0, 0.115 * 0.18);
    near(p.head_offset(LeftBigToe).0[0], 0.23 * 0.115);
    assert_eq!(p.head_offset(LeftIndexIntermediate), Vector::ZERO);
    for bone in Bone::ALL {
        let ratio = bone.default_length_ratio();
        assert!(ratio.is_finite() && ratio >= 0.0, "{bone:?}: {ratio}");
        near(ratio * p.eye_height().0, p.bone_length(bone).0);
        if let Some(other) = bone.mirror() {
            assert_eq!(ratio, other.default_length_ratio());
            let [x, y, z] = p.tail_offset(bone).0;
            assert_eq!(p.tail_offset(other).0, [-x, y, z]);
            let [x, y, z] = p.head_offset(bone).0;
            assert_eq!(p.head_offset(other).0, [-x, y, z]);
        }
    }
}

#[test]
fn scaled_proportions_keep_eye_height_and_apply_survey_curves() {
    // Port of skeleton/ProportionsTest.kt's eye-height and child/adult cases.
    for height in [0.9, 1.0, 1.2, 1.5, 1.8, 2.2] {
        near(
            SkeletonProportions::for_eye_height(Metres(height))
                .eye_height()
                .0,
            height,
        );
    }
    let adult = SkeletonProportions::for_eye_height(Metres(1.58));
    let child = SkeletonProportions::for_eye_height(Metres(0.94));
    let scale = 0.94 / 1.58;
    assert!(child.upper_leg < adult.upper_leg * scale);
    assert!(child.upper_chest > adult.upper_chest * scale);
    assert!(child.upper_arm < adult.upper_arm * scale);
    assert!(child.lower_arm < adult.lower_arm * scale);
    assert!(child.shoulders_width > adult.shoulders_width * scale);
    assert!(child.hand > adult.hand * scale);
    assert!(child.foot_length > adult.foot_length * scale);
    let a = SkeletonProportions::for_eye_height(Metres(1.5));
    let b = SkeletonProportions::for_eye_height(Metres(1.8));
    for bone in Bone::ALL {
        near(a.bone_length(bone).0 / 1.5, b.bone_length(bone).0 / 1.8);
    }
}

#[test]
fn bone_state_output_orientation_does_not_move_endpoints() {
    assert_eq!(BoneState::default(), BoneState::DEFAULT);
    assert_eq!(BoneState::DEFAULT.head, Point::ORIGIN);
    assert_eq!(BoneState::DEFAULT.rotation, Rotation::IDENTITY);
    assert_eq!(BoneState::DEFAULT.geometric_orientation, Rotation::IDENTITY);
    assert_eq!(BoneState::DEFAULT.linear_velocity, Vector::ZERO);
    let state = BoneState::new(
        Point::ORIGIN,
        Point::new(0.0, -0.4, 0.0),
        Rotation::IDENTITY,
    );
    let orientation = Rotation::from_axis_angle(Vector::Y, 0.5);
    let changed = state
        .with_rotation(orientation)
        .with_output_orientation(orientation);
    assert_eq!(changed.rotation, orientation);
    assert_eq!(changed.output_orientation, orientation);
    assert_eq!(changed.geometric_orientation, state.geometric_orientation);
    assert_eq!(changed.head, state.head);
    assert_eq!(changed.tail, state.tail);
    assert_eq!(changed.length, Metres(0.4));
}

#[test]
fn binding_follows_a_seated_thigh_and_side_lying_torso() {
    use std::f32::consts::FRAC_PI_2;

    let offset = BindingOffset {
        up: Metres(0.04),
        forward: Metres(0.02),
    };
    let thigh = BoneState::new(
        Point::new(0.1, 0.5, 0.0),
        Point::new(0.1, 0.5, -0.4),
        Rotation::from_axis_angle(Vector::X, FRAC_PI_2),
    );
    let torso = BoneState::new(
        Point::new(0.0, 0.2, 0.0),
        Point::new(0.2, 0.2, 0.0),
        Rotation::from_axis_angle(Vector::Z, FRAC_PI_2),
    );
    near(
        offset
            .position(&thigh)
            .distance(Point::new(0.1, 0.52, -0.36)),
        0.0,
    );
    near(
        offset
            .position(&torso)
            .distance(Point::new(0.16, 0.2, -0.02)),
        0.0,
    );
}

#[test]
fn binding_follows_upper_arm_twist_without_moving_the_elbow() {
    let arm = BoneState::new(
        Point::new(0.2, 1.3, 0.0),
        Point::new(0.5, 1.3, 0.0),
        Rotation::from_axis_angle(Vector::Z, std::f32::consts::FRAC_PI_2),
    );
    let twist = Rotation::from_axis_angle(Vector::Y, std::f32::consts::PI);
    let twisted = arm.with_rotation(arm.rotation * twist);
    let offset = BindingOffset {
        up: Metres(0.05),
        forward: Metres(0.03),
    };
    near(
        offset.position(&arm).distance(Point::new(0.45, 1.3, -0.03)),
        0.0,
    );
    near(
        offset
            .position(&twisted)
            .distance(Point::new(0.45, 1.3, 0.03)),
        0.0,
    );
}

fn bent_arm(a: f32, b: f32) -> (BoneState, BoneState) {
    let shoulder = Point::new(0.1, 1.3, -0.2);
    let elbow = shoulder + Vector::new(0.0, -a, 0.0);
    (
        BoneState::new(shoulder, elbow, Rotation::IDENTITY),
        BoneState::new(elbow, elbow + Vector::new(0.0, -b, 0.0), Rotation::IDENTITY),
    )
}

#[test]
fn game_arm_uses_physical_split_and_preserves_bend_side() {
    for (a, b) in [(0.30, 0.26), (0.26, 0.30)] {
        let (upper, lower) = bent_arm(a, b);
        for (percent, distance) in [(80, 0.40), (120, 0.40), (95, 0.50)] {
            let wrist = upper.head + Vector::new(distance, 0.0, 0.0);
            let arm = game_arm(&upper, &lower, Some(wrist), percent, Metres(0.0)).unwrap();
            let scale = f32::from(percent) / 100.0;
            assert_eq!(arm.head, upper.head);
            assert!(arm.tail.0[1] < arm.head.0[1]);
            near(arm.length.0, a * scale);
            near(arm.head.distance(arm.tail), a * scale);
            near(arm.tail.distance(wrist), b * scale);
        }
    }
}

#[test]
fn game_arm_swings_twisted_frames_before_the_unscaled_binding() {
    let (mut upper, lower) = bent_arm(0.3, 0.26);
    let twist = Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2);
    upper.rotation = upper.geometric_orientation * twist;
    upper.output_orientation = upper.rotation * Rotation::from_axis_angle(Vector::X, 0.4);
    let binding = BindingOffset {
        up: Metres(0.04),
        forward: Metres(0.03),
    };
    let neutral = game_arm(&upper, &lower, None, 100, Metres(0.0)).unwrap();
    assert_eq!(neutral, upper);
    assert_eq!(binding.position(&neutral), binding.position(&upper));

    let wrist = upper.head + Vector::new(0.4, 0.0, 0.0);
    let arm = game_arm(&upper, &lower, Some(wrist), 110, Metres(0.0)).unwrap();
    let [x, y, _] = (arm.tail - arm.head).0;
    let swing = Rotation::from_axis_angle(Vector::Z, x.atan2(-y));
    near(arm.rotation.angle_between(swing * upper.rotation), 0.0);
    near(
        arm.output_orientation
            .angle_between(swing * upper.output_orientation),
        0.0,
    );
    near(
        arm.geometric_orientation
            .rotate_vector(Vector::new(0.0, -0.33, 0.0))
            .distance(arm.tail - arm.head),
        0.0,
    );
    let expected = arm.tail + swing.rotate_vector(Vector::new(-0.03, 0.04, 0.0));
    near(binding.position(&arm).distance(expected), 0.0);
}

#[test]
fn game_arm_limits_reach_without_losing_a_tracked_wrist() {
    let (upper, lower) = bent_arm(0.30, 0.26);
    let solve = |wrist| game_arm(&upper, &lower, wrist, 95, Metres(0.0));
    assert_eq!(solve(None), Err(ArmReachError::MissingWrist));
    for wrist in [upper.head, Point::new(f32::NAN, 0.0, 0.0)] {
        assert_eq!(solve(Some(wrist)), Err(ArmReachError::Ambiguous));
    }
    for distance in [0.55, 0.01] {
        let wrist = upper.head + Vector::X.scale(distance);
        let arm = solve(Some(wrist)).unwrap();
        near(arm.tail.distance(upper.head + Vector::X.scale(0.285)), 0.0);
    }
    for x in [-0.00001, 0.0, 0.00001] {
        let arm = solve(Some(upper.tail + Vector::X.scale(x))).unwrap();
        assert!(arm.tail.distance(upper.head + Vector::Y.scale(-0.285)) < 0.00002);
    }
    let wrist = upper.head + Vector::X.scale(0.53199);
    let arm = solve(Some(wrist)).unwrap();
    near(arm.head.distance(arm.tail), 0.285);
    assert!(arm.tail.distance(upper.head + Vector::X.scale(0.285)) < 0.00005);
}

#[test]
fn game_arm_transfers_length_after_scaling_and_requires_a_wrist() {
    let (upper, lower) = bent_arm(0.30, 0.26);
    let wrist = upper.head + Vector::new(0.4, 0.0, 0.0);
    assert_eq!(
        game_arm(&upper, &lower, None, 100, Metres(0.03)),
        Err(ArmReachError::MissingWrist)
    );
    for (percent, shift, a, b) in [(120, 0.03, 0.33, 0.342), (100, -0.05, 0.35, 0.21)] {
        let arm = game_arm(&upper, &lower, Some(wrist), percent, Metres(shift)).unwrap();
        assert_eq!(arm.head, upper.head);
        near(arm.length.0, a);
        near(arm.head.distance(arm.tail), a);
        near(arm.tail.distance(wrist), b);
    }
}

fn leg_segment(head: Point<WorldSpace>, tail: Point<WorldSpace>) -> BoneState {
    let alignment = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), tail - head);
    BoneState::new(head, tail, alignment)
}

#[test]
fn game_leg_preserves_bend_side_and_ankle_for_either_split() {
    let hip = Point::new(0.2, 1.0, -0.3);
    let ankle = hip + Vector::new(0.0, -0.72, 0.0);
    for sign in [-1.0, 1.0] {
        let knee = hip + Vector::new(0.0, -0.32, sign * 0.24);
        let thigh = leg_segment(hip, knee);
        let shin = leg_segment(knee, ankle);
        assert_eq!(game_leg(&thigh, &shin, Metres(0.0)), Ok(thigh));
        for shift in [-0.05, 0.05] {
            let leg = game_leg(&thigh, &shin, Metres(shift)).unwrap();
            assert_eq!(leg.head, hip);
            assert!((leg.tail - hip).0[2] * sign > 0.0);
            near(leg.length.0, 0.40 - shift);
            near(hip.distance(leg.tail), 0.40 - shift);
            near(leg.tail.distance(ankle), knee.distance(ankle) + shift);
            near(
                leg.geometric_orientation
                    .rotate_vector(Vector::new(0.0, -leg.length.0, 0.0))
                    .distance(leg.tail - hip),
                0.0,
            );
        }
    }
}

#[test]
fn game_leg_handles_straight_and_inverted_legs_without_a_bend_pole() {
    for sign in [-1.0, 1.0] {
        let hip = Point::new(0.1, 1.1, 0.0);
        let ankle = hip + Vector::new(0.0, sign * 0.87, 0.0);
        for noise in [-0.0004, 0.0, 0.0004] {
            let knee = hip + Vector::new(noise, sign * 0.45, 0.0);
            let thigh = leg_segment(hip, knee);
            let shin = leg_segment(knee, ankle);
            let leg = game_leg(&thigh, &shin, Metres(0.04)).unwrap();
            near(
                leg.tail.distance(hip + Vector::new(0.0, sign * 0.41, 0.0)),
                0.0,
            );
            near(leg.tail.distance(ankle), 0.46);
        }
    }
}

#[test]
fn game_leg_rejects_impossible_folds_and_invalid_lengths_but_allows_roundoff() {
    let (thigh, mut shin) = bent_arm(0.45, 0.40);
    shin.tail = thigh.head + Vector::new(0.0, -0.8501, 0.0);
    let leg = game_leg(&thigh, &shin, Metres(0.03)).unwrap();
    near(leg.head.distance(leg.tail), 0.42);
    shin.tail = thigh.head + Vector::new(0.0, 0.85, 0.0);
    assert_eq!(
        game_leg(&thigh, &shin, Metres(0.03)),
        Err(ArmReachError::Ambiguous)
    );
    shin.tail = thigh.head + Vector::new(0.0, -0.05, 0.0);
    let Err(ArmReachError::Unreachable { gap }) = game_leg(&thigh, &shin, Metres(-0.03)) else {
        panic!("expected an unreachable ankle");
    };
    near(gap.0, 0.06);
    assert_eq!(
        game_leg(&thigh, &shin, Metres(0.03)),
        Err(ArmReachError::Ambiguous)
    );
    for length in [0.0, 0.01, f32::NAN] {
        shin.length = Metres(length);
        assert_eq!(
            game_leg(&thigh, &shin, Metres(-0.03)),
            Err(ArmReachError::Ambiguous)
        );
    }
}

fn legacy_game_offsets() -> GameOffsets {
    GameOffsets {
        chest_anchor: ChestOutputAnchor::Upper,
        chest_rotation_percent: 0,
        ..GameOffsets::default()
    }
}

#[test]
fn game_offsets_recorded_command_keeps_legacy_layouts() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(1234);
    for enabled in [false, true] {
        let mut offsets = GameOffsets {
            enabled,
            foot_anchor: FootOutputAnchor::Classic,
            ..legacy_game_offsets()
        };
        offsets.points[7].up = Metres(-0.03);
        let v2 = bincode::encode_to_vec((50_u32, enabled, offsets.points, epoch), config).unwrap();
        for percent in [100, 80, 120] {
            offsets.arm_percent = percent;
            assert!(offsets.is_valid());
            let command = Command::SetGameOffsets { offsets, epoch };
            let bytes = bincode::encode_to_vec(command, config).unwrap();
            if percent == 100 {
                assert_eq!(bytes, v2);
            } else {
                let scaled = (50_u32, 2_u8, enabled, percent, offsets.points, epoch);
                assert_eq!(bytes, bincode::encode_to_vec(scaled, config).unwrap());
            }
            let (decoded, used) = bincode::decode_from_slice(&bytes, config).unwrap();
            let Command::SetGameOffsets {
                offsets: actual,
                epoch: actual_epoch,
            } = decoded
            else {
                panic!("recording lost the game offsets command");
            };
            assert_eq!(actual, offsets);
            assert_eq!(actual_epoch, epoch);
            assert_eq!(used, bytes.len());
        }
        for percent in [79, 121] {
            offsets.arm_percent = percent;
            assert!(!offsets.is_valid());
        }
        offsets.arm_percent = 100;
        for percent in [GameOffsets::MIN_LEG_PERCENT, GameOffsets::MAX_LEG_PERCENT] {
            offsets.leg_percent = percent;
            assert!(offsets.is_valid());
        }
        for percent in [
            GameOffsets::MIN_LEG_PERCENT - 1,
            GameOffsets::MAX_LEG_PERCENT + 1,
        ] {
            offsets.leg_percent = percent;
            assert!(!offsets.is_valid());
        }
    }
}

#[test]
fn game_offsets_recorded_command_preserves_shifts_and_independent_layer_switches() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(4567);
    for (elbow, knee, proportions_enabled, points_enabled) in [
        (0.1, -0.1, true, true),
        (-0.1, 0.1, true, true),
        (0.0, 0.0, false, true),
        (0.0, 0.0, true, false),
        (-0.02, 0.04, false, false),
    ] {
        let mut offsets = GameOffsets {
            arm_percent: 92,
            elbow_shift: Metres(elbow),
            knee_shift: Metres(knee),
            proportions_enabled,
            points_enabled,
            foot_anchor: FootOutputAnchor::Classic,
            ..legacy_game_offsets()
        };
        offsets.points[3].forward = Metres(0.06);
        assert!(offsets.is_valid());
        let command = Command::SetGameOffsets { offsets, epoch };
        let bytes = bincode::encode_to_vec(command, config).unwrap();
        assert_eq!(bytes[1], 3);
        let (decoded, used) = bincode::decode_from_slice::<Command, _>(&bytes, config).unwrap();
        let Command::SetGameOffsets {
            offsets: actual,
            epoch: actual_epoch,
        } = decoded
        else {
            panic!("recording lost the game offsets command");
        };
        assert_eq!(actual, offsets);
        assert_eq!(actual_epoch, epoch);
        assert_eq!(used, bytes.len());
    }
    for invalid in [0.101, -0.101, f32::NAN, f32::INFINITY] {
        let mut offsets = GameOffsets {
            elbow_shift: Metres(invalid),
            ..GameOffsets::default()
        };
        assert!(!offsets.is_valid());
        offsets.elbow_shift = Metres(0.0);
        offsets.knee_shift = Metres(invalid);
        assert!(!offsets.is_valid());
        offsets.knee_shift = Metres(0.0);
        offsets.ankle_height = Metres(invalid);
        assert!(!offsets.is_valid());
        offsets.ankle_height = Metres(0.0);
        offsets.ankle_shift = Metres(invalid);
        assert!(!offsets.is_valid());
        offsets.ankle_shift = Metres(0.0);
        offsets.chest_shift = Metres(invalid);
        assert!(!offsets.is_valid());
    }
    for percent in [
        GameOffsets::MIN_TORSO_PERCENT,
        GameOffsets::MAX_TORSO_PERCENT,
    ] {
        let offsets = GameOffsets {
            torso_percent: percent,
            ..GameOffsets::default()
        };
        assert!(offsets.is_valid());
    }
    for percent in [
        GameOffsets::MIN_TORSO_PERCENT - 1,
        GameOffsets::MAX_TORSO_PERCENT + 1,
    ] {
        let offsets = GameOffsets {
            torso_percent: percent,
            ..GameOffsets::default()
        };
        assert!(!offsets.is_valid());
    }
}

#[test]
fn foot_binding_starts_at_the_tail_and_ignores_mesh_alignment() {
    let foot = BoneState::new(
        Point::new(-0.0, 0.07, 0.0),
        Point::new(-0.0, 0.0, -0.115),
        Rotation::from_axis_angle(Vector::X, 0.115_f32.atan2(0.07)),
    )
    .with_rotation(Rotation::IDENTITY);
    let zero = BindingOffset::default().position(&foot);
    assert_eq!(zero.0.map(f32::to_bits), foot.tail.0.map(f32::to_bits));
    let offset = BindingOffset {
        up: Metres(-0.03),
        forward: Metres(-0.05),
    };
    near(
        offset
            .position(&foot)
            .distance(Point::new(0.0, -0.03, -0.065)),
        0.0,
    );
}

#[test]
fn foot_output_anchor_conversions_and_geometry() {
    assert_eq!(FootOutputAnchor::default(), FootOutputAnchor::Ankle);
    assert_eq!(GameOffsets::default().foot_anchor, FootOutputAnchor::Ankle);
    near(FootOutputAnchor::INSTEP_FRACTION, 0.30);

    for (anchor, label, fraction) in [
        (FootOutputAnchor::Instep, "instep", 0.30),
        (FootOutputAnchor::Ankle, "ankle", 0.0),
        (FootOutputAnchor::Classic, "classic", 1.0),
    ] {
        assert_eq!(anchor.as_str(), label);
        assert_eq!(FootOutputAnchor::parse(label), Some(anchor));
        near(anchor.tail_fraction(), fraction);
    }
    for invalid in ["", "ball", "Instep", "ANKLE", "toe"] {
        assert_eq!(FootOutputAnchor::parse(invalid), None);
    }

    let foot = BoneState::new(
        Point::new(0.1, 0.07, 0.0),
        Point::new(0.1, 0.0, -0.115),
        Rotation::IDENTITY,
    );
    assert_eq!(FootOutputAnchor::Ankle.position(&foot), foot.head);
    assert_eq!(
        FootOutputAnchor::Classic
            .position(&foot)
            .0
            .map(f32::to_bits),
        foot.tail.0.map(f32::to_bits)
    );
    assert_eq!(
        FootOutputAnchor::Classic.displacement_from_tail(&foot),
        Vector::ZERO
    );
    near(
        FootOutputAnchor::Instep
            .position(&foot)
            .distance(Point::new(0.1, 0.049, -0.0345)),
        0.0,
    );
    for anchor in [
        FootOutputAnchor::Instep,
        FootOutputAnchor::Ankle,
        FootOutputAnchor::Classic,
    ] {
        let from_disp = foot.tail + anchor.displacement_from_tail(&foot);
        near(from_disp.distance(anchor.position(&foot)), 0.0);
    }
}

#[test]
fn game_offsets_tag_5_round_trips_foot_anchor_and_legacy_tags_decode_as_classic() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(9876);

    for (anchor, expected_anchor_tag) in [
        (FootOutputAnchor::Instep, 1_u8),
        (FootOutputAnchor::Ankle, 2_u8),
    ] {
        let mut offsets = GameOffsets {
            enabled: true,
            arm_percent: 105,
            leg_percent: 112,
            shoulder_percent: 94,
            hip_percent: 86,
            elbow_shift: Metres(0.02),
            knee_shift: Metres(-0.03),
            chest_shift: Metres(0.04),
            proportions_enabled: true,
            points_enabled: false,
            foot_anchor: anchor,
            points: [BindingOffset::default(); GAME_OFFSET_BONES.len()],
            ..legacy_game_offsets()
        };
        offsets.points[1] = BindingOffset {
            up: Metres(0.01),
            forward: Metres(-0.02),
        };
        let legacy_tuple = (
            offsets.arm_percent,
            offsets.elbow_shift,
            offsets.leg_percent,
            offsets.knee_shift,
            offsets.chest_shift,
            offsets.shoulder_percent,
            offsets.hip_percent,
        );
        let bytes =
            bincode::encode_to_vec(Command::SetGameOffsets { offsets, epoch }, config).unwrap();
        let expected = bincode::encode_to_vec(
            (
                50_u32,
                5_u8,
                offsets.enabled,
                legacy_tuple,
                offsets.proportions_enabled,
                offsets.points_enabled,
                expected_anchor_tag,
                offsets.points,
                epoch,
            ),
            config,
        )
        .unwrap();
        assert_eq!(bytes, expected);

        let (decoded, used) = bincode::decode_from_slice::<Command, _>(&bytes, config).unwrap();
        assert_eq!(used, bytes.len());
        let Command::SetGameOffsets {
            offsets: actual,
            epoch: actual_epoch,
        } = decoded
        else {
            panic!("expected SetGameOffsets");
        };
        assert_eq!(actual, offsets);
        assert_eq!(actual_epoch, epoch);
    }

    // Tag 5 with anchor_tag = 0 decodes Classic, and out-of-range anchor tags fail cleanly.
    let points = [BindingOffset::default(); GAME_OFFSET_BONES.len()];
    let legacy_default = (
        100_u8,
        Metres(0.0),
        100_u8,
        Metres(0.0),
        Metres(0.0),
        100_u8,
        100_u8,
    );
    let tag5_classic = bincode::encode_to_vec(
        (5_u8, true, legacy_default, true, true, 0_u8, points),
        config,
    )
    .unwrap();
    let (decoded, used) =
        bincode::decode_from_slice::<GameOffsets, _>(&tag5_classic, config).unwrap();
    assert_eq!(used, tag5_classic.len());
    assert_eq!(decoded.foot_anchor, FootOutputAnchor::Classic);
    assert_eq!(decoded.torso_percent, 100);
    assert_eq!(decoded.ankle_height, Metres(0.0));
    assert_eq!(decoded.ankle_shift, Metres(0.0));
    assert!(decoded.enabled);

    let tag5_invalid = bincode::encode_to_vec(
        (5_u8, true, legacy_default, true, true, 3_u8, points),
        config,
    )
    .unwrap();
    assert!(bincode::decode_from_slice::<GameOffsets, _>(&tag5_invalid, config).is_err());

    // Legacy tags 0..=4 all decode foot_anchor as Classic and new proportions as neutral.
    let legacy_props = GameProportions {
        arm_percent: 95,
        elbow_shift: Metres(0.01),
        leg_percent: 110,
        knee_shift: Metres(-0.02),
        chest_shift: Metres(0.03),
        shoulder_percent: 92,
        hip_percent: 88,
        ..GameProportions::PHYSICAL_IDENTITY
    };
    let legacy_props_tuple = (
        legacy_props.arm_percent,
        legacy_props.elbow_shift,
        legacy_props.leg_percent,
        legacy_props.knee_shift,
        legacy_props.chest_shift,
        legacy_props.shoulder_percent,
        legacy_props.hip_percent,
    );
    let legacy_cases = [
        bincode::encode_to_vec((0_u8, points), config).unwrap(),
        bincode::encode_to_vec((1_u8, points), config).unwrap(),
        bincode::encode_to_vec((2_u8, true, 90_u8, points), config).unwrap(),
        bincode::encode_to_vec(
            (
                3_u8,
                true,
                90_u8,
                Metres(0.02),
                Metres(-0.01),
                true,
                false,
                points,
            ),
            config,
        )
        .unwrap(),
        bincode::encode_to_vec(
            (4_u8, true, legacy_props_tuple, false, true, points),
            config,
        )
        .unwrap(),
    ];
    for (tag, bytes) in legacy_cases.into_iter().enumerate() {
        let (decoded, used) = bincode::decode_from_slice::<GameOffsets, _>(&bytes, config).unwrap();
        assert_eq!(used, bytes.len(), "legacy tag {tag}");
        assert_eq!(
            decoded.foot_anchor,
            FootOutputAnchor::Classic,
            "legacy tag {tag} must decode Classic"
        );
        assert_eq!(decoded.torso_percent, 100);
        assert_eq!(decoded.ankle_height, Metres(0.0));
        assert_eq!(decoded.ankle_shift, Metres(0.0));
        if tag == 4 {
            assert_eq!(decoded.proportions(), legacy_props);
            assert!(!decoded.proportions_enabled);
            assert!(decoded.points_enabled);
        }
    }
}

#[test]
fn game_offsets_tag_7_keeps_avatar_choices_when_layers_are_disabled() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(2468);
    for (hip_anchor, ankle_mode) in [
        (HipOutputAnchor::Pelvis, AnkleOffsetMode::Skeleton),
        (HipOutputAnchor::Legs, AnkleOffsetMode::Tracker),
        (HipOutputAnchor::Waist, AnkleOffsetMode::Tracker),
    ] {
        let offsets = GameOffsets {
            hip_anchor,
            ankle_mode,
            proportions_enabled: false,
            points_enabled: false,
            foot_anchor: FootOutputAnchor::Classic,
            ..legacy_game_offsets()
        };
        let bytes =
            bincode::encode_to_vec(Command::SetGameOffsets { offsets, epoch }, config).unwrap();
        let legacy = (
            100_u8,
            Metres(0.0),
            100_u8,
            Metres(0.0),
            Metres(0.0),
            Metres(0.0),
            100_u8,
            Metres(0.0),
            100_u8,
            100_u8,
            hip_anchor,
            ankle_mode,
        );
        let expected = (
            50_u32,
            7_u8,
            false,
            legacy,
            false,
            false,
            0_u8,
            offsets.points,
            epoch,
        );
        assert_eq!(bytes, bincode::encode_to_vec(expected, config).unwrap());
        let (decoded, used) = bincode::decode_from_slice::<Command, _>(&bytes, config).unwrap();
        let Command::SetGameOffsets {
            offsets: actual,
            epoch: actual_epoch,
        } = decoded
        else {
            panic!("expected SetGameOffsets");
        };
        assert_eq!(actual, offsets);
        assert_eq!(actual_epoch, epoch);
        assert_eq!(used, bytes.len());
    }
}

#[test]
fn game_offsets_tag_8_preserves_independent_output_choices_and_epoch() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(2468);
    for (hip_anchor, chest_anchor, chest_rotation_percent, avatar_points) in [
        (
            HipOutputAnchor::Custom(23),
            ChestOutputAnchor::Upper,
            0,
            false,
        ),
        (HipOutputAnchor::Legs, ChestOutputAnchor::Center, 0, false),
        (HipOutputAnchor::Legs, ChestOutputAnchor::Upper, 100, false),
        (HipOutputAnchor::Legs, ChestOutputAnchor::Upper, 0, true),
        (
            HipOutputAnchor::Custom(81),
            ChestOutputAnchor::Lower,
            34,
            true,
        ),
    ] {
        let mut offsets = GameOffsets {
            hip_anchor,
            chest_anchor,
            chest_rotation_percent,
            avatar_points,
            points_enabled: false,
            proportions_enabled: false,
            ..GameOffsets::default()
        };
        offsets.points[7].forward = Metres(-0.15);
        assert!(offsets.is_valid());
        let bytes = bincode::encode_to_vec((offsets, epoch), config).unwrap();
        assert_eq!(bytes[0], 8);
        let (decoded, used) =
            bincode::decode_from_slice::<(GameOffsets, ProfileEpoch), _>(&bytes, config).unwrap();
        assert_eq!(decoded, (offsets, epoch));
        assert_eq!(used, bytes.len());
    }
    let defaults = GameOffsets::default();
    assert_eq!(defaults.chest_anchor, ChestOutputAnchor::Center);
    assert_eq!(defaults.chest_rotation_percent, 50);
    let bytes = bincode::encode_to_vec((defaults, epoch), config).unwrap();
    assert_eq!(bytes[0], 8);
    let (decoded, used) =
        bincode::decode_from_slice::<(GameOffsets, ProfileEpoch), _>(&bytes, config).unwrap();
    assert_eq!(decoded, (defaults, epoch));
    assert_eq!(used, bytes.len());
}

#[test]
fn game_offsets_validate_anchor_percentages_and_avatar_points() {
    for (value, anchor) in [
        (0, HipOutputAnchor::Legs),
        (1, HipOutputAnchor::Custom(1)),
        (50, HipOutputAnchor::Pelvis),
        (99, HipOutputAnchor::Custom(99)),
        (100, HipOutputAnchor::Waist),
    ] {
        assert_eq!(HipOutputAnchor::from_percent(value), Some(anchor));
        assert_eq!(anchor.percent(), value);
    }
    assert_eq!(HipOutputAnchor::from_percent(101), None);
    let config = bincode::config::standard();
    for offsets in [
        GameOffsets {
            hip_anchor: HipOutputAnchor::Custom(101),
            ..GameOffsets::default()
        },
        GameOffsets {
            chest_rotation_percent: 101,
            ..GameOffsets::default()
        },
    ] {
        assert!(!offsets.is_valid());
        let bytes = bincode::encode_to_vec(offsets, config).unwrap();
        assert!(bincode::decode_from_slice::<GameOffsets, _>(&bytes, config).is_err());
    }
    let mut points = GameOffsets::default().points;
    points[7].up = Metres(0.16);
    let avatar = GameAvatar {
        points: Some(points),
        ..GameAvatar::default()
    };
    assert!(!avatar.is_valid());
}

#[test]
fn game_offsets_tag_6_round_trips_torso_scale_and_ankle_offsets() {
    let config = bincode::config::standard();
    let epoch = ProfileEpoch(1357);
    for (anchor, expected_anchor_tag) in [
        (FootOutputAnchor::Classic, 0_u8),
        (FootOutputAnchor::Instep, 1_u8),
        (FootOutputAnchor::Ankle, 2_u8),
    ] {
        let mut offsets = GameOffsets {
            enabled: true,
            arm_percent: 104,
            leg_percent: 108,
            torso_percent: 86,
            shoulder_percent: 95,
            hip_percent: 88,
            elbow_shift: Metres(-0.01),
            knee_shift: Metres(0.02),
            ankle_height: Metres(0.045),
            ankle_shift: Metres(-0.025),
            hip_anchor: HipOutputAnchor::Legs,
            ankle_mode: AnkleOffsetMode::Skeleton,
            chest_shift: Metres(0.03),
            proportions_enabled: true,
            points_enabled: true,
            foot_anchor: anchor,
            ..legacy_game_offsets()
        };
        offsets.points[2] = BindingOffset {
            up: Metres(-0.02),
            forward: Metres(0.03),
        };
        let bytes =
            bincode::encode_to_vec(Command::SetGameOffsets { offsets, epoch }, config).unwrap();
        let expected = bincode::encode_to_vec(
            (
                50_u32,
                6_u8,
                offsets.enabled,
                (
                    offsets.arm_percent,
                    offsets.elbow_shift,
                    offsets.leg_percent,
                    offsets.knee_shift,
                    offsets.ankle_height,
                    offsets.ankle_shift,
                    offsets.torso_percent,
                    offsets.chest_shift,
                    offsets.shoulder_percent,
                    offsets.hip_percent,
                ),
                offsets.proportions_enabled,
                offsets.points_enabled,
                expected_anchor_tag,
                offsets.points,
                epoch,
            ),
            config,
        )
        .unwrap();
        assert_eq!(bytes, expected);
        let (decoded, used) = bincode::decode_from_slice::<Command, _>(&bytes, config).unwrap();
        assert_eq!(used, bytes.len());
        let Command::SetGameOffsets {
            offsets: actual,
            epoch: actual_epoch,
        } = decoded
        else {
            panic!("expected SetGameOffsets");
        };
        assert_eq!(actual, offsets);
        assert_eq!(actual_epoch, epoch);
    }
}
