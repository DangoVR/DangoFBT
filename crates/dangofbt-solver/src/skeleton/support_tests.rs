use dangofbt_domain::MonoTime;

use super::*;

fn now() -> PoseTime {
    PoseTime(MonoTime::from_elapsed(Duration::ZERO))
}

fn tracked_pose(height: f32, chest: f32, hip: f32, leg: [f32; 3]) -> SkeletonSolver {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.set_floor_level(Metres(0.0));
    solver.set_position(Bone::Head, Point::new(0.0, height, 0.0));
    let mut pitch = |bone, degrees: f32| {
        solver.set_rotation(
            bone,
            now(),
            Rotation::from_axis_angle(Vector::X, degrees.to_radians()),
        );
    };
    pitch(Bone::Head, chest);
    pitch(Bone::UpperChest, chest);
    pitch(Bone::Hip, hip);
    for chain in LEGS {
        for (bone, angle) in chain.into_iter().zip(leg) {
            pitch(bone, angle);
        }
    }
    solver
}

fn solve(solver: &mut SkeletonSolver) {
    solver.step(now(), Duration::from_millis(2));
}

fn sole(solver: &SkeletonSolver, foot: Bone) -> f32 {
    let geo = &solver.geometry[foot.index()];
    geo.collider
        .lowest_contact(&solver.latest()[foot.index()], geo.tail)
        .min_y
}

#[test]
fn game_support_keeps_idle_and_paused_feet_planted_on_the_measured_floor() {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.set_floor_level(Metres(-0.35));
    for paused in [false, true, true] {
        solver.set_paused(paused);
        solve(&mut solver);
        for support in solver.game_support() {
            assert!(support.foot > 0.99 && support.knee < 0.01);
        }
    }
}

#[test]
fn game_support_fades_for_a_lift_and_for_a_slide_but_not_a_pivot() {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solve(&mut solver);
    let standing = *solver.latest();
    let left = Bone::LeftFoot.index();
    let support = |height, speed, yaw| {
        let mut pose = standing;
        let foot = &mut pose[left];
        let lift = Vector::Y.scale(height);
        foot.head = foot.head + lift;
        foot.tail = foot.tail + lift;
        foot.angular_velocity = Vector::Y.scale(yaw);
        foot.linear_velocity =
            Vector::X.scale(speed) + foot.angular_velocity.cross(foot.tail - foot.head);
        let [left, right] = SkeletonSolver::new(pose).game_support();
        assert!(right.foot > 0.99);
        left.foot
    };
    assert!(support(0.0, 0.0, 4.0) > 0.99);
    let partial_lift = support(0.025, 0.0, 0.0);
    assert!((0.1..0.9).contains(&partial_lift));
    assert!(support(0.08, 0.0, 0.0) < 0.01);
    let partial_slide = support(0.0, 0.09, 0.0);
    assert!((0.1..0.9).contains(&partial_slide));
    assert!(support(0.0, 0.3, 0.0) < 0.01);
}

#[test]
fn game_support_keeps_planted_feet_through_head_bob_and_sway_until_a_slide() {
    let height = SkeletonProportions::DEFAULT.eye_height().0;
    let mut solver = tracked_pose(height, 0.0, 0.0, [0.0; 3]);
    solve(&mut solver);
    let standing = height - sole(&solver, Bone::LeftFoot);
    let dt = Duration::from_millis(10);
    for tick in 1..=200 {
        let wave = (tick as f32 * 0.52).sin();
        let (x, y) = match tick {
            1..=30 => (0.0, 0.0),
            31..=90 => (0.0, 0.005 + 0.003 * wave),
            91..=150 => (0.008 * wave, 0.0),
            _ => (0.002 * (tick - 150) as f32, 0.0),
        };
        solver.set_position(Bone::Head, Point::new(x, standing + y, 0.0));
        solver.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
        for support in solver.game_support() {
            if (31..=150).contains(&tick) {
                assert!(support.foot > 0.95, "tick {tick}: {support:?}");
            } else if tick >= 180 {
                assert!(support.foot < 0.05, "tick {tick}: {support:?}");
            }
        }
    }
}

#[test]
fn game_support_releases_a_raised_foot_and_returns_gradually_on_landing() {
    let height = SkeletonProportions::DEFAULT.eye_height().0;
    let mut solver = tracked_pose(height, 0.0, 0.0, [0.0; 3]);
    solve(&mut solver);
    let standing = height - sole(&solver, Bone::LeftFoot);
    let dt = Duration::from_millis(2);
    let mut previous = 0.0;
    for tick in 1..=140 {
        let y = if tick < 60 { standing + 0.08 } else { standing };
        solver.set_position(Bone::Head, Point::new(0.0, y, 0.0));
        solver.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
        let support = solver.game_support()[0].foot;
        if sole(&solver, Bone::LeftFoot) > 0.05 {
            assert!(support < 0.01, "tick {tick}: {support}");
        }
        if tick >= 60 {
            assert!(
                support <= previous + 0.05,
                "tick {tick}: {previous} -> {support}"
            );
        }
        previous = support;
    }
    assert!(previous > 0.99);
}

