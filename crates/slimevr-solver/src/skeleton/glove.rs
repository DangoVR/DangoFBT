use slimevr_domain::{Angle, BONE_COUNT, Bone, BoneSide, BoneSpace, Vector};

use super::{
    InputSample, LocalRotation, SkeletonSolver, fingers::curl_pose, kinematics::limit_angle,
    twist_about,
};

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
    base: Bone,
    depth: u8,
    thumb: bool,
    dense: bool,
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
        // More than one joint can carry the sensor past 180° in a closed fist.
        let crossed = match depth {
            1 => range >= 140.0_f32.to_radians(),
            2 => range > 110.0_f32.to_radians(),
            _ => false,
        };
        if crossed && measured.dot(axis) < -0.5 {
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
            base,
            depth,
            thumb,
            dense: false,
        })
    }

    fn map(&self, local: LocalRotation) -> LocalRotation {
        let movement =
            self.axis_alignment * (local * self.neutral_inverse) * self.axis_alignment.inverse();
        let twist = twist_about(movement, self.axis);
        let [x, y, z, w] = twist.xyzw();
        let angle = 2.0 * Vector::new(x, y, z).dot(self.axis).atan2(w);
        let mid = self.range * 0.5;
        let bend = mid + Angle::from_radians(angle - mid).radians();
        let closure = (bend / self.range).clamp(0.0, 1.0);
        let depth = usize::from(self.depth);
        let mut swing = movement * twist.inverse();
        let curl = if self.dense {
            closure * (CURL[depth] * if self.thumb { 0.65 } else { 0.98 })
        } else {
            if self.thumb {
                // Axis alignment folds the captured opposition into twist, leaving only residual swing.
                let opposition = LocalRotation::from_axis_angle(
                    curl_axis(self.hand, false),
                    27.0_f32.to_radians() * closure,
                );
                swing = opposition * swing;
            }
            curl_pose(self.thumb, closure)[depth]
        };
        limit_angle(swing, 30.0_f32.to_radians()) * LocalRotation::from_axis_angle(self.axis, curl)
    }
}

impl SkeletonSolver {
    pub fn set_glove_segments(&mut self, segments: impl IntoIterator<Item = GloveSegment>) {
        self.glove.clear();
        let mut calibrated = [[0_u8; BONE_COUNT]; 2];
        self.glove.extend(segments.into_iter().inspect(|segment| {
            calibrated[usize::from(segment.controller)][segment.base.index()] |= 1 << segment.depth;
        }));
        for segment in &mut self.glove {
            segment.dense =
                calibrated[usize::from(segment.controller)][segment.base.index()] == 0b111;
        }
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
                    let bends = match (mask, finger) {
                        (0, _) => CURL.map(|ratio| 0.15 * ratio),
                        (7, 0) => [0.325, 0.689, 0.98475],
                        (7, _) => [0.49, 1.0388, 1.4847],
                        (_, 0) => [20.0, 32.0, 44.0].map(f32::to_radians),
                        _ => [30.0, 80.0, 105.0].map(f32::to_radians),
                    };
                    let palm = if finger == 0 && (1..7).contains(&mask) {
                        let degrees: f32 = if side == 0 { 13.5 } else { -13.5 };
                        wrist * LocalRotation::from_axis_angle(Vector::Z, degrees.to_radians())
                    } else {
                        wrist
                    };
                    for (bone, bend) in chain.into_iter().zip(bends) {
                        let expected = palm * LocalRotation::from_axis_angle(axis, bend);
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
        for (bend, degrees) in [
            (0.0, 0.0),
            (55.0, 52.5),
            (110.0, 105.0),
            (179.0, 180.27273),
            (181.0, 182.45454),
            (220.0, 225.0),
            (230.0, 225.0),
        ] {
            let expected = splay * turn(degrees);
            assert!(fit.map(splay * turn(bend)).angle_between(expected) < 1e-4);
        }
    }

    #[test]
    fn intermediate_imu_fitted_past_half_turn_keeps_bending_from_open() {
        let bend = |degree: f32| LocalRotation::from_axis_angle(Vector::Z, -degree.to_radians());
        let fit = GloveSegment::fit(
            Bone::RightIndexIntermediate,
            false,
            LocalRotation::IDENTITY,
            bend(200.0),
        )
        .unwrap();
        assert!(fit.map(bend(100.0)).angle_between(bend(80.0)) < 1e-4);
        assert!(fit.map(bend(200.0)).angle_between(bend(165.0)) < 1e-4);
    }

    #[test]
    fn sparse_thumb_opposition_preserves_residual_swing_within_limits() {
        let curl = |degrees: f32| LocalRotation::from_axis_angle(Vector::X, -degrees.to_radians());
        for (bone, sign) in [(Bone::LeftThumbDistal, 1.0), (Bone::RightThumbDistal, -1.0)] {
            let swing = |degrees: f32| {
                LocalRotation::from_axis_angle(Vector::Z, sign * degrees.to_radians())
            };
            let fist = swing(25.0) * curl(100.0);
            let fit = GloveSegment::fit(bone, false, LocalRotation::IDENTITY, fist).unwrap();
            assert!(fit.map(fist).angle_between(swing(27.0) * curl(125.0)) < 1e-4);
            let fit = GloveSegment::fit(bone, false, LocalRotation::IDENTITY, curl(100.0)).unwrap();
            for (residual, expected) in [(-6.0, 21.0), (8.0, 30.0)] {
                let mapped = fit.map(swing(residual) * curl(100.0));
                assert!(mapped.angle_between(swing(expected) * curl(125.0)) < 1e-4);
            }
        }
    }

    #[test]
    fn glove_uses_installed_digit_and_wrist_source_even_when_only_one_sensor_reports() {
        let at = PoseTime(MonoTime::ZERO);
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let fist = LocalRotation::from_axis_angle(Vector::Z, 1.0);
        for (controller, radians) in [(true, 225.0_f32.to_radians()), (false, 2.9694)] {
            solver.set_glove_segments(
                [
                    (Bone::LeftIndexProximal, controller),
                    (Bone::LeftIndexIntermediate, false),
                    (Bone::LeftIndexDistal, false),
                    (Bone::RightIndexProximal, false),
                    (Bone::LeftMiddleProximal, false),
                ]
                .map(|(bone, source)| {
                    GloveSegment::fit(bone, source, LocalRotation::IDENTITY, fist).unwrap()
                }),
            );
            solver.set_hand_imu_rotation(0, at, Orientation::IDENTITY);
            solver.set_rotation(Bone::LeftIndexDistal, at, Orientation::IDENTITY * fist);
            let pose = solver.step(at, Duration::from_millis(2));
            let actual = pose[Bone::LeftIndexDistal.index()].rotation;
            let expected = Orientation::from_axis_angle(Vector::Z, radians);
            assert!(actual.angle_between(expected) < 1e-4);
        }
    }
}
