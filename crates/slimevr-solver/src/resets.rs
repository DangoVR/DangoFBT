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

/// Pose mounting and HMD attitude options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResetOptions {
    pub reset_hmd_attitude: bool,
    pub mounting_feet: bool,
    pub arms_pose: ArmsMountingPose,
    pub yaw_reset_smooth_time: Duration,
    pub step_mounting_algorithm: StepMountingAlgorithm,
}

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
        for (index, tracker) in trackers.iter_mut().enumerate() {
            if Some(index) != reference && included(tracker.bone, kind, self.options.mounting_feet)
            {
                reset_tracker(tracker, Some(rotation), kind, self.options, at);
            }
        }
    }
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
                let old = tracker.calibration.heading_correction;
                let new = (reference.project_yaw().inverse() * aligned)
                    .euler_heading()
                    .inverse();
                if !options.yaw_reset_smooth_time.is_zero() && old != Basis::IDENTITY && old != new
                {
                    tracker.yaw_smoothing = Some(YawResetSmoothing {
                        from: old,
                        to: new,
                        started_at: at,
                        duration: options.yaw_reset_smooth_time,
                    });
                } else {
                    tracker.calibration.heading_correction = new;
                    tracker.yaw_smoothing = None;
                }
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
}