#[test]
fn game_support_counts_a_tracked_toe_beyond_the_sole() {
    let mut solver = tracked_pose(
        SkeletonProportions::DEFAULT_HEIGHT.0 + 0.03,
        0.0,
        0.0,
        [0.0; 3],
    );
    solver.set_rotation(
        Bone::LeftBigToe,
        now(),
        Rotation::from_axis_angle(Vector::X, -std::f32::consts::FRAC_PI_2),
    );
    solve(&mut solver);
    let [left, right] = solver.game_support();
    assert!(left.foot > 0.99 && right.foot < 0.5, "{left:?} {right:?}");
}

#[test]
fn game_support_distinguishes_kneeling_from_extended_heels_and_lying() {
    let mut kneeling = tracked_pose(0.82, 0.0, 0.0, [71.0, -88.0, -140.0]);
    solve(&mut kneeling);
    for support in kneeling.game_support() {
        assert!(support.knee > 0.9, "{support:?}");
    }
    let dt = Duration::from_millis(10);
    for tick in 1..=20 {
        kneeling.set_position(Bone::Head, Point::new(0.003 * tick as f32, 0.82, 0.0));
        kneeling.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
        for support in kneeling.game_support() {
            assert!(support.knee > 0.9, "sliding knee at {tick}: {support:?}");
        }
    }
    assert!(
        kneeling.latest()[Bone::LeftUpperLeg.index()]
            .linear_velocity
            .0[0]
            > 0.15
    );
    for mut solver in [
        tracked_pose(1.09, 0.0, 0.0, [66.0; 3]),
        tracked_pose(0.12, 90.0, 90.0, [135.0, 45.0, 0.0]),
    ] {
        solve(&mut solver);
        for support in solver.game_support() {
            assert!(support.foot < 0.01 && support.knee < 0.01, "{support:?}");
        }
    }
}

#[test]
fn landing_on_a_nearly_extended_leg_keeps_the_knee_continuous() {
    let height = SkeletonProportions::DEFAULT_HEIGHT.0;
    let mut solver = tracked_pose(height, -4.0, -1.0, [20.0, 19.0, 6.0]);
    solver.options.skating_correction = false;
    solver.options.knee_separation_deg = 2.0;
    let [thigh, shin, foot] = LEGS[1];
    for (bone, angles) in [
        (thigh, [-12.3_f32, 8.0, -2.9]),
        (shin, [-1.7, -0.8, -0.2]),
        (foot, [3.3, -1.7, -2.1]),
    ] {
        let [x, y, z] = angles.map(f32::to_radians);
        solver.set_rotation(bone, now(), Orientation::from_euler_yxz(x, y, z));
    }
    solve(&mut solver);
    let contact = height - sole(&solver, foot);
    let dt = Duration::from_millis(2);
    let mut previous = None::<Position>;
    for tick in 1..=100 {
        let y = contact + 0.001 - tick as f32 * 0.00005;
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        solver.set_position_at(Bone::Head, at, Point::new(0.0, y, 0.0));
        let knee = solver.step(at, dt)[thigh.index()].tail;
        if let Some(last) = previous {
            let travel = knee.distance(last);
            assert!(travel < 0.002, "tick {tick}: knee moved {travel} m");
        }
        previous = Some(knee);
    }
    assert!(sole(&solver, foot).abs() < 0.001);
}

#[test]
fn bowing_absorbs_common_floor_error_without_inventing_knee_flexion() {
    let bow = || tracked_pose(1.36, -50.0, -25.0, [0.0; 3]);
    let mut free = bow();
    free.options.floor_clip = false;
    solve(&mut free);
    let mut supported = bow();
    solve(&mut supported);
    let pose = supported.latest();
    assert_eq!(pose[Bone::Head.index()].head, Point::new(0.0, 1.36, 0.0));
    for [thigh, shin, foot] in LEGS {
        assert!(sole(&free, foot) < -0.01);
        assert!(sole(&supported, foot).abs() < 0.001);
        let flex = pose[thigh.index()]
            .rotation
            .angle_between(pose[shin.index()].rotation);
        assert!(flex.to_degrees() < 2.0, "{thigh:?} flexion {flex} rad");
    }

    let mut raised = bow();
    raised.set_rotation(
        Bone::RightUpperLeg,
        now(),
        Rotation::from_axis_angle(Vector::X, 0.9),
    );
    let mut anchored = bow();
    anchored.set_position(Bone::LeftFoot, Point::new(-0.115, 0.07, 0.45));
    let mut suppressed = bow();
    suppressed.set_leg_tweaks_suppressed(true);
    for mut solver in [raised, anchored, suppressed] {
        let mut reference = solver.clone();
        reference.options.floor_clip = false;
        solve(&mut reference);
        solve(&mut solver);
        assert_eq!(
            solver.latest()[Bone::Hip.index()].tail,
            reference.latest()[Bone::Hip.index()].tail
        );
    }
}

