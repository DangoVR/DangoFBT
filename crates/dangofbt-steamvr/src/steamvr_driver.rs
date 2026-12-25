//! SteamVR OpenVR driver registration, provider selection and startup updates.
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
    packaged_driver(&drivers_root()?)
}

fn drivers_root() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("drivers"))
}

fn packaged_driver(root: &Path) -> Option<PathBuf> {
    let base = match fs::read_to_string(root.join("current.txt")) {
        Ok(build) => {
            let build = build.trim();
            if !build.starts_with("build-")
                || !build
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return None;
            }
            root.join(build)
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => root.to_owned(),
        Err(_) => return None,
    };
    let dir = base.join(BUNDLED_DRIVER_ID);
    dir.join("driver.vrdrivermanifest").is_file().then_some(dir)
}

/// An explicit provider choice supersedes a pending Windows setup action.
pub fn clear_driver_install_request() -> Result<(), String> {
    if let Some(root) = drivers_root() {
        for name in ["install.pending", "keep"] {
            let path = root.join(name);
            if path.is_file() {
                fs::remove_file(&path).map_err(|err| format!("{}: {err}", path.display()))?;
            }
        }
    }
    Ok(())
}

/// Returns the platform default path to `openvrpaths.vrpath`.
#[must_use]
pub fn default_openvrpaths_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("VR_PATHREG_OVERRIDE").filter(|v| !v.is_empty()) {
        return Some(path.into());
    }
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

/// Reads the trimmed, non-empty `"version"` field from `<driver_dir>/driver.vrdrivermanifest`.
#[must_use]
pub fn manifest_driver_version(driver_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(driver_dir.join("driver.vrdrivermanifest")).ok()?;
    let JsonVal::Object(fields) = parse_json_document(&text)? else {
        return None;
    };
    fields.into_iter().find_map(|(key, value)| match value {
        JsonVal::Str(version) if key == "version" => {
            let trimmed = version.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        _ => None,
    })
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

#[cfg(windows)]
const DRIVER_BINARY: &str = "bin/win64/driver_dangofbt.dll";
#[cfg(not(windows))]
const DRIVER_BINARY: &str = "bin/linux64/driver_dangofbt.so";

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
    let binary = driver_dir.join(DRIVER_BINARY);
    if !binary.is_file() {
        return Err(format!("Missing {}", binary.display()));
    }
    let resolved = driver_dir
        .canonicalize()
        .map_err(|err| format!("{}: {err}", driver_dir.display()))?;
    #[cfg(windows)]
    if let Some(raw) = resolved.to_str() {
        if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
            return Ok(PathBuf::from(format!(r"\\{unc}")));
        }
        if let Some(local) = raw.strip_prefix(r"\\?\") {
            return Ok(PathBuf::from(local));
        }
    }
    Ok(resolved)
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
/// `slimevr_rust`, and upstream `slimevr` OpenVR drivers, without requiring SteamVR to be running.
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
    let mut dirs = config_dirs
        .iter()
        .map(Path::new)
        .filter(|p| p.is_absolute());
    report.steamvr_config_dir = dirs
        .clone()
        .find(|dir| dir.join("steamvr.vrsettings").is_file())
        .or_else(|| dirs.find(|dir| dir.is_dir()))
        .map(Path::to_path_buf);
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
    let canonical = validated_bundle_path(driver_dir)?;
    register_bundle(vrpaths, &canonical, &report, Registration::Explicit)?;
    Ok(canonical)
}

/// Unregisters all registered `dangofbt` and legacy `slimevr_rust` driver entries from SteamVR
/// (never touching upstream `slimevr`).
pub fn unregister_all_bundled_drivers() -> Result<Vec<PathBuf>, String> {
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    unregister_all_bundled_drivers_in(&vrpaths)
}

fn unregister_all_bundled_drivers_in(vrpaths: &Path) -> Result<Vec<PathBuf>, String> {
    let report = inspect_steamvr_driver_paths_in(Some(vrpaths), None);
    replace_registration(vrpaths, None)?;
    let mut removed = report.legacy_bundled_registered_paths;
    removed.extend(report.bundled_registered_paths);
    Ok(removed)
}

