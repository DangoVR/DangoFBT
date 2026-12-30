use dangofbt_domain::{
    FALLBACK_OBS_LOWER_ARM, FALLBACK_OBS_TORSO, FALLBACK_OBS_UPPER_ARM, FallbackChainTier, Point,
};

use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Test helper sets up UDP registration and assignment in one step"
)]
fn register_and_assign_udp_imu(
    core: &mut TrackingCore,
    out: &mut Collect,
    ring: &mut AdmissionRing,
    at: u64,
    ticket: u64,
    ch: LiveChannel,
    mac: &str,
    bone: Bone,
) {
    admit(ring, at, open(ch, TransportOrigin::Udp));
    admit(
        ring,
        at,
        registered(
            ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: mac.into(),
                sensor_index: 0,
            },
            Some(bone),
        ),
    );
    core.advance(ring.seal(ms(at)), out);
    let overview = core.project_overview();
    let key = overview
        .trackers
        .iter()
        .find(|t| format!("{:?}", t.identity).contains(mac))
        .expect("registered UDP tracker")
        .key;
    admit(
        ring,
        at + 1,
        command(
            ticket,
            Command::AssignTracker {
                tracker: key,
                epoch: overview.profile_epoch,
                bone: Some(bone),
            },
        ),
    );
    core.advance(ring.seal(ms(at + 1)), out);
}

fn register_head_6dof(ring: &mut AdmissionRing, at: u64, ch: LiveChannel) {
    admit(ring, at, open(ch, TransportOrigin::Driver));
    admit(
        ring,
        at,
        registered(
            ch,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-HMD-TEST".into(),
            },
            Some(Bone::Head),
        ),
    );
}

#[test]
fn swap_tracker_assignments_never_displaces_a_third_wrist_tracker() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    for (n, bone) in [(1, Bone::Hip), (2, Bone::LeftHand)] {
        register_and_assign_udp_imu(
            &mut core,
            &mut out,
            &mut ring,
            n * 2,
            n,
            channel(n, 0),
            &format!("AA:00:00:00:00:0{n}"),
            bone,
        );
    }
    let ch = channel(3, 0);
    admit(&mut ring, 6, open(ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        6,
        registered(
            ch,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-CTRL-L".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    core.advance(ring.seal(ms(6)), &mut out);
    let overview = core.project_overview();
    let key = |bone, class| {
        overview
            .trackers
            .iter()
            .find(|row| {
                row.assigned_bone == Some(bone)
                    && dangofbt_state::HandSlotClass::for_identity(&row.identity) == class
            })
            .unwrap()
            .key
    };
    let hip = key(Bone::Hip, dangofbt_state::HandSlotClass::Physical);
    let imu = key(Bone::LeftHand, dangofbt_state::HandSlotClass::Physical);
    let controller = key(Bone::LeftHand, dangofbt_state::HandSlotClass::External);
    let swap = |other| Command::SwapTrackerAssignments {
        tracker: hip,
        bone: Bone::Hip,
        other,
        other_bone: Bone::LeftHand,
        epoch: overview.profile_epoch,
    };
    out.effects.clear();
    admit(&mut ring, 7, command(3, swap(controller)));
    core.advance(ring.seal(ms(7)), &mut out);
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            result: Err(CommandError::Precondition(_)),
            ..
        }
    )));
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
    );
    admit(&mut ring, 8, command(4, swap(imu)));
    core.advance(ring.seal(ms(8)), &mut out);
    let overview = core.project_overview();
    for (key, expected) in [
        (hip, Bone::LeftHand),
        (imu, Bone::Hip),
        (controller, Bone::LeftHand),
    ] {
        let row = overview.trackers.iter().find(|row| row.key == key).unwrap();
        assert_eq!(row.assigned_bone, Some(expected));
    }
}

