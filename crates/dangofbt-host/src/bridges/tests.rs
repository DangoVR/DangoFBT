use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneState, MonoTime, Point, PoseFrame, PoseTime, ProfileEpoch, ROUTE_VMC,
    ROUTE_VRCHAT, Revision, Rotation, SkeletonProportions, Vector, WorldSpace,
};
use dangofbt_protocol::osc::{self, OscArg, OscMessage, OscPacket, vrchat};
use dangofbt_protocol::vmc::{INIT_REQUEST_ADDRESS, UnityBone, VmcFrame, VmcMessage, VrmOffsets};
use dangofbt_state::BridgeTopology;

use super::osc::VrchatOscSharedState;
use super::recording::{
    BvhRecordingStatus, RecordingControl, RecordingFile, open_unique_bvh_file, recording_queue,
};
use super::vmc::{encode_vmc, encode_vmc_init_request, vmc_hip_position, vmc_input_scale};
use crate::server_logs::ServerLogBuffer;

#[test]
fn vmc_mirrors_the_opposite_limb_and_anchors_only_the_root_translation() {
    let mut frame = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    frame.bones[Bone::Hip.index()].head = Point::new(1.0, 2.0, 3.0);
    frame.bones[Bone::LeftUpperLeg.index()].head = Point::new(2.0, 2.0, 3.0);
    frame.bones[Bone::RightUpperLeg.index()].head = Point::new(5.0, 4.0, 3.0);
    let mut topology = BridgeTopology {
        topology_revision: Revision(1),
        active_routes: [0; BONE_COUNT],
        driver_trackers: Box::new([]),
    };
    topology.active_routes[Bone::Hip.index()] = ROUTE_VMC;
    topology.active_routes[Bone::LeftUpperLeg.index()] = ROUTE_VMC;
    for (mirror, anchor, hip, left) in [
        (false, None, [1.0, 2.0, 3.0], [1.0, 0.0, 0.0]),
        (true, None, [-1.0, 2.0, 3.0], [-4.0, 2.0, 0.0]),
        (true, Some(0.91), [0.0, 0.91, 0.0], [-4.0, 2.0, 0.0]),
    ] {
        let mut bytes = Vec::new();
        encode_vmc(
            &frame, &topology, mirror, anchor, None, 1.70, 0.0, &mut bytes,
        )
        .unwrap();
        let mut decoded = VmcFrame::new();
        decoded.decode(&bytes).unwrap();
        assert_eq!(decoded.bone(UnityBone::Hips).unwrap().position.0, hip);
        assert_eq!(
            decoded.bone(UnityBone::LeftUpperLeg).unwrap().position.0,
            left
        );
    }
}

#[test]
fn vmc_and_vrchat_respect_independent_routing_bits_and_vrm_offsets() {
    let mut frame = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    frame.bones[Bone::Hip.index()].head = Point::new(0.0, 1.0, 0.0);
    frame.bones[Bone::LeftUpperLeg.index()].head = Point::new(-0.1, 0.9, 0.0);
    let mut topology = BridgeTopology {
        topology_revision: Revision(1),
        active_routes: [0; BONE_COUNT],
        driver_trackers: Box::new([]),
    };
    // Route Hip only to VRChat and LeftUpperLeg only to VMC.
    topology.active_routes[Bone::Hip.index()] = ROUTE_VRCHAT;
    topology.active_routes[Bone::LeftUpperLeg.index()] = ROUTE_VMC;

    let vrm = VrmOffsets::from_json(
        r#"{
              "nodes": [
                { "translation": [0.0, 0.85, 0.0] },
                { "translation": [-0.09, -0.05, 0.0] }
              ],
              "extensions": {
                "VRM": {
                  "humanoid": {
                    "humanBones": [
                      { "bone": "hips", "node": 0 },
                      { "bone": "leftUpperLeg", "node": 1 }
                    ]
                  }
                }
              }
            }"#,
    )
    .unwrap();
    let mut bytes = Vec::new();
    encode_vmc(
        &frame,
        &topology,
        false,
        Some(0.95),
        Some(&vrm),
        1.70,
        0.0,
        &mut bytes,
    )
    .unwrap();
    let mut decoded = VmcFrame::new();
    decoded.decode(&bytes).unwrap();
    assert!(decoded.bone(UnityBone::Hips).is_none());
    assert_eq!(
        decoded.bone(UnityBone::LeftUpperLeg).unwrap().position.0,
        [-0.09, -0.05, 0.0]
    );
}

