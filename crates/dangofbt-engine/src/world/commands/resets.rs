use dangofbt_domain::{
    BONE_COUNT, Bone, CalibrationTarget, CommandError, MonoTime, ResetKind, Rotation,
    TrackerIdentity, TrackerKey,
};
use dangofbt_solver::{
    AutoBoneFailure, HeightCalibrationStatus, ResetAvailability, ResetLifecycle, ResetTracker,
    SkeletonSolver, StepIssue, StepMotion, StepMountingAlgorithm, StepMountingStatus,
    TrackerCalibration, has_yaw, tracker_yaw,
};
use dangofbt_state::{JointAxesConfig, MountingMethod, hand_side_for_bone};

use super::Change;
use crate::EngineSink;
use crate::world::tracker_input::orientation_to_deg;
use crate::world::{World, is_output_transport, tracker_key_id};

pub(super) fn height_running(status: HeightCalibrationStatus) -> bool {
    use HeightCalibrationStatus::*;
    matches!(
        status,
        RecordingFloor
            | WaitingForControllerPitch
            | WaitingForRise
            | WaitingForForwardLook
            | RecordingHeight
    )
}

impl World {
    pub(super) fn cmd_reset(
        &mut self,
        at: MonoTime,
        kind: &ResetKind,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if matches!(kind, ResetKind::MountingStep) {
            if self.calibration.height_in_progress() || self.autobone_busy() {
                return Err(CommandError::Busy);
            }
            self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
        }
        let change = self.reset(at, kind, solver, sink)?;
        if matches!(
            kind,
            ResetKind::Full
                | ResetKind::Yaw
                | ResetKind::MountingPose { .. }
                | ResetKind::ClearMounting
        ) {
            self.invalidate_autobone(AutoBoneFailure::InterruptedByReset, true, sink);
        }
        Ok(change)
    }

    pub(super) fn cmd_set_calibration_paused(
        &mut self,
        at: MonoTime,
        target: CalibrationTarget,
        paused: bool,
    ) -> Result<Change, CommandError> {
        match target {
            CalibrationTarget::Guided(attempt)
                if self.calibration.resets.lifecycle() == ResetLifecycle::Running
                    && self.calibration.resets.step_mounting.measuring()
                    && self.calibration.step_attempt_id == attempt =>
            {
                if self.calibration.resets.step_mounting.paused() == paused {
                    return Ok(Change::None);
                }
                if paused {
                    self.calibration.resets.step_mounting.pause_motion();
                } else {
                    self.check_step_attempt(at, attempt)?;
                    self.resume_step_inputs(at);
                }
            }
            CalibrationTarget::Height
                if self.calibration.height_in_progress()
                    && height_running(self.calibration.height.status()) =>
            {
                if self.calibration.height.paused() == paused {
                    return Ok(Change::None);
                }
                self.calibration.height.set_paused(at, paused);
            }
            CalibrationTarget::AutoBone(job) => return self.set_autobone_paused(at, job, paused),
            _ => return Err(CommandError::Precondition("measurement changed")),
        }
        self.bump_calibration_status();
        Ok(Change::Transient)
    }

    pub(super) fn cmd_set_pause_tracking(
        &mut self,
        paused: bool,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.paused == paused {
            return Ok(Change::None);
        }
        if paused {
            self.telemetry.paused_routing_bones = self.routing_bones();
        }
        self.paused = paused;
        solver.set_paused(paused);
        if paused {
            self.fallback.clear_pending_windows();
            self.glove.cancel();
            self.invalidate_autobone(AutoBoneFailure::InterruptedByPause, true, sink);
        } else {
            self.heading.on_resume_from_bypass();
            self.last_heading_slot_at = None;
            self.topology_dirty = true;
            solver.reset_filters();
            for bone in Bone::ALL {
                if !matches!(bone, Bone::Head | Bone::Neck) {
                    self.sync_bone(Some(bone), solver);
                }
            }
        }
        Ok(Change::Transient)
    }

    pub(super) fn cmd_cancel_step_mounting(&mut self) -> Result<Change, CommandError> {
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running {
            return Ok(Change::None);
        }
        self.calibration.resets.cancel();
        Ok(Change::Transient)
    }