#[test]
fn strict_three_imu_arm_and_head_6dof_eligibility_and_dependency_tracking() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let head = channel(1, 0);
    let l_upper = channel(2, 0);
    let l_lower = channel(3, 0);
    let l_hand = channel(4, 0);

    register_head_6dof(&mut ring, 0, head);
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        2,
        1,
        l_upper,
        "AA:00:00:00:00:01",
        Bone::LeftUpperArm,
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        6,
        2,
        l_lower,
        "AA:00:00:00:00:02",
        Bone::LeftLowerArm,
    );
    // Deliberately omit LeftHand first.
    admit(
        &mut ring,
        10,
        sample_pose(
            head,
            10,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.0, 1.7, 0.0)),
        ),
    );
    admit(&mut ring, 10, sample(l_upper, 10, 0.0));
    admit(&mut ring, 10, sample(l_lower, 10, 0.0));
    core.advance(ring.seal(ms(10)), &mut out);

    let meta_missing_hand = out.fallback_metas.last().unwrap();
    assert_eq!(
        meta_missing_hand.left.availability,
        FallbackHandAvailability::MissingHandImu
    );

    // Register & assign LeftHand IMU -> NeedsImuCalibration until Full reset.
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        14,
        3,
        l_hand,
        "AA:00:00:00:00:03",
        Bone::LeftHand,
    );
    admit(
        &mut ring,
        18,
        sample_pose(
            head,
            18,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.0, 1.7, 0.0)),
        ),
    );
    admit(&mut ring, 18, sample(l_upper, 18, 0.0));
    admit(&mut ring, 18, sample(l_lower, 18, 0.0));
    admit(&mut ring, 18, sample(l_hand, 18, 0.0));
    core.advance(ring.seal(ms(18)), &mut out);

    assert_eq!(
        out.fallback_metas.last().unwrap().left.availability,
        FallbackHandAvailability::NeedsImuCalibration
    );

    // Run Full reset -> arm becomes Ready with calibration window open.
    admit(&mut ring, 22, command(4, Command::Reset(ResetKind::Full)));
    admit(
        &mut ring,
        22,
        sample_pose(
            head,
            22,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.0, 1.7, 0.0)),
        ),
    );
    admit(&mut ring, 22, sample(l_upper, 22, 0.0));
    admit(&mut ring, 22, sample(l_lower, 22, 0.0));
    admit(&mut ring, 22, sample(l_hand, 22, 0.0));
    core.advance(ring.seal(ms(22)), &mut out);

    let meta_ready = out.fallback_metas.last().unwrap();
    assert_eq!(
        meta_ready.left.availability,
        FallbackHandAvailability::Ready
    );
    assert!(meta_ready.left.calibration_window.is_some());
    assert_eq!(
        meta_ready.left_reduced.chain_tier,
        FallbackChainTier::FullThreeImu
    );
    assert_eq!(
        meta_ready.left_reduced.dependency_bones,
        meta_ready.left.dependency_bones
    );
    assert!(meta_ready.fallback_hands[0].is_some());
    assert_eq!(
        meta_ready.right.availability,
        FallbackHandAvailability::MissingHandImu
    );
    assert_eq!(
        meta_ready
            .left
            .dependency_driver_channels
            .iter()
            .filter(|c| c.is_some())
            .count(),
        1 // Head 6DoF driver channel is the only driver dependency.
    );

    // If Head loses positional 6DoF for >250ms (orientation-only sample), fallback becomes NoPositionalHead.
    admit(
        &mut ring,
        300,
        sample_pose(head, 300, Some(Rotation::IDENTITY), None),
    );
    admit(&mut ring, 300, sample(l_upper, 300, 0.0));
    admit(&mut ring, 300, sample(l_lower, 300, 0.0));
    admit(&mut ring, 300, sample(l_hand, 300, 0.0));
    core.advance(ring.seal(ms(300)), &mut out);

    let meta_no_head_pos = out.fallback_metas.last().unwrap();
    assert_eq!(
        meta_no_head_pos.left_reduced.availability,
        FallbackHandAvailability::NoPositionalHead
    );
    assert!(meta_no_head_pos.fallback_arms[0].is_none());
    assert_eq!(
        meta_no_head_pos.left.availability,
        FallbackHandAvailability::NoPositionalHead
    );
}

