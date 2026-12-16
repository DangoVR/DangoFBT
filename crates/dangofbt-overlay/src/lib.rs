//! The desktop writes one JSON line per cue or heartbeat. Each pipe carries one attempt.

use std::time::Duration;

use serde::{Deserialize, Serialize};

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeightPose {
    TouchFloor,
    PointDown,
    StandTall,
    LookForward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Retry,
    FullReset,
    Exit,
    Cancel,
    Replay,
    RepeatMotion,
    RetryUnapplied,
    Details,
    ArmSwap,
    DisarmSwap,
    UndoSwap,
    AutoBoneApply,
    AutoBoneDiscard,
    Previous,
    Next,
    Back,
    Settings,
    Decrease,
    Increase,
    Defaults,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub distance_cm: u16,
    pub height_cm: i16,
    pub width_percent: u16,
    pub opacity_percent: u8,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            distance_cm: 150,
            height_cm: 0,
            width_percent: 100,
            opacity_percent: 100,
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
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button {
    pub action: Action,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Panel {
    pub prompt: Prompt,
    pub motion: Option<Motion>,
    pub buttons: Vec<Button>,
    #[serde(default)]
    pub tools: Vec<Button>,
    #[serde(default)]
    pub placement: Placement,
    #[serde(default)]
    pub input_hint: String,
    #[serde(default)]
    pub locale: String,
}

impl Panel {
    pub fn controls(&self) -> impl Iterator<Item = &Button> {
        self.buttons.iter().chain(&self.tools)
    }

    pub fn offers(&self, action: Action) -> bool {
        self.controls().any(|button| button.action == action)
    }
}

/// Only the host can execute a command, and only for the panel the user saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Click {
    pub attempt: u64,
    pub revision: u64,
    pub action: Action,
}

/// A heartbeat repeats the current revision without requesting a redraw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Update {
    pub attempt: u64,
    pub revision: u64,
    pub panel: Panel,
}
