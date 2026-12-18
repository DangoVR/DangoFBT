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
