//! SlimeNRF raw sensor data-collect HID (`0xFF00`) discovery and single-owner reader.

use std::collections::BTreeSet;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::hid_console::canonical_serial;

pub const SLIMENRF_DATA_COLLECT_USAGE_PAGE: u16 = 0xFF00;
pub const SLIMENRF_DATA_COLLECT_USAGE: u16 = 0x01;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawHidCaptureInfo {
    pub serial: Option<String>,
    pub product: Option<String>,
    pub vid: u16,
    pub pid: u16,
    pub interface_number: i32,
    #[cfg(feature = "hid")]
    pub path: std::ffi::CString,
}

#[cfg(any(feature = "hid", test))]
#[derive(Clone, Copy)]
struct Candidate<'a> {
    path: &'a std::ffi::CStr,
    serial: Option<&'a str>,
    product: Option<&'a str>,
    vid: u16,
    pid: u16,
    page: u16,
    usage: u16,
    interface_number: i32,
}

#[cfg(any(feature = "hid", test))]
fn select_raw<'a>(rows: impl Iterator<Item = Candidate<'a>>) -> Vec<RawHidCaptureInfo> {
    let mut rows: Vec<_> = rows
        .filter(|row| {
            dangofbt_protocol::hid::is_slimenrf_hid_receiver(row.vid, row.pid, row.product)
        })
        .collect();
    rows.sort_unstable_by_key(|row| {
        (
            row.path,
            row.interface_number < 0,
            row.interface_number,
            row.product,
        )
    });
    let mut by_serial = std::collections::BTreeMap::new();
    for group in rows.chunk_by(|a, b| a.path == b.path) {
        if group.iter().any(|item| {
            !matches!(item.page, 0 | SLIMENRF_DATA_COLLECT_USAGE_PAGE)
                || !matches!(item.usage, 0 | SLIMENRF_DATA_COLLECT_USAGE)
        }) {
            continue;
        }
        let Some(&row) = group.iter().find(|item| {
            item.page == SLIMENRF_DATA_COLLECT_USAGE_PAGE
                && item.usage == SLIMENRF_DATA_COLLECT_USAGE
        }) else {
            continue;
        };
        let mut serials = group
            .iter()
            .filter_map(|item| canonical_serial(item.serial).ok());
        let Some(serial) = serials.next() else {
            continue;
        };
        if serials.any(|other| other != serial) {
            continue;
        }
        // Two distinct raw paths for a serial cannot be disambiguated by interface number.
        by_serial
            .entry(serial)
            .and_modify(|selected| *selected = None)
            .or_insert(Some(row));
    }
    by_serial
        .into_iter()
        .filter_map(|(serial, row)| {
            let row = row?;
            Some(RawHidCaptureInfo {
                serial: Some(serial),
                product: row.product.map(str::to_owned),
                vid: row.vid,
                pid: row.pid,
                interface_number: row.interface_number,
                #[cfg(feature = "hid")]
                path: row.path.to_owned(),
            })
        })
        .collect()
}

/// Lists only unambiguous raw interfaces, ordered by canonical USB serial.
#[cfg(feature = "hid")]
pub fn enumerate_slimenrf_raw_hid() -> io::Result<Vec<RawHidCaptureInfo>> {
    let api = hidapi::HidApi::new().map_err(io::Error::other)?;
    let rows = api.device_list().map(|info| Candidate {
        path: info.path(),
        serial: info.serial_number(),
        product: info.product_string(),
        vid: info.vendor_id(),
        pid: info.product_id(),
        page: info.usage_page(),
        usage: info.usage(),
        interface_number: info.interface_number(),
    });
    Ok(select_raw(rows))
}

pub trait RawHidTransport {
    fn serial_number(&self) -> Option<&str>;

    /// Return zero on timeout. The timeout bounds reader shutdown latency.
    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize>;
}

#[cfg(feature = "hid")]
pub struct HidApiRawTransport {
    device: hidapi::HidDevice,
    serial: String,
}

#[cfg(feature = "hid")]
impl std::fmt::Debug for HidApiRawTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HidApiRawTransport")
            .field("serial", &self.serial)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "hid")]
impl HidApiRawTransport {
    pub fn open(info: &RawHidCaptureInfo) -> io::Result<Self> {
        let (device, serial) = crate::hid_console::open_checked(
            &info.path,
            info.serial.as_deref(),
            SLIMENRF_DATA_COLLECT_USAGE_PAGE,
        )?;
        Ok(Self { device, serial })
    }
}

