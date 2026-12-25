//! Native SlimeNRF receiver discovery and per-dongle HID connections.

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dangofbt_domain::TransportOrigin;
#[cfg(feature = "legacy-ext")]
use dangofbt_host_core::HidFirmwareBridge;
use dangofbt_host_core::{
    Control, HidTapBridge, HostResult, IngressContext, IngressPort, IngressTransport,
};
use dangofbt_protocol::hid::HID_REPORT_SIZE;
use hidapi::{DeviceInfo, HidApi, HidDevice};

#[cfg(feature = "legacy-ext")]
use crate::hid_receiver::FirmwareRoutes;
use crate::hid_receiver::{
    HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop, HidTap,
};

const SLIMENRF_VID: u16 = 0x1209;
const SLIMENRF_RECEIVER_PID: u16 = 0x7690;
const SLIMENRF_DIRECT_TRACKER_PID: u16 = 0x7692;
const GESTURES_D2XX_VID: u16 = 0x4E76;
const GESTURES_D2XX_PID_BASE: u16 = 0xD200;
const GESTURES_D2XX_PID_MASK: u16 = 0xFF00;
const HIDAPI_REPORT_SIZE: usize = HID_REPORT_SIZE + 1;
const SCAN_INTERVAL: Duration = Duration::from_secs(1);

struct ReceiverEntry {
    is_direct_tracker: bool,
    stop: Arc<AtomicBool>,
    worker: ReceiverWorker,
}

/// Metadata for one SlimeNRF receiver HID path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidReceiverInfo {
    /// USB serial number, if available.
    pub serial: Option<String>,
    /// USB product string, if available.
    pub product: Option<String>,
    /// USB vendor ID.
    pub vid: u16,
    /// USB product ID.
    pub pid: u16,
    /// Opaque OS device path returned by HIDAPI.
    pub path: CString,
}

/// Pluggable [`IngressTransport`] that discovers and runs SlimeNRF HID receivers.
#[derive(Debug, Default, Clone)]
pub struct SlimeNrfHidTransport {
    tap: Option<HidTap>,
    routing: Option<Arc<dyn crate::HidRouting>>,
    #[cfg(feature = "legacy-ext")]
    firmware_routes: Option<Arc<FirmwareRoutes>>,
}

impl SlimeNrfHidTransport {
    /// Creates a SlimeNRF HID transport without legacy firmware query routing.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            tap: None,
            #[cfg(feature = "legacy-ext")]
            firmware_routes: None,
            routing: None,
        }
    }

    /// Attaches a shared raw HID forwarding registry for the opened receivers.
    #[must_use]
    pub fn with_hid_tap(mut self, tap: HidTap) -> Self {
        self.tap = Some(tap);
        self
    }

    /// Install runtime routing without linking a network transport into HIDAPI.
    #[must_use]
    pub fn with_routing(mut self, routing: Arc<dyn crate::HidRouting>) -> Self {
        self.routing = Some(routing);
        self
    }

    /// Attaches a shared [`FirmwareRoutes`] table for legacy receiver firmware queries.
    #[cfg(feature = "legacy-ext")]
    #[must_use]
    pub fn with_firmware_routes(mut self, routes: Arc<FirmwareRoutes>) -> Self {
        self.firmware_routes = Some(routes);
        self
    }
}

