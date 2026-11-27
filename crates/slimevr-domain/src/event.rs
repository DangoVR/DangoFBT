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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackerHardwareMeta {
    pub imu_type: u16,
    pub board_type: u16,
    pub custom_board: Option<Box<str>>,
    pub mcu_type: u16,
    pub firmware: Box<str>,
    pub firmware_date: Option<Box<str>>,
    pub protocol_version: Option<u32>,
    pub intended_role: Option<Bone>,
    pub reliable_reference: bool,
    pub has_mag: bool,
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
    ButtonAction {
        channel: LiveChannel,
        captured_at: CaptureTime,
        button_id: u8,
    },
    ContinuityGap {
        session: SessionId,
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
}

/// AutoBone commands matching current `server-rewrite` protocol reservation.
/// Full pose recording + epoch optimizer is deferred to the Phase-2 AutoBone milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoBoneCommand {
    QueryAvailability,
    Cancel,
}

#[derive(Debug, Clone)]
pub enum Command {
    AssignTracker {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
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
    SetEngineSetting {
        key: Box<str>,
        json: Box<str>,
    },
    SetChecklistMuted {
        step: Box<str>,
        muted: bool,
    },
    CreateProfile {
        user: bool,
        name: Box<str>,
    },
    DeleteProfile {
        user: bool,
        name: Box<str>,
    },
    Reset(ResetKind),
    SetPauseTracking(bool),
    SwitchSettingsProfile(Box<str>),
    SwitchUserProfile(Box<str>),
    StartHeightCalibration,
    CancelHeightCalibration,
    StayAlignedRecordPose {
        pose: StayAlignedPreset,
    },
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
