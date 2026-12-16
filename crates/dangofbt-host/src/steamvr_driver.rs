//! SteamVR OpenVR driver registration and unregistration via Valve's `vrpathreg`.
//!
//! Only manages our bundled driver (`dangofbt`) and legacy `slimevr_rust` registrations
//! during upgrades, and explicitly refuses to unregister or overwrite an upstream
//! `slimevr` installation.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, SteamVrDriverProvider, UPSTREAM_DRIVER_ID,
};

/// Discovers the packaged `drivers/dangofbt` directory from `DANGOFBT_OPENVR_DRIVER_DIR` /
/// `SLIMEVR_OPENVR_DRIVER_DIR` or alongside the current executable.
#[must_use]
pub fn discover_bundled_driver_dir() -> Option<PathBuf> {
    if let Some(override_dir) = std::env::var_os("DANGOFBT_OPENVR_DRIVER_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_OPENVR_DRIVER_DIR").filter(|v| !v.is_empty()))
    {
        let dir = PathBuf::from(override_dir);
        if dir.join("driver.vrdrivermanifest").is_file() {
            return Some(dir);
        }
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.join("drivers").join(BUNDLED_DRIVER_ID);
    dir.join("driver.vrdrivermanifest").is_file().then_some(dir)
}

/// Returns the platform default path to `openvrpaths.vrpath`.
#[must_use]
pub fn default_openvrpaths_file() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(|dir| PathBuf::from(dir).join("openvr").join("openvrpaths.vrpath"))
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|home| PathBuf::from(home).join(".config"))
            })?;
        Some(base.join("openvr").join("openvrpaths.vrpath"))
    }
}

