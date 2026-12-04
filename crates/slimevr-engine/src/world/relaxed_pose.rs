use std::time::Duration;

use slimevr_domain::{ActiveStatus, Angle, Bone, CommandError, MonoTime, StayAlignedPreset};
use slimevr_solver::{RelaxedPose, RelaxedPoses, YawMotion};
use slimevr_state::{StayAlignedPoseConfig, UserProfile};

use super::{Orientation, World};
use crate::{
    EngineEffect, EngineSink, JobProgress, StayAlignedRecordingFailure, StayAlignedRecordingPhase,
    StayAlignedRecordingState,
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
    record_feet: bool,
    status: JobProgress,
    failure: Option<StayAlignedRecordingFailure>,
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
            failure: self.failure,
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
        let id = self
            .calibration
            .relaxed_recording
            .as_ref()
            .map_or(1, |r| r.id + 1);
        let ready = self.recording_ready();
        let record_feet = self.orientations[Bone::LeftFoot.index()].is_some()
            && self.orientations[Bone::RightFoot.index()].is_some();
        let (status, failure) = match ready {
            Ok(()) => (JobProgress::Running { pct: 0 }, None),
            Err(reason) => (JobProgress::Failed(reason.message().into()), Some(reason)),
        };
        let recording = Recording {
            id,
            pose,
            started: at,
            record_feet,
            status,
            failure,
        };
        recording.publish(sink);
        self.calibration.relaxed_recording = Some(recording);
        if ready.is_err() {
            self.changed();
        } else {
            self.bump_calibration_status();
        }
        ready.map_err(|reason| CommandError::Precondition(reason.message()))
    }

    fn recording_ready(&self) -> Result<(), StayAlignedRecordingFailure> {
        if !LEGS
            .into_iter()
            .all(|bone| self.orientations[bone.index()].is_some())
            || !UPPER
                .into_iter()
                .any(|bone| self.orientations[bone.index()].is_some())
        {
            return Err(StayAlignedRecordingFailure::MissingTrackers);
        }
        let requires_mounting = matches!(
            self.profiles.settings.mounting_method(),
            slimevr_state::MountingMethod::Step | slimevr_state::MountingMethod::Pose
        );
        if self
            .trackers
            .iter()
            .filter(|row| {
                let Some(bone) = row.assigned_bone else {
                    return false;
                };
                if !UPPER.contains(&bone)
                    && !LEGS.contains(&bone)
                    && !matches!(bone, Bone::LeftFoot | Bone::RightFoot)
                {
                    return false;
                }
                if row.status.active().is_none() {
                    return false;
                }
                let is_positional = self
                    .trackers
                    .facts(row.key)
                    .is_some_and(|facts| facts.has_position)
                    || self
                        .inputs
                        .get(&row.key)
                        .is_some_and(|input| input.position.is_some());
                !is_positional
            })
            .any(|row| {
                self.trackers.calibration(row.key).is_some_and(|status| {
                    status.needs_full_reset || (requires_mounting && status.needs_mounting_reset)
                })
            })
        {
            return Err(StayAlignedRecordingFailure::NotCalibrated);
        }
        Ok(())
    }

    pub(super) fn cancel_recording(&mut self, sink: &mut impl EngineSink) -> bool {
        let Some(recording) = self
            .calibration
            .relaxed_recording
            .as_mut()
            .filter(|r| r.running())
        else {
            return false;
        };
        recording.status = JobProgress::Cancelled;
        recording.publish(sink);
        self.bump_calibration_status();
        true
    }

    pub(super) fn advance_recording(&mut self, at: MonoTime, sink: &mut impl EngineSink) -> bool {
        self.refresh_posture();
        if self.calibration.height_in_progress
            || self.calibration.resets.lifecycle() == slimevr_solver::ResetLifecycle::Running
        {
            self.bump_calibration_status();
        }
        let Some(recording) = self
            .calibration
            .relaxed_recording
            .as_ref()
            .filter(|r| r.running())
        else {
            return false;
        };
        let elapsed = at.checked_since(recording.started).unwrap_or_default();
        if elapsed < COUNTDOWN {
            return false;
        }
        let (outcome, failure) = match self.measure_pose(at, recording.pose, recording.record_feet)
        {
            Ok(config) => {
                self.profiles
                    .user
                    .stay_aligned_poses
                    .insert(recording.pose.config_key().into(), config);
                self.calibration.relaxed = configured(&self.profiles.user);
                (JobProgress::Completed, None)
            }
            Err(reason) if elapsed >= TIMEOUT => {
                (JobProgress::Failed(reason.message().into()), Some(reason))
            }
            Err(_) => return false,
        };
        let saved = matches!(outcome, JobProgress::Completed);
        let recording = self
            .calibration
            .relaxed_recording
            .as_mut()
            .expect("recording is running");
        recording.status = outcome;
        recording.failure = failure;
        recording.publish(sink);
        if !saved {
            self.changed();
        }
        saved
    }

    fn measure_pose(
        &self,
        at: MonoTime,
        target: StayAlignedPreset,
        record_feet: bool,
    ) -> Result<StayAlignedPoseConfig, StayAlignedRecordingFailure> {
        const FRESH_ROTATION_WINDOW: Duration = Duration::from_millis(2000);
        let feet_present = self.orientations[Bone::LeftFoot.index()].is_some()
            && self.orientations[Bone::RightFoot.index()].is_some();
        if !LEGS
            .into_iter()
            .all(|bone| self.orientations[bone.index()].is_some())
            || !UPPER
                .into_iter()
                .any(|bone| self.orientations[bone.index()].is_some())
            || (record_feet && !feet_present)
        {
            return Err(StayAlignedRecordingFailure::MissingTrackers);
        }
        let mut resting = [None; slimevr_domain::BONE_COUNT];
        for bone in UPPER.into_iter().chain(LEGS).chain(
            record_feet
                .then_some([Bone::LeftFoot, Bone::RightFoot])
                .into_iter()
                .flatten(),
        ) {
            if self.orientations[bone.index()].is_none() {
                continue;
            }
            let Some((row, input)) = self.trackers.assigned_to(bone).and_then(|key| {
                let row = self.trackers.get(key)?;
                let input = self.inputs.get(&key)?;
                Some((row, input))
            }) else {
                return Err(StayAlignedRecordingFailure::MissingTrackers);
            };
            let fresh = match row.status.active() {
                Some(ActiveStatus::Ok) => input.last_rotation_at.is_some_and(|rot_at| {
                    at.checked_since(rot_at.0)
                        .is_none_or(|age| age < FRESH_ROTATION_WINDOW)
                }),
                Some(ActiveStatus::Sleeping) => input.last_rotation_at.is_some(),
                Some(ActiveStatus::TimedOut) | None => false,
            };
            if !fresh {
                return Err(StayAlignedRecordingFailure::MissingTrackers);
            }
            let YawMotion::Resting(rotation) = input.motion.motion else {
                return Err(StayAlignedRecordingFailure::NotStill);
            };
            resting[bone.index()] = Some(rotation);
        }
        let Some(detected) = self.detect_stay_aligned_posture() else {
            return Err(StayAlignedRecordingFailure::PositionUnknown);
        };
        if detected != target {
            return Err(StayAlignedRecordingFailure::WrongPose);
        }
        for bone in LEGS {
            if resting[bone.index()].is_some_and(|rot| !has_yaw(rot))
                || self.orientations[bone.index()].is_some_and(|rot| !has_yaw(rot))
            {
                return Err(StayAlignedRecordingFailure::WrongPose);
            }
        }
        let offset = |left: Bone, right: Bone| {
            resting[left.index()]
                .zip(resting[right.index()])
                .map_or(0.0, |(left, right)| {
                    ((yaw(left) - yaw(right)) * 0.5).degrees()
                })
        };
        let foot_angle_in_deg = if record_feet {
            let Some((left, right)) =
                resting[Bone::LeftFoot.index()].zip(resting[Bone::RightFoot.index()])
            else {
                return Err(StayAlignedRecordingFailure::MissingTrackers);
            };
            let Some((live_left, live_right)) = self.orientations[Bone::LeftFoot.index()]
                .zip(self.orientations[Bone::RightFoot.index()])
            else {
                return Err(StayAlignedRecordingFailure::MissingTrackers);
            };
            if !has_yaw(left) || !has_yaw(right) || !has_yaw(live_left) || !has_yaw(live_right) {
                return Err(StayAlignedRecordingFailure::WrongPose);
            }
            ((yaw(left) - yaw(right)) * 0.5).degrees()
        } else {
            0.0
        };
        Ok(StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: offset(Bone::LeftUpperLeg, Bone::RightUpperLeg)
                .clamp(-5.0, 35.0),
            lower_leg_angle_in_deg: offset(Bone::LeftLowerLeg, Bone::RightLowerLeg)
                .clamp(-5.0, 35.0),
            foot_angle_in_deg: foot_angle_in_deg.clamp(-5.0, 40.0),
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
        let upper = summarize_upper(&self.orientations, None)?;
        classify_posture(leg_facing, upper)
    }

    pub(super) fn detect_stay_aligned_posture_stable(&mut self) -> Option<StayAlignedPreset> {
        let mut next_leg_facing = [Facing::Other; 4];
        for (slot, bone) in next_leg_facing.iter_mut().zip(LEGS) {
            let idx = bone.index();
            let Some(rot) = self.orientations[idx] else {
                self.calibration.posture_facing[idx] = None;
                return None;
            };
            let dir = facing_with_hysteresis(rot, self.calibration.posture_facing[idx]);
            self.calibration.posture_facing[idx] = Some(dir);
            *slot = dir;
        }
        let upper = summarize_upper(
            &self.orientations,
            Some(&mut self.calibration.posture_facing),
        )?;
        classify_posture(next_leg_facing, upper)
    }
}

