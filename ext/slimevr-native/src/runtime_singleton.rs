//! Process-wide host shared by Native Shell sessions and the native viewport.

use std::env;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use slimevr_host::{EngineHandle, HostOptions, RunningServer};

const DEFAULT_UDP_PORT: u16 = 6969;

enum ServerState {
    Running(RunningServer),
    Failed(String),
    ShuttingDown,
}

static SERVER: Mutex<Option<ServerState>> = Mutex::new(None);

/// Starts the in-process server on demand and returns a handle to its engine.
///
/// # Errors
/// Returns the startup error if configuration or a transport could not be opened.
pub fn shared_engine_handle() -> Result<EngineHandle, String> {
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
        ServerState::ShuttingDown => Err("SlimeVR server is shutting down".to_owned()),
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

fn start() -> Result<RunningServer, String> {
    let udp_tracker_port = match env::var("SLIMEVR_UDP_PORT") {
        Ok(port) => port
            .parse::<u16>()
            .map_err(|error| format!("invalid SLIMEVR_UDP_PORT: {error}"))?,
        Err(env::VarError::NotPresent) => DEFAULT_UDP_PORT,
        Err(error) => return Err(format!("invalid SLIMEVR_UDP_PORT: {error}")),
    };
    let options = HostOptions {
        config_dir: config_dir(),
        udp_tracker_port,
        auto_allow_unknown_udp: env::var_os("SLIMEVR_STRICT_UDP_PAIRING").is_none(),
        solarxr_ws_port: None,
        enable_desktop_ipc: env::var_os("SLIMEVR_DISABLE_IPC").is_none(),
        enable_oscquery: env::var_os("SLIMEVR_ENABLE_OSCQUERY").is_some(),
        enable_hid: env::var_os("SLIMEVR_DISABLE_HID").is_none(),
        bind_loopback_only: env::var_os("SLIMEVR_BIND_LOOPBACK").is_some(),
    };
    let result = if udp_tracker_port == DEFAULT_UDP_PORT {
        match RunningServer::start(options.clone()) {
            Err(error)
                if error
                    .downcast_ref::<io::Error>()
                    .is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse) =>
            {
                RunningServer::start(HostOptions {
                    udp_tracker_port: 0,
                    ..options
                })
            }
            result => result,
        }
    } else {
        RunningServer::start(options)
    };
    result.map_err(|error| format!("could not start the SlimeVR server: {error}"))
}

pub(crate) fn config_dir() -> PathBuf {
    if let Some(dir) = env::var_os("SLIMEVR_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    let nonempty_path = |name| env::var_os(name).filter(|dir| !dir.is_empty()).map(PathBuf::from);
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
