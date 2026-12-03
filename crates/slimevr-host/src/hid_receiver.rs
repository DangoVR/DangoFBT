//! Per-connection SlimeNRF HID receiver negotiation, polling, and engine ingress.

use std::fmt;
use std::io;
use std::time::Duration;

use slimevr_domain::{DongleHardwareMeta, DongleId, IngressEvent, TransportOrigin};
use slimevr_protocol::hid::{
    Command, HID_REPORT_SIZE, HidProtocolVersion, ReportPackets, SlimeHidDecoder,
};

use crate::{IngressError, IngressPort, RunningServer};

/// Number of consecutive empty reads before the receiver must be reopened.
pub const REOPEN_EMPTY_READ_THRESHOLD: u8 = 30;
const READ_TIMEOUT: Duration = Duration::from_millis(100);

type DecoderSession<'a> = (SlimeHidDecoder, &'a IngressPort);

/// One open HID receiver. Report sizes are the bytes seen by the protocol codec.
pub trait HidDeviceTransport {
    /// Reads one input report. A timeout may be returned as `Ok(0)` or an I/O timeout.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the report cannot be read.
    fn read_report(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
    ) -> io::Result<usize>;

    /// Writes one output report, including its leading report ID byte.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the report cannot be written.
    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize>;

    /// Returns the USB serial number, when available.
    fn serial_number(&self) -> Option<&str>;

    /// USB descriptors used when a receiver does not report its own model or vendor.
    fn product_string(&self) -> Option<&str> {
        None
    }
    fn manufacturer_string(&self) -> Option<&str> {
        None
    }
}

fn with_usb_descriptors(
    device: &impl HidDeviceTransport,
    mut meta: DongleHardwareMeta,
) -> DongleHardwareMeta {
    if meta.model.as_deref().is_none_or(str::is_empty) {
        meta.model = device.product_string().map(Box::from);
    }
    if meta.manufacturer.as_deref().is_none_or(str::is_empty) {
        meta.manufacturer = device.manufacturer_string().map(Box::from);
    }
    meta
}

/// Normal reason for ending a single receiver connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidReceiverExit {
    /// The caller asked the receiver loop to stop.
    Stopped,
    /// The receiver stopped reporting; drop its connection and open it again.
    Reopen,
}

/// A receiver connection ended because I/O or engine ingress failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum HidReceiverError {
    /// The device connection is no longer usable; the caller may reopen it.
    Io(io::Error),
    /// Events could no longer be sent to the engine.
    Ingress(IngressError),
}

impl fmt::Display for HidReceiverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "HID receiver I/O failed: {error}"),
            Self::Ingress(error) => write!(f, "HID receiver ingress failed: {error}"),
        }
    }
}

impl std::error::Error for HidReceiverError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Ingress(error) => Some(error),
        }
    }
}

impl From<io::Error> for HidReceiverError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<IngressError> for HidReceiverError {
    fn from(error: IngressError) -> Self {
        Self::Ingress(error)
    }
}

/// Runs each opened SlimeNRF receiver with fresh negotiation and tracker state.
#[derive(Debug)]
pub struct HidReceiverLoop {
    legacy_ingress: IngressPort,
    v3_ingress: IngressPort,
    empty_read_limit: Option<u8>,
}

impl HidReceiverLoop {
    /// Mints both HID ingress capabilities so negotiation determines the session origin.
    #[must_use]
    pub fn new(server: &RunningServer) -> Self {
        Self::from_ingress(server.mint_ingress(TransportOrigin::HidLegacy))
    }

    pub(super) fn from_ingress(legacy_ingress: IngressPort) -> Self {
        Self {
            v3_ingress: legacy_ingress.with_origin(TransportOrigin::HidV3),
            legacy_ingress,
            empty_read_limit: Some(REOPEN_EMPTY_READ_THRESHOLD),
        }
    }

    /// Overrides the consecutive-empty-read limit (`None` disables stall reopening).
    #[must_use]
    pub const fn with_empty_read_limit(mut self, empty_read_limit: Option<u8>) -> Self {
        self.empty_read_limit = empty_read_limit;
        self
    }

