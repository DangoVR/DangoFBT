use super::*;
use crate::fallback::tests::{bone, candidate, native, pairing_engine, ready_eligibility};
use crate::{ControllerCandidate, FeederDeviceMeta, HandFrame};
use dangofbt_domain::{BoneState, MonoTime, PoseFrame, PoseTime, Rotation, SkeletonProportions};
use dangofbt_protocol::solarxr::{
    self, BoneMask, DriverExtensions, DriverMessage, DriverOutgoing, HandshakeStatus, RoutingOutput,
};

type HandConfig = (u8, [Option<u32>; 2]);

#[derive(Default)]
struct Host {
    controllers: Mutex<Vec<ControllerCandidate>>,
    hand_config: Mutex<Option<HandConfig>>,
    missing: Mutex<u8>,
    hands: Mutex<[Option<HandFrame>; 2]>,
    wrists: Mutex<Vec<Bone>>,
    submissions: Mutex<Vec<(u32, bool, bool)>>,
}

impl DriverHost for Host {
    fn add_virtual_tracker(&self, bone: Bone, _: &str, _: &str) -> bool {
        self.wrists.lock().unwrap().push(bone);
        true
    }
    fn update_skeletal_hand(&self, side: usize, frame: Option<&HandFrame>) {
        if let Some(HandFrame { pose, bones, .. }) = frame {
            assert!(pose.device_is_connected && pose.pose_is_valid);
            assert_eq!(pose.rot_wxyz, [1.0, 0.0, 0.0, 0.0]);
            assert_eq!(bones[0].orientation, [1.0, 0.0, 0.0, 0.0]);
            assert!(bones[10].position[..3].iter().any(|x| *x != 0.0));
        }
        self.hands.lock().unwrap()[side] = frame.copied();
    }
    fn sync_native_hands(&self, configured: u8, controllers: [Option<u32>; 2]) -> u8 {
        *self.hand_config.lock().unwrap() = Some((configured, controllers));
        *self.missing.lock().unwrap() & configured
    }
    fn sync_fallback_hook(&self, sync: FallbackHookSync) -> solarxr::FallbackHookStatus {
        if sync.arm_hook {
            solarxr::FallbackHookStatus::Active
        } else {
            solarxr::FallbackHookStatus::Disabled
        }
    }
    fn submit_controller_pose(&self, index: u32, pose: &FullDriverPose) {
        if index == 1 && pose.device_is_connected {
            assert!(
                self.hands.lock().unwrap()[0]
                    .is_none_or(|hand| hand.controller_index == Some(index))
            );
        }
        self.submissions.lock().unwrap().push((
            index,
            pose.device_is_connected,
            pose.pose_is_valid,
        ));
    }
    fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
        self.controllers.lock().unwrap().clone()
    }
    fn update_virtual_pose(&self, _: Bone, _: &DriverPose) {}
    fn update_virtual_battery(&self, _: Bone, _: f32, _: bool) {}
    fn update_tracker_models(&self, _: solarxr::TrackerModels) {}
    fn get_raw_poses(&self, _: &mut Vec<FeederPoseSample>) -> Option<u64> {
        None
    }
    fn get_device_meta(&self, _: u32) -> Option<FeederDeviceMeta> {
        None
    }
    fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
        (None, None)
    }
    fn log(&self, _: u8, _: &str) {}
}

fn pose() -> PoseFrame {
    let mut pose = PoseFrame {
        sequence: 1,
        profile_epoch: Default::default(),
        topology_revision: Default::default(),
        solved_at: PoseTime(MonoTime::ZERO),
        bones: [BoneState::DEFAULT; BONE_COUNT],
        head_position: None,
    };
    let proportions = SkeletonProportions::DEFAULT;
    for bone in Bone::ALL {
        let origin = match bone {
            Bone::LeftHand => [-0.25, 1.0, 0.0],
            Bone::RightHand => [0.25, 1.0, 0.0],
            _ => bone
                .parent()
                .map_or([0.0; 3], |parent| pose.bones[parent.index()].tail.0),
        };
        let head = proportions.head_offset(bone).0;
        let tail = proportions.tail_offset(bone).0;
        let state = &mut pose.bones[bone.index()];
        state.head.0 = std::array::from_fn(|i| origin[i] + head[i]);
        state.tail.0 = std::array::from_fn(|i| state.head.0[i] + tail[i]);
        state.output_orientation = Rotation::try_from_xyzw([0.5; 4]).unwrap();
    }
    pose
}

