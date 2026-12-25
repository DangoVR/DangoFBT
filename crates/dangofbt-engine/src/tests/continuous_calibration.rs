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

fn assign_by_identity(
    core: &mut TrackingCore,
    ring: &mut AdmissionRing,
    out: &mut Collect,
    at: u64,
    ticket: u64,
    assignments: &[(&HardwareTrackerId, Bone)],
) {
    let ov = core.project_overview();
    for (id, bone) in assignments {
        let key = ov
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent((*id).clone()))
            .expect("registered tracker to assign")
            .key;
        admit(
            ring,
            at,
            command(
                ticket + u64::from(bone.index() as u8),
                Command::AssignTracker {
                    tracker: key,
                    epoch: ov.profile_epoch,
                    bone: Some(*bone),
                },
            ),
        );
    }
    core.advance(ring.seal(ms(at + 20)), out);
}

#[test]
fn sample_updates_axis_telemetry_rate_and_continuous_calibration_lock() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [1; 8],
    };
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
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
        registered(tracker, id.clone(), Some(Bone::Hip)),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &[(&id, Bone::Hip)]);

    let initial = core.project_overview();
    assert_eq!(initial.trackers[0].rotation_deg, Some([0.0; 3]));
    assert!(!initial.trackers[0].continuous_calibration_locked);
    assert!(
        initial.trackers[0]
            .continuous_calibration_sigma_deg
            .is_some()
    );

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
        1_100,
        pose(
            1_100,
            Some(rotation(0.5, -0.25, 1.0)),
            Some(Vector::new(0.1, 0.0, 0.0)),
        ),
    );
    core.advance(ring.seal(ms(1_120)), &mut out);
    let resting = core.project_overview();
    let row = &resting.trackers[0];
    assert!(row.row_revision > initial.trackers[0].row_revision);
    assert_eq!(row.rotation_deg, Some([0.5, -0.25, 1.0]));
    assert_eq!(row.accel_mps2, Some([0.1, 0.0, 0.0]));
    assert!(row.continuous_calibration_locked);
    assert_eq!(row.tps, 2);

    admit(&mut ring, 1_140, pose(1_140, None, Some(Vector::Y)));
    core.advance(ring.seal(ms(1_140)), &mut out);
    let updated = core.project_overview();
    assert!(updated.trackers[0].row_revision > row.row_revision);
    assert_eq!(updated.trackers[0].rotation_deg, row.rotation_deg);
    assert_eq!(updated.trackers[0].accel_mps2, Some([0.0, 1.0, 0.0]));

    admit(
        &mut ring,
        1_160,
        pose(1_160, Some(rotation(10.0, -20.0, 30.0)), None),
    );
    core.advance(ring.seal(ms(1_220)), &mut out);
    let moving = core.project_overview();
    assert_eq!(moving.trackers[0].rotation_deg, Some([10.0, -20.0, 30.0]));
    assert_eq!(
        moving.trackers[0].accel_mps2,
        updated.trackers[0].accel_mps2
    );
    assert!(!moving.trackers[0].continuous_calibration_locked);
}

