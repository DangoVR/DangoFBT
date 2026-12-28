use dangofbt_domain::{Point, Revision, SkeletonProportions};
use dangofbt_state::PersistentSnapshot;

use super::*;

#[derive(Default)]
struct LastPoseSink {
    last: Option<PoseFrame>,
}

impl EngineSink for LastPoseSink {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.last = Some(*frame);
    }

    fn on_effect(&mut self, _effect: EngineEffect) {}
}

fn yaw_rot(rad: f32) -> Rotation<WorldSpace, WorldSpace> {
    Rotation::from_euler_yxz(0.0, rad, 0.0)
}

fn quat_to_world_yaw_rad(q: Rotation<dangofbt_domain::BoneSpace, WorldSpace>) -> f32 {
    let m = q.to_mat3();
    let [fx, fz] = [-m[0][2], -m[2][2]];
    (-fx).atan2(-fz)
}

fn signed_angle_diff_deg(a_rad: f32, b_rad: f32) -> f32 {
    let mut d = (a_rad - b_rad) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d.to_degrees()
}

fn percentile_95(values: &mut [f32]) -> f32 {
    assert!(!values.is_empty());
    values.sort_by(f32::total_cmp);
    let idx = ((values.len() * 95) / 100).min(values.len() - 1);
    values[idx]
}

type RigTuple = (
    TrackingCore,
    AdmissionRing,
    Option<LiveChannel>,
    Vec<(Bone, LiveChannel, HardwareTrackerId)>,
);

fn setup_rig(continuous_calibration: bool, with_hmd: bool, imu_bones: &[Bone]) -> RigTuple {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::new(solver);
    let mut ring = AdmissionRing::new(128, 8);
    let mut sink = LastPoseSink::default();

    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(continuous_calibration);
    let profile_name = if continuous_calibration {
        "heading-on"
    } else {
        "heading-off"
    };
    core.register_settings_profile(profile_name.into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile(profile_name.into())),
    );

    let hmd_ch = with_hmd.then(|| channel(1, 0));
    if let Some(hmd) = hmd_ch {
        admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
        admit(
            &mut ring,
            0,
            WorldInput::Ingress(IngressEvent::TrackerRegistered {
                channel: hmd,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "hmd-ref".into(),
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
                    position: Some(Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }

    let mut imus = Vec::new();
    let hid_session = channel(2, 0);
    if !imu_bones.is_empty() {
        admit(&mut ring, 0, open(hid_session, TransportOrigin::HidV3));
    }
    for (idx, &bone) in imu_bones.iter().enumerate() {
        let ch = channel(2, idx as u16);
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [idx as u8 + 10; 8],
        };
        admit(&mut ring, 0, registered(ch, id.clone(), Some(bone)));
        admit(
            &mut ring,
            0,
            sample_rot(ch, 0, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        imus.push((bone, ch, id));
    }
    core.advance(ring.seal(ms(0)), &mut sink);

    let ov = core.project_overview();
    for (idx, (bone, _ch, id)) in imus.iter().enumerate() {
        let key = ov
            .trackers
            .iter()
            .find(|r| r.identity == TrackerIdentity::Persistent(id.clone()))
            .expect("registered imu")
            .key;
        admit(
            &mut ring,
            20,
            command(
                100 + idx as u64,
                Command::AssignTracker {
                    tracker: key,
                    epoch: ov.profile_epoch,
                    bone: Some(*bone),
                },
            ),
        );
        admit(
            &mut ring,
            20,
            command(
                150 + idx as u64,
                Command::ManualMounting {
                    tracker: key,
                    mounting: Rotation::IDENTITY,
                },
            ),
        );
    }
    admit(&mut ring, 20, command(200, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut sink);

    (core, ring, hmd_ch, imus)
}

fn sample_rot(
    ch: LiveChannel,
    at: u64,
    rot: Rotation<WorldSpace, WorldSpace>,
    accel: Option<Vector<dangofbt_domain::SensorSpace>>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel: ch,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
            position: None,
            accel_mps2: accel,
            mag_ut: None,
        },
    })
}

fn sample_hmd(
    ch: LiveChannel,
    at: u64,
    rot: Rotation<WorldSpace, WorldSpace>,
    pos: Point<WorldSpace>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel: ch,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
            position: Some(pos),
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

#[test]
fn bench_01_static_sitting_10_min_under_half_deg() {
    let bones = [Bone::Hip, Bone::LeftUpperLeg, Bone::RightUpperLeg];
    let (mut core, mut ring, hmd, imus) = setup_rig(true, true, &bones);
    let hmd = hmd.unwrap();
    let mut sink = LastPoseSink::default();

    // Warm into resting for 2 s, then inject +0.3 deg/s yaw drift for 600 s (180 deg cumulative).
    // Step at 100 ms intervals while keep-alive samples arrive so the 600 s simulation runs fast
    // and tests realistic synchronized 50 Hz cadence over long stationary sessions.
    for tick in 2..=6_000 {
        let t_ms = tick * 100;
        let t_s = (t_ms as f32) * 0.001;
        let drift_deg = if t_s > 2.0 { 0.3 * (t_s - 2.0) } else { 0.0 };
        let q_drift = yaw_rot(drift_deg.to_radians());
        admit(
            &mut ring,
            t_ms,
            sample_hmd(hmd, t_ms, Rotation::IDENTITY, Point::new(0.0, 1.25, 0.0)),
        );
        for &(_b, ch, _) in &imus {
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch, t_ms, q_drift, Some(Vector::ZERO)),
            );
        }
        // Step two 50 ms advances per 100 ms so engine's MAX_TICK_LATENESS never skips slots.
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }

    let frame = sink.last.expect("solved frame");
    for bone in bones {
        let yaw_deg = quat_to_world_yaw_rad(frame.bones[bone.index()].rotation)
            .to_degrees()
            .abs();
        assert!(
            yaw_deg <= 0.5,
            "10-min static sitting residual drift on {bone:?} was {yaw_deg:.3} deg (> 0.5 deg)"
        );
    }
}

#[test]
fn bench_02_chair_spin_90_deg_lock_lag_under_one_deg() {
    let bones = [Bone::Hip, Bone::LeftUpperLeg, Bone::RightUpperLeg];
    let (mut on_core, mut on_ring, on_hmd, on_imus) = setup_rig(true, true, &bones);
    let (mut off_core, mut off_ring, off_hmd, off_imus) = setup_rig(false, true, &bones);
    let mut on_sink = LastPoseSink::default();
    let mut off_sink = LastPoseSink::default();

    // Hold still for 2 s to lock all sensors, then rotate HMD + IMUs together at 3 deg/s for 30 s.
    for tick in 2..=1_600 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        let yaw = if t_s > 2.0 {
            (3.0 * (t_s - 2.0)).to_radians()
        } else {
            0.0
        };
        let q = yaw_rot(yaw);
        admit(
            &mut on_ring,
            t_ms,
            sample_hmd(on_hmd.unwrap(), t_ms, q, Point::new(0.0, 1.25, 0.0)),
        );
        admit(
            &mut off_ring,
            t_ms,
            sample_hmd(off_hmd.unwrap(), t_ms, q, Point::new(0.0, 1.25, 0.0)),
        );
        for &(_, ch, _) in &on_imus {
            admit(
                &mut on_ring,
                t_ms,
                sample_rot(ch, t_ms, q, Some(Vector::ZERO)),
            );
        }
        for &(_, ch, _) in &off_imus {
            admit(
                &mut off_ring,
                t_ms,
                sample_rot(ch, t_ms, q, Some(Vector::ZERO)),
            );
        }
        on_core.advance(on_ring.seal(ms(t_ms)), &mut on_sink);
        off_core.advance(off_ring.seal(ms(t_ms)), &mut off_sink);
    }

    let on_pose = on_sink.last.unwrap();
    let off_pose = off_sink.last.unwrap();
    let lag_deg = signed_angle_diff_deg(
        quat_to_world_yaw_rad(on_pose.bones[Bone::Hip.index()].rotation),
        quat_to_world_yaw_rad(off_pose.bones[Bone::Hip.index()].rotation),
    )
    .abs();
    assert!(
        lag_deg <= 1.0,
        "chair spin lag {lag_deg:.3} deg exceeded 1.0 deg"
    );
}

#[test]
fn bench_03_knee_and_elbow_2dof_drift_recovery_p95_under_three_deg() {
    let bones = [
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::LeftUpperArm,
        Bone::LeftLowerArm,
    ];
    let (mut core, mut ring, _, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();

    let mut knee_tail_errs = Vec::new();
    let mut elbow_tail_errs = Vec::new();
    let ch_for = |target: Bone| imus.iter().find(|&&(b, _, _)| b == target).unwrap().1;

    // 25 s dynamic flexion with +0.3 deg/s cumulative relative drift (7.5 deg total) on shin & forearm.
    for tick in 2..=1_250 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        let drift_rad = (0.3 * t_s).to_radians();

        let q_thigh = Rotation::from_euler_yxz(
            -0.35 * (1.3 * t_s).sin(),
            0.25 * (0.9 * t_s).sin(),
            0.10 * (0.7 * t_s).cos(),
        );
        let knee_flex = (45.0 * (1.0 - (2.4 * t_s).cos())).to_radians();
        let q_shin_true = q_thigh
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-knee_flex, 0.0, 0.0)
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.1 * knee_flex, 0.0);
        let q_shin_drifted = yaw_rot(drift_rad) * q_shin_true;

        let q_uarm = Rotation::from_euler_yxz(
            0.35 * (1.1 * t_s).sin(),
            0.25 * (0.8 * t_s).cos(),
            0.10 * (0.6 * t_s).sin(),
        );
        let elbow_flex = (45.0 * (1.0 - (2.2 * t_s).cos())).to_radians();
        let q_farm_true = q_uarm
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, elbow_flex)
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.15 * elbow_flex, 0.0);
        let q_farm_drifted = yaw_rot(drift_rad) * q_farm_true;

        admit(
            &mut ring,
            t_ms,
            sample_rot(ch_for(Bone::LeftUpperLeg), t_ms, q_thigh, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(ch_for(Bone::LeftLowerLeg), t_ms, q_shin_drifted, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(ch_for(Bone::LeftUpperArm), t_ms, q_uarm, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(ch_for(Bone::LeftLowerArm), t_ms, q_farm_drifted, None),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        if t_s >= 20.0
            && let Some(frame) = sink.last
        {
            let ov = core.project_overview();
            let yaw_of = |b: Bone| {
                ov.trackers
                    .iter()
                    .find(|t| t.assigned_bone == Some(b))
                    .and_then(|t| t.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0)
            };
            let rel_knee = yaw_of(Bone::LeftLowerLeg) - yaw_of(Bone::LeftUpperLeg);
            let rel_elbow = yaw_of(Bone::LeftLowerArm) - yaw_of(Bone::LeftUpperArm);
            knee_tail_errs.push((rel_knee + drift_rad.to_degrees()).abs());
            elbow_tail_errs.push((rel_elbow + drift_rad.to_degrees()).abs());
            let _ = frame;
        }
    }

    let knee_p95 = percentile_95(&mut knee_tail_errs);
    let elbow_p95 = percentile_95(&mut elbow_tail_errs);
    assert!(
        knee_p95 <= 3.0,
        "knee 2-DoF recovery p95 was {knee_p95:.3} deg (> 3.0 deg)"
    );
    assert!(
        elbow_p95 <= 3.0,
        "elbow 2-DoF recovery p95 was {elbow_p95:.3} deg (> 3.0 deg)"
    );
}

#[test]
fn bench_04_clean_screw_home_self_induced_error_p95_under_1_5_deg() {
    let bones = [Bone::LeftUpperLeg, Bone::LeftLowerLeg];
    let (mut on_core, mut on_ring, _, on_imus) = setup_rig(true, false, &bones);
    let (mut off_core, mut off_ring, _, off_imus) = setup_rig(false, false, &bones);
    let mut on_sink = LastPoseSink::default();
    let mut off_sink = LastPoseSink::default();
    let mut induced: Vec<f32> = Vec::new();

    for tick in 2..=800 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        let q_thigh = Rotation::from_euler_yxz(
            -0.30 * (1.2 * t_s).sin(),
            0.22 * (0.9 * t_s).sin(),
            0.08 * (0.7 * t_s).cos(),
        );
        let flex_deg = 45.0 * (1.0 - (2.4 * t_s).cos());
        let ie_deg = 0.3695 * flex_deg - 2.958e-3 * flex_deg * flex_deg
            + 7.666e-6 * flex_deg * flex_deg * flex_deg;
        let q_shin = q_thigh
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                (-flex_deg).to_radians(),
                0.0,
                0.0,
            )
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, ie_deg.to_radians(), 0.0);

        for (core, ring, imus, sink) in [
            (&mut on_core, &mut on_ring, &on_imus, &mut on_sink),
            (&mut off_core, &mut off_ring, &off_imus, &mut off_sink),
        ] {
            let thigh_ch = imus
                .iter()
                .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
                .unwrap()
                .1;
            let shin_ch = imus
                .iter()
                .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
                .unwrap()
                .1;
            admit(ring, t_ms, sample_rot(thigh_ch, t_ms, q_thigh, None));
            admit(ring, t_ms, sample_rot(shin_ch, t_ms, q_shin, None));
            core.advance(ring.seal(ms(t_ms)), sink);
        }
        if t_s >= 4.0 {
            let on_ov = on_core.project_overview();
            let off_ov = off_core.project_overview();
            for b in bones {
                let ya = on_ov
                    .trackers
                    .iter()
                    .find(|t| t.assigned_bone == Some(b))
                    .and_then(|t| t.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0);
                let yb = off_ov
                    .trackers
                    .iter()
                    .find(|t| t.assigned_bone == Some(b))
                    .and_then(|t| t.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0);
                induced.push((ya - yb).abs());
            }
        }
    }

    let p95 = percentile_95(&mut induced);
    assert!(
        p95 <= 1.5,
        "clean screw-home self-induced yaw error p95 was {p95:.3} deg (> 1.5 deg)"
    );
}

