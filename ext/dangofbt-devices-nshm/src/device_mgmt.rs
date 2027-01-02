use std::{collections::BTreeMap, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

#[cfg(any(test, not(any(target_os = "android", target_os = "ios"))))]
use dangofbt_host::FirmwareJobState;
use dangofbt_host::{
    Artifact, BoardCatalog, CalibrationSessionSnapshot, DeviceAction, DeviceActionError,
    DeviceActionOutcome, DeviceManagementSnapshot, EngineHandle, EsbOtaKind,
    FirmwareCandidateSnapshot, FirmwareMethod, FirmwareUpdateKind, FirmwareUpdateProvider,
    FrozenTrackerTarget, SensorCalibrationKind, SourceChannel, TrackerAction, UnifiedFirmwareJob,
    Version, remote_sources,
};
use dangofbt_native_core::runtime_singleton::{
    running_engine_handle, running_engine_with_generation,
};
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, blocking};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    DeviceHubSession, DeviceHubState, JsonListener, PollWake, RuntimeChangeRegistration,
    wait_for_due_or_wake,
};

pub(crate) fn device_input<T: serde::de::DeserializeOwned>(value: JsonValue) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

pub(crate) fn device_json(value: impl serde::Serialize) -> Result<JsonValue, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

async fn with_device_engine<T: Send + 'static>(
    this: Instance<DeviceHubSession>,
    run: impl FnOnce(&EngineHandle) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let _ = this;
    let engine = running_engine_handle().ok_or("engine not attached")?;
    blocking(move || run(&engine))
        .await
        .map_err(|error| error.to_string())?
}

#[derive(Default)]
pub(crate) struct Subscribers {
    pub(crate) listeners: BTreeMap<u64, JsonListener>,
    previous: Option<DeviceManagementSnapshot>,
    attached_generation: Option<u64>,
    task: Option<u64>,
    poll_wake: Arc<PollWake>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    usb: std::cell::RefCell<Option<(u64, Arc<usb::Devices>)>>,
}

impl Subscribers {
    pub(crate) fn wake(&self) {
        self.poll_wake.wake();
    }

    #[cfg(test)]
    pub(crate) fn wake_handle(&self) -> Arc<PollWake> {
        Arc::clone(&self.poll_wake)
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(crate) fn usb_for_engine(
        &self,
        generation: u64,
        engine: &EngineHandle,
    ) -> Arc<usb::Devices> {
        let mut cache = self.usb.borrow_mut();
        match cache.as_ref() {
            Some((cached_generation, devices)) if *cached_generation == generation => {
                Arc::clone(devices)
            }
            _ => {
                let devices = usb::Devices::new(engine);
                *cache = Some((generation, Arc::clone(&devices)));
                devices
            }
        }
    }

    #[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
    pub(crate) fn has_cached_usb(&self) -> bool {
        self.usb.borrow().is_some()
    }

    pub(crate) fn publish_for_generation(
        &mut self,
        generation: Option<u64>,
        snapshot: DeviceManagementSnapshot,
    ) {
        let generation_changed = self.attached_generation != generation;
        self.attached_generation = generation;
        if !generation_changed && self.previous.as_ref() == Some(&snapshot) {
            return;
        }
        let value = json!(snapshot);
        self.previous = Some(snapshot);
        let mut listeners = self.listeners.values();
        if let Some(last) = listeners.next_back() {
            for listener in listeners {
                listener.post(value.clone());
            }
            last.post(value);
        }
    }
}

pub(crate) struct Devices {
    generation: u64,
    engine: EngineHandle,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(crate) usb: Arc<usb::Devices>,
}

impl Devices {
    fn attached(state: &DeviceHubState) -> Option<Self> {
        Self::attached_for_engine(state, running_engine_with_generation())
    }

    pub(crate) fn attached_for_engine(
        state: &DeviceHubState,
        attached: Option<(u64, EngineHandle)>,
    ) -> Option<Self> {
        let Some((generation, engine)) = attached else {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                *state.device_mgmt.usb.borrow_mut() = None;
            }
            return None;
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let usb = state.device_mgmt.usb_for_engine(generation, &engine);
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = state;
        Some(Self {
            generation,
            engine,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            usb,
        })
    }

    fn inspect(&self) -> DeviceManagementSnapshot {
        let snapshot = self.engine.device_management().inspect_all();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let snapshot = self
            .usb
            .inspect(snapshot, self.engine.device_management().coordinator());
        snapshot
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn sync_usb_aliases(&self, direct_identity: Option<&str>) {
        let hub = self.engine.device_management();
        let coordinator = hub.coordinator();
        self.usb.sync_aliases(coordinator);
        if let Some(identity) = direct_identity
            && !self.usb.has_canonical_id(identity)
        {
            let snapshot = hub.inspect_all();
            self.usb.learn_aliases_from_snapshot(&snapshot, coordinator);
        }
    }

    fn execute(&self, action: DeviceAction) -> Result<DeviceActionOutcome, DeviceActionError> {
        let hub = self.engine.device_management();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let direct_identity = match &action {
                DeviceAction::Tracker {
                    target: FrozenTrackerTarget::DirectSerial { identity, .. },
                    ..
                } => Some(identity.as_ref()),
                _ => None,
            };
            self.sync_usb_aliases(direct_identity);
            if direct_identity.is_some() {
                return self.usb.execute(hub.coordinator(), action);
            }
        }
        hub.execute(action)
    }

    fn start(
        &self,
        target: FrozenTrackerTarget,
        kind: SensorCalibrationKind,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError> {
        let hub = self.engine.device_management();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let direct_identity = match &target {
                FrozenTrackerTarget::DirectSerial { identity, .. } => Some(identity.as_ref()),
                _ => None,
            };
            self.sync_usb_aliases(direct_identity);
            if direct_identity.is_some() {
                return self.usb.start_calibration(hub.coordinator(), target, kind);
            }
        }
        hub.start_calibration(target, kind)
    }

