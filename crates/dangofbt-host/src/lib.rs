//! In-process tracking runtime, transport bridges, and headless server.

#![cfg_attr(not(windows), deny(unsafe_code))]

#[cfg(feature = "bvh")]
mod bridges;
#[cfg(feature = "config-import")]
pub mod config_import;
pub mod config_migration;
#[cfg(feature = "discord-rpc")]
pub mod discord_rpc;
#[cfg(feature = "gamepad")]
pub mod gamepad;
mod runtime;
mod step_recording;

#[cfg(feature = "bridge-osc")]
pub use dangofbt_bridge_osc::{
    VrcAvatarMeasurementType, VrcConfigValues, VrcSpineMode, VrcTrackerModel, VrcWarningKind,
    VrcWarningReport, VrcWarningValue, vrc_warnings, vrchat_trial,
};
#[cfg(all(windows, feature = "bridge-solarxr-ipc"))]
#[doc(hidden)]
pub use dangofbt_bridge_solarxr::{WinUnixStream, connect_desktop_ipc};
#[cfg(feature = "bridge-solarxr-ipc")]
pub use dangofbt_bridge_solarxr::{desktop_ipc_compat_socket_path, desktop_ipc_socket_path};
#[cfg(feature = "serial")]
pub use dangofbt_device_tools::serial_console;
#[cfg(feature = "device-ota")]
pub use dangofbt_device_tools::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
    FirmwareTargetMethod, FirmwareTransferStage, StagedFirmwareImage, esp_ota, firmware_manager,
};
pub use dangofbt_engine::{
    ACTIVE_TICK, AutoBonePhase, AutoBoneRecordingProgressSnapshot, AutoBoneStatusSnapshot,
    CHECKLIST_STANDABLE_INSTALLED_BIT, CHECKLIST_STEAMVR_DISCONNECTED_BIT,
    CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionEventReason, ConnectionEventSnapshot,
    ConnectionHealthSnapshot, IDLE_TICK, MAX_CONNECTION_EVENTS, OverviewCadence, StepSwapStatus,
    TrackerConnectionHealth,
};
pub use dangofbt_host_core::{
    BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState, BvhRecordingStatus,
    CommandTicket, CoreHandle, DiscoveredOscQueryTarget, DriverFallbackHandStatus,
    DriverFallbackStatusSnapshot, EgressBridge, EgressContext, HostOptions, IngressContext,
    IngressError, IngressPort, IngressTransport, LogEntry, LogFileInfo, LogLevel, MergedLogEntry,
    OverviewSubscription, PendingWifiDevice, ServerLogBuffer, StartupError, StartupStage,
    TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate, TrackerRadioSample,
    VmcStatusSnapshot, VrchatOscStatusSnapshot, VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW,
    brand, export_log_bundle, external_logs_fingerprint, format_utc_filename_stamp,
    install_local_crash_hook, list_external_log_files, list_log_files, merge_logs_chronologically,
    network_profile, parse_log_timestamp_ns, read_log_file_full, read_log_file_tail,
    read_log_file_tail_since, recording, server_logs, write_crash_report,
};
#[cfg(all(feature = "steamvr", any(target_os = "linux", windows)))]
pub use dangofbt_steamvr::configure_application_autolaunch;
#[cfg(feature = "steamvr")]
pub use dangofbt_steamvr::{bindings_provider, steamvr_driver, steamvr_status};
#[cfg(feature = "transport-hid-forward")]
pub use dangofbt_transport_hid_forward as hid_forward;
#[cfg(all(
    feature = "hid",
    any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    )
))]
pub use dangofbt_transport_slimenrf::hid_hardware;
#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
pub use dangofbt_transport_slimenrf::hid_receiver;

#[cfg(feature = "config-import")]
pub use config_import::{
    DiscoveredOfficialConfig, OfficialImportMode, OfficialImportResult,
    apply_official_config_bundle, discover_official_configs, discover_official_configs_in_dirs,
    import_official_config_from_path, import_official_config_from_str, load_official_config_path,
};
pub use config_migration::{MIGRATION_MARKER_FILE, MigrationOutcome, migrate_legacy_config_dir};
#[cfg(feature = "discord-rpc")]
pub use discord_rpc::{DANGOFBT_DISCORD_CLIENT_ID_ENV, DiscordActivity, DiscordPresenceClient};
#[cfg(feature = "gamepad")]
pub use gamepad::{GamepadAction, GamepadPoller, GamepadStateMachine, RawGamepadSnapshot};
pub use runtime::{EngineHandle, RunningServer, ServerBuilder};