#[test]
fn a_real_squat_keeps_hips_low_and_both_soles_on_the_floor() {
    let mut solver = tracked_pose(1.08, -30.0, -15.0, [75.0, -40.0, 0.0]);
    let mut free = solver.clone();
    free.options.floor_clip = false;
    solve(&mut free);
    solve(&mut solver);
    let pose = solver.latest();
    assert_eq!(
        pose[Bone::Hip.index()].tail,
        free.latest()[Bone::Hip.index()].tail
    );
    for [thigh, shin, foot] in LEGS {
        assert!(sole(&free, foot) < -0.01);
        assert!(sole(&solver, foot).abs() < 0.001);
        assert!(
            pose[thigh.index()]
                .rotation
                .angle_between(pose[shin.index()].rotation)
                .to_degrees()
                > 110.0
        );
    }
}

#[test]
fn sitting_on_heels_keeps_knees_above_ground_and_feet_under_hips() {
    for mode in [
        JointConstraintMode::Classic,
        JointConstraintMode::Anatomical,
    ] {
        let mut solver = tracked_pose(0.82, 0.0, 0.0, [71.0, -88.0, -140.0]);
        solver.options.constraint_mode = mode;
        solve(&mut solver);
        for [thigh, shin, foot] in LEGS {
            let hip = solver.latest()[thigh.index()].head;
            let knee = solver.latest()[thigh.index()].tail;
            let ankle = solver.latest()[shin.index()].tail;
            assert!(knee.0[1] > 0.06, "{mode:?} knee {knee:?}");
            assert!((hip - knee).0[1].abs() < 0.10);
            assert!((hip - ankle).project_xz().length() < 0.08);
            assert!(
                sole(&solver, foot) >= -0.001,
                "{mode:?} sole {}",
                sole(&solver, foot)
            );
        }
    }
}

fn kneeling_pose(height: f32, leg: [f32; 3]) -> SkeletonSolver {
    let mut solver = tracked_pose(height, 0.0, 0.0, leg);
    solver.set_proportions(SkeletonProportions {
        neck: 0.089711644,
        upper_chest: 0.135302,
        lower_chest: 0.135302,
        upper_waist: 0.085,
        lower_waist: 0.085,
        hip: 0.04,
        hips_width: 0.216,
        upper_leg: 0.393,
        lower_leg: 0.404,
        foot_distance: 0.068,
        foot_length: 0.185,
        foot_shift: -0.043,
        ..SkeletonProportions::DEFAULT
    });
    solver.options.knee_separation_deg = 2.0;
    solver
}

fn hold_pose(solver: &mut SkeletonSolver, ticks: std::ops::Range<u32>) {
    let dt = Duration::from_millis(10);
    for tick in ticks {
        solver.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
    }
}

