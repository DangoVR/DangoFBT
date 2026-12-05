mod accel_procrustes;
mod closed_chain;
mod filter;
mod guards;
mod joint_2dof;
mod rest;

use slimevr_domain::{
    ActiveStatus, Angle, BONE_COUNT, Bone, MonoTime, Point, RawRotation, Rotation, SensorSpace,
    SkeletonProportions, Vector, WorldSpace,
};

use self::accel_procrustes::AccelProcrustesManager;
use self::closed_chain::ClosedChainManager;
use self::filter::{HeadingFilter, MAX_SLOTS};
use self::joint_2dof::{Joint2DofManager, JointKind, JointStepInput};
use self::rest::{RestDetector, detect_common_mode_yaw_delta};
use crate::TrackerCalibration;

pub(crate) type Orientation = Rotation<slimevr_domain::BoneSpace, WorldSpace>;

const NOMINAL_STEP_DT_S: f64 = 0.02;

/// Calibrated 2-DoF functional joint axes in a tracker's sensor PCB frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct JointSensorAxes {
    /// Axis used when this bone is the child of a 2-DoF joint (Knee child, Ankle child, Elbow child).
    pub proximal: Option<[f32; 3]>,
    /// Axis used when this bone is the parent of a 2-DoF joint (Knee parent, Ankle parent, Elbow parent).
    pub distal: Option<[f32; 3]>,
}

impl JointSensorAxes {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.proximal.is_none() && self.distal.is_none()
    }
}

/// Synchronized 50 Hz snapshot for one physical tracker or optical reference.
#[derive(Debug, Clone, Copy)]
pub struct HeadingTrackerSnapshot {
    pub bone: Bone,
    pub status: ActiveStatus,
    pub raw: RawRotation,
    pub calibration: TrackerCalibration,
    pub accel_mps2: Option<Vector<SensorSpace>>,
    pub position: Option<Point<WorldSpace>>,
    pub prior_rate_rad_s: f32,
    pub enabled: bool,
    pub joint_axes: JointSensorAxes,
}

/// Output state written back to each tracker by [`HeadingEstimator::step`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HeadingOutput {
    pub yaw_rad: f32,
    pub sigma_deg: Option<f32>,
    pub resting: bool,
    pub mounting_mismatch_deg: Option<f32>,
    pub calibrated_joint_axes: JointSensorAxes,
    pub cleared_stale_proximal: bool,
    pub cleared_stale_distal: bool,
}

/// Synchronized 6-axis magnetometer-free heading estimator combining:
/// - Factor A: hardened relative rest lock with common-mode spin guard & drift-envelope relock
/// - Factor B: Laidig 2022 2-DoF kinematic constraint (knee, elbow, ankle) with 50 Hz LPF + 25 Hz update & 5D axis diagnostic
/// - Factor D: neck-compensated `[0.5 Hz, 3.0 Hz]` velocity-domain 2D Procrustes for torso translation
/// - Factor E: stationary-endpoint closed-chain anchoring against 6DoF optical HMD position
/// - Factor C: hard-ROM & upright leg anti-crossing inequality guards
#[derive(Debug, Clone)]
pub struct HeadingEstimator {
    filter: HeadingFilter,
    rest: [RestDetector; BONE_COUNT],
    joints: Joint2DofManager,
    closed_chain: ClosedChainManager,
    accel_procrustes: AccelProcrustesManager,
    bone_slot: [Option<usize>; BONE_COUNT],
    prev_raw_yaw: [Option<f32>; BONE_COUNT],
    prev_cal_world: [Option<Orientation>; BONE_COUNT],
    last_step_at: Option<MonoTime>,
    guard_tick: u8,
}

impl Default for HeadingEstimator {
    fn default() -> Self {
        Self {
            filter: HeadingFilter::default(),
            rest: std::array::from_fn(|_| RestDetector::default()),
            joints: Joint2DofManager::default(),
            closed_chain: ClosedChainManager::default(),
            accel_procrustes: AccelProcrustesManager::default(),
            bone_slot: [None; BONE_COUNT],
            prev_raw_yaw: [None; BONE_COUNT],
            prev_cal_world: [None; BONE_COUNT],
            last_step_at: None,
            guard_tick: 0,
        }
    }
}

