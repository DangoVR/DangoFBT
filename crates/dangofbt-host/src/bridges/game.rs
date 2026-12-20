use std::collections::BTreeMap;
use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, BindingOffset, Bone, BoneSpace, BoneState, CommandError, FallbackFrameMeta,
    GAME_OFFSET_BONES, GameOffsets, GameProportions, GameSupport, GameWrist, Point, PoseFrame,
    PoseTime, ProfileEpoch, Revision, Rotation, RoutingOutput, TrackerKey, Vector, WorldSpace,
    game_pose,
};

#[derive(Default)]
pub(crate) struct LimbHistory {
    reset_generation: u64,
    samples: [Option<LimbSample>; GAME_OFFSET_BONES.len()],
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

#[derive(Debug, Default)]
pub(crate) struct GameRoutingState {
    saved: GameRouting,
    avatars: BTreeMap<String, GameProportions>,
    pub(crate) avatar_info: bool,
    selected: Option<GameProportions>,
    draft: Option<GameOffsets>,
}

impl GameRoutingState {
    pub(super) fn avatar_changed(&mut self, id: Option<&str>) {
        self.selected = id
            .filter(|_| self.avatar_info)
            .and_then(|id| self.avatars.get(id).copied());
        self.draft = None;
    }

    pub(crate) fn effective(&self) -> GameRouting {
        if !self.saved.offsets.enabled {
            return GameRouting::default();
        }
        GameRouting {
            epoch: self.saved.epoch,
            offsets: self.draft.unwrap_or_else(|| match self.selected {
                Some(value) => self.saved.offsets.with_proportions(value),
                None => self.saved.offsets,
            }),
        }
    }

    pub(crate) fn sync(
        &mut self,
        (epoch, offsets): (ProfileEpoch, GameOffsets),
        (avatars, avatar_info): (&BTreeMap<String, GameProportions>, bool),
        id: Option<&str>,
    ) -> bool {
        let previous = self.effective();
        let saved = GameRouting { epoch, offsets };
        let changed = &self.avatars != avatars;
        if changed {
            self.avatars.clone_from(avatars);
        }
        if self.saved != saved || self.avatar_info != avatar_info {
            self.saved = saved;
            self.avatar_info = avatar_info;
            self.draft = None;
        } else if !changed {
            return false;
        }
        let selected = id
            .filter(|_| avatar_info)
            .and_then(|id| avatars.get(id).copied());
        if self.selected != selected {
            self.selected = selected;
            self.draft = None;
        }
        previous != self.effective()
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
        let mapped = self.apply(
            frame,
            routes,
            RoutingOutput::Driver,
            &fallback.game_wrists,
            fallback.game_support,
        );
        if fallback.tracking_paused || history.reset_generation != fallback.full_reset_generation {
            history.samples = Default::default();
            history.reset_generation = fallback.full_reset_generation;
        }
        for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
            let previous = history.samples[slot].take();
            if !mapped[slot] {
                continue;
            }
            let wrist = match bone {
                Bone::LeftUpperArm => fallback.game_wrists[0],
                Bone::RightUpperArm => fallback.game_wrists[1],
                _ => None,
            };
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
        support: [GameSupport; 2],
    ) -> [bool; GAME_OFFSET_BONES.len()] {
        let Self { epoch, offsets } = self;
        let mut mapped = [false; GAME_OFFSET_BONES.len()];
        if !offsets.enabled || frame.profile_epoch != *epoch || output == RoutingOutput::Vmc {
            return mapped;
        }
        let proportions = offsets.proportions();
        let retarget = offsets.proportions_enabled && proportions != GameProportions::default();
        if !retarget && !offsets.points_enabled {
            return mapped;
        }
        let pose = retarget.then(|| {
            game_pose(
                &frame.bones,
                wrists.map(|w| w.map(|w| w.position)),
                support,
                proportions,
            )
        });
        for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
            if routes[bone.index()] & output.bit() == 0 {
                continue;
            }
            let state = &mut frame.bones[bone.index()];
            if let Some(pose) = &pose {
                let adjusted = |index: usize| matches!(pose.limbs[index], Ok(Some(_)));
                mapped[slot] = match bone {
                    Bone::LeftUpperArm => adjusted(0),
                    Bone::RightUpperArm => adjusted(1),
                    Bone::LeftUpperLeg => adjusted(2),
                    Bone::RightUpperLeg => adjusted(3),
                    _ => pose.spine.is_some(),
                };
                *state = pose.points[slot];
            }
            let offset = offsets.points[slot];
            if offsets.points_enabled && offset != BindingOffset::default() {
                let r = offset.displacement(state);
                state.tail = state.tail + r;
                if !mapped[slot] {
                    state.linear_velocity = state.linear_velocity + state.angular_velocity.cross(r);
                }
            }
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
        game.apply(
            &mut osc,
            &routes,
            RoutingOutput::VrChat,
            &meta.game_wrists,
            meta.game_support,
        );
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
        for (percent, target) in [(100, meta.game_wrists[0]), (110, None)] {
            game.offsets.arm_percent = percent;
            let mut staged = physical;
            game.apply(
                &mut staged,
                &routes,
                RoutingOutput::Driver,
                &[target, None],
                meta.game_support,
            );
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
            meta.game_support,
        );
        let elbow = staged.bones[ARM].tail + Vector::Z.scale(0.04);
        assert!((elbow.distance(Point::ORIGIN) - 0.28).abs() < 1e-6);
        assert!((elbow.distance(Point::new(0.3, -0.3, 0.0)) - 0.32).abs() < 1e-6);

        let mut staged = physical;
        game.apply(
            &mut staged,
            &routes,
            RoutingOutput::VrChat,
            &[None; 2],
            meta.game_support,
        );
        assert_eq!(staged.bones[ARM].tail, Point::new(0.0, -0.3, -0.04));
        assert_eq!(staged.bones[ARM].rotation, physical.bones[ARM].rotation);
    }

