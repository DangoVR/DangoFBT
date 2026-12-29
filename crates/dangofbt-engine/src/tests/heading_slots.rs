//! White-box tests of slot timing and solver state in world::heading.
use super::*;
use dangofbt_domain::{
    BoneState, CaptureTime, ChannelIndex, Command, HardwareTrackerId, IngressEvent, LiveChannel,
    PoseFrame, RawSample, Revision, SessionId, TrackerHardwareMeta, TransportOrigin, Vector,
};
use dangofbt_state::{PersistentSnapshot, SettingsProfile};

#[derive(Default)]
struct NoopSink;
impl EngineSink for NoopSink {
    fn on_pose_solved(&mut self, _frame: &PoseFrame) {}
    fn on_effect(&mut self, _effect: crate::EngineEffect) {}
}

fn active_hip() -> (World, SkeletonSolver, TrackerKey, LiveChannel) {
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(true);
    let mut snapshot = PersistentSnapshot::new(Revision(0));
    snapshot = PersistentSnapshot::from_profiles(
        Revision(0),
        snapshot.global().clone(),
        settings,
        snapshot.user().clone(),
        snapshot.devices().clone(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut world = World::new(&snapshot);
    let mut sink = NoopSink;

    let channel = LiveChannel {
        session: SessionId(std::num::NonZeroU64::MIN),
        channel: ChannelIndex(0),
    };
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [0x61; 8],
    };
    let at = MonoTime::from_elapsed(Duration::from_millis(100));
    world.ingress(
        at,
        &IngressEvent::SessionOpened {
            session: channel.session,
            origin: TransportOrigin::HidV3,
        },
        &mut solver,
        &mut sink,
    );
    world.ingress(
        at,
        &IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(id),
            meta: TrackerHardwareMeta {
                imu_type: 3,
                intended_role: Some(Bone::Hip),
                ..TrackerHardwareMeta::default()
            },
        },
        &mut solver,
        &mut sink,
    );
    let key = world.trackers.iter().next().unwrap().key;
    let epoch = world.profile_epoch();
    world.command(
        at,
        std::num::NonZeroU64::MIN,
        &Command::AssignTracker {
            tracker: key,
            epoch,
            bone: Some(Bone::Hip),
        },
        &mut solver,
        &mut sink,
    );

    world.ingress(
        at,
        &IngressEvent::Sample {
            channel,
            sample: RawSample {
                captured_at: CaptureTime(at),
                pose_time: PoseTime(at),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: None,
                accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                mag_ut: None,
            },
        },
        &mut solver,
        &mut sink,
    );

    (world, solver, key, channel)
}

#[test]
fn full_reset_preserves_the_local_heading_slot_cadence() {
    let (mut world, mut solver, _, _) = active_hip();
    let mut sink = NoopSink;
    let ms = |n| MonoTime::from_elapsed(Duration::from_millis(n));
    world.step_heading_slot(ms(100), &mut solver, &mut sink);
    world.heading.on_full_reset();
    // Full reset clears the estimator's derivatives between two 50 Hz slots.
    // The 250 Hz engine tick must not start another slot four ms later.
    world.step_heading_slot(ms(104), &mut solver, &mut sink);
    assert_eq!(world.last_heading_slot_at, Some(ms(100)));
    assert!(world.heading.last_step_at().is_none());
    world.step_heading_slot(ms(120), &mut solver, &mut sink);
    assert_eq!(world.last_heading_slot_at, Some(ms(120)));
    assert_eq!(world.heading.last_step_at(), Some(ms(120)));
}

