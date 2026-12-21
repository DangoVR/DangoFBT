use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::{SocketAddr, TcpListener, UdpSocket};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use dangofbt_domain::{
    BONE_COUNT, BoneState, Command, MonoTime, PoseFrame, PoseTime, TransportOrigin,
};
use dangofbt_engine::{
    AdmissionRing, BridgeTopologyLog, PosePool, SessionHandoff, TrackingCore, WorldInput,
};
use dangofbt_protocol::DEFAULT_UDP_TRACKER_PORT;
use dangofbt_solver::SkeletonSolver;
use dangofbt_state::{ConfigStore, OscBridgeMode, PersistentSnapshot};

use super::bridge_supervisor::{BridgeSupervisor, parse_vrm_offsets};
use super::checklist::run_host_checklist_observer;
use super::control::{
    ADMISSION_CAPACITY, AdmissionState, AutoBoneWorkerMsg, CONTROL_RESERVE, Control, EngineShared,
    WifiAccess,
};
use super::handle::EngineHandle;
use super::saver::{SaveReceiver, save_queue};
use super::solver_worker::{
    SESSION_HANDOFF_FILE, SolverSink, run_autobone_worker, run_solver, unix_now_ms,
};
use super::subscriptions::IngressPort;
use super::types::{HostOptions, HostResult, StartupError, StartupStage};
use crate::bridges::{self, BvhRecordingStatus};
use crate::firmware_manager::FirmwareManager;
use crate::server_logs::ServerLogBuffer;
use crate::{solarxr_ws, udp_server};

const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).unwrap();

type Worker = JoinHandle<HostResult<()>>;

struct BoundEndpoints {
    udp: UdpSocket,
    udp_addr: SocketAddr,
    solarxr_ws: Option<TcpListener>,
    solarxr_ws_addr: Option<SocketAddr>,
    solarxr_ws_compat: Option<TcpListener>,
    solarxr_ws_compat_addr: Option<SocketAddr>,
    solarxr_ws_compat_error: Option<(u16, String)>,
    ipc: Option<bridges::DesktopIpc>,
    bind_loopback_only: bool,
    udp_port_pinned: bool,
}

fn load_tracking_core(
    config_dir: &Path,
) -> HostResult<(ConfigStore, PersistentSnapshot, TrackingCore)> {
    let config_endpoint = config_dir.display().to_string();
    let store = ConfigStore::new(config_dir);
    let snapshot = store
        .load()
        .map_err(|error| StartupError::new(StartupStage::ConfigLoad, &config_endpoint, error))?;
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
    Ok((store, snapshot, core))
}

