//! Report admission, microbatching, loss recovery and bounded resequencing.
use super::{Batch, Datagram, Report};
use crate::hid::{HidProtocolVersion, RCV_HID_TYPE_CMD_ACK, v3_packet_len};
use crate::hid_cmd::{HidCmdStatus, OP_CLEAR, OP_REMOVE, decode_ack};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Delivery {
    Reliable { changes_state: bool },
    Motion,
}

/// Only the receiving host negotiates the protocol. A mode transition is
/// committed by the next reliable report, before releasing motion in its epoch.
#[derive(Debug)]
pub struct Classifier {
    mode: HidProtocolVersion,
    registrations: [Option<[u8; 14]>; 256],
    infos: [Option<[u8; 10]>; 256],
    changed: bool,
}

impl Default for Classifier {
    fn default() -> Self {
        Self {
            mode: HidProtocolVersion::DetectingFirstReport,
            registrations: [None; 256],
            infos: [None; 256],
            changed: false,
        }
    }
}

impl Classifier {
    pub fn set_mode(&mut self, mode: HidProtocolVersion) {
        if self.mode != mode {
            self.registrations.fill(None);
            self.infos.fill(None);
            self.mode = mode;
            self.changed = true;
        }
    }

    /// Stateless check for reports that are strictly replaceable motion in `mode`
    /// and never alter registration, info, or protocol state.
    pub fn is_replaceable_motion(mode: HidProtocolVersion, bytes: &[u8]) -> bool {
        if bytes.is_empty() || bytes.len() > 64 {
            return false;
        }
        match mode {
            HidProtocolVersion::DetectingFirstReport => false,
            HidProtocolVersion::LegacyV2 => {
                if bytes.get(1) == Some(&205)
                    && crate::hid::v3_basic_dongle_protocol_version(bytes).is_some()
                {
                    return false;
                }
                let (slots, tail) = bytes.as_chunks::<16>();
                tail.is_empty() && slots.iter().all(|slot| matches!(slot[0], 1 | 2 | 4 | 0xf8))
            }
            HidProtocolVersion::V3 => {
                let mut rest = bytes;
                let mut packets = 0usize;
                while !rest.is_empty() {
                    if rest[0] == 0 && rest.iter().all(|b| *b == 0) {
                        break;
                    }
                    let Some((raw, tail)) =
                        v3_packet_len(rest).and_then(|len| rest.split_at_checked(len))
                    else {
                        return false;
                    };
                    if !matches!(raw[1], 8..=14) {
                        return false;
                    }
                    packets += 1;
                    rest = tail;
                }
                packets > 0
            }
        }
    }

    pub fn classify(&mut self, bytes: &[u8]) -> Delivery {
        let mut state = std::mem::take(&mut self.changed);
        let mut safe = !bytes.is_empty() && bytes.len() <= 64;
        match self.mode {
            HidProtocolVersion::DetectingFirstReport => safe = false,
            HidProtocolVersion::LegacyV2 => {
                let (slots, tail) = bytes.as_chunks::<16>();
                safe &= tail.is_empty();
                for slot in slots {
                    match slot[0] {
                        1 | 2 | 4 | 0xf8 => {}
                        RCV_HID_TYPE_CMD_ACK => {
                            safe = false;
                            if decode_ack(slot).is_ok_and(|ack| {
                                ack.status == HidCmdStatus::Ok
                                    && matches!(ack.opcode, OP_REMOVE | OP_CLEAR)
                            }) {
                                self.registrations.fill(None);
                                state = true;
                            }
                        }
                        255 => {
                            let entry = &mut self.registrations[usize::from(slot[1])];
                            let value = slot[2..].try_into().expect("14-byte registration");
                            if *entry != Some(value) {
                                *entry = Some(value);
                                state = true;
                            }
                        }
                        0 => {
                            safe = false;
                            let entry = &mut self.infos[usize::from(slot[1])];
                            let value = slot[5..15].try_into().expect("10-byte static info");
                            if *entry != Some(value) {
                                *entry = Some(value);
                                state = true;
                            }
                        }
                        _ => safe = false,
                    }
                }
                // Late v3 negotiation must not pass through stale v2 slot state.
                if bytes.get(1) == Some(&205)
                    && crate::hid::v3_basic_dongle_protocol_version(bytes).is_some()
                {
                    state = true;
                }
            }
            HidProtocolVersion::V3 => {
                let mut rest = bytes;
                let mut packets = 0;
                while !rest.is_empty() {
                    if rest[0] == 0 && rest.iter().all(|b| *b == 0) {
                        break;
                    }
                    let Some((raw, tail)) =
                        v3_packet_len(rest).and_then(|len| rest.split_at_checked(len))
                    else {
                        safe = false;
                        break;
                    };
                    packets += 1;
                    safe &= matches!(raw[1], 8..=14);
                    state |= matches!(raw[1], 0 | 15..=20 | 205 | 208);
                    rest = tail;
                }
                safe &= packets > 0;
            }
        }
        if safe && !state {
            Delivery::Motion
        } else {
            Delivery::Reliable {
                changes_state: state,
            }
        }
    }
}

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Redundancy {
    #[default]
    Off,
    Copy1,
    Copy2,
}

