//! Implementations of `dangofbt-native-core` SteamVR overlay and driver maintenance hooks.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dangofbt_host::{EngineHandle, RunningServer};
use dangofbt_native_core::hooks::{
    OverlayController, OverlayRuntimeHooks, SteamVrPlatformHooks, register_overlay_hooks,
    register_steamvr_hooks,
};
use dangofbt_native_core::runtime_singleton::env_flag_present;
use dangofbt_native_core::ui_prefs::OverlayPreferences;
use dangofbt_steamvr::steamvr_driver::{
    DriverUpdate, SteamVrDriverPathsReport, clear_driver_install_request,
    inspect_steamvr_driver_paths, manifest_driver_version, register_bundled_driver_clean,
    set_steamvr_driver_provider_in, unregister_all_bundled_drivers, update_bundled_driver,
};
use dangofbt_steamvr::steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, STEAMVR_WEB_ADDR, SteamVrDriverProvider,
    SteamVrDriverVersions, UPSTREAM_DRIVER_ID, disable_steamvr_driver_at, enable_steamvr_driver,
    fetch_steamvr_drivers_with_versions, is_steamvr_process_running, select_steamvr_driver_at,
};
use serde_json::{Value as JsonValue, json};

use crate::overlay::Supervisor;

const DRIVER_OPT_OUT_FILE: &str = "steamvr-driver.disabled";

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Supervisor>();
};

impl OverlayController for Supervisor {
    fn update_preferences(&self, prefs: OverlayPreferences) {
        self.update(prefs);
    }

    fn body_check(&self, engine: &EngineHandle, action: &str, options: JsonValue) -> JsonValue {
        Supervisor::body_check(self, engine, action, options)
    }

    fn measurement_assistant(
        &self,
        engine: &EngineHandle,
        action: &str,
        options: JsonValue,
    ) -> JsonValue {
        Supervisor::measurement_assistant(self, engine, action, options)
    }
}

struct DesktopOverlayHooks;

impl OverlayRuntimeHooks for DesktopOverlayHooks {
    fn start_supervisor(&self, server: &RunningServer) -> Option<Box<dyn OverlayController>> {
        Supervisor::start(server)
            .map(|supervisor| -> Box<dyn OverlayController> { Box::new(supervisor) })
    }
}

struct DesktopSteamVrHooks;

impl SteamVrPlatformHooks for DesktopSteamVrHooks {
    fn is_autolaunch_supported(&self) -> bool {
        crate::steamvr_autolaunch::is_supported()
    }

    fn is_steamvr_process_running(&self) -> bool {
        is_steamvr_process_running()
    }

    fn read_start_with_steamvr(
        &self,
        config_dir: &Path,
        exe_path: &Path,
    ) -> Result<Option<bool>, String> {
        crate::steamvr_autolaunch::read_and_refresh_autolaunch(config_dir, exe_path)
    }

    fn sync_start_with_steamvr(
        &self,
        config_dir: &Path,
        exe_path: &Path,
        enabled: bool,
    ) -> Result<(), String> {
        crate::steamvr_autolaunch::sync_autolaunch(config_dir, exe_path, enabled)
    }

    fn enable_steamvr_driver(&self) -> Result<(), String> {
        enable_steamvr_driver()
    }

    fn steamvr_driver_action(&self, config_dir: &Path, action: &str) -> Result<String, String> {
        run_steamvr_driver_action(config_dir, action)
    }

    fn steamvr_maintenance_json(&self, engine: Option<&EngineHandle>) -> JsonValue {
        steamvr_maintenance_json(engine)
    }
}