#[test]
fn vrchat_binding_trial_preserves_physical_and_neutral_packets_for_each_tracker_set() {
    use super::pose::encode_vrchat;
    use super::vrchat_trial::{Offsets, encode_sample};
    use dangofbt_domain::{BindingOffset, Metres};

    let frame = PoseFrame {
        sequence: 29,
        profile_epoch: ProfileEpoch(3),
        topology_revision: Revision(8),
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(64))),
        bones: [BoneState::new(
            Point::ORIGIN,
            Point::new(0.2, 0.4, -0.1),
            Rotation::IDENTITY,
        ); BONE_COUNT],
        head_position: None,
    };
    let offsets = [BindingOffset {
        up: Metres(0.04),
        forward: Metres(-0.01),
    }; vrchat::TRACKER_COUNT];
    for count in [0, 3, 5, 6, 8] {
        let mut routes = [ROUTE_VMC; BONE_COUNT];
        for bone in vrchat::tracker_bones().take(count) {
            routes[bone.index()] |= ROUTE_VRCHAT;
        }
        let mut original = Vec::new();
        encode_vrchat(&frame, &routes, true, |_, bone| bone.tail, &mut original).unwrap();
        for candidate in [None, Some(&Offsets::default())] {
            let mut bytes = Vec::new();
            let sample = encode_sample(&frame, &routes, candidate, true, &mut bytes).unwrap();
            assert_eq!(bytes, original);
            assert_eq!(sample.points.iter().flatten().count(), count);
        }
        let mut bytes = Vec::new();
        let sample = encode_sample(&frame, &routes, Some(&offsets), false, &mut bytes).unwrap();
        if count == 0 {
            assert!(bytes.is_empty());
            continue;
        }
        let OscPacket::Bundle(bundle) = osc::decode(&bytes).unwrap() else {
            panic!()
        };
        assert_eq!(bundle.contents.len(), count * 2);
        for (index, point) in sample.points.iter().enumerate() {
            assert_eq!(point.is_some(), index < count);
            if let Some(point) = point {
                assert_eq!(point.original, Point::new(0.2, 0.4, -0.1));
                assert!(point.output.distance(Point::new(0.2, 0.44, -0.09)) < 1e-6);
            }
        }
    }
}

