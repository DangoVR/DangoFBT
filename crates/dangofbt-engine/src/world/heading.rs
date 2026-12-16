use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, BONE_COUNT, Bone, CommandError, MonoTime, PoseTime, RawRotation, Rotation,
    TrackerIdentity, TrackerKey,
};
use dangofbt_solver::{AutoBoneFailure, HeadingTrackerSnapshot, JointSensorAxes, SkeletonSolver};
use dangofbt_state::JointAxesConfig;

use super::commands::Change;
use super::timed_history::ALIGN_LAG;
use super::tracker_input::{TrackerInput, opt_f32_changed, orientation_to_deg};
use super::{World, is_output_transport};
use crate::EngineSink;

const HEADING_SLOT_INTERVAL: Duration = Duration::from_millis(20);
const IMPACT_MPS2: f32 = 3.0;
const ROTATION_FRESH_HOLD_MAX: Duration = Duration::from_millis(250);
const ROTATION_FRESH_LEAD_MAX: Duration = Duration::from_millis(150);

impl World {
    /// Steps the synchronized 50 Hz (`PoseTime`) 6-axis heading estimator across all active
    /// bone-assigned trackers and feeds drift-corrected rotations back into `solver`.
    pub(crate) fn step_heading_slot(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let global_enabled = self.profiles.continuous_calibration_enabled;
        if global_enabled && self.continuous_calibration_bypassed {
            return;
        }
        if self.last_heading_slot_at.is_some_and(|prev| {
            at.checked_since(prev)
                .is_some_and(|dt| dt < HEADING_SLOT_INTERVAL)
        }) {
            return;
        }
        let previous_target = self.last_heading_slot_at.replace(at).map(|prev| {
            PoseTime(MonoTime::from_elapsed(
                prev.as_duration().saturating_sub(ALIGN_LAG),
            ))
        });

        let target = PoseTime(MonoTime::from_elapsed(
            at.as_duration().saturating_sub(ALIGN_LAG),
        ));

        self.heading_scratch.clear();
        let mut slot_keys: [Option<(TrackerKey, bool, ActiveStatus)>; BONE_COUNT] =
            [None; BONE_COUNT];

        for row in self.trackers.iter() {
            let Some(bone) = row.assigned_bone else {
                continue;
            };
            let Some(status) = row.status.active() else {
                continue;
            };
            if row.fallback_active {
                continue;
            }
            let Some(input) = self.inputs.get(&row.key) else {
                continue;
            };
            // On wrists (`LeftHand` / `RightHand`), the physical IMU exclusively owns the
            // continuous-calibration heading slot so a coexisting controller never stomps it.
            if dangofbt_state::hand_side_for_bone(bone).is_some()
                && is_output_transport(input.origin)
            {
                continue;
            }
            if is_output_transport(input.origin) && !input.calibration.reliable_reference {
                continue;
            }
            let accel_mps2 = input.accel_history.sample_vector(target);
            let Some(sample) = sampled_raw_for_heading(bone, input, target, accel_mps2) else {
                continue;
            };
            let rotation_fresh = sample.rotation_fresh && !input.heading_gap_pending;
            let kinematics_fresh = sample.kinematics_fresh && !input.heading_gap_pending;
            let position = input.pos_history.sample_point(target);
            let impact = input
                .accel_history
                .samples
                .iter()
                .rev()
                .take_while(|(ts, _)| previous_target.is_none_or(|prev| *ts > prev))
                .any(|(ts, a)| *ts <= target && a.length() > IMPACT_MPS2);
            let prior_rate_rad_s = input.yaw_rate;
            let tracker_enabled =
                global_enabled && !input.calibration.reliable_reference && prior_rate_rad_s > 0.0;

            self.heading_scratch.push(HeadingTrackerSnapshot {
                bone,
                status,
                raw: sample.raw,
                calibration: input.calibration,
                accel_mps2,
                impact,
                position,
                prior_rate_rad_s,
                enabled: tracker_enabled,
                rotation_fresh,
                kinematics_fresh,
                observed_at: Some(sample.observed_at),
                firmware_moving: input.firmware_moving(),
                firmware_resting: input.firmware_resting(),
                joint_axes: input.joint_axes,
            });
            slot_keys[bone.index()] = Some((row.key, tracker_enabled, status));
        }

        let props = self.profiles.user.skeleton_proportions();
        let outputs = self
            .heading
            .step(at, &self.heading_scratch, props, global_enabled);

        let mut any_telemetry_changed = false;
        let mut any_joint_axes_saved = false;
        let next_rev = dangofbt_domain::Revision(self.revisions.overview_revision.0 + 1);
        let save_mounting = self.profiles.settings.save_mounting_reset();

        for (idx, slot) in slot_keys.into_iter().enumerate() {
            let Some((key, tracker_enabled, status)) = slot else {
                continue;
            };
            let bone = Bone::ALL[idx];
            let out = outputs[idx];
            let (yaw_rad, sigma_deg, mounting_mismatch_deg, locked) = if tracker_enabled {
                (
                    out.yaw_rad,
                    out.sigma_deg,
                    out.mounting_mismatch_deg,
                    out.resting && status != ActiveStatus::TimedOut,
                )
            } else {
                (0.0, None, None, false)
            };

            let wrist_ctrl_active = dangofbt_state::hand_side_for_bone(bone).is_some_and(|side| {
                self.trackers
                    .hand_controller(side)
                    .is_some_and(|ctrl_key| self.is_wrist_controller_usable(ctrl_key))
            });
            let mut updated_axes = None;
            let updated_rot = if let Some(input) = self.inputs.get_mut(&key) {
                let mut next_axes = input.joint_axes;
                if out.cleared_stale_proximal {
                    next_axes.proximal = None;
                } else if let Some(p) = out.calibrated_joint_axes.proximal {
                    next_axes.proximal = Some(p);
                }
                if out.cleared_stale_distal {
                    next_axes.distal = None;
                } else if let Some(d) = out.calibrated_joint_axes.distal {
                    next_axes.distal = Some(d);
                }
                if joint_axes_changed(input.joint_axes, next_axes) {
                    input.joint_axes = next_axes;
                    updated_axes = Some(next_axes);
                }

                input.heading_yaw_rad = yaw_rad;
                input.heading_sigma_deg = sigma_deg;
                input.heading_mounting_mismatch_deg = mounting_mismatch_deg;
                input.heading_locked = locked;
                input.recalibrate(global_enabled);
                let calibrated = input.calibrated;
                if !wrist_ctrl_active {
                    self.orientations[idx] = calibrated;
                }
                if let (Some((raw_at, _)), Some(rot)) = (input.raw, calibrated)
                    && input.last_sent_rotation != Some(rot)
                {
                    let rot_at = if raw_at.0 > at { raw_at } else { PoseTime(at) };
                    input.last_sent_rotation = Some(rot);
                    Some((rot_at, rot))
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(axes) = updated_axes
                && save_mounting
                && let Some(row) = self.trackers.get(key)
                && let TrackerIdentity::Persistent(id) = &row.identity
            {
                let entry = self
                    .profiles
                    .devices
                    .trackers
                    .entry(id.to_string())
                    .or_default();
                let next_cfg = JointAxesConfig {
                    proximal: axes.proximal,
                    distal: axes.distal,
                };
                if entry.joint_axes != next_cfg {
                    entry.joint_axes = next_cfg;
                    any_joint_axes_saved = true;
                }
            }
            if let Some((rot_at, rot)) = updated_rot {
                if let Some(side) = dangofbt_state::hand_side_for_bone(bone)
                    && self.trackers.hand_imu(side) == Some(key)
                {
                    solver.set_hand_imu_rotation(side, rot_at, rot);
                } else {
                    solver.set_rotation(bone, rot_at, rot);
                }
            }

            let next_yaw_deg = self.inputs.get(&key).and_then(|input| {
                input.status().is_present().then(|| {
                    let deg = input.yaw_correction(global_enabled).to_degrees();
                    if deg == 0.0 { 0.0 } else { deg }
                })
            });
            if let Some(row) = self.trackers.get(key)
                && (row.continuous_calibration_locked != locked
                    || opt_f32_changed(row.continuous_calibration_yaw_deg, next_yaw_deg, 0.1)
                    || opt_f32_changed(row.continuous_calibration_sigma_deg, sigma_deg, 0.1)
                    || opt_f32_changed(row.mounting_mismatch_deg, mounting_mismatch_deg, 0.5))
                && let Some(telemetry) = self.trackers.telemetry_mut(key)
            {
                *telemetry.continuous_calibration_locked = locked;
                *telemetry.continuous_calibration_yaw_deg = next_yaw_deg;
                *telemetry.continuous_calibration_sigma_deg = sigma_deg;
                *telemetry.mounting_mismatch_deg = mounting_mismatch_deg;
                *telemetry.row_revision = next_rev;
                any_telemetry_changed = true;
            }
        }

        if any_telemetry_changed {
            self.revisions.overview_revision = next_rev;
        }
        if any_joint_axes_saved {
            self.revisions.accepted_revision = self.changed();
            self.schedule_save(self.revisions.accepted_revision, sink);
        }
    }

    /// Invalidates transient heading drift for `key` (Yaw/Full reset) while preserving calibrated
    /// sensor-frame joint axes.
    pub(in crate::world) fn invalidate_continuous_calibration_drift(&mut self, key: TrackerKey) {
        let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        if let Some(bone) = bone {
            let is_wrist_ctrl = dangofbt_state::hand_side_for_bone(bone)
                .is_some_and(|side| self.trackers.hand_controller(side) == Some(key));
            if !is_wrist_ctrl {
                self.heading.invalidate_bone_drift(bone);
            }
        }
        self.clear_continuous_calibration_cached_output(key, false);
    }

    /// Invalidates all heading state AND calibrated joint axes for `key` (Mounting Reset,
    /// Clear Mounting, Manual Mounting, or bone reassignment).
    pub(in crate::world) fn invalidate_continuous_calibration_mounting(
        &mut self,
        key: TrackerKey,
        clear_raw_ring: bool,
    ) {
        let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        if let Some(bone) = bone {
            let is_wrist_ctrl = dangofbt_state::hand_side_for_bone(bone)
                .is_some_and(|side| self.trackers.hand_controller(side) == Some(key));
            if !is_wrist_ctrl {
                self.heading.invalidate_bone_mounting(bone, clear_raw_ring);
            }
        }
        self.clear_continuous_calibration_cached_output(key, true);
    }

    fn clear_continuous_calibration_cached_output(
        &mut self,
        key: TrackerKey,
        clear_joint_axes: bool,
    ) {
        let enabled = self.profiles.continuous_calibration_enabled;
        let applying = self.continuous_calibration_applying();
        let Some(input) = self.inputs.get_mut(&key) else {
            return;
        };
        if clear_joint_axes {
            input.joint_axes = JointSensorAxes::default();
            input.heading_mounting_mismatch_deg = None;
        }
        input.heading_yaw_rad = 0.0;
        input.heading_sigma_deg = None;
        input.heading_locked = false;
        input.recalibrate(applying);
        let next_yaw_deg = input.continuous_calibration_yaw_deg(enabled);
        let next_mismatch = input.continuous_calibration_mounting_mismatch_deg(enabled);
        if let Some(row) = self.trackers.get(key)
            && (clear_joint_axes
                || row.continuous_calibration_yaw_deg != next_yaw_deg
                || row.continuous_calibration_sigma_deg.is_some()
                || row.mounting_mismatch_deg != next_mismatch
                || row.continuous_calibration_locked)
        {
            let revision = self.changed();
            if let Some(row) = self.trackers.telemetry_mut(key) {
                *row.row_revision = revision;
                *row.continuous_calibration_yaw_deg = next_yaw_deg;
                *row.continuous_calibration_sigma_deg = None;
                *row.mounting_mismatch_deg = next_mismatch;
                *row.continuous_calibration_locked = false;
            }
        }
    }

    pub(super) fn cmd_set_continuous_calibration_bypass(
        &mut self,
        bypassed: bool,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if !self.profiles.continuous_calibration_enabled {
            if self.continuous_calibration_bypassed {
                self.continuous_calibration_bypassed = false;
                return Ok(Change::Transient);
            }
            return Ok(Change::None);
        }
        if self.continuous_calibration_bypassed == bypassed {
            return Ok(Change::None);
        }
        self.continuous_calibration_bypassed = bypassed;
        if !bypassed {
            self.heading.on_resume_from_bypass();
            self.last_heading_slot_at = None;
        }
        self.apply_continuous_calibration_projection(solver);
        self.fallback.invalidate_both();
        solver.reset_filters_preserving_root();
        self.invalidate_autobone(AutoBoneFailure::InterruptedByConfigChange, true, sink);
        Ok(Change::Transient)
    }

    pub(super) fn exit_continuous_calibration_bypass(&mut self, solver: &mut SkeletonSolver) {
        if !self.continuous_calibration_bypassed {
            return;
        }
        self.continuous_calibration_bypassed = false;
        if self.profiles.continuous_calibration_enabled {
            self.heading.on_resume_from_bypass();
            self.last_heading_slot_at = None;
            self.apply_continuous_calibration_projection(solver);
            solver.reset_filters_preserving_root();
        }
    }

    pub(super) fn reset_continuous_calibration_cached_outputs(
        &mut self,
        solver: &mut SkeletonSolver,
    ) {
        self.continuous_calibration_bypassed = false;
        self.last_heading_slot_at = None;
        for input in self.inputs.values_mut() {
            input.heading_yaw_rad = 0.0;
            input.heading_sigma_deg = None;
            input.heading_mounting_mismatch_deg = None;
            input.heading_locked = false;
        }
        self.apply_continuous_calibration_projection(solver);
    }

    pub(super) fn refresh_continuous_calibration(&mut self, solver: &mut SkeletonSolver) {
        let enabled = self.profiles.continuous_calibration_enabled;
        if !enabled {
            self.heading.reset_drift_all(false);
            self.reset_continuous_calibration_cached_outputs(solver);
            return;
        }
        if !self.continuous_calibration_bypassed {
            for &key in self.inputs.keys() {
                if let Some(bone) = self.trackers.get(key).and_then(|row| row.assigned_bone) {
                    self.heading.on_continuity_gap(bone);
                }
            }
        }
        self.apply_continuous_calibration_projection(solver);
    }

    fn apply_continuous_calibration_projection(&mut self, solver: &mut SkeletonSolver) {
        let mut bumped = false;
        let enabled = self.profiles.continuous_calibration_enabled;
        let applying = self.continuous_calibration_applying();
        let next_rev = dangofbt_domain::Revision(self.revisions.overview_revision.0 + 1);
        for (&key, input) in &mut self.inputs {
            let assigned = self.trackers.get(key).and_then(|row| row.assigned_bone);
            let is_active_non_fallback = self
                .trackers
                .get(key)
                .is_some_and(|row| row.status.active().is_some() && !row.fallback_active);
            input.recalibrate(applying);
            input.position = input.effective_position(assigned);
            if let Some(bone) = assigned
                && is_active_non_fallback
                && let Some((_, raw_accel)) = input.accel_history.latest()
            {
                let acceleration = input.world_acceleration(raw_accel, applying);
                if input.last_sent_acceleration != Some(acceleration) {
                    if let Some(side) = dangofbt_state::hand_side_for_bone(bone)
                        && self.trackers.hand_imu(side) == Some(key)
                    {
                        solver.set_hand_imu_acceleration(side, acceleration);
                    } else if dangofbt_state::hand_side_for_bone(bone).is_none() {
                        solver.set_acceleration(bone, acceleration);
                    }
                    input.last_sent_acceleration = Some(acceleration);
                }
            }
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
            let locked = input.continuous_calibration_locked(applying);
            let yaw_deg = input.continuous_calibration_yaw_deg(enabled);
            let sigma_deg = input.continuous_calibration_sigma_deg(enabled);
            let mounting_mismatch_deg = input.continuous_calibration_mounting_mismatch_deg(enabled);
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered Continuous Calibration tracker");
            if *row.continuous_calibration_locked != locked
                || *row.continuous_calibration_yaw_deg != yaw_deg
                || *row.continuous_calibration_sigma_deg != sigma_deg
                || *row.mounting_mismatch_deg != mounting_mismatch_deg
                || (rotation_deg.is_some() && *row.rotation_deg != rotation_deg)
                || (rotation_xyzw.is_some() && *row.rotation_xyzw != rotation_xyzw)
                || (position_m.is_some() && *row.position_m != position_m)
            {
                *row.continuous_calibration_locked = locked;
                *row.continuous_calibration_yaw_deg = yaw_deg;
                *row.continuous_calibration_sigma_deg = sigma_deg;
                *row.mounting_mismatch_deg = mounting_mismatch_deg;
                if rotation_deg.is_some() {
                    *row.rotation_deg = rotation_deg;
                }
                if rotation_xyzw.is_some() {
                    *row.rotation_xyzw = rotation_xyzw;
                }
                if position_m.is_some() {
                    *row.position_m = position_m;
                }
                *row.row_revision = next_rev;
                bumped = true;
            }
        }
        if bumped {
            self.revisions.overview_revision = next_rev;
            self.revisions.urgent_overview_revision = next_rev;
        }
        for bone in Bone::ALL {
            if self
                .trackers
                .assigned_trackers(bone)
                .into_iter()
                .any(|key| key.is_some())
            {
                self.sync_bone(Some(bone), solver);
            }
        }
    }
}

fn axis_opt_changed(a: Option<[f32; 3]>, b: Option<[f32; 3]>) -> bool {
    match (a, b) {
        (None, None) => false,
        (Some(va), Some(vb)) => (0..3).any(|i| (va[i] - vb[i]).abs() > 1e-4),
        _ => true,
    }
}

pub(in crate::world) fn joint_axes_changed(a: JointSensorAxes, b: JointSensorAxes) -> bool {
    axis_opt_changed(a.proximal, b.proximal) || axis_opt_changed(a.distal, b.distal)
}

struct HeadingRawSample {
    raw: RawRotation,
    observed_at: MonoTime,
    rotation_fresh: bool,
    kinematics_fresh: bool,
}

fn sampled_raw_for_heading(
    bone: Bone,
    input: &TrackerInput,
    target: PoseTime,
    accel_mps2: Option<dangofbt_domain::Vector<dangofbt_domain::SensorSpace>>,
) -> Option<HeadingRawSample> {
    let max_stationary_deg = if matches!(
        bone,
        Bone::UpperChest | Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist
    ) {
        super::timed_history::TORSO_STATIONARY_MAX_ANGLE_DEG
    } else {
        super::timed_history::STATIONARY_MAX_ANGLE_DEG
    };
    // True short-span bracket (<= 120 ms) or exact hit: safe for both Factor A and 50 Hz Factor B.
    if let Some(att) = input.raw_rot_history.sample_attitude(target) {
        return Some(HeadingRawSample {
            raw: RawRotation::from_wire_xyzw(att.xyzw()),
            observed_at: target.0,
            rotation_fresh: true,
            kinematics_fresh: true,
        });
    }
    // A long stationary bracket supports rest lock, not angular-velocity estimation.
    if let Some(raw) = input
        .raw_rot_history
        .sample_raw(target, false, max_stationary_deg)
    {
        return Some(HeadingRawSample {
            raw,
            observed_at: target.0,
            rotation_fresh: true,
            kinematics_fresh: false,
        });
    }
    let (last_t, last_r) = input.raw_rot_history.latest().or(input.raw)?;
    let stationary_hold = !input.firmware_moving()
        && accel_mps2.is_none_or(|a| a.length() <= 0.35)
        && (input.firmware_resting() || input.heading_locked || {
            let n = input.raw_rot_history.samples.len();
            n >= 2 && {
                let (t0, r0) = input.raw_rot_history.samples[n - 2];
                let (t1, r1) = input.raw_rot_history.samples[n - 1];
                t1.0.checked_since(t0.0)
                    .is_some_and(|span| span <= super::timed_history::MAX_STATIONARY_HOLD)
                    && r0.attitude().angle_between(r1.attitude()).to_degrees() <= max_stationary_deg
            }
        });
    let hold_limit = if stationary_hold {
        super::timed_history::MAX_STATIONARY_HOLD
    } else {
        ROTATION_FRESH_HOLD_MAX
    };
    let fresh = if target.0 >= last_t.0 {
        target
            .0
            .checked_since(last_t.0)
            .is_some_and(|age| age <= hold_limit)
    } else {
        last_t
            .0
            .checked_since(target.0)
            .is_some_and(|lead| lead <= ROTATION_FRESH_LEAD_MAX)
    };
    Some(HeadingRawSample {
        raw: last_r,
        observed_at: last_t.0,
        rotation_fresh: fresh,
        kinematics_fresh: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{
        BoneState, CaptureTime, ChannelIndex, Command, HardwareTrackerId, IngressEvent,
        LiveChannel, PoseFrame, RawSample, Revision, SessionId, TrackerHardwareMeta,
        TransportOrigin, Vector,
    };
    use dangofbt_state::{PersistentSnapshot, SettingsProfile};

    #[derive(Default)]
    struct NoopSink;
    impl EngineSink for NoopSink {
        fn on_pose_solved(&mut self, _frame: &PoseFrame) {}
        fn on_effect(&mut self, _effect: crate::EngineEffect) {}
    }

    fn active_hip() -> (World, SkeletonSolver, TrackerKey, LiveChannel) {
        let mut settings = SettingsProfile::default();
        settings.set_continuous_calibration_enabled(true);
        let mut snapshot = PersistentSnapshot::new(Revision(0));
        snapshot = PersistentSnapshot::from_profiles(
            Revision(0),
            snapshot.global().clone(),
            settings,
            snapshot.user().clone(),
            snapshot.devices().clone(),
        );
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut world = World::new(&snapshot);
        let mut sink = NoopSink;

        let channel = LiveChannel {
            session: SessionId(std::num::NonZeroU64::MIN),
            channel: ChannelIndex(0),
        };
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [0x61; 8],
        };
        let at = MonoTime::from_elapsed(Duration::from_millis(100));
        world.ingress(
            at,
            &IngressEvent::SessionOpened {
                session: channel.session,
                origin: TransportOrigin::HidV3,
            },
            &mut solver,
            &mut sink,
        );
        world.ingress(
            at,
            &IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(id),
                meta: TrackerHardwareMeta {
                    imu_type: 3,
                    intended_role: Some(Bone::Hip),
                    ..TrackerHardwareMeta::default()
                },
            },
            &mut solver,
            &mut sink,
        );
        let key = world.trackers.iter().next().unwrap().key;
        let epoch = world.profile_epoch();
        world.command(
            at,
            std::num::NonZeroU64::MIN,
            &Command::AssignTracker {
                tracker: key,
                epoch,
                bone: Some(Bone::Hip),
            },
            &mut solver,
            &mut sink,
        );

        world.ingress(
            at,
            &IngressEvent::Sample {
                channel,
                sample: RawSample {
                    captured_at: CaptureTime(at),
                    pose_time: PoseTime(at),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: None,
                    accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                    mag_ut: None,
                },
            },
            &mut solver,
            &mut sink,
        );

        (world, solver, key, channel)
    }

    #[test]
    fn reset_statistics_do_not_change_the_heading_response() {
        let (mut world, mut solver, key, channel) = active_hip();
        let mut sink = NoopSink;
        let mut replay = |with_history: bool| {
            if with_history {
                let drift = world.telemetry.drift_estimators.get_mut(&key).unwrap();
                drift.record(MonoTime::from_elapsed(Duration::ZERO), 0.0);
                assert!(drift.record(MonoTime::from_elapsed(Duration::from_secs(60)), 30.0));
            }
            world.heading.reset_all();
            let start = if with_history { 70_000 } else { 65_000 };
            for tick in 0..=160 {
                let at = MonoTime::from_elapsed(Duration::from_millis(start + tick * 20));
                let yaw = ((tick as f32 - 65.0).max(0.0) * 0.012).to_radians();
                let q = dangofbt_solver::yaw_rotation(yaw);
                world.ingress(
                    at,
                    &IngressEvent::Sample {
                        channel,
                        sample: RawSample {
                            captured_at: CaptureTime(at),
                            pose_time: PoseTime(at),
                            rotation: Some(RawRotation::from_wire_xyzw(q.xyzw())),
                            position: None,
                            accel_mps2: None,
                            mag_ut: None,
                        },
                    },
                    &mut solver,
                    &mut sink,
                );
                world.step_heading_slot(at, &mut solver, &mut sink);
            }
            world.inputs[&key].heading_yaw_rad.to_degrees()
        };
        let before = replay(false);
        let after = replay(true);
        assert!(
            before < -0.5 && (after - before).abs() < 0.01,
            "{before} vs {after}"
        );
    }

    #[test]
    fn bypass_toggle_with_zero_new_packets_updates_solver_world_acceleration_and_keeps_raw_row_accel()
     {
        let (mut world, mut solver, key, _) = active_hip();
        let mut sink = NoopSink;
        // Simulate a learned 90 deg yaw correction and project with Continuous Calibration active.
        let yaw_rad = std::f32::consts::FRAC_PI_2;
        world.inputs.get_mut(&key).unwrap().heading_yaw_rad = yaw_rad;
        world.apply_continuous_calibration_projection(&mut solver);
        let active_accel = world.inputs[&key].last_sent_acceleration.unwrap();
        assert!(
            active_accel.0[0].abs() < 1e-4 && (active_accel.0[2] + 1.0).abs() < 1e-4,
            "expected active solver world accel ~(0, 0, -1), got {active_accel:?}"
        );
        assert_eq!(
            world.trackers.get(key).unwrap().accel_mps2,
            Some([1.0, 0.0, 0.0])
        );

        // Toggle bypass ON with ZERO new packets: solver world accel rotates to unadjusted (1, 0, 0),
        // while UI row.accel_mps2 remains raw sensor accel (1, 0, 0).
        world
            .cmd_set_continuous_calibration_bypass(true, &mut solver, &mut sink)
            .unwrap();
        let bypassed_accel = world.inputs[&key].last_sent_acceleration.unwrap();
        assert!(
            (bypassed_accel.0[0] - 1.0).abs() < 1e-4 && bypassed_accel.0[2].abs() < 1e-4,
            "expected unadjusted solver world accel ~(1, 0, 0) while bypassed, got {bypassed_accel:?}"
        );
        assert_eq!(
            world.trackers.get(key).unwrap().accel_mps2,
            Some([1.0, 0.0, 0.0])
        );

        // Toggle bypass OFF with ZERO new packets: solver world accel rotates back to (0, 0, -1).
        world
            .cmd_set_continuous_calibration_bypass(false, &mut solver, &mut sink)
            .unwrap();
        let resumed_accel = world.inputs[&key].last_sent_acceleration.unwrap();
        assert!(
            resumed_accel.0[0].abs() < 1e-4 && (resumed_accel.0[2] + 1.0).abs() < 1e-4,
            "expected calibrated solver world accel ~(0, 0, -1) after resume, got {resumed_accel:?}"
        );
    }
}
