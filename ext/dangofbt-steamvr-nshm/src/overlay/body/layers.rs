use dangofbt_domain::{
    Bone, BoneSpace, FallbackFrameMeta, GAME_OFFSET_BONES, GameOffsets, GameProportions, Point,
    PoseFrame, Rotation, SkeletonProportions, Vector, WorldSpace, game_pose,
};
use dangofbt_overlay::BodyFrame;
use serde::Deserialize;

use super::mm;

type Segment = [[i32; 3]; 2];
type Position = Point<WorldSpace>;

fn push_foot_segments(
    dst: &mut Vec<Segment>,
    head: Position,
    tail: Position,
    rotation: Rotation<BoneSpace, WorldSpace>,
    big_toe_tail: Option<Position>,
) -> Option<Segment> {
    if head == tail {
        return None;
    }
    let local = rotation.inverse().rotate_vector(tail - head);
    let drop = (-local.0[1]).max(0.0);
    let len = (-local.0[2]).max(0.0);
    let diagonal = [mm(head.0), mm(tail.0)];
    let outline = drop > 0.005 && len > 0.01;
    if outline {
        let heel = head + rotation.rotate_vector(Vector::new(0.0, -drop, 0.30 * len));
        dst.push([diagonal[0], mm(heel.0)]);
        dst.push([mm(heel.0), diagonal[1]]);
    } else {
        dst.push(diagonal);
    }
    if let Some(toe) = big_toe_tail
        && toe != tail
    {
        dst.push([diagonal[1], mm(toe.0)]);
    }
    outline.then_some(diagonal)
}

