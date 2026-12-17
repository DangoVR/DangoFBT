use std::collections::BTreeMap;

use dangofbt_domain::{
    Bone, BoneRegion, BoneSpace, CommandError, GlovePhase, MonoTime, Rotation, TrackerIdentity,
    TrackerKey,
};
use dangofbt_solver::{GloveSegment, ResetLifecycle, SkeletonSolver};
use dangofbt_state::GloveConfig;

use super::commands::Change;
use super::step_mounting::{MAX_SENSOR_AGE, fresh_rotation};
use super::tracker_input::TrackerInput;
use super::{OK, Orientation, World, is_output_transport};

type Local = Rotation<BoneSpace, BoneSpace>;
const MISSING: CommandError =
    CommandError::Precondition("fresh wrist and finger rotations required");
const CHANGED: CommandError = CommandError::Precondition("glove trackers changed");

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
struct Pair {
    wrist: TrackerKey,
    tracker: TrackerKey,
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct GloveState {
    open: BTreeMap<Bone, (Pair, Local, MonoTime)>,
    session: BTreeMap<Bone, (Pair, GloveSegment)>,
    pub(super) references: [super::sample::GloveReference; 2],
}

impl GloveState {
    pub(super) fn cancel(&mut self) {
        self.open.clear();
    }

    pub(super) fn invalidate(&mut self, key: TrackerKey) {
        if self
            .open
            .values()
            .any(|(pair, _, _)| pair.wrist == key || pair.tracker == key)
        {
            self.cancel();
        }
    }
}

fn side(bone: Bone) -> Option<usize> {
    match bone.region() {
        BoneRegion::LeftHand => Some(0),
        BoneRegion::RightHand => Some(1),
        _ => None,
    }
}

impl World {
    pub(super) fn live_hand_rotation(
        &self,
        key: TrackerKey,
        at: MonoTime,
    ) -> Option<(&TrackerInput, Orientation)> {
        let row = self.trackers.get(key)?;
        let input = self.inputs.get(&key)?;
        if row.status != OK || row.fallback_active || !fresh_rotation(input, at) {
            return None;
        }
        let raw = input.raw?.1.observed_xyzw();
        if raw.iter().any(|x| !x.is_finite())
            || raw.iter().map(|x| x * x).sum::<f32>() <= f32::EPSILON
        {
            return None;
        }
        Some((input, input.calibrated?))
    }

    fn glove_rotation(&self, key: TrackerKey, at: MonoTime) -> Option<Orientation> {
        let (input, rotation) = self.live_hand_rotation(key, at)?;
        input.yaw_smoothing.is_none().then_some(rotation)
    }

    pub(crate) fn prepare_hand_inputs(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
    ) -> [u16; 2] {
        let settings = &self.profiles.settings;
        let publish = !self.paused && settings.driver_enabled() && settings.driver_tracker_output();
        let mut coverage = [0; 2];
        for (side, first) in [Bone::LeftThumbMetacarpal, Bone::RightThumbMetacarpal]
            .into_iter()
            .enumerate()
        {
            let unreferenced = self.prepare_glove_references(side, at, solver);
            let mut candidates = (self.telemetry.tracked_physical_bones >> first.index()) & 0x7fff;
            while candidates != 0 {
                let bit = candidates.trailing_zeros();
                candidates &= candidates - 1;
                let bone = Bone::ALL[first.index() + bit as usize];
                let Some(key) = self.trackers.assigned_to(bone) else {
                    continue;
                };
                if self.last_rotation_at[bone.index()]
                    .and_then(|stamp| at.checked_since(stamp.0))
                    .is_some_and(|age| age > MAX_SENSOR_AGE)
                {
                    if let Some(input) = self.inputs.get_mut(&key)
                        && input.last_sent_rotation.is_some()
                    {
                        // A resumed IMU can send the exact same orientation as its last packet.
                        input.clear_last_sent();
                        solver.clear_input(bone);
                    }
                } else if publish
                    && unreferenced & (1 << bit) == 0
                    && self.live_hand_rotation(key, at).is_some()
                {
                    coverage[side] |= 1 << bit;
                }
            }
            if publish
                && self.trackers.hand_imu(side).is_some_and(|key| {
                    self.live_hand_rotation(key, at)
                        .is_some_and(|(input, _)| !is_output_transport(input.origin))
                })
            {
                coverage[side] |= 1 << 15;
            }
        }
        coverage
    }

