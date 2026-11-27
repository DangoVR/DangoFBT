//! Deterministic sans-I/O `TrackingCore` state machine and replay journal.

#![forbid(unsafe_code)]

use std::num::NonZeroU64;
use std::time::Duration;

use slimevr_domain::{
    Bone, Command, CommandError, CommandReceipt, IngressEvent, JobId, MonoTime, PoseFrame,
    ProfileEpoch, Revision, Stamp,
};
use slimevr_solver::SkeletonSolver;
use slimevr_state::{BridgeTopology, OverviewSnapshot, PersistentSnapshot};

pub const ACTIVE_TICK: Duration = Duration::from_millis(2); // 500 Hz
pub const IDLE_TICK: Duration = Duration::from_millis(100); // 10 Hz

#[derive(Debug)]
pub enum WorldInput {
    Ingress(IngressEvent),
    Command {
        ticket_id: NonZeroU64,
        command: Command,
    },
    AsyncCompleted(AsyncOutcome),
}

#[derive(Debug)]
pub enum AsyncOutcome {
    ConfigSaved {
        durable_revision: Revision,
        ok: bool,
    },
    AutoBoneFinished {
        job: JobId,
        epoch: ProfileEpoch,
        result: Result<Box<[(Bone, f32)]>, &'static str>,
    },
    DeviceJobUpdated {
        job: JobId,
        status: JobProgress,
    },
}

#[derive(Debug, Clone)]
pub enum JobProgress {
    Running { pct: u8 },
    Completed,
    Failed(Box<str>),
    Cancelled,
}

#[derive(Debug)]
pub struct StampedWorldInput {
    pub stamp: Stamp,
    pub input: WorldInput,
}

/// Sealed monotonic batch from live runtime admission or offline capture replay.
#[derive(Debug)]
pub struct SealedAdvance<'a> {
    pub horizon: MonoTime,
    pub events: &'a [StampedWorldInput],
}

#[derive(Debug)]
pub enum EngineEffect {
    CommandReply {
        ticket_id: NonZeroU64,
        result: Result<CommandReceipt, CommandError>,
    },
    ScheduleSave {
        revision: Revision,
        snapshot: PersistentSnapshot,
    },
    TopologyChanged(BridgeTopology),
}

pub trait EngineSink {
    fn on_pose_solved(&mut self, frame: &PoseFrame);
    fn on_effect(&mut self, effect: EngineEffect);
}

/// Pure deterministic tracking core (`#![forbid(unsafe_code)]`, zero async/threads/sockets).
#[derive(Debug)]
pub struct TrackingCore {
    solver: SkeletonSolver,
    next_tick: MonoTime,
    last_horizon: MonoTime,
}

impl TrackingCore {
    #[must_use]
    pub fn new(solver: SkeletonSolver) -> Self {
        Self {
            solver,
            next_tick: MonoTime::ZERO,
            last_horizon: MonoTime::ZERO,
        }
    }

    pub fn advance(&mut self, _batch: SealedAdvance<'_>, _sink: &mut impl EngineSink) {
        let _ = (&mut self.solver, self.last_horizon);
        todo!("not implemented: Wave 1 S1 causal event & 500 Hz deadline loop")
    }

    #[inline]
    #[must_use]
    pub const fn next_deadline(&self) -> MonoTime {
        self.next_tick
    }

    #[must_use]
    pub fn project_overview(&self) -> OverviewSnapshot {
        todo!("not implemented: Wave 1 S1/S3 overview projection")
    }
}
