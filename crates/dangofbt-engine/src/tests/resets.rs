use super::*;

#[test]
fn same_time_reset_and_sample_apply_in_global_sequence_order() {
    fn solve(reset_first: bool) -> PoseFrame {
        let channel = channel(1, 0);
        let mut ring = AdmissionRing::new(16, 4);
        let mut core = engine();
        let mut out = Collect::default();
        start_driver(&mut ring, 0, channel);
        admit(&mut ring, 0, sample(channel, 0, 0.0));
        core.advance(ring.seal(ms(0)), &mut out);
        assert_eq!(core.next_deadline().as_duration(), ACTIVE_TICK);
        let reset = command(1, Command::Reset(ResetKind::Full));
        let sample = sample(channel, 2, 0.8);
        let [first, second] = if reset_first {
            [reset, sample]
        } else {
            [sample, reset]
        };
        admit(&mut ring, 2, first);
        admit(&mut ring, 2, second);
        core.advance(ring.seal(ms(2)), &mut out);
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                result: Ok(CommandReceipt::Applied { .. }),
                ..
            }
        )));
        assert_eq!(out.poses.len(), 2);
        out.poses[1]
    }

    let reset_first = solve(true);
    let sample_first = solve(false);
    assert_frame_bits(&reset_first, &solve(true));
    assert_frame_bits(&sample_first, &solve(false));
    let bone = Bone::UpperChest.index();
    assert!(
        reset_first.bones[bone]
            .geometric_orientation
            .angle_between(sample_first.bones[bone].geometric_orientation)
            > 0.1
    );
}

#[test]
fn raw_rotation_deg_keeps_raw_attitude_under_mounting_and_full_reset() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [9; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id, None));
    let sample_yxz = |at: u64, pitch_deg: f32, yaw_deg: f32, roll_deg: f32| {
        let orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            roll_deg.to_radians(),
        );
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation: Some(RawRotation::from_wire_xyzw(orientation.xyzw())),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    admit(&mut ring, 0, sample_yxz(0, 15.0, 30.0, -10.0));
    core.advance(ring.seal(ms(0)), &mut out);

    let unassigned = &core.project_overview().trackers[0];
    assert_eq!(unassigned.raw_rotation_deg, Some([15.0, 30.0, -10.0]));
    assert_eq!(unassigned.rotation_deg, Some([15.0, 30.0, -10.0]));

    let tracker = unassigned.key;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(0),
                bone: Some(Bone::Hip),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            2,
            Command::ManualMounting {
                tracker,
                mounting: Rotation::from_euler_yxz(0.0, 45.0_f32.to_radians(), 0.0),
            },
        ),
    );
    admit(&mut ring, 20, sample_yxz(20, 0.0, 30.0, 0.0));
    admit(&mut ring, 20, command(3, Command::Reset(ResetKind::Full)));
    admit(&mut ring, 30, sample_yxz(30, 0.0, 30.0, 0.0));
    core.advance(ring.seal(ms(30)), &mut out);

    let reset_row = &core.project_overview().trackers[0];
    assert_eq!(reset_row.raw_rotation_deg, Some([0.0, 30.0, 0.0]));
    let calibrated = reset_row.rotation_deg.expect("calibrated rotation");
    assert!(
        calibrated.iter().all(|angle| angle.abs() < 0.05),
        "expected calibrated orientation near zero after full reset, got {calibrated:?}"
    );

    admit(&mut ring, 40, sample_yxz(40, 10.0, 50.0, -5.0));
    core.advance(ring.seal(ms(40)), &mut out);

    let moved_row = &core.project_overview().trackers[0];
    assert_eq!(moved_row.raw_rotation_deg, Some([10.0, 50.0, -5.0]));
    assert_ne!(moved_row.rotation_deg, moved_row.raw_rotation_deg);
}

