//! USB console discovery, line streaming, and device-specific provisioning commands.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_protocol::serial_ota::{SerialCommand, SerialDeviceKind};
use serialport::{SerialPort, SerialPortType};

const IO_TIMEOUT: Duration = Duration::from_millis(100);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(1);
const RECONNECT_WINDOW: Duration = Duration::from_secs(12);
const MAX_LINES: usize = 500;
// A device that emits binary data or never terminates a line must not grow the reader buffer.
const MAX_LINE_BYTES: usize = 4096;
/// Upstream keepalive grace period before an unrenewed remote serial lease is reclaimed.
pub const REMOTE_LEASE_DURATION: Duration = Duration::from_secs(15);

/// A system port and the console actions supported by its USB identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialPortInfo {
    pub id: String,
    pub label: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub kind: SerialDeviceKind,
    pub commands: Vec<&'static str>,
}

impl SerialPortInfo {
    fn same_device(&self, other: &Self) -> bool {
        self.id == other.id && self.vid == other.vid && self.pid == other.pid
    }
}

/// Wi-Fi authentication mode reported in a tracker `[WSCAN]` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WifiAuthMode {
    Open,
    Wep,
    WpaPsk,
    Wpa2Psk,
    WpaWpa2Psk,
    Wpa2Enterprise,
    Wpa3Psk,
    Wpa2Wpa3Psk,
    WapiPsk,
    Wpa3Ent192,
    Unknown,
}

impl WifiAuthMode {
    /// Parses the upstream firmware auth-mode token.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw {
            "OPEN" => Self::Open,
            "WEP" => Self::Wep,
            "WPA_PSK" => Self::WpaPsk,
            "WPA2_PSK" => Self::Wpa2Psk,
            "WPA_WPA2_PSK" => Self::WpaWpa2Psk,
            "WPA2_ENTERPRISE" => Self::Wpa2Enterprise,
            "WPA3_PSK" => Self::Wpa3Psk,
            "WPA2_WPA3_PSK" => Self::Wpa2Wpa3Psk,
            "WAPI_PSK" => Self::WapiPsk,
            "WPA3_ENT_192" => Self::Wpa3Ent192,
            _ => Self::Unknown,
        }
    }

    /// Returns the wire-format auth-mode name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::Wep => "WEP",
            Self::WpaPsk => "WPA_PSK",
            Self::Wpa2Psk => "WPA2_PSK",
            Self::WpaWpa2Psk => "WPA_WPA2_PSK",
            Self::Wpa2Enterprise => "WPA2_ENTERPRISE",
            Self::Wpa3Psk => "WPA3_PSK",
            Self::Wpa2Wpa3Psk => "WPA2_WPA3_PSK",
            Self::WapiPsk => "WAPI_PSK",
            Self::Wpa3Ent192 => "WPA3_ENT_192",
            Self::Unknown => "UNKNOWN",
        }
    }
}

/// One deduplicated 2.4 GHz network discovered by a tracker's `GET WIFISCAN`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiScanNetwork {
    pub ssid: String,
    pub rssi: i8,
    pub auth_mode: WifiAuthMode,
}

/// Structured state of the current or most recent `[WSCAN]` stream on the active console.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WifiScanStatus {
    #[default]
    Idle,
    Scanning,
    Results,
    Failed,
}

impl WifiScanStatus {
    /// Returns the wire-format status name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Scanning => "scanning",
            Self::Results => "results",
            Self::Failed => "failed",
        }
    }
}

/// Snapshot of structured `[WSCAN]` results for the active serial console.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WifiScanSnapshot {
    pub status: WifiScanStatus,
    pub networks: Vec<WifiScanNetwork>,
}

/// Current device list, requested and actual port, and the entire retained console tail.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SerialConsoleSnapshot {
    pub ports: Vec<SerialPortInfo>,
    /// `None` means automatic selection, even when a device is open.
    pub selection: Option<String>,
    pub opened_port: Option<SerialPortInfo>,
    pub reconnecting: bool,
    pub lines: Vec<(u64, String)>,
    pub line_timestamps_ms: Vec<u64>,
    pub wifi_scan: WifiScanSnapshot,
}

fn commands(kind: SerialDeviceKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        SerialDeviceKind::EspBridge => &[
            ("get-info", "GET INFO\n"),
            ("reboot", "REBOOT\n"),
            ("wifi-scan", "GET WIFISCAN\n"),
            ("factory-reset", "FRST\n"),
        ],
        SerialDeviceKind::SlimeNrfReceiver => &[
            ("get-info", "info\n"),
            ("reboot", "reboot\n"),
            ("pair", "pair\n"),
            ("exit", "exit\n"),
            ("dfu", "dfu\n"),
            ("meow", "meow\n"),
            ("clear-pairing", "clear\n"),
        ],
        SerialDeviceKind::SlimeNrfTracker => &[
            ("get-info", "info\n"),
            ("reboot", "reboot\n"),
            ("calibrate", "calibrate\n"),
            ("6-side", "6-side\n"),
            ("pair", "pair\n"),
            ("dfu", "dfu\n"),
            ("meow", "meow\n"),
            ("clear-pairing", "clear\n"),
        ],
        SerialDeviceKind::NativeUsbNrf | SerialDeviceKind::Other => {
            &[("get-info", "info\n"), ("reboot", "reboot\n")]
        }
    }
}

fn encode_command(kind: SerialDeviceKind, command: &str) -> Result<&'static str, String> {
    commands(kind)
        .iter()
        .find_map(|&(name, wire)| (name == command).then_some(wire))
        .ok_or_else(|| format!("unsupported serial command: {command}"))
}

fn product_name<'a>(product: &'a str, id: &str) -> Option<&'a str> {
    let product = product.trim();
    let name = product
        .strip_suffix(')')
        .and_then(|s| s.strip_suffix(id))
        .and_then(|s| s.strip_suffix('('))
        .map(str::trim_end)
        .unwrap_or(product);
    if name.is_empty()
        || name == id
        || name == "USB 串行设备"
        || name.eq_ignore_ascii_case("USB Serial Device")
        || name.eq_ignore_ascii_case("USB Serial Port")
    {
        return None;
    }
    Some(name)
}

fn describe_port(id: String, usb: Option<(u16, u16, Option<&str>)>) -> SerialPortInfo {
    let (vid, pid, kind, label) = if let Some((vid, pid, product)) = usb {
        let kind = SerialDeviceKind::from_usb_ids(vid, pid);
        let name = product
            .and_then(|value| product_name(value, &id))
            .unwrap_or(match kind {
                SerialDeviceKind::SlimeNrfReceiver => "SlimeNRF Receiver",
                SerialDeviceKind::SlimeNrfTracker => "SlimeNRF Tracker",
                SerialDeviceKind::NativeUsbNrf => "Native nRF USB",
                SerialDeviceKind::EspBridge => "ESP serial bridge",
                SerialDeviceKind::Other => "",
            });
        let label = if name.is_empty() {
            format!("{id} (VID:{vid:04X} PID:{pid:04X})")
        } else if id.starts_with('/') {
            format!("{name} — {id} (VID:{vid:04X} PID:{pid:04X})")
        } else {
            format!("{id} — {name} (VID:{vid:04X} PID:{pid:04X})")
        };
        (Some(vid), Some(pid), kind, label)
    } else {
        (None, None, SerialDeviceKind::Other, id.clone())
    };
    SerialPortInfo {
        id,
        label,
        vid,
        pid,
        kind,
        commands: commands(kind).iter().map(|&(name, _)| name).collect(),
    }
}

fn scan_ports() -> serialport::Result<Vec<SerialPortInfo>> {
    let mut ports = serialport::available_ports()?;
    // serialport already reads the USB product from sysfs on Linux and IOKit on macOS.
    #[cfg(windows)]
    crate::windows_serial::resolve_usb_products(&mut ports);
    ports.sort_unstable_by(|a, b| a.port_name.cmp(&b.port_name));
    Ok(ports
        .into_iter()
        .map(|port| match port.port_type {
            SerialPortType::UsbPort(usb) => describe_port(
                port.port_name,
                Some((usb.vid, usb.pid, usb.product.as_deref())),
            ),
            _ => describe_port(port.port_name, None),
        })
        .collect())
}

/// Lists serial ports without opening them. Returns an empty list if discovery is unavailable.
pub fn enumerate_serial_ports() -> Vec<SerialPortInfo> {
    scan_ports().unwrap_or_default()
}

#[derive(Debug, PartialEq, Eq)]
enum OpenLines {
    ClearDtrRts,
    AssertDtr,
    Preserve,
}

fn open_lines(kind: SerialDeviceKind, baud: u32) -> Result<OpenLines, &'static str> {
    if baud == 0 {
        return Err("serial baud rate must be nonzero");
    }
    if kind.should_clear_dtr_rts_on_open() {
        Ok(OpenLines::ClearDtrRts)
    } else if baud == 1200 {
        Err("refusing 1200-baud DFU touch on a native or unidentified serial port")
    } else if kind.is_native_usb_nrf() {
        Ok(OpenLines::AssertDtr)
    } else {
        Ok(OpenLines::Preserve)
    }
}

