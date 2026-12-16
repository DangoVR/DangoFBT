//! Bounded, globally ordered admission for a single tracking world.

use std::collections::VecDeque;
use std::fmt;
use std::num::NonZeroU64;
use std::time::Duration;

use dangofbt_domain::{IngressEvent, MonoTime, Stamp};

use crate::{SealedAdvance, StampedWorldInput, WorldInput};

/// Result of admitting one world input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Accepted(Stamp),
    SampleDropped,
}

/// Reliable input that could not be queued; the caller retains it for retry.
#[derive(Debug)]
pub struct AdmissionFull {
    input: Box<WorldInput>,
}

impl AdmissionFull {
    /// Recovers the original reliable input for a later admission attempt.
    #[must_use]
    pub fn into_input(self) -> WorldInput {
        *self.input
    }
}

impl fmt::Display for AdmissionFull {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("reliable admission queue is full")
    }
}

impl std::error::Error for AdmissionFull {}

/// Shared admission point for all producers of one world. The host serializes access.
/// Only samples are droppable; a full reliable queue returns ownership for backpressure.
#[derive(Debug)]
pub struct AdmissionRing {
    queued: VecDeque<StampedWorldInput>,
    sealed: Vec<StampedWorldInput>,
    capacity: usize,
    sample_limit: usize,
    last_stamp: Option<Stamp>,
    horizon: Option<MonoTime>,
}

impl AdmissionRing {
    /// Preallocates slots and reserves the requested tail capacity for reliable inputs.
    ///
    /// # Panics
    /// Panics if the total capacity is zero or the reserve exceeds the capacity.
    #[must_use]
    pub fn new(capacity: usize, reserved: usize) -> Self {
        assert!(
            capacity > 0 && reserved <= capacity,
            "invalid admission capacity {capacity} with reserve {reserved}"
        );
        Self {
            queued: VecDeque::with_capacity(capacity),
            sealed: Vec::new(),
            capacity,
            sample_limit: capacity - reserved,
            last_stamp: None,
            horizon: None,
        }
    }

    /// Stamps an accepted input without altering any hardware capture or sample pose time.
    /// Admission never moves backward or admits inputs into an already sealed horizon.
    ///
    /// # Errors
    /// Returns the original input when a reliable producer must wait or reject its request.
    pub fn admit(&mut self, now: MonoTime, input: WorldInput) -> Result<Admission, AdmissionFull> {
        let sample = matches!(input, WorldInput::Ingress(IngressEvent::Sample { .. }));
        if sample && self.queued.len() >= self.sample_limit {
            return Ok(Admission::SampleDropped);
        }
        if self.queued.len() == self.capacity {
            return Err(AdmissionFull {
                input: Box::new(input),
            });
        }

        let at = self.horizon.map_or(now, |horizon| {
            now.max(MonoTime::from_elapsed(
                horizon.as_duration() + Duration::from_nanos(1),
            ))
        });
        let stamp = self.last_stamp.map_or(
            Stamp {
                at,
                seq: NonZeroU64::MIN,
            },
            |last| Stamp {
                at: at.max(last.at),
                seq: last
                    .seq
                    .checked_add(1)
                    .expect("world admission sequence exhausted"),
            },
        );
        self.last_stamp = Some(stamp);
        self.queued.push_back(StampedWorldInput { stamp, input });
        Ok(Admission::Accepted(stamp))
    }

    /// Drains all admitted inputs up through the inclusive horizon into `out` in `(at, seq)` order.
    ///
    /// # Panics
    /// Panics if the horizon moves backward.
    pub fn seal_into(&mut self, horizon: MonoTime, out: &mut Vec<StampedWorldInput>) {
        assert!(
            self.horizon.is_none_or(|previous| horizon >= previous),
            "admission horizon moved backward to {horizon:?}"
        );
        self.horizon = Some(horizon);
        out.clear();
        while self
            .queued
            .front()
            .is_some_and(|event| event.stamp.at <= horizon)
        {
            out.extend(self.queued.pop_front());
        }
    }

    /// Seals all admitted inputs up through the inclusive horizon, in `(at, seq)` order.
    ///
    /// # Panics
    /// Panics if the horizon moves backward.
    pub fn seal(&mut self, horizon: MonoTime) -> SealedAdvance<'_> {
        let mut sealed = std::mem::take(&mut self.sealed);
        if sealed.capacity() == 0 {
            sealed.reserve(self.capacity);
        }
        self.seal_into(horizon, &mut sealed);
        self.sealed = sealed;
        SealedAdvance {
            horizon,
            events: &self.sealed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    use dangofbt_domain::{Command, TrackerKey};

    #[test]
    fn seal_into_leaves_internal_sealed_scratch_unallocated() {
        let mut ring = AdmissionRing::new(16, 4);
        assert_eq!(ring.sealed.capacity(), 0);

        let key = TrackerKey {
            slot: 0,
            generation: NonZeroU64::MIN,
        };
        let t0 = MonoTime::from_elapsed(Duration::from_millis(10));
        assert!(matches!(
            ring.admit(
                t0,
                WorldInput::Command {
                    ticket_id: NonZeroU64::MIN,
                    command: Command::AssignTracker {
                        tracker: key,
                        epoch: dangofbt_domain::ProfileEpoch(0),
                        bone: None,
                    },
                },
            ),
            Ok(Admission::Accepted(_))
        ));

        let mut out = Vec::new();
        ring.seal_into(t0, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(ring.sealed.capacity(), 0);

        let batch = ring.seal(t0);
        assert!(batch.events.is_empty());
        assert!(ring.sealed.capacity() >= 16);
    }
}
