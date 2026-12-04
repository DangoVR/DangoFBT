use std::collections::VecDeque;
use std::num::NonZeroU64;
use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, AutoBoneCommand, Bone, BoneSpace, JobId, LiveChannel, MonoTime, Point, PoseTime,
    ProfileEpoch, Rotation, SkeletonProportions, TrackerKey, TrackerStatus, TransportOrigin,
    Vector, WorldSpace,
};
use slimevr_solver::{
    AUTOBONE_BONES, AutoBoneAvailability, AutoBoneFailure, AutoBoneFrame, AutoBoneOptions,
    AutoBoneProgress, AutoBoneReadiness, AutoBoneRecording, AutoBoneRecordingSubPhase,
    AutoBoneResult, ResetLifecycle, SkeletonOptions, SkeletonSolver, autobone_bone_index,
    impute_autobone_frame,
};
use slimevr_state::AutoBoneProportionPatch;

use super::World;
use super::commands::Change;
use crate::{
    AsyncOutcome, AutoBonePhase, AutoBoneRecordingProgressSnapshot, AutoBoneStatusSnapshot,
    CommandError, EngineEffect, EngineSink,
};

const ALIGN_LAG: Duration = Duration::from_millis(60);
const RECORD_INTERVAL: Duration = Duration::from_millis(20);
const MAX_BRACKET_SPAN: Duration = Duration::from_millis(120);
const MAX_STATIONARY_HOLD: Duration = Duration::from_millis(1500);
const STATIONARY_MAX_ANGLE_DEG: f32 = 2.0;
const HISTORY_PRUNE_AGE: Duration = Duration::from_millis(320);
const MAX_HISTORY_SAMPLES: usize = 200;
const FRESH_SOURCE_WINDOW: Duration = Duration::from_millis(2000);
const IDLE_READINESS_POLL_INTERVAL: Duration = Duration::from_millis(250);
const RECORDING_STATUS_THROTTLE: Duration = Duration::from_millis(200);
const START_NEUTRAL_SECS: u64 = 2;
const END_NEUTRAL_MILLIS: u64 = 1500;
const TOTAL_RECORDING_SECS: u64 = 20;
const DROPOUT_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_HMD_TELEPORT_STEP_M: f32 = 0.15;
const EARLY_FINISH_HMD_EXCURSION_M: f32 = 0.16;
const EARLY_FINISH_KNEE_EXCURSION_DEG: f32 = 22.0;
const EARLY_FINISH_MIN_FRAMES: usize = 60;
const FREEZE_SLOT_THRESHOLD: u32 = 4;
const FREEZE_MIN_LEG_ROT_DEG: f32 = 3.0;

const IDX_HEAD: usize = 0;
const IDX_L_UL: usize = 7;
const IDX_L_LL: usize = 8;
const IDX_L_FOOT: usize = 9;
const IDX_R_UL: usize = 10;
const IDX_R_LL: usize = 11;
const IDX_R_FOOT: usize = 12;

#[must_use]
pub(super) const fn is_valid_head_origin(origin: TransportOrigin) -> bool {
    matches!(origin, TransportOrigin::Driver | TransportOrigin::VrChatOsc)
}

#[must_use]
pub(super) const fn is_valid_body_origin(origin: TransportOrigin) -> bool {
    matches!(
        origin,
        TransportOrigin::Udp
            | TransportOrigin::HidLegacy
            | TransportOrigin::HidV3
            | TransportOrigin::Driver
    )
}

#[derive(Debug, Clone)]
struct TimedHistory<T: Copy> {
    samples: VecDeque<(PoseTime, T)>,
}

impl<T: Copy> Default for TimedHistory<T> {
    fn default() -> Self {
        Self {
            samples: VecDeque::new(),
        }
    }
}

impl<T: Copy> TimedHistory<T> {
    fn clear(&mut self) {
        self.samples.clear();
    }

    fn push(&mut self, pose_time: PoseTime, value: T, prune_before: Option<MonoTime>) {
        if let Some(back) = self.samples.back_mut() {
            if back.0 == pose_time {
                back.1 = value;
                return;
            }
            if pose_time > back.0 {
                self.samples.push_back((pose_time, value));
            } else {
                // Out-of-order insertion near tail: keep monotonic PoseTime order.
                let pos = self.samples.partition_point(|(t, _)| *t < pose_time);
                if pos < self.samples.len() && self.samples[pos].0 == pose_time {
                    self.samples[pos].1 = value;
                } else {
                    self.samples.insert(pos, (pose_time, value));
                }
            }
        } else {
            self.samples.push_back((pose_time, value));
        }

        if let Some(cutoff) = prune_before {
            while self.samples.len() > 2 && self.samples[1].0.0 < cutoff {
                self.samples.pop_front();
            }
        }
        while self.samples.len() > MAX_HISTORY_SAMPLES {
            self.samples.pop_front();
        }
    }

    fn bracket(&self, target: PoseTime) -> Option<(T, T, f32)> {
        let len = self.samples.len();
        if len == 0 {
            return None;
        }
        if target < self.samples[0].0 || target > self.samples[len - 1].0 {
            return None;
        }
        let upper = self.samples.partition_point(|(t, _)| *t < target);
        if upper < len && self.samples[upper].0 == target {
            let v = self.samples[upper].1;
            return Some((v, v, 0.0));
        }
        if upper == 0 || upper >= len {
            return None;
        }
        let (t0, v0) = self.samples[upper - 1];
        let (t1, v1) = self.samples[upper];
        let span = t1.0.checked_since(t0.0)?;
        if span > MAX_BRACKET_SPAN {
            return None;
        }
        if span.is_zero() {
            return Some((v1, v1, 0.0));
        }
        let elapsed = target.0.checked_since(t0.0)?;
        let alpha = (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0);
        Some((v0, v1, alpha))
    }
}