fn register_reference_head(ring: &mut AdmissionRing, head: LiveChannel) {
    admit(ring, 0, open(head, TransportOrigin::Driver));
    admit(
        ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: head,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
}

#[test]
fn yaw_reset_smooth_time_steps_quadratic_ease_and_completes() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let smooth =
        SettingsProfile::from_json(r#"{"resetsConfig": {"yawResetSmoothTime": 0.4}}"#).unwrap();
    core.register_settings_profile("smooth".into(), smooth);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("smooth".into())),
    );

    let ref_ch = channel(1, 0);
    let hip_ch = channel(2, 0);
    register_reference_head(&mut ring, ref_ch);
    admit(&mut ring, 0, open(hip_ch, TransportOrigin::HidV3));
    let hip_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [7; 8],
    };
    admit(&mut ring, 0, registered(hip_ch, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    admit(
        &mut ring,
        2,
        command(
            2,
            Command::AssignTracker {
                tracker: hip_key,
                epoch: core.project_overview().profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let hip_sample = |at: u64, yaw_deg: f32| yaw_sample(hip_ch, at, yaw_deg);
    let hmd_sample = |at: u64| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ref_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };

    admit(&mut ring, 4, hmd_sample(4));
    admit(&mut ring, 4, hip_sample(4, 0.0));
    core.advance(ring.seal(ms(4)), &mut out);

    // Full reset, then first Yaw reset (heading_correction transitions from IDENTITY -> non-identity).
    admit(&mut ring, 10, command(3, Command::Reset(ResetKind::Full)));
    admit(&mut ring, 20, hip_sample(20, 40.0));
    admit(&mut ring, 20, command(4, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(20)), &mut out);

    // Second Yaw reset from non-identity (40 deg rotated -> 90 deg rotated) starts smoothing at t=100ms.
    admit(&mut ring, 100, hip_sample(100, 130.0));
    admit(&mut ring, 100, command(5, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(100)), &mut out);

    let at_start = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    // At t = 0, calibrated yaw is still ~90° (40° offset from 130°).
    let start_yaw = at_start.rotation_deg.unwrap()[1];
    assert!(
        (start_yaw - 90.0).abs() < 0.5,
        "expected yaw near 90 deg at smoothing start, got {start_yaw}"
    );

    // At t = 0.5 (300ms = 100ms + 200ms), t^2 = 0.25 -> 25% of the way from 90° to 0° (~67.5°).
    core.advance(
        SealedAdvance {
            horizon: ms(300),
            events: &[],
        },
        &mut out,
    );
    let at_mid = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    assert!(at_mid.row_revision > at_start.row_revision);
    let mid_yaw = at_mid.rotation_deg.unwrap()[1];
    assert!(
        (mid_yaw - 67.5).abs() < 1.0,
        "expected quadratic ease midpoint near 67.5 deg (t^2 = 0.25), got {mid_yaw}"
    );

    // At t >= 1.0 (500ms = 100ms + 400ms), smoothing completes to 0°.
    core.advance(
        SealedAdvance {
            horizon: ms(500),
            events: &[],
        },
        &mut out,
    );
    let at_end = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    assert!(at_end.row_revision > at_mid.row_revision);
    let end_yaw = at_end.rotation_deg.unwrap()[1];
    assert!(
        end_yaw.abs() < 0.5,
        "expected yaw near 0 deg at smoothing completion, got {end_yaw}"
    );
}

#[test]
fn repeated_supine_leg_lifts_keep_hip_stable_when_drift_returns_after_yaw_reset() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(32, 4);
    let mut out = Collect::default();
    let head = channel(1, 0);
    register_reference_head(&mut ring, head);
    let bones = [
        Bone::LowerChest,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
    ];
    let imu = |i: usize| channel(2, i as u16);
    let id = |i: usize| HardwareTrackerId::HidRadioV3 {
        hardware_id: [i as u8 + 1; 8],
    };
    admit(&mut ring, 0, open(imu(0), TransportOrigin::HidV3));
    for i in 0..bones.len() {
        admit(&mut ring, 0, registered(imu(i), id(i), None));
        admit(&mut ring, 0, sample(imu(i), 0, 0.0));
    }
    let eye = dangofbt_domain::Point::new(0.0, 1.65, 0.0);
    admit(
        &mut ring,
        0,
        sample_pose(head, 0, Some(Rotation::IDENTITY), Some(eye)),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let overview = core.project_overview();
    let key = |i| {
        overview
            .trackers
            .iter()
            .find(|r| r.identity == TrackerIdentity::Persistent(id(i)))
            .unwrap()
            .key
    };
    for (i, bone) in bones.into_iter().enumerate() {
        let tracker = key(i);
        let assign = Command::AssignTracker {
            tracker,
            epoch: overview.profile_epoch,
            bone: Some(bone),
        };
        let mount = Command::ManualMounting {
            tracker,
            mounting: Rotation::IDENTITY,
        };
        admit(&mut ring, 8, command(2 * i as u64 + 1, assign));
        admit(&mut ring, 8, command(2 * i as u64 + 2, mount));
    }
    admit(&mut ring, 8, command(9, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(8)), &mut out);

    let mut at = 8;
    let mut step = |core: &mut TrackingCore, hip_yaw: f32, lift: f32, reset: bool| {
        at += 8;
        let rot = |pitch: f32, yaw: f32| {
            Rotation::from_euler_yxz(pitch.to_radians(), yaw.to_radians(), 0.0)
        };
        let pillow = dangofbt_domain::Point::new(0.0, 0.65, 0.0);
        let chest = rot(85.0, -71.0);
        admit(
            &mut ring,
            at,
            sample_pose(head, at, Some(chest), Some(pillow)),
        );
        let rotations = [
            chest,
            rot(85.0, hip_yaw),
            rot(lift, -71.0),
            rot(109.0, -71.0),
        ];
        for (i, rotation) in rotations.into_iter().enumerate() {
            admit(&mut ring, at, sample_pose(imu(i), at, Some(rotation), None));
        }
        if reset {
            admit(&mut ring, at, command(10, Command::Reset(ResetKind::Yaw)));
        }
        out.poses.clear();
        core.advance(ring.seal(ms(at)), &mut out);
        let pose = out.poses.last().unwrap();
        let knee = pose.bones[Bone::LeftUpperLeg.index()].tail;
        (pose.bones[Bone::Hip.index()], knee.0[1])
    };
    let hip_heading = |core: &TrackingCore| {
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == key(1))
            .unwrap()
            .rotation_deg
            .unwrap()[1]
    };
    for _ in 0..32 {
        step(&mut core, -85.0, 109.0, false);
    }
    assert!((hip_heading(&core) + 85.0).abs() < 0.5);
    step(&mut core, -85.0, 109.0, true);
    for _ in 0..32 {
        step(&mut core, -85.0, 109.0, false);
    }
    assert!((hip_heading(&core) + 71.0).abs() < 0.5);
    for i in 1..=140 {
        step(&mut core, -85.0 - i as f32 * 0.1, 109.0, false);
    }
    for _ in 0..32 {
        step(&mut core, -99.0, 109.0, false);
    }
    assert!((hip_heading(&core) + 85.0).abs() < 0.5);
    let (rest, knee_down) = step(&mut core, -99.0, 109.0, false);
    for _ in 0..2 {
        let mut peak = knee_down;
        for pitch in (109..=160).chain((109..160).rev()) {
            let (hip, knee) = step(&mut core, -99.0, pitch as f32, false);
            assert!(hip.tail.distance(rest.tail) < 0.002, "pitch {pitch}");
            assert!(
                hip.rotation.angle_between(rest.rotation).to_degrees() < 1.0,
                "pitch {pitch}"
            );
            peak = peak.max(knee);
        }
        assert!(peak - knee_down > 0.20);
    }
}

#[test]
fn height_calibration_accepts_a_flat_controller_beside_an_upward_controller() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let head_ch = channel(1, 0);
    let left_ch = channel(1, 1);
    let right_ch = channel(1, 2);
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
    admit(
        &mut ring,
        0,
        registered(
            left_ch,
            HardwareTrackerId::Driver {
                hardware_id: "left".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            right_ch,
            HardwareTrackerId::Driver {
                hardware_id: "right".into(),
            },
            Some(Bone::RightHand),
        ),
    );
    admit(&mut ring, 0, command(1, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(0)), &mut out);

    let upward = Rotation::from_euler_yxz(std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    let flat = Rotation::from_euler_yxz(26.0_f32.to_radians(), 0.0, 0.0);
    for t in (16..=400).step_by(16) {
        admit(
            &mut ring,
            t,
            sample_pose(
                left_ch,
                t,
                Some(upward),
                Some(dangofbt_domain::Point::new(-0.3, 0.09, 0.0)),
            ),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    assert_eq!(
        core.calibration_status().height_status,
        dangofbt_solver::HeightCalibrationStatus::WaitingForControllerPitch
    );
    for t in (416..=800).step_by(16) {
        let jitter = if t % 32 == 0 { 0.007 } else { -0.007 };
        admit(
            &mut ring,
            t,
            sample_pose(
                left_ch,
                t,
                Some(upward),
                Some(dangofbt_domain::Point::new(
                    -0.3,
                    if t < 736 { 0.09 } else { 1.1 },
                    0.0,
                )),
            ),
        );
        admit(
            &mut ring,
            t,
            sample_pose(
                right_ch,
                t,
                Some(flat),
                Some(dangofbt_domain::Point::new(
                    0.3,
                    0.14 + jitter,
                    jitter * 8.0,
                )),
            ),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    assert_eq!(
        core.calibration_status().height_status,
        dangofbt_solver::HeightCalibrationStatus::WaitingForRise
    );
}

#[test]
fn full_reset_while_seated_preserves_prior_floor_level() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let head = channel(1, 0);
    let standing_eye_height = dangofbt_domain::SkeletonProportions::DEFAULT.eye_height().0;

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd-floor-guard".into(),
            },
            Some(Bone::Head),
        ),
    );
    // Standing Full Reset sets floor near +0.10 m.
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.10,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    let calibrated_floor = core.floor_level().0;
    assert!((calibrated_floor - 0.10).abs() < 1e-4);

    // Seated Full Reset (45 cm lower) must preserve the +0.10 m floor rather than dragging it to -0.35 m.
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(
                    0.0,
                    standing_eye_height - 0.35,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 10, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    assert!((core.floor_level().0 - calibrated_floor).abs() < 1e-6);

    // Lying/tilted head full reset near standing height: pre-reset physical tilt must preserve floor
    // even when ResetKind::Full levels virtual attitude.
    let lying = dangofbt_domain::Rotation::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>::from_axis_angle(
        dangofbt_domain::Vector::Z,
        90.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(20)),
                pose_time: PoseTime(ms(20)),
                rotation: Some(RawRotation::from_wire_xyzw(lying.xyzw())),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.45,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 20, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);
    assert!((core.floor_level().0 - calibrated_floor).abs() < 1e-6);
}

#[test]
fn occluded_hmd_full_reset_does_not_overwrite_floor_with_cached_head_position() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let head = channel(1, 0);
    let chest = channel(1, 1);
    let standing_eye_height = dangofbt_domain::SkeletonProportions::DEFAULT.eye_height().0;

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd-occ-floor".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            chest,
            HardwareTrackerId::Driver {
                hardware_id: "chest-occ-floor".into(),
            },
            Some(Bone::UpperChest),
        ),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.10,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 0, sample(chest, 0, 0.0));
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    assert!((core.floor_level().0 - 0.10).abs() < 1e-4);

    // Move HMD to +0.60 m before occluding it; full reset while Occluded must NOT promote
    // cached +0.60 head position into the floor level.
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.60,
                    0.0,
                )),
            },
        }),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: head,
            occluded: true,
        }),
    );
    admit(&mut ring, 10, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    assert!(
        (core.floor_level().0 - 0.10).abs() < 1e-4,
        "occluded HMD reset mutated floor from 0.10 to {}",
        core.floor_level().0
    );
}