impl IngressTransport for SlimeNrfHidTransport {
    fn name(&self) -> &'static str {
        "dangofbt-hid-watcher"
    }

    fn spawn(
        self: Box<Self>,
        ctx: IngressContext,
    ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
        #[cfg(feature = "legacy")]
        let origin = TransportOrigin::HidLegacy;
        #[cfg(not(feature = "legacy"))]
        let origin = TransportOrigin::HidV3;

        let ingress = ctx.mint_ingress(origin);
        let control = Arc::clone(ctx.control());
        let tap = self.tap.unwrap_or_default();
        let _ = ctx
            .core()
            .set_hid_tap_hook(Arc::new(tap.clone()) as Arc<dyn HidTapBridge>);
        let routing = self.routing;
        #[cfg(feature = "legacy-ext")]
        let firmware_routes = self.firmware_routes;
        #[cfg(feature = "legacy-ext")]
        if let Some(routes) = &firmware_routes {
            let _ = ctx
                .core()
                .set_hid_firmware_hook(Arc::clone(routes) as Arc<dyn HidFirmwareBridge>);
        }
        let worker = thread::Builder::new()
            .name("dangofbt-hid-watcher".into())
            .spawn(move || {
                run_hid_watcher(
                    routing,
                    ingress,
                    control,
                    tap,
                    #[cfg(feature = "legacy-ext")]
                    firmware_routes,
                );
                Ok(())
            })?;
        Ok(Some(worker))
    }
}

/// Lists connected SlimeNRF receivers without opening their HID streams.
/// Returns an empty list if HIDAPI initialization fails.
#[must_use]
pub fn enumerate_slimenrf_receivers() -> Vec<HidReceiverInfo> {
    let Ok(api) = HidApi::new() else {
        return Vec::new();
    };
    let mut receivers: Vec<HidReceiverInfo> = Vec::new();
    for info in receiver_devices(&api, false) {
        if receivers
            .iter()
            .any(|entry| entry.path.as_c_str() == info.path())
        {
            continue;
        }
        receivers.push(HidReceiverInfo {
            serial: info.serial_number().map(str::to_owned),
            product: info.product_string().map(str::to_owned),
            vid: info.vendor_id(),
            pid: info.product_id(),
            path: info.path().to_owned(),
        });
    }
    receivers
}

/// Returns whether a USB HID VID/PID pair is a supported SlimeVR receiver or direct tracker.
#[must_use]
pub const fn is_supported_hid_device(vid: u16, pid: u16, trackers_over_hid: bool) -> bool {
    let is_receiver = (vid == SLIMENRF_VID && pid == SLIMENRF_RECEIVER_PID)
        || (vid == GESTURES_D2XX_VID && (pid & GESTURES_D2XX_PID_MASK) == GESTURES_D2XX_PID_BASE);
    let is_direct_tracker =
        trackers_over_hid && vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID;
    is_receiver || is_direct_tracker
}

fn is_direct_tracker_pid(vid: u16, pid: u16) -> bool {
    vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID
}

fn receiver_devices(api: &HidApi, trackers_over_hid: bool) -> impl Iterator<Item = &DeviceInfo> {
    api.device_list().filter(move |info| {
        is_supported_hid_device(info.vendor_id(), info.product_id(), trackers_over_hid)
    })
}

struct HidApiTransport {
    device: HidDevice,
    usb_ids: (u16, u16),
    serial: Option<String>,
    product: Option<Box<str>>,
    manufacturer: Option<Box<str>>,
    input: [u8; HIDAPI_REPORT_SIZE],
}

impl HidDeviceTransport for HidApiTransport {
    fn read_report(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
    ) -> io::Result<usize> {
        let timeout = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
        let len = self
            .device
            .read_timeout(&mut self.input, timeout)
            .map_err(io::Error::other)?;
        copy_input_report(&self.input[..len], buf)
    }

    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        let report = padded_output_report(buf)?;
        let written = self.device.write(&report).map_err(io::Error::other)?;
        if written != report.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "incomplete HID output report",
            ));
        }
        // The connection's write count refers to the command before HIDAPI padding.
        Ok(buf.len())
    }

    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some(self.usb_ids)
    }

    fn serial_number(&self) -> Option<&str> {
        self.serial.as_deref()
    }

    fn product_string(&self) -> Option<&str> {
        self.product.as_deref()
    }

    fn manufacturer_string(&self) -> Option<&str> {
        self.manufacturer.as_deref()
    }
}

