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
use crate::{
    Click, Prompt, Update,
    desktop::{Desktop, FloatingInput},
    feed, panel, steamvr,
};
use crate::{ClientEvent, Motion, Panel, Surface};

const MIRROR_HOLD: Duration = Duration::from_millis(400);
const BLUR_CANCEL_DEBOUNCE: Duration = Duration::from_millis(500);
const DISPLAY_SETTLE: Duration = Duration::from_millis(250);

#[derive(Default)]
struct DisplayState {
    pushed: Option<((u64, bool), Instant)>,
    displayed: Option<(u64, bool)>,
}

impl DisplayState {
    fn clear(&mut self) {
        self.pushed = None;
        self.displayed = None;
    }

    fn needs_push(&self, key: (u64, bool)) -> bool {
        self.pushed.is_none_or(|(pushed, _)| pushed != key)
    }

    fn mark_pushed(&mut self, key: (u64, bool), now: Instant) {
        self.pushed = Some((key, now));
    }

    fn is_displayed(&self) -> bool {
        self.displayed.is_some()
    }

    #[cfg(test)]
    fn is_current(&self, key: (u64, bool)) -> bool {
        self.displayed == Some(key)
    }

    fn observe_submit(&mut self, key: (u64, bool), submitted: bool, now: Instant) {
        if submitted {
            self.displayed = Some(key);
        } else if let Some((pushed, at)) = self.pushed
            && pushed == key
            && now.saturating_duration_since(at) >= DISPLAY_SETTLE
        {
            self.displayed = Some(key);
        }
    }

    fn settle_deadline(&self, key: (u64, bool)) -> Option<Instant> {
        if self.displayed == Some(key) {
            return None;
        }
        let (pushed, at) = self.pushed?;
        (pushed == key).then_some(at + DISPLAY_SETTLE)
    }
}

#[derive(Default)]
struct BlurCancel {
    lost_since: Option<Instant>,
    sent: bool,
}

impl BlurCancel {
    fn reset(&mut self) {
        self.lost_since = None;
        self.sent = false;
    }

    fn fire_now(&mut self) -> bool {
        if self.sent {
            return false;
        }
        self.sent = true;
        true
    }

    fn sample(&mut self, focused: bool, now: Instant) -> bool {
        if focused {
            self.lost_since = None;
            return false;
        }
        if self.sent {
            return false;
        }
        let since = *self.lost_since.get_or_insert(now);
        if now.duration_since(since) >= BLUR_CANCEL_DEBOUNCE {
            self.sent = true;
            return true;
        }
        false
    }
}

#[cfg(any(windows, target_os = "linux"))]
mod body;

