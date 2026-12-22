//! Tracker samples, engine inputs, and solved pose snapshots.

use std::fmt;
use std::num::NonZeroU16;
use std::path::PathBuf;

use crate::{
    BONE_COUNT, Bone, BoneSpace, BoneState, CaptureTime, DongleId, HardwareTrackerId, JobId,
    LiveChannel, MonoTime, Point, PoseTime, ProfileEpoch, RawRotation, Revision, Rotation,
    SensorSpace, SessionId, TrackerIdentity, TrackerKey, Vector, WorldSpace,
};

/// Statuses counted as active inputs by the skeleton solver and Continuous Calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum ActiveStatus {
    Ok,
    Sleeping,
    TimedOut,
}

/// Domain tracker status encoding exact active vs present predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerStatus {
    Active(ActiveStatus),
    Occluded,
    Disconnected,
    Busy,
    Error,
}

impl TrackerStatus {
    #[inline]
    #[must_use]
    pub const fn active(self) -> Option<ActiveStatus> {
        match self {
            Self::Active(status) => Some(status),
            _ => None,
        }
    }

    #[inline]
    #[must_use]
    pub const fn is_present(self) -> bool {
        matches!(self, Self::Active(_) | Self::Occluded)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct PoseFrame {
    pub sequence: u64,
    pub profile_epoch: ProfileEpoch,
    pub topology_revision: Revision,
    pub solved_at: PoseTime,
    pub bones: [BoneState; BONE_COUNT],
    pub head_position: Option<Point<WorldSpace>>,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct RawSample {
    pub captured_at: CaptureTime,
    pub pose_time: PoseTime,
    pub rotation: Option<RawRotation>,
    pub position: Option<Point<WorldSpace>>,
    pub accel_mps2: Option<Vector<SensorSpace>>,
    pub mag_ut: Option<Vector<SensorSpace>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum TransportOrigin {
    Udp,
    HidLegacy,
    HidV3,
    Driver,
    VrChatOsc,
    Vmc,
}

pub const ROUTE_DRIVER: u8 = RoutingOutput::Driver.bit();
pub const ROUTE_VRCHAT: u8 = RoutingOutput::VrChat.bit();
pub const ROUTE_VMC: u8 = RoutingOutput::Vmc.bit();

/// Output selected by a bit in a bone's routing mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
#[repr(u8)]
pub enum RoutingOutput {
    Driver = 1,
    VrChat = 2,
    Vmc = 4,
}

impl RoutingOutput {
    #[must_use]
    pub const fn bit(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Default, PartialEq, bincode::Encode, bincode::Decode)]
pub struct TrackerHardwareMeta {
    pub imu_type: u16,
    pub board_type: u16,
    pub custom_board: Option<Box<str>>,
    pub mcu_type: u16,
    pub manufacturer: Option<Box<str>>,
    pub model: Option<Box<str>>,
    pub firmware: Box<str>,
    pub firmware_date: Option<Box<str>>,
    pub bootloader_version: Option<[u8; 3]>,
    pub protocol_version: Option<u32>,
    pub pairing_id: Option<u8>,
    pub intended_role: Option<Bone>,
    pub intended_bone_offset: Option<[f32; 3]>,
    pub reliable_reference: bool,
    pub has_mag: bool,
    pub mag_enabled: bool,
}

/// Receiver information carried by HID identity reports.
#[derive(Debug, Clone, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct DongleHardwareMeta {
    pub firmware: Box<str>,
    /// Negotiated HID report format (2 for legacy, 3 for v3).
    pub protocol_version: Option<u32>,
    pub firmware_date_unix: Option<i64>,
    pub model: Option<Box<str>>,
    pub manufacturer: Option<Box<str>>,
    pub board_type: Option<u16>,
    pub hardware_revision: Option<Box<str>>,
}

/// Origin of a firmware tracker event record forwarded by a SlimeNRF receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerEventSource {
    /// Emitted by the tracker itself over ESB (`RCV_HID_OP_TRACKER_EVENT`).
    Tracker,
    /// Synthesized by the receiver (e.g., silence/staleness observation, `RCV_HID_OP_TRACKER_OBSERVATION`).
    Receiver,
}

/// Power lifecycle phase reported by SlimeNRF tracker events (`kind = 0x30`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerPowerPhase {
    WillWom { forced: bool },
    WillShutdown,
    Boot,
    Wake,
    WillReboot,
    WomCancelled { forced: bool },
    WatchdogReset,
}

/// On-tracker rest detector state (`kind = 0x20`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerRestState {
    NotRest,
    Rest,
    Unknown,
}

