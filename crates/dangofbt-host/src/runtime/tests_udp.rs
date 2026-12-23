use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{ActiveStatus, Bone, Command, TrackerStatus};
use dangofbt_host_core::HostOptions;
use dangofbt_protocol::udp;

use super::RunningServer;

fn unique_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("dangofbt_udp_{tag}_{}_{nanos}", std::process::id()))
}

fn send_frame(
    sock: &UdpSocket,
    dest: std::net::SocketAddr,
    packet_type: u32,
    seq: u64,
    payload: &[u8],
) {
    let mut frame = Vec::with_capacity(12 + payload.len());
    udp::encode_frame(packet_type, seq, payload, &mut frame);
    sock.send_to(&frame, dest).unwrap();
}

fn handshake_payload(proto: u32, firmware: &str, mac: [u8; 6]) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&1_u32.to_be_bytes()); // board
    payload.extend_from_slice(&1_u32.to_be_bytes()); // imu
    payload.extend_from_slice(&1_u32.to_be_bytes()); // mcu
    payload.extend_from_slice(&[0_u8; 12]); // legacy imu
    payload.extend_from_slice(&proto.to_be_bytes());
    payload.push(firmware.len() as u8);
    payload.extend_from_slice(firmware.as_bytes());
    payload.extend_from_slice(&mac);
    payload
}

