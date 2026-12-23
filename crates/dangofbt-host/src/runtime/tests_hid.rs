use std::io;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity, TrackerStatus};
use dangofbt_host_core::HostOptions;
use dangofbt_protocol::hid::{Command, HID_REPORT_SIZE};
use dangofbt_transport_slimenrf::{HidDeviceTransport, HidReceiverExit, HidReceiverLoop};

use super::RunningServer;

struct MockDevice<'a, F> {
    writes: &'a mut Vec<Vec<u8>>,
    read: F,
}

impl<F: FnMut(&mut [u8; HID_REPORT_SIZE]) -> io::Result<usize>> HidDeviceTransport
    for MockDevice<'_, F>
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

    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some((0x1209, 0x7690))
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

fn assert_hello_dongle(report: &[u8], expected_seq: u8, expected_send_all: bool) {
    assert_eq!(report.len(), HID_REPORT_SIZE);
    assert_eq!(report[0], expected_seq);
    assert_eq!(report[1], 204);
    assert_eq!(report[2], 3);
    assert_eq!(report[3], u8::from(expected_send_all));
    assert!(report[12..].iter().all(|&b| b == 0));
}

#[test]
fn decodes_legacy_and_v3_reports_and_closes_each_ingress_session() {
    let dir =
        TempDir(std::env::temp_dir().join(format!("dangofbt-hid-{}-reports", std::process::id())));
    let server = RunningServer::start(HostOptions {
        config_dir: dir.0.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();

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
        12, 15, 3, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 0, 0, 0x7b, 0x0d, 1, 3, 4,
        1, // DeviceInfo (22B)
        13, 17, 3, 0, 16, 0, 0, 0, 0, 0, 0, // SensorInfo (11B)
    ];

    // 1. Legacy run: deliver legacy report then wait for 1s negotiation grace to confirm & replay.
    {
        let started = Instant::now();
        let sent = std::cell::Cell::new(false);
        let confirmed = std::cell::Cell::new(false);
        let mut writes = Vec::new();
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                if !sent.replace(true) {
                    buf[..legacy.len()].copy_from_slice(&legacy);
                    Ok(legacy.len())
                } else {
                    if started.elapsed() >= Duration::from_millis(1_100) {
                        confirmed.set(true);
                    } else {
                        thread::sleep(Duration::from_millis(60));
                    }
                    Ok(0)
                }
            },
        };
        assert_eq!(
            runtime.run(device, || confirmed.get()).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_hello_dongle(&writes[0], 0, true);
        #[cfg(feature = "transport-slimenrf-legacy-ext")]
        assert!(
            writes.iter().any(
                |w| w.as_slice() == Command::query_tracker_events(1).encode()
                    || w[..2] == [0xf2, 0x01]
            ),
            "expected legacy tracker-events probe after fallback: {writes:?}"
        );
    }

    // 2. V3 run: v3 confirms immediately on the first report and never registers legacy firmware routes.
    {
        let v3_reports = [&v3[..], &details[..]];
        let next = std::cell::Cell::new(0);
        let mut writes = Vec::new();
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                if next.get() != 0 {
                    assert!(!server.handle().supports_hid_firmware("test-receiver"));
                }
                let report = v3_reports[next.get()];
                next.set(next.get() + 1);
                buf[..report.len()].copy_from_slice(report);
                Ok(report.len())
            },
        };
        assert_eq!(
            runtime
                .run(device, || next.get() == v3_reports.len())
                .unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(writes.len(), 2);
        assert_hello_dongle(&writes[0], 0, true);
        assert_eq!(&writes[1], &Command::SendTrackersList { seq: 1 }.encode());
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
    server.shutdown().unwrap();
}