#[test]
fn smoothed_yaw_is_not_a_leg_pivot_or_a_rest_observation() {
    let bones = [Bone::LeftUpperLeg, Bone::RightUpperLeg];
    let (mut core, mut ring, head, imus) = setup_rig(true, true, &bones);
    let mut sink = LastPoseSink::default();
    let mut settings =
        SettingsProfile::from_json(r#"{"resetsConfig":{"yawResetSmoothTime":0.4}}"#).unwrap();
    settings.set_continuous_calibration_enabled(true);
    core.register_settings_profile("smooth".into(), settings);
    admit(
        &mut ring,
        40,
        command(201, Command::SwitchSettingsProfile("smooth".into())),
    );
    for tick in 2..=180 {
        let at = tick * 20;
        admit(
            &mut ring,
            at,
            sample_hmd(
                head.unwrap(),
                at,
                Rotation::IDENTITY,
                Point::new(0.0, 1.65, 0.0),
            ),
        );
        // Let the real turn settle before resetting the now motionless leg.
        let yaw = if tick < 20 { 40.0 } else { 130.0 };
        admit(
            &mut ring,
            at,
            sample_rot(imus[0].1, at, pose_deg(0.0, yaw, 0.0), Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            at,
            sample_rot(imus[1].1, at, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        if matches!(tick, 10 | 100) {
            admit(
                &mut ring,
                at,
                command(300 + tick, Command::Reset(ResetKind::Yaw)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        if matches!(tick, 110 | 155 | 180) {
            let overview = core.project_overview();
            let [left, right] = bones.map(|bone| {
                overview
                    .trackers
                    .iter()
                    .find(|r| r.assigned_bone == Some(bone))
                    .unwrap()
            });
            if tick == 110 {
                assert!((left.rotation_deg.unwrap()[1] - 67.5).abs() < 1.0);
                assert_eq!(left.continuous_calibration_sigma_deg, None);
                assert!(right.continuous_calibration_sigma_deg.is_some());
            } else {
                assert!(right.continuous_calibration_locked);
                assert_eq!(left.continuous_calibration_locked, tick == 180);
            }
        }
    }
}

#[test]
fn one_impact_is_not_replayed_by_rotation_only_reports() {
    let (mut core, mut ring, _, imus) =
        setup_rig(true, false, &[Bone::LeftFoot, Bone::RightUpperLeg]);
    let mut sink = LastPoseSink::default();
    for tick in 2..=210 {
        let at = tick * 20;
        for (bone, ch, _) in &imus {
            let accel =
                (tick == 90 && *bone == Bone::LeftFoot).then_some(Vector::new(4.0, 0.0, 0.0));
            admit(
                &mut ring,
                at,
                sample_rot(*ch, at, Rotation::IDENTITY, accel),
            );
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        if matches!(tick, 80 | 100 | 155 | 205) {
            let overview = core.project_overview();
            let leg = overview
                .trackers
                .iter()
                .find(|r| r.assigned_bone == Some(Bone::RightUpperLeg))
                .unwrap();
            assert_eq!(
                leg.continuous_calibration_locked,
                tick == 80 || tick == 205,
                "tick {tick}"
            );
        }
    }
}

#[test]
fn bench_05_displaced_support_does_not_steer_the_thigh() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::LeftFoot,
    ];
    let (mut core, mut ring, hmd, imus) = setup_rig(true, true, &bones);
    let hmd = hmd.unwrap();
    let mut sink = LastPoseSink::default();
    let props = SkeletonProportions::DEFAULT;
    let slide = yaw_rot(10.0_f32.to_radians());
    let ch_for = |target: Bone| imus.iter().find(|&&(b, _, _)| b == target).unwrap().1;

    let p_head_0: Point<WorldSpace> = Point::new(0.0, 1.55, 0.0);
    let leg_0 = props.tail_offset(Bone::LeftUpperLeg);
    let mut tail_errs = Vec::new();

    for tick in 2..=1_400 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        let pitch = if t_s > 1.5 {
            0.55 * (1.0 - (1.8 * (t_s - 1.5)).cos()) * 0.5
        } else {
            0.0
        };
        let q_thigh_true: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(pitch, 0.0, 0.0);
        let leg_v = (slide * q_thigh_true)
            .into_space::<dangofbt_domain::BoneSpace, WorldSpace>()
            .rotate_vector(leg_0);
        let hmd_pos = Point::new(
            p_head_0.0[0] - (leg_v.0[0] - leg_0.0[0]),
            p_head_0.0[1] - (leg_v.0[1] - leg_0.0[1]),
            p_head_0.0[2] - (leg_v.0[2] - leg_0.0[2]),
        );

        admit(
            &mut ring,
            t_ms,
            sample_hmd(hmd, t_ms, Rotation::IDENTITY, hmd_pos),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(
                ch_for(Bone::Hip),
                t_ms,
                Rotation::IDENTITY,
                Some(Vector::ZERO),
            ),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(ch_for(Bone::LeftUpperLeg), t_ms, q_thigh_true, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(
                ch_for(Bone::LeftLowerLeg),
                t_ms,
                Rotation::IDENTITY,
                Some(Vector::ZERO),
            ),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(
                ch_for(Bone::LeftFoot),
                t_ms,
                Rotation::IDENTITY,
                Some(Vector::ZERO),
            ),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        if t_s >= 22.0 {
            let yaw = core
                .project_overview()
                .trackers
                .iter()
                .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
                .and_then(|t| t.continuous_calibration_yaw_deg)
                .expect("active thigh");
            tail_errs.push(yaw.abs());
        }
    }

    let p95 = percentile_95(&mut tail_errs);
    assert!(p95 < 0.1, "support mismatch induced {p95:.3} deg of yaw");
}

#[test]
fn bench_06_unobservable_seated_leg_swing_does_not_degrade() {
    let bones = [Bone::Hip, Bone::LeftLowerLeg, Bone::LeftFoot];
    let (mut on_core, mut on_ring, _, on_imus) = setup_rig(true, false, &bones);
    let (mut off_core, mut off_ring, _, off_imus) = setup_rig(false, false, &bones);
    let mut on_sink = LastPoseSink::default();
    let mut off_sink = LastPoseSink::default();

    let mut on_errs = Vec::new();
    let mut off_errs = Vec::new();
    let err_rad = 6.0_f32.to_radians();

    for tick in 2..=300 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        // Planar seated knee swing around world X with floating foot (zero ground lock).
        let q_swing = Rotation::from_euler_yxz(0.5 * (2.0 * t_s).sin(), 0.0, 0.0);
        let q_drifted = yaw_rot(err_rad) * q_swing;

        for (core, ring, imus, sink) in [
            (&mut on_core, &mut on_ring, &on_imus, &mut on_sink),
            (&mut off_core, &mut off_ring, &off_imus, &mut off_sink),
        ] {
            let hip = imus.iter().find(|&&(b, _, _)| b == Bone::Hip).unwrap().1;
            let shin = imus
                .iter()
                .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
                .unwrap()
                .1;
            let foot = imus
                .iter()
                .find(|&&(b, _, _)| b == Bone::LeftFoot)
                .unwrap()
                .1;
            admit(
                ring,
                t_ms,
                sample_rot(hip, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
            );
            admit(ring, t_ms, sample_rot(shin, t_ms, q_drifted, None));
            admit(ring, t_ms, sample_rot(foot, t_ms, q_drifted, None));
            core.advance(ring.seal(ms(t_ms)), sink);
        }
        if t_s >= 2.0 {
            let err_of = |frame: Option<PoseFrame>| {
                frame
                    .map(|f| {
                        signed_angle_diff_deg(
                            quat_to_world_yaw_rad(f.bones[Bone::LeftLowerLeg.index()].rotation),
                            0.0,
                        )
                        .abs()
                    })
                    .unwrap_or(0.0)
            };
            on_errs.push(err_of(on_sink.last));
            off_errs.push(err_of(off_sink.last));
        }
    }

    let on_mean: f32 = on_errs.iter().sum::<f32>() / on_errs.len() as f32;
    let off_mean: f32 = off_errs.iter().sum::<f32>() / off_errs.len() as f32;
    assert!(
        on_mean <= off_mean + 0.5,
        "unobservable leg swing degraded: ON={on_mean:.3} deg vs OFF={off_mean:.3} deg"
    );
}

#[test]
fn bench_07_replay_runner_bit_exact_determinism() {
    let mut journal = ReplayJournal::default();
    let mut ring = AdmissionRing::new(64, 4);
    let hmd = channel(1, 0);
    let hip = channel(2, 0);
    let thigh = channel(2, 1);

    let init_solver = || {
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        solver.options.smoothing_strength = 0.0;
        solver.options.prediction_strength = 0.0;
        let mut settings = SettingsProfile::default();
        settings.set_continuous_calibration_enabled(true);
        let mut core = TrackingCore::new(solver);
        core.register_settings_profile("sa".into(), settings);
        core
    };

    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );
    admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd,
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
    admit(
        &mut ring,
        0,
        sample_hmd(hmd, 0, Rotation::IDENTITY, Point::new(0.0, 1.6, 0.0)),
    );
    admit(&mut ring, 0, open(hip, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            hip,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            },
            Some(Bone::Hip),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            thigh,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [2; 8],
            },
            Some(Bone::LeftUpperLeg),
        ),
    );
    admit(
        &mut ring,
        0,
        sample_rot(hip, 0, Rotation::IDENTITY, Some(Vector::ZERO)),
    );
    admit(
        &mut ring,
        0,
        sample_rot(thigh, 0, Rotation::IDENTITY, Some(Vector::ZERO)),
    );
    journal.record(&ring.seal(ms(0)));

    for tick in 1..=150 {
        let t_ms = tick * 20;
        let t_s = (t_ms as f32) * 0.001;
        let hip_q = yaw_rot((0.25 * t_s).to_radians());
        let thigh_q = Rotation::from_euler_yxz(-0.2 * (2.0 * t_s).sin(), 0.05, 0.0);
        admit(
            &mut ring,
            t_ms,
            sample_hmd(hmd, t_ms, Rotation::IDENTITY, Point::new(0.0, 1.6, 0.0)),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip, t_ms, hip_q, Some(Vector::ZERO)),
        );
        admit(&mut ring, t_ms, sample_rot(thigh, t_ms, thigh_q, None));
        journal.record(&ring.seal(ms(t_ms)));
    }

    let mut run_a = Collect::default();
    let mut run_b = Collect::default();
    ReplayRunner::new(init_solver()).run(&journal, &mut run_a);
    ReplayRunner::new(init_solver()).run(&journal, &mut run_b);

    assert_eq!(run_a.poses.len(), run_b.poses.len());
    assert!(!run_a.poses.is_empty());
    for (a, b) in run_a.poses.iter().zip(run_b.poses.iter()) {
        assert_frame_bits(a, b);
    }
}

#[test]
fn bench_08_factor_d_room_walk_recovers_torso_drift_and_rejects_head_whip() {
    let bones = [Bone::UpperChest, Bone::Hip];
    let (mut on_core, mut on_ring, on_hmd, on_imus) = setup_rig(true, true, &bones);
    let (mut off_core, mut off_ring, off_hmd, off_imus) = setup_rig(false, true, &bones);
    let mut on_sink = LastPoseSink::default();
    let mut off_sink = LastPoseSink::default();

    let drift_rad = 18.0_f32.to_radians();
    let q_drifted = yaw_rot(drift_rad);
    let omega = std::f32::consts::TAU * 0.75;
    let mut on_errs = Vec::new();
    let mut off_errs = Vec::new();

    for tick in 2..=700 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let px = 0.40 * (omega * t).sin();
        let pz = 0.30 * (omega * t).cos();
        let ax = -0.40 * omega * omega * (omega * t).sin();
        let az = -0.30 * omega * omega * (omega * t).cos();
        let head_pos = Point::new(px, 1.60, pz);
        let accel_sensor = Vector::new(ax, 0.0, az);

        for (core, ring, hmd, imus, sink) in [
            (
                &mut on_core,
                &mut on_ring,
                on_hmd.unwrap(),
                &on_imus,
                &mut on_sink,
            ),
            (
                &mut off_core,
                &mut off_ring,
                off_hmd.unwrap(),
                &off_imus,
                &mut off_sink,
            ),
        ] {
            admit(
                ring,
                t_ms,
                sample_hmd(hmd, t_ms, Rotation::IDENTITY, head_pos),
            );
            for &(_, ch, _) in imus {
                admit(
                    ring,
                    t_ms,
                    sample_rot(ch, t_ms, q_drifted, Some(accel_sensor)),
                );
            }
            core.advance(ring.seal(ms(t_ms)), sink);
        }

        if tick >= 520 {
            for b in bones {
                let on_yaw = quat_to_world_yaw_rad(on_sink.last.unwrap().bones[b.index()].rotation);
                let off_yaw =
                    quat_to_world_yaw_rad(off_sink.last.unwrap().bones[b.index()].rotation);
                on_errs.push(signed_angle_diff_deg(on_yaw, 0.0).abs());
                off_errs.push(signed_angle_diff_deg(off_yaw, 0.0).abs());
            }
        }
    }

    let on_p95 = percentile_95(&mut on_errs);
    let off_p95 = percentile_95(&mut off_errs);
    assert!(
        on_p95 <= 4.0,
        "Factor D room-walk torso p95 should be <= 4.0 deg, got on={on_p95:.2} deg (off={off_p95:.2} deg)"
    );
    assert!(
        off_p95 >= 15.0,
        "OFF baseline should retain injected 18 deg torso drift, got {off_p95:.2} deg"
    );

    // Negative control: stationary torso with rapid HMD head-whip & nod around neck base.
    let (mut whip_core, mut whip_ring, whip_hmd, whip_imus) = setup_rig(true, true, &bones);
    let mut whip_sink = LastPoseSink::default();
    let props = SkeletonProportions::DEFAULT;
    let neck_base = Point::<WorldSpace>::new(0.0, 1.48, 0.0);
    let mut max_err_deg = 0.0_f32;

    for tick in 2..=220 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let pitch = 0.60 * (std::f32::consts::TAU * 0.85 * t).sin();
        let yaw = 0.78 * (std::f32::consts::TAU * 0.65 * t).cos();
        let head_rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(pitch, yaw, 0.0);
        let neck_vec = head_rot.rotate_vector(Vector::new(0.0, -props.neck, 0.0));
        let head_pos = Point::new(
            neck_base.0[0] - neck_vec.0[0],
            neck_base.0[1] - neck_vec.0[1],
            neck_base.0[2] - neck_vec.0[2],
        );
        admit(
            &mut whip_ring,
            t_ms,
            sample_hmd(whip_hmd.unwrap(), t_ms, head_rot, head_pos),
        );
        for &(_, ch, _) in &whip_imus {
            admit(
                &mut whip_ring,
                t_ms,
                sample_rot(ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
            );
        }
        whip_core.advance(whip_ring.seal(ms(t_ms)), &mut whip_sink);
        for b in bones {
            let y = quat_to_world_yaw_rad(whip_sink.last.unwrap().bones[b.index()].rotation);
            max_err_deg = max_err_deg.max(signed_angle_diff_deg(y, 0.0).abs());
        }
    }
    assert!(
        max_err_deg <= 1.0,
        "stationary head whip should not induce torso yaw error, got {max_err_deg:.2} deg"
    );
}

#[test]
fn bench_09_factor_b_ankle_2dof_recovers_foot_drift_without_inversion_bias() {
    let bones = [Bone::LeftLowerLeg, Bone::LeftFoot];
    let (mut on_core, mut on_ring, _, on_imus) = setup_rig(true, false, &bones);
    let mut on_sink = LastPoseSink::default();

    let drift_rate = 0.3_f32.to_radians();
    let mut on_errs = Vec::new();
    let mut off_errs = Vec::new();

    for tick in 2..=1_250 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let q_shin = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            0.40 * (std::f32::consts::TAU * 0.45 * t).sin(),
            0.0,
            0.0,
        );
        let plantar = 0.50 * (std::f32::consts::TAU * 0.65 * t).sin();
        let invert = 0.25 * (std::f32::consts::TAU * 0.40 * t + 0.5).sin();
        let q_foot_true = q_shin
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(plantar, 0.0, 0.0)
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, invert);
        let drift_rad = drift_rate * t;
        let q_foot_drifted = yaw_rot(drift_rad) * q_foot_true;

        let shin_ch = on_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
            .unwrap()
            .1;
        let foot_ch = on_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftFoot)
            .unwrap()
            .1;
        admit(&mut on_ring, t_ms, sample_rot(shin_ch, t_ms, q_shin, None));
        admit(
            &mut on_ring,
            t_ms,
            sample_rot(foot_ch, t_ms, q_foot_drifted, None),
        );
        on_core.advance(on_ring.seal(ms(t_ms)), &mut on_sink);

        if t >= 20.0 {
            let ov = on_core.project_overview();
            let yaw_of = |b: Bone| {
                ov.trackers
                    .iter()
                    .find(|tr| tr.assigned_bone == Some(b))
                    .and_then(|tr| tr.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0)
            };
            let rel_ankle = yaw_of(Bone::LeftFoot) - yaw_of(Bone::LeftLowerLeg);
            on_errs.push((rel_ankle + drift_rad.to_degrees()).abs());
            off_errs.push(drift_rad.to_degrees().abs());
        }
    }

    let on_p95 = percentile_95(&mut on_errs);
    let off_p95 = percentile_95(&mut off_errs);
    assert!(
        on_p95 <= 3.0,
        "ankle 2-DoF drifted p95 should be <= 3.0 deg, got on={on_p95:.2} deg (off={off_p95:.2} deg)"
    );
    assert!(
        on_p95 < off_p95 * 0.6,
        "ankle 2-DoF should outperform OFF baseline (on={on_p95:.2}, off={off_p95:.2})"
    );

    // Clean inversion/eversion + plantarflexion with 0 drift must stay <= 1.5 deg p95.
    let (mut clean_core, mut clean_ring, _, clean_imus) = setup_rig(true, false, &bones);
    let mut clean_sink = LastPoseSink::default();
    let mut clean_errs = Vec::new();
    for tick in 2..=400 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let q_shin = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            0.35 * (std::f32::consts::TAU * 0.40 * t).sin(),
            0.0,
            0.0,
        );
        let plantar = 0.50 * (std::f32::consts::TAU * 0.60 * t).sin();
        let invert = 0.43 * (std::f32::consts::TAU * 0.50 * t + 0.5).sin();
        let q_foot = q_shin
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(plantar, 0.0, 0.0)
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, invert);
        let shin_ch = clean_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
            .unwrap()
            .1;
        let foot_ch = clean_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftFoot)
            .unwrap()
            .1;
        admit(
            &mut clean_ring,
            t_ms,
            sample_rot(shin_ch, t_ms, q_shin, None),
        );
        admit(
            &mut clean_ring,
            t_ms,
            sample_rot(foot_ch, t_ms, q_foot, None),
        );
        clean_core.advance(clean_ring.seal(ms(t_ms)), &mut clean_sink);
        if tick >= 50 {
            let ov = clean_core.project_overview();
            let yaw_of = |b: Bone| {
                ov.trackers
                    .iter()
                    .find(|tr| tr.assigned_bone == Some(b))
                    .and_then(|tr| tr.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0)
            };
            clean_errs.push((yaw_of(Bone::LeftFoot) - yaw_of(Bone::LeftLowerLeg)).abs());
        }
    }
    let clean_p95 = percentile_95(&mut clean_errs);
    assert!(
        clean_p95 <= 1.5,
        "clean ankle inversion/plantarflexion self-induced p95 should be <= 1.5 deg, got {clean_p95:.2} deg"
    );
}

