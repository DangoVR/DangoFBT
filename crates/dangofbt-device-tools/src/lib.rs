//! Local ESP ArduinoOTA uploads, firmware staging, and USB serial provisioning consoles.

#![cfg_attr(not(any(windows, target_os = "macos")), deny(unsafe_code))]

#[cfg(feature = "slimenrf")]
pub mod calibration;
#[cfg(feature = "dev-tools")]
pub mod dev_tools;
#[cfg(feature = "slimenrf")]
pub mod device_mgmt;
pub mod esp_ota;
#[cfg(any(
    feature = "slimenrf",
    feature = "uf2",
    feature = "opendfu",
    feature = "remote-firmware"
))]
pub mod firmware;
pub mod firmware_manager;
#[cfg(all(feature = "serial", target_os = "linux"))]
mod linux_serial;
#[cfg(all(feature = "serial", target_os = "macos"))]
mod macos_serial;
#[cfg(all(feature = "serial", any(target_os = "macos", test)))]
mod macos_usb_cdc;
#[cfg(feature = "serial")]
pub mod serial_console;
#[cfg(all(feature = "serial", any(windows, test)))]
mod windows_serial;

#[cfg(feature = "slimenrf")]
pub use calibration::{DirectConsole, DirectTracker, SlimeNrfCalibrationEngine};
pub use dangofbt_host_core::OtaDeviceObserver;
#[cfg(any(
    feature = "slimenrf",
    feature = "uf2",
    feature = "opendfu",
    feature = "remote-firmware"
))]
pub use dangofbt_host_core::{
    BootloaderDeviceKind, CalibrationEvidence, CalibrationResetScope, CalibrationSessionSnapshot,
    CalibrationStage, CapabilityAvailability, ChannelCapability, ChannelScope,
    ChannelStateSnapshot, ChannelSupport, CustomCommandLease, DeviceAction, DeviceActionError,
    DeviceActionOutcome, DeviceLeaseGuard, DeviceManagementProvider, DeviceManagementSnapshot,
    DeviceOperation, DeviceOperationCoordinator, DfuSupport, FirmwareCandidateSnapshot,
    FirmwareJobState, FirmwareMethod, FirmwareTarget, FirmwareUpdateKind, FirmwareUpdateProvider,
    FrozenTrackerTarget, ManagedDeviceId, PairedTrackerNotice, PairingCapability,
    PairingSessionSnapshot, ProtocolFamily, ReceiverAction, ReceiverActions, ReceiverCapabilities,
    ReceiverManagementSnapshot, ReceiverUpdateSupport, RemoteTrackerCommands, RssiChannelSample,
    RssiScanSnapshot, SensorAxis, SensorCalibrationKind, SensorCalibrationProvider, TcalSetting,
    TrackerAction, TrackerCalibrations, TrackerCapabilities, TrackerDebugSupport, TrackerDfuMode,
    TrackerLinkKind, TrackerManagementSnapshot, TrackerPower, TrackerResets, TrackerUpdateSupport,
    UntrackedDeviceSnapshot,
};
#[cfg(feature = "dev-tools")]
pub use dangofbt_slimenrf_recording::{
    capture::{Gyro, TrackIdentity},
    replay::{ReplayParams, presets},
    thermal_dump::{AxisStatistics, ThermalDump, ThermalDumpError},
};
#[cfg(all(feature = "dev-tools", feature = "serial"))]
pub use dev_tools::RawCdcPort;
#[cfg(feature = "dev-tools")]
pub use dev_tools::{
    GyroMode, HidLogService, HidLogSnapshot, RawCaptureControl, RawCapturePreview,
    RawCaptureSession, RawCaptureSummary, RawCaptureTarget, RawCdcTransport, ThermalAxisSnapshot,
    ThermalDumpAnalysisSnapshot, VqfChartPoint, VqfDrift, VqfReplaySession, VqfReplaySnapshot,
    VqfSettings, VqfTrack,
    hid_log_service::{HidLogPacket, HidLogRow},
    raw_capture::{RawPreviewPoint, RawTrackPreview},
    thermal_dump_service,
};
#[cfg(all(feature = "slimenrf", feature = "serial"))]
pub use device_mgmt::ReceiverConsole;
#[cfg(feature = "slimenrf")]
pub use device_mgmt::{
    DeviceManagementHub, EspWifiProvider, FirmwareLookup, OverviewReader, SlimeNrfProvider,
};
pub use esp_ota::{OTA_PORT, OtaError, upload_firmware};
#[cfg(feature = "slimenrf")]
pub use firmware::esb_ota::{self, ActivationReceipt, EsbTarget, EsbUpdate, OtaChannel};
#[cfg(feature = "opendfu")]
pub use firmware::opendfu::{self, OpenDfuPort};
#[cfg(feature = "remote-firmware")]
pub use firmware::remote_sources::{self, Artifact, DownloadedFile, SourceChannel, Version};
#[cfg(feature = "uf2")]
pub use firmware::uf2::{self, DfuTarget, Uf2BatchController, Uf2Image, Uf2Volume};
#[cfg(any(
    feature = "slimenrf",
    feature = "uf2",
    feature = "opendfu",
    feature = "remote-firmware"
))]
pub use firmware::{
    UnifiedFirmwareHub, UnifiedFirmwareJob,
    board_catalog::{self, BoardCatalog, BoardTarget, EsbOtaKind, OpenDfuTarget},
};
pub use firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
    FirmwareTargetMethod, FirmwareTransferStage, StagedFirmwareImage,
};
#[cfg(feature = "serial")]
pub use serial_console::{
    REMOTE_LEASE_DURATION, SerialConsoleManager, SerialConsoleSnapshot, SerialLineEntry,
    SerialLineKind, SerialPortInfo, SerialSystemEvent, WifiAuthMode, WifiScanNetwork,
    WifiScanSnapshot, WifiScanStatus, enumerate_serial_ports, parse_wifi_scan_entry,
};