impl HeadingEstimator {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset_all(&mut self) {
        self.filter.reset_all();
        for detector in &mut self.rest {
            detector.reset();
        }
        self.joints.reset_all();
        self.closed_chain.reset_all();
        self.accel_procrustes.reset_all();
        self.bone_slot = [None; BONE_COUNT];
        self.prev_raw_yaw = [None; BONE_COUNT];
        self.prev_cal_world = [None; BONE_COUNT];
        self.last_step_at = None;
        self.guard_tick = 0;
    }

    /// Resets transient drift state across all bones while preserving calibrated sensor-frame joint axes.
    pub fn reset_drift_all(&mut self, clear_raw_ring: bool) {
        self.filter.reset_all();
        for detector in &mut self.rest {
            detector.reset();
        }
        self.joints.reset_runtime_all(clear_raw_ring);
        self.closed_chain.reset_all();
        self.accel_procrustes.reset_all();
        self.bone_slot = [None; BONE_COUNT];
        self.prev_raw_yaw = [None; BONE_COUNT];
        self.prev_cal_world = [None; BONE_COUNT];
        self.last_step_at = None;
        self.guard_tick = 0;
    }

    /// Resets transient drift state on Full Reset while keeping calibrated sensor-frame joint axes
    /// (arming residual verification for persisted axes loaded from disk).
    pub fn on_full_reset(&mut self) {
        self.reset_drift_all(true);
        self.joints.on_full_reset();
    }

    /// Invalidates transient drift state for `bone` (on Yaw Reset, temporary disconnect, or mag toggle)
    /// while preserving calibrated sensor-frame joint axes.
    pub fn invalidate_bone_drift(&mut self, bone: Bone) {
        let idx = bone.index();
        if let Some(slot) = self.bone_slot[idx].take() {
            self.filter.clear_slot(slot);
        }
        self.rest[idx].reset();
        self.prev_raw_yaw[idx] = None;
        self.prev_cal_world[idx] = None;
        self.joints.reset_bone_runtime(bone, true);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
    }

    /// Invalidates all estimator state AND calibrated joint axes for `bone` (on Mounting Reset,
    /// Clear Mounting, Manual Mounting, bone reassignment, or permanent detach).
    pub fn invalidate_bone_mounting(&mut self, bone: Bone, clear_raw_ring: bool) {
        let idx = bone.index();
        if let Some(slot) = self.bone_slot[idx].take() {
            self.filter.clear_slot(slot);
        }
        self.rest[idx].reset();
        self.prev_raw_yaw[idx] = None;
        self.prev_cal_world[idx] = None;
        self.joints.reset_bone_mounting(bone, clear_raw_ring);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
    }

    /// Replays buffered pre-mounting raw quaternion pairs with newly solved mounting calibrations
    /// so `MountingStep` / `MountingPose` can calibrate sensor-frame joint axes immediately.
    pub fn calibrate_joints_from_raw_history(
        &mut self,
        cals: &[Option<TrackerCalibration>; BONE_COUNT],
    ) -> [JointSensorAxes; BONE_COUNT] {
        self.joints.calibrate_from_raw_history(cals)
    }

    /// Preserves `Resting` status and calibrated joint axes across brief HID WOM / continuity gaps
    /// while dropping derivative and closed-chain windows referencing `bone`.
    pub fn on_continuity_gap(&mut self, bone: Bone) {
        let idx = bone.index();
        self.rest[idx].on_continuity_gap();
        self.prev_raw_yaw[idx] = None;
        self.prev_cal_world[idx] = None;
        self.joints.reset_bone_runtime(bone, true);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
    }