#[test]
fn bench_10_laidig_5d_axis_mounting_mismatch_diagnostic() {
    let bones = [Bone::LeftUpperLeg, Bone::LeftLowerLeg];
    let (mut bad_core, mut bad_ring, _, bad_imus) = setup_rig(true, false, &bones);
    let (mut clean_core, mut clean_ring, _, clean_imus) = setup_rig(true, false, &bones);
    let mut bad_sink = LastPoseSink::default();
    let mut clean_sink = LastPoseSink::default();

    let mount_offset = 18.0_f32.to_radians();

    for tick in 2..=400 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let hip_pitch = 0.55 * (std::f32::consts::TAU * 0.35 * t).sin();
        let hip_yaw = 0.40 * (std::f32::consts::TAU * 0.22 * t).cos();
        let q_thigh_true = yaw_rot(hip_yaw) * Rotation::from_euler_yxz(hip_pitch, 0.0, 0.0);
        let flex = -0.90 * (0.5 - 0.5 * (std::f32::consts::TAU * 0.55 * t).cos());
        let ie = 0.22 * (std::f32::consts::TAU * 0.80 * t).sin();
        let q_shin_true = q_thigh_true * Rotation::from_euler_yxz(flex, 0.0, 0.0) * yaw_rot(ie);
        let q_thigh_bad = q_thigh_true * yaw_rot(mount_offset);

        let bad_thigh = bad_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
            .unwrap()
            .1;
        let bad_shin = bad_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
            .unwrap()
            .1;
        admit(
            &mut bad_ring,
            t_ms,
            sample_rot(bad_thigh, t_ms, q_thigh_bad, None),
        );
        admit(
            &mut bad_ring,
            t_ms,
            sample_rot(bad_shin, t_ms, q_shin_true, None),
        );
        bad_core.advance(bad_ring.seal(ms(t_ms)), &mut bad_sink);

        let clean_thigh = clean_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
            .unwrap()
            .1;
        let clean_shin = clean_imus
            .iter()
            .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
            .unwrap()
            .1;
        admit(
            &mut clean_ring,
            t_ms,
            sample_rot(clean_thigh, t_ms, q_thigh_true, None),
        );
        admit(
            &mut clean_ring,
            t_ms,
            sample_rot(clean_shin, t_ms, q_shin_true, None),
        );
        clean_core.advance(clean_ring.seal(ms(t_ms)), &mut clean_sink);
    }

    let bad_row = bad_core
        .project_overview_and_checklist()
        .0
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .cloned()
        .expect("thigh row");
    let bad_deg = bad_row
        .mounting_mismatch_deg
        .expect("misaligned thigh should expose mounting_mismatch_deg");
    assert!(
        bad_deg >= 12.0,
        "expected >= 12 deg mounting mismatch on 18 deg misaligned thigh, got {bad_deg:.2} deg"
    );

    let clean_row = clean_core
        .project_overview_and_checklist()
        .0
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .cloned()
        .expect("clean thigh row");
    if let Some(clean_deg) = clean_row.mounting_mismatch_deg {
        assert!(
            clean_deg < 4.0,
            "clean mount should stay < 4 deg, got {clean_deg:.2} deg"
        );
    }

    // Full reset preserves calibrated sensor-frame joint axes and mounting_mismatch_deg,
    // while ClearMounting clears them.
    admit(
        &mut bad_ring,
        8100,
        command(999, Command::Reset(ResetKind::Full)),
    );
    bad_core.advance(bad_ring.seal(ms(8100)), &mut bad_sink);
    let after_full = bad_core
        .project_overview_and_checklist()
        .0
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .cloned()
        .expect("thigh row after full reset");
    assert!(
        after_full.mounting_mismatch_deg.is_some(),
        "Full reset must preserve calibrated mounting_mismatch_deg"
    );

    admit(
        &mut bad_ring,
        8120,
        command(1000, Command::Reset(ResetKind::ClearMounting)),
    );
    bad_core.advance(bad_ring.seal(ms(8120)), &mut bad_sink);
    let after_clear = bad_core
        .project_overview_and_checklist()
        .0
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .cloned()
        .expect("thigh row after clear mounting");
    assert_eq!(after_clear.mounting_mismatch_deg, None);
}

