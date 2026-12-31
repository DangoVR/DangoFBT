use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    Bone, ChannelIndex, Command, CommandError, CommandReceipt, HardwareTrackerId, IngressEvent,
    LiveChannel, Point, PoseTime, RawRotation, RawSample, ResetKind, Revision, TrackerHardwareMeta,
    TrackerIdentity, TransportOrigin, Vector,
};
use dangofbt_host::{
    HostOptions, IngressError, OverviewCadence, RunningServer, TelemetrySample, TelemetryTopic,
    TopologyUpdate, WIFI_DISCOVERY_WINDOW,
};
use dangofbt_protocol::ipc::DESKTOP_IPC_MAX_FRAME_BYTES;
use dangofbt_protocol::osc::{self, OscArg, OscMessage, OscPacket, oscquery, vrchat};
use dangofbt_protocol::solarxr::{
    self, ResetStatus, ResetType, Response, RpcResponse, WireVersion,
};
use dangofbt_protocol::udp::{self, Packet};
use dangofbt_protocol::vmc::{UnityBone, VmcFrame, VmcMessage, VmcTransform};
use dangofbt_state::{ConfigStore, DevicesConfig, PersistentSnapshot};

const TIMEOUT: Duration = Duration::from_millis(750);
static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        loop {
            let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("dangofbt-host-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("cannot create {}: {error}", path.display()),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn options(&self) -> HostOptions {
        HostOptions {
            config_dir: self.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove host test configuration");
    }
}

fn run_in_isolated_ipc_dir(test: &str) -> bool {
    const CHILD: &str = "DANGOFBT_HOST_IPC_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let dir = TempDir::new();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .env("DANGOFBT_SOCKET_DIR", dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed;"),
        "{test} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    true
}

