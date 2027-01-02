use std::fmt;
use std::io;
#[cfg(feature = "bridge-solarxr-ws")]
use std::net::TcpListener;
#[cfg(feature = "transport-udp")]
use std::net::UdpSocket;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
#[cfg(feature = "bvh")]
use std::num::NonZeroU64;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
#[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
use std::sync::mpsc::Receiver;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

#[cfg(feature = "bridge-osc")]
use dangofbt_bridge_osc::{
    VRCHAT_OSC_ORIGIN, VRCHAT_OSC_THREAD_NAME, VrchatOscBridgeConfig, VrchatOscPoseBridge,
    VrchatOscSharedState, vrchat_trial,
};
#[cfg(any(feature = "bridge-solarxr-ipc", feature = "bridge-solarxr-ws"))]
use dangofbt_bridge_solarxr::DriverRegistry;
#[cfg(feature = "bridge-solarxr-ws")]
use dangofbt_bridge_solarxr::SolarXrWsBridge;
#[cfg(feature = "bridge-solarxr-ipc")]
use dangofbt_bridge_solarxr::{
    DesktopIpc, DesktopIpcBridge, desktop_ipc_compat_socket_path, desktop_ipc_socket_path,
};
#[cfg(feature = "bridge-vmc")]
use dangofbt_bridge_vmc::{
    VMC_THREAD_NAME, VmcPoseBridge, VmcPoseConfig, VmcSharedState, parse_vrm_offsets,
};
#[cfg(feature = "device-ota")]
use dangofbt_device_tools::FirmwareManager;
#[cfg(feature = "bvh")]
use dangofbt_domain::Command;
use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseFrame, PoseTime, TransportOrigin};
#[cfg(feature = "bvh")]
use dangofbt_engine::WorldInput;
use dangofbt_engine::{BridgeTopologyLog, PosePool, SessionHandoff, TrackingCore};
#[cfg(feature = "bvh")]
use dangofbt_host_core::BvhRecordingStatus;
#[cfg(feature = "transport-slimenrf-legacy-ext")]
use dangofbt_host_core::HidFirmwareBridge;
#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
use dangofbt_host_core::HidTapBridge;
#[cfg(feature = "bridge-solarxr-ws")]
use dangofbt_host_core::bind_tcp;
use dangofbt_host_core::{
    AutoBoneWorkerMsg, Control, CoreHandle, CoreShared, EgressBridge, EgressContext,
    GameRoutingState, HostOptions, HostResult, IngressContext, IngressPort, IngressTransport,
    OutputAvailability, ServerLogBuffer, StartupError, StartupStage, brand,
};
use dangofbt_protocol::DEFAULT_UDP_TRACKER_PORT;
use dangofbt_solver::SkeletonSolver;
use dangofbt_state::{ConfigStore, PersistentSnapshot};
#[cfg(feature = "steamvr")]
use dangofbt_steamvr::BindingsProviderStateHandle;
#[cfg(feature = "transport-slimenrf-legacy-ext")]
use dangofbt_transport_slimenrf::FirmwareRoutes;
#[cfg(all(
    feature = "hid",
    any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    )
))]
use dangofbt_transport_slimenrf::SlimeNrfHidTransport;
#[cfg(feature = "transport-udp")]
use dangofbt_transport_udp::UdpTransport;

#[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
use super::bridge_supervisor::BridgeSupervisor;
use super::checklist::run_host_checklist_observer;
use super::handle::{EngineHandle, HostServices};
use super::saver::{SESSION_HANDOFF_FILE, SaveReceiver, SaveSender, save_queue};
use super::solver_worker::{SolverSink, run_autobone_worker, run_solver, unix_now_ms};
#[cfg(feature = "bvh")]
use crate::bridges;

const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).unwrap();

type Worker = JoinHandle<HostResult<()>>;