#[test]
fn hid_heading_delay_never_rewinds_and_ignores_unassigned_receivers() {
    let (mut world, mut solver, _, hip) = active_hip();
    let mut sink = NoopSink;
    let ms = |n| MonoTime::from_elapsed(Duration::from_millis(n));
    let slow = LiveChannel {
        channel: ChannelIndex(1),
        ..hip
    };
    world.ingress(
        ms(110),
        &IngressEvent::TrackerRegistered {
            channel: slow,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [0x62; 8],
            }),
            meta: TrackerHardwareMeta {
                imu_type: 3,
                ..Default::default()
            },
        },
        &mut solver,
        &mut sink,
    );

    // The assigned receiver's delay jumps from 0 to 100 ms. Hold the
    // target until the 20 ms steps catch up, then resume at the new lag.
    for (tick, slot) in [
        (200, 200),
        (220, 200),
        (240, 200),
        (260, 200),
        (280, 220),
        (300, 240),
    ] {
        for (channel, delay) in [(slow, 190), (hip, 100)] {
            if channel == hip && tick == 200 {
                continue;
            }
            let q = dangofbt_solver::yaw_rotation(tick as f32 * 0.001);
            world.ingress(
                ms(tick),
                &IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(tick)),
                        pose_time: PoseTime(ms(tick - delay)),
                        rotation: Some(RawRotation::from_wire_xyzw(q.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                },
                &mut solver,
                &mut sink,
            );
        }
        world.step_heading_slot(ms(tick), &mut solver, &mut sink);
        assert_eq!(world.last_heading_slot_at, Some(ms(slot)), "tick {tick}");
        if tick == 280 {
            world.command(
                ms(tick),
                std::num::NonZeroU64::MIN,
                &Command::Reset(dangofbt_domain::ResetKind::Full),
                &mut solver,
                &mut sink,
            );
        }
        world.step_heading_slot(ms(tick + 1), &mut solver, &mut sink);
        assert_eq!(world.heading.last_step_at(), Some(ms(tick)));
    }
}

#[test]
fn hid_stall_and_catchup_predict_only_elapsed_pose_time() {
    let ms = |n| MonoTime::from_elapsed(Duration::from_millis(n));
    let run = |schedule: &[(u64, u64)]| {
        let (mut world, mut solver, key, channel) = active_hip();
        let mut sink = NoopSink;
        world.step_heading_slot(ms(200), &mut solver, &mut sink);
        let initial = world.inputs[&key].heading_sigma_deg.unwrap();
        for &(tick, pose) in schedule {
            world.ingress(
                ms(tick),
                &IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(tick)),
                        pose_time: PoseTime(ms(pose)),
                        rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                        position: None,
                        accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                        mag_ut: None,
                    },
                },
                &mut solver,
                &mut sink,
            );
            world.step_heading_slot(ms(tick), &mut solver, &mut sink);
            if pose <= 160 {
                assert_eq!(world.inputs[&key].heading_sigma_deg, Some(initial));
            }
        }
        let sigma = world.inputs[&key].heading_sigma_deg.unwrap();
        assert!(sigma > initial);
        sigma
    };
    // Both trajectories visit 140, 160, 180 and 260 ms. Only the first holds
    // 140 for three extra ticks before squeezing an 80 ms step into one tick.
    let delayed = run(&[
        (220, 120),
        (240, 140),
        (260, 160),
        (280, 180),
        (300, 200),
        (320, 280),
    ]);
    let local = run(&[(220, 180), (240, 200), (320, 280)]);
    assert_eq!(delayed, local);
}

