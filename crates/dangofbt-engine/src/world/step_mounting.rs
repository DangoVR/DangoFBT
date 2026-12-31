use std::collections::VecDeque;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, BONE_COUNT, Bone, BoneSpace, CaptureTime, FusionRestState, MonoTime, Point,
    PoseTime, RawRotation, RawSample, ResetKind, Rotation, SensorSpace, TrackerKey, TrackerStatus,
    TrackingSpace, Vector, WorldSpace,
};
use dangofbt_solver::{
    AccelerationSample, ResetLifecycle, StepMotion, StepMountingAlgorithm, StepMountingStatus,
    StepProgress,
};

use super::timed_history::MAX_STATIONARY_HOLD;
use super::tracker_input::TrackerInput;
use super::{OK, World, tracker_key_id};

pub(super) const MAX_SENSOR_AGE: Duration = Duration::from_millis(200);
const NEUTRAL_WINDOW: Duration = Duration::from_millis(300);

/// Engine observation that triggered a solver discontinuity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum StepGap {
    Source,
    Stale,
    Inactive,
    ReversedHead,
    UnpairedAccel,
    NonfiniteAccel,
    HeadUnavailable,
}

/// Raw ingress and solver observations in call order, not sorted by sensor time.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum StepEvent {
    Raw(MonoTime, Bone, RawSample),
    Head(MonoTime, Point<WorldSpace>, Rotation<BoneSpace, WorldSpace>),
    Pose(MonoTime, Bone, Rotation<BoneSpace, WorldSpace>),
    Accel(MonoTime, Bone, Vector<WorldSpace>),
    Gap(MonoTime, Bone, StepGap),
    InvalidHead(MonoTime, StepGap),
    Advance(MonoTime),
    Repeat(MonoTime),
    Resume(MonoTime),
    Progress(MonoTime, StepMountingStatus, Box<StepProgress>),
}

/// One accepted mounting attempt. Cancellation resets the solver status to `None`.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct StepRecording {
    pub started: MonoTime,
    pub attempt: u64,
    pub algorithm: StepMountingAlgorithm,
    pub selected: Vec<Bone>,
    pub events: Vec<StepEvent>,
    pub truncated: bool,
    pub status: StepMountingStatus,
    pub progress: StepProgress,
    pub applied_yaw_deg: [Option<f32>; BONE_COUNT],
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct StepRecorder {
    current: Option<StepRecording>,
    finished: VecDeque<StepRecording>,
}

impl StepRecorder {
    fn progress(&mut self, at: MonoTime, status: StepMountingStatus, progress: StepProgress) {
        if let Some(recording) = &mut self.current
            && (recording.status != status || recording.progress != progress)
        {
            recording.status = status;
            recording.progress = progress;
            if !recording.truncated {
                self.push(StepEvent::Progress(at, status, Box::new(progress)));
            }
        }
    }