#[test]
fn raised_knees_compress_on_descent_without_pinning_the_ankles_or_pelvis() {
    let mut solver = kneeling_pose(1.35, [12.0, -102.0, -120.0]);
    hold_pose(&mut solver, 0..40);
    solver.set_position(Bone::Head, Point::new(0.0, 1.38, 0.0));
    hold_pose(&mut solver, 40..100);
    let high = LEGS.map(|[thigh, shin, _]| {
        (
            solver.latest()[thigh.index()].tail,
            solver.latest()[shin.index()].tail,
        )
    });
    let mut free = solver.clone();
    free.options.floor_clip = false;
    let dt = Duration::from_millis(10);
    for tick in 100..=180 {
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        let t = ((tick - 100) as f32 / 60.0).min(1.0);
        for rig in [&mut solver, &mut free] {
            rig.set_position(Bone::Head, Point::new(0.12 * t, 1.38 - 0.152 * t, 0.0));
            for [thigh, shin, _] in LEGS {
                for (bone, pitch) in [(thigh, 12.0 + 31.0 * t), (shin, -102.0 + 10.0 * t)] {
                    rig.set_rotation(
                        bone,
                        at,
                        Rotation::from_axis_angle(Vector::X, pitch.to_radians()),
                    );
                }
            }
            rig.step(at, dt);
        }
    }
    for bone in [Bone::Head, Bone::Hip] {
        assert_eq!(
            solver.latest()[bone.index()].head,
            free.latest()[bone.index()].head
        );
    }
    for (([thigh, shin, _], support), (rest, heel)) in
        LEGS.into_iter().zip(solver.game_support()).zip(high)
    {
        let knee = solver.latest()[thigh.index()].tail;
        let raw = free.latest()[thigh.index()].tail;
        let drop = rest.0[1] - knee.0[1];
        assert!((0.008..0.030).contains(&drop), "drop {drop}");
        assert!(knee.0[1] - raw.0[1] > 0.023);
        assert!((knee.0[0] - raw.0[0]).abs() < 0.002);
        let ankle = solver.latest()[shin.index()].tail;
        assert!(ankle.0[0] - heel.0[0] > 0.10);
        assert!((knee.distance(ankle) - solver.geometry[shin.index()].length.0).abs() < 1e-5);
        assert!(support.knee > 0.95 && support.foot < 0.01, "{support:?}");
    }
    for tick in 181..=250 {
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        let t = ((tick - 180) as f32 / 50.0).min(1.0);
        solver.set_position(Bone::Head, Point::new(0.12, 1.228 - 0.109 * t, 0.0));
        for [thigh, _, _] in LEGS {
            let pitch = (43.0 + 20.0 * t).to_radians();
            solver.set_rotation(thigh, at, Rotation::from_axis_angle(Vector::X, pitch));
        }
        solver.step(at, dt);
    }
    for ([thigh, _, _], support) in LEGS.into_iter().zip(solver.game_support()) {
        let upper = &solver.latest()[thigh.index()];
        assert!((upper.head - upper.tail).0[1] < 0.5 * upper.length.0);
        assert!(support.knee > 0.95 && support.foot < 0.01, "{support:?}");
    }

    // Push through 8–11 cm of raw compression with a small side-to-side difference.
    let mut last = LEGS.map(|[thigh, _, _]| solver.latest()[thigh.index()].tail.0[1]);
    for tick in 251..=311 {
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        let descent = (tick - 250) as f32 * 0.001;
        solver.set_position(Bone::Head, Point::new(0.12, 1.119 - descent, 0.0));
        let pitch = (63.0 + 16.0 * descent).to_radians();
        solver.set_rotation(
            Bone::RightUpperLeg,
            at,
            Rotation::from_axis_angle(Vector::X, pitch),
        );
        solver.step(at, dt);
        let knees = LEGS.map(|[thigh, _, _]| solver.latest()[thigh.index()].tail.0[1]);
        for (prev, next) in last.into_iter().zip(knees) {
            assert!((prev - next).abs() < 0.0015, "{tick}: {prev} to {next}");
        }
        assert!((knees[0] - knees[1]).abs() < 0.008, "{tick}: {knees:?}");
        assert!(solver.game_support().iter().all(|s| s.knee > 0.95));
        last = knees;
    }
}

#[test]
fn raised_knees_do_not_force_almost_vertical_thighs_outward() {
    let mut solver = kneeling_pose(1.38, [3.0, -106.0, -120.0]);
    hold_pose(&mut solver, 0..40);
    assert!(solver.game_support().iter().all(|s| s.knee > 0.95));
    let high = LEGS.map(|[thigh, _, _]| solver.latest()[thigh.index()].tail);
    solver.set_position(Bone::Head, Point::new(0.0, 1.33, 0.0));
    hold_pose(&mut solver, 40..80);
    for ([thigh, _, _], rest) in LEGS.into_iter().zip(high) {
        let knee = solver.latest()[thigh.index()].tail;
        assert!((knee - rest).project_xz().length() < 0.001);
    }
}

#[test]
fn raised_knees_require_a_stable_bilateral_high_kneel() {
    let mut one = kneeling_pose(1.38, [12.0, -102.0, -120.0]);
    one.set_rotation(Bone::RightLowerLeg, now(), Rotation::IDENTITY);
    for mut solver in [
        one,
        kneeling_pose(1.20, [60.0, -94.0, -120.0]),
        kneeling_pose(1.38, [60.0, -40.0, 0.0]),
        tracked_pose(1.38, 90.0, 90.0, [12.0, -102.0, -120.0]),
    ] {
        hold_pose(&mut solver, 0..40);
        assert!(solver.game_support().iter().all(|s| s.knee == 0.0));
    }
    let mut moving = kneeling_pose(1.46, [12.0, -102.0, -120.0]);
    for tick in 0..40 {
        moving.set_position(Bone::Head, Point::new(0.0, 1.46 - tick as f32 * 0.003, 0.0));
        hold_pose(&mut moving, tick..tick + 1);
        assert!(moving.game_support().iter().all(|s| s.knee == 0.0));
    }
}

