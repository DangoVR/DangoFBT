//! Process-wide host shared by Native Shell sessions and the native viewport.

use std::env;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use slimevr_host::{EngineHandle, HostOptions, RunningServer, StartupError};

const DEFAULT_UDP_PORT: u16 = 6969;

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
    fn invalid_env(message: String) -> Self {
        Self {
            stage: "config-load".to_owned(),
            endpoint: "SLIMEVR_UDP_PORT".to_owned(),
            addr_in_use: false,
            message,
        }
    }

    fn shutting_down() -> Self {
        Self {
            stage: "shutting-down".to_owned(),
            endpoint: String::new(),
            addr_in_use: false,
            message: format!("{} server is shutting down", env!("SLIMEVR_APP_NAME")),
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
                    env!("SLIMEVR_APP_NAME")
                ),
            }
        } else {
            Self {
                stage: "unknown".to_owned(),
                endpoint: String::new(),
                addr_in_use: false,
                message: format!(
                    "could not start the {} server: {error}",
                    env!("SLIMEVR_APP_NAME")
                ),
            }
        }
    }
}

enum ServerState {
    Running(RunningServer),
    Failed(StartupFailure),
    ShuttingDown,
}

static SERVER: Mutex<Option<ServerState>> = Mutex::new(None);

/// Starts the in-process server on demand and returns a handle to its engine.
///
/// # Errors
/// Returns the structured startup failure if configuration or a transport could not be opened.
pub fn shared_engine_handle() -> Result<EngineHandle, StartupFailure> {
    let mut guard = SERVER.lock().expect("runtime server lock poisoned");
    if guard.is_none() {
        *guard = Some(match start() {
            Ok(server) => ServerState::Running(server),
            Err(err) => ServerState::Failed(err),
        });
    }
    match guard.as_ref().expect("server state initialized") {
        ServerState::Running(server) => Ok(server.handle()),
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
        *guard = Some(match start() {
            Ok(server) => ServerState::Running(server),
            Err(err) => ServerState::Failed(err),
        });
    }
    match guard.as_ref().expect("server state initialized") {
        ServerState::Running(server) => Ok(server.handle()),
        ServerState::Failed(error) => Err(error.clone()),
        ServerState::ShuttingDown => Err(StartupFailure::shutting_down()),
    }
}

/// Returns the engine handle only if another caller has already started the host.
pub fn try_shared_engine_handle() -> Option<EngineHandle> {
    let guard = SERVER.lock().ok()?;
    match guard.as_ref()? {
        ServerState::Running(server) => Some(server.handle()),
        ServerState::Failed(_) | ServerState::ShuttingDown => None,
    }
}

/// Takes the shared running server out of process state and awaits a clean shutdown.
///
/// # Errors
/// Returns any worker or configuration flush error surfaced by `RunningServer::shutdown`.
pub fn shutdown_runtime() -> Result<(), String> {
    let server = {
        let mut guard = SERVER.lock().expect("runtime server lock poisoned");
        match guard.take() {
            Some(ServerState::Running(server)) => {
                *guard = Some(ServerState::ShuttingDown);
                Some(server)
            }
            other => {
                *guard = other;
                None
            }
        }
    };
    if let Some(server) = server {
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

fn start() -> Result<RunningServer, StartupFailure> {
    let udp_tracker_port = match env::var("SLIMEVR_UDP_PORT") {
        Ok(port) => port.parse::<u16>().map_err(|error| {
            StartupFailure::invalid_env(format!("invalid SLIMEVR_UDP_PORT: {error}"))
        })?,
        Err(env::VarError::NotPresent) => DEFAULT_UDP_PORT,
        Err(error) => {
            return Err(StartupFailure::invalid_env(format!(
                "invalid SLIMEVR_UDP_PORT: {error}"
            )));
        }
    };
    let config_dir = config_dir();
    let options = HostOptions {
        bindings_provider_auto_start: saved_bindings_provider_auto_start(&config_dir),
        config_dir,
        udp_tracker_port,
        auto_allow_unknown_udp: env::var_os("SLIMEVR_STRICT_UDP_PAIRING").is_none(),
        solarxr_ws_port: None,
        enable_desktop_ipc: env::var_os("SLIMEVR_DISABLE_IPC").is_none(),
        enable_oscquery: env::var_os("SLIMEVR_ENABLE_OSCQUERY").is_some(),
        enable_hid: env::var_os("SLIMEVR_DISABLE_HID").is_none(),
        bind_loopback_only: env::var_os("SLIMEVR_BIND_LOOPBACK").is_some(),
    };
    RunningServer::start(options).map_err(StartupFailure::from_host_error)
}

fn saved_bindings_provider_auto_start(config_dir: &std::path::Path) -> bool {
    slimevr_state::ConfigStore::new(config_dir)
        .load_ui_preferences()
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|value| value.get("bindingsProviderAutoStart")?.as_bool())
        .unwrap_or(true)
}

pub(crate) fn config_dir() -> PathBuf {
    if let Some(dir) = env::var_os("SLIMEVR_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    let nonempty_path = |name| {
        env::var_os(name)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        nonempty_path("APPDATA")
    } else if cfg!(unix) {
        nonempty_path("XDG_CONFIG_HOME")
            .or_else(|| nonempty_path("HOME").map(|home| home.join(".config")))
    } else {
        None
    };
    base.unwrap_or_else(env::temp_dir).join("slimevr-rust")
}

#[cfg(test)]
mod tests {
    use super::saved_bindings_provider_auto_start;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn saved_bindings_provider_auto_start_reads_ui_preferences_with_true_default() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-runtime-singleton-{}",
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
}
