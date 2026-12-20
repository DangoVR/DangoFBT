//! Causal advance loop shared by the live runtime and virtual-clock replay.

#[path = "core/recording.rs"]
mod recording;

use std::time::Duration;

use dangofbt_domain::{
    Bone, GameOffsets, MonoTime, PoseFrame, PoseTime, ProfileEpoch, Revision, Stamp,
};
use dangofbt_solver::SkeletonSolver;
use dangofbt_state::{OverviewSnapshot, PersistentSnapshot, SettingsProfile, UserProfile};

use crate::world::World;
use crate::{ACTIVE_TICK, BridgeTopologyLog, EngineEffect, EngineSink, IDLE_TICK, SealedAdvance};

const MAX_TICK_LATENESS: Duration = Duration::from_micros(500);

/// Single owner of tracking state, admission time, and the absolute solver grid.
#[derive(Debug, bincode::Encode, bincode::Decode)]
pub struct TrackingCore {
    solver: SkeletonSolver,
    world: World,
    next_tick: MonoTime,
    last_tick: Option<MonoTime>,
    last_horizon: Option<MonoTime>,
    last_stamp: Option<Stamp>,
    interval: Duration,
    sequence: u64,
}

impl TrackingCore {
    /// Starts at virtual time zero with the default settings and no sessions.
    #[must_use]
    pub fn new(solver: SkeletonSolver) -> Self {
        Self::with_world(solver, World::new(&PersistentSnapshot::new(Revision(0))))
    }

    /// Starts a world using the profiles and durable revision loaded by the host.
    #[must_use]
    pub fn with_snapshot(mut solver: SkeletonSolver, snapshot: &PersistentSnapshot) -> Self {
        solver.set_proportions(snapshot.user().skeleton_proportions());
        let mut world = World::new(snapshot);
        world.apply_settings(MonoTime::ZERO, &mut solver);
        Self::with_world(solver, world)
    }

    fn with_world(solver: SkeletonSolver, world: World) -> Self {
        Self {
            solver,
            world,
            next_tick: MonoTime::ZERO,
            last_tick: None,
            last_horizon: None,
            last_stamp: None,
            interval: IDLE_TICK,
            sequence: 0,
        }
    }

    /// Declares whether the host's persistent AutoBone background worker is available.
    pub fn set_autobone_worker_available(&mut self, available: bool) {
        self.world.set_autobone_worker_available(available);
    }

    /// Installs a persisted alternate settings profile for subsequent profile switches.
    pub fn register_settings_profile(&mut self, id: String, profile: SettingsProfile) {
        self.world.register_settings_profile(id, profile);
    }

    /// Installs a persisted alternate user profile for subsequent profile switches.
    pub fn register_user_profile(&mut self, id: String, profile: UserProfile) {
        self.world.register_user_profile(id, profile);
    }

    /// Installs a single-use restart calibration handoff loaded from disk.
    pub fn install_pending_handoff(&mut self, handoff: crate::SessionHandoff, loaded_at: MonoTime) {
        self.world
            .install_pending_handoff(handoff, loaded_at, &mut self.solver);
    }

    /// Exports the current live calibration snapshot for restart handoff when applicable.
    #[must_use]
    pub fn export_session_handoff(&self, saved_at_unix_ms: u64) -> Option<crate::SessionHandoff> {
        self.world
            .export_session_handoff(saved_at_unix_ms, self.solver.floor_level().0)
    }

    /// Monotonic revision bumped whenever the restart handoff state changes.
    #[must_use]
    pub const fn session_handoff_revision(&self) -> u64 {
        self.world.session_handoff_revision()
    }

    /// Returns whether `driverConfig.keepOutputOnExit` is currently enabled.
    #[must_use]
    pub fn keep_output_on_exit_enabled(&self) -> bool {
        self.world.keep_output_on_exit_enabled()
    }

    /// Returns un-deadbanded radio telemetry snapshots for all tracked radio trackers.
    #[must_use]
    pub fn tracker_radio_snapshots(&self) -> Vec<crate::TrackerRadioSnapshot> {
        self.world.tracker_radio_snapshots()
    }

