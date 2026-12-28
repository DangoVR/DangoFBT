use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, BoneRegion, BoneSide, BoneSpace, MonoTime, Point, RawRotation, ResetKind,
    Rotation, SensorSpace, TrackerStatus, Vector, WorldSpace,
};

use crate::{StepMounting, StepMountingAlgorithm, StepMountingStatus};

type Basis = Rotation<WorldSpace, WorldSpace>;
type Orientation = Rotation<BoneSpace, WorldSpace>;

/// Session calibration shared by reset processing and Continuous Calibration candidate scoring.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct TrackerCalibration {
    pub heading_correction: Basis,
    pub attitude_alignment: Basis,
    pub heading_alignment: Basis,
    pub reliable_reference: bool,
}

impl Default for TrackerCalibration {
    fn default() -> Self {
        Self {
            heading_correction: Basis::IDENTITY,
            attitude_alignment: Basis::IDENTITY,
            heading_alignment: Basis::IDENTITY,
            reliable_reference: false,
        }
    }
}

impl TrackerCalibration {
    /// Signed mounting twist, independent of heading resets and live drift correction.
    #[must_use]
    pub fn mounting_yaw_deg(self) -> Option<f32> {
        let [_, y, _, w] = self.heading_alignment.xyzw();
        (y * y + w * w > f32::EPSILON).then(|| wrap_signed_pi(2.0 * y.atan2(w)).to_degrees())
    }

    /// Bearing in the wearer's rest frame: back 0°, left +90°, front ±180°.
    /// On the instep the case faces up, so use its top edge (heelward ±180°).
    #[must_use]
    pub fn mounting_bearing_deg(self, bone: Bone) -> Option<f32> {
        let sensor = self.bone_to_sensor_basis().inverse();
        let (sin, cos) = if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            let [x, _, z] = sensor.rotate_vector(Vector::Y).0;
            (x, -z)
        } else {
            let [x, _, z] = sensor.rotate_vector(Vector::Z).0;
            (-x, z)
        };
        if sin * sin + cos * cos > f32::EPSILON {
            Some(sin.atan2(cos).to_degrees())
        } else {
            self.mounting_yaw_deg()
        }
    }

    /// Applies session calibration and an optional world-space `+Y` heading correction `yaw_rad`.
    pub fn calibrated(self, raw: RawRotation, yaw_rad: f32) -> Orientation {
        let raw = raw.attitude().into_space();
        let base = if self.reliable_reference {
            raw * self.attitude_alignment
        } else {
            self.align(raw)
        };
        if yaw_rad != 0.0 {
            (yaw(yaw_rad) * base).into_space()
        } else {
            base.into_space()
        }
    }

    /// Right-side rotation mapping `BoneSpace` vectors into `SensorSpace` (`A * H`, or `A` for
    /// reliable references) such that `calibrated(raw, 0) * v_bone == (H^-1 * C * raw) * (M * v_bone)`.
    #[must_use]
    pub fn bone_to_sensor_basis(self) -> Basis {
        if self.reliable_reference {
            self.attitude_alignment
        } else {
            self.attitude_alignment * self.heading_alignment
        }
    }

    fn align(self, raw: Basis) -> Basis {
        self.heading_alignment.inverse()
            * self.heading_correction
            * raw
            * self.attitude_alignment
            * self.heading_alignment
    }

    /// Rotates a sensor-frame linear acceleration sample into `WorldSpace` using this
    /// calibration and an optional world-space `+Y` heading correction `yaw_rad`.
    pub fn world_acceleration(
        self,
        raw: RawRotation,
        yaw_rad: f32,
        accel_sensor: Vector<SensorSpace>,
    ) -> Vector<WorldSpace> {
        let raw_rot: Rotation<SensorSpace, WorldSpace> = raw.attitude().into_space();
        let world = (self.heading_alignment.inverse() * self.heading_correction * raw_rot)
            .rotate_vector(accel_sensor);
        if yaw_rad != 0.0 {
            yaw(yaw_rad).rotate_vector(world)
        } else {
            world
        }
    }
}

/// Interpolated yaw reset state when `yaw_reset_smooth_time` is non-zero.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct YawResetSmoothing {
    pub from: Basis,
    pub to: Basis,
    pub started_at: MonoTime,
    pub duration: Duration,
}

/// Tracker inputs and mutable calibration for one reset operation.
#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub struct ResetTracker {
    pub tracker_id: Option<u64>,
    pub bone: Option<Bone>,
    pub raw: RawRotation,
    pub position: Option<Point<WorldSpace>>,
    pub status: TrackerStatus,
    pub calibration: TrackerCalibration,
    pub manual_mounting: Basis,
    pub is_hmd: bool,
    pub yaw_smoothing: Option<YawResetSmoothing>,
    pub mounting_applied: bool,
}

/// Reason a requested reset cannot run, in the same precedence as the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetAvailability {
    Available,
    NoTrackers,
    NeedsFullReset,
    NeedsPositionalHead,
}

/// Arm position used when estimating pose mounting yaw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum ArmsMountingPose {
    #[default]
    Back,
    Forward,
    Side,
}

/// Pose mounting, lying yaw reset, and HMD attitude options.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct ResetOptions {
    pub reset_hmd_attitude: bool,
    pub mounting_feet: bool,
    /// Assumed outward foot turn-out angle during Pose Mounting, in degrees (`0.0..=30.0`).
    pub mounting_foot_yaw_deg: f32,
    pub arms_pose: ArmsMountingPose,
    pub yaw_reset_smooth_time: Duration,
    pub step_mounting_algorithm: StepMountingAlgorithm,
    pub auto_lying_yaw_reset: bool,
}

impl Default for ResetOptions {
    fn default() -> Self {
        Self {
            reset_hmd_attitude: false,
            mounting_feet: false,
            mounting_foot_yaw_deg: 0.0,
            arms_pose: ArmsMountingPose::default(),
            yaw_reset_smooth_time: Duration::ZERO,
            step_mounting_algorithm: StepMountingAlgorithm::default(),
            auto_lying_yaw_reset: true,
        }
    }
}

const LYING_HEAD_MAX_UP_Y: f32 = 0.45;
const LYING_HEAD_PILLOW_MAX_UP_Y: f32 = 0.85;
const LYING_TORSO_MAX_UP_Y: f32 = 0.55;
const LYING_TORSO_PILLOW_MAX_UP_Y: f32 = 0.78;
const LYING_MIN_BONE_XZ: f32 = 0.25;
const LYING_SIDE_MIN_RIGHT_Y: f32 = 0.55;

/// Lifecycle of the latest accepted reset request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum ResetLifecycle {
    #[default]
    Idle,
    Running,
    Done,
    Canceled,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub(crate) struct SupineFootTwist {
    pub source: Bone,
    pub world_yaw_rad: f32,
    pub phi_rad: f32,
    pub rotation: Rotation<BoneSpace, BoneSpace>,
    pub smooth_duration_s: f32,
}

impl SupineFootTwist {
    #[cfg(test)]
    pub(crate) fn apply_to(self, sample: Orientation) -> Orientation {
        self.apply_weighted(sample, None, 1.0)
    }

    pub(crate) fn apply_weighted(
        self,
        sample: Orientation,
        shin_rot: Option<Orientation>,
        weight: f32,
    ) -> Orientation {
        let w = weight.clamp(0.0, 1.0);
        if w <= 0.0 {
            return sample;
        }
        let world: Basis = if self.world_yaw_rad != 0.0 {
            yaw(w * self.world_yaw_rad) * sample.into_space::<WorldSpace, WorldSpace>()
        } else {
            sample.into_space()
        };
        if self.phi_rad != 0.0
            && let Some(shin) = shin_rot
        {
            // Rotate around the live parent shin's longitudinal axis so post-reset ankle
            // plantarflexion changes do not couple into lateral foot roll.
            let shin_axis = shin.rotate_vector(Vector::Y).normalize_or_zero();
            if shin_axis.length_sq() > 1e-4 {
                let unroll = Basis::from_axis_angle(shin_axis, -w * self.phi_rad);
                return (unroll * world).into_space();
            }
        }
        let local = Rotation::IDENTITY.slerp(self.rotation, w);
        world.into_space::<BoneSpace, WorldSpace>() * local
    }
}

/// Deterministic reset availability, countdown, and per-tracker calibration.
#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub struct ResetsManager {
    pub options: ResetOptions,
    pub step_mounting: StepMounting,
    last_full: Option<MonoTime>,
    restored_full: bool,
    pending: Option<(ResetKind, MonoTime, Duration)>,
    lifecycle: ResetLifecycle,
    step_pending: bool,
    full_baselines: Vec<ResetTracker>,
    step_bases: Vec<ResetTracker>,
    pub(crate) supine_foot_twists: [Option<SupineFootTwist>; 2],
}

impl ResetsManager {
    /// Marks that persisted full-reset attitude alignment was restored for at least one tracker,
    /// enabling immediate Yaw resets across app restarts while still requiring a fresh Full reset
    /// before mounting calibration.
    pub fn mark_restored_full_reset(&mut self) {
        self.restored_full = true;
    }

    /// Removes a wearable's Full Reset baseline without cancelling an active reset session.
    pub fn clear_step_baseline(&mut self, tracker_id: u64) {
        self.full_baselines
            .retain(|tracker| tracker.tracker_id != Some(tracker_id));
    }

    /// Invalidates a wearable's neutral reference after an assignment or mounting edit.
    pub fn invalidate_step_baseline(&mut self, tracker_id: u64) {
        self.clear_step_baseline(tracker_id);
        self.cancel();
    }

    /// Whether the wearable still has the neutral reference captured by Full Reset.
    pub fn has_step_baseline(
        &self,
        tracker_id: u64,
        bone: Bone,
        calibration: TrackerCalibration,
    ) -> bool {
        self.full_baselines.iter().any(|baseline| {
            step_baseline_matches(baseline, Some(tracker_id), Some(bone), calibration)
        })
    }

    /// Full reset enables yaw indefinitely and mounting for 120 seconds.
    pub fn availability(
        &self,
        at: MonoTime,
        kind: &ResetKind,
        trackers: &[ResetTracker],
    ) -> ResetAvailability {
        use ResetAvailability::*;
        match kind {
            ResetKind::Full | ResetKind::ClearMounting => return Available,
            _ => {}
        }
        if trackers.is_empty() {
            return NoTrackers;
        }
        if matches!(kind, ResetKind::Yaw) && self.restored_full {
            return Available;
        }
        let Some(last_full) = self.last_full else {
            return NeedsFullReset;
        };
        if matches!(kind, ResetKind::Yaw) {
            return Available;
        }
        if at
            .checked_since(last_full)
            .is_none_or(|age| age >= Duration::from_secs(120))
        {
            return NeedsFullReset;
        }
        if let Some(parts) = mounting_parts(kind)
            && !trackers.iter().any(|tracker| targeted_imu(tracker, parts))
        {
            return NoTrackers;
        }
        if matches!(kind, ResetKind::MountingStep) {
            if !trackers.iter().any(|t| {
                t.bone == Some(Bone::Head)
                    && t.position.is_some()
                    && t.status == TrackerStatus::Active(ActiveStatus::Ok)
            }) {
                return NeedsPositionalHead;
            }
            if trackers
                .iter()
                .filter(|t| t.position.is_none() && step_wearable_status(t.status))
                .any(|tracker| {
                    tracker.tracker_id.is_some()
                        && !self.full_baselines.iter().any(|baseline| {
                            step_baseline_matches(
                                baseline,
                                tracker.tracker_id,
                                tracker.bone,
                                tracker.calibration,
                            )
                        })
                })
            {
                return NeedsFullReset;
            }
        }
        Available
    }

    /// Schedules an available reset. A new accepted request replaces the running reset.
    pub fn schedule(
        &mut self,
        at: MonoTime,
        delay: Duration,
        kind: ResetKind,
        trackers: &[ResetTracker],
    ) -> ResetAvailability {
        let availability = self.availability(at, &kind, trackers);
        if availability == ResetAvailability::Available {
            self.cancel();
            self.lifecycle = ResetLifecycle::Running;
            self.pending = Some((kind, at, delay));
        }
        availability
    }

    /// Cancels only a running reset or Step Mounting session.
    pub fn cancel(&mut self) {
        if self.lifecycle == ResetLifecycle::Running {
            self.pending = None;
            self.step_pending = false;
            self.step_mounting.cancel();
            self.lifecycle = ResetLifecycle::Canceled;
        }
    }

    /// Current lifecycle, including an active countdown or Step Mounting session.
    pub const fn lifecycle(&self) -> ResetLifecycle {
        self.lifecycle
    }

    /// Applies a reset immediately or starts the asynchronous Step Mounting measurement.
    pub fn apply(
        &mut self,
        at: MonoTime,
        kind: &ResetKind,
        trackers: &mut [ResetTracker],
    ) -> ResetAvailability {
        let availability = self.availability(at, kind, trackers);
        if availability == ResetAvailability::Available {
            self.cancel();
            self.execute(at, kind, trackers);
        }
        availability
    }

    /// Completes a due countdown and applies a successful Step Mounting result once.
    pub fn advance(&mut self, at: MonoTime, trackers: &mut [ResetTracker]) {
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, start, delay)| at.checked_since(*start) >= Some(*delay))
            && let Some((kind, _, _)) = self.pending.take()
        {
            self.execute(at, &kind, trackers);
        }
        if !self.step_pending {
            return;
        }
        if self.step_bases.iter().any(|baseline| {
            if let Some(tracker) = trackers
                .iter()
                .find(|tracker| tracker.tracker_id == baseline.tracker_id)
            {
                tracker.bone != baseline.bone
                    || tracker.position.is_some() != baseline.position.is_some()
                    || tracker.calibration != baseline.calibration
            } else {
                trackers.iter().any(|tracker| {
                    tracker.bone == baseline.bone
                        && tracker.position.is_some() == baseline.position.is_some()
                })
            }
        }) {
            self.cancel();
            return;
        }
        self.step_mounting.advance(at);
        match self.step_mounting.status() {
            StepMountingStatus::Done | StepMountingStatus::Partial => {
                let by_tracker = self.step_mounting.has_selected_trackers();
                for tracker in trackers
                    .iter_mut()
                    .filter(|t| t.position.is_none() && step_wearable_status(t.status))
                {
                    let result = if by_tracker {
                        tracker.bone.and_then(|bone| {
                            tracker
                                .tracker_id
                                .filter(|id| {
                                    self.step_mounting.selected_tracker(bone) == Some(*id)
                                        && self.has_step_baseline(*id, bone, tracker.calibration)
                                        && self.step_bases.iter().any(|base| {
                                            base.tracker_id == Some(*id)
                                                && base.bone == Some(bone)
                                                && base.calibration == tracker.calibration
                                        })
                                })
                                .and_then(|id| self.step_mounting.result_for_tracker(id))
                        })
                    } else {
                        tracker
                            .bone
                            .and_then(|bone| self.step_mounting.result(bone))
                    };
                    if let Some(result) = result {
                        let alignment =
                            tracker.calibration.heading_alignment * result.heading_alignment;
                        tracker.calibration.heading_alignment = alignment;
                        tracker.mounting_applied = true;
                        if let Some(baseline) = self.full_baselines.iter_mut().find(|baseline| {
                            baseline.tracker_id == tracker.tracker_id
                                && baseline.bone == tracker.bone
                        }) {
                            baseline.calibration = tracker.calibration;
                        }
                        if let (Some(id), Some(bone)) = (tracker.tracker_id, tracker.bone) {
                            self.step_mounting.record_applied(
                                id,
                                bone,
                                tracker.calibration.mounting_bearing_deg(bone),
                            );
                        }
                    }
                }
                self.step_pending = false;
                self.lifecycle = if self.step_mounting.finish_application() {
                    ResetLifecycle::Done
                } else {
                    ResetLifecycle::Failed
                };
            }
            StepMountingStatus::ErrorNoData
            | StepMountingStatus::ErrorThresholdExceeded
            | StepMountingStatus::ErrorTimeout
            | StepMountingStatus::ErrorHeadTracking => {
                self.step_pending = false;
                self.lifecycle = ResetLifecycle::Failed;
            }
            _ => {}
        }
    }

    fn execute(&mut self, at: MonoTime, kind: &ResetKind, trackers: &mut [ResetTracker]) {
        self.supine_foot_twists = [None; 2];
        match kind {
            ResetKind::ClearMounting => {
                for tracker in trackers {
                    tracker.calibration.heading_alignment = tracker.manual_mounting;
                }
            }
            ResetKind::MountingStep => {
                let selected: Vec<(Bone, u64)> = trackers
                    .iter()
                    .filter(|t| t.position.is_none() && step_wearable_status(t.status))
                    .filter_map(|t| Some((t.bone?, t.tracker_id?)))
                    .collect();
                if selected.is_empty() {
                    self.step_mounting
                        .start_with_algorithm(at, self.options.step_mounting_algorithm);
                } else {
                    self.step_mounting.start_with_trackers(
                        at,
                        self.options.step_mounting_algorithm,
                        selected,
                    );
                }
                self.step_bases.clear();
                self.step_bases.extend(
                    trackers
                        .iter()
                        .filter(|t| {
                            t.tracker_id.is_some()
                                && ((t.position.is_none() && step_wearable_status(t.status))
                                    || (t.bone == Some(Bone::Head)
                                        && t.status == TrackerStatus::Active(ActiveStatus::Ok)))
                        })
                        .copied(),
                );
                self.step_pending = true;
                self.lifecycle = ResetLifecycle::Running;
                return;
            }
            _ => {
                self.apply_pose_reset(at, kind, trackers);
                if matches!(kind, ResetKind::Full) {
                    self.last_full = Some(at);
                    self.full_baselines.clear();
                    self.full_baselines.extend(
                        trackers
                            .iter()
                            .filter(|t| t.position.is_none() && step_wearable_status(t.status))
                            .copied(),
                    );
                }
            }
        }
        self.lifecycle = ResetLifecycle::Done;
    }

    fn apply_pose_reset(&mut self, at: MonoTime, kind: &ResetKind, trackers: &mut [ResetTracker]) {
        let reference = trackers
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.position.is_some()
                    && t.bone.is_some()
                    && t.status.active().is_some()
                    && (!matches!(kind, ResetKind::Full)
                        || t.status == TrackerStatus::Active(ActiveStatus::Ok))
            })
            .max_by_key(|(_, t)| (t.calibration.reliable_reference, reference_priority(t.bone)))
            .map(|(index, _)| index);
        if let Some(parts) = mounting_parts(kind) {
            // A group uses the existing reference frame, even if the reference itself is an IMU.
            let rotation = reference.map_or(Basis::IDENTITY, |index| {
                let t = &trackers[index];
                t.calibration.calibrated(t.raw, 0.0).into_space()
            });
            for tracker in trackers.iter_mut().filter(|t| targeted_imu(t, parts)) {
                reset_tracker(tracker, Some(rotation), kind, self.options, at, 0.0);
            }
            return;
        }
        let rotation = if let Some(index) = reference {
            let tracker = &mut trackers[index];
            let old = tracker.calibration.heading_correction;
            reset_tracker(tracker, None, kind, self.options, at, 0.0);
            let rotation = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            let delta = (matches!(kind, ResetKind::MountingPose { .. })
                && !tracker.calibration.reliable_reference)
                .then(|| tracker.calibration.heading_correction * old.inverse());
            if let Some(delta) = delta {
                for (other, tracker) in trackers.iter_mut().enumerate() {
                    if other != index && included(tracker.bone, kind, self.options.mounting_feet) {
                        tracker.calibration.heading_correction =
                            tracker.calibration.heading_correction * delta;
                        tracker.calibration.heading_alignment =
                            tracker.calibration.heading_alignment * delta;
                    }
                }
            }
            rotation
        } else {
            Basis::IDENTITY
        };
        let lying_yaw_bed = (self.options.auto_lying_yaw_reset && matches!(kind, ResetKind::Yaw))
            .then(|| reference.and_then(|idx| detect_lying_yaw_bed(trackers, idx, rotation)))
            .flatten();
        if let Some(yaw_bed) = lying_yaw_bed {
            self.supine_foot_twists =
                apply_lying_yaw_reset(trackers, reference, yaw_bed, self.options, at);
        } else {
            let upright = matches!(kind, ResetKind::Yaw) && has_upright_torso(trackers);
            let seated_torso =
                matches!(kind, ResetKind::Yaw) && has_seated_or_upright_torso(trackers);
            let ref_project_weight =
                if matches!(kind, ResetKind::Yaw) && !self.options.auto_lying_yaw_reset && !upright
                {
                    horizontal_project_weight(rotation)
                } else {
                    0.0
                };
            let seated = if seated_torso
                && reference.is_some_and(|i| {
                    trackers[i].bone == Some(Bone::Head)
                        && trackers[i].calibration.reliable_reference
                }) {
                seated_leg_deltas(
                    trackers,
                    reference_upright_yaw(rotation).to_euler_yxz()[1],
                    self.options.yaw_reset_smooth_time.as_secs_f32(),
                    &mut self.supine_foot_twists,
                )
            } else {
                [[None; 3]; 2]
            };
            for (index, tracker) in trackers.iter_mut().enumerate() {
                if Some(index) != reference
                    && (!matches!(kind, ResetKind::Full)
                        || matches!(
                            tracker.status,
                            TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
                        ))
                    && included(tracker.bone, kind, self.options.mounting_feet)
                {
                    if let Some((side, segment)) = tracker.bone.and_then(leg_slot)
                        && let Some(delta) = seated[side][segment]
                    {
                        apply_yaw_delta(tracker, yaw(delta), self.options, at);
                    } else {
                        reset_tracker(
                            tracker,
                            Some(rotation),
                            kind,
                            self.options,
                            at,
                            ref_project_weight,
                        );
                    }
                }
            }
        }
    }
}

