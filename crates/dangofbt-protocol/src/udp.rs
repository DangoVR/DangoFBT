//! Big-endian SlimeVR Wi-Fi tracker datagrams, including full and compact bundles.

use crate::{DecodeError, tracker_axes};
use dangofbt_domain::RawRotation;

pub const DEFAULT_UDP_TRACKER_PORT: u16 = 6969;
pub const SERVER_FEATURE_FLAGS: u8 = 0b11;
const HEADER: usize = 12;

/// A top-level frame. Members inside a bundle do not have independent packet numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Datagram<'a> {
    pub packet_type: u32,
    pub packet_number: u64,
    pub packet: Packet<'a>,
}

/// Optional fields of an incoming device handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handshake<'a> {
    pub board_type: Option<u16>,
    pub imu_type: Option<u32>,
    pub mcu_type: Option<u16>,
    pub protocol_version: u32,
    pub firmware: Option<&'a str>,
    pub mac: Option<[u8; 6]>,
}

/// Tracker status common to sensor info and its acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SensorStatus {
    Disconnected = 0,
    Ok = 1,
    Error = 2,
}

/// Sensor info, with progressively richer fields in newer firmware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensorInfo {
    pub sensor: u8,
    pub status: SensorStatus,
    pub imu_type: Option<u8>,
    pub config_flags: Option<u16>,
    pub completed_rest_calibration: Option<bool>,
    pub tracker_position: Option<u8>,
    pub tracker_data_type: Option<u8>,
}

/// A rotation and/or acceleration observation, still in the firmware wire basis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub sensor: u8,
    pub rotation_xyzw: Option<[f32; 4]>,
    pub acceleration: Option<[f32; 3]>,
    pub data_type: Option<u8>,
    pub calibration_info: Option<u8>,
}

impl Motion {
    /// Converts the decoded IMU quaternion to tracking axes, preserving its sign.
    #[must_use]
    pub fn tracking_rotation(self) -> Option<RawRotation> {
        self.rotation_xyzw
            .map(|q| RawRotation::from_wire_xyzw(tracker_axes(q)))
    }

    /// Applies the acceleration convention negotiated by the handshake.
    #[must_use]
    pub fn corrected_acceleration(self, protocol_version: u32) -> Option<[f32; 3]> {
        self.acceleration.map(|[x, y, z]| match protocol_version {
            0..=21 => [y, -x, z],
            22 => [-x, -y, z],
            _ => [x, y, z],
        })
    }
}

/// Payload values defined by the tracker protocol. Retired and unknown IDs stay opaque.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Packet<'a> {
    Heartbeat,
    Handshake(Handshake<'a>),
    Motion(Motion),
    PingPong(u32),
    Serial(&'a str),
    Battery {
        volts: Option<f32>,
        level: f32,
    },
    Tap {
        sensor: u8,
        tap: u8,
    },
    Error {
        sensor: u8,
        number: u8,
    },
    SensorInfo(SensorInfo),
    MagnetometerAccuracy {
        sensor: u8,
        accuracy: f32,
    },
    SignalStrength {
        sensor: u8,
        dbm: i8,
    },
    Temperature {
        sensor: u8,
        celsius: f32,
    },
    UserAction(u8),
    FeatureFlags(&'a [u8]),
    AckConfigChange {
        sensor: u8,
        config: u16,
    },
    SetConfigFlag {
        sensor: u8,
        config: u16,
        enabled: bool,
    },
    Flex {
        sensor: u8,
        value: f32,
    },
    Position {
        sensor: u8,
        position: [f32; 3],
    },
    Bundle(Bundle<'a>),
    ProtocolChange {
        protocol: u8,
        version: u8,
    },
    Opaque {
        packet_type: u32,
        data: &'a [u8],
    },
}

/// A borrowed sequence of length-prefixed bundle members.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bundle<'a> {
    bytes: &'a [u8],
    compact: bool,
}

impl<'a> IntoIterator for Bundle<'a> {
    type Item = Result<Packet<'a>, DecodeError>;
    type IntoIter = BundleIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        BundleIter(self)
    }
}

/// A lazy decoder of member packets in wire order, stopping on a malformed packet.
#[derive(Debug, Clone)]
pub struct BundleIter<'a>(Bundle<'a>);

