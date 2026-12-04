use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, BoneState, CaptureTime, Command, CommandError, CommandReceipt,
    DongleId, HardwareTrackerId, IngressEvent, JobId, LiveChannel, MonoTime, PoseFrame, PoseTime,
    ProfileEpoch, Revision, SessionId, SkeletonProportions, TrackerIdentity, TrackerKey,
    TrackerStatus, TransportOrigin,
};
use slimevr_engine::{
    Admission, AdmissionRing, AsyncOutcome, BridgeTopologyLog, CalibrationStatusSnapshot,
    ChecklistSnapshot, ConnectionHealthSnapshot, EngineEffect, EngineSink, HostChecklistFacts,
    ImportedConfigPayload, OverviewCadence, OverviewCoalescer, OverviewDelta, PosePool, PoseReader,
    ProfileCatalog, ProfileEditOp, ProfileIoFailure, SealedAdvance, TopologyCursor, TopologyRead,
    TrackingCore, WorldInput,
};
use slimevr_protocol::osc::vrchat;
use slimevr_protocol::vmc::VrmOffsets;
use slimevr_protocol::{DEFAULT_SOLARXR_WS_PORT, DEFAULT_UDP_TRACKER_PORT};
use slimevr_solver::{
    AutoBoneFailure, AutoBoneOptions, AutoBoneRecording, AutoBoneResult, SkeletonSolver,
    run_autobone,
};
use slimevr_state::{
    BridgeTopology, ConfigStore, OscBridgeMode, OscBridgeSettings, OverviewSnapshot,
    PersistentSnapshot, ResetFeedbackKind, SettingsProfile, TrackerSummary, UserProfile,
};

use crate::bridges::BvhRecordingStatus;
use crate::firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo, OtaDeviceObserver,
};
use crate::server_logs::{LogEntry, LogLevel, ServerLogBuffer};
use crate::vrc_warnings::{VrcWarningReport, evaluate_vrc_warnings, read_system_vrc_config};
use crate::{bridges, oscquery_http, solarxr_ws, udp_server};

const ADMISSION_CAPACITY: usize = 1024;
const CONTROL_RESERVE: usize = 64;
const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).unwrap();
const TELEMETRY_CAPACITY: usize = 256;
const IMU_TELEMETRY_CAPACITY: usize = 2048;
const SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const MAX_SAVE_DELAY: Duration = Duration::from_secs(2);

/// Upper bound on a temporary Wi-Fi device pairing window.
pub const WIFI_DISCOVERY_WINDOW: Duration = Duration::from_secs(5);

pub(super) type HostResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
type Reply = Result<CommandReceipt, CommandError>;
type Worker = JoinHandle<HostResult<()>>;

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
    fn new(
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VrchatOscStatusSnapshot {
    pub enabled: bool,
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

/// Read-only snapshots and command submission, with no hardware injection capability.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    inner: Arc<EngineShared>,
}

#[derive(Debug)]
enum AutoBoneWorkerMsg {
    Run {
        job: JobId,
        epoch: ProfileEpoch,
        recording: Box<AutoBoneRecording>,
        options: AutoBoneOptions,
        cancel: Arc<AtomicBool>,
    },
    Shutdown,
}

type BindingsProviderCommandSlot = Option<(
    crate::bindings_provider::BindingsProviderCommand,
    Option<mpsc::SyncSender<crate::bindings_provider::BindingsProviderHealth>>,
)>;

#[derive(Debug)]
struct EngineShared {
    config_dir: PathBuf,
    control: Arc<Control>,
    logs: Arc<ServerLogBuffer>,
    pose: PoseReader,
    overview: Mutex<(Revision, Arc<OverviewSnapshot>)>,
    checklist: Mutex<ChecklistSnapshot>,
    calibration_status: Mutex<CalibrationStatusSnapshot>,
    connection_health: Mutex<ConnectionHealthSnapshot>,
    profile_catalog: Mutex<ProfileCatalog>,
    topology: Mutex<BridgeTopologyLog>,
    tickets: Mutex<BTreeMap<NonZeroU64, Sender<Reply>>>,
    telemetry: Mutex<BTreeMap<TelemetryTopic, TelemetryRing>>,
    oscquery_addr: Mutex<Option<SocketAddr>>,
    vrc_osc: bridges::VrchatOscSharedState,
    vmc: bridges::VmcSharedState,
    firmware: FirmwareManager,
    bvh_status: Arc<Mutex<BvhRecordingStatus>>,
    bindings_provider_health:
        Arc<std::sync::RwLock<crate::bindings_provider::BindingsProviderHealth>>,
    bindings_provider_auto_start: AtomicBool,
    bindings_provider_cmd: Mutex<BindingsProviderCommandSlot>,
    bindings_provider_clear_override: AtomicBool,
    observer_running: AtomicBool,
    steamvr_running: AtomicBool,
    steamvr_exit_generation: AtomicU64,
    autobone_tx: Mutex<Option<Sender<AutoBoneWorkerMsg>>>,
    autobone_active: Mutex<Option<(JobId, Arc<AtomicBool>)>>,
}

#[derive(Debug, Clone)]
struct UdpPeerState {
    ip: IpAddr,
    handshake_seq: u64,
    last_seen: Instant,
}

#[derive(Debug)]
pub(super) struct Control {
    epoch: Instant,
    stopping: AtomicBool,
    bind_loopback_only: bool,
    udp_port_pinned: bool,
    ui_fast_overview: AtomicUsize,
    fast_subscribers: AtomicUsize,
    next_session: AtomicU64,
    persisted_gen: AtomicU64,
    logs: Arc<ServerLogBuffer>,
    admission: Mutex<AdmissionState>,
    wifi_access: Mutex<WifiAccess>,
    udp_peers: Mutex<BTreeMap<Box<str>, UdpPeerState>>,
    pending_wifi: Mutex<BTreeMap<Box<str>, (PendingWifiDevice, Instant)>>,
    ignored_wifi: Mutex<BTreeSet<String>>,
    ready: Condvar,
    capacity: Condvar,
    stop_mutex: Mutex<()>,
    stop_cvar: Condvar,
    observer_wake_gen: AtomicU64,
}

#[derive(Debug)]
struct WifiAccess {
    auto_allow_unknown: bool,
    persisted: PersistentSnapshot,
    until: BTreeMap<String, Instant>,
    any_until: Option<Instant>,
}

impl WifiAccess {
    fn allows(&self, id: &str, now: Instant) -> bool {
        let devices = self.persisted.devices();
        self.auto_allow_unknown
            || self.any_until.is_some_and(|until| now < until)
            || self.until.get(id).is_some_and(|until| now < *until)
            || devices.allowed_udp_devices.contains(id)
            || devices
                .allowed_udp_devices
                .iter()
                .any(|device| device.eq_ignore_ascii_case(id))
            || devices.trackers.keys().any(|key| {
                key.strip_prefix("udp:")
                    .and_then(|key| key.rsplit_once(':'))
                    .is_some_and(|(device, _)| device.eq_ignore_ascii_case(id))
            })
    }

    fn grant(&mut self, id: Option<&str>, duration: Duration) {
        let now = Instant::now();
        let until = now + duration.min(WIFI_DISCOVERY_WINDOW);
        self.until.retain(|_, deadline| now < *deadline);
        if let Some(id) = id {
            self.until.insert(id.to_ascii_uppercase(), until);
        } else {
            self.any_until = Some(until);
        }
    }
}

#[derive(Debug)]
struct AdmissionState {
    ring: AdmissionRing,
    last_stamp: MonoTime,
    next_ticket: NonZeroU64,
    waiting_capacity: usize,
    pending: bool,
    solver_running: bool,
    saver_running: bool,
}

impl AdmissionState {
    fn accepted(&mut self, at: MonoTime) {
        self.last_stamp = at;
        self.pending = true;
    }
}

impl Control {
    pub(super) fn now(&self) -> MonoTime {
        MonoTime::from_elapsed(self.epoch.elapsed())
    }

    pub(super) fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
    }

    pub(super) fn is_fast_overview(&self) -> bool {
        self.ui_fast_overview.load(Ordering::Relaxed) > 0
            || self.fast_subscribers.load(Ordering::Relaxed) > 0
    }

    pub(super) fn persisted_gen(&self) -> u64 {
        self.persisted_gen.load(Ordering::Acquire)
    }

    pub(super) fn bind_loopback_only(&self) -> bool {
        self.bind_loopback_only
    }

    pub(super) fn udp_port_pinned(&self) -> bool {
        self.udp_port_pinned
    }

    pub(super) fn desired_udp_port(&self) -> u16 {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .tracker_port()
    }

    pub(super) fn udp_disconnect_after(&self) -> Duration {
        let delay_secs = self
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .udp_timeout_delay();
        let delay =
            Duration::try_from_secs_f32(delay_secs.max(0.0)).unwrap_or(Duration::from_secs(15));
        Duration::from_secs(5).saturating_add(delay)
    }

    pub(super) fn with_wifi_devices<R>(
        &self,
        f: impl FnOnce(&slimevr_state::DevicesConfig, bool, u64) -> R,
    ) -> R {
        let guard = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        let persisted_gen = self.persisted_gen.load(Ordering::Acquire);
        f(
            guard.persisted.devices(),
            guard.persisted.settings().global_mag_enabled(),
            persisted_gen,
        )
    }

    pub(super) fn logs(&self) -> &Arc<ServerLogBuffer> {
        &self.logs
    }

    pub(super) fn wifi_device_allowed(&self, id: &str) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .allows(id, Instant::now())
    }

    #[cfg(feature = "hid")]
    pub(super) fn trackers_over_hid(&self) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .trackers_over_hid()
    }

    pub(super) fn record_udp_peer_handshake(&self, id: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        if let Some(state) = peers.get_mut(id) {
            state.ip = ip;
            state.handshake_seq = state.handshake_seq.saturating_add(1);
            state.last_seen = now;
        } else {
            peers.insert(
                id.into(),
                UdpPeerState {
                    ip,
                    handshake_seq: 1,
                    last_seen: now,
                },
            );
        }
    }

    pub(super) fn touch_udp_peer(&self, id: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        if let Some(state) = peers.get_mut(id) {
            state.ip = ip;
            state.last_seen = now;
        }
    }

    pub(super) fn remove_udp_peer(&self, id: &str) {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    pub(super) fn record_pending_wifi(&self, id: &str, mac: Option<[u8; 6]>, remote: SocketAddr) {
        if self
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .contains(&id.to_ascii_uppercase())
        {
            return;
        }
        let now = Instant::now();
        let mut pending = self
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned");
        pending.retain(|_, (_, seen_at)| {
            now.saturating_duration_since(*seen_at) < WIFI_DISCOVERY_WINDOW
        });
        let is_new = !pending.keys().any(|key| key.eq_ignore_ascii_case(id));
        pending.insert(
            id.into(),
            (
                PendingWifiDevice {
                    id: id.into(),
                    mac,
                    remote,
                },
                now,
            ),
        );
        drop(pending);
        if is_new {
            self.logs.info(
                "udp",
                format!("Discovered unapproved Wi-Fi tracker {id} from {remote}"),
            );
        }
    }

    pub(super) fn clear_pending_wifi(&self, id: &str) {
        self.pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    fn ignore_wifi_device(&self, id: &str) {
        self.clear_pending_wifi(id);
        self.ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .insert(id.to_ascii_uppercase());
    }

    fn unignore_wifi_device(&self, id: Option<&str>) {
        let mut ignored = self
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned");
        if let Some(id) = id {
            ignored.remove(&id.to_ascii_uppercase());
        } else {
            ignored.clear();
        }
    }

    fn stop(&self) {
        let _state = self.admission.lock().expect("admission lock poisoned");
        let _stop_guard = self.stop_mutex.lock().expect("stop lock poisoned");
        self.stopping.store(true, Ordering::Release);
        self.ready.notify_one();
        self.capacity.notify_all();
        self.stop_cvar.notify_all();
    }

    pub(crate) fn wake_observer(&self) {
        let _guard = self.stop_mutex.lock().expect("stop lock poisoned");
        self.observer_wake_gen.fetch_add(1, Ordering::AcqRel);
        self.stop_cvar.notify_all();
    }

    fn wait_stopping_or_wake(&self, timeout: Duration, last_gen: &mut u64) -> bool {
        let deadline = Instant::now() + timeout;
        let mut guard = self.stop_mutex.lock().expect("stop lock poisoned");
        while !self.is_stopping() {
            let current = self.observer_wake_gen.load(Ordering::Acquire);
            if current != *last_gen {
                *last_gen = current;
                return false;
            }
            let Some(remaining) = deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
            else {
                return false;
            };
            (guard, _) = self
                .stop_cvar
                .wait_timeout(guard, remaining)
                .expect("stop lock poisoned");
        }
        true
    }

    pub(super) fn wait_stopping(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut guard = self.stop_mutex.lock().expect("stop lock poisoned");
        while !self.is_stopping() {
            let Some(remaining) = deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
            else {
                return false;
            };
            (guard, _) = self
                .stop_cvar
                .wait_timeout(guard, remaining)
                .expect("stop lock poisoned");
        }
        true
    }

    fn admit(&self, mut input: WorldInput, completing_save: bool) -> Result<(), IngressError> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        loop {
            if !state.solver_running || (!completing_save && self.is_stopping()) {
                return Err(IngressError::Closed);
            }
            match state.ring.admit(self.now(), input) {
                Ok(Admission::Accepted(stamp)) => {
                    state.accepted(stamp.at);
                    self.ready.notify_one();
                    return Ok(());
                }
                Ok(Admission::SampleDropped) => return Err(IngressError::QueueFull),
                Err(full) => {
                    input = full.into_input();
                    state.waiting_capacity += 1;
                    state = self.capacity.wait(state).expect("admission lock poisoned");
                    state.waiting_capacity = state.waiting_capacity.saturating_sub(1);
                }
            }
        }
    }

    fn try_admit(&self, input: WorldInput) -> Result<(), IngressError> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || self.is_stopping() {
            return Err(IngressError::Closed);
        }
        match state.ring.admit(self.now(), input) {
            Ok(Admission::Accepted(stamp)) => {
                state.accepted(stamp.at);
                self.ready.notify_one();
                Ok(())
            }
            Ok(Admission::SampleDropped) | Err(_) => Err(IngressError::QueueFull),
        }
    }
}

