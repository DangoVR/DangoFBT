//! SteamVR Input actions for DangoFBT.

pub mod openvr;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Independent branded SteamVR application key (never a SlimeVR key or Steam App ID).
pub const APP_KEY: &str = "dev.dangovr.dangofbt.bindings-provider";

/// OpenVR action set path defined in `resources/action_manifest.json`.
pub const ACTION_SET_PATH: &str = "/actions/main";

/// Default polling interval (~30 Hz), matching upstream `bindings-provider`.
pub const POLL_INTERVAL: Duration = Duration::from_millis(33);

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

/// OpenVR events that affect the input session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VrEvent {
    Quit,
    Other(u32),
}

/// Abstraction over OpenVR input/event calls so the loop can be tested without SteamVR installed.
pub trait OpenVrBackend {
    fn poll_event(&mut self) -> Option<VrEvent>;
    fn update_action_state(&mut self) -> Result<(), String>;
    fn digital_action_state(&mut self, action: BindingAction)
    -> Result<DigitalActionState, String>;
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
    // SteamVR requires a binary path even for a temporary manifest identifying a running process.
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

/// Polls one frame and dispatches active button presses in action order.
pub fn poll_actions(
    backend: &mut impl OpenVrBackend,
    mut dispatch: impl FnMut(BindingAction),
) -> Result<StepOutcome, String> {
    for _ in 0..MAX_EVENTS_PER_STEP {
        match backend.poll_event() {
            Some(VrEvent::Quit) => return Ok(StepOutcome::Quit),
            Some(VrEvent::Other(_)) => {}
            None => break,
        }
    }

    backend.update_action_state()?;
    for action in BindingAction::ALL {
        if backend.digital_action_state(action)?.is_rising_edge() {
            dispatch(action);
        }
    }
    Ok(StepOutcome::Continue)
}
