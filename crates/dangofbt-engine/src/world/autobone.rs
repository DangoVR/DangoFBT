use std::num::NonZeroU64;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, AutoBoneCommand, Bone, BoneSpace, JobId, LiveChannel, MonoTime, Point, PoseTime,
    ProfileEpoch, Rotation, SkeletonProportions, TrackerKey, TrackerStatus, TransportOrigin,
    Vector, WorldSpace,
};
use dangofbt_solver::{
    AUTOBONE_BONES, AutoBoneAvailability, AutoBoneFailure, AutoBoneFrame, AutoBoneOptions,
    AutoBoneProgress, AutoBoneReadiness, AutoBoneRecording, AutoBoneRecordingSubPhase,
    AutoBoneResult, ResetLifecycle, SkeletonOptions, SkeletonSolver, autobone_bone_index,
    impute_autobone_frame,
};
use dangofbt_state::AutoBoneProportionPatch;

use super::World;
use super::commands::Change;
use super::timed_history::{
    ALIGN_LAG, MAX_BRACKET_SPAN, MAX_STATIONARY_HOLD, STATIONARY_MAX_ANGLE_DEG, TimedHistory,
};
use crate::{
    AsyncOutcome, AutoBonePhase, AutoBoneRecordingProgressSnapshot, AutoBoneStatusSnapshot,
    CommandError, EngineEffect, EngineSink,
};

const RECORD_INTERVAL: Duration = Duration::from_millis(20);
const HISTORY_PRUNE_AGE: Duration = Duration::from_millis(320);
const FRESH_SOURCE_WINDOW: Duration = Duration::from_millis(2000);
const IDLE_READINESS_POLL_INTERVAL: Duration = Duration::from_millis(250);
const RECORDING_STATUS_THROTTLE: Duration = Duration::from_millis(200);
const NEUTRAL_DURATION: Duration = Duration::from_secs(4);
const TOTAL_DURATION: Duration = Duration::from_secs(40);
const EARLY_FINISH_AFTER: Duration = Duration::from_secs(16);
const EARLY_FINISH_FALLBACK_AFTER: Duration = Duration::from_secs(24);
const DROPOUT_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_HMD_TELEPORT_STEP_M: f32 = 0.15;
const EARLY_FINISH_HMD_EXCURSION_M: f32 = 0.16;
const EARLY_FINISH_KNEE_EXCURSION_DEG: f32 = 22.0;
const EARLY_FINISH_TORSO_PITCH_DEG: f32 = 20.0;
const MOTION_WINDOW: usize = 10;
const MIN_NEUTRAL_FRAMES: usize = 8;
const FREEZE_SLOT_THRESHOLD: u32 = 4;
const FREEZE_MIN_LEG_ROT_DEG: f32 = 3.0;

