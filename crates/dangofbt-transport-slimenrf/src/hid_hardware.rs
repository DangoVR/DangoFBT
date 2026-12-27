//! Native SlimeNRF receiver discovery and per-dongle HID connections.

use std::collections::{HashMap, HashSet};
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
use dangofbt_protocol::hid::{
    GESTURES_D2XX_PID_BASE, GESTURES_D2XX_PID_MASK, GESTURES_D2XX_VID, HID_REPORT_SIZE,
    SLIMENRF_DIRECT_TRACKER_PID, SLIMENRF_RECEIVER_BOOTLOADER_PID, SLIMENRF_RECEIVER_PID,
    SLIMENRF_TRACKER_BOOTLOADER_PID, SLIMENRF_VID, SlimeNrfHidRole, classify_slimenrf_hid_device,
};
use hidapi::{DeviceInfo, HidApi, HidDevice, HidError, MAX_REPORT_DESCRIPTOR_SIZE};

#[cfg(feature = "legacy-ext")]
use crate::hid_receiver::FirmwareRoutes;
use crate::hid_receiver::{
    HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop, HidTap,
};

const SLIMENRF_MAIN_USAGE_PAGE: u16 = 0x0001;
const SLIMENRF_DATA_COLLECT_USAGE_PAGE: u16 = 0xFF00;
const SLIMENRF_CONSOLE_USAGE_PAGE: u16 = 0xFF01;
const HIDAPI_REPORT_SIZE: usize = HID_REPORT_SIZE + 1;
const SCAN_INTERVAL: Duration = Duration::from_secs(1);
const WIN32_ERROR_INVALID_FUNCTION: u32 = 0x0000_0001;
const WIN32_ERROR_NOT_SUPPORTED: u32 = 0x0000_0032;
const IOKIT_RETURN_UNSUPPORTED: u32 = 0xE000_02C7;
const IOKIT_USB_PIPE_STALLED: u32 = 0xE000_404F;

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
///
/// Under VID `0x1209`, `0x7690` is the standard receiver PID; `0x7691` and `0x7693`
/// belong to UF2 bootloaders (which expose no HID interface) and are accepted here
/// for receiver firmware flashed with a misconfigured PID. `0x7692` is the direct
/// USB tracker PID and requires `trackers_over_hid` unless the USB product descriptor
/// identifies it as a receiver.
#[must_use]
pub const fn is_supported_hid_device(vid: u16, pid: u16, trackers_over_hid: bool) -> bool {
    let is_receiver = (vid == SLIMENRF_VID
        && matches!(
            pid,
            SLIMENRF_RECEIVER_PID
                | SLIMENRF_RECEIVER_BOOTLOADER_PID
                | SLIMENRF_TRACKER_BOOTLOADER_PID
        ))
        || (vid == GESTURES_D2XX_VID && (pid & GESTURES_D2XX_PID_MASK) == GESTURES_D2XX_PID_BASE);
    let is_direct_tracker =
        trackers_over_hid && vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID;
    is_receiver || is_direct_tracker
}

fn is_direct_tracker_device(vid: u16, pid: u16, product: Option<&str>) -> bool {
    matches!(
        classify_slimenrf_hid_device(vid, pid, product),
        Some(SlimeNrfHidRole::DirectTracker)
    )
}

fn is_slimenrf_pid_range(vid: u16, pid: u16) -> bool {
    vid == SLIMENRF_VID && matches!(pid, SLIMENRF_RECEIVER_PID..=SLIMENRF_TRACKER_BOOTLOADER_PID)
}

fn is_slimenrf_aux_usage_page(usage_page: u16) -> bool {
    matches!(
        usage_page,
        SLIMENRF_DATA_COLLECT_USAGE_PAGE | SLIMENRF_CONSOLE_USAGE_PAGE
    )
}

struct HidDeviceCandidate<'a> {
    path: &'a CStr,
    vid: u16,
    pid: u16,
    usage_page: u16,
    serial: Option<&'a str>,
    product: Option<&'a str>,
}

