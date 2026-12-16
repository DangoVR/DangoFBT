use dangofbt_domain::{Bone, BoneSpace, BoneState, SkeletonProportions, Vector};

use super::Position;

/// Zero-allocation thickness volume attached to a bone for floor contact and rolling localization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum BoneCollider {
    None,
    Capsule {
        radius: f32,
    },
    FootObb {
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
                let down = Vector::new(0.0, -radius, 0.0);
                let world_contact = seg_pt + down;
                let local_contact = local_seg + bone.rotation.inverse().rotate_vector(down);
                FloorContact {
                    min_y: world_contact.0[1],
                    world_contact,
                    local_contact,
                }
            }
            Self::FootObb {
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

#[cfg(test)]
mod tests {
    use dangofbt_domain::{Point, Rotation};

    use super::*;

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
