use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    Bone, ChannelIndex, Command, GameOffsets, HardwareTrackerId, IngressEvent, LiveChannel, Metres,
    PoseTime, RawRotation, RawSample, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
    Vector,
};
use dangofbt_host::{HostOptions, RunningServer};
use dangofbt_openvr_driver::core::{
    DriverHost, DriverPose, FeederDeviceMeta, FeederPoseSample, TRACKING_RESULT_RUNNING_OK,
};
use dangofbt_openvr_driver::roles::{
    CONTROLLER_ROLE_LEFT_HAND, DEVICE_CLASS_CONTROLLER, DEVICE_CLASS_GENERIC_TRACKER,
    DEVICE_CLASS_HMD,
};
use dangofbt_openvr_driver::runtime::DriverRuntime;
use dangofbt_openvr_driver::{ControllerCandidate, HandFrame};
use dangofbt_protocol::solarxr::TrackerModels;

#[derive(Default)]
struct MockState {
    added: HashMap<Bone, (String, String)>,
    poses: HashMap<Bone, DriverPose>,
    moving_hip: Option<DriverPose>,
    pose_update_counts: HashMap<Bone, usize>,
    hands: [Option<HandFrame>; 2],
    missing_skeletons: u8,
    controllers: Vec<ControllerCandidate>,
    batteries: HashMap<Bone, (f32, bool)>,
    models: TrackerModels,
    feeder_poses: Vec<FeederPoseSample>,
    feeder_metas: HashMap<u32, FeederDeviceMeta>,
    universe_id: Option<u64>,
    chaperone_json: Option<String>,
}

// SAFETY: Test-only mock state; pointer is only used synchronously during `run_frame`.
unsafe impl Send for MockState {}

struct MockOpenVrHost {
    state: Mutex<MockState>,
    auto_activate: Arc<Mutex<Vec<Bone>>>,
}

impl MockOpenVrHost {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(MockState::default()),
            auto_activate: Arc::new(Mutex::new(Vec::new())),
        })
    }

    fn drain_newly_added(&self, runtime: &DriverRuntime) {
        let bones: Vec<Bone> = {
            let mut q = self.auto_activate.lock().unwrap();
            std::mem::take(&mut *q)
        };
        for bone in bones {
            runtime.on_device_activated(bone);
        }
    }
}

impl DriverHost for MockOpenVrHost {
    fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool {
        let mut st = self.state.lock().unwrap();
        st.added
            .insert(bone, (serial.to_owned(), tracker_role.to_owned()));
        drop(st);
        self.auto_activate.lock().unwrap().push(bone);
        true
    }

    fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose) {
        let mut state = self.state.lock().unwrap();
        state.poses.insert(bone, *pose);
        if bone == Bone::Hip && pose.pose_is_valid && !pose.vel.iter().all(|v| v.abs() < 1e-3) {
            state.moving_hip = Some(*pose);
        }
        *state.pose_update_counts.entry(bone).or_default() += 1;
    }

    fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>) {
        self.state.lock().unwrap().hands[side] = frame.copied();
    }

    fn sync_native_hands(&self, configured: u8, controllers: [Option<u32>; 2]) -> u8 {
        let connected =
            u8::from(controllers[0].is_some()) | (u8::from(controllers[1].is_some()) << 1);
        self.state.lock().unwrap().missing_skeletons & configured & connected
    }

    fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
        self.state.lock().unwrap().controllers.clone()
    }

    fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool) {
        self.state
            .lock()
            .unwrap()
            .batteries
            .insert(bone, (battery_pct, charging));
    }

    fn update_tracker_models(&self, models: TrackerModels) {
        self.state.lock().unwrap().models = models;
    }

    fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64> {
        let st = self.state.lock().unwrap();
        out.extend_from_slice(&st.feeder_poses);
        st.universe_id
    }

    fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta> {
        self.state
            .lock()
            .unwrap()
            .feeder_metas
            .get(&device_index)
            .cloned()
    }

    fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
        let st = self.state.lock().unwrap();
        (st.chaperone_json.clone(), None)
    }

    fn log(&self, _level: u8, _message: &str) {}
}

fn temp_test_dir(label: &str) -> PathBuf {
    // Keep both socket names below sun_path even with the long macOS TMPDIR.
    let root = if cfg!(target_os = "macos") {
        PathBuf::from("/tmp")
    } else {
        std::env::temp_dir()
    };
    let dir = root.join(format!(
        "dangofbt-drv-e2e-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    dir
}

static IPC_TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(target_os = "linux")]
fn run_in_isolated_ipc_dir() -> bool {
    const CHILD: &str = "DANGOFBT_DRIVER_IPC_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let thread = std::thread::current();
    let test = thread.name().expect("libtest test thread");
    let dir = temp_test_dir("ipc");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD, "1")
        .env("DANGOFBT_SOCKET_DIR", &dir)
        .output()
        .unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed;"),
        "{test} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    true
}

fn start_test_server(config_dir: PathBuf) -> RunningServer {
    let mut opts = HostOptions::desktop_default(config_dir);
    opts.udp_tracker_port = 0;
    opts.solarxr_ws_port = None;
    opts.enable_hid = false;
    opts.enable_desktop_ipc = true;
    opts.bind_loopback_only = true;
    let server = RunningServer::start(opts).expect("start RunningServer with desktop IPC");
    assert!(server.udp_local_addr().ip().is_loopback());
    server
}

