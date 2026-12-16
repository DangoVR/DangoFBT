//! Latest-value publication with three fixed pose buffers and at most two reader pins.

use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, TryLockError};

use dangofbt_domain::{FallbackFrameMeta, PoseFrame};

const SLOTS: usize = 3;
const INDEX_MASK: usize = 0b11;
const WRITING: usize = 0b100;

const fn pin_unit(index: usize) -> usize {
    1 << (3 + 2 * index)
}

const fn slot_pins(state: usize, index: usize) -> usize {
    (state / pin_unit(index)) & 0b11
}

#[derive(Debug)]
struct Shared {
    frames: [RwLock<(PoseFrame, FallbackFrameMeta)>; SLOTS],
    state: AtomicUsize,
}

/// Single writer for a preallocated, nonblocking latest pose pool.
#[derive(Debug)]
pub struct PosePool {
    shared: Arc<Shared>,
}

impl PosePool {
    /// Initializes the slots to the supplied starting pose.
    #[must_use]
    pub fn new(initial: PoseFrame) -> Self {
        Self {
            shared: Arc::new(Shared {
                state: AtomicUsize::new(0),
                frames: std::array::from_fn(|_| {
                    RwLock::new((initial, FallbackFrameMeta::default()))
                }),
            }),
        }
    }

    /// Creates a reader handle. Cloning handles does not reserve any slots.
    #[must_use]
    pub fn reader(&self) -> PoseReader {
        PoseReader {
            shared: Arc::clone(&self.shared),
        }
    }

    /// Publishes without allocation or waiting. The atomic reservation prevents
    /// a reader from pinning a candidate slot while the writer selects it.
    pub fn publish(&mut self, frame: &PoseFrame) {
        self.publish_with_fallback(frame, &FallbackFrameMeta::default());
    }

    /// Publishes a solved pose and its atomic fallback metadata into the same slot.
    pub fn publish_with_fallback(&mut self, frame: &PoseFrame, fallback: &FallbackFrameMeta) {
        let state = self.shared.state.fetch_or(WRITING, Ordering::AcqRel);
        let latest = state & INDEX_MASK;
        let index = (1..=SLOTS)
            .map(|offset| (latest + offset) % SLOTS)
            .find(|&index| slot_pins(state, index) == 0)
            .expect("three pose slots with at most two reader pins");
        {
            let mut slot = self.shared.frames[index]
                .try_write()
                .expect("a reserved writer slot has no read guards");
            *slot = (*frame, *fallback);
        }
        // Pin drops can change the counts but not the published index or the writer bit.
        self.shared
            .state
            .fetch_xor(WRITING | (latest ^ index), Ordering::Release);
    }
}

/// Shareable read-side handle for a [`PosePool`].
#[derive(Debug, Clone)]
pub struct PoseReader {
    shared: Arc<Shared>,
}

impl PoseReader {
    /// Borrows the latest pose if fewer than two readers are already pinned.
    /// Spins briefly across transient writer/CAS contention so high-rate pose publication
    /// does not cause viewports to blink back to rest pose; returns `None` only when two
    /// readers are already pinned or contention persists.
    #[must_use]
    pub fn pin_latest(&self) -> Option<PosePin<'_>> {
        const PIN_ATTEMPTS: usize = 64;
        let mut index = 0;
        let mut pinned = false;
        for _ in 0..PIN_ATTEMPTS {
            let state = self.shared.state.load(Ordering::Acquire);
            let pins = (0..SLOTS).map(|idx| slot_pins(state, idx)).sum::<usize>();
            if pins >= SLOTS - 1 {
                return None;
            }
            if state & WRITING != 0 {
                std::hint::spin_loop();
                continue;
            }
            index = state & INDEX_MASK;
            if self
                .shared
                .state
                .compare_exchange_weak(
                    state,
                    state + pin_unit(index),
                    Ordering::AcqRel,
                    Ordering::Acquire,
                )
                .is_ok()
            {
                pinned = true;
                break;
            }
            std::hint::spin_loop();
        }
        if !pinned {
            return None;
        }
        let slot = match self.shared.frames[index].try_read() {
            Ok(slot) => slot,
            Err(TryLockError::WouldBlock) => {
                unreachable!("a reserved reader slot is never written")
            }
            Err(TryLockError::Poisoned(_)) => {
                panic!("pose reader encountered poisoned slot {index}")
            }
        };
        Some(PosePin {
            slot: Some(slot),
            shared: &self.shared,
            index,
        })
    }
}

/// Read-only pose borrow. Dropping it releases both the slot and the reservation.
#[derive(Debug)]
pub struct PosePin<'a> {
    slot: Option<RwLockReadGuard<'a, (PoseFrame, FallbackFrameMeta)>>,
    shared: &'a Shared,
    index: usize,
}

impl PosePin<'_> {
    #[must_use]
    pub fn pose(&self) -> &PoseFrame {
        &self
            .slot
            .as_deref()
            .expect("pose pin owns its read guard until drop")
            .0
    }

    #[must_use]
    pub fn fallback(&self) -> &FallbackFrameMeta {
        &self
            .slot
            .as_deref()
            .expect("pose pin owns its read guard until drop")
            .1
    }
}

impl Deref for PosePin<'_> {
    type Target = PoseFrame;

    fn deref(&self) -> &Self::Target {
        self.pose()
    }
}

impl Drop for PosePin<'_> {
    fn drop(&mut self) {
        drop(self.slot.take());
        self.shared
            .state
            .fetch_sub(pin_unit(self.index), Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseTime, ProfileEpoch, Revision};

    #[test]
    fn two_old_pins_cannot_stall_the_writer() {
        let mut frame = PoseFrame {
            sequence: 0,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(0),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let mut pool = PosePool::new(frame);
        let reader = pool.reader();
        let first = reader.pin_latest().unwrap();
        frame.sequence = 1;
        pool.publish(&frame);
        let second = reader.pin_latest().unwrap();
        assert!(reader.pin_latest().is_none());

        for sequence in 2..=1000 {
            frame.sequence = sequence;
            pool.publish(&frame);
        }
        assert_eq!(first.sequence, 0);
        assert_eq!(second.sequence, 1);
        drop(second);
        assert_eq!(reader.pin_latest().unwrap().sequence, 1000);
    }
}