impl Redundancy {
    /// Hysteresis avoids flapping at 0.5% and 3%.
    pub fn update(self, loss_permille: u16, burst: bool) -> Self {
        if burst || loss_permille >= 30 || (self == Self::Copy2 && loss_permille >= 25) {
            Self::Copy2
        } else if loss_permille >= 5 || (self != Self::Off && loss_permille >= 3) {
            Self::Copy1
        } else {
            Self::Off
        }
    }
}

/// A separate sender lives for each open device. No copy crosses an epoch.
#[derive(Debug, Default)]
pub struct BatchSender {
    reports: Vec<Report>,
    previous: VecDeque<Batch>,
    seq: u32,
    pub redundancy: Redundancy,
    pub high_jitter: bool,
}

impl BatchSender {
    pub fn deadline(&self) -> Option<u64> {
        self.reports.first().map(|first| {
            first
                .us
                .saturating_add(if self.high_jitter { 2500 } else { 1000 })
        })
    }

    /// Timer ticks are sampled before draining the USB queue. A report may
    /// already be newer than the last tick and still belong to this burst.
    pub fn due(&self, now: u64) -> bool {
        self.reports.len() >= 6 || self.deadline().is_some_and(|deadline| now >= deadline)
    }

    pub fn must_flush(&self, next_us: u64) -> bool {
        self.due(next_us) || self.reports.last().is_some_and(|last| next_us < last.us)
    }

    /// Call `flush` when this returns the report back.
    pub fn push(&mut self, report: Report) -> Result<(), Report> {
        if self.must_flush(report.us) {
            return Err(report);
        }
        self.reports.push(report);
        Ok(())
    }