    /// Negotiates, reads until stopped or stalled, then drops the device and closes its session.
    ///
    /// A hardware owner can pass a freshly opened device to the same loop after
    /// [`HidReceiverExit::Reopen`] or a transport error. This timeout policy applies
    /// to receivers, not direct USB trackers which may legitimately go silent.
    ///
    /// # Errors
    ///
    /// Returns an error if device I/O fails or the engine closes ingress.
    pub fn run(
        &self,
        mut device: impl HidDeviceTransport,
        should_stop: impl FnMut() -> bool,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        let mut session = None;
        let result = self.read_device(&mut device, should_stop, &mut session);
        drop(device);
        if let Some((decoder, ingress)) = &session {
            let closed = ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: decoder.session(),
            });
            if result.is_ok() {
                closed?;
            }
        }
        result
    }

    fn read_device<'a>(
        &'a self,
        device: &mut impl HidDeviceTransport,
        mut should_stop: impl FnMut() -> bool,
        session: &mut Option<DecoderSession<'a>>,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        send_command(device, Command::ServerHello)?;
        let mut buf = [0; HID_REPORT_SIZE];
        let mut empty_reads: u8 = 0;
        while !should_stop() {
            let len = match device.read_report(&mut buf, READ_TIMEOUT) {
                Ok(len) => len,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    0
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
            if len == 0 {
                empty_reads = empty_reads.saturating_add(1);
                if self
                    .empty_read_limit
                    .is_some_and(|limit| empty_reads >= limit)
                {
                    return Ok(HidReceiverExit::Reopen);
                }
                continue;
            }
            let captured_at = self.legacy_ingress.now();
            empty_reads = 0;
            let report = buf.get(..len).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HID report exceeds the transport buffer",
                )
            })?;

            if session.is_none() {
                if ReportPackets::new(HidProtocolVersion::DetectingFirstReport, report).is_err() {
                    continue;
                }
                let is_v3 = report.get(1) == Some(&205);
                let ingress = if is_v3 {
                    &self.v3_ingress
                } else {
                    &self.legacy_ingress
                };
                let id = ingress.open_session()?;
                *session = Some((SlimeHidDecoder::new(id), ingress));
                if is_v3 {
                    send_command(device, Command::SendTrackersList)?;
                } else if let Some(serial) = device.serial_number() {
                    ingress.push_lifecycle(IngressEvent::DongleAttached {
                        session: id,
                        dongle: DongleId(serial.into()),
                        meta: with_usb_descriptors(
                            device,
                            DongleHardwareMeta {
                                protocol_version: Some(2),
                                ..Default::default()
                            },
                        ),
                    })?;
                }
            }
            let Some((decoder, ingress)) = session else {
                continue;
            };
            let mut result = Ok(());
            let _ = decoder.decode_report_bytes(report, captured_at, |event| {
                if result.is_ok() {
                    result = match event {
                        // `open_session` already submitted this before processing the report.
                        IngressEvent::SessionOpened { .. } => Ok(()),
                        IngressEvent::Sample { channel, sample } => {
                            match ingress.try_push_sample(channel, sample) {
                                Err(IngressError::QueueFull) => Ok(()),
                                other => other,
                            }
                        }
                        IngressEvent::DongleAttached {
                            session,
                            dongle,
                            meta,
                        } => ingress.push_lifecycle(IngressEvent::DongleAttached {
                            session,
                            dongle,
                            meta: with_usb_descriptors(device, meta),
                        }),
                        other => ingress.push_lifecycle(other),
                    };
                }
            });
            result?;
        }
        Ok(HidReceiverExit::Stopped)
    }
}

