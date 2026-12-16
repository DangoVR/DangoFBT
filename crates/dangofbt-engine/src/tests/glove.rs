use super::*;
use dangofbt_domain::{GlovePhase, Revision};
use dangofbt_state::{DevicesConfig, PersistentSnapshot, UserProfile};

fn hardware(index: u8) -> HardwareTrackerId {
    HardwareTrackerId::HidRadioV3 {
        hardware_id: [index; 8],
    }
}

fn fixture(bones: &[Bone], user: UserProfile) -> (TrackingCore, AdmissionRing) {
    let mut devices = DevicesConfig::default();
    let mut ring = AdmissionRing::new(64, 8);
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::HidV3));
    for (index, &bone) in (1u8..).zip(bones) {
        let id = hardware(index);
        devices.set_assignment(&id, Some(bone));
        admit(
            &mut ring,
            0,
            registered(channel(1, u16::from(index)), id, None),
        );
    }
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(false);
    for key in ["smoothingStrength", "predictionStrength"] {
        settings.set_ui_value_json(key, "0").unwrap();
    }
    settings
        .set_ui_value_json("enforceConstraints", "false")
        .unwrap();
    let snapshot =
        PersistentSnapshot::from_profiles(Revision(0), Default::default(), settings, user, devices);
    (
        TrackingCore::with_snapshot(
            SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
            &snapshot,
        ),
        ring,
    )
}