    fn check_step_attempt(&self, at: MonoTime, attempt: u64) -> Result<(), CommandError> {
        if attempt != self.calibration.step_attempt_id
            || self.calibration.step_epoch != Some(self.profiles.epoch)
        {
            return Err(CommandError::Precondition("step result changed"));
        }
        if !self.step_head_ready(at) {
            return Err(CommandError::Precondition(
                "positional head tracker required",
            ));
        }
        let assigned = |bone| self.trackers.assigned_to(bone).map(tracker_key_id);
        if self
            .calibration
            .step_kept
            .iter()
            .any(|&(bone, id, ..)| assigned(bone) != Some(id))
            || Bone::ALL.into_iter().any(|bone| {
                self.calibration
                    .resets
                    .step_mounting
                    .selected_tracker(bone)
                    .is_some_and(|id| assigned(bone) != Some(id))
            })
        {
            return Err(CommandError::Precondition("step assignments changed"));
        }
        Ok(())
    }

    pub(super) fn cmd_repeat_step_motion(
        &mut self,
        at: MonoTime,
        attempt: u64,
        motion: StepMotion,
        retry: u8,
    ) -> Result<Change, CommandError> {
        self.check_step_attempt(at, attempt)?;
        if !self.step_mounting_available(at) {
            return Err(CommandError::Precondition("full reset required"));
        }
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running
            || !self
                .calibration
                .resets
                .step_mounting
                .repeat_motion(at, motion, retry)
        {
            return Err(CommandError::Precondition("step motion changed"));
        }
        self.calibration
            .step_recorder
            .push(crate::StepEvent::Repeat(at));
        self.update_step_recording(at);
        self.bump_calibration_status();
        Ok(Change::Transient)
    }

    pub(super) fn cmd_retry_unapplied_step(
        &mut self,
        at: MonoTime,
        attempt: u64,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_step_attempt(at, attempt)?;
        if self.calibration.height_in_progress() || self.autobone_busy() {
            return Err(CommandError::Busy);
        }
        let resets = &self.calibration.resets;
        let step = &resets.step_mounting;
        let progress = step.progress();
        if resets.lifecycle() != ResetLifecycle::Done
            || step.status() != StepMountingStatus::Partial
            || progress.algorithm != StepMountingAlgorithm::Enhanced
            || resets.options.step_mounting_algorithm != StepMountingAlgorithm::Enhanced
            || self.calibration.step_sides.is_some()
            || progress.reversed.contains(&true)
        {
            return Err(CommandError::Precondition("step result changed"));
        }
        let mut targets = [None; BONE_COUNT];
        let mut kept = Vec::new();
        for bone in Bone::ALL {
            let i = bone.index();
            let Some(issue) = progress.bones[i] else {
                continue;
            };
            let id = step
                .selected_tracker(bone)
                .ok_or(CommandError::Precondition("step assignments changed"))?;
            if matches!(issue, StepIssue::Applied | StepIssue::AppliedEstimate) {
                kept.push((bone, id, issue, step.applied_yaw_deg()[i]));
            } else {
                targets[i] = Some(id);
            }
        }
        let count = targets.iter().flatten().count();
        if count > 0 && self.step_mounting_available(at) {
            self.settle_yaw_smoothing(solver);
        }
        self.prepare_resets_for(at, Some(&ResetKind::MountingStep), Some(&targets));
        if count == 0
            || self
                .calibration
                .reset_scratch
                .iter()
                .filter(|t| t.position.is_none())
                .count()
                != count
        {
            return Err(CommandError::Precondition("no active trackers"));
        }
        self.apply_prepared_reset(at, &ResetKind::MountingStep)?;
        self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
        self.glove.cancel();
        if self.calibration.step_kept.is_empty() {
            self.calibration.step_kept = kept;
        } else {
            self.calibration.step_kept.extend(kept);
        }
        self.begin_step_inputs(at);
        Ok(Change::Transient)
    }

