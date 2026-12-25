use std::collections::HashMap;
use std::fmt::Write;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, EphemeralOrigin, HardwareTrackerId, ImuModelKind, ProfileEpoch, TrackerIdentity,
    TrackerKey, TrackerStatus,
};
use dangofbt_native_core::ui_prefs::OverlayPreferences;
use dangofbt_overlay::{Prompt, Surface};
use dangofbt_state::{OverviewSnapshot, TrackerSummary};

use super::Panel;
use crate::guidance::{part_name, text};

const DEBOUNCE: Duration = Duration::from_secs(2);
const DWELL: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct Notifications {
    profile: Option<ProfileEpoch>,
    trackers: HashMap<TrackerKey, Tracker>,
    links: LinkAlerts,
    battery_muted: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum LinkAlerts {
    Off,
    #[default]
    NonHid,
    All,
}

impl LinkAlerts {
    fn allows(self, hid: bool) -> bool {
        match self {
            Self::Off => false,
            Self::NonHid => !hid,
            Self::All => true,
        }
    }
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
    hid: bool,
    armed: bool,
    link: Link,
    low: bool,
    alert: Option<(Alert, Instant)>,
}

impl Tracker {
    fn observe(
        &mut self,
        row: &TrackerSummary,
        now: Instant,
        links: LinkAlerts,
        battery_muted: bool,
    ) -> Option<Alert> {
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
                    if self.armed {
                        self.alert = Some((Alert::Disconnected, now + DWELL));
                    }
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
                    if self.armed {
                        self.alert = Some((Alert::Reconnected, now + DWELL));
                    }
                    Link::Online
                }
                _ => Link::Online,
            };
            if matches!(self.link, Link::Online) {
                self.armed = links.allows(self.hid);
            }
            let charging = row.battery_volts.is_some_and(|v| v > 4.3);
            let battery = row.battery_pct.filter(|v| (0.0..=1.0).contains(v));
            if battery.is_some_and(|v| v >= 0.25) {
                self.low = false;
            }
            if !charging && battery.is_some_and(|v| v <= 0.20) {
                if battery_muted {
                    self.low = true;
                } else if !self.low && matches!(self.link, Link::Online) && self.alert.is_none() {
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
    pub(super) fn set_preferences(&mut self, prefs: &OverlayPreferences) {
        let links = if !prefs.tracker_alerts {
            LinkAlerts::Off
        } else if prefs.hid_tracker_alerts {
            LinkAlerts::All
        } else {
            LinkAlerts::NonHid
        };
        let battery_muted = !prefs.low_battery_alerts;
        if links == self.links && battery_muted == self.battery_muted {
            return;
        }
        self.links = links;
        self.battery_muted = battery_muted;
        for state in self.trackers.values_mut() {
            let link_enabled = links.allows(state.hid);
            state.armed &= link_enabled;
            state.alert = state.alert.filter(|(alert, _)| match alert {
                Alert::LowBattery => !battery_muted,
                Alert::Disconnected | Alert::Reconnected => link_enabled,
            });
        }
    }

    pub(super) fn clear(&mut self) {
        self.trackers.clear();
    }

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
            let state = self.trackers.entry(row.key).or_insert_with(|| Tracker {
                hid: row.model_kind() == ImuModelKind::Hid,
                ..Tracker::default()
            });
            if let Some(alert) = state.observe(row, now, self.links, self.battery_muted) {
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
            surface: Surface::Notification,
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
            TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "hid.local".into(),
                sensor_index: 0,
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

    fn mixed_overview() -> OverviewSnapshot {
        let mut snapshot = overview();
        let udp = snapshot.trackers[0].clone();
        let mut legacy = udp.clone();
        legacy.key.slot = 1;
        legacy.identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
            wireless_addr: [1; 6],
        });
        let mut v3 = udp.clone();
        v3.key.slot = 2;
        v3.identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [2; 8],
        });
        snapshot.trackers = Box::new([udp, legacy, v3]);
        snapshot
    }

    fn prefs(tracker_alerts: bool, hid_tracker_alerts: bool) -> OverlayPreferences {
        OverlayPreferences {
            dashboard: true,
            guide: true,
            tracker_alerts,
            hid_tracker_alerts,
            low_battery_alerts: true,
            locale: "en".into(),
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
    fn default_links_exclude_both_hid_generations_but_keep_their_battery_alerts() {
        let mut snapshot = mixed_overview();
        let mut update = poll();
        assert!(update(&snapshot, 0, true).is_none());
        for row in &mut snapshot.trackers {
            row.status = TIMEOUT;
        }
        assert!(update(&snapshot, 1, true).is_none());
        let panel = update(&snapshot, 3, true).unwrap();
        assert_eq!(panel.prompt.title, "Disconnected");
        assert_eq!(panel.surface, Surface::Notification);
        assert!(panel.prompt.detail.ends_with("#1"));
        for row in &mut snapshot.trackers {
            row.status = OK;
        }
        assert!(update(&snapshot, 4, true).is_none());
        let panel = update(&snapshot, 6, true).unwrap();
        assert_eq!(panel.prompt.title, "Reconnected");
        assert!(panel.prompt.detail.ends_with("#1"));
        snapshot.trackers[1].battery_pct = Some(0.12);
        snapshot.trackers[2].battery_pct = Some(0.15);
        let panel = update(&snapshot, 7, true).unwrap();
        assert_eq!(panel.prompt.title, "Low battery");
        assert!(panel.prompt.detail.ends_with("#2 · 12%  +1"));
    }

    #[test]
    fn live_link_edits_dismiss_only_disabled_alerts_and_require_a_new_outage() {
        let mut snapshot = mixed_overview();
        let mut notifications = Notifications::default();
        let start = Instant::now();
        let mut update = |snapshot: &OverviewSnapshot, seconds, prefs: OverlayPreferences| {
            notifications.set_preferences(&prefs);
            notifications.update(snapshot, "en", start + Duration::from_secs(seconds), true)
        };
        let all = || prefs(true, true);
        let off = || prefs(false, true);
        assert!(update(&snapshot, 0, all()).is_none());
        for row in &mut snapshot.trackers {
            row.status = TIMEOUT;
        }
        assert!(update(&snapshot, 1, all()).is_none());
        let panel = update(&snapshot, 3, all()).unwrap();
        assert!(panel.prompt.detail.ends_with("#1  +2"));
        let panel = update(&snapshot, 4, prefs(true, false)).unwrap();
        assert!(panel.prompt.detail.ends_with("#1"));
        assert!(update(&snapshot, 5, off()).is_none());
        assert!(update(&snapshot, 6, all()).is_none());
        for row in &mut snapshot.trackers {
            row.status = OK;
        }
        assert!(update(&snapshot, 7, all()).is_none());
        assert!(update(&snapshot, 9, all()).is_none());
        snapshot.trackers[2].fallback_active = true;
        assert!(update(&snapshot, 10, all()).is_none());
        let panel = update(&snapshot, 12, all()).unwrap();
        assert_eq!(panel.prompt.title, "Disconnected");
        assert!(panel.prompt.detail.ends_with("#3"));
        snapshot.trackers[2].fallback_active = false;
        assert!(update(&snapshot, 13, all()).is_none());
        assert_eq!(
            update(&snapshot, 15, all()).unwrap().prompt.title,
            "Reconnected"
        );
        assert!(update(&snapshot, 16, prefs(true, false)).is_none());
    }

    #[test]
    fn master_off_keeps_hid_battery_and_does_not_replay_a_pending_disconnect() {
        let mut snapshot = mixed_overview();
        let mut notifications = Notifications::default();
        notifications.set_preferences(&prefs(false, true));
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        assert!(notifications.update(&snapshot, "en", at(0), true).is_none());
        snapshot.trackers[0].status = TIMEOUT;
        snapshot.trackers[1].status = TIMEOUT;
        snapshot.trackers[2].battery_pct = Some(0.16);
        for second in [1, 3] {
            let panel = notifications
                .update(&snapshot, "en", at(second), true)
                .unwrap();
            assert_eq!(panel.prompt.title, "Low battery");
            assert!(panel.prompt.detail.ends_with("#3 · 16%"));
        }
        notifications.set_preferences(&prefs(true, true));
        let panel = notifications.update(&snapshot, "en", at(4), true).unwrap();
        assert_eq!(panel.prompt.title, "Low battery");
        snapshot.trackers[0].status = OK;
        snapshot.trackers[1].status = OK;
        assert!(notifications.update(&snapshot, "en", at(6), true).is_none());
        assert!(notifications.update(&snapshot, "en", at(8), true).is_none());
    }

    #[test]
    fn battery_switch_dismisses_pending_alerts_and_rearms_only_after_recharge() {
        let mut snapshot = mixed_overview();
        let mut notifications = Notifications::default();
        let start = Instant::now();
        let mut update = |snapshot: &OverviewSnapshot, seconds, enabled| {
            notifications.set_preferences(&OverlayPreferences {
                low_battery_alerts: enabled,
                ..prefs(true, false)
            });
            notifications.update(snapshot, "en", start + Duration::from_secs(seconds), true)
        };
        assert!(update(&snapshot, 0, true).is_none());
        snapshot.trackers[1].battery_pct = Some(0.18);
        assert_eq!(
            update(&snapshot, 1, true).unwrap().prompt.title,
            "Low battery"
        );
        assert!(update(&snapshot, 2, false).is_none());
        snapshot.trackers[2].battery_pct = Some(0.17);
        snapshot.trackers[0].status = TIMEOUT;
        assert!(update(&snapshot, 3, false).is_none());
        assert_eq!(
            update(&snapshot, 5, false).unwrap().prompt.title,
            "Disconnected"
        );
        assert_eq!(
            update(&snapshot, 6, true).unwrap().prompt.title,
            "Disconnected"
        );
        assert!(update(&snapshot, 10, true).is_none());
        snapshot.trackers[2].battery_pct = Some(0.25);
        assert!(update(&snapshot, 11, true).is_none());
        snapshot.trackers[2].battery_pct = Some(0.20);
        let panel = update(&snapshot, 12, true).unwrap();
        assert_eq!(panel.prompt.title, "Low battery");
        assert!(panel.prompt.detail.ends_with("#3 · 20%"));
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
        assert_eq!(panel.surface, Surface::Notification);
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