#[test]
fn bench_11_misaligned_thigh_strap_zero_false_pull_and_recovers_drift() {
    let bones = [Bone::LeftUpperLeg, Bone::LeftLowerLeg];
    let (mut core, mut ring, _, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();

    let thigh_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
        .unwrap()
        .1;
    let shin_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
        .unwrap()
        .1;
    let mount_offset = 18.0_f32.to_radians();

    // Phase A (0..12 s): 18 deg static thigh strap offset with 0 deg gyro drift.
    // Must learn the 18 deg axis, report mounting_mismatch_deg, and NEVER falsely pull yaw.
    let mut max_false_pull_deg = 0.0_f32;
    for tick in 2..=600 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let hip_pitch = 0.45 * (std::f32::consts::TAU * 0.35 * t).sin();
        let hip_yaw = 0.30 * (std::f32::consts::TAU * 0.22 * t).cos();
        let q_thigh_true = yaw_rot(hip_yaw) * Rotation::from_euler_yxz(hip_pitch, 0.0, 0.0);
        let flex = -0.90 * (0.5 - 0.5 * (std::f32::consts::TAU * 0.55 * t).cos());
        let ie = 0.18 * (std::f32::consts::TAU * 0.75 * t).sin();
        let q_shin_true = q_thigh_true * Rotation::from_euler_yxz(flex, 0.0, 0.0) * yaw_rot(ie);
        let q_thigh_misaligned = q_thigh_true * yaw_rot(mount_offset);

        admit(
            &mut ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, q_thigh_misaligned, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(shin_ch, t_ms, q_shin_true, None),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        let ov = core.project_overview();
        for b in bones {
            let yaw = ov
                .trackers
                .iter()
                .find(|tr| tr.assigned_bone == Some(b))
                .and_then(|tr| tr.continuous_calibration_yaw_deg)
                .unwrap_or(0.0);
            max_false_pull_deg = max_false_pull_deg.max(yaw.abs());
        }
    }

    let ov_a = core.project_overview();
    let mount_deg = ov_a
        .trackers
        .iter()
        .find(|tr| tr.assigned_bone == Some(Bone::LeftUpperLeg))
        .and_then(|tr| tr.mounting_mismatch_deg)
        .expect("misaligned thigh should report mounting_mismatch_deg");
    assert!(
        (14.0..=22.0).contains(&mount_deg),
        "expected ~18 deg diagnosed mounting offset, got {mount_deg:.2} deg"
    );
    assert!(
        max_false_pull_deg <= 1.5,
        "18 deg misaligned strap with 0 drift must not falsely pull yaw, got {max_false_pull_deg:.2} deg"
    );

    // Phase B (12..37 s): inject +0.3 deg/s ramp drift (7.5 deg total) on LeftLowerLeg on top of
    // the 18 deg misaligned thigh strap; Factor B must track and cancel the drift cleanly.
    let mut drift_errs = Vec::new();
    for tick in 601..=1_850 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let drift_s = (t - 12.0).max(0.0);
        let drift_rad = (0.3 * drift_s).to_radians();

        let hip_pitch = 0.45 * (std::f32::consts::TAU * 0.35 * t).sin();
        let hip_yaw = 0.30 * (std::f32::consts::TAU * 0.22 * t).cos();
        let q_thigh_true = yaw_rot(hip_yaw) * Rotation::from_euler_yxz(hip_pitch, 0.0, 0.0);
        let flex = -0.90 * (0.5 - 0.5 * (std::f32::consts::TAU * 0.55 * t).cos());
        let ie = 0.18 * (std::f32::consts::TAU * 0.75 * t).sin();
        let q_shin_true = q_thigh_true * Rotation::from_euler_yxz(flex, 0.0, 0.0) * yaw_rot(ie);
        let q_thigh_misaligned = q_thigh_true * yaw_rot(mount_offset);
        let q_shin_drifted = yaw_rot(drift_rad) * q_shin_true;

        admit(
            &mut ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, q_thigh_misaligned, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(shin_ch, t_ms, q_shin_drifted, None),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        if drift_s >= 18.0 {
            let ov = core.project_overview();
            let yaw_of = |b: Bone| {
                ov.trackers
                    .iter()
                    .find(|tr| tr.assigned_bone == Some(b))
                    .and_then(|tr| tr.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0)
            };
            let rel = yaw_of(Bone::LeftLowerLeg) - yaw_of(Bone::LeftUpperLeg);
            drift_errs.push((rel + drift_rad.to_degrees()).abs());
        }
    }
    let p95 = percentile_95(&mut drift_errs);
    assert!(
        p95 <= 3.0,
        "drift recovery on 18 deg misaligned thigh strap p95 should be <= 3.0 deg, got {p95:.2} deg"
    );
}

#[derive(Default)]
struct CaptureSaveSink {
    latest_save: Option<PersistentSnapshot>,
}

impl EngineSink for CaptureSaveSink {
    fn on_pose_solved(&mut self, _frame: &PoseFrame) {}

    fn on_effect(&mut self, effect: EngineEffect) {
        if let EngineEffect::ScheduleSave { snapshot, .. } = effect {
            self.latest_save = Some(snapshot);
        }
    }
}

#[test]
fn bench_12_mounting_calibration_persists_joint_axes_across_toggles_resets_and_restart() {
    let bones = [Bone::LeftUpperLeg, Bone::LeftLowerLeg];
    // Start with Continuous Calibration OFF, HMD reference present, and saveMountingReset enabled.
    let (mut core, mut ring, hmd_ch, imus) = setup_rig(false, true, &bones);
    let hmd_ch = hmd_ch.expect("hmd channel");
    let mut settings_on = SettingsProfile::default();
    settings_on
        .set_ui_value_json("saveMountingReset", "true")
        .unwrap();
    settings_on.set_continuous_calibration_enabled(true);
    core.register_settings_profile("sa-on".into(), settings_on);
    let mut settings_off = SettingsProfile::default();
    settings_off
        .set_ui_value_json("saveMountingReset", "true")
        .unwrap();
    settings_off.set_continuous_calibration_enabled(false);
    core.register_settings_profile("sa-off".into(), settings_off);

    let mut sink = CaptureSaveSink::default();
    admit(
        &mut ring,
        30,
        command(201, Command::SwitchSettingsProfile("sa-off".into())),
    );
    core.advance(ring.seal(ms(30)), &mut sink);
    sink.latest_save = None;

    let (thigh_ch, thigh_hw) = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
        .map(|(_, ch, hw)| (*ch, hw.clone()))
        .unwrap();
    let (shin_ch, shin_hw) = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
        .map(|(_, ch, hw)| (*ch, hw.clone()))
        .unwrap();
    let mount_offset = 18.0_f32.to_radians();

    // 1. Flex knees for 5 s while Continuous Calibration is OFF, then run MountingPose so raw_ring replays
    //    and persists calibrated sensor-frame joint_axes immediately.
    for tick in 2..=250 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let q_thigh_true = yaw_rot(0.30 * (std::f32::consts::TAU * 0.22 * t).cos())
            * Rotation::from_euler_yxz(0.45 * (std::f32::consts::TAU * 0.35 * t).sin(), 0.0, 0.0);
        let flex = -0.90 * (0.5 - 0.5 * (std::f32::consts::TAU * 0.55 * t).cos());
        let ie = 0.18 * (std::f32::consts::TAU * 0.75 * t).sin();
        let q_shin_true = q_thigh_true * Rotation::from_euler_yxz(flex, 0.0, 0.0) * yaw_rot(ie);
        let q_thigh_mis = q_thigh_true * yaw_rot(mount_offset);
        admit(
            &mut ring,
            t_ms,
            sample_hmd(hmd_ch, t_ms, Rotation::IDENTITY, Point::new(0.0, 1.65, 0.0)),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, q_thigh_mis, None),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(shin_ch, t_ms, q_shin_true, None),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    // End in ski pose (thigh pitched +X so +Y tilts +Z; shin pitched -X so +Y tilts -Z)
    // when MountingPose fires, matching real Pose Mounting.
    let ski_thigh = Rotation::from_euler_yxz(0.55, 0.0, 0.0) * yaw_rot(mount_offset);
    let ski_shin = Rotation::from_euler_yxz(-0.35, 0.0, 0.0);
    admit(
        &mut ring,
        5_020,
        sample_hmd(
            hmd_ch,
            5_020,
            Rotation::IDENTITY,
            Point::new(0.0, 1.65, 0.0),
        ),
    );
    admit(
        &mut ring,
        5_020,
        sample_rot(thigh_ch, 5_020, ski_thigh, None),
    );
    admit(&mut ring, 5_020, sample_rot(shin_ch, 5_020, ski_shin, None));
    admit(
        &mut ring,
        5_020,
        command(202, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    core.advance(ring.seal(ms(5_020)), &mut sink);

    let saved_after_mount = sink
        .latest_save
        .clone()
        .expect("MountingPose should persist devices.json with joint_axes");
    let thigh_cfg = saved_after_mount
        .devices()
        .tracker(&thigh_hw)
        .expect("thigh persisted config");
    let shin_cfg = saved_after_mount
        .devices()
        .tracker(&shin_hw)
        .expect("shin persisted config");
    assert!(
        thigh_cfg.joint_axes.distal.is_some(),
        "LeftUpperLeg distal joint axis should be saved during MountingPose even with Continuous Calibration OFF"
    );
    assert!(
        shin_cfg.joint_axes.proximal.is_some(),
        "LeftLowerLeg proximal joint axis should be saved during MountingPose even with Continuous Calibration OFF"
    );

    // 2. Toggle Continuous Calibration ON -> OFF -> ON, plus Yaw Reset and Full Reset:
    //    joint_axes must remain intact in persisted config.
    for (seq, (t_ms, cmd)) in [
        (5_040, Command::SwitchSettingsProfile("sa-on".into())),
        (5_060, Command::SwitchSettingsProfile("sa-off".into())),
        (5_080, Command::SwitchSettingsProfile("sa-on".into())),
        (5_100, Command::Reset(ResetKind::Yaw)),
        (5_120, Command::Reset(ResetKind::Full)),
    ]
    .into_iter()
    .enumerate()
    {
        admit(&mut ring, t_ms, command(300 + seq as u64, cmd));
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let after_toggles = sink.latest_save.as_ref().unwrap();
    assert_eq!(
        after_toggles
            .devices()
            .tracker(&thigh_hw)
            .unwrap()
            .joint_axes
            .distal,
        thigh_cfg.joint_axes.distal
    );
    assert_eq!(
        after_toggles
            .devices()
            .tracker(&shin_hw)
            .unwrap()
            .joint_axes
            .proximal,
        shin_cfg.joint_axes.proximal
    );

    // 3. Simulate app restart from saved snapshot (with Continuous Calibration ON), perform Full Reset,
    //    and verify persisted joint_axes pass verification and recover 0.3 deg/s drift.
    let mut restart_settings = saved_after_mount.settings().clone();
    restart_settings.set_continuous_calibration_enabled(true);
    let restart_snap = PersistentSnapshot::from_profiles(
        Revision(10),
        saved_after_mount.global().clone(),
        restart_settings,
        saved_after_mount.user().clone(),
        saved_after_mount.devices().clone(),
    );
    let mut r_solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    r_solver.options.smoothing_strength = 0.0;
    r_solver.options.prediction_strength = 0.0;
    let mut r_core = TrackingCore::with_snapshot(r_solver, &restart_snap);
    let mut r_ring = AdmissionRing::new(128, 8);
    let mut r_sink = CaptureSaveSink::default();

    admit(&mut r_ring, 0, open(hmd_ch, TransportOrigin::Driver));
    admit(
        &mut r_ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-ref".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(
        &mut r_ring,
        0,
        sample_hmd(hmd_ch, 0, Rotation::IDENTITY, Point::new(0.0, 1.65, 0.0)),
    );
    admit(&mut r_ring, 0, open(thigh_ch, TransportOrigin::HidV3));
    admit(
        &mut r_ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: thigh_ch,
            identity: TrackerIdentity::Persistent(thigh_hw.clone()),
            meta: TrackerHardwareMeta::default(),
        }),
    );
    admit(
        &mut r_ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: shin_ch,
            identity: TrackerIdentity::Persistent(shin_hw.clone()),
            meta: TrackerHardwareMeta::default(),
        }),
    );
    admit(
        &mut r_ring,
        0,
        sample_rot(thigh_ch, 0, Rotation::IDENTITY, None),
    );
    admit(
        &mut r_ring,
        0,
        sample_rot(shin_ch, 0, Rotation::IDENTITY, None),
    );
    admit(&mut r_ring, 0, command(1, Command::Reset(ResetKind::Full)));
    r_core.advance(r_ring.seal(ms(0)), &mut r_sink);

    // Run 30 s: first 3 s at 0 drift verifies loaded axes, then 0.3 deg/s ramp drift recovers.
    let mut errs = Vec::new();
    for tick in 1..=1_500 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let drift_s = (t - 3.0).max(0.0);
        let drift_rad = (0.3 * drift_s).to_radians();
        let q_thigh_true = yaw_rot(0.30 * (std::f32::consts::TAU * 0.22 * t).cos())
            * Rotation::from_euler_yxz(0.45 * (std::f32::consts::TAU * 0.35 * t).sin(), 0.0, 0.0);
        let flex = -0.90 * (0.5 - 0.5 * (std::f32::consts::TAU * 0.55 * t).cos());
        let ie = 0.18 * (std::f32::consts::TAU * 0.75 * t).sin();
        let q_shin_true = q_thigh_true * Rotation::from_euler_yxz(flex, 0.0, 0.0) * yaw_rot(ie);
        let q_thigh_mis = q_thigh_true * yaw_rot(mount_offset);
        let q_shin_drifted = yaw_rot(drift_rad) * q_shin_true;
        admit(
            &mut r_ring,
            t_ms,
            sample_hmd(hmd_ch, t_ms, Rotation::IDENTITY, Point::new(0.0, 1.65, 0.0)),
        );
        admit(
            &mut r_ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, q_thigh_mis, None),
        );
        admit(
            &mut r_ring,
            t_ms,
            sample_rot(shin_ch, t_ms, q_shin_drifted, None),
        );
        r_core.advance(r_ring.seal(ms(t_ms)), &mut r_sink);
        if drift_s >= 20.0 {
            let ov = r_core.project_overview();
            let yaw_of = |b: Bone| {
                ov.trackers
                    .iter()
                    .find(|tr| tr.assigned_bone == Some(b))
                    .and_then(|tr| tr.continuous_calibration_yaw_deg)
                    .unwrap_or(0.0)
            };
            let rel = yaw_of(Bone::LeftLowerLeg) - yaw_of(Bone::LeftUpperLeg);
            errs.push((rel + drift_rad.to_degrees()).abs());
        }
    }
    let p95 = percentile_95(&mut errs);
    assert!(
        p95 <= 3.5,
        "restarted engine with persisted joint_axes should recover drift, p95={p95:.2} deg"
    );

    // 4. ClearMounting clears persisted joint_axes in devices.json.
    admit(
        &mut r_ring,
        30_020,
        command(999, Command::Reset(ResetKind::ClearMounting)),
    );
    r_core.advance(r_ring.seal(ms(30_020)), &mut r_sink);
    let after_clear = r_sink.latest_save.expect("ClearMounting should save");
    assert!(
        after_clear
            .devices()
            .tracker(&thigh_hw)
            .unwrap()
            .joint_axes
            .is_empty()
    );
    assert!(
        after_clear
            .devices()
            .tracker(&shin_hw)
            .unwrap()
            .joint_axes
            .is_empty()
    );
}

#[test]
fn bench_13_wom_sleep_telemetry_wake_and_stale_samples_never_falsely_lock_or_absorb_jump() {
    let bones = [Bone::Hip, Bone::LeftUpperLeg];
    let (mut core, mut ring, _, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();
    let hip_ch = imus.iter().find(|&&(b, _, _)| b == Bone::Hip).unwrap().1;
    let thigh_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
        .unwrap()
        .1;

    // 1. Freeze both trackers with NO new samples for 1.5 s (< 2 s HID timeout):
    //    stale cached quaternions must NOT satisfy 1 s dwell and falsely lock.
    for tick in 2..=75 {
        let t_ms = tick * 20;
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let ov_stale = core.project_overview();
    for b in bones {
        let row = ov_stale
            .trackers
            .iter()
            .find(|t| t.assigned_bone == Some(b))
            .unwrap();
        assert!(
            !row.continuous_calibration_locked,
            "{b:?} must not lock from a single stale cached quaternion"
        );
    }

    // 2. Stream fresh stationary samples for 1.2 s so LeftUpperLeg locks cleanly.
    for tick in 76..=140 {
        let t_ms = tick * 20;
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let thigh_before_sleep = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert!(thigh_before_sleep.continuous_calibration_locked);

    // 3. Arm HID WOM on LeftUpperLeg and let the 2 s watchdog transition it into Sleeping.
    admit(
        &mut ring,
        2_820,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(2_820)),
            deadline: Some(ms(5_500)),
        }),
    );
    for tick in 141..=260 {
        let t_ms = tick * 20;
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let thigh_sleeping = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert_eq!(
        thigh_sleeping.status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert!(thigh_sleeping.continuous_calibration_locked);

    // 4. Send a Telemetry-only packet (restores link Ok WITHOUT a rotation), wait 500 ms,
    //    then send the first post-sleep rotation shifted by +0.8 deg. Because heading_gap_pending
    //    was preserved until a real rotation arrived, the jump must re-baseline without being absorbed.
    admit(
        &mut ring,
        5_220,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(5_220)),
            battery_pct: Some(0.85),
            volts: Some(4.0),
            temp_c: Some(32.0),
            rssi_dbm: Some(-55),
        }),
    );
    for tick in 261..=285 {
        let t_ms = tick * 20;
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let sigma_before_wake_rot = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .continuous_calibration_sigma_deg
        .unwrap();
    assert!(
        (sigma_before_wake_rot - thigh_before_sleep.continuous_calibration_sigma_deg.unwrap())
            .abs()
            < 0.2,
        "telemetry wake without new rotation must not inflate sigma"
    );

    // First real post-sleep rotation arrives with +0.8 deg step: must re-baseline cleanly.
    let wake_rot = yaw_rot(0.8_f32.to_radians());
    admit(
        &mut ring,
        5_720,
        sample_rot(hip_ch, 5_720, Rotation::IDENTITY, Some(Vector::ZERO)),
    );
    admit(
        &mut ring,
        5_720,
        sample_rot(thigh_ch, 5_720, wake_rot, Some(Vector::ZERO)),
    );
    core.advance(ring.seal(ms(5_720)), &mut sink);
    let after_wake_yaw = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .continuous_calibration_yaw_deg
        .unwrap();
    assert!(
        after_wake_yaw.abs() < 0.05,
        "first rotation after telemetry-preceded WOM wake must re-baseline without absorbing cross-sleep jump, got {after_wake_yaw:.3} deg"
    );
}

