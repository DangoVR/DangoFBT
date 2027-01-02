//! USB console discovery, line streaming, and device-specific provisioning commands.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_protocol::serial_ota::SerialCommand;
pub use dangofbt_protocol::serial_ota::SerialDeviceKind;
use serialport::{SerialPort, SerialPortType};

const IO_TIMEOUT: Duration = Duration::from_millis(100);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(1);
const RECONNECT_WINDOW: Duration = Duration::from_secs(12);
const MAX_LINES: usize = 2000;
const MAX_RETAINED_PORTS: usize = 16;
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
    pub serial_number: Option<String>,
    pub product: Option<String>,
    pub kind: SerialDeviceKind,
    pub commands: Vec<&'static str>,
}

/// Desktop console adapter for locally connected receiver control routes.
#[cfg(feature = "slimenrf")]
#[derive(Debug)]
pub struct SerialReceiverConsole(pub Arc<dangofbt_transport_slimenrf::ReceiverControlRoutes>);

impl SerialPortInfo {
    #[cfg(any(feature = "slimenrf", test))]
    pub(crate) fn matches_receiver(&self, serial: &str) -> bool {
        self.serial_number
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case(serial.trim()))
            && self.vid.zip(self.pid).is_some_and(|(vid, pid)| {
                SerialDeviceKind::matches_receiver(vid, pid, self.product.as_deref())
            })
    }

    fn same_usb_identity(&self, other: &Self) -> bool {
        self.vid.is_some()
            && self.vid == other.vid
            && self.pid == other.pid
            && self
                .serial_number
                .as_deref()
                .zip(other.serial_number.as_deref())
                .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
    }

    fn same_device(&self, other: &Self) -> bool {
        if self.id != other.id || self.vid != other.vid || self.pid != other.pid {
            return false;
        }
        match (
            self.serial_number.as_deref(),
            other.serial_number.as_deref(),
        ) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => true,
        }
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

/// Origin classification for one line in a serial console ring.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SerialLineKind {
    #[default]
    Device,
    Command,
    System,
}

impl SerialLineKind {
    /// Returns the wire-format line kind string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Device => "device",
            Self::Command => "command",
            Self::System => "system",
        }
    }
}

/// Structured lifecycle or transport event emitted into a port's log stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SerialSystemEvent {
    Connected { port_id: String, baud: u32 },
    Reconnected { port_id: String, baud: u32 },
    Disconnected,
    ConnectionLost { reason: String },
    ReconnectFailed { port_id: String, reason: String },
    OpenFailed { port_id: String, reason: String },
    ScanFailed { reason: String },
    PausedForTool,
    ResumedAfterTool { port_id: String, baud: u32 },
}

impl SerialSystemEvent {
    /// Returns the wire-format event identifier.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Connected { .. } => "connected",
            Self::Reconnected { .. } => "reconnected",
            Self::Disconnected => "disconnected",
            Self::ConnectionLost { .. } => "connection_lost",
            Self::ReconnectFailed { .. } => "reconnect_failed",
            Self::OpenFailed { .. } => "open_failed",
            Self::ScanFailed { .. } => "scan_failed",
            Self::PausedForTool => "paused_for_tool",
            Self::ResumedAfterTool { .. } => "resumed_after_tool",
        }
    }

    /// Returns a human-readable plain-text fallback for logs, search, and headless callers.
    #[must_use]
    pub fn fallback_text(&self) -> String {
        match self {
            Self::Connected { port_id, baud } => format!("Connected to {port_id} ({baud} baud)"),
            Self::Reconnected { port_id, baud } => {
                format!("Reconnected to {port_id} ({baud} baud)")
            }
            Self::Disconnected => "Disconnected".into(),
            Self::ConnectionLost { reason } => {
                format!("Connection lost ({reason}); reconnecting...")
            }
            Self::ReconnectFailed { port_id, reason } => {
                format!("cannot reconnect {port_id}: {reason}")
            }
            Self::OpenFailed { port_id, reason } => format!("cannot open {port_id}: {reason}"),
            Self::ScanFailed { reason } => format!("cannot enumerate serial ports: {reason}"),
            Self::PausedForTool => "Paused while another tool uses the serial port".into(),
            Self::ResumedAfterTool { port_id, baud } => {
                format!("Resumed connection to {port_id} ({baud} baud)")
            }
        }
    }
}

/// One retained line in a port's serial console ring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialLineEntry {
    pub id: u64,
    pub time_ms: u64,
    pub kind: SerialLineKind,
    pub text: String,
    pub event: Option<SerialSystemEvent>,
}

/// Current device list, requested and actual port, and the retained console tail for the viewed port.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SerialConsoleSnapshot {
    pub ports: Vec<SerialPortInfo>,
    /// Unplugged ports that still have retained logs in memory.
    pub offline_logged_ports: Vec<SerialPortInfo>,
    /// Retained line count per port ID across both online and offline ports.
    pub port_log_counts: BTreeMap<String, usize>,
    /// `None` means automatic selection, even when a device is open.
    pub selection: Option<String>,
    /// Port whose retained logs are currently surfaced in `lines`, even when disconnected.
    pub viewed_port: Option<String>,
    pub opened_port: Option<SerialPortInfo>,
    pub reconnecting: bool,
    pub lines_revision: u64,
    pub line_count: usize,
    pub lines: Vec<SerialLineEntry>,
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

fn clean_serial_number(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    // Windows synthesizes composite instance IDs containing '&' when a USB device lacks iSerialNumber.
    if trimmed.is_empty() || trimmed.contains('&') {
        return None;
    }
    Some(trimmed.to_owned())
}

