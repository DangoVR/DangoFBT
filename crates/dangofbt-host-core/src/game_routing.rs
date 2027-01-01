//! Shared game-output retargeting and limb-velocity continuity across driver and VRChat bridges.

use std::collections::BTreeMap;
use std::time::Duration;

#[cfg(test)]
use dangofbt_domain::GameProportions;
use dangofbt_domain::{
    AnkleOffsetMode, BONE_COUNT, BindingOffset, Bone, BoneState, ChestOutputAnchor, CommandError,
    FallbackFrameMeta, FallbackHandAvailability, FootOutputAnchor, GAME_OFFSET_BONES, GameAvatar,
    GameOffsets, GameSupport, GameWrist, HipOutputAnchor, PoseFrame, PoseTime, ProfileEpoch,
    ROUTE_DRIVER, ROUTE_VRCHAT, Revision, Rotation, RoutingOutput, TrackerKey, Vector, WorldSpace,
    game_pose,
};

const MAX_GAP: Duration = Duration::from_millis(100);
const SUPPORT_SMOOTH_S: f32 = 0.060;
const LIFT_RELEASE_S: f32 = 0.010;
const VELOCITY_SMOOTH_S: f32 = 0.010;
const BODY_VELOCITY_STAGE_TAU_S: f32 = 0.025;

#[derive(Debug, Default)]
struct LimbHistory {
    key: Option<FrameKey>,
    smoothed_support: [GameSupport; 2],
    loaded_foot_y: [[f32; 2]; 2],
    points: [BoneState; GAME_OFFSET_BONES.len()],
    mapped: [bool; GAME_OFFSET_BONES.len()],
    samples: [Option<LimbSample>; GAME_OFFSET_BONES.len()],
    corrections: [Option<ElbowCorrection>; 2],
    #[cfg(test)]
    solves: usize,
}

/// Cache key identifying one solved frame and active game-offset configuration.
#[derive(Debug, PartialEq)]
pub struct FrameKey {
    game: GameRouting,
    sequence: u64,
    topology: Revision,
    solved_at: PoseTime,
    reset: u64,
    paused: bool,
    wrists: [Option<GameWrist>; 2],
    support: [GameSupport; 2],
}

#[derive(Debug)]
struct ElbowCorrection {
    started: PoseTime,
    displacement: Vector<WorldSpace>,
    swing: Rotation<WorldSpace, WorldSpace>,
    output_swing: Rotation<WorldSpace, WorldSpace>,
}

impl ElbowCorrection {
    fn apply(&self, now: PoseTime, state: &mut BoneState) -> bool {
        const FADE: Duration = Duration::from_millis(80);
        let Some(elapsed) = now.0.checked_since(self.started.0).filter(|dt| *dt < FADE) else {
            return false;
        };
        let weight = 1.0 - elapsed.as_secs_f32() / FADE.as_secs_f32();
        let swing = Rotation::IDENTITY.slerp(self.swing, weight);
        state.tail = state.tail + self.displacement.scale(weight);
        state.rotation = swing * state.rotation;
        state.geometric_orientation = swing * state.geometric_orientation;
        state.output_orientation =
            Rotation::IDENTITY.slerp(self.output_swing, weight) * state.output_orientation;
        true
    }
}

#[derive(Debug)]
struct LimbSample {
    solved_at: PoseTime,
    routes: u8,
    last_wrist: Option<(TrackerKey, PoseTime)>,
    tracking_wrist: bool,
    mapped: bool,
    has_velocity: bool,
    stage1_linear: Vector<WorldSpace>,
    stage1_angular: Vector<WorldSpace>,
    state: BoneState,
}

impl LimbSample {
    fn interval(&self, now: PoseTime, mask: u8, wrist: Option<GameWrist>) -> Option<Duration> {
        let dt = now.0.checked_since(self.solved_at.0)?;
        if self.routes != mask || dt.is_zero() || dt > MAX_GAP {
            return None;
        }
        if let (Some((source, at)), Some(new)) = (self.last_wrist, wrist) {
            let gap = new.at.0.checked_since(at.0)?;
            if source != new.source || (self.tracking_wrist && gap > MAX_GAP) {
                return None;
            }
        }
        Some(dt)
    }

    fn set_velocity(
        &self,
        bone: Bone,
        dt: Duration,
        state: &mut BoneState,
    ) -> (Vector<WorldSpace>, Vector<WorldSpace>) {
        let dt_s = dt.as_secs_f32();
        let scale = dt_s.recip();
        let raw_linear = (state.tail - self.state.tail).scale(scale);
        let [x, y, z, w] =
            (state.output_orientation * self.state.output_orientation.inverse()).xyzw();
        let axis = Vector::new(x, y, z);
        let len = axis.length();
        let angle_scale = if len <= f32::EPSILON {
            2.0
        } else {
            2.0 * len.atan2(w.abs()) / len
        };
        let raw_angular = axis.scale(angle_scale * w.signum() * scale);
        let is_arm = matches!(bone, Bone::LeftUpperArm | Bone::RightUpperArm);
        let (stage1_linear, stage1_angular, linear, angular) = if !self.has_velocity {
            (raw_linear, raw_angular, raw_linear, raw_angular)
        } else if is_arm {
            let smoothing = (dt_s / VELOCITY_SMOOTH_S).min(1.0);
            let linear = self.state.linear_velocity.lerp(raw_linear, smoothing);
            let angular = self.state.angular_velocity.lerp(raw_angular, smoothing);
            (linear, angular, linear, angular)
        } else {
            // Two-pole cascaded EMA damps 10-50 Hz finite-difference noise on torso and leg
            // virtual trackers before SteamVR multiplies velocity by photon-prediction lead.
            let alpha = 1.0 - (-dt_s / BODY_VELOCITY_STAGE_TAU_S).exp();
            let s1_lin = self.stage1_linear.lerp(raw_linear, alpha);
            let s1_ang = self.stage1_angular.lerp(raw_angular, alpha);
            let linear = self.state.linear_velocity.lerp(s1_lin, alpha);
            let angular = self.state.angular_velocity.lerp(s1_ang, alpha);
            (s1_lin, s1_ang, linear, angular)
        };
        if linear.0.into_iter().chain(angular.0).all(f32::is_finite) {
            state.linear_velocity = linear;
            state.angular_velocity = angular;
            (stage1_linear, stage1_angular)
        } else {
            (Vector::ZERO, Vector::ZERO)
        }
    }
}

/// Active profile epoch paired with the effective game offsets applied to output poses.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GameRouting {
    epoch: ProfileEpoch,
    offsets: GameOffsets,
}

