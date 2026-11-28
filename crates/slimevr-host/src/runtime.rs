use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use slimevr_domain::{
    BONE_COUNT, BoneState, CaptureTime, Command, CommandError, CommandReceipt, DongleId,
    IngressEvent, LiveChannel, MonoTime, PoseFrame, PoseTime, Revision, SessionId, TrackerKey,
    TransportOrigin,
};
use slimevr_engine::{
    Admission, AdmissionRing, AsyncOutcome, BridgeTopologyLog, CalibrationStatusSnapshot,
    EngineEffect, EngineSink, OverviewCadence, OverviewCoalescer, OverviewDelta, PosePool,
    PoseReader, SealedAdvance, TopologyCursor, TopologyRead, TrackingCore, WorldInput,
};
use slimevr_protocol::osc::vrchat;
use slimevr_protocol::vmc::VrmOffsets;
use slimevr_protocol::{DEFAULT_SOLARXR_WS_PORT, DEFAULT_UDP_TRACKER_PORT};
use slimevr_solver::SkeletonSolver;
use slimevr_state::{
    BridgeTopology, ConfigStore, OscBridgeMode, OscBridgeSettings, OverviewSnapshot,
    PersistentSnapshot, SettingsProfile, UserProfile,
};

use crate::firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
};
use crate::server_logs::{LogEntry, LogLevel, ServerLogBuffer};
use crate::vrc_warnings::{VrcWarningReport, evaluate_vrc_warnings, read_system_vrc_config};
use crate::{bridges, oscquery_http, solarxr_ws, udp_server};

const ADMISSION_CAPACITY: usize = 1024;
const CONTROL_RESERVE: usize = 64;
const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).unwrap();
const TELEMETRY_CAPACITY: usize = 256;
const SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const MAX_SAVE_DELAY: Duration = Duration::from_secs(2);

/// Upper bound on a temporary Wi-Fi device pairing window.
pub const WIFI_DISCOVERY_WINDOW: Duration = Duration::from_secs(5);

pub(super) type HostResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
type Reply = Result<CommandReceipt, CommandError>;
type Worker = JoinHandle<HostResult<()>>;

/// An unapproved Wi-Fi tracker awaiting an explicit user decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingWifiDevice {
    pub id: Box<str>,
    pub mac: Option<[u8; 6]>,
    pub remote: SocketAddr,
}

/// Read-only snapshots and command submission, with no hardware injection capability.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    inner: Arc<EngineShared>,
}

#[derive(Debug)]
struct EngineShared {
    config_dir: PathBuf,
    control: Arc<Control>,
    logs: Arc<ServerLogBuffer>,
    pose: PoseReader,
    overview: Mutex<(Revision, Arc<OverviewSnapshot>)>,
    calibration_status: Mutex<CalibrationStatusSnapshot>,
    topology: Mutex<BridgeTopologyLog>,
    tickets: Mutex<BTreeMap<NonZeroU64, Sender<Reply>>>,
    telemetry: Mutex<BTreeMap<TelemetryTopic, TelemetryRing>>,
    oscquery_addr: Mutex<Option<SocketAddr>>,
    firmware: FirmwareManager,
}

#[derive(Debug)]
pub(super) struct Control {
    epoch: Instant,
    stopping: AtomicBool,
    next_session: AtomicU64,
    logs: Arc<ServerLogBuffer>,
    admission: Mutex<AdmissionState>,
    wifi_access: Mutex<WifiAccess>,
    udp_peers: Mutex<BTreeMap<Box<str>, IpAddr>>,
    pending_wifi: Mutex<BTreeMap<Box<str>, PendingWifiDevice>>,
    ready: Condvar,
    capacity: Condvar,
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
    fn now(&self) -> MonoTime {
        MonoTime::from_elapsed(self.epoch.elapsed())
    }

    pub(super) fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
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

