//! Process-wide host shared by Native Shell sessions and the native viewport.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use dangofbt_host::{EngineHandle, HostOptions, RunningServer, StartupError};
use serde::Serialize;

const DEFAULT_UDP_PORT: u16 = 6969;
const DESKTOP: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Structured startup failure surfaced to the native shell UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupFailure {
    pub stage: String,
    pub endpoint: String,
    pub addr_in_use: bool,
    pub message: String,
}

impl StartupFailure {
    fn invalid_env(endpoint: &str, message: String) -> Self {
        Self {
            stage: "config-load".to_owned(),
            endpoint: endpoint.to_owned(),
            addr_in_use: false,
            message,
        }
    }

    fn shutting_down() -> Self {
        Self {
            stage: "shutting-down".to_owned(),
            endpoint: String::new(),
            addr_in_use: false,
            message: format!("{} server is shutting down", env!("DANGOFBT_APP_NAME")),
        }
    }

    fn from_host_error(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        if let Some(startup) = error.downcast_ref::<StartupError>() {
            Self {
                stage: startup.stage.as_str().to_owned(),
                endpoint: startup.endpoint.clone(),
                addr_in_use: startup.is_addr_in_use(),
                message: format!(
                    "could not start the {} server: {startup}",
                    env!("DANGOFBT_APP_NAME")
                ),
            }
        } else {
            Self {
                stage: "unknown".to_owned(),
                endpoint: String::new(),
                addr_in_use: false,
                message: format!(
                    "could not start the {} server: {error}",
                    env!("DANGOFBT_APP_NAME")
                ),
            }
        }
    }
}

enum ServerState {
    Running {
        #[cfg(any(windows, target_os = "linux"))]
        overlay: Option<crate::overlay::Supervisor>,
        server: RunningServer,
        #[cfg(target_os = "android")]
        usb_otg: crate::android_platform::AndroidUsbOtgSupervisor,
        #[cfg(target_os = "ios")]
        ipad_hid: Option<crate::ios_hid::Worker>,
    },
    Failed(StartupFailure),
    ShuttingDown,
}

static SERVER: Mutex<Option<ServerState>> = Mutex::new(None);

#[cfg(any(windows, target_os = "linux"))]
pub(crate) fn update_overlay_preferences(
    preferences: crate::nsh_exports::guidance::OverlayPreferences,
) {
    let guard = SERVER.lock().expect("runtime server lock poisoned");
    if let Some(ServerState::Running {
        overlay: Some(overlay),
        ..
    }) = guard.as_ref()
    {
        overlay.update(preferences);
    }
}

