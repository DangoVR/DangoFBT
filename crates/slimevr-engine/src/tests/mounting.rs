use super::*;

#[test]
fn assignment_and_mounting_persist_without_accepting_stale_profile_epoch() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1, 2, 3, 4, 5, 6],
    };
    admit(&mut ring, 0, open(channel, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(channel, id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let tracker = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        1,
        command(
            1,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(0),
                bone: Some(Bone::Hip),
            },
        ),
    );
    let mounting = Rotation::from_euler_yxz(0.0, 0.8, 0.0);
    admit(
        &mut ring,
        1,
        command(2, Command::ManualMounting { tracker, mounting }),
    );
    admit(
        &mut ring,
        1,
        command(
            3,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(1),
                bone: None,
            },
        ),
    );
    admit(
        &mut ring,
        1,
        command(
            4,
            Command::ManualMountingAtEpoch {
                tracker,
                epoch: ProfileEpoch(1),
                mounting: Rotation::IDENTITY,
            },
        ),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].assigned_bone,
        Some(Bone::Hip)
    );
    let latest_save = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .unwrap();
    let saved = latest_save.devices().tracker(&id).unwrap();
    assert_eq!(saved.body_part, Some(Bone::Hip));
    assert_eq!(saved.mounting_orientation, mounting.xyzw());
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 3
    )));
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 4
    )));
}

#[test]
fn driver_hmd_applies_rotated_intended_bone_offset_and_persists_edits() {
    let mut ring = AdmissionRing::new(16, 4);
    let mut core = engine();
    let mut out = Collect::default();

    let ch = channel(11, 0);
    let hardware_id = HardwareTrackerId::Driver {
        hardware_id: "hmd-offset-test".into(),
    };
    let identity = TrackerIdentity::Persistent(hardware_id.clone());
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: identity.clone(),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                intended_bone_offset: Some([0.0, 0.0, 0.1]),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    // 180 deg rotation about Y maps local +Z (0, 0, 0.1) -> world (0, 0, -0.1).
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 1.0, 0.0, 0.0])),
                position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    let overview = core.project_overview();
    let hmd_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == identity)
        .expect("registered HMD");
    let pos = hmd_row.position_m.expect("adjusted HMD position");
    assert!(
        (pos[0] - 0.0).abs() < 1e-4 && (pos[1] - 1.65).abs() < 1e-4 && (pos[2] + 0.1).abs() < 1e-4
    );

    let head = out
        .poses
        .last()
        .expect("solved frame")
        .head_position
        .expect("solved head position")
        .0;
    assert!(
        (head[0] - 0.0).abs() < 1e-4
            && (head[1] - 1.65).abs() < 1e-4
            && (head[2] + 0.1).abs() < 1e-4
    );

    // Edit the head bone offset live and verify updated pose + durable DevicesConfig persistence.
    admit(
        &mut ring,
        20,
        command(
            1,
            Command::SetTrackerBoneOffset {
                tracker: hmd_row.key,
                epoch: overview.profile_epoch,
                bone: Bone::Head,
                offset: [0.0, 0.02, 0.15],
            },
        ),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            result: Ok(CommandReceipt::Applied { .. }),
            ..
        }
    )));
    let updated_head = out
        .poses
        .last()
        .expect("updated frame")
        .head_position
        .expect("updated head position")
        .0;
    assert!(
        (updated_head[0] - 0.0).abs() < 1e-4
            && (updated_head[1] - 1.67).abs() < 1e-4
            && (updated_head[2] + 0.15).abs() < 1e-4,
        "unexpected updated head position: {updated_head:?}"
    );
    let saved_snapshot = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .expect("scheduled save snapshot");
    let saved = saved_snapshot
        .devices()
        .tracker(&hardware_id)
        .and_then(|c| c.bone_offsets.get(&Bone::Head).copied());
    assert_eq!(saved, Some([0.0, 0.02, 0.15]));
}

#[test]
fn assigning_tracker_sets_upstream_default_manual_mounting_orientation() {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [11; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let tracker = core.project_overview().trackers[0].key;

    let cases: [(
        Bone,
        Rotation<slimevr_domain::SensorSpace, slimevr_domain::BoneSpace>,
    ); 7] = [
        (Bone::Hip, Rotation::IDENTITY),
        (Bone::LowerChest, Rotation::IDENTITY),
        (
            Bone::LeftLowerArm,
            Rotation::from_axis_angle(Vector::Y, FRAC_PI_2),
        ),
        (
            Bone::RightHand,
            Rotation::from_axis_angle(Vector::Y, -FRAC_PI_2),
        ),
        (
            Bone::LeftUpperArm,
            Rotation::from_axis_angle(Vector::Y, 3.0 * FRAC_PI_4),
        ),
        (
            Bone::RightLowerLeg,
            Rotation::from_axis_angle(Vector::Y, -3.0 * FRAC_PI_4),
        ),
        (Bone::Head, Rotation::from_axis_angle(Vector::Y, PI)),
    ];

    for (idx, (bone, expected)) in cases.into_iter().enumerate() {
        let step = (idx + 1) as u64;
        admit(
            &mut ring,
            step,
            command(
                step,
                Command::AssignTracker {
                    tracker,
                    epoch: ProfileEpoch(0),
                    bone: Some(bone),
                },
            ),
        );
        core.advance(ring.seal(ms(step)), &mut out);
        let latest_save = out
            .effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
                _ => None,
            })
            .unwrap();
        let saved = latest_save.devices().tracker(&id).unwrap();
        let actual = saved.mounting_orientation;
        let expected_xyzw = expected.xyzw();
        for axis in 0..4 {
            assert!(
                (actual[axis] - expected_xyzw[axis]).abs() < 1e-5,
                "bone {bone:?}: expected {expected_xyzw:?}, got {actual:?}"
            );
        }
    }
}

