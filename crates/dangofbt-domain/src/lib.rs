//! Core domain ontology for DangoFBT (`server-rewrite` parity).
//!
//! Pure `std` crate (`#![forbid(unsafe_code)]`). Zero I/O, zero async, zero FlatBuffers/JSON/UI types.

#![forbid(unsafe_code)]

mod bone;
mod clock;
mod event;
mod identity;
mod math;

pub use bone::{BONE_COUNT, Bone, BoneRegion, BoneSide, BoneState, SkeletonProportions};
pub use clock::{CaptureTime, JobId, MonoTime, PoseTime, ProfileEpoch, Revision, Stamp};
pub use event::{
    ActiveStatus, AutoBoneCommand, CalibrationTarget, Command, CommandError, CommandReceipt,
    DongleHardwareMeta, DriverSettingsPatch, FALLBACK_OBS_HAND, FALLBACK_OBS_LOWER_ARM,
    FALLBACK_OBS_SHOULDER, FALLBACK_OBS_TORSO, FALLBACK_OBS_UPPER_ARM, FallbackArmAnchor,
    FallbackCalibrationWindow, FallbackChainTier, FallbackFrameMeta, FallbackHandAvailability,
    FallbackHandMeta, FallbackReducedHandMeta, FusionBackend, FusionRestState, GlovePhase,
    IngressEvent, MAX_FALLBACK_DEP_CHANNELS, PoseFrame, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT,
    RawSample, ResetKind, RoutingOutput, StepMotion, TrackerCalibrationEvent,
    TrackerCalibrationKind, TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent,
    TrackerFirmwareEventKind, TrackerHardwareMeta, TrackerPowerPhase, TrackerRestDetail,
    TrackerRestState, TrackerStatus, TrackerUpdate, TransportOrigin,
};
pub use identity::{
    ChannelIndex, DongleId, EphemeralOrigin, HardwareTrackerId, ImuModelKind, LiveChannel,
    ParseHardwareTrackerIdError, SessionId, TrackerIdentity, TrackerKey,
};

pub use math::{
    Angle, BoneSpace, GltfSpace, Metres, OpenVrSpace, ParentSpace, Point, RawRotation, Rotation,
    SensorSpace, TrackingSpace, UnitySpace, ValidationError, Vector, WorldSpace,
};

#[cfg(test)]
mod bone_tests;
#[cfg(test)]
mod math_tests;
