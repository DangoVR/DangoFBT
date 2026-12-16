//! Desktop SteamVR process & HTTP driver-list inspection (`127.0.0.1:27062`).
//!
//! Matches upstream `dev.slimevr.desktop.steamvr` and `SteamVRCheckBehaviour`.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream};
use std::time::Duration;

pub use crate::bindings_provider::{BindingsProviderHealth, BindingsProviderState};

/// Default local SteamVR web-helper address.
pub const STEAMVR_WEB_ADDR: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 27062));

const CONNECT_TIMEOUT: Duration = Duration::from_millis(400);
const IO_TIMEOUT: Duration = Duration::from_millis(600);
const MAX_HTTP_BYTES: usize = 256 * 1024;

/// Distinct SteamVR driver ID shipped by DangoFBT.
pub const BUNDLED_DRIVER_ID: &str = "dangofbt";

/// Legacy SteamVR driver ID shipped by older SlimeVR-Rust releases.
pub const LEGACY_BUNDLED_DRIVER_ID: &str = "slimevr_rust";

/// Upstream SlimeVR OpenVR driver ID.
pub const UPSTREAM_DRIVER_ID: &str = "slimevr";

/// Identifies which SteamVR tracker driver provider is active or targeted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamVrDriverProvider {
    Bundled,
    Upstream,
}

impl SteamVrDriverProvider {
    /// Returns the SteamVR manifest driver ID.
    #[must_use]
    pub const fn driver_id(self) -> &'static str {
        match self {
            Self::Bundled => BUNDLED_DRIVER_ID,
            Self::Upstream => UPSTREAM_DRIVER_ID,
        }
    }

    /// Returns the opposite provider.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Bundled => Self::Upstream,
            Self::Upstream => Self::Bundled,
        }
    }
}

/// Parsed SteamVR driver inspection result for bundled (`dangofbt`), legacy (`slimevr_rust`),
/// upstream (`slimevr`), and Standable drivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamVrDriversReport {
    pub compatible_driver_installed: bool,
    pub compatible_driver_blocked_by_safe_mode: bool,
    pub compatible_driver_enabled: bool,
    pub standable_installed: bool,
    pub bundled_installed: bool,
    pub bundled_blocked_by_safe_mode: bool,
    pub bundled_enabled: bool,
    pub upstream_installed: bool,
    pub upstream_blocked_by_safe_mode: bool,
    pub upstream_enabled: bool,
    pub active_provider: Option<SteamVrDriverProvider>,
    pub conflict_both_enabled: bool,
}

impl Default for SteamVrDriversReport {
    fn default() -> Self {
        Self {
            compatible_driver_installed: true,
            compatible_driver_blocked_by_safe_mode: false,
            compatible_driver_enabled: true,
            standable_installed: false,
            bundled_installed: false,
            bundled_blocked_by_safe_mode: false,
            bundled_enabled: false,
            upstream_installed: false,
            upstream_blocked_by_safe_mode: false,
            upstream_enabled: false,
            active_provider: None,
            conflict_both_enabled: false,
        }
    }
}

/// Tracks SteamVR running state across polls and emits a single exit transition after a grace period.
#[derive(Debug, Clone)]
pub struct SteamVrExitTracker {
    was_running: bool,
    absent_since: Option<std::time::Instant>,
    grace: Duration,
}

impl SteamVrExitTracker {
    /// Creates an exit tracker requiring SteamVR to remain absent for `grace` before signalling exit.
    #[must_use]
    pub const fn new(grace: Duration) -> Self {
        Self {
            was_running: false,
            absent_since: None,
            grace,
        }
    }

    /// Observes whether SteamVR is running at `now`, returning `true` once when a live session ends.
    pub fn observe(&mut self, running: bool, now: std::time::Instant) -> bool {
        if running {
            self.was_running = true;
            self.absent_since = None;
            return false;
        }
        if !self.was_running {
            return false;
        }
        let since = *self.absent_since.get_or_insert(now);
        if now.duration_since(since) >= self.grace {
            self.was_running = false;
            self.absent_since = None;
            return true;
        }
        false
    }

    /// Whether SteamVR disappeared during an active session and is awaiting the grace timeout.
    #[must_use]
    pub const fn pending_exit(&self) -> bool {
        self.absent_since.is_some()
    }
}

