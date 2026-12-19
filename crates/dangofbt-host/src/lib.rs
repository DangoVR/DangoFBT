//! In-process tracking runtime, transport bridges, and headless server.

#![cfg_attr(not(windows), deny(unsafe_code))]

pub mod bindings_provider;
pub mod brand;
mod bridges;
pub mod config_import;
pub mod config_migration;
pub mod discord_rpc;
pub mod esp_ota;
pub mod firmware_manager;
pub mod gamepad;
#[cfg(feature = "hid")]
pub mod hid_hardware;
pub mod hid_receiver;
pub mod network_profile;
mod os_clock;
mod oscquery_http;
pub mod recording;
mod runtime;
#[cfg(feature = "serial")]
pub mod serial_console;
pub mod server_logs;
mod solarxr_rpc;
mod solarxr_ws;
pub mod steamvr_driver;
pub mod steamvr_status;
mod step_recording;
mod udp_server;
pub mod vrc_warnings;
#[cfg(windows)]
mod windows_ipc;
#[cfg(all(windows, feature = "serial"))]
mod windows_serial;

pub use bindings_provider::{
    BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState,
};
pub use bridges::{
    BvhRecordingStatus, desktop_ipc_compat_socket_path, desktop_ipc_socket_path, vrchat_trial,
};
pub use config_import::{
    DiscoveredOfficialConfig, OfficialImportMode, OfficialImportResult,
    apply_official_config_bundle, discover_official_configs, discover_official_configs_in_dirs,
    import_official_config_from_path, import_official_config_from_str, load_official_config_path,
};
pub use config_migration::{MIGRATION_MARKER_FILE, MigrationOutcome, migrate_legacy_config_dir};
pub use dangofbt_engine::{
    ACTIVE_TICK, AutoBonePhase, AutoBoneRecordingProgressSnapshot, AutoBoneStatusSnapshot,
    CHECKLIST_STANDABLE_INSTALLED_BIT, CHECKLIST_STEAMVR_DISCONNECTED_BIT,
    CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionEventReason, ConnectionEventSnapshot,
    ConnectionHealthSnapshot, IDLE_TICK, MAX_CONNECTION_EVENTS, OverviewCadence, StepSwapStatus,
    TrackerConnectionHealth,
};
pub use discord_rpc::{DANGOFBT_DISCORD_CLIENT_ID_ENV, DiscordActivity, DiscordPresenceClient};
pub use firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
    FirmwareTargetMethod, FirmwareTransferStage, StagedFirmwareImage,
};
pub use gamepad::{GamepadAction, GamepadPoller, GamepadStateMachine, RawGamepadSnapshot};
#[cfg(any(target_os = "linux", windows))]
pub use openvr_actions::configure_application_autolaunch;
pub use runtime::{
    CommandTicket, DiscoveredOscQueryTarget, DriverFallbackHandStatus,
    DriverFallbackStatusSnapshot, EngineHandle, HostOptions, IngressError, IngressPort,
    OverviewSubscription, PendingWifiDevice, RunningServer, StartupError, StartupStage,
    TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate, TrackerRadioSample,
    VmcStatusSnapshot, VrchatOscStatusSnapshot, VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW,
};
pub use server_logs::{
    LogEntry, LogFileInfo, LogLevel, MergedLogEntry, ServerLogBuffer, export_log_bundle,
    external_logs_fingerprint, install_local_crash_hook, list_external_log_files, list_log_files,
    merge_logs_chronologically, parse_log_timestamp_ns, read_log_file_full, read_log_file_tail,
    read_log_file_tail_since, write_crash_report,
};
pub use vrc_warnings::{
    VrcAvatarMeasurementType, VrcConfigValues, VrcSpineMode, VrcTrackerModel, VrcWarningKind,
    VrcWarningReport, VrcWarningValue,
};
#[cfg(windows)]
#[doc(hidden)]
pub use windows_ipc::{WinUnixStream, connect_desktop_ipc};
