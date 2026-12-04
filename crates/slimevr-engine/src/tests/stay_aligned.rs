use super::*;

fn registered_with_mag(
    channel: LiveChannel,
    id: HardwareTrackerId,
    bone: Option<Bone>,
    imu_type: u16,
    has_mag: bool,
    mag_enabled: bool,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::TrackerRegistered {
        channel,
        identity: TrackerIdentity::Persistent(id),
        meta: TrackerHardwareMeta {
            imu_type,
            board_type: 0,
            mcu_type: 0,
            firmware: "test".into(),
            intended_role: bone,
            reliable_reference: false,
            has_mag,
            mag_enabled,
            ..TrackerHardwareMeta::default()
        },
    })
}

#[test]
fn sample_updates_axis_telemetry_rate_and_stay_aligned_lock() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("locked".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("locked".into())),
    );
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            },
            None,
        ),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let initial = core.project_overview();
    assert_eq!(initial.trackers[0].rotation_deg, Some([0.0; 3]));
    assert!(!initial.trackers[0].stay_aligned_locked);

    let pose = |at, rotation, acceleration| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: tracker,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation,
                position: None,
                accel_mps2: acceleration,
                mag_ut: None,
            },
        })
    };
    let rotation = |pitch: f32, yaw: f32, roll: f32| {
        let orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch.to_radians(),
            yaw.to_radians(),
            roll.to_radians(),
        );
        RawRotation::from_wire_xyzw(orientation.xyzw())
    };
    admit(
        &mut ring,
        1001,
        pose(1001, Some(rotation(0.5, -0.25, 1.0)), Some(Vector::X)),
    );
    core.advance(ring.seal(ms(1001)), &mut out);
    let resting = core.project_overview();
    let row = &resting.trackers[0];
    assert!(row.row_revision > initial.trackers[0].row_revision);
    assert_eq!(row.rotation_deg, Some([0.5, -0.25, 1.0]));
    assert_eq!(row.accel_mps2, Some([1.0, 0.0, 0.0]));
    assert!(row.stay_aligned_locked);
    assert_eq!(row.tps, 2);

    admit(&mut ring, 1002, pose(1002, None, Some(Vector::Y)));
    core.advance(ring.seal(ms(1002)), &mut out);
    let updated = core.project_overview();
    assert!(updated.trackers[0].row_revision > row.row_revision);
    assert_eq!(updated.trackers[0].rotation_deg, row.rotation_deg);
    assert_eq!(updated.trackers[0].accel_mps2, Some([0.0, 1.0, 0.0]));

    admit(
        &mut ring,
        1003,
        pose(1003, Some(rotation(10.0, -20.0, 30.0)), None),
    );
    core.advance(ring.seal(ms(1003)), &mut out);
    let moving = core.project_overview();
    assert_eq!(moving.trackers[0].rotation_deg, Some([10.0, -20.0, 30.0]));
    assert_eq!(
        moving.trackers[0].accel_mps2,
        updated.trackers[0].accel_mps2
    );
    assert!(!moving.trackers[0].stay_aligned_locked);
}

#[test]
fn relaxed_pose_recordings_keep_their_terminal_result_until_the_next_start() {
    use crate::StayAlignedRecordingPhase::{Cancelled, Completed, Failed, Running};
    use slimevr_domain::StayAlignedPreset::{SittingChair, Standing};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    for row in &core.project_overview().trackers {
        admit(
            &mut ring,
            1,
            command(
                2,
                Command::ManualMounting {
                    tracker: row.key,
                    mounting: Rotation::from_euler_yxz(0.0, 0.1, 0.0),
                },
            ),
        );
    }
    for at in [1, 1003] {
        for index in 0..bones.len() {
            let yaw = if index == 1 { 0.12 } else { 0.0 };
            admit(
                &mut ring,
                at,
                sample(
                    channel(1, index as u16),
                    at,
                    yaw + 0.001 * at as f32 / 1003.0,
                ),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    let start = |pose| Command::StayAlignedRecordPose { pose };
    let status = |core: &TrackingCore| core.calibration_status().stay_aligned_recording.unwrap();
    let mut run = |core: &mut TrackingCore, at, cmd| {
        admit(&mut ring, at, command(at, cmd));
        core.advance(ring.seal(ms(at)), &mut out);
    };
    run(&mut core, 1004, start(Standing));
    let first = status(&core);
    assert_eq!(first.phase, Running);
    run(&mut core, 1005, Command::CancelStayAlignedPoseRecording);
    assert_eq!(
        status(&core),
        crate::StayAlignedRecordingState {
            phase: Cancelled,
            ..first
        }
    );
    run(&mut core, 1006, start(Standing));
    for index in 0..bones.len() {
        let yaw = if index == 1 { 0.12 } else { 0.0 };
        admit(
            &mut ring,
            3500,
            sample(channel(1, index as u16), 3500, yaw + 0.001),
        );
    }
    core.advance(ring.seal(ms(3500)), &mut out);
    // Advancing to the countdown deadline records the settled standing pose.
    core.advance(ring.seal(ms(4006)), &mut out);
    let second = status(&core);
    assert_eq!(
        (second.id, second.pose, second.phase),
        (first.id + 1, Standing, Completed)
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect, EngineEffect::ScheduleSave { snapshot, .. }
            if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|pose|
                pose.recorded && pose.enabled && pose.upper_leg_angle_in_deg.abs() > 1.0)
    )));
    admit(&mut ring, 4007, command(5, start(SittingChair)));
    core.advance(ring.seal(ms(17007)), &mut out);
    let third = status(&core);
    assert_eq!((third.id, third.pose), (first.id + 2, SittingChair));
    assert!(matches!(third.phase, Failed(Some(_))));
}