#[cfg(feature = "hid")]
impl RawHidTransport for HidApiRawTransport {
    fn serial_number(&self) -> Option<&str> {
        Some(&self.serial)
    }

    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        crate::hid_console::read_hid_report(&self.device, buf, timeout)
    }
}

static ACTIVE_READERS: Mutex<BTreeSet<Arc<str>>> = Mutex::new(BTreeSet::new());

struct ReaderLease(Arc<str>);

impl ReaderLease {
    fn acquire(serial: Option<&str>) -> io::Result<Self> {
        let key: Arc<str> = canonical_serial(serial)?.into();
        let mut active = ACTIVE_READERS.lock().expect("raw HID readers");
        if !active.insert(Arc::clone(&key)) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "raw HID reader already active for this receiver",
            ));
        }
        Ok(Self(key))
    }
}

impl Drop for ReaderLease {
    fn drop(&mut self) {
        ACTIVE_READERS
            .lock()
            .expect("raw HID readers")
            .remove(&self.0);
    }
}

#[derive(Debug)]
pub struct RawHidReader {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<io::Result<()>>>,
}

impl RawHidReader {
    /// The callback runs inline and must return promptly. Reports retain all ESB bytes
    /// (`0x10` legacy samples, `0x12` sensor metadata, `0x13` quaternion samples, and
    /// `0x14` calibration snapshots), RSSI at offset 48 (`0x10`) or 52 (`0x12..=0x14`),
    /// the following BE32 `rx_ticks`, and padding.
    pub fn start(
        transport: impl RawHidTransport + Send + 'static,
        mut on_report: impl FnMut(&[u8; 64]) + Send + 'static,
    ) -> io::Result<Self> {
        let lease = ReaderLease::acquire(transport.serial_number())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("dangofbt-raw-hid".into())
            .spawn(move || {
                let _lease = lease;
                let mut transport = transport;
                let mut report = [0; 64];
                while !stopped.load(Ordering::Relaxed) {
                    let len = transport.read_report(&mut report, Duration::from_millis(25))?;
                    if len == report.len()
                        && matches!(report[0], 0x10 | 0x12..=0x14)
                        && !stopped.load(Ordering::Relaxed)
                    {
                        on_report(&report);
                    }
                }
                Ok(())
            })?;
        Ok(Self {
            stop,
            worker: Some(worker),
        })
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Stop the reader and return any transport error from the worker.
    pub fn join(&mut self) -> io::Result<()> {
        self.stop();
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("raw HID reader panicked"))??;
        }
        Ok(())
    }
}

impl Drop for RawHidReader {
    fn drop(&mut self) {
        let _ = self.join();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use super::*;
    use crate::hid_console::checked_serial;

    #[test]
    fn selects_only_unique_serials_and_exact_raw_paths_in_either_order() {
        let raw = Candidate {
            path: c"raw",
            serial: Some(" A1 "),
            product: Some("Receiver"),
            vid: 0x1209,
            pid: 0x7690,
            page: 0xFF00,
            usage: 1,
            interface_number: 2,
        };
        let row = |path, serial| Candidate {
            path,
            serial,
            ..raw
        };
        let mut rows = [
            raw,
            Candidate {
                usage: 0,
                interface_number: 0,
                ..raw
            },
            Candidate {
                page: 0,
                interface_number: 1,
                serial: None,
                ..raw
            },
            Candidate {
                serial: Some("a1"),
                interface_number: -1,
                ..raw
            },
            Candidate {
                path: c"console",
                page: 0xFF01,
                ..raw
            },
            Candidate {
                path: c"tracking",
                page: 1,
                ..raw
            },
            Candidate {
                path: c"direct",
                pid: 0x7692,
                product: Some("SlimeNRF Tracker"),
                ..raw
            },
            Candidate {
                path: c"other",
                vid: 1,
                ..raw
            },
            Candidate {
                path: c"unknown",
                usage: 0,
                ..raw
            },
            row(c"missing", None),
            row(c"empty", Some(" ")),
            row(c"one", Some("B")),
            row(c"two", Some(" b ")),
            row(c"three", Some("B")),
            row(c"conflict", Some("C")),
            row(c"conflict", Some("D")),
            row(c"mixed", Some("E")),
            Candidate {
                usage: 2,
                ..row(c"mixed", Some("E"))
            },
            row(c"last", Some("Z")),
        ];
        let selected = select_raw(rows.iter().copied());
        rows.reverse();
        assert_eq!(selected, select_raw(rows.into_iter()));
        let serials: Vec<_> = selected.iter().map(|row| row.serial.as_deref()).collect();
        assert_eq!(serials, [Some("a1"), Some("z")]);
        assert_eq!(selected[0].interface_number, 2);
        #[cfg(feature = "hid")]
        assert_eq!(selected[0].path.as_c_str(), c"raw");
    }

    struct Mock {
        serial: String,
        input: Receiver<(usize, [u8; 64])>,
    }

    impl Mock {
        fn open(
            expected: &str,
            actual: Option<&str>,
            input: Receiver<(usize, [u8; 64])>,
        ) -> io::Result<Self> {
            Ok(Self {
                serial: checked_serial(Some(expected), actual)?,
                input,
            })
        }
    }

    impl RawHidTransport for Mock {
        fn serial_number(&self) -> Option<&str> {
            Some(&self.serial)
        }

        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            match self.input.recv_timeout(timeout) {
                Ok((len, report)) => {
                    *buf = report;
                    Ok(len)
                }
                Err(RecvTimeoutError::Timeout) => Ok(0),
                Err(RecvTimeoutError::Disconnected) => Err(io::ErrorKind::NotConnected.into()),
            }
        }
    }

