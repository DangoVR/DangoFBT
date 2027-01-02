//! The desktop publishes a panel on each change and repeats it as a heartbeat.

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[cfg(all(feature = "panel", any(windows, target_os = "linux")))]
mod demonstration;
#[cfg(all(feature = "panel", any(windows, target_os = "linux")))]
mod desktop;
#[cfg(all(feature = "panel", any(windows, target_os = "linux", test)))]
mod feed;
#[cfg(all(feature = "panel", any(windows, target_os = "linux")))]
mod panel;
#[cfg(all(feature = "panel", any(windows, target_os = "linux", test)))]
mod runtime;
#[cfg(all(feature = "panel", windows))]
mod session;
#[cfg(all(feature = "panel", any(windows, target_os = "linux")))]
mod steamvr;

#[cfg(all(feature = "panel", any(windows, target_os = "linux")))]
pub use runtime::{Exit, run};

pub const STEAMVR_QUIT_EXIT_CODE: i32 = 119;

pub const HEARTBEAT: Duration = Duration::from_millis(300);
pub const EXPIRES: Duration = Duration::from_millis(1500);

/// Localized by the host using the same Fluent catalog as the calibration page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prompt {
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    Height(HeightPose),
    Stand,
    Step,
    Bend,
    ReachLeft,
    ReachRight,
    Heels,
    Arms,
    Lean,
    MeasureLegFloor,
    MeasureLegKnee,
    MeasureLegHip,
    MeasureArms,
    MeasureArmsForward,
    MeasureArmsBent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeightPose {
    TouchFloor,
    PointDown,
    StandTall,
    LookForward,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Surface {
    Idle,
    #[default]
    Floating,
    Centered,
    Notification,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub distance_cm: u16,
    pub height_cm: i16,
    pub width_percent: u16,
    pub opacity_percent: u8,
    pub pinned: bool,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            distance_cm: 150,
            height_cm: 0,
            width_percent: 100,
            opacity_percent: 100,
            pinned: false,
        }
    }
}

impl Placement {
    pub fn bounded(self) -> Self {
        Self {
            distance_cm: self.distance_cm.clamp(80, 250),
            height_cm: self.height_cm.clamp(-30, 30),
            width_percent: self.width_percent.clamp(70, 130),
            opacity_percent: self.opacity_percent.clamp(40, 100),
            pinned: self.pinned,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button<A = String> {
    pub action: A,
    pub label: String,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProbeStatus {
    #[default]
    Neutral,
    Ok,
    Warn,
    Error,
}

impl ProbeStatus {
    fn is_neutral(&self) -> bool {
        *self == Self::Neutral
    }
}

/// Floor-parallel world-space reference ring (millimeters in standing room space).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldRing {
    pub center: [i32; 3],
    pub radius_mm: i32,
    #[serde(default)]
    pub status: ProbeStatus,
}

/// Room positions in millimeters. Hand 0 is left, 1 is right.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyFrame {
    pub sample: u64,
    pub hand: usize,
    pub segments: Vec<[[i32; 3]; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub game: Vec<[[i32; 3]; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bindings: Vec<[i32; 3]>,
    pub estimated: Vec<[i32; 3]>,
    pub measured: Vec<[i32; 3]>,
    pub target: Option<[i32; 3]>,
    pub probe: Option<[i32; 3]>,
    #[serde(default, skip_serializing_if = "ProbeStatus::is_neutral")]
    pub probe_status: ProbeStatus,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_probes: Vec<[i32; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rings: Vec<WorldRing>,
    pub mark: Option<[i32; 3]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub tape_mode: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tape: Option<[[i32; 3]; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tape_mm: Option<i32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub allow_with_panel: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub any_hand_trigger: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "A: Deserialize<'de>"))]
pub struct Panel<A = String> {
    pub prompt: Prompt,
    pub motion: Option<Motion>,
    pub buttons: Vec<Button<A>>,
    #[serde(default)]
    pub tools: Vec<Button<A>>,
    #[serde(default)]
    pub placement: Placement,
    #[serde(default)]
    pub input_hint: String,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub surface: Surface,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<BodyFrame>,
    pub replay: Option<A>,
    pub cancel_on_blur: Option<A>,
}

impl<A> Default for Panel<A> {
    fn default() -> Self {
        Self {
            prompt: Prompt::default(),
            motion: None,
            buttons: Vec::new(),
            tools: Vec::new(),
            placement: Placement::default(),
            input_hint: String::new(),
            locale: String::new(),
            surface: Surface::default(),
            body: None,
            replay: None,
            cancel_on_blur: None,
        }
    }
}

impl<A> Panel<A> {
    pub fn controls(&self) -> impl Iterator<Item = &Button<A>> {
        self.buttons.iter().chain(&self.tools)
    }

    pub fn offers(&self, action: A) -> bool
    where
        A: PartialEq,
    {
        self.controls().any(|button| button.action == action)
    }
}

/// Only the host can execute a command, and only for the panel the user saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Click<A = String> {
    pub attempt: u64,
    pub revision: u64,
    pub action: A,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ClientEvent<A = String> {
    Click(Click<A>),
    Dashboard { dashboard_open: bool },
    BodyMark { body_mark: u64 },
    BodyTape { body_tape: u64, held: bool },
}

/// A heartbeat repeats the current revision without requesting a redraw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Update<A = String> {
    pub attempt: u64,
    pub revision: u64,
    pub panel: Panel<A>,
}