#[test]
fn driver_controller_on_hand_appears_in_dependency_driver_channels() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let head = channel(1, 0);
    let r_upper = channel(2, 0);
    let r_lower = channel(3, 0);
    let r_hand_ctrl = channel(4, 0);

    register_head_6dof(&mut ring, 0, head);
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        2,
        1,
        r_upper,
        "BB:00:00:00:00:01",
        Bone::RightUpperArm,
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        6,
        2,
        r_lower,
        "BB:00:00:00:00:02",
        Bone::RightLowerArm,
    );
    admit(&mut ring, 10, open(r_hand_ctrl, TransportOrigin::Driver));
    admit(
        &mut ring,
        10,
        registered(
            r_hand_ctrl,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-CTRL-R".into(),
            },
            Some(Bone::RightHand),
        ),
    );
    admit(
        &mut ring,
        12,
        sample_pose(
            head,
            12,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.0, 1.7, 0.0)),
        ),
    );
    admit(&mut ring, 12, sample(r_upper, 12, 0.0));
    admit(&mut ring, 12, sample(r_lower, 12, 0.0));
    admit(
        &mut ring,
        12,
        sample_pose(
            r_hand_ctrl,
            12,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.3, 1.1, -0.3)),
        ),
    );
    core.advance(ring.seal(ms(12)), &mut out);

    let meta = out.fallback_metas.last().unwrap();
    // With wrist coexistence, a controller alone on RightHand simply reports MissingHandImu
    // (pure-IMU fallback FK never reads the controller lane).
    assert_eq!(
        meta.right.availability,
        FallbackHandAvailability::MissingHandImu
    );
    assert!(
        !meta
            .right
            .dependency_driver_channels
            .contains(&Some(r_hand_ctrl)),
        "coexisting wrist controller must not pollute pure-IMU fallback dependencies: {:?}",
        meta.right.dependency_driver_channels
    );

    // Assigning a Driver tracker to an upstream arm bone (RightUpperArm) DOES create a real
    // Driver dependency and must report DependsOnController + include its channel.
    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let ctrl_key = overview
        .trackers
        .iter()
        .find(|t| {
            matches!(
                &t.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::Driver { hardware_id })
                    if hardware_id.as_ref() == "LHR-CTRL-R"
            )
        })
        .unwrap()
        .key;
    admit(
        &mut ring,
        14,
        command(
            10,
            Command::AssignTracker {
                tracker: ctrl_key,
                epoch,
                bone: Some(Bone::RightUpperArm),
            },
        ),
    );
    admit(
        &mut ring,
        15,
        sample_pose(
            r_hand_ctrl,
            15,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.2, 1.3, -0.2)),
        ),
    );
    core.advance(ring.seal(ms(16)), &mut out);
    let meta = out.fallback_metas.last().unwrap();
    assert!(
        meta.right
            .dependency_driver_channels
            .contains(&Some(r_hand_ctrl)),
        "driver tracker on RightUpperArm must appear in dependency_driver_channels: {:?}",
        meta.right.dependency_driver_channels
    );
    assert_eq!(
        meta.right_reduced.availability,
        FallbackHandAvailability::DependsOnController
    );
    assert_eq!(meta.right_reduced.chain_tier, FallbackChainTier::None);
    assert!(meta.fallback_arms[1].is_none());
    // Assign a physical hand IMU so RightUpperArm is the blocking slot.
    let r_hand_imu = channel(7, 0);
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        18,
        11,
        r_hand_imu,
        "BB:00:00:00:00:03",
        Bone::RightHand,
    );
    admit(&mut ring, 20, sample(r_hand_imu, 20, 0.0));
    core.advance(ring.seal(ms(20)), &mut out);
    let meta = out.fallback_metas.last().unwrap();
    assert_eq!(
        meta.right.availability,
        FallbackHandAvailability::DependsOnController
    );
}

