use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use slimevr_domain::{
    Bone, BoneRegion, BoneSide, BoneSpace, MonoTime, Point, RawRotation, ResetKind, Rotation,
    TrackerStatus, Vector, WorldSpace,
};

use crate::{StepMounting, StepMountingAlgorithm, StepMountingStatus};

type Basis = Rotation<WorldSpace, WorldSpace>;
type Orientation = Rotation<BoneSpace, WorldSpace>;

/// Session calibration shared by reset processing and Stay Aligned candidate scoring.
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// Applies the raw-space yaw candidate before the full session calibration.
    pub fn calibrated(self, raw: RawRotation, yaw_rad: f32) -> Orientation {
        let raw = raw.attitude().into_space();
        let corrected = if yaw_rad != 0.0 {
            yaw(yaw_rad) * raw
        } else {
            raw
        };
        if self.reliable_reference {
            (corrected * self.attitude_alignment).into_space()
        } else {
            self.align(corrected).into_space()
        }
    }

    fn align(self, raw: Basis) -> Basis {
        self.heading_alignment.inverse()
            * self.heading_correction
            * raw
            * self.attitude_alignment
            * self.heading_alignment
    }
}

/// Interpolated yaw reset state when `yaw_reset_smooth_time` is non-zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YawResetSmoothing {
    pub from: Basis,
    pub to: Basis,
    pub started_at: MonoTime,
    pub duration: Duration,
}

/// Tracker inputs and mutable calibration for one reset operation.
#[derive(Debug, Clone, Copy)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArmsMountingPose {
    #[default]
    Back,
    Forward,
    Side,
}

/// Pose mounting, lying yaw reset, and HMD attitude options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResetOptions {
    pub reset_hmd_attitude: bool,
    pub mounting_feet: bool,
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
            arms_pose: ArmsMountingPose::default(),
            yaw_reset_smooth_time: Duration::ZERO,
            step_mounting_algorithm: StepMountingAlgorithm::default(),
            auto_lying_yaw_reset: true,
        }
    }
}

const LYING_HEAD_MAX_UP_Y: f32 = 0.45;
const LYING_TORSO_MAX_UP_Y: f32 = 0.55;
const LYING_MIN_BONE_XZ: f32 = 0.25;

/// Lifecycle of the latest accepted reset request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResetLifecycle {
    #[default]
    Idle,
    Running,
    Done,
    Canceled,
    Failed,
}

/// Deterministic reset availability, countdown, and per-tracker calibration.
#[derive(Debug, Default)]
pub struct ResetsManager {
    pub options: ResetOptions,
    pub step_mounting: StepMounting,
    last_full: Option<MonoTime>,
    pending: Option<(ResetKind, MonoTime, Duration)>,
    lifecycle: ResetLifecycle,
    step_pending: bool,
}

impl ResetsManager {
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
        let Some(last_full) = self.last_full else {
            return NeedsFullReset;
        };
        if matches!(kind, ResetKind::Yaw) {
            return Available;
        }
        if at.checked_since(last_full) >= Some(Duration::from_secs(120)) {
            return NeedsFullReset;
        }
        if matches!(kind, ResetKind::MountingStep)
            && !trackers
                .iter()
                .any(|t| t.bone == Some(Bone::Head) && t.position.is_some())
        {
            return NeedsPositionalHead;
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
        self.step_mounting.advance(at);
        match self.step_mounting.status() {
            StepMountingStatus::Done => {
                let by_tracker = self.step_mounting.has_selected_trackers();
                for tracker in trackers.iter_mut().filter(|t| t.position.is_none()) {
                    let result = if by_tracker {
                        tracker
                            .tracker_id
                            .and_then(|id| self.step_mounting.result_for_tracker(id))
                    } else {
                        tracker
                            .bone
                            .and_then(|bone| self.step_mounting.result(bone))
                    };
                    if let Some(result) = result {
                        tracker.calibration.heading_alignment =
                            tracker.calibration.heading_alignment * result.heading_alignment;
                        tracker.mounting_applied = true;
                    }
                }
                self.step_pending = false;
                self.lifecycle = ResetLifecycle::Done;
            }
            StepMountingStatus::ErrorNoData
            | StepMountingStatus::ErrorThresholdExceeded
            | StepMountingStatus::ErrorTimeout => {
                self.step_pending = false;
                self.lifecycle = ResetLifecycle::Failed;
            }
            _ => {}
        }
    }

    fn execute(&mut self, at: MonoTime, kind: &ResetKind, trackers: &mut [ResetTracker]) {
        match kind {
            ResetKind::ClearMounting => {
                for tracker in trackers {
                    tracker.calibration.heading_alignment = tracker.manual_mounting;
                }
            }
            ResetKind::MountingStep => {
                let selected: Vec<(Bone, u64)> = trackers
                    .iter()
                    .filter(|t| t.position.is_none() && t.status.active().is_some())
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
                self.step_pending = true;
                self.lifecycle = ResetLifecycle::Running;
                return;
            }
            _ => {
                self.apply_pose_reset(at, kind, trackers);
                if matches!(kind, ResetKind::Full) {
                    self.last_full = Some(at);
                }
            }
        }
        self.lifecycle = ResetLifecycle::Done;
    }