fn eventually<T>(description: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {description}"
        );
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn tracker_telemetry_survives_disconnect_but_not_unpairing_or_slot_reuse() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let ingress = server.mint_ingress(TransportOrigin::Udp);
    let register = |reliable_reference| {
        let channel = LiveChannel {
            session: ingress.open_session().unwrap(),
            channel: ChannelIndex(0),
        };
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                    device_mac_or_host: "aa:bb:cc:dd:ee:ff".into(),
                    sensor_index: 0,
                }),
                meta: TrackerHardwareMeta {
                    reliable_reference,
                    ..Default::default()
                },
            })
            .unwrap();
        channel
    };
    let has_samples = |topic| {
        let mut samples = Vec::new();
        engine.read_telemetry_ring(&topic, &mut 0, &mut samples);
        !samples.is_empty()
    };
    let sample = |channel| {
        let at = ingress.now();
        ingress
            .try_push_sample(
                channel,
                RawSample {
                    captured_at: at,
                    pose_time: PoseTime(at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
        eventually("tracker IMU history", || {
            let key = engine.overview_snapshot().trackers.first()?.key;
            has_samples(TelemetryTopic::TrackerImu(key)).then_some(key)
        })
    };
    let unpair = |channel| {
        ingress
            .push_lifecycle(IngressEvent::TrackerUnpaired { channel })
            .unwrap();
        eventually("tracker removal", || {
            engine.overview_snapshot().trackers.is_empty().then_some(())
        });
    };

    let console = TelemetryTopic::SerialConsole("device".into());
    ingress.publish_telemetry(
        console.clone(),
        TelemetrySample::Line {
            t_ms: 0.0,
            text: "connected".into(),
        },
    );
    let channel = register(true);
    let old = sample(channel);
    assert!(!has_samples(TelemetryTopic::TrackerRadio(old)));
    ingress
        .push_lifecycle(IngressEvent::SessionClosed {
            session: channel.session,
        })
        .unwrap();
    eventually("offline tracker", || {
        let overview = engine.overview_snapshot();
        let row = overview.trackers.first()?;
        (row.key == old && row.status == dangofbt_domain::TrackerStatus::Disconnected).then_some(())
    });
    assert!(has_samples(TelemetryTopic::TrackerImu(old)));
    unpair(register(true));
    assert!(!has_samples(TelemetryTopic::TrackerImu(old)));

    let channel = register(false);
    let new = sample(channel);
    assert_eq!(old.slot, new.slot);
    assert_ne!(old.generation, new.generation);
    eventually("radio history", || {
        has_samples(TelemetryTopic::TrackerRadio(new)).then_some(())
    });
    assert!(!has_samples(TelemetryTopic::TrackerImu(old)));
    unpair(channel);
    assert!(!has_samples(TelemetryTopic::TrackerImu(new)));
    assert!(!has_samples(TelemetryTopic::TrackerRadio(new)));
    assert!(has_samples(console));
    server.shutdown().unwrap();
}

#[test]
fn applies_tracking_commands_publishes_pose_and_flushes_on_shutdown() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let mut overview = engine.subscribe_overview(OverviewCadence::Fast);
    assert!(overview.poll().unwrap().trackers_upserted.is_empty());
    let (initial_topology, mut topology) = engine.subscribe_topology();
    assert!(initial_topology.driver_trackers.is_empty());

    let latest_sequence = || engine.with_latest_pose(|pose| pose.map(|pose| pose.sequence));
    eventually("an initial pose", latest_sequence);
    let ingress = server.mint_ingress(TransportOrigin::Driver);
    let channel = LiveChannel {
        session: ingress.open_session().unwrap(),
        channel: ChannelIndex(0),
    };
    let id = HardwareTrackerId::Driver {
        hardware_id: "loopback-tracker".into(),
    };
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(id.clone()),
            meta: TrackerHardwareMeta {
                imu_type: 0,
                board_type: 0,
                mcu_type: 0,
                firmware: "test".into(),
                intended_role: None,
                reliable_reference: true,
                has_mag: false,
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
    let at = ingress.now();
    ingress
        .try_push_sample(
            channel,
            RawSample {
                captured_at: at,
                pose_time: PoseTime(at.0),
                rotation: Some(RawRotation::from_wire_xyzw([
                    0.0,
                    0.0,
                    0.15_f32.sin(),
                    0.15_f32.cos(),
                ])),
                position: Some(Point::new(0.35, 1.55, -0.2)),
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();
    let tracker = eventually("tracker overview", || {
        overview
            .poll()?
            .trackers_upserted
            .first()
            .map(|row| row.key)
    });
    let assign = engine
        .submit_command(Command::AssignTracker {
            tracker,
            epoch: engine.latest_overview().profile_epoch,
            bone: Some(Bone::Head),
        })
        .unwrap();
    let CommandReceipt::Applied { accepted_rev } = assign.wait_blocking().unwrap() else {
        panic!("assignment was not applied");
    };
    assert!(matches!(
        engine
            .submit_command(Command::Reset(ResetKind::Full))
            .unwrap()
            .wait_blocking(),
        Ok(CommandReceipt::Applied { .. })
    ));

    let assigned = eventually("assigned topology", || match topology.poll()? {
        TopologyUpdate::Transition(next) if next.active_routes[Bone::Head.index()] == 1 => {
            Some(next)
        }
        _ => None,
    });
    let path = dir.path().join("session.bvh");
    assert!(matches!(
        engine
            .submit_command(Command::StartBvhRecording { path: path.clone() })
            .unwrap()
            .wait_blocking(),
        Ok(CommandReceipt::Applied { .. })
    ));
    // Opening the file can take longer than the sampling window. Start timing
    // from a pose published after the recorder acknowledged the start command.
    let at_start = eventually("pose at recording start", latest_sequence);
    let first_time = eventually("updated head pose", || {
        engine.with_latest_pose(|pose| {
            let pose = pose?;
            let [x, _, _] = pose.head_position?.0;
            (pose.sequence > at_start
                && pose.topology_revision >= assigned.topology_revision
                && (x - 0.35).abs() < 0.01)
                .then_some(pose.solved_at)
        })
    });
    eventually("BVH frames", || {
        engine.with_latest_pose(|pose| {
            pose?
                .solved_at
                .0
                .checked_since(first_time.0)
                .is_some_and(|dt| dt >= Duration::from_millis(20))
                .then_some(())
        })
    });
    assert!(matches!(
        engine
            .submit_command(Command::StopBvhRecording)
            .unwrap()
            .wait_blocking(),
        Ok(CommandReceipt::Applied { .. })
    ));
    let pause = engine
        .submit_command(Command::SetPauseTracking(true))
        .unwrap();
    server.shutdown().unwrap();
    assert!(matches!(
        pause.wait_blocking(),
        Ok(CommandReceipt::Applied { .. })
    ));

    assert!(matches!(
        engine.submit_command(Command::Reset(ResetKind::Full)),
        Err(CommandError::ShuttingDown)
    ));
    assert_eq!(ingress.open_session(), Err(IngressError::Closed));
    assert!(engine.latest_overview().durable_revision >= accepted_rev);
    let persisted = ConfigStore::new(dir.path()).load().unwrap();
    assert_eq!(
        persisted.devices().tracker(&id).unwrap().body_part,
        Some(Bone::Head)
    );
    let bvh = fs::read_to_string(path).unwrap();
    let count: usize = bvh
        .lines()
        .find_map(|line| line.strip_prefix("Frames:"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(count >= 3, "recording only contains {count} frames");
}

#[test]
fn edits_settings_and_profiles_without_racing_the_debounced_save() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let submit = |cmd| engine.submit(cmd).unwrap().wait_blocking();
    let store = ConfigStore::new(dir.path());
    let setting = |json: &str| Command::SetEngineSetting {
        key: "smoothingStrength".into(),
        json: json.into(),
    };
    let create = |user, name: &str| Command::CreateProfile {
        user,
        name: name.into(),
    };
    let delete = |user, name: &str| Command::DeleteProfile {
        user,
        name: name.into(),
    };
    let mute = |step: &str, muted| Command::SetChecklistMuted {
        step: step.into(),
        muted,
    };

    assert!(matches!(
        submit(setting("0.7")),
        Ok(CommandReceipt::Applied { .. })
    ));
    assert!(matches!(
        submit(setting("0.7")),
        Ok(CommandReceipt::Unchanged { .. })
    ));
    assert!(submit(setting("false")).is_err());
    assert!(submit(mute("FULL_RESET", true)).is_err());
    assert!(submit(mute("UNASSIGNED_HMD", true)).is_ok());
    assert!(
        engine
            .persistent_snapshot()
            .settings()
            .checklist_step_muted("UNASSIGNED_HMD")
    );
    assert!(submit(mute("UNASSIGNED_HMD", false)).is_ok());
    assert!(
        !engine
            .persistent_snapshot()
            .settings()
            .checklist_step_muted("UNASSIGNED_HMD")
    );
    assert!(submit(create(false, "../invalid")).is_err());
    assert!(submit(create(false, "alternate")).is_ok());
    assert!(
        store
            .list_settings_profiles()
            .iter()
            .any(|name| name == "alternate")
    );
    assert!(submit(create(false, "alternate")).is_err());
    assert!(submit(Command::SwitchSettingsProfile("alternate".into())).is_ok());
    assert_eq!(
        engine
            .persistent_snapshot()
            .settings()
            .skeleton_ratio("smoothingStrength"),
        0.15
    );
    assert!(submit(delete(false, "alternate")).is_err());
    assert!(submit(setting("0.42")).is_ok());
    assert!(submit(Command::SwitchSettingsProfile("default".into())).is_ok());
    assert_eq!(
        engine
            .persistent_snapshot()
            .settings()
            .skeleton_ratio("smoothingStrength"),
        0.7
    );
    assert!(submit(delete(false, "alternate")).is_ok());
    assert!(
        !store
            .list_settings_profiles()
            .iter()
            .any(|name| name == "alternate")
    );
    assert!(submit(Command::SwitchSettingsProfile("alternate".into())).is_err());
    assert!(submit(create(false, "alternate")).is_ok());
    assert!(submit(Command::SwitchSettingsProfile("alternate".into())).is_ok());
    assert_eq!(
        engine
            .persistent_snapshot()
            .settings()
            .skeleton_ratio("smoothingStrength"),
        0.15
    );
    assert!(submit(create(true, "alternate")).is_ok());
    assert!(submit(Command::SwitchUserProfile("alternate".into())).is_ok());
    assert!(submit(Command::SwitchUserProfile("default".into())).is_ok());
    assert!(submit(delete(true, "alternate")).is_ok());
    server.shutdown().unwrap();
    let saved = store.load().unwrap();
    assert_eq!(saved.global().selected_settings_profile, "alternate");
    assert_eq!(saved.global().selected_user_profile, "default");
    assert!(!dir.path().join("user/alternate.json").exists());
}

#[test]
fn registers_wifi_tracker_and_replies_on_the_bound_udp_port() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let port = server.udp_local_addr().port();
    assert_ne!(port, 0);
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket.connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let mut payload = vec![0; 28];
    payload[3] = 3; // NODEMCU
    payload[7] = 8; // board-level IMU fallback
    payload[11] = 1;
    payload[27] = 24;
    payload.extend_from_slice(b"\x04test");
    payload.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
    let mut packet = Vec::new();
    udp::encode_frame(3, 0, &payload, &mut packet);
    socket.send(&packet).unwrap();
    let mut reply = [0; 64];
    let count = socket.recv(&mut reply).unwrap();
    assert_eq!(&reply[..count], b"\x03Hey OVR =D 5");

    packet.clear();
    let rotation = [0.0_f32, 0.0, 0.0, 1.0].map(f32::to_be_bytes).concat();
    udp::encode_frame(1, 1, &rotation, &mut packet);
    socket.send(&packet).unwrap();
    packet.clear();
    udp::encode_frame(0, 2, &[], &mut packet);
    socket.send(&packet).unwrap();
    let count = socket.recv(&mut reply).unwrap();
    assert_eq!(
        udp::decode(&reply[..count]).unwrap().packet,
        Packet::Heartbeat
    );
    packet.clear();
    udp::encode_frame(10, 3, &1234_u32.to_be_bytes(), &mut packet);
    socket.send(&packet).unwrap();
    let count = socket.recv(&mut reply).unwrap();
    assert_eq!(
        udp::decode(&reply[..count]).unwrap().packet,
        Packet::PingPong(1234)
    );

    // Sensor-specific IMU info can arrive after the first motion packet opened this channel.
    packet.clear();
    udp::encode_frame(15, 4, &[0, 1, 11], &mut packet);
    socket.send(&packet).unwrap();
    let engine = server.handle();
    eventually("UDP sensor in overview", || {
        engine.latest_overview().trackers.iter().any(|row| {
            matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::Udp { device_mac_or_host, sensor_index: 0 }) if device_mac_or_host.as_ref() == "01:02:03:04:05:06")
                && row.hardware.as_ref().is_some_and(|meta| {
                    (meta.board_type, meta.mcu_type, meta.imu_type) == (3, 1, 11)
                        && meta.protocol_version == Some(24) && &*meta.firmware == "test"
                })
        }).then_some(())
    });
    server.shutdown().unwrap();
    UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).expect("UDP listener released its port");
}

#[test]
fn strict_wifi_pairing_discovery_uses_temporary_windows_and_known_devices() {
    let dir = TempDir::new();
    let mut devices = DevicesConfig::default();
    devices.allow_udp_device("01:23:45:67:89:AB");
    devices.set_assignment(&"udp:01:23:45:67:89:ac:1".parse().unwrap(), Some(Bone::Hip));
    devices.set_assignment(
        &"udp:01:23:45:67:89:ab:17".parse().unwrap(),
        Some(Bone::LeftFoot),
    );
    ConfigStore::new(dir.path())
        .save(&PersistentSnapshot::from_profiles(
            Revision(0),
            Default::default(),
            Default::default(),
            Default::default(),
            devices,
        ))
        .unwrap();
    let server = RunningServer::start(HostOptions {
        auto_allow_unknown_udp: false,
        ..dir.options()
    })
    .unwrap();
    let engine = server.handle();
    let connect = || {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        socket
            .connect((Ipv4Addr::LOCALHOST, server.udp_local_addr().port()))
            .unwrap();
        socket.set_read_timeout(Some(TIMEOUT)).unwrap();
        socket
    };
    let send = |socket: &UdpSocket, last: u8| {
        let mut payload = [0; 35];
        payload[27] = 8; // Older Wi-Fi protocol registers sensor zero in the handshake.
        payload[29..].copy_from_slice(&[0x01, 0x23, 0x45, 0x67, 0x89, last]);
        let mut packet = Vec::new();
        udp::encode_frame(3, 0, &payload, &mut packet);
        socket.send(&packet).unwrap();
    };
    let accept = |socket: &UdpSocket, last| {
        send(socket, last);
        let mut response = [0; 64];
        loop {
            let len = socket.recv(&mut response).unwrap();
            if len >= 4 && response[..4] == 10u32.to_be_bytes() {
                // Skip periodic server PingPong probes queued on long-lived sockets.
                continue;
            }
            assert_eq!(&response[..len], b"\x03Hey OVR =D 5");
            break;
        }
    };
    let mut cursor = 0;
    let mut check_denied = |socket: &UdpSocket, last| {
        send(socket, last);
        let remote = socket.local_addr().unwrap();
        let mut samples = Vec::new();
        eventually("Wi-Fi discovery event", || {
            engine.read_telemetry_ring(&TelemetryTopic::WifiDiscovery, &mut cursor, &mut samples);
            samples
                .iter()
                .any(|sample| {
                    matches!(
                        sample,
                        TelemetrySample::WifiDeviceDiscovered { mac: Some(mac), remote: source, .. }
                        if *mac == [0x01, 0x23, 0x45, 0x67, 0x89, last] && *source == remote
                    )
                })
                .then_some(())
        });
        socket.set_nonblocking(true).unwrap();
        assert_eq!(
            socket.recv(&mut [0; 64]).unwrap_err().kind(),
            io::ErrorKind::WouldBlock,
        );
        socket.set_nonblocking(false).unwrap();
        let id = format!("01:23:45:67:89:{last:02X}");
        assert!(!engine.latest_overview().trackers.iter().any(|row| {
            matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host, ..
            }) if device_mac_or_host.as_ref() == id)
        }));
    };

    accept(&connect(), 0xab);
    accept(&connect(), 0xac);
    engine
        .submit(Command::ForgetWifiDevice {
            mac_or_host: "01:23:45:67:89:ab".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    let saved = engine.persistent_snapshot();
    assert!(
        !saved
            .devices()
            .allowed_udp_devices
            .contains("01:23:45:67:89:AB")
    );
    assert!(
        !saved
            .devices()
            .trackers
            .contains_key("udp:01:23:45:67:89:ab:17")
    );
    assert!(
        saved
            .devices()
            .trackers
            .contains_key("udp:01:23:45:67:89:ac:1")
    );
    eventually("forgotten live Wi-Fi row", || {
        (!engine.latest_overview().trackers.iter().any(|row| {
            matches!(&row.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::Udp { device_mac_or_host, .. })
                    if device_mac_or_host.eq_ignore_ascii_case("01:23:45:67:89:AB")
            )
        }))
        .then_some(())
    });
    check_denied(&connect(), 0xab);
    let specific = connect();
    let wildcard = connect();
    check_denied(&specific, 0xad);
    engine
        .allow_wifi_device(Some("01:23:45:67:89:ad"), WIFI_DISCOVERY_WINDOW)
        .unwrap();
    accept(&specific, 0xad);
    check_denied(&wildcard, 0xae);
    engine
        .allow_wifi_device(None, WIFI_DISCOVERY_WINDOW)
        .unwrap();
    accept(&wildcard, 0xae);
    eventually("paired Wi-Fi sensor in overview", || {
        engine
            .latest_overview()
            .trackers
            .iter()
            .any(|row| {
                matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host, sensor_index: 0
            }) if device_mac_or_host.as_ref() == "01:23:45:67:89:AE")
            })
            .then_some(())
    });
    engine
        .allow_wifi_device(Some("01:23:45:67:89:AF"), Duration::MAX)
        .unwrap();
    thread::sleep(WIFI_DISCOVERY_WINDOW);
    let expired = connect();
    check_denied(&expired, 0xaf);
    accept(&specific, 0xad); // Established devices still re-handshake after the window.
    engine
        .submit(Command::AllowWifiDevice {
            mac_or_host: "01:23:45:67:89:AF".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    accept(&expired, 0xaf);
    server.shutdown().unwrap();
}

// Generated with Google's FlatBufferBuilder using the 77cabf5 and 00c38a6 layouts.
const HEARTBEAT_REWRITE: &str = "0c0000000800080000000400080000000400000001000000100000000c001000040000000b000c000c0000001100000000000001080000000400040004000000";
#[cfg(any(unix, windows))]
const HEARTBEAT_LEGACY: &str = "0c00000008000800000004000800000004000000010000001000000000000a00100004000b000c000a0000001100000000000001080000000400040004000000";
const RESET_REWRITE: &str = "0c0000000800080000000400080000000400000001000000100000000c001200040000000b000c000c0000002a000000000000030c00000000000600080007000600000000000001";
const RESET_LEGACY: &str = "0c00000008000800000004000800000004000000010000001000000000000a00120004000b000c000a0000002a000000000000030c00000000000600080007000600000000000001";
const POLL_FEED: &str = "0c00000000000600080004000600000004000000010000000c00000008000c00070008000800000000000001080000000400040004000000";

fn wire_fixture(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn seed_solarxr_tracker(server: &RunningServer) {
    let engine = server.handle();
    let ingress = server.mint_ingress(TransportOrigin::Driver);
    let channel = LiveChannel {
        session: ingress.open_session().unwrap(),
        channel: ChannelIndex(0),
    };
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "solarxr-head".into(),
            }),
            meta: TrackerHardwareMeta {
                imu_type: 0,
                board_type: 0,
                mcu_type: 0,
                firmware: "test".into(),
                intended_role: None,
                reliable_reference: true,
                has_mag: false,
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
    let at = ingress.now();
    ingress
        .try_push_sample(
            channel,
            RawSample {
                captured_at: at,
                pose_time: PoseTime(at.0),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(Point::new(0.35, 1.55, -0.2)),
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();
    let tracker = eventually("SolarXR tracker registration", || {
        engine.latest_overview().trackers.first().map(|row| row.key)
    });
    engine
        .submit_command(Command::AssignTracker {
            tracker,
            epoch: engine.latest_overview().profile_epoch,
            bone: Some(Bone::Head),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    eventually("assigned tracker pose", || {
        engine.with_latest_pose(|pose| {
            let pos = pose?.head_position?;
            ((pos.0[0] - 0.35).abs() < 1e-3
                && (pos.0[1] - 1.55).abs() < 1e-3
                && (pos.0[2] + 0.2).abs() < 1e-3)
                .then_some(pos)
        })
    });
}

fn assert_heartbeat(payload: &[u8], version: WireVersion) {
    assert_eq!(
        solarxr::decode_responses(payload, version).unwrap().rpc,
        [RpcResponse {
            reply_to: Some(17),
            message: Response::Heartbeat
        }]
    );
}

fn assert_reset_and_feed(
    server: &RunningServer,
    version: WireVersion,
    mut exchange: impl FnMut(&[u8]) -> Vec<u8>,
) {
    let engine = server.handle();
    let before = engine.latest_overview().applied_revision;
    let request = match version {
        WireVersion::Rewrite => RESET_REWRITE,
        WireVersion::Legacy => RESET_LEGACY,
    };
    let response = exchange(&wire_fixture(request));
    assert_eq!(
        solarxr::decode_responses(&response, version).unwrap().rpc,
        [RpcResponse {
            reply_to: Some(42),
            message: Response::Reset {
                kind: ResetType::Full,
                status: ResetStatus::Finished,
                body_parts: &[],
            },
        }]
    );
    eventually("reset reaching the tracking engine", || {
        (engine.latest_overview().applied_revision > before).then_some(())
    });

    let response = exchange(&wire_fixture(POLL_FEED));
    let bundle = solarxr::decode_responses(&response, version).unwrap();
    let [feed] = bundle.feeds.as_slice() else {
        panic!("poll should produce one feed: {bundle:?}");
    };
    assert_eq!(feed.index, 0);
    let [tracker] = feed.trackers.as_slice() else {
        panic!(
            "feed should contain the ingress tracker: {:?}",
            feed.trackers
        );
    };
    assert_eq!(tracker.name, "driver:solarxr-head");
    assert_eq!(tracker.status, 2);
    assert_eq!(tracker.assigned_bone, Some(Bone::Head));
    let head = feed
        .bones
        .iter()
        .find(|bone| bone.bone == Bone::Head)
        .unwrap();
    assert_eq!(head.head, tracker.position);
    assert_eq!(head.rotation, tracker.adjusted_rotation);
    let position = head.head.unwrap();
    assert!(position[1] > 1.0, "head should track the positional input");
    assert!(
        head.rotation
            .unwrap()
            .iter()
            .any(|component| *component != 0.0)
    );
    assert_eq!(head.tail.is_some(), version == WireVersion::Rewrite);
}

#[cfg(any(unix, windows))]
fn connect_ipc(path: &Path) -> impl Read + Write {
    #[cfg(unix)]
    {
        let client = std::os::unix::net::UnixStream::connect(path).unwrap();
        client.set_read_timeout(Some(TIMEOUT)).unwrap();
        client.set_write_timeout(Some(TIMEOUT)).unwrap();
        client
    }
    #[cfg(windows)]
    {
        let client = dangofbt_host::connect_desktop_ipc(path).unwrap();
        client.set_timeout(TIMEOUT).unwrap();
        client
    }
}

#[cfg(any(unix, windows))]
fn read_bundle(client: &mut impl Read) -> Vec<u8> {
    let mut len = [0; 4];
    client.read_exact(&mut len).unwrap();
    let len = u32::from_le_bytes(len) as usize;
    assert!((4..=DESKTOP_IPC_MAX_FRAME_BYTES).contains(&len));
    let mut payload = vec![0; len - 4];
    client.read_exact(&mut payload).unwrap();
    payload
}

#[cfg(any(unix, windows))]
#[test]
fn desktop_ipc_dispatches_solarxr_and_closes_oversized_streams() {
    use dangofbt_protocol::ipc;

    fn assert_closed(client: &mut impl Read, reason: &str) {
        match client.read(&mut [0]) {
            Ok(0) => {}
            #[cfg(windows)]
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
            result => panic!("{reason}: {result:?}"),
        }
    }

    if run_in_isolated_ipc_dir("desktop_ipc_dispatches_solarxr_and_closes_oversized_streams") {
        return;
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let path = server.ipc_path().unwrap().to_owned();
    assert_eq!(path, dangofbt_host::desktop_ipc_socket_path(dir.path()));
    let connect = || connect_ipc(&path);

    // 1. Legacy SolarXR RPC + DataFeed + oversized frame protection.
    seed_solarxr_tracker(&server);
    let mut client = connect();
    let announce = solarxr::decode_driver_messages(&read_bundle(&mut client)).unwrap();
    assert_eq!(
        announce,
        [solarxr::DecodedDriverOutgoing {
            reply_to: None,
            message: solarxr::DecodedDriverMessage::HandshakeAvailable,
        }]
    );
    let mut frames = Vec::new();
    ipc::encode(b"SlimeVR", &mut frames).unwrap();
    ipc::encode(&[], &mut frames).unwrap();
    ipc::encode(
        &vec![0xab; ipc::DESKTOP_IPC_MAX_FRAME_BYTES - 4],
        &mut frames,
    )
    .unwrap();
    ipc::encode(&wire_fixture(HEARTBEAT_LEGACY), &mut frames).unwrap();
    client.write_all(&frames[..2]).unwrap();
    client.write_all(&frames[2..]).unwrap();
    assert_heartbeat(&read_bundle(&mut client), WireVersion::Legacy);
    assert_reset_and_feed(&server, WireVersion::Legacy, |request| {
        client
            .write_all(&ipc::frame_prefix(request.len()).unwrap())
            .unwrap();
        client.write_all(request).unwrap();
        read_bundle(&mut client)
    });

    let mut bad = connect();
    let _ = read_bundle(&mut bad);
    bad.write_all(&(ipc::DESKTOP_IPC_MAX_FRAME_BYTES as u32 + 1).to_le_bytes())
        .unwrap();
    assert_closed(&mut bad, "oversized frame must close its connection");
    server.shutdown().unwrap();
    assert!(!path.exists(), "shutdown must remove the socket path");
    assert_closed(&mut client, "shutdown must close idle clients");

    // 2. Full SteamVR driver_protocol handshake -> AddTracker -> UpdatePosition -> SkeletonUpdate -> disconnect.
    let dir2 = TempDir::new();
    let server2 = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir2.options()
    })
    .unwrap();
    let path2 = server2.ipc_path().unwrap().to_owned();
    assert!(!server2.handle().calibration_status().driver_connected);
    let mut driver = connect_ipc(&path2);
    let driver_announce = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
    assert_eq!(
        driver_announce,
        [solarxr::DecodedDriverOutgoing {
            reply_to: None,
            message: solarxr::DecodedDriverMessage::HandshakeAvailable,
        }]
    );
    let mask = solarxr::BoneMask {
        body_part: true,
        bone_length: true,
        rotation: true,
        orientation: true,
        head_position: true,
        tail_position: true,
        linear_velocity: false,
        angular_velocity: false,
    };
    let handshake_req = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(11),
        message: solarxr::DriverRequest::HandshakeRequest {
            driver_name: "SteamVR",
            bone_mask: Some(mask),
            extensions: solarxr::DriverExtensions::NONE,
        },
    }]);
    driver
        .write_all(&ipc::frame_prefix(handshake_req.len()).unwrap())
        .unwrap();
    driver.write_all(&handshake_req).unwrap();
    let handshake_resp = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
    assert_eq!(
        handshake_resp,
        [solarxr::DecodedDriverOutgoing {
            reply_to: Some(11),
            message: solarxr::DecodedDriverMessage::HandshakeResponse {
                status: solarxr::HandshakeStatus::Accepted,
                extensions: solarxr::DriverExtensions::NONE,
            },
        }]
    );
    eventually("driver connected", || {
        server2
            .handle()
            .calibration_status()
            .driver_connected
            .then_some(())
    });

    let add_hmd = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(12),
        message: solarxr::DriverRequest::AddTrackerRequest {
            hardware_identifier: "HMD-001",
            display_name: Some("Quest 3"),
            manufacturer: Some("Meta"),
            body_part: 1,
            device_from_hand: None,
        },
    }]);
    driver
        .write_all(&ipc::frame_prefix(add_hmd.len()).unwrap())
        .unwrap();
    driver.write_all(&add_hmd).unwrap();
    let mut hmd_id = 0u16;
    for _ in 0..8 {
        let msgs = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
        if let Some(solarxr::DecodedDriverOutgoing {
            reply_to: Some(12),
            message:
                solarxr::DecodedDriverMessage::AddTrackerResponse {
                    status: solarxr::AddTrackerStatus::Created,
                    tracker_id,
                },
        }) = msgs.into_iter().next()
        {
            hmd_id = tracker_id;
            break;
        }
    }
    assert!(hmd_id > 0, "expected created HMD tracker_id");

    let pose_update = solarxr::encode_driver_requests(&[
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerStatus {
                tracker_id: hmd_id,
                status: 2,
            },
        },
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerPosition {
                tracker_id: hmd_id,
                rotation: Some([0.0, 0.0, 0.0, 1.0]),
                position: Some([0.0, 1.65, 0.0]),
                angular_velocity: None,
                linear_velocity: None,
                linear_acceleration: None,
                sample: None,
            },
        },
    ]);
    driver
        .write_all(&ipc::frame_prefix(pose_update.len()).unwrap())
        .unwrap();
    driver.write_all(&pose_update).unwrap();
    let mut saw_skeleton = false;
    for _ in 0..20 {
        let msgs = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
        if msgs.iter().any(|m| {
            matches!(
                &m.message,
                solarxr::DecodedDriverMessage::SkeletonUpdate { bones, .. }
                    if bones.iter().any(|b| b.bone == Bone::Head)
            )
        }) {
            saw_skeleton = true;
            break;
        }
    }
    assert!(saw_skeleton, "driver must receive SkeletonUpdate");
    drop(driver);
    eventually("driver disconnected", || {
        (!server2.handle().calibration_status().driver_connected).then_some(())
    });
    server2.shutdown().unwrap();
}