fn open_port(info: &SerialPortInfo, baud: u32) -> serialport::Result<Box<dyn SerialPort>> {
    let lines = open_lines(info.kind, baud)
        .map_err(|err| serialport::Error::new(serialport::ErrorKind::InvalidInput, err))?;
    let open_with_builder = || {
        serialport::new(info.id.as_str(), baud)
            .timeout(IO_TIMEOUT)
            .preserve_dtr_on_open()
            .open()
    };
    #[cfg(not(windows))]
    let mut port = open_with_builder()?;
    #[cfg(windows)]
    let mut port = if lines == OpenLines::ClearDtrRts {
        open_with_builder()?
    } else {
        crate::windows_serial::open_preserving_lines(&info.id, baud, IO_TIMEOUT)?
    };
    match lines {
        OpenLines::ClearDtrRts => {
            port.write_data_terminal_ready(false)?;
            port.write_request_to_send(false)?;
        }
        OpenLines::AssertDtr => port.write_data_terminal_ready(true)?,
        OpenLines::Preserve => (),
    }
    Ok(port)
}

const WSCAN_MARKER: &str = "[WSCAN]";
const WSCAN_ACK_MARKER: &str = "[WSCAN] Scanning for WiFi networks...";
const WSCAN_FAILED_MARKER: &str = "[WSCAN] Scan failed!";

fn strip_ansi_csi(line: &str) -> std::borrow::Cow<'_, str> {
    if !line.contains('\x1b') {
        return std::borrow::Cow::Borrowed(line);
    }
    let mut out = String::with_capacity(line.len());
    let mut bytes = line.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b == 0x1b && bytes.peek() == Some(&b'[') {
            bytes.next();
            for c in bytes.by_ref() {
                if (0x40..=0x7e).contains(&c) {
                    break;
                }
            }
        } else if b.is_ascii() {
            out.push(b as char);
        } else {
            // Preserve UTF-8 cleanly by falling back to char iteration only when needed.
            out.clear();
            let mut chars = line.chars().peekable();
            while let Some(ch) = chars.next() {
                if ch == '\x1b' && chars.peek() == Some(&'[') {
                    chars.next();
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                } else {
                    out.push(ch);
                }
            }
            return std::borrow::Cow::Owned(out);
        }
    }
    std::borrow::Cow::Owned(out)
}

fn parse_wscan_header(line: &str) -> Option<usize> {
    let idx = line.find(WSCAN_MARKER)?;
    let rest = line[idx + WSCAN_MARKER.len()..].trim_start();
    let rest = rest.strip_prefix("Found ")?;
    let count_str = rest.strip_suffix(" networks:")?;
    count_str.trim().parse().ok()
}

/// Parses one `[WSCAN]` network line in either legacy unquoted or newer quoted firmware format.
pub fn parse_wifi_scan_entry(line: &str) -> Option<(usize, WifiScanNetwork)> {
    let clean = strip_ansi_csi(line);
    let marker_idx = clean.find(WSCAN_MARKER)?;
    let after_marker = clean[marker_idx + WSCAN_MARKER.len()..].trim_start();
    let (index_str, after_colon) = after_marker.split_once(':')?;
    let index = index_str.trim().parse::<usize>().ok()?;
    let after_colon = after_colon.trim_start();
    let len_end = after_colon
        .find(|ch: char| !ch.is_ascii_digit())
        .filter(|&n| n > 0)?;
    let ssid_len = after_colon[..len_end].parse::<usize>().ok()?;
    let rest = after_colon[len_end..].trim_start_matches([' ', '\t']);

    let quoted = rest.starts_with('\'');
    let ssid_start = usize::from(quoted);
    let ssid_end = ssid_start.checked_add(ssid_len)?;
    let tail_start = if quoted {
        ssid_end.checked_add(1)?
    } else {
        ssid_end
    };
    if rest.len() < tail_start
        || !rest.is_char_boundary(ssid_start)
        || !rest.is_char_boundary(ssid_end)
        || !rest.is_char_boundary(tail_start)
    {
        return None;
    }
    if quoted && rest.as_bytes()[ssid_end] != b'\'' {
        return None;
    }

    let ssid = rest[ssid_start..ssid_end].to_owned();
    let tail = rest[tail_start..].trim();
    let tail = tail.strip_prefix('(')?;
    let (rssi_part, auth_part) = tail.split_once(')')?;
    let rssi_trimmed = rssi_part.trim();
    let rssi_num = rssi_trimmed
        .strip_suffix("dBm")
        .or_else(|| rssi_trimmed.strip_suffix("dbm"))
        .or_else(|| rssi_trimmed.strip_suffix("DBM"))
        .unwrap_or(rssi_trimmed)
        .trim();
    let rssi = rssi_num.parse::<i8>().ok()?;
    let auth_raw = auth_part.split_whitespace().next()?;
    if auth_raw.is_empty() {
        return None;
    }
    Some((
        index,
        WifiScanNetwork {
            ssid,
            rssi,
            auth_mode: WifiAuthMode::parse(auth_raw),
        },
    ))
}

#[derive(Debug, Default)]
struct WifiScanTracker {
    status: WifiScanStatus,
    expected_count: Option<usize>,
    entries: BTreeMap<usize, WifiScanNetwork>,
    networks: Vec<WifiScanNetwork>,
}

impl WifiScanTracker {
    fn reset(&mut self) {
        self.status = WifiScanStatus::Idle;
        self.expected_count = None;
        self.entries.clear();
        self.networks.clear();
    }

    fn begin_scan(&mut self) {
        self.status = WifiScanStatus::Scanning;
        self.expected_count = None;
        self.entries.clear();
    }

    fn observe_line(&mut self, raw_line: &str) {
        if !raw_line.contains(WSCAN_MARKER) {
            return;
        }
        let clean = strip_ansi_csi(raw_line);
        let line = clean.trim();
        if line.contains(WSCAN_FAILED_MARKER) {
            self.status = WifiScanStatus::Failed;
            self.expected_count = None;
            self.entries.clear();
            return;
        }
        if line.contains(WSCAN_ACK_MARKER) {
            self.begin_scan();
            return;
        }
        if let Some(count) = parse_wscan_header(line) {
            self.expected_count = Some(count);
            self.entries.clear();
            if count == 0 {
                self.networks.clear();
                self.status = WifiScanStatus::Results;
            } else {
                self.status = WifiScanStatus::Scanning;
            }
            return;
        }
        if let Some((idx, network)) = parse_wifi_scan_entry(line) {
            self.entries.insert(idx, network);
            if let Some(expected) = self.expected_count
                && self.entries.len() >= expected
            {
                let mut by_ssid: HashMap<String, WifiScanNetwork> = HashMap::new();
                for i in 0..expected {
                    if let Some(entry) = self.entries.get(&i) {
                        by_ssid
                            .entry(entry.ssid.clone())
                            .and_modify(|existing| {
                                if entry.rssi > existing.rssi {
                                    *existing = entry.clone();
                                }
                            })
                            .or_insert_with(|| entry.clone());
                    }
                }
                let mut networks: Vec<WifiScanNetwork> = by_ssid.into_values().collect();
                networks.sort_by(|a, b| b.rssi.cmp(&a.rssi).then_with(|| a.ssid.cmp(&b.ssid)));
                self.networks = networks;
                self.status = WifiScanStatus::Results;
            }
        }
    }

    fn snapshot(&self) -> WifiScanSnapshot {
        WifiScanSnapshot {
            status: self.status,
            networks: self.networks.clone(),
        }
    }
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[derive(Debug, Default)]
struct LineRing {
    next_id: u64,
    entries: VecDeque<(u64, u64, String)>,
    wifi_scan: WifiScanTracker,
}

impl LineRing {
    fn push(&mut self, text: String) -> u64 {
        self.wifi_scan.observe_line(&text);
        if self.entries.len() == MAX_LINES {
            self.entries.pop_front();
        }
        let id = self.next_id;
        self.entries.push_back((id, now_epoch_ms(), text));
        self.next_id += 1;
        id
    }

    fn update_or_push(&mut self, id: Option<u64>, text: String) -> u64 {
        self.wifi_scan.observe_line(&text);
        if let Some(id) = id
            && let Some(entry) = self.entries.iter_mut().rev().find(|(eid, _, _)| *eid == id)
        {
            entry.1 = now_epoch_ms();
            entry.2 = text;
            return id;
        }
        self.push(text)
    }

