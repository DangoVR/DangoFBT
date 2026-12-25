use std::num::NonZeroU64;
use std::path::Path;

use dangofbt_domain::{
    Bone, CommandError, CommandReceipt, EyeHeightSource, MonoTime, ProfileEpoch, Revision,
    RoutingOutput,
};
use dangofbt_solver::{
    ArmsMountingPose, AutoBoneFailure, JointConstraintMode, ResetOptions, SkeletonOptions,
    SkeletonSolver, StepMountingAlgorithm,
};
use dangofbt_state::{
    ChecklistStep, PersistentSnapshot, SettingsProfile, TrackingChecklist, UserProfile,
};

use super::Change;
use crate::world::{World, configured_udp_disconnect};
use crate::{EngineEffect, EngineSink, ImportedConfigPayload, ProfileEditOp};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProfileScope {
    Settings,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProfileMutation {
    Create,
    Delete,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) enum PendingProfileAction {
    CreateSettings(Box<str>),
    CreateUser(Box<str>),
    DeleteSettings(Box<str>),
    DeleteUser(Box<str>),
    DuplicateSettings {
        name: Box<str>,
        profile: Box<SettingsProfile>,
    },
    DuplicateUser {
        name: Box<str>,
        profile: Box<UserProfile>,
    },
    RenameSettings {
        old_name: Box<str>,
        new_name: Box<str>,
        is_active: bool,
    },
    RenameUser {
        old_name: Box<str>,
        new_name: Box<str>,
        is_active: bool,
    },
    ImportConfig(Box<ImportedConfigPayload>),
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(in crate::world) struct PendingProfileEdit {
    pub(super) action: PendingProfileAction,
    pub(super) revision: Revision,
    pub(super) preceding_save: Revision,
}

impl PendingProfileEdit {
    pub(in crate::world) fn redact_recording(
        &mut self,
        aliases: &mut dangofbt_domain::RecordingAliases,
    ) {
        use PendingProfileAction as Action;
        match &mut self.action {
            Action::CreateSettings(name)
            | Action::CreateUser(name)
            | Action::DeleteSettings(name)
            | Action::DeleteUser(name) => *name = aliases.profile(name).into(),
            Action::DuplicateSettings { name, profile } => {
                *name = aliases.profile(name).into();
                profile.redact_recording(aliases);
            }
            Action::DuplicateUser { name, profile } => {
                *name = aliases.profile(name).into();
                profile.redact_recording(aliases);
            }
            Action::RenameSettings {
                old_name, new_name, ..
            }
            | Action::RenameUser {
                old_name, new_name, ..
            } => {
                *old_name = aliases.profile(old_name).into();
                *new_name = aliases.profile(new_name).into();
            }
            Action::ImportConfig(payload) => payload.redact_recording(aliases),
        }
    }

    fn touches_profile(&self, user: bool, name: &str) -> bool {
        match &self.action {
            PendingProfileAction::CreateSettings(n) | PendingProfileAction::DeleteSettings(n) => {
                !user && n.as_ref() == name
            }
            PendingProfileAction::CreateUser(n) | PendingProfileAction::DeleteUser(n) => {
                user && n.as_ref() == name
            }
            PendingProfileAction::DuplicateSettings { name: n, .. } => !user && n.as_ref() == name,
            PendingProfileAction::DuplicateUser { name: n, .. } => user && n.as_ref() == name,
            PendingProfileAction::RenameSettings {
                old_name, new_name, ..
            } => !user && (old_name.as_ref() == name || new_name.as_ref() == name),
            PendingProfileAction::RenameUser {
                old_name, new_name, ..
            } => user && (old_name.as_ref() == name || new_name.as_ref() == name),
            PendingProfileAction::ImportConfig(_) => true,
        }
    }
}

impl World {
    pub(crate) fn register_settings_profile(&mut self, id: String, profile: SettingsProfile) {
        if self.profiles.global.selected_settings_profile != id {
            self.profiles.settings_profiles.insert(id, profile);
        }
    }

    pub(crate) fn register_user_profile(&mut self, id: String, profile: UserProfile) {
        if self.profiles.global.selected_user_profile != id {
            self.profiles.user_profiles.insert(id, profile);
        }
    }

    pub(crate) fn apply_settings(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        let settings = &self.profiles.settings;
        solver.options = SkeletonOptions {
            floor_clip: settings.skeleton_toggle("floorClip"),
            skating_correction: settings.skeleton_toggle("skatingCorrection"),
            toe_snap: settings.skeleton_toggle("toeSnap"),
            foot_plant: settings.skeleton_toggle("footPlant"),
            mocap_mode: settings.skeleton_toggle("mocapMode"),
            use_tracker_positions: settings.skeleton_toggle("useTrackerPositions"),
            enforce_constraints: settings.skeleton_toggle("enforceConstraints"),
            constraint_mode: if settings.constraint_mode().eq_ignore_ascii_case("classic") {
                JointConstraintMode::Classic
            } else {
                JointConstraintMode::Anatomical
            },
            adaptive_smoothing: settings.skeleton_toggle("adaptiveSmoothing"),
            smoothing_strength: settings.skeleton_ratio("smoothingStrength"),
            prediction_strength: settings.skeleton_ratio("predictionStrength"),
            spine_curvature: settings.skeleton_ratio("spineCurvature"),
            spine_upper_to_lower: settings.skeleton_ratio("imputeSpineFromUpperToLower"),
            upper_legs_twist: settings.skeleton_ratio("interpolateUpperLegsTwistWithLowerLegs"),
            skating_strength: settings.skeleton_ratio("skatingCorrectionStrength"),
            knee_separation_deg: settings.knee_separation_deg(),
            knee_valgus_standing_deg: settings.knee_valgus_standing_deg(),
            knee_valgus_bent_deg: settings.knee_valgus_bent_deg(),
        };
        self.calibration.resets.options = ResetOptions {
            mounting_feet: settings.reset_mounting_feet(),
            mounting_foot_yaw_deg: settings.mounting_foot_yaw_deg(),
            reset_hmd_attitude: settings.reset_hmd_attitude(),
            arms_pose: match settings.arms_mounting_reset_mode() {
                "SIDE" => ArmsMountingPose::Side,
                "FORWARD" => ArmsMountingPose::Forward,
                _ => ArmsMountingPose::Back,
            },
            yaw_reset_smooth_time: std::time::Duration::try_from_secs_f32(
                settings.yaw_reset_smooth_time(),
            )
            .unwrap_or(std::time::Duration::ZERO),
            step_mounting_algorithm: match settings.step_mounting_algorithm() {
                s if s.eq_ignore_ascii_case("enhanced") => StepMountingAlgorithm::Enhanced,
                s if s.eq_ignore_ascii_case("quick") => StepMountingAlgorithm::Quick,
                s if s.eq_ignore_ascii_case("classic") => StepMountingAlgorithm::Classic,
                _ => StepMountingAlgorithm::default(),
            },
            auto_lying_yaw_reset: settings.auto_lying_yaw_reset(),
        };
        if !self.calibration.resets.options.auto_lying_yaw_reset {
            solver.clear_supine_foot_reset();
        }
        let keep_output_on_exit = settings.driver_keep_output_on_exit();
        let continuous_calibration = settings.continuous_calibration_enabled();
        let disconnect_after = configured_udp_disconnect(settings);
        if !keep_output_on_exit {
            self.handoff_clear_pending();
        }
        if disconnect_after != self.profiles.udp_disconnect_after {
            self.profiles.udp_disconnect_after = disconnect_after;
            self.expire(at, solver);
        }
        if continuous_calibration != self.profiles.continuous_calibration_enabled {
            self.profiles.continuous_calibration_enabled = continuous_calibration;
            self.refresh_continuous_calibration(solver);
            self.fallback.invalidate_both();
        }
        self.recompute_fallback(solver);
    }

    pub(in crate::world) fn check_epoch(&self, epoch: ProfileEpoch) -> Result<(), CommandError> {
        if epoch == self.profiles.epoch {
            Ok(())
        } else {
            Err(CommandError::StaleEpoch)
        }
    }

    fn ensure_profile_idle(&self, user: bool, name: &str) -> Result<(), CommandError> {
        if self
            .profiles
            .profile_edits
            .values()
            .any(|edit| edit.touches_profile(user, name))
        {
            return Err(CommandError::Busy);
        }
        Ok(())
    }

    fn profile_exists(&self, user: bool, name: &str) -> bool {
        if user {
            name == self.profiles.global.selected_user_profile
                || self.profiles.user_profiles.contains_key(name)
        } else {
            name == self.profiles.global.selected_settings_profile
                || self.profiles.settings_profiles.contains_key(name)
        }
    }

    pub(super) fn cmd_set_engine_setting(
        &mut self,
        at: MonoTime,
        key: &str,
        json: &str,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if !self
            .profiles
            .settings
            .set_ui_value_json(key, json)
            .map_err(|_| CommandError::Precondition("unknown setting or invalid setting value"))?
        {
            return Ok(Change::None);
        }
        self.topology_dirty |= key == "automaticRouting"
            || key.starts_with("driver")
            || key.starts_with("vrc")
            || key.starts_with("vmc");
        self.apply_settings(at, solver);
        if (key == "driverControllerTrackingFallback"
            && !self.profiles.settings.driver_controller_tracking_fallback())
            || matches!(key, "useTrackerPositions" | "mocapMode" | "spineCurvature")
            || key.starts_with("continuousCalibration")
        {
            self.fallback.invalidate_both();
        }
        if matches!(
            key,
            "spineCurvature"
                | "imputeSpineFromUpperToLower"
                | "enforceConstraints"
                | "constraintMode"
        ) || key.starts_with("continuousCalibration")
            || key.starts_with("stayAligned")
            || key.starts_with("continuousCalibration")
        {
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_bone_routing(
        &mut self,
        bones: &[Bone],
        output: RoutingOutput,
        enabled: bool,
        epoch: ProfileEpoch,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let changed = self
            .profiles
            .settings
            .set_manual_routing(bones, output, enabled);
        self.topology_dirty |= changed;
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_set_keybind(
        &mut self,
        id: &str,
        binding: &str,
        delay_secs: f32,
    ) -> Result<Change, CommandError> {
        let changed = self
            .profiles
            .settings
            .set_keybind(id, binding, delay_secs)
            .map_err(|_| CommandError::Precondition("unknown keybind or invalid delay"))?;
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_set_vmc_vrm_json(
        &mut self,
        vrm_json: Option<&str>,
        epoch: ProfileEpoch,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        if self.profiles.settings.vmc_vrm_json() == vrm_json {
            return Ok(Change::None);
        }
        self.profiles
            .settings
            .set_vmc_vrm_json(vrm_json.map(str::to_owned));
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_checklist_muted(
        &mut self,
        step: &str,
        muted: bool,
    ) -> Result<Change, CommandError> {
        let known = ChecklistStep::ALL.into_iter().find(|s| s.name() == step);
        // These SolarXR checks are evaluated by platform integrations, not by the solver.
        if known.is_none()
            && !matches!(
                step,
                "STEAMVR_DISCONNECTED" | "STANDABLE_INSTALLED" | "FIRMWARE_UPDATE"
            )
        {
            return Err(CommandError::NotFound);
        }
        if self.profiles.settings.checklist_step_muted(step) == muted {
            return Ok(Change::None);
        }
        if !muted {
            self.profiles.settings.unmute_checklist_step(step);
        } else if let Some(known) = known {
            TrackingChecklist::mute_persistently(&mut self.profiles.settings, known);
            if !self.profiles.settings.checklist_step_muted(step) {
                return Err(CommandError::Precondition("checklist step cannot be muted"));
            }
        } else {
            self.profiles.settings.mute_checklist_step(step);
        }
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_switch_settings_profile(
        &mut self,
        at: MonoTime,
        id: &str,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.profiles.global.selected_settings_profile == id {
            return Ok(Change::None);
        }
        self.ensure_profile_idle(false, &self.profiles.global.selected_settings_profile)?;
        self.ensure_profile_idle(false, id)?;
        let next = self
            .profiles
            .settings_profiles
            .remove(id)
            .ok_or(CommandError::NotFound)?;
        let current = std::mem::replace(&mut self.profiles.settings, next);
        let old = std::mem::replace(
            &mut self.profiles.global.selected_settings_profile,
            id.to_string(),
        );
        self.profiles.epoch.0 += 1;
        self.topology_dirty = true;
        if self.calibration.resets.step_mounting.paused() {
            self.calibration.resets.cancel();
        }
        if self.calibration.height.paused() {
            self.calibration.height.cancel();
            self.calibration.height_job = crate::world::HeightJob::Idle;
        }
        solver.clear_supine_foot_reset();
        self.apply_settings(at, solver);
        self.exit_continuous_calibration_bypass(solver);
        self.profiles.settings_profiles.insert(old, current);
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_switch_user_profile(
        &mut self,
        id: &str,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.profiles.global.selected_user_profile == id {
            return Ok(Change::None);
        }
        self.ensure_profile_idle(true, &self.profiles.global.selected_user_profile)?;
        self.ensure_profile_idle(true, id)?;
        let next = self
            .profiles
            .user_profiles
            .remove(id)
            .ok_or(CommandError::NotFound)?;
        let current = std::mem::replace(&mut self.profiles.user, next);
        let old = std::mem::replace(
            &mut self.profiles.global.selected_user_profile,
            id.to_string(),
        );
        self.profiles.user_profiles.insert(old, current);
        self.profiles.epoch.0 += 1;
        self.calibration.resets.cancel();
        self.calibration.height.cancel();
        self.calibration.height_job = crate::world::HeightJob::Idle;
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        self.heading.reset_drift_all(true);
        self.reset_continuous_calibration_cached_outputs(solver);
        self.fallback.invalidate_both();
        self.apply_user_proportions(solver);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_error_reporting_consent(
        &mut self,
        allowed: bool,
    ) -> Result<Change, CommandError> {
        let next = if allowed { "ALLOWED" } else { "DENIED" };
        if self.profiles.global.error_reporting.consent == next {
            return Ok(Change::None);
        }
        self.profiles.global.error_reporting.consent = next.to_owned();
        self.profiles.global.error_reporting.consent_version =
            self.profiles.global.error_reporting.consent_version.max(1);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_reset_settings(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.ensure_profile_idle(false, &self.profiles.global.selected_settings_profile)?;
        self.ensure_profile_idle(true, &self.profiles.global.selected_user_profile)?;
        let default_name = "default";
        if self.profiles.global.selected_settings_profile != default_name {
            let prev_settings = std::mem::take(&mut self.profiles.settings);
            let old_name = std::mem::replace(
                &mut self.profiles.global.selected_settings_profile,
                default_name.to_owned(),
            );
            self.profiles
                .settings_profiles
                .insert(old_name, prev_settings);
            self.profiles.settings_profiles.remove(default_name);
        } else {
            self.profiles.settings = SettingsProfile::default();
        }
        if self.profiles.global.selected_user_profile != default_name {
            let prev_user = std::mem::take(&mut self.profiles.user);
            let old_name = std::mem::replace(
                &mut self.profiles.global.selected_user_profile,
                default_name.to_owned(),
            );
            self.profiles.user_profiles.insert(old_name, prev_user);
            self.profiles.user_profiles.remove(default_name);
        } else {
            self.profiles.user = UserProfile::default();
        }
        self.profiles.epoch.0 += 1;
        self.topology_dirty = true;
        self.calibration.resets.cancel();
        self.calibration.height.cancel();
        self.calibration.height_job = crate::world::HeightJob::Idle;
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        self.heading.reset_drift_all(true);
        self.apply_settings(at, solver);
        self.reset_continuous_calibration_cached_outputs(solver);
        self.fallback.invalidate_both();
        self.apply_user_proportions(solver);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_standing_height(
        &mut self,
        metres: Option<f32>,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let before_eye = self.profiles.user.user_height;
        let before_props = self.profiles.user.skeleton_proportions();
        let changed = self
            .profiles
            .user
            .set_standing_height(metres)
            .map_err(|_| CommandError::Precondition("invalid standing height"))?;
        if changed
            && (self.profiles.user.user_height != before_eye
                || self.profiles.user.skeleton_proportions() != before_props)
        {
            self.calibration.height.cancel();
            self.fallback.invalidate_both();
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_save_eye_height(
        &mut self,
        metres: f32,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let changed = self
            .profiles
            .user
            .save_eye_height_and_scale(metres, EyeHeightSource::Manual)
            .map_err(|_| CommandError::Precondition("invalid eye height"))?;
        if changed {
            self.calibration.height.cancel();
            self.fallback.invalidate_both();
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_scale_to_eye_height(
        &mut self,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let changed = self
            .profiles
            .user
            .scale_to_current_eye_height()
            .map_err(|_| CommandError::Precondition("invalid eye height"))?;
        if changed {
            self.calibration.height.cancel();
            self.fallback.invalidate_both();
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_set_macro_proportions(
        &mut self,
        hip_height_metres: Option<f32>,
        knee_height_metres: Option<f32>,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let changed = self
            .profiles
            .user
            .set_macro_proportions(hip_height_metres, knee_height_metres)
            .map_err(|_| CommandError::Precondition("invalid macro proportion"))?;
        if changed {
            if hip_height_metres.is_some() {
                self.fallback.invalidate_both();
            }
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_scale_from_standing(
        &mut self,
        metres: f32,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let changed = self
            .profiles
            .user
            .scale_from_standing_height(metres)
            .map_err(|_| CommandError::Precondition("invalid standing height"))?;
        if changed {
            self.calibration.height.cancel();
            self.fallback.invalidate_both();
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_import_proportions(
        &mut self,
        updates: &[(Box<str>, f32)],
        eye: Option<(f32, EyeHeightSource)>,
        standing: Option<f32>,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        if standing.is_some_and(|h| !UserProfile::valid_standing_height(h))
            || eye.is_some_and(|(h, _)| !UserProfile::valid_eye_height(h))
        {
            return Err(CommandError::Precondition("invalid height"));
        }
        let bones = self.cmd_set_bone_proportions(updates, false, epoch, solver, sink)?;
        let user = &mut self.profiles.user;
        let mut changed = bones == Change::Persistent;
        if let Some((height, source)) = eye {
            changed |= user
                .save_eye_height(height, source)
                .map_err(|_| CommandError::Precondition("invalid eye height"))?;
        }
        if standing.is_some() || eye.is_some() {
            changed |= user.standing_height != standing;
            user.standing_height = standing;
        }
        if changed && eye.is_some() {
            self.calibration.height.cancel();
            if bones == Change::None {
                self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
            }
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_set_user_eye_height(
        &mut self,
        eye_height_metres: f32,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let before_height = self.profiles.user.user_height;
        let before_standing = self.profiles.user.standing_height;
        let before_source = self.profiles.user.eye_height_source;
        let before_proportions = self.profiles.user.proportions.clone();
        self.profiles
            .user
            .set_user_height(eye_height_metres)
            .map_err(|_| CommandError::Precondition("invalid eye height"))?;
        let changed = before_height != self.profiles.user.user_height
            || before_standing != self.profiles.user.standing_height
            || before_source != self.profiles.user.eye_height_source
            || before_proportions != self.profiles.user.proportions;
        if changed {
            self.calibration.height.cancel();
            self.fallback.invalidate_both();
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_set_bone_proportions(
        &mut self,
        updates: &[(Box<str>, f32)],
        reset_to_defaults: bool,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let before_eye = self.profiles.user.skeleton_proportions().eye_height().0;
        let changed = self
            .profiles
            .user
            .set_proportions_iter(
                updates.iter().map(|(key, value)| (key.as_ref(), *value)),
                reset_to_defaults,
            )
            .map_err(|_| CommandError::Precondition("unknown proportion or invalid length"))?;
        if changed {
            let after_eye = self.profiles.user.skeleton_proportions().eye_height().0;
            if (!reset_to_defaults || !updates.is_empty()) && (after_eye - before_eye).abs() > 1e-5
            {
                self.profiles.user.standing_height = None;
            }
            let affects_upper = reset_to_defaults
                || updates.iter().any(|(key, _)| {
                    !matches!(
                        key.as_ref(),
                        "UPPER_LEG"
                            | "LOWER_LEG"
                            | "FOOT_LENGTH"
                            | "FOOT_SHIFT"
                            | "SKELETON_OFFSET"
                            | "HIPS_WIDTH"
                    )
                });
            if affects_upper {
                self.fallback.invalidate_both();
            }
            self.apply_user_proportions(solver);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(Change::persistent(changed))
    }

    pub(super) fn cmd_calibrate_arm_proportions_from_controllers(
        &mut self,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        const MIN_ARM_REACH_M: f32 = 0.25;
        const MAX_ARM_REACH_M: f32 = 1.25;
        const MAX_BILATERAL_REACH_DIFF_M: f32 = 0.18;

        self.check_epoch(epoch)?;
        let head_key = self
            .trackers
            .assigned_to(Bone::Head)
            .filter(|&key| {
                self.trackers.get(key).is_some_and(|row| {
                    row.status
                        == dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::Ok)
                        && !row.fallback_active
                })
            })
            .ok_or(CommandError::Precondition(
                "headset with active position is required",
            ))?;
        let head_input = self
            .inputs
            .get(&head_key)
            .ok_or(CommandError::Precondition(
                "headset with active position is required",
            ))?;
        let (_, head_pos) = head_input.position.ok_or(CommandError::Precondition(
            "headset with active position is required",
        ))?;

        let mut ctrl_positions = [None; 2];
        for (side, slot) in ctrl_positions.iter_mut().enumerate() {
            let Some(ctrl_key) = self.trackers.hand_controller(side) else {
                continue;
            };
            if !self.is_wrist_controller_usable(ctrl_key) {
                continue;
            }
            let Some((_, ctrl_pos)) = self.inputs.get(&ctrl_key).and_then(|input| input.position)
            else {
                continue;
            };
            if !ctrl_pos.0.iter().all(|v| v.is_finite()) {
                return Err(CommandError::Precondition(
                    "controller position is non-finite",
                ));
            }
            *slot = Some(ctrl_pos);
        }

        let props = self.profiles.user.skeleton_proportions();
        let head_rot = head_input
            .calibrated
            .unwrap_or(crate::world::Orientation::IDENTITY);
        let head_yaw: dangofbt_domain::Rotation<
            dangofbt_domain::WorldSpace,
            dangofbt_domain::WorldSpace,
        > = head_rot.project_yaw().into_space();
        let optical_yaw = match ctrl_positions {
            [Some(cl), Some(cr)] => {
                let span_xz = (cr - cl).project_xz();
                if span_xz.length() >= 0.30 {
                    let right_xz = span_xz.normalize_or_zero();
                    if head_yaw
                        .rotate_vector(dangofbt_domain::Vector::X)
                        .dot(right_xz)
                        <= 0.15
                    {
                        return Err(CommandError::Precondition(
                            "left and right controllers appear crossed or swapped; extend arms outward",
                        ));
                    }
                    dangofbt_domain::Rotation::from_two_vectors(
                        dangofbt_domain::Vector::X,
                        right_xz,
                    )
                } else {
                    head_yaw
                }
            }
            _ => head_yaw,
        };
        let is_yaw_and_tilt_aligned = |rot: crate::world::Orientation, max_yaw_deg: f32| -> bool {
            let yaw: dangofbt_domain::Rotation<
                dangofbt_domain::WorldSpace,
                dangofbt_domain::WorldSpace,
            > = rot.project_yaw().into_space();
            rot.rotate_vector(dangofbt_domain::Vector::Y).0[1] >= 0.75
                && yaw.angle_between(optical_yaw).to_degrees() <= max_yaw_deg
        };
        let neck_rot = self.orientations[Bone::Neck.index()]
            .filter(|&r| is_yaw_and_tilt_aligned(r, 30.0))
            .unwrap_or(head_rot);
        let neck_tail = head_pos + neck_rot.rotate_vector(props.tail_offset(Bone::Neck));
        let optical_torso: crate::world::Orientation = optical_yaw.into_space();
        let optical_right = optical_yaw.rotate_vector(dangofbt_domain::Vector::X);
        let solver_shoulders_aligned = solver.last_had_explicit_head_position()
            && solver.latest()[Bone::Head.index()].head.distance(head_pos) <= 0.03
            && {
                let s_span = solver.latest()[Bone::RightUpperArm.index()].head
                    - solver.latest()[Bone::LeftUpperArm.index()].head;
                let s_xz = s_span.project_xz();
                s_span.0[1].abs() <= 0.08
                    && s_xz.length() >= 0.15
                    && s_xz.normalize_or_zero().dot(optical_right) >= 0.966
            };
        let shoulder_pivot = |side: usize| {
            let (shoulder_bone, upper_arm_bone) = if side == 0 {
                (Bone::LeftShoulder, Bone::LeftUpperArm)
            } else {
                (Bone::RightShoulder, Bone::RightUpperArm)
            };
            if solver_shoulders_aligned {
                solver.latest()[upper_arm_bone.index()].head
            } else {
                let sh_rot = self.orientations[shoulder_bone.index()]
                    .filter(|&r| is_yaw_and_tilt_aligned(r, 20.0))
                    .unwrap_or(optical_torso);
                neck_tail + sh_rot.rotate_vector(props.tail_offset(shoulder_bone))
            }
        };

        let mut side_distances = [None; 2];
        for (side, slot) in side_distances.iter_mut().enumerate() {
            let Some(ctrl_pos) = ctrl_positions[side] else {
                continue;
            };
            let outward_xz = if side == 0 {
                optical_right.scale(-1.0)
            } else {
                optical_right
            };
            if (ctrl_pos - neck_tail).project_xz().dot(outward_xz) < -0.05 {
                return Err(CommandError::Precondition(
                    "extend controller outward on its matching side",
                ));
            }
            let dist = ctrl_pos.distance(shoulder_pivot(side));
            if !dist.is_finite() {
                return Err(CommandError::Precondition(
                    "controller position is non-finite",
                ));
            }
            *slot = Some(dist);
        }

        let arm_total = match side_distances {
            [Some(dl), Some(dr)] => {
                if (dl - dr).abs() > MAX_BILATERAL_REACH_DIFF_M {
                    return Err(CommandError::Precondition(
                        "left and right controller distances differ; extend both arms equally",
                    ));
                }
                0.5 * (dl + dr)
            }
            [Some(d), None] | [None, Some(d)] => d,
            [None, None] => {
                return Err(CommandError::Precondition(
                    "at least one active wrist controller with position is required",
                ));
            }
        };
        if !(MIN_ARM_REACH_M..=MAX_ARM_REACH_M).contains(&arm_total) {
            return Err(CommandError::Precondition(
                "controller distance from shoulder is out of arm-length range; extend arms outward",
            ));
        }

        let cur_total = props.upper_arm + props.lower_arm;
        let default_ratio = dangofbt_domain::SkeletonProportions::DEFAULT.upper_arm
            / (dangofbt_domain::SkeletonProportions::DEFAULT.upper_arm
                + dangofbt_domain::SkeletonProportions::DEFAULT.lower_arm);
        let upper_ratio = if cur_total > 0.05 && props.upper_arm > 0.01 && props.lower_arm > 0.01 {
            (props.upper_arm / cur_total).clamp(0.30, 0.70)
        } else {
            default_ratio
        };
        let round_mm = |v: f32| (v * 1000.0).round() / 1000.0;
        let total_rounded = round_mm(arm_total);
        let next_upper = round_mm(total_rounded * upper_ratio).clamp(0.05, 1.50);
        let next_lower = round_mm((total_rounded - next_upper).max(0.05)).clamp(0.05, 1.50);
        let updates: [(Box<str>, f32); 2] = [
            ("UPPER_ARM".into(), next_upper),
            ("LOWER_ARM".into(), next_lower),
        ];
        self.cmd_set_bone_proportions(&updates, false, epoch, solver, sink)
    }

    pub(super) fn cmd_start_bvh_recording(
        &mut self,
        path: &Path,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.bvh_active {
            return Err(CommandError::Busy);
        }
        if path.as_os_str().is_empty() {
            return Err(CommandError::Precondition("BVH recording path is empty"));
        }
        let proportions = self.profiles.user.skeleton_proportions();
        sink.on_bvh_start(path, proportions)
            .map_err(CommandError::Precondition)?;
        self.bvh_active = true;
        sink.on_effect(EngineEffect::BvhRecordingStarted {
            path: path.to_path_buf(),
            proportions,
        });
        Ok(Change::Transient)
    }

    pub(super) fn cmd_stop_bvh_recording(
        &mut self,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if !std::mem::take(&mut self.bvh_active) {
            return Ok(Change::None);
        }
        sink.on_effect(EngineEffect::BvhRecordingStopped);
        Ok(Change::Transient)
    }

    pub(super) fn edit_profile(
        &mut self,
        ticket_id: NonZeroU64,
        scope: ProfileScope,
        mutation: ProfileMutation,
        name: &str,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        let user = matches!(scope, ProfileScope::User);
        let (active, exists) = match scope {
            ProfileScope::User => (
                &self.profiles.global.selected_user_profile,
                self.profiles.user_profiles.contains_key(name),
            ),
            ProfileScope::Settings => (
                &self.profiles.global.selected_settings_profile,
                self.profiles.settings_profiles.contains_key(name),
            ),
        };
        if name == active {
            return Err(CommandError::Precondition("profile is active"));
        }
        self.ensure_profile_idle(user, name)?;
        match mutation {
            ProfileMutation::Create if exists => {
                return Err(CommandError::Precondition("profile already exists"));
            }
            ProfileMutation::Delete if !exists => {
                return Err(CommandError::NotFound);
            }
            _ => {}
        }
        let owned: Box<str> = name.into();
        let (action, op) = match (scope, mutation) {
            (ProfileScope::Settings, ProfileMutation::Create) => (
                PendingProfileAction::CreateSettings(owned.clone()),
                ProfileEditOp::CreateSettings(owned),
            ),
            (ProfileScope::User, ProfileMutation::Create) => (
                PendingProfileAction::CreateUser(owned.clone()),
                ProfileEditOp::CreateUser(owned),
            ),
            (ProfileScope::Settings, ProfileMutation::Delete) => (
                PendingProfileAction::DeleteSettings(owned.clone()),
                ProfileEditOp::DeleteSettings(owned),
            ),
            (ProfileScope::User, ProfileMutation::Delete) => (
                PendingProfileAction::DeleteUser(owned.clone()),
                ProfileEditOp::DeleteUser(owned),
            ),
        };
        let edit = PendingProfileEdit {
            action,
            revision: self.changed(),
            preceding_save: self.revisions.save_revision,
        };
        self.profiles.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    pub(super) fn duplicate_profile(
        &mut self,
        ticket_id: NonZeroU64,
        user: bool,
        source: &str,
        name: &str,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.ensure_profile_idle(user, source)?;
        self.ensure_profile_idle(user, name)?;
        if self.profile_exists(user, name) {
            return Err(CommandError::Precondition("profile already exists"));
        }
        let owned_name: Box<str> = name.into();
        let (action, op) = if user {
            let profile = if source == self.profiles.global.selected_user_profile {
                self.profiles.user.clone()
            } else {
                self.profiles
                    .user_profiles
                    .get(source)
                    .cloned()
                    .ok_or(CommandError::NotFound)?
            };
            let boxed = Box::new(profile);
            (
                PendingProfileAction::DuplicateUser {
                    name: owned_name.clone(),
                    profile: boxed.clone(),
                },
                ProfileEditOp::DuplicateUser {
                    name: owned_name,
                    profile: boxed,
                },
            )
        } else {
            let profile = if source == self.profiles.global.selected_settings_profile {
                self.profiles.settings.clone()
            } else {
                self.profiles
                    .settings_profiles
                    .get(source)
                    .cloned()
                    .ok_or(CommandError::NotFound)?
            };
            let boxed = Box::new(profile);
            (
                PendingProfileAction::DuplicateSettings {
                    name: owned_name.clone(),
                    profile: boxed.clone(),
                },
                ProfileEditOp::DuplicateSettings {
                    name: owned_name,
                    profile: boxed,
                },
            )
        };
        let edit = PendingProfileEdit {
            action,
            revision: self.changed(),
            preceding_save: self.revisions.save_revision,
        };
        self.profiles.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    pub(super) fn rename_profile(
        &mut self,
        ticket_id: NonZeroU64,
        user: bool,
        old_name: &str,
        new_name: &str,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if !self.profile_exists(user, old_name) {
            return Err(CommandError::NotFound);
        }
        if old_name == new_name {
            return Ok(Change::None);
        }
        self.ensure_profile_idle(user, old_name)?;
        self.ensure_profile_idle(user, new_name)?;
        if self.profile_exists(user, new_name) {
            return Err(CommandError::Precondition("profile already exists"));
        }
        let owned_old: Box<str> = old_name.into();
        let owned_new: Box<str> = new_name.into();
        let (action, op) = if user {
            let is_active = old_name == self.profiles.global.selected_user_profile;
            let (active_global, active_profile) = if is_active {
                let mut next_global = self.profiles.global.clone();
                next_global.selected_user_profile = new_name.to_owned();
                (
                    Some(next_global),
                    Some(Box::new(self.profiles.user.clone())),
                )
            } else {
                (None, None)
            };
            (
                PendingProfileAction::RenameUser {
                    old_name: owned_old.clone(),
                    new_name: owned_new.clone(),
                    is_active,
                },
                ProfileEditOp::RenameUser {
                    old_name: owned_old,
                    new_name: owned_new,
                    active_global,
                    active_profile,
                },
            )
        } else {
            let is_active = old_name == self.profiles.global.selected_settings_profile;
            let (active_global, active_profile) = if is_active {
                let mut next_global = self.profiles.global.clone();
                next_global.selected_settings_profile = new_name.to_owned();
                (
                    Some(next_global),
                    Some(Box::new(self.profiles.settings.clone())),
                )
            } else {
                (None, None)
            };
            (
                PendingProfileAction::RenameSettings {
                    old_name: owned_old.clone(),
                    new_name: owned_new.clone(),
                    is_active,
                },
                ProfileEditOp::RenameSettings {
                    old_name: owned_old,
                    new_name: owned_new,
                    active_global,
                    active_profile,
                },
            )
        };
        let edit = PendingProfileEdit {
            action,
            revision: self.changed(),
            preceding_save: self.revisions.save_revision,
        };
        self.profiles.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    pub(super) fn profile_edited(
        &mut self,
        ticket_id: NonZeroU64,
        io_result: Result<(), crate::ProfileIoFailure>,
        sink: &mut impl EngineSink,
    ) {
        let Some(edit) = self.profiles.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = match io_result {
            Ok(()) => {
                let mut sync_persistent = false;
                match edit.action {
                    PendingProfileAction::CreateUser(name) => {
                        self.profiles
                            .user_profiles
                            .insert(name.into_string(), UserProfile::default());
                    }
                    PendingProfileAction::CreateSettings(name) => {
                        self.profiles
                            .settings_profiles
                            .insert(name.into_string(), SettingsProfile::default());
                    }
                    PendingProfileAction::DeleteUser(name) => {
                        self.profiles.user_profiles.remove(name.as_ref());
                    }
                    PendingProfileAction::DeleteSettings(name) => {
                        self.profiles.settings_profiles.remove(name.as_ref());
                    }
                    PendingProfileAction::DuplicateSettings { name, profile } => {
                        self.profiles
                            .settings_profiles
                            .insert(name.into_string(), *profile);
                    }
                    PendingProfileAction::DuplicateUser { name, profile } => {
                        self.profiles
                            .user_profiles
                            .insert(name.into_string(), *profile);
                    }
                    PendingProfileAction::RenameSettings {
                        old_name,
                        new_name,
                        is_active,
                    } => {
                        if is_active {
                            self.profiles.global.selected_settings_profile = new_name.into_string();
                            sync_persistent = true;
                        } else if let Some(profile) =
                            self.profiles.settings_profiles.remove(old_name.as_ref())
                        {
                            self.profiles
                                .settings_profiles
                                .insert(new_name.into_string(), profile);
                        }
                    }
                    PendingProfileAction::RenameUser {
                        old_name,
                        new_name,
                        is_active,
                    } => {
                        if is_active {
                            self.profiles.global.selected_user_profile = new_name.into_string();
                            sync_persistent = true;
                        } else if let Some(profile) =
                            self.profiles.user_profiles.remove(old_name.as_ref())
                        {
                            self.profiles
                                .user_profiles
                                .insert(new_name.into_string(), profile);
                        }
                    }
                    PendingProfileAction::ImportConfig(_) => {}
                }
                self.revisions.accepted_revision =
                    self.revisions.accepted_revision.max(edit.revision);
                if self.revisions.durable_revision >= edit.preceding_save {
                    self.revisions.durable_revision =
                        self.revisions.durable_revision.max(edit.revision);
                }
                self.changed();
                if sync_persistent {
                    sink.on_effect(EngineEffect::PersistentSynced {
                        snapshot: Box::new(PersistentSnapshot::from_profiles(
                            self.revisions.accepted_revision,
                            self.profiles.global.clone(),
                            self.profiles.settings.clone(),
                            self.profiles.user.clone(),
                            self.profiles.devices.clone(),
                        )),
                    });
                }
                Ok(CommandReceipt::Applied {
                    accepted_rev: edit.revision,
                })
            }
            Err(failure) => Err(CommandError::Precondition(failure.as_message())),
        };
        sink.on_effect(EngineEffect::CommandReply { ticket_id, result });
    }

    pub(in crate::world) fn schedule_save(
        &mut self,
        revision: Revision,
        sink: &mut impl EngineSink,
    ) {
        self.revisions.save_revision = revision;
        sink.on_effect(EngineEffect::ScheduleSave {
            revision,
            snapshot: PersistentSnapshot::from_profiles(
                revision,
                self.profiles.global.clone(),
                self.profiles.settings.clone(),
                self.profiles.user.clone(),
                self.profiles.devices.clone(),
            ),
        });
    }
}