    /// Advances one sealed observation of live time. Inputs at a grid slot are applied before
    /// the pose; inputs equally timed are applied in order of their global admission sequence.
    /// Missed slots are reported, not run in a catch-up burst.
    ///
    /// # Panics
    /// Panics if a batch violates the [`SealedAdvance`] ordering or horizon contract.
    pub fn advance(&mut self, batch: SealedAdvance<'_>, sink: &mut impl EngineSink) {
        let horizon = batch.horizon;
        let previous = self.last_horizon.replace(horizon);
        assert!(
            previous.is_none_or(|last| horizon >= last),
            "tracking horizon moved backward to {horizon:?}"
        );
        let mut events = batch.events.iter().peekable();
        let on_time_since = horizon.as_duration().saturating_sub(MAX_TICK_LATENESS);
        loop {
            let input_at = events.peek().map(|event| event.stamp.at);
            assert!(
                input_at.is_none_or(|at| at <= horizon && previous.is_none_or(|last| at > last)),
                "input at {input_at:?} is outside the sealed horizon {previous:?}..={horizon:?}"
            );
            let watchdog_at = self.world.next_watchdog().filter(|&at| at <= horizon);
            let at = match (input_at, watchdog_at) {
                (None, None) => break,
                (Some(at), None) | (None, Some(at)) => at,
                (Some(input), Some(watchdog)) => input.min(watchdog),
            };
            if let Some(before) = at.as_duration().checked_sub(Duration::from_nanos(1)) {
                self.run_slots(before, on_time_since, sink);
            }
            while let Some(event) = events.next_if(|event| event.stamp.at == at) {
                assert!(
                    self.last_stamp
                        .is_none_or(|last| event.stamp > last && event.stamp.seq > last.seq),
                    "non-monotonic input stamp {:?} after {:?}",
                    event.stamp,
                    self.last_stamp
                );
                self.last_stamp = Some(event.stamp);
                self.world.apply(event, &mut self.solver, sink);
                self.world.flush_topology(sink);
            }
            if self
                .world
                .next_watchdog()
                .is_some_and(|watchdog| watchdog <= at)
            {
                self.world.expire(at, &mut self.solver);
                self.world.flush_topology(sink);
            }
            self.update_interval(at);
        }
        self.run_slots(horizon.as_duration(), on_time_since, sink);
        if self.last_tick != Some(horizon) {
            self.world.advance_jobs(horizon, &mut self.solver, sink);
        }
    }

    fn update_interval(&mut self, at: MonoTime) {
        let interval = if self.world.has_active_inputs() {
            ACTIVE_TICK
        } else {
            IDLE_TICK
        };
        if self.interval != interval {
            let earliest = self.last_tick.map_or(at.as_duration(), |last| {
                at.as_duration().max(last.as_duration() + ACTIVE_TICK)
            });
            self.next_tick = MonoTime::from_elapsed(duration_from_nanos(
                earliest.as_nanos().div_ceil(interval.as_nanos()) * interval.as_nanos(),
            ));
            self.interval = interval;
        }
    }

    fn run_slots(&mut self, until: Duration, on_time_since: Duration, sink: &mut impl EngineSink) {
        let next = self.next_tick.as_duration();
        if next > until {
            return;
        }
        if next < on_time_since {
            let end = on_time_since.min(until + Duration::from_nanos(1));
            let count = (end - next).as_nanos().div_ceil(self.interval.as_nanos());
            sink.on_effect(EngineEffect::PoseSlotsSkipped {
                first: self.next_tick,
                interval: self.interval,
                count,
            });
            self.next_tick = MonoTime::from_elapsed(
                next + duration_from_nanos(count * self.interval.as_nanos()),
            );
        }
        if self.next_tick.as_duration() > until {
            return;
        }
        let at = self.next_tick;
        self.world.advance_jobs(at, &mut self.solver, sink);
        self.next_tick = MonoTime::from_elapsed(at.as_duration() + self.interval);
        let dt = self
            .last_tick
            .replace(at)
            .and_then(|last| at.checked_since(last))
            .unwrap_or(self.interval);
        self.sequence += 1;
        self.world.expire_leg_positions(at, &mut self.solver);
        let hand_coverage = self.world.prepare_hand_inputs(at, &mut self.solver);
        let bones = *self.solver.step(PoseTime(at), dt);
        let fallback_meta = self
            .world
            .snapshot_fallback_meta(at, &self.solver, hand_coverage);
        self.world.step_heading_slot(at, &mut self.solver, sink);
        self.world
            .sample_autobone_slot(at, &self.solver.options, sink);
        let frame = PoseFrame {
            sequence: self.sequence,
            profile_epoch: self.world.profile_epoch(),
            topology_revision: self.world.topology().latest().topology_revision,
            solved_at: PoseTime(at),
            bones,
            head_position: Some(bones[Bone::Head.index()].head),
        };
        sink.on_pose_solved_with_fallback(&frame, &fallback_meta);
        if self.world.bvh_active() {
            sink.on_bvh_frame(&frame);
        }
    }