fn skeleton(pose: &PoseFrame) -> DriverMessage<'_> {
    DriverMessage::SkeletonUpdate {
        pose: Some(pose),
        mask: BoneMask::all(),
        sync: None,
        fallback_hands: [None; 2],
        fallback_arms: [None; 2],
    }
}

fn send(runtime: &DriverRuntime, message: DriverMessage<'_>) {
    let bytes = solarxr::encode_driver_messages(&[DriverOutgoing {
        reply_to: None,
        message,
    }]);
    let actions = runtime
        .shared
        .core
        .lock()
        .unwrap()
        .handle_server_bundle(&bytes);
    runtime.shared.dispatch_actions(actions, None);
}

fn route(runtime: &DriverRuntime, bones: &[Bone]) {
    let routes: Vec<_> = bones
        .iter()
        .map(|&bone| solarxr::BoneRouteData {
            bone,
            outputs: &[RoutingOutput::Driver],
        })
        .collect();
    let bytes = solarxr::encode_driver_bundle(
        solarxr::WireVersion::Rewrite,
        &[solarxr::RpcResponse {
            reply_to: None,
            message: solarxr::Response::BoneRoutingSettings(solarxr::BoneRoutingSettingsData {
                automatic: false,
                routes: &routes,
                outputs: &[],
            }),
        }],
        &[],
    );
    let actions = runtime
        .shared
        .core
        .lock()
        .unwrap()
        .handle_server_bundle(&bytes);
    runtime.shared.dispatch_actions(actions, None);
}

fn start(extensions: DriverExtensions) -> (DriverRuntime, Arc<Host>) {
    let host = Arc::new(Host::default());
    let runtime = DriverRuntime::start_inner(host.clone(), Some(PathBuf::new()), None);
    runtime.run_frame(true);
    send(
        &runtime,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions,
        },
    );
    (runtime, host)
}

#[test]
fn native_hand_registration_precedes_measurements_and_reports_only_changes() {
    let (runtime, host) = start(DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_SKELETAL_HANDS_V1 | solarxr::DRIVER_EXT_NATIVE_HANDS_V1,
    ));
    host.controllers.lock().unwrap().push(ControllerCandidate {
        side: 1,
        device_index: 4,
        serial: "right".into(),
        connected: true,
    });
    let notices = || {
        let mut queue = runtime.shared.outbound_queue.lock().unwrap();
        let mut notices = Vec::new();
        for bytes in queue.drain(..) {
            for request in solarxr::decode_requests(&bytes).unwrap().driver {
                if let DriverRequest::NativeHandStatus { missing } = request.message {
                    notices.push(missing);
                }
            }
        }
        notices
    };

    runtime.run_frame(true);
    assert_eq!(*host.hand_config.lock().unwrap(), None);
    send(&runtime, DriverMessage::NativeHandConfig { sides: 2 });
    *host.missing.lock().unwrap() = 2;
    runtime.run_frame(true);
    runtime.run_frame(true);
    assert_eq!(
        *host.hand_config.lock().unwrap(),
        Some((2, [None, Some(4)]))
    );
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    assert_eq!(notices(), [2]);
    *host.missing.lock().unwrap() = 0;
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 0,
            coverage: [0; 2],
        },
    );
    runtime.run_frame(true);
    assert_eq!(notices(), [0]);
    assert_eq!(
        *host.hand_config.lock().unwrap(),
        Some((2, [None, Some(4)]))
    );

    send(
        &runtime,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::RejectedDisabled,
            extensions: DriverExtensions::NONE,
        },
    );
    runtime.shared.core.lock().unwrap().on_disconnected();
    runtime.run_frame(true);
    assert_eq!(host.hand_config.lock().unwrap().take().unwrap().0, 0);
    runtime.run_frame(true);
    assert_eq!(*host.hand_config.lock().unwrap(), None);
}

