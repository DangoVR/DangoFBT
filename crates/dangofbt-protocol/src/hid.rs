//! SlimeNRF report negotiation, legacy and v3 packet codecs, and ingress projection.

use std::borrow::Cow;
use std::num::NonZeroU16;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, Bone, CaptureTime, ChannelIndex, DongleHardwareMeta, DongleId, FusionBackend,
    FusionRestState, HardwareTrackerId, IngressEvent, LiveChannel, MonoTime, PoseTime, RawRotation,
    RawSample, SessionId, TrackerCalibrationEvent, TrackerCalibrationKind,
    TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
    TrackerHardwareMeta, TrackerIdentity, TrackerPowerPhase, TrackerRestDetail, TrackerRestState,
    TrackerStatus, TransportOrigin, Vector,
};

use crate::{DecodeError, tracker_axes};

mod firmware_info;
pub use firmware_info::{FirmwareInfo, FirmwareInfoAssembler, RECEIVER_OTA_ID};

pub const HID_REPORT_SIZE: usize = 64;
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
const PACKET_LOSS_WINDOW: Duration = Duration::from_secs(1);
const TRACKER_EVENT_WOM_ADVANCE: Duration = Duration::from_secs(5);

/// Negotiation is decided by byte 1 of the first nonempty report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidProtocolVersion {
    DetectingFirstReport,
    LegacyV2,
    V3,
}

/// Server-to-dongle HID commands, padded to a full report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    ServerHello,
    SendTrackersList,
    QueryFirmwareInfo {
        target: u8,
    },
    ClearPairing {
        tracker: Option<u8>,
    },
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
            Self::SendTrackersList => bytes[1] = 207,
            Self::QueryFirmwareInfo { target } => bytes[1..3].copy_from_slice(&[0xF0, target]),
            Self::ClearPairing { tracker } => {
                bytes[1] = 206;
                bytes[2] = tracker.unwrap_or(ALL_TRACKERS);
            }
            Self::TrackerEventsControl {
                seq,
                action,
                target,
                mask,
            } => {
                bytes[1] = RCV_HID_TYPE_CMD;
                bytes[2] = seq;
                bytes[3] = RCV_HID_OP_TRACKER_EVENTS;
                bytes[4] = 0;
                bytes[5] = TRACKER_EVENT_VERSION;
                bytes[6] = action;
                bytes[7] = target;
                bytes[8] = mask;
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
    },
    CustomBoardId(Cow<'a, str>),
    SensorInfo {
        sensor: u8,
        info: SensorInfo,
    },
    DeviceState {
        telemetry: Telemetry,
        device_temp_c: Option<f32>,
        state: u8,
        runtime_seconds: Option<u32>,
    },
    Timeout {
        reason: u8,
        seconds: Option<u32>,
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

/// Decoded packet in report order. A sequence of zero is not counted for loss.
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
        255 => TrackerData::LegacyRegister {
            address: std::array::from_fn(|index| raw[7 - index]),
            bootloader_version: firmware_info::uf2_version(&raw[8..12]),
        },
        _ => return None,
    })
}

