//! USB serial device classification and the SlimeVR provisioning console protocol.

use std::borrow::Cow;
use std::fmt;

/// Serial hardware capabilities used when opening a provisioning console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerialDeviceKind {
    /// ESP programmer or USB-to-UART bridge.
    EspBridge,
    /// SlimeNRF USB receiver dongle or Gestures `4E76:D2xx` receiver.
    SlimeNrfReceiver,
    /// SlimeNRF USB tracker (`1209:7692`).
    SlimeNrfTracker,
    /// Generic native nRF USB CDC device (`1915:*`, `239A:*`) whose firmware capabilities are unverified.
    NativeUsbNrf,
    /// Unknown device; do not touch its reset lines.
    Other,
}

impl SerialDeviceKind {
    /// Prefilters devices for USB interface discovery. A receiver candidate may be a
    /// direct tracker or UF2 bootloader; use [`Self::from_usb_product`] before opening.
    #[must_use]
    pub const fn from_usb_ids(vid: u16, pid: u16) -> Self {
        match (vid, pid) {
            (0x1a86, 0x7522 | 0x7523 | 0x5523 | 0x55d3 | 0x55d4)
            | (0x10c4, 0xea60)
            | (0x0403, 0x6001)
            | (0x303a, _) => Self::EspBridge,
            (0x1209, 0x7690..=0x7693) | (0x4e76, 0xd200..=0xd2ff) => Self::SlimeNrfReceiver,
            (0x1915 | 0x239a, _) => Self::NativeUsbNrf,
            _ => Self::Other,
        }
    }

    /// Classifies a provisioning console without assuming that a HID interface exists.
    #[must_use]
    pub fn from_usb_product(vid: u16, pid: u16, product: Option<&str>) -> Self {
        if !matches!((vid, pid), (0x1209, 0x7690..=0x7693)) {
            return Self::from_usb_ids(vid, pid);
        }
        if is_bootloader(product) {
            return Self::Other;
        }
        #[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
        let receiver = crate::hid::is_slimenrf_hid_receiver(vid, pid, product)
            && (!matches!(pid, 0x7691 | 0x7693)
                || crate::hid::is_slimenrf_receiver_product(product));
        #[cfg(not(any(feature = "hid-legacy", feature = "hid-v3")))]
        let receiver = pid == 0x7690
            || product.is_some_and(|name| {
                contains_ascii_case(name, "receiver")
                    || (contains_ascii_case(name, "dongle")
                        && !contains_ascii_case(name, "tracker"))
            });
        if receiver {
            Self::SlimeNrfReceiver
        } else if pid == 0x7692 {
            Self::SlimeNrfTracker
        } else {
            Self::Other
        }
    }

    /// Requires a matching live receiver serial or the native raw data CDC interface.
    #[must_use]
    pub fn matches_receiver(vid: u16, pid: u16, product: Option<&str>) -> bool {
        match Self::from_usb_product(vid, pid, product) {
            Self::SlimeNrfReceiver => true,
            Self::Other | Self::SlimeNrfTracker => {
                matches!((vid, pid), (0x1209, 0x7691..=0x7693))
                    && !is_bootloader(product)
                    && !product.is_some_and(|name| contains_ascii_case(name, "tracker"))
            }
            _ => false,
        }
    }

    /// Returns whether to clear DTR and RTS when opening the serial port.
    #[must_use]
    pub const fn should_clear_dtr_rts_on_open(&self) -> bool {
        matches!(self, Self::EspBridge)
    }

    /// Returns whether the device is a native USB nRF CDC console that expects DTR asserted.
    #[must_use]
    pub const fn is_native_usb_nrf(&self) -> bool {
        matches!(
            self,
            Self::SlimeNrfReceiver | Self::SlimeNrfTracker | Self::NativeUsbNrf
        )
    }
}

/// A line command accepted by the tracker provisioning console.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SerialCommand<'a> {
    /// Writes Wi-Fi credentials via `SET BWIFI` (UTF-8 base64, `""` when password is empty).
    SetWifi {
        /// Network name.
        ssid: &'a str,
        /// Network password.
        password: &'a str,
    },
    /// Requests device information, including the MAC address.
    GetInfo,
    /// Restarts the tracker.
    Reboot,
    /// Restores factory settings.
    FactoryReset,
    /// Requests the tracker's test output.
    GetTest,
}

impl fmt::Debug for SerialCommand<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SetWifi { .. } => "SetWifi { .. }",
            Self::GetInfo => "GetInfo",
            Self::Reboot => "Reboot",
            Self::FactoryReset => "FactoryReset",
            Self::GetTest => "GetTest",
        })
    }
}

/// Credentials contain a byte that cannot be sent in a console command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWifiCredentials;

impl fmt::Display for InvalidWifiCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Wi-Fi credentials contain a line break or NUL")
    }
}

impl std::error::Error for InvalidWifiCredentials {}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const fn encoded_wifi_arg_len(value: &str) -> usize {
    if value.is_empty() {
        2
    } else {
        value.len().div_ceil(3) * 4
    }
}