    fn bent_leg(sequence: u64, angle: f32) -> PoseFrame {
        let (mut frame, _) = bent_arm(sequence, angle);
        frame.bones[Bone::LeftUpperLeg.index()] = frame.bones[ARM];
        frame.bones[Bone::LeftLowerLeg.index()] = frame.bones[Bone::LeftLowerArm.index()];
        frame
    }

    fn shared_tracker_position(
        driver: &PoseFrame,
        osc: &PoseFrame,
        routes: &[u8; BONE_COUNT],
        bone: Bone,
        address: &str,
    ) -> Point<WorldSpace> {
        use crate::bridges::pose::encode_vrchat;
        use dangofbt_protocol::osc::{self, OscArg, OscPacket};
        use dangofbt_protocol::solarxr::{self, BoneMask, DriverMessage, DriverOutgoing};

        let packet = solarxr::encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletonUpdate {
                pose: Some(driver),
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
        let wire = bones.iter().find(|b| b.bone == bone).unwrap();
        let state = &driver.bones[bone.index()];
        assert_eq!(wire.linear_velocity, Some(state.linear_velocity.0));
        assert_eq!(wire.angular_velocity, Some(state.angular_velocity.0));
        let [x, y, z] = wire.tail.unwrap();
        let mut bytes = Vec::new();
        encode_vrchat(osc, routes, true, |_, b| b.tail, &mut bytes).unwrap();
        let OscPacket::Bundle(bundle) = osc::decode(&bytes).unwrap() else {
            panic!("expected tracking bundle");
        };
        assert!(
            bundle
                .contents
                .iter()
                .any(|p| matches!(p, OscPacket::Message(m)
                    if m.address == address && m.args == [x, y, -z].map(OscArg::Float)
                ))
        );
        Point::new(x, y, z)
    }

    #[test]
    fn driver_and_osc_keep_the_elbow_stable_across_reach_and_pole_crossings() {
        let (mut game, routes) = arm_routing();
        game.offsets.arm_percent = 105;
        game.offsets.elbow_shift = Metres(0.031);
        game.offsets.points[6] = BindingOffset::default();
        let elbow = Point::new(0.0, -0.235, 0.0);
        let wrist = Point::new(0.0, -0.469, 0.0);
        let max_reach = Point::new(0.0, -0.49245, 0.0);
        for (center, step) in [
            (max_reach, Vector::Y.scale(0.0002)),
            (max_reach + Vector::X.scale(0.01), Vector::Y.scale(0.0002)),
            (wrist, Vector::X.scale(0.0006)),
        ] {
            let mut history = LimbHistory::default();
            let mut previous = None;
            for sequence in 1..=9 {
                let (mut driver, mut meta) = bent_arm(sequence, 0.0);
                driver.bones[ARM] = BoneState::new(Point::ORIGIN, elbow, Rotation::IDENTITY);
                driver.bones[Bone::LeftLowerArm.index()] =
                    BoneState::new(elbow, wrist, Rotation::IDENTITY);
                let target = center + step.scale(sequence as f32 - 5.0);
                meta.game_wrists[0].as_mut().unwrap().position = target;
                let mut osc = driver;
                game.apply_driver(&mut driver, &routes, &meta, &mut history);
                game.apply(
                    &mut osc,
                    &routes,
                    RoutingOutput::VrChat,
                    &meta.game_wrists,
                    meta.game_support,
                );
                let tracker = shared_tracker_position(
                    &driver,
                    &osc,
                    &routes,
                    Bone::LeftUpperArm,
                    "/tracking/trackers/7/position",
                );
                assert!((tracker.distance(Point::ORIGIN) - 0.21575).abs() < 1e-5);
                if let Some(last) = previous {
                    assert!(tracker.distance(last) < 0.005, "{last:?} -> {tracker:?}");
                }
                let arm = driver.bones[ARM];
                assert!(arm.linear_velocity.length() < 0.5, "{target:?}: {arm:?}");
                assert!(arm.angular_velocity.length() < 3.0, "{target:?}: {arm:?}");
                previous = Some(tracker);
            }
        }
    }

    #[test]
    fn driver_and_osc_keep_both_elbows_extended_past_reach() {
        let (physical, mut meta) = bent_arm(1, 0.0);
        let (mut game, mut routes) = arm_routing();
        game.offsets.elbow_shift = Metres(0.031);
        game.offsets.points_enabled = false;
        let right = Bone::RightUpperArm.index();
        routes[right] = routes[ARM];
        meta.game_wrists[0].as_mut().unwrap().position = Point::new(-0.70, 0.0, 0.0);
        meta.game_wrists[1].as_mut().unwrap().position = Point::new(0.71, 0.0, 0.0);
        let mut driver = physical;
        game.apply_driver(&mut driver, &routes, &meta, &mut LimbHistory::default());
        let mut osc = physical;
        game.apply(
            &mut osc,
            &routes,
            RoutingOutput::VrChat,
            &meta.game_wrists,
            meta.game_support,
        );
        for (bone, path, x) in [
            (Bone::LeftUpperArm, "/tracking/trackers/7/position", -0.299),
            (Bone::RightUpperArm, "/tracking/trackers/8/position", 0.299),
        ] {
            let tracker = shared_tracker_position(&driver, &osc, &routes, bone, path);
            assert!(tracker.distance(Point::new(x, 0.0, 0.0)) < 1e-5);
        }
        for pose in [driver, osc] {
            assert_eq!(
                pose.bones[Bone::LeftHand.index()],
                physical.bones[Bone::LeftHand.index()]
            );
        }
    }

    #[test]
    fn driver_and_osc_bind_once_along_the_adjusted_thigh() {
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
            let mut osc = physical;
            game.apply(
                &mut osc,
                &routes,
                RoutingOutput::VrChat,
                &[None; 2],
                Default::default(),
            );
            let tracker = shared_tracker_position(
                &driver,
                &osc,
                &routes,
                knee,
                "/tracking/trackers/4/position",
            );
            let thigh = if proportions { 0.27 } else { 0.3 };
            let shin = if proportions { 0.33 } else { 0.3 };
            let radius = if points { thigh - 0.04 } else { thigh };
            assert!((tracker.distance(Point::ORIGIN) - radius).abs() < 1e-6);
            let joint = Point::ORIGIN + (tracker - Point::ORIGIN).scale(thigh / radius);
            let ankle = physical.bones[Bone::LeftLowerLeg.index()].tail;
            assert!((joint.distance(ankle) - shin).abs() < 1e-6);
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

    fn standing(sequence: u64, dx: f32) -> PoseFrame {
        let (mut frame, _) = bent_arm(sequence, 0.0);
        let mut segment = |bone: Bone, x, top, bottom| {
            frame.bones[bone.index()] = BoneState::new(
                Point::new(dx + x, top, 0.0),
                Point::new(dx + x, bottom, 0.0),
                Rotation::IDENTITY,
            );
        };
        segment(Bone::UpperChest, 0.0, 1.5, 1.4);
        segment(Bone::LowerChest, 0.0, 1.4, 1.3);
        segment(Bone::UpperWaist, 0.0, 1.3, 1.2);
        segment(Bone::LowerWaist, 0.0, 1.2, 1.1);
        segment(Bone::Hip, 0.0, 1.1, 1.0);
        segment(Bone::LeftUpperLeg, -0.1, 1.0, 0.6);
        segment(Bone::LeftLowerLeg, -0.1, 0.6, 0.2);
        segment(Bone::LeftFoot, -0.1, 0.2, 0.1);
        segment(Bone::RightUpperLeg, 0.1, 1.0, 0.6);
        segment(Bone::RightLowerLeg, 0.1, 0.6, 0.2);
        segment(Bone::RightFoot, 0.1, 0.2, 0.1);
        frame
    }

    #[test]
    fn driver_and_osc_keep_shin_shift_and_bind_once_in_foot_space() {
        use dangofbt_domain::SkeletonProportions;

        let mut physical = standing(1, 0.0);
        let body = SkeletonProportions {
            lower_leg: 0.4,
            foot_shift: -0.048,
            foot_distance: 0.07,
            foot_length: 0.115,
            ..SkeletonProportions::DEFAULT
        };
        let shin = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::X, -0.35);
        let foot = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.5);
        let knee = physical.bones[Bone::LeftUpperLeg.index()].tail;
        let ankle = knee + shin.rotate_vector(body.tail_offset(Bone::LeftLowerLeg));
        let tip = ankle + foot.rotate_vector(body.tail_offset(Bone::LeftFoot));
        physical.bones[Bone::LeftLowerLeg.index()] = BoneState::new(knee, ankle, shin);
        physical.bones[Bone::LeftFoot.index()] = BoneState::new(ankle, tip, foot);

        let mut routes = [0; BONE_COUNT];
        routes[Bone::LeftFoot.index()] = RoutingOutput::Driver.bit() | RoutingOutput::VrChat.bit();
        let mut game = GameRouting {
            epoch: physical.profile_epoch,
            offsets: GameOffsets {
                enabled: true,
                hip_percent: 80,
                chest_shift: Metres(0.05),
                ..Default::default()
            },
        };
        game.offsets.points[1] = BindingOffset {
            up: Metres(0.038),
            forward: Metres(-0.03),
        };
        let mut meta = FallbackFrameMeta::default();
        for (support, x) in [(0.0, -0.08), (1.0, -0.1)] {
            meta.game_support[0].foot = support;
            for points in [false, true] {
                game.offsets.points_enabled = points;
                let mut driver = physical;
                game.apply_driver(&mut driver, &routes, &meta, &mut LimbHistory::default());
                let mut osc = physical;
                game.apply(
                    &mut osc,
                    &routes,
                    RoutingOutput::VrChat,
                    &meta.game_wrists,
                    meta.game_support,
                );
                let tracker = shared_tracker_position(
                    &driver,
                    &osc,
                    &routes,
                    Bone::LeftFoot,
                    "/tracking/trackers/2/position",
                );
                let mut expected = Point::new(x, 0.6, 0.0)
                    + shin.rotate_vector(Vector::new(0.0, -0.4, 0.048))
                    + foot.rotate_vector(Vector::new(0.0, -0.07, -0.115));
                if points {
                    expected = expected + foot.rotate_vector(Vector::new(0.0, 0.038, 0.03));
                }
                assert!(
                    tracker.distance(expected) < 1e-5,
                    "support={support} points={points} {tracker:?} != {expected:?}"
                );
            }
        }
    }