fn describe_port(
    id: String,
    usb: Option<(u16, u16, Option<&str>, Option<&str>)>,
) -> SerialPortInfo {
    let (vid, pid, serial_number, product_clean, kind, label) =
        if let Some((vid, pid, product, serial_number)) = usb {
            let cleaned_product = product.and_then(|value| product_name(value, &id));
            let kind = SerialDeviceKind::from_usb_product(vid, pid, cleaned_product);
            let name = cleaned_product.unwrap_or(match kind {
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
            (
                Some(vid),
                Some(pid),
                clean_serial_number(serial_number),
                cleaned_product.map(str::to_owned),
                kind,
                label,
            )
        } else {
            (None, None, None, None, SerialDeviceKind::Other, id.clone())
        };
    SerialPortInfo {
        id,
        label,
        vid,
        pid,
        serial_number,
        product: product_clean,
        kind,
        commands: commands(kind).iter().map(|&(name, _)| name).collect(),
    }
}

const SLIMENRF_RAW_DATA_CDC_INTERFACE: &str = "SlimeNRF Raw Data CDC";

pub(crate) fn is_data_collect_port(
    usb: &serialport::UsbPortInfo,
    interface_description: Option<&str>,
) -> bool {
    interface_description.map(str::trim) == Some(SLIMENRF_RAW_DATA_CDC_INTERFACE)
        && SerialDeviceKind::matches_receiver(usb.vid, usb.pid, usb.product.as_deref())
}

pub(crate) fn resolve_usb_interfaces(
    ports: &mut [serialport::SerialPortInfo],
) -> Vec<Option<String>> {
    #[cfg(windows)]
    {
        crate::windows_serial::resolve_usb_metadata(ports)
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux_serial::resolve_usb_interfaces(ports)
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos_serial::resolve_usb_interfaces(ports)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        vec![None; ports.len()]
    }
}

fn collect_ports(
    raw_ports: Vec<serialport::SerialPortInfo>,
    interface_descriptions: &[Option<String>],
) -> Vec<SerialPortInfo> {
    let mut ports: Vec<SerialPortInfo> = raw_ports
        .into_iter()
        .enumerate()
        .filter_map(|(idx, port)| {
            let interface_desc = interface_descriptions
                .get(idx)
                .and_then(|desc| desc.as_deref());
            match port.port_type {
                SerialPortType::UsbPort(usb) => {
                    if is_data_collect_port(&usb, interface_desc) {
                        return None;
                    }
                    Some(describe_port(
                        port.port_name,
                        Some((
                            usb.vid,
                            usb.pid,
                            usb.product.as_deref(),
                            usb.serial_number.as_deref(),
                        )),
                    ))
                }
                _ => Some(describe_port(port.port_name, None)),
            }
        })
        .collect();
    ports.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    ports
}

fn scan_ports() -> serialport::Result<Vec<SerialPortInfo>> {
    let mut ports = serialport::available_ports()?;
    let interfaces = resolve_usb_interfaces(&mut ports);
    Ok(collect_ports(ports, &interfaces))
}

/// Lists serial ports without opening them, surfacing OS discovery errors.
///
/// # Errors
/// Returns a formatted error message when OS serial port enumeration fails.
pub fn try_enumerate_serial_ports() -> Result<Vec<SerialPortInfo>, String> {
    scan_ports().map_err(|err| format!("cannot enumerate serial ports: {err}"))
}

/// Lists serial ports and Open DFU bootloaders from a single OS serial scan.
///
/// # Errors
/// Returns a formatted error message when OS serial port enumeration fails.
#[cfg(feature = "opendfu")]
pub fn try_enumerate_serial_and_opendfu_ports() -> Result<
    (
        Vec<SerialPortInfo>,
        Vec<crate::firmware::opendfu::OpenDfuPort>,
    ),
    String,
> {
    let mut ports = serialport::available_ports()
        .map_err(|err| format!("cannot enumerate serial ports: {err}"))?;
    let interfaces = resolve_usb_interfaces(&mut ports);
    let opendfu = crate::firmware::opendfu::discover_from_scanned(&ports, &interfaces);
    Ok((collect_ports(ports, &interfaces), opendfu))
}

/// Lists serial ports without opening them. Returns an empty list if discovery is unavailable.
pub fn enumerate_serial_ports() -> Vec<SerialPortInfo> {
    try_enumerate_serial_ports().unwrap_or_default()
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

pub(crate) fn open_port(
    info: &SerialPortInfo,
    baud: u32,
) -> serialport::Result<Box<dyn SerialPort>> {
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

pub(crate) fn strip_ansi_csi(line: &str) -> std::borrow::Cow<'_, str> {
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

#[derive(Debug)]
struct LineRing {
    next_id: Arc<AtomicU64>,
    global_revision: Arc<AtomicU64>,
    entries: VecDeque<SerialLineEntry>,
    wifi_scan: WifiScanTracker,
}

impl Default for LineRing {
    fn default() -> Self {
        Self::with_counters(Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)))
    }
}

impl LineRing {
    fn with_counters(next_id: Arc<AtomicU64>, global_revision: Arc<AtomicU64>) -> Self {
        Self {
            next_id,
            global_revision,
            entries: VecDeque::new(),
            wifi_scan: WifiScanTracker::default(),
        }
    }

    fn bump_revision(&self) {
        self.global_revision.fetch_add(1, Ordering::Relaxed);
    }

    fn push_entry(
        &mut self,
        kind: SerialLineKind,
        text: String,
        event: Option<SerialSystemEvent>,
    ) -> u64 {
        if kind == SerialLineKind::Device {
            self.wifi_scan.observe_line(&text);
        }
        if self.entries.len() == MAX_LINES {
            self.entries.pop_front();
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.entries.push_back(SerialLineEntry {
            id,
            time_ms: now_epoch_ms(),
            kind,
            text,
            event,
        });
        self.bump_revision();
        id
    }

    fn push(&mut self, text: String) -> u64 {
        self.push_entry(SerialLineKind::Device, text, None)
    }

    fn push_command(&mut self, command_line: &str, starts_wifi_scan: bool) -> u64 {
        let id = self.push_entry(SerialLineKind::Command, format!("> {command_line}"), None);
        if starts_wifi_scan {
            self.wifi_scan.begin_scan();
        }
        id
    }

    fn push_system(&mut self, event: SerialSystemEvent) -> u64 {
        let text = event.fallback_text();
        self.push_entry(SerialLineKind::System, text, Some(event))
    }

    fn update_or_push(&mut self, id: Option<u64>, text: String) -> u64 {
        self.wifi_scan.observe_line(&text);
        if let Some(id) = id
            && let Some(entry) = self
                .entries
                .iter_mut()
                .rev()
                .find(|entry| entry.id == id && entry.kind == SerialLineKind::Device)
        {
            entry.time_ms = now_epoch_ms();
            entry.text = text;
            self.bump_revision();
            return id;
        }
        self.push(text)
    }

    fn reset_wifi_scan(&mut self) {
        self.wifi_scan.reset();
    }

    fn clear_all(&mut self) {
        if !self.entries.is_empty() || self.wifi_scan.status != WifiScanStatus::Idle {
            self.entries.clear();
            self.wifi_scan.reset();
            self.bump_revision();
        }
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
    // Reset only the transient Wi-Fi scan parser so per-port console history stays intact across reconnects.
    lines
        .lock()
        .expect("serial line ring poisoned")
        .reset_wifi_scan();
    thread::Builder::new()
        .name("serial-console".into())
        .spawn(move || read_lines(input, &stop, &lines))
}

struct OpenPort {
    info: SerialPortInfo,
    ring: Arc<Mutex<LineRing>>,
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
            ring: Arc::clone(lines),
            writer,
            stop,
            reader,
        })
    }

    fn close(self) -> (SerialPortInfo, Arc<Mutex<LineRing>>, io::Result<()>) {
        self.stop.store(true, Ordering::Relaxed);
        drop(self.writer);
        let result = self
            .reader
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("serial reader panicked")));
        (self.info, self.ring, result)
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
    fn find_candidate<'a>(&self, ports: &'a [SerialPortInfo]) -> Option<&'a SerialPortInfo> {
        if let Some(exact) = ports.iter().find(|port| port.same_device(&self.target)) {
            return Some(exact);
        }
        if self.target.serial_number.is_some() {
            let mut matches = ports
                .iter()
                .filter(|port| port.same_usb_identity(&self.target));
            let first = matches.next()?;
            if matches.next().is_none() {
                return Some(first);
            }
        }
        None
    }

    fn due_candidate<'a>(
        &mut self,
        now: Instant,
        ports: &'a [SerialPortInfo],
    ) -> Result<Option<&'a SerialPortInfo>, String> {
        if now >= self.deadline {
            return Err(self.reason.clone());
        }
        if now < self.retry_at {
            return Ok(None);
        }
        let Some(port) = self.find_candidate(ports) else {
            return Ok(None);
        };
        self.retry_at = now + RECONNECT_INTERVAL;
        Ok(Some(port))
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

#[derive(Debug)]
struct PortHistory {
    info: SerialPortInfo,
    ring: Arc<Mutex<LineRing>>,
    last_touched: Instant,
}

/// Discovers system ports passively, owns at most one active console session,
/// and retains bounded per-port log history across port switches, disconnects, and reconnects.
#[derive(Debug)]
pub struct SerialConsoleManager {
    baud: Option<u32>,
    selection: Option<String>,
    viewed_port: Option<String>,
    opened: Option<OpenPort>,
    recovery: Option<Recovery>,
    // A manual start or disappearance from enumeration makes a failed port eligible again.
    failed: Option<SerialPortInfo>,
    scan_error: Option<String>,
    lease_deadline: Option<Instant>,
    next_id: Arc<AtomicU64>,
    global_revision: Arc<AtomicU64>,
    histories: HashMap<String, PortHistory>,
    system_ring: Arc<Mutex<LineRing>>,
}

