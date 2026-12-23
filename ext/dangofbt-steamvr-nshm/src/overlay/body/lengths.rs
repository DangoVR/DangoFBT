use std::collections::{BTreeMap, VecDeque};

use dangofbt_domain::{Bone, Command, ProfileEpoch, SkeletonProportions};
use serde::Serialize;
use serde_json::{Value, json};

use super::{Reading, WireBone};

const WINDOW: usize = 5;
const STABLE_SPREAD: f32 = 0.01;
const MAX_SPREAD: f32 = 0.02;
const MAX_ASYMMETRY: f32 = 0.04;
const MAX_DISTANCE: f32 = 0.15;

#[derive(Debug, Default)]
pub(super) struct Measurements {
    pub(super) baseline: SkeletonProportions,
    marks: BTreeMap<Bone, VecDeque<Reading>>,
    sample: u64,
    rows: Vec<Suggestion>,
    proposed: Option<SkeletonProportions>,
    updates: Vec<(&'static str, f32)>,
}

#[derive(Debug, Serialize)]
struct Suggestion {
    bone: &'static str,
    before: f32,
    after: Option<f32>,
    count: usize,
    spread: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    left: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    right: Option<f32>,
    confidence: &'static str,
}

struct Estimate {
    value: f32,
    count: usize,
    spread: f32,
    valid: bool,
}

impl Estimate {
    fn endpoint(readings: &VecDeque<Reading>, axis: fn(&Reading) -> f32) -> Self {
        let count = readings.len();
        let mut offsets = [0.0; WINDOW];
        let mut valid = true;
        for (slot, r) in offsets.iter_mut().zip(readings) {
            *slot = axis(r);
            valid &= r.probe.distance(r.target) <= MAX_DISTANCE;
        }
        offsets[..count].sort_unstable_by(f32::total_cmp);
        Self {
            value: (offsets[(count - 1) / 2] + offsets[count / 2]) * 0.5,
            count,
            spread: offsets[count - 1] - offsets[0],
            valid,
        }
    }

    fn combine(self, other: Self, value: f32) -> Self {
        Self {
            value,
            count: self.count.min(other.count),
            spread: self.spread.max(other.spread),
            valid: self.valid && other.valid,
        }
    }
}

impl Measurements {
    pub(super) fn new(baseline: SkeletonProportions) -> Self {
        Self {
            baseline,
            ..Self::default()
        }
    }

    pub(super) fn latest(&self, bone: Bone) -> Option<Reading> {
        self.marks.get(&bone)?.back().copied()
    }

    pub(super) fn capture(&mut self, bone: Bone, sample: u64, reading: Reading) {
        if sample <= self.sample {
            return;
        }
        self.sample = sample;
        let readings = self
            .marks
            .entry(bone)
            .or_insert_with(|| VecDeque::with_capacity(WINDOW));
        if readings.len() == WINDOW {
            readings.pop_front();
        }
        readings.push_back(reading);
        self.fit();
    }

    fn measure(&self, start: Bone, end: Bone, before: f32) -> Option<Estimate> {
        let width = start.mirror() == Some(end);
        let parent = |r: &Reading| r.parent_offset;
        let child = |r: &Reading| r.child_offset;
        let from = Estimate::endpoint(self.marks.get(&start)?, if width { parent } else { child });
        let to = Estimate::endpoint(
            self.marks.get(&end)?,
            if end == Bone::Hip { child } else { parent },
        );
        let value = before + (to.value - from.value);
        let mut estimate = from.combine(to, value);
        estimate.valid &= (0.75..=1.25).contains(&(value / before))
            && (width || end == Bone::Hip || (0.1..=0.8).contains(&value));
        Some(estimate)
    }