    /// Next scheduled solve or liveness transition, whichever comes first.
    #[must_use]
    pub const fn next_deadline(&self) -> MonoTime {
        match self.world.next_watchdog() {
            Some(at) if at.as_duration().as_nanos() < self.next_tick.as_duration().as_nanos() => at,
            _ => self.next_tick,
        }
    }

    /// Aligns an eventless timer wakeup to the latest scheduled pose slot at or before `now`
    /// so coarse OS condition-variable timers (such as Windows's 15.625 ms tick) do not starve
    /// the 500 µs slot lateness window when no events arrived after that slot.
    #[must_use]
    pub fn snap_timer_horizon(&self, now: MonoTime) -> MonoTime {
        let next = self.next_tick.as_duration().as_nanos();
        let cur = now.as_duration().as_nanos();
        if cur < next {
            return now;
        }
        let step = self.interval.as_nanos();
        let latest = next + ((cur - next) / step) * step;
        let snapped = MonoTime::from_elapsed(duration_from_nanos(latest));
        match self.last_horizon {
            Some(prev) if snapped < prev => now,
            _ => snapped,
        }
    }

    /// Watermark for [`crate::OverviewCoalescer::poll`].
    #[must_use]
    pub const fn overview_revision(&self) -> Revision {
        self.world.overview_revision()
    }

    /// Watermark incremented on commands, saves, checklist updates, and roster/status changes
    /// that bypass steady-state telemetry coalescing.
    #[must_use]
    pub const fn urgent_overview_revision(&self) -> Revision {
        self.world.urgent_overview_revision()
    }

    /// Projects a low-rate UI snapshot; no bone data crosses this boundary.
    #[must_use]
    pub fn project_overview(&self) -> OverviewSnapshot {
        self.world.project_overview().0
    }

    /// Projects both the low-rate UI snapshot and rich checklist evaluation details in one pass.
    #[must_use]
    pub fn project_overview_and_checklist(&self) -> (OverviewSnapshot, crate::ChecklistSnapshot) {
        self.world.project_overview()
    }

    /// Evaluates rich checklist details at the current world state.
    #[must_use]
    pub fn checklist_snapshot(&self) -> crate::ChecklistSnapshot {
        self.world.evaluate_checklist()
    }

    /// Current calibration jobs and physical tracker availability, without pose data.
    #[must_use]
    pub fn calibration_status(&self) -> crate::CalibrationStatusSnapshot {
        self.world.calibration_status()
    }

    /// Raw controller positions and freshness for a floor-contact timeout.
    #[must_use]
    pub fn height_contact_diagnostics(&self) -> String {
        self.world
            .height_contact_diagnostics(self.solver.floor_level().0)
    }

    /// Drain after each advance. A batch can cancel and restart mounting several times.
    pub fn take_step_recording(&mut self) -> Option<crate::StepRecording> {
        self.world.take_step_recording()
    }

    /// Monotonic revision bumped whenever calibration status inputs may have changed.
    #[must_use]
    pub const fn calibration_status_revision(&self) -> u64 {
        self.world.calibration_status_revision()
    }

    /// Monotonic revision bumped whenever connection health state or event log changes.
    #[must_use]
    pub const fn connection_health_revision(&self) -> u64 {
        self.world.connection_health_revision()
    }

    /// Current low-overhead connection health telemetry and bounded session event log.
    #[must_use]
    pub fn connection_health(&self) -> crate::ConnectionHealthSnapshot {
        self.world.connection_health()
    }

    /// Ordered external topology. Pose readers should read transitions before applying a pose.
    #[must_use]
    pub const fn topology_log(&self) -> &BridgeTopologyLog {
        self.world.topology()
    }

