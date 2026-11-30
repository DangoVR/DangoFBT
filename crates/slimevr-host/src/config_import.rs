//! Auto-discovery and live/durable importing of SlimeVR configurations
//! (`vrconfig.yml` `modelVersion >= 14` and `SlimeVR-Server-rewrite` `v22` JSON directories/files).

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use slimevr_domain::{
    Bone, BoneSpace, Command, CommandReceipt, ProfileEpoch, Revision, Rotation, SensorSpace,
    TrackerIdentity,
};
use slimevr_state::{
    ConfigStore, DevicesConfig, GlobalConfig, OfficialConfigBundle, OfficialConfigKind,
    OfficialImportSummary, PersistentSnapshot, SettingsProfile, UiSettingValue, UserProfile,
    parse_classic_vrconfig_yaml, parse_official_config_file,
};

use crate::EngineHandle;
use crate::server_logs::LogLevel;

const OFFICIAL_IDENTIFIERS: &[&str] = &["dev.slimevr.SlimeVR", "SlimeVR"];

/// A SlimeVR configuration installation or file discovered on the local machine.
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

/// Scans standard OS locations on Windows, Linux (including Flatpak), and macOS for official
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
                    label: format!(
                        "Official Classic SlimeVR (v{version}) — {}",
                        vrconfig.display()
                    ),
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
            dirs.push(
                home.join("Library")
                    .join("Application Support")
                    .join(id),
            );
            dirs.push(home.join("Library").join("Preferences").join(id));
        }
        // Flatpak installation paths (`dev.slimevr.SlimeVR`)
        let flatpak_base = home
            .join(".var")
            .join("app")
            .join("dev.slimevr.SlimeVR");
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
        return Err(format!(
            "{}: directory does not contain vrconfig.yml or SlimeVR v22 JSON files",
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

fn load_v22_directory(dir: &Path) -> Result<OfficialConfigBundle, String> {
    let global = read_optional_doc(&dir.join("global.json"), GlobalConfig::from_json)?;
    let devices = read_optional_doc(&dir.join("devices.json"), DevicesConfig::from_json)?;

    let mut settings_profiles = BTreeMap::new();
    for sub in ["settings", "settings-profiles"] {
        read_profile_dir(&dir.join(sub), SettingsProfile::from_json, &mut settings_profiles)?;
    }

    let mut user_profiles = BTreeMap::new();
    for sub in ["user", "user-profiles"] {
        read_profile_dir(&dir.join(sub), UserProfile::from_json, &mut user_profiles)?;
    }

    if global.is_none()
        && devices.is_none()
        && settings_profiles.is_empty()
        && user_profiles.is_empty()
    {
        return Err(format!(
            "{}: no valid SlimeVR v22 configuration documents found",
            dir.display()
        ));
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
            custom_bone_count: 0,
            assigned_tracker_count: 0,
            total_tracker_count: 0,
            allowed_udp_count: 0,
            stay_aligned_pose_count: 0,
            settings_profile_names: Vec::new(),
            user_profile_names: Vec::new(),
            vrc_osc_enabled: false,
            vmc_enabled: false,
            stay_aligned_enabled: false,
        },
    };
    bundle.recompute_summary(None);
    Ok(bundle)
}

fn read_optional_doc<T>(
    path: &Path,
    parse: fn(&str) -> Result<T, slimevr_state::ConfigError>,
) -> Result<Option<T>, String> {
    match fs::read_to_string(path) {
        Ok(raw) => parse(&raw)
            .map(Some)
            .map_err(|e| format!("{}: {e}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("{}: {err}", path.display())),
    }
}

fn read_profile_dir<T>(
    dir: &Path,
    parse: fn(&str) -> Result<T, slimevr_state::ConfigError>,
    out: &mut BTreeMap<String, T>,
) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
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
        let parsed = parse(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
        out.entry(stem.to_owned()).or_insert(parsed);
    }
    Ok(())
}

fn valid_profile_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name == name.trim()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '\0', ':'])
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