    fn glove_sample(&self, bone: Bone, at: MonoTime) -> Option<(Pair, Local, MonoTime)> {
        let side = side(bone)?;
        let tracker = self.trackers.assigned_to(bone)?;
        let wrist = self
            .trackers
            .hand_controller(side)
            .filter(|&key| self.is_wrist_controller_usable(key))
            .or_else(|| self.trackers.hand_imu(side))?;
        let rotation =
            self.glove_rotation(wrist, at)?.inverse() * self.glove_rotation(tracker, at)?;
        Some((
            Pair { wrist, tracker },
            rotation,
            self.inputs.get(&tracker)?.last_rotation_at?.0,
        ))
    }

    pub(super) fn calibrate_glove(
        &mut self,
        at: MonoTime,
        phase: GlovePhase,
        solver: &mut SkeletonSolver,
    ) -> Result<Change, CommandError> {
        if phase == GlovePhase::Clear {
            let saved = !self.profiles.user.glove.is_empty();
            let pending = !self.glove.open.is_empty() || !self.glove.session.is_empty();
            self.glove = GloveState::default();
            self.profiles.user.glove.clear();
            self.sync_glove(solver);
            return Ok(if saved {
                Change::Persistent
            } else if pending {
                Change::Transient
            } else {
                Change::None
            });
        }
        if self.paused || self.calibration.resets.lifecycle() == ResetLifecycle::Running {
            return Err(CommandError::Busy);
        }
        if phase == GlovePhase::Open {
            self.glove.cancel();
            for bone in Bone::ALL {
                if !matches!(bone, Bone::LeftHand | Bone::RightHand)
                    && let Some(sample) = self.glove_sample(bone, at)
                {
                    self.glove.open.insert(bone, sample);
                }
            }
            return if self.glove.open.is_empty() {
                Err(MISSING)
            } else {
                Ok(Change::Transient)
            };
        }
        if self.glove.open.is_empty() {
            return Err(CommandError::Precondition("open hand capture required"));
        }
        let mut fitted = Vec::with_capacity(self.glove.open.len());
        for (&bone, &(pair, open, captured)) in &self.glove.open {
            let (current, fist, latest) = self.glove_sample(bone, at).ok_or(MISSING)?;
            if latest <= captured {
                return Err(MISSING);
            }
            if current != pair {
                return Err(CHANGED);
            }
            let controller =
                self.trackers.hand_controller(side(bone).expect("finger")) == Some(pair.wrist);
            let segment = GloveSegment::fit(bone, controller, open, fist)
                .ok_or(CommandError::Precondition("finger bend too small"))?;
            fitted.push((bone, pair, segment, open, fist));
        }
        let mut saved = false;
        for (bone, pair, segment, open, fist) in fitted {
            let wrist = &self
                .trackers
                .get(pair.wrist)
                .expect("sampled wrist")
                .identity;
            let tracker = &self
                .trackers
                .get(pair.tracker)
                .expect("sampled finger")
                .identity;
            if let (TrackerIdentity::Persistent(wrist), TrackerIdentity::Persistent(tracker)) =
                (wrist, tracker)
            {
                self.profiles.user.glove.insert(
                    bone,
                    GloveConfig {
                        wrist: wrist.clone(),
                        tracker: tracker.clone(),
                        open,
                        fist,
                    },
                );
                self.glove.session.remove(&bone);
                saved = true;
            } else {
                self.glove.session.insert(bone, (pair, segment));
            }
        }
        self.glove.cancel();
        self.sync_glove(solver);
        Ok(if saved {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    pub(super) fn sync_glove(&mut self, solver: &mut SkeletonSolver) {
        let trackers = &self.trackers;
        let matches = |bone: Bone, pair: Pair| {
            let side = side(bone)?;
            if trackers.assigned_to(bone) != Some(pair.tracker) {
                return None;
            }
            if trackers.hand_controller(side) == Some(pair.wrist) {
                Some(true)
            } else if trackers.hand_imu(side) == Some(pair.wrist) {
                Some(false)
            } else {
                None
            }
        };
        self.glove
            .session
            .retain(|&bone, (pair, _)| matches(bone, *pair).is_some());
        let stored = self
            .profiles
            .user
            .glove
            .iter()
            .filter_map(|(&bone, config)| {
                let pair = Pair {
                    wrist: trackers.by_hardware_id(&config.wrist)?,
                    tracker: trackers.by_hardware_id(&config.tracker)?,
                };
                let controller = matches(bone, pair)?;
                GloveSegment::fit(bone, controller, config.open, config.fist)
            });
        solver.set_glove_segments(
            stored.chain(self.glove.session.values().map(|&(_, segment)| segment)),
        );
    }

    pub(super) fn sync_glove_bone(&mut self, bone: Bone, solver: &mut SkeletonSolver) {
        if side(bone).is_some()
            && (!self.glove.session.is_empty() || !self.profiles.user.glove.is_empty())
        {
            self.sync_glove(solver);
        }
    }
}