#[test]
fn controller_glove_uses_wrist_then_forearm_and_withdraws_only_unanchored_segments() {
    use dangofbt_domain::{GlovePhase, Revision};
    use dangofbt_state::{DevicesConfig, PersistentSnapshot};

    let mut devices = DevicesConfig::default();
    let mut ring = AdmissionRing::new(64, 8);
    let controller = channel(1, 0);
    admit(&mut ring, 0, open(controller, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            controller,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-GLOVE-L".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(&mut ring, 0, open(channel(2, 0), TransportOrigin::HidV3));
    for (id, bone) in [
        (1_u8, Bone::LeftHand),
        (2, Bone::LeftLowerArm),
        (3, Bone::LeftIndexProximal),
        (4, Bone::LeftMiddleProximal),
    ] {
        let hardware = HardwareTrackerId::HidRadioV3 {
            hardware_id: [id; 8],
        };
        devices.set_assignment(&hardware, Some(bone));
        admit(
            &mut ring,
            0,
            registered(channel(2, u16::from(id)), hardware, None),
        );
    }
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(false);
    for (key, value) in [
        ("smoothingStrength", "0"),
        ("predictionStrength", "0"),
        ("enforceConstraints", "false"),
        ("driverControllerTrackingFallback", "true"),
    ] {
        settings.set_ui_value_json(key, value).unwrap();
    }
    let snapshot = PersistentSnapshot::from_profiles(
        Revision(0),
        Default::default(),
        settings,
        Default::default(),
        devices,
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &snapshot,
    );
    let mut out = Collect::default();
    let optical = |at| {
        sample_pose(
            controller,
            at,
            Some(Rotation::from_euler_yxz(0.0, 0.4, 0.0)),
            Some(Point::new(-0.32, 1.38, -0.44)),
        )
    };
    for (at, phase, angle) in [(0, GlovePhase::Open, 0.6), (1, GlovePhase::Fist, 1.6)] {
        admit(&mut ring, at, optical(at));
        admit(&mut ring, at, sample(channel(2, 3), at, angle));
        admit(
            &mut ring,
            at,
            command(
                at + 1,
                Command::CalibrateGlove {
                    phase,
                    epoch: ProfileEpoch(0),
                },
            ),
        );
    }
    let mut frame = |at, wrist: Option<f32>, arm: Option<f32>, index| {
        if at == 80 || at == 660 {
            admit(
                &mut ring,
                at,
                WorldInput::Ingress(IngressEvent::OcclusionChanged {
                    channel: controller,
                    occluded: at == 80,
                }),
            );
        }
        if !(80..660).contains(&at) {
            admit(&mut ring, at, optical(at));
        }
        for (id, angle) in [(1, wrist), (2, arm), (3, Some(index)), (4, Some(0.0))] {
            if let Some(angle) = angle {
                admit(&mut ring, at, sample(channel(2, id), at, angle));
            }
        }
        core.advance(ring.seal(ms(at)), &mut out);
        let bones = &out.poses.last().unwrap().bones;
        let local = bones[Bone::LeftHand.index()].rotation.inverse()
            * bones[Bone::LeftIndexProximal.index()].rotation;
        (out.fallback_metas.last().unwrap().hand_coverage[0], local)
    };
    let half = Rotation::from_axis_angle(Vector::Z, 30.0_f32.to_radians());
    for at in (20..=740).step_by(20) {
        let (wrist, arm, index) = match at {
            80..=140 => (Some(0.35), Some(-0.2), 1.35),
            160..=400 => (None, Some(0.15), 1.45),
            // Turn back before optical recovery, keeping the half grip throughout.
            420..=640 => (None, None, 1.1 + 0.35 * (640 - at) as f32 / 240.0),
            _ => (Some(0.1), Some(-0.2), 1.1),
        };
        let (coverage, local) = frame(at, wrist, arm, index);
        match at {
            60 | 140 | 660 | 740 => {
                assert_eq!(coverage, 0x8048, "at {at}");
                assert!(local.angle_between(half) < 1e-3, "at {at}: {local:?}");
            }
            400 => {
                assert_eq!(coverage, 0x0048);
                assert!(local.angle_between(half) < 1e-3, "{local:?}");
            }
            640 => assert_eq!(coverage, 0x0040),
            _ => {}
        }
    }
}

#[test]
fn wrist_coexistence_keeps_arm_fk_controller_rotation_and_independent_imu_fallback() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 16);

    let head = channel(1, 0);
    let l_ctrl = channel(1, 1);
    let l_upper = channel(2, 0);
    let l_lower = channel(3, 0);
    let l_hand_imu = channel(4, 0);

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "HMD-COEX".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            l_ctrl,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-COEX-L".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        2,
        2,
        l_upper,
        "CC:00:00:00:00:01",
        Bone::LeftUpperArm,
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        4,
        3,
        l_lower,
        "CC:00:00:00:00:02",
        Bone::LeftLowerArm,
    );
    // Assign physical LeftHand IMU while LeftHand controller is already assigned -> BOTH coexist!
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        6,
        4,
        l_hand_imu,
        "CC:00:00:00:00:03",
        Bone::LeftHand,
    );

    let overview = core.project_overview();
    let left_hand_trackers: Vec<_> = overview
        .trackers
        .iter()
        .filter(|t| t.assigned_bone == Some(Bone::LeftHand))
        .collect();
    assert_eq!(
        left_hand_trackers.len(),
        2,
        "controller and physical hand IMU must both remain assigned to LeftHand"
    );

    // Feed HMD + arm/hand IMUs + healthy 6DoF controller, then run Full reset.
    let head_pos = Point::new(0.0, 1.7, 0.0);
    let ctrl_pos_a = Point::new(-0.32, 1.38, -0.44);
    admit(
        &mut ring,
        10,
        sample_pose(head, 10, Some(Rotation::IDENTITY), Some(head_pos)),
    );
    admit(&mut ring, 10, sample(l_upper, 10, 0.0));
    admit(&mut ring, 10, sample(l_lower, 10, 0.0));
    admit(&mut ring, 10, sample(l_hand_imu, 10, 0.25));
    admit(
        &mut ring,
        10,
        sample_pose(l_ctrl, 10, Some(Rotation::IDENTITY), Some(ctrl_pos_a)),
    );
    core.advance(ring.seal(ms(12)), &mut out);

    admit(&mut ring, 15, command(20, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    let meta_a = *out.fallback_metas.last().unwrap();
    assert!(meta_a.game_wrists[0].is_none());
    assert_eq!(meta_a.left.availability, FallbackHandAvailability::Ready);
    assert!(
        meta_a.left.calibration_window.is_some(),
        "Full reset with coexisting hand IMU must open calibration window"
    );
    assert!(
        !meta_a
            .left
            .dependency_driver_channels
            .contains(&Some(l_ctrl)),
        "fallback dependencies must never include coexisting wrist controller"
    );
    let fk_a = meta_a.fallback_hands[0].expect("pure-IMU FK left hand");
    let [x, y, z] = meta_a.fallback_arms[0].unwrap().elbow_pos;
    let elbow = Point::new(x, y, z);
    let tracked_hand = |out: &Collect| {
        let bones = &out.poses.last().unwrap().bones;
        assert!(bones[Bone::LeftUpperArm.index()].tail.distance(elbow) < 1e-4);
        assert!(bones[Bone::LeftLowerArm.index()].tail.distance(fk_a.head) < 1e-4);
        bones[Bone::LeftHand.index()]
    };
    let hand_a = tracked_hand(&out);

    let ctrl_rot_b = Rotation::from_euler_yxz(0.0, 0.3, 0.0);
    let ctrl_pos_b = Point::new(-0.40, 1.52, -0.28);
    admit(
        &mut ring,
        30,
        sample_pose(head, 30, Some(Rotation::IDENTITY), Some(head_pos)),
    );
    admit(&mut ring, 30, sample(l_upper, 30, 0.0));
    admit(&mut ring, 30, sample(l_lower, 30, 0.0));
    admit(&mut ring, 30, sample(l_hand_imu, 30, 0.25));
    admit(
        &mut ring,
        30,
        sample_pose(l_ctrl, 30, Some(ctrl_rot_b), Some(ctrl_pos_b)),
    );
    core.advance(ring.seal(ms(30)), &mut out);
    core.advance(ring.seal(ms(55)), &mut out);
    core.advance(ring.seal(ms(80)), &mut out);

    let meta_b = *out.fallback_metas.last().unwrap();
    let wrist = meta_b.game_wrists[0].unwrap();
    assert_eq!(wrist.position, ctrl_pos_b);
    assert_eq!(wrist.at, PoseTime(ms(30)));
    let fk_b = meta_b.fallback_hands[0].expect("pure-IMU FK left hand");
    assert_eq!(meta_b.left.source_epoch, meta_a.left.source_epoch);
    assert!(
        fk_b.tail.distance(fk_a.tail) < 1e-4,
        "fallback FK hand must stay invariant when controller moves (delta={})",
        fk_b.tail.distance(fk_a.tail)
    );
    assert!(fk_b.rotation.angle_between(fk_a.rotation) < 1e-3);
    let hand_b = tracked_hand(&out);
    assert!(hand_b.rotation.angle_between(ctrl_rot_b.into_space()) < 1e-3);

    admit(
        &mut ring,
        90,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: l_ctrl,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(100)), &mut out);
    let meta_occ = *out.fallback_metas.last().unwrap();
    assert!(meta_occ.game_wrists[0].is_none());
    assert_eq!(meta_occ.left.availability, FallbackHandAvailability::Ready);
    assert_eq!(meta_occ.left.source_epoch, meta_a.left.source_epoch);
    let occluded = tracked_hand(&out);
    assert!(occluded.tail.distance(fk_a.tail) < 1e-2);
    assert!(occluded.rotation.angle_between(fk_a.rotation) < 1e-3);

    admit(
        &mut ring,
        110,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: l_ctrl,
            occluded: false,
        }),
    );
    core.advance(ring.seal(ms(125)), &mut out);
    assert!(out.fallback_metas.last().unwrap().game_wrists[0].is_none());
    assert!(
        tracked_hand(&out).rotation.angle_between(fk_a.rotation) < 1e-3,
        "clearing occlusion must not restore the stale controller rotation"
    );

    admit(
        &mut ring,
        130,
        sample_pose(l_ctrl, 130, Some(Rotation::IDENTITY), Some(ctrl_pos_a)),
    );
    core.advance(ring.seal(ms(140)), &mut out);
    admit(&mut ring, 150, sample(l_hand_imu, 150, 0.85));
    core.advance(ring.seal(ms(160)), &mut out);
    assert!(tracked_hand(&out).rotation.angle_between(hand_a.rotation) < 1e-3);
    let recovered = out.fallback_metas.last().unwrap().game_wrists[0].unwrap();
    assert_eq!(recovered.position, ctrl_pos_a);
    assert_eq!(recovered.source, wrist.source);
    assert_eq!(recovered.at, PoseTime(ms(130)));
    let rotated = out.fallback_metas.last().unwrap().fallback_hands[0].unwrap();
    assert!((rotated.rotation.angle_between(fk_a.rotation) - 0.6).abs() < 1e-3);

    admit(
        &mut ring,
        170,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: l_ctrl,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(180)), &mut out);
    let lost = out.fallback_metas.last().unwrap();
    assert_eq!(lost.left.availability, FallbackHandAvailability::Ready);
    assert_eq!(lost.left.source_epoch, meta_a.left.source_epoch);
    let fallback = lost.fallback_hands[0].unwrap();
    assert!(fallback.rotation.angle_between(rotated.rotation) < 1e-3);

    core.advance(ring.seal(ms(350)), &mut out);
    assert!(tracked_hand(&out).rotation.angle_between(rotated.rotation) < 1e-3);
}