/// Imports an official configuration path (`vrconfig.yml`, `.json`, or `v22` directory) into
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

/// Imports raw official configuration file contents (`vrconfig.yml` or `.json`) into `store` and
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

    // Plan destination profile names and profile contents.
    let mut target_settings_profiles: Vec<(String, SettingsProfile, bool)> = Vec::new();
    let mut target_user_profiles: Vec<(String, UserProfile, bool)> = Vec::new();
    let mut final_settings_name = current.global().selected_settings_profile.clone();
    let mut final_user_name = current.global().selected_user_profile.clone();

    match &mode {
        OfficialImportMode::MergeIntoActiveProfile => {
            if let Some((_, prof)) = primary_src_settings {
                target_settings_profiles.push((final_settings_name.clone(), prof.clone(), false));
            }
            if let Some((_, prof)) = primary_src_user {
                target_user_profiles.push((final_user_name.clone(), prof.clone(), false));
            }
            // Also bring over any additional named profiles from a v22 directory without overwriting existing ones.
            for (src_name, prof) in &bundle.settings_profiles {
                if primary_src_settings.is_some_and(|(p_name, _)| p_name == src_name) {
                    continue;
                }
                let dest = unique_profile_name(&existing_settings, src_name);
                existing_settings.push(dest.clone());
                target_settings_profiles.push((dest, prof.clone(), true));
            }
            for (src_name, prof) in &bundle.user_profiles {
                if primary_src_user.is_some_and(|(p_name, _)| p_name == src_name) {
                    continue;
                }
                let dest = unique_profile_name(&existing_users, src_name);
                existing_users.push(dest.clone());
                target_user_profiles.push((dest, prof.clone(), true));
            }
        }
        OfficialImportMode::CreateImportedProfile { profile_name } => {
            let base = sanitize_profile_base(profile_name.as_deref());
            if let Some((primary_key, primary_prof)) = primary_src_settings {
                let dest = unique_profile_name(&existing_settings, &base);
                existing_settings.push(dest.clone());
                final_settings_name = dest.clone();
                target_settings_profiles.push((dest, primary_prof.clone(), true));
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
                    target_settings_profiles.push((extra_dest, prof.clone(), true));
                }
            }
            if let Some((primary_key, primary_prof)) = primary_src_user {
                let dest = unique_profile_name(&existing_users, &base);
                existing_users.push(dest.clone());
                final_user_name = dest.clone();
                target_user_profiles.push((dest, primary_prof.clone(), true));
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
                    target_user_profiles.push((extra_dest, prof.clone(), true));
                }
            }
        }
    }

    // 1. Apply to live running engine first so in-memory solver, bridges, and active profiles update immediately.
    if let Some(engine) = engine {
        let mut last_rev: Option<Revision> = None;

        for (name, prof, create_new) in &target_settings_profiles {
            if *create_new {
                record_rev(
                    &mut last_rev,
                    submit_sync(
                        engine,
                        Command::CreateProfile {
                            user: false,
                            name: name.as_str().into(),
                        },
                    )?,
                );
            }
            if engine.persistent_snapshot().global().selected_settings_profile != *name {
                record_rev(
                    &mut last_rev,
                    submit_sync(engine, Command::SwitchSettingsProfile(name.as_str().into()))?,
                );
            }
            apply_settings_live(engine, prof, &mut last_rev)?;
        }
        if engine.persistent_snapshot().global().selected_settings_profile != final_settings_name {
            record_rev(
                &mut last_rev,
                submit_sync(
                    engine,
                    Command::SwitchSettingsProfile(final_settings_name.as_str().into()),
                )?,
            );
        }

        for (name, prof, create_new) in &target_user_profiles {
            if *create_new {
                record_rev(
                    &mut last_rev,
                    submit_sync(
                        engine,
                        Command::CreateProfile {
                            user: true,
                            name: name.as_str().into(),
                        },
                    )?,
                );
            }
            if engine.persistent_snapshot().global().selected_user_profile != *name {
                record_rev(
                    &mut last_rev,
                    submit_sync(engine, Command::SwitchUserProfile(name.as_str().into()))?,
                );
            }
            apply_user_live(engine, prof, &mut last_rev)?;
        }
        if engine.persistent_snapshot().global().selected_user_profile != final_user_name {
            record_rev(
                &mut last_rev,
                submit_sync(
                    engine,
                    Command::SwitchUserProfile(final_user_name.as_str().into()),
                )?,
            );
        }

        if let Some(devices) = &bundle.devices {
            apply_devices_live(engine, devices, &mut last_rev)?;
        }

        // Wait for the background debounced saver to finish flushing any queued live-engine snapshot
        // so our authoritative disk save below (with offline devices & recorded poses) is never clobbered.
        let pending_save_rev = engine.persistent_snapshot().revision();
        if last_rev.is_some() && pending_save_rev.0 > 0 {
            let deadline = Instant::now() + Duration::from_millis(1800);
            while engine.overview_snapshot().durable_revision < pending_save_rev
                && Instant::now() < deadline
            {
                thread::sleep(Duration::from_millis(15));
            }
        }
    }

    // 2. Persist full fidelity profiles, recorded Stay Aligned poses, and offline + online devices to disk.
    let base_disk = store.load().unwrap_or(current);
    let mut final_global: GlobalConfig = base_disk.global().clone();
    final_global.selected_settings_profile = final_settings_name.clone();
    final_global.selected_user_profile = final_user_name.clone();

    let mut active_settings = base_disk.settings().clone();
    for (name, prof, _) in &target_settings_profiles {
        if *name == final_settings_name {
            active_settings = prof.clone();
        } else {
            store
                .save_settings_profile(name, prof)
                .map_err(|e| e.to_string())?;
        }
    }

    let mut active_user = base_disk.user().clone();
    for (name, prof, _) in &target_user_profiles {
        if *name == final_user_name {
            active_user = prof.clone();
        } else {
            store
                .save_user_profile(name, prof)
                .map_err(|e| e.to_string())?;
        }
    }

    let mut merged_devices = base_disk.devices().clone();
    if let Some(imported_devices) = &bundle.devices {
        merged_devices
            .allowed_udp_devices
            .extend(imported_devices.allowed_udp_devices.iter().cloned());
        for (id, tracker) in &imported_devices.trackers {
            merged_devices.trackers.insert(id.clone(), tracker.clone());
        }
        for (id, dongle) in &imported_devices.dongles {
            merged_devices.dongles.insert(id.clone(), dongle.clone());
        }
    }

    let final_snapshot = PersistentSnapshot::from_profiles(
        base_disk.revision(),
        final_global,
        active_settings,
        active_user,
        merged_devices,
    );
    store.save(&final_snapshot).map_err(|e| e.to_string())?;

    if let Some(engine) = engine {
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
    }

    Ok(OfficialImportResult {
        active_settings_profile: final_settings_name,
        active_user_profile: final_user_name,
        imported_settings_profiles: target_settings_profiles
            .into_iter()
            .map(|(name, _, _)| name)
            .collect(),
        imported_user_profiles: target_user_profiles
            .into_iter()
            .map(|(name, _, _)| name)
            .collect(),
        summary: bundle.summary.clone(),
    })
}

