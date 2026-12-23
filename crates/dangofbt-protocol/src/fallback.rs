//! Lightweight driver controller-fallback status enums shared without FlatBuffers codecs.

/// Driver hook lifecycle state reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHookStatus {
    #[default]
    Disabled = 0,
    WaitingForPeer = 1,
    PeerUnsupported = 2,
    RuntimeUnsupported = 3,
    InstallFailed = 4,
    Active = 5,
}

impl FallbackHookStatus {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::WaitingForPeer,
            2 => Self::PeerUnsupported,
            3 => Self::RuntimeUnsupported,
            4 => Self::InstallFailed,
            5 => Self::Active,
            _ => Self::Disabled,
        }
    }
}

/// Per-hand driver runtime state reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHandState {
    #[default]
    Unavailable = 0,
    Checking = 1,
    NeedsFullReset = 2,
    Pairing = 3,
    Armed = 4,
    Overriding = 5,
    Recovering = 6,
    Suspended = 7,
}

impl FallbackHandState {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::Checking,
            2 => Self::NeedsFullReset,
            3 => Self::Pairing,
            4 => Self::Armed,
            5 => Self::Overriding,
            6 => Self::Recovering,
            7 => Self::Suspended,
            _ => Self::Unavailable,
        }
    }
}

/// Per-hand diagnostic sub-reason reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHandReason {
    #[default]
    None = 0,
    TrackingLost = 1,
    Stalled = 2,
    Diverged = 3,
    AwaitingNativeMotion = 4,
    NativeModelDisagreement = 5,
    TransformMismatch = 6,
    NoController = 7,
    SpaceUnknown = 8,
    SourceStale = 9,
    BudgetExhausted = 10,
}

impl FallbackHandReason {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::TrackingLost,
            2 => Self::Stalled,
            3 => Self::Diverged,
            4 => Self::AwaitingNativeMotion,
            5 => Self::NativeModelDisagreement,
            6 => Self::TransformMismatch,
            7 => Self::NoController,
            8 => Self::SpaceUnknown,
            9 => Self::SourceStale,
            10 => Self::BudgetExhausted,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackActiveMode {
    #[default]
    None = 0,
    FullThreeImu = 1,
    TwoImuAnchored = 2,
    OneImuHinge = 3,
}

impl FallbackActiveMode {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::FullThreeImu,
            2 => Self::TwoImuAnchored,
            3 => Self::OneImuHinge,
            _ => Self::None,
        }
    }
}
