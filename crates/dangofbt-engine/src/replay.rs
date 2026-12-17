//! Replay uses original admission stamps and original live advance horizons.

use dangofbt_domain::{Command, MonoTime, RecordingAliases};

use crate::{
    AsyncOutcome, EngineSink, JobProgress, SealedAdvance, StampedWorldInput, TrackingCore,
    WorldInput,
};

/// One owned live batch, including empty advances and their observed wake-up time.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct ReplayBatch {
    pub horizon: MonoTime,
    pub events: Vec<StampedWorldInput>,
}

impl ReplayBatch {
    /// Replaces private data using the same aliases as the starting checkpoint.
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        for event in &mut self.events {
            match &mut event.input {
                WorldInput::Ingress(event) => aliases.ingress(event),
                WorldInput::Command { command, .. } => {
                    aliases.command(command);
                    if let Command::SetEngineSetting { key, json } = command
                        && !dangofbt_state::redact_recording_setting(key, json)
                    {
                        *key = Box::default();
                    }
                }
                WorldInput::ImportConfig { payload, .. } => payload.redact_recording(aliases),
                WorldInput::ConfigImported { .. } => {}
                WorldInput::AsyncCompleted(outcome) => match outcome {
                    AsyncOutcome::HostChecklistUpdated(facts) => facts.redact_recording(aliases),
                    AsyncOutcome::DeviceJobUpdated {
                        status: JobProgress::Failed(message),
                        ..
                    } => *message = Box::default(),
                    AsyncOutcome::ConfigSaved { .. }
                    | AsyncOutcome::ProfileEdited { .. }
                    | AsyncOutcome::AutoBoneProgress { .. }
                    | AsyncOutcome::AutoBoneFinished { .. }
                    | AsyncOutcome::DeviceJobUpdated { .. } => {}
                },
            }
        }
    }

    /// Borrows this replay record in the live core's input format.
    #[must_use]
    pub fn as_advance(&self) -> SealedAdvance<'_> {
        SealedAdvance {
            horizon: self.horizon,
            events: &self.events,
        }
    }
}

/// In-memory deterministic journal. Encoding and storage belong to the host.
#[derive(Debug, Default, Clone)]
pub struct ReplayJournal {
    batches: Vec<ReplayBatch>,
}

impl ReplayJournal {
    /// Records the sealed input exactly as sent to `TrackingCore::advance`.
    /// Empty advances reproduce the scheduler's decisions to solve or skip grid slots.
    pub fn record(&mut self, batch: &SealedAdvance<'_>) {
        self.batches.push(ReplayBatch {
            horizon: batch.horizon,
            events: batch.events.to_vec(),
        });
    }

    /// Returns the recorded advances in capture order.
    #[must_use]
    pub fn batches(&self) -> &[ReplayBatch] {
        &self.batches
    }
}

/// Owns a fresh core and a virtual clock independent of wall-clock time.
#[derive(Debug)]
pub struct ReplayRunner {
    core: TrackingCore,
    now: MonoTime,
}

impl ReplayRunner {
    /// Starts a replay with the same initial state as the live world.
    #[must_use]
    pub const fn new(core: TrackingCore) -> Self {
        Self {
            core,
            now: MonoTime::ZERO,
        }
    }

    /// Applies a single record and moves the virtual clock to its sealed horizon.
    pub fn advance(&mut self, batch: &ReplayBatch, sink: &mut impl EngineSink) {
        self.core.advance(batch.as_advance(), sink);
        self.now = batch.horizon;
    }

    /// Plays a complete journal without using the system clock or sleeping.
    pub fn run(&mut self, journal: &ReplayJournal, sink: &mut impl EngineSink) {
        for batch in journal.batches() {
            self.advance(batch, sink);
        }
    }

    /// Inclusive horizon most recently consumed by the runner.
    #[must_use]
    pub const fn now(&self) -> MonoTime {
        self.now
    }

    /// Read-only access to the state reached by replay.
    #[must_use]
    pub const fn core(&self) -> &TrackingCore {
        &self.core
    }
}
