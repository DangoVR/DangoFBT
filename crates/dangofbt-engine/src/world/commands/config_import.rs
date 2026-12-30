use std::num::NonZeroU64;

use dangofbt_domain::{
    Bone, CommandError, CommandReceipt, MonoTime, Revision, Rotation, TrackerIdentity,
};
use dangofbt_solver::{AutoBoneFailure, SkeletonSolver};
use dangofbt_state::{MountingMethod, PersistentSnapshot};

use super::profiles::{PendingProfileAction, PendingProfileEdit};
use crate::world::{Mounting, World};
use crate::{EngineEffect, EngineSink, ImportedConfigPayload};

impl World {
    /// Stages an imported configuration bundle for atomic disk persistence before mutating `World`.
    pub(crate) fn handle_import_config(
        &mut self,
        ticket_id: NonZeroU64,
        payload: &ImportedConfigPayload,
        sink: &mut impl EngineSink,
    ) {
        let revision = Revision(
            self.revisions
                .overview_revision
                .0
                .max(self.revisions.accepted_revision.0)
                + 1,
        );
        let snapshot = Box::new(PersistentSnapshot::from_profiles(
            revision,
            payload.global.clone(),
            payload.active_settings.clone(),
            payload.active_user.clone(),
            payload.devices.clone(),
        ));
        self.profiles.profile_edits.insert(
            ticket_id,
            PendingProfileEdit {
                action: PendingProfileAction::ImportConfig(Box::new(payload.clone())),
                revision,
                preceding_save: self.revisions.save_revision,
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
        let Some(edit) = self.profiles.profile_edits.remove(&ticket_id) else {
            return;
        };
        let result = if ok {
            let PendingProfileAction::ImportConfig(payload) = edit.action else {
                return;
            };
            self.apply_imported_profiles(
                at,
                *payload,
                edit.revision,
                edit.preceding_save,
                solver,
                sink,
            );
            self.reconcile_imported_trackers(solver);
            self.glove = Default::default();
            self.sync_glove(solver);

            let snapshot = Box::new(PersistentSnapshot::from_profiles(
                self.revisions.accepted_revision,
                self.profiles.global.clone(),
                self.profiles.settings.clone(),
                self.profiles.user.clone(),
                self.profiles.devices.clone(),
            ));
            sink.on_effect(EngineEffect::PersistentSynced { snapshot });
            Ok(CommandReceipt::Applied {
                accepted_rev: self.revisions.accepted_revision,
            })
        } else {
            Err(CommandError::Precondition(
                "imported config could not be saved to disk",
            ))
        };
        sink.on_effect(EngineEffect::CommandReply { ticket_id, result });
    }

    fn apply_imported_profiles(
        &mut self,
        at: MonoTime,
        payload: ImportedConfigPayload,
        edit_revision: Revision,
        preceding_save: Revision,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let prev_settings_name = std::mem::replace(
            &mut self.profiles.global.selected_settings_profile,
            payload.global.selected_settings_profile.clone(),
        );
        let prev_user_name = std::mem::replace(
            &mut self.profiles.global.selected_user_profile,
            payload.global.selected_user_profile.clone(),
        );
        let prev_settings = std::mem::replace(&mut self.profiles.settings, payload.active_settings);
        let prev_user = std::mem::replace(&mut self.profiles.user, payload.active_user);
        self.profiles.global = payload.global;
        self.profiles.devices = payload.devices;

        if payload.replace_catalog {
            let mut settings_profiles = payload.extra_settings_profiles;
            settings_profiles.remove(&self.profiles.global.selected_settings_profile);
            self.profiles.settings_profiles = settings_profiles;

            let mut user_profiles = payload.extra_user_profiles;
            user_profiles.remove(&self.profiles.global.selected_user_profile);
            self.profiles.user_profiles = user_profiles;
        } else {
            if prev_settings_name != self.profiles.global.selected_settings_profile {
                self.profiles
                    .settings_profiles
                    .insert(prev_settings_name, prev_settings);
            }
            self.profiles
                .settings_profiles
                .extend(payload.extra_settings_profiles);
            self.profiles
                .settings_profiles
                .remove(&self.profiles.global.selected_settings_profile);

            if prev_user_name != self.profiles.global.selected_user_profile {
                self.profiles
                    .user_profiles
                    .insert(prev_user_name, prev_user);
            }
            self.profiles
                .user_profiles
                .extend(payload.extra_user_profiles);
            self.profiles
                .user_profiles
                .remove(&self.profiles.global.selected_user_profile);
        }

        self.profiles.epoch.0 += 1;
        self.topology_dirty = true;
        self.calibration.resets.cancel();
        self.calibration.height.cancel();
        self.calibration.height_job = crate::world::HeightJob::Idle;
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        self.handoff_clear_all();
        self.heading.reset_all();
        self.apply_settings(at, solver);
        self.reset_continuous_calibration_cached_outputs(solver);
        self.apply_user_proportions(solver);
        self.fallback.invalidate_both();

        let revision = self.changed();
        self.revisions.accepted_revision = self
            .revisions
            .accepted_revision
            .max(revision)
            .max(edit_revision);
        self.revisions.save_revision = self
            .revisions
            .save_revision
            .max(self.revisions.accepted_revision);
        if self.revisions.durable_revision >= preceding_save {
            self.revisions.durable_revision = self
                .revisions
                .durable_revision
                .max(self.revisions.accepted_revision);
        }
    }

    fn reconcile_imported_trackers(&mut self, solver: &mut SkeletonSolver) {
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
        let save_mounting = self.profiles.settings.save_mounting_reset();
        // Pass 1: apply target assignments first so displaced rows get finalized before
        // Pass 2 projects calibrated orientations, offsets, and reliable-reference flags.
        for &(key, ref identity, ref hardware, origin, prev_bone) in &tracker_rows {
            let config = match identity {
                TrackerIdentity::Persistent(id) => self.profiles.devices.tracker(id),
                TrackerIdentity::Ephemeral { .. } => None,
            };
            if let Some(config) = config {
                let intended = hardware.as_deref().and_then(|meta| meta.intended_role);
                let target_bone = config.body_part.or_else(|| {
                    origin
                        .is_some_and(|origin| origin.policy().auto_assigns_intended_role())
                        .then_some(intended)
                        .flatten()
                });
                if prev_bone != target_bone
                    && let Ok(Some(displaced)) =
                        self.trackers
                            .assign(key, target_bone, self.revisions.accepted_revision)
                    && let Some(occ_input) = self.inputs.get_mut(&displaced)
                {
                    occ_input.sync_reliable_reference(None);
                    occ_input.clear_last_sent();
                    occ_input.position = occ_input.effective_position(None);
                }
            }
        }
        for (key, identity, hardware, _origin, _prev_bone) in tracker_rows {
            let config = match &identity {
                TrackerIdentity::Persistent(id) => self.profiles.devices.tracker(id),
                TrackerIdentity::Ephemeral { .. } => None,
            };
            if let Some(config) = config {
                let mounting = Mounting::try_from_xyzw(config.mounting_orientation)
                    .unwrap_or(Mounting::IDENTITY);
                let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
                let fixed =
                    config.mounting_fixed && assigned.is_some() && assigned == config.body_part;
                self.trackers
                    .set_mounting_fixed(key, fixed, self.revisions.accepted_revision)
                    .expect("imported tracker remains registered");
                let saved_alignment = config
                    .mounting_reset_orientation
                    .filter(|_| save_mounting && !fixed)
                    .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
                let saved_full_attitude = config
                    .full_reset_attitude
                    .filter(|_| save_mounting)
                    .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
                let saved_heading_correction = config
                    .heading_correction
                    .filter(|_| save_mounting)
                    .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
                if let Some(input) = self.inputs.get_mut(&key) {
                    input.sync_reliable_reference(assigned);
                    input.manual_mounting = mounting;
                    let alignment = saved_alignment.unwrap_or_else(|| mounting.into_space());
                    input.calibration.heading_alignment = alignment;
                    if let Some(attitude) = saved_full_attitude {
                        input.calibration.attitude_alignment = attitude;
                        if let Some(heading) = saved_heading_correction {
                            input.calibration.heading_correction = heading;
                        }
                    } else if input.position.is_some() {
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
                    input.joint_axes = if save_mounting {
                        dangofbt_solver::JointSensorAxes {
                            proximal: config.joint_axes.proximal,
                            distal: config.joint_axes.distal,
                        }
                    } else {
                        dangofbt_solver::JointSensorAxes::default()
                    };
                }
                if saved_full_attitude.is_some() {
                    let _ = self.trackers.complete_full_reset(key);
                    self.calibration.resets.mark_restored_full_reset();
                }
                self.invalidate_continuous_calibration_drift(key);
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
                    *telemetry.row_revision = self.revisions.accepted_revision;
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
    }
}
