use super::*;

#[test]
fn quick_session_reconnect_produces_two_topology_transitions() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let old = channel(1, 0);
    let new = channel(2, 0);
    start_driver(&mut ring, 0, old);
    admit(&mut ring, 0, sample(old, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let (topology, mut cursor) = core.topology_log().subscribe();
    let key = topology.driver_trackers[0].0;
    admit(&mut ring, 2, close(old));
    start_driver(&mut ring, 2, new);
    admit(&mut ring, 2, sample(old, 2, 1.2)); // old session is no longer authorized
    admit(&mut ring, 2, sample(new, 2, 0.0));
    core.advance(ring.seal(ms(2)), &mut out);
    let log = core.topology_log();
    for status in [
        TrackerStatus::Disconnected,
        TrackerStatus::Active(ActiveStatus::Ok),
    ] {
        let Some(TopologyRead::Transition(next)) = log.read(&mut cursor) else {
            panic!("missing transition to {status:?}");
        };
        assert_eq!(
            next.driver_trackers[0],
            (key, Some(Bone::UpperChest), status)
        );
    }
    assert!(log.read(&mut cursor).is_none());
}

#[test]
fn rssi_only_telemetry_preserves_battery_and_temperature() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadio {
                wireless_addr: [1; 6],
            },
            None,
        ),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: tracker,
            captured_at: CaptureTime(ms(0)),
            battery_pct: Some(0.8),
            volts: Some(3.75),
            temp_c: Some(31.5),
            rssi_dbm: Some(-30),
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let initial_revision = core.project_overview().trackers[0].row_revision;

    for at in [1, 2] {
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: tracker,
                captured_at: CaptureTime(ms(at)),
                battery_pct: None,
                volts: None,
                temp_c: None,
                rssi_dbm: Some(-20),
            }),
        );
        core.advance(ring.seal(ms(at)), &mut out);
        let overview = core.project_overview();
        let row = &overview.trackers[0];
        assert_eq!(row.battery_pct, Some(0.8));
        assert_eq!(row.battery_volts, Some(3.75));
        assert_eq!(row.temp_c, Some(31.5));
        assert_eq!(row.rssi_dbm, Some(-20));
        assert_eq!(row.row_revision.0, initial_revision.0 + 1);
    }
}

#[test]
fn dongle_attachment_and_packet_loss_are_projected_per_tracker() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let first = channel(1, 0);
    let second = channel(1, 1);
    let attach = |id: &str| {
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: first.session,
            dongle: DongleId(id.into()),
            meta: Default::default(),
        })
    };
    let register = |channel, tail| {
        registered(
            channel,
            HardwareTrackerId::HidRadio {
                wireless_addr: [tail; 6],
            },
            None,
        )
    };
    admit(&mut ring, 0, open(first, TransportOrigin::HidLegacy));
    admit(&mut ring, 0, register(first, 1));
    core.advance(ring.seal(ms(0)), &mut out);
    let before = core.project_overview();
    assert_eq!(before.trackers[0].dongle_id, None);

    admit(&mut ring, 1, attach("receiver-1"));
    admit(&mut ring, 1, register(second, 2));
    admit(
        &mut ring,
        1,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: second,
            captured_at: CaptureTime(ms(1)),
            received: 7,
            lost: 1,
        }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    let after = core.project_overview();
    let receiver = DongleId("receiver-1".into());
    assert_eq!(after.trackers[0].dongle_id.as_ref(), Some(&receiver));
    assert_eq!(after.trackers[1].dongle_id.as_ref(), Some(&receiver));
    assert!(after.trackers[0].row_revision > before.trackers[0].row_revision);
    assert_eq!(after.trackers[0].packet_loss_pct, None);
    assert_eq!(after.trackers[1].packet_loss_pct, Some(0.125));

    admit(&mut ring, 2, attach("receiver-2"));
    admit(&mut ring, 2, close(first));
    core.advance(ring.seal(ms(2)), &mut out);
    for row in core.project_overview().trackers.iter() {
        assert_eq!(
            row.dongle_id.as_ref().map(|id| id.0.as_ref()),
            Some("receiver-2")
        );
        assert_eq!(row.status, TrackerStatus::Disconnected);
        assert_eq!(row.packet_loss_pct, None);
    }
}

