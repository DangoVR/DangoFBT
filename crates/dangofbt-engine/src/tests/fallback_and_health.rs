use super::*;

#[test]
fn tracker_status_updated_sets_error_without_unpairing_and_updates_rest_calibration() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Udp {
        device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
        sensor_index: 0,
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(&mut ring, 0, registered(ch, id, None));
    core.advance(ring.seal(ms(0)), &mut out);

    let key = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        2,
        command(
            1,
            Command::AssignTracker {
                tracker: key,
                epoch: core.project_overview().profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    admit(&mut ring, 2, sample(ch, 2, 0.2));
    core.advance(ring.seal(ms(2)), &mut out);
    assert_eq!(
        core.calibration_status().tracked_physical_bones,
        1 << Bone::Hip.index()
    );
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        None
    );

    admit(
        &mut ring,
        100,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: ch,
            status: TrackerStatus::Error,
            completed_rest_calibration: Some(false),
        }),
    );
    core.advance(ring.seal(ms(100)), &mut out);

    let error_overview = core.project_overview();
    assert_eq!(error_overview.trackers.len(), 1);
    assert_eq!(error_overview.trackers[0].key, key);
    assert_eq!(error_overview.trackers[0].status, TrackerStatus::Error);
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        Some(false)
    );
    assert_eq!(core.calibration_status().tracked_physical_bones, 0);

    admit(
        &mut ring,
        200,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: Some(true),
        }),
    );
    core.advance(ring.seal(ms(200)), &mut out);

    let ok_overview = core.project_overview();
    assert_eq!(
        ok_overview.trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        Some(true)
    );
    assert_eq!(
        core.calibration_status().tracked_physical_bones,
        1 << Bone::Hip.index()
    );
}

#[test]
fn occluded_input_holds_last_valid_pose_until_disconnected() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let head_ch = channel(2, 0);
    let id = HardwareTrackerId::Driver {
        hardware_id: "vr-hip".into(),
    };
    admit(&mut ring, 0, open(head_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head_ch,
            HardwareTrackerId::Driver {
                hardware_id: "vr-head".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(&mut ring, 0, registered(ch, id, Some(Bone::Hip)));
    let turned = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.6, 0.0);
    admit(
        &mut ring,
        2,
        sample_pose(head_ch, 2, Some(Rotation::IDENTITY), None),
    );
    admit(&mut ring, 2, sample_pose(ch, 2, Some(turned), None));
    core.advance(ring.seal(ms(2)), &mut out);
    let before = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(before.angle_between(Rotation::IDENTITY) > 0.3);

    admit(
        &mut ring,
        4,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: ch,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(4)), &mut out);
    let occluded_pose = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        occluded_pose.angle_between(before) < 1e-4,
        "occluded tracker should hold last valid pose"
    );

    admit(&mut ring, 6, close(ch));
    core.advance(ring.seal(ms(6)), &mut out);
    let cleared = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        cleared.angle_between(before) > 0.3,
        "disconnected tracker should clear bone input"
    );
}

#[test]
fn mixed_leg_ik_releases_stale_and_occluded_positions_without_losing_rotation() {
    for source in [Bone::RightLowerLeg, Bone::RightFoot] {
        let mut core = engine();
        let mut out = Collect::default();
        let mut ring = AdmissionRing::new(16, 4);
        let thigh = channel(1, 0);
        let target = channel(2, 0);
        for (ch, bone) in [(thigh, Bone::RightUpperLeg), (target, source)] {
            admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
            admit(
                &mut ring,
                0,
                registered(
                    ch,
                    HardwareTrackerId::Driver {
                        hardware_id: format!("{bone:?}").into(),
                    },
                    Some(bone),
                ),
            );
            admit(
                &mut ring,
                0,
                sample_pose(ch, 0, Some(Rotation::IDENTITY), None),
            );
        }
        core.advance(ring.seal(ms(4)), &mut out);
        let ankle = Bone::RightLowerLeg.index();
        let rest = out.poses.last().unwrap().bones[ankle].tail;
        let goal = rest + Vector::Y.scale(0.15);
        let pose = |at, position| sample_pose(target, at, Some(Rotation::IDENTITY), position);
        admit(&mut ring, 6, pose(6, Some(goal)));
        core.advance(ring.seal(ms(20)), &mut out);
        assert!(out.poses.last().unwrap().bones[ankle].tail.distance(goal) < 0.01);

        admit(&mut ring, 220, pose(220, None));
        core.advance(ring.seal(ms(220)), &mut out);
        assert_eq!(core.solver_input_active(source), (true, false));
        assert!(out.poses.last().unwrap().bones[ankle].tail.distance(rest) < 0.01);

        admit(&mut ring, 222, pose(222, Some(goal)));
        core.advance(ring.seal(ms(226)), &mut out);
        assert_eq!(core.solver_input_active(source), (true, true));
        for (at, occluded) in [(228, true), (230, false)] {
            admit(
                &mut ring,
                at,
                WorldInput::Ingress(IngressEvent::OcclusionChanged {
                    channel: target,
                    occluded,
                }),
            );
            core.advance(ring.seal(ms(at)), &mut out);
            assert_eq!(core.solver_input_active(source), (true, false));
        }
    }
}

#[test]
fn occluded_hand_controller_clears_solver_position_target_until_active_again() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let hand = channel(1, 0);
    admit(&mut ring, 0, open(hand, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            hand,
            HardwareTrackerId::Driver {
                hardware_id: "left-hand-occ".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    let forward_target = dangofbt_domain::Point::new(-0.20, 1.35, -0.45);
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hand,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: None,
                accel_mps2: None,
                mag_ut: None,
                position: Some(forward_target),
            },
        }),
    );
    core.advance(ring.seal(ms(10)), &mut out);
    let target = out.fallback_metas.last().unwrap().game_wrists[0].unwrap();
    assert_eq!(target.position, forward_target);
    assert_eq!(target.at, PoseTime(ms(0)));
    let reached_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        reached_wrist.distance(forward_target) < 0.02,
        "expected active controller to pull wrist near target, got dist={}",
        reached_wrist.distance(forward_target)
    );

    // Transitioning LeftHand to Occluded via real driver OcclusionChanged must clear its
    // positional IK target so the arm relaxes back to rest.
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: hand,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(250)), &mut out);
    let relaxed_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        relaxed_wrist.distance(forward_target) > 0.25,
        "expected occluded hand target to clear so arm relaxes from forward target, got z={}",
        relaxed_wrist.0[2]
    );

    // Recovering several seconds later at a DIFFERENT point B must snap cleanly to B on the first frame
    // rather than interpolating slowly from the old pre-occlusion point A.
    let target_b = dangofbt_domain::Point::new(-0.35, 1.50, -0.35);
    admit(
        &mut ring,
        3250,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: hand,
            occluded: false,
        }),
    );
    admit(
        &mut ring,
        3250,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hand,
            sample: RawSample {
                captured_at: CaptureTime(ms(3250)),
                pose_time: PoseTime(ms(3250)),
                rotation: None,
                accel_mps2: None,
                mag_ut: None,
                position: Some(target_b),
            },
        }),
    );
    core.advance(ring.seal(ms(3250)), &mut out);
    let restored_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        restored_wrist.distance(target_b) < 0.02,
        "expected active recovery at new point B to reach target_b on first frame without dragging from point A, got dist={}",
        restored_wrist.distance(target_b)
    );

    for (at, occluded) in [(3260, true), (3280, false)] {
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::OcclusionChanged {
                channel: hand,
                occluded,
            }),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }
    let wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        wrist.distance(target_b) > 0.15,
        "clearing occlusion without a fresh pose must not restore the stale IK target"
    );
}

