use super::*;
use dangofbt_domain::{
    CalibrationTarget, EphemeralOrigin, Metres, Point, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT,
    RoutingOutput, SkeletonProportions,
};
use dangofbt_solver::{HeightCalibrationStatus, ResetLifecycle, StepMountingStatus};
use dangofbt_state::PersistentSnapshot;

struct Rig {
    core: TrackingCore,
    ring: AdmissionRing,
}

impl Rig {
    fn new() -> Self {
        Self {
            core: engine(),
            ring: AdmissionRing::new(16, 4),
        }
    }

    fn restart(out: &Collect) -> Self {
        Self {
            core: TrackingCore::with_snapshot(
                SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
                saved(out),
            ),
            ring: AdmissionRing::new(16, 4),
        }
    }

    fn advance(&mut self, at: u64, inputs: impl IntoIterator<Item = WorldInput>) -> Collect {
        for input in inputs {
            admit(&mut self.ring, at, input);
        }
        let mut out = Collect::default();
        self.core.advance(self.ring.seal(ms(at)), &mut out);
        out
    }

    // An edit and its immediate retry must agree on the revision and schedule only one save.
    fn edit(&mut self, at: u64, edit: Command) -> Collect {
        let ticket = 2 * at + 1;
        let out = self.advance(
            at,
            [command(ticket, edit.clone()), command(ticket + 1, edit)],
        );
        let rev = saved(&out).revision();
        assert_eq!(
            reply(&out, ticket),
            Ok(CommandReceipt::Applied { accepted_rev: rev })
        );
        assert_eq!(
            reply(&out, ticket + 1),
            Ok(CommandReceipt::Unchanged { current_rev: rev })
        );
        out
    }

    fn route(&self, bone: Bone) -> u8 {
        self.core.topology_log().latest().active_routes[bone.index()]
    }
}

pub(super) fn saved(out: &Collect) -> &PersistentSnapshot {
    let mut saves = out.effects.iter().filter_map(|effect| match effect {
        EngineEffect::ScheduleSave { revision, snapshot } => {
            assert_eq!(*revision, snapshot.revision());
            Some(snapshot)
        }
        _ => None,
    });
    let snapshot = saves.next().expect("missing save");
    assert!(saves.next().is_none(), "unexpected second save");
    snapshot
}

pub(super) fn reply(out: &Collect, ticket: u64) -> Result<CommandReceipt, CommandError> {
    out.effects
        .iter()
        .find_map(|effect| match effect {
            EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == ticket => {
                Some(*result)
            }
            _ => None,
        })
        .expect("missing command reply")
}

fn flag(key: &str, enabled: bool) -> Command {
    Command::SetEngineSetting {
        key: key.into(),
        json: enabled.to_string().into(),
    }
}

fn udp_sensor(sensor_index: u8) -> HardwareTrackerId {
    HardwareTrackerId::Udp {
        device_mac_or_host: "11:22:33:44:55:66".into(),
        sensor_index,
    }
}

#[test]
fn udp_position_after_motion_assigns_a_glove_once_and_preserves_user_edits() {
    let mut rig = Rig::new();
    let ch = channel(1, 0);
    let id = udp_sensor(0);
    rig.advance(
        0,
        [
            open(ch, TransportOrigin::Udp),
            registered(ch, id.clone(), None),
            sample(ch, 0, 0.0),
        ],
    );
    let finger = Some(Bone::LeftIndexProximal);
    let out = rig.advance(1, [registered(ch, id.clone(), finger)]);
    assert_eq!(
        saved(&out).devices().tracker(&id).unwrap().body_part,
        finger
    );
    let overview = rig.core.project_overview();
    let tracker = overview.trackers[0].key;
    assert_eq!(overview.trackers[0].assigned_bone, finger);
    assert_eq!(
        rig.core.tracker_facts(tracker).unwrap().intended_bone,
        finger
    );

    for (at, bone) in [(2, Some(Bone::LeftHand)), (4, None)] {
        let edit = rig.edit(
            at,
            Command::AssignTracker {
                tracker,
                epoch: overview.profile_epoch,
                bone,
            },
        );
        let mut restarted = Rig::restart(&edit);
        restarted.advance(
            0,
            [
                open(ch, TransportOrigin::Udp),
                registered(ch, id.clone(), Some(Bone::Head)),
                sample(ch, 0, 0.0),
            ],
        );
        assert_eq!(
            restarted.core.project_overview().trackers[0].assigned_bone,
            bone
        );
    }
}

#[test]
fn udp_position_respects_explicit_unassignment_before_sensor_info() {
    let mut rig = Rig::new();
    let ch = channel(1, 0);
    rig.advance(
        0,
        [
            open(ch, TransportOrigin::Udp),
            registered(ch, udp_sensor(0), None),
        ],
    );
    let overview = rig.core.project_overview();
    rig.edit(
        1,
        Command::AssignTracker {
            tracker: overview.trackers[0].key,
            epoch: overview.profile_epoch,
            bone: None,
        },
    );
    rig.advance(2, [registered(ch, udp_sensor(0), Some(Bone::Hip))]);
    assert_eq!(rig.core.project_overview().trackers[0].assigned_bone, None);
}

#[test]
fn udp_position_shares_a_controller_wrist_but_never_displaces_another_glove() {
    let mut rig = Rig::new();
    let controller = channel(1, 0);
    let wrist = channel(2, 0);
    let other = channel(2, 1);
    let hand = Some(Bone::RightHand);
    let out = rig.advance(
        0,
        [
            open(controller, TransportOrigin::Driver),
            driver_tracker(controller, "right-controller", Bone::RightHand),
            open(wrist, TransportOrigin::Udp),
            registered(wrist, udp_sensor(0), hand),
            registered(other, udp_sensor(1), hand),
        ],
    );
    let overview = rig.core.project_overview();
    let conflict = TrackerIdentity::Persistent(udp_sensor(1));
    assert_eq!(overview.trackers.len(), 3);
    for row in overview.trackers.iter() {
        let expected = if row.identity == conflict { None } else { hand };
        assert_eq!(row.assigned_bone, expected);
    }

    let mut restarted = Rig::restart(&out);
    restarted.advance(
        0,
        [
            open(other, TransportOrigin::Udp),
            registered(other, udp_sensor(1), hand),
        ],
    );
    assert_eq!(
        restarted.core.project_overview().trackers[0].assigned_bone,
        None
    );
}

#[test]
fn room_observations_use_the_driver_device_axes_and_expire_together() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    let point = Point::new(-0.4, 1.2, 0.3);
    let wire = [0.0, 0.0, 0.0, 1.0];
    let grip = Rotation::from_two_vectors(Vector::X, Vector::Z);
    let mut controller = driver_tracker(hand, "left-controller", Bone::LeftHand);
    if let WorldInput::Ingress(IngressEvent::TrackerRegistered { meta, .. }) = &mut controller {
        meta.reliable_reference = true;
        meta.intended_bone_offset = Some([0.1, 0.0, 0.0]);
    }
    let device = |at, q| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hand,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                position: Some(point),
                rotation: Some(RawRotation::from_driver_xyzw(q, grip).unwrap()),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    let last = |out: Collect| *out.fallback_metas.last().unwrap();
    let live = last(rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "headset", Bone::Head),
            controller,
            positioned(head, 0, 1.7, Rotation::IDENTITY),
            device(0, wire),
        ],
    ));
    assert!(live.room_head);
    let probe = live.room_controllers[0].unwrap();
    assert_eq!(probe.position, point);
    assert_eq!(probe.rotation.xyzw(), wire);
    assert!(live.room_controllers[1].is_none());
    let wrist = live.game_wrists[0].unwrap();
    assert!(wrist.position.distance(Point::new(-0.4, 1.2, 0.4)) < 1e-5);
    assert_eq!(
        rig.core.recording_game_inputs(),
        (live.game_wrists, live.game_support)
    );

    let expired = last(rig.advance(202, []));
    assert!(!expired.room_head);
    assert_eq!(expired.room_controllers, [None; 2]);
    let invalid = last(rig.advance(204, [device(204, [0.0; 4])]));
    assert_eq!(invalid.room_controllers, [None; 2]);
    let occluded = last(rig.advance(
        206,
        [
            device(206, wire),
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: hand,
                status: TrackerStatus::Occluded,
                completed_rest_calibration: None,
            }),
        ],
    ));
    assert_eq!(occluded.room_controllers, [None; 2]);
    let paused = last(rig.advance(
        208,
        [
            positioned(head, 208, 1.7, Rotation::IDENTITY),
            command(1, Command::SetPauseTracking(true)),
        ],
    ));
    assert!(!paused.room_head);
    assert_eq!(rig.core.recording_game_inputs().0, [None; 2]);
}

#[test]
fn vmc_targets_are_not_room_observations() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    let external = |channel, bone| {
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::Vmc,
                name: format!("{bone:?}").into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(bone),
                ..Default::default()
            },
        })
    };
    let out = rig.advance(
        0,
        [
            open(head, TransportOrigin::Vmc),
            external(head, Bone::Head),
            external(hand, Bone::LeftHand),
            positioned(head, 0, 1.7, Rotation::IDENTITY),
            positioned(hand, 0, 1.2, Rotation::IDENTITY),
        ],
    );
    let meta = out.fallback_metas.last().unwrap();
    assert!(meta.game_wrists[0].is_some());
    assert!(!meta.room_head);
    assert_eq!(meta.room_controllers, [None; 2]);
}

#[test]
fn game_wrist_uses_one_local_offset_and_expires_despite_rotation_updates() {
    let mut rig = Rig::new();
    let hand = channel(1, 0);
    rig.advance(
        0,
        [
            open(hand, TransportOrigin::Driver),
            driver_tracker(hand, "right-controller", Bone::RightHand),
        ],
    );
    let overview = rig.core.project_overview();
    let tracker = overview.trackers[0].key;
    rig.edit(
        2,
        Command::SetTrackerBoneOffset {
            tracker,
            epoch: overview.profile_epoch,
            bone: Bone::RightHand,
            offset: [0.1, 0.0, 0.0],
        },
    );
    let wrists = |out: Collect| out.fallback_metas.last().unwrap().game_wrists;
    let point = Point::new(0.35, 1.25, -0.3);
    let pose = |at| sample_pose(hand, at, None, Some(point));
    assert!(wrists(rig.advance(4, [pose(4)]))[1].is_none());
    let rotation = Rotation::from_two_vectors(Vector::X, Vector::Z);
    let turn = |at| sample_pose(hand, at, Some(rotation), None);
    let [left, right] = wrists(rig.advance(10, [turn(10)]));
    assert!(left.is_none());
    let wrist = right.unwrap();
    assert_eq!(wrist.source, tracker);
    assert_eq!(wrist.at, PoseTime(ms(4)));
    assert!(wrist.position.distance(Point::new(0.35, 1.25, -0.2)) < 1e-5);

    assert!(wrists(rig.advance(204, [turn(204)]))[1].is_some());
    assert!(wrists(rig.advance(206, [turn(206)]))[1].is_none());
    let recovered = wrists(rig.advance(210, [pose(210)]))[1].unwrap();
    assert_eq!(recovered.at, PoseTime(ms(210)));
    assert_eq!(recovered.position, wrist.position);
    assert!(wrists(rig.advance(410, [pose(410)]))[1].is_none());
    assert!(wrists(rig.advance(412, [turn(412)]))[1].is_some());
    let pause = command(12, Command::SetPauseTracking(true));
    assert!(wrists(rig.advance(420, [pause]))[1].is_none());
}

