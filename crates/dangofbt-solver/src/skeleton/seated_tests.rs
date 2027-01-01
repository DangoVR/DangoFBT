use dangofbt_domain::MonoTime;

use super::*;

const DT: Duration = Duration::from_millis(10);
const UPRIGHT: u32 = 120;
const SETTLED: u32 = UPRIGHT + 40;
const EXTENDED: [f32; 2] = [8.0, 5.0];

fn solver() -> SkeletonSolver {
    let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    s.set_proportions(SkeletonProportions {
        foot_shift: 0.0,
        ..SkeletonProportions::DEFAULT
    });
    s.set_floor_level(Metres(0.0));
    s.options.adaptive_smoothing = false;
    s.options.smoothing_strength = 0.0;
    s.options.prediction_strength = 0.0;
    s
}

fn pitch(degrees: f32) -> Orientation {
    Orientation::from_axis_angle(Vector::X, degrees.to_radians())
}

fn observe(s: &mut SkeletonSolver, frame: u32, elevations: [[f32; 2]; 2]) -> PoseTime {
    let at = PoseTime(MonoTime::from_elapsed(DT * frame));
    let t = frame.min(UPRIGHT) as f32 / UPRIGHT as f32;
    let chest = pitch(60.0 - 52.0 * t);
    s.set_position(Bone::Head, Point::new(0.0, 0.82 + 0.26 * t, 0.4 - 0.36 * t));
    s.set_rotation(Bone::Head, at, chest);
    s.set_rotation(Bone::UpperChest, at, chest);
    s.set_rotation(Bone::Hip, at, pitch(74.0 - 34.0 * t));
    for ([thigh, shin, _], [upper, lower]) in LEGS.into_iter().zip(elevations) {
        s.set_rotation(thigh, at, pitch(90.0 + upper));
        s.set_rotation(shin, at, pitch(90.0 + lower));
    }
    at
}

#[test]
fn sitting_up_limits_ankle_rise_without_buckling_the_knees() {
    let mut s = solver();
    let mut previous_hip: Option<Position> = None;
    let mut initial_rise = 0.0;
    for frame in 0..=UPRIGHT {
        let drift = 3.0 * frame as f32 / UPRIGHT as f32;
        let at = observe(&mut s, frame, [[5.0 + drift, 2.0 + drift]; 2]);
        let pose = s.step(at, DT);
        let hip = pose[Bone::Hip.index()].tail;
        if let Some(previous) = previous_hip {
            let jump = hip.distance(previous);
            assert!(jump < 0.015, "frame {frame}: hip jumped {jump} m");
        }
        previous_hip = Some(hip);
        let mut rise = 0.0;
        for [thigh, shin, _] in LEGS {
            let root = pose[thigh.index()].head;
            let ankle = pose[shin.index()].tail;
            let span = root.distance(ankle);
            let length = pose[thigh.index()].length.0 + pose[shin.index()].length.0;
            assert!(length - span < 0.002, "frame {frame}: {shin:?} span {span}");
            rise += 0.5 * (ankle - root).0[1];
        }
        if frame == 0 {
            initial_rise = rise;
        } else if frame == UPRIGHT {
            assert!(
                rise.abs() < 0.06 && (rise - initial_rise).abs() < 0.025,
                "ankle rise {initial_rise} -> {rise} m"
            );
            for (bone, degrees) in [(Bone::UpperChest, 8.0), (Bone::Hip, 40.0)] {
                let error = pose[bone.index()].rotation.angle_between(pitch(degrees));
                assert!(error.to_degrees() < 10.0, "{bone:?} error {error} rad");
            }
        }
    }
}

#[test]
fn seated_knee_relief_reduces_sideways_bow_without_moving_the_ankle_sideways() {
    let mut s = solver();
    let at = observe(&mut s, UPRIGHT, [EXTENDED; 2]);
    let roll = |degrees: f32| LocalRotation::from_axis_angle(Vector::Z, degrees.to_radians());
    s.set_rotation(Bone::LeftUpperLeg, at, pitch(98.0) * roll(-7.0));
    s.set_rotation(Bone::LeftLowerLeg, at, pitch(95.0) * roll(7.0));
    let pose = s.step(at, DT);
    let thigh = pose[Bone::LeftUpperLeg.index()];
    let ankle = pose[Bone::LeftLowerLeg.index()].tail;
    let bow = (thigh.tail - thigh.head).0[0].abs();
    assert!(bow < 0.043, "knee offset {bow} m");
    assert!((ankle - thigh.head).0[0].abs() < 0.01);
}

#[test]
fn retracting_the_shins_does_not_pull_the_pelvis_back() {
    let hip_at = |shin| {
        let mut s = solver();
        let at = observe(&mut s, UPRIGHT, [[8.0, shin]; 2]);
        s.step(at, DT)[Bone::Hip.index()].tail
    };
    let extended = hip_at(5.0);
    for shin in [-20.0, -45.0, -90.0] {
        assert!(extended.distance(hip_at(shin)) < 0.01, "shin {shin}°");
    }
}

