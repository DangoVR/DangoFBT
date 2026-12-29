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
use dangofbt_host_core::{Control, HidTapBridge, HostResult, IngressContext, IngressTransport};
use dangofbt_protocol::hid::{
    GESTURES_D2XX_PID_BASE, GESTURES_D2XX_PID_MASK, GESTURES_D2XX_VID, HID_REPORT_SIZE,
    SLIMENRF_DIRECT_TRACKER_PID, SLIMENRF_RECEIVER_BOOTLOADER_PID, SLIMENRF_RECEIVER_PID,
    SLIMENRF_TRACKER_BOOTLOADER_PID, SLIMENRF_VID, SlimeNrfHidRole, classify_slimenrf_hid_device,
    is_slimenrf_hid_receiver,
};
use dangofbt_protocol::hid_console::{HID_CONSOLE_USAGE, HID_CONSOLE_USAGE_PAGE};
use hidapi::{DeviceInfo, HidApi, HidDevice, HidError, MAX_REPORT_DESCRIPTOR_SIZE};

use crate::hid_log::HidLogBus;
#[cfg(feature = "legacy-ext")]
use crate::hid_receiver::FirmwareRoutes;
use crate::hid_receiver::{
    HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop, HidTap,
    ReceiverControlRoutes,
};

const SLIMENRF_MAIN_USAGE_PAGE: u16 = 0x0001;
const HIDAPI_REPORT_SIZE: usize = HID_REPORT_SIZE + 1;
const SCAN_INTERVAL: Duration = Duration::from_secs(1);
const WIN32_ERROR_INVALID_FUNCTION: u32 = 0x0000_0001;
const WIN32_ERROR_NOT_SUPPORTED: u32 = 0x0000_0032;
const IOKIT_RETURN_UNSUPPORTED: u32 = 0xE000_02C7;
const IOKIT_USB_PIPE_STALLED: u32 = 0xE000_404F;

#[derive(Debug, Clone, PartialEq, Eq)]
struct PathFingerprint {
    vid: u16,
    pid: u16,
    usage_page: u16,
    usage: u16,
    interface_number: i32,
    serial: Option<String>,
}