#[test]
fn relaxed_pose_recording_clamps_excessive_inward_leg_angles() {
    use crate::StayAlignedRecordingPhase::Completed;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("clamp-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    // Pigeon-toed / crossed inward: Left -25 deg, Right +25 deg -> raw -25 deg, clamped to -5 deg.
    let yaws = [
        0.0_f32,
        (-25.0_f32).to_radians(),
        25.0_f32.to_radians(),
        (-20.0_f32).to_radians(),
        20.0_f32.to_radians(),
    ];
    for (at, eps) in [(1_u64, 0.0_f32), (1500, 0.001), (3500, 0.0015)] {
        for (index, yaw) in yaws.into_iter().enumerate() {
            admit(
                &mut ring,
                at,
                sample(channel(1, index as u16), at, yaw + eps),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        3501,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(3501)), &mut out);
    for (index, yaw) in yaws.into_iter().enumerate() {
        admit(
            &mut ring,
            5500,
            sample(channel(1, index as u16), 5500, yaw + 0.002),
        );
    }
    core.advance(ring.seal(ms(5500)), &mut out);
    core.advance(ring.seal(ms(6501)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed
    );
    let saved = out
        .effects
        .iter()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => {
                snapshot.user().stay_aligned_poses.get("STANDING")
            }
            _ => None,
        })
        .expect("saved STANDING pose");
    assert!((saved.upper_leg_angle_in_deg - (-5.0)).abs() < 1e-2);
    assert!((saved.lower_leg_angle_in_deg - (-5.0)).abs() < 1e-2);
}

#[test]
fn relaxed_pose_recording_ignores_positional_hmd_and_controllers() {
    use crate::StayAlignedRecordingPhase::Running;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let imu_bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    // Register positional HMD and controller (they keep needs_mounting_reset = true).
    for (idx, bone) in [(0_u16, Bone::Head), (1_u16, Bone::LeftHand)] {
        let ch = channel(1, idx);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("pos-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(
            &mut ring,
            0,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(0)),
                    pose_time: PoseTime(ms(0)),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    // Register and calibrate the 5 IMU torso/leg trackers.
    for (offset, bone) in imu_bones.into_iter().enumerate() {
        let ch = channel(1, (offset + 2) as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("imu-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    for row in &core.project_overview().trackers {
        if matches!(row.assigned_bone, Some(Bone::Head | Bone::LeftHand)) {
            continue;
        }
        admit(
            &mut ring,
            1,
            command(
                2,
                Command::ManualMounting {
                    tracker: row.key,
                    mounting: Rotation::from_euler_yxz(0.0, 0.1, 0.0),
                },
            ),
        );
    }
    admit(
        &mut ring,
        2,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let state = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(state.pose, Standing);
    assert_eq!(state.phase, Running);
}

#[test]
fn stay_aligned_overview_reports_zero_deg_and_rest_lock_across_driver_and_disabled_states() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let imu = channel(1, 0);
    let hmd = channel(2, 0);

    // Stay Aligned defaults to disabled; both unassigned IMU trackers and VR Driver devices
    // must still expose `0.0°` and live resting lock state matching upstream DataFeed.
    admit(&mut ring, 0, open(imu, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            imu,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [9; 8],
            },
            None,
        ),
    );
    admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-serial".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(&mut ring, 0, sample(imu, 0, 0.0));
    admit(&mut ring, 0, sample(hmd, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);

    let initial = core.project_overview();
    assert_eq!(initial.trackers.len(), 2);
    for row in initial.trackers.iter() {
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert!(!row.stay_aligned_locked);
    }

    // After >1s within 2° of anchor, both unassigned IMU and Head lock at 0.0°.
    let tiny = RawRotation::from_wire_xyzw(
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.005, -0.004, 0.003).xyzw(),
    );
    for ch in [imu, hmd] {
        admit(
            &mut ring,
            1_050,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(1_050)),
                    pose_time: PoseTime(ms(1_050)),
                    rotation: Some(tiny),
                    position: (ch == hmd).then_some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    core.advance(ring.seal(ms(1_050)), &mut out);
    let resting = core.project_overview();
    for row in resting.trackers.iter() {
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert!(row.stay_aligned_locked);
    }

    // Full reset unlocks resting state while keeping `0.0°` on connected trackers.
    admit(
        &mut ring,
        1_100,
        command(1, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(1_100)), &mut out);
    let after_reset = core.project_overview();
    let hmd_row = after_reset
        .trackers
        .iter()
        .find(|r| r.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(hmd_row.stay_aligned_yaw_deg, Some(0.0));
    assert!(!hmd_row.stay_aligned_locked);

    // Closing the session clears disconnected trackers back to `None` / `false`.
    admit(&mut ring, 1_200, close(hmd));
    core.advance(ring.seal(ms(1_200)), &mut out);
    let after_close = core.project_overview();
    let hmd_closed = after_close
        .trackers
        .iter()
        .find(|r| r.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(hmd_closed.status, TrackerStatus::Disconnected);
    assert_eq!(hmd_closed.stay_aligned_yaw_deg, None);
    assert!(!hmd_closed.stay_aligned_locked);
}

#[test]
fn stay_aligned_runs_when_mag_is_supported_but_disabled_and_skips_when_enabled() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let disabled_ch = channel(1, 0);
    let enabled_ch = channel(1, 1);
    let disabled_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [2; 8],
    };
    let enabled_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [3; 8],
    };
    admit(&mut ring, 0, open(disabled_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            disabled_ch,
            disabled_id.clone(),
            Some(Bone::Hip),
            16,
            true,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            enabled_ch,
            enabled_id.clone(),
            Some(Bone::LeftUpperLeg),
            16,
            true,
            true,
        ),
    );
    for ch in [disabled_ch, enabled_ch] {
        admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);

    // After >1s within 2°, both trackers enter Resting at yaw 0°.
    for ch in [disabled_ch, enabled_ch] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    core.advance(ring.seal(ms(1_100)), &mut out);

    // Drift 1° while still resting, across several alternating samples so Stay Aligned advances.
    for (t, deg) in [(1_500, 1.0), (2_500, 1.01), (3_500, 1.02)] {
        for ch in [disabled_ch, enabled_ch] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
    }
    core.advance(ring.seal(ms(3_500)), &mut out);

    let overview = core.project_overview();
    let disabled_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(disabled_id.clone()))
        .unwrap();
    let enabled_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(enabled_id.clone()))
        .unwrap();
    assert!(disabled_row.stay_aligned_locked);
    assert!(
        disabled_row
            .stay_aligned_yaw_deg
            .is_some_and(|yaw| yaw < -0.1),
        "expected negative yaw correction when mag_enabled=false, got {:?}",
        disabled_row.stay_aligned_yaw_deg
    );
    assert!(enabled_row.stay_aligned_locked);
    assert_eq!(enabled_row.stay_aligned_yaw_deg, Some(0.0));
}

#[test]
fn stay_aligned_reregistering_updates_yaw_rate_and_facts_imu_type() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [4; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(ch, id.clone(), Some(Bone::UpperChest), 18, true, true),
    );
    admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    admit(&mut ring, 1_500, yaw_sample(ch, 1_500, 1.0));
    admit(&mut ring, 2_500, yaw_sample(ch, 2_500, 1.01));
    core.advance(ring.seal(ms(2_500)), &mut out);

    let key = core.project_overview().trackers[0].key;
    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(18));
    assert_eq!(
        core.project_overview().trackers[0].stay_aligned_yaw_deg,
        Some(0.0)
    );

    // Re-register the same channel/identity with mag disabled and IMU 16 (ICM45686).
    admit(
        &mut ring,
        2_600,
        registered_with_mag(ch, id.clone(), Some(Bone::UpperChest), 16, true, false),
    );
    admit(&mut ring, 3_000, yaw_sample(ch, 3_000, 1.02));
    admit(&mut ring, 4_000, yaw_sample(ch, 4_000, 1.03));
    admit(&mut ring, 5_000, yaw_sample(ch, 5_000, 1.04));
    core.advance(ring.seal(ms(5_000)), &mut out);

    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(16));
    let yaw = core.project_overview().trackers[0].stay_aligned_yaw_deg;
    assert!(
        yaw.is_some_and(|v| v < -0.1),
        "expected Stay Aligned to activate after metadata update, got {yaw:?}"
    );

    // Re-register with mag enabled again: accumulation resets to 0.0° immediately.
    admit(
        &mut ring,
        5_100,
        registered_with_mag(ch, id, Some(Bone::UpperChest), 16, true, true),
    );
    core.advance(ring.seal(ms(5_100)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].stay_aligned_yaw_deg,
        Some(0.0)
    );
}