fn push_wifi_arg(out: &mut String, value: &str) {
    if value.is_empty() {
        out.push_str("\"\"");
        return;
    }
    for chunk in value.as_bytes().chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        out.push(char::from(BASE64[usize::from(a >> 2)]));
        out.push(char::from(
            BASE64[usize::from(((a & 0b11) << 4) | (b >> 4))],
        ));
        out.push(if chunk.len() > 1 {
            char::from(BASE64[usize::from(((b & 0b1111) << 2) | (c >> 6))])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(BASE64[usize::from(c & 0b11_1111)])
        } else {
            '='
        });
    }
}

impl SerialCommand<'_> {
    /// Encodes the command with a single trailing newline.
    ///
    /// Wi-Fi credentials are emitted as `SET BWIFI <ssid-b64> <password-b64>`
    /// using UTF-8 standard base64, with `""` for an empty argument.
    ///
    /// # Errors
    ///
    /// Returns an error if a credential includes CR, LF, or NUL.
    pub fn encode(self) -> Result<Cow<'static, str>, InvalidWifiCredentials> {
        Ok(Cow::Borrowed(match self {
            Self::SetWifi { ssid, password } => {
                if ssid
                    .bytes()
                    .chain(password.bytes())
                    .any(|byte| matches!(byte, b'\r' | b'\n' | 0))
                {
                    return Err(InvalidWifiCredentials);
                }
                let mut line = String::with_capacity(
                    12 + encoded_wifi_arg_len(ssid) + encoded_wifi_arg_len(password),
                );
                line.push_str("SET BWIFI ");
                push_wifi_arg(&mut line, ssid);
                line.push(' ');
                push_wifi_arg(&mut line, password);
                line.push('\n');
                return Ok(Cow::Owned(line));
            }
            Self::GetInfo => "GET INFO\n",
            Self::Reboot => "REBOOT\n",
            Self::FactoryReset => "FRST\n",
            Self::GetTest => "GET TEST\n",
        }))
    }
}

/// A recognized status or device-info field from one console line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerialResponse<'a> {
    /// The tracker stored the submitted credentials.
    WifiCredentialsSet,
    /// The tracker has joined Wi-Fi and is looking for the server.
    WifiConnected,
    /// The tracker is trying credentials.
    WifiConnecting,
    /// The tracker could not connect.
    WifiFailed,
    /// The tracker's Wi-Fi MAC address.
    Mac([u8; 6]),
    /// The firmware version reported by the tracker.
    Firmware(&'a str),
}

impl<'a> SerialResponse<'a> {
    /// Recognizes both status tags and provisioning messages emitted by tracker firmware.
    #[must_use]
    pub fn parse(line: &'a str) -> Option<Self> {
        let line = line.trim();
        if tagged_value(line, "WIFI_CONNECTED").is_some()
            || contains_ascii_case(line, "looking for the server")
            || contains_ascii_case(line, "searching for the server")
        {
            Some(Self::WifiConnected)
        } else if tagged_value(line, "WIFI_FAILED").is_some()
            || contains_ascii_case(line, "can't connect from any credentials")
        {
            Some(Self::WifiFailed)
        } else if tagged_value(line, "WIFI_CONNECTING").is_some() {
            Some(Self::WifiConnecting)
        } else if contains_ascii_case(line, "new wifi credentials set") {
            Some(Self::WifiCredentialsSet)
        } else if let Some(mac) = tagged_value(line, "MAC") {
            parse_mac(mac).map(Self::Mac)
        } else {
            tagged_value(line, "FIRMWARE VERSION")
                .or_else(|| tagged_value(line, "FIRMWARE"))
                .filter(|version| !version.is_empty())
                .map(Self::Firmware)
        }
    }
}

fn is_bootloader(product: Option<&str>) -> bool {
    product.is_some_and(|name| {
        contains_ascii_case(name, "uf2") || contains_ascii_case(name, "bootloader")
    })
}

fn contains_ascii_case(line: &str, needle: &str) -> bool {
    line.as_bytes()
        .windows(needle.len())
        .any(|text| text.eq_ignore_ascii_case(needle.as_bytes()))
}

fn tagged_value<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    let bytes = line.as_bytes();
    bytes
        .windows(tag.len())
        .enumerate()
        .find_map(|(offset, text)| {
            if !text.eq_ignore_ascii_case(tag.as_bytes())
                || (offset != 0 && !matches!(bytes[offset - 1], b' ' | b'\t' | b']'))
            {
                return None;
            }
            let suffix = &line[offset + tag.len()..];
            if !suffix.is_empty() && !suffix.starts_with([' ', '\t', ':', '=']) {
                return None;
            }
            let suffix = suffix.trim_start();
            Some(
                suffix
                    .strip_prefix([':', '='])
                    .unwrap_or(suffix)
                    .trim_start(),
            )
        })
}