impl TimedHistory<Rotation<BoneSpace, WorldSpace>> {
    fn sample_body_rotation(
        &self,
        target: PoseTime,
        allow_stationary_hold: bool,
    ) -> Option<Rotation<BoneSpace, WorldSpace>> {
        let len = self.samples.len();
        if len == 0 || target < self.samples[0].0 {
            return None;
        }
        let (last_t, last_v) = self.samples[len - 1];
        if target > last_t {
            if allow_stationary_hold
                && target
                    .0
                    .checked_since(last_t.0)
                    .is_some_and(|age| age <= MAX_STATIONARY_HOLD)
            {
                return Some(last_v);
            }
            return None;
        }
        let upper = self.samples.partition_point(|(t, _)| *t < target);
        if upper < len && self.samples[upper].0 == target {
            return Some(self.samples[upper].1);
        }
        if upper == 0 || upper >= len {
            return None;
        }
        let (t0, v0) = self.samples[upper - 1];
        let (t1, v1) = self.samples[upper];
        let span = t1.0.checked_since(t0.0)?;
        if span.is_zero() {
            return Some(v1);
        }
        let stationary_bracket = span <= MAX_STATIONARY_HOLD
            && v0.angle_between(v1).to_degrees() <= STATIONARY_MAX_ANGLE_DEG;
        if span > MAX_BRACKET_SPAN && !stationary_bracket {
            return None;
        }
        let elapsed = target.0.checked_since(t0.0)?;
        let alpha = (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0);
        Some(v0.slerp(v1, alpha))
    }
}

#[derive(Debug)]
pub(super) struct ActiveRecording {
    job: JobId,
    epoch: ProfileEpoch,
    preserve_user_height: bool,
    started_at: MonoTime,
    next_record_at: MonoTime,
    auto_end_neutral_at: MonoTime,
    manual_end_neutral_at: Option<MonoTime>,
    max_stop_at: MonoTime,
    last_valid_frame_at: MonoTime,
    last_status_bump_at: MonoTime,
    initial_proportions: SkeletonProportions,
    head_offset_z: f32,
    head_lock: (TrackerKey, LiveChannel),
    bone_locks: [Option<(TrackerKey, LiveChannel)>; 13],
    required_mask: u16,
    head_pos_history: TimedHistory<Point<WorldSpace>>,
    last_raw_head_pos: Option<Point<WorldSpace>>,
    rot_history: [TimedHistory<Rotation<BoneSpace, WorldSpace>>; 13],
    accel_history: [TimedHistory<f32>; 13],
    frames: Vec<AutoBoneFrame>,
    stutter_count: u32,
    dropped_unsynced_slots: u32,
    prev_emitted_raw_head: Option<Point<WorldSpace>>,
    prev_emitted_legs: Option<[Rotation<BoneSpace, WorldSpace>; 4]>,
    freeze_streak: u32,
    min_hmd_y: Option<f32>,
    max_hmd_y: Option<f32>,
    min_knee_deg: Option<f32>,
    max_knee_deg: Option<f32>,
    last_snapshot: Option<AutoBoneRecordingProgressSnapshot>,
}

#[derive(Debug, Default)]
pub(super) enum AutoBoneWorldState {
    #[default]
    Idle,
    Recording(Box<ActiveRecording>),
    Processing {
        job: JobId,
        epoch: ProfileEpoch,
        progress: AutoBoneProgress,
    },
    Ready {
        job: JobId,
        epoch: ProfileEpoch,
        result: Box<AutoBoneResult>,
    },
    Failed {
        job: Option<JobId>,
        epoch: ProfileEpoch,
        failure: AutoBoneFailure,
    },
}

impl AutoBoneWorldState {
    pub(super) fn snapshot(
        &self,
        worker_available: bool,
        readiness: AutoBoneReadiness,
    ) -> AutoBoneStatusSnapshot {
        let availability = if worker_available {
            AutoBoneAvailability::Available
        } else {
            AutoBoneAvailability::Unavailable
        };
        match self {
            Self::Idle => AutoBoneStatusSnapshot {
                availability,
                phase: AutoBonePhase::Idle,
                readiness,
                ..AutoBoneStatusSnapshot::default()
            },
            Self::Recording(rec) => AutoBoneStatusSnapshot {
                availability,
                phase: AutoBonePhase::Recording,
                readiness,
                job_id: Some(rec.job),
                epoch: Some(rec.epoch),
                recording: rec.last_snapshot.clone(),
                ..AutoBoneStatusSnapshot::default()
            },
            Self::Processing {
                job,
                epoch,
                progress,
            } => AutoBoneStatusSnapshot {
                availability,
                phase: AutoBonePhase::Processing,
                readiness,
                job_id: Some(*job),
                epoch: Some(*epoch),
                processing: Some(*progress),
                ..AutoBoneStatusSnapshot::default()
            },
            Self::Ready { job, epoch, result } => AutoBoneStatusSnapshot {
                availability,
                phase: AutoBonePhase::Ready,
                readiness,
                job_id: Some(*job),
                epoch: Some(*epoch),
                result: Some((**result).clone()),
                ..AutoBoneStatusSnapshot::default()
            },
            Self::Failed {
                job,
                epoch,
                failure,
            } => AutoBoneStatusSnapshot {
                availability,
                phase: AutoBonePhase::Failed,
                readiness,
                job_id: *job,
                epoch: Some(*epoch),
                failure: Some(*failure),
                ..AutoBoneStatusSnapshot::default()
            },
        }
    }
}

