//! Binary data-collect CDC uses a different USB interface from the receiver console.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dangofbt_slimenrf_recording::capture::protocol::{CdcParser, ParsedReport};

const READ_TIMEOUT: Duration = Duration::from_millis(25);

/// A raw CDC connection to the receiver identified by its USB serial.
pub trait RawCdcTransport {
    fn serial_number(&self) -> Option<&str>;

    /// Return zero on timeout. A bounded read lets the session join an idle reader.
    fn read_chunk(&mut self, buffer: &mut [u8], timeout: Duration) -> io::Result<usize>;
}

#[derive(Debug)]
pub(super) struct CdcReader {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<io::Result<()>>>,
}

impl CdcReader {
    pub(super) fn start(
        mut transport: impl RawCdcTransport + Send + 'static,
        mut on_report: impl FnMut(Result<ParsedReport, String>) + Send + 'static,
    ) -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("dangofbt-raw-cdc".into())
            .spawn(move || {
                let mut parser = CdcParser::default();
                let mut bytes = [0; 4096];
                while !stopped.load(Ordering::Relaxed) {
                    match transport.read_chunk(&mut bytes, READ_TIMEOUT) {
                        Ok(n) => parser.feed(&bytes[..n], &mut on_report),
                        Err(error)
                            if matches!(
                                error.kind(),
                                io::ErrorKind::TimedOut
                                    | io::ErrorKind::WouldBlock
                                    | io::ErrorKind::Interrupted
                            ) => {}
                        Err(error) => return Err(error),
                    }
                }
                Ok(())
            })?;
        Ok(Self {
            stop,
            worker: Some(worker),
        })
    }

    pub(super) fn join(&mut self) -> io::Result<()> {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("raw CDC reader panicked"))??;
        }
        Ok(())
    }
}

impl Drop for CdcReader {
    fn drop(&mut self) {
        let _ = self.join();
    }
}

#[cfg(any(feature = "serial", test))]
fn select_port<'a>(
    serial: &str,
    receivers: impl Iterator<Item = (&'a str, Option<&'a str>)>,
) -> io::Result<&'a str> {
    let serial = serial.trim();
    if serial.is_empty() || serial.contains('&') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing receiver USB serial",
        ));
    }
    let mut matches = receivers.filter_map(|(port, device_serial)| {
        // Darwin lists both dial-in and callout names for the same CDC interface.
        if port.starts_with("/dev/tty.") {
            return None;
        }
        device_serial?
            .trim()
            .eq_ignore_ascii_case(serial)
            .then_some(port)
    });
    let port = matches.next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "receiver has no raw data CDC interface",
        )
    })?;
    if matches.any(|other| other != port) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ambiguous receiver data ports",
        ));
    }
    Ok(port)
}

#[cfg(feature = "serial")]
fn select_raw_port<'a>(
    serial: &str,
    ports: &'a [serialport::SerialPortInfo],
    interfaces: &[Option<String>],
) -> io::Result<&'a str> {
    let receivers = ports
        .iter()
        .zip(interfaces)
        .filter_map(|(port, interface)| {
            let serialport::SerialPortType::UsbPort(usb) = &port.port_type else {
                return None;
            };
            crate::serial_console::is_data_collect_port(usb, interface.as_deref())
                .then_some((port.port_name.as_str(), usb.serial_number.as_deref()))
        });
    select_port(serial, receivers)
}

/// The native data port. Open it inside the session's transport factory, under the receiver lease.
#[cfg(feature = "serial")]
pub struct RawCdcPort {
    serial: String,
    port: Box<dyn serialport::SerialPort>,
}

#[cfg(feature = "serial")]
impl std::fmt::Debug for RawCdcPort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawCdcPort")
            .field("serial", &self.serial)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "serial")]
impl RawCdcPort {
    /// Opens only a positively identified data interface, never a sibling provisioning console.
    pub fn open(serial: &str) -> io::Result<Self> {
        let mut ports = serialport::available_ports()?;
        let interfaces = crate::serial_console::resolve_usb_interfaces(&mut ports);
        let id = select_raw_port(serial, &ports, &interfaces)?;
        #[cfg(windows)]
        let mut port = crate::windows_serial::open_preserving_lines(id, 115_200, READ_TIMEOUT)?;
        #[cfg(not(windows))]
        let mut port = serialport::new(id, 115_200)
            .timeout(READ_TIMEOUT)
            .preserve_dtr_on_open()
            .open()?;
        port.write_data_terminal_ready(true)?;
        Ok(Self {
            serial: serial.trim().to_owned(),
            port,
        })
    }
}

#[cfg(feature = "serial")]
impl RawCdcTransport for RawCdcPort {
    fn serial_number(&self) -> Option<&str> {
        Some(&self.serial)
    }