impl<'a> Iterator for BundleIter<'a> {
    type Item = Result<Packet<'a>, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        let bytes = &mut self.0.bytes;
        let header_len = if self.0.compact { 1 } else { 2 };
        while bytes.len() >= header_len {
            let member = (|| {
                let (len, type_bytes) = if self.0.compact {
                    (usize::from(take::<1>(bytes)?[0]), 1)
                } else {
                    (usize::from(u16::from_be_bytes(take(bytes)?)), 4)
                };
                let member = take_slice(bytes, len)?;
                if member.len() < type_bytes {
                    return Ok(None);
                }
                let mut payload = member;
                let packet_type = if self.0.compact {
                    u32::from(take::<1>(&mut payload)?[0])
                } else {
                    u32::from_be_bytes(take(&mut payload)?)
                };
                decode_payload(packet_type, payload).map(Some)
            })();
            match member {
                Ok(Some(packet)) => return Some(Ok(packet)),
                Ok(None) => (),
                Err(err) => {
                    *bytes = &[];
                    return Some(Err(err));
                }
            }
        }
        None
    }
}

fn take_slice<'a>(bytes: &mut &'a [u8], len: usize) -> Result<&'a [u8], DecodeError> {
    let (head, tail) = bytes
        .split_at_checked(len)
        .ok_or(DecodeError("truncated UDP packet"))?;
    *bytes = tail;
    Ok(head)
}

fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], DecodeError> {
    let (&head, tail) = bytes
        .split_first_chunk()
        .ok_or(DecodeError("truncated UDP packet"))?;
    *bytes = tail;
    Ok(head)
}

fn text<'a>(bytes: &mut &'a [u8], len: usize) -> Result<&'a str, DecodeError> {
    std::str::from_utf8(take_slice(bytes, len)?).map_err(|_| DecodeError("invalid UDP text"))
}

fn optional<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    take(bytes).ok()
}

fn float(bytes: &mut &[u8]) -> Result<f32, DecodeError> {
    let f = f32::from_be_bytes(take(bytes)?);
    Ok(if f.is_nan() { 0.0 } else { f })
}

fn vector(bytes: &mut &[u8]) -> Result<[f32; 3], DecodeError> {
    Ok([float(bytes)?, float(bytes)?, float(bytes)?])
}

fn quaternion(bytes: &mut &[u8]) -> Result<[f32; 4], DecodeError> {
    let q = [take(bytes)?, take(bytes)?, take(bytes)?, take(bytes)?].map(f32::from_be_bytes);
    Ok(if q.iter().any(|v| v.is_nan()) || q == [0.0; 4] {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        q
    })
}

fn packed(bytes: &mut &[u8], scale: f32) -> Result<f32, DecodeError> {
    Ok(f32::from(i16::from_be_bytes(take(bytes)?)) * scale)
}

fn handshake(mut bytes: &[u8]) -> Result<Handshake<'_>, DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError("empty UDP handshake"));
    }
    let board_type = optional(&mut bytes).map(|b| u32::from_be_bytes(b) as u16);
    let imu_type = optional(&mut bytes).map(u32::from_be_bytes);
    let mcu_type = optional(&mut bytes).map(|b| u32::from_be_bytes(b) as u16);
    let _legacy_imu = optional::<12>(&mut bytes);
    let protocol_version = optional(&mut bytes).map_or(0, u32::from_be_bytes);
    let firmware = if let Some([len]) = optional(&mut bytes) {
        Some(text(&mut bytes, usize::from(len))?)
    } else {
        None
    };
    let mac = optional(&mut bytes).filter(|mac| *mac != [0; 6]);
    Ok(Handshake {
        board_type,
        imu_type,
        mcu_type,
        protocol_version,
        firmware,
        mac,
    })
}

