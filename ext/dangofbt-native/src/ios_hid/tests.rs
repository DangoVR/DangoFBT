use super::*;
use dangofbt_domain::{HardwareTrackerId, TrackerIdentity, TrackerStatus};
use dangofbt_host::HostOptions;

struct Stub(&'static [u8]);

impl UserClient for Stub {
    fn call(&mut self, method: Method, input: &[u8], output: &mut [u8]) -> io::Result<usize> {
        match method {
            Method::Describe => {
                output[..self.0.len()].copy_from_slice(self.0);
                Ok(self.0.len())
            }
            Method::Read => {
                assert_eq!(input, 100u32.to_le_bytes());
                Ok(output.len() + 1)
            }
            Method::Write => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}

#[test]
fn descriptor_requires_the_version_and_supported_usb_ids() {
    for invalid in [
        &b"\x01\x09\x12\x90"[..],
        b"\x02\x09\x12\x90\x76",
        b"\x01\x08\x12\x90\x76",
        b"\x01\x09\x12\x91\x76",
        b"\x01\x09\x12\x90\x76\xff",
    ] {
        assert!(HidHandle::attach(Stub(invalid)).is_err());
    }
    let direct = HidHandle::attach(Stub(b"\x01\x09\x12\x92\x76ABC")).unwrap();
    assert!(direct.direct);
    assert_eq!(direct.usb_ids(), Some((0x1209, 0x7692)));
    assert_eq!(direct.serial_number(), Some("ABC"));
}

#[test]
fn first_eligible_service_depends_on_direct_tracker_setting() {
    let clients = || {
        [
            Ok(Stub(b"\x01\x09\x12\x92\x76DIRECT")),
            Ok(Stub(b"\x01\x09\x12\x90\x76RECEIVER")),
        ]
    };
    let selected = HidHandle::select(clients(), || false).unwrap().unwrap();
    assert_eq!(selected.serial_number(), Some("RECEIVER"));
    let selected = HidHandle::select(clients(), || true).unwrap().unwrap();
    assert_eq!(selected.serial_number(), Some("DIRECT"));
}

#[test]
fn unavailable_services_do_not_hide_a_live_receiver() {
    let clients = [
        Err(io::ErrorKind::NotConnected.into()),
        Ok(Stub(b"")),
        Ok(Stub(b"\x01\x09\x12\x90\x76LIVE")),
    ];
    let selected = HidHandle::select(clients, || false).unwrap().unwrap();
    assert_eq!(selected.serial_number(), Some("LIVE"));
}

#[test]
fn invalid_framing_and_transport_errors_never_look_like_success() {
    let mut device = HidHandle::attach(Stub(b"\x01\x09\x12\x90\x76")).unwrap();
    assert!(!device.direct);
    assert_eq!(device.usb_ids(), Some((0x1209, 0x7690)));
    assert_eq!(device.serial_number(), None);
    let mut buf = [0; HID_REPORT_SIZE];
    let err = device
        .read_report(&mut buf, Duration::from_millis(100))
        .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    for valid in [&buf[..], &[1; HID_REPORT_SIZE][..]] {
        assert_eq!(
            device.write_report(valid).unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
    }
    for bad in [&buf[1..], &[0; HID_REPORT_SIZE + 1][..]] {
        assert_eq!(
            device.write_report(bad).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
}

#[test]
fn simulator_negotiates_v3_and_closes_the_tracker_session_on_stop() {
    let dir = std::env::temp_dir().join(format!("dangofbt-ipad-hid-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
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
    let engine = server.handle();
    let wait_for = |active: bool| {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let overview = engine.overview_snapshot();
            let identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [2, 3, 4, 5, 6, 7, 8, 9],
            });
            if overview.trackers.iter().any(|row| {
                row.identity == identity
                    && if active {
                        row.status.active().is_some()
                    } else {
                        row.status == TrackerStatus::Disconnected
                    }
            }) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "tracker active={active}, logs: {:?}",
                engine.logs()
            );
            thread::sleep(Duration::from_millis(10));
        }
    };
    let worker = Worker::spawn(&server, || Ok([Ok(simulator::Receiver::default())])).unwrap();
    wait_for(true);
    assert!(engine.overview_snapshot().dongles.iter().any(|row| {
        row.hardware.model.as_deref() == Some("SIM-HID") && row.hardware.protocol_version == Some(3)
    }));
    drop(worker);
    wait_for(false);
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