impl Default for SerialConsoleManager {
    fn default() -> Self {
        let next_id = Arc::new(AtomicU64::new(0));
        let global_revision = Arc::new(AtomicU64::new(0));
        let system_ring = Arc::new(Mutex::new(LineRing::with_counters(
            Arc::clone(&next_id),
            Arc::clone(&global_revision),
        )));
        Self {
            baud: None,
            selection: None,
            viewed_port: None,
            opened: None,
            recovery: None,
            failed: None,
            scan_error: None,
            lease_deadline: None,
            next_id,
            global_revision,
            histories: HashMap::new(),
            system_ring,
        }
    }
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
        self.start_ports(selection, baud, ports, false, OpenPort::open)
    }

    /// Reopens a console after an external tool (such as Wi-Fi provisioning) finishes,
    /// appending a resumed lifecycle entry instead of a generic connect line.
    pub fn resume_after_tool(
        &mut self,
        selection: Option<&str>,
        baud: u32,
    ) -> Result<SerialConsoleSnapshot, String> {
        let ports = self.discover();
        self.start_ports(selection, baud, ports, true, OpenPort::open)
    }

    fn start_ports(
        &mut self,
        selection: Option<&str>,
        baud: u32,
        ports: Result<Vec<SerialPortInfo>, String>,
        resumed_after_tool: bool,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> Result<SerialConsoleSnapshot, String> {
        let now = Instant::now();
        if let Ok(list) = &ports {
            self.refresh_history_metadata(list);
        }
        let initial = console_candidate(ports.as_deref().unwrap_or_default(), selection);
        // Reject unsafe settings before disturbing a running session, including idle Auto.
        open_lines(
            initial.map_or(SerialDeviceKind::Other, |port| port.kind),
            baud,
        )?;
        if self.baud != Some(baud) {
            self.close_port(true);
        }
        self.baud = Some(baud);
        self.selection = selection.map(str::to_owned);
        self.reap(now, None);
        self.recovery = None;
        self.failed = None;
        if let Err(err) = ports {
            if let Some(id) = selection {
                self.set_viewed_port(Some(id.to_owned()));
                self.close_port(true);
                return Err(err);
            }
            return Ok(self.snapshot(Vec::new(), true));
        }
        if let Some(id) = selection {
            self.set_viewed_port(Some(id.to_owned()));
        } else if initial.is_none() {
            self.set_viewed_port(None);
        }
        let result = self.reconcile(initial, baud, now, resumed_after_tool, open);
        if let Some(id) = selection {
            result?;
            if self.opened.is_none() {
                return Err(format!("serial port {id} is not available"));
            }
        }
        Ok(self.snapshot(ports?, true))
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
        self.poll_ports(ports, Instant::now(), true, OpenPort::open)
    }

    /// Reconciles hotplug and reconnect state like [`Self::poll`], but omits the `lines` payload
    /// for lightweight background status polling while the console page is not visible.
    pub fn poll_status(&mut self) -> SerialConsoleSnapshot {
        let ports = self.discover().ok();
        self.poll_ports(ports, Instant::now(), false, OpenPort::open)
    }

    fn poll_ports(
        &mut self,
        ports: Option<Vec<SerialPortInfo>>,
        now: Instant,
        include_lines: bool,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> SerialConsoleSnapshot {
        if let Some(list) = &ports {
            self.refresh_history_metadata(list);
        }
        self.expire_lease_if_needed(now);
        self.reap(now, ports.as_deref());
        if let Some(baud) = self.baud {
            if self.opened.is_some() {
                // A handle that dies before the next poll must not restart the retry window.
                if self.recovery.as_ref().is_some_and(|r| now >= r.retry_at) {
                    self.recovery = None;
                }
            } else if self.recovery.is_some() {
                let candidate = {
                    let recovery = self.recovery.as_mut().expect("checked Some");
                    recovery
                        .due_candidate(now, ports.as_deref().unwrap_or_default())
                        .map(|port| port.cloned())
                };
                match candidate {
                    Ok(Some(port)) => {
                        let old_id = self
                            .recovery
                            .as_ref()
                            .expect("checked Some")
                            .target
                            .id
                            .clone();
                        let ring = self.migrate_or_ensure_port_ring(&old_id, &port, now);
                        match open(&port, baud, &ring) {
                            Ok(opened) => {
                                self.set_viewed_port(Some(opened.info.id.clone()));
                                ring.lock().expect("serial line ring poisoned").push_system(
                                    SerialSystemEvent::Reconnected {
                                        port_id: opened.info.id.clone(),
                                        baud,
                                    },
                                );
                                self.opened = Some(opened);
                            }
                            Err(err) if err.kind() == serialport::ErrorKind::InvalidInput => {
                                let reason = err.to_string();
                                self.baud = None;
                                self.recovery = None;
                                self.set_viewed_port(Some(port.id.clone()));
                                ring.lock().expect("serial line ring poisoned").push_system(
                                    SerialSystemEvent::ReconnectFailed {
                                        port_id: port.id,
                                        reason,
                                    },
                                );
                            }
                            // The OS may enumerate a returning port before it accepts opens or DCB changes.
                            Err(err) => {
                                if let Some(recovery) = self.recovery.as_mut() {
                                    recovery.reason = err.description;
                                }
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(reason) => {
                        let target = self.recovery.take().expect("checked Some").target;
                        self.baud = None;
                        self.set_viewed_port(Some(target.id.clone()));
                        self.record_system_for_port(
                            &target,
                            now,
                            SerialSystemEvent::ReconnectFailed {
                                port_id: target.id.clone(),
                                reason,
                            },
                        );
                    }
                }
            } else if let Some(ports) = &ports {
                self.failed
                    .take_if(|failed| !ports.iter().any(|port| port.same_device(failed)));
                let candidate = console_candidate(ports, self.selection.as_deref());
                let _ = self.reconcile(candidate, baud, now, false, open);
            }
        }
        self.snapshot(ports.unwrap_or_default(), include_lines)
    }

    fn set_viewed_port(&mut self, next: Option<String>) {
        if self.viewed_port != next {
            self.viewed_port = next;
            self.global_revision.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn refresh_history_metadata(&mut self, ports: &[SerialPortInfo]) {
        for port in ports {
            if let Some(entry) = self.histories.get_mut(&port.id) {
                entry.info = port.clone();
            }
        }
    }

    fn ensure_port_ring(&mut self, info: &SerialPortInfo, now: Instant) -> Arc<Mutex<LineRing>> {
        if let Some(entry) = self.histories.get_mut(&info.id) {
            entry.info = info.clone();
            entry.last_touched = now;
            return Arc::clone(&entry.ring);
        }
        let ring = Arc::new(Mutex::new(LineRing::with_counters(
            Arc::clone(&self.next_id),
            Arc::clone(&self.global_revision),
        )));
        self.histories.insert(
            info.id.clone(),
            PortHistory {
                info: info.clone(),
                ring: Arc::clone(&ring),
                last_touched: now,
            },
        );
        self.evict_histories_if_needed();
        ring
    }

    fn migrate_or_ensure_port_ring(
        &mut self,
        old_id: &str,
        new_info: &SerialPortInfo,
        now: Instant,
    ) -> Arc<Mutex<LineRing>> {
        if old_id != new_info.id
            && !self.histories.contains_key(&new_info.id)
            && let Some(mut old) = self.histories.remove(old_id)
        {
            old.info = new_info.clone();
            old.last_touched = now;
            let ring = Arc::clone(&old.ring);
            self.histories.insert(new_info.id.clone(), old);
            if self.selection.as_deref() == Some(old_id) {
                self.selection = Some(new_info.id.clone());
            }
            if self.viewed_port.as_deref() == Some(old_id) {
                self.viewed_port = Some(new_info.id.clone());
            }
            self.global_revision.fetch_add(1, Ordering::Relaxed);
            return ring;
        }
        self.ensure_port_ring(new_info, now)
    }

    fn evict_histories_if_needed(&mut self) {
        while self.histories.len() > MAX_RETAINED_PORTS {
            let active_open = self.opened.as_ref().map(|o| o.info.id.as_str());
            let active_recovery = self.recovery.as_ref().map(|r| r.target.id.as_str());
            let viewed = self.viewed_port.as_deref();
            let candidate = self
                .histories
                .iter()
                .filter(|(id, _)| {
                    let id = id.as_str();
                    Some(id) != active_open && Some(id) != active_recovery && Some(id) != viewed
                })
                .min_by_key(|(_, entry)| entry.last_touched)
                .map(|(id, _)| id.clone());
            let Some(victim) = candidate else {
                break;
            };
            self.histories.remove(&victim);
        }
    }

    fn record_system_for_port(
        &mut self,
        info: &SerialPortInfo,
        now: Instant,
        event: SerialSystemEvent,
    ) {
        let ring = self.ensure_port_ring(info, now);
        ring.lock()
            .expect("serial line ring poisoned")
            .push_system(event);
    }

    fn discover(&mut self) -> Result<Vec<SerialPortInfo>, String> {
        match scan_ports() {
            Ok(ports) => {
                self.scan_error = None;
                Ok(ports)
            }
            Err(err) => {
                let reason = err.to_string();
                let formatted = format!("cannot enumerate serial ports: {reason}");
                if self.scan_error.as_ref() != Some(&formatted) {
                    self.system_ring
                        .lock()
                        .expect("serial line ring poisoned")
                        .push_system(SerialSystemEvent::ScanFailed { reason });
                    self.scan_error = Some(formatted.clone());
                }
                Err(formatted)
            }
        }
    }

    fn reconcile(
        &mut self,
        candidate: Option<&SerialPortInfo>,
        baud: u32,
        now: Instant,
        resumed_after_tool: bool,
        open: impl FnOnce(&SerialPortInfo, u32, &Arc<Mutex<LineRing>>) -> serialport::Result<OpenPort>,
    ) -> Result<(), String> {
        let Some(port) = candidate else {
            self.close_port(true);
            return Ok(());
        };
        if self
            .opened
            .as_ref()
            .is_some_and(|current| current.info.same_device(port))
        {
            self.set_viewed_port(Some(port.id.clone()));
            return Ok(());
        }
        self.close_port(true);
        if self
            .failed
            .as_ref()
            .is_some_and(|failed| failed.same_device(port))
        {
            return Ok(());
        }
        let ring = self.ensure_port_ring(port, now);
        self.set_viewed_port(Some(port.id.clone()));
        match open(port, baud, &ring) {
            Ok(opened) => {
                let event = if resumed_after_tool {
                    SerialSystemEvent::ResumedAfterTool {
                        port_id: opened.info.id.clone(),
                        baud,
                    }
                } else {
                    SerialSystemEvent::Connected {
                        port_id: opened.info.id.clone(),
                        baud,
                    }
                };
                ring.lock()
                    .expect("serial line ring poisoned")
                    .push_system(event);
                self.opened = Some(opened);
                Ok(())
            }
            Err(err) => {
                self.failed = Some(port.clone());
                let reason = err.to_string();
                let message = format!("cannot open {}: {reason}", port.id);
                ring.lock().expect("serial line ring poisoned").push_system(
                    SerialSystemEvent::OpenFailed {
                        port_id: port.id.clone(),
                        reason,
                    },
                );
                Err(message)
            }
        }
    }

    fn reap(&mut self, now: Instant, ports: Option<&[SerialPortInfo]>) {
        if let Some(open) = self.opened.take_if(|open| {
            open.reader.is_finished()
                || ports.is_some_and(|ports| !ports.iter().any(|p| p.same_device(&open.info)))
        }) {
            let (target, ring, result) = open.close();
            self.set_viewed_port(Some(target.id.clone()));
            let reason = result
                .err()
                .map_or_else(|| "port disappeared".into(), |err| err.to_string());
            ring.lock().expect("serial line ring poisoned").push_system(
                SerialSystemEvent::ConnectionLost {
                    reason: reason.clone(),
                },
            );
            self.recovery = Some(Recovery {
                target,
                retry_at: now + RECONNECT_INTERVAL,
                deadline: self
                    .recovery
                    .as_ref()
                    .map_or(now + RECONNECT_WINDOW, |r| r.deadline),
                reason,
            });
        }
    }

    fn close_port(&mut self, record_disconnect: bool) {
        if let Some(open) = self.opened.take() {
            let (_, ring, result) = open.close();
            let mut locked = ring.lock().expect("serial line ring poisoned");
            if let Err(err) = result {
                locked.push_system(SerialSystemEvent::ConnectionLost {
                    reason: err.to_string(),
                });
            } else if record_disconnect {
                locked.push_system(SerialSystemEvent::Disconnected);
            }
        }
    }

    fn active_ring(&self) -> Option<(&str, &Arc<Mutex<LineRing>>)> {
        let port_id = self
            .opened
            .as_ref()
            .map(|open| open.info.id.as_str())
            .or_else(|| self.recovery.as_ref().map(|rec| rec.target.id.as_str()))
            .or(self.viewed_port.as_deref())?;
        self.histories
            .get(port_id)
            .map(|entry| (port_id, &entry.ring))
    }

    fn snapshot(&self, ports: Vec<SerialPortInfo>, include_lines: bool) -> SerialConsoleSnapshot {
        let mut port_log_counts = BTreeMap::new();
        let mut offline_logged_ports = Vec::new();
        for (id, entry) in &self.histories {
            let count = entry
                .ring
                .lock()
                .expect("serial line ring poisoned")
                .entries
                .len();
            if count > 0 {
                port_log_counts.insert(id.clone(), count);
                if !ports.iter().any(|port| port.id == *id) {
                    offline_logged_ports.push(entry.info.clone());
                }
            }
        }
        offline_logged_ports.sort_unstable_by(|a, b| a.id.cmp(&b.id));

        let viewed_port = self
            .opened
            .as_ref()
            .map(|open| open.info.id.clone())
            .or_else(|| self.recovery.as_ref().map(|rec| rec.target.id.clone()))
            .or_else(|| self.viewed_port.clone());

        let (line_count, lines, wifi_scan) = if let Some((_, ring)) = self.active_ring() {
            let locked = ring.lock().expect("serial line ring poisoned");
            let count = locked.entries.len();
            let lines = if include_lines {
                locked.entries.iter().cloned().collect()
            } else {
                Vec::new()
            };
            (count, lines, locked.wifi_scan.snapshot())
        } else {
            let locked = self.system_ring.lock().expect("serial line ring poisoned");
            let count = locked.entries.len();
            let lines = if include_lines {
                locked.entries.iter().cloned().collect()
            } else {
                Vec::new()
            };
            (count, lines, WifiScanSnapshot::default())
        };

        SerialConsoleSnapshot {
            ports,
            offline_logged_ports,
            port_log_counts,
            selection: self.selection.clone(),
            viewed_port,
            opened_port: self.opened.as_ref().map(|open| open.info.clone()),
            reconnecting: self.opened.is_none() && self.recovery.is_some(),
            lines_revision: self.global_revision.load(Ordering::Relaxed),
            line_count,
            lines,
            wifi_scan,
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
    /// and echoes the wire command into that port's console ring.
    pub fn send_command(&mut self, port_id: &str, command: &str) -> Result<(), String> {
        let open = self.opened(port_id)?;
        let wire = encode_command(open.info.kind, command)?;
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))?;
        let ring = Arc::clone(&open.ring);
        let mut locked = ring.lock().expect("serial line ring poisoned");
        record_sent_command(
            &mut locked,
            wire.trim_end_matches(['\r', '\n']),
            command == "wifi-scan",
        );
        Ok(())
    }

    /// Sends a raw user-typed command line (CRLF-terminated) to the specified open port
    /// and echoes it into that port's console ring.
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
        let ring = Arc::clone(&open.ring);
        let mut locked = ring.lock().expect("serial line ring poisoned");
        record_sent_command(
            &mut locked,
            trimmed,
            trimmed.trim().eq_ignore_ascii_case("GET WIFISCAN"),
        );
        Ok(())
    }

    /// Disconnects the currently open serial port without clearing retained per-port logs.
    /// Subsequent `poll()` calls continue passive port discovery without auto-reopening.
    pub fn disconnect(&mut self) -> SerialConsoleSnapshot {
        let had_recovery = self.recovery.take();
        self.baud = None;
        self.selection = None;
        self.lease_deadline = None;
        self.close_port(true);
        if let Some(recovery) = had_recovery {
            self.set_viewed_port(Some(recovery.target.id.clone()));
            self.record_system_for_port(
                &recovery.target,
                Instant::now(),
                SerialSystemEvent::Disconnected,
            );
        }
        self.failed = None;
        let ports = self.discover().unwrap_or_default();
        self.snapshot(ports, true)
    }

    /// Closes any active serial handle while preserving `selection`, `viewed_port`,
    /// and all per-port retained logs (used when leaving the console page with background mode off).
    pub fn close_keeping_history(&mut self) -> SerialConsoleSnapshot {
        let had_recovery = self.recovery.take();
        self.baud = None;
        self.lease_deadline = None;
        self.close_port(true);
        if let Some(recovery) = had_recovery {
            self.set_viewed_port(Some(recovery.target.id.clone()));
            self.record_system_for_port(
                &recovery.target,
                Instant::now(),
                SerialSystemEvent::Disconnected,
            );
        }
        self.failed = None;
        let ports = self.discover().unwrap_or_default();
        self.snapshot(ports, false)
    }

    /// Temporarily releases the active port so another tool (such as Wi-Fi provisioning)
    /// can use serial hardware without losing the port's log history.
    pub fn pause_for_tool(&mut self) -> SerialConsoleSnapshot {
        let had_recovery = self.recovery.take();
        self.baud = None;
        self.lease_deadline = None;
        if let Some(open) = self.opened.take() {
            let (info, ring, _) = open.close();
            self.set_viewed_port(Some(info.id));
            ring.lock()
                .expect("serial line ring poisoned")
                .push_system(SerialSystemEvent::PausedForTool);
        } else if let Some(recovery) = had_recovery {
            self.set_viewed_port(Some(recovery.target.id.clone()));
            self.record_system_for_port(
                &recovery.target,
                Instant::now(),
                SerialSystemEvent::PausedForTool,
            );
        }
        self.failed = None;
        let ports = self.discover().unwrap_or_default();
        self.snapshot(ports, false)
    }

    /// Views retained logs for `port_id` (including offline ports) without opening a serial handle.
    /// Closes any currently open port so the viewed logs always match the active port state.
    pub fn inspect_port(&mut self, port_id: Option<&str>) -> SerialConsoleSnapshot {
        let had_recovery = self.recovery.take();
        self.baud = None;
        self.lease_deadline = None;
        self.close_port(true);
        if let Some(recovery) = had_recovery {
            self.record_system_for_port(
                &recovery.target,
                Instant::now(),
                SerialSystemEvent::Disconnected,
            );
        }
        self.failed = None;
        self.selection = port_id.map(str::to_owned);
        self.set_viewed_port(port_id.map(str::to_owned));
        let ports = self.discover().unwrap_or_default();
        self.snapshot(ports, true)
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

    /// Clears retained logs for the specified port (or the currently active/viewed port when `None`)
    /// without closing any open port or affecting other ports' histories.
    pub fn clear_port(&mut self, port_id: Option<&str>) {
        let target = port_id
            .map(str::to_owned)
            .or_else(|| self.opened.as_ref().map(|open| open.info.id.clone()))
            .or_else(|| self.recovery.as_ref().map(|rec| rec.target.id.clone()))
            .or_else(|| self.viewed_port.clone());
        if let Some(id) = target {
            if let Some(entry) = self.histories.get(&id) {
                entry
                    .ring
                    .lock()
                    .expect("serial line ring poisoned")
                    .clear_all();
            }
            let is_active = self.opened.as_ref().is_some_and(|o| o.info.id == id)
                || self.recovery.as_ref().is_some_and(|r| r.target.id == id);
            if !is_active {
                self.histories.remove(&id);
            }
        } else {
            self.system_ring
                .lock()
                .expect("serial line ring poisoned")
                .clear_all();
        }
    }

    /// Clears retained console lines for the active or currently viewed port without closing the open port.
    pub fn clear(&self) {
        if let Some((_, ring)) = self.active_ring() {
            ring.lock().expect("serial line ring poisoned").clear_all();
        } else {
            self.system_ring
                .lock()
                .expect("serial line ring poisoned")
                .clear_all();
        }
    }

    /// Returns to passive discovery, joins the timed reader, and releases both serial handles
    /// while preserving per-port log histories.
    pub fn stop(&mut self) {
        self.baud = None;
        self.selection = None;
        self.lease_deadline = None;
        self.recovery = None;
        self.close_port(false);
        self.failed = None;
        self.scan_error = None;
    }
}

impl Drop for SerialConsoleManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn record_sent_command(ring: &mut LineRing, command_line: &str, starts_wifi_scan: bool) {
    ring.push_command(command_line, starts_wifi_scan);
}

#[cfg(test)]
mod tests {
    use super::*;
    use SerialDeviceKind::{EspBridge, NativeUsbNrf, Other, SlimeNrfReceiver, SlimeNrfTracker};

    fn usb_port(
        id: &str,
        vid: u16,
        pid: u16,
        product: Option<&str>,
        serial: Option<&str>,
    ) -> SerialPortInfo {
        describe_port(id.into(), Some((vid, pid, product, serial)))
    }

    #[test]
    fn serial_labels_show_the_product_and_each_port_once() {
        let tracker = usb_port(
            "COM4",
            0x1209,
            0x7692,
            Some(" SlimeNRF Tracker ProMicro "),
            Some("AABB1122"),
        );
        assert_eq!(
            tracker.label,
            "COM4 — SlimeNRF Tracker ProMicro (VID:1209 PID:7692)"
        );
        assert_eq!(tracker.serial_number.as_deref(), Some("AABB1122"));
        assert_eq!(
            tracker.product.as_deref(),
            Some("SlimeNRF Tracker ProMicro")
        );

        for product in ["USB 串行设备 (COM4)", "USB Serial Device (COM4)", "  "] {
            let port = usb_port("COM4", 0x1209, 0x7692, Some(product), None);
            assert_eq!(port.label, "COM4 — SlimeNRF Tracker (VID:1209 PID:7692)");
            assert!(port.product.is_none());
        }
        for id in ["COM5", "COM30"] {
            let friendly_name = format!("Receiver SK ({id})");
            let port = usb_port(id, 0x1209, 0x7690, Some(&friendly_name), None);
            assert_eq!(
                port.label,
                format!("{id} — Receiver SK (VID:1209 PID:7690)")
            );
        }
        for id in ["/dev/ttyACM0", "/dev/cu.usbmodem1234"] {
            let port = usb_port(id, 0x1209, 0x7690, Some("Receiver SK"), Some("1234ABCD"));
            assert_eq!(
                port.label,
                format!("Receiver SK — {id} (VID:1209 PID:7690)")
            );
            assert_eq!(port.serial_number.as_deref(), Some("1234ABCD"));
        }
        let unknown = usb_port("COM1", 0x1209, 0x7691, None, Some("6&A694CA9&0&0000"));
        assert_eq!(unknown.label, "COM1 (VID:1209 PID:7691)");
        assert!(unknown.serial_number.is_none());
        assert_eq!(describe_port("COM1".into(), None).label, "COM1");
    }

    #[test]
    fn usb_identity_controls_advertised_commands_and_labels() {
        let receiver = usb_port("COM5", 0x1209, 0x7690, Some("Receiver"), Some("DONGLE01"));
        assert_eq!(receiver.kind, SlimeNrfReceiver);
        assert_eq!(receiver.label, "COM5 — Receiver (VID:1209 PID:7690)");
        assert_eq!((receiver.vid, receiver.pid), (Some(0x1209), Some(0x7690)));
        assert!(receiver.commands.contains(&"dfu"));
        assert!(receiver.commands.contains(&"exit"));
        assert!(receiver.commands.contains(&"clear-pairing"));
        assert!(!receiver.commands.contains(&"calibrate"));
        assert!(!receiver.commands.contains(&"6-side"));

        let gestures = usb_port("COM8", 0x4e76, 0xd201, None, None);
        assert_eq!(gestures.kind, SlimeNrfReceiver);
        assert_eq!(
            gestures.label,
            "COM8 — SlimeNRF Receiver (VID:4E76 PID:D201)"
        );
        assert!(gestures.commands.contains(&"pair"));
        assert!(gestures.commands.contains(&"exit"));

        let tracker = usb_port("COM7", 0x1209, 0x7692, None, None);
        assert_eq!(tracker.kind, SlimeNrfTracker);
        assert_eq!(tracker.label, "COM7 — SlimeNRF Tracker (VID:1209 PID:7692)");
        assert!(tracker.commands.contains(&"calibrate"));
        assert!(tracker.commands.contains(&"6-side"));
        assert!(tracker.commands.contains(&"clear-pairing"));
        assert!(!tracker.commands.contains(&"exit"));

        let generic_nrf = usb_port("COM9", 0x1915, 0x521f, None, None);
        assert_eq!(generic_nrf.kind, NativeUsbNrf);
        assert_eq!(generic_nrf.commands, ["get-info", "reboot"]);

        let esp = usb_port("COM6", 0x10c4, 0xea60, None, None);
        assert_eq!(esp.kind, EspBridge);
        assert!(esp.commands.contains(&"wifi-scan"));
        assert!(esp.commands.contains(&"factory-reset"));
        for unknown in [None, Some((0x1209, 0x7691, None, None))] {
            let port = describe_port("COM1".into(), unknown);
            assert_eq!(port.kind, Other);
            assert_eq!(port.commands, ["get-info", "reboot"]);
        }
    }

    #[test]
    fn receiver_descriptors_override_shared_pids_but_not_bootloaders() {
        for product in [
            "SlimeNRF Receiver nRF52840 Dongle",
            "FoxDongle",
            "Dawn Tracker nRF Receiver 2",
        ] {
            for pid in [0x7691, 0x7692, 0x7693] {
                let port = usb_port("COM5", 0x1209, pid, Some(product), Some("RX"));
                assert_eq!(port.kind, SlimeNrfReceiver, "{pid:04x} {product}");
                assert!(port.commands.contains(&"exit"));
                assert!(!port.commands.contains(&"calibrate"));
            }
        }
        let tracker = usb_port(
            "COM7",
            0x1209,
            0x7692,
            Some("SlimeNRF Tracker nRF52840 Dongle"),
            Some("RX"),
        );
        assert_eq!(tracker.kind, SlimeNrfTracker);
        assert!(!tracker.matches_receiver("RX"));
        for pid in [0x7691, 0x7693] {
            let unknown = usb_port("COM5", 0x1209, pid, None, Some("RX"));
            assert_eq!(unknown.kind, Other);
            assert!(unknown.matches_receiver(" rx "));
            assert!(!unknown.matches_receiver("different"));
            for product in ["SlimeNRF Receiver UF2", "FoxDongle Bootloader"] {
                let bootloader = usb_port("COM5", 0x1209, pid, Some(product), Some("RX"));
                assert_eq!(bootloader.kind, Other);
                assert!(!bootloader.matches_receiver("RX"));
            }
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
                .map(|entry| entry.text.as_str())
                .collect::<Vec<_>>(),
            ["one", "two", ""]
        );
        decoder.feed(&[b'x'; MAX_LINE_BYTES + 17], &mut ring);
        assert_eq!(decoder.visible_bytes, MAX_LINE_BYTES);
        decoder.feed(b"\nnext\r", &mut ring);
        assert!(ring.entries[3].text.ends_with('…'));
        assert_eq!(ring.entries[4].text, "next");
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
            let lines: Vec<&str> = ring
                .entries
                .iter()
                .map(|entry| entry.text.as_str())
                .collect();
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
        assert_eq!(ring.entries[0].text, "Flashing 10%");
        let first_id = ring.entries[0].id;
        decoder.feed(b"\rFlashing 100%\r\nDone\n", &mut ring);
        assert_eq!(ring.entries.len(), 2);
        assert_eq!(ring.entries[0].id, first_id);
        assert_eq!(ring.entries[0].text, "Flashing 100%");
        assert_eq!(ring.entries[1].text, "Done");
    }

    #[test]
    fn polling_snapshots_retains_the_last_max_lines_and_their_ids() {
        let mut manager = SerialConsoleManager::default();
        let port = tracker();
        let ring = manager.ensure_port_ring(&port, Instant::now());
        manager.set_viewed_port(Some(port.id.clone()));
        {
            let mut locked = ring.lock().unwrap();
            for i in 0..MAX_LINES + 7 {
                locked.push(i.to_string());
            }
        }
        let snapshot = manager.snapshot(vec![port], true);
        assert_eq!(snapshot.lines.len(), MAX_LINES);
        assert_eq!(snapshot.lines[0].id, 7);
        assert_eq!(snapshot.lines[0].text, "7");
        let last = snapshot.lines.last().unwrap();
        assert_eq!(last.id, (MAX_LINES + 6) as u64);
        assert_eq!(last.text, (MAX_LINES + 6).to_string());
        assert_eq!(manager.snapshot(snapshot.ports.clone(), true), snapshot);
    }

    #[test]
    fn stopped_poll_lists_provisioning_choices_without_attempting_to_open_them() {
        let mut manager = SerialConsoleManager::default();
        let ports = vec![
            usb_port("A", 0x1209, 0x7690, None, None),
            usb_port("B", 0x10c4, 0xea60, None, None),
        ];
        let snapshot = manager.poll_ports(Some(ports), Instant::now(), true, |_, _, _| {
            panic!("stopped")
        });
        assert_eq!(snapshot.ports[0].kind, SlimeNrfReceiver);
        assert_eq!(snapshot.ports[1].kind, EspBridge);
        assert!(snapshot.selection.is_none() && snapshot.opened_port.is_none());
        assert!(snapshot.lines.is_empty() && manager.failed.is_none());
    }

    #[test]
    fn new_reader_preserves_same_port_tail_without_reusing_ids() {
        let lines = Arc::new(Mutex::new(LineRing::default()));
        lines.lock().unwrap().push("previous session output".into());
        let reader = spawn_reader(
            &b"new session ready\n"[..],
            Arc::new(AtomicBool::new(false)),
            Arc::clone(&lines),
        )
        .unwrap();
        assert_eq!(
            reader.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        let ring = lines.lock().unwrap();
        assert_eq!(ring.entries.len(), 2);
        assert_eq!(ring.entries[0].id, 0);
        assert_eq!(ring.entries[0].text, "previous session output");
        assert_eq!(ring.entries[1].id, 1);
        assert_eq!(ring.entries[1].text, "new session ready");
    }

    fn tracker() -> SerialPortInfo {
        usb_port("COM4", 0x1209, 0x7692, None, Some("TRACKER04"))
    }

    fn receiver() -> SerialPortInfo {
        usb_port("COM5", 0x1209, 0x7690, Some("Dongle A"), Some("DONGLE05"))
    }

    fn pipe_port(info: &SerialPortInfo, lines: &Arc<Mutex<LineRing>>) -> OpenPort {
        let (input, writer) = io::pipe().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        OpenPort {
            info: info.clone(),
            ring: Arc::clone(lines),
            writer: Box::new(writer),
            reader: spawn_reader(input, Arc::clone(&stop), Arc::clone(lines)).unwrap(),
            stop,
        }
    }

    #[test]
    fn reader_failure_retries_the_same_auto_device_and_logs_lost_and_reconnected() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        manager.baud = Some(115200);
        let ring = manager.ensure_port_ring(&tracker(), now);
        ring.lock().unwrap().push("before reboot".into());
        let reader = thread::spawn(|| Err(io::Error::from_raw_os_error(22)));
        while !reader.is_finished() {
            thread::yield_now();
        }
        manager.opened = Some(OpenPort {
            info: tracker(),
            ring,
            writer: Box::new(io::sink()),
            stop: Arc::new(AtomicBool::new(false)),
            reader,
        });
        let ports = || {
            Some(vec![
                usb_port("COM30", 0x1209, 0x7690, None, None),
                tracker(),
                usb_port("COM5", 0x1209, 0x7690, None, None),
            ])
        };
        let lost = manager.poll_ports(ports(), now, true, |_, _, _| panic!("reopened too soon"));
        assert!(lost.opened_port.is_none() && lost.reconnecting);
        assert_eq!(lost.lines.len(), 2);
        assert_eq!(lost.lines[0].text, "before reboot");
        assert!(matches!(
            lost.lines[1].event,
            Some(SerialSystemEvent::ConnectionLost { .. })
        ));
        assert!(manager.send_raw_command("COM4", "reboot").is_err());
        assert!(manager.send_command("COM4", "reboot").is_err());

        let retry = now + RECONNECT_INTERVAL;
        let waiting = manager.poll_ports(ports(), retry, true, |port, _, _| {
            assert_eq!(port, &tracker());
            Err(io::Error::from(io::ErrorKind::NotFound).into())
        });
        assert!(waiting.reconnecting && waiting.lines.len() == 2);
        manager.poll_ports(ports(), retry + RECONNECT_INTERVAL / 2, true, |_, _, _| {
            panic!("no cooldown")
        });
        let connected = manager.poll_ports(
            ports(),
            retry + RECONNECT_INTERVAL,
            true,
            |port, baud, lines| {
                assert_eq!(baud, 115200);
                Ok(pipe_port(port, lines))
            },
        );
        assert_eq!(connected.opened_port, Some(tracker()));
        assert!(!connected.reconnecting && connected.selection.is_none());
        assert_eq!(connected.lines.len(), 3);
        assert_eq!(connected.lines[0].text, "before reboot");
        assert!(matches!(
            connected.lines[2].event,
            Some(SerialSystemEvent::Reconnected { baud: 115200, .. })
        ));
    }

    #[test]
    fn vanished_tracker_ignores_reused_port_and_times_out_to_passive_discovery() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        manager.baud = Some(115200);
        manager.selection = Some("COM4".into());
        let ring = manager.ensure_port_ring(&tracker(), now);
        manager.opened = Some(pipe_port(&tracker(), &ring));
        let lost = manager.poll_ports(Some(vec![]), now, true, OpenPort::open);
        assert!(lost.opened_port.is_none() && lost.reconnecting);
        assert!(matches!(
            lost.lines.last().and_then(|l| l.event.as_ref()),
            Some(SerialSystemEvent::ConnectionLost { .. })
        ));
        let wrong_device = usb_port("COM4", 0x1209, 0x7690, None, None);
        let waiting = manager.poll_ports(
            Some(vec![wrong_device]),
            now + RECONNECT_INTERVAL,
            true,
            |_, _, _| panic!("wrong PID"),
        );
        assert!(waiting.reconnecting);
        let deadline = now + RECONNECT_WINDOW;
        let expired = manager.poll_ports(None, deadline, true, OpenPort::open);
        assert!(!expired.reconnecting && expired.opened_port.is_none());
        assert_eq!(expired.selection.as_deref(), Some("COM4"));
        assert!(
            expired
                .lines
                .last()
                .unwrap()
                .text
                .contains("cannot reconnect COM4")
        );
        assert!(manager.baud.is_none());
        let passive = manager.poll_ports(
            Some(vec![tracker()]),
            deadline + RECONNECT_INTERVAL,
            true,
            OpenPort::open,
        );
        assert_eq!(passive.lines, expired.lines);
        assert!(passive.opened_port.is_none());
    }

    #[test]
    fn recovery_follows_same_usb_serial_across_port_renumbering_and_migrates_history() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        let acm0 = usb_port(
            "/dev/ttyACM0",
            0x1209,
            0x7692,
            Some("Tracker"),
            Some("NRF-9988"),
        );
        let acm1 = usb_port(
            "/dev/ttyACM1",
            0x1209,
            0x7692,
            Some("Tracker"),
            Some("NRF-9988"),
        );
        let started = manager
            .start_ports(
                Some("/dev/ttyACM0"),
                115200,
                Ok(vec![acm0.clone()]),
                false,
                |port, _, lines| Ok(pipe_port(port, lines)),
            )
            .unwrap();
        assert_eq!(started.opened_port, Some(acm0.clone()));
        manager.histories["/dev/ttyACM0"]
            .ring
            .lock()
            .unwrap()
            .push("pre-reboot boot log".into());

        let lost = manager.poll_ports(Some(vec![]), now, true, OpenPort::open);
        assert!(lost.reconnecting);

        let reconnected = manager.poll_ports(
            Some(vec![acm1.clone()]),
            now + RECONNECT_INTERVAL,
            true,
            |port, _, lines| Ok(pipe_port(port, lines)),
        );
        assert_eq!(reconnected.opened_port, Some(acm1));
        assert_eq!(reconnected.selection.as_deref(), Some("/dev/ttyACM1"));
        assert_eq!(reconnected.viewed_port.as_deref(), Some("/dev/ttyACM1"));
        assert!(
            reconnected
                .lines
                .iter()
                .any(|l| l.text == "pre-reboot boot log")
        );
        assert!(matches!(
            reconnected.lines.last().and_then(|l| l.event.as_ref()),
            Some(SerialSystemEvent::Reconnected { port_id, baud: 115200 }) if port_id == "/dev/ttyACM1"
        ));
    }

    #[test]
    fn permanent_reopen_error_stops_auto_and_reports_the_cause_once() {
        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        manager.baud = Some(115200);
        let ring = manager.ensure_port_ring(&tracker(), now);
        manager.opened = Some(pipe_port(&tracker(), &ring));
        manager.poll_ports(Some(vec![]), now, true, OpenPort::open);
        let failed = manager.poll_ports(
            Some(vec![tracker()]),
            now + RECONNECT_INTERVAL,
            true,
            |_, _, _| {
                Err(serialport::Error::new(
                    serialport::ErrorKind::InvalidInput,
                    "unsupported baud",
                ))
            },
        );
        assert!(manager.baud.is_none() && !failed.reconnecting);
        assert_eq!(failed.lines.len(), 2);
        assert!(failed.lines[1].text.contains("unsupported baud"));
        let next = manager.poll_ports(
            Some(vec![tracker()]),
            now + RECONNECT_INTERVAL * 2,
            true,
            OpenPort::open,
        );
        assert_eq!(next.lines, failed.lines);
    }

    #[test]
    fn stop_and_lease_expiration_cancel_recovery() {
        for expire in [false, true] {
            let mut manager = SerialConsoleManager::default();
            let now = Instant::now();
            manager.baud = Some(115200);
            manager.selection = Some("COM4".into());
            let ring = manager.ensure_port_ring(&tracker(), now);
            manager.opened = Some(pipe_port(&tracker(), &ring));
            let lost = manager.poll_ports(Some(vec![]), now, true, OpenPort::open);
            assert!(lost.reconnecting);
            if expire {
                manager.lease_deadline = Some(now + RECONNECT_INTERVAL);
            } else {
                manager.stop();
            }
            let stopped = manager.poll_ports(
                Some(vec![tracker()]),
                now + RECONNECT_INTERVAL,
                true,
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
        let dongle = || usb_port("COM30", 0x1209, 0x7690, None, None);
        for ports in [
            vec![],
            vec![other()],
            vec![dongle(), tracker()],
            vec![tracker(), other()],
        ] {
            let idle = manager
                .start_ports(None, 115200, Ok(ports.clone()), false, |_, _, _| {
                    panic!("unexpected open")
                })
                .unwrap();
            assert_eq!(idle.ports, ports);
            assert!(idle.opened_port.is_none() && !idle.reconnecting && idle.lines.is_empty());
            let polled =
                manager.poll_ports(Some(ports), now, true, |_, _, _| panic!("unexpected open"));
            assert_eq!(polled, idle);
        }
        let connected =
            manager.poll_ports(Some(vec![tracker()]), now, true, |port, baud, lines| {
                assert_eq!(baud, 115200);
                Ok(pipe_port(port, lines))
            });
        assert_eq!(connected.opened_port, Some(tracker()));
        let retained = manager.poll_ports(Some(vec![dongle(), tracker()]), now, true, |_, _, _| {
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
                .start_ports(Some(&port.id), 115200, ports(), false, |info, _, lines| {
                    Ok(pipe_port(info, lines))
                })
                .unwrap();
            assert_eq!(manual.opened_port, Some(port));
            let auto = manager
                .start_ports(None, 115200, ports(), false, |_, _, _| panic!("ambiguous"))
                .unwrap();
            assert!(auto.selection.is_none() && auto.opened_port.is_none() && !auto.reconnecting);
            assert!(auto.viewed_port.is_none());
            assert!(auto.lines.is_empty());
        }
    }

    #[test]
    fn per_port_history_survives_port_switch_close_and_offline_inspection() {
        let mut manager = SerialConsoleManager::default();
        let ports = vec![tracker(), receiver()];

        let snap_a = manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(ports.clone()),
                false,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        assert_eq!(snap_a.viewed_port.as_deref(), Some("COM4"));
        manager.histories["COM4"]
            .ring
            .lock()
            .unwrap()
            .push("tracker log A".into());

        // Switch to COM5; COM4 closes with Disconnected while keeping its log.
        let snap_b = manager
            .start_ports(
                Some("COM5"),
                115200,
                Ok(ports.clone()),
                false,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        assert_eq!(snap_b.viewed_port.as_deref(), Some("COM5"));
        assert!(!snap_b.lines.iter().any(|l| l.text == "tracker log A"));
        manager.histories["COM5"]
            .ring
            .lock()
            .unwrap()
            .push("dongle log B".into());

        // Simulate leaving the page with keepOpen = false.
        let closed = manager.close_keeping_history();
        assert!(closed.opened_port.is_none());
        assert_eq!(closed.selection.as_deref(), Some("COM5"));
        assert_eq!(closed.viewed_port.as_deref(), Some("COM5"));
        assert!(closed.lines.is_empty()); // close_keeping_history returns lightweight status snapshot
        assert!(closed.port_log_counts["COM4"] >= 3);
        assert!(closed.port_log_counts["COM5"] >= 3);

        // Returning to the page sees COM5 logs immediately without reopening.
        let returned = manager.poll_ports(Some(ports.clone()), Instant::now(), true, |_, _, _| {
            panic!("must not reopen closed manual port")
        });
        assert_eq!(returned.selection.as_deref(), Some("COM5"));
        assert!(returned.lines.iter().any(|l| l.text == "dongle log B"));
        assert!(matches!(
            returned.lines.last().and_then(|l| l.event.as_ref()),
            Some(SerialSystemEvent::Disconnected)
        ));

        // Unplug COM4 and inspect its retained logs read-only.
        let only_b = vec![receiver()];
        let after_unplug = manager.poll_ports(Some(only_b), Instant::now(), true, OpenPort::open);
        assert_eq!(after_unplug.offline_logged_ports.len(), 1);
        assert_eq!(after_unplug.offline_logged_ports[0].id, "COM4");

        let inspected = manager.inspect_port(Some("COM4"));
        assert_eq!(inspected.viewed_port.as_deref(), Some("COM4"));
        assert!(inspected.opened_port.is_none());
        assert!(inspected.lines.iter().any(|l| l.text == "tracker log A"));

        // Clear COM4 only; COM5 logs remain intact and empty offline COM4 disappears.
        manager.clear_port(Some("COM4"));
        let after_clear = manager.snapshot(vec![receiver()], true);
        assert!(after_clear.offline_logged_ports.is_empty());
        assert!(!after_clear.port_log_counts.contains_key("COM4"));
        assert!(
            after_clear
                .port_log_counts
                .get("COM5")
                .copied()
                .unwrap_or(0)
                >= 3
        );
    }

    #[test]
    fn poll_status_omits_lines_and_reports_revision_and_counts() {
        let mut manager = SerialConsoleManager::default();
        let port = tracker();
        let started = manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(vec![port.clone()]),
                false,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        let rev0 = started.lines_revision;
        manager.histories["COM4"]
            .ring
            .lock()
            .unwrap()
            .push("hello".into());

        let status = manager.poll_ports(Some(vec![port]), Instant::now(), false, OpenPort::open);
        assert!(status.lines.is_empty());
        assert_eq!(status.line_count, 2);
        assert_eq!(status.port_log_counts.get("COM4"), Some(&2));
        assert!(status.lines_revision > rev0);
    }

    #[test]
    fn pause_and_resume_for_tool_preserves_history_and_logs_events() {
        let mut manager = SerialConsoleManager::default();
        let port = tracker();
        manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(vec![port.clone()]),
                false,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        manager.histories["COM4"]
            .ring
            .lock()
            .unwrap()
            .push("before pause".into());

        let paused = manager.pause_for_tool();
        assert!(paused.opened_port.is_none());
        assert_eq!(paused.viewed_port.as_deref(), Some("COM4"));

        let resumed = manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(vec![port]),
                true,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        assert!(resumed.opened_port.is_some());
        assert!(resumed.lines.iter().any(|l| l.text == "before pause"));
        assert!(
            resumed
                .lines
                .iter()
                .any(|l| matches!(l.event, Some(SerialSystemEvent::PausedForTool)))
        );
        assert!(matches!(
            resumed.lines.last().and_then(|l| l.event.as_ref()),
            Some(SerialSystemEvent::ResumedAfterTool { baud: 115200, .. })
        ));
    }

    #[test]
    fn lru_evicts_oldest_inactive_port_history_beyond_limit() {
        let mut manager = SerialConsoleManager::default();
        let base = Instant::now();
        for i in 0..MAX_RETAINED_PORTS + 3 {
            let port = describe_port(format!("COM{i}"), None);
            let ring = manager.ensure_port_ring(&port, base + Duration::from_secs(i as u64));
            ring.lock().unwrap().push(format!("line {i}"));
        }
        assert_eq!(manager.histories.len(), MAX_RETAINED_PORTS);
        assert!(!manager.histories.contains_key("COM0"));
        assert!(!manager.histories.contains_key("COM1"));
        assert!(!manager.histories.contains_key("COM2"));
        assert!(manager.histories.contains_key("COM3"));
    }

    #[test]
    fn auto_preflight_does_not_use_an_esp_bridge_among_multiple_ports_for_1200_baud() {
        let mut manager = SerialConsoleManager::default();
        let esp = usb_port("COM30", 0x10c4, 0xea60, None, None);
        let connected = manager
            .start_ports(
                None,
                1200,
                Ok(vec![esp.clone()]),
                false,
                |info, _, lines| Ok(pipe_port(info, lines)),
            )
            .unwrap();
        assert_eq!(connected.opened_port, Some(esp.clone()));
        let result = manager.start_ports(None, 1200, Ok(vec![esp, tracker()]), false, |_, _, _| {
            panic!("unsafe")
        });
        assert!(result.unwrap_err().contains("1200"));
        assert_eq!(
            manager.snapshot(Vec::new(), true).opened_port,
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
            .start_ports(None, 115200, Ok(vec![tracker()]), false, busy)
            .unwrap();
        assert!(failed.opened_port.is_none());
        assert_eq!(failed.lines.len(), 1);
        assert!(failed.lines[0].text.contains("cannot open COM4"));
        for ports in [
            vec![tracker(), describe_port("COM5".into(), None)],
            vec![tracker()],
        ] {
            let waiting =
                manager.poll_ports(Some(ports), now, true, |_, _, _| panic!("still plugged in"));
            assert_eq!(waiting.lines, failed.lines);
        }
        manager.poll_ports(Some(vec![]), now, true, |_, _, _| panic!("unplugged"));
        let retried = manager.poll_ports(Some(vec![tracker()]), now, true, busy);
        assert_eq!(retried.lines.len(), 2);
        assert!(manager.send_command("COM4", "dfu").is_err());
        assert!(manager.set_wifi("COM4", "network", "password").is_err());
        let manual = manager
            .start_ports(
                Some("COM4"),
                115200,
                Ok(vec![tracker()]),
                false,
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
        let now = Instant::now();
        manager.baud = Some(115200);
        manager.selection = Some("COM4".into());
        let ring = manager.ensure_port_ring(&tracker(), now);
        manager.opened = Some(pipe_port(&tracker(), &ring));
        manager.reap(now, Some(&[]));
        assert!(manager.recovery.is_some());
        ring.lock().unwrap().push("retained console line".into());

        let snap = manager.disconnect();
        assert!(snap.opened_port.is_none() && !snap.reconnecting);
        assert!(snap.selection.is_none());
        assert_eq!(snap.viewed_port.as_deref(), Some("COM4"));
        assert!(manager.baud.is_none());
        assert!(snap.lines.iter().any(|l| l.text == "retained console line"));
        assert!(matches!(
            snap.lines.last().and_then(|l| l.event.as_ref()),
            Some(SerialSystemEvent::Disconnected)
        ));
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
        assert_eq!(ring.entries[0].kind, SerialLineKind::Command);
        assert_eq!(ring.entries[0].text, "> info");
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Idle);

        let scan_wire = encode_command(SerialDeviceKind::EspBridge, "wifi-scan").unwrap();
        record_sent_command(&mut ring, scan_wire.trim_end_matches(['\r', '\n']), true);
        assert_eq!(ring.entries[1].kind, SerialLineKind::Command);
        assert_eq!(ring.entries[1].text, "> GET WIFISCAN");
        assert_eq!(ring.wifi_scan.snapshot().status, WifiScanStatus::Scanning);
    }

    fn raw_usb_port(
        port_name: &str,
        vid: u16,
        pid: u16,
        product: Option<&str>,
        serial_number: Option<&str>,
    ) -> serialport::SerialPortInfo {
        serialport::SerialPortInfo {
            port_name: port_name.into(),
            port_type: SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid,
                pid,
                serial_number: serial_number.map(str::to_owned),
                manufacturer: None,
                product: product.map(str::to_owned),
            }),
        }
    }

    #[test]
    fn filters_slimenrf_raw_data_cdc_ports_while_keeping_console_and_other_devices() {
        let raw = vec![
            raw_usb_port(
                "COM30",
                0x1209,
                0x7690,
                Some("SlimeNRF Receiver Styria R1"),
                Some("STYRIA01"),
            ),
            raw_usb_port(
                "COM12",
                0x1209,
                0x7690,
                Some("SlimeNRF Raw Data CDC"),
                Some("STYRIA01"),
            ),
            raw_usb_port(
                "COM13",
                0x4e76,
                0xd201,
                Some("Gestures Receiver"),
                Some("GEST01"),
            ),
            raw_usb_port(
                "COM14",
                0x1209,
                0x7692,
                Some("SlimeNRF Tracker"),
                Some("TRK01"),
            ),
            raw_usb_port(
                "COM15",
                0x1209,
                0x7690,
                Some("SlimeNRF Raw Data CDC"),
                Some("PRODUCT_ONLY"),
            ),
        ];
        let interfaces = vec![
            Some("SlimeNRF Receiver Styria R1".into()),
            Some(" SlimeNRF Raw Data CDC \n".into()),
            Some("SlimeNRF Raw Data CDC".into()),
            // Non-receiver devices must not be filtered even with matching interface text.
            Some("SlimeNRF Raw Data CDC".into()),
            // Product text alone without native interface description must not filter the port.
            None,
        ];

        let filtered = collect_ports(raw, &interfaces);
        let ids: Vec<&str> = filtered.iter().map(|port| port.id.as_str()).collect();
        assert_eq!(ids, ["COM14", "COM15", "COM30"]);
    }

    #[test]
    fn auto_and_recovery_work_on_composite_receiver_once_data_collect_port_is_filtered() {
        let raw_before = vec![
            raw_usb_port(
                "COM12",
                0x1209,
                0x7690,
                Some("SlimeNRF Raw Data CDC"),
                Some("STYRIA01"),
            ),
            raw_usb_port(
                "COM30",
                0x1209,
                0x7690,
                Some("SlimeNRF Receiver Styria R1"),
                Some("STYRIA01"),
            ),
        ];
        let ports_before = collect_ports(
            raw_before,
            &[
                Some("SlimeNRF Raw Data CDC".into()),
                Some("SlimeNRF Receiver Styria R1".into()),
            ],
        );
        assert_eq!(ports_before.len(), 1);
        assert_eq!(ports_before[0].id, "COM30");

        let mut manager = SerialConsoleManager::default();
        let now = Instant::now();
        let started = manager
            .start_ports(None, 115200, Ok(ports_before), false, |port, _, lines| {
                Ok(pipe_port(port, lines))
            })
            .unwrap();
        assert_eq!(
            started.opened_port.as_ref().map(|p| p.id.as_str()),
            Some("COM30")
        );

        let lost = manager.poll_ports(Some(Vec::new()), now, true, OpenPort::open);
        assert!(lost.reconnecting);

        let raw_after = vec![
            raw_usb_port(
                "COM18",
                0x1209,
                0x7690,
                Some("SlimeNRF Raw Data CDC"),
                Some("STYRIA01"),
            ),
            raw_usb_port(
                "COM31",
                0x1209,
                0x7690,
                Some("SlimeNRF Receiver Styria R1"),
                Some("STYRIA01"),
            ),
        ];
        let ports_after = collect_ports(
            raw_after,
            &[
                Some("SlimeNRF Raw Data CDC".into()),
                Some("SlimeNRF Receiver Styria R1".into()),
            ],
        );
        let reconnected = manager.poll_ports(
            Some(ports_after),
            now + RECONNECT_INTERVAL,
            true,
            |port, _, lines| Ok(pipe_port(port, lines)),
        );
        assert_eq!(
            reconnected.opened_port.as_ref().map(|p| p.id.as_str()),
            Some("COM31")
        );
    }
}