fn capture(ring: &mut AdmissionRing, at: u64, phase: GlovePhase) {
    admit(
        ring,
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

fn reply(out: &Collect) -> Result<CommandReceipt, CommandError> {
    out.effects
        .iter()
        .rev()
        .find_map(|event| match event {
            EngineEffect::CommandReply { result, .. } => Some(*result),
            _ => None,
        })
        .unwrap()
}

fn saved(out: &Collect) -> &UserProfile {
    out.effects
        .iter()
        .rev()
        .find_map(|event| match event {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.user()),
            _ => None,
        })
        .unwrap()
}

fn pose(ring: &mut AdmissionRing, at: u64, wrist: f32, fingers: &[f32]) {
    admit(ring, at, sample(channel(1, 1), at, wrist));
    for (index, &bend) in (2..).zip(fingers) {
        admit(ring, at, sample(channel(1, index), at, wrist + bend));
    }
}

#[test]
fn hand_coverage_reports_only_fresh_measured_segments_on_each_pose() {
    let mut bones = vec![Bone::LeftHand];
    bones.extend_from_slice(
        &Bone::ALL[Bone::LeftThumbMetacarpal.index()..=Bone::LeftLittleDistal.index()],
    );
    bones.extend([Bone::RightIndexIntermediate, Bone::RightLittleDistal]);
    let (mut core, mut ring) = fixture(&bones, UserProfile::default());
    let mut out = Collect::default();
    pose(&mut ring, 0, 0.2, &[0.1; 17]);
    core.advance(ring.seal(ms(0)), &mut out);
    assert_eq!(
        out.fallback_metas.last().unwrap().hand_coverage,
        [0xffff, 0x4010]
    );

    admit(&mut ring, 10, command(1, Command::SetPauseTracking(true)));
    core.advance(ring.seal(ms(30)), &mut out);
    assert_eq!(out.fallback_metas.last().unwrap().hand_coverage, [0; 2]);
    admit(&mut ring, 40, command(2, Command::SetPauseTracking(false)));
    admit(&mut ring, 220, sample(channel(1, 4), 220, 0.4));
    core.advance(ring.seal(ms(250)), &mut out);
    assert_eq!(out.fallback_metas.last().unwrap().hand_coverage, [4, 0]);
    core.advance(ring.seal(ms(460)), &mut out);
    assert_eq!(out.fallback_metas.last().unwrap().hand_coverage, [0; 2]);
}

#[test]
fn stalled_second_imu_yields_to_inference_and_resumes_at_the_same_angle() {
    let bones = [
        Bone::LeftHand,
        Bone::LeftIndexProximal,
        Bone::LeftIndexDistal,
    ];
    let (mut core, mut ring) = fixture(&bones, UserProfile::default());
    let mut out = Collect::default();
    let observed = |out: &Collect| {
        let bones = &out.poses.last().unwrap().bones;
        let tip = bones[Bone::LeftIndexDistal.index()].rotation;
        (out.fallback_metas.last().unwrap().hand_coverage[0], tip)
    };
    pose(&mut ring, 0, 0.0, &[0.0, 0.75]);
    core.advance(ring.seal(ms(0)), &mut out);
    let (two, measured) = observed(&out);
    assert_eq!(two, 0x8028);

    pose(&mut ring, 190, 0.0, &[0.0]);
    core.advance(ring.seal(ms(200)), &mut out);
    assert_eq!(observed(&out), (two, measured));
    core.advance(ring.seal(ms(220)), &mut out);
    let (one, inferred) = observed(&out);
    assert_eq!(one, 0x8008);
    assert!(inferred.angle_between(measured) > 0.5);
    let pose = &out.poses.last().unwrap().bones;
    assert!(inferred.angle_between(pose[Bone::LeftIndexProximal.index()].rotation) < 1e-4);

    admit(&mut ring, 230, sample(channel(1, 3), 230, 0.75));
    core.advance(ring.seal(ms(240)), &mut out);
    assert_eq!(observed(&out), (two, measured));
}

#[test]
fn fallback_preserves_finger_coverage_but_disabling_tracker_output_withdraws_it() {
    let (mut core, mut ring) = fixture(&[Bone::RightThumbMetacarpal], UserProfile::default());
    let mut out = Collect::default();
    admit(&mut ring, 0, sample(channel(1, 1), 0, 0.2));
    core.advance(ring.seal(ms(0)), &mut out);
    assert_eq!(out.fallback_metas.last().unwrap().hand_coverage, [0, 1]);
    for (at, key, value, expected) in [
        (10, "driverControllerTrackingFallback", true, [0, 1]),
        (50, "driverTrackerOutput", false, [0, 0]),
        (90, "driverTrackerOutput", true, [0, 1]),
        (130, "driverControllerTrackingFallback", false, [0, 1]),
    ] {
        admit(
            &mut ring,
            at,
            command(
                at,
                Command::SetEngineSetting {
                    key: key.into(),
                    json: value.to_string().into(),
                },
            ),
        );
        core.advance(ring.seal(ms(at + 30)), &mut out);
        reply(&out).unwrap();
        assert_eq!(out.fallback_metas.last().unwrap().hand_coverage, expected);
    }
}

#[test]
fn glove_calibration_survives_reload_and_clear_restores_measured_pose() {
    let bones = [
        Bone::LeftHand,
        Bone::LeftIndexIntermediate,
        Bone::LeftThumbDistal,
    ];
    let (mut core, mut ring) = fixture(&bones, UserProfile::default());
    let mut out = Collect::default();
    pose(&mut ring, 0, 0.2, &[0.4, -0.1]);
    capture(&mut ring, 0, GlovePhase::Open);
    pose(&mut ring, 1, -0.6, &[1.2, -1.3]);
    capture(&mut ring, 1, GlovePhase::Fist);
    core.advance(ring.seal(ms(20)), &mut out);
    reply(&out).unwrap();
    let user = UserProfile::from_json(&saved(&out).to_json().unwrap()).unwrap();
    assert_eq!(user.glove.len(), 2);
    let (mut core, mut ring) = fixture(&bones, user);
    let mut out = Collect::default();
    pose(&mut ring, 0, 0.7, &[0.8, -0.1]);
    core.advance(ring.seal(ms(0)), &mut out);
    let frame = &out.poses.last().unwrap().bones;
    let wrist = frame[Bone::LeftHand.index()].rotation;
    for (bone, degrees) in [
        (Bone::LeftIndexProximal, 30.0_f32),
        (Bone::LeftIndexIntermediate, 80.0),
        (Bone::LeftIndexDistal, 105.0),
    ] {
        let local = wrist.inverse() * frame[bone.index()].rotation;
        assert!(
            local.angle_between(Rotation::from_axis_angle(Vector::Z, degrees.to_radians())) < 1e-4,
            "{bone:?}: {local:?}"
        );
    }
    for bone in [
        Bone::LeftThumbMetacarpal,
        Bone::LeftThumbProximal,
        Bone::LeftThumbDistal,
    ] {
        assert!(wrist.angle_between(frame[bone.index()].rotation) < 1e-4);
    }
    let untracked = frame[Bone::LeftRingDistal.index()].rotation;
    let toe = frame[Bone::LeftBigToe.index()].rotation;
    capture(&mut ring, 1, GlovePhase::Clear);
    core.advance(ring.seal(ms(10)), &mut out);
    assert!(saved(&out).glove.is_empty());
    let frame = &out.poses.last().unwrap().bones;
    let local = wrist.inverse() * frame[Bone::LeftIndexIntermediate.index()].rotation;
    assert!(local.angle_between(Rotation::from_axis_angle(Vector::Y, 0.8)) < 1e-4);
    assert_eq!(untracked, frame[Bone::LeftRingDistal.index()].rotation);
    assert_eq!(toe, frame[Bone::LeftBigToe.index()].rotation);
}

#[test]
fn glove_requires_a_fresh_same_side_wrist_and_finger() {
    for bones in [
        &[][..],
        &[Bone::LeftHand],
        &[Bone::RightHand, Bone::LeftLittleDistal],
        &[Bone::LeftHand, Bone::LeftLittleDistal],
    ] {
        let (mut core, mut ring) = fixture(bones, UserProfile::default());
        let mut out = Collect::default();
        if !bones.is_empty() {
            let at = if bones[0] == Bone::RightHand { 250 } else { 0 };
            admit(&mut ring, at, sample(channel(1, 1), at, 0.0));
        }
        if bones.len() == 2 {
            admit(&mut ring, 250, sample(channel(1, 2), 250, 1.0));
        }
        capture(&mut ring, 250, GlovePhase::Open);
        core.advance(ring.seal(ms(250)), &mut out);
        assert!(matches!(reply(&out), Err(CommandError::Precondition(_))));
    }
}

#[test]
fn glove_failed_recapture_preserves_all_previous_segments() {
    let bones = [
        Bone::RightHand,
        Bone::RightMiddleProximal,
        Bone::RightMiddleDistal,
    ];
    let (mut core, mut ring) = fixture(&bones, UserProfile::default());
    let mut out = Collect::default();
    pose(&mut ring, 0, 0.0, &[0.0, 0.0]);
    capture(&mut ring, 0, GlovePhase::Open);
    pose(&mut ring, 1, 0.0, &[0.6, 1.6]);
    capture(&mut ring, 1, GlovePhase::Fist);
    core.advance(ring.seal(ms(10)), &mut out);
    let before = saved(&out).glove.clone();
    assert_eq!(before.len(), 2);
    pose(&mut ring, 11, 0.0, &[0.2, 0.3]);
    capture(&mut ring, 11, GlovePhase::Open);
    pose(&mut ring, 12, 0.3, &[1.2, 0.31]);
    capture(&mut ring, 12, GlovePhase::Fist);
    core.advance(ring.seal(ms(20)), &mut out);
    assert_eq!(
        reply(&out),
        Err(CommandError::Precondition("finger bend too small"))
    );
    out.effects.clear();
    admit(
        &mut ring,
        21,
        command(100, Command::SetErrorReportingConsent { allowed: true }),
    );
    core.advance(ring.seal(ms(21)), &mut out);
    assert_eq!(saved(&out).glove, before);
}

#[test]
fn glove_fist_requires_a_new_finger_reading_and_the_original_tracker() {
    let (mut core, mut ring) = fixture(
        &[Bone::RightHand, Bone::RightLittleDistal, Bone::Hip],
        UserProfile::default(),
    );
    let mut out = Collect::default();
    pose(&mut ring, 0, 0.0, &[0.2]);
    capture(&mut ring, 0, GlovePhase::Open);
    pose(&mut ring, 10, 0.8, &[]);
    capture(&mut ring, 10, GlovePhase::Fist);
    core.advance(ring.seal(ms(10)), &mut out);
    assert!(matches!(reply(&out), Err(CommandError::Precondition(_))));
    let other = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::Hip))
        .unwrap()
        .key;
    admit(
        &mut ring,
        11,
        command(
            20,
            Command::AssignTracker {
                tracker: other,
                bone: Some(Bone::RightLittleDistal),
                epoch: ProfileEpoch(0),
            },
        ),
    );
    admit(&mut ring, 12, sample(channel(1, 3), 12, -0.7));
    capture(&mut ring, 12, GlovePhase::Fist);
    core.advance(ring.seal(ms(12)), &mut out);
    assert!(matches!(reply(&out), Err(CommandError::Precondition(_))));
    assert!(saved(&out).glove.is_empty());
}