#[cfg(any(unix, windows))]
#[test]
fn game_offsets_follow_driver_and_vrchat_routes() {
    use dangofbt_domain::{
        BindingOffset, FootOutputAnchor, GameOffsets, Metres, ProfileEpoch, RoutingOutput,
    };
    use dangofbt_protocol::ipc;
    use dangofbt_state::SettingsProfile;

    if run_in_isolated_ipc_dir("game_offsets_follow_driver_and_vrchat_routes") {
        return;
    }

    let dir = TempDir::new();
    let socket = || UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let (input, osc) = (socket(), socket());
    osc.set_nonblocking(true).unwrap();
    let settings = SettingsProfile::from_json(&format!(
        r#"{{
            "boneRoutingConfig":{{"automatic":false,"manualRoutes":{{
                "LEFT_UPPER_LEG":["DRIVER"],"LEFT_FOOT":["DRIVER","VRC_OSC"],
                "LEFT_UPPER_ARM":["DRIVER","VRC_OSC"]
            }}}},
            "driverConfig":{{"sendVelocity":true}},
            "vrcOscConfig":{{"enabled":true,"avatarInfo":true,"useManualNetwork":true,"portIn":{},"portOut":{}}}
        }}"#,
        input.local_addr().unwrap().port(),
        osc.local_addr().unwrap().port(),
    ))
    .unwrap();
    ConfigStore::new(dir.path())
        .save(&PersistentSnapshot::from_profiles(
            Revision(0),
            Default::default(),
            settings,
            Default::default(),
            Default::default(),
        ))
        .unwrap();
    let wrist_input = input.local_addr().unwrap();
    drop(input);
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let engine = server.handle();
    let mut driver = connect_ipc(server.ipc_path().unwrap());
    let handshake = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(1),
        message: solarxr::DriverRequest::HandshakeRequest {
            driver_name: "SteamVR",
            bone_mask: Some(solarxr::BoneMask::all()),
            extensions: solarxr::DriverExtensions::dangofbt(solarxr::DRIVER_EXT_FALLBACK_V1),
        },
    }]);
    driver
        .write_all(&ipc::frame_prefix(handshake.len()).unwrap())
        .unwrap();
    driver.write_all(&handshake).unwrap();

    let pose = eventually("physical pose", || engine.with_latest_pose(|p| p.copied()));
    let epoch = pose.profile_epoch;
    let knee = pose.bones[Bone::LeftUpperLeg.index()].tail.0;
    let foot = FootOutputAnchor::Ankle
        .position(&pose.bones[Bone::LeftFoot.index()])
        .0;
    let [x, y, z] = knee;
    let moved = [x, y + 0.04, z - 0.025];
    let unity = |[x, y, z]: [f32; 3]| [x, y, -z].map(OscArg::Float);
    let mut buf = [0; 8192];
    let mut check = |driver_knee, osc_knee: Option<[f32; 3]>| {
        let since = engine.with_latest_pose(|p| p.unwrap().sequence);
        let bones = eventually("fresh driver skeleton", || {
            solarxr::decode_driver_messages(&read_bundle(&mut driver))
                .unwrap()
                .into_iter()
                .find_map(|m| match m.message {
                    solarxr::DecodedDriverMessage::SkeletonUpdate {
                        bones,
                        sync: Some(sync),
                        ..
                    } => {
                        let knee = bones.iter().find(|b| b.bone == Bone::LeftUpperLeg)?;
                        for v in [knee.linear_velocity, knee.angular_velocity] {
                            assert!(v.unwrap().into_iter().all(|x| x.abs() < 1e-4));
                        }
                        (sync.pose_sequence > since).then_some(bones)
                    }
                    _ => None,
                })
        });
        let tail = |bone| bones.iter().find(|b| b.bone == bone).unwrap().tail.unwrap();
        assert_eq!(tail(Bone::LeftUpperLeg), driver_knee);
        assert_eq!(tail(Bone::LeftFoot), foot);
        engine.with_latest_pose(|p| assert_eq!(p.unwrap().bones, pose.bones));
        if !engine.persistent_snapshot().settings().vrchat_osc_enabled() {
            return;
        }

        let deadline = Instant::now() + TIMEOUT;
        while osc.recv(&mut buf).is_ok() {
            assert!(Instant::now() < deadline, "OSC backlog did not drain");
        }
        let bundle = eventually("fresh VRChat tracking bundle", || {
            let n = match osc.recv(&mut buf) {
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return None,
                Err(e) => panic!("OSC receive failed: {e}"),
            };
            match osc::decode(&buf[..n]).unwrap() {
                OscPacket::Bundle(bundle) => Some(bundle),
                OscPacket::Message(_) => None,
            }
        });
        let position = |path: &str| {
            bundle.contents.iter().find_map(|p| match p {
                OscPacket::Message(m) if m.address == path => Some(m.args.as_slice()),
                _ => None,
            })
        };
        assert_eq!(
            position("/tracking/trackers/4/position"),
            osc_knee.map(unity).as_ref().map(|v| v.as_slice())
        );
        assert_eq!(
            position("/tracking/trackers/2/position").unwrap(),
            unity(foot)
        );
    };

    let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
    let route = |output, enabled| {
        apply(Command::SetBoneRouting {
            bones: Box::new([Bone::LeftUpperLeg]),
            output,
            enabled,
            epoch,
        });
    };
    let mut offsets = GameOffsets {
        enabled: true,
        ..Default::default()
    };
    offsets.points[3] = BindingOffset {
        up: Metres(0.04),
        forward: Metres(0.025),
    };
    let mut draft = offsets;
    draft.points[3].up = Metres(-0.02);
    let previewed = [x, y - 0.02, z - 0.025];
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    check(knee, None);
    apply(Command::SetGameOffsets { offsets, epoch });
    check(moved, None);
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    route(RoutingOutput::VrChat, true);
    check(previewed, Some(previewed));
    let stale = ProfileEpoch(epoch.0 + 1);
    assert!(engine.preview_game_offsets(stale, None).is_err());
    assert_eq!(engine.effective_game_offsets(stale), GameOffsets::default());
    assert_eq!(engine.effective_game_offsets(epoch), draft);
    assert!(engine.preview_game_offsets(stale, Some(offsets)).is_err());
    let mut invalid = draft;
    invalid.points[3].up = Metres(f32::NAN);
    assert!(engine.preview_game_offsets(epoch, Some(invalid)).is_err());
    check(previewed, Some(previewed));
    assert_eq!(engine.persistent_snapshot().user().game_offsets, offsets);
    engine.preview_game_offsets(epoch, None).unwrap();
    check(moved, Some(moved));
    let mut layers = offsets;
    layers.points_enabled = false;
    engine.preview_game_offsets(epoch, Some(layers)).unwrap();
    check(knee, Some(knee));
    layers.proportions_enabled = false;
    layers.points_enabled = true;
    engine.preview_game_offsets(epoch, Some(layers)).unwrap();
    check(moved, Some(moved));
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    for enabled in [false, true] {
        let mut saved = engine.persistent_snapshot().user().game_offsets;
        assert_eq!(saved.points, offsets.points);
        saved.enabled = enabled;
        apply(Command::SetGameOffsets {
            offsets: saved,
            epoch,
        });
        let expected = if enabled { moved } else { knee };
        check(expected, Some(expected));
        assert_eq!(
            engine.effective_game_offsets(epoch),
            if enabled {
                offsets
            } else {
                GameOffsets::default()
            }
        );
    }
    let switch = |id: &str| {
        let mut bytes = Vec::new();
        osc::encode(
            &OscPacket::Message(OscMessage {
                address: "/avatar/change".into(),
                args: vec![OscArg::String(id.into())],
            }),
            &mut bytes,
        )
        .unwrap();
        eventually("active avatar", || {
            osc.send_to(&bytes, wrist_input).unwrap();
            engine.is_game_avatar(Some(id)).then_some(())
        });
    };
    let set = |key: &str, value: bool| {
        apply(Command::SetEngineSetting {
            key: key.into(),
            json: value.to_string().into(),
        });
    };
    let save = |shift, remove| {
        apply(Command::SetAvatarGameOffsets {
            avatar_id: "avtr_A".into(),
            offsets: GameOffsets {
                knee_shift: Metres(shift),
                ..offsets
            },
            remove,
            epoch,
        });
    };
    let bound_knee = |shift| {
        let thigh = dangofbt_domain::game_pose(
            &pose.bones,
            [None; 2],
            [dangofbt_domain::GameSupport {
                foot: 1.0,
                knee: 0.0,
            }; 2],
            dangofbt_domain::GameProportions {
                knee_shift: Metres(shift),
                ..Default::default()
            },
        )
        .points[3];
        offsets.points[3].position(&thigh).0
    };
    let adjusted = bound_knee(0.02);
    assert_ne!(adjusted, moved);
    assert!(engine.is_game_avatar(None));
    let save_points = |id: &str, up| {
        let mut edit = GameOffsets {
            avatar_points: true,
            knee_shift: Metres(0.02),
            proportions_enabled: false,
            ..offsets
        };
        edit.points[3].up = Metres(up);
        apply(Command::SetAvatarGameOffsets {
            avatar_id: id.into(),
            offsets: edit,
            remove: false,
            epoch,
        });
    };
    save_points("avtr_A", -0.02);
    save_points("avtr_B", 0.06);
    check(moved, Some(moved));
    switch("avtr_A");
    check(previewed, Some(previewed));
    switch("avtr_B");
    let raised = [x, y + 0.06, z - 0.025];
    check(raised, Some(raised));
    save_points("avtr_B", -0.02);
    check(previewed, Some(previewed));
    assert_eq!(
        engine.persistent_snapshot().user().game_offsets.points,
        offsets.points
    );
    apply(Command::SetGameOffsets {
        offsets: GameOffsets {
            points_enabled: false,
            proportions_enabled: false,
            ..offsets
        },
        epoch,
    });
    check(knee, Some(knee));
    apply(Command::SetAvatarGameOffsets {
        avatar_id: "avtr_B".into(),
        offsets,
        remove: false,
        epoch,
    });
    check(moved, Some(moved));
    save(0.02, false);
    check(moved, Some(moved));
    switch("avtr_A");
    check(adjusted, Some(adjusted));
    assert_eq!(
        engine.effective_game_offsets(epoch).knee_shift,
        Metres(0.02)
    );
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    check(previewed, Some(previewed));
    save(-0.02, false);
    let updated = bound_knee(-0.02);
    check(updated, Some(updated));
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    switch("avtr_B");
    check(moved, Some(moved));
    set("vrcEnabled", false);
    eventually("receive-only avatar listener", || {
        let status = engine.vrchat_osc_status();
        (status.input_port.is_some() && status.output_port.is_none()).then_some(())
    });
    switch("avtr_A");
    check(updated, None);
    engine.clear_game_avatar();
    assert!(engine.is_game_avatar(None));
    check(moved, None);
    switch("avtr_A");
    check(updated, None);
    set("vrcAvatarInfo", false);
    eventually("stopped avatar listener", || {
        engine
            .vrchat_osc_status()
            .input_port
            .is_none()
            .then_some(())
    });
    assert!(engine.is_game_avatar(None));
    assert!(!engine.is_game_avatar(Some("avtr_A")));
    check(moved, None);
    set("vrcAvatarInfo", true);
    set("vrcEnabled", true);
    eventually("tracking restarted", || {
        engine.vrchat_osc_status().output_port
    });
    check(moved, Some(moved));
    switch("avtr_A");
    check(updated, Some(updated));
    save(0.0, true);
    check(moved, Some(moved));
    route(RoutingOutput::Driver, false);
    check(knee, Some(moved));
    assert_eq!(engine.persistent_snapshot().user().game_offsets, offsets);

    let arm = pose.bones[Bone::LeftUpperArm.index()];
    let forearm = pose.bones[Bone::LeftLowerArm.index()];
    let wrist = arm.head + Vector::new(-0.16, -0.2, -0.27);
    let [x, y, z] = wrist.0;
    let mut packet = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: "/tracking/vrsystem/leftwrist/pose".into(),
            args: [x, y, -z, 0.0, 0.0, 0.0].map(OscArg::Float).into(),
        }),
        &mut packet,
    )
    .unwrap();
    draft = offsets;
    draft.arm_percent = 110;
    draft.elbow_shift = Metres(-0.015);
    engine.preview_game_offsets(epoch, Some(draft)).unwrap();
    let elbow = eventually("scaled and shifted elbow in the driver skeleton", || {
        osc.send_to(&packet, wrist_input).unwrap();
        solarxr::decode_driver_messages(&read_bundle(&mut driver))
            .unwrap()
            .into_iter()
            .find_map(|m| {
                let solarxr::DecodedDriverMessage::SkeletonUpdate { bones, .. } = m.message else {
                    return None;
                };
                let upper = bones.iter().find(|b| b.bone == Bone::LeftUpperArm)?;
                let [x, y, z] = upper.tail?;
                let elbow = Point::new(x, y, z);
                let [x, y, z] = upper.head?;
                let shoulder = Point::new(x, y, z);
                ((elbow.distance(shoulder) - (1.1 * arm.length.0 + 0.015)).abs() < 1e-5)
                    .then_some(elbow)
            })
    });
    assert!((elbow.distance(wrist) - (1.1 * forearm.length.0 - 0.015)).abs() < 1e-5);
    let [x, y, z] = elbow.0;
    eventually("same elbow in VRChat slot 7", || {
        osc.send_to(&packet, wrist_input).unwrap();
        let n = osc.recv(&mut buf).ok()?;
        let OscPacket::Bundle(bundle) = osc::decode(&buf[..n]).unwrap() else {
            return None;
        };
        bundle.contents.iter().any(|p| matches!(p, OscPacket::Message(m)
            if m.address == "/tracking/trackers/7/position" &&
                matches!(m.args.as_slice(), [OscArg::Float(a), OscArg::Float(b), OscArg::Float(c)]
                    if (a - x).abs() < 1e-5 && (b - y).abs() < 1e-5 && (c + z).abs() < 1e-5)
        )).then_some(())
    });
    engine.with_latest_pose(|p| {
        let physical = &p.unwrap().bones[Bone::LeftUpperArm.index()];
        assert_eq!(physical.length, arm.length);
        assert!(physical.tail.distance(elbow) > 0.01);
    });
    assert_eq!(engine.persistent_snapshot().user().game_offsets, offsets);
    engine.preview_game_offsets(epoch, None).unwrap();
    drop(driver);
    server.shutdown().unwrap();
}

fn receive_osc(socket: &UdpSocket) -> OscPacket {
    let mut buf = [0; 8192];
    let n = socket.recv(&mut buf).unwrap();
    osc::decode(&buf[..n]).unwrap()
}

fn vmc_since(socket: &UdpSocket, since: PoseTime) -> VmcFrame {
    eventually("VMC transforms for this phase", || {
        let packet = receive_osc(socket);
        let OscPacket::Bundle(bundle) = &packet else {
            return None;
        };
        let fresh = bundle.contents.iter().any(|p| matches!(p,
            OscPacket::Message(m) if m.address == "/VMC/Ext/T"
                && matches!(m.args.as_slice(), [OscArg::Float(t)] if *t >= since.0.as_duration().as_secs_f32())
        ));
        if !fresh {
            return None;
        }
        let mut frame = VmcFrame::new();
        frame.ingest(&packet);
        Some(frame)
    })
}

