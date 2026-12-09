use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, Bone, CommandError, DriverSettingsPatch, FallbackCalibrationWindow,
    FallbackFrameMeta, FallbackHandAvailability, FallbackHandMeta, LiveChannel,
    MAX_FALLBACK_DEP_CHANNELS, MonoTime, ProfileEpoch, TrackerKey, TrackerStatus, TransportOrigin,
};
use slimevr_solver::{ResetLifecycle, SkeletonSolver};
use slimevr_state::hand_side_for_bone;

use super::commands::Change;
use super::{World, is_output_transport};

const CALIBRATION_WINDOW_DURATION: Duration = Duration::from_secs(3);
const HEAD_FRESHNESS_LIMIT: Duration = Duration::from_millis(250);

const SIDE_CHAINS: [[Bone; 3]; 2] = [
    [Bone::LeftUpperArm, Bone::LeftLowerArm, Bone::LeftHand],
    [Bone::RightUpperArm, Bone::RightLowerArm, Bone::RightHand],
];

const SHARED_UPPER_MASK: u64 = (1u64 << Bone::Head.index())
    | (1u64 << Bone::Neck.index())
    | (1u64 << Bone::UpperChest.index())
    | (1u64 << Bone::LowerChest.index())
    | (1u64 << Bone::UpperWaist.index())
    | (1u64 << Bone::LowerWaist.index())
    | (1u64 << Bone::Hip.index());

const LEFT_ARM_MASK: u64 = (1u64 << Bone::LeftShoulder.index())
    | (1u64 << Bone::LeftUpperArm.index())
    | (1u64 << Bone::LeftLowerArm.index())
    | (1u64 << Bone::LeftHand.index());

const RIGHT_ARM_MASK: u64 = (1u64 << Bone::RightShoulder.index())
    | (1u64 << Bone::RightUpperArm.index())
    | (1u64 << Bone::RightLowerArm.index())
    | (1u64 << Bone::RightHand.index());

#[derive(Debug, Default)]
pub(super) struct FallbackWorldState {
    full_reset_generation: u64,
    hand_source_epoch: [u64; 2],
    calibration_windows: [Option<FallbackCalibrationWindow>; 2],
    last_hand_keys: [[Option<TrackerKey>; 3]; 2],
}

impl FallbackWorldState {
    pub(super) fn invalidate_side(&mut self, side: usize) {
        self.hand_source_epoch[side] = self.hand_source_epoch[side].wrapping_add(1).max(1);
        self.calibration_windows[side] = None;
    }

    pub(super) fn invalidate_both(&mut self) {
        self.invalidate_side(0);
        self.invalidate_side(1);
    }

    pub(super) fn clear_pending_windows(&mut self) {
        self.calibration_windows = [None; 2];
    }

    pub(super) fn sync_hand_keys(&mut self, keys: [[Option<TrackerKey>; 3]; 2]) {
        self.last_hand_keys = keys;
    }

    pub(super) fn on_full_reset_committed(
        &mut self,
        at: MonoTime,
        participated: [bool; 2],
        paused: bool,
    ) {
        self.full_reset_generation = self.full_reset_generation.wrapping_add(1).max(1);
        for (side, &did_participate) in participated.iter().enumerate() {
            self.hand_source_epoch[side] = self.hand_source_epoch[side].wrapping_add(1).max(1);
            if did_participate && !paused {
                self.calibration_windows[side] = Some(FallbackCalibrationWindow {
                    full_generation: self.full_reset_generation,
                    opened_at: at,
                    expires_at: MonoTime::from_elapsed(
                        at.as_duration().saturating_add(CALIBRATION_WINDOW_DURATION),
                    ),
                });
            } else {
                self.calibration_windows[side] = None;
            }
        }
    }
}

impl World {
    pub(super) fn invalidate_fallback_from_mounting(&mut self, modified_bones: u64) {
        if modified_bones == 0 {
            return;
        }
        if modified_bones & (SHARED_UPPER_MASK | LEFT_ARM_MASK) != 0 {
            self.fallback.invalidate_side(0);
        }
        if modified_bones & (SHARED_UPPER_MASK | RIGHT_ARM_MASK) != 0 {
            self.fallback.invalidate_side(1);
        }
    }

