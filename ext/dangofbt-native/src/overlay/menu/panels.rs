use dangofbt_domain::{TrackerIdentity, TrackerStatus};
use dangofbt_overlay::{Menu, Metric, Prompt};

use super::*;
use crate::nsh_exports::guidance::{self, Screen};
use crate::overlay::{Button, Panel};

fn battery(row: &TrackerSummary) -> Option<u8> {
    row.battery_pct
        .filter(|v| v.is_finite())
        .map(|v| (v.clamp(0.0, 1.0) * 100.0).round() as u8)
}

fn metrics(overview: &OverviewSnapshot, t: impl Fn(&str) -> String) -> Menu {
    let mut count = 0;
    let lowest = overview
        .trackers
        .iter()
        .filter(|row| connected(row))
        .filter_map(|row| {
            count += 1;
            battery(row)
        })
        .min();
    Menu {
        metrics: vec![
            Metric {
                label: t("overlay-connected"),
                value: count.to_string(),
            },
            Metric {
                label: t("overlay-unavailable"),
                value: (overview.trackers.len() - count).to_string(),
            },
            Metric {
                label: t("overlay-battery"),
                value: lowest.map_or_else(|| "—".into(), |value| format!("{value}%")),
            },
        ],
    }
}

fn tracker_prompt(engine: &EngineHandle, locale: &str, row: &TrackerSummary) -> Prompt {
    let t = |key| guidance::text(locale, key);
    let snapshot = engine.persistent_snapshot();
    let name = match &row.identity {
        TrackerIdentity::Persistent(id) => snapshot
            .devices()
            .tracker(id)
            .and_then(|cfg| cfg.custom_name.as_deref()),
        TrackerIdentity::Ephemeral { name, .. } => Some(name.as_ref()),
    }
    .filter(|name| !name.trim().is_empty())
    .or_else(|| row.hardware.as_ref()?.model.as_deref());
    let part = row.assigned_bone.map_or_else(
        || t("body_part-NONE"),
        |bone| guidance::part_name(locale, bone),
    );
    let title = format!("{}  #{}", name.unwrap_or(&part).trim(), row.key.slot + 1);
    let status = t(match row.status {
        TrackerStatus::Active(ActiveStatus::Ok) if row.fallback_active => "overlay-unavailable",
        TrackerStatus::Active(ActiveStatus::Ok) => "tracker-status-ok",
        TrackerStatus::Active(ActiveStatus::TimedOut) => "tracker-status-timed_out",
        TrackerStatus::Active(ActiveStatus::Sleeping) => "tracker-status-sleeping",
        TrackerStatus::Busy => "tracker-status-busy",
        TrackerStatus::Disconnected => "tracker-status-disconnected",
        TrackerStatus::Occluded => "tracker-status-occluded",
        TrackerStatus::Error => "tracker-status-error",
    });
    let mut detail = if name.is_some() {
        format!("{part} · {status}")
    } else {
        status
    };
    if let Some(value) = battery(row) {
        detail.push_str(&format!(" · {value}%"));
    }
    Prompt { title, detail }
}