#[test]
fn driver_hmd_disconnect_with_battery_stays_disconnected_and_clears_solver_head() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let driver_ch = channel(1, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-1".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    let head_rot = RawRotation::from_wire_xyzw(
        Rotation::<dangofbt_domain::SensorSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.4)
            .xyzw(),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(20)),
                pose_time: PoseTime(ms(20)),
                rotation: Some(head_rot),
                position: Some(dangofbt_domain::Point::new(0.0, 1.7, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));

    // Occluded Head retains its last head position; Disconnected clears solver Head input completely.
    admit(
        &mut ring,
        40,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Occluded,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(40)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));

    // Recovering directly from Occluded -> Ok must clear occlusion and apply updated Head positions.
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(50)),
                pose_time: PoseTime(ms(50)),
                rotation: Some(head_rot),
                position: Some(dangofbt_domain::Point::new(0.25, 1.82, -0.1)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(50)), &mut out);
    // Advance one 2ms solver tick with another pose sample so the solver steps cleanly to t=52ms.
    admit(
        &mut ring,
        52,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(52)),
                pose_time: PoseTime(ms(52)),
                rotation: Some(head_rot),
                position: Some(dangofbt_domain::Point::new(0.25, 1.82, -0.1)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(52)), &mut out);
    let head_pos = out.poses.last().unwrap().bones[Bone::Head.index()].head.0;
    assert!(
        head_pos[0] > 0.05 && head_pos[1] > 1.72 && (head_pos[2]) < -0.02,
        "Occluded -> Ok must deliver updated Head positions to solver (got {head_pos:?})"
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );

    admit(
        &mut ring,
        60,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(60)), &mut out);
    let after_disc = core.project_overview();
    assert_eq!(after_disc.trackers[0].status, TrackerStatus::Disconnected);
    assert_eq!(after_disc.trackers[0].assigned_bone, Some(Bone::Head));
    assert_eq!(core.solver_input_active(Bone::Head), (false, false));

    // Reconnect with identical pre-disconnect pose -> solver Head input resumes.
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(80)),
                pose_time: PoseTime(ms(80)),
                rotation: Some(head_rot),
                position: Some(dangofbt_domain::Point::new(0.0, 1.7, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(80)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));
}

#[test]
fn driver_hmd_reclaims_head_across_osc_takeover_and_release_without_fighting_manual_unassign() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let driver_ch = channel(1, 1);
    let osc_ch = channel(2, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(&mut ring, 0, open(osc_ch, TransportOrigin::VrChatOsc));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-main".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let hmd_key = core.project_overview().trackers[0].key;

    // 1) HMD goes Disconnected -> OSC Head claims Bone::Head -> OSC leaves -> HMD returns online.
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: dangofbt_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    let osc_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key != hmd_key)
        .unwrap()
        .key;
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == osc_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head)
    );
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None
    );

    // OSC leaves while HMD is still offline, then HMD returns -> HMD reclaims Bone::Head.
    admit(
        &mut ring,
        40,
        WorldInput::Ingress(IngressEvent::TrackerUnpaired { channel: osc_ch }),
    );
    core.advance(ring.seal(ms(40)), &mut out);
    admit(
        &mut ring,
        60,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(60)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head)
    );

    // 2) HMD offline -> OSC takes Head -> HMD returns while OSC is still present (must NOT steal!)
    // -> OSC leaves -> HMD reclaims Head on occupant-leave edge.
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: dangofbt_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head-2".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(80)), &mut out);
    admit(
        &mut ring,
        100,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(100)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "returning HMD must not steal Head from an active occupant"
    );

    admit(
        &mut ring,
        120,
        WorldInput::Ingress(IngressEvent::TrackerUnpaired { channel: osc_ch }),
    );
    core.advance(ring.seal(ms(120)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "HMD must reclaim Head when competing occupant leaves"
    );

    // 3) Explicit user unassign from Head sets manual opt-out; disconnect+reconnect does NOT reclaim
    // until ResetTrackerAssignments.
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        140,
        command(
            1,
            Command::AssignTracker {
                tracker: hmd_key,
                epoch,
                bone: None,
            },
        ),
    );
    core.advance(ring.seal(ms(140)), &mut out);
    admit(
        &mut ring,
        160,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(160)), &mut out);
    admit(
        &mut ring,
        180,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(180)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "manually unassigned HMD must stay unassigned across status reconnect"
    );

    // 4) Closing driver session and opening a new session with the same hardware ID keeps manual opt-out
    // until ResetTrackerAssignments; and manually moving OSC off Head wakes a waiting present HMD.
    admit(
        &mut ring,
        200,
        WorldInput::Ingress(IngressEvent::SessionClosed {
            session: driver_ch.session,
        }),
    );
    core.advance(ring.seal(ms(200)), &mut out);
    let driver_ch2 = channel(3, 1);
    admit(&mut ring, 220, open(driver_ch2, TransportOrigin::Driver));
    admit(
        &mut ring,
        220,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch2,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-main".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(220)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "manually unassigned HMD must stay unassigned across SessionClosed reconnect"
    );

    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        240,
        command(2, Command::ResetTrackerAssignments { epoch }),
    );
    core.advance(ring.seal(ms(240)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "ResetTrackerAssignments restores Head role after explicit unassign"
    );

    // OSC steals Head while HMD is offline -> HMD returns online -> manually moving OSC to Chest wakes HMD.
    admit(
        &mut ring,
        260,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch2,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        260,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: dangofbt_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head-3".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(260)), &mut out);
    let osc_key3 = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key != hmd_key)
        .unwrap()
        .key;
    admit(
        &mut ring,
        280,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch2,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(280)), &mut out);
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        300,
        command(
            3,
            Command::AssignTracker {
                tracker: osc_key3,
                epoch,
                bone: Some(Bone::UpperChest),
            },
        ),
    );
    core.advance(ring.seal(ms(300)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "moving active occupant off Head must wake waiting HMD"
    );
}