fn sample_head(ring: &mut AdmissionRing, at: u64) {
    admit(
        ring,
        at,
        sample_pose(
            channel(1, 0),
            at,
            Some(Rotation::IDENTITY),
            Some(Point::new(0.0, 1.7, 0.0)),
        ),
    );
}

fn sample_both_arms(ring: &mut AdmissionRing, at: u64) {
    sample_head(ring, at);
    for id in 2..=7 {
        admit(ring, at, sample(channel(id, 0), at, 0.0));
    }
}

fn calibrated_chain(bones: &[Bone]) -> (TrackingCore, Collect, AdmissionRing) {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 16);
    register_head_6dof(&mut ring, 0, channel(1, 0));
    for (id, &bone) in (2..).zip(bones) {
        register_and_assign_udp_imu(
            &mut core,
            &mut out,
            &mut ring,
            id * 2,
            id,
            channel(id, 0),
            &format!("DD:00:00:00:00:0{id}"),
            bone,
        );
    }
    sample_head(&mut ring, 20);
    for (id, _) in (2..).zip(bones) {
        admit(&mut ring, 20, sample(channel(id, 0), 20, 0.0));
    }
    core.advance(ring.seal(ms(20)), &mut out);
    admit(&mut ring, 24, command(8, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(24)), &mut out);
    (core, out, ring)
}

