//! SlimeNRF report negotiation, legacy and v3 packet codecs, and ingress projection.

use std::borrow::Cow;
#[cfg(feature = "hid-v3")]
use std::num::NonZeroU16;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, CaptureTime, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel,
    MonoTime, PoseTime, RawRotation, RawSample, SessionId, TrackerFirmwareEvent,
    TrackerHardwareMeta, TrackerIdentity, TrackerStatus, TransportOrigin, Vector,
};
#[cfg(feature = "hid-v3")]
use dangofbt_domain::{DongleHardwareMeta, DongleId};
#[cfg(feature = "hid-legacy-ext")]
use dangofbt_domain::{
    FusionBackend, FusionRestState, TrackerCalibrationEvent, TrackerCalibrationKind,
    TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEventKind, TrackerPowerPhase,
    TrackerRestDetail, TrackerRestState,
};

pub use crate::FirmwareInfo;
use crate::{DecodeError, tracker_axes};

#[cfg(feature = "hid-legacy-ext")]
mod firmware_info;
#[cfg(feature = "hid-legacy-ext")]
pub use firmware_info::FirmwareInfoAssembler;

pub const RECEIVER_OTA_ID: u8 = 0xFE;
pub const HID_REPORT_SIZE: usize = 64;
pub const SLIMENRF_VID: u16 = 0x1209;
pub const SLIMENRF_RECEIVER_PID: u16 = 0x7690;
pub const SLIMENRF_RECEIVER_BOOTLOADER_PID: u16 = 0x7691;
pub const SLIMENRF_DIRECT_TRACKER_PID: u16 = 0x7692;
pub const SLIMENRF_TRACKER_BOOTLOADER_PID: u16 = 0x7693;
pub const GESTURES_D2XX_VID: u16 = 0x4E76;
pub const GESTURES_D2XX_PID_BASE: u16 = 0xD200;
pub const GESTURES_D2XX_PID_MASK: u16 = 0xFF00;
pub const SLIME_HID_SERVER_HELLO: [u8; 5] = [0, 204, 3, 1, 0];
pub const RCV_HID_TYPE_CMD: u8 = 254;
pub const RCV_HID_TYPE_CMD_ACK: u8 = 251;
pub const RCV_HID_OP_TRACKER_EVENTS: u8 = 224;
pub const RCV_HID_OP_TRACKER_EVENT: u8 = 225;
pub const RCV_HID_OP_TRACKER_OBSERVATION: u8 = 226;
pub const TRACKER_EVENT_VERSION: u8 = 1;
pub const TRACKER_EVENT_ACTION_QUERY: u8 = 0;
pub const TRACKER_EVENT_ACTION_SUBSCRIBE: u8 = 1;
pub const TRACKER_EVENT_ACTION_RENEW: u8 = 2;
pub const TRACKER_EVENT_ACTION_UNSUBSCRIBE: u8 = 3;
pub const TRACKER_EVENT_MASK_ALL: u8 = 0x1f;
pub const TRACKER_EVENT_STATUS_OK: u8 = 0;
pub const TRACKER_EVENT_STATUS_ENOENT: u8 = 4;
const LEGACY_PACKET_SIZE: usize = 16;
const ALL_TRACKERS: u8 = 255;
#[cfg(feature = "hid-v3")]
const HID_TIME_UNKNOWN: u64 = u32::MAX as u64;
#[cfg(feature = "hid-v3")]
const SEQ_LATE_WINDOW: u8 = 32;
#[cfg(feature = "hid-v3")]
const PACKET_LOSS_WINDOW: Duration = Duration::from_secs(1);
#[cfg(feature = "hid-legacy-ext")]
const TRACKER_EVENT_WOM_ADVANCE: Duration = Duration::from_secs(5);

/// Arrival and optional synchronized capture clocks for a single HID IN report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportTiming {
    pub captured_at: CaptureTime,
    pub pose_time: Option<PoseTime>,
}

impl From<CaptureTime> for ReportTiming {
    fn from(captured_at: CaptureTime) -> Self {
        Self {
            captured_at,
            pose_time: None,
        }
    }
}

/// Protocol version selected by host negotiation or first-report auto-detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidProtocolVersion {
    DetectingFirstReport,
    LegacyV2,
    V3,
}

/// Role of a supported SlimeNRF or compatible USB HID device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlimeNrfHidRole {
    /// Wireless receiver dongle (always enabled).
    Receiver,
    /// Direct USB tracker (gated behind the trackers-over-HID setting).
    DirectTracker,
}

fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    let needle = needle.as_bytes();
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

/// Returns whether a USB product descriptor identifies a SlimeNRF receiver
/// rather than a direct USB tracker.
///
/// `"receiver"` takes precedence (e.g. `Dawn Tracker nRF Receiver 2`), while
/// `"dongle"` only matches when `"tracker"` is absent so direct trackers such
/// as `SlimeNRF Tracker nRF52840 Dongle` remain gated behind `trackersOverHid`.
#[must_use]
pub fn is_slimenrf_receiver_product(product: Option<&str>) -> bool {
    product.is_some_and(|name| {
        if contains_ascii_ignore_case(name, "receiver") {
            true
        } else {
            contains_ascii_ignore_case(name, "dongle")
                && !contains_ascii_ignore_case(name, "tracker")
        }
    })
}

/// Classifies a USB HID device as a receiver or an opt-in direct tracker.
///
/// Under VID `0x1209`, `0x7690` is the standard receiver PID; `0x7691` and
/// `0x7693` are UF2 bootloader PIDs (which expose no HID interface) and are
/// accepted as receivers when misconfigured receiver firmware enumerates HID.
/// `0x7692` is classified as a receiver only when `product` identifies a
/// receiver/dongle without `"tracker"`.
#[must_use]
pub fn classify_slimenrf_hid_device(
    vid: u16,
    pid: u16,
    product: Option<&str>,
) -> Option<SlimeNrfHidRole> {
    match (vid, pid) {
        (
            SLIMENRF_VID,
            SLIMENRF_RECEIVER_PID
            | SLIMENRF_RECEIVER_BOOTLOADER_PID
            | SLIMENRF_TRACKER_BOOTLOADER_PID,
        ) => Some(SlimeNrfHidRole::Receiver),
        (SLIMENRF_VID, SLIMENRF_DIRECT_TRACKER_PID) => {
            if is_slimenrf_receiver_product(product) {
                Some(SlimeNrfHidRole::Receiver)
            } else {
                Some(SlimeNrfHidRole::DirectTracker)
            }
        }
        (GESTURES_D2XX_VID, p) if (p & GESTURES_D2XX_PID_MASK) == GESTURES_D2XX_PID_BASE => {
            Some(SlimeNrfHidRole::Receiver)
        }
        _ => None,
    }
}

/// Returns whether `(vid, pid, product)` identifies a `0x1209` SlimeNRF receiver
/// (including misconfigured `0x7691`–`0x7693` receivers, excluding direct trackers).
#[must_use]
pub fn is_slimenrf_hid_receiver(vid: u16, pid: u16, product: Option<&str>) -> bool {
    vid == SLIMENRF_VID
        && matches!(
            classify_slimenrf_hid_device(vid, pid, product),
            Some(SlimeNrfHidRole::Receiver)
        )
}

/// Server-to-dongle HID commands encoded as a pure 64-byte USB output payload.
/// Transports that require a leading HID report ID byte prepend `0` themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Legacy fixed 5-byte hello template (`seq = 0`, `flags = 0`, `time = 0`).
    ServerHello,
    /// V3 `HELLO_DONGLE` (packet 204): command sequence, `send_all` flag, and Unix ms timestamp.
    HelloDongle {
        seq: u8,
        send_all: bool,
        server_time_ms: u64,
    },
    /// V3 `HELLO_TRACKER` (packet 50): asks a connected tracker for DeviceInfo/SensorInfo.
    HelloTracker {
        seq: u8,
        tracker: u8,
        server_time_ms: u64,
    },
    /// V3 `SEND_TRACKERS_LIST` (packet 207).
    SendTrackersList { seq: u8 },
    /// Legacy OTA/firmware info query (`0xF0`, target slot or `RECEIVER_OTA_ID`).
    QueryFirmwareInfo { target: u8 },
    /// V3 `CLEAR_PAIRING` (packet 206).
    ClearPairing { seq: u8, tracker: Option<u8> },
    /// Legacy extended `TRACKER_EVENTS` control envelope (`RCV_HID_TYPE_CMD`).
    TrackerEventsControl {
        seq: u8,
        action: u8,
        target: u8,
        mask: u8,
    },
}

impl Command {
    #[must_use]
    pub const fn query_tracker_events(seq: u8) -> Self {
        Self::TrackerEventsControl {
            seq,
            action: TRACKER_EVENT_ACTION_QUERY,
            target: ALL_TRACKERS,
            mask: 0,
        }
    }

    #[must_use]
    pub const fn subscribe_tracker_events(seq: u8, mask: u8) -> Self {
        Self::TrackerEventsControl {
            seq,
            action: TRACKER_EVENT_ACTION_SUBSCRIBE,
            target: ALL_TRACKERS,
            mask,
        }
    }

    #[must_use]
    pub const fn renew_tracker_events(seq: u8, mask: u8) -> Self {
        Self::TrackerEventsControl {
            seq,
            action: TRACKER_EVENT_ACTION_RENEW,
            target: ALL_TRACKERS,
            mask,
        }
    }

    #[must_use]
    pub const fn unsubscribe_tracker_events(seq: u8) -> Self {
        Self::TrackerEventsControl {
            seq,
            action: TRACKER_EVENT_ACTION_UNSUBSCRIBE,
            target: ALL_TRACKERS,
            mask: 0,
        }
    }

    #[must_use]
    pub fn encode(self) -> [u8; HID_REPORT_SIZE] {
        let mut bytes = [0; HID_REPORT_SIZE];
        match self {
            Self::ServerHello => bytes[..5].copy_from_slice(&SLIME_HID_SERVER_HELLO),
            Self::HelloDongle {
                seq,
                send_all,
                server_time_ms,
            } => {
                bytes[0] = seq;
                bytes[1] = 204;
                bytes[2] = 3;
                bytes[3] = 1;
                bytes[4] = u8::from(send_all);
                bytes[5..13].copy_from_slice(&server_time_ms.to_le_bytes());
            }
            Self::HelloTracker {
                seq,
                tracker,
                server_time_ms,
            } => {
                bytes[0] = seq;
                bytes[1] = 50;
                bytes[2] = tracker;
                bytes[3] = 3;
                bytes[4] = 1;
                bytes[5] = 0x80;
                bytes[6..14].copy_from_slice(&server_time_ms.to_le_bytes());
            }
            Self::SendTrackersList { seq } => {
                bytes[0] = seq;
                bytes[1] = 207;
            }
            Self::QueryFirmwareInfo { target } => bytes[0..2].copy_from_slice(&[0xF0, target]),
            Self::ClearPairing { seq, tracker } => {
                bytes[0] = seq;
                bytes[1] = 206;
                bytes[2] = tracker.unwrap_or(ALL_TRACKERS);
            }
            Self::TrackerEventsControl {
                seq,
                action,
                target,
                mask,
            } => {
                bytes[0] = RCV_HID_TYPE_CMD;
                bytes[1] = seq;
                bytes[2] = RCV_HID_OP_TRACKER_EVENTS;
                bytes[3] = 0;
                bytes[4] = TRACKER_EVENT_VERSION;
                bytes[5] = action;
                bytes[6] = target;
                bytes[7] = mask;
            }
        }
        bytes
    }
}

/// Control-channel ACK returned by a SlimeNRF receiver for `RCV_HID_OP_TRACKER_EVENTS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackerEventsAck {
    pub seq: u8,
    pub status: u8,
    pub version: u8,
    pub capabilities: u8,
    pub lease_ms: u16,
    pub filter: u8,
    pub active: bool,
    pub kind_mask: u8,
}

impl TrackerEventsAck {
    #[must_use]
    pub const fn supports_tracker_events(self) -> bool {
        self.status == TRACKER_EVENT_STATUS_OK
            && self.version == TRACKER_EVENT_VERSION
            && (self.capabilities & 0x01) != 0
    }
}

/// Raw dongle information subtypes of v3 packet 205.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DongleInfo<'a> {
    Basic {
        hardware_id: u64,
        hardware_type: u8,
        hardware_revision: u8,
        protocol_version: Option<u8>,
    },
    Model(Cow<'a, str>),
    Manufacturer(Cow<'a, str>),
    FirmwareVersion(Cow<'a, str>),
    FirmwareDate {
        unix_seconds: i64,
    },
    CustomHardwareType(Cow<'a, str>),
}

/// Shared device metadata. Firmware date uses the wire representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrackerInfo {
    pub board_type: u8,
    pub mcu_type: u8,
    pub firmware_version: [u8; 3],
    pub firmware_date_packed: u16,
}

impl TrackerInfo {
    /// Expands the packed firmware date into year, month and day.
    #[must_use]
    pub const fn firmware_date(self) -> (u16, u8, u8) {
        let raw = self.firmware_date_packed;
        (2020 + (raw >> 9), ((raw >> 5) & 15) as u8, (raw & 31) as u8)
    }
}

/// Motion after the protocol's IMU-to-tracking quaternion basis conversion.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    pub sensor: Option<u8>,
    pub rotation_xyzw: Option<[f32; 4]>,
    pub acceleration: Option<[f32; 3]>,
    pub magnetometer: Option<[f32; 3]>,
}

/// Battery, temperature, and link readings carried alongside tracker data.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Telemetry {
    /// Fraction in `0..=1` for calibrated batteries.
    pub battery_level: Option<f32>,
    pub volts: Option<f32>,
    pub sensor_temp_c: Option<f32>,
    pub rssi_dbm: Option<i16>,
}

/// Metadata forwarded by v3 sensor info, or embedded in legacy device info.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SensorInfo {
    pub imu_type: u8,
    pub mag_status: u8,
    pub state: u8,
    pub default_body_position: u8,
}

/// A legacy bitfield update and big-endian WOM timeout, optionally accompanied by motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyAction {
    pub buttons: u8,
    pub timeout_ms: u16,
}

/// A tracker-naming packet body. Raw data not represented by the engine remains available here.
#[derive(Debug, Clone, PartialEq)]
pub enum TrackerData<'a> {
    LegacyRegister {
        address: [u8; 6],
        bootloader_version: Option<[u8; 3]>,
    },
    LegacyInfo {
        tracker: TrackerInfo,
        sensor: SensorInfo,
        telemetry: Telemetry,
    },
    LegacyStatus {
        status: u8,
        rssi_dbm: i16,
        received: u8,
        lost: u8,
    },
    LegacyRuntime {
        runtime: u64,
    },
    LegacyMotion {
        motion: Motion,
        telemetry: Option<Telemetry>,
        action: Option<LegacyAction>,
    },
    LegacyAction {
        action: LegacyAction,
        rssi_dbm: i16,
    },
    LegacyTrackerEvent(TrackerFirmwareEvent),
    Motion(Motion),
    Rssi(i16),
    DeviceInfo {
        hardware_id: u64,
        protocol: u8,
        board_revision: u8,
        device_type: u8,
        tracker: TrackerInfo,
        sensor_count: u8,
    },
    CustomBoardId(Cow<'a, str>),
    SensorInfo {
        sensor: u8,
        info: SensorInfo,
        target_tps: u16,
    },
    DeviceState {
        telemetry: Telemetry,
        device_temp_c: Option<f32>,
        state: u8,
        runtime_seconds: Option<u64>,
    },
    Timeout {
        reason: u8,
        milliseconds: Option<u64>,
    },
    Button {
        id: u8,
        state: u8,
    },
    TrackerList {
        hardware_id: u64,
        sensor_count: u8,
        state: u8,
    },
}

/// Decoded packet in report order.
#[derive(Debug, Clone, PartialEq)]
pub enum Packet<'a> {
    Tracker {
        slot: u8,
        sequence: u8,
        data: TrackerData<'a>,
    },
    Dongle {
        sequence: u8,
        info: DongleInfo<'a>,
    },
    DongleEventsAck(TrackerEventsAck),
}

fn read_i16(bytes: &[u8]) -> i16 {
    i16::from_le_bytes([bytes[0], bytes[1]])
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_u64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(std::array::from_fn(|index| bytes[index]))
}

fn fixed_vector(bytes: &[u8], scale: f32) -> [f32; 3] {
    std::array::from_fn(|index| f32::from(read_i16(&bytes[index * 2..])) * scale)
}

fn q15_rotation(bytes: &[u8]) -> [f32; 4] {
    tracker_axes(std::array::from_fn(|index| {
        f32::from(read_i16(&bytes[index * 2..])) / 32768.0
    }))
}

