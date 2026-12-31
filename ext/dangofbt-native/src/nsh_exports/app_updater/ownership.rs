use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::discovery::{derive_extensions_origin, is_loopback_http_url, validate_update_url};

pub(in crate::nsh_exports) const UPDATER_CONFIG_ASSET: &str = "nsh-updater.json";
pub(super) const STANDALONE_INVENTORY_ASSET: &str = "standalone-inventory.json";
#[cfg(test)]
pub(super) const UPDATER_CONFIG_REL: &str = "nsh/assets/nsh-updater.json";
#[cfg(test)]
pub(super) const STANDALONE_INVENTORY_REL: &str = "nsh/assets/standalone-inventory.json";
pub(super) const DRIVERS_CURRENT_REL: &str = "drivers/current.txt";
pub(super) const MAX_EXTRA_USER_ENTRIES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::nsh_exports) enum TargetOs {
    Windows,
    Linux,
    MacOs,
    Android,
    Ios,
    Other,
}

impl TargetOs {
    pub(in crate::nsh_exports) const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "android") {
            Self::Android
        } else if cfg!(target_os = "ios") {
            Self::Ios
        } else {
            Self::Other
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DistributionKind {
    WindowsInstalled,
    Standalone,
    StandaloneMixed,
    StandaloneReadonly,
    Managed,
    Mobile,
    Development,
    Unknown,
}

impl DistributionKind {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::WindowsInstalled => "windows-installed",
            Self::Standalone => "standalone",
            Self::StandaloneMixed => "standalone-mixed",
            Self::StandaloneReadonly => "standalone-readonly",
            Self::Managed => "managed",
            Self::Mobile => "mobile",
            Self::Development => "development",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ManagedFormat {
    Flatpak,
    AppImage,
    System,
}

impl ManagedFormat {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Flatpak => "flatpak",
            Self::AppImage => "appimage",
            Self::System => "system",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ProbeEntry {
    pub(super) rel_path: String,
    pub(super) is_dir: bool,
}

impl ProbeEntry {
    pub(super) fn file(path: impl Into<String>) -> Self {
        Self {
            rel_path: path.into(),
            is_dir: false,
        }
    }

    pub(super) fn dir(path: impl Into<String>) -> Self {
        Self {
            rel_path: path.into(),
            is_dir: true,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct InstallProbe {
    pub(super) os: TargetOs,
    pub(super) app_id: String,
    pub(super) running_version: String,
    pub(super) exe_dir: Option<PathBuf>,
    pub(super) flatpak_id: Option<String>,
    pub(super) appimage: Option<String>,
    pub(super) inno_app_path: Option<String>,
    pub(super) dir_writable: bool,
    pub(super) updater_config_bytes: Option<Vec<u8>>,
    pub(super) standalone_inventory_bytes: Option<Vec<u8>>,
    pub(super) entries: Vec<ProbeEntry>,
    pub(super) scan_failed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct OwnershipAssessment {
    pub(super) distribution: DistributionKind,
    pub(super) managed_format: Option<ManagedFormat>,
    pub(super) updater_configured: bool,
    pub(super) can_install_windows_setup: bool,
    pub(super) can_install_standalone: bool,
    pub(super) available_channels: Vec<String>,
    pub(super) channel_urls: BTreeMap<String, String>,
    pub(super) extensions_origin: Option<String>,
    pub(super) extra_user_entries: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StandaloneInventory {
    schema_version: u32,
    distribution: String,
    platform: String,
    app_id: String,
    version: String,
    #[allow(
        dead_code,
        reason = "deserialized to validate standalone-inventory schema contract"
    )]
    build: u64,
    files: Vec<String>,
}

#[derive(Debug, Default)]
struct ParsedUpdaterSummary {
    configured: bool,
    available_channels: Vec<String>,
    channel_urls: BTreeMap<String, String>,
    extensions_origin: Option<String>,
}

impl InstallProbe {
    pub(super) fn updater_config(&self) -> Result<nsh_updater::Config, String> {
        let bytes = self
            .updater_config_bytes
            .as_deref()
            .ok_or_else(|| "no packaged updater configuration".to_owned())?;
        let config = nsh_updater::Config::parse(bytes)
            .map_err(|err| format!("invalid packaged updater configuration: {err}"))?;
        if config.id != self.app_id {
            return Err("packaged updater configuration does not match app id".into());
        }
        if config.version != self.running_version {
            return Err("packaged updater configuration does not match running version".into());
        }
        if !config.has_source() || config.public_key.is_none() {
            return Err("packaged updater configuration requires a signed feed".into());
        }
        Ok(config)
    }
}

fn parse_updater_summary(probe: &InstallProbe) -> ParsedUpdaterSummary {
    let Ok(config) = probe.updater_config() else {
        return ParsedUpdaterSummary::default();
    };
    let mut channels = Vec::with_capacity(config.channels.len() + 1);
    let mut channel_urls = BTreeMap::new();
    channels.push("stable".to_owned());
    let stable_url = config.manifest_url();
    if validate_update_url(&stable_url, is_loopback_http_url(&stable_url)).is_ok() {
        channel_urls.insert("stable".to_owned(), stable_url);
    }
    for (name, url) in &config.channels {
        if name != "stable" {
            channels.push(name.clone());
            if validate_update_url(url, is_loopback_http_url(url)).is_ok() {
                channel_urls.insert(name.clone(), url.clone());
            }
        }
    }
    let extensions_origin = config.url.as_deref().and_then(derive_extensions_origin);
    ParsedUpdaterSummary {
        configured: true,
        available_channels: channels,
        channel_urls,
        extensions_origin,
    }
}

fn is_valid_relative_posix_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.ends_with('/') || path.contains('\\') {
        return false;
    }
    path.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn parse_valid_inventory(bytes: &[u8], expected_app_id: &str) -> Option<StandaloneInventory> {
    let inv: StandaloneInventory = serde_json::from_slice(bytes).ok()?;
    if inv.schema_version != 1
        || inv.distribution != "standalone"
        || inv.app_id != expected_app_id
        || inv.platform.trim().is_empty()
        || inv.version.trim().is_empty()
        || inv.files.is_empty()
    {
        return None;
    }
    if !inv
        .files
        .iter()
        .all(|entry| is_valid_relative_posix_path(entry))
    {
        return None;
    }
    Some(inv)
}

fn normalize_rel_path(path: &str) -> String {
    let replaced = path.replace('\\', "/");
    let trimmed = replaced.trim_start_matches("./").trim_end_matches('/');
    trimmed.to_owned()
}

fn match_key(path: &str, case_insensitive: bool) -> String {
    let normalized = normalize_rel_path(path);
    if case_insensitive {
        normalized.to_ascii_lowercase()
    } else {
        normalized
    }
}

fn is_transient_updater_path(path: &str, case_insensitive: bool) -> bool {
    let normalized = normalize_rel_path(path);
    normalized.split('/').any(|component| {
        if case_insensitive {
            component.to_ascii_lowercase().starts_with(".nsh-updater-")
        } else {
            component.starts_with(".nsh-updater-")
        }
    })
}

pub(super) fn normalize_windows_path(raw: &str) -> String {
    let trimmed = raw.trim();
    let stripped = if let Some(unc) = trimmed
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| trimmed.strip_prefix(r"\\?\unc\"))
    {
        format!(r"\\{unc}")
    } else if let Some(rest) = trimmed.strip_prefix(r"\\?\") {
        rest.to_owned()
    } else {
        trimmed.to_owned()
    };
    let mut normalized = stripped.replace('/', r"\");
    while normalized.len() > 1 && normalized.ends_with('\\') {
        let bytes = normalized.as_bytes();
        if normalized.len() == 3 && bytes[1] == b':' {
            break;
        }
        normalized.pop();
    }
    normalized
}

pub(super) fn windows_paths_equal(a: &str, b: &str) -> bool {
    let left = normalize_windows_path(a);
    let right = normalize_windows_path(b);
    !left.is_empty() && left.eq_ignore_ascii_case(&right)
}

fn is_linux_system_managed_path(dir: &Path) -> bool {
    let text = dir.to_string_lossy();
    let normalized = text.trim_end_matches('/');
    matches!(normalized, "/usr" | "/opt" | "/app")
        || normalized.starts_with("/usr/")
        || normalized.starts_with("/opt/")
        || normalized.starts_with("/app/")
}

fn build_expected_sets(
    files: &[String],
    case_insensitive: bool,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut expected_files = BTreeSet::new();
    let mut expected_dirs = BTreeSet::new();
    for file in files {
        let key = match_key(file, case_insensitive);
        if key.is_empty() {
            continue;
        }
        let mut cursor = key.as_str();
        while let Some((parent, _)) = cursor.rsplit_once('/') {
            if !expected_dirs.insert(parent.to_owned()) {
                break;
            }
            cursor = parent;
        }
        expected_files.insert(key);
    }
    (expected_files, expected_dirs)
}

fn find_extra_user_entries(
    entries: &[ProbeEntry],
    inventory: &StandaloneInventory,
    case_insensitive: bool,
) -> Vec<String> {
    let (expected_files, expected_dirs) = build_expected_sets(&inventory.files, case_insensitive);
    let mut extra_dir_keys = BTreeSet::new();
    let mut extra_display = BTreeSet::new();

    for entry in entries {
        if !entry.is_dir {
            continue;
        }
        let norm = normalize_rel_path(&entry.rel_path);
        if norm.is_empty() || is_transient_updater_path(&norm, case_insensitive) {
            continue;
        }
        let key = match_key(&norm, case_insensitive);
        if !expected_dirs.contains(&key) {
            extra_dir_keys.insert(key);
            extra_display.insert(format!("{norm}/"));
        }
    }

    for entry in entries {
        if entry.is_dir {
            continue;
        }
        let norm = normalize_rel_path(&entry.rel_path);
        if norm.is_empty() || is_transient_updater_path(&norm, case_insensitive) {
            continue;
        }
        let key = match_key(&norm, case_insensitive);
        if expected_files.contains(&key) {
            continue;
        }
        let covered_by_extra_dir = extra_dir_keys.iter().any(|dir| {
            key.starts_with(dir.as_str()) && key.as_bytes().get(dir.len()).copied() == Some(b'/')
        });
        if !covered_by_extra_dir {
            extra_display.insert(norm);
        }
    }

    extra_display
        .into_iter()
        .take(MAX_EXTRA_USER_ENTRIES)
        .collect()
}

pub(super) fn classify_installation(probe: &InstallProbe) -> OwnershipAssessment {
    let updater = parse_updater_summary(probe);

    if matches!(probe.os, TargetOs::Android | TargetOs::Ios) {
        return OwnershipAssessment {
            distribution: DistributionKind::Mobile,
            managed_format: None,
            updater_configured: updater.configured,
            can_install_windows_setup: false,
            can_install_standalone: false,
            available_channels: updater.available_channels,
            channel_urls: updater.channel_urls,
            extensions_origin: updater.extensions_origin,
            extra_user_entries: Vec::new(),
        };
    }

    if probe.os == TargetOs::Linux {
        let managed = if probe
            .flatpak_id
            .as_deref()
            .is_some_and(|id| !id.trim().is_empty())
        {
            Some(ManagedFormat::Flatpak)
        } else if probe
            .appimage
            .as_deref()
            .is_some_and(|path| !path.trim().is_empty())
        {
            Some(ManagedFormat::AppImage)
        } else if probe
            .exe_dir
            .as_deref()
            .is_some_and(is_linux_system_managed_path)
        {
            Some(ManagedFormat::System)
        } else {
            None
        };
        if let Some(format) = managed {
            return OwnershipAssessment {
                distribution: DistributionKind::Managed,
                managed_format: Some(format),
                updater_configured: updater.configured,
                can_install_windows_setup: false,
                can_install_standalone: false,
                available_channels: updater.available_channels,
                channel_urls: updater.channel_urls,
                extensions_origin: updater.extensions_origin,
                extra_user_entries: Vec::new(),
            };
        }
    }

    if probe.scan_failed {
        return OwnershipAssessment {
            distribution: DistributionKind::Unknown,
            managed_format: None,
            updater_configured: updater.configured,
            can_install_windows_setup: false,
            can_install_standalone: false,
            available_channels: updater.available_channels,
            channel_urls: updater.channel_urls,
            extensions_origin: updater.extensions_origin,
            extra_user_entries: Vec::new(),
        };
    }

    let case_insensitive = probe.os == TargetOs::Windows;
    let has_entry = |needle: &str| {
        let expected = match_key(needle, case_insensitive);
        probe
            .entries
            .iter()
            .any(|entry| !entry.is_dir && match_key(&entry.rel_path, case_insensitive) == expected)
    };
    let has_drivers_current = has_entry(DRIVERS_CURRENT_REL);
    let has_uninstaller = has_entry("unins000.exe") || has_entry("unins000.dat");
    let has_any_installer_marker = has_drivers_current || has_uninstaller;
    let has_updater_file = probe.updater_config_bytes.is_some();
    let has_inventory_file = probe.standalone_inventory_bytes.is_some();

    let inno_matches = probe.os == TargetOs::Windows
        && probe
            .exe_dir
            .as_deref()
            .zip(probe.inno_app_path.as_deref())
            .is_some_and(|(exe_dir, inno_dir)| {
                windows_paths_equal(&exe_dir.to_string_lossy(), inno_dir)
            });

    if probe.os == TargetOs::Windows && inno_matches && has_drivers_current && !has_inventory_file {
        return OwnershipAssessment {
            distribution: DistributionKind::WindowsInstalled,
            managed_format: None,
            updater_configured: updater.configured,
            can_install_windows_setup: updater.configured,
            can_install_standalone: false,
            available_channels: updater.available_channels,
            channel_urls: updater.channel_urls,
            extensions_origin: updater.extensions_origin,
            extra_user_entries: Vec::new(),
        };
    }

    if let Some(inv_bytes) = probe.standalone_inventory_bytes.as_deref()
        && !has_any_installer_marker
    {
        if let Some(inventory) = parse_valid_inventory(inv_bytes, &probe.app_id) {
            let extra_user_entries =
                find_extra_user_entries(&probe.entries, &inventory, case_insensitive);
            if !extra_user_entries.is_empty() {
                return OwnershipAssessment {
                    distribution: DistributionKind::StandaloneMixed,
                    managed_format: None,
                    updater_configured: updater.configured,
                    can_install_windows_setup: false,
                    can_install_standalone: false,
                    available_channels: updater.available_channels,
                    channel_urls: updater.channel_urls,
                    extensions_origin: updater.extensions_origin,
                    extra_user_entries,
                };
            }
            if !probe.dir_writable {
                return OwnershipAssessment {
                    distribution: DistributionKind::StandaloneReadonly,
                    managed_format: None,
                    updater_configured: updater.configured,
                    can_install_windows_setup: false,
                    can_install_standalone: false,
                    available_channels: updater.available_channels,
                    channel_urls: updater.channel_urls,
                    extensions_origin: updater.extensions_origin,
                    extra_user_entries: Vec::new(),
                };
            }
            if updater.configured && matches!(probe.os, TargetOs::Windows | TargetOs::Linux) {
                return OwnershipAssessment {
                    distribution: DistributionKind::Standalone,
                    managed_format: None,
                    updater_configured: true,
                    can_install_windows_setup: false,
                    can_install_standalone: true,
                    available_channels: updater.available_channels,
                    channel_urls: updater.channel_urls,
                    extensions_origin: updater.extensions_origin,
                    extra_user_entries: Vec::new(),
                };
            }
        }
        return OwnershipAssessment {
            distribution: DistributionKind::Unknown,
            managed_format: None,
            updater_configured: updater.configured,
            can_install_windows_setup: false,
            can_install_standalone: false,
            available_channels: updater.available_channels,
            channel_urls: updater.channel_urls,
            extensions_origin: updater.extensions_origin,
            extra_user_entries: Vec::new(),
        };
    }

    if !has_updater_file && !has_inventory_file && !has_any_installer_marker && !inno_matches {
        return OwnershipAssessment {
            distribution: DistributionKind::Development,
            managed_format: None,
            updater_configured: false,
            can_install_windows_setup: false,
            can_install_standalone: false,
            available_channels: Vec::new(),
            channel_urls: BTreeMap::new(),
            extensions_origin: None,
            extra_user_entries: Vec::new(),
        };
    }

    OwnershipAssessment {
        distribution: DistributionKind::Unknown,
        managed_format: None,
        updater_configured: updater.configured,
        can_install_windows_setup: false,
        can_install_standalone: false,
        available_channels: updater.available_channels,
        channel_urls: updater.channel_urls,
        extensions_origin: updater.extensions_origin,
        extra_user_entries: Vec::new(),
    }
}

pub(super) fn resolve_current_exe_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let text = exe.to_string_lossy();
    let cleaned = match text.strip_suffix(" (deleted)") {
        Some(path) => PathBuf::from(path),
        None => exe,
    };
    cleaned.parent().map(Path::to_path_buf)
}

pub(in crate::nsh_exports) fn resources_dir_for_exe_dir(os: TargetOs, exe_dir: &Path) -> PathBuf {
    if os == TargetOs::MacOs
        && let Some(contents) = exe_dir.parent()
        && exe_dir.file_name().is_some_and(|name| name == "MacOS")
    {
        return contents.join("Resources").join("nsh");
    }
    exe_dir.join("nsh")
}

#[cfg(target_os = "windows")]
pub(super) fn query_hkcu_inno_app_path(app_id: &str) -> Option<String> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::{HSTRING, w};

    let subkey = HSTRING::from(format!(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{app_id}_is1"
    ));
    let mut byte_len: u32 = 0;
    // SAFETY: queries required byte length for a REG_SZ value under HKCU without writing data.
    let size_status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &subkey,
            w!("Inno Setup: App Path"),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut byte_len),
        )
    };
    if size_status != ERROR_SUCCESS || byte_len == 0 {
        return None;
    }
    let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
    let mut out_len = (buf.len() * 2) as u32;
    // SAFETY: `buf` is aligned for UTF-16 and `out_len` bounds its writable byte capacity.
    let read_status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &subkey,
            w!("Inno Setup: App Path"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut out_len),
        )
    };
    if read_status != ERROR_SUCCESS {
        return None;
    }
    let end = buf.iter().position(|&unit| unit == 0).unwrap_or(buf.len());
    let value = String::from_utf16_lossy(&buf[..end]).trim().to_owned();
    (!value.is_empty()).then_some(value)
}

#[cfg(not(target_os = "windows"))]
pub(super) fn query_hkcu_inno_app_path(_app_id: &str) -> Option<String> {
    None
}

fn probe_dir_writable(dir: &Path) -> bool {
    use std::sync::atomic::{AtomicU64, Ordering};
    static PROBE_SEQ: AtomicU64 = AtomicU64::new(1);

    let seq = PROBE_SEQ.fetch_add(1, Ordering::Relaxed);
    let candidate = dir.join(format!(".nsh-updater-probe-{}-{seq}", std::process::id()));
    let created = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&candidate);
    match created {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&candidate);
            true
        }
        Err(_) => false,
    }
}