    #[must_use]
    pub const fn game_offsets(&self) -> (ProfileEpoch, GameOffsets) {
        (self.world.profile_epoch(), self.world.game_offsets())
    }

    /// Saved overrides for the current wearer and permission to select one by avatar ID.
    #[must_use]
    pub fn game_avatars(
        &self,
    ) -> (
        &std::collections::BTreeMap<String, dangofbt_domain::GameProportions>,
        bool,
    ) {
        self.world.game_avatars()
    }

    /// Active skeleton proportions derived from the current user profile.
    #[must_use]
    pub fn skeleton_proportions(&self) -> dangofbt_domain::SkeletonProportions {
        self.world.skeleton_proportions()
    }

    /// Sorted, deduplicated settings and user profile names known to the engine.
    #[must_use]
    pub fn profile_catalog(&self) -> crate::ProfileCatalog {
        self.world.profile_catalog()
    }

    #[cfg(test)]
    pub(crate) fn solver_input_active(&self, bone: Bone) -> (bool, bool) {
        self.solver.has_active_input(bone)
    }

    #[cfg(test)]
    pub(crate) fn tracker_facts(
        &self,
        key: dangofbt_domain::TrackerKey,
    ) -> Option<dangofbt_state::TrackerFacts> {
        self.world.tracker_facts(key)
    }

    #[cfg(test)]
    pub(crate) const fn floor_level(&self) -> dangofbt_domain::Metres {
        self.solver.floor_level()
    }

    #[cfg(test)]
    pub(crate) fn settings_profile(&self) -> &SettingsProfile {
        self.world.settings_profile()
    }
}

fn duration_from_nanos(nanos: u128) -> Duration {
    const NANOS_PER_SECOND: u128 = 1_000_000_000;
    Duration::new(
        (nanos / NANOS_PER_SECOND) as u64,
        (nanos % NANOS_PER_SECOND) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{BONE_COUNT, BoneState};

    #[test]
    fn startup_uses_the_selected_profiles_solver_options() {
        let settings = SettingsProfile::from_json(
            r#"{
            "skeletonConfig": {
                "toggles": {"floorClip":false,"mocapMode":true,"useTrackerPositions":false},
                "ratios": {"predictionStrength":0.9,"interpolateUpperLegsTwistWithLowerLegs":0.2}
            }
        }"#,
        )
        .unwrap();
        let snapshot = PersistentSnapshot::from_profiles(
            Revision(0),
            Default::default(),
            settings,
            UserProfile::default(),
            Default::default(),
        );
        let core = TrackingCore::with_snapshot(
            SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
            &snapshot,
        );
        assert!(!core.solver.options.floor_clip);
        assert!(core.solver.options.mocap_mode);
        assert!(!core.solver.options.use_tracker_positions);
        assert_eq!(core.solver.options.prediction_strength, 0.9);
        assert_eq!(core.solver.options.upper_legs_twist, 0.2);
    }

    #[test]
    fn snap_timer_horizon_prevents_coarse_os_timer_from_starving_idle_pose_slots() {
        #[derive(Default)]
        struct PoseTimes(Vec<Duration>);
        impl EngineSink for PoseTimes {
            fn on_pose_solved(&mut self, frame: &PoseFrame) {
                self.0.push(frame.solved_at.0.as_duration());
            }
            fn on_bvh_frame(&mut self, _frame: &PoseFrame) {}
            fn on_effect(&mut self, _effect: EngineEffect) {}
        }

        let mut core = TrackingCore::new(SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]));
        let mut sink = PoseTimes::default();
        // Simulate Win32 15.625 ms timer wakeups oversleeping 0, 100, 200, and 300 ms slots
        // by 2.3..12.5 ms (> 500 µs MAX_TICK_LATENESS) when no ingress events are pending.
        for micros in [2_300_u64, 109_375, 203_125, 312_500] {
            let raw = MonoTime::from_elapsed(Duration::from_micros(micros));
            let horizon = core.snap_timer_horizon(raw);
            core.advance(
                SealedAdvance {
                    horizon,
                    events: &[],
                },
                &mut sink,
            );
        }
        assert_eq!(
            sink.0,
            [
                Duration::ZERO,
                Duration::from_millis(100),
                Duration::from_millis(200),
                Duration::from_millis(300),
            ]
        );
    }
}
