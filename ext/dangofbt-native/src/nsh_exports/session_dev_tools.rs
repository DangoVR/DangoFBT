use super::DangoFbtEngineSession;
use nsh_core::{JsonValue, element::Instance};

#[cfg(any(target_os = "android", target_os = "ios"))]
macro_rules! unsupported {
    ($name:ident($($arg:ident: $ty:ty),* $(,)?) -> $result:ty) => {
        pub(super) async fn $name(this: Instance<Self>, $($arg: $ty),*) -> Result<$result, String> {
            let _ = (this, $($arg,)*);
            Err("Developer raw tools are only supported on desktop".into())
        }
    };
}

#[cfg(any(target_os = "android", target_os = "ios"))]
impl DangoFbtEngineSession {
    unsupported!(dev_tools_query_hid_log_impl(filter: JsonValue) -> JsonValue);
    unsupported!(dev_tools_export_hid_log_recent_impl(path: String) -> JsonValue);
    unsupported!(dev_tools_start_hid_log_recording_impl(path: String) -> ());
    unsupported!(dev_tools_stop_hid_log_recording_impl() -> JsonValue);
    unsupported!(dev_tools_list_raw_capture_sources_impl() -> JsonValue);
    unsupported!(
        dev_tools_start_raw_capture_impl(
            source: JsonValue,
            target: JsonValue,
            path: String,
        ) -> JsonValue
    );
    unsupported!(dev_tools_poll_raw_capture_impl() -> JsonValue);
    unsupported!(dev_tools_stop_raw_capture_impl() -> JsonValue);
    unsupported!(dev_tools_load_vqf_recording_impl(path: String) -> JsonValue);
    unsupported!(dev_tools_poll_vqf_replay_impl() -> JsonValue);
    unsupported!(dev_tools_select_vqf_track_impl(index: u32) -> JsonValue);
    unsupported!(dev_tools_update_vqf_settings_impl(settings: JsonValue) -> JsonValue);
    unsupported!(dev_tools_vqf_chart_points_impl(max_points: u32) -> JsonValue);
    unsupported!(dev_tools_vqf_drift_impl(a: Option<u32>, b: Option<u32>) -> JsonValue);
    unsupported!(dev_tools_import_vqf_preset_impl(path: String) -> JsonValue);
    unsupported!(dev_tools_export_vqf_preset_impl(path: String) -> ());
    unsupported!(dev_tools_export_vqf_zip_impl(path: String) -> ());
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::{device_input, device_json, with_device_engine};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::VqfReplaySession;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use desktop::{HidLogFilter, RawCaptureSource, RawTarget, lock, sources, with_replay};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::Path;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) mod desktop {
    use super::{DangoFbtEngineSession, Instance, with_device_engine};
    use dangofbt_host::{
        EngineHandle, HidApiRawTransport, HidLogCategory, HidLogDirection, HidLogQuery,
        RawCaptureSession, RawCaptureTarget, RawCdcPort, RawCdcTransport, RawHidTransport,
        ReceiverControlSnapshot, TrackerSlot, VqfReplaySession, enumerate_slimenrf_raw_hid,
        serial_console::{SerialDeviceKind, enumerate_serial_ports},
    };
    use serde::{Deserialize, Serialize};
    use std::{
        io,
        path::Path,
        sync::{Mutex, MutexGuard},
        time::Duration,
    };

    #[derive(Deserialize, Serialize)]
    #[serde(remote = "HidLogCategory", rename_all = "camelCase")]
    enum Category {
        Pose,
        Info,
        Status,
        Registration,
        Command,
        CommandAck,
        TrackerEvent,
        FirmwareInfo,
        Ota,
        Console,
        Other,
    }

    #[derive(Deserialize, Serialize)]
    struct FilterCategory(#[serde(with = "Category")] HidLogCategory);

    #[derive(Deserialize, Serialize)]
    #[serde(remote = "HidLogDirection", rename_all = "camelCase")]
    enum Direction {
        In,
        Out,
    }

    #[derive(Deserialize, Serialize)]
    struct FilterDirection(#[serde(with = "Direction")] HidLogDirection);

    #[derive(Deserialize, Serialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    pub(in super::super) struct HidLogFilter {
        receiver_serial: Option<String>,
        tracker_slot: Option<u8>,
        category: Option<FilterCategory>,
        direction: Option<FilterDirection>,
        after_seq: u64,
        limit: usize,
    }

    impl HidLogFilter {
        pub(in super::super) fn query(&self) -> HidLogQuery<'_> {
            HidLogQuery {
                receiver_serial: self.receiver_serial.as_deref(),
                tracker_slot: self.tracker_slot,
                category: self.category.as_ref().map(|value| value.0),
                direction: self.direction.as_ref().map(|value| value.0),
                after_seq: self.after_seq,
                limit: self.limit,
            }
        }
    }

    #[derive(Deserialize, Serialize)]
    #[serde(
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )]
    pub(in super::super) enum RawTarget {
        Single(u8),
        AllPaired { rate_hz: u16 },
    }

    impl TryFrom<RawTarget> for RawCaptureTarget {
        type Error = String;
        fn try_from(value: RawTarget) -> Result<Self, String> {
            Ok(match value {
                RawTarget::Single(slot) => {
                    Self::Single(TrackerSlot::new(slot).ok_or("Invalid tracker slot")?)
                }
                RawTarget::AllPaired { rate_hz } => Self::AllPaired { rate_hz },
            })
        }
    }

    #[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(rename_all = "camelCase")]
    enum Transport {
        Hid,
        Cdc,
    }

    #[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(deny_unknown_fields)]
    pub(in super::super) struct RawCaptureSource {
        transport: Transport,
        serial: String,
    }

    pub(in super::super) fn raw_route_serial<'a>(
        receivers: &'a [ReceiverControlSnapshot],
        serial: &str,
    ) -> Option<&'a str> {
        let serial = serial.trim();
        if serial.is_empty() || serial.contains('&') {
            return None;
        }
        // USB enumeration normalizes case; receiver commands require the exact route key.
        receivers
            .iter()
            .find(|route| {
                route.serial.trim().eq_ignore_ascii_case(serial)
                    && route.protocol_version == Some(2)
                    && !route.input_only
                    && route.binary_cmd_supported == Some(true)
                    && route.is_slimenrf_receiver()
            })
            .map(|route| route.serial.as_ref())
    }

    pub(super) fn sources(engine: &EngineHandle) -> Result<Vec<RawCaptureSource>, String> {
        let receivers = engine.hid_control_routes().snapshots();
        let mut sources = Vec::new();
        let mut add = |transport, serial: &str| {
            if let Some(serial) = raw_route_serial(&receivers, serial) {
                sources.push(RawCaptureSource {
                    transport,
                    serial: serial.to_owned(),
                });
            }
        };
        for info in enumerate_slimenrf_raw_hid().map_err(|e| e.to_string())? {
            if let Some(serial) = info.serial {
                add(Transport::Hid, &serial);
            }
        }
        // The host filters only raw data interfaces out of the serial console list.
        // RawCdcPort::open rechecks the USB descriptor and uniqueness under the lease.
        let ports = serialport::available_ports().map_err(|e| e.to_string())?;
        let consoles = enumerate_serial_ports();
        for port in ports {
            if let serialport::SerialPortType::UsbPort(usb) = port.port_type
                && SerialDeviceKind::matches_receiver(usb.vid, usb.pid, usb.product.as_deref())
                && !port.port_name.starts_with("/dev/tty.")
                && !consoles.iter().any(|p| p.id == port.port_name)
                && let Some(serial) = usb.serial_number
            {
                add(Transport::Cdc, &serial);
            }
        }
        sources.sort_unstable();
        sources.dedup();
        Ok(sources)
    }

    // The host flattens reader and recorder I/O errors to strings before stop returns.
    struct CaptureReader<T>(T);

    const READ_FAILURE: &str = "Receiver read failed: ";

    pub(in super::super) fn read_error(error: io::Error) -> io::Error {
        io::Error::new(error.kind(), format!("{READ_FAILURE}{error}"))
    }

    impl RawHidTransport for CaptureReader<HidApiRawTransport> {
        fn serial_number(&self) -> Option<&str> {
            self.0.serial_number()
        }

        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            self.0.read_report(buf, timeout).map_err(read_error)
        }
    }

    impl RawCdcTransport for CaptureReader<RawCdcPort> {
        fn serial_number(&self) -> Option<&str> {
            self.0.serial_number()
        }

        fn read_chunk(&mut self, buf: &mut [u8], timeout: Duration) -> io::Result<usize> {
            self.0.read_chunk(buf, timeout).map_err(read_error)
        }
    }

    impl RawCaptureSource {
        pub(super) fn start(
            self,
            engine: &EngineHandle,
            target: RawCaptureTarget,
            path: &Path,
        ) -> Result<RawCaptureSession, String> {
            let coordinator = engine.device_management().coordinator();
            let routes = engine.hid_control_routes();
            let receivers = routes.snapshots();
            let serial = raw_route_serial(&receivers, &self.serial).ok_or(
                "Raw capture requires a connected SlimeNRF receiver with binary command support",
            )?;
            match self.transport {
                Transport::Hid => {
                    RawCaptureSession::start_hid(coordinator, routes, serial, target, path, || {
                        let info = enumerate_slimenrf_raw_hid()?
                            .into_iter()
                            .find(|info| {
                                info.serial
                                    .as_deref()
                                    .is_some_and(|s| s.trim().eq_ignore_ascii_case(serial.trim()))
                            })
                            .ok_or_else(|| {
                                io::Error::new(
                                    io::ErrorKind::NotFound,
                                    "Receiver raw HID interface not found",
                                )
                            })?;
                        HidApiRawTransport::open(&info).map(CaptureReader)
                    })
                }
                Transport::Cdc => {
                    RawCaptureSession::start_cdc(coordinator, routes, serial, target, path, || {
                        RawCdcPort::open(serial).map(CaptureReader)
                    })
                }
            }
        }
    }

    pub(in super::super) fn capture_stop_error(error: String) -> String {
        // Sink::run returns reader and stop-command errors only after Recorder::finish succeeds.
        if error.starts_with(READ_FAILURE)
            || ["CollectStop", "CollectBatchStop"].iter().any(|&command| {
                error.strip_prefix(command).is_some_and(|detail| {
                    detail.starts_with(" rejected: ") || detail.starts_with(": ")
                })
            })
        {
            format!("Recording saved. {error}")
        } else {
            error
        }
    }

    pub(in super::super) fn open_recording(
        current: Option<dangofbt_host::VqfReplaySnapshot<'_>>,
        path: &Path,
    ) -> Result<VqfReplaySession, String> {
        if current.is_some_and(|session| session.exporting) {
            return Err("VQF export is in progress".into());
        }
        VqfReplaySession::open(path)
    }

    pub(super) fn lock<T>(service: &Mutex<T>) -> Result<MutexGuard<'_, T>, String> {
        service.lock().map_err(|e| e.to_string())
    }

    pub(super) async fn with_replay<T: Send + 'static>(
        this: Instance<DangoFbtEngineSession>,
        run: impl FnOnce(&mut VqfReplaySession) -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        with_device_engine(this, move |engine| {
            let mut replay = lock(engine.vqf_replay())?;
            run(replay.as_mut().ok_or("No VQF recording loaded")?)
        })
        .await
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl DangoFbtEngineSession {
    pub(super) async fn dev_tools_query_hid_log_impl(
        this: Instance<Self>,
        filter: JsonValue,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, move |engine| {
            let filter: HidLogFilter = device_input(filter)?;
            let page = lock(engine.hid_log_service())?.snapshot(filter.query());
            device_json(page)
        })
        .await
    }

    pub(super) async fn dev_tools_export_hid_log_recent_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, move |engine| {
            device_json(
                lock(engine.hid_log_service())?
                    .export_recent(Path::new(&path))
                    .map_err(|e| e.to_string())?,
            )
        })
        .await
    }

    pub(super) async fn dev_tools_start_hid_log_recording_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<(), String> {
        with_device_engine(this, move |engine| {
            lock(engine.hid_log_service())?
                .start_recording(Path::new(&path))
                .map_err(|e| e.to_string())
        })
        .await
    }

    pub(super) async fn dev_tools_stop_hid_log_recording_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| {
            device_json(
                lock(engine.hid_log_service())?
                    .stop_recording()
                    .map_err(|e| e.to_string())?,
            )
        })
        .await
    }

    pub(super) async fn dev_tools_list_raw_capture_sources_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| device_json(sources(engine)?)).await
    }

    pub(super) async fn dev_tools_start_raw_capture_impl(
        this: Instance<Self>,
        source: JsonValue,
        target: JsonValue,
        path: String,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, move |engine| {
            let source: RawCaptureSource = device_input(source)?;
            let target: RawTarget = device_input(target)?;
            let mut capture = lock(engine.raw_capture())?;
            if capture.is_some() {
                return Err("Raw capture already in progress".into());
            }
            let session = source.start(engine, target.try_into()?, Path::new(&path))?;
            let preview = capture.insert(session).preview();
            drop(capture);
            device_json(preview)
        })
        .await
    }

    pub(super) async fn dev_tools_poll_raw_capture_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| {
            let preview = lock(engine.raw_capture())?
                .as_ref()
                .ok_or("No active raw capture")?
                .preview();
            device_json(preview)
        })
        .await
    }

    pub(super) async fn dev_tools_stop_raw_capture_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, |engine| {
            let mut capture = lock(engine.raw_capture())?;
            let session = capture.take().ok_or("No active raw capture")?;
            device_json(session.stop().map_err(desktop::capture_stop_error)?)
        })
        .await
    }

    pub(super) async fn dev_tools_load_vqf_recording_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        with_device_engine(this, move |engine| {
            let mut replay = lock(engine.vqf_replay())?;
            let session = desktop::open_recording(
                replay.as_mut().map(VqfReplaySession::snapshot),
                Path::new(&path),
            )?;
            device_json(replay.insert(session).snapshot())
        })
        .await
    }

    pub(super) async fn dev_tools_poll_vqf_replay_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        with_replay(this, |session| device_json(session.snapshot())).await
    }

    pub(super) async fn dev_tools_select_vqf_track_impl(
        this: Instance<Self>,
        index: u32,
    ) -> Result<JsonValue, String> {
        with_replay(this, move |session| {
            session.select_track(index as usize)?;
            device_json(session.snapshot())
        })
        .await
    }

    pub(super) async fn dev_tools_update_vqf_settings_impl(
        this: Instance<Self>,
        settings: JsonValue,
    ) -> Result<JsonValue, String> {
        with_replay(this, move |session| {
            session.set_settings(device_input(settings)?)?;
            device_json(session.snapshot())
        })
        .await
    }

    pub(super) async fn dev_tools_vqf_chart_points_impl(
        this: Instance<Self>,
        max_points: u32,
    ) -> Result<JsonValue, String> {
        with_replay(this, move |session| {
            device_json(session.chart(max_points as usize)?)
        })
        .await
    }

    pub(super) async fn dev_tools_vqf_drift_impl(
        this: Instance<Self>,
        a: Option<u32>,
        b: Option<u32>,
    ) -> Result<JsonValue, String> {
        with_replay(this, move |session| {
            let drift = match (a, b) {
                (None, None) => session.auto_ab()?,
                (Some(a), Some(b)) => session.interval(a as usize, b as usize)?,
                _ => return Err("Specify both VQF drift endpoints or neither".into()),
            };
            device_json(drift)
        })
        .await
    }

    pub(super) async fn dev_tools_import_vqf_preset_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        with_replay(this, move |session| {
            session.import_yaml(Path::new(&path))?;
            device_json(session.snapshot())
        })
        .await
    }

    pub(super) async fn dev_tools_export_vqf_preset_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<(), String> {
        with_replay(this, move |session| session.export_yaml(Path::new(&path))).await
    }

    pub(super) async fn dev_tools_export_vqf_zip_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<(), String> {
        with_replay(this, move |session| {
            session.export_csv_zip(Path::new(&path))
        })
        .await
    }
}