fn check_marker_file(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("could not inspect {}: {err}", path.display())),
    }
}

pub(super) fn scan_entries_strict(
    root: &Path,
    inventory_files: Option<&[String]>,
    case_insensitive: bool,
) -> Result<Vec<ProbeEntry>, String> {
    let mut entries = Vec::new();
    for marker in [DRIVERS_CURRENT_REL, "unins000.exe", "unins000.dat"] {
        if check_marker_file(&root.join(marker))? {
            entries.push(ProbeEntry::file(marker));
        }
    }
    let Some(files) = inventory_files else {
        return Ok(entries);
    };
    let (_, expected_dirs) = build_expected_sets(files, case_insensitive);
    let mut stack = vec![String::new()];
    let mut extra_count = 0usize;
    while let Some(rel_dir) = stack.pop() {
        let abs_dir = if rel_dir.is_empty() {
            root.to_path_buf()
        } else {
            root.join(&rel_dir)
        };
        let read_dir = fs::read_dir(&abs_dir)
            .map_err(|err| format!("could not read directory {}: {err}", abs_dir.display()))?;
        for item_res in read_dir {
            let item = item_res.map_err(|err| {
                format!(
                    "could not read entry in directory {}: {err}",
                    abs_dir.display()
                )
            })?;
            let name = item.file_name().to_string_lossy().into_owned();
            let rel_path = if rel_dir.is_empty() {
                name
            } else {
                format!("{rel_dir}/{name}")
            };
            if is_transient_updater_path(&rel_path, case_insensitive) {
                continue;
            }
            let file_type = item.file_type().map_err(|err| {
                format!(
                    "could not inspect entry type for {}: {err}",
                    item.path().display()
                )
            })?;
            if file_type.is_dir() {
                let key = match_key(&rel_path, case_insensitive);
                entries.push(ProbeEntry::dir(rel_path.clone()));
                if expected_dirs.contains(&key) {
                    stack.push(rel_path);
                } else {
                    extra_count += 1;
                    if extra_count >= MAX_EXTRA_USER_ENTRIES {
                        break;
                    }
                }
            } else {
                entries.push(ProbeEntry::file(rel_path));
            }
        }
    }
    Ok(entries)
}