fn select_receiver_device_indices(
    devices: &[HidDeviceCandidate<'_>],
    trackers_over_hid: bool,
) -> Vec<usize> {
    let mut excluded_paths: HashSet<&CStr> = HashSet::new();
    let mut serials_with_main_usage_page: HashSet<&str> = HashSet::new();

    for candidate in devices {
        if !is_slimenrf_pid_range(candidate.vid, candidate.pid) {
            continue;
        }
        if is_slimenrf_aux_usage_page(candidate.usage_page) {
            excluded_paths.insert(candidate.path);
        }
    }

    for candidate in devices {
        if !is_slimenrf_pid_range(candidate.vid, candidate.pid)
            || excluded_paths.contains(candidate.path)
            || candidate.usage_page != SLIMENRF_MAIN_USAGE_PAGE
        {
            continue;
        }
        if let Some(serial) = candidate.serial.filter(|s| !s.is_empty()) {
            serials_with_main_usage_page.insert(serial);
        }
    }

    let mut seen_paths: HashSet<&CStr> = HashSet::new();
    let mut selected = Vec::new();
    for (idx, candidate) in devices.iter().enumerate() {
        let Some(role) =
            classify_slimenrf_hid_device(candidate.vid, candidate.pid, candidate.product)
        else {
            continue;
        };
        if role == SlimeNrfHidRole::DirectTracker && !trackers_over_hid {
            continue;
        }
        if is_slimenrf_pid_range(candidate.vid, candidate.pid) {
            if excluded_paths.contains(candidate.path) {
                continue;
            }
            if candidate.usage_page == 0
                && candidate
                    .serial
                    .filter(|s| !s.is_empty())
                    .is_some_and(|s| serials_with_main_usage_page.contains(s))
            {
                continue;
            }
        }
        if seen_paths.insert(candidate.path) {
            selected.push(idx);
        }
    }
    selected
}

fn receiver_devices(api: &HidApi, trackers_over_hid: bool) -> Vec<&DeviceInfo> {
    let raw: Vec<&DeviceInfo> = api
        .device_list()
        .filter(|info| {
            classify_slimenrf_hid_device(info.vendor_id(), info.product_id(), info.product_string())
                .is_some()
        })
        .collect();
    let candidates: Vec<HidDeviceCandidate<'_>> = raw
        .iter()
        .map(|info| HidDeviceCandidate {
            path: info.path(),
            vid: info.vendor_id(),
            pid: info.product_id(),
            usage_page: info.usage_page(),
            serial: info.serial_number(),
            product: info.product_string(),
        })
        .collect();
    select_receiver_device_indices(&candidates, trackers_over_hid)
        .into_iter()
        .map(|idx| raw[idx])
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputCapability {
    /// Report descriptor did not rule out output reports; first write probes capability.
    Unprobed,
    /// At least one output report succeeded on this open handle.
    Supported,
    /// Confirmed input-only via report descriptor or first-write probe rejection.
    Unsupported,
}

impl OutputCapability {
    fn apply_write_result(
        &mut self,
        result: Result<usize, HidError>,
        expected_len: usize,
        payload_len: usize,
    ) -> io::Result<usize> {
        match result {
            Ok(written) if written == expected_len => {
                if *self == Self::Unprobed {
                    *self = Self::Supported;
                }
                Ok(payload_len)
            }
            Ok(_) => Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "incomplete HID output report",
            )),
            Err(error) => match *self {
                Self::Unprobed => {
                    let mapped = map_probe_write_error(error);
                    if mapped.kind() == io::ErrorKind::Unsupported {
                        *self = Self::Unsupported;
                    }
                    Err(mapped)
                }
                Self::Supported => Err(map_transport_error(error)),
                Self::Unsupported => Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "HID interface does not support output reports",
                )),
            },
        }
    }
}