    pub(super) fn push(&mut self, event: StepEvent) {
        const MAX_EVENTS: usize = 1 << 19;
        if let Some(recording) = &mut self.current {
            if recording.events.len() < MAX_EVENTS {
                recording.events.push(event);
            } else {
                recording.truncated = true;
            }
        }
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct StepCursor {
    recorded_bone: Option<Bone>,
    pose: Option<MonoTime>,
    acceleration: Option<MonoTime>,
    position: Option<MonoTime>,
    floor: Option<MonoTime>,
}

fn fresh(at: MonoTime, stamp: MonoTime) -> bool {
    at.checked_since(stamp)
        .is_some_and(|age| age <= MAX_SENSOR_AGE)
}

fn rotation_within(input: &TrackerInput, at: MonoTime, limit: Duration) -> bool {
    let recent = |stamp| at.checked_since(stamp).is_some_and(|age| age <= limit);
    input.last_rotation_at.is_some_and(|stamp| recent(stamp.0))
        && input.raw.is_some_and(|(stamp, raw)| {
            recent(stamp.0) && raw.attitude().xyzw().iter().all(|v| v.is_finite())
        })
}

pub(super) fn fresh_rotation(input: &TrackerInput, at: MonoTime) -> bool {
    rotation_within(input, at, MAX_SENSOR_AGE)
}

fn hid_wearable_has_rotation(input: &TrackerInput, bone: Bone) -> bool {
    bone != Bone::Head
        && input.position.is_none()
        && input.origin.policy().supports_wom_sleep()
        && input.raw_rot_history.latest().is_some()
        && input
            .raw
            .is_some_and(|(_, raw)| raw.attitude().xyzw().iter().all(|v| v.is_finite()))
}

pub(super) fn held_hid_rotation(input: &TrackerInput, bone: Bone, at: MonoTime) -> bool {
    hid_wearable_has_rotation(input, bone) && rotation_within(input, at, MAX_STATIONARY_HOLD)
}

pub(super) fn full_reset_stationary_hid_rotation(
    row: &dangofbt_state::TrackerSummary,
    input: &TrackerInput,
    bone: Bone,
    at: MonoTime,
    algorithm: StepMountingAlgorithm,
) -> bool {
    hid_wearable_has_rotation(input, bone)
        && (row.status == TrackerStatus::Active(ActiveStatus::Sleeping)
            || (row.status == OK && held_step_baseline(row, input, at, algorithm)))
}

fn hid_resting(row: &dangofbt_state::TrackerSummary, input: &TrackerInput) -> bool {
    let fw = &row.firmware_state;
    match fw.fusion_rest {
        Some((FusionRestState::NotRestDetected, _)) => false,
        Some((FusionRestState::RestDetected, _)) if fw.tracker_rest.is_none() => true,
        _ => input.firmware_resting(),
    }
}

fn held_step_baseline(
    row: &dangofbt_state::TrackerSummary,
    input: &TrackerInput,
    at: MonoTime,
    algorithm: StepMountingAlgorithm,
) -> bool {
    if hid_resting(row, input) {
        return true;
    }
    let Some((stamp, _)) = input.raw else {
        return false;
    };
    let fusion_moving = matches!(
        row.firmware_state.fusion_rest,
        Some((FusionRestState::NotRestDetected, _))
    );
    let silent_past = |t: CaptureTime| {
        input
            .last_seen
            .checked_since(t.0)
            .is_some_and(|quiet| quiet > MAX_SENSOR_AGE)
    };
    if let Some((t, accel)) = input.accel_history.latest()
        && (t > stamp || fresh(stamp.0, t.0))
        && (fusion_moving || !input.last_accel_at.is_some_and(silent_past))
        && (!accel.0.iter().all(|v| v.is_finite()) || accel.length() > 0.35)
    {
        return false;
    }
    if fusion_moving {
        // Fusion can lag the switch to 1 Hz. Silence alone cannot establish rest.
        return algorithm != StepMountingAlgorithm::Classic
            && !input.heading_gap_pending
            && rotation_within(input, at, MAX_STATIONARY_HOLD)
            && quiet_held_raw(input, stamp.0);
    }
    let telemetry_quiet = !input.firmware_moving()
        && input.last_rotation_at.is_some_and(silent_past)
        && input.last_accel_at.is_none_or(silent_past);
    input.heading_locked
        || telemetry_quiet
        || neutral_raw(input, stamp.0).is_some()
        || quiet_held_raw(input, stamp.0)
}

fn quiet_held_raw(input: &TrackerInput, at: MonoTime) -> bool {
    let mut anchor: Option<Rotation<SensorSpace, TrackingSpace>> = None;
    let mut count = 0usize;
    let mut earliest = None;
    let mut latest = None;
    for &(stamp, raw) in input.raw_rot_history.samples.iter().rev() {
        let Some(age) = at.checked_since(stamp.0) else {
            continue;
        };
        if age > MAX_STATIONARY_HOLD {
            break;
        }
        let rotation = raw.attitude();
        if !rotation.xyzw().iter().all(|v| v.is_finite()) {
            return false;
        }
        if let Some(target) = anchor {
            if target.angle_between(rotation) > 4.0_f32.to_radians() {
                break;
            }
        } else {
            anchor = Some(rotation);
            latest = Some(stamp.0);
        }
        count += 1;
        earliest = Some(stamp.0);
    }
    count >= 2
        && earliest
            .zip(latest)
            .and_then(|(a, b)| b.checked_since(a))
            .is_some_and(|span| span >= Duration::from_millis(100))
}

pub(super) fn fresh_position(input: &TrackerInput, at: MonoTime) -> bool {
    input
        .last_raw_position_at
        .is_some_and(|stamp| fresh(at, stamp.0))
        && input.raw_position.is_some_and(|(stamp, point)| {
            fresh(at, stamp.0) && point.0.iter().all(|v| v.is_finite())
        })
}

pub(super) fn neutral_raw(input: &TrackerInput, at: MonoTime) -> Option<RawRotation> {
    let mut mean: Option<Rotation<SensorSpace, TrackingSpace>> = None;
    let mut count = 0;
    let mut first = None;
    let mut last = None;
    for &(stamp, raw) in &input.raw_rot_history.samples {
        if !at
            .checked_since(stamp.0)
            .is_some_and(|age| age <= NEUTRAL_WINDOW)
        {
            continue;
        }
        let rotation = raw.attitude();
        if !rotation.xyzw().iter().all(|v| v.is_finite()) {
            return None;
        }
        count += 1;
        first.get_or_insert(stamp.0);
        last = Some(stamp.0);
        mean = Some(match mean {
            None => rotation,
            Some(previous) => {
                if previous.angle_between(rotation) > 4.0_f32.to_radians() {
                    return None;
                }
                previous.slerp(rotation, 1.0 / count as f32)
            }
        });
    }
    if count < 3 || last?.checked_since(first?)? < Duration::from_millis(100) {
        return None;
    }
    mean.map(|rotation| RawRotation::from_wire_xyzw(rotation.xyzw()))
}

fn paired_raw(
    input: &TrackerInput,
    stamp: PoseTime,
    floor: Option<MonoTime>,
) -> Option<RawRotation> {
    let samples = &input.raw_rot_history.samples;
    let upper = samples.partition_point(|(at, _)| *at < stamp);
    let lower = if samples.get(upper).is_some_and(|(at, _)| *at == stamp) {
        stamp.0
    } else {
        samples.get(upper.checked_sub(1)?)?.0.0
    };
    if floor.is_some_and(|floor| lower < floor) {
        return None;
    }
    input
        .raw_rot_history
        .sample_attitude(stamp)
        .map(|raw| RawRotation::from_wire_xyzw(raw.xyzw()))
}

impl World {
    pub(super) fn step_has_positional_head(&self, at: MonoTime) -> bool {
        self.trackers.assigned_to(Bone::Head).is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status == OK && !row.fallback_active)
                && self.inputs.get(&key).is_some_and(|input| {
                    input.position.is_some()
                        && fresh_rotation(input, at)
                        && fresh_position(input, at)
                })
        })
    }

    fn has_valid_step_baseline(
        &self,
        row: &dangofbt_state::TrackerSummary,
        input: &TrackerInput,
        bone: Bone,
    ) -> bool {
        !self
            .trackers
            .calibration(row.key)
            .is_some_and(|cal| cal.needs_full_reset)
            && self.calibration.resets.has_step_baseline(
                tracker_key_id(row.key),
                bone,
                input.calibration,
            )
    }

    pub(super) fn step_rotation_available(
        &self,
        row: &dangofbt_state::TrackerSummary,
        input: &TrackerInput,
        at: MonoTime,
        request: Option<&ResetKind>,
    ) -> bool {
        let Some(bone) = row.assigned_bone else {
            return false;
        };
        if request.is_none()
            && input.position.is_none()
            && !self.has_valid_step_baseline(row, input, bone)
        {
            return false;
        }
        if row.status == OK && fresh_rotation(input, at) {
            return true;
        }
        let resets = &self.calibration.resets;
        if request.is_none()
            && row.status == OK
            && input.position.is_none()
            && resets.step_mounting.accepts_held_pose(bone, at)
        {
            return true;
        }
        if !hid_wearable_has_rotation(input, bone) {
            return false;
        }
        match request {
            Some(ResetKind::MountingStep) => match row.status {
                // Step Mounting only selects identities here; only later packets enter the fit.
                OK => {
                    self.has_valid_step_baseline(row, input, bone)
                        || held_step_baseline(
                            row,
                            input,
                            at,
                            resets.options.step_mounting_algorithm,
                        )
                }
                TrackerStatus::Active(ActiveStatus::Sleeping) => true,
                _ => false,
            },
            None => match row.status {
                OK => {
                    hid_resting(row, input)
                        || resets.step_mounting.selected_tracker(bone)
                            == Some(tracker_key_id(row.key))
                }
                TrackerStatus::Active(ActiveStatus::Sleeping) => {
                    resets.step_mounting.selected_tracker(bone) == Some(tracker_key_id(row.key))
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(super) fn step_has_trackers(&self, at: MonoTime) -> bool {
        self.trackers.iter().any(|row| {
            row.assigned_bone.is_some()
                && !row.mounting_fixed
                && !row.fallback_active
                && self.inputs.get(&row.key).is_some_and(|input| {
                    input.position.is_none()
                        && self.step_rotation_available(
                            row,
                            input,
                            at,
                            Some(&ResetKind::MountingStep),
                        )
                })
        })
    }

    pub(super) fn step_mounting_available(&self, at: MonoTime) -> bool {
        self.calibration.last_full_reset.is_some_and(|reset| {
            at.checked_since(reset)
                .is_some_and(|age| age < Duration::from_secs(120))
        }) && self.trackers.iter().all(|row| {
            let Some(bone) = row.assigned_bone else {
                return true;
            };
            let Some(input) = self.inputs.get(&row.key) else {
                return true;
            };
            row.mounting_fixed
                || input.position.is_some()
                || row.fallback_active
                || !self.step_rotation_available(row, input, at, Some(&ResetKind::MountingStep))
                || self.has_valid_step_baseline(row, input, bone)
        })
    }

    pub(super) fn begin_step_inputs(&mut self, at: MonoTime) {
        self.calibration.step_attempt_id = self.calibration.step_attempt_id.wrapping_add(1);
        self.calibration.step_epoch = Some(self.profiles.epoch);
        self.calibration.step_cursors.clear();
        self.calibration.step_head = self
            .trackers
            .assigned_to(Bone::Head)
            .and_then(|key| self.inputs.get(&key).map(|input| (key, input.channel)));
        let recorder = &mut self.calibration.step_recorder;
        // A replacement reset has already cleared the previous solver session.
        recorder.progress(at, StepMountingStatus::None, StepProgress::default());
        if let Some(canceled) = recorder.current.take() {
            recorder.finished.push_back(canceled);
        }
        let mut selected = Vec::new();
        for (&key, tracker) in self
            .calibration
            .reset_keys
            .iter()
            .zip(&self.calibration.reset_scratch)
        {
            let recorded_bone = tracker.bone.filter(|&bone| {
                tracker.is_hmd
                    || self.calibration.resets.step_mounting.selected_tracker(bone)
                        == Some(tracker_key_id(key))
            });
            if let Some(bone) = recorded_bone
                && !tracker.is_hmd
            {
                selected.push(bone);
            }
            self.calibration.step_cursors.insert(
                key,
                StepCursor {
                    recorded_bone,
                    pose: Some(at),
                    acceleration: Some(at),
                    position: Some(at),
                    floor: Some(at),
                },
            );
        }
        let step = &self.calibration.resets.step_mounting;
        recorder.current = Some(StepRecording {
            started: at,
            attempt: self.calibration.step_attempt_id,
            algorithm: step.progress().algorithm,
            selected,
            events: Vec::new(),
            truncated: false,
            status: StepMountingStatus::None,
            progress: StepProgress::default(),
            applied_yaw_deg: [None; BONE_COUNT],
        });
        recorder.progress(at, step.status(), step.progress());
        self.bump_calibration_status();
    }

    pub(super) fn resume_step_inputs(&mut self, at: MonoTime) {
        self.calibration.resets.step_mounting.resume_motion(at);
        for cursor in self.calibration.step_cursors.values_mut() {
            cursor.pose = Some(at);
            cursor.acceleration = Some(at);
            cursor.position = Some(at);
            cursor.floor = Some(at);
        }
        self.calibration.step_recorder.push(StepEvent::Resume(at));
        self.update_step_recording(at);
    }

    pub(super) fn record_step_raw(&mut self, at: MonoTime, key: TrackerKey, sample: &RawSample) {
        let recorder = &mut self.calibration.step_recorder;
        if recorder.current.as_ref().is_some_and(|r| !r.truncated)
            && self.calibration.resets.lifecycle() == ResetLifecycle::Running
            && !self.calibration.resets.step_mounting.paused()
            && let Some(bone) = self
                .calibration
                .step_cursors
                .get(&key)
                .and_then(|cursor| cursor.recorded_bone)
        {
            recorder.push(StepEvent::Raw(at, bone, sample.clone()));
        }
    }

    /// Retain the diagnostic marker paired with the raw wire record, without
    /// rewinding the guided attempt or invalidating a newer live pose.
    pub(super) fn record_late_step_sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        sample: &RawSample,
    ) {
        if (!fresh(at, sample.pose_time.0) || !fresh(at, sample.captured_at.0))
            && self.calibration.resets.lifecycle() == ResetLifecycle::Running
            && !self.calibration.resets.step_mounting.paused()
            && let Some(bone) = self
                .calibration
                .step_cursors
                .get(&key)
                .and_then(|cursor| cursor.recorded_bone)
        {
            self.calibration
                .step_recorder
                .push(StepEvent::Gap(at, bone, StepGap::Stale));
        }
    }

    pub(super) fn update_step_recording(&mut self, at: MonoTime) {
        let recorder = &mut self.calibration.step_recorder;
        if recorder.current.is_none() {
            return;
        }
        let step = &self.calibration.resets.step_mounting;
        recorder.progress(at, step.status(), step.progress());
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running
            && let Some(mut recording) = recorder.current.take()
        {
            // step-v1 records the applied alignment, not the case bearing shown in the UI.
            if self.calibration.resets.lifecycle() == ResetLifecycle::Done {
                for reset in &self.calibration.reset_scratch {
                    if reset.mounting_applied
                        && let Some(bone) = reset.bone
                    {
                        recording.applied_yaw_deg[bone.index()] =
                            reset.calibration.mounting_yaw_deg();
                    }
                }
            }
            recorder.finished.push_back(recording);
        }
    }

    pub(crate) fn take_step_recording(&mut self) -> Option<StepRecording> {
        self.calibration.step_recorder.finished.pop_front()
    }

    pub(super) fn invalidate_step_for_edit(&mut self, key: TrackerKey) {
        self.calibration.step_epoch = None;
        self.clear_step_side_pair(key);
        self.calibration
            .resets
            .invalidate_step_baseline(tracker_key_id(key));
        self.bump_calibration_status();
    }

    pub(super) fn step_source_gap(&mut self, key: TrackerKey, reason: StepGap) {
        self.glove.invalidate(key);
        self.clear_step_side_pair(key);
        if self.calibration.resets.step_mounting.paused() {
            return;
        }
        let prev = self.calibration.resets.step_mounting.progress();
        let status = self.calibration.resets.step_mounting.status();
        if self
            .calibration
            .step_head
            .is_some_and(|(head, _)| key == head)
        {
            self.calibration
                .step_recorder
                .push(StepEvent::InvalidHead(self.last_engine_at, reason));
            self.calibration.resets.step_mounting.invalidate_head();
        } else {
            if let Some(bone) = self
                .calibration
                .step_cursors
                .get(&key)
                .and_then(|cursor| cursor.recorded_bone)
            {
                self.calibration.step_recorder.push(StepEvent::Gap(
                    self.last_engine_at,
                    bone,
                    reason,
                ));
            }
            self.calibration
                .resets
                .step_mounting
                .tracker_gap(tracker_key_id(key));
        }
        if let Some(cursor) = self.calibration.step_cursors.get_mut(&key) {
            cursor.pose = Some(self.last_engine_at);
            cursor.acceleration = Some(self.last_engine_at);
            cursor.position = Some(self.last_engine_at);
            cursor.floor = Some(self.last_engine_at);
        }
        if prev != self.calibration.resets.step_mounting.progress()
            || status != self.calibration.resets.step_mounting.status()
        {
            self.bump_calibration_status();
        }
    }

    pub(super) fn step_head_ready(&self, at: MonoTime) -> bool {
        self.calibration.step_head.is_some_and(|(key, channel)| {
            self.trackers.assigned_to(Bone::Head) == Some(key)
                && self
                    .trackers
                    .get(key)
                    .is_some_and(|row| row.status == OK && !row.fallback_active)
                && self.inputs.get(&key).is_some_and(|input| {
                    input.channel == channel
                        && fresh_rotation(input, at)
                        && fresh_position(input, at)
                })
        })
    }

    pub(super) fn verify_step_head(&mut self, at: MonoTime) {
        if self.calibration.resets.lifecycle() == ResetLifecycle::Running
            && !self.step_head_ready(at)
        {
            self.calibration
                .step_recorder
                .push(StepEvent::InvalidHead(at, StepGap::HeadUnavailable));
            self.calibration.resets.step_mounting.invalidate_head();
            self.update_step_recording(at);
        }
    }

    pub(super) fn observe_step_sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        sample: &RawSample,
    ) {
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running
            || self.calibration.resets.step_mounting.paused()
        {
            return;
        }
        let Some(cursor) = self.calibration.step_cursors.get_mut(&key) else {
            return;
        };
        if cursor
            .floor
            .is_some_and(|floor| sample.pose_time.0 < floor || sample.captured_at.0 < floor)
        {
            return;
        }
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let input = &self.inputs[&key];
        let step = &mut self.calibration.resets.step_mounting;
        let recorder = &mut self.calibration.step_recorder;
        let previous = (step.status(), step.progress());
        let head = self
            .calibration
            .step_head
            .is_some_and(|(head, _)| head == key);
        let uses_accel = matches!(previous.1.motion, StepMotion::Stand | StepMotion::Step)
            && previous.1.prepare_seconds == 0;
        if !head && !uses_accel && sample.rotation.is_none() {
            return;
        }
        let gap = if row.status != OK || row.fallback_active {
            Some(StepGap::Inactive)
        } else if !fresh(at, sample.pose_time.0) || !fresh(at, sample.captured_at.0) {
            Some(StepGap::Stale)
        } else {
            None
        };
        if let Some(reason) = gap {
            if head {
                recorder.push(StepEvent::InvalidHead(at, reason));
                step.invalidate_head();
            } else {
                if let Some(bone) = cursor.recorded_bone {
                    recorder.push(StepEvent::Gap(at, bone, reason));
                }
                step.tracker_gap(tracker_key_id(key));
            }
        } else if head {
            if sample.position.is_some()
                && cursor
                    .position
                    .is_some_and(|previous| sample.pose_time.0 < previous)
            {
                recorder.push(StepEvent::InvalidHead(at, StepGap::ReversedHead));
                step.invalidate_head();
            } else if let Some((stamp, position)) = input.raw_position
                && cursor.position.is_none_or(|previous| stamp.0 > previous)
                && fresh(at, stamp.0)
                && let Some(raw) = paired_raw(input, stamp, cursor.floor)
            {
                let rotation = input.calibration.calibrated(raw, 0.0);
                let offset = input
                    .bone_offsets
                    .get(&Bone::Head)
                    .copied()
                    .unwrap_or([0.0; 3]);
                let local = Vector::new(offset[0], offset[1], offset[2]);
                let position = position + rotation.rotate_vector(local);
                recorder.push(StepEvent::Head(stamp.0, position, rotation));
                step.observe_head_pose(stamp.0, position, rotation);
                cursor.position = Some(stamp.0);
            }
        } else if let Some(bone) = row.assigned_bone
            && step.selected_tracker(bone) == Some(tracker_key_id(key))
            && input.position.is_none()
        {
            if let Some(raw) = sample.rotation
                && cursor
                    .pose
                    .is_none_or(|previous| sample.pose_time.0 > previous)
                && raw.attitude().xyzw().iter().all(|v| v.is_finite())
            {
                let rotation = input.calibration.calibrated(raw, 0.0);
                recorder.push(StepEvent::Pose(sample.pose_time.0, bone, rotation));
                step.observe_tracker_pose(tracker_key_id(key), sample.pose_time.0, rotation);
                cursor.pose = Some(sample.pose_time.0);
            }
            // Directed recovery consumes orientations only. An unpaired acceleration is not a pose gap.
            if !uses_accel {
                cursor.acceleration = Some(at);
                return;
            }
            let first = input.accel_history.samples.partition_point(|(stamp, _)| {
                cursor
                    .acceleration
                    .is_some_and(|previous| stamp.0 <= previous)
            });
            for &(stamp, acceleration) in input.accel_history.samples.range(first..) {
                if !fresh(at, stamp.0) {
                    recorder.push(StepEvent::Gap(at, bone, StepGap::Stale));
                    step.tracker_gap(tracker_key_id(key));
                    cursor.acceleration = Some(stamp.0);
                    continue;
                }
                let Some(raw) = paired_raw(input, stamp, cursor.floor) else {
                    if input
                        .raw_rot_history
                        .latest()
                        .is_some_and(|(latest, _)| latest >= stamp)
                    {
                        recorder.push(StepEvent::Gap(at, bone, StepGap::UnpairedAccel));
                        step.tracker_gap(tracker_key_id(key));
                        cursor.acceleration = Some(stamp.0);
                    }
                    continue;
                };
                if !acceleration.0.iter().all(|v| v.is_finite()) {
                    recorder.push(StepEvent::Gap(at, bone, StepGap::NonfiniteAccel));
                    step.tracker_gap(tracker_key_id(key));
                    cursor.acceleration = Some(stamp.0);
                    continue;
                }
                let acceleration = if input.origin.policy().accel_in_sensor_space() {
                    input.calibration.world_acceleration(raw, 0.0, acceleration)
                } else {
                    acceleration.into_space()
                };
                recorder.push(StepEvent::Accel(stamp.0, bone, acceleration));
                step.observe_tracker_acceleration(
                    tracker_key_id(key),
                    AccelerationSample {
                        at: stamp.0,
                        acceleration,
                    },
                );
                cursor.acceleration = Some(stamp.0);
            }
        }
        if previous != (step.status(), step.progress()) {
            self.bump_calibration_status();
        }
    }
}
