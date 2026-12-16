use dangofbt_domain::{Angle, BONE_COUNT, Bone, BoneSpace, Vector};

use super::glove::{CURL, curl_axis};
use super::{InputSample, LocalRotation, twist_about};

// Cumulative wrist-relative angles. The middle joint leads the tip during early flexion.
struct Flexion {
    half: [f32; 3],
    fist: [f32; 3],
}

const fn degrees(a: f32, b: f32, c: f32) -> [f32; 3] {
    [a.to_radians(), b.to_radians(), c.to_radians()]
}

const FINGER: Flexion = Flexion {
    half: degrees(30.0, 80.0, 105.0),
    fist: degrees(70.0, 165.0, 225.0),
};
const THUMB: Flexion = Flexion {
    half: degrees(20.0, 32.0, 44.0),
    fist: degrees(40.0, 80.0, 125.0),
};

impl Flexion {
    fn pose(&self, closure: f32) -> [f32; 3] {
        let t = 2.0 * closure;
        if t <= 1.0 {
            self.half.map(|angle| angle * t)
        } else {
            std::array::from_fn(|i| self.half[i] + (self.fist[i] - self.half[i]) * (t - 1.0))
        }
    }

    // One IMU observes a cumulative angle. A pair also measures the bend between them.
    fn infer(&self, bend: f32, span: impl Fn([f32; 3]) -> f32) -> [f32; 3] {
        let half = span(self.half);
        let closure = if bend <= half {
            0.5 * bend.max(0.0) / half
        } else {
            0.5 + 0.5 * (bend - half) / (span(self.fist) - half)
        };
        self.pose(closure.min(1.0))
    }
}

pub(super) fn curl_pose(thumb: bool, closure: f32) -> [f32; 3] {
    if thumb { &THUMB } else { &FINGER }.pose(closure)
}

fn flexion(rotation: LocalRotation, axis: Vector<BoneSpace>) -> f32 {
    let [x, y, z, w] = rotation.xyzw();
    let angle = 2.0 * Vector::new(x, y, z).dot(axis).atan2(w);
    // A closed fingertip can pass 180°, but cannot extend 90° behind the palm.
    let center = std::f32::consts::FRAC_PI_2;
    center + Angle::from_radians(angle - center).radians()
}