#[test]
fn sample_deadband_suppresses_stationary_noise_while_publishing_real_motion() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [9; 8],
            },
            None,
        ),
    );
    let push_sample = |ring: &mut AdmissionRing, at: u64, deg: f32, acc: f32| {
        let rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, deg.to_radians(), 0.0);
        admit(
            ring,
            at,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: tracker,
                sample: RawSample {
                    captured_at: CaptureTime(ms(at)),
                    pose_time: PoseTime(ms(at)),
                    rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                    position: Some(dangofbt_domain::Point::new(0.0, 1.0, 0.0)),
                    accel_mps2: Some(Vector::new(acc, 0.0, 0.0)),
                    mag_ut: Some(Vector::new(25.0, 0.0, 0.0)),
                },
            }),
        );
    };
    push_sample(&mut ring, 10, 0.0, 0.0);
    core.advance(ring.seal(ms(10)), &mut out);
    let baseline_overview_rev = core.overview_revision();
    let baseline_row_rev = core.project_overview().trackers[0].row_revision;

    // Stationary sub-deadband noise within the same 1-second TPS window must not dirty overview.
    push_sample(&mut ring, 20, 0.01, 0.005);
    push_sample(&mut ring, 30, -0.02, -0.01);
    core.advance(ring.seal(ms(30)), &mut out);
    assert_eq!(core.overview_revision(), baseline_overview_rev);
    assert_eq!(
        core.project_overview().trackers[0].row_revision,
        baseline_row_rev
    );

    // Real motion above the display deadband immediately advances both revisions.
    push_sample(&mut ring, 40, 0.25, 0.05);
    core.advance(ring.seal(ms(40)), &mut out);
    assert!(core.overview_revision() > baseline_overview_rev);
    assert!(core.project_overview().trackers[0].row_revision > baseline_row_rev);
}

#[test]
fn packet_loss_accumulates_over_five_second_rolling_window() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            },
            None,
        ),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    for sec in 1..=5 {
        admit(
            &mut ring,
            sec,
            WorldInput::Ingress(IngressEvent::PacketLoss {
                channel: ch,
                captured_at: CaptureTime(ms(sec * 1000)),
                received: 200,
                lost: 1,
            }),
        );
        core.advance(ring.seal(ms(sec * 1000)), &mut out);
    }

    let five_sec = core.project_overview();
    assert_eq!(five_sec.trackers[0].packets_received, Some(1000));
    assert_eq!(five_sec.trackers[0].packets_lost, Some(5));
    assert_eq!(five_sec.trackers[0].total_packets_received, Some(1000));
    assert_eq!(five_sec.trackers[0].total_packets_lost, Some(5));
    let expected = 5.0f32 / 1005.0f32;
    assert!((five_sec.trackers[0].packet_loss_pct.unwrap() - expected).abs() < 1e-6);

    admit(
        &mut ring,
        6,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: ch,
            captured_at: CaptureTime(ms(6000)),
            received: 200,
            lost: 0,
        }),
    );
    core.advance(ring.seal(ms(6000)), &mut out);
    let six_sec = core.project_overview();
    assert_eq!(six_sec.trackers[0].packets_received, Some(1000));
    assert_eq!(six_sec.trackers[0].packets_lost, Some(4));
    assert_eq!(six_sec.trackers[0].total_packets_received, Some(1200));
    assert_eq!(six_sec.trackers[0].total_packets_lost, Some(5));
    let expected_six = 4.0f32 / 1004.0f32;
    assert!((six_sec.trackers[0].packet_loss_pct.unwrap() - expected_six).abs() < 1e-6);

    admit(
        &mut ring,
        7,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: ch,
            captured_at: CaptureTime(ms(7000)),
            received: 0,
            lost: 0,
        }),
    );
    core.advance(ring.seal(ms(7000)), &mut out);
    let seven_sec = core.project_overview();
    assert_eq!(seven_sec.trackers[0].packets_received, Some(800));
    assert_eq!(seven_sec.trackers[0].packets_lost, Some(3));
    assert_eq!(seven_sec.trackers[0].total_packets_received, Some(1200));
    assert_eq!(seven_sec.trackers[0].total_packets_lost, Some(5));
}

#[test]
fn tracking_paused_propagates_to_overview_and_coalescer() {
    use crate::{OverviewCadence, OverviewCoalescer};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut ui = OverviewCoalescer::new(OverviewCadence::Normal);

    assert!(!core.project_overview().tracking_paused);
    let baseline = ui
        .poll(ms(0), core.overview_revision(), || core.project_overview())
        .unwrap();
    assert!(!baseline.header.unwrap().tracking_paused);

    admit(&mut ring, 100, command(1, Command::SetPauseTracking(true)));
    core.advance(ring.seal(ms(100)), &mut out);
    assert!(core.project_overview().tracking_paused);
    let delta = ui
        .poll(ms(100), core.overview_revision(), || {
            core.project_overview()
        })
        .unwrap();
    assert!(delta.header.unwrap().tracking_paused);

    admit(&mut ring, 200, command(2, Command::SetPauseTracking(false)));
    core.advance(ring.seal(ms(200)), &mut out);
    assert!(!core.project_overview().tracking_paused);
    let resumed = ui
        .poll(ms(200), core.overview_revision(), || {
            core.project_overview()
        })
        .unwrap();
    assert!(!resumed.header.unwrap().tracking_paused);
}

