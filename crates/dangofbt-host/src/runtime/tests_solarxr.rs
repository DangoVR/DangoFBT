use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_bridge_solarxr::{
    DriverPeer, DriverRegistry, Session, capture_driver_settings, encode_feed_update,
};
use dangofbt_domain::RoutingOutput as StateRoutingOutput;
use dangofbt_domain::{
    BONE_COUNT, Bone, ChannelIndex, Command, EphemeralOrigin, FallbackChainTier, FallbackFrameMeta,
    FallbackHandAvailability, FallbackReducedHandMeta, HardwareTrackerId, IngressEvent,
    LiveChannel, MonoTime, PoseTime, RawRotation, RawSample, TrackerHardwareMeta, TrackerIdentity,
    TransportOrigin,
};
use dangofbt_host_core::HostOptions;
use dangofbt_protocol::solarxr::{
    self, AddTrackerStatus, AutoBoneProcessType, BoneMask, DRIVER_EXT_FALLBACK_V1, DataFeedConfig,
    DriverExtensions, DriverIncoming, DriverRequest, FallbackAvailability, FeedRequest,
    HandshakeStatus, Request, Requests, ResetType, RoutingOutput, RoutingOutputState, WireVersion,
};

use super::RunningServer;

fn routing_server() -> (PathBuf, RunningServer) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "dangofbt_solarxr_routing_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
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
    (dir, server)
}

fn handshake(name: &str, extensions: DriverExtensions) -> Vec<u8> {
    solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::HandshakeRequest {
            driver_name: name,
            bone_mask: Some(BoneMask::all()),
            extensions,
        },
    }])
}