pub(crate) fn register() {
    let _ = register_overlay_hooks(Arc::new(DesktopOverlayHooks));
    let _ = register_steamvr_hooks(Arc::new(DesktopSteamVrHooks));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ManualDriverAction {
    Register,
    SwitchBundled,
    SwitchUpstream,
    Unregister,
    UnregisterAll,
}

impl ManualDriverAction {
    const fn provider(self) -> Option<SteamVrDriverProvider> {
        match self {
            Self::Register | Self::SwitchBundled => Some(SteamVrDriverProvider::Bundled),
            Self::SwitchUpstream => Some(SteamVrDriverProvider::Upstream),
            Self::Unregister | Self::UnregisterAll => None,
        }
    }

    const fn clears_opt_out(self) -> bool {
        matches!(self, Self::Register | Self::SwitchBundled)
    }

    const fn sets_opt_out(self) -> bool {
        matches!(self, Self::UnregisterAll)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriverAction {
    Startup,
    Ignore,
    Manual(ManualDriverAction),
}

impl DriverAction {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "startup" => Ok(Self::Startup),
            "ignore" => Ok(Self::Ignore),
            "register" => Ok(Self::Manual(ManualDriverAction::Register)),
            "switch_dango" | "switch_rust" => Ok(Self::Manual(ManualDriverAction::SwitchBundled)),
            "switch_official" => Ok(Self::Manual(ManualDriverAction::SwitchUpstream)),
            "unregister" => Ok(Self::Manual(ManualDriverAction::Unregister)),
            "unregister_all" => Ok(Self::Manual(ManualDriverAction::UnregisterAll)),
            other => Err(format!("unknown SteamVR driver action: {other}")),
        }
    }
}

fn driver_opt_out_path(config_dir: &Path) -> PathBuf {
    config_dir.join(DRIVER_OPT_OUT_FILE)
}

fn is_driver_update_ignored(config_dir: &Path) -> bool {
    driver_opt_out_path(config_dir).exists()
}

fn set_driver_update_ignored(config_dir: &Path, ignored: bool) -> Result<(), String> {
    let path = driver_opt_out_path(config_dir);
    if ignored {
        fs::create_dir_all(config_dir).map_err(|err| format!("{}: {err}", config_dir.display()))?;
        fs::write(&path, b"1").map_err(|err| format!("{}: {err}", path.display()))
    } else {
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("{}: {err}", path.display())),
        }
    }
}

fn read_steamvr_settings_driver_state(path: &Path, driver_id: &str) -> (Option<bool>, bool) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (None, false);
    };
    let Ok(JsonValue::Object(root)) = serde_json::from_str::<JsonValue>(&raw) else {
        return (None, false);
    };
    let target_key = format!("driver_{driver_id}");
    let Some((_, JsonValue::Object(section))) = root
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&target_key))
    else {
        return (None, false);
    };
    let enabled = section.get("enable").and_then(JsonValue::as_bool);
    let blocked = section
        .get("blocked_by_safe_mode")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    (enabled, blocked)
}

fn disable_bundled_drivers() -> Result<(), String> {
    let bundled = disable_steamvr_driver_at(STEAMVR_WEB_ADDR, BUNDLED_DRIVER_ID);
    let legacy = disable_steamvr_driver_at(STEAMVR_WEB_ADDR, LEGACY_BUNDLED_DRIVER_ID);
    bundled.and(legacy)
}

fn run_steamvr_driver_action(config_dir: &Path, action: &str) -> Result<String, String> {
    if action == "startup" {
        if env_flag_present("DANGOFBT_DISABLE_IPC", "SLIMEVR_DISABLE_IPC") {
            return Ok(String::new());
        }
        #[cfg(target_os = "linux")]
        if let Some(installation) = crate::flatpak_driver::Installation::detect() {
            return Ok(if installation.startup()? {
                "running"
            } else {
                ""
            }
            .into());
        }
    }

    run_steamvr_driver_action_with(
        config_dir,
        action,
        update_bundled_driver,
        clear_driver_install_request,
        apply_manual_driver_action,
    )
}

