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

/// A heartbeat repeats the current revision without requesting a redraw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Update {
    pub attempt: u64,
    pub revision: u64,
    pub prompt: Prompt,
}