#[test]
fn game_wrist_keeps_a_fresh_world_target_across_yaw_and_mounting() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(hand, "left-controller", Bone::LeftHand),
            positioned(head, 0, 1.7, Rotation::IDENTITY),
        ],
    );
    rig.advance(2, [command(1, Command::Reset(ResetKind::Full))]);
    let point = Point::new(-0.35, 1.25, -0.3);
    rig.advance(
        4,
        [sample_pose(hand, 4, Some(Rotation::IDENTITY), Some(point))],
    );
    for (at, kind) in [
        (6, ResetKind::Yaw),
        (8, ResetKind::MountingPose { parts: None }),
    ] {
        let out = rig.advance(at, [command(at, Command::Reset(kind))]);
        assert!(reply(&out, at).is_ok());
        let wrist = out.fallback_metas.last().unwrap().game_wrists[0].unwrap();
        assert_eq!(wrist.position, point);
        assert_eq!(wrist.at, PoseTime(ms(4)));
    }
}

#[test]
fn controller_ik_follows_arm_assignment_with_the_same_devices_connected() {
    let mut rig = Rig::new();
    let imu = channel(1, 0);
    let hand = channel(2, 0);
    let target = Point::new(-0.20, 1.35, -0.45);
    rig.advance(
        0,
        [
            open(imu, TransportOrigin::Udp),
            registered(imu, udp_sensor(0), None),
            sample(imu, 0, 0.0),
            open(hand, TransportOrigin::Driver),
            driver_tracker(hand, "left-controller", Bone::LeftHand),
            sample_pose(hand, 0, None, Some(target)),
        ],
    );
    let overview = rig.core.project_overview();
    let assign = |bone| Command::AssignTracker {
        tracker: overview.trackers[0].key,
        epoch: overview.profile_epoch,
        bone,
    };
    let wrist = |out: Collect| out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(wrist(rig.edit(10, assign(Some(Bone::RightUpperArm)))).distance(target) < 0.02);
    assert!(wrist(rig.edit(20, assign(Some(Bone::LeftUpperArm)))).distance(target) > 0.25);
    assert!(wrist(rig.edit(30, assign(None))).distance(target) < 0.02);
}

#[test]
fn physical_shin_routes_a_foot_to_the_highest_priority_connected_output() {
    let mut rig = Rig::new();
    let hid = channel(1, 0);
    let vmc = channel(2, 0);
    let driver = channel(3, 0);
    rig.advance(
        0,
        [
            open(hid, TransportOrigin::HidV3),
            registered(
                hid,
                HardwareTrackerId::HidRadio {
                    wireless_addr: [1; 6],
                },
                None,
            ),
        ],
    );
    let tracker = rig.core.project_overview().trackers[0].key;
    rig.advance(
        2,
        [
            command(
                1,
                Command::AssignTracker {
                    tracker,
                    epoch: ProfileEpoch(0),
                    bone: Some(Bone::LeftLowerLeg),
                },
            ),
            sample(hid, 2, 0.3),
            open(vmc, TransportOrigin::Vmc),
            WorldInput::Ingress(IngressEvent::TrackerRegistered {
                channel: vmc,
                identity: TrackerIdentity::Ephemeral {
                    origin: EphemeralOrigin::Vmc,
                    name: "RightLowerLeg".into(),
                },
                meta: TrackerHardwareMeta {
                    intended_role: Some(Bone::RightLowerLeg),
                    ..Default::default()
                },
            }),
            sample(vmc, 2, -0.2),
            command(2, flag("vrcEnabled", true)),
            command(3, flag("vmcEnabled", true)),
        ],
    );
    let status = rig.core.calibration_status();
    assert_eq!(
        status.tracked_physical_bones,
        1 << Bone::LeftLowerLeg.index()
    );
    assert!(!status.driver_connected);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_VRCHAT | ROUTE_VMC);
    assert_eq!(rig.route(Bone::RightFoot), ROUTE_VMC); // A loopback shin is not a candidate.
    assert_eq!(rig.route(Bone::RightLittleToe), ROUTE_VRCHAT | ROUTE_VMC);
    assert_eq!(rig.route(Bone::LeftIndexDistal), ROUTE_VMC);

    // Merely opening the driver transport changes output priority; it supplies no trackers.
    rig.advance(4, [open(driver, TransportOrigin::Driver)]);
    assert!(rig.core.calibration_status().driver_connected);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_DRIVER | ROUTE_VMC);
    rig.advance(6, [command(4, flag("driverEnabled", false))]);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_VRCHAT | ROUTE_VMC);
    rig.advance(8, [command(5, flag("driverEnabled", true))]);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_DRIVER | ROUTE_VMC);
    rig.advance(10, [close(driver)]);
    assert!(!rig.core.calibration_status().driver_connected);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_VRCHAT | ROUTE_VMC);
    rig.advance(12, [close(hid)]);
    assert_eq!(rig.core.calibration_status().tracked_physical_bones, 0);
    assert_eq!(rig.route(Bone::LeftFoot), ROUTE_VMC);
}

#[test]
fn pause_freezes_automatic_routing_across_disconnect_swap_and_reconnect() {
    let mut rig = Rig::new();
    let left = channel(1, 0);
    let right = channel(2, 0);
    let reconnected = channel(3, 0);
    let id = |n| HardwareTrackerId::HidRadio {
        wireless_addr: [n; 6],
    };
    rig.advance(
        0,
        [
            open(left, TransportOrigin::HidV3),
            registered(left, id(1), None),
            open(right, TransportOrigin::HidV3),
            registered(right, id(2), None),
            open(channel(4, 0), TransportOrigin::Driver),
        ],
    );
    let overview = rig.core.project_overview();
    let epoch = overview.profile_epoch;
    let tracker = overview.trackers[0].key;
    let other = overview.trackers[1].key;
    let bone = Bone::LeftLowerLeg;
    let other_bone = Bone::RightLowerLeg;
    let assign = |tracker, bone| Command::AssignTracker {
        tracker,
        epoch,
        bone: Some(bone),
    };
    rig.advance(
        2,
        [
            command(1, assign(tracker, bone)),
            command(2, assign(other, other_bone)),
            sample(left, 2, 0.1),
            sample(right, 2, 0.2),
            close(right),
            command(3, flag("vrcEnabled", true)),
            command(4, flag("vmcEnabled", true)),
            command(5, Command::SetPauseTracking(true)),
        ],
    );
    let feet = |rig: &Rig| [rig.route(Bone::LeftFoot), rig.route(Bone::RightFoot)];
    let frozen = [ROUTE_DRIVER | ROUTE_VMC, ROUTE_VMC];
    assert_eq!(feet(&rig), frozen);
    rig.advance(
        4,
        [command(
            6,
            Command::SwapTrackerAssignments {
                tracker,
                bone,
                other,
                other_bone,
                epoch,
            },
        )],
    );
    let status = rig.core.calibration_status();
    assert_eq!(status.tracked_physical_bones, 1 << other_bone.index());
    assert_eq!(status.routing_bones, 1 << bone.index());
    assert_eq!(feet(&rig), frozen);
    rig.advance(
        6,
        [close(left), command(7, Command::SetPauseTracking(true))],
    );
    assert_eq!(rig.core.calibration_status().tracked_physical_bones, 0);
    assert_eq!(feet(&rig), frozen);
    rig.advance(
        8,
        [
            open(reconnected, TransportOrigin::HidV3),
            registered(reconnected, id(1), None),
            sample(reconnected, 8, 0.3),
            command(8, flag("driverTrackerOutput", false)),
        ],
    );
    assert_eq!(feet(&rig), [ROUTE_VRCHAT | ROUTE_VMC, ROUTE_VMC]);
    rig.advance(
        10,
        [
            command(9, flag("automaticRouting", false)),
            command(
                10,
                Command::SetBoneRouting {
                    bones: Box::new([Bone::RightFoot]),
                    output: RoutingOutput::VrChat,
                    enabled: true,
                    epoch,
                },
            ),
        ],
    );
    assert_eq!(feet(&rig), [ROUTE_VMC, ROUTE_VRCHAT | ROUTE_VMC]);
    rig.advance(12, [command(11, flag("automaticRouting", true))]);
    assert_eq!(feet(&rig), [ROUTE_VRCHAT | ROUTE_VMC, ROUTE_VMC]);
    rig.advance(14, [command(12, Command::SetPauseTracking(false))]);
    assert_eq!(
        rig.core.calibration_status().routing_bones,
        1 << other_bone.index()
    );
    assert_eq!(feet(&rig), [ROUTE_VMC, ROUTE_VRCHAT | ROUTE_VMC]);
}