fn copy_input_report(raw: &[u8], buf: &mut [u8; HID_REPORT_SIZE]) -> io::Result<usize> {
    match raw {
        [] => Ok(0),
        payload if payload.len() <= HID_REPORT_SIZE => {
            buf[..payload.len()].copy_from_slice(payload);
            Ok(payload.len())
        }
        [0, payload @ ..] if raw.len() == HIDAPI_REPORT_SIZE => {
            buf.copy_from_slice(payload);
            Ok(HID_REPORT_SIZE)
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected HID input report framing",
        )),
    }
}

fn padded_output_report(buf: &[u8]) -> io::Result<[u8; HIDAPI_REPORT_SIZE]> {
    // Commands are pure 64-byte USB payloads. Prepend synthetic report ID 0 for
    // HIDAPI's unnumbered output report (Windows WriteFile and Linux/macOS hidapi
    // strip report[0] and transmit report[1..65]).
    if buf.len() > HID_REPORT_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "HID output report is too long",
        ));
    }
    let mut report = [0; HIDAPI_REPORT_SIZE];
    report[1..1 + buf.len()].copy_from_slice(buf);
    Ok(report)
}

type ReceiverWorker = JoinHandle<Result<HidReceiverExit, HidReceiverError>>;

pub(crate) fn run_hid_watcher(
    routing: Option<Arc<dyn crate::HidRouting>>,
    ingress: IngressPort,
    control: Arc<Control>,
    tap: HidTap,
    #[cfg(feature = "legacy-ext")] firmware_routes: Option<Arc<FirmwareRoutes>>,
) {
    let mut api = None;
    let mut active: HashMap<CString, ReceiverEntry> = HashMap::new();
    let mut known_devices: HashMap<CString, String> = HashMap::new();
    let mut scan_error_logged = false;

    while !control.is_stopping() {
        let trackers_over_hid = control.trackers_over_hid();
        if !trackers_over_hid {
            for entry in active.values() {
                if entry.is_direct_tracker {
                    entry.stop.store(true, Ordering::Relaxed);
                }
            }
        }
        for (path, entry) in active.extract_if(|_, entry| entry.worker.is_finished()) {
            let label = known_devices.get(&path).map(String::as_str);
            if join_receiver(&path, label, entry.worker, &control) {
                known_devices.remove(&path);
            }
        }

        let scan = if let Some(api) = &mut api {
            HidApi::refresh_devices(api)
        } else {
            HidApi::new().map(|created| api = Some(created))
        };
        if let Err(error) = scan {
            if !scan_error_logged {
                control
                    .logs()
                    .warn("hid", format!("SlimeNRF HID scan failed: {error}"));
                scan_error_logged = true;
            }
        } else if let Some(api) = &api {
            scan_error_logged = false;
            let mut present_paths: Vec<CString> = Vec::new();
            for info in receiver_devices(api, trackers_over_hid) {
                if control.is_stopping() {
                    break;
                }
                let path = info.path();
                present_paths.push(path.to_owned());
                if active.contains_key(path) {
                    continue;
                }
                let stop = Arc::new(AtomicBool::new(false));
                let is_direct_tracker = is_direct_tracker_pid(info.vendor_id(), info.product_id());
                let label = format_hid_label(info, is_direct_tracker);
                match spawn_receiver(
                    routing.clone(),
                    api,
                    info,
                    &ingress,
                    &control,
                    &tap,
                    &stop,
                    #[cfg(feature = "legacy-ext")]
                    firmware_routes.as_ref(),
                ) {
                    Ok(worker) => {
                        if !known_devices.contains_key(path) {
                            control.logs().info("hid", format!("Connected {label}"));
                            known_devices.insert(path.to_owned(), label);
                        }
                        active.insert(
                            path.to_owned(),
                            ReceiverEntry {
                                is_direct_tracker,
                                stop,
                                worker,
                            },
                        );
                    }
                    Err(error) => {
                        control.logs().warn(
                            "hid",
                            format!("Could not start {label} at {path:?}: {error}"),
                        );
                    }
                }
            }
            known_devices.retain(|path, label| {
                let still_present =
                    active.contains_key(path.as_c_str()) || present_paths.contains(path);
                if !still_present {
                    control.logs().info("hid", format!("Disconnected {label}"));
                }
                still_present
            });
        }
        if control.wait_stopping(SCAN_INTERVAL) {
            break;
        }
    }

    for (path, entry) in active {
        entry.stop.store(true, Ordering::Relaxed);
        let label = known_devices.get(&path).map(String::as_str);
        join_receiver(&path, label, entry.worker, &control);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "receiver setup bundles device, ingress, routing, tap, and stop state"
)]
fn spawn_receiver(
    routing: Option<Arc<dyn crate::HidRouting>>,
    api: &HidApi,
    info: &DeviceInfo,
    ingress: &IngressPort,
    control: &Arc<Control>,
    tap: &HidTap,
    stop: &Arc<AtomicBool>,
    #[cfg(feature = "legacy-ext")] firmware_routes: Option<&Arc<FirmwareRoutes>>,
) -> io::Result<ReceiverWorker> {
    let device = api.open_path(info.path()).map_err(io::Error::other)?;
    let serial = info.serial_number();
    let name = format!("dangofbt-hid-{}", serial.unwrap_or("unknown"));
    let transport = HidApiTransport {
        device,
        usb_ids: (info.vendor_id(), info.product_id()),
        serial: serial.map(str::to_owned),
        product: info.product_string().map(Box::from),
        manufacturer: info.manufacturer_string().map(Box::from),
        input: [0; HIDAPI_REPORT_SIZE],
    };
    let mut receiver = HidReceiverLoop::from_ingress(ingress.clone()).with_hid_tap(tap.clone());
    #[cfg(feature = "legacy-ext")]
    if let Some(routes) = firmware_routes {
        receiver = receiver.with_firmware_routes(Arc::clone(routes));
    }
    if is_direct_tracker_pid(info.vendor_id(), info.product_id()) {
        receiver = receiver.with_empty_read_limit(None);
    }
    let control = Arc::clone(control);
    let stop = Arc::clone(stop);
    thread::Builder::new().name(name).spawn(move || {
        if control.is_stopping() || stop.load(Ordering::Relaxed) {
            return Ok(HidReceiverExit::Stopped);
        }
        receiver.run_routed(
            transport,
            || control.is_stopping() || stop.load(Ordering::Relaxed),
            routing.as_deref(),
        )
    })
}