#[test]
fn bvh_recording_with_directory_path_creates_timestamped_file() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-dir-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let mut file = RecordingFile::new(Arc::clone(&status), Arc::new(|| {}));
    let logs = ServerLogBuffer::default();
    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.clone(),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    let output_path = rx.recv().unwrap().unwrap();
    assert!(file.error.is_none());
    assert!(status.lock().unwrap().active);
    let frame = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    file.frame(&frame, &logs);
    file.finish(&logs);
    assert!(file.error.is_none());

    let entries: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0], output_path);
    let name = entries[0].file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("bvh-recording-"));
    assert!(name.ends_with(".bvh"));
    let contents = fs::read_to_string(&entries[0]).unwrap();
    assert!(contents.starts_with("HIERARCHY"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn open_unique_bvh_file_never_overwrites_existing_files_or_same_second_dir_captures() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-unique-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let explicit = dir.join("capture.bvh");
    let (p0, mut f0) = open_unique_bvh_file(&explicit).unwrap();
    f0.write_all(b"first").unwrap();
    drop(f0);
    let (p1, mut f1) = open_unique_bvh_file(&explicit).unwrap();
    f1.write_all(b"second").unwrap();
    drop(f1);
    let (p2, mut f2) = open_unique_bvh_file(&explicit).unwrap();
    f2.write_all(b"third").unwrap();
    drop(f2);
    assert_eq!(p0, explicit);
    assert_eq!(p1, dir.join("capture-1.bvh"));
    assert_eq!(p2, dir.join("capture-2.bvh"));
    assert_eq!(fs::read(&p0).unwrap(), b"first");
    assert_eq!(fs::read(&p1).unwrap(), b"second");
    assert_eq!(fs::read(&p2).unwrap(), b"third");

    // Same-second directory captures also allocate distinct files.
    let (d0, _) = open_unique_bvh_file(&dir).unwrap();
    let (d1, _) = open_unique_bvh_file(&dir).unwrap();
    assert_ne!(d0, d1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_open_failure_rejects_start_without_marking_active() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-fail-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let blocker = dir.join("not-a-dir");
    fs::write(&blocker, b"file").unwrap();

    let logs = Arc::new(ServerLogBuffer::default());
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let (mut sink, worker) =
        recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
    let worker_thread = thread::spawn(move || worker.run());

    // Creating a file beneath an existing regular file fails.
    let err = sink
        .start(blocker.join("bad.bvh"), SkeletonProportions::default())
        .unwrap_err();
    assert!(!sink.active);
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.path.is_none());
    assert!(snap.last_error.is_some());
    assert!(snap.generation >= 1);
    drop(err);

    drop(sink);
    worker_thread.join().unwrap().unwrap();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_overflow_and_write_error_clear_active_and_invoke_callback() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-err-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let logs = ServerLogBuffer::default();
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let stopped_calls = Arc::new(AtomicU64::new(0));
    let stopped_cb = {
        let stopped_calls = Arc::clone(&stopped_calls);
        Arc::new(move || {
            stopped_calls.fetch_add(1, Ordering::SeqCst);
        })
    };
    let mut file = RecordingFile::new(Arc::clone(&status), stopped_cb);
    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.join("overflow.bvh"),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    assert!(rx.recv().unwrap().is_ok());
    assert!(status.lock().unwrap().active);

    // Overflow stops recording, sets last_error, and invokes on_stopped.
    file.apply(RecordingControl::Overflow, &logs);
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());
    assert_eq!(stopped_calls.load(Ordering::SeqCst), 1);
    assert!(file.error.is_some());

    // Starting a fresh recording clears RecordingFile::error and previous last_error.
    let (reply, rx) = mpsc::sync_channel(1);
    file.apply(
        RecordingControl::Start {
            path: dir.join("write-err.bvh"),
            proportions: SkeletonProportions::default(),
            reply,
        },
        &logs,
    );
    assert!(rx.recv().unwrap().is_ok());
    assert!(file.error.is_none());
    assert!(status.lock().unwrap().last_error.is_none());

    // Non-monotonic timestamp causes write_frame to error, clearing active and invoking callback.
    let frame2 = PoseFrame {
        sequence: 1,
        profile_epoch: ProfileEpoch(0),
        topology_revision: Revision(1),
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(20))),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    let frame1 = PoseFrame {
        solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(10))),
        ..frame2
    };
    file.frame(&frame2, &logs);
    assert!(file.error.is_none());
    file.frame(&frame1, &logs);
    assert!(file.error.is_some());
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());
    assert_eq!(stopped_calls.load(Ordering::SeqCst), 2);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bvh_recording_overflow_sets_status_error_yet_worker_shutdown_returns_ok() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-bvh-overflow-shutdown-test-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();

    let logs = Arc::new(ServerLogBuffer::default());
    let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
    let (mut sink, worker) =
        recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
    let worker_thread = thread::spawn(move || worker.run());

    sink.start(dir.join("overflow.bvh"), SkeletonProportions::default())
        .unwrap();
    assert!(status.lock().unwrap().active);

    sink.control(RecordingControl::Overflow);
    sink.active = false;

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let snap = status.lock().unwrap().clone();
        if !snap.active && snap.last_error.is_some() {
            break;
        }
        assert!(Instant::now() < deadline, "timed out waiting for overflow");
        thread::sleep(Duration::from_millis(2));
    }

    drop(sink);
    worker_thread.join().unwrap().unwrap();
    let snap = status.lock().unwrap().clone();
    assert!(!snap.active);
    assert!(snap.last_error.is_some());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vrchat_avatar_rejects_malformed_messages_and_separates_sources() {
    let state = VrchatOscSharedState::default();
    let first = "127.0.0.1:9010".parse().unwrap();
    let second = "127.0.0.1:9020".parse().unwrap();
    state.set_started(9001, first, true);
    let send = |source, path: &str, args| {
        state.ingest_avatar(
            source,
            &OscPacket::Message(OscMessage {
                address: path.into(),
                args,
            }),
            1,
        )
    };
    let id = || vec![OscArg::String("avtr_A".into())];
    send(first, "/avatar/change", id());
    send(first, "/avatar/eyeheight", vec![OscArg::Float(1.5)]);
    for arg in [
        OscArg::Float(0.0),
        OscArg::Float(-1.0),
        OscArg::Float(f32::NAN),
        OscArg::Float(f32::INFINITY),
        OscArg::String("2".into()),
        OscArg::Int(2),
    ] {
        send(second, "/avatar/eyeheight", vec![arg]);
    }
    for args in [
        vec![],
        vec![OscArg::String(" ".into())],
        vec![OscArg::String("".into())],
        vec![OscArg::Int(1)],
        vec![OscArg::String("avtr_B".into()), OscArg::Int(1)],
    ] {
        send(second, "/avatar/change", args);
    }
    assert_eq!(
        state.avatar(1),
        (Some("avtr_A".into()), Some(1.5), None, None)
    );
    send(second, "/avatar/eyeheight", vec![OscArg::Float(1.7)]);
    assert_eq!(state.avatar(1), (None, Some(1.7), None, None));
    state.upsert_discovered_target("one".into(), "Client A".into(), first, None, 100);
    state.upsert_discovered_target("two".into(), "Client B".into(), second, None, 100);
    assert_eq!(state.avatar(1), (None, None, None, None));
    send(first, "/avatar/change", id());
    send(second, "/avatar/eyeheight", vec![OscArg::Float(1.8)]);
    assert_eq!(state.avatar(1), (Some("avtr_A".into()), None, None, None));
    state.select_target("two").unwrap();
    assert_eq!(state.avatar(1), (None, None, None, None));
    send(second, "/avatar/change", id());
    state.remove_discovered_target("two");
    assert_eq!(state.avatar(1), (None, None, None, None));
    state.set_local_ip("192.168.1.2".parse().unwrap());
    state.upsert_discovered_target(
        "one".into(),
        "Client A".into(),
        "192.168.1.2:9010".parse().unwrap(),
        None,
        110,
    );
    send(first, "/avatar/change", id());
    assert_eq!(state.avatar(1), (Some("avtr_A".into()), None, None, None));
    state.upsert_discovered_target(
        "one".into(),
        "Client A".into(),
        "192.168.1.3:9010".parse().unwrap(),
        None,
        120,
    );
    send(first, "/avatar/change", id());
    assert_eq!(state.avatar(1), (None, None, None, None));
    state.set_started(9001, first, false);
    send("192.168.1.3:9000".parse().unwrap(), "/avatar/change", id());
    assert_eq!(state.avatar(1), (None, None, None, None));
    assert_eq!(state.current_output(), Some(first));
}