#[test]
fn repeated_identical_poses_do_not_restart_interpolation() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Udp {
        device_mac_or_host: "AA:BB:CC:DD:EE:09".into(),
        sensor_index: 0,
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(&mut ring, 0, registered(ch, id, Some(Bone::Hip)));
    let start = Rotation::<WorldSpace, WorldSpace>::IDENTITY;
    let target = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.8, 0.0);
    admit(&mut ring, 0, sample_pose(ch, 0, Some(start), None));
    core.advance(ring.seal(ms(0)), &mut out);

    admit(&mut ring, 10, sample_pose(ch, 10, Some(target), None));
    core.advance(ring.seal(ms(10)), &mut out);
    let mid = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;

    // Compare advancing to ms(14) with vs without a duplicate identical pose at ms(12):
    // the duplicate must not restart interpolation, so both produce identical orientation.
    let mut baseline = engine();
    let mut base_out = Collect::default();
    let mut base_ring = AdmissionRing::new(32, 4);
    admit(&mut base_ring, 0, open(ch, TransportOrigin::Udp));
    admit(
        &mut base_ring,
        0,
        registered(
            ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:09".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut base_ring, 0, sample_pose(ch, 0, Some(start), None));
    baseline.advance(base_ring.seal(ms(0)), &mut base_out);
    admit(&mut base_ring, 10, sample_pose(ch, 10, Some(target), None));
    baseline.advance(base_ring.seal(ms(10)), &mut base_out);
    baseline.advance(base_ring.seal(ms(12)), &mut base_out);
    let expected = base_out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;

    admit(&mut ring, 12, sample_pose(ch, 12, Some(target), None));
    core.advance(ring.seal(ms(12)), &mut out);
    let after = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        after.angle_between(expected) < 1e-6,
        "identical pose must not restart interpolation (mid={mid:?}, after={after:?}, expected={expected:?})"
    );
}

#[test]
fn tracker_imu_diagnostics_emit_distinct_raw_and_adjusted_streams_at_source_timestamps() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(32, 8);
    let mut out = Collect::default();
    let ch = channel(1, 0);

    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [19; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id, None));
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let key = overview.trackers[0].key;
    let epoch = overview.profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let base_rot =
        Rotation::<dangofbt_domain::SensorSpace, dangofbt_domain::WorldSpace>::from_euler_yxz(
            0.0,
            30.0_f32.to_radians(),
            0.0,
        );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(18)),
                pose_time: PoseTime(ms(18)),
                rotation: Some(RawRotation::from_wire_xyzw(base_rot.xyzw())),
                position: None,
                accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                mag_ut: None,
            },
        }),
    );
    admit(&mut ring, 30, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(30)), &mut out);

    let moved_rot =
        Rotation::<dangofbt_domain::SensorSpace, dangofbt_domain::WorldSpace>::from_euler_yxz(
            10.0_f32.to_radians(),
            75.0_f32.to_radians(),
            -5.0_f32.to_radians(),
        );
    let source_capture = CaptureTime(ms(42));
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: source_capture,
                pose_time: PoseTime(ms(42)),
                rotation: Some(RawRotation::from_wire_xyzw(moved_rot.xyzw())),
                position: None,
                accel_mps2: Some(Vector::new(2.0, 0.0, 0.0)),
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(50)), &mut out);

    let diag = out
        .imu_samples
        .iter()
        .rev()
        .find(|sample| sample.captured_at == source_capture)
        .expect("diagnostic IMU sample at source CaptureTime");
    assert_eq!(diag.key, key);
    assert_eq!(diag.captured_at, source_capture);
    let raw_rot = diag.raw_rotation_deg.expect("raw rotation");
    let adj_rot = diag.adjusted_rotation_deg.expect("adjusted rotation");
    assert_ne!(raw_rot, adj_rot);
    let raw_acc = diag.raw_accel_mps2.expect("raw acceleration");
    let lin_acc = diag.linear_accel_mps2.expect("linear acceleration");
    assert_eq!(raw_acc, [2.0, 0.0, 0.0]);
    assert_ne!(raw_acc, lin_acc);
}