    /// Steps the synchronized heading estimator at timestamp `at` and returns outputs
    /// indexed by `Bone::index()`.
    pub fn step(
        &mut self,
        at: MonoTime,
        snapshots: &[HeadingTrackerSnapshot],
        proportions: SkeletonProportions,
        knee_valgus_standing_deg: [f32; 2],
        knee_valgus_bent_deg: [f32; 2],
        global_enabled: bool,
    ) -> [HeadingOutput; BONE_COUNT] {
        let mut out = [HeadingOutput::default(); BONE_COUNT];
        let dt_s = self
            .last_step_at
            .and_then(|prev| at.checked_since(prev))
            .map_or(NOMINAL_STEP_DT_S, |d| d.as_secs_f64().clamp(0.001, 0.25));
        self.last_step_at = Some(at);

        let mut present_mask = [false; BONE_COUNT];
        let mut base_rots: [Option<Orientation>; BONE_COUNT] = [None; BONE_COUNT];
        let mut snap_by_bone: [Option<&HeadingTrackerSnapshot>; BONE_COUNT] = [None; BONE_COUNT];
        let mut cm_samples = [(Bone::Head, Orientation::IDENTITY, Orientation::IDENTITY); 24];
        let mut cm_len = 0_usize;

        for snap in snapshots {
            let idx = snap.bone.index();
            present_mask[idx] = true;
            snap_by_bone[idx] = Some(snap);
            let base = snap.calibration.calibrated(snap.raw, 0.0);
            base_rots[idx] = Some(base);

            let is_free = global_enabled
                && snap.enabled
                && !snap.calibration.reliable_reference
                && snap.prior_rate_rad_s > 0.0;
            if is_free {
                let slot = self.allocate_slot_for(snap.bone);
                let delta = slot.map_or(0.0, |s| self.filter.delta_rad(s));
                let curr_cal = snap.calibration.calibrated(snap.raw, delta);
                if let Some(prev_cal) = self.prev_cal_world[idx]
                    && cm_len < cm_samples.len()
                {
                    cm_samples[cm_len] = (snap.bone, prev_cal, curr_cal);
                    cm_len += 1;
                }
                self.prev_cal_world[idx] = Some(curr_cal);
            } else {
                if let Some(slot) = self.bone_slot[idx].take() {
                    self.filter.clear_slot(slot);
                }
                self.rest[idx].reset();
                self.prev_raw_yaw[idx] = None;
                if snap.bone == Bone::Head {
                    if let Some(prev_cal) = self.prev_cal_world[idx]
                        && cm_len < cm_samples.len()
                    {
                        cm_samples[cm_len] = (snap.bone, prev_cal, base);
                        cm_len += 1;
                    }
                    self.prev_cal_world[idx] = Some(base);
                } else {
                    self.prev_cal_world[idx] = None;
                }
            }
        }

        // Release slots for any bone no longer present in snapshots.
        for (idx, &present) in present_mask.iter().enumerate() {
            if !present {
                if let Some(slot) = self.bone_slot[idx].take() {
                    self.filter.clear_slot(slot);
                }
                self.rest[idx].reset();
                self.prev_raw_yaw[idx] = None;
                self.prev_cal_world[idx] = None;
            }
        }

        if !global_enabled {
            self.step_joints(dt_s, &snap_by_bone, &base_rots, false);
            self.populate_joint_outputs(&mut out);
            return out;
        }

        let common_mode_dyaw = detect_common_mode_yaw_delta(&cm_samples[..cm_len]);
        let mut resting_bones = [false; BONE_COUNT];

        // 1. Factor A (RestDetector) + EKF Predict per free tracker.
        for bone in Bone::ALL {
            let idx = bone.index();
            let Some(snap) = snap_by_bone[idx] else {
                continue;
            };
            let Some(slot) = self.bone_slot[idx] else {
                continue;
            };
            let cur_delta = self.filter.delta_rad(slot);
            let d_rest = self.rest[idx].update(
                at,
                snap.raw,
                snap.calibration,
                snap.accel_mps2,
                snap.status,
                snap.prior_rate_rad_s,
                common_mode_dyaw,
                dt_s as f32,
                cur_delta,
            );
            if d_rest != 0.0 {
                self.filter.apply_rest_absorption(slot, f64::from(d_rest));
            }
            let is_resting = self.rest[idx].is_resting();
            resting_bones[idx] = is_resting;

            let abs_turn_rad = if let Some(base) = base_rots[idx]
                && has_yaw(base)
            {
                let cur_yaw = tracker_yaw(base).radians();
                let dy = self.prev_raw_yaw[idx].map_or(0.0, |prev| {
                    Angle::from_radians(prev)
                        .signed_radians_to(Angle::from_radians(cur_yaw))
                        .abs()
                });
                self.prev_raw_yaw[idx] = Some(cur_yaw);
                f64::from(dy)
            } else {
                self.prev_raw_yaw[idx] = None;
                0.0
            };

            self.filter.predict_slot(
                slot,
                dt_s,
                is_resting,
                f64::from(snap.prior_rate_rad_s),
                abs_turn_rad,
            );
        }

        // 2. Factor B: 2-DoF Laidig kinematic constraints (knee, elbow, ankle).
        self.step_joints(dt_s, &snap_by_bone, &base_rots, true);

        // 3. Factor E: Stationary-endpoint closed-chain anchoring against 6DoF HMD.
        let head_snap = snap_by_bone[Bone::Head.index()]
            .filter(|s| s.calibration.reliable_reference && s.status == ActiveStatus::Ok);
        let head_pos = head_snap.and_then(|s| s.position);
        let head_rot = head_snap.and_then(|_| base_rots[Bone::Head.index()]);
        self.closed_chain.step(
            dt_s,
            head_pos,
            head_rot,
            proportions,
            &base_rots,
            &self.bone_slot,
            &resting_bones,
            &mut self.filter,
        );

        // 4. Factor D: Velocity-domain 2D Procrustes alignment for translating torso trackers.
        self.accel_procrustes.step(
            dt_s,
            head_pos,
            head_rot,
            proportions,
            &snap_by_bone,
            &base_rots,
            &self.bone_slot,
            &resting_bones,
            &mut self.filter,
        );

        // 5. Factor C: Hard-ROM & leg anti-crossing inequality guards (decimated to 2 Hz).
        let run_guards = self.guard_tick == 0;
        self.guard_tick = (self.guard_tick + 1) % 25;
        if run_guards {
            guards::apply_guards(
                &base_rots,
                &self.bone_slot,
                &resting_bones,
                knee_valgus_standing_deg,
                knee_valgus_bent_deg,
                &mut self.filter,
            );
        }

        // 6. Collect outputs.
        for bone in Bone::ALL {
            let idx = bone.index();
            if let Some(slot) = self.bone_slot[idx] {
                out[idx] = HeadingOutput {
                    yaw_rad: self.filter.delta_rad(slot),
                    sigma_deg: self.filter.sigma_deg(slot),
                    resting: resting_bones[idx],
                    mounting_mismatch_deg: self.joints.bone_mounting_mismatch_deg(bone),
                    ..HeadingOutput::default()
                };
            }
        }
        self.populate_joint_outputs(&mut out);
        out
    }