    fn suggest(
        &self,
        bone: &'static str,
        before: f32,
        start: Bone,
        end: Bone,
    ) -> Option<Suggestion> {
        let limb = start.mirror().is_some_and(|other| other != end);
        let first = self.measure(start, end, before);
        let second = if limb {
            self.measure(start.mirror()?, end.mirror()?, before)
        } else {
            None
        };
        let left = first.as_ref().filter(|_| limb).map(|m| m.value);
        let right = second.as_ref().map(|m| m.value);
        let estimate = match (first, second) {
            (None, None) => return None,
            (Some(m), None) | (None, Some(m)) => m,
            (Some(a), Some(b)) => {
                let mean = (a.value + b.value) * 0.5;
                let agree = (a.value - b.value).abs() <= MAX_ASYMMETRY + 1e-6;
                let mut pair = a.combine(b, mean);
                pair.valid &= agree;
                pair
            }
        };
        let Estimate {
            value,
            count,
            spread,
            valid,
        } = estimate;
        let mm = (value * 1000.0).round();
        let after = if !valid || spread > MAX_SPREAD + 1e-6 || mm <= 0.0 {
            None
        } else if (before * 1000.0).round() == mm {
            Some(before)
        } else {
            Some(mm / 1000.0)
        };
        Some(Suggestion {
            bone,
            before,
            after,
            count,
            spread,
            left,
            right,
            confidence: if after.is_none() {
                "unstable"
            } else if count >= 3 && spread <= STABLE_SPREAD + 1e-6 {
                "stable"
            } else if count == 1 {
                "single"
            } else {
                "repeat"
            },
        })
    }

    fn fit(&mut self) {
        use Bone::*;
        self.rows.clear();
        self.updates.clear();
        let mut p = self.baseline;
        for (bone, field, start, end) in [
            ("UPPER_LEG", &mut p.upper_leg, LeftUpperLeg, LeftLowerLeg),
            ("LOWER_LEG", &mut p.lower_leg, LeftLowerLeg, LeftFoot),
            ("UPPER_ARM", &mut p.upper_arm, LeftUpperArm, LeftLowerArm),
            ("LOWER_ARM", &mut p.lower_arm, LeftLowerArm, LeftHand),
            (
                "SHOULDERS_WIDTH",
                &mut p.shoulders_width,
                LeftUpperArm,
                RightUpperArm,
            ),
            ("HIPS_WIDTH", &mut p.hips_width, LeftUpperLeg, RightUpperLeg),
        ] {
            let Some(mut row) = self.suggest(bone, *field, start, end) else {
                continue;
            };
            if let Some(after) = row.after.filter(|v| *v != row.before) {
                if after <= 2.5 {
                    *field = after;
                    self.updates.push((bone, after));
                } else {
                    row.after = None;
                    row.confidence = "unstable";
                }
            }
            self.rows.push(row);
        }
        let torso = p.upper_chest + p.lower_chest + p.upper_waist + p.lower_waist + p.hip;
        if let Some(mut row) = self.suggest("TORSO", torso, UpperChest, Hip) {
            if let Some(after) = row.after.filter(|v| *v != torso) {
                let scale = after / torso;
                let parts = [
                    ("UPPER_CHEST", &mut p.upper_chest),
                    ("LOWER_CHEST", &mut p.lower_chest),
                    ("UPPER_WAIST", &mut p.upper_waist),
                    ("LOWER_WAIST", &mut p.lower_waist),
                    ("HIP", &mut p.hip),
                ];
                if parts
                    .iter()
                    .all(|(_, v)| (0.0..=2.5).contains(&(**v * scale)))
                {
                    for (key, part) in parts {
                        if *part != 0.0 {
                            *part *= scale;
                            self.updates.push((key, *part));
                        }
                    }
                } else {
                    row.after = None;
                    row.confidence = "unstable";
                }
            }
            self.rows.push(row);
        }
        self.proposed = (!self.updates.is_empty()).then_some(p);
    }

    pub(super) fn preview(&self) -> Option<SkeletonProportions> {
        self.proposed
    }

