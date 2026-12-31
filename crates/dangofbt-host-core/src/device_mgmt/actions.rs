//! Commands and their immediate outcomes, independent of the transport's wire format.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{CustomCommandLease, DeviceOperation, FrozenTrackerTarget};

/// An addressed command. A tracker operation always carries the original route and identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DeviceAction {
    Receiver {
        receiver_serial: Box<str>,
        action: ReceiverAction,
    },
    Tracker {
        target: FrozenTrackerTarget,
        action: TrackerAction,
    },
}

/// Coordinated changes migrate online trackers; local changes can leave them unreachable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChannelScope {
    Local,
    CoordinatedAll,
}

/// Receiver maintenance and radio operations, subject to the receiver's current capabilities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ReceiverAction {
    /// `None` keeps pairing open until explicitly stopped.
    StartPairing {
        target_count: Option<u8>,
    },
    StopPairing,
    ClearAllPairings,
    AddPairing {
        rf_addr: [u8; 6],
    },
    /// Remove only if the receiver still associates this slot with this radio.
    RemovePairing {
        slot: u8,
        rf_addr: [u8; 6],
    },
    SetChannel {
        scope: ChannelScope,
        channel: u8,
    },
    ClearChannel {
        scope: ChannelScope,
    },
    StartRssiScan,
    /// Automatic avoidance lasts until the receiver reboots.
    SetAutoChannel {
        enabled: bool,
    },
    /// Sticky receiver-wide test mode policy (wire target `0xFF`).
    SetAllTestMode {
        enabled: bool,
        #[serde(default)]
        tps: Option<u16>,
    },
    Reboot,
    EnterDfu,
    RelayDiagnostics,
    /// Protocol-namespaced custom command routed by the owning provider.
    Custom {
        namespace: Box<str>,
        command: Box<str>,
        lease: CustomCommandLease,
        #[serde(default)]
        payload: serde_json::Value,
    },
}

/// Stored calibration data selectable independently of a factory reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalibrationResetScope {
    Zro,
    Acc,
    Bat,
    Mag,
    Tcal,
}

/// Independent temperature-compensation switches; heating requires a calibration session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TcalSetting {
    Compensation,
    AutoSampling,
    OnBoot,
}

/// The interface the tracker will expose after entering update mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrackerDfuMode {
    Uf2,
    Ble,
}

/// Single tracker commands. Long-running sensor calibrations have their own provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TrackerAction {
    /// Ping the tracker to trigger its physical identification signal.
    Identify,
    EnterWomSleep,
    QueryWomTimeout,
    SetWomTimeout {
        minutes: u16,
    },
    ResetWomTimeout,
    Shutdown,
    Reboot,
    Unpair,
    /// Remove a known Wi-Fi tracker from the host without clearing a radio pairing.
    Forget,
    SetMagnetometer {
        enabled: bool,
    },
    SetMagnetometerAuto {
        enabled: bool,
    },
    ClearMagnetometerCalibration,
    /// Manual per-axis gyro sensitivity offsets in signed hundredths of a degree.
    SetGyroSensitivity {
        x_cdeg: i16,
        y_cdeg: i16,
        z_cdeg: i16,
    },
    ResetGyroSensitivity,
    ScanImu,
    FusionReset,
    /// Only the selected scopes may be erased. An empty selection never means all.
    ResetCalibration {
        scopes: Vec<CalibrationResetScope>,
    },
    FactoryReset,
    SetTcal {
        setting: TcalSetting,
        enabled: bool,
    },
    EnterDfu {
        mode: TrackerDfuMode,
    },
    /// Fixed-rate no-sleep test mode; `None` or `Some(0)` selects the firmware default rate.
    SetTestMode {
        enabled: bool,
        #[serde(default)]
        tps: Option<u16>,
    },
    SetTdma {
        enabled: bool,
    },
    Meow,
    /// Protocol-namespaced custom command routed by the owning provider.
    Custom {
        namespace: Box<str>,
        command: Box<str>,
        lease: CustomCommandLease,
        #[serde(default)]
        payload: serde_json::Value,
    },
}

/// The strongest confirmation available when the call returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DeviceActionOutcome {
    /// The transport accepted the write, but the device has not acknowledged it.
    Dispatched,
    /// The device started an asynchronous operation. Inspect its snapshot for completion.
    Accepted,
    Complete,
    WomTimeout {
        minutes: u16,
    },
    /// Structured data returned by a protocol-namespaced custom command.
    CustomPayload {
        namespace: Box<str>,
        data: serde_json::Value,
    },
}

/// Failures the host can handle without parsing transport-specific diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DeviceActionError {
    NotConnected,
    TargetChanged,
    Unsupported,
    BlockedByPolicy {
        reason: Box<str>,
    },
    InvalidArgument {
        reason: Box<str>,
    },
    /// The operation already holding the conflicting lease.
    Busy {
        operation: DeviceOperation,
    },
    AbortCooldown {
        remaining_ms: u64,
    },
    Rejected {
        reason: Box<str>,
    },
    TimedOut,
    Transport {
        reason: Box<str>,
    },
}

impl fmt::Display for DeviceActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConnected => f.write_str("device is not connected"),
            Self::TargetChanged => f.write_str("device identity or connection changed"),
            Self::Unsupported => f.write_str("device does not support this action"),
            Self::BlockedByPolicy { reason } => write!(f, "blocked by policy: {reason}"),
            Self::InvalidArgument { reason } => write!(f, "invalid device action: {reason}"),
            Self::Busy { operation } => write!(f, "device busy with {operation:?}"),
            Self::AbortCooldown { remaining_ms } => {
                write!(f, "retry OTA in {remaining_ms} ms after abort")
            }
            Self::Rejected { reason } => write!(f, "device rejected the action: {reason}"),
            Self::TimedOut => f.write_str("device response timed out"),
            Self::Transport { reason } => write!(f, "device transport error: {reason}"),
        }
    }
}

impl std::error::Error for DeviceActionError {}
