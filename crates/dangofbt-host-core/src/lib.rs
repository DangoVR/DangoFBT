//! Protocol-agnostic runtime substrate, snapshots, command admission, and recording core.

#![cfg_attr(not(windows), deny(unsafe_code))]

pub mod brand;
pub mod device_mgmt;
pub mod game_routing;
#[cfg(feature = "mdns")]
pub mod mdns;
pub mod net_util;
pub mod network_profile;
pub mod os_clock;
pub mod pose_waker;
pub mod recording;
pub mod runtime;
pub mod server_logs;

pub use device_mgmt::{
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
pub use game_routing::{FrameKey, GameRouting, GameRoutingState};
pub use net_util::{
    HttpConnection, MAX_HTTP_REQUEST, TimedUdpSocket, bind_tcp, json_escape, serve_tcp, stamp_ms,
    transient,
};
pub use pose_waker::DesktopIpcWaker;
pub use recording::{CaptureStatus, Marker, Observation, TakePlayer};
pub use runtime::{
    ADMISSION_CAPACITY, AdmissionState, AutoBoneWorkerMsg, BindingsProviderCommand,
    BindingsProviderHealth, BindingsProviderState, BvhRecordingStatus, CONTROL_RESERVE,
    CommandTicket, Control, CoreHandle, CoreShared, DiscoveredOscQueryTarget,
    DriverFallbackHandStatus, DriverFallbackStatusSnapshot, EgressBridge, EgressContext,
    HID_TAP_REPORT_SIZE, HidFirmwareBridge, HidTapBridge, HidTapByteTest, HidTapDevice,
    HidTapError, HidTapReport, HidTapSubscription, HidTapWrite, HidTapWriteStatus, HostOptions,
    HostResult, IngressContext, IngressError, IngressPort, IngressTransport, OtaDeviceObserver,
    OutputAvailability, OverviewSubscription, PendingBindingsCommand, PendingWifiDevice, Reply,
    RetryState, StartupError, StartupStage, TelemetrySample, TelemetryTopic, TopologySubscription,
    TopologyUpdate, TrackerRadioSample, UdpPeerState, VmcStatusSnapshot, VrchatOscStatusSnapshot,
    VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW, WeakCoreHandle, WifiAccess,
};
pub use server_logs::{
    LogEntry, LogFileInfo, LogLevel, MergedLogEntry, ServerLogBuffer, export_log_bundle,
    external_logs_fingerprint, format_utc_filename_stamp, install_local_crash_hook,
    list_external_log_files, list_log_files, merge_logs_chronologically, parse_log_timestamp_ns,
    read_log_file_full, read_log_file_tail, read_log_file_tail_since, write_crash_report,
};