impl MenuState {
    pub(in crate::overlay) fn panel(
        &self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        locale: &str,
        now: Instant,
    ) -> Panel {
        let overview = engine.overview_snapshot();
        let t = |key: &str| guidance::text(locale, key);
        let button = |action, key| Button {
            action,
            label: t(key),
        };
        let back = || button(Action::Back, "overlay-back");
        let calibrate = || button(Action::Calibrate, "overlay-calibrate");
        let resets = || button(Action::Resets, "overlay-resets");
        let mut panel = Panel::default();
        match self.0 {
            Page::Home => {
                panel.prompt.title = "DangoFBT".into();
                panel.prompt.detail = overview.active_user_profile.to_string();
                if busy(s) || overview.tracking_paused {
                    panel.prompt.detail.push_str(" · ");
                    panel.prompt.detail.push_str(&t(if busy(s) {
                        "overlay-calibration-active"
                    } else {
                        "overlay-tracking-paused"
                    }));
                }
                panel.menu = Some(metrics(&overview, t));
                panel.buttons = vec![calibrate(), resets(), button(Action::Exit, "overlay-close")];
                panel.tools = vec![
                    button(Action::Devices, "overlay-devices"),
                    button(Action::Results, "overlay-results"),
                    button(Action::Settings, "overlay-display"),
                ];
                if !busy(s) {
                    panel.tools.push(button(
                        Action::ToggleTracking,
                        if overview.tracking_paused {
                            "overlay-track-resume"
                        } else {
                            "overlay-track-pause"
                        },
                    ));
                }
            }
            Page::Devices(device) => {
                let total = overview.trackers.len();
                let i = device.index.min(total.saturating_sub(1));
                if let Some(row) = overview.trackers.get(i) {
                    panel.prompt = tracker_prompt(engine, locale, row);
                    if let Some((key, rssi)) = device.signal
                        && row.key == key
                        && connected(row)
                    {
                        panel.prompt.detail.push_str(&format!(" · {rssi} dBm"));
                    }
                    panel
                        .prompt
                        .detail
                        .push_str(&format!("\n{} / {total}", i + 1));
                    if i > 0 {
                        panel
                            .buttons
                            .push(button(Action::Previous, "overlay-previous"));
                    }
                    if i + 1 < total {
                        panel.buttons.push(button(Action::Next, "overlay-next"));
                    }
                } else {
                    panel.prompt = Prompt {
                        title: t("overlay-devices"),
                        detail: t("overlay-no-devices"),
                    };
                }
                panel.buttons.push(back());
            }
            Page::Calibrate => {
                panel.prompt.title = t("overlay-calibrate");
                panel.prompt.detail = overview.active_user_profile.to_string();
                panel.buttons = vec![
                    button(Action::Guided, Task::Guided.title()),
                    button(Action::Height, Task::Height.title()),
                    button(Action::AutoBone, Task::AutoBone.title()),
                ];
                panel.tools = vec![button(Action::Glove, Task::Open.title()), back()];
            }
            Page::Resets => {
                panel.prompt.title = t("overlay-resets");
                if let Some(key) = Task::Full.blocker(engine, &overview, s) {
                    panel.prompt.detail = t(key);
                } else {
                    panel.prompt.detail = t("step_mounting-stance");
                    panel.buttons = vec![
                        button(Action::FullReset, Task::Full.title()),
                        button(Action::YawReset, Task::Yaw.title()),
                    ];
                }
                panel.buttons.push(back());
            }
            Page::Preflight(task, epoch) => {
                panel.prompt.title = t(task.title());
                if epoch != overview.profile_epoch {
                    panel.prompt.detail = t("overlay-action-error");
                } else if let Some(key) = task.blocker(engine, &overview, s) {
                    panel.prompt.detail = t(key);
                    if key == "reset-error-mounting-need_full_reset" {
                        panel.buttons.push(resets());
                    }
                } else {
                    let (action, label, text) = match task {
                        Task::Open => (
                            Action::GloveOpen,
                            "glove_calibration-open",
                            "glove_calibration-prepare",
                        ),
                        Task::Fist => (
                            Action::GloveFist,
                            "glove_calibration-fist",
                            "glove_calibration-fist-hint",
                        ),
                        Task::Guided => (Action::Start, "overlay-start", "step_mounting-stance"),
                        Task::Height => (
                            Action::Start,
                            "overlay-start",
                            "calibration-height-measure_instructions",
                        ),
                        Task::AutoBone => (
                            Action::Start,
                            "overlay-start",
                            "calibration-autobone-preserve_height-label",
                        ),
                        Task::Full | Task::Yaw => unreachable!("resets start on the reset page"),
                    };
                    panel.prompt.detail = t(text);
                    panel.buttons.push(button(action, label));
                }
                panel.buttons.push(back());
            }
            Page::Countdown(task, _, deadline) => {
                let seconds = deadline.saturating_duration_since(now).as_secs_f32().ceil() as u32;
                let action = match task {
                    Task::Open => Action::GloveOpen,
                    Task::Fist => Action::GloveFist,
                    Task::Full => Action::FullReset,
                    Task::Yaw => Action::YawReset,
                    _ => unreachable!("measurements start without a menu countdown"),
                };
                panel = guidance::panel(s, locale, Screen::Countdown(action, seconds.max(1)))
                    .expect("countdown has a prompt");
                panel.prompt.detail = t(match task {
                    Task::Open => "glove_calibration-open-hint",
                    Task::Fist => "glove_calibration-fist-hint",
                    _ => task.title(),
                });
            }
            Page::Applied(epoch, target, _) => {
                panel.prompt.title = t("glove_calibration-title");
                panel.prompt.detail = if epoch != overview.profile_epoch {
                    t("overlay-action-error")
                } else if let Some(revision) = target
                    && overview.durable_revision < revision
                {
                    if engine.failed_save_revision() >= revision {
                        panel
                            .buttons
                            .push(button(Action::RetrySave, "overlay-retry-save"));
                        t("overlay-save-failed")
                    } else {
                        t("overlay-saving")
                    }
                } else {
                    if target.is_some() {
                        panel.prompt.title = t("overlay-saved");
                    }
                    t("glove_calibration-saved")
                };
                panel.buttons.push(button(Action::Home, "overlay-menu"));
            }
            Page::Feedback(title, detail) => {
                panel.prompt = Prompt {
                    title: t(title),
                    detail: t(detail),
                };
                panel.buttons = vec![calibrate(), resets(), button(Action::Home, "overlay-menu")];
            }
        }
        panel
    }
}