#[test]
fn reassigning_reliable_reference_drops_reliable_reference_privileges() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Driver {
        hardware_id: "hmd-ref".into(),
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: TrackerIdentity::Persistent(id),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    let tilted = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.5, 0.0, 0.0);
    admit(
        &mut ring,
        2,
        sample_pose(
            ch,
            2,
            Some(tilted),
            Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
    core.advance(ring.seal(ms(2)), &mut out);

    // While assigned to intended role (Head), full reset preserves raw attitude.
    admit(&mut ring, 4, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(4)), &mut out);
    let key = core.project_overview().trackers[0].key;
    let head_rot = out.poses.last().unwrap().bones[Bone::Head.index()].geometric_orientation;
    assert!(head_rot.angle_between(tilted.into_space()) < 1e-3);

    // Reassign to UpperChest: reliable-reference privileges must be dropped so full reset aligns attitude.
    admit(
        &mut ring,
        6,
        command(
            2,
            Command::AssignTracker {
                tracker: key,
                bone: Some(Bone::UpperChest),
                epoch: ProfileEpoch(0),
            },
        ),
    );
    admit(
        &mut ring,
        8,
        sample_pose(
            ch,
            8,
            Some(tilted),
            Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
    admit(&mut ring, 10, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    core.advance(ring.seal(ms(3100)), &mut out);
    let chest_rot = out.poses.last().unwrap().bones[Bone::UpperChest.index()].geometric_orientation;
    let chest_up = chest_rot.rotate_vector(slimevr_domain::Vector::Y);
    assert!(
        chest_up.0[1] > 0.99,
        "reassigned reference tracker should have attitude calibrated by full reset, got up={chest_up:?}"
    );
}

#[test]
fn reset_tracker_assignments_restores_intended_roles_and_prefers_present_trackers() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let driver_ch = channel(1, 0);
    let hid_ch1 = channel(2, 0);
    let hid_ch2 = channel(2, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(&mut ring, 0, open(hid_ch1, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            driver_ch,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    let id1 = HardwareTrackerId::HidRadio {
        wireless_addr: [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x01],
    };
    let id2 = HardwareTrackerId::HidRadio {
        wireless_addr: [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x02],
    };
    admit(&mut ring, 0, registered(hid_ch1, id1.clone(), None));
    admit(
        &mut ring,
        0,
        registered(hid_ch2, id2.clone(), Some(Bone::Hip)),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let hmd = overview
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::Head))
        .unwrap()
        .key;
    let plain = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id1.clone()))
        .unwrap()
        .key;
    let hip_intended = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id2.clone()))
        .unwrap()
        .key;

    // Move HMD off Head, assign plain tracker to UpperChest, and move hip_intended to LeftFoot.
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hmd,
                epoch,
                bone: Some(Bone::Neck),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            2,
            Command::AssignTracker {
                tracker: plain,
                epoch,
                bone: Some(Bone::UpperChest),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            3,
            Command::AssignTracker {
                tracker: hip_intended,
                epoch,
                bone: Some(Bone::LeftFoot),
            },
        ),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    // Resetting assignments clears plain tracker and restores HMD -> Head and hip_intended -> Hip.
    admit(
        &mut ring,
        20,
        command(4, Command::ResetTrackerAssignments { epoch }),
    );
    core.advance(ring.seal(ms(20)), &mut out);

    let after = core.project_overview();
    let bone_of = |key| {
        after
            .trackers
            .iter()
            .find(|row| row.key == key)
            .and_then(|row| row.assigned_bone)
    };
    assert_eq!(bone_of(hmd), Some(Bone::Head));
    assert_eq!(bone_of(plain), None);
    assert_eq!(bone_of(hip_intended), Some(Bone::Hip));
}