impl World {
    pub(crate) fn set_autobone_worker_available(&mut self, available: bool) {
        if self.autobone.autobone_worker_available != available {
            self.autobone.autobone_worker_available = available;
            self.autobone.autobone_readiness_cache = None;
            self.bump_calibration_status();
        }
    }

    pub(crate) fn autobone_readiness(&self, at: MonoTime) -> AutoBoneReadiness {
        let is_fresh = |cap_at: Option<slimevr_domain::CaptureTime>| -> bool {
            cap_at.is_some_and(|t| {
                at.checked_since(t.0)
                    .is_none_or(|age| age <= FRESH_SOURCE_WINDOW)
            })
        };

        let head_row = self
            .trackers
            .assigned_to(Bone::Head)
            .and_then(|key| {
                let row = self.trackers.get(key)?;
                let input = self.inputs.get(&key)?;
                Some((row, input))
            })
            .filter(|(row, input)| {
                row.status == TrackerStatus::Active(ActiveStatus::Ok)
                    && is_valid_head_origin(input.origin)
            });

        let has_head_position = head_row.is_some_and(|(_, input)| {
            input.raw_position.is_some() && is_fresh(input.last_raw_position_at)
        });
        let has_head_rotation = head_row.is_some_and(|(_, input)| {
            input.calibrated.is_some() && is_fresh(input.last_rotation_at)
        });

        let body_bone_ready = |bone: Bone| -> bool {
            let Some(key) = self.trackers.assigned_to(bone) else {
                return false;
            };
            let Some(row) = self.trackers.get(key) else {
                return false;
            };
            let Some(input) = self.inputs.get(&key) else {
                return false;
            };
            row.status == TrackerStatus::Active(ActiveStatus::Ok)
                && is_valid_body_origin(input.origin)
                && input.calibrated.is_some()
                && is_fresh(input.last_rotation_at)
        };

        let has_torso = [
            Bone::UpperChest,
            Bone::LowerChest,
            Bone::UpperWaist,
            Bone::LowerWaist,
            Bone::Hip,
        ]
        .into_iter()
        .any(body_bone_ready);

        let has_legs = [
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ]
        .into_iter()
        .all(body_bone_ready);

        let busy_other_calibration = self.calibration.height_in_progress
            || self.calibration.resets.lifecycle() == ResetLifecycle::Running
            || self.inputs.values().any(|i| i.yaw_smoothing.is_some());

        AutoBoneReadiness {
            worker_available: self.autobone.autobone_worker_available,
            has_head_position,
            has_head_rotation,
            has_torso,
            has_legs,
            busy_other_calibration,
            paused: self.paused,
        }
    }

    pub(crate) fn autobone_busy(&self) -> bool {
        matches!(
            self.autobone.autobone,
            AutoBoneWorldState::Recording(_) | AutoBoneWorldState::Processing { .. }
        )
    }

