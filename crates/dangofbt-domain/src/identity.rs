//! Persistent hardware identifiers and ephemeral transport handles.

use std::fmt;
use std::net::Ipv6Addr;
use std::num::NonZeroU64;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImuModelKind {
    Wifi,
    Generic,
    Hid,
}

/// Durable tracker key persisted in `devices.json` (`udp:<mac_or_host>:<sensor>`,
/// `hid:<addr>`, `driver:<id>`, or `ext:<scheme>:<id>`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode)]
pub enum HardwareTrackerId {
    Udp {
        device_mac_or_host: Box<str>,
        sensor_index: u8,
    },
    HidRadio {
        /// Six address bytes in display order (most significant first).
        wireless_addr: [u8; 6],
    },
    HidRadioV3 {
        /// Eight-byte HID v3 persistent hardware ID (`hid:<16 uppercase hex digits>`).
        hardware_id: [u8; 8],
    },
    Driver {
        hardware_id: Box<str>,
    },
    /// Physical wearable hardware tracker owned by an external transport (`ext:<scheme>:<id>`).
    External {
        scheme: Box<str>,
        id: Box<str>,
    },
}

impl HardwareTrackerId {
    /// Constructs a validated external physical wearable tracker ID (`ext:<scheme>:<id>`).
    ///
    /// # Errors
    /// Returns [`ParseHardwareTrackerIdError::InvalidExternalId`] when `scheme` is not an
    /// unreserved lowercase `[a-z][a-z0-9_-]*` identifier, or when `id` is empty, has
    /// leading/trailing whitespace, or contains control characters.
    pub fn external(
        scheme: impl Into<Box<str>>,
        id: impl Into<Box<str>>,
    ) -> Result<Self, ParseHardwareTrackerIdError> {
        let scheme = scheme.into();
        let id = id.into();
        if !is_valid_external_scheme(&scheme) || !is_valid_external_id(&id) {
            return Err(ParseHardwareTrackerIdError::InvalidExternalId);
        }
        Ok(Self::External { scheme, id })
    }
}

impl fmt::Display for HardwareTrackerId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `tracker/hardware-id.kt` prefixes the underlying transport's hardware ID.
        match self {
            Self::Udp {
                device_mac_or_host,
                sensor_index,
            } => write!(formatter, "udp:{device_mac_or_host}:{sensor_index}"),
            Self::HidRadio { wireless_addr } => {
                // `hid/packets-legacy.kt` uses `%012X` for its decoded 48-bit address.
                let [a, b, c, d, e, f] = *wireless_addr;
                write!(formatter, "hid:{a:02X}{b:02X}{c:02X}{d:02X}{e:02X}{f:02X}")
            }
            Self::HidRadioV3 { hardware_id } => {
                let [a, b, c, d, e, f, g, h] = *hardware_id;
                write!(
                    formatter,
                    "hid:{a:02X}{b:02X}{c:02X}{d:02X}{e:02X}{f:02X}{g:02X}{h:02X}"
                )
            }
            Self::Driver { hardware_id } => write!(formatter, "driver:{hardware_id}"),
            Self::External { scheme, id } => write!(formatter, "ext:{scheme}:{id}"),
        }
    }
}

/// A malformed persistent tracker identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseHardwareTrackerIdError {
    UnknownTransport,
    InvalidUdpDevice,
    InvalidSensorIndex,
    InvalidHidAddress,
    InvalidDriverId,
    InvalidExternalId,
}

impl fmt::Display for ParseHardwareTrackerIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownTransport => "unknown tracker ID transport",
            Self::InvalidUdpDevice => "invalid UDP tracker MAC address or host",
            Self::InvalidSensorIndex => "invalid UDP tracker sensor index",
            Self::InvalidHidAddress => "invalid six-byte HID tracker address",
            Self::InvalidDriverId => "empty or malformed driver tracker ID",
            Self::InvalidExternalId => "malformed external tracker scheme or ID",
        })
    }
}

impl std::error::Error for ParseHardwareTrackerIdError {}

impl FromStr for HardwareTrackerId {
    type Err = ParseHardwareTrackerIdError;

    /// Parses a persisted ID. HID accepts both twelve hex digits and six colon-separated octets.
    ///
    /// # Errors
    /// Returns an error for an unknown transport or malformed transport-specific payload.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        use ParseHardwareTrackerIdError as Error;

