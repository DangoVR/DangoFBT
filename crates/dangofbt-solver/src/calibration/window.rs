use super::{
    AccelerationSample, BoneSpace, Duration, END_MOTION_THRESHOLD, MonoTime, Rotation, StepIssue,
    Vector, WorldSpace,
};

use super::functional::MAX_GAP;
const QUIET: Duration = Duration::from_millis(120);
const HOLD: Duration = Duration::from_millis(300);
const SETTLED_RETURN_HOLD: Duration = Duration::from_millis(600);
const POSE_DRIFT: f32 = 2.0 * std::f32::consts::PI / 180.0;

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub(super) struct StepPose {
    pub(super) at: MonoTime,
    pub(super) rotation: Rotation<BoneSpace, WorldSpace>,
}

#[derive(Debug, Default, Clone)]
pub(super) struct Movement {
    pub(super) poses: Vec<StepPose>,
    pub(super) gap: bool,
    pose_anchor: Option<StepPose>,
    pose_motion: Option<MonoTime>,
    excursion: f32,
    swing_excursion: f32,
    accel_motion: Option<MonoTime>,
    last: Option<MonoTime>,
    mean: Option<Vector<WorldSpace>>,
    scatter: f32,
    weight: f32,
    pub(super) intensity: f32,
}

// Preserves DANGO v3 recording checkpoint wire layout; `swing_excursion` is recomputed from `poses`.
impl bincode::Encode for Movement {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        self.poses.encode(encoder)?;
        self.gap.encode(encoder)?;
        self.pose_anchor.encode(encoder)?;
        self.pose_motion.encode(encoder)?;
        self.excursion.encode(encoder)?;
        self.accel_motion.encode(encoder)?;
        self.last.encode(encoder)?;
        self.mean.encode(encoder)?;
        self.scatter.encode(encoder)?;
        self.weight.encode(encoder)?;
        self.intensity.encode(encoder)
    }
}

impl<C> bincode::Decode<C> for Movement {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let poses: Vec<StepPose> = bincode::Decode::decode(decoder)?;
        let swing_excursion = poses.first().map_or(0.0, |start| {
            let start_inv = start.rotation.inverse();
            poses.iter().fold(0.0_f32, |acc, pose| {
                let (swing, _) = (pose.rotation * start_inv).swing_twist_y();
                acc.max(Rotation::IDENTITY.angle_between(swing))
            })
        });
        Ok(Self {
            poses,
            gap: bincode::Decode::decode(decoder)?,
            pose_anchor: bincode::Decode::decode(decoder)?,
            pose_motion: bincode::Decode::decode(decoder)?,
            excursion: bincode::Decode::decode(decoder)?,
            swing_excursion,
            accel_motion: bincode::Decode::decode(decoder)?,
            last: bincode::Decode::decode(decoder)?,
            mean: bincode::Decode::decode(decoder)?,
            scatter: bincode::Decode::decode(decoder)?,
            weight: bincode::Decode::decode(decoder)?,
            intensity: bincode::Decode::decode(decoder)?,
        })
    }
}

bincode::impl_borrow_decode!(Movement);

fn recent(now: MonoTime, then: Option<MonoTime>, age: Duration) -> bool {
    then.is_some_and(|at| now.as_duration().saturating_sub(at.as_duration()) <= age)
}

impl Movement {
    pub(super) fn observe_pose(&mut self, pose: StepPose) {
        if let Some(last) = self.poses.last_mut()
            && pose.at <= last.at
        {
            if pose.at == last.at {
                *last = pose;
            }
            return;
        }
        let anchor = self.pose_anchor.get_or_insert(pose);
        if anchor.rotation.angle_between(pose.rotation) > POSE_DRIFT {
            self.pose_motion = Some(pose.at);
            *anchor = pose;
        }
        if let Some(start) = self.poses.first() {
            self.excursion = self
                .excursion
                .max(start.rotation.angle_between(pose.rotation));
            let (swing, _) = (pose.rotation * start.rotation.inverse()).swing_twist_y();
            self.swing_excursion = self
                .swing_excursion
                .max(Rotation::IDENTITY.angle_between(swing));
        }
        self.poses.push(pose);
    }

    pub(super) fn observe(&mut self, sample: AccelerationSample, learn: bool) {
        let dt = match self.last {
            Some(last) if sample.at <= last => return,
            Some(last) => sample
                .at
                .checked_since(last)
                .unwrap_or_default()
                .min(MAX_GAP)
                .as_secs_f32(),
            None => 0.01,
        };
        self.last = Some(sample.at);
        let mean = self.mean.get_or_insert(sample.acceleration);
        let delta = sample.acceleration - *mean;
        if learn {
            self.weight += dt;
            *mean = *mean + delta.scale(dt / self.weight);
            self.scatter += dt * delta.dot(sample.acceleration - *mean);
        } else {
            *mean = *mean + delta.scale(dt / (1.3 + dt));
        }
        self.intensity = (sample.acceleration - *mean).length();
        if self.intensity > self.threshold() {
            self.accel_motion = Some(sample.at);
        }
    }