#[test]
fn reduced_arm_observations_never_grant_a_hand_calibration_window() {
    let bones = [Bone::LeftUpperArm, Bone::LeftLowerArm, Bone::UpperChest];
    for (count, tier, mask) in [
        (1, FallbackChainTier::OneImuUpperArm, FALLBACK_OBS_UPPER_ARM),
        (
            2,
            FallbackChainTier::TwoImuArm,
            FALLBACK_OBS_UPPER_ARM | FALLBACK_OBS_LOWER_ARM,
        ),
        (
            3,
            FallbackChainTier::TwoImuArm,
            FALLBACK_OBS_UPPER_ARM | FALLBACK_OBS_LOWER_ARM | FALLBACK_OBS_TORSO,
        ),
    ] {
        let (_, out, _) = calibrated_chain(&bones[..count]);
        let meta = out.fallback_metas.last().unwrap();
        assert_eq!(
            meta.left.availability,
            FallbackHandAvailability::MissingHandImu
        );
        assert!(meta.left.calibration_window.is_none());
        assert_eq!(
            meta.left_reduced.availability,
            FallbackHandAvailability::Ready
        );
        assert_eq!(meta.left_reduced.chain_tier, tier);
        assert_eq!(meta.left_reduced.has_torso_observation, count == 3);
        assert!(
            meta.left_reduced
                .dependency_driver_channels
                .contains(&Some(channel(1, 0)))
        );
        let anchor = meta.fallback_arms[0].unwrap();
        assert_eq!(anchor.direct_obs_mask, mask);
        assert_eq!(anchor.max_arm_obs_age_ms, 4);
    }
}

#[test]
fn stale_upper_arm_expires_even_with_a_fresh_head_and_forearm() {
    let (mut core, mut out, mut ring) = calibrated_chain(&[Bone::LeftUpperArm, Bone::LeftLowerArm]);
    sample_head(&mut ring, 270);
    admit(&mut ring, 270, sample(channel(3, 0), 270, 0.0));
    core.advance(ring.seal(ms(270)), &mut out);
    let meta = out.fallback_metas.last().unwrap();
    assert_eq!(meta.left_reduced.chain_tier, FallbackChainTier::TwoImuArm);
    assert_eq!(meta.fallback_arms[0].unwrap().max_arm_obs_age_ms, 250);

    core.advance(ring.seal(ms(274)), &mut out);
    let meta = out.fallback_metas.last().unwrap();
    assert_eq!(
        meta.left_reduced.availability,
        FallbackHandAvailability::SourceUnavailable
    );
    assert_eq!(meta.left_reduced.chain_tier, FallbackChainTier::None);
    assert!(meta.fallback_arms[0].is_none());
}

