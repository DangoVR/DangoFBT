use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, MonoTime, Point, PoseTime, RawSample, Revision, Rotation, RoutingOutput,
    SensorSpace, TrackerKey, TrackerStatus, TrackingSpace, TransportOrigin, Vector, WorldSpace,
};
use dangofbt_solver::{HeightObservation, SkeletonSolver};
#[cfg(test)]
use dangofbt_state::TrackerFacts;
use dangofbt_state::{
    BridgeTopology, ChecklistContext, MountingProjection, OverviewBuilder, OverviewSnapshot,
    RestorePlacementOutcome, TrackerWarmupState, hand_side_for_bone,
};

use super::telemetry::{FALLBACK_GROUPS, WARMUP_EVAL_INTERVAL, fallback_group_index};
use super::tracker_input::{
    opt_array_changed, opt_f32_changed, opt_quat_changed, orientation_to_deg,
    quat_moved_past_euler_deadband,
};
use super::{Orientation, World, tap_detection};
use crate::{EngineEffect, EngineSink};

const ANKLE_SOURCES: [Bone; 4] = [
    Bone::LeftLowerLeg,
    Bone::RightLowerLeg,
    Bone::LeftFoot,
    Bone::RightFoot,
];

#[derive(Debug, Default, PartialEq, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct GloveReference {
    controller: Option<TrackerKey>,
    wrist: Option<TrackerKey>,
    forearm: Option<TrackerKey>,
}

struct ObservedSample {
    position_updated: bool,
    tps: Option<u16>,
    status: TrackerStatus,
    calibrated: Option<Orientation>,
    resolved_position: Option<(PoseTime, Point<WorldSpace>)>,
    prev_raw_xyzw: Option<[f32; 4]>,
    latest_raw_attitude: Option<Rotation<SensorSpace, TrackingSpace>>,
    continuous_calibration_locked: bool,
    continuous_calibration_yaw_deg: Option<f32>,
    continuous_calibration_sigma_deg: Option<f32>,
    mounting_mismatch_deg: Option<f32>,
    accel_calibration_anomaly_mps2: Option<f32>,
    origin: TransportOrigin,
    linear_accel: Option<Vector<WorldSpace>>,
}

struct SampleDisplayFields {
    rotation_xyzw: Option<[f32; 4]>,
    raw_rotation_xyzw: Option<[f32; 4]>,
    accel_mps2: Option<[f32; 3]>,
    position_m: Option<[f32; 3]>,
    mag_ut: Option<[f32; 3]>,
    rotation_deg: Option<[f32; 3]>,
    raw_rotation_deg: Option<[f32; 3]>,
    raw_moved: bool,
}

impl World {
    pub(crate) fn expire(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        let udp_disconnect = self.profiles.udp_disconnect_after;
        self.next_watchdog = None;
        // Each expired row is synchronized before deciding the next deadline.
        // A single sensor can pass multiple watchdog boundaries during a host stall.
        let mut after = None;
        loop {
            use std::ops::Bound::{Excluded, Unbounded};
            let start = after.map_or(Unbounded, Excluded);
            let Some((&key, input)) = self.inputs.range_mut((start, Unbounded)).next() else {
                break;
            };
            after = Some(key);
            let mut expired = false;
            while input
                .watchdog_at(udp_disconnect)
                .is_some_and(|deadline| deadline <= at)
            {
                input.transport_status = input.watch_status();
                expired = true;
            }
            if expired {
                let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
                let keep_resting = input.transport_status
                    == TrackerStatus::Active(ActiveStatus::Sleeping)
                    && input.heading_locked;
                if !keep_resting {
                    input.heading_locked = false;
                }
                let locked = keep_resting && !self.continuous_calibration_bypassed;
                let disconnected = input.transport_status == TrackerStatus::Disconnected;
                if matches!(
                    input.transport_status,
                    TrackerStatus::Active(ActiveStatus::Sleeping | ActiveStatus::TimedOut)
                ) {
                    input.heading_gap_pending = true;
                }
                if input.origin.policy().supports_wom_sleep() {
                    match input.transport_status {
                        TrackerStatus::Active(ActiveStatus::Sleeping) => {
                            input.wom_slept = true;
                            input.silent_timeout_wake = false;
                            input.pending_unannounced_nonce = None;
                        }
                        TrackerStatus::Active(ActiveStatus::TimedOut)
                            if !input.shutdown_announced =>
                        {
                            input.silent_timeout_wake = true;
                        }
                        _ => {}
                    }
                }
                let is_wrist_controller = bone.is_some_and(|b| {
                    hand_side_for_bone(b)
                        .is_some_and(|side| self.trackers.hand_controller(side) == Some(key))
                });
                if disconnected {
                    input.temp_history.clear();
                    input.clear_heading_histories();
                    input.clear_accel_anomaly();
                    if let Some(bone) = bone
                        && !is_wrist_controller
                    {
                        self.heading.invalidate_bone_drift(bone);
                    }
                } else if input.transport_status == TrackerStatus::Active(ActiveStatus::TimedOut)
                    && let Some(bone) = bone
                    && !is_wrist_controller
                {
                    self.heading.on_continuity_gap(bone);
                }
                let revision = self.changed();
                let telemetry = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("watchdog tracker exists");
                *telemetry.row_revision = revision;
                *telemetry.tps = 0;
                *telemetry.continuous_calibration_locked = locked;
                if disconnected {
                    *telemetry.ping_ms = None;
                    *telemetry.continuous_calibration_yaw_deg = None;
                    *telemetry.continuous_calibration_sigma_deg = None;
                    *telemetry.mounting_mismatch_deg = None;
                    *telemetry.accel_calibration_anomaly_mps2 = None;
                    *telemetry.warmup_state = TrackerWarmupState::Unknown;
                }
                self.sync_status(key, solver);
            }
            let deadline = self.inputs[&key].watchdog_at(udp_disconnect);
            if let Some(deadline) = deadline {
                self.next_watchdog = Some(
                    self.next_watchdog
                        .map_or(deadline, |next| next.min(deadline)),
                );
            }
        }
    }

    pub(super) fn check_pending_wake_nonces(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        let expired: Vec<(TrackerKey, u32)> = self
            .inputs
            .iter_mut()
            .filter_map(|(&key, input)| {
                let (nonce, deadline) = input.pending_unannounced_nonce?;
                if at >= deadline {
                    input.pending_unannounced_nonce = None;
                    Some((key, nonce))
                } else {
                    None
                }
            })
            .collect();
        for (key, nonce) in expired {
            let rejected_startup_handoff = self.handoff_has_unverified_restore(key);
            let _ = self.handoff_observe_boot_nonce(key, nonce);
            self.invalidate_rebooted_tracker(key, rejected_startup_handoff, solver);
        }
    }

    pub(super) fn expire_firmware_notices(&mut self, at: MonoTime) {
        for (&key, input) in &mut self.inputs {
            let power_expired = input
                .power_notice_expires_at
                .is_some_and(|deadline| at >= deadline);
            let calibration_expired = input
                .calibration_notice_expires_at
                .is_some_and(|deadline| at >= deadline);
            if !power_expired && !calibration_expired {
                continue;
            }
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered firmware-notice tracker");
            let mut changed = false;
            if power_expired {
                input.power_notice_expires_at = None;
                changed |= row.firmware_state.power_phase.take().is_some();
            }
            if calibration_expired {
                input.calibration_notice_expires_at = None;
                changed |= row.firmware_state.calibration.take().is_some();
            }
            if changed {
                *row.row_revision = self.revisions.advance_telemetry();
            }
        }
    }

