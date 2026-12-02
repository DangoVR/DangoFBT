use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use slimevr_domain::{
    Bone, MonoTime, Rotation, SensorSpace, TrackerKey, TrackingSpace, TransportOrigin,
};
use slimevr_state::{TrackerActionConfig, TrackerActionEntry, TrackerActionMethod};

// Minimum peak-to-peak 3D linear acceleration impulse (m/s^2) counted as a tap.
const NEEDED_ACCEL_DELTA: f32 = 6.0;
const NEEDED_ACCEL_DELTA_SQ: f32 = NEEDED_ACCEL_DELTA * NEEDED_ACCEL_DELTA;
// Linear acceleration threshold (m/s^2) marking a tracker as actively moving for body-motion gating.
const ALLOWED_BODY_ACCEL: f32 = 2.5;
const ALLOWED_BODY_ACCEL_SQ: f32 = ALLOWED_BODY_ACCEL * ALLOWED_BODY_ACCEL;
// Settling magnitude threshold (m/s^2) required after a tap before arming the next tap.
const SETTLE_ACCEL: f32 = 3.0;
const SETTLE_ACCEL_SQ: f32 = SETTLE_ACCEL * SETTLE_ACCEL;
const ACCEL_WINDOW: Duration = Duration::from_millis(80);
const TAP_DEBOUNCE: Duration = Duration::from_millis(60);
const SETTLE_QUIET_WINDOW: Duration = Duration::from_millis(35);
const MAX_TAP_GAP: Duration = Duration::from_millis(500);
const BODY_ACCEL_STALE: Duration = Duration::from_millis(150);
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TapResetKind {
    Yaw,
    Full,
    Mounting,
}

#[derive(Debug, Clone, Copy)]
struct PendingReset {
    due: MonoTime,
    kind: TapResetKind,
}

#[derive(Debug, Default)]
struct PerTrackerTap {
    accel_window: VecDeque<([f32; 3], MonoTime)>,
    tap_times: VecDeque<MonoTime>,
    last_tap_at: Option<MonoTime>,
    last_high_accel_at: Option<MonoTime>,
    wait_for_low_accel: bool,
    rotation_window: VecDeque<(Rotation<SensorSpace, TrackingSpace>, MonoTime)>,
    handling_until: Option<MonoTime>,
    sequence_anchor_rot: Option<Rotation<SensorSpace, TrackingSpace>>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct TapContext {
    pub(super) key: TrackerKey,
    pub(super) origin: TransportOrigin,
    pub(super) bone: Option<Bone>,
    pub(super) active_bones: u64,
    pub(super) rotation: Option<Rotation<SensorSpace, TrackingSpace>>,
}

#[derive(Debug, Default)]
pub(super) struct TapDetector {
    setup_mode: bool,
    setup_seq: u64,
    last_setup_tap: Option<(u64, TrackerKey)>,
    trackers: BTreeMap<TrackerKey, PerTrackerTap>,
    over_threshold: BTreeMap<TrackerKey, MonoTime>,
    pending_reset: Option<PendingReset>,
}

impl TapDetector {
    pub(super) fn set_setup_mode(&mut self, enabled: bool) {
        if self.setup_mode == enabled {
            return;
        }
        self.setup_mode = enabled;
        self.trackers.clear();
        self.over_threshold.clear();
        if enabled {
            self.pending_reset = None;
        }
    }

    pub(super) fn last_setup_tap(&self) -> Option<(u64, TrackerKey)> {
        self.last_setup_tap
    }

    pub(super) fn remove_tracker(&mut self, key: TrackerKey) {
        self.trackers.remove(&key);
        self.over_threshold.remove(&key);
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
        if matches!(
            origin,
            TransportOrigin::Driver | TransportOrigin::VrChatOsc | TransportOrigin::Vmc
        ) {
            return;
        }
        self.over_threshold.retain(|_, ts| {
            at.checked_since(*ts)
                .is_none_or(|dt| dt <= BODY_ACCEL_STALE)
        });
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
        let is_over = if len_sq > ALLOWED_BODY_ACCEL_SQ {
            self.over_threshold.insert(key, at);
            true
        } else {
            self.over_threshold.remove(&key);
            false
        };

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

        let others_over = self
            .over_threshold
            .len()
            .saturating_sub(usize::from(is_over));
        let body_accelerating = others_over >= config.taps_trackers_over_threshold;
        let state = self.trackers.entry(key).or_default();

        if len_sq > SETTLE_ACCEL_SQ {
            state.last_high_accel_at = Some(at);
        }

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
                state.tap_times.clear();
                state.last_tap_at = None;
                state.sequence_anchor_rot = None;
            } else if state
                .sequence_anchor_rot
                .is_some_and(|anchor| anchor.angle_between(rot) > MAX_SEQUENCE_ROTATION_RAD)
            {
                state.tap_times.clear();
                state.last_tap_at = None;
                state.sequence_anchor_rot = None;
            }
        }
        let handling_active =
            !self.setup_mode && state.handling_until.is_some_and(|until| at < until);