/// Locates SteamVR's `vrpathreg` executable from an `openvrpaths.vrpath` file.
#[must_use]
pub fn find_vrpathreg_in(openvrpaths_path: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(openvrpaths_path).ok()?;
    for runtime_dir in extract_json_string_array(&text, "runtime") {
        let base = PathBuf::from(runtime_dir);
        #[cfg(windows)]
        let candidates = [
            base.join("bin").join("win64").join("vrpathreg.exe"),
            base.join("bin").join("win32").join("vrpathreg.exe"),
        ];
        #[cfg(not(windows))]
        let candidates = [base.join("bin").join("linux64").join("vrpathreg")];
        for candidate in candidates {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Reads the `"name"` field from `<driver_dir>/driver.vrdrivermanifest`.
#[must_use]
pub fn manifest_driver_name(driver_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(driver_dir.join("driver.vrdrivermanifest")).ok()?;
    extract_json_string_field(&text, "name")
}

fn registered_driver_id(driver_dir: &Path) -> Option<&'static str> {
    let manifest = manifest_driver_name(driver_dir);
    if manifest
        .as_deref()
        .is_some_and(|name| name.eq_ignore_ascii_case(UPSTREAM_DRIVER_ID))
    {
        return Some(UPSTREAM_DRIVER_ID);
    }
    let name = manifest.as_deref().or_else(|| {
        driver_dir
            .to_str()?
            .rsplit(['/', '\\'])
            .find(|s| !s.is_empty())
    })?;
    [BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID]
        .into_iter()
        .find(|id| id.eq_ignore_ascii_case(name))
}

/// Registers `driver_dir` with SteamVR using `vrpathreg adddriver`.
///
/// Refuses to register any directory whose `driver.vrdrivermanifest` `"name"` is not
/// [`BUNDLED_DRIVER_ID`].
pub fn register_driver_with(vrpathreg: &Path, driver_dir: &Path) -> Result<(), String> {
    run_vrpathreg(vrpathreg, "adddriver", &validated_bundle_path(driver_dir)?)
}

fn validated_bundle_path(driver_dir: &Path) -> Result<PathBuf, String> {
    let name = manifest_driver_name(driver_dir).ok_or_else(|| {
        format!(
            "missing driver.vrdrivermanifest in {}",
            driver_dir.display()
        )
    })?;
    if name != BUNDLED_DRIVER_ID {
        return Err(format!(
            "refusing to register unexpected driver \"{name}\" (expected \"{BUNDLED_DRIVER_ID}\")"
        ));
    }
    Ok(driver_dir
        .canonicalize()
        .unwrap_or_else(|_| driver_dir.to_path_buf()))
}

/// Unregisters `driver_dir` from SteamVR using `vrpathreg removedriver`.
///
/// Only unregisters our own [`BUNDLED_DRIVER_ID`] or legacy [`LEGACY_BUNDLED_DRIVER_ID`] entries
/// and explicitly refuses upstream [`UPSTREAM_DRIVER_ID`] directories.
pub fn unregister_driver_with(vrpathreg: &Path, driver_dir: &Path) -> Result<(), String> {
    if !matches!(
        registered_driver_id(driver_dir),
        Some(BUNDLED_DRIVER_ID | LEGACY_BUNDLED_DRIVER_ID)
    ) {
        return Err(format!(
            "refusing to unregister {}: only {BUNDLED_DRIVER_ID} and {LEGACY_BUNDLED_DRIVER_ID} are managed",
            driver_dir.display()
        ));
    }
    run_vrpathreg(vrpathreg, "removedriver", driver_dir)
}

/// Summary of OpenVR driver paths discovered from `openvrpaths.vrpath` and the local bundle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SteamVrDriverPathsReport {
    pub openvr_paths_file: Option<PathBuf>,
    pub steamvr_config_dir: Option<PathBuf>,
    pub steamvr_settings_file: Option<PathBuf>,
    pub bundled_dir: Option<PathBuf>,
    pub bundled_registered_paths: Vec<PathBuf>,
    pub legacy_bundled_registered_paths: Vec<PathBuf>,
    pub official_detected_paths: Vec<PathBuf>,
}

/// Inspects `openvrpaths.vrpath` and the local bundle for registered `dangofbt`, legacy
/// `slimevr_rust`, and official `slimevr` OpenVR drivers, without requiring SteamVR to be running.
#[must_use]
pub fn inspect_steamvr_driver_paths() -> SteamVrDriverPathsReport {
    let vrpaths = default_openvrpaths_file();
    let bundled = discover_bundled_driver_dir();
    inspect_steamvr_driver_paths_in(vrpaths.as_deref(), bundled.as_deref())
}

/// Inspects explicit `openvrpaths.vrpath` and bundled driver paths (exposed for deterministic tests).
#[must_use]
pub fn inspect_steamvr_driver_paths_in(
    openvrpaths: Option<&Path>,
    bundled_dir: Option<&Path>,
) -> SteamVrDriverPathsReport {
    let mut report = SteamVrDriverPathsReport {
        openvr_paths_file: openvrpaths.filter(|p| p.is_file()).map(Path::to_path_buf),
        steamvr_config_dir: None,
        steamvr_settings_file: None,
        bundled_dir: bundled_dir
            .filter(|d| d.join("driver.vrdrivermanifest").is_file())
            .map(Path::to_path_buf),
        bundled_registered_paths: Vec::new(),
        legacy_bundled_registered_paths: Vec::new(),
        official_detected_paths: Vec::new(),
    };
    let Some(vrpaths_file) = report.openvr_paths_file.as_deref() else {
        return report;
    };
    let Ok(text) = fs::read_to_string(vrpaths_file) else {
        return report;
    };
    let config_dirs = extract_json_string_array(&text, "config");
    report.steamvr_config_dir = config_dirs
        .iter()
        .map(PathBuf::from)
        .find(|dir| {
            dir.join("steamvr.vrsettings").is_file() || dir.join("appconfig.json").is_file()
        })
        .or_else(|| config_dirs.first().map(PathBuf::from));
    report.steamvr_settings_file = report
        .steamvr_config_dir
        .as_ref()
        .map(|dir| dir.join("steamvr.vrsettings"));

    for entry in extract_json_string_array(&text, "external_drivers") {
        let path = PathBuf::from(entry);
        match registered_driver_id(&path) {
            Some(BUNDLED_DRIVER_ID) => report.bundled_registered_paths.push(path),
            Some(LEGACY_BUNDLED_DRIVER_ID) => report.legacy_bundled_registered_paths.push(path),
            Some(UPSTREAM_DRIVER_ID) => report.official_detected_paths.push(path),
            _ => {}
        }
    }

    for runtime_dir in extract_json_string_array(&text, "runtime") {
        let builtin = PathBuf::from(runtime_dir)
            .join("drivers")
            .join(UPSTREAM_DRIVER_ID);
        if builtin.join("driver.vrdrivermanifest").is_file() {
            report.official_detected_paths.push(builtin);
        }
    }
    report
}

/// Registers and selects the packaged driver, removing stale and legacy registrations.
pub fn register_bundled_driver_clean() -> Result<PathBuf, String> {
    let driver_dir = discover_bundled_driver_dir()
        .ok_or_else(|| "bundled dangofbt OpenVR driver directory not found".to_owned())?;
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    register_bundled_driver_in(&vrpaths, &driver_dir)
}

fn register_bundled_driver_in(vrpaths: &Path, driver_dir: &Path) -> Result<PathBuf, String> {
    let report = inspect_steamvr_driver_paths_in(Some(vrpaths), Some(driver_dir));
    register_bundle(vrpaths, driver_dir, report, Registration::Explicit)
}

/// Unregisters all registered `dangofbt` and legacy `slimevr_rust` driver entries from SteamVR
/// (never touching upstream `slimevr`).
pub fn unregister_all_bundled_drivers() -> Result<Vec<PathBuf>, String> {
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    unregister_all_bundled_drivers_in(&vrpaths)
}

fn unregister_all_bundled_drivers_in(vrpaths: &Path) -> Result<Vec<PathBuf>, String> {
    let vrpathreg = find_vrpathreg_in(vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    let report = inspect_steamvr_driver_paths_in(Some(vrpaths), None);
    let mut removed = report.legacy_bundled_registered_paths;
    removed.extend(report.bundled_registered_paths);
    for dir in &removed {
        unregister_driver_with(&vrpathreg, dir)?;
    }
    Ok(removed)
}

/// Migrates legacy registrations and selects DangoFBT unless the legacy driver was disabled.
///
/// Returns `Ok(true)` when a legacy registration was migrated, or `Ok(false)` if no migration
/// was needed.
pub fn migrate_legacy_steamvr_driver() -> Result<bool, String> {
    let Some(bundled_dir) = discover_bundled_driver_dir() else {
        return Ok(false);
    };
    let Some(vrpaths) = default_openvrpaths_file() else {
        return Ok(false);
    };
    migrate_legacy_steamvr_driver_in(&vrpaths, &bundled_dir)
}

/// Migrates legacy `slimevr_rust` registrations using explicit `openvrpaths.vrpath` and bundled
/// `dangofbt` driver paths (exposed for deterministic tests).
pub fn migrate_legacy_steamvr_driver_in(
    openvrpaths: &Path,
    bundled_dir: &Path,
) -> Result<bool, String> {
    let report = inspect_steamvr_driver_paths_in(Some(openvrpaths), Some(bundled_dir));
    if report.bundled_dir.is_none() || report.legacy_bundled_registered_paths.is_empty() {
        return Ok(false);
    }
    register_bundle(openvrpaths, bundled_dir, report, Registration::Migration)?;
    Ok(true)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Registration {
    Explicit,
    Migration,
}

fn register_bundle(
    openvrpaths: &Path,
    bundled_dir: &Path,
    report: SteamVrDriverPathsReport,
    registration: Registration,
) -> Result<PathBuf, String> {
    let canonical = validated_bundle_path(bundled_dir)?;
    let vrpathreg = find_vrpathreg_in(openvrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", openvrpaths.display()))?;
    let mut registered = false;
    for existing in report.bundled_registered_paths {
        if existing == canonical || existing.canonicalize().is_ok_and(|path| path == canonical) {
            registered = true;
        } else {
            unregister_driver_with(&vrpathreg, &existing)?;
        }
    }
    if !registered {
        run_vrpathreg(&vrpathreg, "adddriver", &canonical)?;
    }
    if let Some(path) = report.steamvr_settings_file {
        update_provider(&path, Some(SteamVrDriverProvider::Bundled), registration)?;
    }
    // Keep the migration trigger until the replacement and its settings are in place.
    for legacy in report.legacy_bundled_registered_paths {
        unregister_driver_with(&vrpathreg, &legacy)?;
    }
    Ok(canonical)
}

/// Registers the discovered bundled `dangofbt` driver with the local SteamVR runtime.
pub fn register_bundled_driver() -> Result<(), String> {
    register_bundled_driver_clean().map(|_| ())
}

/// Unregisters the discovered bundled `dangofbt` driver from the local SteamVR runtime.
pub fn unregister_bundled_driver() -> Result<(), String> {
    let driver_dir = discover_bundled_driver_dir()
        .ok_or_else(|| "bundled dangofbt OpenVR driver directory not found".to_owned())?;
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    let vrpathreg = find_vrpathreg_in(&vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    unregister_driver_with(&vrpathreg, &driver_dir)
}

fn run_vrpathreg(vrpathreg: &Path, subcmd: &str, driver_dir: &Path) -> Result<(), String> {
    let output = Command::new(vrpathreg)
        .arg(subcmd)
        .arg(driver_dir)
        .output()
        .map_err(|err| format!("failed to run {}: {err}", vrpathreg.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "vrpathreg {subcmd} {} exited with {}: {} {}",
            driver_dir.display(),
            output.status,
            stdout.trim(),
            stderr.trim()
        ));
    }
    Ok(())
}

/// Selects one driver in `steamvr.vrsettings`. `None` disables both bundled IDs
/// without changing the upstream driver's settings.
pub fn set_steamvr_driver_provider_in(
    settings_path: &Path,
    provider: Option<SteamVrDriverProvider>,
) -> Result<(), String> {
    update_provider(settings_path, provider, Registration::Explicit)
}

fn update_provider(
    settings_path: &Path,
    provider: Option<SteamVrDriverProvider>,
    registration: Registration,
) -> Result<(), String> {
    let mut root_fields = if settings_path.is_file() {
        let raw = fs::read_to_string(settings_path)
            .map_err(|err| format!("failed to read {}: {err}", settings_path.display()))?;
        match parse_json_document(&raw) {
            Some(JsonVal::Object(fields)) => fields,
            None if raw.trim().is_empty() => Vec::new(),
            _ => {
                return Err(format!(
                    "failed to parse {} as JSON object",
                    settings_path.display()
                ));
            }
        }
    } else {
        Vec::new()
    };

    let legacy = format!("driver_{LEGACY_BUNDLED_DRIVER_ID}");
    if registration == Registration::Migration
        && section_bool(&root_fields, &legacy, "enable") == Some(false)
    {
        return Ok(());
    }

    set_section_bool(&mut root_fields, &legacy, "enable", false);
    for driver in [
        SteamVrDriverProvider::Bundled,
        SteamVrDriverProvider::Upstream,
    ] {
        if provider.is_none() && driver == SteamVrDriverProvider::Upstream {
            continue;
        }
        let section = format!("driver_{}", driver.driver_id());
        let enabled = provider == Some(driver);
        set_section_bool(&mut root_fields, &section, "enable", enabled);
        if enabled {
            set_section_bool(&mut root_fields, &section, "blocked_by_safe_mode", false);
        }
    }

    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create {}: {err}", parent.display()))?;
    }
    let mut rendered = String::new();
    write_json_value(&JsonVal::Object(root_fields), 0, &mut rendered);
    rendered.push('\n');
    fs::write(settings_path, rendered)
        .map_err(|err| format!("failed to write {}: {err}", settings_path.display()))
}

fn section_bool(root: &[(String, JsonVal)], section: &str, field: &str) -> Option<bool> {
    let (_, JsonVal::Object(entries)) =
        root.iter().find(|(k, _)| k.eq_ignore_ascii_case(section))?
    else {
        return None;
    };
    match entries.iter().find(|(k, _)| k == field)? {
        (_, JsonVal::Bool(value)) => Some(*value),
        _ => None,
    }
}

fn set_section_bool(
    root: &mut Vec<(String, JsonVal)>,
    section_key: &str,
    field_key: &str,
    value: bool,
) {
    if let Some((_, section)) = root
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case(section_key))
    {
        let JsonVal::Object(entries) = section else {
            *section = JsonVal::Object(vec![(field_key.to_owned(), JsonVal::Bool(value))]);
            return;
        };
        if let Some((_, existing)) = entries.iter_mut().find(|(k, _)| k == field_key) {
            *existing = JsonVal::Bool(value);
        } else {
            entries.push((field_key.to_owned(), JsonVal::Bool(value)));
        }
        return;
    }
    root.push((
        section_key.to_owned(),
        JsonVal::Object(vec![(field_key.to_owned(), JsonVal::Bool(value))]),
    ));
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum JsonVal {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    Array(Vec<Self>),
    Object(Vec<(String, Self)>),
}

struct JsonParser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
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

    fn parse_value(&mut self, depth: usize) -> Option<JsonVal> {
        if depth > 64 {
            return None;
        }
        self.ws();
        match *self.bytes.get(self.pos)? {
            b'"' => {
                let (s, rest) = parse_json_string(&self.input[self.pos..])?;
                self.pos = self.input.len() - rest.len();
                Some(JsonVal::Str(s))
            }
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b't' if self.bytes.get(self.pos..self.pos + 4) == Some(b"true") => {
                self.pos += 4;
                Some(JsonVal::Bool(true))
            }
            b'f' if self.bytes.get(self.pos..self.pos + 5) == Some(b"false") => {
                self.pos += 5;
                Some(JsonVal::Bool(false))
            }
            b'n' if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") => {
                self.pos += 4;
                Some(JsonVal::Null)
            }
            b'-' | b'0'..=b'9' => {
                let start = self.pos;
                while self
                    .bytes
                    .get(self.pos)
                    .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    self.pos += 1;
                }
                Some(JsonVal::Number(self.input[start..self.pos].to_owned()))
            }
            _ => None,
        }
    }

    fn parse_array(&mut self, depth: usize) -> Option<JsonVal> {
        self.pos += 1;
        self.ws();
        let mut items = Vec::new();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Some(JsonVal::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(JsonVal::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Option<JsonVal> {
        self.pos += 1;
        self.ws();
        let mut fields = Vec::new();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Some(JsonVal::Object(fields));
        }
        loop {
            self.ws();
            let (key, rest) = parse_json_string(&self.input[self.pos..])?;
            self.pos = self.input.len() - rest.len();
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
                    return Some(JsonVal::Object(fields));
                }
                _ => return None,
            }
        }
    }
}