#[test]
fn seated_leg_lifts_through_horizontal_keep_the_pelvis_steady() {
    for both in [false, true] {
        let mut s = solver();
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        let mut frame = UPRIGHT;
        let mut move_and_hold = |from: f32, to: f32| {
            let mut ankle_y = 0.0;
            for i in 0..=160 {
                let angle = from + (to - from) * (i.min(120) as f32 / 120.0);
                let lifted = [angle, angle - 3.0];
                let other = if both { lifted } else { [0.0, -3.0] };
                let at = observe(&mut s, frame, [lifted, other]);
                frame += 1;
                let pose = s.step(at, DT);
                let z = pose[Bone::Hip.index()].tail.0[2];
                min_z = min_z.min(z);
                max_z = max_z.max(z);
                ankle_y = pose[Bone::LeftLowerLeg.index()].tail.0[1];
            }
            ankle_y
        };

        let high = move_and_hold(-20.0, 20.0);
        let low = move_and_hold(20.0, -20.0);
        assert!(high - low > 0.2, "both={both}: ankle y {low}..{high} m");
        assert!(
            max_z - min_z < 0.01,
            "both={both}: hip z {min_z}..{max_z} m"
        );
    }
}

#[test]
fn seated_retraction_and_leg_lifts_preserve_both_leg_angles() {
    let lifted = [35.0, 32.0];
    for legs in [[EXTENDED, [22.0, -21.0]], [lifted, EXTENDED], [lifted; 2]] {
        let mut s = solver();
        let at = observe(&mut s, UPRIGHT, legs);
        assert_leg_angles(s.step(at, DT), legs);
    }
}

fn assert_leg_angles(pose: &[BoneState; BONE_COUNT], legs: [[f32; 2]; 2]) {
    for (chain, angles) in LEGS.into_iter().zip(legs) {
        for (bone, angle) in chain.into_iter().zip(angles) {
            let segment = pose[bone.index()];
            let axis = segment.tail - segment.head;
            let elevation = axis.0[1].atan2(-axis.0[2]).to_degrees();
            assert!(
                (elevation - angle).abs() < 1.0,
                "{legs:?}: {bone:?} expected {angle}, got {elevation}"
            );
        }
    }
}

fn settled_seated_pose(s: &mut SkeletonSolver) -> &[BoneState; BONE_COUNT] {
    for frame in UPRIGHT..SETTLED {
        let at = observe(s, frame, [EXTENDED; 2]);
        s.step(at, DT);
    }
    let at = observe(s, SETTLED, [EXTENDED; 2]);
    s.step(at, DT)
}

#[test]
fn lifting_one_seated_leg_does_not_snap_the_other_ankle_up() {
    for (side, [thigh, shin, _]) in LEGS.into_iter().enumerate() {
        let mut s = solver();
        let height = |pose: &[BoneState; BONE_COUNT]| {
            (pose[shin.index()].tail - pose[thigh.index()].head).0[1]
        };
        let before = height(settled_seated_pose(&mut s));
        assert!(before.abs() < 0.06, "{shin:?} initial rise {before} m");

        let mut legs = [EXTENDED; 2];
        legs[1 - side] = [24.0, 21.0];
        for frame in 1..=40 {
            let at = observe(&mut s, SETTLED + frame, legs);
            let pose = s.step(at, DT);
            if frame == 1 {
                let jump = height(pose) - before;
                assert!(jump.abs() < 0.015, "{shin:?} jumped {jump} m");
            } else if frame == 40 {
                assert_leg_angles(pose, legs);
            }
        }
    }
}

#[test]
fn a_missing_shin_does_not_snap_the_opposite_ankle_or_pelvis() {
    let mut s = solver();
    let points = |pose: &[BoneState; BONE_COUNT]| {
        [Bone::Hip, Bone::RightLowerLeg].map(|b| pose[b.index()].tail)
    };
    let mut previous = points(settled_seated_pose(&mut s));
    for frame in 1..=10 {
        let at = observe(&mut s, SETTLED + frame, [EXTENDED; 2]);
        if frame <= 2 {
            s.clear_input(Bone::LeftLowerLeg);
        }
        let now = points(s.step(at, DT));
        for (a, b) in previous.into_iter().zip(now) {
            assert!(a.distance(b) < 0.015, "frame {frame}: {a:?} to {b:?}");
        }
        previous = now;
    }
}

#[test]
fn a_new_ankle_target_takes_effect_immediately_after_sitting() {
    let mut s = solver();
    let before = settled_seated_pose(&mut s);
    let hip = before[Bone::LeftUpperLeg.index()].head;
    let right_ankle = before[Bone::RightLowerLeg.index()].tail;
    let target = hip + Vector::new(0.0, 0.2, -0.68);
    let at = observe(&mut s, SETTLED + 1, [EXTENDED; 2]);
    s.set_position(Bone::LeftFoot, target);
    let pose = s.step(at, DT);
    assert!(pose[Bone::LeftFoot.index()].head.distance(target) < 0.005);
    assert!(pose[Bone::RightLowerLeg.index()].tail.distance(right_ankle) < 0.015);
}

#[test]
fn positional_ankle_or_disabled_constraints_leave_seated_elevation_alone() {
    let mut free = solver();
    free.options.enforce_constraints = false;
    let at = observe(&mut free, UPRIGHT, [EXTENDED; 2]);
    let pose = free.step(at, DT);
    let rise = |pose: &[BoneState; BONE_COUNT]| {
        (pose[Bone::RightLowerLeg.index()].tail - pose[Bone::RightUpperLeg.index()].head).0[1]
    };
    assert!((rise(pose) - 0.093).abs() < 0.005);

    let mut tracked = solver();
    let at = observe(&mut tracked, UPRIGHT, [EXTENDED; 2]);
    let target = pose[Bone::LeftUpperLeg.index()].head + Vector::new(0.0, 0.2, -0.68);
    tracked.set_position(Bone::LeftFoot, target);
    let tracked_pose = tracked.step(at, DT);
    assert!(tracked_pose[Bone::LeftFoot.index()].head.distance(target) < 0.005);
    assert!((rise(tracked_pose) - rise(pose)).abs() < 0.005);
}