fn format_hid_label(info: &DeviceInfo, is_direct_tracker: bool) -> String {
    let kind = if is_direct_tracker {
        "SlimeNRF HID tracker"
    } else {
        "SlimeNRF HID receiver"
    };
    let product = info
        .product_string()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let serial = info
        .serial_number()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match (product, serial) {
        (Some(p), Some(s)) => format!(
            "{kind} ({p}, S/N {s}, {:04X}:{:04X})",
            info.vendor_id(),
            info.product_id()
        ),
        (Some(p), None) => format!(
            "{kind} ({p}, {:04X}:{:04X})",
            info.vendor_id(),
            info.product_id()
        ),
        (None, Some(s)) => format!(
            "{kind} (S/N {s}, {:04X}:{:04X})",
            info.vendor_id(),
            info.product_id()
        ),
        (None, None) => format!(
            "{kind} ({:04X}:{:04X})",
            info.vendor_id(),
            info.product_id()
        ),
    }
}

fn join_receiver(
    path: &CStr,
    label: Option<&str>,
    worker: ReceiverWorker,
    control: &Control,
) -> bool {
    let name = label.unwrap_or("SlimeNRF HID device");
    match worker.join() {
        Ok(Ok(HidReceiverExit::Reopen)) => false,
        Ok(Ok(HidReceiverExit::Stopped)) => true,
        Ok(Err(error)) if !control.is_stopping() => {
            control
                .logs()
                .warn("hid", format!("{name} error at {path:?}: {error}"));
            true
        }
        Err(_) => {
            control
                .logs()
                .error("hid", format!("{name} worker panicked at {path:?}"));
            true
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_protocol::hid::{Command, SLIME_HID_SERVER_HELLO};

    #[test]
    fn normalizes_prefixed_and_unprefixed_input() {
        let payload = std::array::from_fn::<_, HID_REPORT_SIZE, _>(|index| index as u8);
        let mut raw = [0; HIDAPI_REPORT_SIZE];
        raw[1..].copy_from_slice(&payload);
        let mut out = [0; HID_REPORT_SIZE];
        assert_eq!(copy_input_report(&raw, &mut out).unwrap(), payload.len());
        assert_eq!(out, payload);
        assert_eq!(
            copy_input_report(&payload, &mut out).unwrap(),
            payload.len()
        );
        assert_eq!(out, payload);

        raw[0] = 1;
        assert_eq!(
            copy_input_report(&raw, &mut out).unwrap_err().kind(),
            io::ErrorKind::InvalidData,
        );
    }

    #[test]
    fn accepts_short_reports_and_rejects_oversized_or_bad_report_ids() {
        let mut buf = [0; HID_REPORT_SIZE];
        assert_eq!(copy_input_report(&[], &mut buf).unwrap(), 0);
        assert_eq!(copy_input_report(&[0, 205, 1], &mut buf).unwrap(), 3);
        assert_eq!(&buf[..3], &[0, 205, 1]);

        let oversized = [0; HIDAPI_REPORT_SIZE + 1];
        assert_eq!(
            copy_input_report(&oversized, &mut buf).unwrap_err().kind(),
            io::ErrorKind::InvalidData,
        );
    }

    #[test]
    fn prepends_report_id_zero_before_usb_payload() {
        let legacy_hello = padded_output_report(&Command::ServerHello.encode()).unwrap();
        assert_eq!(legacy_hello.len(), 65);
        assert_eq!(legacy_hello[0], 0);
        assert_eq!(&legacy_hello[1..6], &SLIME_HID_SERVER_HELLO);
        assert!(legacy_hello[6..].iter().all(|byte| *byte == 0));

        let ts: u64 = 1_770_000_000_000;
        let v3_hello = padded_output_report(
            &Command::HelloDongle {
                seq: 3,
                send_all: true,
                server_time_ms: ts,
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(v3_hello[0], 0);
        assert_eq!(&v3_hello[1..6], &[3, 204, 3, 1, 1]);
        assert_eq!(&v3_hello[6..14], &ts.to_le_bytes());
        assert!(v3_hello[14..].iter().all(|byte| *byte == 0));

        let fw_query =
            padded_output_report(&Command::QueryFirmwareInfo { target: 0xFE }.encode()).unwrap();
        assert_eq!(&fw_query[..3], &[0, 0xF0, 0xFE]);
        assert!(fw_query[3..].iter().all(|byte| *byte == 0));

        let oversized = [0u8; HID_REPORT_SIZE + 1];
        assert_eq!(
            padded_output_report(&oversized).unwrap_err().kind(),
            io::ErrorKind::InvalidInput,
        );
    }

    #[test]
    fn hid_whitelist_matches_receivers_d2xx_and_opt_in_direct_trackers() {
        assert!(is_supported_hid_device(0x1209, 0x7690, false));
        assert!(is_supported_hid_device(0x4E76, 0xD200, false));
        assert!(is_supported_hid_device(0x4E76, 0xD20A, false));
        assert!(!is_supported_hid_device(0x4E76, 0xD300, false));
        assert!(!is_supported_hid_device(0x1209, 0x7692, false));
        assert!(is_supported_hid_device(0x1209, 0x7692, true));
    }
}
