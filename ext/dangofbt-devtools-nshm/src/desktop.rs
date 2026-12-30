use std::{
    io,
    path::Path,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use dangofbt_host::{
    EngineHandle, HidApiRawTransport, HidLogCategory, HidLogDirection, HidLogQuery,
    RawCaptureSession, RawCaptureTarget, RawCdcPort, RawCdcTransport, RawHidTransport,
    ReceiverControlSnapshot, TrackerSlot, VqfReplaySession, VqfReplaySnapshot,
    enumerate_slimenrf_raw_hid,
    serial_console::{SerialDeviceKind, enumerate_serial_ports},
};
use dangofbt_native_core::runtime_singleton::running_engine_handle;
use nsh_core::JsonValue;
use nsh_core::element::{Instance, blocking};
use serde::{Deserialize, Serialize};

use crate::DevToolsSession;

pub(crate) fn input<T: serde::de::DeserializeOwned>(value: JsonValue) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

pub(crate) fn output(value: impl serde::Serialize) -> Result<JsonValue, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

pub(crate) async fn with_engine<T: Send + 'static>(
    this: Instance<DevToolsSession>,
    run: impl FnOnce(&EngineHandle) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let _ = this;
    let engine = running_engine_handle().ok_or("engine not attached")?;
    blocking(move || run(&engine))
        .await
        .map_err(|error| error.to_string())?
}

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
pub(crate) struct HidLogFilter {
    receiver_serial: Option<String>,
    tracker_slot: Option<u8>,
    category: Option<FilterCategory>,
    direction: Option<FilterDirection>,
    after_seq: u64,
    limit: usize,
}

impl HidLogFilter {
    pub(crate) fn query(&self) -> HidLogQuery<'_> {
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
pub(crate) enum RawTarget {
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
pub(crate) struct RawCaptureSource {
    transport: Transport,
    serial: String,
}

pub(crate) fn raw_route_serial<'a>(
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

pub(crate) fn sources(engine: &EngineHandle) -> Result<Vec<RawCaptureSource>, String> {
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

pub(crate) fn read_error(error: io::Error) -> io::Error {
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
    pub(crate) fn start(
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

pub(crate) fn capture_stop_error(error: String) -> String {
    // Sink::run returns reader and stop-command errors only after Recorder::finish succeeds.
    if error.starts_with(READ_FAILURE)
        || ["CollectStop", "CollectBatchStop"].iter().any(|&command| {
            error
                .strip_prefix(command)
                .is_some_and(|detail| detail.starts_with(" rejected: ") || detail.starts_with(": "))
        })
    {
        format!("Recording saved. {error}")
    } else {
        error
    }
}

pub(crate) fn open_recording(
    current: Option<VqfReplaySnapshot<'_>>,
    path: &Path,
) -> Result<VqfReplaySession, String> {
    if current.is_some_and(|session| session.exporting) {
        return Err("VQF export is in progress".into());
    }
    VqfReplaySession::open(path)
}

pub(crate) fn lock<T>(service: &Mutex<T>) -> Result<MutexGuard<'_, T>, String> {
    service.lock().map_err(|e| e.to_string())
}

pub(crate) async fn with_replay<T: Send + 'static>(
    this: Instance<DevToolsSession>,
    run: impl FnOnce(&mut VqfReplaySession) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    with_engine(this, move |engine| {
        let mut replay = lock(engine.vqf_replay())?;
        run(replay.as_mut().ok_or("No VQF recording loaded")?)
    })
    .await
}