/// Mutable game-routing state shared between solver updates, preview drafts, and output bridges.
#[derive(Debug, Default)]
pub struct GameRoutingState {
    saved: GameRouting,
    avatars: BTreeMap<String, GameAvatar>,
    pub avatar_info: bool,
    active_avatar_id: Option<String>,
    selected: Option<GameAvatar>,
    draft: Option<GameOffsets>,
    history: LimbHistory,
}

impl GameRoutingState {
    /// Updates the active avatar ID and clears cached poses and live preview drafts.
    pub fn avatar_changed(&mut self, id: Option<&str>) {
        self.invalidate_pose();
        self.active_avatar_id = id.map(str::to_owned);
        self.selected = id
            .filter(|_| self.avatar_info)
            .and_then(|id| self.avatars.get(id).copied());
        self.draft = None;
    }

    /// Returns whether `id` matches the active avatar currently driving game proportions.
    #[must_use]
    pub fn is_game_avatar(&self, id: Option<&str>) -> bool {
        self.active_avatar_id
            .as_deref()
            .filter(|_| self.avatar_info)
            == id
    }

    /// Invalidates the cached mapped pose so the next frame recomputes cleanly.
    pub fn invalidate_pose(&mut self) {
        self.history.key = None;
    }

    /// Applies game-offset retargeting and velocity differentiation to `frame` for `output`.
    pub fn map_frame(
        &mut self,
        frame: &mut PoseFrame,
        routes: &[u8; BONE_COUNT],
        output: RoutingOutput,
        key: FrameKey,
    ) {
        self.history.apply(frame, routes, output, key);
    }

    /// Returns the active game routing configuration (including any live preview draft).
    #[must_use]
    pub fn effective(&self) -> GameRouting {
        if !self.saved.offsets.enabled {
            return GameRouting {
                epoch: self.saved.epoch,
                offsets: GameOffsets {
                    enabled: false,
                    foot_anchor: self.saved.offsets.foot_anchor,
                    ..GameOffsets::default()
                },
            };
        }
        GameRouting {
            epoch: self.saved.epoch,
            offsets: self.draft.unwrap_or_else(|| match self.selected {
                Some(avatar) => GameOffsets {
                    points: avatar.points.unwrap_or(self.saved.offsets.points),
                    ..self.saved.offsets.with_proportions(avatar.proportions)
                },
                None => self.saved.offsets,
            }),
        }
    }

    /// Synchronizes saved profile offsets and per-avatar overrides from the engine.
    pub fn sync(
        &mut self,
        (epoch, offsets): (ProfileEpoch, GameOffsets),
        (avatars, avatar_info): (&BTreeMap<String, GameAvatar>, bool),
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
        let selected = self
            .active_avatar_id
            .as_deref()
            .filter(|_| avatar_info)
            .and_then(|id| avatars.get(id).copied());
        if self.selected != selected {
            self.selected = selected;
            self.draft = None;
        }
        let changed = previous != self.effective();
        if changed {
            self.invalidate_pose();
        }
        changed
    }

    /// Sets or clears a live preview draft for `epoch`, returning whether effective output changed.
    pub fn preview(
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
        let changed = previous != self.effective();
        if changed {
            self.invalidate_pose();
        }
        Ok(changed)
    }
}

impl GameRouting {
    /// Builds a cache key for one solved frame and its paired fallback metadata.
    #[must_use]
    pub fn frame_key(self, frame: &PoseFrame, fallback: &FallbackFrameMeta) -> FrameKey {
        FrameKey {
            game: self,
            sequence: frame.sequence,
            topology: frame.topology_revision,
            solved_at: frame.solved_at,
            reset: fallback.full_reset_generation,
            paused: fallback.tracking_paused
                || fallback.left.availability == FallbackHandAvailability::ResetInProgress,
            wrists: fallback.game_wrists,
            support: fallback.game_support,
        }
    }

    /// Returns the active offsets if `epoch` matches, otherwise disabled defaults.
    #[must_use]
    pub fn offsets_for(self, epoch: ProfileEpoch) -> GameOffsets {
        if self.epoch == epoch {
            self.offsets
        } else {
            GameOffsets::default()
        }
    }
}

