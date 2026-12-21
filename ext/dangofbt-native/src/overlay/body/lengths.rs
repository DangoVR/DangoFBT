use std::collections::BTreeMap;

use dangofbt_domain::{Bone, Command, ProfileEpoch, SkeletonProportions};
use serde_json::{Value, json};

use super::{Reading, WireBone};

#[derive(Debug, Default)]
pub(super) struct Measurements {
    pub(super) baseline: SkeletonProportions,
    pub(super) marks: BTreeMap<Bone, Reading>,
    pub(super) sample: u64,
}

impl Measurements {
    fn suggestions(&self) -> impl Iterator<Item = (&'static str, f32, Option<f32>)> + '_ {
        use Bone::*;
        let p = self.baseline;
        [
            ("UPPER_LEG", p.upper_leg, LeftUpperLeg, LeftLowerLeg),
            ("LOWER_LEG", p.lower_leg, LeftLowerLeg, LeftFoot),
            ("UPPER_ARM", p.upper_arm, LeftUpperArm, LeftLowerArm),
            ("LOWER_ARM", p.lower_arm, LeftLowerArm, LeftHand),
        ]
        .into_iter()
        .filter_map(move |(name, current, start, end)| {
            let measure = |a, b| {
                let from = self.marks.get(&a)?;
                let to = self.marks.get(&b)?;
                // Each contact is measured along that segment's own axis in its displayed pose.
                // A room-space chord would include body motion and the ankle's forward shift.
                let length = current + to.parent_offset - from.child_offset;
                let valid = from.probe.distance(from.target) <= 0.15
                    && to.probe.distance(to.target) <= 0.15
                    && (0.1..=0.8).contains(&length)
                    && (0.75..=1.25).contains(&(length / current));
                Some(valid.then_some(length))
            };
            let left = measure(start, end);
            let right = measure(start.mirror()?, end.mirror()?);
            let proposed = match (left, right) {
                (None, None) => return None,
                (Some(value), None) | (None, Some(value)) => value,
                (Some(Some(a)), Some(Some(b))) if (a - b).abs() <= 0.04 => Some((a + b) * 0.5),
                _ => None,
            };
            let proposed = proposed.map(|v| (v * 1000.0).round() / 1000.0);
            if proposed.is_some_and(|v| (current * 1000.0).round() == (v * 1000.0).round()) {
                return None;
            }
            Some((name, current, proposed))
        })
    }

    pub(super) fn write(&self, out: &mut Value) {
        if self.marks.is_empty() {
            return;
        }
        out["sample"] = self.sample.into();
        out["marked"] = self
            .marks
            .keys()
            .map(|&bone| json!(WireBone(bone)))
            .collect();
        out["lengths"] = self
            .suggestions()
            .map(|(bone, before, after)| json!({"bone": bone, "before": before, "after": after}))
            .collect();
    }

    pub(super) fn command(&self, epoch: ProfileEpoch, sample: u64) -> Option<Command> {
        if sample != self.sample {
            return None;
        }
        let updates: Box<[_]> = self
            .suggestions()
            .filter_map(|(bone, _, value)| Some((bone.into(), value?)))
            .collect();
        (!updates.is_empty()).then_some(Command::SetBoneProportions {
            updates,
            reset_to_defaults: false,
            epoch,
        })
    }
}