#[test]
fn switching_tracker_destination_keeps_driver_input_and_manual_picks() {
    let mut rig = Rig::new();
    let settings = SettingsProfile::from_json(
        r#"{
            "driverConfig":{"enabled":false,"controllerTrackingFallback":true},
            "vmcConfig":{"enabled":true},
            "boneRoutingConfig":{"automatic":false,"manualRoutes":{"HIP":["VRC_OSC","DRIVER"]}}
        }"#,
    )
    .unwrap();
    rig.core
        .register_settings_profile("manual".into(), settings);
    rig.advance(
        0,
        [
            command(1, Command::SwitchSettingsProfile("manual".into())),
            open(channel(1, 0), TransportOrigin::Driver),
        ],
    );
    assert_eq!(rig.route(Bone::Hip), ROUTE_VMC);
    assert_eq!(rig.route(Bone::LeftBigToe), ROUTE_VMC);
    let destination = |json: &str| Command::SetEngineSetting {
        key: "vrcTrackerDestination".into(),
        json: json.into(),
    };
    let out = rig.edit(2, destination(r#""driver""#));
    assert!(saved(&out).settings().driver_enabled());
    assert_eq!(rig.route(Bone::Hip), ROUTE_DRIVER | ROUTE_VMC);
    let out = rig.edit(4, destination(r#""vrchat""#));
    let settings = saved(&out).settings();
    assert!(settings.driver_enabled());
    assert!(settings.driver_controller_tracking_fallback());
    assert!(settings.vrchat_avatar_info());
    assert!(rig.core.calibration_status().driver_connected);
    assert_eq!(
        settings.manual_routes()[&Bone::Hip],
        ROUTE_DRIVER | ROUTE_VRCHAT
    );
    assert_eq!(rig.route(Bone::Hip), ROUTE_VRCHAT | ROUTE_VMC);
    assert_eq!(rig.route(Bone::LeftBigToe), ROUTE_VRCHAT | ROUTE_VMC);
    rig.edit(6, flag("driverTrackerOutput", true));
    assert_eq!(
        rig.route(Bone::Hip),
        ROUTE_DRIVER | ROUTE_VRCHAT | ROUTE_VMC
    );
    rig.edit(8, destination(r#""driver""#));
    assert_eq!(rig.route(Bone::Hip), ROUTE_DRIVER | ROUTE_VMC);
    assert_eq!(rig.route(Bone::LeftBigToe), ROUTE_VMC);
}

#[test]
fn settings_switch_and_manual_edits_republish_routes_without_tracker_events() {
    let mut rig = Rig::new();
    let manual = SettingsProfile::from_json(
        r#"{
        "version":2, "vrcOscConfig":{"enabled":true},
        "boneRoutingConfig":{"automatic":false,"manualRoutes":{"HIP":["VRC_OSC"]}}
    }"#,
    )
    .unwrap();
    rig.core.register_settings_profile("manual".into(), manual);
    rig.advance(
        0,
        [command(1, Command::SwitchSettingsProfile("manual".into()))],
    );
    assert_eq!(rig.route(Bone::Hip), ROUTE_VRCHAT);
    let out = rig.edit(
        2,
        Command::SetBoneRouting {
            bones: Box::new([Bone::LeftUpperArm]),
            output: RoutingOutput::VrChat,
            enabled: true,
            epoch: ProfileEpoch(1),
        },
    );
    assert_eq!(
        saved(&out)
            .settings()
            .manual_routes()
            .get(&Bone::LeftUpperArm),
        Some(&ROUTE_VRCHAT)
    );
    assert_eq!(rig.route(Bone::LeftUpperArm), ROUTE_VRCHAT);
    rig.advance(4, [command(10, flag("automaticRouting", true))]);
    assert_eq!(rig.route(Bone::LeftUpperArm), 0);
    assert_eq!(rig.route(Bone::Hip), 0);
    assert_eq!(rig.route(Bone::LeftBigToe), ROUTE_VRCHAT);
}

#[test]
fn keybind_warning_and_avatar_commands_save_the_selected_settings() {
    let mut rig = Rig::new();
    rig.edit(
        1,
        Command::SetKeybind {
            id: "YAW_RESET".into(),
            binding: "CTRL+F8".into(),
            delay_secs: 0.75,
        },
    );
    rig.edit(
        2,
        Command::SetVrcWarningMuted {
            id: "shoulderTrackingOk".into(),
            muted: true,
        },
    );
    let vrm = r#"{"asset":{"version":"2.0"},"extensionsUsed":["VRMC_vrm"]}"#;
    let out = rig.edit(
        3,
        Command::SetVmcVrmJson {
            vrm_json: Some(vrm.into()),
            epoch: ProfileEpoch(0),
        },
    );
    let settings = saved(&out).settings();
    let yaw = settings
        .keybinds()
        .into_iter()
        .find(|key| key.id == "YAW_RESET")
        .unwrap();
    assert_eq!((yaw.binding.as_str(), yaw.delay_secs), ("CTRL+F8", 0.75));
    assert!(settings.vrc_warning_muted("shoulderTrackingOk"));
    assert_eq!(settings.vmc_vrm_json(), Some(vrm));
}

#[test]
fn mount_positions_follow_the_wearer_and_site_not_the_device_or_game_wrist() {
    let mut rig = Rig::new();
    let imu = channel(1, 0);
    let controller = channel(2, 0);
    let bone = Bone::LeftHand;
    rig.advance(
        0,
        [
            open(imu, TransportOrigin::Udp),
            registered(imu, udp_sensor(0), Some(bone)),
            sample(imu, 0, 0.0),
            open(controller, TransportOrigin::Driver),
            driver_tracker(controller, "left-controller", bone),
        ],
    );
    let overview = rig.core.project_overview();
    let tracker = overview.trackers[0].key;
    let driver = overview.trackers[1].key;
    let epoch = overview.profile_epoch;
    let edit = |tracker, epoch, position| Command::SetMountPosition {
        tracker,
        epoch,
        bone,
        position,
    };
    let measured = Some([0.05, -0.09, 0.03]);
    let game = rig.core.game_offsets();
    let proportions = rig.core.skeleton_proportions();
    let out = rig.edit(2, edit(tracker, epoch, measured));
    assert_eq!(
        saved(&out).user().mount_positions.get(&bone).copied(),
        measured
    );
    assert_eq!(rig.core.game_offsets(), game);
    assert_eq!(rig.core.skeleton_proportions(), proportions);
    let projected = |rig: &Rig| {
        rig.core.project_overview().trackers[0]
            .mounting
            .unwrap()
            .position
    };
    assert_eq!(projected(&rig), measured);
    assert!(rig.core.project_overview().trackers[1].mounting.is_none());
    let rejected = rig.advance(
        4,
        [
            command(1, edit(driver, epoch, None)),
            command(2, edit(tracker, epoch, Some([f32::NAN, 0.0, 0.0]))),
            command(3, edit(tracker, epoch, Some([0.8, 0.8, 0.0]))),
        ],
    );
    for ticket in 1..=3 {
        assert!(matches!(
            reply(&rejected, ticket),
            Err(CommandError::Precondition(_))
        ));
    }
    rig.core
        .register_user_profile("other".into(), Default::default());
    rig.edit(6, Command::SwitchUserProfile("other".into()));
    assert_eq!(projected(&rig), None);
    let stale = rig.advance(8, [command(1, edit(tracker, epoch, None))]);
    assert_eq!(reply(&stale, 1), Err(CommandError::StaleEpoch));
    rig.edit(10, Command::SwitchUserProfile("default".into()));
    assert_eq!(projected(&rig), measured);
    let epoch = rig.core.project_overview().profile_epoch;
    let assign = |bone| Command::AssignTracker {
        tracker,
        epoch,
        bone: Some(bone),
    };
    rig.edit(12, assign(Bone::LeftLowerArm));
    assert_eq!(projected(&rig), None);
    let moved = rig.advance(14, [command(1, edit(tracker, epoch, None))]);
    assert!(matches!(
        reply(&moved, 1),
        Err(CommandError::Precondition(_))
    ));
    rig.edit(16, assign(bone));
    assert_eq!(projected(&rig), measured);
    let out = rig.edit(18, edit(tracker, epoch, None));
    assert!(saved(&out).user().mount_positions.is_empty());
    assert_eq!(projected(&rig), None);
}

#[test]
fn game_offsets_follow_the_wearer_and_reject_stale_or_invalid_edits() {
    let mut rig = Rig::new();
    let (epoch, mut offsets) = rig.core.game_offsets();
    let physical = rig.core.skeleton_proportions();
    offsets.enabled = true;
    offsets.arm_percent = 112;
    offsets.elbow_shift = Metres(0.1);
    offsets.knee_shift = Metres(-0.1);
    offsets.chest_shift = Metres(0.1);
    offsets.points_enabled = false;
    offsets.points[3].up = Metres(0.15);
    offsets.points[4].forward = Metres(-0.15);
    let out = rig.edit(0, Command::SetGameOffsets { offsets, epoch });
    assert_eq!(saved(&out).user().game_offsets, offsets);
    assert_eq!(rig.core.skeleton_proportions(), physical);
    let restarted = Rig::restart(&out);
    assert_eq!(restarted.core.game_offsets(), (epoch, offsets));
    assert_eq!(restarted.core.skeleton_proportions(), physical);

    for (at, value, percent, elbow, knee) in [
        (1, f32::NAN, 112, 0.0, 0.0),
        (2, f32::INFINITY, 112, 0.0, 0.0),
        (3, -0.151, 112, 0.0, 0.0),
        (4, 0.0, 79, 0.0, 0.0),
        (5, 0.0, 121, 0.0, 0.0),
        (6, 0.0, 112, -0.101, 0.0),
        (7, 0.0, 112, 0.0, f32::NAN),
    ] {
        let mut invalid = offsets;
        invalid.enabled = false;
        invalid.proportions_enabled = false;
        invalid.arm_percent = percent;
        invalid.points[7].forward = Metres(value);
        invalid.elbow_shift = Metres(elbow);
        invalid.knee_shift = Metres(knee);
        let edit = Command::SetGameOffsets {
            offsets: invalid,
            epoch,
        };
        let out = rig.advance(at, [command(1, edit)]);
        assert!(matches!(reply(&out, 1), Err(CommandError::Precondition(_))));
        assert_eq!(rig.core.game_offsets(), (epoch, offsets));
    }

    rig.core
        .register_user_profile("other".into(), Default::default());
    rig.edit(8, Command::SwitchUserProfile("other".into()));
    let stale = Command::SetGameOffsets { offsets, epoch };
    let out = rig.advance(9, [command(1, stale)]);
    assert_eq!(reply(&out, 1), Err(CommandError::StaleEpoch));
    assert_eq!(rig.core.game_offsets().1, Default::default());
    rig.edit(10, Command::SwitchUserProfile("default".into()));
    assert_eq!(rig.core.game_offsets().1, offsets);
    assert_eq!(rig.core.skeleton_proportions(), physical);
}

#[test]
fn game_avatar_proportions_keep_shared_points_and_general_lengths() {
    let mut rig = Rig::new();
    let (epoch, mut offsets) = rig.core.game_offsets();
    let physical = rig.core.skeleton_proportions();
    offsets.enabled = true;
    offsets.leg_percent = 107;
    offsets.chest_shift = Metres(-0.02);
    rig.edit(0, Command::SetGameOffsets { offsets, epoch });
    let general = offsets.proportions();
    offsets.leg_percent = 100;
    offsets.chest_shift = Metres(0.0);
    offsets.hip_anchor = dangofbt_domain::HipOutputAnchor::Waist;
    offsets.ankle_mode = dangofbt_domain::AnkleOffsetMode::Tracker;
    offsets.points[1].forward = Metres(0.03);
    offsets.points_enabled = false;
    let avatar = |remove| Command::SetAvatarGameOffsets {
        epoch,
        avatar_id: "avtr_a".into(),
        offsets,
        remove,
    };
    let out = rig.edit(1, avatar(false));
    let user = saved(&out).user();
    assert_eq!(user.game_offsets.proportions(), general);
    assert_eq!(user.game_offsets.points, offsets.points);
    assert!(!user.game_offsets.points_enabled);
    let profile = user.game_avatars["avtr_a"];
    assert_eq!(profile.proportions, offsets.proportions());
    assert_eq!(profile.points, None);
    let mut rig = Rig::restart(&out);
    rig.core
        .register_user_profile("other".into(), Default::default());
    rig.edit(2, Command::SwitchUserProfile("other".into()));
    assert!(rig.core.game_avatars().0.is_empty());
    let stale = rig.advance(3, [command(1, avatar(true))]);
    assert_eq!(reply(&stale, 1), Err(CommandError::StaleEpoch));
    rig.edit(4, Command::SwitchUserProfile("default".into()));
    assert_eq!(rig.core.game_avatars().0["avtr_a"], profile);
    let out = rig.edit(
        5,
        Command::SetAvatarGameOffsets {
            epoch: rig.core.game_offsets().0,
            avatar_id: "avtr_a".into(),
            offsets,
            remove: true,
        },
    );
    assert!(saved(&out).user().game_avatars.is_empty());
    assert_eq!(rig.core.game_offsets().1, offsets.with_proportions(general));
    assert_eq!(rig.core.skeleton_proportions(), physical);
}

#[test]
fn game_avatar_points_override_and_revert_without_replacing_shared_points() {
    let mut rig = Rig::new();
    let (epoch, mut shared) = rig.core.game_offsets();
    shared.points[0].up = Metres(0.04);
    rig.edit(
        0,
        Command::SetGameOffsets {
            offsets: shared,
            epoch,
        },
    );

    let mut custom = shared;
    custom.enabled = true;
    custom.proportions_enabled = false;
    custom.foot_anchor = dangofbt_domain::FootOutputAnchor::Instep;
    custom.avatar_points = true;
    custom.points[0].up = Metres(-0.05);
    custom.points[7].forward = Metres(0.12);
    let invalid = Command::SetGameOffsets {
        offsets: custom,
        epoch,
    };
    let out = rig.advance(1, [command(1, invalid)]);
    assert!(matches!(reply(&out, 1), Err(CommandError::Precondition(_))));
    assert_eq!(rig.core.game_offsets().1, shared);

    let avatar = |offsets, remove| Command::SetAvatarGameOffsets {
        epoch,
        avatar_id: "avtr_a".into(),
        offsets,
        remove,
    };
    let out = rig.edit(2, avatar(custom, false));
    let mut rig = Rig::restart(&out);
    shared.enabled = true;
    shared.proportions_enabled = false;
    shared.foot_anchor = custom.foot_anchor;
    assert_eq!(rig.core.game_offsets().1, shared);
    assert_eq!(
        rig.core.game_avatars().0["avtr_a"].points,
        Some(custom.points)
    );

    custom.points_enabled = false;
    rig.edit(3, avatar(custom, false));
    shared.points_enabled = false;
    assert_eq!(rig.core.game_offsets().1, shared);
    rig.edit(4, avatar(shared, false));
    assert_eq!(rig.core.game_avatars().0["avtr_a"].points, None);
    assert_eq!(rig.core.game_offsets().1, shared);

    rig.edit(5, avatar(custom, false));
    let out = rig.edit(6, avatar(custom, true));
    assert!(saved(&out).user().game_avatars.is_empty());
    assert_eq!(saved(&out).user().game_offsets, shared);
}

#[test]
fn game_avatar_names_set_trim_clear_and_validate_epoch() {
    let mut rig = Rig::new();
    let epoch = rig.core.game_offsets().0;
    let out = rig.edit(
        1,
        Command::SetGameAvatarName {
            avatar_id: "avtr_12345678-abcd".into(),
            name: Some("  Main Cat  ".into()),
            epoch,
        },
    );
    assert_eq!(
        saved(&out)
            .user()
            .game_avatar_names
            .get("avtr_12345678-abcd"),
        Some(&"Main Cat".to_owned())
    );
    let mut rig = Rig::restart(&out);
    let stale = rig.advance(
        2,
        [command(
            1,
            Command::SetGameAvatarName {
                avatar_id: "avtr_12345678-abcd".into(),
                name: Some("Other".into()),
                epoch: ProfileEpoch(epoch.0 + 1),
            },
        )],
    );
    assert_eq!(reply(&stale, 1), Err(CommandError::StaleEpoch));
    let out = rig.edit(
        3,
        Command::SetGameAvatarName {
            avatar_id: "avtr_12345678-abcd".into(),
            name: Some("   ".into()),
            epoch,
        },
    );
    assert!(saved(&out).user().game_avatar_names.is_empty());
}

#[test]
fn retry_save_reschedules_the_latest_profile_only_while_undurable() {
    let mut rig = Rig::new();
    let epoch = ProfileEpoch(0);
    let edit = |eye_height_metres| Command::SetUserEyeHeight {
        eye_height_metres,
        epoch,
    };
    let revision = saved(&rig.edit(10, edit(1.78))).revision();
    let outcome = |durable_revision, ok| {
        WorldInput::AsyncCompleted(crate::AsyncOutcome::ConfigSaved {
            durable_revision,
            ok,
        })
    };
    rig.advance(11, [outcome(revision, false)]);
    let latest = saved(&rig.edit(20, edit(1.65))).revision();
    let retry = Command::RetrySave { epoch, revision };
    let out = rig.advance(
        21,
        [
            command(
                1,
                Command::RetrySave {
                    epoch: ProfileEpoch(1),
                    revision,
                },
            ),
            command(
                2,
                Command::RetrySave {
                    epoch,
                    revision: dangofbt_domain::Revision(latest.0 + 1),
                },
            ),
            command(3, retry.clone()),
        ],
    );
    assert_eq!(reply(&out, 1), Err(CommandError::StaleEpoch));
    assert!(matches!(reply(&out, 2), Err(CommandError::Precondition(_))));
    let fresh = saved(&out);
    assert!(fresh.revision() > latest);
    assert_eq!(fresh.user().user_height, 1.65);
    assert_eq!(
        reply(&out, 3),
        Ok(CommandReceipt::Applied {
            accepted_rev: fresh.revision()
        })
    );
    let out = rig.advance(22, [outcome(fresh.revision(), true), command(4, retry)]);
    assert!(matches!(reply(&out, 4), Err(CommandError::Precondition(_))));
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
    );
}

#[test]
fn checklist_clears_the_default_estimate_after_saving_standing_height() {
    let mut rig = Rig::new();
    let hid = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1; 6],
    };
    rig.advance(
        0,
        [
            open(hid, TransportOrigin::HidV3),
            registered(hid, id, None),
            sample(hid, 0, 0.3),
        ],
    );
    let overview = rig.core.project_overview();
    let epoch = overview.profile_epoch;
    let bit = dangofbt_state::ChecklistStep::BodyProportionsUnconfigured.bit();
    assert_eq!(overview.checklist_bits & bit, 0);
    rig.edit(
        1,
        Command::AssignTracker {
            tracker: overview.trackers[0].key,
            epoch,
            bone: Some(Bone::Hip),
        },
    );
    assert_ne!(rig.core.project_overview().checklist_bits & bit, 0);
    rig.edit(
        2,
        Command::SetStandingHeight {
            metres: Some(1.65),
            epoch,
        },
    );
    assert_eq!(rig.core.project_overview().checklist_bits & bit, 0);
}

#[test]
fn saving_measurements_and_rescaling_bones_preserve_custom_ratios() {
    use dangofbt_domain::EyeHeightSource;
    let epoch = ProfileEpoch(0);
    let mut rig = Rig::new();
    rig.edit(
        1,
        Command::SetBoneProportions {
            updates: vec![("UPPER_LEG".into(), 0.477)].into_boxed_slice(),
            reset_to_defaults: false,
            epoch,
        },
    );
    let bones = rig.core.skeleton_proportions();
    let custom_upper_ratio = bones.upper_leg / bones.eye_height().0;
    rig.edit(
        2,
        Command::SaveEyeHeight {
            metres: 1.61,
            epoch,
        },
    );
    let after_eye = rig.core.skeleton_proportions();
    assert!((after_eye.eye_height().0 - 1.61).abs() < 1e-5);
    assert!((after_eye.upper_leg / after_eye.eye_height().0 - custom_upper_ratio).abs() < 1e-4);

    // With Manual eye height, editing standing height records stature without altering skeleton.
    let both = rig.edit(
        3,
        Command::SetStandingHeight {
            metres: Some(1.75),
            epoch,
        },
    );
    let mut rig = Rig::restart(&both);
    assert_eq!(rig.core.skeleton_proportions(), after_eye);

    // Explicit ScaleFromStandingHeight switches back to Estimated and scales proportionally.
    let scaled = rig.edit(
        4,
        Command::ScaleFromStandingHeight {
            metres: 1.75,
            epoch,
        },
    );
    let user = saved(&scaled).user();
    assert!((user.user_height - 1.638).abs() < 1e-5);
    assert_eq!(user.eye_height_source, EyeHeightSource::Estimated);
    assert_eq!(user.standing_height, Some(1.75));
    let after_scale = rig.core.skeleton_proportions();
    assert!((after_scale.eye_height().0 - 1.638).abs() < 1e-5);
    assert!((after_scale.upper_leg / after_scale.eye_height().0 - custom_upper_ratio).abs() < 1e-4);

    // Explicit reset returns to standard proportions at the profile's eye height.
    rig.edit(
        5,
        Command::SetBoneProportions {
            updates: Box::new([]),
            reset_to_defaults: true,
            epoch,
        },
    );
    assert!((rig.core.skeleton_proportions().eye_height().0 - 1.638).abs() < 1e-5);

    // Macro proportions conserve eye height atomically in the live solver.
    let before_macro = rig.core.skeleton_proportions();
    let target_hip =
        before_macro.upper_leg + before_macro.lower_leg + before_macro.foot_distance + 0.03;
    rig.edit(
        6,
        Command::SetMacroProportions {
            hip_height_metres: Some(target_hip),
            knee_height_metres: None,
            epoch,
        },
    );
    let after_macro = rig.core.skeleton_proportions();
    assert!((after_macro.eye_height().0 - before_macro.eye_height().0).abs() < 1e-5);
    assert!(
        (after_macro.upper_leg + after_macro.lower_leg + after_macro.foot_distance - target_hip)
            .abs()
            < 1e-5
    );

    // Stale profile epoch rejects SetMacroProportions and ScaleToEyeHeight without mutating state.
    let stale = rig.advance(
        7,
        [
            command(
                70,
                Command::SetMacroProportions {
                    hip_height_metres: Some(target_hip - 0.05),
                    knee_height_metres: None,
                    epoch: ProfileEpoch(99),
                },
            ),
            command(
                71,
                Command::ScaleToEyeHeight {
                    epoch: ProfileEpoch(99),
                },
            ),
        ],
    );
    assert_eq!(reply(&stale, 70), Err(CommandError::StaleEpoch));
    assert_eq!(reply(&stale, 71), Err(CommandError::StaleEpoch));
    assert_eq!(rig.core.skeleton_proportions(), after_macro);

    let diverged = rig.edit(
        8,
        Command::SetBoneProportions {
            updates: vec![("NECK".into(), 0.16)].into_boxed_slice(),
            reset_to_defaults: false,
            epoch,
        },
    );
    let diverged_user = saved(&diverged).user();
    assert_eq!(diverged_user.standing_height, None);
    let diverged_eye = rig.core.skeleton_proportions().eye_height().0;
    assert!((diverged_eye - 1.638).abs() > 0.04);
    assert!(
        (diverged_user.standing_height_or_estimate()
            - diverged_eye / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO)
            .abs()
            < 1e-5
    );
    let aligned = rig.edit(9, Command::ScaleToEyeHeight { epoch });
    assert_eq!(
        saved(&aligned).user().eye_height_source,
        EyeHeightSource::Estimated
    );
    assert!((rig.core.skeleton_proportions().eye_height().0 - 1.638).abs() < 1e-5);

    rig.edit(
        10,
        Command::SetStandingHeight {
            metres: Some(1.75),
            epoch,
        },
    );
    let arm_only = rig.edit(
        11,
        Command::SetBoneProportions {
            updates: vec![("UPPER_ARM".into(), 0.34)].into_boxed_slice(),
            reset_to_defaults: false,
            epoch,
        },
    );
    assert_eq!(saved(&arm_only).user().standing_height, Some(1.75));
}

#[test]
fn height_and_measurement_edits_update_saved_and_solved_geometry() {
    let mut rig = Rig::new();
    let epoch = ProfileEpoch(0);
    let height = 1.78;
    let out = rig.edit(
        100,
        Command::SetUserEyeHeight {
            eye_height_metres: height,
            epoch,
        },
    );
    assert_eq!(saved(&out).user().user_height, height);
    let defaults = SkeletonProportions::for_eye_height(Metres(height));
    let span = |out: &Collect, bone: Bone| {
        let pose = out.poses.last().unwrap().bones[bone.index()];
        pose.head.distance(pose.tail)
    };
    assert!((span(&out, Bone::Neck) - defaults.neck).abs() < 1e-5);
    let out = rig.edit(
        200,
        Command::SetBoneProportions {
            updates: Box::new([("UPPER_ARM".into(), 0.36)]),
            reset_to_defaults: false,
            epoch,
        },
    );
    assert_eq!(saved(&out).user().proportions["UPPER_ARM"], 0.36);
    assert!((span(&out, Bone::LeftUpperArm) - 0.36).abs() < 1e-5);
    let out = rig.edit(
        300,
        Command::SetBoneProportions {
            updates: Box::new([]),
            reset_to_defaults: true,
            epoch,
        },
    );
    assert!((span(&out, Bone::LeftUpperArm) - defaults.upper_arm).abs() < 1e-5);
}

#[test]
fn late_profile_edits_cannot_overwrite_a_newly_selected_profile() {
    let mut rig = Rig::new();
    let epoch = rig.core.project_overview().profile_epoch;
    rig.core
        .register_settings_profile("other".into(), SettingsProfile::default());
    rig.advance(
        0,
        [command(1, Command::SwitchSettingsProfile("other".into()))],
    );
    let accepted = rig.core.project_overview().accepted_revision;
    let edits = [
        Command::SetBoneRouting {
            bones: Box::new([Bone::RightHand]),
            output: RoutingOutput::Driver,
            enabled: true,
            epoch,
        },
        Command::SetVmcVrmJson {
            vrm_json: Some("{}".into()),
            epoch,
        },
        Command::SetUserEyeHeight {
            eye_height_metres: 1.7,
            epoch,
        },
        Command::SetBoneProportions {
            updates: Box::new([("HIP".into(), 0.12)]),
            reset_to_defaults: false,
            epoch,
        },
        Command::CalibrateArmProportionsFromControllers { epoch },
    ];
    let out = rig.advance(
        2,
        edits
            .into_iter()
            .enumerate()
            .map(|(i, edit)| command(i as u64 + 2, edit)),
    );
    for ticket in 2..=6 {
        assert_eq!(reply(&out, ticket), Err(CommandError::StaleEpoch));
    }
    assert_eq!(rig.core.project_overview().accepted_revision, accepted);
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
    );
}