/// The result of one accepted command submission.
#[derive(Debug)]
pub struct CommandTicket {
    reply: Receiver<Reply>,
}

impl CommandTicket {
    /// Waits until the solver applies or rejects the command.
    pub fn wait_blocking(self) -> Reply {
        self.reply.recv().unwrap_or(Err(CommandError::ShuttingDown))
    }
}

impl EngineHandle {
    /// Borrows the latest solved pose without blocking the solver. Stage needed data promptly.
    pub fn with_latest_pose<R>(&self, f: impl FnOnce(Option<&PoseFrame>) -> R) -> R {
        let pose = self.inner.pose.pin_latest();
        f(pose.as_deref().filter(|frame| frame.sequence != 0))
    }

    /// Returns the most recently published overview snapshot.
    #[must_use]
    pub fn latest_overview(&self) -> OverviewSnapshot {
        let snapshot = self.overview().1;
        (*snapshot).clone()
    }

    /// Shares immutable tracker and receiver rows, including their latest hardware reports.
    #[must_use]
    pub fn overview_snapshot(&self) -> Arc<OverviewSnapshot> {
        self.overview().1
    }

    /// Returns both the overview revision watermark and shared snapshot without cloning rows.
    #[must_use]
    pub fn overview_with_revision(&self) -> (Revision, Arc<OverviewSnapshot>) {
        self.overview()
    }

