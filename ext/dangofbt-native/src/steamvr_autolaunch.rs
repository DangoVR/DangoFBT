//! SteamVR application manifest & auto-launch management for `DangoFBT`.
//!
//! Registers `DangoFBT` as an independent SteamVR startup overlay application
//! (`dev.dangovr.dangofbt.server`) without touching SlimeVR's app keys or files.
//! Live updates use OpenVR's `IVRApplications` interface; otherwise `appconfig.json`
//! and `vrappconfig/dev.dangovr.dangofbt.server.vrappconfig` are updated directly on disk.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value as JsonValue, json};

/// Independent SteamVR application key for `DangoFBT`.
pub const SERVER_APP_KEY: &str = "dev.dangovr.dangofbt.server";

/// Legacy SteamVR application key from pre-rebrand `SlimeVR-Rust` builds (auto-migrated).
pub const LEGACY_SERVER_APP_KEY: &str = "io.slimevr-rust.server";

/// Manifest filename materialized inside DangoFBT's config directory.
pub const SERVER_MANIFEST_FILENAME: &str = "steamvr-app.vrmanifest";

/// Returns whether SteamVR lifecycle integration (`Start/Close with SteamVR`) is supported on this OS.
#[must_use]
pub const fn is_supported() -> bool {
    cfg!(any(target_os = "linux", windows))
}

#[must_use]
fn normalize_steamvr_path(path: &Path) -> String {
    let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let raw = resolved.to_string_lossy();
    #[cfg(windows)]
    {
        if let Some(stripped) = raw.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{stripped}");
        }
        if let Some(stripped) = raw.strip_prefix(r"\\?\") {
            return stripped.to_owned();
        }
    }
    raw.into_owned()
}

fn path_matches_entry(entry: &str, target: &Path) -> bool {
    let target_norm = normalize_steamvr_path(target);
    let entry_norm = normalize_steamvr_path(Path::new(entry));
    #[cfg(windows)]
    {
        entry_norm
            .replace('/', "\\")
            .eq_ignore_ascii_case(&target_norm.replace('/', "\\"))
    }
    #[cfg(not(windows))]
    {
        entry_norm == target_norm
    }
}

fn entry_is_server_manifest_leaf(entry: &str) -> bool {
    let normalized = entry.replace('\\', "/");
    let leaf = normalized.rsplit('/').next().unwrap_or(&normalized);
    #[cfg(windows)]
    {
        leaf.eq_ignore_ascii_case(SERVER_MANIFEST_FILENAME)
    }
    #[cfg(not(windows))]
    {
        leaf == SERVER_MANIFEST_FILENAME
    }
}

fn steamvr_config_dir_override() -> Option<PathBuf> {
    std::env::var_os("DANGOFBT_STEAMVR_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_STEAMVR_CONFIG_DIR").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

fn ipc_disabled_env() -> bool {
    std::env::var_os("DANGOFBT_DISABLE_IPC").is_some_and(|v| !v.is_empty())
        || std::env::var_os("SLIMEVR_DISABLE_IPC").is_some_and(|v| !v.is_empty())
}

fn resolve_steamvr_config_dir() -> Option<PathBuf> {
    if let Some(dir) = steamvr_config_dir_override() {
        return Some(dir);
    }
    if ipc_disabled_env() {
        return None;
    }
    dangofbt_host::steamvr_driver::inspect_steamvr_driver_paths().steamvr_config_dir
}

fn is_isolated_test_mode() -> bool {
    steamvr_config_dir_override().is_none() && ipc_disabled_env()
}

/// Builds the SteamVR startup manifest for DangoFBT.
#[must_use]
pub fn build_server_manifest_json(exe_path: &Path) -> JsonValue {
    let binary_str = normalize_steamvr_path(exe_path);
    let mut app = Map::new();
    app.insert("app_key".into(), JsonValue::String(SERVER_APP_KEY.into()));
    app.insert("launch_type".into(), JsonValue::String("binary".into()));
    app.insert("is_dashboard_overlay".into(), JsonValue::Bool(true));
    let binary_key = if cfg!(windows) {
        "binary_path_windows"
    } else {
        "binary_path_linux"
    };
    app.insert(binary_key.into(), JsonValue::String(binary_str));
    app.insert(
        "strings".into(),
        json!({
            "en_us": {
                "name": env!("DANGOFBT_APP_NAME"),
                "description": format!("{} full-body tracking server", env!("DANGOFBT_APP_NAME")),
            }
        }),
    );
    json!({
        "source": "builtin",
        "applications": [JsonValue::Object(app)],
    })
}

/// Writes `<manifest_path>` if missing or out of date.
pub fn write_server_manifest(manifest_path: &Path, exe_path: &Path) -> Result<(), String> {
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("could not create {}: {err}", parent.display()))?;
    }
    let payload = build_server_manifest_json(exe_path);
    let serialized = serde_json::to_string_pretty(&payload)
        .map_err(|err| format!("could not serialize {SERVER_MANIFEST_FILENAME}: {err}"))?;
    if fs::read_to_string(manifest_path).is_ok_and(|existing| existing == serialized) {
        return Ok(());
    }
    fs::write(manifest_path, serialized)
        .map_err(|err| format!("could not write {}: {err}", manifest_path.display()))
}

