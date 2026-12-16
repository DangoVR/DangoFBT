use super::*;

#[test]
fn reliable_admission_preserves_pending_commands_at_capacity() {
    let mut ring = AdmissionRing::new(3, 1);
    let channel = channel(1, 0);
    admit(&mut ring, 0, sample(channel, 0, 0.1));
    admit(&mut ring, 0, sample(channel, 0, 0.2));
    assert_eq!(
        ring.admit(ms(0), sample(channel, 0, 0.3)).unwrap(),
        Admission::SampleDropped
    );
    admit(&mut ring, 0, open(channel, TransportOrigin::Driver));
    let command = ring
        .admit(ms(0), command(1, Command::Reset(ResetKind::Full)))
        .unwrap_err()
        .into_input();
    let first = ring.seal(ms(0));
    assert_eq!(first.events.len(), 3);
    assert!(
        first
            .events
            .windows(2)
            .all(|pair| pair[0].stamp < pair[1].stamp)
    );
    let last = first.events[2].stamp;
    let Admission::Accepted(retried) = ring.admit(ms(0), command).unwrap() else {
        panic!("reliable command must not drop");
    };
    assert!(retried.at > last.at);
    assert!(retried.seq > last.seq);
    assert!(ring.seal(ms(0)).events.is_empty());
    assert_eq!(ring.seal(ms(1)).events[0].stamp, retried);
}

#[test]
fn driver_tps_counts_pose_changes_while_repeated_polls_keep_the_tracker_online() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(512, 4);
    let ch = channel(1, 0);
    start_driver(&mut ring, 0, ch);

    // At 500 polls/s each position occurs twice, then the final pose holds for a second.
    for i in 0..1000 {
        let at = (i + 1) * 2;
        let x = (i.min(499) / 2) as f32 * 0.001;
        let w = if i % 2 == 0 { 1.0 } else { -1.0 };
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(at)),
                    pose_time: PoseTime(ms(at)),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, w])),
                    position: Some(dangofbt_domain::Point::new(x, 1.0, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
        if at % 1000 == 0 {
            core.advance(ring.seal(ms(at)), &mut out);
            let overview = core.project_overview();
            let row = &overview.trackers[0];
            assert_eq!(row.status, TrackerStatus::Active(ActiveStatus::Ok));
            assert_eq!(row.tps, if at == 1000 { 250 } else { 0 });
        }
    }

    for at in [2100, 2200, 3000] {
        admit(&mut ring, at, sample(ch, at, 0.01));
    }
    core.advance(ring.seal(ms(3000)), &mut out);
    assert_eq!(core.project_overview().trackers[0].tps, 1);
}

#[test]
fn replay_matches_live_frames_skips_and_ordered_bvh_tap() {
    let mut core = engine();
    let mut live = Collect::default();
    let mut journal = ReplayJournal::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let mut advance = |horizon, ring: &mut AdmissionRing| {
        let sealed = ring.seal(horizon);
        journal.record(&sealed);
        core.advance(sealed, &mut live);
    };
    start_driver(&mut ring, 0, channel);
    admit(&mut ring, 0, sample(channel, 0, 0.3));
    advance(ms(0), &mut ring);
    admit(
        &mut ring,
        2,
        command(
            1,
            Command::StartBvhRecording {
                path: "capture.bvh".into(),
            },
        ),
    );
    admit(&mut ring, 2, sample(channel, 1, 0.5));
    advance(ms(2), &mut ring);
    // Slots 4 and 6 are late, slot 8 is still within the 500 µs wake-up tolerance.
    admit(&mut ring, 7, sample(channel, 6, 0.8));
    advance(
        MonoTime::from_elapsed(Duration::from_micros(8300)),
        &mut ring,
    );
    admit(&mut ring, 10, command(2, Command::StopBvhRecording));
    advance(ms(10), &mut ring);
    admit(&mut ring, 12, close(channel));
    advance(ms(12), &mut ring);
    advance(ms(100), &mut ring);
    assert_eq!(core.next_deadline().as_duration(), 2 * IDLE_TICK);

    let mut offline = Collect::default();
    let mut runner = ReplayRunner::new(engine());
    runner.run(&journal, &mut offline);
    assert_eq!(runner.now(), ms(100));
    assert_eq!(
        live.poses
            .iter()
            .map(|frame| frame.solved_at.0)
            .collect::<Vec<_>>(),
        [ms(0), ms(2), ms(8), ms(10), ms(100)]
    );
    assert_eq!(live.poses.len(), offline.poses.len());
    for (live, offline) in live.poses.iter().zip(&offline.poses) {
        assert_frame_bits(live, offline);
    }
    assert_eq!(live.bvh, [2, 3]);
    assert_eq!(live.bvh, offline.bvh);

    let total_skipped = |output: &Collect| {
        output
            .effects
            .iter()
            .filter_map(|effect| match effect {
                EngineEffect::PoseSlotsSkipped { count, .. } => Some(count),
                _ => None,
            })
            .sum::<u128>()
    };
    assert_eq!(total_skipped(&live), 2);
    assert_eq!(total_skipped(&live), total_skipped(&offline));
}

