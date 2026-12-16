//! SteamVR presents the current calibration. Only the desktop can change it.

#[cfg(any(windows, test))]
mod feed;
#[cfg(windows)]
mod guide;
#[cfg(windows)]
mod openvr;
#[cfg(any(windows, test))]
mod pointer;
#[cfg(windows)]
mod render;

#[cfg(windows)]
use std::io::{self, BufReader, IsTerminal, Write};
#[cfg(any(windows, test))]
use std::time::{Duration, Instant};

#[cfg(any(windows, test))]
use dangofbt_overlay::{Action, Motion, Panel};
#[cfg(windows)]
use dangofbt_overlay::{Click, Prompt, Update};

#[cfg(any(windows, test))]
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

#[cfg(any(windows, test))]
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

#[cfg(any(windows, test))]
fn command(action: Action, started: &mut Instant, now: Instant) -> Option<Action> {
    if action == Action::Replay {
        *started = now;
        None
    } else {
        Some(action)
    }
}

#[cfg(windows)]
fn present(
    mut update: Update,
    live: Option<feed::Subscription>,
    centered: bool,
) -> Result<(), String> {
    let mut overlay = openvr::Overlay::connect(centered, update.panel.placement)?;
    let mut renderer = render::Renderer::new(overlay.adapter_index()?)?;
    let mut unavailable = !overlay.has_input();
    let mut scene = renderer.prepare(&visible_panel(&update.panel, unavailable))?;
    let mut started = Instant::now();
    let mut last_input = started;
    let timeout = if update.panel.controls().next().is_none() {
        10
    } else {
        30
    };
    let autoplay = animations_enabled();
    let mut animate = autoplay;
    let mut slot = 0;
    let mut pointer = pointer::Pointer::default();
    let mut previous = None;
    let mut focus_cancel_sent = false;
    while !overlay.quit_requested() {
        let now = Instant::now();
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
                    || (next.panel.prompt != update.panel.prompt
                        && !next.panel.offers(Action::Cancel))
                {
                    pointer = pointer::Pointer::default();
                }
                if next.panel.motion != update.panel.motion {
                    started = now;
                    animate = autoplay;
                }
                overlay.place(next.panel.placement)?;
                update = next;
                scene = renderer.prepare(&visible_panel(&update.panel, unavailable))?;
                focus_cancel_sent = false;
            }
        } else if now.duration_since(started) >= Duration::from_secs(timeout) {
            break;
        }
        let interactive = update.panel.controls().next().is_some();
        let mut cursor = pointer::Cursor::default();
        if previous.is_some() && interactive {
            let rays = overlay.pointers();
            let hands = rays.unwrap_or_default();
            if hands.iter().any(Option::is_some) {
                last_input = now;
            }
            let missing = !overlay.has_input()
                || now.duration_since(last_input) >= Duration::from_millis(500);
            if missing != unavailable {
                unavailable = missing;
                pointer = pointer::Pointer::default();
                scene = renderer.prepare(&visible_panel(&update.panel, unavailable))?;
            }
            let (tips, mut click) = pointer.sample(hands, &update.panel);
            cursor = tips;
            if update.panel.motion.is_none() && update.panel.tools.is_empty() {
                cursor.points = tips
                    .points
                    .map(|point| point.filter(|&[_, y]| y >= pointer::HEADROOM));
            }
            if (rays.is_none() || unavailable)
                && !focus_cancel_sent
                && update.panel.offers(Action::Cancel)
            {
                click = Some(Action::Cancel);
                focus_cancel_sent = true;
            }
            if let Some(action) = click {
                let Some(action) = command(action, &mut started, now) else {
                    animate = true;
                    continue;
                };
                let msg = Click {
                    attempt: update.attempt,
                    revision: update.revision,
                    action,
                };
                let mut out = io::stdout().lock();
                serde_json::to_writer(&mut out, &msg).map_err(|e| e.to_string())?;
                out.write_all(b"\n")
                    .and_then(|()| out.flush())
                    .map_err(|e| e.to_string())?;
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
            overlay.submit(texture)?;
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

#[cfg(windows)]
fn run() -> Result<(), String> {
    use std::ffi::OsString;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let centered = args.first().is_some_and(|arg| arg == "--centered");
    let args = &args[usize::from(centered)..];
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
            renderer.save_preview(&image, path.as_ref())
        }
        [mode, rest @ ..] if mode == "--show" => {
            let update = Update {
                attempt: 0,
                revision: 1,
                panel: example(rest)?,
            };
            present(update, None, centered)
        }
        [] if !io::stdin().is_terminal() => {
            let feed = feed::subscribe(BufReader::new(io::stdin()))
                .map_err(|err| format!("reading the calibration prompt: {err}"))?;
            let first = feed
                .lock()
                .expect("overlay input lock")
                .as_ref()
                .and_then(|f| f.latest(Instant::now()))
                .cloned();
            if let Some(update) = first {
                present(update, Some(feed), centered)?;
            }
            Ok(())
        }
        _ => Err(
            "usage: dangofbt-overlay [--centered] [--preview FILE.png | --show] [TITLE DETAIL]"
                .into(),
        ),
    }
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("SteamVR guidance: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("SteamVR guidance requires Windows and Direct3D 11.");
    std::process::ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_is_local_but_repeating_a_measurement_goes_to_the_host() {
        let mut start = Instant::now();
        let now = start + Duration::from_secs(8);
        assert_eq!(command(Action::Replay, &mut start, now), None);
        assert_eq!(phase(Some(Motion::Bend), now - start, true), 0.0);
        assert_eq!(
            command(Action::RepeatMotion, &mut start, now),
            Some(Action::RepeatMotion)
        );
    }

    #[test]
    fn missing_input_hides_controls_without_losing_the_guidance() {
        let mut panel: Panel = serde_json::from_str(r#"{"prompt":{"title":"Bend","detail":"Slowly"},"motion":"Bend","buttons":[{"action":"Exit","label":"Exit"}]}"#).unwrap();
        panel.input_hint = "Use the desktop".into();
        let hint = visible_panel(&panel, true);
        assert_eq!(hint.motion, panel.motion);
        assert_eq!(hint.prompt, panel.prompt);
        assert!(!hint.offers(Action::Exit));
        assert!(visible_panel(&panel, false).offers(Action::Exit));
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