    pub(super) fn cmd_update_driver_settings(
        &mut self,
        epoch: Option<ProfileEpoch>,
        patch: DriverSettingsPatch,
    ) -> Result<Change, CommandError> {
        if let Some(expected) = epoch
            && expected != self.profiles.epoch
        {
            return Err(CommandError::StaleEpoch);
        }
        let prev_fallback = self.profiles.settings.driver_controller_tracking_fallback();
        let changed = self
            .profiles
            .settings
            .apply_driver_settings_patch(patch)
            .map_err(|_| CommandError::Precondition("invalid driver fallback settings"))?;
        if changed {
            self.topology_dirty = true;
            if prev_fallback && !self.profiles.settings.driver_controller_tracking_fallback() {
                self.fallback.invalidate_both();
            }
        }
        Ok(if changed {
            Change::Persistent
        } else {
            Change::None
        })
    }

    /// Captures authoritative per-hand controller fallback eligibility atomically before
    /// `step_heading_slot` mutates next-frame inputs.
    pub(crate) fn snapshot_fallback_meta(
        &mut self,
        at: MonoTime,
        solver: &SkeletonSolver,
    ) -> FallbackFrameMeta {
        let deps = solver.last_hand_dependencies();
        let head_ok = self.has_fresh_positional_head(at, solver);
        let reset_running = self.calibration.resets.lifecycle() == ResetLifecycle::Running;

        let left = self.evaluate_hand_meta(at, 0, deps[0], head_ok, reset_running);
        let right = self.evaluate_hand_meta(at, 1, deps[1], head_ok, reset_running);

        FallbackFrameMeta {
            full_reset_generation: self.fallback.full_reset_generation,
            tracking_paused: self.paused,
            left,
            right,
            fallback_hands: solver.last_fallback_hands(),
        }
    }

    fn has_fresh_positional_head(&self, at: MonoTime, solver: &SkeletonSolver) -> bool {
        if !solver.last_had_explicit_head_position() {
            return false;
        }
        let Some(head_key) = self.trackers.assigned_to(Bone::Head) else {
            return false;
        };
        let Some(row) = self.trackers.get(head_key) else {
            return false;
        };
        if row.fallback_active
            || !matches!(
                row.status,
                TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
            )
        {
            return false;
        }
        let Some(input) = self.inputs.get(&head_key) else {
            return false;
        };
        let Some((pos_at, _)) = input.position else {
            return false;
        };
        at.checked_since(pos_at.0)
            .is_none_or(|age| age <= HEAD_FRESHNESS_LIMIT)
    }

    pub(super) fn fallback_imu_chain_keys(&self) -> [[Option<TrackerKey>; 3]; 2] {
        std::array::from_fn(|side| {
            let chain = SIDE_CHAINS[side];
            [
                self.trackers.assigned_to(chain[0]),
                self.trackers.assigned_to(chain[1]),
                self.trackers.hand_imu(side),
            ]
        })
    }

    fn evaluate_hand_meta(
        &mut self,
        at: MonoTime,
        side: usize,
        dependency_bones: u64,
        head_ok: bool,
        reset_running: bool,
    ) -> FallbackHandMeta {
        let chain = SIDE_CHAINS[side];
        let keys = [
            self.trackers.assigned_to(chain[0]),
            self.trackers.assigned_to(chain[1]),
            self.trackers.hand_imu(side),
        ];
        if keys != self.fallback.last_hand_keys[side] {
            self.fallback.last_hand_keys[side] = keys;
            self.fallback.invalidate_side(side);
        }

        if let Some(window) = self.fallback.calibration_windows[side]
            && at >= window.expires_at
        {
            self.fallback.calibration_windows[side] = None;
        }

        let (dependency_driver_channels, dependency_driver_overflow) =
            self.collect_dependency_driver_channels(dependency_bones);

        let availability = if self.paused {
            FallbackHandAvailability::Paused
        } else if reset_running {
            FallbackHandAvailability::ResetInProgress
        } else if !head_ok {
            FallbackHandAvailability::NoPositionalHead
        } else {
            self.classify_chain_availability(chain, keys)
        };

        let calibration_window = if availability == FallbackHandAvailability::Ready {
            // Confirm no sleeping-only tracker opens an initial uncalibrated ticket.
            let any_sleeping = keys.into_iter().flatten().any(|key| {
                self.trackers
                    .get(key)
                    .is_some_and(|row| row.status == TrackerStatus::Active(ActiveStatus::Sleeping))
            });
            if any_sleeping {
                None
            } else {
                self.fallback.calibration_windows[side]
            }
        } else {
            None
        };

        FallbackHandMeta {
            source_epoch: self.fallback.hand_source_epoch[side],
            availability,
            dependency_bones,
            dependency_driver_channels,
            dependency_driver_overflow,
            calibration_window,
        }
    }