#[test]
fn vrchat_headset_height_is_signed_and_expires_independently_of_eye_and_wrists() {
    let state = VrchatOscSharedState::default();
    let source = "127.0.0.1:9010".parse().unwrap();
    state.set_started(9001, source, false);
    let send = |path: &str, args, at| {
        state.ingest_avatar(
            source,
            &OscPacket::Message(OscMessage {
                address: path.into(),
                args,
            }),
            at,
        );
    };
    let head = "/tracking/vrsystem/head/pose";
    let pose = |y| [0.5, y, -0.5, 1.0, 2.0, 3.0].map(OscArg::Float).to_vec();
    send("/avatar/eyeheight", vec![OscArg::Float(1.5)], 1);
    send("/tracking/trackers/head/position", pose(1.8), 1);
    assert_eq!(state.avatar(1), (None, Some(1.5), None, None));
    send(head, pose(0.0), 2);
    assert_eq!(state.avatar(2).3, Some(0.0));
    send(head, pose(-0.25), 3);
    send("/tracking/vrsystem/leftwrist/pose", pose(0.0), 200);
    send("/tracking/vrsystem/rightwrist/pose", pose(0.5), 200);
    for args in [
        vec![OscArg::Float(0.0); 5],
        vec![OscArg::Float(0.0); 7],
        vec![OscArg::Int(0); 6],
        pose(f32::INFINITY),
    ] {
        send(head, args, 400);
    }
    for i in 0..6 {
        let mut args = pose(1.7);
        args[i] = OscArg::Float(f32::NAN);
        send(head, args, 400);
    }
    assert_eq!(state.avatar(503), (None, Some(1.5), Some(0.5), Some(-0.25)));
    assert_eq!(state.avatar(504), (None, Some(1.5), Some(0.5), None));
    send(head, pose(1.7), 600);
    assert_eq!(state.avatar(701), (None, Some(1.5), None, Some(1.7)));
}