#[test]
fn legacy_hid_tracker_events_drive_wom_sleep_boot_reset_firmware_rest_and_calibration() {
    use dangofbt_domain::{
        TrackerCalibrationEvent, TrackerCalibrationKind, TrackerCalibrationOutcome,
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerPowerPhase,
        TrackerRestDetail, TrackerRestState,
    };

    let bones = [Bone::Hip, Bone::LeftUpperLeg];
    let (mut core, mut ring, _head_ch, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();
    let hip_ch = imus.iter().find(|&&(b, _, _)| b == Bone::Hip).unwrap().1;
    let thigh_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftUpperLeg)
        .unwrap()
        .1;

    let tracker_event = |ch, t_ms: u64, seq: u16, kind: TrackerFirmwareEventKind| {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(t_ms)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x1234_5678,
                event_seq: seq,
                kind,
            },
        })
    };

    // 1. Warm up into Resting lock, then absorb +1.0 deg of slow drift so delta is nonzero.
    for tick in 2..=180 {
        let t_ms = tick * 20;
        let drift_rad = if tick > 65 {
            ((tick - 65) as f32 / 115.0) * 1.0_f32.to_radians()
        } else {
            0.0
        };
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(thigh_ch, t_ms, yaw_rot(drift_rad), Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let thigh_locked = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert!(thigh_locked.continuous_calibration_locked);
    let absorbed_before_rest_evt = thigh_locked.continuous_calibration_yaw_deg.unwrap();
    assert!(
        absorbed_before_rest_evt.abs() > 0.5,
        "expected absorbed yaw drift before firmware rest check, got {absorbed_before_rest_evt:.3} deg"
    );

    // 2. Firmware TRACKER_REST(NotRest, Observed) exits Resting lock immediately even with 0 accel.
    admit(
        &mut ring,
        3_620,
        tracker_event(
            thigh_ch,
            3_620,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    admit(
        &mut ring,
        3_620,
        sample_rot(hip_ch, 3_620, Rotation::IDENTITY, Some(Vector::ZERO)),
    );
    admit(
        &mut ring,
        3_620,
        sample_rot(
            thigh_ch,
            3_620,
            yaw_rot(1.0_f32.to_radians()),
            Some(Vector::ZERO),
        ),
    );
    core.advance(ring.seal(ms(3_620)), &mut sink);
    let thigh_moving = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert!(
        !thigh_moving.continuous_calibration_locked,
        "TRACKER_REST(NotRest, Observed) must exit Factor A resting lock"
    );

    // 3. Re-enable resting via TRACKER_REST(Rest, Observed) and arm WILL_WOM (+5s).
    //    Samples keep arriving until +5.2s (+200ms jitter past deadline), then stop -> Sleeping.
    admit(
        &mut ring,
        3_640,
        tracker_event(
            thigh_ch,
            3_640,
            2,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::Rest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    admit(
        &mut ring,
        3_640,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(3_640)),
            deadline: Some(ms(8_640)),
        }),
    );
    for tick in 182..=442 {
        let t_ms = tick * 20; // up to 8_840ms (+200ms past 8_640ms deadline)
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            t_ms,
            sample_rot(
                thigh_ch,
                t_ms,
                yaw_rot(1.0_f32.to_radians()),
                Some(Vector::ZERO),
            ),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    // Silence for 2.1s -> watchdog must mark Sleeping despite the +200ms post-deadline sample.
    for tick in 443..=550 {
        let t_ms = tick * 20;
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let thigh_sleeping = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert_eq!(
        thigh_sleeping.status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    let delta_before_wake = thigh_sleeping.continuous_calibration_yaw_deg.unwrap();

    // 4. WOM wake: motion sample clears Sleeping, TrackerRest carries a new boot_nonce,
    // then POWER_WAKE arrives +3s later — heading delta and calibration must survive.
    admit(
        &mut ring,
        11_020,
        sample_rot(hip_ch, 11_020, Rotation::IDENTITY, Some(Vector::ZERO)),
    );
    admit(
        &mut ring,
        11_020,
        sample_rot(
            thigh_ch,
            11_020,
            yaw_rot(1.0_f32.to_radians()),
            Some(Vector::ZERO),
        ),
    );
    admit(
        &mut ring,
        11_060,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(11_060)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x8765_4321,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    admit(
        &mut ring,
        14_060,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(14_060)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x8765_4321,
                event_seq: 2,
                kind: TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
            },
        }),
    );
    core.advance(ring.seal(ms(14_060)), &mut sink);
    let thigh_after_wake = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert_eq!(
        thigh_after_wake.status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );
    assert!(
        (thigh_after_wake.continuous_calibration_yaw_deg.unwrap() - delta_before_wake).abs() < 0.1,
        "POWER_WAKE with new WOM boot_nonce must preserve accumulated heading delta"
    );

    // 5. POWER_BOOT invalidates continuous-calibration drift back to 0 deg.
    admit(
        &mut ring,
        14_080,
        tracker_event(
            thigh_ch,
            14_080,
            4,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Boot),
        ),
    );
    core.advance(ring.seal(ms(14_080)), &mut sink);
    let thigh_after_boot = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert!(
        thigh_after_boot
            .continuous_calibration_yaw_deg
            .unwrap()
            .abs()
            < 1e-3,
        "POWER_BOOT must invalidate continuous-calibration drift, got {:?}",
        thigh_after_boot.continuous_calibration_yaw_deg
    );

    // 6. Calibration IMU_ZRO Begin -> End(Success) updates completed_rest_calibration.
    admit(
        &mut ring,
        14_100,
        tracker_event(
            thigh_ch,
            14_100,
            5,
            TrackerFirmwareEventKind::Calibration {
                kind: TrackerCalibrationKind::ImuZro,
                auto_origin: true,
                event: TrackerCalibrationEvent::Begin,
                outcome: TrackerCalibrationOutcome::None,
                operation_id: 7,
                phase: 4,
                detail: 0,
            },
        ),
    );
    core.advance(ring.seal(ms(14_100)), &mut sink);
    let thigh_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .key;
    let cal_in_progress = core
        .tracker_facts(thigh_key)
        .unwrap()
        .completed_rest_calibration;
    assert_eq!(cal_in_progress, Some(false));

    admit(
        &mut ring,
        14_120,
        tracker_event(
            thigh_ch,
            14_120,
            6,
            TrackerFirmwareEventKind::Calibration {
                kind: TrackerCalibrationKind::ImuZro,
                auto_origin: true,
                event: TrackerCalibrationEvent::End,
                outcome: TrackerCalibrationOutcome::Success,
                operation_id: 7,
                phase: 16,
                detail: 0,
            },
        ),
    );
    core.advance(ring.seal(ms(14_120)), &mut sink);
    let cal_done = core
        .tracker_facts(thigh_key)
        .unwrap()
        .completed_rest_calibration;
    assert_eq!(cal_done, Some(true));

    // 7. Arm WOM then cancel via WakeOnMotion(None) -> silence transitions to TimedOut.
    admit(
        &mut ring,
        14_140,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(14_140)),
            deadline: Some(ms(19_140)),
        }),
    );
    admit(
        &mut ring,
        14_160,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: thigh_ch,
            captured_at: CaptureTime(ms(14_160)),
            deadline: None,
        }),
    );
    for tick in 709..=825 {
        let t_ms = tick * 20;
        admit(
            &mut ring,
            t_ms,
            sample_rot(hip_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }
    let thigh_timed_out = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftUpperLeg))
        .unwrap()
        .clone();
    assert_eq!(
        thigh_timed_out.status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
}

#[test]
fn firmware_not_rest_persists_beyond_15s_from_both_tracker_and_receiver_snapshots() {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerRestDetail,
        TrackerRestState,
    };

    for source in [TrackerEventSource::Tracker, TrackerEventSource::Receiver] {
        let bones = [Bone::UpperChest];
        let (mut core, mut ring, _head_ch, imus) = setup_rig(true, false, &bones);
        let mut sink = LastPoseSink::default();
        let chest_ch = imus[0].1;

        // Emit NotRest once (as SlimeNRF receiver forwards only transitions/snapshots).
        admit(
            &mut ring,
            40,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel: chest_ch,
                captured_at: CaptureTime(ms(40)),
                event: TrackerFirmwareEvent {
                    source,
                    boot_nonce: 0xabcd_0001,
                    event_seq: 1,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::NotRest,
                        detail: TrackerRestDetail::Observed,
                    },
                },
            }),
        );

        // Stream stationary samples for 60 seconds with no further TRACKER_REST USB events:
        // Factor A must stay unlocked the entire 60 seconds.
        for step in 1..=600 {
            let t_ms = step * 100;
            admit(
                &mut ring,
                t_ms,
                sample_rot(chest_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
            );
            core.advance(ring.seal(ms(t_ms)), &mut sink);
        }
        let chest = core
            .project_overview()
            .trackers
            .iter()
            .find(|t| t.assigned_bone == Some(Bone::UpperChest))
            .unwrap()
            .clone();
        assert!(
            !chest.continuous_calibration_locked,
            "source={source:?}: NotRest state must persist beyond 15s without repeating USB events"
        );

        // Transitioning to Observed Rest lifts the veto and allows Factor A to lock within 2s.
        admit(
            &mut ring,
            60_100,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel: chest_ch,
                captured_at: CaptureTime(ms(60_100)),
                event: TrackerFirmwareEvent {
                    source,
                    boot_nonce: 0xabcd_0001,
                    event_seq: 2,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::Rest,
                        detail: TrackerRestDetail::Observed,
                    },
                },
            }),
        );
        for step in 601..=625 {
            let t_ms = step * 100;
            admit(
                &mut ring,
                t_ms,
                sample_rot(chest_ch, t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
            );
            core.advance(ring.seal(ms(t_ms)), &mut sink);
        }
        let chest_rest = core
            .project_overview()
            .trackers
            .iter()
            .find(|t| t.assigned_bone == Some(Bone::UpperChest))
            .unwrap()
            .clone();
        assert!(
            chest_rest.continuous_calibration_locked,
            "source={source:?}: Observed Rest must allow Factor A to lock"
        );
    }
}

#[test]
fn sleeping_hip_preserves_thigh_turns_and_yaw_reset_clears_rest_drift() {
    let thighs = [Bone::LeftUpperLeg, Bone::RightUpperLeg];
    let (mut core, mut ring, head, imus) =
        setup_rig(true, true, &[Bone::Hip, thighs[0], thighs[1]]);
    let head = head.unwrap();
    let mut sink = LastPoseSink::default();
    let bed = 32.0;
    let supine = |offset: f32| pose_deg(90.0, bed + offset, 0.0);
    let start = [3.0, -6.0];

    const TURN_START: u64 = 300;
    const CYCLE: u64 = 600;
    const DRIFT_START: u64 = TURN_START + 4 * CYCLE;
    const RESET: u64 = DRIFT_START + 1_000;
    for tick in 2..=RESET + 250 {
        let at = tick * 20;
        if tick < 100 {
            admit(
                &mut ring,
                at,
                sample_rot(imus[0].1, at, supine(0.0), Some(Vector::ZERO)),
            );
        } else if tick == 100 {
            admit(
                &mut ring,
                at,
                WorldInput::Ingress(IngressEvent::WakeOnMotion {
                    channel: imus[0].1,
                    captured_at: CaptureTime(ms(at)),
                    deadline: Some(ms(at + 2_500)),
                }),
            );
        }

        // Alternate thighs: 0.5 deg/s with the head, a quick return, then rest.
        let elapsed = tick.saturating_sub(TURN_START);
        let side = (elapsed / CYCLE % 2) as usize;
        let phase = elapsed % CYCLE;
        let turn = [1.0, -1.0][side]
            * match phase {
                _ if tick >= DRIFT_START => 0.0,
                0..=400 => phase as f32 * 0.01,
                401..420 => (420 - phase) as f32 * 0.2,
                _ => 0.0,
            };
        admit(
            &mut ring,
            at,
            sample_hmd(head, at, supine(turn), Point::new(0.0, 0.7, 0.0)),
        );
        let drift = tick.clamp(DRIFT_START, RESET) - DRIFT_START;
        let drift_deg = drift as f32 * 0.003;
        let mut physical = start;
        physical[side] += turn;
        for (i, bias) in [drift_deg, -drift_deg].into_iter().enumerate() {
            let raw = supine(physical[i] + bias);
            admit(
                &mut ring,
                at,
                sample_rot(imus[i + 1].1, at, raw, Some(Vector::ZERO)),
            );
        }
        if tick == RESET {
            admit(&mut ring, at, command(300, Command::Reset(ResetKind::Yaw)));
        }
        core.advance(ring.seal(ms(at)), &mut sink);

        if tick == TURN_START || tick == RESET - 1 {
            let overview = core.project_overview();
            let row = |bone| {
                overview
                    .trackers
                    .iter()
                    .find(|r| r.assigned_bone == Some(bone))
                    .unwrap()
            };
            assert_eq!(
                row(Bone::Hip).status,
                TrackerStatus::Active(ActiveStatus::Sleeping)
            );
            if tick == RESET - 1 {
                for (bone, sign) in thighs.into_iter().zip([-1.0, 1.0]) {
                    let yaw = row(bone).continuous_calibration_yaw_deg.unwrap();
                    assert!(sign * yaw > 1.5, "{bone:?} rest correction was {yaw} deg");
                }
            }
        }
        let expected = if (TURN_START..DRIFT_START).contains(&tick) && matches!(phase, 400 | 599) {
            physical
        } else if tick >= RESET + 100 {
            [0.0; 2]
        } else {
            continue;
        };
        for (bone, offset) in thighs.into_iter().zip(expected) {
            let up = sink.last.as_ref().unwrap().bones[bone.index()]
                .rotation
                .rotate_vector(Vector::Y);
            let error = signed_angle_diff_deg(up.0[0].atan2(up.0[2]), (bed + offset).to_radians());
            assert!(error.abs() < 1.0, "{bone:?} at {at} ms: {error} deg");
        }
    }
}