fn parse_json_document(input: &str) -> Option<JsonVal> {
    let trimmed = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut parser = JsonParser::new(trimmed);
    let val = parser.parse_value(0)?;
    parser.ws();
    (parser.pos == parser.bytes.len()).then_some(val)
}

fn write_json_string(value: &str, out: &mut String) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn write_json_value(val: &JsonVal, depth: usize, out: &mut String) {
    match val {
        JsonVal::Null => out.push_str("null"),
        JsonVal::Bool(true) => out.push_str("true"),
        JsonVal::Bool(false) => out.push_str("false"),
        JsonVal::Number(raw) => out.push_str(raw),
        JsonVal::Str(text) => write_json_string(text, out),
        JsonVal::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (idx, item) in items.iter().enumerate() {
                write_indent(depth + 1, out);
                write_json_value(item, depth + 1, out);
                if idx + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            write_indent(depth, out);
            out.push(']');
        }
        JsonVal::Object(fields) => {
            if fields.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (idx, (key, value)) in fields.iter().enumerate() {
                write_indent(depth + 1, out);
                write_json_string(key, out);
                out.push_str(": ");
                write_json_value(value, depth + 1, out);
                if idx + 1 < fields.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            write_indent(depth, out);
            out.push('}');
        }
    }
}

fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    parse_json_string(after_colon).map(|(s, _)| s)
}