#[test]
fn vrchat_binding_trial_moves_only_routed_osc_points_for_the_initial_wearer() {
    use dangofbt_domain::{BindingOffset, Metres};
    use dangofbt_host::vrchat_trial::{HeadPosition, Sample, Trial};
    use dangofbt_state::SettingsProfile;

    let dir = TempDir::new();
    let socket = || UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let (vrc, vmc) = (socket(), socket());
    vrc.set_read_timeout(Some(TIMEOUT)).unwrap();
    vmc.set_read_timeout(Some(TIMEOUT)).unwrap();
    let target = vrc.local_addr().unwrap();
    let inputs = [socket(), socket()];
    let settings = SettingsProfile::from_json(&format!(
        r#"{{
            "boneRoutingConfig":{{"automatic":false,"manualRoutes":{{
                "LEFT_UPPER_LEG":["VRC_OSC"],"LEFT_FOOT":["VRC_OSC"]
            }}}},
            "vrcOscConfig":{{"enabled":true,"useManualNetwork":true,"portIn":{},"portOut":{}}},
            "vmcConfig":{{"enabled":true,"portIn":{},"portOut":{}}}
        }}"#,
        inputs[0].local_addr().unwrap().port(),
        target.port(),
        inputs[1].local_addr().unwrap().port(),
        vmc.local_addr().unwrap().port(),
    ))
    .unwrap();
    let snapshot = PersistentSnapshot::from_profiles(
        Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    ConfigStore::new(dir.path()).save(&snapshot).unwrap();
    let mut offsets = [BindingOffset::default(); vrchat::TRACKER_COUNT];
    offsets[1].forward = Metres(0.025);
    offsets[3].up = Metres(0.04);
    offsets[4].up = Metres(-0.03);
    let (trial, sent) = Trial::new(offsets, HeadPosition::Pulse);
    drop(inputs);
    let mut options = dir.options();
    options.solarxr_ws_port = Some(0);
    let server = RunningServer::start_with_binding_trial(options, Some(trial.clone())).unwrap();
    let engine = server.handle();
    let mut ws = solarxr_client::connect_ws(server.solarxr_ws_addr().unwrap());

    let vmc_legs = |since: PoseTime| {
        let frame = vmc_since(&vmc, since);
        [
            UnityBone::LeftLowerLeg,
            UnityBone::RightLowerLeg,
            UnityBone::LeftFoot,
            UnityBone::LeftToes,
        ]
        .map(|bone| frame.bone(bone).unwrap())
    };
    let next_bundle = || {
        let OscPacket::Bundle(bundle) = receive_osc(&vrc) else {
            panic!("expected VRChat tracking bundle")
        };
        bundle
    };
    let (pose, fallback) = eventually("still physical pose", || {
        engine.with_latest_pose_and_fallback(|pair| pair.map(|(pose, meta)| (*pose, *meta)))
    });
    let check_bundle = |bundle: &osc::OscBundle, sample: Option<&Sample>| {
        let head = sample.is_none_or(|s| s.head_position);
        let trackers = bundle.contents.iter().filter(|p| {
            matches!(p,
                OscPacket::Message(m) if m.address.starts_with("/tracking/trackers/")
            )
        });
        assert_eq!(trackers.count(), 4 + usize::from(head));
        let args = |path: &str| {
            bundle
                .contents
                .iter()
                .find_map(|packet| match packet {
                    OscPacket::Message(m) if m.address == path => Some(m.args.as_slice()),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {path}"))
        };
        for (slot, bone, position, rotation) in [
            (
                1,
                Bone::LeftFoot,
                "/tracking/trackers/2/position",
                "/tracking/trackers/2/rotation",
            ),
            (
                3,
                Bone::LeftUpperLeg,
                "/tracking/trackers/4/position",
                "/tracking/trackers/4/rotation",
            ),
        ] {
            let state = &pose.bones[bone.index()];
            let point = if let Some(sample) = sample {
                let point = sample.points[slot].unwrap();
                assert_eq!(point.original, state.tail);
                if sample.candidate {
                    assert_ne!(point.output, point.original);
                    assert_eq!(point.output, offsets[slot].position(state));
                } else {
                    assert_eq!(point.output, point.original);
                }
                point.output
            } else if bone == Bone::LeftFoot {
                dangofbt_domain::FootOutputAnchor::Ankle.position(state)
            } else {
                state.tail
            };
            assert_eq!(args(position), point.to_unity().0.map(OscArg::Float));
            assert_eq!(args(rotation).len(), 3);
        }
        if head {
            let neck = pose.bones[Bone::Neck.index()].tail;
            assert_eq!(
                args(vrchat::HEAD_POSITION_PATH),
                neck.to_unity().0.map(OscArg::Float)
            );
        }
    };
    let phase = |candidate: bool, head: bool| {
        eventually("matching OSC transmission", || {
            let tx = sent.recv_timeout(TIMEOUT).unwrap();
            assert_eq!(tx.target, target);
            let sample = tx.sample;
            assert_eq!(sample.points.iter().flatten().count(), 2);
            check_bundle(&next_bundle(), Some(&sample));
            if !head {
                assert!(!sample.head_position, "unexpected head position pulse");
            }
            (sample.candidate == candidate && sample.head_position == head)
                .then_some(sample.solved_at)
        })
    };

    let poll = wire_fixture(POLL_FEED);
    let mut capture = |candidate: bool, name: &str| {
        let legs = vmc_legs(phase(candidate, false));
        engine
            .submit(Command::StartBvhRecording {
                path: dir.path().join(name),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let start = engine.with_latest_pose(|p| p.unwrap().sequence);
        eventually("recorded physical frame", || {
            engine.with_latest_pose_and_fallback(|pair| {
                let (current, meta) = pair?;
                if current.sequence <= start {
                    return None;
                }
                assert_eq!(current.bones, pose.bones);
                assert_eq!(current.head_position, pose.head_position);
                assert_eq!(meta, &fallback);
                Some(())
            })
        });
        solarxr_client::send_ws_binary(&mut ws, &poll);
        let reply = solarxr_client::read_ws_binary(&mut ws);
        let response = solarxr::decode_responses(&reply, WireVersion::Rewrite).unwrap();
        let bones = response.feeds.into_iter().next().unwrap().bones;
        for bone in [Bone::LeftUpperLeg, Bone::LeftFoot] {
            let observed = bones.iter().find(|b| b.bone == bone).unwrap();
            assert_eq!(observed.tail, Some(pose.bones[bone.index()].tail.0));
        }
        engine
            .submit(Command::StopBvhRecording)
            .unwrap()
            .wait_blocking()
            .unwrap();
        (legs, bones)
    };
    let physical = capture(false, "physical.bvh");
    trial.use_candidate(true);
    assert_eq!(capture(true, "candidate.bvh"), physical);
    trial.pulse_head_position();
    phase(true, true);
    phase(true, false);
    trial.use_candidate(false);
    phase(false, false);
    assert_eq!(engine.persistent_snapshot().user(), snapshot.user());
    assert_eq!(trial.dropped_samples(), 0);

    trial.use_candidate(true);
    phase(true, false);
    for command in [
        Command::CreateProfile {
            user: true,
            name: "alternate".into(),
        },
        Command::SwitchUserProfile("alternate".into()),
    ] {
        engine.submit(command).unwrap().wait_blocking().unwrap();
    }
    eventually("physical OSC output after wearer switch", || {
        let bundle = next_bundle();
        let head = bundle.contents.iter().any(|p| {
            matches!(p,
                OscPacket::Message(m) if m.address == vrchat::HEAD_POSITION_PATH
            )
        });
        head.then(|| check_bundle(&bundle, None))
    });
    server.shutdown().unwrap();

    let physical = fs::read_to_string(dir.path().join("physical.bvh")).unwrap();
    let candidate = fs::read_to_string(dir.path().join("candidate.bvh")).unwrap();
    let (hierarchy, motion) = physical.split_once("MOTION\n").unwrap();
    let (active_hierarchy, active_motion) = candidate.split_once("MOTION\n").unwrap();
    assert_eq!(active_hierarchy, hierarchy);
    let mut baseline = motion.lines().skip(2);
    let t_pose = baseline.next().unwrap();
    let expected = baseline.next().unwrap();
    let mut active = active_motion.lines().skip(2);
    assert_eq!(active.next(), Some(t_pose));
    assert_eq!(active.next(), Some(expected));
    for frame in baseline.chain(active) {
        assert_eq!(frame, expected);
    }
}

fn send_head_pose(socket: &UdpSocket, target: SocketAddr, x: f32) {
    let mut input = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: "/tracking/vrsystem/head/pose".into(),
            args: [x, 1.6, 0.1, 0.0, 0.0, 0.0].map(OscArg::Float).into(),
        }),
        &mut input,
    )
    .unwrap();
    socket.send_to(&input, target).unwrap();
}

#[test]
fn vmc_hip_anchor_does_not_freeze_bvh_head_motion() {
    use dangofbt_state::SettingsProfile;

    for (enabled, anchor, mocap) in [
        (true, true, true),
        (true, false, true),
        (true, false, false),
        (false, true, false),
    ] {
        let dir = TempDir::new();
        let socket = || UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let (vrc, vmc, input) = (socket(), socket(), socket());
        vmc.set_read_timeout(Some(TIMEOUT)).unwrap();
        let settings = SettingsProfile::from_json(&format!(
            r#"{{
                "skeletonConfig":{{"toggles":{{"mocapMode":{mocap}}}}},
                "boneRoutingConfig":{{"automatic":false,"manualRoutes":{{"HIP":["VMC"]}}}},
                "vmcConfig":{{"enabled":{enabled},"anchorAtHips":{anchor},"portIn":{},"portOut":{}}}
            }}"#,
            input.local_addr().unwrap().port(),
            vmc.local_addr().unwrap().port(),
        ))
        .unwrap();
        let snapshot = PersistentSnapshot::from_profiles(
            Revision(0),
            Default::default(),
            settings,
            Default::default(),
            Default::default(),
        );
        ConfigStore::new(dir.path()).save(&snapshot).unwrap();
        drop(input);
        let mut server = RunningServer::start(dir.options()).unwrap();
        let target = server
            .start_vrchat_osc((Ipv4Addr::LOCALHOST, 0).into(), vrc.local_addr().unwrap())
            .unwrap();
        let engine = server.handle();
        let path = dir.path().join("movement.bvh");
        let submit = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
        let move_head = |x: f32| {
            send_head_pose(&vrc, target, x);
            eventually("measured horizontal head position", || {
                engine.with_latest_pose(|pose| {
                    let pose = pose?;
                    ((pose.head_position?.0[0] - x).abs() < 0.005).then_some(pose.solved_at)
                })
            })
        };
        let capture = |since: PoseTime| {
            let at = eventually("BVH sample at the new position", || {
                engine.with_latest_pose(|pose| {
                    let at = pose?.solved_at;
                    at.0.checked_since(since.0)
                        .is_some_and(|dt| dt >= Duration::from_millis(20))
                        .then_some(at)
                })
            });
            enabled.then(|| vmc_since(&vmc, at).bone(UnityBone::Hips).unwrap().position)
        };
        move_head(0.2);
        submit(Command::StartBvhRecording { path: path.clone() });
        let before = capture(engine.with_latest_pose(|pose| pose.unwrap().solved_at));
        let after = capture(move_head(0.6));
        submit(Command::StopBvhRecording);
        server.shutdown().unwrap();

        if let (Some(start), Some(end)) = (before, after) {
            if anchor {
                assert_eq!(start, end);
            } else {
                let dx = end.0[0] - start.0[0];
                assert!((dx - 0.4).abs() < 0.01, "unanchored VMC dx={dx}");
            }
        } else {
            vmc.set_nonblocking(true).unwrap();
            assert_eq!(
                vmc.recv(&mut [0]).unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
        }
        let bvh = fs::read_to_string(path).unwrap();
        let mut lines = bvh.split_once("MOTION\nFrames: ").unwrap().1.lines();
        let count = lines.next().unwrap().trim().parse::<usize>().unwrap();
        assert!(lines.next().unwrap().starts_with("Frame Time: "));
        assert_eq!(lines.clone().count(), count);
        let _t_pose = lines.next().unwrap();
        let root_x = |row: &str| {
            row.split_whitespace()
                .next()
                .unwrap()
                .parse::<f32>()
                .unwrap()
        };
        let start = root_x(lines.next().unwrap());
        let dx = root_x(lines.next_back().unwrap()) - start;
        assert!(
            (dx - 0.4).abs() < 0.01,
            "VMC={enabled}, anchor={anchor}, BVH dx={dx}"
        );
    }
}

#[test]
fn vrchat_and_vmc_ingress_produce_udp_pose_output() {
    let dir = TempDir::new();
    let mut server = RunningServer::start(dir.options()).unwrap();
    let vrc = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let vmc = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    vrc.set_read_timeout(Some(TIMEOUT)).unwrap();
    vmc.set_read_timeout(Some(TIMEOUT)).unwrap();
    let from = (Ipv4Addr::LOCALHOST, 0).into();
    let vrc_in = server
        .start_vrchat_osc(from, vrc.local_addr().unwrap())
        .unwrap();
    let vmc_in = server.start_vmc(from, vmc.local_addr().unwrap()).unwrap();
    send_head_pose(&vrc, vrc_in, 0.2);
    let mut input = Vec::new();
    VmcMessage::Bone {
        bone: UnityBone::Hips,
        transform: VmcTransform {
            position: Vector::new(0.2, 0.9, -0.1),
            ..VmcTransform::IDENTITY
        },
    }
    .encode(&mut input)
    .unwrap();
    vmc.send_to(&input, vmc_in).unwrap();

    let engine = server.handle();
    eventually("both bridge inputs", || {
        let state = engine.latest_overview();
        [Bone::Head, Bone::Hip]
            .iter()
            .all(|&bone| {
                state
                    .trackers
                    .iter()
                    .any(|row| row.assigned_bone == Some(bone))
            })
            .then_some(())
    });
    let mut response = [0; 8192];
    let count = vrc.recv(&mut response).unwrap();
    assert!(matches!(
        osc::decode(&response[..count]).unwrap(),
        OscPacket::Bundle(_)
    ));
    let mut frame = VmcFrame::new();
    let deadline = Instant::now() + TIMEOUT;
    while frame.bone(UnityBone::Hips).is_none() {
        let count = vmc.recv(&mut response).unwrap();
        frame.decode(&response[..count]).unwrap();
        assert!(Instant::now() < deadline, "VMC did not publish routed hips");
    }
    server.shutdown().unwrap();
}

fn connect_tcp(addr: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, addr.port())).unwrap();
    stream.set_read_timeout(Some(TIMEOUT)).unwrap();
    stream.set_write_timeout(Some(TIMEOUT)).unwrap();
    stream
}

#[test]
fn solarxr_websocket_dispatches_binary_bundles_pongs_and_enforces_limits() {
    const UPGRADE: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\n\
        Connection: keep-alive, Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
        Sec-WebSocket-Version: 13\r\n\r\n";
    const MASK: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

    fn append_masked(out: &mut Vec<u8>, opcode: u8, payload: &[u8]) {
        let len = payload.len();
        out.push(opcode);
        match len {
            0..=125 => out.push(0x80 | len as u8),
            126..=65_535 => {
                out.push(0xfe);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            }
            _ => {
                out.push(0xff);
                out.extend_from_slice(&(len as u64).to_be_bytes());
            }
        }
        out.extend_from_slice(&MASK);
        out.extend(
            payload
                .iter()
                .enumerate()
                .map(|(i, byte)| byte ^ MASK[i % 4]),
        );
    }

    fn read_upgrade(stream: TcpStream) -> BufReader<TcpStream> {
        let mut stream = BufReader::new(stream);
        let mut response = String::new();
        loop {
            let start = response.len();
            assert_ne!(stream.read_line(&mut response).unwrap(), 0);
            if &response[start..] == "\r\n" {
                break;
            }
        }
        assert!(response.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));
        assert!(response.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
        stream
    }

    fn read_frame(stream: &mut BufReader<TcpStream>, opcode: u8) -> Vec<u8> {
        let mut header = [0; 2];
        stream.read_exact(&mut header).unwrap();
        assert_eq!(header[0], 0x80 | opcode);
        let len = match header[1] {
            len @ 0..=125 => u64::from(len),
            126 => {
                let mut len = [0; 2];
                stream.read_exact(&mut len).unwrap();
                u64::from(u16::from_be_bytes(len))
            }
            127 => {
                let mut len = [0; 8];
                stream.read_exact(&mut len).unwrap();
                u64::from_be_bytes(len)
            }
            other => panic!("invalid unmasked WebSocket length indicator: {other}"),
        };
        assert!(len <= DESKTOP_IPC_MAX_FRAME_BYTES as u64);
        let mut data = vec![0; len as usize];
        stream.read_exact(&mut data).unwrap();
        data
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        solarxr_ws_port: Some(0),
        ..dir.options()
    })
    .unwrap();
    seed_solarxr_tracker(&server);
    let addr = server.solarxr_ws_addr().unwrap();
    assert_ne!(addr.port(), 0);
    let mut stream = connect_tcp(addr);
    let heartbeat = wire_fixture(HEARTBEAT_REWRITE);
    let mut request = UPGRADE.to_vec();
    append_masked(&mut request, 0x82, &heartbeat);
    stream.write_all(&request).unwrap();
    let mut stream = read_upgrade(stream);
    assert_heartbeat(&read_frame(&mut stream, 0x2), WireVersion::Rewrite);

    request.clear();
    append_masked(&mut request, 0x02, &heartbeat[..6]);
    append_masked(&mut request, 0x89, b"ping");
    append_masked(&mut request, 0x80, &heartbeat[6..]);
    stream.get_mut().write_all(&request).unwrap();
    assert_eq!(read_frame(&mut stream, 0xa), b"ping");
    assert_heartbeat(&read_frame(&mut stream, 0x2), WireVersion::Rewrite);
    assert_reset_and_feed(&server, WireVersion::Rewrite, |payload| {
        request.clear();
        append_masked(&mut request, 0x82, payload);
        stream.get_mut().write_all(&request).unwrap();
        read_frame(&mut stream, 0x2)
    });
    for len in [126, DESKTOP_IPC_MAX_FRAME_BYTES] {
        let payload = vec![0x5a; len];
        request.clear();
        append_masked(&mut request, 0x82, &payload);
        append_masked(&mut request, 0x89, b"still open");
        stream.get_mut().write_all(&request).unwrap();
        assert_eq!(read_frame(&mut stream, 0xa), b"still open");
    }

    let mut oversized = connect_tcp(addr);
    oversized.write_all(UPGRADE).unwrap();
    let mut oversized = read_upgrade(oversized);
    oversized.get_mut().write_all(&[0x82, 0xff]).unwrap();
    oversized
        .get_mut()
        .write_all(&(DESKTOP_IPC_MAX_FRAME_BYTES as u64 + 1).to_be_bytes())
        .unwrap();
    assert_eq!(read_frame(&mut oversized, 0x8), 1009_u16.to_be_bytes());

    let mut close = connect_tcp(addr);
    close.write_all(UPGRADE).unwrap();
    let mut close = read_upgrade(close);
    request.clear();
    append_masked(&mut request, 0x88, &1000_u16.to_be_bytes());
    close.get_mut().write_all(&request).unwrap();
    assert_eq!(read_frame(&mut close, 0x8), 1000_u16.to_be_bytes());
    assert_eq!(close.read(&mut [0]).unwrap(), 0);

    server.shutdown().unwrap();
    assert_eq!(
        stream.read(&mut [0]).unwrap(),
        0,
        "shutdown left a WebSocket open"
    );
}