#[test]
fn vrchat_wrist_distance_requires_fresh_synchronized_poses_from_one_avatar() {
    let state = VrchatOscSharedState::default();
    let first = "127.0.0.1:9010".parse().unwrap();
    let second = "127.0.0.1:9020".parse().unwrap();
    state.set_started(9001, first, true);
    let send = |source, path: &str, args, at| {
        state.ingest_avatar(
            source,
            &OscPacket::Message(OscMessage {
                address: path.into(),
                args,
            }),
            at,
        );
    };
    let left = "/tracking/vrsystem/leftwrist/pose";
    let right = "/tracking/vrsystem/rightwrist/pose";
    let pose = || vec![OscArg::Float(0.0); 6];
    let distance = |now| state.avatar(now).2;
    send(first, left, pose(), 1);
    for args in [
        vec![OscArg::Float(0.0); 5],
        vec![OscArg::Float(0.0); 7],
        vec![OscArg::Int(0); 6],
    ] {
        send(first, right, args, 2);
        assert_eq!(distance(2), None);
    }
    for i in 0..6 {
        let mut args = pose();
        args[i] = OscArg::Float(f32::NAN);
        send(first, right, args, 2);
        assert_eq!(distance(2), None);
    }
    send(second, right, pose(), 3);
    assert_eq!(distance(3), None);
    send(second, left, pose(), 104);
    assert_eq!(distance(104), None);
    send(second, right, pose(), 204);
    assert_eq!(distance(604), Some(0.0));
    assert_eq!(distance(605), None);
    send(second, left, pose(), 606);
    send(
        second,
        "/avatar/change",
        vec![OscArg::String("avtr_A".into())],
        607,
    );
    send(second, right, pose(), 608);
    assert_eq!(distance(608), None);
    send(second, left, pose(), 609);
    assert_eq!(distance(609), Some(0.0));
    let message = |path: &str, args| {
        OscPacket::Message(OscMessage {
            address: path.into(),
            args,
        })
    };
    state.ingest_avatar(
        second,
        &OscPacket::Bundle(osc::OscBundle {
            timetag: 1,
            contents: vec![
                message(left, pose()),
                message("/avatar/change", vec![OscArg::String("avtr_B".into())]),
                message(right, pose()),
            ],
        }),
        610,
    );
    assert_eq!(distance(610), None);
    state.reset(true, false);
    send(second, left, pose(), 610);
    assert_eq!(distance(610), None);
    state.upsert_discovered_target("one".into(), "Client A".into(), first, None, 611);
    state.upsert_discovered_target("two".into(), "Client B".into(), second, None, 611);
    send(second, left, pose(), 612);
    send(second, right, pose(), 612);
    send(second, "/tracking/vrsystem/head/pose", pose(), 612);
    assert_eq!(distance(612), None);
    assert_eq!(state.avatar(612).3, None);
}