    pub(super) fn sync_status(&mut self, key: TrackerKey, solver: &mut SkeletonSolver) {
        let status = self.inputs[&key].status();
        let row = self
            .trackers
            .get(key)
            .expect("all active inputs have a tracker row");
        if row.status == status {
            return;
        }
        let prev_present = row.status.is_present();
        let now_present = status.is_present();
        let present_changed = prev_present != now_present;
        let active_changed = row.status.active().is_some() != status.active().is_some();
        let ok_changed = (row.status == TrackerStatus::Active(ActiveStatus::Ok))
            != (status == TrackerStatus::Active(ActiveStatus::Ok));
        let bone = row.assigned_bone;
        let is_wrist_controller = bone.is_some_and(|b| {
            hand_side_for_bone(b)
                .is_some_and(|side| self.trackers.hand_controller(side) == Some(key))
        });
        let revision = self.changed();
        self.trackers
            .set_status(key, status, revision)
            .expect("all active inputs have a tracker row");
        self.topology_dirty = true;
        if let Some(input) = self.inputs.get_mut(&key) {
            let telemetry = self
                .trackers
                .telemetry_mut(key)
                .expect("status-updated tracker");
            input.clear_firmware_notices(telemetry.firmware_state);
            // Power(Wake) can arrive after the first rest report of the new session.
            if matches!(
                status,
                TrackerStatus::Active(ActiveStatus::Sleeping | ActiveStatus::TimedOut)
            ) {
                input.firmware_rest = None;
                telemetry.firmware_state.tracker_rest = None;
                telemetry.firmware_state.fusion_rest = None;
            }
            if !now_present {
                input.last_firmware_calibration = None;
                input.clear_last_sent();
                input.temp_history.clear();
                input.clear_heading_histories();
                input.clear_accel_anomaly();
            } else if !prev_present {
                input.first_seen = self.last_engine_at;
                input.temp_history.clear();
            }
            if is_wrist_controller && status != super::OK {
                input.position = None;
                input.raw_position = None;
                input.clear_last_sent();
            } else if status != super::OK
                && input.position.is_some()
                && let Some(bone) = bone.filter(|b| ANKLE_SOURCES.contains(b))
            {
                input.clear_ankle_position();
                solver.clear_position(bone);
            }
        }
        if status != TrackerStatus::Active(ActiveStatus::Ok) {
            self.glove.invalidate(key);
        }
        if !now_present {
            if let Some(bone) = bone
                && !is_wrist_controller
            {
                self.heading.invalidate_bone_drift(bone);
            }
        } else if !prev_present
            && let Some(bone) = bone
            && !is_wrist_controller
        {
            self.heading.on_continuity_gap(bone);
        }
        if !now_present && let Some(telemetry) = self.trackers.telemetry_mut(key) {
            *telemetry.tps = 0;
            *telemetry.continuous_calibration_locked = false;
            *telemetry.continuous_calibration_yaw_deg = None;
            *telemetry.continuous_calibration_sigma_deg = None;
            *telemetry.mounting_mismatch_deg = None;
            *telemetry.accel_calibration_anomaly_mps2 = None;
            *telemetry.warmup_state = TrackerWarmupState::Unknown;
            *telemetry.firmware_state = dangofbt_state::TrackerFirmwareState::default();
        } else if present_changed {
            self.refresh_warmup_for(key, self.last_engine_at);
        }
        self.telemetry
            .connection_health
            .on_status(self.last_engine_at, key, status);
        if let Some(drift) = self.telemetry.drift_estimators.get_mut(&key)
            && !status.is_present()
        {
            drift.on_disconnect();
        }
        self.recompute_fallback(solver);
        if present_changed || active_changed || bone.and_then(hand_side_for_bone).is_some() {
            self.sync_bone(bone, solver);
        }
        if ok_changed && bone == Some(Bone::Head) {
            self.bump_calibration_status();
        }
        if present_changed {
            self.try_restore_head(solver);
        }
    }

    pub(super) fn try_restore_head(&mut self, solver: &mut SkeletonSolver) {
        let head_occupied = self.trackers.assigned_to(Bone::Head).is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        if head_occupied {
            return;
        }
        let candidate = self
            .trackers
            .iter()
            .filter(|row| row.status.is_present() && row.assigned_bone.is_none())
            .filter_map(|row| {
                let input = self.inputs.get(&row.key)?;
                if input.intended_role != Some(Bone::Head)
                    || self.manually_unassigned_head.contains(&row.key)
                {
                    return None;
                }
                let priority = input.origin.policy().head_priority()?;
                Some((priority, row.key.slot, row.key))
            })
            .min()
            .map(|(_, _, key)| key);
        let Some(cand_key) = candidate else {
            return;
        };
        let prev_occupant = self.trackers.assigned_to(Bone::Head);
        let method = self
            .trackers
            .calibration(cand_key)
            .map_or(dangofbt_state::MountingMethod::Manual, |cal| {
                cal.last_mounting_method
            });
        let revision = self.changed();
        let RestorePlacementOutcome::Restored { displaced } = self
            .trackers
            .restore_placement(cand_key, Bone::Head, method, revision)
            .expect("registered head candidate")
        else {
            return;
        };
        let _ = prev_occupant;
        if let Some(occ_key) = displaced
            && occ_key != cand_key
            && let Some(occ_input) = self.inputs.get_mut(&occ_key)
        {
            occ_input.sync_reliable_reference(None);
            occ_input.clear_last_sent();
            occ_input.position = occ_input.effective_position(None);
        }
        let applying = self.continuous_calibration_applying();
        if let Some(cand_input) = self.inputs.get_mut(&cand_key) {
            cand_input.sync_reliable_reference(Some(Bone::Head));
            cand_input.recalibrate(applying);
            cand_input.clear_last_sent();
            cand_input.position = cand_input.effective_position(Some(Bone::Head));
        }
        self.sync_bone(Some(Bone::Head), solver);
        self.topology_dirty = true;
    }