fn send_command(device: &mut impl HidDeviceTransport, command: Command) -> io::Result<()> {
    let report = command.encode();
    if device.write_report(&report)? != report.len() {
        return Err(io::Error::new(
            io::ErrorKind::WriteZero,
            "incomplete HID output report",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread;
    use std::time::Instant;

    use slimevr_domain::{HardwareTrackerId, TrackerIdentity, TrackerStatus};
    use slimevr_protocol::hid::SLIME_HID_SERVER_HELLO;

    use crate::HostOptions;

    struct MockDevice<'a, F> {
        writes: &'a mut Vec<Vec<u8>>,
        read: F,
    }

    impl<F> HidDeviceTransport for MockDevice<'_, F>
    where
        F: FnMut(&mut [u8; HID_REPORT_SIZE]) -> io::Result<usize>,
    {
        fn read_report(
            &mut self,
            buf: &mut [u8; HID_REPORT_SIZE],
            timeout: Duration,
        ) -> io::Result<usize> {
            assert_eq!(timeout, Duration::from_millis(100));
            (self.read)(buf)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes.push(buf.to_vec());
            Ok(buf.len())
        }

        fn serial_number(&self) -> Option<&str> {
            Some("test-receiver")
        }

        fn product_string(&self) -> Option<&str> {
            Some("USB Receiver")
        }
        fn manufacturer_string(&self) -> Option<&str> {
            Some("USB Vendor")
        }
    }

    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn test_server(name: &str) -> (TempDir, RunningServer) {
        let dir = TempDir(
            std::env::temp_dir().join(format!("slimevr-hid-{}-{name}", std::process::id())),
        );
        let server = RunningServer::start(HostOptions {
            config_dir: dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        (dir, server)
    }

    #[test]
    fn sends_hello_and_reopens_after_thirty_consecutive_empty_reads() {
        let (_dir, server) = test_server("reopen");
        let runtime = HidReceiverLoop::new(&server);
        let mut writes = Vec::new();
        let mut reads = 0;
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                reads += 1;
                // A nonempty report between two quiet periods resets the counter.
                if reads == 30 {
                    buf[..16].fill(254);
                    Ok(16)
                } else if reads % 2 == 0 {
                    Err(io::ErrorKind::TimedOut.into())
                } else {
                    Ok(0)
                }
            },
        };
        assert_eq!(
            runtime.run(device, || false).unwrap(),
            HidReceiverExit::Reopen
        );
        assert_eq!(reads, 60);
        assert_eq!(writes.len(), 1);
        assert_eq!(&writes[0][..5], &SLIME_HID_SERVER_HELLO);
        assert_eq!(writes[0].len(), HID_REPORT_SIZE);
        assert!(writes[0][5..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn direct_tracker_allows_silent_reads_without_reopening() {
        let (_dir, server) = test_server("direct-silent");
        let runtime = HidReceiverLoop::new(&server).with_empty_read_limit(None);
        let mut writes = Vec::new();
        let reads = std::cell::Cell::new(0_usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |_buf: &mut [u8; HID_REPORT_SIZE]| {
                let next = reads.get() + 1;
                reads.set(next);
                if next.is_multiple_of(2) {
                    Err(io::ErrorKind::TimedOut.into())
                } else {
                    Ok(0)
                }
            },
        };
        assert_eq!(
            runtime.run(device, || reads.get() >= 300).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(reads.get(), 300);
    }

    #[test]
    fn decodes_legacy_and_v3_reports_and_closes_each_ingress_session() {
        let (_dir, server) = test_server("reports");
        let runtime = HidReceiverLoop::new(&server);
        let mut legacy = [254; HID_REPORT_SIZE];
        legacy[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
        legacy[16..32].copy_from_slice(&[0, 4, 88, 100, 0, 1, 2, 0, 1, 0, 0, 0, 1, 2, 3, 39]);
        legacy[32..48].copy_from_slice(&[1, 4, 0, 0, 0, 0, 0, 0, 255, 127, 0, 0, 0, 0, 0, 0]);
        let v3 = [
            0, 205, 1, 12, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 4, 5, // dongle info
            9, 208, 3, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, // tracker registration
            10, 9, 3, 0, 0, 0, 0, 0, 0, 255, 127, // tracker rotation
            0, 205, 2, 5, b'R', b'e', b'l', b'a', b'y', // dongle model update
            11, 8, 3, 36, // RSSI
        ];
        let details = [
            12, 15, 3, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 0, 0, 0x7b, 0x0d, 1, 3, 4, 13, 17, 3, 0,
            16, 0, 0, 0, 0,
        ];
        let legacy_reports = [&legacy[..]];
        let v3_reports = [&v3[..], &details[..]];
        for (reports, expected_writes) in [(&legacy_reports[..], 1), (&v3_reports[..], 2)] {
            let next = std::cell::Cell::new(0);
            let mut writes = Vec::new();
            let device = MockDevice {
                writes: &mut writes,
                read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                    let report = reports[next.get()];
                    next.set(next.get() + 1);
                    buf[..report.len()].copy_from_slice(report);
                    Ok(report.len())
                },
            };
            assert_eq!(
                runtime.run(device, || next.get() == reports.len()).unwrap(),
                HidReceiverExit::Stopped
            );
            assert_eq!(writes.len(), expected_writes);
            assert_eq!(&writes[0][..5], &SLIME_HID_SERVER_HELLO);
            if expected_writes == 2 {
                assert_eq!(&writes[1], &Command::SendTrackersList.encode());
            }
        }

        let engine = server.handle();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let overview = engine.overview_snapshot();
            let expected = [
                (
                    TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                        wireless_addr: [6, 5, 4, 3, 2, 1],
                    }),
                    -39,
                ),
                (
                    TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                        hardware_id: [2, 3, 4, 5, 6, 7, 8, 9],
                    }),
                    -36,
                ),
            ];
            if expected.into_iter().all(|(id, rssi)| {
                overview.trackers.iter().any(|tracker| {
                    tracker.identity == id
                        && tracker.rssi_dbm == Some(rssi)
                        && tracker.status == TrackerStatus::Disconnected
                })
            }) {
                let legacy = overview
                    .dongles
                    .iter()
                    .find(|row| &*row.id.0 == "test-receiver")
                    .unwrap();
                assert_eq!(legacy.hardware.model.as_deref(), Some("USB Receiver"));
                assert_eq!(legacy.hardware.manufacturer.as_deref(), Some("USB Vendor"));
                let v3 = overview
                    .dongles
                    .iter()
                    .find(|row| &*row.id.0 == "0807060504030201")
                    .unwrap();
                assert_eq!(v3.hardware.model.as_deref(), Some("Relay"));
                assert_eq!(v3.hardware.manufacturer.as_deref(), Some("USB Vendor"));
                let tracker = overview
                    .trackers
                    .iter()
                    .find(|row| row.dongle_id.as_ref() == Some(&v3.id))
                    .unwrap();
                let meta = tracker.hardware.as_ref().unwrap();
                assert_eq!((meta.board_type, meta.mcu_type, meta.imu_type), (24, 9, 16));
                assert_eq!(&*meta.firmware, "1.3.4");
                assert_eq!(meta.firmware_date.as_deref(), Some("2026-11-27"));
                assert_eq!(meta.protocol_version, Some(3));
                break;
            }
            assert!(
                Instant::now() < deadline,
                "unexpected HID tracker overview: {overview:?}"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }
}
