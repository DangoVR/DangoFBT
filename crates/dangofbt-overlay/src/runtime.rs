//! SteamVR owns presentation and pointer input. The desktop owns navigation and commands.

#[cfg(any(windows, target_os = "linux"))]
use std::ffi::OsString;
#[cfg(any(windows, target_os = "linux"))]
use std::io::{self, BufReader, IsTerminal, Write};
use std::time::Duration;
#[cfg(any(windows, target_os = "linux"))]
use std::time::Instant;

#[cfg(any(windows, target_os = "linux"))]
use crate::{Click, Prompt, Update, desktop::Desktop, feed, panel, steamvr};
use crate::{Motion, Panel, Surface, SystemEvent};

fn playback(motion: Option<Motion>, elapsed: Duration, animate: bool) -> Option<f32> {
    if !animate
        || matches!(motion, None | Some(Motion::Stand | Motion::Height(_)))
        || elapsed >= Duration::from_millis(4800)
    {
        return None;
    }
    Some((elapsed.as_secs_f32() * 30.0).floor() / 144.0)
}

fn panel_visible(panel: &Panel, tab_open: bool, dashboard_visible: bool) -> bool {
    if panel.surface == Surface::Dashboard {
        // The host publishes an empty dashboard panel between sessions.
        tab_open
            && (!panel.prompt.title.is_empty()
                || panel.controls().next().is_some()
                || panel.motion.is_some())
    } else {
        !dashboard_visible
    }
}

#[cfg(windows)]
fn animations_enabled() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = windows::core::BOOL::default();
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL to the supplied address.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut enabled).cast()),
            Default::default(),
        )
        .is_ok()
            && enabled.as_bool()
    }
}

pub(super) fn visible_panel(panel: &Panel, unavailable: bool) -> std::borrow::Cow<'_, Panel> {
    if unavailable && !panel.input_hint.is_empty() {
        std::borrow::Cow::Owned(Panel {
            prompt: panel.prompt.clone(),
            motion: panel.motion,
            placement: panel.placement,
            input_hint: panel.input_hint.clone(),
            locale: panel.locale.clone(),
            ..Panel::default()
        })
    } else {
        std::borrow::Cow::Borrowed(panel)
    }
}

fn dashboard_event(was_open: bool, open: bool, visible: bool) -> Option<SystemEvent> {
    match (was_open, open) {
        (false, true) => Some(SystemEvent::DashboardOpened),
        (true, false) if visible => Some(SystemEvent::DashboardTabLeft),
        (true, false) => Some(SystemEvent::DashboardClosed),
        _ => None,
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn send(event: &impl serde::Serialize) -> Result<(), String> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, event).map_err(|e| e.to_string())?;
    out.write_all(b"\n")
        .and_then(|()| out.flush())
        .map_err(|e| e.to_string())
}

#[cfg(any(windows, target_os = "linux"))]
pub(super) fn controls_changed(old: &Update, new: &Update) -> bool {
    let (a, b) = (&old.panel, &new.panel);
    old.attempt != new.attempt
        || a.buttons != b.buttons
        || a.tools != b.tools
        || a.motion != b.motion
        || a.placement != b.placement
        || a.surface != b.surface
        || a.menu.is_some() != b.menu.is_some()
}

