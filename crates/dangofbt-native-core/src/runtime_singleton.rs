//! Process-wide host shared by Native Shell sessions, the native viewport, and SteamVR helpers.

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use dangofbt_host::{EngineHandle, HostOptions, RunningServer, StartupError};
#[cfg(any(target_os = "ios", target_os = "macos", test))]
use dangofbt_host_core::brand::APP_ID;
use dangofbt_host_core::brand::APP_NAME;
use serde::Serialize;

use crate::hooks::{self, MobilePlatformGuard, OverlayController};
use crate::ui_prefs::OverlayPreferences;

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

    fn from_host_error(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        if let Some(startup) = error.downcast_ref::<StartupError>() {
            Self {
                stage: startup.stage.as_str().to_owned(),
                endpoint: startup.endpoint.clone(),
                addr_in_use: startup.is_addr_in_use(),
                message: format!("could not start the {APP_NAME} server: {startup}"),
            }
        } else {
            Self {
                stage: "unknown".to_owned(),
                endpoint: String::new(),
                addr_in_use: false,
                message: format!("could not start the {APP_NAME} server: {error}"),
            }
        }
    }
}

enum ServerState {
    Running {
        overlay: Option<Box<dyn OverlayController>>,
        mobile: Option<Box<dyn MobilePlatformGuard>>,
        server: RunningServer,
    },
    Failed(StartupFailure),
    ShuttingDown,
}

type RuntimeChangeListener = Arc<dyn Fn() + Send + Sync>;

struct RuntimeChangeListeners {
    next_id: u64,
    entries: BTreeMap<u64, RuntimeChangeListener>,
}

static SERVER: Mutex<Option<ServerState>> = Mutex::new(None);
static SHUTDOWN_DONE: Condvar = Condvar::new();
static RUNTIME_GENERATION: AtomicU64 = AtomicU64::new(0);
static RUNTIME_CHANGE_LISTENERS: Mutex<RuntimeChangeListeners> =
    Mutex::new(RuntimeChangeListeners {
        next_id: 0,
        entries: BTreeMap::new(),
    });

/// Registers a callback invoked whenever the shared runtime enters `Running` or `ShuttingDown`.
///
/// Listeners run outside the runtime mutex so they may inspect
/// [`running_engine_with_generation`] or unregister themselves without deadlocking.
#[must_use]
pub fn register_runtime_change_listener(cb: Arc<dyn Fn() + Send + Sync>) -> u64 {
    let mut guard = RUNTIME_CHANGE_LISTENERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.next_id = guard.next_id.wrapping_add(1);
    if guard.next_id == 0 {
        guard.next_id = 1;
    }
    let id = guard.next_id;
    guard.entries.insert(id, cb);
    id
}

/// Unregisters a previously registered runtime-change listener.
pub fn unregister_runtime_change_listener(id: u64) {
    let removed = RUNTIME_CHANGE_LISTENERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .entries
        .remove(&id);
    drop(removed);
}

fn notify_runtime_change_listeners() {
    let listeners: Vec<RuntimeChangeListener> = RUNTIME_CHANGE_LISTENERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .entries
        .values()
        .cloned()
        .collect();
    for listener in listeners {
        listener();
    }
}

/// Forwards updated overlay feature toggles and locale to the active overlay supervisor, if any.
pub fn update_overlay_preferences(preferences: OverlayPreferences) {
    let guard = SERVER.lock().expect("runtime server lock poisoned");
    if let Some(ServerState::Running {
        overlay: Some(overlay),
        ..
    }) = guard.as_ref()
    {
        overlay.update_preferences(preferences);
    }
}

/// Controls a SteamVR skeleton check and returns the current height-comparison snapshot.
#[must_use]
pub fn body_check(action: &str, options: serde_json::Value) -> serde_json::Value {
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
    serde_json::json!({"state": "unavailable"})
}

/// Controls SteamVR guidance panel and 3D room-space markers for quick leg / arm measurement.
#[must_use]
pub fn measurement_assistant(action: &str, options: serde_json::Value) -> serde_json::Value {
    if let Some(ServerState::Running {
        server,
        overlay: Some(overlay),
        ..
    }) = SERVER
        .lock()
        .expect("runtime server lock poisoned")
        .as_ref()
    {
        return overlay.measurement_assistant(&server.handle(), action, options);
    }
    serde_json::json!({"state": "unavailable"})
}

