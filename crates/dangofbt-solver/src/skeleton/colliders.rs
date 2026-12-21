use dangofbt_domain::{Bone, BoneSpace, BoneState, SkeletonProportions, Vector};

use super::{BONE_COUNT, Geometry, InputSample, LEGS, Position};

/// Zero-allocation thickness volume attached to a bone for floor contact and rolling localization.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub(super) enum BoneCollider {
    None,
    Capsule {
        radius: f32,
    },
    FootObb {
        center_local: Vector<BoneSpace>,
        half_extents: Vector<BoneSpace>,
    },
    PalmObb {
        center_local: Vector<BoneSpace>,
        half_extents: Vector<BoneSpace>,
    },
}

/// Lowest world-space point on a bone's collider and its rigid `BoneSpace` offset from `bone.head`.
#[derive(Debug, Clone, Copy)]
pub(super) struct FloorContact {
    pub(super) min_y: f32,
    pub(super) world_contact: Position,
    pub(super) local_contact: Vector<BoneSpace>,
}

impl BoneCollider {
    pub(super) fn for_bone(bone: Bone, proportions: SkeletonProportions) -> Self {
        let ref_height = SkeletonProportions::DEFAULT_HEIGHT.0.max(0.5);
        let s = (proportions.eye_height().0 / ref_height).clamp(0.5, 2.0);
        match bone {
            Bone::LeftFoot | Bone::RightFoot => {
                let foot_dist = proportions.foot_distance.max(0.0);
                let foot_len = proportions.foot_length.max(0.05);
                let half_y = (0.5 * foot_dist).max(0.015);
                let center_y = -foot_dist + half_y;
                let heel_back = (0.35 * foot_len).clamp(0.025, 0.06);
                let half_z = 0.5 * (foot_len + heel_back);
                let center_z = 0.5 * (heel_back - foot_len);
                let half_x = (0.38 * foot_len).clamp(0.03, 0.055);
                Self::FootObb {
                    center_local: Vector::new(0.0, center_y, center_z),
                    half_extents: Vector::new(half_x, half_y, half_z),
                }
            }
            Bone::LeftHand | Bone::RightHand => {
                // Fingers extend along -Y, with the knuckles spread along Z.
                let length = proportions.hand.max(0.0);
                Self::PalmObb {
                    center_local: Vector::new(0.0, -0.5 * length, 0.0),
                    half_extents: Vector::new(0.23 * length, 0.5 * length, 0.48 * length),
                }
            }
            Bone::LeftLowerLeg | Bone::RightLowerLeg => {
                if proportions.foot_distance < 0.01 {
                    Self::None
                } else {
                    Self::Capsule {
                        radius: (0.045 * s).min(proportions.foot_distance * 0.85),
                    }
                }
            }
            Bone::Head => Self::Capsule { radius: 0.10 * s },
            Bone::UpperChest | Bone::LowerChest => Self::Capsule { radius: 0.12 * s },
            Bone::UpperWaist | Bone::LowerWaist => Self::Capsule { radius: 0.11 * s },
            Bone::Hip => Self::Capsule { radius: 0.125 * s },
            Bone::LeftUpperLeg | Bone::RightUpperLeg => Self::Capsule { radius: 0.065 * s },
            Bone::LeftUpperArm | Bone::RightUpperArm => Self::Capsule { radius: 0.042 * s },
            Bone::LeftLowerArm | Bone::RightLowerArm => Self::Capsule { radius: 0.035 * s },
            _ => Self::None,
        }
    }

