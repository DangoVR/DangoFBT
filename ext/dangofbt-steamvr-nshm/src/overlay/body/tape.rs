use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dangofbt_domain::{Command, Point, ProfileEpoch, SkeletonProportions, WorldSpace};
use serde::Deserialize;
use serde_json::{Value, json};

use super::FRESH;

const TAPE_MIN_METRES: f32 = 0.02;
const TAPE_WINDOW: usize = 5;
const TAPE_STABLE_SPREAD_M: f32 = 0.015;
const TAPE_MAX_SPREAD_M: f32 = 0.030;
const DRAG_LABEL_STEP_MM: i32 = 5;
const DRAG_LABEL_MIN_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum TapeBone {
    HipsWidth,
    ShouldersWidth,
    UpperLeg,
    LowerLeg,
    UpperArm,
    LowerArm,
    FootLength,
    Torso,
}

impl TapeBone {
    fn key(self) -> &'static str {
        match self {
            Self::HipsWidth => "HIPS_WIDTH",
            Self::ShouldersWidth => "SHOULDERS_WIDTH",
            Self::UpperLeg => "UPPER_LEG",
            Self::LowerLeg => "LOWER_LEG",
            Self::UpperArm => "UPPER_ARM",
            Self::LowerArm => "LOWER_ARM",
            Self::FootLength => "FOOT_LENGTH",
            Self::Torso => "TORSO",
        }
    }

    fn current(self, p: &SkeletonProportions) -> f32 {
        match self {
            Self::HipsWidth => p.hips_width,
            Self::ShouldersWidth => p.shoulders_width,
            Self::UpperLeg => p.upper_leg,
            Self::LowerLeg => p.lower_leg,
            Self::UpperArm => p.upper_arm,
            Self::LowerArm => p.lower_arm,
            Self::FootLength => p.foot_length,
            Self::Torso => p.upper_chest + p.lower_chest + p.upper_waist + p.lower_waist + p.hip,
        }
    }

    fn bounds(self) -> (f32, f32) {
        match self {
            Self::HipsWidth | Self::ShouldersWidth => (0.05, 1.0),
            Self::FootLength => (0.05, 0.5),
            Self::UpperLeg | Self::LowerLeg | Self::UpperArm | Self::LowerArm => (0.10, 1.0),
            Self::Torso => (0.20, 1.2),
        }
    }

    fn apply_to(
        self,
        baseline: &SkeletonProportions,
        value: f32,
    ) -> Option<(SkeletonProportions, Vec<(&'static str, f32)>)> {
        let (min, max) = self.bounds();
        if !(min..=max).contains(&value) || !value.is_finite() {
            return None;
        }
        let mut next = *baseline;
        let mut updates = Vec::new();
        match self {
            Self::HipsWidth => {
                next.hips_width = value;
                updates.push(("HIPS_WIDTH", value));
            }
            Self::ShouldersWidth => {
                next.shoulders_width = value;
                updates.push(("SHOULDERS_WIDTH", value));
            }
            Self::UpperLeg => {
                next.upper_leg = value;
                updates.push(("UPPER_LEG", value));
            }
            Self::LowerLeg => {
                next.lower_leg = value;
                updates.push(("LOWER_LEG", value));
            }
            Self::UpperArm => {
                next.upper_arm = value;
                updates.push(("UPPER_ARM", value));
            }
            Self::LowerArm => {
                next.lower_arm = value;
                updates.push(("LOWER_ARM", value));
            }
            Self::FootLength => {
                next.foot_length = value;
                updates.push(("FOOT_LENGTH", value));
            }
            Self::Torso => {
                let torso = self.current(baseline);
                if torso <= 1e-4 {
                    return None;
                }
                let scale = value / torso;
                let parts = [
                    ("UPPER_CHEST", &mut next.upper_chest),
                    ("LOWER_CHEST", &mut next.lower_chest),
                    ("UPPER_WAIST", &mut next.upper_waist),
                    ("LOWER_WAIST", &mut next.lower_waist),
                    ("HIP", &mut next.hip),
                ];
                if !parts
                    .iter()
                    .all(|(_, v)| (0.0..=2.5).contains(&(**v * scale)))
                {
                    return None;
                }
                for (key, part) in parts {
                    if *part != 0.0 {
                        *part *= scale;
                        updates.push((key, *part));
                    }
                }
            }
        }
        Some((next, updates))
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct TapeReading {
    pub(super) start: Point<WorldSpace>,
    pub(super) end: Point<WorldSpace>,
    pub(super) distance_m: f32,
    pub(super) dy_m: f32,
    pub(super) horizontal_m: f32,
}

impl TapeReading {
    pub(super) fn between(start: Point<WorldSpace>, end: Point<WorldSpace>) -> Self {
        let diff = end - start;
        Self {
            start,
            end,
            distance_m: diff.length(),
            dy_m: diff.0[1],
            horizontal_m: diff.0[0].hypot(diff.0[2]),
        }
    }

    fn to_json(self) -> Value {
        let cm = |m: f32| f64::from((m * 1000.0).round()) / 10.0;
        json!({
            "distanceCm": cm(self.distance_m),
            "dyCm": cm(self.dy_m),
            "horizontalCm": cm(self.horizontal_m),
        })
    }
}

#[derive(Debug, Default)]
pub(super) struct TapeSession {
    pub(super) target: Option<TapeBone>,
    anchor: Option<Point<WorldSpace>>,
    live: Option<TapeReading>,
    last: Option<TapeReading>,
    samples: VecDeque<TapeReading>,
    sample_id: u64,
    recent_probes: VecDeque<(u64, Instant, Point<WorldSpace>)>,
    drag_label: Option<(i32, Instant)>,
}

struct TapeSummary {
    bone: TapeBone,
    before: f32,
    after: Option<f32>,
    count: usize,
    spread: f32,
    confidence: &'static str,
}

impl TapeSession {
    pub(super) fn new(target: Option<TapeBone>) -> Self {
        Self {
            target,
            ..Self::default()
        }
    }

    pub(super) fn clear(&mut self) {
        self.anchor = None;
        self.live = None;
        self.last = None;
        self.samples.clear();
        self.sample_id = 0;
        self.recent_probes.clear();
        self.drag_label = None;
    }

    pub(super) fn cancel_drag(&mut self) {
        self.anchor = None;
        self.live = None;
        self.drag_label = None;
    }

    pub(super) fn record_probe(&mut self, sample: u64, now: Instant, probe: Point<WorldSpace>) {
        self.recent_probes
            .retain(|(_, at, _)| now.duration_since(*at) < FRESH);
        if self.recent_probes.len() >= 16 {
            self.recent_probes.pop_front();
        }
        self.recent_probes.push_back((sample, now, probe));
        if let Some(anchor) = self.anchor {
            self.live = Some(TapeReading::between(anchor, probe));
        }
    }

    pub(super) fn trigger(&mut self, sample: u64, held: bool, now: Instant) -> bool {
        let probe = self
            .recent_probes
            .iter()
            .rev()
            .find(|(id, at, _)| *id == sample && now.duration_since(*at) < FRESH)
            .or_else(|| {
                self.recent_probes
                    .back()
                    .filter(|(_, at, _)| now.duration_since(*at) < FRESH)
            })
            .map(|(_, _, p)| *p);
        let Some(probe) = probe else {
            self.cancel_drag();
            return false;
        };
        if held {
            self.anchor = Some(probe);
            self.live = Some(TapeReading::between(probe, probe));
            self.drag_label = None;
            return true;
        }
        let Some(anchor) = self.anchor.take() else {
            return false;
        };
        self.live = None;
        self.drag_label = None;
        let reading = TapeReading::between(anchor, probe);
        if reading.distance_m < TAPE_MIN_METRES {
            return false;
        }
        if self.samples.len() == TAPE_WINDOW {
            self.samples.pop_front();
        }
        self.samples.push_back(reading);
        self.last = Some(reading);
        self.sample_id = self.sample_id.max(sample).max(1);
        true
    }

    pub(super) fn display(&self) -> Option<TapeReading> {
        self.live.or(self.last)
    }

    /// Returns the millimeter value to render on the VR midpoint label.
    /// During active drags, quantizes to 5 mm and throttles updates to ~10 Hz to avoid
    /// saturating Linux SteamVR `SetOverlayRaw` shared blocks; on release, returns exact mm.
    pub(super) fn label_mm(&mut self, now: Instant) -> Option<i32> {
        if let Some(live) = self.live {
            let raw = (live.distance_m * 1000.0).round() as i32;
            let quantized =
                ((raw + DRAG_LABEL_STEP_MM / 2) / DRAG_LABEL_STEP_MM) * DRAG_LABEL_STEP_MM;
            if let Some((prev_mm, prev_at)) = self.drag_label
                && (quantized == prev_mm || now.duration_since(prev_at) < DRAG_LABEL_MIN_INTERVAL)
            {
                return Some(prev_mm);
            }
            self.drag_label = Some((quantized, now));
            return Some(quantized);
        }
        self.drag_label = None;
        self.last
            .map(|reading| (reading.distance_m * 1000.0).round() as i32)
    }

    fn summary(&self, baseline: &SkeletonProportions) -> Option<TapeSummary> {
        let bone = self.target?;
        let count = self.samples.len();
        if count == 0 {
            return None;
        }
        let mut values = [0.0_f32; TAPE_WINDOW];
        for (slot, s) in values.iter_mut().zip(&self.samples) {
            *slot = s.distance_m;
        }
        values[..count].sort_unstable_by(f32::total_cmp);
        let median = (values[(count - 1) / 2] + values[count / 2]) * 0.5;
        let spread = values[count - 1] - values[0];
        let before = bone.current(baseline);
        let mm = (median * 1000.0).round();
        let (min, max) = bone.bounds();
        let in_bounds = (min..=max).contains(&(mm / 1000.0));
        let after = if !in_bounds || spread > TAPE_MAX_SPREAD_M + 1e-6 || mm <= 0.0 {
            None
        } else if (before * 1000.0).round() == mm {
            Some(before)
        } else {
            Some(mm / 1000.0)
        };
        let confidence = if after.is_none() {
            "unstable"
        } else if count >= 3 && spread <= TAPE_STABLE_SPREAD_M + 1e-6 {
            "stable"
        } else if count == 1 {
            "single"
        } else {
            "repeat"
        };
        Some(TapeSummary {
            bone,
            before,
            after,
            count,
            spread,
            confidence,
        })
    }

    pub(super) fn preview(&self, baseline: &SkeletonProportions) -> Option<SkeletonProportions> {
        let summary = self.summary(baseline)?;
        let next_val = summary.after.filter(|&v| v != summary.before)?;
        let (proposed, updates) = summary.bone.apply_to(baseline, next_val)?;
        (!updates.is_empty()).then_some(proposed)
    }

    pub(super) fn command(
        &self,
        epoch: ProfileEpoch,
        sample: u64,
        baseline: &SkeletonProportions,
    ) -> Option<Command> {
        if sample != self.sample_id || self.sample_id == 0 {
            return None;
        }
        let summary = self.summary(baseline)?;
        let next_val = summary.after.filter(|&v| v != summary.before)?;
        let (_, updates) = summary.bone.apply_to(baseline, next_val)?;
        (!updates.is_empty()).then(|| Command::SetBoneProportions {
            updates: updates.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            reset_to_defaults: false,
            epoch,
        })
    }

    pub(super) fn write(&self, baseline: &SkeletonProportions, out: &mut Value) {
        out["tapeDragging"] = self.anchor.is_some().into();
        if let Some(live) = self.live {
            out["tapeLive"] = live.to_json();
        }
        if let Some(last) = self.last {
            out["tapeLast"] = last.to_json();
        }
        if !self.samples.is_empty() {
            out["tapeHistory"] = Value::Array(self.samples.iter().map(|s| s.to_json()).collect());
        }
        if let Some(summary) = self.summary(baseline) {
            out["sample"] = self.sample_id.into();
            out["lengths"] = json!([{
                "bone": summary.bone.key(),
                "before": summary.before,
                "after": summary.after,
                "count": summary.count,
                "spread": summary.spread,
                "confidence": summary.confidence,
            }]);
        }
    }
}