fn playback(motion: Option<Motion>, elapsed: Duration, animate: bool) -> Option<f32> {
    if !animate {
        return None;
    }
    let motion = motion?;
    let duration = match motion {
        Motion::Stand | Motion::Height(_) => return None,
        Motion::Step => 2.8_f64,
        Motion::Heels => 2.2_f64,
        Motion::Bend | Motion::Arms | Motion::Lean | Motion::ReachLeft | Motion::ReachRight => {
            2.4_f64
        }
        Motion::MeasureLegFloor
        | Motion::MeasureLegKnee
        | Motion::MeasureLegHip
        | Motion::MeasureArmsForward
        | Motion::MeasureArmsBent => 2.6_f64,
        Motion::MeasureArms => 2.8_f64,
    };
    let steps = (duration * 30.0).round().max(1.0);
    let step = (elapsed.as_secs_f64() * 30.0).floor().rem_euclid(steps);
    Some((step / steps) as f32)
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
            (false, MirrorState::Visible) => MirrorState::HoldingUntil(now + MIRROR_HOLD),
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
fn panel_content_changed(old: &Update, new: &Update) -> bool {
    let (a, b) = (&old.panel, &new.panel);
    controls_changed(old, new)
        || a.prompt != b.prompt
        || a.input_hint != b.input_hint
        || a.locale != b.locale
        || a.replay != b.replay
        || a.cancel_on_blur != b.cancel_on_blur
}

#[cfg(any(windows, target_os = "linux"))]
fn panel_is_stale(current: &Update, latest: Option<&Arc<Update>>) -> bool {
    latest.is_none_or(|next| {
        controls_changed(current, next) || next.panel.locale != current.panel.locale
    })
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
    #[cfg(windows)]
    let session = live
        .is_some()
        .then(|| crate::session::SessionWatcher::start(std::thread::current()));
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
    let mut display_state = DisplayState::default();
    let mut panel_revision = update.revision;
    let mut placed_surface: Option<(Surface, crate::Placement)> = None;
    let mut blur_cancel = BlurCancel::default();
    let mut floating_input = FloatingInput::default();
    loop {
        #[cfg(windows)]
        if session
            .as_ref()
            .is_some_and(crate::session::SessionWatcher::is_ending)
        {
            return Ok(Exit::Finished);
        }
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
                if panel_content_changed(&update, &next) {
                    panel_revision = next.revision;
                }
                if next.panel.locale != update.panel.locale {
                    // NSH's text engine and controller capture belong to the old locale.
                    if view.is_some() {
                        overlay.hide_panel();
                        view = None;
                    }
                    display_state.clear();
                    placed_surface = None;
                } else if controls_changed(&update, &next) {
                    display_state.clear();
                    if let Some(view) = &mut view {
                        view.surface.cancel_input();
                    }
                }
                if next.panel.motion != update.panel.motion || next.attempt != update.attempt {
                    started = now;
                    animate = autoplay;
                }
                update = next;
                blur_cancel.reset();
            }
        } else if quit_requested || now.duration_since(started) >= Duration::from_secs(timeout) {
            break;
        }
        let panel = &update.panel;
        let dashboard_visible = overlay.dashboard_visible();
        let window_visible = desktop.is_some() && overlay.dashboard_overlay_visible();
        let floating_mirror = desktop.is_some() && overlay.dashboard_floating_visible();
        let event = presentation.update(now, panel.surface, dashboard_visible, window_visible);
        if live.is_some()
            && let Some(report) = &event
        {
            send(report)?;
        }
        let mut wake = now + Duration::from_millis(80);
        let interactive = panel.controls().next().is_some();
        if (presentation.guide && interactive) || floating_mirror {
            overlay.poll_input();
        }
        let mut guide_hits = [false; 2];
        if !presentation.guide {
            overlay.hide_panel();
            view = None;
            display_state.clear();
            placed_surface = None;
            if let Some(action) = panel.cancel_on_blur.as_ref()
                && blur_cancel.fire_now()
            {
                send(&Click {
                    attempt: update.attempt,
                    revision: update.revision,
                    action,
                })?;
            }
        } else {
            let placement_key = (panel.surface, panel.placement);
            if placed_surface != Some(placement_key) {
                overlay.place(
                    steamvr::geometry(
                        centered || panel.surface == Surface::Centered,
                        panel.placement,
                    ),
                    panel.placement.pinned,
                )?;
                placed_surface = Some(placement_key);
            }
            let view = match &mut view {
                Some(view) => view,
                None => {
                    last_input = now;
                    unavailable = !overlay.has_input();
                    display_state.clear();
                    view.insert(panel::PanelView::open(&panel.locale)?)
                }
            };
            if display_state.is_displayed() && interactive {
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
                if let Some(action) = panel.cancel_on_blur.as_ref()
                    && blur_cancel.sample(rays.is_some() && !unavailable, now)
                {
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
                    for (slot, ray) in guide_hits.iter_mut().zip(&hands) {
                        *slot = ray.is_some_and(|r| r.point.is_some());
                    }
                    if let Some((hand, clicked)) = view.surface.point(hands, true) {
                        overlay.pulse(hand, clicked);
                    }
                }
            }
        }

        let mut surface_hits =
            if presentation.guide && (!display_state.is_displayed() || unavailable) {
                [true; 2]
            } else {
                guide_hits
            };

        if let Some(desktop) = &mut desktop {
            if presentation.mirror == MirrorState::Closed {
                // Retry a failed ClearOverlayTexture without touching the guide.
                overlay.clear_dashboard();
                floating_input.reset();
                if event.is_some() {
                    desktop.stop(now);
                }
            }
            if dashboard_visible || presentation.mirror != MirrorState::Closed {
                if window_visible && !floating_mirror {
                    floating_input.reset();
                    let (mouse, scroll) = overlay.dashboard_input(true);
                    wake = wake.min(desktop.present(&mut overlay, mouse, scroll, None, now));
                } else if floating_mirror {
                    let _ = overlay.dashboard_input(false);
                    // The guided panel always takes hand priority over a floated dashboard tab
                    // so one trigger pull never clicks both surfaces when they overlap.
                    let floating = overlay.dashboard_floating_rays().map(|mut hands| {
                        for ((hand, hit), surface_hit) in
                            hands.iter_mut().zip(guide_hits).zip(&mut surface_hits)
                        {
                            if hit {
                                if let Some(sample) = hand {
                                    sample.ray.point = None;
                                    sample.scroll = 0.0;
                                }
                            } else if hand.is_some_and(|sample| sample.ray.point.is_some()) {
                                *surface_hit = true;
                            }
                        }
                        hands
                    });
                    let sample = floating_input.sample(floating, now);
                    if let Some((hand, clicked)) = sample.haptic {
                        overlay.pulse(hand, clicked);
                    }
                    wake = wake.min(desktop.present(
                        &mut overlay,
                        sample.ray,
                        sample.scroll,
                        sample.cursor,
                        now,
                    ));
                } else if let MirrorState::HoldingUntil(until) = presentation.mirror {
                    let _ = overlay.dashboard_input(false);
                    floating_input.reset();
                    desktop.cancel_input();
                    wake = wake.min(until);
                } else {
                    let _ = overlay.dashboard_input(false);
                }
            }
        }

        if let Some(deadline) = body.present(
            &mut overlay,
            panel,
            dashboard_visible,
            changed,
            surface_hits,
        )? {
            wake = wake.min(deadline);
        }

        if !presentation.guide {
            std::thread::park_timeout(wake.saturating_duration_since(Instant::now()));
            continue;
        }
        let view = view.as_mut().expect("opened guide panel");
        let key = (panel_revision, unavailable);
        if display_state.needs_push(key) {
            view.update(&visible_panel(panel, unavailable))?;
            display_state.mark_pushed(key, now);
        }
        let playing = playback(
            panel.motion,
            now.saturating_duration_since(started),
            animate,
        );
        if view.guide.set(panel.motion, playing)? {
            view.surface.wait_for_gpu_frame();
        }
        // A cold device, font or model load can outlast the prompt.
        let mut stale = false;
        let submitted = view.surface.submit_if(&mut overlay, false, || {
            stale = live.as_ref().is_some_and(|feed| {
                let slot = feed.lock().expect("overlay input lock");
                let latest = slot.as_ref().and_then(|f| f.latest(Instant::now()));
                panel_is_stale(&update, latest)
            });
            !stale
        })?;
        if stale {
            view.discard_input();
            display_state.clear();
            continue;
        }
        display_state.observe_submit(key, submitted, now);
        if let Some(deadline) = display_state.settle_deadline(key) {
            wake = wake.min(deadline);
        }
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
            (false, Surface::Notification, true),
            (true, Surface::Notification, false),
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
            (880, false, false),
            (950, false, false),
            (1050, true, false),
            (1150, true, true),
            (1250, true, false),
            (1700, true, false),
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
            [(10, true), (950, false), (1150, true), (1700, false)]
                .map(|(ms, dashboard_open)| (ms, ClientEvent::Dashboard { dashboard_open }))
        );
    }

    #[test]
    fn blur_cancel_ignores_brief_input_glitches_and_fires_after_sustained_loss() {
        let start = Instant::now();
        let mut blur = BlurCancel::default();
        assert!(!blur.sample(false, start));
        assert!(!blur.sample(false, start + Duration::from_millis(250)));
        // Recovering focus cancels the pending blur timer.
        assert!(!blur.sample(true, start + Duration::from_millis(300)));
        assert!(!blur.sample(false, start + Duration::from_millis(400)));
        assert!(!blur.sample(false, start + Duration::from_millis(850)));
        assert!(blur.sample(false, start + Duration::from_millis(900)));
        // Fires at most once per revision until reset.
        assert!(!blur.sample(false, start + Duration::from_millis(1200)));
        blur.reset();
        assert!(blur.fire_now());
        assert!(!blur.fire_now());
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
    fn guide_loops_smoothly_and_uses_keyframe_when_animations_are_disabled() {
        let step = Some(Motion::Step);
        let mid = Duration::from_millis(1400);
        let mid_phase = playback(step, mid, true).unwrap();
        assert!((mid_phase - 0.5).abs() < 0.02, "mid_phase={mid_phase}");
        assert_eq!(playback(step, mid, false), None);
        assert_eq!(playback(Some(Motion::Stand), mid, true), None);
        // Continues smoothly past 4.8 s instead of freezing mid-stride.
        assert!(playback(step, Duration::from_millis(4800), true).is_some());
        assert!(playback(step, Duration::from_secs(7), true).is_some());
        assert!(playback(Some(Motion::MeasureArms), mid, true).is_some());
        assert!(playback(Some(Motion::MeasureArmsForward), mid, true).is_some());
        assert!(playback(Some(Motion::MeasureArmsBent), mid, true).is_some());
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

    #[test]
    fn display_state_settles_unchanged_revisions_without_starving_input() {
        let start = Instant::now();
        let mut state = DisplayState::default();
        let key1 = (1, false);
        assert!(state.needs_push(key1));
        state.mark_pushed(key1, start);
        state.observe_submit(key1, true, start);
        assert!(state.is_displayed());
        assert!(state.is_current(key1));
        assert_eq!(state.settle_deadline(key1), None);

        // A stale bounce or non-visual revision that emits no frame settles after DISPLAY_SETTLE.
        state.clear();
        let key2 = (2, false);
        state.mark_pushed(key2, start);
        state.observe_submit(key2, false, start + Duration::from_millis(120));
        assert!(!state.is_displayed());
        assert_eq!(state.settle_deadline(key2), Some(start + DISPLAY_SETTLE));
        state.observe_submit(key2, false, start + DISPLAY_SETTLE);
        assert!(state.is_displayed());
        assert!(state.is_current(key2));
        assert_eq!(state.settle_deadline(key2), None);
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn body_only_revisions_do_not_mark_panel_submission_stale() {
        let current = Update {
            attempt: 0,
            revision: 10,
            panel: Panel {
                surface: Surface::Centered,
                prompt: Prompt {
                    title: "Measure legs".into(),
                    detail: "Touch knee".into(),
                },
                motion: Some(Motion::MeasureLegKnee),
                body: Some(crate::BodyFrame {
                    sample: 1,
                    allow_with_panel: true,
                    ..crate::BodyFrame::default()
                }),
                ..Panel::default()
            },
        };
        let mut body_tick = current.clone();
        body_tick.revision = 11;
        body_tick.panel.body.as_mut().unwrap().sample = 2;
        let body_tick = Arc::new(body_tick);
        assert!(!panel_is_stale(&current, Some(&body_tick)));

        let mut text_change = (*body_tick).clone();
        text_change.revision = 12;
        text_change.panel.prompt.detail = "Tilt 4°".into();
        let text_change = Arc::new(text_change);
        assert!(!panel_is_stale(&current, Some(&text_change)));

        let mut step_change = (*text_change).clone();
        step_change.revision = 13;
        step_change.panel.motion = Some(Motion::MeasureLegHip);
        let step_change = Arc::new(step_change);
        assert!(panel_is_stale(&current, Some(&step_change)));
        assert!(panel_is_stale(&current, None));
    }
}