#[test]
fn raised_knees_ignore_a_spike_then_release_and_reacquire_at_a_new_height() {
    let mut solver = kneeling_pose(1.38, [12.0, -102.0, -120.0]);
    hold_pose(&mut solver, 0..40);
    let (plane, _) = solver.localizer.raised_knees().unwrap();
    solver.set_position(Bone::Head, Point::new(0.0, 1.55, 0.0));
    hold_pose(&mut solver, 40..41);
    solver.set_position(Bone::Head, Point::new(0.0, 1.38, 0.0));
    hold_pose(&mut solver, 41..60);
    assert_eq!(solver.localizer.raised_knees().unwrap().0, plane);
    for chain in LEGS {
        for bone in chain {
            solver.set_rotation(
                bone,
                PoseTime(MonoTime::from_elapsed(Duration::from_millis(600))),
                Rotation::IDENTITY,
            );
        }
    }
    solver.set_position(Bone::Head, Point::new(0.0, 1.60, 0.0));
    hold_pose(&mut solver, 60..100);
    assert!(solver.localizer.raised_knees().is_none());
    for [thigh, shin, _] in LEGS {
        for (bone, pitch) in [(thigh, 12.0_f32), (shin, -102.0)] {
            let at = PoseTime(MonoTime::from_elapsed(Duration::from_secs(1)));
            solver.set_rotation(
                bone,
                at,
                Rotation::from_axis_angle(Vector::X, pitch.to_radians()),
            );
        }
    }
    solver.set_position(Bone::Head, Point::new(0.0, 1.28, 0.0));
    hold_pose(&mut solver, 100..170);
    let (lower, _) = solver.localizer.raised_knees().unwrap();
    assert!((plane - lower - 0.10).abs() < 0.015);
    assert!(solver.game_support().iter().all(|s| s.knee > 0.9));
}

#[test]
fn raised_knees_do_not_survive_a_tracking_break_or_override_direct_targets() {
    let mut loaded = kneeling_pose(1.38, [12.0, -102.0, -120.0]);
    hold_pose(&mut loaded, 0..40);
    assert!(loaded.game_support().iter().all(|s| s.knee > 0.95));
    let interruptions: [fn(&mut SkeletonSolver); 6] = [
        SkeletonSolver::reset_filters,
        |s| s.set_leg_tweaks_suppressed(true),
        |s| s.options.floor_clip = false,
        |s| s.clear_input(Bone::LeftLowerLeg),
        |s| s.set_position(Bone::LeftFoot, Point::new(-0.13, 0.46, 0.29)),
        |s| s.set_floor_level(Metres(0.02)),
    ];
    for interrupt in interruptions {
        let mut solver = loaded.clone();
        interrupt(&mut solver);
        hold_pose(&mut solver, 40..41);
        assert!(solver.game_support().iter().all(|s| s.knee == 0.0));
    }
    let mut mocap = loaded.clone();
    mocap.options.mocap_mode = true;
    mocap.clear_position(Bone::Head);
    hold_pose(&mut mocap, 40..60);
    mocap.set_position(Bone::Head, Point::new(0.0, 1.38, 0.0));
    hold_pose(&mut mocap, 60..61);
    assert!(mocap.game_support().iter().all(|s| s.knee == 0.0));
    loaded.step(
        PoseTime(MonoTime::from_elapsed(Duration::from_secs(1))),
        Duration::from_millis(600),
    );
    assert!(loaded.game_support().iter().all(|s| s.knee == 0.0));
}

#[test]
fn resting_on_the_knees_does_not_snap_to_a_fixed_ankle_after_skate_warmup() {
    let dt = Duration::from_millis(10);
    for (height, pitch) in [(1.019, 20.0), (0.816, 50.0), (0.816, 65.0)] {
        let mut solver = kneeling_pose(height, [pitch, -88.0, -90.0]);
        let first = solver.step(now(), dt);
        let knees = LEGS.map(|[thigh, _, _]| first[thigh.index()].tail);
        for tick in 1..=25 {
            solver.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
            for ([thigh, _, foot], rest) in LEGS.into_iter().zip(knees) {
                let knee = solver.latest()[thigh.index()].tail;
                assert!(
                    knee.distance(rest) < 0.001,
                    "{pitch}° tick {tick}: {knee:?}"
                );
                assert!(knee.0[1] > 0.06);
                assert!(sole(&solver, foot) >= -0.001);
            }
        }
    }
}

#[test]
fn raising_the_heels_keeps_both_supported_knees_above_the_floor() {
    let dt = Duration::from_millis(10);
    for height in [0.72, 0.76, 0.816] {
        for foot_pitch in [-95.0, -140.0, -155.0] {
            let mut solver = kneeling_pose(height, [46.0, -94.0, foot_pitch]);
            solver.options.adaptive_smoothing = false;
            solver.options.prediction_strength = 0.0;
            solve(&mut solver);
            let mut knees = LEGS.map(|[thigh, _, _]| solver.latest()[thigh.index()].tail);
            for tick in 1..=32 {
                let at = PoseTime(MonoTime::from_elapsed(dt * tick));
                let pitch = -110.0 + (tick as f32 - 16.0).abs();
                for [_, shin, _] in LEGS {
                    solver.set_rotation(
                        shin,
                        at,
                        Rotation::from_axis_angle(Vector::X, pitch.to_radians()),
                    );
                }
                solver.step(at, dt);
                for ([thigh, shin, foot], prev) in LEGS.into_iter().zip(&mut knees) {
                    let upper = &solver.latest()[thigh.index()];
                    let lower = &solver.latest()[shin.index()];
                    let knee = upper.tail;
                    assert!(
                        knee.0[1] > 0.07,
                        "{height} m {pitch}° {foot_pitch}°: {knee:?}"
                    );
                    assert!(knee.distance(*prev) < 0.005, "{prev:?} to {knee:?}");
                    let drop = upper.head.0[1] - knee.0[1];
                    assert!(
                        drop < (knee - upper.head).project_xz().length(),
                        "{upper:?}"
                    );
                    let flexion = upper.rotation.angle_between(lower.rotation).to_degrees();
                    assert!(flexion <= 172.01, "{flexion}°");
                    if foot_pitch <= -140.0 {
                        assert!(sole(&solver, foot) >= -0.001);
                    }
                    *prev = knee;
                }
            }
        }
    }
}

