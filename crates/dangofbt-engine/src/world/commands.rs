mod config_import;
mod profiles;
mod resets;
mod step_sides;
mod trackers;

#[cfg(test)]
mod tests;

pub(in crate::world) use profiles::PendingProfileEdit;
pub(in crate::world) use step_sides::StepSides;

use std::num::NonZeroU64;

use dangofbt_domain::{Command, CommandError, CommandReceipt, JobId, MonoTime, ResetKind};
use dangofbt_solver::{AutoBoneFailure, ResetLifecycle, SkeletonSolver};

use self::profiles::{ProfileMutation, ProfileScope};
use self::resets::height_running;
use super::{HeightJob, World};
use crate::{AsyncOutcome, EngineEffect, EngineSink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    None,
    Transient,
    Persistent,
    JobStarted(JobId),
    AwaitingProfileIo,
}

impl Change {
    fn merge_edit(&mut self, next: Self) {
        *self = match (*self, next) {
            (Self::Persistent, _) | (_, Self::Persistent) => Self::Persistent,
            (Self::Transient, _) | (_, Self::Transient) => Self::Transient,
            _ => *self,
        };
    }

    fn persistent(changed: bool) -> Self {
        if changed {
            Self::Persistent
        } else {
            Self::None
        }
    }
}

impl World {
    pub(super) fn apply_user_proportions(&mut self, solver: &mut SkeletonSolver) {
        let previous_eye_height = solver.eye_height().0;
        solver.set_proportions(self.profiles.user.skeleton_proportions());
        solver.on_height_edited(previous_eye_height);
        if solver.floor_level_calibrated() {
            self.handoff_record_floor_level(solver);
        }
    }

    pub(super) fn command(
        &mut self,
        at: MonoTime,
        ticket_id: NonZeroU64,
        command: &Command,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let previous = (
            self.calibration.resets.lifecycle(),
            self.calibration.resets.step_mounting.status(),
            self.calibration.resets.step_mounting.progress(),
            self.calibration.height.status(),
        );
        let previous_epoch = self.profiles.epoch;
        let change = self.execute_command(at, ticket_id, command, solver, sink);
        if previous
            != (
                self.calibration.resets.lifecycle(),
                self.calibration.resets.step_mounting.status(),
                self.calibration.resets.step_mounting.progress(),
                self.calibration.height.status(),
            )
        {
            self.bump_calibration_status();
        }
        if change == Ok(Change::AwaitingProfileIo) {
            return;
        }
        let result = change.map(|change| {
            if change == Change::None {
                return CommandReceipt::Unchanged {
                    current_rev: self.revisions.accepted_revision,
                };
            }
            self.revisions.accepted_revision = self.changed();
            if self.profiles.epoch != previous_epoch {
                self.glove = Default::default();
                self.sync_glove(solver);
                for &key in self.inputs.keys() {
                    if let Some(row) = self.trackers.telemetry_mut(key) {
                        *row.row_revision = self.revisions.accepted_revision;
                    }
                }
            }
            if let Command::SetMountPosition { tracker, .. } = command
                && let Some(row) = self.trackers.telemetry_mut(*tracker)
            {
                *row.row_revision = self.revisions.accepted_revision;
            }
            if change == Change::Persistent {
                self.schedule_save(self.revisions.accepted_revision, sink);
            }
            if let Command::ForgetWifiDevice { mac_or_host } = command {
                sink.on_effect(EngineEffect::WifiDeviceForgotten {
                    mac_or_host: mac_or_host.clone(),
                });
            }
            if let Change::JobStarted(job) = change {
                return CommandReceipt::JobStarted {
                    job,
                    accepted_rev: self.revisions.accepted_revision,
                };
            }
            CommandReceipt::Applied {
                accepted_rev: self.revisions.accepted_revision,
            }
        });
        sink.on_effect(EngineEffect::CommandReply { ticket_id, result });
    }