        let (transport, data) = text.split_once(':').ok_or(Error::UnknownTransport)?;
        match transport {
            "udp" => {
                let (device, sensor) = data.rsplit_once(':').ok_or(Error::InvalidSensorIndex)?;
                if !is_udp_device(device) {
                    return Err(Error::InvalidUdpDevice);
                }
                if !sensor.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(Error::InvalidSensorIndex);
                }
                let sensor_index = sensor.parse().map_err(|_| Error::InvalidSensorIndex)?;
                Ok(Self::Udp {
                    device_mac_or_host: device.into(),
                    sensor_index,
                })
            }
            "hid" => {
                if let Some(wireless_addr) = parse_hex_address(data.as_bytes()) {
                    Ok(Self::HidRadio { wireless_addr })
                } else if let Some(hardware_id) = parse_hex_address_8(data.as_bytes()) {
                    Ok(Self::HidRadioV3 { hardware_id })
                } else {
                    Err(Error::InvalidHidAddress)
                }
            }
            "driver" => {
                if data.is_empty() || data.trim() != data || data.chars().any(char::is_control) {
                    return Err(Error::InvalidDriverId);
                }
                Ok(Self::Driver {
                    hardware_id: data.into(),
                })
            }
            "ext" => {
                let (scheme, id) = data.split_once(':').ok_or(Error::InvalidExternalId)?;
                Self::external(scheme, id)
            }
            _ => Err(Error::UnknownTransport),
        }
    }
}

fn is_valid_external_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    if !bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-')) {
        return false;
    }
    !matches!(scheme, "udp" | "hid" | "driver" | "ext" | "vmc" | "vrcosc")
}

fn is_valid_external_id(id: &str) -> bool {
    !id.is_empty() && id.trim() == id && !id.chars().any(char::is_control)
}

fn is_udp_device(device: &str) -> bool {
    if device.contains(':') {
        if device.len() == 17 && parse_hex_address(device.as_bytes()).is_some() {
            return true;
        }
        let host = match device.strip_prefix('[') {
            Some(bracketed) => match bracketed.strip_suffix(']') {
                Some(host) => host,
                None => return false,
            },
            None => device,
        };
        let host = match host.split_once('%') {
            Some((ip, zone)) if !zone.is_empty() && zone.bytes().all(is_host_byte) => ip,
            Some(_) => return false,
            None => host,
        };
        return host.parse::<Ipv6Addr>().is_ok();
    }
    // Host names are opaque to the tracker key: don't resolve them or rewrite their case.
    !device.is_empty()
        && device.bytes().any(|b| b.is_ascii_alphanumeric())
        && device.bytes().all(is_host_byte)
}

fn is_host_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')
}

fn parse_hex_address(bytes: &[u8]) -> Option<[u8; 6]> {
    let stride = match bytes.len() {
        12 => 2,
        17 => 3,
        _ => return None,
    };
    let mut result = [0; 6];
    for (i, pair) in bytes.chunks(stride).enumerate() {
        if pair.len() == 3 && pair[2] != b':' {
            return None;
        }
        let high = hex_nibble(pair[0])?;
        let low = hex_nibble(pair[1])?;
        result[i] = high << 4 | low;
    }
    Some(result)
}

fn parse_hex_address_8(bytes: &[u8]) -> Option<[u8; 8]> {
    let stride = match bytes.len() {
        16 => 2,
        23 => 3,
        _ => return None,
    };
    let mut result = [0; 8];
    for (i, pair) in bytes.chunks(stride).enumerate() {
        if pair.len() == 3 && pair[2] != b':' {
            return None;
        }
        let high = hex_nibble(pair[0])?;
        let low = hex_nibble(pair[1])?;
        result[i] = high << 4 | low;
    }
    Some(result)
}
fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Durable USB HID receiver key (`devices.json` dongle serial or fallback path key).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode)]
pub struct DongleId(pub Box<str>);

/// Generational runtime handle for a tracker in the live registry.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct TrackerKey {
    pub slot: u32,
    pub generation: NonZeroU64,
}

/// Generational runtime handle for an open transport connection.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct SessionId(pub NonZeroU64);

/// Ephemeral sensor/slot index within one [`SessionId`] (never persisted as hardware identity).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct ChannelIndex(pub u16);