/// Reads a top-level datagram as a big-endian type, sequence number and typed payload.
pub fn decode(bytes: &[u8]) -> Result<Datagram<'_>, DecodeError> {
    let mut payload = bytes;
    let packet_type = u32::from_be_bytes(take(&mut payload)?);
    let packet_number = u64::from_be_bytes(take(&mut payload)?);
    let packet = decode_payload(packet_type, payload)?;
    Ok(Datagram {
        packet_type,
        packet_number,
        packet,
    })
}

/// Decodes one raw payload, with the type already read from its outer or bundle header.
pub fn decode_payload(packet_type: u32, mut bytes: &[u8]) -> Result<Packet<'_>, DecodeError> {
    let mut byte = || take::<1>(&mut bytes).map(|[v]| v);
    Ok(match packet_type {
        0 => Packet::Heartbeat,
        1 | 16 | 17 | 23 => {
            let sensor = match packet_type {
                1 => 0,
                16 => 1,
                _ => byte()?,
            };
            let data_type = if packet_type == 17 {
                Some(byte()?)
            } else {
                None
            };
            let (rotation, acceleration) = if packet_type == 23 {
                let [x, y, z, w] = [
                    take(&mut bytes)?,
                    take(&mut bytes)?,
                    take(&mut bytes)?,
                    take(&mut bytes)?,
                ]
                .map(|v| f32::from(i16::from_be_bytes(v)));
                let norm = (x * x + y * y + z * z + w * w).sqrt();
                let q = if norm == 0.0 {
                    [0.0, 0.0, 0.0, 1.0]
                } else {
                    [x / norm, y / norm, z / norm, w / norm]
                };
                let accel = [
                    packed(&mut bytes, 1.0 / 128.0)?,
                    packed(&mut bytes, 1.0 / 128.0)?,
                    packed(&mut bytes, 1.0 / 128.0)?,
                ];
                (q, Some(accel))
            } else {
                (quaternion(&mut bytes)?, None)
            };
            let calibration_info = (packet_type == 17).then(|| bytes.first().copied().unwrap_or(0));
            Packet::Motion(Motion {
                sensor,
                rotation_xyzw: Some(rotation),
                acceleration,
                data_type,
                calibration_info,
            })
        }
        3 => Packet::Handshake(handshake(bytes)?),
        4 => {
            let acceleration = vector(&mut bytes)?;
            Packet::Motion(Motion {
                sensor: bytes.first().copied().unwrap_or(0),
                rotation_xyzw: None,
                acceleration: Some(acceleration),
                data_type: None,
                calibration_info: None,
            })
        }
        10 => Packet::PingPong(u32::from_be_bytes(take(&mut bytes)?)),
        11 => {
            let len = u32::from_be_bytes(take(&mut bytes)?) as usize;
            Packet::Serial(text(&mut bytes, len)?)
        }
        12 => {
            let volts = if bytes.len() >= 8 {
                Some(float(&mut bytes)?)
            } else {
                None
            };
            Packet::Battery {
                volts,
                level: float(&mut bytes)?,
            }
        }
        13 => Packet::Tap {
            sensor: byte()?,
            tap: byte()?,
        },
        14 => Packet::Error {
            sensor: byte()?,
            number: byte()?,
        },
        15 => Packet::SensorInfo(SensorInfo {
            sensor: byte()?,
            status: match byte()? {
                1 => SensorStatus::Ok,
                2 => SensorStatus::Error,
                _ => SensorStatus::Disconnected,
            },
            imu_type: optional::<1>(&mut bytes).map(|[v]| v),
            config_flags: optional(&mut bytes).map(u16::from_be_bytes),
            completed_rest_calibration: optional::<1>(&mut bytes).map(|[v]| v != 0),
            tracker_position: optional::<1>(&mut bytes).map(|[v]| v),
            tracker_data_type: optional::<1>(&mut bytes).map(|[v]| v),
        }),
        18 => Packet::MagnetometerAccuracy {
            sensor: byte()?,
            accuracy: float(&mut bytes)?,
        },
        19 => Packet::SignalStrength {
            sensor: byte()?,
            dbm: byte()? as i8,
        },
        20 => Packet::Temperature {
            sensor: byte()?,
            celsius: if bytes.len() >= 4 {
                float(&mut bytes)?
            } else {
                0.0
            },
        },
        21 => Packet::UserAction(byte()?),
        22 => Packet::FeatureFlags(bytes),
        24 => Packet::AckConfigChange {
            sensor: byte()?,
            config: u16::from_be_bytes(take(&mut bytes)?),
        },
        25 => Packet::SetConfigFlag {
            sensor: byte()?,
            config: u16::from_be_bytes(take(&mut bytes)?),
            enabled: bytes
                .first()
                .copied()
                .ok_or(DecodeError("missing UDP config state"))?
                != 0,
        },
        26 => Packet::Flex {
            sensor: byte()?,
            value: float(&mut bytes)?,
        },
        27 => Packet::Position {
            sensor: byte()?,
            position: vector(&mut bytes)?,
        },
        100 | 101 => Packet::Bundle(Bundle {
            bytes,
            compact: packet_type == 101,
        }),
        200 => Packet::ProtocolChange {
            protocol: byte()?,
            version: byte()?,
        },
        _ => Packet::Opaque {
            packet_type,
            data: bytes,
        },
    })
}

