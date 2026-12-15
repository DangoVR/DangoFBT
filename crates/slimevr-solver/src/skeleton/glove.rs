use slimevr_domain::{Angle, BONE_COUNT, Bone, BoneSide, BoneSpace, Vector};

use super::{InputSample, LocalRotation, SkeletonSolver, kinematics::limit_angle, twist_about};

pub(super) const CURL: [f32; 3] = [1.0, 2.12, 3.03];

pub(super) fn curl_axis(hand: Bone, thumb: bool) -> Vector<BoneSpace> {
    if thumb {
        Vector::X.scale(-1.0)
    } else if hand == Bone::LeftHand {
        Vector::Z
    } else {
        Vector::Z.scale(-1.0)
    }
}

/// One directly observed segment, calibrated in the wrist's frame.
#[derive(Debug, Clone, Copy)]
pub struct GloveSegment {
    bone: Bone,
    hand: Bone,
    controller: bool,
    neutral_inverse: LocalRotation,
    axis_alignment: LocalRotation,
    axis: Vector<BoneSpace>,
    range: f32,
    target: f32,
}

impl GloveSegment {
    /// Returns `None` for non-finger bones or indistinguishable captures.
    #[must_use]
    pub fn fit(
        bone: Bone,
        controller: bool,
        open: LocalRotation,
        fist: LocalRotation,
    ) -> Option<Self> {
        let hand = match bone.side() {
            BoneSide::Left => Bone::LeftHand,
            BoneSide::Right => Bone::RightHand,
            BoneSide::Center => return None,
        };
        let mut base = bone;
        let mut depth = 0;
        while base.parent()? != hand {
            base = base.parent()?;
            depth += 1;
        }
        let thumb = base == hand.children()[0];
        let axis = curl_axis(hand, thumb);
        let delta = fist * open.inverse();
        let [x, y, z, w] = delta.xyzw();
        let mut measured = Vector::new(x, y, z).normalize_or_zero().scale(w.signum());
        let mut range = delta.angle_between(LocalRotation::IDENTITY);
        if range < 12.0_f32.to_radians() {
            return None;
        }
        // A fingertip can turn past 180° even when each joint stays within its limits.
        if depth == 2 && range > 110.0_f32.to_radians() && measured.dot(axis) < -0.5 {
            measured = measured.scale(-1.0);
            range = std::f32::consts::TAU - range;
        }
        Some(Self {
            bone,
            hand,
            controller,
            neutral_inverse: open.inverse(),
            axis_alignment: LocalRotation::from_two_vectors(measured, axis),
            axis,
            range,
            target: CURL[depth] * if thumb { 0.65 } else { 0.98 },
        })
    }

    fn map(self, local: LocalRotation) -> LocalRotation {
        let movement =
            self.axis_alignment * (local * self.neutral_inverse) * self.axis_alignment.inverse();
        let twist = twist_about(movement, self.axis);
        let [x, y, z, w] = twist.xyzw();
        let angle = 2.0 * Vector::new(x, y, z).dot(self.axis).atan2(w);
        let mid = self.range * 0.5;
        let bend = mid + Angle::from_radians(angle - mid).radians();
        let curl = (bend / self.range).clamp(0.0, 1.0) * self.target;
        let swing = limit_angle(movement * twist.inverse(), 30.0_f32.to_radians());
        swing * LocalRotation::from_axis_angle(self.axis, curl)
    }
}

impl SkeletonSolver {
    pub fn set_glove_segments(&mut self, segments: impl IntoIterator<Item = GloveSegment>) {
        self.glove.clear();
        self.glove.extend(segments);
    }

    pub(super) fn apply_glove(&self, samples: &mut [InputSample; BONE_COUNT]) {
        for segment in &self.glove {
            let wrist = samples[segment.hand.index()];
            let finger = &mut samples[segment.bone.index()];
            let side = usize::from(segment.hand == Bone::RightHand);
            if wrist.rotation_active
                && finger.rotation_active
                && self.hand_controller_active[side] == segment.controller
            {
                finger.rotation =
                    wrist.rotation * segment.map(wrist.rotation.inverse() * finger.rotation);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use slimevr_domain::{BoneState, MonoTime, PoseTime};

    use super::*;
    use crate::skeleton::Orientation;

    #[test]
    fn glove_imputes_all_missing_segment_patterns_after_wrist_relative_calibration() {
        let at = PoseTime(MonoTime::ZERO);
        let wrist = Orientation::from_euler_yxz(0.1, -0.3, 0.12);
        let open = LocalRotation::from_euler_yxz(0.31, 0.22, -0.3);
        for (side, hand) in [Bone::LeftHand, Bone::RightHand].into_iter().enumerate() {
            for (finger, &base) in hand.children().iter().enumerate() {
                let middle = base.children()[0];
                let chain = [base, middle, middle.children()[0]];
                let axis = if finger == 0 {
                    Vector::X.scale(-1.0)
                } else if side == 0 {
                    Vector::Z
                } else {
                    Vector::Z.scale(-1.0)
                };
                for mask in 0..8 {
                    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                    solver.set_hand_imu_rotation(side, at, wrist);
                    let mut segments = Vec::new();
                    for (i, bone) in chain.into_iter().enumerate() {
                        if mask & (1 << i) == 0 {
                            continue;
                        }
                        let range = [0.7, 1.4, 1.8][i];
                        let fist = LocalRotation::from_axis_angle(Vector::Y, range) * open;
                        segments.push(GloveSegment::fit(bone, false, open, fist).unwrap());
                        solver.set_rotation(
                            bone,
                            at,
                            wrist * LocalRotation::from_axis_angle(Vector::Y, range * 0.5) * open,
                        );
                    }
                    solver.set_glove_segments(segments);
                    let pose = solver.step(at, Duration::from_millis(2));
                    let bend = if mask == 0 {
                        0.15
                    } else if finger == 0 {
                        0.325
                    } else {
                        0.49
                    };
                    for (bone, weight) in chain.into_iter().zip([1.0, 2.12, 3.03]) {
                        let expected = wrist * LocalRotation::from_axis_angle(axis, bend * weight);
                        assert!(
                            pose[bone.index()].rotation.angle_between(expected) < 1e-4,
                            "{bone:?} mask {mask}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn glove_preserves_splay_and_follows_distal_curl_across_half_turn() {
        let turn = |degrees: f32| LocalRotation::from_axis_angle(Vector::Z, degrees.to_radians());
        let fit = GloveSegment::fit(
            Bone::LeftLittleDistal,
            false,
            LocalRotation::IDENTITY,
            turn(220.0),
        )
        .unwrap();
        let splay = LocalRotation::from_axis_angle(Vector::X, 0.18);
        for bend in [0.0, 110.0, 179.0, 181.0, 220.0] {
            let expected = splay * LocalRotation::from_axis_angle(Vector::Z, 2.9694 * bend / 220.0);
            assert!(fit.map(splay * turn(bend)).angle_between(expected) < 1e-4);
        }
    }
}
