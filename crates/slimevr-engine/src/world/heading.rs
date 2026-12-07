use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, Bone, MonoTime, PoseTime, RawRotation, TrackerIdentity, TrackerKey,
};
use slimevr_solver::{HeadingTrackerSnapshot, JointSensorAxes, SkeletonSolver};
use slimevr_state::JointAxesConfig;

use super::timed_history::ALIGN_LAG;
use super::tracker_input::{TrackerInput, opt_f32_changed};
use super::{World, is_output_transport};
use crate::EngineSink;

const HEADING_SLOT_INTERVAL: Duration = Duration::from_millis(20);
const HISTORY_HOLD_MAX: Duration = Duration::from_millis(500);
const ROTATION_FRESH_HOLD_MAX: Duration = Duration::from_millis(250);
const ROTATION_FRESH_LEAD_MAX: Duration = Duration::from_millis(100);
const MIN_PRIOR_RATE_RAD_S: f32 = 0.05_f32.to_radians();

impl World {
    /// Steps the synchronized 50 Hz (`PoseTime`) 6-axis heading estimator across all active
    /// bone-assigned trackers and feeds drift-corrected rotations back into `solver`.
    pub(crate) fn step_heading_slot(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        if self.last_heading_slot_at.is_some_and(|prev| {
            at.checked_since(prev)
                .is_some_and(|dt| dt < HEADING_SLOT_INTERVAL)
        }) {
            return;
        }
        self.last_heading_slot_at = Some(at);

        let global_enabled = self.profiles.stay_aligned_enabled;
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
            if is_output_transport(input.origin) && !input.calibration.reliable_reference {
                continue;
            }
            let Some(sample) = sampled_raw_for_heading(input, target) else {
                continue;
            };
            let rotation_fresh = sample.rotation_fresh && !input.heading_gap_pending;
            let kinematics_fresh = sample.kinematics_fresh && !input.heading_gap_pending;
            let accel_mps2 = input.accel_history.sample_vector(target).or_else(|| {
                input
                    .accel_history
                    .latest()
                    .filter(|(ts, _)| {
                        target
                            .0
                            .checked_since(ts.0)
                            .is_none_or(|age| age <= HISTORY_HOLD_MAX)
                    })
                    .map(|(_, value)| value)
            });
            let position = input.pos_history.sample_point(target).or_else(|| {
                input
                    .pos_history
                    .latest()
                    .filter(|(ts, _)| {
                        target
                            .0
                            .checked_since(ts.0)
                            .is_none_or(|age| age <= HISTORY_HOLD_MAX)
                    })
                    .map(|(_, point)| point)
            });
            let prior_rate_rad_s = self.effective_heading_prior_rate(row.key, input);
            let tracker_enabled =
                global_enabled && !input.calibration.reliable_reference && prior_rate_rad_s > 0.0;

            self.heading_scratch.push(HeadingTrackerSnapshot {
                bone,
                status,
                raw: sample.raw,
                calibration: input.calibration,
                accel_mps2,
                position,
                prior_rate_rad_s,
                enabled: tracker_enabled,
                rotation_fresh,
                kinematics_fresh,
                observed_at: Some(sample.observed_at),
                firmware_moving: input.firmware_moving(),
                joint_axes: input.joint_axes,
            });
            slot_keys[bone.index()] = Some((row.key, tracker_enabled, status));
        }

        let props = self.profiles.user.skeleton_proportions();
        let outputs = self.heading.step(
            at,
            &self.heading_scratch,
            props,
            solver.options.knee_valgus_standing_deg,
            solver.options.knee_valgus_bent_deg,
            global_enabled,
        );

