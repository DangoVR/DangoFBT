//! Live `.dangofbt_rec` capture session state and background writer worker.

use std::fs::File;
use std::io;
use std::mem;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{CommandReceipt, MonoTime};
use dangofbt_engine::{EngineEffect, ReplayBatch, StampedWorldInput, TrackingCore};
use dangofbt_state::ResetFeedbackKind;

use super::{Record, TakeWriter};

const QUEUE_DEPTH: usize = 512;
const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(15);

/// Deterministic side-effect observation recorded alongside each sealed input batch.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub enum Observation {
    Solved(MonoTime),
    Skipped {
        first: MonoTime,
        interval: Duration,
        count: u128,
    },
    BvhStart(bool),
    BvhStop,
    Command {
        ticket_id: NonZeroU64,
        result: String,
    },
    Reset {
        at: MonoTime,
        kind: String,
    },
    Save(u64),
    AutoBoneStarted(NonZeroU64),
    AutoBoneCancelled(NonZeroU64),
}

impl Observation {
    /// Converts a deterministic [`EngineEffect`] into a recorded observation, if tracked.
    #[must_use]
    pub fn effect(effect: &EngineEffect) -> Option<Self> {
        Some(match effect {
            EngineEffect::CommandReply { ticket_id, result } => Self::Command {
                ticket_id: *ticket_id,
                result: match result {
                    Ok(CommandReceipt::Applied { accepted_rev }) => {
                        format!("applied r{}", accepted_rev.0)
                    }
                    Ok(CommandReceipt::Unchanged { current_rev }) => {
                        format!("unchanged r{}", current_rev.0)
                    }
                    Ok(CommandReceipt::JobStarted { job, accepted_rev }) => {
                        format!("started job {} r{}", job.0, accepted_rev.0)
                    }
                    Err(error) => format!("rejected: {error}"),
                },
            },
            EngineEffect::PoseSlotsSkipped {
                first,
                interval,
                count,
            } => Self::Skipped {
                first: *first,
                interval: *interval,
                count: *count,
            },
            EngineEffect::BvhRecordingStopped => Self::BvhStop,
            EngineEffect::ScheduleSave { revision, .. } => Self::Save(revision.0),
            EngineEffect::StartAutoBoneJob { job, .. } => Self::AutoBoneStarted(job.0),
            EngineEffect::CancelAutoBoneJob { job } => Self::AutoBoneCancelled(job.0),
            _ => return None,
        })
    }

    /// Creates a reset observation from a solver reset feedback notification.
    #[must_use]
    pub fn reset(at: MonoTime, kind: ResetFeedbackKind) -> Self {
        Self::Reset {
            at,
            kind: format!("{kind:?}"),
        }
    }

    /// Returns the solve timestamp if this observation is [`Self::Solved`].
    #[must_use]
    pub fn solved_at(&self) -> Option<MonoTime> {
        match self {
            Self::Solved(at) => Some(*at),
            _ => None,
        }
    }

    /// Returns the BVH open outcome if this observation is [`Self::BvhStart`].
    #[must_use]
    pub fn bvh_outcome(&self) -> Option<bool> {
        match self {
            Self::BvhStart(ok) => Some(*ok),
            _ => None,
        }
    }

    /// Returns a human-readable marker label for replay timelines.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Solved(_) => "Pose solved".into(),
            Self::Skipped { count, .. } => format!("Skipped {count} pose slots"),
            Self::BvhStart(true) => "BVH started".into(),
            Self::BvhStart(false) => "BVH open failed".into(),
            Self::BvhStop => "BVH stopped".into(),
            Self::Command { ticket_id, result } => format!("Command #{ticket_id}: {result}"),
            Self::Reset { kind, .. } => format!("{kind} reset"),
            Self::Save(revision) => format!("Save requested r{revision}"),
            Self::AutoBoneStarted(job) => format!("AutoBone #{job} started"),
            Self::AutoBoneCancelled(job) => format!("AutoBone #{job} cancelled"),
        }
    }
}