    fn clear_all(&mut self) {
        self.entries.clear();
        self.wifi_scan.reset();
    }
}

const MAX_CSI_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SgrColor {
    #[default]
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SgrStyle {
    fg: SgrColor,
    bg: SgrColor,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
}

fn sgr_u16(value: &str) -> Option<u16> {
    (!value.is_empty()).then(|| value.parse().ok()).flatten()
}

fn sgr_rgb(values: [Option<u16>; 3]) -> Option<SgrColor> {
    Some(SgrColor::Rgb(
        u8::try_from(values[0]?).ok()?,
        u8::try_from(values[1]?).ok()?,
        u8::try_from(values[2]?).ok()?,
    ))
}

fn parse_colon_color(group: &str) -> Option<(u16, SgrColor)> {
    let mut fields = group.split(':');
    let target = sgr_u16(fields.next()?)?;
    if target != 38 && target != 48 {
        return None;
    }
    let mode = sgr_u16(fields.next()?)?;
    let mut values = [None; 4];
    let mut count = 0;
    for field in fields {
        if count == values.len() {
            return None;
        }
        values[count] = if field.is_empty() {
            Some(0)
        } else {
            sgr_u16(field)
        };
        if field.is_empty() && !(mode == 2 && count == 0) {
            return None;
        }
        count += 1;
    }
    let color = match (mode, count) {
        (5, 1) => SgrColor::Indexed(u8::try_from(values[0]?).ok()?),
        (2, 3) => {
            if group.split(':').nth(2)?.is_empty() {
                return None;
            }
            sgr_rgb([values[0], values[1], values[2]])?
        }
        (2, 4) if values[0] == Some(0) => sgr_rgb([values[1], values[2], values[3]])?,
        _ => return None,
    };
    Some((target, color))
}

impl SgrStyle {
    fn set_color(&mut self, target: u16, color: SgrColor) {
        if target == 38 {
            self.fg = color;
        } else {
            self.bg = color;
        }
    }

    fn apply_sgr(&mut self, parameters: &str) {
        let mut groups = parameters.split(';');
        while let Some(group) = groups.next() {
            if group.contains(':') {
                if let Some((target, color)) = parse_colon_color(group) {
                    self.set_color(target, color);
                }
                continue;
            }
            let Some(param) = (if group.is_empty() {
                Some(0)
            } else {
                sgr_u16(group)
            }) else {
                continue;
            };
            match param {
                0 => *self = Self::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 => self.underline = true,
                7 => self.inverse = true,
                22 => {
                    self.bold = false;
                    self.dim = false;
                }
                23 => self.italic = false,
                24 => self.underline = false,
                27 => self.inverse = false,
                30..=37 => self.fg = SgrColor::Indexed((param - 30) as u8),
                39 => self.fg = SgrColor::Default,
                40..=47 => self.bg = SgrColor::Indexed((param - 40) as u8),
                49 => self.bg = SgrColor::Default,
                90..=97 => self.fg = SgrColor::Indexed((param - 90 + 8) as u8),
                100..=107 => self.bg = SgrColor::Indexed((param - 100 + 8) as u8),
                38 | 48 => {
                    let color = match groups.next().and_then(sgr_u16) {
                        Some(5) => groups
                            .next()
                            .and_then(sgr_u16)
                            .and_then(|idx| u8::try_from(idx).ok())
                            .map(SgrColor::Indexed),
                        Some(2) => {
                            let r = groups.next().and_then(sgr_u16);
                            let g = groups.next().and_then(sgr_u16);
                            let b = groups.next().and_then(sgr_u16);
                            sgr_rgb([r, g, b])
                        }
                        _ => break,
                    };
                    if let Some(color) = color {
                        self.set_color(param, color);
                    }
                }
                _ => {}
            }
        }
    }

    fn write_escape(self, out: &mut String, reset_first: bool) {
        use std::fmt::Write as _;
        if self == Self::default() {
            if reset_first {
                out.push_str("\x1b[0m");
            }
            return;
        }
        out.push_str("\x1b[");
        let mut sep = false;
        let mut push_num = |out: &mut String, n: u16| {
            if sep {
                out.push(';');
            }
            sep = true;
            let _ = write!(out, "{n}");
        };
        if reset_first {
            push_num(out, 0);
        }
        if self.bold {
            push_num(out, 1);
        }
        if self.dim {
            push_num(out, 2);
        }
        if self.italic {
            push_num(out, 3);
        }
        if self.underline {
            push_num(out, 4);
        }
        if self.inverse {
            push_num(out, 7);
        }
        match self.fg {
            SgrColor::Default => {}
            SgrColor::Indexed(i @ 0..=7) => push_num(out, 30 + u16::from(i)),
            SgrColor::Indexed(i @ 8..=15) => push_num(out, 90 + u16::from(i - 8)),
            SgrColor::Indexed(i) => {
                push_num(out, 38);
                push_num(out, 5);
                push_num(out, u16::from(i));
            }
            SgrColor::Rgb(r, g, b) => {
                push_num(out, 38);
                push_num(out, 2);
                push_num(out, u16::from(r));
                push_num(out, u16::from(g));
                push_num(out, u16::from(b));
            }
        }
        match self.bg {
            SgrColor::Default => {}
            SgrColor::Indexed(i @ 0..=7) => push_num(out, 40 + u16::from(i)),
            SgrColor::Indexed(i @ 8..=15) => push_num(out, 100 + u16::from(i - 8)),
            SgrColor::Indexed(i) => {
                push_num(out, 48);
                push_num(out, 5);
                push_num(out, u16::from(i));
            }
            SgrColor::Rgb(r, g, b) => {
                push_num(out, 48);
                push_num(out, 2);
                push_num(out, u16::from(r));
                push_num(out, u16::from(g));
                push_num(out, u16::from(b));
            }
        }
        out.push('m');
    }
}

#[derive(Clone, Copy, Debug, Default)]
enum EscapeState {
    #[default]
    Ground,
    Start,
    Intermediate,
    Csi,
    String {
        bell: bool,
    },
    StringTerminator {
        bell: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StyledCell {
    ch: char,
    style: SgrStyle,
}

struct LineDecoder {
    cells: Vec<StyledCell>,
    visible_bytes: usize,
    cursor: usize,
    truncated: bool,
    dirty: bool,
    active_id: Option<u64>,
    style: SgrStyle,
    escape: EscapeState,
    csi: [u8; MAX_CSI_BYTES],
    csi_len: usize,
    csi_private: bool,
    csi_invalid: bool,
    utf8: [u8; 4],
    utf8_len: usize,
    utf8_need: usize,
}

impl Default for LineDecoder {
    fn default() -> Self {
        Self {
            cells: Vec::new(),
            visible_bytes: 0,
            cursor: 0,
            truncated: false,
            dirty: false,
            active_id: None,
            style: SgrStyle::default(),
            escape: EscapeState::Ground,
            csi: [0; MAX_CSI_BYTES],
            csi_len: 0,
            csi_private: false,
            csi_invalid: false,
            utf8: [0; 4],
            utf8_len: 0,
            utf8_need: 0,
        }
    }
}

impl LineDecoder {
    fn feed(&mut self, bytes: &[u8], ring: &mut LineRing) {
        for &byte in bytes {
            self.step(byte, ring);
        }
        if self.dirty {
            self.sync_active(ring);
        }
    }

    fn finish(&mut self, ring: &mut LineRing) {
        if self.utf8_len != 0 {
            self.utf8_len = 0;
            self.utf8_need = 0;
            self.print_char('\u{fffd}');
        }
        if self.dirty || (!self.cells.is_empty() && self.active_id.is_none()) {
            self.sync_active(ring);
        }
        self.escape = EscapeState::Ground;
        self.csi_len = 0;
        self.csi_private = false;
        self.csi_invalid = false;
    }

    fn sync_active(&mut self, ring: &mut LineRing) {
        self.dirty = false;
        let rendered = self.render_current();
        self.active_id = Some(ring.update_or_push(self.active_id, rendered));
    }

    fn seal_line(&mut self, ring: &mut LineRing) {
        let rendered = self.render_current();
        ring.update_or_push(self.active_id, rendered);
        self.cells.clear();
        self.visible_bytes = 0;
        self.cursor = 0;
        self.truncated = false;
        self.dirty = false;
        self.active_id = None;
    }

    fn render_current(&self) -> String {
        let mut out = String::with_capacity(self.visible_bytes + 16);
        let mut current = SgrStyle::default();
        for cell in &self.cells {
            if cell.style != current {
                cell.style
                    .write_escape(&mut out, current != SgrStyle::default());
                current = cell.style;
            }
            out.push(cell.ch);
        }
        if current != SgrStyle::default() {
            out.push_str("\x1b[0m");
        }
        if self.truncated {
            out.push('…');
        }
        out
    }

    fn step(&mut self, byte: u8, ring: &mut LineRing) {
        // Validate multi-byte UTF-8 prefixes without swallowing subsequent ASCII or ESC bytes.
        if self.utf8_len != 0 {
            let valid_second = self.utf8_len != 1
                || match self.utf8[0] {
                    0xe0 => byte >= 0xa0,
                    0xed => byte <= 0x9f,
                    0xf0 => byte >= 0x90,
                    0xf4 => byte <= 0x8f,
                    _ => true,
                };
            if byte & 0xc0 == 0x80 && valid_second {
                self.utf8[self.utf8_len] = byte;
                self.utf8_len += 1;
                if self.utf8_len == self.utf8_need {
                    let ch = std::str::from_utf8(&self.utf8[..self.utf8_len])
                        .ok()
                        .and_then(|s| s.chars().next())
                        .unwrap_or('\u{fffd}');
                    self.utf8_len = 0;
                    self.print_char(ch);
                }
                return;
            }
            self.utf8_len = 0;
            self.print_char('\u{fffd}');
        }

        match self.escape {
            EscapeState::String { bell } => {
                if byte == 0x1b {
                    self.escape = EscapeState::StringTerminator { bell };
                } else if (bell && byte == 0x07) || byte == 0x18 || byte == 0x1a {
                    self.escape = EscapeState::Ground;
                }
                return;
            }
            EscapeState::StringTerminator { bell } => {
                self.escape = if byte == b'\\' || (bell && byte == 0x07) {
                    EscapeState::Ground
                } else if byte == 0x1b {
                    EscapeState::StringTerminator { bell }
                } else {
                    EscapeState::String { bell }
                };
                return;
            }
            _ => {}
        }

        if byte == 0x1b {
            self.escape = EscapeState::Start;
            return;
        }
        if byte == 0x18 || byte == 0x1a {
            self.escape = EscapeState::Ground;
            return;
        }

        match self.escape {
            EscapeState::Start => {
                self.escape = match byte {
                    b'[' => {
                        self.csi_len = 0;
                        self.csi_private = false;
                        self.csi_invalid = false;
                        EscapeState::Csi
                    }
                    b']' => EscapeState::String { bell: true },
                    b'P' | b'X' | b'^' | b'_' => EscapeState::String { bell: false },
                    0x20..=0x2f => EscapeState::Intermediate,
                    _ => EscapeState::Ground,
                };
            }
            EscapeState::Intermediate => {
                if !(0x20..=0x2f).contains(&byte) {
                    self.escape = EscapeState::Ground;
                }
            }
            EscapeState::Csi => {
                if (0x40..=0x7e).contains(&byte) {
                    if !self.csi_invalid && !self.csi_private {
                        let csi_buf = self.csi;
                        let csi_len = self.csi_len;
                        let params = std::str::from_utf8(&csi_buf[..csi_len]).unwrap_or("");
                        self.apply_csi(byte, params);
                    }
                    self.escape = EscapeState::Ground;
                } else if !self.csi_invalid {
                    if self.csi_len == 0 && (0x3c..=0x3f).contains(&byte) {
                        self.csi_private = true;
                    } else if (byte.is_ascii_digit() || byte == b';' || byte == b':')
                        && self.csi_len < MAX_CSI_BYTES
                    {
                        self.csi[self.csi_len] = byte;
                        self.csi_len += 1;
                    } else {
                        self.csi_invalid = true;
                    }
                }
            }
            EscapeState::Ground => match byte {
                b'\n' => self.seal_line(ring),
                b'\r' => {
                    self.cursor = 0;
                }
                0x08 => {
                    if self.cursor > 0 {
                        self.cursor -= 1;
                    }
                }
                b'\t' => {
                    for _ in 0..4 {
                        self.print_char(' ');
                    }
                }
                0x00..=0x1f | 0x7f => {}
                0x20..=0x7e => self.print_char(byte as char),
                0xc2..=0xf4 => {
                    self.utf8[0] = byte;
                    self.utf8_len = 1;
                    self.utf8_need = if byte <= 0xdf {
                        2
                    } else if byte <= 0xef {
                        3
                    } else {
                        4
                    };
                }
                _ => self.print_char('\u{fffd}'),
            },
            EscapeState::String { .. } | EscapeState::StringTerminator { .. } => unreachable!(),
        }
    }

    fn apply_csi(&mut self, final_byte: u8, params: &str) {
        match final_byte {
            b'm' => self.style.apply_sgr(params),
            b'K' => {
                let mode = if params.is_empty() {
                    0
                } else {
                    params.parse::<u16>().unwrap_or(u16::MAX)
                };
                match mode {
                    0 if self.cursor < self.cells.len() => {
                        let removed: usize = self.cells[self.cursor..]
                            .iter()
                            .map(|c| c.ch.len_utf8())
                            .sum();
                        self.cells.truncate(self.cursor);
                        self.visible_bytes = self.visible_bytes.saturating_sub(removed);
                        self.truncated = false;
                        self.dirty = true;
                    }
                    1 => {
                        let end = (self.cursor + 1).min(self.cells.len());
                        for slot in &mut self.cells[..end] {
                            self.visible_bytes =
                                self.visible_bytes.saturating_sub(slot.ch.len_utf8()) + 1;
                            *slot = StyledCell {
                                ch: ' ',
                                style: SgrStyle::default(),
                            };
                        }
                        if end > 0 {
                            self.dirty = true;
                        }
                    }
                    2 if !self.cells.is_empty() || self.truncated => {
                        self.cells.clear();
                        self.visible_bytes = 0;
                        self.cursor = 0;
                        self.truncated = false;
                        self.dirty = true;
                    }
                    _ => {}
                }
            }
            b'G' => {
                let col = if params.is_empty() {
                    1
                } else {
                    params.parse::<usize>().unwrap_or(1).max(1)
                };
                let target = col - 1;
                while self.cells.len() < target && self.visible_bytes < MAX_LINE_BYTES {
                    self.cells.push(StyledCell {
                        ch: ' ',
                        style: SgrStyle::default(),
                    });
                    self.visible_bytes += 1;
                    self.dirty = true;
                }
                self.cursor = target.min(self.cells.len());
            }
            b'D' => {
                let n = if params.is_empty() {
                    1
                } else {
                    params.parse::<usize>().unwrap_or(1).max(1)
                };
                self.cursor = self.cursor.saturating_sub(n);
            }
            _ => {}
        }
    }

    fn print_char(&mut self, ch: char) {
        let ch_bytes = ch.len_utf8();
        if self.cursor < self.cells.len() {
            let old = self.cells[self.cursor];
            let next_bytes = self.visible_bytes - old.ch.len_utf8() + ch_bytes;
            if next_bytes > MAX_LINE_BYTES {
                self.truncated = true;
                self.dirty = true;
                return;
            }
            let next = StyledCell {
                ch,
                style: self.style,
            };
            if old != next {
                self.cells[self.cursor] = next;
                self.visible_bytes = next_bytes;
                self.dirty = true;
            }
            self.cursor += 1;
        } else {
            if self.truncated || self.visible_bytes + ch_bytes > MAX_LINE_BYTES {
                if !self.truncated {
                    self.truncated = true;
                    self.dirty = true;
                }
                return;
            }
            self.cells.push(StyledCell {
                ch,
                style: self.style,
            });
            self.visible_bytes += ch_bytes;
            self.cursor += 1;
            self.dirty = true;
        }
    }
}

fn read_lines(mut port: impl Read, stop: &AtomicBool, lines: &Mutex<LineRing>) -> io::Result<()> {
    let mut decoder = LineDecoder::default();
    let mut buf = [0; 1024];
    let result = loop {
        if stop.load(Ordering::Relaxed) {
            break Ok(());
        }
        match port.read(&mut buf) {
            Ok(0) => break Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
            Ok(n) => decoder.feed(
                &buf[..n],
                &mut lines.lock().expect("serial line ring poisoned"),
            ),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                        | io::ErrorKind::WouldBlock
                ) => {}
            Err(e) => break Err(e),
        }
    };
    decoder.finish(&mut lines.lock().expect("serial line ring poisoned"));
    result
}

fn spawn_reader(
    input: impl Read + Send + 'static,
    stop: Arc<AtomicBool>,
    lines: Arc<Mutex<LineRing>>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    // A handshake belongs to one device. Retire its predecessor's tail before the
    // new reader or the first snapshot can see it; next_id spans sessions.
    lines.lock().expect("serial line ring poisoned").clear_all();
    thread::Builder::new()
        .name("serial-console".into())
        .spawn(move || read_lines(input, &stop, &lines))
}

struct OpenPort {
    info: SerialPortInfo,
    writer: Box<dyn Write + Send>,
    stop: Arc<AtomicBool>,
    reader: JoinHandle<io::Result<()>>,
}

impl std::fmt::Debug for OpenPort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenPort")
            .field("info", &self.info)
            .finish_non_exhaustive()
    }
}

impl OpenPort {
    fn open(
        info: &SerialPortInfo,
        baud: u32,
        lines: &Arc<Mutex<LineRing>>,
    ) -> serialport::Result<Self> {
        let writer = open_port(info, baud)?;
        let input = writer.try_clone()?;
        let stop = Arc::new(AtomicBool::new(false));
        let reader = spawn_reader(input, Arc::clone(&stop), Arc::clone(lines))?;
        Ok(Self {
            info: info.clone(),
            writer,
            stop,
            reader,
        })
    }

