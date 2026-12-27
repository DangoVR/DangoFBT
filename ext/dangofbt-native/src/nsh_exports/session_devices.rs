use std::num::NonZeroU64;
use std::time::Duration;

use dangofbt_domain::{Command, ProfileEpoch, TrackerIdentity, TrackerKey};
use dangofbt_host::{FirmwareOtaTarget, TelemetryTopic};
use nsh_core::JsonValue;
use serde_json::{Map, json};

use super::DangoFbtEngineSession;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::formatters::{SerialDeviceMatchIndex, serial_json};
use super::formatters::{
    dongle_metadata, firmware_job_json, firmware_target_json, tracker_metadata,
    tracker_network_addresses,
};
use super::ui_state::decimate_imu_samples;
use super::wire::{WireBone, wire_object};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) use console::{HidConsole, hid_serial};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) mod console {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use dangofbt_host::serial_console::{
        SerialConsoleSnapshot, SerialDeviceKind, SerialLineEntry, SerialLineKind, SerialPortInfo,
        SerialSystemEvent,
    };
    use dangofbt_host::{
        EngineHandle, HidConsoleInfo, HidConsoleLogLevel, HidConsoleSessionState,
        enumerate_slimenrf_hid_consoles,
    };

    const PREFIX: &str = "hid-console:";
    const COMMANDS: &[(&str, &str)] = &[
        ("get-info", "info"),
        ("reboot", "reboot"),
        ("pair", "pair"),
        ("exit", "exit"),
        ("dfu", "dfu"),
        ("meow", "meow"),
        ("clear-pairing", "clear"),
    ];

    pub(in super::super) fn hid_serial(port: &str) -> Option<&str> {
        port.strip_prefix(PREFIX)
    }

    pub(in super::super) fn command_line(
        command: &str,
        raw: bool,
        limit: usize,
    ) -> Result<&str, String> {
        if limit == 0 {
            return Err("HID console does not support commands".into());
        }
        let line = if raw {
            command.trim_end_matches(['\r', '\n'])
        } else {
            COMMANDS
                .iter()
                .find_map(|&(name, wire)| (name == command).then_some(wire))
                .ok_or_else(|| format!("unsupported serial command: {command}"))?
        };
        if line.trim().is_empty() || line.contains(['\0', '\r', '\n']) || line.len() > limit {
            return Err(format!(
                "expected one nonempty HID console line of at most {limit} bytes"
            ));
        }
        Ok(line)
    }

    pub(in super::super) fn discovered_ports(
        devices: impl IntoIterator<Item = HidConsoleInfo>,
    ) -> Vec<SerialPortInfo> {
        let mut ports: Vec<_> = devices
            .into_iter()
            .filter_map(|info| {
                let serial = info.serial.as_deref()?.trim();
                (!serial.is_empty()).then(|| port(serial, Some((info.vid, info.pid))))
            })
            .collect();
        ports.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        ports.dedup_by(|a, b| a.id == b.id);
        ports
    }

    fn port(serial: &str, usb_ids: Option<(u16, u16)>) -> SerialPortInfo {
        let (vid, pid) = usb_ids.unzip();
        SerialPortInfo {
            id: format!("{PREFIX}{serial}"),
            label: format!("SlimeNRF Receiver — {serial}"),
            vid,
            pid,
            serial_number: Some(serial.to_owned()),
            product: None,
            kind: SerialDeviceKind::SlimeNrfReceiver,
            commands: COMMANDS.iter().map(|&(name, _)| name).collect(),
        }
    }

    enum Request {
        Poll {
            discover: bool,
        },
        Open {
            serial: String,
            generation: u64,
            resumed: bool,
        },
        Send {
            serial: String,
            line: String,
        },
        Close,
    }

    #[derive(Default)]
    struct History {
        usb_ids: Option<(u16, u16)>,
        lines: VecDeque<SerialLineEntry>,
    }

    #[derive(Default)]
    pub(in super::super) struct Cache {
        ports: Vec<SerialPortInfo>,
        histories: BTreeMap<String, History>,
        revision: u64,
        generation: u64,
        selected: Option<String>,
        viewed: Option<String>,
        command_limit: Option<usize>,
        polling: bool,
        last_scan: Option<Instant>,
    }

    impl Cache {
        pub(in super::super) fn set_ports(&mut self, ports: Vec<SerialPortInfo>) {
            for port in &self.ports {
                if let Some(history) = port
                    .serial_number
                    .as_deref()
                    .and_then(|s| self.histories.get_mut(s))
                {
                    history.usb_ids = port.vid.zip(port.pid);
                }
            }
            self.ports = ports;
            self.last_scan = Some(Instant::now());
        }

        fn push(&mut self, serial: &str, mut line: SerialLineEntry) {
            self.revision += 1;
            line.id = self.revision;
            let history = if let Some(lines) = self.histories.get_mut(serial) {
                lines
            } else {
                if self.histories.len() == 16
                    && let Some(oldest) = self
                        .histories
                        .iter()
                        .min_by_key(|(_, history)| history.lines.back().map(|line| line.id))
                        .map(|(key, _)| key.clone())
                {
                    self.histories.remove(&oldest);
                }
                self.histories.entry(serial.to_owned()).or_default()
            };
            if history.lines.len() == 2000 {
                history.lines.pop_front();
            }
            history.lines.push_back(line);
        }

        fn log(
            &mut self,
            serial: &str,
            kind: SerialLineKind,
            text: String,
            event: Option<SerialSystemEvent>,
        ) {
            let time_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            self.push(
                serial,
                SerialLineEntry {
                    id: 0,
                    time_ms,
                    kind,
                    text,
                    event,
                },
            );
        }

        pub(in super::super) fn event(&mut self, serial: &str, event: SerialSystemEvent) {
            self.log(
                serial,
                SerialLineKind::System,
                event.fallback_text(),
                Some(event),
            );
        }

        pub(in super::super) fn merge(
            &mut self,
            snapshot: &mut SerialConsoleSnapshot,
            lines: bool,
        ) {
            self.viewed = snapshot
                .viewed_port
                .as_deref()
                .and_then(hid_serial)
                .map(str::to_owned);
            snapshot.ports.extend_from_slice(&self.ports);
            snapshot.lines_revision += self.revision;
            for (serial, history) in &self.histories {
                let id = format!("{PREFIX}{serial}");
                if !self.ports.iter().any(|item| item.id == id) {
                    snapshot
                        .offline_logged_ports
                        .push(port(serial, history.usb_ids));
                }
                snapshot.port_log_counts.insert(id, history.lines.len());
            }
            let Some(serial) = snapshot.viewed_port.as_deref().and_then(hid_serial) else {
                return;
            };
            snapshot.lines.clear();
            snapshot.line_count = 0;
            snapshot.wifi_scan = Default::default();
            if let Some(history) = self.histories.get(serial) {
                snapshot.line_count = history.lines.len();
                if lines {
                    snapshot.lines.extend(history.lines.iter().cloned());
                }
            }
            if self.selected.as_deref() == Some(serial) {
                if let Some(limit) = self.command_limit {
                    let mut opened = self
                        .ports
                        .iter()
                        .find(|p| p.serial_number.as_deref() == Some(serial))
                        .cloned()
                        .unwrap_or_else(|| {
                            port(serial, self.histories.get(serial).and_then(|h| h.usb_ids))
                        });
                    if limit == 0 {
                        opened.commands.clear();
                    }
                    snapshot.opened_port = Some(opened);
                } else {
                    snapshot.reconnecting = true;
                }
            }
        }
    }

    #[derive(Default)]
    pub(in super::super) struct HidConsole {
        worker: Option<mpsc::Sender<Request>>,
        cache: Arc<Mutex<Cache>>,
    }

    impl Drop for HidConsole {
        fn drop(&mut self) {
            self.close(false);
        }
    }

    impl HidConsole {
        pub(super) fn attach(&mut self, engine: &EngineHandle) -> Result<(), String> {
            if self.worker.is_none() {
                let (tx, rx) = mpsc::channel();
                let cache = Arc::clone(&self.cache);
                let engine = engine.clone();
                std::thread::Builder::new()
                    .name("console-bridge".into())
                    .spawn(move || run(&engine, rx, &cache))
                    .map_err(|err| err.to_string())?;
                self.worker = Some(tx);
            }
            Ok(())
        }

        pub(super) fn merge(&self, snapshot: &mut SerialConsoleSnapshot, lines: bool) {
            let mut cache = self.cache.lock().expect("console cache");
            if !cache.polling
                && let Some(worker) = &self.worker
            {
                let discover = cache
                    .last_scan
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(1));
                if discover || cache.selected.is_some() {
                    cache.polling = worker.send(Request::Poll { discover }).is_ok();
                }
            }
            cache.merge(snapshot, lines);
        }

        pub(super) fn open(&self, serial: &str, resumed: bool) -> Result<(), String> {
            if serial.trim().is_empty() {
                return Err("missing receiver USB serial".into());
            }
            let mut cache = self.cache.lock().expect("console cache");
            if cache.selected.as_deref() == Some(serial) {
                return Ok(());
            }
            let generation = cache.generation + 1;
            self.worker
                .as_ref()
                .ok_or("engine not attached")?
                .send(Request::Open {
                    serial: serial.to_owned(),
                    generation,
                    resumed,
                })
                .map_err(|err| err.to_string())?;
            cache.generation = generation;
            if let Some(old) = cache.selected.replace(serial.to_owned()) {
                cache.event(&old, SerialSystemEvent::Disconnected);
            }
            cache.command_limit = None;
            Ok(())
        }

        pub(super) fn close(&self, paused: bool) {
            let mut cache = self.cache.lock().expect("console cache");
            if let Some(serial) = cache.selected.take() {
                cache.generation += 1;
                cache.command_limit = None;
                let event = if paused {
                    SerialSystemEvent::PausedForTool
                } else {
                    SerialSystemEvent::Disconnected
                };
                cache.event(&serial, event);
                if let Some(worker) = &self.worker {
                    let _ = worker.send(Request::Close);
                }
            }
        }

        pub(super) fn send(&self, serial: &str, command: &str, raw: bool) -> Result<(), String> {
            let cache = self.cache.lock().expect("console cache");
            let limit = cache
                .command_limit
                .filter(|_| cache.selected.as_deref() == Some(serial))
                .ok_or_else(|| format!("HID console {serial} is not open"))?;
            let line = command_line(command, raw, limit)?;
            self.worker
                .as_ref()
                .ok_or("engine not attached")?
                .send(Request::Send {
                    serial: serial.to_owned(),
                    line: line.to_owned(),
                })
                .map_err(|err| err.to_string())
        }

        pub(super) fn clear(&self, port: Option<&str>) -> bool {
            let mut cache = self.cache.lock().expect("console cache");
            let target = match port {
                Some(id) => hid_serial(id),
                None => cache.viewed.as_deref(),
            };
            let Some(serial) = target.map(str::to_owned) else {
                return false;
            };
            if cache.histories.remove(&serial).is_some() {
                cache.revision += 1;
            }
            true
        }
    }

    struct Active {
        serial: String,
        generation: u64,
        cursor: u64,
    }

    impl Active {
        fn release(self, engine: &EngineHandle, cache: &Mutex<Cache>) {
            while let Err(err) = engine.close_hid_console(&self.serial) {
                if err.kind() != std::io::ErrorKind::WouldBlock {
                    cache.lock().expect("console cache").log(
                        &self.serial,
                        SerialLineKind::System,
                        err.to_string(),
                        None,
                    );
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        fn poll(&mut self, engine: &EngineHandle, cache: &Mutex<Cache>) -> bool {
            let snapshot = engine.hid_console_manager().snapshot(&self.serial);
            let mut state = cache.lock().expect("console cache");
            if state.generation != self.generation {
                return false;
            }
            let reason = if let Some(snapshot) = snapshot {
                let first = snapshot
                    .lines
                    .partition_point(|line| line.id <= self.cursor);
                for line in snapshot.lines.range(first..) {
                    state.push(
                        &self.serial,
                        SerialLineEntry {
                            id: 0,
                            time_ms: line.time_ms,
                            text: line.text.clone(),
                            kind: SerialLineKind::Device,
                            event: None,
                        },
                    );
                    self.cursor = line.id;
                }
                match snapshot.state {
                    HidConsoleSessionState::Active => {
                        state.command_limit = Some(
                            snapshot
                                .last_ack
                                .filter(|ack| ack.supports_cmd_input())
                                .map_or(0, |ack| usize::from(ack.max_line_len).min(127)),
                        );
                        return true;
                    }
                    HidConsoleSessionState::Preempted => "HID console preempted".into(),
                    HidConsoleSessionState::Stopped => "HID console stopped".into(),
                    HidConsoleSessionState::Disconnected(reason) => reason,
                }
            } else {
                "HID console closed".into()
            };
            state.selected = None;
            state.event(&self.serial, SerialSystemEvent::ConnectionLost { reason });
            false
        }
    }

    fn run(engine: &EngineHandle, rx: mpsc::Receiver<Request>, cache: &Mutex<Cache>) {
        let mut active: Option<Active> = None;
        for request in rx {
            if matches!(request, Request::Open { .. } | Request::Close)
                && let Some(old) = active.take()
            {
                old.release(engine, cache);
            }
            match request {
                Request::Open {
                    serial,
                    generation,
                    resumed,
                } => {
                    if cache.lock().expect("console cache").generation != generation {
                        continue;
                    }
                    let result = engine.open_hid_console(&serial, HidConsoleLogLevel::All);
                    let mut state = cache.lock().expect("console cache");
                    if let Err(err) = result {
                        if state.generation == generation {
                            state.selected = None;
                            state.event(
                                &serial,
                                SerialSystemEvent::OpenFailed {
                                    port_id: format!("{PREFIX}{serial}"),
                                    reason: err.to_string(),
                                },
                            );
                        }
                        continue;
                    }
                    if state.generation == generation {
                        let verb = if resumed { "Resumed" } else { "Connected to" };
                        state.log(
                            &serial,
                            SerialLineKind::System,
                            format!("{verb} HID console {serial}"),
                            None,
                        );
                    }
                    drop(state);
                    let mut link = Active {
                        serial,
                        generation,
                        cursor: 0,
                    };
                    if link.poll(engine, cache) {
                        active = Some(link);
                    } else {
                        link.release(engine, cache);
                    }
                }
                Request::Send { serial, line } => {
                    let result = if active.as_ref().is_some_and(|link| link.serial == serial) {
                        engine.hid_console_manager().send_line(&serial, &line)
                    } else {
                        Err(std::io::ErrorKind::NotConnected.into())
                    };
                    let (kind, text) = match result {
                        Ok(ack)
                            if ack.status.is_ok() && usize::from(ack.line_len) == line.len() =>
                        {
                            (SerialLineKind::Command, format!("> {line}"))
                        }
                        Ok(ack) => (
                            SerialLineKind::System,
                            format!(
                                "HID console: {:?}, accepted {} bytes",
                                ack.status, ack.line_len
                            ),
                        ),
                        Err(err) => (SerialLineKind::System, format!("HID console: {err}")),
                    };
                    cache
                        .lock()
                        .expect("console cache")
                        .log(&serial, kind, text, None);
                }
                Request::Close => continue,
                Request::Poll { discover } => {
                    if discover {
                        let ports = discovered_ports(enumerate_slimenrf_hid_consoles());
                        cache.lock().expect("console cache").set_ports(ports);
                    }
                    if let Some(mut link) = active.take() {
                        if link.poll(engine, cache) {
                            active = Some(link);
                        } else {
                            link.release(engine, cache);
                        }
                    }
                    cache.lock().expect("console cache").polling = false;
                }
            }
        }
        if let Some(link) = active {
            link.release(engine, cache);
        }
    }
}

impl DangoFbtEngineSession {
    pub(super) fn get_pending_wifi_devices_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .pending_wifi_devices()
                .into_iter()
                .map(|device| {
                    wire_object([
                        ("id", device.id.as_ref().into()),
                        ("name", device.id.as_ref().into()),
                        ("address", device.remote.ip().to_string().into()),
                    ])
                })
                .collect(),
        )
    }

    pub(super) fn decide_wifi_device_impl(
        &mut self,
        id: String,
        decision: String,
    ) -> Result<JsonValue, String> {
        match decision.as_str() {
            "accept" => {
                self.run_command(Command::AllowWifiDevice {
                    mac_or_host: id.into_boxed_str(),
                })?;
            }
            "ignore" => {
                if let Some(engine) = self.overview.borrow().bridge.engine() {
                    engine.dismiss_wifi_device(&id);
                }
            }
            _ => return Err(format!("unknown Wi-Fi decision: {decision}")),
        }
        Ok(self.get_pending_wifi_devices_impl())
    }

    pub(super) fn firmware_targets_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware_targets()
                .into_iter()
                .map(firmware_target_json)
                .collect(),
        )
    }

    pub(super) fn firmware_jobs_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware()
                .jobs()
                .into_iter()
                .map(firmware_job_json)
                .collect(),
        )
    }

    pub(super) fn firmware_stage_local_image_impl(
        &self,
        name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let staged = engine.firmware().stage_local_image(name, bytes)?;
        Ok(wire_object([
            ("artifactId", staged.artifact_id.as_ref().into()),
            ("label", staged.label.as_ref().into()),
        ]))
    }

    pub(super) fn firmware_enqueue_ota_impl(
        &self,
        targets: JsonValue,
        artifact_id: String,
        version: String,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let items = targets.as_array().ok_or("targets must be an array")?;
        let mut parsed = Vec::with_capacity(items.len());
        for item in items {
            let id = item
                .get("id")
                .and_then(JsonValue::as_str)
                .ok_or("missing target id")?;
            let label = item.get("label").and_then(JsonValue::as_str).unwrap_or(id);
            let host = item
                .get("host")
                .and_then(JsonValue::as_str)
                .ok_or("missing target host")?;
            let port = item
                .get("port")
                .and_then(JsonValue::as_u64)
                .and_then(|p| u16::try_from(p).ok())
                .unwrap_or(dangofbt_host::esp_ota::OTA_PORT);
            let board_id = item
                .get("boardId")
                .and_then(JsonValue::as_str)
                .map(Box::from);
            parsed.push(FirmwareOtaTarget {
                id: id.into(),
                label: label.into(),
                host: host.into(),
                port,
                board_id,
            });
        }
        let jobs = engine.enqueue_firmware_ota(parsed, &artifact_id, version)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    pub(super) fn firmware_retry_impl(&self, job_id: String) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let jobs = engine.retry_firmware_job(&job_id)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn empty_serial_json() -> JsonValue {
        wire_object([
            ("ports", JsonValue::Array(Vec::new())),
            ("offlineLoggedPorts", JsonValue::Array(Vec::new())),
            ("selection", JsonValue::Null),
            ("viewedPort", JsonValue::Null),
            ("openedPort", JsonValue::Null),
            ("reconnecting", false.into()),
            ("linesRevision", 0.0.into()),
            ("lineCount", 0u64.into()),
            ("lines", JsonValue::Array(Vec::new())),
            (
                "wifiScan",
                wire_object([
                    ("status", "idle".into()),
                    ("networks", JsonValue::Array(Vec::new())),
                ]),
            ),
            ("error", JsonValue::Null),
        ])
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn serial_match_index(&self) -> SerialDeviceMatchIndex {
        let mut index = SerialDeviceMatchIndex::default();
        if let Ok(snapshot) = self.config_snapshot() {
            for (id, cfg) in &snapshot.devices().dongles {
                let key = id.trim().to_ascii_uppercase();
                if !key.is_empty() {
                    let custom = cfg
                        .custom_name
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    index.dongles.insert(key, (id.clone(), custom));
                }
            }
        }
        let overview = self.overview.borrow();
        if let Some(engine) = overview.bridge.engine() {
            for row in &engine.overview_snapshot().dongles {
                let id = row.id.0.as_ref();
                let key = id.trim().to_ascii_uppercase();
                if key.is_empty() {
                    continue;
                }
                let fallback_model = row
                    .hardware
                    .model
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned);
                index
                    .dongles
                    .entry(key)
                    .and_modify(|(_, name)| {
                        if name.is_none() {
                            *name = fallback_model.clone();
                        }
                    })
                    .or_insert_with(|| (id.to_owned(), fallback_model));
            }
        }
        index
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn serial_snapshot(
        &self,
        mut snapshot: dangofbt_host::serial_console::SerialConsoleSnapshot,
        lines: bool,
    ) -> JsonValue {
        let matches = self.serial_match_index();
        let mut overview = self.overview.borrow_mut();
        let super::ui_state::OverviewListeners {
            bridge,
            hid_console,
            ..
        } = &mut *overview;
        if let Some(engine) = bridge.engine()
            && let Err(err) = hid_console.attach(engine)
        {
            let mut result = serial_json(snapshot, &matches);
            result["error"] = err.into();
            return result;
        }
        hid_console.merge(&mut snapshot, lines);
        serial_json(snapshot, &matches)
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn start_console(
        &mut self,
        selection: Option<&str>,
        baud: u32,
        resumed: bool,
    ) -> Result<JsonValue, String> {
        let snapshot = if let Some(serial) = selection.and_then(hid_serial) {
            {
                let mut overview = self.overview.borrow_mut();
                let super::ui_state::OverviewListeners {
                    bridge,
                    hid_console,
                    ..
                } = &mut *overview;
                hid_console.attach(bridge.engine().ok_or("engine not attached")?)?;
                hid_console.open(serial, resumed)?;
            }
            self.serial.inspect_port(selection)
        } else {
            self.overview.borrow().hid_console.close(false);
            if resumed {
                self.serial.resume_after_tool(selection, baud)?
            } else {
                self.serial.start(selection, baud)?
            }
        };
        Ok(self.serial_snapshot(snapshot, true))
    }

    pub(super) fn serial_start_impl(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.start_console(selection.as_deref(), baud, false)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (selection, baud);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_resume_after_tool_impl(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.start_console(selection.as_deref(), baud, true)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (selection, baud);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_poll_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let snapshot = self.serial.poll();
            self.serial_snapshot(snapshot, true)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_poll_status_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let snapshot = self.serial.poll_status();
            self.serial_snapshot(snapshot, false)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_inspect_impl(&mut self, port: Option<String>) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.overview.borrow().hid_console.close(false);
            let snapshot = self.serial.inspect_port(port.as_deref());
            self.serial_snapshot(snapshot, true)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = port;
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_send_command_impl(
        &mut self,
        port: String,
        command: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            if let Some(serial) = hid_serial(&port) {
                return self
                    .overview
                    .borrow()
                    .hid_console
                    .send(serial, &command, false);
            }
            self.serial.send_command(&port, &command)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, command);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_send_raw_command_impl(
        &mut self,
        port: String,
        command: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            if let Some(serial) = hid_serial(&port) {
                return self
                    .overview
                    .borrow()
                    .hid_console
                    .send(serial, &command, true);
            }
            self.serial.send_raw_command(&port, &command)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, command);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_disconnect_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.overview.borrow().hid_console.close(false);
            let snapshot = self.serial.disconnect();
            self.serial_snapshot(snapshot, true)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_close_session_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.overview.borrow().hid_console.close(false);
            let snapshot = self.serial.close_keeping_history();
            self.serial_snapshot(snapshot, false)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_pause_for_tool_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.overview.borrow().hid_console.close(true);
            let snapshot = self.serial.pause_for_tool();
            self.serial_snapshot(snapshot, false)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_export_logs_impl(&self, content: String) -> Result<String, String> {
        let dir = self.config.directory().join("logs");
        std::fs::create_dir_all(&dir).map_err(|err| format!("create logs dir: {err}"))?;
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let path = dir.join(format!("serial-logs-{secs}.txt"));
        std::fs::write(&path, content.as_bytes())
            .map_err(|err| format!("write {}: {err}", path.display()))?;
        Ok(path.display().to_string())
    }

    pub(super) fn serial_set_wifi_impl(
        &mut self,
        port: String,
        ssid: String,
        password: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.serial.set_wifi(&port, &ssid, &password)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, ssid, password);
            Err("USB serial provisioning is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_clear_impl(&mut self, port: Option<String>) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if !self.overview.borrow().hid_console.clear(port.as_deref()) {
            self.serial.clear_port(port.as_deref());
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = port;
    }

    pub(super) fn serial_stop_impl(&mut self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.overview.borrow().hid_console.close(false);
            self.serial.stop();
        }
    }

    pub(super) fn allow_wifi_discovery_impl(
        &self,
        mac_or_any: Option<String>,
        duration_secs: u32,
    ) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        engine
            .allow_wifi_device(
                mac_or_any.as_deref(),
                Duration::from_secs(u64::from(duration_secs)),
            )
            .map_err(|err| err.to_string())
    }

    pub(super) fn rename_dongle_impl(
        &mut self,
        dongle_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        if dongle_id.trim().is_empty() {
            return Err("missing dongle id".into());
        }
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameDongle {
            id: dongle_id.into_boxed_str(),
            name,
        })
    }

    pub(super) fn rename_tracker_impl(
        &mut self,
        persistent_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameTracker {
            id: persistent_id.into_boxed_str(),
            name,
        })
    }

    pub(super) fn get_local_ip_impl(&self) -> Option<String> {
        self.overview
            .borrow()
            .bridge
            .engine()
            .and_then(|engine| engine.local_ip())
            .map(|ip| ip.to_string())
    }

    pub(super) fn read_tracker_imu_impl(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
        min_interval_ms: f64,
    ) -> JsonValue {
        let Some(generation) = NonZeroU64::new(generation) else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let key = TrackerKey { slot, generation };
        let mut next_cursor = if cursor.is_finite() && cursor >= 0.0 {
            cursor as u64
        } else {
            0
        };
        let mut raw_batch = Vec::new();
        let dropped = engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut next_cursor,
            &mut raw_batch,
        );
        let samples = decimate_imu_samples(&raw_batch, min_interval_ms);
        json!({
            "cursor": next_cursor,
            "nowMs": engine.now_ms(),
            "dropped": dropped,
            "samples": samples,
        })
    }

    pub(super) fn read_tracker_radio_impl(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
    ) -> JsonValue {
        let Some(generation) = NonZeroU64::new(generation) else {
            return json!({
                "nextCursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return json!({
                "nextCursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let key = TrackerKey { slot, generation };
        let mut next_cursor = if cursor.is_finite() && cursor >= 0.0 {
            cursor as u64
        } else {
            0
        };
        let mut raw_batch = Vec::new();
        let dropped = engine.read_tracker_radio(key, &mut next_cursor, &mut raw_batch);
        let samples: Vec<JsonValue> = raw_batch
            .into_iter()
            .map(|sample| {
                let loss_fraction = sample
                    .loss_pct
                    .filter(|v| v.is_finite())
                    .map(|pct| (pct / 100.0).clamp(0.0, 1.0));
                json!({
                    "timestampMs": sample.timestamp_ms,
                    "rssiDbm": sample.rssi_dbm,
                    "lossPct": loss_fraction,
                    "totalPacketsReceived": sample.total_packets_received,
                    "totalPacketsLost": sample.total_packets_lost,
                })
            })
            .collect();
        json!({
            "nextCursor": next_cursor,
            "nowMs": engine.now_ms(),
            "dropped": dropped,
            "samples": samples,
        })
    }

    pub(super) fn get_device_metadata_impl(&self) -> JsonValue {
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return json!({ "dongles": {}, "trackers": {}, "error": error }),
        };
        let devices = snapshot.devices();
        let mut dongles = Map::new();
        let mut trackers = Map::new();
        let listeners = self.overview.borrow();
        if let Some(engine) = listeners.bridge.engine() {
            let overview = engine.overview_snapshot();
            let udp_peers = engine.udp_peer_addrs();
            for row in &overview.dongles {
                let id = row.id.0.as_ref();
                dongles.insert(
                    id.to_owned(),
                    dongle_metadata(devices.dongles.get(id), Some(&row.hardware)),
                );
            }
            for row in &overview.trackers {
                if let TrackerIdentity::Persistent(hardware_id) = &row.identity {
                    let id = hardware_id.to_string();
                    let (ip, mac) = tracker_network_addresses(Some(hardware_id), &udp_peers);
                    let mut metadata = tracker_metadata(
                        devices.trackers.get(&id),
                        row.hardware.as_deref(),
                        ip.as_deref(),
                        mac.as_deref(),
                    );
                    listeners
                        .firmware
                        .apply(&id, row.hardware.as_deref(), &mut metadata);
                    trackers.insert(id, metadata);
                }
            }
        }
        for (id, config) in &devices.dongles {
            if !dongles.contains_key(id) {
                dongles.insert(id.clone(), dongle_metadata(Some(config), None));
            }
        }
        for (id, config) in &devices.trackers {
            if !trackers.contains_key(id) {
                let mut metadata = tracker_metadata(Some(config), None, None, None);
                listeners.firmware.apply(id, None, &mut metadata);
                trackers.insert(id.clone(), metadata);
            }
        }
        for (serial, metadata) in &mut dongles {
            listeners
                .firmware
                .apply(&format!("dongle:{serial}"), None, metadata);
        }
        wire_object([
            ("dongles", JsonValue::Object(dongles)),
            ("trackers", JsonValue::Object(trackers)),
        ])
    }

    pub(super) fn set_tracker_magnetometer_impl(
        &mut self,
        persistent_id: String,
        enabled: bool,
    ) -> Result<(), String> {
        if persistent_id.trim().is_empty() {
            return Err("missing tracker id".into());
        }
        self.run_command(Command::SetTrackerMagnetometer {
            id: persistent_id.into_boxed_str(),
            enabled,
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "NSH FFI export uses flat scalar parameters"
    )]
    pub(super) fn set_tracker_bone_offset_impl(
        &mut self,
        slot: u32,
        generation: u32,
        epoch: u32,
        bone: String,
        x: f64,
        y: f64,
        z: f64,
    ) -> Result<(), String> {
        let generation = NonZeroU64::new(u64::from(generation)).ok_or("invalid tracker key")?;
        let parsed_bone = serde_json::from_value::<WireBone>(JsonValue::String(bone))
            .map_err(|err| format!("invalid bone: {err}"))?
            .0;
        self.run_command(Command::SetTrackerBoneOffset {
            tracker: TrackerKey { slot, generation },
            epoch: ProfileEpoch(u64::from(epoch)),
            bone: parsed_bone,
            offset: [x as f32, y as f32, z as f32],
        })
    }

    pub(super) fn forget_wifi_device_impl(&mut self, mac_or_host: String) -> Result<(), String> {
        if mac_or_host.trim().is_empty() {
            return Err("missing Wi-Fi device id".into());
        }
        self.run_command(Command::ForgetWifiDevice {
            mac_or_host: mac_or_host.into_boxed_str(),
        })
    }
}
