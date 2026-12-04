//! Tracker samples, engine inputs, and solved pose snapshots.

use std::fmt;
use std::num::NonZeroU16;
use std::path::PathBuf;

use crate::{
    BONE_COUNT, Bone, BoneSpace, BoneState, CaptureTime, DongleId, HardwareTrackerId, JobId,
    LiveChannel, MonoTime, Point, PoseTime, ProfileEpoch, RawRotation, Revision, Rotation,
    SensorSpace, SessionId, TrackerIdentity, TrackerKey, Vector, WorldSpace,
};

/// Statuses counted as active inputs by the skeleton solver and Stay Aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActiveStatus {
    Ok,
    Sleeping,
    TimedOut,
}

/// Domain tracker status encoding exact active vs present predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseFrame {
    pub sequence: u64,
    pub profile_epoch: ProfileEpoch,
    pub topology_revision: Revision,
    pub solved_at: PoseTime,
    pub bones: [BoneState; BONE_COUNT],
    pub head_position: Option<Point<WorldSpace>>,
}

#[derive(Debug, Clone)]
pub struct RawSample {
    pub captured_at: CaptureTime,
    pub pose_time: PoseTime,
    pub rotation: Option<RawRotation>,
    pub position: Option<Point<WorldSpace>>,
    pub accel_mps2: Option<Vector<SensorSpace>>,
    pub mag_ut: Option<Vector<SensorSpace>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportOrigin {
    Udp,
    HidLegacy,
    HidV3,
    Driver,
    VrChatOsc,
    Vmc,
}

pub const ROUTE_DRIVER: u8 = 1 << 0;
pub const ROUTE_VRCHAT: u8 = 1 << 1;
pub const ROUTE_VMC: u8 = 1 << 2;

/// Output selected by a bit in a bone's routing mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RoutingOutput {
    Driver = ROUTE_DRIVER,
    VrChat = ROUTE_VRCHAT,
    Vmc = ROUTE_VMC,
}

impl RoutingOutput {
    #[must_use]
    pub const fn bit(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrackerHardwareMeta {
    pub imu_type: u16,
    pub board_type: u16,
    pub custom_board: Option<Box<str>>,
    pub mcu_type: u16,
    pub manufacturer: Option<Box<str>>,
    pub model: Option<Box<str>>,
    pub firmware: Box<str>,
    pub firmware_date: Option<Box<str>>,
    pub protocol_version: Option<u32>,
    pub pairing_id: Option<u8>,
    pub intended_role: Option<Bone>,
    pub intended_bone_offset: Option<[f32; 3]>,
    pub reliable_reference: bool,
    pub has_mag: bool,
    pub mag_enabled: bool,
}

/// Receiver information carried by HID identity reports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

#[derive(Debug, Clone)]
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
    ContinuityGap {
        session: SessionId,
        channel: Option<LiveChannel>,
        dropped_packets: NonZeroU16,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResetKind {
    Full,
    Yaw,
    MountingPose { parts: Option<Box<[Bone]>> },
    MountingStep,
    ClearMounting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StayAlignedPreset {
    Standing,
    SittingChair,
    FlatGround,
    Kneeling,
}

impl StayAlignedPreset {
    /// Profile key used for this Stay Aligned pose.
    #[must_use]
    pub const fn config_key(self) -> &'static str {
        match self {
            Self::Standing => "STANDING",
            Self::SittingChair => "SITTING",
            Self::FlatGround => "FLAT",
            Self::Kneeling => "KNEELING",
        }
    }
}

/// AutoBone calibration commands for recording, completion, cancellation, and applying proportions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone)]
pub enum Command {
    AssignTracker {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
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
    SetPauseTracking(bool),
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
    StayAlignedRecordPose {
        pose: StayAlignedPreset,
    },
    SetStayAlignedPoseEnabled {
        pose: StayAlignedPreset,
        enabled: bool,
    },
    ResetStayAlignedPose {
        pose: StayAlignedPreset,
    },
    CancelStayAlignedPoseRecording,
    ClearConnectionEvents,
    StartBvhRecording {
        path: PathBuf,
    },
    StopBvhRecording,
    AutoBone(AutoBoneCommand),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    fn stay_aligned_presets_use_profile_keys() {
        use StayAlignedPreset::*;

        assert_eq!(
            [Standing, SittingChair, FlatGround, Kneeling].map(StayAlignedPreset::config_key),
            ["STANDING", "SITTING", "FLAT", "KNEELING"]
        );
    }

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