fn start_state() -> ServerState {
    match start() {
        Ok(server) => {
            let disable_hid = env_flag_present("DANGOFBT_DISABLE_HID", "SLIMEVR_DISABLE_HID");
            let mobile =
                hooks::mobile_hooks().and_then(|h| h.on_server_started(&server, disable_hid));
            let overlay = server
                .ipc_path()
                .and_then(|_| hooks::overlay_hooks().and_then(|h| h.start_supervisor(&server)));
            ServerState::Running {
                overlay,
                mobile,
                server,
            }
        }
        Err(err) => ServerState::Failed(err),
    }
}

fn wait_for_shutdown<'a>(
    mut guard: MutexGuard<'a, Option<ServerState>>,
) -> MutexGuard<'a, Option<ServerState>> {
    while matches!(guard.as_ref(), Some(ServerState::ShuttingDown)) {
        guard = SHUTDOWN_DONE
            .wait(guard)
            .expect("runtime server lock poisoned");
    }
    guard
}

fn acquire_engine_handle(
    retry_failed: bool,
    starter: impl FnOnce() -> ServerState,
) -> Result<EngineHandle, StartupFailure> {
    let (result, became_running) = {
        let mut guard = wait_for_shutdown(SERVER.lock().expect("runtime server lock poisoned"));
        let should_start = guard.is_none()
            || (retry_failed && matches!(guard.as_ref(), Some(ServerState::Failed(_))));
        let mut became_running = false;
        if should_start {
            let next_state = starter();
            if matches!(next_state, ServerState::Running { .. }) {
                RUNTIME_GENERATION.fetch_add(1, Ordering::AcqRel);
                became_running = true;
            }
            *guard = Some(next_state);
        }
        let result = match guard.as_ref().expect("server state initialized") {
            ServerState::Running { server, .. } => Ok(server.handle()),
            ServerState::Failed(error) => Err(error.clone()),
            ServerState::ShuttingDown => unreachable!("wait_for_shutdown cleared ShuttingDown"),
        };
        (result, became_running)
    };
    if became_running {
        notify_runtime_change_listeners();
    }
    result
}

/// Starts the in-process server on demand and returns a handle to its engine.
///
/// If a prior shutdown is still in progress, waits for it to finish before starting a fresh
/// server so rapid teardown/relaunch cycles never fail spuriously.
///
/// # Errors
/// Returns the structured startup failure if configuration or a transport could not be opened.
pub fn shared_engine_handle() -> Result<EngineHandle, StartupFailure> {
    acquire_engine_handle(false, start_state)
}

/// Retries starting the in-process server when it previously failed.
///
/// If a prior shutdown is still in progress, waits for it to finish before starting a fresh
/// server.
///
/// # Errors
/// Returns the structured startup failure if the retry also fails.
pub fn retry_shared_engine_handle() -> Result<EngineHandle, StartupFailure> {
    acquire_engine_handle(true, start_state)
}

/// Returns the engine handle only if another caller has already started the host.
#[must_use]
pub fn try_shared_engine_handle() -> Option<EngineHandle> {
    running_engine_with_generation().map(|(_, handle)| handle)
}

/// Read-only alias for [`try_shared_engine_handle`] used by sibling `nshm` modules.
#[must_use]
pub fn running_engine_handle() -> Option<EngineHandle> {
    try_shared_engine_handle()
}

/// Returns the monotonic runtime generation and engine handle if the host is currently running.
#[must_use]
pub fn running_engine_with_generation() -> Option<(u64, EngineHandle)> {
    let guard = SERVER.lock().ok()?;
    match guard.as_ref()? {
        ServerState::Running { server, .. } => {
            Some((RUNTIME_GENERATION.load(Ordering::Acquire), server.handle()))
        }
        ServerState::Failed(_) | ServerState::ShuttingDown => None,
    }
}

/// Returns the running host's configuration directory, or falls back to [`config_dir`].
#[must_use]
pub fn active_config_dir() -> PathBuf {
    running_engine_handle()
        .map(|handle| handle.config_dir().to_path_buf())
        .unwrap_or_else(config_dir)
}

/// Returns the directory containing the currently running executable, when resolvable.
#[must_use]
pub fn discover_app_directory() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
}

