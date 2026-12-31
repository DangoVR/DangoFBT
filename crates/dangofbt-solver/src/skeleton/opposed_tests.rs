use dangofbt_domain::MonoTime;

use super::*;

#[test]
fn floor_lift_keeps_both_knees_stable_as_the_head_drops_past_hip_height() {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.set_floor_level(Metres(0.0));
    solver.options.floor_clip = true;
    solver.options.adaptive_smoothing = false;
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let dt = Duration::from_millis(2);
    let mut previous: Option<[Position; 4]> = None;
    for frame in 0..=1200 {
        let at = PoseTime(MonoTime::from_elapsed(dt * frame));
        let y = 0.50 + (frame as f32 - 600.0).abs() * 0.002;
        solver.set_position(Bone::Head, Point::new(0.0, y, 0.0));
        for bone in [
            Bone::Head,
            Bone::UpperChest,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ] {
            solver.set_rotation(bone, at, Orientation::IDENTITY);
        }
        let pose = solver.step(at, dt);
        let current = [
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ]
        .map(|b| pose[b.index()].tail);
        if let Some(last) = previous {
            for (a, b) in last.into_iter().zip(current) {
                assert!(a.distance(b) < 0.025, "frame {frame}: {a:?} to {b:?}");
            }
        }
        for ankle in [current[1], current[3]] {
            assert!(ankle.0[1] >= 0.0, "frame {frame}: {ankle:?}");
        }
        previous = Some(current);
    }
}

#[test]
fn neck_and_upper_chest_stay_continuous_as_tracked_head_passes_opposition() {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.enforce_constraints = true;
    solver.options.adaptive_smoothing = false;
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    solver.set_position(Bone::Head, Point::new(0.0, 0.82, 0.0));

    let dt = Duration::from_millis(10);
    let pitch = |degrees: f32| Orientation::from_axis_angle(Vector::X, degrees.to_radians());
    let chest = pitch(90.0);
    let bones = [Bone::Neck, Bone::UpperChest];
    let mut previous: Option<[Orientation; 2]> = None;
    for frame in 0..=180 {
        let at = PoseTime(MonoTime::from_elapsed(dt * frame));
        let head = pitch(-45.0 - 0.5 * frame as f32);
        solver.set_rotation(Bone::Head, at, head);
        solver.set_rotation(Bone::UpperChest, at, chest);
        let pose = solver.step(at, dt);

        let error = pose[Bone::Head.index()].rotation.angle_between(head);
        assert!(
            error.to_degrees() < 0.1,
            "frame {frame}: head error {error} rad"
        );
        let current = bones.map(|bone| pose[bone.index()].rotation);
        if let Some(last) = previous {
            for (i, bone) in bones.iter().enumerate() {
                let jump = current[i].angle_between(last[i]).to_degrees();
                assert!(jump < 5.0, "frame {frame}: {bone:?} jumped {jump} degrees");
            }
        }
        previous = Some(current);
    }
}