fn driver_tracker(ch: LiveChannel, name: &str, bone: Bone) -> WorldInput {
    registered(
        ch,
        HardwareTrackerId::Driver {
            hardware_id: name.into(),
        },
        Some(bone),
    )
}

fn positioned(
    ch: LiveChannel,
    at: u64,
    height: f32,
    rotation: Rotation<WorldSpace, WorldSpace>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel: ch,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            position: Some(Point::new(0.0, height, 0.0)),
            rotation: Some(RawRotation::from_wire_xyzw(rotation.xyzw())),
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

#[test]
fn driver_head_rewind_holds_the_body_until_the_next_fresh_pose() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let mut headset = driver_tracker(head, "HMD", Bone::Head);
    if let WorldInput::Ingress(IngressEvent::TrackerRegistered { meta, .. }) = &mut headset {
        meta.reliable_reference = true;
        meta.intended_bone_offset = Some([0.0, 0.0, 0.1]);
    }
    let old = Rotation::from_euler_yxz(0.0, 0.07, 0.0);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            headset,
            positioned(head, 0, 1.70, old),
        ],
    );
    for at in (2..=98).step_by(2) {
        rig.advance(at, [positioned(head, at, 1.714, Rotation::IDENTITY)]);
    }
    let current = rig.advance(100, [positioned(head, 100, 1.714, Rotation::IDENTITY)]);
    for at in [102, 104] {
        let held = rig.advance(at, [positioned(head, at, 1.7005, old)]);
        for bone in [Bone::Head, Bone::Hip, Bone::LeftFoot] {
            let before = current.poses.last().unwrap().bones[bone.index()];
            let after = held.poses.last().unwrap().bones[bone.index()];
            assert!(
                before.head.distance(after.head) < 0.0001,
                "{bone:?} at {at}"
            );
            assert!(
                before.tail.distance(after.tail) < 0.0001,
                "{bone:?} at {at}"
            );
        }
    }

    let measured = rig.core.project_overview().trackers[0].position_m.unwrap()[1];
    assert!((measured - 1.7005).abs() < 0.0001);

    let mut observe = |at, height, rotation| {
        let out = rig.advance(at, [positioned(head, at, height, rotation)]);
        out.poses.last().unwrap().head_position.unwrap().0[1]
    };
    let fresh = observe(106, 1.74, old);
    assert!(fresh > 1.714);
    let turned = Rotation::from_euler_yxz(0.0, 0.081, 0.0);
    assert!(observe(108, 1.70, turned) < fresh);
    for at in (110..=250).step_by(2) {
        observe(at, 1.714, Rotation::IDENTITY);
    }
    assert!((observe(252, 1.74, old) - 1.714).abs() < 0.0001);
    assert!(observe(258, 1.74, old) > 1.714);
}