#[test]
fn start_and_close_data_feed_schedule_and_clear_periodic_updates() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut session = Session::default();

    let mut start_only = Vec::new();
    let hex = "04000000b6ffffff0400000002000000300000000c00000008000c0007000800080000000000000204000000deffffff040000000000000008000e000700080008000000000000020c00000000000600080004000600000004000000020000001c0000000c00000000000600060004000600000015000600080006000600000000001400";
    for i in (0..hex.len()).step_by(2) {
        start_only.push(u8::from_str_radix(&hex[i..i + 2], 16).unwrap());
    }
    let parsed = solarxr::decode_requests(&start_only).unwrap();
    assert_eq!(parsed.feed_intervals_ms, vec![vec![20, 21]]);
    let _ = session.handle_bundle(&start_only, core);
    assert!(session.next_feed_wait(Instant::now()).is_none());

    let requests = Requests {
        version: Some(WireVersion::Rewrite),
        rpc: Vec::new(),
        feeds: vec![FeedRequest::StartDataFeed { count: 2 }],
        feed_intervals_ms: vec![vec![25, 50]],
        feed_configs: vec![vec![DataFeedConfig::full(25), DataFeedConfig::full(50)]],
        poll_configs: Vec::new(),
        driver: Vec::new(),
    };
    let initial =
        session.dispatch_requests(requests, core, WireVersion::Rewrite, false, Instant::now());
    assert!(!initial.is_empty());
    assert!(session.next_feed_wait(Instant::now()).is_some());

    let t_future = Instant::now() + Duration::from_millis(30);
    let due_one = session.poll_due_feeds(core, t_future);
    assert!(!due_one.is_empty());
    let t_later = Instant::now() + Duration::from_millis(60);
    let due_two = session.poll_due_feeds(core, t_later);
    assert!(!due_two.is_empty());

    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tracking_pause_state_and_nonblocking_delayed_reset_with_cancel() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut session = Session::default();

    let pause_req = solarxr::encode_tracking_pause_state_request(Some(7));
    let pause_resp = session.handle_bundle(&pause_req, core);
    assert!(!pause_resp.is_empty());

    let t0 = Instant::now();
    let reset_req = solarxr::encode_reset_request(Some(9), ResetType::Yaw, &[], Some(2.0));
    let started = session.handle_bundle_at(&reset_req, core, false, t0);
    assert!(!started.is_empty());
    assert!(session.next_feed_wait(t0).is_some());

    let cancel_req = solarxr::encode_cancel_reset_request(Some(10));
    let canceled = session.handle_bundle_at(&cancel_req, core, false, t0);
    assert!(!canceled.is_empty());
    assert!(session.next_feed_wait(t0).is_none());

    let _ = session.handle_bundle_at(&reset_req, core, false, t0);
    assert!(
        session
            .poll_due_with_driver(core, false, t0 + Duration::from_millis(500))
            .is_empty()
    );
    let finished = session.poll_due_with_driver(core, false, t0 + Duration::from_secs(3));
    assert!(!finished.is_empty());
    assert!(
        session
            .next_feed_wait(t0 + Duration::from_secs(3))
            .is_none()
    );

    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn driver_settings_mask_only_unnegotiated_driver_replies_and_pushes() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let mut gui = Session::default();
    let mut driver = Session::default();
    let fallback = |payload: Vec<u8>| {
        solarxr::decode_driver_settings_responses(&payload).unwrap()[0]
            .1
            .controller_tracking_fallback
    };
    let mut settings = capture_driver_settings(core, true);
    settings.controller_tracking_fallback = true;
    let enable = solarxr::encode_change_driver_settings_request(Some(1), settings);
    assert!(fallback(gui.handle_bundle(&enable, core)));

    peer.handle_incoming(&handshake("SteamVR", DriverExtensions::NONE), core, |_| {
        false
    });
    assert_eq!(peer.driver_name(), Some("SteamVR"));
    driver.set_allow_fallback_settings(peer.exposes_fallback_settings());
    let query = solarxr::encode_driver_settings_request(Some(2));
    assert!(!fallback(
        driver.handle_bundle_with_driver(&query, core, true)
    ));
    assert!(fallback(gui.handle_bundle(&query, core)));

    let change = solarxr::encode_legacy_change_driver_settings_request(
        Some(3),
        true,
        !settings.send_velocity,
    );
    assert!(!fallback(
        driver.handle_bundle_with_driver(&change, core, true)
    ));
    assert!(fallback(gui.poll_due_feeds(core, Instant::now())));
    assert!(fallback(gui.handle_bundle(&enable, core)));
    assert!(!fallback(driver.poll_due_with_driver(
        core,
        true,
        Instant::now()
    )));
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn driver_peer_gates_reduced_arms_by_extension_and_controller_dependency() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let mut settings = capture_driver_settings(core, true);
    settings.controller_tracking_fallback = true;
    let mut frame = FallbackFrameMeta {
        left_reduced: FallbackReducedHandMeta {
            chain_tier: FallbackChainTier::TwoImuArm,
            availability: FallbackHandAvailability::Ready,
            source_epoch: 7,
            has_torso_observation: true,
            ..Default::default()
        },
        fallback_arms: [Some(Default::default()); 2],
        ..Default::default()
    };
    frame.left.availability = FallbackHandAvailability::MissingHandImu;
    let send = |peer: &mut DriverPeer, sequence, frame: &FallbackFrameMeta| {
        let mut outgoing = Vec::new();
        peer.append_skeleton(
            core,
            settings,
            (sequence, PoseTime(MonoTime::ZERO), None),
            BoneMask::all(),
            frame,
            &mut outgoing,
        );
        let messages =
            solarxr::decode_driver_messages(&solarxr::encode_driver_messages(&outgoing)).unwrap();
        let solarxr::DecodedDriverMessage::FallbackEligibilityUpdate(update) = &messages[0].message
        else {
            panic!("expected eligibility change");
        };
        let solarxr::DecodedDriverMessage::SkeletonUpdate {
            fallback_arms,
            fallback_hands,
            sync,
            ..
        } = &messages[1].message
        else {
            panic!("expected matching skeleton");
        };
        assert_eq!(sync.unwrap().fallback_revision, update.revision);
        assert_eq!(
            update.left.availability,
            FallbackAvailability::MissingHandImu
        );
        assert!(update.left.calibration_ticket.is_none());
        assert!(fallback_hands.is_empty());
        (*update, fallback_arms.clone())
    };
    let v1 = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
    peer.handle_incoming(&handshake("SteamVR", v1), core, |_| false);
    let (legacy, arms) = send(&mut peer, 1, &frame);
    assert!(legacy.left_reduced.is_none() && legacy.right_reduced.is_none());
    assert!(arms.is_empty());

    let ext = DriverExtensions::slimevr_rust(
        DRIVER_EXT_FALLBACK_V1 | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION,
    );
    peer.handle_incoming(&handshake("SteamVR", ext), core, |_| false);
    let add = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: Some(1),
        message: DriverRequest::AddTrackerRequest {
            hardware_identifier: "LHR-CTRL-R",
            display_name: None,
            manufacturer: None,
            body_part: 1,
            device_from_hand: None,
        },
    }]);
    peer.handle_incoming(&add, core, |_| false);
    frame.left_reduced.dependency_driver_channels[0] =
        Some(peer.tracker_channel("LHR-CTRL-R").unwrap());
    let (ready, arms) = send(&mut peer, 2, &frame);
    assert_eq!(
        ready.left_reduced,
        Some(solarxr::ReducedHandEligibility {
            chain_tier: FallbackChainTier::TwoImuArm,
            availability: FallbackAvailability::Ready,
            source_epoch: 7,
            has_torso_observation: true,
        })
    );
    assert_eq!(arms.len(), 1);
    assert_eq!(arms[0].side, 0);
    let status = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::FallbackStatusUpdate(solarxr::FallbackStatusUpdateData {
            left: solarxr::HandRuntimeStatus {
                active_mode: solarxr::FallbackActiveMode::TwoImuAnchored,
                ..Default::default()
            },
            right: solarxr::HandRuntimeStatus {
                controller_hardware_id: Some("LHR-CTRL-R"),
                ..Default::default()
            },
            ..Default::default()
        }),
    }]);
    peer.handle_incoming(&status, core, |_| false);
    assert_eq!(
        engine.driver_fallback_status().left.active_mode,
        solarxr::FallbackActiveMode::TwoImuAnchored
    );
    let (blocked, arms) = send(&mut peer, 3, &frame);
    assert!(blocked.revision > ready.revision);
    let reduced = blocked.left_reduced.unwrap();
    assert_eq!(reduced.chain_tier, FallbackChainTier::None);
    assert_eq!(
        reduced.availability,
        FallbackAvailability::DependsOnController
    );
    assert!(arms.is_empty());
    assert_eq!(
        engine.driver_fallback_status().left.reduced_availability,
        FallbackHandAvailability::DependsOnController
    );
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn driver_hand_rotation_preserves_room_pose_and_quest_wrist_targets() {
    use dangofbt_domain::{Point, Rotation, Vector, WorldSpace};

    type Rot = Rotation<WorldSpace, WorldSpace>;
    let device = Rot::from_euler_yxz(0.0, 0.7, -0.3);
    let model = Rot::from_axis_angle(Vector::X, 50.6_f32.to_radians());
    let ext = DriverExtensions::slimevr_rust(solarxr::DRIVER_EXT_HAND_ROTATION_V1);
    for allow in [true, false] {
        let (dir, server) = routing_server();
        let engine = server.handle();
        let core = engine.core();
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(TransportOrigin::Driver),
            Arc::new(DriverRegistry::new()),
            allow,
        );
        peer.handle_incoming(&handshake("SteamVR", ext), core, |_| false);
        assert_eq!(peer.negotiated_extensions().has_hand_rotation_v1(), allow);

        for (side, bone, name, sign) in [
            (0, Bone::LeftHand, "Meta Quest 3 (Left Controller)", -1.0),
            (1, Bone::RightHand, "Meta Quest 3 (Right Controller)", 1.0),
        ] {
            let add = solarxr::encode_driver_requests(&[DriverIncoming {
                tx_id: Some(1),
                message: DriverRequest::AddTrackerRequest {
                    hardware_identifier: name,
                    display_name: Some(name),
                    manufacturer: Some("Oculus"),
                    body_part: bone.solarxr_body_part_id(),
                    device_from_hand: Some(model.xyzw()),
                },
            }]);
            peer.handle_incoming(&add, core, |_| false);
            let tracker_id = peer.tracker_channel(name).unwrap().channel.0;
            let position = Point::new(sign * 0.3, 1.2, -0.4);
            let update = solarxr::encode_driver_requests(&[
                DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::UpdateTrackerStatus {
                        tracker_id,
                        status: 2,
                    },
                },
                DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::UpdateTrackerPosition {
                        tracker_id,
                        rotation: Some(device.xyzw()),
                        position: Some(position.0),
                        linear_velocity: None,
                        linear_acceleration: None,
                        angular_velocity: None,
                        sample: None,
                    },
                },
            ]);
            let deadline = Instant::now() + Duration::from_secs(2);
            let (probe, wrist, hand) = loop {
                peer.handle_incoming(&update, core, |_| false);
                let targets = engine.with_latest_pose_and_fallback(|pair| {
                    let (_, meta) = pair?;
                    Some((meta.room_controllers[side]?, meta.game_wrists[side]?))
                });
                if let Some((probe, wrist)) = targets
                    && let Some(q) = engine
                        .overview_snapshot()
                        .trackers
                        .iter()
                        .find(|row| row.key == wrist.source)
                        .and_then(|row| row.rotation_xyzw)
                {
                    break (probe, wrist, Rot::try_from_xyzw(q).unwrap());
                }
                assert!(Instant::now() < deadline, "missing {bone:?} sample");
                std::thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(probe.position, position);
            assert!(device.angle_between(probe.rotation.into_space()) < 1e-5);
            let legacy =
                Rot::from_euler_yxz(24.5_f32.to_radians(), 0.0, -sign * 16_f32.to_radians());
            let expected = device * if allow { model } else { legacy };
            assert!(
                hand.angle_between(expected) < 1e-5,
                "{bone:?}, allow={allow}"
            );
            let offset = Vector::new(sign * 0.02, 0.07, 0.13);
            let target = position + (device * legacy).rotate_vector(offset);
            assert!(
                wrist.position.distance(target) < 1e-5,
                "{bone:?}, allow={allow}"
            );
        }
        drop(peer);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn rejected_rehandshake_clears_negotiated_driver() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let ext = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
    for (name, status) in [
        (" ", HandshakeStatus::RejectedUnnamed),
        ("SteamVR", HandshakeStatus::RejectedDisabled),
    ] {
        peer.handle_incoming(&handshake("SteamVR", ext), core, |_| false);
        assert!(peer.negotiated_extensions().has_fallback_v1());
        if status == HandshakeStatus::RejectedDisabled {
            let disable = solarxr::encode_legacy_change_driver_settings_request(None, false, false);
            Session::default().handle_bundle(&disable, core);
        }
        let reply = peer.handle_incoming(&handshake(name, ext), core, |_| false);
        assert_eq!(
            solarxr::decode_driver_messages(&reply).unwrap()[0].message,
            solarxr::DecodedDriverMessage::HandshakeResponse {
                status,
                extensions: DriverExtensions::NONE,
            }
        );
        assert!(peer.driver_name().is_none());
        assert!(peer.bone_mask().is_none());
        assert!(!peer.has_session());
        assert_eq!(peer.negotiated_extensions(), DriverExtensions::NONE);
        assert!(engine.driver_fallback_status().peer_id.is_none());
    }
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn native_hands_follow_session_assignments_routes_and_negotiated_peer_lifetime() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let epoch = engine.overview_snapshot().profile_epoch;
    let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
    let route = |bone, enabled| {
        apply(Command::SetBoneRouting {
            bones: Box::new([bone]),
            output: StateRoutingOutput::Driver,
            enabled,
            epoch,
        });
    };
    let set = |key: &str, enabled: bool| {
        apply(Command::SetEngineSetting {
            key: key.into(),
            json: enabled.to_string().into(),
        });
    };
    let registry = Arc::new(DriverRegistry::new());
    let connect = |name, flags| {
        let mut peer = DriverPeer::with_registry_and_extensions(
            server.mint_ingress(TransportOrigin::Driver),
            Arc::clone(&registry),
            true,
        );
        let request = handshake(name, DriverExtensions::dangofbt(flags));
        peer.handle_incoming(&request, core, |_| false);
        peer
    };
    let poll = |peer: &mut DriverPeer| {
        let bytes = peer.poll_outgoing(core);
        if bytes.is_empty() {
            return None;
        }
        solarxr::decode_driver_messages(&bytes)
            .unwrap()
            .into_iter()
            .find_map(|m| match m.message {
                solarxr::DecodedDriverMessage::NativeHandConfig { sides } => Some(sides),
                _ => None,
            })
    };
    let report = |peer: &mut DriverPeer, missing| {
        let payload = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::NativeHandStatus { missing },
        }]);
        peer.handle_incoming(&payload, core, |_| false);
    };
    let flags = solarxr::DRIVER_EXT_SKELETAL_HANDS_V1 | solarxr::DRIVER_EXT_NATIVE_HANDS_V1;
    apply(Command::CreateProfile {
        user: false,
        name: "no-hands".into(),
    });
    route(Bone::RightHand, true);
    let mut peer = connect("SteamVR", flags);
    peer.set_bone_mask(None);
    assert_eq!(poll(&mut peer), Some(0));
    peer.set_bone_mask(Some(BoneMask::all()));
    let initial = peer.poll_outgoing(core);
    assert!(
        !solarxr::decode_bone_routing_responses(&initial)
            .unwrap()
            .is_empty()
    );
    let hid = server.mint_ingress(TransportOrigin::HidV3);
    let session = hid.open_session().unwrap();
    for i in 1..=2 {
        hid.push_lifecycle(IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session,
                channel: ChannelIndex(i),
            },
            identity: TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::SessionOnlyHardware,
                name: format!("sensor-{i}").into(),
            },
            meta: TrackerHardwareMeta::default(),
        })
        .unwrap();
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    let rows = loop {
        let overview = engine.overview_snapshot();
        if overview.trackers.len() == 2 {
            break overview;
        }
        assert!(Instant::now() < deadline, "expected session trackers");
        std::thread::sleep(Duration::from_millis(2));
    };
    let assign = |index: usize, bone| {
        apply(Command::AssignTracker {
            tracker: rows.trackers[index].key,
            epoch,
            bone,
        });
    };
    assign(0, Some(Bone::LeftThumbDistal));
    assert_eq!(poll(&mut peer), None);
    route(Bone::LeftHand, true);
    assert_eq!(poll(&mut peer), Some(1));
    assign(1, Some(Bone::RightIndexIntermediate));
    assert_eq!(poll(&mut peer), Some(3));
    let mut legacy = connect("legacy", solarxr::DRIVER_EXT_SKELETAL_HANDS_V1);
    assert_eq!(poll(&mut legacy), None);
    report(&mut legacy, 3);
    assert_eq!(engine.native_hand_missing(), 0);
    report(&mut peer, 1);
    let mut second = connect("second", flags);
    assert_eq!(poll(&mut second), Some(3));
    report(&mut second, 2);
    assert_eq!(engine.native_hand_missing(), 3);
    drop(second);
    assert_eq!(engine.native_hand_missing(), 1);
    apply(Command::SetPauseTracking(true));
    assert_eq!(poll(&mut peer), None);
    assert_eq!(engine.native_hand_missing(), 1);
    report(&mut peer, 3);
    route(Bone::LeftHand, false);
    assert_eq!(poll(&mut peer), Some(2));
    assert_eq!(engine.native_hand_missing(), 2);
    set("driverTrackerOutput", false);
    assert_eq!(poll(&mut peer), Some(0));
    report(&mut peer, 3);
    assert_eq!(engine.native_hand_missing(), 0);
    set("driverTrackerOutput", true);
    assert_eq!(poll(&mut peer), Some(2));
    assign(1, None);
    assert_eq!(poll(&mut peer), Some(0));
    route(Bone::LeftHand, true);
    assert_eq!(poll(&mut peer), Some(1));
    report(&mut peer, 1);
    apply(Command::SwitchSettingsProfile("no-hands".into()));
    assert_eq!(poll(&mut peer), Some(0));
    assert_eq!(engine.native_hand_missing(), 0);
    apply(Command::SwitchSettingsProfile("default".into()));
    assert_eq!(poll(&mut peer), Some(1));
    report(&mut peer, 1);
    set("driverEnabled", false);
    assert_eq!(poll(&mut peer), None);
    assert_eq!(peer.driver_name(), None);
    assert_eq!(engine.native_hand_missing(), 0);
    let mut cold = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::clone(&registry),
        true,
    );
    assert!(matches!(
        solarxr::decode_driver_messages(&cold.poll_outgoing(core)).unwrap()[0].message,
        solarxr::DecodedDriverMessage::HandshakeResponse {
            status: HandshakeStatus::RejectedDisabled,
            ..
        }
    ));
    assert!(cold.poll_outgoing(core).is_empty());
    set("driverEnabled", true);
    assert!(matches!(
        solarxr::decode_driver_messages(&cold.poll_outgoing(core)).unwrap()[0].message,
        solarxr::DecodedDriverMessage::HandshakeAvailable
    ));
    drop(cold);
    drop(legacy);
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn skeletal_hands_require_negotiation_a_live_finger_and_the_matching_hand_route() {
    use solarxr::DecodedDriverMessage::{SkeletalHands, SkeletonUpdate};

    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let epoch = engine.latest_overview().profile_epoch;
    let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
    let route = |bone, enabled| {
        apply(Command::SetBoneRouting {
            bones: Box::new([bone]),
            output: StateRoutingOutput::Driver,
            enabled,
            epoch,
        });
    };
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let connect = |peer: &mut DriverPeer, extensions| {
        let request = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: None,
            message: DriverRequest::HandshakeRequest {
                driver_name: "SteamVR",
                bone_mask: Some(BoneMask {
                    body_part: true,
                    orientation: true,
                    tail_position: true,
                    ..BoneMask::default()
                }),
                extensions,
            },
        }]);
        peer.handle_incoming(&request, core, |_| false);
    };
    let poll = |peer: &mut DriverPeer| {
        let bytes = peer.poll_outgoing(core);
        if bytes.is_empty() {
            Vec::new()
        } else {
            solarxr::decode_driver_messages(&bytes).unwrap()
        }
    };
    let sides = |messages: &[solarxr::DecodedDriverOutgoing]| {
        messages.iter().find_map(|m| match m.message {
            SkeletalHands { sides, .. } => Some(sides),
            _ => None,
        })
    };
    let ext = DriverExtensions::dangofbt(solarxr::DRIVER_EXT_SKELETAL_HANDS_V1);
    route(Bone::RightHand, true);
    connect(&mut peer, ext);
    assert_eq!(sides(&poll(&mut peer)), Some(0));

    let hid = server.mint_ingress(TransportOrigin::HidV3);
    let channel = LiveChannel {
        session: hid.open_session().unwrap(),
        channel: ChannelIndex(1),
    };
    hid.push_lifecycle(IngressEvent::TrackerRegistered {
        channel,
        identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [7; 8],
        }),
        meta: TrackerHardwareMeta::default(),
    })
    .unwrap();
    let now = hid.now();
    hid.try_push_sample(
        channel,
        RawSample {
            captured_at: now,
            pose_time: PoseTime(now.0),
            rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.1, 0.995])),
            position: None,
            accel_mps2: None,
            mag_ut: None,
        },
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let tracker = loop {
        if let Some(row) = engine.overview_snapshot().trackers.first()
            && row.rotation_xyzw.is_some()
        {
            break row.key;
        }
        assert!(Instant::now() < deadline, "expected a live HID finger");
        std::thread::sleep(Duration::from_millis(2));
    };
    apply(Command::AssignTracker {
        tracker,
        epoch,
        bone: Some(Bone::LeftThumbDistal),
    });
    assert_eq!(sides(&poll(&mut peer)), None);
    route(Bone::LeftHand, true);
    loop {
        let messages = poll(&mut peer);
        if let Some(index) = messages.iter().position(|m| {
            matches!(
                m.message,
                SkeletalHands {
                    sides: 1,
                    coverage: [4, 0]
                }
            )
        }) {
            assert!(messages[index + 1..].iter().any(|m| matches!(&m.message,
                SkeletonUpdate { bones, .. } if bones.iter().any(|b|
                    b.bone == Bone::LeftThumbDistal && b.head.is_some() && b.rotation.is_some()))));
            break;
        }
        assert!(Instant::now() < deadline, "expected left thumb geometry");
        std::thread::sleep(Duration::from_millis(2));
    }
    apply(Command::AssignTracker {
        tracker,
        epoch,
        bone: Some(Bone::LeftIndexProximal),
    });
    loop {
        let messages = poll(&mut peer);
        if let Some(index) = messages.iter().position(|m| {
            matches!(
                m.message,
                SkeletalHands {
                    sides: 1,
                    coverage: [8, 0]
                }
            )
        }) {
            assert!(
                messages[index + 1..]
                    .iter()
                    .any(|m| matches!(m.message, SkeletonUpdate { .. }))
            );
            break;
        }
        assert!(
            Instant::now() < deadline,
            "expected changed coverage on the same side"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    route(Bone::LeftHand, false);
    assert_eq!(sides(&poll(&mut peer)), Some(0));
    route(Bone::LeftHand, true);
    connect(&mut peer, DriverExtensions::NONE);
    assert_eq!(sides(&poll(&mut peer)), None);
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn driver_peer_retracts_virtual_trackers_without_losing_input_or_fallback() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
    let set = |key: &str, value: bool| {
        apply(Command::SetEngineSetting {
            key: key.into(),
            json: value.to_string().into(),
        });
    };
    set("automaticRouting", false);
    apply(Command::SetBoneRouting {
        bones: Box::new([Bone::Hip]),
        output: StateRoutingOutput::Driver,
        enabled: true,
        epoch: engine.latest_overview().profile_epoch,
    });
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let hs = handshake(
        "SteamVR",
        DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1),
    );
    peer.handle_incoming(&hs, core, |_| false);
    let hip_active = |payload: &[u8]| {
        let routing = solarxr::decode_bone_routing_responses(payload).unwrap();
        routing[0]
            .routes
            .iter()
            .any(|(bone, outputs)| *bone == Bone::Hip && outputs.contains(&RoutingOutput::Driver))
    };
    assert!(hip_active(&peer.poll_outgoing(core)));
    set("driverTrackerOutput", false);
    let withdrawal = peer.poll_outgoing(core);
    let routing = solarxr::decode_bone_routing_responses(&withdrawal).unwrap();
    assert_eq!(routing[0].routes.len(), BONE_COUNT);
    assert!(
        routing[0]
            .routes
            .iter()
            .all(|(_, outputs)| !outputs.contains(&RoutingOutput::Driver))
    );
    assert!(
        routing[0]
            .output_states
            .contains(&(RoutingOutput::Driver, RoutingOutputState::Inactive))
    );
    assert!(
        routing[0]
            .output_states
            .contains(&(RoutingOutput::VrcOsc, RoutingOutputState::Inactive))
    );
    assert_eq!(peer.driver_name(), Some("SteamVR"));
    let add = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: Some(1),
        message: DriverRequest::AddTrackerRequest {
            hardware_identifier: "LHR-HMD",
            display_name: Some("HMD"),
            manufacturer: None,
            body_part: 1,
            device_from_hand: None,
        },
    }]);
    let reply = peer.handle_incoming(&add, core, |_| false);
    assert!(matches!(
        solarxr::decode_driver_messages(&reply).unwrap()[0].message,
        solarxr::DecodedDriverMessage::AddTrackerResponse {
            status: AddTrackerStatus::Created,
            ..
        }
    ));
    set("driverControllerTrackingFallback", true);
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let bytes = peer.poll_outgoing(core);
        if !bytes.is_empty()
            && solarxr::decode_driver_messages(&bytes)
                .unwrap()
                .iter()
                .any(|m| {
                    matches!(
                        &m.message,
                        solarxr::DecodedDriverMessage::SkeletonUpdate {
                            bones,
                            sync: Some(_),
                            ..
                        } if bones.is_empty()
                    )
                })
        {
            break;
        }
        assert!(Instant::now() < deadline, "expected fallback-only skeleton");
        std::thread::sleep(Duration::from_millis(2));
    }
    set("driverTrackerOutput", true);
    assert!(hip_active(&peer.poll_outgoing(core)));
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn driver_routing_defers_a_new_physical_hip_until_resume() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let apply = |command| engine.submit(command).unwrap().wait_blocking().unwrap();
    let mut peer = DriverPeer::with_registry_and_extensions(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::new(DriverRegistry::new()),
        true,
    );
    let request = handshake("SteamVR", DriverExtensions::NONE);
    peer.handle_incoming(&request, core, |_| false);
    apply(Command::SetPauseTracking(true));
    let hid = server.mint_ingress(TransportOrigin::HidV3);
    hid.push_lifecycle(IngressEvent::TrackerRegistered {
        channel: LiveChannel {
            session: hid.open_session().unwrap(),
            channel: ChannelIndex(1),
        },
        identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [1; 8],
        }),
        meta: TrackerHardwareMeta::default(),
    })
    .unwrap();
    let wait_until = |ready: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !ready() {
            assert!(Instant::now() < deadline, "routing snapshot did not update");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    wait_until(&|| !engine.overview_snapshot().trackers.is_empty());
    let overview = engine.overview_snapshot();
    apply(Command::AssignTracker {
        tracker: overview.trackers[0].key,
        epoch: overview.profile_epoch,
        bone: Some(Bone::Hip),
    });
    wait_until(&|| engine.calibration_status().tracked_physical_bones != 0);
    let hip_active = |peer: &mut DriverPeer| {
        let bytes = peer.poll_outgoing(core);
        let routing = solarxr::decode_bone_routing_responses(&bytes).unwrap();
        routing[0]
            .routes
            .iter()
            .any(|(bone, outputs)| *bone == Bone::Hip && outputs.contains(&RoutingOutput::Driver))
    };
    assert!(!hip_active(&mut peer));
    apply(Command::SetPauseTracking(false));
    wait_until(&|| engine.calibration_status().routing_bones != 0);
    assert!(hip_active(&mut peer));
    drop(peer);
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn routing_query_includes_empty_rows_and_broadcasts_live_changes() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut session = Session::default();

    let req = solarxr::encode_bone_routing_request(Some(42));
    let resp = session.handle_bundle_with_driver(&req, core, false);
    let decoded = solarxr::decode_bone_routing_responses(&resp).unwrap();
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].routes.len(), BONE_COUNT);
    assert!(decoded[0].routes.iter().all(|(_, outs)| outs.is_empty()));
    assert!(session.has_routing_subscription());

    assert!(
        session
            .poll_due_with_driver(core, false, Instant::now())
            .is_empty()
    );

    let bcast = session.poll_due_with_driver(core, true, Instant::now());
    let decoded_bcast = solarxr::decode_bone_routing_responses(&bcast).unwrap();
    assert_eq!(decoded_bcast.len(), 1);
    assert!(
        decoded_bcast[0]
            .output_states
            .contains(&(RoutingOutput::Driver, RoutingOutputState::Active))
    );

    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rewrite_tracker_update_persists_and_feeds_the_same_assignment() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let hid = server.mint_ingress(TransportOrigin::HidV3);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [7; 8],
    };
    hid.push_lifecycle(IngressEvent::TrackerRegistered {
        channel: LiveChannel {
            session: hid.open_session().unwrap(),
            channel: ChannelIndex(1),
        },
        identity: TrackerIdentity::Persistent(id.clone()),
        meta: TrackerHardwareMeta::default(),
    })
    .unwrap();
    let wait_until = |ready: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !ready() {
            assert!(Instant::now() < deadline, "tracker update timed out");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    wait_until(&|| !engine.overview_snapshot().trackers.is_empty());
    let tracker_id = engine.overview_snapshot().trackers[0].key.slot as u16;
    let mut session = Session::default();
    let rotation = [0.0, 1.0, 0.0, 0.0];
    let offset = [0.1, 0.0, -0.2];
    for (version, mounting, force, expected) in [
        (WireVersion::Rewrite, Some(rotation), true, true),
        (WireVersion::Legacy, None, false, true),
        (WireVersion::Rewrite, None, false, false),
        (WireVersion::Rewrite, None, true, true),
    ] {
        let name = if version == WireVersion::Legacy {
            "Legacy"
        } else {
            "Hip"
        };
        session.dispatch_requests(
            Requests {
                version: Some(version),
                rpc: vec![solarxr::RpcRequest {
                    tx_id: None,
                    message: Request::AssignTracker {
                        tracker_id,
                        body_part: match version {
                            WireVersion::Rewrite => Bone::Hip.solarxr_body_part_id(),
                            WireVersion::Legacy => 5,
                        },
                        mounting,
                        force_manual_mounting: force,
                        name: Some(name),
                        bone_offset: mounting.map(|_| offset),
                    },
                }],
                ..Requests::default()
            },
            core,
            version,
            false,
            Instant::now(),
        );
        wait_until(&|| {
            engine
                .persistent_snapshot()
                .devices()
                .tracker(&id)
                .is_some_and(|c| {
                    c.custom_name.as_deref() == Some(name) && c.mounting_fixed == expected
                })
                && engine.overview_snapshot().trackers[0].mounting_fixed == expected
        });
        let bytes = encode_feed_update(
            WireVersion::Rewrite,
            &[],
            &[(0, DataFeedConfig::full(20))],
            core,
        );
        let response = solarxr::decode_responses(&bytes, WireVersion::Rewrite).unwrap();
        let tracker = &response.feeds[0].trackers[0];
        assert_eq!(tracker.assigned_bone, Some(Bone::Hip));
        assert_eq!(tracker.custom_name.as_deref(), Some(name));
        assert_eq!(tracker.force_manual_mounting, expected);
        assert_eq!(tracker.mounting_orientation, Some(rotation));
        assert_eq!(tracker.mounting_reset_orientation, Some(rotation));
        assert_eq!(tracker.bone_offset, Some(offset));
    }
    server.shutdown().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn driver_peer_disconnect_keeps_hmd_row_and_caches_battery_until_reconnect() {
    let dir = std::env::temp_dir().join(format!(
        "dangofbt_drv_peer_test_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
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
    let core = engine.core();
    let registry = Arc::new(DriverRegistry::new());
    let mut peer = DriverPeer::with_registry(
        server.mint_ingress(TransportOrigin::Driver),
        Arc::clone(&registry),
    );

    let hs = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::HandshakeRequest {
            driver_name: "SteamVR",
            bone_mask: None,
            extensions: DriverExtensions::NONE,
        },
    }]);
    let _ = peer.handle_incoming(&hs, core, |_| false);

    let add = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: Some(0),
        message: DriverRequest::AddTrackerRequest {
            hardware_identifier: "LHR-HMD-TEST",
            display_name: Some("Test HMD"),
            manufacturer: Some("Valve"),
            body_part: 1, // HEAD
            device_from_hand: None,
        },
    }]);
    let _ = peer.handle_incoming(&add, core, |_| false);

    let online_pose = solarxr::encode_driver_requests(&[
        DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerStatus {
                tracker_id: 1,
                status: 2, // OK
            },
        },
        DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerPosition {
                tracker_id: 1,
                rotation: Some([0.0, 0.0, 0.0, 1.0]),
                position: Some([0.0, 1.7, 0.0]),
                linear_velocity: None,
                linear_acceleration: None,
                angular_velocity: None,
                sample: None,
            },
        },
    ]);
    let _ = peer.handle_incoming(&online_pose, core, |_| false);
    let accel_only = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::UpdateTrackerPosition {
            tracker_id: 1,
            rotation: None,
            position: None,
            linear_velocity: None,
            linear_acceleration: Some([0.5, -1.0, 2.0]),
            angular_velocity: None,
            sample: None,
        },
    }]);
    let _ = peer.handle_incoming(&accel_only, core, |_| false);

    let mut registered_head = false;
    for _ in 0..50 {
        let ov = engine.overview_snapshot();
        if ov.trackers.iter().any(|t| {
            t.assigned_bone == Some(Bone::Head)
                && t.accel_mps2 == Some([0.5, -1.0, 2.0])
                && t.status
                    == dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::Ok)
        }) {
            registered_head = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(registered_head);

    let offline_then_batt = solarxr::encode_driver_requests(&[
        DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerStatus {
                tracker_id: 1,
                status: 1, // DISCONNECTED
            },
        },
        DriverIncoming {
            tx_id: None,
            message: DriverRequest::UpdateTrackerBattery {
                tracker_id: 1,
                battery_level: 42,
                charging: false,
            },
        },
    ]);
    let _ = peer.handle_incoming(&offline_then_batt, core, |_| false);

    let motion_only = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::UpdateTrackerPosition {
            tracker_id: 1,
            rotation: None,
            position: None,
            linear_velocity: Some([0.1, 0.0, 0.0]),
            linear_acceleration: Some([1.0, 2.0, 3.0]),
            angular_velocity: None,
            sample: None,
        },
    }]);
    let _ = peer.handle_incoming(&motion_only, core, |_| false);

    let mut stayed_disconnected = false;
    for _ in 0..50 {
        let ov = engine.overview_snapshot();
        if let Some(row) = ov.trackers.first()
            && row.status == dangofbt_domain::TrackerStatus::Disconnected
            && row.assigned_bone == Some(Bone::Head)
        {
            assert!(
                row.battery_pct.is_none(),
                "offline battery must be cached until HMD comes back online"
            );
            stayed_disconnected = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(stayed_disconnected);

    let reconnect = solarxr::encode_driver_requests(&[DriverIncoming {
        tx_id: None,
        message: DriverRequest::UpdateTrackerStatus {
            tracker_id: 1,
            status: 2,
        },
    }]);
    let _ = peer.handle_incoming(&reconnect, core, |_| false);

    let mut restored_with_batt = false;
    for _ in 0..50 {
        let ov = engine.overview_snapshot();
        if let Some(row) = ov.trackers.first()
            && row.status
                == dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::Ok)
            && row.assigned_bone == Some(Bone::Head)
            && row.battery_pct.is_some_and(|b| (b - 0.42).abs() < 1e-3)
        {
            restored_with_batt = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(restored_with_batt);

    drop(peer);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn autobone_rpc_session_handles_record_cancel_and_unsupported_save() {
    let (dir, server) = routing_server();
    let engine = server.handle();
    let core = engine.core();
    let mut session = Session::default();

    let save_req = solarxr::encode_autobone_process_request(Some(1), AutoBoneProcessType::Save);
    let save_reply = session.handle_bundle(&save_req, core);
    let save_decoded = solarxr::decode_autobone_responses(&save_reply).unwrap();
    assert_eq!(
        save_decoded,
        vec![(
            Some(1),
            solarxr::DecodedAutoBoneResponse::ProcessStatus {
                process_type: AutoBoneProcessType::Save,
                current: u32::MAX,
                total: u32::MAX,
                completed: true,
                success: false,
                eta: -1.0,
            }
        )]
    );

    let rec_req = solarxr::encode_autobone_process_request(Some(2), AutoBoneProcessType::Record);
    let rec_reply = session.handle_bundle(&rec_req, core);
    let rec_decoded = solarxr::decode_autobone_responses(&rec_reply).unwrap();
    assert_eq!(rec_decoded.len(), 1);
    assert_eq!(rec_decoded[0].0, Some(2));
    assert!(matches!(
        rec_decoded[0].1,
        solarxr::DecodedAutoBoneResponse::ProcessStatus {
            process_type: AutoBoneProcessType::Record,
            completed: false,
            success: true,
            ..
        }
    ));

    let cancel_req = solarxr::encode_autobone_cancel_recording_request(Some(3));
    let cancel_reply = session.handle_bundle(&cancel_req, core);
    let cancel_decoded = solarxr::decode_autobone_responses(&cancel_reply).unwrap();
    assert_eq!(
        cancel_decoded,
        vec![(
            Some(3),
            solarxr::DecodedAutoBoneResponse::ProcessStatus {
                process_type: AutoBoneProcessType::Record,
                current: u32::MAX,
                total: u32::MAX,
                completed: true,
                success: false,
                eta: -1.0,
            }
        )]
    );
    assert!(session.next_feed_wait(Instant::now()).is_none());

    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(all(feature = "transport-hid-forward", feature = "device-mgmt"))]
#[test]
fn hid_forwarding_manages_and_logs_a_remote_receiver_without_local_usb() {
    use std::io;
    use std::net::{Ipv4Addr, UdpSocket};
    use std::thread;

    use dangofbt_protocol::hid_cmd::{
        HidCmdStatus, HidCommand, OP_NOP, ReceiverTarget, TrackerCommand,
    };
    use dangofbt_protocol::hid_ota::{OtaCommand, OtaTarget};
    use dangofbt_transport_slimenrf::{
        HidDeviceTransport, HidLogDirection, HidLogQuery, HidRouting,
    };

    const SERIAL: &str = "quic-receiver";
    const WAIT: Duration = Duration::from_secs(5);

    #[derive(Default)]
    struct Receiver {
        basic_sent: bool,
        reply: Option<[u8; 16]>,
        received: u8,
    }

    impl HidDeviceTransport for Receiver {
        fn serial_number(&self) -> Option<&str> {
            Some(SERIAL)
        }

        fn usb_ids(&self) -> Option<(u16, u16)> {
            Some((0x1209, 0x7690))
        }

        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            if !self.basic_sent {
                self.basic_sent = true;
                buf[..17].copy_from_slice(&[0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 2]);
                return Ok(17);
            }
            if let Some(reply) = self.reply.take() {
                buf[..16].copy_from_slice(&reply);
                return Ok(16);
            }
            thread::sleep(timeout);
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            assert_eq!(buf.len(), 64);
            let mut reply = [0; 16];
            match buf {
                [254, seq, OP_NOP, ..] | [254, seq, 2, 0, 3, ..] => {
                    reply[..3].copy_from_slice(&[251, *seq, buf[2]]);
                    self.reply = Some(reply);
                }
                [0xf3, 0xff, 0, seq, data @ ..] => {
                    assert_eq!(*seq, self.received);
                    assert_eq!(data, &[42; 60]);
                    self.received += 1;
                    if self.received == 8 {
                        reply[..5].copy_from_slice(&[0xf4, 3, 2, 0, self.received]);
                        self.reply = Some(reply);
                    }
                }
                _ => {}
            }
            Ok(buf.len())
        }
    }

    let (host_dir, server) = routing_server();
    let (relay_dir, relay_server) = routing_server();
    let handle = server.handle();
    let host = handle.hid_forwarding();
    let relay = relay_server.handle().hid_forwarding();
    let port = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    host.host(port, "Host").unwrap();
    let deadline = Instant::now() + WAIT;
    while !host.status().listening {
        assert!(Instant::now() < deadline, "{:?}", host.status());
        thread::sleep(Duration::from_millis(5));
    }
    let _ = handle.hid_log_bus().query(HidLogQuery::default());
    let uri = host.new_pairing_uri(Ipv4Addr::LOCALHOST.into()).unwrap();
    relay.connect("", Some(&uri), "Relay").unwrap();
    let usb = thread::spawn(move || {
        let deadline = Instant::now() + WAIT * 2;
        relay.forward(&mut Receiver::default(), &mut || {
            !relay.forwarding() || Instant::now() >= deadline
        })
    });

    let routes = handle.hid_control_routes();
    let deadline = Instant::now() + WAIT;
    loop {
        let route = routes.snapshot(SERIAL);
        if let Some(route) = &route
            && route.binary_cmd_supported == Some(true)
        {
            assert!(route.remote_forwarded);
            break;
        }
        assert!(Instant::now() < deadline, "{route:?}, {:?}", host.status());
        thread::sleep(Duration::from_millis(5));
    }
    let inventory = handle.device_management().inspect_all();
    let receiver = inventory
        .receivers
        .iter()
        .find(|r| &*r.serial == SERIAL)
        .unwrap();
    assert!(receiver.capabilities.channels.remote_forwarded);
    assert_eq!(
        receiver.capabilities.family,
        crate::ProtocolFamily::SlimeNrfCustom
    );

    let command = HidCommand::Tracker {
        target: ReceiverTarget::single(3).unwrap(),
        command: TrackerCommand::CalibrateZro,
    };
    let ack = routes.send_command(SERIAL, command, WAIT).unwrap().terminal;
    assert_eq!(ack.status, HidCmdStatus::Ok);
    let reports = handle.hid_log_bus().query(HidLogQuery {
        receiver_serial: Some(SERIAL),
        ..Default::default()
    });
    assert!(reports.iter().any(|r| {
        r.direction == HidLogDirection::Out && matches!(&*r.bytes, [0, 254, _, OP_NOP, ..])
    }));
    assert!(reports.iter().any(|r| {
        r.direction == HidLogDirection::In && r.bytes.starts_with(&[251, ack.seq, 2, 0])
    }));

    let ota = routes.acquire_ota_lease(SERIAL).unwrap();
    let writes = [0, 1, 2, 3, 4, 5, 6, 7].map(|seq| {
        let data = OtaCommand::Data {
            seq,
            payload: &[42; 60],
        };
        ota.write_ota_command(OtaTarget::AllTrackers, data).unwrap()
    });
    for write in writes {
        assert_eq!(write.recv_timeout(WAIT).unwrap().unwrap(), 64);
    }
    assert_eq!(
        &ota.recv_ota_packet(WAIT).unwrap()[..5],
        &[0xf4, 3, 2, 0, 8]
    );
    drop(ota);

    relay_server.handle().hid_forwarding().disable().unwrap();
    usb.join().unwrap().unwrap();
    relay_server.shutdown().unwrap();
    server.shutdown().unwrap();
    assert!(routes.snapshot(SERIAL).is_none());
    let _ = std::fs::remove_dir_all(relay_dir);
    let _ = std::fs::remove_dir_all(host_dir);
}

#[cfg(feature = "bridge-solarxr-ipc")]
mod desktop_ipc_tests {
    use std::collections::VecDeque;
    use std::io::{self, Read, Write};
    use std::sync::Arc;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use dangofbt_bridge_solarxr::ipc::{
        DesktopIpcClient, ExchangeAction, PollInterest, WRITE_FAILED_DRAIN_TIMEOUT,
    };
    use dangofbt_bridge_solarxr::{DriverPeer, DriverRegistry};
    use dangofbt_domain::TransportOrigin;
    use dangofbt_host_core::HostOptions;
    use dangofbt_protocol::ipc;
    use dangofbt_protocol::solarxr::{
        self, BoneMask, DriverExtensions, DriverIncoming, DriverRequest, ResetType,
    };
    use dangofbt_state::ResetFeedbackKind;

    use super::super::RunningServer;

    struct ScriptedStream {
        reads: VecDeque<io::Result<Vec<u8>>>,
        writes: VecDeque<io::Result<usize>>,
        written_bytes: Vec<u8>,
    }

    impl Read for ScriptedStream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            match self.reads.pop_front() {
                Some(Ok(chunk)) => {
                    let len = chunk.len().min(buf.len());
                    buf[..len].copy_from_slice(&chunk[..len]);
                    if len < chunk.len() {
                        self.reads.push_front(Ok(chunk[len..].to_vec()));
                    }
                    Ok(len)
                }
                Some(Err(err)) => Err(err),
                None => Ok(0),
            }
        }
    }

    impl Write for ScriptedStream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            match self.writes.pop_front() {
                Some(Ok(count)) => {
                    let count = count.min(buf.len());
                    self.written_bytes.extend_from_slice(&buf[..count]);
                    Ok(count)
                }
                Some(Err(err)) => Err(err),
                None => {
                    self.written_bytes.extend_from_slice(buf);
                    Ok(buf.len())
                }
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn test_server(tag: &str) -> (std::path::PathBuf, RunningServer) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_ipc_unit_{tag}_{}_{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let options = HostOptions {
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
        };
        let server = RunningServer::start(options).unwrap();
        (dir, server)
    }

    #[test]
    fn driver_push_follows_a_partial_reply_on_the_same_writable_turn() {
        let (dir, server) = test_server("partial_reply");
        let engine = server.handle();
        let core = engine.core();
        let hs = solarxr::encode_driver_requests(&[DriverIncoming {
            tx_id: Some(7),
            message: DriverRequest::HandshakeRequest {
                driver_name: "SteamVR",
                bone_mask: Some(BoneMask::all()),
                extensions: DriverExtensions::NONE,
            },
        }]);
        let mut request = Vec::new();
        ipc::encode(&hs, &mut request).unwrap();
        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([
                    Ok(request),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                ]),
                writes: VecDeque::from([Ok(2)]),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        let mut scratch = [0; 8192];
        client.exchange(&mut scratch, core, &[], client.poll_interest());
        let pending = client.pending_output();
        assert!(pending > 0);
        client.exchange(&mut scratch, core, &[], PollInterest::default());
        assert_eq!(client.pending_output(), pending);
        assert!(!client.is_read_eof());

        let writable = PollInterest {
            read: false,
            write: true,
        };
        client.exchange(&mut scratch, core, &[], writable);
        let (reply, rest) = ipc::split(&client.stream().written_bytes).unwrap().unwrap();
        assert!(matches!(
            solarxr::decode_driver_messages(reply).unwrap()[0].message,
            solarxr::DecodedDriverMessage::HandshakeResponse {
                status: solarxr::HandshakeStatus::Accepted,
                ..
            }
        ));
        let (push, _) = ipc::split(rest).unwrap().unwrap();
        assert_eq!(
            solarxr::decode_bone_routing_responses(push).unwrap().len(),
            1
        );
        drop(client);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn write_failure_keeps_draining_pending_incoming_reset_until_eof() {
        let (dir, server) = test_server("drain_after_epipe");
        let engine = server.handle();
        let core = engine.core();
        let before = engine.latest_overview().last_reset.map_or(0, |r| r.seq);

        let mut reset_frame = Vec::new();
        ipc::encode(
            &solarxr::encode_reset_request(Some(1), ResetType::Full, &[], None),
            &mut reset_frame,
        )
        .unwrap();

        let mut driver = DriverPeer::with_registry(
            server.mint_ingress(TransportOrigin::Driver),
            Arc::new(DriverRegistry::default()),
        );
        let mut initial_output = Vec::new();
        ipc::encode(&driver.sync_enabled(true), &mut initial_output).unwrap();
        assert!(!initial_output.is_empty());

        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Ok(reset_frame),
                    Ok(Vec::new()),
                ]),
                writes: VecDeque::from([Err(io::Error::from(io::ErrorKind::BrokenPipe))]),
                written_bytes: Vec::new(),
            },
            driver,
        );
        client.set_output(initial_output);
        let mut scratch = [0u8; 8192];

        assert_eq!(
            client.exchange(&mut scratch, core, &[], client.poll_interest()),
            ExchangeAction::Keep
        );
        assert!(client.has_write_failed());
        assert_eq!(client.pending_output(), 0);
        assert!(client.poll_interest().read);
        assert!(!client.poll_interest().write);

        assert_eq!(
            client.exchange(&mut scratch, core, &[], client.poll_interest()),
            ExchangeAction::CloseGraceful
        );
        let after = engine.latest_overview().last_reset.expect("reset executed");
        assert!(after.seq > before);
        assert_eq!(after.kind, ResetFeedbackKind::Full);

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn half_close_flushes_reply_before_closing_and_half_open_write_failure_expires() {
        let (dir, server) = test_server("half_close");
        let engine = server.handle();
        let core = engine.core();

        let mut req_frame = Vec::new();
        ipc::encode(
            &solarxr::encode_bone_routing_request(Some(7)),
            &mut req_frame,
        )
        .unwrap();
        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([Ok(req_frame), Ok(Vec::new())]),
                writes: VecDeque::from([Err(io::Error::from(io::ErrorKind::WouldBlock))]),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        let mut scratch = [0u8; 8192];

        assert_eq!(
            client.exchange(&mut scratch, core, &[], client.poll_interest()),
            ExchangeAction::Keep
        );
        assert!(client.is_read_eof());
        assert!(!client.poll_interest().read);
        assert!(client.poll_interest().write);

        assert_eq!(
            client.exchange(&mut scratch, core, &[], client.poll_interest()),
            ExchangeAction::CloseGraceful
        );
        assert!(
            !client.stream().written_bytes.is_empty(),
            "half-closed client must receive its reply before disconnect"
        );

        let mut zombie = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([Err(io::Error::from(io::ErrorKind::WouldBlock))]),
                writes: VecDeque::new(),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        zombie.set_write_failed_at(Some(Instant::now() - WRITE_FAILED_DRAIN_TIMEOUT));
        assert_eq!(
            zombie.exchange(&mut scratch, core, &[], zombie.poll_interest()),
            ExchangeAction::CloseGraceful
        );

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "transport-slimenrf-legacy")]
    #[test]
    fn hid_forwarding_shares_the_desktop_ipc_stream() {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
        use std::time::Duration;

        use dangofbt_protocol::hid::HID_REPORT_SIZE;
        use dangofbt_protocol::ipc_hid::{self, code, op, status};
        use dangofbt_transport_slimenrf::{HidDeviceTransport, HidReceiverLoop};

        const SERIAL: &str = "ipc-receiver";
        // A legacy v2 motion packet (type 7) the decoder accepts.
        const MOTION: [u8; 16] = [
            7, 4, 1, 1, 0x23, 0, 3, 0x0c, 0xe0, 0x80, 0, 0x80, 0xff, 0x40, 0, 0x32,
        ];

        struct Scripted {
            stop: Arc<AtomicBool>,
            ticks: Arc<AtomicU64>,
            emitted: Arc<AtomicU64>,
            reads: Arc<AtomicUsize>,
            writes: Arc<Mutex<Vec<Vec<u8>>>>,
        }

        impl HidDeviceTransport for Scripted {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                buf.fill(0);
                match self.reads.fetch_add(1, Ordering::SeqCst) {
                    0 => {
                        // A Basic 205 declaring protocol 2 confirms Legacy v2 immediately.
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 2,
                        ]);
                        Ok(17)
                    }
                    _ => loop {
                        let target = self.ticks.load(Ordering::SeqCst);
                        let emitted = self.emitted.load(Ordering::SeqCst);
                        if emitted < target {
                            self.emitted.store(emitted + 1, Ordering::SeqCst);
                            buf[..16].copy_from_slice(&MOTION);
                            return Ok(16);
                        }
                        if self.stop.load(Ordering::SeqCst) {
                            return Ok(0);
                        }
                        std::thread::sleep(Duration::from_millis(1));
                    },
                }
            }

            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.writes.lock().unwrap().push(buf.to_vec());
                Ok(buf.len())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some(SERIAL)
            }
        }

        fn hid_frames(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
            let mut frames = Vec::new();
            let mut rest = bytes;
            while let Some((payload, tail)) = ipc::split(rest).unwrap() {
                if ipc_hid::is_frame(payload) {
                    frames.push((
                        payload[ipc_hid::MAGIC.len()],
                        payload[ipc_hid::MAGIC.len() + 1..].to_vec(),
                    ));
                }
                rest = tail;
            }
            frames
        }

        fn hid_frame(op: u8, body: &[u8]) -> Vec<u8> {
            let mut payload = ipc_hid::MAGIC.to_vec();
            payload.push(op);
            payload.extend_from_slice(body);
            let mut frame = Vec::new();
            ipc::encode(&payload, &mut frame).unwrap();
            frame
        }

        let (dir, server) = test_server("hid_forwarding");
        let engine = server.handle();
        let core = engine.core();
        let runtime = HidReceiverLoop::new(&server);
        let stop = Arc::new(AtomicBool::new(false));
        let ticks = Arc::new(AtomicU64::new(0));
        let emitted = Arc::new(AtomicU64::new(0));
        let reads = Arc::new(AtomicUsize::new(0));
        let writes = Arc::new(Mutex::new(Vec::new()));
        let device = Scripted {
            stop: Arc::clone(&stop),
            ticks: Arc::clone(&ticks),
            emitted: Arc::clone(&emitted),
            reads: Arc::clone(&reads),
            writes: Arc::clone(&writes),
        };
        let worker_stop = Arc::clone(&stop);
        let worker = std::thread::spawn(move || {
            runtime
                .run(device, || worker_stop.load(Ordering::SeqCst))
                .unwrap()
        });

        // Wait for the receiver to settle on legacy v2 and register its tap.
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let listed = server.hid_tap().devices();
            if listed.len() == 1
                && listed[0].serial.as_ref() == SERIAL
                && listed[0].dongle.as_deref() == Some(SERIAL)
                && listed[0].protocol == 2
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "receiver never registered its tap"
            );
            std::thread::sleep(Duration::from_millis(5));
        }

        let subscribe = |tag: u32| {
            let mut body = tag.to_le_bytes().to_vec();
            body.push(SERIAL.len() as u8);
            body.extend_from_slice(SERIAL.as_bytes());
            // Every legacy v2 motion report whose first byte is 7.
            body.extend_from_slice(&[1, 0, 255, 7]);
            body
        };
        let mut send = 9u32.to_le_bytes().to_vec();
        send.push(SERIAL.len() as u8);
        send.extend_from_slice(SERIAL.as_bytes());
        send.extend_from_slice(&[0xf0, 0x42]);

        let mut first = Vec::new();
        for frame in [
            hid_frame(op::LIST, &[]),
            hid_frame(op::SUBSCRIBE, &subscribe(7)),
            hid_frame(op::SUBSCRIBE, &subscribe(8)),
            hid_frame(0x7f, &[]),
            hid_frame(op::SEND, &send),
        ] {
            first.extend(frame);
        }
        let mut second = hid_frame(op::UNSUBSCRIBE, &2u32.to_le_bytes());
        second.extend(hid_frame(op::UNSUBSCRIBE, &9u32.to_le_bytes()));

        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: {
                    let mut reads = VecDeque::from([
                        Ok(first),
                        Err(io::Error::from(io::ErrorKind::WouldBlock)),
                        Err(io::Error::from(io::ErrorKind::WouldBlock)),
                        Ok(second),
                    ]);
                    for _ in 0..1000 {
                        reads.push_back(Err(io::Error::from(io::ErrorKind::WouldBlock)));
                    }
                    reads
                },
                writes: VecDeque::new(),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        let mut scratch = [0; 8192];
        let mut delivered = 0usize;
        let mut exchange = |client: &mut DesktopIpcClient<ScriptedStream>| {
            let action = client.exchange(&mut scratch, core, &[], client.poll_interest());
            let frames = hid_frames(&client.stream().written_bytes[delivered..]);
            delivered = client.stream().written_bytes.len();
            (action, frames)
        };

        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert_eq!(frames.len(), 4, "a list, two subscribes and one refusal");
        assert_eq!(frames[0].0, op::DEVICES);
        let mut devices = vec![1, SERIAL.len() as u8];
        devices.extend_from_slice(SERIAL.as_bytes());
        // A legacy receiver's dongle ID is its USB serial number.
        devices.push(SERIAL.len() as u8);
        devices.extend_from_slice(SERIAL.as_bytes());
        devices.extend_from_slice(&[0x09, 0x12, 0x90, 0x76, 2]);
        assert_eq!(frames[0].1, devices);
        assert_eq!(frames[1], (op::SUBSCRIBED, vec![7, 0, 0, 0, 1, 0, 0, 0]));
        assert_eq!(frames[2], (op::SUBSCRIBED, vec![8, 0, 0, 0, 2, 0, 0, 0]));
        assert_eq!(
            frames[3],
            (op::REJECTED, vec![0, 0, 0, 0, 0x7f, code::MALFORMED])
        );
        assert!(
            !writes
                .lock()
                .unwrap()
                .iter()
                .any(|w| w.as_slice() == [0xf0, 0x42]),
            "only the receiver thread writes it, once it next reads"
        );

        // The receiver thread consumes the queued output report and emits one motion report.
        ticks.fetch_add(1, Ordering::SeqCst);
        let mut collected: Vec<(u8, Vec<u8>)> = Vec::new();
        let mut reports = vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 16];
        reports.extend_from_slice(&MOTION);
        let deadline = Instant::now() + Duration::from_secs(10);
        let complete = |collected: &[(u8, Vec<u8>)]| {
            collected.iter().any(|(op, body)| {
                *op == op::SENT && body.as_slice() == [9, 0, 0, 0, status::WRITTEN, 2, 0, 0, 0]
            }) && collected
                .iter()
                .any(|(op, body)| *op == op::REPORTS && *body == reports)
                && collected
                    .iter()
                    .any(|(op, body)| *op == op::UNSUBSCRIBED && *body == vec![2, 0, 0, 0])
                && collected.iter().any(|(op, body)| {
                    *op == op::REJECTED
                        && *body == vec![0, 0, 0, 0, op::UNSUBSCRIBE, code::UNKNOWN_SUBSCRIPTION]
                })
        };
        while !complete(&collected) {
            assert!(
                Instant::now() < deadline,
                "missing expected HID forwarding frames: {collected:?}"
            );
            let (action, mut frames) = exchange(&mut client);
            assert_eq!(action, ExchangeAction::Keep);
            collected.append(&mut frames);
            if !complete(&collected) {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        assert!(
            writes
                .lock()
                .unwrap()
                .iter()
                .any(|w| w.as_slice() == [0xf0, 0x42]),
            "the queued report was written by the receiver thread"
        );

        stop.store(true, Ordering::SeqCst);
        worker.join().unwrap();
        let closed_reports = vec![1, 0, 0, 0, ipc_hid::REPORTS_CLOSED, 0, 0, 0, 0, 0];
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let (action, frames) = exchange(&mut client);
            assert_eq!(action, ExchangeAction::Keep);
            if frames
                .iter()
                .any(|(op, body)| *op == op::REPORTS && *body == closed_reports)
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the end of the receiver never ended its subscriptions: {frames:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "transport-slimenrf-legacy")]
    #[test]
    fn hid_same_tick_request_flushes_reports_and_drop_cancels_queued_send() {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
        use std::time::Duration;

        use dangofbt_protocol::hid::HID_REPORT_SIZE;
        use dangofbt_protocol::ipc_hid::{self, op};
        use dangofbt_transport_slimenrf::{HidDeviceTransport, HidReceiverLoop};

        const SERIAL: &str = "ipc-same-tick";
        const MOTION: [u8; 16] = [
            7, 4, 1, 1, 0x23, 0, 3, 0x0c, 0xe0, 0x80, 0, 0x80, 0xff, 0x40, 0, 0x32,
        ];

        struct Gated {
            stop: Arc<AtomicBool>,
            ticks: Arc<AtomicU64>,
            emitted: Arc<AtomicU64>,
            reads: Arc<AtomicUsize>,
            writes: Arc<Mutex<Vec<Vec<u8>>>>,
        }

        impl HidDeviceTransport for Gated {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                buf.fill(0);
                match self.reads.fetch_add(1, Ordering::SeqCst) {
                    0 => {
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 2,
                        ]);
                        Ok(17)
                    }
                    _ => loop {
                        let target = self.ticks.load(Ordering::SeqCst);
                        let emitted = self.emitted.load(Ordering::SeqCst);
                        if emitted < target {
                            self.emitted.store(emitted + 1, Ordering::SeqCst);
                            buf[..16].copy_from_slice(&MOTION);
                            return Ok(16);
                        }
                        if self.stop.load(Ordering::SeqCst) {
                            return Ok(0);
                        }
                        std::thread::sleep(Duration::from_millis(1));
                    },
                }
            }

            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.writes.lock().unwrap().push(buf.to_vec());
                Ok(buf.len())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some(SERIAL)
            }
        }

        fn hid_frames(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
            let mut frames = Vec::new();
            let mut rest = bytes;
            while let Some((payload, tail)) = ipc::split(rest).unwrap() {
                if ipc_hid::is_frame(payload) {
                    frames.push((
                        payload[ipc_hid::MAGIC.len()],
                        payload[ipc_hid::MAGIC.len() + 1..].to_vec(),
                    ));
                }
                rest = tail;
            }
            frames
        }

        fn hid_frame(op: u8, body: &[u8]) -> Vec<u8> {
            let mut payload = ipc_hid::MAGIC.to_vec();
            payload.push(op);
            payload.extend_from_slice(body);
            let mut frame = Vec::new();
            ipc::encode(&payload, &mut frame).unwrap();
            frame
        }

        let (dir, server) = test_server("hid_same_tick");
        let engine = server.handle();
        let core = engine.core();
        let runtime = HidReceiverLoop::new(&server);
        let stop = Arc::new(AtomicBool::new(false));
        let ticks = Arc::new(AtomicU64::new(0));
        let emitted = Arc::new(AtomicU64::new(0));
        let reads = Arc::new(AtomicUsize::new(0));
        let writes = Arc::new(Mutex::new(Vec::new()));
        let device = Gated {
            stop: Arc::clone(&stop),
            ticks: Arc::clone(&ticks),
            emitted: Arc::clone(&emitted),
            reads: Arc::clone(&reads),
            writes: Arc::clone(&writes),
        };
        let worker_stop = Arc::clone(&stop);
        let worker = std::thread::spawn(move || {
            runtime
                .run(device, || worker_stop.load(Ordering::SeqCst))
                .unwrap()
        });

        let deadline = Instant::now() + Duration::from_secs(5);
        while engine.hid_tap().devices().len() != 1 || engine.hid_tap().devices()[0].protocol != 2 {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }

        let mut subscribe = 1u32.to_le_bytes().to_vec();
        subscribe.push(SERIAL.len() as u8);
        subscribe.extend_from_slice(SERIAL.as_bytes());
        subscribe.extend_from_slice(&[1, 0, 255, 7]);

        let mut send = 2u32.to_le_bytes().to_vec();
        send.push(SERIAL.len() as u8);
        send.extend_from_slice(SERIAL.as_bytes());
        send.extend_from_slice(&[0xaa, 0xbb]);

        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([
                    Ok(hid_frame(op::SUBSCRIBE, &subscribe)),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Ok(hid_frame(op::LIST, &[])),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Ok(hid_frame(op::SEND, &send)),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                ]),
                writes: VecDeque::new(),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        let mut scratch = [0; 8192];
        let mut delivered = 0usize;
        let mut exchange = |client: &mut DesktopIpcClient<ScriptedStream>| {
            let action = client.exchange(&mut scratch, core, &[], client.poll_interest());
            let frames = hid_frames(&client.stream().written_bytes[delivered..]);
            delivered = client.stream().written_bytes.len();
            (action, frames)
        };

        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].0, op::SUBSCRIBED);

        // Emit one matching report while the client had no prior backlog, then
        // deliver a LIST request on the exact same exchange turn.
        ticks.fetch_add(1, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(5);
        while emitted.load(Ordering::SeqCst) < 1 {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(5));
        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert!(
            frames.iter().any(|(op, _)| *op == op::DEVICES),
            "LIST answer missing: {frames:?}"
        );
        assert!(
            frames.iter().any(|(op, _)| *op == op::REPORTS),
            "same-tick request must not suppress waiting REPORTS: {frames:?}"
        );

        // Queue a SEND while the receiver is blocked in read_report, then drop
        // the IPC client before the receiver polls writes: the cancelled report
        // must never be written to hardware.
        let (action, _) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        drop(client);
        ticks.fetch_add(1, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(5);
        while emitted.load(Ordering::SeqCst) < 2 {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        stop.store(true, Ordering::SeqCst);
        worker.join().unwrap();
        assert!(
            !writes
                .lock()
                .unwrap()
                .iter()
                .any(|w| w.as_slice() == [0xaa, 0xbb]),
            "dropped IPC client's queued SEND must be cancelled before touching hardware"
        );

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "transport-slimenrf-legacy")]
    #[test]
    fn hid_ended_subscription_signals_pending_flush_after_backlog_clears() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;

        use dangofbt_protocol::hid::HID_REPORT_SIZE;
        use dangofbt_protocol::ipc_hid::{self, op};
        use dangofbt_transport_slimenrf::{HidDeviceTransport, HidReceiverLoop};

        const SERIAL: &str = "ipc-ended-backlog";

        struct IdleReceiver {
            stop: Arc<AtomicBool>,
            handshaked: bool,
        }

        impl HidDeviceTransport for IdleReceiver {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                buf.fill(0);
                if !self.handshaked {
                    self.handshaked = true;
                    buf[..17]
                        .copy_from_slice(&[0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 2]);
                    return Ok(17);
                }
                while !self.stop.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Ok(0)
            }

            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some(SERIAL)
            }
        }

        fn hid_frames(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
            let mut frames = Vec::new();
            let mut rest = bytes;
            while let Some((payload, tail)) = ipc::split(rest).unwrap() {
                if ipc_hid::is_frame(payload) {
                    frames.push((
                        payload[ipc_hid::MAGIC.len()],
                        payload[ipc_hid::MAGIC.len() + 1..].to_vec(),
                    ));
                }
                rest = tail;
            }
            frames
        }

        fn hid_frame(op: u8, body: &[u8]) -> Vec<u8> {
            let mut payload = ipc_hid::MAGIC.to_vec();
            payload.push(op);
            payload.extend_from_slice(body);
            let mut frame = Vec::new();
            ipc::encode(&payload, &mut frame).unwrap();
            frame
        }

        let (dir, server) = test_server("hid_ended_backlog");
        let engine = server.handle();
        let core = engine.core();
        let runtime = HidReceiverLoop::new(&server);
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let worker = std::thread::spawn(move || {
            runtime
                .run(
                    IdleReceiver {
                        stop: Arc::clone(&worker_stop),
                        handshaked: false,
                    },
                    || worker_stop.load(Ordering::SeqCst),
                )
                .unwrap()
        });

        let deadline = Instant::now() + Duration::from_secs(5);
        while engine.hid_tap().devices().len() != 1 {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }

        let mut subscribe = 1u32.to_le_bytes().to_vec();
        subscribe.push(SERIAL.len() as u8);
        subscribe.extend_from_slice(SERIAL.as_bytes());
        subscribe.extend_from_slice(&[1, 0, 255, 7]);

        let mut client = DesktopIpcClient::new(
            ScriptedStream {
                reads: VecDeque::from([
                    Ok(hid_frame(op::SUBSCRIBE, &subscribe)),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                ]),
                writes: VecDeque::new(),
                written_bytes: Vec::new(),
            },
            DriverPeer::with_registry(
                server.mint_ingress(TransportOrigin::Driver),
                Arc::new(DriverRegistry::default()),
            ),
        );
        let mut scratch = [0; 8192];
        let mut delivered = 0usize;
        let mut exchange = |client: &mut DesktopIpcClient<ScriptedStream>| {
            let action = client.exchange(&mut scratch, core, &[], client.poll_interest());
            let frames = hid_frames(&client.stream().written_bytes[delivered..]);
            delivered = client.stream().written_bytes.len();
            (action, frames)
        };

        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert_eq!(frames[0].0, op::SUBSCRIBED);

        // Seed unsent backlog, then close the receiver with an empty ring.
        let mut backlog = Vec::new();
        ipc::encode(&[], &mut backlog).unwrap();
        client.set_output(backlog);
        stop.store(true, Ordering::SeqCst);
        worker.join().unwrap();

        // First exchange drains prior backlog and defers flush_reports, but
        // must immediately signal has_pending_hid_reports() so the loop emits
        // REPORTS_CLOSED on the next turn without waiting for idle poll.
        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert!(frames.is_empty());
        assert!(client.has_pending_hid_reports());

        let (action, frames) = exchange(&mut client);
        assert_eq!(action, ExchangeAction::Keep);
        assert_eq!(
            frames,
            vec![(
                op::REPORTS,
                vec![1, 0, 0, 0, ipc_hid::REPORTS_CLOSED, 0, 0, 0, 0, 0]
            )]
        );
        assert!(!client.has_pending_hid_reports());

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
