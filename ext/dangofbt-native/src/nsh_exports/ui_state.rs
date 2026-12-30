use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dangofbt_domain::Command;
use dangofbt_host::TelemetrySample;
use dangofbt_state::{ChecklistStep, ConfigStore};
use nsh_core::JsonValue;
use nsh_core::element::{Callback, timer};
use serde::Serialize;
use serde_json::Map;

use crate::engine_bridge::{EngineBridge, OverviewDelta, OverviewRate, SubscriptionToken};

use super::device_firmware::FirmwareCache;
use super::wire::overview_json;

thread_local! {
    #[cfg_attr(target_os="android",allow(clippy::missing_const_for_thread_local,reason="Android expands this const initializer through OS TLS"))]
    pub(super) static ACTIVE_OVERVIEW: RefCell<std::rc::Weak<RefCell<OverviewListeners>>> =
        const { RefCell::new(std::rc::Weak::new()) };
}

pub(super) fn notify_active_overview() {
    ACTIVE_OVERVIEW.with(|slot| {
        if let Some(overview) = slot.borrow().upgrade() {
            overview.borrow_mut().poll(true);
        }
    });
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct JsImuSample {
    pub(super) t_ms: f64,
    pub(super) raw_accel_mps2: Option<[f32; 3]>,
    pub(super) linear_accel_mps2: Option<[f32; 3]>,
    pub(super) raw_rotation_deg: Option<[f32; 3]>,
    pub(super) adjusted_rotation_deg: Option<[f32; 3]>,
}

pub(super) fn decimate_imu_samples(
    raw: &[TelemetrySample],
    min_interval_ms: f64,
) -> Vec<JsImuSample> {
    let interval = if min_interval_ms.is_finite() {
        min_interval_ms.clamp(16.0, 1000.0)
    } else {
        33.0
    };
    let mut out = Vec::new();
    let mut bucket: Option<(f64, JsImuSample)> = None;
    for sample in raw {
        let TelemetrySample::Imu {
            t_ms,
            raw_accel,
            linear_accel,
            raw_rotation_deg,
            adjusted_rotation_deg,
            ..
        } = *sample
        else {
            continue;
        };
        if let Some((start_ms, current)) = &mut bucket {
            if t_ms - *start_ms >= interval {
                let flushed = current.clone();
                out.push(flushed);
                *start_ms = t_ms;
                *current = JsImuSample {
                    t_ms,
                    raw_accel_mps2: raw_accel,
                    linear_accel_mps2: linear_accel,
                    raw_rotation_deg,
                    adjusted_rotation_deg,
                };
            } else {
                current.t_ms = t_ms;
                if raw_accel.is_some() {
                    current.raw_accel_mps2 = raw_accel;
                }
                if linear_accel.is_some() {
                    current.linear_accel_mps2 = linear_accel;
                }
                if raw_rotation_deg.is_some() {
                    current.raw_rotation_deg = raw_rotation_deg;
                }
                if adjusted_rotation_deg.is_some() {
                    current.adjusted_rotation_deg = adjusted_rotation_deg;
                }
            }
        } else {
            bucket = Some((
                t_ms,
                JsImuSample {
                    t_ms,
                    raw_accel_mps2: raw_accel,
                    linear_accel_mps2: linear_accel,
                    raw_rotation_deg,
                    adjusted_rotation_deg,
                },
            ));
        }
    }
    if let Some((_, last)) = bucket {
        out.push(last);
    }
    out
}

pub(super) fn overview_rate(
    fast_mode: bool,
    window_visible: bool,
    window_focused: bool,
) -> OverviewRate {
    if !window_visible {
        OverviewRate::Background
    } else if fast_mode && window_focused {
        OverviewRate::Fast
    } else if fast_mode {
        OverviewRate::UnfocusedFast
    } else {
        OverviewRate::Normal
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UiState {
    pub(super) bvh_recording: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) bvh_error: Option<String>,
    pub(super) steamvr_running: bool,
    pub(super) steamvr_exit_seq: u64,
    pub(super) native_hand_missing: u8,
    pub(super) step_attempt_id: u64,
    pub(super) linux_udev_rules_missing: bool,
    pub(super) theme_id: String,
    pub(super) locale: String,
    pub(super) fast_mode: bool,
}

#[cfg(any(target_os = "linux", test))]
pub(super) fn has_tracker_udev_rules_in_dirs(dirs: &[&std::path::Path]) -> bool {
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("rules") {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                let lower = name.to_ascii_lowercase();
                if lower.contains("dangofbt")
                    || lower.contains("dangovr")
                    || lower.contains("slimevr")
                    || lower.contains("slimenrf")
                {
                    return true;
                }
            }
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let lower = content.to_ascii_lowercase();
            if lower.contains("1209")
                && (lower.contains("7690")
                    || lower.contains("7691")
                    || lower.contains("7692")
                    || lower.contains("7693")
                    || lower.contains("769[0-3]"))
            {
                return true;
            }
        }
    }
    false
}