/// Scoped channel within an active transport session.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct LiveChannel {
    pub session: SessionId,
    pub channel: ChannelIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum TrackerIdentity {
    Persistent(HardwareTrackerId),
    Ephemeral {
        origin: EphemeralOrigin,
        name: Box<str>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum EphemeralOrigin {
    VrChatOsc,
    Vmc,
    SessionOnlyHardware,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_round_trip_in_upstream_format() {
        // IDs from DevicesConfigMigrationTest.kt plus host and u8 boundary cases.
        for text in [
            "udp:AA:BB:CC:DD:EE:01:0",
            "udp:192.168.1.20:1",
            "udp:tracker-1.local:255",
            "udp:2001:db8::1:2",
            "udp:[fe80::1%wlan0]:3",
            "hid:A1B2C3D4E5F6",
            "hid:000000000001",
            "driver:LHR-1A2B3C4D",
            "driver:/devices/vendor:controller 1",
        ] {
            let id: HardwareTrackerId = text.parse().unwrap();
            assert_eq!(id.to_string(), text);
        }
        assert_eq!(
            "udp:AA:BB:CC:DD:EE:01:0".parse(),
            Ok(HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
                sensor_index: 0,
            })
        );
    }

    #[test]
    fn hid_and_sensor_normalize_text_without_losing_identity() {
        for text in ["hid:00:a1:02:c3:04:e5", "hid:00a102c304e5"] {
            let id: HardwareTrackerId = text.parse().unwrap();
            assert_eq!(
                id,
                HardwareTrackerId::HidRadio {
                    wireless_addr: [0x00, 0xa1, 0x02, 0xc3, 0x04, 0xe5],
                }
            );
            assert_eq!(id.to_string(), "hid:00A102C304E5");
            assert_eq!(id.to_string().parse(), Ok(id));
        }
        for text in ["hid:00:00:a1:b2:c3:d4:e5:f6", "hid:0000a1b2c3d4e5f6"] {
            let id: HardwareTrackerId = text.parse().unwrap();
            assert_eq!(
                id,
                HardwareTrackerId::HidRadioV3 {
                    hardware_id: [0x00, 0x00, 0xa1, 0xb2, 0xc3, 0xd4, 0xe5, 0xf6],
                }
            );
            assert_eq!(id.to_string(), "hid:0000A1B2C3D4E5F6");
            assert_eq!(id.to_string().parse(), Ok(id));
        }
        assert_eq!(
            "udp:localhost:0007"
                .parse::<HardwareTrackerId>()
                .unwrap()
                .to_string(),
            "udp:localhost:7"
        );
    }

    #[test]
    fn malformed_ids_are_rejected() {
        for text in [
            "",
            "udp",
            "serial:1",
            "HID:A1B2C3D4E5F6",
            "udp:host",
            "udp::1",
            "udp:host:",
            "udp:host:+1",
            "udp:host:-1",
            "udp:host:256",
            "udp: host:0",
            "udp:host/path:0",
            "udp:aa:bb:cc:dd:ee:gg:0",
            "udp:[fe80::1:0",
            "hid:",
            "hid:0",
            "hid:01:23:45:67:89",
            "hid:01:23:45:67:89:ab:",
            "hid:01-23-45-67-89-ab",
            "hid:0123456789gX",
            "hid:0123456789é",
            "driver:",
            "driver: x",
            "driver:x\n",
            "driver:x\0y",
        ] {
            assert!(text.parse::<HardwareTrackerId>().is_err(), "{text:?}");
        }
    }

    #[test]
    fn external_ids_validate_and_round_trip() {
        let text = "ext:ble:AA:BB:CC:DD:EE:FF";
        let parsed: HardwareTrackerId = text.parse().unwrap();
        let constructed = HardwareTrackerId::external("ble", "AA:BB:CC:DD:EE:FF").unwrap();
        assert_eq!(parsed, constructed);
        assert_eq!(parsed.to_string(), text);

        let complex = HardwareTrackerId::external("ble-v2_0", "dev 1:sub:2").unwrap();
        assert_eq!(complex.to_string(), "ext:ble-v2_0:dev 1:sub:2");
        assert_eq!(complex.to_string().parse(), Ok(complex));

        for reserved in ["udp", "hid", "driver", "ext", "vmc", "vrcosc"] {
            assert_eq!(
                HardwareTrackerId::external(reserved, "123"),
                Err(ParseHardwareTrackerIdError::InvalidExternalId),
                "reserved scheme {reserved:?}"
            );
            assert_eq!(
                format!("ext:{reserved}:123").parse::<HardwareTrackerId>(),
                Err(ParseHardwareTrackerIdError::InvalidExternalId)
            );
        }

        for (scheme, id) in [
            ("", "abc"),
            ("BLE", "abc"),
            ("bleA", "abc"),
            ("1ble", "abc"),
            ("-ble", "abc"),
            ("_ble", "abc"),
            ("ble:sub", "abc"),
            ("ble", ""),
            ("ble", " abc"),
            ("ble", "abc "),
            ("ble", "a\nb"),
            ("ble", "a\0b"),
            ("ble", "a\tb"),
        ] {
            assert_eq!(
                HardwareTrackerId::external(scheme, id),
                Err(ParseHardwareTrackerIdError::InvalidExternalId),
                "({scheme:?}, {id:?})"
            );
        }

        for malformed in [
            "ext:",
            "ext:ble",
            "ext:ble:",
            "ext::abc",
            "ext:BLE:abc",
            "ext:ble: abc",
            "ext:ble:a\nb",
            "ext:ble:a\0b",
        ] {
            assert_eq!(
                malformed.parse::<HardwareTrackerId>(),
                Err(ParseHardwareTrackerIdError::InvalidExternalId),
                "{malformed:?}"
            );
        }
    }
}