fn oscquery_get(address: SocketAddr, path: &str) -> String {
    let mut stream = connect_tcp(address);
    write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (header, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(header.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(header.contains("\r\nContent-Type: application/json\r\n"));
    assert!(header.contains(&format!("\r\nContent-Length: {}\r\n", body.len())));
    body.to_owned()
}

fn assert_oscquery_input(http: SocketAddr, port: u16) {
    assert_eq!(
        oscquery_get(http, oscquery::HOST_INFO_PATH),
        oscquery::HostInfo::new(dangofbt_host::brand::APP_NAME, "127.0.0.1", port).to_json(),
    );
}

#[test]
fn oscquery_serves_protocol_host_info_and_node_tree() {
    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_oscquery: true,
        ..dir.options()
    })
    .unwrap();
    let engine = server.handle();
    let address = server.oscquery_addr().unwrap();
    let osc_port = engine.vrchat_osc_status().input_port.unwrap();
    assert_ne!(osc_port, vrchat::DEFAULT_INPUT_PORT);
    assert_ne!(address.port(), 0);
    assert_oscquery_input(address, osc_port);
    let tree = oscquery_get(address, "/");
    assert!(tree.starts_with(r#"{"FULL_PATH":"/","ACCESS":0,"CONTENTS":{"#));
    assert!(
        tree.contains(r#""FULL_PATH":"/tracking/vrsystem/head/pose","ACCESS":2,"TYPE":"ffffff""#)
    );

    let osc_client = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let mut packet = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: vrchat::HEAD_POSITION_PATH.into(),
            args: [0.2, 1.6, 0.1].map(OscArg::Float).into(),
        }),
        &mut packet,
    )
    .unwrap();
    osc_client
        .send_to(&packet, (Ipv4Addr::LOCALHOST, osc_port))
        .unwrap();
    eventually("pose on advertised VRChat input", || {
        engine
            .latest_overview()
            .trackers
            .iter()
            .any(|row| row.assigned_bone == Some(Bone::Head))
            .then_some(())
    });
    let status = engine.vrchat_osc_status();
    assert_eq!(status.output_state, "idle");
    assert_eq!(status.last_frame_sent_elapsed_ms, None);
    server.shutdown().unwrap();
}

#[test]
fn vrchat_avatar_info_uses_advertised_input_without_tracking_or_reset_output() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let set = |key: &str, value: &str| {
        engine
            .submit(Command::SetEngineSetting {
                key: key.into(),
                json: value.into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
    };
    let initial = engine.vrchat_osc_status();
    assert!(initial.enabled && initial.input_port.is_some());
    assert!(server.oscquery_addr().unwrap().ip().is_loopback());
    assert!(engine.local_ip().is_none());
    set("vrcAvatarInfo", "false");
    eventually("default listener stopped", || {
        server.oscquery_addr().is_none().then_some(())
    });
    let busy = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let busy_port = busy.local_addr().unwrap().port();
    set("vrcPortIn", &busy_port.to_string());
    set("vrcAvatarInfo", "true");
    let (http, avatar_port) = eventually("automatic avatar listener", || {
        Some((
            server.oscquery_addr()?,
            engine.vrchat_osc_status().input_port?,
        ))
    });
    assert_ne!(avatar_port, busy_port);
    assert_oscquery_input(http, avatar_port);
    let mut avatar = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: "/avatar/change".into(),
            args: vec![OscArg::String("avtr_auto".into())],
        }),
        &mut avatar,
    )
    .unwrap();
    busy.send_to(&avatar, (Ipv4Addr::LOCALHOST, avatar_port))
        .unwrap();
    eventually("avatar on advertised input", || {
        (engine.vrchat_osc_status().avatar_id.as_deref() == Some("avtr_auto")).then_some(())
    });
    set("vrcAvatarInfo", "false");
    eventually("release the avatar port", || {
        engine
            .vrchat_osc_status()
            .input_port
            .is_none()
            .then_some(())
    });
    set("vrcEnabled", "true");
    eventually("tracking uses a free port too", || {
        (engine.vrchat_osc_status().input_port? != busy_port).then_some(())
    });
    set("vrcOscQuery", "false");
    eventually("manual OSC respects occupied port", || {
        engine.vrchat_osc_status().input_error
    });
    set("vrcEnabled", "false");
    set("vrcAvatarInfo", "true");
    let client = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let output = client.local_addr().unwrap();
    set("vrcPortOut", &output.port().to_string());
    let input = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap();
    set("vrcPortIn", &input.port().to_string());
    eventually("manual OSC listener", || {
        (engine.vrchat_osc_status().input_port == Some(input.port())).then_some(())
    });

    let message = |path: &str, args| {
        OscPacket::Message(OscMessage {
            address: path.into(),
            args,
        })
    };
    let change = |id: &str| message("/avatar/change", vec![OscArg::String(id.into())]);
    let height = message("/avatar/eyeheight", vec![OscArg::Float(1.54)]);
    let head = message(vrchat::HEAD_POSITION_PATH, vec![OscArg::Float(1.0); 3]);
    let headset = message(
        "/tracking/vrsystem/head/pose",
        [0.25, 1.68, -0.5, 0.0, 0.0, 0.0]
            .map(OscArg::Float)
            .to_vec(),
    );
    let left = message(
        "/tracking/vrsystem/leftwrist/pose",
        vec![OscArg::Float(1.0); 6],
    );
    let right = message(
        "/tracking/vrsystem/rightwrist/pose",
        [1.25, 1.5, 0.5, 0.0, 0.0, 0.0].map(OscArg::Float).to_vec(),
    );
    let bundle = |contents| {
        OscPacket::Bundle(osc::OscBundle {
            timetag: 1,
            contents,
        })
    };
    let send = |packet: OscPacket| {
        let mut bytes = Vec::new();
        osc::encode(&packet, &mut bytes).unwrap();
        client.send_to(&bytes, input).unwrap();
    };
    send(bundle(vec![
        head.clone(),
        bundle(vec![height.clone(), change("avtr_A"), left.clone()]),
        headset.clone(),
        right.clone(),
    ]));
    eventually("avatar bundle", || {
        let status = engine.vrchat_osc_status();
        (status.avatar_id.as_deref() == Some("avtr_A")
            && status.avatar_eye_height_m == Some(1.54)
            && status.headset_height_m == Some(1.68)
            && status
                .wrist_distance_m
                .is_some_and(|d| (d - 0.75).abs() < 1e-6))
        .then_some(())
    });
    engine
        .submit(Command::Reset(ResetKind::Full))
        .unwrap()
        .wait_blocking()
        .unwrap();
    client
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    let err = client.recv(&mut [0; 8192]).unwrap_err();
    assert!(matches!(
        err.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    ));
    let status = engine.vrchat_osc_status();
    assert!(status.last_input_elapsed_ms.is_some());
    assert_eq!(
        status.tracking_data_state,
        dangofbt_host::VrchatOscTrackingDataState::Unknown
    );
    assert_eq!(status.output_state, "idle");
    assert_eq!(status.last_frame_sent_elapsed_ms, None);
    assert!(engine.latest_overview().trackers.is_empty());

    send(change("avtr_B"));
    eventually("new avatar without old height", || {
        let status = engine.vrchat_osc_status();
        (status.avatar_id.as_deref() == Some("avtr_B")
            && status.avatar_eye_height_m.is_none()
            && status.headset_height_m.is_none()
            && status.wrist_distance_m.is_none())
        .then_some(())
    });
    send(height);
    eventually("updated avatar height", || {
        engine.vrchat_osc_status().avatar_eye_height_m
    });
    set("vrcEnabled", "true");
    eventually("tracking with unchanged avatar", || {
        let status = engine.vrchat_osc_status();
        (status.output_port == Some(output.port())
            && status.last_input_elapsed_ms.is_none()
            && status.avatar_id.as_deref() == Some("avtr_B")
            && status.avatar_eye_height_m == Some(1.54))
        .then_some(())
    });
    send(head);
    send(left);
    send(right);
    eventually("tracking with separate wrist packets", || {
        let status = engine.vrchat_osc_status();
        (status.last_tracking_elapsed_ms.is_some()
            && status.avatar_id.as_deref() == Some("avtr_B")
            && status.avatar_eye_height_m == Some(1.54)
            && status.headset_height_m.is_none()
            && status
                .wrist_distance_m
                .is_some_and(|d| (d - 0.75).abs() < 1e-6))
        .then_some(())
    });
    send(headset);
    eventually("headset height with tracking enabled", || {
        (engine.vrchat_osc_status().headset_height_m == Some(1.68)).then_some(())
    });
    set("vrcEnabled", "false");
    eventually("avatar survives tracking stop", || {
        let status = engine.vrchat_osc_status();
        (status.input_port == Some(input.port())
            && status.last_input_elapsed_ms.is_none()
            && status.avatar_id.as_deref() == Some("avtr_B")
            && status.avatar_eye_height_m == Some(1.54)
            && engine.latest_overview().trackers.is_empty())
        .then_some(())
    });
    set("vrcAvatarInfo", "false");
    eventually("info bridge released", || {
        (engine.vrchat_osc_status().input_port.is_none() && server.oscquery_addr().is_none())
            .then_some(())
    });
    set("vrcAvatarInfo", "true");
    eventually("info bridge restarted", || {
        engine.vrchat_osc_status().input_port
    });
    let status = engine.vrchat_osc_status();
    assert_eq!(status.avatar_id, None);
    assert_eq!(status.avatar_eye_height_m, None);
    assert_eq!(status.headset_height_m, None);
    assert_eq!(status.wrist_distance_m, None);
    server.shutdown().unwrap();
}

#[test]
fn settings_rebind_vrchat_and_stop_its_advertisement_and_input_sessions() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let set = |key: &str, value: String| {
        engine
            .submit(Command::SetEngineSetting {
                key: key.into(),
                json: value.into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
    };
    set("vrcAvatarInfo", "false".into());
    eventually("avatar listener stopped", || {
        server.oscquery_addr().is_none().then_some(())
    });
    let socket = || UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let busy = socket();
    let output = socket();
    let input = (10_000..11_000)
        .find_map(|port| UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).ok())
        .unwrap()
        .local_addr()
        .unwrap();
    set("vrcPortIn", input.port().to_string());
    set(
        "vrcPortOut",
        output.local_addr().unwrap().port().to_string(),
    );
    set("vrcEnabled", "true".into());
    let http = eventually("dynamic OSCQuery", || server.oscquery_addr());
    let auto_port = engine.vrchat_osc_status().input_port.unwrap();
    assert_ne!(auto_port, input.port());
    let free = UdpSocket::bind(input).expect("automatic mode leaves the manual port free");
    let mut packet = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: vrchat::HEAD_POSITION_PATH.into(),
            args: [0.2, 1.6, 0.1].map(OscArg::Float).into(),
        }),
        &mut packet,
    )
    .unwrap();
    let track_head = |port| {
        eventually("VRChat input session", || {
            output
                .send_to(&packet, (Ipv4Addr::LOCALHOST, port))
                .unwrap();
            engine
                .overview_snapshot()
                .trackers
                .iter()
                .any(|row| row.assigned_bone == Some(Bone::Head))
                .then_some(())
        })
    };
    track_head(auto_port);

    let busy_port = busy.local_addr().unwrap().port();
    set("vrcPortIn", busy_port.to_string());
    set("vrcPortOut", busy_port.to_string());
    assert_oscquery_input(http, auto_port);
    let status = engine.vrchat_osc_status();
    assert_eq!(status.input_port, Some(auto_port));
    assert!(status.last_tracking_elapsed_ms.is_some());
    assert_eq!(status.output_port, None);

    set("vrcOscQuery", "false".into());
    eventually(
        "manual binding fails and stops advertisement and tracking",
        || {
            (server.oscquery_addr().is_none()
                && engine.vrchat_osc_status().input_error.is_some()
                && engine.overview_snapshot().trackers.is_empty())
            .then_some(())
        },
    );
    drop(free);
    set("vrcPortIn", input.port().to_string());
    eventually(
        "manual network keeps OSCQuery advertising with manual target",
        || {
            let status = engine.vrchat_osc_status();
            (server.oscquery_addr().is_some()
                && status.input_port == Some(input.port())
                && status.output_port == Some(busy_port)
                && status.target_source == "manual"
                && status.oscquery_state == "disabled"
                && status.discovered_targets.is_empty())
            .then_some(())
        },
    );
    track_head(input.port());
    set("vrcEnabled", "false".into());
    eventually("disabled bridge stops OSCQuery", || {
        server.oscquery_addr().is_none().then_some(())
    });
    eventually("disabled bridge releases input", || {
        UdpSocket::bind(input).ok()
    });
    eventually("disabled bridge closes sessions", || {
        engine.overview_snapshot().trackers.is_empty().then_some(())
    });
    set("vrcEnabled", "true".into());
    track_head(input.port());
    server.shutdown().unwrap();
    UdpSocket::bind(input).expect("shutdown releases dynamic listener");
}