#[test]
fn vrchat_avatar_lookup_follows_selection_and_never_overwrites_a_live_event() {
    let state = VrchatOscSharedState::default();
    let local = "127.0.0.1:9000".parse().unwrap();
    let query = "127.0.0.1:64455".parse().unwrap();
    let other = "192.168.1.10:9000".parse().unwrap();
    let other_query = "192.168.1.10:8080".parse().unwrap();
    state.set_started(53742, local, true);
    let announce = || {
        state.upsert_discovered_target("a".into(), "A".into(), local, Some(query), 1);
        state.upsert_discovered_target("b".into(), "B".into(), other, Some(other_query), 1);
    };
    announce();
    state.recover_avatar(|addr| {
        assert_eq!(addr, query);
        None
    });
    announce();
    state.recover_avatar(|_| panic!("unsupported endpoint queried again"));
    state.select_target("b").unwrap();
    state.recover_avatar(|addr| {
        assert_eq!(addr, other_query);
        state.select_target("a").unwrap();
        Some("avtr_wrong".into())
    });
    assert_eq!(state.avatar(1).0, None);
    state.recover_avatar(|_| Some("avtr_current".into()));
    let send = |path: &str, arg| {
        state.ingest_avatar(
            "127.0.0.1:55000".parse().unwrap(),
            &OscPacket::Message(OscMessage {
                address: path.into(),
                args: vec![arg],
            }),
            1,
        );
    };
    send("/avatar/eyeheight", OscArg::Float(1.6));
    assert_eq!(
        state.avatar(1),
        (Some("avtr_current".into()), Some(1.6), None, None)
    );
    state.select_target("b").unwrap();
    state.select_target("a").unwrap();
    state.recover_avatar(|_| {
        send("/avatar/change", OscArg::String("avtr_live".into()));
        Some("avtr_stale".into())
    });
    assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_live"));
}

#[test]
fn vrchat_ambiguous_senders_cannot_select_another_clients_proportions() {
    let state = VrchatOscSharedState::default();
    let first = "192.168.1.2:9000".parse().unwrap();
    let second = "127.0.0.1:9002".parse().unwrap();
    let sender = "127.0.0.1:54321".parse().unwrap();
    state.set_started(9001, first, true);
    state.set_local_ip("192.168.1.2".parse().unwrap());
    let send = |source, id: &str| {
        state.ingest_avatar(
            source,
            &OscPacket::Message(OscMessage {
                address: "/avatar/change".into(),
                args: vec![OscArg::String(id.into())],
            }),
            1,
        );
    };
    send("192.168.1.7:9000".parse().unwrap(), "avtr_remote");
    assert_eq!(state.avatar(1).0, None);
    send(sender, "avtr_a");
    state.upsert_discovered_target("a".into(), "A".into(), first, None, 10);
    assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_a"));
    state.upsert_discovered_target("b".into(), "B".into(), second, None, 20);
    send(sender, "avtr_unknown");
    assert_eq!(state.avatar(1).0, None);
    send(first, "avtr_a");
    send(second, "avtr_b");
    send(sender, "avtr_unknown");
    assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_a"));
    state.prune_discovered_targets(100, 30);
    send(sender, "avtr_late");
    assert_eq!(state.avatar(1).0, None);
    state.upsert_discovered_target("b".into(), "B".into(), second, None, 101);
    send(sender, "avtr_b");
    assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_b"));
}

#[test]
fn vrchat_clear_ignores_pending_and_in_flight_lookups() {
    let state = VrchatOscSharedState::default();
    let addr = "127.0.0.1:9000".parse().unwrap();
    state.set_started(9001, addr, true);
    for port in [9100, 9101] {
        let query = SocketAddr::from(([127, 0, 0, 1], port));
        state.upsert_discovered_target("a".into(), "A".into(), addr, Some(query), 1);
        if port == 9100 {
            state.forget_avatar();
            state.recover_avatar(|_| panic!("cleared before lookup"));
        } else {
            state.recover_avatar(|_| {
                state.forget_avatar();
                Some("avtr_old".into())
            });
        }
        assert_eq!(state.avatar(1).0, None);
    }
}

