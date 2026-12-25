//! Protocol-agnostic runtime state, control plane, handles, subscriptions, and extension hooks.

pub mod control;
pub mod handle;
pub mod hooks;
pub mod registry;
pub mod subscriptions;
pub mod types;
#[cfg(windows)]
pub mod windows_deadline;

pub use control::{
    ADMISSION_CAPACITY, AdmissionState, CONTROL_RESERVE, Control, CoreShared, OutputAvailability,
    UdpPeerState, WifiAccess,
};
pub use handle::{CoreHandle, WeakCoreHandle};
pub use hooks::{
    HID_TAP_REPORT_SIZE, HidFirmwareBridge, HidTapBridge, HidTapByteTest, HidTapDevice,
    HidTapError, HidTapReport, HidTapSubscription, HidTapWrite, HidTapWriteStatus,
    OtaDeviceObserver,
};
pub use registry::{EgressBridge, EgressContext, IngressContext, IngressTransport};
pub use subscriptions::{
    IngressError, IngressPort, OverviewSubscription, TelemetryRing, TelemetrySample,
    TelemetryTopic, TopologySubscription, TopologyUpdate, TrackerRadioSample,
};
pub use types::{
    AutoBoneWorkerMsg, BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState,
    BvhRecordingStatus, CommandTicket, DiscoveredOscQueryTarget, DriverFallbackHandStatus,
    DriverFallbackStatusSnapshot, HostOptions, HostResult, PendingBindingsCommand,
    PendingWifiDevice, Reply, RetryState, StartupError, StartupStage, VmcStatusSnapshot,
    VrchatOscStatusSnapshot, VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW,
};
