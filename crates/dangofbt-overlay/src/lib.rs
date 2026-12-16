//! The desktop writes one JSON line per cue or heartbeat. Each pipe carries one attempt.

use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const HEARTBEAT: Duration = Duration::from_millis(300);
pub const EXPIRES: Duration = Duration::from_millis(1500);

/// Localized by the host using the same Fluent catalog as the calibration page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button {
    pub action: Action,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Panel {
    pub prompt: Prompt,
    pub motion: Option<Motion>,
    pub buttons: Vec<Button>,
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