    fn threshold(&self) -> f32 {
        let rms = (self.scatter / self.weight.max(0.001)).max(0.0).sqrt();
        (3.0 * rms).clamp(END_MOTION_THRESHOLD, 0.75)
    }

    pub(super) fn pose_fresh(&self, at: MonoTime) -> bool {
        recent(at, self.poses.last().map(|p| p.at), MAX_GAP)
    }

    pub(super) fn pose_available(&self, at: MonoTime) -> bool {
        recent(
            at,
            self.poses.last().map(|p| p.at),
            super::functional::MAX_REST_GAP,
        )
    }

    pub(super) fn pose_for_prompt(&self, at: MonoTime) -> bool {
        // A resting IMU can report at 1 Hz. Only the prompt may use this longer interval.
        let limit = if self.gap {
            super::functional::MAX_REST_GAP
        } else {
            Duration::from_millis(1500)
        };
        recent(at, self.poses.last().map(|p| p.at), limit)
    }

    fn quiet_tail(&self) -> bool {
        self.poses.last_chunk::<3>().is_some_and(|[a, b, c]| {
            recent(c.at, Some(b.at), super::functional::MAX_REST_GAP)
                && recent(b.at, Some(a.at), super::functional::MAX_REST_GAP)
                && a.rotation.angle_between(c.rotation) <= POSE_DRIFT
                && b.rotation.angle_between(c.rotation) <= POSE_DRIFT
        })
    }

    pub(super) fn pose_settled(&self, at: MonoTime) -> bool {
        self.pose_available(at)
            && !recent(at, self.pose_motion, HOLD)
            && (self.pose_fresh(at) || self.quiet_tail())
    }

    pub(super) fn active(&self, at: MonoTime) -> bool {
        (self.pose_fresh(at) && recent(at, self.pose_motion, HOLD))
            || (recent(at, self.last, MAX_GAP) && recent(at, self.accel_motion, HOLD))
    }

    pub(super) fn accel_settled(&self, at: MonoTime) -> bool {
        let Some(last) = self.last else {
            return false;
        };
        if recent(at, Some(last), MAX_GAP) {
            !recent(at, self.accel_motion, HOLD)
        } else {
            !recent(last, self.accel_motion, HOLD)
        }
    }

    pub(super) fn attempted(&self, motion: super::StepMotion) -> bool {
        // Repositioning a foot after the countdown must not consume the heel raise.
        let threshold = if motion == super::StepMotion::Heels {
            super::functional::MIN_EXCURSION
        } else {
            4.0_f32.to_radians()
        };
        self.return_excursion(motion) >= threshold
    }

    pub(super) fn settle_stance_adjustment(&mut self, at: MonoTime) {
        if self.gap
            || self.swing_excursion > POSE_DRIFT
            || self.excursion < 4_f32.to_radians()
            || !self.pose_settled(at)
        {
            return;
        }
        // Only discard a pivot followed by a recorded hold, never silence or a motion gap.
        if self
            .poses
            .last()
            .is_some_and(|end| !recent(end.at, self.pose_motion, HOLD))
            && self
                .poses
                .windows(2)
                .all(|pair| recent(pair[1].at, Some(pair[0].at), MAX_GAP))
        {
            self.begin_action(at);
        }
    }

    fn return_excursion(&self, motion: super::StepMotion) -> f32 {
        if matches!(
            motion,
            super::StepMotion::Bend | super::StepMotion::Heels | super::StepMotion::Lean
        ) {
            self.swing_excursion
        } else {
            self.excursion
        }
    }

    fn return_peak(&self, motion: super::StepMotion) -> f32 {
        let excursion = self.return_excursion(motion);
        if excursion >= super::functional::MIN_EXCURSION {
            (0.95 * excursion).max(super::functional::MIN_EXCURSION)
        } else {
            excursion
        }
    }

    pub(super) fn heel_landed(&self, bone: super::Bone) -> bool {
        let Some(end) = self.poses.last() else {
            return false;
        };
        let Some((neutral, returned)) = super::functional::hold_endpoints(&self.poses) else {
            return false;
        };
        let limit = super::functional::return_limit(
            bone,
            super::StepMotion::Heels,
            self.return_peak(super::StepMotion::Heels),
        );
        let closure = neutral.angle_between(returned);
        self.swing_excursion >= 2.0 * super::functional::MIN_EXCURSION
            && closure > limit
            && closure <= std::f32::consts::SQRT_2 * limit
            && !recent(end.at, self.pose_motion, HOLD + super::functional::HOLD)
    }

