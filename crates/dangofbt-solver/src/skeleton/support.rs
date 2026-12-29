use dangofbt_domain::{BONE_COUNT, Bone, BoneState, Vector};

use super::colliders::{BoneCollider, knee_radius};
use super::kinematics::{build_subtree, folded_leg_weight, lift_to_height};
use super::{Geometry, InputSample, LEGS, Position, remap};

const TORSO: [Bone; 4] = [
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
];

const FIT_SPINE_SOLE_SOFT_M: f32 = 0.012;

pub(super) fn fit_spine(
    bones: &mut [BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &mut [InputSample; BONE_COUNT],
    root: Position,
    floor: f32,
) {
    let change = desired_spine_change(bones, geometry, inputs, floor);
    if change == 0.0 {
        return;
    }

    // Allocate vertical travel by the existing tilt. A vertical segment has no bend direction.
    let travel = TORSO.map(|part| {
        let i = part.index();
        let length = geometry[i].length.0;
        if inputs[i].rotation_active || length == 0.0 {
            return 0.0;
        }
        let span = bones[i].tail - bones[i].head;
        let reach = span.project_xz().length();
        // Near vertical, a tiny height correction can swing the pelvis by centimetres.
        let tilt = remap(reach, 0.1 * length, 0.4 * length, 0.0, 1.0);
        if change > 0.0 {
            (0.14 * reach * tilt).min(-span.0[1]).max(0.0)
        } else {
            (0.10 * reach * tilt).min(length + span.0[1]).max(0.0)
        }
    });
    let available = travel.iter().sum::<f32>();
    if available == 0.0 {
        return;
    }
    let ratio = (change / available).clamp(-1.0, 1.0);
    for (part, distance) in TORSO.into_iter().zip(travel) {
        if distance == 0.0 {
            continue;
        }
        let i = part.index();
        let span = bones[i].tail - bones[i].head;
        let y = span.0[1] + distance * ratio;
        if let Some(swing) = lift_to_height(span, y) {
            inputs[i].rotation = swing * inputs[i].rotation;
        }
    }
    build_subtree(bones, geometry, inputs, root, Bone::UpperChest);
}

fn desired_spine_change(
    bones: &[BoneState; BONE_COUNT],
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    floor: f32,
) -> f32 {
    let mut lift = 0.04_f32;
    let mut drop = 0.03_f32;
    let mut straight = 1.0_f32;
    let mut folded = 1.0_f32;
    for [thigh, shin, foot] in LEGS {
        if !inputs[thigh.index()].rotation_active || !inputs[shin.index()].rotation_active {
            return 0.0;
        }
        let upper = &bones[thigh.index()];
        let lower = &bones[shin.index()];
        let foot_geo = &geometry[foot.index()];
        let sole = foot_geo
            .collider
            .lowest_contact(&bones[foot.index()], foot_geo.tail)
            .min_y
            - floor;
        if sole < 0.0 {
            drop = 0.0;
            let pen = -sole;
            let onset_t = (pen / FIT_SPINE_SOLE_SOFT_M).clamp(0.0, 1.0);
            let onset_w = onset_t * onset_t * (3.0 - 2.0 * onset_t);
            lift = lift.min(pen * onset_w);
            let a = upper.rotation.rotate_vector(Vector::Y);
            let b = lower.rotation.rotate_vector(Vector::Y);
            straight = straight
                .min(remap(a.dot(b), 0.90, 0.99, 0.0, 1.0))
                .min(remap(a.0[1].min(b.0[1]), 0.75, 0.94, 0.0, 1.0));
        } else {
            lift = 0.0;
            let BoneCollider::Capsule { radius } = geometry[thigh.index()].collider else {
                return 0.0;
            };
            let knee = upper.tail.0[1] - floor - knee_radius(radius, upper, lower);
            drop = drop.min(knee).min(sole);
            folded = folded
                .min(folded_leg_weight(upper, lower))
                .min(remap(knee, 0.03, 0.06, 1.0, 0.0))
                .min(remap(sole, 0.05, 0.09, 1.0, 0.0));
        }
        if lift * straight <= 0.0 && drop * folded <= 0.0 {
            return 0.0;
        }
    }

    let chest = &bones[Bone::UpperChest.index()];
    let hip = &bones[Bone::Hip.index()];
    let upright = (chest.head - hip.head).normalize_or_zero().0[1];
    let mut change = lift * straight - drop * folded;
    if change > 0.0 {
        let mut lean = 0.0_f32;
        for part in TORSO.into_iter().chain([Bone::Hip]) {
            let sample = &inputs[part.index()];
            if sample.rotation_active {
                lean = lean.max(sample.rotation.rotate_vector(Vector::Z).0[1]);
            }
        }
        change *= remap(lean, 0.20, 0.45, 0.0, 1.0);
    }
    change * remap(upright, 0.25, 0.50, 0.0, 1.0)
}