#[test]
fn height_calibration_ignores_stalled_lower_controller_on_other_hand_updates() {
    use dangofbt_solver::HeightCalibrationStatus;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let left = channel(1, 0);
    let right = channel(1, 1);

    admit(&mut ring, 0, open(left, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            left,
            HardwareTrackerId::Driver {
                hardware_id: "height-left".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            right,
            HardwareTrackerId::Driver {
                hardware_id: "height-right".into(),
            },
            Some(Bone::RightHand),
        ),
    );
    admit(&mut ring, 0, command(1, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(0)), &mut out);

    let down_rot =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    // One stalled downward sample on LeftHand at y = -0.15 m.
    admit(
        &mut ring,
        16,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: left,
            sample: RawSample {
                captured_at: CaptureTime(ms(16)),
                pose_time: PoseTime(ms(16)),
                rotation: Some(RawRotation::from_wire_xyzw(down_rot.xyzw())),
                accel_mps2: None,
                mag_ut: None,
                position: Some(dangofbt_domain::Point::new(0.0, -0.15, 0.0)),
            },
        }),
    );
    core.advance(ring.seal(ms(16)), &mut out);

    // Subsequent RightHand updates must not clock LeftHand's single stale sample through 300 ms stability.
    for at in (32..=400).step_by(16) {
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: right,
                sample: RawSample {
                    captured_at: CaptureTime(ms(at)),
                    pose_time: PoseTime(ms(at)),
                    rotation: Some(RawRotation::from_wire_xyzw(down_rot.xyzw())),
                    accel_mps2: None,
                    mag_ut: None,
                    position: Some(dangofbt_domain::Point::new(0.0, 0.50, 0.0)),
                },
            }),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }

    assert_ne!(
        core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise,
        "stalled LeftHand sample was falsely stabilized using RightHand timestamps"
    );
    for at in (416..=720).step_by(16) {
        admit(
            &mut ring,
            at,
            sample_pose(
                right,
                at,
                None,
                Some(dangofbt_domain::Point::new(0.0, 0.12, 0.0)),
            ),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }
    assert_eq!(
        core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise
    );
}