    pub(super) fn execute_autobone_command(
        &mut self,
        at: MonoTime,
        ticket_id: NonZeroU64,
        command: AutoBoneCommand,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        match command {
            AutoBoneCommand::QueryAvailability => {
                sink.on_effect(EngineEffect::AutoBoneAvailability {
                    ticket_id,
                    availability: if self.autobone.autobone_worker_available {
                        AutoBoneAvailability::Available
                    } else {
                        AutoBoneAvailability::Unavailable
                    },
                });
                Ok(Change::None)
            }
            AutoBoneCommand::StartRecording {
                preserve_user_height,
                epoch,
            } => {
                self.check_epoch(epoch)?;
                let readiness = self.autobone_readiness(at);
                self.autobone.autobone_readiness_cache = Some(readiness);
                if !readiness.worker_available {
                    return Err(CommandError::Precondition("AutoBone worker unavailable"));
                }
                if readiness.paused {
                    return Err(CommandError::Precondition("tracking is paused"));
                }
                if readiness.busy_other_calibration || self.autobone_busy() {
                    return Err(CommandError::Busy);
                }
                if !readiness.is_ready() {
                    return Err(CommandError::Precondition(
                        "required head, torso, or leg trackers are not ready",
                    ));
                }

                let job = self.allocate_job_id();
                let recording =
                    self.build_active_recording(at, job, epoch, preserve_user_height)?;
                self.autobone.autobone = AutoBoneWorldState::Recording(Box::new(recording));
                self.bump_calibration_status();
                Ok(Change::JobStarted(job))
            }
            AutoBoneCommand::FinishRecording { job } => {
                let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
                    return Err(CommandError::Precondition("no AutoBone recording active"));
                };
                if rec.job != job {
                    return Err(CommandError::NotFound);
                }
                let can_finish = rec.last_snapshot.as_ref().is_some_and(|s| {
                    s.can_finish_early && s.sub_phase == AutoBoneRecordingSubPhase::Moving
                });
                if !can_finish {
                    return Err(CommandError::Precondition(
                        "AutoBone movement coverage is not ready to finish early",
                    ));
                }
                let t_align = MonoTime::from_elapsed(at.as_duration().saturating_sub(ALIGN_LAG));
                if rec.manual_end_neutral_at.is_none() {
                    rec.manual_end_neutral_at = Some(t_align);
                    rec.refresh_snapshot(at);
                    self.bump_calibration_status();
                }
                Ok(Change::Transient)
            }
            AutoBoneCommand::Cancel { job } => match &self.autobone.autobone {
                AutoBoneWorldState::Recording(rec) if rec.job == job => {
                    self.autobone.autobone = AutoBoneWorldState::Idle;
                    self.bump_calibration_status();
                    Ok(Change::Transient)
                }
                AutoBoneWorldState::Processing { job: active, .. } if *active == job => {
                    sink.on_effect(EngineEffect::CancelAutoBoneJob { job });
                    self.autobone.autobone = AutoBoneWorldState::Idle;
                    self.bump_calibration_status();
                    Ok(Change::Transient)
                }
                AutoBoneWorldState::Ready { job: active, .. } if *active == job => {
                    self.autobone.autobone = AutoBoneWorldState::Idle;
                    self.bump_calibration_status();
                    Ok(Change::Transient)
                }
                AutoBoneWorldState::Failed {
                    job: Some(active), ..
                } if *active == job => {
                    self.autobone.autobone = AutoBoneWorldState::Idle;
                    self.bump_calibration_status();
                    Ok(Change::Transient)
                }
                _ => Err(CommandError::NotFound),
            },
            AutoBoneCommand::Apply { job, epoch } => {
                self.check_epoch(epoch)?;
                let ready = match std::mem::replace(
                    &mut self.autobone.autobone,
                    AutoBoneWorldState::Idle,
                ) {
                    AutoBoneWorldState::Ready {
                        job: active,
                        epoch: ready_epoch,
                        result,
                    } if active == job && ready_epoch == epoch => result,
                    other => {
                        self.autobone.autobone = other;
                        return Err(CommandError::Precondition(
                            "no matching AutoBone result ready to apply",
                        ));
                    }
                };
                let applied = ready.applied_values;
                let patch = AutoBoneProportionPatch {
                    neck: applied.neck,
                    upper_chest: applied.upper_chest,
                    lower_chest: applied.lower_chest,
                    upper_waist: applied.upper_waist,
                    lower_waist: applied.lower_waist,
                    hip: applied.hip,
                    hips_width: applied.hips_width,
                    upper_leg: applied.upper_leg,
                    lower_leg: applied.lower_leg,
                };
                let changed = self
                    .profiles
                    .user
                    .apply_autobone_proportions(patch, ready.updated_eye_height)
                    .map_err(|_| CommandError::Precondition("invalid AutoBone proportions"))?;
                if changed {
                    solver.set_proportions(self.profiles.user.skeleton_proportions());
                    Ok(Change::Persistent)
                } else {
                    self.bump_calibration_status();
                    Ok(Change::Transient)
                }
            }
        }
    }

    pub(crate) fn invalidate_autobone(
        &mut self,
        reason: AutoBoneFailure,
        recording_only: bool,
        sink: &mut impl EngineSink,
    ) {
        match &self.autobone.autobone {
            AutoBoneWorldState::Idle => {}
            AutoBoneWorldState::Recording(rec) => {
                let job = rec.job;
                let epoch = rec.epoch;
                self.autobone.autobone = AutoBoneWorldState::Failed {
                    job: Some(job),
                    epoch,
                    failure: reason,
                };
                self.bump_calibration_status();
            }
            AutoBoneWorldState::Processing { job, epoch, .. } => {
                if !recording_only {
                    let job = *job;
                    let epoch = *epoch;
                    sink.on_effect(EngineEffect::CancelAutoBoneJob { job });
                    self.autobone.autobone = AutoBoneWorldState::Failed {
                        job: Some(job),
                        epoch,
                        failure: reason,
                    };
                    self.bump_calibration_status();
                }
            }
            AutoBoneWorldState::Ready { .. } | AutoBoneWorldState::Failed { .. } => {
                if !recording_only {
                    self.autobone.autobone = AutoBoneWorldState::Idle;
                    self.bump_calibration_status();
                }
            }
        }
    }

    pub(crate) fn handle_autobone_async(&mut self, outcome: &AsyncOutcome) {
        match outcome {
            AsyncOutcome::AutoBoneProgress { job, progress } => {
                if let AutoBoneWorldState::Processing {
                    job: active,
                    progress: slot,
                    ..
                } = &mut self.autobone.autobone
                    && *active == *job
                    && *slot != *progress
                {
                    *slot = *progress;
                    self.bump_calibration_status();
                }
            }
            AsyncOutcome::AutoBoneFinished { job, epoch, result } => {
                let matches = matches!(
                    &self.autobone.autobone,
                    AutoBoneWorldState::Processing {
                        job: active,
                        epoch: active_epoch,
                        ..
                    } if *active == *job && *active_epoch == *epoch
                );
                if !matches {
                    return;
                }
                self.autobone.autobone = match result {
                    Ok(res) => AutoBoneWorldState::Ready {
                        job: *job,
                        epoch: *epoch,
                        result: res.clone(),
                    },
                    Err(failure) => {
                        if *failure == AutoBoneFailure::Cancelled {
                            AutoBoneWorldState::Idle
                        } else {
                            AutoBoneWorldState::Failed {
                                job: Some(*job),
                                epoch: *epoch,
                                failure: *failure,
                            }
                        }
                    }
                };
                self.bump_calibration_status();
            }
            _ => {}
        }
    }

    pub(crate) fn on_autobone_sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        bone: Option<Bone>,
        raw_position: Option<(PoseTime, Point<WorldSpace>)>,
        calibrated_rotation: Option<(PoseTime, Rotation<BoneSpace, WorldSpace>)>,
        raw_accel_sq: Option<(PoseTime, f32)>,
    ) {
        let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
            return;
        };
        let Some(bone) = bone else {
            return;
        };
        let Some(ab_idx) = autobone_bone_index(bone) else {
            return;
        };
        let Some((locked_key, locked_chan)) = rec.bone_locks[ab_idx] else {
            return;
        };
        let Some(input) = self.inputs.get(&key) else {
            return;
        };
        if key != locked_key || input.channel != locked_chan {
            return;
        }
        let prune_before = at
            .as_duration()
            .checked_sub(HISTORY_PRUNE_AGE)
            .map(MonoTime::from_elapsed);

        if bone == Bone::Head
            && let Some((pose_time, raw_pos)) = raw_position
        {
            if let Some(prev) = rec.last_raw_head_pos
                && raw_pos.distance(prev) > MAX_HMD_TELEPORT_STEP_M
            {
                let job = rec.job;
                let epoch = rec.epoch;
                self.autobone.autobone = AutoBoneWorldState::Failed {
                    job: Some(job),
                    epoch,
                    failure: AutoBoneFailure::HmdTrackingUnstable,
                };
                self.bump_calibration_status();
                return;
            }
            rec.last_raw_head_pos = Some(raw_pos);
            rec.head_pos_history.push(pose_time, raw_pos, prune_before);
        }
        if let Some((pose_time, rot)) = calibrated_rotation {
            if let Some((prev_t, prev_rot)) = rec.rot_history[ab_idx].samples.back().copied()
                && pose_time
                    .0
                    .checked_since(prev_t.0)
                    .is_some_and(|span| span > MAX_BRACKET_SPAN)
                && rot.angle_between(prev_rot).to_degrees() > STATIONARY_MAX_ANGLE_DEG
            {
                let before = rec.frames.len();
                rec.frames
                    .retain(|frame| frame.pose_time <= prev_t || frame.pose_time >= pose_time);
                let purged = before.saturating_sub(rec.frames.len()) as u32;
                if purged > 0 {
                    rec.dropped_unsynced_slots = rec.dropped_unsynced_slots.saturating_add(purged);
                    rec.refresh_snapshot(at);
                }
            }
            rec.rot_history[ab_idx].push(pose_time, rot, prune_before);
        }
        if let Some((pose_time, accel_sq)) = raw_accel_sq {
            rec.accel_history[ab_idx].push(pose_time, accel_sq, prune_before);
        }
    }

    pub(crate) fn on_autobone_continuity_gap(
        &mut self,
        channel: Option<LiveChannel>,
        session_keys: &[TrackerKey],
    ) {
        let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
            return;
        };
        if let Some(channel) = channel {
            if rec.head_lock.1 == channel {
                rec.head_pos_history.clear();
                rec.last_raw_head_pos = None;
            }
            for (idx, lock) in rec.bone_locks.iter().enumerate() {
                if lock.is_some_and(|(_, ch)| ch == channel) {
                    rec.rot_history[idx].clear();
                    rec.accel_history[idx].clear();
                }
            }
        } else {
            for &key in session_keys {
                if rec.head_lock.0 == key {
                    rec.head_pos_history.clear();
                    rec.last_raw_head_pos = None;
                }
                for (idx, lock) in rec.bone_locks.iter().enumerate() {
                    if lock.is_some_and(|(k, _)| k == key) {
                        rec.rot_history[idx].clear();
                        rec.accel_history[idx].clear();
                    }
                }
            }
        }
    }

    pub(crate) fn verify_autobone_sources(&mut self, sink: &mut impl EngineSink) {
        let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
            return;
        };
        // Head and required torso/leg sources must stay bound to the exact locked (TrackerKey, LiveChannel)
        // with valid transport origin. Optional feet only clear history if detached/reassigned.
        let mut required_failed = false;
        let check_bone = |ab_idx: usize, expected: (TrackerKey, LiveChannel)| -> bool {
            let bone = AUTOBONE_BONES[ab_idx];
            let Some(current_key) = self.trackers.assigned_to(bone) else {
                return false;
            };
            if current_key != expected.0 {
                return false;
            }
            let Some(input) = self.inputs.get(&current_key) else {
                return false;
            };
            if input.channel != expected.1 {
                return false;
            }
            if bone == Bone::Head {
                is_valid_head_origin(input.origin)
            } else {
                is_valid_body_origin(input.origin)
            }
        };

        if !check_bone(IDX_HEAD, rec.head_lock) {
            required_failed = true;
        } else {
            for (ab_idx, lock) in rec.bone_locks.iter_mut().enumerate() {
                let Some(expected) = *lock else { continue };
                if !check_bone(ab_idx, expected) {
                    if (rec.required_mask & (1 << ab_idx)) != 0 {
                        required_failed = true;
                        break;
                    }
                    // Optional foot detached or replaced -> clear optional lock & history
                    *lock = None;
                    rec.rot_history[ab_idx].clear();
                    rec.accel_history[ab_idx].clear();
                }
            }
        }

        if required_failed {
            self.invalidate_autobone(AutoBoneFailure::SourceChanged, true, sink);
        }
    }

    /// Samples at 20 ms slots AFTER `solver.step` with 60 ms `ALIGN_LAG` and no extrapolation.
    pub(crate) fn sample_autobone_slot(
        &mut self,
        at: MonoTime,
        solver_options: &SkeletonOptions,
        sink: &mut impl EngineSink,
    ) {
        let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
            return;
        };

        if at < rec.next_record_at {
            return;
        }
        while rec.next_record_at <= at {
            rec.next_record_at =
                MonoTime::from_elapsed(rec.next_record_at.as_duration() + RECORD_INTERVAL);
        }

        let Some(t_align_dur) = at.as_duration().checked_sub(ALIGN_LAG) else {
            return;
        };
        if t_align_dur < rec.started_at.as_duration() {
            return;
        }
        let t_align = PoseTime(MonoTime::from_elapsed(t_align_dur));

        let target_stop_at = rec.target_stop_at();
        if t_align.0 >= target_stop_at {
            self.finish_autobone_recording(sink);
            return;
        }

        let sub_phase = if t_align.0 < rec.moving_started_at() {
            AutoBoneRecordingSubPhase::StartNeutral
        } else if t_align.0 < rec.end_neutral_started_at() {
            AutoBoneRecordingSubPhase::Moving
        } else {
            AutoBoneRecordingSubPhase::EndNeutral
        };

        let Some((hp0, hp1, hp_alpha)) = rec.head_pos_history.bracket(t_align) else {
            rec.dropped_unsynced_slots += 1;
            return;
        };
        let raw_head_pos = hp0.lerp(hp1, hp_alpha);

        let mut raw_rots: [Option<Rotation<BoneSpace, WorldSpace>>; 13] = [None; 13];
        let mut fresh_mask: u16 = 0;
        for (ab_idx, hist) in rec.rot_history.iter().enumerate() {
            if ab_idx == IDX_HEAD {
                if let Some((r0, r1, alpha)) = hist.bracket(t_align) {
                    raw_rots[ab_idx] = Some(r0.slerp(r1, alpha));
                    fresh_mask |= 1 << ab_idx;
                }
            } else {
                let allow_hold = rec.bone_locks[ab_idx].is_some_and(|(key, _)| {
                    self.trackers
                        .get(key)
                        .is_some_and(|row| row.status == TrackerStatus::Active(ActiveStatus::Ok))
                });
                if let Some(rot) = hist.sample_body_rotation(t_align, allow_hold) {
                    raw_rots[ab_idx] = Some(rot);
                    fresh_mask |= 1 << ab_idx;
                }
            }
        }

        let has_head_rot = (fresh_mask & (1 << IDX_HEAD)) != 0;
        let has_torso = (fresh_mask & ((1 << 2) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6))) != 0;
        let has_legs = (fresh_mask
            & ((1 << IDX_L_UL) | (1 << IDX_L_LL) | (1 << IDX_R_UL) | (1 << IDX_R_LL)))
            == ((1 << IDX_L_UL) | (1 << IDX_L_LL) | (1 << IDX_R_UL) | (1 << IDX_R_LL));
        if !has_head_rot || !has_torso || !has_legs {
            rec.dropped_unsynced_slots += 1;
            return;
        }

        let head_rot = raw_rots[IDX_HEAD].expect("checked head rot");
        let head_offset = self
            .inputs
            .get(&rec.head_lock.0)
            .and_then(|input| input.bone_offsets.get(&Bone::Head).copied())
            .unwrap_or([0.0; 3]);
        let world_offset =
            head_rot.rotate_vector(Vector::new(head_offset[0], head_offset[1], head_offset[2]));
        let head_position = Point::new(
            raw_head_pos.0[0] + world_offset.0[0],
            raw_head_pos.0[1] + world_offset.0[1],
            raw_head_pos.0[2] + world_offset.0[2],
        );

        let cur_legs = [
            raw_rots[IDX_L_UL].expect("L_UL"),
            raw_rots[IDX_L_LL].expect("L_LL"),
            raw_rots[IDX_R_UL].expect("R_UL"),
            raw_rots[IDX_R_LL].expect("R_LL"),
        ];
        if let (Some(prev_hp), Some(prev_legs)) = (rec.prev_emitted_raw_head, rec.prev_emitted_legs)
        {
            if raw_head_pos.distance(prev_hp) < 1e-6 {
                let mut max_leg_deg = 0.0_f32;
                for (a, b) in cur_legs.iter().zip(prev_legs.iter()) {
                    max_leg_deg = max_leg_deg.max(a.angle_between(*b).to_degrees());
                }
                if max_leg_deg > FREEZE_MIN_LEG_ROT_DEG {
                    rec.freeze_streak += 1;
                    if rec.freeze_streak >= FREEZE_SLOT_THRESHOLD {
                        rec.stutter_count += 1;
                        return;
                    }
                } else {
                    rec.freeze_streak = 0;
                }
            } else {
                rec.freeze_streak = 0;
            }
        }
        rec.prev_emitted_raw_head = Some(raw_head_pos);
        rec.prev_emitted_legs = Some(cur_legs);
        rec.last_valid_frame_at = at;

        let pre_impute_foot_rotations = [raw_rots[IDX_L_FOOT], raw_rots[IDX_R_FOOT]];
        let accel_at = |idx: usize| -> Option<f32> {
            rec.accel_history[idx]
                .bracket(t_align)
                .map(|(a, b, alpha)| a + (b - a) * alpha)
        };
        let shin_accel_sq = [accel_at(IDX_L_LL), accel_at(IDX_R_LL)];
        let foot_accel_sq = [accel_at(IDX_L_FOOT), accel_at(IDX_R_FOOT)];
        let rotations = impute_autobone_frame(&raw_rots, solver_options);

        // Track excursion stats for UI readiness and Finish Early gating.
        let hy = head_position.0[1];
        rec.min_hmd_y = Some(rec.min_hmd_y.map_or(hy, |m| m.min(hy)));
        rec.max_hmd_y = Some(rec.max_hmd_y.map_or(hy, |m| m.max(hy)));
        let l_knee = rotations[IDX_L_UL]
            .angle_between(rotations[IDX_L_LL])
            .to_degrees();
        let r_knee = rotations[IDX_R_UL]
            .angle_between(rotations[IDX_R_LL])
            .to_degrees();
        let avg_knee = 0.5 * (l_knee + r_knee);
        rec.min_knee_deg = Some(rec.min_knee_deg.map_or(avg_knee, |m| m.min(avg_knee)));
        rec.max_knee_deg = Some(rec.max_knee_deg.map_or(avg_knee, |m| m.max(avg_knee)));

        rec.frames.push(AutoBoneFrame {
            pose_time: t_align,
            head_position,
            rotations,
            pre_impute_foot_rotations,
            fresh_sensor_mask: fresh_mask,
            shin_accel_sq,
            foot_accel_sq,
            sub_phase,
        });
        rec.refresh_snapshot(at);
    }

    pub(crate) fn advance_autobone_watchdogs(&mut self, at: MonoTime, sink: &mut impl EngineSink) {
        if matches!(
            self.autobone.autobone,
            AutoBoneWorldState::Idle
                | AutoBoneWorldState::Ready { .. }
                | AutoBoneWorldState::Failed { .. }
        ) {
            let should_check = self
                .autobone
                .autobone_idle_checked_at
                .is_none_or(|prev| at.checked_since(prev) >= Some(IDLE_READINESS_POLL_INTERVAL));
            if should_check {
                self.autobone.autobone_idle_checked_at = Some(at);
                let next = self.autobone_readiness(at);
                if self.autobone.autobone_readiness_cache != Some(next) {
                    self.autobone.autobone_readiness_cache = Some(next);
                    self.bump_calibration_status();
                }
            }
            return;
        }

        let action = match &mut self.autobone.autobone {
            AutoBoneWorldState::Recording(rec) => {
                if let Some(elapsed) = at.checked_since(rec.last_valid_frame_at)
                    && elapsed >= DROPOUT_TIMEOUT
                    && at.checked_since(rec.started_at) >= Some(DROPOUT_TIMEOUT + ALIGN_LAG)
                {
                    Err(AutoBoneFailure::MissingTrackers)
                } else if at >= rec.drain_stop_at() {
                    Ok(true)
                } else {
                    if at.checked_since(rec.last_status_bump_at) >= Some(RECORDING_STATUS_THROTTLE)
                    {
                        rec.last_status_bump_at = at;
                        rec.refresh_snapshot(at);
                        Ok(false)
                    } else {
                        return;
                    }
                }
            }
            _ => return,
        };

        match action {
            Err(failure) => {
                self.invalidate_autobone(failure, true, sink);
            }
            Ok(true) => {
                self.finish_autobone_recording(sink);
            }
            Ok(false) => {
                self.bump_calibration_status();
            }
        }
    }

    fn finish_autobone_recording(&mut self, sink: &mut impl EngineSink) {
        let AutoBoneWorldState::Recording(rec) =
            std::mem::replace(&mut self.autobone.autobone, AutoBoneWorldState::Idle)
        else {
            return;
        };
        let job = rec.job;
        let epoch = rec.epoch;
        let preserve_user_height = rec.preserve_user_height;
        let recording = Box::new(AutoBoneRecording {
            frames: rec.frames,
            initial_proportions: rec.initial_proportions,
            head_offset_z: rec.head_offset_z,
            stutter_count: rec.stutter_count,
            dropped_unsynced_slots: rec.dropped_unsynced_slots,
        });
        let options = AutoBoneOptions {
            preserve_user_height,
            ..AutoBoneOptions::default()
        };
        self.autobone.autobone = AutoBoneWorldState::Processing {
            job,
            epoch,
            progress: AutoBoneProgress {
                step: 0,
                total_steps: 25,
                slide_rms_m: 0.0,
            },
        };
        self.bump_calibration_status();
        sink.on_effect(EngineEffect::StartAutoBoneJob {
            job,
            epoch,
            recording,
            options,
        });
    }

    fn allocate_job_id(&mut self) -> JobId {
        let id =
            NonZeroU64::new(self.autobone.next_autobone_job_id).expect("non-zero AutoBone JobId");
        self.autobone.next_autobone_job_id =
            self.autobone.next_autobone_job_id.saturating_add(1).max(1);
        JobId(id)
    }

    fn build_active_recording(
        &self,
        at: MonoTime,
        job: JobId,
        epoch: ProfileEpoch,
        preserve_user_height: bool,
    ) -> Result<ActiveRecording, CommandError> {
        let lock_bone = |bone: Bone| -> Option<(TrackerKey, LiveChannel)> {
            let key = self.trackers.assigned_to(bone)?;
            let row = self.trackers.get(key)?;
            let input = self.inputs.get(&key)?;
            if row.status != TrackerStatus::Active(ActiveStatus::Ok) {
                return None;
            }
            let valid_origin = if bone == Bone::Head {
                is_valid_head_origin(input.origin)
            } else {
                is_valid_body_origin(input.origin)
            };
            valid_origin.then_some((key, input.channel))
        };

        let head_lock = lock_bone(Bone::Head).ok_or(CommandError::Precondition(
            "whitelisted head tracker missing",
        ))?;
        let mut bone_locks = [None; 13];
        let mut required_mask = 1_u16 << IDX_HEAD;
        let mut torso_count = 0_u8;
        for (idx, &bone) in AUTOBONE_BONES.iter().enumerate() {
            bone_locks[idx] = lock_bone(bone);
            if matches!(
                bone,
                Bone::Head
                    | Bone::LeftUpperLeg
                    | Bone::LeftLowerLeg
                    | Bone::RightUpperLeg
                    | Bone::RightLowerLeg
            ) {
                if bone_locks[idx].is_none() {
                    return Err(CommandError::Precondition("required tracker missing"));
                }
                required_mask |= 1 << idx;
            } else if matches!(
                bone,
                Bone::UpperChest
                    | Bone::LowerChest
                    | Bone::UpperWaist
                    | Bone::LowerWaist
                    | Bone::Hip
            ) && bone_locks[idx].is_some()
            {
                torso_count += 1;
                required_mask |= 1 << idx;
            }
        }
        if torso_count == 0 {
            return Err(CommandError::Precondition("torso tracker missing"));
        }

        let head_input = self
            .inputs
            .get(&head_lock.0)
            .ok_or(CommandError::Precondition("head tracker unavailable"))?;
        let head_offset_z = head_input
            .bone_offsets
            .get(&Bone::Head)
            .map_or(0.0, |off| off[2]);

        let mut head_pos_history = TimedHistory::default();
        let mut last_raw_head_pos = None;
        if let Some((pose_time, raw_pos)) = head_input.raw_position {
            head_pos_history.push(pose_time, raw_pos, None);
            last_raw_head_pos = Some(raw_pos);
        }

        let mut rot_history: [TimedHistory<Rotation<BoneSpace, WorldSpace>>; 13] =
            std::array::from_fn(|_| TimedHistory::default());
        let accel_history: [TimedHistory<f32>; 13] =
            std::array::from_fn(|_| TimedHistory::default());
        for (idx, lock) in bone_locks.iter().enumerate() {
            if let Some((key, _)) = lock
                && let Some(input) = self.inputs.get(key)
                && let Some((pose_time, _)) = input.raw
                && let Some(calibrated) = input.calibrated
            {
                rot_history[idx].push(pose_time, calibrated, None);
            }
        }

        let auto_end_neutral_at = MonoTime::from_elapsed(
            at.as_duration() + Duration::from_secs(TOTAL_RECORDING_SECS)
                - Duration::from_millis(END_NEUTRAL_MILLIS),
        );
        let max_stop_at =
            MonoTime::from_elapsed(at.as_duration() + Duration::from_secs(TOTAL_RECORDING_SECS));

        let mut rec = ActiveRecording {
            job,
            epoch,
            preserve_user_height,
            started_at: at,
            next_record_at: at,
            auto_end_neutral_at,
            manual_end_neutral_at: None,
            max_stop_at,
            last_valid_frame_at: at,
            last_status_bump_at: at,
            initial_proportions: self.profiles.user.skeleton_proportions(),
            head_offset_z,
            head_lock,
            bone_locks,
            required_mask,
            head_pos_history,
            last_raw_head_pos,
            rot_history,
            accel_history,
            frames: Vec::with_capacity(1024),
            stutter_count: 0,
            dropped_unsynced_slots: 0,
            prev_emitted_raw_head: None,
            prev_emitted_legs: None,
            freeze_streak: 0,
            min_hmd_y: None,
            max_hmd_y: None,
            min_knee_deg: None,
            max_knee_deg: None,
            last_snapshot: None,
        };
        rec.refresh_snapshot(at);
        Ok(rec)
    }
}

