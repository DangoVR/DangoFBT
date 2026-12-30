//! Discovery and import of SlimeVR configurations
//! (`vrconfig.yml` with `modelVersion >= 14` and v22 JSON directories or files).

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use dangofbt_engine::ImportedConfigPayload;
use dangofbt_state::{
    ConfigStore, DevicesConfig, GlobalConfig, OfficialConfigBundle, OfficialConfigKind,
    OfficialImportSummary, PersistentSnapshot, SettingsProfile, UserProfile,
    parse_classic_vrconfig_yaml, parse_official_config_file,
};

use crate::EngineHandle;
use crate::server_logs::LogLevel;

const OFFICIAL_IDENTIFIERS: &[&str] = &["dev.slimevr.SlimeVR", "SlimeVR"];

/// A SlimeVR configuration directory or file discovered on the local machine.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredOfficialConfig {
    pub path: PathBuf,
    pub label: String,
    pub kind: OfficialConfigKind,
    pub modified_unix_secs: Option<u64>,
    pub summary: OfficialImportSummary,
}

/// How imported settings and user proportions should be placed into profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficialImportMode {
    /// Merge imported settings and proportions into the currently active profiles.
    MergeIntoActiveProfile,
    /// Create new imported profile(s) (using `profile_name` or `"imported"`) and switch to them.
    CreateImportedProfile { profile_name: Option<String> },
}

/// Outcome of applying an [`OfficialConfigBundle`] to [`ConfigStore`] and an optional [`EngineHandle`].
#[derive(Debug, Clone, PartialEq)]
pub struct OfficialImportResult {
    pub active_settings_profile: String,
    pub active_user_profile: String,
    pub imported_settings_profiles: Vec<String>,
    pub imported_user_profiles: Vec<String>,
    pub summary: OfficialImportSummary,
}

/// Scans standard OS locations on Windows, Linux (including Flatpak), and macOS for
/// SlimeVR configurations (`vrconfig.yml` and `v22` split-JSON directories), excluding `exclude_dir`.
#[must_use]
pub fn discover_official_configs(exclude_dir: Option<&Path>) -> Vec<DiscoveredOfficialConfig> {
    let candidates = standard_official_config_dirs();
    discover_official_configs_in_dirs(&candidates, exclude_dir)
}

/// Scans explicit candidate directories for SlimeVR configurations.
#[must_use]
pub fn discover_official_configs_in_dirs(
    candidate_dirs: &[PathBuf],
    exclude_dir: Option<&Path>,
) -> Vec<DiscoveredOfficialConfig> {
    let excluded_canonical = exclude_dir.and_then(|p| fs::canonicalize(p).ok());
    let mut seen_paths = BTreeSet::new();
    let mut discovered = Vec::new();

    for dir in candidate_dirs {
        if let Some(ex) = exclude_dir
            && dir == ex
        {
            continue;
        }
        let canon = fs::canonicalize(dir).ok();
        if let (Some(c), Some(ex)) = (&canon, &excluded_canonical)
            && c == ex
        {
            continue;
        }
        if !dir.is_dir() {
            continue;
        }

        // 1. Check for `v22` split-JSON installation in `dir`.
        if has_v22_files(dir) {
            let dedup_key = canon.clone().unwrap_or_else(|| dir.clone());
            if seen_paths.insert(dedup_key)
                && let Ok(bundle) = load_v22_directory(dir)
            {
                let modified_unix_secs = latest_v22_mtime(dir);
                discovered.push(DiscoveredOfficialConfig {
                    path: dir.clone(),
                    label: format!("SlimeVR (v22) — {}", dir.display()),
                    kind: bundle.kind,
                    modified_unix_secs,
                    summary: bundle.summary,
                });
            }
        }

        // 2. Also check `vrconfig.yml` inside `dir` (an installation upgraded to v22 still keeps
        // its original `vrconfig.yml` with custom Classic bone lengths!).
        let vrconfig = dir.join("vrconfig.yml");
        if vrconfig.is_file() {
            let dedup_key = fs::canonicalize(&vrconfig).unwrap_or_else(|_| vrconfig.clone());
            if seen_paths.insert(dedup_key)
                && let Ok(raw) = fs::read_to_string(&vrconfig)
                && let Ok(bundle) = parse_classic_vrconfig_yaml(&raw)
            {
                let version = match bundle.kind {
                    OfficialConfigKind::ClassicVrConfigYaml { model_version } => model_version,
                    _ => 15,
                };
                discovered.push(DiscoveredOfficialConfig {
                    label: format!("SlimeVR Classic (v{version}) — {}", vrconfig.display()),
                    modified_unix_secs: file_mtime_secs(&vrconfig),
                    path: vrconfig,
                    kind: bundle.kind,
                    summary: bundle.summary,
                });
            }
        }
    }

    discovered.sort_by(|a, b| {
        b.modified_unix_secs
            .cmp(&a.modified_unix_secs)
            .then_with(|| a.path.cmp(&b.path))
    });
    discovered
}