    pub(super) fn returned(
        &self,
        bone: super::Bone,
        motion: super::StepMotion,
        at: MonoTime,
    ) -> bool {
        let Some(end) = self.poses.last() else {
            return false;
        };
        // Silence after a movement is not evidence of a held return.
        if !self.pose_fresh(at)
            && self.pose_motion.is_some_and(|last| {
                end.at.checked_since(last).unwrap_or_default() < super::functional::HOLD
            })
        {
            return false;
        }
        let Some((neutral, returned)) = super::functional::hold_endpoints(&self.poses) else {
            return false;
        };
        let limit = super::functional::return_limit(bone, motion, self.return_peak(motion));
        neutral.angle_between(returned) <= limit
    }

    pub(super) fn settled_near_return(
        &self,
        bone: super::Bone,
        motion: super::StepMotion,
        at: MonoTime,
    ) -> bool {
        let Some(end) = self.poses.last() else {
            return false;
        };
        if !self.pose_fresh(at)
            && self.pose_motion.is_some_and(|last| {
                end.at.checked_since(last).unwrap_or_default() < SETTLED_RETURN_HOLD
            })
        {
            return false;
        }
        if recent(at, self.pose_motion, SETTLED_RETURN_HOLD) {
            return false;
        }
        let Some((neutral, returned)) = super::functional::hold_endpoints(&self.poses) else {
            return false;
        };
        let excursion = self.return_excursion(motion);
        let limit = super::functional::return_limit(bone, motion, self.return_peak(motion));
        let closure = neutral.angle_between(returned);
        closure <= (1.5 * limit).max(10_f32.to_radians()) && closure <= 0.35 * excursion
    }

    pub(super) fn begin_action(&mut self, at: MonoTime) {
        // A prompt can be followed immediately. Keep the preceding quiet stance as the baseline.
        if !self.pose_settled(at) {
            self.clear_segment();
            return;
        }
        let mut start = self
            .poses
            .partition_point(|p| !recent(at, Some(p.at), HOLD));
        if self.poses.len() - start < 3 && self.quiet_tail() {
            start = self.poses.len() - 3;
        }
        self.poses.drain(..start);
        self.reset_activity();
    }

    pub(super) fn reset_stride(&mut self) {
        self.poses.clear();
        *self = Self {
            poses: std::mem::take(&mut self.poses),
            ..Self::default()
        };
    }

    pub(super) fn clear_segment(&mut self) {
        self.poses.clear();
        self.reset_activity();
    }

    fn reset_activity(&mut self) {
        self.gap = false;
        self.pose_anchor = self.poses.first().copied();
        self.excursion = 0.0;
        self.swing_excursion = 0.0;
        self.pose_motion = None;
        self.accel_motion = None;
    }

    pub(super) fn endpoint(
        &self,
        samples: &[AccelerationSample],
        onset: MonoTime,
        end: MonoTime,
        head: Vector<WorldSpace>,
    ) -> Option<super::StepMountingResult> {
        let last = samples.last()?;
        if !recent(end, Some(last.at), super::functional::MAX_REST_GAP) {
            return None;
        }
        // Keep the weight shift, but don't integrate seconds of idle sensor noise.
        let start = onset
            .as_duration()
            .saturating_sub(Duration::from_millis(800));
        let samples = &samples[samples.partition_point(|s| s.at.as_duration() < start)..];
        let threshold = self.threshold();
        let moving =
            |s: &AccelerationSample| (s.acceleration - last.acceleration).length() > threshold;
        // A planted leading foot may be still long before the trailing foot lands.
        let samples = if let (Some(first), Some(final_motion)) = (
            samples.iter().find(|s| moving(s)),
            samples.iter().rfind(|s| moving(s)),
        ) {
            let lo =
                samples.partition_point(|s| s.at.as_duration() + HOLD < first.at.as_duration());
            let hi = samples
                .partition_point(|s| s.at.as_duration() <= final_motion.at.as_duration() + HOLD);
            &samples[lo..hi]
        } else {
            samples
        };
        let mut stride = super::Stride::new(samples.first()?.at);
        for [a, b] in samples.array_windows() {
            if b.at.checked_since(a.at)? > MAX_GAP {
                if b.at <= onset {
                    stride = super::Stride::new(b.at);
                    continue;
                }
                if recent(end, Some(a.at), super::REST_SETTLE_DURATION) && !moving(a) {
                    break;
                }
                return None;
            }
            stride.record(AccelerationSample {
                at: b.at,
                acceleration: (a.acceleration + b.acceleration).scale(0.5),
            });
        }
        stride.estimate(head)
    }