/// Appends a regular type/sequence header with a caller-supplied payload.
pub fn encode_frame(packet_type: u32, packet_number: u64, payload: &[u8], out: &mut Vec<u8>) {
    out.reserve(HEADER + payload.len());
    out.extend_from_slice(&packet_type.to_be_bytes());
    out.extend_from_slice(&packet_number.to_be_bytes());
    out.extend_from_slice(payload);
}

/// Messages the server sends back to a Wi-Fi tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerPacket {
    Heartbeat,
    Handshake,
    PingPong(u32),
    SensorInfoAck {
        sensor: u8,
        status: SensorStatus,
    },
    FeatureFlags,
    SetConfigFlag {
        sensor: u8,
        config: u16,
        enabled: bool,
    },
    ProtocolChange {
        protocol: u8,
        version: u8,
    },
}

/// Appends a server packet. The legacy handshake and sensor-info ack omit the regular header.
pub fn encode(packet: ServerPacket, out: &mut Vec<u8>) {
    match packet {
        ServerPacket::Heartbeat => encode_frame(0, 0, &[], out),
        ServerPacket::Handshake => out.extend_from_slice(b"\x03Hey OVR =D 5"),
        ServerPacket::PingPong(id) => encode_frame(10, 0, &id.to_be_bytes(), out),
        ServerPacket::SensorInfoAck { sensor, status } => {
            out.extend_from_slice(&[0, 0, 0, 15, sensor, status as u8])
        }
        ServerPacket::FeatureFlags => encode_frame(22, 0, &[SERVER_FEATURE_FLAGS], out),
        ServerPacket::SetConfigFlag {
            sensor,
            config,
            enabled,
        } => {
            let [hi, lo] = config.to_be_bytes();
            encode_frame(25, 0, &[sensor, hi, lo, u8::from(enabled)], out);
        }
        ServerPacket::ProtocolChange { protocol, version } => {
            encode_frame(200, 0, &[protocol, version], out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_endian_header_and_legacy_server_exceptions() {
        let bytes = b"\0\0\0\x0a\x01\x02\x03\x04\x05\x06\x07\x08\x9a\xbc\xde\xf0";
        let mut out = Vec::new();
        encode_frame(
            10,
            0x0102_0304_0506_0708,
            &[0x9a, 0xbc, 0xde, 0xf0],
            &mut out,
        );
        assert_eq!(out, bytes);
        assert_eq!(
            decode(bytes).unwrap(),
            Datagram {
                packet_type: 10,
                packet_number: 0x0102_0304_0506_0708,
                packet: Packet::PingPong(0x9abc_def0)
            }
        );
        assert!(decode(&bytes[..11]).is_err());
        out.clear();
        encode(ServerPacket::Handshake, &mut out);
        encode(
            ServerPacket::SensorInfoAck {
                sensor: 5,
                status: SensorStatus::Ok,
            },
            &mut out,
        );
        encode(ServerPacket::FeatureFlags, &mut out);
        assert_eq!(
            out,
            b"\x03Hey OVR =D 5\0\0\0\x0f\x05\x01\0\0\0\x16\0\0\0\0\0\0\0\0\x03"
        );
    }

    #[test]
    fn handshake_acceleration_and_bundled_telemetry() {
        let raw = b"\0\0\0\x03\0\0\0\0\0\0\0\x02\0\0\0\x12\0\0\0\x03\0\0\0\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x03xyz\x01\x02\x03\x04\x05\x06";
        let Packet::Handshake(h) = decode(raw).unwrap().packet else {
            panic!("not a handshake")
        };
        assert_eq!(
            h,
            Handshake {
                board_type: Some(18),
                imu_type: Some(3),
                mcu_type: Some(4),
                protocol_version: 22,
                firmware: Some("xyz"),
                mac: Some([1, 2, 3, 4, 5, 6])
            }
        );
        let raw = b"\x03\x13\x05\xd8\x06\x14\x05\x41\xcc\0\0\x01\0";
        let Packet::Bundle(bundle) = decode_payload(101, raw).unwrap() else {
            panic!("not a bundle")
        };
        let values = bundle.into_iter().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(
            values,
            [
                Packet::SignalStrength {
                    sensor: 5,
                    dbm: -40
                },
                Packet::Temperature {
                    sensor: 5,
                    celsius: 25.5
                },
                Packet::Heartbeat
            ]
        );
        let raw = b"\0\x11\0\0\0\x04\x3f\x80\0\0\x40\0\0\0\x40\x40\0\0\x03";
        let Packet::Bundle(bundle) = decode_payload(100, raw).unwrap() else {
            panic!("not a bundle")
        };
        let Packet::Motion(m) = bundle.into_iter().next().unwrap().unwrap() else {
            panic!("not motion")
        };
        assert_eq!(m.sensor, 3);
        assert_eq!(m.corrected_acceleration(21), Some([2.0, -1.0, 3.0]));
        assert_eq!(m.corrected_acceleration(22), Some([-1.0, -2.0, 3.0]));
        assert_eq!(m.corrected_acceleration(23), Some([1.0, 2.0, 3.0]));
    }

    #[test]
    fn compact_motion_and_optional_battery_voltage() {
        let raw = b"\x03\0\0\0\0\0\0\x7f\xff\0\x80\xff\x80\0\x40";
        let Packet::Motion(m) = decode_payload(23, raw).unwrap() else {
            panic!("not motion")
        };
        assert_eq!(m.rotation_xyzw, Some([0.0, 0.0, 0.0, 1.0]));
        assert_eq!(m.acceleration, Some([1.0, -1.0, 0.5]));
        assert_eq!(
            decode_payload(12, b"\x3f\x00\0\0").unwrap(),
            Packet::Battery {
                volts: None,
                level: 0.5
            }
        );
        assert_eq!(
            decode_payload(12, b"\x40\x80\0\0\x3f\x00\0\0").unwrap(),
            Packet::Battery {
                volts: Some(4.0),
                level: 0.5
            }
        );
        assert_eq!(
            decode_payload(18, b"\x01\x3f\x80\0\0").unwrap(),
            Packet::MagnetometerAccuracy {
                sensor: 1,
                accuracy: 1.0
            }
        );
    }
}
