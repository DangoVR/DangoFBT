use dangofbt_domain::{
    BONE_COUNT, BindingOffset, GAME_OFFSET_BONES, GameOffsets, PoseFrame, ProfileEpoch,
    RoutingOutput,
};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct GameRouting {
    epoch: ProfileEpoch,
    offsets: GameOffsets,
}

impl GameRouting {
    pub(crate) fn capture(core: &dangofbt_engine::TrackingCore) -> Self {
        let (epoch, offsets) = core.game_offsets();
        if offsets.enabled {
            Self { epoch, offsets }
        } else {
            Self::default()
        }
    }

    /// The caller owns a staged frame. Never move joints in the published physical pose.
    pub(crate) fn apply(
        &self,
        frame: &mut PoseFrame,
        routes: &[u8; BONE_COUNT],
        output: RoutingOutput,
    ) {
        let Self { epoch, offsets } = self;
        if !offsets.enabled || frame.profile_epoch != *epoch || output == RoutingOutput::Vmc {
            return;
        }
        for (bone, offset) in GAME_OFFSET_BONES.into_iter().zip(&offsets.points) {
            if routes[bone.index()] & output.bit() == 0 || *offset == BindingOffset::default() {
                continue;
            }
            let state = &mut frame.bones[bone.index()];
            let r = offset.displacement(state);
            state.tail = state.tail + r;
            state.linear_velocity = state.linear_velocity + state.angular_velocity.cross(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Bone, BoneState, Metres, MonoTime, Point, PoseTime, Revision, Vector};

    #[test]
    fn rotating_point_has_tangential_velocity_but_an_edit_is_not_motion() {
        let mut physical = PoseFrame {
            sequence: 17,
            profile_epoch: ProfileEpoch(3),
            topology_revision: Revision(2),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let knee = Bone::LeftUpperLeg.index();
        let mut routes = [0; BONE_COUNT];
        routes[knee] = RoutingOutput::Driver.bit() | RoutingOutput::Vmc.bit();
        let mut offsets = GameOffsets {
            enabled: true,
            ..Default::default()
        };
        offsets.points[3].up = Metres(0.04);
        offsets.points[1].forward = Metres(0.05);
        let game = GameRouting {
            epoch: physical.profile_epoch,
            offsets,
        };
        physical.bones[knee].linear_velocity = Vector::X;
        let mut still = physical;
        game.apply(&mut still, &routes, RoutingOutput::Driver);
        assert_eq!(still.bones[knee].linear_velocity, Vector::X);
        physical.bones[knee].angular_velocity = Vector::new(2.0, 0.0, 0.0);
        let mut shifted = physical;
        game.apply(&mut shifted, &routes, RoutingOutput::Driver);
        let mut expected = physical;
        expected.bones[knee].tail = Point::new(0.0, 0.04, 0.0);
        expected.bones[knee].linear_velocity = Vector::new(1.0, 0.0, 0.08);
        assert_eq!(shifted.bones, expected.bones);
        for output in [RoutingOutput::VrChat, RoutingOutput::Vmc] {
            let mut bypass = physical;
            game.apply(&mut bypass, &routes, output);
            assert_eq!(bypass.bones, physical.bones);
        }
        let mut previous = physical;
        previous.profile_epoch = ProfileEpoch(2);
        game.apply(&mut previous, &routes, RoutingOutput::Driver);
        assert_eq!(previous.bones, physical.bones);
    }
}