#[test]
fn driver_ipc_filters_inactive_phantom_handl_suppresses_burst_accel_spikes_and_omits_fake_voltage()
{
    use dangofbt_protocol::ipc::{self, FrameDecoder};

    if run_in_isolated_ipc_dir(
        "driver_ipc_filters_inactive_phantom_handl_suppresses_burst_accel_spikes_and_omits_fake_voltage",
    ) {
        return;
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let ipc_path = server.ipc_path().unwrap().to_owned();

    let read_bundle = |stream: &mut dyn Read| -> Vec<u8> {
        let mut decoder = FrameDecoder::new();
        let mut buf = [0u8; 4096];
        let mut out = None;
        let deadline = Instant::now() + TIMEOUT;
        while out.is_none() {
            assert!(Instant::now() < deadline, "timed out reading IPC frame");
            match stream.read(&mut buf) {
                Ok(n) if n > 0 => {
                    decoder
                        .push(&buf[..n], |payload| {
                            if out.is_none() {
                                out = Some(payload.to_vec());
                            }
                        })
                        .unwrap();
                }
                Ok(_) => panic!("unexpected EOF on IPC stream"),
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut => {}
                Err(e) => panic!("IPC read error: {e}"),
            }
        }
        out.unwrap()
    };

    #[cfg(unix)]
    let mut driver = {
        let s = std::os::unix::net::UnixStream::connect(&ipc_path).unwrap();
        s.set_read_timeout(Some(TIMEOUT)).unwrap();
        s.set_write_timeout(Some(TIMEOUT)).unwrap();
        s
    };
    #[cfg(windows)]
    let mut driver = {
        let s = dangofbt_host::connect_desktop_ipc(&ipc_path).unwrap();
        s.set_timeout(TIMEOUT).unwrap();
        s
    };

    // Wait for HandshakeAvailable and complete handshake.
    let _ = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
    let handshake = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(1),
        message: solarxr::DriverRequest::HandshakeRequest {
            driver_name: "SteamVR",
            bone_mask: None,
            extensions: solarxr::DriverExtensions::NONE,
        },
    }]);
    driver
        .write_all(&ipc::frame_prefix(handshake.len()).unwrap())
        .unwrap();
    driver.write_all(&handshake).unwrap();
    let _ = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();

    // Register Quest 3 HMD, Left Controller, inactive Virtual Desktop `HANDL` (which never
    // sends UpdateTrackerStatus(OK) or poses), and SlimeVR's own virtual tracker `human://LEFT_HAND`.
    let add_batch = solarxr::encode_driver_requests(&[
        solarxr::DriverIncoming {
            tx_id: Some(10),
            message: solarxr::DriverRequest::AddTrackerRequest {
                hardware_identifier: "1PASH5D1P17365",
                display_name: Some("Meta Quest 3"),
                manufacturer: Some("Oculus"),
                body_part: 1,
                device_from_hand: None,
            },
        },
        solarxr::DriverIncoming {
            tx_id: Some(11),
            message: solarxr::DriverRequest::AddTrackerRequest {
                hardware_identifier: "1PASH5D1P17365_Controller_Left",
                display_name: Some("Meta Quest 3 (Left Controller)"),
                manufacturer: Some("Oculus"),
                body_part: 18,
                device_from_hand: None,
            },
        },
        solarxr::DriverIncoming {
            tx_id: Some(12),
            message: solarxr::DriverRequest::AddTrackerRequest {
                hardware_identifier: "HANDL",
                display_name: Some("Hand Left"),
                manufacturer: Some("Virtual Desktop"),
                body_part: 18,
                device_from_hand: None,
            },
        },
        solarxr::DriverIncoming {
            tx_id: Some(13),
            message: solarxr::DriverRequest::AddTrackerRequest {
                hardware_identifier: "human://LEFT_HAND",
                display_name: Some("SlimeVR Virtual Tracker"),
                manufacturer: Some("SlimeVR"),
                body_part: 18,
                device_from_hand: None,
            },
        },
    ]);
    driver
        .write_all(&ipc::frame_prefix(add_batch.len()).unwrap())
        .unwrap();
    driver.write_all(&add_batch).unwrap();

    let add_replies = solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap();
    assert_eq!(add_replies.len(), 4);
    let solarxr::DecodedDriverMessage::AddTrackerResponse {
        status: solarxr::AddTrackerStatus::Created,
        tracker_id: hmd_id,
    } = add_replies[0].message
    else {
        panic!("expected Created for HMD: {:?}", add_replies[0]);
    };
    let solarxr::DecodedDriverMessage::AddTrackerResponse {
        status: solarxr::AddTrackerStatus::Created,
        tracker_id: left_id,
    } = add_replies[1].message
    else {
        panic!("expected Created for Left Controller: {:?}", add_replies[1]);
    };
    assert!(matches!(
        add_replies[3].message,
        solarxr::DecodedDriverMessage::AddTrackerResponse {
            status: solarxr::AddTrackerStatus::Error,
            ..
        }
    ));

    // Send a burst of 8 queued UpdateTrackerPosition frames for HMD + status/battery in ONE socket write!
    let mut burst = vec![
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerStatus {
                tracker_id: hmd_id,
                status: 2,
            },
        },
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerBattery {
                tracker_id: hmd_id,
                battery_level: 97,
                charging: true,
            },
        },
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerStatus {
                tracker_id: left_id,
                status: 2,
            },
        },
        solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerPosition {
                tracker_id: left_id,
                rotation: Some([0.0, 0.0, 0.0, 1.0]),
                position: Some([-0.25, 1.1, -0.3]),
                angular_velocity: Some([0.0, 0.0, 0.0]),
                linear_velocity: Some([0.0, 0.0, 0.0]),
                linear_acceleration: Some([1.0, -2.0, 3.0]),
                sample: None,
            },
        },
    ];
    for i in 0..8u8 {
        let jitter = f32::from(i % 2) * 0.002 - 0.001;
        burst.push(solarxr::DriverIncoming {
            tx_id: None,
            message: solarxr::DriverRequest::UpdateTrackerPosition {
                tracker_id: hmd_id,
                rotation: Some([0.0, 0.0, 0.0, 1.0]),
                position: Some([0.0, 1.65, 0.0]),
                angular_velocity: Some([0.0, 0.0, 0.0]),
                linear_velocity: Some([jitter, -jitter, jitter * 0.5]),
                linear_acceleration: Some([0.0, f32::NAN, 1.0]),
                sample: None,
            },
        });
    }
    let mut wire_stream = Vec::new();
    for msg in &burst {
        let encoded = solarxr::encode_driver_requests(std::slice::from_ref(msg));
        ipc::encode(&encoded, &mut wire_stream).unwrap();
    }
    driver.write_all(&wire_stream).unwrap();

    let engine = server.handle();
    let probe = eventually(
        "tracked controller before the Quest grip correction",
        || {
            engine.with_latest_pose_and_fallback(|pair| {
                let (_, meta) = pair?;
                meta.room_head.then_some(meta.room_controllers[0])?
            })
        },
    );
    assert_eq!(probe.position.0, [-0.25, 1.1, -0.3]);
    assert_eq!(probe.rotation.xyzw(), [0.0, 0.0, 0.0, 1.0]);
    let snap = eventually(
        "active HMD and LeftHand overview without phantom HANDL",
        || {
            let overview = engine.latest_overview();
            let has_head = overview
                .trackers
                .iter()
                .any(|t| t.assigned_bone == Some(Bone::Head) && t.accel_mps2.is_some());
            let has_left = overview
                .trackers
                .iter()
                .any(|t| t.assigned_bone == Some(Bone::LeftHand) && t.accel_mps2.is_some());
            (has_head && has_left).then_some(overview)
        },
    );

    // Exactly 2 trackers: Head + LeftHand. Inactive `HANDL` (status never left DISCONNECTED)
    // and `human://LEFT_HAND` must NOT appear as unassigned phantom trackers!
    assert_eq!(
        snap.trackers.len(),
        2,
        "unexpected trackers in overview: {:?}",
        snap.trackers
    );
    assert!(snap.trackers.iter().all(|t| t.assigned_bone.is_some()));

    let head = snap
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(head.battery_pct, Some(0.97));
    assert_eq!(
        head.battery_volts, None,
        "must not fabricate 4.30V on Driver HMD"
    );
    assert_eq!(
        head.accel_mps2,
        Some([0.0, 0.0, 0.0]),
        "IPC burst jitter must not explode dv/dt acceleration"
    );
    assert_eq!(head.continuous_calibration_yaw_deg, Some(0.0));

    let left = snap
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftHand))
        .unwrap();
    assert_eq!(left.continuous_calibration_yaw_deg, Some(0.0));
    assert_eq!(left.accel_mps2, Some([1.0, -2.0, 3.0]));

    drop(driver);
    server.shutdown().unwrap();
}

#[cfg(unix)]
#[test]
fn driver_receives_bone_routing_on_handshake_tracker_assignment_and_rpc_request() {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    use dangofbt_protocol::ipc;

    if run_in_isolated_ipc_dir(
        "driver_receives_bone_routing_on_handshake_tracker_assignment_and_rpc_request",
    ) {
        return;
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let ipc_path = server.ipc_path().unwrap().to_owned();

    let read_bundle = |stream: &mut dyn Read| -> Vec<u8> {
        let mut len = [0u8; 4];
        stream.read_exact(&mut len).unwrap();
        let len = u32::from_le_bytes(len) as usize;
        assert!((4..=ipc::DESKTOP_IPC_MAX_FRAME_BYTES).contains(&len));
        let mut payload = vec![0u8; len - 4];
        stream.read_exact(&mut payload).unwrap();
        payload
    };

    let mut driver = {
        let s = UnixStream::connect(&ipc_path).unwrap();
        s.set_read_timeout(Some(TIMEOUT)).unwrap();
        s.set_write_timeout(Some(TIMEOUT)).unwrap();
        s
    };

    // Initial HandshakeAvailable + HandshakeRequest with bone_mask.
    assert_eq!(
        solarxr::decode_driver_messages(&read_bundle(&mut driver)).unwrap(),
        [solarxr::DecodedDriverOutgoing {
            reply_to: None,
            message: solarxr::DecodedDriverMessage::HandshakeAvailable,
        }]
    );
    let handshake = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(1),
        message: solarxr::DriverRequest::HandshakeRequest {
            driver_name: "SteamVR",
            bone_mask: Some(solarxr::BoneMask {
                body_part: true,
                bone_length: true,
                rotation: true,
                orientation: true,
                head_position: true,
                tail_position: true,
                linear_velocity: false,
                angular_velocity: false,
            }),
            extensions: solarxr::DriverExtensions::NONE,
        },
    }]);
    let mut handshake_frame = Vec::new();
    ipc::encode(&handshake, &mut handshake_frame).unwrap();
    driver.write_all(&handshake_frame).unwrap();

    // Expect HandshakeResponse(Accepted) and immediate automatic BoneRoutingSettingsResponse push.
    let mut saw_handshake = false;
    let mut initial_routing = None;
    let deadline = Instant::now() + TIMEOUT;
    while (!saw_handshake || initial_routing.is_none()) && Instant::now() < deadline {
        let bundle = read_bundle(&mut driver);
        for msg in solarxr::decode_driver_messages(&bundle).unwrap() {
            if matches!(
                msg.message,
                solarxr::DecodedDriverMessage::HandshakeResponse {
                    status: solarxr::HandshakeStatus::Accepted,
                    ..
                }
            ) {
                saw_handshake = true;
            }
        }
        if let Some(rpc) = solarxr::decode_bone_routing_responses(&bundle)
            .unwrap()
            .into_iter()
            .next()
        {
            initial_routing = Some(rpc);
        }
    }
    assert!(saw_handshake, "missing HandshakeResponse(Accepted)");
    let initial_routing = initial_routing.expect("missing initial BoneRoutingSettingsResponse");
    assert!(initial_routing.automatic);
    assert!(!initial_routing.routes.is_empty());
    assert!(
        initial_routing
            .routes
            .iter()
            .all(|(_, outs)| outs.is_empty())
    );
    assert!(initial_routing.output_states.contains(&(
        solarxr::RoutingOutput::Driver,
        solarxr::RoutingOutputState::Active
    )));

    // Register a physical UDP tracker and assign it to Bone::Hip.
    let engine = server.handle();
    let udp_ingress = server.mint_ingress(TransportOrigin::Udp);
    let hip_channel = LiveChannel {
        session: udp_ingress.open_session().unwrap(),
        channel: ChannelIndex(0),
    };
    udp_ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel: hip_channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "aa:aa:aa:aa:aa:aa".into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
    let at = udp_ingress.now();
    udp_ingress
        .try_push_sample(
            hip_channel,
            RawSample {
                captured_at: at,
                pose_time: PoseTime(at.0),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();
    let hip_key = eventually("physical hip tracker discovered", || {
        let overview = engine.latest_overview();
        overview
            .trackers
            .iter()
            .find(|t| {
                !matches!(
                    t.identity,
                    TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. })
                )
            })
            .map(|t| t.key)
    });
    engine
        .submit_command(Command::AssignTracker {
            tracker: hip_key,
            epoch: engine.latest_overview().profile_epoch,
            bone: Some(Bone::Hip),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    // DriverPeer::poll_outgoing must automatically push updated BoneRoutingSettingsResponse with Hip -> Driver.
    let mut pushed_hip = false;
    let deadline = Instant::now() + TIMEOUT;
    while !pushed_hip && Instant::now() < deadline {
        let bundle = read_bundle(&mut driver);
        for routing in solarxr::decode_bone_routing_responses(&bundle).unwrap() {
            if routing.reply_to.is_none()
                && routing.routes.iter().any(|(bone, outs)| {
                    *bone == Bone::Hip && outs.contains(&solarxr::RoutingOutput::Driver)
                })
            {
                pushed_hip = true;
                break;
            }
        }
    }
    assert!(
        pushed_hip,
        "expected pushed BoneRoutingSettingsResponse with Hip -> Driver"
    );

    // Also verify explicit BoneRoutingSettingsRequest (RpcMessage = 111) with tx_id = 99.
    let rpc_req = solarxr::encode_bone_routing_request(Some(99));
    let mut req_frame = Vec::new();
    ipc::encode(&rpc_req, &mut req_frame).unwrap();
    driver.write_all(&req_frame).unwrap();

    let mut rpc_reply = None;
    let deadline = Instant::now() + TIMEOUT;
    while rpc_reply.is_none() && Instant::now() < deadline {
        let bundle = read_bundle(&mut driver);
        for routing in solarxr::decode_bone_routing_responses(&bundle).unwrap() {
            if routing.reply_to == Some(99) {
                rpc_reply = Some(routing);
                break;
            }
        }
    }
    let rpc_reply = rpc_reply.expect("expected BoneRoutingSettingsResponse for tx_id=99");
    assert!(
        rpc_reply.routes.iter().any(
            |(bone, outs)| *bone == Bone::Hip && outs.contains(&solarxr::RoutingOutput::Driver)
        )
    );

    drop(driver);
    server.shutdown().unwrap();
}

#[test]
fn desktop_ipc_processes_fire_and_forget_and_half_closed_solarxr_requests() {
    #[cfg(unix)]
    use std::net::Shutdown;
    #[cfg(unix)]
    use std::os::unix::net::UnixStream;

    use dangofbt_protocol::ipc;

    if run_in_isolated_ipc_dir(
        "desktop_ipc_processes_fire_and_forget_and_half_closed_solarxr_requests",
    ) {
        return;
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    seed_solarxr_tracker(&server);
    let engine = server.handle();
    let path = server.ipc_path().unwrap().to_owned();
    assert!(
        engine.persistent_snapshot().settings().driver_enabled(),
        "default config must enable driver so HandshakeAvailable is queued on accept"
    );

    // 1. Fire-and-forget ResetRequest without reading HandshakeAvailable (SlimeVR-Server#1974).
    let mut reset_frame = Vec::new();
    ipc::encode(
        &solarxr::encode_reset_request(Some(1), solarxr::ResetType::Full, &[], None),
        &mut reset_frame,
    )
    .unwrap();
    for round in 0..8 {
        let before = engine.latest_overview().last_reset.map_or(0, |r| r.seq);
        #[cfg(unix)]
        {
            let mut client = UnixStream::connect(&path).unwrap();
            client.write_all(&reset_frame).unwrap();
            drop(client);
        }
        #[cfg(windows)]
        {
            let mut client = dangofbt_host::connect_desktop_ipc(&path).unwrap();
            client.write_all(&reset_frame).unwrap();
            drop(client);
        }
        eventually(&format!("fire-and-forget IPC reset round {round}"), || {
            engine
                .latest_overview()
                .last_reset
                .filter(|r| r.seq > before)
        });
    }

    // 2. Fire-and-forget delayed ResetRequest still executes after immediate disconnect.
    let before_delayed = engine.latest_overview().last_reset.map_or(0, |r| r.seq);
    let mut delayed_frame = Vec::new();
    ipc::encode(
        &solarxr::encode_reset_request(Some(2), solarxr::ResetType::Yaw, &[], Some(0.06)),
        &mut delayed_frame,
    )
    .unwrap();
    #[cfg(unix)]
    {
        let mut client = UnixStream::connect(&path).unwrap();
        client.write_all(&delayed_frame).unwrap();
        drop(client);
    }
    #[cfg(windows)]
    {
        let mut client = dangofbt_host::connect_desktop_ipc(&path).unwrap();
        client.write_all(&delayed_frame).unwrap();
        drop(client);
    }
    let delayed = eventually("fire-and-forget delayed IPC reset", || {
        engine
            .latest_overview()
            .last_reset
            .filter(|r| r.seq > before_delayed)
    });
    assert_eq!(delayed.kind, dangofbt_state::ResetFeedbackKind::Yaw);

    // 3. Half-closed client (shutdown Write) still receives its Heartbeat reply.
    #[cfg(unix)]
    {
        let mut client = UnixStream::connect(&path).unwrap();
        client.set_read_timeout(Some(TIMEOUT)).unwrap();
        client.set_write_timeout(Some(TIMEOUT)).unwrap();
        let mut len = [0u8; 4];
        client.read_exact(&mut len).unwrap();
        let mut announce = vec![0u8; u32::from_le_bytes(len) as usize - 4];
        client.read_exact(&mut announce).unwrap();

        let mut hb = Vec::new();
        ipc::encode(&wire_fixture(HEARTBEAT_LEGACY), &mut hb).unwrap();
        client.write_all(&hb).unwrap();
        client.shutdown(Shutdown::Write).unwrap();

        client.read_exact(&mut len).unwrap();
        let mut reply = vec![0u8; u32::from_le_bytes(len) as usize - 4];
        client.read_exact(&mut reply).unwrap();
        assert_heartbeat(&reply, WireVersion::Legacy);
    }

    server.shutdown().unwrap();
}

#[test]
fn solarxr_websocket_drains_buffered_frames_after_immediate_close() {
    const UPGRADE: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\n\
        Connection: keep-alive, Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
        Sec-WebSocket-Version: 13\r\n\r\n";
    const MASK: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

    fn append_masked(out: &mut Vec<u8>, opcode: u8, payload: &[u8]) {
        let len = payload.len();
        out.push(opcode);
        match len {
            0..=125 => out.push(0x80 | len as u8),
            126..=65_535 => {
                out.push(0xfe);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            }
            _ => {
                out.push(0xff);
                out.extend_from_slice(&(len as u64).to_be_bytes());
            }
        }
        out.extend_from_slice(&MASK);
        out.extend(
            payload
                .iter()
                .enumerate()
                .map(|(i, byte)| byte ^ MASK[i % 4]),
        );
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        solarxr_ws_port: Some(0),
        ..dir.options()
    })
    .unwrap();
    let engine = server.handle();
    let addr = server.solarxr_ws_addr().unwrap();

    for round in 0..5 {
        let before = engine.latest_overview().last_reset.map_or(0, |r| r.seq);
        let mut stream = connect_tcp(addr);
        stream.write_all(UPGRADE).unwrap();
        let mut reader = BufReader::new(stream);
        let mut header = String::new();
        loop {
            let start = header.len();
            assert_ne!(reader.read_line(&mut header).unwrap(), 0);
            if &header[start..] == "\r\n" {
                break;
            }
        }
        assert!(header.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));

        // Send a Heartbeat (triggers an outbound reply write that may fail once the peer closes)
        // followed immediately by a ResetRequest, then drop the TCP stream without reading.
        let mut batch = Vec::new();
        append_masked(&mut batch, 0x82, &wire_fixture(HEARTBEAT_REWRITE));
        append_masked(
            &mut batch,
            0x82,
            &solarxr::encode_reset_request(Some(round + 1), solarxr::ResetType::Full, &[], None),
        );
        reader.get_mut().write_all(&batch).unwrap();
        drop(reader);

        eventually(&format!("fire-and-forget WS reset round {round}"), || {
            engine
                .latest_overview()
                .last_reset
                .filter(|r| r.seq > before)
        });
    }

    server.shutdown().unwrap();
}