fn submit_sync(engine: &EngineHandle, command: Command) -> Result<CommandReceipt, String> {
    let receipt = engine
        .submit_command(command)
        .map_err(|e| e.to_string())?
        .wait_blocking()
        .map_err(|e| e.to_string())?;
    if let CommandReceipt::Applied { accepted_rev }
    | CommandReceipt::JobStarted { accepted_rev, .. } = receipt
    {
        let deadline = Instant::now() + Duration::from_millis(250);
        while engine.overview_with_revision().0 < accepted_rev && Instant::now() < deadline {
            thread::yield_now();
        }
    }
    Ok(receipt)
}

fn record_rev(slot: &mut Option<Revision>, receipt: CommandReceipt) {
    if let CommandReceipt::Applied { accepted_rev }
    | CommandReceipt::JobStarted { accepted_rev, .. } = receipt
    {
        *slot = Some(slot.map_or(accepted_rev, |prev| prev.max(accepted_rev)));
    }
}

fn apply_settings_live(
    engine: &EngineHandle,
    target: &SettingsProfile,
    last_rev: &mut Option<Revision>,
) -> Result<(), String> {
    for (key, val) in target.ui_values() {
        let json = match val {
            UiSettingValue::Bool(b) => b.to_string(),
            UiSettingValue::Integer(n) => n.to_string(),
            UiSettingValue::Decimal(d) => d.to_string(),
            UiSettingValue::Text(s) => format!("{s:?}"),
        };
        record_rev(
            last_rev,
            submit_sync(
                engine,
                Command::SetEngineSetting {
                    key: key.into(),
                    json: json.into_boxed_str(),
                },
            )?,
        );
    }

    let epoch: ProfileEpoch = engine.overview_snapshot().profile_epoch;
    record_rev(
        last_rev,
        submit_sync(
            engine,
            Command::SetVmcVrmJson {
                vrm_json: target.vmc_vrm_json().map(Into::into),
                epoch,
            },
        )?,
    );

    for kb in target.keybinds() {
        record_rev(
            last_rev,
            submit_sync(
                engine,
                Command::SetKeybind {
                    id: kb.id.into_boxed_str(),
                    binding: kb.binding.into_boxed_str(),
                    delay_secs: kb.delay_secs,
                },
            )?,
        );
    }

    let routes = target.manual_routes();
    for output in [
        slimevr_domain::RoutingOutput::Driver,
        slimevr_domain::RoutingOutput::VrChat,
        slimevr_domain::RoutingOutput::Vmc,
    ] {
        let mut on_bones: Vec<Bone> = Vec::new();
        for (&bone, &mask) in &routes {
            if (mask & output.bit()) != 0 {
                on_bones.push(bone);
            }
        }
        if !on_bones.is_empty() {
            let epoch = engine.overview_snapshot().profile_epoch;
            record_rev(
                last_rev,
                submit_sync(
                    engine,
                    Command::SetBoneRouting {
                        bones: on_bones.into_boxed_slice(),
                        output,
                        enabled: true,
                        epoch,
                    },
                )?,
            );
        }
    }

    for step in target.muted_checklist_steps() {
        if let Ok(r) = submit_sync(
            engine,
            Command::SetChecklistMuted {
                step: step.into_boxed_str(),
                muted: true,
            },
        ) {
            record_rev(last_rev, r);
        }
    }
    for warn_id in target.muted_vrc_warnings() {
        record_rev(
            last_rev,
            submit_sync(
                engine,
                Command::SetVrcWarningMuted {
                    id: warn_id.into_boxed_str(),
                    muted: true,
                },
            )?,
        );
    }
    Ok(())
}