    fn calibration(
        &self,
        id: u64,
        stop: bool,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if id & usb::SESSION_BIT != 0 {
            return self.usb.calibration(id, stop);
        }
        let hub = self.engine.device_management();
        if stop {
            hub.stop_observation(id)
        } else {
            hub.calibration_session(id)
        }
    }
}

async fn with_devices<T: Send + 'static>(
    this: Instance<DeviceHubSession>,
    run: impl FnOnce(Devices) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let devices = this
        .with(|session| Devices::attached(&session.state.borrow()))
        .ok_or("engine not attached")?;
    blocking(move || run(devices))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum DfuTarget {
    Receiver { serial: Box<str> },
    Tracker(FrozenTrackerTarget),
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl From<DfuTarget> for DeviceAction {
    fn from(target: DfuTarget) -> Self {
        use dangofbt_host::{ReceiverAction, TrackerDfuMode};
        match target {
            DfuTarget::Receiver { serial } => Self::Receiver {
                receiver_serial: serial,
                action: ReceiverAction::EnterDfu,
            },
            DfuTarget::Tracker(target) => Self::Tracker {
                target,
                action: TrackerAction::EnterDfu {
                    mode: TrackerDfuMode::Uf2,
                },
            },
        }
    }
}

impl DeviceHubSession {
    pub(crate) fn on_snapshot_impl(
        &mut self,
        listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        let id = self.listener_id();
        let spawn_wake = {
            let mut state = self.state.borrow_mut();
            let detached = running_engine_with_generation().is_none();
            let subscribers = &mut state.device_mgmt;
            if detached {
                subscribers.previous = Some(DeviceManagementSnapshot::default());
                subscribers.attached_generation = None;
            }
            if let Some(snapshot) = &subscribers.previous {
                listener.post(json!(snapshot));
            }
            let first = subscribers.listeners.is_empty();
            subscribers
                .listeners
                .insert(id, JsonListener::Callback(listener));
            if first {
                subscribers.task = Some(id);
                Some(Arc::clone(&subscribers.poll_wake))
            } else {
                None
            }
        };
        let state_weak = Rc::downgrade(&self.state);
        if let Some(wake) = spawn_wake {
            let weak = state_weak.clone();
            let runtime_reg = RuntimeChangeRegistration::wake_on_change(&wake);
            cx.start(async move {
                let _runtime_reg = runtime_reg;
                loop {
                    let (devices, wake, seq) = {
                        let Some(state) = weak.upgrade() else { break };
                        let state = state.borrow();
                        if state.device_mgmt.task != Some(id) {
                            break;
                        }
                        let wake = Arc::clone(&state.device_mgmt.poll_wake);
                        let seq = wake.seq();
                        (Devices::attached(&state), wake, seq)
                    };
                    let (generation, snapshot) = match devices {
                        Some(devices) => {
                            let generation = devices.generation;
                            (
                                Some(generation),
                                blocking(move || devices.inspect()).await.ok(),
                            )
                        }
                        None => (None, Some(DeviceManagementSnapshot::default())),
                    };
                    {
                        let Some(state) = weak.upgrade() else { break };
                        let subscribers = &mut state.borrow_mut().device_mgmt;
                        if subscribers.task != Some(id) {
                            break;
                        }
                        if let Some(snapshot) = snapshot {
                            subscribers.publish_for_generation(generation, snapshot);
                        }
                    }
                    let due =
                        generation.map(|_| std::time::Instant::now() + Duration::from_millis(500));
                    wait_for_due_or_wake(due, &wake, seq).await;
                }
            });
        }
        Stop::new(move || {
            if let Some(state) = state_weak.upgrade() {
                let subscribers = &mut state.borrow_mut().device_mgmt;
                subscribers.listeners.remove(&id);
                if subscribers.listeners.is_empty() {
                    subscribers.task = None;
                    subscribers.previous = None;
                    subscribers.attached_generation = None;
                    subscribers.poll_wake.wake();
                }
            }
        })
    }

    pub(crate) async fn inspect_impl(this: Instance<Self>) -> Result<JsonValue, String> {
        with_devices(this, |devices| device_json(devices.inspect())).await
    }

    pub(crate) async fn execute_action_impl(
        this: Instance<Self>,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        with_devices(this, move |devices| {
            device_json(
                devices
                    .execute(device_input(action)?)
                    .map_err(|e| e.to_string())?,
            )
        })
        .await
    }

    pub(crate) async fn execute_batch_actions_impl(
        this: Instance<Self>,
        targets: JsonValue,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        with_devices(this, move |devices| {
            let targets: Vec<FrozenTrackerTarget> = device_input(targets)?;
            let action: TrackerAction = device_input(action)?;
            let results: Vec<_> = targets
                .into_iter()
                .map(|target| {
                    devices.execute(DeviceAction::Tracker {
                        target,
                        action: action.clone(),
                    })
                })
                .collect();
            device_json(results)
        })
        .await
    }

    pub(crate) async fn start_calibration_impl(
        this: Instance<Self>,
        target: JsonValue,
        kind: JsonValue,
    ) -> Result<JsonValue, String> {
        with_devices(this, move |devices| {
            let snapshot = devices
                .start(device_input(target)?, device_input(kind)?)
                .map_err(|e| e.to_string())?;
            device_json(snapshot)
        })
        .await
    }

    pub(crate) async fn poll_calibration_impl(
        this: Instance<Self>,
        session_id: u64,
    ) -> Result<JsonValue, String> {
        with_devices(this, move |devices| {
            device_json(
                devices
                    .calibration(session_id, false)
                    .map_err(|e| e.to_string())?,
            )
        })
        .await
    }

    pub(crate) async fn stop_calibration_observation_impl(
        this: Instance<Self>,
        session_id: u64,
    ) -> Result<JsonValue, String> {
        with_devices(this, move |devices| {
            device_json(
                devices
                    .calibration(session_id, true)
                    .map_err(|e| e.to_string())?,
            )
        })
        .await
    }

    pub(crate) async fn read_direct_tcal_dump_impl(
        this: Instance<Self>,
        target: JsonValue,
    ) -> Result<String, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, target);
            Err("Developer raw tools are only supported on desktop".into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        with_devices(this, move |devices| {
            let target: FrozenTrackerTarget = device_input(target)?;
            let direct_identity = match &target {
                FrozenTrackerTarget::DirectSerial { identity, .. } => Some(identity.as_ref()),
                _ => None,
            };
            devices.sync_usb_aliases(direct_identity);
            devices
                .usb
                .dump(devices.engine.device_management().coordinator(), target)
        })
        .await
    }

    pub(crate) async fn analyze_tcal_dump_impl(
        _this: Instance<Self>,
        text: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = text;
            Err("Developer raw tools are only supported on desktop".into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        blocking(move || {
            let snapshot = dangofbt_host::ThermalDumpAnalysisSnapshot::parse_text(&text)
                .map_err(|e| e.to_string())?;
            device_json(snapshot)
        })
        .await
        .map_err(|e| e.to_string())?
    }

    pub(crate) async fn export_tcal_svg_impl(
        _this: Instance<Self>,
        text: String,
        path: String,
    ) -> Result<(), String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (text, path);
            Err("Developer raw tools are only supported on desktop".into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        blocking(move || {
            dangofbt_host::ThermalDumpAnalysisSnapshot::parse_text(&text)
                .map_err(|e| e.to_string())?
                .export_svg(Path::new(&path))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    pub(crate) async fn enter_dfu_impl(
        this: Instance<Self>,
        target: JsonValue,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, target);
            Err(WIRED_UNSUPPORTED.into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        with_devices(this, move |devices| {
            let target: DfuTarget = device_input(target)?;
            device_json(devices.execute(target.into()).map_err(|e| e.to_string())?)
        })
        .await
    }

    pub(crate) fn has_active_firmware_jobs_impl(&self) -> bool {
        running_engine_handle().is_some_and(|engine| engine.has_active_firmware_jobs())
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) mod usb {
    use std::{
        collections::BTreeMap,
        sync::{Arc, Mutex, Weak, mpsc},
        thread,
        time::{Duration, Instant},
    };

    use dangofbt_host::{
        CalibrationSessionSnapshot, CapabilityAvailability, DeviceAction,
        DeviceActionError as Error, DeviceActionOutcome, DeviceManagementProvider,
        DeviceManagementSnapshot, DeviceOperation, DeviceOperationCoordinator, DirectConsole,
        DirectTracker, EngineHandle, FrozenTrackerTarget, ManagedDeviceId, ReceiverControlRoutes,
        SensorCalibrationKind, SensorCalibrationProvider, SlimeNrfProvider, TrackerCapabilities,
        TrackerLinkKind, UntrackedDeviceSnapshot, opendfu,
        serial_console::{
            SerialConsoleManager, SerialDeviceKind, SerialLineEntry, SerialLineKind,
            SerialPortInfo, try_enumerate_serial_and_opendfu_ports, try_enumerate_serial_ports,
        },
        uf2,
    };

    // Direct sessions have their own local IDs. Keep both namespaces exact in a JS number.
    pub(super) const SESSION_BIT: u64 = 1 << 52;

    type PortEnumerator = Arc<dyn Fn() -> Result<Vec<SerialPortInfo>, String> + Send + Sync>;

    pub(crate) struct Devices {
        pub(super) provider: SlimeNrfProvider,
        ports: Arc<Ports>,
    }

    struct Ports {
        inventory: Mutex<Inventory>,
        readers: Mutex<BTreeMap<Box<str>, Reader>>,
        routes: Arc<ReceiverControlRoutes>,
        enumerate: PortEnumerator,
        shared_opendfu_scan: bool,
    }

    impl Default for Ports {
        fn default() -> Self {
            Self::live(Arc::new(ReceiverControlRoutes::new()))
        }
    }

    impl Ports {
        fn live(routes: Arc<ReceiverControlRoutes>) -> Self {
            Self {
                inventory: Mutex::default(),
                readers: Mutex::default(),
                routes,
                enumerate: Arc::new(try_enumerate_serial_ports),
                shared_opendfu_scan: true,
            }
        }

        #[cfg(test)]
        fn new(routes: Arc<ReceiverControlRoutes>, enumerate: PortEnumerator) -> Self {
            Self {
                inventory: Mutex::default(),
                readers: Mutex::default(),
                routes,
                enumerate,
                shared_opendfu_scan: false,
            }
        }

        fn refresh_inventory(&self) -> Result<Vec<DirectTracker>, Error> {
            let ports = (self.enumerate)().map_err(transport)?;
            let routes = self.routes.snapshots();
            let mut inventory = self.inventory.lock().expect("USB inventory");
            inventory.reconcile_ports(ports, |serial| {
                routes.iter().any(|route| {
                    !route.is_direct_tracker()
                        && !route.remote_forwarded
                        && route.serial.trim().eq_ignore_ascii_case(serial.trim())
                })
            });
            Ok(inventory.trackers.clone())
        }
    }

    #[derive(Default)]
    pub(crate) struct Inventory {
        generation: u64,
        trackers: Vec<DirectTracker>,
        canonical_ids: BTreeMap<Box<str>, Box<str>>,
    }

    fn format_hid_addr(rf_addr: [u8; 6]) -> String {
        let [a, b, c, d, e, f] = rf_addr;
        format!("hid:{a:02X}{b:02X}{c:02X}{d:02X}{e:02X}{f:02X}")
    }

    impl Devices {
        pub(super) fn new(engine: &EngineHandle) -> Arc<Self> {
            let routes = engine.hid_control_routes();
            let ports = Arc::new(Ports::live(routes.clone()));
            let core = engine.core().clone();
            let provider = SlimeNrfProvider::new(routes, Arc::new(move || core.latest_overview()))
                .with_direct_console(ports.clone());
            Arc::new(Self { provider, ports })
        }

        pub(super) fn sync_aliases(&self, coordinator: &DeviceOperationCoordinator) {
            self.ports
                .inventory
                .lock()
                .expect("USB inventory")
                .sync_aliases(coordinator);
            for route in self.ports.routes.snapshots() {
                if !route.is_direct_tracker() {
                    continue;
                }
                for paired in &route.paired_trackers {
                    coordinator.associate_tracker_identity(
                        &route.serial,
                        &format_hid_addr(paired.rf_addr),
                    );
                }
            }
        }

        pub(super) fn has_canonical_id(&self, usb_identity: &str) -> bool {
            self.ports
                .inventory
                .lock()
                .expect("USB inventory")
                .has_canonical_id(usb_identity)
        }

        pub(super) fn learn_aliases_from_snapshot(
            &self,
            snapshot: &DeviceManagementSnapshot,
            coordinator: &DeviceOperationCoordinator,
        ) {
            let mut inventory = self.ports.inventory.lock().expect("USB inventory");
            inventory.learn_from_snapshot(snapshot);
            inventory.sync_aliases(coordinator);
        }

        pub(super) fn inspect(
            &self,
            mut snapshot: DeviceManagementSnapshot,
            coordinator: &DeviceOperationCoordinator,
        ) -> DeviceManagementSnapshot {
            let opendfu_ports = if self.ports.shared_opendfu_scan {
                let mut inventory = self.ports.inventory.lock().expect("USB inventory");
                inventory.learn_from_snapshot(&snapshot);
                match try_enumerate_serial_and_opendfu_ports() {
                    Ok((ports, dfu)) => {
                        inventory.refresh(&mut snapshot, ports);
                        Some(dfu)
                    }
                    Err(_) => {
                        inventory.apply_cached(&mut snapshot);
                        None
                    }
                }
            } else {
                {
                    let mut inventory = self.ports.inventory.lock().expect("USB inventory");
                    inventory.learn_from_snapshot(&snapshot);
                    match (self.ports.enumerate)() {
                        Ok(ports) => inventory.refresh(&mut snapshot, ports),
                        Err(_) => inventory.apply_cached(&mut snapshot),
                    }
                }
                opendfu::discover().ok()
            };
            self.sync_aliases(coordinator);
            if let Ok(volumes) = uf2::discover() {
                for volume in volumes {
                    let board = volume.board_id();
                    snapshot
                        .untracked_devices
                        .push(UntrackedDeviceSnapshot::Uf2Volume {
                            volume_identity: volume.identity().into(),
                            board_id: (!board.is_empty()).then(|| board.into()),
                        });
                }
            }
            if let Some(ports) = opendfu_ports {
                for port in ports {
                    snapshot
                        .untracked_devices
                        .push(UntrackedDeviceSnapshot::OpenDfuBootloader {
                            identity: port.identity().into(),
                            port_id: port.port_name().into(),
                        });
                }
            }
            snapshot
        }

        pub(super) fn execute(
            &self,
            coordinator: &DeviceOperationCoordinator,
            action: DeviceAction,
        ) -> Result<DeviceActionOutcome, Error> {
            self.sync_aliases(coordinator);
            self.provider.execute(coordinator, action)
        }

        pub(super) fn start_calibration(
            self: &Arc<Self>,
            coordinator: &DeviceOperationCoordinator,
            target: FrozenTrackerTarget,
            kind: SensorCalibrationKind,
        ) -> Result<CalibrationSessionSnapshot, Error> {
            self.sync_aliases(coordinator);
            let mut session =
                self.provider
                    .calibration()
                    .start_calibration(coordinator, target, kind)?;
            session.session_id |= SESSION_BIT;
            self.observe(&session);
            Ok(session)
        }

        pub(super) fn calibration(
            &self,
            id: u64,
            stop: bool,
        ) -> Result<CalibrationSessionSnapshot, Error> {
            let service = self.provider.calibration();
            let local = id & !SESSION_BIT;
            let mut snapshot = if stop {
                service.stop_observation(local)?
            } else {
                service.calibration_session(local)?
            };
            snapshot.session_id = id;
            if (stop || !snapshot.observing)
                && let FrozenTrackerTarget::DirectSerial { port_id, .. } = &snapshot.target
            {
                let mut readers = self.ports.readers.lock().expect("USB readers");
                if readers
                    .get(port_id)
                    .is_some_and(|reader| reader.session == Some(id))
                {
                    readers.remove(port_id);
                }
            }
            Ok(snapshot)
        }

        pub(super) fn observe(self: &Arc<Self>, snapshot: &CalibrationSessionSnapshot) {
            if let FrozenTrackerTarget::DirectSerial { port_id, .. } = &snapshot.target
                && let Some(reader) = self
                    .ports
                    .readers
                    .lock()
                    .expect("USB readers")
                    .get_mut(port_id)
                && reader.owner == thread::current().id()
            {
                reader.session = Some(snapshot.session_id);
                let _ = reader.control.send(ReaderCommand::Observe(
                    Arc::downgrade(self),
                    snapshot.session_id & !SESSION_BIT,
                ));
            }
        }

        pub(super) fn dump(
            &self,
            coordinator: &DeviceOperationCoordinator,
            target: FrozenTrackerTarget,
        ) -> Result<String, String> {
            self.sync_aliases(coordinator);
            let result = self
                .provider
                .calibration()
                .read_tcal_dump(coordinator, &target);
            if let FrozenTrackerTarget::DirectSerial { port_id, .. } = &target {
                let mut readers = self.ports.readers.lock().expect("USB readers");
                if readers.get(port_id).is_some_and(|reader| {
                    reader.owner == thread::current().id() && reader.session.is_none()
                }) {
                    readers.remove(port_id);
                }
            }
            result.map_err(|e| e.to_string())
        }
    }

    fn tracker_port_identity(
        port: SerialPortInfo,
        mut is_local_receiver: impl FnMut(&str) -> bool,
    ) -> Option<(Box<str>, Box<str>)> {
        if port.kind != SerialDeviceKind::SlimeNrfTracker || port.id.starts_with("/dev/tty.") {
            return None;
        }
        let serial = port.serial_number.filter(|s| !s.trim().is_empty())?;
        if let Some((vid, pid)) = port.vid.zip(port.pid) {
            let product = port.product.as_deref();
            // Some CDC interfaces omit the receiver name reported by the sibling HID interface.
            if dangofbt_protocol::hid::is_slimenrf_hid_receiver(vid, pid, product)
                || (SerialDeviceKind::matches_receiver(vid, pid, product)
                    && is_local_receiver(&serial))
            {
                return None;
            }
        }
        Some((serial.into_boxed_str(), port.id.into_boxed_str()))
    }

    impl Inventory {
        fn record_canonical_id(&mut self, usb_identity: &str, persistent_id: &str) {
            if usb_identity.trim().is_empty() || persistent_id.trim().is_empty() {
                return;
            }
            self.canonical_ids.insert(
                usb_identity.to_ascii_lowercase().into_boxed_str(),
                persistent_id.into(),
            );
        }

        fn has_canonical_id(&self, usb_identity: &str) -> bool {
            self.canonical_ids
                .contains_key(usb_identity.to_ascii_lowercase().as_str())
        }

        fn learn_from_snapshot(&mut self, snapshot: &DeviceManagementSnapshot) {
            for row in &snapshot.trackers {
                if let TrackerLinkKind::DirectUsb { port_id } = &row.capabilities.link {
                    self.record_canonical_id(port_id, &row.persistent_id);
                }
            }
        }

        fn sync_aliases(&self, coordinator: &DeviceOperationCoordinator) {
            for (alias, canonical) in &self.canonical_ids {
                coordinator.associate_tracker_identity(alias, canonical);
            }
        }

        fn apply_tracker_to_snapshot(
            &mut self,
            snapshot: &mut DeviceManagementSnapshot,
            identity: Box<str>,
            port_id: Box<str>,
            port_gen: u64,
            fallback_has_mag: bool,
        ) -> DirectTracker {
            let row = snapshot.trackers.iter_mut().find(|row| {
                ManagedDeviceId::same_tracker_identity(&row.persistent_id, &identity)
                    || matches!(&row.capabilities.link, TrackerLinkKind::DirectUsb { port_id }
                        if port_id.eq_ignore_ascii_case(&identity))
            });
            let has_mag = row.as_ref().map_or(fallback_has_mag, |r| {
                r.capabilities.calibrations.mag_cal != CapabilityAvailability::Unsupported
            });
            let capabilities = TrackerCapabilities::slime_nrf_usb_direct(port_id.clone(), has_mag);
            let tracker = DirectTracker {
                identity: identity.clone(),
                port_id: port_id.clone(),
                port_gen,
                has_mag,
            };
            if let Some(row) = row {
                self.record_canonical_id(&identity, &row.persistent_id);
                row.capabilities = capabilities;
                row.target = Some(FrozenTrackerTarget::DirectSerial {
                    identity,
                    port_id,
                    port_gen,
                });
            } else {
                snapshot
                    .untracked_devices
                    .push(UntrackedDeviceSnapshot::WiredUsbTracker {
                        identity,
                        port_id,
                        port_gen,
                        capabilities: Box::new(capabilities),
                    });
            }
            tracker
        }

        pub(crate) fn refresh(
            &mut self,
            snapshot: &mut DeviceManagementSnapshot,
            ports: Vec<SerialPortInfo>,
        ) {
            let old = std::mem::take(&mut self.trackers);
            for port in ports {
                let Some((identity, port_id)) = tracker_port_identity(port, |serial| {
                    snapshot.receivers.iter().any(|receiver| {
                        receiver.online
                            && !receiver.capabilities.channels.remote_forwarded
                            && receiver.serial.trim().eq_ignore_ascii_case(serial.trim())
                    })
                }) else {
                    continue;
                };
                let port_gen = old
                    .iter()
                    .find(|p| p.port_id == port_id && p.identity == identity)
                    .map_or_else(
                        || {
                            self.generation += 1;
                            self.generation
                        },
                        |p| p.port_gen,
                    );
                let tracker =
                    self.apply_tracker_to_snapshot(snapshot, identity, port_id, port_gen, false);
                self.trackers.push(tracker);
            }
        }

        fn apply_cached(&mut self, snapshot: &mut DeviceManagementSnapshot) {
            let cached = std::mem::take(&mut self.trackers);
            for tracker in cached {
                let updated = self.apply_tracker_to_snapshot(
                    snapshot,
                    tracker.identity,
                    tracker.port_id,
                    tracker.port_gen,
                    tracker.has_mag,
                );
                self.trackers.push(updated);
            }
        }

        fn reconcile_ports(
            &mut self,
            ports: Vec<SerialPortInfo>,
            mut is_local_receiver: impl FnMut(&str) -> bool,
        ) {
            let old = std::mem::take(&mut self.trackers);
            for port in ports {
                let Some((identity, port_id)) = tracker_port_identity(port, &mut is_local_receiver)
                else {
                    continue;
                };
                let (port_gen, has_mag) = match old
                    .iter()
                    .find(|p| p.port_id == port_id && p.identity == identity)
                {
                    Some(prev) => (prev.port_gen, prev.has_mag),
                    None => {
                        self.generation += 1;
                        (self.generation, false)
                    }
                };
                self.trackers.push(DirectTracker {
                    identity,
                    port_id,
                    port_gen,
                    has_mag,
                });
            }
        }
    }

    fn transport(error: impl ToString) -> Error {
        Error::Transport {
            reason: error.to_string().into(),
        }
    }

    pub(crate) fn open_error(reason: String) -> Error {
        if let Some((port, detail)) = reason
            .strip_prefix("cannot open ")
            .and_then(|s| s.split_once(": "))
        {
            let message = detail.to_ascii_lowercase();
            if message.contains("busy")
                || message.contains("access is denied")
                || message.contains("resource temporarily unavailable")
                || (port.starts_with("COM")
                    && (detail.ends_with("(os error 5)") || detail.ends_with("(os error 32)")))
            {
                return Error::Busy {
                    operation: DeviceOperation::DeviceAction,
                };
            }
        }
        if reason.starts_with("serial port ") && reason.ends_with(" is not available") {
            return Error::NotConnected;
        }
        Error::Transport {
            reason: reason.into(),
        }
    }

    impl DirectConsole for Ports {
        fn trackers(&self) -> Vec<DirectTracker> {
            match self.refresh_inventory() {
                Ok(trackers) => trackers,
                Err(_) => self
                    .inventory
                    .lock()
                    .expect("USB inventory")
                    .trackers
                    .clone(),
            }
        }

        fn try_trackers(&self) -> Result<Vec<DirectTracker>, Error> {
            self.refresh_inventory()
        }

        fn send_line(
            &self,
            tracker: &DirectTracker,
            line: &str,
        ) -> Result<mpsc::Receiver<String>, Error> {
            let port = &tracker.port_id;
            // The calibration engine holds the device lease before opening the CDC interface.
            self.readers.lock().expect("USB readers").remove(port);
            let mut console = SerialConsoleManager::default();
            let opened = console
                .start(Some(port), 115_200)
                .map_err(open_error)?
                .opened_port
                .ok_or(Error::NotConnected)?;
            if opened.kind != SerialDeviceKind::SlimeNrfTracker
                || opened.serial_number.as_deref() != Some(&tracker.identity)
                || !self
                    .try_trackers()?
                    .iter()
                    .any(|p| p.port_id == *port && p.port_gen == tracker.port_gen)
            {
                return Err(Error::TargetChanged);
            }
            console.clear();
            console.send_raw_command(port, line).map_err(transport)?;
            let (tx, rx) = mpsc::channel();
            if matches!(
                line,
                "tcal dump" | "calibrate" | "6-side" | "mag cal" | "tcal heat start"
            ) || line.starts_with("sens auto ")
            {
                let reader = Reader::start(tx, move || {
                    let snapshot = console.poll();
                    snapshot.opened_port.map(|_| snapshot.lines)
                })?;
                self.readers
                    .lock()
                    .expect("USB readers")
                    .insert(port.clone(), reader);
            }
            Ok(rx)
        }
    }

    enum ReaderCommand {
        Observe(Weak<Devices>, u64),
        Stop,
    }

    struct Reader {
        owner: thread::ThreadId,
        session: Option<u64>,
        control: mpsc::Sender<ReaderCommand>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl Drop for Reader {
        fn drop(&mut self) {
            let _ = self.control.send(ReaderCommand::Stop);
            // The reader may have held the last Devices reference while checking its session.
            if let Some(worker) = self.worker.take()
                && worker.thread().id() != thread::current().id()
            {
                let _ = worker.join();
            }
        }
    }

    impl Reader {
        fn start(
            tx: mpsc::Sender<String>,
            mut poll: impl FnMut() -> Option<Vec<SerialLineEntry>> + Send + 'static,
        ) -> Result<Self, Error> {
            let (control, commands) = mpsc::channel();
            let worker = thread::Builder::new()
                .name("tracker-console".into())
                .spawn(move || {
                    let started = Instant::now();
                    let mut next = 0;
                    let mut pending = None;
                    let mut observation = None;
                    while started.elapsed() < Duration::from_secs(201) {
                        match commands.recv_timeout(Duration::from_millis(80)) {
                            Ok(ReaderCommand::Observe(devices, id)) => {
                                observation = Some((devices, id))
                            }
                            Ok(ReaderCommand::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                                break;
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                        }
                        if let Some((devices, id)) = &observation
                            && !devices.upgrade().is_some_and(|devices| {
                                devices
                                    .provider
                                    .calibration()
                                    .calibration_session(*id)
                                    .is_ok_and(|session| session.observing)
                            })
                        {
                            break;
                        }
                        let Some(lines) = poll() else { break };
                        // The console ring updates its final line in place until the next newline.
                        let mut lines = lines
                            .into_iter()
                            .filter(|l| l.kind == SerialLineKind::Device)
                            .peekable();
                        while let Some(entry) = lines.next() {
                            if entry.id < next {
                                continue;
                            }
                            if lines.peek().is_none() && pending.as_ref() != Some(&entry) {
                                pending = Some(entry);
                                break;
                            }
                            next = entry.id + 1;
                            let mut text = entry.text;
                            while let Some(start) = text.find("\x1b[")
                                && let Some(end) = text[start..].find('m')
                            {
                                text.drain(start..=start + end);
                            }
                            if tx.send(text).is_err() {
                                return;
                            }
                        }
                    }
                })
                .map_err(transport)?;
            Ok(Self {
                owner: thread::current().id(),
                session: None,
                control,
                worker: Some(worker),
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use dangofbt_host::{
            CalibrationStage, ReceiverControlRoutes, SensorAxis, SensorCalibrationKind,
        };

        struct QuietConsole(Mutex<Option<mpsc::Receiver<String>>>);

        impl DirectConsole for QuietConsole {
            fn trackers(&self) -> Vec<DirectTracker> {
                vec![DirectTracker {
                    port_id: "COM7".into(),
                    identity: "imu".into(),
                    port_gen: 1,
                    has_mag: false,
                }]
            }

            fn send_line(
                &self,
                _: &DirectTracker,
                _: &str,
            ) -> Result<mpsc::Receiver<String>, Error> {
                Ok(self.0.lock().unwrap().take().unwrap())
            }
        }

        #[test]
        fn quiet_calibration_reader_releases_the_port_on_observer_exit_and_stop() {
            for stop in [false, true] {
                let (tx, rx) = mpsc::channel();
                let (open, released) = mpsc::channel::<()>();
                let reader = Reader::start(tx.clone(), move || {
                    let _keep_open = &open;
                    Some(Vec::new())
                })
                .unwrap();
                let provider = SlimeNrfProvider::new(
                    Arc::new(ReceiverControlRoutes::new()),
                    Arc::new(|| unreachable!()),
                )
                .with_direct_console(Arc::new(QuietConsole(Mutex::new(Some(rx)))));
                let devices = Arc::new(Devices {
                    provider,
                    ports: Arc::default(),
                });
                devices
                    .ports
                    .readers
                    .lock()
                    .unwrap()
                    .insert("COM7".into(), reader);
                let mut session = devices
                    .provider
                    .calibration()
                    .start_calibration(
                        &DeviceOperationCoordinator::new(),
                        FrozenTrackerTarget::DirectSerial {
                            port_id: "COM7".into(),
                            identity: "imu".into(),
                            port_gen: 1,
                        },
                        SensorCalibrationKind::GyroSensitivity {
                            axis: SensorAxis::Z,
                            revolutions: 3,
                        },
                    )
                    .unwrap();
                session.session_id |= SESSION_BIT;
                devices.observe(&session);
                assert!(
                    devices
                        .calibration(session.session_id, false)
                        .unwrap()
                        .observing
                );
                assert!(devices.ports.readers.lock().unwrap().contains_key("COM7"));
                if !stop {
                    tx.send("Sens auto Z (3 rev): starting".into()).unwrap();
                    tx.send(
                        "Sensitivity calibration: spin the tracker about the X axis now".into(),
                    )
                    .unwrap();
                    assert_eq!(
                        released.recv_timeout(Duration::from_secs(2)),
                        Err(mpsc::RecvTimeoutError::Disconnected)
                    );
                }
                let final_state = devices.calibration(session.session_id, stop).unwrap();
                assert!(!final_state.observing);
                if !stop {
                    assert!(matches!(
                        final_state.stage,
                        CalibrationStage::Uncertain { .. }
                    ));
                }
                assert!(devices.ports.readers.lock().unwrap().is_empty());
                assert_eq!(released.try_recv(), Err(mpsc::TryRecvError::Disconnected));
            }
        }

        #[test]
        fn direct_serial_custom_commands_enforce_leases_and_dispatch_through_usb_provider() {
            use dangofbt_host::{
                CustomCommandLease, DeviceAction, DeviceActionOutcome, DeviceManagementProvider,
                TrackerAction,
            };
            use serde_json::json;

            #[derive(Default)]
            struct RecordingConsole(Mutex<Vec<String>>);

            impl DirectConsole for RecordingConsole {
                fn trackers(&self) -> Vec<DirectTracker> {
                    vec![DirectTracker {
                        port_id: "COM7".into(),
                        identity: "imu".into(),
                        port_gen: 1,
                        has_mag: true,
                    }]
                }

                fn send_line(
                    &self,
                    tracker: &DirectTracker,
                    line: &str,
                ) -> Result<mpsc::Receiver<String>, Error> {
                    self.0
                        .lock()
                        .unwrap()
                        .push(format!("{}:{line}", tracker.port_id));
                    Ok(mpsc::channel().1)
                }
            }

            let console = Arc::new(RecordingConsole::default());
            let provider = SlimeNrfProvider::new(
                Arc::new(ReceiverControlRoutes::new()),
                Arc::new(|| unreachable!()),
            )
            .with_direct_console(console.clone());
            let devices = Devices {
                provider,
                ports: Arc::default(),
            };
            let coordinator = DeviceOperationCoordinator::new();
            let target = FrozenTrackerTarget::DirectSerial {
                port_id: "COM7".into(),
                identity: "imu".into(),
                port_gen: 1,
            };
            let exec = |namespace: &str, command: &str, lease, payload| {
                devices.provider.execute(
                    &coordinator,
                    DeviceAction::Tracker {
                        target: target.clone(),
                        action: TrackerAction::Custom {
                            namespace: namespace.into(),
                            command: command.into(),
                            lease,
                            payload,
                        },
                    },
                )
            };

            // SharedRead capabilities query coexists with another SharedRead without serial I/O.
            let shared = coordinator
                .try_acquire_tracker_custom(&target, CustomCommandLease::SharedRead)
                .unwrap();
            assert_eq!(
                exec(
                    "slimenrf",
                    "capabilities",
                    CustomCommandLease::SharedRead,
                    json!(null),
                ),
                Ok(DeviceActionOutcome::CustomPayload {
                    namespace: "slimenrf".into(),
                    data: json!({
                        "family": "slimeNrfUsbDirect",
                        "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                        "meow": true,
                        "setTdma": true,
                        "setTestMode": true,
                        "setTestModeTps": false,
                        "setTcal": true,
                    }),
                })
            );
            assert!(console.0.lock().unwrap().is_empty());
            drop(shared);

            // Active WiredCalibration blocks both SharedRead and ExclusiveControl.
            let cal = coordinator
                .try_acquire_tracker(&target, DeviceOperation::WiredCalibration)
                .unwrap();
            assert_eq!(
                exec(
                    "slimenrf",
                    "capabilities",
                    CustomCommandLease::SharedRead,
                    json!({}),
                ),
                Err(Error::Busy {
                    operation: DeviceOperation::WiredCalibration,
                })
            );
            assert_eq!(
                exec(
                    "slimenrf",
                    "meow",
                    CustomCommandLease::ExclusiveControl,
                    json!({}),
                ),
                Err(Error::Busy {
                    operation: DeviceOperation::WiredCalibration,
                })
            );
            drop(cal);

            // Reject foreign namespace, SharedRead on mutations, and malformed payloads.
            assert_eq!(
                exec(
                    "other",
                    "capabilities",
                    CustomCommandLease::SharedRead,
                    json!({}),
                ),
                Err(Error::Unsupported)
            );
            assert!(matches!(
                exec(
                    "slimenrf",
                    "setTdma",
                    CustomCommandLease::SharedRead,
                    json!({"enabled": true}),
                ),
                Err(Error::InvalidArgument { .. })
            ));
            assert!(matches!(
                exec(
                    "slimenrf",
                    "setTcal",
                    CustomCommandLease::ExclusiveControl,
                    json!({"setting": "onBoot", "enabled": true, "extra": 1}),
                ),
                Err(Error::InvalidArgument { .. })
            ));

            // Valid mutating custom commands dispatch through the direct serial console.
            for (cmd, payload) in [
                ("meow", json!({})),
                ("setTdma", json!({"enabled": true})),
                ("setTestMode", json!({"enabled": true})),
                ("setTestMode", json!({"enabled": false})),
                (
                    "setTcal",
                    json!({"setting": "compensation", "enabled": true}),
                ),
            ] {
                assert_eq!(
                    exec(
                        "slimenrf",
                        cmd,
                        CustomCommandLease::ExclusiveControl,
                        payload
                    ),
                    Ok(DeviceActionOutcome::Dispatched)
                );
            }
            assert_eq!(
                *console.0.lock().unwrap(),
                [
                    "COM7:meow",
                    "COM7:tdma on",
                    "COM7:test on",
                    "COM7:test off",
                    "COM7:tcal on",
                ]
            );
        }

        #[test]
        fn direct_usb_capabilities_revalidates_disconnect_and_port_replacement_under_lease() {
            use dangofbt_host::{
                CustomCommandLease, DeviceAction, DeviceActionOutcome, DeviceManagementProvider,
                TrackerAction,
            };
            use serde_json::json;

            let serial_port = |id: &str, serial: &str| SerialPortInfo {
                id: id.into(),
                label: "Tracker".into(),
                vid: Some(0x1209),
                pid: Some(0x7692),
                serial_number: Some(serial.into()),
                product: None,
                kind: SerialDeviceKind::SlimeNrfTracker,
                commands: vec![],
            };

            let live_ports = Arc::new(Mutex::new(vec![serial_port("COM7", "AA:BB:CC:DD:EE:FF")]));
            let enumerator_ports = Arc::clone(&live_ports);
            let routes = Arc::new(ReceiverControlRoutes::new());
            let ports = Arc::new(Ports::new(
                routes.clone(),
                Arc::new(move || Ok(enumerator_ports.lock().unwrap().clone())),
            ));
            let provider = SlimeNrfProvider::new(routes, Arc::new(|| unreachable!()))
                .with_direct_console(ports.clone());
            let devices = Devices { provider, ports };
            let coordinator = DeviceOperationCoordinator::new();

            let mut snapshot = DeviceManagementSnapshot::default();
            devices
                .ports
                .inventory
                .lock()
                .unwrap()
                .refresh(&mut snapshot, live_ports.lock().unwrap().clone());
            let UntrackedDeviceSnapshot::WiredUsbTracker {
                identity,
                port_id,
                port_gen,
                ..
            } = &snapshot.untracked_devices[0]
            else {
                panic!("expected wired USB tracker");
            };
            let target = FrozenTrackerTarget::DirectSerial {
                port_id: port_id.clone(),
                port_gen: *port_gen,
                identity: identity.clone(),
            };
            let capabilities = |target: FrozenTrackerTarget| {
                devices.provider.execute(
                    &coordinator,
                    DeviceAction::Tracker {
                        target,
                        action: TrackerAction::Custom {
                            namespace: "slimenrf".into(),
                            command: "capabilities".into(),
                            lease: CustomCommandLease::SharedRead,
                            payload: json!(null),
                        },
                    },
                )
            };

            assert!(matches!(
                capabilities(target.clone()),
                Ok(DeviceActionOutcome::CustomPayload { .. })
            ));

            // Disconnect without calling inspect(): capabilities must revalidate and report NotConnected.
            live_ports.lock().unwrap().clear();
            assert_eq!(capabilities(target.clone()), Err(Error::NotConnected));

            // Reconnect the same tracker without calling inspect(): generation bumped -> TargetChanged.
            *live_ports.lock().unwrap() = vec![serial_port("COM7", "AA:BB:CC:DD:EE:FF")];
            assert_eq!(capabilities(target.clone()), Err(Error::TargetChanged));
            let reconnected = FrozenTrackerTarget::DirectSerial {
                port_id: "COM7".into(),
                port_gen: *port_gen + 1,
                identity: "AA:BB:CC:DD:EE:FF".into(),
            };
            assert!(matches!(
                capabilities(reconnected.clone()),
                Ok(DeviceActionOutcome::CustomPayload { .. })
            ));

            // Replace the tracker on the same COM port without calling inspect(): TargetChanged.
            *live_ports.lock().unwrap() = vec![serial_port("COM7", "11:22:33:44:55:66")];
            assert_eq!(capabilities(reconnected), Err(Error::TargetChanged));

            // Lease check precedes fresh enumeration: an active wireless lease on the same physical
            // tracker returns Busy even if the USB port is now gone.
            let replacement = FrozenTrackerTarget::DirectSerial {
                port_id: "COM7".into(),
                port_gen: *port_gen + 2,
                identity: "11:22:33:44:55:66".into(),
            };
            let wireless = FrozenTrackerTarget::Wireless {
                receiver_serial: "rx".into(),
                slot: 1,
                rf_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
                persistent_id: "11:22:33:44:55:66".into(),
            };
            let held = coordinator
                .try_acquire_tracker(&wireless, DeviceOperation::WirelessCalibration)
                .unwrap();
            live_ports.lock().unwrap().clear();
            assert_eq!(
                capabilities(replacement),
                Err(Error::Busy {
                    operation: DeviceOperation::WirelessCalibration,
                })
            );
            drop(held);
        }

        #[test]
        fn transient_serial_discovery_error_preserves_port_generation_and_reports_transport() {
            use dangofbt_host::{
                CustomCommandLease, DeviceAction, DeviceActionOutcome, TrackerAction,
            };
            use serde_json::json;

            let serial_port = |id: &str, serial: &str| SerialPortInfo {
                id: id.into(),
                label: "Tracker".into(),
                vid: Some(0x1209),
                pid: Some(0x7692),
                serial_number: Some(serial.into()),
                product: None,
                kind: SerialDeviceKind::SlimeNrfTracker,
                commands: vec![],
            };

            let state: Arc<Mutex<Result<Vec<SerialPortInfo>, String>>> =
                Arc::new(Mutex::new(Ok(vec![serial_port("COM7", "010203040506")])));
            let read_state = Arc::clone(&state);
            let routes = Arc::new(ReceiverControlRoutes::new());
            let ports = Arc::new(Ports::new(
                routes.clone(),
                Arc::new(move || read_state.lock().unwrap().clone()),
            ));
            let provider = SlimeNrfProvider::new(routes, Arc::new(|| unreachable!()))
                .with_direct_console(ports.clone());
            let devices = Devices { provider, ports };
            let coordinator = DeviceOperationCoordinator::new();

            let initial = devices.inspect(DeviceManagementSnapshot::default(), &coordinator);
            let UntrackedDeviceSnapshot::WiredUsbTracker {
                identity,
                port_id,
                port_gen,
                ..
            } = &initial.untracked_devices[0]
            else {
                panic!("expected wired USB tracker");
            };
            let target = FrozenTrackerTarget::DirectSerial {
                port_id: port_id.clone(),
                port_gen: *port_gen,
                identity: identity.clone(),
            };
            let capabilities = |target: FrozenTrackerTarget| {
                devices.execute(
                    &coordinator,
                    DeviceAction::Tracker {
                        target,
                        action: TrackerAction::Custom {
                            namespace: "slimenrf".into(),
                            command: "capabilities".into(),
                            lease: CustomCommandLease::SharedRead,
                            payload: json!(null),
                        },
                    },
                )
            };

            assert!(matches!(
                capabilities(target.clone()),
                Ok(DeviceActionOutcome::CustomPayload { .. })
            ));

            // Inject transient OS discovery failure: inspect preserves cached port_gen,
            // DirectConsole::trackers preserves cached state, and capabilities returns Transport.
            *state.lock().unwrap() = Err("udev busy".into());
            let during_err = devices.inspect(DeviceManagementSnapshot::default(), &coordinator);
            assert!(matches!(
                during_err.untracked_devices.as_slice(),
                [UntrackedDeviceSnapshot::WiredUsbTracker {
                    port_id: cached_port,
                    port_gen: cached_gen,
                    ..
                }] if cached_port == port_id && *cached_gen == *port_gen
            ));
            assert_eq!(devices.ports.trackers().len(), 1);
            assert_eq!(devices.ports.trackers()[0].port_gen, *port_gen);
            assert_eq!(
                capabilities(target.clone()),
                Err(Error::Transport {
                    reason: "udev busy".into(),
                })
            );

            // Recovery restores normal enumeration with the original port_gen intact.
            *state.lock().unwrap() = Ok(vec![serial_port("COM7", "010203040506")]);
            let recovered = devices.inspect(DeviceManagementSnapshot::default(), &coordinator);
            assert!(matches!(
                recovered.untracked_devices.as_slice(),
                [UntrackedDeviceSnapshot::WiredUsbTracker {
                    port_id: recovered_port,
                    port_gen: recovered_gen,
                    ..
                }] if recovered_port == port_id && *recovered_gen == *port_gen
            ));
            assert!(matches!(
                capabilities(target.clone()),
                Ok(DeviceActionOutcome::CustomPayload { .. })
            ));

            // Moving the same USB tracker to another COM port reports TargetChanged, not NotConnected.
            *state.lock().unwrap() = Ok(vec![serial_port("COM8", "010203040506")]);
            assert_eq!(capabilities(target), Err(Error::TargetChanged));
        }

        #[test]
        fn cross_route_leases_exclude_wireless_and_usb_for_hid_bare_and_associated_serials() {
            use dangofbt_host::{
                CustomCommandLease, DeviceAction, TrackerAction, TrackerManagementSnapshot,
            };
            use serde_json::json;

            let serial_port = |id: &str, serial: &str| SerialPortInfo {
                id: id.into(),
                label: "Tracker".into(),
                vid: Some(0x1209),
                pid: Some(0x7692),
                serial_number: Some(serial.into()),
                product: None,
                kind: SerialDeviceKind::SlimeNrfTracker,
                commands: vec![],
            };

            let live_ports = Arc::new(Mutex::new(vec![
                serial_port("COM7", "010203040506"),
                serial_port("COM8", "USB-SERIAL-ASSOC"),
            ]));
            let read_ports = Arc::clone(&live_ports);
            let routes = Arc::new(ReceiverControlRoutes::new());
            let ports = Arc::new(Ports::new(
                routes.clone(),
                Arc::new(move || Ok(read_ports.lock().unwrap().clone())),
            ));
            let provider = SlimeNrfProvider::new(routes, Arc::new(|| unreachable!()))
                .with_direct_console(ports.clone());
            let devices = Arc::new(Devices { provider, ports });
            let coordinator = DeviceOperationCoordinator::new();

            let bare_radio = FrozenTrackerTarget::Wireless {
                receiver_serial: "rx".into(),
                slot: 1,
                rf_addr: [1, 2, 3, 4, 5, 6],
                persistent_id: "hid:010203040506".into(),
            };
            let assoc_radio = FrozenTrackerTarget::Wireless {
                receiver_serial: "rx".into(),
                slot: 2,
                rf_addr: [0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f],
                persistent_id: "hid:0A0B0C0D0E0F".into(),
            };

            let snapshot = DeviceManagementSnapshot {
                trackers: vec![
                    TrackerManagementSnapshot {
                        persistent_id: "hid:010203040506".into(),
                        online: true,
                        firmware_version: None,
                        battery_pct: None,
                        rssi_dbm: None,
                        mag_enabled: None,
                        capabilities: TrackerCapabilities::slime_nrf_usb_hid_only(
                            "010203040506",
                            true,
                        ),
                        target: None,
                    },
                    TrackerManagementSnapshot {
                        persistent_id: "hid:0A0B0C0D0E0F".into(),
                        online: true,
                        firmware_version: None,
                        battery_pct: None,
                        rssi_dbm: None,
                        mag_enabled: None,
                        capabilities: TrackerCapabilities::slime_nrf_usb_hid_only(
                            "USB-SERIAL-ASSOC",
                            true,
                        ),
                        target: None,
                    },
                ],
                ..Default::default()
            };
            let merged = devices.inspect(snapshot, &coordinator);
            let bare_direct = merged.trackers[0].target.clone().unwrap();
            let assoc_direct = merged.trackers[1].target.clone().unwrap();
            // USB targets retain the physical USB serial for CDC port verification.
            assert!(matches!(
                &bare_direct,
                FrozenTrackerTarget::DirectSerial { identity, port_id, .. }
                    if &**identity == "010203040506" && &**port_id == "COM7"
            ));
            assert!(matches!(
                &assoc_direct,
                FrozenTrackerTarget::DirectSerial { identity, port_id, .. }
                    if &**identity == "USB-SERIAL-ASSOC" && &**port_id == "COM8"
            ));

            let exec_custom = |target: &FrozenTrackerTarget, command: &str, lease| {
                devices.execute(
                    &coordinator,
                    DeviceAction::Tracker {
                        target: target.clone(),
                        action: TrackerAction::Custom {
                            namespace: "slimenrf".into(),
                            command: command.into(),
                            lease,
                            payload: json!(null),
                        },
                    },
                )
            };

            for (radio_target, direct_target) in
                [(&bare_radio, &bare_direct), (&assoc_radio, &assoc_direct)]
            {
                // Wireless OTA / calibration blocks direct USB custom commands and T-Cal dump.
                for op in [
                    DeviceOperation::WirelessCalibration,
                    DeviceOperation::WirelessOta,
                ] {
                    let held = coordinator.try_acquire_tracker(radio_target, op).unwrap();
                    assert_eq!(
                        exec_custom(
                            direct_target,
                            "capabilities",
                            CustomCommandLease::SharedRead
                        ),
                        Err(Error::Busy { operation: op })
                    );
                    assert_eq!(
                        exec_custom(direct_target, "meow", CustomCommandLease::ExclusiveControl),
                        Err(Error::Busy { operation: op })
                    );
                    assert_eq!(
                        devices.start_calibration(
                            &coordinator,
                            direct_target.clone(),
                            SensorCalibrationKind::GyroZro,
                        ),
                        Err(Error::Busy { operation: op })
                    );
                    assert!(
                        devices
                            .dump(&coordinator, direct_target.clone())
                            .is_err_and(|msg| msg.contains("busy"))
                    );
                    drop(held);
                }

                // Direct USB calibration blocks wireless custom commands.
                let wired = coordinator
                    .try_acquire_tracker(direct_target, DeviceOperation::WiredCalibration)
                    .unwrap();
                assert_eq!(
                    coordinator
                        .try_acquire_tracker_custom(radio_target, CustomCommandLease::SharedRead)
                        .unwrap_err(),
                    Error::Busy {
                        operation: DeviceOperation::WiredCalibration,
                    }
                );
                assert_eq!(
                    coordinator
                        .try_acquire_tracker_custom(
                            radio_target,
                            CustomCommandLease::ExclusiveControl,
                        )
                        .unwrap_err(),
                    Error::Busy {
                        operation: DeviceOperation::WiredCalibration,
                    }
                );
                drop(wired);
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct RemoteFirmware {
    versions: Vec<Version>,
    artifacts: Vec<Artifact>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SourceChannel", rename_all = "camelCase")]
enum ChannelWire {
    Release,
    TrackerCi,
    ReceiverCi,
    BootloaderRelease,
    BootloaderCi,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct FirmwareChannel(#[serde(with = "ChannelWire")] pub(crate) SourceChannel);

fn version_json(version: &Version) -> JsonValue {
    json!({
        "channel": FirmwareChannel(version.channel()), "id": version.id(), "name": version.name,
        "publishedAt": version.published_at, "commit": version.commit, "url": version.url,
    })
}

fn artifact_json(catalog: &BoardCatalog, artifact: &Artifact) -> JsonValue {
    json!({
        "version": version_json(artifact.version()), "kind": artifact.kind(), "name": artifact.name(),
        "size": artifact.size(), "url": artifact.url(), "sha256": artifact.sha256(),
        "matchedBoardTargets": catalog.matching_board_targets(artifact.name(), artifact.kind()),
    })
}

fn download_firmware(artifact: &Artifact, directory: &Path) -> Result<JsonValue, String> {
    let files = remote_sources::download(artifact).map_err(|e| e.to_string())?;
    let mut result = Vec::with_capacity(files.len());
    for file in files {
        let path = directory.join(&file.sha256).join(&file.name);
        fs::create_dir_all(path.parent().ok_or("Invalid firmware path")?)
            .and_then(|()| fs::write(&path, file.bytes))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        result.push(json!({
            "name": file.name, "path": path, "sha256": file.sha256, "provenance": file.provenance,
        }));
    }
    Ok(JsonValue::Array(result))
}

const STAGING_BYTES: u64 = 32 * 1024 * 1024;

fn read_firmware(path: &str, remaining: u64) -> Result<Vec<u8>, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("{path}: {e}"))?;
    if !metadata.is_file() || metadata.len() > remaining {
        return Err(format!(
            "Expected a firmware file within the 32 MiB staging budget: {path}"
        ));
    }
    fs::read(path).map_err(|e| format!("{path}: {e}"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FirmwareSelection {
    pub(crate) candidate: FirmwareCandidateSnapshot,
    pub(crate) image_ref: String,
}

pub(crate) fn unified_job_json(job: &UnifiedFirmwareJob) -> JsonValue {
    json!({"id": job.id, "candidate": job.candidate, "state": job.state})
}

#[cfg(any(target_os = "android", target_os = "ios"))]
const WIRED_UNSUPPORTED: &str = "Wired UF2/OpenDFU flashing is only supported on desktop";

#[cfg(any(target_os = "android", target_os = "ios"))]
fn check_wireless(candidate: &FirmwareCandidateSnapshot) -> Result<(), String> {
    use dangofbt_host::{FirmwareTarget, FrozenTrackerTarget, ProtocolFamily};

    if matches!(
        candidate.method,
        FirmwareMethod::Uf2Single
            | FirmwareMethod::Uf2Batch
            | FirmwareMethod::OpenDfu
            | FirmwareMethod::EspSerial
    ) || matches!(
        candidate.target,
        FirmwareTarget::BootloaderVolume { .. }
            | FirmwareTarget::Tracker(FrozenTrackerTarget::DirectSerial { .. })
            | FirmwareTarget::Receiver {
                family: ProtocolFamily::Uf2Bootloader
                    | ProtocolFamily::OpenDfuBootloader
                    | ProtocolFamily::SlimeNrfUsbDirect,
                ..
            }
    ) {
        return Err(WIRED_UNSUPPORTED.into());
    }
    Ok(())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn latest_uf2_batch(engine: &EngineHandle) -> Option<UnifiedFirmwareJob> {
    engine
        .unified_firmware()
        .jobs()
        .into_iter()
        .rev()
        .find(|job| job.candidate.method == FirmwareMethod::Uf2Batch)
}

#[cfg(any(test, not(any(target_os = "android", target_os = "ios"))))]
pub(crate) fn uf2_batch_json(state: FirmwareJobState) -> JsonValue {
    let active = matches!(
        state,
        FirmwareJobState::Preparing
            | FirmwareJobState::Transferring { .. }
            | FirmwareJobState::Activating
    );
    json!({"active": active, "state": state})
}

impl DeviceHubSession {
    pub(crate) async fn discover_firmware_impl(this: Instance<Self>) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| {
            let candidates = engine
                .unified_firmware()
                .discover()
                .map_err(|e| e.to_string())?;
            device_json(candidates)
        })
        .await
    }

    pub(crate) async fn refresh_firmware_impl(
        this: Instance<Self>,
        receiver_serial: JsonValue,
    ) -> Result<JsonValue, String> {
        let serial: Option<String> = device_input(receiver_serial)?;
        with_device_engine(this, move |engine| {
            let candidates = engine
                .unified_firmware()
                .refresh_discover(serial.as_deref())
                .map_err(|e| e.to_string())?;
            device_json(candidates)
        })
        .await
    }

    pub(crate) async fn list_remote_versions_impl(
        this: Instance<Self>,
        channel: JsonValue,
    ) -> Result<JsonValue, String> {
        let FirmwareChannel(channel) = device_input(channel)?;
        let state = this.with(|session| Rc::clone(&session.state));
        let (versions, result) = with_device_engine(this, move |engine| {
            let versions =
                remote_sources::list_versions(engine.unified_firmware().catalog(), channel)
                    .map_err(|e| e.to_string())?;
            let result = JsonValue::Array(versions.iter().map(version_json).collect());
            Ok((versions, result))
        })
        .await?;
        let cache = &mut state.borrow_mut().remote_firmware;
        cache.versions.retain(|v| v.channel() != channel);
        cache.versions.extend(versions);
        Ok(result)
    }

    pub(crate) async fn list_remote_artifacts_impl(
        this: Instance<Self>,
        version: JsonValue,
    ) -> Result<JsonValue, String> {
        let state = this.with(|session| Rc::clone(&session.state));
        let selected = state
            .borrow()
            .remote_firmware
            .versions
            .iter()
            .find(|v| Some(v.id()) == version["id"].as_u64() && version_json(v) == version)
            .cloned()
            .ok_or("Unknown remote firmware version")?;
        let channel = selected.channel();
        let id = selected.id();
        let (artifacts, result) = with_device_engine(this, move |engine| {
            let catalog = engine.unified_firmware().catalog();
            let artifacts =
                remote_sources::list_artifacts(catalog, &selected).map_err(|e| e.to_string())?;
            let result = JsonValue::Array(
                artifacts
                    .iter()
                    .map(|artifact| artifact_json(catalog, artifact))
                    .collect(),
            );
            Ok((artifacts, result))
        })
        .await?;
        let cache = &mut state.borrow_mut().remote_firmware;
        cache
            .artifacts
            .retain(|a| a.version().channel() != channel || a.version().id() != id);
        cache.artifacts.extend(artifacts);
        Ok(result)
    }

    pub(crate) async fn download_remote_firmware_impl(
        this: Instance<Self>,
        artifact: JsonValue,
    ) -> Result<JsonValue, String> {
        let (selected, directory) = this.with(|session| -> Result<_, &str> {
            let state = session.state.borrow();
            let engine = running_engine_handle().ok_or("engine not attached")?;
            let catalog = engine.unified_firmware().catalog();
            let selected = state
                .remote_firmware
                .artifacts
                .iter()
                .find(|a| {
                    Some(a.url()) == artifact["url"].as_str()
                        && Some(a.name()) == artifact["name"].as_str()
                        && artifact_json(catalog, a) == artifact
                })
                .ok_or("Unknown remote firmware artifact")?;
            Ok((selected.clone(), engine.config_dir().join("firmware")))
        })?;
        blocking(move || download_firmware(&selected, &directory))
            .await
            .map_err(|e| e.to_string())?
    }

    pub(crate) async fn stage_local_firmware_impl(
        this: Instance<Self>,
        candidate: JsonValue,
        path: String,
    ) -> Result<String, String> {
        let candidate: FirmwareCandidateSnapshot = device_input(candidate)?;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        check_wireless(&candidate)?;
        with_device_engine(this, move |engine| {
            let bytes = read_firmware(&path, STAGING_BYTES)?;
            engine
                .unified_firmware()
                .stage_image(&candidate, &path, bytes)
                .map_err(|e| e.to_string())
        })
        .await
    }

    pub(crate) async fn discard_firmware_image_impl(
        this: Instance<Self>,
        image_ref: String,
    ) -> Result<bool, String> {
        with_device_engine(this, move |engine| {
            Ok(engine.unified_firmware().discard_image(&image_ref))
        })
        .await
    }

    pub(crate) async fn match_local_firmware_batch_impl(
        this: Instance<Self>,
        paths: JsonValue,
        kind: JsonValue,
    ) -> Result<JsonValue, String> {
        let paths: Vec<String> = device_input(paths)?;
        let kind: FirmwareUpdateKind = device_input(kind)?;
        with_device_engine(this, move |engine| {
            let mut remaining = STAGING_BYTES;
            let mut images = Vec::with_capacity(paths.len());
            for path in &paths {
                let bytes = read_firmware(path, remaining)?;
                remaining = remaining.saturating_sub(bytes.len() as u64);
                images.push(bytes);
            }
            let files: Vec<_> = paths
                .iter()
                .zip(&images)
                .map(|(path, bytes)| {
                    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
                    (name, bytes.as_slice())
                })
                .collect();
            let targets = engine
                .unified_firmware()
                .catalog()
                .match_local_files(&files, kind)
                .map_err(|e| e.to_string())?;
            Ok(JsonValue::Array(
                paths
                    .iter()
                    .zip(targets)
                    .map(|(path, board)| {
                        let role = board.esb_ota_kind.map(|role| match role {
                            EsbOtaKind::Tracker => "tracker",
                            EsbOtaKind::Receiver => "receiver",
                        });
                        json!({
                            "path": path,
                            "boardId": board.board_id,
                            "boardTarget": board.board_target,
                            "esbOtaKind": role,
                        })
                    })
                    .collect(),
            ))
        })
        .await
    }

    pub(crate) async fn enqueue_firmware_impl(
        this: Instance<Self>,
        selections: JsonValue,
    ) -> Result<JsonValue, String> {
        let selections: Vec<FirmwareSelection> = device_input(selections)?;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        for selection in &selections {
            check_wireless(&selection.candidate)?;
        }
        with_device_engine(this, move |engine| {
            let jobs: Vec<_> = selections
                .iter()
                .map(|s| (&s.candidate, s.image_ref.as_str()))
                .collect();
            let ids = engine
                .unified_firmware()
                .enqueue(engine.device_management().coordinator(), &jobs)
                .map_err(|e| e.to_string())?;
            device_json(ids)
        })
        .await
    }

    pub(crate) async fn firmware_jobs_impl(this: Instance<Self>) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| {
            Ok(JsonValue::Array(
                engine
                    .unified_firmware()
                    .jobs()
                    .iter()
                    .map(unified_job_json)
                    .collect(),
            ))
        })
        .await
    }

    pub(crate) async fn cancel_firmware_job_impl(
        this: Instance<Self>,
        job_id: u64,
    ) -> Result<(), String> {
        with_device_engine(this, move |engine| {
            engine
                .unified_firmware()
                .cancel_firmware_update(job_id)
                .map_err(|e| e.to_string())
        })
        .await
    }

    pub(crate) async fn reconcile_firmware_activation_impl(
        this: Instance<Self>,
        job_id: u64,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, move |engine| {
            let state = engine
                .unified_firmware()
                .reconcile_activation(job_id)
                .map_err(|e| e.to_string())?;
            device_json(state)
        })
        .await
    }

    pub(crate) async fn exit_uf2_dfu_impl(
        this: Instance<Self>,
        volume_identity: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, volume_identity);
            Err(WIRED_UNSUPPORTED.into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        with_device_engine(this, move |engine| {
            use dangofbt_host::{BootloaderDeviceKind, DeviceOperation, ManagedDeviceId, uf2};

            let volume = uf2::discover()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|v| v.identity() == volume_identity)
                .ok_or("UF2 volume disconnected")?;
            let _lease = engine
                .device_management()
                .coordinator()
                .try_acquire_device(
                    ManagedDeviceId::BootloaderVolume {
                        kind: BootloaderDeviceKind::Uf2,
                        volume_identity: volume_identity.into(),
                    },
                    DeviceOperation::DeviceFirmwareUpdate,
                )
                .map_err(|e| e.to_string())?;
            device_json(uf2::exit_dfu(&volume).map_err(|e| e.to_string())?)
        })
        .await
    }

    pub(crate) async fn start_uf2_batch_impl(
        this: Instance<Self>,
        selection: JsonValue,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, selection);
            Err(WIRED_UNSUPPORTED.into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let selection: FirmwareSelection = device_input(selection)?;
            if selection.candidate.method != FirmwareMethod::Uf2Batch {
                return Err("Select a continuous UF2 batch candidate".into());
            }
            with_device_engine(this, move |engine| {
                let hub = engine.unified_firmware();
                let id = hub
                    .start_firmware_update(
                        engine.device_management().coordinator(),
                        &selection.candidate,
                        &selection.image_ref,
                    )
                    .map_err(|e| e.to_string())?;
                Ok(uf2_batch_json(
                    hub.firmware_job(id).map_err(|e| e.to_string())?,
                ))
            })
            .await
        }
    }

    pub(crate) async fn stop_uf2_batch_impl(this: Instance<Self>) -> Result<(), String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(WIRED_UNSUPPORTED.into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        with_device_engine(this, |engine| {
            if let Some(job) = latest_uf2_batch(engine) {
                engine
                    .unified_firmware()
                    .cancel_firmware_update(job.id)
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })
        .await
    }

    pub(crate) async fn uf2_batch_status_impl(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(WIRED_UNSUPPORTED.into())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        with_device_engine(this, |engine| {
            Ok(latest_uf2_batch(engine).map_or(JsonValue::Null, |job| uf2_batch_json(job.state)))
        })
        .await
    }
}