#[cfg(target_os = "linux")]
fn linux_udev_rules_missing() -> bool {
    use std::path::Path;
    !has_tracker_udev_rules_in_dirs(&[
        Path::new("/etc/udev/rules.d"),
        Path::new("/usr/lib/udev/rules.d"),
        Path::new("/lib/udev/rules.d"),
    ])
}

#[cfg(not(target_os = "linux"))]
fn linux_udev_rules_missing() -> bool {
    false
}

impl UiState {
    pub(super) fn from_preferences(preferences: &Map<String, JsonValue>) -> Self {
        Self {
            bvh_recording: false,
            bvh_error: None,
            steamvr_running: false,
            steamvr_exit_seq: 0,
            native_hand_missing: 0,
            step_attempt_id: 0,
            linux_udev_rules_missing: linux_udev_rules_missing(),
            theme_id: preferences["themeId"]
                .as_str()
                .expect("normalized theme")
                .to_owned(),
            locale: preferences["locale"]
                .as_str()
                .expect("normalized locale")
                .to_owned(),
            fast_mode: preferences["fastMode"]
                .as_bool()
                .expect("normalized fast mode"),
        }
    }

    pub(super) fn json(&self) -> JsonValue {
        serde_json::to_value(self).expect("the UI wire format contains only JSON values")
    }
}

pub(super) fn broadcast_ui_state(
    ui: &UiState,
    ui_listeners: &Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
) {
    let listeners = ui_listeners.borrow();
    let mut listeners = listeners.values();
    if let Some(last) = listeners.next_back() {
        let state = ui.json();
        for listener in listeners {
            listener.post(state.clone());
        }
        last.post(state);
    }
}

#[derive(Default)]
pub(super) struct PollWake {
    pub(super) seq: u64,
    waker: Option<std::task::Waker>,
}