struct BoundEndpoints {
    #[cfg(feature = "transport-udp")]
    udp: Option<UdpSocket>,
    udp_addr: SocketAddr,
    #[cfg(feature = "bridge-solarxr-ws")]
    solarxr_ws: Option<TcpListener>,
    solarxr_ws_addr: Option<SocketAddr>,
    #[cfg(feature = "bridge-solarxr-ws")]
    solarxr_ws_compat: Option<TcpListener>,
    solarxr_ws_compat_addr: Option<SocketAddr>,
    #[cfg(feature = "bridge-solarxr-ws")]
    solarxr_ws_compat_error: Option<(u16, String)>,
    #[cfg(feature = "bridge-solarxr-ipc")]
    ipc: Option<DesktopIpc>,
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
    bind_udp: bool,
) -> HostResult<BoundEndpoints> {
    let bind_loopback_only = options.bind_loopback_only
        || std::env::var_os("DANGOFBT_BIND_LOOPBACK").is_some()
        || std::env::var_os("SLIMEVR_BIND_LOOPBACK").is_some();
    #[cfg(any(feature = "transport-udp", feature = "bridge-solarxr-ws"))]
    let bind_host = if bind_loopback_only {
        "127.0.0.1"
    } else {
        "0.0.0.0"
    };
    let udp_port_pinned = options.udp_tracker_port == 0
        || options.udp_tracker_port != DEFAULT_UDP_TRACKER_PORT
        || std::env::var_os("DANGOFBT_UDP_PORT").is_some()
        || std::env::var_os("SLIMEVR_UDP_PORT").is_some();

    #[cfg(feature = "transport-udp")]
    let (udp, udp_addr) = if bind_udp {
        let initial_udp_port = if udp_port_pinned {
            options.udp_tracker_port
        } else {
            snapshot.settings().tracker_port()
        };
        let udp_endpoint = format!("{bind_host}:{initial_udp_port}");
        let udp = dangofbt_transport_udp::bind(initial_udp_port, bind_loopback_only).map_err(
            |error| StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error),
        )?;
        let udp_addr = udp.local_addr().map_err(|error| {
            StartupError::new(StartupStage::UdpTrackerBind, &udp_endpoint, error)
        })?;
        (Some(udp), udp_addr)
    } else {
        let ip = if bind_loopback_only {
            Ipv4Addr::LOCALHOST
        } else {
            Ipv4Addr::UNSPECIFIED
        };
        (None, SocketAddr::V4(SocketAddrV4::new(ip, 0)))
    };
    #[cfg(not(feature = "transport-udp"))]
    let udp_addr = {
        let _ = (snapshot, bind_udp);
        let ip = if bind_loopback_only {
            Ipv4Addr::LOCALHOST
        } else {
            Ipv4Addr::UNSPECIFIED
        };
        SocketAddr::V4(SocketAddrV4::new(ip, 0))
    };

    #[cfg(feature = "bridge-solarxr-ws")]
    let (
        solarxr_ws,
        solarxr_ws_addr,
        solarxr_ws_compat,
        solarxr_ws_compat_addr,
        solarxr_ws_compat_error,
    ) = {
        let solarxr_ws = options
            .solarxr_ws_port
            .map(|port| {
                let ws_endpoint = format!("{bind_host}:{port}");
                bind_tcp(port, bind_loopback_only).map_err(|error| {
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
        let ws_compat_disabled = std::env::var_os("DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT")
            .is_some_and(|val| !val.is_empty());
        let (solarxr_ws_compat, solarxr_ws_compat_addr, solarxr_ws_compat_error) =
            if !ws_compat_disabled
                && let Some(primary_port) = options.solarxr_ws_port
                && let Some(compat_port) = options.solarxr_ws_compat_port
                && (compat_port == 0
                    || (compat_port != primary_port
                        && solarxr_ws_addr.is_none_or(|addr| addr.port() != compat_port)))
            {
                match bind_tcp(compat_port, bind_loopback_only) {
                    Ok(listener) => match listener.local_addr() {
                        Ok(addr) => (Some(listener), Some(addr), None),
                        Err(err) => (None, None, Some((compat_port, err.to_string()))),
                    },
                    Err(err) => (None, None, Some((compat_port, err.to_string()))),
                }
            } else {
                (None, None, None)
            };
        (
            solarxr_ws,
            solarxr_ws_addr,
            solarxr_ws_compat,
            solarxr_ws_compat_addr,
            solarxr_ws_compat_error,
        )
    };
    #[cfg(not(feature = "bridge-solarxr-ws"))]
    let (solarxr_ws_addr, solarxr_ws_compat_addr) = (None, None);

    #[cfg(feature = "bridge-solarxr-ipc")]
    let ipc = options
        .enable_desktop_ipc
        .then(|| {
            DesktopIpc::bind(&options.config_dir).map_err(|error| {
                let endpoint = desktop_ipc_socket_path(&options.config_dir);
                StartupError::new(
                    StartupStage::DesktopIpcBind,
                    endpoint.display().to_string(),
                    error,
                )
            })
        })
        .transpose()?;

    Ok(BoundEndpoints {
        #[cfg(feature = "transport-udp")]
        udp,
        udp_addr,
        #[cfg(feature = "bridge-solarxr-ws")]
        solarxr_ws,
        solarxr_ws_addr,
        #[cfg(feature = "bridge-solarxr-ws")]
        solarxr_ws_compat,
        solarxr_ws_compat_addr,
        #[cfg(feature = "bridge-solarxr-ws")]
        solarxr_ws_compat_error,
        #[cfg(feature = "bridge-solarxr-ipc")]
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
            brand::APP_NAME,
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
    #[cfg(feature = "bridge-solarxr-ws")]
    {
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
    }
    #[cfg(feature = "bridge-solarxr-ipc")]
    if let Some(ipc) = &endpoints.ipc {
        #[cfg(windows)]
        {
            let primary = desktop_ipc_socket_path(config_dir);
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
            let compat = desktop_ipc_compat_socket_path(config_dir);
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

#[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
struct OscSupervisorBridge {
    engine: EngineHandle,
    initial_snapshot: PersistentSnapshot,
    bridge_changes: Receiver<()>,
}

#[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
impl EgressBridge for OscSupervisorBridge {
    fn name(&self) -> &'static str {
        "dangofbt-osc-supervisor"
    }

    fn spawn(self: Box<Self>, _ctx: EgressContext) -> HostResult<Option<Worker>> {
        let Self {
            engine,
            initial_snapshot,
            bridge_changes,
        } = *self;
        let mut supervisor = BridgeSupervisor {
            engine,
            previous: None,
            active: [None, None],
        };
        supervisor.apply(initial_snapshot);
        let worker = thread::Builder::new()
            .name("dangofbt-osc-supervisor".into())
            .spawn(move || {
                while bridge_changes.recv().is_ok()
                    && !supervisor.engine.core.control().is_stopping()
                {
                    supervisor.apply(supervisor.engine.persistent_snapshot());
                }
                Ok(())
            })?;
        Ok(Some(worker))
    }
}

/// Configures optional session trials, ingress transports, and egress bridges before startup.
pub struct ServerBuilder {
    options: HostOptions,
    #[cfg(feature = "transport-hid-forward")]
    forwarding: Option<Arc<crate::hid_forward::Forwarding>>,
    #[cfg(feature = "bridge-osc")]
    trial: Option<Arc<vrchat_trial::Trial>>,
    #[cfg(feature = "device-mgmt")]
    device_providers: Vec<Box<dyn crate::DeviceManagementProvider>>,
    #[cfg(feature = "device-mgmt")]
    firmware_lookup: Option<crate::FirmwareLookup>,
    ingress: Vec<Box<dyn IngressTransport>>,
    egress: Vec<Box<dyn EgressBridge>>,
}

impl fmt::Debug for ServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ingress: Vec<&'static str> = self.ingress.iter().map(|t| t.name()).collect();
        let egress: Vec<&'static str> = self.egress.iter().map(|b| b.name()).collect();
        let mut s = f.debug_struct("ServerBuilder");
        s.field("options", &self.options);
        #[cfg(feature = "device-mgmt")]
        s.field("device_providers", &self.device_providers.len());
        #[cfg(feature = "bridge-osc")]
        s.field("has_binding_trial", &self.trial.is_some());
        s.field("ingress", &ingress)
            .field("egress", &egress)
            .finish()
    }
}

impl ServerBuilder {
    fn new(options: HostOptions) -> Self {
        Self {
            options,
            #[cfg(feature = "transport-hid-forward")]
            forwarding: None,
            #[cfg(feature = "bridge-osc")]
            trial: None,
            #[cfg(feature = "device-mgmt")]
            device_providers: Vec::new(),
            #[cfg(feature = "device-mgmt")]
            firmware_lookup: None,
            ingress: Vec::new(),
            egress: Vec::new(),
        }
    }

    /// Runs a session-only VRChat OSC binding trial for the initial wearer.
    #[cfg(feature = "bridge-osc")]
    #[must_use]
    pub fn with_binding_trial(
        mut self,
        trial: impl Into<Option<Arc<vrchat_trial::Trial>>>,
    ) -> Self {
        self.trial = trial.into();
        self
    }

    /// Configure exclusive USB relay mode before starting the physical watcher.
    #[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
    pub fn with_hid_relay(
        mut self,
        target: &str,
        uri: Option<&str>,
        name: &str,
    ) -> io::Result<Self> {
        self.forwarding = Some(Arc::new(crate::hid_forward::Forwarding::headless(
            &self.options.config_dir,
            target,
            uri,
            name,
        )?));
        self.options.enable_hid = true;
        self.options.enable_desktop_ipc = false;
        self.options.solarxr_ws_port = None;
        self.options.solarxr_ws_compat_port = None;
        self.options.udp_tracker_port = 0;
        self.options.auto_allow_unknown_udp = false;
        self.options.bindings_provider_auto_start = false;
        Ok(self)
    }

    /// Adds devices to the same inventory and operation coordinator as built-in transports.
    #[cfg(feature = "device-mgmt")]
    #[must_use]
    pub fn with_device_provider(
        mut self,
        provider: Box<dyn crate::DeviceManagementProvider>,
    ) -> Self {
        self.device_providers.push(provider);
        self
    }

    /// Supplies cached SlimeNRF metadata without issuing USB requests during inspection.
    #[cfg(feature = "device-mgmt")]
    #[must_use]
    pub fn with_firmware_lookup(mut self, lookup: crate::FirmwareLookup) -> Self {
        self.firmware_lookup = Some(lookup);
        self
    }

    /// Registers an additional ingress transport to spawn during startup.
    #[must_use]
    pub fn with_ingress(mut self, transport: impl IngressTransport) -> Self {
        self.ingress.push(Box::new(transport));
        self
    }

    /// Registers an additional egress bridge to spawn during startup.
    #[must_use]
    pub fn with_egress(mut self, bridge: impl EgressBridge) -> Self {
        self.egress.push(Box::new(bridge));
        self
    }

    /// Loads configuration, pre-binds enabled listeners, and starts all workers.
    ///
    /// If any built-in or registered transport/bridge fails to spawn partway through
    /// startup, every already-spawned worker is signaled and joined before returning.
    pub fn start(self) -> HostResult<RunningServer> {
        let Self {
            options,
            #[cfg(feature = "transport-hid-forward")]
            forwarding,
            #[cfg(feature = "bridge-osc")]
            trial,
            #[cfg(feature = "device-mgmt")]
            device_providers,
            #[cfg(feature = "device-mgmt")]
            firmware_lookup,
            ingress: custom_ingress,
            egress: custom_egress,
        } = self;
        #[cfg(feature = "transport-hid-forward")]
        let hid_relay_only = forwarding.is_some();
        #[cfg(not(feature = "transport-hid-forward"))]
        let hid_relay_only = false;

        let (store, snapshot, mut core) = load_tracking_core(&options.config_dir)?;
        #[cfg(any(
            feature = "device-mgmt",
            feature = "device-uf2",
            feature = "device-opendfu",
            feature = "remote-firmware"
        ))]
        let unified_firmware = crate::UnifiedFirmwareHub::new()?;
        let endpoints = bind_network_endpoints(&options, &snapshot, !hid_relay_only)?;

        let logs = Arc::new(ServerLogBuffer::with_log_dir(&options.config_dir));
        let handoff_path = options.config_dir.join(SESSION_HANDOFF_FILE);
        if !hid_relay_only {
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
                                        format!(
                                            "Ignoring invalid {}: {err}",
                                            handoff_path.display()
                                        ),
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
        }

        let run_host_checklist = options.enable_desktop_ipc
            && std::env::var_os("DANGOFBT_DISABLE_HOST_CHECKLIST").is_none()
            && std::env::var_os("SLIMEVR_DISABLE_HOST_CHECKLIST").is_none();
        let (mut overview, initial_checklist) = core.project_overview_and_checklist();
        overview.checklist_checking = run_host_checklist;
        let profile_catalog = core.profile_catalog();
        let game_routing = Arc::new(Mutex::new(GameRoutingState::default()));
        game_routing
            .lock()
            .expect("game routing lock poisoned")
            .sync(core.game_offsets(), core.game_avatars());
        let output_availability = Arc::new(OutputAvailability::default());

        #[cfg(feature = "bridge-osc")]
        let vrc_osc = {
            let mut state = VrchatOscSharedState::with_shared(
                Arc::clone(&game_routing),
                Arc::clone(&output_availability),
            )
            .with_force_oscquery(options.enable_oscquery);
            if let Some(trial) = trial {
                state = state.with_binding_trial(overview.profile_epoch, trial);
            }
            Arc::new(state)
        };
        #[cfg(feature = "bridge-vmc")]
        let vmc = Arc::new(VmcSharedState::with_output_availability(Arc::clone(
            &output_availability,
        )));
        #[cfg(feature = "transport-slimenrf-legacy-ext")]
        let hid_firmware = Arc::new(FirmwareRoutes::default());
        #[cfg(any(
            feature = "transport-slimenrf-legacy",
            feature = "transport-slimenrf-v3"
        ))]
        let hid_tap = dangofbt_transport_slimenrf::hid_receiver::HidTap::default();

        log_startup_banner(&logs, &options.config_dir, &snapshot, &endpoints);

        let pose = PosePool::new(PoseFrame {
            sequence: 0,
            profile_epoch: overview.profile_epoch,
            topology_revision: core.topology_log().latest().topology_revision,
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        });
        let control = Arc::new(Control::new(
            snapshot.clone(),
            Arc::clone(&logs),
            options.auto_allow_unknown_udp,
            endpoints.bind_loopback_only,
            endpoints.udp_port_pinned,
            cfg!(feature = "bridge-solarxr-ipc") && options.enable_desktop_ipc,
        ));
        let (autobone_tx, autobone_worker) = spawn_autobone_worker(&mut core, &control, &logs);

        let calibration_status = core.calibration_status();
        let connection_health = core.connection_health();
        let core_handle = CoreHandle::new(Arc::new(CoreShared::new(
            options.config_dir.clone(),
            Arc::clone(&control),
            Arc::clone(&logs),
            pose.reader(),
            (
                core.overview_revision(),
                Arc::new(overview),
                core.urgent_overview_revision(),
            ),
            initial_checklist,
            calibration_status,
            connection_health,
            profile_catalog,
            BridgeTopologyLog::new(TOPOLOGY_CAPACITY, core.topology_log().latest().clone()),
            game_routing,
            output_availability,
            autobone_tx,
        )));

        #[cfg(feature = "transport-slimenrf-legacy-ext")]
        let _ = core_handle
            .set_hid_firmware_hook(Arc::clone(&hid_firmware) as Arc<dyn HidFirmwareBridge>);
        #[cfg(any(
            feature = "transport-slimenrf-legacy",
            feature = "transport-slimenrf-v3"
        ))]
        let _ = core_handle.set_hid_tap_hook(Arc::new(hid_tap.clone()) as Arc<dyn HidTapBridge>);

        #[cfg(feature = "device-ota")]
        let firmware = Arc::new(FirmwareManager::default());
        #[cfg(feature = "device-mgmt")]
        let hid_control = Arc::new(crate::ReceiverControlRoutes::new());
        #[cfg(feature = "device-mgmt")]
        let hid_log = Arc::new(crate::HidLogBus::new_on_demand());
        #[cfg(feature = "device-mgmt")]
        let unified_firmware = unified_firmware.with_receivers(Arc::clone(&hid_control));
        #[cfg(feature = "device-mgmt")]
        let (device_management, slimenrf) = {
            let mut hub = crate::DeviceManagementHub::new();
            let reader = core_handle.clone();
            let overview: crate::OverviewReader = Arc::new(move || reader.latest_overview());
            let provider =
                crate::SlimeNrfProvider::new(Arc::clone(&hid_control), Arc::clone(&overview))
                    .with_hid_tap(hid_tap.clone())
                    .with_firmware_lookup(
                        firmware_lookup
                            .unwrap_or_else(|| unified_firmware.cached_firmware_lookup()),
                    );
            #[cfg(feature = "serial")]
            let provider = provider.with_serial_console(Arc::new(
                dangofbt_device_tools::serial_console::SerialReceiverConsole(Arc::clone(
                    &hid_control,
                )),
            ));
            let slimenrf = super::handle::ManagedSlimeNrf::new(provider);
            hub.register_provider(Box::new(slimenrf.clone()));
            let peers = core_handle.clone();
            let commands = core_handle.clone();
            hub.register_provider(Box::new(crate::EspWifiProvider::new(
                overview,
                move || peers.udp_peer_addrs(),
                move |command| commands.submit_command(command)?.wait_blocking(),
            )));
            for provider in device_providers {
                hub.register_provider(provider);
            }
            (Arc::new(hub), slimenrf)
        };

        let (saves, jobs, save_flusher) = save_queue();

        let services = Arc::new(HostServices {
            save_flusher,
            #[cfg(feature = "transport-hid-forward")]
            forwarding: forwarding.unwrap_or_else(|| {
                Arc::new(crate::hid_forward::Forwarding::load(&options.config_dir))
            }),
            #[cfg(feature = "bridge-osc")]
            vrc_osc,
            #[cfg(feature = "bridge-vmc")]
            vmc,
            #[cfg(any(
                feature = "device-mgmt",
                feature = "device-uf2",
                feature = "device-opendfu",
                feature = "remote-firmware"
            ))]
            unified_firmware: Arc::new(
                unified_firmware.with_esp(Arc::clone(&firmware), &core_handle),
            ),
            #[cfg(feature = "device-ota")]
            firmware,
            #[cfg(feature = "device-mgmt")]
            device_management,
            #[cfg(feature = "device-mgmt")]
            slimenrf,
            #[cfg(feature = "device-mgmt")]
            hid_control,
            #[cfg(feature = "dev-tools")]
            hid_log_service: Mutex::new(crate::HidLogService::new(Arc::clone(&hid_log))),
            #[cfg(feature = "dev-tools")]
            raw_capture: Mutex::new(None),
            #[cfg(feature = "dev-tools")]
            vqf_replay: Mutex::new(None),
            #[cfg(feature = "device-mgmt")]
            hid_log,
            #[cfg(feature = "transport-slimenrf-legacy-ext")]
            hid_firmware,
            #[cfg(any(
                feature = "transport-slimenrf-legacy",
                feature = "transport-slimenrf-v3"
            ))]
            hid_tap,
            #[cfg(feature = "bvh")]
            bvh_status: Arc::new(Mutex::new(BvhRecordingStatus::default())),
            #[cfg(feature = "steamvr")]
            bindings_provider: BindingsProviderStateHandle::new(
                options.bindings_provider_auto_start,
            ),
        });

        let handle = EngineHandle {
            core: core_handle,
            services,
        };

        let enable_hid = cfg!(all(
            feature = "hid",
            any(
                feature = "transport-slimenrf-legacy",
                feature = "transport-slimenrf-v3"
            )
        )) && options.enable_hid;

        #[cfg(feature = "bridge-solarxr-ipc")]
        let (ipc_path, ipc_compat_path) = (
            endpoints.ipc.as_ref().map(|ipc| ipc.path().to_owned()),
            endpoints
                .ipc
                .as_ref()
                .and_then(|ipc| ipc.compat_path().map(Path::to_path_buf)),
        );
        #[cfg(not(feature = "bridge-solarxr-ipc"))]
        let (ipc_path, ipc_compat_path) = (None, None);

        let mut server = RunningServer {
            handle,
            #[cfg(feature = "device-mgmt")]
            enable_hid: options.enable_hid,
            udp_addr: endpoints.udp_addr,
            solarxr_ws_addr: endpoints.solarxr_ws_addr,
            solarxr_ws_compat_addr: endpoints.solarxr_ws_compat_addr,
            ipc_path,
            ipc_compat_path,
            workers: Vec::with_capacity(
                10 + usize::from(enable_hid) + custom_ingress.len() + custom_egress.len(),
            ),
        };
        if let Some(worker) = autobone_worker {
            server.workers.push(worker);
        }
        if let Err(err) = server.spawn_workers(
            snapshot,
            store,
            saves,
            jobs,
            core,
            pose,
            endpoints,
            enable_hid,
            !hid_relay_only,
            run_host_checklist,
            custom_ingress,
            custom_egress,
        ) {
            let _ = server.stop();
            return Err(err);
        }
        Ok(server)
    }
}

