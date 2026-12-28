use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use dangofbt_domain::{
    Bone, MonoTime, Rotation, SensorSpace, TrackerKey, TrackingSpace, TransportOrigin,
};
use dangofbt_state::{TrackerActionConfig, TrackerActionEntry};

// Upstream-aligned peak-to-peak linear acceleration magnitude threshold (m/s^2).
const NEEDED_ACCEL_DELTA: f32 = 6.0;
// Slightly lower threshold in tap-to-assign setup mode so hand-held/tabletop trackers
// do not require hard strikes while preserving desk-slam rejection.
const SETUP_NEEDED_ACCEL_DELTA: f32 = 4.5;
// Linear acceleration threshold (m/s^2) for body-motion gating and post-tap settling.
const ALLOWED_BODY_ACCEL: f32 = 2.5;
const ALLOWED_BODY_ACCEL_SQ: f32 = ALLOWED_BODY_ACCEL * ALLOWED_BODY_ACCEL;
const ACCEL_WINDOW: Duration = Duration::from_millis(60);
// Quiet baseline memory covers SlimeNRF's 500 ms idle heartbeat interval so the first tap
// after stillness still has a valid low-acceleration reference.
const QUIET_BASELINE_TTL: Duration = Duration::from_millis(750);
// Maximum interval for an isolated peak (no prior baseline) to settle back below body accel.
const PENDING_PEAK_WINDOW: Duration = Duration::from_millis(80);
const TAP_WINDOW_PER_TAP: Duration = Duration::from_millis(350);
const SETUP_TAP_WINDOW_PER_TAP: Duration = Duration::from_millis(450);
// In setup mode, another tracker only vetoes a tap when its shock is at least half the
// candidate's magnitude (rejects shared desk slams, allows minor tabletop sympathy vibration).
const SETUP_SYMPATHY_RATIO: f32 = 0.5;
// Retroactive cancellation window so two trackers in the same USB HID report cannot depend on
// packet arrival order when a shared shock hits both simultaneously.
const SIMULTANEOUS_VETO_WINDOW: Duration = Duration::from_millis(40);
const BODY_ACCEL_STALE: Duration = Duration::from_millis(150);
// Grace period after assigning a tracker or exiting tap-to-assign setup mode.
const ASSIGN_COOLDOWN: Duration = Duration::from_millis(1000);
// Orientation stability / handling guards to suppress false resets while adjusting straps
// or putting on / taking off trackers (exempted in tap-to-assign setup mode).
const HANDLING_ROTATION_WINDOW: Duration = Duration::from_millis(150);
const HANDLING_COOLDOWN: Duration = Duration::from_millis(250);
const MAX_HANDLING_ANGLE_RAD: f32 = 25.0_f32.to_radians();
const MAX_SEQUENCE_ROTATION_RAD: f32 = 25.0_f32.to_radians();