fn bind_network_endpoints(
    options: &HostOptions,
    snapshot: &PersistentSnapshot,
) -> HostResult<BoundEndpoints> {
    let bind_loopback_only = options.bind_loopback_only
        || std::env::var_os("DANGOFBT_BIND_LOOPBACK").is_some()
        || std::env::var_os("SLIMEVR_BIND_LOOPBACK").is_some();
    let bind_host = if bind_loopback_only {
        "127.0.0.1"
    } else {
        "0.0.0.0"
    };
    let udp_port_pinned = options.udp_tracker_port == 0
        || options.udp_tracker_port != DEFAULT_UDP_TRACKER_PORT
        || std::env::var_os("DANGOFBT_UDP_PORT").is_some()
        || std::env::var_os("SLIMEVR_UDP_PORT").is_some();
    let initial_udp_port = if udp_port_pinned {
        options.udp_tracker_port
    } else {
        snapshot.settings().tracker_port()
    };
    let udp_endpoint = format!("{bind_host}:{initial_udp_port}");
    let udp = udp_server::bind(initial_udp_port, bind_loopback_only)
        .map_err(|error| StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error))?;
    let udp_addr = udp
        .local_addr()
        .map_err(|error| StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error))?;
    let solarxr_ws = options
        .solarxr_ws_port
        .map(|port| {
            let ws_endpoint = format!("{bind_host}:{port}");
            bridges::bind_tcp(port, bind_loopback_only)
                .map_err(|error| StartupError::new(StartupStage::SolarXrWsBind, ws_endpoint, error))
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
    let ws_compat_disabled =
        std::env::var_os("DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT").is_some_and(|val| !val.is_empty());
    let (solarxr_ws_compat, solarxr_ws_compat_addr, solarxr_ws_compat_error) =
        if !ws_compat_disabled
            && let Some(primary_port) = options.solarxr_ws_port
            && let Some(compat_port) = options.solarxr_ws_compat_port
            && (compat_port == 0
                || (compat_port != primary_port
                    && solarxr_ws_addr.is_none_or(|addr| addr.port() != compat_port)))
        {
            match bridges::bind_tcp(compat_port, bind_loopback_only) {
                Ok(listener) => match listener.local_addr() {
                    Ok(addr) => (Some(listener), Some(addr), None),
                    Err(err) => (None, None, Some((compat_port, err.to_string()))),
                },
                Err(err) => (None, None, Some((compat_port, err.to_string()))),
            }
        } else {
            (None, None, None)
        };
    let ipc = options
        .enable_desktop_ipc
        .then(|| {
            bridges::DesktopIpc::bind(&options.config_dir).map_err(|error| {
                let endpoint = bridges::desktop_ipc_socket_path(&options.config_dir);
                StartupError::new(
                    StartupStage::DesktopIpcBind,
                    endpoint.display().to_string(),
                    error,
                )
            })
        })
        .transpose()?;

    Ok(BoundEndpoints {
        udp,
        udp_addr,
        solarxr_ws,
        solarxr_ws_addr,
        solarxr_ws_compat,
        solarxr_ws_compat_addr,
        solarxr_ws_compat_error,
        ipc,
        bind_loopback_only,
        udp_port_pinned,
    })
}

fn log_startup_banner(
    logs: &ServerLogBuffer,
    config_dir: &Path,
    snapshot: &PersistentSnapshot,
    endpoints: &BoundEndpoints,
) {
    logs.info(
        "runtime",
        format!(
            "{} server starting (UDP {}, config {})",
            crate::brand::APP_NAME,
            endpoints.udp_addr,
            config_dir.display()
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
    if let Some(ws_addr) = endpoints.solarxr_ws_addr {
        logs.info("solarxr-ws", format!("Listening on {ws_addr}"));
    }
    if let Some(compat_addr) = endpoints.solarxr_ws_compat_addr {
        logs.info(
            "solarxr-ws",
            format!("Listening on SlimeVR compat {compat_addr}"),
        );
    } else if let Some((port, err)) = &endpoints.solarxr_ws_compat_error {
        logs.info(
            "solarxr-ws",
            format!(
                "SlimeVR compat WebSocket port {port} unavailable ({err}); continuing on primary port"
            ),
        );
    }
    if let Some(ipc) = &endpoints.ipc {
        #[cfg(windows)]
        {
            let primary = bridges::desktop_ipc_socket_path(config_dir);
            if ipc.path() != primary {
                logs.warn(
                    "desktop-ipc",
                    format!(
                        "{} refused connections; keeping the file and using the fallback socket",
                        primary.display()
                    ),
                );
            }
        }
        logs.info(
            "desktop-ipc",
            format!("Listening on {}", ipc.path().display()),
        );
        if let Some(compat_path) = ipc.compat_path() {
            logs.info(
                "desktop-ipc",
                format!("Listening on SlimeVR compat {}", compat_path.display()),
            );
        } else if let Some(err) = ipc.compat_error() {
            let compat = bridges::desktop_ipc_compat_socket_path(config_dir);
            logs.info(
                "desktop-ipc",
                format!(
                    "SlimeVR compat IPC {} unavailable ({err}); continuing on primary socket",
                    compat.display()
                ),
            );
        }
    }
}

fn build_control(
    options: &HostOptions,
    snapshot: &PersistentSnapshot,
    logs: &Arc<ServerLogBuffer>,
    endpoints: &BoundEndpoints,
) -> Arc<Control> {
    Arc::new(Control {
        epoch: Instant::now(),
        epoch_os_ns: crate::os_clock::os_monotonic_ns(),
        stopping: AtomicBool::new(false),
        bind_loopback_only: endpoints.bind_loopback_only,
        udp_port_pinned: endpoints.udp_port_pinned,
        ui_fast_overview: AtomicUsize::new(0),
        fast_subscribers: AtomicUsize::new(0),
        next_session: AtomicU64::new(1),
        persisted_gen: AtomicU64::new(1),
        failed_save_revision: AtomicU64::new(0),
        logs: Arc::clone(logs),
        admission: Mutex::new(AdmissionState {
            capture: Default::default(),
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
        ready: Default::default(),
        capacity: Condvar::new(),
        stop_mutex: Mutex::new(()),
        stop_cvar: Condvar::new(),
        observer_wake_gen: AtomicU64::new(0),
        desktop_ipc_waker: options
            .enable_desktop_ipc
            .then(bridges::DesktopIpcWaker::new)
            .and_then(Result::ok),
    })
}

fn spawn_autobone_worker(
    core: &mut TrackingCore,
    control: &Arc<Control>,
    logs: &ServerLogBuffer,
) -> (Option<Sender<AutoBoneWorkerMsg>>, Option<Worker>) {
    let (autobone_tx_end, autobone_rx) = mpsc::channel();
    let autobone_control = Arc::clone(control);
    match thread::Builder::new()
        .name("dangofbt-autobone".into())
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
    }
}

/// Owns all live server workers and drains them on shutdown.
#[derive(Debug)]
pub struct RunningServer {
    pub(super) handle: EngineHandle,
    udp_addr: SocketAddr,
    solarxr_ws_addr: Option<SocketAddr>,
    solarxr_ws_compat_addr: Option<SocketAddr>,
    ipc_path: Option<PathBuf>,
    ipc_compat_path: Option<PathBuf>,
    workers: Vec<Worker>,
}

impl RunningServer {
    /// Loads configuration, binds enabled transports, and starts tracking.
    pub fn start(options: HostOptions) -> HostResult<Self> {
        Self::start_with_binding_trial(options, None)
    }

    /// Runs a session-only OSC trial for the initial wearer, without changing any routes.
    pub fn start_with_binding_trial(
        options: HostOptions,
        trial: Option<Arc<bridges::vrchat_trial::Trial>>,
    ) -> HostResult<Self> {
        let (store, snapshot, mut core) = load_tracking_core(&options.config_dir)?;
        let endpoints = bind_network_endpoints(&options, &snapshot)?;

        let logs = Arc::new(ServerLogBuffer::with_log_dir(&options.config_dir));
        let handoff_path = options.config_dir.join(SESSION_HANDOFF_FILE);
        match std::fs::read_to_string(&handoff_path) {
            Ok(raw) => match std::fs::remove_file(&handoff_path) {
                Ok(()) => {
                    if snapshot.settings().driver_keep_output_on_exit() {
                        match SessionHandoff::from_json(&raw) {
                            Ok(handoff) if handoff.is_fresh(unix_now_ms()) => {
                                core.install_pending_handoff(handoff, MonoTime::ZERO);
                            }
                            Ok(_) => {}
                            Err(err) => {
                                logs.warn(
                                    "host",
                                    format!("Ignoring invalid {}: {err}", handoff_path.display()),
                                );
                            }
                        }
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => {
                    logs.warn(
                        "host",
                        format!(
                            "Failed to remove {}: {err}; skipping session handoff restore",
                            handoff_path.display()
                        ),
                    );
                }
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => {
                logs.warn(
                    "host",
                    format!("Failed to read {}: {err}", handoff_path.display()),
                );
                let _ = std::fs::remove_file(&handoff_path);
            }
        }

        let run_host_checklist = options.enable_desktop_ipc
            && std::env::var_os("DANGOFBT_DISABLE_HOST_CHECKLIST").is_none()
            && std::env::var_os("SLIMEVR_DISABLE_HOST_CHECKLIST").is_none();
        let (mut overview, initial_checklist) = core.project_overview_and_checklist();
        overview.checklist_checking = run_host_checklist;
        let profile_catalog = core.profile_catalog();
        let mut vrc_osc = bridges::VrchatOscSharedState::default();
        vrc_osc.with_game(|game, id| game.sync(core.game_offsets(), core.game_avatars(), id));
        if let Some(trial) = trial {
            vrc_osc.binding_trial = Some((overview.profile_epoch, trial));
        }
        log_startup_banner(&logs, &options.config_dir, &snapshot, &endpoints);

        let pose = PosePool::new(PoseFrame {
            sequence: 0,
            profile_epoch: overview.profile_epoch,
            topology_revision: core.topology_log().latest().topology_revision,
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        });
        let control = build_control(&options, &snapshot, &logs, &endpoints);
        let (autobone_tx, autobone_worker) = spawn_autobone_worker(&mut core, &control, &logs);

        let calibration_status = core.calibration_status();
        let connection_health = core.connection_health();
        let handle = EngineHandle {
            inner: Arc::new(EngineShared {
                config_dir: options.config_dir.clone(),
                control: Arc::clone(&control),
                logs: Arc::clone(&logs),
                pose: pose.reader(),
                overview: Mutex::new((
                    core.overview_revision(),
                    Arc::new(overview),
                    core.urgent_overview_revision(),
                )),
                checklist: Mutex::new(initial_checklist),
                calibration_status: Mutex::new(calibration_status),
                calibration_observer: Default::default(),
                connection_health: Mutex::new(connection_health),
                profile_catalog: Mutex::new(profile_catalog),
                topology: Mutex::new(BridgeTopologyLog::new(
                    TOPOLOGY_CAPACITY,
                    core.topology_log().latest().clone(),
                )),
                telemetry: Mutex::new(BTreeMap::new()),
                tickets: Mutex::new(BTreeMap::new()),
                force_oscquery: options.enable_oscquery,
                oscquery_addr: Mutex::new(None),
                vrc_osc,
                vmc: bridges::VmcSharedState::default(),
                firmware: FirmwareManager::default(),
                hid_firmware: Default::default(),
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
                driver_fallback_status: Mutex::new(
                    super::types::DriverFallbackStatusSnapshot::default(),
                ),
                native_hand_missing: Mutex::default(),
            }),
        };

        let enable_hid = cfg!(feature = "hid") && options.enable_hid;
        let mut server = Self {
            handle,
            udp_addr: endpoints.udp_addr,
            solarxr_ws_addr: endpoints.solarxr_ws_addr,
            solarxr_ws_compat_addr: endpoints.solarxr_ws_compat_addr,
            ipc_path: endpoints.ipc.as_ref().map(|ipc| ipc.path().to_owned()),
            ipc_compat_path: endpoints
                .ipc
                .as_ref()
                .and_then(|ipc| ipc.compat_path().map(Path::to_path_buf)),
            workers: Vec::with_capacity(10 + usize::from(enable_hid)),
        };
        if let Some(worker) = autobone_worker {
            server.workers.push(worker);
        }
        server.spawn_workers(
            snapshot,
            store,
            core,
            pose,
            endpoints.udp,
            endpoints.solarxr_ws,
            endpoints.solarxr_ws_compat,
            endpoints.ipc,
            enable_hid,
            run_host_checklist,
        )?;
        Ok(server)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "startup handoff bundles pre-bound sockets and core handles"
    )]
    fn spawn_workers(
        &mut self,
        snapshot: PersistentSnapshot,
        store: ConfigStore,
        core: TrackingCore,
        pose: PosePool,
        udp: UdpSocket,
        solarxr_ws: Option<TcpListener>,
        solarxr_ws_compat: Option<TcpListener>,
        ipc: Option<bridges::DesktopIpc>,
        enable_hid: bool,
        run_host_checklist: bool,
    ) -> HostResult<()> {
        let control = Arc::clone(&self.handle.inner.control);
        let logs = Arc::clone(&self.handle.inner.logs);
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
            logs,
            Arc::clone(&self.handle.inner.bvh_status),
            on_bvh_stopped,
        );
        let solver = SolverSink {
            capture: Default::default(),
            restart_game_pose: false,
            inner: Arc::clone(&self.handle.inner),
            pose,
            saves: Some(saves),
            forget_wifi,
            bridge_changed,
            bvh,
            pending_replies: Vec::new(),
        };
        self.spawn_core_workers(store, jobs, core, solver, recorder)?;
        self.spawn_transport_workers(udp, forgotten_devices, ipc, solarxr_ws, solarxr_ws_compat)?;
        self.spawn_supervisor_and_observers(
            snapshot,
            bridge_changes,
            enable_hid,
            run_host_checklist,
        )?;
        Ok(())
    }

    fn spawn_core_workers(
        &mut self,
        store: ConfigStore,
        jobs: SaveReceiver,
        core: TrackingCore,
        solver: SolverSink,
        recorder: bridges::RecordingWorker,
    ) -> HostResult<()> {
        let save_control = Arc::clone(&self.handle.inner.control);
        self.spawn("dangofbt-config", move || {
            super::saver::run_saver(store, jobs, save_control)
        })?;
        self.spawn("dangofbt-solver", move || run_solver(core, solver))?;
        self.spawn("dangofbt-bvh", move || recorder.run().map_err(Into::into))?;
        Ok(())
    }

    fn spawn_transport_workers(
        &mut self,
        udp: UdpSocket,
        forgotten_devices: Receiver<Box<str>>,
        ipc: Option<bridges::DesktopIpc>,
        solarxr_ws: Option<TcpListener>,
        solarxr_ws_compat: Option<TcpListener>,
    ) -> HostResult<()> {
        let udp_ingress = self.mint_ingress(TransportOrigin::Udp);
        let udp_control = Arc::clone(&self.handle.inner.control);
        self.spawn("dangofbt-udp", move || {
            udp_server::run(udp, udp_ingress, &udp_control, forgotten_devices).map_err(Into::into)
        })?;
        let driver_registry = Arc::new(crate::solarxr_rpc::DriverRegistry::new());
        if let Some(ipc) = ipc {
            let control = Arc::clone(&self.handle.inner.control);
            let engine = self.handle();
            let driver_ingress = self.mint_ingress(TransportOrigin::Driver);
            let driver_registry = Arc::clone(&driver_registry);
            self.spawn("dangofbt-ipc", move || {
                ipc.run(&control, &engine, driver_ingress, driver_registry)
                    .map_err(Into::into)
            })?;
        }
        if let Some(ws) = solarxr_ws {
            let control = Arc::clone(&self.handle.inner.control);
            let engine = self.handle();
            let driver_ingress = self.mint_ingress(TransportOrigin::Driver);
            let driver_registry = Arc::clone(&driver_registry);
            self.spawn("dangofbt-solarxr-ws", move || {
                solarxr_ws::run(ws, &control, &engine, driver_ingress, driver_registry)
                    .map_err(Into::into)
            })?;
        }
        if let Some(ws_compat) = solarxr_ws_compat {
            let control = Arc::clone(&self.handle.inner.control);
            let engine = self.handle();
            let driver_ingress = self.mint_ingress(TransportOrigin::Driver);
            let driver_registry = Arc::clone(&driver_registry);
            self.spawn("dangofbt-solarxr-ws-compat", move || {
                solarxr_ws::run(
                    ws_compat,
                    &control,
                    &engine,
                    driver_ingress,
                    driver_registry,
                )
                .map_err(Into::into)
            })?;
        }
        Ok(())
    }

    fn spawn_supervisor_and_observers(
        &mut self,
        snapshot: PersistentSnapshot,
        bridge_changes: Receiver<()>,
        enable_hid: bool,
        run_host_checklist: bool,
    ) -> HostResult<()> {
        let mut supervisor = BridgeSupervisor {
            engine: self.handle(),
            previous: None,
            active: [None, None],
        };
        supervisor.apply(snapshot);
        self.spawn("dangofbt-osc-supervisor", move || {
            while bridge_changes.recv().is_ok() && !supervisor.engine.inner.control.is_stopping() {
                supervisor.apply(supervisor.engine.persistent_snapshot());
            }
            Ok(())
        })?;
        #[cfg(feature = "hid")]
        if enable_hid {
            let ingress = self.mint_ingress(TransportOrigin::HidLegacy);
            let control = Arc::clone(&self.handle.inner.control);
            self.spawn("dangofbt-hid-watcher", move || {
                crate::hid_hardware::run_hid_watcher(ingress, control);
                Ok(())
            })?;
        }
        #[cfg(not(feature = "hid"))]
        let _ = enable_hid;
        if run_host_checklist {
            let engine = self.handle();
            let control = Arc::clone(&self.handle.inner.control);
            self.spawn("dangofbt-env", move || {
                run_host_checklist_observer(&engine, &control);
                Ok(())
            })?;
        }
        Ok(())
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

    /// Returns the legacy SlimeVR-compatible SolarXR WebSocket listener address when bound.
    #[must_use]
    pub const fn solarxr_ws_compat_addr(&self) -> Option<SocketAddr> {
        self.solarxr_ws_compat_addr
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

    /// The bound primary `DangoFBTRpc` path, when desktop IPC is enabled.
    #[must_use]
    pub fn ipc_path(&self) -> Option<&Path> {
        self.ipc_path.as_deref()
    }

    /// The bound legacy `SlimeVRRpc` compatibility path, when desktop IPC compat is active.
    #[must_use]
    pub fn ipc_compat_path(&self) -> Option<&Path> {
        self.ipc_compat_path.as_deref()
    }

    /// Adds a VRChat input listener and pose sender. Returns the bound input address.
    pub fn start_vrchat_osc(
        &mut self,
        input: SocketAddr,
        output: SocketAddr,
    ) -> HostResult<SocketAddr> {
        self.start_pose_bridge(
            OscBridgeMode::VrChat {
                oscquery: false,
                avatar_info: false,
                tracking: true,
            },
            input,
            output,
        )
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

    fn signal_shutdown(&self) {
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
    }

    fn join_workers(&mut self) -> HostResult<()> {
        let mut result = Ok(());
        for worker in self.workers.drain(..) {
            let name = worker
                .thread()
                .name()
                .unwrap_or("dangofbt worker")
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

    fn stop(&mut self) -> HostResult<()> {
        if self.workers.is_empty() {
            return Ok(());
        }
        self.signal_shutdown();
        let result = self.join_workers();
        self.handle.inner.firmware.shutdown();
        result
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
