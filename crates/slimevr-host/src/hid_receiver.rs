//! Per-connection SlimeNRF HID receiver negotiation, polling, and engine ingress.

use std::fmt;
use std::io;
use std::time::Duration;

use slimevr_domain::{DongleId, IngressEvent, TransportOrigin};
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
        }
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
        let mut empty_reads = 0;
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
                empty_reads += 1;
                if empty_reads == REOPEN_EMPTY_READ_THRESHOLD {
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
                        firmware: "".into(),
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
            11, 8, 3, 36, // RSSI
        ];
        for (report, expected_writes) in [(&legacy[..], 1), (&v3[..], 2)] {
            let mut writes = Vec::new();
            let device = MockDevice {
                writes: &mut writes,
                read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                    buf[..report.len()].copy_from_slice(report);
                    Ok(report.len())
                },
            };
            let mut did_read = false;
            assert_eq!(
                runtime
                    .run(device, || std::mem::replace(&mut did_read, true))
                    .unwrap(),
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
            let overview = engine.latest_overview();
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
