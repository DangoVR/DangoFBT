use std::marker::PhantomData;

use dangofbt_domain::{BONE_COUNT, Bone, BoneState, Metres, Point, Rotation, Vector};

use crate::StagedSkeletonPose;
use crate::math;

pub(crate) fn t_pose() -> StagedSkeletonPose {
    use Bone::*;

    let mut bones = [BoneState {
        head: Point([0.0; 3], PhantomData),
        tail: Point([0.0; 3], PhantomData),
        length: Metres(0.0),
        rotation: Rotation::IDENTITY,
        geometric_orientation: Rotation::IDENTITY,
        output_orientation: Rotation::IDENTITY,
        linear_velocity: Vector([0.0; 3], PhantomData),
        angular_velocity: Vector([0.0; 3], PhantomData),
    }; BONE_COUNT];
    let quarter_turn = std::f32::consts::FRAC_1_SQRT_2;
    for bone in Bone::ALL {
        let mut head = bone
            .parent()
            .map_or([0.0, 1.583, 0.0], |parent| bones[parent.index()].tail.0);
        let length = match bone {
            Head => 0.0,
            Neck => 0.103,
            UpperChest => 0.16,
            LowerChest => 0.15,
            UpperWaist => 0.1,
            LowerWaist => 0.1,
            Hip => 0.04,
            LeftUpperLeg | RightUpperLeg => {
                head[0] += if bone == LeftUpperLeg { -0.115 } else { 0.115 };
                0.43
            }
            LeftLowerLeg | RightLowerLeg => 0.4,
            LeftFoot | RightFoot => 0.13,
            LeftShoulder | RightShoulder => 0.169,
            LeftUpperArm | RightUpperArm => 0.28,
            LeftLowerArm | RightLowerArm => 0.25,
            LeftHand | RightHand => 0.08,
            _ => 0.023,
        };
        let xyzw = if (LeftShoulder..=LeftHand).contains(&bone)
            || (LeftThumbMetacarpal..=LeftLittleDistal).contains(&bone)
        {
            [0.0, 0.0, -quarter_turn, quarter_turn]
        } else if (RightShoulder..=RightHand).contains(&bone)
            || (RightThumbMetacarpal..=RightLittleDistal).contains(&bone)
        {
            [0.0, 0.0, quarter_turn, quarter_turn]
        } else if matches!(bone, LeftFoot | RightFoot) || bone >= LeftBigToe {
            [quarter_turn, 0.0, 0.0, quarter_turn]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        };
        let orientation = Rotation::try_from_xyzw(xyzw).expect("unit fixture rotation");
        let offset = math::scale(math::rotation_columns(orientation.xyzw())[1], -length);
        let state = &mut bones[bone.index()];
        state.head.0 = head;
        state.tail.0 = math::add(head, offset);
        state.length = Metres(length);
        state.geometric_orientation = orientation;
        state.output_orientation = orientation;
    }
    StagedSkeletonPose {
        sequence: 1,
        bones,
        mounts: [None; BONE_COUNT],
    }
}