pub(super) async fn sleep_or_wake(
    interval: Option<Duration>,
    wake: &Rc<RefCell<PollWake>>,
    expected_seq: u64,
) {
    use std::future::Future as _;
    let Some(interval) = interval else {
        std::future::poll_fn(|cx| {
            if wake.borrow().seq != expected_seq {
                return std::task::Poll::Ready(());
            }
            wake.borrow_mut().waker = Some(cx.waker().clone());
            std::task::Poll::Pending
        })
        .await;
        return;
    };
    let mut sleeper = std::pin::pin!(timer(interval));
    std::future::poll_fn(|cx| {
        if wake.borrow().seq != expected_seq {
            return std::task::Poll::Ready(());
        }
        wake.borrow_mut().waker = Some(cx.waker().clone());
        match sleeper.as_mut().poll(cx) {
            std::task::Poll::Ready(()) => {
                wake.borrow_mut().waker = None;
                std::task::Poll::Ready(())
            }
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    })
    .await;
}

pub(super) enum OverviewListener {
    Callback(Callback<JsonValue>),
    #[cfg(test)]
    Test(Box<dyn Fn(JsonValue)>),
}

impl OverviewListener {
    pub(super) fn post(&self, value: JsonValue) {
        match self {
            Self::Callback(cb) => cb.post(value),
            #[cfg(test)]
            Self::Test(cb) => cb(value),
        }
    }
}

// NSH callbacks are !Send. The bridge's listener writes snapshots to this outbox;
// the NSH timer task drains it and posts callbacks on the engine thread.
pub(crate) struct OverviewListeners {
    pub(super) bridge: EngineBridge,
    pub(super) firmware: FirmwareCache,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(super) hid_console: super::session_devices::HidConsole,
    pub(super) listeners: BTreeMap<u64, (OverviewListener, Option<SubscriptionToken>)>,
    outbox: Arc<Mutex<Vec<(u64, JsonValue)>>>,
    pub(super) poll_running: bool,
    pub(super) poll_wake: Rc<RefCell<PollWake>>,
    ui: Rc<RefCell<UiState>>,
    ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    last_bvh_generation: u64,
    last_steamvr_running: bool,
    last_steamvr_exit_seq: u64,
}

impl OverviewListeners {
    pub(super) fn new(
        bridge: EngineBridge,
        config: &ConfigStore,
        ui: Rc<RefCell<UiState>>,
        ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    ) -> Self {
        Self {
            bridge,
            firmware: FirmwareCache::load(config.directory()),
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            hid_console: Default::default(),
            listeners: BTreeMap::new(),
            outbox: Arc::default(),
            poll_running: false,
            poll_wake: Rc::default(),
            ui,
            ui_listeners,
            last_bvh_generation: 0,
            last_steamvr_running: false,
            last_steamvr_exit_seq: 0,
        }
    }

    pub(super) fn wake_poll(&self) {
        let waker = {
            let mut wake = self.poll_wake.borrow_mut();
            wake.seq = wake.seq.wrapping_add(1);
            wake.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn subscribe_bridge(&self, id: u64) -> SubscriptionToken {
        let outbox = Arc::clone(&self.outbox);
        self.bridge.subscribe(move |delta| {
            outbox
                .lock()
                .expect("overview outbox poisoned")
                .push((id, overview_json(delta)));
        })
    }

    pub(super) fn subscribe(&mut self, id: u64, listener: OverviewListener) {
        if self.bridge.engine().is_some() {
            let token = self.subscribe_bridge(id);
            self.listeners.insert(id, (listener, Some(token)));
            self.poll(true);
        } else {
            let baseline = OverviewDelta {
                initial: true,
                ..Default::default()
            };
            listener.post(overview_json(&baseline));
            self.listeners.insert(id, (listener, None));
        }
    }

    pub(super) fn unsubscribe(&mut self, id: u64) {
        self.listeners.remove(&id);
        if !self.has_observers() {
            self.wake_poll();
        }
    }

    pub(super) fn attach_bridge(&mut self, bridge: EngineBridge) {
        self.outbox
            .lock()
            .expect("overview outbox poisoned")
            .clear();
        self.bridge = bridge;
        let ids: Vec<u64> = self.listeners.keys().copied().collect();
        for id in ids {
            let token = self.subscribe_bridge(id);
            if let Some((_, slot)) = self.listeners.get_mut(&id) {
                *slot = Some(token);
            }
        }
        self.poll(true);
        self.wake_poll();
    }

    fn sync_bvh_status(&mut self) {
        let Some(engine) = self.bridge.engine() else {
            return;
        };
        let status = engine.bvh_status();
        if status.generation == self.last_bvh_generation {
            return;
        }
        self.last_bvh_generation = status.generation;
        let changed = {
            let mut ui = self.ui.borrow_mut();
            let diff = ui.bvh_recording != status.active || ui.bvh_error != status.last_error;
            if diff {
                ui.bvh_recording = status.active;
                ui.bvh_error = status.last_error;
            }
            diff
        };
        if changed {
            let ui = self.ui.borrow();
            broadcast_ui_state(&ui, &self.ui_listeners);
        }
    }

    fn sync_steamvr_lifecycle(&mut self) {
        let Some(engine) = self.bridge.engine() else {
            return;
        };
        let running = engine.is_steamvr_running();
        let exit_seq = engine.steamvr_exit_generation();
        if running == self.last_steamvr_running && exit_seq == self.last_steamvr_exit_seq {
            return;
        }
        self.last_steamvr_running = running;
        self.last_steamvr_exit_seq = exit_seq;
        let changed = {
            let mut ui = self.ui.borrow_mut();
            let diff = ui.steamvr_running != running || ui.steamvr_exit_seq != exit_seq;
            if diff {
                ui.steamvr_running = running;
                ui.steamvr_exit_seq = exit_seq;
            }
            diff
        };
        if changed {
            let ui = self.ui.borrow();
            broadcast_ui_state(&ui, &self.ui_listeners);
        }
    }

    pub(super) fn has_observers(&self) -> bool {
        !self.listeners.is_empty()
    }

    pub(super) fn poll(&mut self, immediate: bool) {
        self.sync_bvh_status();
        self.sync_steamvr_lifecycle();
        let now = Instant::now();
        if let Some(engine) = self.bridge.engine() {
            self.firmware.tick(
                engine,
                now,
                self.last_steamvr_running || self.ui.borrow().bvh_recording,
            );
            let attempt = engine.step_attempt_id();
            let missing = engine.native_hand_missing();
            let mut ui = self.ui.borrow_mut();
            if ui.step_attempt_id != attempt || ui.native_hand_missing != missing {
                ui.step_attempt_id = attempt;
                ui.native_hand_missing = missing;
                broadcast_ui_state(&ui, &self.ui_listeners);
            }
        }
        let delivered = if immediate {
            self.bridge.poll_now(now)
        } else {
            self.bridge.poll(now)
        };
        if delivered == 0 {
            return;
        }
        for (id, delta) in self
            .outbox
            .lock()
            .expect("overview outbox poisoned")
            .drain(..)
        {
            if let Some((listener, _)) = self.listeners.get(&id) {
                listener.post(delta);
            }
        }
    }

    pub(super) fn poll_interval(&self) -> Option<Duration> {
        self.bridge
            .engine()
            .is_some()
            .then(|| self.bridge.rate().interval())
    }
}

impl Drop for OverviewListeners {
    fn drop(&mut self) {
        self.wake_poll();
    }
}

#[derive(Clone, Copy)]
pub(super) enum UiCommand {
    BvhRecording(bool),
}

impl UiCommand {
    pub(super) fn from_command(command: &Command) -> Option<Self> {
        match command {
            Command::StartBvhRecording { .. } => Some(Self::BvhRecording(true)),
            Command::StopBvhRecording => Some(Self::BvhRecording(false)),
            _ => None,
        }
    }
}

// SolarXR discriminants are not ChecklistStep::bit() positions; three additional
// steps belong to platform integrations rather than the tracking core.
pub(super) const CHECKLIST_NAMES: [&str; 15] = [
    ChecklistStep::TrackersRestCalibration.name(),
    ChecklistStep::FullReset.name(),
    ChecklistStep::VrChatSettings.name(),
    "STEAMVR_DISCONNECTED",
    ChecklistStep::UnassignedHmd.name(),
    ChecklistStep::TrackerError.name(),
    ChecklistStep::NetworkProfilePublic.name(),
    ChecklistStep::MountingCalibration.name(),
    ChecklistStep::FeetMountingCalibration.name(),
    ChecklistStep::ContinuousCalibrationConfigured.name(),
    ChecklistStep::SteamVrHandsEnabled.name(),
    "STANDABLE_INSTALLED",
    ChecklistStep::VrChatOscTrackingDisabled.name(),
    ChecklistStep::MountingMethod.name(),
    "FIRMWARE_UPDATE",
];

pub(super) fn configured_sentry_dsn() -> Option<String> {
    std::env::var("DANGOFBT_SENTRY_DSN")
        .ok()
        .map(|raw| raw.trim().to_owned())
        .filter(|dsn| !dsn.is_empty())
        .or_else(|| {
            std::env::var("SLIMEVR_SENTRY_DSN")
                .ok()
                .map(|raw| raw.trim().to_owned())
                .filter(|dsn| !dsn.is_empty())
        })
}