/// Snapshot of live `.dangofbt_rec` recording progress and errors.
#[derive(Debug, Clone)]
pub struct CaptureStatus {
    pub phase: &'static str,
    pub elapsed_ms: u64,
    /// Capture start in Unix milliseconds, independent of the solver clock.
    pub recorded_at_ms: u64,
    pub path: String,
    pub error: Option<String>,
}

impl Default for CaptureStatus {
    fn default() -> Self {
        Self {
            phase: "idle",
            elapsed_ms: 0,
            recorded_at_ms: 0,
            path: String::new(),
            error: None,
        }
    }
}

type Status = Arc<Mutex<CaptureStatus>>;

/// Shared admission-side capture start/stop state.
#[derive(Debug, Default)]
pub struct CaptureControl {
    status: Status,
    pending: Boundary,
}

impl CaptureControl {
    /// Returns the current capture status snapshot.
    #[must_use]
    pub fn status(&self) -> CaptureStatus {
        self.status.lock().expect("capture status poisoned").clone()
    }

    /// Queues a prepared capture session to start on the next sealed batch.
    pub fn start(&mut self, request: Start) -> Result<(), String> {
        if !matches!(
            self.status.lock().expect("capture status poisoned").phase,
            "idle" | "saved" | "error"
        ) {
            return Err("A recording is already in progress".into());
        }
        self.status = Arc::clone(&request.session.status);
        self.pending = Boundary {
            start: Some(request),
            stop: false,
        };
        Ok(())
    }

    /// Queues the active capture session to stop after the next sealed batch.
    pub fn stop(&mut self) -> Result<(), String> {
        let mut status = self.status.lock().expect("capture status poisoned");
        if !matches!(status.phase, "starting" | "recording") {
            return Err("No active recording".into());
        }
        status.phase = "saving";
        self.pending.stop = true;
        Ok(())
    }

    /// Returns `true` if a start or stop transition is pending for the solver loop.
    #[must_use]
    pub fn pending(&self) -> bool {
        self.pending.start.is_some() || self.pending.stop
    }

    /// Takes the pending boundary transition for the solver loop.
    pub fn seal(&mut self) -> Boundary {
        mem::take(&mut self.pending)
    }
}

// Seal both edges with the inputs: start precedes this batch, stop follows it.
/// Capture start/stop transition sealed alongside one batch of solver inputs.
#[derive(Debug, Default)]
pub struct Boundary {
    start: Option<Start>,
    pub stop: bool,
}

enum Message {
    Checkpoint(Box<TrackingCore>),
    Batch(Record),
}

#[derive(Debug)]
struct Session {
    tx: SyncSender<Message>,
    recycled: Receiver<Record>,
    status: Status,
    checkpoint: Option<MonoTime>,
}

/// Prepared capture session whose writer thread is spawned and ready for its initial checkpoint.
#[derive(Debug)]
pub struct Start {
    session: Session,
    worker: JoinHandle<()>,
}

impl Start {
    /// Spawns the background capture writer thread for `path` without touching the solver lock.
    pub fn prepare(path: PathBuf, build: String) -> io::Result<Self> {
        let recorded_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|age| u64::try_from(age.as_millis()).ok())
            .filter(|&ms| ms <= super::MAX_UNIX_MS)
            .ok_or_else(|| io::Error::other("System clock outside supported recording dates"))?;
        let status = Arc::new(Mutex::new(CaptureStatus {
            phase: "starting",
            recorded_at_ms,
            path: path.to_string_lossy().into_owned(),
            ..CaptureStatus::default()
        }));
        let (tx, rx) = mpsc::sync_channel(QUEUE_DEPTH);
        let (recycle, recycled) = mpsc::sync_channel(QUEUE_DEPTH);
        let shared = Arc::clone(&status);
        let worker = thread::Builder::new()
            .name("dangofbt-capture".into())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let result = write_capture(&path, build, recorded_at_ms, rx, recycle, &shared);
                let mut status = shared.lock().expect("capture status poisoned");
                if let Err(err) = result {
                    status.error = Some(err.to_string());
                }
                status.phase = if status.error.is_some() {
                    "error"
                } else {
                    "saved"
                };
            })?;
        Ok(Self {
            session: Session {
                tx,
                recycled,
                status,
                checkpoint: None,
            },
            worker,
        })
    }
}

