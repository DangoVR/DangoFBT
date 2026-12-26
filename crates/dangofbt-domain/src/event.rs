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

/// Timeout and sleep-state watchdog strategy for a tracker transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
#[repr(u8)]
pub enum WatchdogPolicy {
    /// Transport manages its own liveness (no engine watchdog).
    None = 0,
    /// Two-stage UDP watchdog (`Ok -> TimedOut -> Disconnected`).
    UdpTwoStage = 1,
    /// Fixed 2 s radio watchdog (`Ok -> Sleeping | TimedOut`).
    RadioFixed2s = 2,
}

/// Capability and behavior flags governing how the engine and state layers treat a transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub struct TransportPolicy {
    flags: u16,
    watchdog: WatchdogPolicy,
    head_priority: Option<u8>,
    route_output: Option<RoutingOutput>,
}

impl TransportPolicy {
    /// External bridge/output rather than a physical wearable IMU.
    pub const EXTERNAL_OUTPUT: u16 = 1 << 0;
    /// Automatically assigns `meta.intended_role` on registration or config import.
    pub const INITIAL_AUTO_ASSIGN_INTENDED_ROLE: u16 = 1 << 1;
    /// Reports linear acceleration in sensor space requiring `TrackerCalibration` rotation.
    pub const SENSOR_SPACE_ACCEL: u16 = 1 << 2;
    /// Participates in rest-calibration, full-reset, and mounting checklist steps.
    pub const CHECKLIST_RADIO: u16 = 1 << 3;
    /// Supports Wake-on-Motion sleep windows, silent timeout wake, stationary hold, and skips offline sibling fallback.
    pub const SUPPORTS_WOM_SLEEP: u16 = 1 << 4;
    /// Requires a fresh post-gap heartbeat during AutoBone recording after a continuity gap.
    pub const NEEDS_HEARTBEAT_AFTER_GAP: u16 = 1 << 5;
    /// Firmware-supplied first-time position auto-assignment alongside the UDP identity gate.
    pub const AUTO_ASSIGN_FIRST_POSITION: u16 = 1 << 6;
    /// Eligible as an AutoBone head source.
    pub const AUTOBONE_HEAD: u16 = 1 << 7;
    /// Eligible as an AutoBone body source.
    pub const AUTOBONE_BODY: u16 = 1 << 8;
    /// Supplies optical room controller poses and fallback dependency channel attribution.
    pub const OPTICAL_ROOM_CONTROLLER: u16 = 1 << 9;
    /// Counts toward SteamVR driver connection status and the Driver-Head route compatibility exception.
    pub const DRIVER_CONNECTION_STATUS: u16 = 1 << 10;
    /// Filters ~100 ms OpenVR head-pose rewinds.
    pub const FILTER_HEAD_REWIND: u16 = 1 << 11;
    /// Deduplicates unchanged polled poses when counting TPS.
    pub const DEDUP_REPEATED_POSES: u16 = 1 << 12;
    /// Counts as an HMD candidate for the unassigned-HMD checklist step.
    pub const CHECKLIST_HMD: u16 = 1 << 13;
    /// Counts as a SteamVR hand controller for the hand-routing checklist step.
    pub const CHECKLIST_HAND_CONTROLLER: u16 = 1 << 14;
    /// Counts as a wearable hand source for the hand-routing checklist step.
    pub const CHECKLIST_WEARABLE_HAND: u16 = 1 << 15;

    /// Baseline policy for an external physical wearable IMU transport.
    #[must_use]
    pub const fn physical_imu() -> Self {
        Self {
            flags: Self::SENSOR_SPACE_ACCEL
                | Self::CHECKLIST_RADIO
                | Self::AUTOBONE_BODY
                | Self::CHECKLIST_WEARABLE_HAND,
            watchdog: WatchdogPolicy::RadioFixed2s,
            head_priority: None,
            route_output: None,
        }
    }

    /// Baseline policy for an external bridge/output transport.
    #[must_use]
    pub const fn external_bridge(output: Option<RoutingOutput>) -> Self {
        Self {
            flags: Self::EXTERNAL_OUTPUT | Self::INITIAL_AUTO_ASSIGN_INTENDED_ROLE,
            watchdog: WatchdogPolicy::None,
            head_priority: None,
            route_output: output,
        }
    }