#[test]
fn emits_udp_set_config_flag_when_desired_mag_state_differs() {
    let dir = unique_dir("mag");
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
    let server_addr = server.udp_local_addr();

    let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    tracker_socket
        .set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();

    // Allow device and register sensor 0 with has_mag=true, mag_enabled=false.
    let mac = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
    engine
        .submit_command(Command::AllowWifiDevice {
            mac_or_host: "AA:BB:CC:DD:EE:FF".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    send_frame(
        &tracker_socket,
        server_addr,
        3,
        1,
        &handshake_payload(20, "0.6.0", mac),
    );
    // SensorInfo: sensor=0, status=Ok(1), imu=1, config_flags=0b10 (has_mag=true, mag_enabled=false)
    send_frame(&tracker_socket, server_addr, 15, 2, &[0, 1, 1, 0, 0b10]);

    let deadline = Instant::now() + Duration::from_secs(2);
    while engine.overview_snapshot().trackers.is_empty() {
        assert!(Instant::now() < deadline, "UDP tracker did not register");
        std::thread::sleep(Duration::from_millis(5));
    }

    let mut buf = [0_u8; 256];
    while tracker_socket.recv(&mut buf).is_ok() {}

    let recv_config_flag = |sock: &UdpSocket, wait: Duration| -> Option<Vec<u8>> {
        let end = Instant::now() + wait;
        let mut rx = [0_u8; 256];
        while Instant::now() < end {
            if let Ok(len) = sock.recv(&mut rx)
                && len >= 12
                && rx[..4] == [0, 0, 0, 25]
            {
                return Some(rx[12..len].to_vec());
            }
        }
        None
    };

    // Enable global magnetometer -> listener emits SetConfigFlag (packet 25).
    engine
        .submit_command(Command::SetEngineSetting {
            key: "magnetometer".into(),
            json: "true".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    let payload = recv_config_flag(&tracker_socket, Duration::from_secs(2))
        .expect("expected UDP SetConfigFlag packet");
    assert_eq!(payload, vec![0, 0, 1, 1]);

    // AckConfigChange confirms mag_enabled=true and stops further SetConfigFlag sends.
    send_frame(&tracker_socket, server_addr, 24, 3, &[0, 0, 1]);
    // Drain any in-flight retry before confirming silence.
    std::thread::sleep(Duration::from_millis(60));
    while tracker_socket.recv(&mut buf).is_ok() {}
    assert!(
        recv_config_flag(&tracker_socket, Duration::from_millis(120)).is_none(),
        "unexpected SetConfigFlag after AckConfigChange"
    );

    // Master-off global magnetometer overrides per-tracker mag_enabled = Some(true).
    engine
        .submit_command(Command::SetTrackerMagnetometer {
            id: "udp:AA:BB:CC:DD:EE:FF:0".into(),
            enabled: true,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    engine
        .submit_command(Command::SetEngineSetting {
            key: "magnetometer".into(),
            json: "false".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    let payload = recv_config_flag(&tracker_socket, Duration::from_secs(2))
        .expect("expected SetConfigFlag disabling magnetometer when global_mag is false");
    assert_eq!(payload, vec![0, 0, 1, 0]);

    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bundled_handshake_and_sensor_error_keep_peer_and_sensor_registered() {
    let dir = unique_dir("bundle");
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: true,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();
    let server_addr = server.udp_local_addr();
    let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();

    // Bundle containing a Handshake (type 3) and SensorInfo Error (type 15).
    let hs_payload: &[u8] = &[
        0, 0, 0, 3, // type 3 = Handshake
        0, 0, 0, 1, // board
        0, 0, 0, 1, // imu
        0, 0, 0, 1, // mcu
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // legacy imu
        0, 0, 0, 20, // protocol_version
        3, b'0', b'.', b'6', // firmware
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, // mac
    ];
    let si_payload: &[u8] = &[
        0, 0, 0, 15, // type 15 = SensorInfo
        0,  // sensor 0
        2,  // SensorStatus::Error
        1,  // imu_type
        0, 0, // config_flags
        0, // completed_rest_calibration = false
    ];
    let mut bundle_bytes = Vec::new();
    for member in [hs_payload, si_payload] {
        bundle_bytes.extend_from_slice(&(member.len() as u16).to_be_bytes());
        bundle_bytes.extend_from_slice(member);
    }
    send_frame(&tracker_socket, server_addr, 100, 1, &bundle_bytes);

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let ov = engine.overview_snapshot();
        if ov.trackers.iter().any(|row| {
            row.status == TrackerStatus::Error
                && matches!(
                    &row.identity,
                    dangofbt_domain::TrackerIdentity::Persistent(id)
                        if id.to_string() == "udp:11:22:33:44:55:66:0"
                )
        }) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "bundled handshake + sensor error did not register tracker in Error state"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    assert!(engine.udp_peer_addrs().contains_key("11:22:33:44:55:66"));

    // First valid tracker_position (24 = LeftIndexProximal) sticks; invalid (255) and later (17) do not overwrite.
    for (seq, position) in [(2, 255), (3, 24), (4, 17)] {
        send_frame(
            &tracker_socket,
            server_addr,
            15,
            seq,
            &[0, 1, 1, 0, 0, 0, position],
        );
        std::thread::sleep(Duration::from_millis(10));
    }

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let ov = engine.overview_snapshot();
        if ov.trackers.iter().any(|row| {
            row.status == TrackerStatus::Active(ActiveStatus::Ok)
                && row.assigned_bone == Some(Bone::LeftIndexProximal)
        }) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "expected first valid firmware tracker_position (LeftIndexProximal) to stick: {:?}",
            ov.trackers
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn udp_sequence_gap_projects_packet_loss_into_tracker_diagnostics() {
    let dir = unique_dir("loss");
    let _ = std::fs::remove_dir_all(&dir);
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: true,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();
    let server_addr = server.udp_local_addr();
    let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    tracker_socket
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    // Handshake (protocol v8 auto-registers sensor 0).
    let mac = [0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
    send_frame(
        &tracker_socket,
        server_addr,
        3,
        1,
        &handshake_payload(8, "0.6", mac),
    );
    let mut ack = [0_u8; 64];
    let _ = tracker_socket.recv(&mut ack).expect("handshake reply");

    // Sequence 10 (first post-handshake packet -> 0 lost), then 15 (4 lost), then late 12 (0 lost).
    for seq in [10_u64, 15, 12] {
        send_frame(&tracker_socket, server_addr, 0, seq, &[]);
        std::thread::sleep(Duration::from_millis(5));
    }

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut observed = None;
    while Instant::now() < deadline {
        let overview = engine.overview_snapshot();
        if let Some(row) = overview.trackers.first()
            && row.total_packets_received == Some(3)
            && row.total_packets_lost == Some(4)
        {
            observed = Some((row.packet_loss_pct, row.packets_received, row.packets_lost));
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (loss_pct, win_rx, win_lost) = observed.expect("projected UDP packet loss");
    assert_eq!(win_rx, Some(3));
    assert_eq!(win_lost, Some(4));
    let expected = 4.0_f32 / 7.0_f32;
    assert!((loss_pct.unwrap() - expected).abs() < 1e-4);

    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn battery_rssi_and_heartbeat_merge_without_reemitting_temperature() {
    let dir = unique_dir("temp");
    let _ = std::fs::remove_dir_all(&dir);
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: true,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();
    let server_addr = server.udp_local_addr();
    let tracker_socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    tracker_socket
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let mac = [0x22, 0x33, 0x44, 0x55, 0x66, 0x78];
    send_frame(
        &tracker_socket,
        server_addr,
        3,
        1,
        &handshake_payload(8, "0.6", mac),
    );
    let mut ack = [0_u8; 64];
    let _ = tracker_socket.recv(&mut ack).expect("handshake reply");

    // First send Battery + SignalStrength + Heartbeat before any Temperature packet:
    // temperature must remain None (none of these packets fabricate or emit temp_c).
    let mut batt = Vec::with_capacity(8);
    batt.extend_from_slice(&4.0_f32.to_be_bytes());
    batt.extend_from_slice(&85.0_f32.to_be_bytes());
    send_frame(&tracker_socket, server_addr, 12, 2, &batt);
    send_frame(&tracker_socket, server_addr, 19, 3, &[0, (-50_i8) as u8]);
    send_frame(&tracker_socket, server_addr, 0, 4, &[]);

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let overview = engine.overview_snapshot();
        if let Some(row) = overview.trackers.first()
            && row.battery_pct.is_some_and(|p| (p - 0.85).abs() < 1e-3)
            && row.rssi_dbm == Some(-50)
        {
            assert_eq!(
                row.temp_c, None,
                "Battery/RSSI/Heartbeat must not emit temp_c"
            );
            break;
        }
        assert!(Instant::now() < deadline, "Battery/RSSI did not project");
        std::thread::sleep(Duration::from_millis(10));
    }

    // Now emit Temperature(29.5) followed by updated Battery + RSSI + Heartbeat and confirm merge.
    let mut temp = Vec::with_capacity(5);
    temp.push(0);
    temp.extend_from_slice(&29.5_f32.to_be_bytes());
    send_frame(&tracker_socket, server_addr, 20, 5, &temp);
    send_frame(&tracker_socket, server_addr, 19, 6, &[0, (-48_i8) as u8]);
    send_frame(&tracker_socket, server_addr, 0, 7, &[]);

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut matched = false;
    while Instant::now() < deadline {
        let overview = engine.overview_snapshot();
        if let Some(row) = overview.trackers.first()
            && row.temp_c == Some(29.5)
            && row.battery_pct.is_some_and(|p| (p - 0.85).abs() < 1e-3)
            && row.rssi_dbm == Some(-48)
        {
            matched = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(matched, "telemetry fields must merge across packets");

    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}