    fn close(self) -> (SerialPortInfo, io::Result<()>) {
        self.stop.store(true, Ordering::Relaxed);
        drop(self.writer);
        let result = self
            .reader
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("serial reader panicked")));
        (self.info, result)
    }
}

#[derive(Debug)]
struct Recovery {
    target: SerialPortInfo,
    retry_at: Instant,
    deadline: Instant,
    reason: String,
}

impl Recovery {
    fn retry(
        &mut self,
        now: Instant,
        ports: &[SerialPortInfo],
        open: impl FnOnce(&SerialPortInfo) -> serialport::Result<OpenPort>,
    ) -> Result<Option<OpenPort>, String> {
        if now >= self.deadline {
            return Err(format!(
                "cannot reconnect {}: {}",
                self.target.id, self.reason
            ));
        }
        if now < self.retry_at {
            return Ok(None);
        }
        let Some(port) = ports.iter().find(|port| port.same_device(&self.target)) else {
            return Ok(None);
        };
        self.retry_at = now + RECONNECT_INTERVAL;
        match open(port) {
            Ok(open) => Ok(Some(open)),
            Err(err) if err.kind() == serialport::ErrorKind::InvalidInput => {
                Err(format!("cannot reconnect {}: {err}", port.id))
            }
            // The OS may enumerate a returning port before it accepts opens or DCB changes.
            Err(err) => {
                self.reason = err.description;
                Ok(None)
            }
        }
    }
}

fn console_candidate<'a>(
    ports: &'a [SerialPortInfo],
    selection: Option<&str>,
) -> Option<&'a SerialPortInfo> {
    match (selection, ports) {
        (Some(id), _) => ports.iter().find(|port| port.id == id),
        (None, [port]) if port.kind != SerialDeviceKind::Other => Some(port),
        _ => None,
    }
}

/// Discovers system ports passively and owns at most one explicitly started console session.
#[derive(Debug, Default)]
pub struct SerialConsoleManager {
    baud: Option<u32>,
    selection: Option<String>,
    opened: Option<OpenPort>,
    recovery: Option<Recovery>,
    // A manual start or disappearance from enumeration makes a failed port eligible again.
    failed: Option<SerialPortInfo>,
    scan_error: Option<String>,
    lease_deadline: Option<Instant>,
    lines: Arc<Mutex<LineRing>>,
}