    #[test]
    fn both_routes_use_the_full_body_and_driver_velocity_follows_the_final_points() {
        let physical = standing(1, 0.0);
        let mut game = GameRouting {
            epoch: physical.profile_epoch,
            offsets: GameOffsets {
                enabled: true,
                leg_percent: 110,
                chest_shift: Metres(0.02),
                hip_percent: 120,
                knee_shift: Metres(0.03),
                ..Default::default()
            },
        };
        game.offsets.points[3].up = Metres(0.04);
        let mut routes = [0; BONE_COUNT];
        let sites = [
            Bone::Hip,
            Bone::UpperChest,
            Bone::LeftFoot,
            Bone::LeftUpperLeg,
        ];
        for bone in sites {
            routes[bone.index()] = RoutingOutput::Driver.bit();
        }
        let knee = Bone::LeftUpperLeg.index();
        routes[knee] |= RoutingOutput::VrChat.bit();
        let mut history = LimbHistory::default();
        let mut meta = FallbackFrameMeta::default();
        let mut driver = physical;
        game.apply_driver(&mut driver, &routes, &meta, &mut history);
        for (bone, expected) in sites.into_iter().zip([
            Point::new(0.0, 1.08, 0.0),
            Point::new(0.0, 1.41, 0.0),
            Point::new(-0.12, 0.1, 0.0),
            Point::new(-0.12, 0.71, 0.0),
        ]) {
            let state = driver.bones[bone.index()];
            assert!(state.tail.distance(expected) < 1e-5, "{bone:?}");
            assert_eq!(state.linear_velocity, Vector::ZERO);
        }
        let mut next = standing(2, 0.01);
        game.apply_driver(&mut next, &routes, &meta, &mut history);
        for bone in sites {
            let state = next.bones[bone.index()];
            assert!(
                (state.linear_velocity - Vector::X).length() < 1e-4,
                "{bone:?}"
            );
            assert!(state.angular_velocity.length() < 1e-4);
        }
        for foot in [0.0, 1.0] {
            meta.game_support[0].foot = foot;
            let mut osc = physical;
            game.apply(
                &mut osc,
                &routes,
                RoutingOutput::VrChat,
                &meta.game_wrists,
                meta.game_support,
            );
            let mut staged = physical;
            game.apply_driver(&mut staged, &routes, &meta, &mut history);
            assert_eq!(osc.bones[knee].tail, staged.bones[knee].tail);
            let foot_index = Bone::LeftFoot.index();
            if foot == 1.0 {
                let planted = staged.bones[foot_index].tail;
                assert!(planted.distance(physical.bones[foot_index].tail) < 0.001);
                assert_ne!(osc.bones[knee].tail, driver.bones[knee].tail);
            } else {
                assert_eq!(osc.bones[knee].tail, driver.bones[knee].tail);
            }
            osc.bones[knee] = physical.bones[knee];
            assert_eq!(osc.bones, physical.bones);
        }
    }