/// Qualifier for an on-tracker rest detector state update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerRestDetail {
    Observed,
    Reset,
    Suspended,
    NoFreshFrame,
    Initializing,
}

/// On-tracker sensor fusion rest detector state (`kind = 0x21`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum FusionRestState {
    NotRestDetected,
    RestDetected,
    Unknown,
    Unavailable,
}

/// Sensor fusion algorithm reported by a fusion-rest event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum FusionBackend {
    Unknown,
    Vqf,
    Eqf,
}

/// On-tracker calibration kind (`kind & 0x7F` in `1..=7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerCalibrationKind {
    ImuZro,
    AccelPoses,
    MagManual,
    MagOnline,
    GyroSens,
    TcalBoot,
    TcalRuntime,
}

/// Lifecycle stage of an on-tracker calibration operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerCalibrationEvent {
    Accepted,
    Begin,
    Step,
    End,
    Rejected,
}

/// Terminal or intermediate outcome of an on-tracker calibration operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerCalibrationOutcome {
    None,
    Success,
    Failed,
    Cancelled,
    Skipped,
    Unknown,
}

/// Typed payload of a SlimeNRF firmware tracker event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerFirmwareEventKind {
    Power(TrackerPowerPhase),
    TrackerRest {
        state: TrackerRestState,
        detail: TrackerRestDetail,
    },
    FusionRest {
        state: FusionRestState,
        backend: FusionBackend,
    },
    Calibration {
        kind: TrackerCalibrationKind,
        auto_origin: bool,
        event: TrackerCalibrationEvent,
        outcome: TrackerCalibrationOutcome,
        operation_id: u16,
        phase: u8,
        detail: u8,
    },
    ButtonClickGroup {
        count: u8,
    },
}