impl SerialConsoleManager {
    /// Auto opens a recognized device only when it is the sole listed port.
    /// Auto remains usable when no device opens; an opening error appears in the console.
    pub fn start(
        &mut self,
        selection: Option<&str>,
        baud: u32,
    ) -> Result<SerialConsoleSnapshot, String> {
        let ports = self.discover();
        self.start_ports(selection, baud, ports, OpenPort::open)
    }

    fn start_ports(
        &mut self,
        selection: Option<&str>,
        baud: u32,
        ports: Result<Vec<SerialPortInfo>, String>,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> Result<SerialConsoleSnapshot, String> {
        let initial = console_candidate(ports.as_deref().unwrap_or_default(), selection);
        // Reject unsafe settings before disturbing a running session, including idle Auto.
        open_lines(
            initial.map_or(SerialDeviceKind::Other, |port| port.kind),
            baud,
        )?;
        if self.baud != Some(baud) {
            self.close_port();
        }
        self.baud = Some(baud);
        self.selection = selection.map(str::to_owned);
        self.reap(Instant::now(), None);
        self.recovery = None;
        self.failed = None;
        if let Err(err) = ports {
            if selection.is_some() {
                self.close_port();
                return Err(err);
            }
            return Ok(self.snapshot(Vec::new()));
        }
        let result = self.reconcile(initial, baud, open);
        if let Some(id) = selection {
            result?;
            if self.opened.is_none() {
                return Err(format!("serial port {id} is not available"));
            }
        }
        Ok(self.snapshot(ports?))
    }

    /// Starts a console session governed by the upstream 15-second remote keepalive lease.
    pub fn start_remote_lease(
        &mut self,
        selection: Option<&str>,
        baud: u32,
    ) -> Result<SerialConsoleSnapshot, String> {
        let snapshot = self.start(selection, baud)?;
        self.lease_deadline = Some(Instant::now() + REMOTE_LEASE_DURATION);
        Ok(snapshot)
    }

    /// Renews the active remote console lease for another 15 seconds.
    /// Returns `false` if no console session is currently active.
    pub fn renew_remote_lease(&mut self) -> bool {
        self.renew_remote_lease_at(Instant::now())
    }

    fn renew_remote_lease_at(&mut self, now: Instant) -> bool {
        if self.baud.is_none() {
            return false;
        }
        self.lease_deadline = Some(now + REMOTE_LEASE_DURATION);
        true
    }

    fn expire_lease_if_needed(&mut self, now: Instant) -> bool {
        if let Some(deadline) = self.lease_deadline
            && now >= deadline
        {
            self.stop();
            return true;
        }
        false
    }

    /// Lists ports without opening any until started, then also reconciles hotplug and reader exit.
    pub fn poll(&mut self) -> SerialConsoleSnapshot {
        let ports = self.discover().ok();
        self.poll_ports(ports, Instant::now(), OpenPort::open)
    }

    fn poll_ports(
        &mut self,
        ports: Option<Vec<SerialPortInfo>>,
        now: Instant,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> SerialConsoleSnapshot {
        self.expire_lease_if_needed(now);
        self.reap(now, ports.as_deref());
        if let Some(baud) = self.baud {
            if self.opened.is_some() {
                // A handle that dies before the next poll must not restart the retry window.
                if self.recovery.as_ref().is_some_and(|r| now >= r.retry_at) {
                    self.recovery = None;
                }
            } else if let Some(recovery) = &mut self.recovery {
                match recovery.retry(now, ports.as_deref().unwrap_or_default(), |port| {
                    open(port, baud, &self.lines)
                }) {
                    Ok(open) => self.opened = open,
                    Err(err) => {
                        self.baud = None;
                        self.recovery = None;
                        self.record(err);
                    }
                }
            } else if let Some(ports) = &ports {
                self.failed
                    .take_if(|failed| !ports.iter().any(|port| port.same_device(failed)));
                let candidate = console_candidate(ports, self.selection.as_deref());
                let _ = self.reconcile(candidate, baud, open);
            }
        }
        self.snapshot(ports.unwrap_or_default())
    }

    fn discover(&mut self) -> Result<Vec<SerialPortInfo>, String> {
        match scan_ports() {
            Ok(ports) => {
                self.scan_error = None;
                Ok(ports)
            }
            Err(err) => {
                let err = format!("cannot enumerate serial ports: {err}");
                if self.scan_error.as_ref() != Some(&err) {
                    self.record(err.clone());
                    self.scan_error = Some(err.clone());
                }
                Err(err)
            }
        }
    }

    fn reconcile(
        &mut self,
        candidate: Option<&SerialPortInfo>,
        baud: u32,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> Result<(), String> {
        let Some(port) = candidate else {
            self.close_port();
            return Ok(());
        };
        if self
            .opened
            .as_ref()
            .is_some_and(|current| current.info.same_device(port))
        {
            return Ok(());
        }
        self.close_port();
        if self
            .failed
            .as_ref()
            .is_some_and(|failed| failed.same_device(port))
        {
            return Ok(());
        }
        match open(port, baud, &self.lines) {
            Ok(open) => {
                self.opened = Some(open);
                Ok(())
            }
            Err(err) => {
                self.failed = Some(port.clone());
                let message = format!("cannot open {}: {err}", port.id);
                self.record(message.clone());
                Err(message)
            }
        }
    }

    fn reap(&mut self, now: Instant, ports: Option<&[SerialPortInfo]>) {
        if let Some(open) = self.opened.take_if(|open| {
            open.reader.is_finished()
                || ports.is_some_and(|ports| !ports.iter().any(|p| p.same_device(&open.info)))
        }) {
            let (target, result) = open.close();
            self.recovery = Some(Recovery {
                target,
                retry_at: now + RECONNECT_INTERVAL,
                deadline: self
                    .recovery
                    .as_ref()
                    .map_or(now + RECONNECT_WINDOW, |r| r.deadline),
                reason: result
                    .err()
                    .map_or_else(|| "port disappeared".into(), |err| err.to_string()),
            });
        }
    }

    fn close_port(&mut self) {
        if let Some(open) = self.opened.take()
            && let (_, Err(err)) = open.close()
        {
            self.record(format!("serial reader stopped: {err}"));
        }
    }

    fn record(&self, message: String) {
        self.lines
            .lock()
            .expect("serial line ring poisoned")
            .push(message);
    }

    fn snapshot(&self, ports: Vec<SerialPortInfo>) -> SerialConsoleSnapshot {
        let ring = self.lines.lock().expect("serial line ring poisoned");
        SerialConsoleSnapshot {
            ports,
            selection: self.selection.clone(),
            opened_port: self.opened.as_ref().map(|open| open.info.clone()),
            reconnecting: self.opened.is_none() && self.recovery.is_some(),
            lines: ring
                .entries
                .iter()
                .map(|(id, _, text)| (*id, text.clone()))
                .collect(),
            line_timestamps_ms: ring.entries.iter().map(|(_, ts, _)| *ts).collect(),
            wifi_scan: ring.wifi_scan.snapshot(),
        }
    }

    fn opened(&mut self, id: &str) -> Result<&mut OpenPort, String> {
        self.reap(Instant::now(), None);
        self.opened
            .as_mut()
            .filter(|open| open.info.id == id)
            .ok_or_else(|| format!("serial port {id} is not open"))
    }

    /// Sends an advertised command only to the specified currently open port
    /// and echoes the wire command into the console ring.
    pub fn send_command(&mut self, port_id: &str, command: &str) -> Result<(), String> {
        let open = self.opened(port_id)?;
        let wire = encode_command(open.info.kind, command)?;
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))?;
        let mut ring = self.lines.lock().expect("serial line ring poisoned");
        record_sent_command(
            &mut ring,
            wire.trim_end_matches(['\r', '\n']),
            command == "wifi-scan",
        );
        Ok(())
    }

    /// Sends a raw user-typed command line (CRLF-terminated) to the specified open port
    /// and echoes it into the console ring.
    pub fn send_raw_command(&mut self, port_id: &str, command: &str) -> Result<(), String> {
        let trimmed = command.trim_end_matches(['\r', '\n']);
        if trimmed.trim().is_empty() {
            return Err("serial command must not be empty".into());
        }
        if trimmed.contains(['\0', '\r', '\n']) {
            return Err("serial command must be a single line without control characters".into());
        }
        let open = self.opened(port_id)?;
        let wire = format!("{trimmed}\r\n");
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))?;
        let mut ring = self.lines.lock().expect("serial line ring poisoned");
        record_sent_command(
            &mut ring,
            trimmed,
            trimmed.trim().eq_ignore_ascii_case("GET WIFISCAN"),
        );
        Ok(())
    }

    /// Disconnects the currently open serial port without clearing retained console lines.
    /// Subsequent `poll()` calls continue passive port discovery without auto-reopening.
    pub fn disconnect(&mut self) -> SerialConsoleSnapshot {
        self.baud = None;
        self.selection = None;
        self.lease_deadline = None;
        self.recovery = None;
        self.close_port();
        self.failed = None;
        let ports = self.discover().unwrap_or_default();
        self.snapshot(ports)
    }

    /// Sends UTF-8 base64 Wi-Fi credentials (`SET BWIFI`) to an ESP provisioning console without echoing the command.
    pub fn set_wifi(&mut self, port_id: &str, ssid: &str, password: &str) -> Result<(), String> {
        let open = self.opened(port_id)?;
        if open.info.kind != SerialDeviceKind::EspBridge {
            return Err("Wi-Fi provisioning requires an ESP serial bridge".into());
        }
        let wire = SerialCommand::SetWifi { ssid, password }
            .encode()
            .map_err(|e| e.to_string())?;
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))
    }

    /// Clears retained console lines without closing the open port.
    pub fn clear(&self) {
        self.lines
            .lock()
            .expect("serial line ring poisoned")
            .clear_all();
    }

    /// Returns to passive discovery, joins the timed reader, and releases both serial handles.
    pub fn stop(&mut self) {
        self.baud = None;
        self.selection = None;
        self.lease_deadline = None;
        self.recovery = None;
        self.close_port();
        self.failed = None;
        self.scan_error = None;
        self.clear();
    }
}

