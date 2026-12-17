use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use dangofbt_domain::{ActiveStatus, Bone, MonoTime, TrackerIdentity, TrackerKey, TrackerStatus};
use dangofbt_state::{
    DevicesConfig, IMU_TYPE_BMI160, TrackerRegistry, TrackerSummary, TrackerWarmupState,
};

use super::OK;
use crate::{
    ConnectionEventReason, ConnectionEventSnapshot, ConnectionHealthSnapshot,
    MAX_CONNECTION_EVENTS, TrackerConnectionHealth,
};

const PACKET_LOSS_WINDOW: Duration = Duration::from_secs(5);
const MAX_PACKET_LOSS_SAMPLES: usize = 512;
const TEMP_HISTORY_LEN: usize = 24;
const TEMP_SAMPLE_MIN_INTERVAL: Duration = Duration::from_secs(10);
const WARMUP_STARTUP_HOLD: Duration = Duration::from_secs(25);
const WARMUP_COLD_START_BMI160_C: f32 = 15.0;
const WARMUP_STABLE_WINDOW: Duration = Duration::from_secs(180);
const WARMUP_MIN_SPAN: Duration = Duration::from_secs(120);
const WARMUP_STALE_AFTER: Duration = Duration::from_secs(60);
const WARMUP_MAX_SPREAD_C: f32 = 0.5;
pub(super) const WARMUP_EVAL_INTERVAL: Duration = Duration::from_secs(1);
const FREEZE_SILENCE_THRESHOLD: Duration = Duration::from_secs(2);
const DRIFT_MIN_INTERVAL: Duration = Duration::from_secs(60);
const DRIFT_MAX_INTERVAL: Duration = Duration::from_secs(900);
const DRIFT_EMA_ALPHA: f32 = 0.3;
const DRIFT_SLIP_FACTOR: f32 = 4.0;
const DRIFT_SLIP_MIN_ABS_DEG_PER_MIN: f32 = 5.0;
const DRIFT_MAX_CONSECUTIVE_SLIPS: u8 = 2;
const DRIFT_HISTORY_LEN: usize = 6;