struct HidApiTransport {
    device: HidDevice,
    output_capability: OutputCapability,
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
        if self.output_capability == OutputCapability::Unsupported {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "HID interface does not support output reports",
            ));
        }
        let result = self.device.write(&report);
        // The connection's write count refers to the command before HIDAPI padding.
        self.output_capability
            .apply_write_result(result, report.len(), buf.len())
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

fn initial_output_capability(device: &HidDevice) -> OutputCapability {
    let mut descriptor = [0u8; MAX_REPORT_DESCRIPTOR_SIZE];
    let Ok(len) = device.get_report_descriptor(&mut descriptor) else {
        return OutputCapability::Unprobed;
    };
    if len == descriptor.len() {
        // Descriptor filled the entire buffer and may be truncated.
        return OutputCapability::Unprobed;
    }
    match descriptor_has_output_report(&descriptor[..len]) {
        Some(false) => OutputCapability::Unsupported,
        Some(true) | None => OutputCapability::Unprobed,
    }
}

/// Parses a USB HID Report Descriptor (HID 1.11 §6.2.2) and reports whether
/// it defines at least one Output Main item. Returns `None` if the descriptor
/// is empty, truncated, has unclosed collections, contains reserved items, or
/// declares neither Input nor Output reports (causing the caller to probe).
fn descriptor_has_output_report(desc: &[u8]) -> Option<bool> {
    if desc.is_empty() {
        return None;
    }
    let mut offset = 0usize;
    let mut collection_depth = 0usize;
    let mut has_input = false;
    let mut has_output = false;
    while let Some(&prefix) = desc.get(offset) {
        if prefix == 0xFE {
            // Long item: [0xFE, bDataSize, bLongItemTag, data...]
            let &data_len = desc.get(offset.checked_add(1)?)?;
            let next = offset.checked_add(3)?.checked_add(usize::from(data_len))?;
            if next > desc.len() {
                return None;
            }
            offset = next;
        } else {
            let item_type = (prefix >> 2) & 0x03;
            let item_tag = prefix >> 4;
            let data_len = match prefix & 0x03 {
                0 => 0,
                1 => 1,
                2 => 2,
                _ => 4,
            };
            let next = offset.checked_add(1)?.checked_add(data_len)?;
            if next > desc.len() {
                return None;
            }
            match item_type {
                0x00 => match item_tag {
                    0x08 => has_input = true,
                    0x09 => has_output = true,
                    0x0A => collection_depth = collection_depth.checked_add(1)?,
                    0x0B => {}
                    0x0C => collection_depth = collection_depth.checked_sub(1)?,
                    _ => return None,
                },
                0x01 if item_tag <= 0x0B => {}
                0x02 if item_tag <= 0x0A => {}
                _ => return None,
            }
            offset = next;
        }
    }
    if collection_depth != 0 {
        return None;
    }
    if has_output {
        Some(true)
    } else if has_input {
        Some(false)
    } else {
        None
    }
}

fn map_transport_error(error: HidError) -> io::Error {
    match error {
        HidError::IoError { error } => error,
        other => io::Error::other(other),
    }
}

fn map_probe_write_error(error: HidError) -> io::Error {
    match error {
        HidError::IoError { error } => error,
        HidError::HidApiError { ref message } if is_unsupported_output_message(message) => {
            io::Error::new(io::ErrorKind::Unsupported, error)
        }
        other => io::Error::other(other),
    }
}

fn is_unsupported_output_message(message: &str) -> bool {
    if let Some(code) = extract_hidapi_error_code(message)
        && matches!(
            code,
            WIN32_ERROR_INVALID_FUNCTION
                | WIN32_ERROR_NOT_SUPPORTED
                | IOKIT_RETURN_UNSUPPORTED
                | IOKIT_USB_PIPE_STALLED
        )
    {
        return true;
    }
    let trimmed = message.trim();
    trimmed.eq_ignore_ascii_case("operation not supported")
        || trimmed.eq_ignore_ascii_case("function not implemented")
}