#[test]
fn continuity_gap_does_not_unlock_resting_trackers_in_session() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch0,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [5; 8],
            },
            Some(Bone::UpperChest),
            16,
            false,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch1,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [6; 8],
            },
            Some(Bone::Hip),
            16,
            false,
            false,
        ),
    );
    admit(&mut ring, 0, yaw_sample(ch0, 0, 0.0));
    admit(&mut ring, 0, yaw_sample(ch1, 0, 0.0));
    admit(&mut ring, 1_100, yaw_sample(ch0, 1_100, 0.01));
    admit(&mut ring, 1_100, yaw_sample(ch1, 1_100, 0.01));
    core.advance(ring.seal(ms(1_100)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.stay_aligned_locked)
    );

    admit(
        &mut ring,
        1_200,
        WorldInput::Ingress(IngressEvent::ContinuityGap {
            session: ch0.session,
            channel: Some(ch0),
            dropped_packets: std::num::NonZeroU16::new(2).unwrap(),
        }),
    );
    core.advance(ring.seal(ms(1_200)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.stay_aligned_locked)
    );
}

#[test]
fn stay_aligned_invalidated_on_manual_and_assignment_mounting() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch0,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [10; 8],
            },
            Some(Bone::Hip),
            16,
            false,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch1,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [11; 8],
            },
            Some(Bone::UpperChest),
            16,
            false,
            false,
        ),
    );
    for ch in [ch0, ch1] {
        admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);

    // Lock both trackers at rest and drift slightly so Stay Aligned accumulates yaw.
    for ch in [ch0, ch1] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    for (t, deg) in [(1_500, 1.0), (2_500, 1.01), (3_500, 1.02)] {
        for ch in [ch0, ch1] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
    }
    core.advance(ring.seal(ms(3_500)), &mut out);

    let before = core.project_overview();
    let k0 = before.trackers[0].key;
    let k1 = before.trackers[1].key;
    assert!(before.trackers[0].stay_aligned_locked);
    assert!(before.trackers[0].stay_aligned_yaw_deg.unwrap().abs() > 0.05);
    assert!(before.trackers[1].stay_aligned_locked);

    // Manual mounting invalidates Stay Aligned on k0.
    admit(
        &mut ring,
        3_600,
        command(
            2,
            Command::ManualMounting {
                tracker: k0,
                mounting: Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2),
            },
        ),
    );
    core.advance(ring.seal(ms(3_600)), &mut out);
    let after_manual = core.project_overview();
    let row0 = after_manual.trackers.iter().find(|r| r.key == k0).unwrap();
    assert!(!row0.stay_aligned_locked);
    assert_eq!(row0.stay_aligned_yaw_deg, Some(0.0));

    // Assigning k1 to another bone (applying default_manual_mounting) invalidates Stay Aligned on k1.
    admit(
        &mut ring,
        3_700,
        command(
            3,
            Command::AssignTracker {
                tracker: k1,
                epoch: after_manual.profile_epoch,
                bone: Some(Bone::LeftLowerLeg),
            },
        ),
    );
    core.advance(ring.seal(ms(3_700)), &mut out);
    let after_assign = core.project_overview();
    let row1 = after_assign.trackers.iter().find(|r| r.key == k1).unwrap();
    assert!(!row1.stay_aligned_locked);
    assert_eq!(row1.stay_aligned_yaw_deg, Some(0.0));
}

