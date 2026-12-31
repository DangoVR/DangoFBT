//! Protocol-independent device management contracts for the host and its providers.
//!
//! Inspection reports capabilities for the current connection. Commands carry a frozen
//! destination, and all providers in one server share a [`DeviceOperationCoordinator`].

mod actions;
mod calibration;
mod capabilities;
mod firmware;
mod identity;
mod leases;
mod snapshots;

pub use actions::{
    CalibrationResetScope, ChannelScope, DeviceAction, DeviceActionError, DeviceActionOutcome,
    ReceiverAction, TcalSetting, TrackerAction, TrackerDfuMode,
};
pub use calibration::{
    CalibrationEvidence, CalibrationSessionSnapshot, CalibrationStage, SensorAxis,
    SensorCalibrationKind, SensorCalibrationProvider,
};
pub use capabilities::{
    CapabilityAvailability, ChannelCapability, ChannelSupport, DfuSupport, PairingCapability,
    ReceiverActions, ReceiverCapabilities, ReceiverUpdateSupport, RemoteTrackerCommands,
    TrackerCalibrations, TrackerCapabilities, TrackerDebugSupport, TrackerLinkKind, TrackerPower,
    TrackerResets, TrackerUpdateSupport,
};
pub use firmware::{
    FirmwareCandidateSnapshot, FirmwareJobState, FirmwareMethod, FirmwareTarget,
    FirmwareUpdateKind, FirmwareUpdateProvider,
};
pub use identity::{BootloaderDeviceKind, FrozenTrackerTarget, ManagedDeviceId, ProtocolFamily};
pub use leases::{
    CustomCommandLease, DeviceLeaseGuard, DeviceOperation, DeviceOperationCoordinator,
};
pub use snapshots::{
    ChannelStateSnapshot, DeviceManagementSnapshot, PairedTrackerNotice, PairingSessionSnapshot,
    ReceiverManagementSnapshot, RssiChannelSample, RssiScanSnapshot, TrackerManagementSnapshot,
    UntrackedDeviceSnapshot,
};

/// A server can register providers for different transports in the same inventory.
/// Route commands back to the provider that reported the target.
pub trait DeviceManagementProvider: Send + Sync + 'static {
    /// Identifier used in host diagnostics, independent of the attached devices.
    fn name(&self) -> &str;

    /// Inspect the current inventory without starting a device operation.
    ///
    /// # Errors
    /// Returns a transport error if the provider cannot enumerate its devices.
    fn inspect(&self) -> Result<DeviceManagementSnapshot, DeviceActionError>;

    /// Recheck the target and capabilities under the server's operation lease before writing.
    /// Keep the guard through completion; stopping a session uses its existing lease.
    ///
    /// # Errors
    /// Reports admission failures, stale targets, rejected commands and transport failures.
    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        action: DeviceAction,
    ) -> Result<DeviceActionOutcome, DeviceActionError>;

    /// Absent when this provider cannot run tracker-side calibration sessions.
    fn calibration_provider(&self) -> Option<&dyn SensorCalibrationProvider> {
        None
    }

    /// Absent when this provider cannot inspect or update firmware.
    fn firmware_provider(&self) -> Option<&dyn FirmwareUpdateProvider> {
        None
    }
}

#[cfg(test)]
mod tests;