fn extract_hidapi_error_code(message: &str) -> Option<u32> {
    let start = message.find("(0x").or_else(|| message.find("(0X"))?;
    let hex_and_rest = message.get(start + 3..)?;
    let end = hex_and_rest.find(')')?;
    let hex = hex_and_rest.get(..end)?;
    if hex.is_empty() || hex.len() > 8 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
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
                let is_direct_tracker = is_direct_tracker_device(
                    info.vendor_id(),
                    info.product_id(),
                    info.product_string(),
                );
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
    let output_capability = initial_output_capability(&device);
    let serial = info.serial_number();
    let name = format!("dangofbt-hid-{}", serial.unwrap_or("unknown"));
    let transport = HidApiTransport {
        device,
        output_capability,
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
    if is_direct_tracker_device(info.vendor_id(), info.product_id(), info.product_string()) {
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
        assert!(is_supported_hid_device(0x1209, 0x7691, false));
        assert!(is_supported_hid_device(0x1209, 0x7693, false));
        assert!(!is_supported_hid_device(0x1209, 0x7694, false));
        assert!(is_supported_hid_device(0x4E76, 0xD200, false));
        assert!(is_supported_hid_device(0x4E76, 0xD20A, false));
        assert!(!is_supported_hid_device(0x4E76, 0xD300, false));
        assert!(!is_supported_hid_device(0x1209, 0x7692, false));
        assert!(is_supported_hid_device(0x1209, 0x7692, true));
    }

    #[test]
    fn receiver_selection_excludes_aux_paths_and_respects_tracker_dongle_names() {
        let p_main = CString::new("/dev/hidraw0").unwrap();
        let p_console = CString::new("/dev/hidraw1").unwrap();
        let p_untyped_aux = CString::new("/dev/hidraw2").unwrap();
        let p_legacy_zero = CString::new("/dev/hidraw3").unwrap();
        let p_tracker_dongle = CString::new("/dev/hidraw4").unwrap();
        let p_receiver_dongle = CString::new("/dev/hidraw5").unwrap();
        let p_dawn_receiver = CString::new("/dev/hidraw6").unwrap();
        let p_fox_dongle = CString::new("/dev/hidraw7").unwrap();
        let p_wrong_pid = CString::new("/dev/hidraw8").unwrap();
        let p_d2xx = CString::new("/dev/hidraw9").unwrap();

        let candidates = [
            // Console path reported twice (0xFF01 + untyped 0x0000): must stay excluded.
            HidDeviceCandidate {
                path: &p_console,
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0xFF01,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            HidDeviceCandidate {
                path: &p_console,
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0000,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Untyped sibling for same serial when explicit 0x0001 main exists: excluded.
            HidDeviceCandidate {
                path: &p_untyped_aux,
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0000,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Explicit main tracking interface for SN1.
            HidDeviceCandidate {
                path: &p_main,
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0001,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Legacy/libusb receiver whose only row has usage_page == 0: kept.
            HidDeviceCandidate {
                path: &p_legacy_zero,
                vid: 0x1209,
                pid: 0x7691,
                usage_page: 0x0000,
                serial: Some("SN2"),
                product: Some("SlimeNRF Receiver"),
            },
            // Real nRF52840 Dongle tracker on 0x7692: MUST stay gated behind trackers_over_hid.
            HidDeviceCandidate {
                path: &p_tracker_dongle,
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                serial: Some("TRK1"),
                product: Some("SlimeNRF Tracker nRF52840 Dongle"),
            },
            // Receiver nRF52840 Dongle misconfigured on 0x7692: allowed even when opt-in off.
            HidDeviceCandidate {
                path: &p_receiver_dongle,
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                serial: Some("RCV1"),
                product: Some("SlimeNRF Receiver nRF52840 Dongle"),
            },
            // Receiver containing both "Tracker" and "Receiver" on 0x7692: Receiver wins.
            HidDeviceCandidate {
                path: &p_dawn_receiver,
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                serial: Some("RCV2"),
                product: Some("Dawn Tracker nRF Receiver 2"),
            },
            // FoxDongle without "Tracker" on 0x7692: Receiver.
            HidDeviceCandidate {
                path: &p_fox_dongle,
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                serial: Some("RCV3"),
                product: Some("FoxDongle"),
            },
            // Misconfigured 0x7693 receiver.
            HidDeviceCandidate {
                path: &p_wrong_pid,
                vid: 0x1209,
                pid: 0x7693,
                usage_page: 0x0001,
                serial: Some("RCV4"),
                product: None,
            },
            // Gestures D2xx with 0xFF00 must NOT be excluded by SlimeNRF aux filter.
            HidDeviceCandidate {
                path: &p_d2xx,
                vid: 0x4E76,
                pid: 0xD200,
                usage_page: 0xFF00,
                serial: Some("D2XX"),
                product: None,
            },
        ];

        let without_direct = select_receiver_device_indices(&candidates, false);
        assert_eq!(without_direct, vec![3, 4, 6, 7, 8, 9, 10]);

        let with_direct = select_receiver_device_indices(&candidates, true);
        assert_eq!(with_direct, vec![3, 4, 5, 6, 7, 8, 9, 10]);

        assert!(is_direct_tracker_device(
            0x1209,
            0x7692,
            Some("SlimeNRF Tracker nRF52840 Dongle")
        ));
        assert!(!is_direct_tracker_device(
            0x1209,
            0x7692,
            Some("SlimeNRF Receiver nRF52840 Dongle")
        ));
        assert!(!is_direct_tracker_device(
            0x1209,
            0x7692,
            Some("Dawn Tracker nRF Receiver 2")
        ));
        assert!(!is_direct_tracker_device(0x1209, 0x7692, Some("FoxDongle")));
    }

    #[test]
    fn descriptor_parser_detects_input_only_and_bidirectional_hid_descriptors() {
        // Legacy SlimeNRF v2 receiver and direct USB tracker descriptor (input only;
        // 0x95 is Global Report Count and must not be mistaken for Main Output 0x91).
        let input_only = [
            0x05, 0x01, // Usage Page (Generic Desktop)
            0x09, 0x00, // Usage (Undefined)
            0xA1, 0x01, // Collection (Application)
            0x09, 0x00, // Usage (Undefined)
            0x75, 0x08, // Report Size (8)
            0x95, 0x40, // Report Count (64)
            0x81, 0x02, // Input (Data, Var, Abs)
            0xC0, // End Collection
        ];
        assert_eq!(descriptor_has_output_report(&input_only), Some(false));

        // Bidirectional SlimeNRF receiver descriptor (Input + Output).
        let bidirectional = [
            0x05, 0x01, 0x09, 0x00, 0xA1, 0x01, 0x09, 0x00, 0x75, 0x08, 0x95, 0x40, 0x81, 0x02,
            0x09, 0x00, 0x75, 0x08, 0x95, 0x40, 0x91, 0x02, // Output (Data, Var, Abs)
            0xC0,
        ];
        assert_eq!(descriptor_has_output_report(&bidirectional), Some(true));

        // Short item with bSize = 3 consumes 4 data bytes (not 3), and long items skip payload.
        let with_4byte_and_long_items = [
            0x07, 0x91, 0x91, 0x91, 0x91, // 4-byte Global Usage Page containing 0x91 bytes
            0xA1, 0x01, // Collection
            0xFE, 0x02, 0x01, 0x91, 0x92, // 2-byte Long item containing 0x91/0x92 bytes
            0x81, 0x02, // Input
            0xC0, // End Collection
        ];
        assert_eq!(
            descriptor_has_output_report(&with_4byte_and_long_items),
            Some(false)
        );

        // 0-byte Output Main item (0x90) inside a balanced collection is valid per HID 1.11.
        assert_eq!(
            descriptor_has_output_report(&[0xA1, 0x01, 0x90, 0xC0]),
            Some(true)
        );

        // Empty, truncated, unclosed collections, header-only, or reserved tags return None.
        assert_eq!(descriptor_has_output_report(&[]), None);
        assert_eq!(descriptor_has_output_report(&[0x05]), None);
        assert_eq!(descriptor_has_output_report(&[0x05, 0x01]), None);
        assert_eq!(descriptor_has_output_report(&[0x00]), None);
        assert_eq!(
            descriptor_has_output_report(&[0xA1, 0x01, 0x81, 0x02]),
            None
        );
        assert_eq!(descriptor_has_output_report(&[0xC0]), None);
        assert_eq!(
            descriptor_has_output_report(&[0x07, 0x01, 0x02, 0x03]),
            None
        );
        assert_eq!(
            descriptor_has_output_report(&[0xFE, 0x02, 0x01, 0x00]),
            None
        );
        assert_eq!(descriptor_has_output_report(&[0xFC]), None);
    }

    #[test]
    fn output_capability_only_latches_unsupported_during_initial_probe() {
        let mut cap = OutputCapability::Unprobed;
        let err = cap
            .apply_write_result(
                Err(HidError::HidApiError {
                    message: "WriteFile: (0x00000001) 函数不正确。".into(),
                }),
                HIDAPI_REPORT_SIZE,
                HID_REPORT_SIZE,
            )
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::Unsupported);
        assert_eq!(cap, OutputCapability::Unsupported);

        // Once a write succeeds, a later USB pipe stall remains a transport error
        // and does not permanently downgrade the open handle to input-only.
        let mut writable = OutputCapability::Unprobed;
        assert_eq!(
            writable
                .apply_write_result(Ok(HIDAPI_REPORT_SIZE), HIDAPI_REPORT_SIZE, HID_REPORT_SIZE)
                .unwrap(),
            HID_REPORT_SIZE
        );
        assert_eq!(writable, OutputCapability::Supported);

        let stall = writable
            .apply_write_result(
                Err(HidError::HidApiError {
                    message: "IOHIDDeviceSetReport failed: (0xE000404F) (iokit/usb) pipe stalled"
                        .into(),
                }),
                HIDAPI_REPORT_SIZE,
                HID_REPORT_SIZE,
            )
            .unwrap_err();
        assert_eq!(stall.kind(), io::ErrorKind::Other);
        assert_eq!(writable, OutputCapability::Supported);
    }

    #[test]
    fn write_error_classifier_maps_unsupported_outputs_and_preserves_disconnects() {
        for message in [
            "WriteFile: (0x00000001) 函数不正确。",
            "WriteFile: (0x00000001) Incorrect function.",
            "hid_write/GetOverlappedResult: (0x00000032) The request is not supported.",
            "IOHIDDeviceSetReport failed: (0xE00002C7) (iokit/common) unsupported function",
            "IOHIDDeviceSetReport failed: (0xE000404F) (iokit/usb) pipe stalled",
            "Operation not supported",
            "Function not implemented",
        ] {
            let err = map_probe_write_error(HidError::HidApiError {
                message: message.into(),
            });
            assert_eq!(
                err.kind(),
                io::ErrorKind::Unsupported,
                "expected Unsupported for {message:?}"
            );
        }

        let io_unsupported = map_probe_write_error(HidError::IoError {
            error: io::Error::from(io::ErrorKind::Unsupported),
        });
        assert_eq!(io_unsupported.kind(), io::ErrorKind::Unsupported);

        for message in [
            "WriteFile: (0x0000048F) 设备未连接。",
            "WriteFile: (0x0000001F) A device attached to the system is not functioning.",
            "IOHIDDeviceSetReport failed: (0xE00002D9) (iokit/common) device not attached",
            "Device is disconnected",
            "Broken pipe",
        ] {
            let err = map_probe_write_error(HidError::HidApiError {
                message: message.into(),
            });
            assert_eq!(
                err.kind(),
                io::ErrorKind::Other,
                "disconnect error must remain fatal for {message:?}"
            );
        }
    }
}