fn write_capture(
    path: &Path,
    build: String,
    recorded_at_ms: u64,
    rx: Receiver<Message>,
    recycle: SyncSender<Record>,
    status: &Status,
) -> io::Result<()> {
    let Ok(Message::Checkpoint(core)) = rx.recv() else {
        return Err(io::Error::other(
            "Recording stopped before its initial checkpoint",
        ));
    };
    let origin = core.recording_origin();
    let mut writer = TakeWriter::new(File::create_new(path)?, core, origin, build, recorded_at_ms)?;
    {
        let mut status = status.lock().expect("capture status poisoned");
        if status.phase == "starting" {
            status.phase = "recording";
        }
    }
    for message in rx {
        match message {
            Message::Checkpoint(core) => writer.checkpoint(core)?,
            Message::Batch(mut record) => {
                let elapsed = record
                    .batch
                    .horizon
                    .as_duration()
                    .saturating_sub(origin.as_duration());
                writer.write(&mut record)?;
                status.lock().expect("capture status poisoned").elapsed_ms =
                    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
                record.batch.events.clear();
                record.observed.clear();
                let _ = recycle.try_send(record);
            }
        }
    }
    writer.finish()
}

/// Solver-owned capture driver that emits periodic checkpoints and sealed input batches.
#[derive(Debug, Default)]
pub struct Capture {
    active: Option<Session>,
    worker: Option<JoinHandle<()>>,
    observed: Vec<Observation>,
}

impl Capture {
    /// Applies any sealed start boundary and emits an initial or periodic checkpoint if due.
    pub fn begin(&mut self, boundary: Boundary, core: &mut TrackingCore) {
        if let Some(start) = boundary.start {
            self.active = Some(start.session);
            self.worker = Some(start.worker);
        }
        let Some(active) = &mut self.active else {
            return;
        };
        let now = core.recording_origin();
        if active.checkpoint.is_none_or(|last| {
            now.checked_since(last)
                .is_some_and(|age| age >= CHECKPOINT_INTERVAL)
        }) {
            active.checkpoint = Some(now);
            self.send(Message::Checkpoint(core.recording_checkpoint()));
        }
    }

    /// Records an observation for the in-flight batch when a capture session is active.
    pub fn observe(&mut self, make: impl FnOnce() -> Option<Observation>) {
        if self.active.is_some()
            && let Some(observation) = make()
        {
            self.observed.push(observation);
        }
    }

    /// Ships the completed batch and observations to the writer thread and stops if requested.
    pub fn append(&mut self, horizon: MonoTime, events: &mut Vec<StampedWorldInput>, stop: bool) {
        let Some(active) = &self.active else { return };
        let mut record = active.recycled.try_recv().unwrap_or_else(|_| Record {
            batch: ReplayBatch {
                horizon,
                events: Vec::new(),
            },
            observed: Vec::new(),
        });
        record.batch.horizon = horizon;
        mem::swap(events, &mut record.batch.events);
        mem::swap(&mut self.observed, &mut record.observed);
        self.send(Message::Batch(record));
        if stop {
            self.active = None;
        }
    }

    fn send(&mut self, message: Message) {
        let Some(active) = &self.active else { return };
        if let Err(err) = active.tx.try_send(message) {
            if let TrySendError::Full(_) = err {
                let mut status = active.status.lock().expect("capture status poisoned");
                if status.phase != "error" {
                    status.phase = "saving";
                    status.error = Some("Recording stopped because the writer fell behind".into());
                }
            }
            self.active = None;
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.active = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