/// Returns the PID of the running SteamVR server process (`vrserver` / `vrserver.exe`), if any.
#[must_use]
pub fn steamvr_process_pid() -> Option<u32> {
    #[cfg(target_os = "linux")]
    {
        linux_vrserver_pid()
    }
    #[cfg(windows)]
    {
        windows_impl::vrserver_pid()
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        None
    }
}

/// Checks whether the SteamVR server process (`vrserver` / `vrserver.exe`) is currently running.
#[must_use]
pub fn is_steamvr_process_running() -> bool {
    steamvr_process_pid().is_some()
}

#[cfg(target_os = "linux")]
fn linux_vrserver_pid() -> Option<u32> {
    let entries = std::fs::read_dir("/proc").ok()?;
    let mut buf = [0u8; 32];
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Ok(pid) = name_str.parse::<u32>() else {
            continue;
        };
        let comm_path = entry.path().join("comm");
        let Ok(mut file) = std::fs::File::open(comm_path) else {
            continue;
        };
        let Ok(n) = file.read(&mut buf) else {
            continue;
        };
        if buf[..n].trim_ascii() == b"vrserver" {
            return Some(pid);
        }
    }
    None
}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;
    const MAX_PATH: usize = 260;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; MAX_PATH],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, th32_process_id: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(object: *mut c_void) -> i32;
    }

    pub(super) fn vrserver_pid() -> Option<u32> {
        // SAFETY: CreateToolhelp32Snapshot with TH32CS_SNAPPROCESS takes no pointers.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry = ProcessEntry32W {
            dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; MAX_PATH],
        };
        let mut found = None;
        // SAFETY: `snapshot` is a valid toolhelp handle and `entry.dw_size` is initialized.
        let mut ok = unsafe { Process32FirstW(snapshot, &mut entry) };
        while ok != 0 {
            let nul = entry
                .sz_exe_file
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(MAX_PATH);
            if let Ok(name) = String::from_utf16(&entry.sz_exe_file[..nul])
                && name.eq_ignore_ascii_case("vrserver.exe")
            {
                found = Some(entry.th32_process_id);
                break;
            }
            // SAFETY: `snapshot` and `entry` remain valid for iteration.
            ok = unsafe { Process32NextW(snapshot, &mut entry) };
        }
        // SAFETY: `snapshot` is valid and closed once here.
        unsafe {
            CloseHandle(snapshot);
        }
        found
    }
}

/// Fetches SteamVR's registered driver list from its local web helper.
pub fn fetch_steamvr_drivers() -> Result<SteamVrDriversReport, String> {
    fetch_steamvr_drivers_at(STEAMVR_WEB_ADDR)
}

/// Fetches SteamVR's registered driver list from `addr` (exposed for deterministic tests).
pub fn fetch_steamvr_drivers_at(addr: SocketAddr) -> Result<SteamVrDriversReport, String> {
    Ok(fetch_driver_list(addr)?.report)
}

struct DriverList {
    report: SteamVrDriversReport,
    legacy_installed: bool,
}

fn fetch_driver_list(addr: SocketAddr) -> Result<DriverList, String> {
    let (status, body) = http_request(addr, "GET", "/drivers/list.json", None)?;
    if !(200..300).contains(&status) {
        return Err(format!("SteamVR web server returned HTTP {status}"));
    }
    parse_driver_list_json(&body)
}

/// Prefers `dangofbt` over `slimevr` and disables the other provider and `slimevr_rust`.
pub fn enable_steamvr_driver() -> Result<(), String> {
    enable_steamvr_driver_auto_at(STEAMVR_WEB_ADDR)
}

/// Auto-selects and enables the preferred installed SteamVR driver against `addr`.
pub fn enable_steamvr_driver_auto_at(addr: SocketAddr) -> Result<(), String> {
    use SteamVrDriverProvider::{Bundled, Upstream};

    let list = fetch_driver_list(addr).ok();
    let target = match list.as_ref() {
        Some(list) if list.report.bundled_installed => Bundled,
        Some(list) if list.report.upstream_installed => Upstream,
        _ => {
            if enable_steamvr_driver_at(addr, BUNDLED_DRIVER_ID).is_ok() {
                return disable_competitors(addr, Bundled, list.as_ref());
            }
            Upstream
        }
    };
    enable_steamvr_driver_at(addr, target.driver_id())?;
    disable_competitors(addr, target, list.as_ref())
}