#[test]
fn vrchat_restart_on_same_udp_port_replaces_the_previous_avatar() {
    let state = VrchatOscSharedState::default();
    let udp = "127.0.0.1:9000".parse().unwrap();
    state.set_started(9001, udp, true);
    for (port, id) in [(64455, "avtr_first"), (64456, "avtr_second")] {
        let query = SocketAddr::from(([127, 0, 0, 1], port));
        state.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 1);
        assert_eq!(state.avatar(1).0, None);
        state.recover_avatar(|addr| {
            assert_eq!(addr, query);
            Some(id.into())
        });
        assert_eq!(state.avatar(1).0.as_deref(), Some(id));
    }
}

#[test]
fn vrchat_osc_shared_state_manages_discovered_targets_and_selection() {
    let state = VrchatOscSharedState::default();
    let fallback: SocketAddr = "127.0.0.1:9000".parse().unwrap();
    state.set_started(9001, fallback, true);
    // Auto mode reports no active target until one is discovered.
    assert_eq!(state.current_output(), None);

    let first: SocketAddr = "127.0.0.1:9010".parse().unwrap();
    let second: SocketAddr = "192.168.1.42:9020".parse().unwrap();
    state.upsert_discovered_target(
        "VRChat-Client-1._osc._udp.local".into(),
        "VRChat-Client-1".into(),
        first,
        None,
        100,
    );
    // Auto-selects the first discovered target.
    assert_eq!(state.current_output(), Some(first));

    state.upsert_discovered_target(
        "VRChat-Client-2._osc._udp.local".into(),
        "VRChat-Client-2".into(),
        second,
        None,
        200,
    );
    // Keeps the current selection when a second target appears.
    assert_eq!(state.current_output(), Some(first));

    state
        .select_target("VRChat-Client-2._osc._udp.local")
        .unwrap();
    assert_eq!(state.current_output(), Some(second));
    assert!(
        state
            .select_target("VRChat-Client-missing._osc._udp.local")
            .is_err()
    );

    let snap = state.snapshot_discovered_targets();
    assert_eq!(snap.len(), 2);
    assert!(!snap[0].selected);
    assert!(snap[1].selected);

    // Removing the selected target falls back to the remaining target, then None.
    state.remove_discovered_target("VRChat-Client-2._osc._udp.local");
    assert_eq!(state.current_output(), Some(first));
    state.prune_discovered_targets(50_000, 30_000);
    assert!(state.snapshot_discovered_targets().is_empty());
    assert_eq!(state.current_output(), None);

    // Manual mode uses the configured target directly.
    state.set_started(9001, fallback, false);
    assert_eq!(state.current_output(), Some(fallback));
}