fn apply_user_live(
    engine: &EngineHandle,
    target: &UserProfile,
    last_rev: &mut Option<Revision>,
) -> Result<(), String> {
    let epoch = engine.overview_snapshot().profile_epoch;
    record_rev(
        last_rev,
        submit_sync(
            engine,
            Command::SetUserEyeHeight {
                eye_height_metres: target.user_height,
                epoch,
            },
        )?,
    );
    let updates: Vec<(Box<str>, f32)> = target
        .proportions
        .iter()
        .map(|(k, &v)| (k.as_str().into(), v))
        .collect();
    let epoch = engine.overview_snapshot().profile_epoch;
    record_rev(
        last_rev,
        submit_sync(
            engine,
            Command::SetBoneProportions {
                updates: updates.into_boxed_slice(),
                reset_to_defaults: true,
                epoch,
            },
        )?,
    );
    Ok(())
}

fn apply_devices_live(
    engine: &EngineHandle,
    devices: &DevicesConfig,
    last_rev: &mut Option<Revision>,
) -> Result<(), String> {
    for mac in &devices.allowed_udp_devices {
        record_rev(
            last_rev,
            submit_sync(
                engine,
                Command::AllowWifiDevice {
                    mac_or_host: mac.as_str().into(),
                },
            )?,
        );
    }

    let overview = engine.overview_snapshot();
    for row in &overview.trackers {
        let TrackerIdentity::Persistent(hw_id) = &row.identity else {
            continue;
        };
        let id_str = hw_id.to_string();
        let Some(cfg) = devices.trackers.get(&id_str) else {
            continue;
        };
        let epoch = engine.overview_snapshot().profile_epoch;
        if let Ok(r) = submit_sync(
            engine,
            Command::AssignTracker {
                tracker: row.key,
                epoch,
                bone: cfg.body_part,
            },
        ) {
            record_rev(last_rev, r);
        }
        if let Ok(mounting) =
            Rotation::<SensorSpace, BoneSpace>::try_from_xyzw(cfg.mounting_orientation)
        {
            let epoch = engine.overview_snapshot().profile_epoch;
            if let Ok(r) = submit_sync(
                engine,
                Command::ManualMountingAtEpoch {
                    tracker: row.key,
                    epoch,
                    mounting,
                },
            ) {
                record_rev(last_rev, r);
            }
        }
        if cfg.custom_name.is_some()
            && let Ok(r) = submit_sync(
                engine,
                Command::RenameTracker {
                    id: id_str.as_str().into(),
                    name: cfg.custom_name.as_deref().map(Into::into),
                },
            )
        {
            record_rev(last_rev, r);
        }
        if let Some(mag) = cfg.mag_enabled
            && let Ok(r) = submit_sync(
                engine,
                Command::SetTrackerMagnetometer {
                    id: id_str.into_boxed_str(),
                    enabled: mag,
                },
            )
        {
            record_rev(last_rev, r);
        }
    }

    for dongle in &overview.dongles {
        if let Some(cfg) = devices.dongles.get(dongle.id.0.as_ref())
            && cfg.custom_name.is_some()
            && let Ok(r) = submit_sync(
                engine,
                Command::RenameDongle {
                    id: dongle.id.0.clone(),
                    name: cfg.custom_name.as_deref().map(Into::into),
                },
            )
        {
            record_rev(last_rev, r);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostOptions, RunningServer};
    use slimevr_domain::{
        ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, TrackerHardwareMeta,
        TransportOrigin,
    };
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!(
                "slimevr-cfg-import-{prefix}-{}-{n}",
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
  standingRelaxedPose:
    enabled: true
    upperLegAngleInDeg: 5.0
    lowerLegAngleInDeg: -3.0
    footAngleInDeg: 11.0
trackers:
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

    #[test]
    fn discovers_both_v22_and_classic_vrconfig_while_excluding_own_dir() {
        let root = TempDir::new("discover");
        let own = root.0.join("slimevr-rust");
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
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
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

        // Reload from disk to verify offline tracker (`hid:AABBCCDDEEFF`) + Stay Aligned pose persisted!
        let reloaded = store.load().unwrap();
        assert_eq!(reloaded.global().selected_settings_profile, "classic");
        assert_eq!(reloaded.global().selected_user_profile, "classic");
        assert!((reloaded.user().proportions["NECK"] - 0.12).abs() < 1e-4);
        assert!(reloaded.user().stay_aligned_poses["STANDING"].recorded);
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
            slimevr_state::TrackerConfig {
                body_part: Some(Bone::Hip),
                custom_name: Some("Hip Tracker".into()),
                ..Default::default()
            },
        );
        fs::write(
            src_dir.0.join("devices.json"),
            devices.to_json().unwrap(),
        )
        .unwrap();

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
}
