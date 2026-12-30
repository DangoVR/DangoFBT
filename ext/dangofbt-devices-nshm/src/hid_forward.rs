//! A low-rate, Stop-owned mirror for remote HID receiver forwarding. Never expose
//! machine settings, a private key, or the current invitation through a status push.

use std::collections::BTreeMap;
use std::io;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dangofbt_host::hid_forward::{Forwarding, Mode, RedundancyPolicy};
use dangofbt_native_core::runtime_singleton::{
    running_engine_handle, running_engine_with_generation,
};
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, blocking};
use serde::Deserialize;

use crate::{
    DeviceHubSession, JsonListener, PollWake, RuntimeChangeRegistration, wait_for_due_or_wake,
};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Action {
    Host {
        port: u16,
        name: String,
    },
    Relay {
        target: String,
        name: String,
    },
    Disable,
    Browse {
        enabled: bool,
    },
    CreateLink {
        address: String,
    },
    CancelLink,
    Confirm {
        id: String,
        approved: bool,
    },
    Revoke {
        fingerprint: String,
    },
    KeepAwake {
        enabled: bool,
    },
    Redundancy {
        mode: RedundancyPolicy,
    },
    #[cfg(target_os = "android")]
    Permission,
    #[cfg(target_os = "android")]
    BatteryOptimization,
    #[cfg(target_os = "android")]
    Window {
        enabled: bool,
    },
}

fn execute(svc: &Forwarding, action: Action) -> io::Result<JsonValue> {
    match action {
        Action::Host { port, name } => svc.host(port, &name)?,
        Action::Relay { target, name } => {
            let text = target.trim();
            if text.starts_with("dhid://") {
                svc.connect("", Some(text), &name)?
            } else {
                svc.connect(text, None, &name)?
            }
        }
        Action::Disable => svc.disable()?,
        Action::Browse { enabled } => svc.browse(enabled)?,
        Action::CreateLink { address } => return svc.pairing_link(&address).map(JsonValue::String),
        Action::CancelLink => svc.cancel_link()?,
        Action::Confirm { id, approved } => svc.confirm(&id, approved)?,
        Action::Revoke { fingerprint } => svc.revoke(&fingerprint)?,
        Action::KeepAwake { enabled } => svc.keep_awake(enabled)?,
        Action::Redundancy { mode } => svc.set_redundancy(mode)?,
        #[cfg(target_os = "android")]
        Action::Permission | Action::BatteryOptimization | Action::Window { .. } => {
            unreachable!("handled on Android main thread")
        }
    }
    Ok(JsonValue::Null)
}

// Give the UI stable translation keys for actionable pairing errors.
// Preserve OS diagnostics (for example a failed bind) verbatim.
fn user_error(message: &str) -> &str {
    match message {
        "HID pairing denied"
        | "HID pairing timed out"
        | "pairing link expired"
        | "pairing request expired" => "hid-forward-denied",
        "saved host fingerprint changed" => "hid-forward-pin-changed",
        "invalid HID pairing URI"
        | "missing host fingerprint"
        | "missing pairing secret"
        | "invalid pairing data"
        | "expected host:port or [IPv6]:port"
        | "invalid HID host address"
        | "invalid HID port"
        | "no usable HID host address" => "hid-forward-invalid-target",
        _ => message,
    }
}

fn status_json(svc: &Forwarding, now: Instant) -> (Option<Instant>, Option<JsonValue>) {
    let mut status = svc.status();
    status.error = status.error.as_deref().map(user_error).map(str::to_owned);
    #[cfg(target_os = "android")]
    let (granted, battery_unrestricted, service_running) =
        dangofbt_native_core::hooks::android_forwarding_permissions();
    #[cfg(not(target_os = "android"))]
    let (granted, battery_unrestricted, service_running) = (true, true, true);
    let next = if status.mode != Mode::Off || status.browsing {
        Some(now + Duration::from_millis(250))
    } else if !granted || !battery_unrestricted || !service_running {
        Some(now + Duration::from_secs(1))
    } else {
        None
    };
    let value = serde_json::to_value(status).ok().map(|mut value| {
        value["networkGranted"] = granted.into();
        value["batteryUnrestricted"] = battery_unrestricted.into();
        value["serviceRunning"] = service_running.into();
        value
    });
    (next, value)
}

