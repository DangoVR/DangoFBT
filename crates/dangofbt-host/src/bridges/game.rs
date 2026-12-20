use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, BindingOffset, Bone, BoneSpace, BoneState, CommandError, FallbackFrameMeta,
    GAME_OFFSET_BONES, GameOffsets, GameWrist, Point, PoseFrame, PoseTime, ProfileEpoch, Revision,
    Rotation, RoutingOutput, TrackerKey, Vector, WorldSpace, game_arm, game_leg,
};

#[derive(Default)]
pub(crate) struct LimbHistory {
    reset_generation: u64,
    samples: [Option<LimbSample>; 4],
}

struct LimbSample {
    sequence: u64,
    topology: Revision,
    solved_at: PoseTime,
    source: Option<TrackerKey>,
    observed_at: PoseTime,
    position: Point<WorldSpace>,
    orientation: Rotation<BoneSpace, WorldSpace>,
}

impl LimbSample {
    fn set_velocity(&self, previous: Option<&Self>, state: &mut BoneState) {
        state.linear_velocity = Vector::ZERO;
        state.angular_velocity = Vector::ZERO;
        let Some(previous) = previous else {
            return;
        };
        const MAX_GAP: Duration = Duration::from_millis(100);
        let Some(dt) = self.solved_at.0.checked_since(previous.solved_at.0) else {
            return;
        };
        if self.sequence <= previous.sequence
            || self.topology != previous.topology
            || self.source != previous.source
            || self
                .observed_at
                .0
                .checked_since(previous.observed_at.0)
                .is_none_or(|gap| gap > MAX_GAP)
            || dt.is_zero()
            || dt > MAX_GAP
        {
            return;
        }
        let scale = dt.as_secs_f32().recip();
        let linear = (self.position - previous.position).scale(scale);
        let [x, y, z, w] = (self.orientation * previous.orientation.inverse()).xyzw();
        let axis = Vector::new(x, y, z);
        let len = axis.length();
        let angle_scale = if len <= f32::EPSILON {
            2.0
        } else {
            2.0 * len.atan2(w.abs()) / len
        };
        let angular = axis.scale(angle_scale * w.signum() * scale);
        if linear.0.into_iter().chain(angular.0).all(f32::is_finite) {
            state.linear_velocity = linear;
            state.angular_velocity = angular;
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct GameRouting {
    epoch: ProfileEpoch,
    offsets: GameOffsets,
}

#[derive(Debug)]
pub(crate) struct GameRoutingState {
    saved: GameRouting,
    draft: Option<GameOffsets>,
}

impl GameRoutingState {
    pub(crate) fn new((epoch, offsets): (ProfileEpoch, GameOffsets)) -> Self {
        Self {
            saved: GameRouting { epoch, offsets },
            draft: None,
        }
    }

    pub(crate) fn effective(&self) -> GameRouting {
        if !self.saved.offsets.enabled {
            return GameRouting::default();
        }
        GameRouting {
            epoch: self.saved.epoch,
            offsets: self.draft.unwrap_or(self.saved.offsets),
        }
    }

    pub(crate) fn sync(&mut self, saved: (ProfileEpoch, GameOffsets)) -> bool {
        let next = Self::new(saved);
        if self.saved == next.saved {
            return false;
        }
        let changed = self.effective() != next.effective();
        *self = next;
        changed
    }

    pub(crate) fn preview(
        &mut self,
        epoch: ProfileEpoch,
        offsets: Option<GameOffsets>,
    ) -> Result<bool, CommandError> {
        if epoch != self.saved.epoch {
            return Err(CommandError::StaleEpoch);
        }
        if offsets.is_some_and(|value| !value.is_valid()) {
            return Err(CommandError::Precondition("invalid game offsets"));
        }
        let previous = self.effective();
        self.draft = offsets.filter(|value| value.enabled && self.saved.offsets.enabled);
        Ok(previous != self.effective())
    }
}

impl GameRouting {
    pub(crate) fn apply_driver(
        &self,
        frame: &mut PoseFrame,
        routes: &[u8; BONE_COUNT],
        fallback: &FallbackFrameMeta,
        history: &mut LimbHistory,
    ) {
        let mapped = self.apply(frame, routes, RoutingOutput::Driver, &fallback.game_wrists);
        if fallback.tracking_paused || history.reset_generation != fallback.full_reset_generation {
            history.samples = Default::default();
            history.reset_generation = fallback.full_reset_generation;
        }
        for (slot, bone) in mapped.into_iter().enumerate() {
            let previous = history.samples[slot].take();
            let Some(bone) = bone else { continue };
            let wrist = fallback.game_wrists.get(slot).and_then(Option::as_ref);
            let state = &mut frame.bones[bone.index()];
            let current = LimbSample {
                sequence: frame.sequence,
                topology: frame.topology_revision,
                solved_at: frame.solved_at,
                source: wrist.map(|w| w.source),
                observed_at: wrist.map_or(frame.solved_at, |w| w.at),
                position: state.tail,
                orientation: state.output_orientation,
            };
            current.set_velocity(previous.as_ref(), state);
            if !fallback.tracking_paused {
                history.samples[slot] = Some(current);
            }
        }
    }

    /// The caller owns a staged frame. Never move joints in the published physical pose.
    pub(super) fn apply(
        &self,
        frame: &mut PoseFrame,
        routes: &[u8; BONE_COUNT],
        output: RoutingOutput,
        wrists: &[Option<GameWrist>; 2],
    ) -> [Option<Bone>; 4] {
        let Self { epoch, offsets } = self;
        let mut mapped = [None; 4];
        if !offsets.enabled || frame.profile_epoch != *epoch || output == RoutingOutput::Vmc {
            return mapped;
        }
        let arms = offsets.proportions_enabled
            && (offsets.arm_percent != 100 || offsets.elbow_shift.0 != 0.0);
        let legs = offsets.proportions_enabled && offsets.knee_shift.0 != 0.0;
        if !arms && !legs && !offsets.points_enabled {
            return mapped;
        }
        for (bone, offset) in GAME_OFFSET_BONES.into_iter().zip(&offsets.points) {
            if routes[bone.index()] & output.bit() == 0 {
                continue;
            }
            let upper = &frame.bones[bone.index()];
            let arm = |side: usize, lower: Bone| {
                game_arm(
                    upper,
                    &frame.bones[lower.index()],
                    wrists[side].map(|w| w.position),
                    offsets.arm_percent,
                    offsets.elbow_shift,
                )
            };
            let leg =
                |lower: Bone| game_leg(upper, &frame.bones[lower.index()], offsets.knee_shift);
            let solved = match bone {
                Bone::LeftUpperArm if arms => Some((0, arm(0, Bone::LeftLowerArm))),
                Bone::RightUpperArm if arms => Some((1, arm(1, Bone::RightLowerArm))),
                Bone::LeftUpperLeg if legs => Some((2, leg(Bone::LeftLowerLeg))),
                Bone::RightUpperLeg if legs => Some((3, leg(Bone::RightLowerLeg))),
                _ => None,
            };
            if let Some((slot, Ok(mut corrected))) = solved {
                if offsets.points_enabled {
                    corrected.tail = offset.position(&corrected);
                }
                frame.bones[bone.index()] = corrected;
                mapped[slot] = Some(bone);
                continue;
            }
            if !offsets.points_enabled || *offset == BindingOffset::default() {
                continue;
            }
            let state = &mut frame.bones[bone.index()];
            let r = offset.displacement(state);
            state.tail = state.tail + r;
            state.linear_velocity = state.linear_velocity + state.angular_velocity.cross(r);
        }
        mapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Metres, MonoTime};

    const ARM: usize = Bone::LeftUpperArm.index();

    fn bent_arm(sequence: u64, angle: f32) -> (PoseFrame, FallbackFrameMeta) {
        let solved_at = PoseTime(MonoTime::from_elapsed(Duration::from_millis(sequence * 10)));
        let mut frame = PoseFrame {
            sequence,
            profile_epoch: ProfileEpoch(3),
            topology_revision: Revision(2),
            solved_at,
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, angle);
        let elbow = turn.rotate_point(Point::new(0.0, -0.3, 0.0));
        let wrist = turn.rotate_point(Point::new(0.3, -0.3, 0.0));
        let mut upper = BoneState::new(Point::ORIGIN, elbow, turn.into_space());
        upper.output_orientation = turn * Rotation::from_axis_angle(Vector::Y, 0.7);
        upper.linear_velocity = Vector::Y;
        upper.angular_velocity = Vector::X;
        let lower = BoneState::new(elbow, wrist, Rotation::IDENTITY);
        frame.bones[ARM] = upper;
        frame.bones[Bone::LeftLowerArm.index()] = lower;
        frame.bones[Bone::LeftHand.index()] = lower;
        frame.bones[Bone::RightUpperArm.index()] = upper;
        frame.bones[Bone::RightLowerArm.index()] = lower;
        let target = GameWrist {
            position: wrist,
            source: TrackerKey {
                slot: 1,
                generation: std::num::NonZeroU64::MIN,
            },
            at: solved_at,
        };
        let meta = FallbackFrameMeta {
            game_wrists: [Some(target); 2],
            fallback_hands: [Some(lower); 2],
            ..Default::default()
        };
        (frame, meta)
    }

    fn arm_routing() -> (GameRouting, [u8; BONE_COUNT]) {
        let mut routes = [0; BONE_COUNT];
        routes[ARM] = RoutingOutput::Driver.bit() | RoutingOutput::VrChat.bit();
        let mut offsets = GameOffsets {
            enabled: true,
            arm_percent: 110,
            ..Default::default()
        };
        offsets.points[6].forward = Metres(0.04);
        (
            GameRouting {
                epoch: ProfileEpoch(3),
                offsets,
            },
            routes,
        )
    }

    #[test]
    fn only_routed_elbow_moves_and_binding_distance_is_not_scaled() {
        let (physical, meta) = bent_arm(1, 0.0);
        let (mut game, routes) = arm_routing();
        let mut osc = physical;
        game.apply(&mut osc, &routes, RoutingOutput::VrChat, &meta.game_wrists);
        let arm = osc.bones[ARM];
        assert!((arm.tail.0[2] + 0.04).abs() < 1e-6);
        let elbow = arm.tail + Vector::Z.scale(0.04);
        assert!((elbow.distance(Point::ORIGIN) - 0.33).abs() < 1e-6);
        assert!((elbow.distance(Point::new(0.3, -0.3, 0.0)) - 0.33).abs() < 1e-6);
        assert_ne!(arm.rotation, physical.bones[ARM].rotation);
        assert_ne!(
            arm.output_orientation,
            physical.bones[ARM].output_orientation
        );
        let mut driver = physical;
        game.apply_driver(&mut driver, &routes, &meta, &mut LimbHistory::default());
        assert_eq!(driver.bones[ARM].tail, arm.tail);
        assert_eq!(driver.bones[ARM].rotation, arm.rotation);
        assert_eq!(driver.bones[ARM].output_orientation, arm.output_orientation);
        driver.bones[ARM] = physical.bones[ARM];
        osc.bones[ARM] = physical.bones[ARM];
        assert_eq!(driver.bones, physical.bones);
        assert_eq!(osc.bones, physical.bones);

        let mut expected = physical;
        expected.bones[ARM].tail = Point::new(0.0, -0.3, -0.04);
        expected.bones[ARM].linear_velocity = Vector::new(0.0, 1.04, 0.0);
        for (percent, target) in [
            (100, meta.game_wrists[0]),
            (110, None),
            (
                110,
                Some(GameWrist {
                    position: Point::new(1.0, 0.0, 0.0),
                    ..meta.game_wrists[0].unwrap()
                }),
            ),
        ] {
            game.offsets.arm_percent = percent;
            let mut staged = physical;
            game.apply(&mut staged, &routes, RoutingOutput::Driver, &[target, None]);
            assert_eq!(staged.bones, expected.bones);
        }
    }

    #[test]
    fn elbow_shift_at_natural_reach_needs_a_wrist_but_binding_does_not() {
        let (physical, meta) = bent_arm(1, 0.0);
        let (mut game, routes) = arm_routing();
        game.offsets.arm_percent = 100;
        game.offsets.elbow_shift = Metres(0.02);
        let mut staged = physical;
        game.apply(
            &mut staged,
            &routes,
            RoutingOutput::VrChat,
            &meta.game_wrists,
        );
        let elbow = staged.bones[ARM].tail + Vector::Z.scale(0.04);
        assert!((elbow.distance(Point::ORIGIN) - 0.28).abs() < 1e-6);
        assert!((elbow.distance(Point::new(0.3, -0.3, 0.0)) - 0.32).abs() < 1e-6);

        let mut staged = physical;
        game.apply(&mut staged, &routes, RoutingOutput::VrChat, &[None; 2]);
        assert_eq!(staged.bones[ARM].tail, Point::new(0.0, -0.3, -0.04));
        assert_eq!(staged.bones[ARM].rotation, physical.bones[ARM].rotation);
    }

    fn bent_leg(sequence: u64, angle: f32) -> PoseFrame {
        let (mut frame, _) = bent_arm(sequence, angle);
        frame.bones[Bone::LeftUpperLeg.index()] = frame.bones[ARM];
        frame.bones[Bone::LeftLowerLeg.index()] = frame.bones[Bone::LeftLowerArm.index()];
        frame
    }

    #[test]
    fn driver_and_osc_bind_once_along_the_adjusted_thigh() {
        use crate::bridges::pose::encode_vrchat;
        use dangofbt_protocol::osc::{self, OscArg, OscPacket};
        use dangofbt_protocol::solarxr::{self, BoneMask, DriverMessage, DriverOutgoing};

        let physical = bent_leg(1, 0.0);
        let knee = Bone::LeftUpperLeg;
        let mut routes = [0; BONE_COUNT];
        routes[knee.index()] = RoutingOutput::Driver.bit() | RoutingOutput::VrChat.bit();
        let mut game = GameRouting {
            epoch: physical.profile_epoch,
            offsets: GameOffsets {
                enabled: true,
                knee_shift: Metres(0.03),
                ..Default::default()
            },
        };
        game.offsets.points[3].up = Metres(0.04);
        for (proportions, points) in [(true, true), (false, true), (true, false), (false, false)] {
            game.offsets.proportions_enabled = proportions;
            game.offsets.points_enabled = points;
            let mut driver = physical;
            game.apply_driver(
                &mut driver,
                &routes,
                &FallbackFrameMeta::default(),
                &mut LimbHistory::default(),
            );
            let packet = solarxr::encode_driver_messages(&[DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate {
                    pose: Some(&driver),
                    mask: BoneMask::all(),
                    sync: None,
                    fallback_hands: [None; 2],
                    fallback_arms: [None; 2],
                },
            }]);
            let messages = solarxr::decode_driver_messages(&packet).unwrap();
            let solarxr::DecodedDriverMessage::SkeletonUpdate { bones, .. } = &messages[0].message
            else {
                panic!("expected skeleton");
            };
            let [x, y, z] = bones.iter().find(|b| b.bone == knee).unwrap().tail.unwrap();
            let tracker = Point::new(x, y, z);
            let thigh = if proportions { 0.27 } else { 0.3 };
            let shin = if proportions { 0.33 } else { 0.3 };
            let radius = if points { thigh - 0.04 } else { thigh };
            assert!((tracker.distance(Point::ORIGIN) - radius).abs() < 1e-6);
            let joint = Point::ORIGIN + (tracker - Point::ORIGIN).scale(thigh / radius);
            let ankle = physical.bones[Bone::LeftLowerLeg.index()].tail;
            assert!((joint.distance(ankle) - shin).abs() < 1e-6);

            let mut osc = physical;
            game.apply(&mut osc, &routes, RoutingOutput::VrChat, &[None; 2]);
            let mut bytes = Vec::new();
            encode_vrchat(&osc, &routes, true, |_, b| b.tail, &mut bytes).unwrap();
            let OscPacket::Bundle(bundle) = osc::decode(&bytes).unwrap() else {
                panic!("expected tracking bundle");
            };
            assert!(
                bundle
                    .contents
                    .iter()
                    .any(|p| matches!(p, OscPacket::Message(m)
                        if m.address == "/tracking/trackers/4/position"
                            && m.args == [x, y, -z].map(OscArg::Float)
                    ))
            );
            assert_eq!(
                osc.bones[knee.index()].rotation,
                driver.bones[knee.index()].rotation
            );
            if !proportions && !points {
                assert_eq!(osc.bones, physical.bones);
                assert_eq!(driver.bones, physical.bones);
            }
        }
    }

    #[test]
    fn knee_velocity_tracks_the_bound_point_and_restarts_after_reset() {
        let (mut game, mut routes) = arm_routing();
        let knee = Bone::LeftUpperLeg.index();
        routes[knee] = RoutingOutput::Driver.bit();
        game.offsets.knee_shift = Metres(0.03);
        game.offsets.points[3].up = Metres(0.04);
        let mut history = LimbHistory::default();
        let mut meta = FallbackFrameMeta::default();
        let mut first = bent_leg(1, 0.0);
        game.apply_driver(&mut first, &routes, &meta, &mut history);
        assert_eq!(first.bones[knee].linear_velocity, Vector::ZERO);
        let mut second = bent_leg(2, 0.1);
        game.apply_driver(&mut second, &routes, &meta, &mut history);
        let linear = (second.bones[knee].tail - first.bones[knee].tail).scale(100.0);
        assert!((second.bones[knee].linear_velocity - linear).length() < 1e-4);
        assert!((second.bones[knee].angular_velocity - Vector::Z.scale(10.0)).length() < 1e-4);
        meta.full_reset_generation += 1;
        let mut third = bent_leg(3, 0.2);
        game.apply_driver(&mut third, &routes, &meta, &mut history);
        assert_eq!(third.bones[knee].linear_velocity, Vector::ZERO);
        assert_eq!(third.bones[knee].angular_velocity, Vector::ZERO);
    }

    #[test]
    fn mapped_velocity_uses_final_tracker_and_solve_interval() {
        let (mut game, routes) = arm_routing();
        game.offsets.points[6].up = Metres(0.05);
        let mut history = LimbHistory::default();
        let (mut first, meta) = bent_arm(1, 0.0);
        game.apply_driver(&mut first, &routes, &meta, &mut history);
        assert_eq!(first.bones[ARM].linear_velocity, Vector::ZERO);
        assert_eq!(first.bones[ARM].angular_velocity, Vector::ZERO);
        let (mut second, mut meta) = bent_arm(2, 0.1);
        meta.game_wrists[0].as_mut().unwrap().at = first.solved_at;
        game.apply_driver(&mut second, &routes, &meta, &mut history);
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, 0.1);
        let start = first.bones[ARM].tail;
        let linear = (turn.rotate_point(start) - start).scale(100.0);
        assert!((second.bones[ARM].linear_velocity - linear).length() < 1e-4);
        assert!((second.bones[ARM].angular_velocity - Vector::Z.scale(10.0)).length() < 1e-4);
    }

    #[test]
    fn lost_targets_and_discontinuities_restart_mapped_velocity() {
        let (game, routes) = arm_routing();
        let (first, first_meta) = bent_arm(1, 0.0);
        let (second, meta) = bent_arm(2, 0.1);
        let start = || {
            let mut history = LimbHistory::default();
            let mut frame = first;
            game.apply_driver(&mut frame, &routes, &first_meta, &mut history);
            history
        };
        let check = |mut frame: PoseFrame, meta: &FallbackFrameMeta, mut history: LimbHistory| {
            game.apply_driver(&mut frame, &routes, meta, &mut history);
            assert_eq!(frame.bones[ARM].linear_velocity, Vector::ZERO);
            assert_eq!(frame.bones[ARM].angular_velocity, Vector::ZERO);
        };

        let mut switched = meta;
        switched.game_wrists[0].as_mut().unwrap().source.slot += 1;
        check(second, &switched, start());
        let mut reset = meta;
        reset.full_reset_generation += 1;
        check(second, &reset, start());
        let mut repeated = second;
        repeated.solved_at = first.solved_at;
        check(repeated, &meta, start());
        let mut reassigned = second;
        reassigned.topology_revision = Revision(4);
        check(reassigned, &meta, start());
        let (late, late_meta) = bent_arm(20, 0.1);
        check(late, &late_meta, start());

        let mut missing = meta;
        missing.game_wrists[0] = None;
        let mut paused = meta;
        paused.tracking_paused = true;
        for (active, sample) in [
            (&routes, &missing),
            (&routes, &paused),
            (&[0; BONE_COUNT], &meta),
        ] {
            let mut history = start();
            let mut frame = second;
            game.apply_driver(&mut frame, active, sample, &mut history);
            let (recovered, recovered_meta) = bent_arm(3, 0.2);
            check(recovered, &recovered_meta, history);
        }
    }

    #[test]
    fn paused_preview_repositions_the_same_pose_without_motion() {
        let (saved, routes) = arm_routing();
        let mut state = GameRoutingState::new((saved.epoch, saved.offsets));
        let (mut physical, mut meta) = bent_arm(1, 0.0);
        physical.bones[ARM].linear_velocity = Vector::ZERO;
        physical.bones[ARM].angular_velocity = Vector::ZERO;
        meta.tracking_paused = true;
        meta.game_wrists = [None; 2];
        let mut draft = saved.offsets;
        draft.points[6].forward = Metres(-0.02);
        let mut history = LimbHistory::default();
        for (preview, z) in [(Some(draft), 0.02), (None, -0.04)] {
            state.preview(saved.epoch, preview).unwrap();
            let mut frame = physical;
            state
                .effective()
                .apply_driver(&mut frame, &routes, &meta, &mut history);
            let arm = frame.bones[ARM];
            assert_eq!(arm.tail, Point::new(0.0, -0.3, z));
            assert_eq!(arm.linear_velocity, Vector::ZERO);
        }
    }

    #[test]
    fn preview_changes_only_effective_output_and_expires_on_profile_switch() {
        let (saved, _) = arm_routing();
        let mut state = GameRoutingState::new((saved.epoch, saved.offsets));
        let mut draft = saved.offsets;
        draft.arm_percent = 115;
        assert!(state.preview(saved.epoch, Some(draft)).unwrap());
        assert!(!state.preview(saved.epoch, Some(draft)).unwrap());
        assert!(!state.sync((saved.epoch, draft)));
        assert!(!state.preview(saved.epoch, None).unwrap());
        assert_eq!(state.effective().offsets, draft);

        assert!(state.preview(saved.epoch, Some(saved.offsets)).unwrap());
        let next = ProfileEpoch(saved.epoch.0 + 1);
        assert!(state.sync((next, draft)));
        assert_eq!(state.effective().offsets, draft);
        assert_eq!(state.effective().epoch, next);
        assert!(state.preview(saved.epoch, None).is_err());
    }

    #[test]
    fn rotating_point_has_tangential_velocity_but_an_edit_is_not_motion() {
        let mut physical = PoseFrame {
            sequence: 17,
            profile_epoch: ProfileEpoch(3),
            topology_revision: Revision(2),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let knee = Bone::LeftUpperLeg.index();
        let mut routes = [0; BONE_COUNT];
        routes[knee] = RoutingOutput::Driver.bit() | RoutingOutput::Vmc.bit();
        let mut offsets = GameOffsets {
            enabled: true,
            ..Default::default()
        };
        offsets.points[3].up = Metres(0.04);
        offsets.points[1].forward = Metres(0.05);
        let game = GameRouting {
            epoch: physical.profile_epoch,
            offsets,
        };
        physical.bones[knee].linear_velocity = Vector::X;
        let mut still = physical;
        game.apply(&mut still, &routes, RoutingOutput::Driver, &[None; 2]);
        assert_eq!(still.bones[knee].linear_velocity, Vector::X);
        physical.bones[knee].angular_velocity = Vector::new(2.0, 0.0, 0.0);
        let mut shifted = physical;
        game.apply(&mut shifted, &routes, RoutingOutput::Driver, &[None; 2]);
        let mut expected = physical;
        expected.bones[knee].tail = Point::new(0.0, 0.04, 0.0);
        expected.bones[knee].linear_velocity = Vector::new(1.0, 0.0, 0.08);
        assert_eq!(shifted.bones, expected.bones);
        for output in [RoutingOutput::VrChat, RoutingOutput::Vmc] {
            let mut bypass = physical;
            game.apply(&mut bypass, &routes, output, &[None; 2]);
            assert_eq!(bypass.bones, physical.bones);
        }
        let mut previous = physical;
        previous.profile_epoch = ProfileEpoch(2);
        game.apply(&mut previous, &routes, RoutingOutput::Driver, &[None; 2]);
        assert_eq!(previous.bones, physical.bones);
    }
}
