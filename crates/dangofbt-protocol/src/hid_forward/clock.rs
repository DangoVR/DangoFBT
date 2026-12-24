//! Maps a relay's monotonic microseconds into the host ingress clock.
use super::Datagram;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
struct Sample {
    rtt: u64,
    relay: u64,
    offset: i128,
}

/// Four-timestamp min-RTT filter. No wall clock or network dependency.
#[derive(Default, Debug)]
pub struct ClockSync {
    samples: VecDeque<Sample>,
    outstanding: VecDeque<(u32, u64)>,
    next_us: u64,
    probes: u32,
    fast: u8,
    drift_ppm: i64,
    anchor: Option<Sample>,
    steps: u8,
}

impl ClockSync {
    /// Invalidate timing on address migration. Probe numbers are never reset.
    pub fn reset(&mut self) {
        *self = Self {
            probes: self.probes,
            ..Self::default()
        };
    }

    pub fn next_probe(&self) -> u64 {
        self.next_us
    }

    pub fn probe(&mut self, now: u64) -> Option<Datagram> {
        if now < self.next_us {
            return None;
        }
        self.probes = self.probes.wrapping_add(1);
        self.fast = self.fast.saturating_add(1);
        self.next_us = now.saturating_add(if self.fast < 5 { 100_000 } else { 500_000 });
        if self.outstanding.len() == 16 {
            self.outstanding.pop_front();
        }
        self.outstanding.push_back((self.probes, now));
        Some(Datagram::Ping {
            id: self.probes,
            t1: now,
        })
    }

    /// Only accept one reply to an actual probe. Subtract the peer's processing delay.
    pub fn observe(&mut self, id: u32, t1: u64, t2: u64, t3: u64, t4: u64) {
        let Some(index) = self.outstanding.iter().position(|entry| *entry == (id, t1)) else {
            return;
        };
        self.outstanding.remove(index);
        let Some(rtt) = t4
            .checked_sub(t1)
            .and_then(|total| total.checked_sub(t3.checked_sub(t2)?))
        else {
            return;
        };
        if rtt > 5_000_000 {
            return;
        }
        let current = Sample {
            rtt,
            relay: u64::midpoint(t2, t3),
            offset: ((i128::from(t1) - i128::from(t2)) + (i128::from(t4) - i128::from(t3))) / 2,
        };
        if let Some(best) = self.best() {
            // A single high RTT can be queuing. A new lower minimum is conclusive
            // and replaces the drift anchor without dropping a converged clock.
            if rtt.abs_diff(best.rtt) > 30_000 {
                if rtt < best.rtt {
                    self.anchor = None;
                    self.drift_ppm = 0;
                    self.steps = 0;
                    self.fast = 0;
                    self.next_us = t4;
                } else {
                    self.steps += 1;
                    if self.steps >= 2 {
                        self.reset();
                        self.next_us = t4;
                    }
                }
            } else {
                self.steps = 0;
            }
        }
        if self.samples.len() == 16 {
            self.samples.pop_front();
        }
        self.samples.push_back(current);
        let best = self.best().expect("just inserted one sample");
        if let Some(prev) = self.anchor {
            if best.relay > prev.relay.saturating_add(1_000_000) {
                let ppm = ((best.offset - prev.offset) * 1_000_000
                    / i128::from(best.relay - prev.relay))
                .clamp(-500, 500) as i64;
                self.drift_ppm = (7 * self.drift_ppm + ppm) / 8;
                self.anchor = Some(best);
            }
        } else {
            self.anchor = Some(best);
        }
    }

    fn best(&self) -> Option<Sample> {
        self.samples
            .iter()
            .rev()
            .min_by_key(|sample| sample.rtt)
            .copied()
    }

    pub fn rtt_us(&self) -> Option<u64> {
        self.best().map(|sample| sample.rtt)
    }

    /// Signed mapping, before clamping, so a stale packet cannot masquerade as fresh.
    fn mapped(&self, relay: u64) -> Option<i128> {
        if self.samples.len() < 3 {
            return None;
        }
        let best = self.best()?;
        let delta = i128::from(relay) - i128::from(best.relay);
        Some(i128::from(relay) + best.offset + delta * i128::from(self.drift_ppm) / 1_000_000)
    }

    /// Returns the pose timestamp, or `None` while the clock is converging.
    pub fn pose_us(&self, relay: u64, arrival: u64) -> Option<u64> {
        self.mapped(relay)
            .map(|t| t.clamp(0, i128::from(arrival)) as u64)
    }

    pub fn stale(&self, relay: u64, arrival: u64) -> bool {
        self.mapped(relay)
            .is_some_and(|t| i128::from(arrival) - t > 200_000)
    }
}