pub(crate) fn body_check(action: &str, options: serde_json::Value) -> serde_json::Value {
    #[cfg(any(windows, target_os = "linux"))]
    if let Some(ServerState::Running {
        server,
        overlay: Some(overlay),
        ..
    }) = SERVER
        .lock()
        .expect("runtime server lock poisoned")
        .as_ref()
    {
        return overlay.body_check(&server.handle(), action, options);
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = (action, options);
    serde_json::json!({"state": "unavailable"})
}

fn start_state() -> ServerState {
    match start() {
        Ok(server) => {
            #[cfg(target_os = "android")]
            crate::android_platform::start_foreground_service();
            #[cfg(target_os = "android")]
            let usb_otg = crate::android_platform::AndroidUsbOtgSupervisor::start(&server);
            ServerState::Running {
                #[cfg(target_os = "ios")]
                ipad_hid: if env_flag_present("DANGOFBT_DISABLE_HID", "SLIMEVR_DISABLE_HID") {
                    None
                } else {
                    crate::ios_hid::start(&server)
                },
                #[cfg(any(windows, target_os = "linux"))]
                overlay: server
                    .ipc_path()
                    .and_then(|_| crate::overlay::Supervisor::start(&server)),
                server,
                #[cfg(target_os = "android")]
                usb_otg,
            }
        }
        Err(err) => ServerState::Failed(err),
    }
}

/// Starts the in-process server on demand and returns a handle to its engine.
///
/// # Errors
/// Returns the structured startup failure if configuration or a transport could not be opened.
pub fn shared_engine_handle() -> Result<EngineHandle, StartupFailure> {
    let mut guard = SERVER.lock().expect("runtime server lock poisoned");
    if guard.is_none() {
        *guard = Some(start_state());
    }
    match guard.as_ref().expect("server state initialized") {
        ServerState::Running { server, .. } => Ok(server.handle()),
        ServerState::Failed(error) => Err(error.clone()),
        ServerState::ShuttingDown => Err(StartupFailure::shutting_down()),
    }
}

/// Retries starting the in-process server when it previously failed.
///
/// # Errors
/// Returns the structured startup failure if the retry also fails.
pub fn retry_shared_engine_handle() -> Result<EngineHandle, StartupFailure> {
    let mut guard = SERVER.lock().expect("runtime server lock poisoned");
    if matches!(guard.as_ref(), Some(ServerState::Failed(_)) | None) {
        *guard = Some(start_state());
    }
    match guard.as_ref().expect("server state initialized") {
        ServerState::Running { server, .. } => Ok(server.handle()),
        ServerState::Failed(error) => Err(error.clone()),
        ServerState::ShuttingDown => Err(StartupFailure::shutting_down()),
    }
}

/// Returns the engine handle only if another caller has already started the host.
pub fn try_shared_engine_handle() -> Option<EngineHandle> {
    let guard = SERVER.lock().ok()?;
    match guard.as_ref()? {
        ServerState::Running { server, .. } => Some(server.handle()),
        ServerState::Failed(_) | ServerState::ShuttingDown => None,
    }
}

/// Takes the shared running server out of process state and awaits a clean shutdown.
///
/// # Errors
/// Returns any worker or configuration flush error surfaced by `RunningServer::shutdown`.
pub fn shutdown_runtime() -> Result<(), String> {
    let taken = {
        let mut guard = SERVER.lock().expect("runtime server lock poisoned");
        match guard.take() {
            Some(running @ ServerState::Running { .. }) => {
                *guard = Some(ServerState::ShuttingDown);
                Some(running)
            }
            other => {
                *guard = other;
                None
            }
        }
    };
    if let Some(ServerState::Running {
        server,
        #[cfg(any(windows, target_os = "linux"))]
        overlay,
        #[cfg(target_os = "android")]
        usb_otg,
        #[cfg(target_os = "ios")]
        ipad_hid,
    }) = taken
    {
        #[cfg(any(windows, target_os = "linux"))]
        drop(overlay);
        #[cfg(target_os = "ios")]
        drop(ipad_hid);
        #[cfg(target_os = "android")]
        {
            usb_otg.stop();
            crate::android_platform::stop_foreground_service();
        }
        let out = server.shutdown().map_err(|error| error.to_string());
        let mut guard = SERVER.lock().expect("runtime server lock poisoned");
        if matches!(guard.as_ref(), Some(ServerState::ShuttingDown)) {
            *guard = None;
        }
        out
    } else {
        Ok(())
    }
}

fn read_env_pair(
    primary: &'static str,
    fallback: &'static str,
) -> Result<Option<(&'static str, String)>, (&'static str, env::VarError)> {
    match env::var(primary) {
        Ok(value) => Ok(Some((primary, value))),
        Err(env::VarError::NotPresent) => match env::var(fallback) {
            Ok(value) => Ok(Some((fallback, value))),
            Err(env::VarError::NotPresent) => Ok(None),
            Err(error) => Err((fallback, error)),
        },
        Err(error) => Err((primary, error)),
    }
}

pub(crate) fn env_flag_present(primary: &str, fallback: &str) -> bool {
    env::var_os(primary).is_some() || env::var_os(fallback).is_some()
}

fn explicit_config_dir_override() -> Option<PathBuf> {
    env::var_os("DANGOFBT_CONFIG_DIR")
        .filter(|dir| !dir.is_empty())
        .or_else(|| env::var_os("SLIMEVR_CONFIG_DIR").filter(|dir| !dir.is_empty()))
        .map(PathBuf::from)
}

fn legacy_config_sources(config_dir: &Path) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    let mut push_unique = |path: PathBuf| {
        if path != config_dir && !sources.contains(&path) {
            sources.push(path);
        }
    };

    if let Some(parent) = config_dir.parent() {
        push_unique(parent.join("slimevr-rust"));
    }

    #[cfg(target_os = "linux")]
    if env::var_os("FLATPAK_ID").is_some() {
        if let Some(home) = env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
        {
            push_unique(home.join(".var/app/io.slimevr_rust.SlimeVR/config/slimevr-rust"));
            let host_cfg = env::var_os("HOST_XDG_CONFIG_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(".config"));
            push_unique(host_cfg.join("slimevr-rust"));
        } else if let Some(host_cfg) = env::var_os("HOST_XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            push_unique(host_cfg.join("slimevr-rust"));
        }
    }

    sources
}

fn start() -> Result<RunningServer, StartupFailure> {
    #[cfg(all(target_os = "ios", target_abi = "sim"))]
    let simulated_hid = crate::ios_hid::fixture_enabled();
    #[cfg(not(all(target_os = "ios", target_abi = "sim")))]
    let simulated_hid = false;
    let udp_tracker_port = match read_env_pair("DANGOFBT_UDP_PORT", "SLIMEVR_UDP_PORT") {
        Ok(Some((name, port))) => port.parse::<u16>().map_err(|error| {
            StartupFailure::invalid_env(name, format!("invalid {name}: {error}"))
        })?,
        Ok(None) if simulated_hid => 0,
        Ok(None) => DEFAULT_UDP_PORT,
        Err((name, error)) => {
            return Err(StartupFailure::invalid_env(
                name,
                format!("invalid {name}: {error}"),
            ));
        }
    };
    let solarxr_ws_port = match read_env_pair("DANGOFBT_SOLARXR_WS_PORT", "SLIMEVR_SOLARXR_WS_PORT")
    {
        Ok(Some((name, port))) if !port.trim().is_empty() => {
            Some(port.trim().parse::<u16>().map_err(|error| {
                StartupFailure::invalid_env(name, format!("invalid {name}: {error}"))
            })?)
        }
        Ok(_) => None,
        Err((name, error)) => {
            return Err(StartupFailure::invalid_env(
                name,
                format!("invalid {name}: {error}"),
            ));
        }
    };
    let solarxr_ws_compat_port =
        solarxr_ws_port.map(|_| dangofbt_protocol::SLIMEVR_COMPAT_SOLARXR_WS_PORT);

    let has_explicit_config_dir = explicit_config_dir_override().is_some();
    let config_dir = config_dir();
    if !has_explicit_config_dir {
        let legacy_sources = legacy_config_sources(&config_dir);
        let _ = dangofbt_host::config_migration::migrate_legacy_config_dir(
            &config_dir,
            &legacy_sources,
        );
    }

    let disable_ipc = env_flag_present("DANGOFBT_DISABLE_IPC", "SLIMEVR_DISABLE_IPC");
    let options = HostOptions {
        bindings_provider_auto_start: crate::steamvr_autolaunch::is_supported()
            && saved_bindings_provider_auto_start(&config_dir),
        config_dir,
        udp_tracker_port,
        auto_allow_unknown_udp: !env_flag_present(
            "DANGOFBT_STRICT_UDP_PAIRING",
            "SLIMEVR_STRICT_UDP_PAIRING",
        ),
        solarxr_ws_port,
        solarxr_ws_compat_port,
        enable_desktop_ipc: DESKTOP && !disable_ipc,
        enable_oscquery: env_flag_present("DANGOFBT_ENABLE_OSCQUERY", "SLIMEVR_ENABLE_OSCQUERY"),
        enable_hid: DESKTOP && !env_flag_present("DANGOFBT_DISABLE_HID", "SLIMEVR_DISABLE_HID"),
        bind_loopback_only: simulated_hid
            || env_flag_present("DANGOFBT_BIND_LOOPBACK", "SLIMEVR_BIND_LOOPBACK"),
    };
    RunningServer::start(options).map_err(StartupFailure::from_host_error)
}

fn saved_bindings_provider_auto_start(config_dir: &std::path::Path) -> bool {
    dangofbt_state::ConfigStore::new(config_dir)
        .load_ui_preferences()
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|value| value.get("bindingsProviderAutoStart")?.as_bool())
        .unwrap_or(true)
}