    /// Sets or clears one or more policy flag bits.
    #[must_use]
    pub const fn with_flag(mut self, flag: u16, enabled: bool) -> Self {
        if enabled {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
        self
    }

    /// Sets the watchdog policy.
    #[must_use]
    pub const fn with_watchdog(mut self, watchdog: WatchdogPolicy) -> Self {
        self.watchdog = watchdog;
        self
    }

    /// Enables or disables Wake-on-Motion sleep handling.
    #[must_use]
    pub const fn with_wom_sleep(self, enabled: bool) -> Self {
        self.with_flag(Self::SUPPORTS_WOM_SLEEP, enabled)
    }

    /// Sets head auto-restore priority (lower number wins; `None` disables auto-restore).
    #[must_use]
    pub const fn with_head_priority(mut self, head_priority: Option<u8>) -> Self {
        self.head_priority = head_priority;
        self
    }

    /// Sets the output route controlled by sessions of this transport.
    #[must_use]
    pub const fn with_route_output(mut self, route_output: Option<RoutingOutput>) -> Self {
        self.route_output = route_output;
        self
    }

    /// Returns the raw capability flag bitmask.
    #[inline]
    #[must_use]
    pub const fn flags(self) -> u16 {
        self.flags
    }

    #[inline]
    #[must_use]
    const fn has(self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    /// True for external bridges/outputs (`Driver | VrChatOsc | Vmc`) rather than physical wearable IMUs.
    #[inline]
    #[must_use]
    pub const fn is_external_output(self) -> bool {
        self.has(Self::EXTERNAL_OUTPUT)
    }

    /// True if registration and config import auto-assign `meta.intended_role`.
    #[inline]
    #[must_use]
    pub const fn auto_assigns_intended_role(self) -> bool {
        self.has(Self::INITIAL_AUTO_ASSIGN_INTENDED_ROLE)
    }

    /// True if acceleration samples arrive in sensor space and must be rotated via `TrackerCalibration`.
    #[inline]
    #[must_use]
    pub const fn accel_in_sensor_space(self) -> bool {
        self.has(Self::SENSOR_SPACE_ACCEL)
    }

    /// True if trackers participate in radio rest-calibration, full-reset, and mounting checklist steps.
    #[inline]
    #[must_use]
    pub const fn checklist_radio(self) -> bool {
        self.has(Self::CHECKLIST_RADIO)
    }

    /// True if the transport uses Wake-on-Motion sleep windows and stationary hold.
    #[inline]
    #[must_use]
    pub const fn supports_wom_sleep(self) -> bool {
        self.has(Self::SUPPORTS_WOM_SLEEP)
    }

    /// True if AutoBone must wait for a post-gap heartbeat after continuity gaps.
    #[inline]
    #[must_use]
    pub const fn needs_heartbeat_after_gap(self) -> bool {
        self.has(Self::NEEDS_HEARTBEAT_AFTER_GAP)
    }

    /// True if first-time firmware position hints may auto-assign an unassigned tracker.
    #[inline]
    #[must_use]
    pub const fn auto_assigns_first_position(self) -> bool {
        self.has(Self::AUTO_ASSIGN_FIRST_POSITION)
    }

    /// True if the transport is valid as an AutoBone head source.
    #[inline]
    #[must_use]
    pub const fn autobone_head(self) -> bool {
        self.has(Self::AUTOBONE_HEAD)
    }

    /// True if the transport is valid as an AutoBone body source.
    #[inline]
    #[must_use]
    pub const fn autobone_body(self) -> bool {
        self.has(Self::AUTOBONE_BODY)
    }

    /// True if the transport provides optical room controller poses and fallback dependency channels.
    #[inline]
    #[must_use]
    pub const fn optical_room_controller(self) -> bool {
        self.has(Self::OPTICAL_ROOM_CONTROLLER)
    }

    /// True if sessions represent the SteamVR driver connection.
    #[inline]
    #[must_use]
    pub const fn is_driver_connection(self) -> bool {
        self.has(Self::DRIVER_CONNECTION_STATUS)
    }

    /// True if head poses undergo OpenVR rewind filtering.
    #[inline]
    #[must_use]
    pub const fn filters_head_rewind(self) -> bool {
        self.has(Self::FILTER_HEAD_REWIND)
    }

    /// True if unchanged polled poses are deduplicated for TPS counting.
    #[inline]
    #[must_use]
    pub const fn dedups_repeated_poses(self) -> bool {
        self.has(Self::DEDUP_REPEATED_POSES)
    }

    /// True if head-intended trackers count as HMDs in the checklist.
    #[inline]
    #[must_use]
    pub const fn checklist_hmd(self) -> bool {
        self.has(Self::CHECKLIST_HMD)
    }

    /// True if hand-assigned trackers count as SteamVR hand controllers in the checklist.
    #[inline]
    #[must_use]
    pub const fn checklist_hand_controller(self) -> bool {
        self.has(Self::CHECKLIST_HAND_CONTROLLER)
    }

    /// True if hand-assigned trackers count as wearable hand sources in the checklist.
    #[inline]
    #[must_use]
    pub const fn checklist_wearable_hand(self) -> bool {
        self.has(Self::CHECKLIST_WEARABLE_HAND)
    }

    /// Watchdog policy applied to sessions of this transport.
    #[inline]
    #[must_use]
    pub const fn watchdog(self) -> WatchdogPolicy {
        self.watchdog
    }

    /// Head auto-restore priority (lower number wins), or `None` if ineligible.
    #[inline]
    #[must_use]
    pub const fn head_priority(self) -> Option<u8> {
        self.head_priority
    }

    /// Output route toggled by sessions of this transport, if any.
    #[inline]
    #[must_use]
    pub const fn route_output(self) -> Option<RoutingOutput> {
        self.route_output
    }
}

/// Source transport for an engine session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TransportOrigin {
    Udp,
    HidLegacy,
    HidV3,
    Driver,
    VrChatOsc,
    Vmc,
    External(TransportPolicy),
}

impl TransportOrigin {
    /// Returns the capability policy governing how the engine and state layers handle this origin.
    #[inline]
    #[must_use]
    pub const fn policy(self) -> TransportPolicy {
        match self {
            Self::Udp => TransportPolicy {
                flags: TransportPolicy::SENSOR_SPACE_ACCEL
                    | TransportPolicy::CHECKLIST_RADIO
                    | TransportPolicy::AUTO_ASSIGN_FIRST_POSITION
                    | TransportPolicy::AUTOBONE_BODY
                    | TransportPolicy::CHECKLIST_WEARABLE_HAND,
                watchdog: WatchdogPolicy::UdpTwoStage,
                head_priority: None,
                route_output: None,
            },
            Self::HidLegacy => TransportPolicy {
                flags: TransportPolicy::SENSOR_SPACE_ACCEL
                    | TransportPolicy::CHECKLIST_RADIO
                    | TransportPolicy::SUPPORTS_WOM_SLEEP
                    | TransportPolicy::AUTOBONE_BODY
                    | TransportPolicy::CHECKLIST_WEARABLE_HAND,
                watchdog: WatchdogPolicy::RadioFixed2s,
                head_priority: Some(3),
                route_output: None,
            },
            Self::HidV3 => TransportPolicy {
                flags: TransportPolicy::SENSOR_SPACE_ACCEL
                    | TransportPolicy::CHECKLIST_RADIO
                    | TransportPolicy::SUPPORTS_WOM_SLEEP
                    | TransportPolicy::NEEDS_HEARTBEAT_AFTER_GAP
                    | TransportPolicy::AUTOBONE_BODY
                    | TransportPolicy::CHECKLIST_WEARABLE_HAND,
                watchdog: WatchdogPolicy::RadioFixed2s,
                head_priority: Some(3),
                route_output: None,
            },
            Self::Driver => TransportPolicy {
                flags: TransportPolicy::EXTERNAL_OUTPUT
                    | TransportPolicy::INITIAL_AUTO_ASSIGN_INTENDED_ROLE
                    | TransportPolicy::AUTOBONE_HEAD
                    | TransportPolicy::AUTOBONE_BODY
                    | TransportPolicy::OPTICAL_ROOM_CONTROLLER
                    | TransportPolicy::DRIVER_CONNECTION_STATUS
                    | TransportPolicy::FILTER_HEAD_REWIND
                    | TransportPolicy::DEDUP_REPEATED_POSES
                    | TransportPolicy::CHECKLIST_HMD
                    | TransportPolicy::CHECKLIST_HAND_CONTROLLER,
                watchdog: WatchdogPolicy::None,
                head_priority: Some(0),
                route_output: Some(RoutingOutput::Driver),
            },
            Self::VrChatOsc => TransportPolicy {
                flags: TransportPolicy::EXTERNAL_OUTPUT
                    | TransportPolicy::INITIAL_AUTO_ASSIGN_INTENDED_ROLE
                    | TransportPolicy::AUTOBONE_HEAD
                    | TransportPolicy::CHECKLIST_HMD,
                watchdog: WatchdogPolicy::None,
                head_priority: Some(1),
                route_output: Some(RoutingOutput::VrChat),
            },
            Self::Vmc => TransportPolicy {
                flags: TransportPolicy::EXTERNAL_OUTPUT
                    | TransportPolicy::INITIAL_AUTO_ASSIGN_INTENDED_ROLE
                    | TransportPolicy::CHECKLIST_WEARABLE_HAND,
                watchdog: WatchdogPolicy::None,
                head_priority: Some(2),
                route_output: Some(RoutingOutput::Vmc),
            },
            Self::External(policy) => policy,
        }
    }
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
    SetGameAvatarName {
        avatar_id: String,
        name: Option<String>,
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

    #[test]
    fn built_in_transport_policies_match_protocol_matrix() {
        let origins = [
            TransportOrigin::Udp,
            TransportOrigin::HidLegacy,
            TransportOrigin::HidV3,
            TransportOrigin::Driver,
            TransportOrigin::VrChatOsc,
            TransportOrigin::Vmc,
        ];
        assert_eq!(
            origins.map(|o| o.policy().is_external_output()),
            [false, false, false, true, true, true]
        );
        assert_eq!(
            origins.map(|o| o.policy().auto_assigns_intended_role()),
            [false, false, false, true, true, true]
        );
        assert_eq!(
            origins.map(|o| o.policy().accel_in_sensor_space()),
            [true, true, true, false, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().checklist_radio()),
            [true, true, true, false, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().supports_wom_sleep()),
            [false, true, true, false, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().needs_heartbeat_after_gap()),
            [false, false, true, false, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().auto_assigns_first_position()),
            [true, false, false, false, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().autobone_head()),
            [false, false, false, true, true, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().autobone_body()),
            [true, true, true, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().optical_room_controller()),
            [false, false, false, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().is_driver_connection()),
            [false, false, false, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().filters_head_rewind()),
            [false, false, false, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().dedups_repeated_poses()),
            [false, false, false, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().checklist_hmd()),
            [false, false, false, true, true, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().checklist_hand_controller()),
            [false, false, false, true, false, false]
        );
        assert_eq!(
            origins.map(|o| o.policy().checklist_wearable_hand()),
            [true, true, true, false, false, true]
        );
        assert_eq!(
            origins.map(|o| o.policy().watchdog()),
            [
                WatchdogPolicy::UdpTwoStage,
                WatchdogPolicy::RadioFixed2s,
                WatchdogPolicy::RadioFixed2s,
                WatchdogPolicy::None,
                WatchdogPolicy::None,
                WatchdogPolicy::None,
            ]
        );
        assert_eq!(
            origins.map(|o| o.policy().head_priority()),
            [None, Some(3), Some(3), Some(0), Some(1), Some(2)]
        );
        assert_eq!(
            origins.map(|o| o.policy().route_output()),
            [
                None,
                None,
                None,
                Some(RoutingOutput::Driver),
                Some(RoutingOutput::VrChat),
                Some(RoutingOutput::Vmc),
            ]
        );
    }

    #[test]
    fn external_transport_policy_builders_and_bincode_round_trip() {
        let imu = TransportPolicy::physical_imu()
            .with_wom_sleep(true)
            .with_watchdog(WatchdogPolicy::UdpTwoStage)
            .with_head_priority(Some(4));
        assert!(!imu.is_external_output());
        assert!(imu.accel_in_sensor_space());
        assert!(imu.checklist_radio());
        assert!(imu.autobone_body());
        assert!(imu.checklist_wearable_hand());
        assert!(imu.supports_wom_sleep());
        assert_eq!(imu.watchdog(), WatchdogPolicy::UdpTwoStage);
        assert_eq!(imu.head_priority(), Some(4));
        assert_eq!(imu.route_output(), None);
        assert_eq!(TransportOrigin::External(imu).policy(), imu);

        let bridge = TransportPolicy::external_bridge(Some(RoutingOutput::Vmc))
            .with_flag(TransportPolicy::CHECKLIST_HMD, true)
            .with_route_output(Some(RoutingOutput::VrChat));
        assert!(bridge.is_external_output());
        assert!(bridge.auto_assigns_intended_role());
        assert!(bridge.checklist_hmd());
        assert!(!bridge.is_driver_connection());
        assert_eq!(bridge.watchdog(), WatchdogPolicy::None);
        assert_eq!(bridge.route_output(), Some(RoutingOutput::VrChat));

        let config = bincode::config::standard();
        for (expected_tag, origin) in [
            (0u8, TransportOrigin::Udp),
            (1, TransportOrigin::HidLegacy),
            (2, TransportOrigin::HidV3),
            (3, TransportOrigin::Driver),
            (4, TransportOrigin::VrChatOsc),
            (5, TransportOrigin::Vmc),
        ] {
            let encoded = bincode::encode_to_vec(origin, config).unwrap();
            assert_eq!(encoded, [expected_tag]);
            let (decoded, _): (TransportOrigin, _) =
                bincode::decode_from_slice(&encoded, config).unwrap();
            assert_eq!(decoded, origin);
        }
        let custom = TransportOrigin::External(imu);
        let encoded = bincode::encode_to_vec(custom, config).unwrap();
        assert_eq!(encoded[0], 6);
        let (decoded, _): (TransportOrigin, _) =
            bincode::decode_from_slice(&encoded, config).unwrap();
        assert_eq!(decoded, custom);
    }
}
