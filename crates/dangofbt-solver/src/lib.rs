//! Deterministic tracking calibration, yaw correction, and 61-bone pose solving.

#![forbid(unsafe_code)]

mod autobone;
mod calibration;
mod heading;
mod resets;
mod skeleton;

pub use autobone::{
    AutoBoneAppliedValues, AutoBoneAvailability, AutoBoneBoneEstimate, AutoBoneFailure,
    AutoBoneFrame, AutoBoneOptions, AutoBoneProgress, AutoBoneReadiness, AutoBoneRecording,
    AutoBoneRecordingSubPhase, AutoBoneResult, BoneSupport, autobone_bone_index, run_autobone,
};
pub use calibration::{
    AccelerationSample, HeightCalibration, HeightCalibrationStatus, HeightObservation,
    QUICK_MEASURE_MAX_SPREAD_M, QUICK_MEASURE_MAX_TILT_DEG, QUICK_MEASURE_WARN_SPREAD_M,
    QUICK_MEASURE_WARN_TILT_DEG, QuickMeasureError, QuickMeasureResult, QuickMeasureSample,
    StepAxisReport, StepIssue, StepMotion, StepMotionWindow, StepMounting, StepMountingAlgorithm,
    StepMountingResult, StepMountingStatus, StepProgress, StrideFit, estimate_step_mounting,
    evaluate_quick_leg_measure, quick_measure_tilt_deg,
};
pub use heading::{
    HeadingEstimator, HeadingOutput, HeadingTrackerSnapshot, JointSensorAxes, has_yaw, tracker_yaw,
    yaw_rotation,
};
pub use resets::{
    ArmsMountingPose, ResetAvailability, ResetLifecycle, ResetOptions, ResetTracker, ResetsManager,
    TrackerCalibration, YawResetSmoothing,
};
pub use skeleton::{
    AUTOBONE_BONES, GloveSegment, JointConstraintMode, SkeletonOptions, SkeletonSolver,
    impute_autobone_frame,
};