fn dongle_info(raw: &[u8]) -> Option<DongleInfo<'_>> {
    let bytes = &raw[4..];
    let text = || String::from_utf8_lossy(bytes);
    Some(match raw[2] {
        1 if bytes.len() >= 12 => DongleInfo::Basic {
            hardware_id: read_u64(bytes),
            hardware_type: bytes[10],
            hardware_revision: bytes[11],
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

fn v3_packet_len(bytes: &[u8]) -> Option<usize> {
    Some(match *bytes.get(1)? {
        8 => 4,
        9 => 11,
        10 | 11 | 17 => 9,
        12 | 18 => 12,
        13 | 14 => 10,
        15 => 21,
        16 => 16,
        19 => 8,
        20 | 204 => 5,
        21 | 208 | 209 => 13,
        205 => 4 + usize::from(*bytes.get(3)?),
        206 => 3,
        207 => 2,
        _ => return None,
    })
}

fn v3_tracker_data(raw: &[u8]) -> Option<TrackerData<'_>> {
    let id = raw[1];
    let time = |offset| match read_u32(&raw[offset..]) {
        u32::MAX => None,
        value => Some(value),
    };
    let temp = |offset: usize| (raw[offset] != 0).then(|| f32::from(raw[offset] as i8));
    Some(match id {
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
            seconds: time(4),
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

/// Allocation-free walker over the supported packet types of one report.
#[derive(Debug, Clone)]
pub struct ReportPackets<'a> {
    version: HidProtocolVersion,
    bytes: &'a [u8],
}

impl<'a> ReportPackets<'a> {
    /// Uses a negotiated version or detects it from the report's first packet.
    pub fn new(version: HidProtocolVersion, bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let version = match version {
            HidProtocolVersion::DetectingFirstReport if bytes.get(1) == Some(&205) => {
                HidProtocolVersion::V3
            }
            HidProtocolVersion::DetectingFirstReport => HidProtocolVersion::LegacyV2,
            known => known,
        };
        if bytes.len() > HID_REPORT_SIZE
            || (version == HidProtocolVersion::LegacyV2
                && !bytes.len().is_multiple_of(LEGACY_PACKET_SIZE))
        {
            return Err(DecodeError("invalid HID report length"));
        }
        Ok(Self { version, bytes })
    }
}

impl<'a> Iterator for ReportPackets<'a> {
    type Item = Packet<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        while !self.bytes.is_empty() {
            if self.version == HidProtocolVersion::LegacyV2 {
                let (raw, rest) = self.bytes.split_at(LEGACY_PACKET_SIZE);
                self.bytes = rest;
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
                } else if let Some(data) = legacy_data(raw) {
                    return Some(Packet::Tracker {
                        slot: raw[1],
                        sequence: 0,
                        data,
                    });
                }
            } else {
                let Some((raw, rest)) =
                    v3_packet_len(self.bytes).and_then(|len| self.bytes.split_at_checked(len))
                else {
                    // Reserved IDs and an incomplete suffix end a v3 bundle.
                    self.bytes = &[];
                    return None;
                };
                self.bytes = rest;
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
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HardwareId {
    Legacy([u8; 6]),
    V3(u64),
}

impl HardwareId {
    fn into_tracker_identity(self) -> TrackerIdentity {
        match self {
            Self::Legacy(wireless_addr) => {
                TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr })
            }
            Self::V3(hardware_id) => TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: hardware_id.to_be_bytes(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct PacketLossWindow {
    started_at: Option<CaptureTime>,
    received: u32,
    lost: u32,
}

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
    last_sequence: u8,
    loss_window: PacketLossWindow,
    buttons: u8,
    seen_data: bool,
    registered: bool,
}

impl TrackerSlot {
    fn sequence_loss(&mut self, sequence: u8) -> Option<u8> {
        if sequence == 0 || sequence == self.last_sequence {
            return None;
        }
        let previous = std::mem::replace(&mut self.last_sequence, sequence);
        Some(if previous == 0 {
            0
        } else {
            sequence.wrapping_sub(previous).wrapping_sub(1)
        })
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
    slots: [TrackerSlot; 256],
    dongle_id: Option<u64>,
    hardware_type: Option<u8>,
    hardware_revision: Option<u8>,
    custom_hardware_type: Option<Box<str>>,
    firmware: Option<Box<str>>,
    model: Option<Box<str>>,
    manufacturer: Option<Box<str>>,
    firmware_date_unix: Option<i64>,
    last_events_ack: Option<TrackerEventsAck>,
}

impl SlimeHidDecoder {
    #[must_use]
    pub const fn new(session: SessionId) -> Self {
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
            last_sequence: 0,
            loss_window: PacketLossWindow::EMPTY,
            buttons: 0,
            seen_data: false,
            registered: false,
        };
        Self {
            session,
            version: HidProtocolVersion::DetectingFirstReport,
            slots: [SLOT; 256],
            dongle_id: None,
            hardware_type: None,
            hardware_revision: None,
            custom_hardware_type: None,
            firmware: None,
            model: None,
            manufacturer: None,
            firmware_date_unix: None,
            last_events_ack: None,
        }
    }

    #[must_use]
    pub const fn take_events_ack(&mut self) -> Option<TrackerEventsAck> {
        self.last_events_ack.take()
    }

    #[must_use]
    pub const fn session(&self) -> SessionId {
        self.session
    }

    #[must_use]
    pub const fn version(&self) -> HidProtocolVersion {
        self.version
    }

    #[must_use]
    pub fn legacy_tracker_address(&self, slot: u8) -> Option<[u8; 6]> {
        let slot = &self.slots[usize::from(slot)];
        match slot.hardware_id {
            Some(HardwareId::Legacy(address)) if slot.registered => Some(address),
            _ => None,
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
        mut emit: impl FnMut(IngressEvent),
    ) -> Result<(), DecodeError> {
        if report.is_empty() {
            return Ok(());
        }
        let packets = ReportPackets::new(self.version, report)?;
        if self.version == HidProtocolVersion::DetectingFirstReport {
            self.version = packets.version;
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
                Packet::Dongle { info, .. } => self.dongle_packet(info, &mut emit),
                Packet::DongleEventsAck(ack) => {
                    self.last_events_ack = Some(ack);
                }
            }
        }
        Ok(())
    }

    fn dongle_packet(&mut self, info: DongleInfo<'_>, emit: &mut impl FnMut(IngressEvent)) {
        match info {
            DongleInfo::Basic {
                hardware_id,
                hardware_type,
                hardware_revision,
            } if self.dongle_id != Some(hardware_id)
                || self.hardware_type != Some(hardware_type)
                || self.hardware_revision != Some(hardware_revision) =>
            {
                self.dongle_id = Some(hardware_id);
                self.hardware_type = Some(hardware_type);
                self.hardware_revision = Some(hardware_revision);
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
                    protocol_version: Some(3),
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
        let channel = LiveChannel {
            session: self.session,
            channel: ChannelIndex(u16::from(id)),
        };
        if let TrackerData::TrackerList { hardware_id, .. } = data
            && id == ALL_TRACKERS
        {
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
        let slot = &mut self.slots[usize::from(id)];
        let v3_identity_changed = match &data {
            TrackerData::DeviceInfo { hardware_id, .. } => {
                slot.attach(HardwareId::V3(*hardware_id))
            }
            _ => false,
        };
        if !matches!(data, TrackerData::TrackerList { .. })
            && let Some(lost) = slot.sequence_loss(sequence)
        {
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
                emit(event);
            }
        }
        let mut registration_changed = false;
        let mut status_update: Option<TrackerStatus> = None;
        match data {
            TrackerData::LegacyRegister {
                address,
                bootloader_version,
            } => {
                let attached = slot.attach(HardwareId::Legacy(address));
                registration_changed =
                    slot.seen_data && (attached || slot.bootloader_version != bootloader_version);
                slot.bootloader_version = bootloader_version;
            }
            TrackerData::LegacyInfo {
                tracker,
                sensor,
                telemetry,
            } => {
                registration_changed =
                    !slot.registered || slot.info != Some(tracker) || slot.sensor != sensor;
                slot.info = Some(tracker);
                slot.sensor = sensor;
                if registration_changed
                    && let Some(event) = slot.registration(channel, self.version)
                {
                    slot.registered = true;
                    emit(event);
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
                emit(telemetry_event(
                    channel,
                    captured_at,
                    Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    },
                ));
                emit(IngressEvent::PacketLoss {
                    channel,
                    captured_at,
                    received: u32::from(received),
                    lost: u32::from(lost),
                });
                status_update = svr_status_to_tracker_status(status);
            }
            TrackerData::Rssi(rssi_dbm) => {
                emit(telemetry_event(
                    channel,
                    captured_at,
                    Telemetry {
                        rssi_dbm: Some(rssi_dbm),
                        ..Telemetry::default()
                    },
                ));
            }
            TrackerData::LegacyMotion {
                motion,
                telemetry,
                action,
            } => {
                emit(sample_event(channel, captured_at, motion));
                if let Some(telemetry) = telemetry {
                    emit(telemetry_event(channel, captured_at, telemetry));
                }
                if let Some(action) = action {
                    legacy_action(slot, action, channel, captured_at, emit);
                }
            }
            TrackerData::LegacyAction { action, rssi_dbm } => {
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
            TrackerData::Motion(motion) if motion.sensor.is_none() => {
                emit(sample_event(channel, captured_at, motion))
            }
            TrackerData::DeviceInfo {
                tracker, protocol, ..
            } => {
                registration_changed = !slot.registered
                    || v3_identity_changed
                    || slot.info != Some(tracker)
                    || slot.protocol != Some(protocol);
                slot.protocol = Some(protocol);
                slot.info = Some(tracker);
            }
            TrackerData::CustomBoardId(name) => {
                let changed = slot.custom_board.as_deref() != Some(name.as_ref());
                if changed {
                    slot.custom_board = Some(name.into_owned().into_boxed_str());
                }
                registration_changed = !slot.registered || changed;
            }
            TrackerData::TrackerList { hardware_id, .. } => {
                registration_changed = slot.attach(HardwareId::V3(hardware_id)) && slot.seen_data;
            }
            TrackerData::SensorInfo { sensor: 0, info } => {
                registration_changed = !slot.registered || slot.sensor != info;
                slot.sensor = info;
                status_update = svr_status_to_tracker_status(info.state);
            }
            TrackerData::DeviceState {
                telemetry,
                runtime_seconds,
                ..
            } => {
                emit(telemetry_event(channel, captured_at, telemetry));
                if let Some(secs) = runtime_seconds {
                    emit(IngressEvent::BatteryRuntime {
                        channel,
                        captured_at,
                        runtime_us: (secs > 0).then(|| i64::from(secs) * 1_000_000),
                    });
                }
            }
            TrackerData::Timeout { seconds, .. } => emit(sleep_event(
                channel,
                captured_at,
                seconds.map(|value| Duration::from_secs(u64::from(value))),
            )),
            TrackerData::Button { id, .. } => emit(IngressEvent::ButtonAction {
                channel,
                captured_at,
                button_id: id,
            }),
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
            TrackerData::Motion(_) | TrackerData::SensorInfo { .. } => (),
        }
        if registration_changed && let Some(event) = slot.registration(channel, self.version) {
            slot.registered = true;
            emit(event);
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

    #[test]
    fn v3_mixed_packets_count_lost_sequences_per_tracker() {
        let mut codec = decoder();
        let mut events = Vec::new();
        // Dongle model, RSSI for 3/4, wrap, duplicate, ignored zero, a real gap, terminator.
        let raw = b"\0\xcd\x02\x05Relay\xfe\x08\x03\x28\x1e\x08\x04\x20\xff\x08\x03\x20\x01\x08\x03\x20\x01\x08\x03\x20\0\x08\x03\x20\x05\x08\x03\x1e\0\0";
        codec
            .decode_report_bytes(raw, CaptureTime(MonoTime::ZERO), |event| events.push(event))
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
        assert_eq!(gaps, [1, 3]);
        assert!(matches!(
            events.last(),
            Some(IngressEvent::Telemetry {
                rssi_dbm: Some(-30),
                ..
            })
        ));
        events.clear();
        let at = |second| CaptureTime(MonoTime::from_elapsed(Duration::from_secs(second)));
        codec
            .decode_report_bytes(b"\x06\x08\x03\x20\x1f\x08\x04\x20", at(1), |event| {
                events.push(event)
            })
            .unwrap();
        codec
            .decode_report_bytes(b"\x07\x08\x03\x20", at(2), |event| events.push(event))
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
        assert_eq!(loss, [(3, 5, 4), (4, 2, 0), (3, 1, 0)]);
        assert_eq!(&Command::ServerHello.encode()[..6], b"\0\xcc\x03\x01\0\0");
    }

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
                        hardware_revision: 5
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
                // DeviceInfo (len=21): seq=1, id=15, slot=2, hw_id[8], proto=3, board=24, mcu=9, rev=1, dev=0, date=0, ver=1.0.0
                1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0,
                // SensorInfo (len=9): seq=2, id=17, slot=2, sensor=0, imu=16, mag_status, state=1, body_pos=0, pad=0
                2, 17, 2, 0, 16, mag_status, 1, 0, 0,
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
        let mut v3 = decoder();
        let mut events = Vec::new();
        let v3_generic = [
            0, 205, 2, 1, b'R', // Dongle Model negotiates V3
            1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0,
            0, // DeviceInfo (slot 2)
            2, 17, 2, 0, 16, 0, 1, 0, 0, // SensorInfo (slot 2)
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

        // SlimeVR board (board_type = 25) gets "SlimeVR" manufacturer
        let mut v3_official = decoder();
        let mut official_events = Vec::new();
        let v3_official_bytes = [
            0, 205, 2, 1, b'R', 1, 15, 4, 1, 2, 3, 4, 5, 6, 7, 9, 3, 25, 9, 1, 0, 0, 0, 1, 0, 0, 2,
            17, 4, 0, 16, 0, 1, 0, 0,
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
            .expect("v3 official registration");
        assert_eq!(official_reg.manufacturer.as_deref(), Some("SlimeVR"));
        assert_eq!(official_reg.pairing_id, Some(4));

        // Legacy V2 packet format: LegacyRegister (255) + LegacyInfo (0) in slot 3 with board_type = 24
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
        assert_eq!(
            codec.legacy_tracker_address(2),
            Some([0x3B, 0x61, 0x60, 0x3E, 0x43, 0x67])
        );
        reg_only[2] = 1;
        codec.decode_report(&reg_only, at, |_| {}).unwrap();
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

    #[test]
    fn v3_sensor_info_emits_error_status_after_registration() {
        let mut codec = decoder();
        let at = CaptureTime(MonoTime::ZERO);
        let raw = [
            0, 205, 2, 1, b'R', // Dongle Model negotiates V3
            1, 15, 2, 1, 2, 3, 4, 5, 6, 7, 8, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, // DeviceInfo
            2, 17, 2, 0, 0, 0, 3, 0, 0, // SensorInfo: imu=0, state=3 (Error)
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
            &query[..10],
            &[
                0,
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
        assert!(query[10..].iter().all(|&b| b == 0));

        let sub = Command::subscribe_tracker_events(2, TRACKER_EVENT_MASK_ALL).encode();
        assert_eq!(
            &sub[..9],
            &[
                0,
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
        assert_eq!(renew[6], TRACKER_EVENT_ACTION_RENEW);
        assert_eq!(renew[8], TRACKER_EVENT_MASK_ALL);

        let unsub = Command::unsubscribe_tracker_events(4).encode();
        assert_eq!(unsub[6], TRACKER_EVENT_ACTION_UNSUBSCRIBE);
        assert_eq!(unsub[8], 0);
    }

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
}