#[test]
fn driver_head_rewind_holds_across_multi_poll_and_short_age_stale_buffers() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let mut headset = driver_tracker(head, "HMD", Bone::Head);
    if let WorldInput::Ingress(IngressEvent::TrackerRegistered { meta, .. }) = &mut headset {
        meta.reliable_reference = true;
        meta.intended_bone_offset = Some([0.0, 0.0, 0.1]);
    }
    let rot = Rotation::IDENTITY;
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            headset,
            positioned(head, 0, 1.70, rot),
        ],
    );
    // Smooth upward motion at 0.5 m/s (1 mm / 2 ms) for 60 ms.
    for at in (2..=60).step_by(2) {
        let y = 1.70 + 0.0005 * at as f32;
        rig.advance(at, [positioned(head, at, y, rot)]);
    }
    let peak_y = rig
        .advance(62, [positioned(head, 62, 1.731, rot)])
        .poses
        .last()
        .unwrap()
        .head_position
        .unwrap()
        .0[1];

    // Stale buffer rewinds 24 ms back (< 40 ms old, 12 mm jump) and holds for 18 ms (> 6 ms).
    // Moving head coasts smoothly forward with damped pre-rewind velocity instead of
    // dropping backward or freezing dead and lurching on exit.
    let mut prev_y = peak_y;
    for at in (64..=80).step_by(2) {
        let stale_y = 1.70 + 0.0005 * (at - 24) as f32;
        let held_y = rig
            .advance(at, [positioned(head, at, stale_y, rot)])
            .poses
            .last()
            .unwrap()
            .head_position
            .unwrap()
            .0[1];
        assert!(
            held_y >= prev_y - 1e-4 && held_y <= prev_y + 0.0012,
            "multi-poll short-age rewind did not coast smoothly at {at} ms: held={held_y:.5} vs prev={prev_y:.5}"
        );
        prev_y = held_y;
    }
    assert!(
        prev_y > peak_y + 0.004 && prev_y < peak_y + 0.010,
        "18 ms moving rewind coast outside expected damped range: end={prev_y:.5} vs peak={peak_y:.5}"
    );

    // Fresh forward pose past the rewind resumes cleanly with a small residual step.
    let resumed_y = rig
        .advance(82, [positioned(head, 82, 1.741, rot)])
        .poses
        .last()
        .unwrap()
        .head_position
        .unwrap()
        .0[1];
    assert!(
        resumed_y > prev_y + 0.0005 && resumed_y - prev_y < 0.005,
        "fresh pose after multi-poll rewind did not resume smoothly: resumed={resumed_y:.5} vs coast_end={prev_y:.5}"
    );
}

#[test]
fn driver_head_rewind_corroborated_by_companion_controller_extends_wireless_window() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let left_hand = channel(1, 1);
    let mut headset = driver_tracker(head, "HMD", Bone::Head);
    if let WorldInput::Ingress(IngressEvent::TrackerRegistered { meta, .. }) = &mut headset {
        meta.reliable_reference = true;
    }
    let old_head_rot = Rotation::from_euler_yxz(0.0, 0.05, 0.0);
    let near_old_head_rot = Rotation::from_euler_yxz(0.0, 0.05 + 1.0_f32.to_radians(), 0.0);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            headset,
            driver_tracker(left_hand, "controller-left", Bone::LeftHand),
            positioned(head, 0, 1.60, old_head_rot),
            positioned(left_hand, 0, 0.90, Rotation::IDENTITY),
        ],
    );
    // Hold at a new pose for 180 ms (> standalone 150 ms history cutoff) so both devices
    // are stationary at their current poses while t=0 remains in the 500 ms history ring.
    for at in (2..=178).step_by(2) {
        rig.advance(
            at,
            [
                positioned(head, at, 1.64, Rotation::IDENTITY),
                positioned(left_hand, at, 0.94, Rotation::IDENTITY),
            ],
        );
    }
    let before_y = rig
        .advance(
            180,
            [
                positioned(head, 180, 1.64, Rotation::IDENTITY),
                positioned(left_hand, 180, 0.94, Rotation::IDENTITY),
            ],
        )
        .poses
        .last()
        .unwrap()
        .head_position
        .unwrap()
        .0[1];

    // Companion controller rewinds back to t=0 (40 mm jump onto history) at 182 ms;
    // on the next poll (184 ms), Head jumps back to t=0's pose (age=184 ms > 150 ms,
    // rot diff=1.0 deg > 0.5 deg) and is rejected via multi-device corroboration.
    rig.advance(
        182,
        [
            positioned(head, 182, 1.64, Rotation::IDENTITY),
            positioned(left_hand, 182, 0.90, Rotation::IDENTITY),
        ],
    );
    let held_y = rig
        .advance(
            184,
            [
                positioned(head, 184, 1.60, near_old_head_rot),
                positioned(left_hand, 184, 0.90, Rotation::IDENTITY),
            ],
        )
        .poses
        .last()
        .unwrap()
        .head_position
        .unwrap()
        .0[1];
    assert!(
        (held_y - before_y).abs() < 0.0002,
        "corroborated 184 ms / 1.0 deg lockstep rewind leaked: held={held_y:.5} vs before={before_y:.5}"
    );
}

