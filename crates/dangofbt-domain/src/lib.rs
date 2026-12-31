//! Core domain types for DangoFBT.
//!
//! No I/O, async, FlatBuffers, JSON or UI types.

#![forbid(unsafe_code)]

mod bone;
mod clock;
mod event;
mod game_pose;
mod identity;
mod math;
mod recording;

pub use bone::{
    AnkleOffsetMode, ArmReachError, BONE_COUNT, BindingOffset, Bone, BoneRegion, BoneSide,
    BoneState, ChestOutputAnchor, FootOutputAnchor, GAME_OFFSET_BONES, GameAvatar, GameOffsets,
    GameProportions, HipOutputAnchor, MAX_GAME_AVATAR_NAME_CHARS, SkeletonProportions, game_arm,
    game_leg, normalize_game_avatar_name, valid_game_avatar_id,
};
pub use clock::{CaptureTime, JobId, MonoTime, PoseTime, ProfileEpoch, Revision, Stamp};
pub use event::{
    ActiveStatus, AutoBoneCommand, CalibrationTarget, Command, CommandError, CommandReceipt,
    DongleHardwareMeta, DriverSettingsPatch, EyeHeightSource, FALLBACK_OBS_HAND,
    FALLBACK_OBS_LOWER_ARM, FALLBACK_OBS_SHOULDER, FALLBACK_OBS_TORSO, FALLBACK_OBS_UPPER_ARM,
    FallbackArmAnchor, FallbackCalibrationWindow, FallbackChainTier, FallbackFrameMeta,
    FallbackHandAvailability, FallbackHandMeta, FallbackReducedHandMeta, FusionBackend,
    FusionRestState, GameSupport, GameWrist, GlovePhase, IngressEvent, MAX_FALLBACK_DEP_CHANNELS,
    PoseFrame, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT, RawSample, ResetKind, RoomController,
    RoutingOutput, StepMotion, TrackerCalibrationEvent, TrackerCalibrationKind,
    TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
    TrackerHardwareMeta, TrackerPowerPhase, TrackerRestDetail, TrackerRestState, TrackerStatus,
    TrackerUpdate, TransportOrigin, TransportPolicy, WatchdogPolicy,
};
pub use game_pose::{GamePose, game_pose};
pub use identity::{
    ChannelIndex, DongleId, EphemeralOrigin, HardwareTrackerId, ImuModelKind, LiveChannel,
    ParseHardwareTrackerIdError, SessionId, TrackerIdentity, TrackerKey,
};

pub use math::{
    Angle, BoneSpace, GltfSpace, Metres, OpenVrSpace, ParentSpace, Point, RawRotation, Rotation,
    SensorSpace, TrackingSpace, UnitySpace, ValidationError, Vector, WorldSpace,
};

pub use recording::RecordingAliases;

#[cfg(test)]
mod bone_tests;
#[cfg(test)]
mod math_tests;