/// Applies an explicit choice even when SteamVR hasn't loaded the new registration yet.
pub fn select_steamvr_driver_at(
    addr: SocketAddr,
    target: SteamVrDriverProvider,
) -> Result<(), String> {
    let enabled = enable_steamvr_driver_at(addr, target.driver_id());
    let list = fetch_driver_list(addr).ok();
    enabled.and(disable_competitors(addr, target, list.as_ref()))
}

fn disable_competitors(
    addr: SocketAddr,
    target: SteamVrDriverProvider,
    list: Option<&DriverList>,
) -> Result<(), String> {
    let other = target.other();
    let installed = list.map(|list| match other {
        SteamVrDriverProvider::Bundled => list.report.bundled_installed,
        SteamVrDriverProvider::Upstream => list.report.upstream_installed,
    });
    let opposite = disable_driver(addr, other.driver_id(), installed);
    let legacy = disable_driver(
        addr,
        LEGACY_BUNDLED_DRIVER_ID,
        list.map(|list| list.legacy_installed),
    );
    opposite.and(legacy)
}

/// Disables `driver` via SteamVR's local web helper without uninstalling it.
pub fn disable_steamvr_driver_at(addr: SocketAddr, driver: &str) -> Result<(), String> {
    disable_driver(addr, driver, Some(true))
}

fn disable_driver(addr: SocketAddr, driver: &str, installed: Option<bool>) -> Result<(), String> {
    let escaped = json_escape(driver);
    let body = format!(r#"{{"driver":"{escaped}","enable":false}}"#);
    let (status, _) = http_request(addr, "POST", "/drivers/setenable", Some(&body))?;
    if (200..300).contains(&status)
        || (status == 404 && installed != Some(true))
        || (driver == LEGACY_BUNDLED_DRIVER_ID && installed == Some(false))
    {
        return Ok(());
    }
    Err(format!(
        "failed to disable SteamVR driver \"{driver}\" (HTTP {status})"
    ))
}

/// Unblocks and enables `driver` against `addr` (exposed for deterministic tests).
pub fn enable_steamvr_driver_at(addr: SocketAddr, driver: &str) -> Result<(), String> {
    let escaped = json_escape(driver);
    let unblock_body = format!(r#"{{"driver":"{escaped}"}}"#);
    let (status, _) = http_request(addr, "POST", "/drivers/unblock", Some(&unblock_body))?;
    if !(200..300).contains(&status) {
        return Err(format!(
            "failed to unblock SteamVR driver \"{driver}\" (HTTP {status})"
        ));
    }
    let enable_body = format!(r#"{{"driver":"{escaped}","enable":true}}"#);
    let (status, _) = http_request(addr, "POST", "/drivers/setenable", Some(&enable_body))?;
    if !(200..300).contains(&status) {
        return Err(format!(
            "failed to enable SteamVR driver \"{driver}\" (HTTP {status})"
        ));
    }
    Ok(())
}

fn http_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<(u16, String), String> {
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
        .map_err(|err| format!("connect {addr}: {err}"))?;
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let payload = body.unwrap_or("");
    let content_headers = if body.is_some() {
        format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        )
    } else {
        String::new()
    };
    let request = format!(
        "{method} {path} HTTP/1.1\r\n\
         Host: {addr}\r\n\
         Referer: http://127.0.0.1:27062/dashboard/index.html\r\n\
         {content_headers}\
         Connection: close\r\n\r\n\
         {payload}"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| format!("write {path}: {err}"))?;

    let mut raw = Vec::with_capacity(2048);
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if raw.len() + n > MAX_HTTP_BYTES {
                    return Err("SteamVR HTTP response exceeded size cap".into());
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(format!("read {path}: {err}")),
        }
    }

    let text = String::from_utf8_lossy(&raw);
    let (head, rest) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response from SteamVR".to_owned())?;
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| format!("invalid HTTP status line: {status_line}"))?;
    let is_chunked = lines.any(|line| {
        line.split_once(':').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
        })
    });
    let decoded = if is_chunked {
        decode_chunked(rest)
    } else {
        rest.to_owned()
    };
    Ok((status, decoded))
}

fn decode_chunked(mut input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    while let Some((len_hex, after_len)) = input.split_once("\r\n") {
        let len_str = len_hex.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(len_str, 16) else {
            break;
        };
        if len == 0 || after_len.len() < len {
            break;
        }
        out.push_str(&after_len[..len]);
        input = after_len[len..].strip_prefix("\r\n").unwrap_or("");
    }
    out
}