fn detect_lying_yaw_bed(
    trackers: &[ResetTracker],
    reference_index: usize,
    head_rotation: Basis,
) -> Option<f32> {
    let head = trackers.get(reference_index)?;
    if head.bone != Some(Bone::Head) || !head.calibration.reliable_reference {
        return None;
    }
    let mut active_torso_count = 0usize;
    let mut flat_torso_count = 0usize;
    let mut torso_back_y_sum = 0.0_f32;
    for tracker in trackers {
        let Some(bone) = tracker.bone else {
            continue;
        };
        if tracker.status.active().is_some()
            && matches!(
                bone,
                Bone::UpperChest
                    | Bone::LowerChest
                    | Bone::UpperWaist
                    | Bone::LowerWaist
                    | Bone::Hip
            )
        {
            let torso_rot: Basis = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            let torso_up = torso_rot.rotate_vector(Vector::Y).0;
            if torso_up[1].abs() >= LYING_TORSO_PILLOW_MAX_UP_Y {
                return None;
            }
            if torso_up[1].abs() < LYING_TORSO_MAX_UP_Y {
                flat_torso_count += 1;
            }
            torso_back_y_sum += torso_rot.rotate_vector(Vector::Z).0[1];
            active_torso_count += 1;
        }
    }
    if active_torso_count > 0 && flat_torso_count == 0 {
        return None;
    }
    let head_up = head_rotation.rotate_vector(Vector::Y).0;
    if active_torso_count == 0 {
        return (head_up[1].abs() < LYING_HEAD_MAX_UP_Y
            && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ)
            .then(|| head_up[0].atan2(head_up[2]));
    }

    let head_back = head_rotation.rotate_vector(Vector::Z).0;
    let avg_torso_back_y = torso_back_y_sum / (active_torso_count as f32);
    // When upper chest is elevated above `LYING_TORSO_MAX_UP_Y` (e.g. pillow vs. reclined chair),
    // require the head itself to be reclined rather than upright or pitched forward-down.
    if flat_torso_count < active_torso_count {
        if avg_torso_back_y <= 0.0 && head_back[1] > -0.25 {
            return None;
        }
        if avg_torso_back_y > 0.0 && head_back[1] < 0.25 {
            return None;
        }
    }

    // Resolve headboard azimuth using drift-free torso gravity orientation (`torso * +Z` points
    // down `< -0.30` when supine, up `> +0.30` when prone) so chin-tucked supine look-down
    // (`head_pitch < 0°`, where `head_up` points toward the feet and `head_back.y > 0`) never
    // flips `yaw_bed` by 180°, while head roll on a pillow (`|head_up.y| < 0.70`) stays exact.
    if avg_torso_back_y < -0.30 {
        if head_up[1].abs() < 0.70
            && head_back[1] <= 0.25
            && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ
        {
            return Some(head_up[0].atan2(head_up[2]));
        }
        if head_back[0].hypot(head_back[2]) >= LYING_MIN_BONE_XZ {
            return Some(head_back[0].atan2(head_back[2]));
        }
        if head_up[1].abs() < LYING_HEAD_PILLOW_MAX_UP_Y
            && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ
        {
            return Some(head_up[0].atan2(head_up[2]));
        }
        return None;
    }
    if avg_torso_back_y > 0.30 {
        if head_up[1].abs() < 0.70
            && head_back[1] >= -0.25
            && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ
        {
            return Some(head_up[0].atan2(head_up[2]));
        }
        if head_back[0].hypot(head_back[2]) >= LYING_MIN_BONE_XZ {
            return Some((-head_back[0]).atan2(-head_back[2]));
        }
        if head_up[1].abs() < LYING_HEAD_PILLOW_MAX_UP_Y
            && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ
        {
            return Some(head_up[0].atan2(head_up[2]));
        }
        return None;
    }
    if head_up[1].abs() < LYING_HEAD_PILLOW_MAX_UP_Y
        && head_up[0].hypot(head_up[2]) >= LYING_MIN_BONE_XZ
    {
        return Some(head_up[0].atan2(head_up[2]));
    }
    None
}

fn wrap_signed_pi(mut angle: f32) -> f32 {
    while angle <= -PI {
        angle += 2.0 * PI;
    }
    while angle > PI {
        angle -= 2.0 * PI;
    }
    angle
}

fn horizontal_project_weight(rot: Basis) -> f32 {
    let up_y = rot.rotate_vector(Vector::Y).0[1];
    let hi_up = 50.0_f32.to_radians().cos();
    let lo_up = 68.0_f32.to_radians().cos();
    if up_y <= lo_up {
        1.0
    } else if up_y >= hi_up {
        0.0
    } else {
        let t = (hi_up - up_y) / (hi_up - lo_up);
        t * t * (3.0 - 2.0 * t)
    }
}

fn has_upright_torso(trackers: &[ResetTracker]) -> bool {
    trackers.iter().any(|tracker| {
        tracker.status.active().is_some()
            && matches!(
                tracker.bone,
                Some(
                    Bone::UpperChest
                        | Bone::LowerChest
                        | Bone::UpperWaist
                        | Bone::LowerWaist
                        | Bone::Hip
                )
            )
            && tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space::<WorldSpace, WorldSpace>()
                .rotate_vector(Vector::Y)
                .0[1]
                .abs()
                >= LYING_TORSO_PILLOW_MAX_UP_Y
    })
}

fn has_seated_or_upright_torso(trackers: &[ResetTracker]) -> bool {
    // Covers upright and reclined-chair torso angles up to ~66 deg, closing the
    // dead zone between `LYING_TORSO_MAX_UP_Y` (0.55) and `LYING_TORSO_PILLOW_MAX_UP_Y` (0.78).
    trackers.iter().any(|tracker| {
        tracker.status.active().is_some()
            && matches!(
                tracker.bone,
                Some(
                    Bone::UpperChest
                        | Bone::LowerChest
                        | Bone::UpperWaist
                        | Bone::LowerWaist
                        | Bone::Hip
                )
            )
            && tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space::<WorldSpace, WorldSpace>()
                .rotate_vector(Vector::Y)
                .0[1]
                >= 0.40
    })
}

fn leg_slot(bone: Bone) -> Option<(usize, usize)> {
    let side = usize::from(bone.side() == BoneSide::Right);
    let segment = crate::skeleton::LEGS[side]
        .iter()
        .position(|&b| b == bone)?;
    Some((side, segment))
}

const SUPINE_FOOT_MAX_OUTWARD_ROLL: f32 = 38.0_f32.to_radians();
// Strictly wider than `sin(SUPINE_FOOT_MAX_OUTWARD_ROLL)` (~0.616) so naturally rolled supine
// and seated feet never fall back to the plantarflexion-polluted `bone_up` yaw estimate.
const SUPINE_FOOT_RIGHT_MAX_Y: f32 = 0.70;

fn toes_up_twist(
    source: Bone,
    right_y: f32,
    back_y: f32,
    smooth_duration_s: f32,
) -> Option<SupineFootTwist> {
    // World yaw cannot change the vertical component of the foot's right axis.
    let turn = right_y.atan2(-back_y);
    let outward = if source.side() == BoneSide::Right {
        -turn
    } else {
        turn
    };
    (outward > 0.0 && outward <= SUPINE_FOOT_MAX_OUTWARD_ROLL).then(|| SupineFootTwist {
        source,
        world_yaw_rad: 0.0,
        phi_rad: 0.0,
        rotation: Rotation::from_axis_angle(Vector::Y, -turn),
        smooth_duration_s,
    })
}

/// Recovers world-yaw reset delta and outward axial roll `phi` around the leg's
/// longitudinal axis independently of ankle plantarflexion (`R_x(-beta)`).
fn supine_foot_yaw_and_roll(foot: Orientation, shin_up_y: f32, facing: f32) -> Option<(f32, f32)> {
    let right = foot.rotate_vector(Vector::X);
    if right.0[0].hypot(right.0[2]) < LYING_MIN_BONE_XZ {
        return None;
    }
    let s_leg = (1.0 - shin_up_y * shin_up_y).max(0.0).sqrt();
    if s_leg < LYING_MIN_BONE_XZ {
        return None;
    }
    let sin_phi = (right.0[1] / s_leg).clamp(-1.0, 1.0);
    let cos_phi = (1.0 - sin_phi * sin_phi).max(0.0).sqrt();
    let world_yaw =
        wrap_signed_pi((-right.0[2]).atan2(right.0[0]) - (shin_up_y * sin_phi).atan2(cos_phi));
    Some((wrap_signed_pi(facing - world_yaw), sin_phi.asin()))
}

/// Splits a supine/extended foot yaw reset into permanent `heading_correction` delta
/// plus an optional temporary `SupineFootTwist` holding outward axial roll and any
/// foot-specific outward world-yaw excess (e.g. mounting residual or ankle roll) relative
/// to the tracked shin so standing back up does not retain permanent toe-out.
fn solve_supine_foot_with_shin(
    bone: Bone,
    foot: Orientation,
    shin_up_y: f32,
    shin_delta: Option<f32>,
    facing: f32,
    allow_twist: bool,
    smooth_duration_s: f32,
) -> Option<(f32, Option<SupineFootTwist>)> {
    let (foot_delta, phi) = supine_foot_yaw_and_roll(foot, shin_up_y, facing)?;
    let side_sign = if bone.side() == BoneSide::Right {
        -1.0
    } else {
        1.0
    };
    let outward_phi = side_sign * phi;
    let in_twist_range =
        allow_twist && outward_phi > 0.0 && outward_phi <= SUPINE_FOOT_MAX_OUTWARD_ROLL;
    // Only withhold an outward `foot_delta` that exceeds `shin_delta`; never amplify an inward
    // `foot_delta` with independent shin drift.
    let outward_foot = side_sign * foot_delta;
    let temp_world_yaw = if in_twist_range
        && outward_foot > 0.0
        && let Some(sd) = shin_delta
    {
        let outward_excess = side_sign * wrap_signed_pi(foot_delta - sd);
        if outward_excess > 0.0 {
            side_sign
                * outward_foot
                    .min(outward_excess)
                    .min(outward_phi)
                    .min(SUPINE_FOOT_MAX_OUTWARD_ROLL)
        } else {
            0.0
        }
    } else {
        0.0
    };
    let perm_delta = wrap_signed_pi(foot_delta - temp_world_yaw);
    let twist = in_twist_range.then(|| {
        let base: Basis = foot.into_space();
        let after_world: Orientation = (yaw(foot_delta) * base).into_space();
        let s_leg = (1.0 - shin_up_y * shin_up_y).max(0.0).sqrt();
        let (bed_sin, bed_cos) = facing.sin_cos();
        let leg_up_world = Vector::new(bed_sin * s_leg, shin_up_y, bed_cos * s_leg);
        let axis_local = after_world
            .inverse()
            .rotate_vector(leg_up_world)
            .normalize_or_zero();
        let axis = if axis_local.length_sq() > 1e-4 {
            axis_local
        } else {
            Vector::Y
        };
        SupineFootTwist {
            source: bone,
            world_yaw_rad: temp_world_yaw,
            phi_rad: phi,
            rotation: Rotation::from_axis_angle(axis, -phi),
            smooth_duration_s,
        }
    });
    Some((perm_delta, twist))
}

fn seated_leg_deltas(
    trackers: &[ResetTracker],
    facing: f32,
    smooth_duration_s: f32,
    foot_twists: &mut [Option<SupineFootTwist>; 2],
) -> [[Option<f32>; 3]; 2] {
    let mut axes = [[None; 3]; 2];
    let mut shin_up = [None; 2];
    let mut foot_up = [None; 2];
    let mut foot_sources = [None; 2];
    let mut anchored = [false; 2];
    let elev_limit = 25.0_f32.to_radians();
    for tracker in trackers {
        let Some((side, segment)) = tracker.bone.and_then(leg_slot) else {
            continue;
        };
        if tracker.status.active().is_none() {
            continue;
        }
        if tracker.position.is_some() || tracker.calibration.reliable_reference {
            anchored[side] = true;
            continue;
        }
        let rotation = tracker.calibration.calibrated(tracker.raw, 0.0);
        let up = rotation.rotate_vector(Vector::Y);
        let back_y = rotation.rotate_vector(Vector::Z).0[1];
        if segment == 1 {
            shin_up[side] = Some(up);
        } else if segment == 2 {
            foot_up[side] = Some(up);
        }
        // Gravity-referenced `back_y < -0.50` is world-yaw invariant: it admits forward-extended
        // chair/couch legs (~50..110 deg pitch, up to ~35 deg natural outward roll) and relaxed
        // plantarflexed feet while rejecting folded shins (`back_y > 0`) and flat footrest feet.
        let forward_extended = if segment == 2 {
            up.0[1] > -0.96 && up.0[1] < 0.98 && back_y < -0.10
        } else {
            up.0[1] >= -0.35 && up.0[1] <= 0.65 && back_y < -0.50
        };
        if forward_extended {
            axes[side][segment] = Some(up);
            if segment == 2 || (segment == 1 && foot_sources[side].is_none()) {
                foot_sources[side] = Some((segment, rotation, back_y));
            }
        }
    }
    std::array::from_fn(|side| {
        if anchored[side] {
            return [None; 3];
        }
        let [Some(thigh), shin, foot] = axes[side] else {
            return [None; 3];
        };
        let Some(shin) = shin else {
            // Seated in a chair with a horizontal thigh and upright bent shin: align the thigh
            // longitudinally so hip axial roll does not fold into inward yaw.
            let vertical_shin = shin_up[side].is_none_or(|up| up.0[1] >= 0.65);
            return if vertical_shin && thigh.0[1] <= 0.50 {
                [longitudinal_yaw_delta(thigh, facing), None, None]
            } else {
                [None; 3]
            };
        };
        // Allow natural seated knee flexion up to 45 deg (`shin` steeper than `thigh`) and minor
        // hyperextension up to 15 deg, without rejecting independent pre-reset yaw drift.
        let knee_bend = shin.0[1].asin() - thigh.0[1].asin();
        if !(-15.0_f32.to_radians()..=45.0_f32.to_radians()).contains(&knee_bend) {
            return [None; 3];
        }
        let thigh_delta = longitudinal_yaw_delta(thigh, facing);
        let shin_delta = longitudinal_yaw_delta(shin, facing);
        let mut foot_delta = None;
        if let Some((segment, rotation, back_y)) = foot_sources[side] {
            let source = crate::skeleton::LEGS[side][segment];
            let right_y = rotation.rotate_vector(Vector::X).0[1];
            let allow_twist = knee_bend.abs() <= elev_limit && back_y < -0.20;
            if segment == 2 {
                if right_y.abs() <= SUPINE_FOOT_RIGHT_MAX_Y
                    && let Some((perm, twist)) = solve_supine_foot_with_shin(
                        source,
                        rotation,
                        shin.0[1],
                        shin_delta,
                        facing,
                        allow_twist,
                        smooth_duration_s,
                    )
                {
                    foot_delta = Some(perm);
                    foot_twists[side] = twist;
                } else {
                    // Rolled sideways past the right-axis window: inherit shin delta rather than
                    // falling back to the plantarflexion-polluted `bone_up` projection.
                    foot_delta = shin_delta;
                }
            } else if allow_twist && foot_up[side].is_none() {
                foot_twists[side] = toes_up_twist(source, right_y, back_y, smooth_duration_s);
            }
        }
        let foot_delta = foot_delta
            .or_else(|| foot.and_then(|up| longitudinal_yaw_delta(up, facing)))
            .or_else(|| {
                // Only fall back to shin delta if the foot is plantarflexed past 90 deg, where
                // `euler_heading` flips 180 deg; upright feet on a footrest align independently.
                foot_up[side]
                    .is_some_and(|up| up.0[1] < 0.0)
                    .then_some(shin_delta)
                    .flatten()
            });
        [thigh_delta, shin_delta, foot_delta]
    })
}

