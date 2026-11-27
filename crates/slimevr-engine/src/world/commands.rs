use std::num::NonZeroU64;

use slimevr_domain::{
    AutoBoneCommand, Bone, Command, CommandError, CommandReceipt, HardwareTrackerId, Metres,
    MonoTime, ResetKind, Revision, SkeletonProportions, TrackerIdentity, TrackerKey,
};
use slimevr_solver::{
    HeightCalibrationStatus, ResetAvailability, ResetLifecycle, ResetTracker, SkeletonSolver,
};
use slimevr_state::{MountingMethod, PersistentSnapshot, SettingsProfile, UserProfile};

use super::{Mounting, TrackerMotion, World, configured_udp_disconnect, relaxed_pose};
use crate::{AsyncOutcome, AutoBoneAvailability, EngineEffect, EngineSink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    None,
    Transient,
    Persistent,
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
                if *epoch != self.epoch {
                    return Err(CommandError::StaleEpoch);
                }
                self.assign(*tracker, *bone, solver)
            }
            Command::ManualMounting { tracker, mounting } => {
                self.mount_manually(*tracker, *mounting, solver)
            }
            Command::ForgetDevice { hardware_id } => self.forget_device(hardware_id, solver),
            Command::AllowWifiDevice { mac_or_host } => {
                Ok(if self.devices.allow_udp_device(mac_or_host) {
                    Change::Persistent
                } else {
                    Change::None
                })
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
            Command::SwitchSettingsProfile(id) => {
                if self.global.selected_settings_profile == id.as_ref() {
                    return Ok(Change::None);
                }
                let next = self
                    .settings_profiles
                    .remove(id.as_ref())
                    .ok_or(CommandError::NotFound)?;
                let current = std::mem::replace(&mut self.settings, next);
                let old =
                    std::mem::replace(&mut self.global.selected_settings_profile, id.to_string());
                self.epoch.0 += 1;
                self.udp_disconnect_after = configured_udp_disconnect(&self.settings);
                self.expire(at, solver);
                self.resets.options.mounting_feet = self.settings.reset_mounting_feet();
                let was_enabled = self.stay_aligned_enabled;
                self.stay_aligned_enabled = self.settings.stay_aligned_enabled();
                if was_enabled != self.stay_aligned_enabled {
                    self.refresh_stay_aligned(solver);
                }
                self.settings_profiles.insert(old, current);
                Ok(Change::Persistent)
            }
            Command::SwitchUserProfile(id) => {
                if self.global.selected_user_profile == id.as_ref() {
                    return Ok(Change::None);
                }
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
                solver.set_proportions(profile_proportions(&self.user));
                solver.reset_filters();
                Ok(Change::Persistent)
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
                    proportions: profile_proportions(&self.user),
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
            let row = self
                .trackers
                .get(key)
                .expect("assigned or displaced tracker remains registered");
            if let TrackerIdentity::Persistent(id) = &row.identity {
                self.devices.set_assignment(id, role);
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
            if clear_yaw
                && self.trackers.get(key).is_some_and(|row| {
                    row.stay_aligned_yaw_deg.is_some() || row.stay_aligned_locked
                })
            {
                let revision = self.changed();
                let row = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("reset target remained registered");
                *row.row_revision = revision;
                *row.stay_aligned_yaw_deg = None;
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
        if self.resets.lifecycle() == ResetLifecycle::Running {
            self.prepare_resets();
            self.resets.advance(at, &mut self.reset_scratch);
            if self.resets.lifecycle() == ResetLifecycle::Done {
                save |= self.commit_resets(None, solver);
                self.changed();
            }
        }
        if self.height_in_progress {
            self.height.advance(at);
            if !height_running(self.height.status()) {
                self.height_in_progress = false;
                if let Some(height) = self.height.result()
                    && self.user.set_user_height(height.0).is_ok()
                {
                    solver.set_proportions(profile_proportions(&self.user));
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
            let locked = input.stay_aligned_locked(self.stay_aligned_enabled);
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered Stay Aligned tracker");
            if *row.stay_aligned_locked != locked {
                *row.stay_aligned_locked = locked;
                *row.row_revision = revision;
                self.overview_revision = revision;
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

pub(crate) fn profile_proportions(profile: &UserProfile) -> SkeletonProportions {
    let mut proportions = SkeletonProportions::for_eye_height(Metres(profile.user_height));
    for (name, value) in [
        ("NECK", &mut proportions.neck),
        ("UPPER_CHEST", &mut proportions.upper_chest),
        ("LOWER_CHEST", &mut proportions.lower_chest),
        ("UPPER_WAIST", &mut proportions.upper_waist),
        ("LOWER_WAIST", &mut proportions.lower_waist),
        ("HIP", &mut proportions.hip),
        ("HIPS_WIDTH", &mut proportions.hips_width),
        ("UPPER_LEG", &mut proportions.upper_leg),
        ("LOWER_LEG", &mut proportions.lower_leg),
        ("FOOT_LENGTH", &mut proportions.foot_length),
        ("FOOT_SHIFT", &mut proportions.foot_shift),
        ("SHOULDERS_DISTANCE", &mut proportions.shoulders_distance),
        ("SHOULDERS_WIDTH", &mut proportions.shoulders_width),
        ("UPPER_ARM", &mut proportions.upper_arm),
        ("LOWER_ARM", &mut proportions.lower_arm),
        ("HAND", &mut proportions.hand),
    ] {
        if let Some(&configured) = profile.proportions.get(name) {
            *value = configured;
        }
    }
    proportions
}