#[test]
fn stay_aligned_recording_respects_mounting_method_and_retains_specific_failure_reasons() {
    use crate::StayAlignedRecordingFailure::{NotCalibrated, WrongPose};
    use crate::StayAlignedRecordingPhase::{Failed, Running};
    use slimevr_domain::StayAlignedPreset::{SittingChair, Standing};

    let mut pose_settings = SettingsProfile::default();
    pose_settings.set_mounting_method(slimevr_state::MountingMethod::Pose);
    let pose_snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        pose_settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut pose_solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    pose_solver.options.smoothing_strength = 0.0;
    pose_solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(pose_solver, &pose_snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    // Default mounting method is Pose (reset_mounting_feet = false): unmounted trackers fail with NotCalibrated.
    admit(
        &mut ring,
        1,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    let failed_pose = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(failed_pose.failure, Some(NotCalibrated));
    assert!(matches!(failed_pose.phase, Failed(Some(_))));

    // Switching to Manual mounting allows recording after full reset without mounting reset.
    let mut manual_settings = SettingsProfile::default();
    manual_settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let manual_snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        manual_settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut manual_solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    manual_solver.options.smoothing_strength = 0.0;
    manual_solver.options.prediction_strength = 0.0;
    let mut manual_core = TrackingCore::with_snapshot(manual_solver, &manual_snapshot);
    let mut ring = AdmissionRing::new(32, 4);
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-manual-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    manual_core.advance(ring.seal(ms(0)), &mut out);
    admit(
        &mut ring,
        2,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    manual_core.advance(ring.seal(ms(2)), &mut out);
    let running_manual = manual_core
        .calibration_status()
        .stay_aligned_recording
        .unwrap();
    assert_eq!(running_manual.phase, Running);
    assert_eq!(running_manual.failure, None);

    // Settle trackers in Standing pose, then request SittingChair and let it time out -> WrongPose.
    for at in [10, 1020] {
        for index in 0..bones.len() {
            admit(
                &mut ring,
                at,
                sample(channel(1, index as u16), at, 0.001 * at as f32 / 1020.0),
            );
        }
        manual_core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(5, Command::StayAlignedRecordPose { pose: SittingChair }),
    );
    manual_core.advance(ring.seal(ms(1030)), &mut out);
    for at in [5000, 9000, 13000] {
        for index in 0..bones.len() {
            admit(&mut ring, at, sample(channel(1, index as u16), at, 0.001));
        }
        manual_core.advance(ring.seal(ms(at)), &mut out);
    }
    manual_core.advance(ring.seal(ms(14030)), &mut out);
    let wrong_pose = manual_core
        .calibration_status()
        .stay_aligned_recording
        .unwrap();
    assert_eq!(wrong_pose.failure, Some(WrongPose));
    assert_eq!(
        wrong_pose.phase,
        Failed(Some(WrongPose.message().to_owned()))
    );
}

#[test]
fn stay_aligned_recording_rejects_sideways_foot_without_zeroing_saved_angle_and_requires_fresh_rotations()
 {
    use crate::StayAlignedRecordingFailure::WrongPose;
    use crate::StayAlignedRecordingPhase::{Completed, Failed, Running};
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 2.0,
            lower_leg_angle_in_deg: 3.0,
            foot_angle_in_deg: 14.5,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-foot-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    let rolled_sideways =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, 90.0_f32.to_radians());
    let feed_all =
        |ring: &mut AdmissionRing, at: u64, roll_right_foot: bool, include_right_shin: bool| {
            for (index, bone) in bones.into_iter().enumerate() {
                if !include_right_shin && bone == Bone::RightLowerLeg {
                    continue;
                }
                let base = if roll_right_foot && bone == Bone::RightFoot {
                    rolled_sideways
                } else {
                    Rotation::IDENTITY
                };
                let jitter = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                    0.0,
                    0.0002 * ((at % 7) as f32 + 1.0),
                    0.0,
                );
                let rot = jitter * base;
                admit(
                    ring,
                    at,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: channel(1, index as u16),
                        sample: RawSample {
                            captured_at: CaptureTime(ms(at)),
                            pose_time: PoseTime(ms(at)),
                            rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                            position: None,
                            accel_mps2: None,
                            mag_ut: None,
                        },
                    }),
                );
            }
        };

    // Settle resting state with RightFoot rolled sideways (invalid yaw).
    for at in [10, 1020] {
        feed_all(&mut ring, at, true, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);
    for at in [3500, 7500, 11500, 13800] {
        feed_all(&mut ring, at, true, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(14030)), &mut out);
    let rec = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(rec.failure, Some(WrongPose));
    assert!(matches!(rec.phase, Failed(Some(_))));
    assert!(
        !out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ScheduleSave { snapshot, .. }
                if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|p| p.foot_angle_in_deg == 0.0)
        )),
        "sideways foot recording overwrote existing non-zero foot_angle_in_deg with 0"
    );

    // Next, test stale rotation rejection on a 5-point-equivalent stall: hold RightFoot normal,
    // settle Resting at 20_000..21_020, start recording, and stop RightLowerLeg updates past 2 s.
    out.effects.clear();
    for at in [20_000, 21_020] {
        feed_all(&mut ring, at, false, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        21_030,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(21_030)), &mut out);
    feed_all(&mut ring, 24_030, false, false);
    core.advance(ring.seal(ms(24_030)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Running,
        "stale RightLowerLeg must keep recording waiting instead of saving stale pose"
    );

    // Resuming fresh RightLowerLeg samples (and settling Resting) completes recording cleanly.
    feed_all(&mut ring, 24_500, false, true);
    core.advance(ring.seal(ms(24_500)), &mut out);
    feed_all(&mut ring, 25_600, false, true);
    core.advance(ring.seal(ms(25_600)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed
    );
}

#[test]
fn stay_aligned_treats_slightly_ahead_cross_stream_neighbor_timestamps_as_fresh() {
    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    settings.set_stay_aligned_enabled(true);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 0.0,
            lower_leg_angle_in_deg: 0.0,
            foot_angle_in_deg: 0.0,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-cross-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    // Establish baseline and keep LeftUpperLeg rotating (+0.30 rad yaw error relative to body).
    // Feed neighbors at t=101 ms first, then LeftUpperLeg at t=100 ms (1 ms earlier timestamp).
    for (step, neighbor_at, leg_at) in [(0_usize, 20, 20), (1, 101, 100)] {
        let leg_yaw = if step == 0 { 0.30 } else { 0.35 };
        for (index, _) in bones.into_iter().enumerate() {
            if index == 1 {
                continue;
            }
            admit(
                &mut ring,
                neighbor_at,
                sample(channel(1, index as u16), neighbor_at, 0.0),
            );
        }
        admit(
            &mut ring,
            neighbor_at,
            sample(channel(1, 1), leg_at, leg_yaw),
        );
        core.advance(ring.seal(ms(neighbor_at)), &mut out);
    }

    let left_thigh_yaw = core
        .project_overview()
        .trackers
        .into_iter()
        .find(|row| row.assigned_bone == Some(Bone::LeftUpperLeg))
        .and_then(|row| row.stay_aligned_yaw_deg)
        .unwrap_or(0.0);
    assert!(
        left_thigh_yaw < -0.001,
        "expected Stay Aligned moving correction to pull +yaw LeftUpperLeg toward 0 despite 1 ms ahead neighbors, got yaw_deg={left_thigh_yaw}"
    );
}

#[test]
fn stay_aligned_recording_succeeds_across_hid_wom_sleep_and_ignores_lone_stale_foot() {
    use crate::StayAlignedRecordingPhase::Completed;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    // 5-point HID setup + one lone LeftFoot (which should not block 5-point recording if it goes stale).
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::HidV3));
    admit(&mut ring, 0, open(channel(2, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = if index < 5 {
            channel(1, index as u16)
        } else {
            channel(2, 0)
        };
        let id = if index < 5 {
            HardwareTrackerId::HidRadio {
                wireless_addr: [0, 0, 0, 0, 0, (index + 1) as u8],
            }
        } else {
            HardwareTrackerId::Driver {
                hardware_id: "lone-foot".into(),
            }
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let epoch = core.project_overview().profile_epoch;
    for row in core.project_overview().trackers {
        if let TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr }) =
            row.identity
        {
            let bone = bones[usize::from(wireless_addr[5] - 1)];
            admit(
                &mut ring,
                1,
                command(
                    10 + u64::from(wireless_addr[5]),
                    Command::AssignTracker {
                        tracker: row.key,
                        epoch,
                        bone: Some(bone),
                    },
                ),
            );
        }
    }
    admit(&mut ring, 1, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(1)), &mut out);

    // Settle resting on all trackers, then put RightLowerLeg (HID) into WOM sleep window during countdown.
    for at in [10, 1020] {
        for index in 0..bones.len() {
            let ch = if index < 5 {
                channel(1, index as u16)
            } else {
                channel(2, 0)
            };
            admit(
                &mut ring,
                at,
                sample(ch, at, 0.0002 * ((at % 7) as f32 + 1.0)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    let sleeping_ch = channel(1, 4);
    admit(
        &mut ring,
        1020,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: sleeping_ch,
            captured_at: CaptureTime(ms(1020)),
            deadline: Some(ms(3520)),
        }),
    );
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);

    // Keep the other 4 core HID trackers fresh while RightLowerLeg enters WOM sleep (past 2s HID timeout)
    // and the lone LeftFoot stops updating completely (stale past 2s).
    for at in [2800, 3500] {
        for index in 0..4 {
            admit(
                &mut ring,
                at,
                sample(
                    channel(1, index as u16),
                    at,
                    0.0002 * ((at % 7) as f32 + 1.0),
                ),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(4030)), &mut out);

    let overview = core.project_overview();
    let sleeping_row = overview
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::RightLowerLeg))
        .unwrap();
    assert_eq!(
        sleeping_row.status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert!(sleeping_row.stay_aligned_locked);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed,
        "HID WOM sleep or lone stale foot blocked 5-point recording: {:?}",
        core.calibration_status().stay_aligned_recording.unwrap()
    );
}