fn manifest_contains_key(path: &Path, expected_key: &str) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(JsonValue::Object(root)) = serde_json::from_str::<JsonValue>(&raw) else {
        return false;
    };
    let Some(JsonValue::Array(apps)) = root.get("applications") else {
        return false;
    };
    apps.iter().any(|app| {
        app.as_object()
            .and_then(|obj| obj.get("app_key"))
            .and_then(JsonValue::as_str)
            == Some(expected_key)
    })
}

fn vrappconfig_path_for(steamvr_config_dir: &Path, app_key: &str) -> PathBuf {
    steamvr_config_dir
        .join("vrappconfig")
        .join(format!("{app_key}.vrappconfig"))
}

fn vrappconfig_path(steamvr_config_dir: &Path) -> PathBuf {
    vrappconfig_path_for(steamvr_config_dir, SERVER_APP_KEY)
}

fn vrappconfig_autolaunch_enabled(steamvr_config_dir: &Path, app_key: &str) -> bool {
    let Ok(raw_cfg) = fs::read_to_string(vrappconfig_path_for(steamvr_config_dir, app_key)) else {
        return false;
    };
    let Ok(JsonValue::Object(cfg_obj)) = serde_json::from_str::<JsonValue>(&raw_cfg) else {
        return false;
    };
    cfg_obj.get("autolaunch").and_then(JsonValue::as_bool) == Some(true)
}

/// Reads whether `DangoFBT` is currently enabled to auto-launch with SteamVR.
#[must_use]
pub fn read_autolaunch_in(steamvr_config_dir: &Path, manifest_path: &Path) -> bool {
    if !vrappconfig_autolaunch_enabled(steamvr_config_dir, SERVER_APP_KEY) {
        return false;
    }

    let Ok(raw_appcfg) = fs::read_to_string(steamvr_config_dir.join("appconfig.json")) else {
        return false;
    };
    let Ok(JsonValue::Object(appcfg_obj)) = serde_json::from_str::<JsonValue>(&raw_appcfg) else {
        return false;
    };
    let Some(JsonValue::Array(paths)) = appcfg_obj.get("manifest_paths") else {
        return false;
    };
    paths.iter().any(|item| {
        let Some(entry) = item.as_str() else {
            return false;
        };
        if path_matches_entry(entry, manifest_path) {
            return true;
        }
        entry_is_server_manifest_leaf(entry)
            && manifest_contains_key(Path::new(entry), SERVER_APP_KEY)
    })
}

fn read_legacy_autolaunch_in(steamvr_config_dir: &Path) -> bool {
    if !vrappconfig_autolaunch_enabled(steamvr_config_dir, LEGACY_SERVER_APP_KEY) {
        return false;
    }
    let Ok(raw_appcfg) = fs::read_to_string(steamvr_config_dir.join("appconfig.json")) else {
        return false;
    };
    let Ok(JsonValue::Object(appcfg_obj)) = serde_json::from_str::<JsonValue>(&raw_appcfg) else {
        return false;
    };
    let Some(JsonValue::Array(paths)) = appcfg_obj.get("manifest_paths") else {
        return false;
    };
    paths.iter().any(|item| {
        let Some(entry) = item.as_str() else {
            return false;
        };
        if !entry_is_server_manifest_leaf(entry) {
            return false;
        }
        let path = Path::new(entry);
        !path.exists() || manifest_contains_key(path, LEGACY_SERVER_APP_KEY)
    })
}