        if state
            .tap_times
            .back()
            .is_some_and(|&last| at.checked_since(last).is_some_and(|dt| dt > MAX_TAP_GAP))
        {
            state.tap_times.clear();
            state.sequence_anchor_rot = None;
        } else {
            let max_span = MAX_TAP_GAP * (taps_needed.saturating_sub(1).max(1) as u32);
            while state
                .tap_times
                .front()
                .is_some_and(|&first| at.checked_since(first).is_some_and(|dt| dt > max_span))
            {
                state.tap_times.pop_front();
            }
            if state.tap_times.is_empty() {
                state.sequence_anchor_rot = None;
            }
        }

        if state.wait_for_low_accel {
            let debounced = state
                .last_tap_at
                .is_none_or(|t| at.checked_since(t).is_some_and(|dt| dt >= TAP_DEBOUNCE));
            let quiet_settled = state.last_high_accel_at.is_none_or(|t| {
                at.checked_since(t)
                    .is_some_and(|dt| dt >= SETTLE_QUIET_WINDOW)
            });
            if debounced && quiet_settled && len_sq <= SETTLE_ACCEL_SQ {
                state.wait_for_low_accel = false;
                state.accel_window.clear();
                state.accel_window.push_back((accel, at));
            }
        } else {
            while state
                .accel_window
                .front()
                .is_some_and(|&(_, t)| at.checked_since(t).is_some_and(|dt| dt > ACCEL_WINDOW))
            {
                state.accel_window.pop_front();
            }
            state.accel_window.push_back((accel, at));

            let mut max_delta_sq = 0.0_f32;
            for &(prev, _) in &state.accel_window {
                let dx = accel[0] - prev[0];
                let dy = accel[1] - prev[1];
                let dz = accel[2] - prev[2];
                let d_sq = dx * dx + dy * dy + dz * dz;
                if d_sq > max_delta_sq {
                    max_delta_sq = d_sq;
                }
            }

            if !body_accelerating && !handling_active && max_delta_sq > NEEDED_ACCEL_DELTA_SQ {
                if state.tap_times.is_empty() {
                    state.sequence_anchor_rot = rotation;
                }
                state.tap_times.push_back(at);
                state.last_tap_at = Some(at);
                state.wait_for_low_accel = true;
            }
        }

