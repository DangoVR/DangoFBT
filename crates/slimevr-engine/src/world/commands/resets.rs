use slimevr_domain::{
    Bone, CommandError, MonoTime, ResetKind, Rotation, TrackerIdentity, TrackerKey,
};
use slimevr_solver::{
    AutoBoneFailure, HeightCalibrationStatus, ResetAvailability, ResetLifecycle, ResetTracker,
    SkeletonSolver, has_yaw, tracker_yaw,
};
use slimevr_state::MountingMethod;

use super::Change;
use crate::EngineSink;
use crate::world::tracker_input::{TrackerMotion, orientation_to_deg};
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

    pub(super) fn cmd_set_pause_tracking(
        &mut self,
        paused: bool,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.paused == paused {
            return Ok(Change::None);
        }
        self.paused = paused;
        solver.set_paused(paused);
        if paused {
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

    pub(super) fn cmd_cancel_step_mounting(&mut self) -> Result<Change, CommandError> {
        if self.calibration.resets.lifecycle() != ResetLifecycle::Running {
            return Ok(Change::None);
        }
        self.calibration.resets.cancel();
        Ok(Change::Transient)
    }

    pub(super) fn cmd_start_height_calibration(
        &mut self,
        at: MonoTime,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if self.calibration.height_in_progress || self.autobone_busy() {
            return Err(CommandError::Busy);
        }
        self.invalidate_autobone(AutoBoneFailure::Cancelled, false, sink);
        self.calibration.height.start(at);
        self.calibration.height_in_progress = true;
        Ok(Change::Transient)
    }

    pub(super) fn cmd_cancel_height_calibration(&mut self) -> Result<Change, CommandError> {
        if !self.calibration.height_in_progress {
            return Ok(Change::None);
        }
        self.calibration.height.cancel();
        self.calibration.height_in_progress = false;
        Ok(Change::Transient)
    }

    pub(super) fn reset(
        &mut self,
        at: MonoTime,
        kind: &ResetKind,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        if matches!(kind, ResetKind::ClearMounting) {
            self.calibration.resets.apply(at, kind, &mut []);
            return Ok(self.clear_mounting(solver));
        }
        self.prepare_resets();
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
        match self
            .calibration
            .resets
            .apply(at, kind, &mut self.calibration.reset_scratch)
        {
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
            self.calibration.last_full_reset = Some(at);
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
        self.calibration.reset_keys.clear();
        self.calibration
            .reset_keys
            .extend(self.trackers.iter().map(|row| row.key));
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
            self.invalidate_stay_aligned(key);
            if let Some(input) = self.inputs.get_mut(&key) {
                input.position = input.effective_position(bone);
            }
            self.trackers
                .clear_mounting_reset(key)
                .expect("clear mounting target remained registered");
            if let TrackerIdentity::Persistent(id) = &identity
                && let Some(config) = self.profiles.devices.trackers.get_mut(&id.to_string())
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

    pub(in crate::world) fn invalidate_stay_aligned(&mut self, key: TrackerKey) {
        let stay_aligned = self.profiles.stay_aligned_enabled;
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

    pub(super) fn prepare_resets(&mut self) {
        self.calibration.reset_keys.clear();
        self.calibration.reset_scratch.clear();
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
            self.calibration.reset_keys.push(row.key);
            self.calibration.reset_scratch.push(ResetTracker {
                tracker_id: Some(tracker_key_id(row.key)),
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

    pub(super) fn commit_resets(
        &mut self,
        at: MonoTime,
        kind: Option<&ResetKind>,
        solver: &mut SkeletonSolver,
    ) -> bool {
        let mut saved = false;
        let stay_aligned = self.profiles.stay_aligned_enabled;
        for index in 0..self.calibration.reset_keys.len() {
            let key = self.calibration.reset_keys[index];
            let reset = self.calibration.reset_scratch[index];
            let mut drift_update = None;
            let clear_yaw = {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("reset target remained registered");
                if matches!(kind, Some(ResetKind::Full | ResetKind::Yaw))
                    && !is_output_transport(input.origin)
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
                let rev = self.revisions.advance_telemetry();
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
            let save_mounting = self.profiles.settings.save_mounting_reset()
                && reset.mounting_applied
                && matches!(kind, None | Some(ResetKind::MountingPose { .. }));
            if (clear_mounting || save_mounting)
                && let Some(row) = self.trackers.get(key)
                && let TrackerIdentity::Persistent(id) = &row.identity
                && let Some(config) = self.profiles.devices.trackers.get_mut(&id.to_string())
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
        let stay_aligned = self.profiles.stay_aligned_enabled;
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
            self.sync_bone(assigned, solver);
        }
        if completed_any {
            solver.reset_filters();
            self.changed();
        }
    }

    pub(super) fn refresh_stay_aligned(&mut self, solver: &mut SkeletonSolver) {
        let mut bumped = false;
        let stay_aligned = self.profiles.stay_aligned_enabled;
        let next_rev = slimevr_domain::Revision(self.revisions.overview_revision.0 + 1);
        for (&key, input) in &mut self.inputs {
            input.yaw.on_continuity_gap();
            input.recalibrate(stay_aligned);
            let locked = input.stay_aligned_locked();
            let yaw_deg = input.stay_aligned_yaw_deg(stay_aligned);
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered Stay Aligned tracker");
            if *row.stay_aligned_locked != locked || *row.stay_aligned_yaw_deg != yaw_deg {
                *row.stay_aligned_locked = locked;
                *row.stay_aligned_yaw_deg = yaw_deg;
                *row.row_revision = next_rev;
                bumped = true;
            }
        }
        if bumped {
            self.revisions.overview_revision = next_rev;
            self.revisions.urgent_overview_revision = next_rev;
        }
        for bone in Bone::ALL {
            if self.trackers.assigned_to(bone).is_some() {
                self.sync_bone(Some(bone), solver);
            }
        }
    }
}