fn wait_until(timeout: Duration, mut pred: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if pred() {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    pred()
}

fn identity_matrix_at(x: f32, y: f32, z: f32) -> [f32; 12] {
    [
        1.0, 0.0, 0.0, x, //
        0.0, 1.0, 0.0, y, //
        0.0, 0.0, 1.0, z,
    ]
}

#[cfg(windows)]
#[test]
fn driver_discovers_fallback_after_socket_name_conflict_and_restart() {
    use dangofbt_protocol::{DESKTOP_IPC_SOCKET_NAME, ipc::WINDOWS_IPC_FALLBACK_DIR};

    const CHILD_DIR: &str = "DANGOFBT_DRIVER_TEST_TEMP";
    let Some(dir) = std::env::var_os(CHILD_DIR) else {
        let dir = std::env::temp_dir().join(format!("svr-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "driver_discovers_fallback_after_socket_name_conflict_and_restart",
            ])
            .env(CHILD_DIR, &dir)
            .env("TEMP", &dir)
            .env("TMP", &dir)
            .env_remove("DANGOFBT_SOCKET_DIR")
            .env_remove("SLIMEVR_SOCKET_DIR")
            .status();
        let blocker = std::fs::metadata(dir.join(DESKTOP_IPC_SOCKET_NAME));
        std::fs::remove_dir_all(dir).unwrap();
        assert!(status.unwrap().success());
        assert_eq!(blocker.unwrap().len(), 0);
        return;
    };

    let dir = PathBuf::from(dir);
    assert_eq!(std::env::temp_dir(), dir);
    let primary = dir.join(DESKTOP_IPC_SOCKET_NAME);
    let fallback = dir
        .join(WINDOWS_IPC_FALLBACK_DIR)
        .join(DESKTOP_IPC_SOCKET_NAME);
    std::fs::File::create_new(&primary).unwrap();
    let mut runtime = DriverRuntime::start(MockOpenVrHost::new(), None);
    for _ in 0..2 {
        let server = start_test_server(dir.join("config"));
        assert_eq!(server.ipc_path(), Some(fallback.as_path()));
        assert!(wait_until(Duration::from_secs(4), || {
            runtime.run_frame(true);
            server.handle().calibration_status().driver_connected
        }));
        server.shutdown().unwrap();
        assert!(!fallback.try_exists().unwrap());
        assert!(std::fs::read(&primary).unwrap().is_empty());
    }
    runtime.cleanup();
}

#[test]
fn virtual_trackers_feeder_blacklist_and_reconnect_work_end_to_end() {
    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("full");
    let server = start_test_server(dir.clone());
    let ipc_path = server.ipc_path().expect("desktop IPC path").to_path_buf();

    let host = MockOpenVrHost::new();
    {
        let mut st = host.state.lock().unwrap();
        st.universe_id = Some(42);
        st.chaperone_json = Some(
            r#"{"universes":[{"universeID":42,"standing":{"translation":[0.2,0.0,-0.3],"yaw":0.5}}]}"#
                .to_owned(),
        );
        // Physical HMD (index 0), Left controller (index 1), and blacklisted virtual tracker (index 2).
        st.feeder_poses = vec![
            FeederPoseSample {
                device_index: 0,
                device_class: DEVICE_CLASS_HMD,
                tracking_result: TRACKING_RESULT_RUNNING_OK,
                device_is_connected: true,
                pose_is_valid: true,
                has_battery: false,
                is_charging: false,
                battery_percentage: 0.0,
                matrix_3x4: identity_matrix_at(0.0, 1.7, 0.0),
                velocity: [0.0; 3],
                angular_velocity: [0.0; 3],
                retrieved_at_ns: 0,
                reference_generation: 0,
            },
            FeederPoseSample {
                device_index: 1,
                device_class: DEVICE_CLASS_CONTROLLER,
                tracking_result: TRACKING_RESULT_RUNNING_OK,
                device_is_connected: true,
                pose_is_valid: true,
                has_battery: true,
                is_charging: false,
                battery_percentage: 0.82,
                matrix_3x4: identity_matrix_at(-0.3, 1.1, -0.4),
                velocity: [0.0; 3],
                angular_velocity: [0.0; 3],
                retrieved_at_ns: 0,
                reference_generation: 0,
            },
            FeederPoseSample {
                device_index: 2,
                device_class: DEVICE_CLASS_GENERIC_TRACKER,
                tracking_result: TRACKING_RESULT_RUNNING_OK,
                device_is_connected: true,
                pose_is_valid: true,
                has_battery: false,
                is_charging: false,
                battery_percentage: 0.0,
                matrix_3x4: identity_matrix_at(0.0, 0.9, 0.0),
                velocity: [0.0; 3],
                angular_velocity: [0.0; 3],
                retrieved_at_ns: 0,
                reference_generation: 0,
            },
        ];
        st.feeder_metas.insert(
            0,
            FeederDeviceMeta {
                device_index: 0,
                device_class: DEVICE_CLASS_HMD,
                controller_role_hint: 0,
                tracking_system: "lighthouse".to_owned(),
                serial: "LHR-HMD-001".to_owned(),
                model: "Index HMD".to_owned(),
                manufacturer: "Valve".to_owned(),
                controller_type: String::new(),
                device_from_hand: None,
            },
        );
        st.feeder_metas.insert(
            1,
            FeederDeviceMeta {
                device_index: 1,
                device_class: DEVICE_CLASS_CONTROLLER,
                controller_role_hint: CONTROLLER_ROLE_LEFT_HAND,
                tracking_system: "lighthouse".to_owned(),
                serial: "LHR-CTRL-L1".to_owned(),
                model: "Knuckles Left".to_owned(),
                manufacturer: "Valve".to_owned(),
                controller_type: String::new(),
                device_from_hand: None,
            },
        );
        st.feeder_metas.insert(
            2,
            FeederDeviceMeta {
                device_index: 2,
                device_class: DEVICE_CLASS_GENERIC_TRACKER,
                controller_role_hint: 0,
                tracking_system: "dangofbt".to_owned(),
                serial: "human://WAIST".to_owned(),
                model: "DangoFBT Virtual Tracker".to_owned(),
                manufacturer: "DangoVR".to_owned(),
                controller_type: "dangofbt_tracker_waist".to_owned(),
                device_from_hand: None,
            },
        );
    }

    let mut runtime = DriverRuntime::start(
        Arc::clone(&host) as Arc<dyn DriverHost>,
        Some(ipc_path.clone()),
    );

    // Wait for handshake after signaling HMD ready.
    let connected = wait_until(Duration::from_secs(4), || {
        runtime.run_frame(true);
        host.drain_newly_added(&runtime);
        server.handle().calibration_status().driver_connected
    });
    assert!(connected, "driver should complete SolarXR handshake");

    // Register a physical hip tracker on the server so Hip is routed to the driver.
    let ingress = server.mint_ingress(TransportOrigin::Udp);
    let session = ingress.open_session().unwrap();
    let hip_chan = LiveChannel {
        session,
        channel: ChannelIndex(1),
    };
    let hip_hw = HardwareTrackerId::Udp {
        device_mac_or_host: "11:22:33:44:55:66".into(),
        sensor_index: 0,
    };
    let hip_id = TrackerIdentity::Persistent(hip_hw.clone());
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel: hip_chan,
            identity: hip_id,
            meta: TrackerHardwareMeta {
                manufacturer: Some("Test".into()),
                model: Some("TestIMU".into()),
                board_type: 9,
                mcu_type: 1,
                intended_role: Some(Bone::Hip),
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
    let mut hip_key = None;
    let found_hip = wait_until(Duration::from_secs(2), || {
        hip_key = server
            .handle()
            .overview_snapshot()
            .trackers
            .iter()
            .find(|t| format!("{:?}", t.identity).contains("11:22:33:44:55:66"))
            .map(|t| t.key);
        hip_key.is_some()
    });
    assert!(found_hip, "registered TEST-IMU-HIP tracker should appear");
    let epoch = server.handle().overview_snapshot().profile_epoch;
    let _ = server
        .handle()
        .submit_command(Command::AssignTracker {
            tracker: hip_key.unwrap(),
            bone: Some(Bone::Hip),
            epoch,
        })
        .unwrap()
        .wait_blocking();
    let now = ingress.now();
    let _ = ingress.push_lifecycle(IngressEvent::Telemetry {
        channel: hip_chan,
        captured_at: now,
        battery_pct: Some(0.75),
        volts: Some(4.0),
        temp_c: None,
        rssi_dbm: None,
    });
    let feed_hip = || {
        let now = ingress.now();
        ingress
            .try_push_sample(
                hip_chan,
                RawSample {
                    captured_at: now,
                    pose_time: PoseTime(now.0),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
    };

    let handle = server.handle();
    handle
        .submit_command(Command::SetEngineSetting {
            key: "driverSendVelocity".into(),
            json: "true".into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    let hip_at = |pose: &DriverPose, expected: [f32; 3]| {
        pose.device_is_connected
            && pose.pose_is_valid
            && pose
                .pos
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - f64::from(b)).abs() < 1e-4)
    };

    // Verify virtual Hip tracker is added, receives pose + universe transform + battery,
    // and physical HMD/controller are fed into the server while blacklisted tracker is ignored.
    let received = wait_until(Duration::from_secs(4), || {
        feed_hip();
        runtime.run_frame(true);
        host.drain_newly_added(&runtime);
        let st = host.state.lock().unwrap();
        let has_hip = st
            .added
            .get(&Bone::Hip)
            .is_some_and(|(s, r)| s == "human://WAIST" && r == "TrackerRole_Waist");
        let has_pose = st.poses.get(&Bone::Hip).is_some_and(|p| {
            (p.world_from_driver_pos[0] - (-0.2)).abs() < 1e-4
                && p.vel.iter().all(|v| v.abs() < 1e-3)
                && handle.with_latest_pose(|frame| {
                    frame.is_some_and(|f| hip_at(p, f.bones[Bone::Hip.index()].tail.0))
                })
        });
        let has_battery = st
            .batteries
            .get(&Bone::Hip)
            .is_some_and(|&(pct, _)| (pct - 0.75).abs() < 0.02);
        let overview = server.handle().overview_snapshot();
        let has_hmd = overview
            .trackers
            .iter()
            .any(|t| format!("{:?}", t.identity).contains("LHR-HMD-001"));
        let has_ctrl = overview
            .trackers
            .iter()
            .any(|t| format!("{:?}", t.identity).contains("LHR-CTRL-L1"));
        let wifi_hip = st.models.wifi == 1 << Bone::Hip.solarxr_body_part_id();
        has_hip && has_pose && has_battery && has_hmd && has_ctrl && wifi_hip
    });
    assert!(
        received,
        "expected virtual Hip tracker pose + universe transform and fed HMD/controller"
    );

    // Ensure our own virtual tracker was never fed back into the server.
    let overview = server.handle().overview_snapshot();
    assert!(
        !overview
            .trackers
            .iter()
            .any(|t| format!("{:?}", t.identity).contains("human://WAIST")),
        "blacklisted virtual tracker must never be fed back as physical input"
    );

    let hip = handle.with_latest_pose(|frame| frame.unwrap().bones[Bone::Hip.index()]);
    let raised = hip.tail + hip.rotation.rotate_vector(Vector::new(0.0, 0.06, 0.0));
    let mut offsets = GameOffsets::default();
    offsets.points[0].up = Metres(0.06);
    for (enabled, expected) in [(true, raised), (false, hip.tail)] {
        offsets.enabled = enabled;
        host.state.lock().unwrap().moving_hip = None;
        handle
            .submit_command(Command::SetGameOffsets {
                offsets,
                epoch: handle.overview_snapshot().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let reached = wait_until(Duration::from_secs(4), || {
            feed_hip();
            runtime.run_frame(true);
            hip_at(&host.state.lock().unwrap().poses[&Bone::Hip], expected.0)
        });
        assert!(
            reached,
            "expected Hip at {expected:?} with offsets enabled={enabled}"
        );
        let motion = host.state.lock().unwrap().moving_hip;
        assert!(
            motion.is_none(),
            "offset edit caused Hip motion: {motion:?}"
        );
    }

    // Shut down server -> virtual trackers must mark DISCONNECTED.
    server.shutdown().unwrap();
    let marked_disconnected = wait_until(Duration::from_secs(3), || {
        runtime.run_frame(true);
        host.state
            .lock()
            .unwrap()
            .poses
            .get(&Bone::Hip)
            .is_some_and(|p| !p.device_is_connected && !p.pose_is_valid)
    });
    assert!(
        marked_disconnected,
        "server shutdown must mark virtual trackers disconnected"
    );

    // Restart server on the same socket path -> driver must reconnect and re-register HMD.
    let server2 = start_test_server(dir.clone());
    assert_eq!(server2.ipc_path(), Some(ipc_path.as_path()));
    let reconnected = wait_until(Duration::from_secs(4), || {
        runtime.run_frame(true);
        host.drain_newly_added(&runtime);
        server2.handle().calibration_status().driver_connected
            && server2
                .handle()
                .overview_snapshot()
                .trackers
                .iter()
                .any(|t| format!("{:?}", t.identity).contains("LHR-HMD-001"))
    });
    assert!(
        reconnected,
        "driver must reconnect and re-register feeder devices after server restart"
    );

    // Clean driver unload completes promptly.
    server2.shutdown().unwrap();
    let cleanup_start = Instant::now();
    runtime.cleanup();
    assert!(
        cleanup_start.elapsed() < Duration::from_secs(2),
        "cleanup() must stop and join all workers promptly"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn skeletal_hand_follows_a_single_finger_through_ipc_until_disconnect() {
    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("finger");
    let server = start_test_server(dir.clone());
    let handle = server.handle();
    let host = MockOpenVrHost::new();
    let mut runtime =
        DriverRuntime::start(host.clone(), Some(server.ipc_path().unwrap().to_owned()));
    let ingress = server.mint_ingress(TransportOrigin::HidV3);
    let channel = LiveChannel {
        session: ingress.open_session().unwrap(),
        channel: ChannelIndex(1),
    };
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [53; 8],
            }),
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
    let rotate = |angle: f32| {
        let now = ingress.now();
        let (s, c) = (angle * 0.5).sin_cos();
        ingress
            .try_push_sample(
                channel,
                RawSample {
                    captured_at: now,
                    pose_time: PoseTime(now.0),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, s, c])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
    };
    rotate(0.0);
    let timeout = Duration::from_secs(3);
    assert!(wait_until(timeout, || !handle
        .overview_snapshot()
        .trackers
        .is_empty()));
    let overview = handle.overview_snapshot();
    let epoch = overview.profile_epoch;
    for cmd in [
        Command::AssignTracker {
            tracker: overview.trackers[0].key,
            bone: Some(Bone::LeftIndexProximal),
            epoch,
        },
        Command::SetBoneRouting {
            bones: Box::new([Bone::LeftHand]),
            output: dangofbt_domain::RoutingOutput::Driver,
            enabled: true,
            epoch,
        },
    ] {
        handle.submit_command(cmd).unwrap().wait_blocking().unwrap();
    }
    let left = || {
        runtime.run_frame(true);
        let state = host.state.lock().unwrap();
        assert!(state.hands[1].is_none());
        state.hands[0]
    };
    assert!(wait_until(timeout, || left().is_some()), "no left hand");
    let initial = left().unwrap();
    assert_eq!(initial.coverage, 1 << 3);
    assert_eq!(initial.controller_index, None);
    host.state.lock().unwrap().missing_skeletons = 1;
    host.state
        .lock()
        .unwrap()
        .controllers
        .push(ControllerCandidate {
            side: 0,
            device_index: 5,
            serial: "left-controller".to_owned(),
            connected: true,
        });
    rotate(0.9);
    assert!(
        wait_until(timeout, || left().is_some_and(|frame| {
            frame.controller_index == Some(5)
                && frame.coverage == 1 << 3
                && frame.bones[7]
                    .orientation
                    .iter()
                    .zip(initial.bones[7].orientation)
                    .any(|(a, b)| (a - b).abs() > 0.1)
        })),
        "index motion did not reach SteamVR"
    );
    assert!(wait_until(timeout, || {
        runtime.run_frame(true);
        handle.native_hand_missing() == 1
    }));
    host.state.lock().unwrap().missing_skeletons = 0;
    assert!(wait_until(timeout, || {
        runtime.run_frame(true);
        handle.native_hand_missing() == 0
    }));
    rotate(0.9);
    host.state.lock().unwrap().controllers.clear();
    assert!(wait_until(timeout, || left()
        .is_some_and(|frame| frame.controller_index.is_none())));
    ingress
        .push_lifecycle(IngressEvent::SessionClosed {
            session: channel.session,
        })
        .unwrap();
    assert!(
        wait_until(timeout, || left().is_none()),
        "stale hand after disconnect"
    );
    {
        let mut state = host.state.lock().unwrap();
        state.missing_skeletons = 1;
        state.controllers.push(ControllerCandidate {
            side: 0,
            device_index: 5,
            serial: "left-after-glove-disconnect".into(),
            connected: true,
        });
    }
    assert!(wait_until(timeout, || left().is_none()
        && handle.native_hand_missing() == 1));
    handle
        .submit_command(Command::SetBoneRouting {
            bones: Box::new([Bone::LeftHand]),
            output: dangofbt_domain::RoutingOutput::Driver,
            enabled: false,
            epoch,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    assert!(wait_until(timeout, || left().is_none()
        && handle.native_hand_missing() == 0));
    runtime.cleanup();
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn skeletal_hand_tracks_one_imu_per_digit_and_optional_distals_through_ipc() {
    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("sparse-hand");
    let server = start_test_server(dir.clone());
    let handle = server.handle();
    let host = MockOpenVrHost::new();
    let mut runtime =
        DriverRuntime::start(host.clone(), Some(server.ipc_path().unwrap().to_owned()));
    let ingress = server.mint_ingress(TransportOrigin::HidV3);
    let glove = ingress.open_session().unwrap();
    let extras = ingress.open_session().unwrap();
    let sensors = [
        (1, glove, Bone::LeftHand),
        (2, glove, Bone::LeftThumbMetacarpal),
        (3, glove, Bone::LeftIndexProximal),
        (4, glove, Bone::LeftMiddleProximal),
        (5, glove, Bone::LeftRingProximal),
        (6, glove, Bone::LeftLittleProximal),
        (7, extras, Bone::LeftThumbDistal),
        (8, extras, Bone::LeftIndexDistal),
    ]
    .map(|(id, session, bone)| {
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(u16::from(id)),
        };
        let identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [id; 8],
        });
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: identity.clone(),
                meta: TrackerHardwareMeta::default(),
            })
            .unwrap();
        (channel, identity, bone)
    });
    let timeout = Duration::from_secs(3);
    assert!(wait_until(timeout, || handle
        .overview_snapshot()
        .trackers
        .len()
        == sensors.len()));
    let overview = handle.overview_snapshot();
    let epoch = overview.profile_epoch;
    let submit = |cmd| handle.submit_command(cmd).unwrap().wait_blocking().unwrap();
    for (_, identity, bone) in &sensors {
        let tracker = overview
            .trackers
            .iter()
            .find(|t| &t.identity == identity)
            .unwrap()
            .key;
        submit(Command::AssignTracker {
            tracker,
            bone: Some(*bone),
            epoch,
        });
        submit(Command::ManualMounting {
            tracker,
            mounting: dangofbt_domain::Rotation::IDENTITY,
        });
    }
    submit(Command::SetBoneRouting {
        bones: Box::new([Bone::LeftHand]),
        output: dangofbt_domain::RoutingOutput::Driver,
        enabled: true,
        epoch,
    });

    let one: u16 = 0x8000 | 0b001_001_001_001_001;
    let two = one | 0b100_100;
    let await_pose = |angles: &[f32], expected, matches: &dyn Fn(&HandFrame) -> bool| {
        assert!(
            wait_until(timeout, || {
                let now = ingress.now();
                for ((channel, _, bone), &angle) in sensors.iter().zip(angles) {
                    let (s, c) = (angle * 0.5).sin_cos();
                    let rotation = match bone {
                        Bone::LeftThumbMetacarpal | Bone::LeftThumbDistal => [-s, 0.0, 0.0, c],
                        _ => [0.0, 0.0, s, c],
                    };
                    ingress
                        .try_push_sample(
                            *channel,
                            RawSample {
                                captured_at: now,
                                pose_time: PoseTime(now.0),
                                rotation: Some(RawRotation::from_wire_xyzw(rotation)),
                                position: None,
                                accel_mps2: None,
                                mag_ut: None,
                            },
                        )
                        .unwrap();
                }
                runtime.run_frame(true);
                let coverage = handle
                    .with_latest_pose_and_fallback(|slot| slot.map(|(_, meta)| meta.hand_coverage));
                let [left, right] = host.state.lock().unwrap().hands;
                assert!(right.is_none());
                if let Some(frame) = left {
                    assert_eq!(frame.coverage & !two, 0);
                    return coverage == Some([expected, 0])
                        && frame.coverage == expected
                        && matches(&frame);
                }
                false
            }),
            "missing sparse hand pose with mask {expected:#06x}"
        );
    };
    let inferred_distals = [4usize, 9, 14, 19, 24];
    await_pose(&[0.0; 6], one, &|frame| {
        inferred_distals
            .iter()
            .all(|&i| frame.bones[i].orientation[0].abs() > 0.999)
    });
    let bent = [0.0, 0.35, 0.52, 0.52, 0.52, 0.52];
    let curled = |frame: &HandFrame| {
        inferred_distals
            .iter()
            .all(|&i| frame.bones[i].orientation[0].abs() < 0.999)
    };
    await_pose(&bent, one, &curled);
    await_pose(
        &[0.0, 0.35, 0.52, 0.52, 0.52, 0.52, 0.35, 0.52],
        two,
        &|frame| {
            [4usize, 9]
                .into_iter()
                .all(|i| frame.bones[i].orientation[0].abs() > 0.999)
        },
    );
    ingress
        .push_lifecycle(IngressEvent::SessionClosed { session: extras })
        .unwrap();
    await_pose(&bent, one, &curled);
    runtime.cleanup();
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn virtual_poses_dispatch_without_run_frame_while_batteries_wait() {
    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("immediate-pose");
    let server = start_test_server(dir.clone());
    let ipc_path = server.ipc_path().expect("desktop IPC path").to_path_buf();
    let host = MockOpenVrHost::new();
    let mut runtime =
        DriverRuntime::start(Arc::clone(&host) as Arc<dyn DriverHost>, Some(ipc_path));

    assert!(
        wait_until(Duration::from_secs(4), || {
            runtime.run_frame(true);
            server.handle().calibration_status().driver_connected
        }),
        "driver should complete SolarXR handshake"
    );

    let ingress = server.mint_ingress(TransportOrigin::HidV3);
    let channel = LiveChannel {
        session: ingress.open_session().unwrap(),
        channel: ChannelIndex(1),
    };
    let identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
        hardware_id: [1, 2, 3, 4, 5, 6, 7, 8],
    });
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: identity.clone(),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Hip),
                ..TrackerHardwareMeta::default()
            },
        })
        .unwrap();
    let mut tracker = None;
    assert!(wait_until(Duration::from_secs(2), || {
        tracker = server
            .handle()
            .overview_snapshot()
            .trackers
            .iter()
            .find(|t| t.identity == identity)
            .map(|t| t.key);
        tracker.is_some()
    }));
    let epoch = server.handle().overview_snapshot().profile_epoch;
    let _ = server
        .handle()
        .submit_command(Command::AssignTracker {
            tracker: tracker.unwrap(),
            bone: Some(Bone::Hip),
            epoch,
        })
        .unwrap()
        .wait_blocking();
    let now = ingress.now();
    ingress
        .push_lifecycle(IngressEvent::Telemetry {
            channel,
            captured_at: now,
            battery_pct: Some(0.75),
            volts: Some(4.0),
            temp_c: None,
            rssi_dbm: None,
        })
        .unwrap();
    ingress
        .try_push_sample(
            channel,
            RawSample {
                captured_at: now,
                pose_time: PoseTime(now.0),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();

    assert!(
        wait_until(Duration::from_secs(4), || {
            runtime.run_frame(true);
            host.drain_newly_added(&runtime);
            let state = host.state.lock().unwrap();
            state.added.contains_key(&Bone::Hip)
                && state
                    .poses
                    .get(&Bone::Hip)
                    .is_some_and(|pose| pose.device_is_connected && pose.pose_is_valid)
                && state.batteries.get(&Bone::Hip) == Some(&(0.75, false))
                && state.models.hid == 1 << Bone::Hip.solarxr_body_part_id()
        }),
        "Hip tracker should activate with an initial pose and battery"
    );

    let now = ingress.now();
    ingress
        .push_lifecycle(IngressEvent::Telemetry {
            channel,
            captured_at: now,
            battery_pct: Some(0.5),
            volts: Some(4.0),
            temp_c: None,
            rssi_dbm: None,
        })
        .unwrap();
    assert!(wait_until(Duration::from_secs(2), || {
        server
            .handle()
            .overview_snapshot()
            .trackers
            .iter()
            .any(|t| t.identity == identity && t.battery_pct == Some(0.5))
    }));
    let previous_rotation = host.state.lock().unwrap().poses[&Bone::Hip].rot_wxyz;
    let now = ingress.now();
    ingress
        .try_push_sample(
            channel,
            RawSample {
                captured_at: now,
                pose_time: PoseTime(now.0),
                rotation: Some(RawRotation::from_wire_xyzw([
                    0.0,
                    std::f32::consts::FRAC_1_SQRT_2,
                    0.0,
                    std::f32::consts::FRAC_1_SQRT_2,
                ])),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        )
        .unwrap();

    assert!(
        wait_until(Duration::from_secs(2), || {
            host.state
                .lock()
                .unwrap()
                .poses
                .get(&Bone::Hip)
                .is_some_and(|pose| {
                    pose.rot_wxyz
                        .iter()
                        .zip(previous_rotation)
                        .any(|(now, previous)| (now - previous).abs() > 0.1)
                })
        }),
        "the changed Hip pose should reach the host without another RunFrame"
    );
    let count = host.state.lock().unwrap().pose_update_counts[&Bone::Hip];
    assert!(
        wait_until(Duration::from_secs(2), || {
            host.state.lock().unwrap().pose_update_counts[&Bone::Hip] > count + 1
        }),
        "subsequent skeleton updates should also reach the host without RunFrame"
    );
    assert_eq!(
        host.state.lock().unwrap().batteries.get(&Bone::Hip),
        Some(&(0.75, false)),
        "battery writes must wait for RunFrame"
    );
    runtime.run_frame(true);
    assert_eq!(
        host.state.lock().unwrap().batteries.get(&Bone::Hip),
        Some(&(0.5, false)),
        "RunFrame should flush the latest battery"
    );

    let _ = server
        .handle()
        .submit_command(Command::AssignTracker {
            tracker: tracker.unwrap(),
            bone: None,
            epoch,
        })
        .unwrap()
        .wait_blocking();
    assert!(
        wait_until(Duration::from_secs(2), || {
            runtime.run_frame(true);
            host.state.lock().unwrap().models == TrackerModels::default()
        }),
        "removing the physical assignment should restore the generic model"
    );

    runtime.cleanup();
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cleanup_returns_promptly_when_never_connected() {
    let host = MockOpenVrHost::new();
    let nonexistent = std::env::temp_dir().join(format!(
        "dangofbt-drv-nonexistent-{}.sock",
        std::process::id()
    ));
    let mut runtime = DriverRuntime::start(host as Arc<dyn DriverHost>, Some(nonexistent));
    let start = Instant::now();
    runtime.cleanup();
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn hmd_driver_factory_exports_provider_and_rejects_unknown_interface() {
    use std::ffi::CString;

    let unknown = CString::new("NotARealInterface_001").unwrap();
    let mut rc: std::ffi::c_int = 0;
    // SAFETY: Valid NUL-terminated C string and writable return_code pointer.
    let ptr =
        unsafe { dangofbt_openvr_driver::ffi::HmdDriverFactory(unknown.as_ptr(), &raw mut rc) };
    assert!(ptr.is_null());
    assert_eq!(rc, 105); // vr::VRInitError_Init_InterfaceNotFound

    let valid = CString::new("IServerTrackedDeviceProvider_004").unwrap();
    let mut rc2: std::ffi::c_int = -1;
    // SAFETY: Valid NUL-terminated C string and writable return_code pointer.
    let provider =
        unsafe { dangofbt_openvr_driver::ffi::HmdDriverFactory(valid.as_ptr(), &raw mut rc2) };
    assert!(!provider.is_null());
    assert_eq!(rc2, 0);
}

#[test]
fn add_tracker_error_retries_after_backoff_and_disconnected_skips_battery() {
    use dangofbt_openvr_driver::core::DriverCore;
    use dangofbt_protocol::solarxr::{
        AddTrackerStatus, DriverMessage, DriverOutgoing, DriverRequest, HandshakeStatus,
        decode_requests, encode_driver_messages,
    };

    let mut core = DriverCore::new();
    let hs = encode_driver_messages(&[DriverOutgoing {
        reply_to: None,
        message: DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions: dangofbt_protocol::solarxr::DriverExtensions::NONE,
        },
    }]);
    let _ = core.handle_server_bundle(&hs);

    let t0 = Instant::now();
    let sample = FeederPoseSample {
        device_index: 0,
        device_class: DEVICE_CLASS_HMD,
        tracking_result: TRACKING_RESULT_RUNNING_OK,
        device_is_connected: true,
        pose_is_valid: true,
        has_battery: true,
        is_charging: false,
        battery_percentage: 0.75,
        matrix_3x4: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.7, 0.0, 0.0, 1.0, 0.0],
        velocity: [0.0; 3],
        angular_velocity: [0.0; 3],
        retrieved_at_ns: 0,
        reference_generation: 0,
    };
    let meta = FeederDeviceMeta {
        device_index: 0,
        device_class: DEVICE_CLASS_HMD,
        controller_role_hint: 0,
        tracking_system: "lighthouse".into(),
        serial: "LHR-RETRY-1".into(),
        model: "Test HMD".into(),
        manufacturer: "Valve".into(),
        controller_type: String::new(),
        device_from_hand: None,
    };

    // First pose queues AddTrackerRequest.
    let out1 = core.process_feeder_poses(&[sample], t0, |_| Some(meta.clone()));
    let req1 = decode_requests(&out1).unwrap();
    assert!(
        req1.driver.len() == 1
            && matches!(
                req1.driver[0].message,
                DriverRequest::AddTrackerRequest { .. }
            )
    );

    // 1) Simulate AddTrackerResponse::Error even with nonzero tracker_id -> arms 500ms backoff & retries AddTrackerRequest.
    let err_resp = encode_driver_messages(&[DriverOutgoing {
        reply_to: Some(0),
        message: DriverMessage::AddTrackerResponse {
            status: AddTrackerStatus::Error,
            tracker_id: 7,
        },
    }]);
    let _ = core.handle_server_bundle(&err_resp);

    // Tick at t0+100ms arms backoff; at t0+200ms still in backoff; at t0+700ms retries AddTrackerRequest.
    assert!(
        core.process_feeder_poses(&[sample], t0 + Duration::from_millis(100), |_| Some(
            meta.clone()
        ))
        .is_empty()
    );
    assert!(
        core.process_feeder_poses(&[sample], t0 + Duration::from_millis(200), |_| Some(
            meta.clone()
        ))
        .is_empty()
    );
    let retry_out = core.process_feeder_poses(&[sample], t0 + Duration::from_millis(700), |_| {
        Some(meta.clone())
    });
    let req_retry = decode_requests(&retry_out).unwrap();
    assert!(
        req_retry.driver.len() == 1
            && matches!(
                req_retry.driver[0].message,
                DriverRequest::AddTrackerRequest { .. }
            )
    );

    // 2) Simulate AddTrackerResponse::Created with tracker_id == 0 -> also backs off & retries AddTrackerRequest.
    let zero_id_resp = encode_driver_messages(&[DriverOutgoing {
        reply_to: Some(0),
        message: DriverMessage::AddTrackerResponse {
            status: AddTrackerStatus::Created,
            tracker_id: 0,
        },
    }]);
    let _ = core.handle_server_bundle(&zero_id_resp);
    assert!(
        core.process_feeder_poses(&[sample], t0 + Duration::from_millis(750), |_| Some(
            meta.clone()
        ))
        .is_empty()
    );
    let retry_out_zero =
        core.process_feeder_poses(&[sample], t0 + Duration::from_millis(1350), |_| {
            Some(meta.clone())
        });
    let req_zero = decode_requests(&retry_out_zero).unwrap();
    assert!(
        req_zero.driver.len() == 1
            && matches!(
                req_zero.driver[0].message,
                DriverRequest::AddTrackerRequest { .. }
            )
    );

    // Accept the retry, then verify disconnected feeder skips battery updates.
    let ok_resp = encode_driver_messages(&[DriverOutgoing {
        reply_to: Some(0),
        message: DriverMessage::AddTrackerResponse {
            status: AddTrackerStatus::Created,
            tracker_id: 1,
        },
    }]);
    let _ = core.handle_server_bundle(&ok_resp);
    let _ = core.process_feeder_poses(&[sample], t0 + Duration::from_millis(1450), |_| {
        Some(meta.clone())
    });
    let disconnected = FeederPoseSample {
        device_is_connected: false,
        pose_is_valid: false,
        battery_percentage: 0.5,
        ..sample
    };
    let out_disc =
        core.process_feeder_poses(&[disconnected], t0 + Duration::from_millis(1600), |_| {
            Some(meta.clone())
        });
    let reqs = decode_requests(&out_disc).unwrap().driver;
    assert_eq!(reqs.len(), 1);
    assert!(matches!(
        reqs[0].message,
        DriverRequest::UpdateTrackerStatus {
            tracker_id: 1,
            status: 1
        }
    ));
}

#[test]
fn short_occlusion_handshake_arm_geometry_and_runtime_status_roundtrip() {
    use dangofbt_domain::{
        FALLBACK_OBS_LOWER_ARM, FALLBACK_OBS_UPPER_ARM, FallbackArmAnchor, FallbackChainTier,
    };
    use dangofbt_openvr_driver::core::DriverCore;
    use dangofbt_openvr_driver::fallback::{ControllerCandidate, NativePoseSample};
    use dangofbt_openvr_driver::math::{FullDriverPose, QUAT_IDENTITY, RigidPose};
    use dangofbt_protocol::solarxr::{
        self, BoneMask, DriverExtensions, DriverMessage, DriverOutgoing, DriverRequest,
        FallbackActiveMode, FallbackAvailability, FallbackEligibilityUpdateData, FallbackHandState,
        FallbackHookStatus, HandshakeStatus, ReducedHandEligibility, SkeletonSyncMeta,
    };

    let mut core = DriverCore::new();
    fn send(
        core: &mut DriverCore,
        message: DriverMessage<'_>,
    ) -> dangofbt_openvr_driver::core::CoreActions {
        core.handle_server_bundle(&solarxr::encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message,
        }]))
    }
    core.on_steamvr_ready();
    let hello = send(&mut core, DriverMessage::HandshakeAvailable);
    let requests = solarxr::decode_requests(&hello.outbound_bundles[0]).unwrap();
    let DriverRequest::HandshakeRequest { extensions, .. } = requests.driver[0].message else {
        panic!("expected handshake")
    };
    assert!(extensions.has_fallback_short_occlusion());
    assert!(extensions.has_skeletal_hands_v1());
    assert!(extensions.has_hand_rotation_v1());
    let supported = DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_FALLBACK_V1 | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION,
    );
    send(
        &mut core,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions: extensions.negotiate(supported),
        },
    );
    assert!(core.fallback().is_short_occlusion_negotiated());
    core.set_current_universe(0, Default::default());
    core.update_controller_candidates(&[ControllerCandidate {
        side: 1,
        device_index: 2,
        serial: "CTRL-R".into(),
        connected: true,
    }]);
    send(
        &mut core,
        DriverMessage::FallbackEligibilityUpdate(FallbackEligibilityUpdateData {
            revision: 1,
            effective_from_pose_sequence: 1,
            calibration_generation: 1,
            binding_revision: 1,
            tracking_paused: false,
            fallback_enabled: true,
            pose_deadzone_m: 0.2,
            interpolation: false,
            interpolation_range_m: 0.5,
            left: Default::default(),
            right: Default::default(),
            left_reduced: None,
            right_reduced: Some(ReducedHandEligibility {
                chain_tier: FallbackChainTier::TwoImuArm,
                availability: FallbackAvailability::Ready,
                source_epoch: 42,
                has_torso_observation: true,
            }),
        }),
    );
    for seq in 1..=5 {
        let t = 1_000_000_000 + seq * 10_000_000;
        let dy = if seq == 5 { 0.125 } else { 0.0 };
        let anchor = FallbackArmAnchor {
            shoulder_pos: [0.0, 0.55 + dy, 0.0],
            elbow_pos: [0.0, 0.25 + dy, 0.0],
            wrist_pos: [0.0, dy, 0.0],
            upper_arm_rot_xyzw: [0.0, 0.0, 0.0, 1.0],
            lower_arm_rot_xyzw: [0.0, 0.0, 0.0, 2.0],
            upper_arm_length_m: 0.3,
            lower_arm_length_m: 0.25,
            direct_obs_mask: FALLBACK_OBS_UPPER_ARM | FALLBACK_OBS_LOWER_ARM,
            max_arm_obs_age_ms: 0,
        };
        send(
            &mut core,
            DriverMessage::SkeletonUpdate {
                pose: None,
                mask: BoneMask::all(),
                sync: Some(SkeletonSyncMeta {
                    pose_sequence: seq,
                    solved_at_ns: t,
                    calibration_generation: 1,
                    fallback_revision: 1,
                }),
                fallback_hands: [None; 2],
                fallback_arms: [None, Some(&anchor)],
            },
        );
        let sample = NativePoseSample {
            device_index: 2,
            seq,
            rx_ns: t,
            pose: FullDriverPose {
                device_is_connected: true,
                pose_is_valid: seq != 5,
                tracking_result: TRACKING_RESULT_RUNNING_OK,
                ..Default::default()
            },
        };
        let (submissions, actions) = core.step_fallback(t, FallbackHookStatus::Active, &[sample]);
        if seq <= 3 {
            core.fallback_mut().observe_self_check(
                1,
                RigidPose {
                    pos: [0.0; 3],
                    rot: QUAT_IDENTITY,
                },
            );
            continue;
        }
        let report = solarxr::decode_requests(&actions.outbound_bundles[0]).unwrap();
        let DriverRequest::FallbackStatusUpdate(status) = report.driver[0].message else {
            panic!("expected fallback status")
        };
        assert_eq!(status.right.active_mode, FallbackActiveMode::TwoImuAnchored);
        assert_eq!(status.left.active_mode, FallbackActiveMode::None);
        if seq == 4 {
            assert_eq!(status.right.state, FallbackHandState::Armed);
            assert!(!core.fallback_hook_sync().intercept_loss[1]);
        } else {
            assert_eq!(status.right.state, FallbackHandState::Overriding);
            assert_eq!(submissions[0].pose.pos, [0.0, 0.125, 0.0]);
        }
    }
    core.on_disconnected();
    assert!(!core.fallback().is_short_occlusion_negotiated());
}