pub(super) fn read_optional_asset(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("could not read {}: {err}", path.display())),
    }
}

pub(super) fn probe_directory(
    os: TargetOs,
    dir: &Path,
    app_id: &str,
    running_version: &str,
    flatpak_id: Option<String>,
    appimage: Option<String>,
    inno_app_path: Option<String>,
) -> InstallProbe {
    let resources = resources_dir_for_exe_dir(os, dir);
    let assets_dir = resources.join("assets");
    let (updater_config_bytes, updater_read_failed) =
        match read_optional_asset(&assets_dir.join(UPDATER_CONFIG_ASSET)) {
            Ok(bytes) => (bytes, false),
            Err(_) => (None, true),
        };
    let (standalone_inventory_bytes, inventory_read_failed) =
        match read_optional_asset(&assets_dir.join(STANDALONE_INVENTORY_ASSET)) {
            Ok(bytes) => (bytes, false),
            Err(_) => (None, true),
        };
    let parsed_inventory = standalone_inventory_bytes
        .as_deref()
        .and_then(|bytes| parse_valid_inventory(bytes, app_id));
    let is_managed_linux = os == TargetOs::Linux
        && (flatpak_id.is_some() || appimage.is_some() || is_linux_system_managed_path(dir));
    let writable = if is_managed_linux || parsed_inventory.is_none() {
        false
    } else if os == TargetOs::Linux {
        probe_dir_writable(dir) && dir.parent().is_none_or(probe_dir_writable)
    } else {
        probe_dir_writable(dir)
    };
    let (entries, dir_scan_failed) = if is_managed_linux {
        (Vec::new(), false)
    } else {
        match scan_entries_strict(
            dir,
            parsed_inventory.as_ref().map(|inv| inv.files.as_slice()),
            os == TargetOs::Windows,
        ) {
            Ok(scanned) => (scanned, false),
            Err(_) => (Vec::new(), true),
        }
    };
    let scan_failed =
        !is_managed_linux && (updater_read_failed || inventory_read_failed || dir_scan_failed);

    InstallProbe {
        os,
        app_id: app_id.to_owned(),
        running_version: running_version.to_owned(),
        exe_dir: Some(dir.to_path_buf()),
        flatpak_id,
        appimage,
        inno_app_path,
        dir_writable: writable,
        updater_config_bytes,
        standalone_inventory_bytes,
        entries,
        scan_failed,
    }
}