    /// A weight shift or a leading foot can start moving before the headset triggers recording.
    pub(super) fn window<'a>(
        &self,
        all: &'a [AccelerationSample],
        onset: MonoTime,
        end: MonoTime,
        bone: super::Bone,
        horizontal_only: bool,
    ) -> Result<&'a [AccelerationSample], StepIssue> {
        let limb = !super::uses_velocity_procrustes(bone);
        let last = all.last().ok_or(StepIssue::Missing)?;
        if self.gap || !recent(end, Some(last.at), MAX_GAP) {
            return Err(StepIssue::Gap);
        }
        if !horizontal_only && self.active(end) {
            return Err(StepIssue::Moving);
        }
        let threshold = self.threshold();
        let tail = all.partition_point(|s| !recent(last.at, Some(s.at), QUIET));
        if all.len() - tail < 2 {
            return Err(StepIssue::Gap);
        }
        let rest = all[tail..]
            .iter()
            .fold(Vector::ZERO, |v, s| v + s.acceleration)
            .scale(1.0 / (all.len() - tail) as f32);
        let moving = |s: &AccelerationSample| {
            let mut delta = s.acceleration - rest;
            if horizontal_only {
                delta = delta.project_xz();
            }
            delta.length() > threshold
        };
        if all[tail..].iter().any(moving) {
            return Err(StepIssue::Moving);
        }
        let earliest = onset
            .as_duration()
            .saturating_sub(Duration::from_millis(800));
        let start = if super::is_torso_bone(bone) {
            // The head window may already start at nonzero lateral velocity. Integrate from
            // the last quiet IMU interval but compare velocities only where head samples exist.
            let mut quiet_end = None;
            let mut start = None;
            let hi = all.partition_point(|s| s.at <= onset);
            for s in all[..hi]
                .iter()
                .rev()
                .take_while(|s| s.at.as_duration() >= earliest)
            {
                if moving(s) {
                    quiet_end = None;
                } else if quiet_end
                    .get_or_insert(s.at)
                    .checked_since(s.at)
                    .is_some_and(|dt| dt >= QUIET)
                {
                    start = Some(s.at.as_duration());
                    break;
                }
            }
            start.ok_or(StepIssue::Moving)?
        } else if limb {
            let lo = all.partition_point(|s| s.at.as_duration() < earliest);
            let first = all[lo..]
                .iter()
                .position(moving)
                .map(|i| all[lo + i].at)
                .ok_or(StepIssue::Weak)?;
            first
                .min(onset)
                .as_duration()
                .saturating_sub(Duration::from_millis(180))
        } else {
            onset.as_duration().saturating_sub(QUIET)
        };
        let lo = all.partition_point(|s| s.at.as_duration() < start);
        let Some(first) = all.get(lo) else {
            return Err(StepIssue::Missing);
        };
        if first.at > onset
            || all[lo..]
                .windows(2)
                .any(|p| p[1].at.checked_since(p[0].at).is_none_or(|dt| dt > MAX_GAP))
        {
            return Err(StepIssue::Gap);
        }
        if limb
            && all[lo..]
                .iter()
                .take_while(|s| recent(s.at, Some(first.at), QUIET))
                .any(moving)
        {
            return Err(StepIssue::Moving);
        }
        // Once a limb has planted, extra time waiting for the other foot only integrates noise.
        let hi = if limb {
            let final_motion = all.iter().rfind(|s| moving(s)).ok_or(StepIssue::Weak)?.at;
            all.partition_point(|s| s.at.as_duration() <= final_motion.as_duration() + HOLD)
        } else {
            all.len()
        };
        if hi < lo + 6 {
            return Err(StepIssue::Weak);
        }
        Ok(&all[lo..hi])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_bincode_round_trip_recomputes_swing_excursion() {
        let mut movement = Movement::default();
        let t0 = MonoTime::from_elapsed(Duration::from_millis(100));
        let t1 = MonoTime::from_elapsed(Duration::from_millis(200));
        let q0 = Rotation::IDENTITY;
        let q1 = Rotation::from_axis_angle(Vector::X, 25_f32.to_radians());
        movement.observe_pose(StepPose {
            at: t0,
            rotation: q0,
        });
        movement.observe_pose(StepPose {
            at: t1,
            rotation: q1,
        });
        movement.gap = true;
        movement.intensity = 1.25;

        let config = bincode::config::standard();
        let bytes = bincode::encode_to_vec(&movement, config).unwrap();
        let (decoded, len): (Movement, usize) = bincode::decode_from_slice(&bytes, config).unwrap();
        assert_eq!(len, bytes.len());
        assert_eq!(decoded.poses.len(), 2);
        assert!(decoded.gap);
        assert!((decoded.excursion - movement.excursion).abs() < 1e-5);
        assert!((decoded.swing_excursion - movement.swing_excursion).abs() < 1e-5);
        assert!((decoded.intensity - 1.25).abs() < 1e-5);
    }
}
