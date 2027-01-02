//! Calibration demonstrations on the live preview's anatomical rig. Forward is −Z.

use std::f32::consts::{FRAC_PI_2, TAU};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneSpace, BoneState, Point, Rotation, SkeletonProportions,
    Vector, WorldSpace,
};

use crate::StagedSkeletonPose;
use crate::math::{self, Vec3};
use crate::skeleton_scene::{CYAN, INK, LineColor, YELLOW, color as line_color};

const RIG: SkeletonProportions = SkeletonProportions::DEFAULT;
pub const HEIGHT_M: f32 = RIG.eye_height().0 / 0.936;
type Turn = Rotation<BoneSpace, WorldSpace>;

/// Upper bound on overlay line instances emitted by [`emit_cues`] for any motion.
#[cfg(any(feature = "gpu", test))]
pub(crate) const GUIDE_STROKES: usize = 256;

const EMERALD: LineColor = line_color([66, 232, 148], [0.054_48, 0.806_952, 0.296_138]);
const IVORY: LineColor = line_color([255, 250, 240], [1.0, 0.955_973, 0.871_367]);
const SLATE: LineColor = line_color([136, 152, 174], [0.246_201, 0.313_989, 0.423_268]);
const SOFT_CYAN: LineColor = line_color([56, 158, 186], [0.039_546, 0.341_914, 0.491_021]);

/// One guide demonstration sample, distinguishing continuous playback from a reduced-motion keyframe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GuideFrame {
    pub motion: GuideMotion,
    pub phase: f32,
    pub static_frame: bool,
}

impl GuideFrame {
    #[must_use]
    pub fn animated(motion: GuideMotion, elapsed_secs: f64) -> Self {
        Self {
            motion,
            phase: motion.loop_phase(elapsed_secs),
            static_frame: false,
        }
    }

    #[must_use]
    pub const fn keyframe(motion: GuideMotion) -> Self {
        Self {
            motion,
            phase: motion.key_phase(),
            static_frame: true,
        }
    }