    pub(super) fn refresh_warmup_for(&mut self, key: TrackerKey, now: MonoTime) {
        let Some(input) = self.inputs.get(&key) else {
            return;
        };
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let imu_type = self.trackers.facts(key).and_then(|f| f.imu_type);
        let next = input.temp_history.evaluate(
            now,
            input.first_seen,
            row.status.is_present(),
            input.is_reliable_reference,
            imu_type,
        );
        if row.warmup_state != next {
            let revision = self.telemetry_changed();
            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                *telemetry.warmup_state = next;
                *telemetry.row_revision = revision;
            }
        }
    }

    pub(super) fn refresh_warmup_states(&mut self, at: MonoTime) {
        if self.telemetry.last_warmup_eval_at.is_some_and(|last| {
            at.checked_since(last)
                .is_none_or(|dt| dt < WARMUP_EVAL_INTERVAL)
        }) {
            return;
        }
        self.telemetry.last_warmup_eval_at = Some(at);
        for (&key, input) in &self.inputs {
            let Some(row) = self.trackers.get(key) else {
                continue;
            };
            let status = row.status;
            let imu_type = self.trackers.facts(key).and_then(|f| f.imu_type);
            let next = input.temp_history.evaluate(
                at,
                input.first_seen,
                status.is_present(),
                input.is_reliable_reference,
                imu_type,
            );
            if row.warmup_state != next {
                let revision = self.revisions.advance_telemetry();
                if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                    *telemetry.warmup_state = next;
                    *telemetry.row_revision = revision;
                }
            }
            let wom_armed = input.wom_deadline.is_some_and(|deadline| {
                at.as_duration() <= deadline.as_duration() + super::tracker_input::WOM_WINDOW
            });
            self.telemetry
                .connection_health
                .check_freeze(at, key, status, wom_armed);
        }
    }

    pub(super) fn recompute_fallback(&mut self, solver: &mut SkeletonSolver) {
        let enabled = self.profiles.settings.fallback_tracking();
        let mut live_in_group = [false; FALLBACK_GROUPS.len()];
        let mut group_counts = [0u8; FALLBACK_GROUPS.len()];
        for row in self.trackers.iter() {
            let Some(bone) = row.assigned_bone else {
                continue;
            };
            let Some(group_idx) = fallback_group_index(bone) else {
                continue;
            };
            let Some(facts) = self.trackers.facts(row.key) else {
                continue;
            };
            if facts.origin.policy().is_external_output() {
                continue;
            }
            group_counts[group_idx] = group_counts[group_idx].saturating_add(1);
            if matches!(
                row.status,
                TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
            ) {
                live_in_group[group_idx] = true;
            }
        }

        let mut next_fallback_bones = 0u64;
        let mut updates: Vec<(TrackerKey, Option<Bone>, bool, bool)> = Vec::new();
        for row in self.trackers.iter() {
            let is_dead = matches!(
                row.status,
                TrackerStatus::Disconnected
                    | TrackerStatus::Error
                    | TrackerStatus::Active(ActiveStatus::TimedOut)
            );
            // HID trackers use Wake-on-Motion (WOM); a missed WOM packet trips the 2 s HID
            // timeout (`Active(TimedOut)`), where clearing solver input to a guessed fallback
            // pose would snap stationary limbs and drop heading state instead of holding the
            // last real orientation. Restrict offline fallback persistence to non-HID origins.
            let is_fallback_eligible = self.trackers.facts(row.key).is_some_and(|facts| {
                let policy = facts.origin.policy();
                !policy.is_external_output() && !policy.supports_wom_sleep()
            });
            let active_fallback = enabled
                && is_fallback_eligible
                && is_dead
                && row.assigned_bone.is_some_and(|bone| {
                    fallback_group_index(bone).is_some_and(|group_idx| {
                        live_in_group[group_idx] && group_counts[group_idx] > 1
                    })
                });
            if active_fallback && let Some(bone) = row.assigned_bone {
                next_fallback_bones |= 1 << bone.index();
            }
            if row.fallback_active != active_fallback {
                updates.push((
                    row.key,
                    row.assigned_bone,
                    active_fallback,
                    row.status.is_present(),
                ));
            }
        }

        if next_fallback_bones != self.telemetry.fallback_physical_bones {
            self.telemetry.fallback_physical_bones = next_fallback_bones;
            self.topology_dirty = true;
        }
        if !updates.is_empty() {
            let revision = self.changed();
            for (key, bone, active_fallback, is_present) in updates {
                if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                    *telemetry.fallback_active = active_fallback;
                    *telemetry.row_revision = revision;
                }
                if is_present {
                    self.sync_bone(bone, solver);
                }
            }
        }
    }

    /// Returns `true` when `key` is an assigned wrist controller with exact `Active(Ok)` status,
    /// no fallback flag, and a usable live positional observation (6DoF or position-only target).
    pub(super) fn is_wrist_controller_usable(&self, key: TrackerKey) -> bool {
        let Some(row) = self.trackers.get(key) else {
            return false;
        };
        if row.fallback_active || row.status != TrackerStatus::Active(ActiveStatus::Ok) {
            return false;
        }
        let Some(input) = self.inputs.get(&key) else {
            return false;
        };
        input.position.is_some()
    }

    pub(crate) fn expire_leg_positions(&mut self, at: MonoTime, solver: &mut SkeletonSolver) {
        for bone in ANKLE_SOURCES {
            if !solver.has_active_input(bone).1 {
                continue;
            }
            // Rotation-only packets keep the tracker online but cannot refresh an ankle target.
            if let Some(key) = self.trackers.assigned_to(bone)
                && let Some(input) = self.inputs.get_mut(&key)
            {
                if input.status() == super::OK && super::step_mounting::fresh_position(input, at) {
                    continue;
                }
                input.clear_ankle_position();
            }
            solver.clear_position(bone);
        }
    }

    pub(super) fn sync_bone(&mut self, bone: Option<Bone>, solver: &mut SkeletonSolver) {
        let Some(bone) = bone else {
            return;
        };
        self.sync_glove_bone(bone, solver);
        if let Some(side) = hand_side_for_bone(bone) {
            self.sync_wrist_bone(bone, side, solver);
            return;
        }
        let assigned_key = self.trackers.assigned_to(bone).filter(|&key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        let input = assigned_key.and_then(|key| self.inputs.get(&key));
        let bit = 1 << bone.index();
        let prev_physical = self.telemetry.tracked_physical_bones;
        if input.is_some_and(|input| !input.origin.policy().is_external_output()) {
            self.telemetry.tracked_physical_bones |= bit;
        } else {
            self.telemetry.tracked_physical_bones &= !bit;
        }
        let cal_changed = self.telemetry.tracked_physical_bones != prev_physical;
        if input.is_some_and(|input| input.raw.is_some() || input.position.is_some()) {
            self.telemetry.active_inputs |= bit;
        } else {
            self.telemetry.active_inputs &= !bit;
        }
        let next_orientation = input.and_then(|input| input.calibrated);
        let next_rotation_at = input
            .filter(|_| next_orientation.is_some())
            .and_then(|input| input.last_rotation_at);
        let prev_orientation = self.orientations[bone.index()];
        self.last_rotation_at[bone.index()] = next_rotation_at;
        if prev_orientation != next_orientation {
            self.orientations[bone.index()] = next_orientation;
        }
        let is_fallback = assigned_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.fallback_active)
        });
        let is_active = assigned_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.active().is_some() && !row.fallback_active)
        });
        if let Some(key) = assigned_key
            && !is_fallback
            && let Some(input) = self.inputs.get_mut(&key)
        {
            if let (Some((at, _)), Some(rotation)) = (input.raw, input.calibrated)
                && input.last_sent_rotation != Some(rotation)
            {
                solver.set_rotation(bone, at, rotation);
                input.last_sent_rotation = Some(rotation);
            }
            if is_active {
                if let Some((at, position)) = input.position
                    && input.last_sent_position != Some(position)
                {
                    solver.set_position_at(bone, at, position);
                    input.last_sent_position = Some(position);
                }
            } else if bone != Bone::Head {
                solver.clear_position(bone);
                input.last_sent_position = None;
            }
        } else {
            if let Some(key) = assigned_key
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.clear_last_sent();
            }
            solver.clear_input(bone);
        }
        if cal_changed {
            self.bump_calibration_status();
        }
    }

    pub(super) fn prepare_glove_references(
        &mut self,
        side: usize,
        at: MonoTime,
        solver: &mut SkeletonSolver,
    ) -> u16 {
        if !solver.has_controller_glove(side) {
            return 0;
        }
        let controller = self.trackers.hand_controller(side);
        if self.paused
            || !self.profiles.settings.driver_controller_tracking_fallback()
            || self.calibration.resets.lifecycle() == dangofbt_solver::ResetLifecycle::Running
            || controller.is_none()
        {
            solver.clear_glove_reference(side);
            return 0;
        }
        let sources = GloveReference {
            controller,
            wrist: self.trackers.hand_imu(side),
            forearm: self
                .trackers
                .assigned_to([Bone::LeftLowerArm, Bone::RightLowerArm][side]),
        };
        if self.glove.references[side] != sources {
            solver.clear_glove_reference(side);
        }
        let optical = controller
            .filter(|&key| self.is_wrist_controller_usable(key))
            .and_then(|key| self.live_hand_rotation(key, at))
            .map(|(_, rotation)| rotation);
        let anchors = [sources.wrist, sources.forearm].map(|key| {
            let (input, rotation) = self.live_hand_rotation(key?, at)?;
            (!input.origin.policy().is_external_output()).then_some(rotation)
        });
        self.glove.references[side] = sources;
        solver.prepare_glove_reference(side, optical, anchors)
    }

    fn sync_wrist_bone(&mut self, bone: Bone, side: usize, solver: &mut SkeletonSolver) {
        let bit = 1 << bone.index();
        let prev_physical = self.telemetry.tracked_physical_bones;

        let imu_key = self.trackers.hand_imu(side).filter(|&key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        let imu_fallback = imu_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.fallback_active)
        });
        if imu_key.is_some() {
            self.telemetry.tracked_physical_bones |= bit;
        } else {
            self.telemetry.tracked_physical_bones &= !bit;
        }
        let cal_changed = self.telemetry.tracked_physical_bones != prev_physical;

        // 1. Always keep the dedicated pure-IMU wrist lane synchronized.
        let mut imu_active = false;
        if let Some(key) = imu_key
            && !imu_fallback
            && let Some(input) = self.inputs.get_mut(&key)
        {
            imu_active = input.raw.is_some() || input.position.is_some();
            if let (Some((at, _)), Some(rotation)) = (input.raw, input.calibrated) {
                solver.set_hand_imu_rotation(side, at, rotation);
                input.last_sent_rotation = Some(rotation);
            }
        } else {
            if let Some(key) = imu_key
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.clear_last_sent();
            }
            solver.clear_hand_imu(side);
        }

        // 2. Select the main-skeleton wrist writer: usable 6DoF controller wins; otherwise IMU.
        let ctrl_key = self.trackers.hand_controller(side);
        let ctrl_usable = ctrl_key.is_some_and(|key| self.is_wrist_controller_usable(key));
        solver.set_hand_controller_active(side, ctrl_usable);

        if ctrl_usable
            && let Some(key) = ctrl_key
            && let Some(input) = self.inputs.get_mut(&key)
        {
            if let (Some((at, _)), Some(rotation)) = (input.raw, input.calibrated) {
                solver.set_rotation(bone, at, rotation);
                input.last_sent_rotation = Some(rotation);
            }
            if let Some((at, position)) = input.position {
                solver.set_position_at(bone, at, position);
                input.last_sent_position = Some(position);
            }
        } else {
            if let Some(key) = ctrl_key
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.clear_last_sent();
            }
            solver.clear_input(bone);
        }

        let ctrl_present = ctrl_key.is_some_and(|key| {
            self.trackers
                .get(key)
                .is_some_and(|row| row.status.is_present())
        });
        if ctrl_present || imu_active {
            self.telemetry.active_inputs |= bit;
        } else {
            self.telemetry.active_inputs &= !bit;
        }

        let display_key = if ctrl_usable { ctrl_key } else { imu_key };
        let display_input = display_key.and_then(|key| self.inputs.get(&key));
        let next_orientation = display_input.and_then(|input| input.calibrated);
        let next_rotation_at = display_input
            .filter(|_| next_orientation.is_some())
            .and_then(|input| input.last_rotation_at);
        self.last_rotation_at[bone.index()] = next_rotation_at;
        if self.orientations[bone.index()] != next_orientation {
            self.orientations[bone.index()] = next_orientation;
        }

        if cal_changed {
            self.bump_calibration_status();
        }
    }

    pub(super) fn sample(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        sample: &RawSample,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let row = self.trackers.get(key).expect("registered sample tracker");
        let assigned_bone = row.assigned_bone;
        let old_status = row.status;
        let was_active = old_status.active().is_some();
        // HID motion and control can arrive on different QUIC channels. Keep
        // late measurements for interpolation only. An accelerometer packet
        // must never suppress a valid, slightly older rotation (or vice versa).
        // Driver poses retain their separate head-rewind and calibration policy.
        let filtered;
        let input = &self.inputs[&key];
        let sample = if matches!(
            input.origin,
            TransportOrigin::HidLegacy | TransportOrigin::HidV3
        ) {
            let t = sample.pose_time;
            let late_rot = sample.rotation.is_some() && input.raw.is_some_and(|(time, _)| time > t);
            let late_accel = sample.accel_mps2.is_some()
                && input
                    .accel_history
                    .latest()
                    .is_some_and(|(time, _)| time > t);
            let late_pos =
                sample.position.is_some() && input.raw_position.is_some_and(|(time, _)| time > t);
            if late_rot || late_accel || late_pos {
                let input = self.inputs.get_mut(&key).expect("registered HID tracker");
                let mut current = sample.clone();
                if late_rot && let Some(raw) = current.rotation.take() {
                    input.raw_rot_history.push(t, raw, None);
                    current.mag_ut = None;
                }
                if late_accel && let Some(accel) = current.accel_mps2.take() {
                    input.accel_history.push(t, accel, None);
                }
                if late_pos && let Some(position) = current.position.take() {
                    let offset = input.offset_position(assigned_bone, position, input.calibrated);
                    input.pos_history.push(t, offset, None);
                }
                if current.rotation.is_none()
                    && current.position.is_none()
                    && current.accel_mps2.is_none()
                    && current.mag_ut.is_none()
                {
                    self.record_late_step_sample(at, key, sample);
                    return;
                }
                filtered = current;
                &filtered
            } else {
                sample
            }
        } else {
            sample
        };
        let input = &self.inputs[&key];
        let waking = input.transport_status == TrackerStatus::Active(ActiveStatus::Sleeping);
        let gap_pending = waking || input.heading_gap_pending;
        let applying = self.continuous_calibration_applying();
        let companion_rewound = if assigned_bone == Some(Bone::Head)
            && input.origin.policy().filters_head_rewind()
            && old_status == super::OK
            && !gap_pending
        {
            let head_session = input.channel.session;
            [0_usize, 1]
                .into_iter()
                .filter_map(|side| self.trackers.hand_controller(side))
                .filter_map(|ctrl_key| self.inputs.get(&ctrl_key))
                .any(|ctrl| {
                    ctrl.channel.session == head_session
                        && ctrl.origin.policy().filters_head_rewind()
                        && ctrl
                            .head_rewind
                            .recent_rewind(sample.pose_time, Duration::from_millis(45))
                })
        } else {
            false
        };
        let rewind = assigned_bone == Some(Bone::Head)
            && input.origin.policy().filters_head_rewind()
            && old_status == super::OK
            && !gap_pending
            && input.is_head_rewind(sample, applying, companion_rewound);
        let companion_rewind_hit = matches!(assigned_bone, Some(Bone::LeftHand | Bone::RightHand))
            && input.origin.policy().filters_head_rewind()
            && old_status == super::OK
            && !gap_pending
            && input.is_companion_rewind(sample, applying, assigned_bone);
        if companion_rewind_hit {
            self.inputs
                .get_mut(&key)
                .expect("registered sample tracker")
                .head_rewind
                .note_companion_rewind(sample.pose_time);
        }
        if gap_pending {
            self.inputs
                .get_mut(&key)
                .expect("registered sample tracker")
                .head_rewind
                .clear();
        }
        self.touch_with_recovery(key, sample.captured_at, sample.rotation.is_some());
        if sample.rotation.is_some() {
            self.telemetry.connection_health.note_rotation(at, key);
            if gap_pending {
                self.inputs
                    .get_mut(&key)
                    .expect("registered sample tracker")
                    .heading_gap_pending = false;
                if let Some(bone) = assigned_bone {
                    let is_wrist_ctrl = hand_side_for_bone(bone)
                        .is_some_and(|side| self.trackers.hand_controller(side) == Some(key));
                    if !is_wrist_ctrl {
                        self.heading.on_continuity_gap(bone);
                    }
                }
            }
        } else if waking {
            self.inputs
                .get_mut(&key)
                .expect("registered sample tracker")
                .heading_gap_pending = true;
        }
        let obs = self.observe_sample_input(key, assigned_bone, waking, rewind, sample);
        let active_bone = assigned_bone.filter(|_| obs.status.active().is_some());
        let display = self.emit_sample_diagnostics_and_tap(key, active_bone, sample, &obs, sink);
        // Raw diagnostics and recorded revisions include every received pose.
        if rewind {
            if was_active
                && active_bone == Some(Bone::Head)
                && let Some(coasted) = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered sample tracker")
                    .head_rewind
                    .coast_during_rewind(sample.pose_time)
            {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered sample tracker");
                if input.last_sent_position != Some(coasted) {
                    solver.set_position_at(Bone::Head, sample.pose_time, coasted);
                    input.last_sent_position = Some(coasted);
                }
            }
            self.update_sample_telemetry(key, sample, &obs, &display);
            return;
        }
        if obs.status != old_status {
            self.sync_status(key, solver);
        }
        if let Some(bone) = active_bone {
            if self.calibration.height_in_progress() && obs.status == super::OK {
                self.observe_calibration(at, key, bone, sample, &obs);
            }
            self.apply_sample_to_bone(at, key, bone, was_active, sample, &obs, solver);
        }
        self.observe_step_sample(at, key, sample);
        self.update_sample_telemetry(key, sample, &obs, &display);
    }

    fn observe_sample_input(
        &mut self,
        key: TrackerKey,
        assigned_bone: Option<Bone>,
        waking: bool,
        rewind: bool,
        sample: &RawSample,
    ) -> ObservedSample {
        let continuous_calibration_enabled = self.profiles.continuous_calibration_enabled;
        let applying = self.continuous_calibration_applying();
        let tracker = self
            .inputs
            .get_mut(&key)
            .expect("registered sample tracker");
        let cleared_wom = waking
            || tracker.wom_deadline.is_some_and(|deadline| {
                sample.captured_at.0.as_duration()
                    > deadline.as_duration() + super::tracker_input::WOM_WINDOW
            });
        if cleared_wom {
            tracker.wom_deadline = None;
        }
        if cleared_wom
            && self.trackers.get(key).is_some_and(|row| {
                matches!(
                    row.firmware_state.power_phase,
                    Some(
                        dangofbt_domain::TrackerPowerPhase::WillWom { .. }
                            | dangofbt_domain::TrackerPowerPhase::WomCancelled { .. }
                    )
                )
            })
        {
            let revision = self.revisions.advance_telemetry();
            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                telemetry.firmware_state.power_phase = None;
                *telemetry.row_revision = revision;
            }
        }
        let tracker = self
            .inputs
            .get_mut(&key)
            .expect("registered sample tracker");
        let prune_cutoff = Some(MonoTime::from_elapsed(
            sample
                .pose_time
                .0
                .as_duration()
                .saturating_sub(Duration::from_millis(500)),
        ));
        // Repeated OpenVR snapshots still refresh pose timestamps and advance the TPS window.
        let count_for_tps = !tracker.origin.policy().dedups_repeated_poses()
            || sample
                .position
                .is_some_and(|pos| tracker.raw_position.is_none_or(|(_, prev)| pos != prev))
            || sample.rotation.is_some_and(|rot| {
                tracker.raw.is_none_or(|(_, prev)| {
                    let q = rot.attitude().xyzw();
                    let p = prev.attitude().xyzw();
                    q != p && q != p.map(|v| -v)
                })
            });
        let tps = tracker.tps.sample(sample.captured_at.0, count_for_tps);
        let calibrated = sample.rotation.map_or(tracker.calibrated, |raw| {
            Some(
                tracker
                    .calibration
                    .calibrated(raw, tracker.yaw_correction(applying)),
            )
        });
        let had_position = tracker.position.is_some();
        let position_updated = sample.position.is_some()
            || (sample.rotation.is_some() && tracker.raw_position.is_some());
        let resolved_position = if position_updated {
            sample
                .position
                .map(|pos| (sample.pose_time, pos))
                .or(tracker.raw_position)
                .map(|(at, pos)| (at, tracker.offset_position(assigned_bone, pos, calibrated)))
        } else {
            tracker.position
        };
        if !rewind {
            if let Some(position) = sample.position {
                tracker.raw_position = Some((sample.pose_time, position));
                tracker.last_raw_position_at = Some(sample.captured_at);
            }
            if let Some(accel) = sample.accel_mps2 {
                tracker.last_accel_at = Some(sample.captured_at);
                tracker
                    .accel_history
                    .push(sample.pose_time, accel, prune_cutoff);
            }
            if let Some(raw) = sample.rotation {
                tracker
                    .raw_rot_history
                    .push(sample.pose_time, raw, prune_cutoff);
                tracker.raw = Some((sample.pose_time, raw));
                tracker.last_rotation_at = Some(sample.captured_at);
                tracker.calibrated = calibrated;
            }
            if position_updated {
                tracker.position = resolved_position;
                if let Some((pos_at, pos)) = resolved_position {
                    tracker.pos_history.push(pos_at, pos, prune_cutoff);
                    if assigned_bone == Some(Bone::Head) {
                        tracker.head_rewind.observe_good_position(pos_at, pos);
                    }
                }
            }
            if !tracker.is_reliable_reference && tracker.origin.policy().accel_in_sensor_space() {
                tracker
                    .accel_anomaly
                    .observe(sample.pose_time, sample.rotation, sample.accel_mps2);
            }
        }
        let position_presence_changed = had_position != tracker.position.is_some();
        let status = tracker.status();
        let continuous_calibration_locked = tracker.continuous_calibration_locked(applying);
        let continuous_calibration_yaw_deg =
            tracker.continuous_calibration_yaw_deg(continuous_calibration_enabled);
        let continuous_calibration_sigma_deg =
            tracker.continuous_calibration_sigma_deg(continuous_calibration_enabled);
        let mounting_mismatch_deg =
            tracker.continuous_calibration_mounting_mismatch_deg(continuous_calibration_enabled);
        let accel_calibration_anomaly_mps2 = tracker.accel_calibration_anomaly_mps2();
        let linear_accel = sample
            .accel_mps2
            .map(|value| tracker.world_acceleration(value, applying));
        let obs = ObservedSample {
            position_updated,
            tps,
            status,
            calibrated,
            resolved_position,
            prev_raw_xyzw: tracker.last_raw_rotation_xyzw,
            latest_raw_attitude: tracker.raw.map(|(_, raw)| raw.attitude()),
            continuous_calibration_locked,
            continuous_calibration_yaw_deg,
            continuous_calibration_sigma_deg,
            mounting_mismatch_deg,
            accel_calibration_anomaly_mps2,
            origin: tracker.origin,
            linear_accel,
        };
        if position_presence_changed
            && matches!(
                assigned_bone,
                Some(Bone::Head | Bone::LeftHand | Bone::RightHand)
            )
        {
            self.bump_calibration_status();
        }
        obs
    }

    fn emit_sample_diagnostics_and_tap(
        &mut self,
        key: TrackerKey,
        active_bone: Option<Bone>,
        sample: &RawSample,
        obs: &ObservedSample,
        sink: &mut impl EngineSink,
    ) -> SampleDisplayFields {
        let raw_orientation = sample.rotation.map(|raw| raw.attitude().into_space());
        let row = self.trackers.get(key).expect("registered sample tracker");
        let display_orientation = raw_orientation.map(|raw_orientation| {
            if row.assigned_bone.is_some() {
                obs.calibrated.unwrap_or(raw_orientation)
            } else {
                raw_orientation
            }
        });
        let rotation_xyzw = display_orientation
            .map(Rotation::xyzw)
            .filter(|q| q.iter().all(|v| v.is_finite()));
        let raw_rotation_xyzw = raw_orientation
            .map(Rotation::xyzw)
            .filter(|q| q.iter().all(|v| v.is_finite()));
        let accel_mps2 = sample
            .accel_mps2
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let position_m = obs
            .resolved_position
            .filter(|_| obs.position_updated)
            .map(|(_, point)| point.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let mag_ut = sample
            .mag_ut
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let linear_accel_mps2 = obs
            .linear_accel
            .map(|vector| vector.0)
            .filter(|axes| axes.iter().all(|axis| axis.is_finite()));
        let (diag_adjusted_rotation_deg, diag_raw_rotation_deg) =
            match (display_orientation, raw_orientation) {
                (Some(disp), Some(_)) if rotation_xyzw == raw_rotation_xyzw => {
                    let deg = orientation_to_deg(disp);
                    (deg, deg)
                }
                _ => (
                    display_orientation.and_then(orientation_to_deg),
                    raw_orientation.and_then(orientation_to_deg),
                ),
            };
        if diag_raw_rotation_deg.is_some()
            || diag_adjusted_rotation_deg.is_some()
            || accel_mps2.is_some()
            || linear_accel_mps2.is_some()
        {
            sink.on_tracker_imu(crate::TrackerImuSample {
                key,
                captured_at: sample.captured_at,
                raw_rotation_deg: diag_raw_rotation_deg,
                adjusted_rotation_deg: diag_adjusted_rotation_deg,
                raw_accel_mps2: accel_mps2,
                linear_accel_mps2,
            });
        }
        let display_moved = row.rotation_deg.is_none()
            || quat_moved_past_euler_deadband(row.rotation_xyzw, rotation_xyzw);
        let raw_moved = row.raw_rotation_deg.is_none()
            || quat_moved_past_euler_deadband(obs.prev_raw_xyzw, raw_rotation_xyzw);
        let rotation_deg = if display_moved {
            diag_adjusted_rotation_deg
        } else {
            None
        };
        let raw_rotation_deg = if raw_moved {
            diag_raw_rotation_deg
        } else {
            None
        };
        if let Some(raw_accel) = accel_mps2 {
            let config = self.profiles.settings.tracker_action_config();
            let prev_tap = self.calibration.tap_detector.last_setup_tap();
            self.calibration.tap_detector.on_accel(
                tap_detection::TapContext {
                    key,
                    origin: obs.origin,
                    bone: active_bone,
                    active_bones: self.telemetry.tracked_physical_bones,
                    rotation: obs.latest_raw_attitude,
                },
                sample.captured_at.0,
                raw_accel,
                config,
            );
            if self.calibration.tap_detector.last_setup_tap() != prev_tap {
                self.bump_calibration_status();
            }
        }
        SampleDisplayFields {
            rotation_xyzw,
            raw_rotation_xyzw,
            accel_mps2,
            position_m,
            mag_ut,
            rotation_deg,
            raw_rotation_deg,
            raw_moved,
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "applies precomputed sample state to a single bone without re-borrowing World"
    )]
    fn apply_sample_to_bone(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        bone: Bone,
        was_active: bool,
        sample: &RawSample,
        obs: &ObservedSample,
        solver: &mut SkeletonSolver,
    ) {
        if let Some(side) = hand_side_for_bone(bone) {
            self.apply_wrist_sample_to_bone(at, key, bone, side, sample, obs, solver);
            return;
        }
        if sample.rotation.is_some() {
            self.last_rotation_at[bone.index()] = Some(sample.captured_at);
        }
        let prev_orientation = self.orientations[bone.index()];
        if prev_orientation != obs.calibrated {
            self.orientations[bone.index()] = obs.calibrated;
        }
        if sample.rotation.is_some() || sample.position.is_some() {
            self.telemetry.active_inputs |= 1 << bone.index();
        }
        if was_active {
            let input = self
                .inputs
                .get_mut(&key)
                .expect("registered sample tracker");
            if let Some(rotation) = obs.calibrated.filter(|_| sample.rotation.is_some())
                && input.last_sent_rotation != Some(rotation)
            {
                solver.set_rotation(bone, sample.pose_time, rotation);
                input.last_sent_rotation = Some(rotation);
            }
            if let Some((pose_time, position)) =
                obs.resolved_position.filter(|_| obs.position_updated)
                && input.last_sent_position != Some(position)
            {
                solver.set_position_at(bone, pose_time, position);
                input.last_sent_position = Some(position);
            }
        }
        let acceleration = obs.linear_accel;
        if let Some(acceleration) = acceleration {
            let input = self
                .inputs
                .get_mut(&key)
                .expect("registered sample tracker");
            if input.last_sent_acceleration != Some(acceleration) {
                solver.set_acceleration(bone, acceleration);
                input.last_sent_acceleration = Some(acceleration);
            }
        }
        let ab_raw_pos = sample.position.map(|pos| (sample.pose_time, pos));
        let ab_rot = obs
            .calibrated
            .filter(|_| sample.rotation.is_some())
            .map(|r| (sample.pose_time, r));
        let ab_accel_sq = sample.accel_mps2.and_then(|v| {
            let sq = v.length_sq();
            sq.is_finite().then_some((sample.pose_time, sq))
        });
        self.on_autobone_sample(at, key, Some(bone), ab_raw_pos, ab_rot, ab_accel_sq);
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "applies wrist sample to its exact coexistence lane without re-borrowing World"
    )]
    fn apply_wrist_sample_to_bone(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        bone: Bone,
        side: usize,
        sample: &RawSample,
        obs: &ObservedSample,
        solver: &mut SkeletonSolver,
    ) {
        let is_imu = self.trackers.hand_imu(side) == Some(key);
        let is_ctrl = self.trackers.hand_controller(side) == Some(key);
        if sample.rotation.is_some() || sample.position.is_some() {
            self.telemetry.active_inputs |= 1 << bone.index();
        }

        if is_imu {
            if let Some(rotation) = obs.calibrated.filter(|_| sample.rotation.is_some()) {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered wrist IMU tracker");
                if input.last_sent_rotation != Some(rotation) {
                    solver.set_hand_imu_rotation(side, sample.pose_time, rotation);
                    input.last_sent_rotation = Some(rotation);
                }
            }
            if let Some(acceleration) = obs.linear_accel {
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered wrist IMU tracker");
                if input.last_sent_acceleration != Some(acceleration) {
                    solver.set_hand_imu_acceleration(side, acceleration);
                    input.last_sent_acceleration = Some(acceleration);
                }
            }
            let ctrl_usable = self
                .trackers
                .hand_controller(side)
                .is_some_and(|ctrl_key| self.is_wrist_controller_usable(ctrl_key));
            if !ctrl_usable {
                if sample.rotation.is_some() {
                    self.last_rotation_at[bone.index()] = Some(sample.captured_at);
                }
                if self.orientations[bone.index()] != obs.calibrated {
                    self.orientations[bone.index()] = obs.calibrated;
                }
            }
        } else if is_ctrl {
            let ctrl_usable = self.is_wrist_controller_usable(key);
            solver.set_hand_controller_active(side, ctrl_usable);
            if ctrl_usable {
                if sample.rotation.is_some() {
                    self.last_rotation_at[bone.index()] = Some(sample.captured_at);
                }
                if self.orientations[bone.index()] != obs.calibrated {
                    self.orientations[bone.index()] = obs.calibrated;
                }
                let input = self
                    .inputs
                    .get_mut(&key)
                    .expect("registered wrist controller tracker");
                if let Some(rotation) = obs.calibrated
                    && input.last_sent_rotation != Some(rotation)
                {
                    solver.set_rotation(bone, sample.pose_time, rotation);
                    input.last_sent_rotation = Some(rotation);
                }
                if let Some((pose_time, position)) = obs.resolved_position
                    && input.last_sent_position != Some(position)
                {
                    solver.set_position_at(bone, pose_time, position);
                    input.last_sent_position = Some(position);
                }
                if let Some(acceleration) = obs.linear_accel
                    && input.last_sent_acceleration != Some(acceleration)
                {
                    solver.set_acceleration(bone, acceleration);
                    input.last_sent_acceleration = Some(acceleration);
                }
            } else if let Some(input) = self.inputs.get_mut(&key) {
                input.clear_last_sent();
            }
        }

        let ab_raw_pos = sample.position.map(|pos| (sample.pose_time, pos));
        let ab_rot = obs
            .calibrated
            .filter(|_| sample.rotation.is_some())
            .map(|r| (sample.pose_time, r));
        let ab_accel_sq = sample.accel_mps2.and_then(|v| {
            let sq = v.length_sq();
            sq.is_finite().then_some((sample.pose_time, sq))
        });
        self.on_autobone_sample(at, key, Some(bone), ab_raw_pos, ab_rot, ab_accel_sq);
    }

    fn update_sample_telemetry(
        &mut self,
        key: TrackerKey,
        sample: &RawSample,
        obs: &ObservedSample,
        display: &SampleDisplayFields,
    ) {
        if sample.position.is_some() {
            let mut facts = self
                .trackers
                .facts(key)
                .expect("registered positional tracker");
            if !facts.has_position {
                facts.has_position = true;
                self.trackers
                    .set_facts(key, facts)
                    .expect("registered positional tracker");
                let revision = self.changed();
                let row = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("registered positional tracker");
                *row.row_revision = revision;
            }
        }
        let row = self.trackers.get(key).expect("registered sample tracker");
        let rotation_deg = display.rotation_deg.or(row.rotation_deg);
        let raw_rotation_deg = display.raw_rotation_deg.or(row.raw_rotation_deg);
        let rotation_xyzw = display.rotation_xyzw.or(row.rotation_xyzw);
        let accel_mps2 = display.accel_mps2.or(row.accel_mps2);
        let position_m = display.position_m.or(row.position_m);
        let mag_ut = display.mag_ut.or(row.mag_ut);
        // Apply sub-visual display deadbands before advancing overview/row revisions so
        // stationary IMU noise does not churn UI snapshots hundreds of times per second.
        if obs.tps.is_some_and(|rate| rate != row.tps)
            || opt_f32_changed(
                row.continuous_calibration_yaw_deg,
                obs.continuous_calibration_yaw_deg,
                0.1,
            )
            || opt_f32_changed(
                row.continuous_calibration_sigma_deg,
                obs.continuous_calibration_sigma_deg,
                0.1,
            )
            || opt_f32_changed(row.mounting_mismatch_deg, obs.mounting_mismatch_deg, 0.5)
            || opt_f32_changed(
                row.accel_calibration_anomaly_mps2,
                obs.accel_calibration_anomaly_mps2,
                0.1,
            )
            || opt_array_changed(row.rotation_deg, rotation_deg, 0.05)
            || opt_array_changed(row.raw_rotation_deg, raw_rotation_deg, 0.05)
            || opt_quat_changed(row.rotation_xyzw, rotation_xyzw, 5e-4)
            || opt_array_changed(row.accel_mps2, accel_mps2, 0.05)
            || opt_array_changed(row.position_m, position_m, 5e-4)
            || opt_array_changed(row.mag_ut, mag_ut, 0.15)
            || obs.continuous_calibration_locked != row.continuous_calibration_locked
        {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered sample tracker");
            *row.row_revision = revision;
            *row.rotation_deg = rotation_deg;
            *row.raw_rotation_deg = raw_rotation_deg;
            *row.rotation_xyzw = rotation_xyzw;
            *row.accel_mps2 = accel_mps2;
            *row.position_m = position_m;
            *row.mag_ut = mag_ut;
            *row.continuous_calibration_locked = obs.continuous_calibration_locked;
            *row.continuous_calibration_yaw_deg = obs.continuous_calibration_yaw_deg;
            *row.continuous_calibration_sigma_deg = obs.continuous_calibration_sigma_deg;
            *row.mounting_mismatch_deg = obs.mounting_mismatch_deg;
            *row.accel_calibration_anomaly_mps2 = obs.accel_calibration_anomaly_mps2;
            if let Some(rate) = obs.tps {
                *row.tps = rate;
            }
            if display.raw_moved
                && let Some(raw_xyzw) = display.raw_rotation_xyzw
                && let Some(input) = self.inputs.get_mut(&key)
            {
                input.last_raw_rotation_xyzw = Some(raw_xyzw);
            }
        }
    }

    pub(super) fn connected_route(&self, output: RoutingOutput) -> bool {
        self.sessions
            .values()
            .any(|session| session.origin.policy().route_output() == Some(output))
    }

    pub(super) fn driver_connected(&self) -> bool {
        self.sessions
            .values()
            .any(|session| session.origin.policy().is_driver_connection())
    }

    #[cfg(test)]
    pub(crate) fn tracker_facts(&self, key: TrackerKey) -> Option<TrackerFacts> {
        self.trackers.facts(key)
    }

    pub(crate) fn calibration_status(&self) -> crate::CalibrationStatusSnapshot {
        let head_ready = self
            .trackers
            .assigned_to(Bone::Head)
            .filter(|&key| {
                self.trackers.get(key).is_some_and(|row| {
                    row.status == TrackerStatus::Active(ActiveStatus::Ok) && !row.fallback_active
                })
            })
            .and_then(|key| self.inputs.get(&key))
            .is_some_and(|input| input.position.is_some());
        let controller_ready = [0usize, 1usize].into_iter().any(|side| {
            self.trackers
                .hand_controller(side)
                .is_some_and(|key| self.is_wrist_controller_usable(key))
        });
        let step = &self.calibration.resets.step_mounting;
        let mut step_progress = step.progress();
        let mut step_applied_yaw_deg = *step.applied_yaw_deg();
        if step.has_selected_trackers() {
            for &(bone, _, issue, yaw) in &self.calibration.step_kept {
                step_progress.bones[bone.index()] = Some(issue);
                step_applied_yaw_deg[bone.index()] = yaw;
            }
        }
        crate::CalibrationStatusSnapshot {
            measurement_paused: self.calibration.resets.step_mounting.paused()
                || self.calibration.height.paused()
                || self.autobone_paused(),
            mounting_available: self.calibration.mounting_available,
            arm_from_controllers_available: head_ready && controller_ready,
            height_status: self.calibration.height.status(),
            height_result_metres: self.calibration.height.result().map(|height| height.0),
            step_mounting_lifecycle: self.calibration.resets.lifecycle(),
            step_mounting_status: self.calibration.resets.step_mounting.status(),
            step_progress,
            step_applied_yaw_deg,
            step_attempt_id: self.calibration.step_attempt_id,
            step_swap: self.step_swap_status(),
            step_mounting_needs_full: !self.step_mounting_available(self.last_engine_at),
            step_has_positional_head: self.step_has_positional_head(self.last_engine_at),
            step_has_trackers: self.step_has_trackers(self.last_engine_at),
            driver_connected: self.driver_connected(),
            tracked_physical_bones: self.telemetry.tracked_physical_bones,
            routing_bones: self.routing_bones(),
            last_tap_setup: self.calibration.tap_detector.last_setup_tap(),
            autobone: self.autobone.autobone.snapshot(
                self.autobone.autobone_worker_available,
                self.autobone_readiness(self.last_engine_at),
            ),
        }
    }

    pub(super) fn routing_bones(&self) -> u64 {
        if self.paused {
            self.telemetry.paused_routing_bones
        } else {
            self.telemetry.tracked_physical_bones | self.telemetry.fallback_physical_bones
        }
    }

    pub(crate) fn flush_topology(&mut self, sink: &mut impl EngineSink) {
        if !std::mem::take(&mut self.topology_dirty) {
            return;
        }
        let driver_route_active =
            self.profiles.settings.driver_enabled() && self.connected_route(RoutingOutput::Driver);
        // The host can also explicitly start OSC bridges independently of the profile.
        let mut routes = self.profiles.settings.effective_routes(
            self.routing_bones(),
            driver_route_active,
            self.profiles.settings.vrchat_osc_enabled()
                || self.connected_route(RoutingOutput::VrChat),
            self.profiles.settings.vmc_enabled() || self.connected_route(RoutingOutput::Vmc),
        );
        if self.profiles.settings.driver_enabled()
            && self.driver_connected()
            && self.profiles.settings.driver_tracker_output()
            && let Some(key) = self.trackers.assigned_to(Bone::Head)
            && self.inputs.get(&key).is_some_and(|input| {
                input.origin.policy().is_driver_connection() && input.status().active().is_some()
            })
        {
            routes[Bone::Head.index()] |= dangofbt_domain::ROUTE_DRIVER;
        }
        let latest = self.topology.latest();
        let rows = || {
            self.trackers
                .iter()
                .map(|r| (r.key, r.assigned_bone, r.status))
        };
        if latest.active_routes == routes && rows().eq(latest.driver_trackers.iter().copied()) {
            return;
        }
        let hand_route_mask = dangofbt_domain::ROUTE_DRIVER;
        let prev_hands_routed = (latest.active_routes[Bone::LeftHand.index()]
            | latest.active_routes[Bone::RightHand.index()])
            & hand_route_mask
            != 0;
        let next_hands_routed = (routes[Bone::LeftHand.index()] | routes[Bone::RightHand.index()])
            & hand_route_mask
            != 0;
        let topology = BridgeTopology {
            topology_revision: Revision(latest.topology_revision.0 + 1),
            active_routes: routes,
            driver_trackers: rows().collect(),
        };
        self.topology.publish(topology.clone());
        if prev_hands_routed != next_hands_routed {
            self.changed();
        }
        sink.on_effect(EngineEffect::TopologyChanged(topology));
    }

    pub(crate) fn evaluate_checklist(&self) -> crate::ChecklistSnapshot {
        let driver_connected = self.driver_connected();
        let routes = &self.topology.latest().active_routes;
        let public_refs: Option<Vec<Option<&str>>> = self
            .host_checklist
            .public_networks
            .as_ref()
            .map(|list| list.iter().map(|entry| entry.as_deref()).collect());
        let has_connected_dongle = self.dongles.iter().any(|row| row.connected);
        let has_saved_receiver = !self.profiles.devices.dongles.is_empty()
            || self
                .profiles
                .devices
                .trackers
                .keys()
                .any(|id| id.starts_with("hid:"));
        let has_saved_udp = !self.profiles.devices.allowed_udp_devices.is_empty()
            || self
                .profiles
                .devices
                .trackers
                .keys()
                .any(|id| id.starts_with("udp:"));
        let context = ChecklistContext {
            user: Some(&self.profiles.user),
            steamvr_driver_connected: driver_connected,
            can_do_mounting_reset: self.calibration.mounting_available,
            left_hand_routed_to_driver: routes[Bone::LeftHand.index()]
                & dangofbt_domain::ROUTE_DRIVER
                != 0,
            right_hand_routed_to_driver: routes[Bone::RightHand.index()]
                & dangofbt_domain::ROUTE_DRIVER
                != 0,
            osc_tracking_disabled_in_vrchat: self.host_checklist.osc_tracking_disabled_in_vrchat,
            vrchat_settings_valid: self.host_checklist.vrchat_settings_valid,
            public_networks: public_refs.as_deref(),
            has_hid_receiver: has_connected_dongle || has_saved_receiver,
            has_saved_udp,
        };
        let report = self
            .checklist
            .evaluate(&self.trackers, &self.profiles.settings, context);
        let mut enabled_bits = report
            .steps
            .iter()
            .filter(|step| step.enabled)
            .fold(0u32, |bits, step| bits | step.step.bit());
        let mut pending_bits = report.pending_bits();
        if self.host_checklist.desktop_steamvr_supported && self.profiles.settings.driver_enabled()
        {
            enabled_bits |= crate::CHECKLIST_STEAMVR_DISCONNECTED_BIT
                | crate::CHECKLIST_STANDABLE_INSTALLED_BIT;
            if !driver_connected
                && !self
                    .profiles
                    .settings
                    .checklist_step_muted("STEAMVR_DISCONNECTED")
            {
                pending_bits |= crate::CHECKLIST_STEAMVR_DISCONNECTED_BIT;
            }
            if driver_connected
                && self.profiles.settings.driver_tracker_output()
                && self.profiles.settings.vrchat_osc_enabled()
            {
                enabled_bits |= crate::CHECKLIST_STEAMVR_OSC_TRACKERS_BIT;
                pending_bits |= crate::CHECKLIST_STEAMVR_OSC_TRACKERS_BIT;
            }
            if self.host_checklist.standable_installed
                && !self
                    .profiles
                    .settings
                    .checklist_step_muted("STANDABLE_INSTALLED")
            {
                pending_bits |= crate::CHECKLIST_STANDABLE_INSTALLED_BIT;
            }
        }
        let affected_trackers = report
            .steps
            .into_iter()
            .filter(|step| !step.affected_trackers.is_empty())
            .map(|step| (step.step, step.affected_trackers.into_boxed_slice()))
            .collect();
        crate::ChecklistSnapshot {
            enabled_bits,
            pending_bits,
            public_adapters: report.public_adapters,
            affected_trackers,
            steamvr_driver_connected: driver_connected,
            steamvr_driver_installed: self.host_checklist.steamvr_driver_installed,
            steamvr_driver_blocked: self.host_checklist.steamvr_driver_blocked,
            steamvr_driver_enabled_in_steamvr: self
                .host_checklist
                .steamvr_driver_enabled_in_steamvr,
            standable_installed: self.host_checklist.standable_installed,
        }
    }

    pub(crate) fn project_overview(&self) -> (OverviewSnapshot, crate::ChecklistSnapshot) {
        let checklist = self.evaluate_checklist();
        let mut overview = OverviewBuilder {
            accepted_revision: self.revisions.accepted_revision,
            applied_revision: self.revisions.accepted_revision,
            durable_revision: self.revisions.durable_revision,
            profile_epoch: self.profiles.epoch,
            selected_settings_profile: &self.profiles.global.selected_settings_profile,
            selected_user_profile: &self.profiles.global.selected_user_profile,
            tracking_paused: self.paused,
            continuous_calibration_bypassed: self.continuous_calibration_bypassed,
            checklist_bits: checklist.pending_bits,
            last_reset: self.calibration.last_reset,
        }
        .build(&self.trackers, &self.dongles);
        for row in &mut overview.trackers {
            let Some(state) = self.trackers.calibration(row.key) else {
                continue;
            };
            row.last_mounting_method = state.last_mounting_method;
            if let Some(input) = self.inputs.get(&row.key) {
                row.mounting_orientation = Some(input.manual_mounting.xyzw());
                row.mounting_reset_orientation = Some(input.calibration.heading_alignment.xyzw());
                row.bone_offset = row
                    .assigned_bone
                    .and_then(|b| input.bone_offsets.get(&b).copied());
                if let Some(bone) = row.assigned_bone
                    && input.is_mountable_imu()
                {
                    let position = self.profiles.user.mount_positions.get(&bone).copied();
                    let active = self.trackers.has_active_mounting(row.key);
                    let cal = input.calibration;
                    row.mounting = Some(if state.needs_full_reset {
                        MountingProjection {
                            position,
                            yaw_deg: active.then(|| cal.mounting_yaw_deg()).flatten(),
                            yaw_offset_deg: 0.0,
                            sensor_to_bone: None,
                        }
                    } else {
                        let manual_zero = dangofbt_solver::TrackerCalibration {
                            heading_alignment: Rotation::IDENTITY,
                            ..cal
                        };
                        MountingProjection {
                            position,
                            yaw_deg: active.then(|| cal.mounting_bearing_deg(bone)).flatten(),
                            yaw_offset_deg: manual_zero.mounting_bearing_deg(bone).unwrap_or(0.0),
                            sensor_to_bone: Some(cal.bone_to_sensor_basis().inverse().into_space()),
                        }
                    });
                }
            }
        }
        (overview, checklist)
    }

    pub(crate) fn height_contact_diagnostics(&self, floor: f32) -> String {
        use std::fmt::Write;

        let mut message = format!("floor reference={floor:.3} m");
        for (side, role) in ["left", "right"].into_iter().enumerate() {
            let _ = write!(message, "; {role}: ");
            let Some(key) = self.trackers.hand_controller(side) else {
                message.push_str("no controller");
                continue;
            };
            let Some(input) = self.inputs.get(&key) else {
                message.push_str("disconnected");
                continue;
            };
            let _ = write!(message, "{:?} {:?}", input.origin, input.status());
            if let Some((_, position)) = input.raw_position {
                let y = position.0[1];
                let fresh = super::step_mounting::fresh_position(input, self.last_engine_at);
                let _ = write!(
                    message,
                    " raw y={y:.3} m, delta={:.3} m, fresh={fresh}",
                    y - floor
                );
            } else {
                message.push_str(" no position");
            }
        }
        message
    }

    fn observe_calibration(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        bone: Bone,
        sample: &RawSample,
        obs: &ObservedSample,
    ) {
        let Some(position) = sample.position else {
            return;
        };
        let input = &self.inputs[&key];
        if !super::step_mounting::fresh_position(input, at) {
            return;
        }
        let prev_height = self.calibration.height.status();
        if bone == Bone::Head {
            if let (Some((_, position)), Some(rotation)) = (obs.resolved_position, obs.calibrated)
                && super::step_mounting::fresh_rotation(input, at)
            {
                self.calibration.height.observe_head(
                    sample.captured_at.0,
                    HeightObservation { position, rotation },
                );
            }
        } else if let Some(side) = hand_side_for_bone(bone)
            && self.trackers.hand_controller(side) == Some(key)
        {
            let forward_y = input
                .raw
                .filter(|_| super::step_mounting::fresh_rotation(input, at))
                .and_then(|(_, raw)| {
                    Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(raw.observed_xyzw()).ok()
                })
                .map_or(0.0, |rotation| -rotation.rotate_vector(Vector::Z).0[1]);
            self.calibration.height.observe_controller(
                sample.captured_at.0,
                side,
                position.0[1],
                forward_y,
            );
        }
        if self.calibration.height.status() != prev_height {
            self.bump_calibration_status();
        }
    }
}