const IDX_HEAD: usize = 0;
const IDX_TORSO_FIRST: usize = 2;
const IDX_TORSO_LAST: usize = 6;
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

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct ActiveRecording {
    job: JobId,
    epoch: ProfileEpoch,
    preserve_user_height: bool,
    started_at: MonoTime,
    paused_at: Option<MonoTime>,
    segment_at: MonoTime,
    next_record_at: MonoTime,
    auto_end_neutral_at: MonoTime,
    manual_end_neutral_at: Option<MonoTime>,
    max_stop_at: MonoTime,
    last_valid_frame_at: MonoTime,
    waiting_for_heartbeat: bool,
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
    motion: MotionCoverage,
    neutral_since: Option<MonoTime>,
    last_snapshot: Option<AutoBoneRecordingProgressSnapshot>,
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
struct MotionCoverage {
    head_range: Option<(f32, f32)>,
    knee_range: [Option<(f32, f32)>; 2],
    torso_pitch_range: Option<(f32, f32)>,
    deep_windows: usize,
}

impl MotionCoverage {
    fn observe(&mut self, frames: &[AutoBoneFrame]) {
        let first = &frames[0];
        let last = &frames[frames.len() - 1];
        if last.pose_time.0.checked_since(first.pose_time.0) > Some(Duration::from_millis(240)) {
            return;
        }

        // Match the solver's 200 ms posture averages and leg/torso axes, not shin twist.
        let mut head = 0.0;
        let mut knees = [0.0; 2];
        let mut torso_pitch = 0.0;
        for frame in frames {
            head += frame.head_position.0[1];
            // Match the optimizer's 5-segment aggregate torso axis (UpperChest..=Hip).
            let mut torso_sum = [0.0_f64; 3];
            for rot in &frame.rotations[IDX_TORSO_FIRST..=IDX_TORSO_LAST] {
                let up = rot.rotate_vector(Vector::Y);
                torso_sum[0] += f64::from(up.0[0]);
                torso_sum[1] += f64::from(up.0[1]);
                torso_sum[2] += f64::from(up.0[2]);
            }
            let torso_norm = (torso_sum[0] * torso_sum[0]
                + torso_sum[1] * torso_sum[1]
                + torso_sum[2] * torso_sum[2])
                .sqrt()
                .max(1e-9);
            torso_pitch += (torso_sum[1] / torso_norm)
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees() as f32;
            for (sum, upper) in knees.iter_mut().zip([IDX_L_UL, IDX_R_UL]) {
                let thigh = frame.rotations[upper].rotate_vector(Vector::Y);
                let shin = frame.rotations[upper + 1].rotate_vector(Vector::Y);
                *sum += thigh.dot(shin).clamp(-1.0, 1.0).acos().to_degrees();
            }
        }
        let update = |range: &mut Option<(f32, f32)>, sum: f32| {
            let value = sum / frames.len() as f32;
            let (lo, hi) = range.get_or_insert((value, value));
            *lo = lo.min(value);
            *hi = hi.max(value);
            value
        };
        let y = update(&mut self.head_range, head);
        let _ = update(&mut self.torso_pitch_range, torso_pitch);
        let angles = [0, 1].map(|i| update(&mut self.knee_range[i], knees[i]));
        if last.sub_phase == AutoBoneRecordingSubPhase::Moving
            && self
                .head_range
                .is_some_and(|(_, hi)| hi - y >= EARLY_FINISH_HMD_EXCURSION_M)
            && angles
                .into_iter()
                .zip(self.knee_range)
                .all(|(angle, range)| {
                    range.is_some_and(|(lo, _)| angle - lo >= EARLY_FINISH_KNEE_EXCURSION_DEG)
                })
        {
            self.deep_windows += 1;
        }
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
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
        let is_fresh = |cap_at: Option<dangofbt_domain::CaptureTime>| -> bool {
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

        let busy_other_calibration = self.calibration.height_in_progress()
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

    pub(super) fn autobone_paused(&self) -> bool {
        matches!(&self.autobone.autobone, AutoBoneWorldState::Recording(rec) if rec.paused_at.is_some())
    }

    pub(super) fn set_autobone_paused(
        &mut self,
        at: MonoTime,
        job: JobId,
        paused: bool,
    ) -> Result<Change, CommandError> {
        let AutoBoneWorldState::Recording(rec) = &mut self.autobone.autobone else {
            return Err(CommandError::Precondition("no AutoBone recording active"));
        };
        if rec.job != job {
            return Err(CommandError::NotFound);
        }
        if rec.paused_at.is_some() == paused {
            return Ok(Change::None);
        }
        if paused {
            rec.paused_at = Some(at);
            rec.neutral_since = None;
        } else if let Some(start) = rec.paused_at.take() {
            rec.resume_segment(start, at);
        }
        rec.refresh_snapshot(at);
        self.bump_calibration_status();
        Ok(Change::Transient)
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
                if rec.paused_at.is_some() {
                    return Err(CommandError::Precondition("AutoBone recording paused"));
                }
                rec.refresh_snapshot(at);
                let can_finish = rec
                    .last_snapshot
                    .as_ref()
                    .is_some_and(|s| s.can_finish_early);
                if !can_finish {
                    return Err(CommandError::Precondition(
                        "AutoBone movement coverage is not ready to finish early",
                    ));
                }
                let t_align = MonoTime::from_elapsed(at.as_duration().saturating_sub(ALIGN_LAG));
                rec.manual_end_neutral_at = Some(t_align);
                rec.refresh_snapshot(at);
                self.bump_calibration_status();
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
                if ready.updated_eye_height.is_some() {
                    self.calibration.height.cancel();
                }
                if changed {
                    self.fallback.invalidate_both();
                    self.apply_user_proportions(solver);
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
        if rec.paused_at.is_some() {
            return;
        }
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
            && pose_time.0 >= rec.segment_at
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
        if let Some((pose_time, rot)) = calibrated_rotation
            && pose_time.0 >= rec.segment_at
        {
            if let Some((prev_t, prev_rot)) = rec.rot_history[ab_idx].samples.back().copied()
                && pose_time
                    .0
                    .checked_since(prev_t.0)
                    .is_some_and(|span| span > MAX_BRACKET_SPAN)
                && rot.angle_between(prev_rot).to_degrees() > STATIONARY_MAX_ANGLE_DEG
            {
                rec.discard_hold(ab_idx, prev_t, pose_time);
                rec.refresh_snapshot(at);
            }
            rec.rot_history[ab_idx].push(pose_time, rot, prune_before);
        }
        if let Some((pose_time, accel_sq)) = raw_accel_sq
            && pose_time.0 >= rec.segment_at
        {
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
        for (idx, lock) in rec.bone_locks.iter().enumerate() {
            let Some((key, bound)) = *lock else { continue };
            if !channel.map_or_else(|| session_keys.contains(&key), |ch| ch == bound) {
                continue;
            }
            rec.rot_history[idx].clear();
            rec.accel_history[idx].clear();
            if rec.required_mask & (1 << idx) == 0 {
                continue;
            }
            rec.neutral_since = None;
            if idx == IDX_HEAD {
                rec.head_pos_history.clear();
                rec.last_raw_head_pos = None;
            } else if self.inputs.get(&key).is_some_and(|input| {
                input.origin == TransportOrigin::HidV3
                    && input.status() == TrackerStatus::Active(ActiveStatus::Ok)
            }) {
                rec.waiting_for_heartbeat = true;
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

        if rec.paused_at.is_some() || at < rec.next_record_at {
            return;
        }
        while rec.next_record_at <= at {
            rec.next_record_at =
                MonoTime::from_elapsed(rec.next_record_at.as_duration() + RECORD_INTERVAL);
        }

        let Some(t_align_dur) = at.as_duration().checked_sub(ALIGN_LAG) else {
            return;
        };
        if t_align_dur < rec.segment_at.as_duration() {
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
            let Some((key, _)) = rec.bone_locks[ab_idx] else {
                continue;
            };
            if !self
                .trackers
                .get(key)
                .is_some_and(|row| row.status == TrackerStatus::Active(ActiveStatus::Ok))
            {
                continue;
            }
            if ab_idx == IDX_HEAD {
                if let Some((r0, r1, alpha)) = hist.bracket(t_align) {
                    raw_rots[ab_idx] = Some(r0.slerp(r1, alpha));
                    fresh_mask |= 1 << ab_idx;
                }
            } else if let Some(rot) = hist.sample_body_rotation(t_align, true) {
                raw_rots[ab_idx] = Some(rot);
                fresh_mask |= 1 << ab_idx;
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
        let head_position = raw_head_pos + world_offset;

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
        rec.waiting_for_heartbeat = false;

        let pre_impute_foot_rotations = [raw_rots[IDX_L_FOOT], raw_rots[IDX_R_FOOT]];
        let accel_at = |idx: usize| -> Option<f32> {
            rec.accel_history[idx]
                .bracket(t_align)
                .map(|(a, b, alpha)| a + (b - a) * alpha)
        };
        let shin_accel_sq = [accel_at(IDX_L_LL), accel_at(IDX_R_LL)];
        let foot_accel_sq = [accel_at(IDX_L_FOOT), accel_at(IDX_R_FOOT)];
        let rotations = impute_autobone_frame(&raw_rots, solver_options);

        // Returning to the initial stance is independent of the user's configured bone lengths.
        let neutral = rec.frames.first().is_some_and(|start| {
            start.sub_phase == AutoBoneRecordingSubPhase::StartNeutral
                && start.head_position.distance(head_position) <= 0.05
                && [IDX_L_UL, IDX_L_LL, IDX_R_UL, IDX_R_LL]
                    .into_iter()
                    .all(|idx| {
                        start.rotations[idx].angle_between(rotations[idx]) <= 8.0_f32.to_radians()
                    })
        });
        if neutral
            && rec.frames.last().is_some_and(|last| {
                t_align
                    .0
                    .checked_since(last.pose_time.0)
                    .is_some_and(|dt| dt <= MAX_BRACKET_SPAN)
            })
        {
            rec.neutral_since.get_or_insert(t_align.0);
        } else {
            rec.neutral_since = None;
        }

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
        if rec.frames.len().is_multiple_of(MOTION_WINDOW) {
            rec.motion
                .observe(&rec.frames[rec.frames.len() - MOTION_WINDOW..]);
        }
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

        // A sequence gap clears the IMU history. Wait for the next resting heartbeat
        // without emitting any frames across the gap or extending the HMD timeout.
        let waiting_for_heartbeat = |rec: &ActiveRecording| {
            let recent = |time: PoseTime| {
                at.checked_since(time.0)
                    .is_some_and(|age| age <= MAX_BRACKET_SPAN)
            };
            rec.waiting_for_heartbeat
                && rec
                    .head_pos_history
                    .latest()
                    .is_some_and(|(t, _)| recent(t))
                && rec.rot_history[IDX_HEAD]
                    .latest()
                    .is_some_and(|(t, _)| recent(t))
        };

        let action = match &mut self.autobone.autobone {
            AutoBoneWorldState::Recording(rec) if rec.paused_at.is_none() => {
                if let Some(elapsed) = at.checked_since(rec.last_valid_frame_at)
                    && elapsed >= DROPOUT_TIMEOUT
                    && at.checked_since(rec.segment_at) >= Some(DROPOUT_TIMEOUT + ALIGN_LAG)
                    && (elapsed >= MAX_STATIONARY_HOLD + ALIGN_LAG || !waiting_for_heartbeat(rec))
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

        let max_stop_at = MonoTime::from_elapsed(at.as_duration() + TOTAL_DURATION);
        let auto_end_neutral_at =
            MonoTime::from_elapsed(max_stop_at.as_duration() - NEUTRAL_DURATION);

        let mut rec = ActiveRecording {
            job,
            epoch,
            preserve_user_height,
            started_at: at,
            paused_at: None,
            segment_at: at,
            next_record_at: at,
            auto_end_neutral_at,
            manual_end_neutral_at: None,
            max_stop_at,
            last_valid_frame_at: at,
            waiting_for_heartbeat: false,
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
            frames: Vec::with_capacity(
                (TOTAL_DURATION.as_millis() / RECORD_INTERVAL.as_millis()) as usize,
            ),
            stutter_count: 0,
            dropped_unsynced_slots: 0,
            prev_emitted_raw_head: None,
            prev_emitted_legs: None,
            freeze_streak: 0,
            motion: MotionCoverage::default(),
            neutral_since: None,
            last_snapshot: None,
        };
        rec.refresh_snapshot(at);
        Ok(rec)
    }
}

impl ActiveRecording {
    fn resume_segment(&mut self, paused_at: MonoTime, at: MonoTime) {
        // The first new aligned pose needs a fresh bracket. Don't count that lag twice.
        let frozen = self.aligned_time(paused_at);
        let gap = at.checked_since(frozen).unwrap_or_default();
        let shift = |t: MonoTime| MonoTime::from_elapsed(t.as_duration() + gap);
        self.started_at = shift(self.started_at);
        self.auto_end_neutral_at = shift(self.auto_end_neutral_at);
        self.manual_end_neutral_at = self.manual_end_neutral_at.map(shift);
        self.max_stop_at = shift(self.max_stop_at);
        self.segment_at = at;
        self.next_record_at = at;
        self.last_valid_frame_at = at;
        self.last_status_bump_at = at;
        self.waiting_for_heartbeat = false;
        self.head_pos_history.clear();
        for history in &mut self.rot_history {
            history.clear();
        }
        for history in &mut self.accel_history {
            history.clear();
        }
        self.last_raw_head_pos = None;
        self.prev_emitted_raw_head = None;
        self.prev_emitted_legs = None;
        self.freeze_streak = 0;
    }

    fn aligned_time(&self, at: MonoTime) -> MonoTime {
        MonoTime::from_elapsed(at.as_duration().saturating_sub(ALIGN_LAG)).max(self.segment_at)
    }

    fn discard_hold(&mut self, idx: usize, before: PoseTime, after: PoseTime) {
        let start = self.frames.partition_point(|f| f.pose_time <= before);
        let end = self.frames.partition_point(|f| f.pose_time < after);
        if start == end {
            return;
        }
        if matches!(idx, IDX_L_FOOT | IDX_R_FOOT) {
            let side = usize::from(idx == IDX_R_FOOT);
            for frame in &mut self.frames[start..end] {
                frame.fresh_sensor_mask &= !(1 << idx);
                frame.pre_impute_foot_rotations[side] = None;
                frame.foot_accel_sq[side] = None;
                frame.rotations[idx] = frame.rotations[idx - 1];
            }
            return;
        }

        self.frames.drain(start..end);
        self.dropped_unsynced_slots += (end - start) as u32;
        self.motion = MotionCoverage::default();
        for window in self.frames.as_chunks::<MOTION_WINDOW>().0 {
            self.motion.observe(window);
        }
        self.neutral_since = None;
        self.prev_emitted_raw_head = None;
        self.prev_emitted_legs = None;
        self.freeze_streak = 0;
    }

    fn moving_started_at(&self) -> MonoTime {
        MonoTime::from_elapsed(self.started_at.as_duration() + NEUTRAL_DURATION)
    }

    fn end_neutral_started_at(&self) -> MonoTime {
        self.manual_end_neutral_at
            .unwrap_or(self.auto_end_neutral_at)
    }

    fn target_stop_at(&self) -> MonoTime {
        MonoTime::from_elapsed(self.end_neutral_started_at().as_duration() + NEUTRAL_DURATION)
            .min(self.max_stop_at)
    }

    fn drain_stop_at(&self) -> MonoTime {
        MonoTime::from_elapsed(self.target_stop_at().as_duration() + ALIGN_LAG)
    }

    fn refresh_snapshot(&mut self, at: MonoTime) {
        let total_dur = self
            .target_stop_at()
            .checked_since(self.started_at)
            .unwrap_or(TOTAL_DURATION);
        let t_align = self.aligned_time(at);
        let elapsed_dur = t_align.checked_since(self.started_at).unwrap_or_default();
        let total_secs = total_dur.as_secs_f32().max(0.1);
        let elapsed_secs = elapsed_dur.as_secs_f32().min(total_secs);
        let progress_ratio = (elapsed_secs / total_secs).clamp(0.0, 1.0);
        let sub_phase = if t_align < self.moving_started_at() {
            AutoBoneRecordingSubPhase::StartNeutral
        } else if t_align < self.end_neutral_started_at() {
            AutoBoneRecordingSubPhase::Moving
        } else {
            AutoBoneRecordingSubPhase::EndNeutral
        };
        let excursion = |range: Option<(f32, f32)>| range.map_or(0.0, |(lo, hi)| hi - lo);
        let hmd_excursion_m = excursion(self.motion.head_range);
        let [left, right] = self.motion.knee_range.map(excursion);
        let knee_excursion_deg = left.min(right);
        let torso_pitch_excursion_deg = excursion(self.motion.torso_pitch_range);
        let coverage_time_ready = (elapsed_dur >= EARLY_FINISH_AFTER
            && torso_pitch_excursion_deg >= EARLY_FINISH_TORSO_PITCH_DEG)
            || elapsed_dur >= EARLY_FINISH_FALLBACK_AFTER;
        let can_finish_early = sub_phase == AutoBoneRecordingSubPhase::Moving
            && coverage_time_ready
            && self.motion.deep_windows >= 2
            && self
                .frames
                .get(MIN_NEUTRAL_FRAMES - 1)
                .is_some_and(|frame| frame.sub_phase == AutoBoneRecordingSubPhase::StartNeutral)
            && self.neutral_since.is_some_and(|since| {
                self.frames.last().is_some_and(|frame| {
                    frame.pose_time.0.checked_since(since) >= Some(Duration::from_millis(300))
                        && t_align
                            .checked_since(frame.pose_time.0)
                            .is_some_and(|dt| dt <= MAX_BRACKET_SPAN)
                })
            });
        self.last_snapshot = Some(AutoBoneRecordingProgressSnapshot {
            sub_phase,
            elapsed_secs,
            total_secs,
            progress_ratio,
            hmd_excursion_m,
            knee_excursion_deg,
            torso_pitch_excursion_deg,
            can_finish_early,
            usable_frames: self.frames.len(),
            preserve_user_height: self.preserve_user_height,
        });
    }
}