#[test]
fn yaw_reset_parallel_leg_trajectory() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    for (lying, pitch, turn, feet, separation) in [
        (true, 82.0, 12.0_f32, 1, 0.0_f32),
        (true, 90.0, -12.0, 2, 0.0),
        (false, 78.0, -15.0, 2, 0.0),
        (false, 78.0, 15.0, 2, 0.0),
        (false, 78.0, 15.0, 0, 0.0),
        (false, 78.0, -15.0, 2, 2.0),
        (false, 0.0, 0.0, 2, 0.0),
    ] {
        let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones[..5 + feet]);
        let mut sink = LastPoseSink::default();
        let p = SkeletonProportions {
            foot_shift: -0.043,
            foot_length: 0.165,
            upper_leg: 0.393,
            lower_leg: 0.404,
            hips_width: 0.191,
            ..SkeletonProportions::DEFAULT
        };
        admit(
            &mut ring,
            30,
            command(
                202,
                Command::SetBoneProportions {
                    updates: Box::new([
                        ("FOOT_SHIFT".into(), p.foot_shift),
                        ("FOOT_LENGTH".into(), p.foot_length),
                        ("UPPER_LEG".into(), p.upper_leg),
                        ("LOWER_LEG".into(), p.lower_leg),
                        ("HIPS_WIDTH".into(), p.hips_width),
                    ]),
                    reset_to_defaults: false,
                    epoch: core.project_overview().profile_epoch,
                },
            ),
        );
        core.advance(ring.seal(ms(30)), &mut sink);
        let mut settings =
            SettingsProfile::from_json(r#"{"resetsConfig":{"yawResetSmoothTime":0.2}}"#).unwrap();
        settings
            .set_ui_value_json("kneeSeparationDeg", &separation.to_string())
            .unwrap();
        core.register_settings_profile("smooth".into(), settings);
        admit(
            &mut ring,
            40,
            command(201, Command::SwitchSettingsProfile("smooth".into())),
        );
        let body = pose_deg(if lying { 90.0 } else { 0.0 }, 179.0, 0.0);
        let (hmd, height) = if lying {
            (pose_deg(58.0, 179.0, 12.0), 0.8)
        } else {
            (body, 1.7)
        };
        let thigh_pitch = if pitch == 0.0 { 0.0 } else { 90.0 };
        for tick in 2..=85 {
            let at = tick * 20;
            admit(
                &mut ring,
                at,
                sample_hmd(head.unwrap(), at, hmd, Point::new(0.0, height, 0.0)),
            );
            // Reverse the drift for a smoothed reset, then reset the same pose again.
            let drift = if tick < 35 { 21.0 } else { -19.0 };
            for (i, &(_, ch, _)) in imus.iter().enumerate() {
                let sign = if i % 2 == 1 { 1.0 } else { -1.0 };
                let raw = match i {
                    0 => body,
                    1 | 2 => pose_deg(thigh_pitch, 179.0 - sign * 6.0, 0.0),
                    _ => {
                        pose_deg(pitch, 179.0 + sign * drift, 0.0)
                            * yaw_rot(sign * turn.to_radians())
                    }
                };
                admit(&mut ring, at, sample_rot(ch, at, raw, None));
            }
            if matches!(tick, 10 | 35 | 60) {
                admit(
                    &mut ring,
                    at,
                    command(300 + tick, Command::Reset(ResetKind::Yaw)),
                );
            }
            core.advance(ring.seal(ms(at)), &mut sink);
            if !matches!(tick, 34 | 59 | 85) {
                continue;
            }
            let pose = &sink.last.as_ref().unwrap().bones;
            let right = pose[Bone::Hip.index()].rotation.rotate_vector(Vector::X);
            for (shin, foot, sign) in [
                (Bone::LeftLowerLeg, Bone::LeftFoot, 1.0),
                (Bone::RightLowerLeg, Bone::RightFoot, -1.0),
            ] {
                let lower = pose[shin.index()];
                let lateral = (lower.tail - lower.head).dot(right);
                // FOOT_SHIFT follows axial roll; configured knee separation moves only the knee.
                let expected = sign
                    * (p.upper_leg * separation.to_radians().tan()
                        - p.foot_shift * turn.to_radians().sin());
                assert!(
                    (lateral - expected).abs() < 0.002,
                    "{tick}: {shin:?} pitch={pitch} turn={turn}: {lateral} vs {expected}"
                );
                let toe = pose[foot.index()]
                    .output_orientation
                    .rotate_vector(Vector::Y.scale(-1.0));
                let toe_turn = turn.min(0.0);
                if turn > 0.0 {
                    let toe_offset = (pose[foot.index()].tail - lower.tail).dot(right);
                    assert!(
                        toe_offset.abs() < 0.002,
                        "{tick}: {foot:?} offset {toe_offset}"
                    );
                }
                assert!(
                    (toe.dot(right) + sign * toe_turn.to_radians().sin()).abs() < 0.01,
                    "{tick}: {foot:?} pitch={pitch} turn={turn}: {toe:?}"
                );
            }
        }
    }
}

#[test]
fn supine_yaw_reset_centres_both_feet_once_and_releases_on_standing() {
    check_foot_reset_release(true);
}

#[test]
fn seated_yaw_reset_centres_both_feet_once_and_releases_on_standing() {
    check_foot_reset_release(false);
}

fn check_foot_reset_release(lying: bool) {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones);
    let mut sink = LastPoseSink::default();
    let bed = yaw_rot(0.7);
    let supine = bed * Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
    for tick in 2..=100 {
        let at = tick * 20;
        let standing = (60..80).contains(&tick);
        let body = if standing { bed } else { supine };
        let torso = if lying { body } else { bed };
        let height = if standing || !lying { 1.65 } else { 0.8 };
        admit(
            &mut ring,
            at,
            sample_hmd(head.unwrap(), at, torso, Point::new(0.0, height, 0.0)),
        );
        let turn = if standing {
            0.0
        } else if (40..60).contains(&tick) {
            0.36
        } else {
            0.2
        };
        for &(bone, ch, _) in &imus {
            let rotation = match bone {
                Bone::Hip => torso,
                Bone::LeftFoot => yaw_rot(0.3) * body * yaw_rot(turn),
                Bone::RightFoot => yaw_rot(-0.2) * body * yaw_rot(-turn),
                _ => body,
            };
            admit(&mut ring, at, sample_rot(ch, at, rotation, None));
        }
        if matches!(tick, 5 | 25) {
            admit(
                &mut ring,
                at,
                command(300 + tick, Command::Reset(ResetKind::Yaw)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        let expected_turn = match tick {
            24 | 39 | 79 => 0.0,
            59 => 0.16,
            100 => 0.2,
            _ => continue,
        };
        for (bone, sign) in [(Bone::LeftFoot, 1.0), (Bone::RightFoot, -1.0)] {
            let foot = sink.last.as_ref().unwrap().bones[bone.index()];
            let toe = foot.output_orientation.rotate_vector(Vector::Y.scale(-1.0));
            let expected =
                (body * yaw_rot(sign * expected_turn)).rotate_vector(Vector::Z.scale(-1.0));
            assert!(
                toe.dot(expected) > 0.999,
                "{tick}: {bone:?} {toe:?} vs {expected:?}"
            );
        }
    }
}

#[test]
fn supine_yaw_reset_survives_knees_folding_out_and_feet_returning_together() {
    let bones = [
        Bone::UpperChest,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let (mut core, mut ring, head, imus) = setup_rig(true, true, &bones);
    let mut sink = LastPoseSink::default();
    let flat = yaw_rot(0.7) * Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
    for tick in 2..=200 {
        let at = tick * 20;
        admit(
            &mut ring,
            at,
            sample_hmd(head.unwrap(), at, flat, Point::new(0.0, 0.8, 0.0)),
        );
        let fold = (1.0 - (tick as f32 - 90.0).abs() / 40.0).max(0.0);
        let turn = if tick > 160 { 0.18 } else { 0.0 };
        for (i, &(bone, ch, _)) in imus.iter().enumerate() {
            // Stagger 10 Hz reports over the 50 Hz HMD trajectory.
            if tick % 5 != i as u64 % 5 {
                continue;
            }
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let rotation = match bone {
                Bone::LeftUpperLeg | Bone::RightUpperLeg => {
                    yaw_rot(side * 0.25 * fold) * flat * Rotation::from_axis_angle(Vector::X, fold)
                }
                Bone::LeftLowerLeg | Bone::RightLowerLeg => {
                    yaw_rot(-side * 0.65 * fold)
                        * flat
                        * Rotation::from_axis_angle(Vector::X, -fold)
                }
                Bone::LeftFoot | Bone::RightFoot => flat * yaw_rot(side * (0.25 + turn)),
                _ => flat,
            };
            admit(
                &mut ring,
                at,
                sample_rot(ch, at, rotation, Some(Vector::ZERO)),
            );
        }
        if tick == 20 {
            admit(&mut ring, at, command(300, Command::Reset(ResetKind::Yaw)));
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        let frame = sink.last.as_ref().unwrap();
        if tick == 90 {
            let thigh = frame.bones[Bone::LeftUpperLeg.index()].rotation;
            assert!(thigh.rotate_vector(Vector::Y).0[1] < -0.65);
        }
        if matches!(tick, 45 | 155 | 200) {
            for (bone, side) in [(Bone::LeftFoot, 1.0), (Bone::RightFoot, -1.0)] {
                let foot = frame.bones[bone.index()].output_orientation;
                let toe = foot.rotate_vector(Vector::Y.scale(-1.0));
                let expected = (flat * yaw_rot(side * turn)).rotate_vector(Vector::Z.scale(-1.0));
                assert!(toe.dot(expected) > 0.999, "{tick}: {bone:?} {toe:?}");
            }
        }
    }
}

#[test]
fn supine_yaw_reset_centres_inherited_feet_without_turning_the_shins() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones);
    let mut sink = LastPoseSink::default();
    let flat =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(std::f32::consts::FRAC_PI_2, 0.7, 0.0);
    for tick in 2..=30 {
        let at = tick * 20;
        admit(
            &mut ring,
            at,
            sample_hmd(head.unwrap(), at, flat, Point::new(0.0, 0.8, 0.0)),
        );
        for &(bone, ch, _) in &imus {
            let turn = match bone {
                Bone::LeftUpperLeg | Bone::LeftLowerLeg => 0.2,
                Bone::RightUpperLeg | Bone::RightLowerLeg => -0.2,
                _ => 0.0,
            };
            let raw = yaw_rot(0.3) * flat * yaw_rot(turn);
            admit(&mut ring, at, sample_rot(ch, at, raw, None));
        }
        if tick == 5 {
            admit(&mut ring, at, command(300, Command::Reset(ResetKind::Yaw)));
        }
        core.advance(ring.seal(ms(at)), &mut sink);
    }
    let frame = sink.last.unwrap();
    for (shin, foot, turn) in [
        (Bone::LeftLowerLeg, Bone::LeftFoot, 0.2),
        (Bone::RightLowerLeg, Bone::RightFoot, -0.2),
    ] {
        let measured = frame.bones[shin.index()].rotation;
        assert!(measured.angle_between((flat * yaw_rot(turn)).into_space()) < 0.02);
        let toe = frame.bones[foot.index()]
            .output_orientation
            .rotate_vector(Vector::Y.scale(-1.0));
        assert!(toe.0[1] > 0.999, "{foot:?}: {toe:?}");
    }
}

#[test]
fn supine_yaw_reset_plantarflexed_and_mismounted_feet_stand_straight_end_to_end() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones);
    let mut sink = LastPoseSink::default();
    let rad = f32::to_radians;
    let bed = yaw_rot(0.6);
    let supine = bed * Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);

    // Simulate 12 deg outward mounting residual on each foot by pre/post conjugating raw foot rotations.
    let foot_raw = |true_rot: Rotation<WorldSpace, WorldSpace>, sign: f32| {
        let eps = yaw_rot(sign * rad(12.0));
        eps.inverse() * true_rot * eps
    };

    for tick in 2..=100 {
        let at = tick * 20;
        let standing = tick >= 60;
        let body = if standing { bed } else { supine };
        let height = if standing { 1.65 } else { 0.8 };
        admit(
            &mut ring,
            at,
            sample_hmd(head.unwrap(), at, body, Point::new(0.0, height, 0.0)),
        );
        for &(bone, ch, _) in &imus {
            let rotation = match bone {
                Bone::LeftFoot => {
                    let true_rot = if standing {
                        bed
                    } else {
                        supine
                            * yaw_rot(rad(22.0))
                            * Rotation::from_axis_angle(Vector::X, -rad(35.0))
                    };
                    foot_raw(true_rot, 1.0)
                }
                Bone::RightFoot => {
                    let true_rot = if standing {
                        bed
                    } else {
                        supine
                            * yaw_rot(-rad(22.0))
                            * Rotation::from_axis_angle(Vector::X, -rad(35.0))
                    };
                    foot_raw(true_rot, -1.0)
                }
                _ => body,
            };
            admit(&mut ring, at, sample_rot(ch, at, rotation, None));
        }
        if tick == 15 {
            admit(&mut ring, at, command(315, Command::Reset(ResetKind::Yaw)));
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        if tick == 40 {
            for bone in [Bone::LeftFoot, Bone::RightFoot] {
                let foot = sink.last.as_ref().unwrap().bones[bone.index()];
                let right_y = foot.rotation.rotate_vector(Vector::X).0[1];
                assert!(
                    right_y.abs() < 0.08,
                    "supine {bone:?} stayed rolled outward after yaw reset: right_y={right_y:.3}"
                );
            }
        } else if tick == 90 {
            let expected = bed.rotate_vector(Vector::Z.scale(-1.0));
            for bone in [Bone::LeftFoot, Bone::RightFoot] {
                let foot = sink.last.as_ref().unwrap().bones[bone.index()];
                let toe = foot.output_orientation.rotate_vector(Vector::Y.scale(-1.0));
                let err_deg = toe.dot(expected).clamp(-1.0, 1.0).acos().to_degrees();
                assert!(
                    err_deg < 2.0,
                    "standing {bone:?} kept toe-out after lying yaw reset: err={err_deg:.2} deg"
                );
            }
        }
    }
}