#[test]
fn keep_output_on_exit_handoff_consumed_once_and_restores_staggered_hid_trackers() {
    let dir = TempDir::new();
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x71, 0x72, 0x73, 0x74, 0x75, 0x76],
    };
    let chest_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x81, 0x82, 0x83, 0x84, 0x85, 0x86],
    };
    let handoff_path = dir.path().join("session_handoff.json");

    // First session: enable keepOutputOnExit, calibrate two HID trackers, shut down cleanly.
    {
        let server = RunningServer::start(dir.options()).unwrap();
        let engine = server.handle();
        assert!(matches!(
            engine
                .submit_command(Command::SetEngineSetting {
                    key: "driverKeepOutputOnExit".into(),
                    json: "true".into(),
                })
                .unwrap()
                .wait_blocking(),
            Ok(CommandReceipt::Applied { .. })
        ));
        assert!(matches!(
            engine
                .submit_command(Command::SetEngineSetting {
                    key: "mountingMethod".into(),
                    json: "\"pose\"".into(),
                })
                .unwrap()
                .wait_blocking(),
            Ok(CommandReceipt::Applied { .. })
        ));

        let drv = server.mint_ingress(TransportOrigin::Driver);
        let hid = server.mint_ingress(TransportOrigin::HidLegacy);
        let ch_head = LiveChannel {
            session: drv.open_session().unwrap(),
            channel: ChannelIndex(0),
        };
        let hid_session = hid.open_session().unwrap();
        let ch_hip = LiveChannel {
            session: hid_session,
            channel: ChannelIndex(0),
        };
        let ch_chest = LiveChannel {
            session: hid_session,
            channel: ChannelIndex(1),
        };
        drv.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: ch_head,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-test".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
        for (ch, id) in [(ch_hip, &hip_id), (ch_chest, &chest_id)] {
            hid.push_lifecycle(IngressEvent::TrackerRegistered {
                channel: ch,
                identity: TrackerIdentity::Persistent(id.clone()),
                meta: TrackerHardwareMeta {
                    imu_type: 3,
                    ..TrackerHardwareMeta::default()
                },
            })
            .unwrap();
        }
        let (hip_key, chest_key) = eventually("both HID trackers registered", || {
            let ov = engine.latest_overview();
            let hip = ov
                .trackers
                .iter()
                .find(|r| r.identity == TrackerIdentity::Persistent(hip_id.clone()))?
                .key;
            let chest = ov
                .trackers
                .iter()
                .find(|r| r.identity == TrackerIdentity::Persistent(chest_id.clone()))?
                .key;
            Some((hip, chest))
        });
        let epoch = engine.latest_overview().profile_epoch;
        for (key, bone) in [(hip_key, Bone::Hip), (chest_key, Bone::UpperChest)] {
            assert!(matches!(
                engine
                    .submit_command(Command::AssignTracker {
                        tracker: key,
                        epoch,
                        bone: Some(bone),
                    })
                    .unwrap()
                    .wait_blocking(),
                Ok(CommandReceipt::Applied { .. })
            ));
        }

        let now = drv.now();
        drv.try_push_sample(
            ch_head,
            RawSample {
                captured_at: now,
                pose_time: PoseTime(now.0),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(Point::new(0.0, 1.7, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();
        let q_stand = [0.0, 0.382_683_43, 0.0, 0.923_879_5];
        for ch in [ch_hip, ch_chest] {
            hid.try_push_sample(
                ch,
                RawSample {
                    captured_at: now,
                    pose_time: PoseTime(now.0),
                    rotation: Some(RawRotation::from_wire_xyzw(q_stand)),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
        }
        assert!(matches!(
            engine
                .submit_command(Command::Reset(ResetKind::Full))
                .unwrap()
                .wait_blocking(),
            Ok(CommandReceipt::Applied { .. })
        ));
        eventually("live handoff contains both calibrated trackers", || {
            let raw = std::fs::read_to_string(&handoff_path).ok()?;
            let saved = dangofbt_engine::SessionHandoff::from_json(&raw).ok()?;
            (saved.trackers.len() == 2).then_some(())
        });
        let q_ski = [0.271_440_45, 0.368_336_05, -0.112_434_33, 0.889_238_8];
        for ch in [ch_hip, ch_chest] {
            let t = hid.now();
            hid.try_push_sample(
                ch,
                RawSample {
                    captured_at: t,
                    pose_time: PoseTime(t.0),
                    rotation: Some(RawRotation::from_wire_xyzw(q_ski)),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
        }
        assert!(matches!(
            engine
                .submit_command(Command::Reset(ResetKind::MountingPose { parts: None }))
                .unwrap()
                .wait_blocking(),
            Ok(CommandReceipt::Applied { .. })
        ));
        server.shutdown().unwrap();
    }

    assert!(
        handoff_path.exists(),
        "clean shutdown with keepOutputOnExit=true must write session_handoff.json"
    );

    // Second session: startup consumes & deletes session_handoff.json; two HID trackers reconnect
    // in staggered batches and both clear FullReset warning.
    {
        let server = RunningServer::start(dir.options()).unwrap();
        assert!(
            !handoff_path.exists(),
            "session_handoff.json must be deleted on startup for single-use semantics"
        );
        let engine = server.handle();
        let hid = server.mint_ingress(TransportOrigin::HidLegacy);
        let hid_session = hid.open_session().unwrap();
        let ch_hip = LiveChannel {
            session: hid_session,
            channel: ChannelIndex(0),
        };
        let ch_chest = LiveChannel {
            session: hid_session,
            channel: ChannelIndex(1),
        };

        // Batch 1: hip reconnects first.
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: ch_hip,
            identity: TrackerIdentity::Persistent(hip_id.clone()),
            meta: TrackerHardwareMeta {
                imu_type: 3,
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
        eventually(
            "first staggered HID tracker restored without FullReset warning",
            || {
                let ov = engine.latest_overview();
                let has_hip = ov
                    .trackers
                    .iter()
                    .any(|r| r.identity == TrackerIdentity::Persistent(hip_id.clone()));
                let cl = engine.checklist_snapshot();
                (has_hip && cl.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit() == 0)
                    .then_some(())
            },
        );

        // Batch 2: chest reconnects later.
        thread::sleep(Duration::from_millis(25));
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: ch_chest,
            identity: TrackerIdentity::Persistent(chest_id.clone()),
            meta: TrackerHardwareMeta {
                imu_type: 3,
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
        eventually(
            "second staggered HID tracker restored without FullReset warning",
            || {
                let ov = engine.latest_overview();
                let has_both = ov
                    .trackers
                    .iter()
                    .any(|r| r.identity == TrackerIdentity::Persistent(chest_id.clone()));
                let cl = engine.checklist_snapshot();
                (has_both && cl.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit() == 0)
                    .then_some(())
            },
        );
        server.shutdown().unwrap();
    }
}

#[cfg(unix)]
#[test]
fn desktop_ipc_dual_listener_serves_primary_and_compat_and_handles_occupied_or_disabled() {
    use dangofbt_protocol::ipc;
    use std::os::unix::net::{UnixListener, UnixStream};

    const CHILD_MODE: &str = "DANGOFBT_IPC_DUAL_TEST_MODE";

    fn read_bundle(stream: &mut impl Read) -> Vec<u8> {
        let mut header = [0; 4];
        stream.read_exact(&mut header).unwrap();
        let len = u32::from_le_bytes(header) as usize;
        assert!((4..=ipc::DESKTOP_IPC_MAX_FRAME_BYTES).contains(&len));
        let mut payload = vec![0; len - 4];
        stream.read_exact(&mut payload).unwrap();
        payload
    }

    fn write_bundle(stream: &mut impl Write, payload: &[u8]) {
        let mut frame = Vec::new();
        ipc::encode(payload, &mut frame).unwrap();
        stream.write_all(&frame).unwrap();
    }

    fn connect_unix(path: &std::path::Path) -> UnixStream {
        let stream = UnixStream::connect(path).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        stream.set_write_timeout(Some(TIMEOUT)).unwrap();
        stream
    }

    match std::env::var(CHILD_MODE).ok().as_deref() {
        None => {
            for mode in ["dual", "occupied", "disabled"] {
                let sock_dir = TempDir::new();
                let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
                cmd.args([
                    "--exact",
                    "desktop_ipc_dual_listener_serves_primary_and_compat_and_handles_occupied_or_disabled",
                    "--nocapture",
                ])
                .env(CHILD_MODE, mode)
                .env("DANGOFBT_SOCKET_DIR", sock_dir.path())
                .env_remove("SLIMEVR_SOCKET_DIR")
                .env_remove("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT");
                if mode == "disabled" {
                    cmd.env("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT", "1");
                }
                let output = cmd.output().unwrap();
                assert!(
                    output.status.success(),
                    "dual IPC child mode '{mode}' failed:\n{}\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr),
                );
            }
        }
        Some("dual") => {
            let dir = TempDir::new();
            let server = RunningServer::start(HostOptions {
                enable_desktop_ipc: true,
                ..dir.options()
            })
            .unwrap();
            let primary_path = server.ipc_path().unwrap().to_owned();
            let compat_path = server
                .ipc_compat_path()
                .expect("compat SlimeVRRpc listener should be active")
                .to_owned();
            assert_eq!(
                primary_path.file_name().and_then(|n| n.to_str()),
                Some(dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME)
            );
            assert_eq!(
                compat_path.file_name().and_then(|n| n.to_str()),
                Some(dangofbt_protocol::SLIMEVR_COMPAT_IPC_SOCKET_NAME)
            );

            // Connect one client to primary DangoFBTRpc and one to compat SlimeVRRpc.
            let mut primary_client = connect_unix(&primary_path);
            let mut compat_client = connect_unix(&compat_path);
            let _ = read_bundle(&mut primary_client);
            let _ = read_bundle(&mut compat_client);

            // Both endpoints serve SolarXR RPC heartbeats.
            write_bundle(&mut primary_client, &wire_fixture(HEARTBEAT_REWRITE));
            assert_heartbeat(&read_bundle(&mut primary_client), WireVersion::Rewrite);
            write_bundle(&mut compat_client, &wire_fixture(HEARTBEAT_LEGACY));
            assert_heartbeat(&read_bundle(&mut compat_client), WireVersion::Legacy);

            // Both endpoints share the same DriverRegistry: duplicate driver name on compat is rejected.
            let hs = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
                tx_id: Some(1),
                message: solarxr::DriverRequest::HandshakeRequest {
                    driver_name: "SteamVR",
                    bone_mask: None,
                    extensions: solarxr::DriverExtensions::dangofbt(
                        solarxr::DRIVER_EXT_FALLBACK_V1,
                    ),
                },
            }]);
            write_bundle(&mut primary_client, &hs);
            let reply1 =
                solarxr::decode_driver_messages(&read_bundle(&mut primary_client)).unwrap();
            assert!(matches!(
                reply1[0].message,
                solarxr::DecodedDriverMessage::HandshakeResponse {
                    status: solarxr::HandshakeStatus::Accepted,
                    ..
                }
            ));

            write_bundle(&mut compat_client, &hs);
            let reply2 = solarxr::decode_driver_messages(&read_bundle(&mut compat_client)).unwrap();
            assert!(matches!(
                reply2[0].message,
                solarxr::DecodedDriverMessage::HandshakeResponse {
                    status: solarxr::HandshakeStatus::RejectedDuplicate,
                    ..
                }
            ));

            server.shutdown().unwrap();
            assert!(!primary_path.exists());
            assert!(!compat_path.exists());
        }
        Some("occupied") => {
            let dir = TempDir::new();
            let compat_path = dangofbt_host::desktop_ipc_compat_socket_path(dir.path());
            let _foreign = UnixListener::bind(&compat_path).unwrap();

            let server = RunningServer::start(HostOptions {
                enable_desktop_ipc: true,
                ..dir.options()
            })
            .unwrap();
            let primary_path = server.ipc_path().unwrap().to_owned();
            assert!(
                server.ipc_compat_path().is_none(),
                "occupied SlimeVRRpc should not fail startup and should leave compat_path None"
            );

            let mut client = connect_unix(&primary_path);
            let _ = read_bundle(&mut client);
            write_bundle(&mut client, &wire_fixture(HEARTBEAT_REWRITE));
            assert_heartbeat(&read_bundle(&mut client), WireVersion::Rewrite);

            server.shutdown().unwrap();
            assert!(!primary_path.exists());
            assert!(
                compat_path.exists(),
                "shutdown must never unlink a foreign SlimeVRRpc socket"
            );
        }
        Some("disabled") => {
            let dir = TempDir::new();
            let compat_path = dangofbt_host::desktop_ipc_compat_socket_path(dir.path());
            let server = RunningServer::start(HostOptions {
                enable_desktop_ipc: true,
                ..dir.options()
            })
            .unwrap();
            assert!(server.ipc_path().is_some());
            assert!(server.ipc_compat_path().is_none());
            assert!(!compat_path.exists());
            server.shutdown().unwrap();
        }
        Some(other) => panic!("unexpected mode: {other}"),
    }
}

mod solarxr_client {
    use super::*;

    const UPGRADE: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\n\
        Connection: keep-alive, Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
        Sec-WebSocket-Version: 13\r\n\r\n";
    const MASK: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

    pub(super) fn send_ws_binary(stream: &mut BufReader<TcpStream>, payload: &[u8]) {
        let mut out = Vec::with_capacity(payload.len() + 14);
        out.push(0x82);
        let len = payload.len();
        match len {
            0..=125 => out.push(0x80 | len as u8),
            126..=65_535 => {
                out.push(0xfe);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            }
            _ => {
                out.push(0xff);
                out.extend_from_slice(&(len as u64).to_be_bytes());
            }
        }
        out.extend_from_slice(&MASK);
        out.extend(
            payload
                .iter()
                .enumerate()
                .map(|(i, byte)| byte ^ MASK[i % 4]),
        );
        stream.get_mut().write_all(&out).unwrap();
    }

    pub(super) fn connect_ws(addr: SocketAddr) -> BufReader<TcpStream> {
        let mut stream = connect_tcp(addr);
        stream.write_all(UPGRADE).unwrap();
        let mut reader = BufReader::new(stream);
        let mut response = String::new();
        loop {
            let start = response.len();
            assert_ne!(reader.read_line(&mut response).unwrap(), 0);
            if &response[start..] == "\r\n" {
                break;
            }
        }
        assert!(response.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));
        reader
    }

    pub(super) fn read_ws_binary(stream: &mut BufReader<TcpStream>) -> Vec<u8> {
        let mut header = [0; 2];
        stream.read_exact(&mut header).unwrap();
        assert_eq!(header[0], 0x82);
        let len = match header[1] {
            len @ 0..=125 => u64::from(len),
            126 => {
                let mut len = [0; 2];
                stream.read_exact(&mut len).unwrap();
                u64::from(u16::from_be_bytes(len))
            }
            127 => {
                let mut len = [0; 8];
                stream.read_exact(&mut len).unwrap();
                u64::from_be_bytes(len)
            }
            other => panic!("unexpected ws len byte: {other}"),
        };
        let mut data = vec![0; len as usize];
        stream.read_exact(&mut data).unwrap();
        data
    }
}

#[test]
fn solarxr_ws_dual_port_serves_both_shares_driver_registry_and_ignores_compat_addr_in_use() {
    use solarxr_client::{connect_ws, read_ws_binary, send_ws_binary};
    use std::net::TcpListener;

    // 1. Both primary and compat WS ports bind, serve requests, and share DriverRegistry.
    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        solarxr_ws_port: Some(0),
        solarxr_ws_compat_port: Some(0),
        ..dir.options()
    })
    .unwrap();
    let primary_addr = server.solarxr_ws_addr().expect("primary WS bound");
    let compat_addr = server.solarxr_ws_compat_addr().expect("compat WS bound");
    assert_ne!(primary_addr.port(), compat_addr.port());

    let mut primary_ws = connect_ws(primary_addr);
    let mut compat_ws = connect_ws(compat_addr);
    send_ws_binary(&mut primary_ws, &wire_fixture(HEARTBEAT_REWRITE));
    assert_heartbeat(&read_ws_binary(&mut primary_ws), WireVersion::Rewrite);
    send_ws_binary(&mut compat_ws, &wire_fixture(HEARTBEAT_LEGACY));
    assert_heartbeat(&read_ws_binary(&mut compat_ws), WireVersion::Legacy);

    let hs = solarxr::encode_driver_requests(&[solarxr::DriverIncoming {
        tx_id: Some(1),
        message: solarxr::DriverRequest::HandshakeRequest {
            driver_name: "Monado",
            bone_mask: None,
            extensions: solarxr::DriverExtensions::NONE,
        },
    }]);
    send_ws_binary(&mut primary_ws, &hs);
    let accepted = solarxr::decode_driver_messages(&read_ws_binary(&mut primary_ws)).unwrap();
    assert!(matches!(
        accepted[0].message,
        solarxr::DecodedDriverMessage::HandshakeResponse {
            status: solarxr::HandshakeStatus::Accepted,
            ..
        }
    ));

    send_ws_binary(&mut compat_ws, &hs);
    let dup = solarxr::decode_driver_messages(&read_ws_binary(&mut compat_ws)).unwrap();
    assert!(matches!(
        dup[0].message,
        solarxr::DecodedDriverMessage::HandshakeResponse {
            status: solarxr::HandshakeStatus::RejectedDuplicate,
            ..
        }
    ));
    server.shutdown().unwrap();

    // 2. If compat WS port is already occupied (AddrInUse), startup still succeeds on primary.
    let blocker = TcpListener::bind("127.0.0.1:0").unwrap();
    let occupied_port = blocker.local_addr().unwrap().port();
    let dir2 = TempDir::new();
    let server2 = RunningServer::start(HostOptions {
        solarxr_ws_port: Some(0),
        solarxr_ws_compat_port: Some(occupied_port),
        ..dir2.options()
    })
    .unwrap();
    let primary_addr2 = server2.solarxr_ws_addr().expect("primary WS bound");
    assert!(
        server2.solarxr_ws_compat_addr().is_none(),
        "occupied compat WS port must be skipped without failing startup"
    );
    let mut primary_ws2 = connect_ws(primary_addr2);
    send_ws_binary(&mut primary_ws2, &wire_fixture(HEARTBEAT_REWRITE));
    assert_heartbeat(&read_ws_binary(&mut primary_ws2), WireVersion::Rewrite);
    server2.shutdown().unwrap();
    drop(blocker);
}

#[cfg(all(any(unix, windows), feature = "transport-slimenrf-legacy"))]
#[test]
fn desktop_ipc_forwards_hid_reports_as_they_arrive() {
    #[cfg(unix)]
    use std::os::unix::net::UnixStream;

    use dangofbt_host::hid_receiver::{HidDeviceTransport, HidReceiverLoop};
    use dangofbt_protocol::hid::HID_REPORT_SIZE;
    use dangofbt_protocol::ipc::{self, DESKTOP_IPC_MAX_FRAME_BYTES};
    use dangofbt_protocol::ipc_hid::{self, MAGIC, code, op, status};
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    const SERIAL: &str = "ipc-e2e-receiver";
    // A legacy v2 motion packet (type 7) the decoder accepts and turns into tracker samples.
    const MOTION: [u8; 16] = [
        7, 4, 1, 1, 0x23, 0, 3, 0x0c, 0xe0, 0x80, 0, 0x80, 0xff, 0x40, 0, 0x32,
    ];
    // An idle desktop IPC loop polls every 50 ms; a wake delivers far sooner.
    const WOKE_DELIVERY: Duration = Duration::from_millis(15);

    type RecordedWrite = (Instant, Vec<u8>);

    /// A receiver that emits one motion packet per tick (or a silent non-matching
    /// report when `unmatched_ticks` advances), and times out like a real read.
    struct Ticking {
        /// Matching motion reports the test asked for.
        ticks: Arc<AtomicU64>,
        /// Matching reports emitted so far.
        emitted: u64,
        /// Non-matching reports asked for (breaks out of `read_report` without
        /// matching the client's subscription filter, isolating `SEND` wakeup).
        unmatched_ticks: Arc<AtomicU64>,
        unmatched_emitted: u64,
        handshaked: bool,
        stop: Arc<AtomicBool>,
        writes: Arc<Mutex<Vec<RecordedWrite>>>,
        /// When each report was read, for the delivery delay.
        arrivals: Arc<Mutex<Vec<Instant>>>,
    }

    impl HidDeviceTransport for Ticking {
        fn read_report(
            &mut self,
            buf: &mut [u8; HID_REPORT_SIZE],
            _: Duration,
        ) -> io::Result<usize> {
            buf.fill(0);
            if !self.handshaked {
                self.handshaked = true;
                buf[..8].copy_from_slice(&[255, 3, 1, 2, 3, 4, 5, 6]);
                buf[16..18].copy_from_slice(&[3, 3]);
                return Ok(32);
            }
            let give_up = Instant::now() + Duration::from_millis(100);
            while Instant::now() < give_up {
                if self.stop.load(Ordering::SeqCst) {
                    return Ok(0);
                }
                if self.emitted < self.ticks.load(Ordering::SeqCst) {
                    self.emitted += 1;
                    self.arrivals.lock().unwrap().push(Instant::now());
                    buf[..16].copy_from_slice(&MOTION);
                    return Ok(16);
                }
                if self.unmatched_emitted < self.unmatched_ticks.load(Ordering::SeqCst) {
                    self.unmatched_emitted += 1;
                    buf[0] = 0x55;
                    return Ok(16);
                }
                thread::sleep(Duration::from_millis(1));
            }
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes
                .lock()
                .unwrap()
                .push((Instant::now(), buf.to_vec()));
            Ok(buf.len())
        }

        fn usb_ids(&self) -> Option<(u16, u16)> {
            Some((0x1209, 0x7690))
        }

        fn serial_number(&self) -> Option<&str> {
            Some(SERIAL)
        }
    }

    fn read_bundle(reader: &mut impl Read) -> Vec<u8> {
        let mut len = [0; 4];
        reader.read_exact(&mut len).unwrap();
        let len = u32::from_le_bytes(len) as usize;
        assert!((4..=DESKTOP_IPC_MAX_FRAME_BYTES).contains(&len));
        let mut payload = vec![0; len - 4];
        reader.read_exact(&mut payload).unwrap();
        payload
    }

    /// The next HID forwarding frame, as (op, body); driver traffic is skipped.
    fn read_hid(reader: &mut impl Read) -> (u8, Vec<u8>) {
        loop {
            let payload = read_bundle(reader);
            if ipc_hid::is_frame(&payload) {
                return (payload[MAGIC.len()], payload[MAGIC.len() + 1..].to_vec());
            }
        }
    }

    fn request(writer: &mut impl Write, op: u8, body: &[u8]) {
        let mut payload = MAGIC.to_vec();
        payload.push(op);
        payload.extend_from_slice(body);
        let mut frame = Vec::new();
        ipc::encode(&payload, &mut frame).unwrap();
        writer.write_all(&frame).unwrap();
    }

    fn u32_at(body: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(body[at..at + 4].try_into().unwrap())
    }

    /// A request naming the receiver.
    fn to_device(tag: u8) -> Vec<u8> {
        let mut body = vec![tag, 0, 0, 0, SERIAL.len() as u8];
        body.extend_from_slice(SERIAL.as_bytes());
        body
    }

    if run_in_isolated_ipc_dir("desktop_ipc_forwards_hid_reports_as_they_arrive") {
        return;
    }

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let path = server.ipc_path().unwrap().to_owned();
    #[cfg(unix)]
    let connect = || {
        let client = UnixStream::connect(&path).unwrap();
        client.set_read_timeout(Some(TIMEOUT)).unwrap();
        client.set_write_timeout(Some(TIMEOUT)).unwrap();
        client
    };
    #[cfg(windows)]
    let connect = || {
        let client = dangofbt_host::connect_desktop_ipc(&path).unwrap();
        client.set_timeout(TIMEOUT).unwrap();
        client
    };

    let ticks = Arc::new(AtomicU64::new(0));
    let unmatched_ticks = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let writes = Arc::new(Mutex::new(Vec::new()));
    let arrivals = Arc::new(Mutex::new(Vec::new()));
    let runtime = HidReceiverLoop::new(&server);
    let device = Ticking {
        ticks: Arc::clone(&ticks),
        emitted: 0,
        unmatched_ticks: Arc::clone(&unmatched_ticks),
        unmatched_emitted: 0,
        handshaked: false,
        stop: Arc::clone(&stop),
        writes: Arc::clone(&writes),
        arrivals: Arc::clone(&arrivals),
    };
    let worker_stop = Arc::clone(&stop);
    let worker = thread::spawn(move || {
        runtime
            .run(device, || worker_stop.load(Ordering::SeqCst))
            .unwrap()
    });

    let mut client = connect();
    // Every client is offered the driver handshake; a forwarding client skips it.
    let announce = read_bundle(&mut client);
    assert!(
        !ipc_hid::is_frame(&announce),
        "driver traffic must never look like HID forwarding: {announce:02x?}"
    );

    let listed = eventually("the receiver to be listed", || {
        request(&mut client, op::LIST, &[]);
        let (op, body) = read_hid(&mut client);
        assert_eq!(op, op::DEVICES);
        (body[0] == 1).then_some(body)
    });
    assert_eq!(&listed[2..2 + SERIAL.len()], SERIAL.as_bytes());

    let mut subscribe = to_device(1);
    // Every report whose first byte is 7 (legacy v2 motion packet type 7).
    subscribe.extend_from_slice(&[1, 0, 255, 7]);
    request(&mut client, op::SUBSCRIBE, &subscribe);
    let (op, body) = read_hid(&mut client);
    assert_eq!(op, op::SUBSCRIBED);
    assert_eq!(u32_at(&body, 0), 1);
    let id = u32_at(&body, 4);

    // The loop sleeps between its idle polls: each report must wake it.
    let mut latencies = Vec::new();
    for _ in 0..40 {
        thread::sleep(Duration::from_millis(70));
        let before = arrivals.lock().unwrap().len();
        ticks.fetch_add(1, Ordering::SeqCst);
        let arrival = eventually("the receiver thread to read the report", || {
            arrivals.lock().unwrap().get(before).copied()
        });
        let (op, body) = read_hid(&mut client);
        latencies.push(arrival.elapsed());
        assert_eq!(op, op::REPORTS);
        assert_eq!(u32_at(&body, 0), id);
        assert_eq!(
            &body[4..10],
            &[0, 0, 0, 0, 0, 1],
            "open, nothing lost, one report"
        );
        assert_eq!(body[10], 16);
        assert_eq!(&body[11..], &MOTION);
    }
    latencies.sort();
    let median = latencies[latencies.len() / 2];
    println!("HID report delivery over the socket, median: {median:?}");
    assert!(
        median < WOKE_DELIVERY,
        "the desktop IPC loop was not woken for HID reports: median {median:?}"
    );
    let engine = server.handle();
    eventually(
        "the host decoder to update a tracker while forwarding",
        || (!engine.overview_snapshot().trackers.is_empty()).then_some(()),
    );

    // Completing a SEND must also wake the idle desktop IPC loop instead of
    // waiting for the 50 ms idle poll.
    let mut send_latencies = Vec::new();
    for tag in 2u8..12 {
        thread::sleep(Duration::from_millis(70));
        let mut send = to_device(tag);
        send.extend_from_slice(&[0xf0, tag]);
        request(&mut client, op::SEND, &send);
        // Break out of read_report with a non-matching report so only the SEND
        // completion can wake the desktop IPC loop.
        thread::sleep(Duration::from_millis(5));
        unmatched_ticks.fetch_add(1, Ordering::SeqCst);
        let (op, body) = read_hid(&mut client);
        let done_at = Instant::now();
        assert_eq!(op, op::SENT);
        assert_eq!(&body, &[tag, 0, 0, 0, status::WRITTEN, 2, 0, 0, 0]);
        let wrote_at = writes
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(_, w)| w.as_slice() == [0xf0, tag])
            .expect("the queued report was written by the receiver thread")
            .0;
        send_latencies.push(done_at.saturating_duration_since(wrote_at));
    }
    send_latencies.sort();
    let send_median = send_latencies[send_latencies.len() / 2];
    println!("HID SENT delivery over the socket, median: {send_median:?}");
    assert!(
        send_median < WOKE_DELIVERY,
        "the desktop IPC loop was not woken for SENT outcomes: median {send_median:?}"
    );

    // The receiver's end reaches the client, and ends its subscription.
    stop.store(true, Ordering::SeqCst);
    worker.join().unwrap();
    let (op, body) = read_hid(&mut client);
    assert_eq!(op, op::REPORTS);
    assert_eq!(u32_at(&body, 0), id);
    assert_eq!(&body[4..], &[ipc_hid::REPORTS_CLOSED, 0, 0, 0, 0, 0]);
    request(&mut client, op::UNSUBSCRIBE, &id.to_le_bytes());
    let (op, body) = read_hid(&mut client);
    assert_eq!(
        (op, body.as_slice()),
        (
            op::REJECTED,
            &[0, 0, 0, 0, op::UNSUBSCRIBE, code::UNKNOWN_SUBSCRIPTION][..]
        )
    );
    server.shutdown().unwrap();
}
