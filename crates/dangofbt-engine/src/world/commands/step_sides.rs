use dangofbt_domain::{
    ActiveStatus, Bone, CommandError, MonoTime, ProfileEpoch, TrackerKey, TrackerStatus,
};
use dangofbt_solver::{SkeletonSolver, StepIssue};

use super::Change;
use crate::world::{World, tracker_key_id};
use crate::{EngineSink, StepSwapStatus};

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(in crate::world) struct StepSides {
    attempt: u64,
    epoch: ProfileEpoch,
    status: StepSwapStatus,
    pairs: Vec<[(TrackerKey, Bone); 2]>,
}

impl World {
    pub(in crate::world) fn step_swap_status(&self) -> Option<StepSwapStatus> {
        let check = self.calibration.step_sides.as_ref()?;
        (check.attempt == self.calibration.step_attempt_id
            && check.epoch == self.profiles.epoch
            && check.pairs.iter().flatten().all(|&(key, bone)| {
                self.trackers.get(key).is_some_and(|row| {
                    row.assigned_bone == Some(bone)
                        && matches!(
                            row.status,
                            TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
                        )
                        && !row.mounting_fixed
                })
            }))
        .then_some(check.status)
    }

    pub(in crate::world) fn clear_step_side_pair(&mut self, key: TrackerKey) {
        if self.calibration.step_sides.as_ref().is_some_and(|check| {
            check
                .pairs
                .iter()
                .flatten()
                .any(|&(device, _)| device == key)
        }) {
            self.calibration.step_sides = None;
            self.bump_calibration_status();
        }
    }

    pub(super) fn set_step_swap(
        &mut self,
        attempt: u64,
        enabled: bool,
    ) -> Result<Change, CommandError> {
        if attempt != self.calibration.step_attempt_id
            || !matches!(
                self.step_swap_status(),
                Some(StepSwapStatus::Suggested | StepSwapStatus::Armed)
            )
        {
            return Err(CommandError::Precondition("step result changed"));
        }
        let check = self.calibration.step_sides.as_mut().unwrap();
        check.status = if enabled {
            StepSwapStatus::Armed
        } else {
            StepSwapStatus::Suggested
        };
        self.bump_calibration_status();
        Ok(Change::Transient)
    }

    pub(super) fn check_step_sides(
        &mut self,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> bool {
        let previous = self.calibration.step_sides.take();
        let step = &self.calibration.resets.step_mounting;
        let progress = step.progress();
        let mut pairs = Vec::new();
        for left in [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot] {
            if !progress.reversed[left.index()] {
                continue;
            }
            let pair = [left, left.mirror().unwrap()].map(|bone| {
                let key = self.trackers.assigned_to(bone)?;
                (step.selected_tracker(bone) == Some(tracker_key_id(key))
                    && matches!(
                        progress.bones[bone.index()],
                        Some(StepIssue::Applied | StepIssue::AppliedEstimate)
                    ))
                .then_some((key, bone))
            });
            let [Some(l), Some(r)] = pair else {
                return false;
            };
            pairs.push([l, r]);
        }
        if pairs.is_empty() {
            return false;
        }
        let attempt = self.calibration.step_attempt_id;
        let epoch = self.profiles.epoch;
        let repeat = previous.is_some_and(|check| {
            check.status == StepSwapStatus::Armed
                && check.attempt.wrapping_add(1) == attempt
                && check.epoch == epoch
                && check.pairs == pairs
        });
        let mut check = StepSides {
            attempt,
            epoch,
            pairs,
            status: StepSwapStatus::Suggested,
        };
        let mut save = false;
        if repeat {
            save = self.exchange_step_pairs(&mut check, at, solver, sink);
            check.status = StepSwapStatus::Swapped;
            for &(key, bone) in check.pairs.iter().flatten() {
                self.calibration
                    .resets
                    .step_mounting
                    .discard_swapped_result(bone);
                for reset in &mut self.calibration.reset_scratch {
                    if reset.tracker_id == Some(tracker_key_id(key)) {
                        reset.mounting_applied = false;
                    }
                }
            }
        }
        self.calibration.step_sides = Some(check);
        save
    }

    pub(super) fn undo_step_swap(
        &mut self,
        at: MonoTime,
        attempt: u64,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> Result<Change, CommandError> {
        if attempt != self.calibration.step_attempt_id
            || self.step_swap_status() != Some(StepSwapStatus::Swapped)
        {
            return Err(CommandError::Precondition("step assignments changed"));
        }
        let mut check = self.calibration.step_sides.take().unwrap();
        let save = self.exchange_step_pairs(&mut check, at, solver, sink);
        self.calibration.resets.step_mounting.cancel();
        Ok(if save {
            Change::Persistent
        } else {
            Change::Transient
        })
    }

    fn exchange_step_pairs(
        &mut self,
        check: &mut StepSides,
        at: MonoTime,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) -> bool {
        let mut save = false;
        for [left, right] in &mut check.pairs {
            for key in [left.0, right.0] {
                self.trackers
                    .clear_mounting_reset(key)
                    .expect("live leg pair");
            }
            save |= self
                .cmd_swap_tracker_assignments(at, *left, *right, check.epoch, solver, sink)
                .expect("disjoint leg pairs with verified assignments")
                == Change::Persistent;
            std::mem::swap(&mut left.0, &mut right.0);
        }
        save
    }
}
