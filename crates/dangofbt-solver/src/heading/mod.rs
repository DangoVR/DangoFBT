mod accel_procrustes;
mod closed_chain;
mod filter;
mod joint_2dof;
mod lying_chest;
mod rest;
mod seated;

use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Angle, BONE_COUNT, Bone, MonoTime, Point, RawRotation, Rotation, SensorSpace,
    SkeletonProportions, Vector, WorldSpace,
};

use self::accel_procrustes::AccelProcrustesManager;
use self::closed_chain::ClosedChainManager;
use self::filter::HeadingFilter;
use self::joint_2dof::{Joint2DofManager, JointKind, JointStepInput};
use self::rest::{RestDetector, detect_common_mode_yaw_rate};
use crate::TrackerCalibration;

pub(crate) type Orientation = Rotation<dangofbt_domain::BoneSpace, WorldSpace>;

const NOMINAL_STEP: Duration = Duration::from_millis(20);
const LEG_BONES: [Bone; 6] = [
    Bone::LeftUpperLeg,
    Bone::LeftLowerLeg,
    Bone::LeftFoot,
    Bone::RightUpperLeg,
    Bone::RightLowerLeg,
    Bone::RightFoot,
];
const LEG_SETTLE_S: f64 = 1.0;
const LEG_HORIZONTAL_MAX_UP_Y: f32 = 0.50;
const PIVOT_RATE_RAD_S: f32 = 1.0;
// Tibial twist during flexion adds to world yaw even without a change of support.
const SHIN_PIVOT_RATE_RAD_S: f32 = 1.5;
const SWING_RATE_RAD_S: f32 = 4.0;

/// Calibrated 2-DoF functional joint axes in a tracker's sensor PCB frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, bincode::Encode, bincode::Decode)]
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
#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub struct HeadingTrackerSnapshot {
    pub bone: Bone,
    pub status: ActiveStatus,
    pub raw: RawRotation,
    pub calibration: TrackerCalibration,
    pub accel_mps2: Option<Vector<SensorSpace>>,
    /// A new impact in this observation interval, independent of interpolation.
    pub impact: bool,
    pub position: Option<Point<WorldSpace>>,
    pub prior_rate_rad_s: f32,
    pub enabled: bool,
    /// True only when `raw` reflects a fresh rotation observation at this step rather than a
    /// stale/held fallback from an earlier sample.
    pub rotation_fresh: bool,
    /// True only when `raw` is supported by an exact sample or a short-span bracket (`<= 120 ms`)
    /// suitable for 50 Hz finite-difference angular velocity in Factor B.
    pub kinematics_fresh: bool,
    /// Effective timestamp of the underlying rotation sample (`None` defaults to the step timestamp).
    pub observed_at: Option<MonoTime>,
    /// True when on-tracker hardware rest telemetry explicitly reports active motion.
    pub firmware_moving: bool,
    /// True when on-tracker hardware rest telemetry explicitly confirms stationary rest.
    pub firmware_resting: bool,
    pub joint_axes: JointSensorAxes,
}

/// Output state written back to each tracker by [`HeadingEstimator::step`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HeadingOutput {
    pub yaw_rad: f32,
    pub sigma_deg: Option<f32>,
    pub resting: bool,
    pub mounting_mismatch_deg: Option<f32>,
    /// Horizontal mismatch at a stationary endpoint, only when a displacement was measured.
    pub closed_chain_error_m: Option<f32>,
    pub calibrated_joint_axes: JointSensorAxes,
    pub cleared_stale_proximal: bool,
    pub cleared_stale_distal: bool,
}

#[derive(Debug, Clone, Default, bincode::Encode, bincode::Decode)]
struct ChestDrift {
    seated: seated::SeatedChest,
    lying: lying_chest::LyingChest,
}

/// Estimates heading from rest, observable joint motion and synchronized torso translation.
/// Stationary-endpoint displacement is diagnostic only: a foot can slide without rotating.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct HeadingEstimator {
    filter: HeadingFilter,
    rest: [RestDetector; BONE_COUNT],
    chest_drift: [ChestDrift; 2],
    joints: Joint2DofManager,
    closed_chain: ClosedChainManager,
    accel_procrustes: AccelProcrustesManager,
    prev_raw_yaw: [Option<f32>; BONE_COUNT],
    prev_base_world: [Option<(MonoTime, Orientation)>; BONE_COUNT],
    last_step_at: Option<MonoTime>,
    leg_settle_s: f64,
}

impl Default for HeadingEstimator {
    fn default() -> Self {
        Self {
            filter: HeadingFilter::default(),
            rest: std::array::from_fn(|_| RestDetector::default()),
            chest_drift: Default::default(),
            joints: Joint2DofManager::default(),
            closed_chain: ClosedChainManager::default(),
            accel_procrustes: AccelProcrustesManager::default(),
            prev_raw_yaw: [None; BONE_COUNT],
            prev_base_world: [None; BONE_COUNT],
            last_step_at: None,
            leg_settle_s: 0.0,
        }
    }
}

impl HeadingEstimator {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Existing solver-clock stamp for pacing the estimator independently of interpolation lag.
    #[must_use]
    pub const fn last_step_at(&self) -> Option<MonoTime> {
        self.last_step_at
    }

    pub fn reset_all(&mut self) {
        self.filter.reset_all();
        for detector in &mut self.rest {
            detector.reset();
        }
        self.joints.reset_all();
        self.closed_chain.reset_all();
        self.accel_procrustes.reset_all();
        self.chest_drift = Default::default();
        self.prev_raw_yaw = [None; BONE_COUNT];
        self.prev_base_world = [None; BONE_COUNT];
        self.last_step_at = None;
        self.leg_settle_s = 0.0;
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
        self.chest_drift = Default::default();
        self.prev_raw_yaw = [None; BONE_COUNT];
        self.prev_base_world = [None; BONE_COUNT];
        self.last_step_at = None;
        self.leg_settle_s = 0.0;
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
        self.filter.clear_slot(idx);
        self.rest[idx].reset();
        self.prev_raw_yaw[idx] = None;
        self.prev_base_world[idx] = None;
        self.joints.reset_bone_runtime(bone, true);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
        self.invalidate_chest_reference(bone);
    }

    /// Invalidates all estimator state AND calibrated joint axes for `bone` (on Mounting Reset,
    /// Clear Mounting, Manual Mounting, bone reassignment, or permanent detach).
    pub fn invalidate_bone_mounting(&mut self, bone: Bone, clear_raw_ring: bool) {
        let idx = bone.index();
        self.filter.clear_slot(idx);
        self.rest[idx].reset();
        self.prev_raw_yaw[idx] = None;
        self.prev_base_world[idx] = None;
        self.joints.reset_bone_mounting(bone, clear_raw_ring);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
        self.invalidate_chest_reference(bone);
    }

    fn invalidate_chest_reference(&mut self, bone: Bone) {
        match bone {
            Bone::Head | Bone::Hip | Bone::UpperChest | Bone::LowerChest => {
                self.chest_drift = Default::default();
                self.filter.clear_chest_offsets();
            }
            Bone::LeftUpperLeg | Bone::RightUpperLeg => {
                for chest in &mut self.chest_drift {
                    chest.seated = Default::default();
                }
            }
            _ => {}
        }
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
        self.prev_base_world[idx] = None;
        self.joints.reset_bone_runtime(bone, true);
        self.closed_chain.reset_bone(bone);
        self.accel_procrustes.reset_bone(bone);
        self.invalidate_chest_reference(bone);
    }

    /// Drops stale derivative, closed-chain, and Procrustes windows across all bones after
    /// resuming from a temporary bypass while preserving learned heading deltas, covariances,
    /// rest classification, and calibrated sensor-frame joint axes.
    pub fn on_resume_from_bypass(&mut self) {
        for detector in &mut self.rest {
            detector.on_continuity_gap();
        }
        self.prev_raw_yaw = [None; BONE_COUNT];
        self.prev_base_world = [None; BONE_COUNT];
        self.joints.reset_runtime_all(true);
        self.closed_chain.reset_all();
        self.accel_procrustes.reset_all();
        self.chest_drift = Default::default();
        self.filter.clear_chest_offsets();
        self.last_step_at = None;
    }

