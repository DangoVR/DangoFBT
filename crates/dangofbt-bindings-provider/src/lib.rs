//! Standalone SteamVR Input bindings provider for DangoFBT.
//!
//! Connects to OpenVR as a background application with an independent app key,
//! polls the five utility actions at ~30 Hz, and dispatches rising edges over
//! the desktop SolarXR IPC socket (`DangoFBTRpc` / `SlimeVRRpc`).

pub mod ipc;
pub mod openvr;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use dangofbt_protocol::solarxr::{
    self, ResetType, Response, WireVersion, encode_feet_mounting_reset_request,
    encode_reset_request, encode_set_pause_tracking_request, encode_tracking_pause_state_request,
};

/// Independent branded SteamVR application key (never a SlimeVR key or Steam App ID).
pub const APP_KEY: &str = "dev.dangovr.dangofbt.bindings-provider";

/// OpenVR action set path defined in `resources/action_manifest.json`.
pub const ACTION_SET_PATH: &str = "/actions/main";

/// Default polling interval (~30 Hz), matching upstream `bindings-provider`.
pub const POLL_INTERVAL: Duration = Duration::from_millis(33);

const PAUSE_QUERY_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_EVENTS_PER_STEP: usize = 64;

const MANIFEST_VRMANIFEST: &str = include_str!("../resources/manifest.vrmanifest");
const RESOURCES: &[(&str, &[u8])] = &[
    ("bindings.png", include_bytes!("../resources/bindings.png")),
    ("generic.json", include_bytes!("../resources/generic.json")),
    (
        "oculus_touch.json",
        include_bytes!("../resources/oculus_touch.json"),
    ),
    (
        "knuckles.json",
        include_bytes!("../resources/knuckles.json"),
    ),
    (
        "vive_controller.json",
        include_bytes!("../resources/vive_controller.json"),
    ),
    (
        "action_manifest.json",
        include_bytes!("../resources/action_manifest.json"),
    ),
];

/// The five SteamVR utility actions supported by the bindings provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingAction {
    YawReset,
    FullReset,
    MountingCalibration,
    FeetMountingCalibration,
    ToggleTracking,
}

impl BindingAction {
    /// All five actions in deterministic polling order.
    pub const ALL: [Self; 5] = [
        Self::YawReset,
        Self::FullReset,
        Self::MountingCalibration,
        Self::FeetMountingCalibration,
        Self::ToggleTracking,
    ];

    /// OpenVR action path in `action_manifest.json`.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::YawReset => "/actions/main/in/YawReset",
            Self::FullReset => "/actions/main/in/FullReset",
            Self::MountingCalibration => "/actions/main/in/MountingCalibration",
            Self::FeetMountingCalibration => "/actions/main/in/FeetMountingCalibration",
            Self::ToggleTracking => "/actions/main/in/ToggleTracking",
        }
    }
}

/// Digital action sample returned by OpenVR's `GetDigitalActionData`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DigitalActionState {
    pub active: bool,
    pub changed: bool,
    pub state: bool,
}

impl DigitalActionState {
    /// True only on an active rising edge (`bActive && bChanged && bState`).
    #[must_use]
    pub const fn is_rising_edge(self) -> bool {
        self.active && self.changed && self.state
    }
}

/// Subset of OpenVR runtime events relevant to the companion lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VrEvent {
    Quit,
    Other(u32),
}

/// Abstraction over OpenVR input/event calls so the loop can be tested without SteamVR installed.
pub trait OpenVrBackend {
    fn set_action_manifest_path(&mut self, path: &Path) -> Result<(), String>;
    fn resolve_handles(&mut self) -> Result<(), String>;
    fn poll_event(&mut self) -> Option<VrEvent>;
    fn update_action_state(&mut self) -> Result<(), String>;
    fn digital_action_state(&mut self, action: BindingAction)
    -> Result<DigitalActionState, String>;
}

/// Framed SolarXR `MessageBundle` transport (implemented by `ipc::IpcClient` and test doubles).
pub trait RpcTransport {
    fn send_bundle(&mut self, payload: &[u8]) -> Result<(), String>;
    fn recv_bundle(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, String>;
    fn reconnect(&mut self) -> Result<(), String>;
    fn drain_unsolicited(&mut self) -> Result<(), String> {
        Ok(())
    }
}

/// Outcome of a single polling tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Continue,
    Quit,
}

fn steamvr_path(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    if let Some(raw) = path.to_str() {
        if let Some(share) = raw.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{share}"));
        }
        if let Some(drive) = raw.strip_prefix(r"\\?\") {
            return PathBuf::from(drive);
        }
    }
    path
}

/// Writes the application manifest, banner and input profiles side by side in `dir`.
/// Returns the absolute path to `action_manifest.json` for OpenVR.
pub fn materialize_resources(dir: &Path) -> std::io::Result<PathBuf> {
    let dir = steamvr_path(std::path::absolute(dir)?);
    fs::create_dir_all(&dir)?;
    let mut manifest: serde_json::Value = serde_json::from_str(MANIFEST_VRMANIFEST)?;
    let binary_key = if cfg!(windows) {
        "binary_path_windows"
    } else {
        "binary_path_linux"
    };
    let executable = steamvr_path(std::env::current_exe()?);
    manifest["applications"][0][binary_key] = serde_json::to_value(executable)?;
    let manifest = serde_json::to_vec_pretty(&manifest)?;
    let app = ("manifest.vrmanifest", manifest.as_slice());
    for (name, contents) in RESOURCES.iter().copied().chain([app]) {
        let path = dir.join(name);
        if !fs::read(&path).is_ok_and(|existing| existing == contents) {
            fs::write(path, contents)?;
        }
    }
    Ok(dir.join("action_manifest.json"))
}