fn run_steamvr_driver_action_with(
    config_dir: &Path,
    action: &str,
    update_startup: impl FnOnce() -> Result<DriverUpdate, String>,
    clear_pending: impl FnOnce() -> Result<(), String>,
    apply_manual: impl FnOnce(ManualDriverAction) -> Result<String, String>,
) -> Result<String, String> {
    match DriverAction::parse(action)? {
        DriverAction::Startup => {
            if is_driver_update_ignored(config_dir) {
                return Ok(String::new());
            }
            Ok(match update_startup()? {
                DriverUpdate::Ready => "",
                DriverUpdate::SteamVrRunning => "running",
                DriverUpdate::MissingRegistry => "missing",
            }
            .into())
        }
        DriverAction::Ignore => {
            set_driver_update_ignored(config_dir, true)?;
            // Best-effort cleanup of pending setup markers; read-only install dirs (e.g. Program Files) must not fail ignore.
            let _ = clear_pending();
            Ok(String::new())
        }
        DriverAction::Manual(manual) => {
            let message = apply_manual(manual)?;
            if manual.clears_opt_out() {
                set_driver_update_ignored(config_dir, false)?;
            } else if manual.sets_opt_out() {
                set_driver_update_ignored(config_dir, true)?;
            }
            Ok(message)
        }
    }
}