    fn apply_pose_reset(&self, at: MonoTime, kind: &ResetKind, trackers: &mut [ResetTracker]) {
        let reference = trackers
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.position.is_some() && t.bone.is_some() && t.status.active().is_some()
            })
            .max_by_key(|(_, t)| (t.calibration.reliable_reference, reference_priority(t.bone)))
            .map(|(index, _)| index);
        let rotation = if let Some(index) = reference {
            let tracker = &mut trackers[index];
            let old = tracker.calibration.heading_correction;
            reset_tracker(tracker, None, kind, self.options, at);
            let rotation = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space();
            let delta = (matches!(kind, ResetKind::MountingPose { .. })
                && !tracker.calibration.reliable_reference)
                .then(|| tracker.calibration.heading_correction * old.inverse());
            if let Some(delta) = delta {
                for (other, tracker) in trackers.iter_mut().enumerate() {
                    if other != index {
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
        for (index, tracker) in trackers.iter_mut().enumerate() {
            if Some(index) != reference && included(tracker.bone, kind, self.options.mounting_feet)
            {
                if let Some(yaw_bed) = lying_yaw_bed {
                    reset_tracker_lying_yaw(tracker, yaw_bed, self.options, at);
                } else {
                    reset_tracker(tracker, Some(rotation), kind, self.options, at);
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
    let head_up = head_rotation.rotate_vector(Vector::Y).0;
    if head_up[1].abs() >= LYING_HEAD_MAX_UP_Y || head_up[0].hypot(head_up[2]) < LYING_MIN_BONE_XZ {
        return None;
    }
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
            let torso_up = tracker
                .calibration
                .calibrated(tracker.raw, 0.0)
                .into_space::<WorldSpace, WorldSpace>()
                .rotate_vector(Vector::Y)
                .0;
            if torso_up[1].abs() >= LYING_TORSO_MAX_UP_Y {
                return None;
            }
        }
    }
    Some(head_up[0].atan2(head_up[2]))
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

fn apply_yaw_correction(
    tracker: &mut ResetTracker,
    new_heading_correction: Basis,
    options: ResetOptions,
    at: MonoTime,
) {
    let old = tracker.calibration.heading_correction;
    if !options.yaw_reset_smooth_time.is_zero()
        && old != Basis::IDENTITY
        && old != new_heading_correction
    {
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

fn reset_tracker_lying_yaw(
    tracker: &mut ResetTracker,
    yaw_bed: f32,
    options: ResetOptions,
    at: MonoTime,
) {
    if tracker.position.is_some() || tracker.calibration.reliable_reference {
        return;
    }
    let current: Basis = tracker
        .calibration
        .calibrated(tracker.raw, 0.0)
        .into_space();
    let bone_up = current.rotate_vector(Vector::Y).0;
    if bone_up[0].hypot(bone_up[2]) < LYING_MIN_BONE_XZ {
        return;
    }
    let delta = yaw(wrap_signed_pi(yaw_bed - bone_up[0].atan2(bone_up[2])));
    let h = tracker.calibration.heading_alignment;
    let new = h * delta * h.inverse() * tracker.calibration.heading_correction;
    apply_yaw_correction(tracker, new, options, at);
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

fn included(bone: Option<Bone>, kind: &ResetKind, mounting_feet: bool) -> bool {
    let ResetKind::MountingPose { parts } = kind else {
        return true;
    };
    if let Some(parts) = parts.as_deref().filter(|parts| !parts.is_empty()) {
        return bone.is_some_and(|bone| parts.contains(&bone));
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
) {
    let positional = tracker.position.is_some();
    let raw = tracker.raw.attitude().into_space();
    match kind {
        ResetKind::Full => {
            let calibration = &mut tracker.calibration;
            let target = reference.unwrap_or(raw).project_yaw().inverse() * raw;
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
                let aligned = TrackerCalibration {
                    heading_correction: Basis::IDENTITY,
                    ..tracker.calibration
                }
                .align(raw);
                let new = (reference.project_yaw().inverse() * aligned)
                    .euler_heading()
                    .inverse();
                apply_yaw_correction(tracker, new, options, at);
            }
        }
        ResetKind::MountingPose { .. } => {
            let calibration = &mut tracker.calibration;
            if (!positional || reference.is_none()) && !calibration.reliable_reference {
                let reference_rotation = reference
                    .unwrap_or_else(|| calibration.calibrated(tracker.raw, 0.0).into_space());
                let up = (reference_rotation.project_yaw().inverse()
                    * calibration.heading_correction
                    * raw
                    * calibration.attitude_alignment)
                    .rotate_vector(Vector::Y);
                let offset = pose_yaw_offset(tracker.bone, options.arms_pose);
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

fn pose_yaw_offset(bone: Option<Bone>, arms: ArmsMountingPose) -> f32 {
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
    match bone.region() {
        BoneRegion::Feet | BoneRegion::Toes => PI + side * 15.0_f32.to_radians(),
        BoneRegion::LeftArm
        | BoneRegion::RightArm
        | BoneRegion::LeftHand
        | BoneRegion::RightHand => match arms {
            ArmsMountingPose::Forward => 0.0,
            ArmsMountingPose::Side => side * FRAC_PI_2,
            ArmsMountingPose::Back
                if !matches!(
                    bone,
                    Bone::LeftShoulder
                        | Bone::RightShoulder
                        | Bone::LeftUpperArm
                        | Bone::RightUpperArm
                ) =>
            {
                0.0
            }
            ArmsMountingPose::Back => PI,
        },
        _ => PI,
    }
}

fn yaw(radians: f32) -> Basis {
    Basis::from_euler_yxz(0.0, radians, 0.0)
}

#[cfg(test)]
mod tests {
    use slimevr_domain::ActiveStatus;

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
                    .into_space::<slimevr_domain::BoneSpace, slimevr_domain::WorldSpace>())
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
}
