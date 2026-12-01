//! Deterministic tracking calibration, yaw correction, and 61-bone pose solving.

#![forbid(unsafe_code)]

mod autobone;
mod calibration;
mod resets;
mod skeleton;
mod stay_aligned;

pub use autobone::AutoBoneAvailability;
pub use calibration::{
    AccelerationSample, HeightCalibration, HeightCalibrationStatus, HeightObservation,
    StepMounting, StepMountingAlgorithm, StepMountingResult, StepMountingStatus,
    estimate_step_mounting,
};
pub use resets::{
    ArmsMountingPose, ResetAvailability, ResetLifecycle, ResetOptions, ResetTracker, ResetsManager,
    TrackerCalibration, YawResetSmoothing,
};
pub use skeleton::{JointConstraintMode, SkeletonOptions, SkeletonSolver};
pub use stay_aligned::{
    RelaxedPose, RelaxedPoses, StayAlignedTrackerState, YawMotion, YawNeighbor, YawObservation,
};
