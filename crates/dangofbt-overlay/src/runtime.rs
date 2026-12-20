//! SteamVR owns presentation and pointer input. The desktop owns navigation and commands.

#[cfg(any(windows, target_os = "linux"))]
use std::ffi::OsString;
#[cfg(any(windows, target_os = "linux"))]
use std::io::{self, BufReader, IsTerminal, Write};
#[cfg(any(windows, target_os = "linux"))]
use std::ops::ControlFlow;
#[cfg(any(windows, target_os = "linux"))]
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(any(windows, target_os = "linux"))]
use crate::{Click, Prompt, Update, desktop::Desktop, feed, panel, steamvr};
use crate::{ClientEvent, Motion, Panel, Surface};

#[cfg(any(windows, target_os = "linux"))]
mod body;

fn playback(motion: Option<Motion>, elapsed: Duration, animate: bool) -> Option<f32> {
    if !animate
        || matches!(motion, None | Some(Motion::Stand | Motion::Height(_)))
        || elapsed >= Duration::from_millis(4800)
    {
        return None;
    }
    Some((elapsed.as_secs_f32() * 30.0).floor() / 144.0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MirrorState {
    #[default]
    Closed,
    Visible,
    HoldingUntil(Instant),
}

#[derive(Default)]
struct Presentation {
    mirror: MirrorState,
    guide: bool,
    last_report: Option<Instant>,
}

impl Presentation {
    fn update(
        &mut self,
        now: Instant,
        surface: Surface,
        dashboard_visible: bool,
        window_visible: bool,
    ) -> Option<ClientEvent> {
        // A world-docked window and a calibration guide can both be visible.
        self.guide = !dashboard_visible && surface != Surface::Idle;
        let was_open = self.mirror != MirrorState::Closed;
        self.mirror = match (window_visible, self.mirror) {
            (true, _) => MirrorState::Visible,
            // SteamVR can briefly hide the main handle while moving it between docks.
            (false, MirrorState::Visible) => {
                MirrorState::HoldingUntil(now + Duration::from_millis(250))
            }
            (false, MirrorState::HoldingUntil(until)) if now < until => self.mirror,
            _ => MirrorState::Closed,
        };
        let dashboard_open = self.mirror != MirrorState::Closed;
        // The input thread can keep reading heartbeats while the renderer is blocked.
        let last = self.last_report.get_or_insert(now);
        if was_open == dashboard_open && now.duration_since(*last) < Duration::from_secs(1) {
            return None;
        }
        *last = now;
        Some(ClientEvent::Dashboard { dashboard_open })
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
}

#[cfg(any(windows, target_os = "linux"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Finished,
    SteamVrQuit,
}

#[cfg(any(windows, target_os = "linux"))]
fn live_update(
    quit_requested: bool,
    latest: Option<&Arc<Update>>,
) -> ControlFlow<Exit, &Arc<Update>> {
    match (quit_requested, latest) {
        (true, _) => ControlFlow::Break(Exit::SteamVrQuit),
        (false, None) => ControlFlow::Break(Exit::Finished),
        (false, Some(update)) => ControlFlow::Continue(update),
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn present(
    mut update: Arc<Update>,
    live: Option<feed::Subscription>,
    centered: bool,
    desktop_pid: Option<u32>,
) -> Result<Exit, String> {
    let mut desktop = desktop_pid.map(Desktop::new).transpose()?;
    let application = if live.is_some() {
        openvr_overlay::Application::Background
    } else {
        openvr_overlay::Application::Overlay
    };
    let Some(mut overlay) = steamvr::connect(
        application,
        centered || update.panel.surface == Surface::Centered,
        update.panel.placement,
        desktop.is_some(),
    )?
    else {
        return Ok(Exit::SteamVrQuit);
    };
    let mut view: Option<panel::PanelView> = None;
    let mut presentation = Presentation::default();
    let mut body = body::Body::default();
    let mut unavailable = !overlay.has_input();
    let mut started = Instant::now();
    let mut last_input = started;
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
    loop {
        let quit_requested = body.quit_requested(&overlay);
        let now = Instant::now();
        let mut changed = started;
        if let Some(feed) = &live {
            let next = {
                let slot = feed.lock().expect("overlay input lock");
                let latest = slot.as_ref().and_then(|f| {
                    changed = f.changed;
                    f.latest(now)
                });
                let value = match live_update(quit_requested, latest) {
                    ControlFlow::Break(exit) => return Ok(exit),
                    ControlFlow::Continue(value) => value,
                };
                (value.revision != update.revision).then(|| value.clone())
            };
            if let Some(next) = next {
                if next.panel.locale != update.panel.locale {
                    // NSH's text engine and controller capture belong to the old locale.
                    if view.is_some() {
                        overlay.hide_panel();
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
                update = next;
                focus_cancel_sent = false;
            }
        } else if quit_requested || now.duration_since(started) >= Duration::from_secs(timeout) {
            break;
        }
        let panel = &update.panel;
        let dashboard_visible = overlay.dashboard_visible();
        let window_visible = desktop.is_some() && overlay.dashboard_overlay_visible();
        let event = presentation.update(now, panel.surface, dashboard_visible, window_visible);
        if live.is_some()
            && let Some(report) = &event
        {
            send(report)?;
        }
        let mut wake = now + Duration::from_millis(80);
        if let Some(deadline) = body.present(&mut overlay, panel, dashboard_visible, changed)? {
            wake = wake.min(deadline);
        }
        if let Some(desktop) = &mut desktop {
            if presentation.mirror == MirrorState::Closed {
                // Retry a failed ClearOverlayTexture without touching the guide.
                overlay.clear_dashboard();
                if event.is_some() {
                    desktop.stop();
                }
            }
            if dashboard_visible || presentation.mirror != MirrorState::Closed {
                let (mouse, scroll) = overlay.dashboard_input(window_visible);
                if window_visible {
                    wake = wake.min(desktop.present(&mut overlay, mouse, scroll, now));
                } else if let MirrorState::HoldingUntil(until) = presentation.mirror {
                    desktop.cancel_input();
                    wake = wake.min(until);
                }
            }
        }
        if !presentation.guide {
            overlay.hide_panel();
            view = None;
            displayed = None;
            if !focus_cancel_sent && let Some(action) = panel.cancel_on_blur.as_ref() {
                send(&Click {
                    attempt: update.attempt,
                    revision: update.revision,
                    action,
                })?;
                focus_cancel_sent = true;
            }
            std::thread::park_timeout(wake.saturating_duration_since(Instant::now()));
            continue;
        }
        let interactive = panel.controls().next().is_some();
        if interactive {
            overlay.poll_input();
        }
        if displayed.is_none() {
            overlay.place(
                steamvr::geometry(
                    centered || panel.surface == Surface::Centered,
                    panel.placement,
                ),
                panel.placement.pinned,
            )?;
        }
        let view = match &mut view {
            Some(view) => view,
            None => {
                last_input = now;
                unavailable = !overlay.has_input();
                view.insert(panel::PanelView::open(&panel.locale)?)
            }
        };
        if displayed.is_some() && interactive {
            let rays = overlay.pointers(|uv| view.surface.hit(uv));
            let mut hands = rays.unwrap_or_default();
            if hands.iter().any(Option::is_some) {
                last_input = now;
            }
            let missing = !overlay.has_input()
                || now.duration_since(last_input) >= Duration::from_millis(500);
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
                if panel.motion.is_none() && panel.tools.is_empty() {
                    for ray in hands.iter_mut().flatten() {
                        ray.point = ray.point.filter(|[_, v]| {
                            *v * steamvr::HEIGHT as f32 >= steamvr::HEADROOM as f32
                        });
                    }
                }
                if let Some((hand, clicked)) = view.surface.point(hands, true) {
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
        view.surface.submit_if(&mut overlay, false, || {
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
        let until = (now + Duration::from_millis(poll)).min(wake);
        let wake = view
            .surface
            .deadline()
            .map_or(until, |next| next.min(until));
        std::thread::park_timeout(wake.saturating_duration_since(Instant::now()));
    }
    Ok(Exit::Finished)
}

/// Runs the overlay child with the arguments following `--overlay`.
#[cfg(any(windows, target_os = "linux"))]
pub fn run(args: &[OsString]) -> Result<Exit, String> {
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
            panel::PanelView::open(&panel.locale)?.preview(&panel, path.as_ref())?;
            Ok(Exit::Finished)
        }
        [mode, rest @ ..] if mode == "--show" => {
            let update = Update {
                attempt: 0,
                revision: 1,
                panel: example(rest)?,
            };
            present(Arc::new(update), None, centered, None)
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
                return present(update, Some(feed), centered, desktop_pid);
            }
            Ok(Exit::Finished)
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

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn only_steamvr_quit_stops_reconnection_even_if_the_feed_also_ended() {
        let update = Arc::new(Update {
            attempt: 1,
            revision: 1,
            panel: Panel::default(),
        });
        assert_eq!(live_update(false, None), ControlFlow::Break(Exit::Finished));
        assert_eq!(
            live_update(false, Some(&update)),
            ControlFlow::Continue(&update)
        );
        for latest in [None, Some(&update)] {
            assert_eq!(
                live_update(true, latest),
                ControlFlow::Break(Exit::SteamVrQuit)
            );
        }
    }

    #[test]
    fn floating_window_survives_dashboard_close_and_runs_alongside_the_guide() {
        let now = Instant::now();
        let mut display = Presentation::default();
        assert_eq!(
            display.update(now, Surface::Centered, true, true),
            Some(ClientEvent::Dashboard {
                dashboard_open: true
            })
        );
        assert!(!display.guide);
        for (dashboard, surface, guide) in [
            (false, Surface::Idle, false),
            (false, Surface::Centered, true),
            (false, Surface::Floating, true),
            (true, Surface::Floating, false),
            (false, Surface::Idle, false),
        ] {
            assert_eq!(display.update(now, surface, dashboard, true), None);
            assert_eq!(display.mirror, MirrorState::Visible);
            assert_eq!(display.guide, guide);
        }
    }

    #[test]
    fn brief_visibility_losses_keep_the_same_desktop_until_the_window_really_closes() {
        let start = Instant::now();
        let mut display = Presentation::default();
        let mut events = Vec::new();
        for (ms, dashboard, visible) in [
            (0, true, false),
            (10, true, true),
            (40, true, false),
            (60, true, true),
            (90, false, false),
            (180, false, true),
            (500, false, false),
            (730, false, false),
            (800, false, false),
            (900, true, false),
            (1000, true, true),
            (1100, true, false),
            (1400, true, false),
        ] {
            let now = start + Duration::from_millis(ms);
            if let Some(event) = display.update(now, Surface::Idle, dashboard, visible) {
                events.push((ms, event));
            }
            if !visible {
                assert_ne!(display.mirror, MirrorState::Visible);
            }
        }
        assert_eq!(
            events,
            [(10, true), (800, false), (1000, true), (1400, false)]
                .map(|(ms, dashboard_open)| (ms, ClientEvent::Dashboard { dashboard_open }))
        );
    }

    #[test]
    fn idle_guides_and_floating_windows_report_progress_without_switching_tabs() {
        let start = Instant::now();
        for (surface, open) in [
            (Surface::Idle, false),
            (Surface::Centered, false),
            (Surface::Floating, true),
        ] {
            let mut display = Presentation::default();
            display.update(start, surface, false, open);
            assert_eq!(
                display.update(start + Duration::from_millis(80), surface, false, open),
                None
            );
            assert_eq!(
                display.update(start + Duration::from_secs(1), surface, false, open),
                Some(ClientEvent::Dashboard {
                    dashboard_open: open
                })
            );
            assert_eq!(display.guide, surface != Surface::Idle);
        }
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
    fn guide_and_other_dashboard_tabs_never_restore_the_desktop() {
        let mut display = Presentation::default();
        for dashboard in [true, false] {
            assert_eq!(
                display.update(Instant::now(), Surface::Floating, dashboard, false),
                None
            );
            assert_eq!(display.guide, !dashboard);
            assert_eq!(display.mirror, MirrorState::Closed);
        }
    }
}