    pub(super) fn lowest_contact(
        self,
        bone: &BoneState,
        tail_local: Vector<BoneSpace>,
    ) -> FloorContact {
        match self {
            Self::None => FloorContact {
                min_y: bone.tail.0[1],
                world_contact: bone.tail,
                local_contact: tail_local,
            },
            Self::Capsule { radius } => {
                let dy = bone.head.0[1] - bone.tail.0[1];
                let (seg_pt, local_seg) = if dy.abs() < 1e-3 {
                    (bone.head.lerp(bone.tail, 0.5), tail_local.scale(0.5))
                } else if dy < 0.0 {
                    (bone.head, Vector::ZERO)
                } else {
                    (bone.tail, tail_local)
                };
                sphere_contact(bone, seg_pt, local_seg, radius)
            }
            Self::FootObb {
                center_local,
                half_extents,
            }
            | Self::PalmObb {
                center_local,
                half_extents,
            } => {
                let local_down = bone
                    .rotation
                    .inverse()
                    .rotate_vector(Vector::new(0.0, -1.0, 0.0));
                let sign = |v: f32| if v.abs() < 1e-3 { 0.0 } else { v.signum() };
                let local_contact = Vector::new(
                    center_local.0[0] + sign(local_down.0[0]) * half_extents.0[0],
                    center_local.0[1] + sign(local_down.0[1]) * half_extents.0[1],
                    center_local.0[2] + sign(local_down.0[2]) * half_extents.0[2],
                );
                let world_contact = bone.head + bone.rotation.rotate_vector(local_contact);
                FloorContact {
                    min_y: world_contact.0[1],
                    world_contact,
                    local_contact,
                }
            }
        }
    }
}

pub(super) fn sphere_contact(
    bone: &BoneState,
    center: Position,
    local_center: Vector<BoneSpace>,
    radius: f32,
) -> FloorContact {
    let down = Vector::new(0.0, -radius, 0.0);
    let world_contact = center + down;
    FloorContact {
        min_y: world_contact.0[1],
        world_contact,
        local_contact: local_center + bone.rotation.inverse().rotate_vector(down),
    }
}

const MIDLINE: [Bone; 4] = [
    Bone::Head,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
];
const ARMS: [[Bone; 3]; 2] = [
    [Bone::LeftUpperArm, Bone::LeftLowerArm, Bone::LeftHand],
    [Bone::RightUpperArm, Bone::RightLowerArm, Bone::RightHand],
];

// Chest and pelvis each have a central and two lateral patches.
const LIMB_START: usize = MIDLINE.len() + 2 * 3;
pub(super) const SUPPORT_COUNT: usize = LIMB_START + (LEGS.len() + ARMS.len()) * 4 + ARMS.len();

pub(super) const fn joint_slot(limb: usize) -> usize {
    LIMB_START + limb * 4 + 1
}

pub(super) fn knee_radius(radius: f32, upper: &BoneState, lower: &BoneState) -> f32 {
    let thigh = upper.rotation.rotate_vector(Vector::Y);
    let shin = lower.rotation.rotate_vector(Vector::Y);
    radius * (1.0 + 0.14 * (1.0 - thigh.dot(shin)))
}