#[test]
fn supine_foot_twist_clears_on_rolling_to_side_or_prone_and_tracks_live_plantarflexion() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let rad = f32::to_radians;
    let bed = yaw_rot(0.4);
    let supine = bed * Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);

    // 1. P2-2: Reset supine at beta=0, phi=30 deg -> then plantarflex to beta=45 deg.
    // Live shin-axis unrolling must keep right_y near 0 (no 22.7 deg coupling).
    let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones);
    let mut sink = LastPoseSink::default();
    for tick in 2..=60 {
        let at = tick * 20;
        let beta = if tick >= 30 { rad(45.0) } else { 0.0 };
        admit(
            &mut ring,
            at,
            sample_hmd(head.unwrap(), at, supine, Point::new(0.0, 0.8, 0.0)),
        );
        for &(bone, ch, _) in &imus {
            let rotation = match bone {
                Bone::LeftFoot => {
                    supine * yaw_rot(rad(30.0)) * Rotation::from_axis_angle(Vector::X, -beta)
                }
                Bone::RightFoot => {
                    supine * yaw_rot(-rad(30.0)) * Rotation::from_axis_angle(Vector::X, -beta)
                }
                _ => supine,
            };
            admit(&mut ring, at, sample_rot(ch, at, rotation, None));
        }
        if tick == 10 {
            admit(&mut ring, at, command(410, Command::Reset(ResetKind::Yaw)));
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        if tick == 55 {
            for bone in [Bone::LeftFoot, Bone::RightFoot] {
                let foot = sink.last.as_ref().unwrap().bones[bone.index()];
                let right_y = foot.rotation.rotate_vector(Vector::X).0[1];
                assert!(
                    right_y.abs() < 0.03,
                    "post-reset plantarflexion coupled lateral roll on {bone:?}: right_y={right_y:.3}"
                );
            }
        }
    }

    // 2. P1-3: Rolling from supine -> side-lying (90 deg) or prone (180 deg) with straight legs
    // must clear SupineFootTwist so neutral rolled feet are not twisted by the stale 20 deg offset.
    for roll_deg in [90.0_f32, 180.0_f32] {
        let (mut core, mut ring, head, imus) = setup_rig(false, true, &bones);
        let mut sink = LastPoseSink::default();
        let rolled = supine * yaw_rot(rad(roll_deg));
        for tick in 2..=70 {
            let at = tick * 20;
            let on_back = tick < 30;
            let body = if on_back { supine } else { rolled };
            admit(
                &mut ring,
                at,
                sample_hmd(head.unwrap(), at, body, Point::new(0.0, 0.8, 0.0)),
            );
            for &(bone, ch, _) in &imus {
                let rotation = match bone {
                    Bone::LeftFoot if on_back => supine * yaw_rot(rad(20.0)),
                    Bone::RightFoot if on_back => supine * yaw_rot(-rad(20.0)),
                    _ => body,
                };
                admit(&mut ring, at, sample_rot(ch, at, rotation, None));
            }
            if tick == 10 {
                admit(&mut ring, at, command(510, Command::Reset(ResetKind::Yaw)));
            }
            core.advance(ring.seal(ms(at)), &mut sink);
            if tick == 65 {
                for bone in [Bone::LeftFoot, Bone::RightFoot] {
                    let foot = sink.last.as_ref().unwrap().bones[bone.index()];
                    let err_deg = foot
                        .rotation
                        .angle_between(rolled.into_space())
                        .to_degrees();
                    assert!(
                        err_deg < 2.0,
                        "roll={roll_deg} deg {bone:?}: stale SupineFootTwist remained (err={err_deg:.2} deg)"
                    );
                }
            }
        }
    }
}

#[test]
fn low_tps_staggered_supine_legs_and_feet_do_not_splay_outward() {
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let (mut core, mut ring, _head_ch, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();
    let ch_of = |bone: Bone| imus.iter().find(|&&(b, _, _)| b == bone).unwrap().1;

    // 1. Arm both ankles with clean standing 50 Hz excitation so Phase 2 is active.
    for tick in 2..=220 {
        let t_ms = tick * 20;
        let t = t_ms as f32 * 0.001;
        let q_shin = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            0.35 * (std::f32::consts::TAU * 0.45 * t).sin(),
            0.0,
            0.0,
        );
        let pf = 0.50 * (std::f32::consts::TAU * 0.65 * t).sin();
        let inv = 0.40 * (std::f32::consts::TAU * 0.50 * t + 0.4).sin();
        let q_foot = q_shin
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(pf, 0.0, 0.0)
            * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.0, inv);
        for b in [Bone::Hip, Bone::LeftUpperLeg, Bone::RightUpperLeg] {
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(b), t_ms, Rotation::IDENTITY, Some(Vector::ZERO)),
            );
        }
        for b in [Bone::LeftLowerLeg, Bone::RightLowerLeg] {
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(b), t_ms, q_shin, Some(Vector::ZERO)),
            );
        }
        for b in [Bone::LeftFoot, Bone::RightFoot] {
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(b), t_ms, q_foot, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }

    // 2. Full Reset clears transient drift while preserving calibrated ankle axes.
    admit(
        &mut ring,
        4_420,
        WorldInput::Command {
            ticket_id: std::num::NonZeroU64::new(99).unwrap(),
            command: Command::Reset(ResetKind::Full),
        },
    );
    core.advance(ring.seal(ms(4_420)), &mut sink);

    // 3. Lie supine (pitch ~85 deg on torso/legs, ~65 deg on feet) with staggered low-TPS rates
    //    (1 Hz shins, 2 Hz hip, 4 Hz thighs, 5 Hz left foot, 11 Hz right foot) and mirror-symmetric
    //    oblique subtalar foot motion (> 2 deg steps across long brackets) with ZERO true yaw drift.
    let supine_leg =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(85.0_f32.to_radians(), 0.0, 0.0);
    let supine_foot_base =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(65.0_f32.to_radians(), 0.0, 0.0);
    let sub_axis_l = Vector::<WorldSpace>::new(
        -(42.0_f32.to_radians().cos() * 20.0_f32.to_radians().sin()),
        -42.0_f32.to_radians().sin(),
        42.0_f32.to_radians().cos() * 20.0_f32.to_radians().cos(),
    );
    let sub_axis_r = Vector::<WorldSpace>::new(
        42.0_f32.to_radians().cos() * 20.0_f32.to_radians().sin(),
        -42.0_f32.to_radians().sin(),
        42.0_f32.to_radians().cos() * 20.0_f32.to_radians().cos(),
    );

    for tick in 222..=1_720 {
        let t_ms = tick * 20;
        let t = (t_ms - 4_440) as f32 * 0.001;
        if tick % 25 == 0 {
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(Bone::Hip), t_ms, supine_leg, Some(Vector::ZERO)),
            );
        }
        if tick % 12 == 0 {
            admit(
                &mut ring,
                t_ms,
                sample_rot(
                    ch_of(Bone::LeftUpperLeg),
                    t_ms,
                    supine_leg,
                    Some(Vector::ZERO),
                ),
            );
            admit(
                &mut ring,
                t_ms,
                sample_rot(
                    ch_of(Bone::RightUpperLeg),
                    t_ms,
                    supine_leg,
                    Some(Vector::ZERO),
                ),
            );
        }
        if tick % 50 == 0 {
            admit(
                &mut ring,
                t_ms,
                sample_rot(
                    ch_of(Bone::LeftLowerLeg),
                    t_ms,
                    supine_leg,
                    Some(Vector::ZERO),
                ),
            );
            admit(
                &mut ring,
                t_ms,
                sample_rot(
                    ch_of(Bone::RightLowerLeg),
                    t_ms,
                    supine_leg,
                    Some(Vector::ZERO),
                ),
            );
        }
        let sub_angle = 0.25 * (std::f32::consts::TAU * 0.35 * t).sin();
        if tick % 10 == 0 {
            // 5 Hz LeftFoot
            let q_lf = supine_foot_base
                * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(sub_axis_l, sub_angle);
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(Bone::LeftFoot), t_ms, q_lf, Some(Vector::ZERO)),
            );
        }
        if tick % 5 == 0 {
            // 10 Hz RightFoot
            let q_rf = supine_foot_base
                * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(sub_axis_r, sub_angle);
            admit(
                &mut ring,
                t_ms,
                sample_rot(ch_of(Bone::RightFoot), t_ms, q_rf, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(t_ms)), &mut sink);
    }

    let ov = core.project_overview();
    for bone in [
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ] {
        let yaw_deg = ov
            .trackers
            .iter()
            .find(|t| t.assigned_bone == Some(bone))
            .and_then(|t| t.continuous_calibration_yaw_deg)
            .unwrap_or(0.0);
        assert!(
            yaw_deg.abs() < 1.5,
            "{bone:?} must not accumulate spurious outward yaw splay under low-TPS supine motion, got {yaw_deg:.2} deg"
        );
    }
}

#[test]
fn side_lying_breathing_preserves_chest_and_thigh_drift_compensation_until_rollover() {
    let bones = [Bone::UpperChest, Bone::LeftUpperLeg];
    for period_ms in [40, 1_000] {
        let (mut core, mut ring, _, imus) = setup_rig(true, false, &bones);
        let mut sink = LastPoseSink::default();
        let mut before_roll = [0.0; 2];
        for tick in 2..=3_300 {
            let at = tick * 20;
            if at % period_ms == 0 {
                let t = ((at as f32 * 0.001) - 4.0).clamp(0.0, 60.0);
                let breath = (t * std::f32::consts::FRAC_PI_2).sin();
                let roll = if at < 65_000 { 90.0_f32 } else { -90.0 };
                for (i, (rate, ripple, tilt)) in [(0.12, 1.3, 1.8), (-0.12, 0.65, 1.3)]
                    .into_iter()
                    .enumerate()
                {
                    let turn = if at < 65_000 { 0.0 } else { 25.0 };
                    let q = Rotation::from_euler_yxz(
                        (tilt * breath).to_radians(),
                        (rate * t + ripple * breath + turn).to_radians(),
                        roll.to_radians(),
                    );
                    admit(
                        &mut ring,
                        at,
                        sample_rot(imus[i].1, at, q, Some(Vector::ZERO)),
                    );
                }
            }
            core.advance(ring.seal(ms(at)), &mut sink);
            if at == 64_500 || at == 66_000 {
                let ov = core.project_overview();
                for (i, bone) in bones.into_iter().enumerate() {
                    let row = ov
                        .trackers
                        .iter()
                        .find(|r| r.assigned_bone == Some(bone))
                        .unwrap();
                    let yaw = row.continuous_calibration_yaw_deg.unwrap();
                    if at == 64_500 {
                        assert!(
                            row.continuous_calibration_locked,
                            "{bone:?} at {period_ms} ms"
                        );
                        let expected = [-7.2, 7.2][i];
                        assert!(
                            (yaw - expected).abs() < 1.0,
                            "{bone:?} at {period_ms} ms: {yaw} deg"
                        );
                        before_roll[i] = yaw;
                    } else {
                        assert!(
                            (yaw - before_roll[i]).abs() < 0.5,
                            "absorbed rollover: {bone:?} {yaw} deg"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_hz_stationary_suppression_with_breathing_locks_upper_chest_and_shin_and_absorbs_drift() {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerRestDetail,
        TrackerRestState,
    };
    let bones = [Bone::UpperChest, Bone::LeftLowerLeg];
    let (mut core, mut ring, _head_ch, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();
    let chest_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::UpperChest)
        .unwrap()
        .1;
    let shin_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
        .unwrap()
        .1;

    // Emit initial pose + SlimeNRF Observed Rest on both UpperChest and LeftLowerLeg.
    for (idx, ch) in [(1_u16, chest_ch), (2_u16, shin_ch)] {
        admit(
            &mut ring,
            40,
            sample_rot(ch, 40, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            40,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel: ch,
                captured_at: CaptureTime(ms(40)),
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Tracker,
                    boot_nonce: 0x5100 + u32::from(idx),
                    event_seq: 1,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::Rest,
                        detail: TrackerRestDetail::Observed,
                    },
                },
            }),
        );
    }
    core.advance(ring.seal(ms(40)), &mut sink);

    // Run 20 seconds at 50 Hz engine ticks while SlimeNRF suppresses stationary pose packets to
    // 1 Hz (every 1000 ms). UpperChest breathes 3.4 deg peak at 0.25 Hz while drifting +0.30 deg/s;
    // LeftLowerLeg drifts -0.30 deg/s.
    for tick in 3..=1_020 {
        let t_ms = tick * 20;
        let t_s = (t_ms - 40) as f32 * 0.001;
        if (t_ms - 40) % 1_000 == 0 {
            let breath_rad =
                (1.7_f32 - 1.7_f32 * (std::f32::consts::TAU * 0.25 * t_s).cos()).to_radians();
            let chest_drift_rad = (0.30 * t_s).to_radians();
            let shin_drift_rad = (-0.30 * t_s).to_radians();
            let q_chest = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                breath_rad,
                chest_drift_rad,
                0.0,
            );
            let q_shin =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, shin_drift_rad, 0.0);
            admit(
                &mut ring,
                t_ms,
                sample_rot(chest_ch, t_ms, q_chest, Some(Vector::ZERO)),
            );
            admit(
                &mut ring,
                t_ms,
                sample_rot(shin_ch, t_ms, q_shin, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        // Once past the 400 ms firmware-rest dwell, both trackers must stay continuously locked
        // across every 1000 ms inter-packet gap (never wiped after 250 ms).
        if t_ms >= 600 {
            let ov = core.project_overview();
            for bone in bones {
                let row = ov
                    .trackers
                    .iter()
                    .find(|t| t.assigned_bone == Some(bone))
                    .unwrap();
                assert!(
                    row.continuous_calibration_locked,
                    "{bone:?} lost Continuous Calibration rest lock at t={t_ms}ms during 1 Hz stationary suppression"
                );
            }
        }
    }

    let ov = core.project_overview();
    let chest_yaw = ov
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::UpperChest))
        .and_then(|t| t.continuous_calibration_yaw_deg)
        .unwrap_or(0.0);
    let shin_yaw = ov
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftLowerLeg))
        .and_then(|t| t.continuous_calibration_yaw_deg)
        .unwrap_or(0.0);
    assert!(
        (chest_yaw + 6.0).abs() < 1.0,
        "UpperChest must absorb ~6.0 deg drift across 1 Hz breathing rest packets, got {chest_yaw:.2} deg"
    );
    assert!(
        (shin_yaw - 6.0).abs() < 1.0,
        "LeftLowerLeg must absorb ~-6.0 deg drift across 1 Hz rest packets, got {shin_yaw:.2} deg"
    );
}