#[test]
fn glove_capture_cannot_span_reset_disconnect_profile_switch_or_clear() {
    for case in 0..4 {
        let (mut core, mut ring) = fixture(
            &[Bone::LeftHand, Bone::LeftThumbProximal],
            UserProfile::default(),
        );
        core.register_user_profile("other".to_owned(), UserProfile::default());
        let mut out = Collect::default();
        pose(&mut ring, 0, 0.0, &[0.0]);
        capture(&mut ring, 0, GlovePhase::Open);
        core.advance(ring.seal(ms(0)), &mut out);
        reply(&out).unwrap();
        match case {
            0 => admit(
                &mut ring,
                1,
                command(10, Command::Reset(ResetKind::ClearMounting)),
            ),
            1 => {
                admit(&mut ring, 1, close(channel(1, 0)));
                admit(&mut ring, 1, open(channel(1, 0), TransportOrigin::HidV3));
                for id in [1, 2] {
                    admit(
                        &mut ring,
                        1,
                        registered(channel(1, id.into()), hardware(id), None),
                    );
                }
            }
            2 => admit(
                &mut ring,
                1,
                command(10, Command::SwitchUserProfile("other".into())),
            ),
            _ => capture(&mut ring, 1, GlovePhase::Clear),
        }
        pose(&mut ring, 2, 0.0, &[0.9]);
        admit(
            &mut ring,
            2,
            command(
                11,
                Command::CalibrateGlove {
                    phase: GlovePhase::Fist,
                    epoch: ProfileEpoch(u64::from(case == 2)),
                },
            ),
        );
        core.advance(ring.seal(ms(10)), &mut out);
        assert_eq!(
            reply(&out),
            Err(CommandError::Precondition("open hand capture required")),
            "case {case}"
        );
    }
}