#[test]
fn standing_full_reset_after_height_change_keeps_legs_straight_instead_of_sitting() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let head = channel(1, 0);
    let hand = channel(1, 1);
    let l_thigh = channel(2, 0);
    let r_thigh = channel(2, 1);
    let l_shin = channel(2, 2);
    let r_shin = channel(2, 3);
    let hip = channel(2, 4);
    let chest = channel(2, 5);

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(l_thigh, TransportOrigin::Udp));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd-height-sit".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            hand,
            HardwareTrackerId::Driver {
                hardware_id: "ctrl-height-sit".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    for (ch, id, bone) in [
        (chest, "chest", Bone::UpperChest),
        (hip, "hip", Bone::Hip),
        (l_thigh, "l_thigh", Bone::LeftUpperLeg),
        (r_thigh, "r_thigh", Bone::RightUpperLeg),
        (l_shin, "l_shin", Bone::LeftLowerLeg),
        (r_shin, "r_shin", Bone::RightLowerLeg),
    ] {
        admit(
            &mut ring,
            0,
            registered(
                ch,
                HardwareTrackerId::Udp {
                    device_mac_or_host: id.into(),
                    sensor_index: 0,
                },
                Some(bone),
            ),
        );
    }

    // Calibrate VR height at 1.45 m eye height with physical floor at y = 0.0 (FloorSource::Absolute).
    admit(&mut ring, 0, command(1, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(0)), &mut out);
    let down =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    for at in (16..=320).step_by(16) {
        admit(
            &mut ring,
            at,
            sample_pose(
                hand,
                at,
                Some(down),
                Some(dangofbt_domain::Point::new(0.0, 0.0, 0.0)),
            ),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }
    for at in (3360..=4368).step_by(16) {
        admit(
            &mut ring,
            at,
            sample_pose(
                head,
                at,
                Some(Rotation::IDENTITY),
                Some(dangofbt_domain::Point::new(0.0, 1.45, 0.0)),
            ),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }
    assert!((core.floor_level().0 - 0.0).abs() < 1e-4);

    // User switches to an estimated standing height of 1.90 m (eye ~ 1.78 m, +33 cm taller)
    // and then stands upright at head y = 1.45 m and triggers a Full Reset.
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        4400,
        command(
            2,
            Command::ScaleFromStandingHeight {
                metres: 1.90,
                epoch,
            },
        ),
    );
    for ch in [chest, hip, l_thigh, r_thigh, l_shin, r_shin] {
        admit(
            &mut ring,
            4416,
            sample_pose(ch, 4416, Some(Rotation::IDENTITY), None),
        );
    }
    admit(
        &mut ring,
        4416,
        sample_pose(
            head,
            4416,
            Some(Rotation::IDENTITY),
            Some(dangofbt_domain::Point::new(0.0, 1.45, 0.0)),
        ),
    );
    admit(&mut ring, 4416, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(4416)), &mut out);

    // Step one pose frame and verify standing knees stay straight rather than bent into a sitting pose.
    let eye = core.skeleton_proportions().eye_height().0;
    assert!(
        (core.floor_level().0 - (1.45 - eye)).abs() < 1e-4,
        "floor {} did not adjust to standing height {}",
        core.floor_level().0,
        1.45 - eye
    );
    admit(
        &mut ring,
        4432,
        sample_pose(
            head,
            4432,
            Some(Rotation::IDENTITY),
            Some(dangofbt_domain::Point::new(0.0, 1.45, 0.0)),
        ),
    );
    core.advance(ring.seal(ms(4432)), &mut out);
    let pose = out.poses.last().expect("solved standing pose");
    let thigh = pose.bones[Bone::LeftUpperLeg.index()];
    let shin = pose.bones[Bone::LeftLowerLeg.index()];
    let thigh_dir = (thigh.tail - thigh.head).normalize_or_zero();
    let shin_dir = (shin.tail - shin.head).normalize_or_zero();
    assert!(
        thigh_dir.dot(shin_dir) > 0.98,
        "standing full reset collapsed knee into squat/sit: dot={}",
        thigh_dir.dot(shin_dir)
    );
}
