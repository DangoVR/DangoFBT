use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use dangofbt_domain::{
    Bone, CommandError, HardwareTrackerId, MonoTime, ProfileEpoch, Rotation, TrackerIdentity,
    TrackerKey, TrackerUpdate, Vector,
};
use dangofbt_solver::{AutoBoneFailure, SkeletonSolver};
use dangofbt_state::{HandSlotClass, MountingMethod, hand_side_for_bone};

use super::Change;
use crate::EngineSink;
use crate::world::{Mounting, World};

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
    pub(in crate::world) fn cmd_assign_tracker(
        &mut self,
        at: MonoTime,
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let prev_bone = row.assigned_bone;
        // Motion can register a UDP sensor before its first position hint arrives.
        if bone.is_none()
            && prev_bone.is_none()
            && let TrackerIdentity::Persistent(id @ HardwareTrackerId::Udp { .. }) = &row.identity
            && self.profiles.devices.tracker(id).is_none()
        {
            self.profiles.devices.set_assignment(id, None);
            return Ok(Change::Persistent);
        }
        let prev_head_owner = self.trackers.assigned_to(Bone::Head);
        let change = self.assign(tracker, bone, None, solver)?;
        if bone == Some(Bone::Head) {
            self.manually_unassigned_head.remove(&tracker);
            if let Some(displaced) = prev_head_owner
                && displaced != tracker
            {
                self.manually_unassigned_head.insert(displaced);
            }
        } else if prev_bone == Some(Bone::Head) {
            self.manually_unassigned_head.insert(tracker);
            self.try_restore_head(solver);
        }
        if change != Change::None {
            self.calibration
                .tap_detector
                .on_tracker_assigned(tracker, at);
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(change)
    }

    pub(super) fn cmd_update_tracker(
        &mut self,
        at: MonoTime,
        update: &TrackerUpdate,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        let TrackerUpdate {
            tracker,
            epoch,
            bone,
            mounting,
            fixed,
            ref name,
            bone_offset,
        } = *update;
        let offset = bone.zip(bone_offset);
        if offset.is_some_and(|(_, v)| !v.iter().all(|n| n.is_finite())) {
            return Err(CommandError::Precondition("invalid bone offset"));
        }
        let mut change = self.cmd_assign_tracker(at, tracker, epoch, bone, solver, sink)?;
        // Assignment may replace the manual orientation and clear the previous role's lock.
        let row = self
            .trackers
            .get(tracker)
            .expect("assignment target exists");
        let fixed = bone.is_some() && fixed.unwrap_or(row.mounting_fixed);
        if let Some(mounting) = mounting {
            change.merge_edit(self.cmd_manual_mounting(tracker, mounting, fixed, solver, sink)?);
        } else if fixed && !row.mounting_fixed {
            let manual = if let Some(input) = self.inputs.get(&tracker) {
                input.manual_mounting
            } else if let TrackerIdentity::Persistent(id) = &row.identity {
                self.profiles
                    .devices
                    .tracker(id)
                    .and_then(|c| Mounting::try_from_xyzw(c.mounting_orientation).ok())
                    .unwrap_or(Mounting::IDENTITY)
            } else {
                return Err(CommandError::NotFound);
            };
            change.merge_edit(self.cmd_manual_mounting(tracker, manual, true, solver, sink)?);
        } else if !fixed && row.mounting_fixed {
            if let TrackerIdentity::Persistent(id) = &row.identity {
                let entry = self
                    .profiles
                    .devices
                    .trackers
                    .entry(id.to_string())
                    .or_default();
                entry.mounting_fixed = false;
                entry.mounting_reset_orientation = None;
                change.merge_edit(Change::Persistent);
            } else {
                change.merge_edit(Change::Transient);
            }
            let revision = self.changed();
            self.trackers
                .set_mounting_fixed(tracker, false, revision)
                .expect("assignment target exists");
        }
        if let Some((bone, offset)) = offset {
            change.merge_edit(
                self.cmd_set_tracker_bone_offset(tracker, epoch, bone, offset, solver, sink)?,
            );
        }
        if let Some(name) = name
            && let Some(TrackerIdentity::Persistent(id)) =
                self.trackers.get(tracker).map(|row| &row.identity)
        {
            let id = id.to_string();
            let name = (!name.is_empty()).then_some(name.as_ref());
            change.merge_edit(self.cmd_rename_tracker(&id, name)?);
        }
        Ok(change)
    }

    pub(super) fn cmd_swap_tracker_assignments(
        &mut self,
        at: MonoTime,
        (tracker, bone): (TrackerKey, Bone),
        (other, other_bone): (TrackerKey, Bone),
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        for (key, expected, target, leaving) in [
            (tracker, bone, other_bone, other),
            (other, other_bone, bone, tracker),
        ] {
            let row = self.trackers.get(key).ok_or(CommandError::NotFound)?;
            if row.assigned_bone != Some(expected) {
                return Err(CommandError::Precondition("tracker assignment changed"));
            }
            if let Some(side) = hand_side_for_bone(target)
                && let Some(occupant) = self
                    .trackers
                    .hand_occupant(side, HandSlotClass::for_identity(&row.identity))
                && occupant != leaving
                && occupant != key
            {
                return Err(CommandError::Precondition("wrist slot occupied"));
            }
        }
        if bone == other_bone {
            return Ok(Change::None);
        }
        let change = self.assign(tracker, Some(other_bone), Some(other), solver)?;
        for (key, previous, next) in [(tracker, bone, other_bone), (other, other_bone, bone)] {
            if previous == Bone::Head {
                self.manually_unassigned_head.insert(key);
            } else if next == Bone::Head {
                self.manually_unassigned_head.remove(&key);
            }
            self.calibration.tap_detector.on_tracker_assigned(key, at);
        }
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        Ok(change)
    }

    pub(super) fn cmd_reset_tracker_assignments(
        &mut self,
        epoch: ProfileEpoch,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        let change = self.reset_tracker_assignments(epoch, solver)?;
        self.manually_unassigned_head.clear();
        if change != Change::None {
            self.calibration.tap_detector.clear_runtime_state();
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(change)
    }

    pub(super) fn cmd_manual_mounting(
        &mut self,
        tracker: TrackerKey,
        mounting: Mounting,
        fixed: bool,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        let change = self.mount_manually(tracker, mounting, fixed, solver)?;
        if change != Change::None {
            self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
        }
        Ok(change)
    }

    pub(super) fn cmd_rename_dongle(
        &mut self,
        id: &str,
        name: Option<&str>,
    ) -> Result<Change, CommandError> {
        let current = self.profiles.devices.dongles.get(id);
        if current.is_none() && !self.dongles.iter().any(|row| row.id.0.as_ref() == id) {
            return Err(CommandError::NotFound);
        }
        if current.and_then(|config| config.custom_name.as_deref()) == name {
            return Ok(Change::None);
        }
        self.profiles
            .devices
            .dongles
            .entry(id.to_owned())
            .or_default()
            .custom_name = name.map(str::to_owned);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_rename_tracker(
        &mut self,
        id: &str,
        name: Option<&str>,
    ) -> Result<Change, CommandError> {
        let config = if let Some(config) = self.profiles.devices.trackers.get_mut(id) {
            config
        } else {
            let hardware_id = id.parse().map_err(|_| CommandError::NotFound)?;
            if self.trackers.by_hardware_id(&hardware_id).is_none() {
                return Err(CommandError::NotFound);
            }
            if name.is_none() {
                return Ok(Change::None);
            }
            self.profiles
                .devices
                .trackers
                .entry(hardware_id.to_string())
                .or_default()
        };
        if config.custom_name.as_deref() == name {
            return Ok(Change::None);
        }
        config.custom_name = name.map(str::to_owned);
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_tracker_magnetometer(
        &mut self,
        id: &str,
        enabled: bool,
    ) -> Result<Change, CommandError> {
        if let Some(config) = self.profiles.devices.trackers.get_mut(id) {
            if config.mag_enabled == Some(enabled) {
                return Ok(Change::None);
            }
            config.mag_enabled = Some(enabled);
        } else {
            let hardware_id = id.parse().map_err(|_| CommandError::NotFound)?;
            if self.trackers.by_hardware_id(&hardware_id).is_none() {
                return Err(CommandError::NotFound);
            }
            self.profiles
                .devices
                .trackers
                .entry(hardware_id.to_string())
                .or_default()
                .mag_enabled = Some(enabled);
        }
        Ok(Change::Persistent)
    }

    pub(super) fn cmd_set_mount_position(
        &mut self,
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Bone,
        position: Option<[f32; 3]>,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let input = self.inputs.get(&tracker).ok_or(CommandError::NotFound)?;
        if row.assigned_bone != Some(bone) || !input.is_mountable_imu() {
            return Err(CommandError::Precondition("expected an assigned IMU"));
        }
        let positions = &mut self.profiles.user.mount_positions;
        let previous = match position {
            Some(point) => {
                if !dangofbt_state::UserProfile::valid_mount_position(point) {
                    return Err(CommandError::Precondition("invalid mount position"));
                }
                positions.insert(bone, point)
            }
            None => positions.remove(&bone),
        };
        Ok(Change::persistent(previous != position))
    }

    pub(super) fn cmd_set_tracker_bone_offset(
        &mut self,
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Bone,
        offset: [f32; 3],
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        self.check_epoch(epoch)?;
        if !offset.iter().all(|v| v.is_finite()) {
            return Err(CommandError::Precondition("invalid bone offset"));
        }
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let assigned_bone = row.assigned_bone;
        let identity = row.identity.clone();
        let mut changed = false;
        let mut updated_pos = None;
        if let Some(input) = self.inputs.get_mut(&tracker)
            && input.bone_offsets.get(&bone).copied() != Some(offset)
        {
            input.bone_offsets.insert(bone, offset);
            input.position = input.effective_position(assigned_bone);
            updated_pos = input.position.map(|(_, p)| p.0);
            changed = true;
        }
        if changed {
            if assigned_bone == Some(bone) {
                self.invalidate_step_for_edit(tracker);
            }
            let revision = self.changed();
            if let Some(telemetry) = self.trackers.telemetry_mut(tracker) {
                *telemetry.position_m = updated_pos;
                *telemetry.row_revision = revision;
            }
            if assigned_bone == Some(bone) {
                self.sync_bone(assigned_bone, solver);
                self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, false, sink);
            }
        }
        let durable = match identity {
            TrackerIdentity::Persistent(id) => {
                let entry = self
                    .profiles
                    .devices
                    .trackers
                    .entry(id.to_string())
                    .or_default();
                if entry.bone_offsets.get(&bone).copied() == Some(offset) {
                    false
                } else {
                    entry.bone_offsets.insert(bone, offset);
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

    fn assign(
        &mut self,
        tracker: TrackerKey,
        bone: Option<Bone>,
        swap_with: Option<TrackerKey>,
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
        self.invalidate_step_for_edit(tracker);
        solver.clear_supine_foot_reset();
        self.glove.invalidate(tracker);
        let physical = self.trackers.hand_slot_class(tracker) == Some(HandSlotClass::Physical)
            || swap_with.is_some_and(|key| {
                self.trackers.hand_slot_class(key) == Some(HandSlotClass::Physical)
            });
        let revision = self.changed();
        let displaced = self
            .trackers
            .assign(tracker, bone, revision)
            .expect("assignment target is registered");
        if let Some(other) = displaced {
            self.glove.invalidate(other);
        }
        let second = if let Some(other) = swap_with {
            self.trackers
                .assign(other, prev, revision)
                .expect("swap target was validated");
            Some((other, prev))
        } else {
            displaced.map(|key| (key, None))
        };
        for affected in prev.into_iter().chain(bone) {
            if let Some(side) = hand_side_for_bone(affected) {
                if !physical {
                    continue;
                }
                solver.reset_fallback_hand_velocity(side);
            }
            self.heading.invalidate_bone_mounting(affected, true);
        }
        let mut durable = false;
        for (key, role) in std::iter::once((tracker, bone)).chain(second) {
            self.calibration
                .resets
                .invalidate_step_baseline(super::super::tracker_key_id(key));
            let default_mounting = role.and_then(|bone| {
                self.trackers
                    .calibration(key)
                    .filter(|cal| cal.last_mounting_method == MountingMethod::Manual)
                    .map(|_| default_manual_mounting(bone))
            });
            if let Some(mounting) = default_mounting
                && let Some(input) = self.inputs.get_mut(&key)
            {
                let alignment = mounting.into_space();
                input.manual_mounting = mounting;
                input.calibration.heading_alignment = alignment;
                if input.position.is_some() {
                    input.calibration.heading_correction = alignment;
                }
                input.yaw_smoothing = None;
            }
            self.invalidate_continuous_calibration_mounting(key, true);
            if let Some(input) = self.inputs.get_mut(&key) {
                input.sync_reliable_reference(role);
                input.clear_last_sent();
                input.position = input.effective_position(role);
            }
            let persistent_id = match &self
                .trackers
                .get(key)
                .expect("assigned or displaced tracker remains registered")
                .identity
            {
                TrackerIdentity::Persistent(id) => Some(id.clone()),
                TrackerIdentity::Ephemeral { .. } => None,
            };
            if let Some(id) = persistent_id {
                self.handoff_invalidate_hardware_id(&id);
                self.profiles.devices.set_assignment(&id, role);
                if let Some(mounting) = default_mounting {
                    self.profiles.devices.set_mounting(&id, mounting, false);
                }
                durable = true;
            } else {
                self.handoff_clear_tracker(key);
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
        let mut single_intended: [Option<(TrackerKey, bool)>; dangofbt_domain::BONE_COUNT] =
            [None; dangofbt_domain::BONE_COUNT];
        let mut wrist_external: [Option<(TrackerKey, bool)>; 2] = [None; 2];
        let mut wrist_physical: [Option<(TrackerKey, bool)>; 2] = [None; 2];

        for row in self.trackers.iter() {
            let intended_bone = self
                .trackers
                .facts(row.key)
                .and_then(|facts| facts.intended_bone)
                .or_else(|| row.hardware.as_deref().and_then(|meta| meta.intended_role));
            let Some(bone) = intended_bone else {
                continue;
            };
            let present = row.status.is_present();
            let slot = if let Some(side) = hand_side_for_bone(bone) {
                match HandSlotClass::for_identity(&row.identity) {
                    HandSlotClass::External => &mut wrist_external[side],
                    HandSlotClass::Physical => &mut wrist_physical[side],
                }
            } else {
                &mut single_intended[bone.index()]
            };
            match *slot {
                None => *slot = Some((row.key, present)),
                Some((_, false)) if present => *slot = Some((row.key, true)),
                _ => {}
            }
        }

        // Compute exact target role per tracker and apply only the diff so unchanged winners
        // preserve calibration, joint axes, and handoff state.
        let mut desired: Vec<(TrackerKey, Option<Bone>)> = Vec::new();
        for row in self.trackers.iter() {
            let mut target = None;
            for bone in Bone::ALL {
                if let Some(side) = hand_side_for_bone(bone) {
                    if wrist_external[side].is_some_and(|(k, _)| k == row.key)
                        || wrist_physical[side].is_some_and(|(k, _)| k == row.key)
                    {
                        target = Some(bone);
                        break;
                    }
                } else if single_intended[bone.index()].is_some_and(|(k, _)| k == row.key) {
                    target = Some(bone);
                    break;
                }
            }
            if row.assigned_bone != target {
                desired.push((row.key, target));
            }
        }

        let mut change = Change::None;
        // Unassign displaced/non-winning trackers first so subsequent assignments do not
        // collide with a tracker that is vacating its slot.
        for &(key, target) in &desired {
            if target.is_none() {
                change.merge_edit(self.assign(key, None, None, solver)?);
            }
        }
        for &(key, target) in &desired {
            if target.is_some() {
                change.merge_edit(self.assign(key, target, None, solver)?);
            }
        }
        Ok(change)
    }

    fn mount_manually(
        &mut self,
        tracker: TrackerKey,
        mounting: Mounting,
        fixed: bool,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        let row = self.trackers.get(tracker).ok_or(CommandError::NotFound)?;
        let bone = row.assigned_bone;
        if fixed && bone.is_none() {
            return Err(CommandError::Precondition(
                "assign a body part before fixing its mounting",
            ));
        }
        let identity = row.identity.clone();
        let cal = self
            .trackers
            .calibration(tracker)
            .ok_or(CommandError::NotFound)?;
        let alignment = mounting.into_space();
        if let Some(input) = self.inputs.get_mut(&tracker) {
            if row.mounting_fixed == fixed
                && input.manual_mounting == mounting
                && input.calibration.heading_alignment == alignment
                && !cal.needs_mounting_reset
                && cal.last_mounting_method == MountingMethod::Manual
            {
                return Ok(Change::None);
            }
            self.calibration.step_sides = None;
            self.calibration.step_epoch = None;
            self.calibration
                .resets
                .invalidate_step_baseline(super::super::tracker_key_id(tracker));
            solver.clear_supine_foot_reset();
            input.manual_mounting = mounting;
            input.calibration.heading_alignment = alignment;
            if input.position.is_some() {
                input.calibration.heading_correction = alignment;
            }
            input.yaw_smoothing = None;
            self.invalidate_continuous_calibration_mounting(tracker, true);
            if let Some(input) = self.inputs.get_mut(&tracker) {
                input.position = input.effective_position(bone);
            }
        } else if !matches!(identity, TrackerIdentity::Persistent(_)) {
            return Err(CommandError::NotFound);
        }
        let change = if let TrackerIdentity::Persistent(id) = &identity {
            self.handoff_invalidate_hardware_id(id);
            self.profiles.devices.set_mounting(id, mounting, fixed);
            Change::Persistent
        } else {
            self.handoff_clear_tracker(tracker);
            Change::Transient
        };
        self.trackers
            .complete_mounting_reset(tracker, MountingMethod::Manual)
            .expect("mounting target is registered");
        let revision = self.changed();
        self.trackers
            .set_mounting_fixed(tracker, fixed, revision)
            .expect("mounting target is registered");
        self.glove.invalidate(tracker);
        self.sync_bone(bone, solver);
        Ok(change)
    }

    pub(super) fn forget_device(
        &mut self,
        hardware_id: &HardwareTrackerId,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        self.handoff_invalidate_hardware_id(hardware_id);
        let durable = self.profiles.devices.forget_tracker(hardware_id);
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

    pub(super) fn forget_wifi_device(
        &mut self,
        device: &str,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        self.handoff_invalidate_udp_device(device);
        let before = self.profiles.devices.trackers.len();
        self.profiles.devices.trackers.retain(|id, _| {
            !id.strip_prefix("udp:")
                .and_then(|rest| rest.rsplit_once(':'))
                .is_some_and(|(host, _)| host.eq_ignore_ascii_case(device))
        });
        let mut durable = self.profiles.devices.trackers.len() != before;
        let allowed = self.profiles.devices.allowed_udp_devices.len();
        self.profiles
            .devices
            .allowed_udp_devices
            .retain(|id| !id.eq_ignore_ascii_case(device));
        durable |= self.profiles.devices.allowed_udp_devices.len() != allowed;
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
            self.handoff_clear_tracker(key);
            self.detach(key, true, solver);
        }
        Ok(if durable {
            Change::Persistent
        } else {
            Change::Transient
        })
    }
}
