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
fn sample_updates_axis_telemetry_rate_and_stay_aligned_lock() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [1; 8],
    };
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
        registered(tracker, id.clone(), Some(Bone::Hip)),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    assign_by_identity(&mut core, &mut ring, &mut out, 20, 10, &[(&id, Bone::Hip)]);

    let initial = core.project_overview();
    assert_eq!(initial.trackers[0].rotation_deg, Some([0.0; 3]));
    assert!(!initial.trackers[0].stay_aligned_locked);
    assert!(initial.trackers[0].stay_aligned_sigma_deg.is_some());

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
    assert!(row.stay_aligned_locked);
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
    assert!(!moving.trackers[0].stay_aligned_locked);
}

#[test]
fn stay_aligned_overview_reports_zero_deg_across_driver_and_disabled_states() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let imu = channel(1, 0);
    let imu_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [9; 8],
    };
    let hmd = channel(2, 0);

    // Stay Aligned defaults to disabled; both IMU trackers and reliable-reference Driver HMD
    // report `0.0°`, unlocked, and `None` uncertainty until enabled.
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
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert_eq!(row.stay_aligned_sigma_deg, None);
        assert!(!row.stay_aligned_locked);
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
                    position: (ch == hmd).then_some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    core.advance(ring.seal(ms(1_120)), &mut out);
    let idle = core.project_overview();
    for row in idle.trackers.iter() {
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert_eq!(row.stay_aligned_sigma_deg, None);
        assert!(!row.stay_aligned_locked);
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
    assert_eq!(hmd_closed.stay_aligned_sigma_deg, None);
    assert!(!hmd_closed.stay_aligned_locked);
}

#[test]
fn stay_aligned_runs_when_mag_is_supported_but_disabled_and_skips_when_enabled() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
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
    assert!(disabled_row.stay_aligned_locked);
    assert!(disabled_row.stay_aligned_sigma_deg.is_some());
    assert!(
        disabled_row
            .stay_aligned_yaw_deg
            .is_some_and(|yaw| yaw < -0.1),
        "expected negative yaw correction when mag_enabled=false, got {:?}",
        disabled_row.stay_aligned_yaw_deg
    );
    assert!(!enabled_row.stay_aligned_locked);
    assert_eq!(enabled_row.stay_aligned_yaw_deg, Some(0.0));
    assert_eq!(enabled_row.stay_aligned_sigma_deg, None);
}

#[test]
fn stay_aligned_reregistering_updates_yaw_rate_and_facts_imu_type() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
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
        core.project_overview().trackers[0].stay_aligned_yaw_deg,
        Some(0.0)
    );

    // Re-register with mag disabled and IMU 16 (ICM45686), dwell 1.2s, then drift +0.8 deg.
    admit(
        &mut ring,
        2_600,
        registered_with_mag(ch, id.clone(), Some(Bone::UpperChest), 16, true, false),
    );
    admit(&mut ring, 2_700, yaw_sample(ch, 2_700, 1.0));
    core.advance(ring.seal(ms(2_720)), &mut out);

    admit(&mut ring, 3_800, yaw_sample(ch, 3_800, 1.01));
    core.advance(ring.seal(ms(3_820)), &mut out);

    admit(&mut ring, 4_500, yaw_sample(ch, 4_500, 1.4));
    core.advance(ring.seal(ms(4_520)), &mut out);
    admit(&mut ring, 5_100, yaw_sample(ch, 5_100, 1.8));
    core.advance(ring.seal(ms(5_120)), &mut out);

    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(16));
    let yaw = core.project_overview().trackers[0].stay_aligned_yaw_deg;
    assert!(
        yaw.is_some_and(|v| v < -0.1),
        "expected HeadingEstimator to activate after metadata update, got {yaw:?}"
    );

    // Re-register with mag enabled again: accumulation resets to 0.0° immediately.
    admit(
        &mut ring,
        5_300,
        registered_with_mag(ch, id, Some(Bone::UpperChest), 16, true, true),
    );
    core.advance(ring.seal(ms(5_400)), &mut out);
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
    core.advance(ring.seal(ms(1_240)), &mut out);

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
    assert!(before.trackers[0].stay_aligned_locked);
    assert!(before.trackers[0].stay_aligned_yaw_deg.unwrap().abs() > 0.1);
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

    // Assigning k1 to another bone invalidates Stay Aligned on k1.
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