#[test]
fn settling_onto_the_heels_keeps_the_pelvis_and_knee_support_steady() {
    let dt = Duration::from_millis(10);
    let mut solver = kneeling_pose(0.785, [69.0, -94.0, -155.0]);
    let mut previous = None::<Position>;
    for tick in 0..=80 {
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        let pitch = 69.0 - 0.01 * (tick as f32 * 0.3).sin();
        for [thigh, _, _] in LEGS {
            solver.set_rotation(
                thigh,
                at,
                Rotation::from_axis_angle(Vector::X, pitch.to_radians()),
            );
        }
        solver.step(at, dt);
        let pelvis = solver.latest()[Bone::Hip.index()].tail;
        if let Some(last) = previous {
            assert!(
                pelvis.distance(last) < 0.0005,
                "tick {tick}: {last:?} to {pelvis:?}"
            );
        }
        for support in solver.game_support() {
            assert!(support.knee > 0.95, "tick {tick}: {support:?}");
        }
        previous = Some(pelvis);
    }
}

#[test]
fn folded_knees_lower_a_hovering_pelvis_only_near_the_floor() {
    let kneel = |height| tracked_pose(height, -20.0, -20.0, [71.0, -88.0, -140.0]);
    let mut free = kneel(0.89);
    free.options.floor_clip = false;
    solve(&mut free);
    let mut supported = kneel(0.89);
    solve(&mut supported);
    let hip = Bone::Hip.index();
    let drop = free.latest()[hip].tail.0[1] - supported.latest()[hip].tail.0[1];
    assert!((0.005..=0.03).contains(&drop), "pelvis drop {drop} m");
    for [thigh, _, foot] in LEGS {
        assert!(supported.latest()[thigh.index()].tail.0[1] >= 0.08);
        assert!(sole(&supported, foot) >= -0.001);
    }
    let mut elevated = kneel(1.25);
    solve(&mut elevated);
    let shift = elevated.latest()[hip].tail.0[1] - free.latest()[hip].tail.0[1];
    assert!((shift - (1.25 - 0.89)).abs() < 1e-5);
}

#[test]
fn sitting_cross_legged_keeps_the_knees_out_and_ankles_crossed() {
    let mut solver = tracked_pose(0.78, 0.0, 0.0, [0.0; 3]);
    let pitch = |degrees: f32| LocalRotation::from_axis_angle(Vector::X, degrees.to_radians());
    for ([thigh, shin, foot], side) in LEGS.into_iter().zip([1.0, -1.0]) {
        let upper = Orientation::from_axis_angle(Vector::Y, side * 0.65)
            * pitch(80.0)
            * LocalRotation::from_axis_angle(Vector::Y, side * 1.2);
        let lower = upper
            * pitch(-130.0)
            * LocalRotation::from_axis_angle(Vector::Y, side * 30.0_f32.to_radians());
        solver.set_rotation(thigh, now(), upper);
        solver.set_rotation(shin, now(), lower);
        solver.set_rotation(foot, now(), lower * pitch(-15.0));
    }
    let mut measured = solver.clone();
    measured.options.upper_legs_twist = 0.0;
    solve(&mut measured);
    solve(&mut solver);
    for ([thigh, shin, foot], side) in LEGS.into_iter().zip([1.0, -1.0]) {
        let upper = solver.latest()[thigh.index()];
        let ankle = solver.latest()[shin.index()].tail;
        assert!(
            side * upper.tail.0[0] < -0.3 && upper.tail.0[1] > 0.055,
            "{upper:?}"
        );
        assert!(side * ankle.0[0] > 0.0, "ankle {ankle:?}");
        assert!(
            sole(&solver, foot) >= -0.001,
            "sole {}",
            sole(&solver, foot)
        );
        let twist = upper
            .output_orientation
            .angle_between(measured.latest()[thigh.index()].output_orientation);
        assert!(
            twist.to_degrees() < 8.0,
            "transferred shin twist {twist} rad"
        );
    }
}