#[test]
fn twenty_eight_tps_resting_upper_chest_and_shin_stay_locked_under_breathing_and_micro_ripple() {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerRestDetail,
        TrackerRestState,
    };
    let bones = [Bone::UpperChest, Bone::LeftLowerLeg];
    let (mut core, mut ring, _head_ch, imus) = setup_rig(true, false, &bones);
    let mut sink = LastPoseSink::default();
    let chest_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::UpperChest)
        .unwrap()
        .1;
    let shin_ch = imus
        .iter()
        .find(|&&(b, _, _)| b == Bone::LeftLowerLeg)
        .unwrap()
        .1;

    for (idx, ch) in [(1_u16, chest_ch), (2_u16, shin_ch)] {
        admit(
            &mut ring,
            40,
            sample_rot(ch, 40, Rotation::IDENTITY, Some(Vector::ZERO)),
        );
        admit(
            &mut ring,
            40,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel: ch,
                captured_at: CaptureTime(ms(40)),
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Tracker,
                    boot_nonce: 0x6200 + u32::from(idx),
                    event_seq: 1,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state: TrackerRestState::Rest,
                        detail: TrackerRestDetail::Observed,
                    },
                },
            }),
        );
    }
    core.advance(ring.seal(ms(40)), &mut sink);

    // Stream at ~25..28 TPS (every 40 ms) while firmware reports `Rest`: `UpperChest` breathes
    // `3.8°` peak with `±0.14°` heartbeat yaw ripple per packet (`> 0.045°` old 20 ms exit cliff),
    // and `LeftLowerLeg` has `±0.09°` pulse ripple (`> 0.045°` old cliff) while both drift 0.30 deg/s.
    for tick in 3..=620 {
        let t_ms = tick * 20;
        let t_s = (t_ms - 40) as f32 * 0.001;
        if (t_ms - 40) % 40 == 0 {
            let breath_rad =
                (1.9_f32 - 1.9_f32 * (std::f32::consts::TAU * 0.28 * t_s).cos()).to_radians();
            let chest_ripple = (0.14_f32 * (std::f32::consts::TAU * 1.25 * t_s).sin()).to_radians();
            let shin_ripple = (0.09_f32 * (std::f32::consts::TAU * 1.25 * t_s).cos()).to_radians();
            let chest_drift_rad = (0.30 * t_s).to_radians() + chest_ripple;
            let shin_drift_rad = (-0.30 * t_s).to_radians() + shin_ripple;
            let q_chest = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                breath_rad,
                chest_drift_rad,
                0.0,
            );
            let q_shin =
                Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, shin_drift_rad, 0.0);
            admit(
                &mut ring,
                t_ms,
                sample_rot(chest_ch, t_ms, q_chest, Some(Vector::ZERO)),
            );
            admit(
                &mut ring,
                t_ms,
                sample_rot(shin_ch, t_ms, q_shin, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(t_ms)), &mut sink);

        if t_ms >= 600 {
            let ov = core.project_overview();
            for bone in bones {
                let row = ov
                    .trackers
                    .iter()
                    .find(|t| t.assigned_bone == Some(bone))
                    .unwrap();
                assert!(
                    row.continuous_calibration_locked,
                    "{bone:?} unlocked at t={t_ms}ms under 25..28 TPS breathing/heartbeat micro-ripple"
                );
            }
        }
    }

    let ov = core.project_overview();
    let chest_yaw = ov
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::UpperChest))
        .and_then(|t| t.continuous_calibration_yaw_deg)
        .unwrap_or(0.0);
    let shin_yaw = ov
        .trackers
        .iter()
        .find(|t| t.assigned_bone == Some(Bone::LeftLowerLeg))
        .and_then(|t| t.continuous_calibration_yaw_deg)
        .unwrap_or(0.0);
    assert!(
        chest_yaw < -2.8 && shin_yaw > 2.8,
        "28 TPS resting UpperChest ({chest_yaw:.2} deg) and LeftLowerLeg ({shin_yaw:.2} deg) failed to absorb drift"
    );
}

fn report_moving_chest_and_resting_hip(
    ring: &mut AdmissionRing,
    chest: LiveChannel,
    hip: LiveChannel,
) {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerRestDetail,
        TrackerRestState,
    };

    let states = [
        (chest, TrackerRestState::NotRest),
        (hip, TrackerRestState::Rest),
    ];
    for (i, (channel, state)) in states.into_iter().enumerate() {
        admit(
            ring,
            40,
            WorldInput::Ingress(IngressEvent::TrackerEvent {
                channel,
                captured_at: CaptureTime(ms(40)),
                event: TrackerFirmwareEvent {
                    source: TrackerEventSource::Tracker,
                    boot_nonce: 0x7100 + i as u32,
                    event_seq: 1,
                    kind: TrackerFirmwareEventKind::TrackerRest {
                        state,
                        detail: TrackerRestDetail::Observed,
                    },
                },
            }),
        );
    }
}

fn pose_deg(pitch: f32, yaw: f32, roll: f32) -> Rotation<WorldSpace, WorldSpace> {
    Rotation::from_euler_yxz(pitch.to_radians(), yaw.to_radians(), roll.to_radians())
}

#[test]
fn quiet_supine_chest_moves_toward_the_hip_not_the_pillow_and_releases_on_standing() {
    let (mut core, mut ring, hmd, imus) = setup_rig(true, true, &[Bone::UpperChest, Bone::Hip]);
    let hmd = hmd.unwrap();
    let mut sink = LastPoseSink::default();
    let mut initial = 0.0;
    for tick in 2..=1700 {
        let at = tick * 20;
        let (head, chest, hip, height) = if tick <= 1600 {
            (
                pose_deg(62.0, 29.0, 0.0),
                pose_deg(90.0, 14.0, 0.0),
                pose_deg(90.0, 0.0, 0.0),
                0.72,
            )
        } else {
            (
                Rotation::IDENTITY,
                Rotation::IDENTITY,
                Rotation::IDENTITY,
                1.65,
            )
        };
        admit(
            &mut ring,
            at,
            sample_hmd(hmd, at, head, Point::new(0.0, height, 0.0)),
        );
        for ((_, channel, _), rotation) in imus.iter().zip([chest, hip]) {
            admit(
                &mut ring,
                at,
                sample_rot(*channel, at, rotation, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut sink);
        if matches!(tick, 100 | 1600 | 1700) {
            let pose = &sink.last.as_ref().unwrap().bones;
            let chest = pose[Bone::UpperChest.index()].rotation;
            let hip = pose[Bone::Hip.index()].rotation;
            let gap = chest.angle_between(hip).to_degrees();
            match tick {
                100 => {
                    initial = gap;
                    assert!(gap > 12.0, "{gap}");
                }
                1600 => {
                    assert!((2.5..7.0).contains(&(initial - gap)), "{initial} -> {gap}");
                    assert!(hip.angle_between(pose_deg(90.0, 0.0, 0.0).into_space()) < 0.01);
                }
                _ => assert!(gap < 0.5, "{gap}"),
            }
        }
    }
}

#[test]
fn supine_breathing_corrects_not_rest_chest_drift_without_absorbing_rollover() {
    let (mut core, mut ring, hmd, imus) = setup_rig(true, true, &[Bone::UpperChest, Bone::Hip]);
    let hmd = hmd.unwrap();
    let mut sink = LastPoseSink::default();
    let head = pose_deg(68.0, 4.0, 0.0);
    let hip = pose_deg(73.0, 0.0, 0.0);
    report_moving_chest_and_resting_hip(&mut ring, imus[0].1, imus[1].1);

    let mut correction_before_roll = None;
    for tick in 0..=120_u64 * 90 {
        let at = 40 + tick * 1_000 / 90;
        admit(
            &mut ring,
            at,
            sample_hmd(hmd, at, head, Point::new(0.0, 0.65, 0.0)),
        );
        if tick % 3 != 0 {
            core.advance(ring.seal(ms(at)), &mut sink);
            continue;
        }
        let t = tick as f32 / 90.0;
        let (breath, sway) = (std::f32::consts::TAU * t / 4.37).sin_cos();
        let drift = -0.12 * (t - 10.0).clamp(0.0, 90.0);
        let roll = 45.0 * ((t - 100.0) / 2.0).clamp(0.0, 1.0);
        let physical =
            pose_deg(75.0 + 2.4 * breath, -7.0 + 1.4 * breath, 0.0) * yaw_rot(roll.to_radians());
        let chest = yaw_rot(drift.to_radians()) * physical;
        let accel = Vector::new(0.02 * sway, 0.03 * breath, 0.04 * breath);
        admit(&mut ring, at, sample_rot(imus[0].1, at, chest, Some(accel)));
        if tick % 90 == 0 {
            admit(
                &mut ring,
                at,
                sample_rot(imus[1].1, at, hip, Some(Vector::ZERO)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut sink);

        if tick % 9 != 0 {
            continue;
        }
        let overview = core.project_overview();
        let row = |bone| {
            overview
                .trackers
                .iter()
                .find(|r| r.assigned_bone == Some(bone))
                .unwrap()
        };
        let chest = row(Bone::UpperChest);
        assert!(
            !chest.continuous_calibration_locked,
            "NotRest locked at {t}s"
        );
        let hip_yaw = row(Bone::Hip).continuous_calibration_yaw_deg.unwrap();
        assert!(
            hip_yaw.abs() < 0.5,
            "stationary hip corrected {hip_yaw}° at {t}s"
        );
        let correction = chest.continuous_calibration_yaw_deg.unwrap();
        if t >= 60.0 {
            assert!(
                (correction + drift).abs() < 2.0,
                "at {t}s, chest drift {drift}°, correction {correction}°"
            );
        }
        if t >= 100.0 {
            let before = *correction_before_roll.get_or_insert(correction);
            assert!(
                (correction - before).abs() < 1.0,
                "rollover changed correction from {before}° to {correction}° at {t}s"
            );
        }
        if t >= 103.0 {
            let solved = sink.last.unwrap().bones[Bone::UpperChest.index()].rotation;
            let m = physical.to_mat3();
            let expected = m[0][2].atan2(m[2][2]);
            let error = signed_angle_diff_deg(quat_to_world_yaw_rad(solved), expected);
            assert!(
                error.abs() < 2.5,
                "rolled chest heading off by {error}° at {t}s"
            );
        }
    }
}

#[test]
fn seated_typing_corrects_not_rest_chest_drift_but_preserves_twist_and_turn() {
    let bones = [
        Bone::UpperChest,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
    ];
    let (mut core, mut ring, hmd, imus) = setup_rig(true, true, &bones);
    let hmd = hmd.unwrap();
    let mut sink = LastPoseSink::default();
    let head = pose_deg(-11.0, 1.0, 0.0);
    let hip = pose_deg(33.0, 1.0, 7.0);
    let thighs = [pose_deg(63.0, -27.0, -22.0), pose_deg(59.0, -10.0, -6.0)];
    report_moving_chest_and_resting_hip(&mut ring, imus[0].1, imus[1].1);

    let mut correction_before_turn = None;
    for elapsed in (0..=189_000_u64).step_by(12) {
        let at = 40 + elapsed;
        admit(
            &mut ring,
            at,
            sample_hmd(hmd, at, head, Point::new(0.0, 1.25, 0.0)),
        );
        if elapsed % 24 != 0 {
            continue;
        }
        let t = elapsed as f32 * 0.001;
        let (breath, sway) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
        let drift = -0.25 * (t - 6.0).clamp(0.0, 150.0);
        let turn = 10.0 * (t - 156.0).clamp(0.0, 3.0);
        let physical_yaw = -12.0 + turn;
        let raw_yaw = physical_yaw + drift;
        let chest = pose_deg(-12.0 + 0.8 * breath, raw_yaw, -1.0 + 0.4 * sway);
        let accel = Vector::new(0.04 * sway, 0.02 * breath, 0.03 * breath);
        admit(&mut ring, at, sample_rot(imus[0].1, at, chest, Some(accel)));
        if elapsed % 120 == 0 {
            admit(
                &mut ring,
                at,
                sample_rot(imus[1].1, at, hip, Some(Vector::ZERO)),
            );
        }
        if elapsed % 96 == 0 {
            for (i, thigh) in thighs.into_iter().enumerate() {
                admit(
                    &mut ring,
                    at,
                    sample_rot(imus[i + 2].1, at, thigh, Some(Vector::ZERO)),
                );
            }
        }
        core.advance(ring.seal(ms(at)), &mut sink);

        if elapsed % 240 == 0 || elapsed >= 156_000 {
            let overview = core.project_overview();
            let row = overview
                .trackers
                .iter()
                .find(|r| r.assigned_bone == Some(Bone::UpperChest))
                .unwrap();
            assert!(!row.continuous_calibration_locked, "NotRest locked at {t}s");
            let correction = row.continuous_calibration_yaw_deg.unwrap();
            let corrected = raw_yaw + correction;
            assert!(
                (corrected - physical_yaw).abs() < 3.0,
                "at {t}s, corrected chest {corrected}°, expected {physical_yaw}°"
            );
            if elapsed >= 156_000 {
                let before = *correction_before_turn.get_or_insert(correction);
                assert!(
                    (correction - before).abs() < 1.0,
                    "turn or hold changed correction from {before}° to {correction}° at {t}s"
                );
            }
        }
    }
}