#[test]
fn hid_watchdog_distinguishes_wom_sleep_from_timeout_and_resumes_on_capture() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let sleeping = channel(1, 0);
    let timed_out = channel(1, 1);
    admit(&mut ring, 0, open(sleeping, TransportOrigin::HidV3));
    for (channel, tail, deadline) in [(sleeping, 1, 2500), (timed_out, 2, 10_000)] {
        admit(
            &mut ring,
            0,
            registered(
                channel,
                HardwareTrackerId::HidRadio {
                    wireless_addr: [0, 0, 0, 0, 0, tail],
                },
                None,
            ),
        );
        admit(
            &mut ring,
            0,
            WorldInput::Ingress(IngressEvent::WakeOnMotion {
                channel,
                captured_at: CaptureTime(ms(0)),
                deadline: Some(ms(deadline)),
            }),
        );
    }
    core.advance(ring.seal(ms(0)), &mut out);
    core.advance(ring.seal(ms(2000)), &mut out);
    let overview = core.project_overview();
    assert_eq!(
        overview.trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert_eq!(
        overview.trackers[1].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
    admit(&mut ring, 2001, sample(sleeping, 2001, 0.0));
    admit(
        &mut ring,
        2001,
        command(3, Command::AutoBone(AutoBoneCommand::QueryAvailability)),
    );
    core.advance(ring.seal(ms(2001)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::AutoBoneAvailability {
            availability: AutoBoneAvailability::Available,
            ..
        }
    )));
    core.set_autobone_worker_available(false);
    out.effects.clear();
    admit(
        &mut ring,
        2002,
        command(4, Command::AutoBone(AutoBoneCommand::QueryAvailability)),
    );
    core.advance(ring.seal(ms(2002)), &mut out);
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::AutoBoneAvailability {
            availability: AutoBoneAvailability::Unavailable,
            ..
        }
    )));
}

#[test]
fn udp_timeout_delay_adds_to_udp_timeout() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);

    let settings =
        SettingsProfile::from_json(r#"{"trackersConfig": {"timeoutDelay": 10.0}}"#).unwrap();
    core.register_settings_profile("udp".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("udp".into())),
    );

    let ch = channel(1, 0);
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        0,
        registered(
            ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "11:22:33:44:55:66".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 0, sample(ch, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);

    // At 5_000 ms (UDP_TIMEOUT), tracker transitions to TimedOut.
    core.advance(
        SealedAdvance {
            horizon: ms(5_000),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );

    // At 14_999 ms (< UDP_TIMEOUT + 10s), tracker is still TimedOut (not Disconnected).
    core.advance(
        SealedAdvance {
            horizon: ms(14_999),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );

    // At 15_000 ms (UDP_TIMEOUT + 10s), tracker disconnects.
    core.advance(
        SealedAdvance {
            horizon: ms(15_000),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Disconnected
    );
}
