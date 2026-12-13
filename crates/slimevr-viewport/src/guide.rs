//! Calibration demonstrations on the live preview's anatomical rig. Forward is −Z.

use std::f32::consts::FRAC_PI_2;

use slimevr_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneSpace, BoneState, Point, Rotation, SkeletonProportions,
    Vector, WorldSpace,
};

use crate::StagedSkeletonPose;

const RIG: SkeletonProportions = SkeletonProportions::DEFAULT;
pub const HEIGHT_M: f32 = RIG.eye_height().0 / 0.936;
type Turn = Rotation<BoneSpace, WorldSpace>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideMotion {
    Stand,
    Step,
    Bend,
    Heels,
    Arms,
    Lean,
    HingeShift,
    PoseBack,
    PoseForward,
    PoseSide,
    PoseBackTiptoe,
    PoseForwardTiptoe,
    PoseSideTiptoe,
    PoseFeet,
}

fn ease(t: f32, start: f32, end: f32) -> f32 {
    let u = ((t - start) / (end - start)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn pitch(angle: f32) -> Turn {
    Turn::from_axis_angle(Vector::X, angle)
}

impl GuideMotion {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Stand" => Self::Stand,
            "Step" => Self::Step,
            "Bend" => Self::Bend,
            "Heels" => Self::Heels,
            "Arms" => Self::Arms,
            "Lean" => Self::Lean,
            "HingeShift" => Self::HingeShift,
            "PoseBack" => Self::PoseBack,
            "PoseForward" => Self::PoseForward,
            "PoseSide" => Self::PoseSide,
            "PoseBackTiptoe" => Self::PoseBackTiptoe,
            "PoseForwardTiptoe" => Self::PoseForwardTiptoe,
            "PoseSideTiptoe" => Self::PoseSideTiptoe,
            "PoseFeet" => Self::PoseFeet,
            _ => return None,
        })
    }

    #[must_use]
    pub const fn key_phase(self) -> f32 {
        match self {
            Self::HingeShift => 0.25,
            _ => 0.5,
        }
    }

    #[must_use]
    pub fn sample(self, phase: f32) -> StagedSkeletonPose {
        let t = phase.clamp(0.0, 1.0);
        let enter = ease(t, 0.08, 0.42);
        let amount = match self {
            Self::Bend | Self::Heels | Self::Arms | Self::Lean => enter - ease(t, 0.58, 0.92),
            _ => enter,
        };
        let mut ankles = [Vector::<WorldSpace>::new(0.0, RIG.foot_distance, -RIG.foot_shift); 2];
        let mut hip =
            Point::<WorldSpace>::new(0.0, RIG.upper_leg + RIG.lower_leg + RIG.foot_distance, 0.0);
        let mut torso = Turn::IDENTITY;
        let mut level_gaze = false;
        let mut foot = Turn::IDENTITY;
        match self {
            Self::Stand | Self::Arms | Self::Heels | Self::PoseFeet => {}
            Self::Step => {
                let lead = ease(t, 0.12, 0.42);
                let follow = ease(t, 0.58, 0.88);
                for (ankle, u) in ankles.iter_mut().zip([lead, follow]) {
                    ankle.0[2] += 0.18 - 0.36 * u;
                    ankle.0[1] += 0.08 * 4.0 * u * (1.0 - u);
                }
                let split = lead - follow;
                hip.0[2] = 0.18 * (1.0 - lead - follow);
                hip.0[1] -= 0.045 * split;
                hip.0[0] =
                    0.075 * (ease(t, 0.02, 0.22) - 2.0 * ease(t, 0.32, 0.68) + ease(t, 0.78, 0.98));
            }
            Self::Bend
            | Self::PoseBack
            | Self::PoseForward
            | Self::PoseSide
            | Self::PoseBackTiptoe
            | Self::PoseForwardTiptoe
            | Self::PoseSideTiptoe => {
                hip.0[1] -= 0.19 * amount;
                hip.0[2] += 0.115 * amount;
                torso = pitch(-0.25 * amount);
                level_gaze = self != Self::Bend;
            }
            Self::Lean | Self::HingeShift => {
                let angle = if self == Self::Lean {
                    0.47 * amount
                } else {
                    hip.0[0] = 0.115
                        * (ease(t, 0.5, 0.62) - 2.0 * ease(t, 0.65, 0.82) + ease(t, 0.85, 0.99));
                    0.88 * (ease(t, 0.03, 0.21) - ease(t, 0.29, 0.47))
                };
                hip.0[2] += 0.16 * angle.sin();
                hip.0[1] -= 0.045 * angle.sin().powi(2);
                torso = pitch(-angle);
            }
        }

        if matches!(
            self,
            Self::Heels
                | Self::PoseFeet
                | Self::PoseBackTiptoe
                | Self::PoseForwardTiptoe
                | Self::PoseSideTiptoe
        ) {
            foot = pitch(-0.58 * amount);
            // The toes stay flat while the ankle arcs around the ball of the foot.
            let span = RIG.tail_offset(Bone::LeftFoot);
            let lift = span.into_space() - foot.rotate_vector(span);
            hip = hip + lift;
            ankles = [ankles[0] + lift; 2];
        }
        // Preserve leg reach when transferring weight laterally.
        let reach = RIG.upper_leg + RIG.lower_leg;
        hip.0[1] -= reach - (reach * reach - hip.0[0] * hip.0[0]).sqrt();
        let legs = ankles.map(|ankle| leg(ankle - (hip - Point::ORIGIN)));
        let head = hip
            + torso.rotate_vector(Vector::Y.scale(RIG.eye_height().0 - reach - RIG.foot_distance));
        let mut arm_spread = 0.12;
        let mut upper = Turn::IDENTITY;
        let mut forearm = None;
        match self {
            Self::PoseBack | Self::PoseBackTiptoe => {
                upper = pitch(-0.65 * amount);
                forearm = Some(pitch(1.15 * amount));
            }
            Self::Arms | Self::PoseForward | Self::PoseForwardTiptoe => {
                upper = pitch(FRAC_PI_2 * amount);
            }
            Self::PoseSide | Self::PoseSideTiptoe => {
                arm_spread += (FRAC_PI_2 - arm_spread) * amount;
            }
            _ => {}
        }
        let [left, right] = [-arm_spread, arm_spread].map(|angle| {
            let spread = Turn::from_axis_angle(Vector::Z, angle);
            let arm = spread * upper.into_space::<BoneSpace, BoneSpace>();
            [
                arm,
                forearm.map_or(arm, |bend| {
                    spread * bend.into_space::<BoneSpace, BoneSpace>()
                }),
            ]
        });
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        for bone in Bone::ALL {
            let origin = bone.parent().map_or(head, |parent| {
                let state = bones[parent.index()];
                state.tail
                    + state
                        .rotation
                        .rotate_vector(RIG.head_offset(bone).into_space())
            });
            let rotation = match bone {
                Bone::Head if level_gaze => Turn::IDENTITY,
                Bone::LeftUpperLeg => legs[0][0],
                Bone::LeftLowerLeg => legs[0][1],
                Bone::RightUpperLeg => legs[1][0],
                Bone::RightLowerLeg => legs[1][1],
                Bone::LeftShoulder | Bone::RightShoulder => torso,
                Bone::LeftUpperArm => left[0],
                Bone::RightUpperArm => right[0],
                _ => match bone.region() {
                    BoneRegion::LeftArm | BoneRegion::LeftHand => left[1],
                    BoneRegion::RightArm | BoneRegion::RightHand => right[1],
                    BoneRegion::Feet => foot,
                    BoneRegion::Toes => Turn::IDENTITY,
                    _ => torso,
                },
            };
            let span = RIG.tail_offset(bone);
            let tail = origin + rotation.rotate_vector(span);
            let orientation = rotation * Rotation::from_two_vectors(Vector::Y.scale(-1.0), span);
            let mut state = BoneState::new(origin, tail, orientation).with_rotation(rotation);
            if bone.region() == BoneRegion::Feet {
                state.output_orientation = foot * Rotation::from_axis_angle(Vector::X, FRAC_PI_2);
            }
            bones[bone.index()] = state;
        }
        // Unlike a live engine frame, a clip has a stable identity at each sample time.
        let sequence = ((self as u64 + 1) << 32) | u64::from(t.to_bits());
        StagedSkeletonPose {
            sequence,
            bones,
            mounts: [None; BONE_COUNT],
        }
    }
}