#[test]
fn only_inferred_floor_follows_edits_profile_switches_and_full_resets_across_restart() {
    let hip = channel(2, 0);
    let head = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1, 3, 5, 7, 9, 11],
    };
    let mut devices = dangofbt_state::DevicesConfig::default();
    devices.set_assignment(&id, Some(Bone::Hip));
    let snapshot = PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        SettingsProfile::from_json(r#"{"driverConfig":{"keepOutputOnExit":true}}"#).unwrap(),
        Default::default(),
        devices,
    );
    let start = || Rig {
        core: TrackingCore::with_snapshot(
            SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
            &snapshot,
        ),
        ring: AdmissionRing::new(32, 4),
    };
    let connect = || {
        [
            open(hip, TransportOrigin::HidLegacy),
            registered(hip, id.clone(), None),
        ]
    };
    let mut rig = start();
    rig.advance(0, connect());
    rig.advance(
        10,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            positioned(head, 10, 1.72, Rotation::IDENTITY),
            sample(hip, 10, 0.0),
            command(1, Command::Reset(ResetKind::Full)),
        ],
    );
    let revision = rig.core.session_handoff_revision();
    let out = rig.edit(
        20,
        Command::SetBoneProportions {
            updates: Box::new([("NECK".into(), 0.16)]),
            reset_to_defaults: false,
            epoch: ProfileEpoch(0),
        },
    );
    let eye = saved(&out).user().skeleton_proportions().eye_height().0;
    assert!((rig.core.floor_level().0 + eye - 1.72).abs() < 1e-5);
    assert!(rig.core.session_handoff_revision() > revision);
    let inferred_floor = rig.core.export_session_handoff(100).unwrap();
    assert_eq!(inferred_floor.floor_eye_height_m, Some(eye));
    assert_eq!(inferred_floor.floor_level_m, Some(rig.core.floor_level().0));

    let hand = channel(1, 1);
    rig.advance(
        32,
        [
            driver_tracker(hand, "controller-left", Bone::LeftHand),
            command(43, Command::StartHeightCalibration),
        ],
    );
    let down = Rotation::from_two_vectors(Vector::Z.scale(-1.0), Vector::Y.scale(-1.0));
    for at in (48..=352).step_by(16) {
        rig.advance(
            at,
            [positioned(hand, at, -0.02, down), sample(hip, at, 0.0)],
        );
    }
    for at in (3360..=4368).step_by(16) {
        rig.advance(
            at,
            [
                positioned(head, at, 1.68, Rotation::IDENTITY),
                sample(hip, at, 0.0),
            ],
        );
    }
    let measured_floor = rig.core.export_session_handoff(4400).unwrap();
    assert_eq!(measured_floor.floor_level_m, Some(-0.02));
    assert_eq!(measured_floor.floor_eye_height_m, None);

    for (inferred, handoff) in [(true, inferred_floor), (false, measured_floor)] {
        let decoded = crate::SessionHandoff::from_json(&handoff.to_json()).unwrap();
        let mut restarted = start();
        restarted.core.install_pending_handoff(decoded, ms(0));
        restarted.edit(
            1,
            Command::SetUserEyeHeight {
                eye_height_metres: 1.63,
                epoch: ProfileEpoch(0),
            },
        );
        assert_eq!(restarted.core.floor_level(), Metres(0.0));
        restarted.advance(10, connect());
        let expected = |height: f32| if inferred { 1.72 - height } else { -0.02 };
        assert!((restarted.core.floor_level().0 - expected(1.63)).abs() < 1e-5);
        let mut other = dangofbt_state::UserProfile::default();
        other.set_user_height(1.80).unwrap();
        restarted.core.register_user_profile("other".into(), other);
        restarted.advance(
            20,
            [command(10, Command::SwitchUserProfile("other".into()))],
        );
        assert!((restarted.core.floor_level().0 - expected(1.80)).abs() < 1e-5);
        restarted.advance(
            30,
            [
                open(head, TransportOrigin::Driver),
                driver_tracker(head, "HMD", Bone::Head),
                positioned(head, 30, 1.84, Rotation::IDENTITY),
                sample(hip, 30, 0.0),
                command(11, Command::Reset(ResetKind::Full)),
            ],
        );
        let after_reset = if inferred { 0.04 } else { -0.02 };
        assert!((restarted.core.floor_level().0 - after_reset).abs() < 1e-5);
        let exported = restarted.core.export_session_handoff(200).unwrap();
        assert_eq!(exported.floor_level_m, Some(restarted.core.floor_level().0));
        assert_eq!(exported.floor_eye_height_m.is_some(), inferred);
    }
}

#[test]
fn paused_height_keeps_the_floor_and_requires_a_fresh_head_dwell() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(hand, "controller-left", Bone::LeftHand),
            command(1, Command::StartHeightCalibration),
        ],
    );
    for t in (16..=320).step_by(16) {
        rig.advance(t, [positioned(hand, t, 0.05, Rotation::IDENTITY)]);
    }
    let pause = |paused| Command::SetCalibrationPaused {
        paused,
        epoch: ProfileEpoch(0),
        target: CalibrationTarget::Height,
    };
    let bad = rig.advance(
        330,
        [
            command(
                2,
                Command::SetCalibrationPaused {
                    paused: true,
                    epoch: ProfileEpoch(1),
                    target: CalibrationTarget::Height,
                },
            ),
            command(
                3,
                Command::SetCalibrationPaused {
                    paused: true,
                    epoch: ProfileEpoch(0),
                    target: CalibrationTarget::Guided(0),
                },
            ),
        ],
    );
    assert_eq!(reply(&bad, 2), Err(CommandError::StaleEpoch));
    assert!(matches!(reply(&bad, 3), Err(CommandError::Precondition(_))));
    assert!(!rig.core.calibration_status().measurement_paused);
    rig.advance(400, [command(4, pause(true))]);
    let out = rig.advance(
        40_400,
        [
            positioned(head, 40_400, 1.4, Rotation::IDENTITY),
            command(5, pause(true)),
        ],
    );
    assert!(matches!(
        reply(&out, 5),
        Ok(CommandReceipt::Unchanged { .. })
    ));
    assert!(rig.core.calibration_status().measurement_paused);
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise
    );
    rig.advance(
        41_400,
        [
            command(6, pause(false)),
            positioned(head, 41_400, 1.72, Rotation::IDENTITY),
        ],
    );
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise
    );
    for t in (44_336..=44_976).step_by(16) {
        rig.advance(t, [positioned(head, t, 1.72, Rotation::IDENTITY)]);
    }
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::RecordingHeight
    );
    rig.advance(44_977, [command(7, pause(true))]);
    rig.advance(45_009, [command(8, pause(false))]);
    for t in (45_024..46_032).step_by(16) {
        rig.advance(t, [positioned(head, t, 1.72, Rotation::IDENTITY)]);
    }
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::RecordingHeight
    );
    let out = rig.advance(46_032, [positioned(head, 46_032, 1.72, Rotation::IDENTITY)]);
    assert!((saved(&out).user().user_height - 1.72).abs() < 1e-5);
    let out = rig.advance(46_040, [command(9, pause(true))]);
    assert!(matches!(reply(&out, 9), Err(CommandError::Precondition(_))));
}

#[test]
fn paused_height_is_discarded_on_cancel_and_profile_switch() {
    let mut rig = Rig::new();
    rig.core
        .register_settings_profile("other".into(), SettingsProfile::default());
    for (at, stop) in [
        (0, Command::CancelHeightCalibration),
        (10, Command::SwitchSettingsProfile("other".into())),
    ] {
        rig.advance(
            at,
            [
                command(1, Command::StartHeightCalibration),
                command(
                    2,
                    Command::SetCalibrationPaused {
                        paused: true,
                        epoch: ProfileEpoch(0),
                        target: CalibrationTarget::Height,
                    },
                ),
            ],
        );
        assert!(rig.core.calibration_status().measurement_paused);
        rig.advance(at + 1, [command(3, stop)]);
        let status = rig.core.calibration_status();
        assert!(!status.measurement_paused);
        assert_eq!(status.height_status, HeightCalibrationStatus::None);
    }
}

#[test]
fn height_status_tracks_cancel_and_a_fresh_measurement_from_floor_to_headset() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(hand, "controller-left", Bone::LeftHand),
            command(1, Command::StartHeightCalibration),
        ],
    );
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::RecordingFloor
    );
    rig.advance(1, [command(2, Command::CancelHeightCalibration)]);
    let status = rig.core.calibration_status();
    assert_eq!(status.height_status, HeightCalibrationStatus::None);
    assert_eq!(status.height_result_metres, None);
    let epoch = ProfileEpoch(0);
    rig.edit(
        2,
        Command::SetStandingHeight {
            metres: Some(1.75),
            epoch,
        },
    );
    rig.edit(
        3,
        Command::SetBoneProportions {
            updates: vec![("UPPER_LEG".into(), 0.477)].into_boxed_slice(),
            reset_to_defaults: false,
            epoch,
        },
    );
    let before = rig.core.skeleton_proportions();
    let before_upper_ratio = before.upper_leg / before.eye_height().0;
    let handoff_rev_before = rig.core.session_handoff_revision();
    rig.advance(4, [command(3, Command::StartEyeMeasurement)]);
    let down = Rotation::from_two_vectors(Vector::Z.scale(-1.0), Vector::Y.scale(-1.0));
    for at in (16..=320).step_by(16) {
        rig.advance(at, [positioned(hand, at, 0.05, down)]);
    }
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise
    );
    let edit = Command::SetUserEyeHeight {
        eye_height_metres: 1.58,
        epoch: ProfileEpoch(0),
    };
    let blocked = rig.advance(
        321,
        [
            command(4, Command::Reset(ResetKind::Full)),
            command(5, Command::Reset(ResetKind::MountingStep)),
            command(6, edit.clone()),
            command(
                7,
                Command::SetMacroProportions {
                    hip_height_metres: Some(0.90),
                    knee_height_metres: None,
                    epoch: ProfileEpoch(0),
                },
            ),
            command(
                8,
                Command::ScaleToEyeHeight {
                    epoch: ProfileEpoch(0),
                },
            ),
        ],
    );
    for ticket in 4..=8 {
        assert_eq!(reply(&blocked, ticket), Err(CommandError::Busy));
    }
    for at in (3328..4336).step_by(16) {
        rig.advance(at, [positioned(head, at, 1.61, Rotation::IDENTITY)]);
    }
    let out = rig.advance(4336, [positioned(head, 4336, 1.61, Rotation::IDENTITY)]);
    let user = saved(&out).user();
    assert!((user.user_height - 1.61).abs() < 1e-5);
    assert_eq!(user.standing_height, None);
    assert!(
        (user.standing_height_or_estimate()
            - 1.61 / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO)
            .abs()
            < 1e-5
    );
    assert_eq!(
        user.eye_height_source,
        dangofbt_domain::EyeHeightSource::Measured
    );
    let measured_props = rig.core.skeleton_proportions();
    assert!((measured_props.eye_height().0 - 1.61).abs() < 1e-5);
    assert!(
        (measured_props.upper_leg / measured_props.eye_height().0 - before_upper_ratio).abs()
            < 1e-4
    );
    let ref_standing = rig.edit(
        4350,
        Command::SetStandingHeight {
            metres: Some(1.75),
            epoch,
        },
    );
    assert_eq!(saved(&ref_standing).user().standing_height, Some(1.75));
    assert!((saved(&ref_standing).user().user_height - 1.61).abs() < 1e-5);
    assert_eq!(
        saved(&ref_standing).user().eye_height_source,
        dangofbt_domain::EyeHeightSource::Measured
    );
    let status = rig.core.calibration_status();
    assert_eq!(status.height_status, HeightCalibrationStatus::Done);
    assert!((status.height_result_metres.unwrap() - 1.61).abs() < 1e-5);
    let measured_floor = rig.core.floor_level();
    assert!(rig.core.session_handoff_revision() > handoff_rev_before);
    let out = rig.edit(4400, edit);
    assert_eq!(saved(&out).user().user_height, 1.58);
    assert_eq!(rig.core.floor_level(), measured_floor);
    let status = rig.core.calibration_status();
    assert_eq!(status.height_status, HeightCalibrationStatus::None);
    assert_eq!(status.height_result_metres, None);
}

#[test]
fn height_uses_fresh_raw_controller_samples_before_wrist_offset_and_saves_head_height() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let hand = channel(1, 1);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(hand, "controller-right", Bone::RightHand),
        ],
    );
    let overview = rig.core.project_overview();
    let controller = overview
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::RightHand))
        .unwrap();
    rig.edit(
        1,
        Command::SetTrackerBoneOffset {
            tracker: controller.key,
            epoch: overview.profile_epoch,
            bone: Bone::RightHand,
            offset: [0.0, 0.10, 0.0],
        },
    );
    rig.advance(2, [command(5, Command::StartHeightCalibration)]);
    let tilted = Rotation::from_euler_yxz(0.4, 0.0, 0.0);
    for at in (320..=624).step_by(16) {
        rig.advance(at, [positioned(hand, at - 300, 0.13, tilted)]);
    }
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::RecordingFloor
    );
    let hand_frame = Rotation::from_axis_angle(Vector::X, 50.6_f32.to_radians());
    let controller = |at, device: Rotation<WorldSpace, WorldSpace>| {
        let mut event = positioned(hand, at, 0.13, device);
        if let WorldInput::Ingress(IngressEvent::Sample { sample, .. }) = &mut event {
            sample.rotation =
                Some(RawRotation::from_driver_xyzw(device.xyzw(), hand_frame).unwrap());
        }
        event
    };
    let tip_up = Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
    rig.advance(640, [controller(640, tip_up)]);
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForControllerPitch
    );
    for at in (656..=960).step_by(16) {
        rig.advance(at, [controller(at, tilted)]);
    }
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise
    );
    for at in (3960..4968).step_by(16) {
        rig.advance(at, [positioned(head, at, 1.72, Rotation::IDENTITY)]);
    }
    let out = rig.advance(4968, [positioned(head, 4968, 1.72, Rotation::IDENTITY)]);
    assert_eq!(
        rig.core.calibration_status().height_status,
        HeightCalibrationStatus::Done
    );
    assert_eq!(rig.core.floor_level(), Metres(0.0));
    assert!((saved(&out).user().user_height - 1.72).abs() < 1e-5);
}