fn standard_official_config_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let env_path = |key: &str| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };

    if let Some(appdata) = env_path("APPDATA") {
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(appdata.join(id));
        }
    }
    if let Some(local_appdata) = env_path("LOCALAPPDATA") {
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(local_appdata.join(id));
        }
        dirs.push(local_appdata.join("Programs/SlimeVR/config"));
        dirs.push(local_appdata.join("Programs/SlimeVR"));
    }
    for key in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(program_files) = env_path(key) {
            for install in [
                "SlimeVR Server",
                "SlimeVR",
                "Steam/steamapps/common/SlimeVR",
            ] {
                let root = program_files.join(install);
                dirs.push(root.join("config"));
                dirs.push(root.join("bin/win64"));
                dirs.push(root);
            }
        }
    }
    for root in [
        env::current_dir().ok(),
        env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf)),
    ]
    .into_iter()
    .flatten()
    {
        dirs.push(root.join("config"));
        dirs.push(root);
    }
    if let Some(xdg_config) = env_path("XDG_CONFIG_HOME") {
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(xdg_config.join(id));
        }
    }
    if let Some(xdg_data) = env_path("XDG_DATA_HOME") {
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(xdg_data.join(id));
        }
    }
    if let Some(home) = env_path("HOME").or_else(|| env_path("USERPROFILE")) {
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(home.join(".config").join(id));
            dirs.push(home.join(".local").join("share").join(id));
            dirs.push(home.join("Library").join("Application Support").join(id));
            dirs.push(home.join("Library").join("Preferences").join(id));
        }
        // Flatpak installation paths (`dev.slimevr.SlimeVR`)
        let flatpak_base = home.join(".var").join("app").join("dev.slimevr.SlimeVR");
        for sub in [
            flatpak_base.join("config").join("dev.slimevr.SlimeVR"),
            flatpak_base.join("data").join("dev.slimevr.SlimeVR"),
            flatpak_base.join(".config").join("dev.slimevr.SlimeVR"),
            flatpak_base.join(".local/share/dev.slimevr.SlimeVR"),
            flatpak_base.join("config").join("SlimeVR"),
            flatpak_base.join("data").join("SlimeVR"),
        ] {
            dirs.push(sub);
        }
        // Windows AppData fallback from USERPROFILE when APPDATA is unset
        let roaming = home.join("AppData").join("Roaming");
        for id in OFFICIAL_IDENTIFIERS {
            dirs.push(roaming.join(id));
        }
    }
    dirs
}

fn has_v22_files(dir: &Path) -> bool {
    dir.join("global.json").is_file()
        || dir.join("devices.json").is_file()
        || has_json_in_any(dir, &["settings", "settings-profiles"])
        || has_json_in_any(dir, &["user", "user-profiles"])
}

fn has_json_in_any(root: &Path, subdirs: &[&str]) -> bool {
    subdirs.iter().any(|sub| {
        fs::read_dir(root.join(sub))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| {
                e.path()
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
    })
}

fn file_mtime_secs(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

fn latest_v22_mtime(dir: &Path) -> Option<u64> {
    let mut best: Option<SystemTime> = None;
    let mut consider = |p: &Path| {
        if let Ok(meta) = fs::metadata(p)
            && let Ok(m) = meta.modified()
        {
            best = Some(best.map_or(m, |prev| prev.max(m)));
        }
    };
    consider(&dir.join("global.json"));
    consider(&dir.join("devices.json"));
    for sub in ["settings", "settings-profiles", "user", "user-profiles"] {
        if let Ok(entries) = fs::read_dir(dir.join(sub)) {
            for entry in entries.flatten() {
                consider(&entry.path());
            }
        }
    }
    best.and_then(|t| t.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs()))
}

/// Loads an [`OfficialConfigBundle`] from either a file (`vrconfig.yml` / `.json`) or a `v22` directory.
pub fn load_official_config_path(path: &Path) -> Result<OfficialConfigBundle, String> {
    let unquoted = path.to_str().and_then(|text| {
        text.strip_prefix('"')
            .and_then(|text| text.strip_suffix('"'))
    });
    let path = unquoted.map_or(path, Path::new);
    if let Some(root) = v22_installation_root(path) {
        return load_v22_directory(root);
    }
    if path.is_dir() {
        if has_v22_files(path) {
            return load_v22_directory(path);
        }
        let vrconfig = path.join("vrconfig.yml");
        if vrconfig.is_file() {
            let raw = fs::read_to_string(&vrconfig)
                .map_err(|e| format!("{}: {e}", vrconfig.display()))?;
            return parse_classic_vrconfig_yaml(&raw)
                .map_err(|e| format!("{}: {e}", vrconfig.display()));
        }
        let config = path.join("config");
        if has_v22_files(&config) || config.join("vrconfig.yml").is_file() {
            return load_official_config_path(&config);
        }
        return Err(format!(
            "{}: directory does not contain vrconfig.yml or SlimeVR v22 JSON files; choose the SlimeVR configuration folder, not the application installation folder",
            path.display()
        ));
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("vrconfig.yml");
    parse_official_config_file(name, &raw).map_err(|e| format!("{}: {e}", path.display()))
}

fn v22_installation_root(path: &Path) -> Option<&Path> {
    if !path.is_file()
        || !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
        return None;
    }
    let parent = path.parent()?;
    let root = if path.file_name().is_some_and(|name| {
        name.eq_ignore_ascii_case("global.json") || name.eq_ignore_ascii_case("devices.json")
    }) {
        parent
    } else if parent.file_name().is_some_and(|name| {
        ["settings", "settings-profiles", "user", "user-profiles"]
            .iter()
            .any(|directory| name.eq_ignore_ascii_case(*directory))
    }) {
        parent.parent()?
    } else {
        return None;
    };
    root.join("global.json").is_file().then_some(root)
}

fn load_v22_directory(dir: &Path) -> Result<OfficialConfigBundle, String> {
    let global = read_optional_doc(&dir.join("global.json"), GlobalConfig::from_json)?;
    let devices = read_optional_doc(&dir.join("devices.json"), DevicesConfig::from_json)?;

    let mut settings_profiles = BTreeMap::new();
    for sub in ["settings", "settings-profiles"] {
        read_profile_dir(
            &dir.join(sub),
            SettingsProfile::from_json,
            &mut settings_profiles,
        )?;
    }

    let mut user_profiles = BTreeMap::new();
    for sub in ["user", "user-profiles"] {
        read_profile_dir(&dir.join(sub), UserProfile::from_json, &mut user_profiles)?;
    }

    if devices.is_none() && settings_profiles.is_empty() && user_profiles.is_empty() {
        return Err(format!(
            "{}: no valid SlimeVR v22 configuration documents found",
            dir.display()
        ));
    }

    if let Some(global) = &global {
        for (kind, selected, present) in [
            (
                "settings",
                &global.selected_settings_profile,
                settings_profiles.is_empty()
                    || settings_profiles.contains_key(&global.selected_settings_profile),
            ),
            (
                "user",
                &global.selected_user_profile,
                user_profiles.is_empty()
                    || user_profiles.contains_key(&global.selected_user_profile),
            ),
        ] {
            if !present {
                return Err(format!(
                    "{}: selected {kind} profile {selected:?} is missing; choose the complete SlimeVR configuration folder",
                    dir.display()
                ));
            }
        }
    }

    let mut bundle = OfficialConfigBundle {
        kind: OfficialConfigKind::RewriteV22Directory,
        global,
        settings_profiles,
        user_profiles,
        devices,
        summary: OfficialImportSummary {
            kind: OfficialConfigKind::RewriteV22Directory,
            user_height_m: None,
            standing_height_m: None,
            custom_bone_count: 0,
            assigned_tracker_count: 0,
            total_tracker_count: 0,
            allowed_udp_count: 0,
            settings_profile_names: Vec::new(),
            user_profile_names: Vec::new(),
            vrc_osc_enabled: false,
            vmc_enabled: false,
            continuous_calibration_enabled: false,
        },
    };
    bundle.recompute_summary(None);
    Ok(bundle)
}

fn read_optional_doc<T>(
    path: &Path,
    parse: fn(&str) -> Result<T, dangofbt_state::ConfigError>,
) -> Result<Option<T>, String> {
    match fs::read_to_string(path) {
        Ok(raw) => parse(raw.trim_start_matches('\u{feff}'))
            .map(Some)
            .map_err(|e| format!("{}: {e}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("{}: {err}", path.display())),
    }
}

fn read_profile_dir<T>(
    dir: &Path,
    parse: fn(&str) -> Result<T, dangofbt_state::ConfigError>,
    out: &mut BTreeMap<String, T>,
) -> Result<(), String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            || !entry.file_type().is_ok_and(|ty| ty.is_file())
        {
            continue;
        }
        let Some(stem) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| valid_profile_name(s))
        else {
            continue;
        };
        let raw = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let parsed = parse(raw.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        out.entry(stem.to_owned()).or_insert(parsed);
    }
    Ok(())
}

fn valid_profile_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0', ':'])
}

