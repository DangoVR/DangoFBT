use std::fs;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use slimevr_domain::{
    Bone, ChannelIndex, Command, CommandError, CommandReceipt, HardwareTrackerId, IngressEvent,
    LiveChannel, Point, PoseTime, RawRotation, RawSample, ResetKind, TrackerHardwareMeta,
    TrackerIdentity, TransportOrigin, Vector,
};
use slimevr_host::{HostOptions, IngressError, OverviewCadence, RunningServer, TopologyUpdate};
use slimevr_protocol::osc::{self, OscArg, OscMessage, OscPacket};
use slimevr_protocol::udp::{self, Packet};
use slimevr_protocol::vmc::{UnityBone, VmcFrame, VmcMessage, VmcTransform};
use slimevr_state::ConfigStore;

const TIMEOUT: Duration = Duration::from_millis(750);
static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        loop {
            let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("slimevr-host-{}-{id}", std::process::id()));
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
            enable_desktop_ipc: false,
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove host test configuration");
    }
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
fn applies_tracking_commands_publishes_pose_and_flushes_on_shutdown() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let engine = server.handle();
    let mut overview = engine.subscribe_overview(OverviewCadence::Fast);
    assert!(overview.poll().unwrap().trackers_upserted.is_empty());
    let (initial_topology, mut topology) = engine.subscribe_topology();
    assert!(initial_topology.driver_trackers.is_empty());

    let clean_pose = eventually("an initial pose", || {
        engine.with_latest_pose(|pose| pose.map(|pose| pose.sequence))
    });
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
    let first = eventually("updated head pose", || {
        engine.with_latest_pose(|pose| {
            let pose = pose?;
            let [x, _, _] = pose.head_position?.0;
            (pose.sequence > clean_pose
                && pose.topology_revision >= assigned.topology_revision
                && (x - 0.35).abs() < 0.01)
                .then_some(pose.sequence)
        })
    });
    eventually("BVH frames", || {
        engine.with_latest_pose(|pose| (pose?.sequence >= first + 3).then_some(()))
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
fn registers_wifi_tracker_and_replies_on_the_bound_udp_port() {
    let dir = TempDir::new();
    let server = RunningServer::start(dir.options()).unwrap();
    let port = server.udp_local_addr().port();
    assert_ne!(port, 0);
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket.connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let mut payload = vec![0; 28];
    payload[27] = 24;
    payload.push(0); // empty firmware name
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

    let engine = server.handle();
    eventually("UDP sensor in overview", || {
        engine.latest_overview().trackers.iter().any(|row| {
            matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::Udp { device_mac_or_host, sensor_index: 0 }) if device_mac_or_host.as_ref() == "01:02:03:04:05:06")
        }).then_some(())
    });
    server.shutdown().unwrap();
    UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).expect("UDP listener released its port");
}

#[cfg(unix)]
#[test]
fn unix_ipc_echoes_valid_frames_and_closes_oversized_streams() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    use slimevr_protocol::ipc;

    let dir = TempDir::new();
    let server = RunningServer::start(HostOptions {
        enable_desktop_ipc: true,
        ..dir.options()
    })
    .unwrap();
    let path = server.ipc_path().unwrap().to_owned();
    let connect = || {
        let client = UnixStream::connect(&path).unwrap();
        client.set_read_timeout(Some(TIMEOUT)).unwrap();
        client.set_write_timeout(Some(TIMEOUT)).unwrap();
        client
    };
    let mut client = connect();
    let mut frames = Vec::new();
    ipc::encode(b"SlimeVR", &mut frames).unwrap();
    ipc::encode(&[], &mut frames).unwrap();
    ipc::encode(
        &vec![0xab; ipc::DESKTOP_IPC_MAX_FRAME_BYTES - 4],
        &mut frames,
    )
    .unwrap();
    client.write_all(&frames[..2]).unwrap();
    client.write_all(&frames[2..]).unwrap();
    let mut echo = vec![0; frames.len()];
    client.read_exact(&mut echo).unwrap();
    assert_eq!(frames, echo);

    let mut bad = connect();
    bad.write_all(&(ipc::DESKTOP_IPC_MAX_FRAME_BYTES as u32 + 1).to_le_bytes())
        .unwrap();
    assert_eq!(
        bad.read(&mut [0]).unwrap(),
        0,
        "oversized frame must close its connection"
    );
    server.shutdown().unwrap();
    assert!(!path.exists(), "shutdown must remove the socket path");
    assert_eq!(
        client.read(&mut [0]).unwrap(),
        0,
        "shutdown must close idle clients"
    );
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
    let mut input = Vec::new();
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: "/tracking/vrsystem/head/pose".into(),
            args: [0.2, 1.6, 0.1, 0.0, 0.0, 0.0].map(OscArg::Float).into(),
        }),
        &mut input,
    )
    .unwrap();
    vrc.send_to(&input, vrc_in).unwrap();
    input.clear();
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