#[cfg(any(windows, target_os = "linux"))]
fn present(
    mut update: Update,
    live: Option<feed::Subscription>,
    centered: bool,
    desktop_pid: Option<u32>,
) -> Result<(), String> {
    let dashboard = desktop_pid.is_some();
    let mut overlay = steamvr::connect(
        centered || update.panel.surface == Surface::Centered,
        update.panel.placement,
        dashboard,
    )?;
    let mut view: Option<panel::PanelView> = None;
    let mut tab_open = false;
    let mut unavailable = update.panel.surface != Surface::Dashboard && !overlay.has_input();
    let mut started = Instant::now();
    let mut last_input = started;
    let desktop = desktop_pid.and_then(|pid| {
        Desktop::new(pid)
            .inspect_err(|error| eprintln!("Dashboard capture: {error}"))
            .ok()
    });
    let mut mirror = None;
    let mut retry_at = started;
    let timeout = if update.panel.controls().next().is_none() {
        10
    } else {
        30
    };
    #[cfg(windows)]
    let autoplay = animations_enabled();
    #[cfg(target_os = "linux")]
    let autoplay = true;
    let mut animate = autoplay;
    let mut displayed = None;
    let mut focus_cancel_sent = false;
    while !overlay.quit_requested() {
        let now = Instant::now();
        let toggle =
            (dashboard || update.panel.controls().next().is_some()) && overlay.poll_input();
        let visible = overlay.dashboard_visible();
        let open = dashboard && visible && overlay.dashboard_active();
        let (mouse, scroll) = if visible || tab_open {
            overlay.dashboard_input(open)
        } else {
            (None, 0.0)
        };
        if let Some(event) = dashboard_event(tab_open, open, visible) {
            tab_open = open;
            retry_at = now;
            if mirror.is_some() {
                overlay.hide();
                mirror = None;
            }
            displayed = None;
            if let Some(view) = &mut view {
                view.surface.cancel_input();
            }
            send(&event)?;
        }
        if dashboard && toggle && !visible {
            send(&SystemEvent::ToggleMenu)?;
        }
        if let Some(feed) = &live {
            let next = {
                let slot = feed.lock().expect("overlay input lock");
                let Some(value) = slot.as_ref().and_then(|f| f.latest(now)) else {
                    break;
                };
                (value.revision != update.revision).then(|| value.clone())
            };
            if let Some(next) = next {
                if next.panel.locale != update.panel.locale {
                    // NSH's text engine and controller capture belong to the old locale.
                    if view.is_some() {
                        overlay.hide();
                        view = None;
                    }
                    displayed = None;
                } else if controls_changed(&update, &next) {
                    displayed = None;
                    if let Some(view) = &mut view {
                        view.surface.cancel_input();
                    }
                }
                if next.panel.motion != update.panel.motion || next.attempt != update.attempt {
                    started = now;
                    animate = autoplay;
                }
                if next.panel.surface != update.panel.surface {
                    overlay.hide();
                    mirror = None;
                    if let Some(view) = &mut view {
                        view.surface.suspend();
                    }
                    last_input = now;
                    unavailable = next.panel.surface != Surface::Dashboard && !overlay.has_input();
                }
                if next.panel.surface != Surface::Dashboard
                    && (next.panel.placement != update.panel.placement
                        || next.panel.surface != update.panel.surface)
                {
                    overlay.place(
                        steamvr::geometry(
                            centered || next.panel.surface == Surface::Centered,
                            next.panel.placement,
                        ),
                        next.panel.placement.pinned,
                    )?;
                }
                update = next;
                focus_cancel_sent = false;
            }
        } else if now.duration_since(started) >= Duration::from_secs(timeout) {
            break;
        }
        let panel = &update.panel;
        let in_tab = dashboard && panel.surface == Surface::Dashboard;
        if live.is_some() && !panel_visible(panel, tab_open, visible) {
            if view.is_some() || mirror.is_some() {
                overlay.hide();
                view = None;
                mirror = None;
                displayed = None;
            }
            if !in_tab
                && !focus_cancel_sent
                && let Some(action) = panel.cancel_on_blur.as_ref()
            {
                send(&Click {
                    attempt: update.attempt,
                    revision: update.revision,
                    action,
                })?;
                focus_cancel_sent = true;
            }
            std::thread::park_timeout(Duration::from_millis(80));
            continue;
        }
        if let Some(desktop) = &desktop
            && tab_open
            && in_tab
        {
            if mirror.is_none() && now >= retry_at && !mouse.is_some_and(|ray| ray.down) {
                match desktop.open(&overlay) {
                    Ok(session) => mirror = Some(session),
                    Err(_) => retry_at = now + Duration::from_secs(1),
                }
            }
            if let Some(session) = &mut mirror {
                match session.present(&mut overlay, mouse, scroll) {
                    Ok(next) if session.showing() || view.is_none() => {
                        view = None;
                        displayed = None;
                        std::thread::park_timeout(next.saturating_duration_since(Instant::now()));
                        continue;
                    }
                    Ok(_) => {}
                    Err(error) => {
                        eprintln!("Dashboard capture: {error}");
                        if session.showing() {
                            overlay.hide();
                        }
                        mirror = None;
                        retry_at = Instant::now() + Duration::from_secs(2);
                    }
                }
            }
        }
        let interactive = panel.controls().next().is_some();
        let view = match &mut view {
            Some(view) => view,
            None => view.insert(panel::PanelView::open(&panel.locale)?),
        };
        if displayed.is_some() && interactive {
            let rays = if in_tab {
                Some([mouse, None])
            } else {
                overlay.pointers(|uv| view.surface.hit(uv))
            };
            let mut hands = rays.unwrap_or_default();
            if hands.iter().any(Option::is_some) {
                last_input = now;
            }
            let missing = !in_tab
                && (!overlay.has_input()
                    || now.duration_since(last_input) >= Duration::from_millis(500));
            if missing != unavailable {
                unavailable = missing;
                view.surface.cancel_input();
            }
            if (rays.is_none() || unavailable)
                && !focus_cancel_sent
                && let Some(action) = panel.cancel_on_blur.as_ref()
            {
                focus_cancel_sent = true;
                send(&Click {
                    attempt: update.attempt,
                    revision: update.revision,
                    action,
                })?;
            }
            if !unavailable {
                if !in_tab
                    && panel.motion.is_none()
                    && panel.tools.is_empty()
                    && panel.menu.is_none()
                {
                    for ray in hands.iter_mut().flatten() {
                        ray.point = ray.point.filter(|[_, v]| {
                            *v * steamvr::HEIGHT as f32 >= steamvr::HEADROOM as f32
                        });
                    }
                }
                if let Some((hand, clicked)) = view.surface.point(hands, !in_tab)
                    && let Some(hand) = if in_tab {
                        overlay.dashboard_hand()
                    } else {
                        Some(hand)
                    }
                {
                    overlay.pulse(hand, clicked);
                }
            }
        }

        let key = (update.revision, unavailable);
        if displayed != Some(key) {
            view.update(&visible_panel(panel, unavailable))?;
        }
        let playing = playback(
            panel.motion,
            now.saturating_duration_since(started),
            animate,
        );
        view.guide.set(panel.motion, playing.unwrap_or(0.5))?;
        // A cold device, font or model load can outlast the prompt.
        let mut stale = false;
        view.surface.submit_if(&mut overlay, in_tab, || {
            stale = live.as_ref().is_some_and(|feed| {
                feed.lock()
                    .expect("overlay input lock")
                    .as_ref()
                    .and_then(|f| f.latest(Instant::now()))
                    .is_none_or(|u| u.revision != update.revision)
            });
            !stale
        })?;
        if stale {
            view.discard_input();
            displayed = None;
            continue;
        }
        displayed = Some(key);
        if let Some(action) = view.selection(panel)
            && !unavailable
        {
            if panel.replay.as_ref() == Some(&action) {
                started = Instant::now();
                animate = true;
                continue;
            }
            send(&Click {
                attempt: update.attempt,
                revision: update.revision,
                action,
            })?;
            if live.is_none() {
                break;
            }
        }
        let poll = if interactive {
            16
        } else if playing.is_some() {
            33
        } else {
            100
        };
        let until = now + Duration::from_millis(poll);
        let wake = view
            .surface
            .deadline()
            .map_or(until, |next| next.min(until));
        std::thread::park_timeout(wake.saturating_duration_since(Instant::now()));
    }
    Ok(())
}