    #[must_use]
    pub const fn at(motion: GuideMotion, phase: f32) -> Self {
        Self {
            motion,
            phase,
            static_frame: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideMotion {
    Stand,
    Step,
    Bend,
    ReachLeft,
    ReachRight,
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
    PoseDown,
    PoseDownTiptoe,
    MeasureLegFloor,
    MeasureLegKnee,
    MeasureLegHip,
    MeasureArms,
    MeasureArmsForward,
    MeasureArmsBent,
}

fn ease(t: f32, start: f32, end: f32) -> f32 {
    let u = ((t - start) / (end - start)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn pitch(angle: f32) -> Turn {
    Turn::from_axis_angle(Vector::X, angle)
}

fn lerp_point(a: Point<WorldSpace>, b: Point<WorldSpace>, t: f32) -> Point<WorldSpace> {
    Point::new(
        a.0[0] + (b.0[0] - a.0[0]) * t,
        a.0[1] + (b.0[1] - a.0[1]) * t,
        a.0[2] + (b.0[2] - a.0[2]) * t,
    )
}

impl GuideMotion {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Stand" => Self::Stand,
            "Step" => Self::Step,
            "Bend" => Self::Bend,
            "ReachLeft" => Self::ReachLeft,
            "ReachRight" => Self::ReachRight,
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
            "PoseDown" => Self::PoseDown,
            "PoseDownTiptoe" => Self::PoseDownTiptoe,
            "MeasureLegFloor" => Self::MeasureLegFloor,
            "MeasureLegKnee" => Self::MeasureLegKnee,
            "MeasureLegHip" => Self::MeasureLegHip,
            "MeasureArms" => Self::MeasureArms,
            "MeasureArmsForward" => Self::MeasureArmsForward,
            "MeasureArmsBent" => Self::MeasureArmsBent,
            _ => return None,
        })
    }

    #[must_use]
    pub const fn is_pose_hold(self) -> bool {
        matches!(
            self,
            Self::PoseBack
                | Self::PoseForward
                | Self::PoseSide
                | Self::PoseBackTiptoe
                | Self::PoseForwardTiptoe
                | Self::PoseSideTiptoe
                | Self::PoseFeet
                | Self::PoseDown
                | Self::PoseDownTiptoe
        )
    }

    /// Natural loop period in seconds shared across desktop and SteamVR demonstrations.
    #[must_use]
    pub const fn loop_duration_secs(self) -> f64 {
        match self {
            Self::Stand => 0.0,
            Self::Step => 2.8,
            Self::Heels => 2.2,
            Self::Bend | Self::Arms | Self::Lean | Self::ReachLeft | Self::ReachRight => 2.4,
            Self::HingeShift => 3.4,
            Self::PoseFeet => 2.6,
            Self::PoseBack
            | Self::PoseForward
            | Self::PoseSide
            | Self::PoseDown
            | Self::PoseBackTiptoe
            | Self::PoseForwardTiptoe
            | Self::PoseSideTiptoe
            | Self::PoseDownTiptoe => 3.2,
            Self::MeasureLegFloor
            | Self::MeasureLegKnee
            | Self::MeasureLegHip
            | Self::MeasureArmsForward
            | Self::MeasureArmsBent => 2.6,
            Self::MeasureArms => 2.8,
        }
    }

    /// Maps wall-clock elapsed seconds onto a seamless looping `sample()` phase in `[0.0, 1.0]`.
    #[must_use]
    pub fn loop_phase(self, elapsed_secs: f64) -> f32 {
        let duration = self.loop_duration_secs();
        if duration <= 0.0 {
            return 0.0;
        }
        let u = (elapsed_secs.max(0.0).rem_euclid(duration) / duration) as f32;
        if self.is_pose_hold() {
            // Pose clips hold their target from 0.42 onward; mirror the descent smoothly to stand back up.
            if u < 0.34 {
                0.08 + (u / 0.34) * 0.34
            } else if u < 0.72 {
                0.5
            } else if u < 0.92 {
                0.42 - ((u - 0.72) / 0.20) * 0.34
            } else {
                0.0
            }
        } else {
            u
        }
    }

    /// Static reduced-motion keyframe phase.
    #[must_use]
    pub const fn key_phase(self) -> f32 {
        match self {
            Self::Stand => 0.0,
            Self::Step => 0.88,
            Self::HingeShift => 0.25,
            Self::MeasureLegFloor
            | Self::MeasureLegKnee
            | Self::MeasureLegHip
            | Self::MeasureArms
            | Self::MeasureArmsForward
            | Self::MeasureArmsBent => 0.55,
            _ => 0.5,
        }
    }

    #[must_use]
    pub fn sample(self, phase: f32) -> StagedSkeletonPose {
        let t = phase.clamp(0.0, 1.0);
        let enter = ease(t, 0.08, 0.42);
        let measure_amount = ease(t, 0.10, 0.36) - ease(t, 0.74, 0.92);
        let amount = match self {
            Self::Bend
            | Self::Heels
            | Self::Arms
            | Self::Lean
            | Self::ReachLeft
            | Self::ReachRight => enter - ease(t, 0.58, 0.92),
            Self::MeasureLegFloor
            | Self::MeasureLegKnee
            | Self::MeasureLegHip
            | Self::MeasureArms
            | Self::MeasureArmsForward
            | Self::MeasureArmsBent => measure_amount,
            _ => enter,
        };
        let mut ankles = [Vector::<WorldSpace>::new(0.0, RIG.foot_distance, -RIG.foot_shift); 2];
        let mut hip =
            Point::<WorldSpace>::new(0.0, RIG.upper_leg + RIG.lower_leg + RIG.foot_distance, 0.0);
        let mut torso = Turn::IDENTITY;
        let mut pelvis = None;
        let mut arm_swing = 0.0;
        let mut level_gaze = false;
        let mut foot = Turn::IDENTITY;
        match self {
            Self::Stand
            | Self::Arms
            | Self::Heels
            | Self::PoseFeet
            | Self::MeasureLegHip
            | Self::MeasureArms
            | Self::MeasureArmsForward
            | Self::MeasureArmsBent => {
                level_gaze = matches!(
                    self,
                    Self::MeasureLegHip
                        | Self::MeasureArms
                        | Self::MeasureArmsForward
                        | Self::MeasureArmsBent
                );
            }
            Self::Step => {
                const STRIDE: f32 = 0.54;
                // Two distinct beats (left steps forward, brief beat, right follows side-by-side, settle).
                let lead = ease(t, 0.08, 0.38);
                let follow = ease(t, 0.48, 0.78);
                let split = lead - follow;
                let yaw = Turn::from_axis_angle(Vector::Y, -0.17 * split);
                pelvis = Some(yaw);
                torso = Turn::from_axis_angle(Vector::Y, 0.11 * split);
                level_gaze = true;
                arm_swing = 0.22 * split;

                // Carry the weight forward smoothly across both beats without rushing.
                let progress = 0.25 * (lead + follow) + 0.5 * ease(t, 0.08, 0.78);
                hip.0[2] = STRIDE * (0.5 - progress);
                hip.0[1] -= 0.064 * split;
                hip.0[0] =
                    0.08 * (ease(t, 0.02, 0.18) - 2.0 * ease(t, 0.32, 0.60) + ease(t, 0.66, 0.78));

                for (ankle, (bone, u)) in ankles
                    .iter_mut()
                    .zip([(Bone::LeftUpperLeg, lead), (Bone::RightUpperLeg, follow)])
                {
                    // Solve from the rotated hip socket without dragging the planted foot.
                    let socket = RIG.head_offset(bone).into_space();
                    *ankle = *ankle + (socket.into_space() - yaw.rotate_vector(socket));
                    ankle.0[2] += STRIDE * (0.5 - u);
                    ankle.0[1] += 0.080 * 4.0 * u * (1.0 - u);
                }
            }
            Self::Bend
            | Self::PoseDown
            | Self::PoseDownTiptoe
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
            Self::MeasureLegFloor => {
                // Crouch smoothly while keeping both feet flat so the right hand reaches floor height upright.
                hip.0[1] -= 0.48 * amount;
                hip.0[2] += 0.24 * amount;
                torso = pitch(-0.78 * amount);
                level_gaze = true;
            }
            Self::MeasureLegKnee => {
                // Keep both legs straight so knee height stays accurate; hinge forward at the hip to reach.
                let angle = 1.12 * amount;
                hip.0[2] += 0.16 * angle.sin();
                hip.0[1] -= 0.042 * angle.sin().powi(2);
                torso = pitch(-angle);
                level_gaze = true;
            }
            Self::ReachLeft | Self::ReachRight => {
                let yaw = if self == Self::ReachLeft { 0.52 } else { -0.52 };
                hip.0[1] -= 0.065 * amount;
                hip.0[2] += 0.045 * amount;
                pelvis = Some(Turn::IDENTITY);
                torso = Turn::from_axis_angle(Vector::Y, yaw * amount)
                    * Rotation::from_axis_angle(Vector::X, -0.42 * amount);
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
                | Self::PoseDownTiptoe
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
        let mut head = hip
            + torso.rotate_vector(Vector::Y.scale(RIG.eye_height().0 - reach - RIG.foot_distance));
        if let Some(pelvis) = pelvis {
            let span = RIG.tail_offset(Bone::Hip);
            head = head + (torso.rotate_vector(span) - pelvis.rotate_vector(span));
        }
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
            Self::MeasureArmsForward => {
                arm_spread *= 1.0 - amount;
                upper = pitch(FRAC_PI_2 * amount);
            }
            Self::MeasureArmsBent => {
                arm_spread *= 1.0 - 0.5 * amount;
                forearm = Some(pitch(FRAC_PI_2 * amount));
            }
            Self::PoseSide | Self::PoseSideTiptoe | Self::MeasureArms => {
                arm_spread += (FRAC_PI_2 - arm_spread) * amount;
            }
            _ => {}
        }
        let [left, mut right] = [-arm_spread, arm_spread].map(|angle| {
            let spread = Turn::from_axis_angle(Vector::Z, angle);
            if matches!(self, Self::ReachLeft | Self::ReachRight) {
                if (angle < 0.0) == (self == Self::ReachLeft) {
                    let inward = Turn::from_axis_angle(Vector::Z, angle * (1.0 - 2.0 * amount));
                    return [inward * Rotation::from_axis_angle(Vector::X, 0.16 * amount); 2];
                }
                let bend = Rotation::from_axis_angle(Vector::X, 0.65 * amount);
                return [spread, spread * bend];
            }
            let upper = if self == Self::Step {
                pitch(arm_swing.copysign(angle))
            } else {
                upper
            };
            let arm = spread * upper.into_space::<BoneSpace, BoneSpace>();
            [
                arm,
                forearm.map_or(arm, |bend| {
                    spread * bend.into_space::<BoneSpace, BoneSpace>()
                }),
            ]
        });

        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        // Build torso & legs first so right-arm IK can target the exact right knee / hip landmark.
        for bone in Bone::ALL {
            if matches!(
                self,
                Self::MeasureLegFloor | Self::MeasureLegKnee | Self::MeasureLegHip
            ) && matches!(bone.region(), BoneRegion::RightArm | BoneRegion::RightHand)
                && bone != Bone::RightShoulder
            {
                continue;
            }
            let origin = bone.parent().map_or(head, |parent| {
                let state = bones[parent.index()];
                state.tail
                    + state
                        .rotation
                        .rotate_vector(RIG.head_offset(bone).into_space())
            });
            let rotation = match bone {
                Bone::Head if level_gaze => Turn::IDENTITY,
                Bone::Hip => pelvis.unwrap_or(torso),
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

        // Solve right-arm 2-bone IK toward the exact anatomical landmark for leg quick-measure demos.
        if matches!(
            self,
            Self::MeasureLegFloor | Self::MeasureLegKnee | Self::MeasureLegHip
        ) {
            let shoulder_state = bones[Bone::RightShoulder.index()];
            let shoulder_pos = shoulder_state.tail
                + shoulder_state
                    .rotation
                    .rotate_vector(RIG.head_offset(Bone::RightUpperArm).into_space());
            let relaxed_wrist = shoulder_pos
                + right[0].rotate_vector(RIG.tail_offset(Bone::RightUpperArm))
                + right[1].rotate_vector(RIG.tail_offset(Bone::RightLowerArm));
            let target_wrist = match self {
                Self::MeasureLegFloor => {
                    let ankle = bones[Bone::RightFoot.index()].head;
                    Point::new(ankle.0[0] + 0.16, 0.21, ankle.0[2] - 0.08)
                }
                Self::MeasureLegKnee => {
                    let knee = bones[Bone::RightLowerLeg.index()].head;
                    Point::new(knee.0[0] + 0.13, knee.0[1] + 0.07, knee.0[2] - 0.02)
                }
                Self::MeasureLegHip => {
                    let hip_joint = bones[Bone::RightUpperLeg.index()].head;
                    Point::new(hip_joint.0[0] + 0.14, hip_joint.0[1] + 0.07, hip_joint.0[2])
                }
                _ => relaxed_wrist,
            };
            let wrist = lerp_point(relaxed_wrist, target_wrist, amount);
            let pole = Vector::new(0.45, 0.0, 0.90).normalize_or_zero();
            right = arm_ik(wrist - shoulder_pos, pole);
            for bone in Bone::ALL {
                if !matches!(bone.region(), BoneRegion::RightArm | BoneRegion::RightHand)
                    || bone == Bone::RightShoulder
                {
                    continue;
                }
                let origin = bone.parent().map_or(head, |parent| {
                    let state = bones[parent.index()];
                    state.tail
                        + state
                            .rotation
                            .rotate_vector(RIG.head_offset(bone).into_space())
                });
                let rotation = if bone == Bone::RightUpperArm {
                    right[0]
                } else {
                    right[1]
                };
                let span = RIG.tail_offset(bone);
                let tail = origin + rotation.rotate_vector(span);
                let orientation =
                    rotation * Rotation::from_two_vectors(Vector::Y.scale(-1.0), span);
                bones[bone.index()] =
                    BoneState::new(origin, tail, orientation).with_rotation(rotation);
            }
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

/// Optional subtle emissive tint highlighting active limbs or target regions during a guide frame.
#[must_use]
#[cfg(feature = "gpu")]
pub(crate) fn bone_highlight(frame: GuideFrame, bone: Bone) -> Option<([f32; 4], [f32; 4])> {
    let cyan_tint = ([0.72, 0.97, 1.0, 1.0], [0.16, 0.85, 1.0, 0.42]);
    let gold_tint = ([1.0, 0.94, 0.72, 1.0], [1.0, 0.72, 0.14, 0.44]);
    let emerald_tint = ([0.75, 1.0, 0.86, 1.0], [0.16, 0.88, 0.46, 0.36]);
    let t = frame.phase;
    match frame.motion {
        GuideMotion::Step => {
            if frame.static_frame || t >= 0.78 {
                if matches!(
                    bone,
                    Bone::LeftUpperLeg
                        | Bone::LeftLowerLeg
                        | Bone::LeftFoot
                        | Bone::RightUpperLeg
                        | Bone::RightLowerLeg
                        | Bone::RightFoot
                ) {
                    return Some(emerald_tint);
                }
            } else if t < 0.44 {
                if matches!(
                    bone,
                    Bone::LeftUpperLeg | Bone::LeftLowerLeg | Bone::LeftFoot
                ) {
                    return Some(cyan_tint);
                }
            } else if matches!(
                bone,
                Bone::RightUpperLeg | Bone::RightLowerLeg | Bone::RightFoot
            ) {
                return Some(gold_tint);
            }
            None
        }
        GuideMotion::Bend => matches!(
            bone,
            Bone::LeftUpperLeg | Bone::LeftLowerLeg | Bone::RightUpperLeg | Bone::RightLowerLeg
        )
        .then_some(cyan_tint),
        GuideMotion::Heels | GuideMotion::PoseFeet => {
            matches!(bone.region(), BoneRegion::Feet).then_some(cyan_tint)
        }
        GuideMotion::Arms => matches!(
            bone,
            Bone::LeftUpperArm
                | Bone::LeftLowerArm
                | Bone::LeftHand
                | Bone::RightUpperArm
                | Bone::RightLowerArm
                | Bone::RightHand
        )
        .then_some(cyan_tint),
        GuideMotion::MeasureArms => matches!(
            bone,
            Bone::LeftUpperArm | Bone::LeftLowerArm | Bone::RightUpperArm | Bone::RightLowerArm
        )
        .then_some(cyan_tint),
        GuideMotion::MeasureArmsForward => match bone {
            Bone::LeftShoulder | Bone::RightShoulder => Some(gold_tint),
            Bone::LeftUpperArm | Bone::LeftLowerArm | Bone::RightUpperArm | Bone::RightLowerArm => {
                Some(cyan_tint)
            }
            _ => None,
        },
        GuideMotion::MeasureArmsBent => match bone {
            Bone::LeftUpperArm | Bone::RightUpperArm => Some(emerald_tint),
            Bone::LeftLowerArm | Bone::RightLowerArm => Some(cyan_tint),
            _ => None,
        },
        GuideMotion::Lean => matches!(
            bone,
            Bone::UpperChest | Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist
        )
        .then_some(cyan_tint),
        GuideMotion::ReachLeft => {
            matches!(bone, Bone::LeftLowerLeg | Bone::LeftHand).then_some(cyan_tint)
        }
        GuideMotion::ReachRight => {
            matches!(bone, Bone::RightLowerLeg | Bone::RightHand).then_some(cyan_tint)
        }
        GuideMotion::MeasureLegFloor => {
            matches!(bone, Bone::RightLowerArm | Bone::RightHand).then_some(cyan_tint)
        }
        GuideMotion::MeasureLegKnee => {
            matches!(bone, Bone::RightLowerLeg | Bone::RightUpperLeg).then_some(cyan_tint)
        }
        GuideMotion::MeasureLegHip => {
            matches!(bone, Bone::Hip | Bone::RightUpperLeg).then_some(cyan_tint)
        }
        _ => None,
    }
}

struct CuePen<F>(F);

impl<F: FnMut([Vec3; 2], f32, LineColor)> CuePen<F> {
    fn raw(&mut self, a: Vec3, b: Vec3, radius: f32, color: LineColor) {
        (self.0)([a, b], radius, color);
    }

    fn outlined(&mut self, a: Vec3, b: Vec3, radius: f32, color: LineColor) {
        (self.0)([a, b], radius + 1.15, INK);
        (self.0)([a, b], radius, color);
    }

    fn ring_xz(
        &mut self,
        center: Vec3,
        radius_m: f32,
        segments: usize,
        width: f32,
        color: LineColor,
        with_ink: bool,
    ) {
        for i in 0..segments {
            let a0 = (i as f32 / segments as f32) * TAU;
            let a1 = ((i + 1) as f32 / segments as f32) * TAU;
            let p0 = [
                center[0] + radius_m * a0.cos(),
                center[1],
                center[2] + radius_m * a0.sin(),
            ];
            let p1 = [
                center[0] + radius_m * a1.cos(),
                center[1],
                center[2] + radius_m * a1.sin(),
            ];
            if with_ink {
                self.outlined(p0, p1, width, color);
            } else {
                self.raw(p0, p1, width, color);
            }
        }
    }

    fn arrow(
        &mut self,
        start: Vec3,
        end: Vec3,
        head_len: f32,
        side_hint: Vec3,
        width: f32,
        color: LineColor,
    ) {
        self.outlined(start, end, width, color);
        let dir = math::unit(math::sub(end, start));
        let mut wing = math::cross(dir, side_hint);
        if math::length(wing) < 1e-4 {
            wing = math::cross(dir, [0.0, 1.0, 0.0]);
        }
        let wing = math::scale(math::unit(wing), head_len * 0.58);
        let base = math::sub(end, math::scale(dir, head_len));
        self.outlined(end, math::add(base, wing), width, color);
        self.outlined(end, math::sub(base, wing), width, color);
    }

    fn controller(&mut self, grip_center: Vec3, ring_color: LineColor, show_plumb: bool) {
        let bottom = [
            grip_center[0],
            (grip_center[1] - 0.065).max(0.01),
            grip_center[2],
        ];
        let top = [grip_center[0], grip_center[1] + 0.055, grip_center[2]];
        self.outlined(bottom, top, 2.5, SLATE);
        let ring_center = [grip_center[0], grip_center[1] + 0.035, grip_center[2]];
        self.ring_xz(ring_center, 0.048, 12, 1.6, ring_color, true);
        // Bright tracking center dot so the user sees which part aligns with the landmark.
        self.outlined(grip_center, grip_center, 3.6, IVORY);
        self.raw(grip_center, grip_center, 2.2, YELLOW);
        if show_plumb {
            let top_axis = [grip_center[0], grip_center[1] + 0.14, grip_center[2]];
            let bot_axis = [
                grip_center[0],
                (grip_center[1] - 0.11).max(0.005),
                grip_center[2],
            ];
            self.raw(bot_axis, top_axis, 1.1, SOFT_CYAN);
        }
    }
}

/// Emits restrained procedural 3D strokes (footprints, arrows, target rings, controllers) for a guide frame.
pub(crate) fn emit_cues(
    frame: GuideFrame,
    pose: &StagedSkeletonPose,
    draw: impl FnMut([Vec3; 2], f32, LineColor),
) {
    let mut pen = CuePen(draw);
    let bones = &pose.bones;
    let t = frame.phase;
    match frame.motion {
        GuideMotion::Stand => {}
        GuideMotion::Step => {
            const STRIDE: f32 = 0.54;
            let foot_x = RIG.hips_width * 0.5;
            let z_start = 0.5 * STRIDE - RIG.foot_shift;
            let z_end = -0.5 * STRIDE - RIG.foot_shift;
            let y = 0.006;
            let left_start = [-foot_x, y, z_start];
            let right_start = [foot_x, y, z_start];
            let left_end = [-foot_x, y, z_end];
            let right_end = [foot_x, y, z_end];

            // Subtle start footprints stay visible so both steps' origin is unmistakable.
            pen.ring_xz(left_start, 0.075, 10, 1.1, SLATE, false);
            pen.ring_xz(right_start, 0.075, 10, 1.1, SLATE, false);

            let (left_color, right_color) = if frame.static_frame || t >= 0.78 {
                (EMERALD, EMERALD)
            } else if t < 0.44 {
                (CYAN, SOFT_CYAN)
            } else {
                (EMERALD, YELLOW)
            };

            pen.ring_xz(left_end, 0.088, 12, 1.65, left_color, true);
            pen.ring_xz(right_end, 0.088, 12, 1.65, right_color, true);

            // Forward step arrows for BOTH left and right feet so users immediately see both feet advance.
            let left_a = [-foot_x, y + 0.004, z_start - 0.10];
            let left_b = [-foot_x, y + 0.004, z_end + 0.11];
            let right_a = [foot_x, y + 0.004, z_start - 0.10];
            let right_b = [foot_x, y + 0.004, z_end + 0.11];
            if frame.static_frame {
                pen.arrow(left_a, left_b, 0.07, [0.0, 1.0, 0.0], 1.7, CYAN);
                pen.arrow(right_a, right_b, 0.07, [0.0, 1.0, 0.0], 1.7, YELLOW);
            } else if t < 0.44 {
                pen.arrow(left_a, left_b, 0.07, [0.0, 1.0, 0.0], 1.8, CYAN);
                pen.arrow(right_a, right_b, 0.055, [0.0, 1.0, 0.0], 1.1, SOFT_CYAN);
            } else if t < 0.80 {
                pen.arrow(left_a, left_b, 0.055, [0.0, 1.0, 0.0], 1.1, EMERALD);
                pen.arrow(right_a, right_b, 0.075, [0.0, 1.0, 0.0], 1.9, YELLOW);
            } else {
                // Settled parallel stance indicator bar between both arrived feet.
                pen.outlined(
                    [-foot_x - 0.07, y + 0.004, z_end],
                    [foot_x + 0.07, y + 0.004, z_end],
                    1.5,
                    EMERALD,
                );
            }
        }
        GuideMotion::Bend => {
            for bone in [Bone::LeftLowerLeg, Bone::RightLowerLeg] {
                let knee = bones[bone.index()].head.0;
                pen.arrow(
                    [knee[0], knee[1], knee[2] - 0.05],
                    [knee[0], knee[1], knee[2] - 0.22],
                    0.06,
                    [0.0, 1.0, 0.0],
                    1.6,
                    CYAN,
                );
            }
            for foot in [Bone::LeftFoot, Bone::RightFoot] {
                let heel = bones[foot.index()].head.0;
                pen.outlined(
                    [heel[0] - 0.05, 0.008, heel[2]],
                    [heel[0] + 0.05, 0.008, heel[2]],
                    1.4,
                    EMERALD,
                );
            }
        }
        GuideMotion::Heels | GuideMotion::PoseFeet => {
            for foot in [Bone::LeftFoot, Bone::RightFoot] {
                let heel = bones[foot.index()].head.0;
                pen.arrow(
                    [heel[0], 0.02, heel[2] + 0.08],
                    [heel[0], 0.19, heel[2] + 0.08],
                    0.055,
                    [1.0, 0.0, 0.0],
                    1.6,
                    CYAN,
                );
            }
        }
        GuideMotion::Arms => {
            for shoulder in [Bone::LeftUpperArm, Bone::RightUpperArm] {
                let sh = bones[shoulder.index()].head.0;
                let end = [sh[0], sh[1], sh[2] - 0.56];
                pen.arrow(
                    [sh[0], sh[1], sh[2] - 0.12],
                    end,
                    0.065,
                    [0.0, 1.0, 0.0],
                    1.5,
                    CYAN,
                );
            }
        }
        GuideMotion::Lean => {
            let chest = bones[Bone::UpperChest.index()].head.0;
            pen.arrow(
                [chest[0], chest[1] + 0.03, chest[2] - 0.10],
                [chest[0], chest[1] - 0.08, chest[2] - 0.34],
                0.065,
                [1.0, 0.0, 0.0],
                1.6,
                CYAN,
            );
        }
        GuideMotion::ReachLeft => {
            let knee = bones[Bone::LeftLowerLeg.index()].head.0;
            pen.ring_xz(knee, 0.085, 12, 1.6, CYAN, true);
        }
        GuideMotion::ReachRight => {
            let knee = bones[Bone::RightLowerLeg.index()].head.0;
            pen.ring_xz(knee, 0.085, 12, 1.6, CYAN, true);
        }
        GuideMotion::HingeShift => {
            if frame.static_frame || t < 0.5 {
                let chest = bones[Bone::UpperChest.index()].head.0;
                pen.arrow(
                    [chest[0], chest[1], chest[2] - 0.10],
                    [chest[0], chest[1] - 0.10, chest[2] - 0.34],
                    0.065,
                    [1.0, 0.0, 0.0],
                    1.6,
                    CYAN,
                );
            } else {
                let hip = bones[Bone::Hip.index()].tail.0;
                pen.arrow(
                    [hip[0] - 0.08, hip[1], hip[2]],
                    [hip[0] - 0.28, hip[1], hip[2]],
                    0.06,
                    [0.0, 1.0, 0.0],
                    1.5,
                    CYAN,
                );
                pen.arrow(
                    [hip[0] + 0.08, hip[1], hip[2]],
                    [hip[0] + 0.28, hip[1], hip[2]],
                    0.06,
                    [0.0, 1.0, 0.0],
                    1.5,
                    YELLOW,
                );
            }
        }
        GuideMotion::MeasureLegFloor => {
            let wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let ctrl = [wrist[0], (wrist[1] - 0.08).max(0.055), wrist[2]];
            pen.controller(ctrl, CYAN, true);
            let floor_pt = [ctrl[0], 0.008, ctrl[2]];
            pen.ring_xz(floor_pt, 0.11, 14, 1.75, EMERALD, true);
            pen.outlined(ctrl, floor_pt, 1.2, YELLOW);
        }
        GuideMotion::MeasureLegKnee => {
            let knee = bones[Bone::RightLowerLeg.index()].head.0;
            let wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let ctrl = [wrist[0], wrist[1] - 0.06, wrist[2]];
            pen.ring_xz(knee, 0.095, 14, 1.75, CYAN, true);
            pen.controller(ctrl, CYAN, true);
            pen.arrow(
                [ctrl[0] - 0.03, ctrl[1], ctrl[2]],
                [knee[0] + 0.06, knee[1], knee[2]],
                0.045,
                [0.0, 1.0, 0.0],
                1.5,
                YELLOW,
            );
        }
        GuideMotion::MeasureLegHip => {
            let hip_joint = bones[Bone::RightUpperLeg.index()].head.0;
            let wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let ctrl = [wrist[0], wrist[1] - 0.06, wrist[2]];
            pen.ring_xz(hip_joint, 0.115, 14, 1.75, CYAN, true);
            pen.controller(ctrl, CYAN, true);
            pen.arrow(
                [ctrl[0] - 0.03, ctrl[1], ctrl[2]],
                [hip_joint[0] + 0.07, hip_joint[1], hip_joint[2]],
                0.045,
                [0.0, 1.0, 0.0],
                1.5,
                YELLOW,
            );
        }
        GuideMotion::MeasureArms => {
            let l_sh = bones[Bone::LeftUpperArm.index()].head.0;
            let r_sh = bones[Bone::RightUpperArm.index()].head.0;
            let l_wrist = bones[Bone::LeftLowerArm.index()].tail.0;
            let r_wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let l_hand = bones[Bone::LeftHand.index()].tail.0;
            let r_hand = bones[Bone::RightHand.index()].tail.0;
            pen.controller(l_hand, CYAN, false);
            pen.controller(r_hand, CYAN, false);
            // Highlight wrist joints because solver IK targets wrist positions rather than fingertips.
            for wrist in [l_wrist, r_wrist] {
                pen.outlined(wrist, wrist, 3.8, IVORY);
                pen.raw(wrist, wrist, 2.3, EMERALD);
            }
            let sh_y = 0.5 * (l_sh[1] + r_sh[1]);
            let sh_z = 0.5 * (l_sh[2] + r_sh[2]);
            pen.outlined([l_sh[0], sh_y, sh_z], [r_sh[0], sh_y, sh_z], 1.4, SOFT_CYAN);
            pen.outlined(l_sh, l_wrist, 1.6, EMERALD);
            pen.outlined(r_sh, r_wrist, 1.6, EMERALD);
            let active_out = frame.static_frame || (0.28..=0.80).contains(&t);
            if active_out {
                pen.arrow(
                    [l_hand[0] - 0.05, l_hand[1], l_hand[2]],
                    [l_hand[0] - 0.21, l_hand[1], l_hand[2]],
                    0.055,
                    [0.0, 1.0, 0.0],
                    1.6,
                    YELLOW,
                );
                pen.arrow(
                    [r_hand[0] + 0.05, r_hand[1], r_hand[2]],
                    [r_hand[0] + 0.21, r_hand[1], r_hand[2]],
                    0.055,
                    [0.0, 1.0, 0.0],
                    1.6,
                    YELLOW,
                );
            }
        }
        GuideMotion::MeasureArmsForward => {
            let l_sh = bones[Bone::LeftUpperArm.index()].head.0;
            let r_sh = bones[Bone::RightUpperArm.index()].head.0;
            let l_wrist = bones[Bone::LeftLowerArm.index()].tail.0;
            let r_wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let l_hand = bones[Bone::LeftHand.index()].tail.0;
            let r_hand = bones[Bone::RightHand.index()].tail.0;
            pen.controller(l_hand, CYAN, false);
            pen.controller(r_hand, CYAN, false);
            for wrist in [l_wrist, r_wrist] {
                pen.outlined(wrist, wrist, 3.8, IVORY);
                pen.raw(wrist, wrist, 2.3, EMERALD);
            }
            let sh_y = 0.5 * (l_sh[1] + r_sh[1]);
            let sh_z = 0.5 * (l_sh[2] + r_sh[2]);
            pen.outlined([l_sh[0], sh_y, sh_z], [r_sh[0], sh_y, sh_z], 1.9, YELLOW);
            pen.outlined(l_sh, l_wrist, 1.6, EMERALD);
            pen.outlined(r_sh, r_wrist, 1.6, EMERALD);
            let active_fwd = frame.static_frame || (0.28..=0.80).contains(&t);
            if active_fwd {
                for hand in [l_hand, r_hand] {
                    pen.arrow(
                        [hand[0], hand[1], hand[2] - 0.05],
                        [hand[0], hand[1], hand[2] - 0.21],
                        0.055,
                        [0.0, 1.0, 0.0],
                        1.6,
                        CYAN,
                    );
                }
            }
        }
        GuideMotion::MeasureArmsBent => {
            let l_sh = bones[Bone::LeftUpperArm.index()].head.0;
            let r_sh = bones[Bone::RightUpperArm.index()].head.0;
            let l_elbow = bones[Bone::LeftLowerArm.index()].head.0;
            let r_elbow = bones[Bone::RightLowerArm.index()].head.0;
            let l_wrist = bones[Bone::LeftLowerArm.index()].tail.0;
            let r_wrist = bones[Bone::RightLowerArm.index()].tail.0;
            let l_hand = bones[Bone::LeftHand.index()].tail.0;
            let r_hand = bones[Bone::RightHand.index()].tail.0;
            pen.controller(l_hand, CYAN, false);
            pen.controller(r_hand, CYAN, false);
            for wrist in [l_wrist, r_wrist] {
                pen.outlined(wrist, wrist, 3.8, IVORY);
                pen.raw(wrist, wrist, 2.3, EMERALD);
            }
            pen.outlined(l_sh, l_elbow, 1.6, EMERALD);
            pen.outlined(r_sh, r_elbow, 1.6, EMERALD);
            pen.outlined(l_elbow, l_wrist, 1.6, CYAN);
            pen.outlined(r_elbow, r_wrist, 1.6, CYAN);
            let active_bent = frame.static_frame || (0.28..=0.80).contains(&t);
            if active_bent {
                const S: f32 = 0.065;
                for e in [l_elbow, r_elbow] {
                    let up = [e[0], e[1] + S, e[2]];
                    let corner = [e[0], e[1] + S, e[2] - S];
                    let fwd = [e[0], e[1], e[2] - S];
                    pen.outlined(up, corner, 1.5, YELLOW);
                    pen.outlined(corner, fwd, 1.5, YELLOW);
                }
            }
        }
        GuideMotion::PoseBackTiptoe
        | GuideMotion::PoseForwardTiptoe
        | GuideMotion::PoseSideTiptoe
        | GuideMotion::PoseDownTiptoe => {
            for foot in [Bone::LeftFoot, Bone::RightFoot] {
                let heel = bones[foot.index()].head.0;
                pen.arrow(
                    [heel[0], 0.02, heel[2] + 0.07],
                    [heel[0], 0.14, heel[2] + 0.07],
                    0.045,
                    [1.0, 0.0, 0.0],
                    1.4,
                    CYAN,
                );
            }
        }
        GuideMotion::PoseBack
        | GuideMotion::PoseForward
        | GuideMotion::PoseSide
        | GuideMotion::PoseDown => {}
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

// Two-bone IK for the right arm with an outward/backward elbow pole so rig bone lengths stay exact.
fn arm_ik(delta: Vector<WorldSpace>, pole: Vector<WorldSpace>) -> [Turn; 2] {
    let upper_span = RIG.tail_offset(Bone::RightUpperArm);
    let lower_span = RIG.tail_offset(Bone::RightLowerArm);
    let l1 = RIG.upper_arm;
    let l2 = RIG.lower_arm;
    let raw_len = delta.length();
    let dir = if raw_len > 1e-4 {
        delta.scale(raw_len.recip())
    } else {
        Vector::new(0.0, -1.0, 0.0)
    };
    let d = raw_len.clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.995);
    let cos_a = ((d * d + l1 * l1 - l2 * l2) / (2.0 * d * l1)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let mut perp = pole - dir.scale(pole.dot(dir));
    if perp.length_sq() < 1e-6 {
        perp = Vector::Z - dir.scale(Vector::Z.dot(dir));
    }
    let bend = perp.normalize_or_zero();
    let elbow_dir = dir.scale(cos_a) + bend.scale(sin_a);
    let upper_vec = elbow_dir.scale(l1);
    let lower_vec = dir.scale(d) - upper_vec;
    let upper = Rotation::from_two_vectors(upper_span, upper_vec);
    let lower = Rotation::from_two_vectors(lower_span, lower_vec);
    [upper, lower]
}

#[cfg(test)]
mod tests {
    use super::GuideMotion::*;
    use super::*;
    use Bone::*;

    const MOUNTING: [GuideMotion; 9] = [
        PoseDown,
        PoseDownTiptoe,
        PoseBack,
        PoseForward,
        PoseSide,
        PoseBackTiptoe,
        PoseForwardTiptoe,
        PoseSideTiptoe,
        PoseFeet,
    ];

    const MEASURE: [GuideMotion; 6] = [
        MeasureLegFloor,
        MeasureLegKnee,
        MeasureLegHip,
        MeasureArms,
        MeasureArmsForward,
        MeasureArmsBent,
    ];

    #[test]
    fn clips_keep_rig_lengths_and_ground_contact() {
        for clip in [
            Stand, Step, Bend, ReachLeft, ReachRight, Heels, Arms, Lean, HingeShift,
        ]
        .into_iter()
        .chain(MOUNTING)
        .chain(MEASURE)
        {
            assert_eq!(GuideMotion::parse(&format!("{clip:?}")), Some(clip));
            for frame in 0..=100 {
                let phase = frame as f32 / 100.0;
                let pose = clip.sample(phase);
                for bone in Bone::ALL {
                    let state = pose.bones[bone.index()];
                    assert!(
                        (state.length.0 - RIG.bone_length(bone).0).abs() < 1e-5,
                        "{clip:?} {bone:?} at {phase}"
                    );
                    assert!(
                        state.head.0[1] >= -1e-5 && state.tail.0[1] >= -1e-5,
                        "{clip:?} {bone:?} below floor at {phase}: head={}, tail={}",
                        state.head.0[1],
                        state.tail.0[1]
                    );
                    let down = Vector::Y.scale(-state.length.0);
                    let endpoint = state.head + state.geometric_orientation.rotate_vector(down);
                    assert!(endpoint.distance(state.tail) < 1e-5);
                }
                let toes = [LeftBigToe, RightBigToe].map(|toe| pose.bones[toe.index()].tail.0[1]);
                assert!(toes[0].min(toes[1]).abs() < 1e-5);
                if clip != Step {
                    assert!(toes[0].max(toes[1]).abs() < 1e-5);
                }
                // Ensure procedural guide cues always fit within the shared line buffer budget.
                for static_frame in [false, true] {
                    let mut count = 0usize;
                    emit_cues(
                        GuideFrame {
                            motion: clip,
                            phase,
                            static_frame,
                        },
                        &pose,
                        |_, _, _| count += 1,
                    );
                    assert!(
                        count <= GUIDE_STROKES,
                        "{clip:?} static={static_frame} phase={phase} emitted {count} > {GUIDE_STROKES}"
                    );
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
                if matches!(clip, PoseDown | PoseBack | PoseForward | PoseSide) {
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
                    PoseDown | PoseDownTiptoe => {
                        assert!(elbow.0[1] < -0.28 && wrist.0[1] < -0.26);
                        assert!(elbow.0[2].abs() < 1e-5 && wrist.0[2].abs() < 1e-5);
                    }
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
    fn step_advances_each_foot_once_and_stops_together_including_keyframe() {
        let feet =
            |t| [LeftFoot, RightFoot].map(|bone| Step.sample(t).bones[bone.index()].head.0[2]);
        let start = feet(0.0);
        let mut prev = start;
        for frame in 1..=100 {
            let next = feet(frame as f32 / 100.0);
            assert!(next[0] <= prev[0] + 1e-5 && next[1] <= prev[1] + 1e-5);
            prev = next;
        }
        // Mid-stride beat clearly separates left lead foot from trailing right foot.
        let split = feet(0.43);
        assert!(split[1] - split[0] > 0.5);
        // Settled keyframe shows BOTH feet side-by-side ahead of start, not left-foot-only.
        let settled = feet(Step.key_phase());
        assert!((settled[0] - settled[1]).abs() < 1e-5 && start[0] - settled[0] > 0.5);
        assert!((prev[0] - prev[1]).abs() < 1e-5 && start[0] - prev[0] > 0.5);
    }

    #[test]
    fn step_turns_the_hips_and_shoulders_oppositely_without_turning_the_gaze() {
        let start = Step.sample(0.0).bones;
        let end = Step.sample(1.0).bones;
        for frame in 0..=100 {
            let t = frame as f32 / 100.0;
            let bones = Step.sample(t).bones;
            assert_eq!(bones[Head.index()].rotation, Turn::IDENTITY);
            let (foot, planted) = if frame <= 44 {
                (RightFoot, &start)
            } else {
                (LeftFoot, &end)
            };
            let i = foot.index();
            assert!(bones[i].head.distance(planted[i].head) < 0.001);
            assert!(bones[i].tail.distance(planted[i].tail) < 0.001);
        }
        let split = Step.sample(0.43).bones;
        let z = |bone: Bone| split[bone.index()].head.0[2];
        assert!(z(LeftUpperLeg) < z(RightUpperLeg));
        assert!(z(RightUpperArm) < z(LeftUpperArm));
        assert!(z(RightHand) < z(LeftHand) - 0.15);
        for hand in [LeftHand, RightHand] {
            assert!((end[hand.index()].tail.0[2] - end[Hip.index()].tail.0[2]).abs() < 1e-5);
        }
    }

    #[test]
    fn measurement_clips_demonstrate_controller_alignment_and_t_pose() {
        let standing = Stand.sample(0.0).bones;
        let floor = MeasureLegFloor.sample(MeasureLegFloor.key_phase()).bones;
        assert!(floor[RightLowerArm.index()].tail.0[1] < 0.30);

        let knee = MeasureLegKnee.sample(MeasureLegKnee.key_phase()).bones;
        // Knee height stays close to standing knee height (legs stay straight).
        assert!(
            (knee[RightLowerLeg.index()].head.0[1] - standing[RightLowerLeg.index()].head.0[1])
                .abs()
                < 0.03
        );
        let knee_wrist = knee[RightLowerArm.index()].tail.0;
        let knee_joint = knee[RightLowerLeg.index()].head.0;
        assert!((knee_wrist[1] - knee_joint[1]).abs() < 0.15);
        assert!(knee_wrist[0] > knee_joint[0] + 0.05);

        let hip = MeasureLegHip.sample(MeasureLegHip.key_phase()).bones;
        assert!((hip[Head.index()].head.0[1] - standing[Head.index()].head.0[1]).abs() < 1e-4);
        let hip_wrist = hip[RightLowerArm.index()].tail.0;
        let hip_joint = hip[RightUpperLeg.index()].head.0;
        assert!((hip_wrist[1] - hip_joint[1]).abs() < 0.15);
        assert!(hip_wrist[0] > hip_joint[0] + 0.05);

        let arms = MeasureArms.sample(MeasureArms.key_phase()).bones;
        assert_eq!(arms[Head.index()].rotation, Turn::IDENTITY);
        for (hand, shoulder, side) in [
            (LeftHand, LeftUpperArm, -1.0),
            (RightHand, RightUpperArm, 1.0),
        ] {
            let reach = arms[hand.index()].tail - arms[shoulder.index()].head;
            assert!(side * reach.0[0] > 0.55);
            assert!(reach.0[1].abs() < 0.03);
            assert!(reach.0[2].abs() < 0.03);
        }

        let forward = MeasureArmsForward
            .sample(MeasureArmsForward.key_phase())
            .bones;
        assert_eq!(forward[Head.index()].rotation, Turn::IDENTITY);
        for (wrist, shoulder) in [(LeftLowerArm, LeftUpperArm), (RightLowerArm, RightUpperArm)] {
            let reach = forward[wrist.index()].tail - forward[shoulder.index()].head;
            assert!(reach.0[2] < -0.50);
            assert!(reach.0[0].abs() < 0.03);
            assert!(reach.0[1].abs() < 0.03);
        }

        let bent = MeasureArmsBent.sample(MeasureArmsBent.key_phase()).bones;
        assert_eq!(bent[Head.index()].rotation, Turn::IDENTITY);
        for (upper, lower) in [(LeftUpperArm, LeftLowerArm), (RightUpperArm, RightLowerArm)] {
            let u = bent[upper.index()].tail - bent[upper.index()].head;
            let l = bent[lower.index()].tail - bent[lower.index()].head;
            assert!(u.0[1] < -0.22 && u.0[2].abs() < 0.02);
            assert!(l.0[2] < -0.22 && l.0[1].abs() < 0.02);
            assert!(u.dot(l).abs() < 0.01);
        }
    }

    #[test]
    fn loop_phase_covers_full_cycle_including_hinge_shift_and_pose_return() {
        assert!(Step.loop_duration_secs() < 3.0);
        // HingeShift reaches both hinge (t < 0.5) and lateral hip shift (t > 0.5).
        assert!(HingeShift.loop_phase(HingeShift.loop_duration_secs() * 0.75) > 0.7);
        // Pose clips enter, hold at 0.5, and return smoothly to standing.
        let d = PoseDown.loop_duration_secs();
        assert!((PoseDown.loop_phase(d * 0.50) - 0.5).abs() < 1e-4);
        assert!(PoseDown.loop_phase(d * 0.96) < 0.05);
    }

    #[test]
    fn squat_and_reaches_return_to_standing_without_moving_either_foot() {
        let standing = Stand.sample(0.0).bones;
        for clip in [Bend, ReachLeft, ReachRight] {
            assert_eq!(GuideMotion::parse(&format!("{clip:?}")), Some(clip));
            for t in [0.0, 1.0] {
                assert_eq!(clip.sample(t).bones, standing);
            }
            for frame in 0..=100 {
                let bones = clip.sample(frame as f32 / 100.0).bones;
                for foot in [LeftFoot.index(), RightFoot.index()] {
                    assert!(bones[foot].head.distance(standing[foot].head) < 1e-5);
                    assert!(bones[foot].tail.distance(standing[foot].tail) < 1e-5);
                }
            }
        }
        let squat = Bend.sample(Bend.key_phase()).bones;
        let drop = standing[Hip.index()].tail.0[1] - squat[Hip.index()].tail.0[1];
        assert!((0.16..0.25).contains(&drop));
        assert!(squat[Hip.index()].tail.0[2] > 0.08);
    }

    #[test]
    fn held_reaches_turn_and_bend_toward_the_named_knee() {
        for (clip, side, hand, knee) in [
            (ReachLeft, -1.0, LeftHand, LeftLowerLeg),
            (ReachRight, 1.0, RightHand, RightLowerLeg),
        ] {
            let bones = clip.sample(clip.key_phase()).bones;
            let head = bones[Head.index()].head;
            assert!(head.0[0] * side > 0.1);
            assert!((-0.3..-0.15).contains(&head.0[2]));
            let shoulders = bones[RightShoulder.index()].tail - bones[LeftShoulder.index()].tail;
            assert!(shoulders.0[2] * side > 0.12);
            let palm = bones[hand.index()].tail;
            let knee = bones[knee.index()].head;
            assert!(palm.0[1] > knee.0[1] && palm.distance(knee) < 0.28);
        }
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
            for motion in [Stand, Bend] {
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