#[test]
fn fallback_negotiation_status_and_virtual_hand_suppression_work_end_to_end() {
    use dangofbt_domain::DriverSettingsPatch;
    use dangofbt_openvr_driver::fallback::{ControllerCandidate, os_monotonic_ns};
    use dangofbt_openvr_driver::math::FullDriverPose;
    use dangofbt_protocol::solarxr::{FallbackHandState, FallbackHookStatus};

    #[derive(Default)]
    struct FallbackMockState {
        inner: MockState,
        candidates: Vec<ControllerCandidate>,
        submitted_controller_poses: Vec<(u32, FullDriverPose)>,
        hook_armed: bool,
    }

    struct FallbackMockHost {
        state: Mutex<FallbackMockState>,
        auto_activate: Arc<Mutex<Vec<Bone>>>,
    }

    impl DriverHost for FallbackMockHost {
        fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool {
            let mut st = self.state.lock().unwrap();
            st.inner
                .added
                .insert(bone, (serial.to_owned(), tracker_role.to_owned()));
            drop(st);
            self.auto_activate.lock().unwrap().push(bone);
            true
        }

        fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose) {
            self.state.lock().unwrap().inner.poses.insert(bone, *pose);
        }

        fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>) {
            self.state.lock().unwrap().inner.hands[side] = frame.copied();
        }

        fn update_tracker_models(&self, models: TrackerModels) {
            self.state.lock().unwrap().inner.models = models;
        }

        fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool) {
            self.state
                .lock()
                .unwrap()
                .inner
                .batteries
                .insert(bone, (battery_pct, charging));
        }

        fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64> {
            let st = self.state.lock().unwrap();
            out.extend_from_slice(&st.inner.feeder_poses);
            st.inner.universe_id
        }

        fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta> {
            self.state
                .lock()
                .unwrap()
                .inner
                .feeder_metas
                .get(&device_index)
                .cloned()
        }

        fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
            let st = self.state.lock().unwrap();
            (st.inner.chaperone_json.clone(), None)
        }

        fn log(&self, _level: u8, _message: &str) {}

        fn submit_controller_pose(&self, device_index: u32, pose: &FullDriverPose) {
            self.state
                .lock()
                .unwrap()
                .submitted_controller_poses
                .push((device_index, *pose));
        }

        fn sync_fallback_hook(
            &self,
            sync: dangofbt_openvr_driver::core::FallbackHookSync,
        ) -> FallbackHookStatus {
            self.state.lock().unwrap().hook_armed = sync.arm_hook;
            if sync.arm_hook {
                FallbackHookStatus::Active
            } else {
                FallbackHookStatus::Disabled
            }
        }

        fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
            self.state.lock().unwrap().candidates.clone()
        }
    }

    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("fallback-e2e");
    let server = start_test_server(dir.clone());
    let ipc_path = server.ipc_path().expect("desktop IPC path").to_path_buf();

    let host = Arc::new(FallbackMockHost {
        state: Mutex::new(FallbackMockState {
            inner: MockState {
                universe_id: Some(0),
                feeder_poses: vec![
                    FeederPoseSample {
                        device_index: 0,
                        device_class: DEVICE_CLASS_HMD,
                        tracking_result: TRACKING_RESULT_RUNNING_OK,
                        device_is_connected: true,
                        pose_is_valid: true,
                        has_battery: false,
                        is_charging: false,
                        battery_percentage: 0.0,
                        matrix_3x4: identity_matrix_at(0.0, 1.7, 0.0),
                        velocity: [0.0; 3],
                        angular_velocity: [0.0; 3],
                        retrieved_at_ns: 0,
                        reference_generation: 0,
                    },
                    FeederPoseSample {
                        device_index: 1,
                        device_class: DEVICE_CLASS_CONTROLLER,
                        tracking_result: TRACKING_RESULT_RUNNING_OK,
                        device_is_connected: true,
                        pose_is_valid: true,
                        has_battery: false,
                        is_charging: false,
                        battery_percentage: 0.0,
                        matrix_3x4: identity_matrix_at(-0.3, 1.1, -0.4),
                        velocity: [0.0; 3],
                        angular_velocity: [0.0; 3],
                        retrieved_at_ns: 0,
                        reference_generation: 0,
                    },
                ],
                feeder_metas: HashMap::from([
                    (
                        0,
                        FeederDeviceMeta {
                            device_index: 0,
                            device_class: DEVICE_CLASS_HMD,
                            controller_role_hint: 0,
                            tracking_system: "lighthouse".to_owned(),
                            serial: "LHR-HMD-FB".to_owned(),
                            model: "Index HMD".to_owned(),
                            manufacturer: "Valve".to_owned(),
                            controller_type: String::new(),
                            device_from_hand: None,
                        },
                    ),
                    (
                        1,
                        FeederDeviceMeta {
                            device_index: 1,
                            device_class: DEVICE_CLASS_CONTROLLER,
                            controller_role_hint: CONTROLLER_ROLE_LEFT_HAND,
                            tracking_system: "lighthouse".to_owned(),
                            serial: "LHR-CTRL-FB-L".to_owned(),
                            model: "Knuckles Left".to_owned(),
                            manufacturer: "Valve".to_owned(),
                            controller_type: String::new(),
                            device_from_hand: None,
                        },
                    ),
                ]),
                ..MockState::default()
            },
            candidates: vec![ControllerCandidate {
                side: 0,
                device_index: 1,
                serial: "LHR-CTRL-FB-L".to_owned(),
                connected: true,
            }],
            ..FallbackMockState::default()
        }),
        auto_activate: Arc::new(Mutex::new(Vec::new())),
    });

    let mut runtime = DriverRuntime::start(
        Arc::clone(&host) as Arc<dyn DriverHost>,
        Some(ipc_path.clone()),
    );

    let connected = wait_until(Duration::from_secs(4), || {
        runtime.run_frame(true);
        server.handle().calibration_status().driver_connected
    });
    assert!(connected, "driver should connect with EXT_FALLBACK_V1");

    // Enable controller tracking fallback on the server.
    let epoch = server.handle().overview_snapshot().profile_epoch;
    let _ = server
        .handle()
        .submit_command(Command::UpdateDriverSettings {
            epoch: Some(epoch),
            patch: DriverSettingsPatch {
                controller_tracking_fallback: Some(true),
                controller_tracking_fallback_pose_deadzone: Some(0.2),
                controller_tracking_fallback_interpolation: Some(true),
                controller_tracking_fallback_interpolation_range: Some(0.5),
                ..DriverSettingsPatch::default()
            },
        })
        .unwrap()
        .wait_blocking();

    // Feed native pose via hook mailbox and verify hook arms + server receives FallbackStatusUpdate(241).
    let status_received = wait_until(Duration::from_secs(4), || {
        let native = FullDriverPose {
            device_is_connected: true,
            pose_is_valid: true,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            pos: [-0.3, 1.1, -0.4],
            ..FullDriverPose::default()
        };
        runtime.push_native_controller_pose(1, native, os_monotonic_ns());
        runtime.run_frame(true);
        let st = server.handle().driver_fallback_status();
        st.negotiated
            && st.hook_status == FallbackHookStatus::Active
            && st.left.controller_hardware_id.as_deref() == Some("LHR-CTRL-FB-L")
            && matches!(
                st.left.state,
                FallbackHandState::Unavailable | FallbackHandState::Checking
            )
    });
    assert!(
        status_received,
        "server should receive FallbackStatusUpdate(241) with active hook and left controller serial, got {:?}",
        server.handle().driver_fallback_status()
    );
    assert!(host.state.lock().unwrap().hook_armed);
    assert!(
        host.state
            .lock()
            .unwrap()
            .inner
            .hands
            .iter()
            .all(Option::is_none)
    );

    let handle = server.handle();
    let ingress = server.mint_ingress(TransportOrigin::HidV3);
    let session = ingress.open_session().unwrap();
    let timeout = Duration::from_secs(3);
    let submit = |cmd| handle.submit_command(cmd).unwrap().wait_blocking().unwrap();
    let assign = |id: u8, bone| {
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(u16::from(id)),
        };
        let identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [id; 8],
        });
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: identity.clone(),
                meta: TrackerHardwareMeta::default(),
            })
            .unwrap();
        let mut key = None;
        assert!(wait_until(timeout, || {
            key = handle
                .overview_snapshot()
                .trackers
                .iter()
                .find(|t| t.identity == identity)
                .map(|t| t.key);
            key.is_some()
        }));
        submit(Command::AssignTracker {
            tracker: key.unwrap(),
            bone: Some(bone),
            epoch,
        });
        channel
    };
    let left = assign(1, Bone::LeftIndexProximal);
    let right = assign(2, Bone::RightIndexProximal);
    submit(Command::SetBoneRouting {
        bones: Box::new([Bone::LeftHand, Bone::RightHand]),
        output: dangofbt_domain::RoutingOutput::Driver,
        enabled: true,
        epoch,
    });

    let finger = 1 << 3;
    let await_hand = |connected, wrist: Option<LiveChannel>, target| {
        {
            let mut st = host.state.lock().unwrap();
            st.candidates[0].connected = connected;
            st.inner.feeder_poses[1].device_is_connected = connected;
            st.inner.feeder_poses[1].pose_is_valid = connected;
        }
        let coverage = if wrist.is_some() {
            finger | 0x8000
        } else {
            finger
        };
        assert!(
            wait_until(timeout, || {
                let now = ingress.now();
                for channel in [left, right].into_iter().chain(wrist) {
                    ingress
                        .try_push_sample(
                            channel,
                            RawSample {
                                captured_at: now,
                                pose_time: PoseTime(now.0),
                                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                                position: None,
                                accel_mps2: None,
                                mag_ut: None,
                            },
                        )
                        .unwrap();
                }
                runtime.run_frame(true);
                let measured = handle
                    .with_latest_pose_and_fallback(|slot| slot.map(|(_, meta)| meta.hand_coverage));
                let st = host.state.lock().unwrap();
                assert!(st.hook_armed);
                assert!(st.submitted_controller_poses.is_empty());
                assert!(st.inner.hands[1].is_none());
                for bone in [Bone::LeftHand, Bone::RightHand] {
                    assert!(!st.inner.added.contains_key(&bone));
                }
                measured == Some([coverage, finger])
                    && st.inner.hands[0].map(|h| (h.controller_index, h.coverage)) == target
            }),
            "expected left hand {target:?} with controller connected={connected}"
        );
    };
    await_hand(true, None, Some((Some(1), finger)));
    await_hand(false, None, None);
    let wrist = assign(3, Bone::LeftHand);
    await_hand(false, Some(wrist), Some((None, finger | 0x8000)));
    await_hand(true, Some(wrist), Some((Some(1), finger | 0x8000)));

    server.shutdown().unwrap();
    runtime.cleanup();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn generic_tracker_reaches_engine_without_run_frame_after_readiness() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use dangofbt_openvr_driver::fallback::os_monotonic_ns;

    struct CountingHost {
        inner: Arc<MockOpenVrHost>,
        frame_thread: thread::ThreadId,
        raw_pose_calls: AtomicUsize,
    }

    impl DriverHost for CountingHost {
        fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool {
            self.inner.add_virtual_tracker(bone, serial, tracker_role)
        }
        fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose) {
            self.inner.update_virtual_pose(bone, pose);
        }
        fn update_tracker_models(&self, models: TrackerModels) {
            self.inner.update_tracker_models(models);
        }
        fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>) {
            self.inner.update_skeletal_hand(side, frame);
        }
        fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool) {
            self.inner
                .update_virtual_battery(bone, battery_pct, charging);
        }
        fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64> {
            assert_ne!(thread::current().id(), self.frame_thread);
            let poll = self.raw_pose_calls.fetch_add(1, Ordering::Relaxed);
            let universe = self.inner.get_raw_poses(out);
            out[0].matrix_3x4[3] = poll as f32 * 0.001;
            out[0].retrieved_at_ns = os_monotonic_ns();
            universe
        }
        fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta> {
            self.inner.get_device_meta(device_index)
        }
        fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
            self.inner.get_chaperone_sources()
        }
        fn log(&self, level: u8, message: &str) {
            self.inner.log(level, message);
        }
    }

    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("tracker-feed");
    let server = start_test_server(dir.clone());
    let ipc_path = server.ipc_path().expect("desktop IPC path").to_path_buf();

    let base_host = MockOpenVrHost::new();
    {
        let mut st = base_host.state.lock().unwrap();
        st.universe_id = Some(0);
        st.feeder_poses = vec![FeederPoseSample {
            device_index: 1,
            device_class: DEVICE_CLASS_GENERIC_TRACKER,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            device_is_connected: true,
            pose_is_valid: true,
            has_battery: false,
            is_charging: false,
            battery_percentage: 0.0,
            matrix_3x4: identity_matrix_at(0.0, 1.65, 0.0),
            velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            retrieved_at_ns: 0,
            reference_generation: 0,
        }];
        st.feeder_metas.insert(
            1,
            FeederDeviceMeta {
                device_index: 1,
                device_class: DEVICE_CLASS_GENERIC_TRACKER,
                controller_role_hint: 0,
                tracking_system: "lighthouse".to_owned(),
                serial: "LHR-VIVE-PACING".to_owned(),
                model: "VIVE Tracker".to_owned(),
                manufacturer: "HTC".to_owned(),
                controller_type: String::new(),
                device_from_hand: None,
            },
        );
    }
    let counting = Arc::new(CountingHost {
        inner: base_host,
        frame_thread: thread::current().id(),
        raw_pose_calls: AtomicUsize::new(0),
    });

    let mut runtime =
        DriverRuntime::start(Arc::clone(&counting) as Arc<dyn DriverHost>, Some(ipc_path));
    let polls = || counting.raw_pose_calls.load(Ordering::Relaxed);
    runtime.run_frame(false);
    thread::sleep(Duration::from_millis(40));
    assert_eq!(polls(), 0, "polled before HMD readiness");

    let tracker = || {
        let overview = server.handle().overview_snapshot();
        overview.trackers.iter().find_map(|t| match &t.identity {
            TrackerIdentity::Persistent(HardwareTrackerId::Driver { hardware_id })
                if hardware_id.contains("LHR-VIVE-PACING") =>
            {
                t.position_m.map(|p| (p[0], t.tps))
            }
            _ => None,
        })
    };
    runtime.run_frame(true);
    assert!(
        wait_until(Duration::from_secs(4), || tracker().is_some()),
        "expected a physical tracker pose after a single ready frame"
    );
    runtime.run_frame(true);
    let (first_x, _) = tracker().unwrap();
    let first_poll = polls();
    let start = Instant::now();
    let delivered = wait_until(Duration::from_secs(3), || {
        tracker().is_some_and(|(x, tps)| x > first_x + 0.02 && tps > 250)
    });
    let elapsed = start.elapsed();
    let calls = polls() - first_poll;
    let (last_x, tps) = tracker().unwrap();
    eprintln!(
        "VIVE mock without RunFrame: {calls} polls in {elapsed:.3?} ({:.1} Hz), engine {tps} TPS, x={first_x:.3} -> {last_x:.3} m",
        calls as f64 / elapsed.as_secs_f64()
    );
    assert!(
        delivered,
        "expected tracker motion above the old 250 Hz cap"
    );
    assert!(calls as f64 / elapsed.as_secs_f64() > 250.0);

    runtime.cleanup();
    let stopped = polls();
    thread::sleep(Duration::from_millis(40));
    assert_eq!(polls(), stopped, "polled after cleanup");
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unresolved_nonzero_universe_id_throttles_chaperone_queries_and_resolves_immediately_on_change() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct ChaperoneCountingHost {
        inner: Arc<MockOpenVrHost>,
        chaperone_calls: AtomicUsize,
    }

    impl DriverHost for ChaperoneCountingHost {
        fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool {
            self.inner.add_virtual_tracker(bone, serial, tracker_role)
        }
        fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose) {
            self.inner.update_virtual_pose(bone, pose);
        }
        fn update_tracker_models(&self, models: TrackerModels) {
            self.inner.update_tracker_models(models);
        }
        fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>) {
            self.inner.update_skeletal_hand(side, frame);
        }
        fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool) {
            self.inner
                .update_virtual_battery(bone, battery_pct, charging);
        }
        fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64> {
            self.inner.get_raw_poses(out)
        }
        fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta> {
            self.inner.get_device_meta(device_index)
        }
        fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
            self.chaperone_calls.fetch_add(1, Ordering::SeqCst);
            self.inner.get_chaperone_sources()
        }
        fn log(&self, level: u8, message: &str) {
            self.inner.log(level, message);
        }
    }

    let _guard = IPC_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(target_os = "linux")]
    if run_in_isolated_ipc_dir() {
        return;
    }
    let dir = temp_test_dir("unresolved_universe_throttle");
    let server = start_test_server(dir.clone());
    let ipc_path = server.ipc_path().expect("desktop IPC path").to_path_buf();

    let base_host = MockOpenVrHost::new();
    {
        let mut st = base_host.state.lock().unwrap();
        // Streaming HMD reports non-zero universe ID 999999 that does not exist in chaperone JSON.
        st.universe_id = Some(999_999);
        st.chaperone_json = Some(
            r#"{"universes":[{"universeID":"777777","standing":{"translation":[1.0,0.0,0.0],"yaw":0.0}}]}"#
                .to_owned(),
        );
        st.feeder_poses = vec![FeederPoseSample {
            device_index: 0,
            device_class: DEVICE_CLASS_HMD,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            device_is_connected: true,
            pose_is_valid: true,
            has_battery: false,
            is_charging: false,
            battery_percentage: 0.0,
            matrix_3x4: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.6, 0.0, 0.0, 1.0, 0.0],
            velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            retrieved_at_ns: 0,
            reference_generation: 0,
        }];
        st.feeder_metas.insert(
            0,
            FeederDeviceMeta {
                device_index: 0,
                device_class: DEVICE_CLASS_HMD,
                controller_role_hint: 0,
                tracking_system: "oculus".to_owned(),
                serial: "STREAM-HMD-UNI".to_owned(),
                model: "Quest Streaming HMD".to_owned(),
                manufacturer: "Meta".to_owned(),
                controller_type: String::new(),
                device_from_hand: None,
            },
        );
    }

    let counting = Arc::new(ChaperoneCountingHost {
        inner: Arc::clone(&base_host),
        chaperone_calls: AtomicUsize::new(0),
    });

    let mut runtime =
        DriverRuntime::start(Arc::clone(&counting) as Arc<dyn DriverHost>, Some(ipc_path));
    let connected = wait_until(Duration::from_secs(4), || {
        runtime.run_frame(true);
        server.handle().calibration_status().driver_connected
    });
    assert!(connected);

    let probes = || counting.chaperone_calls.load(Ordering::SeqCst);
    assert!(
        wait_until(Duration::from_secs(2), || probes() > 0),
        "feeder never queried the initial universe"
    );
    thread::sleep(Duration::from_millis(250));
    assert_eq!(
        probes(),
        1,
        "unresolved universe must throttle repeat probes"
    );

    // A new universe bypasses the previous ID's retry delay, even without RunFrame.
    for id in [777_777, 888_888] {
        counting.chaperone_calls.store(0, Ordering::SeqCst);
        base_host.state.lock().unwrap().universe_id = Some(id);
        assert!(
            wait_until(Duration::from_millis(250), || probes() > 0),
            "feeder did not promptly query universe {id}"
        );
        thread::sleep(Duration::from_millis(80));
        assert_eq!(probes(), 1, "feeder repeated the lookup for universe {id}");
    }

    server.shutdown().unwrap();
    runtime.cleanup();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn vrresources_status_icons_are_valid_rgba_pngs() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let resources_dir = manifest_dir.join("resources").join("resources");
    let vrresources_path = resources_dir.join("driver.vrresources");
    let vrresources = std::fs::read_to_string(&vrresources_path)
        .expect("driver.vrresources must exist and be readable");

    for alias in ["\"GenericTracker\"", "\"DangoFBT Virtual Tracker\""] {
        assert!(
            vrresources.contains(alias),
            "driver.vrresources missing alias {alias}"
        );
    }

    let expected_keys = [
        (
            "Prop_NamedIconPathDeviceOff_String",
            "tracker_status_off.png",
        ),
        (
            "Prop_NamedIconPathDeviceSearching_String",
            "tracker_status_ready.png",
        ),
        (
            "Prop_NamedIconPathDeviceSearchingAlert_String",
            "tracker_status_ready_alert.png",
        ),
        (
            "Prop_NamedIconPathDeviceReady_String",
            "tracker_status_ready.png",
        ),
        (
            "Prop_NamedIconPathDeviceReadyAlert_String",
            "tracker_status_ready_alert.png",
        ),
        (
            "Prop_NamedIconPathDeviceNotReady_String",
            "tracker_status_error.png",
        ),
        (
            "Prop_NamedIconPathDeviceStandby_String",
            "tracker_status_standby.png",
        ),
        (
            "Prop_NamedIconPathDeviceStandbyAlert_String",
            "tracker_status_standby_alert.png",
        ),
        (
            "Prop_NamedIconPathDeviceAlertLow_String",
            "tracker_status_ready_low.png",
        ),
    ];
    for (key, file) in expected_keys {
        let needle = format!("\"{key}\": \"{{dangofbt}}/icons/{file}\"");
        assert!(
            vrresources.contains(&needle),
            "driver.vrresources missing expected mapping {needle}"
        );
    }

    let states = [
        "ready",
        "ready_alert",
        "ready_low",
        "error",
        "standby",
        "standby_alert",
        "off",
    ];
    let icons_dir = resources_dir.join("icons");
    for state in states {
        for (suffix, expected_px) in [("", 32u32), ("_2x", 64u32)] {
            let filename = format!("tracker_status_{state}{suffix}.png");
            let path = icons_dir.join(&filename);
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|err| panic!("missing icon {}: {err}", path.display()));
            assert!(
                bytes.len() >= 33 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n",
                "{filename} is not a valid PNG"
            );
            assert_eq!(
                &bytes[12..16],
                b"IHDR",
                "{filename} missing leading IHDR chunk"
            );
            let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            let bit_depth = bytes[24];
            let color_type = bytes[25];
            assert!(
                width == expected_px && height == expected_px && bit_depth == 8 && color_type == 6,
                "{filename} must be an exact {expected_px}x{expected_px} 8-bit RGBA PNG for SteamVR (got {width}x{height} bd={bit_depth} ct={color_type})"
            );
        }
    }
}