impl Drop for SerialConsoleManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn record_sent_command(ring: &mut LineRing, command_line: &str, starts_wifi_scan: bool) {
    ring.push(format!("> {command_line}"));
    if starts_wifi_scan {
        ring.wifi_scan.begin_scan();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SerialDeviceKind::{EspBridge, NativeUsbNrf, Other, SlimeNrfReceiver, SlimeNrfTracker};

    #[test]
    fn serial_labels_show_the_product_and_each_port_once() {
        let tracker = describe_port(
            "COM4".into(),
            Some((0x1209, 0x7692, Some(" SlimeNRF Tracker ProMicro "))),
        );
        assert_eq!(
            tracker.label,
            "COM4 — SlimeNRF Tracker ProMicro (VID:1209 PID:7692)"
        );
        for product in ["USB 串行设备 (COM4)", "USB Serial Device (COM4)", "  "] {
            let port = describe_port("COM4".into(), Some((0x1209, 0x7692, Some(product))));
            assert_eq!(port.label, "COM4 — SlimeNRF Tracker (VID:1209 PID:7692)");
        }
        for id in ["COM5", "COM30"] {
            let friendly_name = format!("Receiver SK ({id})");
            let port = describe_port(id.into(), Some((0x1209, 0x7690, Some(&friendly_name))));
            assert_eq!(
                port.label,
                format!("{id} — Receiver SK (VID:1209 PID:7690)")
            );
        }
        for id in ["/dev/ttyACM0", "/dev/cu.usbmodem1234"] {
            let port = describe_port(id.into(), Some((0x1209, 0x7690, Some("Receiver SK"))));
            assert_eq!(
                port.label,
                format!("Receiver SK — {id} (VID:1209 PID:7690)")
            );
        }
        let unknown = describe_port("COM1".into(), Some((0x1209, 0x7691, None)));
        assert_eq!(unknown.label, "COM1 (VID:1209 PID:7691)");
        assert_eq!(describe_port("COM1".into(), None).label, "COM1");
    }

    #[test]
    fn usb_identity_controls_advertised_commands_and_labels() {
        let receiver = describe_port("COM5".into(), Some((0x1209, 0x7690, Some("Receiver"))));
        assert_eq!(receiver.kind, SlimeNrfReceiver);
        assert_eq!(receiver.label, "COM5 — Receiver (VID:1209 PID:7690)");
        assert_eq!((receiver.vid, receiver.pid), (Some(0x1209), Some(0x7690)));
        assert!(receiver.commands.contains(&"dfu"));
        assert!(receiver.commands.contains(&"exit"));
        assert!(receiver.commands.contains(&"clear-pairing"));
        assert!(!receiver.commands.contains(&"calibrate"));
        assert!(!receiver.commands.contains(&"6-side"));

        let gestures = describe_port("COM8".into(), Some((0x4e76, 0xd201, None)));
        assert_eq!(gestures.kind, SlimeNrfReceiver);
        assert_eq!(
            gestures.label,
            "COM8 — SlimeNRF Receiver (VID:4E76 PID:D201)"
        );
        assert!(gestures.commands.contains(&"pair"));
        assert!(gestures.commands.contains(&"exit"));

        let tracker = describe_port("COM7".into(), Some((0x1209, 0x7692, None)));
        assert_eq!(tracker.kind, SlimeNrfTracker);
        assert_eq!(tracker.label, "COM7 — SlimeNRF Tracker (VID:1209 PID:7692)");
        assert!(tracker.commands.contains(&"calibrate"));
        assert!(tracker.commands.contains(&"6-side"));
        assert!(tracker.commands.contains(&"clear-pairing"));
        assert!(!tracker.commands.contains(&"exit"));

        let generic_nrf = describe_port("COM9".into(), Some((0x1915, 0x521f, None)));
        assert_eq!(generic_nrf.kind, NativeUsbNrf);
        assert_eq!(generic_nrf.commands, ["get-info", "reboot"]);

        let esp = describe_port("COM6".into(), Some((0x10c4, 0xea60, None)));
        assert_eq!(esp.kind, EspBridge);
        assert!(esp.commands.contains(&"wifi-scan"));
        assert!(esp.commands.contains(&"factory-reset"));
        for unknown in [None, Some((0x1209, 0x7691, None))] {
            let port = describe_port("COM1".into(), unknown);
            assert_eq!(port.kind, Other);
            assert_eq!(port.commands, ["get-info", "reboot"]);
        }
    }

    #[test]
    fn firmware_actions_are_device_specific() {
        for (kind, command, expected) in [
            (EspBridge, "get-info", "GET INFO\n"),
            (EspBridge, "reboot", "REBOOT\n"),
            (EspBridge, "factory-reset", "FRST\n"),
            (EspBridge, "wifi-scan", "GET WIFISCAN\n"),
            (SlimeNrfReceiver, "get-info", "info\n"),
            (SlimeNrfReceiver, "reboot", "reboot\n"),
            (SlimeNrfReceiver, "clear-pairing", "clear\n"),
            (SlimeNrfReceiver, "pair", "pair\n"),
            (SlimeNrfReceiver, "exit", "exit\n"),
            (SlimeNrfReceiver, "dfu", "dfu\n"),
            (SlimeNrfTracker, "get-info", "info\n"),
            (SlimeNrfTracker, "reboot", "reboot\n"),
            (SlimeNrfTracker, "clear-pairing", "clear\n"),
            (SlimeNrfTracker, "calibrate", "calibrate\n"),
            (SlimeNrfTracker, "6-side", "6-side\n"),
            (SlimeNrfTracker, "pair", "pair\n"),
            (SlimeNrfTracker, "dfu", "dfu\n"),
            (NativeUsbNrf, "get-info", "info\n"),
            (NativeUsbNrf, "reboot", "reboot\n"),
        ] {
            assert_eq!(encode_command(kind, command).unwrap(), expected);
        }
        for (kind, command) in [
            (Other, "factory-reset"),
            (Other, "clear-pairing"),
            (EspBridge, "dfu"),
            (EspBridge, "clear-pairing"),
            (SlimeNrfReceiver, "wifi-scan"),
            (SlimeNrfReceiver, "calibrate"),
            (SlimeNrfReceiver, "6-side"),
            (SlimeNrfReceiver, "factory-reset"),
            (SlimeNrfTracker, "wifi-scan"),
            (SlimeNrfTracker, "exit"),
            (SlimeNrfTracker, "factory-reset"),
            (NativeUsbNrf, "dfu"),
            (NativeUsbNrf, "clear-pairing"),
        ] {
            assert!(encode_command(kind, command).is_err());
        }
    }

    #[test]
    fn only_esp_clears_lines_or_allows_1200_baud() {
        assert_eq!(open_lines(EspBridge, 1200), Ok(OpenLines::ClearDtrRts));
        for kind in [SlimeNrfReceiver, SlimeNrfTracker, NativeUsbNrf] {
            assert_eq!(open_lines(kind, 115200), Ok(OpenLines::AssertDtr));
            assert!(open_lines(kind, 1200).is_err());
        }
        assert_eq!(open_lines(Other, 115200), Ok(OpenLines::Preserve));
        assert!(open_lines(Other, 1200).is_err());
        assert!(open_lines(EspBridge, 0).is_err());
    }

    #[test]
    fn line_decoder_handles_chunk_boundaries_and_bounded_partial_lines() {
        let mut decoder = LineDecoder::default();
        let mut ring = LineRing::default();
        decoder.feed(b"one\r", &mut ring);
        decoder.feed(b"\ntw", &mut ring);
        decoder.feed(b"o\n\n", &mut ring);
        assert_eq!(
            ring.entries
                .iter()
                .map(|(_, _, s)| s.as_str())
                .collect::<Vec<_>>(),
            ["one", "two", ""]
        );
        decoder.feed(&[b'x'; MAX_LINE_BYTES + 17], &mut ring);
        assert_eq!(decoder.visible_bytes, MAX_LINE_BYTES);
        decoder.feed(b"\nnext\r", &mut ring);
        assert!(ring.entries[3].2.ends_with('…'));
        assert_eq!(ring.entries[4].2, "next");
    }

    #[test]
    fn line_decoder_preserves_ansi_sgr_across_chunks_and_lines_and_strips_control_noise() {
        let sample = b"uart:~$ \r\x1b[K\x1b[1;31m<err> imu: \xe7\x95\x8c fail\nstill red\x1b[0m\r\n\x1b]0;Zephyr\x07\x1b[2J\x1b[38;5;208mwarn\x1b[48;2;10;20;30m!\x1b[0m\r\n";
        for chunk_size in [1, 2, 3, 5, 7, 13, sample.len()] {
            let mut decoder = LineDecoder::default();
            let mut ring = LineRing::default();
            for chunk in sample.chunks(chunk_size) {
                decoder.feed(chunk, &mut ring);
            }
            decoder.finish(&mut ring);
            let lines: Vec<&str> = ring.entries.iter().map(|(_, _, s)| s.as_str()).collect();
            assert_eq!(
                lines,
                [
                    "\x1b[1;31m<err> imu: 界 fail\x1b[0m",
                    "\x1b[1;31mstill red\x1b[0m",
                    "\x1b[38;5;208mwarn\x1b[0;38;5;208;48;2;10;20;30m!\x1b[0m",
                ],
                "chunk_size={chunk_size}"
            );
        }
    }

    #[test]
    fn line_decoder_updates_carriage_return_progress_in_place() {
        let mut decoder = LineDecoder::default();
        let mut ring = LineRing::default();
        decoder.feed(b"Flashing 10%", &mut ring);
        assert_eq!(ring.entries.len(), 1);
        assert_eq!(ring.entries[0].2, "Flashing 10%");
        let first_id = ring.entries[0].0;
        decoder.feed(b"\rFlashing 100%\r\nDone\n", &mut ring);
        assert_eq!(ring.entries.len(), 2);
        assert_eq!(ring.entries[0].0, first_id);
        assert_eq!(ring.entries[0].2, "Flashing 100%");
        assert_eq!(ring.entries[1].2, "Done");
    }

    #[test]
    fn polling_snapshots_retains_the_last_500_lines_and_their_ids() {
        let manager = SerialConsoleManager::default();
        for i in 0..MAX_LINES + 7 {
            manager.record(i.to_string());
        }
        let snapshot = manager.snapshot(Vec::new());
        assert_eq!(snapshot.lines.len(), MAX_LINES);
        assert_eq!(snapshot.lines[0], (7, "7".into()));
        assert_eq!(snapshot.lines.last().unwrap(), &(506, "506".into()));
        assert_eq!(manager.snapshot(Vec::new()), snapshot);
    }

    #[test]
    fn stopped_poll_lists_provisioning_choices_without_attempting_to_open_them() {
        let mut manager = SerialConsoleManager::default();
        let ports = vec![
            describe_port("A".into(), Some((0x1209, 0x7690, None))),
            describe_port("B".into(), Some((0x10c4, 0xea60, None))),
        ];
        let snapshot = manager.poll_ports(Some(ports), Instant::now(), |_, _, _| panic!("stopped"));
        assert_eq!(snapshot.ports[0].kind, SlimeNrfReceiver);
        assert_eq!(snapshot.ports[1].kind, EspBridge);
        assert!(snapshot.selection.is_none() && snapshot.opened_port.is_none());
        assert!(snapshot.lines.is_empty() && manager.failed.is_none());
    }

    #[test]
    fn new_reader_replaces_previous_device_tail_without_reusing_ids() {
        let lines = Arc::new(Mutex::new(LineRing::default()));
        lines
            .lock()
            .unwrap()
            .push("previous device acknowledged Wi-Fi".into());
        let reader = spawn_reader(
            &b"new device ready\n"[..],
            Arc::new(AtomicBool::new(false)),
            Arc::clone(&lines),
        )
        .unwrap();
        assert_eq!(
            reader.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        let ring = lines.lock().unwrap();
        assert_eq!(ring.entries.len(), 1);
        assert_eq!(ring.entries[0].0, 1);
        assert_eq!(ring.entries[0].2, "new device ready");
    }

    fn tracker() -> SerialPortInfo {
        describe_port("COM4".into(), Some((0x1209, 0x7692, None)))
    }

    fn pipe_port(info: &SerialPortInfo, lines: &Arc<Mutex<LineRing>>) -> OpenPort {
        let (input, writer) = io::pipe().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        OpenPort {
            info: info.clone(),
            writer: Box::new(writer),
            reader: spawn_reader(input, Arc::clone(&stop), Arc::clone(lines)).unwrap(),
            stop,
        }
    }

    #[test]
    fn reader_failure_retries_the_same_auto_device_without_observing_unplug() {
        let mut manager = SerialConsoleManager::default();
        manager.baud = Some(115200);
        let reader = thread::spawn(|| Err(io::Error::from_raw_os_error(22)));
        while !reader.is_finished() {
            thread::yield_now();
        }
        manager.opened = Some(OpenPort {
            info: tracker(),
            writer: Box::new(io::sink()),
            stop: Arc::new(AtomicBool::new(false)),
            reader,
        });
        let ports = || {
            Some(vec![
                describe_port("COM30".into(), Some((0x1209, 0x7690, None))),
                tracker(),
                describe_port("COM5".into(), Some((0x1209, 0x7690, None))),
            ])
        };
        let now = Instant::now();
        let lost = manager.poll_ports(ports(), now, |_, _, _| panic!("reopened too soon"));
        assert!(lost.opened_port.is_none() && lost.reconnecting);
        assert!(lost.lines.is_empty());
        assert!(manager.send_raw_command("COM4", "reboot").is_err());
        assert!(manager.send_command("COM4", "reboot").is_err());

        let retry = now + RECONNECT_INTERVAL;
        let waiting = manager.poll_ports(ports(), retry, |port, _, _| {
            assert_eq!(port, &tracker());
            Err(io::Error::from(io::ErrorKind::NotFound).into())
        });
        assert!(waiting.reconnecting && waiting.lines.is_empty());
        manager.poll_ports(ports(), retry + RECONNECT_INTERVAL / 2, |_, _, _| {
            panic!("no cooldown")
        });
        let connected =
            manager.poll_ports(ports(), retry + RECONNECT_INTERVAL, |port, baud, lines| {
                assert_eq!(baud, 115200);
                Ok(pipe_port(port, lines))
            });
        assert_eq!(connected.opened_port, Some(tracker()));
        assert!(!connected.reconnecting && connected.selection.is_none());
    }

    #[test]
    fn vanished_tracker_ignores_reused_port_and_times_out_to_passive_discovery() {
        let mut manager = SerialConsoleManager::default();
        manager.baud = Some(115200);
        manager.selection = Some("COM4".into());
        manager.opened = Some(pipe_port(&tracker(), &manager.lines));
        let now = Instant::now();
        let lost = manager.poll_ports(Some(vec![]), now, OpenPort::open);
        assert!(lost.opened_port.is_none() && lost.reconnecting);
        let receiver = describe_port("COM4".into(), Some((0x1209, 0x7690, None)));
        let waiting =
            manager.poll_ports(Some(vec![receiver]), now + RECONNECT_INTERVAL, |_, _, _| {
                panic!("wrong PID")
            });
        assert!(waiting.reconnecting);
        let deadline = now + RECONNECT_WINDOW;
        let expired = manager.poll_ports(None, deadline, OpenPort::open);
        assert!(!expired.reconnecting && expired.opened_port.is_none());
        assert_eq!(expired.selection.as_deref(), Some("COM4"));
        assert!(expired.lines[0].1.contains("cannot reconnect COM4"));
        assert!(manager.baud.is_none());
        let passive = manager.poll_ports(
            Some(vec![tracker()]),
            deadline + RECONNECT_INTERVAL,
            OpenPort::open,
        );
        assert_eq!(passive.lines, expired.lines);
        assert!(passive.opened_port.is_none());
    }

    #[test]
    fn permanent_reopen_error_stops_auto_and_reports_the_cause_once() {
        let mut manager = SerialConsoleManager::default();
        manager.baud = Some(115200);
        manager.opened = Some(pipe_port(&tracker(), &manager.lines));
        let now = Instant::now();
        manager.poll_ports(Some(vec![]), now, OpenPort::open);
        let failed = manager.poll_ports(
            Some(vec![tracker()]),
            now + RECONNECT_INTERVAL,
            |_, _, _| {
                Err(serialport::Error::new(
                    serialport::ErrorKind::InvalidInput,
                    "unsupported baud",
                ))
            },
        );
        assert!(manager.baud.is_none() && !failed.reconnecting);
        assert_eq!(failed.lines.len(), 1);
        assert!(failed.lines[0].1.contains("unsupported baud"));
        let next = manager.poll_ports(
            Some(vec![tracker()]),
            now + RECONNECT_INTERVAL * 2,
            OpenPort::open,
        );
        assert_eq!(next.lines, failed.lines);
    }

    #[test]
    fn stop_and_lease_expiration_cancel_recovery() {
        for expire in [false, true] {
            let mut manager = SerialConsoleManager::default();
            manager.baud = Some(115200);
            manager.selection = Some("COM4".into());
            manager.opened = Some(pipe_port(&tracker(), &manager.lines));
            let now = Instant::now();
            let lost = manager.poll_ports(Some(vec![]), now, OpenPort::open);
            assert!(lost.reconnecting);
            if expire {
                manager.lease_deadline = Some(now + RECONNECT_INTERVAL);
            } else {
                manager.stop();
            }
            let stopped = manager.poll_ports(
                Some(vec![tracker()]),
                now + RECONNECT_INTERVAL,
                |_, _, _| panic!("cancelled"),
            );
            assert!(stopped.opened_port.is_none() && !stopped.reconnecting);
            assert!(stopped.selection.is_none() && manager.baud.is_none());
        }
    }

    #[test]
    fn auto_waits_for_a_single_recognized_port_and_keeps_it_on_hotplug() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        let other = || describe_port("COM5".into(), None);
        let receiver = || describe_port("COM30".into(), Some((0x1209, 0x7690, None)));
        for ports in [
            vec![],
            vec![other()],
            vec![receiver(), tracker()],
            vec![tracker(), other()],
        ] {
            let idle = manager
                .start_ports(None, 115200, Ok(ports.clone()), |_, _, _| {
                    panic!("unexpected open")
                })
                .unwrap();
            assert_eq!(idle.ports, ports);
            assert!(idle.opened_port.is_none() && !idle.reconnecting && idle.lines.is_empty());
            let polled = manager.poll_ports(Some(ports), now, |_, _, _| panic!("unexpected open"));
            assert_eq!(polled, idle);
        }
        let connected = manager.poll_ports(Some(vec![tracker()]), now, |port, baud, lines| {
            assert_eq!(baud, 115200);
            Ok(pipe_port(port, lines))
        });
        assert_eq!(connected.opened_port, Some(tracker()));
        let retained = manager.poll_ports(Some(vec![receiver(), tracker()]), now, |_, _, _| {
            panic!("already connected")
        });
        assert_eq!(retained.opened_port, Some(tracker()));
    }

    #[test]
    fn manual_selection_opens_any_listed_port_and_auto_waits_again() {
        let mut manager = SerialConsoleManager::default();
        let other = || describe_port("COM5".into(), None);
        let ports = || Ok(vec![tracker(), other()]);
        for port in [other(), tracker()] {
            let manual = manager
                .start_ports(Some(&port.id), 115200, ports(), |info, _, lines| {
                    Ok(pipe_port(info, lines))
                })
                .unwrap();
            assert_eq!(manual.opened_port, Some(port));
            let auto = manager
                .start_ports(None, 115200, ports(), |_, _, _| panic!("ambiguous"))
                .unwrap();
            assert!(auto.selection.is_none() && auto.opened_port.is_none() && !auto.reconnecting);
        }
    }

    #[test]
    fn auto_preflight_does_not_use_an_esp_bridge_among_multiple_ports_for_1200_baud() {
        let mut manager = SerialConsoleManager::default();
        let esp = describe_port("COM30".into(), Some((0x10c4, 0xea60, None)));
        let connected = manager
            .start_ports(None, 1200, Ok(vec![esp.clone()]), |info, _, lines| {
                Ok(pipe_port(info, lines))
            })
            .unwrap();
        assert_eq!(connected.opened_port, Some(esp.clone()));
        let result = manager.start_ports(None, 1200, Ok(vec![esp, tracker()]), |_, _, _| {
            panic!("unsafe")
        });
        assert!(result.unwrap_err().contains("1200"));
        assert_eq!(
            manager.snapshot(Vec::new()).opened_port,
            connected.opened_port
        );
    }

    #[test]
    fn failed_open_waits_for_unplug_or_manual_retry() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        let busy = |_: &SerialPortInfo, _: u32, _: &Arc<Mutex<LineRing>>| {
            Err(io::Error::from(io::ErrorKind::PermissionDenied).into())
        };
        let failed = manager
            .start_ports(None, 115200, Ok(vec![tracker()]), busy)
            .unwrap();
        assert!(failed.opened_port.is_none());
        assert_eq!(failed.lines.len(), 1);
        assert!(failed.lines[0].1.contains("cannot open COM4"));
        for ports in [
            vec![tracker(), describe_port("COM5".into(), None)],
            vec![tracker()],
        ] {
            let waiting =
                manager.poll_ports(Some(ports), now, |_, _, _| panic!("still plugged in"));
            assert_eq!(waiting.lines, failed.lines);
        }
        manager.poll_ports(Some(vec![]), now, |_, _, _| panic!("unplugged"));
        let retried = manager.poll_ports(Some(vec![tracker()]), now, busy);
        assert_eq!(retried.lines.len(), 2);
        assert!(manager.send_command("COM4", "dfu").is_err());
        assert!(manager.set_wifi("COM4", "network", "password").is_err());
        let manual = manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(vec![tracker()]),
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        assert_eq!(manual.opened_port, Some(tracker()));
    }

