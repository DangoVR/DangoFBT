//! A low-rate, Stop-owned mirror. Never expose machine settings, a private
//! key, or the current invitation through a status push.
use std::collections::BTreeMap;
use std::io;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::DangoFbtEngineSession;
use dangofbt_host::hid_forward::{Forwarding, Mode, RedundancyPolicy};
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, blocking};
use serde::Deserialize;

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

/// Share the existing overview wakeups. With forwarding off, only explicit
/// actions, a new subscription or a permission change need a new snapshot.
#[derive(Default)]
pub(super) struct Subscribers {
    pub(super) listeners: BTreeMap<u64, Callback<JsonValue>>,
    previous: JsonValue,
    next: Option<Instant>,
}

impl Subscribers {
    pub(super) fn poll(
        &mut self,
        engine: &dangofbt_host::EngineHandle,
        now: Instant,
        immediate: bool,
    ) {
        if self.listeners.is_empty() || (!immediate && self.next.is_none_or(|due| now < due)) {
            return;
        }
        self.refresh(&engine.hid_forwarding(), now);
    }

    fn refresh(&mut self, svc: &Forwarding, now: Instant) {
        let mut status = svc.status();
        status.error = status.error.as_deref().map(user_error).map(str::to_owned);
        #[cfg(target_os = "android")]
        let (granted, battery_unrestricted, service_running) = (
            crate::android_platform::local_network_granted(),
            crate::android_platform::battery_optimization_ignored(),
            crate::android_platform::foreground_service_running(),
        );
        #[cfg(not(target_os = "android"))]
        let (granted, battery_unrestricted, service_running) = (true, true, true);
        self.next = if status.mode != Mode::Off || status.browsing {
            Some(now + Duration::from_millis(250))
        } else if !granted || !battery_unrestricted || !service_running {
            Some(now + Duration::from_secs(1))
        } else {
            None
        };
        if let Ok(mut value) = serde_json::to_value(status) {
            value["networkGranted"] = granted.into();
            value["batteryUnrestricted"] = battery_unrestricted.into();
            value["serviceRunning"] = service_running.into();
            if value != self.previous {
                for listener in self.listeners.values() {
                    listener.post(value.clone());
                }
                self.previous = value;
            }
        }
    }
}

impl DangoFbtEngineSession {
    pub(super) fn on_hid_forward_impl(
        &mut self,
        listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        let svc = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|e| e.hid_forwarding());
        let id = self.listener_id();
        {
            let hid = &mut self.overview.borrow_mut().hid;
            if let Some(svc) = svc {
                hid.refresh(&svc, Instant::now());
                listener.post(hid.previous.clone());
            }
            hid.listeners.insert(id, listener);
        }
        self.ensure_overview_poll(cx);
        let overview = Rc::downgrade(&self.overview);
        Stop::new(move || {
            if let Some(overview) = overview.upgrade() {
                overview.borrow_mut().hid.listeners.remove(&id);
            }
        })
    }

    pub(super) async fn hid_forward_impl(
        this: Instance<Self>,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        let action: Action =
            serde_json::from_value(action).map_err(|_| "Invalid HID action".to_owned())?;
        #[cfg(target_os = "android")]
        match action {
            Action::Permission => {
                crate::android_platform::forwarding_window(None).await?;
                return Ok(JsonValue::Null);
            }
            Action::BatteryOptimization => {
                crate::android_platform::request_battery_optimization().await?;
                return Ok(JsonValue::Null);
            }
            Action::Window { enabled } => {
                crate::android_platform::forwarding_window(Some(enabled)).await?;
                return Ok(JsonValue::Null);
            }
            _ => {}
        }
        let svc = this
            .with(|session| {
                session
                    .overview
                    .borrow()
                    .bridge
                    .engine()
                    .map(|e| e.hid_forwarding())
            })
            .ok_or("HID service unavailable")?;
        let target = svc.clone();
        let result = blocking(move || execute(&target, action))
            .await
            .map_err(|e| e.to_string())?;
        if !this.is_disposed() {
            this.with(|session| {
                session
                    .overview
                    .borrow_mut()
                    .hid
                    .refresh(&svc, Instant::now())
            });
        }
        result.map_err(|e| user_error(&e.to_string()).to_owned())
    }
}