    pub(super) fn write(&self, out: &mut Value) {
        if self.marks.is_empty() {
            return;
        }
        out["sample"] = self.sample.into();
        let mut counts = serde_json::Map::new();
        let mut marked = Vec::with_capacity(self.marks.len());
        for (&bone, readings) in &self.marks {
            let key = json!(WireBone(bone));
            counts.insert(key.as_str().unwrap().to_owned(), readings.len().into());
            marked.push(key);
        }
        out["counts"] = Value::Object(counts);
        out["marked"] = Value::Array(marked);
        out["lengths"] = json!(self.rows);
    }

    pub(super) fn command(&self, epoch: ProfileEpoch, sample: u64) -> Option<Command> {
        (sample == self.sample && !self.updates.is_empty()).then(|| Command::SetBoneProportions {
            updates: self.updates.iter().map(|&(k, v)| (k.into(), v)).collect(),
            reset_to_defaults: false,
            epoch,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Bone::*, Point};

    fn contact(offset: f32) -> Reading {
        Reading {
            target: Point::new(0.0, 0.0, 0.0),
            probe: Point::new(0.0, -offset, 0.0),
            parent_offset: offset,
            child_offset: offset,
            mount: None,
        }
    }

    #[test]
    fn a_noisy_contact_blocks_updates_until_it_leaves_the_five_sample_window() {
        let mut m = Measurements::default();
        m.capture(LeftLowerLeg, 1, contact(0.0));
        m.capture(LeftFoot, 2, contact(0.06));
        m.capture(LeftFoot, 2, contact(0.0));
        assert_eq!(m.rows[0].confidence, "single");
        assert_eq!(m.rows[0].after, Some(0.49));
        m.capture(LeftLowerLeg, 3, contact(0.002));
        m.capture(LeftFoot, 4, contact(0.02));
        assert_eq!(m.rows[0].confidence, "unstable");
        assert!(m.command(ProfileEpoch(1), 4).is_none());
        assert!(m.preview().is_none());
        for (id, offset) in [(5, 0.022), (6, 0.02), (7, 0.028), (8, 0.021)] {
            m.capture(LeftFoot, id, contact(offset));
        }
        assert_eq!(m.rows[0].confidence, "repeat");
        assert_eq!(m.rows[0].after, Some(0.45));
        m.capture(LeftLowerLeg, 9, contact(0.0));
        let mut status = json!({});
        m.write(&mut status);
        assert_eq!(status["counts"]["LeftFoot"], 5);
        let row = &m.rows[0];
        assert_eq!(row.count, 3);
        assert_eq!(row.confidence, "stable");
        assert!((row.spread - 0.008).abs() < 1e-6);
        assert_eq!(m.preview().unwrap().lower_leg, 0.451);
        assert!(m.command(ProfileEpoch(1), 8).is_none());
    }

    #[test]
    fn opposite_side_disagreement_preserves_both_readings_and_blocks_only_that_limb() {
        let mut m = Measurements::default();
        m.capture(LeftUpperArm, 1, contact(0.0));
        m.capture(LeftLowerArm, 2, contact(0.0));
        assert_eq!(m.rows[0].after, Some(m.baseline.upper_arm));
        assert!(m.command(ProfileEpoch(1), 2).is_none());
        m.capture(LeftHand, 3, contact(0.02));
        m.capture(RightUpperArm, 4, contact(0.0));
        m.capture(RightLowerArm, 5, contact(0.05));
        let row = &m.rows[0];
        assert_eq!(row.after, None);
        assert_eq!(row.left, Some(m.baseline.upper_arm));
        assert!((row.right.unwrap() - 0.34).abs() < 1e-6);
        let Some(Command::SetBoneProportions { updates, .. }) = m.command(ProfileEpoch(1), 5)
        else {
            panic!("missing lower arm update");
        };
        assert_eq!(&*updates, &[(Box::<str>::from("LOWER_ARM"), 0.29)]);
    }
}