pub(crate) fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Minimal pure-std RFC 8259 parser for SteamVR's `/drivers/list.json` schema.
fn parse_driver_list_json(body: &str) -> Result<DriverList, String> {
    let mut p = MiniJson::new(body);
    let root = p
        .parse_value(0)
        .ok_or_else(|| "invalid SteamVR driver list JSON".to_owned())?;
    let MiniVal::Object(fields) = root else {
        return Err("SteamVR driver list root must be a JSON object".into());
    };
    let jsonid = fields
        .iter()
        .find(|(k, _)| k == "jsonid")
        .and_then(|(_, v)| v.as_str());
    if jsonid != Some("vr_driver_list") {
        return Err("unexpected SteamVR driver list jsonid".into());
    }
    let drivers = fields
        .iter()
        .find(|(k, _)| k == "drivers")
        .and_then(|(_, v)| match v {
            MiniVal::Array(items) => Some(items.as_slice()),
            _ => None,
        })
        .ok_or_else(|| "missing drivers array in SteamVR response".to_owned())?;

    let find_driver = |target: &str| {
        drivers.iter().find_map(|drv| {
            let MiniVal::Object(obj) = drv else {
                return None;
            };
            let manifest = obj
                .iter()
                .find(|(k, _)| k == "manifest")
                .and_then(|(_, v)| {
                    if let MiniVal::Object(m) = v {
                        Some(m)
                    } else {
                        None
                    }
                })?;
            let name = manifest
                .iter()
                .find(|(k, _)| k == "name")
                .and_then(|(_, v)| v.as_str())?;
            (name == target).then_some(obj)
        })
    };

    let bundled = find_driver(BUNDLED_DRIVER_ID);
    let legacy_bundled = find_driver(LEGACY_BUNDLED_DRIVER_ID);
    let upstream = find_driver(UPSTREAM_DRIVER_ID);
    let standable = find_driver("standable");
    let bool_field = |obj: &[(String, MiniVal)], key: &str, default: bool| {
        obj.iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| v.as_bool())
            .unwrap_or(default)
    };
    let bundled_installed = bundled.is_some();
    let bundled_blocked = bundled.is_some_and(|obj| bool_field(obj, "blocked_by_safe_mode", false));
    let bundled_enabled = bundled.is_some_and(|obj| bool_field(obj, "enabled", true));

    let legacy_installed = legacy_bundled.is_some();
    let legacy_blocked =
        legacy_bundled.is_some_and(|obj| bool_field(obj, "blocked_by_safe_mode", false));
    let legacy_enabled = legacy_bundled.is_some_and(|obj| bool_field(obj, "enabled", true));

    let upstream_installed = upstream.is_some();
    let upstream_blocked =
        upstream.is_some_and(|obj| bool_field(obj, "blocked_by_safe_mode", false));
    let upstream_enabled = upstream.is_some_and(|obj| bool_field(obj, "enabled", true));

    let bundled_ready = bundled_installed && bundled_enabled && !bundled_blocked;
    let legacy_ready = legacy_installed && legacy_enabled && !legacy_blocked;
    let upstream_ready = upstream_installed && upstream_enabled && !upstream_blocked;
    let active_provider = if bundled_ready || legacy_ready {
        Some(SteamVrDriverProvider::Bundled)
    } else if upstream_ready {
        Some(SteamVrDriverProvider::Upstream)
    } else {
        None
    };
    let conflict_both_enabled =
        ((bundled_ready || legacy_ready) && upstream_ready) || (bundled_ready && legacy_ready);

    let any_installed = bundled_installed || legacy_installed || upstream_installed;
    let any_enabled = !any_installed || bundled_enabled || legacy_enabled || upstream_enabled;
    let any_blocked = !bundled_ready
        && !legacy_ready
        && !upstream_ready
        && (bundled_blocked || legacy_blocked || upstream_blocked);

    let report = SteamVrDriversReport {
        compatible_driver_installed: any_installed,
        compatible_driver_blocked_by_safe_mode: any_blocked,
        compatible_driver_enabled: any_enabled,
        standable_installed: standable.is_some(),
        bundled_installed,
        bundled_blocked_by_safe_mode: bundled_blocked,
        bundled_enabled,
        upstream_installed,
        upstream_blocked_by_safe_mode: upstream_blocked,
        upstream_enabled,
        active_provider,
        conflict_both_enabled,
    };
    Ok(DriverList {
        report,
        legacy_installed,
    })
}