pub(super) fn impute_hand_fingers(inputs: &mut [InputSample; BONE_COUNT], hand: Bone) {
    let wrist = inputs[hand.index()].rotation;
    for (digit, &base) in hand.children().iter().enumerate() {
        let middle = base.children()[0];
        let tip = middle.children()[0];
        let chain = [base.index(), middle.index(), tip.index()];
        let active = chain.map(|i| inputs[i].rotation_active);
        let thumb = digit == 0;
        let axis = curl_axis(hand, thumb);
        let turn = |bend| LocalRotation::from_axis_angle(axis, bend);
        let curve = if thumb { &THUMB } else { &FINGER };
        let limit = if thumb { 100.0_f32 } else { 110.0_f32 }.to_radians();
        let [p, m, d] = chain;
        match active {
            [true, true, true] => (),
            [false, false, false] => {
                for (i, weight) in chain.into_iter().zip(CURL) {
                    inputs[i].rotation = wrist * turn(0.15 * weight);
                }
            }
            [true, false, false] | [false, true, false] | [false, false, true] => {
                let depth = if active[0] {
                    0
                } else if active[1] {
                    1
                } else {
                    2
                };
                let observed = inputs[chain[depth]].rotation;
                let angle = flexion(wrist.inverse() * observed, axis);
                let offsets = curve.infer(angle, |q| q[depth]);
                // Rotate about the local hinge only: splay and thumb opposition belong at the base.
                for (j, i) in chain.into_iter().enumerate() {
                    if j != depth {
                        inputs[i].rotation = observed * turn(offsets[j] - offsets[depth]);
                    }
                }
            }
            [true, true, false] => {
                let bend = flexion(inputs[p].rotation.inverse() * inputs[m].rotation, axis);
                let [_, b, c] = curve.infer(bend, |q| q[1] - q[0]);
                inputs[d].rotation = inputs[m].rotation * turn(c - b);
            }
            [true, false, true] => {
                let gap = inputs[p].rotation.inverse() * inputs[d].rotation;
                let bend = flexion(gap, axis);
                let [a, b, _] = curve.infer(bend, |q| q[2] - q[0]);
                let swing = gap * twist_about(gap, axis).inverse();
                let middle_bend = (b - a).max(bend - limit).min(limit);
                inputs[m].rotation = inputs[p].rotation
                    * LocalRotation::IDENTITY.slerp(swing, 0.5)
                    * turn(middle_bend);
            }
            [false, true, true] => {
                let middle = inputs[m].rotation;
                let total = flexion(wrist.inverse() * middle, axis);
                let end = flexion(middle.inverse() * inputs[d].rotation, axis);
                // The tip can straighten independently. Balance its cue with the wrist-to-middle bend.
                let [a, b, _] = curve.infer(total, |q| q[1]);
                let [x, y, _] = curve.infer(end, |q| q[2] - q[1]);
                let bend = (0.5 * ((b - a) + (y - x)))
                    .max(total - limit)
                    .min(total.max(0.0))
                    .min(limit);
                inputs[p].rotation = middle * turn(-bend);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::skeleton::{Orientation, SkeletonSolver};
    use dangofbt_domain::{BoneState, MonoTime, PoseTime};

    fn chain(hand: Bone, digit: usize) -> [Bone; 3] {
        let base = hand.children()[digit];
        let middle = base.children()[0];
        [base, middle, middle.children()[0]]
    }

    #[test]
    fn one_and_two_imus_recover_a_splayed_grip_without_moving_the_observed_segments() {
        for hand in [Bone::LeftHand, Bone::RightHand] {
            let wrist = Orientation::from_euler_yxz(0.1, -0.7, 0.28);
            let splay = LocalRotation::from_axis_angle(Vector::X, 0.18);
            let axis = curl_axis(hand, false);
            let bones = chain(hand, 1);
            let measured = degrees(65.0, 155.0, 220.0)
                .map(|angle| wrist * splay * LocalRotation::from_axis_angle(axis, angle));
            let solve = |mask: usize| {
                let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                let at = PoseTime(MonoTime::ZERO);
                solver.set_rotation(hand, at, wrist);
                for (i, bone) in bones.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        solver.set_rotation(*bone, at, measured[i]);
                    }
                }
                let frame = solver.step(at, Duration::from_millis(2));
                bones.map(|bone| frame[bone.index()])
            };
            let target = solve(7)[2].tail;
            for mask in 1..7 {
                let pose = solve(mask);
                let error = pose[2].tail.distance(target);
                assert!(error < 0.004, "{hand:?} {mask:b}: grip error {error} m");
                for (i, state) in pose.into_iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        assert!(state.rotation.angle_between(measured[i]) < 1e-4);
                    }
                    let local = (wrist * splay).inverse() * state.rotation;
                    assert!(local.angle_between(twist_about(local, axis)) < 1e-4);
                }
            }
        }
    }

    #[test]
    fn opposed_thumb_and_index_approach_without_snapping_together() {
        for hand in [Bone::LeftHand, Bone::RightHand] {
            let thumb = chain(hand, 0);
            let index = chain(hand, 1);
            let wrist = Orientation::from_euler_yxz(0.25, 0.5, -0.3);
            let oppose =
                |deg: f32| LocalRotation::from_axis_angle(curl_axis(hand, false), deg.to_radians());
            // Fully observed contact pose from the OpenVR hand geometry test.
            let thumb_pose = wrist
                * oppose(26.0)
                * LocalRotation::from_axis_angle(Vector::X, -39.77623_f32.to_radians());
            for (mask, tolerance) in [
                (0b010, 0.012),
                (0b011, 0.008),
                (0b101, 0.008),
                (0b110, 0.008),
            ] {
                let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                let at = PoseTime(MonoTime::ZERO);
                solver.set_rotation(hand, at, wrist);
                for i in 0..3 {
                    if mask & (1 << i) != 0 {
                        solver.set_rotation(thumb[i], at, thumb_pose);
                        solver.set_rotation(
                            index[i],
                            at,
                            wrist * oppose(36.98309 + i as f32 * 69.78741),
                        );
                    }
                }
                let frame = solver.step(at, Duration::from_millis(2));
                let gap = frame[thumb[2].index()]
                    .tail
                    .distance(frame[index[2].index()].tail);
                assert!(gap < tolerance, "{hand:?} {mask:b}: pinch gap {gap} m");
            }
        }
    }

    #[test]
    fn a_lone_tip_keeps_curling_across_half_turn_and_does_not_amplify_extension() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let hand = Bone::LeftHand;
        let [base, middle, tip] = chain(hand, 1).map(Bone::index);
        inputs[tip].rotation_active = true;
        let mut last = 0.0;
        for bend in [-25.0_f32, 0.0, 135.0, 179.0, 180.0, 181.0, 220.0] {
            let rotation = Orientation::from_axis_angle(Vector::Z, bend.to_radians());
            inputs[tip].rotation = rotation;
            impute_hand_fingers(&mut inputs, hand);
            let angle = flexion(inputs[base].rotation.into_space(), Vector::Z);
            if bend <= 0.0 {
                assert!(inputs[base].rotation.angle_between(rotation) < 1e-5);
                assert!(inputs[middle].rotation.angle_between(rotation) < 1e-5);
            } else {
                assert!(angle > last && angle < 1.3);
            }
            last = angle;
            assert!(!inputs[base].rotation_active && !inputs[middle].rotation_active);
        }
    }
}