fn appconfig_has_exact_manifest(steamvr_config_dir: &Path, manifest_path: &Path) -> bool {
    let Ok(raw_appcfg) = fs::read_to_string(steamvr_config_dir.join("appconfig.json")) else {
        return false;
    };
    let Ok(JsonValue::Object(appcfg_obj)) = serde_json::from_str::<JsonValue>(&raw_appcfg) else {
        return false;
    };
    let Some(JsonValue::Array(paths)) = appcfg_obj.get("manifest_paths") else {
        return false;
    };
    paths
        .iter()
        .filter_map(JsonValue::as_str)
        .any(|entry| path_matches_entry(entry, manifest_path))
}

/// Registers `manifest_path` in SteamVR's `appconfig.json` (`"manifest_paths"`),
/// preserving unrelated entries and deduplicating any prior `steamvr-app.vrmanifest` entry.
pub fn update_appconfig_manifest_paths(
    appconfig_path: &Path,
    manifest_path: &Path,
) -> Result<(), String> {
    if let Some(parent) = appconfig_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("could not create {}: {err}", parent.display()))?;
    }
    let mut root = if appconfig_path.is_file() {
        let raw = fs::read_to_string(appconfig_path)
            .map_err(|err| format!("could not read {}: {err}", appconfig_path.display()))?;
        if raw.trim().is_empty() {
            Map::new()
        } else {
            match serde_json::from_str::<JsonValue>(&raw)
                .map_err(|err| format!("invalid JSON in {}: {err}", appconfig_path.display()))?
            {
                JsonValue::Object(map) => map,
                _ => {
                    return Err(format!(
                        "{} root must be a JSON object",
                        appconfig_path.display()
                    ));
                }
            }
        }
    } else {
        Map::new()
    };

    let existing = match root.remove("manifest_paths") {
        Some(JsonValue::Array(arr)) => arr,
        _ => Vec::new(),
    };
    let mut next_paths: Vec<JsonValue> = existing
        .into_iter()
        .filter(|val| {
            val.as_str().is_none_or(|entry| {
                !entry_is_server_manifest_leaf(entry) && !path_matches_entry(entry, manifest_path)
            })
        })
        .collect();
    next_paths.push(JsonValue::String(normalize_steamvr_path(manifest_path)));
    root.insert("manifest_paths".into(), JsonValue::Array(next_paths));

    let serialized = serde_json::to_string_pretty(&JsonValue::Object(root))
        .map_err(|err| format!("could not serialize {}: {err}", appconfig_path.display()))?;
    fs::write(appconfig_path, serialized)
        .map_err(|err| format!("could not write {}: {err}", appconfig_path.display()))
}

/// Writes `vrappconfig/dev.dangovr.dangofbt.server.vrappconfig` preserving `"last_launch_time"`.
pub fn write_vrappconfig_autolaunch(
    steamvr_config_dir: &Path,
    enabled: bool,
) -> Result<(), String> {
    write_vrappconfig_autolaunch_for(steamvr_config_dir, SERVER_APP_KEY, enabled)
}

fn write_vrappconfig_autolaunch_for(
    steamvr_config_dir: &Path,
    app_key: &str,
    enabled: bool,
) -> Result<(), String> {
    let path = vrappconfig_path_for(steamvr_config_dir, app_key);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("could not create {}: {err}", parent.display()))?;
    }
    let mut root = if path.is_file() {
        let raw = fs::read_to_string(&path)
            .map_err(|err| format!("could not read {}: {err}", path.display()))?;
        if raw.trim().is_empty() {
            Map::new()
        } else {
            match serde_json::from_str::<JsonValue>(&raw)
                .map_err(|err| format!("invalid JSON in {}: {err}", path.display()))?
            {
                JsonValue::Object(map) => map,
                _ => Map::new(),
            }
        }
    } else {
        Map::new()
    };

    root.insert("autolaunch".into(), JsonValue::Bool(enabled));
    if !root.contains_key("last_launch_time") {
        root.insert("last_launch_time".into(), JsonValue::String("0".into()));
    }

    let serialized = serde_json::to_string_pretty(&JsonValue::Object(root))
        .map_err(|err| format!("could not serialize {}: {err}", path.display()))?;
    fs::write(&path, serialized).map_err(|err| format!("could not write {}: {err}", path.display()))
}