    #[test]
    fn wscan_parses_legacy_and_quoted_formats_dedups_and_handles_failure() {
        let mut ring = LineRing::default();
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Idle);

        // Legacy unquoted format with duplicate SSIDs
        ring.push("[WSCAN] Scanning for WiFi networks...".into());
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Scanning);
        ring.push("[WSCAN] Found 3 networks:".into());
        ring.push("[WSCAN] 0:    09    MyNetwork    (-70)    PASS".into());
        ring.push("[WSCAN] 1:    04    Open    (-60)    OPEN".into());
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Scanning);
        ring.push("[WSCAN] 2:    09    MyNetwork    (-45)    WPA2_PSK".into());
        let snap = ring.wifi_scan.snapshot();
        assert_eq!(snap.status, WifiScanStatus::Results);
        assert_eq!(
            snap.networks,
            vec![
                WifiScanNetwork {
                    ssid: "MyNetwork".into(),
                    rssi: -45,
                    auth_mode: WifiAuthMode::Wpa2Psk,
                },
                WifiScanNetwork {
                    ssid: "Open".into(),
                    rssi: -60,
                    auth_mode: WifiAuthMode::Open,
                },
            ]
        );

        // Newer quoted format with apostrophes and dBm suffix
        ring.push("[WSCAN] Scanning for WiFi networks...".into());
        ring.push("[WSCAN] Found 2 networks:".into());
        ring.push("[WSCAN] 0:\t09\t'MyNetwork'\t(-45 dBm)\tWPA2_PSK".into());
        ring.push("[WSCAN] 1:\t15\t'Futura's Slimes'\t(-85 dBm)\tOPEN".into());
        let snap = ring.wifi_scan.snapshot();
        assert_eq!(snap.status, WifiScanStatus::Results);
        assert_eq!(snap.networks.len(), 2);
        assert_eq!(snap.networks[0].ssid, "MyNetwork");
        assert_eq!(snap.networks[1].ssid, "Futura's Slimes");
        assert_eq!(snap.networks[1].rssi, -85);
        assert_eq!(snap.networks[1].auth_mode, WifiAuthMode::Open);

        // Zero networks
        ring.push("[WSCAN] Scanning for WiFi networks...".into());
        ring.push("[WSCAN] Found 0 networks:".into());
        let snap = ring.wifi_scan.snapshot();
        assert_eq!(snap.status, WifiScanStatus::Results);
        assert!(snap.networks.is_empty());

        // Scan failure
        ring.push("[WSCAN] Scanning for WiFi networks...".into());
        ring.push("[WSCAN] Scan failed!".into());
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Failed);
    }

    #[test]
    fn remote_lease_renews_and_expires_after_fifteen_seconds() {
        let mut manager = SerialConsoleManager::default();
        let t0 = Instant::now();
        assert!(!manager.renew_remote_lease_at(t0));

        manager.baud = Some(115200);
        manager.selection = Some("COM9".into());
        assert!(manager.renew_remote_lease_at(t0));
        assert!(!manager.expire_lease_if_needed(t0 + Duration::from_secs(14)));
        assert_eq!(manager.baud, Some(115200));

        // Renewing extends the deadline by another 15s
        let t1 = t0 + Duration::from_secs(10);
        assert!(manager.renew_remote_lease_at(t1));
        assert!(!manager.expire_lease_if_needed(t0 + Duration::from_secs(20)));
        assert_eq!(manager.baud, Some(115200));

        // Past the renewed 15s deadline, the session is stopped and cleared
        assert!(manager.expire_lease_if_needed(t1 + REMOTE_LEASE_DURATION));
        assert!(manager.baud.is_none());
        assert!(manager.selection.is_none());
        assert!(manager.lease_deadline.is_none());
    }

    #[test]
    fn disconnect_releases_session_while_preserving_retained_lines() {
        let mut manager = SerialConsoleManager::default();
        manager.baud = Some(115200);
        manager.selection = Some("COM4".into());
        manager.opened = Some(pipe_port(&tracker(), &manager.lines));
        manager.reap(Instant::now(), Some(&[]));
        assert!(manager.recovery.is_some());
        manager
            .lines
            .lock()
            .unwrap()
            .push("retained console line".into());

        let snap = manager.disconnect();
        assert!(snap.opened_port.is_none() && !snap.reconnecting);
        assert!(snap.selection.is_none());
        assert!(manager.baud.is_none());
        assert_eq!(snap.lines.len(), 1);
        assert_eq!(snap.lines[0].1, "retained console line");
    }

    #[test]
    fn send_raw_command_validates_input_and_open_port() {
        let mut manager = SerialConsoleManager::default();
        assert!(manager.send_raw_command("COM9", "   ").is_err());
        assert!(manager.send_raw_command("COM9", "GET\nINFO").is_err());
        assert!(manager.send_raw_command("COM9", "GET\0INFO").is_err());
        assert!(manager.send_raw_command("COM9", "GET INFO").is_err());
    }

    #[test]
    fn record_sent_command_echoes_wire_command_and_tracks_wifi_scan() {
        let mut ring = LineRing::default();
        let wire = encode_command(SerialDeviceKind::SlimeNrfReceiver, "get-info").unwrap();
        record_sent_command(&mut ring, wire.trim_end_matches(['\r', '\n']), false);
        assert_eq!(ring.entries.len(), 1);
        assert_eq!(ring.entries[0].2, "> info");
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Idle);

        let scan_wire = encode_command(SerialDeviceKind::EspBridge, "wifi-scan").unwrap();
        record_sent_command(&mut ring, scan_wire.trim_end_matches(['\r', '\n']), true);
        assert_eq!(ring.entries[1].2, "> GET WIFISCAN");
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Scanning);
    }
}