    fn step_joints(
        &mut self,
        dt_s: f64,
        snap_by_bone: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        base_rots: &[Option<Orientation>; BONE_COUNT],
        global_enabled: bool,
    ) {
        for kind in JointKind::ALL {
            let (parent, child) = kind.bones();
            let p_idx = parent.index();
            let c_idx = child.index();
            let input = match (
                snap_by_bone[p_idx].filter(|s| s.status == ActiveStatus::Ok),
                snap_by_bone[c_idx].filter(|s| s.status == ActiveStatus::Ok),
                base_rots[p_idx],
                base_rots[c_idx],
            ) {
                (Some(p_snap), Some(c_snap), Some(q1_base), Some(q2_base)) => {
                    Some(JointStepInput {
                        q1_base,
                        q2_base,
                        raw1: p_snap.raw,
                        raw2: c_snap.raw,
                        cal1: p_snap.calibration,
                        cal2: c_snap.calibration,
                        persisted_j1: p_snap.joint_axes.distal,
                        persisted_j2: c_snap.joint_axes.proximal,
                        parent_slot: self.bone_slot[p_idx],
                        child_slot: self.bone_slot[c_idx],
                        dt_s,
                        global_enabled,
                    })
                }
                _ => None,
            };
            self.joints.step_joint(kind, input, &mut self.filter);
        }
    }