#[test]
fn openvr_rendermodel_objs_face_negative_z_with_outward_ccw_winding() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let models_dir = manifest_dir
        .join("resources")
        .join("resources")
        .join("rendermodels");

    for name in ["wifi_tracker", "virtual_tracker", "hid_tracker"] {
        let path = models_dir.join(name).join(format!("{name}.obj"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("missing rendermodel {}: {err}", path.display()));
        let mut verts: Vec<[f64; 3]> = Vec::new();
        let mut uvs: Vec<[f64; 2]> = Vec::new();
        let mut normals: Vec<[f64; 3]> = Vec::new();
        let mut front_faces = 0usize;
        let mut rear_faces = 0usize;

        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["v", x, y, z] => {
                    verts.push([x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap()])
                }
                ["vt", u, v] => uvs.push([u.parse().unwrap(), v.parse().unwrap()]),
                ["vn", x, y, z] => {
                    normals.push([x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap()])
                }
                ["f", a, b, c] => {
                    let parse = |tok: &str| {
                        let mut it = tok.split('/');
                        let vi: usize = it.next().unwrap().parse::<usize>().unwrap() - 1;
                        let ti: usize = it.next().unwrap().parse::<usize>().unwrap() - 1;
                        let ni: usize = it.next().unwrap().parse::<usize>().unwrap() - 1;
                        (verts[vi], uvs[ti], normals[ni])
                    };
                    let (pa, ta, na) = parse(a);
                    let (pb, tb, nb) = parse(b);
                    let (pc, tc, nc) = parse(c);
                    let ab = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let ac = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
                    let cross = [
                        ab[1] * ac[2] - ab[2] * ac[1],
                        ab[2] * ac[0] - ab[0] * ac[2],
                        ab[0] * ac[1] - ab[1] * ac[0],
                    ];
                    let len =
                        (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
                    assert!(len > 0.0, "{name}: degenerate triangle");
                    let avg_n = [
                        (na[0] + nb[0] + nc[0]) / 3.0,
                        (na[1] + nb[1] + nc[1]) / 3.0,
                        (na[2] + nb[2] + nc[2]) / 3.0,
                    ];
                    let dot =
                        (cross[0] * avg_n[0] + cross[1] * avg_n[1] + cross[2] * avg_n[2]) / len;
                    assert!(
                        dot > 0.9,
                        "{name}: triangle winding disagrees with vertex normal (dot={dot})"
                    );
                    let avg_u = (ta[0] + tb[0] + tc[0]) / 3.0;
                    let avg_z = (pa[2] + pb[2] + pc[2]) / 3.0;
                    if na[2] == -1.0 && nb[2] == -1.0 && nc[2] == -1.0 {
                        // Front face with LED/emblem must point along OpenVR forward (-Z).
                        assert!(avg_z < 0.0, "{name}: -Z cap expected at z < 0, got {avg_z}");
                        assert!(
                            avg_u < 0.75,
                            "{name}: -Z cap must map to front face atlas, got u={avg_u}"
                        );
                        front_faces += 1;
                    } else if na[2] == 1.0 && nb[2] == 1.0 && nc[2] == 1.0 {
                        // Plain rear cap must point toward body (+Z).
                        assert!(avg_z > 0.0, "{name}: +Z cap expected at z > 0, got {avg_z}");
                        assert!(
                            avg_u > 244.0 / 256.0,
                            "{name}: +Z cap must map to plain rear swatch, got u={avg_u}"
                        );
                        rear_faces += 1;
                    }
                }
                _ => {}
            }
        }
        assert!(
            front_faces > 0,
            "{name}: expected textured -Z front cap faces"
        );
        assert!(rear_faces > 0, "{name}: expected plain +Z rear cap faces");
    }
}