    fn execute_command(
        &mut self,
        at: MonoTime,
        ticket_id: NonZeroU64,
        command: &Command,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        match command {
            Command::SetUserEyeHeight { .. }
            | Command::SetStandingHeight { .. }
            | Command::SaveEyeHeight { .. }
            | Command::ScaleFromStandingHeight { .. }
            | Command::ScaleToEyeHeight { .. }
            | Command::ImportBodyProportions { .. }
            | Command::SetBoneProportions { .. }
            | Command::SetMacroProportions { .. }
            | Command::CalibrateArmProportionsFromControllers { .. }
                if self.calibration.height_in_progress() =>
            {
                Err(CommandError::Busy)
            }
            Command::CalibrateGlove { phase, epoch } => {
                self.check_epoch(*epoch)?;
                self.calibrate_glove(at, *phase, solver)
            }
            Command::AssignTracker {
                tracker,
                epoch,
                bone,
            } => self.cmd_assign_tracker(at, *tracker, *epoch, *bone, solver, sink),
            Command::UpdateTracker(update) => self.cmd_update_tracker(at, update, solver, sink),
            Command::SwapTrackerAssignments {
                tracker,
                bone,
                other,
                other_bone,
                epoch,
            } => self.cmd_swap_tracker_assignments(
                at,
                (*tracker, *bone),
                (*other, *other_bone),
                *epoch,
                solver,
                sink,
            ),
            Command::ResetTrackerAssignments { epoch } => {
                self.cmd_reset_tracker_assignments(*epoch, solver, sink)
            }
            Command::ManualMounting { tracker, mounting } => {
                let fixed = self
                    .trackers
                    .get(*tracker)
                    .is_some_and(|row| row.mounting_fixed);
                self.cmd_manual_mounting(*tracker, *mounting, fixed, solver, sink)
            }
            Command::ManualMountingAtEpoch {
                tracker,
                epoch,
                mounting,
                fixed,
            } => {
                self.check_epoch(*epoch)?;
                self.cmd_manual_mounting(*tracker, *mounting, *fixed, solver, sink)
            }
            Command::RecenterMocap => {
                solver.recenter_mocap();
                Ok(Change::Transient)
            }
            Command::ForgetDevice { hardware_id } => self.forget_device(hardware_id, solver),
            Command::AllowWifiDevice { mac_or_host } => {
                Ok(if self.profiles.devices.allow_udp_device(mac_or_host) {
                    Change::Persistent
                } else {
                    Change::None
                })
            }
            Command::ForgetWifiDevice { mac_or_host } => {
                self.forget_wifi_device(mac_or_host, solver)
            }
            Command::RenameDongle { id, name } => self.cmd_rename_dongle(id, name.as_deref()),
            Command::RenameTracker { id, name } => self.cmd_rename_tracker(id, name.as_deref()),
            Command::SetTrackerMagnetometer { id, enabled } => {
                self.cmd_set_tracker_magnetometer(id, *enabled)
            }
            Command::SetTrackerBoneOffset {
                tracker,
                epoch,
                bone,
                offset,
            } => self.cmd_set_tracker_bone_offset(*tracker, *epoch, *bone, *offset, solver, sink),
            Command::SetEngineSetting { key, json } => {
                self.cmd_set_engine_setting(at, key, json, solver, sink)
            }
            Command::SetBoneRouting {
                bones,
                output,
                enabled,
                epoch,
            } => self.cmd_set_bone_routing(bones, *output, *enabled, *epoch),
            Command::SetMountPosition {
                tracker,
                epoch,
                bone,
                position,
            } => self.cmd_set_mount_position(*tracker, *epoch, *bone, *position),
            Command::SetGameOffsets { offsets, epoch }
            | Command::SetAvatarGameOffsets { offsets, epoch, .. } => {
                self.check_epoch(*epoch)?;
                if !offsets.is_valid() {
                    return Err(CommandError::Precondition("invalid game offsets"));
                }
                let user = &mut self.profiles.user;
                let mut shared = *offsets;
                let mut changed = false;
                if let Command::SetAvatarGameOffsets {
                    avatar_id, remove, ..
                } = command
                {
                    if !dangofbt_domain::valid_game_avatar_id(avatar_id) {
                        return Err(CommandError::Precondition("invalid avatar ID"));
                    }
                    shared = offsets.with_proportions(user.game_offsets.proportions());
                    if offsets.avatar_points {
                        shared.points = user.game_offsets.points;
                        shared.avatar_points = false;
                    }
                    if *remove {
                        changed = user.game_avatars.remove(avatar_id).is_some();
                    } else {
                        let avatar = dangofbt_domain::GameAvatar {
                            proportions: offsets.proportions(),
                            points: offsets.avatar_points.then_some(offsets.points),
                        };
                        if user.game_avatars.get(avatar_id) != Some(&avatar) {
                            user.game_avatars.insert(avatar_id.clone(), avatar);
                            changed = true;
                        }
                    }
                } else if offsets.avatar_points {
                    return Err(CommandError::Precondition(
                        "avatar points require an avatar",
                    ));
                }
                changed |= user.game_offsets != shared;
                user.game_offsets = shared;
                Ok(Change::persistent(changed))
            }
            Command::SetGameAvatarName {
                avatar_id,
                name,
                epoch,
            } => {
                self.check_epoch(*epoch)?;
                if !dangofbt_domain::valid_game_avatar_id(avatar_id) {
                    return Err(CommandError::Precondition("invalid avatar ID"));
                }
                let normalized = match name.as_deref() {
                    None => None,
                    Some(raw) => dangofbt_domain::normalize_game_avatar_name(raw)
                        .map_err(|_| CommandError::Precondition("invalid avatar remark"))?,
                };
                let names = &mut self.profiles.user.game_avatar_names;
                let changed = match normalized {
                    None => names.remove(avatar_id).is_some(),
                    Some(clean) => {
                        if names.get(avatar_id).map(String::as_str) == Some(clean.as_str()) {
                            false
                        } else {
                            names.insert(avatar_id.clone(), clean);
                            true
                        }
                    }
                };
                Ok(Change::persistent(changed))
            }
            Command::UpdateDriverSettings { epoch, patch } => {
                self.cmd_update_driver_settings(*epoch, *patch)
            }
            Command::SetKeybind {
                id,
                binding,
                delay_secs,
            } => self.cmd_set_keybind(id, binding, *delay_secs),
            Command::SetVmcVrmJson { vrm_json, epoch } => {
                self.cmd_set_vmc_vrm_json(vrm_json.as_deref(), *epoch)
            }
            Command::SetVrcWarningMuted { id, muted } => Ok(Change::persistent(
                self.profiles.settings.set_vrc_warning_muted(id, *muted),
            )),
            Command::SetChecklistMuted { step, muted } => {
                self.cmd_set_checklist_muted(step, *muted)
            }
            Command::CreateProfile { user, name } => {
                let scope = if *user {
                    ProfileScope::User
                } else {
                    ProfileScope::Settings
                };
                self.edit_profile(ticket_id, scope, ProfileMutation::Create, name, sink)
            }
            Command::DeleteProfile { user, name } => {
                let scope = if *user {
                    ProfileScope::User
                } else {
                    ProfileScope::Settings
                };
                self.edit_profile(ticket_id, scope, ProfileMutation::Delete, name, sink)
            }
            Command::DuplicateProfile { user, source, name } => {
                self.duplicate_profile(ticket_id, *user, source, name, sink)
            }
            Command::RenameProfile {
                user,
                old_name,
                new_name,
            } => self.rename_profile(ticket_id, *user, old_name, new_name, sink),
            Command::Reset(kind) => self.cmd_reset(at, kind, solver, sink),
            Command::SetPauseTracking(paused) => self.cmd_set_pause_tracking(*paused, solver, sink),
            Command::SetContinuousCalibrationBypass(bypassed) => {
                self.cmd_set_continuous_calibration_bypass(*bypassed, solver, sink)
            }
            Command::SetTapSetupMode(enabled) => {
                self.calibration.tap_detector.set_setup_mode(*enabled, at);
                Ok(Change::Transient)
            }
            Command::SwitchSettingsProfile(id) => {
                self.cmd_switch_settings_profile(at, id, solver, sink)
            }
            Command::SwitchUserProfile(id) => self.cmd_switch_user_profile(id, solver, sink),
            Command::SetErrorReportingConsent { allowed } => {
                self.cmd_set_error_reporting_consent(*allowed)
            }
            Command::ResetSettings => self.cmd_reset_settings(at, solver, sink),
            Command::SetUserEyeHeight {
                eye_height_metres,
                epoch,
            } => self.cmd_set_user_eye_height(*eye_height_metres, *epoch, solver, sink),
            Command::SetStandingHeight { metres, epoch } => {
                self.cmd_set_standing_height(*metres, *epoch, solver, sink)
            }
            Command::SaveEyeHeight { metres, epoch } => {
                self.cmd_save_eye_height(*metres, *epoch, solver, sink)
            }
            Command::ScaleFromStandingHeight { metres, epoch } => {
                self.cmd_scale_from_standing(*metres, *epoch, solver, sink)
            }
            Command::ScaleToEyeHeight { epoch } => {
                self.cmd_scale_to_eye_height(*epoch, solver, sink)
            }
            Command::ImportBodyProportions {
                updates,
                eye,
                standing,
                epoch,
            } => self.cmd_import_proportions(updates, *eye, *standing, *epoch, solver, sink),
            Command::SetBoneProportions {
                updates,
                reset_to_defaults,
                epoch,
            } => self.cmd_set_bone_proportions(updates, *reset_to_defaults, *epoch, solver, sink),
            Command::SetMacroProportions {
                hip_height_metres,
                knee_height_metres,
                epoch,
            } => self.cmd_set_macro_proportions(
                *hip_height_metres,
                *knee_height_metres,
                *epoch,
                solver,
                sink,
            ),
            Command::CalibrateArmProportionsFromControllers { epoch } => {
                self.cmd_calibrate_arm_proportions_from_controllers(*epoch, solver, sink)
            }
            Command::ClearConnectionEvents => {
                self.telemetry.connection_health.clear(at);
                Ok(Change::Transient)
            }
            Command::CancelStepMounting => self.cmd_cancel_step_mounting(),
            Command::RepeatStepMotion {
                attempt_id,
                motion,
                retry,
            } => self.cmd_repeat_step_motion(at, *attempt_id, *motion, *retry),
            Command::RetryUnappliedStep { attempt_id } => {
                self.cmd_retry_unapplied_step(at, *attempt_id, solver, sink)
            }
            Command::SetStepSwap {
                attempt_id,
                enabled,
            } => self.set_step_swap(*attempt_id, *enabled),
            Command::UndoStepSwap { attempt_id } => {
                self.undo_step_swap(at, *attempt_id, solver, sink)
            }
            Command::SetCalibrationPaused {
                paused,
                epoch,
                target,
            } => {
                self.check_epoch(*epoch)?;
                self.cmd_set_calibration_paused(at, *target, *paused)
            }
            Command::RetrySave { epoch, revision } => {
                self.check_epoch(*epoch)?;
                if *revision <= self.revisions.durable_revision
                    || *revision > self.revisions.save_revision
                {
                    return Err(CommandError::Precondition("save revision is not pending"));
                }
                Ok(Change::Persistent)
            }
            Command::StartHeightCalibration | Command::StartEyeMeasurement => {
                let job = if matches!(command, Command::StartEyeMeasurement) {
                    HeightJob::Measure
                } else {
                    HeightJob::Scale
                };
                self.cmd_start_height_calibration(at, job, solver, sink)
            }
            Command::CancelHeightCalibration => self.cmd_cancel_height_calibration(),
            Command::StartBvhRecording { path } => self.cmd_start_bvh_recording(path, sink),
            Command::StopBvhRecording => self.cmd_stop_bvh_recording(sink),
            Command::AutoBone(autobone_cmd) => {
                self.execute_autobone_command(at, ticket_id, *autobone_cmd, solver, sink)
            }
        }
    }

