use std::collections::HashMap;
use std::fmt::Write;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, EphemeralOrigin, HardwareTrackerId, ProfileEpoch, TrackerIdentity, TrackerKey,
    TrackerStatus,
};
use dangofbt_overlay::{Prompt, Surface};
use dangofbt_state::{OverviewSnapshot, TrackerSummary};

use super::Panel;
use crate::nsh_exports::guidance::{part_name, text};

const DEBOUNCE: Duration = Duration::from_secs(2);
const DWELL: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct Notifications {
    profile: Option<ProfileEpoch>,
    trackers: HashMap<TrackerKey, Tracker>,
}

#[derive(Clone, Copy, Default)]
enum Link {
    #[default]
    Unseen,
    Online,
    Losing(Instant),
    Offline,
    Recovering(Instant),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Alert {
    Reconnected,
    LowBattery,
    Disconnected,
}

#[derive(Default)]
struct Tracker {
    seen: bool,
    link: Link,
    low: bool,
    alert: Option<(Alert, Instant)>,
}

impl Tracker {
    fn observe(&mut self, row: &TrackerSummary, now: Instant) -> Option<Alert> {
        self.seen = true;
        let first = matches!(self.link, Link::Unseen);
        let online = row.status == TrackerStatus::Active(ActiveStatus::Ok) && !row.fallback_active;
        let lost = row.fallback_active
            || matches!(
                row.status,
                TrackerStatus::Disconnected | TrackerStatus::Active(ActiveStatus::TimedOut)
            );
        self.alert = self.alert.filter(|(_, until)| now < *until);
        if lost {
            self.link = match self.link {
                Link::Online => {
                    self.alert = None;
                    Link::Losing(now)
                }
                Link::Losing(since) if now.duration_since(since) >= DEBOUNCE => {
                    self.alert = Some((Alert::Disconnected, now + DWELL));
                    Link::Offline
                }
                Link::Recovering(_) => Link::Offline,
                link => link,
            };
        } else if online {
            self.link = match self.link {
                Link::Offline => {
                    self.alert = None;
                    Link::Recovering(now)
                }
                Link::Recovering(since) if now.duration_since(since) < DEBOUNCE => self.link,
                Link::Recovering(_) => {
                    self.alert = Some((Alert::Reconnected, now + DWELL));
                    Link::Online
                }
                _ => Link::Online,
            };
            let charging = row.battery_volts.is_some_and(|v| v > 4.3);
            let battery = row.battery_pct.filter(|v| (0.0..=1.0).contains(v));
            if battery.is_some_and(|v| v >= 0.25) {
                self.low = false;
            }
            if !charging && battery.is_some_and(|v| v <= 0.20) {
                if !self.low && matches!(self.link, Link::Online) && self.alert.is_none() {
                    self.low = true;
                    if !first {
                        self.alert = Some((Alert::LowBattery, now + DWELL));
                    }
                }
            } else if matches!(self.alert, Some((Alert::LowBattery, _))) {
                self.alert = None;
            }
        } else {
            self.alert = None;
            self.link = match self.link {
                Link::Losing(_) => Link::Online,
                Link::Recovering(_) => Link::Offline,
                link => link,
            };
        }
        self.alert.map(|(alert, _)| alert)
    }
}

impl Notifications {
    pub(super) fn update(
        &mut self,
        overview: &OverviewSnapshot,
        locale: &str,
        now: Instant,
        idle: bool,
    ) -> Option<Panel> {
        if self.profile.replace(overview.profile_epoch) != Some(overview.profile_epoch) {
            self.trackers.clear();
        }
        let mut selected = None;
        let mut count = 0;
        for row in &overview.trackers {
            if matches!(
                row.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. })
                    | TrackerIdentity::Ephemeral {
                        origin: EphemeralOrigin::Vmc | EphemeralOrigin::VrChatOsc,
                        ..
                    }
            ) {
                continue;
            }
            let state = self.trackers.entry(row.key).or_default();
            if let Some(alert) = state.observe(row, now) {
                match selected {
                    Some((current, _)) if current > alert => {}
                    Some((current, _)) if current == alert => count += 1,
                    _ => {
                        selected = Some((alert, row));
                        count = 1;
                    }
                }
            }
        }
        self.trackers
            .retain(|_, state| std::mem::take(&mut state.seen));
        if !idle {
            return None;
        }
        let (alert, row) = selected?;
        let title = text(
            locale,
            match alert {
                Alert::Disconnected => "settings-diagnostics-reason-disconnected",
                Alert::Reconnected => "settings-diagnostics-reason-reconnected",
                Alert::LowBattery => "overlay-low-battery",
            },
        );
        let name = row.assigned_bone.map_or_else(
            || text(locale, "body_part-NONE"),
            |bone| part_name(locale, bone),
        );
        let mut detail = format!("{name}  #{}", row.key.slot + 1);
        if alert == Alert::LowBattery {
            write!(detail, " · {:.0}%", row.battery_pct? * 100.0).unwrap();
        }
        if count > 1 {
            write!(detail, "  +{}", count - 1).unwrap();
        }
        Some(Panel {
            prompt: Prompt { title, detail },
            locale: locale.into(),
            surface: Surface::Floating,
            ..Panel::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Bone, Revision};
    use dangofbt_state::TrackerRegistry;

    const OK: TrackerStatus = TrackerStatus::Active(ActiveStatus::Ok);
    const TIMEOUT: TrackerStatus = TrackerStatus::Active(ActiveStatus::TimedOut);

    fn overview() -> OverviewSnapshot {
        let mut registry = TrackerRegistry::default();
        let key = registry.register(
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                wireless_addr: [1; 6],
            }),
            Revision(1),
        );
        let mut tracker = registry.get(key).unwrap().clone();
        tracker.status = OK;
        tracker.assigned_bone = Some(Bone::LeftFoot);
        tracker.battery_pct = Some(0.5);
        OverviewSnapshot {
            accepted_revision: Revision(1),
            applied_revision: Revision(1),
            durable_revision: Revision(1),
            profile_epoch: ProfileEpoch(1),
            active_settings_profile: "default".into(),
            active_user_profile: "default".into(),
            tracking_paused: false,
            continuous_calibration_bypassed: false,
            trackers: Box::new([tracker]),
            dongles: Box::default(),
            checklist_bits: 0,
            checklist_checking: false,
            last_reset: None,
        }
    }

    fn poll() -> impl FnMut(&OverviewSnapshot, u64, bool) -> Option<Panel> {
        let mut notifications = Notifications::default();
        let start = Instant::now();
        move |snapshot, seconds, idle| {
            notifications.update(snapshot, "en", start + Duration::from_secs(seconds), idle)
        }
    }

    #[test]
    fn only_stable_outages_and_recoveries_alert() {
        let mut snapshot = overview();
        let mut update = poll();
        snapshot.trackers[0].status = TrackerStatus::Disconnected;
        assert!(update(&snapshot, 0, true).is_none());
        assert!(update(&snapshot, 5, true).is_none());
        snapshot.trackers[0].status = OK;
        assert!(update(&snapshot, 6, true).is_none());
        snapshot.trackers[0].status = TIMEOUT;
        assert!(update(&snapshot, 7, true).is_none());
        snapshot.trackers[0].status = TrackerStatus::Active(ActiveStatus::Sleeping);
        assert!(update(&snapshot, 8, true).is_none());
        assert!(update(&snapshot, 11, true).is_none());
        snapshot.trackers[0].status = OK;
        assert!(update(&snapshot, 12, true).is_none());
        snapshot.trackers[0].status = TIMEOUT;
        assert!(update(&snapshot, 13, true).is_none());
        assert_eq!(
            update(&snapshot, 15, true).unwrap().prompt.title,
            "Disconnected"
        );
        snapshot.trackers[0].status = TrackerStatus::Disconnected;
        assert!(update(&snapshot, 20, true).is_none());
        snapshot.trackers[0].status = OK;
        assert!(update(&snapshot, 21, true).is_none());
        snapshot.trackers[0].status = TIMEOUT;
        assert!(update(&snapshot, 22, true).is_none());
        snapshot.trackers[0].status = OK;
        assert!(update(&snapshot, 23, true).is_none());
        assert_eq!(
            update(&snapshot, 25, true).unwrap().prompt.title,
            "Reconnected"
        );
        assert!(update(&snapshot, 30, true).is_none());
    }

    #[test]
    fn battery_alerts_ignore_charging_and_rearm_after_recharge() {
        let mut snapshot = overview();
        let mut update = poll();
        snapshot.trackers[0].battery_pct = Some(0.18);
        assert!(update(&snapshot, 0, true).is_none());
        snapshot.trackers[0].battery_pct = Some(0.21);
        assert!(update(&snapshot, 1, true).is_none());
        snapshot.trackers[0].battery_pct = Some(0.19);
        assert!(update(&snapshot, 2, true).is_none());
        snapshot.trackers[0].battery_pct = Some(0.35);
        assert!(update(&snapshot, 3, true).is_none());
        snapshot.trackers[0].battery_volts = Some(4.35);
        snapshot.trackers[0].battery_pct = Some(0.20);
        assert!(update(&snapshot, 4, true).is_none());
        snapshot.trackers[0].battery_volts = None;
        assert!(update(&snapshot, 5, false).is_none());
        let panel = update(&snapshot, 6, true).unwrap();
        assert_eq!(panel.prompt.title, "Low battery");
        assert!(panel.prompt.detail.contains("#1 · 20%"));
        assert_eq!(panel.surface, Surface::Floating);
        assert!(panel.buttons.is_empty() && panel.tools.is_empty());
        assert!(update(&snapshot, 10, true).is_none());
        snapshot.trackers[0].battery_pct = Some(0.16);
        assert!(update(&snapshot, 11, true).is_none());
    }

    #[test]
    fn busy_time_counts_toward_expiry_and_profile_switch_drops_pending_alerts() {
        let mut snapshot = overview();
        let mut update = poll();
        assert!(update(&snapshot, 0, false).is_none());
        snapshot.trackers[0].status = TrackerStatus::Disconnected;
        assert!(update(&snapshot, 1, false).is_none());
        assert!(update(&snapshot, 3, false).is_none());
        assert!(update(&snapshot, 12, true).is_none());
        snapshot.trackers[0].status = OK;
        assert!(update(&snapshot, 13, true).is_none());
        assert_eq!(
            update(&snapshot, 15, true).unwrap().prompt.title,
            "Reconnected"
        );
        snapshot.profile_epoch = ProfileEpoch(2);
        assert!(update(&snapshot, 16, true).is_none());
    }

    #[test]
    fn virtual_devices_do_not_raise_alerts() {
        for identity in [
            TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "head".into(),
            }),
            TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::Vmc,
                name: "waist".into(),
            },
        ] {
            let mut update = poll();
            let mut snapshot = overview();
            snapshot.trackers[0].identity = identity;
            assert!(update(&snapshot, 0, true).is_none());
            snapshot.trackers[0].battery_pct = Some(0.1);
            assert!(update(&snapshot, 1, true).is_none());
            snapshot.trackers[0].status = TIMEOUT;
            assert!(update(&snapshot, 2, true).is_none());
            assert!(update(&snapshot, 4, true).is_none());
        }
    }
}