    pub(super) fn record_udp_peer(&self, id: &str, ip: IpAddr) {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .insert(id.into(), ip);
    }

    pub(super) fn remove_udp_peer(&self, id: &str) {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    pub(super) fn record_pending_wifi(&self, id: &str, mac: Option<[u8; 6]>, remote: SocketAddr) {
        let mut pending = self.pending_wifi.lock().expect("pending Wi-Fi lock poisoned");
        let is_new = !pending.keys().any(|key| key.eq_ignore_ascii_case(id));
        pending.insert(
            id.into(),
            PendingWifiDevice {
                id: id.into(),
                mac,
                remote,
            },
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

    fn stop(&self) {
        let _state = self.admission.lock().expect("admission lock poisoned");
        self.stopping.store(true, Ordering::Relaxed);
        self.ready.notify_one();
        self.capacity.notify_all();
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
                    state = self.capacity.wait(state).expect("admission lock poisoned");
                }
            }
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

    /// Returns retained server log entries in chronological order.
    #[must_use]
    pub fn logs(&self) -> Vec<LogEntry> {
        self.inner.logs.snapshot()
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
            .clone()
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
        pending.retain(|id, _| !access.allows(id, now));
        pending.values().cloned().collect()
    }

    /// Dismisses a pending unapproved Wi-Fi tracker without approving it.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.inner.control.clear_pending_wifi(id);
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
        self.inner
            .firmware
            .enqueue_ota(targets, artifact_id, version, &self.inner.logs)
    }

    /// Retries a failed OTA upload job.
    pub fn retry_firmware_job(&self, job_id: &str) -> Result<Vec<FirmwareJobSnapshot>, String> {
        self.inner.firmware.retry(job_id, &self.inner.logs)
    }

    /// Returns the active configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.inner.config_dir
    }