/// Decoded SlimeNRF tracker event record forwarded over receiver HID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub struct TrackerFirmwareEvent {
    pub source: TrackerEventSource,
    pub boot_nonce: u32,
    pub event_seq: u16,
    pub kind: TrackerFirmwareEventKind,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum IngressEvent {
    SessionOpened {
        session: SessionId,
        origin: TransportOrigin,
    },
    SessionClosed {
        session: SessionId,
    },
    DongleAttached {
        session: SessionId,
        dongle: DongleId,
        meta: DongleHardwareMeta,
    },
    TrackerRegistered {
        channel: LiveChannel,
        identity: TrackerIdentity,
        meta: TrackerHardwareMeta,
    },
    TrackerUnpaired {
        channel: LiveChannel,
    },
    TrackerStatusUpdated {
        channel: LiveChannel,
        status: TrackerStatus,
        completed_rest_calibration: Option<bool>,
    },
    Sample {
        channel: LiveChannel,
        sample: RawSample,
    },
    WakeOnMotion {
        channel: LiveChannel,
        captured_at: CaptureTime,
        deadline: Option<MonoTime>,
    },
    OcclusionChanged {
        channel: LiveChannel,
        occluded: bool,
    },
    Telemetry {
        channel: LiveChannel,
        captured_at: CaptureTime,
        battery_pct: Option<f32>,
        volts: Option<f32>,
        temp_c: Option<f32>,
        rssi_dbm: Option<i8>,
    },
    /// Counts from the latest packet-loss measurement for this tracker's link.
    PacketLoss {
        channel: LiveChannel,
        captured_at: CaptureTime,
        received: u32,
        lost: u32,
    },
    /// Round-trip latency in milliseconds measured on this tracker's link.
    PingRtt {
        channel: LiveChannel,
        captured_at: CaptureTime,
        rtt_ms: u16,
    },
    /// Firmware-reported remaining battery runtime in microseconds (`None` = N/A).
    BatteryRuntime {
        channel: LiveChannel,
        captured_at: CaptureTime,
        runtime_us: Option<i64>,
    },
    ButtonAction {
        channel: LiveChannel,
        captured_at: CaptureTime,
        button_id: u8,
    },
    /// Firmware tracker lifecycle, rest, or calibration event forwarded by a receiver.
    TrackerEvent {
        channel: LiveChannel,
        captured_at: CaptureTime,
        event: TrackerFirmwareEvent,
    },
    ContinuityGap {
        session: SessionId,
        channel: Option<LiveChannel>,
        dropped_packets: NonZeroU16,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum ResetKind {
    Full,
    Yaw,
    MountingPose { parts: Option<Box<[Bone]>> },
    MountingStep,
    ClearMounting,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum StepMotion {
    #[default]
    Stand,
    Step,
    Bend,
    Heels,
    Arms,
    Lean,
}

/// AutoBone calibration commands for recording, completion, cancellation, and applying proportions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum AutoBoneCommand {
    QueryAvailability,
    StartRecording {
        preserve_user_height: bool,
        epoch: ProfileEpoch,
    },
    FinishRecording {
        job: JobId,
    },
    Cancel {
        job: JobId,
    },
    Apply {
        job: JobId,
        epoch: ProfileEpoch,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum GlovePhase {
    Open,
    Fist,
    Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum CalibrationTarget {
    Guided(u64),
    Height,
    AutoBone(JobId),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum EyeHeightSource {
    #[default]
    Unknown,
    Estimated,
    Measured,
    Manual,
}

impl EyeHeightSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Estimated => "estimated",
            Self::Measured => "measured",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum Command {
    SetCalibrationPaused {
        paused: bool,
        epoch: ProfileEpoch,
        target: CalibrationTarget,
    },
    RetrySave {
        epoch: ProfileEpoch,
        revision: Revision,
    },
    CalibrateGlove {
        phase: GlovePhase,
        epoch: ProfileEpoch,
    },
    AssignTracker {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
    },
    UpdateTracker(TrackerUpdate),
    SwapTrackerAssignments {
        tracker: TrackerKey,
        bone: Bone,
        other: TrackerKey,
        other_bone: Bone,
        epoch: ProfileEpoch,
    },
    ResetTrackerAssignments {
        epoch: ProfileEpoch,
    },
    ManualMounting {
        tracker: TrackerKey,
        mounting: Rotation<SensorSpace, BoneSpace>,
    },
    ManualMountingAtEpoch {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        mounting: Rotation<SensorSpace, BoneSpace>,
        fixed: bool,
    },
    ForgetDevice {
        hardware_id: HardwareTrackerId,
    },
    AllowWifiDevice {
        mac_or_host: Box<str>,
    },
    ForgetWifiDevice {
        mac_or_host: Box<str>,
    },
    RenameDongle {
        id: Box<str>,
        name: Option<Box<str>>,
    },
    RenameTracker {
        id: Box<str>,
        name: Option<Box<str>>,
    },
    SetTrackerMagnetometer {
        id: Box<str>,
        enabled: bool,
    },
    SetTrackerBoneOffset {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Bone,
        offset: [f32; 3],
    },
    SetEngineSetting {
        key: Box<str>,
        json: Box<str>,
    },
    SetBoneRouting {
        bones: Box<[Bone]>,
        output: RoutingOutput,
        enabled: bool,
        epoch: ProfileEpoch,
    },
    UpdateDriverSettings {
        epoch: Option<ProfileEpoch>,
        patch: DriverSettingsPatch,
    },
    SetKeybind {
        id: Box<str>,
        binding: Box<str>,
        delay_secs: f32,
    },
    SetVmcVrmJson {
        vrm_json: Option<Box<str>>,
        epoch: ProfileEpoch,
    },
    SetVrcWarningMuted {
        id: Box<str>,
        muted: bool,
    },
    SetUserEyeHeight {
        eye_height_metres: f32,
        epoch: ProfileEpoch,
    },
    SetBoneProportions {
        updates: Box<[(Box<str>, f32)]>,
        reset_to_defaults: bool,
        epoch: ProfileEpoch,
    },
    CalibrateArmProportionsFromControllers {
        epoch: ProfileEpoch,
    },
    SetChecklistMuted {
        step: Box<str>,
        muted: bool,
    },
    CreateProfile {
        user: bool,
        name: Box<str>,
    },
    DuplicateProfile {
        user: bool,
        source: Box<str>,
        name: Box<str>,
    },
    RenameProfile {
        user: bool,
        old_name: Box<str>,
        new_name: Box<str>,
    },
    DeleteProfile {
        user: bool,
        name: Box<str>,
    },
    Reset(ResetKind),
    CancelStepMounting,
    RepeatStepMotion {
        attempt_id: u64,
        motion: StepMotion,
        retry: u8,
    },
    RetryUnappliedStep {
        attempt_id: u64,
    },
    SetStepSwap {
        attempt_id: u64,
        enabled: bool,
    },
    UndoStepSwap {
        attempt_id: u64,
    },
    SetPauseTracking(bool),
    SetContinuousCalibrationBypass(bool),
    SetTapSetupMode(bool),
    RecenterMocap,
    SwitchSettingsProfile(Box<str>),
    SwitchUserProfile(Box<str>),
    SetErrorReportingConsent {
        allowed: bool,
    },
    ResetSettings,
    StartHeightCalibration,
    CancelHeightCalibration,
    ClearConnectionEvents,
    StartBvhRecording {
        path: PathBuf,
    },
    StopBvhRecording,
    AutoBone(AutoBoneCommand),
    SetGameOffsets {
        offsets: crate::GameOffsets,
        epoch: ProfileEpoch,
    },
    SetMountPosition {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Bone,
        position: Option<[f32; 3]>,
    },
    SetAvatarGameOffsets {
        avatar_id: String,
        offsets: crate::GameOffsets,
        remove: bool,
        epoch: ProfileEpoch,
    },
    SetStandingHeight {
        metres: Option<f32>,
        epoch: ProfileEpoch,
    },
    SaveEyeHeight {
        metres: f32,
        epoch: ProfileEpoch,
    },
    ScaleFromStandingHeight {
        metres: f32,
        epoch: ProfileEpoch,
    },
    StartEyeMeasurement,
    ImportBodyProportions {
        updates: Box<[(Box<str>, f32)]>,
        eye: Option<(f32, EyeHeightSource)>,
        standing: Option<f32>,
        epoch: ProfileEpoch,
    },
    SetMacroProportions {
        hip_height_metres: Option<f32>,
        knee_height_metres: Option<f32>,
        epoch: ProfileEpoch,
    },
    ScaleToEyeHeight {
        epoch: ProfileEpoch,
    },
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct TrackerUpdate {
    pub tracker: TrackerKey,
    pub epoch: ProfileEpoch,
    pub bone: Option<Bone>,
    pub mounting: Option<Rotation<SensorSpace, BoneSpace>>,
    pub fixed: Option<bool>,
    pub name: Option<Box<str>>,
    pub bone_offset: Option<[f32; 3]>,
}

/// Explicit-presence patch for driver settings (atomic across coupled fallback ranges).
#[derive(Debug, Clone, Copy, Default, PartialEq, bincode::Encode, bincode::Decode)]
pub struct DriverSettingsPatch {
    pub enabled: Option<bool>,
    pub send_velocity: Option<bool>,
    pub controller_tracking_fallback: Option<bool>,
    pub controller_tracking_fallback_pose_deadzone: Option<f32>,
    pub controller_tracking_fallback_interpolation: Option<bool>,
    pub controller_tracking_fallback_interpolation_range: Option<f32>,
}

/// Authoritative per-hand engine eligibility state for controller tracking fallback.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
#[repr(u8)]
pub enum FallbackHandAvailability {
    #[default]
    Unknown = 0,
    Ready = 1,
    MissingHandImu = 2,
    MissingArmImu = 3,
    NeedsImuCalibration = 4,
    SourceUnavailable = 5,
    NoPositionalHead = 6,
    DependsOnController = 7,
    Paused = 8,
    ResetInProgress = 9,
}

/// Bounded calibration window opened by a committed `Full` reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct FallbackCalibrationWindow {
    pub full_generation: u64,
    pub opened_at: MonoTime,
    pub expires_at: MonoTime,
}

/// Maximum number of distinct `Driver` channels tracked inline per hand dependency chain.
pub const MAX_FALLBACK_DEP_CHANNELS: usize = 4;

/// Per-hand engine fallback metadata captured atomically with a solved `PoseFrame`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct FallbackHandMeta {
    pub source_epoch: u64,
    pub availability: FallbackHandAvailability,
    /// Bitset of bones (`1 << bone.index()`) that contributed to this hand's solved pose.
    pub dependency_bones: u64,
    /// Active `TransportOrigin::Driver` channels that contributed to any bone in `dependency_bones`.
    pub dependency_driver_channels: [Option<LiveChannel>; MAX_FALLBACK_DEP_CHANNELS],
    /// True if more than `MAX_FALLBACK_DEP_CHANNELS` driver channels contributed (fail closed).
    pub dependency_driver_overflow: bool,
    pub calibration_window: Option<FallbackCalibrationWindow>,
}

/// Physical arm-chain capability tier available on one side for short controller occlusions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
#[repr(u8)]
pub enum FallbackChainTier {
    #[default]
    None = 0,
    FullThreeImu = 1,
    TwoImuArm = 2,
    OneImuUpperArm = 3,
}

/// Direct non-imputed IMU observation bitflags captured before arm imputation.
pub const FALLBACK_OBS_UPPER_ARM: u8 = 1 << 0;
pub const FALLBACK_OBS_LOWER_ARM: u8 = 1 << 1;
pub const FALLBACK_OBS_HAND: u8 = 1 << 2;
pub const FALLBACK_OBS_SHOULDER: u8 = 1 << 3;
pub const FALLBACK_OBS_TORSO: u8 = 1 << 4;

/// Independent un-leaded pure-IMU physical arm geometry in standing space (zero main-IK velocities).
#[derive(Debug, Clone, Copy, Default, PartialEq, bincode::Encode, bincode::Decode)]
pub struct FallbackArmAnchor {
    /// Physical shoulder pivot (`UpperArm.head`) in standing space.
    pub shoulder_pos: [f32; 3],
    /// Physical elbow joint (`UpperArm.tail`) in standing space.
    pub elbow_pos: [f32; 3],
    /// Physical wrist joint (`LowerArm.tail`, never `Hand.tail`) in standing space.
    pub wrist_pos: [f32; 3],
    /// Upper-arm world segment rotation `[x, y, z, w]`.
    pub upper_arm_rot_xyzw: [f32; 4],
    /// Lower-arm (forearm) world segment rotation `[x, y, z, w]`.
    pub lower_arm_rot_xyzw: [f32; 4],
    /// Configured physical upper-arm length in metres.
    pub upper_arm_length_m: f32,
    /// Configured physical forearm length in metres.
    pub lower_arm_length_m: f32,
    /// Direct non-imputed sensor observation bitflags (`FALLBACK_OBS_*`).
    pub direct_obs_mask: u8,
    /// Age in milliseconds of the oldest required physical arm segment observation.
    pub max_arm_obs_age_ms: u16,
}

/// Reduced-chain per-hand eligibility metadata, kept separate from V1 three-IMU `FallbackHandMeta`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct FallbackReducedHandMeta {
    pub chain_tier: FallbackChainTier,
    pub availability: FallbackHandAvailability,
    pub source_epoch: u64,
    pub has_torso_observation: bool,
    /// Bitset of bones (`1 << bone.index()`) contributing to this reduced arm chain.
    pub dependency_bones: u64,
    /// Active `TransportOrigin::Driver` channels contributing to `dependency_bones`.
    pub dependency_driver_channels: [Option<LiveChannel>; MAX_FALLBACK_DEP_CHANNELS],
    /// True if more than `MAX_FALLBACK_DEP_CHANNELS` driver channels contributed (fail closed).
    pub dependency_driver_overflow: bool,
}

/// Independent wrist observation in the same solve as the physical arm.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct GameWrist {
    pub position: Point<WorldSpace>,
    pub source: TrackerKey,
    pub at: PoseTime,
}

/// Standing-space device pose before grip, mounting or bone offsets.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct RoomController {
    pub position: Point<WorldSpace>,
    pub rotation: Rotation<SensorSpace, WorldSpace>,
}

/// Physical support weights, from free motion (0) to planted (1).
#[derive(Debug, Clone, Copy, Default, PartialEq, bincode::Encode, bincode::Decode)]
pub struct GameSupport {
    pub foot: f32,
    pub knee: f32,
}

/// Engine-side observations and fallback state captured atomically alongside `PoseFrame`.
#[derive(Debug, Clone, Copy, Default, PartialEq, bincode::Encode, bincode::Decode)]
pub struct FallbackFrameMeta {
    pub full_reset_generation: u64,
    pub tracking_paused: bool,
    /// Direct measurements per hand: thumb through little finger, base to tip (bits 0–14), wrist IMU (15).
    pub hand_coverage: [u16; 2],
    pub left: FallbackHandMeta,
    pub right: FallbackHandMeta,
    /// Un-leaded fallback hand bone states `[LeftHand, RightHand]`.
    pub fallback_hands: [Option<BoneState>; 2],
    /// Reduced-chain per-hand eligibility `[Left, Right]` (never alters V1 3-IMU eligibility).
    pub left_reduced: FallbackReducedHandMeta,
    pub right_reduced: FallbackReducedHandMeta,
    /// Independent un-leaded pure-IMU physical arm anchors `[Left, Right]` (zero main-IK velocities).
    pub fallback_arms: [Option<FallbackArmAnchor>; 2],
    /// Tracked wrists `[Left, Right]`, never inferred from the fallback arms.
    pub game_wrists: [Option<GameWrist>; 2],
    pub game_support: [GameSupport; 2],
    pub room_head: bool,
    pub room_controllers: [Option<RoomController>; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum CommandReceipt {
    Applied { accepted_rev: Revision },
    Unchanged { current_rev: Revision },
    JobStarted { job: JobId, accepted_rev: Revision },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    NotFound,
    StaleEpoch,
    Precondition(&'static str),
    Busy,
    ShuttingDown,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("target not found"),
            Self::StaleEpoch => f.write_str("stale profile epoch"),
            Self::Precondition(msg) => write!(f, "precondition not met: {msg}"),
            Self::Busy => f.write_str("command admission queue full"),
            Self::ShuttingDown => f.write_str("engine shutting down"),
        }
    }
}

impl std::error::Error for CommandError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_outputs_select_independent_mask_bits() {
        let outputs = [
            RoutingOutput::Driver,
            RoutingOutput::VrChat,
            RoutingOutput::Vmc,
        ];
        assert_eq!(outputs.map(RoutingOutput::bit), [1, 2, 4]);

        let mask = (ROUTE_DRIVER | ROUTE_VRCHAT | ROUTE_VMC) & !RoutingOutput::VrChat.bit();
        assert_eq!(
            outputs.map(|output| mask & output.bit() != 0),
            [true, false, true]
        );
    }

    #[test]
    fn status_predicates_match_server_rewrite() {
        for status in [
            ActiveStatus::Ok,
            ActiveStatus::Sleeping,
            ActiveStatus::TimedOut,
        ] {
            let tracker = TrackerStatus::Active(status);
            assert_eq!(tracker.active(), Some(status));
            assert!(tracker.is_present());
        }
        assert!(TrackerStatus::Occluded.active().is_none());
        assert!(TrackerStatus::Occluded.is_present());
        assert!(!TrackerStatus::Disconnected.is_present());
    }
}
