use dangofbt_domain::{
    Bone, FallbackFrameMeta, GameOffsets, PoseFrame, SkeletonProportions, Vector, game_pose,
};
use dangofbt_overlay::BodyFrame;
use serde::Deserialize;

use super::mm;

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
                if b.head != b.tail {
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
            for (state, point) in game.points.iter().zip(&offsets.points) {
                let target = if offsets.enabled && offsets.points_enabled {
                    point.position(state)
                } else {
                    state.tail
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
                frame.game.push([mm(end.0), mm(game.points[i - 1].tail.0)]);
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
        if head != tail {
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
            [[20, 360, 130], [20, 290, 15]],
            [[0, 1850, 200], [320, 1850, 200]],
            [[320, 1570, 200], [320, 1497, 200]],
            [[200, 1250, 0], [200, 1177, 0]],
        ] {
            assert!(frame.game.contains(&segment), "{segment:?}");
        }
        assert!(frame.segments.contains(&[[0, 1304, 0], [0, 1304, 115]]));
    }
}
