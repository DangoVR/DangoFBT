use dangofbt_domain::{Angle, BONE_COUNT, Bone, BoneSide, BoneSpace, Vector};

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
#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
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

#[derive(Debug, Default, Clone, Copy, bincode::Encode, bincode::Decode)]
enum ControllerFrame {
    #[default]
    Direct,
    Linked(Bone, LocalRotation),
    DedicatedWrist(super::Orientation),
    Missing,
}

#[derive(Debug, Default, Clone, Copy, bincode::Encode, bincode::Decode)]
pub(super) struct Reference {
    offsets: [Option<LocalRotation>; 2],
    frame: ControllerFrame,
}

impl SkeletonSolver {
    pub fn set_glove_segments(&mut self, segments: impl IntoIterator<Item = GloveSegment>) {
        self.glove.clear();
        self.controller_glove = [0; 2];
        let mut calibrated = [[0_u8; BONE_COUNT]; 2];
        self.glove.extend(segments.into_iter().inspect(|segment| {
            calibrated[usize::from(segment.controller)][segment.base.index()] |= 1 << segment.depth;
        }));
        for segment in &mut self.glove {
            if segment.controller {
                let side = usize::from(segment.hand == Bone::RightHand);
                let first = [Bone::LeftThumbMetacarpal, Bone::RightThumbMetacarpal][side];
                self.controller_glove[side] |= 1 << (segment.bone.index() - first.index());
            }
            segment.dense =
                calibrated[usize::from(segment.controller)][segment.base.index()] == 0b111;
        }
        for (side, installed) in self.controller_glove.into_iter().enumerate() {
            if installed == 0 {
                self.clear_glove_reference(side);
            }
        }
    }

    #[must_use]
    pub fn has_controller_glove(&self, side: usize) -> bool {
        self.controller_glove
            .get(side)
            .is_some_and(|&mask| mask != 0)
    }

    pub fn clear_glove_reference(&mut self, side: usize) {
        if let Some(link) = self.glove_references.get_mut(side) {
            *link = Reference::default();
        }
    }

    /// Learn both local offsets from simultaneous observations, preferring the wrist to the forearm.
    pub fn prepare_glove_reference(
        &mut self,
        side: usize,
        controller: Option<super::Orientation>,
        anchors: [Option<super::Orientation>; 2],
    ) -> u16 {
        let Some(link) = self.glove_references.get_mut(side) else {
            return 0;
        };
        if let Some(controller) = controller {
            link.frame = ControllerFrame::Direct;
            for (offset, anchor) in link.offsets.iter_mut().zip(anchors) {
                if let Some(imu) = anchor {
                    *offset = Some(imu.inverse() * controller);
                }
            }
            return 0;
        }
        let [_, _, lower, hand] = super::FALLBACK_ARMS[side];
        link.frame = if let (Some(wrist), Some(offset)) = (anchors[0], link.offsets[0]) {
            if self.hand_controller_active[side] {
                ControllerFrame::DedicatedWrist(wrist * offset)
            } else {
                ControllerFrame::Linked(hand, offset)
            }
        } else if anchors[1].is_some()
            && let Some(offset) = link.offsets[1]
        {
            ControllerFrame::Linked(lower, offset)
        } else if anchors[0].is_some() && !self.hand_controller_active[side] {
            // A standalone wrist without a shared optical frame still has raw finger observations.
            ControllerFrame::Direct
        } else {
            ControllerFrame::Missing
        };
        if matches!(link.frame, ControllerFrame::Missing) {
            self.controller_glove[side]
        } else {
            0
        }
    }

