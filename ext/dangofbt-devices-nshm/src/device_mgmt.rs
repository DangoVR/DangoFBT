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
        let snapshot = self.usb.inspect(snapshot);
        snapshot
    }

    fn execute(&self, action: DeviceAction) -> Result<DeviceActionOutcome, DeviceActionError> {
        let hub = self.engine.device_management();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let DeviceAction::Tracker {
            target: FrozenTrackerTarget::DirectSerial { .. },
            ..
        } = &action
        {
            use dangofbt_host::DeviceManagementProvider;
            return self.usb.provider.execute(hub.coordinator(), action);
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
        if matches!(target, FrozenTrackerTarget::DirectSerial { .. }) {
            use dangofbt_host::SensorCalibrationProvider;
            let mut session = self.usb.provider.calibration().start_calibration(
                hub.coordinator(),
                target,
                kind,
            )?;
            session.session_id |= usb::SESSION_BIT;
            self.usb.observe(&session);
            return Ok(session);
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
            devices.usb.dump(
                devices.engine.device_management().coordinator(),
                device_input(target)?,
            )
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
        CalibrationSessionSnapshot, CapabilityAvailability, DeviceActionError as Error,
        DeviceManagementSnapshot, DeviceOperation, DeviceOperationCoordinator, DirectConsole,
        DirectTracker, EngineHandle, FrozenTrackerTarget, SensorCalibrationProvider,
        SlimeNrfProvider, TrackerCapabilities, TrackerLinkKind, UntrackedDeviceSnapshot, opendfu,
        serial_console::{
            SerialConsoleManager, SerialDeviceKind, SerialLineEntry, SerialLineKind,
            SerialPortInfo, enumerate_serial_ports,
        },
        uf2,
    };

    // Direct sessions have their own local IDs. Keep both namespaces exact in a JS number.
    pub(super) const SESSION_BIT: u64 = 1 << 52;

    pub(crate) struct Devices {
        pub(super) provider: SlimeNrfProvider,
        ports: Arc<Ports>,
    }

    #[derive(Default)]
    struct Ports {
        inventory: Mutex<Inventory>,
        readers: Mutex<BTreeMap<Box<str>, Reader>>,
    }

    #[derive(Default)]
    pub(crate) struct Inventory {
        generation: u64,
        trackers: Vec<DirectTracker>,
    }

    impl Devices {
        pub(super) fn new(engine: &EngineHandle) -> Arc<Self> {
            let ports = Arc::new(Ports::default());
            let core = engine.core().clone();
            let provider = SlimeNrfProvider::new(
                engine.hid_control_routes(),
                Arc::new(move || core.latest_overview()),
            )
            .with_direct_console(ports.clone());
            Arc::new(Self { provider, ports })
        }

        pub(super) fn inspect(
            &self,
            mut snapshot: DeviceManagementSnapshot,
        ) -> DeviceManagementSnapshot {
            let ports = enumerate_serial_ports();
            self.ports
                .inventory
                .lock()
                .expect("USB inventory")
                .refresh(&mut snapshot, ports);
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
            if let Ok(ports) = opendfu::discover() {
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

    impl Inventory {
        pub(crate) fn refresh(
            &mut self,
            snapshot: &mut DeviceManagementSnapshot,
            ports: Vec<SerialPortInfo>,
        ) {
            let old = std::mem::take(&mut self.trackers);
            for port in ports {
                if port.kind != SerialDeviceKind::SlimeNrfTracker
                    || port.id.starts_with("/dev/tty.")
                {
                    continue;
                }
                let Some(serial) = port.serial_number.filter(|s| !s.trim().is_empty()) else {
                    continue;
                };
                if let Some((vid, pid)) = port.vid.zip(port.pid) {
                    let product = port.product.as_deref();
                    // Some CDC interfaces omit the receiver name reported by the sibling HID interface.
                    if dangofbt_protocol::hid::is_slimenrf_hid_receiver(vid, pid, product)
                        || (SerialDeviceKind::matches_receiver(vid, pid, product)
                            && snapshot.receivers.iter().any(|receiver| {
                                receiver.online
                                    && !receiver.capabilities.channels.remote_forwarded
                                    && receiver.serial.trim().eq_ignore_ascii_case(&serial)
                            }))
                    {
                        continue;
                    }
                }
                let identity = serial.into_boxed_str();
                let port_id = port.id.into_boxed_str();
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
                let row = snapshot.trackers.iter_mut().find(|row| {
                    row.persistent_id.eq_ignore_ascii_case(&identity)
                        || matches!(&row.capabilities.link, TrackerLinkKind::DirectUsb { port_id }
                            if port_id.eq_ignore_ascii_case(&identity))
                });
                let has_mag = row.as_ref().is_some_and(|r| {
                    r.capabilities.calibrations.mag_cal != CapabilityAvailability::Unsupported
                });
                let capabilities =
                    TrackerCapabilities::slime_nrf_usb_direct(port_id.clone(), has_mag);
                self.trackers.push(DirectTracker {
                    identity: identity.clone(),
                    port_id: port_id.clone(),
                    port_gen,
                    has_mag,
                });
                if let Some(row) = row {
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
            self.inventory
                .lock()
                .expect("USB inventory")
                .trackers
                .clone()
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
                    .trackers()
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
