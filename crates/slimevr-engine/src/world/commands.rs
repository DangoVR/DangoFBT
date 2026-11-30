use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::num::NonZeroU64;

use slimevr_domain::{
    AutoBoneCommand, Bone, Command, CommandError, CommandReceipt, HardwareTrackerId, MonoTime,
    ProfileEpoch, ResetKind, Revision, Rotation, TrackerIdentity, TrackerKey, Vector,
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
use crate::{AsyncOutcome, AutoBoneAvailability, EngineEffect, EngineSink};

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
pub(super) struct PendingProfileEdit {
    name: std::sync::Arc<str>,
    user: bool,
    create: bool,
    revision: Revision,
    preceding_save: Revision,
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
            .any(|edit| edit.user == user && edit.name.as_ref() == name)
        {
            return Err(CommandError::Busy);
        }
        Ok(())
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
        let name = std::sync::Arc::<str>::from(name);
        let edit = PendingProfileEdit {
            name: name.clone(),
            user,
            create,
            revision: self.changed(),
            preceding_save: self.save_revision,
        };
        self.profile_edits.insert(ticket_id, edit);
        sink.on_effect(EngineEffect::EditProfile {
            ticket_id,
            user,
            create,
            name,
        });
        Ok(Change::AwaitingProfileIo)
    }

    fn profile_edited(&mut self, ticket_id: NonZeroU64, ok: bool, sink: &mut impl EngineSink) {
        let Some(edit) = self.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = if ok {
            match (edit.user, edit.create) {
                (true, true) => {
                    self.user_profiles
                        .insert(edit.name.to_string(), UserProfile::default());
                }
                (false, true) => {
                    self.settings_profiles
                        .insert(edit.name.to_string(), SettingsProfile::default());
                }
                (true, false) => {
                    self.user_profiles.remove(edit.name.as_ref());
                }
                (false, false) => {
                    self.settings_profiles.remove(edit.name.as_ref());
                }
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
                "profile could not be created or deleted on disk",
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
        let mut out = crate::tests::Collect::default();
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
}