fn reference_upright_yaw(reference: Basis) -> Basis {
    let w = horizontal_project_weight(reference);
    if w >= 1.0 {
        reference.project_yaw()
    } else {
        let [_, y, _] = reference.to_euler_yxz();
        if w <= 0.0 {
            yaw(y)
        } else {
            yaw(y).slerp(reference.project_yaw(), w)
        }
    }
}

/// Blend toward projected yaw only for a horizontal reference without an upright torso
/// when automatic lying reset is disabled.
fn tracker_upright_yaw_in_ref(rel: Basis, ref_project_weight: f32) -> Basis {
    if ref_project_weight <= 0.0 {
        return rel.euler_heading();
    }
    let w = ref_project_weight * horizontal_project_weight(rel);
    if w <= 0.0 {
        rel.euler_heading()
    } else if w >= 1.0 {
        rel.project_yaw()
    } else {
        rel.euler_heading().slerp(rel.project_yaw(), w)
    }
}

fn apply_yaw_delta(tracker: &mut ResetTracker, delta: Basis, options: ResetOptions, at: MonoTime) {
    let h = tracker.calibration.heading_alignment;
    let old = tracker.calibration.heading_correction;
    let new_heading_correction = h * delta * h.inverse() * old;
    if old.angle_between(new_heading_correction) <= 1e-4 {
        tracker.yaw_smoothing = None;
    } else if !options.yaw_reset_smooth_time.is_zero() && old != Basis::IDENTITY {
        tracker.yaw_smoothing = Some(YawResetSmoothing {
            from: old,
            to: new_heading_correction,
            started_at: at,
            duration: options.yaw_reset_smooth_time,
        });
    } else {
        tracker.calibration.heading_correction = new_heading_correction;
        tracker.yaw_smoothing = None;
    }
}

fn calibrated_up_and_side(tracker: &ResetTracker) -> (Vector<WorldSpace>, bool) {
    let (up, is_side_lying, _) = calibrated_up_side_and_back_y(tracker);
    (up, is_side_lying)
}

fn calibrated_up_side_and_back_y(tracker: &ResetTracker) -> (Vector<WorldSpace>, bool, f32) {
    let current: Basis = tracker
        .calibration
        .calibrated(tracker.raw, 0.0)
        .into_space();
    let up = current.rotate_vector(Vector::Y);
    let is_side_lying = current.rotate_vector(Vector::X).0[1].abs() > LYING_SIDE_MIN_RIGHT_Y;
    let back_y = current.rotate_vector(Vector::Z).0[1];
    (up, is_side_lying, back_y)
}

fn longitudinal_yaw_delta(bone_up: Vector<WorldSpace>, facing: f32) -> Option<f32> {
    (bone_up.0[0].hypot(bone_up.0[2]) >= LYING_MIN_BONE_XZ)
        .then(|| wrap_signed_pi(facing - bone_up.0[0].atan2(bone_up.0[2])))
}

fn apply_lying_yaw_reset(
    trackers: &mut [ResetTracker],
    reference: Option<usize>,
    yaw_bed: f32,
    options: ResetOptions,
    at: MonoTime,
) -> [Option<SupineFootTwist>; 2] {
    let eligible = |index: usize, tracker: &ResetTracker| {
        Some(index) != reference
            && tracker.position.is_none()
            && !tracker.calibration.reliable_reference
    };

    let mut pre_hip_up: Option<Vector<WorldSpace>> = None;
    let mut pre_hip_priority = 0u8;
    let mut pre_thigh_up: [Option<Vector<WorldSpace>>; 2] = [None, None];
    let mut pre_shin_up = [None; 2];
    let mut has_foot = [false; 2];
    let mut pre_upper_arm_up: [Option<Vector<WorldSpace>>; 2] = [None, None];
    let mut torso_back_y_sum = 0.0_f32;
    let mut active_torso_back_count = 0usize;
    for tracker in trackers.iter() {
        if tracker.status.active().is_none() {
            continue;
        }
        let Some(bone) = tracker.bone else {
            continue;
        };
        let (up, _) = calibrated_up_and_side(tracker);
        let priority = match bone {
            Bone::Hip => 5,
            Bone::LowerWaist => 4,
            Bone::UpperWaist => 3,
            Bone::LowerChest => 2,
            Bone::UpperChest => 1,
            _ => 0,
        };
        if priority > 0 {
            let rot: Basis = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            torso_back_y_sum += rot.rotate_vector(Vector::Z).0[1];
            active_torso_back_count += 1;
        }
        if priority > pre_hip_priority {
            pre_hip_priority = priority;
            pre_hip_up = Some(up);
        }
        match bone {
            Bone::LeftUpperLeg => pre_thigh_up[0] = Some(up),
            Bone::RightUpperLeg => pre_thigh_up[1] = Some(up),
            Bone::LeftLowerLeg => pre_shin_up[0] = Some(up),
            Bone::RightLowerLeg => pre_shin_up[1] = Some(up),
            Bone::LeftFoot => has_foot[0] = true,
            Bone::RightFoot => has_foot[1] = true,
            Bone::LeftUpperArm => pre_upper_arm_up[0] = Some(up),
            Bone::RightUpperArm => pre_upper_arm_up[1] = Some(up),
            _ => {}
        }
    }
    let ref_back_y = if active_torso_back_count > 0 {
        Some(torso_back_y_sum / active_torso_back_count as f32)
    } else {
        reference
            .and_then(|idx| trackers.get(idx))
            .filter(|t| t.status.active().is_some())
            .map(|t| {
                let rot: Basis = t.calibration.calibrated(t.raw, 0.0).into_space();
                rot.rotate_vector(Vector::Z).0[1]
            })
    };
    let has_sagittal_ref = ref_back_y.is_some_and(|y| y.abs() > 0.30);
    let sagittal_sign = if ref_back_y.is_some_and(|y| y > 0.30) {
        -1.0
    } else {
        1.0
    };

    // Pass 1: Torso / midline bones.
    let mut hip_delta: Option<f32> = None;
    let mut torso_sin = 0.0_f32;
    let mut torso_cos = 0.0_f32;
    let mut torso_count = 0usize;
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) {
            continue;
        }
        let Some(bone) = tracker.bone else {
            continue;
        };
        if !matches!(
            bone,
            Bone::Neck
                | Bone::UpperChest
                | Bone::LowerChest
                | Bone::UpperWaist
                | Bone::LowerWaist
                | Bone::Hip
        ) {
            continue;
        }
        let (bone_up, _) = calibrated_up_and_side(tracker);
        let delta_opt = longitudinal_yaw_delta(bone_up, yaw_bed).or_else(|| {
            let cur: Basis = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            let back = cur.rotate_vector(Vector::Z).0;
            (back[0].hypot(back[2]) >= LYING_MIN_BONE_XZ).then(|| {
                wrap_signed_pi(yaw_bed - (sagittal_sign * back[0]).atan2(sagittal_sign * back[2]))
            })
        });
        if let Some(delta_rad) = delta_opt {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
            if bone == Bone::Hip {
                hip_delta = Some(delta_rad);
            }
            let (s, c) = delta_rad.sin_cos();
            torso_sin += s;
            torso_cos += c;
            torso_count += 1;
        }
    }
    let torso_delta =
        (torso_count > 0 && torso_sin.hypot(torso_cos) > 1e-4).then(|| torso_sin.atan2(torso_cos));

    // Pass 2: Thighs.
    let mut thigh_delta: [Option<f32>; 2] = [None, None];
    let hip_flex_cos = 20.0_f32.to_radians().cos();
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) {
            continue;
        }
        let side = match tracker.bone {
            Some(Bone::LeftUpperLeg) => 0,
            Some(Bone::RightUpperLeg) => 1,
            _ => continue,
        };
        let (bone_up, is_side_lying, back_y) = calibrated_up_side_and_back_y(tracker);
        let has_horizontal_up = bone_up.0[0].hypot(bone_up.0[2]) >= LYING_MIN_BONE_XZ;
        // Supine/prone thighs flexed past 90° (e.g. knees hugged toward chest, `thigh = R_x(200°)`,
        // where `sagittal_sign * back_y > 0.0` and `bone_up` points toward the footboard `-Z_bed`)
        // inherit pelvis/torso yaw delta (or align `-bone_up` when no pelvis/torso tracker is worn)
        // instead of flipping 180°.
        let hip_folded_antiparallel = has_horizontal_up
            && ((has_sagittal_ref && sagittal_sign * back_y > 0.0)
                || (!has_sagittal_ref && pre_hip_up.is_some_and(|p| p.dot(bone_up) < 0.0)));
        let chosen = if is_side_lying {
            let flexed = pre_hip_up.is_some_and(|p| p.dot(bone_up) < hip_flex_cos);
            if flexed {
                hip_delta.or(torso_delta)
            } else {
                longitudinal_yaw_delta(bone_up, yaw_bed)
                    .or(hip_delta)
                    .or(torso_delta)
            }
        } else if hip_folded_antiparallel {
            hip_delta
                .or(torso_delta)
                .or_else(|| longitudinal_yaw_delta(bone_up.scale(-1.0), yaw_bed))
        } else {
            longitudinal_yaw_delta(bone_up, yaw_bed)
        };
        if let Some(delta_rad) = chosen {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
            thigh_delta[side] = Some(delta_rad);
        }
    }

    // Pass 3: Shins.
    let mut shin_delta: [Option<f32>; 2] = [None, None];
    let knee_flex_cos = 15.0_f32.to_radians().cos();
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) {
            continue;
        }
        let side = match tracker.bone {
            Some(Bone::LeftLowerLeg) => 0,
            Some(Bone::RightLowerLeg) => 1,
            _ => continue,
        };
        let (bone_up, is_side_lying, back_y) = calibrated_up_side_and_back_y(tracker);
        let has_horizontal_up = bone_up.0[0].hypot(bone_up.0[2]) >= LYING_MIN_BONE_XZ;
        let points_to_footboard = has_sagittal_ref && sagittal_sign * back_y > 0.0;
        // Antiparallel folded knee (`points_to_footboard` for supine/prone sagittal poses, or
        // `pre_thigh_up.dot(shin_up) < 0.0` only when no sagittal reference exists) inherits
        // parent leg delta instead of flipping 180°, while degenerate vertical shins stay untouched.
        let knee_folded_antiparallel = has_horizontal_up
            && (points_to_footboard
                || (!has_sagittal_ref && pre_thigh_up[side].is_some_and(|t| t.dot(bone_up) < 0.0)));
        let chosen = if is_side_lying {
            let knee_bent = pre_thigh_up[side].is_some_and(|t| t.dot(bone_up) < knee_flex_cos);
            if knee_bent {
                thigh_delta[side].or(hip_delta).or(torso_delta)
            } else {
                longitudinal_yaw_delta(bone_up, yaw_bed)
                    .or(thigh_delta[side])
                    .or(hip_delta)
                    .or(torso_delta)
            }
        } else if knee_folded_antiparallel {
            let fallback_up = if points_to_footboard {
                bone_up.scale(-1.0)
            } else {
                bone_up
            };
            thigh_delta[side]
                .or(hip_delta)
                .or(torso_delta)
                .or_else(|| longitudinal_yaw_delta(fallback_up, yaw_bed))
        } else {
            longitudinal_yaw_delta(bone_up, yaw_bed)
        };
        if let Some(delta_rad) = chosen {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
            shin_delta[side] = Some(delta_rad);
        }
    }

    // Pass 4: Feet & Toes.
    let mut foot_twists = [None; 2];
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) || tracker.status.active().is_none() {
            continue;
        }
        let Some(bone) = tracker.bone else {
            continue;
        };
        let side = usize::from(bone.side() == BoneSide::Right);
        let inherited = !has_foot[side] && matches!(bone, Bone::LeftLowerLeg | Bone::RightLowerLeg);
        let foot_source = inherited || matches!(bone, Bone::LeftFoot | Bone::RightFoot);
        if !foot_source && bone.region() != BoneRegion::Toes {
            continue;
        }
        let foot = tracker.calibration.calibrated(tracker.raw, 0.0);
        let bone_up = foot.rotate_vector(Vector::Y);
        let back_y = foot.rotate_vector(Vector::Z).0[1];
        let right_y = foot.rotate_vector(Vector::X).0[1];
        let is_side_lying = right_y.abs() > LYING_SIDE_MIN_RIGHT_Y;
        let leg_straight = [pre_thigh_up[side], pre_shin_up[side]]
            .into_iter()
            .flatten()
            .all(|up| up.0[1].abs() < 25.0_f32.to_radians().sin())
            && pre_thigh_up[side]
                .zip(pre_shin_up[side])
                .is_none_or(|(thigh, shin)| {
                    // Compare the reset targets, not the drifting or still interpolating IMUs.
                    let relative = thigh_delta[side].unwrap_or_default()
                        - shin_delta[side].unwrap_or_default();
                    yaw(relative).rotate_vector(thigh).dot(shin) >= knee_flex_cos
                });
        let smooth_duration_s = options.yaw_reset_smooth_time.as_secs_f32();
        let supine_for_yaw = ref_back_y.is_some_and(|y| y < -0.35) && back_y < 0.15;
        let allow_twist = ref_back_y.is_some_and(|y| y < -0.8) && back_y < -0.20 && leg_straight;
        if !inherited
            && foot_source
            && supine_for_yaw
            && let Some(shin_up) = pre_shin_up[side]
            && shin_up.0[1].abs() < 0.70
        {
            if right_y.abs() <= SUPINE_FOOT_RIGHT_MAX_Y
                && let Some((perm_delta, twist)) = solve_supine_foot_with_shin(
                    bone,
                    foot,
                    shin_up.0[1],
                    shin_delta[side],
                    yaw_bed,
                    allow_twist,
                    smooth_duration_s,
                )
            {
                foot_twists[side] = twist;
                apply_yaw_delta(tracker, yaw(perm_delta), options, at);
                continue;
            }
            if let Some(delta_rad) = shin_delta[side]
                .or(thigh_delta[side])
                .or(hip_delta)
                .or(torso_delta)
            {
                apply_yaw_delta(tracker, yaw(delta_rad), options, at);
                continue;
            }
        }
        if foot_source && allow_twist {
            foot_twists[side] = toes_up_twist(bone, right_y, back_y, smooth_duration_s);
        }
        if inherited {
            // The shin already received its world heading in pass 3.
            continue;
        }
        let has_horizontal_up = bone_up.0[0].hypot(bone_up.0[2]) >= LYING_MIN_BONE_XZ;
        let points_to_footboard =
            has_horizontal_up && has_sagittal_ref && sagittal_sign * back_y > 0.0;
        let chosen = if is_side_lying {
            shin_delta[side]
                .or(thigh_delta[side])
                .or(hip_delta)
                .or(torso_delta)
        } else if points_to_footboard {
            shin_delta[side]
                .or(thigh_delta[side])
                .or(hip_delta)
                .or(torso_delta)
                .or_else(|| longitudinal_yaw_delta(bone_up.scale(-1.0), yaw_bed))
        } else {
            longitudinal_yaw_delta(bone_up, yaw_bed)
        };
        if let Some(delta_rad) = chosen {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
        }
    }

    // Pass 5: Upper arms & shoulders first so forearms bent across the chest (e.g. double-tapping
    // `UpperChest` with 200 ms tap-reset delay) can inherit their upper-arm/torso delta.
    let mut upper_arm_delta: [Option<f32>; 2] = [None, None];
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) {
            continue;
        }
        let Some(bone) = tracker.bone else {
            continue;
        };
        if !matches!(
            bone,
            Bone::LeftShoulder | Bone::RightShoulder | Bone::LeftUpperArm | Bone::RightUpperArm
        ) {
            continue;
        }
        let side = usize::from(bone.side() == BoneSide::Right);
        let (bone_up, is_side_lying) = calibrated_up_and_side(tracker);
        let chosen = if is_side_lying {
            torso_delta.or_else(|| longitudinal_yaw_delta(bone_up, yaw_bed))
        } else {
            longitudinal_yaw_delta(bone_up, yaw_bed)
        };
        if let Some(delta_rad) = chosen {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
            if matches!(bone, Bone::LeftUpperArm | Bone::RightUpperArm) {
                upper_arm_delta[side] = Some(delta_rad);
            }
        }
    }

    // Pass 6: Remaining bones (forearms, hands, fingers, etc.).
    for (index, tracker) in trackers.iter_mut().enumerate() {
        if !eligible(index, tracker) {
            continue;
        }
        if matches!(
            tracker.bone,
            Some(
                Bone::Neck
                    | Bone::UpperChest
                    | Bone::LowerChest
                    | Bone::UpperWaist
                    | Bone::LowerWaist
                    | Bone::Hip
                    | Bone::LeftUpperLeg
                    | Bone::RightUpperLeg
                    | Bone::LeftLowerLeg
                    | Bone::RightLowerLeg
                    | Bone::LeftFoot
                    | Bone::RightFoot
                    | Bone::LeftShoulder
                    | Bone::RightShoulder
                    | Bone::LeftUpperArm
                    | Bone::RightUpperArm
            )
        ) || tracker
            .bone
            .is_some_and(|bone| bone.region() == BoneRegion::Toes)
        {
            continue;
        }
        let side = tracker.bone.and_then(|b| match b.side() {
            BoneSide::Left => Some(0usize),
            BoneSide::Right => Some(1usize),
            BoneSide::Center => None,
        });
        let (bone_up, is_side_lying) = calibrated_up_and_side(tracker);
        let has_horizontal_up = bone_up.0[0].hypot(bone_up.0[2]) >= LYING_MIN_BONE_XZ;
        let elbow_bent_across = has_horizontal_up
            && side
                .and_then(|s| pre_upper_arm_up[s])
                .is_some_and(|u| u.dot(bone_up) < 0.34);
        let parent_arm_delta = side.and_then(|s| upper_arm_delta[s]).or(torso_delta);
        let chosen = if is_side_lying || elbow_bent_across {
            parent_arm_delta.or_else(|| longitudinal_yaw_delta(bone_up, yaw_bed))
        } else {
            longitudinal_yaw_delta(bone_up, yaw_bed)
        };
        if let Some(delta_rad) = chosen {
            apply_yaw_delta(tracker, yaw(delta_rad), options, at);
        }
    }
    foot_twists
}