fn calibrated_arms() -> (TrackingCore, Collect, AdmissionRing) {
    let (core, out, ring) = calibrated_chain(&[
        Bone::LeftUpperArm,
        Bone::LeftLowerArm,
        Bone::LeftHand,
        Bone::RightUpperArm,
        Bone::RightLowerArm,
        Bone::RightHand,
    ]);
    let meta = out.fallback_metas.last().unwrap();
    assert!(meta.left.calibration_window.is_some());
    assert!(meta.right.calibration_window.is_some());
    (core, out, ring)
}

fn assert_geometry_invalidated(before: FallbackFrameMeta, after: &FallbackFrameMeta) {
    assert!(after.left_reduced.source_epoch > before.left_reduced.source_epoch);
    assert!(after.right_reduced.source_epoch > before.right_reduced.source_epoch);
    for (old, new) in [(before.left, after.left), (before.right, after.right)] {
        assert!(new.source_epoch > old.source_epoch);
        assert_eq!(new.availability, FallbackHandAvailability::Ready);
        assert!(new.calibration_window.is_none());
    }
}

#[test]
fn automatic_height_completion_invalidates_both_fallback_windows() {
    let (mut core, mut out, mut ring) = calibrated_arms();
    let before = *out.fallback_metas.last().unwrap();
    let hand = channel(1, 1);
    admit(
        &mut ring,
        28,
        registered(
            hand,
            HardwareTrackerId::Driver {
                hardware_id: "LHR-CTRL-L".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(&mut ring, 28, command(9, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(28)), &mut out);
    let down = Rotation::from_two_vectors(Vector::Z.scale(-1.0), Vector::Y.scale(-1.0));
    for at in (44..=348).step_by(16) {
        admit(
            &mut ring,
            at,
            sample_pose(hand, at, Some(down), Some(Point::new(0.0, 0.05, 0.0))),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }
    for at in (364..=4364).step_by(16) {
        sample_both_arms(&mut ring, at);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    assert_eq!(
        core.calibration_status().height_status,
        dangofbt_solver::HeightCalibrationStatus::Done
    );
    assert_geometry_invalidated(before, out.fallback_metas.last().unwrap());
}

#[test]
fn config_import_invalidates_both_fallback_windows_on_commit() {
    let (mut core, mut out, mut ring) = calibrated_arms();
    let floor_before = core.floor_level();
    let before = *out.fallback_metas.last().unwrap();
    let ticket_id = NonZeroU64::new(9).unwrap();
    let mut active_user = dangofbt_state::UserProfile::default();
    active_user.set_user_height(1.9).unwrap();
    admit(
        &mut ring,
        28,
        WorldInput::ImportConfig {
            ticket_id,
            payload: Box::new(crate::ImportedConfigPayload {
                global: Default::default(),
                active_settings: Default::default(),
                active_user,
                devices: Default::default(),
                extra_settings_profiles: Default::default(),
                extra_user_profiles: Default::default(),
                replace_catalog: false,
            }),
        },
    );
    core.advance(ring.seal(ms(28)), &mut out);
    assert_eq!(core.floor_level(), floor_before);
    let pending = out.fallback_metas.last().unwrap();
    assert_eq!(pending.left.source_epoch, before.left.source_epoch);
    assert_eq!(pending.right.source_epoch, before.right.source_epoch);
    admit(
        &mut ring,
        32,
        WorldInput::ConfigImported {
            ticket_id,
            ok: true,
        },
    );
    sample_both_arms(&mut ring, 32);
    core.advance(ring.seal(ms(32)), &mut out);
    assert_geometry_invalidated(before, out.fallback_metas.last().unwrap());
    assert!((core.floor_level().0 - (1.7 - 1.9)).abs() < 1e-5);
}

#[test]
fn reset_and_proportion_invalidation_and_atomic_driver_settings_patch() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let head = channel(1, 0);
    let l_upper = channel(2, 0);
    let l_lower = channel(3, 0);
    let l_hand = channel(4, 0);
    register_head_6dof(&mut ring, 0, head);
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        2,
        1,
        l_upper,
        "CC:00:00:00:00:01",
        Bone::LeftUpperArm,
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        6,
        2,
        l_lower,
        "CC:00:00:00:00:02",
        Bone::LeftLowerArm,
    );
    register_and_assign_udp_imu(
        &mut core,
        &mut out,
        &mut ring,
        10,
        3,
        l_hand,
        "CC:00:00:00:00:03",
        Bone::LeftHand,
    );

    let push_all = |ring: &mut AdmissionRing, at: u64| {
        admit(
            ring,
            at,
            sample_pose(
                head,
                at,
                Some(Rotation::IDENTITY),
                Some(Point::new(0.0, 1.7, 0.0)),
            ),
        );
        admit(ring, at, sample(l_upper, at, 0.0));
        admit(ring, at, sample(l_lower, at, 0.0));
        admit(ring, at, sample(l_hand, at, 0.0));
    };

    push_all(&mut ring, 14);
    core.advance(ring.seal(ms(14)), &mut out);

    // Invalid cross-field UpdateDriverSettings (deadzone >= range) fails atomically.
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        20,
        command(
            4,
            Command::UpdateDriverSettings {
                epoch: Some(epoch),
                patch: DriverSettingsPatch {
                    controller_tracking_fallback: Some(true),
                    controller_tracking_fallback_pose_deadzone: Some(0.5),
                    controller_tracking_fallback_interpolation_range: Some(0.5),
                    ..DriverSettingsPatch::default()
                },
            },
        ),
    );
    push_all(&mut ring, 20);
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(
        !core
            .settings_profile()
            .driver_controller_tracking_fallback()
    );

    // Valid atomic patch enables fallback.
    admit(
        &mut ring,
        30,
        command(
            5,
            Command::UpdateDriverSettings {
                epoch: Some(epoch),
                patch: DriverSettingsPatch {
                    controller_tracking_fallback: Some(true),
                    controller_tracking_fallback_pose_deadzone: Some(0.25),
                    controller_tracking_fallback_interpolation: Some(true),
                    controller_tracking_fallback_interpolation_range: Some(0.60),
                    ..DriverSettingsPatch::default()
                },
            },
        ),
    );
    push_all(&mut ring, 30);
    core.advance(ring.seal(ms(30)), &mut out);
    let settings = core.settings_profile();
    assert!(settings.driver_controller_tracking_fallback());
    assert!((settings.driver_controller_tracking_fallback_pose_deadzone() - 0.25).abs() < 1e-6);
    assert!(
        (settings.driver_controller_tracking_fallback_interpolation_range() - 0.60).abs() < 1e-6
    );
    let m1 = *out.fallback_metas.last().unwrap();

    // Full reset opens a calibration window and increments full_reset_generation.
    admit(&mut ring, 40, command(6, Command::Reset(ResetKind::Full)));
    push_all(&mut ring, 40);
    core.advance(ring.seal(ms(40)), &mut out);
    let m_full = *out.fallback_metas.last().unwrap();
    assert!(m_full.full_reset_generation > m1.full_reset_generation);
    assert_eq!(m_full.left.availability, FallbackHandAvailability::Ready);
    assert!(m_full.left.calibration_window.is_some());

    // Yaw reset does NOT bump left.source_epoch.
    admit(&mut ring, 50, command(7, Command::Reset(ResetKind::Yaw)));
    push_all(&mut ring, 50);
    core.advance(ring.seal(ms(50)), &mut out);
    let m_yaw = *out.fallback_metas.last().unwrap();
    assert_eq!(m_yaw.left.source_epoch, m_full.left.source_epoch);

    // Lower-leg proportion edit does NOT invalidate arm fallback source_epoch.
    admit(
        &mut ring,
        60,
        command(
            8,
            Command::SetBoneProportions {
                updates: Box::new([("UPPER_LEG".into(), 0.44)]),
                reset_to_defaults: false,
                epoch,
            },
        ),
    );
    push_all(&mut ring, 60);
    core.advance(ring.seal(ms(60)), &mut out);
    let m_leg = *out.fallback_metas.last().unwrap();
    assert_eq!(m_leg.left.source_epoch, m_yaw.left.source_epoch);

    // Upper-arm proportion edit DOES invalidate source_epoch.
    admit(
        &mut ring,
        70,
        command(
            9,
            Command::SetBoneProportions {
                updates: Box::new([("UPPER_ARM".into(), 0.35)]),
                reset_to_defaults: false,
                epoch,
            },
        ),
    );
    push_all(&mut ring, 70);
    core.advance(ring.seal(ms(70)), &mut out);
    let m_arm = *out.fallback_metas.last().unwrap();
    assert!(m_arm.left.source_epoch > m_leg.left.source_epoch);

    // Pause sets tracking_paused = true.
    admit(&mut ring, 80, command(10, Command::SetPauseTracking(true)));
    push_all(&mut ring, 80);
    core.advance(ring.seal(ms(80)), &mut out);
    assert!(out.fallback_metas.last().unwrap().tracking_paused);
}