    fn populate_joint_outputs(&mut self, out: &mut [HeadingOutput; BONE_COUNT]) {
        let stale_flags = self.joints.take_stale_cleared_flags();
        for bone in Bone::ALL {
            let idx = bone.index();
            out[idx].calibrated_joint_axes = self.joints.bone_sensor_axes(bone);
            out[idx].cleared_stale_proximal = stale_flags[idx].0;
            out[idx].cleared_stale_distal = stale_flags[idx].1;
        }
    }

    fn allocate_slot_for(&mut self, bone: Bone) -> Option<usize> {
        let idx = bone.index();
        if let Some(slot) = self.bone_slot[idx] {
            return Some(slot);
        }
        let mut used = [false; MAX_SLOTS];
        for s in self.bone_slot.into_iter().flatten() {
            if s < MAX_SLOTS {
                used[s] = true;
            }
        }
        let free = used.iter().position(|&u| !u)?;
        self.filter.ensure_slot(free, true);
        self.bone_slot[idx] = Some(free);
        Some(free)
    }

    #[cfg(test)]
    pub(crate) fn debug_knee_axes(&self, right: bool) -> ([f64; 3], [f64; 3], bool) {
        let kind = if right {
            JointKind::RightKnee
        } else {
            JointKind::LeftKnee
        };
        self.joints.joint_axes(kind)
    }
}

#[must_use]
pub fn yaw_rotation(rad: f32) -> Rotation<WorldSpace, WorldSpace> {
    Rotation::from_euler_yxz(0.0, rad, 0.0)
}

#[must_use]
pub fn tracker_yaw(rotation: Orientation) -> Angle {
    let [_, y, _, w] = rotation.euler_heading().xyzw();
    Angle::from_radians(2.0 * y.atan2(w))
}