#[test]
fn step_mounting_can_be_cancelled_during_the_wait_for_movement() {
    let mut rig = Rig::new();
    let head = channel(1, 0);
    let chest = channel(2, 0);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            open(chest, TransportOrigin::Udp),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(chest, "imu-chest", Bone::UpperChest),
            sample(chest, 0, 0.0),
            positioned(head, 0, 1.7, Rotation::IDENTITY),
        ],
    );
    let chest_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| {
            row.identity
                == TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "imu-chest".into(),
                })
        })
        .unwrap()
        .key;
    rig.advance(
        1,
        [
            command(
                10,
                Command::AssignTracker {
                    tracker: chest_key,
                    bone: Some(Bone::UpperChest),
                    epoch: ProfileEpoch(0),
                },
            ),
            command(1, Command::Reset(ResetKind::Full)),
        ],
    );
    assert!(rig.core.calibration_status().mounting_available);
    rig.advance(2, [command(2, Command::Reset(ResetKind::MountingStep))]);
    let status = rig.core.calibration_status();
    assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Running);
    assert_eq!(
        status.step_mounting_status,
        StepMountingStatus::WaitingForMovement
    );
    let blocked = rig.advance(3, [command(4, Command::StartHeightCalibration)]);
    assert_eq!(reply(&blocked, 4), Err(CommandError::Busy));
    rig.advance(4, [command(3, Command::CancelStepMounting)]);
    let status = rig.core.calibration_status();
    assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Canceled);
    assert_eq!(status.step_mounting_status, StepMountingStatus::None);
}

#[test]
fn reset_feedback_sequence_tracks_full_yaw_and_mounting_completions() {
    use dangofbt_state::{ResetFeedbackEvent, ResetFeedbackKind};

    let mut rig = Rig::new();
    let head = channel(1, 0);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            positioned(head, 0, 1.7, Rotation::IDENTITY),
        ],
    );
    assert_eq!(rig.core.project_overview().last_reset, None);

    // Yaw reset before a full reset is rejected and emits no completion event.
    let rejected = rig.advance(1, [command(1, Command::Reset(ResetKind::Yaw))]);
    assert!(matches!(
        reply(&rejected, 1),
        Err(CommandError::Precondition(_))
    ));
    assert_eq!(rig.core.project_overview().last_reset, None);

    let full = rig.advance(2, [command(2, Command::Reset(ResetKind::Full))]);
    assert!(matches!(
        reply(&full, 2),
        Ok(CommandReceipt::Applied { .. })
    ));
    assert_eq!(
        rig.core.project_overview().last_reset,
        Some(ResetFeedbackEvent {
            seq: 1,
            kind: ResetFeedbackKind::Full,
        })
    );

    let yaw = rig.advance(3, [command(3, Command::Reset(ResetKind::Yaw))]);
    assert!(matches!(reply(&yaw, 3), Ok(CommandReceipt::Applied { .. })));
    assert_eq!(
        rig.core.project_overview().last_reset,
        Some(ResetFeedbackEvent {
            seq: 2,
            kind: ResetFeedbackKind::Yaw,
        })
    );

    let mounting = rig.advance(
        4,
        [command(
            4,
            Command::Reset(ResetKind::MountingPose { parts: None }),
        )],
    );
    assert!(matches!(
        reply(&mounting, 4),
        Ok(CommandReceipt::Applied { .. })
    ));
    assert_eq!(
        rig.core.project_overview().last_reset,
        Some(ResetFeedbackEvent {
            seq: 3,
            kind: ResetFeedbackKind::Mounting,
        })
    );
}