    /// Starts a subscriber-relative stream with the next poll delivering a full baseline.
    #[must_use]
    pub fn subscribe_overview(&self, cadence: OverviewCadence) -> OverviewSubscription {
        OverviewSubscription {
            engine: self.clone(),
            coalescer: OverviewCoalescer::new(cadence),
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
        self.coalescer.set_cadence(cadence);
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
        let mut rings = self
            .inner
            .telemetry
            .lock()
            .expect("telemetry lock poisoned");
        let ring = rings.entry(topic).or_insert_with(|| TelemetryRing {
            samples: VecDeque::with_capacity(TELEMETRY_CAPACITY),
            next: 0,
        });
        if ring.samples.len() == TELEMETRY_CAPACITY {
            ring.samples.pop_front();
        }
        ring.samples.push_back(sample);
        ring.next += 1;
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
        let store = ConfigStore::new(&options.config_dir);
        let snapshot = store.load()?;
        let bones = [BoneState::DEFAULT; BONE_COUNT];
        let mut core = TrackingCore::with_snapshot(SkeletonSolver::new(bones), &snapshot);
        load_profiles(
            &options.config_dir,
            "settings",
            SettingsProfile::from_json,
            |id, profile| {
                core.register_settings_profile(id, profile);
            },
        )?;
        load_profiles(
            &options.config_dir,
            "user",
            UserProfile::from_json,
            |id, profile| {
                core.register_user_profile(id, profile);
            },
        )?;

        let udp = udp_server::bind(options.udp_tracker_port)?;
        let udp_addr = udp.local_addr()?;
        let solarxr_ws = options.solarxr_ws_port.map(bridges::bind_tcp).transpose()?;
        let solarxr_ws_addr = solarxr_ws.as_ref().map(|ws| ws.local_addr()).transpose()?;
        let ipc = options
            .enable_desktop_ipc
            .then(|| bridges::DesktopIpc::bind(&options.config_dir))
            .transpose()?;

        let overview = core.project_overview();
        let calibration_status = core.calibration_status();
        let logs = Arc::new(ServerLogBuffer::default());
        logs.info(
            "runtime",
            format!(
                "SlimeVR server starting (UDP {udp_addr}, config {})",
                options.config_dir.display()
            ),
        );
        if let Some(ws_addr) = solarxr_ws_addr {
            logs.info("solarxr-ws", format!("Listening on {ws_addr}"));
        }
        if let Some(ipc) = &ipc {
            logs.info("desktop-ipc", format!("Listening on {}", ipc.path().display()));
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
            next_session: AtomicU64::new(1),
            logs: Arc::clone(&logs),
            admission: Mutex::new(AdmissionState {
                ring: AdmissionRing::new(ADMISSION_CAPACITY, CONTROL_RESERVE),
                last_stamp: MonoTime::ZERO,
                next_ticket: NonZeroU64::MIN,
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
            ready: Condvar::new(),
            capacity: Condvar::new(),
        });
        let handle = EngineHandle {
            inner: Arc::new(EngineShared {
                config_dir: options.config_dir.clone(),
                control: Arc::clone(&control),
                logs: Arc::clone(&logs),
                pose: pose.reader(),
                overview: Mutex::new((core.overview_revision(), Arc::new(overview))),
                calibration_status: Mutex::new(calibration_status),
                topology: Mutex::new(BridgeTopologyLog::new(
                    TOPOLOGY_CAPACITY,
                    core.topology_log().latest().clone(),
                )),
                telemetry: Mutex::new(BTreeMap::new()),
                tickets: Mutex::new(BTreeMap::new()),
                oscquery_addr: Mutex::new(None),
                firmware: FirmwareManager::default(),
            }),
        };
        let enable_hid = cfg!(feature = "hid") && options.enable_hid;
        let mut server = Self {
            handle,
            udp_addr,
            solarxr_ws_addr,
            ipc_path: ipc.as_ref().map(|ipc| ipc.path().to_owned()),
            workers: Vec::with_capacity(8 + usize::from(enable_hid)),
        };
        let (saves, jobs) = mpsc::channel();
        let (forget_wifi, forgotten_devices) = mpsc::channel();
        let (bridge_changed, bridge_changes) = mpsc::sync_channel(1);
        let (bvh, recorder) = bridges::recording_queue();
        let solver = SolverSink {
            inner: Arc::clone(&server.handle.inner),
            pose,
            saves: Some(saves),
            forget_wifi,
            bridge_changed,
            bvh,
        };
        let save_control = Arc::clone(&control);
        server.spawn("slimevr-config", move || {
            run_saver(store, jobs, save_control)
        })?;
        server.spawn("slimevr-bvh", move || recorder.run().map_err(Into::into))?;
        server.spawn("slimevr-solver", move || run_solver(core, solver))?;
        let udp_ingress = server.mint_ingress(TransportOrigin::Udp);
        let udp_control = Arc::clone(&control);
        server.spawn("slimevr-udp", move || {
            udp_server::run(udp, udp_ingress, &udp_control, forgotten_devices).map_err(Into::into)
        })?;
        if let Some(ipc) = ipc {
            let control = Arc::clone(&server.handle.inner.control);
            let engine = server.handle();
            let driver_ingress = server.mint_ingress(TransportOrigin::Driver);
            server.spawn("slimevr-ipc", move || {
                ipc.run(&control, &engine, driver_ingress).map_err(Into::into)
            })?;
        }
        if let Some(ws) = solarxr_ws {
            let control = Arc::clone(&control);
            let engine = server.handle();
            server.spawn("slimevr-solarxr-ws", move || {
                solarxr_ws::run(ws, &control, &engine).map_err(Into::into)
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
            OscBridgeMode::Vmc { .. } => parse_vrm_offsets(
                self.handle.persistent_snapshot().settings().vmc_vrm_json(),
                &self.handle.inner.logs,
            ),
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
        self.handle.inner.firmware.mark_stopping();
        self.handle.inner.control.stop();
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

fn parse_vrm_offsets(raw: Option<&str>, logs: &ServerLogBuffer) -> Option<Arc<VrmOffsets>> {
    let json = raw?.trim();
    if json.is_empty() {
        return None;
    }
    match VrmOffsets::from_json(json) {
        Ok(offsets) => Some(Arc::new(offsets)),
        Err(error) => {
            logs.warn("vmc", format!("Failed to parse configured VRM avatar JSON: {error}"));
            None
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
                }
            }
        }
        for (index, settings) in next.into_iter().enumerate() {
            let changed = settings != previous[index] || (index == 1 && vrm_changed);
            if changed && let Some(settings) = settings {
                let vrm = (index == 1)
                    .then(|| parse_vrm_offsets(next_vrm, &self.engine.inner.logs))
                    .flatten();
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
                    Err(error) => self.engine.inner.logs.warn(
                        bridges::pose_thread_name(settings.mode),
                        format!("Bridge unavailable ({settings:?}): {error}"),
                    ),
                }
            }
        }
        self.previous = Some(snapshot);
    }
}

#[derive(Default)]
struct BridgeWorkers {
    stop: Arc<AtomicBool>,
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
        let input = if output.is_ipv4() {
            (Ipv4Addr::UNSPECIFIED, port_in).into()
        } else {
            (Ipv6Addr::UNSPECIFIED, port_in).into()
        };
        let bridge = bridges::PoseBridge::bind(mode, input, output, vrm)?;
        let http = matches!(mode, OscBridgeMode::VrChat { oscquery: true })
            .then(|| oscquery_http::OscQuery::bind(port_in))
            .transpose()?;
        let mut group = Self::default();
        let handle = engine.clone();
        let ingress = IngressPort {
            inner: Arc::clone(&engine.inner),
            origin: bridges::pose_origin(mode),
        };
        let logs = Arc::clone(&engine.inner.logs);
        group.pose = Some(group.spawn(bridges::pose_thread_name(mode), logs, move |stop| {
            bridge.run(&handle, ingress, &handle.inner.control, stop)
        })?);
        if let Some(http) = http {
            let address = http.local_addr()?;
            let control = Arc::clone(&engine.inner.control);
            let logs = Arc::clone(&engine.inner.logs);
            group.query = Some(group.spawn("slimevr-oscquery", logs, move |stop| {
                http.run(&control, stop)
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
                eprintln!("OSC bridge worker panicked");
            }
        }
    }
}

fn load_profiles<T, E>(
    root: &std::path::Path,
    directory: &str,
    parse: impl Fn(&str) -> Result<T, E>,
    mut register: impl FnMut(String, T),
) -> io::Result<()> {
    for entry in fs::read_dir(root.join(directory))? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
            && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
            && !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains(['/', '\\', '\0', ':'])
            && let Ok(raw) = fs::read_to_string(&path)
            && let Ok(profile) = parse(&raw)
        {
            register(name.to_owned(), profile);
        }
    }
    Ok(())
}

enum SaveJob {
    Snapshot(PersistentSnapshot),
    EditProfile {
        ticket_id: NonZeroU64,
        user: bool,
        create: bool,
        name: Arc<str>,
    },
}

struct SolverSink {
    inner: Arc<EngineShared>,
    pose: PosePool,
    saves: Option<Sender<SaveJob>>,
    forget_wifi: Sender<Box<str>>,
    bridge_changed: SyncSender<()>,
    bvh: bridges::RecordingSink,
}

impl EngineSink for SolverSink {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.pose.publish(frame);
    }

    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.frame(frame);
    }

    fn on_effect(&mut self, effect: EngineEffect) {
        match effect {
            EngineEffect::CommandReply { ticket_id, result } => {
                if let Some(sender) = self
                    .inner
                    .tickets
                    .lock()
                    .expect("ticket lock poisoned")
                    .remove(&ticket_id)
                {
                    let _ = sender.send(result);
                }
            }
            EngineEffect::ScheduleSave { snapshot, .. } => {
                {
                    let mut access = self
                        .inner
                        .control
                        .wifi_access
                        .lock()
                        .expect("Wi-Fi access lock poisoned");
                    access.persisted = snapshot.clone();
                    let now = Instant::now();
                    self.inner
                        .control
                        .pending_wifi
                        .lock()
                        .expect("pending Wi-Fi lock poisoned")
                        .retain(|id, _| !access.allows(id, now));
                }
                let _ = self.bridge_changed.try_send(());
                if let Some(saves) = &self.saves {
                    let _ = saves.send(SaveJob::Snapshot(snapshot));
                }
            }
            EngineEffect::EditProfile {
                ticket_id,
                user,
                create,
                name,
            } => {
                let job = SaveJob::EditProfile {
                    ticket_id,
                    user,
                    create,
                    name,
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
            EngineEffect::BvhRecordingStarted { path, proportions } => {
                self.bvh.start(path, proportions)
            }
            EngineEffect::BvhRecordingStopped => self.bvh.stop(),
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

fn run_solver(mut core: TrackingCore, mut sink: SolverSink) -> HostResult<()> {
    let _exit = SolverExit(Arc::clone(&sink.inner));
    let inner = Arc::clone(&sink.inner);
    let control = &inner.control;
    let mut events = Vec::with_capacity(ADMISSION_CAPACITY);
    let mut wake_at = MonoTime::ZERO;
    let mut overview_due = MonoTime::ZERO;
    let mut overview_revision = core.overview_revision();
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
            let horizon = control.now().max(state.last_stamp);
            state.ring.seal_into(horizon, &mut events);
            if std::mem::take(&mut state.pending) {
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
        let calibration = core.calibration_status();
        {
            let mut slot = inner
                .calibration_status
                .lock()
                .expect("calibration status lock poisoned");
            if *slot != calibration {
                *slot = calibration;
            }
        }
        wake_at = core.next_deadline();
        let revision = core.overview_revision();
        if revision != overview_revision {
            if horizon >= overview_due || stopping {
                let snapshot = Arc::new(core.project_overview());
                *inner.overview.lock().expect("overview lock poisoned") = (revision, snapshot);
                overview_revision = revision;
                overview_due = MonoTime::from_elapsed(
                    horizon.as_duration() + OverviewCadence::Fast.interval(),
                );
            } else {
                wake_at = wake_at.min(overview_due);
            }
        }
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

fn run_saver(store: ConfigStore, jobs: Receiver<SaveJob>, control: Arc<Control>) -> HostResult<()> {
    let _exit = SaverExit(Arc::clone(&control));
    let mut error = None;
    let mut carried = None;
    while let Some(job) = carried.take().or_else(|| jobs.recv().ok()) {
        let outcome = match job {
            SaveJob::Snapshot(mut snapshot) => {
                let cap = Instant::now() + MAX_SAVE_DELAY;
                let mut due = Instant::now() + SAVE_DEBOUNCE;
                while let Ok(next) =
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
                    control
                        .logs()
                        .error("config", format!("Failed to save configuration: {failure}"));
                    error.get_or_insert(failure);
                }
                AsyncOutcome::ConfigSaved {
                    durable_revision: snapshot.revision(),
                    ok,
                }
            }
            SaveJob::EditProfile {
                ticket_id,
                user,
                create,
                name,
            } => {
                let result = match (user, create) {
                    (true, true) => store.create_user_profile(&name),
                    (false, true) => store.create_settings_profile(&name),
                    (true, false) => store.delete_user_profile(&name),
                    (false, false) => store.delete_settings_profile(&name),
                };
                AsyncOutcome::ProfileEdited {
                    ticket_id,
                    ok: result.is_ok(),
                }
            }
        };
        let _ = control.admit(WorldInput::AsyncCompleted(outcome), true);
    }
    error.map_or(Ok(()), |error| Err(error.into()))
}