#[test]
fn hid_tracker_without_imu_or_rotation_keeps_error_status_across_rssi_telemetry() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 2);

    admit(&mut ring, 0, open(ch, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                wireless_addr: [0x3B, 0x61, 0x60, 0x3E, 0x43, 0x67],
            }),
            meta: TrackerHardwareMeta::default(),
        }),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: ch,
            status: TrackerStatus::Error,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: ch,
            captured_at: CaptureTime(ms(20)),
            battery_pct: Some(0.8),
            volts: Some(3.9),
            temp_c: None,
            rssi_dbm: Some(-55),
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);

    let overview = core.project_overview();
    assert_eq!(overview.trackers.len(), 1);
    let row = &overview.trackers[0];
    assert_eq!(row.status, TrackerStatus::Error);
    assert_eq!(row.rssi_dbm, Some(-55));
    assert_eq!(row.rotation_deg, None);
    assert_eq!(row.hardware.as_ref().map(|h| h.imu_type), Some(0));
}

#[test]
fn hid_freshness_is_per_channel_and_late_motion_does_not_refresh_watchdog() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let tracker = channel(1, 0);
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [3; 8],
            },
            None,
        ),
    );
    let mut push = |arrival, pose, rot: Option<f32>, accel: Option<f32>| {
        admit(
            &mut ring,
            arrival,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: tracker,
                sample: RawSample {
                    captured_at: CaptureTime(ms(arrival)),
                    pose_time: PoseTime(ms(pose)),
                    rotation: rot
                        .map(|y| RawRotation::from_wire_xyzw([0.0, y, 0.0, (1.0 - y * y).sqrt()])),
                    accel_mps2: accel.map(|x| Vector::new(x, 0.0, 0.0)),
                    position: None,
                    mag_ut: None,
                },
            }),
        );
    };
    push(100, 90, Some(0.0), Some(0.1));
    push(130, 120, None, Some(1.0));
    push(140, 110, Some(0.5), Some(8.0));
    push(1950, 100, Some(0.25), None);
    core.advance(ring.seal(ms(1950)), &mut out);
    let overview = core.project_overview();
    let row = &overview.trackers[0];
    assert_eq!(row.rotation_xyzw.unwrap()[1], 0.5);
    assert_eq!(row.accel_mps2, Some([1.0, 0.0, 0.0]));
    assert_eq!(out.imu_samples.len(), 3);
    core.advance(ring.seal(ms(2150)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
}

#[test]
fn stationary_accel_anomaly_flags_bad_imu_and_ignores_healthy_moving_and_reference() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(512, 16);

    let bad_ch = channel(1, 0);
    let healthy_ch = channel(1, 1);
    let head_ch = channel(2, 0);

    let bad_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [1; 8],
    };
    let healthy_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [2; 8],
    };
    let head_id = HardwareTrackerId::Driver {
        hardware_id: "hmd".into(),
    };

    admit(&mut ring, 0, open(bad_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(bad_ch, bad_id.clone(), Some(Bone::Hip)),
    );
    admit(
        &mut ring,
        0,
        registered(healthy_ch, healthy_id.clone(), Some(Bone::UpperChest)),
    );
    admit(&mut ring, 0, open(head_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: head_ch,
            identity: TrackerIdentity::Persistent(head_id.clone()),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );

    let push_sample =
        |ring: &mut AdmissionRing, ch: LiveChannel, t_ms: u64, yaw_deg: f32, accel: [f32; 3]| {
            let q =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw_deg.to_radians(), 0.0);
            admit(
                ring,
                t_ms,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t_ms)),
                        pose_time: PoseTime(ms(t_ms)),
                        rotation: Some(RawRotation::from_wire_xyzw(q.xyzw())),
                        position: None,
                        accel_mps2: Some(Vector::new(accel[0], accel[1], accel[2])),
                        mag_ut: None,
                    },
                }),
            );
        };

    // Phase 1 (0..1200ms at 50 Hz):
    // - bad_ch: stationary with sustained ~1.74 m/s^2 gravity-leakage bias.
    // - healthy_ch: stationary with alternating +-2.0 m/s^2 vibration (cancels in vector EMA).
    // - head_ch: reliable reference with high accel (must be ignored).
    for step in 0..=60 {
        let t = step * 20;
        push_sample(&mut ring, bad_ch, t, 0.0, [-1.7, -0.3, 0.2]);
        let sign = if step % 2 == 0 { 1.0 } else { -1.0 };
        push_sample(&mut ring, healthy_ch, t, 0.0, [2.0 * sign, 0.0, 0.0]);
        push_sample(&mut ring, head_ch, t, 0.0, [2.5, 0.0, 0.0]);
        if t == 600 || t == 1200 {
            core.advance(ring.seal(ms(t)), &mut out);
            let ov = core.project_overview();
            let find = |id: &HardwareTrackerId| {
                ov.trackers
                    .iter()
                    .find(
                        |row| matches!(&row.identity, TrackerIdentity::Persistent(hw) if hw == id),
                    )
                    .unwrap()
                    .accel_calibration_anomaly_mps2
            };
            if t == 600 {
                assert_eq!(find(&bad_id), None, "must not fire before 0.8s sustained");
            } else {
                let anomaly = find(&bad_id).expect("bad Hip IMU should latch anomaly after >=0.8s");
                assert!(
                    (1.5..=1.8).contains(&anomaly),
                    "unexpected anomaly magnitude: {anomaly}"
                );
            }
            assert_eq!(
                find(&healthy_id),
                None,
                "oscillatory vibration must not trigger"
            );
            assert_eq!(find(&head_id), None, "reliable reference must not trigger");
        }
    }

    // Phase 2 (1220..2800ms):
    // - bad_ch relaxes to clean rest (0.1 m/s^2) -> anomaly stays latched for inspection.
    // - healthy_ch spins at 40 deg/s with 2.5 m/s^2 centripetal accel -> must NOT trigger.
    for step in 61..=140 {
        let t = step * 20;
        let yaw_deg = (step - 60) as f32 * 0.8; // 40 deg/s
        push_sample(&mut ring, bad_ch, t, 0.0, [0.1, 0.0, 0.0]);
        push_sample(&mut ring, healthy_ch, t, yaw_deg, [2.5, 0.0, 0.0]);
    }
    core.advance(ring.seal(ms(2800)), &mut out);
    let ov = core.project_overview();
    let bad = ov
        .trackers
        .iter()
        .find(|row| matches!(&row.identity, TrackerIdentity::Persistent(hw) if hw == &bad_id))
        .unwrap();
    let healthy = ov
        .trackers
        .iter()
        .find(|row| matches!(&row.identity, TrackerIdentity::Persistent(hw) if hw == &healthy_id))
        .unwrap();
    assert!(
        bad.accel_calibration_anomaly_mps2.is_some(),
        "latched anomaly must persist after VQF relaxes"
    );
    assert_eq!(
        healthy.accel_calibration_anomaly_mps2, None,
        "moving IMU with high centripetal accel must not trigger"
    );
}