impl ActiveRecording {
    fn moving_started_at(&self) -> MonoTime {
        MonoTime::from_elapsed(
            self.started_at.as_duration() + Duration::from_secs(START_NEUTRAL_SECS),
        )
    }

    fn end_neutral_started_at(&self) -> MonoTime {
        self.manual_end_neutral_at
            .unwrap_or(self.auto_end_neutral_at)
    }

    fn target_stop_at(&self) -> MonoTime {
        let stop = MonoTime::from_elapsed(
            self.end_neutral_started_at().as_duration() + Duration::from_millis(END_NEUTRAL_MILLIS),
        );
        if stop < self.max_stop_at {
            stop
        } else {
            self.max_stop_at
        }
    }

    fn drain_stop_at(&self) -> MonoTime {
        MonoTime::from_elapsed(self.target_stop_at().as_duration() + ALIGN_LAG)
    }

    fn refresh_snapshot(&mut self, at: MonoTime) {
        let total_dur = self
            .target_stop_at()
            .checked_since(self.started_at)
            .unwrap_or(Duration::from_secs(TOTAL_RECORDING_SECS));
        let elapsed_dur = at.checked_since(self.started_at).unwrap_or_default();
        let total_secs = total_dur.as_secs_f32().max(0.1);
        let elapsed_secs = elapsed_dur.as_secs_f32().min(total_secs);
        let progress_ratio = (elapsed_secs / total_secs).clamp(0.0, 1.0);
        let t_align = MonoTime::from_elapsed(at.as_duration().saturating_sub(ALIGN_LAG));
        let sub_phase = if t_align < self.moving_started_at() {
            AutoBoneRecordingSubPhase::StartNeutral
        } else if t_align < self.end_neutral_started_at() {
            AutoBoneRecordingSubPhase::Moving
        } else {
            AutoBoneRecordingSubPhase::EndNeutral
        };
        let hmd_excursion_m = match (self.min_hmd_y, self.max_hmd_y) {
            (Some(lo), Some(hi)) => (hi - lo).max(0.0),
            _ => 0.0,
        };
        let knee_excursion_deg = match (self.min_knee_deg, self.max_knee_deg) {
            (Some(lo), Some(hi)) => (hi - lo).max(0.0),
            _ => 0.0,
        };
        let can_finish_early = sub_phase == AutoBoneRecordingSubPhase::Moving
            && self.manual_end_neutral_at.is_none()
            && self.frames.len() >= EARLY_FINISH_MIN_FRAMES
            && hmd_excursion_m >= EARLY_FINISH_HMD_EXCURSION_M
            && knee_excursion_deg >= EARLY_FINISH_KNEE_EXCURSION_DEG;
        self.last_snapshot = Some(AutoBoneRecordingProgressSnapshot {
            sub_phase,
            elapsed_secs,
            total_secs,
            progress_ratio,
            hmd_excursion_m,
            knee_excursion_deg,
            can_finish_early,
            usable_frames: self.frames.len(),
            preserve_user_height: self.preserve_user_height,
        });
    }
}
