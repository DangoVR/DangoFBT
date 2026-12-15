use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use slimevr_domain::{
    BONE_COUNT, Bone, BoneSpace, Point, Rotation, SkeletonProportions, Vector, WorldSpace,
};
use slimevr_protocol::solarxr::DriverBonePose;

/// OpenVR `VRBoneTransform_t`: homogeneous position in metres, quaternion in WXYZ order.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneTransform {
    pub position: [f32; 4],
    pub orientation: [f32; 4],
}

pub type HandSkeleton = [BoneTransform; 31];

type Local = Rotation<BoneSpace, BoneSpace>;
type Position = Point<WorldSpace>;

#[derive(Clone, Copy)]
struct Joint {
    pos: Position,
    rot: Rotation<BoneSpace, WorldSpace>,
}

impl Joint {
    fn decode(pose: &DriverBonePose) -> Option<(Self, Position)> {
        let [x, y, z] = pose.head?;
        let pos = Position::new(x, y, z);
        let [x, y, z] = pose.tail?;
        let tail = Position::new(x, y, z);
        let length_sq = (tail - pos).length_sq();
        let q = pose.rotation?;
        if !length_sq.is_finite()
            || length_sq == 0.0
            || q.iter().map(|c| c * c).sum::<f32>() <= f32::EPSILON
        {
            return None;
        }
        let rot = Rotation::try_from_xyzw(q).ok()?;
        Some((Self { pos, rot }, tail))
    }

    fn relative_to(self, parent: Self) -> Option<BoneTransform> {
        let inverse = parent.rot.inverse();
        let [x, y, z] = inverse.rotate_vector(self.pos - parent.pos).0;
        let [i, j, k, w] = (inverse * self.rot).xyzw();
        [x, y, z]
            .into_iter()
            .all(f32::is_finite)
            .then_some(BoneTransform {
                position: [x, y, z, 1.0],
                orientation: [w, i, j, k],
            })
    }
}