    pub(super) fn cmd_start_height_calibration(
        &mut self,
        at: MonoTime,
        job: crate::world::HeightJob,
        solver: &SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.calibration.height_in_progress()
            || self.calibration.resets.lifecycle() == ResetLifecycle::Running
            || self.autobone_busy()
        {
            return Err(CommandError::Busy);
        }
        self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
        let floor = solver
            .floor_level_calibrated()
            .then(|| solver.floor_level());
        self.calibration.height.start(at, floor);
        self.calibration.height_job = job;
        Ok(Change::Transient)
    }

    pub(super) fn cmd_cancel_height_calibration(&mut self) -> Result<Change, CommandError> {
        if !self.calibration.height_in_progress() {
            return Ok(Change::None);
        }
        self.calibration.height.cancel();
        self.calibration.height_job = crate::world::HeightJob::Idle;
        Ok(Change::Transient)
    }

    fn reset(
        &mut self,
        at: MonoTime,
        kind: &ResetKind,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.calibration.height_in_progress() {
            return Err(CommandError::Busy);
        }
        if matches!(kind, ResetKind::ClearMounting) {
            self.calibration.step_sides = None;
            self.calibration.step_epoch = None;
            self.glove.cancel();
            self.calibration.resets.apply(at, kind, &mut []);
            return Ok(self.clear_mounting(solver));
        }
        if matches!(kind, ResetKind::MountingStep) {
            if !self.step_has_trackers(at) {
                return Err(CommandError::Precondition("no active trackers"));
            }
            if !self.step_has_positional_head(at) {
                return Err(CommandError::Precondition(
                    "positional head tracker required",
                ));
            }
            if !self.step_mounting_available(at) {
                return Err(CommandError::Precondition("full reset required"));
            }
            self.settle_yaw_smoothing(solver);
        }
        self.prepare_resets_for(at, Some(kind), None);
        let head_reset_orientation = self
            .calibration
            .reset_scratch
            .iter()
            .zip(&self.calibration.reset_keys)
            .find(|(t, _)| t.bone == Some(Bone::Head) && t.position.is_some())
            .map(|(t, key)| {
                let native_hmd = self
                    .inputs
                    .get(key)
                    .is_some_and(|input| input.intended_role == Some(Bone::Head));
                if native_hmd {
                    t.raw.attitude().into_space()
                } else {
                    t.calibration.calibrated(t.raw, 0.0)
                }
            });
        let thighs_upright = matches!(kind, ResetKind::Full) && {
            let mut calibrated_thighs = 0u8;
            let mut all_upright = true;
            for (t, &key) in self
                .calibration
                .reset_scratch
                .iter()
                .zip(&self.calibration.reset_keys)
            {
                if matches!(t.bone, Some(Bone::LeftUpperLeg | Bone::RightUpperLeg))
                    && self
                        .trackers
                        .calibration(key)
                        .is_some_and(|cal| !cal.needs_full_reset)
                {
                    calibrated_thighs += 1;
                    let up_y = t
                        .calibration
                        .calibrated(t.raw, 0.0)
                        .rotate_vector(dangofbt_domain::Vector::Y)
                        .0[1];
                    if up_y < 0.85 {
                        all_upright = false;
                    }
                }
            }
            calibrated_thighs > 0 && all_upright
        };
        self.apply_prepared_reset(at, kind)?;
        self.glove.cancel();
        if matches!(kind, ResetKind::MountingStep) {
            self.calibration.step_kept.clear();
            self.begin_step_inputs(at);
            return Ok(Change::Transient);
        }
        self.calibration.step_epoch = None;
        solver.reset_filters();
        let saved = self.commit_resets(at, Some(kind), solver);
        solver.apply_supine_foot_reset(&self.calibration.resets);
        if matches!(kind, ResetKind::Full) {
            let last_tick = self.heading.last_step_at();
            self.heading.on_full_reset();
            // With extra HID lag the aligned slot alone cannot pace the next tick.
            if let Some(tick) = last_tick
                && Some(tick) != self.last_heading_slot_at
            {
                self.heading.hold_slot(tick);
            }
            self.calibration.last_full_reset = Some(at);
            if let Some(head_rot) = head_reset_orientation
                && solver.reset_floor_level_if_standing_with_posture(Some(head_rot), thighs_upright)
            {
                self.handoff_record_floor_level(solver);
            }
        }
        match kind {
            ResetKind::Full => {
                self.record_reset_feedback(at, dangofbt_state::ResetFeedbackKind::Full, sink)
            }
            ResetKind::Yaw => {
                self.record_reset_feedback(at, dangofbt_state::ResetFeedbackKind::Yaw, sink)
            }
            ResetKind::MountingPose { .. } => {
                self.record_reset_feedback(at, dangofbt_state::ResetFeedbackKind::Mounting, sink);
            }
            ResetKind::MountingStep | ResetKind::ClearMounting => {}
        }
        Ok(if saved {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn apply_prepared_reset(&mut self, at: MonoTime, kind: &ResetKind) -> Result<(), CommandError> {
        if matches!(kind, ResetKind::MountingStep)
            && self
                .calibration
                .resets
                .availability(at, kind, &self.calibration.reset_scratch)
                == ResetAvailability::Available
            && !self.step_mounting_available(at)
        {
            return Err(CommandError::Precondition("full reset required"));
        }
        match self
            .calibration
            .resets
            .apply(at, kind, &mut self.calibration.reset_scratch)
        {
            ResetAvailability::Available => Ok(()),
            ResetAvailability::NoTrackers => Err(CommandError::Precondition("no active trackers")),
            ResetAvailability::NeedsFullReset => {
                Err(CommandError::Precondition("full reset required"))
            }
            ResetAvailability::NeedsPositionalHead => Err(CommandError::Precondition(
                "positional head tracker required",
            )),
        }
    }

    fn clear_mounting(&mut self, solver: &mut SkeletonSolver) -> Change {
        solver.clear_supine_foot_reset();
        self.calibration.reset_keys.clear();
        self.calibration.reset_keys.extend(
            self.trackers
                .iter()
                .filter(|row| !row.mounting_fixed)
                .map(|row| row.key),
        );
        let mut saved = false;
        for index in 0..self.calibration.reset_keys.len() {
            let key = self.calibration.reset_keys[index];
            let Some(row) = self.trackers.get(key) else {
                continue;
            };
            let bone = row.assigned_bone;
            let identity = row.identity.clone();
            if let Some(input) = self.inputs.get_mut(&key) {
                input.calibration.heading_alignment = input.manual_mounting.into_space();
                input.yaw_smoothing = None;
            }
            self.invalidate_continuous_calibration_mounting(key, true);
            self.publish_reset_pose(key, bone);
            self.trackers
                .clear_mounting_reset(key)
                .expect("clear mounting target remained registered");
            if let TrackerIdentity::Persistent(id) = &identity
                && let Some(config) = self.profiles.devices.trackers.get_mut(&id.to_string())
                && (config.mounting_reset_orientation.is_some()
                    || config.full_reset_attitude.is_some()
                    || config.heading_correction.is_some()
                    || !config.joint_axes.is_empty())
            {
                config.mounting_reset_orientation = None;
                config.full_reset_attitude = None;
                config.heading_correction = None;
                config.joint_axes = JointAxesConfig::default();
                saved = true;
            }
            self.sync_bone(bone, solver);
        }
        solver.reset_filters();
        self.fallback.invalidate_both();
        self.handoff_clear_automatic_mounting();
        if saved {
            Change::Persistent
        } else {
            Change::Transient
        }
    }

    pub(super) fn prepare_resets(&mut self) {
        self.prepare_resets_for(self.last_engine_at, None, None);
    }

    fn prepare_resets_for(
        &mut self,
        at: MonoTime,
        request: Option<&ResetKind>,
        targets: Option<&[Option<u64>; BONE_COUNT]>,
    ) {
        let kind = request.unwrap_or(&ResetKind::MountingStep);
        self.calibration.reset_keys.clear();
        self.calibration.reset_scratch.clear();
        for row in self.trackers.iter() {
            let Some(input) = self.inputs.get(&row.key) else {
                continue;
            };
            let Some((_, mut raw)) = input.raw else {
                continue;
            };
            let Some(bone) = row.assigned_bone else {
                continue;
            };
            if row.status.active().is_none() || row.fallback_active {
                continue;
            }
            let is_hmd = bone == Bone::Head && input.position.is_some();
            let mut step_id = Some(tracker_key_id(row.key));
            if let Some(targets) = targets
                && !is_hmd
                && targets[bone.index()] != step_id
            {
                continue;
            }
            if row.mounting_fixed
                && !is_hmd
                && matches!(
                    kind,
                    ResetKind::MountingPose { .. } | ResetKind::MountingStep
                )
            {
                continue;
            }
            if matches!(kind, ResetKind::Full | ResetKind::MountingStep) {
                use super::super::step_mounting;
                if input.position.is_some() && !step_mounting::fresh_position(input, at) {
                    continue;
                }
                if matches!(kind, ResetKind::Full) {
                    if row.status == super::super::OK && step_mounting::fresh_rotation(input, at) {
                        raw = step_mounting::neutral_raw(input, at).unwrap_or(raw);
                    } else if !step_mounting::full_reset_stationary_hid_rotation(
                        row,
                        input,
                        bone,
                        at,
                        self.calibration.resets.options.step_mounting_algorithm,
                    ) {
                        if row.status != super::super::OK
                            || !step_mounting::held_hid_rotation(input, bone, at)
                        {
                            continue;
                        }
                        step_id = None;
                    }
                } else if !self.step_rotation_available(row, input, at, request) {
                    continue;
                }
            }
            self.calibration.reset_keys.push(row.key);
            self.calibration.reset_scratch.push(ResetTracker {
                tracker_id: step_id,
                bone: row.assigned_bone,
                raw,
                position: input.position.map(|(_, position)| position),
                status: row.status,
                calibration: input.calibration,
                manual_mounting: input.manual_mounting.into_space(),
                is_hmd,
                yaw_smoothing: input.yaw_smoothing,
                mounting_applied: false,
            });
        }
    }

    pub(super) fn commit_resets(
        &mut self,
        at: MonoTime,
        kind: Option<&ResetKind>,
        solver: &mut SkeletonSolver,
    ) -> bool {
        let mut saved = false;
        let mut any_mounting_applied = false;
        let mut modified_mounting_bones = 0u64;
        let mut full_reset_physical_keys: Vec<dangofbt_domain::TrackerKey> = Vec::new();
        let mut had_positional_head_in_reset = false;
        let applying = self.continuous_calibration_applying();
        for index in 0..self.calibration.reset_keys.len() {
            let key = self.calibration.reset_keys[index];
            let reset = self.calibration.reset_scratch[index];
            if kind.is_none() && !reset.mounting_applied {
                continue;
            }
            if reset.is_hmd
                && matches!(kind, Some(ResetKind::MountingPose { .. }))
                && self.trackers.get(key).is_some_and(|row| row.mounting_fixed)
            {
                continue;
            }
            if reset.bone == Some(Bone::Head) && reset.position.is_some() {
                had_positional_head_in_reset = true;
            }
            let mut drift_update = None;
            let (mounting_invalidated, drift_only, is_physical_imu) = {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("reset target remained registered");
                let is_physical = !is_output_transport(input.origin);
                if matches!(kind, Some(ResetKind::Full | ResetKind::Yaw))
                    && is_physical
                    && !input.is_reliable_reference
                {
                    let before_raw = input.calibration.calibrated(reset.raw, 0.0);
                    let after_raw = reset.calibration.calibrated(reset.raw, 0.0);
                    if has_yaw(before_raw) && has_yaw(after_raw) {
                        let delta =
                            tracker_yaw(before_raw).shortest_delta_to(tracker_yaw(after_raw));
                        let delta_deg = delta.radians().abs().to_degrees();
                        if let Some(drift) = self.telemetry.drift_estimators.get_mut(&key)
                            && drift.record(at, delta_deg)
                        {
                            drift_update =
                                Some((drift.rate_deg_per_min(), drift.stability_deg_per_min()));
                        }
                    }
                }
                let mounting_changed =
                    input.calibration.heading_alignment != reset.calibration.heading_alignment;
                let mounting_invalidated = reset.mounting_applied || mounting_changed;
                let drift_only = matches!(kind, Some(ResetKind::Full | ResetKind::Yaw));
                input.calibration = reset.calibration;
                input.yaw_smoothing = reset.yaw_smoothing;
                (mounting_invalidated, drift_only, is_physical)
            };
            any_mounting_applied |= reset.mounting_applied;
            if mounting_invalidated
                && is_physical_imu
                && let Some(bone) = reset.bone
            {
                modified_mounting_bones |= 1u64 << bone.index();
            }
            let full_imu = matches!(kind, Some(ResetKind::Full)) && is_physical_imu;
            if full_imu {
                full_reset_physical_keys.push(key);
            }
            // A full reset changes the case axes even if the solved pose stays at rest.
            if (drift_update.is_some() || full_imu)
                && let Some(telemetry) = self.trackers.telemetry_mut(key)
            {
                if let Some((rate, stability)) = drift_update {
                    *telemetry.drift_rate_deg_per_min = rate;
                    *telemetry.drift_stability_deg_per_min = stability;
                }
                *telemetry.row_revision = self.revisions.advance_telemetry();
            }
            if mounting_invalidated {
                self.invalidate_continuous_calibration_mounting(key, !reset.mounting_applied);
            } else if drift_only {
                self.invalidate_continuous_calibration_drift(key);
            } else if let Some(input) = self.inputs.get_mut(&key) {
                input.recalibrate(applying);
            }
            self.publish_reset_pose(key, reset.bone);
            if matches!(kind, Some(ResetKind::Full)) {
                let adopted_pending = self.inputs.get_mut(&key).and_then(|input| {
                    input.shutdown_announced = false;
                    input.silent_timeout_wake = false;
                    input
                        .pending_unannounced_nonce
                        .take()
                        .map(|(nonce, _)| nonce)
                });
                self.trackers
                    .complete_full_reset(key)
                    .expect("reset target remained registered");
                if let Some(nonce) = adopted_pending {
                    self.handoff_adopt_wom_boot_nonce(key, nonce);
                }
            } else if matches!(kind, Some(ResetKind::ClearMounting)) {
                self.trackers
                    .clear_mounting_reset(key)
                    .expect("reset target remained registered");
            } else if reset.mounting_applied {
                let method = if kind.is_none() {
                    MountingMethod::Step
                } else {
                    MountingMethod::Pose
                };
                self.trackers
                    .complete_mounting_reset(key, method)
                    .expect("reset target remained registered");
            }
            let clear_mounting = matches!(kind, Some(ResetKind::ClearMounting));
            let final_heading = reset
                .yaw_smoothing
                .map_or(reset.calibration.heading_correction, |s| s.to);
            if clear_mounting {
                self.handoff_clear_tracker(key);
            } else if matches!(kind, Some(ResetKind::Full | ResetKind::Yaw))
                || reset.mounting_applied
            {
                self.handoff_record_tracker(key, Some(final_heading));
            }
            let save_enabled = self.profiles.settings.save_mounting_reset();
            let save_mounting = save_enabled
                && reset.mounting_applied
                && matches!(kind, None | Some(ResetKind::MountingPose { .. }));
            let save_full = save_enabled && matches!(kind, Some(ResetKind::Full));
            let save_yaw = save_enabled && matches!(kind, Some(ResetKind::Yaw));
            if (clear_mounting || save_mounting || save_full || save_yaw)
                && let Some(row) = self.trackers.get(key)
                && let TrackerIdentity::Persistent(id) = &row.identity
            {
                let config = if save_mounting || save_full || save_yaw {
                    Some(
                        self.profiles
                            .devices
                            .trackers
                            .entry(id.to_string())
                            .or_default(),
                    )
                } else {
                    self.profiles.devices.trackers.get_mut(&id.to_string())
                };
                if let Some(config) = config {
                    if clear_mounting || save_mounting {
                        let orientation =
                            save_mounting.then(|| reset.calibration.heading_alignment.xyzw());
                        if config.mounting_reset_orientation != orientation {
                            config.mounting_reset_orientation = orientation;
                            saved = true;
                        }
                        if !config.joint_axes.is_empty() {
                            config.joint_axes = JointAxesConfig::default();
                            saved = true;
                        }
                    }
                    if clear_mounting {
                        if config.full_reset_attitude.is_some() {
                            config.full_reset_attitude = None;
                            saved = true;
                        }
                        if config.heading_correction.is_some() {
                            config.heading_correction = None;
                            saved = true;
                        }
                    } else if save_full {
                        let attitude = Some(reset.calibration.attitude_alignment.xyzw());
                        let heading = Some(final_heading.xyzw());
                        if config.full_reset_attitude != attitude {
                            config.full_reset_attitude = attitude;
                            saved = true;
                        }
                        if config.heading_correction != heading {
                            config.heading_correction = heading;
                            saved = true;
                        }
                    } else if save_yaw {
                        let heading = Some(final_heading.xyzw());
                        if config.heading_correction != heading {
                            config.heading_correction = heading;
                            saved = true;
                        }
                    }
                }
            }
            self.sync_bone(reset.bone, solver);
        }
        if matches!(kind, Some(ResetKind::Full)) {
            let chain_keys = self.fallback_imu_chain_keys();
            self.fallback.sync_hand_keys(chain_keys);
            let participated = std::array::from_fn(|side| {
                had_positional_head_in_reset
                    && chain_keys[side].iter().all(|slot| {
                        slot.is_some_and(|key| {
                            full_reset_physical_keys.contains(&key)
                                && self.trackers.get(key).is_some_and(|row| {
                                    !row.fallback_active
                                        && row.status
                                            == dangofbt_domain::TrackerStatus::Active(
                                                dangofbt_domain::ActiveStatus::Ok,
                                            )
                                })
                        })
                    })
            });
            self.fallback
                .on_full_reset_committed(at, participated, self.paused);
        } else if modified_mounting_bones != 0 {
            self.invalidate_fallback_from_mounting(modified_mounting_bones);
        }
        if any_mounting_applied {
            solver.reset_filters();
            solver.clear_supine_foot_reset();
            let mut cals: [Option<TrackerCalibration>; BONE_COUNT] = [None; BONE_COUNT];
            let mut keys_by_bone: [Option<dangofbt_domain::TrackerKey>; BONE_COUNT] =
                [None; BONE_COUNT];
            for row in self.trackers.iter() {
                if let Some(bone) = row.assigned_bone
                    && !row.mounting_fixed
                    && row.status.active().is_some()
                    && let Some(input) = self.inputs.get(&row.key)
                {
                    if hand_side_for_bone(bone).is_some() && is_output_transport(input.origin) {
                        continue;
                    }
                    cals[bone.index()] = Some(input.calibration);
                    if kind.is_some()
                        || self.calibration.reset_scratch.iter().any(|reset| {
                            reset.mounting_applied
                                && reset.tracker_id == Some(super::super::tracker_key_id(row.key))
                                && reset.bone == Some(bone)
                        })
                    {
                        keys_by_bone[bone.index()] = Some(row.key);
                    }
                }
            }
            let calibrated_axes = self.heading.calibrate_joints_from_raw_history(&cals);
            let save_mounting = self.profiles.settings.save_mounting_reset();
            for bone in Bone::ALL {
                let axes = calibrated_axes[bone.index()];
                if kind.is_none()
                    && !self
                        .calibration
                        .reset_scratch
                        .iter()
                        .any(|reset| reset.mounting_applied && reset.bone == Some(bone))
                {
                    continue;
                }
                if axes.is_empty() {
                    continue;
                }
                let Some(key) = keys_by_bone[bone.index()] else {
                    continue;
                };
                let next_axes = if let Some(input) = self.inputs.get_mut(&key) {
                    if let Some(p) = axes.proximal {
                        input.joint_axes.proximal = Some(p);
                    }
                    if let Some(d) = axes.distal {
                        input.joint_axes.distal = Some(d);
                    }
                    input.joint_axes
                } else {
                    continue;
                };
                if save_mounting
                    && let Some(row) = self.trackers.get(key)
                    && let TrackerIdentity::Persistent(id) = &row.identity
                {
                    let entry = self
                        .profiles
                        .devices
                        .trackers
                        .entry(id.to_string())
                        .or_default();
                    let next_cfg = JointAxesConfig {
                        proximal: next_axes.proximal,
                        distal: next_axes.distal,
                    };
                    if entry.joint_axes != next_cfg {
                        entry.joint_axes = next_cfg;
                        saved = true;
                    }
                }
                self.handoff_record_tracker(key, None);
            }
        }
        saved
    }

    fn settle_yaw_smoothing(&mut self, solver: &mut SkeletonSolver) {
        if !self
            .inputs
            .values()
            .any(|input| input.yaw_smoothing.is_some())
        {
            return;
        }
        self.calibration.reset_keys.clear();
        self.calibration.reset_keys.extend(
            self.inputs
                .iter()
                .filter_map(|(&key, input)| input.yaw_smoothing.is_some().then_some(key)),
        );
        for index in 0..self.calibration.reset_keys.len() {
            let key = self.calibration.reset_keys[index];
            let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
            let Some(input) = self.inputs.get_mut(&key) else {
                continue;
            };
            let Some(smoothing) = input.yaw_smoothing.take() else {
                continue;
            };
            input.calibration.heading_correction = smoothing.to;
            self.invalidate_continuous_calibration_drift(key);
            self.publish_reset_pose(key, assigned);
            self.sync_bone(assigned, solver);
        }
        solver.reset_filters();
        self.changed();
    }

    pub(super) fn step_yaw_smoothing(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        if !self
            .inputs
            .values()
            .any(|input| input.yaw_smoothing.is_some())
        {
            return;
        }
        self.calibration.reset_keys.clear();
        self.calibration.reset_keys.extend(
            self.inputs
                .iter()
                .filter_map(|(&key, input)| input.yaw_smoothing.is_some().then_some(key)),
        );
        let applying = self.continuous_calibration_applying();
        let mut completed_any = false;
        for index in 0..self.calibration.reset_keys.len() {
            let key = self.calibration.reset_keys[index];
            let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
            let Some(input) = self.inputs.get_mut(&key) else {
                continue;
            };
            let Some(smoothing) = input.yaw_smoothing else {
                continue;
            };
            let t = if smoothing.duration.is_zero() {
                1.0
            } else {
                (at.checked_since(smoothing.started_at)
                    .unwrap_or_default()
                    .as_secs_f32()
                    / smoothing.duration.as_secs_f32())
                .clamp(0.0, 1.0)
            };
            input.calibration.heading_correction = if t >= 1.0 {
                smoothing.to
            } else {
                smoothing.from.slerp(smoothing.to, t * t)
            };
            if t >= 1.0 {
                input.yaw_smoothing = None;
                self.invalidate_continuous_calibration_drift(key);
                completed_any = true;
            } else {
                input.recalibrate(applying);
            }
            self.publish_reset_pose(key, assigned);
            self.sync_bone(assigned, solver);
        }
        if completed_any {
            solver.reset_filters();
            self.changed();
        }
    }

    fn publish_reset_pose(&mut self, key: TrackerKey, assigned: Option<Bone>) {
        let Some(input) = self.inputs.get_mut(&key) else {
            return;
        };
        input.position = input.effective_position(assigned);
        let display_orientation = if assigned.is_some() {
            input.calibrated
        } else {
            input.raw.map(|(_, raw)| raw.attitude().into_space())
        };
        let rotation_xyzw = display_orientation
            .map(Rotation::xyzw)
            .filter(|q| q.iter().all(|v| v.is_finite()));
        let rotation_deg = display_orientation.and_then(orientation_to_deg);
        let position_m = input
            .position
            .map(|(_, point)| point.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let changed = self.trackers.get(key).is_some_and(|row| {
            (rotation_deg.is_some() && row.rotation_deg != rotation_deg)
                || (rotation_xyzw.is_some() && row.rotation_xyzw != rotation_xyzw)
                || (position_m.is_some() && row.position_m != position_m)
        });
        if changed {
            let revision = self.telemetry_changed();
            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                if rotation_deg.is_some() {
                    *telemetry.rotation_deg = rotation_deg;
                }
                if rotation_xyzw.is_some() {
                    *telemetry.rotation_xyzw = rotation_xyzw;
                }
                if position_m.is_some() {
                    *telemetry.position_m = position_m;
                }
                *telemetry.row_revision = revision;
            }
        }
    }
}