#[test]
fn unnegotiated_native_config_cannot_arm_a_hook() {
    let (runtime, host) = start(DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_SKELETAL_HANDS_V1,
    ));
    send(&runtime, DriverMessage::NativeHandConfig { sides: 3 });
    runtime.run_frame(true);
    assert_eq!(*host.hand_config.lock().unwrap(), None);
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 3,
            coverage: [0x8000, 0x0010],
        },
    );
    runtime.run_frame(true);
    assert_eq!(*host.hand_config.lock().unwrap(), Some((2, [None; 2])));
}

#[test]
fn skeletal_hands_require_negotiation_and_replace_only_the_routed_wrist() {
    let (runtime, host) = start(DriverExtensions::NONE);
    let pose = pose();
    route(&runtime, &[Bone::LeftHand, Bone::RightHand]);
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 3,
            coverage: [0; 2],
        },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    assert_eq!(
        *host.wrists.lock().unwrap(),
        [Bone::LeftHand, Bone::RightHand]
    );
    runtime.on_device_activated(Bone::LeftHand);
    runtime.on_device_activated(Bone::RightHand);
    send(
        &runtime,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions: DriverExtensions::dangofbt(solarxr::DRIVER_EXT_SKELETAL_HANDS_V1),
        },
    );
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 1,
            coverage: [0; 2],
        },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(!runtime.get_staged_pose(Bone::LeftHand).device_is_connected);
    assert!(runtime.get_staged_pose(Bone::RightHand).device_is_connected);
    let hands = *host.hands.lock().unwrap();
    assert_eq!(hands[0].unwrap().pose.pos, [-0.25, 1.0, 0.0]);
    assert!(hands[1].is_none());
    route(&runtime, &[Bone::RightHand]);
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 3,
            coverage: [0; 2],
        },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    let hands = *host.hands.lock().unwrap();
    assert!(hands[0].is_none());
    assert_eq!(hands[1].unwrap().pose.pos, [0.25, 1.0, 0.0]);
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 0,
            coverage: [0; 2],
        },
    );
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    send(&runtime, skeleton(&pose));
    assert!(runtime.get_staged_pose(Bone::RightHand).device_is_connected);
}

#[test]
fn skeletal_hands_switch_targets_per_side_and_expire_even_when_ipc_stalls() {
    let (mut runtime, host) = start(DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_SKELETAL_HANDS_V1,
    ));
    let pose = pose();
    route(&runtime, &[Bone::LeftHand, Bone::RightHand]);
    let coverage = [1 << 4, u16::MAX];
    send(
        &runtime,
        DriverMessage::SkeletalHands { sides: 3, coverage },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    let hands = *host.hands.lock().unwrap();
    assert_eq!(hands.map(|h| h.unwrap().coverage), coverage);
    assert!(hands.iter().all(|h| h.unwrap().controller_index.is_none()));

    host.controllers.lock().unwrap().push(ControllerCandidate {
        side: 0,
        device_index: 1,
        serial: "native-left".into(),
        connected: true,
    });
    runtime.run_frame(true);
    let hands = *host.hands.lock().unwrap();
    assert_eq!(hands[0].unwrap().controller_index, Some(1));
    assert_eq!(hands[1].unwrap().controller_index, None);
    host.controllers.lock().unwrap()[0].device_index = 8;
    runtime.run_frame(true);
    assert_eq!(
        host.hands.lock().unwrap()[0].unwrap().controller_index,
        Some(8)
    );

    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 3,
            coverage: [1 << 4, 0x7fff],
        },
    );
    runtime.run_frame(true);
    assert!(
        host.hands.lock().unwrap()[1].is_none(),
        "cached full hand after wrist loss"
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert_eq!(host.hands.lock().unwrap()[1].unwrap().coverage, 0x7fff);
    let stale = Instant::now() + Duration::from_millis(201);
    runtime
        .shared
        .flush_hands([Some(8), None], stale, FallbackHookSync::default(), &mut []);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert_eq!(
        host.hands.lock().unwrap()[0].unwrap().controller_index,
        Some(8)
    );
    runtime.cleanup();
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
}

