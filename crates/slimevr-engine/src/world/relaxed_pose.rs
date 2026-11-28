use std::time::Duration;

use slimevr_domain::{Angle, Bone, CommandError, MonoTime, StayAlignedPreset};
use slimevr_solver::{RelaxedPose, RelaxedPoses, YawMotion};
use slimevr_state::{StayAlignedPoseConfig, UserProfile};

use super::{Orientation, World};
use crate::{
    EngineEffect, EngineSink, JobProgress, StayAlignedRecordingPhase, StayAlignedRecordingState,
};

const COUNTDOWN: Duration = Duration::from_secs(3);
const TIMEOUT: Duration = Duration::from_secs(13);
const LEGS: [Bone; 4] = [
    Bone::LeftUpperLeg,
    Bone::RightUpperLeg,
    Bone::LeftLowerLeg,
    Bone::RightLowerLeg,
];
const UPPER: [Bone; 6] = [
    Bone::Neck,
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];

#[derive(Debug)]
pub(super) struct Recording {
    id: u64,
    pose: StayAlignedPreset,
    started: MonoTime,
    status: JobProgress,
}

impl Recording {
    pub(super) fn snapshot(&self) -> StayAlignedRecordingState {
        StayAlignedRecordingState {
            id: self.id,
            pose: self.pose,
            phase: match &self.status {
                JobProgress::Running { .. } => StayAlignedRecordingPhase::Running,
                JobProgress::Completed => StayAlignedRecordingPhase::Completed,
                JobProgress::Cancelled => StayAlignedRecordingPhase::Cancelled,
                JobProgress::Failed(reason) => {
                    StayAlignedRecordingPhase::Failed(Some(reason.to_string()))
                }
            },
        }
    }

    fn running(&self) -> bool {
        matches!(self.status, JobProgress::Running { .. })
    }

    fn publish(&self, sink: &mut impl EngineSink) {
        sink.on_effect(EngineEffect::RelaxedPoseRecording {
            pose: self.pose,
            status: self.status.clone(),
        });
    }
}

pub(super) fn configured(user: &UserProfile) -> RelaxedPoses {
    let by_key = |key| {
        user.stay_aligned_poses
            .get(key)
            .filter(|pose| pose.enabled)
            .map(|pose| RelaxedPose {
                upper_leg: Angle::from_degrees(pose.upper_leg_angle_in_deg),
                lower_leg: Angle::from_degrees(pose.lower_leg_angle_in_deg),
                foot: Angle::from_degrees(pose.foot_angle_in_deg),
            })
    };
    RelaxedPoses {
        standing: by_key("STANDING"),
        sitting: by_key("SITTING"),
        flat: by_key("FLAT"),
        kneeling: if user.stay_aligned_poses.contains_key("KNEELING") {
            by_key("KNEELING")
        } else {
            Some(RelaxedPose::default())
        },
    }
}

impl World {
    pub(super) fn start_recording(
        &mut self,
        at: MonoTime,
        pose: StayAlignedPreset,
        sink: &mut impl EngineSink,
    ) -> Result<(), CommandError> {
        self.cancel_recording(sink);
        let id = self.relaxed_recording.as_ref().map_or(1, |r| r.id + 1);
        let ready = self.recording_ready();
        let status = match ready {
            Ok(()) => JobProgress::Running { pct: 0 },
            Err(reason) => JobProgress::Failed(reason.into()),
        };
        let recording = Recording {
            id,
            pose,
            started: at,
            status,
        };
        recording.publish(sink);
        self.relaxed_recording = Some(recording);
        if ready.is_err() {
            self.changed();
        }
        ready.map_err(CommandError::Precondition)
    }