/// Decodes a legacy little-endian 10/11/11 exponential-map word in tracking axes.
#[must_use]
pub fn exp_map_rotation(word: u32) -> [f32; 4] {
    let x = (word & 1023) as f32 / 512.0 - 1.0;
    let y = ((word >> 10) & 2047) as f32 / 1024.0 - 1.0;
    let z = (word >> 21) as f32 / 1024.0 - 1.0;
    let length_sq = x * x + y * y + z * z;
    let inv_length = (length_sq + 1e-6).sqrt().recip();
    let angle = std::f32::consts::FRAC_PI_2 * length_sq * inv_length;
    let (s, c) = angle.sin_cos();
    let k = s * inv_length;
    tracker_axes([k * x, k * y, k * z, c])
}

fn voltage(raw: u8) -> f32 {
    (f32::from(raw) + 245.0) / 100.0
}

fn legacy_telemetry(raw: &[u8]) -> Telemetry {
    Telemetry {
        battery_level: (raw[2] != 128).then(|| f32::from(raw[2] & 127) / 100.0),
        volts: Some(voltage(raw[3])),
        sensor_temp_c: (raw[4] != 0).then(|| (f32::from(raw[4]) - 128.0) * 0.5 + 25.0),
        rssi_dbm: Some(-i16::from(raw[15])),
    }
}

#[cfg(feature = "hid-legacy")]
fn uf2_version(bytes: &[u8]) -> Option<[u8; 3]> {
    let [0xB1, major, minor, patch] = bytes else {
        return None;
    };
    let version = [*major, *minor, *patch];
    (version != [0; 3]).then_some(version)
}

#[cfg(feature = "hid-legacy-ext")]
fn decode_tracker_events_ack(raw: &[u8]) -> Option<TrackerEventsAck> {
    if raw[0] != RCV_HID_TYPE_CMD_ACK || raw[1] == 0 || raw[2] != RCV_HID_OP_TRACKER_EVENTS {
        return None;
    }
    Some(TrackerEventsAck {
        seq: raw[1],
        status: raw[3],
        version: raw[4],
        capabilities: raw[5],
        lease_ms: u16::from_le_bytes([raw[12], raw[13]]),
        filter: raw[14],
        active: (raw[15] & 0x01) != 0,
        kind_mask: raw[15] >> 1,
    })
}

#[cfg(feature = "hid-legacy-ext")]
fn decode_legacy_tracker_event(raw: &[u8]) -> Option<(u8, TrackerFirmwareEvent)> {
    if raw[0] != RCV_HID_TYPE_CMD_ACK || raw[1] != 0 {
        return None;
    }
    let source = match raw[2] {
        RCV_HID_OP_TRACKER_EVENT => TrackerEventSource::Tracker,
        RCV_HID_OP_TRACKER_OBSERVATION => TrackerEventSource::Receiver,
        _ => return None,
    };
    let event_code = raw[3] & 0x0f;
    let outcome_code = raw[3] >> 4;
    let tracker_id = raw[4];
    let boot_nonce = read_u32(&raw[5..]);
    if boot_nonce == 0 || tracker_id >= 16 {
        return None;
    }
    let event_seq = u16::from_le_bytes([raw[9], raw[10]]);
    let operation_id = u16::from_le_bytes([raw[11], raw[12]]);
    let raw_kind = raw[13];
    let phase = raw[14];
    let detail = raw[15];

    let base_kind = raw_kind & 0x7f;
    let kind = if (1..=7).contains(&base_kind) {
        if operation_id == 0 {
            return None;
        }
        let cal_kind = match base_kind {
            1 => TrackerCalibrationKind::ImuZro,
            2 => TrackerCalibrationKind::AccelPoses,
            3 => TrackerCalibrationKind::MagManual,
            4 => TrackerCalibrationKind::MagOnline,
            5 => TrackerCalibrationKind::GyroSens,
            6 => TrackerCalibrationKind::TcalBoot,
            7 => TrackerCalibrationKind::TcalRuntime,
            _ => unreachable!(),
        };
        let event = match event_code {
            1 => TrackerCalibrationEvent::Accepted,
            2 => TrackerCalibrationEvent::Begin,
            3 => TrackerCalibrationEvent::Step,
            4 => TrackerCalibrationEvent::End,
            5 => TrackerCalibrationEvent::Rejected,
            _ => return None,
        };
        let outcome = match outcome_code {
            0 => TrackerCalibrationOutcome::None,
            1 => TrackerCalibrationOutcome::Success,
            2 => TrackerCalibrationOutcome::Failed,
            3 => TrackerCalibrationOutcome::Cancelled,
            4 => TrackerCalibrationOutcome::Skipped,
            5 => TrackerCalibrationOutcome::Unknown,
            _ => return None,
        };
        TrackerFirmwareEventKind::Calibration {
            kind: cal_kind,
            auto_origin: (raw_kind & 0x80) != 0,
            event,
            outcome,
            operation_id,
            phase,
            detail,
        }
    } else {
        let valid_outcome =
            outcome_code == 0 || (source == TrackerEventSource::Receiver && outcome_code == 5);
        if operation_id != 0 || !valid_outcome {
            return None;
        }
        match raw_kind {
            0x20 if event_code == 6 => {
                let state = match phase {
                    0 => TrackerRestState::NotRest,
                    1 => TrackerRestState::Rest,
                    2 => TrackerRestState::Unknown,
                    _ => return None,
                };
                let detail = match detail {
                    0 => TrackerRestDetail::Observed,
                    1 => TrackerRestDetail::Reset,
                    2 => TrackerRestDetail::Suspended,
                    3 => TrackerRestDetail::NoFreshFrame,
                    4 => TrackerRestDetail::Initializing,
                    _ => return None,
                };
                TrackerFirmwareEventKind::TrackerRest { state, detail }
            }
            0x21 if event_code == 6 => {
                let state = match phase {
                    0 => FusionRestState::NotRestDetected,
                    1 => FusionRestState::RestDetected,
                    2 => FusionRestState::Unknown,
                    3 => FusionRestState::Unavailable,
                    _ => return None,
                };
                let backend = match detail {
                    0 => FusionBackend::Unknown,
                    1 => FusionBackend::Vqf,
                    2 => FusionBackend::Eqf,
                    _ => return None,
                };
                TrackerFirmwareEventKind::FusionRest { state, backend }
            }
            0x30 if event_code == 7 => {
                let power = match phase {
                    1 if detail <= 2 => TrackerPowerPhase::WillWom {
                        forced: detail == 2,
                    },
                    2 if detail == 0 => TrackerPowerPhase::WillShutdown,
                    3 if detail == 0 => TrackerPowerPhase::Boot,
                    4 if detail == 0 => TrackerPowerPhase::Wake,
                    5 if detail == 0 => TrackerPowerPhase::WillReboot,
                    6 if detail <= 2 => TrackerPowerPhase::WomCancelled {
                        forced: detail == 2,
                    },
                    7 if detail == 0 => TrackerPowerPhase::WatchdogReset,
                    _ => return None,
                };
                TrackerFirmwareEventKind::Power(power)
            }
            0x31 if event_code == 7 && phase == 1 && detail != 0 => {
                TrackerFirmwareEventKind::ButtonClickGroup { count: detail }
            }
            _ => return None,
        }
    };
    Some((
        tracker_id,
        TrackerFirmwareEvent {
            source,
            boot_nonce,
            event_seq,
            kind,
        },
    ))
}

fn legacy_data(raw: &[u8]) -> Option<TrackerData<'_>> {
    let rssi_dbm = -i16::from(raw[15]);
    let action = || LegacyAction {
        buttons: raw[2],
        timeout_ms: u16::from_be_bytes([raw[3], raw[4]]),
    };
    let raw_type = raw[0];
    Some(match raw_type {
        0 => TrackerData::LegacyInfo {
            tracker: TrackerInfo {
                board_type: raw[5],
                mcu_type: raw[6],
                firmware_version: [raw[12], raw[13], raw[14]],
                firmware_date_packed: u16::from_le_bytes([raw[10], raw[11]]),
            },
            sensor: SensorInfo {
                imu_type: raw[8],
                mag_status: raw[9],
                ..SensorInfo::default()
            },
            telemetry: legacy_telemetry(raw),
        },
        1 | 2 | 4 | 7 => {
            let exp_map = matches!(raw_type, 2 | 7);
            let rotation = if exp_map {
                exp_map_rotation(read_u32(&raw[5..]))
            } else {
                q15_rotation(&raw[2..])
            };
            let mut motion = Motion {
                rotation_xyzw: Some(rotation),
                ..Motion::default()
            };
            if raw_type == 4 {
                motion.magnetometer = Some(fixed_vector(&raw[10..], 1000.0 / 1024.0));
            } else {
                motion.acceleration = Some(fixed_vector(
                    &raw[if exp_map { 9 } else { 10 }..],
                    1.0 / 128.0,
                ));
            }
            TrackerData::LegacyMotion {
                motion,
                telemetry: match raw_type {
                    2 => Some(legacy_telemetry(raw)),
                    7 => Some(Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    }),
                    _ => None,
                },
                action: (raw_type == 7).then(action),
            }
        }
        3 => TrackerData::LegacyStatus {
            status: raw[2],
            rssi_dbm,
            received: raw[4],
            lost: raw[5],
        },
        5 => TrackerData::LegacyRuntime {
            runtime: read_u64(&raw[2..]),
        },
        6 => TrackerData::LegacyAction {
            action: action(),
            rssi_dbm,
        },
        #[cfg(feature = "hid-legacy")]
        255 => TrackerData::LegacyRegister {
            address: std::array::from_fn(|index| raw[7 - index]),
            bootloader_version: uf2_version(&raw[8..12]),
        },
        _ => return None,
    })
}

#[cfg(feature = "hid-v3")]
fn dongle_info(raw: &[u8]) -> Option<DongleInfo<'_>> {
    let bytes = &raw[4..];
    let text = || String::from_utf8_lossy(bytes);
    Some(match raw[2] {
        1 if bytes.len() >= 12 => DongleInfo::Basic {
            hardware_id: read_u64(bytes),
            hardware_type: bytes[10],
            hardware_revision: bytes[11],
            protocol_version: bytes.get(12).copied(),
        },
        2 => DongleInfo::Model(text()),
        3 => DongleInfo::Manufacturer(text()),
        4 => DongleInfo::FirmwareVersion(text()),
        5 if bytes.len() >= 8 => DongleInfo::FirmwareDate {
            unix_seconds: read_u64(bytes) as i64,
        },
        6 => DongleInfo::CustomHardwareType(text()),
        _ => return None,
    })
}

#[cfg(feature = "hid-v3")]
pub(crate) fn v3_packet_len(bytes: &[u8]) -> Option<usize> {
    let id = *bytes.get(1)?;
    if id == 0
        && bytes
            .get(..17)
            .is_some_and(|pkt| pkt.iter().all(|&b| b == 0))
    {
        return None;
    }
    Some(match id {
        0..=7 => 17,
        8 => 4,
        9 => 11,
        10 | 11 => 9,
        12 => 12,
        13 | 14 => 10,
        15 => 22,
        16 => 16,
        17 => 11,
        18 => 16,
        19 => 12,
        20 => 5,
        21 | 204 | 208 | 209 => 13,
        50 => 14,
        205 => 4 + usize::from(*bytes.get(3)?),
        206 => 3,
        207 => 2,
        _ => return None,
    })
}

#[cfg(feature = "hid-v3")]
fn v3_tracker_data(raw: &[u8]) -> Option<TrackerData<'_>> {
    let id = raw[1];
    let time = |offset| match read_u64(&raw[offset..]) {
        HID_TIME_UNKNOWN => None,
        value => Some(value),
    };
    let temp = |offset: usize| (raw[offset] != 0).then(|| f32::from(raw[offset] as i8));
    Some(match id {
        0..=7 => return legacy_data(&raw[1..17]),
        8 => TrackerData::Rssi(-i16::from(raw[3])),
        9..=14 => {
            let sensor = (id >= 12).then(|| raw[3]);
            let bytes = &raw[if sensor.is_some() { 4 } else { 3 }..];
            let mut motion = Motion {
                sensor,
                ..Motion::default()
            };
            match id {
                9 | 12 => motion.rotation_xyzw = Some(q15_rotation(bytes)),
                10 | 13 => motion.acceleration = Some(fixed_vector(bytes, 1.0 / 128.0)),
                _ => motion.magnetometer = Some(fixed_vector(bytes, 1000.0 / 1024.0)),
            }
            TrackerData::Motion(motion)
        }
        15 => TrackerData::DeviceInfo {
            hardware_id: read_u64(&raw[3..]),
            protocol: raw[11],
            board_revision: raw[14],
            device_type: raw[15],
            tracker: TrackerInfo {
                board_type: raw[12],
                mcu_type: raw[13],
                firmware_version: [raw[18], raw[19], raw[20]],
                firmware_date_packed: u16::from_le_bytes([raw[16], raw[17]]),
            },
            sensor_count: raw[21],
        },
        16 => {
            let bytes = &raw[3..];
            let len = bytes.iter().position(|&x| x == 0).unwrap_or(bytes.len());
            let bytes = &bytes[..len];
            TrackerData::CustomBoardId(if bytes.is_ascii() {
                String::from_utf8_lossy(bytes)
            } else {
                Cow::Owned(
                    bytes
                        .iter()
                        .map(|&b| {
                            if b.is_ascii() {
                                char::from(b)
                            } else {
                                '\u{fffd}'
                            }
                        })
                        .collect(),
                )
            })
        }
        17 => TrackerData::SensorInfo {
            sensor: raw[3],
            info: SensorInfo {
                imu_type: raw[4],
                mag_status: raw[5],
                state: raw[6],
                default_body_position: raw[7],
            },
            target_tps: u16::from_le_bytes([raw[8], raw[9]]),
        },
        18 => TrackerData::DeviceState {
            telemetry: Telemetry {
                battery_level: (raw[3] <= 100).then(|| f32::from(raw[3]) / 100.0),
                volts: Some(voltage(raw[4])),
                sensor_temp_c: temp(6),
                rssi_dbm: None,
            },
            device_temp_c: temp(5),
            state: raw[7],
            runtime_seconds: time(8),
        },
        19 => TrackerData::Timeout {
            reason: raw[3],
            milliseconds: time(4),
        },
        20 => TrackerData::Button {
            id: raw[3],
            state: raw[4],
        },
        208 => TrackerData::TrackerList {
            hardware_id: read_u64(&raw[3..]),
            sensor_count: raw[11],
            state: raw[12],
        },
        _ => return None,
    })
}

/// Inspects a report for a valid v3 `DongleInfo::Basic` (packet 205, subtype 1)
/// and returns its declared protocol version (defaulting to 3 for 12-byte Basic packets).
#[cfg(feature = "hid-v3")]
#[must_use]
pub fn v3_basic_dongle_protocol_version(report: &[u8]) -> Option<u8> {
    if report.get(1) != Some(&205) || report.get(2) != Some(&1) {
        return None;
    }
    let mut packets = ReportPackets::new(HidProtocolVersion::V3, report).ok()?;
    match packets.next()? {
        Packet::Dongle {
            info: DongleInfo::Basic {
                protocol_version, ..
            },
            ..
        } => Some(protocol_version.unwrap_or(3)),
        _ => None,
    }
}

#[cfg(feature = "hid-v3")]
fn has_legacy_register_slot(report: &[u8]) -> bool {
    report.len().is_multiple_of(LEGACY_PACKET_SIZE)
        && report
            .as_chunks::<LEGACY_PACKET_SIZE>()
            .0
            .iter()
            .any(|slot| {
                slot[0] == 255
                    && (slot[8..16] == [0; 8]
                        || (slot[8] == 0xB1 && slot[12..16] == [0; 4])
                        || slot[8..16] == [254; 8])
            })
}

/// Returns `true` when `report` unambiguously matches non-Basic v3 traffic
/// (non-Basic `DongleInfo`, `TrackerList`, or a v3 bundle padded with `seq=0` RSSI
/// packets) so host negotiation does not misclassify an active v3 stream as Legacy.
#[cfg(feature = "hid-v3")]
#[must_use]
pub fn is_v3_non_basic_report(report: &[u8]) -> bool {
    if report.is_empty() || report.len() > HID_REPORT_SIZE || has_legacy_register_slot(report) {
        return false;
    }
    if report.get(1) == Some(&205)
        && let Some(len) = v3_packet_len(report)
        && let Some(raw) = report.get(..len)
        && dongle_info(raw).is_some()
    {
        return true;
    }
    if report.get(1) == Some(&208) && report.len() >= 13 && report[12] <= 2 {
        return true;
    }
    let mut bytes = report;
    let mut rssi_padding_count = 0usize;
    let mut has_v3_non_rssi = false;
    while !bytes.is_empty() {
        let Some((raw, rest)) = v3_packet_len(bytes).and_then(|len| bytes.split_at_checked(len))
        else {
            break;
        };
        match raw[1] {
            8 if raw[0] == 0 => rssi_padding_count += 1,
            8 => {}
            0..=7 => {}
            9..=20 | 208 => has_v3_non_rssi = true,
            205 if dongle_info(raw).is_some() => has_v3_non_rssi = true,
            _ => return false,
        }
        bytes = rest;
    }
    (rssi_padding_count >= 2 || (rssi_padding_count >= 1 && has_v3_non_rssi))
        && bytes.len() < 4
        && bytes.iter().all(|&b| b == 0)
}

