//! Monotonic time and version stamps for engine events.

use std::num::NonZeroU64;
use std::time::Duration;

/// Monotonic duration relative to engine start or replay epoch.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    bincode::Encode,
    bincode::Decode,
)]
pub struct MonoTime(Duration);

impl MonoTime {
    pub const ZERO: Self = Self(Duration::ZERO);

    #[inline]
    #[must_use]
    pub const fn from_elapsed(elapsed: Duration) -> Self {
        Self(elapsed)
    }

    #[inline]
    #[must_use]
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    #[inline]
    #[must_use]
    pub fn checked_since(self, earlier: Self) -> Option<Duration> {
        self.0.checked_sub(earlier.0)
    }
}

/// Host receive timestamp captured BEFORE channel queuing or batch admission.
/// Continuous Calibration 2.0s silence detection and UDP/HID watchdogs observe [`CaptureTime`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct CaptureTime(pub MonoTime);

/// Estimated/synchronized sample timestamp consumed by per-bone pose resampling.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct PoseTime(pub MonoTime);

/// Globally ordered admission stamp across all hardware and control sources.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct Stamp {
    pub at: MonoTime,
    pub seq: NonZeroU64,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    bincode::Encode,
    bincode::Decode,
)]
pub struct Revision(pub u64);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    bincode::Encode,
    bincode::Decode,
)]
pub struct ProfileEpoch(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub struct JobId(pub NonZeroU64);