#[cfg(any(target_os = "linux", windows))]
fn configure_live(manifest_path: &Path, enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use dangofbt_host::steamvr_status::{check_openvr_access, steamvr_process_pid};

        let pid = steamvr_process_pid().ok_or("SteamVR is no longer running")?;
        check_openvr_access(pid).map_err(|err| {
            format!(
                "SteamVR auto-launch (PID {}) cannot access vrserver PID {pid}: {err}",
                std::process::id()
            )
        })?;
    }
    dangofbt_host::configure_application_autolaunch(
        None,
        Some(Path::new(&normalize_steamvr_path(manifest_path))),
        SERVER_APP_KEY,
        enabled,
    )
}

/// Synchronizes SteamVR auto-launch state against explicit paths and flags (exposed for tests).
pub fn sync_autolaunch_in(
    steamvr_config_dir: Option<&Path>,
    manifest_path: &Path,
    exe_path: &Path,
    enabled: bool,
    steamvr_running: bool,
) -> Result<(), String> {
    #[cfg(any(target_os = "linux", windows))]
    let live: Option<ConfigureLive> = steamvr_running.then_some(configure_live);
    #[cfg(not(any(target_os = "linux", windows)))]
    let live = {
        let _ = steamvr_running;
        None
    };
    sync_autolaunch_with(steamvr_config_dir, manifest_path, exe_path, enabled, live)
}

type ConfigureLive = fn(&Path, bool) -> Result<(), String>;

fn sync_autolaunch_with(
    steamvr_config_dir: Option<&Path>,
    manifest_path: &Path,
    exe_path: &Path,
    enabled: bool,
    live: Option<ConfigureLive>,
) -> Result<(), String> {
    if enabled {
        let Some(cfg_dir) = steamvr_config_dir else {
            return Err("SteamVR installation not found (openvrpaths.vrpath missing)".to_owned());
        };
        write_server_manifest(manifest_path, exe_path)?;
        if let Some(configure) = live {
            return configure(manifest_path, true);
        }
        update_appconfig_manifest_paths(&cfg_dir.join("appconfig.json"), manifest_path)?;
        write_vrappconfig_autolaunch(cfg_dir, true)?;
        if vrappconfig_autolaunch_enabled(cfg_dir, LEGACY_SERVER_APP_KEY) {
            let _ = write_vrappconfig_autolaunch_for(cfg_dir, LEGACY_SERVER_APP_KEY, false);
        }
        return Ok(());
    }

    let Some(cfg_dir) = steamvr_config_dir else {
        return Ok(());
    };
    let appcfg = vrappconfig_path(cfg_dir);
    let legacy_enabled = vrappconfig_autolaunch_enabled(cfg_dir, LEGACY_SERVER_APP_KEY);
    let has_registration = appcfg.is_file()
        || legacy_enabled
        || manifest_path.is_file()
        || appconfig_has_exact_manifest(cfg_dir, manifest_path);
    if !has_registration {
        return Ok(());
    }
    if let Some(configure) = live {
        configure(manifest_path, false)?;
        if legacy_enabled {
            let _ = write_vrappconfig_autolaunch_for(cfg_dir, LEGACY_SERVER_APP_KEY, false);
        }
        return Ok(());
    }
    if appcfg.is_file() || appconfig_has_exact_manifest(cfg_dir, manifest_path) {
        write_vrappconfig_autolaunch(cfg_dir, false)?;
    }
    if legacy_enabled {
        write_vrappconfig_autolaunch_for(cfg_dir, LEGACY_SERVER_APP_KEY, false)?;
    }
    Ok(())
}

/// Reads effective SteamVR auto-launch state in `steamvr_config_dir`, refreshing the manifest
/// or migrating a legacy `io.slimevr-rust.server` auto-launch registration when enabled.
pub fn read_and_refresh_autolaunch_in(
    steamvr_config_dir: &Path,
    manifest_path: &Path,
    exe_path: &Path,
) -> Result<bool, String> {
    let enabled = read_autolaunch_in(steamvr_config_dir, manifest_path);
    if enabled {
        let _ = write_server_manifest(manifest_path, exe_path);
        if !appconfig_has_exact_manifest(steamvr_config_dir, manifest_path) {
            let _ = update_appconfig_manifest_paths(
                &steamvr_config_dir.join("appconfig.json"),
                manifest_path,
            );
        }
        return Ok(true);
    }

    if read_legacy_autolaunch_in(steamvr_config_dir) {
        write_server_manifest(manifest_path, exe_path)?;
        update_appconfig_manifest_paths(&steamvr_config_dir.join("appconfig.json"), manifest_path)?;
        write_vrappconfig_autolaunch(steamvr_config_dir, true)?;
        write_vrappconfig_autolaunch_for(steamvr_config_dir, LEGACY_SERVER_APP_KEY, false)?;
        return Ok(true);
    }

    Ok(false)
}