/// Low-rate subscription table for remote HID forwarding snapshots.
#[derive(Default)]
pub(crate) struct Subscribers {
    pub(crate) listeners: BTreeMap<u64, JsonListener>,
    previous: JsonValue,
    attached_generation: Option<u64>,
    next: Option<Instant>,
    poll_running: bool,
    poll_wake: Arc<PollWake>,
}

impl Subscribers {
    pub(crate) fn wake(&self) {
        self.poll_wake.wake();
    }

    #[cfg(test)]
    pub(crate) fn wake_handle(&self) -> Arc<PollWake> {
        Arc::clone(&self.poll_wake)
    }

    fn detach(&mut self) {
        self.next = None;
        self.attached_generation = None;
        self.previous = JsonValue::Null;
    }

    pub(crate) fn poll_step(
        &mut self,
        attached: Option<(u64, &Forwarding)>,
        now: Instant,
        force_refresh: bool,
    ) {
        let Some((generation, svc)) = attached else {
            self.detach();
            return;
        };
        let reattached = self.attached_generation != Some(generation);
        if reattached {
            self.attached_generation = Some(generation);
            self.previous = JsonValue::Null;
        }
        self.poll(svc, now, force_refresh || reattached);
    }

    fn poll(&mut self, svc: &Forwarding, now: Instant, immediate: bool) {
        if self.listeners.is_empty() || (!immediate && self.next.is_none_or(|due| now < due)) {
            return;
        }
        self.refresh(svc, now);
    }

    fn refresh(&mut self, svc: &Forwarding, now: Instant) {
        let (next, value) = status_json(svc, now);
        self.next = next;
        if let Some(value) = value
            && value != self.previous
        {
            for listener in self.listeners.values() {
                listener.post(value.clone());
            }
            self.previous = value;
        }
    }
}

impl DeviceHubSession {
    pub(crate) fn hid_forward_snapshot_impl(&self) -> JsonValue {
        let Some(engine) = running_engine_handle() else {
            return JsonValue::Null;
        };
        status_json(&engine.hid_forwarding(), Instant::now())
            .1
            .unwrap_or(JsonValue::Null)
    }

    pub(crate) fn on_hid_forward_snapshot_impl(
        &mut self,
        listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        let attached = running_engine_with_generation()
            .map(|(generation, e)| (generation, e.hid_forwarding()));
        let id = self.listener_id();
        let spawn_wake = {
            let mut state = self.state.borrow_mut();
            let hid = &mut state.hid_forward;
            let listener = JsonListener::Callback(listener);
            if let Some((generation, svc)) = attached {
                if hid.attached_generation != Some(generation) {
                    hid.attached_generation = Some(generation);
                    hid.previous = JsonValue::Null;
                }
                hid.refresh(&svc, Instant::now());
                listener.post(hid.previous.clone());
            } else {
                hid.detach();
            }
            hid.listeners.insert(id, listener);
            hid.wake();
            if hid.poll_running {
                None
            } else {
                hid.poll_running = true;
                Some(Arc::clone(&hid.poll_wake))
            }
        };
        let state_weak = Rc::downgrade(&self.state);
        if let Some(wake) = spawn_wake {
            let task_state = state_weak.clone();
            let runtime_reg = RuntimeChangeRegistration::wake_on_change(&wake);
            cx.start(async move {
                let _runtime_reg = runtime_reg;
                loop {
                    let (due, wake, seq) = {
                        let Some(state) = task_state.upgrade() else {
                            break;
                        };
                        let mut state = state.borrow_mut();
                        let hid = &mut state.hid_forward;
                        if hid.listeners.is_empty() {
                            hid.poll_running = false;
                            break;
                        }
                        let wake = Arc::clone(&hid.poll_wake);
                        let seq = wake.seq();
                        match running_engine_with_generation() {
                            Some((generation, engine)) => {
                                let svc = engine.hid_forwarding();
                                hid.poll_step(Some((generation, &svc)), Instant::now(), false);
                            }
                            None => hid.detach(),
                        }
                        (hid.next, wake, seq)
                    };
                    wait_for_due_or_wake(due, &wake, seq).await;
                }
            });
        }
        Stop::new(move || {
            if let Some(state) = state_weak.upgrade() {
                let mut state = state.borrow_mut();
                state.hid_forward.listeners.remove(&id);
                if state.hid_forward.listeners.is_empty() {
                    state.hid_forward.next = None;
                    state.hid_forward.wake();
                }
            }
        })
    }