    #[test]
    fn recovered_avatar_uses_the_active_profile_and_target_loss_drops_overrides() {
        use crate::bridges::VrchatOscSharedState;

        let osc = VrchatOscSharedState::default();
        let (saved, _) = arm_routing();
        let mut avatars = BTreeMap::from([("avtr_A".to_owned(), GameProportions::default())]);
        let sync = |epoch, avatars: &BTreeMap<String, GameProportions>| {
            osc.with_game(|game, id| game.sync((epoch, saved.offsets), (avatars, true), id));
        };
        let effective = || osc.with_game(|game, _| game.effective().offsets);
        let udp = "127.0.0.1:9000".parse().unwrap();
        let query = "127.0.0.1:9010".parse().unwrap();
        osc.set_started(9001, udp, true);
        sync(saved.epoch, &avatars);
        osc.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 1);
        osc.recover_avatar(|_| Some("avtr_A".into()));
        assert_eq!(effective().arm_percent, 100);
        assert_eq!(effective().points, saved.offsets.points);
        let draft = GameOffsets {
            arm_percent: 85,
            ..saved.offsets
        };
        osc.with_game(|game, _| game.preview(saved.epoch, Some(draft)).unwrap());
        sync(saved.epoch, &avatars);
        assert_eq!(effective(), draft);
        avatars.get_mut("avtr_A").unwrap().arm_percent = 115;
        let next = ProfileEpoch(saved.epoch.0 + 1);
        sync(next, &avatars);
        assert_eq!(effective().arm_percent, 115);
        osc.with_game(|game, _| game.preview(next, Some(draft)).unwrap());
        osc.prune_discovered_targets(100, 50);
        assert_eq!(effective(), saved.offsets);
        osc.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 101);
        osc.recover_avatar(|_| Some("avtr_A".into()));
        assert_eq!(effective().arm_percent, 115);
        osc.reset(false, false);
        assert_eq!(effective(), saved.offsets);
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
        let mut state = GameRoutingState {
            saved,
            ..Default::default()
        };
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
        let mut state = GameRoutingState {
            saved,
            ..Default::default()
        };
        let mut draft = saved.offsets;
        draft.arm_percent = 115;
        assert!(state.preview(saved.epoch, Some(draft)).unwrap());
        assert!(!state.preview(saved.epoch, Some(draft)).unwrap());
        let avatars = BTreeMap::new();
        assert!(!state.sync((saved.epoch, draft), (&avatars, false), None));
        assert!(!state.preview(saved.epoch, None).unwrap());
        assert_eq!(state.effective().offsets, draft);