const FALSE_POSITIVE_BONES: [Bone; 11] = [
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
    Bone::LeftUpperLeg,
    Bone::RightUpperLeg,
    Bone::LeftLowerLeg,
    Bone::RightLowerLeg,
    Bone::LeftFoot,
    Bone::RightFoot,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub(super) enum TapResetKind {
    Yaw,
    Full,
    Mounting,
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct PendingReset {
    due: MonoTime,
    kind: TapResetKind,
    source_key: Option<TrackerKey>,
    tap_mag: f32,
    triggered_at: MonoTime,
}

#[derive(Debug, Clone, Copy)]
enum TriggerSource {
    Tap(f32),
    Button,
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct PendingSetupTap {
    key: TrackerKey,
    mag: f32,
    at: MonoTime,
    due: MonoTime,
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct PendingPeak {
    mag: f32,
    at: MonoTime,
    rotation: Option<Rotation<SensorSpace, TrackingSpace>>,
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
struct PerTrackerTap {
    accel_window: VecDeque<(f32, MonoTime)>,
    tap_times: VecDeque<(MonoTime, f32)>,
    wait_for_low_accel: bool,
    saw_low_after_tap: bool,
    last_high_at: Option<MonoTime>,
    last_quiet: Option<(f32, MonoTime)>,
    pending_peak: Option<PendingPeak>,
    rotation_window: VecDeque<(Rotation<SensorSpace, TrackingSpace>, MonoTime)>,
    handling_until: Option<MonoTime>,
    sequence_anchor_rot: Option<Rotation<SensorSpace, TrackingSpace>>,
}

impl PerTrackerTap {
    fn reset_active_sequence(&mut self) {
        self.accel_window.clear();
        self.tap_times.clear();
        self.wait_for_low_accel = false;
        self.saw_low_after_tap = false;
        self.last_high_at = None;
        self.pending_peak = None;
        self.sequence_anchor_rot = None;
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct TapContext {
    pub(super) key: TrackerKey,
    pub(super) origin: TransportOrigin,
    pub(super) bone: Option<Bone>,
    pub(super) active_bones: u64,
    pub(super) rotation: Option<Rotation<SensorSpace, TrackingSpace>>,
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct TapDetector {
    setup_mode: bool,
    setup_seq: u64,
    last_setup_tap: Option<(u64, TrackerKey)>,
    pending_setup_tap: Option<PendingSetupTap>,
    trackers: BTreeMap<TrackerKey, PerTrackerTap>,
    over_threshold: BTreeMap<TrackerKey, (f32, MonoTime)>,
    pending_reset: Option<PendingReset>,
    normal_cooldown_until: Option<MonoTime>,
}

impl TapDetector {
    pub(super) fn set_setup_mode(&mut self, enabled: bool, at: MonoTime) {
        if self.setup_mode == enabled {
            return;
        }
        self.setup_mode = enabled;
        self.trackers.clear();
        self.over_threshold.clear();
        self.pending_setup_tap = None;
        if enabled {
            self.pending_reset = None;
            self.normal_cooldown_until = None;
        } else {
            self.normal_cooldown_until = Some(MonoTime::from_elapsed(
                at.as_duration().saturating_add(ASSIGN_COOLDOWN),
            ));
        }
    }

    pub(super) fn last_setup_tap(&self) -> Option<(u64, TrackerKey)> {
        self.last_setup_tap
    }

    pub(super) fn advance(&mut self, at: MonoTime) {
        if let Some(pending) = self.pending_setup_tap
            && at >= pending.due
        {
            self.pending_setup_tap = None;
            self.setup_seq = self.setup_seq.saturating_add(1);
            self.last_setup_tap = Some((self.setup_seq, pending.key));
        }
    }

    pub(super) fn remove_tracker(&mut self, key: TrackerKey) {
        self.trackers.remove(&key);
        self.over_threshold.remove(&key);
        if self.pending_setup_tap.is_some_and(|p| p.key == key) {
            self.pending_setup_tap = None;
        }
        if self
            .pending_reset
            .is_some_and(|r| r.source_key == Some(key))
        {
            self.pending_reset = None;
        }
    }

    pub(super) fn on_tracker_assigned(&mut self, key: TrackerKey, at: MonoTime) {
        self.over_threshold.remove(&key);
        if self.pending_setup_tap.is_some_and(|p| p.key == key) {
            self.pending_setup_tap = None;
        }
        if self.setup_mode {
            self.trackers.remove(&key);
            return;
        }
        let state = self.trackers.entry(key).or_default();
        state.reset_active_sequence();
        state.last_quiet = None;
        state.handling_until = Some(MonoTime::from_elapsed(
            at.as_duration().saturating_add(ASSIGN_COOLDOWN),
        ));
    }

    pub(super) fn clear_runtime_state(&mut self) {
        self.trackers.clear();
        self.over_threshold.clear();
        self.pending_setup_tap = None;
    }

    fn is_vetoed(&self, key: TrackerKey, candidate_mag: f32, config: TrackerActionConfig) -> bool {
        let others_over = if self.setup_mode {
            let veto_mag = candidate_mag * SETUP_SYMPATHY_RATIO;
            self.over_threshold
                .iter()
                .filter(|&(&other_key, &(other_mag, _))| other_key != key && other_mag >= veto_mag)
                .count()
        } else {
            self.over_threshold
                .keys()
                .filter(|&&other_key| other_key != key)
                .count()
        };
        others_over >= config.taps_trackers_over_threshold
    }

    /// Evaluates one linear-acceleration sample against tap detection and false-positive rules.
    pub(super) fn on_accel(
        &mut self,
        ctx: TapContext,
        at: MonoTime,
        accel: [f32; 3],
        config: TrackerActionConfig,
    ) {
        let TapContext {
            key,
            origin,
            bone,
            active_bones,
            rotation,
        } = ctx;
        if origin.policy().is_external_output() {
            return;
        }
        self.advance(at);
        self.over_threshold
            .retain(|_, &mut (_, ts)| at.checked_since(ts).is_none_or(|dt| dt <= BODY_ACCEL_STALE));
        let resolved = resolve_reset_bones(config, active_bones);
        let in_check_set = self.setup_mode
            || bone.is_some_and(|b| {
                FALSE_POSITIVE_BONES.contains(&b)
                    || b == resolved.yaw
                    || b == resolved.full
                    || b == resolved.mounting
            });
        if !in_check_set {
            self.over_threshold.remove(&key);
            return;
        }

        let len_sq = accel[0] * accel[0] + accel[1] * accel[1] + accel[2] * accel[2];
        let mag = len_sq.sqrt();
        if len_sq > ALLOWED_BODY_ACCEL_SQ {
            self.over_threshold.insert(key, (mag, at));
            // Cancel any tap, isolated peak, or deferred final trigger recorded on another
            // tracker within the same shock window so packet arrival order cannot change outcome.
            let setup_mode = self.setup_mode;
            let cancel_for = |over: &BTreeMap<TrackerKey, (f32, MonoTime)>,
                              other_key: TrackerKey,
                              tap_mag: f32| {
                if setup_mode {
                    let comparable = over
                        .iter()
                        .filter(|&(&k, &(other_mag, _))| {
                            k != other_key && other_mag >= tap_mag * SETUP_SYMPATHY_RATIO
                        })
                        .count();
                    comparable >= config.taps_trackers_over_threshold
                } else {
                    let others = over.keys().filter(|&&k| k != other_key).count();
                    others >= config.taps_trackers_over_threshold
                }
            };
            if let Some(pending) = self.pending_setup_tap
                && pending.key != key
                && at
                    .checked_since(pending.at)
                    .is_some_and(|dt| dt <= SIMULTANEOUS_VETO_WINDOW)
                && cancel_for(&self.over_threshold, pending.key, pending.mag)
            {
                self.pending_setup_tap = None;
                if let Some(other_state) = self.trackers.get_mut(&pending.key) {
                    other_state.wait_for_low_accel = true;
                    other_state.saw_low_after_tap = false;
                    other_state.last_high_at = Some(
                        other_state
                            .last_high_at
                            .map_or(pending.at, |prev| prev.max(pending.at)),
                    );
                }
            }
            if let Some(pending) = self.pending_reset
                && let Some(other_key) = pending.source_key
                && other_key != key
                && at
                    .checked_since(pending.triggered_at)
                    .is_some_and(|dt| dt <= SIMULTANEOUS_VETO_WINDOW)
                && cancel_for(&self.over_threshold, other_key, pending.tap_mag)
            {
                self.pending_reset = None;
                if let Some(other_state) = self.trackers.get_mut(&other_key) {
                    other_state.wait_for_low_accel = true;
                    other_state.saw_low_after_tap = false;
                    other_state.last_high_at = Some(
                        other_state
                            .last_high_at
                            .map_or(pending.triggered_at, |prev| prev.max(pending.triggered_at)),
                    );
                }
            }
            for (&other_key, other_state) in &mut self.trackers {
                if other_key == key {
                    continue;
                }
                let mut vetoed = false;
                while let Some(&(tap_at, tap_mag)) = other_state.tap_times.back() {
                    let simultaneous = at
                        .checked_since(tap_at)
                        .is_some_and(|dt| dt <= SIMULTANEOUS_VETO_WINDOW);
                    if simultaneous && cancel_for(&self.over_threshold, other_key, tap_mag) {
                        other_state.tap_times.pop_back();
                        vetoed = true;
                    } else {
                        break;
                    }
                }
                if other_state.tap_times.is_empty() {
                    other_state.sequence_anchor_rot = None;
                }
                if let Some(peak) = other_state.pending_peak
                    && at
                        .checked_since(peak.at)
                        .is_some_and(|dt| dt <= SIMULTANEOUS_VETO_WINDOW)
                    && cancel_for(&self.over_threshold, other_key, peak.mag)
                {
                    other_state.pending_peak = None;
                    vetoed = true;
                }
                if vetoed {
                    other_state.wait_for_low_accel = true;
                    other_state.saw_low_after_tap = false;
                }
            }
        } else {
            self.over_threshold.remove(&key);
        }

        let taps_needed = if self.setup_mode {
            Some(2_usize)
        } else {
            bone.and_then(|b| matching_action(b, resolved, config))
                .filter(|(_, entry)| entry.enabled && entry.method.allows_tap())
                .map(|(_, entry)| usize::from(entry.taps.max(2)))
        };
        let Some(taps_needed) = taps_needed else {
            return;
        };

        let body_accelerating = self.is_vetoed(key, mag, config);
        let peak_vetoed = self
            .trackers
            .get(&key)
            .and_then(|s| s.pending_peak)
            .is_some_and(|peak| self.is_vetoed(key, peak.mag, config));
        let state = self.trackers.entry(key).or_default();

        if !self.setup_mode
            && let Some(rot) = rotation
        {
            while state.rotation_window.front().is_some_and(|&(_, t)| {
                at.checked_since(t)
                    .is_some_and(|dt| dt > HANDLING_ROTATION_WINDOW)
            }) {
                state.rotation_window.pop_front();
            }
            let rapid_rotation = state
                .rotation_window
                .iter()
                .any(|&(prev_rot, _)| prev_rot.angle_between(rot) > MAX_HANDLING_ANGLE_RAD);
            state.rotation_window.push_back((rot, at));
            if rapid_rotation {
                state.handling_until = Some(MonoTime::from_elapsed(
                    at.as_duration().saturating_add(HANDLING_COOLDOWN),
                ));
                state.reset_active_sequence();
                state.last_quiet = None;
            } else if state
                .sequence_anchor_rot
                .is_some_and(|anchor| anchor.angle_between(rot) > MAX_SEQUENCE_ROTATION_RAD)
            {
                state.tap_times.clear();
                state.pending_peak = None;
                state.sequence_anchor_rot = None;
            }
        }
        let handling_active = !self.setup_mode
            && (state.handling_until.is_some_and(|until| at < until)
                || self.normal_cooldown_until.is_some_and(|until| at < until));
        if handling_active {
            state.reset_active_sequence();
            state.last_quiet = None;
            return;
        }

        let tap_window_per_tap = if self.setup_mode {
            SETUP_TAP_WINDOW_PER_TAP
        } else {
            TAP_WINDOW_PER_TAP
        };
        while let Some(&(first, _)) = state.tap_times.front() {
            let total_window = tap_window_per_tap * (state.tap_times.len() as u32);
            if at.checked_since(first).is_some_and(|dt| dt > total_window) {
                state.tap_times.pop_front();
            } else {
                break;
            }
        }
        if state.tap_times.is_empty() {
            state.sequence_anchor_rot = None;
        }

        if state.pending_peak.is_some_and(|peak| {
            at.checked_since(peak.at)
                .is_none_or(|dt| dt > PENDING_PEAK_WINDOW)
        }) {
            state.pending_peak = None;
        }

        // Rearm across a silent gap after an observed low recovery sample (past ACCEL_WINDOW),
        // or after a long silence exceeding an entire sequence window (dropped recovery packet).
        if state.wait_for_low_accel
            && let Some(high_at) = state.last_high_at
            && let Some(dt) = at.checked_since(high_at)
            && ((state.saw_low_after_tap && dt > ACCEL_WINDOW) || dt > tap_window_per_tap * 2)
        {
            state.wait_for_low_accel = false;
            state.saw_low_after_tap = false;
        }

        while state
            .accel_window
            .front()
            .is_some_and(|&(_, t)| at.checked_since(t).is_some_and(|dt| dt > ACCEL_WINDOW))
        {
            state.accel_window.pop_front();
        }
        let had_window_sample = !state.accel_window.is_empty();
        state.accel_window.push_back((mag, at));

        let mut max_a = 0.0_f32;
        let mut min_a = f32::INFINITY;
        for &(sample_mag, _) in &state.accel_window {
            max_a = max_a.max(sample_mag);
            min_a = min_a.min(sample_mag);
        }

        let quiet_baseline = state.last_quiet.and_then(|(q_mag, q_at)| {
            at.checked_since(q_at)
                .is_some_and(|dt| dt <= QUIET_BASELINE_TTL)
                .then_some(q_mag)
        });
        let has_baseline = had_window_sample || quiet_baseline.is_some();
        // Long-TTL quiet memory only bridges genuine sparse-HID silence gaps (`!had_window_sample`);
        // continuous motion uses the 60 ms short window so slow ramps cannot accumulate delta.
        let effective_min = if had_window_sample {
            min_a
        } else {
            quiet_baseline.map_or(min_a, |q_mag| min_a.min(q_mag))
        };
        let delta = mag - effective_min;
        let needed_delta = if self.setup_mode {
            SETUP_NEEDED_ACCEL_DELTA
        } else {
            NEEDED_ACCEL_DELTA
        };

        // Confirm an isolated first peak (no baseline within QUIET_BASELINE_TTL) once a
        // quiet recovery sample arrives within PENDING_PEAK_WINDOW without body-motion veto.
        if mag < ALLOWED_BODY_ACCEL
            && !state.wait_for_low_accel
            && !peak_vetoed
            && let Some(peak) = state.pending_peak
            && peak.mag - mag > needed_delta
        {
            state.pending_peak = None;
            if state.tap_times.is_empty() {
                state.sequence_anchor_rot = peak.rotation;
            }
            state.tap_times.push_back((peak.at, peak.mag));
            state.wait_for_low_accel = true;
            state.saw_low_after_tap = true;
            state.last_high_at = Some(state.last_high_at.map_or(peak.at, |prev| prev.max(peak.at)));
        } else if peak_vetoed {
            state.pending_peak = None;
        }

        if !body_accelerating && !state.wait_for_low_accel {
            if delta > needed_delta {
                if state.tap_times.is_empty() {
                    state.sequence_anchor_rot = rotation;
                }
                state.tap_times.push_back((at, mag));
                state.wait_for_low_accel = true;
                state.saw_low_after_tap = false;
                state.pending_peak = None;
            } else if let Some(prev) = state.pending_peak {
                if mag >= ALLOWED_BODY_ACCEL && mag > prev.mag {
                    state.pending_peak = Some(PendingPeak { mag, at, rotation });
                }
            } else if !has_baseline && mag > needed_delta {
                state.pending_peak = Some(PendingPeak { mag, at, rotation });
            }
        } else if body_accelerating && mag >= ALLOWED_BODY_ACCEL {
            // Require a low-accel recovery after a vetoed high-accel shock so its decaying tail
            // cannot re-trigger against a stale quiet baseline once the other tracker settles.
            state.wait_for_low_accel = true;
            state.saw_low_after_tap = false;
            if peak_vetoed {
                state.pending_peak = None;
            }
        }

        if mag < ALLOWED_BODY_ACCEL {
            state.last_quiet = Some((mag, at));
            if state.wait_for_low_accel {
                state.saw_low_after_tap = true;
            }
        } else {
            state.last_high_at = Some(at);
            state.saw_low_after_tap = false;
        }

        if max_a < ALLOWED_BODY_ACCEL {
            state.wait_for_low_accel = false;
            state.saw_low_after_tap = false;
        }

        if state.tap_times.len() >= taps_needed {
            let final_tap_mag = state.tap_times.back().map_or(mag, |&(_, m)| m);
            state.reset_active_sequence();
            state.last_quiet = None;
            self.trigger(
                key,
                at,
                bone,
                config,
                active_bones,
                TriggerSource::Tap(final_tap_mag),
            );
        }
    }

    /// Evaluates one hardware button press reported by a tracker.
    pub(super) fn on_button(
        &mut self,
        key: TrackerKey,
        at: MonoTime,
        bone: Option<Bone>,
        config: TrackerActionConfig,
        active_bones: u64,
    ) {
        self.trigger(key, at, bone, config, active_bones, TriggerSource::Button);
    }

    fn trigger(
        &mut self,
        key: TrackerKey,
        at: MonoTime,
        bone: Option<Bone>,
        config: TrackerActionConfig,
        active_bones: u64,
        source: TriggerSource,
    ) {
        if self.setup_mode {
            match source {
                TriggerSource::Tap(tap_mag) => {
                    self.pending_setup_tap = Some(PendingSetupTap {
                        key,
                        mag: tap_mag,
                        at,
                        due: MonoTime::from_elapsed(
                            at.as_duration().saturating_add(SIMULTANEOUS_VETO_WINDOW),
                        ),
                    });
                }
                TriggerSource::Button => {
                    self.pending_setup_tap = None;
                    self.setup_seq = self.setup_seq.saturating_add(1);
                    self.last_setup_tap = Some((self.setup_seq, key));
                }
            }
            return;
        }
        let Some(bone) = bone else {
            return;
        };
        let resolved = resolve_reset_bones(config, active_bones);
        let Some((kind, entry)) = matching_action(bone, resolved, config) else {
            return;
        };
        if !entry.enabled {
            return;
        }
        let allowed = match source {
            TriggerSource::Tap(_) => entry.method.allows_tap(),
            TriggerSource::Button => entry.method.allows_button(),
        };
        if !allowed {
            return;
        }
        let base_delay = Duration::from_secs_f32(entry.delay_secs.max(0.0));
        let (delay, source_key, tap_mag) = match source {
            TriggerSource::Tap(mag) => (base_delay.max(SIMULTANEOUS_VETO_WINDOW), Some(key), mag),
            TriggerSource::Button => (base_delay, None, 0.0),
        };
        self.pending_reset = Some(PendingReset {
            due: MonoTime::from_elapsed(at.as_duration().saturating_add(delay)),
            kind,
            source_key,
            tap_mag,
            triggered_at: at,
        });
    }

    pub(super) fn take_due_reset(&mut self, at: MonoTime) -> Option<TapResetKind> {
        self.advance(at);
        let pending = self.pending_reset?;
        if at >= pending.due {
            self.pending_reset = None;
            Some(pending.kind)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
struct ResolvedResetBones {
    yaw: Bone,
    full: Bone,
    mounting: Bone,
}

fn first_active(candidates: &[Option<Bone>], active_bones: u64, fallback: Bone) -> Bone {
    candidates
        .iter()
        .flatten()
        .copied()
        .find(|bone| (active_bones & (1 << bone.index())) != 0)
        .unwrap_or(fallback)
}

fn resolve_reset_bones(config: TrackerActionConfig, active_bones: u64) -> ResolvedResetBones {
    let yaw = first_active(
        &[
            config.yaw.body_part,
            Some(Bone::UpperChest),
            Some(Bone::LowerChest),
            Some(Bone::Hip),
            Some(Bone::UpperWaist),
            Some(Bone::LowerWaist),
        ],
        active_bones,
        Bone::UpperChest,
    );
    let full = first_active(
        &[
            config.full.body_part,
            Some(Bone::LeftUpperLeg),
            Some(Bone::LeftLowerLeg),
        ],
        active_bones,
        Bone::LeftUpperLeg,
    );
    let mounting = first_active(
        &[
            config.mounting.body_part,
            Some(Bone::RightUpperLeg),
            Some(Bone::RightLowerLeg),
        ],
        active_bones,
        Bone::RightUpperLeg,
    );
    ResolvedResetBones {
        yaw,
        full,
        mounting,
    }
}

fn matching_action(
    bone: Bone,
    resolved: ResolvedResetBones,
    config: TrackerActionConfig,
) -> Option<(TapResetKind, TrackerActionEntry)> {
    if bone == resolved.yaw && config.yaw.enabled {
        Some((TapResetKind::Yaw, config.yaw))
    } else if bone == resolved.full && config.full.enabled {
        Some((TapResetKind::Full, config.full))
    } else if bone == resolved.mounting && config.mounting.enabled {
        Some((TapResetKind::Mounting, config.mounting))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use dangofbt_state::TrackerActionMethod;

    use super::*;

    fn default_config() -> TrackerActionConfig {
        TrackerActionConfig {
            yaw: TrackerActionEntry {
                enabled: true,
                delay_secs: 0.2,
                body_part: Some(Bone::UpperChest),
                method: TrackerActionMethod::Both,
                taps: 2,
            },
            full: TrackerActionEntry {
                enabled: true,
                delay_secs: 1.0,
                body_part: Some(Bone::LeftUpperLeg),
                method: TrackerActionMethod::Tap,
                taps: 3,
            },
            mounting: TrackerActionEntry {
                enabled: true,
                delay_secs: 0.5,
                body_part: Some(Bone::RightUpperLeg),
                method: TrackerActionMethod::Button,
                taps: 3,
            },
            taps_trackers_over_threshold: 1,
        }
    }

    #[test]
    fn setup_mode_triggers_on_double_tap_and_button_press() {
        let mut detector = TapDetector::default();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        detector.set_setup_mode(true, ms(0));
        let key = TrackerKey {
            slot: 3,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let cfg = default_config();

        let ctx = TapContext {
            key,
            origin: TransportOrigin::HidV3,
            bone: None,
            active_bones: 0,
            rotation: None,
        };
        // Baseline + first tap spike + settle + second tap spike
        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [10.0, 0.0, 0.0], cfg);
        assert_eq!(detector.last_setup_tap(), None);
        detector.on_accel(ctx, ms(100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(170), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(190), [10.0, 0.0, 0.0], cfg);
        detector.advance(ms(230));
        assert_eq!(detector.last_setup_tap(), Some((1, key)));

        // Single button press in setup mode increments sequence immediately.
        let key2 = TrackerKey {
            slot: 7,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        detector.on_button(key2, ms(250), None, cfg, 0);
        assert_eq!(detector.last_setup_tap(), Some((2, key2)));
    }

    #[test]
    fn normal_mode_schedules_delayed_yaw_tap_and_button_mounting_reset() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 0,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let right_leg_key = TrackerKey {
            slot: 1,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = (1 << Bone::UpperChest.index()) | (1 << Bone::RightUpperLeg.index());
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let chest_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::Udp,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };

        detector.on_accel(chest_ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(20), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(170), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(190), [8.0, 0.0, 0.0], cfg);

        // Scheduled at 190ms + 200ms = 390ms.
        assert_eq!(detector.take_due_reset(ms(350)), None);
        assert_eq!(detector.take_due_reset(ms(400)), Some(TapResetKind::Yaw));
        assert_eq!(detector.take_due_reset(ms(450)), None);

        // Button press on RightUpperLeg schedules Mounting reset at 500ms + 500ms = 1000ms.
        detector.on_button(
            right_leg_key,
            ms(500),
            Some(Bone::RightUpperLeg),
            cfg,
            active,
        );
        assert_eq!(detector.take_due_reset(ms(999)), None);
        assert_eq!(
            detector.take_due_reset(ms(1000)),
            Some(TapResetKind::Mounting)
        );
    }

    #[test]
    fn hid_uses_base_threshold_and_rejects_slow_gap_and_rebounds() {
        let chest_key = TrackerKey {
            slot: 2,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));

        for origin in [TransportOrigin::HidLegacy, TransportOrigin::HidV3] {
            let ctx = TapContext {
                key: chest_key,
                origin,
                bone: Some(Bone::UpperChest),
                active_bones: active,
                rotation: None,
            };

            for peak in [5.5, 6.0] {
                let mut detector = TapDetector::default();
                detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
                detector.on_accel(ctx, ms(20), [peak, 0.0, 0.0], cfg);
                detector.on_accel(ctx, ms(100), [0.0, 0.0, 0.0], cfg);
                detector.on_accel(ctx, ms(170), [0.0, 0.0, 0.0], cfg);
                detector.on_accel(ctx, ms(190), [peak, 0.0, 0.0], cfg);
                assert_eq!(
                    detector.take_due_reset(ms(500)),
                    None,
                    "{origin:?} peak {peak}"
                );
            }

            let mut detector = TapDetector::default();
            // Opposite-sign strap bounce has no scalar magnitude delta despite vector delta 9.0.
            detector.on_accel(ctx, ms(600), [4.5, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(620), [-4.5, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(700), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(770), [4.5, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(790), [-4.5, 0.0, 0.0], cfg);
            assert_eq!(
                detector.take_due_reset(ms(1100)),
                None,
                "{origin:?} rebound"
            );

            // Two real HID taps spaced >300ms apart time out even across a packet gap.
            detector.on_accel(ctx, ms(1200), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(1220), [8.5, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(1300), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(1600), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(1620), [8.5, 0.0, 0.0], cfg);
            assert_eq!(
                detector.take_due_reset(ms(1900)),
                None,
                "{origin:?} slow gap"
            );

            // Double taps above 6.0 m/s^2 trigger after the configured delay.
            detector.on_accel(ctx, ms(2000), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(2020), [7.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(2100), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(2180), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx, ms(2200), [7.0, 0.0, 0.0], cfg);

            assert_eq!(detector.take_due_reset(ms(2399)), None, "{origin:?} delay");
            assert_eq!(
                detector.take_due_reset(ms(2401)),
                Some(TapResetKind::Yaw),
                "{origin:?} double tap"
            );
        }
    }

    #[test]
    fn falling_edge_after_body_motion_does_not_trigger_tap() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 4,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let hip_key = TrackerKey {
            slot: 5,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = (1 << Bone::UpperChest.index()) | (1 << Bone::Hip.index());
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let chest_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };
        let hip_ctx = TapContext {
            key: hip_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::Hip),
            active_bones: active,
            rotation: None,
        };

        // Spike occurs while hip is accelerating, then hip settles and chest drops back to 0.
        for base in [0_u64, 180] {
            detector.on_accel(hip_ctx, ms(base), [5.0, 0.0, 0.0], cfg);
            detector.on_accel(chest_ctx, ms(base), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(chest_ctx, ms(base + 15), [10.0, 0.0, 0.0], cfg);
            detector.on_accel(hip_ctx, ms(base + 30), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(chest_ctx, ms(base + 30), [0.0, 0.0, 0.0], cfg);
        }
        assert_eq!(detector.take_due_reset(ms(700)), None);
    }

    #[test]
    fn slow_sway_does_not_trigger_and_stale_other_tracker_motion_expires() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 6,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let hip_key = TrackerKey {
            slot: 7,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = (1 << Bone::UpperChest.index()) | (1 << Bone::Hip.index());
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let chest_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };
        let hip_ctx = TapContext {
            key: hip_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::Hip),
            active_bones: active,
            rotation: None,
        };

        // Slow body sway stays under delta threshold and does not trigger.
        for step in 0..8 {
            detector.on_accel(chest_ctx, ms(step * 25), [2.2, 0.0, 0.0], cfg);
        }
        assert_eq!(detector.take_due_reset(ms(400)), None);

        // Another tracker goes over threshold at t=0, then stops sending updates;
        // after >150ms its stale state no longer blocks chest taps.
        detector.on_accel(hip_ctx, ms(0), [5.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(200), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(220), [8.5, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(300), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(360), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(380), [8.5, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(581)), Some(TapResetKind::Yaw));
    }

    fn yaw_deg(deg: f32) -> Rotation<SensorSpace, TrackingSpace> {
        let half = deg.to_radians() * 0.5;
        Rotation::try_from_xyzw([0.0, half.sin(), 0.0, half.cos()]).unwrap()
    }

    #[test]
    fn rotating_tracker_during_strap_adjustment_suppresses_tap_reset() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 8,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = |deg: f32| TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: Some(yaw_deg(deg)),
        };

        // Adjusting strap rotates tracker 35° within 100ms while producing snap-back spikes.
        detector.on_accel(ctx(0.0), ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(15.0), ms(40), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(100), [0.0, 0.0, 0.0], cfg);
        // Spike during the 250ms handling cooldown must also be ignored.
        detector.on_accel(ctx(35.0), ms(200), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(220), [9.5, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(600)), None);

        // In setup mode (holding tracker in hand to tap-assign), rotation must NOT block taps.
        detector.set_setup_mode(true, ms(900));
        detector.on_accel(ctx(0.0), ms(1000), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(40.0), ms(1020), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(70.0), ms(1100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(90.0), ms(1180), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(110.0), ms(1200), [9.0, 0.0, 0.0], cfg);
        detector.advance(ms(1240));
        assert_eq!(detector.last_setup_tap(), Some((1, chest_key)));
    }

    #[test]
    fn orientation_drift_between_taps_cancels_sequence_while_small_sway_allows_taps() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 9,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = |deg: f32| TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: Some(yaw_deg(deg)),
        };

        // Tap 1 at 0°, then gradual 30° reorientation before tap 2 -> cancels sequence.
        detector.on_accel(ctx(0.0), ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(0.0), ms(20), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(15.0), ms(120), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(30.0), ms(220), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(30.0), ms(240), [9.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(600)), None);

        // Small 8° body sway between taps still triggers cleanly.
        detector.on_accel(ctx(30.0), ms(1000), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(32.0), ms(1020), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(1100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(38.0), ms(1180), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(38.0), ms(1200), [9.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(1401)), Some(TapResetKind::Yaw));
    }

    #[test]
    fn continuous_velcro_chatter_does_not_rearm_into_multi_tap() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 10,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: Some(yaw_deg(0.0)),
        };

        // Initial spike, followed by continuous chatter with brief dips (<60ms quiet).
        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(45), [5.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(70), [4.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(85), [1.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(95), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(115), [1.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(125), [9.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(500)), None);
    }

    #[test]
    fn post_assignment_and_setup_exit_cooldown_suppress_immediate_resets() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 11,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: Some(yaw_deg(0.0)),
        };

        // Assigning in normal mode (e.g. TrackerDetailPage) suppresses resets for 1s.
        detector.on_tracker_assigned(chest_key, ms(0));
        detector.on_accel(ctx, ms(100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(120), [10.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(200), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(280), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(300), [10.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(600)), None);

        // Exiting setup mode also holds off normal resets for 1s, then resumes normally.
        detector.set_setup_mode(true, ms(1200));
        detector.set_setup_mode(false, ms(1500));
        detector.on_accel(ctx, ms(1600), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1620), [10.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1700), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1780), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1800), [10.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(2100)), None);

        detector.on_accel(ctx, ms(2600), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(2620), [10.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(2700), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(2780), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(2800), [10.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(3001)), Some(TapResetKind::Yaw));
    }

    #[test]
    fn sparse_hid_idle_gaps_preserve_baseline_and_rearm_across_quiet_intervals() {
        let chest_key = TrackerKey {
            slot: 12,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidLegacy,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: Some(yaw_deg(0.0)),
        };

        // Normal mode: 2 Hz idle heartbeat (500 ms before tap 1), decay sample 20 ms after tap 1,
        // then 180 ms of silence before tap 2 (no packets in [520..700]).
        let mut detector = TapDetector::default();
        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(500), [9.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(520), [0.1, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(700), [9.5, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(901)), Some(TapResetKind::Yaw));

        // Setup mode: freshly entered with zero prior baseline (isolated first spike + recovery),
        // then quiet gap before second gentle tap (5.0 m/s^2, 380 ms later).
        let mut setup = TapDetector::default();
        setup.set_setup_mode(true, ms(1000));
        let unassigned_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };
        setup.on_accel(unassigned_ctx, ms(1200), [9.0, 0.0, 0.0], cfg);
        setup.on_accel(unassigned_ctx, ms(1220), [0.2, 0.0, 0.0], cfg);
        setup.on_accel(unassigned_ctx, ms(1580), [5.0, 0.0, 0.0], cfg);
        setup.advance(ms(1620));
        assert_eq!(setup.last_setup_tap(), Some((1, chest_key)));
    }

    #[test]
    fn isolated_peak_during_body_motion_does_not_resurrect_on_recovery() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 13,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let hip_key = TrackerKey {
            slot: 14,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = (1 << Bone::UpperChest.index()) | (1 << Bone::Hip.index());
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let chest_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidLegacy,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };
        let hip_ctx = TapContext {
            key: hip_key,
            origin: TransportOrigin::HidLegacy,
            bone: Some(Bone::Hip),
            active_bones: active,
            rotation: None,
        };

        // No prior baseline on chest, hip accelerating when chest peaks, then both settle.
        for base in [100_u64, 300] {
            detector.on_accel(hip_ctx, ms(base), [5.0, 0.0, 0.0], cfg);
            detector.on_accel(chest_ctx, ms(base), [10.0, 0.0, 0.0], cfg);
            detector.on_accel(hip_ctx, ms(base + 20), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(chest_ctx, ms(base + 20), [0.0, 0.0, 0.0], cfg);
        }
        assert_eq!(detector.take_due_reset(ms(800)), None);
    }

    #[test]
    fn setup_mode_tolerates_minor_tabletop_vibration_but_rejects_shared_desk_slam() {
        let mut detector = TapDetector::default();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        detector.set_setup_mode(true, ms(0));
        let cfg = default_config();
        let key_a = TrackerKey {
            slot: 15,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let key_b = TrackerKey {
            slot: 16,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let ctx_a = TapContext {
            key: key_a,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };
        let ctx_b = TapContext {
            key: key_b,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };

        // Shared desk slam (comparable acceleration on both trackers) must reject both.
        detector.on_accel(ctx_a, ms(10), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(10), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(30), [8.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(30), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(50), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(50), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(220), [8.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(220), [9.0, 0.0, 0.0], cfg);
        detector.advance(ms(260));
        assert_eq!(detector.last_setup_tap(), None);

        // Minor tabletop sympathy vibration (3.0 m/s^2 on B while A is tapped at 10.0 m/s^2)
        // must still identify tracker A cleanly.
        detector.on_accel(ctx_a, ms(700), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(700), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(720), [3.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(720), [10.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(740), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(740), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(920), [3.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_a, ms(920), [10.0, 0.0, 0.0], cfg);
        detector.advance(ms(960));
        assert_eq!(detector.last_setup_tap(), Some((1, key_a)));
    }

    #[test]
    fn final_tap_simultaneous_veto_is_order_independent_and_blocks_decay_tail() {
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let cfg = default_config();
        let key_a = TrackerKey {
            slot: 20,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let key_b = TrackerKey {
            slot: 21,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let ctx_a = TapContext {
            key: key_a,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };
        let ctx_b = TapContext {
            key: key_b,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };

        // P1-1: valid tap 1 on A, then shared desk slam on tap 2 with A arriving BEFORE B.
        for a_first in [true, false] {
            let mut detector = TapDetector::default();
            detector.set_setup_mode(true, ms(0));
            detector.on_accel(ctx_a, ms(0), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_b, ms(0), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_a, ms(100), [9.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_a, ms(120), [0.0, 0.0, 0.0], cfg);
            if a_first {
                detector.on_accel(ctx_a, ms(300), [9.0, 0.0, 0.0], cfg);
                detector.on_accel(ctx_b, ms(300), [8.5, 0.0, 0.0], cfg);
            } else {
                detector.on_accel(ctx_b, ms(300), [8.5, 0.0, 0.0], cfg);
                detector.on_accel(ctx_a, ms(300), [9.0, 0.0, 0.0], cfg);
            }
            detector.advance(ms(360));
            assert_eq!(
                detector.last_setup_tap(),
                None,
                "shared final tap must be vetoed regardless of order (a_first={a_first})"
            );
        }

        // P1-2: vetoed shock decaying tail on A after B drops to 0 must NOT re-register as tap.
        let mut detector = TapDetector::default();
        detector.set_setup_mode(true, ms(0));
        detector.on_accel(ctx_a, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx_b, ms(0), [0.0, 0.0, 0.0], cfg);
        for base in [100_u64, 300] {
            detector.on_accel(ctx_b, ms(base), [8.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_a, ms(base), [9.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_b, ms(base + 20), [0.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_a, ms(base + 30), [7.0, 0.0, 0.0], cfg);
            detector.on_accel(ctx_a, ms(base + 50), [0.0, 0.0, 0.0], cfg);
        }
        detector.advance(ms(420));
        assert_eq!(detector.last_setup_tap(), None);
    }

    #[test]
    fn continuous_slow_ramp_and_pending_peak_edge_cases_behave_cleanly() {
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let cfg = default_config();
        let chest_key = TrackerKey {
            slot: 22,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let hip_key = TrackerKey {
            slot: 23,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = (1 << Bone::UpperChest.index()) | (1 << Bone::Hip.index());
        let chest_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };
        let hip_ctx = TapContext {
            key: hip_key,
            origin: TransportOrigin::HidV3,
            bone: Some(Bone::Hip),
            active_bones: active,
            rotation: None,
        };

        // P1-3: smooth continuous ramp (<= 2.5 m/s^2 per 60 ms) must not borrow 750 ms quiet baseline.
        let mut ramp = TapDetector::default();
        for (t, mag) in [
            (0, 0.0),
            (40, 2.0),
            (80, 4.0),
            (120, 6.0),
            (160, 8.5),
            (200, 6.0),
            (240, 4.0),
            (280, 2.0),
            (320, 0.0),
            (360, 2.0),
            (400, 4.0),
            (440, 6.0),
            (480, 8.5),
        ] {
            ramp.on_accel(chest_ctx, ms(t), [mag, 0.0, 0.0], cfg);
        }
        assert_eq!(ramp.take_due_reset(ms(900)), None);

        // P2-4: rising peak 5 -> 8 -> 1 -> 0 without prior baseline confirms tap 1, then tap 2 triggers.
        let mut setup = TapDetector::default();
        setup.set_setup_mode(true, ms(0));
        let u_ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::HidLegacy,
            bone: None,
            active_bones: 0,
            rotation: None,
        };
        setup.on_accel(u_ctx, ms(10), [5.0, 0.0, 0.0], cfg);
        setup.on_accel(u_ctx, ms(20), [8.0, 0.0, 0.0], cfg);
        setup.on_accel(u_ctx, ms(30), [1.0, 0.0, 0.0], cfg);
        setup.on_accel(u_ctx, ms(50), [0.0, 0.0, 0.0], cfg);
        setup.on_accel(u_ctx, ms(210), [8.0, 0.0, 0.0], cfg);
        setup.advance(ms(250));
        assert_eq!(setup.last_setup_tap(), Some((1, chest_key)));

        // P2-5: PendingPeak confirmation must not roll back newer last_high_at (45 ms -> 75 ms).
        let mut rollback = TapDetector::default();
        rollback.on_accel(chest_ctx, ms(0), [10.0, 0.0, 0.0], cfg);
        rollback.on_accel(chest_ctx, ms(45), [4.0, 0.0, 0.0], cfg);
        rollback.on_accel(chest_ctx, ms(55), [0.25, 0.0, 0.0], cfg);
        rollback.on_accel(chest_ctx, ms(75), [9.0, 0.0, 0.0], cfg);
        assert_eq!(rollback.take_due_reset(ms(400)), None);

        // P2-6: body motion starting 50 ms after isolated peak must block confirmation at 70 ms.
        let mut delayed_body = TapDetector::default();
        delayed_body.on_accel(chest_ctx, ms(0), [10.0, 0.0, 0.0], cfg);
        delayed_body.on_accel(hip_ctx, ms(50), [5.0, 0.0, 0.0], cfg);
        delayed_body.on_accel(chest_ctx, ms(70), [0.0, 0.0, 0.0], cfg);
        delayed_body.on_accel(hip_ctx, ms(90), [0.0, 0.0, 0.0], cfg);
        delayed_body.on_accel(chest_ctx, ms(200), [9.0, 0.0, 0.0], cfg);
        assert_eq!(delayed_body.take_due_reset(ms(500)), None);
    }
}