fn start_fallback() -> (DriverRuntime, Arc<Host>) {
    let (runtime, host) = start(DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_SKELETAL_HANDS_V1 | solarxr::DRIVER_EXT_FALLBACK_V1,
    ));
    route(&runtime, &[Bone::LeftHand, Bone::RightHand]);
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(ready_eligibility(1, 1, 1)),
    );
    (runtime, host)
}

#[test]
fn fallback_standalone_needs_a_measured_wrist_and_finger_on_the_same_routed_side() {
    let (runtime, host) = start_fallback();
    let pose = pose();
    let frame = |coverage| {
        send(
            &runtime,
            DriverMessage::SkeletalHands { sides: 3, coverage },
        );
        send(&runtime, skeleton(&pose));
        runtime.run_frame(true);
        *host.hands.lock().unwrap()
    };
    assert!(frame([0x8000, 0x7fff]).iter().all(Option::is_none));
    let hands = frame([0x8001, 0xffff]);
    assert_eq!(hands.map(|h| h.unwrap().coverage), [0x8001, 0xffff]);
    assert!(hands.iter().all(|h| h.unwrap().controller_index.is_none()));

    host.controllers.lock().unwrap().push(candidate(1, 7));
    runtime.run_frame(true);
    let hands = *host.hands.lock().unwrap();
    assert_eq!(hands[0].unwrap().controller_index, None);
    assert_eq!(hands[1].unwrap().controller_index, Some(7));
    let hands = frame([0x0001, 0x0002]);
    assert!(hands[0].is_none());
    assert_eq!(hands[1].unwrap().controller_index, Some(7));
    host.controllers.lock().unwrap()[0].connected = false;
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));

    let mut eligibility = ready_eligibility(2, 1, 1);
    eligibility.fallback_enabled = false;
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(eligibility),
    );
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_some));
    eligibility.revision += 1;
    eligibility.fallback_enabled = true;
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(eligibility),
    );
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));

    frame([0x8001, 0xffff]);
    eligibility.revision += 1;
    eligibility.tracking_paused = true;
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(eligibility),
    );
    assert!(frame([0x8001, 0xffff]).iter().all(Option::is_none));
    eligibility.revision += 1;
    eligibility.tracking_paused = false;
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(eligibility),
    );
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    assert!(frame([0x8001, 0xffff]).iter().all(Option::is_some));
    route(&runtime, &[]);
    route(&runtime, &[Bone::RightHand]);
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    assert!(frame([0x8001, 0xffff])[1].is_some());
    runtime
        .shared
        .core
        .lock()
        .unwrap()
        .on_disconnected_with_hold(true);
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    assert!(host.wrists.lock().unwrap().is_empty());
}