fn is_valid_legacy_data_chunk(chunk: &[u8]) -> bool {
    match chunk[0] {
        0 => {
            chunk[9] <= 2
                && (chunk[2] != 0
                    || chunk[5] != 0
                    || chunk[6] != 0
                    || chunk[8] != 0
                    || chunk[12..15].iter().any(|&b| b != 0))
        }
        1..=7 => legacy_data(chunk).is_some() && chunk[1..].iter().any(|&b| b != 0),
        _ => false,
    }
}

#[cfg(feature = "hid-v3")]
fn is_parseable_v3_data_report(report: &[u8]) -> bool {
    if has_legacy_register_slot(report) {
        return false;
    }
    let mut bytes = report;
    let mut has_data_packet = false;
    while !bytes.is_empty() {
        if bytes.iter().all(|&b| b == 0) {
            break;
        }
        let Some((raw, rest)) = v3_packet_len(bytes).and_then(|len| bytes.split_at_checked(len))
        else {
            return false;
        };
        let valid = match raw[1] {
            0..=7 => is_valid_legacy_data_chunk(&raw[1..17]),
            205 => dongle_info(raw).is_some(),
            _ => v3_tracker_data(raw).is_some(),
        };
        if !valid {
            return false;
        }
        has_data_packet = true;
        bytes = rest;
    }
    has_data_packet
}

/// Returns whether `report` contains at least one structurally valid SlimeNRF
/// v3 or legacy v2 packet (or an exact full-report legacy idle keepalive) with
/// no unparseable foreign chunks.
#[must_use]
pub fn is_parseable_slimenrf_report(report: &[u8]) -> bool {
    if report.is_empty() || report.len() > HID_REPORT_SIZE {
        return false;
    }
    if crate::hid_console::decode_in_report(report).is_ok() {
        return false;
    }
    #[cfg(feature = "hid-v3")]
    if v3_basic_dongle_protocol_version(report).is_some()
        || is_v3_non_basic_report(report)
        || is_parseable_v3_data_report(report)
    {
        return true;
    }
    #[cfg(feature = "hid-legacy")]
    if report.len().is_multiple_of(LEGACY_PACKET_SIZE) {
        if report.len() == HID_REPORT_SIZE && report.iter().all(|&b| b == 254) {
            return true;
        }
        let mut has_valid_packet = false;
        for chunk in report.as_chunks::<LEGACY_PACKET_SIZE>().0 {
            if chunk.iter().all(|&b| b == 0)
                || (chunk[0] == 254 && chunk[1..].iter().all(|&b| b == 254 || b == 0))
                || (chunk[0] == 0xF8 && chunk[1..].iter().all(|&b| b == 0))
            {
                continue;
            }
            let valid = match chunk[0] {
                255 => chunk[2..8] != [0; 6] && chunk[2..8] != [0xFF; 6],
                RCV_HID_TYPE_CMD_ACK => {
                    #[cfg(feature = "hid-legacy-ext")]
                    let ext_valid = decode_tracker_events_ack(chunk).is_some()
                        || decode_legacy_tracker_event(chunk).is_some();
                    #[cfg(not(feature = "hid-legacy-ext"))]
                    let ext_valid = false;
                    ext_valid || crate::hid_cmd::decode_ack(chunk).is_ok()
                }
                0xF1 => chunk[2] < 6 && chunk[1] != 0xFF,
                0xF4 => crate::hid_ota::OtaStatus::decode(chunk).is_ok_and(|status| {
                    !matches!(status.code, crate::hid_ota::OtaStatusCode::Unknown(_))
                        && !matches!(
                            status.begin_detail,
                            crate::hid_ota::OtaBeginDetail::Unknown(_)
                        )
                        && status.reserved == [0; 4]
                }),
                0..=7 => is_valid_legacy_data_chunk(chunk),
                _ => false,
            };
            if !valid {
                return false;
            }
            has_valid_packet = true;
        }
        return has_valid_packet;
    }
    false
}

/// Allocation-free walker over the supported packet types of one report.
#[derive(Debug, Clone)]
pub struct ReportPackets<'a> {
    version: HidProtocolVersion,
    bytes: &'a [u8],
    #[cfg(feature = "hid-v3")]
    at_full_report_start: bool,
}

impl<'a> ReportPackets<'a> {
    /// Uses a negotiated version or detects it from the report's first packet.
    pub fn new(version: HidProtocolVersion, bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let version = match version {
            #[cfg(all(feature = "hid-legacy", feature = "hid-v3"))]
            HidProtocolVersion::DetectingFirstReport if bytes.get(1) == Some(&205) => {
                HidProtocolVersion::V3
            }
            #[cfg(feature = "hid-legacy")]
            HidProtocolVersion::DetectingFirstReport => HidProtocolVersion::LegacyV2,
            #[cfg(all(feature = "hid-v3", not(feature = "hid-legacy")))]
            HidProtocolVersion::DetectingFirstReport => HidProtocolVersion::V3,
            known => known,
        };
        if bytes.len() > HID_REPORT_SIZE
            || (version == HidProtocolVersion::LegacyV2
                && !bytes.len().is_multiple_of(LEGACY_PACKET_SIZE))
        {
            return Err(DecodeError("invalid HID report length"));
        }
        Ok(Self {
            version,
            bytes,
            #[cfg(feature = "hid-v3")]
            at_full_report_start: bytes.len() == HID_REPORT_SIZE,
        })
    }
}

impl<'a> Iterator for ReportPackets<'a> {
    type Item = Packet<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        while !self.bytes.is_empty() {
            #[cfg(feature = "hid-v3")]
            let at_full_report_start = std::mem::replace(&mut self.at_full_report_start, false);
            match self.version {
                #[cfg(feature = "hid-legacy")]
                HidProtocolVersion::LegacyV2 => {
                    let (raw, rest) = self.bytes.split_at(LEGACY_PACKET_SIZE);
                    self.bytes = rest;
                    #[cfg(feature = "hid-legacy-ext")]
                    if raw[0] == RCV_HID_TYPE_CMD_ACK {
                        if let Some(ack) = decode_tracker_events_ack(raw) {
                            return Some(Packet::DongleEventsAck(ack));
                        }
                        if let Some((slot, event)) = decode_legacy_tracker_event(raw) {
                            return Some(Packet::Tracker {
                                slot,
                                sequence: 0,
                                data: TrackerData::LegacyTrackerEvent(event),
                            });
                        }
                        continue;
                    }
                    if let Some(data) = legacy_data(raw) {
                        return Some(Packet::Tracker {
                            slot: raw[1],
                            sequence: 0,
                            data,
                        });
                    }
                }
                #[cfg(feature = "hid-v3")]
                HidProtocolVersion::V3 => {
                    let Some((raw, rest)) =
                        v3_packet_len(self.bytes).and_then(|len| self.bytes.split_at_checked(len))
                    else {
                        // Reserved IDs, zero padding, and an incomplete suffix end a v3 bundle.
                        self.bytes = &[];
                        return None;
                    };
                    // Upstream Butterfly receivers transmit `packet_dongle_info_t` as a fixed 64B
                    // struct without zeroing trailing bytes after the 13B Basic payload.
                    let standalone_v3_basic =
                        at_full_report_start && raw[1] == 205 && raw[2] == 1 && raw[3] >= 13;
                    self.bytes = if standalone_v3_basic { &[] } else { rest };
                    if raw[1] == 205 {
                        if let Some(info) = dongle_info(raw) {
                            return Some(Packet::Dongle {
                                sequence: raw[0],
                                info,
                            });
                        }
                    } else if let Some(data) = v3_tracker_data(raw) {
                        return Some(Packet::Tracker {
                            slot: raw[2],
                            sequence: raw[0],
                            data,
                        });
                    }
                }
                _ => {
                    self.bytes = &[];
                    return None;
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HardwareId {
    #[cfg(feature = "hid-legacy")]
    Legacy([u8; 6]),
    #[cfg(feature = "hid-v3")]
    V3(u64),
}

impl HardwareId {
    fn into_tracker_identity(self) -> TrackerIdentity {
        match self {
            #[cfg(feature = "hid-legacy")]
            Self::Legacy(wireless_addr) => {
                TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr })
            }
            #[cfg(feature = "hid-v3")]
            Self::V3(hardware_id) => TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: hardware_id.to_be_bytes(),
            }),
        }
    }
}

#[cfg(feature = "hid-v3")]
#[derive(Debug, Clone, Copy, Default)]
struct PacketLossWindow {
    started_at: Option<CaptureTime>,
    received: u32,
    lost: u32,
}

#[cfg(feature = "hid-v3")]
impl PacketLossWindow {
    const EMPTY: Self = Self {
        started_at: None,
        received: 0,
        lost: 0,
    };

    fn observe(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        lost: u8,
    ) -> Option<IngressEvent> {
        self.received += 1;
        self.lost += u32::from(lost);
        let started_at = *self.started_at.get_or_insert(captured_at);
        if captured_at.0.checked_since(started_at.0)? < PACKET_LOSS_WINDOW {
            return None;
        }
        self.started_at = Some(captured_at);
        Some(IngressEvent::PacketLoss {
            channel,
            captured_at,
            received: std::mem::take(&mut self.received),
            lost: std::mem::take(&mut self.lost),
        })
    }
}

#[derive(Debug, Default)]
struct TrackerSlot {
    hardware_id: Option<HardwareId>,
    bootloader_version: Option<[u8; 3]>,
    info: Option<TrackerInfo>,
    protocol: Option<u8>,
    custom_board: Option<Box<str>>,
    sensor: SensorInfo,
    #[cfg(feature = "hid-v3")]
    last_sequence: Option<u8>,
    #[cfg(feature = "hid-v3")]
    loss_window: PacketLossWindow,
    buttons: u8,
    cached_rssi_dbm: Option<i16>,
    last_emitted_rssi_dbm: Option<i16>,
    #[cfg(feature = "hid-v3")]
    has_device_info: bool,
    #[cfg(feature = "hid-v3")]
    expected_sensor_count: Option<u8>,
    #[cfg(feature = "hid-v3")]
    has_v3_sensor_info: bool,
    #[cfg(feature = "hid-v3")]
    needs_hello_tracker: bool,
    seen_data: bool,
    registered: bool,
}

impl TrackerSlot {
    #[cfg(feature = "hid-v3")]
    const fn handshake_complete(&self) -> bool {
        self.has_device_info
            && match self.expected_sensor_count {
                Some(0) => true,
                Some(_) => self.has_v3_sensor_info,
                None => false,
            }
    }

    #[cfg(feature = "hid-v3")]
    fn sequence_loss(&mut self, sequence: u8) -> Option<u8> {
        let Some(previous) = self.last_sequence else {
            self.last_sequence = Some(sequence);
            return Some(0);
        };
        let step = sequence.wrapping_sub(previous);
        if step == 0 || previous.wrapping_sub(sequence) <= SEQ_LATE_WINDOW {
            return None;
        }
        self.last_sequence = Some(sequence);
        Some(step - 1)
    }

    fn attach(&mut self, hardware_id: HardwareId) -> bool {
        if self.hardware_id == Some(hardware_id) {
            return false;
        }
        // Replacement at an occupied slot must not inherit the previous tracker state.
        if self.hardware_id.is_some() {
            *self = Self::default();
        }
        self.hardware_id = Some(hardware_id);
        true
    }

    fn registration(
        &self,
        channel: LiveChannel,
        version: HidProtocolVersion,
    ) -> Option<IngressEvent> {
        let identity = self.hardware_id?.into_tracker_identity();
        let tracker = self.info.unwrap_or_default();
        let [major, minor, patch] = tracker.firmware_version;
        let fallback_proto = match version {
            HidProtocolVersion::LegacyV2 => Some(2),
            HidProtocolVersion::V3 => Some(3),
            HidProtocolVersion::DetectingFirstReport => None,
        };
        Some(IngressEvent::TrackerRegistered {
            channel,
            identity,
            meta: TrackerHardwareMeta {
                imu_type: u16::from(self.sensor.imu_type),
                board_type: u16::from(tracker.board_type),
                custom_board: self.custom_board.clone(),
                mcu_type: u16::from(tracker.mcu_type),
                manufacturer: matches!(tracker.board_type, 1 | 2 | 9 | 22 | 25 | 26)
                    .then(|| "SlimeVR".into()),
                model: None,
                firmware: self.info.map_or_else(
                    || "".into(),
                    |_| format!("{major}.{minor}.{patch}").into_boxed_str(),
                ),
                firmware_date: self.info.and_then(|info| {
                    let (year, month, day) = info.firmware_date();
                    ((1..=12).contains(&month) && (1..=31).contains(&day))
                        .then(|| format!("{year:04}-{month:02}-{day:02}").into_boxed_str())
                }),
                bootloader_version: self.bootloader_version,
                protocol_version: self.protocol.map(u32::from).or(fallback_proto),
                pairing_id: u8::try_from(channel.channel.0).ok(),
                intended_role: Bone::from_solarxr_body_part_id(self.sensor.default_body_position),
                intended_bone_offset: None,
                reliable_reference: false,
                has_mag: matches!(self.sensor.mag_status, 1 | 2),
                mag_enabled: self.sensor.mag_status == 2,
            },
        })
    }
}

/// Stateful per-receiver SlimeNRF decoder. Create a fresh value for every connection.
#[derive(Debug)]
pub struct SlimeHidDecoder {
    session: SessionId,
    version: HidProtocolVersion,
    session_opened: bool,
    slots: [TrackerSlot; 256],
    #[cfg(feature = "hid-v3")]
    dongle_id: Option<u64>,
    #[cfg(feature = "hid-v3")]
    hardware_type: Option<u8>,
    #[cfg(feature = "hid-v3")]
    hardware_revision: Option<u8>,
    #[cfg(feature = "hid-v3")]
    dongle_protocol_version: Option<u8>,
    #[cfg(feature = "hid-v3")]
    custom_hardware_type: Option<Box<str>>,
    #[cfg(feature = "hid-v3")]
    firmware: Option<Box<str>>,
    #[cfg(feature = "hid-v3")]
    model: Option<Box<str>>,
    #[cfg(feature = "hid-v3")]
    manufacturer: Option<Box<str>>,
    #[cfg(feature = "hid-v3")]
    firmware_date_unix: Option<i64>,
    #[cfg(feature = "hid-legacy-ext")]
    last_events_ack: Option<TrackerEventsAck>,
}

impl SlimeHidDecoder {
    #[must_use]
    pub const fn new(session: SessionId) -> Self {
        Self::with_version(session, HidProtocolVersion::DetectingFirstReport)
    }

    #[must_use]
    pub const fn with_version(session: SessionId, version: HidProtocolVersion) -> Self {
        const SLOT: TrackerSlot = TrackerSlot {
            hardware_id: None,
            bootloader_version: None,
            info: None,
            protocol: None,
            custom_board: None,
            sensor: SensorInfo {
                imu_type: 0,
                mag_status: 0,
                state: 0,
                default_body_position: 0,
            },
            #[cfg(feature = "hid-v3")]
            last_sequence: None,
            #[cfg(feature = "hid-v3")]
            loss_window: PacketLossWindow::EMPTY,
            buttons: 0,
            cached_rssi_dbm: None,
            last_emitted_rssi_dbm: None,
            #[cfg(feature = "hid-v3")]
            has_device_info: false,
            #[cfg(feature = "hid-v3")]
            expected_sensor_count: None,
            #[cfg(feature = "hid-v3")]
            has_v3_sensor_info: false,
            #[cfg(feature = "hid-v3")]
            needs_hello_tracker: false,
            seen_data: false,
            registered: false,
        };
        Self {
            session,
            version,
            session_opened: false,
            slots: [SLOT; 256],
            #[cfg(feature = "hid-v3")]
            dongle_id: None,
            #[cfg(feature = "hid-v3")]
            hardware_type: None,
            #[cfg(feature = "hid-v3")]
            hardware_revision: None,
            #[cfg(feature = "hid-v3")]
            dongle_protocol_version: None,
            #[cfg(feature = "hid-v3")]
            custom_hardware_type: None,
            #[cfg(feature = "hid-v3")]
            firmware: None,
            #[cfg(feature = "hid-v3")]
            model: None,
            #[cfg(feature = "hid-v3")]
            manufacturer: None,
            #[cfg(feature = "hid-v3")]
            firmware_date_unix: None,
            #[cfg(feature = "hid-legacy-ext")]
            last_events_ack: None,
        }
    }

    #[must_use]
    pub const fn take_events_ack(&mut self) -> Option<TrackerEventsAck> {
        #[cfg(feature = "hid-legacy-ext")]
        {
            self.last_events_ack.take()
        }
        #[cfg(not(feature = "hid-legacy-ext"))]
        {
            None
        }
    }