#[test]
fn warmup_indicator_requires_genuine_temperature_samples_and_flags_bmi160_cold_start() {
    use dangofbt_state::{IMU_TYPE_BMI160, TrackerWarmupState};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let udp_ch = channel(1, 0);
    let bmi_ch = channel(2, 0);
    admit(&mut ring, 0, open(udp_ch, TransportOrigin::Udp));
    admit(&mut ring, 0, open(bmi_ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: udp_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta {
                imu_type: 11, // BMI270
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: bmi_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:02".into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta {
                imu_type: IMU_TYPE_BMI160,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    // At t=0: StartupHold for non-reliable IMU trackers.
    let ov0 = core.project_overview();
    assert_eq!(
        ov0.trackers[0].warmup_state,
        TrackerWarmupState::StartupHold { remaining_secs: 25 }
    );

    // BMI160 dropping below 15C only 2s after an initial warm sample (within 10s decimation) still flags ColdStart.
    admit(
        &mut ring,
        1_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: bmi_ch,
            captured_at: CaptureTime(ms(1_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(16.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(1_000)), &mut out);
    assert_ne!(
        core.project_overview().trackers[1].warmup_state,
        TrackerWarmupState::ColdStart
    );
    admit(
        &mut ring,
        3_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: bmi_ch,
            captured_at: CaptureTime(ms(3_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(12.5),
            rssi_dbm: None,
        }),
    );
    // One genuine temperature on udp_ch at t=1s, followed only by RSSI for 3 minutes -> MUST NOT become Stable!
    admit(
        &mut ring,
        1_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: udp_ch,
            captured_at: CaptureTime(ms(1_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(28.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(3_000)), &mut out);
    assert_eq!(
        core.project_overview().trackers[1].warmup_state,
        TrackerWarmupState::ColdStart
    );

    for sec in (5_u64..=180).step_by(4) {
        let t = sec * 1_000;
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: udp_ch,
                captured_at: CaptureTime(ms(t)),
                battery_pct: None,
                volts: None,
                temp_c: None,
                rssi_dbm: Some(-55),
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let after_rssi_only = core.project_overview();
    assert_ne!(
        after_rssi_only.trackers[0].warmup_state,
        TrackerWarmupState::Stable,
        "a single temp sample followed only by RSSI must never become Stable"
    );
    assert_eq!(
        after_rssi_only.trackers[0].warmup_state,
        TrackerWarmupState::Unknown
    );

    // Equal temperature returning after a >60s stale gap (28.0 at t=181s) must start WarmingUp, NOT jump straight to Stable.
    admit(
        &mut ring,
        181_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: udp_ch,
            captured_at: CaptureTime(ms(181_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(28.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(181_000)), &mut out);
    assert!(matches!(
        core.project_overview().trackers[0].warmup_state,
        TrackerWarmupState::WarmingUp { .. }
    ));

    // Genuine repeated identical temperature packets over >=120s must reach Stable once the 28.0C sample ages out.
    let prev_rev = after_rssi_only.trackers[0].row_revision;
    for sec in (184_u64..=380).step_by(4) {
        let t = sec * 1_000;
        let temp_c = (sec % 12 == 0).then_some(32.5);
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: udp_ch,
                captured_at: CaptureTime(ms(t)),
                battery_pct: None,
                volts: None,
                temp_c,
                rssi_dbm: Some(-55),
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let stable_ov = core.project_overview();
    assert_eq!(
        stable_ov.trackers[0].warmup_state,
        TrackerWarmupState::Stable
    );
    assert!(stable_ov.trackers[0].row_revision > prev_rev);
}

#[test]
fn fallback_routing_persists_torso_and_legs_only_excluding_arms_and_sole_trackers() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let drv = channel(1, 0);
    start_driver(&mut ring, 0, drv);
    let thigh_ch = channel(2, 0);
    let shin_ch = channel(3, 0);
    let upper_arm_ch = channel(4, 0);
    let lower_arm_ch = channel(5, 0);
    let right_leg_ch = channel(6, 0);

    for (idx, (ch, mac)) in [
        (thigh_ch, "aa:00:00:00:00:01"),
        (shin_ch, "aa:00:00:00:00:02"),
        (upper_arm_ch, "aa:00:00:00:00:03"),
        (lower_arm_ch, "aa:00:00:00:00:04"),
        (right_leg_ch, "aa:00:00:00:00:05"),
    ]
    .into_iter()
    .enumerate()
    {
        admit(&mut ring, idx as u64 + 1, open(ch, TransportOrigin::Udp));
        admit(
            &mut ring,
            idx as u64 + 1,
            registered(
                ch,
                HardwareTrackerId::Udp {
                    device_mac_or_host: mac.into(),
                    sensor_index: 0,
                },
                None,
            ),
        );
        admit(&mut ring, idx as u64 + 1, sample(ch, idx as u64 + 1, 0.0));
    }
    core.advance(ring.seal(ms(10)), &mut out);

    let ov = core.project_overview();
    let epoch = ov.profile_epoch;
    let bones = [
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::LeftUpperArm,
        Bone::LeftLowerArm,
        Bone::RightUpperLeg,
    ];
    for (idx, bone) in bones.into_iter().enumerate() {
        let key = ov.trackers[idx + 1].key;
        admit(
            &mut ring,
            20 + idx as u64,
            command(
                100 + idx as u64,
                Command::AssignTracker {
                    tracker: key,
                    epoch,
                    bone: Some(bone),
                },
            ),
        );
    }
    core.advance(ring.seal(ms(30)), &mut out);

    let thigh_key = ov.trackers[1].key;
    let arm_key = ov.trackers[3].key;
    let right_leg_key = ov.trackers[5].key;
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperArm.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::RightUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );

    // Keep shin, lower arm alive at t=4_000 while thigh, upper arm, and sole right leg time out at t=5_500.
    admit(&mut ring, 4_000, sample(shin_ch, 4_000, 0.1));
    admit(&mut ring, 4_000, sample(lower_arm_ch, 4_000, 0.1));
    core.advance(ring.seal(ms(5_500)), &mut out);

    let ov_timeout = core.project_overview();
    let find = |k| ov_timeout.trackers.iter().find(|t| t.key == k).unwrap();
    assert!(
        find(thigh_key).fallback_active,
        "LeftUpperLeg should enter fallback while LeftLowerLeg is live"
    );
    assert!(
        !find(arm_key).fallback_active,
        "arms/elbows must never enter fallback"
    );
    assert!(
        !find(right_leg_key).fallback_active,
        "sole tracker on right leg has no live sibling"
    );

    // TimedOut tracker in fallback clears its solver input so input::fallback estimates it live.
    assert!(!core.solver_input_active(Bone::LeftUpperLeg).0);

    // Close thigh and right leg sessions -> Disconnected:
    // LeftUpperLeg stays in fallback and routed, while sole RightUpperLeg drops its route.
    admit(&mut ring, 6_000, close(thigh_ch));
    admit(&mut ring, 6_000, close(right_leg_ch));
    core.advance(ring.seal(ms(6_000)), &mut out);
    let ov_disc = core.project_overview();
    assert!(
        ov_disc
            .trackers
            .iter()
            .find(|t| t.key == thigh_key)
            .unwrap()
            .fallback_active
    );
    assert!(
        !ov_disc
            .trackers
            .iter()
            .find(|t| t.key == right_leg_key)
            .unwrap()
            .fallback_active
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );
    assert_eq!(
        core.topology_log().latest().active_routes[Bone::RightUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );

    let status = core.calibration_status();
    let thigh = 1 << Bone::LeftUpperLeg.index();
    assert_eq!(status.tracked_physical_bones & thigh, 0);
    assert_ne!(status.routing_bones & thigh, 0);

    // Turning fallbackTracking off drops the fallback route immediately.
    admit(
        &mut ring,
        6_100,
        command(
            200,
            Command::SetEngineSetting {
                key: "fallbackTracking".into(),
                json: "false".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(6_100)), &mut out);
    let ov_off = core.project_overview();
    assert_eq!(core.calibration_status().routing_bones & thigh, 0);
    assert!(
        !ov_off
            .trackers
            .iter()
            .find(|t| t.key == thigh_key)
            .unwrap()
            .fallback_active
    );
    assert_eq!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );
}

#[test]
fn hid_trackers_never_enter_fallback_on_timeout_sleep_or_disconnect() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    // Driver HMD so automatic SteamVR routing is active.
    let head_ch = channel(1, 0);
    admit(&mut ring, 0, open(head_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head_ch,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, sample(head_ch, 0, 0.0));

    let thigh_ch = channel(2, 0);
    let shin_ch = channel(3, 0);
    admit(&mut ring, 1, open(thigh_ch, TransportOrigin::HidV3));
    admit(&mut ring, 1, open(shin_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        2,
        registered(
            thigh_ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [0x20, 0, 0, 0, 0, 0, 0, 1],
            },
            None,
        ),
    );
    admit(
        &mut ring,
        2,
        registered(
            shin_ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [0x20, 0, 0, 0, 0, 0, 0, 2],
            },
            None,
        ),
    );
    admit(&mut ring, 3, sample(thigh_ch, 3, 0.25));
    admit(&mut ring, 3, sample(shin_ch, 3, 0.05));
    core.advance(ring.seal(ms(10)), &mut out);

    let ov = core.project_overview();
    let epoch = ov.profile_epoch;
    let thigh_key = ov.trackers[1].key;
    let shin_key = ov.trackers[2].key;
    admit(
        &mut ring,
        20,
        command(
            100,
            Command::AssignTracker {
                tracker: thigh_key,
                epoch,
                bone: Some(Bone::LeftUpperLeg),
            },
        ),
    );
    admit(
        &mut ring,
        21,
        command(
            101,
            Command::AssignTracker {
                tracker: shin_key,
                epoch,
                bone: Some(Bone::LeftLowerLeg),
            },
        ),
    );
    core.advance(ring.seal(ms(30)), &mut out);
    assert!(core.solver_input_active(Bone::LeftUpperLeg).0);

    // 1. HID_TIMEOUT (2 s) without WOM packet -> Active(TimedOut):
    //    HID tracker must NOT enter fallback and must preserve its last solver orientation.
    admit(&mut ring, 1_500, sample(shin_ch, 1_500, 0.1));
    core.advance(ring.seal(ms(2_500)), &mut out);
    let ov_to = core.project_overview();
    let thigh_to = ov_to.trackers.iter().find(|t| t.key == thigh_key).unwrap();
    assert_eq!(
        thigh_to.status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
    assert!(
        !thigh_to.fallback_active,
        "HID tracker must never enter fallback on TimedOut"
    );
    assert!(
        core.solver_input_active(Bone::LeftUpperLeg).0,
        "TimedOut HID tracker must preserve its last real solver orientation"
    );

    // 2. Wake + WOM sleep -> Active(Sleeping): still no fallback, solver input preserved.
    admit(&mut ring, 3_000, sample(thigh_ch, 3_000, 0.3));
    admit(&mut ring, 3_000, sample(shin_ch, 3_000, 0.1));
    admit(
        &mut ring,
        3_100,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(3_100)),
            deadline: Some(ms(6_100)),
        }),
    );
    admit(&mut ring, 4_500, sample(shin_ch, 4_500, 0.15));
    core.advance(ring.seal(ms(5_500)), &mut out);
    let ov_sleep = core.project_overview();
    let thigh_sleep = ov_sleep
        .trackers
        .iter()
        .find(|t| t.key == thigh_key)
        .unwrap();
    assert_eq!(
        thigh_sleep.status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert!(!thigh_sleep.fallback_active);
    assert!(core.solver_input_active(Bone::LeftUpperLeg).0);

    // 3. Disconnect -> Disconnected: no zombie fallback route, solver input & route drop cleanly.
    admit(&mut ring, 6_000, close(thigh_ch));
    core.advance(ring.seal(ms(6_000)), &mut out);
    let ov_disc = core.project_overview();
    let thigh_disc = ov_disc
        .trackers
        .iter()
        .find(|t| t.key == thigh_key)
        .unwrap();
    assert_eq!(thigh_disc.status, TrackerStatus::Disconnected);
    assert!(!thigh_disc.fallback_active);
    assert!(!core.solver_input_active(Bone::LeftUpperLeg).0);
    assert_eq!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & dangofbt_domain::ROUTE_DRIVER,
        0
    );
}

#[test]
fn connection_health_tracks_freeze_reconnect_ignores_wom_sleep_and_bounds_events() {
    use crate::{ConnectionEventReason, MAX_CONNECTION_EVENTS};

    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let hid_ch = channel(1, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [0x10, 0, 0, 0, 0, 0, 0, 1],
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 0, sample(hid_ch, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let key = core.project_overview().trackers[0].key;

    // Ping keeps status Ok while rotation stops -> 1 Hz warmup/health pass flags Frozen after >= 2s.
    admit(
        &mut ring,
        1_500,
        WorldInput::Ingress(IngressEvent::PingRtt {
            channel: hid_ch,
            captured_at: CaptureTime(ms(1_500)),
            rtt_ms: 8,
        }),
    );
    core.advance(ring.seal(ms(2_100)), &mut out);
    let h1 = core.connection_health();
    assert_eq!(h1.tracker_health[0].drop_count, 1);
    assert!(h1.tracker_health[0].is_frozen);
    assert_eq!(
        h1.events.last().unwrap().reason,
        ConnectionEventReason::Frozen
    );

    // Rotation resumes -> clears Frozen and logs Reconnected without adding another drop.
    admit(&mut ring, 2_500, sample(hid_ch, 2_500, 0.2));
    core.advance(ring.seal(ms(2_500)), &mut out);
    let h2 = core.connection_health();
    assert_eq!(h2.tracker_health[0].drop_count, 1);
    assert!(!h2.tracker_health[0].is_frozen);
    assert_eq!(
        h2.events.last().unwrap().reason,
        ConnectionEventReason::Reconnected
    );

    // HID WOM sleep must NOT count as a drop.
    admit(
        &mut ring,
        3_000,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: hid_ch,
            captured_at: CaptureTime(ms(3_000)),
            deadline: Some(ms(6_000)),
        }),
    );
    core.advance(ring.seal(ms(5_500)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert_eq!(core.connection_health().tracker_health[0].drop_count, 1);

    // Clear command resets event list and drop counts.
    admit(&mut ring, 6_000, command(1, Command::ClearConnectionEvents));
    core.advance(ring.seal(ms(6_000)), &mut out);
    let cleared = core.connection_health();
    assert!(cleared.events.is_empty());
    assert_eq!(cleared.tracker_health[0].drop_count, 0);

    // Exceeding MAX_CONNECTION_EVENTS wraps cleanly at 64.
    let mut t = 7_000u64;
    for i in 0..40u64 {
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: hid_ch,
                status: TrackerStatus::Active(ActiveStatus::TimedOut),
                completed_rest_calibration: None,
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
        t += 100;
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: hid_ch,
                status: TrackerStatus::Active(ActiveStatus::Ok),
                completed_rest_calibration: None,
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
        t += 100;
        let _ = i;
    }
    let wrapped = core.connection_health();
    assert_eq!(wrapped.events.len(), MAX_CONNECTION_EVENTS);
    assert_eq!(wrapped.tracker_health[0].key, key);
    assert_eq!(wrapped.tracker_health[0].drop_count, 40);
}

#[test]
fn hid_wom_sleep_and_telemetry_wake_never_flag_frozen() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 8);
    let hid_ch = channel(2, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadio {
                wireless_addr: [9, 8, 7, 6, 5, 4],
            },
            Some(Bone::LeftUpperLeg),
        ),
    );
    admit(&mut ring, 0, sample(hid_ch, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);

    // Arm WOM (+5s) at t=500ms while last rotation stops at t=2000ms and a final telemetry packet
    // arrives at t=3500ms, causing 1 Hz warmup/freeze checks to run across >2s rotation silence
    // before the 2s HID watchdog transitions to Sleeping.
    admit(&mut ring, 500, sample(hid_ch, 500, 0.0));
    admit(
        &mut ring,
        500,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: hid_ch,
            captured_at: CaptureTime(ms(500)),
            deadline: Some(ms(5_500)),
        }),
    );
    admit(&mut ring, 2_000, sample(hid_ch, 2_000, 0.0));
    admit(
        &mut ring,
        3_500,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: hid_ch,
            captured_at: CaptureTime(ms(3_500)),
            battery_pct: Some(0.8),
            volts: Some(4.0),
            temp_c: Some(23.0),
            rssi_dbm: Some(-30),
        }),
    );
    for t_ms in (1_000..=7_000).step_by(500) {
        core.advance(ring.seal(ms(t_ms)), &mut out);
    }
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    let health_sleeping = core.connection_health();
    assert!(!health_sleeping.tracker_health[0].is_frozen);
    assert_eq!(health_sleeping.tracker_health[0].drop_count, 0);
    assert!(health_sleeping.events.is_empty());

    // Waking 10s later with a Telemetry-only packet before first rotation must NOT compare
    // against the pre-sleep last_rotation_at and falsely flag Frozen.
    admit(
        &mut ring,
        17_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: hid_ch,
            captured_at: CaptureTime(ms(17_000)),
            battery_pct: Some(0.79),
            volts: Some(3.98),
            temp_c: Some(22.5),
            rssi_dbm: Some(-29),
        }),
    );
    core.advance(ring.seal(ms(17_000)), &mut out);
    core.advance(ring.seal(ms(18_100)), &mut out);
    let health_waking = core.connection_health();
    assert!(!health_waking.tracker_health[0].is_frozen);
    assert_eq!(health_waking.tracker_health[0].drop_count, 0);
}

#[test]
fn fusion_rest_updates_firmware_state_without_emitting_log_effect() {
    use dangofbt_domain::{
        FusionBackend, FusionRestState, TrackerCalibrationEvent, TrackerCalibrationKind,
        TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent,
        TrackerFirmwareEventKind, TrackerPowerPhase,
    };

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 8);
    let hid_ch = channel(2, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadio {
                wireless_addr: [1, 2, 3, 4, 5, 6],
            },
            Some(Bone::Hip),
        ),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    out.effects.clear();

    let push_fw = |ring: &mut AdmissionRing, t_ms: u64, seq: u16, kind| {
        admit(
            ring,
            t_ms,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel: hid_ch,
                captured_at: CaptureTime(ms(t_ms)),
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Tracker,
                    boot_nonce: 0x1234_5678,
                    event_seq: seq,
                    kind,
                },
            }),
        );
    };

    push_fw(
        &mut ring,
        10,
        1,
        TrackerFirmwareEventKind::FusionRest {
            state: FusionRestState::NotRestDetected,
            backend: FusionBackend::Vqf,
        },
    );
    core.advance(ring.seal(ms(10)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0]
            .firmware_state
            .fusion_rest,
        Some((FusionRestState::NotRestDetected, FusionBackend::Vqf))
    );

    push_fw(
        &mut ring,
        20,
        2,
        TrackerFirmwareEventKind::FusionRest {
            state: FusionRestState::RestDetected,
            backend: FusionBackend::Vqf,
        },
    );
    push_fw(
        &mut ring,
        30,
        3,
        TrackerFirmwareEventKind::FusionRest {
            state: FusionRestState::NotRestDetected,
            backend: FusionBackend::Eqf,
        },
    );
    push_fw(
        &mut ring,
        35,
        4,
        TrackerFirmwareEventKind::FusionRest {
            state: FusionRestState::RestDetected,
            backend: FusionBackend::Unknown,
        },
    );
    core.advance(ring.seal(ms(35)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0]
            .firmware_state
            .fusion_rest,
        Some((FusionRestState::RestDetected, FusionBackend::Eqf)),
        "FusionBackend::Unknown must not overwrite a previously known Vqf/Eqf backend"
    );
    assert!(
        !out.effects
            .iter()
            .any(|e| matches!(e, EngineEffect::TrackerFirmwareEvent { .. })),
        "FusionRest transitions must not emit TrackerFirmwareEvent log effects"
    );

    // Non-FusionRest firmware events (Power, Calibration, ButtonClickGroup) must still emit.
    push_fw(
        &mut ring,
        40,
        4,
        TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
    );
    push_fw(
        &mut ring,
        50,
        5,
        TrackerFirmwareEventKind::Calibration {
            kind: TrackerCalibrationKind::ImuZro,
            auto_origin: true,
            event: TrackerCalibrationEvent::End,
            outcome: TrackerCalibrationOutcome::Success,
            operation_id: 7,
            phase: 16,
            detail: 0,
        },
    );
    push_fw(
        &mut ring,
        60,
        6,
        TrackerFirmwareEventKind::ButtonClickGroup { count: 2 },
    );
    core.advance(ring.seal(ms(60)), &mut out);
    let emitted = out
        .effects
        .iter()
        .filter(|e| matches!(e, EngineEffect::TrackerFirmwareEvent { .. }))
        .count();
    assert_eq!(emitted, 3);
}

