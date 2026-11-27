//! In-process tracking runtime, transport bridges, and headless server.

#![cfg_attr(not(windows), forbid(unsafe_code))]

mod bridges;
pub mod esp_ota;
pub mod firmware_manager;
#[cfg(feature = "hid")]
pub mod hid_hardware;
pub mod hid_receiver;
mod oscquery_http;
mod runtime;
#[cfg(feature = "serial")]
pub mod serial_console;
pub mod server_logs;
mod solarxr_rpc;
mod solarxr_ws;
mod udp_server;
pub mod vrc_warnings;
#[cfg(windows)]
mod windows_ipc;
#[cfg(all(windows, feature = "serial"))]
mod windows_serial;

pub use bridges::desktop_ipc_socket_path;
pub use firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
    FirmwareTargetMethod, FirmwareTransferStage, StagedFirmwareImage,
};
pub use runtime::{
    CommandTicket, EngineHandle, HostOptions, IngressError, IngressPort, OverviewSubscription,
    PendingWifiDevice, RunningServer, TelemetrySample, TelemetryTopic, TopologySubscription,
    TopologyUpdate, WIFI_DISCOVERY_WINDOW,
};
pub use server_logs::{LogEntry, LogLevel, ServerLogBuffer};
pub use slimevr_engine::{
    ACTIVE_TICK, CalibrationStatusSnapshot, IDLE_TICK, OverviewCadence, StayAlignedRecordingPhase,
    StayAlignedRecordingState,
};
pub use vrc_warnings::{
    VrcAvatarMeasurementType, VrcConfigValues, VrcTrackerModel, VrcWarningKind, VrcWarningReport,
    VrcWarningValue,
};
#[cfg(windows)]
#[doc(hidden)]
pub use windows_ipc::{WinUnixStream, connect_desktop_ipc};