/// Searches beside the running executable for the bundled interactive maintenance tools script.
#[must_use]
pub fn discover_maintenance_tools_launcher() -> Option<PathBuf> {
    let dir = discover_app_directory()?;
    let primary = format!("{APP_NAME}-Tools.cmd");
    for name in [
        primary.as_str(),
        "DangoFBT-Tools.cmd",
        "SlimeVR-Rust-Tools.cmd",
    ] {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// Takes the shared running server out of process state and awaits a clean shutdown.
///
/// Drops the SteamVR overlay supervisor and stops any mobile platform guard before calling
/// `RunningServer::shutdown()`. If another thread is already shutting the server down, waits
/// until that shutdown completes before returning.
///
/// # Errors
/// Returns any worker or configuration flush error surfaced by `RunningServer::shutdown`.
pub fn shutdown_runtime() -> Result<(), String> {
    let taken = {
        let mut guard = wait_for_shutdown(SERVER.lock().expect("runtime server lock poisoned"));
        match guard.take() {
            Some(running @ ServerState::Running { .. }) => {
                RUNTIME_GENERATION.fetch_add(1, Ordering::AcqRel);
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
        overlay,
        mobile,
        server,
    }) = taken
    {
        struct ShutdownResetGuard;
        impl Drop for ShutdownResetGuard {
            fn drop(&mut self) {
                let mut guard = SERVER.lock().expect("runtime server lock poisoned");
                if matches!(guard.as_ref(), Some(ServerState::ShuttingDown)) {
                    *guard = None;
                }
                SHUTDOWN_DONE.notify_all();
            }
        }
        let _reset_guard = ShutdownResetGuard;
        notify_runtime_change_listeners();
        drop(overlay);
        if let Some(mobile) = mobile {
            mobile.shutdown();
        }
        server.shutdown().map_err(|error| error.to_string())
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

/// Returns `true` if either the primary `DANGOFBT_*` or legacy `SLIMEVR_*` environment variable is set.
#[must_use]
pub fn env_flag_present(primary: &str, fallback: &str) -> bool {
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
    let simulated_hid = hooks::simulated_hid_enabled();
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
        bindings_provider_auto_start: hooks::is_steamvr_autolaunch_supported()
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

fn saved_bindings_provider_auto_start(config_dir: &Path) -> bool {
    dangofbt_state::ConfigStore::new(config_dir)
        .load_ui_preferences()
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|value| value.get("bindingsProviderAutoStart")?.as_bool())
        .unwrap_or(true)
}

/// Resolves the active DangoFBT configuration directory for the current platform and launch overrides.
#[must_use]
pub fn config_dir() -> PathBuf {
    if let Some(dir) = explicit_config_dir_override() {
        return dir;
    }
    if let Some(dir) = hooks::mobile_config_dir_override() {
        return dir;
    }
    let nonempty_path = |name| {
        env::var_os(name)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
    };
    #[cfg(target_os = "ios")]
    if let Some(home) = nonempty_path("HOME") {
        let base = home.join("Library/Application Support").join(APP_ID);
        // Keep synthetic identities out of the normal device catalog.
        if hooks::simulated_hid_enabled() {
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
        return macos_config_dir(&home, xdg, Path::is_dir);
    }
    base.unwrap_or_else(env::temp_dir).join("dangofbt")
}

#[cfg(any(target_os = "macos", test))]
fn macos_config_dir(home: &Path, xdg_base: &Path, is_dir: impl Fn(&Path) -> bool) -> PathBuf {
    // Keep profiles written by DangoFBT before the Application Support switch.
    let existing = xdg_base.join("dangofbt");
    if is_dir(&existing) {
        return existing;
    }
    home.join("Library/Application Support").join(APP_ID)
}

#[cfg(test)]
mod tests {
    use super::{APP_ID, macos_config_dir, saved_bindings_provider_auto_start};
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
        assert_eq!(manifest["id"], APP_ID);
    }

    static TEST_SERVER_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct ClearServerOnDrop;
    impl Drop for ClearServerOnDrop {
        fn drop(&mut self) {
            let mut guard = super::SERVER.lock().unwrap();
            *guard = None;
            super::SHUTDOWN_DONE.notify_all();
        }
    }

    #[test]
    fn shutdown_runtime_waits_for_in_flight_shutdown_to_clear() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;
        use std::time::Duration;

        let _serial = TEST_SERVER_LOCK.lock().unwrap();
        let _cleanup = ClearServerOnDrop;
        {
            let mut guard = super::SERVER.lock().unwrap();
            assert!(guard.is_none());
            *guard = Some(super::ServerState::ShuttingDown);
        }

        let finished = Arc::new(AtomicBool::new(false));
        let waiter_done = Arc::clone(&finished);
        let waiter = thread::spawn(move || {
            super::shutdown_runtime().unwrap();
            waiter_done.store(true, Ordering::SeqCst);
        });

        thread::sleep(Duration::from_millis(30));
        assert!(
            !finished.load(Ordering::SeqCst),
            "shutdown_runtime must wait while ServerState::ShuttingDown is active"
        );

        {
            let mut guard = super::SERVER.lock().unwrap();
            *guard = None;
            super::SHUTDOWN_DONE.notify_all();
        }

        waiter.join().unwrap();
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn acquire_engine_handle_waits_for_in_flight_shutdown_before_starting() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;
        use std::time::Duration;

        let _serial = TEST_SERVER_LOCK.lock().unwrap();
        let _cleanup = ClearServerOnDrop;

        for retry_failed in [false, true] {
            {
                let mut guard = super::SERVER.lock().unwrap();
                *guard = Some(super::ServerState::ShuttingDown);
            }

            let finished = Arc::new(AtomicBool::new(false));
            let starter_called = Arc::new(AtomicBool::new(false));
            let waiter_done = Arc::clone(&finished);
            let waiter_started = Arc::clone(&starter_called);
            let waiter = thread::spawn(move || {
                let outcome = super::acquire_engine_handle(retry_failed, || {
                    waiter_started.store(true, Ordering::SeqCst);
                    super::ServerState::Failed(super::StartupFailure::invalid_env(
                        "TEST",
                        "started after shutdown".to_owned(),
                    ))
                });
                waiter_done.store(true, Ordering::SeqCst);
                outcome
            });

            thread::sleep(Duration::from_millis(30));
            assert!(
                !finished.load(Ordering::SeqCst),
                "acquire_engine_handle(retry_failed={retry_failed}) must wait while ShuttingDown"
            );
            assert!(
                !starter_called.load(Ordering::SeqCst),
                "starter must not run before in-flight shutdown finishes"
            );

            {
                let mut guard = super::SERVER.lock().unwrap();
                *guard = None;
                super::SHUTDOWN_DONE.notify_all();
            }

            let err = waiter.join().unwrap().unwrap_err();
            assert!(finished.load(Ordering::SeqCst));
            assert!(starter_called.load(Ordering::SeqCst));
            assert_eq!(err.endpoint, "TEST");
            assert_eq!(err.message, "started after shutdown");

            *super::SERVER.lock().unwrap() = None;
        }
    }

    #[test]
    fn runtime_generation_and_change_listeners_notify_outside_server_lock() {
        use std::sync::atomic::Ordering;
        use std::sync::{Arc, Mutex};

        let _serial = TEST_SERVER_LOCK.lock().unwrap();
        let _cleanup = ClearServerOnDrop;
        let _ = super::shutdown_runtime();

        let dir = std::env::temp_dir().join(format!(
            "dangofbt-runtime-gen-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let start_loopback = |config_dir: &Path| {
            let server = dangofbt_host::RunningServer::start(dangofbt_host::HostOptions {
                config_dir: config_dir.to_path_buf(),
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
            super::ServerState::Running {
                overlay: None,
                mobile: None,
                server,
            }
        };

        let observed = Arc::new(Mutex::new(Vec::<Option<u64>>::new()));
        let observed_cb = Arc::clone(&observed);
        let listener_id = super::register_runtime_change_listener(Arc::new(move || {
            // Querying running_engine_with_generation() inside the listener verifies the
            // runtime mutex is not held during notification.
            let snapshot =
                super::running_engine_with_generation().map(|(generation, _)| generation);
            observed_cb.lock().unwrap().push(snapshot);
        }));

        let initial_gen = super::RUNTIME_GENERATION.load(Ordering::Acquire);
        assert!(super::running_engine_with_generation().is_none());

        assert!(
            super::acquire_engine_handle(false, || {
                super::ServerState::Failed(super::StartupFailure::invalid_env(
                    "TEST",
                    "failed first".to_owned(),
                ))
            })
            .is_err()
        );
        assert!(observed.lock().unwrap().is_empty());
        assert!(super::running_engine_with_generation().is_none());

        assert!(super::acquire_engine_handle(true, || start_loopback(&dir)).is_ok());
        let (gen1, _) = super::running_engine_with_generation().unwrap();
        assert!(gen1 > initial_gen);
        assert_eq!(*observed.lock().unwrap(), vec![Some(gen1)]);

        super::shutdown_runtime().unwrap();
        let after_shutdown_gen = super::RUNTIME_GENERATION.load(Ordering::Acquire);
        assert!(after_shutdown_gen > gen1);
        assert!(super::running_engine_with_generation().is_none());
        assert_eq!(*observed.lock().unwrap(), vec![Some(gen1), None]);

        assert!(super::acquire_engine_handle(false, || start_loopback(&dir)).is_ok());
        let (gen2, _) = super::running_engine_with_generation().unwrap();
        assert!(gen2 > after_shutdown_gen);
        assert_eq!(
            *observed.lock().unwrap(),
            vec![Some(gen1), None, Some(gen2)]
        );

        super::unregister_runtime_change_listener(listener_id);
        super::shutdown_runtime().unwrap();
        assert_eq!(observed.lock().unwrap().len(), 3);

        let _ = fs::remove_dir_all(&dir);
    }
}