#[test]
fn game_support_stays_steady_under_hmd_step_updates_without_skating_lock() {
    let dir_rot = |d: [f32; 3]| {
        Rotation::<BoneSpace, WorldSpace>::from_two_vectors(
            Vector::new(0.0, -1.0, 0.0),
            Vector::new(d[0], d[1], d[2]).normalize_or_zero(),
        )
    };
    let dt = Duration::from_millis(2);
    for skating in [false, true] {
        // W-sit releases skating locks via folded_leg_weight; standing with skating disabled
        // also clears locks. Both must keep the 32 ms contact window active so 90 Hz HMD
        // updates do not cause single-frame foot-support drops.
        let mut solver = tracked_pose(0.94, 0.0, 0.0, [0.0; 3]);
        solver.options.skating_correction = skating;
        let mut last_head = Point::new(0.0, 0.94, 0.0);
        let mut prev_foot = None::<f32>;
        for step in 0..400_u64 {
            let at = PoseTime(MonoTime::from_elapsed(Duration::from_millis(
                1000 + step * 2,
            )));
            let t = step as f32 * 0.002;
            if step % 6 == 0 {
                last_head = Point::new(
                    (t * 7.0).sin() * 0.008,
                    0.94 + (t * 3.1).cos() * 0.006,
                    (t * 5.3).sin() * 0.008,
                );
            }
            solver.set_position(Bone::Head, last_head);
            solver.set_rotation(Bone::LeftUpperLeg, at, dir_rot([-0.08, -0.40, -0.91]));
            solver.set_rotation(Bone::RightUpperLeg, at, dir_rot([0.08, -0.40, -0.91]));
            solver.set_rotation(Bone::LeftLowerLeg, at, dir_rot([-0.40, 0.0, 0.92]));
            solver.set_rotation(Bone::RightLowerLeg, at, dir_rot([0.40, 0.0, 0.92]));
            solver.step(at, dt);
            let foot = solver.game_support()[0].foot;
            if step >= 150 {
                if let Some(prev) = prev_foot {
                    assert!(
                        (foot - prev).abs() < 0.06,
                        "skating={skating} step={step}: foot support jumped {prev} -> {foot}"
                    );
                }
                prev_foot = Some(foot);
            }
        }
    }
}

#[test]
fn hugging_knees_releases_skating_and_keeps_legs_uncrossed_under_floor_clip() {
    let dir_rot = |d: [f32; 3]| {
        Rotation::<BoneSpace, WorldSpace>::from_two_vectors(
            Vector::new(0.0, -1.0, 0.0),
            Vector::new(d[0], d[1], d[2]).normalize_or_zero(),
        )
    };
    let dt = Duration::from_millis(2);
    let mut solver = tracked_pose(0.85, 0.0, 0.0, [0.0; 3]);
    solver.options.floor_clip = true;
    solver.options.skating_correction = true;
    let mut prev_lk = None::<Position>;
    for step in 0..350_u64 {
        let at = PoseTime(MonoTime::from_elapsed(Duration::from_millis(
            1000 + step * 2,
        )));
        let t = step as f32 * 0.002;
        solver.set_position(
            Bone::Head,
            Point::new(
                (t * 7.0).sin() * 0.010,
                0.85 + (t * 3.1).cos() * 0.008,
                (t * 5.3).sin() * 0.010,
            ),
        );
        solver.set_rotation(Bone::LeftUpperLeg, at, dir_rot([0.08, 0.72, -0.69]));
        solver.set_rotation(Bone::RightUpperLeg, at, dir_rot([-0.08, 0.72, -0.69]));
        solver.set_rotation(Bone::LeftLowerLeg, at, dir_rot([0.04, -0.88, 0.47]));
        solver.set_rotation(Bone::RightLowerLeg, at, dir_rot([-0.04, -0.88, 0.47]));
        solver.step(at, dt);
        let bones = solver.latest();
        let lk = bones[Bone::LeftUpperLeg.index()].tail;
        let rk = bones[Bone::RightUpperLeg.index()].tail;
        assert!(
            rk.0[0] - lk.0[0] > 0.10,
            "step {step}: knees crossed lk={lk:?} rk={rk:?}"
        );
        if let Some(prev) = prev_lk
            && step >= 50
        {
            assert!(
                lk.distance(prev) < 0.005,
                "step {step}: knee jumped {:.1} mm",
                lk.distance(prev) * 1000.0
            );
        }
        for support in solver.game_support() {
            assert!(support.foot < 0.01, "step {step}: unexpected {support:?}");
        }
        prev_lk = Some(lk);
    }

    // Sitting low with knees close together and heels slightly wider than the hips must lift
    // feet in the leg's vertical plane instead of crossing knees or ankles via 2-bone IK.
    for height in [0.78_f32, 0.76, 0.74] {
        let mut low = tracked_pose(height, 0.0, 0.0, [0.0; 3]);
        low.options.floor_clip = true;
        low.options.skating_correction = true;
        low.set_rotation(Bone::LeftUpperLeg, now(), dir_rot([0.16, 0.45, -0.88]));
        low.set_rotation(Bone::RightUpperLeg, now(), dir_rot([-0.16, 0.45, -0.88]));
        low.set_rotation(Bone::LeftLowerLeg, now(), dir_rot([-0.25, -0.76, 0.60]));
        low.set_rotation(Bone::RightLowerLeg, now(), dir_rot([0.25, -0.76, 0.60]));
        solve(&mut low);
        let bones = low.latest();
        let lk = bones[Bone::LeftUpperLeg.index()].tail;
        let rk = bones[Bone::RightUpperLeg.index()].tail;
        let la = bones[Bone::LeftLowerLeg.index()].tail;
        let ra = bones[Bone::RightLowerLeg.index()].tail;
        assert!(
            rk.0[0] - lk.0[0] > 0.08,
            "height {height}: knees crossed lk={lk:?} rk={rk:?}"
        );
        assert!(
            la.0[0] < 0.0 && ra.0[0] > 0.0,
            "height {height}: ankles crossed la={la:?} ra={ra:?}"
        );
    }
}