    fn classify_chain_availability(
        &self,
        chain: [Bone; 3],
        keys: [Option<TrackerKey>; 3],
    ) -> FallbackHandAvailability {
        // Strict v1 minimum chain: UpperArm + LowerArm + Hand real calibrated non-external IMUs.
        let check_slot = |slot_idx: usize| -> Result<(), FallbackHandAvailability> {
            let Some(key) = keys[slot_idx] else {
                return Err(
                    if chain[slot_idx] == Bone::LeftHand || chain[slot_idx] == Bone::RightHand {
                        FallbackHandAvailability::MissingHandImu
                    } else {
                        FallbackHandAvailability::MissingArmImu
                    },
                );
            };
            let Some(row) = self.trackers.get(key) else {
                return Err(FallbackHandAvailability::SourceUnavailable);
            };
            let Some(input) = self.inputs.get(&key) else {
                return Err(FallbackHandAvailability::SourceUnavailable);
            };
            if is_output_transport(input.origin) {
                return Err(FallbackHandAvailability::DependsOnController);
            }
            if row.fallback_active
                || !matches!(
                    row.status,
                    TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
                )
            {
                return Err(FallbackHandAvailability::SourceUnavailable);
            }
            let needs_full = self
                .trackers
                .calibration(key)
                .is_none_or(|cal| cal.needs_full_reset);
            if input.calibrated.is_none() || needs_full {
                return Err(FallbackHandAvailability::NeedsImuCalibration);
            }
            Ok(())
        };

        // Check circular external-driver dependency across all three slots first so a Driver
        // tracker placed on UpperArm/LowerArm always reports `DependsOnController` even before
        // the physical hand IMU completes Full Reset.
        for slot_idx in [2, 0, 1] {
            if let Some(key) = keys[slot_idx]
                && let Some(input) = self.inputs.get(&key)
                && is_output_transport(input.origin)
            {
                return FallbackHandAvailability::DependsOnController;
            }
        }
        // Check Hand first so a missing hand tracker reports `MissingHandImu` directly.
        if let Err(reason) = check_slot(2) {
            return reason;
        }
        if let Err(reason) = check_slot(0) {
            return reason;
        }
        if let Err(reason) = check_slot(1) {
            return reason;
        }
        FallbackHandAvailability::Ready
    }

    fn collect_dependency_driver_channels(
        &self,
        dependency_bones: u64,
    ) -> ([Option<LiveChannel>; MAX_FALLBACK_DEP_CHANNELS], bool) {
        let mut out = [None; MAX_FALLBACK_DEP_CHANNELS];
        let mut count = 0usize;
        let mut overflow = false;

        for bone in Bone::ALL {
            if dependency_bones & (1u64 << bone.index()) == 0 {
                continue;
            }
            // Pure-IMU fallback FK never reads the coexisting wrist controller lane;
            // resolve wrist bits to the physical hand IMU slot while still checking every
            // other bone (Head, torso, arms, legs) for real Driver dependencies.
            let key = if let Some(side) = hand_side_for_bone(bone) {
                self.trackers.hand_imu(side)
            } else {
                self.trackers.assigned_to(bone)
            };
            let Some(key) = key else {
                continue;
            };
            let Some(input) = self.inputs.get(&key) else {
                continue;
            };
            if input.origin != TransportOrigin::Driver {
                continue;
            }
            let ch = input.channel;
            if out[..count].contains(&Some(ch)) {
                continue;
            }
            if count < MAX_FALLBACK_DEP_CHANNELS {
                out[count] = Some(ch);
                count += 1;
            } else {
                overflow = true;
            }
        }
        (out, overflow)
    }
}