// SteamVR can run out of layers. Keep both leg chains and sole outlines ahead of detail.
fn push_tracked(dst: &mut Vec<Segment>, pose: &PoseFrame, span: impl Fn(Bone) -> [Position; 2]) {
    use Bone::*;
    let segment = |bone| {
        let [head, tail] = span(bone);
        (head != tail).then(|| [mm(head.0), mm(tail.0)])
    };
    dst.extend(
        [LeftUpperLeg, LeftLowerLeg, RightUpperLeg, RightLowerLeg]
            .into_iter()
            .filter_map(segment),
    );
    let diagonals = [(LeftFoot, LeftBigToe), (RightFoot, RightBigToe)].map(|(foot, toe)| {
        let [head, tail] = span(foot);
        let [base, tip] = span(toe);
        push_foot_segments(
            dst,
            head,
            tail,
            pose.bones[foot.index()].rotation,
            (base != tip).then_some(tip),
        )
    });
    dst.extend(
        [
            UpperChest,
            LowerChest,
            UpperWaist,
            LowerWaist,
            Hip,
            LeftUpperArm,
            LeftLowerArm,
            RightUpperArm,
            RightLowerArm,
        ]
        .into_iter()
        .filter_map(segment),
    );
    let center = mm(span(Hip)[1].0);
    for thigh in [LeftUpperLeg, RightUpperLeg] {
        dst.push([center, mm(span(thigh)[0].0)]);
    }
    dst.extend(
        [LeftShoulder, RightShoulder, LeftHand, RightHand, Neck, Head]
            .into_iter()
            .filter_map(segment),
    );
    dst.extend(diagonals.into_iter().flatten());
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
            push_tracked(&mut frame.segments, pose, |bone| {
                let b = &bones[bone.index()];
                [b.head, b.tail]
            });
        }
        if !self.uses_game() {
            return;
        }
        let proportions = if offsets.enabled && offsets.proportions_enabled {
            offsets.proportions()
        } else {
            GameProportions::PHYSICAL_IDENTITY
        };
        let game = game_pose(
            bones,
            meta.game_wrists.map(|w| w.map(|w| w.position)),
            meta.game_support,
            proportions,
        );
        if self.bindings {
            for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
                let state = game.output_reference(bones, slot, proportions);
                let base = if matches!(bone, LeftFoot | RightFoot) {
                    offsets.foot_anchor.position(&state)
                } else {
                    state.tail
                };
                let target = if offsets.enabled && offsets.points_enabled {
                    base + offsets.points[slot].displacement(&state)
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
        let mut spans = [[Position::ORIGIN; 2]; RightHand.index() + 1];
        for (bone, pair) in [UpperChest, LowerChest, UpperWaist, LowerWaist, Hip]
            .into_iter()
            .zip(spine.windows(2))
        {
            spans[bone.index()] = [pair[0], pair[1]];
        }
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
            spans[upper.index()] = [root, joint];
            spans[lower.index()] = [joint, end];
            if i < 2 {
                spans[[LeftShoulder, RightShoulder][i].index()] = [chest, root];
            } else {
                spans[[LeftFoot, RightFoot][i - 2].index()] = [end, game.points[i - 1].tail];
            }
        }
        push_tracked(&mut frame.game, pose, |bone| {
            let foot = match bone {
                LeftBigToe => LeftFoot,
                RightBigToe => RightFoot,
                _ => return spans[bone.index()],
            };
            // Keep the toe's lateral offset from the ball as the ankle moves.
            let delta = spans[foot.index()][1] - bones[foot.index()].tail;
            let toe = &bones[bone.index()];
            [toe.head + delta, toe.tail + delta]
        });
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
    let mut shifts = [[Vector::ZERO; 2]; dangofbt_domain::BONE_COUNT];
    for bone in Bone::ALL[..=RightHand.index()]
        .iter()
        .copied()
        .chain([LeftBigToe, RightBigToe])
    {
        let b = &pose.bones[bone.index()];
        let mut head = Vector::ZERO;
        if let Some(parent) = bone.parent() {
            head = shifts[parent.index()][1];
            if matches!(
                bone,
                LeftUpperLeg | RightUpperLeg | LeftBigToe | RightBigToe
            ) {
                let offset = proposed.head_offset(bone) - baseline.head_offset(bone);
                head = head
                    + pose.bones[parent.index()]
                        .rotation
                        .rotate_vector(offset.into_space());
            }
        }
        let delta = proposed.tail_offset(bone) - baseline.tail_offset(bone);
        shifts[bone.index()] = [head, head + b.rotation.rotate_vector(delta)];
    }
    push_tracked(&mut frame.game, pose, |bone| {
        let b = &pose.bones[bone.index()];
        let [head, tail] = shifts[bone.index()];
        [b.head + head, b.tail + tail]
    });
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

        let right_toe = mm(pose.bones[RightBigToe.index()].tail.0);
        for segment in [
            [left_ankle, left_heel],
            [left_heel, left_ball],
            [left_ball, left_toe],
            [right_ankle, right_heel],
            [right_heel, right_ball],
            [right_ball, right_toe],
        ] {
            assert!(frame.segments[..21].contains(&segment));
            assert!(
                frame.game[..21].contains(&segment),
                "game missing {segment:?}"
            );
        }
        assert_eq!(frame.game[..21], frame.segments[..21]);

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
    fn torso_bindings_follow_blended_axes_without_moving_either_skeleton() {
        use dangofbt_domain::{ChestOutputAnchor, HipOutputAnchor, Metres};

        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let yaw = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        for (bone, y, rotation) in [
            (Bone::UpperChest, 1.5, Rotation::IDENTITY),
            (Bone::LowerChest, 1.4, yaw),
            (Bone::UpperWaist, 1.3, Rotation::IDENTITY),
            (Bone::LowerWaist, 1.2, yaw),
            (Bone::Hip, 1.1, Rotation::IDENTITY),
        ] {
            pose.bones[bone.index()] = BoneState::new(
                Point::new(0.0, y, 0.0),
                Point::new(0.0, y - 0.1, 0.0),
                rotation,
            );
        }
        let layers = Layers {
            game: true,
            bindings: true,
            ..Default::default()
        };
        let mut offsets = GameOffsets {
            hip_anchor: HipOutputAnchor::Custom(75),
            chest_anchor: ChestOutputAnchor::Lower,
            chest_rotation_percent: 50,
            ..Default::default()
        };
        offsets.points[0].forward = Metres(0.1);
        offsets.points[5].forward = Metres(0.1);
        let mut frame = BodyFrame::default();
        let meta = FallbackFrameMeta::default();
        layers.project(&mut frame, &pose, &meta, &offsets);
        assert_eq!(frame.bindings[0], [0, 1000, 0]);
        assert_eq!(frame.bindings[5], [0, 1400, 0]);
        let physical = frame.segments.clone();
        let game = frame.game.clone();

        offsets.enabled = true;
        layers.project(&mut frame, &pose, &meta, &offsets);
        assert_eq!(frame.bindings[0], [-38, 1125, -92]);
        assert_eq!(frame.bindings[5], [-71, 1300, -71]);
        assert_eq!(frame.segments, physical);
        assert_eq!(frame.game, game);

        offsets.proportions_enabled = false;
        layers.project(&mut frame, &pose, &meta, &offsets);
        assert_eq!(frame.bindings[0], [0, 1000, -100]);
        assert_eq!(frame.bindings[5], [0, 1400, -100]);
    }

    #[test]
    fn bindings_layer_places_feet_at_selected_anchor_even_when_offsets_disabled() {
        use dangofbt_domain::{
            AnkleOffsetMode, BindingOffset, FootOutputAnchor, HipOutputAnchor, Metres,
        };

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
                hip_anchor: HipOutputAnchor::Pelvis,
                ankle_mode: AnkleOffsetMode::Tracker,
                ankle_height: Metres(0.04),
                ankle_shift: Metres(0.03),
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
            offsets.points_enabled = false;
            layers.project(&mut frame, &pose, &meta, &offsets);
            assert_eq!(frame.bindings[0], [0, 1000, 0]);
            let [x, y, z] = mm(anchor.position(&right_foot).0);
            assert_eq!(frame.bindings[2], [x - 30, y + 40, z]);

            offsets.proportions_enabled = false;
            offsets.points_enabled = true;
            layers.project(&mut frame, &pose, &meta, &offsets);
            assert_eq!(frame.bindings[0], [0, 900, 0]);
            let expected_left =
                anchor.position(&left_foot) + offsets.points[1].displacement(&left_foot);
            assert_eq!(frame.bindings[1], mm(expected_left.0));
            assert_eq!(frame.bindings[2], mm(anchor.position(&right_foot).0));
        }
    }
}