/// Runs the overlay child with the arguments following `--overlay`.
#[cfg(any(windows, target_os = "linux"))]
pub fn run(args: &[OsString]) -> Result<(), String> {
    let centered = args.first().is_some_and(|arg| arg == "--centered");
    let desktop_pid = match args {
        [mode, flag, pid] if mode == "--dashboard" && flag == "--desktop-pid" => Some(
            pid.to_str()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|pid| *pid != 0)
                .ok_or("invalid desktop PID")?,
        ),
        _ => None,
    };
    let args = if desktop_pid.is_some() {
        &args[3..]
    } else {
        &args[usize::from(centered)..]
    };
    let example = |args: &[OsString]| match args {
        [title, detail] => Ok(Panel {
            prompt: Prompt {
                title: title.to_string_lossy().into_owned(),
                detail: detail.to_string_lossy().into_owned(),
            },
            ..Panel::default()
        }),
        [] if !io::stdin().is_terminal() => {
            serde_json::from_reader(io::stdin().lock()).map_err(|e| e.to_string())
        }
        _ => Err("provide TITLE DETAIL or a panel on stdin".to_owned()),
    };
    match args {
        [mode, path, rest @ ..] if mode == "--preview" => {
            let panel = example(rest)?;
            panel::PanelView::open(&panel.locale)?.preview(&panel, path.as_ref())
        }
        [mode, rest @ ..] if mode == "--show" => {
            let update = Update {
                attempt: 0,
                revision: 1,
                panel: example(rest)?,
            };
            present(update, None, centered, None)
        }
        [] if !io::stdin().is_terminal() => {
            let feed = feed::subscribe(BufReader::new(io::stdin()))
                .map_err(|err| format!("reading overlay panel: {err}"))?;
            let first = feed
                .lock()
                .expect("overlay input lock")
                .as_ref()
                .and_then(|f| f.latest(Instant::now()))
                .cloned();
            if let Some(update) = first {
                present(update, Some(feed), centered, desktop_pid)?;
            }
            Ok(())
        }
        _ => Err(
            "usage: DangoFBT --overlay --dashboard --desktop-pid PID | DangoFBT --overlay [--centered] [--preview FILE.png | --show] [TITLE DETAIL]"
                .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dismissing_the_dashboard_can_start_a_pending_measurement() {
        assert_eq!(
            dashboard_event(false, true, true),
            Some(SystemEvent::DashboardOpened)
        );
        assert_eq!(
            dashboard_event(true, false, true),
            Some(SystemEvent::DashboardTabLeft)
        );
        assert_eq!(
            dashboard_event(true, false, false),
            Some(SystemEvent::DashboardClosed)
        );
        assert_eq!(dashboard_event(false, false, false), None);
    }

    #[test]
    fn missing_input_hides_controls_without_losing_the_guidance() {
        let mut panel: Panel = serde_json::from_str(r#"{"prompt":{"title":"Bend","detail":"Slowly"},"motion":"Bend","buttons":[{"action":"Exit","label":"Exit"}]}"#).unwrap();
        panel.input_hint = "Use the desktop".into();
        let hint = visible_panel(&panel, true);
        assert_eq!(hint.motion, panel.motion);
        assert_eq!(hint.prompt, panel.prompt);
        assert!(!hint.offers("Exit".into()));
        assert!(visible_panel(&panel, false).offers("Exit".into()));
    }

    #[test]
    fn guide_plays_once_and_restores_the_key_pose() {
        let step = Some(Motion::Step);
        let early = Duration::from_millis(1200);
        assert_eq!(playback(step, early, true), Some(0.25));
        assert_eq!(playback(step, early, false), None);
        assert_eq!(playback(Some(Motion::Stand), early, true), None);
        assert_eq!(playback(step, Duration::from_millis(4800), true), None);
        assert_eq!(playback(step, Duration::from_secs(7), true), None);
    }

    #[test]
    fn standby_and_other_tabs_never_present_the_previous_panel() {
        let mut panel = Panel {
            surface: Surface::Dashboard,
            ..Panel::default()
        };
        assert!(!panel_visible(&panel, true, true));
        panel.prompt.title = "Reset".into();
        assert!(panel_visible(&panel, true, true));
        assert!(!panel_visible(&panel, false, true));
        assert!(!panel_visible(&panel, false, false));
        panel.surface = Surface::Centered;
        assert!(!panel_visible(&panel, false, true));
        assert!(panel_visible(&panel, false, false));
    }
}
