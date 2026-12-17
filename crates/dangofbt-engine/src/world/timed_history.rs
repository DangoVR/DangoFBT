use std::collections::VecDeque;
use std::time::Duration;

use dangofbt_domain::{
    BoneSpace, MonoTime, Point, PoseTime, RawRotation, Rotation, SensorSpace, TrackingSpace,
    Vector, WorldSpace,
};

pub(super) const ALIGN_LAG: Duration = Duration::from_millis(60);
pub(super) const MAX_BRACKET_SPAN: Duration = Duration::from_millis(120);
pub(super) const MAX_STATIONARY_HOLD: Duration = Duration::from_millis(1500);
pub(super) const STATIONARY_MAX_ANGLE_DEG: f32 = 2.0;
pub(super) const TORSO_STATIONARY_MAX_ANGLE_DEG: f32 = 4.5;
pub(super) const MAX_HISTORY_SAMPLES: usize = 200;

/// Monotonically ordered bounded sample history keyed by [`PoseTime`].
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct TimedHistory<T: Copy> {
    pub(super) samples: VecDeque<(PoseTime, T)>,
}

impl<T: Copy> Default for TimedHistory<T> {
    fn default() -> Self {
        Self {
            samples: VecDeque::new(),
        }
    }
}

impl<T: Copy> TimedHistory<T> {
    pub(super) fn clear(&mut self) {
        self.samples.clear();
    }

    pub(super) fn latest(&self) -> Option<(PoseTime, T)> {
        self.samples.back().copied()
    }

    pub(super) fn push(&mut self, pose_time: PoseTime, value: T, prune_before: Option<MonoTime>) {
        if let Some(back) = self.samples.back_mut() {
            if back.0 == pose_time {
                back.1 = value;
                return;
            }
            if pose_time > back.0 {
                self.samples.push_back((pose_time, value));
            } else {
                // Out-of-order insertion near tail: keep monotonic PoseTime order.
                let pos = self.samples.partition_point(|(t, _)| *t < pose_time);
                if pos < self.samples.len() && self.samples[pos].0 == pose_time {
                    self.samples[pos].1 = value;
                } else {
                    self.samples.insert(pos, (pose_time, value));
                }
            }
        } else {
            self.samples.push_back((pose_time, value));
        }

        if let Some(cutoff) = prune_before {
            while self.samples.len() > 2 && self.samples[1].0.0 < cutoff {
                self.samples.pop_front();
            }
        }
        while self.samples.len() > MAX_HISTORY_SAMPLES {
            self.samples.pop_front();
        }
    }

    pub(super) fn bracket(&self, target: PoseTime) -> Option<(T, T, f32)> {
        let len = self.samples.len();
        if len == 0 {
            return None;
        }
        if target < self.samples[0].0 || target > self.samples[len - 1].0 {
            return None;
        }
        let upper = self.samples.partition_point(|(t, _)| *t < target);
        if upper < len && self.samples[upper].0 == target {
            let v = self.samples[upper].1;
            return Some((v, v, 0.0));
        }
        if upper == 0 || upper >= len {
            return None;
        }
        let (t0, v0) = self.samples[upper - 1];
        let (t1, v1) = self.samples[upper];
        let span = t1.0.checked_since(t0.0)?;
        if span > MAX_BRACKET_SPAN {
            return None;
        }
        if span.is_zero() {
            return Some((v1, v1, 0.0));
        }
        let elapsed = target.0.checked_since(t0.0)?;
        let alpha = (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0);
        Some((v0, v1, alpha))
    }
}

impl TimedHistory<Rotation<BoneSpace, WorldSpace>> {
    pub(super) fn sample_body_rotation(
        &self,
        target: PoseTime,
        allow_stationary_hold: bool,
    ) -> Option<Rotation<BoneSpace, WorldSpace>> {
        let len = self.samples.len();
        if len == 0 || target < self.samples[0].0 {
            return None;
        }
        let (last_t, last_v) = self.samples[len - 1];
        if target > last_t {
            if allow_stationary_hold
                && target
                    .0
                    .checked_since(last_t.0)
                    .is_some_and(|age| age <= MAX_STATIONARY_HOLD)
            {
                return Some(last_v);
            }
            return None;
        }
        let upper = self.samples.partition_point(|(t, _)| *t < target);
        if upper < len && self.samples[upper].0 == target {
            return Some(self.samples[upper].1);
        }
        if upper == 0 || upper >= len {
            return None;
        }
        let (t0, v0) = self.samples[upper - 1];
        let (t1, v1) = self.samples[upper];
        let span = t1.0.checked_since(t0.0)?;
        if span.is_zero() {
            return Some(v1);
        }
        let stationary_bracket = span <= MAX_STATIONARY_HOLD
            && v0.angle_between(v1).to_degrees() <= STATIONARY_MAX_ANGLE_DEG;
        if span > MAX_BRACKET_SPAN && !stationary_bracket {
            return None;
        }
        let elapsed = target.0.checked_since(t0.0)?;
        let alpha = (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0);
        Some(v0.slerp(v1, alpha))
    }
}

impl TimedHistory<RawRotation> {
    pub(super) fn sample_attitude(
        &self,
        target: PoseTime,
    ) -> Option<Rotation<SensorSpace, TrackingSpace>> {
        let (r0, r1, alpha) = self.bracket(target)?;
        Some(r0.attitude().slerp(r1.attitude(), alpha))
    }

    pub(super) fn sample_raw(
        &self,
        target: PoseTime,
        allow_stationary_hold: bool,
        max_stationary_angle_deg: f32,
    ) -> Option<RawRotation> {
        let len = self.samples.len();
        if len == 0 || target < self.samples[0].0 {
            return None;
        }
        let (last_t, last_v) = self.samples[len - 1];
        if target > last_t {
            if allow_stationary_hold
                && target
                    .0
                    .checked_since(last_t.0)
                    .is_some_and(|age| age <= MAX_STATIONARY_HOLD)
            {
                return Some(last_v);
            }
            return None;
        }
        if let Some(att) = self.sample_attitude(target) {
            return Some(RawRotation::from_wire_xyzw(att.xyzw()));
        }
        // Handle identical adjacent PoseTime or held stationary gap between samples.
        let upper = self.samples.partition_point(|(t, _)| *t < target);
        if upper > 0 && upper < len {
            let (t0, r0) = self.samples[upper - 1];
            let (t1, r1) = self.samples[upper];
            let stationary_bracket =
                t1.0.checked_since(t0.0)
                    .is_some_and(|span| span <= MAX_STATIONARY_HOLD)
                    && r0.attitude().angle_between(r1.attitude()).to_degrees()
                        <= max_stationary_angle_deg;
            if stationary_bracket {
                let elapsed = target.0.checked_since(t0.0)?;
                let span = t1.0.checked_since(t0.0)?;
                if span.is_zero() {
                    return Some(r1);
                }
                let alpha = (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0);
                return Some(RawRotation::from_wire_xyzw(
                    r0.attitude().slerp(r1.attitude(), alpha).xyzw(),
                ));
            }
        }
        None
    }
}

impl TimedHistory<Point<WorldSpace>> {
    pub(super) fn sample_point(&self, target: PoseTime) -> Option<Point<WorldSpace>> {
        let (p0, p1, alpha) = self.bracket(target)?;
        Some(p0.lerp(p1, alpha))
    }
}

impl TimedHistory<Vector<SensorSpace>> {
    pub(super) fn sample_vector(&self, target: PoseTime) -> Option<Vector<SensorSpace>> {
        let (v0, v1, alpha) = self.bracket(target)?;
        Some(v0.lerp(v1, alpha))
    }
}
