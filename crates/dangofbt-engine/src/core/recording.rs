use dangofbt_domain::{
    Bone, GameSupport, GameWrist, MonoTime, PoseFrame, PoseTime, RecordingAliases, Stamp,
};

use super::{ACTIVE_TICK, IDLE_TICK, TrackingCore};

impl TrackingCore {
    #[must_use]
    pub fn recording_checkpoint(&mut self) -> Box<Self> {
        Box::new(Self {
            world: self.world.recording_checkpoint(),
            solver: self.solver.clone(),
            ..*self
        })
    }

    /// Replaces private data on the writer's detached snapshot, never on the live core.
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        self.world.redact_recording(aliases);
    }

    /// Display origin. Deadlines and event timestamps retain the original clock.
    #[must_use]
    pub fn recording_origin(&self) -> MonoTime {
        self.last_horizon.unwrap_or(MonoTime::ZERO)
    }

    /// `None` allows the first batch to include inputs stamped at zero.
    #[must_use]
    pub const fn recording_horizon(&self) -> Option<MonoTime> {
        self.last_horizon
    }

    #[must_use]
    pub const fn recording_stamp(&self) -> Option<Stamp> {
        self.last_stamp
    }

    /// Projects the most recent solve without advancing any filter or grid slot.
    #[must_use]
    pub fn recording_pose(&self) -> Option<PoseFrame> {
        let solved_at = PoseTime(self.last_tick?);
        let bones = *self.solver.latest();
        Some(PoseFrame {
            sequence: self.sequence,
            profile_epoch: self.world.profile_epoch(),
            topology_revision: self.world.topology().latest().topology_revision,
            solved_at,
            head_position: Some(bones[Bone::Head.index()].head),
            bones,
        })
    }

    /// Bootstrap a checkpoint before the first replayed solve supplies its own observations.
    #[must_use]
    pub fn recording_game_inputs(&self) -> ([Option<GameWrist>; 2], [GameSupport; 2]) {
        let Some(at) = self.last_tick else {
            return Default::default();
        };
        (self.world.game_wrists(at), self.solver.game_support())
    }

    /// Checks decoded scheduler and world invariants before a player accesses the checkpoint.
    pub fn validate_recording(&self) -> Result<(), &'static str> {
        if !matches!(self.interval, ACTIVE_TICK | IDLE_TICK)
            || !self
                .next_tick
                .as_duration()
                .as_nanos()
                .is_multiple_of(self.interval.as_nanos())
            || self.last_tick.is_some() != (self.sequence != 0)
            || self.sequence == u64::MAX
            || self.last_tick > self.last_horizon
            || self.last_stamp.map(|stamp| stamp.at) > self.last_horizon
            || self
                .last_horizon
                .is_some_and(|at| self.next_deadline() <= at)
            || (self.last_horizon.is_none() && self.next_tick != MonoTime::ZERO)
        {
            return Err("invalid recording clock");
        }
        self.world.validate_recording()
    }

    #[must_use]
    pub fn recording_diagnostics(&self) -> String {
        format!(
            "{}\n{}",
            self.world.recording_diagnostics(),
            self.solver.recording_diagnostics()
        )
    }
}