/// Outcome of reconciling the bundled SteamVR driver registration on startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverUpdate {
    Ready,
    SteamVrRunning,
    MissingRegistry,
}

/// Reconcile only an existing registration or an explicit, unfinished installer request.
pub fn update_bundled_driver() -> Result<DriverUpdate, String> {
    let root = drivers_root().ok_or("Could not locate the application directory")?;
    let pending = root.join("install.pending").is_file();
    if !pending && root.join("keep").is_file() {
        return Ok(DriverUpdate::Ready);
    }
    let Some(bundle) = discover_bundled_driver_dir() else {
        if pending || root.join("current.txt").is_file() {
            return Err(format!("Missing driver in {}", root.display()));
        }
        return Ok(DriverUpdate::Ready);
    };
    let vrpaths = default_openvrpaths_file().ok_or("Could not locate openvrpaths.vrpath")?;
    let result = update_bundled_driver_in(
        &vrpaths,
        &bundle,
        pending,
        crate::steamvr_status::is_steamvr_process_running,
    )?;
    if pending && result == DriverUpdate::Ready {
        clear_driver_install_request()?;
    }
    Ok(result)
}

fn update_bundled_driver_in(
    vrpaths: &Path,
    bundle: &Path,
    pending: bool,
    running: impl FnOnce() -> bool,
) -> Result<DriverUpdate, String> {
    let report = inspect_steamvr_driver_paths_in(Some(vrpaths), Some(bundle));
    let legacy = !report.legacy_bundled_registered_paths.is_empty();
    let registered = &report.bundled_registered_paths;
    if !pending && !legacy && registered.is_empty() {
        return Ok(DriverUpdate::Ready);
    }
    let canonical = validated_bundle_path(bundle)?;
    if !pending
        && !legacy
        && let [path] = &registered[..]
        && (path == &canonical
            || path
                .canonicalize()
                .is_ok_and(|p| bundle.canonicalize().is_ok_and(|b| b == p)))
    {
        return Ok(DriverUpdate::Ready);
    }
    let registration = if pending {
        Registration::Explicit
    } else if registered.is_empty() {
        Registration::Migration
    } else {
        Registration::Refresh
    };
    if registration != Registration::Explicit
        && let Some(settings) = report.steamvr_settings_file.as_deref()
        && settings.is_file()
    {
        let fields = read_object(settings)?;
        let id = if registered.is_empty() {
            LEGACY_BUNDLED_DRIVER_ID
        } else {
            BUNDLED_DRIVER_ID
        };
        if section_bool(&fields, &format!("driver_{id}"), "enable") == Some(false) {
            return Ok(DriverUpdate::Ready);
        }
    }
    if running() {
        return Ok(DriverUpdate::SteamVrRunning);
    }
    if report.steamvr_settings_file.is_none() {
        return Ok(DriverUpdate::MissingRegistry);
    }
    register_bundle(vrpaths, &canonical, &report, registration)?;
    Ok(DriverUpdate::Ready)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Registration {
    Explicit,
    Migration,
    Refresh,
}

fn register_bundle(
    openvrpaths: &Path,
    canonical: &Path,
    report: &SteamVrDriverPathsReport,
    registration: Registration,
) -> Result<(), String> {
    let settings = report
        .steamvr_settings_file
        .as_deref()
        .ok_or_else(|| format!("Missing SteamVR configuration in {}", openvrpaths.display()))?;
    replace_registration(openvrpaths, Some(canonical))?;
    if registration != Registration::Refresh {
        set_steamvr_driver_provider_in(settings, Some(SteamVrDriverProvider::Bundled))?;
    }
    Ok(())
}

fn read_object(path: &Path) -> Result<Vec<(String, JsonVal)>, String> {
    let raw = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    match parse_json_document(&raw) {
        Some(JsonVal::Object(fields)) => Ok(fields),
        _ => Err(format!("Invalid JSON object in {}", path.display())),
    }
}

// Publish the new path and retire stale copies in one write, even without vrpathreg.
fn replace_registration(vrpaths: &Path, target: Option<&Path>) -> Result<(), String> {
    let mut fields = read_object(vrpaths)?;
    if !fields.iter().any(|(key, value)| {
        key == "runtime"
            && matches!(value, JsonVal::Array(paths)
        if paths.iter().any(|p| matches!(p, JsonVal::Str(path) if Path::new(path).is_absolute())))
    }) {
        return Err(format!("Missing SteamVR runtime in {}", vrpaths.display()));
    }
    let external = match fields.iter_mut().find(|(key, _)| key == "external_drivers") {
        Some((_, value)) => value,
        None => {
            fields.push(("external_drivers".into(), JsonVal::Null));
            &mut fields.last_mut().unwrap().1
        }
    };
    if *external == JsonVal::Null {
        *external = JsonVal::Array(Vec::new());
    }
    let JsonVal::Array(entries) = external else {
        return Err(format!("Invalid external_drivers in {}", vrpaths.display()));
    };
    entries.retain(|entry| !matches!(entry, JsonVal::Str(path)
        if matches!(registered_driver_id(Path::new(path)), Some(BUNDLED_DRIVER_ID | LEGACY_BUNDLED_DRIVER_ID))));
    if let Some(target) = target {
        entries.push(JsonVal::Str(
            target
                .to_str()
                .ok_or("Invalid OpenVR driver path")?
                .to_owned(),
        ));
    }
    save_object(vrpaths, fields)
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
    save_object(settings_path, root_fields)
}

fn save_object(path: &Path, fields: Vec<(String, JsonVal)>) -> Result<(), String> {
    let mut rendered = String::new();
    write_json_value(&JsonVal::Object(fields), 0, &mut rendered);
    rendered.push('\n');
    dangofbt_state::atomic_replace(path, rendered.as_bytes()).map_err(|err| err.to_string())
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

    fn bundle_fixture(tmp: &Path) -> (PathBuf, PathBuf, PathBuf) {
        let _ = fs::remove_dir_all(tmp);
        let root = tmp.join("Dango FBT 测试/drivers");
        let bundle = root.join("build-123/dangofbt");
        fs::create_dir_all(bundle.join(DRIVER_BINARY).parent().unwrap()).unwrap();
        fs::write(bundle.join(DRIVER_BINARY), b"driver").unwrap();
        fs::write(
            bundle.join("driver.vrdrivermanifest"),
            r#"{"name":"dangofbt"}"#,
        )
        .unwrap();
        fs::write(root.join("current.txt"), "build-123").unwrap();
        assert_eq!(packaged_driver(&root).as_ref(), Some(&bundle));
        let vrpaths = tmp.join("openvrpaths.vrpath");
        let config = tmp.join("Steam Library/config");
        fs::create_dir_all(&config).unwrap();
        let settings = config.join("steamvr.vrsettings");
        let p = tmp.to_string_lossy().replace('\\', "/");
        fs::write(&vrpaths, format!(r#"{{"runtime":["{p}/old","{p}/VR 库/SteamVR"],"config":["","{p}/missing","{p}/Steam Library/config"],"external_drivers":null,"version":1}}"#)).unwrap();
        (bundle, vrpaths, settings)
    }

    #[test]
    fn pending_install_waits_for_steamvr_and_registers_without_official_or_vrpathreg() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-install-{}", std::process::id()));
        let (bundle, vrpaths, settings_file) = bundle_fixture(&tmp);
        let missing = tmp.join("missing.vrpath");
        let check = |path: &Path, pending, running| {
            update_bundled_driver_in(path, &bundle, pending, || running).unwrap()
        };
        assert_eq!(check(&missing, true, false), DriverUpdate::MissingRegistry);
        assert_eq!(check(&missing, false, false), DriverUpdate::Ready);
        assert!(!missing.exists());
        let original = fs::read(&vrpaths).unwrap();
        assert_eq!(check(&vrpaths, false, false), DriverUpdate::Ready);
        assert_eq!(check(&vrpaths, true, true), DriverUpdate::SteamVrRunning);
        assert_eq!(fs::read(&vrpaths).unwrap(), original);
        assert!(!settings_file.exists());
        assert_eq!(check(&vrpaths, true, false), DriverUpdate::Ready);
        let registered = inspect_steamvr_driver_paths_in(Some(&vrpaths), None);
        assert_eq!(
            registered.bundled_registered_paths,
            [validated_bundle_path(&bundle).unwrap()]
        );
        assert!(registered.official_detected_paths.is_empty());
        let root = settings(&settings_file);
        assert_eq!(section_bool(&root, "driver_dangofbt", "enable"), Some(true));
        assert_eq!(section_bool(&root, "driver_slimevr", "enable"), Some(false));
        assert_eq!(check(&vrpaths, false, true), DriverUpdate::Ready);
        unregister_all_bundled_drivers_in(&vrpaths).unwrap();
        assert_eq!(check(&vrpaths, false, false), DriverUpdate::Ready);
        assert!(
            inspect_steamvr_driver_paths_in(Some(&vrpaths), None)
                .bundled_registered_paths
                .is_empty()
        );
        fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn incomplete_bundle_and_invalid_registry_leave_existing_paths_intact() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-incomplete-{}", std::process::id()));
        let (bundle, vrpaths, settings_file) = bundle_fixture(&tmp);
        let malformed = r#"{"runtime": [], "external_drivers": "invalid"}"#;
        fs::write(&vrpaths, malformed).unwrap();
        assert!(replace_registration(&vrpaths, Some(&bundle)).is_err());
        assert_eq!(fs::read_to_string(&vrpaths).unwrap(), malformed);
        fs::remove_file(bundle.join(DRIVER_BINARY)).unwrap();
        assert!(
            register_bundled_driver_in(&vrpaths, &bundle)
                .unwrap_err()
                .contains("driver_dangofbt")
        );
        assert!(!settings_file.exists());
        fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn startup_refreshes_stale_paths_without_changing_provider_or_other_drivers() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-stale-{}", std::process::id()));
        let (bundle, vrpaths, settings_file) = bundle_fixture(&tmp);
        let p = tmp.to_string_lossy().replace('\\', "/");
        let official = tmp.join("upstream/dangofbt");
        fs::create_dir_all(&official).unwrap();
        fs::write(
            official.join("driver.vrdrivermanifest"),
            r#"{"name":"slimevr"}"#,
        )
        .unwrap();
        let raw = fs::read_to_string(&vrpaths).unwrap().replace("null", &format!(r#"["{p}/old/dangofbt/","{p}/upstream/dangofbt","{p}/old/slimevr_rust","{p}/third party"]"#));
        fs::write(&vrpaths, &raw).unwrap();
        let check =
            |running| update_bundled_driver_in(&vrpaths, &bundle, false, || running).unwrap();
        fs::write(
            &settings_file,
            r#"{"Driver_DangoFBT":{"enable":false},"driver_slimevr":{"enable":true}}"#,
        )
        .unwrap();
        assert_eq!(check(false), DriverUpdate::Ready);
        assert_eq!(fs::read_to_string(&vrpaths).unwrap(), raw);
        let active = r#"{"Driver_DangoFBT":{"enable":true},"driver_slimevr":{"enable":false},"steamvr":{"foo":12}}"#;
        fs::write(&settings_file, active).unwrap();
        assert_eq!(check(true), DriverUpdate::SteamVrRunning);
        assert_eq!(fs::read_to_string(&vrpaths).unwrap(), raw);
        assert_eq!(check(false), DriverUpdate::Ready);
        assert_eq!(fs::read_to_string(&settings_file).unwrap(), active);
        let paths = inspect_steamvr_driver_paths_in(Some(&vrpaths), None);
        assert_eq!(
            paths.bundled_registered_paths,
            [validated_bundle_path(&bundle).unwrap()]
        );
        assert_eq!(paths.official_detected_paths, [official]);
        assert!(paths.legacy_bundled_registered_paths.is_empty());
        let doc = fs::read_to_string(&vrpaths).unwrap();
        assert!(doc.contains("third party") && doc.contains("\"version\": 1"));
        assert_eq!(check(true), DriverUpdate::Ready);
        assert_eq!(fs::read_to_string(&vrpaths).unwrap(), doc);
        fs::remove_dir_all(tmp).unwrap();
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
        fs::create_dir_all(driver_dir.join(DRIVER_BINARY).parent().unwrap()).unwrap();
        fs::write(driver_dir.join(DRIVER_BINARY), b"driver").unwrap();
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

    #[test]
    fn migration_preserves_legacy_opt_out_and_explicit_registration_overrides_it() {
        let tmp = std::env::temp_dir().join(format!("dangofbt-migrate-{}", std::process::id()));
        let (bundle, vrpaths, settings_file) = bundle_fixture(&tmp);
        let raw = fs::read_to_string(&vrpaths)
            .unwrap()
            .replace("null", r#"["C:\\Old\\SlimeVR_Rust\\"]"#);
        fs::write(&vrpaths, &raw).unwrap();
        let opted_out =
            r#"{"Driver_SlimeVR_Rust":{"enable":false},"driver_slimevr":{"enable":true}}"#;
        fs::write(&settings_file, opted_out).unwrap();
        update_bundled_driver_in(&vrpaths, &bundle, false, || false).unwrap();
        assert_eq!(fs::read_to_string(&vrpaths).unwrap(), raw);
        assert_eq!(fs::read_to_string(&settings_file).unwrap(), opted_out);
        register_bundled_driver_in(&vrpaths, &bundle).unwrap();
        let root = settings(&settings_file);
        assert_eq!(section_bool(&root, "driver_dangofbt", "enable"), Some(true));
        assert_eq!(section_bool(&root, "driver_slimevr", "enable"), Some(false));
        assert_eq!(
            section_bool(&root, "driver_slimevr_rust", "enable"),
            Some(false)
        );
        assert!(
            inspect_steamvr_driver_paths_in(Some(&vrpaths), None)
                .legacy_bundled_registered_paths
                .is_empty()
        );
        fs::write(&vrpaths, &raw).unwrap();
        fs::write(
            &settings_file,
            r#"{"driver_slimevr_rust":{"enable":true},"driver_slimevr":{"enable":true}}"#,
        )
        .unwrap();
        update_bundled_driver_in(&vrpaths, &bundle, false, || false).unwrap();
        assert_eq!(
            section_bool(&settings(&settings_file), "driver_slimevr", "enable"),
            Some(false)
        );
        assert_eq!(
            inspect_steamvr_driver_paths_in(Some(&vrpaths), None)
                .bundled_registered_paths
                .len(),
            1
        );
        fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn manifest_driver_version_reads_trimmed_version_and_rejects_missing_or_blank() {
        let tmp =
            std::env::temp_dir().join(format!("dangofbt-manifest-version-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let missing_dir = tmp.join("missing");
        assert_eq!(manifest_driver_version(&missing_dir), None);

        let manifest = tmp.join("driver.vrdrivermanifest");

        fs::write(
            &manifest,
            r#"{"name": "dangofbt", "version": " 26.12.0-beta.3 "}"#,
        )
        .unwrap();
        assert_eq!(
            manifest_driver_version(&tmp).as_deref(),
            Some("26.12.0-beta.3")
        );

        fs::write(&manifest, r#"{"name": "dangofbt"}"#).unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        fs::write(&manifest, r#"{"name": "dangofbt", "version": ""}"#).unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        fs::write(&manifest, r#"{"name": "dangofbt", "version": " \t\n "}"#).unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        fs::write(&manifest, r#"{"name": "dangofbt", "version": 42}"#).unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        fs::write(
            &manifest,
            r#"{"name": "dangofbt", "nested": {"version": "9.9.9"}}"#,
        )
        .unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        fs::write(&manifest, r#"{"name": "dangofbt", "version": "1.0.0""#).unwrap();
        assert_eq!(manifest_driver_version(&tmp), None);

        let _ = fs::remove_dir_all(&tmp);
    }
}