    /// Steps the synchronized heading estimator at timestamp `at` and returns outputs
    /// indexed by `Bone::index()`.
    pub fn step(
        &mut self,
        at: MonoTime,
        snapshots: &[HeadingTrackerSnapshot],
        proportions: SkeletonProportions,
        global_enabled: bool,
    ) -> [HeadingOutput; BONE_COUNT] {
        let elapsed = self
            .last_step_at
            .and_then(|prev| at.checked_since(prev))
            .unwrap_or(NOMINAL_STEP);
        self.step_aligned(at, elapsed, snapshots, proportions, global_enabled)
    }

    /// A delayed receiver held the target. Advance pacing without replaying the observation.
    pub fn hold_slot(&mut self, at: MonoTime) {
        self.last_step_at = Some(at);
    }

    /// `at` measures freshness on the engine clock. `elapsed` spans aligned pose targets.
    pub fn step_aligned(
        &mut self,
        at: MonoTime,
        elapsed: Duration,
        snapshots: &[HeadingTrackerSnapshot],
        proportions: SkeletonProportions,
        global_enabled: bool,
    ) -> [HeadingOutput; BONE_COUNT] {
        let mut out = [HeadingOutput::default(); BONE_COUNT];
        let dt_s = elapsed.as_secs_f64().clamp(0.001, 0.25);
        self.last_step_at = Some(at);

        let mut bone_slots = [None; BONE_COUNT];
        let mut obs_fresh = [false; BONE_COUNT];
        let mut kinematics_fresh = [false; BONE_COUNT];
        let mut base_rots: [Option<Orientation>; BONE_COUNT] = [None; BONE_COUNT];
        let mut snap_by_bone: [Option<&HeadingTrackerSnapshot>; BONE_COUNT] = [None; BONE_COUNT];
        let mut cm_samples = [(Bone::Head, 0.0); BONE_COUNT];
        let mut cm_len = 0_usize;
        self.leg_settle_s = (self.leg_settle_s - dt_s).max(0.0);

        for snap in snapshots {
            let idx = snap.bone.index();
            snap_by_bone[idx] = Some(snap);
            let base = snap.calibration.calibrated(snap.raw, 0.0);
            base_rots[idx] = Some(base);
            let fresh = snap.status == ActiveStatus::Ok && snap.rotation_fresh;
            let k_fresh = fresh && snap.kinematics_fresh;
            obs_fresh[idx] = fresh;
            kinematics_fresh[idx] = k_fresh;

            // A reference leg can pivot even though it never receives a yaw correction.
            if global_enabled && fresh {
                let observed_at = snap.observed_at.unwrap_or(at);
                let previous = self.prev_base_world[idx];
                let mut fast = snap.impact;
                if let Some((prev_at, prev)) = previous
                    && let Some(span) = observed_at.checked_since(prev_at)
                    && !span.is_zero()
                {
                    let [x, y, z, w] = (base * prev.inverse()).xyzw();
                    let half_dt = 0.5 * span.as_secs_f32();
                    let twist = (y * w.signum()).atan2(w.abs()) / half_dt;
                    cm_samples[cm_len] = (snap.bone, twist);
                    cm_len += 1;
                    let pivot_rate =
                        if matches!(snap.bone, Bone::LeftLowerLeg | Bone::RightLowerLeg) {
                            SHIN_PIVOT_RATE_RAD_S
                        } else {
                            PIVOT_RATE_RAD_S
                        };
                    fast |= twist.abs() > pivot_rate
                        || x * x + y * y + z * z > (SWING_RATE_RAD_S * half_dt).powi(2);
                }
                if previous.is_none_or(|(prev_at, _)| observed_at > prev_at) {
                    self.prev_base_world[idx] = Some((observed_at, base));
                }
                if fast && LEG_BONES.contains(&snap.bone) {
                    self.leg_settle_s = LEG_SETTLE_S;
                }
            } else {
                self.prev_base_world[idx] = None;
            }

            let is_free = global_enabled
                && snap.enabled
                && !snap.calibration.reliable_reference
                && snap.prior_rate_rad_s > 0.0;
            if is_free {
                self.filter.ensure_slot(idx, false);
                bone_slots[idx] = Some(idx);
            } else if self.filter.is_active(idx) {
                self.filter.clear_slot(idx);
                self.rest[idx].reset();
                self.prev_raw_yaw[idx] = None;
            }
        }

        for (idx, snap) in snap_by_bone.iter().enumerate() {
            if snap.is_none() {
                if self.filter.is_active(idx) {
                    self.filter.clear_slot(idx);
                }
                self.rest[idx].reset();
                self.prev_raw_yaw[idx] = None;
                self.prev_base_world[idx] = None;
            }
        }

        if !global_enabled {
            self.chest_drift = Default::default();
            self.step_joints(dt_s, &snap_by_bone, &base_rots, &kinematics_fresh, false);
            self.populate_joint_outputs(&mut out);
            return out;
        }

        let common_mode_yaw_rate = detect_common_mode_yaw_rate(&cm_samples[..cm_len]);
        let head = Bone::Head.index();
        let head_snap =
            snap_by_bone[head].filter(|s| s.calibration.reliable_reference && obs_fresh[head]);
        let reliable_head = head_snap
            .zip(base_rots[head])
            .map(|(s, q)| (s.observed_at.unwrap_or(at), q));
        let lying = closed_chain::is_torso_lying(&base_rots, &obs_fresh, &snap_by_bone);
        let hold_legs = lying || self.leg_settle_s > 0.0;
        let mut resting_bones = [false; BONE_COUNT];
        let chests = [Bone::UpperChest, Bone::LowerChest];
        let was_resting = chests.map(|bone| self.rest[bone.index()].is_resting());

        // Fixed endpoints can establish rest for diagnostics without a heading state.
        for bone in Bone::ALL {
            let idx = bone.index();
            let Some(snap) = snap_by_bone[idx] else {
                continue;
            };
            let leg = LEG_BONES.contains(&bone);
            let slot = bone_slots[idx];
            if leg && self.leg_settle_s > 0.0 {
                self.rest[idx].reset();
                self.prev_raw_yaw[idx] = None;
                if let Some(slot) = slot {
                    self.filter.set_held(slot, true);
                }
                continue;
            }
            if slot.is_none()
                && !matches!(
                    bone,
                    Bone::LeftFoot
                        | Bone::RightFoot
                        | Bone::LeftLowerLeg
                        | Bone::RightLowerLeg
                        | Bone::Hip
                )
            {
                continue;
            }
            let cur_delta = slot.map_or(0.0, |s| self.filter.delta_rad(s));
            let obs_at = snap.observed_at.unwrap_or(at);
            let d_rest = self.rest[idx].update(
                bone,
                at,
                obs_at,
                snap.raw,
                snap.calibration,
                snap.accel_mps2,
                snap.status,
                snap.rotation_fresh,
                snap.firmware_moving,
                snap.firmware_resting,
                lying,
                snap.prior_rate_rad_s,
                common_mode_yaw_rate,
                reliable_head,
                dt_s as f32,
                cur_delta,
            );
            let is_resting = self.rest[idx].is_resting();
            resting_bones[idx] = is_resting;
            let Some(slot) = slot else { continue };
            if d_rest != 0.0 {
                self.filter.apply_rest_absorption(slot, f64::from(d_rest));
            }
            self.filter
                .set_held(slot, is_resting || !obs_fresh[idx] || (lying && leg));
            if !obs_fresh[idx] {
                self.prev_raw_yaw[idx] = None;
                continue;
            }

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

        if hold_legs {
            for bone in LEG_BONES {
                obs_fresh[bone.index()] = false;
                kinematics_fresh[bone.index()] = false;
            }
        }

        for ((detector, chest), was_resting) in
            self.chest_drift.iter_mut().zip(chests).zip(was_resting)
        {
            let idx = chest.index();
            let Some(slot) = bone_slots[idx] else {
                *detector = Default::default();
                continue;
            };
            if was_resting != resting_bones[idx] {
                detector.lying = Default::default();
            }
            let moving = snap_by_bone[idx].is_some_and(|s| s.firmware_moving);
            let target =
                if lying && resting_bones[idx] && resting_bones[Bone::Hip.index()] && !moving {
                    detector.seated = Default::default();
                    detector
                        .lying
                        .rest_target(at, chest, &snap_by_bone, &base_rots, &self.filter)
                } else {
                    None
                };
            self.filter.update_chest_offset(chest, target, dt_s);
            if !moving {
                if target.is_none() {
                    *detector = Default::default();
                }
                continue;
            }
            // NotRest still vetoes a lock. Only the active posture may contribute a slow correction.
            let delta = if lying {
                detector.seated = Default::default();
                detector.lying.update(
                    at,
                    chest,
                    &snap_by_bone,
                    &base_rots,
                    &obs_fresh,
                    &resting_bones,
                )
            } else {
                detector.lying = Default::default();
                detector.seated.update(
                    at,
                    chest,
                    &snap_by_bone,
                    &base_rots,
                    &obs_fresh,
                    &resting_bones,
                )
            };
            if delta != 0.0 {
                self.filter.apply_rest_absorption(slot, f64::from(delta));
            }
        }

        // Suppress both axis learning and corrections until the legs settle.
        self.step_joints(dt_s, &snap_by_bone, &base_rots, &kinematics_fresh, true);

        let head_pos = head_snap
            .filter(|_| kinematics_fresh[head])
            .and_then(|s| s.position);
        let head_rot = reliable_head.map(|(_, q)| q);
        let endpoint_errors = self.closed_chain.step(
            dt_s,
            head_pos,
            head_rot,
            proportions,
            &base_rots,
            &bone_slots,
            &obs_fresh,
            &resting_bones,
            lying,
            &self.filter,
        );

        // Factor D needs a continuous trajectory, not held rest samples.
        self.accel_procrustes.step(
            dt_s,
            head_pos,
            head_rot,
            proportions,
            &snap_by_bone,
            &base_rots,
            &bone_slots,
            &kinematics_fresh,
            &resting_bones,
            &mut self.filter,
        );

        for bone in Bone::ALL {
            let idx = bone.index();
            if let Some(slot) = bone_slots[idx] {
                out[idx] = HeadingOutput {
                    yaw_rad: self.filter.pose_yaw_rad(bone),
                    sigma_deg: self.filter.sigma_deg(slot),
                    resting: resting_bones[idx],
                    mounting_mismatch_deg: self.joints.bone_mounting_mismatch_deg(bone),
                    ..HeadingOutput::default()
                };
            }
            out[idx].closed_chain_error_m = endpoint_errors[idx];
        }
        self.populate_joint_outputs(&mut out);
        out
    }

    fn step_joints(
        &mut self,
        dt_s: f64,
        snap_by_bone: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        base_rots: &[Option<Orientation>; BONE_COUNT],
        kinematics_fresh: &[bool; BONE_COUNT],
        global_enabled: bool,
    ) {
        for kind in JointKind::ALL {
            let (parent, child) = kind.bones();
            let p_idx = parent.index();
            let c_idx = child.index();
            // When lying flat (shin horizontal), unloaded plantarflexed ankles couple oblique
            // subtalar roll with horizontal world yaw; suppress ankle Phase 2 until shin is upright.
            let ankle_lying = global_enabled
                && matches!(kind, JointKind::LeftAnkle | JointKind::RightAnkle)
                && base_rots[p_idx]
                    .is_some_and(|qp| qp.to_mat3()[1][1].abs() < LEG_HORIZONTAL_MAX_UP_Y);
            let input = if ankle_lying {
                None
            } else {
                match (
                    snap_by_bone[p_idx].filter(|_| kinematics_fresh[p_idx]),
                    snap_by_bone[c_idx].filter(|_| kinematics_fresh[c_idx]),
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
                            parent_slot: self.filter.is_active(p_idx).then_some(p_idx),
                            child_slot: self.filter.is_active(c_idx).then_some(c_idx),
                            dt_s,
                            global_enabled,
                        })
                    }
                    _ => None,
                }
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
            impact: false,
            position: None,
            prior_rate_rad_s: prior_rate_deg_s.to_radians(),
            enabled: true,
            rotation_fresh: true,
            kinematics_fresh: true,
            observed_at: None,
            firmware_moving: false,
            firmware_resting: false,
            joint_axes: JointSensorAxes::default(),
        }
    }

    #[test]
    fn all_bones_absorb_independent_drift_across_order_changes_and_rejoins() {
        let props = SkeletonProportions::DEFAULT;
        let mut est = HeadingEstimator::new();
        let mut snaps = Bone::ALL.map(|bone| snap(bone, Orientation::IDENTITY, 0.2, false));
        let drift = |bone: Bone| {
            let rate = if bone.index().is_multiple_of(2) {
                0.25_f32
            } else {
                -0.25
            };
            rate.to_radians()
        };
        let mut out = [HeadingOutput::default(); BONE_COUNT];
        for tick in 0..=160_u64 {
            let elapsed = tick.saturating_sub(60) as f32 * 0.02;
            snaps.reverse();
            for s in &mut snaps {
                s.raw = RawRotation::from_wire_xyzw(yaw_rotation(drift(s.bone) * elapsed).xyzw());
            }
            out = est.step(ms(tick * 20), &snaps, props, true);
        }
        for bone in Bone::ALL {
            let state = out[bone.index()];
            assert!(state.resting, "{bone:?}");
            assert!(state.sigma_deg.is_some_and(|v| v > 8.0), "{bone:?}");
            assert!(
                (state.yaw_rad + 2.0 * drift(bone)).abs().to_degrees() < 0.02,
                "{bone:?}"
            );
        }

        let missing = snaps[0].bone;
        let away = est.step(ms(3220), &snaps[1..], props, true);
        assert_eq!(away[missing.index()], HeadingOutput::default());
        est.invalidate_bone_drift(Bone::LeftIndexDistal);
        est.invalidate_bone_mounting(Bone::RightFoot, true);
        let back = est.step(ms(3240), &snaps, props, true);
        for bone in Bone::ALL {
            let state = back[bone.index()];
            if [missing, Bone::LeftIndexDistal, Bone::RightFoot].contains(&bone) {
                assert!(!state.resting, "{bone:?}");
                assert!(state.yaw_rad.abs() < 1e-6);
                assert!(state.sigma_deg.unwrap() < out[bone.index()].sigma_deg.unwrap());
            } else {
                assert!(state.resting, "{bone:?}");
                assert!(
                    (state.yaw_rad - out[bone.index()].yaw_rad).abs() < 1e-5,
                    "{bone:?}"
                );
            }
        }
        est.on_full_reset();
        let reset = est.step(ms(3260), &snaps, props, true);
        assert!(
            reset
                .iter()
                .all(|s| !s.resting && s.yaw_rad.abs() < 1e-6 && s.sigma_deg.is_some())
        );
    }

    #[test]
    fn seated_breathing_does_not_hide_one_degree_per_minute_or_create_drift() {
        for rate in [0.0_f32, -1.0] {
            let mut estimator = HeadingEstimator::new();
            let mut head = snap(Bone::Head, Orientation::IDENTITY, 0.0, true);
            head.position = Some(Point::new(0.0, 1.25, 0.0));
            let hip = snap(Bone::Hip, Orientation::IDENTITY, 0.1, false);
            let thigh = Orientation::from_euler_yxz(1.1, 0.0, 0.0);
            let left = snap(Bone::LeftUpperLeg, thigh, 0.1, false);
            let right = snap(Bone::RightUpperLeg, thigh, 0.1, false);
            for tick in 0..=6000 {
                let t = tick as f32 * 0.02;
                let yaw = (t * rate / 60.0).to_radians();
                let (breath, sway) = (t * 1.47).sin_cos();
                let q = Orientation::from_euler_yxz(-0.32 + 0.02 * breath, yaw, 0.015 * sway);
                let mut chest = snap(Bone::UpperChest, q, 0.1, false);
                chest.firmware_moving = true;
                let out = estimator.step(
                    ms(tick * 20),
                    &[head, hip, chest, left, right],
                    SkeletonProportions::DEFAULT,
                    true,
                );
                let error = (yaw + out[Bone::UpperChest.index()].yaw_rad).to_degrees();
                assert!(error.abs() < 0.25, "at {t}s with {rate}°/min: {error}°");
            }
        }
    }

    #[test]
    fn seated_chest_requires_independent_support_and_never_chases_the_head() {
        for case in ["chair", "head", "standing", "gap", "lost head", "drift"] {
            let mut estimator = HeadingEstimator::default();
            let mut peak = 0.0_f32;
            for tick in 0..=1500 {
                let t = tick as f32 * 0.02;
                let drift = (t * 0.25).to_radians();
                let turn = if case == "chair" { drift } else { 0.0 };
                let look = if case == "head" { 0.06 * t.sin() } else { turn };
                let mut head = snap(Bone::Head, yaw_rotation(look).into_space(), 0.0, true);
                head.position = Some(Point::new(0.0, 1.25, 0.0));
                head.rotation_fresh = case != "lost head";
                let hip = snap(Bone::Hip, yaw_rotation(turn).into_space(), 0.1, false);
                let yaw = if case == "head" { 0.0 } else { drift };
                let mut chest = snap(
                    Bone::LowerChest,
                    yaw_rotation(3.1 + yaw).into_space(),
                    0.1,
                    false,
                );
                chest.firmware_moving = true;
                let thigh = if case == "standing" { 0.0 } else { 1.1 };
                let leg = yaw_rotation(turn) * Orientation::from_euler_yxz(thigh, 0.0, 0.0);
                if case == "gap" && tick % 250 == 0 {
                    estimator.on_continuity_gap(Bone::Head);
                }
                let snapshots = [
                    head,
                    hip,
                    chest,
                    snap(Bone::LeftUpperLeg, leg, 0.1, false),
                    snap(Bone::RightUpperLeg, leg, 0.1, false),
                ];
                let out = estimator.step(
                    ms(tick * 20),
                    &snapshots,
                    SkeletonProportions::DEFAULT,
                    true,
                );
                let chest = out[Bone::LowerChest.index()];
                assert!(!chest.resting);
                peak = peak.max(chest.yaw_rad.abs().to_degrees());
            }
            if case == "drift" {
                assert!(peak > 4.5, "missed drift across angle wrap: {peak}");
            } else {
                assert!(peak < 0.1, "{case}: false correction {peak}");
            }
        }
    }

    #[test]
    fn lying_chest_tracks_drift_across_yaw_wrap_without_flattening_breaths() {
        for (bone, side, rate, period) in [
            (Bone::UpperChest, false, 0.0_f32, 5.7),
            (Bone::UpperChest, false, 0.20, 4.4),
            (Bone::LowerChest, true, -0.12, 3.3),
        ] {
            let mut estimator = HeadingEstimator::new();
            let tilt = |a: f32| {
                if side {
                    Orientation::from_euler_yxz(0.0, 0.0, (89.0 + a).to_radians())
                } else {
                    Orientation::from_euler_yxz((76.0 + a).to_radians(), 0.0, 0.0)
                }
            };
            let start: f32 = if side { -84.0 } else { 177.0 };
            let hips = yaw_rotation((start - 8.0).to_radians()) * tilt(0.0);
            let mut head = snap(Bone::Head, hips, 0.0, true);
            head.position = Some(Point::new(0.0, 0.72, -0.2));
            let mut hip = snap(Bone::Hip, hips, 0.15, false);
            if side {
                hip.status = ActiveStatus::Sleeping;
                hip.rotation_fresh = false;
                hip.kinematics_fresh = false;
            }
            let mut worst = 0.0_f32;
            for tick in 0..=6000 {
                let t = tick as f32 * 0.02;
                let (breath, sway) = (std::f32::consts::TAU * t / period + 1.1).sin_cos();
                let drift = rate * t.min(100.0);
                if !side {
                    let pelvis = yaw_rotation((-0.1 * t).to_radians()) * hips;
                    hip.raw = RawRotation::from_wire_xyzw(pelvis.xyzw());
                }
                let q =
                    yaw_rotation((start + drift + 1.5 * breath).to_radians()) * tilt(3.0 * sway);
                let mut chest = snap(bone, q, 0.15, false);
                chest.firmware_moving = true;
                let state = estimator.step(
                    ms(tick * 20),
                    &[head, hip, chest],
                    SkeletonProportions::DEFAULT,
                    true,
                )[bone.index()];
                assert!(!state.resting);
                if t > 30.0 {
                    worst = worst.max((drift + state.yaw_rad.to_degrees()).abs());
                }
            }
            let limit = if rate == 0.0 { 0.65 } else { 2.0 };
            assert!(worst < limit, "{bone:?} {rate}°/s: peak error {worst}°");
        }
    }

    #[test]
    fn lying_chest_rejects_shared_turns_active_twists_and_missing_references() {
        for case in ["turn", "twist", "no head", "lost hip", "gaps", "impacts"] {
            let mut estimator = HeadingEstimator::new();
            let mut peak = 0.0_f32;
            let flat = Orientation::from_euler_yxz(1.35, 0.0, 0.0);
            for tick in 0..=1800 {
                let t = tick as f32 * 0.02;
                let yaw = if case == "twist" {
                    4.0 * t.min(6.0)
                } else {
                    0.20 * t
                };
                let common = if case == "turn" { yaw } else { 0.0 };
                let body = yaw_rotation(common.to_radians()) * flat;
                let mut head = snap(Bone::Head, body, 0.0, true);
                head.position = Some(Point::new(0.0, 0.72, -0.2));
                head.rotation_fresh = case != "no head";
                let mut hip = snap(Bone::Hip, body, 0.15, false);
                hip.rotation_fresh = case != "lost hip";
                let mut chest = snap(
                    Bone::UpperChest,
                    yaw_rotation(yaw.to_radians()) * flat,
                    0.15,
                    false,
                );
                chest.firmware_moving = true;
                chest.impact = case == "impacts" && tick % 100 == 0;
                if case == "gaps" && tick % 100 == 0 {
                    estimator.on_continuity_gap(Bone::Head);
                }
                let out = estimator.step(
                    ms(tick * 20),
                    &[head, hip, chest],
                    SkeletonProportions::DEFAULT,
                    true,
                );
                peak = peak.max(out[Bone::UpperChest.index()].yaw_rad.abs().to_degrees());
            }
            assert!(peak < 0.2, "{case}: spurious correction {peak}°");
        }
    }

    fn flat_torso(bone: Bone, hip_deg: f32, chest_deg: f32) -> [HeadingTrackerSnapshot; 3] {
        let flat = |yaw: f32| {
            Orientation::from_euler_yxz(std::f32::consts::FRAC_PI_2, yaw.to_radians(), 0.0)
        };
        let mut head = snap(Bone::Head, flat(74.0), 0.0, true);
        head.position = Some(Point::new(0.0, 0.72, -0.2));
        [
            head,
            snap(Bone::Hip, flat(hip_deg), 0.15, false),
            snap(bone, flat(chest_deg), 0.15, false),
        ]
    }

    #[test]
    fn lying_chest_slowly_reduces_wrapped_error_and_releases_on_rising() {
        for (bone, sign, period) in [(Bone::UpperChest, 1.0, 1), (Bone::LowerChest, -1.0, 50)] {
            let mut estimator = HeadingEstimator::new();
            let mut samples = flat_torso(bone, 173.0 * sign, -173.0 * sign);
            let mut previous = 0.0;
            for tick in 0..=2050 {
                if tick == 2001 {
                    for s in &mut samples[1..] {
                        s.raw = RawRotation::from_wire_xyzw(Orientation::IDENTITY.xyzw());
                    }
                }
                for s in &mut samples[1..] {
                    s.observed_at = Some(ms((tick - tick % period) * 20));
                    s.kinematics_fresh = period == 1;
                    s.firmware_resting = true;
                }
                let out =
                    estimator.step(ms(tick * 20), &samples, SkeletonProportions::DEFAULT, true);
                let correction = -sign * out[bone.index()].yaw_rad.to_degrees();
                assert!(out[Bone::Hip.index()].yaw_rad.abs() < 1e-5);
                if tick <= 2000 && tick % period != 0 {
                    assert_eq!(correction, previous);
                }
                match tick {
                    150 | 2050 => assert!(correction.abs() < 0.01),
                    500 => assert!((0.3..1.6).contains(&correction)),
                    2000 => assert!((4.0..5.1).contains(&correction)),
                    _ => {}
                }
                previous = correction;
            }
        }
    }

    #[test]
    fn lying_chest_preserves_twists_side_flexion_and_moving_references() {
        let bone = Bone::UpperChest;
        for case in [
            "natural",
            "twist",
            "side",
            "moving head",
            "stale hip",
            "moving hip",
            "disabled",
        ] {
            let mut estimator = HeadingEstimator::new();
            let angle = match case {
                "natural" => 4.0,
                "twist" => 40.0,
                _ => 14.0,
            };
            let mut samples = flat_torso(bone, 0.0, angle);
            if case == "side" {
                for s in &mut samples[1..] {
                    let yaw = if s.bone == bone {
                        angle.to_radians()
                    } else {
                        0.0
                    };
                    let q = Orientation::from_euler_yxz(0.0, yaw, std::f32::consts::FRAC_PI_2);
                    s.raw = RawRotation::from_wire_xyzw(q.xyzw());
                }
            }
            samples[1].rotation_fresh = case != "stale hip";
            samples[1].firmware_moving = case == "moving hip";
            for tick in 0..=750 {
                if case == "moving head" {
                    samples[0].position = Some(Point::new(tick as f32 * 0.001, 0.72, -0.2));
                }
                let out = estimator.step(
                    ms(tick * 20),
                    &samples,
                    SkeletonProportions::DEFAULT,
                    case != "disabled",
                );
                assert!(out[bone.index()].yaw_rad.abs() < 1e-5, "{case}");
            }
        }
    }

    #[test]
    fn lying_chest_releases_for_a_turn_and_clears_on_reference_reset() {
        let bone = Bone::LowerChest;
        let mut estimator = HeadingEstimator::new();
        for tick in 0..=1000 {
            let samples = flat_torso(bone, 0.0, 14.0);
            let out = estimator.step(ms(tick * 20), &samples, SkeletonProportions::DEFAULT, true);
            if tick == 1000 {
                assert!(out[bone.index()].yaw_rad.to_degrees() < -2.0);
            }
        }
        let mut reset = estimator.clone();
        reset.invalidate_bone_drift(Bone::Hip);
        let out = reset.step(
            ms(20020),
            &flat_torso(bone, 0.0, 14.0),
            SkeletonProportions::DEFAULT,
            true,
        );
        assert!(out[bone.index()].yaw_rad.abs() < 1e-5);

        for tick in 1001..=1100 {
            let yaw = (tick - 1000) as f32 * 0.4;
            let mut samples = flat_torso(bone, yaw, yaw + 14.0);
            samples[0].raw = samples[1].raw;
            for s in &mut samples[1..] {
                s.firmware_moving = true;
            }
            let out = estimator.step(ms(tick * 20), &samples, SkeletonProportions::DEFAULT, true);
            if tick > 1050 {
                assert!(out[bone.index()].yaw_rad.abs() < 1e-5);
            }
        }
    }

    #[test]
    fn lying_chest_does_not_reapply_opposing_rest_drift() {
        let bone = Bone::UpperChest;
        let mut estimator = HeadingEstimator::new();
        for tick in 0..=3000 {
            let drift = ((tick as f32 * 0.02 - 2.0) * 0.2).clamp(0.0, 7.0);
            let mut samples = flat_torso(bone, -drift, drift);
            samples[0].position = (tick >= 2100).then_some(Point::new(0.0, 0.72, -0.2));
            let out = estimator.step(ms(tick * 20), &samples, SkeletonProportions::DEFAULT, true);
            if tick == 3000 {
                assert!((out[bone.index()].yaw_rad.to_degrees() + drift).abs() < 0.1);
                assert!((out[Bone::Hip.index()].yaw_rad.to_degrees() - drift).abs() < 0.1);
            }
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
            let out = est.step(t, &snaps, props, true);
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
            let out = est.step(t, &snaps, props, true);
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
            est.step(ms(tick * 20), &snaps, props, true);
        }
        let before = est.step(
            ms(75 * 20),
            &[
                snap(Bone::Head, q0, 0.0, true),
                snap(Bone::Hip, q0, 0.2, false),
                snap(Bone::LeftUpperLeg, q0, 0.2, false),
            ],
            props,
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
            let out = est.step(ms(tick * 20), &snaps, props, true);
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
            let out = est.step(t, &snaps, props, true);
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
    fn drift_free_pivots_preserve_leg_and_foot_yaw_with_calibrated_axes() {
        type Q = Rotation<WorldSpace, WorldSpace>;
        let pitch = |a| Q::from_euler_yxz(a, 0.0, 0.0);
        let roll = |a| Q::from_euler_yxz(0.0, 0.0, a);
        let bones = [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot];
        for speed in [3.0, 8.0] {
            let mut est = HeadingEstimator::new();
            let mut peak = [0.0_f32; 3];
            for tick in 0..=1_250 {
                let t = tick as f32 * 0.02;
                let [thigh, shin, foot] = if tick <= 250 {
                    // Verify persisted axes with clean flexion before introducing pivots.
                    [
                        pitch(0.3 * (2.0 * t).sin()),
                        pitch(-0.5 * (3.0 * t).sin()),
                        pitch(0.4 * (4.0 * t).sin()) * roll(0.25 * (3.0 * t).sin()),
                    ]
                } else {
                    let (x, y) = ((t - 5.0) * speed).sin_cos();
                    let thigh = yaw_rotation(-0.45 + 0.38 * x) * pitch(0.35 + 0.3 * y);
                    let shin = thigh * pitch(-0.55 - 0.45 * y) * roll(0.13 * y);
                    let foot = shin * pitch(0.4 * y) * yaw_rotation(0.23 * x) * roll(0.25 * x);
                    [thigh, shin, foot]
                };
                let mut snaps = [
                    snap(bones[0], thigh.into_space(), 0.2, false),
                    snap(bones[1], shin.into_space(), 0.2, false),
                    snap(bones[2], foot.into_space(), 0.2, false),
                    snap(Bone::RightUpperLeg, Orientation::IDENTITY, 0.2, false),
                    snap(Bone::RightLowerLeg, Orientation::IDENTITY, 0.2, false),
                ];
                snaps[0].joint_axes.distal = Some(Vector::<SensorSpace>::X.0);
                snaps[1].joint_axes.proximal = Some(Vector::<SensorSpace>::Y.0);
                snaps[1].joint_axes.distal = Some(Vector::<SensorSpace>::X.0);
                snaps[2].joint_axes.proximal = Some(Vector::<SensorSpace>::Z.0);
                let out = est.step(ms(tick * 20), &snaps, SkeletonProportions::DEFAULT, true);
                for (i, bone) in bones.into_iter().enumerate() {
                    peak[i] = peak[i].max(out[bone.index()].yaw_rad.to_degrees().abs());
                }
            }
            assert!(peak.iter().all(|v| *v < 1.5), "{speed}: {peak:?} deg");
        }
    }

    #[test]
    fn turnout_and_compound_ankle_flexion_do_not_induce_yaw() {
        let mut est = HeadingEstimator::new();
        for tick in 0..=1_500 {
            let wave = (tick as f32 * 0.18).sin();
            let q = |x: f32, y: f32, z: f32| {
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                    x.to_radians(),
                    y.to_radians(),
                    z.to_radians(),
                )
                .into_space()
            };
            let snaps = [
                snap(Bone::LeftLowerLeg, q(-85.0, 0.0, 0.0), 0.0, true),
                snap(Bone::LeftFoot, q(0.0, 0.0, -47.5 + 2.5 * wave), 0.2, false),
                snap(Bone::LeftUpperLeg, q(5.0 * wave, -25.0, 0.0), 0.2, false),
                snap(Bone::RightUpperLeg, q(0.0, 25.0, 0.0), 0.2, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, SkeletonProportions::DEFAULT, true);
            for bone in [Bone::LeftFoot, Bone::LeftUpperLeg, Bone::RightUpperLeg] {
                let yaw = out[bone.index()].yaw_rad.to_degrees();
                assert!(yaw.abs() < 0.1, "{bone:?}: {yaw} deg at {tick}");
            }
        }
    }

    #[test]
    fn horizontal_leg_tremor_does_not_accumulate_yaw_or_hide_drift() {
        let legs = [
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ];
        let flat = Orientation::from_euler_yxz(std::f32::consts::FRAC_PI_2, 0.0, 0.0);
        for hip in [flat, Orientation::IDENTITY] {
            let mut est = HeadingEstimator::new();
            for tick in 0..=2500_u64 {
                let elapsed = tick.saturating_sub(100);
                let phase = elapsed % 100;
                // A quick outward twitch and a slower return, both below the motion veto.
                let twitch = if elapsed >= 1600 {
                    0.0
                } else if phase <= 12 {
                    0.64 * phase as f32 / 12.0
                } else {
                    0.64 * 60_u64.saturating_sub(phase) as f32 / 48.0
                };
                let drift = 0.12 * elapsed.saturating_sub(1600) as f32 * 0.02;
                let mut snaps = [snap(Bone::Hip, hip, 0.0, true); 5];
                for (i, bone) in legs.into_iter().enumerate() {
                    let yaw = if i < 2 { 9.0 + twitch } else { -4.0 - twitch };
                    let measured = if i == 3 { yaw + drift } else { yaw };
                    let rot = yaw_rotation(measured.to_radians()) * flat;
                    snaps[i + 1] = snap(bone, rot, 0.2, false);
                }
                let out = est.step(ms(tick * 20), &snaps, SkeletonProportions::DEFAULT, true);
                if tick >= 100 {
                    for bone in legs {
                        let state = out[bone.index()];
                        assert!(state.resting, "{bone:?} at {tick}");
                        let bias = if bone == Bone::RightLowerLeg {
                            drift
                        } else {
                            0.0
                        };
                        let error = state.yaw_rad.to_degrees() + bias;
                        assert!(error.abs() < 0.55, "{bone:?} at {tick}: {error} deg");
                    }
                }
            }
        }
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
            let out = est.step(ms(tick * 20), &snaps, props, true);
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
    fn sparse_reference_pivot_holds_the_other_leg_then_allows_absolute_recovery() {
        let mut est = HeadingEstimator::new();
        let mut last = 0.0;
        for tick in 0..=1000 {
            let t = tick as f32 * 0.02;
            let sample = tick / 10;
            let mut pivot = snap(
                Bone::RightFoot,
                yaw_rotation((sample.min(25) as f32 * 20.0).to_radians()).into_space(),
                0.0,
                false,
            );
            pivot.enabled = false;
            pivot.kinematics_fresh = false;
            pivot.observed_at = Some(ms(sample * 200));
            let mut thigh = snap(Bone::LeftUpperLeg, Rotation::IDENTITY, 0.0, true);
            let drift = (t - 1.0).clamp(0.0, 4.0) * 2.0_f32.to_radians();
            let flex = -0.8 * (2.5 * t).sin();
            let mut shin = snap(
                Bone::LeftLowerLeg,
                (yaw_rotation(drift)
                    * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(flex, 0.0, 0.0))
                .into_space(),
                0.2,
                false,
            );
            thigh.joint_axes.distal = Some(Vector::<SensorSpace>::X.0);
            shin.joint_axes.proximal = Some(Vector::<SensorSpace>::Y.0);
            let out = est.step(
                ms(tick * 20),
                &[thigh, shin, pivot],
                SkeletonProportions::DEFAULT,
                true,
            );
            let yaw = out[Bone::LeftLowerLeg.index()].yaw_rad;
            if tick < 300 {
                assert!(
                    yaw.to_degrees().abs() < 0.05,
                    "unexpected correction during pivot: {yaw}"
                );
            }
            last = (yaw + drift).to_degrees().abs();
        }
        assert!(last < 1.0, "shin error after settling: {last} deg");
    }

    #[test]
    fn knee_2dof_recovers_injected_heading_error_without_screw_home_bias() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;

        // Phase 1 (0..4 s): verify the nominal hinge with clean post-reset flexion.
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
            let out = est.step(ms(k * 20), &snaps, props, true);
            let est_rel =
                out[Bone::LeftLowerLeg.index()].yaw_rad - out[Bone::LeftUpperLeg.index()].yaw_rad;
            last_rel_err_deg = (est_rel + injected_err_rad).abs().to_degrees();
            for bone in [Bone::LeftUpperLeg, Bone::LeftLowerLeg] {
                assert!(out[bone.index()].yaw_rad.to_degrees().abs() <= 5.001);
            }
        }
        assert!(
            last_rel_err_deg < 2.5,
            "expected 2-DoF knee recovery < 2.5 deg, got {last_rel_err_deg} deg"
        );
    }

    #[test]
    fn squat_reports_foot_mismatch_without_steering_the_thigh() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let slide = yaw_rotation(10.0_f32.to_radians());

        // Warm up feet into Resting for 1.2 s while standing still.
        let q_id: Orientation = Rotation::IDENTITY;
        let p_head_0 = Point::new(0.0, 1.5, 0.0);
        for k in 0..=60 {
            let mut hmd = snap(Bone::Head, q_id, 0.0, true);
            hmd.position = Some(p_head_0);
            let snaps = [
                hmd,
                snap(Bone::Hip, q_id, 0.2, false),
                snap(Bone::LeftUpperLeg, q_id, 0.2, false),
                snap(Bone::LeftLowerLeg, q_id, 0.2, false),
                snap(Bone::LeftFoot, q_id, 0.0, false),
            ];
            est.step(ms(k * 20), &snaps, props, true);
        }

        // Sliding without rotating the foot mimics a heading offset.
        let mut peak_error_m = 0.0_f32;
        for k in 61..=1_400 {
            let t_s = (k - 60) as f32 * 0.02;
            let pitch = 0.55 * (1.0 - (1.8 * t_s).cos()) * 0.5;
            let q_thigh_true: Orientation =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(pitch, 0.0, 0.0).into_space();
            let leg_vec_true = slide
                .rotate_vector(q_thigh_true.rotate_vector(props.tail_offset(Bone::LeftUpperLeg)));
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
                snap(Bone::LeftUpperLeg, q_thigh_true, 0.2, false),
                snap(Bone::LeftLowerLeg, q_id, 0.2, false),
                snap(Bone::LeftFoot, q_id, 0.0, false),
            ];
            let out = est.step(ms(k * 20), &snaps, props, true);
            peak_error_m = peak_error_m.max(
                out[Bone::LeftFoot.index()]
                    .closed_chain_error_m
                    .unwrap_or_default(),
            );
            assert!(out[Bone::LeftUpperLeg.index()].yaw_rad.abs().to_degrees() < 0.1);
        }
        assert!(peak_error_m > 0.02, "foot mismatch {peak_error_m} m");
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
            est.step(ms(k * 20), &snaps, props, true);
        }
        let start = std::time::Instant::now();
        let iters = 1000_u64;
        for k in 20..(20 + iters) {
            est.step(ms(k * 20), &snaps, props, true);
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

    #[test]
    fn side_lying_crossing_60_deg_roll_does_not_falsely_exit_resting() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        // Start just inside has_yaw (59.5 deg roll) with 90 deg world yaw.
        let q_before: Orientation = (yaw_rotation(90.0_f32.to_radians())
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, 59.5_f32.to_radians()))
        .into_space();
        assert!(has_yaw(q_before));

        for tick in 0..=75 {
            let snaps = [snap(Bone::LeftUpperLeg, q_before, 0.2, false)];
            let out = est.step(ms(tick * 20), &snaps, props, true);
            if tick == 75 {
                assert!(out[Bone::LeftUpperLeg.index()].resting);
            }
        }

        // Cross the 60 deg `has_yaw` pole by only 1.0 deg (well within 2.0 deg tilt exit).
        let q_after: Orientation = (yaw_rotation(90.0_f32.to_radians())
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, 60.5_f32.to_radians()))
        .into_space();
        assert!(!has_yaw(q_after));

        for tick in 76..=100 {
            let snaps = [snap(Bone::LeftUpperLeg, q_after, 0.2, false)];
            let out = est.step(ms(tick * 20), &snaps, props, true);
            assert!(
                out[Bone::LeftUpperLeg.index()].resting,
                "crossing 60 deg side-lying roll boundary by 1 deg must not falsely exit Resting (tick={tick})"
            );
        }
    }

    #[test]
    fn extreme_joint_angles_do_not_steer_a_free_thigh_or_shins() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q_supine: Orientation =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(90.0_f32.to_radians(), 0.0, 0.0)
                .into_space();
        let q_shin_varus: Orientation = (q_supine.into_space::<WorldSpace, WorldSpace>()
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, 50.0_f32.to_radians()))
        .into_space();

        // 1. Free resting thigh + fixed-reference (prior=0) shin with 50 deg measured varus.
        for tick in 0..=250 {
            let snaps = [
                snap(Bone::LeftUpperLeg, q_supine, 0.2, false),
                snap(Bone::LeftLowerLeg, q_shin_varus, 0.0, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, props, true);
            assert!(out[Bone::LeftUpperLeg.index()].yaw_rad.abs() < 1e-4);
            if tick >= 75 {
                assert!(out[Bone::LeftUpperLeg.index()].resting);
            }
        }

        // 2. Side-lying curled fetal pose: Hip Rz(90°), moving thigh with 150° local hip flexion
        //    (valid under downstream 165° hip hinge) must not trigger Hard-ROM yaw drift.
        est.reset_all();
        let q_hip_side: Orientation =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, 90.0_f32.to_radians())
                .into_space();
        for tick in 0..=250 {
            let flex_deg = 148.0 + 4.0 * ((tick as f32) * 0.1).sin();
            let q_thigh_curl: Orientation = (q_hip_side.into_space::<WorldSpace, WorldSpace>()
                * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                    flex_deg.to_radians(),
                    0.0,
                    0.0,
                ))
            .into_space();
            let snaps = [
                snap(Bone::Hip, q_hip_side, 0.2, false),
                snap(Bone::LeftUpperLeg, q_thigh_curl, 0.2, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, props, true);
            assert!(
                out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees().abs() < 0.05,
                "150 deg side-lying hip flexion must not trigger Hard-ROM yaw drift, got {} deg",
                out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees()
            );
        }

        // Lying with knees raised and shins turned toward each other.
        est.reset_all();
        for tick in 0..=200 {
            let jitter = 3.0 * ((tick as f32) * 0.2).sin();
            let q_left_shin: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                jitter.to_radians(),
                (-17.5_f32).to_radians(),
                0.0,
            )
            .into_space();
            let q_right_shin: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                (-jitter).to_radians(),
                17.5_f32.to_radians(),
                0.0,
            )
            .into_space();
            let snaps = [
                snap(Bone::Hip, q_supine, 0.2, false),
                snap(Bone::LeftLowerLeg, q_left_shin, 0.2, false),
                snap(Bone::RightLowerLeg, q_right_shin, 0.2, false),
            ];
            let out = est.step(ms(tick * 20), &snaps, props, true);
            assert!(
                out[Bone::LeftLowerLeg.index()].yaw_rad.to_degrees().abs() < 0.05
                    && out[Bone::RightLowerLeg.index()].yaw_rad.to_degrees().abs() < 0.05,
                "lying down must preserve shin turnout"
            );
        }
    }

    #[test]
    fn closed_chain_suppressed_when_torso_is_lying_horizontal() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q_supine: Orientation =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(90.0_f32.to_radians(), 0.0, 0.0)
                .into_space();
        let injected_err = 12.0_f32.to_radians();
        let p_head_0 = Point::new(0.0, 0.45, 0.0);

        // Warm up feet/shins into Resting while lying supine.
        for k in 0..=60 {
            let mut hmd = snap(Bone::Head, q_supine, 0.0, true);
            hmd.position = Some(p_head_0);
            let snaps = [
                hmd,
                snap(Bone::Hip, q_supine, 0.2, false),
                snap(
                    Bone::LeftUpperLeg,
                    (yaw_rotation(injected_err) * q_supine.into_space::<WorldSpace, WorldSpace>())
                        .into_space(),
                    0.2,
                    false,
                ),
                snap(Bone::LeftLowerLeg, q_supine, 0.2, false),
                snap(Bone::LeftFoot, q_supine, 0.2, false),
            ];
            est.step(ms(k * 20), &snaps, props, true);
        }

        // Shift HMD horizontally by 25 cm while thigh moves on bed (staying within knee ROM
        // so only Factor E is tested); Factor E must stay silent while torso is horizontal.
        for k in 61..=300 {
            let t_s = (k - 60) as f32 * 0.02;
            let shift = 0.25 * (1.2 * t_s).sin();
            let q_thigh_move: Orientation = (yaw_rotation(injected_err + 0.20 * (1.2 * t_s).sin())
                * q_supine.into_space::<WorldSpace, WorldSpace>())
            .into_space();
            let mut hmd = snap(Bone::Head, q_supine, 0.0, true);
            hmd.position = Some(Point::new(
                p_head_0.0[0] + shift,
                p_head_0.0[1],
                p_head_0.0[2],
            ));
            let snaps = [
                hmd,
                snap(Bone::Hip, q_supine, 0.2, false),
                snap(Bone::LeftUpperLeg, q_thigh_move, 0.2, false),
                snap(Bone::LeftLowerLeg, q_supine, 0.2, false),
                snap(Bone::LeftFoot, q_supine, 0.2, false),
            ];
            let out = est.step(ms(k * 20), &snaps, props, true);
            assert!(
                out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees().abs() < 0.05,
                "Factor E must not update while torso is lying horizontal, got {} deg",
                out[Bone::LeftUpperLeg.index()].yaw_rad.to_degrees()
            );
        }
    }

    #[test]
    fn sleeping_torso_suppresses_foot_diagnostics_until_upright_wake() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let mut tick = 0;
        let mut reports = |hip, chest| {
            let mut emitted = false;
            for frame in 0..=140 {
                let pitch = (40 - (frame - 100_i32).abs()).max(0) as f32 * 0.016;
                let thigh = Orientation::from_euler_yxz(pitch, 0.0, 0.0);
                let leg = thigh.rotate_vector(props.tail_offset(Bone::LeftUpperLeg));
                let mut head = snap(Bone::Head, Orientation::IDENTITY, 0.0, true);
                head.position = Some(Point::new(0.0, 1.5, -leg.0[2]));
                let snaps = [
                    head,
                    hip,
                    chest,
                    snap(Bone::LeftUpperLeg, thigh, 0.2, false),
                    snap(Bone::LeftLowerLeg, Orientation::IDENTITY, 0.2, false),
                    snap(Bone::LeftFoot, Orientation::IDENTITY, 0.0, false),
                ];
                let out = est.step(ms(tick * 20), &snaps, props, true);
                tick += 1;
                emitted |= out[Bone::LeftFoot.index()].closed_chain_error_m.is_some();
            }
            emitted
        };

        let horizontal = Orientation::from_euler_yxz(90.0_f32.to_radians(), 0.0, 0.0);
        let mut hip = snap(Bone::Hip, horizontal, 0.2, false);
        let mut chest = snap(Bone::UpperChest, horizontal, 0.2, false);
        for tracker in [&mut hip, &mut chest] {
            tracker.status = ActiveStatus::Sleeping;
            tracker.rotation_fresh = false;
            tracker.kinematics_fresh = false;
        }
        assert!(!reports(hip, chest));

        chest = snap(Bone::UpperChest, Orientation::IDENTITY, 0.2, false);
        assert!(reports(hip, chest));
        chest.status = ActiveStatus::Sleeping;
        chest.rotation_fresh = false;
        chest.kinematics_fresh = false;
        assert!(reports(hip, chest));

        hip = snap(Bone::Hip, horizontal, 0.2, false);
        assert!(!reports(hip, chest));
        chest = snap(Bone::UpperChest, Orientation::IDENTITY, 0.2, false);
        assert!(reports(hip, chest));

        chest = snap(Bone::UpperChest, horizontal, 0.2, false);
        chest.status = ActiveStatus::TimedOut;
        chest.rotation_fresh = false;
        chest.kinematics_fresh = false;
        hip.rotation_fresh = false;
        hip.kinematics_fresh = false;
        assert!(reports(hip, chest));
        hip.status = ActiveStatus::TimedOut;
        assert!(reports(hip, chest));
    }

    #[test]
    fn stale_and_sleeping_moving_tracker_does_not_inflate_variance_or_lock() {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;
        let q0: Orientation = Rotation::IDENTITY;

        // First fresh sample allocates the slot in Moving state.
        let out0 = est.step(
            ms(0),
            &[snap(Bone::LeftUpperLeg, q0, 0.4, false)],
            props,
            true,
        );
        let sigma0 = out0[Bone::LeftUpperLeg.index()].sigma_deg.unwrap();

        // Hold stale (`rotation_fresh = false`) for 60 seconds: must not lock or inflate sigma.
        let mut stale = snap(Bone::LeftUpperLeg, q0, 0.4, false);
        stale.rotation_fresh = false;
        let mut last_out = out0;
        for tick in 1..=3_000 {
            last_out = est.step(ms(tick * 20), &[stale], props, true);
            assert!(!last_out[Bone::LeftUpperLeg.index()].resting);
        }
        let sigma_stale = last_out[Bone::LeftUpperLeg.index()].sigma_deg.unwrap();
        assert!(
            (sigma_stale - sigma0).abs() < 1e-3,
            "stale tracker must not inflate Moving sigma: {sigma0} -> {sigma_stale}"
        );

        // Sleeping while Moving also must not inflate sigma.
        let mut sleeping = snap(Bone::LeftUpperLeg, q0, 0.4, false);
        sleeping.status = ActiveStatus::Sleeping;
        for tick in 3_001..=4_500 {
            last_out = est.step(ms(tick * 20), &[sleeping], props, true);
        }
        let sigma_sleep = last_out[Bone::LeftUpperLeg.index()].sigma_deg.unwrap();
        assert!(
            (sigma_sleep - sigma0).abs() < 1e-3,
            "sleeping Moving tracker must not inflate sigma: {sigma0} -> {sigma_sleep}"
        );
    }

    #[test]
    fn stationary_and_micro_moving_forward_bent_forearms_never_drift_yaw_while_active_flexion_recovers()
     {
        let mut est = HeadingEstimator::new();
        let props = SkeletonProportions::DEFAULT;

        // 1. Reproduce Screenshot 2: 9-axis UpperArms (`prior_rate = 0`, `enabled = false`, hanging
        //    at IDENTITY) + 6-axis LowerArms flexed 65 deg forward (`R_x(+65°)`) kept in `Moving`
        //    state (`firmware_moving = true`) with subtle wrist pronation & micro-tremor for 90 s.
        //    Forearm yaw corrections MUST remain ~0 deg instead of drifting to -25 deg / +32 deg!
        for tick in 0..=4_500 {
            let t_s = tick as f32 * 0.02;
            let micro_pitch = (65.0 + 1.2 * (t_s * 1.7).sin()).to_radians();
            let micro_pron = (18.0 * (t_s * 0.9).sin()).to_radians();
            let q_left_lower: Orientation =
                (Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(micro_pitch, 0.0, 0.0)
                    * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, micro_pron, 0.0))
                .into_space();
            let q_right_lower: Orientation =
                (Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(micro_pitch, 0.0, 0.0)
                    * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, -micro_pron, 0.0))
                .into_space();

            let mut lu = snap(Bone::LeftUpperArm, Rotation::IDENTITY, 0.0, false);
            lu.enabled = false;
            lu.firmware_moving = true;
            lu.observed_at = Some(ms(tick * 20));
            let mut ru = snap(Bone::RightUpperArm, Rotation::IDENTITY, 0.0, false);
            ru.enabled = false;
            ru.firmware_moving = true;
            ru.observed_at = Some(ms(tick * 20));
            let mut ll = snap(Bone::LeftLowerArm, q_left_lower, 0.20, false);
            ll.firmware_moving = true;
            ll.observed_at = Some(ms(tick * 20));
            let mut rl = snap(Bone::RightLowerArm, q_right_lower, 0.20, false);
            rl.firmware_moving = true;
            rl.observed_at = Some(ms(tick * 20));

            let out = est.step(ms(tick * 20), &[lu, ru, ll, rl], props, true);
            let l_deg = out[Bone::LeftLowerArm.index()].yaw_rad.to_degrees().abs();
            let r_deg = out[Bone::RightLowerArm.index()].yaw_rad.to_degrees().abs();
            assert!(
                l_deg < 0.25 && r_deg < 0.25,
                "mostly-stationary forward-bent forearms drifted at t={t_s:.1}s: L={l_deg:.2} deg, R={r_deg:.2} deg"
            );
        }

        // 2. Palms-to-thighs I-pose Full Reset (`j1 = +X` forward flexion + `+Y` pronation):
        //    active 2-DoF elbow movement calibrates the forward hinge axis and recovers 12 deg drift.
        let mut est2 = HeadingEstimator::new();
        let drift = (-12.0_f32).to_radians();
        let mut final_err_deg = 99.0_f32;
        for tick in 0..=1_200 {
            let t_s = tick as f32 * 0.02;
            let q_uarm: Orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                0.25 * (1.1 * t_s).sin(),
                0.20 * (0.7 * t_s).cos(),
                0.0,
            )
            .into_space();
            let flex = (48.0 * (1.0 - (2.3 * t_s).cos())).to_radians();
            let pron = (35.0 * (1.6 * t_s).sin()).to_radians();
            let q_farm_true: Orientation = (q_uarm.into_space::<WorldSpace, WorldSpace>()
                * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(flex, 0.0, 0.0)
                * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, pron, 0.0))
            .into_space();
            let q_farm = if tick < 220 {
                q_farm_true
            } else {
                (yaw_rotation(drift) * q_farm_true.into_space::<WorldSpace, WorldSpace>())
                    .into_space()
            };
            let mut u_snap = snap(Bone::LeftUpperArm, q_uarm, 0.0, false);
            u_snap.enabled = false;
            u_snap.firmware_moving = true;
            u_snap.observed_at = Some(ms(tick * 20));
            let mut f_snap = snap(Bone::LeftLowerArm, q_farm, 0.20, false);
            f_snap.firmware_moving = true;
            f_snap.observed_at = Some(ms(tick * 20));

            let out = est2.step(ms(tick * 20), &[u_snap, f_snap], props, true);
            final_err_deg = (out[Bone::LeftLowerArm.index()].yaw_rad + drift)
                .to_degrees()
                .abs();
        }
        assert!(
            final_err_deg < 3.5,
            "forward-hinge elbow 2-DoF should recover 12 deg forearm drift, residual={final_err_deg:.2} deg"
        );
    }
}