/// `/pose/raw` is the hand's world-space head and unadjusted rotation.
pub(crate) fn hand_skeleton(hand: Bone, bones: &[DriverBonePose]) -> Option<HandSkeleton> {
    // OpenVR fingers extend along +X on the left and -X on the right. Both curl around +Z.
    let s = FRAC_1_SQRT_2;
    let finger_axes = Local::try_from_xyzw(match hand {
        Bone::LeftHand => [0.0, 0.0, -s, s],
        Bone::RightHand => [s, s, 0.0, 0.0],
        _ => return None,
    })
    .ok()?;
    let mut poses = [None; BONE_COUNT];
    for pose in bones {
        if pose.bone.region() == hand.region() && poses[pose.bone.index()].replace(pose).is_some() {
            return None;
        }
    }
    let (root, _) = Joint::decode(poses[hand.index()]?)?;
    // Valve's FBX wrist has +Z toward the fingertips and -X toward the left palm.
    let wrist = Joint {
        pos: root.pos,
        rot: root.rot * Local::try_from_xyzw([0.0, s, -s, 0.0]).ok()?,
    };
    let mut out = [BoneTransform {
        position: [0.0, 0.0, 0.0, 1.0],
        orientation: [1.0, 0.0, 0.0, 0.0],
    }; 31];
    out[1] = wrist.relative_to(root)?;
    let mut index = 2;
    for (digit, &first) in hand.children().iter().enumerate() {
        let mut parent = wrist;
        let axes = if digit == 0 {
            // Thumb flexion is about anatomical -X, and its rest offset is oblique.
            let direction = SkeletonProportions::DEFAULT.tail_offset(first);
            Local::from_two_vectors(Vector::Y.scale(-1.0), direction)
                * finger_axes
                * Local::from_axis_angle(Vector::X, FRAC_PI_2)
        } else {
            // The solver has no separate carpal joint. Split the wrist-to-knuckle ray at the palm base.
            let [x, y, z] = poses[first.index()]?.head?;
            let knuckle = Position::new(x, y, z);
            let ray = root.rot.inverse().rotate_vector(knuckle - root.pos);
            if ray == Vector::ZERO {
                return None;
            }
            let metacarpal = Joint {
                pos: root.pos.lerp(knuckle, 0.25),
                rot: root.rot * Local::from_two_vectors(Vector::Y.scale(-1.0), ray) * finger_axes,
            };
            out[index] = metacarpal.relative_to(wrist)?;
            index += 1;
            parent = metacarpal;
            finger_axes
        };
        let mut bone = first;
        loop {
            let (mut joint, tail) = Joint::decode(poses[bone.index()]?)?;
            joint.rot = joint.rot * axes;
            out[index] = joint.relative_to(parent)?;
            index += 1;
            let Some(&next) = bone.children().first() else {
                // Aux is the distal knuckle relative to root, not the tip or a child of the wrist.
                out[26 + digit] = joint.relative_to(root)?;
                out[index] = Joint { pos: tail, ..joint }.relative_to(joint)?;
                index += 1;
                break;
            };
            parent = joint;
            bone = next;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(hand: Bone, curl: f32) -> Vec<DriverBonePose> {
        let proportions = SkeletonProportions::DEFAULT;
        let wrist = Position::new(0.2, 1.1, -0.4);
        let rotation = Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(0.4, -0.9, 0.6);
        let mut poses = Vec::new();
        let mut push = |bone: Bone, head: Position, rot: Rotation<BoneSpace, WorldSpace>| {
            let tail = head + rot.rotate_vector(proportions.tail_offset(bone));
            poses.push(DriverBonePose {
                bone,
                head: Some(head.0),
                tail: Some(tail.0),
                rotation: Some(rot.xyzw()),
                length: None,
                orientation: None,
                linear_velocity: None,
                angular_velocity: None,
            });
            tail
        };
        let palm = push(hand, wrist, rotation);
        for (digit, &first) in hand.children().iter().enumerate() {
            let mut head =
                palm + rotation.rotate_vector(proportions.head_offset(first).into_space());
            let axis = if digit == 0 {
                Vector::X.scale(-1.0)
            } else if hand == Bone::LeftHand {
                Vector::Z
            } else {
                Vector::Z.scale(-1.0)
            };
            let mut rot = rotation;
            let mut bone = first;
            loop {
                rot = rot * Local::from_axis_angle(axis, curl);
                head = push(bone, head, rot);
                let Some(&next) = bone.children().first() else {
                    break;
                };
                bone = next;
            }
        }
        poses
    }

    fn compose(parent: Joint, transform: BoneTransform) -> Joint {
        let [x, y, z, h] = transform.position;
        assert_eq!(h, 1.0);
        let [w, i, j, k] = transform.orientation;
        assert!((w * w + i * i + j * j + k * k - 1.0).abs() < 1e-5);
        Joint {
            pos: parent.pos + parent.rot.rotate_vector(Vector::new(x, y, z)),
            rot: parent.rot * Local::try_from_xyzw([i, j, k, w]).unwrap(),
        }
    }

    #[test]
    fn parent_space_reconstructs_all_knuckles_tips_and_root_relative_aux() {
        for hand in [Bone::LeftHand, Bone::RightHand] {
            let mut poses = sample(hand, 0.9);
            let (root, _) = Joint::decode(&poses[0]).unwrap();
            poses.reverse();
            let skeleton = hand_skeleton(hand, &poses).unwrap();
            poses.reverse();
            assert_eq!(skeleton[0].position, [0.0, 0.0, 0.0, 1.0]);
            assert_eq!(skeleton[0].orientation, [1.0, 0.0, 0.0, 0.0]);
            let wrist = compose(root, skeleton[1]);
            assert!(
                wrist
                    .rot
                    .rotate_vector(Vector::Z)
                    .distance(root.rot.rotate_vector(Vector::Y.scale(-1.0)))
                    < 1e-5
            );
            for (digit, start) in [2, 7, 12, 17, 22].into_iter().enumerate() {
                let mut joint = if digit == 0 {
                    wrist
                } else {
                    compose(wrist, skeleton[start - 1])
                };
                for offset in 0..3 {
                    let (expected, tail) = Joint::decode(&poses[1 + 3 * digit + offset]).unwrap();
                    joint = compose(joint, skeleton[start + offset]);
                    assert!(joint.pos.distance(expected.pos) < 1e-5);
                    let forward = if hand == Bone::LeftHand {
                        Vector::X
                    } else {
                        Vector::X.scale(-1.0)
                    };
                    assert!(
                        joint
                            .rot
                            .rotate_vector(forward)
                            .distance((tail - expected.pos).normalize_or_zero())
                            < 1e-5
                    );
                    if offset == 2 {
                        let tip = compose(joint, skeleton[start + 3]);
                        assert!(tip.pos.distance(tail) < 1e-5);
                        let aux = compose(root, skeleton[26 + digit]);
                        assert!(aux.pos.distance(joint.pos) < 1e-5);
                        assert!(aux.rot.angle_between(joint.rot) < 0.002);
                    }
                }
            }
        }
    }

    #[test]
    fn mirrored_fists_share_positive_local_z_flexion() {
        for (hand, sign) in [(Bone::LeftHand, 1.0), (Bone::RightHand, -1.0)] {
            let open = hand_skeleton(hand, &sample(hand, 0.0)).unwrap();
            let fist = hand_skeleton(hand, &sample(hand, FRAC_PI_2)).unwrap();
            for index in [3, 4, 8, 9, 13, 14, 18, 19, 23, 24] {
                assert!(open[index].position[0] * sign > 0.0);
                assert!(open[index].orientation[0].abs() > 0.999);
                let [w, _, _, z] = fist[index].orientation;
                assert!(w * z > 0.49);
            }
        }
    }

    #[test]
    fn incomplete_or_corrupt_hand_is_not_submitted() {
        let hand = Bone::LeftHand;
        let mut poses = sample(hand, 0.0);
        assert!(hand_skeleton(Bone::LeftFoot, &poses).is_none());
        assert!(hand_skeleton(Bone::RightHand, &poses).is_none());
        assert!(hand_skeleton(hand, &poses[1..]).is_none());
        assert!(hand_skeleton(hand, &poses[..15]).is_none());
        let valid = poses[3];
        for bad in [None, Some([0.0; 4]), Some([f32::NAN; 4])] {
            poses[3].rotation = bad;
            assert!(hand_skeleton(hand, &poses).is_none());
        }
        poses[3] = valid;
        for bad in [None, valid.head, Some([f32::INFINITY; 3])] {
            poses[3].tail = bad;
            assert!(hand_skeleton(hand, &poses).is_none());
        }
    }
}
