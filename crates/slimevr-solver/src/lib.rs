//! Pure 61-bone skeleton solver, Stay Aligned yaw correction, pose-time filtering,
//! Step Mounting, and Height Calibration (`#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, Bone, BoneSpace, BoneState, CaptureTime, PoseTime, RawRotation,
    Rotation, WorldSpace,
};

/// Neighboring tracker observation passed lazily into Stay Aligned moving-branch evaluation.
#[derive(Debug, Clone, Copy)]
pub struct YawNeighbor {
    pub bone: Bone,
    pub status: ActiveStatus,
    pub calibrated_world: Rotation<BoneSpace, WorldSpace>,
}

/// Per-tracker Stay Aligned yaw correction clock & scalar residual evaluator.
#[derive(Debug, Default)]
pub struct StayAlignedTrackerState {
    last_distinct_raw: Option<(CaptureTime, RawRotation)>,
    last_sampled_at: Option<CaptureTime>,
    even_odd_phase: bool,
    accumulated_yaw_rad: f32,
}

impl StayAlignedTrackerState {
    pub const SILENCE_REBASE_GAP: Duration = Duration::from_secs(2);

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates raw rotation arrival BEFORE alternating-frame thinning:
    /// - Re-bases clock with zero yaw budget when `captured_at - last_distinct_raw >= 2.0s`,
    ///   retaining `accumulated_yaw_rad`.
    /// - Scores `0`, `+budget`, `-budget` candidates with non-periodic scalar weighted
    ///   absolute angular residuals (`10 * rest + 2 * center + 1 * neighbor`).
    pub fn on_raw_rotation<'a>(
        &mut self,
        _captured_at: CaptureTime,
        _raw: RawRotation,
        _rate_rad_per_s: f32,
        _neighbors: impl FnOnce() -> &'a [YawNeighbor],
    ) -> f32 {
        todo!("not implemented: Wave 1 S2 Stay Aligned port")
    }

    pub fn on_continuity_gap(&mut self) {
        self.last_distinct_raw = None;
        self.last_sampled_at = None;
        self.even_odd_phase = false;
    }

    pub fn reset_calibration(&mut self) {
        self.on_continuity_gap();
        self.accumulated_yaw_rad = 0.0;
    }

    #[inline]
    #[must_use]
    pub const fn accumulated_yaw_rad(&self) -> f32 {
        self.accumulated_yaw_rad
    }
}

/// Contiguous zero-allocation 61-bone forward/inverse kinematics solver.
#[derive(Debug)]
pub struct SkeletonSolver {
    working_fk: [BoneState; BONE_COUNT],
    published: [BoneState; BONE_COUNT],
}

impl SkeletonSolver {
    #[must_use]
    pub fn new(initial_pose: [BoneState; BONE_COUNT]) -> Self {
        Self {
            working_fk: initial_pose,
            published: initial_pose,
        }
    }

    /// Runs ordered passes at 500 Hz active / 10 Hz idle:
    /// Filtering -> Fallbacks/Spine/Neck/Limbs/Constraints -> FK + Pre-IK Vel ->
    /// Localizer/FootPlant/ToeSnap -> Positional/Skating/FloorClip Targets ->
    /// Constrained CCD IK -> Output-only UpperLegsTwist -> Post-IK Velocity.
    pub fn step(&mut self, _at: PoseTime, _dt: Duration) -> &[BoneState; BONE_COUNT] {
        let _ = &mut self.working_fk;
        todo!("not implemented: Wave 1 S2 61-bone solver passes")
    }

    #[inline]
    #[must_use]
    pub const fn latest(&self) -> &[BoneState; BONE_COUNT] {
        &self.published
    }
}