fn positioned_xyz(
    ch: LiveChannel,
    at: u64,
    pos: [f32; 3],
    rotation: Rotation<WorldSpace, WorldSpace>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel: ch,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            position: Some(Point::new(pos[0], pos[1], pos[2])),
            rotation: Some(RawRotation::from_wire_xyzw(rotation.xyzw())),
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

#[test]
fn calibrate_arm_proportions_from_controllers_measures_reach_preserves_ratio_and_checks_preconditions()
 {
    let mut rig = Rig::new();
    let epoch = ProfileEpoch(0);
    let head = channel(1, 0);
    let left_ctrl = channel(1, 1);
    let right_ctrl = channel(1, 2);

    assert!(!rig.core.calibration_status().arm_from_controllers_available);

    // Without headset or controllers, command fails with precondition.
    let no_hmd = rig.advance(
        1,
        [command(
            1,
            Command::CalibrateArmProportionsFromControllers { epoch },
        )],
    );
    assert!(matches!(
        reply(&no_hmd, 1),
        Err(CommandError::Precondition(_))
    ));

    // Register HMD and feed position; still unavailable without an active wrist controller.
    rig.advance(
        2,
        [
            open(head, TransportOrigin::Driver),
            open(left_ctrl, TransportOrigin::Driver),
            open(right_ctrl, TransportOrigin::Driver),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(left_ctrl, "controller-left", Bone::LeftHand),
            driver_tracker(right_ctrl, "controller-right", Bone::RightHand),
        ],
    );
    assert!(!rig.core.calibration_status().arm_from_controllers_available);
    let rev_before_head = rig.core.calibration_status_revision();
    rig.advance(
        4,
        [positioned_xyz(
            head,
            4,
            [0.0, 1.70, 0.0],
            Rotation::IDENTITY,
        )],
    );
    assert_ne!(rig.core.calibration_status_revision(), rev_before_head);
    assert!(!rig.core.calibration_status().arm_from_controllers_available);

    // Fix the shoulder pivots and a 60/40 arm ratio independently of profile defaults.
    rig.edit(
        6,
        Command::SetBoneProportions {
            updates: Box::new([
                ("NECK".into(), 0.10),
                ("SHOULDERS_DISTANCE".into(), 0.05),
                ("SHOULDERS_WIDTH".into(), 0.35),
                ("UPPER_ARM".into(), 0.30),
                ("LOWER_ARM".into(), 0.20),
            ]),
            reset_to_defaults: false,
            epoch,
        },
    );

    // Single active left controller extended 0.640 m laterally along -X:
    let rev_before_ctrl = rig.core.calibration_status_revision();
    rig.advance(
        8,
        [positioned_xyz(
            left_ctrl,
            8,
            [-0.175 - 0.640, 1.55, 0.0],
            Rotation::IDENTITY,
        )],
    );
    assert_ne!(rig.core.calibration_status_revision(), rev_before_ctrl);
    assert!(rig.core.calibration_status().arm_from_controllers_available);

    let single_out = rig.edit(
        10,
        Command::CalibrateArmProportionsFromControllers { epoch },
    );
    let user_single = saved(&single_out).user();
    assert!((user_single.proportions["UPPER_ARM"] - 0.384).abs() < 1e-4);
    assert!((user_single.proportions["LOWER_ARM"] - 0.256).abs() < 1e-4);

    // Now activate right controller at an asymmetric distance (0.32 m vs 0.64 m) -> rejected.
    rig.advance(
        12,
        [positioned_xyz(
            right_ctrl,
            12,
            [0.175 + 0.320, 1.55, 0.0],
            Rotation::IDENTITY,
        )],
    );
    let asym = rig.advance(
        14,
        [command(
            99,
            Command::CalibrateArmProportionsFromControllers { epoch },
        )],
    );
    assert!(matches!(
        reply(&asym, 99),
        Err(CommandError::Precondition(_))
    ));

    // Extend both controllers symmetrically (0.610 m left, 0.630 m right -> average 0.620 m).
    rig.advance(
        16,
        [
            positioned_xyz(
                left_ctrl,
                16,
                [-0.175 - 0.610, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
            positioned_xyz(
                right_ctrl,
                16,
                [0.175 + 0.630, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
        ],
    );
    let bilateral_out = rig.edit(
        18,
        Command::CalibrateArmProportionsFromControllers { epoch },
    );
    let user_bi = saved(&bilateral_out).user();
    assert!((user_bi.proportions["UPPER_ARM"] - 0.372).abs() < 1e-4);
    assert!((user_bi.proportions["LOWER_ARM"] - 0.248).abs() < 1e-4);
    assert!(
        (user_bi.proportions["UPPER_ARM"] + user_bi.proportions["LOWER_ARM"] - 0.620).abs() < 1e-4
    );

    // Timed-out or sleeping HMD must disable arm measurement and reject stale cached desk position.
    let rev_before_timeout = rig.core.calibration_status_revision();
    rig.advance(
        20,
        [WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: head,
            status: dangofbt_domain::TrackerStatus::Active(dangofbt_domain::ActiveStatus::TimedOut),
            completed_rest_calibration: None,
        })],
    );
    assert_ne!(rig.core.calibration_status_revision(), rev_before_timeout);
    assert!(!rig.core.calibration_status().arm_from_controllers_available);
    let stale_hmd = rig.advance(
        22,
        [command(
            101,
            Command::CalibrateArmProportionsFromControllers { epoch },
        )],
    );
    assert!(matches!(
        reply(&stale_hmd, 101),
        Err(CommandError::Precondition(_))
    ));
}

#[test]
fn calibrate_arm_proportions_from_controllers_ignores_misaligned_torso_imu_yaw_and_rejects_crossed_hands()
 {
    let mut rig = Rig::new();
    let epoch = ProfileEpoch(0);
    let head = channel(1, 0);
    let left_ctrl = channel(1, 1);
    let right_ctrl = channel(1, 2);
    let chest_imu = channel(2, 0);
    let hip_imu = channel(2, 1);
    let neck_imu = channel(2, 2);

    // Connect optical HMD + controllers facing -Z (`IDENTITY`), while wearable UpperChest, Hip,
    // and Neck IMUs are rotated 180 deg in yaw (simulating pre-Full-Reset or drifted torso IMUs).
    let yaw_180 =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, std::f32::consts::PI, 0.0);
    rig.advance(
        2,
        [
            open(head, TransportOrigin::Driver),
            open(left_ctrl, TransportOrigin::Driver),
            open(right_ctrl, TransportOrigin::Driver),
            open(chest_imu, TransportOrigin::Udp),
            open(hip_imu, TransportOrigin::Udp),
            open(neck_imu, TransportOrigin::Udp),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(left_ctrl, "controller-left", Bone::LeftHand),
            driver_tracker(right_ctrl, "controller-right", Bone::RightHand),
            driver_tracker(chest_imu, "imu-chest", Bone::UpperChest),
            driver_tracker(hip_imu, "imu-hip", Bone::Hip),
            driver_tracker(neck_imu, "imu-neck", Bone::Neck),
        ],
    );
    rig.advance(
        4,
        [
            positioned_xyz(head, 4, [0.0, 1.70, 0.0], Rotation::IDENTITY),
            positioned_xyz(
                left_ctrl,
                4,
                [-0.175 - 0.620, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
            positioned_xyz(
                right_ctrl,
                4,
                [0.175 + 0.620, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
            WorldInput::Ingress(IngressEvent::Sample {
                channel: chest_imu,
                sample: RawSample {
                    captured_at: CaptureTime(ms(4)),
                    pose_time: PoseTime(ms(4)),
                    position: None,
                    rotation: Some(RawRotation::from_wire_xyzw(yaw_180.xyzw())),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
            WorldInput::Ingress(IngressEvent::Sample {
                channel: hip_imu,
                sample: RawSample {
                    captured_at: CaptureTime(ms(4)),
                    pose_time: PoseTime(ms(4)),
                    position: None,
                    rotation: Some(RawRotation::from_wire_xyzw(yaw_180.xyzw())),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
            WorldInput::Ingress(IngressEvent::Sample {
                channel: neck_imu,
                sample: RawSample {
                    captured_at: CaptureTime(ms(4)),
                    pose_time: PoseTime(ms(4)),
                    position: None,
                    rotation: Some(RawRotation::from_wire_xyzw(yaw_180.xyzw())),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        ],
    );

    // Advance solver tick so `solver.latest()[Head].head == head_pos` while `solver.latest()`
    // shoulders are flipped +180 deg onto the opposite sides!
    rig.advance(10, []);

    let out = rig.edit(
        12,
        Command::CalibrateArmProportionsFromControllers { epoch },
    );
    let user = saved(&out).user();
    let total = user.proportions["UPPER_ARM"] + user.proportions["LOWER_ARM"];
    assert!(
        (total - 0.620).abs() < 2e-3,
        "180-deg misaligned torso IMU yaw must not add +35 cm shoulder width; got total={total:.3} m"
    );

    // Crossed/swapped controllers (left controller on +X, right controller on -X) must be rejected.
    rig.advance(
        14,
        [
            positioned_xyz(
                left_ctrl,
                14,
                [0.175 + 0.620, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
            positioned_xyz(
                right_ctrl,
                14,
                [-0.175 - 0.620, 1.55, 0.0],
                Rotation::IDENTITY,
            ),
        ],
    );
    let crossed = rig.advance(
        16,
        [command(
            77,
            Command::CalibrateArmProportionsFromControllers { epoch },
        )],
    );
    assert!(matches!(
        reply(&crossed, 77),
        Err(CommandError::Precondition(_))
    ));
}

#[test]
fn step_mounting_look_down_to_upright_head_pitch_does_not_false_trigger_recording() {
    use dangofbt_domain::{ResetKind, Vector};

    let mut rig = Rig::new();
    let head = channel(1, 0);
    let forearm = channel(2, 0);

    let props = dangofbt_domain::SkeletonProportions::DEFAULT;
    let neck_vec = props.tail_offset(Bone::Neck);
    let c7_stationary = Point::new(0.0, 1.55, 0.0);
    let head_for_pitch = |pitch_deg: f32| -> ([f32; 3], Rotation<WorldSpace, WorldSpace>) {
        let rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(pitch_deg.to_radians(), 0.0, 0.0);
        // `c7 = eye_pos + rot * neck_vec` => `eye_pos = c7 - rot * neck_vec`
        // At -50 deg pitch, raw HMD eye center is 7.7 cm forward (-Z) of upright!
        let eye = c7_stationary + rot.rotate_vector(neck_vec.into_space()).scale(-1.0);
        (eye.0, rot)
    };

    let (eye_down, rot_down) = head_for_pitch(-50.0);
    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            open(forearm, TransportOrigin::Udp),
            driver_tracker(head, "HMD", Bone::Head),
            driver_tracker(forearm, "imu-forearm", Bone::LeftLowerArm),
            sample(forearm, 0, 0.0),
            positioned_xyz(head, 0, eye_down, rot_down),
        ],
    );
    let forearm_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| {
            row.identity
                == TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "imu-forearm".into(),
                })
        })
        .unwrap()
        .key;
    rig.advance(
        1,
        [command(
            10,
            Command::AssignTracker {
                tracker: forearm_key,
                bone: Some(Bone::LeftLowerArm),
                epoch: ProfileEpoch(0),
            },
        )],
    );
    let _ = rig.advance(2, [command(1, Command::Reset(ResetKind::Full))]);
    let _ = rig.advance(4, [command(2, Command::Reset(ResetKind::MountingStep))]);
    assert_eq!(
        rig.core.calibration_status().step_mounting_status,
        StepMountingStatus::WaitingForMovement
    );

    // Warmup while looking down at VR UI (-50 deg pitch).
    for t in (20..1400).step_by(20) {
        rig.advance(
            t,
            [
                positioned_xyz(head, t, eye_down, rot_down),
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: forearm,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        position: None,
                        rotation: Some(RawRotation::from_wire_xyzw(
                            Rotation::<WorldSpace, WorldSpace>::IDENTITY.xyzw(),
                        )),
                        accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
                        mag_ut: None,
                    },
                }),
            ],
        );
    }

    // User lifts head upright (-50 deg -> 0 deg over 450 ms, shifting raw HMD eye point +7.7 cm
    // in Z at > 0.22 m/s, plus 2.5 cm postural sway = 10.2 cm raw eye movement!) while raising
    // forearm into T-pose (3.2 m/s^2 lateral acceleration). Neck-base compensation must keep
    // `StepMounting` in `WaitingForMovement` instead of prematurely triggering `Recording`!
    for t in (1400..=2000).step_by(20) {
        let frac = ((t - 1400) as f32 / 450.0).clamp(0.0, 1.0);
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        let (mut eye, rot) = head_for_pitch(-50.0 * (1.0 - smooth));
        eye[2] += 0.025 * smooth;
        rig.advance(
            t,
            [
                positioned_xyz(head, t, eye, rot),
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: forearm,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        position: None,
                        rotation: Some(RawRotation::from_wire_xyzw(
                            Rotation::<WorldSpace, WorldSpace>::IDENTITY.xyzw(),
                        )),
                        accel_mps2: Some(Vector::new(-3.2, 9.81 + 1.5, 0.0)),
                        mag_ut: None,
                    },
                }),
            ],
        );
        assert_eq!(
            rig.core.calibration_status().step_mounting_status,
            StepMountingStatus::WaitingForMovement,
            "head pitch look-up + T-pose arm raise while standing must not false-trigger Recording at {t} ms"
        );
    }
}

#[test]
fn step_mounting_bumps_calibration_status_revision_across_live_phases_at_100_tps() {
    check_short_stride_revision(false);
    check_short_stride_revision(true);
}

fn check_short_stride_revision(quick: bool) {
    use dangofbt_domain::{ResetKind, Vector};

    let smooth_step = |t: f32, duration: f32, distance: f32| -> (f32, f32) {
        if t <= 0.0 {
            return (0.0, 0.0);
        }
        if t >= duration {
            return (distance, 0.0);
        }
        let u = t / duration;
        let s = distance * (10.0 * u.powi(3) - 15.0 * u.powi(4) + 6.0 * u.powi(5));
        let a = distance / (duration * duration) * (60.0 * u - 180.0 * u * u + 120.0 * u.powi(3));
        (s, a)
    };

    let mut rig = Rig::new();
    let head = channel(1, 0);
    let chest = channel(2, 0);
    let chest_rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.6, 0.0);

    rig.advance(
        0,
        [
            open(head, TransportOrigin::Driver),
            open(chest, TransportOrigin::Udp),
            driver_tracker(head, "PICO-HMD", Bone::Head),
            registered(
                chest,
                HardwareTrackerId::Udp {
                    device_mac_or_host: "01:02:03:04:05:06".into(),
                    sensor_index: 0,
                },
                None,
            ),
            positioned_xyz(head, 0, [0.0, 1.65, 0.0], Rotation::IDENTITY),
            WorldInput::Ingress(IngressEvent::Sample {
                channel: chest,
                sample: RawSample {
                    captured_at: CaptureTime(ms(0)),
                    pose_time: PoseTime(ms(0)),
                    position: None,
                    rotation: Some(RawRotation::from_wire_xyzw(chest_rot.xyzw())),
                    accel_mps2: Some(Vector::ZERO),
                    mag_ut: None,
                },
            }),
        ],
    );
    let chest_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.assigned_bone.is_none())
        .expect("unassigned chest tracker")
        .key;
    let _ = rig.advance(
        1,
        [command(
            1,
            Command::AssignTracker {
                tracker: chest_key,
                bone: Some(Bone::UpperChest),
                epoch: ProfileEpoch(0),
            },
        )],
    );
    let _ = rig.advance(2, [command(2, Command::Reset(ResetKind::Full))]);
    if quick {
        rig.advance(
            3,
            [command(
                4,
                Command::SetEngineSetting {
                    key: "stepMountingAlgorithm".into(),
                    json: r#""quick""#.into(),
                },
            )],
        );
    }
    let _ = rig.advance(4, [command(3, Command::Reset(ResetKind::MountingStep))]);

    let mut last_rev = rig.core.calibration_status_revision();
    let mut last_status = rig.core.calibration_status().step_mounting_status;
    assert_eq!(last_status, StepMountingStatus::WaitingForMovement);

    let mut saw_recording = false;
    let mut saw_need_more = false;
    // Only Guided opens another recording window after the two-second retry countdown.
    let deadline = if quick { 5_000 } else { 18_000 };
    for t in (10..=deadline).step_by(10) {
        let (sz, az) = smooth_step((t as f32 - 1_500.0) / 1000.0, 0.9, -0.25);
        let a_sensor = chest_rot
            .inverse()
            .rotate_vector(Vector::<WorldSpace>::new(0.0, 0.0, az))
            .into_space();
        rig.advance(
            t,
            [
                positioned_xyz(head, t, [0.0, 1.65, sz], Rotation::IDENTITY),
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: chest,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        position: None,
                        rotation: Some(RawRotation::from_wire_xyzw(chest_rot.xyzw())),
                        accel_mps2: Some(a_sensor),
                        mag_ut: None,
                    },
                }),
            ],
        );
        let status = rig.core.calibration_status().step_mounting_status;
        let rev = rig.core.calibration_status_revision();
        if status != last_status {
            assert!(
                rev != last_rev,
                "step_mounting transitioned {last_status:?} -> {status:?} at {t} ms without bumping calibration_status_revision"
            );
            last_rev = rev;
            last_status = status;
            match status {
                StepMountingStatus::Recording => saw_recording = true,
                StepMountingStatus::NeedMoreMovement => saw_need_more = true,
                StepMountingStatus::ErrorThresholdExceeded | StepMountingStatus::Done => break,
                _ => {}
            }
        }
    }

    assert!(saw_recording, "expected Recording transition");
    assert_eq!(saw_need_more, !quick);
    let status = rig.core.calibration_status();
    if quick {
        assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Done);
        assert_eq!(last_status, StepMountingStatus::Done);
        assert_eq!(
            status.step_progress.bones[Bone::UpperChest.index()],
            Some(dangofbt_solver::StepIssue::AppliedEstimate)
        );
        let overview = rig.core.project_overview();
        let row = overview
            .trackers
            .iter()
            .find(|row| row.key == chest_key)
            .unwrap();
        let sensor_yaw = row.mounting_yaw_deg().unwrap();
        assert!(
            (sensor_yaw + 0.6_f32.to_degrees()).abs() < 1.0,
            "{sensor_yaw}"
        );
    } else {
        assert_eq!(last_status, StepMountingStatus::ErrorThresholdExceeded);
        assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Failed);
    }
}