    pub(crate) async fn hid_forward_action_impl(
        this: Instance<Self>,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        let action: Action =
            serde_json::from_value(action).map_err(|_| "Invalid HID action".to_owned())?;
        #[cfg(target_os = "android")]
        match action {
            Action::Permission => {
                nsh_core::element::run_on_main_thread(|| {
                    dangofbt_native_core::hooks::forwarding_window_on_main_thread(None)
                })
                .await
                .map_err(|e| e.to_string())??;
                return Ok(JsonValue::Null);
            }
            Action::BatteryOptimization => {
                nsh_core::element::run_on_main_thread(
                    dangofbt_native_core::hooks::request_battery_optimization_on_main_thread,
                )
                .await
                .map_err(|e| e.to_string())??;
                return Ok(JsonValue::Null);
            }
            Action::Window { enabled } => {
                nsh_core::element::run_on_main_thread(move || {
                    dangofbt_native_core::hooks::forwarding_window_on_main_thread(Some(enabled))
                })
                .await
                .map_err(|e| e.to_string())??;
                return Ok(JsonValue::Null);
            }
            _ => {}
        }
        let svc = running_engine_handle()
            .map(|e| e.hid_forwarding())
            .ok_or("HID service unavailable")?;
        let target = svc.clone();
        let result = blocking(move || execute(&target, action))
            .await
            .map_err(|e| e.to_string())?;
        if !this.is_disposed() {
            this.with(|session| {
                let mut state = session.state.borrow_mut();
                let hid = &mut state.hid_forward;
                match running_engine_with_generation() {
                    Some((generation, engine)) => {
                        let svc = engine.hid_forwarding();
                        hid.poll_step(Some((generation, &svc)), Instant::now(), true);
                    }
                    None => hid.detach(),
                }
                hid.wake();
            });
        }
        result.map_err(|e| user_error(&e.to_string()).to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn user_error_maps_actionable_pairing_messages_to_stable_keys() {
        assert_eq!(user_error("HID pairing denied"), "hid-forward-denied");
        assert_eq!(
            user_error("saved host fingerprint changed"),
            "hid-forward-pin-changed"
        );
        assert_eq!(
            user_error("invalid HID pairing URI"),
            "hid-forward-invalid-target"
        );
        assert_eq!(
            user_error("Address already in use"),
            "Address already in use"
        );
    }

    #[test]
    fn action_deserialization_rejects_unknown_fields() {
        assert!(serde_json::from_value::<Action>(json!({"kind": "disable"})).is_ok());
        assert!(
            serde_json::from_value::<Action>(json!({"kind": "browse", "enabled": true})).is_ok()
        );
        assert!(
            serde_json::from_value::<Action>(
                json!({"kind": "browse", "enabled": true, "extra": 1})
            )
            .is_err()
        );
        assert!(serde_json::from_value::<Action>(json!({"kind": "unknown"})).is_err());
    }

    #[test]
    fn detached_poll_clears_deadline_without_spinning_and_wakes_with_fresh_snapshot_on_attach() {
        use std::future::Future;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};
        use std::task::{Context, Poll, Wake, Waker};
        use std::time::{SystemTime, UNIX_EPOCH};

        use dangofbt_host::{HostOptions, RunningServer};

        struct CountingWaker(AtomicUsize);
        impl Wake for CountingWaker {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
            fn wake_by_ref(self: &Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let start_server = |suffix: &str| {
            let dir = std::env::temp_dir().join(format!(
                "dangofbt-hid-forward-{suffix}-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let server = RunningServer::start(HostOptions {
                config_dir: dir.clone(),
                udp_tracker_port: 0,
                solarxr_ws_port: None,
                solarxr_ws_compat_port: None,
                enable_desktop_ipc: false,
                enable_hid: false,
                auto_allow_unknown_udp: false,
                enable_oscquery: false,
                bindings_provider_auto_start: false,
                bind_loopback_only: true,
            })
            .unwrap();
            (dir, server)
        };

        let (dir1, server1) = start_server("first");
        let (dir2, server2) = start_server("second");
        let svc1 = server1.handle().hid_forwarding();
        let svc2 = server2.handle().hid_forwarding();

        let pushed = Arc::new(Mutex::new(Vec::<JsonValue>::new()));
        let sink = Arc::clone(&pushed);
        let mut subscribers = Subscribers::default();
        subscribers.listeners.insert(
            1,
            JsonListener::Test(Box::new(move |value| {
                sink.lock().unwrap().push(value);
            })),
        );

        let now = Instant::now();
        subscribers.poll_step(Some((1, &svc1)), now, false);
        assert_eq!(subscribers.attached_generation, Some(1));
        assert_eq!(pushed.lock().unwrap().len(), 1);
        assert_eq!(pushed.lock().unwrap()[0]["mode"], "off");

        // Simulate an already-expired poll deadline from active forwarding before shutdown.
        subscribers.next = Some(now - Duration::from_secs(1));
        subscribers.poll_step(None, now, false);
        assert_eq!(
            subscribers.next, None,
            "detaching must clear any expired poll deadline"
        );
        assert_eq!(subscribers.attached_generation, None);

        let wake = Arc::clone(&subscribers.poll_wake);
        let seq = wake.seq();
        let wakes = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&wakes));
        let mut cx = Context::from_waker(&waker);
        let mut waiter = std::pin::pin!(wait_for_due_or_wake(subscribers.next, &wake, seq));

        // Must stay Pending instead of returning immediately in a spin loop.
        assert_eq!(waiter.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(wakes.0.load(Ordering::SeqCst), 0);

        // Runtime-change listener wakes the waiter via PollWake even from a background thread
        // (such as `blocking(shutdown_runtime)`).
        let runtime_reg = RuntimeChangeRegistration::wake_on_change(&wake);
        let bg_wake = Arc::clone(&wake);
        std::thread::spawn(move || bg_wake.wake()).join().unwrap();
        assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
        assert_eq!(waiter.as_mut().poll(&mut cx), Poll::Ready(()));
        drop(runtime_reg);

        // Attaching a new engine generation immediately pushes a fresh snapshot even when
        // `next` was `None` and the new status matches the prior engine's JSON.
        subscribers.poll_step(Some((2, &svc2)), Instant::now(), false);
        assert_eq!(subscribers.attached_generation, Some(2));
        assert_eq!(pushed.lock().unwrap().len(), 2);
        assert_eq!(pushed.lock().unwrap()[1]["mode"], "off");

        // Advancing directly from generation 2 to generation 3 without an intervening `None`
        // poll also resets `previous` and pushes an immediate snapshot.
        subscribers.poll_step(Some((3, &svc1)), Instant::now(), false);
        assert_eq!(subscribers.attached_generation, Some(3));
        assert_eq!(pushed.lock().unwrap().len(), 3);

        server1.shutdown().unwrap();
        server2.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir1);
        let _ = std::fs::remove_dir_all(&dir2);
    }
}