#[test]
fn measured_fingers_follow_the_managed_controller_through_loss_recovery_and_wireless_sleep() {
    use solarxr::FallbackHandState::{Armed, Overriding, Recovering};

    let (runtime, host) = start_fallback();
    let pose = pose();
    let open = 1_000_000_000;
    *runtime.shared.core.lock().unwrap().fallback_mut() = pairing_engine(open);
    *host.controllers.lock().unwrap() = vec![candidate(0, 8), candidate(0, 1)];
    let tick = |ms: u64, connected: bool, valid: bool, coverage: u16| {
        let t = open + ms * 1_000_000;
        let mut sample = native(ms + 1, t);
        sample.pose.pose_is_valid = valid;
        sample.pose.device_is_connected = connected;
        runtime.push_native_controller_pose(1, sample.pose, t);
        runtime
            .shared
            .core
            .lock()
            .unwrap()
            .fallback_mut()
            .on_hand_bone(0, bone(ms + 1, t));
        send(
            &runtime,
            DriverMessage::SkeletalHands {
                sides: 3,
                coverage: [coverage, 0x8001],
            },
        );
        send(&runtime, skeleton(&pose));
        runtime.run_frame_with_clock(true, || t);
        let hands = *host.hands.lock().unwrap();
        assert_eq!(hands[1].unwrap().controller_index, None);
        if connected {
            let hand = hands[0].unwrap();
            assert_eq!(hand.controller_index, Some(1));
            assert_eq!(hand.coverage, coverage);
        }
        hands[0]
    };
    let state = || {
        let core = runtime.shared.core.lock().unwrap();
        assert_eq!(core.fallback_hook_sync().managed_indices[0], Some(1));
        crate::fallback::tests::left_state(core.fallback())
    };
    for ms in [0, 25, 50] {
        tick(ms, true, true, 1);
    }
    assert_eq!(state(), Armed);
    tick(60, true, false, 2);
    assert_eq!(state(), Overriding);
    assert!(
        runtime
            .shared
            .core
            .lock()
            .unwrap()
            .fallback_hook_sync()
            .suppress_native[0]
    );
    tick(70, true, false, 4);
    for ms in [80, 95, 110, 125] {
        tick(ms, true, true, 8);
    }
    assert_eq!(state(), Recovering);
    tick(140, true, true, 16);
    assert_eq!(state(), Recovering);
    assert!(
        host.submissions
            .lock()
            .unwrap()
            .iter()
            .all(|&sub| sub == (1, true, true))
    );
    tick(210, true, true, 32);
    assert_eq!(state(), Armed);

    *host.controllers.lock().unwrap() = vec![ControllerCandidate {
        connected: false,
        ..candidate(0, 1)
    }];
    assert!(tick(220, false, false, 32).is_none());
    assert_eq!(
        host.submissions.lock().unwrap().last(),
        Some(&(1, true, true))
    );
    assert_eq!(
        tick(230, false, false, 0x8020).unwrap().controller_index,
        None
    );
    assert_eq!(
        host.submissions.lock().unwrap().last(),
        Some(&(1, false, false))
    );
    assert_eq!(state(), Overriding);
    host.controllers.lock().unwrap()[0].connected = true;
    tick(240, true, true, 0x8020);
    assert_eq!(
        host.submissions.lock().unwrap().last(),
        Some(&(1, true, true))
    );
    assert!(host.wrists.lock().unwrap().is_empty());
}

#[test]
fn legacy_skeletal_hands_yield_to_physical_controllers_fallback_and_disconnect() {
    let extensions = DriverExtensions::dangofbt(
        solarxr::DRIVER_EXT_SKELETAL_HANDS_V1 | solarxr::DRIVER_EXT_FALLBACK_V1,
    );
    let (runtime, host) = start(extensions);
    let pose = pose();
    route(&runtime, &[Bone::LeftHand, Bone::RightHand]);
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 3,
            coverage: [0; 2],
        },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_some));
    assert!(host.wrists.lock().unwrap().is_empty());
    host.controllers.lock().unwrap().push(ControllerCandidate {
        side: 0,
        device_index: 1,
        serial: "native-left".into(),
        connected: true,
    });
    runtime.run_frame(true);
    let hands = *host.hands.lock().unwrap();
    assert!(hands[0].is_none() && hands[1].is_some());
    send(
        &runtime,
        DriverMessage::FallbackEligibilityUpdate(crate::fallback::tests::ready_eligibility(
            1, 1, 1,
        )),
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
    host.controllers.lock().unwrap().clear();
    runtime.shared.core.lock().unwrap().on_disconnected();
    send(
        &runtime,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions,
        },
    );
    route(&runtime, &[Bone::RightHand]);
    send(
        &runtime,
        DriverMessage::SkeletalHands {
            sides: 2,
            coverage: [0; 2],
        },
    );
    send(&runtime, skeleton(&pose));
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap()[1].is_some());
    runtime
        .shared
        .core
        .lock()
        .unwrap()
        .on_disconnected_with_hold(true);
    runtime.run_frame(true);
    assert!(host.hands.lock().unwrap().iter().all(Option::is_none));
}