enum MiniVal {
    Null,
    Bool(bool),
    Number,
    Str(String),
    Array(Vec<Self>),
    Object(Vec<(String, Self)>),
}

impl MiniVal {
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

struct MiniJson<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> MiniJson<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn ws(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self, depth: usize) -> Option<MiniVal> {
        if depth > 32 {
            return None;
        }
        self.ws();
        match *self.bytes.get(self.pos)? {
            b'"' => self.parse_string().map(MiniVal::Str),
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b't' if self.bytes.get(self.pos..self.pos + 4) == Some(b"true") => {
                self.pos += 4;
                Some(MiniVal::Bool(true))
            }
            b'f' if self.bytes.get(self.pos..self.pos + 5) == Some(b"false") => {
                self.pos += 5;
                Some(MiniVal::Bool(false))
            }
            b'n' if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") => {
                self.pos += 4;
                Some(MiniVal::Null)
            }
            b'-' | b'0'..=b'9' => {
                while self
                    .bytes
                    .get(self.pos)
                    .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    self.pos += 1;
                }
                Some(MiniVal::Number)
            }
            _ => None,
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            match b {
                b'"' => return Some(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.pos..self.pos + 4)?)
                                .ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.pos += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return None,
                    }
                }
                _ => {
                    self.pos -= 1;
                    let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                    let ch = rest.chars().next()?;
                    self.pos += ch.len_utf8();
                    out.push(ch);
                }
            }
        }
        None
    }

    fn parse_array(&mut self, depth: usize) -> Option<MiniVal> {
        self.pos += 1;
        self.ws();
        let mut items = Vec::new();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Some(MiniVal::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(MiniVal::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Option<MiniVal> {
        self.pos += 1;
        self.ws();
        let mut fields = Vec::new();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Some(MiniVal::Object(fields));
        }
        loop {
            self.ws();
            let key = self.parse_string()?;
            self.ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            fields.push((key, val));
            self.ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(MiniVal::Object(fields));
                }
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    const UNBLOCK_DANGO: &str = r#"POST /drivers/unblock {"driver":"dangofbt"}"#;
    const UNBLOCK_OFFICIAL: &str = r#"POST /drivers/unblock {"driver":"slimevr"}"#;
    const ENABLE_DANGO: &str = r#"POST /drivers/setenable {"driver":"dangofbt","enable":true}"#;
    const ENABLE_OFFICIAL: &str = r#"POST /drivers/setenable {"driver":"slimevr","enable":true}"#;
    const DISABLE_DANGO: &str = r#"POST /drivers/setenable {"driver":"dangofbt","enable":false}"#;
    const DISABLE_OFFICIAL: &str = r#"POST /drivers/setenable {"driver":"slimevr","enable":false}"#;
    const DISABLE_LEGACY: &str =
        r#"POST /drivers/setenable {"driver":"slimevr_rust","enable":false}"#;
    const EMPTY_LIST: &str = r#"{"jsonid":"vr_driver_list","drivers":[]}"#;

    fn with_web_helper<T>(
        list: &str,
        expected_posts: &[(&str, u16)],
        action: impl FnOnce(SocketAddr) -> T,
    ) -> T {
        use std::io::{BufRead, BufReader};

        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        thread::scope(|scope| {
            let server = scope.spawn(|| {
                let mut posts = expected_posts.iter();
                for stream in listener.incoming() {
                    let mut stream = stream.unwrap();
                    let mut reader = BufReader::new(&stream);
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 {
                        break;
                    }
                    let method_path = line.strip_suffix(" HTTP/1.1\r\n").unwrap();
                    let mut length = 0;
                    let mut referer = false;
                    for header in reader.by_ref().lines() {
                        let header = header.unwrap();
                        if header.is_empty() {
                            break;
                        }
                        if let Some(len) = header.strip_prefix("Content-Length: ") {
                            length = len.parse().unwrap();
                        }
                        referer |= header == "Referer: http://127.0.0.1:27062/dashboard/index.html";
                    }
                    assert!(referer);
                    let (status, body) = if method_path == "GET /drivers/list.json" {
                        (200, list)
                    } else {
                        let mut payload = vec![0; length];
                        reader.read_exact(&mut payload).unwrap();
                        let payload = String::from_utf8(payload).unwrap();
                        let &(expected, status) = posts.next().expect("unexpected POST");
                        assert_eq!(format!("{method_path} {payload}"), expected);
                        (status, "{}")
                    };
                    write!(
                        stream,
                        "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                }
                assert_eq!(posts.len(), 0, "missing POSTs: {:?}", posts.as_slice());
            });
            let result = action(addr);
            drop(TcpStream::connect(addr).unwrap());
            server.join().unwrap();
            result
        })
    }

    #[test]
    fn parses_driver_list_and_posts_unblock_and_enable() {
        let body = r#"{"jsonid":"vr_driver_list","drivers":[{"blocked_by_safe_mode":true,"enabled":false,"manifest":{"name":"slimevr","directory":"C:/slimevr"}},{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"standable","directory":"C:/standable"}}]}"#;
        let report = with_web_helper(
            body,
            &[(UNBLOCK_OFFICIAL, 200), (ENABLE_OFFICIAL, 200)],
            |addr| {
                let report = fetch_steamvr_drivers_at(addr)?;
                enable_steamvr_driver_at(addr, "slimevr").map(|()| report)
            },
        )
        .unwrap();
        assert_eq!(
            report,
            SteamVrDriversReport {
                compatible_driver_installed: true,
                compatible_driver_blocked_by_safe_mode: true,
                compatible_driver_enabled: false,
                standable_installed: true,
                bundled_installed: false,
                bundled_blocked_by_safe_mode: false,
                bundled_enabled: false,
                upstream_installed: true,
                upstream_blocked_by_safe_mode: true,
                upstream_enabled: false,
                active_provider: None,
                conflict_both_enabled: false,
            }
        );
    }

    #[test]
    fn explicit_selection_disables_both_competitors_even_without_list_entries() {
        with_web_helper(
            EMPTY_LIST,
            &[
                (UNBLOCK_DANGO, 200),
                (ENABLE_DANGO, 200),
                (DISABLE_OFFICIAL, 200),
                (DISABLE_LEGACY, 400),
            ],
            |addr| select_steamvr_driver_at(addr, SteamVrDriverProvider::Bundled),
        )
        .unwrap();

        with_web_helper(
            "invalid",
            &[
                (UNBLOCK_OFFICIAL, 200),
                (ENABLE_OFFICIAL, 200),
                (DISABLE_DANGO, 200),
                (DISABLE_LEGACY, 404),
            ],
            |addr| select_steamvr_driver_at(addr, SteamVrDriverProvider::Upstream),
        )
        .unwrap();
    }

    #[test]
    fn explicit_selection_disables_competitors_when_new_driver_is_unknown() {
        let error = with_web_helper(
            EMPTY_LIST,
            &[
                (UNBLOCK_DANGO, 200),
                (ENABLE_DANGO, 404),
                (DISABLE_OFFICIAL, 200),
                (DISABLE_LEGACY, 404),
            ],
            |addr| select_steamvr_driver_at(addr, SteamVrDriverProvider::Bundled),
        )
        .unwrap_err();
        assert!(error.contains("dangofbt"));
    }

    #[test]
    fn installed_competitor_errors_propagate_after_both_disable_attempts() {
        let list = r#"{"jsonid":"vr_driver_list","drivers":[{"manifest":{"name":"slimevr"}},{"manifest":{"name":"slimevr_rust"}}]}"#;
        for (official, legacy, failed) in [(500, 200, "slimevr"), (200, 404, "slimevr_rust")] {
            let error = with_web_helper(
                list,
                &[
                    (UNBLOCK_DANGO, 200),
                    (ENABLE_DANGO, 200),
                    (DISABLE_OFFICIAL, official),
                    (DISABLE_LEGACY, legacy),
                ],
                |addr| select_steamvr_driver_at(addr, SteamVrDriverProvider::Bundled),
            )
            .unwrap_err();
            assert!(error.contains(&format!("\"{failed}\"")));
        }
    }

    #[test]
    fn auto_falls_back_only_on_enable_failure_and_disables_competitors() {
        with_web_helper(
            EMPTY_LIST,
            &[
                (UNBLOCK_DANGO, 404),
                (UNBLOCK_OFFICIAL, 200),
                (ENABLE_OFFICIAL, 200),
                (DISABLE_DANGO, 404),
                (DISABLE_LEGACY, 404),
            ],
            enable_steamvr_driver_auto_at,
        )
        .unwrap();

        let error = with_web_helper(
            "invalid",
            &[
                (UNBLOCK_DANGO, 200),
                (ENABLE_DANGO, 200),
                (DISABLE_OFFICIAL, 500),
                (DISABLE_LEGACY, 404),
            ],
            enable_steamvr_driver_auto_at,
        )
        .unwrap_err();
        assert!(error.contains("500"));
    }

    #[test]
    fn recognizes_bundled_and_legacy_driver_conflicts() {
        let body = r#"{"jsonid":"vr_driver_list","drivers":[{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"dangofbt","directory":"C:/app/drivers/dangofbt"}},{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"slimevr","directory":"C:/slimevr"}}]}"#;
        let report = parse_driver_list_json(body).unwrap().report;
        assert!(report.compatible_driver_installed);
        assert!(report.compatible_driver_enabled);
        assert!(!report.compatible_driver_blocked_by_safe_mode);
        assert!(report.bundled_installed && report.bundled_enabled);
        assert!(report.upstream_installed && report.upstream_enabled);
        assert_eq!(report.active_provider, Some(SteamVrDriverProvider::Bundled));
        assert!(report.conflict_both_enabled);

        let only_bundled = r#"{"jsonid":"vr_driver_list","drivers":[{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"dangofbt","directory":"/opt/dangofbt"}}]}"#;
        let bundled_report = parse_driver_list_json(only_bundled).unwrap().report;
        assert!(bundled_report.compatible_driver_installed);
        assert!(bundled_report.compatible_driver_enabled);
        assert!(!bundled_report.conflict_both_enabled);
        assert_eq!(
            bundled_report.active_provider,
            Some(SteamVrDriverProvider::Bundled)
        );

        let only_legacy = r#"{"jsonid":"vr_driver_list","drivers":[{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"slimevr_rust","directory":"/opt/slimevr_rust"}}]}"#;
        let legacy_report = parse_driver_list_json(only_legacy).unwrap().report;
        assert!(legacy_report.compatible_driver_installed);
        assert!(legacy_report.compatible_driver_enabled);
        assert!(!legacy_report.bundled_installed);
        assert_eq!(
            legacy_report.active_provider,
            Some(SteamVrDriverProvider::Bundled)
        );
        assert!(!legacy_report.conflict_both_enabled);

        let bundled_and_legacy = r#"{"jsonid":"vr_driver_list","drivers":[{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"dangofbt","directory":"/opt/dangofbt"}},{"blocked_by_safe_mode":false,"enabled":true,"manifest":{"name":"slimevr_rust","directory":"/opt/slimevr_rust"}}]}"#;
        let dup_report = parse_driver_list_json(bundled_and_legacy).unwrap().report;
        assert!(dup_report.bundled_installed);
        assert!(dup_report.conflict_both_enabled);
    }

    #[test]
    fn steamvr_exit_tracker_waits_for_grace_tolerates_restarts_and_rearms() {
        let mut tracker = SteamVrExitTracker::new(Duration::from_secs(3));
        let t0 = std::time::Instant::now();

        // Opening the server before SteamVR starts must never fire an exit event.
        assert!(!tracker.observe(false, t0));
        assert!(!tracker.pending_exit());

        // SteamVR starts, then briefly disappears during a restart within the grace period.
        assert!(!tracker.observe(true, t0 + Duration::from_secs(1)));
        assert!(!tracker.observe(false, t0 + Duration::from_secs(2)));
        assert!(tracker.pending_exit());
        assert!(!tracker.observe(false, t0 + Duration::from_secs(4)));
        assert!(!tracker.observe(true, t0 + Duration::from_millis(4500)));
        assert!(!tracker.pending_exit());

        // SteamVR exits past the grace period -> fires once and re-arms cleanly.
        assert!(!tracker.observe(false, t0 + Duration::from_secs(5)));
        assert!(tracker.pending_exit());
        assert!(!tracker.observe(false, t0 + Duration::from_secs(7)));
        assert!(tracker.observe(false, t0 + Duration::from_secs(8)));
        assert!(!tracker.pending_exit());
        assert!(!tracker.observe(false, t0 + Duration::from_secs(12)));

        // Second session also works cleanly.
        assert!(!tracker.observe(true, t0 + Duration::from_secs(20)));
        assert!(!tracker.observe(false, t0 + Duration::from_secs(21)));
        assert!(tracker.observe(false, t0 + Duration::from_secs(24)));
    }
}
