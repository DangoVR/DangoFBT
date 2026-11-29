//! Native SlimeNRF receiver discovery and per-dongle HID connections.

#![cfg(feature = "hid")]

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::io;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use hidapi::{DeviceInfo, HidApi, HidDevice};
use slimevr_protocol::hid::HID_REPORT_SIZE;

use crate::IngressPort;
use crate::hid_receiver::{HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop};
use crate::runtime::Control;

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
    stop: Arc<std::sync::atomic::AtomicBool>,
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
    let payload = match raw {
        [] => return Ok(0),
        payload if payload.len() == HID_REPORT_SIZE => payload,
        [0, payload @ ..] if raw.len() == HIDAPI_REPORT_SIZE => payload,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected HID input report framing",
            ));
        }
    };
    buf.copy_from_slice(payload);
    Ok(HID_REPORT_SIZE)
}

fn padded_output_report(buf: &[u8]) -> io::Result<[u8; HIDAPI_REPORT_SIZE]> {
    // Commands already contain report ID 0. Windows WriteFile needs room for the
    // ID and all 64 payload bytes; HIDAPI accepts the same framing on Linux.
    let mut report = [0; HIDAPI_REPORT_SIZE];
    let out = report.get_mut(..buf.len()).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "HID output report is too long")
    })?;
    out.copy_from_slice(buf);
    Ok(report)
}

type ReceiverWorker = JoinHandle<Result<HidReceiverExit, HidReceiverError>>;

pub(crate) fn run_hid_watcher(ingress: IngressPort, control: Arc<Control>) {
    use std::sync::atomic::{AtomicBool, Ordering};

    let mut api = None;
    let mut active: HashMap<CString, ReceiverEntry> = HashMap::new();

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
            join_receiver(&path, entry.worker, &control);
        }

        let scan = if let Some(api) = &mut api {
            HidApi::refresh_devices(api)
        } else {
            HidApi::new().map(|created| api = Some(created))
        };
        if let Err(error) = scan {
            eprintln!("SlimeNRF HID scan failed: {error}");
        } else if let Some(api) = &api {
            for info in receiver_devices(api, trackers_over_hid) {
                if control.is_stopping() {
                    break;
                }
                let path = info.path();
                if active.contains_key(path) {
                    continue;
                }
                let stop = Arc::new(AtomicBool::new(false));
                let is_direct_tracker =
                    is_direct_tracker_pid(info.vendor_id(), info.product_id());
                match spawn_receiver(api, info, &ingress, &control, &stop) {
                    Ok(worker) => {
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
                        eprintln!("Could not start SlimeNRF HID receiver at {path:?}: {error}");
                    }
                }
            }
        }
        if control.wait_stopping(SCAN_INTERVAL) {
            break;
        }
    }

    for (path, entry) in active {
        entry.stop.store(true, Ordering::Relaxed);
        join_receiver(&path, entry.worker, &control);
    }
}

fn spawn_receiver(
    api: &HidApi,
    info: &DeviceInfo,
    ingress: &IngressPort,
    control: &Arc<Control>,
    stop: &Arc<std::sync::atomic::AtomicBool>,
) -> io::Result<ReceiverWorker> {
    let device = api.open_path(info.path()).map_err(io::Error::other)?;
    let serial = info.serial_number();
    let name = format!("slimevr-hid-{}", serial.unwrap_or("unknown"));
    let transport = HidApiTransport {
        device,
        serial: serial.map(str::to_owned),
        product: info.product_string().map(Box::from),
        manufacturer: info.manufacturer_string().map(Box::from),
        input: [0; HIDAPI_REPORT_SIZE],
    };
    let receiver = HidReceiverLoop::from_ingress(ingress.clone());
    let control = Arc::clone(control);
    let stop = Arc::clone(stop);
    thread::Builder::new().name(name).spawn(move || {
        use std::sync::atomic::Ordering;
        if control.is_stopping() || stop.load(Ordering::Relaxed) {
            return Ok(HidReceiverExit::Stopped);
        }
        receiver.run(transport, || {
            control.is_stopping() || stop.load(Ordering::Relaxed)
        })
    })
}

fn join_receiver(path: &CStr, worker: ReceiverWorker, control: &Control) {
    match worker.join() {
        Ok(Err(error)) if !control.is_stopping() => {
            eprintln!("SlimeNRF HID receiver at {path:?}: {error}");
        }
        Err(_) => eprintln!("SlimeNRF HID receiver worker at {path:?} panicked"),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimevr_protocol::hid::{Command, SLIME_HID_SERVER_HELLO};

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
    fn rejects_short_input_without_confusing_it_with_a_timeout() {
        let mut buf = [0; HID_REPORT_SIZE];
        assert_eq!(
            copy_input_report(&[0, 205, 1], &mut buf)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData,
        );
        assert_eq!(copy_input_report(&[], &mut buf).unwrap(), 0);
    }

    #[test]
    fn pads_hello_after_the_existing_report_id() {
        let report = padded_output_report(&Command::ServerHello.encode()).unwrap();
        assert_eq!(report.len(), 65);
        assert_eq!(&report[..5], &SLIME_HID_SERVER_HELLO);
        assert!(report[5..].iter().all(|byte| *byte == 0));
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