        if state.tap_times.len() >= taps_needed {
            state.accel_window.clear();
            state.tap_times.clear();
            state.last_tap_at = None;
            state.wait_for_low_accel = false;
            state.sequence_anchor_rot = None;
            self.trigger(
                key,
                at,
                bone,
                config,
                active_bones,
                TrackerActionMethod::Tap,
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
        self.trigger(
            key,
            at,
            bone,
            config,
            active_bones,
            TrackerActionMethod::Button,
        );
    }

    fn trigger(
        &mut self,
        key: TrackerKey,
        at: MonoTime,
        bone: Option<Bone>,
        config: TrackerActionConfig,
        active_bones: u64,
        via: TrackerActionMethod,
    ) {
        if self.setup_mode {
            self.setup_seq = self.setup_seq.saturating_add(1);
            self.last_setup_tap = Some((self.setup_seq, key));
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
        let allowed = match via {
            TrackerActionMethod::Tap => entry.method.allows_tap(),
            TrackerActionMethod::Button => entry.method.allows_button(),
            TrackerActionMethod::Both => true,
        };
        if !allowed {
            return;
        }
        let delay = Duration::from_secs_f32(entry.delay_secs.max(0.0));
        self.pending_reset = Some(PendingReset {
            due: MonoTime::from_elapsed(at.as_duration().saturating_add(delay)),
            kind,
        });
    }

    pub(super) fn take_due_reset(&mut self, at: MonoTime) -> Option<TapResetKind> {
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
        detector.set_setup_mode(true);
        let key = TrackerKey {
            slot: 3,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));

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
    fn hid_double_tap_with_realistic_cadence_and_impulse_triggers() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 2,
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
            rotation: None,
        };

        // Normal 400ms double-tap cadence with a 6.5 m/s^2 impulse triggers on HID,
        // while weaker 5.0 m/s^2 impulses remain below the 6.0 m/s^2 threshold.
        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [5.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(90), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(400), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(420), [5.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(700)), None);

        detector.on_accel(ctx, ms(1000), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1020), [6.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1090), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1400), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(1420), [6.5, 0.0, 0.0], cfg);

        assert_eq!(detector.take_due_reset(ms(1619)), None);
        assert_eq!(detector.take_due_reset(ms(1621)), Some(TapResetKind::Yaw));
    }

    #[test]
    fn fast_double_tap_triggers_after_brief_settle() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 4,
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
            rotation: None,
        };

        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [6.5, 0.0, 0.0], cfg);
        // Settle just after 60ms debounce with light residual linear accel.
        detector.on_accel(ctx, ms(85), [2.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(140), [-4.5, 0.0, 0.0], cfg);

        assert_eq!(detector.take_due_reset(ms(341)), Some(TapResetKind::Yaw));
    }

    #[test]
    fn vector_delta_detects_tap_opposing_residual_accel_and_ignores_ringing() {
        let mut detector = TapDetector::default();
        let chest_key = TrackerKey {
            slot: 5,
            generation: std::num::NonZeroU64::new(1).unwrap(),
        };
        let active = 1 << Bone::UpperChest.index();
        let cfg = default_config();
        let ms = |n: u64| MonoTime::from_elapsed(Duration::from_millis(n));
        let ctx = TapContext {
            key: chest_key,
            origin: TransportOrigin::Udp,
            bone: Some(Bone::UpperChest),
            active_bones: active,
            rotation: None,
        };

        // Tap opposing a 1.5 m/s^2 baseline: magnitude change is small (1.5 -> 4.8, delta 3.3),
        // while 3D vector delta is 6.3 m/s^2 (> 6.0).
        detector.on_accel(ctx, ms(0), [1.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [-4.8, 0.0, 0.0], cfg);
        // Ringing within the 60ms debounce must not count as a second tap.
        detector.on_accel(ctx, ms(40), [0.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(55), [-4.8, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(500)), None);

        // Second tap after settling still completes the double tap within 500ms of first tap.
        detector.on_accel(ctx, ms(120), [1.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(200), [1.5, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(220), [-4.8, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(421)), Some(TapResetKind::Yaw));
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
        detector.on_accel(chest_ctx, ms(220), [6.5, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(300), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(360), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(chest_ctx, ms(380), [6.5, 0.0, 0.0], cfg);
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
        detector.on_accel(ctx(15.0), ms(40), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(100), [0.0, 0.0, 0.0], cfg);
        // Spike during the 250ms handling cooldown must also be ignored.
        detector.on_accel(ctx(35.0), ms(200), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(220), [8.5, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(600)), None);

        // In setup mode (holding tracker in hand to tap-assign), rotation must NOT block taps.
        detector.set_setup_mode(true);
        detector.on_accel(ctx(0.0), ms(1000), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(40.0), ms(1020), [9.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(70.0), ms(1100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(90.0), ms(1180), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(110.0), ms(1200), [9.0, 0.0, 0.0], cfg);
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
        detector.on_accel(ctx(0.0), ms(20), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(15.0), ms(180), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(30.0), ms(340), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(30.0), ms(360), [8.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(700)), None);

        // Small 8° body sway between taps still triggers cleanly.
        detector.on_accel(ctx(30.0), ms(1000), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(32.0), ms(1020), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(35.0), ms(1100), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(38.0), ms(1180), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx(38.0), ms(1200), [8.0, 0.0, 0.0], cfg);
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

        // Initial spike, followed by continuous chatter with brief zero crossings (<35ms quiet).
        detector.on_accel(ctx, ms(0), [0.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(20), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(45), [5.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(70), [4.5, 0.0, 0.0], cfg);
        // Single-sample dip below 3.0 m/s^2 only 15ms after high accel must NOT re-arm.
        detector.on_accel(ctx, ms(85), [1.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(95), [8.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(115), [1.0, 0.0, 0.0], cfg);
        detector.on_accel(ctx, ms(125), [8.0, 0.0, 0.0], cfg);
        assert_eq!(detector.take_due_reset(ms(500)), None);
    }
}
