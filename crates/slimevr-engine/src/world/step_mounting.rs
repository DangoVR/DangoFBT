use std::time::Duration;

use slimevr_domain::{
    Bone, MonoTime, PoseTime, RawRotation, RawSample, Rotation, SensorSpace, TrackerKey,
    TrackingSpace, TransportOrigin, Vector,
};
use slimevr_solver::{AccelerationSample, ResetLifecycle, StepMotion};

use super::tracker_input::TrackerInput;
use super::{OK, World, tracker_key_id};

const MAX_SENSOR_AGE: Duration = Duration::from_millis(200);
const NEUTRAL_WINDOW: Duration = Duration::from_millis(300);

#[derive(Debug, Default)]
pub(super) struct StepCursor {
    pose: Option<MonoTime>,
    acceleration: Option<MonoTime>,
    position: Option<MonoTime>,
    floor: Option<MonoTime>,
}

fn fresh(at: MonoTime, stamp: MonoTime) -> bool {
    at.checked_since(stamp)
        .is_some_and(|age| age <= MAX_SENSOR_AGE)
}

pub(super) fn fresh_rotation(input: &TrackerInput, at: MonoTime) -> bool {
    input
        .last_rotation_at
        .is_some_and(|stamp| fresh(at, stamp.0))
        && input.raw.is_some_and(|(stamp, raw)| {
            fresh(at, stamp.0) && raw.attitude().xyzw().iter().all(|v| v.is_finite())
        })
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

    pub(super) fn step_has_trackers(&self, at: MonoTime) -> bool {
        self.trackers.iter().any(|row| {
            row.assigned_bone.is_some()
                && row.status == OK
                && !row.fallback_active
                && self
                    .inputs
                    .get(&row.key)
                    .is_some_and(|input| input.position.is_none() && fresh_rotation(input, at))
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
            input.position.is_some()
                || row.status != OK
                || !fresh_rotation(input, at)
                || self.calibration.resets.has_step_baseline(
                    tracker_key_id(row.key),
                    bone,
                    input.calibration,
                )
        })
    }

    pub(super) fn begin_step_inputs(&mut self, at: MonoTime) {
        self.calibration.step_attempt_id = self.calibration.step_attempt_id.wrapping_add(1);
        self.calibration.step_cursors.clear();
        self.calibration.step_head = self
            .trackers
            .assigned_to(Bone::Head)
            .and_then(|key| self.inputs.get(&key).map(|input| (key, input.channel)));
        for &key in &self.calibration.reset_keys {
            self.calibration.step_cursors.insert(
                key,
                StepCursor {
                    pose: Some(at),
                    acceleration: Some(at),
                    position: Some(at),
                    floor: Some(at),
                },
            );
        }
        self.bump_calibration_status();
    }

    pub(super) fn invalidate_step_for_edit(&mut self, key: TrackerKey) {
        self.calibration
            .resets
            .invalidate_step_baseline(tracker_key_id(key));
        self.bump_calibration_status();
    }

    pub(super) fn step_source_gap(&mut self, key: TrackerKey) {
        let prev = self.calibration.resets.step_mounting.progress();
        let status = self.calibration.resets.step_mounting.status();
        if self
            .calibration
            .step_head
            .is_some_and(|(head, _)| key == head)
        {
            self.calibration.resets.step_mounting.invalidate_head();
        } else {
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

    pub(super) fn verify_step_head(&mut self, at: MonoTime) {
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running {
            return;
        }
        let ready = self.calibration.step_head.is_some_and(|(key, channel)| {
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
        });
        if !ready {
            self.calibration.resets.step_mounting.invalidate_head();
        }
    }

    pub(super) fn observe_step_sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        sample: &RawSample,
    ) {
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running {
            return;
        }
        let Some(cursor) = self.calibration.step_cursors.get_mut(&key) else {
            return;
        };
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let input = &self.inputs[&key];
        let step = &mut self.calibration.resets.step_mounting;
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
        if row.status != OK
            || row.fallback_active
            || !fresh(at, sample.pose_time.0)
            || !fresh(at, sample.captured_at.0)
        {
            if head {
                step.invalidate_head();
            } else {
                step.tracker_gap(tracker_key_id(key));
            }
        } else if head {
            if sample.position.is_some()
                && cursor
                    .position
                    .is_some_and(|previous| sample.pose_time.0 < previous)
            {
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
                step.observe_head_pose(stamp.0, position + rotation.rotate_vector(local), rotation);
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
                step.observe_tracker_pose(
                    tracker_key_id(key),
                    sample.pose_time.0,
                    input.calibration.calibrated(raw, 0.0),
                );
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
                        step.tracker_gap(tracker_key_id(key));
                        cursor.acceleration = Some(stamp.0);
                    }
                    continue;
                };
                if !acceleration.0.iter().all(|v| v.is_finite()) {
                    step.tracker_gap(tracker_key_id(key));
                    cursor.acceleration = Some(stamp.0);
                    continue;
                }
                step.observe_tracker_acceleration(
                    tracker_key_id(key),
                    AccelerationSample {
                        at: stamp.0,
                        acceleration: if matches!(
                            input.origin,
                            TransportOrigin::Udp
                                | TransportOrigin::HidLegacy
                                | TransportOrigin::HidV3
                        ) {
                            input.calibration.world_acceleration(raw, 0.0, acceleration)
                        } else {
                            acceleration.into_space()
                        },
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