#[test]
fn save_mounting_reset_persists_per_tracker_id_across_restart() {
    let settings =
        SettingsProfile::from_json(r#"{"resetsConfig":{"saveMountingReset":true}}"#).unwrap();
    let initial = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(1),
        slimevr_state::GlobalConfig::default(),
        settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
    };
    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let hip_key = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                bone: Some(Bone::Hip),
                epoch,
            },
        ),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    let raw_sample = |ch, at_ms, q: [f32; 4], pos: Option<[f32; 3]>| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at_ms)),
                pose_time: PoseTime(ms(at_ms)),
                rotation: Some(RawRotation::from_wire_xyzw(q)),
                position: pos.map(|[x, y, z]| slimevr_domain::Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };

    // Standing pose + Full reset, then tilted forward pose + MountingPose reset.
    let hip_standing =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_4);
    admit(
        &mut ring,
        20,
        raw_sample(ch_head, 20, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring,
        20,
        raw_sample(ch_hip, 20, hip_standing.xyzw(), None),
    );
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    // Pitch forward around tracker-local axis to produce a non-identity mounting alignment.
    let hip_ski =
        hip_standing * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, 0.55);
    admit(&mut ring, 40, raw_sample(ch_hip, 40, hip_ski.xyzw(), None));
    admit(
        &mut ring,
        40,
        command(3, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    core.advance(ring.seal(ms(40)), &mut out);

    let saved_snapshot = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
            _ => None,
        })
        .expect("mounting reset should emit ScheduleSave when saveMountingReset is enabled");
    let saved_rot = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.mounting_reset_orientation)
        .expect("mounting_reset_orientation should be persisted when saveMountingReset is enabled");
    let saved_att = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.full_reset_attitude)
        .expect("full_reset_attitude should be persisted when saveMountingReset is enabled");
    let saved_heading = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.heading_correction)
        .expect("heading_correction should be persisted when saveMountingReset is enabled");

    // Verify JSON round-trip preserves fullResetAttitude and headingCorrection.
    let round_tripped_devices =
        slimevr_state::DevicesConfig::from_json(&saved_snapshot.devices().to_json().unwrap())
            .unwrap();
    let rt_cfg = round_tripped_devices.tracker(&hip_id).unwrap();
    assert_eq!(rt_cfg.full_reset_attitude, Some(saved_att));
    assert_eq!(rt_cfg.heading_correction, Some(saved_heading));
    let restart_snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(10),
        saved_snapshot.global().clone(),
        saved_snapshot.settings().clone(),
        saved_snapshot.user().clone(),
        round_tripped_devices,
    );

    // Restart with the saved snapshot: same tracker ID restores mounting + full/yaw alignment.
    let mut restarted = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &restart_snapshot,
    );
    let mut out2 = Collect::default();
    let mut ring2 = AdmissionRing::new(32, 4);
    let ch_same = channel(3, 0);
    let ch_other = channel(3, 1);
    let ch_head2 = channel(4, 0);
    let other_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x66, 0x55, 0x44, 0x33, 0x22, 0x11],
    };
    admit(&mut ring2, 0, open(ch_head2, TransportOrigin::Driver));
    admit(&mut ring2, 0, open(ch_same, TransportOrigin::HidLegacy));
    admit(
        &mut ring2,
        0,
        registered(
            ch_head2,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring2, 0, registered(ch_same, hip_id.clone(), None));
    admit(&mut ring2, 0, registered(ch_other, other_id.clone(), None));
    // Feed the same tilted sample to both trackers; only `hip_id` has the restored calibration.
    admit(
        &mut ring2,
        10,
        raw_sample(ch_head2, 10, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring2,
        10,
        raw_sample(ch_same, 10, hip_ski.xyzw(), None),
    );
    admit(
        &mut ring2,
        10,
        raw_sample(ch_other, 10, hip_ski.xyzw(), None),
    );
    restarted.advance(ring2.seal(ms(10)), &mut out2);

    let restarted_overview = restarted.project_overview();
    let same_row = restarted_overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap();
    let other_row = restarted_overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(other_id.clone()))
        .unwrap();
    assert_eq!(same_row.assigned_bone, Some(Bone::Hip));
    assert_eq!(other_row.assigned_bone, None);
    assert_ne!(saved_rot, [0.0, 0.0, 0.0, 1.0]);
    assert_ne!(
        same_row.rotation_deg, other_row.rotation_deg,
        "restored calibration should distinguish same tracker ID from a new tracker ID"
    );

    // Yaw reset succeeds immediately after restart without requiring a Full reset.
    admit(&mut ring2, 20, command(10, Command::Reset(ResetKind::Yaw)));
    // Mounting calibration still requires a fresh Full reset.
    admit(
        &mut ring2,
        20,
        command(11, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    restarted.advance(ring2.seal(ms(20)), &mut out2);

    let yaw_reply = out2.effects.iter().find_map(|effect| match effect {
        EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 10 => Some(result),
        _ => None,
    });
    assert!(
        matches!(yaw_reply, Some(Ok(_))),
        "Yaw reset should succeed immediately after restart when full_reset_attitude was restored: {yaw_reply:?}"
    );
    let mount_reply = out2.effects.iter().find_map(|effect| match effect {
        EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 11 => Some(result),
        _ => None,
    });
    assert!(
        matches!(
            mount_reply,
            Some(Err(CommandError::Precondition("full reset required")))
        ),
        "MountingPose should still require a fresh Full reset after restart: {mount_reply:?}"
    );
}