fn apply_manual_driver_action(action: ManualDriverAction) -> Result<String, String> {
    use SteamVrDriverProvider::{Bundled, Upstream};

    let provider = action.provider();

    #[cfg(target_os = "linux")]
    if let Some(installation) = crate::flatpak_driver::Installation::detect() {
        match action {
            ManualDriverAction::UnregisterAll => {
                let message = installation.unregister_all()?;
                let _ = disable_bundled_drivers();
                return Ok(message);
            }
            _ => match provider {
                Some(target) => {
                    if target == Bundled {
                        installation.set_registered(true)?;
                    }
                    let live = select_steamvr_driver_at(STEAMVR_WEB_ADDR, target);
                    if action != ManualDriverAction::Register {
                        live?;
                    }
                }
                None => {
                    installation.set_registered(false)?;
                    let _ = disable_bundled_drivers();
                }
            },
        }
        return Ok(String::new());
    }

    let paths = inspect_steamvr_driver_paths();
    let settings = paths.steamvr_settings_file.as_deref();
    if action == ManualDriverAction::UnregisterAll {
        if is_steamvr_process_running() {
            return Err(
                "SteamVR is currently running. Close SteamVR and try again to finish unregistering the driver."
                    .into(),
            );
        }
        if paths.openvr_paths_file.is_none() {
            let _ = clear_driver_install_request();
            return Ok(String::new());
        }
        let removed = unregister_all_bundled_drivers()?;
        let _ = disable_bundled_drivers();
        if let Some(path) = settings {
            set_steamvr_driver_provider_in(path, None)?;
        }
        let _ = clear_driver_install_request();
        return Ok(format!("Unregistered {} entry(ies)", removed.len()));
    }
    let Some(target) = provider else {
        let removed = unregister_all_bundled_drivers()?;
        let live = disable_bundled_drivers();
        if let Some(path) = settings {
            set_steamvr_driver_provider_in(path, None)?;
        } else {
            live?;
        }
        clear_driver_install_request()?;
        return Ok(format!("Unregistered {} entry(ies)", removed.len()));
    };

    let registered = if target == Bundled
        && (action == ManualDriverAction::Register || paths.bundled_dir.is_some())
    {
        Some(register_bundled_driver_clean()?)
    } else {
        if let Some(path) = settings {
            set_steamvr_driver_provider_in(path, provider)?;
        }
        None
    };
    let mode = match select_steamvr_driver_at(STEAMVR_WEB_ADDR, target) {
        Ok(()) => "http",
        Err(_) if settings.is_some() => "file",
        Err(error) => return Err(error),
    };
    clear_driver_install_request()?;
    if action == ManualDriverAction::Register
        && let Some(dir) = registered
    {
        return Ok(format!("Registered {}", dir.display()));
    }
    match target {
        Bundled => Ok(format!("Switched to {BUNDLED_DRIVER_ID} ({mode})")),
        Upstream => Ok(format!("Switched to SlimeVR ({mode})")),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct MaintenanceDriverVersions {
    bundled: Option<String>,
    registered: Option<String>,
    official: Option<String>,
}

fn resolve_driver_versions(
    paths: &SteamVrDriverPathsReport,
    live_versions: Option<&SteamVrDriverVersions>,
) -> MaintenanceDriverVersions {
    let bundled = paths
        .bundled_dir
        .as_deref()
        .and_then(manifest_driver_version);
    let registered = paths
        .bundled_registered_paths
        .iter()
        .find_map(|p| manifest_driver_version(p))
        .or_else(|| live_versions.and_then(|v| v.bundled.clone()));
    let official = paths
        .official_detected_paths
        .iter()
        .find_map(|p| manifest_driver_version(p))
        .or_else(|| live_versions.and_then(|v| v.upstream.clone()));
    MaintenanceDriverVersions {
        bundled,
        registered,
        official,
    }
}

fn steamvr_maintenance_json(engine: Option<&EngineHandle>) -> JsonValue {
    #[cfg(target_os = "linux")]
    let (paths, flatpak) = crate::flatpak_driver::Installation::detect()
        .map(|app| app.inspect())
        .unwrap_or_else(|| (inspect_steamvr_driver_paths(), JsonValue::Null));
    #[cfg(not(target_os = "linux"))]
    let (paths, flatpak) = (inspect_steamvr_driver_paths(), JsonValue::Null);
    // Flatpak cannot enumerate vrserver in another PID namespace.
    let process_visible = is_steamvr_process_running();
    let (live_report, live_versions) = if process_visible || !flatpak.is_null() {
        match fetch_steamvr_drivers_with_versions() {
            Ok((report, versions)) => (Some(report), Some(versions)),
            Err(_) => (None, None),
        }
    } else {
        (None, None)
    };
    let (bundled_disk_en, bundled_disk_blocked) = paths
        .steamvr_settings_file
        .as_deref()
        .map(|p| read_steamvr_settings_driver_state(p, BUNDLED_DRIVER_ID))
        .unwrap_or((None, false));
    let (official_disk_en, official_disk_blocked) = paths
        .steamvr_settings_file
        .as_deref()
        .map(|p| read_steamvr_settings_driver_state(p, UPSTREAM_DRIVER_ID))
        .unwrap_or((None, false));

    let bundled_registered = !paths.bundled_registered_paths.is_empty()
        || (flatpak.is_null() && live_report.is_some_and(|r| r.bundled_installed));
    let official_detected = !paths.official_detected_paths.is_empty()
        || live_report.is_some_and(|r| r.upstream_installed);
    let bundled_enabled = live_report
        .filter(|r| r.bundled_installed)
        .map(|r| r.bundled_enabled)
        .or(bundled_disk_en);
    let bundled_blocked =
        live_report.map_or(bundled_disk_blocked, |r| r.bundled_blocked_by_safe_mode);
    let official_enabled = live_report
        .filter(|r| r.upstream_installed)
        .map(|r| r.upstream_enabled)
        .or(official_disk_en);
    let official_blocked =
        live_report.map_or(official_disk_blocked, |r| r.upstream_blocked_by_safe_mode);
    let conflict_both_enabled = live_report.map_or(
        bundled_registered
            && official_detected
            && bundled_enabled.unwrap_or(true)
            && official_enabled.unwrap_or(true),
        |r| r.conflict_both_enabled,
    );
    let driver_connected = engine.is_some_and(|e| e.calibration_status().driver_connected);
    let versions = resolve_driver_versions(&paths, live_versions.as_ref());

    json!({
        "running": process_visible || live_report.is_some(),
        "flatpak": flatpak,
        "openvrFound": paths.openvr_paths_file.is_some(),
        "bundledDirFound": paths.bundled_dir.is_some(),
        "bundledVersion": versions.bundled,
        "bundledRegistered": bundled_registered,
        "registeredVersion": versions.registered,
        "bundledPaths": paths.bundled_registered_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "bundledEnabled": bundled_enabled,
        "bundledBlocked": bundled_blocked,
        "officialDetected": official_detected,
        "officialVersion": versions.official,
        "officialPaths": paths.official_detected_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "officialEnabled": official_enabled,
        "officialBlocked": official_blocked,
        "driverConnected": driver_connected,
        "conflictBothEnabled": conflict_both_enabled && (flatpak.is_null() || live_report.is_some()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "dangofbt-steamvr-{name}-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn ignore_persists_opt_out_suppresses_startup_and_tolerates_read_only_install_dir() {
        let temp = TempDir::new("ignore-suppresses-startup");
        let clear_called = Cell::new(false);
        let startup_called = Cell::new(false);

        let ignored = run_steamvr_driver_action_with(
            temp.path(),
            "ignore",
            || unreachable!("ignore must not call startup updater"),
            || {
                clear_called.set(true);
                Err("permission denied".into())
            },
            |_| unreachable!("ignore must not call manual action"),
        );

        assert_eq!(ignored, Ok(String::new()));
        assert!(clear_called.get());
        assert!(driver_opt_out_path(temp.path()).is_file());

        let startup = run_steamvr_driver_action_with(
            temp.path(),
            "startup",
            || {
                startup_called.set(true);
                Ok(DriverUpdate::MissingRegistry)
            },
            || Ok(()),
            |_| unreachable!("startup must not call manual action"),
        );

        assert_eq!(startup, Ok(String::new()));
        assert!(!startup_called.get());
    }

    #[test]
    fn register_and_switch_bundled_clear_opt_out_and_restore_startup_checks() {
        let temp = TempDir::new("register-clears-opt-out");
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "ignore",
                || Ok(DriverUpdate::Ready),
                || Ok(()),
                |_| Ok(String::new()),
            ),
            Ok(String::new())
        );

        // Failed manual registration keeps opt-out intact.
        let failed = run_steamvr_driver_action_with(
            temp.path(),
            "register",
            || Ok(DriverUpdate::Ready),
            || Ok(()),
            |action| {
                assert_eq!(action, ManualDriverAction::Register);
                Err("SteamVR not found".into())
            },
        );
        assert_eq!(failed, Err("SteamVR not found".into()));
        assert!(driver_opt_out_path(temp.path()).is_file());

        // Unregister and switch_official leave opt-out untouched.
        for kept in ["unregister", "switch_official"] {
            assert_eq!(
                run_steamvr_driver_action_with(
                    temp.path(),
                    kept,
                    || Ok(DriverUpdate::Ready),
                    || Ok(()),
                    |_| Ok("ok".into()),
                ),
                Ok("ok".into())
            );
            assert!(driver_opt_out_path(temp.path()).is_file());
        }

        // Successful register removes opt-out and restores startup detection.
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "register",
                || Ok(DriverUpdate::Ready),
                || Ok(()),
                |action| {
                    assert_eq!(action, ManualDriverAction::Register);
                    Ok("Registered /drivers/dangofbt".into())
                },
            ),
            Ok("Registered /drivers/dangofbt".into())
        );
        assert!(!driver_opt_out_path(temp.path()).exists());
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "startup",
                || Ok(DriverUpdate::MissingRegistry),
                || Ok(()),
                |_| Ok(String::new()),
            ),
            Ok("missing".into())
        );

        // Switching to the bundled driver also clears opt-out.
        for switch_action in ["switch_dango", "switch_rust"] {
            set_driver_update_ignored(temp.path(), true).unwrap();
            assert_eq!(
                run_steamvr_driver_action_with(
                    temp.path(),
                    switch_action,
                    || Ok(DriverUpdate::Ready),
                    || Ok(()),
                    |action| {
                        assert_eq!(action, ManualDriverAction::SwitchBundled);
                        Ok("Switched".into())
                    },
                ),
                Ok("Switched".into())
            );
            assert!(!driver_opt_out_path(temp.path()).exists());
        }
    }

    #[test]
    fn unregister_all_persists_opt_out_and_suppresses_startup_registration() {
        let temp = TempDir::new("unregister-all-opt-out");
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "unregister_all",
                || Ok(DriverUpdate::Ready),
                || Ok(()),
                |action| {
                    assert_eq!(action, ManualDriverAction::UnregisterAll);
                    Ok("Unregistered 1 entry(ies)".into())
                },
            ),
            Ok("Unregistered 1 entry(ies)".into())
        );
        assert!(driver_opt_out_path(temp.path()).is_file());
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "startup",
                || unreachable!("startup must respect opt-out after unregister_all"),
                || Ok(()),
                |_| Ok(String::new()),
            ),
            Ok(String::new())
        );
    }

    #[test]
    fn unknown_action_returns_error() {
        let temp = TempDir::new("unknown-action");
        let err = run_steamvr_driver_action_with(
            temp.path(),
            "bogus",
            || Ok(DriverUpdate::Ready),
            || Ok(()),
            |_| Ok(String::new()),
        )
        .unwrap_err();
        assert_eq!(err, "unknown SteamVR driver action: bogus");
    }

    #[test]
    fn resolve_driver_versions_prefers_disk_manifests_and_falls_back_to_live_versions() {
        let temp = TempDir::new("driver-versions");
        let bundled_dir = temp.path().join("bundled");
        let registered_unversioned = temp.path().join("registered-old");
        let registered_versioned = temp.path().join("registered-new");
        let official_dir = temp.path().join("official");
        for dir in [
            &bundled_dir,
            &registered_unversioned,
            &registered_versioned,
            &official_dir,
        ] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(
            bundled_dir.join("driver.vrdrivermanifest"),
            r#"{"name":"dangofbt","version":"26.12.0-beta.3"}"#,
        )
        .unwrap();
        fs::write(
            registered_unversioned.join("driver.vrdrivermanifest"),
            r#"{"name":"dangofbt"}"#,
        )
        .unwrap();
        fs::write(
            registered_versioned.join("driver.vrdrivermanifest"),
            r#"{"name":"dangofbt","version":"26.12.0-beta.2"}"#,
        )
        .unwrap();
        fs::write(
            official_dir.join("driver.vrdrivermanifest"),
            r#"{"name":"slimevr","version":"0.4.2"}"#,
        )
        .unwrap();

        let live = SteamVrDriverVersions {
            bundled: Some("26.12.0-beta.1".to_owned()),
            upstream: Some("0.4.0".to_owned()),
        };

        let paths = SteamVrDriverPathsReport {
            bundled_dir: Some(bundled_dir),
            bundled_registered_paths: vec![registered_unversioned.clone(), registered_versioned],
            official_detected_paths: vec![official_dir],
            ..Default::default()
        };
        assert_eq!(
            resolve_driver_versions(&paths, Some(&live)),
            MaintenanceDriverVersions {
                bundled: Some("26.12.0-beta.3".to_owned()),
                registered: Some("26.12.0-beta.2".to_owned()),
                official: Some("0.4.2".to_owned()),
            }
        );

        let fallback_paths = SteamVrDriverPathsReport {
            bundled_dir: None,
            bundled_registered_paths: vec![registered_unversioned],
            official_detected_paths: vec![temp.path().join("missing-official")],
            ..Default::default()
        };
        assert_eq!(
            resolve_driver_versions(&fallback_paths, Some(&live)),
            MaintenanceDriverVersions {
                bundled: None,
                registered: Some("26.12.0-beta.1".to_owned()),
                official: Some("0.4.0".to_owned()),
            }
        );
        assert_eq!(
            resolve_driver_versions(&fallback_paths, None),
            MaintenanceDriverVersions::default()
        );
    }
}