    /// Returns tracker slots that reported connected in `TrackerList` and still need `HELLO_TRACKER`.
    pub fn pending_hello_trackers(&self) -> impl Iterator<Item = u8> + '_ {
        #[cfg(feature = "hid-v3")]
        {
            self.slots
                .iter()
                .enumerate()
                .filter_map(|(index, slot)| slot.needs_hello_tracker.then_some(index as u8))
        }
        #[cfg(not(feature = "hid-v3"))]
        {
            std::iter::empty()
        }
    }

    #[must_use]
    pub const fn session(&self) -> SessionId {
        self.session
    }

    #[must_use]
    pub const fn version(&self) -> HidProtocolVersion {
        self.version
    }

    /// Returns the receiver's paired address even before the tracker sends data.
    #[must_use]
    pub fn legacy_paired_address(&self, slot: u8) -> Option<[u8; 6]> {
        #[cfg(feature = "hid-legacy")]
        {
            match self.slots[usize::from(slot)].hardware_id {
                Some(HardwareId::Legacy(address)) => Some(address),
                _ => None,
            }
        }
        #[cfg(not(feature = "hid-legacy"))]
        {
            let _ = slot;
            None
        }
    }

    #[must_use]
    pub fn legacy_tracker_address(&self, slot: u8) -> Option<[u8; 6]> {
        #[cfg(feature = "hid-legacy")]
        {
            let slot = &self.slots[usize::from(slot)];
            match slot.hardware_id {
                Some(HardwareId::Legacy(address)) if slot.registered => Some(address),
                _ => None,
            }
        }
        #[cfg(not(feature = "hid-legacy"))]
        {
            let _ = slot;
            None
        }
    }

    /// Record an ADD acknowledgement without treating the tracker as online.
    #[cfg(feature = "hid-legacy")]
    pub fn pair_legacy_slot(&mut self, slot: u8, address: [u8; 6], emit: impl FnMut(IngressEvent)) {
        if self.legacy_paired_address(slot) != Some(address) {
            self.invalidate_legacy_slot(slot, None, emit);
            self.slots[usize::from(slot)].attach(HardwareId::Legacy(address));
        }
    }

    /// Forget a legacy pairing unless another tracker has since taken its slot.
    pub fn invalidate_legacy_slot(
        &mut self,
        slot: u8,
        expected_addr: Option<[u8; 6]>,
        mut emit: impl FnMut(IngressEvent),
    ) {
        let Some(address) = self.legacy_paired_address(slot) else {
            return;
        };
        if expected_addr.is_some_and(|expected| expected != address) {
            return;
        }
        if std::mem::take(&mut self.slots[usize::from(slot)]).registered {
            emit(IngressEvent::TrackerUnpaired {
                channel: LiveChannel {
                    session: self.session,
                    channel: ChannelIndex(u16::from(slot)),
                },
            });
        }
    }

    /// Forget offline flash entries too, but only unpair trackers registered with the engine.
    pub fn invalidate_all_legacy_slots(&mut self, mut emit: impl FnMut(IngressEvent)) {
        for slot in 0..16 {
            self.invalidate_legacy_slot(slot, None, &mut emit);
        }
    }

    /// Emits the session opening, metadata, and samples without a report-sized allocation.
    pub fn decode_report(
        &mut self,
        report: &[u8; HID_REPORT_SIZE],
        captured_at: CaptureTime,
        emit: impl FnMut(IngressEvent),
    ) -> Result<(), DecodeError> {
        self.decode_report_bytes(report, captured_at, emit)
    }

    /// Decodes only the bytes actually read by the host, including shorter v3 bundles.
    pub fn decode_report_bytes(
        &mut self,
        report: &[u8],
        captured_at: CaptureTime,
        emit: impl FnMut(IngressEvent),
    ) -> Result<(), DecodeError> {
        self.decode_timed(report, captured_at.into(), emit)
    }

    /// Liveness, firmware events and diagnostics always use the arrival clock.
    pub fn decode_timed(
        &mut self,
        report: &[u8],
        timing: ReportTiming,
        mut emit: impl FnMut(IngressEvent),
    ) -> Result<(), DecodeError> {
        let mut emit = |mut event| {
            if let IngressEvent::Sample { ref mut sample, .. } = event
                && let Some(pose_time) = timing.pose_time
            {
                sample.pose_time = pose_time;
            }
            emit(event);
        };
        let captured_at = timing.captured_at;
        if report.is_empty() {
            return Ok(());
        }
        let packets = ReportPackets::new(self.version, report)?;
        if self.version == HidProtocolVersion::DetectingFirstReport {
            self.version = packets.version;
        }
        if !self.session_opened {
            self.session_opened = true;
            let origin = if self.version == HidProtocolVersion::V3 {
                TransportOrigin::HidV3
            } else {
                TransportOrigin::HidLegacy
            };
            emit(IngressEvent::SessionOpened {
                session: self.session,
                origin,
            });
        }
        for packet in packets {
            match packet {
                Packet::Tracker {
                    slot,
                    sequence,
                    data,
                } => self.tracker_packet(slot, sequence, data, captured_at, &mut emit),
                #[cfg(feature = "hid-v3")]
                Packet::Dongle { info, .. } => self.dongle_packet(info, &mut emit),
                #[cfg(not(feature = "hid-v3"))]
                Packet::Dongle { .. } => {}
                #[cfg(feature = "hid-legacy-ext")]
                Packet::DongleEventsAck(ack) => {
                    self.last_events_ack = Some(ack);
                }
                #[cfg(not(feature = "hid-legacy-ext"))]
                Packet::DongleEventsAck(_) => {}
            }
        }
        Ok(())
    }

    #[cfg(feature = "hid-v3")]
    fn dongle_packet(&mut self, info: DongleInfo<'_>, emit: &mut impl FnMut(IngressEvent)) {
        match info {
            DongleInfo::Basic {
                hardware_id,
                hardware_type,
                hardware_revision,
                protocol_version,
            } if self.dongle_id != Some(hardware_id)
                || self.hardware_type != Some(hardware_type)
                || self.hardware_revision != Some(hardware_revision)
                || self.dongle_protocol_version != protocol_version =>
            {
                self.dongle_id = Some(hardware_id);
                self.hardware_type = Some(hardware_type);
                self.hardware_revision = Some(hardware_revision);
                self.dongle_protocol_version = protocol_version;
            }
            DongleInfo::FirmwareVersion(version)
                if Some(version.as_ref()) != self.firmware.as_deref() =>
            {
                self.firmware = Some(version.into_owned().into_boxed_str());
            }
            DongleInfo::Model(model) if Some(model.as_ref()) != self.model.as_deref() => {
                self.model = Some(model.into_owned().into_boxed_str());
            }
            DongleInfo::Manufacturer(name)
                if Some(name.as_ref()) != self.manufacturer.as_deref() =>
            {
                self.manufacturer = Some(name.into_owned().into_boxed_str());
            }
            DongleInfo::FirmwareDate { unix_seconds }
                if Some(unix_seconds) != self.firmware_date_unix =>
            {
                self.firmware_date_unix = Some(unix_seconds);
            }
            DongleInfo::CustomHardwareType(custom)
                if Some(custom.as_ref()) != self.custom_hardware_type.as_deref() =>
            {
                self.custom_hardware_type = Some(custom.into_owned().into_boxed_str());
            }
            _ => return,
        }
        if let Some(hardware_id) = self.dongle_id {
            emit(IngressEvent::DongleAttached {
                session: self.session,
                dongle: DongleId(format!("{hardware_id:016X}").into_boxed_str()),
                meta: DongleHardwareMeta {
                    firmware: self.firmware.as_deref().unwrap_or_default().into(),
                    protocol_version: Some(u32::from(self.dongle_protocol_version.unwrap_or(3))),
                    firmware_date_unix: self.firmware_date_unix,
                    model: self
                        .model
                        .clone()
                        .or_else(|| self.custom_hardware_type.clone()),
                    manufacturer: self.manufacturer.clone(),
                    board_type: self.hardware_type.filter(|&kind| kind != 0).map(u16::from),
                    hardware_revision: self
                        .hardware_revision
                        .filter(|&rev| rev != 0)
                        .map(|rev| format!("v{rev}").into_boxed_str()),
                },
            });
        }
    }

    fn tracker_packet(
        &mut self,
        id: u8,
        sequence: u8,
        data: TrackerData<'_>,
        captured_at: CaptureTime,
        emit: &mut impl FnMut(IngressEvent),
    ) {
        #[cfg(not(feature = "hid-v3"))]
        let _ = sequence;
        let channel = LiveChannel {
            session: self.session,
            channel: ChannelIndex(u16::from(id)),
        };
        #[cfg(feature = "hid-v3")]
        if let TrackerData::TrackerList {
            hardware_id, state, ..
        } = data
        {
            if id == ALL_TRACKERS {
                if let Some(index) = self
                    .slots
                    .iter()
                    .position(|slot| slot.hardware_id == Some(HardwareId::V3(hardware_id)))
                {
                    self.slots[index] = TrackerSlot::default();
                    emit(IngressEvent::TrackerUnpaired {
                        channel: LiveChannel {
                            channel: ChannelIndex(index as u16),
                            ..channel
                        },
                    });
                }
                return;
            }
            if hardware_id == 0 {
                if state == 0 {
                    let slot = &mut self.slots[usize::from(id)];
                    let was_registered = slot.registered;
                    *slot = TrackerSlot::default();
                    if was_registered {
                        emit(IngressEvent::TrackerUnpaired { channel });
                    }
                }
                return;
            }
        }
        let slot = &mut self.slots[usize::from(id)];
        #[cfg(feature = "hid-v3")]
        if matches!(data, TrackerData::Rssi(_)) && sequence == 0 {
            if let TrackerData::Rssi(rssi_dbm) = data {
                slot.cached_rssi_dbm = Some(rssi_dbm);
            }
            return;
        }
        #[cfg(feature = "hid-v3")]
        let v3_identity_changed = match &data {
            TrackerData::DeviceInfo { hardware_id, .. } => {
                slot.attach(HardwareId::V3(*hardware_id))
            }
            _ => false,
        };
        #[cfg(feature = "hid-v3")]
        {
            let counts_v3_sequence = self.version == HidProtocolVersion::V3
                && !matches!(
                    data,
                    TrackerData::TrackerList { .. }
                        | TrackerData::LegacyRegister { .. }
                        | TrackerData::LegacyTrackerEvent(_)
                );
            if counts_v3_sequence && let Some(lost) = slot.sequence_loss(sequence) {
                if let Some(dropped_packets) = NonZeroU16::new(u16::from(lost)) {
                    emit(IngressEvent::ContinuityGap {
                        session: self.session,
                        channel: Some(channel),
                        dropped_packets,
                    });
                }
                if let Some(event) = slot.loss_window.observe(channel, captured_at, lost) {
                    emit(event);
                }
            }
        }
        let mut became_registered = false;
        let is_data_packet = !matches!(
            data,
            TrackerData::LegacyRegister { .. }
                | TrackerData::TrackerList { .. }
                | TrackerData::LegacyTrackerEvent(_)
        );
        if is_data_packet {
            slot.seen_data = true;
            if !slot.registered
                && !matches!(
                    data,
                    TrackerData::LegacyInfo { .. }
                        | TrackerData::DeviceInfo { .. }
                        | TrackerData::CustomBoardId(_)
                        | TrackerData::SensorInfo { sensor: 0, .. }
                )
                && let Some(event) = slot.registration(channel, self.version)
            {
                slot.registered = true;
                became_registered = true;
                emit(event);
            }
        }
        let mut registration_changed = false;
        let mut status_update: Option<TrackerStatus> = None;
        match data {
            #[cfg(feature = "hid-legacy")]
            TrackerData::LegacyRegister {
                address,
                bootloader_version,
            } => {
                slot.attach(HardwareId::Legacy(address));
                registration_changed = slot.seen_data
                    && (!slot.registered || slot.bootloader_version != bootloader_version);
                slot.bootloader_version = bootloader_version;
            }
            #[cfg(not(feature = "hid-legacy"))]
            TrackerData::LegacyRegister { .. } => {}
            TrackerData::LegacyInfo {
                tracker,
                sensor,
                telemetry,
            } => {
                let info_changed = {
                    #[cfg(feature = "hid-v3")]
                    let skip = self.version == HidProtocolVersion::V3 && slot.has_device_info;
                    #[cfg(not(feature = "hid-v3"))]
                    let skip = false;
                    if skip {
                        false
                    } else {
                        let changed = slot.info != Some(tracker);
                        slot.info = Some(tracker);
                        changed
                    }
                };
                let sensor_changed = {
                    #[cfg(feature = "hid-v3")]
                    if self.version == HidProtocolVersion::V3 && slot.has_v3_sensor_info {
                        false
                    } else if self.version == HidProtocolVersion::V3 {
                        let changed = slot.sensor.imu_type != sensor.imu_type
                            || slot.sensor.mag_status != sensor.mag_status;
                        slot.sensor.imu_type = sensor.imu_type;
                        slot.sensor.mag_status = sensor.mag_status;
                        changed
                    } else {
                        let changed = slot.sensor != sensor;
                        slot.sensor = sensor;
                        changed
                    }
                    #[cfg(not(feature = "hid-v3"))]
                    {
                        let changed = slot.sensor != sensor;
                        slot.sensor = sensor;
                        changed
                    }
                };
                registration_changed = !slot.registered || info_changed || sensor_changed;
                if registration_changed
                    && let Some(event) = slot.registration(channel, self.version)
                {
                    slot.registered = true;
                    emit(event);
                }
                if telemetry.rssi_dbm.is_some() {
                    slot.cached_rssi_dbm = telemetry.rssi_dbm;
                    if slot.registered {
                        slot.last_emitted_rssi_dbm = telemetry.rssi_dbm;
                    }
                }
                emit(telemetry_event(channel, captured_at, telemetry));
                return;
            }
            TrackerData::LegacyStatus {
                status,
                rssi_dbm,
                received,
                lost,
            } => {
                slot.cached_rssi_dbm = Some(rssi_dbm);
                if slot.registered {
                    slot.last_emitted_rssi_dbm = Some(rssi_dbm);
                }
                emit(telemetry_event(
                    channel,
                    captured_at,
                    Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    },
                ));
                if self.version == HidProtocolVersion::LegacyV2 {
                    emit(IngressEvent::PacketLoss {
                        channel,
                        captured_at,
                        received: u32::from(received),
                        lost: u32::from(lost),
                    });
                }
                status_update = svr_status_to_tracker_status(status);
            }
            TrackerData::LegacyMotion {
                motion,
                telemetry,
                action,
            } => {
                emit(sample_event(channel, captured_at, motion));
                if let Some(telemetry) = telemetry {
                    if telemetry.rssi_dbm.is_some() {
                        slot.cached_rssi_dbm = telemetry.rssi_dbm;
                        if slot.registered {
                            slot.last_emitted_rssi_dbm = telemetry.rssi_dbm;
                        }
                    }
                    emit(telemetry_event(channel, captured_at, telemetry));
                } else if slot.registered
                    && let Some(rssi_dbm) = slot.cached_rssi_dbm
                    && slot.last_emitted_rssi_dbm != Some(rssi_dbm)
                {
                    slot.last_emitted_rssi_dbm = Some(rssi_dbm);
                    emit(telemetry_event(
                        channel,
                        captured_at,
                        Telemetry {
                            rssi_dbm: Some(rssi_dbm),
                            ..Telemetry::default()
                        },
                    ));
                }
                if let Some(action) = action {
                    legacy_action(slot, action, channel, captured_at, emit);
                }
            }
            TrackerData::LegacyAction { action, rssi_dbm } => {
                slot.cached_rssi_dbm = Some(rssi_dbm);
                if slot.registered {
                    slot.last_emitted_rssi_dbm = Some(rssi_dbm);
                }
                emit(telemetry_event(
                    channel,
                    captured_at,
                    Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    },
                ));
                legacy_action(slot, action, channel, captured_at, emit);
            }
            TrackerData::LegacyRuntime { runtime } => {
                let signed = runtime as i64;
                if signed >= 0 {
                    emit(IngressEvent::BatteryRuntime {
                        channel,
                        captured_at,
                        runtime_us: (signed > 0).then_some(signed),
                    });
                }
            }
            #[cfg(feature = "hid-legacy-ext")]
            TrackerData::LegacyTrackerEvent(event) => {
                if event.source == TrackerEventSource::Tracker {
                    match event.kind {
                        TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { .. }) => {
                            emit(sleep_event(
                                channel,
                                captured_at,
                                Some(TRACKER_EVENT_WOM_ADVANCE),
                            ));
                        }
                        TrackerFirmwareEventKind::Power(TrackerPowerPhase::WomCancelled {
                            ..
                        }) => {
                            emit(sleep_event(channel, captured_at, None));
                        }
                        _ => (),
                    }
                }
                emit(IngressEvent::TrackerEvent {
                    channel,
                    captured_at,
                    event,
                });
            }
            #[cfg(not(feature = "hid-legacy-ext"))]
            TrackerData::LegacyTrackerEvent(_) => {}
            #[cfg(feature = "hid-v3")]
            TrackerData::Rssi(rssi_dbm) => {
                slot.cached_rssi_dbm = Some(rssi_dbm);
                if slot.registered {
                    slot.last_emitted_rssi_dbm = Some(rssi_dbm);
                }
                emit(telemetry_event(
                    channel,
                    captured_at,
                    Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    },
                ));
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::Motion(motion) if motion.sensor.is_none() => {
                emit(sample_event(channel, captured_at, motion));
                if slot.registered
                    && let Some(rssi_dbm) = slot.cached_rssi_dbm
                    && slot.last_emitted_rssi_dbm != Some(rssi_dbm)
                {
                    slot.last_emitted_rssi_dbm = Some(rssi_dbm);
                    emit(telemetry_event(
                        channel,
                        captured_at,
                        Telemetry {
                            rssi_dbm: Some(rssi_dbm),
                            ..Telemetry::default()
                        },
                    ));
                }
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::DeviceInfo {
                tracker,
                protocol,
                sensor_count,
                ..
            } => {
                registration_changed = !slot.registered
                    || v3_identity_changed
                    || slot.info != Some(tracker)
                    || slot.protocol != Some(protocol);
                slot.protocol = Some(protocol);
                slot.info = Some(tracker);
                slot.has_device_info = true;
                slot.expected_sensor_count = Some(sensor_count);
                if slot.handshake_complete() {
                    slot.needs_hello_tracker = false;
                }
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::CustomBoardId(name) => {
                let changed = slot.custom_board.as_deref() != Some(name.as_ref());
                if changed {
                    slot.custom_board = Some(name.into_owned().into_boxed_str());
                }
                registration_changed = !slot.registered || changed;
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::TrackerList {
                hardware_id, state, ..
            } => {
                registration_changed = slot.attach(HardwareId::V3(hardware_id)) && slot.seen_data;
                if state == 1 {
                    if !slot.handshake_complete() {
                        slot.needs_hello_tracker = true;
                    }
                } else if state == 0 {
                    slot.needs_hello_tracker = false;
                }
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::SensorInfo {
                sensor: 0, info, ..
            } => {
                registration_changed = !slot.registered || slot.sensor != info;
                slot.sensor = info;
                slot.has_v3_sensor_info = true;
                if slot.handshake_complete() {
                    slot.needs_hello_tracker = false;
                }
                status_update = svr_status_to_tracker_status(info.state);
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::DeviceState {
                mut telemetry,
                runtime_seconds,
                ..
            } => {
                if telemetry.rssi_dbm.is_none() {
                    telemetry.rssi_dbm = slot.cached_rssi_dbm;
                }
                if slot.registered && telemetry.rssi_dbm.is_some() {
                    slot.last_emitted_rssi_dbm = telemetry.rssi_dbm;
                }
                emit(telemetry_event(channel, captured_at, telemetry));
                if let Some(secs) = runtime_seconds {
                    if secs == 0 {
                        emit(IngressEvent::BatteryRuntime {
                            channel,
                            captured_at,
                            runtime_us: None,
                        });
                    } else if let Some(runtime_us) = i64::try_from(secs)
                        .ok()
                        .and_then(|s| s.checked_mul(1_000_000))
                    {
                        emit(IngressEvent::BatteryRuntime {
                            channel,
                            captured_at,
                            runtime_us: Some(runtime_us),
                        });
                    }
                }
            }
            #[cfg(feature = "hid-v3")]
            TrackerData::Timeout { milliseconds, .. } => emit(sleep_event(
                channel,
                captured_at,
                milliseconds.map(Duration::from_millis),
            )),
            #[cfg(feature = "hid-v3")]
            TrackerData::Button { id, .. } => emit(IngressEvent::ButtonAction {
                channel,
                captured_at,
                button_id: id,
            }),
            #[cfg(feature = "hid-v3")]
            TrackerData::Motion(_) | TrackerData::SensorInfo { .. } => (),
            #[cfg(not(feature = "hid-v3"))]
            TrackerData::Rssi(_)
            | TrackerData::Motion(_)
            | TrackerData::DeviceInfo { .. }
            | TrackerData::CustomBoardId(_)
            | TrackerData::SensorInfo { .. }
            | TrackerData::DeviceState { .. }
            | TrackerData::Timeout { .. }
            | TrackerData::Button { .. }
            | TrackerData::TrackerList { .. } => (),
        }
        if registration_changed && let Some(event) = slot.registration(channel, self.version) {
            if !slot.registered {
                became_registered = true;
            }
            slot.registered = true;
            emit(event);
        }
        if became_registered
            && let Some(rssi_dbm) = slot.cached_rssi_dbm
            && slot.last_emitted_rssi_dbm != Some(rssi_dbm)
        {
            slot.last_emitted_rssi_dbm = Some(rssi_dbm);
            emit(telemetry_event(
                channel,
                captured_at,
                Telemetry {
                    rssi_dbm: Some(rssi_dbm),
                    ..Telemetry::default()
                },
            ));
        }
        if let Some(status) = status_update {
            emit(IngressEvent::TrackerStatusUpdated {
                channel,
                status,
                completed_rest_calibration: None,
            });
        }
    }
}

const fn svr_status_to_tracker_status(code: u8) -> Option<TrackerStatus> {
    match code {
        1 => Some(TrackerStatus::Active(ActiveStatus::Ok)),
        2 => Some(TrackerStatus::Busy),
        3 => Some(TrackerStatus::Error),
        4 => Some(TrackerStatus::Occluded),
        5 => Some(TrackerStatus::Active(ActiveStatus::TimedOut)),
        _ => None,
    }
}

fn vector([x, y, z]: [f32; 3]) -> Vector<dangofbt_domain::SensorSpace> {
    Vector::new(x, y, z)
}

fn sample_event(channel: LiveChannel, captured_at: CaptureTime, motion: Motion) -> IngressEvent {
    IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at,
            pose_time: PoseTime(captured_at.0),
            rotation: motion.rotation_xyzw.map(RawRotation::from_wire_xyzw),
            position: None,
            accel_mps2: motion.acceleration.map(vector),
            mag_ut: motion.magnetometer.map(vector),
        },
    }
}