    fn read_chunk(&mut self, buffer: &mut [u8], timeout: Duration) -> io::Result<usize> {
        if self.port.timeout() != timeout {
            self.port.set_timeout(timeout)?;
        }
        match io::Read::read(&mut self.port, buffer) {
            Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
            Err(err) if err.kind() == io::ErrorKind::TimedOut => Ok(0),
            result => result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_slimenrf_recording::capture::protocol::crc8;
    use std::io::Read;
    use std::sync::mpsc;

    #[test]
    fn selects_only_the_receivers_unambiguous_binary_interface() {
        let ports = [
            ("tracker", Some("another")),
            ("unknown", None),
            ("binary", Some(" rx ")),
        ];
        assert_eq!(select_port("RX", ports.into_iter()).unwrap(), "binary");
        assert!(select_port("RX", ports[..2].iter().copied()).is_err());
        let ambiguous = ports.into_iter().chain([("duplicate", Some("rx"))]);
        assert!(select_port("RX", ambiguous).is_err());
        let mac = [("/dev/tty.usb", Some("RX")), ("/dev/cu.usb", Some("RX"))];
        assert_eq!(select_port("RX", mac.into_iter()).unwrap(), "/dev/cu.usb");
    }

    #[cfg(feature = "serial")]
    #[test]
    fn raw_interface_requires_a_matching_receiver_and_not_a_tracker_or_uf2() {
        let port = |name: &str, vid, pid, product: Option<&str>| serialport::SerialPortInfo {
            port_name: name.into(),
            port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid,
                pid,
                serial_number: Some("RX".into()),
                manufacturer: None,
                product: product.map(str::to_owned),
            }),
        };
        let raw = Some("SlimeNRF Raw Data CDC".to_owned());
        for (vid, pid, product) in [
            (0x1209, 0x7691, None),
            (0x1209, 0x7692, Some("FoxDongle")),
            (0x1209, 0x7692, Some("SlimeNRF Raw Data CDC")),
            (0x1209, 0x7693, Some("Dawn Tracker nRF Receiver 2")),
            (0x4e76, 0xd201, None),
        ] {
            let ports = [
                port("console", vid, pid, product),
                port("raw", vid, pid, product),
            ];
            let interfaces = [None, raw.clone()];
            assert_eq!(select_raw_port("rx", &ports, &interfaces).unwrap(), "raw");
            assert!(select_raw_port("other", &ports, &interfaces).is_err());
        }
        for (vid, pid, product) in [
            (0x1209, 0x7691, "SlimeNRF Receiver UF2"),
            (0x1209, 0x7692, "SlimeNRF Tracker nRF52840 Dongle"),
            (0x1209, 0x7693, "Bootloader"),
            (0xabcd, 0x7690, "Receiver"),
        ] {
            let ports = [port("raw", vid, pid, Some(product))];
            assert!(select_raw_port("RX", &ports, std::slice::from_ref(&raw)).is_err());
        }
    }

    struct Fragments(io::Cursor<Vec<u8>>);

    impl RawCdcTransport for Fragments {
        fn serial_number(&self) -> Option<&str> {
            Some("RX")
        }

        fn read_chunk(&mut self, buffer: &mut [u8], _: Duration) -> io::Result<usize> {
            match self.0.read(&mut buffer[..7])? {
                0 => Err(io::ErrorKind::NotConnected.into()),
                n => Ok(n),
            }
        }
    }

    #[test]
    fn fragmented_frames_resync_after_crc_error_and_report_disconnect_on_join() {
        let mut frame = vec![0xaa, 0x55, 57, 0x12, 3];
        frame.resize(60, 0);
        frame[13..17].copy_from_slice(&125f32.to_le_bytes());
        frame.push(crc8(&frame[2..]));
        let mut bytes = frame.clone();
        bytes[8] ^= 1;
        bytes.extend(frame);
        let (tx, rx) = mpsc::channel();
        let mut reader = CdcReader::start(Fragments(io::Cursor::new(bytes)), move |event| {
            tx.send(event).unwrap();
        })
        .unwrap();
        let timeout = Duration::from_secs(2);
        assert!(
            rx.recv_timeout(timeout)
                .unwrap()
                .unwrap_err()
                .contains("CRC")
        );
        let ParsedReport::Metadata { slot, metadata } = rx.recv_timeout(timeout).unwrap().unwrap()
        else {
            panic!("expected metadata after the damaged frame");
        };
        assert_eq!(slot, 3);
        assert_eq!(
            rx.recv_timeout(timeout),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
        assert_eq!(metadata.raw_tx_hz, Some(125.0));
        assert_eq!(
            reader.join().unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
    }
}