fn sanitize_profile_base(raw: Option<&str>) -> String {
    let candidate = raw.map(str::trim).unwrap_or("");
    let cleaned: String = candidate
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        .take(48)
        .collect::<String>()
        .trim()
        .to_owned();
    if cleaned.is_empty() {
        "imported".to_owned()
    } else {
        cleaned
    }
}

fn unique_profile_name(existing: &[String], base: &str) -> String {
    let taken = |candidate: &str| {
        existing
            .iter()
            .any(|item| item.eq_ignore_ascii_case(candidate))
    };
    if !taken(base) {
        return base.to_owned();
    }
    let mut suffix = 2_u32;
    loop {
        let candidate = format!("{base}-{suffix}");
        if !taken(&candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

/// Imports a SlimeVR configuration path (`vrconfig.yml`, `.json`, or `v22` directory) into
/// `store` and immediately synchronizes `engine` when running.
pub fn import_official_config_from_path(
    path: &Path,
    store: &ConfigStore,
    engine: Option<&EngineHandle>,
    mode: OfficialImportMode,
) -> Result<OfficialImportResult, String> {
    let bundle = load_official_config_path(path)?;
    apply_official_config_bundle(&bundle, store, engine, mode)
}

/// Imports raw SlimeVR configuration file contents (`vrconfig.yml` or `.json`) into `store` and
/// immediately synchronizes `engine` when running.
pub fn import_official_config_from_str(
    file_name: &str,
    raw: &str,
    store: &ConfigStore,
    engine: Option<&EngineHandle>,
    mode: OfficialImportMode,
) -> Result<OfficialImportResult, String> {
    let bundle = parse_official_config_file(file_name, raw).map_err(|e| e.to_string())?;
    apply_official_config_bundle(&bundle, store, engine, mode)
}

/// Applies a parsed [`OfficialConfigBundle`] to both the live [`EngineHandle`] (when attached) and
/// durable [`ConfigStore`] files without losing offline tracker configs or recorded poses.
pub fn apply_official_config_bundle(
    bundle: &OfficialConfigBundle,
    store: &ConfigStore,
    engine: Option<&EngineHandle>,
    mode: OfficialImportMode,
) -> Result<OfficialImportResult, String> {
    if bundle.settings_profiles.is_empty()
        && bundle.user_profiles.is_empty()
        && bundle.devices.is_none()
    {
        return Err(
            "global.json only selects profiles; choose its configuration folder or a profile file from the SlimeVR installation"
                .to_owned(),
        );
    }
    let current = if let Some(engine) = engine {
        engine.persistent_snapshot()
    } else {
        store.load().map_err(|e| e.to_string())?
    };

    let primary_src_settings = bundle
        .global
        .as_ref()
        .and_then(|g| {
            bundle
                .settings_profiles
                .get_key_value(&g.selected_settings_profile)
        })
        .or_else(|| bundle.settings_profiles.get_key_value("default"))
        .or_else(|| bundle.settings_profiles.iter().next());

    let primary_src_user = bundle
        .global
        .as_ref()
        .and_then(|g| bundle.user_profiles.get_key_value(&g.selected_user_profile))
        .or_else(|| bundle.user_profiles.get_key_value("default"))
        .or_else(|| bundle.user_profiles.iter().next());

    let mut existing_settings = store.list_settings_profiles();
    if !existing_settings.contains(&current.global().selected_settings_profile) {
        existing_settings.push(current.global().selected_settings_profile.clone());
    }
    let mut existing_users = store.list_user_profiles();
    if !existing_users.contains(&current.global().selected_user_profile) {
        existing_users.push(current.global().selected_user_profile.clone());
    }
    if let Some(engine) = engine {
        let catalog = engine.profile_catalog();
        for name in catalog.settings {
            if !existing_settings.contains(&name) {
                existing_settings.push(name);
            }
        }
        for name in catalog.user {
            if !existing_users.contains(&name) {
                existing_users.push(name);
            }
        }
    }

    // Plan destination profile names and profile contents.
    let mut target_settings_profiles: Vec<(String, SettingsProfile)> = Vec::new();
    let mut target_user_profiles: Vec<(String, UserProfile)> = Vec::new();
    let mut final_settings_name = current.global().selected_settings_profile.clone();
    let mut final_user_name = current.global().selected_user_profile.clone();

    match &mode {
        OfficialImportMode::MergeIntoActiveProfile => {
            if let Some((_, prof)) = primary_src_settings {
                let mut merged = current.settings().clone();
                merged.merge_from(prof);
                target_settings_profiles.push((final_settings_name.clone(), merged));
            }
            if let Some((_, prof)) = primary_src_user {
                let mut merged = current.user().clone();
                merged.merge_from(prof);
                target_user_profiles.push((final_user_name.clone(), merged));
            }
            // Also bring over any additional named profiles from a v22 directory without overwriting existing ones.
            for (src_name, prof) in &bundle.settings_profiles {
                if primary_src_settings.is_some_and(|(p_name, _)| p_name == src_name) {
                    continue;
                }
                let dest = unique_profile_name(&existing_settings, src_name);
                existing_settings.push(dest.clone());
                target_settings_profiles.push((dest, prof.clone()));
            }
            for (src_name, prof) in &bundle.user_profiles {
                if primary_src_user.is_some_and(|(p_name, _)| p_name == src_name) {
                    continue;
                }
                let dest = unique_profile_name(&existing_users, src_name);
                existing_users.push(dest.clone());
                target_user_profiles.push((dest, prof.clone()));
            }
        }
        OfficialImportMode::CreateImportedProfile { profile_name } => {
            let base = sanitize_profile_base(profile_name.as_deref());
            if let Some((primary_key, primary_prof)) = primary_src_settings {
                let dest = unique_profile_name(&existing_settings, &base);
                existing_settings.push(dest.clone());
                final_settings_name = dest.clone();
                target_settings_profiles.push((dest, primary_prof.clone()));
                for (src_name, prof) in &bundle.settings_profiles {
                    if src_name == primary_key {
                        continue;
                    }
                    let extra_base = if src_name == "default" {
                        base.as_str()
                    } else {
                        src_name.as_str()
                    };
                    let extra_dest = unique_profile_name(&existing_settings, extra_base);
                    existing_settings.push(extra_dest.clone());
                    target_settings_profiles.push((extra_dest, prof.clone()));
                }
            }
            if let Some((primary_key, primary_prof)) = primary_src_user {
                let dest = unique_profile_name(&existing_users, &base);
                existing_users.push(dest.clone());
                final_user_name = dest.clone();
                target_user_profiles.push((dest, primary_prof.clone()));
                for (src_name, prof) in &bundle.user_profiles {
                    if src_name == primary_key {
                        continue;
                    }
                    let extra_base = if src_name == "default" {
                        base.as_str()
                    } else {
                        src_name.as_str()
                    };
                    let extra_dest = unique_profile_name(&existing_users, extra_base);
                    existing_users.push(extra_dest.clone());
                    target_user_profiles.push((extra_dest, prof.clone()));
                }
            }
        }
    }

    let mut final_global: GlobalConfig = current.global().clone();
    final_global.selected_settings_profile = final_settings_name.clone();
    final_global.selected_user_profile = final_user_name.clone();

    let mut active_settings = current.settings().clone();
    let mut extra_settings_profiles = BTreeMap::new();
    for (name, prof) in &target_settings_profiles {
        if *name == final_settings_name {
            active_settings = prof.clone();
        } else {
            extra_settings_profiles.insert(name.clone(), prof.clone());
        }
    }
    if final_settings_name != current.global().selected_settings_profile
        && !extra_settings_profiles.contains_key(&current.global().selected_settings_profile)
    {
        extra_settings_profiles.insert(
            current.global().selected_settings_profile.clone(),
            current.settings().clone(),
        );
    }

    let mut active_user = current.user().clone();
    let mut extra_user_profiles = BTreeMap::new();
    for (name, prof) in &target_user_profiles {
        if *name == final_user_name {
            active_user = prof.clone();
        } else {
            extra_user_profiles.insert(name.clone(), prof.clone());
        }
    }
    if final_user_name != current.global().selected_user_profile
        && !extra_user_profiles.contains_key(&current.global().selected_user_profile)
    {
        extra_user_profiles.insert(
            current.global().selected_user_profile.clone(),
            current.user().clone(),
        );
    }

    let mut merged_devices = current.devices().clone();
    if let Some(imported_devices) = &bundle.devices {
        merged_devices.merge_from(imported_devices);
    }

    if let Some(engine) = engine {
        extra_settings_profiles.remove(&final_global.selected_settings_profile);
        extra_user_profiles.remove(&final_global.selected_user_profile);

        let payload = ImportedConfigPayload {
            global: final_global,
            active_settings,
            active_user,
            devices: merged_devices,
            extra_settings_profiles,
            extra_user_profiles,
            replace_catalog: false,
        };
        engine.import_config(payload).map_err(|e| e.to_string())?;
        engine.push_log(
            LogLevel::Info,
            "config-import",
            format!(
                "Imported SlimeVR configuration ({}, {} assigned trackers, {} custom bones)",
                bundle.kind.wire_name(),
                bundle.summary.assigned_tracker_count,
                bundle.summary.custom_bone_count,
            ),
        );
    } else {
        for (name, prof) in &extra_settings_profiles {
            store
                .save_settings_profile(name, prof)
                .map_err(|e| e.to_string())?;
        }
        for (name, prof) in &extra_user_profiles {
            store
                .save_user_profile(name, prof)
                .map_err(|e| e.to_string())?;
        }
        let final_snapshot = PersistentSnapshot::from_profiles(
            current.revision(),
            final_global,
            active_settings,
            active_user,
            merged_devices,
        );
        store.save(&final_snapshot).map_err(|e| e.to_string())?;
    }

    Ok(OfficialImportResult {
        active_settings_profile: final_settings_name,
        active_user_profile: final_user_name,
        imported_settings_profiles: target_settings_profiles
            .into_iter()
            .map(|(name, _)| name)
            .collect(),
        imported_user_profiles: target_user_profiles
            .into_iter()
            .map(|(name, _)| name)
            .collect(),
        summary: bundle.summary.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostOptions, RunningServer};
    use dangofbt_domain::{
        Bone, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, TrackerHardwareMeta,
        TrackerIdentity, TransportOrigin,
    };
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!(
                "dangofbt-cfg-import-{prefix}-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const SAMPLE_VRCONFIG: &str = r#"---
modelVersion: "15"
server:
  useMagnetometerOnAllTrackers: true
vrcOSC:
  enabled: true
  oscqueryEnabled: false
  portIn: 9001
  portOut: 9000
  address: "127.0.0.1"
skeleton:
  hmdHeight: 1.76
  floorHeight: 0.04
  toggles:
    floorClip: false
    selfLocalization: true
  offsets:
    neckLength: 0.12
    upperLegLength: 0.45
    lowerLegLength: 0.51
stayAlignedConfig:
  enabled: true
trackers:
  ? ""
  : customName: null
    designation: "body:right_hand"
  udp://AA:BB:CC:DD:EE:11/0:
    customName: "Live Chest"
    designation: "body:chest"
    mountingOrientation:
      x: 0.0
      "y": 1.0
      z: 0.0
      w: 0.0
  "AABBCCDDEEFF/0":
    customName: "Offline Ankle"
    designation: "body:left_foot"
knownDevices:
- "AA:BB:CC:DD:EE:11"
"#;

    const UPSTREAM_V22_GLOBAL: &str = r#"{
        "version": 1,
        "selectedSettingsProfile": "vrchat",
        "selectedUserProfile": "tall",
        "errorReporting": {"consent": "ALLOWED", "consentVersion": 2, "userId": "source-installation"}
    }"#;
    const UPSTREAM_V22_SETTINGS: &str = r#"{
        "version": 2,
        "driverConfig": {"enabled": false, "sendVelocity": true},
        "resetsConfig": {"mountingMethod": "STEP"},
        "vrcOscConfig": {"enabled": true, "useManualNetwork": true, "portIn": 9001, "portOut": 9000, "address": "127.0.0.1"},
        "stayAlignedConfig": {"enabled": true}
    }"#;
    const UPSTREAM_V22_USER: &str = r#"{
        "version": 1,
        "userHeight": 1.82,
        "proportions": {"NECK": 0.12, "UPPER_LEG": 0.48, "LOWER_LEG": 0.49, "FOOT_SHIFT": -0.03},
        "stayAlignedPoses": {}
    }"#;
    const UPSTREAM_V22_DEVICES: &str = r#"{
        "version": 2,
        "allowedUdpDevices": ["11:22:33:44:55:66"],
        "trackers": {
            "udp:11:22:33:44:55:66:0": {
                "bodyPart": "UPPER_CHEST",
                "customName": "Chest",
                "mountingOrientation": {"x": 0, "y": 1, "z": 0, "w": 0},
                "forceManualMounting": true,
                "mountingResetOrientation": {"x": 0, "y": 0, "z": 0, "w": 1},
                "magEnabled": true,
                "boneOffsets": {"UPPER_CHEST": {"x": 0.02, "y": 0, "z": 0}}
            }
        },
        "dongles": {}
    }"#;

    fn write_upstream_v22(dir: &Path) {
        fs::create_dir_all(dir.join("settings")).unwrap();
        fs::create_dir_all(dir.join("user")).unwrap();
        fs::write(dir.join("global.json"), UPSTREAM_V22_GLOBAL).unwrap();
        fs::write(dir.join("devices.json"), UPSTREAM_V22_DEVICES).unwrap();
        fs::write(dir.join("settings/vrchat.json"), UPSTREAM_V22_SETTINGS).unwrap();
        fs::write(
            dir.join("settings/default.json"),
            r#"{"driverConfig":{"enabled":true}}"#,
        )
        .unwrap();
        fs::write(dir.join("user/tall.json"), UPSTREAM_V22_USER).unwrap();
    }

    #[test]
    fn selected_v22_files_load_the_whole_installation_and_preserve_destination_profiles() {
        let source = TempDir::new("upstream-v22");
        write_upstream_v22(&source.0);
        let expected = load_official_config_path(&source.0).unwrap();
        for file in [
            "global.json",
            "devices.json",
            "settings/default.json",
            "settings/vrchat.json",
            "user/tall.json",
        ] {
            let bundle = load_official_config_path(&source.0.join(file)).unwrap();
            assert_eq!(bundle, expected, "{file}");
        }
        let quoted = PathBuf::from(format!("\"{}\"", source.0.join("global.json").display()));
        assert_eq!(load_official_config_path(&quoted).unwrap(), expected);
        assert!(load_official_config_path(&source.0.join("settings/missing.json")).is_err());

        let target = TempDir::new("upstream-v22-target");
        let store = ConfigStore::new(&target.0);
        let original = store.load().unwrap();
        store
            .save_settings_profile("imported", original.settings())
            .unwrap();
        store
            .save_user_profile("imported", original.user())
            .unwrap();
        let result = import_official_config_from_path(
            &source.0.join("settings/default.json"),
            &store,
            None,
            OfficialImportMode::CreateImportedProfile {
                profile_name: Some("imported".into()),
            },
        )
        .unwrap();
        assert_eq!(result.active_settings_profile, "imported-2");
        assert_eq!(result.active_user_profile, "imported-2");
        let loaded = store.load().unwrap();
        assert!(!loaded.settings().driver_enabled());
        assert!(loaded.settings().driver_send_velocity());
        assert!(loaded.settings().vrchat_osc_enabled());
        assert!(loaded.settings().continuous_calibration_enabled());
        assert_eq!(
            loaded.settings().mounting_method(),
            dangofbt_state::MountingMethod::Step
        );
        assert!((loaded.user().user_height - 1.82).abs() < 1e-5);
        let proportions = loaded.user().skeleton_proportions();
        assert!((proportions.lower_leg + proportions.foot_distance - 0.49).abs() < 1e-5);
        let tracker = &loaded.devices().trackers["udp:11:22:33:44:55:66:0"];
        assert_eq!(tracker.body_part, Some(Bone::UpperChest));
        assert_eq!(tracker.mounting_orientation, [0.0, 1.0, 0.0, 0.0]);
        assert!(tracker.mounting_fixed);
        assert_eq!(tracker.mag_enabled, Some(true));
        assert_eq!(tracker.bone_offsets[&Bone::UpperChest], [0.02, 0.0, 0.0]);
        assert_eq!(
            store.load_settings_profiles().unwrap()["default"],
            *original.settings()
        );
        assert_eq!(
            store.load_user_profiles().unwrap()["default"],
            *original.user()
        );
        assert_eq!(
            store.load_settings_profiles().unwrap()["imported"],
            *original.settings()
        );
        assert_eq!(
            store.load_user_profiles().unwrap()["imported"],
            *original.user()
        );
        assert_eq!(
            loaded.global().error_reporting,
            original.global().error_reporting
        );
        assert_eq!(
            fs::read_to_string(source.0.join("global.json")).unwrap(),
            UPSTREAM_V22_GLOBAL
        );
        assert_eq!(
            fs::read_to_string(source.0.join("settings/vrchat.json")).unwrap(),
            UPSTREAM_V22_SETTINGS
        );
        assert_eq!(
            fs::read_to_string(source.0.join("user/tall.json")).unwrap(),
            UPSTREAM_V22_USER
        );
        assert_eq!(
            fs::read_to_string(source.0.join("devices.json")).unwrap(),
            UPSTREAM_V22_DEVICES
        );
    }

    #[test]
    fn detached_json_stays_single_file_and_global_only_import_does_not_write_destination() {
        let source = TempDir::new("detached-json");
        fs::write(source.0.join("profile.json"), UPSTREAM_V22_SETTINGS).unwrap();
        let settings = load_official_config_path(&source.0.join("profile.json")).unwrap();
        assert_eq!(settings.kind, OfficialConfigKind::RewriteV22File);
        assert!(!settings.settings_profiles["profile"].driver_enabled());
        assert!(settings.user_profiles.is_empty());
        fs::write(source.0.join("devices.json"), UPSTREAM_V22_DEVICES).unwrap();
        assert!(
            load_official_config_path(&source.0.join("devices.json"))
                .unwrap()
                .devices
                .is_some()
        );

        let target = TempDir::new("global-only-target");
        let store = ConfigStore::new(&target.0);
        let error = import_official_config_from_str(
            "global.json",
            UPSTREAM_V22_GLOBAL,
            &store,
            None,
            OfficialImportMode::MergeIntoActiveProfile,
        )
        .unwrap_err();
        assert!(error.contains("only selects profiles"));
        assert!(fs::read_dir(&target.0).unwrap().next().is_none());
    }

    #[test]
    fn invalid_v22_siblings_and_missing_selected_profiles_fail_before_importing() {
        let source = TempDir::new("invalid-v22");
        write_upstream_v22(&source.0);
        let target = TempDir::new("invalid-v22-target");
        let store = ConfigStore::new(&target.0);
        fs::write(source.0.join("user/tall.json"), "{ invalid JSON").unwrap();
        let error = import_official_config_from_path(
            &source.0.join("global.json"),
            &store,
            None,
            OfficialImportMode::MergeIntoActiveProfile,
        )
        .unwrap_err();
        assert!(error.contains("tall.json"));
        assert!(fs::read_dir(&target.0).unwrap().next().is_none());

        fs::write(source.0.join("user/tall.json"), UPSTREAM_V22_USER).unwrap();
        fs::remove_file(source.0.join("settings/vrchat.json")).unwrap();
        let error = load_official_config_path(&source.0).unwrap_err();
        assert!(error.contains("selected settings profile"));
        assert!(error.contains("vrchat"));
    }

    #[test]
    fn discovers_v21_appdata_and_portable_steam_configs_without_changing_yaml() {
        let root = TempDir::new("v21-locations");
        let appdata = root.0.join("AppData/Roaming/dev.slimevr.SlimeVR");
        let steam = root.0.join("Steam/steamapps/common/SlimeVR");
        let portable = root.0.join("SlimeVR/config");
        for (dir, version) in [(&appdata, 15), (&steam, 15), (&portable, 14)] {
            fs::create_dir_all(dir).unwrap();
            let yaml = SAMPLE_VRCONFIG.replace("\"15\"", &format!("\"{version}\""));
            fs::write(dir.join("vrconfig.yml"), &yaml).unwrap();
            let bundle = load_official_config_path(dir).unwrap();
            assert_eq!(
                bundle.kind,
                OfficialConfigKind::ClassicVrConfigYaml {
                    model_version: version
                }
            );
            assert_eq!(bundle.summary.assigned_tracker_count, 2);
            assert!((bundle.user_profiles["default"].user_height - 1.72).abs() < 1e-5);
            assert_eq!(fs::read_to_string(dir.join("vrconfig.yml")).unwrap(), yaml);
        }
        assert_eq!(
            discover_official_configs_in_dirs(&[appdata, steam, portable], None).len(),
            3
        );
        assert_eq!(
            load_official_config_path(&root.0.join("SlimeVR"))
                .unwrap()
                .kind,
            OfficialConfigKind::ClassicVrConfigYaml { model_version: 14 },
        );
    }

    #[test]
    fn discovers_both_v22_and_classic_vrconfig_while_excluding_own_dir() {
        let root = TempDir::new("discover");
        let own = root.0.join("dangofbt");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("vrconfig.yml"), SAMPLE_VRCONFIG).unwrap();

        let official = root.0.join("dev.slimevr.SlimeVR");
        fs::create_dir_all(official.join("settings")).unwrap();
        fs::create_dir_all(official.join("user")).unwrap();
        fs::write(official.join("vrconfig.yml"), SAMPLE_VRCONFIG).unwrap();
        fs::write(
            official.join("global.json"),
            GlobalConfig::default().to_json(),
        )
        .unwrap();
        fs::write(
            official.join("devices.json"),
            DevicesConfig::default().to_json().unwrap(),
        )
        .unwrap();
        fs::write(
            official.join("settings/default.json"),
            SettingsProfile::default().to_json(),
        )
        .unwrap();
        fs::write(
            official.join("user/default.json"),
            UserProfile::default().to_json().unwrap(),
        )
        .unwrap();

        let found = discover_official_configs_in_dirs(&[own.clone(), official.clone()], Some(&own));
        assert_eq!(found.len(), 2);
        assert!(
            found
                .iter()
                .any(|c| c.kind == OfficialConfigKind::RewriteV22Directory)
        );
        assert!(found.iter().any(|c| matches!(
            c.kind,
            OfficialConfigKind::ClassicVrConfigYaml { model_version: 15 }
        )));
    }

    #[test]
    fn imports_classic_vrconfig_into_live_server_and_persists_offline_devices_and_poses() {
        let target_dir = TempDir::new("live-classic");
        let server = RunningServer::start(HostOptions {
            config_dir: target_dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();

        let ingress = server.mint_ingress(TransportOrigin::Udp);
        let session = ingress.open_session().unwrap();
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel: LiveChannel {
                    session,
                    channel: ChannelIndex(0),
                },
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                    device_mac_or_host: "AA:BB:CC:DD:EE:11".into(),
                    sensor_index: 0,
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .unwrap();

        let engine = server.handle();
        let deadline = Instant::now() + Duration::from_secs(1);
        while engine.overview_snapshot().trackers.is_empty() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }

        let store = ConfigStore::new(&target_dir.0);
        let result = import_official_config_from_str(
            "vrconfig.yml",
            SAMPLE_VRCONFIG,
            &store,
            Some(&engine),
            OfficialImportMode::CreateImportedProfile {
                profile_name: Some("classic".into()),
            },
        )
        .unwrap();

        assert_eq!(result.active_settings_profile, "classic");
        assert_eq!(result.active_user_profile, "classic");
        assert_eq!(result.summary.custom_bone_count, 3);
        assert_eq!(result.summary.assigned_tracker_count, 2);

        // Live engine updated immediately without restart:
        let snap = engine.overview_snapshot();
        assert_eq!(&*snap.active_settings_profile, "classic");
        assert_eq!(&*snap.active_user_profile, "classic");
        assert_eq!(snap.trackers[0].assigned_bone, Some(Bone::UpperChest));
        assert!((engine.user_eye_height() - 1.72).abs() < 1e-3);

        server.shutdown().unwrap();

        // Reload from disk to verify offline tracker (`hid:AABBCCDDEEFF`) + Continuous Calibration persisted!
        let reloaded = store.load().unwrap();
        assert_eq!(reloaded.global().selected_settings_profile, "classic");
        assert_eq!(reloaded.global().selected_user_profile, "classic");
        assert!((reloaded.user().proportions["NECK"] - 0.12).abs() < 1e-4);
        assert!(reloaded.settings().continuous_calibration_enabled());
        assert_eq!(
            reloaded.devices().trackers["hid:AABBCCDDEEFF"].body_part,
            Some(Bone::LeftFoot)
        );
        assert_eq!(
            reloaded.devices().trackers["udp:AA:BB:CC:DD:EE:11:0"]
                .custom_name
                .as_deref(),
            Some("Live Chest")
        );
    }

    #[test]
    fn imports_v22_directory_with_settings_and_user_profiles() {
        let src_dir = TempDir::new("v22-src");
        fs::create_dir_all(src_dir.0.join("settings-profiles")).unwrap();
        fs::create_dir_all(src_dir.0.join("user-profiles")).unwrap();

        let mut global = GlobalConfig::default();
        global.selected_settings_profile = "vrchat".into();
        global.selected_user_profile = "tall".into();
        fs::write(src_dir.0.join("global.json"), global.to_json()).unwrap();

        let mut settings = SettingsProfile::default();
        settings.set_vrchat_osc_enabled(true);
        fs::write(
            src_dir.0.join("settings-profiles/vrchat.json"),
            settings.to_json(),
        )
        .unwrap();

        let mut user = UserProfile::default();
        user.set_user_height(1.82).unwrap();
        user.set_proportions(&[("UPPER_LEG", 0.48)], false).unwrap();
        fs::write(
            src_dir.0.join("user-profiles/tall.json"),
            user.to_json().unwrap(),
        )
        .unwrap();

        let mut devices = DevicesConfig::default();
        devices.allow_udp_device("11:22:33:44:55:66");
        devices.trackers.insert(
            "hid:112233445566".into(),
            dangofbt_state::TrackerConfig {
                body_part: Some(Bone::Hip),
                custom_name: Some("Hip Tracker".into()),
                ..Default::default()
            },
        );
        fs::write(src_dir.0.join("devices.json"), devices.to_json().unwrap()).unwrap();

        let dst_dir = TempDir::new("v22-dst");
        let dst_store = ConfigStore::new(&dst_dir.0);
        dst_store.load().unwrap();

        let res = import_official_config_from_path(
            &src_dir.0,
            &dst_store,
            None,
            OfficialImportMode::MergeIntoActiveProfile,
        )
        .unwrap();
        assert_eq!(res.active_settings_profile, "default");
        assert_eq!(res.active_user_profile, "default");
        assert_eq!(res.summary.assigned_tracker_count, 1);

        let loaded = dst_store.load().unwrap();
        assert!(loaded.settings().vrchat_osc_enabled());
        assert!((loaded.user().user_height - 1.82).abs() < 1e-4);
        assert!((loaded.user().proportions["UPPER_LEG"] - 0.48).abs() < 1e-4);
        assert_eq!(
            loaded.devices().trackers["hid:112233445566"].body_part,
            Some(Bone::Hip)
        );
    }

    #[test]
    fn merge_into_active_profile_preserves_vrm_mutes_poses_and_tracker_offsets() {
        let dst_dir = TempDir::new("merge-active");
        let dst_store = ConfigStore::new(&dst_dir.0);
        let base = dst_store.load().unwrap();
        let mut settings = base.settings().clone();
        settings.set_vmc_vrm_json(Some("{\"vrm\":\"existing\"}".to_owned()));
        settings.set_vrc_warning_muted("existingWarn", true);
        let user = base.user().clone();
        let mut devices = base.devices().clone();
        devices.trackers.insert(
            "udp:AA:BB:CC:DD:EE:11:0".to_owned(),
            dangofbt_state::TrackerConfig {
                body_part: Some(Bone::Hip),
                custom_name: None,
                mounting_orientation: [0.0, 0.0, 0.0, 1.0],
                mounting_fixed: false,
                mounting_reset_orientation: Some([0.0, 1.0, 0.0, 0.0]),
                full_reset_attitude: None,
                heading_correction: None,
                joint_axes: Default::default(),
                mag_enabled: None,
                bone_offsets: BTreeMap::from([(Bone::UpperChest, [0.05, 0.0, 0.0])]),
            },
        );
        dst_store
            .save(&PersistentSnapshot::from_profiles(
                dangofbt_domain::Revision(1),
                base.global().clone(),
                settings,
                user,
                devices,
            ))
            .unwrap();

        import_official_config_from_str(
            "vrconfig.yml",
            SAMPLE_VRCONFIG,
            &dst_store,
            None,
            OfficialImportMode::MergeIntoActiveProfile,
        )
        .unwrap();

        let reloaded = dst_store.load().unwrap();
        assert_eq!(
            reloaded.settings().vmc_vrm_json(),
            Some("{\"vrm\":\"existing\"}")
        );
        assert!(reloaded.settings().vrc_warning_muted("existingWarn"));
        assert!(reloaded.settings().continuous_calibration_enabled());
        let t = &reloaded.devices().trackers["udp:AA:BB:CC:DD:EE:11:0"];
        assert_eq!(t.body_part, Some(Bone::UpperChest));
        assert_eq!(t.custom_name.as_deref(), Some("Live Chest"));
        assert_eq!(t.mounting_reset_orientation, Some([0.0, 1.0, 0.0, 0.0]));
        assert_eq!(
            t.bone_offsets.get(&Bone::UpperChest),
            Some(&[0.05, 0.0, 0.0])
        );
    }

    #[test]
    fn official_import_preserves_live_unsaved_edits_to_unrelated_profile_while_replace_catalog_replaces_it()
     {
        use dangofbt_domain::Command;

        let target_dir = TempDir::new("preserve-unrelated-live");
        let server = RunningServer::start(HostOptions {
            config_dir: target_dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();

        // Create ProfileA, switch to it, edit its eye height (still debounced / unsaved on disk),
        // then switch back to "default" so ProfileA lives in-memory with unsaved changes.
        engine
            .submit(Command::CreateProfile {
                user: true,
                name: "ProfileA".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SwitchUserProfile("ProfileA".into()))
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetUserEyeHeight {
                eye_height_metres: 1.93,
                epoch: engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SwitchUserProfile("default".into()))
            .unwrap()
            .wait_blocking()
            .unwrap();

        // Run official SlimeVR import immediately without waiting for the 500 ms save debounce.
        let store = ConfigStore::new(&target_dir.0);
        let result = import_official_config_from_str(
            "vrconfig.yml",
            SAMPLE_VRCONFIG,
            &store,
            Some(&engine),
            OfficialImportMode::CreateImportedProfile {
                profile_name: Some("classic".into()),
            },
        )
        .unwrap();
        assert_eq!(result.active_user_profile, "classic");
        assert!(
            engine
                .profile_catalog()
                .user
                .iter()
                .any(|name| name == "ProfileA"),
            "official import must keep unrelated live ProfileA in catalog"
        );

        // Switching to ProfileA must still reflect its live 1.93 m edit (not stale default 1.50 m)!
        engine
            .submit(Command::SwitchUserProfile("ProfileA".into()))
            .unwrap()
            .wait_blocking()
            .unwrap();
        assert!(
            (engine.user_eye_height() - 1.93).abs() < 1e-4,
            "expected ProfileA live eye height 1.93 after official import, got {}",
            engine.user_eye_height()
        );

        // By contrast, a full backup restore (`replace_catalog: true`) replaces the live catalog.
        let mut restored_user = UserProfile::default();
        restored_user.set_user_height(1.68).unwrap();
        engine
            .import_config(ImportedConfigPayload {
                global: GlobalConfig::default(),
                active_settings: SettingsProfile::default(),
                active_user: restored_user,
                devices: DevicesConfig::default(),
                extra_settings_profiles: BTreeMap::new(),
                extra_user_profiles: BTreeMap::new(),
                replace_catalog: true,
            })
            .unwrap();
        assert_eq!(engine.profile_catalog().user, vec!["default".to_owned()]);
        assert!((engine.user_eye_height() - 1.68).abs() < 1e-4);

        server.shutdown().unwrap();
    }
}
