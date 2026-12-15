use super::*;
use crate::{ControllerCandidate, FeederDeviceMeta, HandFrame};
use slimevr_domain::{BoneState, MonoTime, PoseFrame, PoseTime, Rotation, SkeletonProportions};
use slimevr_protocol::solarxr::{
    self, BoneMask, DriverExtensions, DriverMessage, DriverOutgoing, HandshakeStatus, RoutingOutput,
};

#[derive(Default)]
struct Host {
    controllers: Mutex<Vec<ControllerCandidate>>,
    hands: Mutex<[Option<HandFrame>; 2]>,
    wrists: Mutex<Vec<Bone>>,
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
    runtime.shared.flush_hand(0, Some(8), stale);
    runtime.shared.flush_hand(1, None, stale);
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