#[test]
fn floor_knee_game_support_smooths_contact_jitter_without_single_frame_jumps() {
    // Knee crossing the 20..43 mm contact band during upright kneeling must load, smooth
    // contact ripple, preserve support across pause/resume, and clear immediately on mocap switch.
    let dt = Duration::from_millis(10);
    let mut solver = kneeling_pose(1.03, [0.0, -90.0, -90.0]);
    hold_pose(&mut solver, 0..20);
    let loaded = solver.game_support()[0].knee;
    assert!(
        loaded > 0.9,
        "expected floor knee to load fully, got {loaded:.3}"
    );
    let mut prev = loaded;
    let mut min_k = loaded;
    let mut max_k = loaded;
    for tick in 20..80_u32 {
        let at = PoseTime(MonoTime::from_elapsed(dt * tick));
        // 3.5 cm vertical ripple across the knee contact band (alternating every 20 ms).
        let ripple = if (tick / 2) % 2 == 0 { 0.035 } else { 0.0 };
        solver.set_position(Bone::Head, Point::new(0.0, 1.03 + ripple, 0.0));
        solver.step(at, dt);
        let next = solver.game_support()[0].knee;
        assert!(
            (next - prev).abs() <= 0.16,
            "tick {tick}: raw game_support.knee jumped {:.3} -> {:.3}",
            prev,
            next
        );
        min_k = min_k.min(next);
        max_k = max_k.max(next);
        prev = next;
    }
    assert!(
        max_k - min_k > 0.05 && max_k > 0.5,
        "expected active load/unload modulation, got range {min_k:.3}..{max_k:.3}"
    );

    // Pause and resume at an intermediate knee height (25 mm) must stay continuous on first frame.
    solver.set_position(Bone::Head, Point::new(0.0, 1.055, 0.0));
    for tick in 80..95_u32 {
        solver.step(PoseTime(MonoTime::from_elapsed(dt * tick)), dt);
    }
    let before_pause = solver.game_support()[0].knee;
    solver.set_paused(true);
    solver.step(PoseTime(MonoTime::from_elapsed(dt * 95)), dt);
    let while_paused = solver.game_support()[0].knee;
    solver.set_paused(false);
    solver.step(PoseTime(MonoTime::from_elapsed(dt * 96)), dt);
    let first_resumed = solver.game_support()[0].knee;
    assert!(
        (while_paused - before_pause).abs() < 1e-4,
        "pause jumped knee support {before_pause:.3} -> {while_paused:.3}"
    );
    assert!(
        (first_resumed - before_pause).abs() < 0.12,
        "resume first frame jumped knee support {before_pause:.3} -> {first_resumed:.3}"
    );
}

#[test]
fn fit_spine_enters_floor_contact_smoothly_without_v_corner() {
    let mut base = tracked_pose(1.50, -35.0, -15.0, [0.0; 3]);
    base.options.skating_correction = false;
    base.options.floor_clip = false;
    solve(&mut base);
    let contact_y = 1.50 - sole(&base, Bone::LeftFoot);

    // Sweep head height smoothly across `sole == 0` in 0.2 mm steps and confirm `fit_spine`
    // does not produce a sharp horizontal pelvis V-corner at first contact.
    let mut prev_hip = None::<Position>;
    let mut prev_delta = None::<f32>;
    for step in 0..=40_i32 {
        let y = contact_y + 0.002 - step as f32 * 0.0002;
        let mut s = tracked_pose(y, -35.0, -15.0, [0.0; 3]);
        s.options.skating_correction = false;
        solve(&mut s);
        let hip = s.latest()[Bone::Hip.index()].tail;
        if let Some(prev) = prev_hip {
            let delta = hip.distance(prev);
            if let Some(last_delta) = prev_delta {
                assert!(
                    (delta - last_delta).abs() < 0.0005,
                    "step {step}: hip step slope jumped {:.5} -> {:.5} m across sole == 0",
                    last_delta,
                    delta
                );
            }
            prev_delta = Some(delta);
        }
        prev_hip = Some(hip);
    }
}
