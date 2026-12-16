use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use dangofbt_domain::{CommandError, CommandReceipt};
use dangofbt_protocol::{
    DEFAULT_SOLARXR_WS_PORT, DEFAULT_UDP_TRACKER_PORT, SLIMEVR_COMPAT_SOLARXR_WS_PORT,
};

/// Upper bound on a temporary Wi-Fi device pairing window.
pub const WIFI_DISCOVERY_WINDOW: Duration = Duration::from_secs(5);

pub(crate) type HostResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub(super) type Reply = Result<CommandReceipt, CommandError>;

/// Identifies which startup operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupStage {
    ConfigLoad,
    UdpTrackerBind,
    SolarXrWsBind,
    DesktopIpcBind,
}

impl StartupStage {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfigLoad => "config-load",
            Self::UdpTrackerBind => "udp-tracker-bind",
            Self::SolarXrWsBind => "solarxr-ws-bind",
            Self::DesktopIpcBind => "desktop-ipc-bind",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ConfigLoad => "load configuration",
            Self::UdpTrackerBind => "bind UDP tracker socket",
            Self::SolarXrWsBind => "bind SolarXR WebSocket listener",
            Self::DesktopIpcBind => "bind desktop IPC socket",
        }
    }
}

/// Structured startup failure carrying the failing operation, endpoint, and underlying cause.
#[derive(Debug)]
pub struct StartupError {
    pub stage: StartupStage,
    pub endpoint: String,
    pub source: Box<dyn std::error::Error + Send + Sync>,
}

impl StartupError {
    pub(super) fn new(
        stage: StartupStage,
        endpoint: impl Into<String>,
        source: impl Into<Box<dyn std::error::Error + Send + Sync>>,
    ) -> Self {
        Self {
            stage,
            endpoint: endpoint.into(),
            source: source.into(),
        }
    }

    /// Returns `true` if the underlying OS error is `AddrInUse`.
    #[must_use]
    pub fn is_addr_in_use(&self) -> bool {
        self.source
            .downcast_ref::<io::Error>()
            .is_some_and(|error| error.kind() == io::ErrorKind::AddrInUse)
    }
}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "failed to {} ({}): {}",
            self.stage.label(),
            self.endpoint,
            self.source
        )
    }
}

impl std::error::Error for StartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// An unapproved Wi-Fi tracker awaiting an explicit user decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingWifiDevice {
    pub id: Box<str>,
    pub mac: Option<[u8; 6]>,
    pub remote: SocketAddr,
}

/// VRChat head/wrist OSC tracking reception state (matches upstream `VRCOSCTrackingDataState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VrchatOscTrackingDataState {
    Unknown,
    DisabledInVrchat,
    Received,
}

impl VrchatOscTrackingDataState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::DisabledInVrchat => "not-sent",
            Self::Received => "received",
        }
    }
}

/// An OSCQuery-discovered VRChat OSC target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredOscQueryTarget {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    pub selected: bool,
}

/// Live VRChat OSC bridge status snapshot for the VRChat OSC settings page and checklist.
#[derive(Debug, Clone, PartialEq)]
pub struct VrchatOscStatusSnapshot {
    pub enabled: bool,
    pub avatar_id: Option<String>,
    pub avatar_eye_height_m: Option<f32>,
    pub headset_height_m: Option<f32>,
    pub wrist_distance_m: Option<f32>,
    pub input_state: &'static str,
    pub input_port: Option<u16>,
    pub input_error: Option<String>,
    pub last_input_elapsed_ms: Option<u64>,
    pub tracking_data_state: VrchatOscTrackingDataState,
    pub last_tracking_elapsed_ms: Option<u64>,
    pub output_state: &'static str,
    pub output_address: Option<String>,
    pub output_port: Option<u16>,
    pub target_source: &'static str,
    pub last_frame_sent_elapsed_ms: Option<u64>,
    pub oscquery_state: &'static str,
    pub oscquery_port: Option<u16>,
    pub discovered_targets: Vec<DiscoveredOscQueryTarget>,
}

/// Live VMC bridge status snapshot for the VMC settings page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmcStatusSnapshot {
    pub enabled: bool,
    pub input_state: &'static str,
    pub input_port: Option<u16>,
    pub input_error: Option<String>,
    pub last_input_elapsed_ms: Option<u64>,
    pub output_state: &'static str,
    pub output_address: Option<String>,
    pub output_port: Option<u16>,
    pub output_error: Option<String>,
    pub last_frame_sent_elapsed_ms: Option<u64>,
    pub vrm_state: &'static str,
    pub vrm_error: Option<String>,
}

/// Per-hand controller tracking fallback status projected to desktop UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DriverFallbackHandStatus {
    pub availability: dangofbt_domain::FallbackHandAvailability,
    pub active_mode: dangofbt_protocol::solarxr::FallbackActiveMode,
    pub reduced_chain_tier: dangofbt_domain::FallbackChainTier,
    pub reduced_availability: dangofbt_domain::FallbackHandAvailability,
    pub state: dangofbt_protocol::solarxr::FallbackHandState,
    pub reason: dangofbt_protocol::solarxr::FallbackHandReason,
    pub controller_hardware_id: Option<String>,
    pub virtual_hand_suppressed: bool,
    pub divergence_m: Option<f32>,
}

/// Low-frequency controller tracking fallback runtime status keyed by active driver peer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DriverFallbackStatusSnapshot {
    pub peer_id: Option<u64>,
    pub hook_status: dangofbt_protocol::solarxr::FallbackHookStatus,
    pub negotiated: bool,
    pub left: DriverFallbackHandStatus,
    pub right: DriverFallbackHandStatus,
}

/// Startup configuration. Listener port zero requests an OS-assigned port.
#[derive(Debug, Clone)]
pub struct HostOptions {
    pub config_dir: PathBuf,
    pub udp_tracker_port: u16,
    pub solarxr_ws_port: Option<u16>,
    /// Optional legacy SlimeVR-compatible SolarXR WebSocket port (e.g. `21110`), bound non-fatally.
    pub solarxr_ws_compat_port: Option<u16>,
    pub enable_desktop_ipc: bool,
    /// Discover and stream SlimeNRF USB receivers when built with HID support.
    pub enable_hid: bool,
    /// Admit unknown Wi-Fi trackers without opening a pairing window.
    pub auto_allow_unknown_udp: bool,
    /// Advertise the default VRChat OSC input using OSCQuery HTTP and mDNS.
    pub enable_oscquery: bool,
    /// Auto-start `dangofbt-bindings-provider` while SteamVR is running.
    pub bindings_provider_auto_start: bool,
    /// Bind runtime network listeners to loopback only (used in automated tests).
    pub bind_loopback_only: bool,
}

impl HostOptions {
    /// Returns the conventional desktop ports and enables desktop IPC and USB HID.
    #[must_use]
    pub fn desktop_default(config_dir: PathBuf) -> Self {
        Self {
            config_dir,
            udp_tracker_port: DEFAULT_UDP_TRACKER_PORT,
            solarxr_ws_port: Some(DEFAULT_SOLARXR_WS_PORT),
            solarxr_ws_compat_port: Some(SLIMEVR_COMPAT_SOLARXR_WS_PORT),
            enable_desktop_ipc: true,
            enable_hid: true,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: false,
        }
    }
}