fn parse_mac(value: &str) -> Option<[u8; 6]> {
    let mut octets = value.split_ascii_whitespace().next()?.split([':', '-']);
    let mut mac = [0; 6];
    for byte in &mut mac {
        let octet = octets.next()?;
        if octet.len() != 2 || !octet.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        *byte = u8::from_str_radix(octet, 16).ok()?;
    }
    octets.next().is_none().then_some(mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_reset_lines_only_for_esp_bridges() {
        for (kind, ids) in [
            (
                SerialDeviceKind::EspBridge,
                &[
                    (0x1a86, 0x7522),
                    (0x1a86, 0x7523),
                    (0x1a86, 0x5523),
                    (0x1a86, 0x55d3),
                    (0x1a86, 0x55d4),
                    (0x10c4, 0xea60),
                    (0x0403, 0x6001),
                    (0x303a, 0x1001),
                    (0x303a, 0xffff),
                ][..],
            ),
            (
                SerialDeviceKind::SlimeNrfReceiver,
                &[(0x1209, 0x7690), (0x4e76, 0xd200), (0x4e76, 0xd2ff)][..],
            ),
            (SerialDeviceKind::SlimeNrfTracker, &[(0x1209, 0x7692)][..]),
            (
                SerialDeviceKind::NativeUsbNrf,
                &[(0x1915, 0x521f), (0x239a, 0x8029)][..],
            ),
            (
                SerialDeviceKind::Other,
                &[(0x1209, 0x7691), (0x1209, 0x7693), (0x1a86, 0xffff), (0, 0)][..],
            ),
        ] {
            for &(vid, pid) in ids {
                let actual = SerialDeviceKind::from_usb_product(vid, pid, None);
                assert_eq!(actual, kind, "{vid:04x}:{pid:04x}");
                assert_eq!(
                    actual.should_clear_dtr_rts_on_open(),
                    kind == SerialDeviceKind::EspBridge
                );
            }
        }
    }

    #[test]
    fn encodes_credentials_as_base64_and_terminates_every_command() {
        let wifi = SerialCommand::SetWifi {
            ssid: r#"München "lab""#,
            password: r"key\test",
        };
        assert_eq!(
            wifi.encode().unwrap(),
            "SET BWIFI TcO8bmNoZW4gImxhYiI= a2V5XHRlc3Q=\n"
        );
        assert!(!format!("{wifi:?}").contains("key"));

        for (ssid, password, expected) in [
            (
                "ExampleSSID+Plus",
                "ExamplePass@123",
                "SET BWIFI RXhhbXBsZVNTSUQrUGx1cw== RXhhbXBsZVBhc3NAMTIz\n",
            ),
            ("OpenNet", "", "SET BWIFI T3Blbk5ldA== \"\"\n"),
            (
                "KT_GiGA_2G+한글",
                "a",
                "SET BWIFI S1RfR2lHQV8yRyvtlZzquIA= YQ==\n",
            ),
            ("a", "ab", "SET BWIFI YQ== YWI=\n"),
            ("abc", "", "SET BWIFI YWJj \"\"\n"),
            ("", "abc", "SET BWIFI \"\" YWJj\n"),
        ] {
            assert_eq!(
                SerialCommand::SetWifi { ssid, password }.encode().unwrap(),
                expected,
                "{ssid:?}"
            );
        }

        for (command, bytes) in [
            (SerialCommand::GetInfo, "GET INFO\n"),
            (SerialCommand::Reboot, "REBOOT\n"),
            (SerialCommand::FactoryReset, "FRST\n"),
            (SerialCommand::GetTest, "GET TEST\n"),
        ] {
            assert_eq!(command.encode().unwrap(), bytes);
        }
        for (ssid, password) in [("bad\nFRST", ""), ("ok", "bad\r"), ("ok", "bad\0")] {
            assert_eq!(
                SerialCommand::SetWifi { ssid, password }.encode(),
                Err(InvalidWifiCredentials)
            );
        }
    }

    #[test]
    fn parses_status_tags_and_firmware_console_lines() {
        use SerialResponse::*;
        for (line, reply) in [
            ("WIFI_CONNECTING\r\n", WifiConnecting),
            ("WIFI_FAILED: no network", WifiFailed),
            ("[INFO] WIFI_CONNECTED", WifiConnected),
            ("Searching for the server", WifiConnected),
            ("can't connect from any credentials", WifiFailed),
            ("New WiFi credentials set", WifiCredentialsSet),
            (
                "CMD SET BWIFI OK: New wifi credentials set, reconnecting",
                WifiCredentialsSet,
            ),
            (
                "[INFO] mac: aa:BB:cc:DD:ee:Ff\r\n",
                Mac([0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]),
            ),
            ("Firmware version: 0.6.1", Firmware("0.6.1")),
            ("FIRMWARE=1.2.3", Firmware("1.2.3")),
        ] {
            assert_eq!(SerialResponse::parse(line), Some(reply), "{line:?}");
        }
        for line in [
            "WIFI_CONNECTEDNESS",
            "CONFIG_MAC: aa:bb:cc:dd:ee:ff",
            "MAC: 00:11:22:33:+4:55",
            "MAC: 00:11:22",
            "hello",
        ] {
            assert_eq!(SerialResponse::parse(line), None, "{line:?}");
        }
    }
}