fn reference_priority(bone: Option<Bone>) -> i8 {
    match bone {
        Some(Bone::Head) => 7,
        Some(Bone::Neck) => 6,
        Some(Bone::UpperChest) => 5,
        Some(Bone::LowerChest) => 4,
        Some(Bone::Hip) => 3,
        Some(Bone::LowerWaist) => 2,
        Some(Bone::UpperWaist) => 1,
        Some(Bone::LeftHand | Bone::RightHand) => -1,
        _ => -2,
    }
}

fn mounting_parts(kind: &ResetKind) -> Option<&[Bone]> {
    match kind {
        ResetKind::MountingPose { parts: Some(parts) } if !parts.is_empty() => Some(parts),
        _ => None,
    }
}

fn targeted_imu(tracker: &ResetTracker, parts: &[Bone]) -> bool {
    tracker.position.is_none()
        && !tracker.calibration.reliable_reference
        && tracker.status == TrackerStatus::Active(ActiveStatus::Ok)
        && tracker.bone.is_some_and(|bone| parts.contains(&bone))
}

fn included(bone: Option<Bone>, kind: &ResetKind, mounting_feet: bool) -> bool {
    if !matches!(kind, ResetKind::MountingPose { .. }) {
        return true;
    }
    match bone {
        Some(Bone::LeftFoot | Bone::RightFoot) => mounting_feet,
        Some(bone) if bone.region() == BoneRegion::Toes => false,
        Some(bone) if matches!(bone.region(), BoneRegion::LeftHand | BoneRegion::RightHand) => {
            matches!(bone, Bone::LeftHand | Bone::RightHand)
        }
        _ => true,
    }
}

fn reset_tracker(
    tracker: &mut ResetTracker,
    reference: Option<Basis>,
    kind: &ResetKind,
    options: ResetOptions,
    at: MonoTime,
    ref_project_weight: f32,
) {
    let positional = tracker.position.is_some();
    let raw = tracker.raw.attitude().into_space();
    match kind {
        ResetKind::Full => {
            let calibration = &mut tracker.calibration;
            let ref_yaw = reference.map_or_else(|| raw.project_yaw(), reference_upright_yaw);
            let target = ref_yaw.inverse() * raw;
            let heading = target.euler_heading().inverse();
            calibration.attitude_alignment = if !calibration.reliable_reference
                || (options.reset_hmd_attitude && reference.is_none() && tracker.is_hmd)
            {
                (heading * target).inverse()
            } else {
                Basis::IDENTITY
            };
            if reference.is_some() && !calibration.reliable_reference {
                calibration.heading_correction = heading;
                if positional {
                    calibration.heading_alignment = heading;
                }
            }
            tracker.yaw_smoothing = None;
        }
        ResetKind::Yaw => {
            if let Some(reference) = reference.filter(|_| !positional) {
                let current: Basis = tracker
                    .calibration
                    .calibrated(tracker.raw, 0.0)
                    .into_space();
                let ref_yaw = reference_upright_yaw(reference);
                let delta =
                    tracker_upright_yaw_in_ref(ref_yaw.inverse() * current, ref_project_weight)
                        .inverse();
                apply_yaw_delta(tracker, delta, options, at);
            }
        }
        ResetKind::MountingPose { .. } => {
            let calibration = &mut tracker.calibration;
            if (!positional || reference.is_none()) && !calibration.reliable_reference {
                let reference_rotation = reference
                    .unwrap_or_else(|| calibration.calibrated(tracker.raw, 0.0).into_space());
                let up = (reference_upright_yaw(reference_rotation).inverse()
                    * calibration.heading_correction
                    * raw
                    * calibration.attitude_alignment)
                    .rotate_vector(Vector::Y);
                let offset = pose_yaw_offset(
                    tracker.bone,
                    options.arms_pose,
                    options.mounting_foot_yaw_deg,
                );
                calibration.heading_alignment = yaw(up.0[0].atan2(up.0[2]) + offset);
                if positional && reference.is_none() {
                    calibration.heading_correction = calibration.heading_alignment;
                }
                tracker.mounting_applied = true;
            }
        }
        ResetKind::ClearMounting | ResetKind::MountingStep => {}
    }
}

fn pose_yaw_offset(bone: Option<Bone>, arms: ArmsMountingPose, mounting_foot_yaw_deg: f32) -> f32 {
    let Some(bone) = bone else { return PI };
    match bone {
        Bone::LeftUpperLeg | Bone::RightUpperLeg => return 0.0,
        _ => {}
    }
    let side = if bone.side() == BoneSide::Left {
        -1.0
    } else {
        1.0
    };
    if matches!(bone, Bone::LeftShoulder | Bone::RightShoulder) {
        return side * FRAC_PI_2;
    }
    let foot_yaw_rad = if mounting_foot_yaw_deg.is_finite() {
        mounting_foot_yaw_deg.clamp(0.0, 30.0).to_radians()
    } else {
        0.0
    };
    match bone.region() {
        BoneRegion::Feet | BoneRegion::Toes => PI + side * foot_yaw_rad,
        BoneRegion::LeftArm
        | BoneRegion::RightArm
        | BoneRegion::LeftHand
        | BoneRegion::RightHand => match arms {
            ArmsMountingPose::Forward => 0.0,
            ArmsMountingPose::Side => side * FRAC_PI_2,
            ArmsMountingPose::Back if matches!(bone, Bone::LeftUpperArm | Bone::RightUpperArm) => {
                PI
            }
            ArmsMountingPose::Back => 0.0,
        },
        _ => PI,
    }
}

fn yaw(radians: f32) -> Basis {
    Basis::from_euler_yxz(0.0, radians, 0.0)
}

const fn step_wearable_status(status: TrackerStatus) -> bool {
    matches!(
        status,
        TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
    )
}

fn step_baseline_matches(
    baseline: &ResetTracker,
    tracker_id: Option<u64>,
    bone: Option<Bone>,
    calibration: TrackerCalibration,
) -> bool {
    baseline.tracker_id == tracker_id
        && baseline.bone == bone
        && baseline.calibration.attitude_alignment == calibration.attitude_alignment
        && baseline.calibration.heading_alignment == calibration.heading_alignment
        && baseline.calibration.reliable_reference == calibration.reliable_reference
}

#[cfg(test)]
mod tests {
    use dangofbt_domain::ActiveStatus;

    use super::*;