        let mut any_telemetry_changed = false;
        let mut any_joint_axes_saved = false;
        let next_rev = slimevr_domain::Revision(self.revisions.overview_revision.0 + 1);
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
                self.orientations[idx] = calibrated;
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
                solver.set_rotation(bone, rot_at, rot);
            }

            let next_yaw_deg = self.inputs.get(&key).and_then(|input| {
                input.status().is_present().then(|| {
                    let deg = input.yaw_correction(global_enabled).to_degrees();
                    if deg == 0.0 { 0.0 } else { deg }
                })
            });
            if let Some(row) = self.trackers.get(key)
                && (row.stay_aligned_locked != locked
                    || opt_f32_changed(row.stay_aligned_yaw_deg, next_yaw_deg, 0.1)
                    || opt_f32_changed(row.stay_aligned_sigma_deg, sigma_deg, 0.1)
                    || opt_f32_changed(row.mounting_mismatch_deg, mounting_mismatch_deg, 0.5))
                && let Some(telemetry) = self.trackers.telemetry_mut(key)
            {
                *telemetry.stay_aligned_locked = locked;
                *telemetry.stay_aligned_yaw_deg = next_yaw_deg;
                *telemetry.stay_aligned_sigma_deg = sigma_deg;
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
    pub(in crate::world) fn invalidate_stay_aligned_drift(&mut self, key: TrackerKey) {
        let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        if let Some(bone) = bone {
            self.heading.invalidate_bone_drift(bone);
        }
        self.clear_stay_aligned_cached_output(key, false);
    }

    /// Invalidates all heading state AND calibrated joint axes for `key` (Mounting Reset,
    /// Clear Mounting, Manual Mounting, or bone reassignment).
    pub(in crate::world) fn invalidate_stay_aligned_mounting(
        &mut self,
        key: TrackerKey,
        clear_raw_ring: bool,
    ) {
        let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        if let Some(bone) = bone {
            self.heading.invalidate_bone_mounting(bone, clear_raw_ring);
        }
        self.clear_stay_aligned_cached_output(key, true);
    }

    fn clear_stay_aligned_cached_output(&mut self, key: TrackerKey, clear_joint_axes: bool) {
        let global_enabled = self.profiles.stay_aligned_enabled;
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
        input.recalibrate(global_enabled);
        let next_yaw_deg = input.stay_aligned_yaw_deg(global_enabled);
        let next_mismatch = input.stay_aligned_mounting_mismatch_deg(global_enabled);
        if let Some(row) = self.trackers.get(key)
            && (row.stay_aligned_yaw_deg != next_yaw_deg
                || row.stay_aligned_sigma_deg.is_some()
                || row.mounting_mismatch_deg != next_mismatch
                || row.stay_aligned_locked)
        {
            let revision = self.changed();
            if let Some(row) = self.trackers.telemetry_mut(key) {
                *row.row_revision = revision;
                *row.stay_aligned_yaw_deg = next_yaw_deg;
                *row.stay_aligned_sigma_deg = None;
                *row.mounting_mismatch_deg = next_mismatch;
                *row.stay_aligned_locked = false;
            }
        }
    }

    pub(super) fn refresh_stay_aligned(&mut self, solver: &mut SkeletonSolver) {
        let mut bumped = false;
        let stay_aligned = self.profiles.stay_aligned_enabled;
        if !stay_aligned {
            self.heading.reset_drift_all(false);
        }
        let next_rev = slimevr_domain::Revision(self.revisions.overview_revision.0 + 1);
        for (&key, input) in &mut self.inputs {
            if !stay_aligned {
                input.heading_yaw_rad = 0.0;
                input.heading_sigma_deg = None;
                input.heading_mounting_mismatch_deg = None;
                input.heading_locked = false;
            } else if let Some(bone) = self.trackers.get(key).and_then(|row| row.assigned_bone) {
                self.heading.on_continuity_gap(bone);
            }
            input.recalibrate(stay_aligned);
            let locked = input.stay_aligned_locked();
            let yaw_deg = input.stay_aligned_yaw_deg(stay_aligned);
            let sigma_deg = input.stay_aligned_sigma_deg(stay_aligned);
            let mounting_mismatch_deg = input.stay_aligned_mounting_mismatch_deg(stay_aligned);
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered Stay Aligned tracker");
            if *row.stay_aligned_locked != locked
                || *row.stay_aligned_yaw_deg != yaw_deg
                || *row.stay_aligned_sigma_deg != sigma_deg
                || *row.mounting_mismatch_deg != mounting_mismatch_deg
            {
                *row.stay_aligned_locked = locked;
                *row.stay_aligned_yaw_deg = yaw_deg;
                *row.stay_aligned_sigma_deg = sigma_deg;
                *row.mounting_mismatch_deg = mounting_mismatch_deg;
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

    fn effective_heading_prior_rate(&self, key: TrackerKey, input: &TrackerInput) -> f32 {
        if input.calibration.reliable_reference
            || is_output_transport(input.origin)
            || input.yaw_rate == 0.0
        {
            return 0.0;
        }
        self.telemetry
            .drift_estimators
            .get(&key)
            .and_then(|drift| drift.rate_deg_per_min())
            .map(|deg_per_min| (deg_per_min / 60.0).to_radians().max(MIN_PRIOR_RATE_RAD_S))
            .unwrap_or(input.yaw_rate)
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

fn sampled_raw_for_heading(input: &TrackerInput, target: PoseTime) -> Option<HeadingRawSample> {
    // True short-span bracket (<= 120 ms) or exact hit: safe for both Factor A and 50 Hz Factor B.
    if let Some(att) = input.raw_rot_history.sample_attitude(target) {
        return Some(HeadingRawSample {
            raw: RawRotation::from_wire_xyzw(att.xyzw()),
            observed_at: target.0,
            rotation_fresh: true,
            kinematics_fresh: true,
        });
    }
    // Long stationary bracket (<= 1500 ms, <= 2 deg): smooth attitude for Rest/Guards, never 50 Hz B.
    if let Some(raw) = input.raw_rot_history.sample_raw(target, false) {
        return Some(HeadingRawSample {
            raw,
            observed_at: target.0,
            rotation_fresh: true,
            kinematics_fresh: false,
        });
    }
    let (last_t, last_r) = input.raw_rot_history.latest().or(input.raw)?;
    let fresh = if target.0 >= last_t.0 {
        target
            .0
            .checked_since(last_t.0)
            .is_some_and(|age| age <= ROTATION_FRESH_HOLD_MAX)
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