    /// Acquires one fast-overview projection lease for the UI.
    pub fn acquire_ui_fast_overview(&self) {
        let prev = self
            .inner
            .control
            .ui_fast_overview
            .fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let _guard = self
                .inner
                .control
                .admission
                .lock()
                .expect("admission lock poisoned");
            self.inner.control.ready.notify_one();
        }
    }

    /// Releases one fast-overview projection lease acquired with [`Self::acquire_ui_fast_overview`].
    pub fn release_ui_fast_overview(&self) {
        let _ = self.inner.control.ui_fast_overview.try_update(
            Ordering::Relaxed,
            Ordering::Relaxed,
            |count| Some(count.saturating_sub(1)),
        );
    }

    /// Returns the latest rich checklist evaluation details.
    #[must_use]
    pub fn checklist_snapshot(&self) -> ChecklistSnapshot {
        self.inner
            .checklist
            .lock()
            .expect("checklist lock poisoned")
            .clone()
    }

    /// Returns live VRChat OSC input, tracking-data, output, and OSCQuery status.
    #[must_use]
    pub fn vrchat_osc_status(&self) -> VrchatOscStatusSnapshot {
        const TRACKING_TIMEOUT_MS: u64 = 3_000;
        const PRESENCE_TIMEOUT_MS: u64 = 5_000;
        const OSCQUERY_FOUND_MS: u64 = 15_000;

        let persisted = self.persistent_snapshot();
        let settings = persisted.settings();
        let enabled = settings.vrchat_osc_enabled();
        let use_oscquery = matches!(
            persisted.osc_bridges()[0],
            Some(OscBridgeSettings {
                mode: OscBridgeMode::VrChat { oscquery: true },
                ..
            })
        );
        let now_ms = (self.inner.control.now().as_duration().as_millis() as u64).max(1);
        let elapsed_since =
            |stamp: u64| -> Option<u64> { (stamp != 0).then(|| now_ms.saturating_sub(stamp)) };

        let port = self.inner.vrc_osc.listening_port.load(Ordering::Relaxed);
        let input_error = self
            .inner
            .vrc_osc
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let target = self.inner.vrc_osc.effective_output();
        let discovered_targets = self.inner.vrc_osc.snapshot_discovered_targets();
        let oscquery_addr = *self
            .inner
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned");

        let last_input_elapsed_ms =
            elapsed_since(self.inner.vrc_osc.last_input_ms.load(Ordering::Relaxed));
        let last_tracking_elapsed_ms =
            elapsed_since(self.inner.vrc_osc.last_tracking_ms.load(Ordering::Relaxed));
        let last_frame_sent_elapsed_ms = elapsed_since(
            self.inner
                .vrc_osc
                .last_frame_sent_ms
                .load(Ordering::Relaxed),
        );

        let input_state = if !enabled {
            "idle"
        } else if input_error.is_some() {
            "error"
        } else if port != 0 {
            if last_input_elapsed_ms.is_some() {
                "listening"
            } else {
                "ready"
            }
        } else {
            "idle"
        };

        let tracking_data_state = if !enabled {
            VrchatOscTrackingDataState::Unknown
        } else if last_tracking_elapsed_ms.is_some_and(|ms| ms <= TRACKING_TIMEOUT_MS) {
            VrchatOscTrackingDataState::Received
        } else if last_input_elapsed_ms.is_some_and(|ms| ms <= PRESENCE_TIMEOUT_MS) {
            VrchatOscTrackingDataState::DisabledInVrchat
        } else {
            VrchatOscTrackingDataState::Unknown
        };

        let (output_state, output_address, output_port, target_source) = match (enabled, target) {
            (true, Some((addr, auto_src))) => (
                "ready",
                Some(addr.ip().to_string()),
                Some(addr.port()),
                if auto_src { "auto" } else { "manual" },
            ),
            _ => ("idle", None, None, "none"),
        };

        let oscquery_state = if !enabled {
            "disabled"
        } else if oscquery_addr.is_none() || !self.inner.vrc_osc.mdns_available() {
            "error"
        } else if use_oscquery
            && (!discovered_targets.is_empty()
                || last_input_elapsed_ms.is_some_and(|ms| ms <= OSCQUERY_FOUND_MS))
        {
            "found"
        } else {
            "searching"
        };

        VrchatOscStatusSnapshot {
            enabled,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            tracking_data_state,
            last_tracking_elapsed_ms,
            output_state,
            output_address,
            output_port,
            target_source,
            last_frame_sent_elapsed_ms,
            oscquery_state,
            oscquery_port: oscquery_addr.map(|a| a.port()),
            discovered_targets,
        }
    }

    /// Selects an active discovered VRChat OSCQuery target by instance ID.
    pub fn select_vrchat_osc_target(&self, target_id: &str) -> Result<(), String> {
        let addr = self.inner.vrc_osc.select_target(target_id)?;
        self.inner.logs.info(
            "oscquery",
            format!("Selected VRChat OSC target '{target_id}' ({addr})"),
        );
        Ok(())
    }

    /// Returns live VMC input, output, and VRM avatar offset status.
    #[must_use]
    pub fn vmc_status(&self) -> VmcStatusSnapshot {
        let persisted = self.persistent_snapshot();
        let enabled = persisted.settings().vmc_enabled();
        let now_ms = (self.inner.control.now().as_duration().as_millis() as u64).max(1);
        let elapsed_since =
            |stamp: u64| -> Option<u64> { (stamp != 0).then(|| now_ms.saturating_sub(stamp)) };

        let port = self.inner.vmc.listening_port.load(Ordering::Relaxed);
        let input_error = self
            .inner
            .vmc
            .input_error
            .lock()
            .expect("vmc input error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let output_target = *self
            .inner
            .vmc
            .output_target
            .lock()
            .expect("vmc output target lock poisoned");
        let output_error = self
            .inner
            .vmc
            .output_error
            .lock()
            .expect("vmc output error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let last_input_elapsed_ms =
            elapsed_since(self.inner.vmc.last_input_ms.load(Ordering::Relaxed));
        let last_frame_sent_elapsed_ms =
            elapsed_since(self.inner.vmc.last_frame_sent_ms.load(Ordering::Relaxed));

        let input_state = if !enabled {
            "idle"
        } else if input_error.is_some() {
            "error"
        } else if port != 0 {
            if last_input_elapsed_ms.is_some() {
                "listening"
            } else {
                "ready"
            }
        } else {
            "idle"
        };

        let (output_state, output_address, output_port) = if !enabled {
            ("idle", None, None)
        } else if output_error.is_some() {
            (
                "error",
                output_target.map(|addr| addr.ip().to_string()),
                output_target.map(|addr| addr.port()),
            )
        } else if let Some(addr) = output_target {
            ("ready", Some(addr.ip().to_string()), Some(addr.port()))
        } else {
            ("idle", None, None)
        };

        let (vrm_state, vrm_error) = match &*self
            .inner
            .vmc
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned")
        {
            bridges::VmcVrmStatus::None => ("none", None),
            bridges::VmcVrmStatus::Loaded => ("loaded", None),
            bridges::VmcVrmStatus::Error(err) => ("error", Some(err.to_string())),
        };

        VmcStatusSnapshot {
            enabled,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            output_state,
            output_address,
            output_port,
            output_error,
            last_frame_sent_elapsed_ms,
            vrm_state,
            vrm_error,
        }
    }

    #[inline]
    pub(super) fn vrc_osc(&self) -> &bridges::VrchatOscSharedState {
        &self.inner.vrc_osc
    }

    #[inline]
    pub(super) fn vrchat_osc_output(&self) -> Option<SocketAddr> {
        self.inner.vrc_osc.current_output()
    }

    #[inline]
    pub(super) fn record_vrc_osc_input(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_input(at);
    }

    #[inline]
    pub(super) fn record_vrc_osc_tracking(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_tracking(at);
    }

    #[inline]
    pub(super) fn record_vrc_osc_frame_sent(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_frame_sent(at);
    }

    #[inline]
    pub(super) fn record_vmc_input(&self, at: CaptureTime) {
        self.inner.vmc.record_input(at);
    }

    #[inline]
    pub(super) fn record_vmc_frame_sent(&self, at: CaptureTime) {
        self.inner.vmc.record_frame_sent(at);
    }

    #[inline]
    pub(super) fn record_vmc_output_error(&self, err: String) {
        self.inner.vmc.record_output_error(err);
    }

    #[inline]
    pub(super) fn clear_vmc_output_error(&self) {
        self.inner.vmc.clear_output_error();
    }

    /// Clears retained in-memory server log entries.
    pub fn clear_logs(&self) {
        self.inner.logs.clear();
    }

    #[cfg(test)]
    pub(crate) fn control(&self) -> &Arc<Control> {
        &self.inner.control
    }

    /// Returns the latest applied configuration, without waiting for the debounced disk write.
    #[must_use]
    pub fn persistent_snapshot(&self) -> PersistentSnapshot {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .clone()
    }

    /// Returns the active user profile's eye height in metres without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn user_eye_height(&self) -> f32 {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .user()
            .user_height
    }

    /// Returns whether the SteamVR driver output is enabled in the active settings profile
    /// without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn driver_enabled(&self) -> bool {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .driver_enabled()
    }

    /// Returns the current health of the standalone bindings provider companion process,
    /// kept separate from the tracker-driver `driverBindings` handshake state.
    #[must_use]
    /// Returns the monotonic generation counter bumped whenever persisted settings or profiles change.
    pub(crate) fn persisted_generation(&self) -> u64 {
        self.inner.control.persisted_gen.load(Ordering::Acquire)
    }

    /// Returns the current overview projection revision alongside its immutable snapshot.
    pub(crate) fn overview_revision_and_snapshot(&self) -> (Revision, Arc<OverviewSnapshot>) {
        let guard = self.inner.overview.lock().expect("overview lock poisoned");
        (guard.0, Arc::clone(&guard.1))
    }

    #[must_use]
    pub fn bindings_provider_health(&self) -> crate::bindings_provider::BindingsProviderHealth {
        self.inner
            .bindings_provider_health
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn bindings_provider_auto_start(&self) -> bool {
        self.inner
            .bindings_provider_auto_start
            .load(Ordering::Acquire)
    }

    pub fn set_bindings_provider_auto_start(&self, enabled: bool) {
        self.inner
            .bindings_provider_auto_start
            .store(enabled, Ordering::Release);
        self.inner
            .bindings_provider_clear_override
            .store(true, Ordering::Release);
        self.inner.control.wake_observer();
    }

    pub fn control_bindings_provider(
        &self,
        cmd: crate::bindings_provider::BindingsProviderCommand,
    ) {
        if cmd == crate::bindings_provider::BindingsProviderCommand::Disable {
            self.inner
                .bindings_provider_auto_start
                .store(false, Ordering::Release);
        }
        if let Ok(mut slot) = self.inner.bindings_provider_cmd.lock() {
            *slot = Some((cmd, None));
        }
        self.inner.control.wake_observer();
    }

    /// Sends a manual bindings provider command and waits up to `timeout` for the observer
    /// thread to apply and reconcile it.
    pub fn control_bindings_provider_and_wait(
        &self,
        cmd: crate::bindings_provider::BindingsProviderCommand,
        timeout: Duration,
    ) -> crate::bindings_provider::BindingsProviderHealth {
        if cmd == crate::bindings_provider::BindingsProviderCommand::Disable {
            self.inner
                .bindings_provider_auto_start
                .store(false, Ordering::Release);
        }
        if !self.inner.observer_running.load(Ordering::Acquire) {
            return self.bindings_provider_health();
        }
        let (tx, rx) = mpsc::sync_channel(1);
        if let Ok(mut slot) = self.inner.bindings_provider_cmd.lock() {
            *slot = Some((cmd, Some(tx)));
        }
        self.inner.control.wake_observer();
        rx.recv_timeout(timeout)
            .unwrap_or_else(|_| self.bindings_provider_health())
    }

    #[must_use]
    pub fn is_steamvr_running(&self) -> bool {
        self.inner.steamvr_running.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn steamvr_exit_generation(&self) -> u64 {
        self.inner.steamvr_exit_generation.load(Ordering::Acquire)
    }

    fn overview(&self) -> (Revision, Arc<OverviewSnapshot>) {
        let overview = self.inner.overview.lock().expect("overview lock poisoned");
        (overview.0, Arc::clone(&overview.1))
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit_command(&self, command: Command) -> Result<CommandTicket, CommandError> {
        let control = &self.inner.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || control.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        let ticket_id = state.next_ticket;
        let input = WorldInput::Command { ticket_id, command };
        let Ok(Admission::Accepted(stamp)) = state.ring.admit(control.now(), input) else {
            return Err(CommandError::Busy);
        };
        let (sender, reply) = mpsc::channel();
        self.inner
            .tickets
            .lock()
            .expect("ticket lock poisoned")
            .insert(ticket_id, sender);
        state.next_ticket = ticket_id
            .checked_add(1)
            .expect("command ticket IDs exhausted");
        state.accepted(stamp.at);
        control.ready.notify_one();
        Ok(CommandTicket { reply })
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.submit_command(command)
    }

    /// Opens a temporary pairing window for one MAC or legacy host, or any device with `None`.
    ///
    /// The window is capped at [`WIFI_DISCOVERY_WINDOW`]. This does not change the
    /// durable allowlist; use [`Command::AllowWifiDevice`] for a persistent approval.
    ///
    /// # Errors
    /// Returns [`CommandError::ShuttingDown`] if the server has stopped accepting work.
    pub fn allow_wifi_device(
        &self,
        mac_or_any: Option<&str>,
        duration: Duration,
    ) -> Result<(), CommandError> {
        let control = &self.inner.control;
        let mut access = control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        if control.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        access.grant(mac_or_any, duration);
        drop(access);
        control.unignore_wifi_device(mac_or_any);
        if let Some(id) = mac_or_any {
            control.clear_pending_wifi(id);
        }
        Ok(())
    }

    /// Returns the latest calibration jobs and tracked physical bone mask.
    #[must_use]
    pub fn calibration_status(&self) -> CalibrationStatusSnapshot {
        self.inner
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .clone()
    }

    /// Returns the cached connection health snapshot alongside the current monotonic and Unix clocks.
    #[must_use]
    pub fn connection_health_with_clock(&self) -> (ConnectionHealthSnapshot, MonoTime, u64) {
        let snapshot = self
            .inner
            .connection_health
            .lock()
            .expect("connection health lock poisoned")
            .clone();
        let now_mono = self.inner.control.now();
        let now_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        (snapshot, now_mono, now_unix_ms)
    }

    /// Returns retained server log entries in chronological order.
    #[must_use]
    pub fn logs(&self) -> Vec<LogEntry> {
        self.inner.logs.snapshot()
    }

    /// Returns a monotonic revision counter for the server log ring buffer.
    #[must_use]
    pub fn logs_revision(&self) -> u64 {
        self.inner.logs.revision()
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn log_buffer(&self) -> Arc<ServerLogBuffer> {
        Arc::clone(&self.inner.logs)
    }

    /// Records a structured log entry in the shared server buffer.
    pub fn push_log(
        &self,
        level: LogLevel,
        source: impl Into<Box<str>>,
        message: impl Into<Box<str>>,
    ) {
        self.inner.logs.push(level, source, message);
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/`.
    pub fn export_logs(&self, min_level: Option<LogLevel>) -> io::Result<PathBuf> {
        let path = self
            .inner
            .logs
            .export_to_dir(&self.inner.config_dir, min_level)?;
        self.inner
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Exports either a specific viewed log file or selected log sources (including historical and
    /// external driver/provider logs) into `<config_dir>/logs/`.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<LogLevel>,
        source_filter: Option<&str>,
        file_id: Option<&str>,
    ) -> io::Result<PathBuf> {
        let path = crate::server_logs::export_log_bundle(
            &self.inner.config_dir,
            &self.inner.logs,
            min_level,
            source_filter,
            file_id,
        )?;
        self.inner
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Evaluates VRChat IK settings against the active profile and tracked bones.
    /// Returns `None` when VRChat is not installed or unsupported on this platform.
    #[must_use]
    pub fn vrc_warnings(&self) -> Option<Vec<VrcWarningReport>> {
        let values = read_system_vrc_config()?;
        let snapshot = self.persistent_snapshot();
        let overview = self.overview_snapshot();
        // Include all assigned trackers (SteamVR/VRChat/VMC controllers + physical trackers)
        // to match upstream `vrchat/module.kt`.
        let assigned_bones_mask = overview
            .trackers
            .iter()
            .filter(|row| row.status.is_present())
            .filter_map(|row| row.assigned_bone)
            .fold(0u64, |mask, bone| mask | (1u64 << bone.index()));
        let muted = snapshot.settings().muted_vrc_warnings();
        Some(evaluate_vrc_warnings(
            &values,
            snapshot.user().user_height,
            assigned_bones_mask,
            &muted,
        ))
    }

    /// Returns the most recently observed IP address for each connected UDP tracker device.
    #[must_use]
    pub fn udp_peer_addrs(&self) -> BTreeMap<Box<str>, IpAddr> {
        self.inner
            .control
            .udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .iter()
            .map(|(id, state)| (id.clone(), state.ip))
            .collect()
    }

    /// Returns the current BVH recording status and any open/write/overflow error.
    #[must_use]
    pub fn bvh_status(&self) -> BvhRecordingStatus {
        self.inner
            .bvh_status
            .lock()
            .expect("BVH status lock poisoned")
            .clone()
    }

    /// Atomically applies an imported configuration bundle to the running engine and disk store.
    pub fn import_config(&self, payload: ImportedConfigPayload) -> HostResult<()> {
        let control = &self.inner.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || control.is_stopping() {
            return Err(CommandError::ShuttingDown.into());
        }
        let ticket_id = state.next_ticket;
        let input = WorldInput::ImportConfig {
            ticket_id,
            payload: Box::new(payload),
        };
        let Ok(Admission::Accepted(stamp)) = state.ring.admit(control.now(), input) else {
            return Err(CommandError::Busy.into());
        };
        let (sender, reply) = mpsc::channel();
        self.inner
            .tickets
            .lock()
            .expect("ticket lock poisoned")
            .insert(ticket_id, sender);
        state.next_ticket = ticket_id
            .checked_add(1)
            .expect("command ticket IDs exhausted");
        state.accepted(stamp.at);
        control.ready.notify_one();
        drop(state);
        CommandTicket { reply }
            .wait_blocking()
            .map(|_| ())
            .map_err(Into::into)
    }

    /// Returns this host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    #[must_use]
    pub fn local_ip(&self) -> Option<IpAddr> {
        let probe = |dest: &str| -> Option<IpAddr> {
            let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
            socket.connect(dest).ok()?;
            let ip = socket.local_addr().ok()?.ip();
            (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
        };
        probe("1.1.1.1:80").or_else(|| probe("10.255.255.255:1"))
    }

    /// Returns unapproved Wi-Fi tracker devices awaiting a user decision.
    #[must_use]
    pub fn pending_wifi_devices(&self) -> Vec<PendingWifiDevice> {
        let now = Instant::now();
        let access = self
            .inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        let mut pending = self
            .inner
            .control
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned");
        pending.retain(|id, (_, seen_at)| {
            now.saturating_duration_since(*seen_at) < WIFI_DISCOVERY_WINDOW
                && !access.allows(id, now)
        });
        pending.values().map(|(device, _)| device.clone()).collect()
    }

    /// Dismisses a pending unapproved Wi-Fi tracker for the remainder of the session.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.inner.control.ignore_wifi_device(id);
    }

    /// Returns the sorted settings and user profile catalog known to the engine.
    #[must_use]
    pub fn profile_catalog(&self) -> ProfileCatalog {
        self.inner
            .profile_catalog
            .lock()
            .expect("profile catalog lock poisoned")
            .clone()
    }

    /// Returns the shared firmware staging and OTA upload manager.
    #[must_use]
    pub fn firmware(&self) -> &FirmwareManager {
        &self.inner.firmware
    }

    /// Discovers OTA-eligible UDP trackers and ESP serial ports.
    #[must_use]
    pub fn firmware_targets(&self) -> Vec<FirmwareTargetInfo> {
        let overview = self.overview_snapshot();
        let peers = self.udp_peer_addrs();
        self.inner.firmware.discover_targets(&overview, &peers)
    }

    /// Queues ArduinoOTA uploads for one or more targets using a staged artifact.
    pub fn enqueue_firmware_ota(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(HostOtaObserver {
            shared: Arc::clone(&self.inner),
        });
        self.inner.firmware.enqueue_ota(
            targets,
            artifact_id,
            version,
            &overview,
            &self.inner.logs,
            observer,
        )
    }

    /// Retries a failed OTA upload job.
    pub fn retry_firmware_job(&self, job_id: &str) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(HostOtaObserver {
            shared: Arc::clone(&self.inner),
        });
        self.inner
            .firmware
            .retry(job_id, &overview, &self.inner.logs, observer)
    }

    /// Returns the active configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.inner.config_dir
    }

    /// Starts a subscriber-relative stream with the next poll delivering a full baseline.
    #[must_use]
    pub fn subscribe_overview(&self, cadence: OverviewCadence) -> OverviewSubscription {
        let fast_registered = cadence == OverviewCadence::Fast;
        if fast_registered {
            self.inner
                .control
                .fast_subscribers
                .fetch_add(1, Ordering::Relaxed);
        }
        OverviewSubscription {
            engine: self.clone(),
            coalescer: OverviewCoalescer::new(cadence),
            fast_registered,
        }
    }

    /// Takes an atomic baseline and starts reading topology transitions strictly after it.
    #[must_use]
    pub fn subscribe_topology(&self) -> (BridgeTopology, TopologySubscription) {
        let topology = self.inner.topology.lock().expect("topology lock poisoned");
        let (initial, cursor) = topology.subscribe();
        (
            initial.clone(),
            TopologySubscription {
                engine: self.clone(),
                cursor,
            },
        )
    }

    /// Returns the host's current monotonic clock in milliseconds, matching `TelemetrySample::Imu::t_ms`.
    #[must_use]
    pub fn now_ms(&self) -> f64 {
        self.inner.control.now().as_duration().as_secs_f64() * 1_000.0
    }

    /// Appends retained samples, advances the cursor, and returns the number overwritten.
    pub fn read_telemetry_ring(
        &self,
        topic: &TelemetryTopic,
        cursor: &mut u64,
        out: &mut Vec<TelemetrySample>,
    ) -> u32 {
        let rings = self
            .inner
            .telemetry
            .lock()
            .expect("telemetry lock poisoned");
        let Some(ring) = rings.get(topic) else {
            return 0;
        };
        let oldest = ring.next - ring.samples.len() as u64;
        let skipped = oldest.saturating_sub(*cursor);
        if *cursor < ring.next {
            let start = cursor.saturating_sub(oldest) as usize;
            out.extend(ring.samples.range(start..).cloned());
            *cursor = ring.next;
        }
        u32::try_from(skipped).unwrap_or(u32::MAX)
    }
}

/// An independently paced overview reader. Dropping it ends the subscription.
#[derive(Debug)]
pub struct OverviewSubscription {
    engine: EngineHandle,
    coalescer: OverviewCoalescer,
    fast_registered: bool,
}

impl OverviewSubscription {
    /// Reads changes since the last delivery, if any are due now.
    pub fn poll(&mut self) -> Option<OverviewDelta> {
        let (revision, snapshot) = self.engine.overview();
        self.coalescer
            .poll(self.engine.inner.control.now(), revision, || {
                (*snapshot).clone()
            })
    }

    /// Changes the delivery cadence without resetting the subscriber baseline.
    pub fn set_cadence(&mut self, cadence: OverviewCadence) {
        let want_fast = cadence == OverviewCadence::Fast;
        if want_fast && !self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_add(1, Ordering::Relaxed);
            self.fast_registered = true;
        } else if !want_fast && self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_sub(1, Ordering::Relaxed);
            self.fast_registered = false;
        }
        self.coalescer.set_cadence(cadence);
    }
}

impl Drop for OverviewSubscription {
    fn drop(&mut self) {
        if self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Owned event from the ordered topology log.
#[derive(Debug)]
pub enum TopologyUpdate {
    Transition(BridgeTopology),
    LagResyncRequired { missed: u64, latest: BridgeTopology },
}

/// Ordered topology changes since the associated subscription baseline.
#[derive(Debug)]
pub struct TopologySubscription {
    engine: EngineHandle,
    cursor: TopologyCursor,
}

impl TopologySubscription {
    /// Consumes one transition, or returns a replacement baseline if history was overwritten.
    pub fn poll(&mut self) -> Option<TopologyUpdate> {
        let topology = self
            .engine
            .inner
            .topology
            .lock()
            .expect("topology lock poisoned");
        match topology.read(&mut self.cursor)? {
            TopologyRead::Transition(next) => Some(TopologyUpdate::Transition(next.clone())),
            TopologyRead::LagResyncRequired { missed, latest } => {
                Some(TopologyUpdate::LagResyncRequired {
                    missed,
                    latest: latest.clone(),
                })
            }
        }
    }
}

/// Identifies one bounded telemetry stream.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TelemetryTopic {
    TrackerImu(TrackerKey),
    DongleRadio(DongleId),
    ServerLogs,
    SerialConsole(Box<str>),
    /// Unapproved handshakes from devices seeking a Wi-Fi connection.
    WifiDiscovery,
}

/// One display-oriented measurement or console line.
#[derive(Debug, Clone)]
pub enum TelemetrySample {
    Imu {
        t_ms: f64,
        accel: [f32; 3],
        euler_deg: [f32; 3],
        raw_accel: Option<[f32; 3]>,
        linear_accel: Option<[f32; 3]>,
        raw_rotation_deg: Option<[f32; 3]>,
        adjusted_rotation_deg: Option<[f32; 3]>,
    },
    Radio {
        t_ms: f64,
        rssi_dbm: i16,
        loss_pct: f32,
    },
    Line {
        t_ms: f64,
        text: Box<str>,
    },
    /// A tracker handshake rejected because no Wi-Fi pairing window was open for it.
    WifiDeviceDiscovered {
        t_ms: f64,
        mac: Option<[u8; 6]>,
        remote: SocketAddr,
    },
}

#[derive(Debug)]
struct TelemetryRing {
    samples: VecDeque<TelemetrySample>,
    next: u64,
}

/// Failure to enqueue a hardware input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngressError {
    QueueFull,
    Closed,
}

impl fmt::Display for IngressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => f.write_str("sample ingress lane is full"),
            Self::Closed => f.write_str("engine ingress closed"),
        }
    }
}

impl std::error::Error for IngressError {}

/// Hardware and pose-bridge input capability for one transport origin.
#[derive(Debug, Clone)]
pub struct IngressPort {
    inner: Arc<EngineShared>,
    origin: TransportOrigin,
}

impl EngineShared {
    fn push_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        let capacity = match topic {
            TelemetryTopic::TrackerImu(_) => IMU_TELEMETRY_CAPACITY,
            _ => TELEMETRY_CAPACITY,
        };
        let mut rings = self.telemetry.lock().expect("telemetry lock poisoned");
        let ring = rings.entry(topic).or_insert_with(|| TelemetryRing {
            samples: VecDeque::with_capacity(capacity),
            next: 0,
        });
        if ring.samples.len() == capacity {
            ring.samples.pop_front();
        }
        ring.samples.push_back(sample);
        ring.next += 1;
    }
}

impl IngressPort {
    pub(super) fn with_origin(&self, origin: TransportOrigin) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            origin,
        }
    }

    /// Captures monotonic arrival time relative to the server epoch.
    #[must_use]
    pub fn now(&self) -> CaptureTime {
        CaptureTime(self.inner.control.now())
    }

    /// Opens a session with a runtime-unique ID and this port's transport origin.
    pub fn open_session(&self) -> Result<SessionId, IngressError> {
        let id = self
            .inner
            .control
            .next_session
            .fetch_add(1, Ordering::Relaxed);
        let session = SessionId(NonZeroU64::new(id).expect("transport session IDs exhausted"));
        self.push_lifecycle(IngressEvent::SessionOpened {
            session,
            origin: self.origin,
        })?;
        Ok(session)
    }

    /// Queues a sample without waiting for space in the bounded sample lane.
    pub fn try_push_sample(
        &self,
        channel: LiveChannel,
        sample: slimevr_domain::RawSample,
    ) -> Result<(), IngressError> {
        self.inner.control.admit(
            WorldInput::Ingress(IngressEvent::Sample { channel, sample }),
            false,
        )
    }

    /// Queues a reliable event, applying backpressure rather than losing it when full.
    pub fn push_lifecycle(&self, mut event: IngressEvent) -> Result<(), IngressError> {
        if let IngressEvent::SessionOpened { origin, .. } = &mut event {
            *origin = self.origin;
        }
        self.inner.control.admit(WorldInput::Ingress(event), false)
    }

    /// Adds one measurement to the bounded, read-side telemetry history.
    pub fn publish_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        self.inner.push_telemetry(topic, sample);
    }
}

/// Startup configuration. Listener port zero requests an OS-assigned port.
#[derive(Debug, Clone)]
pub struct HostOptions {
    pub config_dir: PathBuf,
    pub udp_tracker_port: u16,
    pub solarxr_ws_port: Option<u16>,
    pub enable_desktop_ipc: bool,
    /// Discover and stream SlimeNRF USB receivers when built with HID support.
    pub enable_hid: bool,
    /// Admit unknown Wi-Fi trackers without opening a pairing window.
    pub auto_allow_unknown_udp: bool,
    /// Advertise the default VRChat OSC input using OSCQuery HTTP and mDNS.
    pub enable_oscquery: bool,
    /// Auto-start `slimevr-bindings-provider` while SteamVR is running.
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
            enable_desktop_ipc: true,
            enable_hid: true,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: false,
        }
    }
}

/// Owns all live server workers and drains them on shutdown.
#[derive(Debug)]
pub struct RunningServer {
    handle: EngineHandle,
    udp_addr: SocketAddr,
    solarxr_ws_addr: Option<SocketAddr>,
    ipc_path: Option<PathBuf>,
    workers: Vec<Worker>,
}

impl RunningServer {
    /// Loads configuration, binds enabled transports, and starts tracking.
    pub fn start(options: HostOptions) -> HostResult<Self> {
        let config_endpoint = options.config_dir.display().to_string();
        let store = ConfigStore::new(&options.config_dir);
        let snapshot = store.load().map_err(|error| {
            StartupError::new(StartupStage::ConfigLoad, &config_endpoint, error)
        })?;
        let bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut core = TrackingCore::with_snapshot(SkeletonSolver::new(bones), &snapshot);
        for (id, profile) in store
            .load_settings_profiles()
            .map_err(|error| StartupError::new(StartupStage::ConfigLoad, &config_endpoint, error))?
        {
            core.register_settings_profile(id, profile);
        }
        for (id, profile) in store
            .load_user_profiles()
            .map_err(|error| StartupError::new(StartupStage::ConfigLoad, &config_endpoint, error))?
        {
            core.register_user_profile(id, profile);
        }

        let bind_loopback_only =
            options.bind_loopback_only || std::env::var_os("SLIMEVR_BIND_LOOPBACK").is_some();
        let bind_host = if bind_loopback_only {
            "127.0.0.1"
        } else {
            "0.0.0.0"
        };
        let udp_port_pinned = options.udp_tracker_port == 0
            || options.udp_tracker_port != DEFAULT_UDP_TRACKER_PORT
            || std::env::var_os("SLIMEVR_UDP_PORT").is_some();
        let initial_udp_port = if udp_port_pinned {
            options.udp_tracker_port
        } else {
            snapshot.settings().tracker_port()
        };
        let udp_endpoint = format!("{bind_host}:{initial_udp_port}");
        let udp = udp_server::bind(initial_udp_port, bind_loopback_only).map_err(|error| {
            StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error)
        })?;
        let udp_addr = udp.local_addr().map_err(|error| {
            StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error)
        })?;
        let solarxr_ws = options
            .solarxr_ws_port
            .map(|port| {
                let ws_endpoint = format!("{bind_host}:{port}");
                bridges::bind_tcp(port, bind_loopback_only).map_err(|error| {
                    StartupError::new(StartupStage::SolarXrWsBind, ws_endpoint, error)
                })
            })
            .transpose()?;
        let solarxr_ws_addr = solarxr_ws
            .as_ref()
            .map(|ws| {
                ws.local_addr().map_err(|error| {
                    StartupError::new(
                        StartupStage::SolarXrWsBind,
                        format!("{bind_host}:{}", options.solarxr_ws_port.unwrap_or(0)),
                        error,
                    )
                })
            })
            .transpose()?;
        let ipc = options
            .enable_desktop_ipc
            .then(|| {
                let ipc_endpoint = bridges::desktop_ipc_socket_path(&options.config_dir)
                    .display()
                    .to_string();
                bridges::DesktopIpc::bind(&options.config_dir).map_err(|error| {
                    StartupError::new(StartupStage::DesktopIpcBind, ipc_endpoint, error)
                })
            })
            .transpose()?;

        let (overview, initial_checklist) = core.project_overview_and_checklist();
        let profile_catalog = core.profile_catalog();
        let logs = Arc::new(ServerLogBuffer::with_log_dir(&options.config_dir));
        logs.info(
            "runtime",
            format!(
                "{} server starting (UDP {udp_addr}, config {})",
                crate::brand::APP_NAME,
                options.config_dir.display()
            ),
        );
        logs.info(
            "config",
            format!(
                "Loaded profiles (settings: '{}', user: '{}')",
                snapshot.global().selected_settings_profile,
                snapshot.global().selected_user_profile,
            ),
        );
        if let Some(ws_addr) = solarxr_ws_addr {
            logs.info("solarxr-ws", format!("Listening on {ws_addr}"));
        }
        if let Some(ipc) = &ipc {
            logs.info(
                "desktop-ipc",
                format!("Listening on {}", ipc.path().display()),
            );
        }
        let pose = PosePool::new(PoseFrame {
            sequence: 0,
            profile_epoch: overview.profile_epoch,
            topology_revision: core.topology_log().latest().topology_revision,
            solved_at: PoseTime(MonoTime::ZERO),
            bones,
            head_position: None,
        });
        let control = Arc::new(Control {
            epoch: Instant::now(),
            stopping: AtomicBool::new(false),
            bind_loopback_only,
            udp_port_pinned,
            ui_fast_overview: AtomicUsize::new(0),
            fast_subscribers: AtomicUsize::new(0),
            next_session: AtomicU64::new(1),
            persisted_gen: AtomicU64::new(1),
            logs: Arc::clone(&logs),
            admission: Mutex::new(AdmissionState {
                ring: AdmissionRing::new(ADMISSION_CAPACITY, CONTROL_RESERVE),
                last_stamp: MonoTime::ZERO,
                next_ticket: NonZeroU64::MIN,
                waiting_capacity: 0,
                pending: false,
                solver_running: true,
                saver_running: true,
            }),
            wifi_access: Mutex::new(WifiAccess {
                auto_allow_unknown: options.auto_allow_unknown_udp,
                persisted: snapshot.clone(),
                until: BTreeMap::new(),
                any_until: None,
            }),
            udp_peers: Mutex::new(BTreeMap::new()),
            pending_wifi: Mutex::new(BTreeMap::new()),
            ignored_wifi: Mutex::new(BTreeSet::new()),
            ready: Condvar::new(),
            capacity: Condvar::new(),
            stop_mutex: Mutex::new(()),
            stop_cvar: Condvar::new(),
            observer_wake_gen: AtomicU64::new(0),
        });
        let (autobone_tx_end, autobone_rx) = mpsc::channel();
        let autobone_control = Arc::clone(&control);
        let (autobone_tx, autobone_worker) = match thread::Builder::new()
            .name("slimevr-autobone".into())
            .spawn(move || run_autobone_worker(autobone_rx, autobone_control))
        {
            Ok(worker) => {
                core.set_autobone_worker_available(true);
                (Some(autobone_tx_end), Some(worker))
            }
            Err(err) => {
                logs.warn("autobone", format!("AutoBone worker unavailable: {err}"));
                core.set_autobone_worker_available(false);
                (None, None)
            }
        };
        let calibration_status = core.calibration_status();
        let connection_health = core.connection_health();
        let handle = EngineHandle {
            inner: Arc::new(EngineShared {
                config_dir: options.config_dir.clone(),
                control: Arc::clone(&control),
                logs: Arc::clone(&logs),
                pose: pose.reader(),
                overview: Mutex::new((core.overview_revision(), Arc::new(overview))),
                checklist: Mutex::new(initial_checklist),
                calibration_status: Mutex::new(calibration_status),
                connection_health: Mutex::new(connection_health),
                profile_catalog: Mutex::new(profile_catalog),
                topology: Mutex::new(BridgeTopologyLog::new(
                    TOPOLOGY_CAPACITY,
                    core.topology_log().latest().clone(),
                )),
                telemetry: Mutex::new(BTreeMap::new()),
                tickets: Mutex::new(BTreeMap::new()),
                oscquery_addr: Mutex::new(None),
                vrc_osc: bridges::VrchatOscSharedState::default(),
                vmc: bridges::VmcSharedState::default(),
                firmware: FirmwareManager::default(),
                bvh_status: Arc::new(Mutex::new(BvhRecordingStatus::default())),
                bindings_provider_health: Arc::new(std::sync::RwLock::new(
                    crate::bindings_provider::BindingsProviderHealth::default(),
                )),
                bindings_provider_auto_start: AtomicBool::new(options.bindings_provider_auto_start),
                bindings_provider_cmd: Mutex::new(None),
                bindings_provider_clear_override: AtomicBool::new(false),
                observer_running: AtomicBool::new(false),
                steamvr_running: AtomicBool::new(false),
                steamvr_exit_generation: AtomicU64::new(0),
                autobone_tx: Mutex::new(autobone_tx),
                autobone_active: Mutex::new(None),
            }),
        };
        let enable_hid = cfg!(feature = "hid") && options.enable_hid;
        let mut server = Self {
            handle,
            udp_addr,
            solarxr_ws_addr,
            ipc_path: ipc.as_ref().map(|ipc| ipc.path().to_owned()),
            workers: Vec::with_capacity(9 + usize::from(enable_hid)),
        };
        if let Some(worker) = autobone_worker {
            server.workers.push(worker);
        }
        let (saves, jobs) = save_queue();
        let (forget_wifi, forgotten_devices) = mpsc::channel();
        let (bridge_changed, bridge_changes) = mpsc::sync_channel(1);
        let bvh_control = Arc::clone(&control);
        let on_bvh_stopped: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            let _ = bvh_control.admit(
                WorldInput::Command {
                    ticket_id: NonZeroU64::MAX,
                    command: Command::StopBvhRecording,
                },
                false,
            );
        });
        let (bvh, recorder) = bridges::recording_queue(
            Arc::clone(&logs),
            Arc::clone(&server.handle.inner.bvh_status),
            on_bvh_stopped,
        );
        let solver = SolverSink {
            inner: Arc::clone(&server.handle.inner),
            pose,
            saves: Some(saves),
            forget_wifi,
            bridge_changed,
            bvh,
            pending_replies: Vec::new(),
        };
        let save_control = Arc::clone(&control);
        server.spawn("slimevr-config", move || {
            run_saver(store, jobs, save_control)
        })?;
        server.spawn("slimevr-solver", move || run_solver(core, solver))?;
        server.spawn("slimevr-bvh", move || recorder.run().map_err(Into::into))?;
        let udp_ingress = server.mint_ingress(TransportOrigin::Udp);
        let udp_control = Arc::clone(&control);
        server.spawn("slimevr-udp", move || {
            udp_server::run(udp, udp_ingress, &udp_control, forgotten_devices).map_err(Into::into)
        })?;
        let driver_registry = Arc::new(crate::solarxr_rpc::DriverRegistry::new());
        if let Some(ipc) = ipc {
            let control = Arc::clone(&server.handle.inner.control);
            let engine = server.handle();
            let driver_ingress = server.mint_ingress(TransportOrigin::Driver);
            let driver_registry = Arc::clone(&driver_registry);
            server.spawn("slimevr-ipc", move || {
                ipc.run(&control, &engine, driver_ingress, driver_registry)
                    .map_err(Into::into)
            })?;
        }
        if let Some(ws) = solarxr_ws {
            let control = Arc::clone(&control);
            let engine = server.handle();
            let driver_ingress = server.mint_ingress(TransportOrigin::Driver);
            let driver_registry = Arc::clone(&driver_registry);
            server.spawn("slimevr-solarxr-ws", move || {
                solarxr_ws::run(ws, &control, &engine, driver_ingress, driver_registry)
                    .map_err(Into::into)
            })?;
        }
        let mut supervisor = BridgeSupervisor {
            engine: server.handle(),
            force_oscquery: options.enable_oscquery,
            previous: None,
            active: [None, None],
        };
        supervisor.apply(snapshot);
        server.spawn("slimevr-osc-supervisor", move || {
            while bridge_changes.recv().is_ok() && !supervisor.engine.inner.control.is_stopping() {
                supervisor.apply(supervisor.engine.persistent_snapshot());
            }
            Ok(())
        })?;
        #[cfg(feature = "hid")]
        if enable_hid {
            let ingress = server.mint_ingress(TransportOrigin::HidLegacy);
            let control = Arc::clone(&control);
            server.spawn("slimevr-hid-watcher", move || {
                crate::hid_hardware::run_hid_watcher(ingress, control);
                Ok(())
            })?;
        }
        if options.enable_desktop_ipc
            && std::env::var_os("SLIMEVR_DISABLE_HOST_CHECKLIST").is_none()
        {
            let engine = server.handle();
            let control = Arc::clone(&control);
            let ipc_path = server.ipc_path().map(Path::to_path_buf);
            let resources_dir = options.config_dir.join("bindings-provider");
            server.spawn("slimevr-env", move || {
                run_host_checklist_observer(&engine, &control, ipc_path, resources_dir);
                Ok(())
            })?;
        }
        Ok(server)
    }

    /// A read and command handle that may outlive the running server.
    #[must_use]
    pub fn handle(&self) -> EngineHandle {
        self.handle.clone()
    }

    /// Grants a driver or bidirectional bridge permission to submit samples and lifecycle events.
    #[must_use]
    pub fn mint_ingress(&self, origin: TransportOrigin) -> IngressPort {
        IngressPort {
            inner: Arc::clone(&self.handle.inner),
            origin,
        }
    }

    /// Returns the listener address, including the selected port when configured with zero.
    #[must_use]
    pub const fn udp_local_addr(&self) -> SocketAddr {
        self.udp_addr
    }

    /// Returns the SolarXR WebSocket listener address when enabled.
    #[must_use]
    pub const fn solarxr_ws_addr(&self) -> Option<SocketAddr> {
        self.solarxr_ws_addr
    }

    /// Returns the OSCQuery HTTP listener address when enabled.
    #[must_use]
    pub fn oscquery_addr(&self) -> Option<SocketAddr> {
        *self
            .handle
            .inner
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned")
    }

    /// The bound `SlimeVRRpc` path, when desktop IPC is enabled.
    #[must_use]
    pub fn ipc_path(&self) -> Option<&Path> {
        self.ipc_path.as_deref()
    }

    /// Adds a VRChat input listener and pose sender. Returns the bound input address.
    pub fn start_vrchat_osc(
        &mut self,
        input: SocketAddr,
        output: SocketAddr,
    ) -> HostResult<SocketAddr> {
        self.start_pose_bridge(OscBridgeMode::VrChat { oscquery: false }, input, output)
    }

    /// Adds a VMC input listener and pose sender. Returns the bound input address.
    pub fn start_vmc(&mut self, input: SocketAddr, output: SocketAddr) -> HostResult<SocketAddr> {
        self.start_pose_bridge(
            OscBridgeMode::Vmc {
                mirror_tracking: false,
                fixed_hip_height: None,
            },
            input,
            output,
        )
    }

    fn start_pose_bridge(
        &mut self,
        protocol: OscBridgeMode,
        input: SocketAddr,
        output: SocketAddr,
    ) -> HostResult<SocketAddr> {
        let vrm = match protocol {
            OscBridgeMode::Vmc { .. } => {
                let (offsets, status) = parse_vrm_offsets(
                    self.handle.persistent_snapshot().settings().vmc_vrm_json(),
                    &self.handle.inner.logs,
                );
                self.handle.inner.vmc.set_vrm_status(status);
                offsets
            }
            OscBridgeMode::VrChat { .. } => None,
        };
        let bridge = bridges::PoseBridge::bind(protocol, input, output, vrm)?;
        let local_addr = bridge.local_addr()?;
        let handle = self.handle();
        let ingress = self.mint_ingress(bridges::pose_origin(protocol));
        self.spawn(bridges::pose_thread_name(protocol), move || {
            let control = &handle.inner.control;
            bridge
                .run(&handle, ingress, control, &control.stopping)
                .map_err(Into::into)
        })?;
        Ok(local_addr)
    }

    /// Stops admission, completes accepted commands, and joins all workers after flushing output.
    pub fn shutdown(mut self) -> HostResult<()> {
        self.stop()
    }

    fn spawn(
        &mut self,
        name: &str,
        work: impl FnOnce() -> HostResult<()> + Send + 'static,
    ) -> io::Result<()> {
        self.workers
            .push(thread::Builder::new().name(name.into()).spawn(work)?);
        Ok(())
    }

    fn stop(&mut self) -> HostResult<()> {
        if self.workers.is_empty() {
            return Ok(());
        }
        self.handle.inner.logs.info(
            "runtime",
            format!("{} server stopping", crate::brand::APP_NAME),
        );
        self.handle.inner.firmware.mark_stopping();
        self.handle.inner.control.stop();
        if let Some((_, cancel)) = self
            .handle
            .inner
            .autobone_active
            .lock()
            .expect("autobone active lock poisoned")
            .take()
        {
            cancel.store(true, Ordering::Release);
        }
        if let Some(tx) = self
            .handle
            .inner
            .autobone_tx
            .lock()
            .expect("autobone tx lock poisoned")
            .take()
        {
            let _ = tx.send(AutoBoneWorkerMsg::Shutdown);
        }
        let mut result = Ok(());
        for worker in self.workers.drain(..) {
            let name = worker
                .thread()
                .name()
                .unwrap_or("slimevr worker")
                .to_owned();
            let status = worker
                .join()
                .unwrap_or_else(|_| Err(io::Error::other(format!("{name} panicked")).into()));
            if result.is_ok() {
                result = status;
            }
        }
        self.handle.inner.firmware.shutdown();
        result
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

struct BridgeSupervisor {
    engine: EngineHandle,
    force_oscquery: bool,
    previous: Option<PersistentSnapshot>,
    active: [Option<BridgeWorkers>; 2],
}

fn desired_bridges(
    snapshot: &PersistentSnapshot,
    force_oscquery: bool,
) -> [Option<OscBridgeSettings<'_>>; 2] {
    let mut desired = snapshot.osc_bridges();
    if force_oscquery {
        let mode = OscBridgeMode::VrChat { oscquery: true };
        desired[0]
            .get_or_insert(OscBridgeSettings {
                mode,
                address: "127.0.0.1",
                port_in: Some(vrchat::DEFAULT_INPUT_PORT),
                port_out: Some(vrchat::DEFAULT_OUTPUT_PORT),
            })
            .mode = mode;
    }
    desired
}

fn parse_vrm_offsets(
    raw: Option<&str>,
    logs: &ServerLogBuffer,
) -> (Option<Arc<VrmOffsets>>, bridges::VmcVrmStatus) {
    let Some(json) = raw.map(str::trim).filter(|json| !json.is_empty()) else {
        return (None, bridges::VmcVrmStatus::None);
    };
    match VrmOffsets::from_json(json) {
        Ok(offsets) => (Some(Arc::new(offsets)), bridges::VmcVrmStatus::Loaded),
        Err(error) => {
            let msg = error.to_string();
            logs.warn(
                "vmc",
                format!("Failed to parse configured VRM avatar JSON: {msg}"),
            );
            (None, bridges::VmcVrmStatus::Error(msg.into_boxed_str()))
        }
    }
}

impl BridgeSupervisor {
    fn apply(&mut self, snapshot: PersistentSnapshot) {
        let previous_vrm = self
            .previous
            .as_ref()
            .and_then(|s| s.settings().vmc_vrm_json());
        let next_vrm = snapshot.settings().vmc_vrm_json();
        let vrm_changed = previous_vrm != next_vrm;

        let previous = self
            .previous
            .as_ref()
            .map_or([None; 2], |s| desired_bridges(s, self.force_oscquery));
        let next = desired_bridges(&snapshot, self.force_oscquery);
        // Release both old listeners first: a profile switch can swap their ports.
        for index in 0..2 {
            let changed = next[index] != previous[index] || (index == 1 && vrm_changed);
            if changed {
                self.active[index] = None;
                if index == 0 {
                    *self
                        .engine
                        .inner
                        .oscquery_addr
                        .lock()
                        .expect("OSCQuery address lock poisoned") = None;
                    self.engine.inner.vrc_osc.reset();
                } else {
                    self.engine.inner.vmc.reset();
                }
            }
        }
        for (index, settings) in next.into_iter().enumerate() {
            let changed = settings != previous[index] || (index == 1 && vrm_changed);
            if changed && let Some(settings) = settings {
                let vrm = if index == 1 {
                    let (offsets, status) = parse_vrm_offsets(next_vrm, &self.engine.inner.logs);
                    self.engine.inner.vmc.set_vrm_status(status);
                    offsets
                } else {
                    None
                };
                match BridgeWorkers::start(&self.engine, settings, vrm) {
                    Ok(workers) => {
                        self.engine.inner.logs.info(
                            bridges::pose_thread_name(settings.mode),
                            format!(
                                "Started bridge ({}:{} in:{:?})",
                                settings.address,
                                settings.port_out.unwrap_or_default(),
                                settings.port_in
                            ),
                        );
                        self.active[index] = Some(workers);
                    }
                    Err(error) => {
                        if index == 0 {
                            self.engine.inner.vrc_osc.set_bind_error(error.to_string());
                        } else {
                            self.engine.inner.vmc.set_bind_error(error.to_string());
                        }
                        self.engine.inner.logs.warn(
                            bridges::pose_thread_name(settings.mode),
                            format!("Bridge unavailable ({settings:?}): {error}"),
                        );
                    }
                }
            }
        }
        self.previous = Some(snapshot);
    }
}

#[derive(Default)]
struct BridgeWorkers {
    stop: Arc<AtomicBool>,
    logs: Option<Arc<ServerLogBuffer>>,
    pose: Option<JoinHandle<()>>,
    query: Option<JoinHandle<()>>,
}

impl BridgeWorkers {
    fn start(
        engine: &EngineHandle,
        settings: OscBridgeSettings<'_>,
        vrm: Option<Arc<VrmOffsets>>,
    ) -> io::Result<Self> {
        let mode = settings.mode;
        let (Some(port_in), Some(port_out)) = (settings.port_in, settings.port_out) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid OSC port",
            ));
        };
        let mut addresses = (settings.address, port_out).to_socket_addrs()?;
        let first = addresses
            .next()
            .ok_or_else(|| io::Error::other("OSC destination did not resolve"))?;
        // Prefer IPv4 for dual-stack hostnames, as the conventional OSC listeners use IPv4.
        let output = if first.is_ipv6() {
            addresses.find(SocketAddr::is_ipv4).unwrap_or(first)
        } else {
            first
        };
        let loopback = engine.inner.control.bind_loopback_only;
        let input = if output.is_ipv4() {
            let host = if loopback {
                Ipv4Addr::LOCALHOST
            } else {
                Ipv4Addr::UNSPECIFIED
            };
            (host, port_in).into()
        } else {
            let host = if loopback {
                Ipv6Addr::LOCALHOST
            } else {
                Ipv6Addr::UNSPECIFIED
            };
            (host, port_in).into()
        };
        let bridge = bridges::PoseBridge::bind(mode, input, output, vrm)?;
        let bound_in = bridge.local_addr()?.port();
        let is_vrchat = matches!(mode, OscBridgeMode::VrChat { .. });
        let is_auto_oscquery = matches!(mode, OscBridgeMode::VrChat { oscquery: true });
        let http = is_vrchat
            .then(|| {
                oscquery_http::OscQuery::bind(
                    bound_in,
                    loopback,
                    is_auto_oscquery,
                    &engine.inner.logs,
                )
            })
            .transpose()?;
        if is_vrchat {
            engine
                .inner
                .vrc_osc
                .set_started(bound_in, output, is_auto_oscquery);
            engine.inner.vrc_osc.set_mdns_available(
                http.as_ref()
                    .is_some_and(oscquery_http::OscQuery::mdns_available),
            );
        } else if matches!(mode, OscBridgeMode::Vmc { .. }) {
            engine.inner.vmc.set_started(bound_in, output);
        }
        let mut group = Self {
            stop: Arc::new(AtomicBool::new(false)),
            logs: Some(Arc::clone(&engine.inner.logs)),
            pose: None,
            query: None,
        };
        let handle = engine.clone();
        let ingress = IngressPort {
            inner: Arc::clone(&engine.inner),
            origin: bridges::pose_origin(mode),
        };
        let logs = Arc::clone(&engine.inner.logs);
        group.pose = Some(
            group.spawn(bridges::pose_thread_name(mode), logs, move |stop| {
                bridge.run(&handle, ingress, &handle.inner.control, stop)
            })?,
        );
        if let Some(http) = http {
            let address = http.local_addr()?;
            let handle = engine.clone();
            let logs = Arc::clone(&engine.inner.logs);
            group.query = Some(group.spawn("slimevr-oscquery", logs, move |stop| {
                http.run(&handle, &handle.inner.control, stop)
            })?);
            *engine
                .inner
                .oscquery_addr
                .lock()
                .expect("OSCQuery address lock poisoned") = Some(address);
        }
        Ok(group)
    }

    fn spawn(
        &self,
        name: &'static str,
        logs: Arc<ServerLogBuffer>,
        work: impl FnOnce(&AtomicBool) -> io::Result<()> + Send + 'static,
    ) -> io::Result<JoinHandle<()>> {
        let stop = Arc::clone(&self.stop);
        thread::Builder::new().name(name.into()).spawn(move || {
            if let Err(error) = work(&stop) {
                logs.warn(name, format!("Bridge worker stopped: {error}"));
            }
        })
    }
}

impl Drop for BridgeWorkers {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for worker in [self.pose.take(), self.query.take()].into_iter().flatten() {
            if worker.join().is_err() {
                if let Some(logs) = &self.logs {
                    logs.error("osc", "OSC bridge worker panicked");
                } else {
                    eprintln!("OSC bridge worker panicked");
                }
            }
        }
    }
}

struct HostOtaObserver {
    shared: Arc<EngineShared>,
}

impl OtaDeviceObserver for HostOtaObserver {
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64> {
        let peers = self
            .shared
            .control
            .udp_peers
            .lock()
            .expect("UDP peer map poisoned");
        peers
            .get(device_id)
            .or_else(|| {
                peers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(device_id))
                    .map(|(_, state)| state)
            })
            .map(|state| state.handshake_seq)
    }

    fn device_online(&self, device_id: &str) -> bool {
        let overview = self.shared.overview.lock().expect("overview lock poisoned");
        overview.1.trackers.iter().any(|row| {
            row.status.is_present()
                && matches!(
                    &row.identity,
                    TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                        device_mac_or_host,
                        ..
                    }) if device_mac_or_host.eq_ignore_ascii_case(device_id)
                )
        })
    }
}

enum SaveJob {
    Snapshot(PersistentSnapshot),
    EditProfile {
        ticket_id: NonZeroU64,
        op: ProfileEditOp,
    },
    ImportConfig {
        ticket_id: NonZeroU64,
        snapshot: Box<PersistentSnapshot>,
        extra_settings_profiles: BTreeMap<String, SettingsProfile>,
        extra_user_profiles: BTreeMap<String, UserProfile>,
    },
}

struct SaveQueueInner {
    jobs: VecDeque<SaveJob>,
    closed: bool,
}

struct SaveQueue {
    state: Mutex<SaveQueueInner>,
    ready: Condvar,
}

struct SaveSender(Arc<SaveQueue>);

struct SaveReceiver(Arc<SaveQueue>);

fn save_queue() -> (SaveSender, SaveReceiver) {
    let queue = Arc::new(SaveQueue {
        state: Mutex::new(SaveQueueInner {
            jobs: VecDeque::new(),
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (SaveSender(Arc::clone(&queue)), SaveReceiver(queue))
}

impl SaveSender {
    fn send(&self, job: SaveJob) -> Result<(), ()> {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        if state.closed {
            return Err(());
        }
        if let SaveJob::Snapshot(newer) = job {
            if let Some(SaveJob::Snapshot(older)) = state.jobs.back_mut()
                && newer.global().selected_settings_profile
                    == older.global().selected_settings_profile
                && newer.global().selected_user_profile == older.global().selected_user_profile
            {
                *older = newer;
                self.0.ready.notify_one();
                return Ok(());
            }
            state.jobs.push_back(SaveJob::Snapshot(newer));
        } else {
            state.jobs.push_back(job);
        }
        self.0.ready.notify_one();
        Ok(())
    }
}

impl Drop for SaveSender {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        state.closed = true;
        self.0.ready.notify_all();
    }
}

impl SaveReceiver {
    fn recv(&self) -> Option<SaveJob> {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        loop {
            if let Some(job) = state.jobs.pop_front() {
                return Some(job);
            }
            if state.closed {
                return None;
            }
            state = self.0.ready.wait(state).expect("save queue lock poisoned");
        }
    }

    fn recv_timeout(&self, timeout: Duration) -> Option<SaveJob> {
        let deadline = Instant::now() + timeout;
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        loop {
            if let Some(job) = state.jobs.pop_front() {
                return Some(job);
            }
            if state.closed {
                return None;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return None;
            }
            let (next, wait_res) = self
                .0
                .ready
                .wait_timeout(state, remaining)
                .expect("save queue lock poisoned");
            state = next;
            if wait_res.timed_out() {
                return state.jobs.pop_front();
            }
        }
    }
}

struct SolverSink {
    inner: Arc<EngineShared>,
    pose: PosePool,
    saves: Option<SaveSender>,
    forget_wifi: Sender<Box<str>>,
    bridge_changed: SyncSender<()>,
    bvh: bridges::RecordingSink,
    pending_replies: Vec<(NonZeroU64, Reply)>,
}

impl SolverSink {
    fn flush_replies(&mut self) {
        if self.pending_replies.is_empty() {
            return;
        }
        let mut tickets = self.inner.tickets.lock().expect("ticket lock poisoned");
        for (ticket_id, result) in self.pending_replies.drain(..) {
            if let Some(sender) = tickets.remove(&ticket_id) {
                let _ = sender.send(result);
            }
        }
    }

    fn sync_persisted(&self, snapshot: PersistentSnapshot) {
        let mut access = self
            .inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        access.persisted = snapshot;
        self.inner
            .control
            .persisted_gen
            .fetch_add(1, Ordering::Release);
        let now = Instant::now();
        self.inner
            .control
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|id, _| !access.allows(id, now));
        self.inner
            .control
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .retain(|id| !access.allows(id, now));
        drop(access);
        let _ = self.bridge_changed.try_send(());
    }
}

impl EngineSink for SolverSink {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.pose.publish(frame);
    }

    fn on_bvh_start(
        &mut self,
        path: &Path,
        proportions: SkeletonProportions,
    ) -> Result<(), &'static str> {
        self.bvh
            .start(path.to_path_buf(), proportions)
            .map(|_| ())
            .map_err(|err| {
                self.inner
                    .logs
                    .error("bvh", format!("Failed to start BVH recording: {err}"));
                "failed to open BVH output file"
            })
    }

    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.frame(frame);
    }

    fn on_tracker_imu(&mut self, sample: slimevr_engine::TrackerImuSample) {
        let t_ms = sample.captured_at.0.as_duration().as_secs_f64() * 1_000.0;
        self.inner.push_telemetry(
            TelemetryTopic::TrackerImu(sample.key),
            TelemetrySample::Imu {
                t_ms,
                accel: sample.raw_accel_mps2.unwrap_or([0.0; 3]),
                euler_deg: sample
                    .adjusted_rotation_deg
                    .or(sample.raw_rotation_deg)
                    .unwrap_or([0.0; 3]),
                raw_accel: sample.raw_accel_mps2,
                linear_accel: sample.linear_accel_mps2,
                raw_rotation_deg: sample.raw_rotation_deg,
                adjusted_rotation_deg: sample.adjusted_rotation_deg,
            },
        );
    }

    fn on_effect(&mut self, effect: EngineEffect) {
        match effect {
            EngineEffect::CommandReply { ticket_id, result } => {
                self.pending_replies.push((ticket_id, result));
            }
            EngineEffect::ScheduleSave { snapshot, .. } => {
                self.sync_persisted(snapshot.clone());
                if let Some(saves) = &self.saves {
                    let _ = saves.send(SaveJob::Snapshot(snapshot));
                }
            }
            EngineEffect::PersistentSynced { snapshot } => {
                self.sync_persisted(*snapshot);
            }
            EngineEffect::EditProfile { ticket_id, op } => {
                let job = SaveJob::EditProfile { ticket_id, op };
                if !self
                    .saves
                    .as_ref()
                    .is_some_and(|saves| saves.send(job).is_ok())
                {
                    self.on_effect(EngineEffect::CommandReply {
                        ticket_id,
                        result: Err(CommandError::ShuttingDown),
                    });
                }
            }
            EngineEffect::ImportConfig {
                ticket_id,
                snapshot,
                extra_settings_profiles,
                extra_user_profiles,
            } => {
                let job = SaveJob::ImportConfig {
                    ticket_id,
                    snapshot,
                    extra_settings_profiles,
                    extra_user_profiles,
                };
                if !self
                    .saves
                    .as_ref()
                    .is_some_and(|saves| saves.send(job).is_ok())
                {
                    self.on_effect(EngineEffect::CommandReply {
                        ticket_id,
                        result: Err(CommandError::ShuttingDown),
                    });
                }
            }
            EngineEffect::WifiDeviceForgotten { mac_or_host } => {
                self.inner
                    .control
                    .wifi_access
                    .lock()
                    .expect("Wi-Fi access lock poisoned")
                    .until
                    .retain(|id, _| !id.eq_ignore_ascii_case(&mac_or_host));
                let _ = self.forget_wifi.send(mac_or_host);
            }
            EngineEffect::TopologyChanged(topology) => self
                .inner
                .topology
                .lock()
                .expect("topology lock poisoned")
                .publish(topology),
            EngineEffect::BvhRecordingStarted { .. } => {}
            EngineEffect::BvhRecordingStopped => self.bvh.stop(),
            EngineEffect::StartAutoBoneJob {
                job,
                epoch,
                recording,
                options,
            } => {
                let cancel = Arc::new(AtomicBool::new(false));
                {
                    let mut active = self
                        .inner
                        .autobone_active
                        .lock()
                        .expect("autobone active lock poisoned");
                    if let Some((_, prev_cancel)) = active.take() {
                        prev_cancel.store(true, Ordering::Release);
                    }
                    *active = Some((job, Arc::clone(&cancel)));
                }
                let sent = {
                    let tx_guard = self
                        .inner
                        .autobone_tx
                        .lock()
                        .expect("autobone tx lock poisoned");
                    tx_guard.as_ref().is_some_and(|tx| {
                        tx.send(AutoBoneWorkerMsg::Run {
                            job,
                            epoch,
                            recording,
                            options,
                            cancel,
                        })
                        .is_ok()
                    })
                };
                if !sent {
                    let _ = self.inner.control.try_admit(WorldInput::AsyncCompleted(
                        AsyncOutcome::AutoBoneFinished {
                            job,
                            epoch,
                            result: Err(AutoBoneFailure::WorkerFailed),
                        },
                    ));
                }
            }
            EngineEffect::CancelAutoBoneJob { job } => {
                let active = self
                    .inner
                    .autobone_active
                    .lock()
                    .expect("autobone active lock poisoned");
                if let Some((active_job, cancel)) = active.as_ref()
                    && *active_job == job
                {
                    cancel.store(true, Ordering::Release);
                }
            }
            _ => {}
        }
    }
}

struct SolverExit(Arc<EngineShared>);

impl Drop for SolverExit {
    fn drop(&mut self) {
        let control = &self.0.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        state.solver_running = false;
        self.0.tickets.lock().expect("ticket lock poisoned").clear();
        control.capacity.notify_all();
    }
}

fn format_tracker_label(row: &TrackerSummary) -> String {
    match &row.identity {
        TrackerIdentity::Persistent(id) => id.to_string(),
        TrackerIdentity::Ephemeral { name, .. } => name.to_string(),
    }
}

fn log_overview_lifecycle(
    logs: &ServerLogBuffer,
    prev_trackers: &mut BTreeMap<TrackerKey, TrackerStatus>,
    last_reset_seq: &mut Option<u64>,
    last_settings_profile: &mut Box<str>,
    last_user_profile: &mut Box<str>,
    snapshot: &OverviewSnapshot,
) {
    prev_trackers.retain(|k, _| snapshot.trackers.iter().any(|r| r.key == *k));
    for row in &snapshot.trackers {
        let old = prev_trackers.insert(row.key, row.status);
        match (old, row.status) {
            (
                None
                | Some(
                    TrackerStatus::Disconnected
                    | TrackerStatus::Error
                    | TrackerStatus::Busy
                    | TrackerStatus::Occluded,
                ),
                TrackerStatus::Active(ActiveStatus::Ok),
            ) => {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} active"));
            }
            (Some(old_status), TrackerStatus::Active(ActiveStatus::TimedOut))
                if old_status != TrackerStatus::Active(ActiveStatus::TimedOut) =>
            {
                let label = format_tracker_label(row);
                logs.warn("tracker", format!("Tracker {label} timed out"));
            }
            (Some(TrackerStatus::Active(_)), TrackerStatus::Disconnected) => {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} disconnected"));
            }
            (Some(old_status), TrackerStatus::Error) if old_status != TrackerStatus::Error => {
                let label = format_tracker_label(row);
                logs.warn("tracker", format!("Tracker {label} entered error state"));
            }
            _ => {}
        }
    }

    if let Some(reset) = snapshot.last_reset
        && Some(reset.seq) != *last_reset_seq
    {
        *last_reset_seq = Some(reset.seq);
        let kind_label = match reset.kind {
            ResetFeedbackKind::Full => "full",
            ResetFeedbackKind::Yaw => "yaw",
            ResetFeedbackKind::Mounting => "mounting",
        };
        logs.info("reset", format!("Applied {kind_label} reset"));
    }

    if &snapshot.active_settings_profile != last_settings_profile {
        *last_settings_profile = snapshot.active_settings_profile.clone();
        logs.info(
            "config",
            format!(
                "Switched settings profile to '{}'",
                snapshot.active_settings_profile
            ),
        );
    }
    if &snapshot.active_user_profile != last_user_profile {
        *last_user_profile = snapshot.active_user_profile.clone();
        logs.info(
            "config",
            format!(
                "Switched user profile to '{}'",
                snapshot.active_user_profile
            ),
        );
    }
}

fn run_autobone_job_safely(
    work: impl FnOnce() -> Result<AutoBoneResult, AutoBoneFailure>,
) -> Result<Box<AutoBoneResult>, AutoBoneFailure> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
        Ok(Ok(res)) => Ok(Box::new(res)),
        Ok(Err(err)) => Err(err),
        Err(_) => Err(AutoBoneFailure::WorkerFailed),
    }
}

fn run_autobone_worker(rx: Receiver<AutoBoneWorkerMsg>, control: Arc<Control>) -> HostResult<()> {
    while let Ok(msg) = rx.recv() {
        match msg {
            AutoBoneWorkerMsg::Shutdown => break,
            AutoBoneWorkerMsg::Run {
                job,
                epoch,
                recording,
                options,
                cancel,
            } => {
                let result = run_autobone_job_safely(|| {
                    run_autobone(&recording, options, &cancel, &mut |progress| {
                        let _ = control.try_admit(WorldInput::AsyncCompleted(
                            AsyncOutcome::AutoBoneProgress { job, progress },
                        ));
                    })
                });
                if control
                    .admit(
                        WorldInput::AsyncCompleted(AsyncOutcome::AutoBoneFinished {
                            job,
                            epoch,
                            result,
                        }),
                        false,
                    )
                    .is_err()
                {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn run_solver(mut core: TrackingCore, mut sink: SolverSink) -> HostResult<()> {
    let _exit = SolverExit(Arc::clone(&sink.inner));
    let inner = Arc::clone(&sink.inner);
    let control = &inner.control;
    let mut events = Vec::with_capacity(ADMISSION_CAPACITY);
    let mut wake_at = MonoTime::ZERO;
    let mut overview_due = MonoTime::ZERO;
    let mut overview_revision = core.overview_revision();
    let mut last_urgent_revision = core.urgent_overview_revision();
    let mut last_cal_rev = core.calibration_status_revision();
    let mut last_health_rev = core.connection_health_revision();
    let (mut prev_trackers, mut last_reset_seq, mut last_settings_profile, mut last_user_profile) = {
        let initial = inner.overview.lock().expect("overview lock poisoned");
        let trackers = initial
            .1
            .trackers
            .iter()
            .map(|row| (row.key, row.status))
            .collect::<BTreeMap<_, _>>();
        (
            trackers,
            initial.1.last_reset.map(|r| r.seq),
            initial.1.active_settings_profile.clone(),
            initial.1.active_user_profile.clone(),
        )
    };
    loop {
        let (horizon, stopping, saver_running) = {
            let mut state = control.admission.lock().expect("admission lock poisoned");
            while !state.pending
                && (!control.is_stopping() || (sink.saves.is_none() && state.saver_running))
                && let Some(delay) = wake_at
                    .checked_since(control.now())
                    .filter(|delay| !delay.is_zero())
            {
                (state, _) = control
                    .ready
                    .wait_timeout(state, delay)
                    .expect("admission lock poisoned");
            }
            let raw_horizon = control.now().max(state.last_stamp);
            let horizon = if state.pending {
                raw_horizon
            } else {
                core.snap_timer_horizon(raw_horizon).max(state.last_stamp)
            };
            state.ring.seal_into(horizon, &mut events);
            if std::mem::take(&mut state.pending) && state.waiting_capacity > 0 {
                control.capacity.notify_all();
            }
            (horizon, control.is_stopping(), state.saver_running)
        };
        core.advance(
            SealedAdvance {
                horizon,
                events: &events,
            },
            &mut sink,
        );
        let cal_rev = core.calibration_status_revision();
        if cal_rev != last_cal_rev {
            last_cal_rev = cal_rev;
            let calibration = core.calibration_status();
            let mut slot = inner
                .calibration_status
                .lock()
                .expect("calibration status lock poisoned");
            if *slot != calibration {
                *slot = calibration;
            }
        }
        let health_rev = core.connection_health_revision();
        if health_rev != last_health_rev {
            last_health_rev = health_rev;
            let health = core.connection_health();
            *inner
                .connection_health
                .lock()
                .expect("connection health lock poisoned") = health;
        }
        wake_at = core.next_deadline();
        let urgent = core.urgent_overview_revision();
        if urgent != last_urgent_revision {
            *inner
                .profile_catalog
                .lock()
                .expect("profile catalog lock poisoned") = core.profile_catalog();
        }
        let revision = core.overview_revision();
        if revision != overview_revision {
            let interval = if control.is_fast_overview() {
                OverviewCadence::Fast.interval()
            } else {
                OverviewCadence::Normal.interval()
            };
            // Project immediately on commands, saves, checklist updates, and roster/status
            // transitions, while coalescing high-rate sensor telemetry to the active cadence.
            if horizon >= overview_due || stopping || urgent != last_urgent_revision {
                let (snapshot, checklist) = core.project_overview_and_checklist();
                log_overview_lifecycle(
                    &inner.logs,
                    &mut prev_trackers,
                    &mut last_reset_seq,
                    &mut last_settings_profile,
                    &mut last_user_profile,
                    &snapshot,
                );
                *inner.overview.lock().expect("overview lock poisoned") =
                    (revision, Arc::new(snapshot));
                *inner.checklist.lock().expect("checklist lock poisoned") = checklist;
                overview_revision = revision;
                last_urgent_revision = urgent;
                overview_due = MonoTime::from_elapsed(horizon.as_duration() + interval);
            } else {
                wake_at = wake_at.min(overview_due);
            }
        }
        // Unblock callers only after overview, checklist, calibration, and profile catalog reflect the step.
        sink.flush_replies();
        if stopping {
            drop(sink.saves.take());
            if !saver_running {
                return Ok(());
            }
        }
    }
}

struct SaverExit(Arc<Control>);

impl Drop for SaverExit {
    fn drop(&mut self) {
        let mut state = self.0.admission.lock().expect("admission lock poisoned");
        state.saver_running = false;
        self.0.ready.notify_one();
    }
}

fn format_config_error(err: &slimevr_state::ConfigError) -> String {
    use std::error::Error as _;
    let mut detail = err.to_string();
    if let Some(source) = err.source() {
        let source_text = source.to_string();
        if !detail.contains(&source_text) {
            detail.push_str(": ");
            detail.push_str(&source_text);
        }
    }
    if let Some(path) = err.path() {
        let path_str = path.display().to_string();
        if !detail.contains(&path_str) {
            detail = format!("{path_str}: {detail}");
        }
    }
    detail
}

fn classify_profile_io_error(err: &slimevr_state::ConfigError) -> ProfileIoFailure {
    use std::error::Error as _;
    if let Some(io_err) = err.source().and_then(|s| s.downcast_ref::<io::Error>()) {
        return match io_err.kind() {
            io::ErrorKind::AlreadyExists => ProfileIoFailure::AlreadyExists,
            io::ErrorKind::NotFound => ProfileIoFailure::NotFound,
            _ => ProfileIoFailure::DiskIo,
        };
    }
    if err.source().is_some() {
        ProfileIoFailure::InvalidDocument
    } else {
        ProfileIoFailure::DiskIo
    }
}

fn run_saver(store: ConfigStore, jobs: SaveReceiver, control: Arc<Control>) -> HostResult<()> {
    let _exit = SaverExit(Arc::clone(&control));
    let mut error = None;
    let mut carried = None;
    while let Some(job) = carried.take().or_else(|| jobs.recv()) {
        let outcome = match job {
            SaveJob::Snapshot(mut snapshot) => {
                let cap = Instant::now() + MAX_SAVE_DELAY;
                let mut due = Instant::now() + SAVE_DEBOUNCE;
                while let Some(next) =
                    jobs.recv_timeout(due.saturating_duration_since(Instant::now()))
                {
                    match next {
                        SaveJob::Snapshot(newer)
                            if newer.global().selected_settings_profile
                                == snapshot.global().selected_settings_profile
                                && newer.global().selected_user_profile
                                    == snapshot.global().selected_user_profile
                                && Instant::now() < cap =>
                        {
                            snapshot = newer;
                            due = (Instant::now() + SAVE_DEBOUNCE).min(cap);
                        }
                        barrier => {
                            carried = Some(barrier);
                            break;
                        }
                    }
                }
                let result = store.save(&snapshot);
                let ok = result.is_ok();
                if let Err(failure) = result {
                    control.logs().error(
                        "config",
                        format!(
                            "Failed to save configuration: {}",
                            format_config_error(&failure)
                        ),
                    );
                    error.get_or_insert(failure);
                }
                AsyncOutcome::ConfigSaved {
                    durable_revision: snapshot.revision(),
                    ok,
                }
            }
            SaveJob::EditProfile { ticket_id, op } => {
                let (kind, action, past_action, name, result) = match &op {
                    ProfileEditOp::CreateSettings(name) => (
                        "settings",
                        "create",
                        "Created",
                        name.as_ref(),
                        store.create_settings_profile(name),
                    ),
                    ProfileEditOp::CreateUser(name) => (
                        "user",
                        "create",
                        "Created",
                        name.as_ref(),
                        store.create_user_profile(name),
                    ),
                    ProfileEditOp::DeleteSettings(name) => (
                        "settings",
                        "delete",
                        "Deleted",
                        name.as_ref(),
                        store.delete_settings_profile(name),
                    ),
                    ProfileEditOp::DeleteUser(name) => (
                        "user",
                        "delete",
                        "Deleted",
                        name.as_ref(),
                        store.delete_user_profile(name),
                    ),
                    ProfileEditOp::DuplicateSettings { name, profile } => (
                        "settings",
                        "duplicate",
                        "Duplicated",
                        name.as_ref(),
                        store.duplicate_settings_profile(name, profile),
                    ),
                    ProfileEditOp::DuplicateUser { name, profile } => (
                        "user",
                        "duplicate",
                        "Duplicated",
                        name.as_ref(),
                        store.duplicate_user_profile(name, profile),
                    ),
                    ProfileEditOp::RenameSettings {
                        old_name,
                        new_name,
                        active_global,
                        active_profile,
                    } => (
                        "settings",
                        "rename",
                        "Renamed",
                        new_name.as_ref(),
                        store.rename_settings_profile(
                            old_name,
                            new_name,
                            active_global.as_ref(),
                            active_profile.as_deref(),
                        ),
                    ),
                    ProfileEditOp::RenameUser {
                        old_name,
                        new_name,
                        active_global,
                        active_profile,
                    } => (
                        "user",
                        "rename",
                        "Renamed",
                        new_name.as_ref(),
                        store.rename_user_profile(
                            old_name,
                            new_name,
                            active_global.as_ref(),
                            active_profile.as_deref(),
                        ),
                    ),
                };
                let io_result = match &result {
                    Ok(()) => {
                        control
                            .logs()
                            .info("config", format!("{past_action} {kind} profile '{name}'"));
                        Ok(())
                    }
                    Err(err) => {
                        control.logs().warn(
                            "config",
                            format!(
                                "Failed to {action} {kind} profile '{name}': {}",
                                format_config_error(err)
                            ),
                        );
                        Err(classify_profile_io_error(err))
                    }
                };
                let _ = control.admit(
                    WorldInput::AsyncCompleted(AsyncOutcome::ProfileEdited {
                        ticket_id,
                        result: io_result,
                    }),
                    true,
                );
                continue;
            }
            SaveJob::ImportConfig {
                ticket_id,
                snapshot,
                extra_settings_profiles,
                extra_user_profiles,
            } => {
                let mut import_result = Ok(());
                for (name, profile) in extra_settings_profiles {
                    if let Err(err) = store.save_settings_profile(&name, &profile) {
                        import_result = Err(err);
                        break;
                    }
                }
                if import_result.is_ok() {
                    for (name, profile) in extra_user_profiles {
                        if let Err(err) = store.save_user_profile(&name, &profile) {
                            import_result = Err(err);
                            break;
                        }
                    }
                }
                if import_result.is_ok() {
                    import_result = store.save(&snapshot);
                }
                let ok = import_result.is_ok();
                if let Err(failure) = import_result {
                    control.logs().error(
                        "config",
                        format!("Failed to persist imported configuration: {failure}"),
                    );
                    error.get_or_insert(failure);
                }
                let _ = control.admit(WorldInput::ConfigImported { ticket_id, ok }, true);
                continue;
            }
        };
        let _ = control.admit(WorldInput::AsyncCompleted(outcome), true);
    }
    error.map_or(Ok(()), |error| Err(error.into()))
}

fn run_host_checklist_observer(
    engine: &EngineHandle,
    control: &Control,
    ipc_path: Option<PathBuf>,
    resources_dir: PathBuf,
) {
    const POLL_INTERVAL: Duration = Duration::from_secs(3);

    let desktop_steamvr_supported = cfg!(any(target_os = "linux", windows));
    let mut last_facts: Option<HostChecklistFacts> = None;
    let mut cached_steamvr = crate::steamvr_status::SteamVrDriversReport::default();
    let mut steamvr_queried_this_session = false;
    let mut conflict_warned = false;
    let mut steamvr_exit_tracker =
        crate::steamvr_status::SteamVrExitTracker::new(Duration::from_secs(3));
    let mut bindings_supervisor = crate::bindings_provider::BindingsProviderSupervisor::with_logs(
        crate::bindings_provider::discover_bindings_provider_binary(),
        ipc_path,
        resources_dir,
        Arc::clone(&engine.inner.bindings_provider_health),
        Some(Arc::clone(&engine.inner.logs)),
    );
    struct ObserverRunningGuard<'a>(&'a AtomicBool);
    impl Drop for ObserverRunningGuard<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }
    engine.inner.observer_running.store(true, Ordering::Release);
    let _observer_guard = ObserverRunningGuard(&engine.inner.observer_running);
    let mut wake_gen = control.observer_wake_gen.load(Ordering::Acquire);

    loop {
        if control.is_stopping() {
            break;
        }
        let driver_enabled = engine.driver_enabled();
        let driver_connected = engine.calibration_status().driver_connected;
        let steamvr_pid = desktop_steamvr_supported
            .then(crate::steamvr_status::steamvr_process_pid)
            .flatten();
        let steamvr_process_running = steamvr_pid.is_some();
        engine
            .inner
            .steamvr_running
            .store(steamvr_process_running, Ordering::Release);
        if steamvr_exit_tracker.observe(steamvr_process_running, Instant::now()) {
            engine
                .inner
                .steamvr_exit_generation
                .fetch_add(1, Ordering::AcqRel);
            engine.log_buffer().info("steamvr", "SteamVR exited");
        }
        let steamvr_running = if desktop_steamvr_supported && driver_enabled {
            let running = steamvr_process_running;
            if !running {
                cached_steamvr = crate::steamvr_status::SteamVrDriversReport::default();
                steamvr_queried_this_session = false;
            } else if (!driver_connected || !steamvr_queried_this_session)
                && let Ok(report) = crate::steamvr_status::fetch_steamvr_drivers()
            {
                if report.conflict_both_enabled && !conflict_warned {
                    conflict_warned = true;
                    engine.log_buffer().warn(
                        "steamvr",
                        format!(
                            "Both bundled ({}) and upstream ({}) SteamVR drivers are enabled; disable one to avoid duplicate virtual trackers",
                            crate::brand::BUNDLED_DRIVER_ID,
                            crate::steamvr_status::UPSTREAM_DRIVER_ID,
                        ),
                    );
                } else if !report.conflict_both_enabled {
                    conflict_warned = false;
                }
                cached_steamvr = report;
                steamvr_queried_this_session = true;
            }
            running
        } else {
            cached_steamvr = crate::steamvr_status::SteamVrDriversReport::default();
            steamvr_queried_this_session = false;
            false
        };

        if engine
            .inner
            .bindings_provider_clear_override
            .swap(false, Ordering::AcqRel)
        {
            bindings_supervisor.clear_manual_override();
        }
        let pending_cmd = engine
            .inner
            .bindings_provider_cmd
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        let ack = match pending_cmd {
            Some((cmd, ack)) => {
                bindings_supervisor.apply_command(cmd);
                ack
            }
            None => None,
        };
        bindings_supervisor.reconcile_with_session(
            desktop_steamvr_supported && driver_enabled,
            engine.bindings_provider_auto_start(),
            steamvr_running.then_some(steamvr_pid).flatten(),
        );
        if let Some(tx) = ack {
            let _ = tx.try_send(bindings_supervisor.health());
        }

        let public_networks = crate::network_profile::query_public_networks();
        let vrchat_settings_valid = engine
            .vrc_warnings()
            .map(|warnings| warnings.iter().all(|w| w.valid || w.muted));
        let vrc_osc = engine.vrchat_osc_status();
        let osc_tracking_disabled_in_vrchat =
            vrc_osc.tracking_data_state == VrchatOscTrackingDataState::DisabledInVrchat;

        let facts = HostChecklistFacts {
            public_networks,
            vrchat_settings_valid,
            osc_tracking_disabled_in_vrchat,
            desktop_steamvr_supported,
            steamvr_driver_installed: cached_steamvr.slimevr_installed,
            steamvr_driver_blocked: cached_steamvr.slimevr_blocked_by_safe_mode,
            steamvr_driver_enabled_in_steamvr: cached_steamvr.slimevr_enabled,
            standable_installed: cached_steamvr.standable_installed,
        };
        if last_facts.as_ref() != Some(&facts) {
            last_facts = Some(facts.clone());
            if control
                .admit(
                    WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts)),
                    false,
                )
                .is_err()
            {
                break;
            }
        }

        let wait_dur = if steamvr_exit_tracker.pending_exit() {
            Duration::from_millis(1500)
        } else {
            POLL_INTERVAL
        };
        if control.wait_stopping_or_wake(wait_dur, &mut wake_gen) {
            break;
        }
    }
    bindings_supervisor.stop();
}

#[cfg(test)]
mod checklist_observer_tests {
    use super::*;
    use slimevr_domain::{
        ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, PoseTime, RawRotation,
        RawSample, TrackerHardwareMeta, TrackerIdentity,
    };

    fn unique_dir(prefix: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn checklist_observer_wait_ignores_high_rate_solver_batches_and_wakes_on_stop() {
        let dir = unique_dir("slimevr-env-wait");
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");

        let control = Arc::clone(&server.handle().inner.control);
        let polls = Arc::new(AtomicUsize::new(0));
        let polls_worker = Arc::clone(&polls);
        let observer = thread::spawn(move || {
            loop {
                if control.is_stopping() {
                    break;
                }
                polls_worker.fetch_add(1, Ordering::Relaxed);
                if control.wait_stopping(Duration::from_millis(800)) {
                    break;
                }
            }
        });

        let ingress = server.mint_ingress(TransportOrigin::Driver);
        let channel = LiveChannel {
            session: ingress.open_session().expect("open session"),
            channel: ChannelIndex(0),
        };
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "env-wait-tracker".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker");
        for step in 0..400_u32 {
            let half = (step as f32) * 0.005;
            let at = ingress.now();
            let _ = ingress.try_push_sample(
                channel,
                RawSample {
                    captured_at: at,
                    pose_time: PoseTime(at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([
                        0.0,
                        half.sin(),
                        0.0,
                        half.cos(),
                    ])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            );
            if step % 20 == 0 {
                thread::sleep(Duration::from_millis(5));
            }
        }
        assert_eq!(
            polls.load(Ordering::Relaxed),
            1,
            "high-rate tracker batches must not wake checklist observer before interval expires"
        );

        let shutdown_started = Instant::now();
        server.shutdown().expect("shutdown server");
        observer.join().expect("join observer");
        assert!(
            shutdown_started.elapsed() < Duration::from_millis(500),
            "checklist observer should wake immediately on shutdown"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn solver_coalesces_high_rate_sample_projections_and_publishes_urgent_changes_immediately() {
        let dir = unique_dir("slimevr-overview-coalesce");
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");

        let engine = server.handle();
        let ingress = server.mint_ingress(TransportOrigin::Driver);
        let session = ingress.open_session().expect("open session");
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(0),
        };
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "coalesce-tracker-0".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker 0");

        // Wait briefly for the urgent registration snapshot to publish and start a 100 ms window.
        let mut baseline_rev = engine.overview_with_revision().0;
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            let (rev, snap) = engine.overview_with_revision();
            if snap.trackers.len() == 1 {
                baseline_rev = rev;
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }

        // Push 120 distinct rotation samples within ~35 ms (< 100 ms Normal cadence).
        // Published overview revisions must stay coalesced (<= 2 projections across boundary)
        // rather than re-projecting on every sample batch.
        let mut distinct_published = std::collections::BTreeSet::new();
        for step in 1..=120_u32 {
            let half = (step as f32) * 0.01;
            let at = ingress.now();
            let _ = ingress.try_push_sample(
                channel,
                RawSample {
                    captured_at: at,
                    pose_time: PoseTime(at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([
                        0.0,
                        half.sin(),
                        0.0,
                        half.cos(),
                    ])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            );
            distinct_published.insert(engine.overview_with_revision().0);
            if step % 30 == 0 {
                thread::sleep(Duration::from_millis(5));
            }
        }
        assert!(
            distinct_published.len() <= 2,
            "expected high-rate samples to coalesce within 100 ms window, saw {} distinct snapshots (from {baseline_rev:?})",
            distinct_published.len()
        );

        // Registering a second tracker mid-window is an urgent roster change and must publish immediately.
        let channel_two = LiveChannel {
            session,
            channel: ChannelIndex(1),
        };
        let urgent_start = Instant::now();
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel: channel_two,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "coalesce-tracker-1".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker 1");
        while engine.overview_snapshot().trackers.len() < 2
            && urgent_start.elapsed() < Duration::from_millis(80)
        {
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(engine.overview_snapshot().trackers.len(), 2);
        assert!(
            urgent_start.elapsed() < Duration::from_millis(50),
            "urgent roster change should bypass 100 ms telemetry coalescing"
        );

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod osc_status_tests {
    use super::*;

    fn test_server() -> (PathBuf, RunningServer) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "slimevr-osc-status-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");
        (dir, server)
    }

    fn unused_udp_port() -> u16 {
        std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
            .expect("bind ephemeral udp port")
            .local_addr()
            .expect("local addr")
            .port()
    }

    #[test]
    fn vmc_status_tracks_enable_vrm_and_output_errors() {
        let (dir, server) = test_server();
        let engine = server.handle();

        let idle = engine.vmc_status();
        assert!(!idle.enabled);
        assert_eq!(idle.input_state, "idle");
        assert_eq!(idle.output_state, "idle");
        assert_eq!(idle.vrm_state, "none");

        let vmc_in = unused_udp_port();
        let vmc_out = unused_udp_port();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcPortIn".into(),
                json: vmc_in.to_string().into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcPortOut".into(),
                json: vmc_out.to_string().into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetVmcVrmJson {
                vrm_json: Some("{invalid json".into()),
                epoch: engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcEnabled".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        // Wait briefly for supervisor to apply the VMC bridge.
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut snap = engine.vmc_status();
        while Instant::now() < deadline && snap.input_state == "idle" {
            thread::sleep(Duration::from_millis(10));
            snap = engine.vmc_status();
        }

        assert!(snap.enabled);
        assert_eq!(snap.input_state, "ready");
        assert_eq!(snap.input_port, Some(vmc_in));
        assert_eq!(snap.vrm_state, "error");
        assert!(snap.vrm_error.is_some());
        assert_eq!(snap.output_state, "ready");
        assert_eq!(snap.output_port, Some(vmc_out));

        engine.record_vmc_output_error("connection refused".into());
        let err_snap = engine.vmc_status();
        assert_eq!(err_snap.output_state, "error");
        assert_eq!(err_snap.output_error.as_deref(), Some("connection refused"));

        engine.clear_vmc_output_error();
        assert_eq!(engine.vmc_status().output_state, "ready");

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn vrchat_osc_status_reflects_discovered_targets_and_live_selection() {
        let (dir, server) = test_server();
        let engine = server.handle();

        let vrc_in = unused_udp_port();
        engine
            .submit(Command::SetEngineSetting {
                key: "vrcPortIn".into(),
                json: vrc_in.to_string().into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetEngineSetting {
                key: "vrcEnabled".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut snap = engine.vrchat_osc_status();
        while Instant::now() < deadline && snap.oscquery_port.is_none() {
            thread::sleep(Duration::from_millis(10));
            snap = engine.vrchat_osc_status();
        }
        assert!(snap.enabled);
        assert_eq!(snap.oscquery_state, "searching");
        assert!(snap.discovered_targets.is_empty());

        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-A._osc._udp.local".into(),
            "VRChat-Client-A".into(),
            "127.0.0.1:9011".parse().unwrap(),
            100,
        );
        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-B._osc._udp.local".into(),
            "VRChat-Client-B".into(),
            "127.0.0.1:9012".parse().unwrap(),
            100,
        );

        let found = engine.vrchat_osc_status();
        assert_eq!(found.oscquery_state, "found");
        assert_eq!(found.discovered_targets.len(), 2);
        assert_eq!(found.output_port, Some(9011));

        engine
            .select_vrchat_osc_target("VRChat-Client-B._osc._udp.local")
            .unwrap();
        let switched = engine.vrchat_osc_status();
        assert_eq!(switched.output_port, Some(9012));
        assert!(switched.discovered_targets[1].selected);

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dismiss_wifi_device_ignores_for_session_and_pending_expires() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let control = &engine.inner.control;
        let remote: SocketAddr = "127.0.0.1:12345".parse().unwrap();

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert_eq!(engine.pending_wifi_devices().len(), 1);

        engine.dismiss_wifi_device("aa:bb:cc:dd:ee:01");
        assert!(engine.pending_wifi_devices().is_empty());

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert!(engine.pending_wifi_devices().is_empty());

        engine
            .allow_wifi_device(Some("aa:bb:cc:dd:ee:01"), Duration::from_secs(5))
            .unwrap();
        assert!(
            !control
                .ignored_wifi
                .lock()
                .expect("ignored lock")
                .contains("AA:BB:CC:DD:EE:01")
        );

        control.record_pending_wifi("AA:BB:CC:DD:EE:02", None, remote);
        {
            let mut pending = control.pending_wifi.lock().expect("pending lock");
            let entry = pending.get_mut("AA:BB:CC:DD:EE:02").expect("pending entry");
            entry.1 = Instant::now() - WIFI_DISCOVERY_WINDOW - Duration::from_millis(50);
        }
        assert!(engine.pending_wifi_devices().is_empty());

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn renaming_active_profile_updates_engine_persistent_snapshot_and_catalog() {
        let (dir, server) = test_server();
        let engine = server.handle();

        engine
            .submit(Command::DuplicateProfile {
                user: false,
                source: "default".into(),
                name: "custom".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SwitchSettingsProfile("custom".into()))
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::RenameProfile {
                user: false,
                old_name: "custom".into(),
                new_name: "renamed".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        assert_eq!(
            engine
                .persistent_snapshot()
                .global()
                .selected_settings_profile,
            "renamed"
        );
        let catalog = engine.profile_catalog();
        assert!(catalog.settings.iter().any(|name| name == "renamed"));
        assert!(!catalog.settings.iter().any(|name| name == "custom"));

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_import_config_leaves_live_server_persistent_snapshot_unchanged() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let before = engine.persistent_snapshot();

        let mut next_global = before.global().clone();
        next_global.selected_settings_profile = "other".into();
        let bad_payload = ImportedConfigPayload {
            global: next_global,
            active_settings: before.settings().clone(),
            active_user: before.user().clone(),
            devices: before.devices().clone(),
            extra_settings_profiles: [("invalid/name".to_owned(), before.settings().clone())]
                .into_iter()
                .collect(),
            extra_user_profiles: BTreeMap::new(),
        };
        assert!(engine.import_config(bad_payload).is_err());
        let after = engine.persistent_snapshot();
        assert_eq!(
            before.global().selected_settings_profile,
            after.global().selected_settings_profile
        );
        assert_eq!(before.revision(), after.revision());

        assert!(server.shutdown().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn startup_error_distinguishes_udp_addr_in_use() {
        let occupied = std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind test udp");
        let port = occupied.local_addr().expect("udp local addr").port();
        let dir = std::env::temp_dir().join(format!(
            "slimevr-host-udp-addr-in-use-{}-{}",
            std::process::id(),
            port
        ));
        let err = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: port,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect_err("expected UDP bind failure");
        let startup = err
            .downcast_ref::<StartupError>()
            .expect("expected structured StartupError");
        assert_eq!(startup.stage, StartupStage::UdpTrackerBind);
        assert_eq!(startup.endpoint, format!("127.0.0.1:{port}"));
        assert!(startup.is_addr_in_use());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn autobone_worker_handles_availability_panic_and_nonblocking_full_ring() {
        let (dir, server) = test_server();
        let engine = server.handle();
        assert_eq!(
            engine.calibration_status().autobone.availability,
            slimevr_solver::AutoBoneAvailability::Available
        );

        let panicked = run_autobone_job_safely(|| panic!("simulated solver panic"));
        assert_eq!(panicked, Err(AutoBoneFailure::WorkerFailed));

        // Fill admission ring completely while solver is stopped/paused? No: fill up to ADMISSION_CAPACITY
        // and verify Control::try_admit returns Err(IngressError::QueueFull) immediately without blocking.
        {
            let control = &server.handle.inner.control;
            let mut state = control.admission.lock().expect("admission lock poisoned");
            state.ring = AdmissionRing::new(2, 1);
            drop(state);
            let dummy = || {
                WorldInput::AsyncCompleted(AsyncOutcome::AutoBoneProgress {
                    job: JobId(NonZeroU64::MIN),
                    progress: slimevr_solver::AutoBoneProgress {
                        step: 1,
                        total_steps: 25,
                        slide_rms_m: 0.02,
                    },
                })
            };
            assert!(control.try_admit(dummy()).is_ok());
            assert!(control.try_admit(dummy()).is_ok());
            assert_eq!(control.try_admit(dummy()), Err(IngressError::QueueFull));
        }

        // Send a real worker job into autobone_tx (insufficient empty recording -> Worker/Solver fails
        // cleanly back into world / or shuts down cleanly mid-flight without deadlock).
        let cancel = Arc::new(AtomicBool::new(false));
        if let Some(tx) = server
            .handle
            .inner
            .autobone_tx
            .lock()
            .expect("autobone tx lock poisoned")
            .as_ref()
            .cloned()
        {
            tx.send(AutoBoneWorkerMsg::Run {
                job: JobId(NonZeroU64::MIN),
                epoch: ProfileEpoch(0),
                recording: Box::new(AutoBoneRecording {
                    frames: Vec::new(),
                    initial_proportions: SkeletonProportions::DEFAULT,
                    head_offset_z: 0.0,
                    stutter_count: 0,
                    dropped_unsynced_slots: 0,
                }),
                options: AutoBoneOptions::default(),
                cancel,
            })
            .expect("send autobone job");
        }

        server
            .shutdown()
            .expect("shutdown cleanly with active autobone worker");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn host_options_bindings_provider_auto_start_seeds_runtime_handle() {
        let dir =
            std::env::temp_dir().join(format!("slimevr-bindings-autostart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            bindings_provider_auto_start: false,
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bind_loopback_only: true,
        })
        .expect("start server with auto-start disabled");
        assert!(!server.handle().bindings_provider_auto_start());
        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