#[test]
fn stay_aligned_dual_foot_recording_rejects_disconnect_downgrade_and_live_roll_drift() {
    use crate::StayAlignedRecordingFailure::WrongPose;
    use crate::StayAlignedRecordingPhase::{Failed, Running};
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 2.0,
            lower_leg_angle_in_deg: 3.0,
            foot_angle_in_deg: 14.5,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    admit(&mut ring, 0, open(channel(2, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = if index < 6 {
            channel(1, index as u16)
        } else {
            channel(2, 0)
        };
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-df-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    let send_pose = |ring: &mut AdmissionRing, at: u64, roll_deg: f32| {
        for (index, bone) in bones.into_iter().enumerate() {
            let ch = if index < 6 {
                channel(1, index as u16)
            } else {
                channel(2, 0)
            };
            let base = if bone == Bone::RightFoot {
                Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                    Vector::Z,
                    roll_deg.to_radians(),
                )
            } else {
                Rotation::IDENTITY
            };
            let jitter = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                0.0,
                0.0002 * ((at % 7) as f32 + 1.0),
                0.0,
            );
            let rot = jitter * base;
            admit(
                ring,
                at,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(at)),
                        pose_time: PoseTime(ms(at)),
                        rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            );
        }
    };

    // Case 1: settle Resting at 59.5 deg roll (still has_yaw), then drift slightly to 60.5 deg (< 2 deg
    // motion threshold so Resting stays locked on 59.5 deg, while live calibrated orientation is 60.5 deg -> !has_yaw).
    for at in [10, 1020] {
        send_pose(&mut ring, at, 59.5);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);
    for at in [3500, 7500, 11500, 13800] {
        send_pose(&mut ring, at, 60.5);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(14030)), &mut out);
    let drift_rec = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(drift_rec.failure, Some(WrongPose));
    assert!(matches!(drift_rec.phase, Failed(Some(_))));

    // Case 2: start recording in valid dual-foot resting pose, then disconnect RightFoot mid-countdown.
    // Must stay waiting / NOT downgrade and overwrite existing foot_angle_in_deg with 0.0.
    out.effects.clear();
    for at in [20_000, 21_020] {
        send_pose(&mut ring, at, 0.0);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        21_030,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(21_030)), &mut out);
    admit(&mut ring, 22_000, close(channel(2, 0)));
    core.advance(ring.seal(ms(24_030)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Running,
        "mid-countdown foot disconnect must not downgrade dual-foot recording to 0.0"
    );
    assert!(!out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::ScheduleSave { snapshot, .. }
            if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|p| p.foot_angle_in_deg == 0.0)
    )));
}