    fn recording_ready(&self) -> Result<(), &'static str> {
        if !LEGS
            .into_iter()
            .all(|bone| self.orientations[bone.index()].is_some())
            || !UPPER
                .into_iter()
                .any(|bone| self.orientations[bone.index()].is_some())
        {
            return Err("upper body and all four leg trackers are required");
        }
        if self
            .trackers
            .iter()
            .filter(|row| row.assigned_bone.is_some() && row.status.active().is_some())
            .any(|row| {
                self.trackers
                    .calibration(row.key)
                    .is_some_and(|status| status.needs_full_reset || status.needs_mounting_reset)
            })
        {
            return Err("trackers must be calibrated before recording a relaxed pose");
        }
        Ok(())
    }

    pub(super) fn cancel_recording(&mut self, sink: &mut impl EngineSink) -> bool {
        let Some(recording) = self.relaxed_recording.as_mut().filter(|r| r.running()) else {
            return false;
        };
        recording.status = JobProgress::Cancelled;
        recording.publish(sink);
        true
    }

    pub(super) fn advance_recording(&mut self, at: MonoTime, sink: &mut impl EngineSink) -> bool {
        let Some(recording) = self.relaxed_recording.as_ref().filter(|r| r.running()) else {
            return false;
        };
        let elapsed = at.checked_since(recording.started).unwrap_or_default();
        if elapsed < COUNTDOWN {
            return false;
        }
        let outcome = if let Some(config) = self.measure_pose(recording.pose) {
            self.user
                .stay_aligned_poses
                .insert(recording.pose.config_key().into(), config);
            self.relaxed = configured(&self.user);
            JobProgress::Completed
        } else if elapsed >= TIMEOUT {
            JobProgress::Failed("trackers did not settle in the requested pose".into())
        } else {
            return false;
        };
        let saved = matches!(outcome, JobProgress::Completed);
        let recording = self
            .relaxed_recording
            .as_mut()
            .expect("recording is running");
        recording.status = outcome;
        recording.publish(sink);
        if !saved {
            self.changed();
        }
        saved
    }

    fn measure_pose(&self, target: StayAlignedPreset) -> Option<StayAlignedPoseConfig> {
        let mut resting = [None; slimevr_domain::BONE_COUNT];
        for bone in UPPER
            .into_iter()
            .chain(LEGS)
            .chain([Bone::LeftFoot, Bone::RightFoot])
        {
            if self.orientations[bone.index()].is_none() {
                continue;
            }
            let input = self.inputs.get(&self.trackers.assigned_to(bone)?)?;
            let YawMotion::Resting(rotation) = input.motion.motion else {
                return None;
            };
            resting[bone.index()] = Some(rotation);
        }
        // Read all four legs explicitly; a lost required tracker invalidates the recording.
        let leg_facing = [
            facing(self.orientations[Bone::LeftUpperLeg.index()]?),
            facing(self.orientations[Bone::RightUpperLeg.index()]?),
            facing(self.orientations[Bone::LeftLowerLeg.index()]?),
            facing(self.orientations[Bone::RightLowerLeg.index()]?),
        ];
        let upper = || {
            UPPER
                .into_iter()
                .filter_map(|bone| self.orientations[bone.index()].map(facing))
        };
        let first = upper().next()?;
        let upright = first == Facing::Up
            && upper().all(|facing| matches!(facing, Facing::Up | Facing::FrontUp));
        let [left_upper, right_upper, left_lower, right_lower] = leg_facing;
        let shins_up = left_lower == Facing::Up && right_lower == Facing::Up;
        let matches_pose =
            if upper().all(|facing| facing == Facing::Up) && leg_facing == [Facing::Up; 4] {
                target == StayAlignedPreset::Standing
            } else if upright
                && left_upper == Facing::FrontUp
                && right_upper == Facing::FrontUp
                && shins_up
            {
                target == StayAlignedPreset::SittingChair
            } else if [left_upper, right_upper]
                .into_iter()
                .all(|f| matches!(f, Facing::Up | Facing::FrontUp))
                && left_lower == Facing::FrontDown
                && right_lower == Facing::FrontDown
            {
                target == StayAlignedPreset::Kneeling
            } else {
                target == StayAlignedPreset::FlatGround
                    && (upright || upper().all(|facing| facing == Facing::FrontUp))
                    && [left_upper, right_upper]
                        .into_iter()
                        .all(|facing| matches!(facing, Facing::FrontUp | Facing::Down))
                    && [left_lower, right_lower]
                        .into_iter()
                        .all(|facing| matches!(facing, Facing::FrontUp | Facing::Up))
            };
        if !matches_pose {
            return None;
        }
        let offset = |left: Bone, right: Bone| {
            resting[left.index()]
                .zip(resting[right.index()])
                .map_or(0.0, |(left, right)| {
                    ((yaw(left) - yaw(right)) * 0.5).degrees()
                })
        };
        Some(StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: offset(Bone::LeftUpperLeg, Bone::RightUpperLeg),
            lower_leg_angle_in_deg: offset(Bone::LeftLowerLeg, Bone::RightLowerLeg),
            foot_angle_in_deg: offset(Bone::LeftFoot, Bone::RightFoot),
        })
    }

    pub(super) fn stay_aligned_missing_parts(&self) -> u8 {
        let mut mask = 0_u8;
        if !UPPER
            .into_iter()
            .any(|bone| self.orientations[bone.index()].is_some())
        {
            mask |= 1 << 0;
        }
        for (bit, bone) in LEGS.into_iter().enumerate() {
            if self.orientations[bone.index()].is_none() {
                mask |= 1 << (bit + 1);
            }
        }
        mask
    }

    pub(super) fn detect_stay_aligned_posture(&self) -> Option<StayAlignedPreset> {
        let leg_facing = [
            facing(self.orientations[Bone::LeftUpperLeg.index()]?),
            facing(self.orientations[Bone::RightUpperLeg.index()]?),
            facing(self.orientations[Bone::LeftLowerLeg.index()]?),
            facing(self.orientations[Bone::RightLowerLeg.index()]?),
        ];
        let upper = || {
            UPPER
                .into_iter()
                .filter_map(|bone| self.orientations[bone.index()].map(facing))
        };
        let first = upper().next()?;
        let upright = first == Facing::Up
            && upper().all(|dir| matches!(dir, Facing::Up | Facing::FrontUp));
        let [left_upper, right_upper, left_lower, right_lower] = leg_facing;
        let shins_up = left_lower == Facing::Up && right_lower == Facing::Up;
        if upper().all(|dir| dir == Facing::Up) && leg_facing == [Facing::Up; 4] {
            Some(StayAlignedPreset::Standing)
        } else if upright
            && left_upper == Facing::FrontUp
            && right_upper == Facing::FrontUp
            && shins_up
        {
            Some(StayAlignedPreset::SittingChair)
        } else if [left_upper, right_upper]
            .into_iter()
            .all(|dir| matches!(dir, Facing::Up | Facing::FrontUp))
            && left_lower == Facing::FrontDown
            && right_lower == Facing::FrontDown
        {
            Some(StayAlignedPreset::Kneeling)
        } else if (upright || upper().all(|dir| dir == Facing::FrontUp))
            && [left_upper, right_upper]
                .into_iter()
                .all(|dir| matches!(dir, Facing::FrontUp | Facing::Down))
            && [left_lower, right_lower]
                .into_iter()
                .all(|dir| matches!(dir, Facing::FrontUp | Facing::Up))
        {
            Some(StayAlignedPreset::FlatGround)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    Up,
    Down,
    FrontUp,
    FrontDown,
    Other,
}

fn facing(rotation: Orientation) -> Facing {
    let [x, y, z] = rotation.to_mat3()[1];
    if x.abs() >= y.abs().max(z.abs()) {
        Facing::Other
    } else if y.abs() >= z.abs() {
        if y >= 0.0 { Facing::Up } else { Facing::Down }
    } else if z < 0.0 {
        Facing::FrontUp
    } else {
        Facing::FrontDown
    }
}

fn yaw(rotation: Orientation) -> Angle {
    let [_, y, _, w] = rotation.euler_heading().xyzw();
    Angle::from_radians(2.0 * y.atan2(w))
}