// Solve in the vertical plane through the hip and ankle, with the knee facing forward.
fn leg(delta: Vector<WorldSpace>) -> [Turn; 2] {
    let [x, y, z] = delta.0;
    let thigh = RIG.upper_leg;
    let shin = RIG.tail_offset(Bone::LeftLowerLeg);
    let length = delta.length();
    let cos = (length * length + thigh * thigh - shin.dot(shin)) / (2.0 * length * thigh);
    let angle = (-z).atan2(x.hypot(y)) + cos.clamp(-1.0, 1.0).acos();
    let upper =
        Turn::from_axis_angle(Vector::Z, x.atan2(-y)) * Rotation::from_axis_angle(Vector::X, angle);
    let lower = Rotation::from_two_vectors(
        shin,
        delta - upper.rotate_vector(RIG.tail_offset(Bone::LeftUpperLeg)),
    );
    [upper, lower]
}

#[cfg(test)]
mod tests {
    use super::GuideMotion::*;
    use super::*;
    use Bone::*;

    const MOUNTING: [GuideMotion; 7] = [
        PoseBack,
        PoseForward,
        PoseSide,
        PoseBackTiptoe,
        PoseForwardTiptoe,
        PoseSideTiptoe,
        PoseFeet,
    ];

    #[test]
    fn clips_keep_rig_lengths_and_ground_contact() {
        for clip in [Stand, Step, Bend, Heels, Arms, Lean, HingeShift]
            .into_iter()
            .chain(MOUNTING)
        {
            for frame in 0..=100 {
                let pose = clip.sample(frame as f32 / 100.0);
                for bone in Bone::ALL {
                    let state = pose.bones[bone.index()];
                    assert!((state.length.0 - RIG.bone_length(bone).0).abs() < 1e-5);
                    assert!(state.head.0[1] >= -1e-5 && state.tail.0[1] >= -1e-5);
                    let down = Vector::Y.scale(-state.length.0);
                    let endpoint = state.head + state.geometric_orientation.rotate_vector(down);
                    assert!(endpoint.distance(state.tail) < 1e-5);
                }
                let toes = [LeftBigToe, RightBigToe].map(|toe| pose.bones[toe.index()].tail.0[1]);
                assert!(toes[0].min(toes[1]).abs() < 1e-5);
                if clip != Step {
                    assert!(toes[0].max(toes[1]).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn mounting_keeps_the_gaze_level_and_knees_in_line_with_the_feet() {
        for clip in MOUNTING {
            for phase in [0.0, 0.25, 0.5, 1.0] {
                let bones = clip.sample(phase).bones;
                assert_eq!(bones[Head.index()].rotation, Turn::IDENTITY);
                for bone in [LeftLowerLeg, RightLowerLeg, LeftFoot, RightFoot] {
                    let joint = bones[bone.index()].head.0;
                    assert!((joint[0].abs() - RIG.hips_width * 0.5).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn mounting_holds_the_target_with_both_toes_planted() {
        let standing = Stand.sample(0.0).bones;
        assert_eq!(Heels.sample(1.0).bones, standing);
        for clip in MOUNTING {
            assert_eq!(GuideMotion::parse(&format!("{clip:?}")), Some(clip));
            assert_eq!(clip.sample(0.0).bones, standing);
            let target = clip.sample(clip.key_phase()).bones;
            for t in [0.65, 0.85, 1.0] {
                assert_eq!(clip.sample(t).bones, target);
            }
            let halfway = clip.sample(0.25).bones;
            for (foot, toe) in [(LeftFoot, LeftBigToe), (RightFoot, RightBigToe)] {
                let lift = |bones: &[BoneState; BONE_COUNT]| {
                    bones[foot.index()].head.0[1] - standing[foot.index()].head.0[1]
                };
                for frame in [&halfway, &target] {
                    assert!(frame[toe.index()].tail.distance(standing[toe.index()].tail) < 1e-5);
                }
                if matches!(clip, PoseBack | PoseForward | PoseSide) {
                    assert!(lift(&target).abs() < 1e-5);
                } else {
                    assert!(lift(&target) > 0.04);
                    assert!(lift(&halfway) > 0.0 && lift(&halfway) < lift(&target));
                }
            }
            if clip == PoseFeet {
                assert_eq!(target, Heels.sample(Heels.key_phase()).bones);
                assert!(target[Head.index()].head.0[1] > RIG.eye_height().0 + 0.04);
                continue;
            }
            let hip = target[Hip.index()].tail;
            assert!(hip.0[1] < standing[Hip.index()].tail.0[1] - 0.12);
            assert!(target[Head.index()].head.0[2] < hip.0[2] - 0.15);
            for (leg, upper, lower, side) in [
                (LeftUpperLeg, LeftUpperArm, LeftLowerArm, -1.0),
                (RightUpperLeg, RightUpperArm, RightLowerArm, 1.0),
            ] {
                assert!(target[leg.index()].tail.0[2] < hip.0[2] - 0.2);
                let arm = target[upper.index()];
                let forearm = target[lower.index()];
                let elbow = arm.tail - arm.head;
                let wrist = forearm.tail - forearm.head;
                match clip {
                    PoseBack | PoseBackTiptoe => {
                        assert!(elbow.0[2] > 0.15 && wrist.0[2] < -0.2);
                        assert!(elbow.dot(wrist) < 0.0);
                    }
                    PoseForward | PoseForwardTiptoe => {
                        assert!(elbow.0[2] < -0.28 && wrist.0[2] < -0.26);
                        assert!(elbow.0[1].abs() < 1e-5 && wrist.0[1].abs() < 1e-5);
                    }
                    PoseSide | PoseSideTiptoe => {
                        assert!(side * elbow.0[0] > 0.28 && side * wrist.0[0] > 0.26);
                        assert!(elbow.0[1].abs() < 1e-5 && wrist.0[1].abs() < 1e-5);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[test]
    fn step_advances_each_foot_once_and_stops_together() {
        let feet =
            |t| [LeftFoot, RightFoot].map(|bone| Step.sample(t).bones[bone.index()].head.0[2]);
        let start = feet(0.0);
        let mut prev = start;
        for frame in 1..=100 {
            let next = feet(frame as f32 / 100.0);
            assert!(next[0] <= prev[0] + 1e-5 && next[1] <= prev[1] + 1e-5);
            prev = next;
        }
        let split = feet(Step.key_phase());
        assert!(split[1] - split[0] > 0.3);
        assert!((prev[0] - prev[1]).abs() < 1e-5 && start[0] - prev[0] > 0.3);
    }

    #[test]
    fn demonstration_targets_and_foot_mesh_follow_the_motion() {
        let peak =
            |clip: GuideMotion, bone: Bone| clip.sample(clip.key_phase()).bones[bone.index()];
        assert!(RIG.eye_height().0 - peak(Bend, Head).head.0[1] >= 0.16);
        assert!(peak(Bend, LeftUpperLeg).tail.0[2] < -0.1);
        let flat = peak(Stand, LeftFoot);
        let raised = peak(Heels, LeftFoot);
        assert!(raised.tail.distance(flat.tail) < 1e-5);
        assert!(raised.head.0[1] > flat.head.0[1] + 0.04);
        let forward = Vector::Y.scale(-1.0);
        assert!(flat.output_orientation.rotate_vector(forward).0[2] < -0.99);
        assert!(raised.output_orientation.rotate_vector(forward).0[1] < -0.5);
        for (hand, shoulder) in [(LeftHand, LeftShoulder), (RightHand, RightShoulder)] {
            for motion in [Stand, Step, Bend] {
                let down = peak(motion, hand).tail - peak(motion, shoulder).tail;
                assert!(down.0[1] < -0.58 && down.0[2].abs() < 1e-5);
            }
            let reach = peak(Arms, hand).tail - peak(Arms, shoulder).tail;
            assert!(reach.0[1].abs() < 1e-5 && reach.0[2] < -0.6);
        }
        assert!(peak(Lean, Head).head.0[2] < -0.2);
        assert!(peak(HingeShift, Head).head.0[2] < -0.35);
        for (phase, side) in [(0.63, 1.0), (0.83, -1.0)] {
            let pose = HingeShift.sample(phase);
            assert!(pose.bones[Hip.index()].tail.0[0] * side > 0.1);
            assert!(pose.bones[Head.index()].head.0[1] > RIG.eye_height().0 - 0.02);
        }
    }
}