    pub(super) fn apply_glove(&self, samples: &mut [InputSample; BONE_COUNT]) {
        for segment in &self.glove {
            let wrist = samples[segment.hand.index()];
            let side = usize::from(segment.hand == Bone::RightHand);
            let index = segment.bone.index();
            if !samples[index].rotation_active {
                continue;
            }
            let frame = if segment.controller {
                self.glove_references[side].frame
            } else {
                ControllerFrame::Direct
            };
            let (palm, reference) = match frame {
                ControllerFrame::Direct => {
                    if !wrist.rotation_active
                        || self.hand_controller_active[side] != segment.controller
                    {
                        continue;
                    }
                    (wrist.rotation, wrist.rotation)
                }
                ControllerFrame::DedicatedWrist(reference) => {
                    let palm = if wrist.rotation_active {
                        wrist.rotation
                    } else {
                        samples[super::FALLBACK_ARMS[side][2].index()].rotation
                    };
                    (palm, reference)
                }
                ControllerFrame::Linked(bone, offset) => {
                    let anchor = samples[bone.index()].rotation;
                    let palm = if wrist.rotation_active {
                        wrist.rotation
                    } else {
                        anchor
                    };
                    (palm, anchor * offset)
                }
                ControllerFrame::Missing => {
                    samples[index].rotation_active = false;
                    continue;
                }
            };
            samples[index].rotation =
                palm * segment.map(reference.inverse() * samples[index].rotation);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dangofbt_domain::{BoneState, MonoTime, PoseTime};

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
    fn controller_glove_keeps_relative_bends_through_loss_arm_motion_and_recovery() {
        let hand = Bone::LeftHand;
        let lower = Bone::LeftLowerArm;
        let finger = Bone::LeftIndexProximal;
        let open = LocalRotation::from_euler_yxz(0.24, -0.41, 0.12);
        let bend = |angle| LocalRotation::from_axis_angle(Vector::Y, angle) * open;
        let fitted = GloveSegment::fit(finger, true, open, bend(1.0)).unwrap();
        let grip = LocalRotation::from_euler_yxz(-0.46, 0.35, 0.23);
        let dt = Duration::from_millis(20);
        for with_wrist in [false, true] {
            let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            solver.options.enforce_constraints = false;
            solver.options.smoothing_strength = 0.0;
            solver.options.prediction_strength = 0.0;
            solver.set_glove_segments([fitted]);
            for (frame, (visible, turn, closure)) in (0_u32..).zip([
                (true, 0.0, 0.5),
                (false, 0.0, 0.5),
                (false, 0.75, 0.5),
                (false, 0.75, 0.9),
                (true, 0.9, 0.25),
            ]) {
                let at = PoseTime(MonoTime::from_elapsed(dt * frame));
                let arm = Orientation::from_axis_angle(Vector::X, turn);
                let wrist = with_wrist
                    .then_some(arm * LocalRotation::from_axis_angle(Vector::Z, turn * 0.5));
                let anchor = wrist.unwrap_or(arm);
                let controller = if visible && frame > 0 {
                    anchor * LocalRotation::from_axis_angle(Vector::Y, -0.2)
                } else {
                    anchor * grip
                };
                solver.set_rotation(lower, at, arm);
                if let Some(wrist) = wrist {
                    solver.set_hand_imu_rotation(0, at, wrist);
                }
                solver.set_hand_controller_active(0, visible);
                if visible {
                    solver.set_rotation(hand, at, controller);
                }
                solver.set_rotation(finger, at, controller * bend(closure));
                solver.prepare_glove_reference(
                    0,
                    visible.then_some(controller),
                    [wrist, Some(arm)],
                );
                let pose = solver.step(at, dt);
                let palm = pose[hand.index()].rotation;
                let expected = if visible { controller } else { anchor };
                assert!(palm.angle_between(expected) < 1e-3);
                let local = palm.inverse() * pose[finger.index()].rotation;
                let curl = LocalRotation::from_axis_angle(Vector::Z, curl_pose(false, closure)[0]);
                assert!(
                    local.angle_between(curl) < 1e-3,
                    "frame {frame}, wrist {with_wrist}"
                );
            }
        }
    }

    #[test]
    fn stale_controller_keeps_the_main_wrist_while_live_imu_drives_the_glove() {
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        solver.options.enforce_constraints = false;
        let finger = Bone::LeftIndexProximal;
        let fist = LocalRotation::from_axis_angle(Vector::X, 1.0);
        solver.set_glove_segments([
            GloveSegment::fit(finger, true, LocalRotation::IDENTITY, fist).unwrap(),
        ]);
        let at = PoseTime(MonoTime::ZERO);
        let optical = Orientation::from_axis_angle(Vector::Y, 0.6);
        solver.set_hand_controller_active(0, true);
        solver.set_rotation(Bone::LeftHand, at, optical);
        solver.prepare_glove_reference(0, Some(optical), [Some(Orientation::IDENTITY), None]);
        let turn = LocalRotation::from_axis_angle(Vector::Y, -0.45);
        let wrist = Orientation::IDENTITY * turn;
        solver.set_hand_imu_rotation(0, at, wrist);
        solver.set_rotation(finger, at, optical * turn * fist);
        assert_eq!(
            solver.prepare_glove_reference(0, None, [Some(wrist), None]),
            0
        );
        let pose = solver.step(at, Duration::from_millis(2));
        assert!(pose[Bone::LeftHand.index()].rotation.angle_between(optical) < 1e-3);
        let expected =
            optical * LocalRotation::from_axis_angle(Vector::Z, curl_pose(false, 1.0)[0]);
        assert!(pose[finger.index()].rotation.angle_between(expected) < 1e-3);
    }

    #[test]
    fn controller_glove_needs_live_anchor_and_new_observations_after_reset() {
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let finger = Bone::RightIndexProximal;
        let fist = LocalRotation::from_axis_angle(Vector::X, 1.0);
        solver.set_glove_segments([
            GloveSegment::fit(finger, true, LocalRotation::IDENTITY, fist).unwrap(),
        ]);
        let at = PoseTime(MonoTime::ZERO);
        let arm = Orientation::IDENTITY;
        let controller = Orientation::from_axis_angle(Vector::Y, 0.6);
        solver.set_rotation(Bone::RightLowerArm, at, arm);
        solver.set_rotation(finger, at, controller * fist);
        let anchors = [None, Some(arm)];
        solver.prepare_glove_reference(1, Some(controller), anchors);
        for (reset, live) in [(false, false), (false, true), (true, true)] {
            if reset {
                solver.reset_filters();
            }
            solver.prepare_glove_reference(1, None, if live { anchors } else { [None; 2] });
            let pose = solver.step(at, Duration::from_millis(2));
            let local =
                pose[Bone::RightHand.index()].rotation.inverse() * pose[finger.index()].rotation;
            let angle = if live && !reset {
                curl_pose(false, 1.0)[0]
            } else {
                0.15
            };
            assert!(local.angle_between(LocalRotation::from_axis_angle(Vector::Z, -angle)) < 1e-3);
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