pub(super) fn visit_supports(
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    bones: &[BoneState; BONE_COUNT],
    mut visit: impl FnMut(usize, Bone, FloorContact),
) {
    let lowest = |part: Bone| {
        let i = part.index();
        geometry[i]
            .collider
            .lowest_contact(&bones[i], geometry[i].tail)
    };
    for (id, part) in MIDLINE.into_iter().enumerate() {
        visit(id, part, lowest(part));
    }

    for (slot, part) in [Bone::UpperChest, Bone::Hip].into_iter().enumerate() {
        let id = MIDLINE.len() + slot * 3;
        let state = &bones[part.index()];
        let geo = &geometry[part.index()];
        let BoneCollider::Capsule { radius } = geo.collider else {
            unreachable!()
        };
        let center = lowest(part);
        let (offset, half_width, patch_radius) = if part == Bone::Hip {
            // Keep the transverse section inside the rolling capsule. Only the
            // inferior pole of each sit bone protrudes when the pelvis is upright.
            let width = geometry[Bone::RightUpperLeg.index()].head.0[0];
            (
                geo.tail + Vector::new(0.0, -0.53, 0.22).scale(radius),
                (0.45 * width).min(0.40 * radius),
                0.54 * radius,
            )
        } else {
            let width = geometry[Bone::RightShoulder.index()].tail.0[0];
            (
                geo.tail.scale(0.4) + Vector::Z.scale(0.62 * radius),
                0.60 * width,
                0.42 * radius,
            )
        };
        let patch = |x| {
            let local = offset + Vector::X.scale(x);
            sphere_contact(
                state,
                state.head + state.rotation.rotate_vector(local),
                local,
                patch_radius,
            )
        };
        let left = patch(-half_width);
        let right = patch(half_width);
        if left.min_y.min(right.min_y) < center.min_y && half_width > 0.0 {
            visit(id + 1, part, left);
            visit(id + 2, part, right);
        } else {
            visit(id, part, center);
        }
    }

    for (slot, [upper, lower, end]) in LEGS.into_iter().chain(ARMS).enumerate() {
        let id = LIMB_START + slot * 4;
        let leg = slot < LEGS.len();
        let tracked = |part: Bone| leg || inputs[part.index()].rotation_active;
        let proximal = &bones[upper.index()];
        let distal = &bones[lower.index()];
        let geo = &geometry[upper.index()];
        let BoneCollider::Capsule { radius } = geo.collider else {
            unreachable!()
        };
        let tip = tracked(end).then(|| lowest(end));
        if let Some(contact) = tip {
            visit(id + 3, end, contact);
        }

        // The joint replaces both adjacent capsule caps, not the shaft contacts.
        if tracked(upper) {
            if proximal.head.0[1] <= proximal.tail.0[1] {
                visit(id, upper, lowest(upper));
            }
            let joint_radius = if leg {
                knee_radius(radius, proximal, distal)
            } else {
                1.1 * radius
            };
            visit(
                joint_slot(slot),
                upper,
                sphere_contact(proximal, proximal.tail, geo.tail, joint_radius),
            );
        } else if tracked(lower) {
            // A forearm-only elbow has a different local frame from the upper arm.
            let elbow_id = SUPPORT_COUNT - ARMS.len() + (slot - LEGS.len());
            visit(
                elbow_id,
                lower,
                sphere_contact(distal, distal.head, Vector::ZERO, 1.1 * radius),
            );
        }

        if tracked(lower) && distal.tail.0[1] <= distal.head.0[1] {
            let contact = if !leg && tip.is_some() {
                // A full forearm radius at the wrist would bury a flat palm.
                let local = geometry[lower.index()].tail.scale(0.75);
                sphere_contact(
                    distal,
                    distal.head.lerp(distal.tail, 0.75),
                    local,
                    0.8 * radius,
                )
            } else {
                lowest(lower)
            };
            if tip.is_none_or(|end| contact.min_y < end.min_y) {
                visit(id + 2, lower, contact);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use dangofbt_domain::{Point, Rotation};

    use super::super::kinematics::build_all;
    use super::*;

    fn supports(inputs: &[InputSample; BONE_COUNT]) -> Vec<(usize, Bone, FloorContact)> {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        build_all(&mut bones, &geometry, inputs, Point::ORIGIN);
        let mut result = Vec::new();
        let mut seen = [false; SUPPORT_COUNT];
        visit_supports(&geometry, inputs, &bones, |id, part, contact| {
            assert!(!seen[id], "duplicate support {id}");
            seen[id] = true;
            let state = &bones[part.index()];
            let world = state.head + state.rotation.rotate_vector(contact.local_contact);
            assert!(world.distance(contact.world_contact) < 1e-5);
            assert!((world.0[1] - contact.min_y).abs() < 1e-5);
            result.push((id, part, contact));
        });
        result
    }

    #[test]
    fn only_soles_support_a_standing_rig_even_with_tracked_digits() {
        let inputs = [InputSample {
            rotation_active: true,
            ..InputSample::default()
        }; BONE_COUNT];
        let floor = -SkeletonProportions::DEFAULT.eye_height().0;
        let mut planted = supports(&inputs)
            .into_iter()
            .filter(|(_, _, contact)| contact.min_y <= floor + 0.03)
            .map(|(_, part, _)| part);
        assert_eq!(planted.next(), Some(Bone::LeftFoot));
        assert_eq!(planted.next(), Some(Bone::RightFoot));
        assert_eq!(planted.next(), None);
    }

    #[test]
    fn palm_pitch_moves_contact_from_wrist_to_knuckles_only_when_tracked() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let hand = Bone::LeftHand;
        inputs[Bone::LeftLowerArm.index()].rotation_active = true;
        assert!(supports(&inputs).iter().all(|(_, b, _)| *b != hand));
        inputs[hand.index()].rotation_active = true;
        let length = SkeletonProportions::DEFAULT.hand;
        for (angle, y) in [(0.2, 0.0), (0.0, -length * 0.5), (-0.2, -length)] {
            inputs[hand.index()].rotation =
                Rotation::from_axis_angle(Vector::Z, -FRAC_PI_2 - angle);
            let (_, _, palm) = supports(&inputs)
                .into_iter()
                .find(|(_, b, _)| *b == hand)
                .unwrap();
            assert!((palm.local_contact.0[1] - y).abs() < 1e-5);
            assert!(palm.local_contact.0[0] > 0.01);
            assert!(palm.local_contact.0[2].abs() < 1e-5);
        }
    }

    #[test]
    fn seated_load_changes_sides_without_swapping_hip_supports() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut ids = [None; 2];
        for angle in [-0.25, 0.25] {
            inputs[Bone::Hip.index()].rotation = Rotation::from_axis_angle(Vector::Z, angle);
            let mut patches = supports(&inputs)
                .into_iter()
                .filter(|(_, b, _)| *b == Bone::Hip);
            let (left_id, _, left) = patches.next().unwrap();
            let (right_id, _, right) = patches.next().unwrap();
            assert!(patches.next().is_none());
            assert!(left.local_contact.0[0] < right.local_contact.0[0]);
            assert!((right.min_y - left.min_y) * angle > 0.0);
            assert_eq!(*ids[0].get_or_insert(left_id), left_id);
            assert_eq!(*ids[1].get_or_insert(right_id), right_id);
        }
    }

    #[test]
    fn supine_supports_span_both_scapulae_back_and_pelvis() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        for input in &mut inputs {
            input.rotation = Rotation::from_axis_angle(Vector::X, FRAC_PI_2);
        }
        let contacts = supports(&inputs);
        let mut blades = contacts.iter().filter(|(_, b, _)| *b == Bone::UpperChest);
        let left = blades.next().unwrap().2;
        let right = blades.next().unwrap().2;
        assert!(right.world_contact.0[0] - left.world_contact.0[0] > 0.15);
        for part in [Bone::LowerChest, Bone::UpperWaist, Bone::Hip] {
            let mut patches = contacts.iter().filter(|(_, b, _)| *b == part);
            let back = patches.next().unwrap().2;
            assert!((back.min_y - left.min_y).abs() < 0.02);
            assert!(back.world_contact.0[2] < left.world_contact.0[2]);
            assert!(patches.next().is_none());
        }
    }

    #[test]
    fn knee_flexion_extends_the_joint_beyond_the_straight_thigh_cap() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let knee = |inputs: &[InputSample; BONE_COUNT]| {
            supports(inputs)
                .into_iter()
                .find(|(_, b, _)| *b == Bone::LeftUpperLeg)
                .unwrap()
                .2
        };
        let straight = knee(&inputs);
        inputs[Bone::LeftLowerLeg.index()].rotation =
            Rotation::from_axis_angle(Vector::X, -FRAC_PI_2);
        let bent = knee(&inputs);
        assert!(bent.min_y < straight.min_y - 0.008);
    }

    #[test]
    fn one_rounded_elbow_support_when_both_arm_segments_rise_away_from_it() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let upper = Bone::RightUpperArm;
        let lower = Bone::RightLowerArm;
        inputs[upper.index()].rotation_active = true;
        inputs[lower.index()].rotation_active = true;
        inputs[lower.index()].rotation = Rotation::from_axis_angle(Vector::X, 2.0);
        let mut contacts = supports(&inputs)
            .into_iter()
            .filter(|(_, b, _)| *b == upper || *b == lower);
        let (_, bone, elbow) = contacts.next().unwrap();
        assert_eq!(bone, upper);
        assert!(contacts.next().is_none());
        let offset = elbow.local_contact - SkeletonProportions::DEFAULT.tail_offset(upper);
        assert!((0.04..0.05).contains(&offset.length()));
    }

    #[test]
    fn standing_flat_foot_obb_rests_on_floor_with_ankle_at_foot_distance() {
        let p = SkeletonProportions::DEFAULT;
        let collider = BoneCollider::for_bone(Bone::LeftFoot, p);
        let tail_local = p.tail_offset(Bone::LeftFoot);
        let head = Point::new(0.0, p.foot_distance, 0.0);
        let tail = head + tail_local.into_space();
        let foot = BoneState::new(head, tail, Rotation::IDENTITY);
        let contact = collider.lowest_contact(&foot, tail_local);
        assert!(
            contact.min_y.abs() < 1e-5,
            "expected flat sole on floor (y=0), got min_y={}",
            contact.min_y
        );
        assert!((foot.head.0[1] - p.foot_distance).abs() < 1e-6);
    }

    #[test]
    fn side_of_foot_roll_uses_half_x_thickness() {
        let p = SkeletonProportions::DEFAULT;
        let collider = BoneCollider::for_bone(Bone::LeftFoot, p);
        let BoneCollider::FootObb { half_extents, .. } = collider else {
            panic!("expected FootObb for foot");
        };
        let tail_local = p.tail_offset(Bone::LeftFoot);
        // Roll 90 degrees about forward/back axis (-Z) so the lateral side (+X or -X) faces down.
        let rot =
            Rotation::from_axis_angle(Vector::new(0.0, 0.0, 1.0), std::f32::consts::FRAC_PI_2);
        let head = Point::new(0.0, half_extents.0[0], 0.0);
        let tail = head + rot.rotate_vector(tail_local);
        let foot = BoneState::new(head, tail, rot);
        let contact = collider.lowest_contact(&foot, tail_local);
        assert!(
            contact.min_y.abs() < 1e-5,
            "expected side-rolled foot min_y near 0, got {}",
            contact.min_y
        );
    }

    #[test]
    fn shin_capsule_clears_above_standing_foot_obb() {
        let p = SkeletonProportions::DEFAULT;
        let shin_collider = BoneCollider::for_bone(Bone::LeftLowerLeg, p);
        let foot_collider = BoneCollider::for_bone(Bone::LeftFoot, p);
        let shin_tail_local = p.tail_offset(Bone::LeftLowerLeg);
        let foot_tail_local = p.tail_offset(Bone::LeftFoot);

        let ankle = Point::new(0.0, p.foot_distance, 0.0);
        let knee = ankle + shin_tail_local.scale(-1.0).into_space();
        let shin = BoneState::new(knee, ankle, Rotation::IDENTITY);
        let foot = BoneState::new(
            ankle,
            ankle + foot_tail_local.into_space(),
            Rotation::IDENTITY,
        );

        let shin_contact = shin_collider.lowest_contact(&shin, shin_tail_local);
        let foot_contact = foot_collider.lowest_contact(&foot, foot_tail_local);
        assert!(
            foot_contact.min_y < shin_contact.min_y - 0.005,
            "foot sole ({}) must be strictly lower than shin capsule ({})",
            foot_contact.min_y,
            shin_contact.min_y
        );
    }
}
