use dangofbt_domain::{Bone, FallbackFrameMeta, GameOffsets, PoseFrame, game_pose};
use dangofbt_overlay::BodyFrame;
use serde::Deserialize;

use super::mm;

#[derive(Debug, Clone, Copy, Deserialize)]
pub(super) struct Layers {
    pub(super) physical: bool,
    game: bool,
    bindings: bool,
}

impl Default for Layers {
    fn default() -> Self {
        Self {
            physical: true,
            game: false,
            bindings: false,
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