pub(crate) fn config_dir() -> PathBuf {
    if let Some(dir) = explicit_config_dir_override() {
        return dir;
    }
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = crate::android_platform::files_dir() {
            return dir.join("dangofbt");
        }
    }
    let nonempty_path = |name| {
        env::var_os(name)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
    };
    #[cfg(target_os = "ios")]
    if let Some(home) = nonempty_path("HOME") {
        let base = home.join("Library/Application Support/dev.dangovr.dangofbt");
        // Keep synthetic identities out of the normal device catalog.
        #[cfg(target_abi = "sim")]
        if crate::ios_hid::fixture_enabled() {
            return base.join("sim-hid");
        }
        return base;
    }
    let base = if cfg!(windows) {
        nonempty_path("APPDATA")
    } else if cfg!(unix) {
        nonempty_path("XDG_CONFIG_HOME")
            .or_else(|| nonempty_path("HOME").map(|home| home.join(".config")))
    } else {
        None
    };
    #[cfg(target_os = "macos")]
    if let (Some(home), Some(xdg)) = (nonempty_path("HOME"), &base) {
        return macos_config_dir(&home, xdg, std::path::Path::is_dir);
    }
    base.unwrap_or_else(env::temp_dir).join("dangofbt")
}

#[cfg(any(target_os = "macos", test))]
const MACOS_BUNDLE_ID: &str = "dev.dangovr.dangofbt";