    pub(crate) fn advance_jobs(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        self.last_engine_at = at;
        self.verify_autobone_sources(sink);
        self.advance_autobone_watchdogs(at, sink);
        let mut save = false;
        let prev_reset_lifecycle = self.calibration.resets.lifecycle();
        let prev_step_status = self.calibration.resets.step_mounting.status();
        let prev_step_progress = self.calibration.resets.step_mounting.progress();
        let prev_height_status = self.calibration.height.status();
        let prev_setup_tap = self.calibration.tap_detector.last_setup_tap();
        self.calibration.tap_detector.advance(at);
        if self.calibration.tap_detector.last_setup_tap() != prev_setup_tap {
            self.bump_calibration_status();
        }
        if let Some(kind) = self.calibration.tap_detector.take_due_reset(at) {
            let reset = match kind {
                super::tap_detection::TapResetKind::Yaw => ResetKind::Yaw,
                super::tap_detection::TapResetKind::Full => ResetKind::Full,
                super::tap_detection::TapResetKind::Mounting => {
                    match self.profiles.settings.mounting_method() {
                        dangofbt_state::MountingMethod::Step => ResetKind::MountingStep,
                        _ => ResetKind::MountingPose { parts: None },
                    }
                }
            };
            save |= self.cmd_reset(at, &reset, solver, sink) == Ok(Change::Persistent);
        }
        if self.calibration.resets.lifecycle() == ResetLifecycle::Running
            && !self.calibration.resets.step_mounting.paused()
        {
            self.verify_step_head(at);
            self.prepare_resets();
            self.calibration
                .resets
                .advance(at, &mut self.calibration.reset_scratch);
            if self.calibration.resets.lifecycle() != ResetLifecycle::Canceled {
                self.calibration
                    .step_recorder
                    .push(crate::StepEvent::Advance(at));
            }
            if self.calibration.resets.lifecycle() == ResetLifecycle::Done {
                save |= self.check_step_sides(at, solver, sink);
                save |= self.commit_resets(at, None, solver);
                self.record_reset_feedback(at, dangofbt_state::ResetFeedbackKind::Mounting, sink);
            }
        }
        self.update_step_recording(at);
        self.step_yaw_smoothing(at, solver);
        self.check_pending_wake_nonces(at, solver);
        self.expire_firmware_notices(at);
        self.refresh_warmup_states(at);
        if self.calibration.height_in_progress() {
            self.calibration.height.advance(at);
            if !height_running(self.calibration.height.status()) {
                let job = std::mem::replace(&mut self.calibration.height_job, HeightJob::Idle);
                if let Some(height) = self.calibration.height.result() {
                    let user = &mut self.profiles.user;
                    if job == HeightJob::Scale {
                        user.set_user_height(height.0)
                            .expect("validated calibration height");
                        user.eye_height_source = dangofbt_domain::EyeHeightSource::Measured;
                    } else {
                        user.save_eye_height_and_scale(
                            height.0,
                            dangofbt_domain::EyeHeightSource::Measured,
                        )
                        .expect("validated calibration height");
                    }
                    user.standing_height = None;
                    solver.set_proportions(self.profiles.user.skeleton_proportions());
                    if let Some(floor) = self.calibration.height.floor() {
                        solver.set_floor_level(floor);
                    }
                    if solver.floor_level_calibrated() {
                        self.handoff_record_floor_level(solver);
                    }
                    self.fallback.invalidate_both();
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                    save = true;
                }
            }
        }
        if self.calibration.resets.lifecycle() != prev_reset_lifecycle
            || self.calibration.resets.step_mounting.status() != prev_step_status
            || self.calibration.resets.step_mounting.progress() != prev_step_progress
            || self.calibration.height.status() != prev_height_status
        {
            self.bump_calibration_status();
        }
        if save {
            self.revisions.accepted_revision = self.changed();
            self.schedule_save(self.revisions.accepted_revision, sink);
        }
        let step_readiness = (
            self.step_has_positional_head(at),
            self.step_has_trackers(at),
            !self.step_mounting_available(at),
        );
        if self.calibration.step_readiness != step_readiness {
            self.calibration.step_readiness = step_readiness;
            self.bump_calibration_status();
        }
        let mounting_available = self.calibration.last_full_reset.is_some_and(|reset| {
            at.checked_since(reset)
                .is_some_and(|elapsed| elapsed < std::time::Duration::from_secs(120))
        });
        if self.calibration.mounting_available != mounting_available {
            self.calibration.mounting_available = mounting_available;
            self.changed();
        }
    }

    pub(super) fn async_completed(&mut self, outcome: &AsyncOutcome, sink: &mut impl EngineSink) {
        match outcome {
            AsyncOutcome::ProfileEdited { ticket_id, result } => {
                self.profile_edited(*ticket_id, *result, sink);
            }
            AsyncOutcome::ConfigSaved {
                durable_revision,
                ok,
            } => {
                if *ok
                    && *durable_revision > self.revisions.durable_revision
                    && *durable_revision <= self.revisions.save_revision
                {
                    self.revisions.durable_revision = *durable_revision;
                    self.changed();
                }
            }
            AsyncOutcome::AutoBoneProgress { .. } | AsyncOutcome::AutoBoneFinished { .. } => {
                self.handle_autobone_async(outcome);
            }
            AsyncOutcome::DeviceJobUpdated { job, status } => {
                sink.on_effect(EngineEffect::DeviceJobUpdated {
                    job: *job,
                    status: status.clone(),
                });
            }
            AsyncOutcome::HostChecklistUpdated(facts) => {
                if &self.host_checklist != facts {
                    self.host_checklist = facts.clone();
                    self.changed();
                }
            }
        }
    }
}