        assert!(state.preview(saved.epoch, Some(saved.offsets)).unwrap());
        let next = ProfileEpoch(saved.epoch.0 + 1);
        assert!(state.sync((next, draft), (&avatars, false), None));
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
        let support = [GameSupport::default(); 2];
        game.apply(
            &mut still,
            &routes,
            RoutingOutput::Driver,
            &[None; 2],
            support,
        );
        assert_eq!(still.bones[knee].linear_velocity, Vector::X);
        physical.bones[knee].angular_velocity = Vector::new(2.0, 0.0, 0.0);
        let mut shifted = physical;
        game.apply(
            &mut shifted,
            &routes,
            RoutingOutput::Driver,
            &[None; 2],
            support,
        );
        let mut expected = physical;
        expected.bones[knee].tail = Point::new(0.0, 0.04, 0.0);
        expected.bones[knee].linear_velocity = Vector::new(1.0, 0.0, 0.08);
        assert_eq!(shifted.bones, expected.bones);
        for output in [RoutingOutput::VrChat, RoutingOutput::Vmc] {
            let mut bypass = physical;
            game.apply(&mut bypass, &routes, output, &[None; 2], support);
            assert_eq!(bypass.bones, physical.bones);
        }
        let mut previous = physical;
        previous.profile_epoch = ProfileEpoch(2);
        game.apply(
            &mut previous,
            &routes,
            RoutingOutput::Driver,
            &[None; 2],
            support,
        );
        assert_eq!(previous.bones, physical.bones);
    }
}