/// Reads effective SteamVR auto-launch state and refreshes the manifest binary path when enabled.
pub fn read_and_refresh_autolaunch(
    config_dir: &Path,
    exe_path: &Path,
) -> Result<Option<bool>, String> {
    if !is_supported() || is_isolated_test_mode() {
        return Ok(None);
    }
    let Some(steamvr_config_dir) = resolve_steamvr_config_dir() else {
        return Ok(None);
    };
    let manifest_path = config_dir.join(SERVER_MANIFEST_FILENAME);
    read_and_refresh_autolaunch_in(&steamvr_config_dir, &manifest_path, exe_path).map(Some)
}

/// Synchronizes SteamVR auto-launch setting using host discovery paths.
pub fn sync_autolaunch(config_dir: &Path, exe_path: &Path, enabled: bool) -> Result<(), String> {
    if !is_supported() {
        return Err("SteamVR auto-launch is not supported on this platform".to_owned());
    }
    if is_isolated_test_mode() {
        return Ok(());
    }
    let steamvr_config_dir = resolve_steamvr_config_dir();
    let manifest_path = config_dir.join(SERVER_MANIFEST_FILENAME);
    let steamvr_running = dangofbt_host::steamvr_status::is_steamvr_process_running();
    sync_autolaunch_in(
        steamvr_config_dir.as_deref(),
        &manifest_path,
        exe_path,
        enabled,
        steamvr_running,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn unique_dir(prefix: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn normalizes_windows_extended_paths() {
        #[cfg(windows)]
        {
            assert_eq!(
                normalize_steamvr_path(Path::new(
                    r"\\?\C:\Users\example\AppData\Local\DangoFBT.exe"
                )),
                r"C:\Users\example\AppData\Local\DangoFBT.exe"
            );
            assert_eq!(
                normalize_steamvr_path(Path::new(r"\\?\UNC\server\share\DangoFBT.exe")),
                r"\\server\share\DangoFBT.exe"
            );
        }
        assert!(entry_is_server_manifest_leaf(
            r"C:\foo\bar\steamvr-app.vrmanifest"
        ));
        assert!(entry_is_server_manifest_leaf(
            "/tmp/dangofbt/steamvr-app.vrmanifest"
        ));
    }

    #[test]
    fn enable_read_disable_and_preserve_existing_steamvr_configs() {
        let tmp = unique_dir("dangofbt-steamvr-autolaunch");
        let steamvr_cfg = tmp.join("steamvr_cfg");
        let app_cfg = tmp.join("app_cfg");
        fs::create_dir_all(&steamvr_cfg).unwrap();
        fs::create_dir_all(&app_cfg).unwrap();

        let existing_appconfig = json!({
            "jsonid": "AppConfig",
            "manifest_paths": [
                "/opt/other/steamapps.vrmanifest",
                "/old/moved/steamvr-app.vrmanifest"
            ],
            "extra_key": "keep_me"
        });
        fs::write(
            steamvr_cfg.join("appconfig.json"),
            serde_json::to_string_pretty(&existing_appconfig).unwrap(),
        )
        .unwrap();

        fs::create_dir_all(steamvr_cfg.join("vrappconfig")).unwrap();
        fs::write(
            vrappconfig_path(&steamvr_cfg),
            serde_json::to_string_pretty(&json!({
                "autolaunch": false,
                "last_launch_time": "1700000000"
            }))
            .unwrap(),
        )
        .unwrap();

        let exe_path = tmp.join("bin").join("DangoFBT");
        fs::create_dir_all(exe_path.parent().unwrap()).unwrap();
        fs::write(&exe_path, b"binary").unwrap();
        let manifest_path = app_cfg.join(SERVER_MANIFEST_FILENAME);

        assert!(!read_autolaunch_in(&steamvr_cfg, &manifest_path));

        sync_autolaunch_in(Some(&steamvr_cfg), &manifest_path, &exe_path, true, false).unwrap();
        assert!(read_autolaunch_in(&steamvr_cfg, &manifest_path));

        // Verify unrelated entries and old timestamp preserved, and old leaf entry deduplicated.
        let updated_appconfig: JsonValue =
            serde_json::from_str(&fs::read_to_string(steamvr_cfg.join("appconfig.json")).unwrap())
                .unwrap();
        assert_eq!(updated_appconfig["extra_key"], "keep_me");
        let paths = updated_appconfig["manifest_paths"].as_array().unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(
            paths[0].as_str().unwrap(),
            "/opt/other/steamapps.vrmanifest"
        );
        assert!(
            paths[1]
                .as_str()
                .unwrap()
                .ends_with(SERVER_MANIFEST_FILENAME)
        );

        sync_autolaunch_in(Some(&steamvr_cfg), &manifest_path, &exe_path, false, false).unwrap();
        assert!(!read_autolaunch_in(&steamvr_cfg, &manifest_path));

        let updated_vrappconfig: JsonValue =
            serde_json::from_str(&fs::read_to_string(vrappconfig_path(&steamvr_cfg)).unwrap())
                .unwrap();
        assert_eq!(updated_vrappconfig["autolaunch"], false);
        assert_eq!(updated_vrappconfig["last_launch_time"], "1700000000");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn failed_live_enable_does_not_register_on_disk() {
        let tmp = unique_dir("dangofbt-live-enable");
        let cfg = tmp.join("steamvr_cfg");
        let manifest = tmp.join(SERVER_MANIFEST_FILENAME);
        write_vrappconfig_autolaunch_for(&cfg, LEGACY_SERVER_APP_KEY, true).unwrap();

        let result = sync_autolaunch_with(
            Some(&cfg),
            &manifest,
            &tmp.join("DangoFBT"),
            true,
            Some(|path, enabled| {
                assert!(enabled && path.is_file());
                Err("OpenVR timed out".into())
            }),
        );

        assert_eq!(result, Err("OpenVR timed out".into()));
        assert!(!cfg.join("appconfig.json").exists());
        assert!(!vrappconfig_path(&cfg).exists());
        assert!(vrappconfig_autolaunch_enabled(&cfg, LEGACY_SERVER_APP_KEY));
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn failed_live_disable_preserves_disk_autolaunch() {
        let tmp = unique_dir("dangofbt-live-disable");
        let cfg = tmp.join("steamvr_cfg");
        let manifest = tmp.join(SERVER_MANIFEST_FILENAME);
        let exe = tmp.join("DangoFBT");
        fs::create_dir_all(&cfg).unwrap();
        sync_autolaunch_in(Some(&cfg), &manifest, &exe, true, false).unwrap();
        write_vrappconfig_autolaunch_for(&cfg, LEGACY_SERVER_APP_KEY, true).unwrap();

        let result = sync_autolaunch_with(
            Some(&cfg),
            &manifest,
            &exe,
            false,
            Some(|_, enabled| {
                assert!(!enabled);
                Err("OpenVR timed out".into())
            }),
        );

        assert_eq!(result, Err("OpenVR timed out".into()));
        assert!(read_autolaunch_in(&cfg, &manifest));
        assert!(vrappconfig_autolaunch_enabled(&cfg, LEGACY_SERVER_APP_KEY));
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn missing_steamvr_dir_errors_on_enable_and_noop_on_disable() {
        let tmp = unique_dir("dangofbt-steamvr-missing");
        let manifest_path = tmp.join(SERVER_MANIFEST_FILENAME);
        let exe_path = tmp.join("DangoFBT");
        assert!(sync_autolaunch_in(None, &manifest_path, &exe_path, true, false).is_err());
        assert!(sync_autolaunch_in(None, &manifest_path, &exe_path, false, false).is_ok());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn read_and_refresh_updates_manifest_path_when_exe_moves() {
        let tmp = unique_dir("dangofbt-steamvr-refresh");
        let steamvr_cfg = tmp.join("steamvr_cfg");
        let app_cfg = tmp.join("app_cfg");
        fs::create_dir_all(&steamvr_cfg).unwrap();
        fs::create_dir_all(&app_cfg).unwrap();

        let old_exe = tmp.join("v1").join("DangoFBT");
        let new_exe = tmp.join("v2").join("DangoFBT");
        fs::create_dir_all(old_exe.parent().unwrap()).unwrap();
        fs::create_dir_all(new_exe.parent().unwrap()).unwrap();
        fs::write(&old_exe, b"v1").unwrap();
        fs::write(&new_exe, b"v2").unwrap();

        let manifest_path = app_cfg.join(SERVER_MANIFEST_FILENAME);
        sync_autolaunch_in(Some(&steamvr_cfg), &manifest_path, &old_exe, true, false).unwrap();
        assert!(read_autolaunch_in(&steamvr_cfg, &manifest_path));

        write_server_manifest(&manifest_path, &new_exe).unwrap();
        let manifest_json: JsonValue =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        let key = if cfg!(windows) {
            "binary_path_windows"
        } else {
            "binary_path_linux"
        };
        assert_eq!(
            manifest_json["applications"][0][key].as_str().unwrap(),
            normalize_steamvr_path(&new_exe)
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn read_and_refresh_migrates_legacy_slimevr_rust_autolaunch() {
        let tmp = unique_dir("dangofbt-steamvr-migrate");
        let steamvr_cfg = tmp.join("steamvr_cfg");
        let legacy_app_cfg = tmp.join("slimevr-rust");
        let new_app_cfg = tmp.join("dangofbt");
        fs::create_dir_all(steamvr_cfg.join("vrappconfig")).unwrap();
        fs::create_dir_all(&legacy_app_cfg).unwrap();
        fs::create_dir_all(&new_app_cfg).unwrap();

        let legacy_manifest = legacy_app_cfg.join(SERVER_MANIFEST_FILENAME);
        fs::write(
            &legacy_manifest,
            serde_json::to_string_pretty(&json!({
                "source": "builtin",
                "applications": [{
                    "app_key": LEGACY_SERVER_APP_KEY,
                    "launch_type": "binary",
                    "is_dashboard_overlay": true,
                }]
            }))
            .unwrap(),
        )
        .unwrap();

        fs::write(
            steamvr_cfg.join("appconfig.json"),
            serde_json::to_string_pretty(&json!({
                "jsonid": "AppConfig",
                "manifest_paths": [
                    "/opt/other/steamapps.vrmanifest",
                    normalize_steamvr_path(&legacy_manifest)
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        fs::write(
            vrappconfig_path_for(&steamvr_cfg, LEGACY_SERVER_APP_KEY),
            serde_json::to_string_pretty(&json!({
                "autolaunch": true,
                "last_launch_time": "1700000123"
            }))
            .unwrap(),
        )
        .unwrap();

        let new_exe = tmp.join("bin").join("DangoFBT");
        fs::create_dir_all(new_exe.parent().unwrap()).unwrap();
        fs::write(&new_exe, b"binary").unwrap();
        let new_manifest = new_app_cfg.join(SERVER_MANIFEST_FILENAME);

        assert!(!read_autolaunch_in(&steamvr_cfg, &new_manifest));
        assert!(read_and_refresh_autolaunch_in(&steamvr_cfg, &new_manifest, &new_exe).unwrap());
        assert!(read_autolaunch_in(&steamvr_cfg, &new_manifest));

        let migrated_manifest: JsonValue =
            serde_json::from_str(&fs::read_to_string(&new_manifest).unwrap()).unwrap();
        assert_eq!(
            migrated_manifest["applications"][0]["app_key"],
            SERVER_APP_KEY
        );

        let updated_appcfg: JsonValue =
            serde_json::from_str(&fs::read_to_string(steamvr_cfg.join("appconfig.json")).unwrap())
                .unwrap();
        let paths = updated_appcfg["manifest_paths"].as_array().unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0], "/opt/other/steamapps.vrmanifest");
        assert_eq!(paths[1], normalize_steamvr_path(&new_manifest));

        let new_vrapp: JsonValue =
            serde_json::from_str(&fs::read_to_string(vrappconfig_path(&steamvr_cfg)).unwrap())
                .unwrap();
        assert_eq!(new_vrapp["autolaunch"], true);

        let legacy_vrapp: JsonValue = serde_json::from_str(
            &fs::read_to_string(vrappconfig_path_for(&steamvr_cfg, LEGACY_SERVER_APP_KEY)).unwrap(),
        )
        .unwrap();
        assert_eq!(legacy_vrapp["autolaunch"], false);
        assert_eq!(legacy_vrapp["last_launch_time"], "1700000123");

        let _ = fs::remove_dir_all(&tmp);
    }
}