mod firmware_notices {
    use super::*;
    use dangofbt_domain::{
        FusionBackend, FusionRestState, TrackerCalibrationEvent, TrackerCalibrationKind,
        TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent,
        TrackerFirmwareEventKind, TrackerPowerPhase, TrackerRestDetail, TrackerRestState,
    };

    fn event(ch: LiveChannel, at: u64, seq: u16, kind: TrackerFirmwareEventKind) -> WorldInput {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(at)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x1234_5678,
                event_seq: seq,
                kind,
            },
        })
    }

    fn calibration(
        event: TrackerCalibrationEvent,
        outcome: TrackerCalibrationOutcome,
    ) -> TrackerFirmwareEventKind {
        TrackerFirmwareEventKind::Calibration {
            kind: TrackerCalibrationKind::ImuZro,
            auto_origin: true,
            event,
            outcome,
            operation_id: 7,
            phase: 16,
            detail: 0,
        }
    }

    fn fixture(ch: LiveChannel) -> (TrackingCore, AdmissionRing, Collect) {
        let mut core = engine();
        let mut ring = AdmissionRing::new(64, 8);
        let mut out = Collect::default();
        admit(&mut ring, 0, open(ch, TransportOrigin::HidLegacy));
        admit(
            &mut ring,
            0,
            registered(
                ch,
                HardwareTrackerId::HidRadio {
                    wireless_addr: [1, 2, 3, 4, 5, 6],
                },
                Some(Bone::Hip),
            ),
        );
        admit(&mut ring, 0, sample(ch, 0, 0.0));
        for (seq, kind) in [
            (
                1,
                TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            ),
            (
                2,
                TrackerFirmwareEventKind::FusionRest {
                    state: FusionRestState::NotRestDetected,
                    backend: FusionBackend::Vqf,
                },
            ),
        ] {
            admit(&mut ring, 1, event(ch, 1, seq, kind));
        }
        core.advance(ring.seal(ms(1)), &mut out);
        out.effects.clear();
        (core, ring, out)
    }

    #[test]
    fn power_and_finished_calibration_clear_on_rest_or_connection_changes() {
        let ch = channel(2, 0);
        for notice in [
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { forced: false }),
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { forced: true }),
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillShutdown),
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillReboot),
            calibration(
                TrackerCalibrationEvent::End,
                TrackerCalibrationOutcome::Success,
            ),
            calibration(
                TrackerCalibrationEvent::Rejected,
                TrackerCalibrationOutcome::Failed,
            ),
        ] {
            for (transition, status) in [
                (
                    event(
                        ch,
                        200,
                        4,
                        TrackerFirmwareEventKind::TrackerRest {
                            state: TrackerRestState::Rest,
                            detail: TrackerRestDetail::Observed,
                        },
                    ),
                    TrackerStatus::Active(ActiveStatus::Ok),
                ),
                (
                    event(
                        ch,
                        200,
                        4,
                        TrackerFirmwareEventKind::FusionRest {
                            state: FusionRestState::RestDetected,
                            backend: FusionBackend::Vqf,
                        },
                    ),
                    TrackerStatus::Active(ActiveStatus::Ok),
                ),
                (
                    WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                        channel: ch,
                        status: TrackerStatus::Active(ActiveStatus::Sleeping),
                        completed_rest_calibration: None,
                    }),
                    TrackerStatus::Active(ActiveStatus::Sleeping),
                ),
                (
                    WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                        channel: ch,
                        status: TrackerStatus::Active(ActiveStatus::TimedOut),
                        completed_rest_calibration: None,
                    }),
                    TrackerStatus::Active(ActiveStatus::TimedOut),
                ),
                (
                    WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                        channel: ch,
                        status: TrackerStatus::Error,
                        completed_rest_calibration: None,
                    }),
                    TrackerStatus::Error,
                ),
                (
                    WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                        channel: ch,
                        status: TrackerStatus::Disconnected,
                        completed_rest_calibration: None,
                    }),
                    TrackerStatus::Disconnected,
                ),
                (close(ch), TrackerStatus::Disconnected),
            ] {
                let (mut core, mut ring, mut out) = fixture(ch);
                admit(&mut ring, 100, event(ch, 100, 3, notice));
                core.advance(ring.seal(ms(100)), &mut out);
                let before = core.project_overview().trackers[0].clone();
                assert!(
                    before.firmware_state.power_phase.is_some()
                        || before.firmware_state.calibration.is_some(),
                    "{notice:?} must be visible before the transition"
                );

                admit(&mut ring, 200, transition);
                core.advance(ring.seal(ms(200)), &mut out);
                let after = core.project_overview().trackers[0].clone();
                assert_eq!(after.status, status);
                assert_eq!(after.firmware_state.power_phase, None, "{notice:?}");
                assert_eq!(after.firmware_state.calibration, None, "{notice:?}");
                assert_ne!(after.row_revision, before.row_revision);
                assert!(out.effects.iter().any(|effect| matches!(
                    effect,
                    EngineEffect::TrackerFirmwareEvent { event, .. } if event.kind == notice
                )));
            }
        }
    }

    #[test]
    fn repeated_rest_states_and_qualifier_changes_do_not_clear_or_extend_notices() {
        let ch = channel(2, 0);
        for notice in [
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
            calibration(
                TrackerCalibrationEvent::End,
                TrackerCalibrationOutcome::Success,
            ),
            calibration(
                TrackerCalibrationEvent::Rejected,
                TrackerCalibrationOutcome::Failed,
            ),
        ] {
            let (mut core, mut ring, mut out) = fixture(ch);
            admit(&mut ring, 100, event(ch, 100, 3, notice));
            core.advance(ring.seal(ms(100)), &mut out);
            let expected = core.project_overview().trackers[0].firmware_state;
            for (index, kind) in [
                TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
                TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Reset,
                },
                TrackerFirmwareEventKind::FusionRest {
                    state: FusionRestState::NotRestDetected,
                    backend: FusionBackend::Vqf,
                },
                TrackerFirmwareEventKind::FusionRest {
                    state: FusionRestState::NotRestDetected,
                    backend: FusionBackend::Eqf,
                },
                TrackerFirmwareEventKind::FusionRest {
                    state: FusionRestState::NotRestDetected,
                    backend: FusionBackend::Unknown,
                },
            ]
            .into_iter()
            .enumerate()
            {
                let at = 200 + index as u64 * 100;
                admit(&mut ring, at, event(ch, at, 4 + index as u16, kind));
                core.advance(ring.seal(ms(at)), &mut out);
                let state = core.project_overview().trackers[0].firmware_state;
                assert_eq!(state.power_phase, expected.power_phase, "{kind:?}");
                assert_eq!(state.calibration, expected.calibration, "{kind:?}");
            }
            for at in [1_000, 2_000, 3_099] {
                admit(&mut ring, at, sample(ch, at, 0.0));
                core.advance(ring.seal(ms(at)), &mut out);
            }
            let before = core.project_overview().trackers[0].firmware_state;
            assert_eq!(before.power_phase, expected.power_phase);
            assert_eq!(before.calibration, expected.calibration);
            core.advance(ring.seal(ms(3_100)), &mut out);
            let after = core.project_overview().trackers[0].firmware_state;
            assert_eq!(after.power_phase, None);
            assert_eq!(after.calibration, None);
        }
    }

    #[test]
    fn every_power_phase_expires_after_three_seconds_without_hiding_main_status() {
        let ch = channel(2, 0);
        for phase in [
            TrackerPowerPhase::Boot,
            TrackerPowerPhase::Wake,
            TrackerPowerPhase::WatchdogReset,
            TrackerPowerPhase::WomCancelled { forced: false },
            TrackerPowerPhase::WomCancelled { forced: true },
            TrackerPowerPhase::WillWom { forced: false },
            TrackerPowerPhase::WillWom { forced: true },
            TrackerPowerPhase::WillShutdown,
            TrackerPowerPhase::WillReboot,
        ] {
            let (mut core, mut ring, mut out) = fixture(ch);
            let notice = TrackerFirmwareEventKind::Power(phase);
            admit(&mut ring, 100, event(ch, 100, 3, notice));
            core.advance(ring.seal(ms(100)), &mut out);
            for at in [1_000, 2_000, 3_099] {
                admit(&mut ring, at, sample(ch, at, 0.0));
                core.advance(ring.seal(ms(at)), &mut out);
            }
            let before = core.project_overview().trackers[0].clone();
            assert_eq!(before.firmware_state.power_phase, Some(phase));

            core.advance(ring.seal(ms(3_100)), &mut out);
            let after = core.project_overview().trackers[0].clone();
            assert_eq!(after.firmware_state.power_phase, None, "{phase:?}");
            assert_eq!(after.status, TrackerStatus::Active(ActiveStatus::Ok));
            assert_ne!(after.row_revision, before.row_revision);
            assert!(out.effects.iter().any(|effect| matches!(
                effect,
                EngineEffect::TrackerFirmwareEvent { event, .. } if event.kind == notice
            )));
        }
    }

    #[test]
    fn active_calibration_survives_three_seconds_and_rest_transitions() {
        let ch = channel(2, 0);
        for stage in [
            TrackerCalibrationEvent::Accepted,
            TrackerCalibrationEvent::Begin,
            TrackerCalibrationEvent::Step,
        ] {
            let (mut core, mut ring, mut out) = fixture(ch);
            admit(
                &mut ring,
                50,
                event(
                    ch,
                    50,
                    3,
                    calibration(
                        TrackerCalibrationEvent::End,
                        TrackerCalibrationOutcome::Success,
                    ),
                ),
            );
            admit(
                &mut ring,
                100,
                event(
                    ch,
                    100,
                    4,
                    calibration(stage, TrackerCalibrationOutcome::None),
                ),
            );
            core.advance(ring.seal(ms(100)), &mut out);
            let expected = core.project_overview().trackers[0]
                .firmware_state
                .calibration
                .unwrap();
            assert!(expected.is_active());
            for (index, (at, rest)) in [
                (
                    1_000,
                    Some(TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::Rest,
                        detail: TrackerRestDetail::Observed,
                    }),
                ),
                (
                    2_000,
                    Some(TrackerFirmwareEventKind::FusionRest {
                        state: FusionRestState::RestDetected,
                        backend: FusionBackend::Vqf,
                    }),
                ),
                (3_100, None),
                (4_100, None),
            ]
            .into_iter()
            .enumerate()
            {
                if let Some(kind) = rest {
                    admit(&mut ring, at, event(ch, at, 5 + index as u16, kind));
                }
                admit(&mut ring, at, sample(ch, at, 0.0));
                core.advance(ring.seal(ms(at)), &mut out);
                assert_eq!(
                    core.project_overview().trackers[0]
                        .firmware_state
                        .calibration,
                    Some(expected),
                    "{stage:?} at {at}ms"
                );
            }
        }
    }

    #[test]
    fn finished_calibration_expires_without_losing_result_facts_or_logs() {
        let ch = channel(2, 0);
        for (stage, outcome, completed) in [
            (
                TrackerCalibrationEvent::End,
                TrackerCalibrationOutcome::Success,
                true,
            ),
            (
                TrackerCalibrationEvent::End,
                TrackerCalibrationOutcome::Failed,
                false,
            ),
            (
                TrackerCalibrationEvent::Rejected,
                TrackerCalibrationOutcome::Failed,
                false,
            ),
        ] {
            let (mut core, mut ring, mut out) = fixture(ch);
            admit(
                &mut ring,
                40,
                event(
                    ch,
                    40,
                    3,
                    TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
                ),
            );
            admit(
                &mut ring,
                50,
                event(
                    ch,
                    50,
                    4,
                    calibration(
                        TrackerCalibrationEvent::Begin,
                        TrackerCalibrationOutcome::None,
                    ),
                ),
            );
            let notice = calibration(stage, outcome);
            admit(&mut ring, 100, event(ch, 100, 5, notice));
            core.advance(ring.seal(ms(100)), &mut out);
            let key = core.project_overview().trackers[0].key;
            let expected = core.project_overview().trackers[0]
                .firmware_state
                .calibration
                .unwrap();
            assert!(!expected.is_active());
            for at in [1_000, 2_000, 3_099] {
                admit(&mut ring, at, sample(ch, at, 0.0));
                core.advance(ring.seal(ms(at)), &mut out);
            }
            let before = core.project_overview().trackers[0].clone();
            assert_eq!(before.firmware_state.calibration, Some(expected));
            assert_eq!(before.firmware_state.power_phase, None);

            core.advance(ring.seal(ms(3_100)), &mut out);
            let after = core.project_overview().trackers[0].clone();
            assert_eq!(after.firmware_state.calibration, None);
            assert_ne!(after.row_revision, before.row_revision);
            assert_eq!(
                core.tracker_facts(key).unwrap().completed_rest_calibration,
                Some(completed)
            );
            assert!(out.effects.iter().any(|effect| matches!(
                effect,
                EngineEffect::TrackerFirmwareEvent { event, .. } if event.kind == notice
            )));
        }
    }

    #[test]
    fn expired_wom_notice_preserves_deadline_and_eventual_sleeping_status() {
        let ch = channel(2, 0);
        for forced in [false, true] {
            let (mut core, mut ring, mut out) = fixture(ch);
            admit(
                &mut ring,
                100,
                WorldInput::Ingress(IngressEvent::WakeOnMotion {
                    channel: ch,
                    captured_at: CaptureTime(ms(100)),
                    deadline: Some(ms(5_100)),
                }),
            );
            admit(
                &mut ring,
                100,
                event(
                    ch,
                    100,
                    3,
                    TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { forced }),
                ),
            );
            core.advance(ring.seal(ms(100)), &mut out);
            for at in [1_000, 2_000, 3_100, 4_000, 5_300] {
                admit(&mut ring, at, sample(ch, at, 0.0));
                core.advance(ring.seal(ms(at)), &mut out);
                if at >= 3_100 {
                    assert_eq!(
                        core.project_overview().trackers[0]
                            .firmware_state
                            .power_phase,
                        None
                    );
                }
            }
            core.advance(ring.seal(ms(7_400)), &mut out);
            let after = core.project_overview().trackers[0].clone();
            assert_eq!(
                after.status,
                TrackerStatus::Active(ActiveStatus::Sleeping),
                "expiring WillWom must not cancel WOM (forced={forced})"
            );
            assert_eq!(after.firmware_state.power_phase, None);
        }
    }
}

