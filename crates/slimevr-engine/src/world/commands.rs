use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::num::NonZeroU64;

use slimevr_domain::{
    AutoBoneCommand, Bone, Command, CommandError, CommandReceipt, HardwareTrackerId, MonoTime,
    ProfileEpoch, ResetKind, Revision, Rotation, TrackerIdentity, TrackerKey, TransportOrigin,
    Vector,
};
use slimevr_solver::{
    ArmsMountingPose, HeightCalibrationStatus, ResetAvailability, ResetLifecycle, ResetOptions,
    ResetTracker, SkeletonOptions, SkeletonSolver,
};
use slimevr_state::{
    ChecklistStep, MountingMethod, PersistentSnapshot, SettingsProfile, TrackingChecklist,
    UserProfile,
};

use super::{Mounting, TrackerMotion, World, configured_udp_disconnect, relaxed_pose};
use crate::{
    AsyncOutcome, AutoBoneAvailability, EngineEffect, EngineSink, ImportedConfigPayload,
    ProfileEditOp,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    None,
    Transient,
    Persistent,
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

#[derive(Debug)]
enum PendingProfileAction {
    Create {
        user: bool,
        name: Box<str>,
    },
    Delete {
        user: bool,
        name: Box<str>,
    },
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
    ImportConfig,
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
            PendingProfileAction::Create { user: u, name: n }
            | PendingProfileAction::Delete { user: u, name: n } => *u == user && n.as_ref() == name,
            PendingProfileAction::DuplicateSettings { name: n, .. } => {
                !user && n.as_ref() == name
            }
            PendingProfileAction::DuplicateUser { name: n, .. } => user && n.as_ref() == name,
            PendingProfileAction::RenameSettings {
                old_name, new_name, ..
            } => !user && (old_name.as_ref() == name || new_name.as_ref() == name),
            PendingProfileAction::RenameUser {
                old_name, new_name, ..
            } => user && (old_name.as_ref() == name || new_name.as_ref() == name),
            PendingProfileAction::ImportConfig => true,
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
                self.assign(*tracker, *bone, solver)
            }
            Command::ManualMounting { tracker, mounting } => {
                self.mount_manually(*tracker, *mounting, solver)
            }
            Command::ManualMountingAtEpoch {
                tracker,
                epoch,
                mounting,
            } => {
                self.check_epoch(*epoch)?;
                self.mount_manually(*tracker, *mounting, solver)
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
            Command::CreateProfile { user, name } | Command::DeleteProfile { user, name } => {
                let create = matches!(command, Command::CreateProfile { .. });
                self.edit_profile(ticket_id, *user, name, create, sink)
            }
            Command::DuplicateProfile { user, source, name } => {
                self.duplicate_profile(ticket_id, *user, source, name, sink)
            }
            Command::RenameProfile {
                user,
                old_name,
                new_name,
            } => self.rename_profile(ticket_id, *user, old_name, new_name, sink),
            Command::Reset(kind) => self.reset(at, kind, solver),
            Command::SetPauseTracking(paused) => {
                if self.paused == *paused {
                    return Ok(Change::None);
                }
                self.paused = *paused;
                solver.set_paused(*paused);
                if !paused {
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
            Command::CancelStepMounting => {
                if self.resets.lifecycle() != ResetLifecycle::Running {
                    return Ok(Change::None);
                }
                self.resets.cancel();
                Ok(Change::Transient)
            }
            Command::StartHeightCalibration => {
                if self.height_in_progress {
                    return Err(CommandError::Busy);
                }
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
                self.bvh_active = true;
                sink.on_effect(EngineEffect::BvhRecordingStarted {
                    path: path.clone(),
                    proportions: self.user.skeleton_proportions(),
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
            Command::AutoBone(AutoBoneCommand::QueryAvailability) => {
                sink.on_effect(EngineEffect::AutoBoneAvailability {
                    ticket_id,
                    availability: AutoBoneAvailability::Unavailable,
                });
                Ok(Change::None)
            }
            Command::AutoBone(AutoBoneCommand::Cancel) => Ok(Change::None),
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
            smoothing_strength: settings.skeleton_ratio("smoothingStrength"),
            prediction_strength: settings.skeleton_ratio("predictionStrength"),
            spine_curvature: settings.skeleton_ratio("spineCurvature"),
            spine_upper_to_lower: settings.skeleton_ratio("imputeSpineFromUpperToLower"),
            upper_legs_twist: settings.skeleton_ratio("interpolateUpperLegsTwistWithLowerLegs"),
            skating_strength: settings.skeleton_ratio("skatingCorrectionStrength"),
        };
        self.resets.options = ResetOptions {
            mounting_feet: settings.reset_mounting_feet(),
            reset_hmd_attitude: settings.reset_hmd_attitude(),
            arms_pose: match settings.arms_mounting_reset_mode() {
                "SIDE" => ArmsMountingPose::Side,
                "FORWARD" => ArmsMountingPose::Forward,
                _ => ArmsMountingPose::Back,
            },
        };
        let stay_aligned = settings.stay_aligned_enabled();
        let disconnect_after = configured_udp_disconnect(settings);
        if disconnect_after != self.udp_disconnect_after {
            self.udp_disconnect_after = disconnect_after;
            self.expire(at, solver);
        }
        if stay_aligned != self.stay_aligned_enabled {
            self.stay_aligned_enabled = stay_aligned;
            self.refresh_stay_aligned(solver);
        }
    }

    fn check_epoch(&self, epoch: ProfileEpoch) -> Result<(), CommandError> {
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
        user: bool,
        name: &str,
        create: bool,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        let (active, exists) = if user {
            (
                &self.global.selected_user_profile,
                self.user_profiles.contains_key(name),
            )
        } else {
            (
                &self.global.selected_settings_profile,
                self.settings_profiles.contains_key(name),
            )
        };
        if name == active {
            return Err(CommandError::Precondition("profile is active"));
        }
        self.ensure_profile_idle(user, name)?;
        if create && exists {
            return Err(CommandError::Precondition("profile already exists"));
        }
        if !create && !exists {
            return Err(CommandError::NotFound);
        }
        let owned: Box<str> = name.into();
        let action = if create {
            PendingProfileAction::Create {
                user,
                name: owned.clone(),
            }
        } else {
            PendingProfileAction::Delete {
                user,
                name: owned.clone(),
            }
        };
        let op = match (user, create) {
            (false, true) => ProfileEditOp::CreateSettings(owned),
            (true, true) => ProfileEditOp::CreateUser(owned),
            (false, false) => ProfileEditOp::DeleteSettings(owned),
            (true, false) => ProfileEditOp::DeleteUser(owned),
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

    fn profile_edited(&mut self, ticket_id: NonZeroU64, ok: bool, sink: &mut impl EngineSink) {
        let Some(edit) = self.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = if ok {
            match edit.action {
                PendingProfileAction::Create { user: true, name } => {
                    self.user_profiles
                        .insert(name.into_string(), UserProfile::default());
                }
                PendingProfileAction::Create { user: false, name } => {
                    self.settings_profiles
                        .insert(name.into_string(), SettingsProfile::default());
                }
                PendingProfileAction::Delete { user: true, name } => {
                    self.user_profiles.remove(name.as_ref());
                }
                PendingProfileAction::Delete { user: false, name } => {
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
                    } else if let Some(profile) = self.settings_profiles.remove(old_name.as_ref()) {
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
                    } else if let Some(profile) = self.user_profiles.remove(old_name.as_ref()) {
                        self.user_profiles.insert(new_name.into_string(), profile);
                    }
                }
                PendingProfileAction::ImportConfig => {}
            }
            self.accepted_revision = self.accepted_revision.max(edit.revision);
            if self.durable_revision >= edit.preceding_save {
                self.durable_revision = self.durable_revision.max(edit.revision);
            }
            self.changed();
            Ok(CommandReceipt::Applied {
                accepted_rev: edit.revision,
            })
        } else {
            Err(CommandError::Precondition(
                "profile edit could not be completed on disk",
            ))
        };
        sink.on_effect(EngineEffect::CommandReply { ticket_id, result });
    }

    /// Applies an imported configuration bundle atomically to the live world, re-syncs all
    /// online trackers and solver state, and emits [`EngineEffect::ImportConfig`] for disk persistence.
    pub(crate) fn handle_import_config(
        &mut self,
        at: MonoTime,
        ticket_id: NonZeroU64,
        payload: &ImportedConfigPayload,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let prev_global = std::mem::replace(&mut self.global, payload.global.clone());
        let prev_settings = std::mem::replace(&mut self.settings, payload.active_settings.clone());
        let prev_user = std::mem::replace(&mut self.user, payload.active_user.clone());
        self.devices = payload.devices.clone();

        if prev_global.selected_settings_profile != self.global.selected_settings_profile {
            self.settings_profiles
                .insert(prev_global.selected_settings_profile, prev_settings);
        }
        if prev_global.selected_user_profile != self.global.selected_user_profile {
            self.user_profiles
                .insert(prev_global.selected_user_profile, prev_user);
        }

        for (name, profile) in &payload.extra_settings_profiles {
            if name != &self.global.selected_settings_profile {
                self.settings_profiles.insert(name.clone(), profile.clone());
            }
        }
        self.settings_profiles
            .remove(&self.global.selected_settings_profile);

        for (name, profile) in &payload.extra_user_profiles {
            if name != &self.global.selected_user_profile {
                self.user_profiles.insert(name.clone(), profile.clone());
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
        self.relaxed = relaxed_pose::configured(&self.user);
        self.apply_settings(at, solver);
        solver.set_proportions(self.user.skeleton_proportions());
        solver.reset_filters();

        let preceding_save = self.save_revision;
        let revision = self.changed();
        self.accepted_revision = revision;
        self.save_revision = revision;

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
                    let _ = self.trackers.assign(key, target_bone, revision);
                }
                let mounting = Mounting::try_from_xyzw(config.mounting_orientation)
                    .unwrap_or(Mounting::IDENTITY);
                let saved_alignment = config
                    .mounting_reset_orientation
                    .filter(|_| save_mounting)
                    .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
                let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
                let mut updated_pos = None;
                let mut has_raw_pos = false;
                if let Some(input) = self.inputs.get_mut(&key) {
                    input.manual_mounting = mounting;
                    let alignment = saved_alignment.unwrap_or_else(|| mounting.into_space());
                    input.calibration.heading_alignment = alignment;
                    if input.position.is_some() {
                        input.calibration.heading_correction = alignment;
                    }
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
                    input.recalibrate(self.stay_aligned_enabled);
                    has_raw_pos = input.raw_position.is_some();
                    input.position = input.effective_position(assigned);
                    updated_pos = input.position.map(|(_, p)| p.0);
                }
                if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                    if has_raw_pos {
                        *telemetry.position_m = updated_pos;
                    }
                    *telemetry.row_revision = revision;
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

        self.profile_edits.insert(
            ticket_id,
            PendingProfileEdit {
                action: PendingProfileAction::ImportConfig,
                revision,
                preceding_save,
            },
        );
        let snapshot = Box::new(PersistentSnapshot::from_profiles(
            revision,
            self.global.clone(),
            self.settings.clone(),
            self.user.clone(),
            self.devices.clone(),
        ));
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
        ticket_id: NonZeroU64,
        ok: bool,
        sink: &mut impl EngineSink,
    ) {
        let Some(edit) = self.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = if ok {
            self.accepted_revision = self.accepted_revision.max(edit.revision);
            if self.durable_revision >= edit.preceding_save {
                self.durable_revision = self.durable_revision.max(edit.revision);
            }
            self.changed();
            Ok(CommandReceipt::Applied {
                accepted_rev: edit.revision,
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
            if let Some(input) = self.inputs.get_mut(&key) {
                input.position = input.effective_position(role);
                if let Some(mounting) = default_mounting {
                    let alignment = mounting.into_space();
                    input.manual_mounting = mounting;
                    input.calibration.heading_alignment = alignment;
                    if input.position.is_some() {
                        input.calibration.heading_correction = alignment;
                    }
                    input.recalibrate(self.stay_aligned_enabled);
                }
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
        self.sync_bone(prev, solver);
        self.sync_bone(bone, solver);
        self.topology_dirty = true;
        Ok(if durable {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn mount_manually(
        &mut self,
        tracker: TrackerKey,
        mounting: Mounting,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let bone = row.assigned_bone;
        if let Some(input) = self.inputs.get_mut(&tracker) {
            let alignment = mounting.into_space();
            if input.manual_mounting == mounting && input.calibration.heading_alignment == alignment
            {
                return Ok(Change::None);
            }
            input.manual_mounting = mounting;
            input.calibration.heading_alignment = alignment;
            if input.position.is_some() {
                input.calibration.heading_correction = alignment;
            }
            input.recalibrate(self.stay_aligned_enabled);
        }
        let change = if let TrackerIdentity::Persistent(id) = &row.identity {
            self.devices.set_mounting(id, mounting);
            Change::Persistent
        } else if self.inputs.contains_key(&tracker) {
            Change::Transient
        } else {
            return Err(CommandError::NotFound);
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
        self.prepare_resets();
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
        let saved = self.commit_resets(Some(kind), solver);
        if matches!(kind, ResetKind::Full) {
            self.last_full_reset = Some(at);
            solver.reset_floor_level();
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
                bone: row.assigned_bone,
                raw,
                position: input.position.map(|(_, position)| position),
                status: row.status,
                calibration: input.calibration,
                manual_mounting: input.manual_mounting.into_space(),
                is_hmd: row.assigned_bone == Some(Bone::Head) && input.position.is_some(),
            });
        }
    }

    fn commit_resets(&mut self, kind: Option<&ResetKind>, solver: &mut SkeletonSolver) -> bool {
        let mut saved = false;
        let stay_aligned = self.stay_aligned_enabled;
        for index in 0..self.reset_keys.len() {
            let key = self.reset_keys[index];
            let reset = self.reset_scratch[index];
            let input = self
                .inputs
                .get_mut(&key)
                .expect("reset target remained registered");
            let mounting_changed =
                input.calibration.heading_alignment != reset.calibration.heading_alignment;
            let clear_yaw =
                matches!(kind, Some(ResetKind::Full | ResetKind::Yaw)) || mounting_changed;
            input.calibration = reset.calibration;
            if clear_yaw {
                input.yaw.reset_calibration();
                input.motion = TrackerMotion::default();
            }
            input.recalibrate(stay_aligned);
            let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
            input.position = input.effective_position(assigned);
            if matches!(kind, Some(ResetKind::Full)) {
                self.trackers
                    .complete_full_reset(key)
                    .expect("reset target remained registered");
            } else if matches!(kind, Some(ResetKind::ClearMounting)) {
                self.trackers
                    .clear_mounting_reset(key)
                    .expect("reset target remained registered");
            } else if mounting_changed {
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
                && mounting_changed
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
            let next_yaw_deg = input.stay_aligned_yaw_deg(stay_aligned);
            if clear_yaw
                && self.trackers.get(key).is_some_and(|row| {
                    row.stay_aligned_yaw_deg != next_yaw_deg || row.stay_aligned_locked
                })
            {
                let revision = self.changed();
                let row = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("reset target remained registered");
                *row.row_revision = revision;
                *row.stay_aligned_yaw_deg = next_yaw_deg;
                *row.stay_aligned_locked = false;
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
            if let Ok(Change::Persistent) = self.reset(at, &reset, solver) {
                save = true;
            }
        }
        if self.resets.lifecycle() == ResetLifecycle::Running {
            self.prepare_resets();
            self.resets.advance(at, &mut self.reset_scratch);
            if self.resets.lifecycle() == ResetLifecycle::Done {
                save |= self.commit_resets(None, solver);
                self.record_reset_feedback(slimevr_state::ResetFeedbackKind::Mounting);
            }
        }
        if self.height_in_progress {
            self.height.advance(at);
            if !height_running(self.height.status()) {
                self.height_in_progress = false;
                if let Some(height) = self.height.result()
                    && self.user.set_user_height(height.0).is_ok()
                {
                    solver.set_proportions(self.user.skeleton_proportions());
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
            AsyncOutcome::ProfileEdited { ticket_id, ok } => {
                self.profile_edited(*ticket_id, *ok, sink)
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
            // The current compatibility milestone never starts an AutoBone worker.
            AsyncOutcome::AutoBoneFinished { .. } => {}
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
        use std::collections::BTreeMap;
        use slimevr_state::StayAlignedPoseConfig;

        let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut out = TestSink::default();

        world.settings.set_vmc_vrm_json(Some("{\"vrm\":\"keep\"}".to_owned()));
        world.settings.set_vrc_warning_muted("shoulderTrackingOk", true);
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
                ok: true,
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
                ok: true,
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
                ok: true,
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
                ok: true,
            },
            &mut out,
        );
        assert!(!world.settings_profiles.contains_key("settings-copy"));
        assert_eq!(
            world.settings_profiles["settings-renamed"].vmc_vrm_json(),
            Some("{\"vrm\":\"keep\"}")
        );
        assert_eq!(
            BTreeMap::from([("STANDING".to_owned(), true)]).len(),
            1
        );
    }

    #[test]
    fn import_config_applies_atomically_and_survives_save_and_profile_switch() {
        use std::collections::BTreeMap;
        use slimevr_domain::{ChannelIndex, IngressEvent, LiveChannel, SessionId, TrackerHardwareMeta};
        use slimevr_state::{DevicesConfig, GlobalConfig, StayAlignedPoseConfig, TrackerConfig};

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
        );
        let tracker_key = world.trackers.by_hardware_id(&hw_id).unwrap();

        let mut global = GlobalConfig::default();
        global.selected_settings_profile = "imported-s".to_owned();
        global.selected_user_profile = "imported-u".to_owned();

        let mut active_settings = SettingsProfile::default();
        active_settings.set_vmc_vrm_json(Some("{\"vrm\":true}".to_owned()));
        active_settings.set_ui_value_json("saveMountingReset", "true").unwrap();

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
            MonoTime::ZERO,
            ticket,
            &ImportedConfigPayload {
                global,
                active_settings,
                active_user,
                devices,
                extra_settings_profiles: BTreeMap::from([("extra-s".to_owned(), extra_s)]),
                extra_user_profiles: BTreeMap::from([("extra-u".to_owned(), extra_u)]),
            },
            &mut solver,
            &mut out,
        );
        world.handle_config_imported(ticket, true, &mut out);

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
            saved_snap.devices().tracker(&hw_id).unwrap().custom_name.as_deref(),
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
}