#[test]
fn stationary_accel_anomaly_clears_on_accel_calibration_success_and_disconnect() {
    use dangofbt_domain::{
        TrackerCalibrationEvent, TrackerCalibrationKind, TrackerCalibrationOutcome,
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
    };

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(512, 16);
    let ch = channel(1, 0);

    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [9; 8],
            },
            Some(Bone::Hip),
        ),
    );

    let feed_bad_window =
        |core: &mut TrackingCore, ring: &mut AdmissionRing, out: &mut Collect, start_ms: u64| {
            for step in 0..=60 {
                let t = start_ms + step * 20;
                admit(
                    ring,
                    t,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: ch,
                        sample: RawSample {
                            captured_at: CaptureTime(ms(t)),
                            pose_time: PoseTime(ms(t)),
                            rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                            position: None,
                            accel_mps2: Some(Vector::new(-1.8, 0.0, 0.0)),
                            mag_ut: None,
                        },
                    }),
                );
            }
            core.advance(ring.seal(ms(start_ms + 1200)), out);
        };

    feed_bad_window(&mut core, &mut ring, &mut out, 0);
    assert!(
        core.project_overview().trackers[0]
            .accel_calibration_anomaly_mps2
            .is_some()
    );

    // Completing 6-sided accelerometer calibration on the tracker clears the warning.
    admit(
        &mut ring,
        1300,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(1300)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x1234_5678,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::Calibration {
                    kind: TrackerCalibrationKind::AccelPoses,
                    auto_origin: false,
                    event: TrackerCalibrationEvent::End,
                    outcome: TrackerCalibrationOutcome::Success,
                    operation_id: 1,
                    phase: 6,
                    detail: 0,
                },
            },
        }),
    );
    core.advance(ring.seal(ms(1300)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].accel_calibration_anomaly_mps2,
        None
    );

    // Re-trigger and verify disconnect also clears the warning.
    feed_bad_window(&mut core, &mut ring, &mut out, 2000);
    assert!(
        core.project_overview().trackers[0]
            .accel_calibration_anomaly_mps2
            .is_some()
    );
    admit(&mut ring, 3300, close(ch));
    core.advance(ring.seal(ms(3300)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].accel_calibration_anomaly_mps2,
        None
    );
}