impl From<&DeviceInfo> for PathFingerprint {
    fn from(info: &DeviceInfo) -> Self {
        Self {
            vid: info.vendor_id(),
            pid: info.product_id(),
            usage_page: info.usage_page(),
            usage: info.usage(),
            interface_number: info.interface_number(),
            serial: normalized_serial(info.serial_number()).map(str::to_owned),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CandidateProbeDecision {
    SkipNonData,
    SpawnWithProbe,
    SpawnDirect,
}

#[derive(Default)]
struct ProbePathCache {
    non_data: HashMap<CString, PathFingerprint>,
    confirmed: HashMap<CString, PathFingerprint>,
}

impl ProbePathCache {
    fn mark_confirmed(&mut self, path: &CStr, fingerprint: PathFingerprint) {
        self.non_data.remove(path);
        self.confirmed.insert(path.to_owned(), fingerprint);
    }

    fn mark_non_data(&mut self, path: &CStr, fingerprint: PathFingerprint) {
        self.confirmed.remove(path);
        self.non_data.insert(path.to_owned(), fingerprint);
    }

    fn classify_candidate(
        &mut self,
        path: &CStr,
        fingerprint: &PathFingerprint,
        probe_non_data: bool,
    ) -> CandidateProbeDecision {
        if let Some(cached) = self.non_data.get(path) {
            if probe_non_data && cached == fingerprint {
                return CandidateProbeDecision::SkipNonData;
            }
            self.non_data.remove(path);
        }
        let already_confirmed = match self.confirmed.get(path) {
            Some(cached) if cached == fingerprint => true,
            Some(_) => {
                self.confirmed.remove(path);
                false
            }
            None => false,
        };
        if probe_non_data && !already_confirmed {
            CandidateProbeDecision::SpawnWithProbe
        } else {
            CandidateProbeDecision::SpawnDirect
        }
    }

    fn retain_present<'a>(
        &mut self,
        present_paths: &HashMap<CString, PathFingerprint>,
        active_fingerprint: impl Fn(&CStr) -> Option<&'a PathFingerprint>,
    ) {
        self.non_data
            .retain(|path, fp| present_paths.get(path) == Some(fp));
        self.confirmed.retain(|path, fp| {
            active_fingerprint(path.as_c_str()) == Some(fp) || present_paths.get(path) == Some(fp)
        });
    }
}

struct ReceiverEntry {
    is_direct_tracker: bool,
    fingerprint: PathFingerprint,
    provisional_confirmed: Option<Arc<AtomicBool>>,
    label: String,
    stop: Arc<AtomicBool>,
    worker: ReceiverWorker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectedReceiver {
    index: usize,
    probe_non_data: bool,
}

struct SelectedDevice<'a> {
    info: &'a DeviceInfo,
    probe_non_data: bool,
}

enum JoinOutcome {
    Reopen,
    NonDataChannel,
    Done,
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

/// Metadata for one SlimeNRF receiver HID console interface (`usage_page == 0xFF01`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidConsoleInfo {
    /// USB serial number, if available.
    pub serial: Option<String>,
    /// USB product string, if available.
    pub product: Option<String>,
    /// USB vendor ID.
    pub vid: u16,
    /// USB product ID.
    pub pid: u16,
    /// USB interface number reported by HIDAPI (`-1` when unavailable).
    pub interface_number: i32,
    /// Opaque OS device path returned by HIDAPI.
    pub path: CString,
}

/// Pluggable [`IngressTransport`] that discovers and runs SlimeNRF HID receivers.
#[derive(Debug, Default, Clone)]
pub struct SlimeNrfHidTransport {
    tap: Option<HidTap>,
    control_routes: Option<Arc<ReceiverControlRoutes>>,
    hid_log: Option<Arc<HidLogBus>>,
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
            control_routes: None,
            hid_log: None,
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

    /// Use the existing receiver handles for binary commands, events and OTA.
    #[must_use]
    pub fn with_control_routes(mut self, routes: Arc<ReceiverControlRoutes>) -> Self {
        self.control_routes = Some(routes);
        self
    }

    /// Record main-interface reports from every opened device.
    #[must_use]
    pub fn with_hid_log(mut self, log: Arc<HidLogBus>) -> Self {
        self.hid_log = Some(log);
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
        let mut receiver = HidReceiverLoop::from_ingress(ingress).with_hid_tap(tap);
        #[cfg(feature = "legacy-ext")]
        if let Some(routes) = self.firmware_routes {
            let _ = ctx
                .core()
                .set_hid_firmware_hook(Arc::clone(&routes) as Arc<dyn HidFirmwareBridge>);
            receiver = receiver.with_firmware_routes(routes);
        }
        if let Some(routes) = self.control_routes {
            receiver = receiver.with_control_routes(routes);
        }
        if let Some(log) = self.hid_log {
            receiver = receiver.with_hid_log(log);
        }
        let worker = thread::Builder::new()
            .name("dangofbt-hid-watcher".into())
            .spawn(move || {
                run_hid_watcher(routing, receiver, control);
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
    receiver_devices(&api, false)
        .into_iter()
        .map(|selected| {
            let info = selected.info;
            HidReceiverInfo {
                serial: info.serial_number().map(str::to_owned),
                product: info.product_string().map(str::to_owned),
                vid: info.vendor_id(),
                pid: info.product_id(),
                path: info.path().to_owned(),
            }
        })
        .collect()
}

/// Lists connected SlimeNRF receiver HID console interfaces (`0xFF01 / 0x01`).
/// Returns an empty list if HIDAPI initialization fails.
#[must_use]
pub fn enumerate_slimenrf_hid_consoles() -> Vec<HidConsoleInfo> {
    let Ok(api) = HidApi::new() else {
        return Vec::new();
    };
    console_devices(&api)
        .into_iter()
        .map(|info| HidConsoleInfo {
            serial: info.serial_number().map(str::to_owned),
            product: info.product_string().map(str::to_owned),
            vid: info.vendor_id(),
            pid: info.product_id(),
            interface_number: info.interface_number(),
            path: info.path().to_owned(),
        })
        .collect()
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

#[derive(Clone, Copy)]
struct HidCandidate<'a> {
    vid: u16,
    pid: u16,
    usage_page: u16,
    usage: u16,
    interface_number: i32,
    serial: Option<&'a str>,
    product: Option<&'a str>,
    path: &'a [u8],
}

impl<'a> From<&'a DeviceInfo> for HidCandidate<'a> {
    fn from(info: &'a DeviceInfo) -> Self {
        Self {
            vid: info.vendor_id(),
            pid: info.product_id(),
            usage_page: info.usage_page(),
            usage: info.usage(),
            interface_number: info.interface_number(),
            serial: info.serial_number(),
            product: info.product_string(),
            path: info.path().to_bytes(),
        }
    }
}

fn normalized_serial(serial: Option<&str>) -> Option<&str> {
    serial.map(str::trim).filter(|s| !s.is_empty())
}

fn interface_sort_key(interface_number: i32, path: &[u8]) -> (bool, i32, &[u8]) {
    // Prefer valid non-negative USB interface numbers over HIDAPI's unknown sentinel (-1).
    (interface_number < 0, interface_number, path)
}

fn select_receiver_candidates(
    candidates: &[HidCandidate<'_>],
    trackers_over_hid: bool,
) -> Vec<SelectedReceiver> {
    let mut main_paths: HashMap<&[u8], usize> = HashMap::new();
    let mut non_default_paths: HashMap<&[u8], usize> = HashMap::new();
    let mut path_serials: HashMap<&[u8], HashSet<&str>> = HashMap::new();
    let mut serial_has_nonzero_page: HashSet<(u16, u16, &str)> = HashSet::new();
    let mut zero_page_by_key: HashMap<(u16, u16, &str), Vec<usize>> = HashMap::new();
    let mut unserialized_zero_page: Vec<usize> = Vec::new();

    for (idx, item) in candidates.iter().enumerate() {
        let Some(role) = classify_slimenrf_hid_device(item.vid, item.pid, item.product) else {
            continue;
        };
        if role == SlimeNrfHidRole::DirectTracker && !trackers_over_hid {
            continue;
        }
        if !is_slimenrf_pid_range(item.vid, item.pid) {
            continue;
        }
        let serial = normalized_serial(item.serial);
        if let Some(serial) = serial {
            path_serials.entry(item.path).or_default().insert(serial);
            if item.usage_page != 0 {
                serial_has_nonzero_page.insert((item.vid, item.pid, serial));
            }
        }
        if item.usage_page == SLIMENRF_MAIN_USAGE_PAGE {
            main_paths
                .entry(item.path)
                .and_modify(|existing| {
                    if normalized_serial(candidates[*existing].serial).is_none() && serial.is_some()
                    {
                        *existing = idx;
                    }
                })
                .or_insert(idx);
        } else if item.usage_page != 0 {
            non_default_paths
                .entry(item.path)
                .and_modify(|existing| {
                    if normalized_serial(candidates[*existing].serial).is_none() && serial.is_some()
                    {
                        *existing = idx;
                    }
                })
                .or_insert(idx);
        } else if let Some(serial) = serial {
            zero_page_by_key
                .entry((item.vid, item.pid, serial))
                .or_default()
                .push(idx);
        } else {
            unserialized_zero_page.push(idx);
        }
    }

    let mut serials_with_main: HashSet<(u16, u16, &str)> = HashSet::new();
    for (&path, &main_idx) in &main_paths {
        let main = candidates[main_idx];
        if let Some(serials) = path_serials.get(path) {
            for &serial in serials {
                serials_with_main.insert((main.vid, main.pid, serial));
            }
        }
    }
    for (&path, &idx) in main_paths.iter().chain(non_default_paths.iter()) {
        let item = candidates[idx];
        if let Some(serials) = path_serials.get(path) {
            for &serial in serials {
                serial_has_nonzero_page.insert((item.vid, item.pid, serial));
            }
        }
    }

    let has_unserialized_main = main_paths
        .keys()
        .any(|&path| !path_serials.contains_key(path));

    let mut fallback_indices: HashSet<usize> = HashSet::new();
    for (key, group) in zero_page_by_key {
        if serial_has_nonzero_page.contains(&key) {
            continue;
        }
        if let Some(&best_idx) = group.iter().min_by(|&&a, &&b| {
            interface_sort_key(candidates[a].interface_number, candidates[a].path).cmp(
                &interface_sort_key(candidates[b].interface_number, candidates[b].path),
            )
        }) {
            fallback_indices.insert(best_idx);
        }
    }

    if !has_unserialized_main {
        unserialized_zero_page.retain(|&idx| {
            let item = candidates[idx];
            item.interface_number >= 0
                && !main_paths.contains_key(item.path)
                && !non_default_paths.contains_key(item.path)
                && !path_serials.contains_key(item.path)
        });
        if let Some(min_iface) = unserialized_zero_page
            .iter()
            .map(|&idx| candidates[idx].interface_number)
            .min()
        {
            fallback_indices.extend(
                unserialized_zero_page
                    .into_iter()
                    .filter(|&idx| candidates[idx].interface_number == min_iface),
            );
        }
    }

    let mut selected = Vec::new();
    let mut seen_paths: HashSet<&[u8]> = HashSet::new();
    for (idx, item) in candidates.iter().enumerate() {
        let Some(role) = classify_slimenrf_hid_device(item.vid, item.pid, item.product) else {
            continue;
        };
        if role == SlimeNrfHidRole::DirectTracker && !trackers_over_hid {
            continue;
        }
        let probe_non_data = if is_slimenrf_pid_range(item.vid, item.pid) {
            if main_paths.get(item.path).copied() == Some(idx) {
                false
            } else if !main_paths.contains_key(item.path)
                && non_default_paths.get(item.path).copied() == Some(idx)
            {
                let has_main_for_serial = path_serials.get(item.path).is_some_and(|serials| {
                    serials
                        .iter()
                        .any(|&s| serials_with_main.contains(&(item.vid, item.pid, s)))
                });
                if has_main_for_serial {
                    continue;
                }
                true
            } else if !main_paths.contains_key(item.path)
                && !non_default_paths.contains_key(item.path)
                && fallback_indices.contains(&idx)
            {
                false
            } else {
                continue;
            }
        } else {
            false
        };
        if seen_paths.insert(item.path) {
            selected.push(SelectedReceiver {
                index: idx,
                probe_non_data,
            });
        }
    }
    selected
}

fn select_console_indices(candidates: &[HidCandidate<'_>]) -> Vec<usize> {
    let mut tainted_paths: HashSet<&[u8]> = HashSet::new();
    let mut best_by_path: HashMap<&[u8], usize> = HashMap::new();
    let mut paths_by_serial: HashMap<&str, HashSet<&[u8]>> = HashMap::new();

    for (idx, item) in candidates.iter().enumerate() {
        if !is_slimenrf_hid_receiver(item.vid, item.pid, item.product)
            || item.usage_page != HID_CONSOLE_USAGE_PAGE
        {
            continue;
        }
        let serial = normalized_serial(item.serial);
        if let Some(serial) = serial {
            paths_by_serial.entry(serial).or_default().insert(item.path);
        }
        if item.usage != 0 && item.usage != HID_CONSOLE_USAGE {
            tainted_paths.insert(item.path);
            continue;
        }
        best_by_path
            .entry(item.path)
            .and_modify(|existing| {
                let prev = candidates[*existing];
                let item_is_exact = item.usage == HID_CONSOLE_USAGE;
                let prev_is_exact = prev.usage == HID_CONSOLE_USAGE;
                if (!prev_is_exact && item_is_exact)
                    || (prev_is_exact == item_is_exact
                        && normalized_serial(prev.serial).is_none()
                        && serial.is_some())
                {
                    *existing = idx;
                }
            })
            .or_insert(idx);
    }

    let mut selected: Vec<usize> = best_by_path
        .into_iter()
        .filter_map(|(path, idx)| {
            if tainted_paths.contains(path) {
                return None;
            }
            let item = candidates[idx];
            if item.usage == HID_CONSOLE_USAGE {
                return Some(idx);
            }
            if item.usage == 0 {
                return match normalized_serial(item.serial) {
                    Some(serial) => paths_by_serial
                        .get(serial)
                        .is_some_and(|paths| paths.len() == 1)
                        .then_some(idx),
                    None => Some(idx),
                };
            }
            None
        })
        .collect();
    selected.sort_unstable();
    selected
}

fn receiver_devices(api: &HidApi, trackers_over_hid: bool) -> Vec<SelectedDevice<'_>> {
    let devices: Vec<&DeviceInfo> = api.device_list().collect();
    let candidates: Vec<HidCandidate<'_>> =
        devices.iter().copied().map(HidCandidate::from).collect();
    select_receiver_candidates(&candidates, trackers_over_hid)
        .into_iter()
        .map(|selected| SelectedDevice {
            info: devices[selected.index],
            probe_non_data: selected.probe_non_data,
        })
        .collect()
}

fn console_devices(api: &HidApi) -> Vec<&DeviceInfo> {
    let devices: Vec<&DeviceInfo> = api.device_list().collect();
    let candidates: Vec<HidCandidate<'_>> =
        devices.iter().copied().map(HidCandidate::from).collect();
    select_console_indices(&candidates)
        .into_iter()
        .map(|idx| devices[idx])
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

fn run_hid_watcher(
    routing: Option<Arc<dyn crate::HidRouting>>,
    receiver: HidReceiverLoop,
    control: Arc<Control>,
) {
    let mut api = None;
    let mut active: HashMap<CString, ReceiverEntry> = HashMap::new();
    let mut known_devices: HashMap<CString, String> = HashMap::new();
    let mut probe_cache = ProbePathCache::default();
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
        for (path, entry) in &mut active {
            if entry
                .provisional_confirmed
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire))
            {
                entry.provisional_confirmed = None;
                probe_cache.mark_confirmed(path.as_c_str(), entry.fingerprint.clone());
                if !known_devices.contains_key(path) {
                    control
                        .logs()
                        .info("hid", format!("Connected {}", entry.label));
                    known_devices.insert(path.clone(), entry.label.clone());
                }
            }
        }
        for (path, entry) in active.extract_if(|_, entry| entry.worker.is_finished()) {
            if entry
                .provisional_confirmed
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire))
            {
                probe_cache.mark_confirmed(path.as_c_str(), entry.fingerprint.clone());
            }
            let label = known_devices
                .get(&path)
                .map(String::as_str)
                .or(Some(entry.label.as_str()));
            match join_receiver(&path, label, entry.worker, &control) {
                JoinOutcome::Reopen => {}
                JoinOutcome::NonDataChannel => {
                    probe_cache.mark_non_data(path.as_c_str(), entry.fingerprint);
                    known_devices.remove(&path);
                }
                JoinOutcome::Done => {
                    known_devices.remove(&path);
                }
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
            let mut present_paths: HashMap<CString, PathFingerprint> = HashMap::new();
            for selected in receiver_devices(api, trackers_over_hid) {
                if control.is_stopping() {
                    break;
                }
                let info = selected.info;
                let path = info.path();
                let fingerprint = PathFingerprint::from(info);
                present_paths.insert(path.to_owned(), fingerprint.clone());
                if active.contains_key(path) {
                    continue;
                }
                let probe_non_data = match probe_cache.classify_candidate(
                    path,
                    &fingerprint,
                    selected.probe_non_data,
                ) {
                    CandidateProbeDecision::SkipNonData => continue,
                    CandidateProbeDecision::SpawnWithProbe => true,
                    CandidateProbeDecision::SpawnDirect => false,
                };
                let stop = Arc::new(AtomicBool::new(false));
                let is_direct_tracker = is_direct_tracker_device(
                    info.vendor_id(),
                    info.product_id(),
                    info.product_string(),
                );
                let label = format_hid_label(info, is_direct_tracker);
                let provisional_confirmed =
                    probe_non_data.then(|| Arc::new(AtomicBool::new(false)));
                match spawn_receiver(
                    routing.clone(),
                    api,
                    info,
                    &receiver,
                    &control,
                    &stop,
                    provisional_confirmed.clone(),
                ) {
                    Ok(worker) => {
                        if !probe_non_data && !known_devices.contains_key(path) {
                            control.logs().info("hid", format!("Connected {label}"));
                            known_devices.insert(path.to_owned(), label.clone());
                        }
                        active.insert(
                            path.to_owned(),
                            ReceiverEntry {
                                is_direct_tracker,
                                fingerprint,
                                provisional_confirmed,
                                label,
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
            if !control.is_stopping() {
                probe_cache.retain_present(&present_paths, |path| {
                    active.get(path).map(|entry| &entry.fingerprint)
                });
                known_devices.retain(|path, label| {
                    let still_present =
                        active.contains_key(path.as_c_str()) || present_paths.contains_key(path);
                    if !still_present {
                        control.logs().info("hid", format!("Disconnected {label}"));
                    }
                    still_present
                });
            }
        }
        if control.wait_stopping(SCAN_INTERVAL) {
            break;
        }
    }

    for (path, entry) in active {
        entry.stop.store(true, Ordering::Relaxed);
        let label = known_devices
            .get(&path)
            .map(String::as_str)
            .or(Some(entry.label.as_str()));
        join_receiver(&path, label, entry.worker, &control);
    }
}

fn spawn_receiver(
    routing: Option<Arc<dyn crate::HidRouting>>,
    api: &HidApi,
    info: &DeviceInfo,
    receiver: &HidReceiverLoop,
    control: &Arc<Control>,
    stop: &Arc<AtomicBool>,
    probe_confirmed: Option<Arc<AtomicBool>>,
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
    let mut receiver = receiver.clone();
    if is_direct_tracker_device(info.vendor_id(), info.product_id(), info.product_string()) {
        receiver = receiver.with_empty_read_limit(None);
    }
    if let Some(confirmed) = probe_confirmed {
        receiver = receiver.with_non_data_probe(confirmed);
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
) -> JoinOutcome {
    let name = label.unwrap_or("SlimeNRF HID device");
    match worker.join() {
        Ok(Ok(HidReceiverExit::Reopen)) => JoinOutcome::Reopen,
        Ok(Ok(HidReceiverExit::NonDataChannel)) => {
            control.logs().info(
                "hid",
                format!(
                    "Skipping {name} at {path:?}: no parseable SlimeNRF data; marked as non-data channel until reconnected"
                ),
            );
            JoinOutcome::NonDataChannel
        }
        Ok(Ok(HidReceiverExit::Stopped)) => JoinOutcome::Done,
        Ok(Err(error)) if !control.is_stopping() => {
            control
                .logs()
                .warn("hid", format!("{name} error at {path:?}: {error}"));
            JoinOutcome::Done
        }
        Err(_) => {
            control
                .logs()
                .error("hid", format!("{name} worker panicked at {path:?}"));
            JoinOutcome::Done
        }
        _ => JoinOutcome::Done,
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

    fn selected(index: usize, probe_non_data: bool) -> SelectedReceiver {
        SelectedReceiver {
            index,
            probe_non_data,
        }
    }

    fn select_receiver_indices(
        candidates: &[HidCandidate<'_>],
        trackers_over_hid: bool,
    ) -> Vec<usize> {
        select_receiver_candidates(candidates, trackers_over_hid)
            .into_iter()
            .map(|item| item.index)
            .collect()
    }

    fn candidate<'a>(
        vid: u16,
        pid: u16,
        usage_page: u16,
        usage: u16,
        interface_number: i32,
        serial: Option<&'a str>,
        path: &'a [u8],
    ) -> HidCandidate<'a> {
        HidCandidate {
            vid,
            pid,
            usage_page,
            usage,
            interface_number,
            serial,
            product: None,
            path,
        }
    }

    #[test]
    fn receiver_selection_excludes_aux_paths_and_respects_tracker_dongle_names() {
        let candidates = [
            // Console path reported twice (0xFF01 + untyped 0x0000): must stay excluded.
            HidCandidate {
                path: b"/dev/hidraw1",
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0xFF01,
                usage: 0x01,
                interface_number: 1,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            HidCandidate {
                path: b"/dev/hidraw1",
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0000,
                usage: 0x00,
                interface_number: 1,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Untyped sibling for same serial when explicit 0x0001 main exists: excluded.
            HidCandidate {
                path: b"/dev/hidraw2",
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0000,
                usage: 0x00,
                interface_number: 2,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Explicit main tracking interface for SN1.
            HidCandidate {
                path: b"/dev/hidraw0",
                vid: 0x1209,
                pid: 0x7690,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("SN1"),
                product: Some("SlimeNRF Receiver ProMicro"),
            },
            // Legacy/libusb receiver whose only row has usage_page == 0: kept.
            HidCandidate {
                path: b"/dev/hidraw3",
                vid: 0x1209,
                pid: 0x7691,
                usage_page: 0x0000,
                usage: 0x00,
                interface_number: 0,
                serial: Some("SN2"),
                product: Some("SlimeNRF Receiver"),
            },
            // Real nRF52840 Dongle tracker on 0x7692: MUST stay gated behind trackers_over_hid.
            HidCandidate {
                path: b"/dev/hidraw4",
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("TRK1"),
                product: Some("SlimeNRF Tracker nRF52840 Dongle"),
            },
            // Receiver nRF52840 Dongle misconfigured on 0x7692: allowed even when opt-in off.
            HidCandidate {
                path: b"/dev/hidraw5",
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("RCV1"),
                product: Some("SlimeNRF Receiver nRF52840 Dongle"),
            },
            // Receiver containing both "Tracker" and "Receiver" on 0x7692: Receiver wins.
            HidCandidate {
                path: b"/dev/hidraw6",
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("RCV2"),
                product: Some("Dawn Tracker nRF Receiver 2"),
            },
            // FoxDongle without "Tracker" on 0x7692: Receiver.
            HidCandidate {
                path: b"/dev/hidraw7",
                vid: 0x1209,
                pid: 0x7692,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("RCV3"),
                product: Some("FoxDongle"),
            },
            // Misconfigured 0x7693 receiver.
            HidCandidate {
                path: b"/dev/hidraw8",
                vid: 0x1209,
                pid: 0x7693,
                usage_page: 0x0001,
                usage: 0x00,
                interface_number: 0,
                serial: Some("RCV4"),
                product: None,
            },
            // Gestures D2xx with 0xFF00 must NOT be excluded by SlimeNRF aux filter.
            HidCandidate {
                path: b"/dev/hidraw9",
                vid: 0x4E76,
                pid: 0xD200,
                usage_page: 0xFF00,
                usage: 0x01,
                interface_number: 0,
                serial: Some("D2XX"),
                product: None,
            },
        ];

        let without_direct = select_receiver_indices(&candidates, false);
        assert_eq!(without_direct, vec![3, 4, 6, 7, 8, 9, 10]);

        let with_direct = select_receiver_indices(&candidates, true);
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

    #[test]
    fn selects_only_main_interface_for_multi_interface_receiver() {
        let items = [
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 3, Some("SER1"), b"/hid/data"),
            candidate(
                0x1209,
                0x7690,
                0xFF01,
                0x01,
                4,
                Some("SER1"),
                b"/hid/console",
            ),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 2, Some("SER1"), b"/hid/main"),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(2, false)]
        );
        assert_eq!(select_console_indices(&items), vec![1]);
    }

    #[test]
    fn selects_each_receiver_and_console_across_multiple_dongles() {
        let items = [
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, Some("A"), b"/hid/a0"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("A"), b"/hid/a1"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("B"), b"/hid/b1"),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, Some("B"), b"/hid/b0"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 2, Some("B"), b"/hid/b2"),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(0, false), selected(3, false)]
        );
        assert_eq!(select_console_indices(&items), vec![1, 2]);
    }

    #[test]
    fn falls_back_to_lowest_interface_when_all_sibling_usage_pages_are_zero() {
        let items = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 4, Some("S0"), b"/hid/if4"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 2, Some("S0"), b"/hid/if2"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 3, Some("S0"), b"/hid/if3"),
            candidate(
                0x1209,
                0x7690,
                0x0000,
                0x00,
                -1,
                Some("S0"),
                b"/hid/unknown",
            ),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(1, false)]
        );
        assert!(select_console_indices(&items).is_empty());
    }

    #[test]
    fn does_not_use_zero_page_fallback_when_sibling_reports_vendor_page() {
        let items = [
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("S1"), b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, Some("S1"), b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/other"),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(0, true)]
        );
        assert_eq!(select_console_indices(&items), vec![0]);
    }

    #[test]
    fn retains_all_unserialized_zero_page_receivers_at_lowest_non_negative_interface() {
        let items = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, None, b"/hid/a1"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, None, b"/hid/a0"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 2, None, b"/hid/b2"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some(""), b"/hid/b0"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, -1, None, b"/hid/unknown"),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(1, false), selected(3, false)]
        );
        assert!(select_console_indices(&items).is_empty());

        let negative_only = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, -1, None, b"/hid/neg0"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, -1, None, b"/hid/neg1"),
        ];
        assert!(select_receiver_candidates(&negative_only, false).is_empty());
    }

    #[test]
    fn unserialized_vendor_page_does_not_suppress_other_unserialized_zero_page_receiver() {
        let items = [
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 0, None, b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, None, b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 2, None, b"/hid/other-if2"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 3, None, b"/hid/other-if3"),
        ];

        assert_eq!(
            select_receiver_candidates(&items, false),
            vec![selected(0, true), selected(2, false)]
        );
        assert_eq!(select_console_indices(&items), vec![0]);
    }

    #[test]
    fn keeps_gestures_d2xx_and_direct_tracker_selection_working() {
        let items = [
            candidate(0x4E76, 0xD205, 0xFF00, 0x01, 0, Some("G1"), b"/hid/d2xx"),
            candidate(0x1209, 0x7692, 0x0001, 0x00, 0, Some("T1"), b"/hid/trk"),
            candidate(0x1209, 0x7692, 0xFF01, 0x01, 1, Some("T1"), b"/hid/trk-c"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("R1"), b"/hid/rcv-c"),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, Some("R1"), b"/hid/rcv-m"),
        ];

        assert_eq!(select_receiver_indices(&items, false), vec![0, 4]);
        assert_eq!(select_receiver_indices(&items, true), vec![0, 1, 4]);
        assert_eq!(select_console_indices(&items), vec![3]);
    }

    #[test]
    fn console_enumeration_supports_unique_zero_usage_fallback_only() {
        let unique = [
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some("U1"), b"/hid/u1-c"),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, Some("U1"), b"/hid/u1-m"),
        ];
        assert_eq!(select_console_indices(&unique), vec![0]);

        let ambiguous = [
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some("A1"), b"/hid/a1-c1"),
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 2, Some("A1"), b"/hid/a1-c2"),
        ];
        assert!(select_console_indices(&ambiguous).is_empty());

        let exact_beats_zero = [
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some("E1"), b"/hid/e1-c1"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 2, Some("E1"), b"/hid/e1-c2"),
            candidate(0x1209, 0x7690, 0xFF01, 0x02, 3, Some("E1"), b"/hid/e1-c3"),
        ];
        assert_eq!(select_console_indices(&exact_beats_zero), vec![1]);
    }

    #[test]
    fn unserialized_main_interface_suppresses_unserialized_zero_page_fallback() {
        let items = [
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, None, b"/hid/if0"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, None, b"/hid/if1"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 2, Some("  "), b"/hid/if2"),
        ];

        assert_eq!(select_receiver_indices(&items, false), vec![0]);
    }

    #[test]
    fn tainted_duplicate_path_serial_suppresses_zero_page_sibling_regardless_of_order() {
        let vendor_first = [
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, None, b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, Some("S1"), b"/hid/console"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/other"),
        ];
        assert_eq!(
            select_receiver_candidates(&vendor_first, false),
            vec![selected(0, true)]
        );

        let zero_first = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/other"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, Some("S1"), b"/hid/console"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, None, b"/hid/console"),
        ];
        assert_eq!(
            select_receiver_candidates(&zero_first, false),
            vec![selected(2, true)]
        );
    }

    #[test]
    fn console_enumeration_retains_unserialized_zero_usage_paths_independently() {
        let two_zero_usage = [
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, None, b"/hid/u0"),
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some(""), b"/hid/u1"),
        ];
        assert_eq!(select_console_indices(&two_zero_usage), vec![0, 1]);

        let exact_and_zero_usage = [
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, None, b"/hid/exact"),
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, None, b"/hid/zero"),
        ];
        assert_eq!(select_console_indices(&exact_and_zero_usage), vec![0, 1]);
    }

    #[test]
    fn console_enumeration_rejects_tainted_duplicate_path_in_both_orders() {
        let zero_then_non_console = [
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some("T1"), b"/hid/tainted"),
            candidate(0x1209, 0x7690, 0xFF01, 0x02, 1, Some("T1"), b"/hid/tainted"),
        ];
        assert!(select_console_indices(&zero_then_non_console).is_empty());

        let non_console_then_zero = [
            candidate(0x1209, 0x7690, 0xFF01, 0x02, 1, Some("T1"), b"/hid/tainted"),
            candidate(0x1209, 0x7690, 0xFF01, 0x00, 1, Some("T1"), b"/hid/tainted"),
        ];
        assert!(select_console_indices(&non_console_then_zero).is_empty());

        let exact_then_non_console = [
            candidate(
                0x1209,
                0x7690,
                0xFF01,
                0x01,
                1,
                Some("T2"),
                b"/hid/tainted2",
            ),
            candidate(
                0x1209,
                0x7690,
                0xFF01,
                0x02,
                1,
                Some("T2"),
                b"/hid/tainted2",
            ),
        ];
        assert!(select_console_indices(&exact_then_non_console).is_empty());
    }

    #[test]
    fn duplicate_path_serial_propagates_to_unserialized_zero_page_and_main_check() {
        let vendor_sibling = [
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("S1"), b"/hid/c"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/o"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, None, b"/hid/o"),
        ];
        assert_eq!(
            select_receiver_candidates(&vendor_sibling, false),
            vec![selected(0, true)]
        );

        let secondary_if = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/if0"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, Some("S1"), b"/hid/if1"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, None, b"/hid/if1"),
        ];
        assert_eq!(
            select_receiver_candidates(&secondary_if, false),
            vec![selected(0, false)]
        );

        let serialized_main_duplicate = [
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, None, b"/hid/a"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/a"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, None, b"/hid/b"),
        ];
        assert_eq!(
            select_receiver_candidates(&serialized_main_duplicate, false),
            vec![selected(0, false), selected(2, false)]
        );
    }

    #[test]
    fn pixel_dongle_and_third_party_non_default_usage_pages_are_selected_with_probe() {
        // pixel_dongle with serial and without serial (0xFF00 / 0x01 only).
        let pixel_serialized = [candidate(
            0x1209,
            0x7690,
            0xFF00,
            0x01,
            0,
            Some("PIXEL1"),
            b"/hid/pixel1",
        )];
        assert_eq!(
            select_receiver_candidates(&pixel_serialized, false),
            vec![selected(0, true)]
        );

        let pixel_unserialized = [candidate(
            0x1209,
            0x7690,
            0xFF00,
            0x01,
            0,
            None,
            b"/hid/pixel2",
        )];
        assert_eq!(
            select_receiver_candidates(&pixel_unserialized, false),
            vec![selected(0, true)]
        );

        // pixel_dongle alongside official 0x0001 receivers (serialized and unserialized).
        let alongside_official = [
            candidate(
                0x1209,
                0x7690,
                0x0001,
                0x00,
                0,
                Some("OFF1"),
                b"/hid/off1-m",
            ),
            candidate(
                0x1209,
                0x7690,
                0xFF00,
                0x01,
                1,
                Some("OFF1"),
                b"/hid/off1-d",
            ),
            candidate(
                0x1209,
                0x7690,
                0xFF01,
                0x01,
                2,
                Some("OFF1"),
                b"/hid/off1-c",
            ),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, None, b"/hid/off2-m"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 0, Some("PIX1"), b"/hid/pix1"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 0, None, b"/hid/pix2"),
        ];
        assert_eq!(
            select_receiver_candidates(&alongside_official, false),
            vec![
                selected(0, false),
                selected(3, false),
                selected(4, true),
                selected(5, true),
            ]
        );

        // Third-party multi-interface device without 0x0001 selects non-default pages with probe
        // and does not promote sibling 0x0000 rows.
        let third_party_multi = [
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 0, Some("3P1"), b"/hid/3p-0"),
            candidate(0x1209, 0x7690, 0xFF01, 0x01, 1, Some("3P1"), b"/hid/3p-1"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 2, Some("3P1"), b"/hid/3p-2"),
        ];
        assert_eq!(
            select_receiver_candidates(&third_party_multi, false),
            vec![selected(0, true), selected(1, true)]
        );

        // Duplicate 0xFF00 + 0x0000 rows on the same path dedupe once with probe,
        // and are skipped whenever a 0x0001 exists for that serial.
        let dup_without_main = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("DUP1"), b"/hid/dup"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 0, None, b"/hid/dup"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 0, Some("DUP1"), b"/hid/dup"),
        ];
        assert_eq!(
            select_receiver_candidates(&dup_without_main, false),
            vec![selected(2, true)]
        );

        let dup_with_main = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 1, Some("DUP2"), b"/hid/dup"),
            candidate(0x1209, 0x7690, 0xFF00, 0x01, 1, None, b"/hid/dup"),
            candidate(0x1209, 0x7690, 0x0001, 0x00, 0, None, b"/hid/main"),
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("DUP2"), b"/hid/main"),
        ];
        assert_eq!(
            select_receiver_candidates(&dup_with_main, false),
            vec![selected(2, false)]
        );
    }

    #[test]
    fn zero_page_receiver_is_not_suppressed_by_direct_tracker_with_same_serial() {
        let same_serial = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, Some("S1"), b"/hid/rcv"),
            candidate(0x1209, 0x7692, 0x0001, 0x00, 0, Some("S1"), b"/hid/trk"),
        ];
        assert_eq!(
            select_receiver_candidates(&same_serial, false),
            vec![selected(0, false)]
        );
        assert_eq!(
            select_receiver_candidates(&same_serial, true),
            vec![selected(0, false), selected(1, false)]
        );

        // A disallowed unserialized 0x7692 direct tracker must also not suppress an unserialized 0x7690 receiver.
        let unserialized = [
            candidate(0x1209, 0x7690, 0x0000, 0x00, 0, None, b"/hid/rcv-u"),
            candidate(0x1209, 0x7692, 0x0001, 0x00, 0, None, b"/hid/trk-u"),
        ];
        assert_eq!(
            select_receiver_candidates(&unserialized, false),
            vec![selected(0, false)]
        );
    }

    #[test]
    fn probe_path_cache_invalidates_stale_entries_on_os_path_reuse() {
        let path = CString::new("/dev/hidraw0").unwrap();
        let fp_console = PathFingerprint {
            vid: 0x1209,
            pid: 0x7690,
            usage_page: 0xFF01,
            usage: 0x01,
            interface_number: 1,
            serial: Some("CONSOLE1".into()),
        };
        let fp_pixel = PathFingerprint {
            vid: 0x1209,
            pid: 0x7690,
            usage_page: 0xFF00,
            usage: 0x01,
            interface_number: 0,
            serial: Some("PIXEL1".into()),
        };
        let fp_main = PathFingerprint {
            vid: 0x1209,
            pid: 0x7690,
            usage_page: 0x0001,
            usage: 0x00,
            interface_number: 0,
            serial: Some("MAIN1".into()),
        };

        let mut cache = ProbePathCache::default();
        cache.mark_non_data(path.as_c_str(), fp_console.clone());
        assert_eq!(
            cache.classify_candidate(path.as_c_str(), &fp_console, true),
            CandidateProbeDecision::SkipNonData
        );

        // Same OS path reused by a different device invalidates stale non_data and probes fresh.
        assert_eq!(
            cache.classify_candidate(path.as_c_str(), &fp_pixel, true),
            CandidateProbeDecision::SpawnWithProbe
        );
        assert!(!cache.non_data.contains_key(&path));

        // Same OS path reused by a 0x0001 main interface invalidates stale non_data without probing.
        cache.mark_non_data(path.as_c_str(), fp_console.clone());
        assert_eq!(
            cache.classify_candidate(path.as_c_str(), &fp_main, false),
            CandidateProbeDecision::SpawnDirect
        );
        assert!(!cache.non_data.contains_key(&path));

        // Confirmed device reopens without re-probing, but a different device reusing the path must re-probe.
        cache.mark_confirmed(path.as_c_str(), fp_pixel.clone());
        assert_eq!(
            cache.classify_candidate(path.as_c_str(), &fp_pixel, true),
            CandidateProbeDecision::SpawnDirect
        );
        assert_eq!(
            cache.classify_candidate(path.as_c_str(), &fp_console, true),
            CandidateProbeDecision::SpawnWithProbe
        );
        assert!(!cache.confirmed.contains_key(&path));

        // retain_present clears mismatched or vanished entries while keeping active confirmed ones.
        cache.mark_non_data(path.as_c_str(), fp_console.clone());
        let mut present = HashMap::new();
        present.insert(path.clone(), fp_pixel.clone());
        cache.retain_present(&present, |_| None);
        assert!(!cache.non_data.contains_key(&path));

        cache.mark_confirmed(path.as_c_str(), fp_pixel.clone());
        let empty = HashMap::new();
        cache.retain_present(&empty, |p| (p == path.as_c_str()).then_some(&fp_pixel));
        assert_eq!(cache.confirmed.get(&path), Some(&fp_pixel));
        cache.retain_present(&empty, |_| None);
        assert!(!cache.confirmed.contains_key(&path));
    }
}
