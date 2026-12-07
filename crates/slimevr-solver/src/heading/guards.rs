use slimevr_domain::{Angle, Bone, BoneSide, BoneSpace, Rotation, Vector};

type LocalRotation = Rotation<BoneSpace, BoneSpace>;

use super::filter::{GUARD_MAX_STEP_RAD, HeadingFilter, MAX_SLOTS};
use super::{BoneMotionState, Orientation, has_yaw, tracker_yaw, yaw_rotation};
use crate::skeleton::knee_alignment_delta_deg;

const CROSS_MARGIN_RAD: f32 = -20.0_f32.to_radians();
const CROSS_SIGMA_RAD: f64 = 18.0_f64.to_radians();
const ROM_SIGMA_RAD: f64 = 20.0_f64.to_radians();
const MIN_ROM_SENSITIVITY: f64 = 0.25;
const HUBER_C: f64 = 2.0;
const TORSO_UPRIGHT_MIN_Y: f32 = 0.65;

/// Factor C: Hard anatomical ROM guard and upright leg anti-crossing inequality on raw
/// calibrated active trackers (never on post-constraint `PoseFrame`).
pub(super) fn apply_guards(
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    bone_slots: &[Option<usize>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
    motion_states: &[BoneMotionState; slimevr_domain::BONE_COUNT],
    knee_valgus_standing_deg: [f32; 2],
    knee_valgus_bent_deg: [f32; 2],
    filter: &mut HeadingFilter,
) {
    let cal_of = |bone: Bone, filter: &HeadingFilter| -> Option<(Orientation, Option<usize>)> {
        if !obs_fresh[bone.index()] {
            return None;
        }
        let base = base_rots[bone.index()]?;
        let slot = bone_slots[bone.index()];
        let delta = slot.map_or(0.0, |s| filter.delta_rad(s));
        let rot: Orientation = if delta == 0.0 {
            base
        } else {
            (yaw_rotation(delta)
                * base.into_space::<slimevr_domain::WorldSpace, slimevr_domain::WorldSpace>())
            .into_space()
        };
        Some((rot, slot))
    };

    let has_moving_free_side = |a: Bone, b: Bone| -> bool {
        (bone_slots[a.index()].is_some() && motion_states[a.index()] == BoneMotionState::Moving)
            || (bone_slots[b.index()].is_some()
                && motion_states[b.index()] == BoneMotionState::Moving)
    };

    // 1. Leg anti-crossing inequality (thighs and shins when upright AND torso is upright).
    let torso_upright = is_torso_upright_or_absent(base_rots, obs_fresh);
    if torso_upright {
        for (left, right) in [
            (Bone::LeftUpperLeg, Bone::RightUpperLeg),
            (Bone::LeftLowerLeg, Bone::RightLowerLeg),
        ] {
            if has_moving_free_side(left, right)
                && let (Some((ql, sl)), Some((qr, sr))) =
                    (cal_of(left, filter), cal_of(right, filter))
                && (sl.is_some() || sr.is_some())
                && is_upright_leg(ql)
                && is_upright_leg(qr)
                && has_yaw(ql)
                && has_yaw(qr)
            {
                let sep = (tracker_yaw(ql) - tracker_yaw(qr)).radians();
                if sep < CROSS_MARGIN_RAD {
                    let residual = f64::from(sep - CROSS_MARGIN_RAD);
                    let mut h = [0.0_f64; MAX_SLOTS];
                    if let Some(s) = sl {
                        h[s] = 1.0;
                    }
                    if let Some(s) = sr {
                        h[s] = -1.0;
                    }
                    filter.update_scalar(
                        &h,
                        residual,
                        CROSS_SIGMA_RAD * CROSS_SIGMA_RAD,
                        HUBER_C,
                        GUARD_MAX_STEP_RAD,
                    );
                }
            }
        }
    }

    // 2. Hard-ROM excess drain across anatomical joints with active fresh parent & child trackers.
    const PAIRS: [(Bone, Bone); 8] = [
        (Bone::LeftUpperLeg, Bone::LeftLowerLeg),
        (Bone::RightUpperLeg, Bone::RightLowerLeg),
        (Bone::LeftUpperArm, Bone::LeftLowerArm),
        (Bone::RightUpperArm, Bone::RightLowerArm),
        (Bone::LeftLowerLeg, Bone::LeftFoot),
        (Bone::RightLowerLeg, Bone::RightFoot),
        (Bone::Hip, Bone::LeftUpperLeg),
        (Bone::Hip, Bone::RightUpperLeg),
    ];

    for (parent, child) in PAIRS {
        if !obs_fresh[parent.index()] || !obs_fresh[child.index()] {
            continue;
        }
        if !has_moving_free_side(parent, child) {
            continue;
        }
        let (Some(qp_base), Some(qc_base)) = (base_rots[parent.index()], base_rots[child.index()])
        else {
            continue;
        };
        let (sp, sc) = (bone_slots[parent.index()], bone_slots[child.index()]);
        if sp.is_none() && sc.is_none() {
            continue;
        }
        let dp = sp.map_or(0.0, |s| filter.delta_rad(s));
        let dc = sc.map_or(0.0, |s| filter.delta_rad(s));
        let qp: Orientation = (yaw_rotation(dp)
            * qp_base.into_space::<slimevr_domain::WorldSpace, slimevr_domain::WorldSpace>())
        .into_space();
        let qc: Orientation = (yaw_rotation(dc)
            * qc_base.into_space::<slimevr_domain::WorldSpace, slimevr_domain::WorldSpace>())
        .into_space();

        let valgus_pair = match child {
            Bone::LeftLowerLeg => {
                Some((knee_valgus_standing_deg[0], knee_valgus_bent_deg[0], -1.0))
            }
            Bone::RightLowerLeg => {
                Some((knee_valgus_standing_deg[1], knee_valgus_bent_deg[1], 1.0))
            }
            _ => None,
        };

        let eval = |d_yaw: f32| -> f64 {
            let qc_test: Orientation = (yaw_rotation(d_yaw)
                * qc.into_space::<slimevr_domain::WorldSpace, slimevr_domain::WorldSpace>())
            .into_space();
            let qc_comp = if let Some((st, bn, outward)) = valgus_pair {
                let delta_deg = knee_alignment_delta_deg(qp, qc_test, st, bn);
                if delta_deg.is_finite() && delta_deg != 0.0 {
                    qc_test
                        * LocalRotation::from_axis_angle(
                            Vector::Z,
                            outward * delta_deg.to_radians(),
                        )
                } else {
                    qc_test
                }
            } else {
                qc_test
            };
            f64::from(hard_rom_excess(child, qp.inverse() * qc_comp))
        };

        let e0 = eval(0.0);
        if e0 <= 0.0 {
            continue;
        }
        let eps = 0.01_f32;
        let sens = (eval(eps) - eval(-eps)) / (2.0 * f64::from(eps));
        if sens.abs() < MIN_ROM_SENSITIVITY {
            continue;
        }
        let mut h = [0.0_f64; MAX_SLOTS];
        if let Some(s) = sc {
            h[s] = sens;
        }
        if let Some(s) = sp {
            h[s] = -sens;
        }
        filter.update_scalar(
            &h,
            e0,
            ROM_SIGMA_RAD * ROM_SIGMA_RAD,
            HUBER_C,
            GUARD_MAX_STEP_RAD,
        );
    }
}

fn is_upright_leg(rot: Orientation) -> bool {
    // Strictly standing upright (< 31 deg from vertical) so seated legs never trigger anti-crossing.
    rot.to_mat3()[1][1] > 0.85
}

fn is_torso_upright_or_absent(
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
) -> bool {
    const TORSO: [Bone; 5] = [
        Bone::Hip,
        Bone::LowerWaist,
        Bone::UpperWaist,
        Bone::LowerChest,
        Bone::UpperChest,
    ];
    let mut saw_torso = false;
    for bone in TORSO {
        let idx = bone.index();
        if obs_fresh[idx]
            && let Some(rot) = base_rots[idx]
        {
            saw_torso = true;
            if rot.to_mat3()[1][1] >= TORSO_UPRIGHT_MIN_Y {
                return true;
            }
        }
    }
    !saw_torso
}

fn hard_rom_excess(child: Bone, local: LocalRotation) -> f32 {
    let side = if child.side() == BoneSide::Left {
        1.0
    } else {
        -1.0
    };
    match child {
        Bone::LeftLowerLeg | Bone::RightLowerLeg => {
            let (swing_xz, twist_y) = local.swing_twist_y();
            let flex = twist_about(swing_xz, Vector::X);
            let varus = swing_xz * flex.inverse();
            let flex_angle = axis_twist_angle(flex, Vector::X);
            let flex_deg = (-flex_angle.radians().to_degrees()).clamp(0.0, 90.0);
            let max_yaw = (20.0 + 25.0 * (flex_deg / 90.0) + 15.0).to_radians();
            let varus_excess = (quat_angle(varus) - 30.0_f32.to_radians()).max(0.0);
            let yaw_excess = (quat_angle(twist_y) - max_yaw).max(0.0);
            varus_excess.hypot(yaw_excess)
        }
        Bone::LeftLowerArm | Bone::RightLowerArm => {
            let (swing_xz, twist_y) = local.swing_twist_y();
            let flex_axis = Vector::Z.scale(-side);
            let flex = twist_about(swing_xz, flex_axis);
            let sideways = swing_xz * flex.inverse();
            let sideways_excess = (quat_angle(sideways) - 30.0_f32.to_radians()).max(0.0);
            let twist_excess = (quat_angle(twist_y) - 110.0_f32.to_radians()).max(0.0);
            sideways_excess.hypot(twist_excess)
        }
        Bone::LeftFoot | Bone::RightFoot => {
            let [_, y, _] = local.to_euler_yxz();
            (y.abs() - 35.0_f32.to_radians()).max(0.0)
        }
        Bone::LeftUpperLeg | Bone::RightUpperLeg => {
            let (swing_xz, twist_y) = local.swing_twist_y();
            let flex = twist_about(swing_xz, Vector::X);
            let side = swing_xz * flex.inverse();
            let flex_rad = axis_twist_angle(flex, Vector::X).radians();
            // Align with downstream Hip -> UpperLeg hinge bounds: X in [-50°, +165°], side <= 90°.
            let flex_excess = if flex_rad > 165.0_f32.to_radians() {
                flex_rad - 165.0_f32.to_radians()
            } else if flex_rad < (-50.0_f32).to_radians() {
                (-50.0_f32).to_radians() - flex_rad
            } else {
                0.0
            };
            let side_excess = (quat_angle(side) - 90.0_f32.to_radians()).max(0.0);
            let twist_excess = (quat_angle(twist_y) - 75.0_f32.to_radians()).max(0.0);
            twist_excess.hypot(flex_excess.hypot(side_excess))
        }
        _ => 0.0,
    }
}

fn twist_about(rotation: LocalRotation, axis: Vector<BoneSpace>) -> LocalRotation {
    let [x, y, z, w] = rotation.xyzw();
    let projection = axis.scale(Vector::new(x, y, z).dot(axis));
    Rotation::try_from_xyzw([projection.0[0], projection.0[1], projection.0[2], w])
        .unwrap_or(Rotation::IDENTITY)
}

fn axis_twist_angle(twist: LocalRotation, axis: Vector<BoneSpace>) -> Angle {
    let [x, y, z, w] = twist.xyzw();
    Angle::from_radians(2.0 * Vector::<BoneSpace>::new(x, y, z).dot(axis).atan2(w))
}

fn quat_angle(q: LocalRotation) -> f32 {
    let [x, y, z, w] = q.xyzw();
    2.0 * (x * x + y * y + z * z).sqrt().atan2(w.abs())
}