fn classify_posture(leg_facing: [Facing; 4], upper: UpperSummary) -> Option<StayAlignedPreset> {
    let [left_upper, right_upper, left_lower, right_lower] = leg_facing;
    let shins_up = left_lower == Facing::Up && right_lower == Facing::Up;
    if upper.all_up && leg_facing == [Facing::Up; 4] {
        Some(StayAlignedPreset::Standing)
    } else if upper.upright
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
    } else if (upper.upright || upper.all_front_up)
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

pub(super) const fn is_posture_bone(bone: Bone) -> bool {
    matches!(
        bone,
        Bone::Neck
            | Bone::UpperChest
            | Bone::LowerChest
            | Bone::UpperWaist
            | Bone::LowerWaist
            | Bone::Hip
            | Bone::LeftUpperLeg
            | Bone::RightUpperLeg
            | Bone::LeftLowerLeg
            | Bone::RightLowerLeg
    )
}

#[derive(Clone, Copy)]
struct UpperSummary {
    all_up: bool,
    all_front_up: bool,
    upright: bool,
}

fn summarize_upper(
    orientations: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    mut cached: Option<&mut [Option<Facing>; slimevr_domain::BONE_COUNT]>,
) -> Option<UpperSummary> {
    let mut first = None;
    let mut all_up = true;
    let mut all_front_up = true;
    let mut all_up_or_front_up = true;
    for bone in UPPER {
        let idx = bone.index();
        let Some(orientation) = orientations[idx] else {
            if let Some(cache) = cached.as_deref_mut() {
                cache[idx] = None;
            }
            continue;
        };
        let dir = match cached.as_deref_mut() {
            Some(cache) => {
                let next = facing_with_hysteresis(orientation, cache[idx]);
                cache[idx] = Some(next);
                next
            }
            None => facing(orientation),
        };
        first.get_or_insert(dir);
        all_up &= dir == Facing::Up;
        all_front_up &= dir == Facing::FrontUp;
        all_up_or_front_up &= matches!(dir, Facing::Up | Facing::FrontUp);
    }
    let first = first?;
    Some(UpperSummary {
        all_up,
        all_front_up,
        upright: first == Facing::Up && all_up_or_front_up,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Facing {
    Up,
    Down,
    FrontUp,
    FrontDown,
    Other,
}

fn facing_components(rotation: Orientation) -> (f32, f32, f32) {
    let [x, y, z, w] = rotation.xyzw();
    let [xx, yy, zz, ww] = [x * x, y * y, z * z, w * w];
    let inv = (xx + yy + zz + ww).recip();
    let scale = 2.0 * inv;
    let x_dir = (x * y + w * z) * scale;
    let y_dir = ((ww - xx) + (yy - zz)) * inv;
    let z_dir = (y * z - w * x) * scale;
    (x_dir, y_dir, z_dir)
}

fn facing_with_hysteresis(rotation: Orientation, previous: Option<Facing>) -> Facing {
    const DEADBAND: f32 = 0.08;
    let (x_dir, y_dir, z_dir) = facing_components(rotation);
    if let Some(prev) = previous {
        let keep = match prev {
            Facing::Other => x_dir.abs() + DEADBAND >= y_dir.abs().max(z_dir.abs()),
            Facing::Up => y_dir > 0.0 && y_dir + DEADBAND >= x_dir.abs().max(z_dir.abs()),
            Facing::Down => -y_dir > 0.0 && (-y_dir) + DEADBAND >= x_dir.abs().max(z_dir.abs()),
            Facing::FrontUp => -z_dir > 0.0 && (-z_dir) + DEADBAND >= x_dir.abs().max(y_dir.abs()),
            Facing::FrontDown => z_dir > 0.0 && z_dir + DEADBAND >= x_dir.abs().max(y_dir.abs()),
        };
        if keep {
            return prev;
        }
    }
    facing(rotation)
}

fn facing(rotation: Orientation) -> Facing {
    let (x_dir, y_dir, z_dir) = facing_components(rotation);
    if x_dir.abs() >= y_dir.abs().max(z_dir.abs()) {
        Facing::Other
    } else if y_dir.abs() >= z_dir.abs() {
        if y_dir >= 0.0 {
            Facing::Up
        } else {
            Facing::Down
        }
    } else if z_dir < 0.0 {
        Facing::FrontUp
    } else {
        Facing::FrontDown
    }
}

fn has_yaw(rotation: Orientation) -> bool {
    rotation.to_mat3()[1][0].abs() < 0.866_025_4
}

fn yaw(rotation: Orientation) -> Angle {
    let [_, y, _, w] = rotation.euler_heading().xyzw();
    Angle::from_radians(2.0 * y.atan2(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimevr_domain::{Revision, Rotation};
    use slimevr_state::PersistentSnapshot;

    fn facing_via_mat3(rotation: Orientation) -> Facing {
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

    #[test]
    fn facing_matches_to_mat3_row_1_across_orientations() {
        let mut seen = [false; 5];
        for pitch in (-180..=180).step_by(30) {
            for yaw in (-180..=180).step_by(45) {
                for roll in (-180..=180).step_by(30) {
                    let rot = Orientation::from_euler_yxz(
                        (pitch as f32).to_radians(),
                        (yaw as f32).to_radians(),
                        (roll as f32).to_radians(),
                    );
                    let got = facing(rot);
                    assert_eq!(
                        got,
                        facing_via_mat3(rot),
                        "mismatch at pitch={pitch}, yaw={yaw}, roll={roll}"
                    );
                    let idx = match got {
                        Facing::Up => 0,
                        Facing::Down => 1,
                        Facing::FrontUp => 2,
                        Facing::FrontDown => 3,
                        Facing::Other => 4,
                    };
                    seen[idx] = true;
                }
            }
        }
        assert_eq!(seen, [true; 5]);
    }

    #[test]
    fn detect_stay_aligned_posture_classifies_all_presets() {
        let rot_up = Orientation::IDENTITY;
        let rot_front_up = Rotation::from_euler_yxz(90.0_f32.to_radians(), 0.0, 0.0);
        let rot_front_down = Rotation::from_euler_yxz(-90.0_f32.to_radians(), 0.0, 0.0);
        let rot_down = Rotation::from_euler_yxz(180.0_f32.to_radians(), 0.0, 0.0);
        let rot_other = Rotation::from_euler_yxz(0.0, 0.0, 90.0_f32.to_radians());

        assert_eq!(facing(rot_up), Facing::Up);
        assert_eq!(facing(rot_front_up), Facing::FrontUp);
        assert_eq!(facing(rot_front_down), Facing::FrontDown);
        assert_eq!(facing(rot_down), Facing::Down);
        assert_eq!(facing(rot_other), Facing::Other);

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        assert_eq!(world.detect_stay_aligned_posture(), None);

        // Standing: all present upper bones Up, all 4 legs Up.
        world.orientations[Bone::Hip.index()] = Some(rot_up);
        world.orientations[Bone::UpperChest.index()] = Some(rot_up);
        for bone in LEGS {
            world.orientations[bone.index()] = Some(rot_up);
        }
        assert_eq!(
            world.detect_stay_aligned_posture(),
            Some(StayAlignedPreset::Standing)
        );

        // SittingChair: upper upright (first Up, rest Up or FrontUp), upper legs FrontUp, lower legs Up.
        world.orientations[Bone::Hip.index()] = Some(rot_front_up);
        world.orientations[Bone::LeftUpperLeg.index()] = Some(rot_front_up);
        world.orientations[Bone::RightUpperLeg.index()] = Some(rot_front_up);
        assert_eq!(
            world.detect_stay_aligned_posture(),
            Some(StayAlignedPreset::SittingChair)
        );

        // Kneeling: upper legs Up/FrontUp, lower legs FrontDown.
        world.orientations[Bone::LeftLowerLeg.index()] = Some(rot_front_down);
        world.orientations[Bone::RightLowerLeg.index()] = Some(rot_front_down);
        assert_eq!(
            world.detect_stay_aligned_posture(),
            Some(StayAlignedPreset::Kneeling)
        );

        // FlatGround: upper FrontUp (not upright since first is FrontUp), upper legs Down, lower legs FrontUp.
        world.orientations[Bone::UpperChest.index()] = Some(rot_front_up);
        world.orientations[Bone::LeftUpperLeg.index()] = Some(rot_down);
        world.orientations[Bone::RightUpperLeg.index()] = Some(rot_down);
        world.orientations[Bone::LeftLowerLeg.index()] = Some(rot_front_up);
        world.orientations[Bone::RightLowerLeg.index()] = Some(rot_front_up);
        assert_eq!(
            world.detect_stay_aligned_posture(),
            Some(StayAlignedPreset::FlatGround)
        );

        // Sideways torso is unclassified.
        world.orientations[Bone::Hip.index()] = Some(rot_other);
        assert_eq!(world.detect_stay_aligned_posture(), None);

        // Missing leg returns None.
        world.orientations[Bone::Hip.index()] = Some(rot_up);
        world.orientations[Bone::RightLowerLeg.index()] = None;
        assert_eq!(world.detect_stay_aligned_posture(), None);
    }
}