#[test]
fn radio_snapshots_preserve_raw_rssi_and_packet_loss_counters() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let hid_ch = channel(3, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadio {
                wireless_addr: [0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6],
            },
            Some(Bone::UpperChest),
        ),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: hid_ch,
            captured_at: CaptureTime(ms(10)),
            battery_pct: None,
            volts: None,
            temp_c: None,
            rssi_dbm: Some(-46),
        }),
    );
    // -47 dBm is within overview's 2 dBm deadband, but raw radio snapshots must reflect it.
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: hid_ch,
            captured_at: CaptureTime(ms(20)),
            battery_pct: None,
            volts: None,
            temp_c: None,
            rssi_dbm: Some(-47),
        }),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: hid_ch,
            captured_at: CaptureTime(ms(20)),
            received: 95,
            lost: 5,
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);

    let snaps = core.tracker_radio_snapshots();
    assert_eq!(snaps.len(), 1);
    assert!(snaps[0].connected);
    assert_eq!(snaps[0].rssi_dbm, Some(-47));
    assert!((snaps[0].loss_pct.unwrap() - 5.0).abs() < 1e-3);
    assert_eq!(snaps[0].total_packets_received, 95);
    assert_eq!(snaps[0].total_packets_lost, 5);

    admit(&mut ring, 30, close(hid_ch));
    core.advance(ring.seal(ms(30)), &mut out);
    let offline = core.tracker_radio_snapshots();
    assert_eq!(offline.len(), 1);
    assert!(!offline[0].connected);
    assert_eq!(offline[0].rssi_dbm, None);
    assert_eq!(offline[0].loss_pct, None);
    assert_eq!(offline[0].total_packets_received, 95);
    assert_eq!(offline[0].total_packets_lost, 5);
}

#[test]
fn radio_snapshots_keep_error_and_busy_trackers_connected_with_raw_rssi() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let hid_ch = channel(4, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadio {
                wireless_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x77],
            },
            Some(Bone::Hip),
        ),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: hid_ch,
            status: TrackerStatus::Error,
            completed_rest_calibration: Some(false),
        }),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: hid_ch,
            captured_at: CaptureTime(ms(10)),
            battery_pct: None,
            volts: None,
            temp_c: None,
            rssi_dbm: Some(-53),
        }),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    let err_snaps = core.tracker_radio_snapshots();
    assert_eq!(err_snaps.len(), 1);
    assert!(
        err_snaps[0].connected,
        "Error radio trackers still emitting RSSI must remain connected in radio telemetry"
    );
    assert_eq!(err_snaps[0].rssi_dbm, Some(-53));

    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: hid_ch,
            status: TrackerStatus::Busy,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(core.tracker_radio_snapshots()[0].connected);

    admit(
        &mut ring,
        30,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: hid_ch,
            status: TrackerStatus::Active(ActiveStatus::Sleeping),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(30)), &mut out);
    assert!(!core.tracker_radio_snapshots()[0].connected);
}