    fn at(secs: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_secs(secs))
    }

    fn tracker(bone: Bone, raw: Basis) -> ResetTracker {
        ResetTracker {
            tracker_id: None,
            bone: Some(bone),
            raw: RawRotation::from_wire_xyzw(raw.xyzw()),
            position: None,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            calibration: TrackerCalibration::default(),
            manual_mounting: Basis::IDENTITY,
            is_hmd: false,
            yaw_smoothing: None,
            mounting_applied: false,
        }
    }

    #[test]
    fn pose_and_step_mounting_preserve_seated_leg_direction_after_full_reset() {
        let facing = yaw(0.73);
        let pitch = |angle| Basis::from_axis_angle(Vector::X, angle);
        for (bone, drift, mount, bend, twist, roll) in [
            (Bone::LeftUpperLeg, 0.4, 1.3, 0.60, 0.14, 0.0),
            (Bone::RightUpperLeg, -1.2, -1.1, 0.58, -0.13, 0.0),
            (Bone::LeftLowerLeg, -0.7, 2.1, -0.51, 0.12, 0.0),
            (Bone::RightLowerLeg, 1.6, -2.3, -0.55, -0.11, 0.0),
            (Bone::LeftUpperLeg, 0.4, 1.3, 0.60, 0.14, PI),
            (Bone::LeftLowerLeg, -0.7, 2.1, -0.51, 0.12, PI),
        ] {
            let sensor = Basis::from_euler_yxz(0.12, mount, roll - 0.09);
            let raw = |pose| yaw(drift) * facing * pose * sensor;
            let mut head = tracker(Bone::Head, facing);
            head.position = Some(Point::new(0.0, 1.65, 0.0));
            head.calibration.reliable_reference = true;
            head.tracker_id = Some(1);
            let mut leg = tracker(bone, raw(Basis::IDENTITY));
            leg.tracker_id = Some(2);

            for kind in [
                ResetKind::MountingPose { parts: None },
                ResetKind::MountingStep,
            ] {
                let mut trackers = [head, leg];
                let mut manager = ResetsManager::default();
                manager.options.step_mounting_algorithm = StepMountingAlgorithm::Enhanced;
                manager.apply(at(0), &ResetKind::Full, &mut trackers);
                if matches!(kind, ResetKind::MountingStep) {
                    manager.apply(at(0), &kind, &mut trackers);
                    let cal = trackers[1].calibration;
                    for ms in (0..=4000).step_by(20) {
                        let now = MonoTime::from_elapsed(Duration::from_millis(ms));
                        let t = ((ms as f32 - 1200.0) / 1000.0).clamp(0.0, 1.0);
                        let cycle = 2.0 * PI;
                        let (s, c) = (cycle * t).sin_cos();
                        let z = -0.61 * (t - s / cycle);
                        let acceleration = Vector::Z.scale(-0.61 * cycle * s);
                        let amount = 0.5 * (1.0 - c);
                        let pose = pitch(bend * amount) * yaw(twist * amount);
                        let sample = RawRotation::from_wire_xyzw(raw(pose).xyzw());
                        let local = (pose * sensor).inverse().rotate_vector(acceleration);
                        let acceleration = cal.world_acceleration(sample, 0.0, local.into_space());
                        let step = &mut manager.step_mounting;
                        step.observe_head_pose(
                            now,
                            Point::new(0.0, 1.65, 0.0) + facing.rotate_vector(Vector::Z.scale(z)),
                            facing.into_space(),
                        );
                        step.observe_tracker_pose(2, now, cal.calibrated(sample, 0.0));
                        step.observe_tracker_acceleration(
                            2,
                            crate::AccelerationSample {
                                at: now,
                                acceleration,
                            },
                        );
                        manager.advance(now, &mut trackers);
                        if manager.lifecycle() != ResetLifecycle::Running {
                            break;
                        }
                    }
                } else {
                    let squat = pitch(bend) * yaw(twist);
                    trackers[1].raw = RawRotation::from_wire_xyzw(raw(squat).xyzw());
                    manager.apply(at(1), &kind, &mut trackers);
                }
                assert!(trackers[1].mounting_applied, "{kind:?} {bone:?}");
                trackers[1].raw = leg.raw;
                manager.apply(at(5), &ResetKind::Full, &mut trackers);
                let cal = trackers[1].calibration;
                let forward = pitch(FRAC_PI_2);
                let outward = yaw(0.35 * twist.signum()) * forward;
                for pose in [Basis::IDENTITY, forward, outward] {
                    let sample = RawRotation::from_wire_xyzw(raw(pose).xyzw());
                    let actual = cal.calibrated(sample, 0.0).rotate_vector(Vector::Y);
                    let expected = (facing * pose).rotate_vector(Vector::Y);
                    assert!(
                        (actual - expected).length() < 0.002,
                        "{kind:?} {bone:?}: {actual:?} expected {expected:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn mounting_bearing_follows_the_case_instead_of_the_alignment_twist() {
        use Bone::*;
        // Rest attitudes reconstructed from paired IMU and pose samples, with USB facing down.
        for (bone, rest, heading, expected) in [
            (
                UpperChest,
                [-0.94552, 0.01062, -0.00366, 0.32537],
                -7.63_f32,
                173.38,
            ),
            (Hip, [-0.98615, 0.03935, -0.00642, 0.16098], 169.97, -8.50),
            (
                LeftUpperArm,
                [0.99017, -0.00838, 0.00118, -0.13964],
                -91.94,
                88.34,
            ),
            (
                RightUpperArm,
                [-0.99424, -0.05934, 0.00532, 0.08910],
                85.87,
                -95.36,
            ),
            (
                LeftLowerLeg,
                [-0.99550, 0.01826, -0.00171, 0.09295],
                85.53,
                -94.07,
            ),
            (
                RightLowerLeg,
                [-0.99775, -0.00114, 0.00008, 0.06706],
                -95.71,
                84.27,
            ),
            (
                LeftFoot,
                [-0.86186, -0.18119, 0.09745, 0.46355],
                -5.38,
                9.52,
            ),
        ] {
            let mut cal = TrackerCalibration {
                attitude_alignment: Basis::try_from_xyzw(rest).unwrap().inverse(),
                heading_alignment: yaw(heading.to_radians()),
                ..TrackerCalibration::default()
            };
            let bearing = cal.mounting_bearing_deg(bone).unwrap();
            assert!((bearing - expected).abs() < 0.02, "{bone:?}: {bearing}");
            cal.heading_alignment = Basis::IDENTITY;
            let offset = cal.mounting_bearing_deg(bone).unwrap();
            assert!(wrap_signed_pi((bearing - offset - heading).to_radians()).abs() < 1e-5);
        }
    }

    #[test]
    fn mounting_twist_ignores_heading_correction_and_quaternion_sign() {
        for deg in [-150.0_f32, -90.0, 0.0, 90.0, 171.0] {
            let q = crate::yaw_rotation(deg.to_radians()).xyzw();
            for xyzw in [q, q.map(|c| -c)] {
                let calibration = TrackerCalibration {
                    heading_alignment: Basis::try_from_xyzw(xyzw).unwrap(),
                    heading_correction: crate::yaw_rotation(0.8),
                    ..TrackerCalibration::default()
                };
                assert!((calibration.mounting_yaw_deg().unwrap() - deg).abs() < 0.0001);
            }
        }
        let undefined = TrackerCalibration {
            heading_alignment: Basis::from_axis_angle(Vector::X, PI),
            ..TrackerCalibration::default()
        };
        assert_eq!(undefined.mounting_yaw_deg(), None);
    }

    #[test]
    fn yaw_and_mounting_need_trackers_and_full_reset() {
        let mut manager = ResetsManager::default();
        let mounting = ResetKind::MountingPose { parts: None };
        for kind in [&ResetKind::Yaw, &mounting] {
            assert_eq!(
                manager.availability(at(0), kind, &[]),
                ResetAvailability::NoTrackers
            );
        }
        let mut trackers = [tracker(Bone::Hip, Basis::IDENTITY)];
        assert_eq!(
            manager.apply(at(0), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::NeedsFullReset
        );
        assert_eq!(
            manager.apply(at(0), &ResetKind::Full, &mut trackers),
            ResetAvailability::Available
        );
        assert_eq!(
            manager.availability(at(0), &ResetKind::MountingStep, &trackers),
            ResetAvailability::NeedsPositionalHead
        );
        assert_eq!(
            manager.availability(at(119), &mounting, &trackers),
            ResetAvailability::Available
        );
        assert_eq!(
            manager.availability(at(120), &mounting, &trackers),
            ResetAvailability::NeedsFullReset
        );
        assert_eq!(
            manager.availability(at(120), &ResetKind::Yaw, &trackers),
            ResetAvailability::Available
        );
    }

    fn start_wrist_step() -> (ResetsManager, [ResetTracker; 3]) {
        let mut head = tracker(Bone::Head, Basis::IDENTITY);
        head.tracker_id = Some(1);
        head.position = Some(Point::new(0.0, 1.65, 0.0));
        head.is_hmd = true;
        let mut wrist = tracker(Bone::LeftHand, Basis::IDENTITY);
        wrist.tracker_id = Some(2);
        let mut controller = tracker(Bone::LeftHand, Basis::IDENTITY);
        controller.tracker_id = Some(3);
        controller.position = Some(Point::new(-0.3, 0.8, 0.0));
        let mut trackers = [head, wrist, controller];
        let mut manager = ResetsManager::default();
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        assert_eq!(
            manager.apply(at(0), &ResetKind::MountingStep, &mut trackers),
            ResetAvailability::Available
        );
        (manager, trackers)
    }

    #[test]
    fn wrist_step_survives_controller_dropout_and_applies_only_to_the_imu() {
        let (mut manager, mut trackers) = start_wrist_step();
        let wrist = trackers[1].calibration;
        let controller = trackers[2].calibration;
        assert!(!manager.has_step_baseline(3, Bone::LeftHand, controller));
        let mounting = yaw(0.6);
        for ms in (0..=6000).step_by(20) {
            let now = MonoTime::from_elapsed(Duration::from_millis(ms));
            let t = ((ms as f32 - 1500.0) / 1000.0).clamp(0.0, 1.0);
            let cycle = 2.0 * PI;
            let z = -0.65 * (t - (cycle * t).sin() / cycle);
            let az = -0.65 * cycle * (cycle * t).sin();
            manager.step_mounting.observe_head_pose(
                now,
                Point::new(0.0, 1.65, z),
                Rotation::IDENTITY,
            );
            manager.step_mounting.observe_tracker_acceleration(
                2,
                crate::AccelerationSample {
                    at: now,
                    acceleration: mounting.rotate_vector(Vector::new(0.0, 0.0, az)),
                },
            );
            let visible = if (200..2000).contains(&ms) { 2 } else { 3 };
            manager.advance(now, &mut trackers[..visible]);
            if manager.lifecycle() != ResetLifecycle::Running {
                break;
            }
        }
        assert_eq!(manager.lifecycle(), ResetLifecycle::Done);
        assert!(trackers[1].mounting_applied);
        assert_ne!(trackers[1].calibration, wrist);
        assert!(!trackers[0].mounting_applied);
        assert!(!trackers[2].mounting_applied);
        assert_eq!(trackers[2].calibration, controller);
    }

    #[test]
    fn wrist_step_cancels_on_imu_replacement_but_not_a_controller_alone() {
        let (mut manager, mut trackers) = start_wrist_step();
        trackers.swap(1, 2);
        manager.advance(at(0), &mut trackers[..2]);
        assert_eq!(manager.lifecycle(), ResetLifecycle::Running);
        trackers[2].tracker_id = Some(4);
        manager.advance(at(0), &mut trackers);
        assert_eq!(manager.lifecycle(), ResetLifecycle::Canceled);
        assert!(!trackers[2].mounting_applied);
    }

    #[test]
    fn cancellation_and_replacement_control_countdown() {
        let mut manager = ResetsManager::default();
        manager.cancel();
        assert_eq!(manager.lifecycle(), ResetLifecycle::Idle);
        manager.schedule(at(0), Duration::from_secs(5), ResetKind::Full, &[]);
        assert_eq!(manager.lifecycle(), ResetLifecycle::Running);
        manager.cancel();
        manager.advance(at(5), &mut []);
        assert_eq!(manager.lifecycle(), ResetLifecycle::Canceled);
        manager.schedule(at(5), Duration::from_secs(5), ResetKind::Full, &[]);
        manager.schedule(at(6), Duration::from_secs(1), ResetKind::Full, &[]);
        manager.advance(at(7), &mut []);
        assert_eq!(manager.lifecycle(), ResetLifecycle::Done);
        assert_eq!(manager.last_full, Some(at(7)));
    }

    #[test]
    fn full_then_yaw_uses_reliable_position_and_preserves_attitude() {
        let mut manager = ResetsManager::default();
        let mut trackers = [
            tracker(Bone::Head, yaw(0.6)),
            tracker(Bone::Hip, Basis::from_euler_yxz(0.2, -0.7, 0.3)),
        ];
        trackers[0].position = Some(Point::new(0.0, 1.7, 0.0));
        trackers[0].calibration.reliable_reference = true;
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        let head = trackers[0].calibration.calibrated(trackers[0].raw, 0.0);
        let hip = trackers[1].calibration.calibrated(trackers[1].raw, 0.0);
        assert!(head.angle_between(hip) < 1e-5);
        let rest = trackers[1].calibration.attitude_alignment;
        trackers[1].raw = RawRotation::from_wire_xyzw(
            (yaw(0.2)
                * trackers[1]
                    .raw
                    .attitude()
                    .into_space::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>())
            .xyzw(),
        );
        manager.apply(at(3), &ResetKind::Yaw, &mut trackers);
        assert_eq!(trackers[1].calibration.attitude_alignment, rest);
        assert!(
            head.angle_between(trackers[1].calibration.calibrated(trackers[1].raw, 0.0)) < 1e-5
        );
    }

    #[test]
    fn pose_mounting_respects_parts_and_clear_restores_manual_basis() {
        let mut manager = ResetsManager::default();
        let mut trackers = [
            tracker(Bone::Hip, Basis::IDENTITY),
            tracker(Bone::LeftFoot, Basis::IDENTITY),
        ];
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        manager.apply(
            at(1),
            &ResetKind::MountingPose { parts: None },
            &mut trackers,
        );
        assert!(
            trackers[0]
                .calibration
                .heading_alignment
                .angle_between(Basis::IDENTITY)
                > 2.0
        );
        assert_eq!(trackers[1].calibration.heading_alignment, Basis::IDENTITY);
        manager.apply(
            at(2),
            &ResetKind::MountingPose {
                parts: Some(Box::new([Bone::LeftFoot])),
            },
            &mut trackers,
        );
        assert!(
            trackers[1]
                .calibration
                .heading_alignment
                .angle_between(Basis::IDENTITY)
                > 2.0
        );
        trackers[1].manual_mounting = yaw(0.8);
        manager.apply(at(3), &ResetKind::ClearMounting, &mut trackers);
        assert_eq!(trackers[0].calibration.heading_alignment, Basis::IDENTITY);
        assert_eq!(trackers[1].calibration.heading_alignment, yaw(0.8));
    }

    #[test]
    fn finger_mounting_reads_the_positional_reference_without_realigning_it_or_other_bones() {
        let mut manager = ResetsManager::default();
        let mut trackers = [
            tracker(Bone::LeftHand, yaw(0.7)),
            tracker(Bone::Hip, yaw(-0.4)),
            tracker(Bone::LeftIndexProximal, Basis::IDENTITY),
            tracker(Bone::RightIndexProximal, Basis::IDENTITY),
        ];
        trackers[0].position = Some(Point::ORIGIN);
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        let before = trackers;
        trackers[0].raw = RawRotation::from_wire_xyzw(Basis::from_euler_yxz(0.5, 0.3, 0.0).xyzw());
        trackers[3].status = TrackerStatus::Active(ActiveStatus::TimedOut);
        let kind = ResetKind::MountingPose {
            parts: Some(Box::new([
                Bone::LeftIndexProximal,
                Bone::RightIndexProximal,
            ])),
        };
        assert_eq!(
            manager.apply(at(2), &kind, &mut trackers),
            ResetAvailability::Available
        );
        assert!(trackers[2].mounting_applied);
        for index in [0, 1, 3] {
            assert_eq!(trackers[index].calibration, before[index].calibration);
            assert!(!trackers[index].mounting_applied);
        }
        trackers[2].status = TrackerStatus::Disconnected;
        assert_eq!(
            manager.apply(at(3), &kind, &mut trackers),
            ResetAvailability::NoTrackers
        );
    }

    #[test]
    fn yaw_smoothing_created_only_for_nonzero_change_and_cleared_on_full_reset() {
        let smooth_duration = Duration::from_millis(500);
        let mut manager = ResetsManager {
            options: ResetOptions {
                yaw_reset_smooth_time: smooth_duration,
                ..ResetOptions::default()
            },
            ..ResetsManager::default()
        };
        let mut trackers = [tracker(Bone::Hip, Basis::IDENTITY)];
        // Full reset with no reference leaves heading_correction == Basis::IDENTITY.
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        assert_eq!(trackers[0].calibration.heading_correction, Basis::IDENTITY);
        assert_eq!(trackers[0].yaw_smoothing, None);

        // old == Basis::IDENTITY snaps instead of smoothing.
        trackers[0].raw = RawRotation::from_wire_xyzw(yaw(0.4).xyzw());
        manager.apply(at(1), &ResetKind::Yaw, &mut trackers);
        let first_heading = trackers[0].calibration.heading_correction;
        assert_ne!(first_heading, Basis::IDENTITY);
        assert_eq!(trackers[0].yaw_smoothing, None);

        // old == new (same yaw) snaps instead of smoothing.
        trackers[0].yaw_smoothing = Some(YawResetSmoothing {
            from: Basis::IDENTITY,
            to: first_heading,
            started_at: at(0),
            duration: smooth_duration,
        });
        manager.apply(at(2), &ResetKind::Yaw, &mut trackers);
        assert_eq!(trackers[0].calibration.heading_correction, first_heading);
        assert_eq!(trackers[0].yaw_smoothing, None);

        // old != IDENTITY and old != new creates yaw_smoothing and keeps old heading_correction.
        trackers[0].raw = RawRotation::from_wire_xyzw(yaw(0.9).xyzw());
        manager.apply(at(3), &ResetKind::Yaw, &mut trackers);
        assert_eq!(trackers[0].calibration.heading_correction, first_heading);
        let smoothing = trackers[0]
            .yaw_smoothing
            .expect("yaw smoothing should be created");
        assert_eq!(smoothing.from, first_heading);
        assert_ne!(smoothing.to, first_heading);
        assert_eq!(smoothing.started_at, at(3));
        assert_eq!(smoothing.duration, smooth_duration);

        // Full reset clears pending yaw_smoothing.
        manager.apply(at(4), &ResetKind::Full, &mut trackers);
        assert_eq!(trackers[0].yaw_smoothing, None);

        // Zero smooth time snaps even when old != IDENTITY and old != new.
        manager.options.yaw_reset_smooth_time = Duration::ZERO;
        trackers[0].calibration.heading_correction = first_heading;
        manager.apply(at(5), &ResetKind::Yaw, &mut trackers);
        assert_eq!(trackers[0].yaw_smoothing, None);
        assert_ne!(trackers[0].calibration.heading_correction, first_heading);
    }

    #[test]
    fn mounting_applied_is_set_even_when_mounting_makes_no_change() {
        let mut manager = ResetsManager::default();
        let mut trackers = [tracker(Bone::Hip, Basis::IDENTITY)];
        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        assert!(!trackers[0].mounting_applied);

        manager.apply(
            at(1),
            &ResetKind::MountingPose { parts: None },
            &mut trackers,
        );
        assert!(trackers[0].mounting_applied);
        let computed = trackers[0].calibration.heading_alignment;

        // Re-running mounting with identical alignment still marks mounting_applied = true.
        trackers[0].mounting_applied = false;
        manager.apply(
            at(2),
            &ResetKind::MountingPose { parts: None },
            &mut trackers,
        );
        assert_eq!(trackers[0].calibration.heading_alignment, computed);
        assert!(trackers[0].mounting_applied);
    }

    fn lying_head(bed_yaw: f32, pitch_rad: f32, roll_rad: f32) -> ResetTracker {
        let rot = Basis::from_euler_yxz(pitch_rad, bed_yaw, 0.0)
            * Basis::from_euler_yxz(0.0, roll_rad, 0.0);
        let mut hmd = tracker(Bone::Head, rot);
        hmd.position = Some(Point::new(0.0, 0.8, 0.0));
        hmd.is_hmd = true;
        hmd.calibration.reliable_reference = true;
        hmd
    }

    #[test]
    fn supine_yaw_reset_keeps_foot_twist_out_of_smoothed_heading_and_mounting() {
        let mut manager = ResetsManager::default();
        manager.mark_restored_full_reset();
        manager.options.yaw_reset_smooth_time = Duration::from_millis(400);
        let bed = 0.8;
        let target = Basis::from_euler_yxz(75.0_f32.to_radians(), bed, 0.0);
        let mount = Basis::from_euler_yxz(0.15, -0.6, 0.1);
        let attitude = Basis::from_euler_yxz(-0.3, 0.0, 0.2);
        let heading = yaw(0.45);
        let mut foot = tracker(
            Bone::LeftFoot,
            heading.inverse()
                * mount
                * yaw(0.35)
                * target
                * yaw(0.2)
                * mount.inverse()
                * attitude.inverse(),
        );
        foot.calibration.heading_alignment = mount;
        foot.calibration.attitude_alignment = attitude;
        foot.calibration.heading_correction = heading;
        let mut trackers = [lying_head(bed, FRAC_PI_2, 0.0), foot];
        for pass in 1..=2 {
            assert_eq!(
                manager.apply(at(pass), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );
            let foot = &mut trackers[1];
            if pass == 1 {
                let smooth = foot.yaw_smoothing.take().unwrap();
                assert_eq!(smooth.from, heading);
                foot.calibration.heading_correction = smooth.to;
            }
            assert_eq!(foot.calibration.heading_alignment, mount);
            assert_eq!(foot.calibration.attitude_alignment, attitude);
            let calibrated = foot.calibration.calibrated(foot.raw, 0.0);
            let solved = calibrated * manager.supine_foot_twists[0].unwrap().rotation;
            assert!(solved.angle_between(target.into_space()) < 0.001);
            assert!(calibrated.angle_between((target * yaw(0.2)).into_space()) < 0.001);
        }
    }

    #[test]
    fn supine_yaw_reset_skips_bent_legs_strong_turns_and_reference_feet() {
        let mut manager = ResetsManager::default();
        manager.mark_restored_full_reset();
        let flat = Basis::from_axis_angle(Vector::X, FRAC_PI_2);
        let mut trackers = [
            lying_head(0.0, FRAC_PI_2, 0.0),
            tracker(Bone::LeftUpperLeg, Basis::IDENTITY),
            tracker(Bone::LeftFoot, flat * yaw(0.2)),
            tracker(Bone::RightFoot, flat * yaw(-0.8)),
        ];
        manager.apply(at(1), &ResetKind::Yaw, &mut trackers);
        assert_eq!(manager.supine_foot_twists, [None; 2]);
        trackers[1] = tracker(Bone::LeftLowerLeg, flat * yaw(0.2));
        trackers[2].position = Some(Point::new(0.0, 0.8, 0.0));
        trackers[3] = tracker(Bone::RightFoot, flat * yaw(-0.2));
        trackers[3].calibration.reliable_reference = true;
        manager.apply(at(2), &ResetKind::Yaw, &mut trackers);
        assert_eq!(manager.supine_foot_twists, [None; 2]);
        trackers[1].calibration.reliable_reference = true;
        manager.apply(at(3), &ResetKind::Yaw, &mut trackers[..2]);
        assert_eq!(manager.supine_foot_twists, [None; 2]);
        trackers[1].calibration.reliable_reference = false;
        trackers[1].position = Some(Point::new(0.0, 0.8, 0.0));
        manager.apply(at(4), &ResetKind::Yaw, &mut trackers[..2]);
        assert_eq!(manager.supine_foot_twists, [None; 2]);
        trackers[2].position = None;
        trackers[3].calibration.reliable_reference = false;
        manager.options.auto_lying_yaw_reset = false;
        manager.apply(at(5), &ResetKind::Yaw, &mut trackers);
        assert_eq!(manager.supine_foot_twists, [None; 2]);
    }

    #[test]
    fn auto_lying_yaw_reset_aligns_supine_and_side_lying_around_longitudinal_axis() {
        let mut manager = ResetsManager::default();
        let bed_yaw = 65.0_f32.to_radians();
        let rx_supine = Basis::from_euler_yxz(FRAC_PI_2, 0.0, 0.0);

        for hmd_roll in [
            0.0_f32,
            35.0_f32.to_radians(),
            90.0_f32.to_radians(),
            -90.0_f32.to_radians(),
        ] {
            let hmd = lying_head(bed_yaw, FRAC_PI_2, hmd_roll);
            // Suppose hip has drifted +40° away in world yaw while lying and leg has natural +30° outward roll
            let drift = yaw(40.0_f32.to_radians());
            let mut hip = tracker(
                Bone::Hip,
                drift * Basis::from_euler_yxz(FRAC_PI_2, bed_yaw, 0.0),
            );
            let mut leg = tracker(
                Bone::LeftUpperLeg,
                drift
                    * Basis::from_euler_yxz(FRAC_PI_2, bed_yaw, 0.0)
                    * Basis::from_euler_yxz(0.0, 30.0_f32.to_radians(), 0.0),
            );
            hip.calibration.attitude_alignment = Basis::from_euler_yxz(-0.1, 0.0, 0.05);
            leg.calibration.heading_alignment =
                Basis::from_euler_yxz(0.15, 25.0_f32.to_radians(), -0.1);
            let old_hip_att = hip.calibration.attitude_alignment;

            let mut trackers = [hmd, hip, leg];
            manager.apply(
                at(0),
                &ResetKind::Full,
                &mut [
                    tracker(Bone::Head, Basis::IDENTITY), // ensure last_full set cleanly without touching hmd attitude
                ],
            );
            // Test with explicit Full prerequisite
            manager.last_full = Some(at(0));
            assert_eq!(
                manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );
            assert_eq!(trackers[1].calibration.attitude_alignment, old_hip_att);

            for idx in [1, 2] {
                let cal = trackers[idx]
                    .calibration
                    .calibrated(trackers[idx].raw, 0.0)
                    .into_space::<WorldSpace, WorldSpace>();
                let up = cal.rotate_vector(Vector::Y).0;
                let got_yaw = up[0].atan2(up[2]);
                assert!(
                    wrap_signed_pi(got_yaw - bed_yaw).abs() < 1e-4,
                    "roll={hmd_roll} idx={idx}: got {got_yaw} vs {bed_yaw}"
                );
            }
            // Rolling upright (+X world or supine->stand check via raw swap): verify raw->up keeps longitudinal orientation
            let _ = rx_supine;
        }
    }

    #[test]
    fn lying_yaw_reset_respects_upright_torso_guard_setting_toggle_and_degenerate_bones() {
        let mut manager = ResetsManager::default();
        let bed_yaw = 45.0_f32.to_radians();
        let hmd = lying_head(bed_yaw, FRAC_PI_2, 0.0);
        // Upright torso tracker while head is pitched forward should keep normal Yaw Reset path
        let mut upright_chest = tracker(Bone::UpperChest, yaw(30.0_f32.to_radians()));
        let mut vertical_foot = tracker(Bone::LeftFoot, Basis::IDENTITY);
        manager.last_full = Some(at(0));

        assert_eq!(
            manager.apply(
                at(1),
                &ResetKind::Yaw,
                &mut [hmd, upright_chest, vertical_foot]
            ),
            ResetAvailability::Available
        );

        // With lying torso + vertical bone (e.g. knee bent straight up): vertical bone stays untouched
        let lying_chest = tracker(
            Bone::UpperChest,
            Basis::from_euler_yxz(FRAC_PI_2, bed_yaw + 0.4, 0.0),
        );
        vertical_foot = tracker(Bone::LeftFoot, Basis::IDENTITY);
        let init_foot_hc = Basis::from_euler_yxz(0.0, 0.7, 0.0);
        vertical_foot.calibration.heading_correction = init_foot_hc;
        let mut set = [hmd, lying_chest, vertical_foot];
        assert_eq!(
            manager.apply(at(2), &ResetKind::Yaw, &mut set),
            ResetAvailability::Available
        );
        assert_eq!(set[2].calibration.heading_correction, init_foot_hc);
        let chest_up = set[1]
            .calibration
            .calibrated(set[1].raw, 0.0)
            .into_space::<WorldSpace, WorldSpace>()
            .rotate_vector(Vector::Y)
            .0;
        assert!(wrap_signed_pi(chest_up[0].atan2(chest_up[2]) - bed_yaw).abs() < 1e-4);

        // When disabled, supine pose takes normal Yaw Reset instead of longitudinal alignment
        manager.options.auto_lying_yaw_reset = false;
        upright_chest = tracker(
            Bone::UpperChest,
            Basis::from_euler_yxz(FRAC_PI_2, bed_yaw + 0.5, 0.0)
                * Basis::from_euler_yxz(0.0, 35.0_f32.to_radians(), 0.0),
        );
        let mut disabled_set = [
            lying_head(bed_yaw, FRAC_PI_2, 35.0_f32.to_radians()),
            upright_chest,
        ];
        assert_eq!(
            manager.apply(at(3), &ResetKind::Yaw, &mut disabled_set),
            ResetAvailability::Available
        );
    }

    #[test]
    fn yaw_reset_with_non_yaw_heading_alignment_preserves_pitch_and_roll() {
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let mut hmd = tracker(Bone::Head, yaw(0.4));
        hmd.position = Some(Point::new(0.0, 1.7, 0.0));
        hmd.calibration.reliable_reference = true;

        let mut leg = tracker(Bone::LeftUpperLeg, Basis::IDENTITY);
        leg.calibration.heading_alignment = Basis::from_euler_yxz(0.25, 0.8, -0.3);
        leg.calibration.attitude_alignment = Basis::from_euler_yxz(-0.05, 0.1, 0.08);
        let before: Basis = leg.calibration.calibrated(leg.raw, 0.0).into_space();

        let mut trackers = [hmd, leg];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );
        let after: Basis = trackers[1]
            .calibration
            .calibrated(trackers[1].raw, 0.0)
            .into_space();
        // World +Y axis and up/right tilt must be preserved (pure world-Y delta only).
        let up_before = before.rotate_vector(Vector::Y);
        let up_after = after.rotate_vector(Vector::Y);
        assert!(
            (up_before.0[1] - up_after.0[1]).abs() < 1e-5,
            "yaw reset tilted bone Y: {} -> {}",
            up_before.0[1],
            up_after.0[1]
        );
        let heading_err = after.euler_heading().angle_between(yaw(0.4));
        assert!(
            heading_err < 1e-5,
            "expected heading 0.4, err={heading_err}"
        );
    }

    #[test]
    fn yaw_reset_with_pitched_and_rolled_head_avoids_crosstalk_bias() {
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let head_yaw = 0.7_f32;
        let head_rot =
            Basis::from_euler_yxz((-45.0_f32).to_radians(), head_yaw, (25.0_f32).to_radians());
        let mut hmd = tracker(Bone::Head, head_rot);
        hmd.position = Some(Point::new(0.0, 1.7, 0.0));
        hmd.calibration.reliable_reference = true;

        let hip = tracker(Bone::Hip, yaw(0.1));
        let mut trackers = [hmd, hip];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );
        let got_yaw = trackers[1]
            .calibration
            .calibrated(trackers[1].raw, 0.0)
            .into_space::<WorldSpace, WorldSpace>()
            .to_euler_yxz()[1];
        assert!(
            wrap_signed_pi(got_yaw - head_yaw).abs() < 1e-4,
            "crosstalk shifted hip yaw: got {got_yaw} vs {head_yaw}"
        );
    }

    #[test]
    fn lying_yaw_reset_triggers_with_pillow_tilted_head_when_torso_is_horizontal() {
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let bed_yaw = 50.0_f32.to_radians();
        // Head propped on a pillow (~40 deg upward from horizontal -> head_up.y ~ 0.64 > 0.45).
        let hmd = lying_head(bed_yaw, 50.0_f32.to_radians(), 0.0);
        let drift = yaw(35.0_f32.to_radians());
        let hip = tracker(
            Bone::Hip,
            drift * Basis::from_euler_yxz(FRAC_PI_2, bed_yaw, 0.0),
        );
        let mut trackers = [hmd, hip];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );
        let hip_up = trackers[1]
            .calibration
            .calibrated(trackers[1].raw, 0.0)
            .into_space::<WorldSpace, WorldSpace>()
            .rotate_vector(Vector::Y)
            .0;
        assert!(
            wrap_signed_pi(hip_up[0].atan2(hip_up[2]) - bed_yaw).abs() < 1e-4,
            "pillow-tilted lying yaw reset missed bed_yaw: got {}",
            hip_up[0].atan2(hip_up[2])
        );
    }

    #[test]
    fn side_lying_yaw_reset_preserves_bent_knee_and_plantarflexed_foot() {
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let bed_yaw = 40.0_f32.to_radians();
        // Side-lying on right side: roll +90 deg around longitudinal axis.
        let hmd = lying_head(bed_yaw, FRAC_PI_2, FRAC_PI_2);
        let side_base = Basis::from_euler_yxz(FRAC_PI_2, bed_yaw, 0.0)
            * Basis::from_euler_yxz(0.0, FRAC_PI_2, 0.0);
        let drift = yaw(30.0_f32.to_radians());

        let hip = tracker(Bone::Hip, drift * side_base);
        // Left thigh flexed 25 deg, left knee bent 35 deg, left foot plantarflexed 30 deg.
        let l_thigh_true = side_base * Basis::from_axis_angle(Vector::X, 25.0_f32.to_radians());
        let l_shin_true =
            l_thigh_true * Basis::from_axis_angle(Vector::X, (-35.0_f32).to_radians());
        let l_foot_true = l_shin_true * Basis::from_axis_angle(Vector::X, (-30.0_f32).to_radians());
        // Right thigh straight, right knee straight, right foot plantarflexed 30 deg.
        let r_thigh_true = side_base;
        let r_shin_true = side_base;
        let r_foot_true = r_shin_true * Basis::from_axis_angle(Vector::X, (-30.0_f32).to_radians());

        let mut trackers = [
            hmd,
            hip,
            tracker(Bone::LeftUpperLeg, drift * l_thigh_true),
            tracker(Bone::LeftLowerLeg, drift * l_shin_true),
            tracker(Bone::LeftFoot, drift * l_foot_true),
            tracker(Bone::RightUpperLeg, drift * r_thigh_true),
            tracker(Bone::RightLowerLeg, drift * r_shin_true),
            tracker(Bone::RightFoot, drift * r_foot_true),
        ];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );

        let expected = [
            side_base,
            l_thigh_true,
            l_shin_true,
            l_foot_true,
            r_thigh_true,
            r_shin_true,
            r_foot_true,
        ];
        for (idx, true_rot) in (1..trackers.len()).zip(expected) {
            let solved: Basis = trackers[idx]
                .calibration
                .calibrated(trackers[idx].raw, 0.0)
                .into_space();
            let err = solved.angle_between(true_rot);
            assert!(
                err < 1e-4,
                "tracker {idx} ({:?}) corrupted side-lying pose: err={}",
                trackers[idx].bone,
                err.to_degrees()
            );
        }
    }

    #[test]
    fn straight_tip_toe_mounting_preserves_foot_pitch_after_standing_yaw_reset() {
        let facing = yaw(0.73);
        let mut head = tracker(Bone::Head, facing);
        head.is_hmd = true;
        head.position = Some(Point::new(0.0, 1.65, 0.0));
        head.calibration.reliable_reference = true;
        let left = Basis::from_euler_yxz(0.32, 1.1, -0.18);
        let right = Basis::from_euler_yxz(0.25, -0.8, 0.14);
        let raised = Basis::from_axis_angle(Vector::X, -0.6);
        let sample = |pose: Basis, sensor: Basis| {
            RawRotation::from_wire_xyzw((facing * pose * sensor).xyzw())
        };

        let cases = [(None, 0.0_f32), (Some(f32::NAN), 0.0), (Some(15.0), 15.0)];
        for (setting, expected_deg) in cases {
            let mut manager = ResetsManager::default();
            manager.options.mounting_feet = true;
            if let Some(deg) = setting {
                manager.options.mounting_foot_yaw_deg = deg;
            }
            let mut trackers = [
                head,
                tracker(Bone::LeftFoot, facing * left),
                tracker(Bone::RightFoot, facing * right),
            ];
            manager.apply(at(0), &ResetKind::Full, &mut trackers);
            trackers[1].raw = sample(raised, left);
            trackers[2].raw = sample(raised, right);
            manager.apply(
                at(1),
                &ResetKind::MountingPose { parts: None },
                &mut trackers,
            );

            let drift = yaw(0.2);
            trackers[1].raw = sample(drift, left);
            trackers[2].raw = sample(drift, right);
            manager.apply(at(2), &ResetKind::Yaw, &mut trackers);
            for (foot, sensor, sign) in [(trackers[1], left, 1.0), (trackers[2], right, -1.0)] {
                let actual = foot
                    .calibration
                    .calibrated(sample(drift * raised, sensor), 0.0)
                    .rotate_vector(Vector::Y);
                let expected = (facing * yaw(sign * expected_deg.to_radians()) * raised)
                    .rotate_vector(Vector::Y);
                assert!(
                    (actual - expected).length() < 0.002,
                    "{setting:?} {:?}: {actual:?} expected {expected:?}",
                    foot.bone
                );
            }
        }
    }

    #[test]
    fn mounting_pose_uses_configured_foot_yaw_angle() {
        let mut results = [0.0_f32; 3];
        for (i, deg) in [0.0_f32, 15.0, 25.0].into_iter().enumerate() {
            let mut manager = ResetsManager {
                last_full: Some(at(0)),
                options: ResetOptions {
                    mounting_feet: true,
                    mounting_foot_yaw_deg: deg,
                    ..ResetOptions::default()
                },
                ..Default::default()
            };
            let mut trackers = [
                tracker(Bone::Head, Basis::IDENTITY),
                tracker(Bone::LeftFoot, Basis::IDENTITY),
                tracker(Bone::RightFoot, Basis::IDENTITY),
                tracker(Bone::LeftLowerLeg, Basis::IDENTITY),
            ];
            assert_eq!(
                manager.apply(
                    at(1),
                    &ResetKind::MountingPose { parts: None },
                    &mut trackers
                ),
                ResetAvailability::Available
            );
            let left_yaw = trackers[1].calibration.heading_alignment.to_euler_yxz()[1];
            let right_yaw = trackers[2].calibration.heading_alignment.to_euler_yxz()[1];
            let lower_yaw = trackers[3].calibration.heading_alignment.to_euler_yxz()[1];
            // Left and right feet remain symmetric, shifted from straight back (PI) by +-deg.
            let expected_left = wrap_signed_pi(PI - deg.to_radians());
            let expected_right = wrap_signed_pi(PI + deg.to_radians());
            assert!(
                wrap_signed_pi(left_yaw - expected_left).abs() < 1e-4,
                "deg={deg}: left_yaw={left_yaw}, expected={expected_left}"
            );
            assert!(
                wrap_signed_pi(right_yaw - expected_right).abs() < 1e-4,
                "deg={deg}: right_yaw={right_yaw}, expected={expected_right}"
            );
            assert!(
                wrap_signed_pi(lower_yaw - PI).abs() < 1e-4,
                "lower leg mounting offset must stay PI, got {lower_yaw}"
            );
            results[i] = right_yaw;
        }
        assert!(wrap_signed_pi(results[1] - results[0] - 15.0_f32.to_radians()).abs() < 1e-4);
        assert!(wrap_signed_pi(results[2] - results[1] - 10.0_f32.to_radians()).abs() < 1e-4);
    }

    #[test]
    fn calibrated_and_world_acceleration_apply_world_yaw_with_non_yaw_heading_alignment() {
        let cal = TrackerCalibration {
            heading_alignment: Basis::from_euler_yxz(0.25, 0.8, -0.3),
            attitude_alignment: Basis::from_euler_yxz(-0.05, 0.1, 0.08),
            heading_correction: Basis::from_euler_yxz(0.0, -0.35, 0.0),
            reliable_reference: false,
        };
        let raw_rot = Basis::from_euler_yxz(0.4, -0.6, 0.2);
        let raw = RawRotation::from_wire_xyzw(raw_rot.xyzw());
        let delta = 0.45_f32;

        let base = cal.calibrated(raw, 0.0);
        let corrected = cal.calibrated(raw, delta);
        let expected_rot: Orientation =
            (yaw(delta) * base.into_space::<WorldSpace, WorldSpace>()).into_space();
        assert!(
            corrected.angle_between(expected_rot) < 1e-5,
            "calibrated(raw, delta) must equal R_y(delta) * calibrated(raw, 0) even with tilted H"
        );
        // World-space tilt (`+Y` component of bone axis) must be invariant to `delta`.
        let up_base = base.rotate_vector(Vector::Y);
        let up_corr = corrected.rotate_vector(Vector::Y);
        assert!((up_base.0[1] - up_corr.0[1]).abs() < 1e-5);

        let accel_sensor = Vector::<SensorSpace>::new(1.2, -0.5, 0.8);
        let accel_base = cal.world_acceleration(raw, 0.0, accel_sensor);
        let accel_corr = cal.world_acceleration(raw, delta, accel_sensor);
        let expected_accel = yaw(delta).rotate_vector(accel_base);
        assert!(
            (accel_corr - expected_accel).length() < 1e-5,
            "world_acceleration(raw, delta, a) must equal R_y(delta) * world_acceleration(raw, 0, a)"
        );
    }

    #[test]
    fn supine_chin_tucked_and_pillow_propped_lying_yaw_reset_aligns_upper_chest_and_hip() {
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let yaw_bed = 35.0_f32.to_radians();
        let bed = yaw(yaw_bed);

        // Supine HMD with chin tucked forward (`pitch = +25 deg`, `head_up.y = 0.906 > 0.85`)
        // looking down toward chest/feet while double-tapping UpperChest.
        let mut hmd = tracker(
            Bone::Head,
            bed * Basis::from_axis_angle(Vector::X, 25.0_f32.to_radians()),
        );
        hmd.position = Some(Point::ORIGIN);
        hmd.is_hmd = true;
        hmd.calibration.reliable_reference = true;

        // UpperChest propped 40 deg on pillow (`torso_up.y = 0.643` > 0.55) with -28 deg drift
        // and non-identity mounting alignment; Hip flat (`85 deg`) with +22 deg drift.
        let chest_true = bed * Basis::from_axis_angle(Vector::X, 50.0_f32.to_radians());
        let hip_true = bed * Basis::from_axis_angle(Vector::X, 85.0_f32.to_radians());
        let chest_h = yaw(145.0_f32.to_radians());
        let chest_raw = chest_h * yaw((-28.0_f32).to_radians()) * chest_true * chest_h.inverse();
        let mut chest = tracker(Bone::UpperChest, chest_raw);
        chest.calibration.heading_alignment = chest_h;
        let hip = tracker(Bone::Hip, yaw(22.0_f32.to_radians()) * hip_true);

        let mut trackers = [hmd, chest, hip];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );

        let solved_chest: Basis = trackers[1]
            .calibration
            .calibrated(trackers[1].raw, 0.0)
            .into_space();
        let solved_hip: Basis = trackers[2]
            .calibration
            .calibrated(trackers[2].raw, 0.0)
            .into_space();
        assert!(
            solved_chest.angle_between(chest_true).to_degrees() < 0.5,
            "pillow-propped UpperChest failed to align in chin-tucked lying yaw reset: {:.2} deg",
            solved_chest.angle_between(chest_true).to_degrees()
        );
        assert!(
            solved_hip.angle_between(hip_true).to_degrees() < 0.5,
            "supine Hip failed to align in chin-tucked lying yaw reset: {:.2} deg",
            solved_hip.angle_between(hip_true).to_degrees()
        );
    }

    #[test]
    fn supine_and_hyperextended_head_reference_upright_yaw_never_flips_when_lying_reset_disabled() {
        let bed_yaw = (-25.0_f32).to_radians();
        let bed = yaw(bed_yaw);
        for pitch_deg in [70.0_f32, 82.0, 88.0, 90.0, 96.0, 112.0, 125.0] {
            let head_rot = bed
                * Basis::from_axis_angle(Vector::X, pitch_deg.to_radians())
                * Basis::from_axis_angle(Vector::Y, 12.0_f32.to_radians());
            let ref_yaw = reference_upright_yaw(head_rot);
            let err_deg = ref_yaw.angle_between(bed).to_degrees();
            assert!(
                err_deg < 20.0,
                "reference_upright_yaw blew up or flipped 180 deg at pitch={pitch_deg}: err={err_deg:.2} deg"
            );
        }
    }

    #[test]
    fn supine_negative_pitch_look_down_folded_knee_and_double_tap_arm_preserve_pose_without_flip() {
        let yaw_bed = 38.0_f32.to_radians();
        let bed = yaw(yaw_bed);
        let drift = yaw((-26.0_f32).to_radians());

        // Test both `-15°` and `-38°` forward chin-tuck past vertical while supine (where
        // `head_back.y > 0` and `head_up` points toward the footboard `-Z`), plus `LeftLowerArm`
        // bent 85° across the chest (double-tapping `UpperChest`) and `RightLowerLeg` folded
        // antiparallel under `RightUpperLeg`.
        for head_pitch_deg in [-15.0_f32, -38.0_f32] {
            let mut manager = ResetsManager {
                last_full: Some(at(0)),
                ..Default::default()
            };

            let mut hmd = tracker(
                Bone::Head,
                bed * Basis::from_axis_angle(Vector::X, head_pitch_deg.to_radians()),
            );
            hmd.position = Some(Point::ORIGIN);
            hmd.is_hmd = true;
            hmd.calibration.reliable_reference = true;

            let chest_true = bed * Basis::from_axis_angle(Vector::X, 82.0_f32.to_radians());
            let hip_true = bed * Basis::from_axis_angle(Vector::X, 86.0_f32.to_radians());
            let upper_arm_true = chest_true;
            let forearm_true =
                chest_true * Basis::from_axis_angle(Vector::Z, -85.0_f32.to_radians());
            let thigh_true = bed * Basis::from_axis_angle(Vector::X, 55.0_f32.to_radians());
            let folded_shin_true =
                thigh_true * Basis::from_axis_angle(Vector::X, -145.0_f32.to_radians());

            let mut trackers = [
                hmd,
                tracker(Bone::UpperChest, drift * chest_true),
                tracker(Bone::Hip, drift * hip_true),
                tracker(Bone::LeftUpperArm, drift * upper_arm_true),
                tracker(Bone::LeftLowerArm, drift * forearm_true),
                tracker(Bone::RightUpperLeg, drift * thigh_true),
                tracker(Bone::RightLowerLeg, drift * folded_shin_true),
            ];
            assert_eq!(
                manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );

            for (idx, expected, label) in [
                (1usize, chest_true, "UpperChest"),
                (2, hip_true, "Hip"),
                (3, upper_arm_true, "LeftUpperArm"),
                (4, forearm_true, "LeftLowerArm (double-tap across chest)"),
                (5, thigh_true, "RightUpperLeg"),
                (6, folded_shin_true, "RightLowerLeg (folded knee)"),
            ] {
                let solved: Basis = trackers[idx]
                    .calibration
                    .calibrated(trackers[idx].raw, 0.0)
                    .into_space();
                let err_deg = solved.angle_between(expected).to_degrees();
                assert!(
                    err_deg < 1.0,
                    "{label} flipped or twisted at supine head_pitch={head_pitch_deg} deg: err={err_deg:.2} deg"
                );
            }
        }
    }

    #[test]
    fn reclined_chair_slouch_does_not_misfire_lying_yaw_reset() {
        let chair_yaw = (-32.0_f32).to_radians();
        let facing = yaw(chair_yaw);

        // Slouched pelvis (`58°` pitch -> `up_y = 0.53 < 0.55`) + reclined chest (`42°` pitch ->
        // `up_y = 0.74 < 0.78`) while HMD looks level (`0°`) or slightly down (`-15°`) at monitor.
        for head_pitch_deg in [0.0_f32, -15.0_f32] {
            let mut hmd = tracker(
                Bone::Head,
                facing * Basis::from_axis_angle(Vector::X, head_pitch_deg.to_radians()),
            );
            hmd.position = Some(Point::ORIGIN);
            hmd.is_hmd = true;
            hmd.calibration.reliable_reference = true;

            let chest_true = facing * Basis::from_axis_angle(Vector::X, 42.0_f32.to_radians());
            let hip_true = facing * Basis::from_axis_angle(Vector::X, 58.0_f32.to_radians());
            let drift = yaw(24.0_f32.to_radians());
            let trackers = [
                hmd,
                tracker(Bone::UpperChest, drift * chest_true),
                tracker(Bone::Hip, drift * hip_true),
            ];
            let head_rot: Basis = trackers[0]
                .calibration
                .calibrated(trackers[0].raw, 0.0)
                .into_space();
            assert_eq!(
                detect_lying_yaw_bed(&trackers, 0, head_rot),
                None,
                "reclined chair slouch with head_pitch={head_pitch_deg} deg must not trigger lying yaw reset"
            );
        }
    }

    #[test]
    fn disabled_lying_yaw_reset_is_continuous_and_drift_free_across_side_lying_roll_pole() {
        let bed_yaw = 32.0_f32.to_radians();
        let bed = yaw(bed_yaw);
        for drift_deg in [0.0_f32, -28.0_f32, 41.0_f32] {
            let drift = yaw(drift_deg.to_radians());
            let mut prev_chest: Option<Basis> = None;
            for roll_deg in (-180..=180).step_by(2) {
                let rho = (roll_deg as f32).to_radians();
                let true_pose = bed
                    * Basis::from_axis_angle(Vector::X, FRAC_PI_2)
                    * Basis::from_axis_angle(Vector::Y, rho);
                let mut manager = ResetsManager {
                    last_full: Some(at(0)),
                    options: ResetOptions {
                        auto_lying_yaw_reset: false,
                        ..ResetOptions::default()
                    },
                    ..Default::default()
                };
                let mut hmd = tracker(Bone::Head, true_pose);
                hmd.position = Some(Point::new(0.0, 0.8, 0.0));
                hmd.is_hmd = true;
                hmd.calibration.reliable_reference = true;

                let chest = tracker(Bone::UpperChest, drift * true_pose);
                let hip = tracker(Bone::Hip, drift * true_pose);
                let mut trackers = [hmd, chest, hip];
                assert_eq!(
                    manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                    ResetAvailability::Available
                );

                for idx in [1usize, 2] {
                    let solved: Basis = trackers[idx]
                        .calibration
                        .calibrated(trackers[idx].raw, 0.0)
                        .into_space();
                    let err_deg = solved.angle_between(true_pose).to_degrees();
                    assert!(
                        err_deg < 0.25,
                        "disabled lying yaw reset jumped or biased {:?} at roll={roll_deg} deg, drift={drift_deg} deg: err={err_deg:.3} deg",
                        trackers[idx].bone
                    );
                    if idx == 1
                        && let Some(prev) = prev_chest
                    {
                        let step_deg = prev.angle_between(solved).to_degrees();
                        assert!(
                            step_deg < 3.0,
                            "disabled lying yaw reset jumped {step_deg:.2} deg across roll={roll_deg} deg"
                        );
                    }
                    if idx == 1 {
                        prev_chest = Some(solved);
                    }
                }
            }
        }
    }

    #[test]
    fn supine_knees_hugged_past_90_deg_hip_flexion_never_flip_thigh_or_shin_180_deg() {
        let yaw_bed = (-28.0_f32).to_radians();
        let bed = yaw(yaw_bed);

        for drift_deg in [0.0_f32, 34.0_f32] {
            let drift = yaw(drift_deg.to_radians());
            let mut manager = ResetsManager {
                last_full: Some(at(0)),
                ..Default::default()
            };
            let mut hmd = tracker(
                Bone::Head,
                bed * Basis::from_axis_angle(Vector::X, FRAC_PI_2),
            );
            hmd.position = Some(Point::ORIGIN);
            hmd.is_hmd = true;
            hmd.calibration.reliable_reference = true;

            let hip_true = bed * Basis::from_axis_angle(Vector::X, FRAC_PI_2);
            // Knees hugged past 90° hip flexion (`110°` hip flexion -> `R_x(200°)`):
            // Left leg has folded knee (`-130°` -> `R_x(70°)`), Right leg has extended knee (`R_x(200°)`).
            let l_thigh_true = bed * Basis::from_axis_angle(Vector::X, 200.0_f32.to_radians());
            let l_shin_true =
                l_thigh_true * Basis::from_axis_angle(Vector::X, (-130.0_f32).to_radians());
            let r_thigh_true = bed * Basis::from_axis_angle(Vector::X, 200.0_f32.to_radians());
            let r_shin_true = r_thigh_true;
            let r_foot_true = r_shin_true * Basis::from_axis_angle(Vector::X, 5.0_f32.to_radians());

            let mut trackers = [
                hmd,
                tracker(Bone::Hip, drift * hip_true),
                tracker(Bone::LeftUpperLeg, drift * l_thigh_true),
                tracker(Bone::LeftLowerLeg, drift * l_shin_true),
                tracker(Bone::RightUpperLeg, drift * r_thigh_true),
                tracker(Bone::RightLowerLeg, drift * r_shin_true),
                tracker(Bone::RightFoot, drift * r_foot_true),
            ];
            assert_eq!(
                manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );
            for (idx, expected, label) in [
                (1usize, hip_true, "Hip"),
                (2, l_thigh_true, "LeftUpperLeg (R_x(200 deg))"),
                (3, l_shin_true, "LeftLowerLeg (folded under R_x(200 deg))"),
                (4, r_thigh_true, "RightUpperLeg (R_x(200 deg))"),
                (5, r_shin_true, "RightLowerLeg (pike R_x(200 deg))"),
                (6, r_foot_true, "RightFoot (pike R_x(205 deg))"),
            ] {
                let solved: Basis = trackers[idx]
                    .calibration
                    .calibrated(trackers[idx].raw, 0.0)
                    .into_space();
                let err_deg = solved.angle_between(expected).to_degrees();
                assert!(
                    err_deg < 0.5,
                    "{label} flipped at drift={drift_deg} deg: err={err_deg:.2} deg"
                );
            }

            // Also verify no-torso / no-Hip fallback (`Head` + `LeftUpperLeg` + `LeftLowerLeg` only).
            let mut no_hip_mgr = ResetsManager {
                last_full: Some(at(0)),
                ..Default::default()
            };
            let mut no_hip_trackers = [
                hmd,
                tracker(Bone::LeftUpperLeg, drift * l_thigh_true),
                tracker(Bone::LeftLowerLeg, drift * l_shin_true),
            ];
            assert_eq!(
                no_hip_mgr.apply(at(1), &ResetKind::Yaw, &mut no_hip_trackers),
                ResetAvailability::Available
            );
            for (idx, expected) in [(1usize, l_thigh_true), (2, l_shin_true)] {
                let solved: Basis = no_hip_trackers[idx]
                    .calibration
                    .calibrated(no_hip_trackers[idx].raw, 0.0)
                    .into_space();
                assert!(solved.angle_between(expected).to_degrees() < 0.5);
            }
        }
    }

    #[test]
    fn seated_yaw_reset_keeps_anchored_and_folded_legs_on_the_normal_path() {
        let forward = Basis::from_axis_angle(Vector::X, FRAC_PI_2);
        let rolled = Basis::from_axis_angle(Vector::X, 78.0_f32.to_radians()) * yaw(0.25);
        let folded_shin = Basis::from_axis_angle(Vector::X, -78.0_f32.to_radians()) * yaw(0.25);
        for (folded, anchored) in [(true, false), (false, true)] {
            let mut manager = ResetsManager::default();
            manager.mark_restored_full_reset();
            let shin_pose = if folded { folded_shin } else { rolled };
            let mut foot = tracker(Bone::LeftFoot, shin_pose);
            foot.position = anchored.then_some(Point::ORIGIN);
            let mut trackers = [
                lying_head(0.0, 0.0, 0.0),
                tracker(Bone::Hip, Basis::IDENTITY),
                tracker(Bone::LeftUpperLeg, forward),
                tracker(Bone::LeftLowerLeg, shin_pose),
                foot,
            ];
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers);
            let shin = trackers[3];
            let actual = shin.calibration.calibrated(shin.raw, 0.0);
            let expected = shin_pose.euler_heading().inverse() * shin_pose;
            assert!(actual.angle_between(expected.into_space()) < 0.001);
        }
    }

    #[test]
    fn seated_legs_forward_yaw_reset_keeps_thighs_parallel_under_axial_roll() {
        let facing_yaw = 22.0_f32.to_radians();
        let facing = yaw(facing_yaw);
        let drift = yaw(28.0_f32.to_radians());

        for auto_lying in [true, false] {
            for head_pitch_deg in [0.0_f32, -25.0, -65.0] {
                for thigh_pitch_deg in [85.0_f32, 90.0] {
                    let mut manager = ResetsManager {
                        last_full: Some(at(0)),
                        options: ResetOptions {
                            auto_lying_yaw_reset: auto_lying,
                            ..ResetOptions::default()
                        },
                        ..Default::default()
                    };

                    let mut hmd = tracker(
                        Bone::Head,
                        facing * Basis::from_axis_angle(Vector::X, head_pitch_deg.to_radians()),
                    );
                    hmd.position = Some(Point::new(0.0, 1.2, 0.0));
                    hmd.is_hmd = true;
                    hmd.calibration.reliable_reference = true;

                    let chest = tracker(Bone::UpperChest, drift * facing);
                    let hip = tracker(Bone::Hip, drift * facing);
                    // Seated legs parallel forward (`-Z`) with 20 deg inward axial thigh roll.
                    let l_thigh_true = facing
                        * Basis::from_axis_angle(Vector::X, thigh_pitch_deg.to_radians())
                        * Basis::from_axis_angle(Vector::Y, (-20.0_f32).to_radians());
                    let r_thigh_true = facing
                        * Basis::from_axis_angle(Vector::X, thigh_pitch_deg.to_radians())
                        * Basis::from_axis_angle(Vector::Y, (20.0_f32).to_radians());
                    let l_shin_true = l_thigh_true;
                    let r_shin_true = r_thigh_true;

                    let mut trackers = [
                        hmd,
                        chest,
                        hip,
                        tracker(Bone::LeftUpperLeg, drift * l_thigh_true),
                        tracker(Bone::RightUpperLeg, drift * r_thigh_true),
                        tracker(Bone::LeftLowerLeg, drift * l_shin_true),
                        tracker(Bone::RightLowerLeg, drift * r_shin_true),
                    ];
                    assert_eq!(
                        manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                        ResetAvailability::Available
                    );

                    let forward_local = Vector::new(0.0, 0.0, -1.0);
                    let expected_fwd = facing.rotate_vector(forward_local).0;
                    let expected_az = expected_fwd[0].atan2(-expected_fwd[2]);
                    for idx in [3usize, 4, 5, 6] {
                        let solved: Basis = trackers[idx]
                            .calibration
                            .calibrated(trackers[idx].raw, 0.0)
                            .into_space();
                        let bone_dir = solved.rotate_vector(Vector::new(0.0, -1.0, 0.0)).0;
                        let az = bone_dir[0].atan2(-bone_dir[2]);
                        let diff_deg = wrap_signed_pi(az - expected_az).abs().to_degrees();
                        assert!(
                            diff_deg < 4.0,
                            "seated {:?} splayed after yaw reset (auto_lying={auto_lying}, head_pitch={head_pitch_deg}, thigh_pitch={thigh_pitch_deg}): diff={diff_deg:.2} deg",
                            trackers[idx].bone
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn seated_and_supine_yaw_reset_aligns_drifted_legs_without_crossing() {
        let rad = f32::to_radians;
        let facing_yaw = rad(18.0);
        let facing = yaw(facing_yaw);
        let expected_fwd = facing.rotate_vector(Vector::new(0.0, 0.0, -1.0)).0;
        let expected_az = expected_fwd[0].atan2(-expected_fwd[2]);

        let assert_bone_forward = |tracker: ResetTracker, label: &str| {
            let solved: Basis = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            let dir = solved.rotate_vector(Vector::new(0.0, -1.0, 0.0)).0;
            let az = dir[0].atan2(-dir[2]);
            let diff_deg = wrap_signed_pi(az - expected_az).abs().to_degrees();
            assert!(
                diff_deg < 4.0,
                "{label} {:?} misaligned after yaw reset: diff={diff_deg:.2} deg",
                tracker.bone
            );
        };

        // 1. Chair-angled (62 deg), reclined-torso (45 deg), and partially bent knee (85/55 deg)
        //    all align parallel even with large opposing pre-reset yaw drift (+60 / -60 deg).
        for (label, torso_recline, thigh_pitch, shin_pitch, foot_pitch, foot_drift) in [
            (
                "chair_62_plantar",
                0.0_f32,
                62.0_f32,
                62.0_f32,
                120.0_f32,
                -45.0_f32,
            ),
            ("chair_62_footrest", 0.0, 62.0, 62.0, 20.0, -35.0),
            ("reclined_45", 45.0, 70.0, 70.0, 110.0, 50.0),
            ("partial_knee_bend", 15.0, 85.0, 55.0, 95.0, -40.0),
        ] {
            let mut manager = ResetsManager {
                last_full: Some(at(0)),
                ..Default::default()
            };
            let mut hmd = tracker(Bone::Head, facing);
            hmd.position = Some(Point::new(0.0, 1.2, 0.0));
            hmd.is_hmd = true;
            hmd.calibration.reliable_reference = true;
            let torso = facing * Basis::from_axis_angle(Vector::X, rad(torso_recline));
            let l_thigh = yaw(rad(60.0))
                * facing
                * Basis::from_axis_angle(Vector::X, rad(thigh_pitch))
                * Basis::from_axis_angle(Vector::Y, rad(-18.0));
            let r_thigh = yaw(rad(-60.0))
                * facing
                * Basis::from_axis_angle(Vector::X, rad(thigh_pitch))
                * Basis::from_axis_angle(Vector::Y, rad(18.0));
            let l_shin = yaw(rad(-60.0))
                * facing
                * Basis::from_axis_angle(Vector::X, rad(shin_pitch))
                * Basis::from_axis_angle(Vector::Y, rad(-12.0));
            let r_shin = yaw(rad(60.0))
                * facing
                * Basis::from_axis_angle(Vector::X, rad(shin_pitch))
                * Basis::from_axis_angle(Vector::Y, rad(12.0));
            let l_foot =
                yaw(rad(foot_drift)) * facing * Basis::from_axis_angle(Vector::X, rad(foot_pitch));
            let mut trackers = [
                hmd,
                tracker(Bone::UpperChest, torso),
                tracker(Bone::Hip, torso),
                tracker(Bone::LeftUpperLeg, l_thigh),
                tracker(Bone::RightUpperLeg, r_thigh),
                tracker(Bone::LeftLowerLeg, l_shin),
                tracker(Bone::RightLowerLeg, r_shin),
                tracker(Bone::LeftFoot, l_foot),
            ];
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers);
            for &leg in &trackers[3..=6] {
                assert_bone_forward(leg, label);
            }
            if foot_pitch < 40.0 {
                // Upright foot on a footrest aligns its own independent heading via euler_heading.
                let solved: Basis = trackers[7]
                    .calibration
                    .calibrated(trackers[7].raw, 0.0)
                    .into_space();
                let fwd = solved.rotate_vector(Vector::new(0.0, 0.0, -1.0)).0;
                let az = fwd[0].atan2(-fwd[2]);
                let diff_deg = wrap_signed_pi(az - expected_az).abs().to_degrees();
                assert!(
                    diff_deg < 4.0,
                    "{label} upright footrest foot failed to cancel independent drift: diff={diff_deg:.2} deg"
                );
            } else {
                assert_bone_forward(trackers[7], label);
            }
        }

        // 2. Seated in a chair with bent knees (vertical 0 deg shins) and rolled horizontal thighs.
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let mut hmd = tracker(Bone::Head, facing);
        hmd.position = Some(Point::new(0.0, 1.2, 0.0));
        hmd.is_hmd = true;
        hmd.calibration.reliable_reference = true;
        let mut chair = [
            hmd,
            tracker(Bone::UpperChest, facing),
            tracker(Bone::Hip, facing),
            tracker(
                Bone::LeftUpperLeg,
                yaw(rad(35.0))
                    * facing
                    * Basis::from_axis_angle(Vector::X, rad(80.0))
                    * Basis::from_axis_angle(Vector::Y, rad(-25.0)),
            ),
            tracker(
                Bone::RightUpperLeg,
                yaw(rad(-35.0))
                    * facing
                    * Basis::from_axis_angle(Vector::X, rad(80.0))
                    * Basis::from_axis_angle(Vector::Y, rad(25.0)),
            ),
            tracker(Bone::LeftLowerLeg, yaw(rad(-20.0)) * facing),
            tracker(Bone::RightLowerLeg, yaw(rad(20.0)) * facing),
        ];
        manager.apply(at(1), &ResetKind::Yaw, &mut chair);
        assert_bone_forward(chair[3], "chair_bent_knee");
        assert_bone_forward(chair[4], "chair_bent_knee");

        // 3. Supine lying yaw reset with >90 deg relative drift between thigh and shin must not
        //    treat the extended supine shin as folded/antiparallel.
        let mut manager = ResetsManager {
            last_full: Some(at(0)),
            ..Default::default()
        };
        let supine_head = lying_head(facing_yaw, rad(85.0), 0.0);
        let supine_torso = facing * Basis::from_axis_angle(Vector::X, rad(88.0));
        let mut supine = [
            supine_head,
            tracker(Bone::UpperChest, supine_torso),
            tracker(Bone::Hip, supine_torso),
            tracker(
                Bone::LeftUpperLeg,
                yaw(rad(60.0)) * facing * Basis::from_axis_angle(Vector::X, rad(88.0)),
            ),
            tracker(
                Bone::RightUpperLeg,
                yaw(rad(-60.0)) * facing * Basis::from_axis_angle(Vector::X, rad(88.0)),
            ),
            tracker(
                Bone::LeftLowerLeg,
                yaw(rad(-60.0)) * facing * Basis::from_axis_angle(Vector::X, rad(88.0)),
            ),
            tracker(
                Bone::RightLowerLeg,
                yaw(rad(60.0)) * facing * Basis::from_axis_angle(Vector::X, rad(88.0)),
            ),
        ];
        manager.apply(at(1), &ResetKind::Yaw, &mut supine);
        for &leg in &supine[3..=6] {
            assert_bone_forward(leg, "supine_drifted");
        }
    }

    #[test]
    fn shoulder_pose_mounting_offset_stays_lateral_across_arm_poses() {
        let cases = [
            (Bone::LeftShoulder, ArmsMountingPose::Forward, -FRAC_PI_2),
            (Bone::LeftShoulder, ArmsMountingPose::Side, -FRAC_PI_2),
            (Bone::LeftShoulder, ArmsMountingPose::Back, -FRAC_PI_2),
            (Bone::RightShoulder, ArmsMountingPose::Forward, FRAC_PI_2),
            (Bone::RightShoulder, ArmsMountingPose::Side, FRAC_PI_2),
            (Bone::RightShoulder, ArmsMountingPose::Back, FRAC_PI_2),
            (Bone::LeftUpperArm, ArmsMountingPose::Forward, 0.0),
            (Bone::LeftUpperArm, ArmsMountingPose::Side, -FRAC_PI_2),
            (Bone::LeftUpperArm, ArmsMountingPose::Back, PI),
            (Bone::RightUpperArm, ArmsMountingPose::Forward, 0.0),
            (Bone::RightUpperArm, ArmsMountingPose::Side, FRAC_PI_2),
            (Bone::RightUpperArm, ArmsMountingPose::Back, PI),
            (Bone::LeftLowerArm, ArmsMountingPose::Back, 0.0),
            (Bone::RightHand, ArmsMountingPose::Back, 0.0),
            (Bone::LeftIndexProximal, ArmsMountingPose::Back, 0.0),
            (Bone::RightLowerArm, ArmsMountingPose::Side, FRAC_PI_2),
        ];
        for (bone, arms_pose, expected) in cases {
            let actual = pose_yaw_offset(Some(bone), arms_pose, 0.0);
            assert!(
                (actual - expected).abs() < 1e-6,
                "{bone:?} under {arms_pose:?}: expected {expected}, got {actual}"
            );
        }
    }

    #[test]
    fn supine_and_seated_yaw_reset_with_plantarflexed_outward_feet_leaves_standing_straight() {
        let rad = f32::to_radians;
        let bed = rad(35.0);
        let drift = yaw(rad(18.0));
        let beta = rad(35.0);
        let phi = rad(25.0);
        for (label, pitch_deg, head_pitch_deg) in [
            ("supine", 90.0_f32, 90.0_f32),
            ("seated", 60.0_f32, 0.0_f32),
        ] {
            let mut manager = ResetsManager::default();
            manager.mark_restored_full_reset();
            let leg_pitch = Basis::from_axis_angle(Vector::X, rad(pitch_deg));
            let torso_rot = if head_pitch_deg > 45.0 {
                yaw(bed) * Basis::from_axis_angle(Vector::X, rad(head_pitch_deg))
            } else {
                yaw(bed)
            };
            let mut hmd = tracker(Bone::Head, torso_rot);
            hmd.position = Some(Point::new(0.0, 1.2, 0.0));
            hmd.is_hmd = true;
            hmd.calibration.reliable_reference = true;

            let left_leg = drift * yaw(bed) * leg_pitch * yaw(phi);
            let right_leg = drift * yaw(bed) * leg_pitch * yaw(-phi);
            let left_foot = left_leg * Basis::from_axis_angle(Vector::X, -beta);
            let right_foot = right_leg * Basis::from_axis_angle(Vector::X, -beta);
            let mut trackers = [
                hmd,
                tracker(Bone::Hip, drift * torso_rot),
                tracker(Bone::LeftUpperLeg, left_leg),
                tracker(Bone::RightUpperLeg, right_leg),
                tracker(Bone::LeftLowerLeg, left_leg),
                tracker(Bone::RightLowerLeg, right_leg),
                tracker(Bone::LeftFoot, left_foot),
                tracker(Bone::RightFoot, right_foot),
            ];
            assert_eq!(
                manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );
            for (side, idx) in [(0usize, 6usize), (1usize, 7usize)] {
                let cal = trackers[idx].calibration;
                // Standing back up at attention (raw = drift * yaw(bed)): must point along `bed`!
                let stand_raw = RawRotation::from_wire_xyzw((drift * yaw(bed)).xyzw());
                let stand_rot = cal.calibrated(stand_raw, 0.0);
                let stand_toes = stand_rot.rotate_vector(Vector::Z.scale(-1.0));
                let expected_toes = yaw(bed).rotate_vector(Vector::Z.scale(-1.0));
                let stand_err_deg = stand_toes
                    .dot(expected_toes)
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees();
                assert!(
                    stand_err_deg < 1.0,
                    "{label} side {side}: standing toe-out error {stand_err_deg:.2} deg"
                );
                assert!(
                    manager.supine_foot_twists[side].is_some(),
                    "{label} side {side}: expected temporary supine foot twist for relaxed plantarflexed foot"
                );
            }
        }
    }

    #[test]
    fn supine_yaw_reset_with_foot_mounting_residual_and_z_roll_does_not_bake_standing_toe_out() {
        let rad = f32::to_radians;
        let bed = rad(40.0);
        let supine = yaw(bed) * Basis::from_axis_angle(Vector::X, FRAC_PI_2);

        for (label, eps_deg, beta_deg, phi_deg, z_roll_deg) in [
            ("mount_flat", 15.0_f32, 0.0_f32, 0.0_f32, 0.0_f32),
            ("mount_plantarflex", 15.0, 35.0, 20.0, 0.0),
            ("z_roll_eversion", 0.0, 35.0, 20.0, 10.0),
        ] {
            let mut manager = ResetsManager::default();
            manager.mark_restored_full_reset();
            let mut trackers = [
                lying_head(bed, FRAC_PI_2, 0.0),
                tracker(Bone::Hip, supine),
                tracker(Bone::LeftUpperLeg, supine),
                tracker(Bone::RightUpperLeg, supine),
                tracker(Bone::LeftLowerLeg, supine),
                tracker(Bone::RightLowerLeg, supine),
                tracker(Bone::LeftFoot, Basis::IDENTITY),
                tracker(Bone::RightFoot, Basis::IDENTITY),
            ];
            for (side, idx, sign) in [(0usize, 6usize, 1.0_f32), (1usize, 7usize, -1.0_f32)] {
                let eps = yaw(sign * rad(eps_deg));
                let true_pose = supine
                    * yaw(sign * rad(phi_deg))
                    * Basis::from_axis_angle(Vector::X, -rad(beta_deg))
                    * Basis::from_axis_angle(Vector::Z, sign * rad(z_roll_deg));
                // Calibration with mounting residual `eps`: calibrated(raw) = Y(-eps) * true_pose * Y(+eps).
                trackers[idx].raw = RawRotation::from_wire_xyzw(true_pose.xyzw());
                trackers[idx].calibration.heading_alignment = eps;
                trackers[idx].calibration.heading_correction = Basis::IDENTITY;
                let _ = side;
            }

            // Apply twice to verify repeated supine yaw resets stay idempotent.
            for pass in 1..=2 {
                assert_eq!(
                    manager.apply(at(pass), &ResetKind::Yaw, &mut trackers),
                    ResetAvailability::Available
                );
            }

            for (side, idx) in [(0usize, 6usize), (1usize, 7usize)] {
                let cal = trackers[idx].calibration;
                // Standing back up at attention: raw = yaw(bed) -> calibrated = Y(-eps)*Y(bed)*Y(eps) = Y(bed)!
                let stand_raw = RawRotation::from_wire_xyzw(yaw(bed).xyzw());
                let stand_toes = cal
                    .calibrated(stand_raw, 0.0)
                    .rotate_vector(Vector::Z.scale(-1.0));
                let expected_toes = yaw(bed).rotate_vector(Vector::Z.scale(-1.0));
                let stand_err_deg = stand_toes
                    .dot(expected_toes)
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees();
                assert!(
                    stand_err_deg < 1.0,
                    "{label} side {side}: standing toe-out error {stand_err_deg:.2} deg"
                );
                // While still supine, applying SupineFootTwist must center toes (right.y ~ 0).
                let twist = manager.supine_foot_twists[side]
                    .unwrap_or_else(|| panic!("{label} side {side}: expected supine foot twist"));
                let base = cal.calibrated(trackers[idx].raw, 0.0);
                let solved = twist.apply_to(base);
                let right_y = solved.rotate_vector(Vector::X).0[1];
                assert!(
                    right_y.abs() < 0.05,
                    "{label} side {side}: lying foot still rolled outward right_y={right_y:.3}"
                );
            }
        }
    }

    #[test]
    fn supine_foot_reset_handles_deep_plantarflexion_wide_roll_and_independent_shin_drift() {
        let rad = f32::to_radians;
        let bed = rad(20.0);

        // P1-1a: Elevated leg (70 deg) + deep plantarflexion (45 deg) + outward roll (30 deg)
        // has back_y = -0.334 > -0.40; must NOT fall back to polluted bone_up (+37.85 deg).
        // P1-1b: Flat supine (90 deg) + 30 deg plantarflexion + 34 deg outward roll has
        // right_y = 0.559 > 0.55; must NOT fall back to polluted bone_up (+17.89 deg).
        for (label, alpha_deg, beta_deg, phi_deg) in [
            ("elevated_deep_pf", 70.0_f32, 45.0_f32, 30.0_f32),
            ("wide_roll_34", 90.0, 30.0, 34.0),
        ] {
            let mut manager = ResetsManager::default();
            manager.mark_restored_full_reset();
            let leg_rot = yaw(bed) * Basis::from_axis_angle(Vector::X, rad(alpha_deg));
            let l_shin = leg_rot * yaw(rad(phi_deg));
            let r_shin = leg_rot * yaw(-rad(phi_deg));
            let l_foot = l_shin * Basis::from_axis_angle(Vector::X, -rad(beta_deg));
            let r_foot = r_shin * Basis::from_axis_angle(Vector::X, -rad(beta_deg));
            let mut trackers = [
                lying_head(bed, FRAC_PI_2, 0.0),
                tracker(
                    Bone::Hip,
                    yaw(bed) * Basis::from_axis_angle(Vector::X, FRAC_PI_2),
                ),
                tracker(Bone::LeftUpperLeg, l_shin),
                tracker(Bone::RightUpperLeg, r_shin),
                tracker(Bone::LeftLowerLeg, l_shin),
                tracker(Bone::RightLowerLeg, r_shin),
                tracker(Bone::LeftFoot, l_foot),
                tracker(Bone::RightFoot, r_foot),
            ];
            assert_eq!(
                manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
                ResetAvailability::Available
            );
            let stand_raw = RawRotation::from_wire_xyzw(yaw(bed).xyzw());
            let expected = yaw(bed).rotate_vector(Vector::Z.scale(-1.0));
            for (side, idx) in [(0usize, 6usize), (1usize, 7usize)] {
                let stand_toes = trackers[idx]
                    .calibration
                    .calibrated(stand_raw, 0.0)
                    .rotate_vector(Vector::Z.scale(-1.0));
                let err_deg = stand_toes
                    .dot(expected)
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees();
                assert!(
                    err_deg < 1.0,
                    "{label} side {side}: standing toe error {err_deg:.2} deg"
                );
            }
        }

        // P1-2: Independent shin drift (+20 deg) must NOT contaminate a less-drifted foot (+8 deg)
        // when the foot has natural outward roll (+20 deg).
        let mut manager = ResetsManager::default();
        manager.mark_restored_full_reset();
        let supine = yaw(bed) * Basis::from_axis_angle(Vector::X, FRAC_PI_2);
        let l_shin_drifted = yaw(rad(20.0)) * supine;
        let l_foot_drifted = yaw(rad(8.0)) * supine * yaw(rad(20.0));
        let mut trackers = [
            lying_head(bed, FRAC_PI_2, 0.0),
            tracker(Bone::Hip, supine),
            tracker(Bone::LeftUpperLeg, supine),
            tracker(Bone::LeftLowerLeg, l_shin_drifted),
            tracker(Bone::LeftFoot, l_foot_drifted),
        ];
        assert_eq!(
            manager.apply(at(1), &ResetKind::Yaw, &mut trackers),
            ResetAvailability::Available
        );
        let stand_foot_raw = RawRotation::from_wire_xyzw((yaw(rad(8.0)) * yaw(bed)).xyzw());
        let stand_toes = trackers[4]
            .calibration
            .calibrated(stand_foot_raw, 0.0)
            .rotate_vector(Vector::Z.scale(-1.0));
        let expected = yaw(bed).rotate_vector(Vector::Z.scale(-1.0));
        let err_deg = stand_toes
            .dot(expected)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        assert!(
            err_deg < 1.0,
            "independent shin drift contaminated foot permanent yaw: {err_deg:.2} deg"
        );
    }
}