#[test]
fn vmc_height_scaling_init_request_and_floor_relative_hip_math() {
    let vrm_json = r#"{
            "nodes": [
                {"translation": [0.0, 0.8, 0.0]},
                {"translation": [0.0, 0.1, 0.0]},
                {"translation": [0.0, 0.15, 0.0]},
                {"translation": [0.0, 0.15, 0.0]},
                {"translation": [0.0, 0.1, 0.0]},
                {"translation": [0.0, 0.1, 0.0]}
            ],
            "extensions": {
                "VRM": {
                    "humanoid": {
                        "humanBones": [
                            {"bone": "hips", "node": 0},
                            {"bone": "spine", "node": 1},
                            {"bone": "chest", "node": 2},
                            {"bone": "upperChest", "node": 3},
                            {"bone": "neck", "node": 4},
                            {"bone": "head", "node": 5}
                        ]
                    }
                }
            }
        }"#;
    let vrm = VrmOffsets::from_json(vrm_json).unwrap();
    assert!((vrm.vrm_height() - 1.3).abs() < 1e-5);
    assert!((vrm.output_rest_height() - 1.4).abs() < 1e-5);

    // Input scale = user_height / vrm_height.
    let scale = vmc_input_scale(1.95, Some(&vrm));
    assert!((scale - 1.5).abs() < 1e-5);

    // Avatar-scale /Pos scales by `scale`; /Pos/Local stays in device scale.
    let mut frame = VmcFrame::new();
    let pos_msg = OscMessage {
        address: "/VMC/Ext/Tra/Pos".into(),
        args: vec![
            OscArg::String("T1".into()),
            OscArg::Float(1.0),
            OscArg::Float(2.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(1.0),
        ],
    };
    let local_msg = OscMessage {
        address: "/VMC/Ext/Tra/Pos/Local".into(),
        args: vec![
            OscArg::String("T2".into()),
            OscArg::Float(1.0),
            OscArg::Float(2.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(0.0),
            OscArg::Float(1.0),
        ],
    };
    frame.update(VmcMessage::from_osc(&pos_msg).unwrap());
    frame.update(VmcMessage::from_osc(&local_msg).unwrap());
    let trackers: HashMap<&str, _> = frame.trackers().collect();
    assert!((trackers["T1"].scaled_transform(scale).position.0[1] - 3.0).abs() < 1e-5);
    assert!((trackers["T2"].scaled_transform(scale).position.0[1] - 2.0).abs() < 1e-5);

    // /VMC/Ext/Req encodes cleanly.
    let mut req_bytes = Vec::new();
    encode_vmc_init_request(&mut req_bytes).unwrap();
    let decoded = osc::decode(&req_bytes).unwrap();
    assert_eq!(
        decoded,
        OscPacket::Message(OscMessage {
            address: INIT_REQUEST_ADDRESS.into(),
            args: Vec::new(),
        })
    );

    // Floor-relative hip calculation when hip anchoring is off.
    let mut pose = PoseFrame {
        sequence: 1,
        profile_epoch: dangofbt_domain::ProfileEpoch(1),
        topology_revision: dangofbt_domain::Revision(1),
        solved_at: PoseTime(dangofbt_domain::MonoTime::from_elapsed(Duration::ZERO)),
        bones: std::array::from_fn(|_| dangofbt_domain::BoneState::default()),
        head_position: None,
    };
    pose.bones[Bone::Head.index()].head = Point::new(0.0, 1.8, 0.0);
    pose.bones[Bone::Hip.index()].head = Point::new(0.0, 1.0, 0.0);
    // Without VRM and with floor_level = 0.2: hip y shifts by -0.2 -> 0.8.
    let hip_no_vrm = vmc_hip_position(&pose, None, false, false, 1.6, 0.2);
    assert!((hip_no_vrm.0[1] - 0.8).abs() < 1e-5);
    // With VRM (output_rest_height = 1.4, skeleton_height = 1.6, floor = 0.2):
    // floor_relative_head.y = (1.8 - 0.2) * (1.4 / 1.6) = 1.4; head_offset.y = 0.6 -> hip.y = 0.8.
    let hip_with_vrm = vmc_hip_position(&pose, Some(&vrm), false, false, 1.6, 0.2);
    assert!((hip_with_vrm.0[1] - 0.8).abs() < 1e-5);
}

#[test]
fn vrchat_reset_head_yaw_align_encodes_expected_message() {
    let head: Rotation<WorldSpace, WorldSpace> =
        Rotation::from_axis_angle(Vector::<WorldSpace>::Y, std::f32::consts::FRAC_PI_2);
    let msg = vrchat::head_yaw_align(head);
    assert_eq!(msg.address, vrchat::HEAD_ROTATION_PATH);
    assert_eq!(msg.args.len(), 3);
    let mut bytes = Vec::new();
    osc::encode(&OscPacket::Message(msg), &mut bytes).unwrap();
    let OscPacket::Message(decoded) = osc::decode(&bytes).unwrap() else {
        panic!("expected OSC message");
    };
    assert_eq!(decoded.address, "/tracking/trackers/head/rotation");
    match decoded.args.as_slice() {
        [OscArg::Float(x), OscArg::Float(y), OscArg::Float(z)] => {
            assert!(x.abs() < 1e-3);
            assert!((y + 90.0).abs() < 1e-2);
            assert!(z.abs() < 1e-3);
        }
        other => panic!("unexpected args: {other:?}"),
    }
}