/// Drives OpenVR polling and dispatches rising-edge actions to the SolarXR RPC transport.
#[derive(Debug)]
pub struct BindingsRunner<B, T> {
    backend: B,
    transport: T,
    next_tx_id: u32,
    connected: bool,
}

impl<B: OpenVrBackend, T: RpcTransport> BindingsRunner<B, T> {
    /// Creates a new runner with an initialized backend and transport.
    #[must_use]
    pub fn new(backend: B, transport: T) -> Self {
        Self {
            backend,
            transport,
            next_tx_id: 1,
            connected: true,
        }
    }

    /// Returns a reference to the underlying backend.
    #[must_use]
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Returns a mutable reference to the underlying backend.
    pub fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    /// Returns a reference to the underlying transport.
    #[must_use]
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Marks the transport as disconnected (useful for tests or external reset).
    pub fn mark_disconnected(&mut self) {
        self.connected = false;
    }

    /// Whether the runner currently considers the IPC transport connected.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    fn alloc_tx_id(&mut self) -> u32 {
        let id = self.next_tx_id;
        self.next_tx_id = self.next_tx_id.wrapping_add(1).max(1);
        id
    }

    /// Executes one ~30 Hz polling iteration.
    pub fn step(&mut self) -> StepOutcome {
        for _ in 0..MAX_EVENTS_PER_STEP {
            let Some(event) = self.backend.poll_event() else {
                break;
            };
            if event == VrEvent::Quit {
                return StepOutcome::Quit;
            }
        }

        if self.connected && self.transport.drain_unsolicited().is_err() {
            self.connected = false;
        }

        if !self.connected && self.transport.reconnect().is_ok() {
            self.connected = true;
            let _ = self.transport.drain_unsolicited();
            log_stdout_info("Reconnected to DangoFBT IPC");
        }

        if self.backend.update_action_state().is_err() {
            return StepOutcome::Continue;
        }

        for action in BindingAction::ALL {
            let Ok(sample) = self.backend.digital_action_state(action) else {
                continue;
            };
            if !sample.is_rising_edge() {
                continue;
            }
            if !self.connected {
                // Never buffer or replay stale presses across disconnects.
                continue;
            }
            if let Err(err) = self.dispatch_action(action) {
                log_stderr_warn(&format!("Failed to dispatch {action:?}: {err}"));
                self.connected = false;
            }
        }

        StepOutcome::Continue
    }

    fn dispatch_action(&mut self, action: BindingAction) -> Result<(), String> {
        match action {
            BindingAction::YawReset => {
                let tx = self.alloc_tx_id();
                let bundle = encode_reset_request(Some(tx), ResetType::Yaw, &[], None);
                self.transport.send_bundle(&bundle)?;
                log_stdout_info("Dispatched YawReset");
                Ok(())
            }
            BindingAction::FullReset => {
                let tx = self.alloc_tx_id();
                let bundle = encode_reset_request(Some(tx), ResetType::Full, &[], None);
                self.transport.send_bundle(&bundle)?;
                log_stdout_info("Dispatched FullReset");
                Ok(())
            }
            BindingAction::MountingCalibration => {
                let tx = self.alloc_tx_id();
                let bundle = encode_reset_request(Some(tx), ResetType::Mounting, &[], None);
                self.transport.send_bundle(&bundle)?;
                log_stdout_info("Dispatched MountingCalibration");
                Ok(())
            }
            BindingAction::FeetMountingCalibration => {
                let tx = self.alloc_tx_id();
                let bundle = encode_feet_mounting_reset_request(Some(tx));
                self.transport.send_bundle(&bundle)?;
                log_stdout_info("Dispatched FeetMountingCalibration");
                Ok(())
            }
            BindingAction::ToggleTracking => self.dispatch_toggle_tracking(),
        }
    }

    fn dispatch_toggle_tracking(&mut self) -> Result<(), String> {
        let query_tx = self.alloc_tx_id();
        let query_bundle = encode_tracking_pause_state_request(Some(query_tx));
        self.transport.send_bundle(&query_bundle)?;

        let deadline = Instant::now() + PAUSE_QUERY_TIMEOUT;
        let current_paused = loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err("timed out waiting for TrackingPauseStateResponse".to_string());
            }
            let Some(bundle) = self.transport.recv_bundle(remaining)? else {
                return Err("closed before TrackingPauseStateResponse".to_string());
            };
            let Ok(responses) = solarxr::decode_responses(&bundle, WireVersion::Rewrite) else {
                continue;
            };
            if let Some(paused) = responses.rpc.iter().find_map(|resp| {
                if resp.reply_to == Some(query_tx)
                    && let Response::TrackingPauseState { paused } = resp.message
                {
                    return Some(paused);
                }
                None
            }) {
                break paused;
            }
        };

        let next_paused = !current_paused;
        let set_tx = self.alloc_tx_id();
        let set_bundle = encode_set_pause_tracking_request(Some(set_tx), next_paused);
        self.transport.send_bundle(&set_bundle)?;
        log_stdout_info(&format!("Dispatched ToggleTracking (paused={next_paused})"));
        Ok(())
    }
}

fn log_stdout_info(msg: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "[INFO] {msg}");
    let _ = out.flush();
}

fn log_stderr_warn(msg: &str) {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "[WARN] {msg}");
    let _ = err.flush();
}