fn telemetry_event(
    channel: LiveChannel,
    captured_at: CaptureTime,
    data: Telemetry,
) -> IngressEvent {
    IngressEvent::Telemetry {
        channel,
        captured_at,
        battery_pct: data.battery_level,
        volts: data.volts,
        temp_c: data.sensor_temp_c,
        rssi_dbm: data.rssi_dbm.and_then(|rssi| i8::try_from(rssi).ok()),
    }
}

fn sleep_event(
    channel: LiveChannel,
    captured_at: CaptureTime,
    delay: Option<Duration>,
) -> IngressEvent {
    IngressEvent::WakeOnMotion {
        channel,
        captured_at,
        deadline: delay
            .and_then(|delay| captured_at.0.as_duration().checked_add(delay))
            .map(MonoTime::from_elapsed),
    }
}

fn legacy_action(
    slot: &mut TrackerSlot,
    action: LegacyAction,
    channel: LiveChannel,
    captured_at: CaptureTime,
    emit: &mut impl FnMut(IngressEvent),
) {
    let pressed = action.buttons & !std::mem::replace(&mut slot.buttons, action.buttons) & 0b11;
    if pressed != 0 {
        emit(IngressEvent::ButtonAction {
            channel,
            captured_at,
            button_id: pressed.trailing_zeros() as u8,
        });
    }
    match action.timeout_ms {
        0 => (),
        u16::MAX => emit(sleep_event(channel, captured_at, None)),
        ms => emit(sleep_event(
            channel,
            captured_at,
            Some(Duration::from_millis(u64::from(ms))),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    fn decoder() -> SlimeHidDecoder {
        SlimeHidDecoder::new(SessionId(NonZeroU64::MIN))
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_report_decodes_10_11_11_exp_map_and_big_endian_wom() {
        // Exponential map before the -90° X basis offset: x=.5, y=-.25, z=.75.
        let event_bytes = b"\x07\x04\x01\x01\x23\0\x03\x0c\xe0\x80\0\x80\xff\x40\0\x32";
        let mut report = [254; HID_REPORT_SIZE];
        report[..16].copy_from_slice(event_bytes);
        let at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(10)));
        let mut events = Vec::new();
        let mut codec = decoder();
        codec
            .decode_report(&report, at, |event| events.push(event))
            .unwrap();
        assert_eq!(codec.version(), HidProtocolVersion::LegacyV2);
        let IngressEvent::Sample { channel, sample } = &events[1] else {
            panic!("not motion")
        };
        assert_eq!(channel.channel, ChannelIndex(4));
        assert_eq!(sample.captured_at, at);
        assert_eq!(sample.accel_mps2.unwrap().0, [1.0, -1.0, 0.5]);
        let q = sample.rotation.unwrap().attitude().xyzw();
        let expected = [0.304_406_6, 0.376_020_82, 0.752_041_64, 0.447_635_05];
        for (actual, expected) in q.into_iter().zip(expected) {
            assert!((actual - expected).abs() < 2e-5, "{q:?}");
        }
        assert!(
            matches!(events.last(), Some(IngressEvent::WakeOnMotion { deadline: Some(deadline), .. }) if deadline.as_duration() == Duration::from_millis(10_291))
        );
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_status_reports_loss_for_only_its_tracker() {
        let mut codec = decoder();
        let mut status = [0; LEGACY_PACKET_SIZE];
        status[0] = 3;
        status[1] = 4;
        status[4] = 180;
        status[5] = 20;
        status[15] = 44;
        let captured_at = CaptureTime(MonoTime::ZERO);
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&status, captured_at, |event| events.push(event))
            .unwrap();

        assert!(matches!(
            &events[..],
            [
                IngressEvent::SessionOpened { .. },
                IngressEvent::Telemetry {
                    battery_pct: None,
                    volts: None,
                    temp_c: None,
                    rssi_dbm: Some(-44),
                    ..
                },
                IngressEvent::PacketLoss {
                    channel: LiveChannel {
                        channel: ChannelIndex(4),
                        ..
                    },
                    received: 180,
                    lost: 20,
                    ..
                },
            ]
        ));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_mixed_packets_count_lost_sequences_per_tracker() {
        let mut codec = decoder();
        let mut events = Vec::new();
        // Dongle model, Button packets for slots 3/4:
        // slot 3: 254 -> 255 (0 lost) -> 0 (0 lost) -> 1 (0 lost) -> 1 (dup, ignored)
        //      -> 0 (late, ignored) -> 5 (3 lost), plus interleaved seq=0 RSSI padding (ignored).
        // slot 4: 30 (baseline).
        let raw = [
            0, 205, 2, 5, b'R', b'e', b'l', b'a', b'y', // Dongle Model
            254, 20, 3, 0, 1, // slot 3 seq 254 (baseline)
            30, 20, 4, 0, 1, // slot 4 seq 30 (baseline)
            255, 20, 3, 0, 1, // slot 3 seq 255 (0 lost)
            0, 8, 3, 30, // slot 3 RSSI padding seq=0 (ignored for loss & telemetry)
            0, 20, 3, 0, 1, // slot 3 seq 0 (wrap, 0 lost)
            1, 20, 3, 0, 1, // slot 3 seq 1 (0 lost)
            1, 20, 3, 0, 1, // slot 3 seq 1 (duplicate, ignored)
            0, 20, 3, 0, 1, // slot 3 seq 0 (late within 32, ignored)
            5, 20, 3, 0, 1, // slot 3 seq 5 (3 lost: 2, 3, 4)
            0, 0, // terminator
        ];
        codec
            .decode_report_bytes(&raw, CaptureTime(MonoTime::ZERO), |event| {
                events.push(event)
            })
            .unwrap();
        assert_eq!(codec.version(), HidProtocolVersion::V3);
        let gaps: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                IngressEvent::ContinuityGap {
                    dropped_packets, ..
                } => Some(dropped_packets.get()),
                _ => None,
            })
            .collect();
        assert_eq!(gaps, [3]);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::Telemetry { .. }))
        );

        events.clear();
        let at = |second| CaptureTime(MonoTime::from_elapsed(Duration::from_secs(second)));
        codec
            .decode_report_bytes(&[6, 20, 3, 0, 1, 31, 20, 4, 0, 1], at(1), |event| {
                events.push(event)
            })
            .unwrap();
        codec
            .decode_report_bytes(&[7, 20, 3, 0, 1], at(2), |event| events.push(event))
            .unwrap();
        let loss: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                IngressEvent::PacketLoss {
                    channel,
                    received,
                    lost,
                    ..
                } => Some((channel.channel.0, *received, *lost)),
                _ => None,
            })
            .collect();
        // Slot 3 in first window: seq 254, 255, 0, 1, 5, 6 = 6 received, 3 lost.
        // Slot 4 in first window: seq 30, 31 = 2 received, 0 lost.
        // Slot 3 in second window: seq 7 = 1 received, 0 lost.
        assert_eq!(loss, [(3, 6, 3), (4, 2, 0), (3, 1, 0)]);
        assert_eq!(&Command::ServerHello.encode()[..6], b"\0\xcc\x03\x01\0\0");
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_trackers_keep_full_hardware_id_and_stop_on_incomplete_suffix() {
        let raw = b"\0\xcd\x01\x0c\x01\x02\x03\x04\x05\x06\x07\x08\x99\x99\x04\x05\x09\xd0\x03\x09\x08\x07\x06\x05\x04\x03\x02\x01\x02\x40\x0f\0";
        let packets: Vec<_> = ReportPackets::new(HidProtocolVersion::V3, raw)
            .unwrap()
            .collect();
        assert_eq!(
            packets,
            [
                Packet::Dongle {
                    sequence: 0,
                    info: DongleInfo::Basic {
                        hardware_id: 0x0807_0605_0403_0201,
                        hardware_type: 4,
                        hardware_revision: 5,
                        protocol_version: None,
                    }
                },
                Packet::Tracker {
                    slot: 3,
                    sequence: 9,
                    data: TrackerData::TrackerList {
                        hardware_id: 0x0203_0405_0607_0809,
                        sensor_count: 1,
                        state: 2
                    }
                },
            ]
        );
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn sensor_mag_status_distinguishes_supported_and_enabled() {
        let at = CaptureTime(MonoTime::ZERO);
        for (mag_status, expected_has_mag, expected_mag_enabled) in
            [(0_u8, false, false), (1, true, false), (2, true, true)]
        {
            let mut codec = decoder();
            let mut events = Vec::new();
            let raw = vec![
                // Dongle Model packet negotiates V3 (seq=0, id=205, type=2, len=1, "R")
                0, 205, 2, 1, b'R',
                // DeviceInfo (len=22): seq=1, id=15, slot=2, hw_id[8], proto=3, board=24, mcu=9, rev=1, dev=0, date=0, ver=1.0.0, sensors=1
                1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1,
                // SensorInfo (len=11): seq=2, id=17, slot=2, sensor=0, imu=16, mag_status, state=1, body_pos=0, tps=100, resv=0
                2, 17, 2, 0, 16, mag_status, 1, 0, 100, 0, 0,
            ];
            codec
                .decode_report_bytes(&raw, at, |event| events.push(event))
                .unwrap();
            let reg = events
                .iter()
                .rev()
                .find_map(|event| match event {
                    IngressEvent::TrackerRegistered { meta, .. } => Some(meta),
                    _ => None,
                })
                .expect("sensor registration event");
            assert_eq!(reg.has_mag, expected_has_mag, "mag_status={mag_status}");
            assert_eq!(
                reg.mag_enabled, expected_mag_enabled,
                "mag_status={mag_status}"
            );
        }
    }

    #[test]
    fn registration_sets_pairing_id_and_limits_slimevr_manufacturer_to_official_boards() {
        let at = CaptureTime(MonoTime::ZERO);

        // V3 generic DIY board (GENERIC_NRF = 24) in slot 2
        #[cfg(feature = "hid-v3")]
        {
            let mut v3 = decoder();
            let mut events = Vec::new();
            let v3_generic = [
                0, 205, 2, 1, b'R', // Dongle Model negotiates V3
                1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0,
                1, // DeviceInfo (slot 2)
                2, 17, 2, 0, 16, 0, 1, 0, 0, 0, 0, // SensorInfo (slot 2)
            ];
            v3.decode_report_bytes(&v3_generic, at, |event| events.push(event))
                .unwrap();
            let reg = events
                .iter()
                .rev()
                .find_map(|event| match event {
                    IngressEvent::TrackerRegistered { meta, .. } => Some(meta),
                    _ => None,
                })
                .expect("v3 registration");
            assert_eq!(reg.manufacturer, None);
            assert_eq!(reg.pairing_id, Some(2));

            // Board type 25 identifies SlimeVR hardware.
            let mut v3_official = decoder();
            let mut official_events = Vec::new();
            let v3_official_bytes = [
                0, 205, 2, 1, b'R', 1, 15, 4, 1, 2, 3, 4, 5, 6, 7, 9, 3, 25, 9, 1, 0, 0, 0, 1, 0,
                0, 1, 2, 17, 4, 0, 16, 0, 1, 0, 0, 0, 0,
            ];
            v3_official
                .decode_report_bytes(&v3_official_bytes, at, |event| official_events.push(event))
                .unwrap();
            let official_reg = official_events
                .iter()
                .rev()
                .find_map(|event| match event {
                    IngressEvent::TrackerRegistered { meta, .. } => Some(meta),
                    _ => None,
                })
                .expect("v3 SlimeVR registration");
            assert_eq!(official_reg.manufacturer.as_deref(), Some("SlimeVR"));
            assert_eq!(official_reg.pairing_id, Some(4));
        }

        // Legacy V2 packet format: LegacyRegister (255) + LegacyInfo (0) in slot 3 with board_type = 24
        #[cfg(feature = "hid-legacy")]
        {
            let mut v2 = decoder();
            let mut v2_events = Vec::new();
            let mut report = [254_u8; HID_REPORT_SIZE];
            // Subpacket 0: LegacyRegister (raw[0] = 255, slot = 3, reversed 6-byte address at 2..8)
            report[0] = 255;
            report[1] = 3;
            report[2..8].copy_from_slice(&[0x67, 0x43, 0x3E, 0x60, 0x61, 0x3B]);
            // Subpacket 1: LegacyInfo (raw[0] = 0, slot = 3, board = 24, mcu = 9, imu = 16)
            report[16] = 0;
            report[17] = 3;
            report[21] = 24;
            report[22] = 9;
            report[24] = 16;
            v2.decode_report(&report, at, |event| v2_events.push(event))
                .unwrap();
            let v2_reg = v2_events
                .iter()
                .rev()
                .find_map(|event| match event {
                    IngressEvent::TrackerRegistered { meta, .. } => Some(meta),
                    _ => None,
                })
                .expect("v2 registration");
            assert_eq!(v2_reg.manufacturer, None);
            assert_eq!(v2_reg.pairing_id, Some(3));
        }
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_register_decodes_only_tagged_nonzero_bootloader_versions() {
        let mut packet = [255, 2, 1, 2, 3, 4, 5, 6, 0, 0, 0, 0, 0, 0, 0, 0];
        for (extension, expected) in [
            ([0; 4], None),
            ([0xB0, 1, 2, 3], None),
            ([0xB1, 0, 0, 0], None),
            ([0xB1, 0, 11, 0], Some([0, 11, 0])),
            ([0xB1, 1, 2, 3], Some([1, 2, 3])),
        ] {
            packet[8..12].copy_from_slice(&extension);
            assert_eq!(
                legacy_data(&packet),
                Some(TrackerData::LegacyRegister {
                    address: [6, 5, 4, 3, 2, 1],
                    bootloader_version: expected,
                })
            );
        }
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_bootloader_updates_register_only_active_slots_and_reset_on_replacement() {
        let mut codec = decoder();
        let mut registrations = |packet: &[u8]| {
            let mut versions = Vec::new();
            codec
                .decode_report_bytes(packet, CaptureTime(MonoTime::ZERO), |event| {
                    if let IngressEvent::TrackerRegistered { meta, .. } = event {
                        versions.push((meta.pairing_id, meta.bootloader_version));
                    }
                })
                .unwrap();
            versions
        };
        let mut address = [255, 2, 1, 2, 3, 4, 5, 6, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut status = [0; LEGACY_PACKET_SIZE];
        status[..3].copy_from_slice(&[3, 2, 1]);

        assert!(registrations(&address).is_empty());
        address[8..12].copy_from_slice(&[0xB1, 0, 11, 0]);
        assert!(registrations(&address).is_empty());
        assert_eq!(registrations(&status), [(Some(2), Some([0, 11, 0]))]);
        assert!(registrations(&address).is_empty());

        address[8..12].fill(0);
        assert_eq!(registrations(&address), [(Some(2), None)]);
        assert!(registrations(&address).is_empty());
        address[8..12].copy_from_slice(&[0xB1, 0, 12, 0]);
        assert_eq!(registrations(&address), [(Some(2), Some([0, 12, 0]))]);
        address[11] = 1;
        assert_eq!(registrations(&address), [(Some(2), Some([0, 12, 1]))]);

        address[2] = 7;
        address[8..12].fill(0);
        assert!(registrations(&address).is_empty());
        assert_eq!(registrations(&status), [(Some(2), None)]);
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_bootloader_is_per_slot_when_addresses_arrive_after_info() {
        let mut codec = decoder();
        let mut report = [0; HID_REPORT_SIZE];
        report[1] = 2;
        report[17] = 3;
        report[32..44].copy_from_slice(&[255, 2, 1, 2, 3, 4, 5, 6, 0xB1, 0, 11, 0]);
        report[48..56].copy_from_slice(&[255, 3, 7, 8, 9, 10, 11, 12]);
        let mut versions = Vec::new();
        codec
            .decode_report(&report, CaptureTime(MonoTime::ZERO), |event| {
                if let IngressEvent::TrackerRegistered { meta, .. } = event {
                    versions.push((meta.pairing_id, meta.bootloader_version));
                }
            })
            .unwrap();
        assert_eq!(versions, [(Some(2), Some([0, 11, 0])), (Some(3), None)]);
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn acknowledged_pairing_waits_for_registration_and_preserves_a_live_match() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::ZERO);
        let mut report = [0; 16];
        report[..2].copy_from_slice(&[3, 2]);
        codec.decode_report_bytes(&report, at, |_| {}).unwrap();

        let address = [6, 5, 4, 3, 2, 1];
        codec.pair_legacy_slot(2, address, |_| panic!("premature registration"));
        assert_eq!(codec.legacy_paired_address(2), Some(address));
        assert_eq!(codec.legacy_tracker_address(2), None);

        report[..8].copy_from_slice(&[255, 2, 1, 2, 3, 4, 5, 6]);
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&report, at, |event| events.push(event))
            .unwrap();
        assert!(matches!(
            events.as_slice(),
            [IngressEvent::TrackerRegistered { .. }, ..]
        ));
        codec.pair_legacy_slot(2, address, |_| panic!("duplicate pairing"));
        assert_eq!(codec.legacy_tracker_address(2), Some(address));

        events.clear();
        codec.pair_legacy_slot(2, [7; 6], |event| events.push(event));
        assert!(matches!(
            events.as_slice(),
            [IngressEvent::TrackerUnpaired { .. }]
        ));
        assert_eq!(codec.legacy_tracker_address(2), None);
        assert_eq!(codec.legacy_paired_address(2), Some([7; 6]));
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_invalidation_guards_replacements_and_discards_offline_pairings() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::ZERO);
        let mut report = [0; 64];
        report[..8].copy_from_slice(&[255, 0, 1, 2, 3, 4, 5, 6]);
        report[16..18].copy_from_slice(&[3, 0]);
        report[32..40].copy_from_slice(&[255, 1, 7, 2, 3, 4, 5, 6]);
        report[48..50].copy_from_slice(&[254, 0]);
        codec.decode_report(&report, at, |_| {}).unwrap();

        let mut events = Vec::new();
        codec.invalidate_legacy_slot(0, Some([6, 5, 4, 3, 2, 7]), |event| events.push(event));
        assert_eq!(codec.legacy_tracker_address(0), Some([6, 5, 4, 3, 2, 1]));
        assert!(events.is_empty());
        codec.invalidate_all_legacy_slots(|event| events.push(event));
        assert_eq!(codec.legacy_paired_address(0), None);
        assert_eq!(codec.legacy_paired_address(1), None);
        assert!(matches!(
            events.as_slice(),
            [IngressEvent::TrackerUnpaired {
                channel: LiveChannel {
                    channel: ChannelIndex(0),
                    ..
                }
            }]
        ));

        codec
            .decode_report_bytes(&report[..16], at, |_| {})
            .unwrap();
        assert_eq!(codec.legacy_tracker_address(0), None);
    }

    #[cfg(feature = "hid-legacy")]
    #[test]
    fn legacy_register_alone_does_not_register_until_data_packet_arrives() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(1)));

        // Only LegacyRegister (receiver flash pairing list for an offline tracker) -> no TrackerRegistered.
        let mut reg_only = [254_u8; HID_REPORT_SIZE];
        reg_only[0] = 255;
        reg_only[1] = 2;
        reg_only[2..8].copy_from_slice(&[0x67, 0x43, 0x3E, 0x60, 0x61, 0x3B]);
        let mut events = Vec::new();
        codec
            .decode_report(&reg_only, at, |event| events.push(event))
            .unwrap();
        let address = [0x3B, 0x61, 0x60, 0x3E, 0x43, 0x67];
        assert_eq!(codec.legacy_paired_address(2), Some(address));
        assert_eq!(codec.legacy_paired_address(3), None);
        assert_eq!(codec.legacy_tracker_address(2), None);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, IngressEvent::TrackerRegistered { .. })),
            "LegacyRegister alone must not surface offline paired trackers"
        );

        // Once a valid data packet arrives (e.g. LegacyStatus with RSSI + Error, no info/rotation),
        // TrackerRegistered is emitted before Telemetry/PacketLoss/TrackerStatusUpdated.
        let mut status_report = [254_u8; HID_REPORT_SIZE];
        status_report[0] = 3;
        status_report[1] = 2;
        status_report[2] = 3; // SVR_STATUS_ERROR
        status_report[4] = 10;
        status_report[5] = 1;
        status_report[15] = 52;
        events.clear();
        codec
            .decode_report(&status_report, at, |event| events.push(event))
            .unwrap();
        assert_eq!(codec.legacy_tracker_address(2), Some(address));
        assert_eq!(codec.legacy_paired_address(2), Some(address));
        reg_only[2] = 1;
        codec.decode_report(&reg_only, at, |_| {}).unwrap();
        assert_eq!(
            codec.legacy_paired_address(2),
            Some([0x3B, 0x61, 0x60, 0x3E, 0x43, 1])
        );
        assert_eq!(codec.legacy_tracker_address(2), None);

        let reg_pos = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    IngressEvent::TrackerRegistered {
                        channel: LiveChannel {
                            channel: ChannelIndex(2),
                            ..
                        },
                        meta,
                        ..
                    } if meta.imu_type == 0
                )
            })
            .expect("registered on first valid data packet");
        let rssi_pos = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    IngressEvent::Telemetry {
                        channel: LiveChannel {
                            channel: ChannelIndex(2),
                            ..
                        },
                        rssi_dbm: Some(-52),
                        ..
                    }
                )
            })
            .expect("rssi telemetry");
        let err_pos = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    IngressEvent::TrackerStatusUpdated {
                        channel: LiveChannel {
                            channel: ChannelIndex(2),
                            ..
                        },
                        status: TrackerStatus::Error,
                        completed_rest_calibration: None,
                    }
                )
            })
            .expect("error status");
        assert!(reg_pos < rssi_pos && rssi_pos < err_pos);
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_sensor_info_emits_error_status_after_registration() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::ZERO);
        let raw = [
            0, 205, 2, 1, b'R', // Dongle Model negotiates V3
            1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1, // DeviceInfo
            2, 17, 2, 0, 0, 0, 3, 0, 0, 0, 0, // SensorInfo: imu=0, state=3 (Error)
        ];
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&raw, at, |event| events.push(event))
            .unwrap();

        let reg_pos = events
            .iter()
            .position(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
            .expect("registered");
        let err_pos = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    IngressEvent::TrackerStatusUpdated {
                        status: TrackerStatus::Error,
                        ..
                    }
                )
            })
            .expect("error status");
        assert!(err_pos > reg_pos);
    }

    #[test]
    fn encodes_tracker_events_control_commands() {
        let query = Command::query_tracker_events(1).encode();
        assert_eq!(
            &query[..9],
            &[
                RCV_HID_TYPE_CMD,
                1,
                RCV_HID_OP_TRACKER_EVENTS,
                0,
                TRACKER_EVENT_VERSION,
                TRACKER_EVENT_ACTION_QUERY,
                ALL_TRACKERS,
                0,
                0,
            ]
        );
        assert!(query[9..].iter().all(|&b| b == 0));

        let sub = Command::subscribe_tracker_events(2, TRACKER_EVENT_MASK_ALL).encode();
        assert_eq!(
            &sub[..8],
            &[
                RCV_HID_TYPE_CMD,
                2,
                RCV_HID_OP_TRACKER_EVENTS,
                0,
                TRACKER_EVENT_VERSION,
                TRACKER_EVENT_ACTION_SUBSCRIBE,
                ALL_TRACKERS,
                TRACKER_EVENT_MASK_ALL,
            ]
        );

        let renew = Command::renew_tracker_events(3, TRACKER_EVENT_MASK_ALL).encode();
        assert_eq!(renew[5], TRACKER_EVENT_ACTION_RENEW);
        assert_eq!(renew[7], TRACKER_EVENT_MASK_ALL);

        let unsub = Command::unsubscribe_tracker_events(4).encode();
        assert_eq!(unsub[5], TRACKER_EVENT_ACTION_UNSUBSCRIBE);
        assert_eq!(unsub[7], 0);
    }

    #[test]
    fn encodes_v3_commands_with_pure_usb_payload_framing() {
        let ts: u64 = 0x0123_4567_89ab_cdef;
        let hello = Command::HelloDongle {
            seq: 7,
            send_all: true,
            server_time_ms: ts,
        }
        .encode();
        assert_eq!(&hello[..5], &[7, 204, 3, 1, 1]);
        assert_eq!(&hello[5..13], &ts.to_le_bytes());
        assert!(hello[13..].iter().all(|&b| b == 0));

        let tracker_hello = Command::HelloTracker {
            seq: 8,
            tracker: 5,
            server_time_ms: ts,
        }
        .encode();
        assert_eq!(&tracker_hello[..6], &[8, 50, 5, 3, 1, 0x80]);
        assert_eq!(&tracker_hello[6..14], &ts.to_le_bytes());
        assert!(tracker_hello[14..].iter().all(|&b| b == 0));

        let list = Command::SendTrackersList { seq: 9 }.encode();
        assert_eq!(&list[..2], &[9, 207]);
        assert!(list[2..].iter().all(|&b| b == 0));

        let clear = Command::ClearPairing {
            seq: 10,
            tracker: Some(2),
        }
        .encode();
        assert_eq!(&clear[..3], &[10, 206, 2]);
        assert!(clear[3..].iter().all(|&b| b == 0));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_sequence_loss_handles_zero_wrap_and_late_window() {
        let mut slot = TrackerSlot::default();
        assert_eq!(slot.sequence_loss(0), Some(0));
        assert_eq!(slot.sequence_loss(1), Some(0));

        let mut wrap = TrackerSlot::default();
        assert_eq!(wrap.sequence_loss(254), Some(0));
        assert_eq!(wrap.sequence_loss(255), Some(0));
        assert_eq!(wrap.sequence_loss(0), Some(0));
        assert_eq!(wrap.sequence_loss(1), Some(0));

        let mut drop_to_zero = TrackerSlot::default();
        assert_eq!(drop_to_zero.sequence_loss(250), Some(0));
        assert_eq!(drop_to_zero.sequence_loss(0), Some(5));

        let mut drop_across_zero = TrackerSlot::default();
        assert_eq!(drop_across_zero.sequence_loss(255), Some(0));
        assert_eq!(drop_across_zero.sequence_loss(1), Some(1));

        let mut late = TrackerSlot::default();
        assert_eq!(late.sequence_loss(100), Some(0));
        assert_eq!(late.sequence_loss(100), None);
        assert_eq!(late.sequence_loss(99), None);
        assert_eq!(late.sequence_loss(68), None); // exactly 32 behind -> late
        assert_eq!(late.sequence_loss(101), Some(0));

        let mut wrap_late = TrackerSlot::default();
        assert_eq!(wrap_late.sequence_loss(1), Some(0));
        assert_eq!(wrap_late.sequence_loss(255), None);
        assert_eq!(wrap_late.sequence_loss(2), Some(0));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_basic_13b_reads_protocol_version_and_ignores_64b_struct_garbage() {
        let mut report = [0xAA; HID_REPORT_SIZE];
        report[..17].copy_from_slice(&[0x42, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 4]);
        // Inject a fake LegacyInfo header right after the 13B Basic payload to verify it is ignored.
        report[17] = 1;
        report[18] = 0;
        report[19] = 3;
        assert_eq!(v3_basic_dongle_protocol_version(&report), Some(4));

        let mut codec =
            SlimeHidDecoder::with_version(SessionId(NonZeroU64::MIN), HidProtocolVersion::V3);
        let mut events = Vec::new();
        codec
            .decode_report(&report, CaptureTime(MonoTime::ZERO), |e| events.push(e))
            .unwrap();
        assert_eq!(events.len(), 2); // SessionOpened + DongleAttached only
        assert!(matches!(
            &events[1],
            IngressEvent::DongleAttached { meta, .. } if meta.protocol_version == Some(4)
        ));

        // Follow-up Model update retains the cached protocol version (4).
        events.clear();
        codec
            .decode_report_bytes(
                &[0, 205, 2, 3, b'B', b'T', b'F'],
                CaptureTime(MonoTime::ZERO),
                |e| events.push(e),
            )
            .unwrap();
        assert!(matches!(
            &events[..],
            [IngressEvent::DongleAttached { meta, .. }]
                if meta.protocol_version == Some(4) && meta.model.as_deref() == Some("BTF")
        ));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_timeout_ms_and_device_state_64bit_runtime() {
        let mut codec =
            SlimeHidDecoder::with_version(SessionId(NonZeroU64::MIN), HidProtocolVersion::V3);
        let at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(10)));
        let encode_timeout = |seq: u8, ms: u64| {
            let mut pkt = [0u8; 12];
            pkt[0] = seq;
            pkt[1] = 19;
            pkt[2] = 2;
            pkt[3] = 1;
            pkt[4..12].copy_from_slice(&ms.to_le_bytes());
            pkt
        };
        let mut deadlines = Vec::new();
        for (seq, ms) in [
            (1, 0u64),
            (2, 1),
            (3, 1_500),
            (4, HID_TIME_UNKNOWN),
            (5, 0x0000_0001_0000_0001),
        ] {
            codec
                .decode_report_bytes(&encode_timeout(seq, ms), at, |e| {
                    if let IngressEvent::WakeOnMotion { deadline, .. } = e {
                        deadlines.push(deadline.map(MonoTime::as_duration));
                    }
                })
                .unwrap();
        }
        assert_eq!(
            deadlines,
            [
                Some(Duration::from_secs(10)),
                Some(Duration::from_millis(10_001)),
                Some(Duration::from_millis(11_500)),
                None,
                Some(Duration::from_secs(10) + Duration::from_millis(0x0000_0001_0000_0001)),
            ]
        );

        let mut state_pkt = [0u8; 16];
        state_pkt[..8].copy_from_slice(&[6, 18, 2, 80, 120, 30, 31, 1]);
        state_pkt[8..16].copy_from_slice(&3_600u64.to_le_bytes());
        let mut runtimes = Vec::new();
        codec
            .decode_report_bytes(&state_pkt, at, |e| {
                if let IngressEvent::BatteryRuntime { runtime_us, .. } = e {
                    runtimes.push(runtime_us);
                }
            })
            .unwrap();
        assert_eq!(runtimes, [Some(3_600_000_000)]);
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_legacy_encapsulation_avoids_duplicate_loss_and_preserves_v3_sensor_meta() {
        let mut codec =
            SlimeHidDecoder::with_version(SessionId(NonZeroU64::MIN), HidProtocolVersion::V3);
        let at = CaptureTime(MonoTime::ZERO);
        let mut setup = Vec::new();
        // DeviceInfo (22B) + SensorInfo (11B, state=1, body_pos=4/Waist) for slot 2.
        setup.extend_from_slice(&[
            1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 25, 9, 1, 0, 0, 0, 2, 0, 0, 1,
        ]);
        setup.extend_from_slice(&[2, 17, 2, 0, 16, 2, 1, 4, 100, 0, 0]);
        codec.decode_report_bytes(&setup, at, |_| {}).unwrap();

        // Encapsulated LegacyInfo (ID 0, seq=0 valid!) + LegacyStatus (ID 3, seq=3) + zero tail.
        let mut bundle = [0u8; HID_REPORT_SIZE];
        // LegacyInfo: seq=0 (will be ignored as late after seq 2, that's fine; test seq=3 next)
        bundle[0..17].copy_from_slice(&[3, 0, 2, 80, 100, 128, 1, 2, 0, 5, 0, 0, 0, 0, 1, 0, 42]);
        // LegacyStatus: seq=4, id=3, slot=2, status=1, received=99, lost=7, rssi=40
        bundle[17..34].copy_from_slice(&[4, 3, 2, 1, 0, 99, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40]);
        let mut events = Vec::new();
        codec
            .decode_report(&bundle, at, |e| events.push(e))
            .unwrap();

        // No duplicate PacketLoss from LegacyStatus in V3, and no bogus TrackerRegistered clobbering v3 metadata.
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::PacketLoss { .. }))
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
        );
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::Telemetry {
                rssi_dbm: Some(-40),
                ..
            }
        )));
        // Verify seq=0 LegacyInfo works when non-zero bytes are present, while trailing zero padding stops cleanly.
        let mut zero_seq_info = [0u8; 34];
        zero_seq_info[0..17]
            .copy_from_slice(&[0, 0, 5, 80, 100, 128, 24, 9, 0, 16, 1, 0, 0, 1, 2, 3, 45]);
        let packets: Vec<_> = ReportPackets::new(HidProtocolVersion::V3, &zero_seq_info)
            .unwrap()
            .collect();
        assert_eq!(packets.len(), 1);
        assert!(matches!(
            packets[0],
            Packet::Tracker {
                slot: 5,
                sequence: 0,
                data: TrackerData::LegacyInfo { .. }
            }
        ));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_rssi_padding_does_not_surface_offline_tracker_and_unpair_clears_slot() {
        let mut codec =
            SlimeHidDecoder::with_version(SessionId(NonZeroU64::MIN), HidProtocolVersion::V3);
        let at = CaptureTime(MonoTime::ZERO);

        // Paired but offline tracker in TrackerList(state=0), followed by seq=0 RSSI padding.
        let report = [
            0, 208, 2, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, // TrackerList slot 2, disconnected
            0, 8, 2, 41, // Receiver RSSI padding seq=0
        ];
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&report, at, |e| events.push(e))
            .unwrap();
        assert!(!events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerRegistered { .. } | IngressEvent::Telemetry { .. }
        )));
        assert!(codec.pending_hello_trackers().next().is_none());

        // Tracker connects (state=1) -> requests HELLO_TRACKER.
        codec
            .decode_report_bytes(&[0, 208, 2, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1], at, |_| {})
            .unwrap();
        assert_eq!(codec.pending_hello_trackers().collect::<Vec<_>>(), [2]);

        // Live motion registers tracker and flushes the cached RSSI (-41) once.
        events.clear();
        codec
            .decode_report_bytes(&[1, 9, 2, 0, 0, 0, 0, 0, 0, 255, 127], at, |e| {
                events.push(e)
            })
            .unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
        );
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::Telemetry {
                rssi_dbm: Some(-41),
                ..
            }
        )));

        // DeviceInfo(sensor_count=1) alone keeps HELLO_TRACKER pending until SensorInfo arrives.
        codec
            .decode_report_bytes(
                &[
                    2, 15, 2, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1,
                ],
                at,
                |_| {},
            )
            .unwrap();
        assert_eq!(codec.pending_hello_trackers().collect::<Vec<_>>(), [2]);

        // SensorInfo(sensor=0) completes the handshake and clears pending HELLO_TRACKER.
        codec
            .decode_report_bytes(&[3, 17, 2, 0, 16, 2, 1, 0, 100, 0, 0], at, |_| {})
            .unwrap();
        assert!(codec.pending_hello_trackers().next().is_none());

        // Unpair via hardware_id == 0 && state == 0 emits TrackerUnpaired and clears slot.
        events.clear();
        codec
            .decode_report_bytes(&[0, 208, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], at, |e| {
                events.push(e)
            })
            .unwrap();
        assert!(matches!(
            &events[..],
            [IngressEvent::TrackerUnpaired {
                channel: LiveChannel {
                    channel: ChannelIndex(2),
                    ..
                }
            }]
        ));
        assert!(codec.slots[2].hardware_id.is_none());
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_nonzero_rssi_advances_sequence_and_pre_registration_rssi_flushes_on_register() {
        let mut codec =
            SlimeHidDecoder::with_version(SessionId(NonZeroU64::MIN), HidProtocolVersion::V3);
        let at = CaptureTime(MonoTime::ZERO);

        // 1. Pre-registration RSSI padding + Motion arrives before TrackerList:
        //    must NOT swallow RSSI before registration; flushes when TrackerList registers slot 4.
        let mut events = Vec::new();
        codec
            .decode_report_bytes(
                &[0, 8, 4, 43, 10, 9, 4, 0, 0, 0, 0, 0, 0, 255, 127],
                at,
                |e| events.push(e),
            )
            .unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::Telemetry { .. }))
        );

        events.clear();
        codec
            .decode_report_bytes(&[0, 208, 4, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1], at, |e| {
                events.push(e)
            })
            .unwrap();
        let reg_pos = events
            .iter()
            .position(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
            .expect("registered on TrackerList");
        let rssi_pos = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    IngressEvent::Telemetry {
                        rssi_dbm: Some(-43),
                        ..
                    }
                )
            })
            .expect("cached RSSI flushed after registration");
        assert!(rssi_pos > reg_pos);

        // 2. Non-zero air RSSI (seq=11) advances sequence cleanly (10 -> 11 -> 12 = 0 drops),
        //    and seq=0 padding between 12 and 13 also causes 0 drops.
        events.clear();
        codec
            .decode_report_bytes(
                &[
                    11, 8, 4, 38, // air RSSI seq=11
                    12, 20, 4, 0, 1, // button seq=12
                    0, 8, 4, 37, // padding RSSI seq=0
                    13, 20, 4, 0, 1, // button seq=13
                ],
                at,
                |e| events.push(e),
            )
            .unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::ContinuityGap { .. }))
        );

        // 3. Empty-slot unpair clears pre-identity Motion state so a later offline tracker
        //    assigned to the same slot does not inherit `seen_data` or `last_sequence`.
        codec
            .decode_report_bytes(&[100, 9, 5, 0, 0, 0, 0, 0, 0, 255, 127], at, |_| {})
            .unwrap();
        assert!(codec.slots[5].seen_data);
        codec
            .decode_report_bytes(&[0, 208, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], at, |_| {})
            .unwrap();
        assert!(!codec.slots[5].seen_data);
        assert_eq!(codec.slots[5].last_sequence, None);

        events.clear();
        codec
            .decode_report_bytes(&[0, 208, 5, 9, 9, 9, 9, 9, 9, 9, 9, 1, 0], at, |e| {
                events.push(e)
            })
            .unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
        );

        // 4. Early-registration packet without its own RSSI (e.g. Button) flushes cached RSSI once.
        events.clear();
        codec
            .decode_report_bytes(
                &[
                    0, 208, 6, 6, 6, 6, 6, 6, 6, 6, 6, 1, 1, // TrackerList slot 6
                    0, 8, 6, 43, // cached RSSI padding (-43)
                    1, 20, 6, 0, 1, // Button triggers early registration
                ],
                at,
                |e| events.push(e),
            )
            .unwrap();
        let reg_pos = events
            .iter()
            .position(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
            .expect("registered on Button");
        let rssi_events: Vec<_> = events
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                matches!(
                    e,
                    IngressEvent::Telemetry {
                        rssi_dbm: Some(-43),
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(rssi_events.len(), 1);
        assert!(rssi_events[0].0 > reg_pos);

        // 5. Handshake completion supports SensorInfo before DeviceInfo AND sensor_count == 0.
        codec
            .decode_report_bytes(&[0, 208, 7, 7, 7, 7, 7, 7, 7, 7, 7, 1, 1], at, |_| {})
            .unwrap();
        assert!(codec.pending_hello_trackers().any(|s| s == 7));
        codec
            .decode_report_bytes(&[1, 17, 7, 0, 16, 0, 1, 0, 100, 0, 0], at, |_| {})
            .unwrap();
        assert!(codec.pending_hello_trackers().any(|s| s == 7));
        codec
            .decode_report_bytes(
                &[
                    2, 15, 7, 7, 7, 7, 7, 7, 7, 7, 7, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1,
                ],
                at,
                |_| {},
            )
            .unwrap();
        assert!(!codec.pending_hello_trackers().any(|s| s == 7));

        codec
            .decode_report_bytes(&[0, 208, 8, 8, 8, 8, 8, 8, 8, 8, 8, 0, 1], at, |_| {})
            .unwrap();
        assert!(codec.pending_hello_trackers().any(|s| s == 8));
        codec
            .decode_report_bytes(
                &[
                    1, 15, 8, 8, 8, 8, 8, 8, 8, 8, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 0,
                ],
                at,
                |_| {},
            )
            .unwrap();
        assert!(!codec.pending_hello_trackers().any(|s| s == 8));
    }

    #[cfg(feature = "hid-v3")]
    #[test]
    fn v3_non_basic_classifier_distinguishes_v3_padding_from_legacy_slots() {
        let mut rssi_padding = [0u8; HID_REPORT_SIZE];
        for (i, chunk) in rssi_padding.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *chunk = [0, 8, i as u8, 40];
        }
        assert!(is_v3_non_basic_report(&rssi_padding));

        // 5 * Rotation (55B) + 1 * Button (5B) + 1 * seq=0 RSSI padding (4B) = 64B valid v3 bundle.
        let mut packed_v3 = [0u8; HID_REPORT_SIZE];
        for i in 0..5 {
            let start = i * 11;
            packed_v3[start..start + 11].copy_from_slice(&[
                (i + 1) as u8,
                9,
                1,
                0,
                0,
                0,
                0,
                0,
                0,
                255,
                127,
            ]);
        }
        packed_v3[55..60].copy_from_slice(&[6, 20, 1, 0, 1]);
        packed_v3[60..64].copy_from_slice(&[0, 8, 1, 40]);
        assert!(is_v3_non_basic_report(&packed_v3));

        let tracker_list = [0, 208, 2, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1];
        assert!(is_v3_non_basic_report(&tracker_list));

        let dongle_model = [0, 205, 2, 3, b'B', b'T', b'F'];
        assert!(is_v3_non_basic_report(&dongle_model));

        // Legacy slot 16 motion packet (16B) must NOT look like v3 CustomBoardId (id=16).
        let mut legacy_slot16 = [0u8; 16];
        legacy_slot16[0] = 1;
        legacy_slot16[1] = 16;
        legacy_slot16[8] = 255;
        legacy_slot16[9] = 127;
        assert!(!is_v3_non_basic_report(&legacy_slot16));

        // Legacy REGISTER for slot 8 must NOT look like v3.
        let mut legacy_reg = [0u8; HID_REPORT_SIZE];
        legacy_reg[..8].copy_from_slice(&[255, 8, 1, 2, 3, 4, 5, 6]);
        assert!(!is_v3_non_basic_report(&legacy_reg));

        // Legacy padding (`0xF8` / `254`) must NOT look like v3.
        let mut legacy_pad = [0u8; HID_REPORT_SIZE];
        legacy_pad[0] = 0xF8;
        assert!(!is_v3_non_basic_report(&legacy_pad));
        assert!(!is_v3_non_basic_report(&[254u8; 16]));
    }

    #[cfg(feature = "hid-legacy-ext")]
    #[test]
    fn decodes_tracker_events_ack_and_all_event_kinds() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::from_elapsed(Duration::from_secs(10)));

        // Record 0: ACK for query/subscribe (seq=1, op=224, status=OK, ver=1, caps=0x3f, lease=15000ms, active=1, mask=0x1f)
        // Record 1: Power WILL_WOM (normal) for tracker 3
        // Record 2: TrackerRest (NotRest, Observed) for tracker 3
        // Record 3: Calibration (ImuZro, auto, End, Success, op_id=42, phase=16 APPLIED, detail=0) for tracker 3
        let mut report = [0u8; HID_REPORT_SIZE];
        let lease = 15_000u16.to_le_bytes();
        report[0..16].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            1,
            RCV_HID_OP_TRACKER_EVENTS,
            TRACKER_EVENT_STATUS_OK,
            TRACKER_EVENT_VERSION,
            0x3f,
            3,
            10,
            0xd0,
            0x07,
            0x10,
            0x27,
            lease[0],
            lease[1],
            ALL_TRACKERS,
            0x01 | (TRACKER_EVENT_MASK_ALL << 1),
        ]);
        report[16..32].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            7, // NOTICE, outcome=NONE
            3, // tracker_id
            0x11,
            0x22,
            0x33,
            0x44, // nonce
            1,
            0, // seq=1
            0,
            0,    // op_id=0
            0x30, // POWER
            1,    // WILL_WOM
            1,    // WOM_NORMAL
        ]);
        report[32..48].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            6, // STATE, outcome=NONE
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            2,
            0,
            0,
            0,
            0x20, // TRACKER_REST
            0,    // NOT_REST
            0,    // OBSERVED
        ]);
        report[48..64].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            4 | (1 << 4), // END | SUCCESS
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            3,
            0,
            42,
            0,        // op_id=42
            1 | 0x80, // IMU_ZRO | AUTO
            16,       // APPLIED
            0,        // REASON_NONE
        ]);

        let mut events = Vec::new();
        codec
            .decode_report(&report, at, |event| events.push(event))
            .unwrap();

        let ack = codec.take_events_ack().expect("events ACK decoded");
        assert!(ack.supports_tracker_events());
        assert_eq!(ack.seq, 1);
        assert_eq!(ack.lease_ms, 15_000);
        assert!(ack.active);
        assert_eq!(ack.kind_mask, TRACKER_EVENT_MASK_ALL);

        // No TrackerRegistered should be emitted from tracker events alone.
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, IngressEvent::TrackerRegistered { .. }))
        );
        // WILL_WOM projects to a +5s WakeOnMotion deadline AND emits TrackerEvent.
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::WakeOnMotion {
                channel: LiveChannel {
                    channel: ChannelIndex(3),
                    ..
                },
                deadline: Some(d),
                ..
            } if *d == MonoTime::from_elapsed(Duration::from_secs(15))
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerEvent {
                channel: LiveChannel {
                    channel: ChannelIndex(3),
                    ..
                },
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Tracker,
                    boot_nonce: 0x4433_2211,
                    event_seq: 2,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::NotRest,
                        detail: TrackerRestDetail::Observed,
                    },
                },
                ..
            }
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerEvent {
                event: TrackerFirmwareEvent {
                    kind: TrackerFirmwareEventKind::Calibration {
                        kind: TrackerCalibrationKind::ImuZro,
                        auto_origin: true,
                        event: TrackerCalibrationEvent::End,
                        outcome: TrackerCalibrationOutcome::Success,
                        operation_id: 42,
                        phase: 16,
                        detail: 0,
                    },
                    ..
                },
                ..
            }
        )));

        // Receiver observation (op=226, outcome=UNKNOWN) + WOM_CANCELLED + FusionRest + ButtonClickGroup.
        let mut report2 = [254u8; HID_REPORT_SIZE];
        report2[0..16].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_OBSERVATION,
            6 | (5 << 4), // STATE | UNKNOWN
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            4,
            0,
            0,
            0,
            0x20, // TRACKER_REST
            2,    // UNKNOWN
            3,    // NO_FRESH_FRAME
        ]);
        report2[16..32].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            7, // NOTICE | NONE
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            5,
            0,
            0,
            0,
            0x30, // POWER
            6,    // WOM_CANCELLED
            2,    // FORCED
        ]);
        report2[32..48].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            6,
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            6,
            0,
            0,
            0,
            0x21, // FUSION_REST
            1,    // REST_DETECTED
            2,    // EQF
        ]);
        report2[48..64].copy_from_slice(&[
            RCV_HID_TYPE_CMD_ACK,
            0,
            RCV_HID_OP_TRACKER_EVENT,
            7,
            3,
            0x11,
            0x22,
            0x33,
            0x44,
            7,
            0,
            0,
            0,
            0x31, // BUTTON
            1,    // CLICK_GROUP
            3,    // 3 clicks
        ]);
        events.clear();
        codec
            .decode_report(&report2, at, |event| events.push(event))
            .unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerEvent {
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Receiver,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::Unknown,
                        detail: TrackerRestDetail::NoFreshFrame,
                    },
                    ..
                },
                ..
            }
        )));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, IngressEvent::WakeOnMotion { deadline: None, .. }))
        );
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerEvent {
                event: TrackerFirmwareEvent {
                    kind: TrackerFirmwareEventKind::FusionRest {
                        state: FusionRestState::RestDetected,
                        backend: FusionBackend::Eqf,
                    },
                    ..
                },
                ..
            }
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            IngressEvent::TrackerEvent {
                event: TrackerFirmwareEvent {
                    kind: TrackerFirmwareEventKind::ButtonClickGroup { count: 3 },
                    ..
                },
                ..
            }
        )));
    }

    #[cfg(all(feature = "hid-legacy", not(feature = "hid-v3")))]
    #[test]
    fn legacy_only_detecting_first_report_resolves_to_legacy_v2() {
        // Legacy status packet whose second byte is 205 (would trigger V3 detection in dual builds).
        let mut report = [0u8; LEGACY_PACKET_SIZE];
        report[0] = 3;
        report[1] = 205;
        report[15] = 40;
        let packets: Vec<_> = ReportPackets::new(HidProtocolVersion::DetectingFirstReport, &report)
            .unwrap()
            .collect();
        assert!(matches!(
            packets.as_slice(),
            [Packet::Tracker {
                slot: 205,
                data: TrackerData::LegacyStatus { rssi_dbm: -40, .. },
                ..
            }]
        ));

        let mut codec = decoder();
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&report, CaptureTime(MonoTime::ZERO), |e| events.push(e))
            .unwrap();
        assert_eq!(codec.version(), HidProtocolVersion::LegacyV2);
        assert!(matches!(
            events.first(),
            Some(IngressEvent::SessionOpened {
                origin: TransportOrigin::HidLegacy,
                ..
            })
        ));
    }

    #[cfg(all(feature = "hid-v3", not(feature = "hid-legacy")))]
    #[test]
    fn v3_only_detecting_first_report_resolves_to_v3() {
        // Non-205 V3 packet whose length is not a multiple of 16 (would fail as LegacyV2).
        let raw = [1u8, 20, 2, 0, 1];
        let packets: Vec<_> = ReportPackets::new(HidProtocolVersion::DetectingFirstReport, &raw)
            .unwrap()
            .collect();
        assert_eq!(
            packets,
            [Packet::Tracker {
                slot: 2,
                sequence: 1,
                data: TrackerData::Button { id: 0, state: 1 },
            }]
        );

        let mut codec = decoder();
        let mut events = Vec::new();
        codec
            .decode_report_bytes(&raw, CaptureTime(MonoTime::ZERO), |e| events.push(e))
            .unwrap();
        assert_eq!(codec.version(), HidProtocolVersion::V3);
        assert!(matches!(
            events.first(),
            Some(IngressEvent::SessionOpened {
                origin: TransportOrigin::HidV3,
                ..
            })
        ));
    }

    #[test]
    fn slimenrf_hid_role_classification_distinguishes_dongle_trackers_from_receivers() {
        for pid in [0x7690, 0x7691, 0x7693] {
            assert_eq!(
                classify_slimenrf_hid_device(0x1209, pid, None),
                Some(SlimeNrfHidRole::Receiver)
            );
            assert!(is_slimenrf_hid_receiver(0x1209, pid, None));
        }

        // Real firmware product strings on 0x7692.
        assert_eq!(
            classify_slimenrf_hid_device(0x1209, 0x7692, Some("SlimeNRF Tracker nRF52840 Dongle")),
            Some(SlimeNrfHidRole::DirectTracker)
        );
        assert!(!is_slimenrf_hid_receiver(
            0x1209,
            0x7692,
            Some("SlimeNRF Tracker nRF52840 Dongle")
        ));
        assert_eq!(
            classify_slimenrf_hid_device(0x1209, 0x7692, Some("SlimeNRF Tracker ProMicro")),
            Some(SlimeNrfHidRole::DirectTracker)
        );
        assert_eq!(
            classify_slimenrf_hid_device(0x1209, 0x7692, None),
            Some(SlimeNrfHidRole::DirectTracker)
        );

        for receiver_name in [
            "SlimeNRF Receiver nRF52840 Dongle",
            "Dawn Tracker nRF Receiver 2",
            "FoxDongle",
            "SlimeNRF Receiver Custom",
        ] {
            assert_eq!(
                classify_slimenrf_hid_device(0x1209, 0x7692, Some(receiver_name)),
                Some(SlimeNrfHidRole::Receiver),
                "expected Receiver for {receiver_name:?}"
            );
            assert!(is_slimenrf_hid_receiver(
                0x1209,
                0x7692,
                Some(receiver_name)
            ));
        }

        assert_eq!(
            classify_slimenrf_hid_device(0x4E76, 0xD200, None),
            Some(SlimeNrfHidRole::Receiver)
        );
        assert!(!is_slimenrf_hid_receiver(0x4E76, 0xD200, None));
        assert_eq!(classify_slimenrf_hid_device(0x1209, 0x7694, None), None);
    }

    #[test]
    fn parseable_slimenrf_report_accepts_valid_reports_and_rejects_foreign_frames() {
        assert!(!is_parseable_slimenrf_report(&[]));
        assert!(!is_parseable_slimenrf_report(&[0u8; HID_REPORT_SIZE + 1]));
        assert!(!is_parseable_slimenrf_report(&[0u8; HID_REPORT_SIZE]));
        assert!(!is_parseable_slimenrf_report(&[0xFFu8; HID_REPORT_SIZE]));
        assert!(!is_parseable_slimenrf_report(&[0xAAu8; HID_REPORT_SIZE]));
        assert!(!is_parseable_slimenrf_report(&[1, 2, 3]));
        assert!(!is_parseable_slimenrf_report(&[255u8; 15]));
        assert!(!is_parseable_slimenrf_report(&[255u8; 17]));

        let mut console_ctrl = [0u8; HID_REPORT_SIZE];
        console_ctrl[..6].copy_from_slice(&[0x11, 204, 5, 2, 0, 0]);
        assert!(!is_parseable_slimenrf_report(&console_ctrl));

        let mut console_ctrl_seq208 = [0u8; HID_REPORT_SIZE];
        console_ctrl_seq208[..6].copy_from_slice(&[0x11, 208, 5, 2, 0, 0]);
        assert!(!is_parseable_slimenrf_report(&console_ctrl_seq208));

        let mut console_log = [0u8; HID_REPORT_SIZE];
        console_log[..10].copy_from_slice(b"\x13\x01\x00\x06hello\n");
        assert!(!is_parseable_slimenrf_report(&console_log));

        // Console LOG_DATA with seq == 208 overlaps v3 TrackerList byte 1 and must still be rejected.
        let mut console_log_seq208 = [0u8; HID_REPORT_SIZE];
        console_log_seq208[..10]
            .copy_from_slice(&[0x13, 208, 0, 6, b'h', b'e', b'l', b'l', b'o', b'\n']);
        assert!(!is_parseable_slimenrf_report(&console_log_seq208));
        assert!(!is_parseable_slimenrf_report(&console_log_seq208[..10]));

        #[cfg(feature = "hid-v3")]
        {
            let mut v3_basic = [0xCCu8; HID_REPORT_SIZE];
            v3_basic[..17].copy_from_slice(&[0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3]);
            assert!(is_parseable_slimenrf_report(&v3_basic));
            assert!(is_parseable_slimenrf_report(&v3_basic[..17]));

            let mut v3_model = [0u8; 11];
            v3_model[..4].copy_from_slice(&[0, 205, 2, 7]);
            v3_model[4..].copy_from_slice(b"SlimeV3");
            assert!(is_parseable_slimenrf_report(&v3_model));

            let v3_list = [0u8, 208, 2, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1];
            assert!(is_parseable_slimenrf_report(&v3_list));

            let mut v3_rssi_pad = [0u8; HID_REPORT_SIZE];
            for (i, chunk) in v3_rssi_pad.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                *chunk = [0, 8, i as u8, 42];
            }
            assert!(is_parseable_slimenrf_report(&v3_rssi_pad));

            // Standalone v3 rotation without RSSI padding (compact and zero-padded 64B).
            let v3_rot = [1u8, 9, 2, 0, 0, 0, 0, 0, 0, 255, 127];
            assert!(is_parseable_slimenrf_report(&v3_rot));
            let mut v3_rot_64 = [0u8; HID_REPORT_SIZE];
            v3_rot_64[..v3_rot.len()].copy_from_slice(&v3_rot);
            assert!(is_parseable_slimenrf_report(&v3_rot_64));

            // Non-zero trailing garbage after a v3 packet must fail.
            let mut v3_rot_garbage = [0u8; 12];
            v3_rot_garbage[..v3_rot.len()].copy_from_slice(&v3_rot);
            v3_rot_garbage[11] = 0xAA;
            assert!(!is_parseable_slimenrf_report(&v3_rot_garbage));
        }

        #[cfg(feature = "hid-legacy")]
        {
            // Full 64-byte idle keepalive is valid; shorter padding-only reports are not.
            assert!(is_parseable_slimenrf_report(&[254u8; HID_REPORT_SIZE]));
            assert!(!is_parseable_slimenrf_report(&[254u8; LEGACY_PACKET_SIZE]));

            // Canonical firmware 0xF8 padding alone must never confirm a channel.
            let mut all_f8_pad = [0u8; HID_REPORT_SIZE];
            for slot in all_f8_pad.as_chunks_mut::<LEGACY_PACKET_SIZE>().0 {
                slot[0] = 0xF8;
            }
            assert!(!is_parseable_slimenrf_report(&all_f8_pad));
            assert!(!is_parseable_slimenrf_report(
                &all_f8_pad[..LEGACY_PACKET_SIZE]
            ));

            // LegacyRegister with valid MAC padded by 0, 254, or canonical 0xF8 slots.
            let mut reg_zero_pad = [0u8; HID_REPORT_SIZE];
            reg_zero_pad[..8].copy_from_slice(&[255, 0, 1, 2, 3, 4, 5, 6]);
            assert!(is_parseable_slimenrf_report(&reg_zero_pad));

            let mut reg_fe_pad = [254u8; HID_REPORT_SIZE];
            reg_fe_pad[..16].fill(0);
            reg_fe_pad[..8].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6]);
            assert!(is_parseable_slimenrf_report(&reg_fe_pad));

            let mut reg_f8_pad = all_f8_pad;
            reg_f8_pad[..16].fill(0);
            reg_f8_pad[..8].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6]);
            assert!(is_parseable_slimenrf_report(&reg_f8_pad));

            // Valid firmware-info (0xF1) and OTA status (0xF4) records with 0xF8 padding.
            let mut fw_info_f8 = all_f8_pad;
            fw_info_f8[..16].copy_from_slice(b"\xf1\x03\x01xiao_ble/nrf5");
            assert!(is_parseable_slimenrf_report(&fw_info_f8));
            assert!(!is_parseable_slimenrf_report(&[0xF1u8; LEGACY_PACKET_SIZE]));

            let mut ota_status_f8 = all_f8_pad;
            ota_status_f8[..16]
                .copy_from_slice(&[0xF4, 3, 2, 0, 1, 64, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0]);
            assert!(is_parseable_slimenrf_report(&ota_status_f8));
            assert!(!is_parseable_slimenrf_report(&[0xF4u8; LEGACY_PACKET_SIZE]));

            // LegacyRegister with zeroed or erased MAC is rejected.
            let mut reg_zero_mac = [0u8; LEGACY_PACKET_SIZE];
            reg_zero_mac[0] = 255;
            assert!(!is_parseable_slimenrf_report(&reg_zero_mac));
            let mut reg_ff_mac = [0u8; LEGACY_PACKET_SIZE];
            reg_ff_mac[0] = 255;
            reg_ff_mac[2..8].fill(0xFF);
            assert!(!is_parseable_slimenrf_report(&reg_ff_mac));

            // LegacyInfo requires mag_status <= 2 and non-zero metadata fields.
            let valid_info = [0u8, 4, 88, 100, 0, 24, 9, 0, 16, 2, 0, 0, 1, 2, 3, 39];
            assert!(is_parseable_slimenrf_report(&valid_info));
            let mut bad_mag_info = valid_info;
            bad_mag_info[9] = 3;
            assert!(!is_parseable_slimenrf_report(&bad_mag_info));
            let mut empty_meta_info = [0u8; LEGACY_PACKET_SIZE];
            empty_meta_info[1] = 4;
            empty_meta_info[15] = 39;
            assert!(!is_parseable_slimenrf_report(&empty_meta_info));

            // Legacy motion / status / runtime / action types 1..=7.
            for pkt_type in 1..=7u8 {
                let mut pkt = [0u8; LEGACY_PACKET_SIZE];
                pkt[0] = pkt_type;
                assert!(!is_parseable_slimenrf_report(&pkt));
                pkt[2] = 1;
                assert!(is_parseable_slimenrf_report(&pkt));
            }

            // Legacy command ACK (RCV_HID_TYPE_CMD_ACK).
            let mut cmd_ack = [0u8; LEGACY_PACKET_SIZE];
            cmd_ack[..4].copy_from_slice(&[RCV_HID_TYPE_CMD_ACK, 1, 220, 0]);
            assert!(is_parseable_slimenrf_report(&cmd_ack));

            let mut bad_ack = [0u8; LEGACY_PACKET_SIZE];
            bad_ack[0] = RCV_HID_TYPE_CMD_ACK;
            assert!(!is_parseable_slimenrf_report(&bad_ack));

            #[cfg(feature = "hid-legacy-ext")]
            {
                let events_ack = [
                    RCV_HID_TYPE_CMD_ACK,
                    1,
                    RCV_HID_OP_TRACKER_EVENTS,
                    TRACKER_EVENT_STATUS_OK,
                    TRACKER_EVENT_VERSION,
                    0x3f,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0x98,
                    0x3a,
                    255,
                    0x3f,
                ];
                assert!(is_parseable_slimenrf_report(&events_ack));

                let tracker_event = [
                    RCV_HID_TYPE_CMD_ACK,
                    0,
                    RCV_HID_OP_TRACKER_EVENT,
                    7,
                    3,
                    0x11,
                    0x22,
                    0x33,
                    0x44,
                    7,
                    0,
                    0,
                    0,
                    0x31,
                    1,
                    3,
                ];
                assert!(is_parseable_slimenrf_report(&tracker_event));
            }

            // Mixing a valid chunk with a foreign chunk must fail.
            let mut mixed = [0u8; 32];
            mixed[..8].copy_from_slice(&[255, 0, 1, 2, 3, 4, 5, 6]);
            mixed[16..20].copy_from_slice(&[0x11, 1, 0, 2]);
            assert!(!is_parseable_slimenrf_report(&mixed));
        }
    }
}