/// Owns all live server workers and drains them on shutdown.
#[derive(Debug)]
pub struct RunningServer {
    pub(super) handle: EngineHandle,
    #[cfg(feature = "device-mgmt")]
    enable_hid: bool,
    udp_addr: SocketAddr,
    solarxr_ws_addr: Option<SocketAddr>,
    solarxr_ws_compat_addr: Option<SocketAddr>,
    ipc_path: Option<PathBuf>,
    ipc_compat_path: Option<PathBuf>,
    workers: Vec<Worker>,
}

impl RunningServer {
    /// Creates a [`ServerBuilder`] for registering custom transports, bridges, or trials.
    #[must_use]
    pub fn builder(options: HostOptions) -> ServerBuilder {
        ServerBuilder::new(options)
    }

    /// Loads configuration, binds enabled transports, and starts tracking.
    pub fn start(options: HostOptions) -> HostResult<Self> {
        Self::builder(options).start()
    }

    /// Runs a session-only OSC trial for the initial wearer, without changing any routes.
    #[cfg(feature = "bridge-osc")]
    pub fn start_with_binding_trial(
        options: HostOptions,
        trial: Option<Arc<vrchat_trial::Trial>>,
    ) -> HostResult<Self> {
        Self::builder(options).with_binding_trial(trial).start()
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "startup handoff bundles pre-bound sockets, core handles, and registered workers"
    )]
    fn spawn_workers(
        &mut self,
        snapshot: PersistentSnapshot,
        store: ConfigStore,
        saves: SaveSender,
        jobs: SaveReceiver,
        core: TrackingCore,
        pose: PosePool,
        endpoints: BoundEndpoints,
        enable_hid: bool,
        enable_bridges: bool,
        run_host_checklist: bool,
        custom_ingress: Vec<Box<dyn IngressTransport>>,
        custom_egress: Vec<Box<dyn EgressBridge>>,
    ) -> HostResult<()> {
        #[cfg(feature = "transport-udp")]
        let (forget_wifi, forgotten_devices) = mpsc::channel();
        #[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
        let (bridge_changed, bridge_changes) = mpsc::sync_channel(1);
        #[cfg(not(any(feature = "bridge-osc", feature = "bridge-vmc")))]
        let _ = (snapshot, enable_bridges);

        #[cfg(feature = "bvh")]
        let (bvh, recorder) = {
            let bvh_control = Arc::clone(self.handle.core.control());
            let on_bvh_stopped: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                let _ = bvh_control.admit(
                    WorldInput::Command {
                        ticket_id: NonZeroU64::MAX,
                        command: Command::StopBvhRecording,
                    },
                    false,
                );
            });
            bridges::recording_queue(
                self.handle.core.log_buffer(),
                Arc::clone(&self.handle.services.bvh_status),
                on_bvh_stopped,
            )
        };

        let solver = SolverSink {
            capture: Default::default(),
            restart_game_pose: false,
            core: self.handle.core.clone(),
            pose,
            saves: Some(saves),
            #[cfg(feature = "transport-udp")]
            forget_wifi,
            #[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
            bridge_changed,
            #[cfg(feature = "bvh")]
            bvh,
            pending_replies: Vec::new(),
        };
        self.spawn_core_workers(
            store,
            jobs,
            core,
            solver,
            #[cfg(feature = "bvh")]
            recorder,
        )?;

        #[cfg(feature = "transport-udp")]
        if let Some(udp) = endpoints.udp {
            self.spawn_ingress(Box::new(UdpTransport::new(udp, forgotten_devices)))?;
        }

        #[cfg(any(feature = "bridge-solarxr-ipc", feature = "bridge-solarxr-ws"))]
        let driver_registry = Arc::new(DriverRegistry::new());
        #[cfg(feature = "bridge-solarxr-ipc")]
        if let Some(ipc) = endpoints.ipc {
            self.spawn_egress(Box::new(DesktopIpcBridge::new(
                ipc,
                Arc::clone(&driver_registry),
            )))?;
        }
        #[cfg(feature = "bridge-solarxr-ws")]
        if let Some(listener) = endpoints.solarxr_ws {
            self.spawn_egress(Box::new(SolarXrWsBridge::new(
                "dangofbt-solarxr-ws",
                listener,
                Arc::clone(&driver_registry),
            )))?;
        }
        #[cfg(feature = "bridge-solarxr-ws")]
        if let Some(listener) = endpoints.solarxr_ws_compat {
            self.spawn_egress(Box::new(SolarXrWsBridge::new(
                "dangofbt-solarxr-ws-compat",
                listener,
                driver_registry,
            )))?;
        }
        #[cfg(not(any(
            feature = "transport-udp",
            feature = "bridge-solarxr-ipc",
            feature = "bridge-solarxr-ws"
        )))]
        let _ = endpoints;

        #[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
        if enable_bridges {
            self.spawn_egress(Box::new(OscSupervisorBridge {
                engine: self.handle(),
                initial_snapshot: snapshot,
                bridge_changes,
            }))?;
        }

        #[cfg(all(
            feature = "hid",
            any(
                feature = "transport-slimenrf-legacy",
                feature = "transport-slimenrf-v3"
            )
        ))]
        if enable_hid {
            let transport =
                SlimeNrfHidTransport::new().with_hid_tap(self.handle.services.hid_tap.clone());
            #[cfg(feature = "transport-slimenrf-legacy-ext")]
            let transport =
                transport.with_firmware_routes(Arc::clone(&self.handle.services.hid_firmware));
            #[cfg(feature = "device-mgmt")]
            let transport = transport
                .with_control_routes(self.handle.hid_control_routes())
                .with_hid_log(self.handle.hid_log_bus());
            #[cfg(feature = "transport-hid-forward")]
            let transport = transport.with_routing(self.handle.hid_forwarding());
            self.spawn_ingress(Box::new(transport))?;
        }
        #[cfg(not(all(
            feature = "hid",
            any(
                feature = "transport-slimenrf-legacy",
                feature = "transport-slimenrf-v3"
            )
        )))]
        let _ = enable_hid;

        #[cfg(feature = "transport-hid-forward")]
        self.spawn_ingress(Box::new(crate::hid_forward::HidForwardTransport {
            service: self.handle.hid_forwarding(),
            firmware: Arc::clone(&self.handle.services.hid_firmware),
            tap: self.handle.services.hid_tap.clone(),
            #[cfg(feature = "device-mgmt")]
            control_routes: Some(self.handle.hid_control_routes()),
            #[cfg(not(feature = "device-mgmt"))]
            control_routes: None,
            #[cfg(feature = "device-mgmt")]
            hid_log: Some(self.handle.hid_log_bus()),
            #[cfg(not(feature = "device-mgmt"))]
            hid_log: None,
        }))?;

        if run_host_checklist {
            let engine = self.handle();
            let control = Arc::clone(self.handle.core.control());
            self.spawn("dangofbt-env", move || {
                run_host_checklist_observer(&engine, &control);
                Ok(())
            })?;
        }
        for transport in custom_ingress {
            self.spawn_ingress(transport)?;
        }
        for bridge in custom_egress {
            self.spawn_egress(bridge)?;
        }
        Ok(())
    }

    fn spawn_core_workers(
        &mut self,
        store: ConfigStore,
        jobs: SaveReceiver,
        core: TrackingCore,
        solver: SolverSink,
        #[cfg(feature = "bvh")] recorder: bridges::RecordingWorker,
    ) -> HostResult<()> {
        let save_control = Arc::clone(self.handle.core.control());
        self.spawn("dangofbt-config", move || {
            super::saver::run_saver(store, jobs, save_control)
        })?;
        self.spawn("dangofbt-solver", move || run_solver(core, solver))?;
        #[cfg(feature = "bvh")]
        self.spawn("dangofbt-bvh", move || recorder.run().map_err(Into::into))?;
        Ok(())
    }

    fn spawn_ingress(&mut self, transport: Box<dyn IngressTransport>) -> HostResult<()> {
        let ctx = IngressContext::new(self.handle.core.clone());
        if let Some(worker) = transport.spawn(ctx)? {
            self.workers.push(worker);
        }
        Ok(())
    }

    fn spawn_egress(&mut self, bridge: Box<dyn EgressBridge>) -> HostResult<()> {
        let ctx = EgressContext::new(self.handle.core.clone());
        if let Some(worker) = bridge.spawn(ctx)? {
            self.workers.push(worker);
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
        self.handle.core.mint_ingress(origin)
    }

    /// Raw HID forwarding registry for the HID receivers this host has open.
    #[cfg(any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    ))]
    #[must_use]
    pub fn hid_tap(&self) -> dangofbt_transport_slimenrf::hid_receiver::HidTap {
        self.handle.services.hid_tap.clone()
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
        #[cfg(feature = "bridge-osc")]
        {
            self.handle.services.vrc_osc.oscquery_addr()
        }
        #[cfg(not(feature = "bridge-osc"))]
        {
            None
        }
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
    #[cfg(feature = "bridge-osc")]
    pub fn start_vrchat_osc(
        &mut self,
        input: SocketAddr,
        output: SocketAddr,
    ) -> HostResult<SocketAddr> {
        let config = VrchatOscBridgeConfig {
            oscquery: false,
            avatar_info: false,
            tracking: true,
        };
        let bridge = VrchatOscPoseBridge::bind(
            config,
            input,
            output,
            Arc::clone(&self.handle.services.vrc_osc),
        )?;
        let local_addr = bridge.local_addr()?;
        let core = self.handle.core.clone();
        let ingress = self.mint_ingress(VRCHAT_OSC_ORIGIN);
        self.spawn(VRCHAT_OSC_THREAD_NAME, move || {
            let control = core.control();
            bridge
                .run(&core, ingress, control, control.stopping_flag())
                .map_err(Into::into)
        })?;
        Ok(local_addr)
    }

    /// Adds a VMC input listener and pose sender. Returns the bound input address.
    #[cfg(feature = "bridge-vmc")]
    pub fn start_vmc(&mut self, input: SocketAddr, output: SocketAddr) -> HostResult<SocketAddr> {
        let logs = self.handle.core.log_buffer();
        let (vrm, status) = parse_vrm_offsets(
            self.handle.persistent_snapshot().settings().vmc_vrm_json(),
            &logs,
        );
        self.handle.services.vmc.set_vrm_status(status);
        let config = VmcPoseConfig {
            mirror_tracking: false,
            fixed_hip_height: None,
            vrm,
        };
        let bridge = VmcPoseBridge::bind(input, output, config)?;
        let local_addr = bridge.local_addr()?;
        let core = self.handle.core.clone();
        let state = Arc::clone(&self.handle.services.vmc);
        let ingress = self.mint_ingress(TransportOrigin::Vmc);
        self.spawn(VMC_THREAD_NAME, move || {
            let stop = core.control().stopping_flag();
            bridge.run(&core, &state, ingress, stop).map_err(Into::into)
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

    fn signal_shutdown(&self) -> HostResult<()> {
        self.handle
            .core
            .log_buffer()
            .info("runtime", format!("{} server stopping", brand::APP_NAME));
        #[cfg(feature = "device-ota")]
        self.handle.services.firmware.mark_stopping();
        #[cfg(any(
            feature = "device-mgmt",
            feature = "device-uf2",
            feature = "device-opendfu",
            feature = "remote-firmware"
        ))]
        self.handle.unified_firmware().shutdown();
        #[cfg(feature = "device-ota")]
        self.handle.firmware().shutdown();

        // Capture STOP and console unsubscribe still need live receiver transports.
        let result = Ok(());
        #[cfg(feature = "dev-tools")]
        let result = {
            let replay = self.handle.vqf_replay().lock().expect("VQF replay").take();
            if let Some(replay) = replay {
                replay.shutdown();
            }
            let capture = self
                .handle
                .raw_capture()
                .lock()
                .expect("raw capture")
                .take();
            result.and(capture.map_or(Ok(()), |capture| {
                capture.stop().map(|_| ()).map_err(Into::into)
            }))
        };
        #[cfg(feature = "device-mgmt")]
        let result = {
            let console = self.handle.services.slimenrf.shutdown();
            #[cfg(feature = "dev-tools")]
            let log = self
                .handle
                .hid_log_service()
                .lock()
                .expect("HID log")
                .stop_recording();
            #[cfg(not(feature = "dev-tools"))]
            let log = self.handle.services.hid_log.stop_recording();
            result.and(console.map_err(Into::into)).and(match log {
                Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err.into()),
                _ => Ok(()),
            })
        };
        self.handle.core.control().signal_stop();
        self.handle.core.autobone_shutdown();
        result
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
        let result = self.signal_shutdown();
        #[cfg(feature = "transport-hid-forward")]
        if let Some(worker) = self.handle.services.forwarding.take_shutdown_worker() {
            self.workers.push(worker);
        }
        result.and(self.join_workers())
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
impl dangofbt_transport_slimenrf::HidServerSource for RunningServer {
    fn hid_ingress(&self) -> IngressPort {
        #[cfg(feature = "transport-slimenrf-legacy")]
        let origin = TransportOrigin::HidLegacy;
        #[cfg(not(feature = "transport-slimenrf-legacy"))]
        let origin = TransportOrigin::HidV3;
        self.mint_ingress(origin)
    }

    fn hid_tap(&self) -> dangofbt_transport_slimenrf::hid_receiver::HidTap {
        self.handle.services.hid_tap.clone()
    }

    #[cfg(feature = "device-mgmt")]
    fn hid_control_routes(&self) -> Option<Arc<crate::ReceiverControlRoutes>> {
        // Registering a route actively probes the device and defers tap writes during negotiation.
        self.enable_hid.then(|| self.handle.hid_control_routes())
    }

    #[cfg(feature = "device-mgmt")]
    fn hid_log(&self) -> Option<Arc<crate::HidLogBus>> {
        Some(self.handle.hid_log_bus())
    }

    #[cfg(feature = "transport-slimenrf-legacy-ext")]
    fn hid_firmware_routes(&self) -> Option<Arc<FirmwareRoutes>> {
        Some(Arc::clone(&self.handle.services.hid_firmware))
    }
}