    #[test]
    fn rejects_reused_path_with_changed_or_missing_serial_on_open() {
        for actual in [Some("other"), Some(" "), None] {
            assert!(Mock::open("original", actual, mpsc::sync_channel(0).1).is_err());
        }
    }

    #[test]
    fn streams_intact_reports_and_stops_while_idle() {
        let (tx, input) = mpsc::sync_channel(5);
        let transport = Mock::open("stream", Some(" Stream "), input).unwrap();
        let (send, received) = mpsc::sync_channel(10);
        let mut reader =
            RawHidReader::start(transport, move |report| send.send(*report).unwrap()).unwrap();
        for (kind, len) in [(0x10, 48), (0x12, 52), (0x13, 52), (0x14, 52)] {
            let mut report = [0; 64];
            report[0] = kind;
            report[1..len].fill(0xAB);
            report[len] = 0xC8;
            report[len + 1..len + 5].copy_from_slice(&0x12345678_u32.to_be_bytes());
            report[len + 5..].fill(0xFE);
            tx.send((0, [kind; 64])).unwrap();
            tx.send((63, [kind; 64])).unwrap();
            tx.send((64, [0x11; 64])).unwrap();
            tx.send((64, report)).unwrap();
            assert_eq!(
                received.recv_timeout(Duration::from_secs(1)).unwrap(),
                report
            );
        }
        reader.stop();
        reader.join().unwrap();
        assert!(tx.send((64, [0; 64])).is_err());
    }

    #[test]
    fn callback_applies_backpressure_before_the_next_read() {
        let (tx, input) = mpsc::sync_channel(0);
        let transport = Mock::open("slow", Some("slow"), input).unwrap();
        let (entered, ready) = mpsc::sync_channel(0);
        let (resume, wait) = mpsc::sync_channel(0);
        let mut reader = RawHidReader::start(transport, move |_| {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(1)).unwrap();
        })
        .unwrap();
        let mut report = [0; 64];
        report[0] = 0x10;
        tx.send((64, report)).unwrap();
        ready.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(matches!(
            tx.try_send((64, report)),
            Err(mpsc::TrySendError::Full(_))
        ));
        reader.stop();
        resume.send(()).unwrap();
        reader.join().unwrap();
    }

    #[test]
    fn concurrent_readers_are_exclusive_until_drop_and_errors_reach_join() {
        let (_tx, input) = mpsc::sync_channel(0);
        let transport = Mock::open("lease", Some("LEASE"), input).unwrap();
        let first = RawHidReader::start(transport, |_| {}).unwrap();
        let open = || Mock::open(" LEASE ", Some("lease"), mpsc::sync_channel(0).1).unwrap();
        let err = RawHidReader::start(open(), |_| {}).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        drop(first);
        let (send, received) = mpsc::sync_channel(0);
        let mut next = RawHidReader::start(open(), move |_| send.send(()).unwrap()).unwrap();
        assert_eq!(
            received.recv_timeout(Duration::from_secs(1)),
            Err(RecvTimeoutError::Disconnected)
        );
        assert_eq!(next.join().unwrap_err().kind(), io::ErrorKind::NotConnected);
    }
}