#[test]
fn continuous_calibration_overview_reports_zero_deg_across_driver_and_disabled_states() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let imu = channel(1, 0);
    let imu_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [9; 8],
    };
    let hmd = channel(2, 0);

    // Explicitly disable Continuous Calibration to verify both IMU trackers and reliable-reference
    // Driver HMD report `0.0°`, unlocked, and `None` uncertainty while disabled.
    let mut disabled_settings = SettingsProfile::default();
    disabled_settings.set_continuous_calibration_enabled(false);
    core.register_settings_profile("cc-off".into(), disabled_settings);
    admit(
        &mut ring,
        0,
        command(99, Command::SwitchSettingsProfile("cc-off".into())),
    );
    admit(&mut ring, 0, open(imu, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(imu, imu_id.clone(), Some(Bone::Hip)),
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
    assign_by_identity(
        &mut core,
        &mut ring,
        &mut out,
        20,
        10,
        &[(&imu_id, Bone::Hip)],
    );

    let initial = core.project_overview();
    assert_eq!(initial.trackers.len(), 2);
    for row in initial.trackers.iter() {
        assert_eq!(row.continuous_calibration_yaw_deg, Some(0.0));
        assert_eq!(row.continuous_calibration_sigma_deg, None);
        assert!(!row.continuous_calibration_locked);
    }

    // Even after >1s still, disabled estimator keeps both unlocked and at 0.0°.
    let tiny = RawRotation::from_wire_xyzw(
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.005, -0.004, 0.003).xyzw(),
    );
    for ch in [imu, hmd] {
        admit(
            &mut ring,
            1_100,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(1_100)),
                    pose_time: PoseTime(ms(1_100)),
                    rotation: Some(tiny),
                    position: (ch == hmd).then_some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    core.advance(ring.seal(ms(1_120)), &mut out);
    let idle = core.project_overview();
    for row in idle.trackers.iter() {
        assert_eq!(row.continuous_calibration_yaw_deg, Some(0.0));
        assert_eq!(row.continuous_calibration_sigma_deg, None);
        assert!(!row.continuous_calibration_locked);
    }

    // Full reset keeps `0.0°` / unlocked on connected trackers.
    admit(
        &mut ring,
        1_140,
        command(1, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(1_140)), &mut out);
    let after_reset = core.project_overview();
    let hmd_row = after_reset
        .trackers
        .iter()
        .find(|r| r.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(hmd_row.continuous_calibration_yaw_deg, Some(0.0));
    assert!(!hmd_row.continuous_calibration_locked);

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
    assert_eq!(hmd_closed.continuous_calibration_yaw_deg, None);
    assert_eq!(hmd_closed.continuous_calibration_sigma_deg, None);
    assert!(!hmd_closed.continuous_calibration_locked);
}

#[test]
fn continuous_calibration_runs_when_mag_is_supported_but_disabled_and_skips_when_enabled() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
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
    assign_by_identity(
        &mut core,
        &mut ring,
        &mut out,
        20,
        10,
        &[(&disabled_id, Bone::Hip), (&enabled_id, Bone::LeftUpperLeg)],
    );

    // After >1s within 2°, mag-disabled tracker enters Resting while mag-enabled skips.
    for ch in [disabled_ch, enabled_ch] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    core.advance(ring.seal(ms(1_120)), &mut out);

    // Drift 1° while still resting across incremental ticks.
    for (t, deg) in [(1_500, 0.5), (2_500, 0.8), (3_500, 1.0)] {
        for ch in [disabled_ch, enabled_ch] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
        core.advance(ring.seal(ms(t + 20)), &mut out);
    }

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
    assert!(disabled_row.continuous_calibration_locked);
    assert!(disabled_row.continuous_calibration_sigma_deg.is_some());
    assert!(
        disabled_row
            .continuous_calibration_yaw_deg
            .is_some_and(|yaw| yaw < -0.1),
        "expected negative yaw correction when mag_enabled=false, got {:?}",
        disabled_row.continuous_calibration_yaw_deg
    );
    assert!(!enabled_row.continuous_calibration_locked);
    assert_eq!(enabled_row.continuous_calibration_yaw_deg, Some(0.0));
    assert_eq!(enabled_row.continuous_calibration_sigma_deg, None);
}

#[test]
fn continuous_calibration_reregistering_updates_yaw_rate_and_facts_imu_type() {
    let reference = yaw_after_imu_update(16);
    assert!(reference.is_some_and(|yaw| yaw < -0.1));
    assert_eq!(yaw_after_imu_update(18), Some(0.0));
    assert_eq!(yaw_after_imu_update(19), reference);
    assert_eq!(yaw_after_imu_update(20), reference);
}

fn yaw_after_imu_update(imu_type: u16) -> Option<f32> {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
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
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(
        &mut core,
        &mut ring,
        &mut out,
        20,
        10,
        &[(&id, Bone::UpperChest)],
    );

    admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    admit(&mut ring, 1_500, yaw_sample(ch, 1_500, 1.0));
    core.advance(ring.seal(ms(2_500)), &mut out);

    let key = core.project_overview().trackers[0].key;
    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(18));
    assert_eq!(
        core.project_overview().trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );

    // Re-register with mag disabled, dwell 1.2s, then drift +0.8 deg.
    admit(
        &mut ring,
        2_600,
        registered_with_mag(
            ch,
            id.clone(),
            Some(Bone::UpperChest),
            imu_type,
            true,
            false,
        ),
    );
    admit(&mut ring, 2_700, yaw_sample(ch, 2_700, 1.0));
    core.advance(ring.seal(ms(2_720)), &mut out);

    admit(&mut ring, 3_800, yaw_sample(ch, 3_800, 1.01));
    core.advance(ring.seal(ms(3_820)), &mut out);

    admit(&mut ring, 4_500, yaw_sample(ch, 4_500, 1.4));
    core.advance(ring.seal(ms(4_520)), &mut out);
    admit(&mut ring, 5_100, yaw_sample(ch, 5_100, 1.8));
    core.advance(ring.seal(ms(5_120)), &mut out);

    assert_eq!(
        core.tracker_facts(key).and_then(|f| f.imu_type),
        Some(imu_type)
    );
    let yaw = core.project_overview().trackers[0].continuous_calibration_yaw_deg;

    // Re-register with mag enabled again: accumulation resets to 0.0° immediately.
    admit(
        &mut ring,
        5_300,
        registered_with_mag(ch, id, Some(Bone::UpperChest), imu_type, true, true),
    );
    core.advance(ring.seal(ms(5_400)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );
    yaw
}

#[test]
fn continuity_gap_does_not_unlock_resting_trackers_in_session() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    let id0 = HardwareTrackerId::HidRadioV3 {
        hardware_id: [5; 8],
    };
    let id1 = HardwareTrackerId::HidRadioV3 {
        hardware_id: [6; 8],
    };
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(ch0, id0.clone(), Some(Bone::UpperChest), 16, false, false),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(ch1, id1.clone(), Some(Bone::Hip), 16, false, false),
    );
    admit(&mut ring, 0, yaw_sample(ch0, 0, 0.0));
    admit(&mut ring, 0, yaw_sample(ch1, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(
        &mut core,
        &mut ring,
        &mut out,
        20,
        10,
        &[(&id0, Bone::UpperChest), (&id1, Bone::Hip)],
    );

    admit(&mut ring, 1_100, yaw_sample(ch0, 1_100, 0.01));
    admit(&mut ring, 1_100, yaw_sample(ch1, 1_100, 0.01));
    core.advance(ring.seal(ms(1_120)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.continuous_calibration_locked)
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
    core.advance(ring.seal(ms(1_240)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.continuous_calibration_locked)
    );
}

#[test]
fn continuous_calibration_invalidated_on_manual_and_assignment_mounting() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    let id0 = HardwareTrackerId::HidRadioV3 {
        hardware_id: [10; 8],
    };
    let id1 = HardwareTrackerId::HidRadioV3 {
        hardware_id: [11; 8],
    };
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(ch0, id0.clone(), Some(Bone::Hip), 16, false, false),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(ch1, id1.clone(), Some(Bone::UpperChest), 16, false, false),
    );
    for ch in [ch0, ch1] {
        admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(
        &mut core,
        &mut ring,
        &mut out,
        20,
        10,
        &[(&id0, Bone::Hip), (&id1, Bone::UpperChest)],
    );

    for ch in [ch0, ch1] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    core.advance(ring.seal(ms(1_120)), &mut out);

    for (t, deg) in [(1_500, 0.5), (2_500, 0.8), (3_500, 1.0)] {
        for ch in [ch0, ch1] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
        core.advance(ring.seal(ms(t + 20)), &mut out);
    }

    let before = core.project_overview();
    let k0 = before.trackers[0].key;
    let k1 = before.trackers[1].key;
    assert!(before.trackers[0].continuous_calibration_locked);
    assert!(
        before.trackers[0]
            .continuous_calibration_yaw_deg
            .unwrap()
            .abs()
            > 0.1
    );
    assert!(before.trackers[1].continuous_calibration_locked);

    // Manual mounting invalidates Continuous Calibration on k0.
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
    assert!(!row0.continuous_calibration_locked);
    assert_eq!(row0.continuous_calibration_yaw_deg, Some(0.0));

    // Assigning k1 to another bone invalidates Continuous Calibration on k1.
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
    assert!(!row1.continuous_calibration_locked);
    assert_eq!(row1.continuous_calibration_yaw_deg, Some(0.0));
}

#[test]
fn observational_drift_measures_ema_rejects_one_off_slip_and_does_not_alter_continuous_calibration()
{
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
                position: Some(dangofbt_domain::Point::new(0.0, 1.6, 0.0)),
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

    admit(&mut ring, 1_000, sample(udp_ch, 1_000, 0.0));
    admit(
        &mut ring,
        1_000,
        sample_pose(
            hmd,
            1_000,
            Some(Rotation::IDENTITY),
            Some(dangofbt_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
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
fn continuous_calibration_bypass_preserves_body_finger_and_toe_corrections_together() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(256, 8);
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    core.register_settings_profile("all-bones".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("all-bones".into())),
    );
    let tracker = |bone: Bone| channel(1, bone.index() as u16);
    admit(
        &mut ring,
        0,
        open(tracker(Bone::Head), TransportOrigin::HidV3),
    );
    let ids = Bone::ALL.map(|bone| HardwareTrackerId::HidRadioV3 {
        hardware_id: [bone.index() as u8 + 1; 8],
    });
    let assignments = Bone::ALL.map(|bone| {
        let id = &ids[bone.index()];
        admit(
            &mut ring,
            0,
            registered(tracker(bone), id.clone(), Some(bone)),
        );
        admit(&mut ring, 0, sample(tracker(bone), 0, 0.0));
        (id, bone)
    });
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &assignments);
    for tick in 1..=160_u64 {
        let at = 40 + 20 * tick;
        let yaw = (tick.saturating_sub(60) as f32 * 0.005).to_radians();
        for bone in Bone::ALL {
            admit(&mut ring, at, sample(tracker(bone), at, yaw));
        }
        core.advance(ring.seal(ms(at + 60)), &mut out);
    }
    let before = core.project_overview();
    assert_eq!(before.trackers.len(), BONE_COUNT);
    for row in &before.trackers {
        assert!(row.continuous_calibration_locked, "{:?}", row.assigned_bone);
        assert!(
            row.continuous_calibration_yaw_deg.is_some_and(|v| v < -0.3),
            "{:?}",
            row.assigned_bone
        );
        assert!(row.continuous_calibration_sigma_deg.is_some());
    }
    for (ticket, bypass) in [(100, true), (101, false)] {
        let at = 3320 + 20 * (ticket - 100);
        admit(
            &mut ring,
            at,
            command(ticket, Command::SetContinuousCalibrationBypass(bypass)),
        );
        core.advance(ring.seal(ms(at)), &mut out);
        let overview = core.project_overview();
        assert_eq!(overview.continuous_calibration_bypassed, bypass);
        for row in &overview.trackers {
            assert_eq!(
                row.continuous_calibration_locked, !bypass,
                "{:?}",
                row.assigned_bone
            );
            assert!(
                row.continuous_calibration_yaw_deg
                    .is_some_and(|v| (v + 0.5).abs() < 0.1)
            );
            assert!(row.continuous_calibration_sigma_deg.is_some());
        }
    }
}

#[test]
fn continuous_calibration_bypass_freezes_state_unapplies_output_and_resumes_cleanly() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let tracker = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [0x51; 8],
    };

    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    core.register_settings_profile("cc-on".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("cc-on".into())),
    );
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(tracker, id.clone(), Some(Bone::Hip)),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &[(&id, Bone::Hip)]);

    // Warm into rest lock for 1.5 s at yaw = 0 deg, then slowly drift raw yaw to +5.0 deg.
    let mut t_ms = 40_u64;
    for _ in 0..75 {
        admit(&mut ring, t_ms, sample(tracker, t_ms, 0.0));
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
        t_ms += 20;
    }
    let drift_steps = 250_u64; // 5 s at 1 deg/s? Keep within rest-absorption envelope (~0.25 deg/s).
    let mut raw_yaw_deg = 0.0_f32;
    for step in 1..=drift_steps {
        raw_yaw_deg = (step as f32) * 0.005; // 0.25 deg/s -> +1.25 deg absorbed
        admit(
            &mut ring,
            t_ms,
            sample(tracker, t_ms, raw_yaw_deg.to_radians()),
        );
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
        t_ms += 20;
    }
    let before = core.project_overview();
    assert!(!before.continuous_calibration_bypassed);
    let before_row = &before.trackers[0];
    assert!(before_row.continuous_calibration_locked);
    let held_yaw = before_row
        .continuous_calibration_yaw_deg
        .expect("learned yaw correction");
    let held_sigma = before_row
        .continuous_calibration_sigma_deg
        .expect("learned sigma");
    assert!(
        held_yaw.abs() > 0.8,
        "expected absorbed yaw drift > 0.8 deg, got {held_yaw}"
    );
    let adjusted_yaw_before = before_row.rotation_deg.unwrap()[1];
    assert!(
        adjusted_yaw_before.abs() < 0.35,
        "expected rest-corrected output near 0 deg, got {adjusted_yaw_before}"
    );

    // Engage bypass with ZERO new packets: transient command (no save), output and solved bone
    // snap immediately to unadjusted raw yaw, learned yaw & sigma remain visible, locked -> false.
    out.effects.clear();
    out.poses.clear();
    admit(
        &mut ring,
        t_ms,
        command(100, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(
        out.effects
            .iter()
            .any(|e| matches!(e, EngineEffect::CommandReply { ticket_id, result: Ok(CommandReceipt::Applied { .. }) } if ticket_id.get() == 100))
    );
    assert!(
        !out.effects
            .iter()
            .any(|e| matches!(e, EngineEffect::ScheduleSave { .. })),
        "bypass must be transient and must not schedule a config save"
    );

    let bypassed = core.project_overview();
    assert!(bypassed.continuous_calibration_bypassed);
    let bypassed_row = &bypassed.trackers[0];
    assert!(!bypassed_row.continuous_calibration_locked);
    let frozen_yaw = bypassed_row
        .continuous_calibration_yaw_deg
        .expect("bypassed yaw remains visible");
    let frozen_sigma = bypassed_row
        .continuous_calibration_sigma_deg
        .expect("bypassed sigma remains visible");
    // Before bypass, overview yaw/sigma can lag internal filter state by up to the 0.1 deg
    // telemetry deadband; engaging bypass flushes the exact held internal values.
    assert!(
        (frozen_yaw - held_yaw).abs() <= 0.1001,
        "expected flushed held yaw within 0.1 deg deadband of {held_yaw}, got {frozen_yaw}"
    );
    assert!(
        (frozen_sigma - held_sigma).abs() <= 0.1001,
        "expected flushed held sigma within 0.1 deg deadband of {held_sigma}, got {frozen_sigma}"
    );
    let unadjusted_yaw = bypassed_row.rotation_deg.unwrap()[1];
    assert!(
        (unadjusted_yaw - raw_yaw_deg).abs() < 0.15,
        "expected unadjusted yaw near {raw_yaw_deg} deg while bypassed, got {unadjusted_yaw}"
    );
    let solved_bypassed_yaw = out
        .poses
        .last()
        .expect("solved pose after bypass toggle")
        .bones[Bone::Hip.index()]
    .rotation
    .to_euler_yxz()[1]
        .to_degrees();
    assert!(
        (solved_bypassed_yaw - raw_yaw_deg).abs() < 0.2,
        "expected solved hip yaw near {raw_yaw_deg} deg with zero new packets, got {solved_bypassed_yaw}"
    );

    // Stream incoming samples (rotation + linear accel) while bypassed:
    // stored yaw & sigma must stay bit-for-bit frozen, and output/accel remain unadjusted.
    for step in 1..=25_u64 {
        t_ms += 20;
        let test_yaw_deg = raw_yaw_deg + (step as f32) * 0.4;
        let rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, test_yaw_deg.to_radians(), 0.0);
        admit(
            &mut ring,
            t_ms,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: tracker,
                sample: RawSample {
                    captured_at: CaptureTime(ms(t_ms)),
                    pose_time: PoseTime(ms(t_ms)),
                    rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                    position: None,
                    accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                    mag_ut: None,
                },
            }),
        );
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    }
    let after_bypass_motion = core.project_overview();
    let motion_row = &after_bypass_motion.trackers[0];
    assert!(after_bypass_motion.continuous_calibration_bypassed);
    assert!(!motion_row.continuous_calibration_locked);
    assert_eq!(motion_row.continuous_calibration_yaw_deg, Some(frozen_yaw));
    assert_eq!(
        motion_row.continuous_calibration_sigma_deg,
        Some(frozen_sigma)
    );
    let latest_raw_deg = raw_yaw_deg + 10.0;
    assert!(
        (motion_row.rotation_deg.unwrap()[1] - latest_raw_deg).abs() < 0.15,
        "expected unadjusted yaw {latest_raw_deg}, got {:?}",
        motion_row.rotation_deg
    );
    // Raw sensor-frame accel on TrackerSummary stays intact while world-frame linear_accel
    // passed to the solver uses `applying = false`.
    assert_eq!(motion_row.accel_mps2, Some([1.0, 0.0, 0.0]));
    let expected_ax = latest_raw_deg.to_radians().cos();
    let expected_az = -latest_raw_deg.to_radians().sin();
    let got_accel = out
        .imu_samples
        .last()
        .and_then(|s| s.linear_accel_mps2)
        .expect("world linear accel");
    assert!(
        (got_accel[0] - expected_ax).abs() < 0.06 && (got_accel[2] - expected_az).abs() < 0.06,
        "expected unadjusted world accel ({expected_ax:.3}, 0, {expected_az:.3}), got {got_accel:?}"
    );

    // Resume from bypass with ZERO new packets: preserved yaw & sigma stay intact and both
    // overview and solved bone orientation snap back to calibrated yaw.
    t_ms += 20;
    out.poses.clear();
    admit(
        &mut ring,
        t_ms,
        command(101, Command::SetContinuousCalibrationBypass(false)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    let resumed = core.project_overview();
    assert!(!resumed.continuous_calibration_bypassed);
    let resumed_row = &resumed.trackers[0];
    assert_eq!(resumed_row.continuous_calibration_yaw_deg, Some(frozen_yaw));
    let resumed_sigma = resumed_row
        .continuous_calibration_sigma_deg
        .expect("resumed sigma");
    assert!(
        (resumed_sigma - frozen_sigma).abs() < 0.05,
        "expected resumed sigma near {frozen_sigma}, got {resumed_sigma}"
    );
    let expected_resumed_yaw = latest_raw_deg + frozen_yaw;
    assert!(
        (resumed_row.rotation_deg.unwrap()[1] - expected_resumed_yaw).abs() < 0.2,
        "expected calibrated yaw {expected_resumed_yaw}, got {:?}",
        resumed_row.rotation_deg
    );
    let solved_resumed_yaw = out
        .poses
        .last()
        .expect("solved pose after bypass resume")
        .bones[Bone::Hip.index()]
    .rotation
    .to_euler_yxz()[1]
        .to_degrees();
    assert!(
        (solved_resumed_yaw - expected_resumed_yaw).abs() < 0.25,
        "expected solved hip yaw {expected_resumed_yaw} deg with zero new packets, got {solved_resumed_yaw}"
    );

    // Advancing fresh ticks after resume must not inject a dt/derivative jump.
    for _ in 0..5 {
        t_ms += 20;
        admit(
            &mut ring,
            t_ms,
            sample(tracker, t_ms, latest_raw_deg.to_radians()),
        );
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    }
    let post_resume = core.project_overview();
    assert!(
        (post_resume.trackers[0]
            .continuous_calibration_yaw_deg
            .unwrap()
            - frozen_yaw)
            .abs()
            < 0.15,
        "resuming from bypass must not spike learned yaw"
    );
}

#[test]
fn continuous_calibration_bypass_clears_on_disable_and_respects_reset_and_disconnect() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let tracker = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [0x52; 8],
    };

    // Disable Continuous Calibration first; bypass while disabled must be a no-op.
    let mut disabled_settings = SettingsProfile::default();
    disabled_settings.set_continuous_calibration_enabled(false);
    core.register_settings_profile("cc-off".into(), disabled_settings);
    admit(
        &mut ring,
        0,
        command(100, Command::SwitchSettingsProfile("cc-off".into())),
    );
    admit(
        &mut ring,
        0,
        command(1, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    assert!(!core.project_overview().continuous_calibration_bypassed);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(CommandReceipt::Unchanged { .. })
        } if ticket_id.get() == 1
    )));

    admit(
        &mut ring,
        10,
        command(
            2,
            Command::SetEngineSetting {
                key: "continuousCalibrationEnabled".into(),
                json: "true".into(),
            },
        ),
    );
    admit(&mut ring, 10, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        10,
        registered(tracker, id.clone(), Some(Bone::Hip)),
    );
    admit(&mut ring, 10, sample(tracker, 10, 0.0));
    core.advance(ring.seal(ms(10)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &[(&id, Bone::Hip)]);
    // Run an initial Full reset so subsequent ResetKind::Yaw commands are available.
    admit(&mut ring, 40, command(19, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(40)), &mut out);

    let accumulate_drift =
        |core: &mut TrackingCore, ring: &mut AdmissionRing, out: &mut Collect, t_ms: &mut u64| {
            for _ in 0..75 {
                admit(ring, *t_ms, sample(tracker, *t_ms, 0.0));
                core.advance(ring.seal(ms(*t_ms + 60)), out);
                *t_ms += 20;
            }
            for step in 1..=200_u64 {
                let yaw_deg = (step as f32) * 0.005;
                admit(ring, *t_ms, sample(tracker, *t_ms, yaw_deg.to_radians()));
                core.advance(ring.seal(ms(*t_ms + 60)), out);
                *t_ms += 20;
            }
        };

    let mut t_ms = 60_u64;
    accumulate_drift(&mut core, &mut ring, &mut out, &mut t_ms);
    assert!(
        core.project_overview().trackers[0]
            .continuous_calibration_yaw_deg
            .unwrap()
            .abs()
            > 0.5
    );

    // 1. Yaw reset while bypassed clears drift and does not resurrect it on resume.
    admit(
        &mut ring,
        t_ms,
        command(20, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(core.project_overview().continuous_calibration_bypassed);
    t_ms += 20;
    admit(&mut ring, t_ms, command(21, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(22, Command::SetContinuousCalibrationBypass(false)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );

    // 2. Disabling Continuous Calibration while bypassed clears bypassed flag.
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(23, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(core.project_overview().continuous_calibration_bypassed);
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(
            24,
            Command::SetEngineSetting {
                key: "continuousCalibrationEnabled".into(),
                json: "false".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(!core.project_overview().continuous_calibration_bypassed);

    // Re-enabling starts clean (not bypassed).
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(
            25,
            Command::SetEngineSetting {
                key: "continuousCalibrationEnabled".into(),
                json: "true".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(!core.project_overview().continuous_calibration_bypassed);

    // 3. Disconnect while bypassed invalidates drift so reconnect + resume stays clean.
    t_ms += 20;
    accumulate_drift(&mut core, &mut ring, &mut out, &mut t_ms);
    assert!(
        core.project_overview().trackers[0]
            .continuous_calibration_yaw_deg
            .unwrap()
            .abs()
            > 0.5
    );
    admit(
        &mut ring,
        t_ms,
        command(26, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    t_ms += 20;
    admit(&mut ring, t_ms, close(tracker));
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    t_ms += 20;
    admit(&mut ring, t_ms, open(tracker, TransportOrigin::HidV3));
    admit(&mut ring, t_ms, registered(tracker, id, Some(Bone::Hip)));
    admit(&mut ring, t_ms, sample(tracker, t_ms, 0.0));
    admit(
        &mut ring,
        t_ms,
        command(27, Command::SetContinuousCalibrationBypass(false)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );
}

#[test]
fn continuous_calibration_bypass_exits_on_settings_and_user_profile_switch() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let tracker = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [0x53; 8],
    };

    let mut cc_a = SettingsProfile::default();
    cc_a.set_continuous_calibration_enabled(true);
    let mut cc_b = SettingsProfile::default();
    cc_b.set_continuous_calibration_enabled(true);
    core.register_settings_profile("cc-a".into(), cc_a);
    core.register_settings_profile("cc-b".into(), cc_b);
    core.register_user_profile("user-b".into(), dangofbt_state::UserProfile::default());

    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("cc-a".into())),
    );
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(tracker, id.clone(), Some(Bone::Hip)),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &[(&id, Bone::Hip)]);

    let mut t_ms = 40_u64;
    for _ in 0..75 {
        admit(&mut ring, t_ms, sample(tracker, t_ms, 0.0));
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
        t_ms += 20;
    }
    let mut raw_yaw_deg = 0.0_f32;
    for step in 1..=200_u64 {
        raw_yaw_deg = (step as f32) * 0.005;
        admit(
            &mut ring,
            t_ms,
            sample(tracker, t_ms, raw_yaw_deg.to_radians()),
        );
        core.advance(ring.seal(ms(t_ms + 60)), &mut out);
        t_ms += 20;
    }

    admit(
        &mut ring,
        t_ms,
        command(20, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    let held_yaw = core.project_overview().trackers[0]
        .continuous_calibration_yaw_deg
        .unwrap();
    assert!(held_yaw.abs() > 0.5);
    assert!(core.project_overview().continuous_calibration_bypassed);

    // No-op switch to current profile and failed switch to missing profile preserve bypass.
    t_ms += 20;
    out.effects.clear();
    admit(
        &mut ring,
        t_ms,
        command(21, Command::SwitchSettingsProfile("cc-a".into())),
    );
    admit(
        &mut ring,
        t_ms,
        command(22, Command::SwitchSettingsProfile("missing".into())),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(core.project_overview().continuous_calibration_bypassed);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(CommandReceipt::Unchanged { .. })
        } if ticket_id.get() == 21
    )));
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            ticket_id,
            result: Err(CommandError::NotFound)
        } if ticket_id.get() == 22
    )));

    // Switching to another enabled settings profile exits bypass cleanly and reapplies held yaw.
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(23, Command::SwitchSettingsProfile("cc-b".into())),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    let after_settings_switch = core.project_overview();
    assert!(!after_settings_switch.continuous_calibration_bypassed);
    assert_eq!(
        after_settings_switch.trackers[0].continuous_calibration_yaw_deg,
        Some(held_yaw)
    );
    assert!(
        (after_settings_switch.trackers[0].rotation_deg.unwrap()[1] - (raw_yaw_deg + held_yaw))
            .abs()
            < 0.2
    );

    // Re-engage bypass, then switch user profile: clears bypass AND stale cached heading yaw.
    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(24, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    assert!(core.project_overview().continuous_calibration_bypassed);

    t_ms += 20;
    admit(
        &mut ring,
        t_ms,
        command(25, Command::SwitchUserProfile("user-b".into())),
    );
    core.advance(ring.seal(ms(t_ms + 60)), &mut out);
    let after_user_switch = core.project_overview();
    assert!(!after_user_switch.continuous_calibration_bypassed);
    assert_eq!(
        after_user_switch.trackers[0].continuous_calibration_yaw_deg,
        Some(0.0)
    );
}

#[test]
fn continuous_calibration_bypass_preserves_mocap_localizer_root() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(128, 8);

    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    settings.set_ui_value_json("mocapMode", "true").unwrap();
    core.register_settings_profile("mocap-cc".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("mocap-cc".into())),
    );

    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightUpperLeg,
        Bone::RightLowerLeg,
    ];
    let mut channels = Vec::new();
    let mut ids = Vec::new();
    for (idx, &bone) in bones.iter().enumerate() {
        let ch = channel(1, idx as u16);
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [0x70 + idx as u8; 8],
        };
        admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
        admit(&mut ring, 0, registered(ch, id.clone(), Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
        channels.push((bone, ch));
        ids.push((id, bone));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let pairs: Vec<_> = ids.iter().map(|(id, b)| (id, *b)).collect();
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &pairs);

    // Take forward steps in mocap mode (bend swinging knee so stance foot stays planted on floor)
    // so localizer.root translates clearly away from origin.
    let mut t_ms = 40_u64;
    let pose_sample = |ch: LiveChannel, at: u64, pitch_deg: f32, yaw_deg: f32| {
        let rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            0.0,
        );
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
        })
    };
    for cycle in 0..4_u64 {
        let left_swing = cycle % 2 == 0;
        for step in 0..30_u64 {
            let u = (step as f32) / 29.0; // 0 -> 1
            let swing_hip = -22.0 + 44.0 * u; // swings forward
            let swing_knee = -45.0 * (u * std::f32::consts::PI).sin(); // lifts swinging foot off floor
            let stance_hip = 22.0 - 44.0 * u; // pushes stance leg backward
            for &(bone, ch) in &channels {
                let pitch = match (bone, left_swing) {
                    (Bone::LeftUpperLeg, true) | (Bone::RightUpperLeg, false) => swing_hip,
                    (Bone::LeftLowerLeg, true) | (Bone::RightLowerLeg, false) => {
                        swing_hip + swing_knee
                    }
                    (Bone::RightUpperLeg, true) | (Bone::LeftUpperLeg, false) => stance_hip,
                    (Bone::RightLowerLeg, true) | (Bone::LeftLowerLeg, false) => stance_hip,
                    _ => 0.0,
                };
                admit(&mut ring, t_ms, pose_sample(ch, t_ms, pitch, 0.0));
            }
            core.advance(ring.seal(ms(t_ms + 20)), &mut out);
            t_ms += 20;
        }
    }

    let before_hip =
        out.poses.last().expect("mocap pose before bypass").bones[Bone::Hip.index()].head;
    let before_xz = before_hip.0[0].hypot(before_hip.0[2]);
    assert!(
        before_xz > 0.05,
        "expected mocap localizer root to move away from origin before bypass, got {before_hip:?}"
    );

    // Toggle bypass ON and OFF: hip XZ root must remain near before_hip (not snap back to 0, 0).
    out.poses.clear();
    admit(
        &mut ring,
        t_ms,
        command(50, Command::SetContinuousCalibrationBypass(true)),
    );
    core.advance(ring.seal(ms(t_ms + 20)), &mut out);
    let during_hip =
        out.poses.last().expect("mocap pose during bypass").bones[Bone::Hip.index()].head;
    assert!(
        (during_hip.0[0] - before_hip.0[0]).abs() < 0.05
            && (during_hip.0[2] - before_hip.0[2]).abs() < 0.05,
        "bypass ON must preserve mocap localizer root: before={before_hip:?}, during={during_hip:?}"
    );

    t_ms += 20;
    out.poses.clear();
    admit(
        &mut ring,
        t_ms,
        command(51, Command::SetContinuousCalibrationBypass(false)),
    );
    core.advance(ring.seal(ms(t_ms + 20)), &mut out);
    let after_hip =
        out.poses.last().expect("mocap pose after resume").bones[Bone::Hip.index()].head;
    assert!(
        (after_hip.0[0] - before_hip.0[0]).abs() < 0.05
            && (after_hip.0[2] - before_hip.0[2]).abs() < 0.05,
        "bypass OFF must preserve mocap localizer root: before={before_hip:?}, after={after_hip:?}"
    );
}