impl LimbHistory {
    fn apply(
        &mut self,
        frame: &mut PoseFrame,
        routes: &[u8; BONE_COUNT],
        output: RoutingOutput,
        key: FrameKey,
    ) {
        if output == RoutingOutput::Vmc {
            return;
        }
        if key.game.epoch != frame.profile_epoch {
            self.key = None;
            return;
        }
        let offsets = key.game.offsets;
        let retarget = offsets.enabled && (offsets.points_enabled || offsets.proportions_enabled);
        let anchor = offsets.foot_anchor != FootOutputAnchor::Classic;
        if !retarget && !anchor {
            self.key = None;
            return;
        }
        let active = |bone: Bone| retarget || matches!(bone, Bone::LeftFoot | Bone::RightFoot);
        let routed = |bone: Bone| routes[bone.index()] & output.bit() != 0;
        if !GAME_OFFSET_BONES
            .into_iter()
            .any(|bone| active(bone) && routed(bone))
        {
            for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
                if !active(bone) || routes[bone.index()] & (ROUTE_DRIVER | ROUTE_VRCHAT) == 0 {
                    self.samples[slot] = None;
                }
            }
            return;
        }
        let stale = self
            .key
            .as_ref()
            .is_some_and(|last| last.sequence > key.sequence || last.solved_at > key.solved_at);
        if self.key.as_ref() != Some(&key) {
            self.prepare(frame, key);
        }
        for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
            let mask = routes[bone.index()] & (ROUTE_DRIVER | ROUTE_VRCHAT);
            if mask == 0 || !active(bone) {
                self.samples[slot] = None;
            }
            if !active(bone) || !routed(bone) {
                continue;
            }
            frame.bones[bone.index()] = match &self.samples[slot] {
                Some(last) if last.solved_at == frame.solved_at && last.routes == mask => {
                    last.state
                }
                _ => self.finish_point(slot, bone, mask).state,
            };
        }
        if stale {
            self.key = None;
        }
    }

    fn finish_point(&mut self, slot: usize, bone: Bone, mask: u8) -> &LimbSample {
        let key = self.key.as_ref().expect("prepared game frame");
        let mut target = self.points[slot];
        let state = &mut target;
        let side = match bone {
            Bone::LeftUpperArm => Some(0),
            Bone::RightUpperArm => Some(1),
            _ => None,
        };
        let binding_offset = if key.game.offsets.enabled && key.game.offsets.points_enabled {
            key.game.offsets.points[slot]
        } else {
            BindingOffset::default()
        };
        let mut mapped = self.mapped[slot];
        let wrist = side.and_then(|i| key.wrists[i]).filter(|_| mapped);
        let previous = self.samples[slot].take();
        let prior = previous
            .as_ref()
            .and_then(|last| Some((last, last.interval(key.solved_at, mask, wrist)?)));
        if let Some(side) = side {
            let correction = &mut self.corrections[side];
            if let Some((last, _)) = prior {
                if last.tracking_wrist != wrist.is_some() {
                    // Remove the old binding before fading the switch delta over live motion.
                    *correction = Some(ElbowCorrection {
                        started: key.solved_at,
                        displacement: (last.state.tail - state.tail)
                            - binding_offset.displacement(&last.state),
                        swing: last.state.rotation * state.rotation.inverse(),
                        output_swing: last.state.output_orientation
                            * state.output_orientation.inverse(),
                    });
                }
                if let Some(fade) = correction {
                    // Differentiate the final step back to the physical point, too.
                    mapped = true;
                    if !fade.apply(key.solved_at, state) {
                        *correction = None;
                    }
                }
            } else {
                *correction = None;
            }
        }
        let is_foot = matches!(bone, Bone::LeftFoot | Bone::RightFoot);
        let anchor_delta = if is_foot {
            key.game.offsets.foot_anchor.displacement_from_tail(state)
        } else {
            Vector::ZERO
        };
        let binding_delta = binding_offset.displacement(state);
        let r = anchor_delta + binding_delta;
        if r != Vector::ZERO {
            let base = if is_foot {
                key.game.offsets.foot_anchor.position(state)
            } else {
                state.tail
            };
            state.tail = if binding_delta != Vector::ZERO {
                base + binding_delta
            } else {
                base
            };
            if !mapped {
                state.linear_velocity = state.linear_velocity + state.angular_velocity.cross(r);
            }
        }
        let mut has_velocity = false;
        let mut stage1_linear = Vector::ZERO;
        let mut stage1_angular = Vector::ZERO;
        if mapped {
            state.linear_velocity = Vector::ZERO;
            state.angular_velocity = Vector::ZERO;
            if let Some((last, dt)) = prior
                && last.mapped
                && last.tracking_wrist == wrist.is_some()
            {
                (stage1_linear, stage1_angular) = last.set_velocity(bone, dt, state);
                has_velocity = true;
            }
        }
        self.samples[slot].insert(LimbSample {
            solved_at: key.solved_at,
            routes: mask,
            last_wrist: wrist
                .map(|w| (w.source, w.at))
                .or_else(|| prior.and_then(|(last, _)| last.last_wrist)),
            tracking_wrist: wrist.is_some(),
            mapped,
            has_velocity,
            stage1_linear,
            stage1_angular,
            state: target,
        })
    }

    fn prepare(&mut self, frame: &PoseFrame, key: FrameKey) {
        let reset_history = self.key.as_ref().is_none_or(|last| {
            last.game != key.game
                || last.reset != key.reset
                || last.topology != key.topology
                || last.sequence >= key.sequence
                || last.solved_at >= key.solved_at
                || last.paused
                || key.paused
        });
        if reset_history {
            self.samples = Default::default();
        }
        let offsets = key.game.offsets;
        let proportions = offsets.proportions();
        if offsets.enabled && offsets.proportions_enabled && !proportions.is_physical_identity() {
            #[cfg(test)]
            {
                self.solves += 1;
            }
            let dt = self
                .key
                .as_ref()
                .filter(|_| !reset_history)
                .and_then(|last| key.solved_at.0.checked_since(last.solved_at.0))
                .filter(|dt| *dt <= MAX_GAP)
                .map(|dt| dt.as_secs_f32());
            let alpha = dt.map_or(1.0, |dt| 1.0 - (-dt / SUPPORT_SMOOTH_S).exp());
            for (i, bone) in [Bone::LeftFoot, Bone::RightFoot].into_iter().enumerate() {
                let state = &frame.bones[bone.index()];
                let heights = [state.head.0[1], state.tail.0[1]];
                let prev = &mut self.smoothed_support[i];
                let load = key.support[i];
                let Some(dt) = dt else {
                    self.loaded_foot_y[i] = heights;
                    *prev = load;
                    continue;
                };
                if load.foot >= prev.foot {
                    self.loaded_foot_y[i] = heights;
                }
                // The floor can be offset. Require both ankle and toe to rise, not just a pivot.
                let [ankle, toe] = self.loaded_foot_y[i];
                let rise = (heights[0] - ankle).min(heights[1] - toe);
                let foot_alpha = if rise > 0.010 {
                    let lift = ((rise - 0.010) / (0.043 - 0.010)).min(1.0);
                    let fast = 1.0 - (-dt / LIFT_RELEASE_S).exp();
                    alpha + (fast - alpha) * lift
                } else {
                    alpha
                };
                prev.foot += (load.foot - prev.foot) * foot_alpha;
                prev.knee += (load.knee - prev.knee) * alpha;
            }
            let pose = game_pose(
                &frame.bones,
                key.wrists.map(|w| w.map(|w| w.position)),
                self.smoothed_support,
                proportions,
            );
            self.points =
                std::array::from_fn(|slot| pose.output_reference(&frame.bones, slot, proportions));
            let adjusted = |index: usize| matches!(pose.limbs[index], Ok(Some(_)));
            let shifted_feet = proportions.ankle_mode == AnkleOffsetMode::Tracker
                && (proportions.ankle_height.0 != 0.0 || proportions.ankle_shift.0 != 0.0);
            self.mapped = GAME_OFFSET_BONES.map(|bone| match bone {
                Bone::LeftUpperArm => adjusted(0),
                Bone::RightUpperArm => adjusted(1),
                Bone::LeftUpperLeg => adjusted(2),
                Bone::RightUpperLeg => adjusted(3),
                Bone::LeftFoot => shifted_feet || adjusted(2),
                Bone::RightFoot => shifted_feet || adjusted(3),
                Bone::Hip => {
                    pose.spine.is_some() || proportions.hip_anchor != HipOutputAnchor::Legs
                }
                Bone::UpperChest => {
                    pose.spine.is_some()
                        || proportions.chest_anchor != ChestOutputAnchor::Upper
                        || proportions.chest_rotation_percent != 0
                }
                _ => false,
            });
        } else {
            self.points = GAME_OFFSET_BONES.map(|bone| frame.bones[bone.index()]);
            self.mapped.fill(false);
        }
        self.key = Some(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{BoneSpace, Metres, MonoTime, Point};

    impl GameRouting {
        fn apply_driver(
            self,
            frame: &mut PoseFrame,
            routes: &[u8; BONE_COUNT],
            fallback: &FallbackFrameMeta,
            history: &mut LimbHistory,
        ) {
            let key = self.frame_key(frame, fallback);
            history.apply(frame, routes, RoutingOutput::Driver, key);
        }

        fn apply(
            self,
            frame: &mut PoseFrame,
            routes: &[u8; BONE_COUNT],
            output: RoutingOutput,
            wrists: &[Option<GameWrist>; 2],
            support: [GameSupport; 2],
        ) {
            let meta = FallbackFrameMeta {
                game_wrists: *wrists,
                game_support: support,
                ..Default::default()
            };
            let key = self.frame_key(frame, &meta);
            LimbHistory::default().apply(frame, routes, output, key);
        }
    }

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

    fn shared_bone_position(driver: &PoseFrame, osc: &PoseFrame, bone: Bone) -> Point<WorldSpace> {
        let d = &driver.bones[bone.index()];
        let o = &osc.bones[bone.index()];
        assert_eq!(d.tail, o.tail);
        assert_eq!(d.rotation, o.rotation);
        d.tail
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
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, angle);
        frame.bones[Bone::LeftUpperLeg.index()] = frame.bones[ARM];
        let mut lower = frame.bones[Bone::LeftLowerArm.index()];
        lower.rotation = (turn
            * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                Vector::Z,
                std::f32::consts::FRAC_PI_2,
            ))
        .into_space();
        frame.bones[Bone::LeftLowerLeg.index()] = lower;
        frame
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
                let tracker = shared_bone_position(&driver, &osc, Bone::LeftUpperArm);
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
        for (bone, x) in [(Bone::LeftUpperArm, -0.299), (Bone::RightUpperArm, 0.299)] {
            let tracker = shared_bone_position(&driver, &osc, bone);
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
            let mut planted = FallbackFrameMeta::default();
            planted.game_support[0].foot = 1.0;
            let mut driver = physical;
            game.apply_driver(&mut driver, &routes, &planted, &mut LimbHistory::default());
            let mut osc = physical;
            game.apply(
                &mut osc,
                &routes,
                RoutingOutput::VrChat,
                &[None; 2],
                planted.game_support,
            );
            let tracker = shared_bone_position(&driver, &osc, knee);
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
            if proportions {
                let mut free_driver = physical;
                let mut free_routes = routes;
                free_routes[Bone::LeftFoot.index()] = RoutingOutput::Driver.bit();
                game.apply_driver(
                    &mut free_driver,
                    &free_routes,
                    &FallbackFrameMeta::default(),
                    &mut LimbHistory::default(),
                );
                let free_tracker = free_driver.bones[knee.index()].tail;
                let free_joint =
                    Point::ORIGIN + (free_tracker - Point::ORIGIN).scale(thigh / radius);
                let free_ankle = free_driver.bones[Bone::LeftFoot.index()].head;
                assert!((free_joint.distance(free_ankle) - shin).abs() < 1e-6);
                assert!(free_ankle.distance(ankle) > 0.03);
            }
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
    fn avatar_references_move_only_output_points_and_restart_velocity_on_switch() {
        let saved = GameOffsets {
            enabled: true,
            points_enabled: false,
            foot_anchor: FootOutputAnchor::Ankle,
            ankle_height: Metres(0.03),
            ankle_shift: Metres(0.02),
            chest_anchor: ChestOutputAnchor::Upper,
            chest_rotation_percent: 0,
            ..Default::default()
        };
        let avatar = GameAvatar {
            proportions: GameProportions {
                hip_anchor: HipOutputAnchor::Waist,
                ankle_mode: AnkleOffsetMode::Tracker,
                ..saved.proportions()
            },
            points: None,
        };
        let avatars = BTreeMap::from([("avatar".to_owned(), avatar)]);
        let mut state = GameRoutingState::default();
        state.sync((ProfileEpoch(3), saved), (&avatars, true));
        let meta = FallbackFrameMeta::default();
        let routes = [ROUTE_DRIVER | ROUTE_VRCHAT; BONE_COUNT];
        let foot = Bone::LeftFoot.index();
        let hip = Bone::Hip.index();
        let turn = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::X, 0.7);
        for sequence in 1..=4 {
            if sequence == 2 {
                state.avatar_changed(Some("avatar"));
            } else if sequence == 4 {
                state.avatar_changed(None);
            }
            let mut physical = standing(sequence, sequence as f32 * 0.01);
            physical.bones[foot].rotation = turn;
            for bone in [Bone::UpperChest, Bone::LeftUpperLeg, Bone::RightUpperLeg] {
                physical.bones[bone.index()].linear_velocity = Vector::Z;
            }
            let mut map = |output| {
                let mut frame = physical;
                let key = state.effective().frame_key(&physical, &meta);
                state.map_frame(&mut frame, &routes, output, key);
                frame.bones
            };
            let driver = map(RoutingOutput::Driver);
            assert_eq!(driver, map(RoutingOutput::VrChat));
            let expected_velocity = if sequence == 3 {
                Vector::X
            } else {
                Vector::ZERO
            };
            for index in [hip, foot, Bone::RightFoot.index()] {
                assert!((driver[index].linear_velocity - expected_velocity).length() < 1e-5);
            }
            let shift = Vector::new(0.0, 0.03, -0.02);
            if matches!(sequence, 2 | 3) {
                let waist = physical.bones[Bone::LowerWaist.index()];
                assert!(driver[hip].tail.distance(waist.head.lerp(waist.tail, 0.5)) < 1e-6);
                let expected = physical.bones[foot].head + turn.rotate_vector(shift);
                assert!(driver[foot].tail.distance(expected) < 1e-6);
                for bone in [Bone::UpperChest, Bone::LeftUpperLeg, Bone::RightUpperLeg] {
                    assert_eq!(driver[bone.index()], physical.bones[bone.index()]);
                }
            } else {
                assert_eq!(driver[hip].tail, physical.bones[hip].tail);
                let shin = physical.bones[Bone::LeftLowerLeg.index()];
                let expected = physical.bones[foot].head + shin.rotation.rotate_vector(shift);
                assert!(driver[foot].tail.distance(expected) < 1e-6);
            }
        }
    }

    #[test]
    fn chest_only_references_differentiate_routed_output_and_reset_on_change() {
        let mut state = GameRoutingState::default();
        let mut routes = [0; BONE_COUNT];
        let chest = Bone::UpperChest.index();
        routes[chest] = ROUTE_DRIVER | ROUTE_VRCHAT;
        let meta = FallbackFrameMeta::default();
        let mut offsets = GameOffsets {
            enabled: true,
            points_enabled: false,
            chest_anchor: ChestOutputAnchor::Center,
            chest_rotation_percent: 0,
            ..Default::default()
        };
        for sequence in 1..=5 {
            if sequence == 3 {
                offsets.chest_anchor = ChestOutputAnchor::Upper;
                offsets.chest_rotation_percent = 50;
            } else if sequence == 5 {
                offsets.proportions_enabled = false;
            }
            let mut physical = standing(sequence, 0.01 * sequence as f32);
            physical.bones[chest].linear_velocity = Vector::Y;
            physical.bones[chest].angular_velocity = Vector::Z;
            let lower = &mut physical.bones[Bone::LowerChest.index()];
            *lower = BoneState::new(
                lower.head,
                lower.tail,
                Rotation::from_axis_angle(Vector::X, 0.02 * sequence as f32),
            );
            state.sync((physical.profile_epoch, offsets), (&BTreeMap::new(), false));
            for output in [RoutingOutput::Driver, RoutingOutput::VrChat] {
                let mut frame = physical;
                let key = state.effective().frame_key(&physical, &meta);
                state.map_frame(&mut frame, &routes, output, key);
                let point = frame.bones[chest];
                if sequence == 5 {
                    assert_eq!(point, physical.bones[chest]);
                    continue;
                }
                let y = if sequence <= 2 { 1.35 } else { 1.4 };
                assert!((point.tail.0[1] - y).abs() < 1e-6);
                let linear = if sequence % 2 == 0 {
                    Vector::X
                } else {
                    Vector::ZERO
                };
                let angular = if sequence == 4 {
                    Vector::X
                } else {
                    Vector::ZERO
                };
                assert!((point.linear_velocity - linear).length() < 1e-5);
                assert!((point.angular_velocity - angular).length() < 1e-4);
            }
        }
    }

    #[test]
    fn tracker_and_hip_references_compose_with_global_bindings_once() {
        let physical = standing(1, 0.0);
        let mut offsets = GameOffsets {
            enabled: true,
            hip_anchor: HipOutputAnchor::Pelvis,
            ankle_mode: AnkleOffsetMode::Tracker,
            ankle_height: Metres(0.03),
            ankle_shift: Metres(0.02),
            foot_anchor: FootOutputAnchor::Classic,
            ..Default::default()
        };
        offsets.points[0].forward = Metres(0.04);
        offsets.points[1].up = Metres(-0.01);
        let routes = [ROUTE_DRIVER | ROUTE_VRCHAT; BONE_COUNT];
        let cases = [(true, 1.1, 0.12, -0.02), (false, 1.0, 0.09, 0.0)];
        for (enabled, hip_y, foot_y, foot_z) in cases {
            offsets.proportions_enabled = enabled;
            let game = GameRouting {
                epoch: physical.profile_epoch,
                offsets,
            };
            for output in [RoutingOutput::Driver, RoutingOutput::VrChat] {
                let mut frame = physical;
                game.apply(&mut frame, &routes, output, &[None; 2], Default::default());
                let hip = frame.bones[Bone::Hip.index()].tail;
                let foot = frame.bones[Bone::LeftFoot.index()].tail;
                assert!(hip.distance(Point::new(0.0, hip_y, -0.04)) < 1e-6);
                assert!(foot.distance(Point::new(-0.1, foot_y, foot_z)) < 1e-6);
            }
        }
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
                foot_anchor: FootOutputAnchor::Classic,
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
                let tracker = shared_bone_position(&driver, &osc, Bone::LeftFoot);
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
                foot_anchor: FootOutputAnchor::Classic,
                chest_anchor: ChestOutputAnchor::Upper,
                chest_rotation_percent: 0,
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
    fn wrist_handover_preserves_both_rotations_and_binds_once_on_both_outputs() {
        let (mut game, mut routes) = arm_routing();
        game.offsets.points[6].up = Metres(0.04);
        let right = Bone::RightUpperArm.index();
        routes[right] = routes[ARM];
        let mut session = GameRoutingState {
            saved: game,
            ..Default::default()
        };
        let mut previous: Option<BoneState> = None;
        for sequence in 1..=22 {
            let (physical, mut meta) = bent_arm(sequence, sequence as f32 * 0.006);
            if (3..13).contains(&sequence) {
                meta.game_wrists[0] = None;
            }
            let mut driver = physical;
            let mut osc = physical;
            let mut outputs = [
                (&mut driver, RoutingOutput::Driver),
                (&mut osc, RoutingOutput::VrChat),
            ];
            if sequence % 2 == 0 {
                outputs.reverse();
            }
            for (frame, output) in outputs {
                session.map_frame(frame, &routes, output, game.frame_key(&physical, &meta));
            }
            assert_eq!(session.history.solves, sequence as usize);
            assert_eq!(driver.bones, osc.bones);
            let arm = driver.bones[ARM];
            let mut target = physical;
            game.apply_driver(&mut target, &routes, &meta, &mut LimbHistory::default());
            assert_eq!(driver.bones[right].tail, target.bones[right].tail);
            assert_eq!(driver.bones[right].rotation, target.bones[right].rotation);
            if matches!(sequence, 3 | 13) {
                let last = previous.unwrap();
                assert!(arm.tail.distance(target.bones[ARM].tail) > 0.01);
                assert!(arm.tail.distance(last.tail) < 1e-6);
                assert!(arm.rotation.angle_between(last.rotation) < 1e-6);
                assert!(
                    arm.output_orientation
                        .angle_between(last.output_orientation)
                        < 1e-6
                );
                assert_eq!(arm.linear_velocity, Vector::ZERO);
                assert_eq!(arm.angular_velocity, Vector::ZERO);
                shared_bone_position(&driver, &osc, Bone::LeftUpperArm);
            } else if matches!(sequence, 4..=11 | 14..=21) {
                let last = previous.unwrap();
                let delta = arm.tail - last.tail;
                assert!(delta.length() < 0.015);
                assert!((arm.linear_velocity - delta.scale(100.0)).length() < 1e-5);
                let angle = arm
                    .output_orientation
                    .angle_between(last.output_orientation);
                assert!(angle < 0.05);
                assert!((arm.angular_velocity.length() - angle * 100.0).abs() < 1e-4);
            }
            if matches!(sequence, 1..=2 | 11..=12 | 21..=22) {
                assert_eq!(arm.tail, target.bones[ARM].tail);
                assert_eq!(arm.output_orientation, target.bones[ARM].output_orientation);
            }
            previous = Some(arm);
        }
    }

    #[test]
    fn a_discontinuous_pose_never_inherits_an_elbow_correction() {
        let (game, routes) = arm_routing();
        let start = || {
            let mut history = LimbHistory::default();
            let (mut first, meta) = bent_arm(5, 0.0);
            game.apply_driver(&mut first, &routes, &meta, &mut history);
            let (mut lost, mut meta) = bent_arm(6, 0.0);
            meta.game_wrists[0] = None;
            game.apply_driver(&mut lost, &routes, &meta, &mut history);
            assert!(lost.bones[ARM].tail.distance(first.bones[ARM].tail) < 1e-6);
            history
        };
        let (next, mut missing) = bent_arm(7, 0.1);
        missing.game_wrists[0] = None;
        let mut reset = missing;
        reset.full_reset_generation += 1;
        let mut paused = missing;
        paused.tracking_paused = true;
        let mut reassigned = next;
        reassigned.topology_revision = Revision(4);
        let mut edited = game;
        edited.offsets.arm_percent = 114;
        let mut switched = next;
        switched.profile_epoch = ProfileEpoch(4);
        let mut other = game;
        other.epoch = switched.profile_epoch;
        let mut rerouted = routes;
        rerouted[ARM] = ROUTE_DRIVER;
        for (settings, mut frame, meta, active) in [
            (game, next, reset, routes),
            (game, next, paused, routes),
            (game, next, missing, rerouted),
            (game, reassigned, missing, routes),
            (edited, next, missing, routes),
            (other, switched, missing, routes),
            (game, bent_arm(30, 0.1).0, missing, routes),
            (game, bent_arm(4, 0.1).0, missing, routes),
        ] {
            let expected = settings.offsets.points[6].position(&frame.bones[ARM]);
            settings.apply_driver(&mut frame, &active, &meta, &mut start());
            assert_eq!(frame.bones[ARM].tail, expected);
        }
        let (mut reconnected, mut different) = bent_arm(7, 0.1);
        different.game_wrists[0].as_mut().unwrap().source.slot += 1;
        let mut replacement = reconnected;
        game.apply_driver(&mut reconnected, &routes, &different, &mut start());
        game.apply_driver(
            &mut replacement,
            &routes,
            &different,
            &mut LimbHistory::default(),
        );
        assert_eq!(reconnected.bones[ARM], replacement.bones[ARM]);
        let mut history = start();
        let (mut stale, _) = bent_arm(4, 0.1);
        game.apply_driver(&mut stale, &routes, &missing, &mut history);
        let (mut live, meta) = bent_arm(8, 0.2);
        let mut expected = live;
        game.apply_driver(&mut live, &routes, &meta, &mut history);
        game.apply_driver(&mut expected, &routes, &meta, &mut LimbHistory::default());
        assert_eq!(live.bones[ARM], expected.bones[ARM]);
    }

    #[test]
    fn mapping_skips_unrouted_outputs_and_shares_one_solve_across_disjoint_routes() {
        let (game, mut routes) = arm_routing();
        let mut state = GameRoutingState {
            saved: game,
            ..Default::default()
        };
        let (physical, meta) = bent_arm(1, 0.0);
        let right = Bone::RightUpperArm.index();
        routes[ARM] = ROUTE_DRIVER;
        let apply = |state: &mut GameRoutingState, routes: &[u8; BONE_COUNT], output| {
            let key = state.effective().frame_key(&physical, &meta);
            let mut frame = physical;
            state.map_frame(&mut frame, routes, output, key);
            frame.bones
        };
        assert_eq!(
            apply(&mut state, &routes, RoutingOutput::VrChat),
            physical.bones
        );
        assert_eq!(state.history.solves, 0);
        routes[right] = ROUTE_VRCHAT;
        let driver = apply(&mut state, &routes, RoutingOutput::Driver);
        let osc = apply(&mut state, &routes, RoutingOutput::VrChat);
        assert_ne!(driver[ARM].tail, physical.bones[ARM].tail);
        assert_eq!(driver[right], physical.bones[right]);
        assert_ne!(osc[right].tail, physical.bones[right].tail);
        assert_eq!(osc[ARM], physical.bones[ARM]);
        assert_eq!(state.history.solves, 1);

        let mut draft = game.offsets;
        draft.arm_percent = 115;
        state.preview(game.epoch, Some(draft)).unwrap();
        let edited = apply(&mut state, &routes, RoutingOutput::Driver);
        assert_ne!(edited[ARM].tail, driver[ARM].tail);
        assert_eq!(edited[ARM].linear_velocity, Vector::ZERO);
        assert_eq!(state.history.solves, 2);
        assert_eq!(
            state.effective().offsets_for(ProfileEpoch(4)),
            GameOffsets::default()
        );
    }

    #[test]
    #[ignore = "release microbenchmark: dual-output staging and game mapping, excluding encoding"]
    fn dual_output_mapping_percentiles() {
        use std::hint::black_box;
        use std::time::Instant;

        let (mut game, _) = arm_routing();
        game.offsets.leg_percent = 110;
        game.offsets.knee_shift = Metres(0.03);
        let routes = [ROUTE_DRIVER | ROUTE_VRCHAT; BONE_COUNT];
        let mut frame = standing(1, 0.0);
        let (_, mut meta) = bent_arm(1, 0.0);
        for mode in ["physical", "independent", "shared"] {
            let mut driver_cache = LimbHistory::default();
            let mut times = Vec::with_capacity(4096);
            for seq in 1..=4352 {
                frame.sequence = seq;
                frame.solved_at = PoseTime(MonoTime::from_elapsed(Duration::from_millis(seq * 4)));
                for wrist in meta.game_wrists.iter_mut().flatten() {
                    wrist.at = frame.solved_at;
                }
                let start = Instant::now();
                let mut driver = *black_box(&frame);
                let mut osc = *black_box(&frame);
                if mode != "physical" {
                    game.apply_driver(&mut driver, &routes, &meta, &mut driver_cache);
                    if mode == "shared" {
                        let key = game.frame_key(&frame, &meta);
                        driver_cache.apply(&mut osc, &routes, RoutingOutput::VrChat, key);
                    } else {
                        let pose = game_pose(
                            &osc.bones,
                            meta.game_wrists.map(|w| w.map(|w| w.position)),
                            meta.game_support,
                            game.offsets.proportions(),
                        );
                        for (slot, bone) in GAME_OFFSET_BONES.into_iter().enumerate() {
                            let mut point = pose.points[slot];
                            point.tail = game.offsets.points[slot].position(&point);
                            osc.bones[bone.index()] = point;
                        }
                    }
                }
                black_box((&driver, &osc));
                let elapsed = start.elapsed().as_nanos();
                if seq > 256 {
                    times.push(elapsed);
                }
            }
            times.sort_unstable();
            let p = |percent: usize| times[(times.len() - 1) * percent / 100];
            eprintln!("{mode}: P50={} P95={} P99={} ns", p(50), p(95), p(99));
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
        assert!(!state.sync((saved.epoch, draft), (&avatars, false)));
        assert!(!state.preview(saved.epoch, None).unwrap());
        assert_eq!(state.effective().offsets, draft);

        assert!(state.preview(saved.epoch, Some(saved.offsets)).unwrap());
        let next = ProfileEpoch(saved.epoch.0 + 1);
        assert!(state.sync((next, draft), (&avatars, false)));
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

    #[test]
    fn raised_feet_release_quickly_but_grounded_unloads_and_landings_stay_smooth() {
        let foot = Bone::LeftFoot.index();
        let mut routes = [0; BONE_COUNT];
        routes[foot] = ROUTE_DRIVER;
        let game = GameRouting {
            epoch: standing(1, 0.0).profile_epoch,
            offsets: GameOffsets {
                enabled: true,
                proportions_enabled: true,
                hip_percent: 120,
                foot_anchor: FootOutputAnchor::Classic,
                ..Default::default()
            },
        };
        for lift in [false, true] {
            let mut history = LimbHistory::default();
            for seq in 1..=50 {
                let mut frame = standing(seq, 0.0);
                let unloaded = (2..=5).contains(&seq);
                if lift && unloaded {
                    for state in &mut frame.bones {
                        let rise = Vector::Y.scale(0.06);
                        state.head = state.head + rise;
                        state.tail = state.tail + rise;
                    }
                }
                let mut meta = FallbackFrameMeta::default();
                meta.game_support[0].foot = if unloaded { 0.0 } else { 1.0 };
                game.apply_driver(&mut frame, &routes, &meta, &mut history);
                let x = frame.bones[foot].tail.0[0];
                match seq {
                    1 | 50 => assert!((x + 0.10).abs() < 0.001, "{seq}: {x}"),
                    5 if !lift => assert!(x > -0.112, "grounded unload: {x}"),
                    5 => assert!((x + 0.12).abs() < 0.001, "lift: {x}"),
                    6 if lift => assert!(x < -0.115, "landing: {x}"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn high_rate_support_and_velocity_smoothing_damp_single_frame_spikes() {
        let mut routes = [0; BONE_COUNT];
        for bone in [
            Bone::Hip,
            Bone::UpperChest,
            Bone::LeftUpperLeg,
            Bone::RightUpperLeg,
            Bone::LeftFoot,
            Bone::RightFoot,
        ] {
            routes[bone.index()] = RoutingOutput::Driver.bit();
        }
        let mut offsets = GameOffsets {
            enabled: true,
            proportions_enabled: true,
            leg_percent: 120,
            ..Default::default()
        };
        offsets.points_enabled = false;
        let game = GameRouting {
            epoch: ProfileEpoch(1),
            offsets,
        };
        let mut base = [BoneState::DEFAULT; BONE_COUNT];
        let mut root = Point::new(0.0, 1.42, 0.0);
        for (bone, len) in [
            (Bone::UpperChest, 0.18),
            (Bone::LowerChest, 0.12),
            (Bone::UpperWaist, 0.14),
            (Bone::LowerWaist, 0.06),
            (Bone::Hip, 0.05),
        ] {
            let tail = root + Vector::new(0.0, -len, 0.0);
            base[bone.index()] = BoneState::new(root, tail, Rotation::IDENTITY);
            root = tail;
        }
        for (side, [upper, lower, foot]) in [
            [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
            [Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
        ]
        .into_iter()
        .enumerate()
        {
            let x = if side == 0 { -0.10 } else { 0.10 };
            let socket = root + Vector::X.scale(x);
            let knee = socket + Vector::new(0.0, -0.25, -0.31);
            let ankle = knee + Vector::new(0.0, -0.31, 0.25);
            let u_rot = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), knee - socket);
            let l_rot = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), ankle - knee);
            base[upper.index()] = BoneState::new(socket, knee, u_rot);
            base[lower.index()] = BoneState::new(knee, ankle, l_rot);
            base[foot.index()] = BoneState::new(
                ankle,
                ankle + Vector::new(0.0, -0.07, -0.12),
                Rotation::IDENTITY,
            );
        }

        let planted = [GameSupport {
            foot: 1.0,
            knee: 0.0,
        }; 2];
        let dropped = [
            GameSupport {
                foot: 0.0,
                knee: 0.0,
            },
            planted[1],
        ];
        let raw_jump = game_pose(&base, [None; 2], planted, offsets.proportions()).points[1]
            .tail
            .distance(game_pose(&base, [None; 2], dropped, offsets.proportions()).points[1].tail);
        assert!(raw_jump > 0.04, "expected large raw foot jump: {raw_jump}");

        let mut history = LimbHistory::default();
        let mut prev_foot = None::<Point<WorldSpace>>;
        let mut max_step = 0.0_f32;
        let mut max_vel = 0.0_f32;
        for seq in 1..=10_u64 {
            let mut frame = PoseFrame {
                sequence: seq,
                profile_epoch: ProfileEpoch(1),
                topology_revision: Revision(1),
                solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(seq * 2))),
                bones: base,
                head_position: None,
            };
            let meta = FallbackFrameMeta {
                game_support: if seq == 5 { dropped } else { planted },
                ..Default::default()
            };
            game.apply_driver(&mut frame, &routes, &meta, &mut history);
            let foot = frame.bones[Bone::LeftFoot.index()];
            if let Some(prev) = prev_foot {
                max_step = max_step.max(foot.tail.distance(prev));
                max_vel = max_vel.max(foot.linear_velocity.length());
            }
            prev_foot = Some(foot.tail);
        }
        assert!(
            max_step < raw_jump * 0.1,
            "smoothed single-frame foot step {max_step} m was not damped vs raw {raw_jump} m"
        );
        assert!(
            max_vel < 1.0,
            "500 Hz velocity smoothing should damp single-frame spike, got {max_vel} m/s"
        );
    }

    #[test]
    fn foot_anchor_applies_when_disabled_switches_modes_composes_binding_and_adjusts_velocity() {
        let mut physical = standing(1, 0.0);
        let rot = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.4);
        let left_head = Point::new(-0.1, 0.12, 0.0);
        let left_tail = left_head + rot.rotate_vector(Vector::new(0.0, -0.07, -0.12));
        let mut left_foot = BoneState::new(left_head, left_tail, rot);
        left_foot.linear_velocity = Vector::new(0.2, 0.0, -0.1);
        left_foot.angular_velocity = Vector::new(3.0, 0.0, 0.0);
        physical.bones[Bone::LeftFoot.index()] = left_foot;

        let right_head = Point::new(0.1, 0.12, 0.0);
        let right_tail = right_head + Vector::new(0.0, -0.07, -0.12);
        physical.bones[Bone::RightFoot.index()] =
            BoneState::new(right_head, right_tail, Rotation::IDENTITY);

        let mut routes = [0; BONE_COUNT];
        for bone in [
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftFoot,
            Bone::RightFoot,
        ] {
            routes[bone.index()] = ROUTE_DRIVER | ROUTE_VRCHAT | RoutingOutput::Vmc.bit();
        }
        let meta = FallbackFrameMeta::default();
        let avatars = BTreeMap::new();

        // Disabled offsets still apply the selected foot anchor for Driver & VRChat (never VMC),
        // leaving non-foot bones untouched and compensating rigid-body linear velocity.
        let mut state = GameRoutingState::default();
        for anchor in [
            FootOutputAnchor::Instep,
            FootOutputAnchor::Ankle,
            FootOutputAnchor::Classic,
        ] {
            let saved = GameOffsets {
                enabled: false,
                arm_percent: 115,
                foot_anchor: anchor,
                ..Default::default()
            };
            state.sync((physical.profile_epoch, saved), (&avatars, false));
            let effective = state.effective();
            assert_eq!(
                effective.offsets_for(physical.profile_epoch),
                GameOffsets {
                    enabled: false,
                    foot_anchor: anchor,
                    ..GameOffsets::default()
                }
            );

            let mut driver = physical;
            let mut osc = physical;
            let mut vmc = physical;
            let key = effective.frame_key(&physical, &meta);
            state.map_frame(&mut driver, &routes, RoutingOutput::Driver, key);
            let key = effective.frame_key(&physical, &meta);
            state.map_frame(&mut osc, &routes, RoutingOutput::VrChat, key);
            let key = effective.frame_key(&physical, &meta);
            state.map_frame(&mut vmc, &routes, RoutingOutput::Vmc, key);

            assert_eq!(vmc.bones, physical.bones);
            assert_eq!(driver.bones, osc.bones);
            assert_eq!(
                driver.bones[Bone::Hip.index()],
                physical.bones[Bone::Hip.index()]
            );
            assert_eq!(
                driver.bones[Bone::LeftUpperLeg.index()],
                physical.bones[Bone::LeftUpperLeg.index()]
            );
            for bone in [Bone::LeftFoot, Bone::RightFoot] {
                let orig = &physical.bones[bone.index()];
                let out = &driver.bones[bone.index()];
                let expected_pos = anchor.position(orig);
                assert!(
                    out.tail.distance(expected_pos) < 1e-6,
                    "{anchor:?} {bone:?}: {:?} != {expected_pos:?}",
                    out.tail
                );
                let delta = anchor.displacement_from_tail(orig);
                let expected_vel = orig.linear_velocity + orig.angular_velocity.cross(delta);
                assert!(
                    (out.linear_velocity - expected_vel).length() < 1e-5,
                    "{anchor:?} {bone:?}: {:?} != {expected_vel:?}",
                    out.linear_velocity
                );
            }
        }

        // Enabled offsets compose BindingOffset on top of foot_anchor and adjust tangential velocity.
        for anchor in [
            FootOutputAnchor::Instep,
            FootOutputAnchor::Ankle,
            FootOutputAnchor::Classic,
        ] {
            let mut offsets = GameOffsets {
                enabled: true,
                foot_anchor: anchor,
                ..Default::default()
            };
            offsets.points[1] = BindingOffset {
                up: Metres(0.04),
                forward: Metres(-0.025),
            };
            state.sync((physical.profile_epoch, offsets), (&avatars, false));
            let mut driver = physical;
            let key = state.effective().frame_key(&physical, &meta);
            state.map_frame(&mut driver, &routes, RoutingOutput::Driver, key);
            let out = &driver.bones[Bone::LeftFoot.index()];
            let expected_pos =
                anchor.position(&left_foot) + offsets.points[1].displacement(&left_foot);
            let r = anchor.displacement_from_tail(&left_foot)
                + offsets.points[1].displacement(&left_foot);
            let expected_vel = left_foot.linear_velocity + left_foot.angular_velocity.cross(r);
            assert!(out.tail.distance(expected_pos) < 1e-6);
            assert!((out.linear_velocity - expected_vel).length() < 1e-5);

            // Disabling points layer drops BindingOffset while preserving foot_anchor.
            offsets.points_enabled = false;
            state.sync((physical.profile_epoch, offsets), (&avatars, false));
            let mut no_points = physical;
            let key = state.effective().frame_key(&physical, &meta);
            state.map_frame(&mut no_points, &routes, RoutingOutput::Driver, key);
            assert!(
                no_points.bones[Bone::LeftFoot.index()]
                    .tail
                    .distance(anchor.position(&left_foot))
                    < 1e-6
            );
        }

        // Mismatched profile epoch leaves routed feet untouched.
        let mut stale = physical;
        stale.profile_epoch = ProfileEpoch(physical.profile_epoch.0 + 1);
        let key = state.effective().frame_key(&stale, &meta);
        state.map_frame(&mut stale, &routes, RoutingOutput::Driver, key);
        assert_eq!(stale.bones, physical.bones);
    }

    #[test]
    fn body_virtual_trackers_use_two_pole_velocity_smoothing() {
        let mut routes = [0; BONE_COUNT];
        routes[Bone::Hip.index()] = RoutingOutput::Driver.bit();
        let game = GameRouting {
            epoch: ProfileEpoch(3),
            offsets: GameOffsets {
                enabled: true,
                torso_percent: 81,
                hip_percent: 94,
                ..Default::default()
            },
        };
        let meta = FallbackFrameMeta::default();
        let mut history = LimbHistory::default();

        // 500 Hz stream with 0.40 m/s steady drift + 1.5 mm 25 Hz SSW-like lateral chatter.
        let mut sum_vx = 0.0_f32;
        let mut max_pred_jitter_m = 0.0_f32;
        let mut count = 0_usize;
        for step in 0..=400_u64 {
            let t = step as f32 * 0.002;
            let chatter = 0.0015 * (std::f32::consts::TAU * 25.0 * t).sin();
            let mut frame = standing(step + 1, 0.40 * t + chatter);
            frame.solved_at = PoseTime(MonoTime::from_elapsed(Duration::from_millis(step * 2)));
            game.apply_driver(&mut frame, &routes, &meta, &mut history);
            if step >= 150 {
                let vx = frame.bones[Bone::Hip.index()].linear_velocity.0[0];
                sum_vx += vx;
                max_pred_jitter_m = max_pred_jitter_m.max(((vx - 0.40) * 0.035).abs());
                count += 1;
            }
        }
        let mean_vx = sum_vx / count as f32;
        assert!(
            (mean_vx - 0.40).abs() < 0.02,
            "steady-state body velocity drifted: mean_vx={mean_vx:.4} m/s"
        );
        // Raw 25 Hz 1.5 mm chatter has peak velocity 0.236 m/s (8.25 mm at 35 ms lead);
        // 1-pole 10 ms EMA leaves ~4.4 mm, whereas 2-pole 25 ms EMA damps it well below 1.2 mm.
        assert!(
            max_pred_jitter_m < 0.0012,
            "25 Hz body velocity ripple too high at 35 ms prediction: {max_pred_jitter_m:.5} m"
        );
    }
}