pub(super) fn probe_current_installation(app_id: &str, running_version: &str) -> InstallProbe {
    let os = TargetOs::current();
    if matches!(os, TargetOs::Android | TargetOs::Ios) {
        return InstallProbe {
            os,
            app_id: app_id.to_owned(),
            running_version: running_version.to_owned(),
            exe_dir: None,
            flatpak_id: None,
            appimage: None,
            inno_app_path: None,
            dir_writable: false,
            updater_config_bytes: option_env!("DANGOFBT_MOBILE_UPDATER")
                .filter(|config| !config.is_empty())
                .map(|config| config.as_bytes().to_vec()),
            standalone_inventory_bytes: None,
            entries: Vec::new(),
            scan_failed: false,
        };
    }

    let exe_dir = resolve_current_exe_dir();
    let flatpak_id = std::env::var("FLATPAK_ID")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let appimage = std::env::var("APPIMAGE")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let inno_app_path = query_hkcu_inno_app_path(app_id);

    if let Some(dir) = exe_dir.as_deref() {
        probe_directory(
            os,
            dir,
            app_id,
            running_version,
            flatpak_id,
            appimage,
            inno_app_path,
        )
    } else {
        InstallProbe {
            os,
            app_id: app_id.to_owned(),
            running_version: running_version.to_owned(),
            exe_dir: None,
            flatpak_id,
            appimage,
            inno_app_path,
            dir_writable: false,
            updater_config_bytes: None,
            standalone_inventory_bytes: None,
            entries: Vec::new(),
            scan_failed: false,
        }
    }
}