#[cfg(any(target_os = "macos", test))]
fn macos_config_dir(
    home: &std::path::Path,
    xdg_base: &std::path::Path,
    is_dir: impl Fn(&std::path::Path) -> bool,
) -> PathBuf {
    // Keep profiles written by DangoFBT before the Application Support switch.
    let existing = xdg_base.join("dangofbt");
    if is_dir(&existing) {
        return existing;
    }
    home.join("Library/Application Support")
        .join(MACOS_BUNDLE_ID)
}

#[cfg(test)]
mod tests {
    use super::{MACOS_BUNDLE_ID, macos_config_dir, saved_bindings_provider_auto_start};
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn saved_bindings_provider_auto_start_reads_ui_preferences_with_true_default() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-runtime-singleton-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        assert!(saved_bindings_provider_auto_start(&dir));

        let prefs = dir.join("ui_preferences.json");
        fs::write(&prefs, r#"{"bindingsProviderAutoStart":false}"#).unwrap();
        assert!(!saved_bindings_provider_auto_start(&dir));

        fs::write(&prefs, r#"{"bindingsProviderAutoStart":true}"#).unwrap();
        assert!(saved_bindings_provider_auto_start(&dir));

        fs::write(&prefs, "not json").unwrap();
        assert!(saved_bindings_provider_auto_start(&dir));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn macos_config_defaults_to_application_support() {
        let home = Path::new("/Users/example");
        assert_eq!(
            macos_config_dir(home, &home.join(".config"), |_| false),
            home.join("Library/Application Support/dev.dangovr.dangofbt")
        );
    }

    #[test]
    fn macos_keeps_existing_dangofbt_profiles() {
        let home = Path::new("/Users/example");
        for base in [home.join(".config"), Path::new("/xdg").to_owned()] {
            let existing = base.join("dangofbt");
            assert_eq!(
                macos_config_dir(home, &base, |dir| dir == existing),
                existing
            );
        }
    }

    #[test]
    fn macos_bundle_id_matches_nsh_manifest() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../nsh.json")).unwrap();
        assert_eq!(manifest["id"], MACOS_BUNDLE_ID);
    }
}