// Both poles (+X within 30° of world ±Y) sit near the Euler YZX singularity.
#[must_use]
pub fn has_yaw(rotation: Orientation) -> bool {
    rotation.to_mat3()[1][0].abs() < 0.866_025_4
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn ms(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    fn snap(
        bone: Bone,
        rot: Orientation,
        prior_rate_deg_s: f32,
        reliable: bool,
    ) -> HeadingTrackerSnapshot {
        HeadingTrackerSnapshot {
            bone,
            status: ActiveStatus::Ok,
            raw: RawRotation::from_wire_xyzw(rot.xyzw()),
            calibration: TrackerCalibration {
                reliable_reference: reliable,
                ..TrackerCalibration::default()
            },
            accel_mps2: Some(Vector::ZERO),
            position: None,
            prior_rate_rad_s: prior_rate_deg_s.to_radians(),
            enabled: true,
            joint_axes: JointSensorAxes::default(),
        }
    }

    #[test]
    fn rest_absorbs_drift_and_rejects_common_mode_chair_spin() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q0: Orientation = Rotation::IDENTITY;

        // Warm into resting for 1.5 seconds (75 ticks @ 20 ms).
        for tick in 0..=75 {
            let t = ms(tick * 20);
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
                snap(Bone::RightUpperLeg, q0, 0.2, false),
            ];
            let out = est.step(t, &snaps, props, [0.0; 2], [0.0; 2], true);
            if tick == 75 {
                assert!(out[Bone::Hip.index()].resting);
            }
        }

        // Phase 1: Hip alone drifts at 0.3 deg/s for 10 seconds -> absorbed completely.
        for tick in 76..=575 {
            let t = ms(tick * 20);
            let drift_rad = (0.3_f32 * ((tick - 75) as f32 * 0.02)).to_radians();
            let q_hip: Orientation = yaw_rotation(drift_rad).into_space();
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q_hip, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
                snap(Bone::RightUpperLeg, q0, 0.2, false),
            ];
            let out = est.step(t, &snaps, props, [0.0; 2], [0.0; 2], true);
            if tick == 575 {
                let err = (out[Bone::Hip.index()].yaw_rad + drift_rad)
                    .to_degrees()
                    .abs();
                assert!(err < 0.25, "expected drift absorbed, residual={err} deg");
            }
        }

        // Phase 2: Reset and test 3 deg/s common-mode chair spin over 90 deg -> must unlock & not absorb.
        est.reset_all();
        for tick in 0..=75 {
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
            ];
            est.step(ms(tick * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
        }
        let before = est.step(
            ms(75 * 20),
            &[
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
            ],
            props,
            [0.0; 2],
            [0.0; 2],
            true,
        )[Bone::Hip.index()]
        .yaw_rad;

        // Spin everyone at 3.0 deg/s for 30 s (90 deg).
        for step_i in 1..=1500 {
            let t = ms((75 + step_i) * 20);
            let yaw = (3.0_f32 * (step_i as f32 * 0.02)).to_radians();
            let q_spin: Orientation = yaw_rotation(yaw).into_space();
            let out = est.step(
                t,
                &[
                    snap(Bone::Head, q_spin, 0.0, true),
                    snap(Bone::Hip, q_spin, 0.2, false),
                    snap(Bone::LeftUpperLeg, q_spin, 0.2, false),
                ],
                props,
                [0.0; 2],
                [0.0; 2],
                true,
            );
            if step_i == 1500 {
                let lag_deg = (out[Bone::Hip.index()].yaw_rad - before).abs().to_degrees();
                assert!(
                    !out[Bone::Hip.index()].resting && lag_deg <= 0.5,
                    "chair spin should not lock/absorb, lag={lag_deg} deg"
                );
            }
        }
    }

    #[test]
    fn rest_exits_on_slow_single_limb_turn_and_never_eats_motion() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q0: Orientation = Rotation::IDENTITY;

        // Warm into resting for 1.5 s.
        for tick in 0..=75 {
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
            if tick == 75 {
                assert!(out[Bone::LeftUpperLeg.index()].resting);
            }
        }

        // Slowly turn ONLY LeftUpperLeg at 10 deg/s for 2.5 s (25 deg total).
        // RestDetector must unlock quickly and never eat the turn into correction.
        let mut unlocked_by_300ms = false;
        let mut final_corr_deg = 0.0_f32;
        for step_i in 1..=125 {
            let t = ms((75 + step_i) * 20);
            let yaw = (10.0_f32 * (step_i as f32 * 0.02)).to_radians();
            let q_leg: Orientation = yaw_rotation(yaw).into_space();
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q_leg, 0.2, false),
            ];
            let out = est.step(t, &snaps, props, [0.0; 2], [0.0; 2], true);
            if step_i == 15 {
                unlocked_by_300ms = !out[Bone::LeftUpperLeg.index()].resting;
            }
            final_corr_deg = out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees().abs();
        }
        assert!(
            unlocked_by_300ms,
            "single-limb 10 deg/s turn must exit Resting within 300 ms"
        );
        assert!(
            final_corr_deg < 1.5,
            "slow single-limb turn must not be eaten into yaw correction, got {final_corr_deg:.2} deg"
        );
    }

    #[test]
    fn seated_knees_together_never_shoves_thigh_left() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q0: Orientation = Rotation::IDENTITY;
        // Seated thighs pitched 65 deg forward with knees turned slightly inward (-10 deg sep).
        let q_left: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            65.0_f32.to_radians(),
            (-5.0_f32).to_radians(),
            0.0,
        )
        .into_space();
        let q_right: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            65.0_f32.to_radians(),
            5.0_f32.to_radians(),
            0.0,
        )
        .into_space();

        let mut max_left_deg = 0.0_f32;
        let mut max_right_deg = 0.0_f32;
        for tick in 0..=500 {
            let snaps = [
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q_left, 0.2, false),
                snap(Bone::RightUpperLeg, q_right, 0.2, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
            max_left_deg =
                max_left_deg.max(out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees().abs());
            max_right_deg =
                max_right_deg.max(out[Bone::RightUpperLeg.index()].yaw_rad.to_degrees().abs());
        }
        assert!(
            max_left_deg < 1.5 && max_right_deg < 1.5,
            "seated knees together must not shove thighs, got L={max_left_deg:.2} deg R={max_right_deg:.2} deg"
        );
    }

    #[test]
    fn knee_2dof_recovers_injected_heading_error_without_screw_home_bias() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;

        // Phase 1 (0..4 s): clean post-reset flexion calibrates joint axes at delta = 0.
        // Phase 2 (4..24 s): inject +12 deg heading error on LeftLowerLeg and verify recovery.
        let injected_err_rad = 12.0_f32.to_radians();
        let mut last_rel_err_deg = 12.0_f32;
        for k in 0..=1_200 {
            let t_s = k as f32 * 0.02;
            let thigh_yaw = 0.25 * (0.9 * t_s).sin();
            let thigh_pitch = -0.35 * (1.3 * t_s).sin();
            let q_thigh: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                thigh_pitch,
                thigh_yaw,
                0.1 * (0.7 * t_s).cos(),
            )
            .into_space();

            let flex_deg = 45.0 * (1.0 - (2.4 * t_s).cos());
            let ie_deg = 0.3695 * flex_deg - 2.958e-3 * flex_deg * flex_deg
                + 7.666e-6 * flex_deg * flex_deg * flex_deg;
            // Screw-home anatomical order: knee flexion first around femoral +X, then tibial IE
            // rotation around the shin's own +Y axis (R_x(-flex) * R_y(ie)).
            let q_flex = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                (-flex_deg).to_radians(),
                0.0,
                0.0,
            );
            let q_ie =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, ie_deg.to_radians(), 0.0);
            let q_local = q_flex * q_ie;
            let q_shin_true: Orientation = (q_thigh.into_space::<WorldSpace, WorldSpace>()
                * q_local.into_space::<WorldSpace, WorldSpace>())
            .into_space();
            let q_shin: Orientation = if k < 200 {
                q_shin_true
            } else {
                (yaw_rotation(injected_err_rad)
                    * q_shin_true.into_space::<WorldSpace, WorldSpace>())
                .into_space()
            };

            let snaps = [
                snap(Bone::LeftUpperLeg, q_thigh, 0.2, false),
                snap(Bone::LeftLowerLeg, q_shin, 0.2, false),
            ];
            let out = est.step(ms(k * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
            let est_rel =
                out[Bone::LeftLowerLeg.index()].yaw_rad - out[Bone::LeftUpperLeg.index()].yaw_rad;
            last_rel_err_deg = (est_rel + injected_err_rad).abs().to_degrees();
        }
        assert!(
            last_rel_err_deg < 2.5,
            "expected 2-DoF knee recovery < 2.5 deg, got {last_rel_err_deg} deg"
        );
    }

    #[test]
    fn factor_e_anchors_pelvis_during_standing_squat() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let injected_thigh_err = 10.0_f32.to_radians();

        // Warm up feet into Resting for 1.2 s while standing still.
        let q_id: Orientation = Rotation::IDENTITY;
        let p_head_0 = Point::new(0.0, 1.5, 0.0);
        for k in 0..=60 {
            let mut hmd = snap(Bone::Head, q_id, 0.0, true);
            hmd.position = Some(p_head_0);
            let snaps = [
                hmd,
                snap(Bone::Hip, q_id, 0.2, false),
                snap(
                    Bone::LeftUpperLeg,
                    yaw_rotation(injected_thigh_err).into_space(),
                    0.2,
                    false,
                ),
                snap(Bone::LeftLowerLeg, q_id, 0.2, false),
                snap(Bone::LeftFoot, q_id, 0.2, false),
            ];
            est.step(ms(k * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
        }

        // Now feet remain planted/resting while user leans/squats forward and back, producing
        // HMD horizontal excursion consistent with TRUE thigh orientation (without the 10 deg error).
        let mut final_err = 10.0_f32;
        for k in 61..=1_400 {
            let t_s = (k - 60) as f32 * 0.02;
            let pitch = 0.55 * (1.0 - (1.8 * t_s).cos()) * 0.5;
            let q_thigh_true: Orientation =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(pitch, 0.0, 0.0).into_space();
            let q_thigh_drifted: Orientation = (yaw_rotation(injected_thigh_err)
                * q_thigh_true.into_space::<WorldSpace, WorldSpace>())
            .into_space();

            // True head position keeping LeftFoot tail fixed in world space:
            let leg_vec_true = q_thigh_true.rotate_vector(props.tail_offset(Bone::LeftUpperLeg));
            let leg_vec_0 = q_id.rotate_vector(props.tail_offset(Bone::LeftUpperLeg));
            let hmd_pos = Point::new(
                p_head_0.0[0] - (leg_vec_true.0[0] - leg_vec_0.0[0]),
                p_head_0.0[1] - (leg_vec_true.0[1] - leg_vec_0.0[1]),
                p_head_0.0[2] - (leg_vec_true.0[2] - leg_vec_0.0[2]),
            );

            let mut hmd = snap(Bone::Head, q_id, 0.0, true);
            hmd.position = Some(hmd_pos);
            let snaps = [
                hmd,
                snap(Bone::Hip, q_id, 0.2, false),
                snap(Bone::LeftUpperLeg, q_thigh_drifted, 0.2, false),
                snap(Bone::LeftLowerLeg, q_id, 0.2, false),
                snap(Bone::LeftFoot, q_id, 0.2, false),
            ];
            let out = est.step(ms(k * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
            final_err = (out[Bone::LeftUpperLeg.index()].yaw_rad + injected_thigh_err)
                .abs()
                .to_degrees();
        }
        assert!(
            final_err < 3.5,
            "expected Factor E squat recovery < 3.5 deg, got {final_err} deg"
        );
    }

    #[test]
    fn step_performance_n16_under_budget() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let test_bones = [
            Bone::Head,
            Bone::UpperChest,
            Bone::LowerChest,
            Bone::UpperWaist,
            Bone::LowerWaist,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::LeftFoot,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
            Bone::RightFoot,
            Bone::LeftUpperArm,
            Bone::LeftLowerArm,
            Bone::RightUpperArm,
            Bone::RightLowerArm,
        ];
        let snaps: Vec<HeadingTrackerSnapshot> = test_bones
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                let mut s = snap(
                    b,
                    Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.2, 0.1 * i as f32, 0.0)
                        .into_space(),
                    0.2,
                    b == Bone::Head,
                );
                if b == Bone::Head {
                    s.position = Some(Point::new(0.0, 1.6, 0.0));
                }
                s
            })
            .collect();

        // Warmup
        for k in 0..20 {
            est.step(ms(k * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
        }
        let start = std::time::Instant::now();
        let iters = 1000_u64;
        for k in 20..(20 + iters) {
            est.step(ms(k * 20), &snaps, props, [0.0; 2], [0.0; 2], true);
        }
        let per_step_us = start.elapsed().as_secs_f64() * 1e6 / iters as f64;
        assert!(
            per_step_us < 200.0,
            "N=16 debug build step took {per_step_us:.1} us (release will be << 50 us)"
        );
    }

    #[test]
    fn knee_nominal_axes_default_to_anatomical_fe_and_ie() {
        let est = HeadingEstimator::new();
        let (j1, j2, refined) = est.debug_knee_axes(false);
        assert!((j1[0] - 1.0).abs() < 1e-6);
        assert!((j2[1] - 1.0).abs() < 1e-6);
        assert!(!refined);
    }
}
