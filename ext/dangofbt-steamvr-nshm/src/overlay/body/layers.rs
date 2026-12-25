use dangofbt_domain::{
    Bone, BoneSpace, FallbackFrameMeta, GAME_OFFSET_BONES, GameOffsets, Point, PoseFrame, Rotation,
    SkeletonProportions, Vector, WorldSpace, game_pose,
};
use dangofbt_overlay::BodyFrame;
use serde::Deserialize;

use super::mm;

fn big_toe(bone: Bone) -> Option<Bone> {
    match bone {
        Bone::LeftFoot => Some(Bone::LeftBigToe),
        Bone::RightFoot => Some(Bone::RightBigToe),
        _ => None,
    }
}

fn push_foot_segments(
    dst: &mut Vec<[[i32; 3]; 2]>,
    head: Point<WorldSpace>,
    tail: Point<WorldSpace>,
    rotation: Rotation<BoneSpace, WorldSpace>,
    big_toe_tail: Option<Point<WorldSpace>>,
) {
    if head == tail {
        return;
    }
    let local = rotation.inverse().rotate_vector(tail - head);
    let drop = (-local.0[1]).max(0.0);
    let len = (-local.0[2]).max(0.0);
    if drop > 0.005 && len > 0.01 {
        let heel = head + rotation.rotate_vector(Vector::new(0.0, -drop, 0.30 * len));
        dst.push([mm(head.0), mm(heel.0)]);
        dst.push([mm(heel.0), mm(tail.0)]);
    }
    dst.push([mm(head.0), mm(tail.0)]);
    if let Some(toe) = big_toe_tail
        && toe != tail
    {
        dst.push([mm(tail.0), mm(toe.0)]);
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(super) struct Layers {
    pub(super) physical: bool,
    game: bool,
    bindings: bool,
    #[serde(default)]
    pub(super) preview: bool,
}

impl Default for Layers {
    fn default() -> Self {
        Self {
            physical: true,
            game: false,
            bindings: false,
            preview: false,
        }
    }
}

impl Layers {
    pub(super) fn uses_game(self) -> bool {
        self.game || self.bindings
    }

    pub(super) fn project(
        self,
        frame: &mut BodyFrame,
        pose: &PoseFrame,
        meta: &FallbackFrameMeta,
        offsets: &GameOffsets,
    ) {
        use Bone::*;
        let bones = &pose.bones;
        frame.segments.clear();
        frame.game.clear();
        frame.bindings.clear();
        if self.physical {
            for bone in Bone::ALL.into_iter().take_while(|&b| b <= RightHand) {
                let b = &bones[bone.index()];
                if let Some(toe_bone) = big_toe(bone) {
                    let toe = &bones[toe_bone.index()];
                    push_foot_segments(
                        &mut frame.segments,
                        b.head,
                        b.tail,
                        b.rotation,
                        (toe.head != toe.tail).then_some(toe.tail),
                    );
                } else if b.head != b.tail {
                    frame.segments.push([mm(b.head.0), mm(b.tail.0)]);
                }
                if matches!(bone, LeftUpperLeg | RightUpperLeg) {
                    frame
                        .segments
                        .push([mm(bones[Hip.index()].tail.0), mm(b.head.0)]);
                }
            }
        }
        if !self.uses_game() {
            return;
        }
        let game = game_pose(
            bones,
            meta.game_wrists.map(|w| w.map(|w| w.position)),
            meta.game_support,
            if offsets.enabled && offsets.proportions_enabled {
                offsets.proportions()
            } else {
                Default::default()
            },
        );
        if self.bindings {
            for ((bone, state), point) in GAME_OFFSET_BONES
                .into_iter()
                .zip(&game.points)
                .zip(&offsets.points)
            {
                let base = if matches!(bone, LeftFoot | RightFoot) {
                    offsets.foot_anchor.position(state)
                } else {
                    state.tail
                };
                let target = if offsets.enabled && offsets.points_enabled {
                    base + point.displacement(state)
                } else {
                    base
                };
                frame.bindings.push(mm(target.0));
            }
        }
        if !self.game {
            return;
        }
        let chest = bones[UpperChest.index()].head;
        let spine = game.spine.unwrap_or_else(|| {
            [
                chest,
                bones[UpperChest.index()].tail,
                bones[LowerChest.index()].tail,
                bones[UpperWaist.index()].tail,
                bones[LowerWaist.index()].tail,
                bones[Hip.index()].tail,
            ]
        });
        for pair in spine.windows(2) {
            frame.game.push([mm(pair[0].0), mm(pair[1].0)]);
        }
        let mut links = [[[0; 3]; 2]; 4];
        for (i, (upper, lower)) in [
            (LeftUpperArm, LeftLowerArm),
            (RightUpperArm, RightLowerArm),
            (LeftUpperLeg, LeftLowerLeg),
            (RightUpperLeg, RightLowerLeg),
        ]
        .into_iter()
        .enumerate()
        {
            let [root, joint, end] = match game.limbs[i] {
                Ok(Some(chain)) => chain,
                _ => {
                    let b = &bones[upper.index()];
                    [b.head, b.tail, bones[lower.index()].tail]
                }
            };
            frame.game.push([mm(root.0), mm(joint.0)]);
            frame.game.push([mm(joint.0), mm(end.0)]);
            let anchor = if i < 2 {
                chest
            } else {
                let foot = &game.points[i - 1];
                let toe = &bones[if i == 2 { LeftBigToe } else { RightBigToe }.index()];
                let big_toe_tail =
                    (toe.head != toe.tail).then(|| foot.tail + (toe.tail - toe.head));
                push_foot_segments(&mut frame.game, end, foot.tail, foot.rotation, big_toe_tail);
                game.points[0].tail
            };
            links[i] = [mm(anchor.0), mm(root.0)];
        }
        frame.game.extend(links);
    }
}

pub(super) fn project_preview(
    frame: &mut BodyFrame,
    pose: &PoseFrame,
    baseline: &SkeletonProportions,
    proposed: &SkeletonProportions,
) {
    use Bone::*;
    frame.game.clear();
    // Propagate only FK deltas so unchanged joints retain their solved positions exactly.
    let mut shifts = [Vector::ZERO; RightHand.index() + 1];
    for &bone in &Bone::ALL[..shifts.len()] {
        let b = &pose.bones[bone.index()];
        let mut shift = bone.parent().map_or(Vector::ZERO, |p| shifts[p.index()]);
        let hip_link = matches!(bone, LeftUpperLeg | RightUpperLeg);
        if hip_link {
            let hip = &pose.bones[Hip.index()];
            let offset = proposed.head_offset(bone) - baseline.head_offset(bone);
            shift = shift + hip.rotation.rotate_vector(offset.into_space());
        }
        let head = b.head + shift;
        let delta = proposed.tail_offset(bone) - baseline.tail_offset(bone);
        shifts[bone.index()] = shift + b.rotation.rotate_vector(delta);
        let tail = b.tail + shifts[bone.index()];
        if let Some(toe_bone) = big_toe(bone) {
            let toe = &pose.bones[toe_bone.index()];
            let big_toe_tail = (toe.head != toe.tail).then(|| {
                let head_delta =
                    (proposed.head_offset(toe_bone) - baseline.head_offset(toe_bone)).into_space();
                let tail_delta = proposed.tail_offset(toe_bone) - baseline.tail_offset(toe_bone);
                toe.tail
                    + shifts[bone.index()]
                    + b.rotation.rotate_vector(head_delta)
                    + toe.rotation.rotate_vector(tail_delta)
            });
            push_foot_segments(&mut frame.game, head, tail, b.rotation, big_toe_tail);
        } else if head != tail {
            frame.game.push([mm(head.0), mm(tail.0)]);
        }
        if hip_link {
            let center = pose.bones[Hip.index()].tail + shifts[Hip.index()];
            frame.game.push([mm(center.0), mm(head.0)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{
        BONE_COUNT, BoneState, MonoTime, Point, PoseTime, ProfileEpoch, Revision, Rotation,
    };
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn preview_moves_distal_joints_in_their_solved_frames() {
        use Bone::*;
        let baseline = SkeletonProportions::DEFAULT;
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let yaw = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        let root = Point::new(0.0, 2.0, 0.0);
        for &bone in &Bone::ALL[..=RightHand.index()] {
            let head = bone.parent().map_or(root, |p| {
                let parent = &pose.bones[p.index()];
                let offset = baseline.head_offset(bone).into_space();
                parent.tail + parent.rotation.rotate_vector(offset)
            });
            let rotation = match bone {
                Hip | LeftShoulder | LeftLowerLeg => yaw,
                LeftUpperArm => Rotation::from_axis_angle(Vector::Z, FRAC_PI_2),
                _ => Rotation::IDENTITY,
            };
            let tail = head + rotation.rotate_vector(baseline.tail_offset(bone));
            pose.bones[bone.index()] = BoneState::new(head, tail, rotation);
        }
        let mut frame = BodyFrame::default();
        Layers::default().project(&mut frame, &pose, &Default::default(), &Default::default());
        project_preview(&mut frame, &pose, &baseline, &baseline);
        assert_eq!(frame.game, frame.segments);

        let proposed = SkeletonProportions {
            upper_chest: 0.18,
            lower_chest: 0.18,
            upper_waist: 0.11,
            lower_waist: 0.11,
            hip: 0.06,
            hips_width: 0.26,
            shoulders_width: 0.4,
            upper_arm: 0.32,
            lower_arm: 0.28,
            upper_leg: 0.44,
            lower_leg: 0.46,
            ..baseline
        };
        project_preview(&mut frame, &pose, &baseline, &proposed);
        assert_eq!(frame.game.len(), frame.segments.len());
        for segment in [
            [[0, 2000, 0], [0, 1900, 0]],
            [[0, 1260, 0], [0, 1260, 130]],
            [[0, 1260, 0], [0, 1260, -130]],
            [[0, 820, 130], [20, 360, 130]],
            [[20, 360, 130], [20, 290, 165]],
            [[20, 290, 165], [20, 290, 15]],
            [[20, 360, 130], [20, 290, 15]],
            [[0, 1850, 200], [320, 1850, 200]],
            [[320, 1570, 200], [320, 1497, 200]],
            [[200, 1250, 0], [200, 1177, 0]],
        ] {
            assert!(frame.game.contains(&segment), "{segment:?}");
        }
        assert!(frame.segments.contains(&[[0, 1304, 0], [0, 1304, 115]]));
    }

    #[test]
    fn standing_foot_renders_level_sole_and_toe_across_all_layers() {
        use Bone::*;
        let baseline = SkeletonProportions::DEFAULT;
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let yaw = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        let root = Point::new(0.0, 1.5, 0.0);
        for &bone in &Bone::ALL {
            let head = bone.parent().map_or(root, |p| {
                let parent = &pose.bones[p.index()];
                let offset = baseline.head_offset(bone).into_space();
                parent.tail + parent.rotation.rotate_vector(offset)
            });
            let rotation = match bone {
                RightFoot | RightBigToe => yaw,
                _ => Rotation::IDENTITY,
            };
            let tail = head + rotation.rotate_vector(baseline.tail_offset(bone));
            pose.bones[bone.index()] = BoneState::new(head, tail, rotation);
        }
        // Shift the entire pose vertically so the standing left foot rests exactly on floor y = 0.
        let floor_shift = Vector::new(0.0, -pose.bones[LeftFoot.index()].tail.0[1], 0.0);
        for bone in &mut pose.bones {
            bone.head = bone.head + floor_shift;
            bone.tail = bone.tail + floor_shift;
        }
        let left_ankle = mm(pose.bones[LeftFoot.index()].head.0);
        let left_ball = mm(pose.bones[LeftFoot.index()].tail.0);
        let left_toe = mm(pose.bones[LeftBigToe.index()].tail.0);
        let left_heel = [
            left_ankle[0],
            0,
            left_ankle[2] + (0.30 * baseline.foot_length * 1000.0).round() as i32,
        ];
        assert_eq!(left_ball[1], 0);
        assert_eq!(left_toe[1], 0);

        let right_ankle = mm(pose.bones[RightFoot.index()].head.0);
        let right_ball = mm(pose.bones[RightFoot.index()].tail.0);
        let right_heel = [
            right_ankle[0] + (0.30 * baseline.foot_length * 1000.0).round() as i32,
            0,
            right_ankle[2],
        ];
        assert_eq!(right_ball[1], 0);

        // Physical + game layers.
        let mut frame = BodyFrame::default();
        Layers {
            physical: true,
            game: true,
            bindings: true,
            preview: false,
        }
        .project(&mut frame, &pose, &Default::default(), &Default::default());
        // The default head has zero length and contributes no segment.
        assert_eq!(frame.segments.len(), 20 + 2 + 2 * 3);
        assert_eq!(frame.game.len(), 5 + 4 * 3 + 2 * 4);
        assert_eq!(frame.bindings.len(), GAME_OFFSET_BONES.len());

        for segment in [
            [left_ankle, left_heel],
            [left_heel, left_ball],
            [left_ankle, left_ball],
            [left_ball, left_toe],
            [right_ankle, right_heel],
            [right_heel, right_ball],
            [right_ankle, right_ball],
        ] {
            assert!(
                frame.segments.contains(&segment),
                "physical missing {segment:?}"
            );
        }

        let left_game_toe = mm((pose.bones[LeftFoot.index()].tail
            + (pose.bones[LeftBigToe.index()].tail - pose.bones[LeftBigToe.index()].head))
            .0);
        assert_eq!(left_game_toe[1], 0);
        for segment in [
            [left_ankle, left_heel],
            [left_heel, left_ball],
            [left_ankle, left_ball],
            [left_ball, left_game_toe],
            [right_ankle, right_heel],
            [right_heel, right_ball],
            [right_ankle, right_ball],
        ] {
            assert!(frame.game.contains(&segment), "game missing {segment:?}");
        }

        // Preview layer parity with unchanged baseline (including toes), plus foot_shift delta.
        Layers::default().project(&mut frame, &pose, &Default::default(), &Default::default());
        project_preview(&mut frame, &pose, &baseline, &baseline);
        assert!(frame.bindings.is_empty());
        assert_eq!(frame.game, frame.segments);

        let proposed = SkeletonProportions {
            foot_shift: baseline.foot_shift + 0.03,
            ..baseline
        };
        project_preview(&mut frame, &pose, &baseline, &proposed);
        let shifted = |p: [i32; 3]| [p[0], p[1], p[2] - 30];
        for segment in [
            [shifted(left_ankle), shifted(left_heel)],
            [shifted(left_heel), shifted(left_ball)],
            [shifted(left_ankle), shifted(left_ball)],
            [shifted(left_ball), shifted(left_toe)],
        ] {
            assert!(frame.game.contains(&segment), "preview missing {segment:?}");
        }
    }

    #[test]
    fn bindings_layer_places_feet_at_selected_anchor_even_when_offsets_disabled() {
        use dangofbt_domain::{BindingOffset, FootOutputAnchor, Metres};

        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let foot_rot = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        let left_foot = BoneState::new(
            Point::new(-0.1, 0.08, 0.0),
            Point::new(-0.1, 0.0, -0.12),
            Rotation::IDENTITY,
        );
        let right_foot = BoneState::new(
            Point::new(0.1, 0.08, 0.0),
            Point::new(0.1, 0.0, -0.12),
            foot_rot,
        );
        pose.bones[Bone::LeftFoot.index()] = left_foot;
        pose.bones[Bone::RightFoot.index()] = right_foot;
        pose.bones[Bone::Hip.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.9, 0.0),
            Rotation::IDENTITY,
        );

        let layers = Layers {
            physical: false,
            game: false,
            bindings: true,
            preview: false,
        };
        let meta = FallbackFrameMeta::default();
        let mut frame = BodyFrame::default();

        for anchor in [
            FootOutputAnchor::Instep,
            FootOutputAnchor::Ankle,
            FootOutputAnchor::Classic,
        ] {
            let mut offsets = GameOffsets {
                enabled: false,
                foot_anchor: anchor,
                ..GameOffsets::default()
            };
            offsets.points[1] = BindingOffset {
                up: Metres(0.05),
                forward: Metres(-0.02),
            };
            layers.project(&mut frame, &pose, &meta, &offsets);
            assert_eq!(frame.bindings.len(), GAME_OFFSET_BONES.len());
            assert_eq!(frame.bindings[0], mm(pose.bones[Bone::Hip.index()].tail.0));
            assert_eq!(frame.bindings[1], mm(anchor.position(&left_foot).0));
            assert_eq!(frame.bindings[2], mm(anchor.position(&right_foot).0));

            offsets.enabled = true;
            layers.project(&mut frame, &pose, &meta, &offsets);
            let expected_left =
                anchor.position(&left_foot) + offsets.points[1].displacement(&left_foot);
            assert_eq!(frame.bindings[1], mm(expected_left.0));
            assert_eq!(frame.bindings[2], mm(anchor.position(&right_foot).0));
        }
    }
}
