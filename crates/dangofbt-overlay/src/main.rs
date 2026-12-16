//! SteamVR owns presentation and pointer input. The desktop owns navigation and commands.

#[cfg(any(windows, target_os = "linux"))]
mod demonstration;
#[cfg(any(windows, target_os = "linux", test))]
mod feed;
#[cfg(windows)]
mod guide;
#[cfg(target_os = "linux")]
mod linux_render;
#[cfg(any(windows, target_os = "linux"))]
mod openvr;
#[cfg(any(windows, target_os = "linux", test))]
mod pointer;
#[cfg(windows)]
mod render;
#[cfg(target_os = "linux")]
use linux_render as render;

#[cfg(any(windows, target_os = "linux"))]
use std::io::{self, BufReader, IsTerminal, Write};
#[cfg(any(windows, target_os = "linux", test))]
use std::time::Duration;
#[cfg(any(windows, target_os = "linux"))]
use std::time::Instant;

#[cfg(any(windows, target_os = "linux"))]
use dangofbt_overlay::{Click, Prompt, Surface, Update};
#[cfg(any(windows, target_os = "linux", test))]
use dangofbt_overlay::{Motion, Panel, SystemEvent};

#[cfg(any(windows, target_os = "linux", test))]
fn phase(motion: Option<Motion>, elapsed: Duration, animate: bool) -> f32 {
    if !animate
        || matches!(motion, None | Some(Motion::Stand | Motion::Height(_)))
        || elapsed >= Duration::from_millis(4800)
    {
        return 0.5;
    }
    // The desktop plays one 4.8 s example, then holds the representative pose.
    (elapsed.as_secs_f32() * 30.0).floor() / 144.0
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

#[cfg(any(windows, target_os = "linux", test))]
fn visible_panel(panel: &Panel, unavailable: bool) -> std::borrow::Cow<'_, Panel> {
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

#[cfg(any(windows, target_os = "linux", test))]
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
fn present(
    mut update: Update,
    live: Option<feed::Subscription>,
    centered: bool,
    dashboard: bool,
) -> Result<(), String> {
    let mut overlay = openvr::Overlay::connect(
        centered || update.panel.surface == Surface::Centered,
        update.panel.placement,
        dashboard,
    )?;
    #[cfg(windows)]
    let adapter = overlay.adapter_index()?;
    #[cfg(target_os = "linux")]
    let adapter = 0;
    let mut renderer = render::Renderer::new(adapter)?;
    let mut tab_open = false;
    let mut unavailable = update.panel.surface != Surface::Dashboard && !overlay.has_input();
    let mut scene = renderer.prepare(&visible_panel(&update.panel, unavailable))?;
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
    let mut slot = 0;
    let mut pointer = pointer::Pointer::default();
    let mut previous = None;
    let mut focus_cancel_sent = false;
    let mut hovered = None;
    while !overlay.quit_requested() {
        let now = Instant::now();
        let toggle = overlay.menu_pressed();
        let open = overlay.dashboard_open();
        let mouse = overlay.dashboard_ray();
        if let Some(event) = dashboard_event(tab_open, open, overlay.dashboard_visible()) {
            tab_open = open;
            pointer = pointer::Pointer::default();
            hovered = None;
            previous = None;
            send(&event)?;
        }
        if dashboard && toggle && !overlay.dashboard_visible() {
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
                if next.panel.buttons != update.panel.buttons
                    || next.panel.tools != update.panel.tools
                    || next.panel.motion != update.panel.motion
                    || next.panel.placement != update.panel.placement
                    || next.panel.surface != update.panel.surface
                    || next.panel.menu.is_some() != update.panel.menu.is_some()
                {
                    pointer = pointer::Pointer::default();
                    hovered = None;
                }
                if next.panel.motion != update.panel.motion {
                    started = now;
                    animate = autoplay;
                }
                if next.panel.surface != update.panel.surface {
                    overlay.hide();
                    previous = None;
                    last_input = now;
                    unavailable = next.panel.surface != Surface::Dashboard && !overlay.has_input();
                }
                if next.panel.surface != Surface::Dashboard {
                    overlay.place(
                        next.panel.placement,
                        centered || next.panel.surface == Surface::Centered,
                    )?;
                }
                update = next;
                scene = renderer.prepare(&visible_panel(&update.panel, unavailable))?;
                focus_cancel_sent = false;
            }
        } else if now.duration_since(started) >= Duration::from_secs(timeout) {
            break;
        }
        let panel = &update.panel;
        let in_tab = dashboard && panel.surface == Surface::Dashboard;
        if in_tab && !tab_open {
            std::thread::park_timeout(Duration::from_millis(50));
            continue;
        }
        let interactive = panel.controls().next().is_some();
        let mut cursor = pointer::Cursor::default();
        if previous.is_some() && interactive {
            let rays = if in_tab {
                Some([mouse, None])
            } else {
                overlay.pointers(panel)
            };
            let hands = rays.unwrap_or_default();
            if hands.iter().any(Option::is_some) {
                last_input = now;
            }
            let missing = !in_tab
                && (!overlay.has_input()
                    || now.duration_since(last_input) >= Duration::from_millis(500));
            if missing != unavailable {
                unavailable = missing;
                pointer = pointer::Pointer::default();
                scene = renderer.prepare(&visible_panel(panel, unavailable))?;
            }
            let (tips, click) = pointer.sample(hands, panel);
            cursor = tips;
            if in_tab {
                // SteamVR already draws the pointing ray and its tip.
                cursor.points = [None; 2];
            } else if panel.motion.is_none() && panel.tools.is_empty() {
                cursor.points = tips
                    .points
                    .map(|point| point.filter(|&[_, y]| y >= pointer::HEADROOM));
            }
            let target = tips.hand.zip(tips.hover);
            if (click.is_some() || target != hovered)
                && let Some(hand) = if in_tab {
                    tips.hand.and_then(|_| overlay.dashboard_hand())
                } else {
                    tips.hand
                }
            {
                overlay.pulse(hand, click.is_some());
            }
            hovered = target;
            let action = if (rays.is_none() || unavailable) && !focus_cancel_sent {
                focus_cancel_sent = true;
                panel.cancel_on_blur.as_ref()
            } else {
                click
                    .and_then(|i| panel.controls().nth(i))
                    .map(|button| &button.action)
            };
            if let Some(action) = action {
                if panel.replay.as_ref() == Some(action) {
                    started = now;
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
        }
        let pose = phase(
            update.panel.motion,
            now.saturating_duration_since(started),
            animate,
        );
        let frame = (update.revision, pose, cursor, unavailable);
        if previous != Some(frame) {
            let texture = renderer.draw(&scene, slot, pose, cursor)?;
            // Device, model or font initialization can outlast a cue or cancellation.
            if let Some(feed) = &live {
                let guard = feed.lock().expect("overlay input lock");
                if guard
                    .as_ref()
                    .and_then(|f| f.latest(Instant::now()))
                    .is_none_or(|u| u.revision != update.revision)
                {
                    continue;
                }
            }
            overlay.submit(texture, in_tab)?;
            slot = (slot + 1) % 3;
            previous = Some(frame);
        }
        let poll = if !interactive && update.panel.motion.is_none() {
            100
        } else {
            16
        };
        std::thread::park_timeout(Duration::from_millis(poll).saturating_sub(now.elapsed()));
    }
    Ok(())
}

#[cfg(any(windows, target_os = "linux"))]
fn run() -> Result<(), String> {
    use std::ffi::OsString;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let centered = args.first().is_some_and(|arg| arg == "--centered");
    let dashboard = args.first().is_some_and(|arg| arg == "--dashboard");
    let args = &args[usize::from(centered || dashboard)..];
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
            let mut renderer = render::Renderer::new(0)?;
            let scene = renderer.prepare(&example(rest)?)?;
            let image = renderer.draw(&scene, 0, 0.5, pointer::Cursor::default())?;
            #[cfg(windows)]
            {
                renderer.save_preview(&image, path.as_ref())
            }
            #[cfg(target_os = "linux")]
            {
                render::save_preview(image, path.as_ref())
            }
        }
        [mode, rest @ ..] if mode == "--show" => {
            let update = Update {
                attempt: 0,
                revision: 1,
                panel: example(rest)?,
            };
            present(update, None, centered, false)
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
                present(update, Some(feed), centered, dashboard)?;
            }
            Ok(())
        }
        _ => Err(
            "usage: dangofbt-overlay [--centered | --dashboard] [--preview FILE.png | --show] [TITLE DETAIL]"
                .into(),
        ),
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("SteamVR guidance: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() -> std::process::ExitCode {
    eprintln!("The SteamVR overlay requires Windows or Linux.");
    std::process::ExitCode::FAILURE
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
        assert_eq!(phase(step, early, true), 0.25);
        assert_eq!(phase(step, early, false), 0.5);
        assert_eq!(phase(Some(Motion::Stand), early, true), 0.5);
        assert_eq!(phase(step, Duration::from_millis(4800), true), 0.5);
        assert_eq!(phase(step, Duration::from_secs(7), true), 0.5);
    }
}