fn extract_json_string_array(json: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let Some(idx) = json.find(&needle) else {
        return Vec::new();
    };
    let rest = &json[idx + needle.len()..];
    let Some(colon) = rest.find(':') else {
        return Vec::new();
    };
    let mut cur = rest[colon + 1..].trim_start();
    if !cur.starts_with('[') {
        return Vec::new();
    }
    cur = &cur[1..];
    let mut out = Vec::new();
    loop {
        cur = cur.trim_start();
        if cur.starts_with(']') || cur.is_empty() {
            break;
        }
        if let Some((s, next)) = parse_json_string(cur) {
            out.push(s);
            cur = next.trim_start();
            if let Some(stripped) = cur.strip_prefix(',') {
                cur = stripped;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    out
}

fn parse_json_string(input: &str) -> Option<(String, &str)> {
    let bytes = input.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    let mut pos = 1;
    let mut out = String::new();
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => return Some((out, &input[pos + 1..])),
            b'\\' => {
                pos += 1;
                let esc = *bytes.get(pos)?;
                pos += 1;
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
                        let hex = std::str::from_utf8(bytes.get(pos..pos + 4)?).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        pos += 4;
                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                    }
                    _ => return None,
                }
            }
            _ => {
                let ch = input[pos..].chars().next()?;
                pos += ch.len_utf8();
                out.push(ch);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_register_or_unregister_upstream_slimevr_driver() {
        let tmp =
            std::env::temp_dir().join(format!("dangofbt-driver-reg-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let upstream_dir = tmp.join("slimevr");
        fs::create_dir_all(&upstream_dir).unwrap();
        fs::write(
            upstream_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr", "alwaysActivate": true}"#,
        )
        .unwrap();

        let fake_vrpathreg = tmp.join("vrpathreg");
        assert!(register_driver_with(&fake_vrpathreg, &upstream_dir).is_err());
        assert!(unregister_driver_with(&fake_vrpathreg, &upstream_dir).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    fn settings(path: &Path) -> Vec<(String, JsonVal)> {
        let Some(JsonVal::Object(root)) = parse_json_document(&fs::read_to_string(path).unwrap())
        else {
            panic!("expected root JSON object");
        };
        root
    }

    #[test]
    fn provider_selection_unblocks_only_the_target_and_unregister_preserves_official() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-provider-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let path = tmp.join("steamvr.vrsettings");
        set_steamvr_driver_provider_in(&path, Some(SteamVrDriverProvider::Bundled)).unwrap();
        assert_eq!(
            section_bool(&settings(&path), "driver_slimevr", "enable"),
            Some(false)
        );
        fs::write(&path, "  \n").unwrap();
        set_steamvr_driver_provider_in(&path, None).unwrap();
        let root = settings(&path);
        assert_eq!(
            section_bool(&root, "driver_dangofbt", "enable"),
            Some(false)
        );
        assert_eq!(
            section_bool(&root, "driver_slimevr_rust", "enable"),
            Some(false)
        );
        assert_eq!(section_bool(&root, "driver_slimevr", "enable"), None);

        fs::write(
            &path,
            r#"{
            "Driver_SlimeVR": {"enable": false, "blocked_by_safe_mode": true, "custom": true},
            "driver_dangofbt": {"enable": true, "blocked_by_safe_mode": true},
            "driver_slimevr_rust": {"enable": true},
            "steamvr": {"allowMultipleDrivers": true}
        }"#,
        )
        .unwrap();
        set_steamvr_driver_provider_in(&path, Some(SteamVrDriverProvider::Upstream)).unwrap();
        let root = settings(&path);
        assert_eq!(section_bool(&root, "Driver_SlimeVR", "enable"), Some(true));
        assert_eq!(
            section_bool(&root, "Driver_SlimeVR", "blocked_by_safe_mode"),
            Some(false)
        );
        assert_eq!(
            section_bool(&root, "driver_dangofbt", "enable"),
            Some(false)
        );
        assert_eq!(
            section_bool(&root, "driver_dangofbt", "blocked_by_safe_mode"),
            Some(true)
        );
        assert_eq!(
            section_bool(&root, "driver_slimevr_rust", "enable"),
            Some(false)
        );
        assert_eq!(section_bool(&root, "driver_slimevr", "custom"), Some(true));
        assert_eq!(
            section_bool(&root, "steamvr", "allowMultipleDrivers"),
            Some(true)
        );
        assert!(root.iter().any(|(key, _)| key == "Driver_SlimeVR"));
        set_steamvr_driver_provider_in(&path, None).unwrap();
        assert_eq!(settings(&path), root);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    fn fake_vrpathreg(tmp: &Path) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;

        let runtime_bin = tmp.join("steamvr/bin/linux64");
        fs::create_dir_all(&runtime_bin).unwrap();
        let vrpathreg = runtime_bin.join("vrpathreg");
        let log_file = tmp.join("vrpathreg.log");
        fs::write(
            &vrpathreg,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"{}\"\n",
                log_file.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&vrpathreg, fs::Permissions::from_mode(0o755)).unwrap();
        (vrpathreg, log_file)
    }

    #[cfg(unix)]
    #[test]
    fn explicit_registration_cleans_stale_paths_and_disables_undetected_official() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-stale-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let (vrpathreg, log) = fake_vrpathreg(&tmp);
        let current = tmp.join("drivers/dangofbt");
        fs::create_dir_all(&current).unwrap();
        fs::write(
            current.join("driver.vrdrivermanifest"),
            r#"{"name":"dangofbt"}"#,
        )
        .unwrap();
        let vrpaths = tmp.join("openvrpaths.vrpath");
        let path = tmp.join("steamvr.vrsettings");
        fs::write(&path, r#"{"driver_slimevr_rust":{"enable":false},"driver_dangofbt":{"enable":false,"blocked_by_safe_mode":true}}"#).unwrap();
        fs::write(&vrpaths, format!(
            r#"{{"runtime":["{0}/steamvr"],"config":["{0}"],"external_drivers":["{0}/drivers/dangofbt/","{0}/old/dangofbt","{0}/old/slimevr_rust/","C:\\Old\\SlimeVR_Rust\\"]}}"#,
            tmp.display()
        )).unwrap();

        assert_eq!(
            register_bundled_driver_in(&vrpaths, &current).unwrap(),
            current.canonicalize().unwrap()
        );
        assert_eq!(
            fs::read_to_string(&log).unwrap(),
            format!(
                "removedriver {0}/old/dangofbt\nremovedriver {0}/old/slimevr_rust/\nremovedriver C:\\Old\\SlimeVR_Rust\\\n",
                tmp.display()
            )
        );
        let root = settings(&path);
        assert_eq!(section_bool(&root, "driver_dangofbt", "enable"), Some(true));
        assert_eq!(
            section_bool(&root, "driver_dangofbt", "blocked_by_safe_mode"),
            Some(false)
        );
        assert_eq!(
            section_bool(&root, "driver_slimevr_rust", "enable"),
            Some(false)
        );
        assert_eq!(section_bool(&root, "driver_slimevr", "enable"), Some(false));

        fs::write(&vrpathreg, "#!/bin/sh\nexit 1\n").unwrap();
        assert!(
            register_bundled_driver_in(&vrpaths, &current)
                .unwrap_err()
                .contains("old/dangofbt")
        );
        assert!(
            migrate_legacy_steamvr_driver_in(&vrpaths, &current)
                .unwrap_err()
                .contains("old/dangofbt")
        );
        fs::write(&vrpaths, format!(r#"{{"runtime":["{0}/steamvr"],"external_drivers":["{0}/drivers/dangofbt","{0}/old/slimevr_rust/"]}}"#, tmp.display())).unwrap();
        assert!(
            register_bundled_driver_in(&vrpaths, &current)
                .unwrap_err()
                .contains("old/slimevr_rust")
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn discovers_vrpathreg_and_registers_and_unregisters_dangofbt_and_legacy() {
        let tmp =
            std::env::temp_dir().join(format!("dangofbt-driver-reg-unix-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let (vrpathreg, log_file) = fake_vrpathreg(&tmp);

        let vrpaths = tmp.join("openvrpaths.vrpath");
        fs::write(
            &vrpaths,
            format!(r#"{{"runtime": ["{}"]}}"#, tmp.join("steamvr").display()),
        )
        .unwrap();
        assert_eq!(find_vrpathreg_in(&vrpaths), Some(vrpathreg.clone()));

        let driver_dir = tmp.join("drivers").join("dangofbt");
        fs::create_dir_all(&driver_dir).unwrap();
        fs::write(
            driver_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "dangofbt", "alwaysActivate": true}"#,
        )
        .unwrap();

        let legacy_dir = tmp.join("drivers").join("slimevr_rust");
        fs::create_dir_all(&legacy_dir).unwrap();
        fs::write(
            legacy_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr_rust", "alwaysActivate": true}"#,
        )
        .unwrap();

        register_driver_with(&vrpathreg, &driver_dir).unwrap();
        unregister_driver_with(&vrpathreg, &driver_dir).unwrap();
        // Refuses to register legacy slimevr_rust, but allows unregistering it during migration.
        assert!(register_driver_with(&vrpathreg, &legacy_dir).is_err());
        unregister_driver_with(&vrpathreg, &legacy_dir).unwrap();

        let recorded = fs::read_to_string(&log_file).unwrap();
        assert!(recorded.contains("adddriver"));
        assert!(recorded.contains("removedriver"));
        assert!(recorded.contains("dangofbt"));
        assert!(recorded.contains("slimevr_rust"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn migration_disables_active_official_driver_but_preserves_legacy_opt_out() {
        let tmp =
            std::env::temp_dir().join(format!("dangofbt-driver-mig-unix-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let (_, log_file) = fake_vrpathreg(&tmp);
        let config_dir = tmp.join("steamvr-config");
        let bundled_dir = tmp.join("drivers").join("dangofbt");
        let legacy_dir = tmp.join("drivers").join("slimevr_rust");
        let official_dir = tmp.join("drivers").join("slimevr");
        fs::create_dir_all(&config_dir).unwrap();
        fs::create_dir_all(&bundled_dir).unwrap();
        fs::create_dir_all(&legacy_dir).unwrap();
        fs::create_dir_all(&official_dir).unwrap();

        fs::write(
            bundled_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "dangofbt", "alwaysActivate": true}"#,
        )
        .unwrap();
        fs::write(
            legacy_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr_rust", "alwaysActivate": true}"#,
        )
        .unwrap();
        fs::write(
            official_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr", "alwaysActivate": true}"#,
        )
        .unwrap();

        let vrsettings = config_dir.join("steamvr.vrsettings");
        fs::write(
            &vrsettings,
            r#"{
  "driver_slimevr": {
    "enable": true
  },
  "driver_dangofbt": {
    "blocked_by_safe_mode": true
  },
  "driver_slimevr_rust": {
    "enable": true,
    "custom": "keep"
  },
  "steamvr": {
    "allowMultipleDrivers": true
  }
}
"#,
        )
        .unwrap();

        let vrpaths = tmp.join("openvrpaths.vrpath");
        fs::write(
            &vrpaths,
            format!(
                r#"{{"config": ["{}"], "external_drivers": ["{}", "{}"], "runtime": ["{}"]}}"#,
                config_dir.display(),
                legacy_dir.display(),
                official_dir.display(),
                tmp.join("steamvr").display()
            ),
        )
        .unwrap();

        let report = inspect_steamvr_driver_paths_in(Some(&vrpaths), Some(&bundled_dir));
        assert_eq!(
            report.legacy_bundled_registered_paths,
            vec![legacy_dir.clone()]
        );
        assert_eq!(report.official_detected_paths, vec![official_dir.clone()]);
        assert!(report.bundled_registered_paths.is_empty());

        assert!(migrate_legacy_steamvr_driver_in(&vrpaths, &bundled_dir).unwrap());

        let recorded = fs::read_to_string(&log_file).unwrap();
        let bundled_canon = bundled_dir.canonicalize().unwrap();
        let lines: Vec<&str> = recorded.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines.contains(&format!("removedriver {}", legacy_dir.display()).as_str()));
        assert!(lines.contains(&format!("adddriver {}", bundled_canon.display()).as_str()));

        let root = settings(&vrsettings);
        assert_eq!(section_bool(&root, "driver_dangofbt", "enable"), Some(true));
        assert_eq!(
            section_bool(&root, "driver_dangofbt", "blocked_by_safe_mode"),
            Some(false)
        );
        assert_eq!(
            section_bool(&root, "driver_slimevr_rust", "enable"),
            Some(false)
        );
        assert_eq!(section_bool(&root, "driver_slimevr", "enable"), Some(false));
        assert_eq!(
            section_bool(&root, "steamvr", "allowMultipleDrivers"),
            Some(true)
        );

        fs::write(&log_file, "").unwrap();
        assert_eq!(
            unregister_all_bundled_drivers_in(&vrpaths).unwrap(),
            vec![legacy_dir.clone()]
        );
        assert_eq!(
            fs::read_to_string(&log_file).unwrap(),
            format!("removedriver {}\n", legacy_dir.display())
        );

        let opted_out =
            r#"{"Driver_SlimeVR_Rust": {"enable": false}, "driver_slimevr": {"enable": true}}"#;
        fs::write(&vrsettings, opted_out).unwrap();
        assert!(migrate_legacy_steamvr_driver_in(&vrpaths, &bundled_dir).unwrap());
        assert_eq!(fs::read_to_string(&vrsettings).unwrap(), opted_out);

        fs::write(
            &vrpaths,
            format!(
                r#"{{"config": ["{}"], "external_drivers": ["{}"], "runtime": ["{}"]}}"#,
                config_dir.display(),
                bundled_dir.display(),
                tmp.join("steamvr").display()
            ),
        )
        .unwrap();
        assert!(!migrate_legacy_steamvr_driver_in(&vrpaths, &bundled_dir).unwrap());

        let _ = fs::remove_dir_all(&tmp);
    }
}