#[test]
fn observational_drift_measures_ema_rejects_one_off_slip_and_does_not_alter_stay_aligned() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let hmd = channel(1, 0);
    admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "HMD".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hmd,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );

    let udp_ch = channel(2, 0);
    admit(&mut ring, 10, open(udp_ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        10,
        registered(
            udp_ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "dd:00:00:00:00:01".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 10, sample(udp_ch, 10, 0.0));
    core.advance(ring.seal(ms(20)), &mut out);

    let init_ov = core.project_overview();
    let hip_key = init_ov
        .trackers
        .iter()
        .find(|t| {
            matches!(
                t.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::Udp { .. })
            )
        })
        .unwrap()
        .key;
    admit(
        &mut ring,
        30,
        command(
            10,
            Command::AssignTracker {
                tracker: hip_key,
                epoch: init_ov.profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    core.advance(ring.seal(ms(30)), &mut out);

    // Initial full reset establishes t0 baseline (no drift sample yet).
    admit(
        &mut ring,
        1_000,
        command(1, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(1_000)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|t| t.key == hip_key)
            .unwrap()
            .drift_rate_deg_per_min,
        None
    );

    fn keep_alive(
        core: &mut TrackingCore,
        ring: &mut AdmissionRing,
        out: &mut Collect,
        udp_ch: LiveChannel,
        from_ms: u64,
        to_ms: u64,
        yaw_rad: f32,
    ) {
        let mut t = from_ms + 4_000;
        while t < to_ms {
            admit(ring, t, sample(udp_ch, t, yaw_rad));
            core.advance(ring.seal(ms(t)), out);
            t += 4_000;
        }
    }

    // 2 minutes later, raw drifted +4 deg -> 2.0 deg/min.
    keep_alive(&mut core, &mut ring, &mut out, udp_ch, 1_000, 121_000, 0.0);
    admit(
        &mut ring,
        121_000,
        sample(udp_ch, 121_000, 4.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        121_000,
        command(2, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(121_000)), &mut out);
    let r1 = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.key == hip_key)
        .unwrap()
        .drift_rate_deg_per_min
        .expect("first drift sample");
    assert!((r1 - 2.0).abs() < 0.05, "expected ~2.0 deg/min, got {r1}");

    // 2 minutes later, +40 deg jump (20 deg/min > 4x & > +5) -> rejected as one-off slip.
    keep_alive(
        &mut core,
        &mut ring,
        &mut out,
        udp_ch,
        121_000,
        241_000,
        4.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        241_000,
        sample(udp_ch, 241_000, 44.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        241_000,
        command(3, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(241_000)), &mut out);
    let r_slip = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.key == hip_key)
        .unwrap()
        .drift_rate_deg_per_min
        .unwrap();
    assert!(
        (r_slip - r1).abs() < 1e-4,
        "one-off slip should be rejected"
    );

    // 2 minutes later, normal +6 deg (3.0 deg/min) -> EMA = 2.0 + 0.3*(3-2) = 2.3 deg/min and stability becomes Some.
    keep_alive(
        &mut core,
        &mut ring,
        &mut out,
        udp_ch,
        241_000,
        361_000,
        44.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        361_000,
        sample(udp_ch, 361_000, 50.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        361_000,
        command(4, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(361_000)), &mut out);
    let row = core
        .project_overview()
        .trackers
        .into_vec()
        .into_iter()
        .find(|t| t.key == hip_key)
        .unwrap();
    assert!(
        (row.drift_rate_deg_per_min.unwrap() - 2.3).abs() < 0.1,
        "expected EMA ~2.3 deg/min, got {:?}",
        row.drift_rate_deg_per_min
    );
    assert!(row.drift_stability_deg_per_min.is_some());
}

#[test]
fn stay_aligned_resting_baseline_hysteresis_preserves_micro_shifts_and_relocks_large_turns() {
    use crate::world::TrackerMotionTestAccess;
    let mut motion = TrackerMotionTestAccess::new();

    let rot = |pitch_deg: f32, yaw_deg: f32| {
        let q = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            0.0,
        );
        (
            RawRotation::from_wire_xyzw(q.xyzw()),
            q.into_space::<slimevr_domain::BoneSpace, WorldSpace>(),
        )
    };

    // Enter initial rest at 0 deg yaw.
    let (r0, c0) = rot(0.0, 0.0);
    motion.observe(CaptureTime(ms(0)), r0, c0);
    motion.observe(CaptureTime(ms(1_100)), r0, c0);
    let locked_initial = motion.locked_orientation().expect("entered rest");
    assert!(locked_initial.angle_between(c0) < 1e-4);

    // Brief 3 deg twitch (< 3s) then settle back -> must keep original 0 deg baseline.
    let (r3, c3) = rot(0.0, 3.0);
    motion.observe(CaptureTime(ms(1_500)), r3, c3);
    assert!(motion.is_started_rotating());
    motion.observe(CaptureTime(ms(2_600)), r3, c3);
    let relocked = motion.locked_orientation().expect("re-entered rest");
    assert!(
        relocked.angle_between(c0) < 1e-4,
        "expected preserved 0 deg baseline on 3 deg micro-shift"
    );

    // Large pitch tilt (15 deg, even with 0 deg yaw) must NOT reuse old baseline.
    let (r15_pitch, c15_pitch) = rot(15.0, 0.0);
    motion.observe(CaptureTime(ms(3_000)), r15_pitch, c15_pitch);
    motion.observe(CaptureTime(ms(4_100)), r15_pitch, c15_pitch);
    let relocked_pitch = motion.locked_orientation().expect("re-entered rest");
    assert!(
        relocked_pitch.angle_between(c15_pitch) < 1e-4,
        "expected fresh baseline after 15 deg attitude shift"
    );
}
