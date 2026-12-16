use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, Point, Rotation, SkeletonProportions, Vector, WorldSpace,
};
use dangofbt_protocol::solarxr::DriverBonePose;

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
        [x, y, z]
            .into_iter()
            .all(f32::is_finite)
            .then(|| BoneTransform {
                position: [x, y, z, 1.0],
                orientation: wxyz(inverse * self.rot),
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

impl BoneTransform {
    fn rotation(self) -> Option<Local> {
        let [w, x, y, z] = self.orientation;
        let norm_sq = w * w + x * x + y * y + z * z;
        if !(0.99..=1.01).contains(&norm_sq) || !self.position.into_iter().all(f32::is_finite) {
            return None;
        }
        Local::try_from_xyzw([x, y, z, w]).ok()
    }

    fn offset(self) -> Vector<BoneSpace> {
        let [x, y, z, _] = self.position;
        Vector::new(x, y, z)
    }
}

fn wxyz(rotation: Local) -> [f32; 4] {
    let [x, y, z, w] = rotation.xyzw();
    [w, x, y, z]
}

fn plausible_hinge(local: Local, thumb: bool) -> bool {
    // OpenVR curls both hands about +Z. The oblique thumb rest frame adds up to 4° of swing.
    let (max_bend, max_swing) = if thumb {
        (100_f32, 7_f32)
    } else {
        (110_f32, 3_f32)
    };
    let [x, y, z, w] = local.xyzw();
    let bend = z * w.signum();
    x * x + y * y <= (0.5 * max_swing.to_radians()).sin().powi(2)
        && bend >= -2.5_f32.to_radians().tan() * w.abs()
        && bend <= (0.5 * max_bend.to_radians()).tan() * w.abs()
}

fn mix_hand(coverage: u16, solved: &HandSkeleton, native: &HandSkeleton) -> Option<HandSkeleton> {
    if coverage & 0x7fff == 0 {
        return None;
    }
    solved[0].rotation()?;
    solved[1].rotation()?;
    native[0].rotation()?;
    let wrist = native[1].rotation()?;
    let mut out = *native;
    for (digit, start) in [2, 7, 12, 17, 22].into_iter().enumerate() {
        // Slot zero is the wrist for the thumb and the native metacarpal for long fingers.
        let mut target = [Local::IDENTITY; 4];
        let mut merged = [Local::IDENTITY; 4];
        let base = if digit == 0 { start } else { start - 1 };
        let mask = (coverage >> (3 * digit)) & 7;
        let mut gap = 1;
        for index in base..=start + 3 {
            let estimate = solved[index].rotation()?;
            let local = native[index]
                .rotation()
                .filter(|_| index == base || native[index].offset() != Vector::ZERO)
                .unwrap_or_else(|| {
                    out[index] = solved[index];
                    estimate
                });
            if index == start + 3 {
                break;
            }
            if index < start {
                target[0] = estimate;
                merged[0] = local;
                continue;
            }
            let slot = index + 1 - start;
            target[slot] = target[slot - 1] * estimate;
            if mask & (1 << (slot - 1)) == 0 {
                merged[slot] = merged[slot - 1] * local;
                continue;
            }

            // Walk back only until the native chain can reach the wrist-relative IMU pose.
            let mut child = slot;
            loop {
                merged[child] = target[child];
                let relative = merged[child - 1].inverse() * target[child];
                let bone = start + child - 1;
                if child == gap || plausible_hinge(relative, digit == 0) {
                    out[bone].orientation = wxyz(relative);
                    break;
                }
                out[bone].orientation = solved[bone].orientation;
                child -= 1;
            }
            gap = slot + 1;
        }
        let mut position = if base < start {
            out[base].offset()
        } else {
            Vector::ZERO
        };
        for (parent, joint) in merged.iter().zip(&out[start..start + 3]) {
            position = position + parent.rotate_vector(joint.offset());
        }
        let [x, y, z] = (native[1].offset() + wrist.rotate_vector(position)).0;
        out[26 + digit] = BoneTransform {
            position: [x, y, z, 1.0],
            orientation: wxyz(wrist * merged[3]),
        };
    }
    Some(out)
}

/// Returns 1 on fusion, or 0 without writing if the native sample should pass through.
///
/// # Safety
/// Non-null pointers must address disjoint, aligned arrays of 31 transforms. Both
/// inputs must be initialized and readable, and the output exclusively writable.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn dangofbt_driver_mix_hand(
    coverage: u16,
    measured: *const BoneTransform,
    native_bones: *const BoneTransform,
    out_bones: *mut BoneTransform,
) -> u8 {
    if measured.is_null() || native_bones.is_null() || out_bones.is_null() {
        return 0;
    }
    // SAFETY: Both non-null input arrays are readable for the duration of this call.
    let (solved, native) = unsafe {
        (
            &*measured.cast::<HandSkeleton>(),
            &*native_bones.cast::<HandSkeleton>(),
        )
    };
    let Some(mixed) = mix_hand(coverage, solved, native) else {
        return 0;
    };
    // SAFETY: The caller provides exclusive storage for all 31 transforms.
    unsafe { out_bones.cast::<HandSkeleton>().write(mixed) };
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{BoneState, MonoTime, PoseTime};
    use dangofbt_solver::SkeletonSolver;
    use std::time::Duration;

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
            // Valve's handskeletonsimulation FBX correction, with no metacarpal splay.
            let neutral = Local::try_from_xyzw([0.5 * sign, -0.5 * sign, 0.5, 0.5]).unwrap();
            let index_base = open[6].rotation().unwrap() * open[7].rotation().unwrap();
            assert!(index_base.angle_between(neutral) < 0.002);
            for index in [3, 4, 8, 9, 13, 14, 18, 19, 23, 24] {
                assert!(open[index].position[0] * sign > 0.0);
                assert!(open[index].orientation[0].abs() > 0.999);
                let [w, _, _, z] = fist[index].orientation;
                assert!(w * z > 0.49);
            }
        }
    }

    #[test]
    fn sparse_imus_preserve_wrist_relative_rotation_under_native_parents() {
        for hand in [Bone::LeftHand, Bone::RightHand] {
            let solved = hand_skeleton(hand, &sample(hand, 0.5)).unwrap();
            let mut native = hand_skeleton(hand, &sample(hand, 0.25)).unwrap();
            native[1].position = [-0.034, 0.036, 0.165, 1.0];
            native[1].orientation = wxyz(Local::from_euler_yxz(0.7, 0.3, -0.1));
            native[8].position[0] *= 1.2;
            let mixed = mix_hand(0x8000 | (1 << 4) | (1 << 2), &solved, &native).unwrap();
            for i in 0..26 {
                assert_eq!(mixed[i].position, native[i].position);
                if !matches!(i, 4 | 8) {
                    assert_eq!(mixed[i].orientation, native[i].orientation);
                }
            }
            for (base, sensor) in [(2, 4), (6, 8)] {
                let relative = |bones: &HandSkeleton| {
                    bones[base..=sensor]
                        .iter()
                        .fold(Local::IDENTITY, |r, bone| r * bone.rotation().unwrap())
                };
                assert!(relative(&mixed).angle_between(relative(&solved)) < 0.002);
            }
            let (root, _) = Joint::decode(&sample(hand, 0.0)[0]).unwrap();
            let wrist = compose(root, mixed[1]);
            let distal = mixed[6..=9]
                .iter()
                .fold(wrist, |parent, bone| compose(parent, *bone));
            let aux = compose(root, mixed[27]);
            assert!(aux.pos.distance(distal.pos) < 1e-5);
            assert!(aux.rot.angle_between(distal.rot) < 0.002);
        }
    }

    fn solved_hand(hand: Bone, states: &[BoneState]) -> (Joint, HandSkeleton) {
        let mut poses = sample(hand, 0.0);
        for pose in &mut poses {
            let state = states[pose.bone.index()];
            pose.head = Some(state.head.0);
            pose.tail = Some(state.tail.0);
            pose.rotation = Some(state.rotation.xyzw());
            pose.orientation = Some(state.output_orientation.xyzw());
        }
        let (root, _) = Joint::decode(&poses[0]).unwrap();
        (root, hand_skeleton(hand, &poses).unwrap())
    }

    #[test]
    fn sparse_fists_reconcile_only_incompatible_native_parents() {
        for (hand, sign) in [(Bone::LeftHand, 1.0), (Bone::RightHand, -1.0)] {
            let wrist = Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(0.4, -0.9, 0.6);
            let time = PoseTime(MonoTime::ZERO);
            let index = hand.children()[1];
            let mid = index.children()[0];
            let distal = mid.children()[0];
            for (mask, sideways) in [
                (0b010, false),
                (0b100, false),
                (0b101, false),
                (0b100, true),
            ] {
                let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                solver.set_rotation(hand, time, wrist);
                for (slot, (bone, degrees)) in [(index, 70_f32), (mid, 165.0), (distal, 225.0)]
                    .into_iter()
                    .enumerate()
                {
                    if mask & (1 << slot) != 0 {
                        solver.set_rotation(
                            bone,
                            time,
                            wrist * Local::from_axis_angle(Vector::Z, sign * degrees.to_radians()),
                        );
                    }
                }
                let (root, solved) = solved_hand(hand, solver.step(time, Duration::from_millis(2)));
                let mut native = hand_skeleton(hand, &sample(hand, 0.08)).unwrap();
                native[1].position = [-0.034, 0.036, 0.165, 1.0];
                native[1].orientation = wxyz(Local::from_euler_yxz(0.7, 0.3, -0.1));
                native[8].position[0] *= 1.2;
                if sideways {
                    let curled = hand_skeleton(hand, &sample(hand, 68_f32.to_radians())).unwrap();
                    native[7] = curled[7];
                    native[8].orientation =
                        wxyz(Local::from_euler_yxz(0.4, 0.0, 95_f32.to_radians()));
                }
                let mixed = mix_hand(mask << 3, &solved, &native).unwrap();
                if sideways {
                    assert_eq!(mixed[7], native[7]);
                }
                assert_eq!(mixed[..7], native[..7]);
                assert_eq!(mixed[10..26], native[10..26]);
                if mask == 0b010 {
                    assert_eq!(mixed[9], native[9]);
                }
                let wrist = compose(root, mixed[1]);
                let mut joint = compose(wrist, mixed[6]);
                let mut expected = compose(wrist, solved[6]);
                for i in 7..=9 {
                    assert_eq!(mixed[i].position, native[i].position);
                    joint = compose(joint, mixed[i]);
                    expected = compose(expected, solved[i]);
                    if mask & (1 << (i - 7)) != 0 {
                        assert!(joint.rot.angle_between(expected.rot) < 0.002);
                    }
                    if i > 7 {
                        let [w, x, y, z] = mixed[i].orientation;
                        let flexion = 2.0 * (z * w.signum()).atan2(w.abs()).to_degrees();
                        assert!(
                            (0.0..=110.1).contains(&flexion),
                            "{hand:?} {mask:b} {i}: {flexion}"
                        );
                        assert!(x.hypot(y) < 0.027);
                    }
                }
                let aux = compose(root, mixed[27]);
                assert!(aux.pos.distance(joint.pos) < 1e-5);
                assert!(aux.rot.angle_between(joint.rot) < 0.002);
            }
        }
    }

    #[test]
    fn constrained_pinch_reaches_both_standalone_and_mixed_hands() {
        for (hand, sign) in [(Bone::LeftHand, 1.0), (Bone::RightHand, -1.0)] {
            let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            let time = PoseTime(MonoTime::ZERO);
            let rotation = Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(0.4, -0.9, 0.6);
            solver.set_rotation(hand, time, rotation);
            // For default phalanx lengths, these bends bring the two tips together.
            let bend = |deg: f32| Local::from_axis_angle(Vector::Z, sign * deg.to_radians());
            let thumb = bend(26.0) * Local::from_axis_angle(Vector::X, -39.77623_f32.to_radians());
            for (digit, &base) in hand.children().iter().enumerate() {
                let mut bone = base;
                for depth in 0..3 {
                    let local = match digit {
                        0 => thumb,
                        1 => bend(36.98309 + depth as f32 * 69.78741),
                        _ => Local::IDENTITY,
                    };
                    solver.set_rotation(bone, time, rotation * local);
                    let Some(&next) = bone.children().first() else {
                        break;
                    };
                    bone = next;
                }
            }
            let states = solver.step(time, Duration::from_millis(2));
            let (root, solved) = solved_hand(hand, states);
            let native = hand_skeleton(hand, &sample(hand, 0.6)).unwrap();
            let mut mixed = native;
            // SAFETY: The three arrays are disjoint and each contains 31 transforms.
            let status = unsafe {
                dangofbt_driver_mix_hand(0x3f, solved.as_ptr(), native.as_ptr(), mixed.as_mut_ptr())
            };
            assert_eq!(status, 1);
            for frame in [&solved, &mixed] {
                let wrist = compose(root, frame[1]);
                let tip = |chain: &[BoneTransform]| {
                    chain.iter().fold(wrist, |p, bone| compose(p, *bone)).pos
                };
                let thumb = tip(&frame[2..=5]);
                let index = tip(&frame[6..=10]);
                assert!(
                    thumb.distance(index) < 1e-5,
                    "{hand:?}: {thumb:?} vs {index:?}"
                );
                let distal = |finger: Bone| finger.children()[0].children()[0];
                assert!(thumb.distance(states[distal(hand.children()[0]).index()].tail) < 1e-5);
                assert!(index.distance(states[distal(hand.children()[1]).index()].tail) < 1e-5);
            }
        }
    }

    #[test]
    fn invalid_native_joints_fall_back_but_unusable_samples_leave_output_untouched() {
        let hand = Bone::LeftHand;
        let mut solved = hand_skeleton(hand, &sample(hand, 0.7)).unwrap();
        let mut native = hand_skeleton(hand, &sample(hand, 0.0)).unwrap();
        let mut output = native;
        native[12].orientation = [0.0; 4];
        native[13].position[1] = f32::NAN;
        native[15].position = [0.0; 4];
        let mixed = mix_hand(1, &solved, &native).unwrap();
        for i in [12, 13, 15] {
            assert_eq!(mixed[i], solved[i]);
        }
        assert_eq!(mixed[14], native[14]);
        let original = output;
        let mut submit = |coverage, measured, controller| {
            // SAFETY: Inputs below are null or initialized arrays distinct from output.
            unsafe { dangofbt_driver_mix_hand(coverage, measured, controller, output.as_mut_ptr()) }
        };
        for mask in [0, 0x8000] {
            assert_eq!(submit(mask, solved.as_ptr(), native.as_ptr()), 0);
        }
        assert_eq!(submit(1, std::ptr::null(), native.as_ptr()), 0);
        assert_eq!(submit(1, solved.as_ptr(), std::ptr::null()), 0);
        solved[2].orientation[1] = f32::NAN;
        assert_eq!(submit(1, solved.as_ptr(), native.as_ptr()), 0);
        native[1].orientation = [0.0; 4];
        assert_eq!(submit(1, original.as_ptr(), native.as_ptr()), 0);
        assert_eq!(output, original);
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