#[test]
fn reset_statistics_do_not_change_the_heading_response() {
    let (mut world, mut solver, key, channel) = active_hip();
    let mut sink = NoopSink;
    let mut replay = |with_history: bool| {
        if with_history {
            let drift = world.telemetry.drift_estimators.get_mut(&key).unwrap();
            drift.record(MonoTime::from_elapsed(Duration::ZERO), 0.0);
            assert!(drift.record(MonoTime::from_elapsed(Duration::from_secs(60)), 30.0));
        }
        world.heading.reset_all();
        let start = if with_history { 70_000 } else { 65_000 };
        for tick in 0..=160 {
            let at = MonoTime::from_elapsed(Duration::from_millis(start + tick * 20));
            let yaw = ((tick as f32 - 65.0).max(0.0) * 0.012).to_radians();
            let q = dangofbt_solver::yaw_rotation(yaw);
            world.ingress(
                at,
                &IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(at),
                        pose_time: PoseTime(at),
                        rotation: Some(RawRotation::from_wire_xyzw(q.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                },
                &mut solver,
                &mut sink,
            );
            world.step_heading_slot(at, &mut solver, &mut sink);
        }
        world.inputs[&key].heading_yaw_rad.to_degrees()
    };
    let before = replay(false);
    let after = replay(true);
    assert!(
        before < -0.5 && (after - before).abs() < 0.01,
        "{before} vs {after}"
    );
}

#[test]
fn bypass_toggle_with_zero_new_packets_updates_solver_world_acceleration_and_keeps_raw_row_accel() {
    let (mut world, mut solver, key, _) = active_hip();
    let mut sink = NoopSink;
    // Simulate a learned 90 deg yaw correction and project with Continuous Calibration active.
    let yaw_rad = std::f32::consts::FRAC_PI_2;
    world.inputs.get_mut(&key).unwrap().heading_yaw_rad = yaw_rad;
    world.apply_continuous_calibration_projection(&mut solver);
    let active_accel = world.inputs[&key].last_sent_acceleration.unwrap();
    assert!(
        active_accel.0[0].abs() < 1e-4 && (active_accel.0[2] + 1.0).abs() < 1e-4,
        "expected active solver world accel ~(0, 0, -1), got {active_accel:?}"
    );
    assert_eq!(
        world.trackers.get(key).unwrap().accel_mps2,
        Some([1.0, 0.0, 0.0])
    );

    // Toggle bypass ON with ZERO new packets: solver world accel rotates to unadjusted (1, 0, 0),
    // while UI row.accel_mps2 remains raw sensor accel (1, 0, 0).
    world
        .cmd_set_continuous_calibration_bypass(true, &mut solver, &mut sink)
        .unwrap();
    let bypassed_accel = world.inputs[&key].last_sent_acceleration.unwrap();
    assert!(
        (bypassed_accel.0[0] - 1.0).abs() < 1e-4 && bypassed_accel.0[2].abs() < 1e-4,
        "expected unadjusted solver world accel ~(1, 0, 0) while bypassed, got {bypassed_accel:?}"
    );
    assert_eq!(
        world.trackers.get(key).unwrap().accel_mps2,
        Some([1.0, 0.0, 0.0])
    );

    // Toggle bypass OFF with ZERO new packets: solver world accel rotates back to (0, 0, -1).
    world
        .cmd_set_continuous_calibration_bypass(false, &mut solver, &mut sink)
        .unwrap();
    let resumed_accel = world.inputs[&key].last_sent_acceleration.unwrap();
    assert!(
        resumed_accel.0[0].abs() < 1e-4 && (resumed_accel.0[2] + 1.0).abs() < 1e-4,
        "expected calibrated solver world accel ~(0, 0, -1) after resume, got {resumed_accel:?}"
    );
}

#[test]
fn paused_tracking_skips_heading_calibration_and_resumes_cleanly() {
    let (mut world, mut solver, key, hip) = active_hip();
    let mut sink = NoopSink;
    let ms = |n| MonoTime::from_elapsed(Duration::from_millis(n));

    world.step_heading_slot(ms(100), &mut solver, &mut sink);
    assert_eq!(world.heading.last_step_at(), Some(ms(100)));
    let yaw_before = world.inputs[&key].heading_yaw_rad;
    let axes_before = world.inputs[&key].joint_axes;

    world.command(
        ms(110),
        std::num::NonZeroU64::MIN,
        &Command::SetPauseTracking(true),
        &mut solver,
        &mut sink,
    );

    // Turning the tracker while paused must not advance the heading estimator or mutate state.
    for tick in [120_u64, 140, 160] {
        let q = dangofbt_solver::yaw_rotation(0.6 + tick as f32 * 0.005);
        world.ingress(
            ms(tick),
            &IngressEvent::Sample {
                channel: hip,
                sample: RawSample {
                    captured_at: CaptureTime(ms(tick)),
                    pose_time: PoseTime(ms(tick)),
                    rotation: Some(RawRotation::from_wire_xyzw(q.xyzw())),
                    position: None,
                    accel_mps2: Some(Vector::new(0.0, 0.0, 0.5)),
                    mag_ut: None,
                },
            },
            &mut solver,
            &mut sink,
        );
        world.step_heading_slot(ms(tick), &mut solver, &mut sink);
        assert_eq!(world.heading.last_step_at(), Some(ms(100)));
        assert_eq!(world.inputs[&key].heading_yaw_rad, yaw_before);
        assert_eq!(world.inputs[&key].joint_axes, axes_before);
    }

    // Unpausing clears stale derivative windows and lets heading calibration resume cleanly.
    world.command(
        ms(180),
        std::num::NonZeroU64::MIN,
        &Command::SetPauseTracking(false),
        &mut solver,
        &mut sink,
    );
    assert!(world.last_heading_slot_at.is_none());
    assert!(world.heading.last_step_at().is_none());

    world.step_heading_slot(ms(200), &mut solver, &mut sink);
    assert_eq!(world.heading.last_step_at(), Some(ms(200)));
}
