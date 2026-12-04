use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::num::NonZeroU64;

use slimevr_domain::{
    Bone, Command, CommandError, CommandReceipt, HardwareTrackerId, JobId, MonoTime, ProfileEpoch,
    ResetKind, Revision, Rotation, TrackerIdentity, TrackerKey, TransportOrigin, Vector,
};
use slimevr_solver::{
    ArmsMountingPose, AutoBoneFailure, HeightCalibrationStatus, JointConstraintMode,
    ResetAvailability, ResetLifecycle, ResetOptions, ResetTracker, SkeletonOptions, SkeletonSolver,
    StepMountingAlgorithm,
};
use slimevr_state::{
    ChecklistStep, MountingMethod, PersistentSnapshot, SettingsProfile, TrackingChecklist,
    UserProfile,
};

use super::{Mounting, TrackerMotion, World, configured_udp_disconnect, relaxed_pose};
use crate::{AsyncOutcome, EngineEffect, EngineSink, ImportedConfigPayload, ProfileEditOp};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    None,
    Transient,
    Persistent,
    JobStarted(JobId),
    AwaitingProfileIo,
}

impl Change {
    fn persistent(changed: bool) -> Self {
        if changed {
            Self::Persistent
        } else {
            Self::None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProfileScope {
    Settings,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProfileMutation {
    Create,
    Delete,
}

#[derive(Debug)]
enum PendingProfileAction {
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

#[derive(Debug)]
pub(super) struct PendingProfileEdit {
    action: PendingProfileAction,
    revision: Revision,
    preceding_save: Revision,
}

impl PendingProfileEdit {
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

fn default_manual_mounting(bone: Bone) -> Mounting {
    match bone {
        Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist | Bone::Hip => Mounting::IDENTITY,
        Bone::LeftLowerArm
        | Bone::LeftHand
        | Bone::LeftIndexProximal
        | Bone::LeftIndexIntermediate
        | Bone::LeftIndexDistal
        | Bone::LeftMiddleProximal
        | Bone::LeftMiddleIntermediate
        | Bone::LeftMiddleDistal
        | Bone::LeftRingProximal
        | Bone::LeftRingIntermediate
        | Bone::LeftRingDistal
        | Bone::LeftLittleProximal
        | Bone::LeftLittleIntermediate
        | Bone::LeftLittleDistal
        | Bone::LeftShoulder => Rotation::from_axis_angle(Vector::Y, FRAC_PI_2),
        Bone::RightLowerArm
        | Bone::RightHand
        | Bone::RightIndexProximal
        | Bone::RightIndexIntermediate
        | Bone::RightIndexDistal
        | Bone::RightMiddleProximal
        | Bone::RightMiddleIntermediate
        | Bone::RightMiddleDistal
        | Bone::RightRingProximal
        | Bone::RightRingIntermediate
        | Bone::RightRingDistal
        | Bone::RightLittleProximal
        | Bone::RightLittleIntermediate
        | Bone::RightLittleDistal
        | Bone::RightShoulder => Rotation::from_axis_angle(Vector::Y, -FRAC_PI_2),
        Bone::LeftUpperArm | Bone::LeftLowerLeg => {
            Rotation::from_axis_angle(Vector::Y, 3.0 * FRAC_PI_4)
        }
        Bone::RightUpperArm | Bone::RightLowerLeg => {
            Rotation::from_axis_angle(Vector::Y, -3.0 * FRAC_PI_4)
        }
        _ => Rotation::from_axis_angle(Vector::Y, PI),
    }
}

impl World {
    pub(crate) fn register_settings_profile(&mut self, id: String, profile: SettingsProfile) {
        if self.global.selected_settings_profile != id {
            self.settings_profiles.insert(id, profile);
        }
    }

    pub(crate) fn register_user_profile(&mut self, id: String, profile: UserProfile) {
        if self.global.selected_user_profile != id {
            self.user_profiles.insert(id, profile);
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
        let change = self.execute_command(at, ticket_id, command, solver, sink);
        if change == Ok(Change::AwaitingProfileIo) {
            return;
        }
        let result = change.map(|change| {
            if change == Change::None {
                return CommandReceipt::Unchanged {
                    current_rev: self.accepted_revision,
                };
            }
            self.accepted_revision = self.changed();
            if change == Change::Persistent {
                self.schedule_save(self.accepted_revision, sink);
            }
            if let Command::ForgetWifiDevice { mac_or_host } = command {
                sink.on_effect(EngineEffect::WifiDeviceForgotten {
                    mac_or_host: mac_or_host.clone(),
                });
            }
            if let Change::JobStarted(job) = change {
                return CommandReceipt::JobStarted {
                    job,
                    accepted_rev: self.accepted_revision,
                };
            }
            CommandReceipt::Applied {
                accepted_rev: self.accepted_revision,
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
            Command::AssignTracker {
                tracker,
                epoch,
                bone,
            } => {
                self.check_epoch(*epoch)?;
                let prev_bone = self
                    .trackers
                    .get(*tracker)
                    .and_then(|row| row.assigned_bone);
                let prev_head_owner = self.trackers.assigned_to(Bone::Head);
                let change = self.assign(*tracker, *bone, solver)?;
                if *bone == Some(Bone::Head) {
                    self.manually_unassigned_head.remove(tracker);
                    if let Some(displaced) = prev_head_owner
                        && displaced != *tracker
                    {
                        self.manually_unassigned_head.insert(displaced);
                    }
                } else if prev_bone == Some(Bone::Head) {
                    self.manually_unassigned_head.insert(*tracker);
                    self.try_restore_head(solver);
                }
                if change != Change::None {
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(change)
            }
            Command::ResetTrackerAssignments { epoch } => {
                let change = self.reset_tracker_assignments(*epoch, solver)?;
                self.manually_unassigned_head.clear();
                if change != Change::None {
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(change)
            }
            Command::ManualMounting { tracker, mounting } => {
                let change = self.mount_manually(*tracker, *mounting, solver)?;
                if change != Change::None {
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(change)
            }
            Command::ManualMountingAtEpoch {
                tracker,
                epoch,
                mounting,
            } => {
                self.check_epoch(*epoch)?;
                let change = self.mount_manually(*tracker, *mounting, solver)?;
                if change != Change::None {
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(change)
            }
            Command::RecenterMocap => {
                solver.recenter_mocap();
                Ok(Change::Transient)
            }
            Command::ForgetDevice { hardware_id } => self.forget_device(hardware_id, solver),
            Command::AllowWifiDevice { mac_or_host } => {
                Ok(if self.devices.allow_udp_device(mac_or_host) {
                    Change::Persistent
                } else {
                    Change::None
                })
            }
            Command::ForgetWifiDevice { mac_or_host } => {
                self.forget_wifi_device(mac_or_host, solver)
            }
            Command::RenameDongle { id, name } => {
                let current = self.devices.dongles.get(id.as_ref());
                if current.is_none() && !self.dongles.iter().any(|row| row.id.0 == *id) {
                    return Err(CommandError::NotFound);
                }
                if current.and_then(|config| config.custom_name.as_deref()) == name.as_deref() {
                    return Ok(Change::None);
                }
                self.devices
                    .dongles
                    .entry(id.to_string())
                    .or_default()
                    .custom_name = name.as_deref().map(str::to_owned);
                Ok(Change::Persistent)
            }
            Command::RenameTracker { id, name } => {
                let config = if let Some(config) = self.devices.trackers.get_mut(id.as_ref()) {
                    config
                } else {
                    let hardware_id = id.parse().map_err(|_| CommandError::NotFound)?;
                    if self.trackers.by_hardware_id(&hardware_id).is_none() {
                        return Err(CommandError::NotFound);
                    }
                    if name.is_none() {
                        return Ok(Change::None);
                    }
                    self.devices
                        .trackers
                        .entry(hardware_id.to_string())
                        .or_default()
                };
                if config.custom_name.as_deref() == name.as_deref() {
                    return Ok(Change::None);
                }
                config.custom_name = name.as_deref().map(str::to_owned);
                Ok(Change::Persistent)
            }
            Command::SetTrackerMagnetometer { id, enabled } => {
                if let Some(config) = self.devices.trackers.get_mut(id.as_ref()) {
                    if config.mag_enabled == Some(*enabled) {
                        return Ok(Change::None);
                    }
                    config.mag_enabled = Some(*enabled);
                } else {
                    let hardware_id = id.parse().map_err(|_| CommandError::NotFound)?;
                    if self.trackers.by_hardware_id(&hardware_id).is_none() {
                        return Err(CommandError::NotFound);
                    }
                    self.devices
                        .trackers
                        .entry(hardware_id.to_string())
                        .or_default()
                        .mag_enabled = Some(*enabled);
                }
                Ok(Change::Persistent)
            }
            Command::SetTrackerBoneOffset {
                tracker,
                epoch,
                bone,
                offset,
            } => {
                self.check_epoch(*epoch)?;
                if !offset.iter().all(|v| v.is_finite()) {
                    return Err(CommandError::Precondition("invalid bone offset"));
                }
                let row = self.trackers.get(*tracker).ok_or(CommandError::NotFound)?;
                let assigned_bone = row.assigned_bone;
                let identity = row.identity.clone();
                let mut changed = false;
                let mut updated_pos = None;
                if let Some(input) = self.inputs.get_mut(tracker)
                    && input.bone_offsets.get(bone).copied() != Some(*offset)
                {
                    input.bone_offsets.insert(*bone, *offset);
                    input.position = input.effective_position(assigned_bone);
                    updated_pos = input.position.map(|(_, p)| p.0);
                    changed = true;
                }
                if changed {
                    let revision = self.changed();
                    if let Some(telemetry) = self.trackers.telemetry_mut(*tracker) {
                        *telemetry.position_m = updated_pos;
                        *telemetry.row_revision = revision;
                    }
                    if assigned_bone == Some(*bone) {
                        self.sync_bone(assigned_bone, solver);
                        self.invalidate_autobone(
                            AutoBoneFailure::InterruptedByConfigChange,
                            false,
                            sink,
                        );
                    }
                }
                let durable = match identity {
                    TrackerIdentity::Persistent(id) => {
                        let entry = self.devices.trackers.entry(id.to_string()).or_default();
                        if entry.bone_offsets.get(bone).copied() == Some(*offset) {
                            false
                        } else {
                            entry.bone_offsets.insert(*bone, *offset);
                            true
                        }
                    }
                    TrackerIdentity::Ephemeral { .. } => false,
                };
                Ok(if durable {
                    Change::Persistent
                } else if changed {
                    Change::Transient
                } else {
                    Change::None
                })
            }
            Command::SetEngineSetting { key, json } => {
                if !self.settings.set_ui_value_json(key, json).map_err(|_| {
                    CommandError::Precondition("unknown setting or invalid setting value")
                })? {
                    return Ok(Change::None);
                }
                self.topology_dirty |= key.as_ref() == "automaticRouting"
                    || key.starts_with("driver")
                    || key.starts_with("vrc")
                    || key.starts_with("vmc");
                self.apply_settings(at, solver);
                if matches!(
                    key.as_ref(),
                    "spineCurvature"
                        | "imputeSpineFromUpperToLower"
                        | "enforceConstraints"
                        | "constraintMode"
                ) || key.starts_with("stayAligned")
                {
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(Change::Persistent)
            }
            Command::SetBoneRouting {
                bones,
                output,
                enabled,
                epoch,
            } => {
                self.check_epoch(*epoch)?;
                let changed = self.settings.set_manual_routing(bones, *output, *enabled);
                self.topology_dirty |= changed;
                Ok(Change::persistent(changed))
            }
            Command::SetKeybind {
                id,
                binding,
                delay_secs,
            } => {
                let changed = self
                    .settings
                    .set_keybind(id, binding, *delay_secs)
                    .map_err(|_| CommandError::Precondition("unknown keybind or invalid delay"))?;
                Ok(Change::persistent(changed))
            }
            Command::SetVmcVrmJson { vrm_json, epoch } => {
                self.check_epoch(*epoch)?;
                if self.settings.vmc_vrm_json() == vrm_json.as_deref() {
                    return Ok(Change::None);
                }
                self.settings
                    .set_vmc_vrm_json(vrm_json.as_deref().map(str::to_owned));
                Ok(Change::Persistent)
            }
            Command::SetVrcWarningMuted { id, muted } => Ok(Change::persistent(
                self.settings.set_vrc_warning_muted(id, *muted),
            )),
            Command::SetChecklistMuted { step, muted } => {
                let known = ChecklistStep::ALL
                    .into_iter()
                    .find(|s| s.name() == step.as_ref());
                // These SolarXR checks are evaluated by platform integrations, not by the solver.
                if known.is_none()
                    && !matches!(
                        step.as_ref(),
                        "STEAMVR_DISCONNECTED" | "STANDABLE_INSTALLED" | "FIRMWARE_UPDATE"
                    )
                {
                    return Err(CommandError::NotFound);
                }
                if self.settings.checklist_step_muted(step) == *muted {
                    return Ok(Change::None);
                }
                if !muted {
                    self.settings.unmute_checklist_step(step);
                } else if let Some(known) = known {
                    TrackingChecklist::mute_persistently(&mut self.settings, known);
                    if !self.settings.checklist_step_muted(step) {
                        return Err(CommandError::Precondition("checklist step cannot be muted"));
                    }
                } else {
                    self.settings.mute_checklist_step(step);
                }
                Ok(Change::Persistent)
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
            Command::Reset(kind) => {
                if matches!(kind, ResetKind::MountingStep) {
                    if self.autobone_busy() {
                        return Err(CommandError::Busy);
                    }
                    self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
                }
                let change = self.reset(at, kind, solver)?;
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
            Command::SetPauseTracking(paused) => {
                if self.paused == *paused {
                    return Ok(Change::None);
                }
                self.paused = *paused;
                solver.set_paused(*paused);
                if *paused {
                    self.invalidate_autobone(AutoBoneFailure::InterruptedByPause, true, sink);
                } else {
                    solver.reset_filters();
                    for bone in Bone::ALL {
                        if !matches!(bone, Bone::Head | Bone::Neck) {
                            self.sync_bone(Some(bone), solver);
                        }
                    }
                }
                Ok(Change::Transient)
            }
            Command::SetTapSetupMode(enabled) => {
                self.tap_detector.set_setup_mode(*enabled);
                Ok(Change::Transient)
            }
            Command::SwitchSettingsProfile(id) => {
                if self.global.selected_settings_profile == id.as_ref() {
                    return Ok(Change::None);
                }
                self.ensure_profile_idle(false, &self.global.selected_settings_profile)?;
                self.ensure_profile_idle(false, id)?;
                let next = self
                    .settings_profiles
                    .remove(id.as_ref())
                    .ok_or(CommandError::NotFound)?;
                let current = std::mem::replace(&mut self.settings, next);
                let old =
                    std::mem::replace(&mut self.global.selected_settings_profile, id.to_string());
                self.epoch.0 += 1;
                self.topology_dirty = true;
                self.apply_settings(at, solver);
                self.settings_profiles.insert(old, current);
                self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
                Ok(Change::Persistent)
            }
            Command::SwitchUserProfile(id) => {
                if self.global.selected_user_profile == id.as_ref() {
                    return Ok(Change::None);
                }
                self.ensure_profile_idle(true, &self.global.selected_user_profile)?;
                self.ensure_profile_idle(true, id)?;
                let next = self
                    .user_profiles
                    .remove(id.as_ref())
                    .ok_or(CommandError::NotFound)?;
                let current = std::mem::replace(&mut self.user, next);
                let old = std::mem::replace(&mut self.global.selected_user_profile, id.to_string());
                self.user_profiles.insert(old, current);
                self.epoch.0 += 1;
                self.resets.cancel();
                self.height.cancel();
                self.height_in_progress = false;
                self.cancel_recording(sink);
                self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
                self.relaxed = relaxed_pose::configured(&self.user);
                solver.set_proportions(self.user.skeleton_proportions());
                solver.reset_filters();
                Ok(Change::Persistent)
            }
            Command::SetErrorReportingConsent { allowed } => {
                let next = if *allowed { "ALLOWED" } else { "DENIED" };
                if self.global.error_reporting.consent == next {
                    return Ok(Change::None);
                }
                self.global.error_reporting.consent = next.to_owned();
                self.global.error_reporting.consent_version =
                    self.global.error_reporting.consent_version.max(1);
                Ok(Change::Persistent)
            }
            Command::ResetSettings => {
                self.ensure_profile_idle(false, &self.global.selected_settings_profile)?;
                self.ensure_profile_idle(true, &self.global.selected_user_profile)?;
                let default_name = "default";
                if self.global.selected_settings_profile != default_name {
                    let prev_settings = std::mem::take(&mut self.settings);
                    let old_name = std::mem::replace(
                        &mut self.global.selected_settings_profile,
                        default_name.to_owned(),
                    );
                    self.settings_profiles.insert(old_name, prev_settings);
                    self.settings_profiles.remove(default_name);
                } else {
                    self.settings = SettingsProfile::default();
                }
                if self.global.selected_user_profile != default_name {
                    let prev_user = std::mem::take(&mut self.user);
                    let old_name = std::mem::replace(
                        &mut self.global.selected_user_profile,
                        default_name.to_owned(),
                    );
                    self.user_profiles.insert(old_name, prev_user);
                    self.user_profiles.remove(default_name);
                } else {
                    self.user = UserProfile::default();
                }
                self.epoch.0 += 1;
                self.topology_dirty = true;
                self.resets.cancel();
                self.height.cancel();
                self.height_in_progress = false;
                self.cancel_recording(sink);
                self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
                self.relaxed = relaxed_pose::configured(&self.user);
                self.apply_settings(at, solver);
                solver.set_proportions(self.user.skeleton_proportions());
                solver.reset_filters();
                Ok(Change::Persistent)
            }
            Command::SetUserEyeHeight {
                eye_height_metres,
                epoch,
            } => {
                self.check_epoch(*epoch)?;
                let before_height = self.user.user_height;
                let before_proportions = self.user.proportions.clone();
                self.user
                    .set_user_height(*eye_height_metres)
                    .map_err(|_| CommandError::Precondition("invalid eye height"))?;
                let changed = before_height != self.user.user_height
                    || before_proportions != self.user.proportions;
                if changed {
                    solver.set_proportions(self.user.skeleton_proportions());
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(Change::persistent(changed))
            }
            Command::SetBoneProportions {
                updates,
                reset_to_defaults,
                epoch,
            } => {
                self.check_epoch(*epoch)?;
                let changed = self
                    .user
                    .set_proportions_iter(
                        updates.iter().map(|(key, value)| (key.as_ref(), *value)),
                        *reset_to_defaults,
                    )
                    .map_err(|_| {
                        CommandError::Precondition("unknown proportion or invalid length")
                    })?;
                if changed {
                    solver.set_proportions(self.user.skeleton_proportions());
                    self.invalidate_autobone(
                        AutoBoneFailure::InterruptedByConfigChange,
                        false,
                        sink,
                    );
                }
                Ok(Change::persistent(changed))
            }
            Command::SetStayAlignedPoseEnabled { pose, enabled } => {
                let changed = self
                    .user
                    .set_stay_aligned_pose_enabled(pose.config_key(), *enabled)
                    .map_err(|_| {
                        CommandError::Precondition("record this relaxed pose before enabling it")
                    })?;
                if changed {
                    self.relaxed = relaxed_pose::configured(&self.user);
                }
                Ok(Change::persistent(changed))
            }
            Command::ResetStayAlignedPose { pose } => {
                let changed = self.user.reset_stay_aligned_pose(pose.config_key());
                if changed {
                    self.relaxed = relaxed_pose::configured(&self.user);
                }
                Ok(Change::persistent(changed))
            }
            Command::CancelStayAlignedPoseRecording => Ok(if self.cancel_recording(sink) {
                Change::Transient
            } else {
                Change::None
            }),
            Command::ClearConnectionEvents => {
                self.connection_health.clear(at);
                Ok(Change::Transient)
            }
            Command::CancelStepMounting => {
                if self.resets.lifecycle() != ResetLifecycle::Running {
                    return Ok(Change::None);
                }
                self.resets.cancel();
                Ok(Change::Transient)
            }
            Command::StartHeightCalibration => {
                if self.height_in_progress || self.autobone_busy() {
                    return Err(CommandError::Busy);
                }
                self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
                self.height.start(at);
                self.height_in_progress = true;
                Ok(Change::Transient)
            }
            Command::CancelHeightCalibration => {
                if !self.height_in_progress {
                    return Ok(Change::None);
                }
                self.height.cancel();
                self.height_in_progress = false;
                Ok(Change::Transient)
            }
            Command::StayAlignedRecordPose { pose } => {
                self.start_recording(at, *pose, sink)?;
                Ok(Change::Transient)
            }
            Command::StartBvhRecording { path } => {
                if self.bvh_active {
                    return Err(CommandError::Busy);
                }
                if path.as_os_str().is_empty() {
                    return Err(CommandError::Precondition("BVH recording path is empty"));
                }
                let proportions = self.user.skeleton_proportions();
                sink.on_bvh_start(path, proportions)
                    .map_err(CommandError::Precondition)?;
                self.bvh_active = true;
                sink.on_effect(EngineEffect::BvhRecordingStarted {
                    path: path.clone(),
                    proportions,
                });
                Ok(Change::Transient)
            }
            Command::StopBvhRecording => {
                if !std::mem::take(&mut self.bvh_active) {
                    return Ok(Change::None);
                }
                sink.on_effect(EngineEffect::BvhRecordingStopped);
                Ok(Change::Transient)
            }
            Command::AutoBone(autobone_cmd) => {
                self.execute_autobone_command(at, ticket_id, *autobone_cmd, solver, sink)
            }
        }
    }

    pub(crate) fn apply_settings(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        let settings = &self.settings;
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
            knee_valgus_standing_deg: settings.knee_valgus_standing_deg(),
            knee_valgus_bent_deg: settings.knee_valgus_bent_deg(),
        };
        self.resets.options = ResetOptions {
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
            step_mounting_algorithm: if settings
                .step_mounting_algorithm()
                .eq_ignore_ascii_case("classic")
            {
                StepMountingAlgorithm::Classic
            } else {
                StepMountingAlgorithm::Enhanced
            },
            auto_lying_yaw_reset: settings.auto_lying_yaw_reset(),
        };
        let stay_aligned = settings.stay_aligned_enabled();
        self.stay_aligned_pause_not_upright =
            settings.stay_aligned_pause_centering_when_not_upright();
        let disconnect_after = configured_udp_disconnect(settings);
        if disconnect_after != self.udp_disconnect_after {
            self.udp_disconnect_after = disconnect_after;
            self.expire(at, solver);
        }
        if stay_aligned != self.stay_aligned_enabled {
            self.stay_aligned_enabled = stay_aligned;
            self.refresh_stay_aligned(solver);
        }
        self.recompute_fallback(solver);
    }

    pub(super) fn check_epoch(&self, epoch: ProfileEpoch) -> Result<(), CommandError> {
        if epoch == self.epoch {
            Ok(())
        } else {
            Err(CommandError::StaleEpoch)
        }
    }

    fn ensure_profile_idle(&self, user: bool, name: &str) -> Result<(), CommandError> {
        if self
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
            name == self.global.selected_user_profile || self.user_profiles.contains_key(name)
        } else {
            name == self.global.selected_settings_profile
                || self.settings_profiles.contains_key(name)
        }
    }

    fn edit_profile(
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
                &self.global.selected_user_profile,
                self.user_profiles.contains_key(name),
            ),
            ProfileScope::Settings => (
                &self.global.selected_settings_profile,
                self.settings_profiles.contains_key(name),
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
            preceding_save: self.save_revision,
        };
        self.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    fn duplicate_profile(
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
            let profile = if source == self.global.selected_user_profile {
                self.user.clone()
            } else {
                self.user_profiles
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
            let profile = if source == self.global.selected_settings_profile {
                self.settings.clone()
            } else {
                self.settings_profiles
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
            preceding_save: self.save_revision,
        };
        self.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    fn rename_profile(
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
            let is_active = old_name == self.global.selected_user_profile;
            let (active_global, active_profile) = if is_active {
                let mut next_global = self.global.clone();
                next_global.selected_user_profile = new_name.to_owned();
                (Some(next_global), Some(Box::new(self.user.clone())))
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
            let is_active = old_name == self.global.selected_settings_profile;
            let (active_global, active_profile) = if is_active {
                let mut next_global = self.global.clone();
                next_global.selected_settings_profile = new_name.to_owned();
                (Some(next_global), Some(Box::new(self.settings.clone())))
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
            preceding_save: self.save_revision,
        };
        self.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile { ticket_id, op });
        Ok(Change::AwaitingProfileIo)
    }

    fn profile_edited(
        &mut self,
        ticket_id: NonZeroU64,
        io_result: Result<(), crate::ProfileIoFailure>,
        sink: &mut impl EngineSink,
    ) {
        let Some(edit) = self.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = match io_result {
            Ok(()) => {
                let mut sync_persistent = false;
                match edit.action {
                    PendingProfileAction::CreateUser(name) => {
                        self.user_profiles
                            .insert(name.into_string(), UserProfile::default());
                    }
                    PendingProfileAction::CreateSettings(name) => {
                        self.settings_profiles
                            .insert(name.into_string(), SettingsProfile::default());
                    }
                    PendingProfileAction::DeleteUser(name) => {
                        self.user_profiles.remove(name.as_ref());
                    }
                    PendingProfileAction::DeleteSettings(name) => {
                        self.settings_profiles.remove(name.as_ref());
                    }
                    PendingProfileAction::DuplicateSettings { name, profile } => {
                        self.settings_profiles.insert(name.into_string(), *profile);
                    }
                    PendingProfileAction::DuplicateUser { name, profile } => {
                        self.user_profiles.insert(name.into_string(), *profile);
                    }
                    PendingProfileAction::RenameSettings {
                        old_name,
                        new_name,
                        is_active,
                    } => {
                        if is_active {
                            self.global.selected_settings_profile = new_name.into_string();
                            sync_persistent = true;
                        } else if let Some(profile) =
                            self.settings_profiles.remove(old_name.as_ref())
                        {
                            self.settings_profiles
                                .insert(new_name.into_string(), profile);
                        }
                    }
                    PendingProfileAction::RenameUser {
                        old_name,
                        new_name,
                        is_active,
                    } => {
                        if is_active {
                            self.global.selected_user_profile = new_name.into_string();
                            sync_persistent = true;
                        } else if let Some(profile) = self.user_profiles.remove(old_name.as_ref()) {
                            self.user_profiles.insert(new_name.into_string(), profile);
                        }
                    }
                    PendingProfileAction::ImportConfig(_) => {}
                }
                self.accepted_revision = self.accepted_revision.max(edit.revision);
                if self.durable_revision >= edit.preceding_save {
                    self.durable_revision = self.durable_revision.max(edit.revision);
                }
                self.changed();
                if sync_persistent {
                    sink.on_effect(EngineEffect::PersistentSynced {
                        snapshot: Box::new(PersistentSnapshot::from_profiles(
                            self.accepted_revision,
                            self.global.clone(),
                            self.settings.clone(),
                            self.user.clone(),
                            self.devices.clone(),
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

    /// Stages an imported configuration bundle for atomic disk persistence before mutating `World`.
    pub(crate) fn handle_import_config(
        &mut self,
        ticket_id: NonZeroU64,
        payload: &ImportedConfigPayload,
        sink: &mut impl EngineSink,
    ) {
        let revision = Revision(self.overview_revision.0.max(self.accepted_revision.0) + 1);
        let snapshot = Box::new(PersistentSnapshot::from_profiles(
            revision,
            payload.global.clone(),
            payload.active_settings.clone(),
            payload.active_user.clone(),
            payload.devices.clone(),
        ));
        self.profile_edits.insert(
            ticket_id,
            PendingProfileEdit {
                action: PendingProfileAction::ImportConfig(Box::new(payload.clone())),
                revision,
                preceding_save: self.save_revision,
            },
        );
        sink.on_effect(EngineEffect::ImportConfig {
            ticket_id,
            snapshot,
            extra_settings_profiles: payload.extra_settings_profiles.clone(),
            extra_user_profiles: payload.extra_user_profiles.clone(),
        });
    }

    /// Finalizes a pending [`WorldInput::ImportConfig`] operation after disk persistence finishes.
    pub(crate) fn handle_config_imported(
        &mut self,
        at: MonoTime,
        ticket_id: NonZeroU64,
        ok: bool,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let Some(edit) = self.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = if ok {
            let PendingProfileAction::ImportConfig(payload) = edit.action else {
                return;
            };
            let prev_global = std::mem::replace(&mut self.global, payload.global);
            let prev_settings = std::mem::replace(&mut self.settings, payload.active_settings);
            let prev_user = std::mem::replace(&mut self.user, payload.active_user);
            self.devices = payload.devices;

            if prev_global.selected_settings_profile != self.global.selected_settings_profile {
                self.settings_profiles
                    .insert(prev_global.selected_settings_profile, prev_settings);
            }
            if prev_global.selected_user_profile != self.global.selected_user_profile {
                self.user_profiles
                    .insert(prev_global.selected_user_profile, prev_user);
            }

            for (name, profile) in payload.extra_settings_profiles {
                if name != self.global.selected_settings_profile {
                    self.settings_profiles.insert(name, profile);
                }
            }
            self.settings_profiles
                .remove(&self.global.selected_settings_profile);

            for (name, profile) in payload.extra_user_profiles {
                if name != self.global.selected_user_profile {
                    self.user_profiles.insert(name, profile);
                }
            }
            self.user_profiles
                .remove(&self.global.selected_user_profile);

            self.epoch.0 += 1;
            self.topology_dirty = true;
            self.resets.cancel();
            self.height.cancel();
            self.height_in_progress = false;
            self.cancel_recording(sink);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
            self.relaxed = relaxed_pose::configured(&self.user);
            self.apply_settings(at, solver);
            solver.set_proportions(self.user.skeleton_proportions());
            solver.reset_filters();

            let revision = self.changed();
            self.accepted_revision = self.accepted_revision.max(revision).max(edit.revision);
            self.save_revision = self.save_revision.max(self.accepted_revision);
            if self.durable_revision >= edit.preceding_save {
                self.durable_revision = self.durable_revision.max(self.accepted_revision);
            }

            let tracker_rows: Vec<_> = self
                .trackers
                .iter()
                .map(|row| {
                    let origin = self.trackers.facts(row.key).map(|facts| facts.origin);
                    (
                        row.key,
                        row.identity.clone(),
                        row.hardware.clone(),
                        origin,
                        row.assigned_bone,
                    )
                })
                .collect();
            let save_mounting = self.settings.save_mounting_reset();
            for (key, identity, hardware, origin, prev_bone) in tracker_rows {
                let config = match &identity {
                    TrackerIdentity::Persistent(id) => self.devices.tracker(id),
                    TrackerIdentity::Ephemeral { .. } => None,
                };
                if let Some(config) = config {
                    let intended = hardware.as_deref().and_then(|meta| meta.intended_role);
                    let target_bone = config.body_part.or(match origin {
                        Some(
                            TransportOrigin::Driver
                            | TransportOrigin::VrChatOsc
                            | TransportOrigin::Vmc,
                        ) => intended,
                        _ => None,
                    });
                    if prev_bone != target_bone {
                        let _ = self
                            .trackers
                            .assign(key, target_bone, self.accepted_revision);
                    }
                    let mounting = Mounting::try_from_xyzw(config.mounting_orientation)
                        .unwrap_or(Mounting::IDENTITY);
                    let saved_alignment = config
                        .mounting_reset_orientation
                        .filter(|_| save_mounting)
                        .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
                    let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
                    if let Some(input) = self.inputs.get_mut(&key) {
                        input.sync_reliable_reference(assigned);
                        input.manual_mounting = mounting;
                        let alignment = saved_alignment.unwrap_or_else(|| mounting.into_space());
                        input.calibration.heading_alignment = alignment;
                        if input.position.is_some() {
                            input.calibration.heading_correction = alignment;
                        }
                        input.yaw_smoothing = None;
                        input.bone_offsets.clear();
                        if let Some(meta) = hardware.as_deref()
                            && let (Some(role), Some(offset)) =
                                (meta.intended_role, meta.intended_bone_offset)
                        {
                            input.bone_offsets.insert(role, offset);
                        }
                        for (&bone, &offset) in &config.bone_offsets {
                            input.bone_offsets.insert(bone, offset);
                        }
                    }
                    self.invalidate_stay_aligned(key);
                    let mut updated_pos = None;
                    let mut has_raw_pos = false;
                    if let Some(input) = self.inputs.get_mut(&key) {
                        has_raw_pos = input.raw_position.is_some();
                        input.position = input.effective_position(assigned);
                        updated_pos = input.position.map(|(_, p)| p.0);
                    }
                    if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                        if has_raw_pos {
                            *telemetry.position_m = updated_pos;
                        }
                        *telemetry.row_revision = self.accepted_revision;
                    }
                    if saved_alignment.is_some() {
                        let _ = self
                            .trackers
                            .complete_mounting_reset(key, MountingMethod::Pose);
                    }
                }
            }
            for bone in Bone::ALL {
                self.sync_bone(Some(bone), solver);
            }

            let snapshot = Box::new(PersistentSnapshot::from_profiles(
                self.accepted_revision,
                self.global.clone(),
                self.settings.clone(),
                self.user.clone(),
                self.devices.clone(),
            ));
            sink.on_effect(EngineEffect::PersistentSynced { snapshot });
            Ok(CommandReceipt::Applied {
                accepted_rev: self.accepted_revision,
            })
        } else {
            Err(CommandError::Precondition(
                "imported config could not be saved to disk",
            ))
        };
        sink.on_effect(EngineEffect::CommandReply { ticket_id, result });
    }

    fn assign(
        &mut self,
        tracker: TrackerKey,
        bone: Option<Bone>,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let prev = self
            .trackers
            .get(tracker)
            .ok_or(CommandError::NotFound)?
            .assigned_bone;
        if prev == bone {
            return Ok(Change::None);
        }
        let revision = self.changed();
        let displaced = self
            .trackers
            .assign(tracker, bone, revision)
            .expect("assignment target is registered");
        let mut durable = false;
        for (key, role) in std::iter::once((tracker, bone)).chain(displaced.map(|key| (key, None)))
        {
            let default_mounting = role.and_then(|bone| {
                self.trackers
                    .calibration(key)
                    .filter(|cal| cal.last_mounting_method == MountingMethod::Manual)
                    .map(|_| default_manual_mounting(bone))
            });
            if let Some(mounting) = default_mounting {
                if let Some(input) = self.inputs.get_mut(&key) {
                    let alignment = mounting.into_space();
                    input.manual_mounting = mounting;
                    input.calibration.heading_alignment = alignment;
                    if input.position.is_some() {
                        input.calibration.heading_correction = alignment;
                    }
                    input.yaw_smoothing = None;
                }
                self.invalidate_stay_aligned(key);
            }
            if let Some(input) = self.inputs.get_mut(&key) {
                input.sync_reliable_reference(role);
                input.clear_last_sent();
                input.position = input.effective_position(role);
            }
            let row = self
                .trackers
                .get(key)
                .expect("assigned or displaced tracker remains registered");
            if let TrackerIdentity::Persistent(id) = &row.identity {
                self.devices.set_assignment(id, role);
                if let Some(mounting) = default_mounting {
                    self.devices.set_mounting(id, mounting);
                }
                durable = true;
            }
        }
        self.recompute_fallback(solver);
        self.sync_bone(prev, solver);
        self.sync_bone(bone, solver);
        self.topology_dirty = true;
        Ok(if durable {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn reset_tracker_assignments(
        &mut self,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let mut assigned_keys = Vec::new();
        let mut intended: [Option<(TrackerKey, bool)>; slimevr_domain::BONE_COUNT] =
            [None; slimevr_domain::BONE_COUNT];
        for row in self.trackers.iter() {
            if row.assigned_bone.is_some() {
                assigned_keys.push(row.key);
            }
            let intended_bone = self
                .trackers
                .facts(row.key)
                .and_then(|facts| facts.intended_bone)
                .or_else(|| row.hardware.as_deref().and_then(|meta| meta.intended_role));
            if let Some(bone) = intended_bone {
                let present = row.status.is_present();
                let slot = &mut intended[bone.index()];
                match *slot {
                    None => *slot = Some((row.key, present)),
                    Some((_, false)) if present => *slot = Some((row.key, true)),
                    _ => {}
                }
            }
        }
        let mut change = Change::None;
        let mut merge = |next: Change| {
            change = match (change, next) {
                (Change::Persistent, _) | (_, Change::Persistent) => Change::Persistent,
                (Change::Transient, _) | (_, Change::Transient) => Change::Transient,
                _ => change,
            };
        };
        for key in assigned_keys {
            merge(self.assign(key, None, solver)?);
        }
        for bone in Bone::ALL {
            if let Some((key, _)) = intended[bone.index()] {
                merge(self.assign(key, Some(bone), solver)?);
            }
        }
        Ok(change)
    }

    fn mount_manually(
        &mut self,
        tracker: TrackerKey,
        mounting: Mounting,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let bone = row.assigned_bone;
        let identity = row.identity.clone();
        let cal = self
            .trackers
            .calibration(tracker)
            .ok_or(CommandError::NotFound)?;
        let alignment = mounting.into_space();
        if let Some(input) = self.inputs.get_mut(&tracker) {
            if input.manual_mounting == mounting
                && input.calibration.heading_alignment == alignment
                && !cal.needs_mounting_reset
                && cal.last_mounting_method == MountingMethod::Manual
            {
                return Ok(Change::None);
            }
            input.manual_mounting = mounting;
            input.calibration.heading_alignment = alignment;
            if input.position.is_some() {
                input.calibration.heading_correction = alignment;
            }
            input.yaw_smoothing = None;
            self.invalidate_stay_aligned(tracker);
            if let Some(input) = self.inputs.get_mut(&tracker) {
                input.position = input.effective_position(bone);
            }
        } else if !matches!(identity, TrackerIdentity::Persistent(_)) {
            return Err(CommandError::NotFound);
        }
        let change = if let TrackerIdentity::Persistent(id) = &identity {
            self.devices.set_mounting(id, mounting);
            Change::Persistent
        } else {
            Change::Transient
        };
        self.trackers
            .complete_mounting_reset(tracker, MountingMethod::Manual)
            .expect("mounting target is registered");
        self.sync_bone(bone, solver);
        Ok(change)
    }

    fn forget_device(
        &mut self,
        hardware_id: &HardwareTrackerId,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let durable = self.devices.forget_tracker(hardware_id);
        if let Some(key) = self.trackers.by_hardware_id(hardware_id) {
            let session = self.inputs.get(&key).map(|input| input.channel.session);
            self.detach(key, true, solver);
            if let Some(session) = session {
                self.update_session_dongle(session);
            }
        } else if !durable {
            return Err(CommandError::NotFound);
        }
        Ok(if durable {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn forget_wifi_device(
        &mut self,
        device: &str,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let before = self.devices.trackers.len();
        self.devices.trackers.retain(|id, _| {
            !id.strip_prefix("udp:")
                .and_then(|rest| rest.rsplit_once(':'))
                .is_some_and(|(host, _)| host.eq_ignore_ascii_case(device))
        });
        let mut durable = self.devices.trackers.len() != before;
        let allowed = self.devices.allowed_udp_devices.len();
        self.devices
            .allowed_udp_devices
            .retain(|id| !id.eq_ignore_ascii_case(device));
        durable |= self.devices.allowed_udp_devices.len() != allowed;
        let keys: Vec<_> = self
            .trackers
            .iter()
            .filter_map(|row| {
                matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host, ..
            }) if device_mac_or_host.eq_ignore_ascii_case(device))
                .then_some(row.key)
            })
            .collect();
        if keys.is_empty() && !durable {
            return Err(CommandError::NotFound);
        }
        for key in keys {
            self.detach(key, true, solver);
        }
        Ok(if durable {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn reset(
        &mut self,
        at: MonoTime,
        kind: &ResetKind,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        if matches!(kind, ResetKind::ClearMounting) {
            self.resets.apply(at, kind, &mut []);
            return Ok(self.clear_mounting(solver));
        }
        self.prepare_resets();
        let head_reset_orientation = self
            .reset_scratch
            .iter()
            .zip(&self.reset_keys)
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
        match self.resets.apply(at, kind, &mut self.reset_scratch) {
            ResetAvailability::Available => {}
            ResetAvailability::NoTrackers => {
                return Err(CommandError::Precondition("no active trackers"));
            }
            ResetAvailability::NeedsFullReset => {
                return Err(CommandError::Precondition("full reset required"));
            }
            ResetAvailability::NeedsPositionalHead => {
                return Err(CommandError::Precondition(
                    "positional head tracker required",
                ));
            }
        }
        if matches!(kind, ResetKind::MountingStep) {
            return Ok(Change::Transient);
        }
        solver.reset_filters();
        let saved = self.commit_resets(at, Some(kind), solver);
        if matches!(kind, ResetKind::Full) {
            self.last_full_reset = Some(at);
            if let Some(head_rot) = head_reset_orientation {
                solver.reset_floor_level_if_standing(Some(head_rot));
            }
        }
        match kind {
            ResetKind::Full => self.record_reset_feedback(slimevr_state::ResetFeedbackKind::Full),
            ResetKind::Yaw => self.record_reset_feedback(slimevr_state::ResetFeedbackKind::Yaw),
            ResetKind::MountingPose { .. } => {
                self.record_reset_feedback(slimevr_state::ResetFeedbackKind::Mounting);
            }
            ResetKind::MountingStep | ResetKind::ClearMounting => {}
        }
        Ok(if saved {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn clear_mounting(&mut self, solver: &mut SkeletonSolver) -> Change {
        self.reset_keys.clear();
        self.reset_keys
            .extend(self.trackers.iter().map(|row| row.key));
        let mut saved = false;
        for index in 0..self.reset_keys.len() {
            let key = self.reset_keys[index];
            let Some(row) = self.trackers.get(key) else {
                continue;
            };
            let bone = row.assigned_bone;
            let identity = row.identity.clone();
            if let Some(input) = self.inputs.get_mut(&key) {
                input.calibration.heading_alignment = input.manual_mounting.into_space();
                input.yaw_smoothing = None;
            }
            self.invalidate_stay_aligned(key);
            if let Some(input) = self.inputs.get_mut(&key) {
                input.position = input.effective_position(bone);
            }
            self.trackers
                .clear_mounting_reset(key)
                .expect("clear mounting target remained registered");
            if let TrackerIdentity::Persistent(id) = &identity
                && let Some(config) = self.devices.trackers.get_mut(&id.to_string())
                && config.mounting_reset_orientation.is_some()
            {
                config.mounting_reset_orientation = None;
                saved = true;
            }
            self.sync_bone(bone, solver);
        }
        solver.reset_filters();
        if saved {
            Change::Persistent
        } else {
            Change::Transient
        }
    }

    fn invalidate_stay_aligned(&mut self, key: TrackerKey) {
        let stay_aligned = self.stay_aligned_enabled;
        let Some(input) = self.inputs.get_mut(&key) else {
            return;
        };
        input.yaw.reset_calibration();
        input.motion = TrackerMotion::default();
        input.recalibrate(stay_aligned);
        let next_yaw_deg = input.stay_aligned_yaw_deg(stay_aligned);
        if self
            .trackers
            .get(key)
            .is_some_and(|row| row.stay_aligned_yaw_deg != next_yaw_deg || row.stay_aligned_locked)
        {
            let revision = self.changed();
            if let Some(row) = self.trackers.telemetry_mut(key) {
                *row.row_revision = revision;
                *row.stay_aligned_yaw_deg = next_yaw_deg;
                *row.stay_aligned_locked = false;
            }
        }
    }

    fn prepare_resets(&mut self) {
        self.reset_keys.clear();
        self.reset_scratch.clear();
        for row in self.trackers.iter() {
            let Some(input) = self.inputs.get(&row.key) else {
                continue;
            };
            let Some((_, raw)) = input.raw else {
                continue;
            };
            if row.assigned_bone.is_none() || row.status.active().is_none() {
                continue;
            }
            self.reset_keys.push(row.key);
            self.reset_scratch.push(ResetTracker {
                tracker_id: Some(super::tracker_key_id(row.key)),
                bone: row.assigned_bone,
                raw,
                position: input.position.map(|(_, position)| position),
                status: row.status,
                calibration: input.calibration,
                manual_mounting: input.manual_mounting.into_space(),
                is_hmd: row.assigned_bone == Some(Bone::Head) && input.position.is_some(),
                yaw_smoothing: input.yaw_smoothing,
                mounting_applied: false,
            });
        }
    }

    fn commit_resets(
        &mut self,
        at: MonoTime,
        kind: Option<&ResetKind>,
        solver: &mut SkeletonSolver,
    ) -> bool {
        let mut saved = false;
        let stay_aligned = self.stay_aligned_enabled;
        for index in 0..self.reset_keys.len() {
            let key = self.reset_keys[index];
            let reset = self.reset_scratch[index];
            let mut drift_update = None;
            let clear_yaw = {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("reset target remained registered");
                if matches!(kind, Some(ResetKind::Full | ResetKind::Yaw))
                    && !super::is_output_transport(input.origin)
                    && !input.is_reliable_reference
                {
                    let before_raw = input.calibration.calibrated(reset.raw, 0.0);
                    let after_raw = reset.calibration.calibrated(reset.raw, 0.0);
                    if super::has_yaw(before_raw) && super::has_yaw(after_raw) {
                        let delta = super::tracker_yaw(before_raw)
                            .shortest_delta_to(super::tracker_yaw(after_raw));
                        let delta_deg = delta.radians().abs().to_degrees();
                        if let Some(drift) = self.drift_estimators.get_mut(&key)
                            && drift.record(at, delta_deg)
                        {
                            drift_update =
                                Some((drift.rate_deg_per_min(), drift.stability_deg_per_min()));
                        }
                    }
                }
                let mounting_changed =
                    input.calibration.heading_alignment != reset.calibration.heading_alignment;
                let clear_yaw = matches!(kind, Some(ResetKind::Full | ResetKind::Yaw))
                    || reset.mounting_applied
                    || mounting_changed;
                input.calibration = reset.calibration;
                input.yaw_smoothing = reset.yaw_smoothing;
                clear_yaw
            };
            if let Some((rate, stability)) = drift_update
                && let Some(telemetry) = self.trackers.telemetry_mut(key)
            {
                let rev = Revision(self.overview_revision.0 + 1);
                self.overview_revision = rev;
                *telemetry.drift_rate_deg_per_min = rate;
                *telemetry.drift_stability_deg_per_min = stability;
                *telemetry.row_revision = rev;
            }
            if clear_yaw {
                self.invalidate_stay_aligned(key);
            } else if let Some(input) = self.inputs.get_mut(&key) {
                input.recalibrate(stay_aligned);
            }
            let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
            if let Some(input) = self.inputs.get_mut(&key) {
                input.position = input.effective_position(assigned);
            }
            if matches!(kind, Some(ResetKind::Full)) {
                self.trackers
                    .complete_full_reset(key)
                    .expect("reset target remained registered");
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
            let save_mounting = self.settings.save_mounting_reset()
                && reset.mounting_applied
                && matches!(kind, None | Some(ResetKind::MountingPose { .. }));
            if (clear_mounting || save_mounting)
                && let Some(row) = self.trackers.get(key)
                && let TrackerIdentity::Persistent(id) = &row.identity
                && let Some(config) = self.devices.trackers.get_mut(&id.to_string())
            {
                let orientation = save_mounting.then(|| reset.calibration.heading_alignment.xyzw());
                if config.mounting_reset_orientation != orientation {
                    config.mounting_reset_orientation = orientation;
                    saved = true;
                }
            }
            self.sync_bone(reset.bone, solver);
        }
        saved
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
        let mut save = self.advance_recording(at, sink);
        if let Some(kind) = self.tap_detector.take_due_reset(at) {
            let reset = match kind {
                super::tap_detection::TapResetKind::Yaw => ResetKind::Yaw,
                super::tap_detection::TapResetKind::Full => ResetKind::Full,
                super::tap_detection::TapResetKind::Mounting => {
                    match self.settings.mounting_method() {
                        slimevr_state::MountingMethod::Step => ResetKind::MountingStep,
                        _ => ResetKind::MountingPose { parts: None },
                    }
                }
            };
            if let Ok(change) = self.reset(at, &reset, solver) {
                if change == Change::Persistent {
                    save = true;
                }
                if !matches!(reset, ResetKind::MountingStep) {
                    self.invalidate_autobone(AutoBoneFailure::InterruptedByReset, true, sink);
                }
            }
        }
        if self.resets.lifecycle() == ResetLifecycle::Running {
            self.prepare_resets();
            self.resets.advance(at, &mut self.reset_scratch);
            if self.resets.lifecycle() == ResetLifecycle::Done {
                save |= self.commit_resets(at, None, solver);
                self.record_reset_feedback(slimevr_state::ResetFeedbackKind::Mounting);
            }
        }
        self.step_yaw_smoothing(at, solver);
        self.refresh_warmup_states(at);
        if self.height_in_progress {
            self.height.advance(at);
            if !height_running(self.height.status()) {
                self.height_in_progress = false;
                if let Some(height) = self.height.result()
                    && self.user.set_user_height(height.0).is_ok()
                {
                    solver.set_proportions(self.user.skeleton_proportions());
                    if let Some(floor) = self.height.floor() {
                        solver.set_floor_level(floor);
                    }
                    save = true;
                }
            }
        }
        if save {
            self.accepted_revision = self.changed();
            self.schedule_save(self.accepted_revision, sink);
        }
        let mounting_available = self.last_full_reset.is_some_and(|reset| {
            at.checked_since(reset)
                .is_some_and(|elapsed| elapsed < std::time::Duration::from_secs(120))
        });
        if self.mounting_available != mounting_available {
            self.mounting_available = mounting_available;
            self.changed();
        }
    }

    fn step_yaw_smoothing(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        if !self
            .inputs
            .values()
            .any(|input| input.yaw_smoothing.is_some())
        {
            return;
        }
        self.reset_keys.clear();
        self.reset_keys.extend(
            self.inputs
                .iter()
                .filter_map(|(&key, input)| input.yaw_smoothing.is_some().then_some(key)),
        );
        let stay_aligned = self.stay_aligned_enabled;
        let mut completed_any = false;
        for index in 0..self.reset_keys.len() {
            let key = self.reset_keys[index];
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
                completed_any = true;
            }
            input.recalibrate(stay_aligned);
            input.position = input.effective_position(assigned);
            let display_orientation = if assigned.is_some() {
                input.calibrated
            } else {
                input.raw.map(|(_, raw)| raw.attitude().into_space())
            };
            let rotation_xyzw = display_orientation
                .map(Rotation::xyzw)
                .filter(|q| q.iter().all(|v| v.is_finite()));
            let rotation_deg = display_orientation.and_then(super::orientation_to_deg);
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
            self.sync_bone(assigned, solver);
        }
        if completed_any {
            solver.reset_filters();
            self.changed();
        }
    }

    fn refresh_stay_aligned(&mut self, solver: &mut SkeletonSolver) {
        let revision = Revision(self.overview_revision.0 + 1);
        for (&key, input) in &mut self.inputs {
            input.yaw.on_continuity_gap();
            input.recalibrate(self.stay_aligned_enabled);
            let locked = input.stay_aligned_locked();
            let yaw_deg = input.stay_aligned_yaw_deg(self.stay_aligned_enabled);
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered Stay Aligned tracker");
            if *row.stay_aligned_locked != locked || *row.stay_aligned_yaw_deg != yaw_deg {
                *row.stay_aligned_locked = locked;
                *row.stay_aligned_yaw_deg = yaw_deg;
                *row.row_revision = revision;
                self.overview_revision = revision;
                self.urgent_overview_revision = revision;
            }
        }
        for bone in Bone::ALL {
            if self.trackers.assigned_to(bone).is_some() {
                self.sync_bone(Some(bone), solver);
            }
        }
    }

    fn schedule_save(&mut self, revision: Revision, sink: &mut impl EngineSink) {
        self.save_revision = revision;
        sink.on_effect(EngineEffect::ScheduleSave {
            revision,
            snapshot: PersistentSnapshot::from_profiles(
                revision,
                self.global.clone(),
                self.settings.clone(),
                self.user.clone(),
                self.devices.clone(),
            ),
        });
    }

    pub(super) fn async_completed(&mut self, outcome: &AsyncOutcome, sink: &mut impl EngineSink) {
        match outcome {
            AsyncOutcome::ProfileEdited { ticket_id, result } => {
                self.profile_edited(*ticket_id, *result, sink)
            }
            AsyncOutcome::ConfigSaved {
                durable_revision,
                ok,
            } => {
                if *ok
                    && *durable_revision > self.durable_revision
                    && *durable_revision <= self.save_revision
                {
                    self.durable_revision = *durable_revision;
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

fn height_running(status: HeightCalibrationStatus) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use slimevr_domain::{BONE_COUNT, BoneState};

    #[test]
    fn active_settings_drive_solver_and_resets_across_edits_and_switches() {
        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();
        let mut alternate = SettingsProfile::default();
        alternate
            .set_ui_value_json("armsMountingResetMode", "\"forward\"")
            .unwrap();
        alternate
            .set_ui_value_json("resetHmdAttitude", "true")
            .unwrap();
        alternate.set_ui_value_json("floorClip", "false").unwrap();
        alternate
            .set_ui_value_json("smoothingStrength", "0.87")
            .unwrap();
        alternate
            .set_ui_value_json("kneeValgusStandingLeftDeg", "-6.5")
            .unwrap();
        alternate
            .set_ui_value_json("kneeValgusBentRightDeg", "11.0")
            .unwrap();
        alternate
            .set_ui_value_json("mountingFootYawDeg", "8.0")
            .unwrap();
        world.register_settings_profile("alternate".to_owned(), alternate);
        let ticket = NonZeroU64::MIN;
        world.command(
            MonoTime::ZERO,
            ticket,
            &Command::SwitchSettingsProfile("alternate".into()),
            &mut solver,
            &mut out,
        );
        assert_eq!(world.resets.options.arms_pose, ArmsMountingPose::Forward);
        assert!(world.resets.options.reset_hmd_attitude);
        assert!(!solver.options.floor_clip);
        assert_eq!(solver.options.smoothing_strength, 0.87);
        assert_eq!(solver.options.knee_valgus_standing_deg, [-6.5, 0.0]);
        assert_eq!(solver.options.knee_valgus_bent_deg, [0.0, 11.0]);
        assert_eq!(world.resets.options.mounting_foot_yaw_deg, 8.0);
        world.command(
            MonoTime::ZERO,
            ticket,
            &Command::SetEngineSetting {
                key: "floorClip".into(),
                json: "true".into(),
            },
            &mut solver,
            &mut out,
        );
        assert!(solver.options.floor_clip);
        world.command(
            MonoTime::ZERO,
            ticket,
            &Command::SwitchSettingsProfile("default".into()),
            &mut solver,
            &mut out,
        );
        assert_eq!(solver.options, SkeletonOptions::default());
        assert_eq!(world.resets.options, ResetOptions::default());
    }

    #[derive(Default)]
    struct TestSink {
        effects: Vec<EngineEffect>,
    }

    impl EngineSink for TestSink {
        fn on_pose_solved(&mut self, _frame: &slimevr_domain::PoseFrame) {}
        fn on_effect(&mut self, effect: EngineEffect) {
            self.effects.push(effect);
        }
    }

    #[test]
    fn duplicate_and_rename_preserve_poses_vmc_vrc_mutes_and_active_selection() {
        use slimevr_state::StayAlignedPoseConfig;
        use std::collections::BTreeMap;

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        world
            .settings
            .set_vmc_vrm_json(Some("{\"vrm\":\"keep\"}".to_owned()));
        world
            .settings
            .set_vrc_warning_muted("shoulderTrackingOk", true);
        world.user.stay_aligned_poses.insert(
            "STANDING".to_owned(),
            StayAlignedPoseConfig {
                recorded: true,
                enabled: true,
                upper_leg_angle_in_deg: 6.0,
                lower_leg_angle_in_deg: -4.0,
                foot_angle_in_deg: 12.0,
            },
        );
        world.relaxed = relaxed_pose::configured(&world.user);

        let initial_epoch = world.epoch;
        let t1 = NonZeroU64::new(1).unwrap();
        world.command(
            MonoTime::ZERO,
            t1,
            &Command::DuplicateProfile {
                user: false,
                source: "default".into(),
                name: "settings-copy".into(),
            },
            &mut solver,
            &mut out,
        );
        assert_eq!(world.epoch, initial_epoch);
        assert_eq!(world.global.selected_settings_profile, "default");
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t1,
                result: Ok(()),
            },
            &mut out,
        );
        let dup_settings = &world.settings_profiles["settings-copy"];
        assert_eq!(dup_settings.vmc_vrm_json(), Some("{\"vrm\":\"keep\"}"));
        assert!(dup_settings.vrc_warning_muted("shoulderTrackingOk"));
        assert_eq!(world.global.selected_settings_profile, "default");
        assert_eq!(world.epoch, initial_epoch);

        let t2 = NonZeroU64::new(2).unwrap();
        world.command(
            MonoTime::ZERO,
            t2,
            &Command::DuplicateProfile {
                user: true,
                source: "default".into(),
                name: "user-copy".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t2,
                result: Ok(()),
            },
            &mut out,
        );
        assert!(world.user_profiles["user-copy"].stay_aligned_poses["STANDING"].recorded);
        assert_eq!(world.global.selected_user_profile, "default");
        assert_eq!(world.epoch, initial_epoch);

        // Rename active user profile in place (no epoch bump, no profile switch).
        let t3 = NonZeroU64::new(3).unwrap();
        world.command(
            MonoTime::ZERO,
            t3,
            &Command::RenameProfile {
                user: true,
                old_name: "default".into(),
                new_name: "main-user".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t3,
                result: Ok(()),
            },
            &mut out,
        );
        assert_eq!(world.global.selected_user_profile, "main-user");
        assert_eq!(world.epoch, initial_epoch);
        assert!(world.user.stay_aligned_poses["STANDING"].recorded);

        // Rename inactive settings profile.
        let t4 = NonZeroU64::new(4).unwrap();
        world.command(
            MonoTime::ZERO,
            t4,
            &Command::RenameProfile {
                user: false,
                old_name: "settings-copy".into(),
                new_name: "settings-renamed".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t4,
                result: Ok(()),
            },
            &mut out,
        );
        assert!(!world.settings_profiles.contains_key("settings-copy"));
        assert_eq!(
            world.settings_profiles["settings-renamed"].vmc_vrm_json(),
            Some("{\"vrm\":\"keep\"}")
        );
        assert_eq!(BTreeMap::from([("STANDING".to_owned(), true)]).len(), 1);
    }

    #[test]
    fn import_config_applies_atomically_and_survives_save_and_profile_switch() {
        use slimevr_domain::{
            ChannelIndex, IngressEvent, LiveChannel, SessionId, TrackerHardwareMeta,
        };
        use slimevr_state::{DevicesConfig, GlobalConfig, StayAlignedPoseConfig, TrackerConfig};
        use std::collections::BTreeMap;

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        let session = SessionId(NonZeroU64::new(1).unwrap());
        let ch = ChannelIndex(0);
        let hw_id = HardwareTrackerId::HidRadio {
            wireless_addr: [1, 2, 3, 4, 5, 6],
        };
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::SessionOpened {
                session,
                origin: TransportOrigin::HidLegacy,
            },
            &mut solver,
            &mut out,
        );
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::TrackerRegistered {
                channel: LiveChannel {
                    session,
                    channel: ch,
                },
                identity: TrackerIdentity::Persistent(hw_id.clone()),
                meta: TrackerHardwareMeta::default(),
            },
            &mut solver,
            &mut out,
        );
        let tracker_key = world.trackers.by_hardware_id(&hw_id).unwrap();

        let mut global = GlobalConfig::default();
        global.selected_settings_profile = "imported-s".to_owned();
        global.selected_user_profile = "imported-u".to_owned();

        let mut active_settings = SettingsProfile::default();
        active_settings.set_vmc_vrm_json(Some("{\"vrm\":true}".to_owned()));
        active_settings
            .set_ui_value_json("saveMountingReset", "true")
            .unwrap();

        let mut active_user = UserProfile::default();
        active_user.set_user_height(1.81).unwrap();
        active_user.stay_aligned_poses.insert(
            "STANDING".to_owned(),
            StayAlignedPoseConfig {
                recorded: true,
                enabled: true,
                upper_leg_angle_in_deg: 4.0,
                lower_leg_angle_in_deg: -2.0,
                foot_angle_in_deg: 8.0,
            },
        );

        let mut devices = DevicesConfig::default();
        devices.trackers.insert(
            hw_id.to_string(),
            TrackerConfig {
                body_part: Some(Bone::Hip),
                custom_name: Some("Hip Puck".to_owned()),
                mounting_orientation: [0.0, 0.0, 0.0, 1.0],
                mounting_reset_orientation: Some([0.0, 1.0, 0.0, 0.0]),
                mag_enabled: Some(true),
                bone_offsets: BTreeMap::from([(Bone::Hip, [0.02, -0.01, 0.03])]),
            },
        );

        let mut extra_s = SettingsProfile::default();
        extra_s.set_stay_aligned_enabled(true);
        let mut extra_u = UserProfile::default();
        extra_u.set_user_height(1.65).unwrap();

        let ticket = NonZeroU64::new(42).unwrap();
        world.handle_import_config(
            ticket,
            &ImportedConfigPayload {
                global,
                active_settings,
                active_user,
                devices,
                extra_settings_profiles: BTreeMap::from([("extra-s".to_owned(), extra_s)]),
                extra_user_profiles: BTreeMap::from([("extra-u".to_owned(), extra_u)]),
            },
            &mut out,
        );
        // Before disk persistence finishes, World must remain completely unchanged.
        assert_eq!(world.global.selected_settings_profile, "default");
        assert_eq!(world.global.selected_user_profile, "default");
        assert_eq!(world.trackers.get(tracker_key).unwrap().assigned_bone, None);

        world.handle_config_imported(MonoTime::ZERO, ticket, true, &mut solver, &mut out);
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::PersistentSynced { snapshot }
                if snapshot.global().selected_settings_profile == "imported-s"
                    && snapshot.global().selected_user_profile == "imported-u"
        )));

        assert_eq!(world.global.selected_settings_profile, "imported-s");
        assert_eq!(world.global.selected_user_profile, "imported-u");
        assert_eq!(
            world.trackers.get(tracker_key).unwrap().assigned_bone,
            Some(Bone::Hip)
        );
        let input = &world.inputs[&tracker_key];
        assert_eq!(
            input.bone_offsets.get(&Bone::Hip).copied(),
            Some([0.02, -0.01, 0.03])
        );
        assert_eq!(
            input.calibration.heading_alignment.xyzw(),
            [0.0, 1.0, 0.0, 0.0]
        );
        assert!(world.settings_profiles.contains_key("default"));
        assert!(world.settings_profiles.contains_key("extra-s"));
        assert!(world.user_profiles.contains_key("default"));
        assert!(world.user_profiles.contains_key("extra-u"));

        // Verify schedule_save captures the imported state and switching away & back preserves it.
        world.schedule_save(Revision(99), &mut out);
        let saved_snap = out
            .effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(saved_snap.settings().vmc_vrm_json(), Some("{\"vrm\":true}"));
        assert!(saved_snap.user().stay_aligned_poses["STANDING"].recorded);
        assert_eq!(
            saved_snap
                .devices()
                .tracker(&hw_id)
                .unwrap()
                .custom_name
                .as_deref(),
            Some("Hip Puck")
        );

        let switch_ticket = NonZeroU64::new(43).unwrap();
        world.command(
            MonoTime::ZERO,
            switch_ticket,
            &Command::SwitchUserProfile("extra-u".into()),
            &mut solver,
            &mut out,
        );
        assert!((world.user.user_height - 1.65).abs() < 1e-5);
        world.command(
            MonoTime::ZERO,
            switch_ticket,
            &Command::SwitchUserProfile("imported-u".into()),
            &mut solver,
            &mut out,
        );
        assert!((world.user.user_height - 1.81).abs() < 1e-5);
        assert!(world.user.stay_aligned_poses["STANDING"].recorded);
    }

    #[test]
    fn active_rename_emits_persistent_synced_without_schedule_save() {
        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        world.register_settings_profile("inactive-s".to_owned(), SettingsProfile::default());

        let t1 = NonZeroU64::new(1).unwrap();
        world.command(
            MonoTime::ZERO,
            t1,
            &Command::RenameProfile {
                user: false,
                old_name: "default".into(),
                new_name: "active-s".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t1,
                result: Ok(()),
            },
            &mut out,
        );
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::PersistentSynced { snapshot }
                if snapshot.global().selected_settings_profile == "active-s"
        )));
        assert!(
            !out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
        );

        out.effects.clear();
        let t2 = NonZeroU64::new(2).unwrap();
        world.command(
            MonoTime::ZERO,
            t2,
            &Command::RenameProfile {
                user: true,
                old_name: "default".into(),
                new_name: "active-u".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t2,
                result: Ok(()),
            },
            &mut out,
        );
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::PersistentSynced { snapshot }
                if snapshot.global().selected_user_profile == "active-u"
                    && snapshot.global().selected_settings_profile == "active-s"
        )));
        assert!(
            !out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
        );

        out.effects.clear();
        let t3 = NonZeroU64::new(3).unwrap();
        world.command(
            MonoTime::ZERO,
            t3,
            &Command::RenameProfile {
                user: false,
                old_name: "inactive-s".into(),
                new_name: "inactive-s2".into(),
            },
            &mut solver,
            &mut out,
        );
        world.async_completed(
            &AsyncOutcome::ProfileEdited {
                ticket_id: t3,
                result: Ok(()),
            },
            &mut out,
        );
        assert!(
            !out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::PersistentSynced { .. }))
        );
    }

    #[test]
    fn import_config_failure_leaves_world_untouched() {
        use slimevr_state::{DevicesConfig, GlobalConfig, TrackerConfig};
        use std::collections::BTreeMap;

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        world
            .settings
            .set_vmc_vrm_json(Some("{\"original\":true}".to_owned()));
        world.user.set_user_height(1.72).unwrap();
        let before_overview_rev = world.overview_revision;
        let before_accepted_rev = world.accepted_revision;
        let before_durable_rev = world.durable_revision;
        let before_save_rev = world.save_revision;
        let before_epoch = world.epoch;
        let before_cal_rev = world.calibration_status_rev;

        let mut global = GlobalConfig::default();
        global.selected_settings_profile = "broken-s".to_owned();
        global.selected_user_profile = "broken-u".to_owned();
        let mut active_settings = SettingsProfile::default();
        active_settings.set_stay_aligned_enabled(true);
        let mut active_user = UserProfile::default();
        active_user.set_user_height(1.90).unwrap();
        let mut devices = DevicesConfig::default();
        devices
            .trackers
            .insert("hid:0102030405060708".to_owned(), TrackerConfig::default());

        let ticket = NonZeroU64::new(77).unwrap();
        world.handle_import_config(
            ticket,
            &ImportedConfigPayload {
                global,
                active_settings,
                active_user,
                devices,
                extra_settings_profiles: BTreeMap::from([(
                    "extra".to_owned(),
                    SettingsProfile::default(),
                )]),
                extra_user_profiles: BTreeMap::new(),
            },
            &mut out,
        );
        world.handle_config_imported(MonoTime::ZERO, ticket, false, &mut solver, &mut out);

        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                ticket_id,
                result: Err(CommandError::Precondition("imported config could not be saved to disk")),
            } if *ticket_id == ticket
        )));
        assert!(
            !out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::PersistentSynced { .. }))
        );
        assert_eq!(world.global.selected_settings_profile, "default");
        assert_eq!(world.global.selected_user_profile, "default");
        assert_eq!(world.settings.vmc_vrm_json(), Some("{\"original\":true}"));
        assert!(!world.settings.stay_aligned_enabled());
        assert!((world.user.user_height - 1.72).abs() < 1e-6);
        assert!(world.devices.trackers.is_empty());
        assert!(world.settings_profiles.is_empty());
        assert!(world.user_profiles.is_empty());
        assert!(world.profile_edits.is_empty());
        assert_eq!(world.overview_revision, before_overview_rev);
        assert_eq!(world.accepted_revision, before_accepted_rev);
        assert_eq!(world.durable_revision, before_durable_rev);
        assert_eq!(world.save_revision, before_save_rev);
        assert_eq!(world.epoch, before_epoch);
        assert_eq!(world.calibration_status_rev, before_cal_rev);
    }

    #[test]
    fn on_bvh_start_error_keeps_bvh_inactive() {
        use std::path::{Path, PathBuf};

        struct FailingBvhSink {
            fail: bool,
            effects: Vec<EngineEffect>,
        }
        impl EngineSink for FailingBvhSink {
            fn on_pose_solved(&mut self, _frame: &slimevr_domain::PoseFrame) {}
            fn on_bvh_start(
                &mut self,
                _path: &Path,
                _proportions: slimevr_domain::SkeletonProportions,
            ) -> Result<(), &'static str> {
                if self.fail {
                    Err("failed to open BVH output file")
                } else {
                    Ok(())
                }
            }
            fn on_effect(&mut self, effect: EngineEffect) {
                self.effects.push(effect);
            }
        }

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut sink = FailingBvhSink {
            fail: true,
            effects: Vec::new(),
        };

        let t1 = NonZeroU64::new(1).unwrap();
        world.command(
            MonoTime::ZERO,
            t1,
            &Command::StartBvhRecording {
                path: PathBuf::from("/nonexistent/out.bvh"),
            },
            &mut solver,
            &mut sink,
        );
        assert!(!world.bvh_active());
        assert!(matches!(
            sink.effects.as_slice(),
            [EngineEffect::CommandReply {
                ticket_id,
                result: Err(CommandError::Precondition("failed to open BVH output file")),
            }] if *ticket_id == t1
        ));

        sink.fail = false;
        sink.effects.clear();
        let t2 = NonZeroU64::new(2).unwrap();
        world.command(
            MonoTime::ZERO,
            t2,
            &Command::StartBvhRecording {
                path: PathBuf::from("/tmp/ok.bvh"),
            },
            &mut solver,
            &mut sink,
        );
        assert!(world.bvh_active());
        assert!(
            sink.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::BvhRecordingStarted { .. }))
        );
    }

    #[test]
    fn no_change_manual_mounting_clears_needs_mounting_reset_and_clear_mounting_visits_offline_and_unassigned()
     {
        use slimevr_domain::{
            CaptureTime, ChannelIndex, IngressEvent, LiveChannel, PoseTime, RawRotation, RawSample,
            SessionId, TrackerHardwareMeta,
        };

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        let session = SessionId(NonZeroU64::new(1).unwrap());
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::SessionOpened {
                session,
                origin: TransportOrigin::HidV3,
            },
            &mut solver,
            &mut out,
        );

        let ch_assigned = LiveChannel {
            session,
            channel: ChannelIndex(0),
        };
        let id_assigned = HardwareTrackerId::HidRadioV3 {
            hardware_id: [1; 8],
        };
        let ch_unassigned = LiveChannel {
            session,
            channel: ChannelIndex(1),
        };
        let id_unassigned = HardwareTrackerId::HidRadioV3 {
            hardware_id: [2; 8],
        };

        let session_offline = SessionId(NonZeroU64::new(2).unwrap());
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::SessionOpened {
                session: session_offline,
                origin: TransportOrigin::HidV3,
            },
            &mut solver,
            &mut out,
        );
        let ch_offline = LiveChannel {
            session: session_offline,
            channel: ChannelIndex(0),
        };
        let id_offline = HardwareTrackerId::HidRadioV3 {
            hardware_id: [3; 8],
        };

        for (ch, id) in [
            (ch_assigned, &id_assigned),
            (ch_unassigned, &id_unassigned),
            (ch_offline, &id_offline),
        ] {
            world.ingress(
                MonoTime::ZERO,
                &IngressEvent::TrackerRegistered {
                    channel: ch,
                    identity: TrackerIdentity::Persistent(id.clone()),
                    meta: TrackerHardwareMeta::default(),
                },
                &mut solver,
                &mut out,
            );
            world.ingress(
                MonoTime::ZERO,
                &IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(MonoTime::ZERO),
                        pose_time: PoseTime(MonoTime::ZERO),
                        rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                },
                &mut solver,
                &mut out,
            );
        }

        let k_assigned = world.trackers.by_hardware_id(&id_assigned).unwrap();
        let k_unassigned = world.trackers.by_hardware_id(&id_unassigned).unwrap();
        let k_offline = world.trackers.by_hardware_id(&id_offline).unwrap();

        world.command(
            MonoTime::ZERO,
            NonZeroU64::new(1).unwrap(),
            &Command::AssignTracker {
                tracker: k_assigned,
                epoch: world.epoch,
                bone: Some(Bone::Hip),
            },
            &mut solver,
            &mut out,
        );
        world.command(
            MonoTime::ZERO,
            NonZeroU64::new(2).unwrap(),
            &Command::SetEngineSetting {
                key: "saveMountingReset".into(),
                json: "true".into(),
            },
            &mut solver,
            &mut out,
        );
        assert!(
            world
                .trackers
                .calibration(k_assigned)
                .unwrap()
                .needs_mounting_reset
        );

        // First no-change manual mounting clears needs_mounting_reset instead of short-circuiting.
        let t_manual = NonZeroU64::new(3).unwrap();
        world.command(
            MonoTime::ZERO,
            t_manual,
            &Command::ManualMounting {
                tracker: k_assigned,
                mounting: Mounting::IDENTITY,
            },
            &mut solver,
            &mut out,
        );
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                ticket_id,
                result: Ok(CommandReceipt::Applied { .. }),
            } if *ticket_id == t_manual
        )));
        assert!(
            !world
                .trackers
                .calibration(k_assigned)
                .unwrap()
                .needs_mounting_reset
        );

        // Second identical manual mounting short-circuits as Unchanged.
        let t_manual_repeat = NonZeroU64::new(4).unwrap();
        world.command(
            MonoTime::ZERO,
            t_manual_repeat,
            &Command::ManualMounting {
                tracker: k_assigned,
                mounting: Mounting::IDENTITY,
            },
            &mut solver,
            &mut out,
        );
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                ticket_id,
                result: Ok(CommandReceipt::Unchanged { .. }),
            } if *ticket_id == t_manual_repeat
        )));

        // Give offline and unassigned trackers pose-mounting state, then close offline session.
        world.command(
            MonoTime::ZERO,
            NonZeroU64::new(5).unwrap(),
            &Command::AssignTracker {
                tracker: k_offline,
                epoch: world.epoch,
                bone: Some(Bone::LeftUpperLeg),
            },
            &mut solver,
            &mut out,
        );
        world.command(
            MonoTime::ZERO,
            NonZeroU64::new(6).unwrap(),
            &Command::Reset(ResetKind::Full),
            &mut solver,
            &mut out,
        );
        world.command(
            MonoTime::ZERO,
            NonZeroU64::new(7).unwrap(),
            &Command::Reset(ResetKind::MountingPose { parts: None }),
            &mut solver,
            &mut out,
        );
        assert!(
            !world
                .trackers
                .calibration(k_assigned)
                .unwrap()
                .needs_mounting_reset
        );
        assert!(
            !world
                .trackers
                .calibration(k_offline)
                .unwrap()
                .needs_mounting_reset
        );
        assert!(
            world
                .devices
                .tracker(&id_offline)
                .unwrap()
                .mounting_reset_orientation
                .is_some()
        );
        let _ = world
            .trackers
            .complete_mounting_reset(k_unassigned, MountingMethod::Pose);
        world
            .inputs
            .get_mut(&k_unassigned)
            .unwrap()
            .calibration
            .heading_alignment = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        world
            .devices
            .trackers
            .entry(id_unassigned.to_string())
            .or_default()
            .mounting_reset_orientation = Some([0.0, 1.0, 0.0, 0.0]);

        // Disconnect the offline tracker before ClearMounting.
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::SessionClosed {
                session: session_offline,
            },
            &mut solver,
            &mut out,
        );

        let t_clear = NonZeroU64::new(8).unwrap();
        world.command(
            MonoTime::ZERO,
            t_clear,
            &Command::Reset(ResetKind::ClearMounting),
            &mut solver,
            &mut out,
        );

        for key in [k_assigned, k_unassigned, k_offline] {
            let cal = world.trackers.calibration(key).unwrap();
            assert!(
                cal.needs_mounting_reset,
                "tracker {key:?} should need mounting reset"
            );
            assert_eq!(cal.last_mounting_method, MountingMethod::Manual);
        }
        assert_eq!(
            world.inputs[&k_unassigned].calibration.heading_alignment,
            world.inputs[&k_unassigned].manual_mounting.into_space()
        );
        for id in [&id_assigned, &id_unassigned, &id_offline] {
            assert_eq!(
                world
                    .devices
                    .tracker(id)
                    .unwrap()
                    .mounting_reset_orientation,
                None
            );
        }
    }
}