    pub fn flush(&mut self, generation: u32, epoch: u32) -> Option<Datagram> {
        if self.reports.is_empty() {
            return None;
        }
        let primary = Batch {
            epoch,
            seq: self.seq,
            reports: std::mem::take(&mut self.reports),
        };
        self.seq = self.seq.wrapping_add(1);
        let copy = match self.redundancy {
            Redundancy::Off => None,
            Redundancy::Copy1 => self.previous.front(),
            Redundancy::Copy2 => self.previous.get(1),
        }
        .filter(|b| b.epoch == epoch)
        .cloned();
        if self.previous.len() == 2 {
            self.previous.pop_back();
        }
        self.previous.push_front(primary.clone());
        Some(Datagram::Motion {
            generation,
            primary,
            copy,
        })
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LinkStats {
    pub delivered: u64,
    pub lost: u64,
    pub recovered: u64,
    pub bursts: u64,
    pub observed: u64,
    pub missing: u64,
    pub jitter_us: u32,
}

impl LinkStats {
    /// Pre-repair network loss drives redundancy. Recovered batches count once.
    pub fn loss_permille(self) -> u16 {
        (self
            .missing
            .saturating_mul(1000)
            .checked_div(self.observed)
            .unwrap_or(0)
            .min(1000)) as u16
    }
}

/// Settle primary loss separately from decoder delivery. A late or superseded
/// epoch still arrived over the network, and a copy isn't a second primary.
/// Waiting 32 sequences also keeps harmless reorder out of the feedback.
#[derive(Debug, Default)]
struct LossWindow {
    base: u32,
    primary: u32,
    copies: u32,
    run: u32,
}

impl LossWindow {
    fn observe(&mut self, seq: u32, copy: Option<u32>, stats: &mut LinkStats) {
        let distance = seq.wrapping_sub(self.base);
        if distance > i32::MAX as u32 {
            return;
        }
        let shift = distance.saturating_sub(31);
        for _ in 0..shift.min(32) {
            if self.primary & 1 == 0 {
                self.missed(1, self.copies & 1 == 0, stats);
            } else {
                self.run = 0;
            }
            self.primary >>= 1;
            self.copies >>= 1;
        }
        if shift > 32 {
            // A large sequence jump must take bounded work.
            self.missed(shift - 32, true, stats);
        }
        self.base = self.base.wrapping_add(shift);
        stats.observed += u64::from(shift);
        self.primary |= 1 << seq.wrapping_sub(self.base);
        if let Some(copy) = copy {
            self.copies |= 1u32.checked_shl(copy.wrapping_sub(self.base)).unwrap_or(0);
        }
    }

    fn missed(&mut self, count: u32, unrecovered: bool, stats: &mut LinkStats) {
        stats.missing += u64::from(count);
        if unrecovered {
            stats.lost += u64::from(count);
        }
        let run = self.run.saturating_add(count);
        stats.bursts += u64::from(self.run < 2 && run >= 2);
        self.run = run;
    }
}

#[derive(Debug)]
struct Waiting {
    batch: Batch,
    arrival: u64,
    recovered: bool,
}

/// A 32-batch duplicate window and at most 16 queued batches per device.
/// The caller supplies host socket arrival times, including for held copies.
#[derive(Debug, Default)]
pub struct MotionReceiver {
    next: u32,
    seen: u32,
    epoch: u32,
    delivered_epoch: u32,
    queued: Vec<Waiting>,
    pub v3: bool,
    pub stats: LinkStats,
    network: LossWindow,
    last: Option<(u64, u64)>,
}

impl MotionReceiver {
    /// Advance only after the matching reliable report has entered the ordered decoder queue.
    pub fn apply(&mut self, epoch: u32, now: u64) {
        self.queued.retain(|w| {
            w.batch.epoch >= epoch
                && (w.batch.epoch == self.epoch || now.saturating_sub(w.arrival) < 50_000)
        });
        self.epoch = epoch;
    }

    pub fn receive(
        &mut self,
        primary: Batch,
        copy: Option<Batch>,
        arrival: u64,
        mut emit: impl FnMut(Batch, u64),
    ) {
        self.network
            .observe(primary.seq, copy.as_ref().map(|b| b.seq), &mut self.stats);
        if let Some(first) = primary.reports.first()
            && self.last.is_none_or(|(ts, _)| first.us > ts)
        {
            if let Some((previous, rx)) = self.last
                && first.us > previous
                && arrival >= rx
            {
                let variation = (arrival - rx).abs_diff(first.us - previous).min(1_000_000) as u32;
                self.stats.jitter_us = (7 * self.stats.jitter_us + variation) / 8;
            }
            self.last = Some((first.us, arrival));
        }
        if let Some(copy) = copy {
            self.enqueue(copy, arrival, true, &mut emit);
        }
        self.enqueue(primary, arrival, false, &mut emit);
        self.drain(arrival, emit);
    }

    fn enqueue(
        &mut self,
        batch: Batch,
        arrival: u64,
        recovered: bool,
        emit: &mut impl FnMut(Batch, u64),
    ) {
        if batch.epoch < self.epoch || self.queued.iter().any(|w| w.batch.seq == batch.seq) {
            return;
        }
        let behind = self.next.wrapping_sub(batch.seq);
        if (1..=0x8000_0000).contains(&behind) {
            if self.v3
                || batch.epoch != self.epoch
                || behind > 32
                || self.seen & (1 << (behind - 1)) != 0
            {
                return;
            }
            self.seen |= 1 << (behind - 1);
            self.deliver(
                Waiting {
                    batch,
                    arrival,
                    recovered,
                },
                emit,
            );
            return;
        }
        if self.queued.len() == 16 {
            self.drain(arrival, &mut *emit);
            if self.queued.len() == 16 {
                if batch.epoch == self.epoch
                    && let Some((index, _)) = self
                        .queued
                        .iter()
                        .enumerate()
                        .filter(|(_, w)| w.batch.epoch > self.epoch)
                        .min_by_key(|(_, w)| w.arrival)
                {
                    self.queued.swap_remove(index);
                } else {
                    return;
                }
            }
        }
        self.queued.push(Waiting {
            batch,
            arrival,
            recovered,
        });
    }

    fn deliver(&mut self, wait: Waiting, emit: &mut impl FnMut(Batch, u64)) {
        self.delivered_epoch = wait.batch.epoch;
        self.stats.delivered += 1;
        self.stats.recovered += u64::from(wait.recovered);
        emit(wait.batch, wait.arrival);
    }

    fn hold(&self) -> u64 {
        if self.v3 {
            (2 * u64::from(self.stats.jitter_us)).min(15_000)
        } else {
            0
        }
    }

    pub fn deadline(&self) -> Option<u64> {
        self.queued
            .iter()
            .map(|w| {
                w.arrival.saturating_add(if w.batch.epoch > self.epoch {
                    50_000
                } else {
                    self.hold()
                })
            })
            .min()
    }

    pub fn drain(&mut self, now: u64, mut emit: impl FnMut(Batch, u64)) {
        self.queued.retain(|w| {
            w.batch.epoch == self.epoch
                || (w.batch.epoch > self.epoch && now.saturating_sub(w.arrival) < 50_000)
        });
        while let Some((index, wait)) = self
            .queued
            .iter()
            .enumerate()
            .filter(|(_, w)| w.batch.epoch == self.epoch)
            .min_by_key(|(_, w)| w.batch.seq.wrapping_sub(self.next))
        {
            let gap = wait.batch.seq.wrapping_sub(self.next);
            if gap > 0x7fff_ffff {
                self.queued.swap_remove(index);
                continue;
            }
            if gap > 0
                && wait.batch.epoch == self.delivered_epoch
                && self.queued.len() < 16
                && !self.queued.iter().any(|w| {
                    w.batch.epoch == self.epoch && now.saturating_sub(w.arrival) >= self.hold()
                })
            {
                break;
            }
            let wait = self.queued.swap_remove(index);
            self.next = wait.batch.seq.wrapping_add(1);
            self.seen = self.seen.checked_shl(gap + 1).unwrap_or(0) | 1;
            self.deliver(wait, &mut emit);
        }
    }
}