// Only torso and leg chains can stay routed via sibling fallback; arms/elbows hand back to game IK.
pub(super) const FALLBACK_GROUPS: [&[Bone]; 3] = [
    &[
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
    ],
    &[Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
    &[Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
];

pub(super) fn fallback_group_index(bone: Bone) -> Option<usize> {
    FALLBACK_GROUPS
        .iter()
        .position(|group| group.contains(&bone))
}

#[derive(Debug, Clone, Copy, Default, bincode::Encode, bincode::Decode)]
pub(super) struct DriftEstimator {
    last_reset_at: Option<MonoTime>,
    ema_deg_per_min: Option<f32>,
    consecutive_slips: u8,
    samples: [f32; DRIFT_HISTORY_LEN],
    sample_count: u8,
    sample_cursor: u8,
}

impl DriftEstimator {
    pub(super) fn on_disconnect(&mut self) {
        self.last_reset_at = None;
        self.consecutive_slips = 0;
    }

    pub(super) fn record(&mut self, at: MonoTime, raw_delta_deg: f32) -> bool {
        let prev = self.last_reset_at.replace(at);
        let Some(prev) = prev else {
            return false;
        };
        let Some(elapsed) = at.checked_since(prev) else {
            return false;
        };
        if elapsed < DRIFT_MIN_INTERVAL || elapsed > DRIFT_MAX_INTERVAL {
            return false;
        }
        let sample_rate = raw_delta_deg / (elapsed.as_secs_f32() / 60.0);
        if !sample_rate.is_finite() || sample_rate < 0.0 {
            return false;
        }
        if let Some(ema) = self.ema_deg_per_min {
            let looks_like_slip = sample_rate - ema > DRIFT_SLIP_MIN_ABS_DEG_PER_MIN
                && sample_rate > ema * DRIFT_SLIP_FACTOR;
            if looks_like_slip && self.consecutive_slips < DRIFT_MAX_CONSECUTIVE_SLIPS {
                self.consecutive_slips += 1;
                return false;
            }
            self.ema_deg_per_min = Some(if looks_like_slip {
                sample_rate
            } else {
                ema + (sample_rate - ema) * DRIFT_EMA_ALPHA
            });
        } else {
            self.ema_deg_per_min = Some(sample_rate);
        }
        self.consecutive_slips = 0;
        self.samples[self.sample_cursor as usize] = sample_rate;
        self.sample_cursor = (self.sample_cursor + 1) % (DRIFT_HISTORY_LEN as u8);
        if (self.sample_count as usize) < DRIFT_HISTORY_LEN {
            self.sample_count += 1;
        }
        true
    }

    pub(super) fn rate_deg_per_min(&self) -> Option<f32> {
        self.ema_deg_per_min
    }

    pub(super) fn stability_deg_per_min(&self) -> Option<f32> {
        let n = self.sample_count as usize;
        if n < 2 {
            return None;
        }
        let slice = &self.samples[..n];
        let mean = slice.iter().copied().sum::<f32>() / (n as f32);
        let variance = slice
            .iter()
            .map(|&s| {
                let d = s - mean;
                d * d
            })
            .sum::<f32>()
            / (n as f32);
        Some(variance.sqrt())
    }
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct ConnectionEventRecord {
    seq: u64,
    at: MonoTime,
    key: TrackerKey,
    reason: ConnectionEventReason,
}

/// Un-deadbanded radio signal and cumulative packet-loss counters for one radio tracker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerRadioSnapshot {
    pub key: TrackerKey,
    pub connected: bool,
    pub rssi_dbm: Option<i8>,
    /// Rolling 5-second packet loss as a percentage (`0.0..=100.0`).
    pub loss_pct: Option<f32>,
    pub total_packets_received: u64,
    pub total_packets_lost: u64,
}

#[derive(Debug, Clone, Copy, Default, bincode::Encode, bincode::Decode)]
struct TrackerConnectionState {
    last_rotation_at: Option<MonoTime>,
    is_frozen: bool,
    was_down: bool,
    drop_count: u32,
    eligible: bool,
    radio_connected: bool,
    raw_rssi_dbm: Option<i8>,
    loss_pct: Option<f32>,
    total_packets_received: u64,
    total_packets_lost: u64,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct ConnectionHealthTracker {
    events: [Option<ConnectionEventRecord>; MAX_CONNECTION_EVENTS],
    head: usize,
    len: usize,
    next_seq: u64,
    pub(super) revision: u64,
    session_started_at: MonoTime,
    trackers: BTreeMap<TrackerKey, TrackerConnectionState>,
}

impl Default for ConnectionHealthTracker {
    fn default() -> Self {
        Self {
            events: [None; MAX_CONNECTION_EVENTS],
            head: 0,
            len: 0,
            next_seq: 1,
            revision: 0,
            session_started_at: MonoTime::ZERO,
            trackers: BTreeMap::new(),
        }
    }
}

impl ConnectionHealthTracker {
    pub(super) fn register(&mut self, key: TrackerKey, eligible: bool) {
        let entry = self.trackers.entry(key).or_default();
        entry.eligible = eligible;
        entry.last_rotation_at = None;
        entry.is_frozen = false;
        entry.radio_connected = false;
        entry.raw_rssi_dbm = None;
        entry.loss_pct = None;
        entry.total_packets_received = 0;
        entry.total_packets_lost = 0;
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn remove(&mut self, key: TrackerKey) {
        if self.trackers.remove(&key).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    fn push_event(&mut self, at: MonoTime, key: TrackerKey, reason: ConnectionEventReason) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let idx = (self.head + self.len) % MAX_CONNECTION_EVENTS;
        self.events[idx] = Some(ConnectionEventRecord {
            seq,
            at,
            key,
            reason,
        });
        if self.len < MAX_CONNECTION_EVENTS {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % MAX_CONNECTION_EVENTS;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn note_rotation(&mut self, at: MonoTime, key: TrackerKey) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        state.last_rotation_at = Some(at);
        if state.is_frozen {
            state.is_frozen = false;
            state.was_down = false;
            if state.eligible {
                self.push_event(at, key, ConnectionEventReason::Reconnected);
            } else {
                self.revision = self.revision.wrapping_add(1);
            }
        }
    }

    pub(super) fn on_status(&mut self, at: MonoTime, key: TrackerKey, status: TrackerStatus) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        if !state.eligible {
            return;
        }
        state.radio_connected = matches!(
            status,
            TrackerStatus::Active(ActiveStatus::Ok)
                | TrackerStatus::Busy
                | TrackerStatus::Error
                | TrackerStatus::Occluded
        );
        let down_reason = match status {
            TrackerStatus::Disconnected => Some(ConnectionEventReason::Disconnected),
            TrackerStatus::Active(ActiveStatus::TimedOut) => Some(ConnectionEventReason::TimedOut),
            TrackerStatus::Error => Some(ConnectionEventReason::Error),
            TrackerStatus::Occluded => Some(ConnectionEventReason::Occluded),
            _ => None,
        };
        if let Some(reason) = down_reason {
            state.is_frozen = false;
            state.last_rotation_at = None;
            if !state.was_down {
                state.was_down = true;
                state.drop_count = state.drop_count.saturating_add(1);
                self.push_event(at, key, reason);
            }
        } else if status == TrackerStatus::Active(ActiveStatus::Sleeping) {
            // HID WOM sleep intentionally stops RF transmission; never treat as frozen or dropped.
            let was_frozen = state.is_frozen;
            state.is_frozen = false;
            state.was_down = false;
            state.last_rotation_at = None;
            if was_frozen {
                self.revision = self.revision.wrapping_add(1);
            }
        } else if status == OK && state.was_down && !state.is_frozen {
            state.was_down = false;
            self.push_event(at, key, ConnectionEventReason::Reconnected);
        }
    }

    pub(super) fn check_freeze(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        status: TrackerStatus,
        wom_armed: bool,
    ) {
        let Some(state) = self.trackers.get_mut(&key) else {
            return;
        };
        if !state.eligible || state.is_frozen || status != OK || wom_armed {
            return;
        }
        let Some(last) = state.last_rotation_at else {
            return;
        };
        if at
            .checked_since(last)
            .is_some_and(|dt| dt >= FREEZE_SILENCE_THRESHOLD)
        {
            state.is_frozen = true;
            if !state.was_down {
                state.was_down = true;
                state.drop_count = state.drop_count.saturating_add(1);
            }
            self.push_event(at, key, ConnectionEventReason::Frozen);
        }
    }

    pub(super) fn clear(&mut self, at: MonoTime) {
        self.events = [None; MAX_CONNECTION_EVENTS];
        self.head = 0;
        self.len = 0;
        self.session_started_at = at;
        for state in self.trackers.values_mut() {
            state.drop_count = 0;
            state.was_down = state.is_frozen;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn snapshot(
        &self,
        trackers: &TrackerRegistry,
        devices: &DevicesConfig,
    ) -> ConnectionHealthSnapshot {
        let tracker_health = self
            .trackers
            .iter()
            .filter(|(_, state)| state.eligible)
            .map(|(&key, state)| TrackerConnectionHealth {
                key,
                is_frozen: state.is_frozen,
                drop_count: state.drop_count,
            })
            .collect();
        let mut events = Vec::with_capacity(self.len);
        for offset in 0..self.len {
            let idx = (self.head + offset) % MAX_CONNECTION_EVENTS;
            if let Some(record) = self.events[idx] {
                let tracker_name = trackers.get(record.key).map_or_else(
                    || format!("Tracker #{}", record.key.slot + 1).into_boxed_str(),
                    |row| tracker_display_name(row, devices),
                );
                events.push(ConnectionEventSnapshot {
                    seq: record.seq,
                    at: record.at,
                    key: record.key,
                    tracker_name,
                    reason: record.reason,
                });
            }
        }
        ConnectionHealthSnapshot {
            revision: self.revision,
            session_started_at: self.session_started_at,
            tracker_health,
            events: events.into_boxed_slice(),
        }
    }

    pub(super) fn record_rssi(&mut self, key: TrackerKey, rssi_dbm: i8) {
        if let Some(state) = self.trackers.get_mut(&key)
            && state.eligible
        {
            state.raw_rssi_dbm = Some(rssi_dbm);
        }
    }

    pub(super) fn record_packet_loss(
        &mut self,
        key: TrackerKey,
        loss_fraction: Option<f32>,
        total_received: u32,
        total_lost: u32,
    ) {
        if let Some(state) = self.trackers.get_mut(&key)
            && state.eligible
        {
            state.loss_pct = loss_fraction
                .filter(|v| v.is_finite())
                .map(|f| (f * 100.0).clamp(0.0, 100.0));
            state.total_packets_received = u64::from(total_received);
            state.total_packets_lost = u64::from(total_lost);
        }
    }

    pub(super) fn radio_snapshots(&self) -> Vec<TrackerRadioSnapshot> {
        self.trackers
            .iter()
            .filter(|(_, state)| state.eligible)
            .map(|(&key, state)| TrackerRadioSnapshot {
                key,
                connected: state.radio_connected,
                rssi_dbm: state
                    .radio_connected
                    .then_some(state.raw_rssi_dbm)
                    .flatten(),
                loss_pct: state.radio_connected.then_some(state.loss_pct).flatten(),
                total_packets_received: state.total_packets_received,
                total_packets_lost: state.total_packets_lost,
            })
            .collect()
    }
}

impl super::World {
    pub(super) fn validate_recording_telemetry(&self) -> Result<(), &'static str> {
        let history = &self.telemetry.connection_health;
        if history.head >= MAX_CONNECTION_EVENTS
            || history.len > MAX_CONNECTION_EVENTS
            || self
                .inputs
                .values()
                .any(|input| input.temp_history.head >= TEMP_HISTORY_LEN)
            || self.telemetry.drift_estimators.values().any(|d| {
                d.sample_cursor as usize >= DRIFT_HISTORY_LEN
                    || d.sample_count as usize > DRIFT_HISTORY_LEN
            })
        {
            return Err("invalid tracker history cursor");
        }
        Ok(())
    }

    /// Returns un-deadbanded radio telemetry snapshots for all eligible radio trackers.
    #[must_use]
    pub(crate) fn tracker_radio_snapshots(&self) -> Vec<TrackerRadioSnapshot> {
        self.telemetry.connection_health.radio_snapshots()
    }
}

fn tracker_display_name(row: &TrackerSummary, devices: &DevicesConfig) -> Box<str> {
    if let TrackerIdentity::Persistent(id) = &row.identity
        && let Some(custom) = devices
            .tracker(id)
            .and_then(|cfg| cfg.custom_name.as_deref())
            .filter(|name| !name.trim().is_empty())
    {
        return custom.into();
    }
    match &row.identity {
        TrackerIdentity::Ephemeral { name, .. } => name.clone(),
        TrackerIdentity::Persistent(id) => match id {
            dangofbt_domain::HardwareTrackerId::Driver { hardware_id } => row
                .hardware
                .as_deref()
                .and_then(|meta| meta.model.as_deref())
                .filter(|m| !m.trim().is_empty())
                .unwrap_or(hardware_id.as_ref())
                .into(),
            _ => format!("Tracker #{}", row.key.slot + 1).into_boxed_str(),
        },
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct TempWarmupHistory {
    samples: [Option<(MonoTime, f32)>; TEMP_HISTORY_LEN],
    head: usize,
    last_recorded: Option<MonoTime>,
    latest_genuine: Option<(MonoTime, f32)>,
}

impl TempWarmupHistory {
    pub(super) fn clear(&mut self) {
        self.samples = [None; TEMP_HISTORY_LEN];
        self.head = 0;
        self.last_recorded = None;
        self.latest_genuine = None;
    }

    pub(super) fn record(&mut self, at: MonoTime, temp_c: f32) {
        if !temp_c.is_finite() {
            return;
        }
        // Break any pre-gap stability history when genuine readings resume after a stale pause.
        if self.last_recorded.is_some_and(|last| {
            at.checked_since(last)
                .is_some_and(|dt| dt > WARMUP_STALE_AFTER)
        }) {
            self.samples = [None; TEMP_HISTORY_LEN];
            self.head = 0;
        }
        // Keep every genuine reading for immediate threshold & freshness checks (before 10 s decimation).
        self.latest_genuine = Some((at, temp_c));
        if let Some(last) = self.last_recorded
            && at
                .checked_since(last)
                .is_none_or(|dt| dt < TEMP_SAMPLE_MIN_INTERVAL)
        {
            return;
        }
        self.samples[self.head] = Some((at, temp_c));
        self.head = (self.head + 1) % TEMP_HISTORY_LEN;
        self.last_recorded = Some(at);
    }

    pub(super) fn evaluate(
        &self,
        now: MonoTime,
        first_seen: MonoTime,
        present: bool,
        reliable_reference: bool,
        imu_type: Option<u16>,
    ) -> TrackerWarmupState {
        if !present || reliable_reference {
            return TrackerWarmupState::Unknown;
        }
        let latest_temp = self.latest_genuine.filter(|&(sample_at, _)| {
            now.checked_since(sample_at)
                .is_some_and(|age| age <= WARMUP_STALE_AFTER)
        });
        let mut min_t = f32::INFINITY;
        let mut max_t = f32::NEG_INFINITY;
        let mut oldest_in_window: Option<MonoTime> = None;
        let mut newest_in_window: Option<MonoTime> = None;

        for (sample_at, temp_c) in self.samples.iter().flatten().copied() {
            if let Some(age) = now.checked_since(sample_at)
                && age <= WARMUP_STABLE_WINDOW
            {
                min_t = min_t.min(temp_c);
                max_t = max_t.max(temp_c);
                oldest_in_window = Some(oldest_in_window.map_or(sample_at, |o| o.min(sample_at)));
                newest_in_window = Some(newest_in_window.map_or(sample_at, |n| n.max(sample_at)));
            }
        }

        if imu_type == Some(IMU_TYPE_BMI160)
            && latest_temp.is_some_and(|(_, t)| t < WARMUP_COLD_START_BMI160_C)
        {
            return TrackerWarmupState::ColdStart;
        }

        if let Some(elapsed) = now.checked_since(first_seen)
            && elapsed < WARMUP_STARTUP_HOLD
        {
            let rem = WARMUP_STARTUP_HOLD
                .saturating_sub(elapsed)
                .as_secs()
                .clamp(1, 25);
            return TrackerWarmupState::StartupHold {
                remaining_secs: rem as u8,
            };
        }

        if latest_temp.is_none() {
            return TrackerWarmupState::Unknown;
        }

        if let (Some(oldest), Some(newest)) = (oldest_in_window, newest_in_window)
            && newest
                .checked_since(oldest)
                .is_some_and(|span| span >= WARMUP_MIN_SPAN)
            && (max_t - min_t) < WARMUP_MAX_SPREAD_C
        {
            return TrackerWarmupState::Stable;
        }

        let elapsed_mins = now
            .checked_since(first_seen)
            .map_or(0, |d| u16::try_from(d.as_secs() / 60).unwrap_or(u16::MAX));
        TrackerWarmupState::WarmingUp { elapsed_mins }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct PacketRate {
    pub(super) since: MonoTime,
    pub(super) count: u32,
}

impl PacketRate {
    pub(super) fn sample(&mut self, at: MonoTime, count_sample: bool) -> Option<u16> {
        self.count += u32::from(count_sample);
        let dt = at.checked_since(self.since)?;
        if dt < Duration::from_secs(1) {
            return None;
        }
        let rate = (self.count as f64 / dt.as_secs_f64()).round() as u16;
        self.since = at;
        self.count = 0;
        Some(rate)
    }
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct PacketLossSample {
    at: MonoTime,
    received: u32,
    lost: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PacketLossSnapshot {
    pub(super) window_received: u32,
    pub(super) window_lost: u32,
    pub(super) total_received: u32,
    pub(super) total_lost: u32,
    pub(super) fraction: Option<f32>,
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct PacketLossHistory {
    samples: VecDeque<PacketLossSample>,
    cumulative_received: u32,
    cumulative_lost: u32,
}

impl PacketLossHistory {
    pub(super) fn record(&mut self, at: MonoTime, received: u32, lost: u32) -> PacketLossSnapshot {
        self.cumulative_received = self.cumulative_received.saturating_add(received);
        self.cumulative_lost = self.cumulative_lost.saturating_add(lost);
        self.samples
            .push_back(PacketLossSample { at, received, lost });
        while self.samples.len() > 1 {
            let expired = self
                .samples
                .front()
                .and_then(|oldest| at.checked_since(oldest.at))
                .is_some_and(|age| age >= PACKET_LOSS_WINDOW);
            if expired || self.samples.len() > MAX_PACKET_LOSS_SAMPLES {
                self.samples.pop_front();
            } else {
                break;
            }
        }
        let mut window_received = 0u32;
        let mut window_lost = 0u32;
        for sample in &self.samples {
            window_received = window_received.saturating_add(sample.received);
            window_lost = window_lost.saturating_add(sample.lost);
        }
        let total = f64::from(window_received) + f64::from(window_lost);
        let fraction = (total != 0.0).then(|| (f64::from(window_lost) / total) as f32);
        PacketLossSnapshot {
            window_received,
            window_lost,
            total_received: self.cumulative_received,
            total_lost: self.cumulative_lost,
            fraction,
        }
    }
}
