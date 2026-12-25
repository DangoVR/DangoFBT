//! Local ESP ArduinoOTA uploads, firmware staging, and USB serial provisioning consoles.

#![cfg_attr(not(any(windows, target_os = "macos")), deny(unsafe_code))]

pub mod esp_ota;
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

pub use dangofbt_host_core::OtaDeviceObserver;
pub use esp_ota::{OTA_PORT, OtaError, upload_firmware};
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
