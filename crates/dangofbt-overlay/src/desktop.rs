use std::time::{Duration, Instant};

use openvr_overlay::{FloatingRay, Overlay, Ray};
#[cfg(any(target_os = "linux", test))]
use tiny_skia::{
    BlendMode, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, PixmapRef, Transform,
};

use crate::steamvr::{HEIGHT, WIDTH};

#[cfg(target_os = "linux")]
use openvr_desktop_mirror::x11::Window;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::{Renderer, Window};

const CAPTURE_INTERVAL: Duration = Duration::from_micros(33_333);
const INPUT_INTERVAL: Duration = Duration::from_millis(16);
const RESTORE_RETRY_INTERVAL: Duration = Duration::from_millis(40);
const RESTORE_GRACE: Duration = Duration::from_secs(1);
const RETRY_INTERVAL: Duration = Duration::from_millis(80);
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(2);
#[cfg(windows)]
const RENDERER_IDLE: Duration = Duration::from_secs(5);
const SCROLL_DEADZONE: f32 = 0.20;
const SCROLL_NOTCHES_PER_SEC: f32 = 6.0;
const SCROLL_EMIT_STEP: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CursorTip {
    pub pixel: [u32; 2],
    pub pressed: bool,
}

impl CursorTip {
    pub(super) fn from_uv([u, v]: [f32; 2], pressed: bool) -> Self {
        let px = |t: f32, extent: u32| {
            (t.clamp(0.0, 1.0) * extent as f32)
                .floor()
                .min((extent - 1) as f32) as u32
        };
        Self {
            pixel: [px(u, WIDTH), px(v, HEIGHT)],
            pressed,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FloatingSample {
    pub ray: Option<Ray>,
    pub scroll: f32,
    pub cursor: Option<CursorTip>,
    pub haptic: Option<(usize, bool)>,
}

/// Converts two-hand OpenVR raycasts against a floated dashboard tab into desktop
/// pointer events, analog scroll deltas, cursor tips, and haptic feedback.
#[derive(Default)]
pub(super) struct FloatingInput {
    active_hand: Option<usize>,
    released: [bool; 2],
    hovering: bool,
    pressed: bool,
    scroll_accum: f32,
    last_sample: Option<Instant>,
}

impl FloatingInput {
    pub(super) fn reset(&mut self) {
        self.active_hand = None;
        self.released = [false; 2];
        self.hovering = false;
        self.pressed = false;
        self.scroll_accum = 0.0;
        self.last_sample = None;
    }

    pub(super) fn sample(
        &mut self,
        rays: Option<[Option<FloatingRay>; 2]>,
        now: Instant,
    ) -> FloatingSample {
        let dt = self.last_sample.replace(now).map_or(0.0, |prev| {
            now.saturating_duration_since(prev).as_secs_f32().min(0.1)
        });
        let Some(hands) = rays else {
            self.reset();
            return FloatingSample::default();
        };

        let mut haptic = None;
        if self.pressed {
            match self
                .active_hand
                .and_then(|hand| hands[hand].map(|f| (hand, f)))
            {
                Some((_, f)) if f.ray.down => {}
                Some((hand, f)) => {
                    self.pressed = false;
                    if f.ray.point.is_some() {
                        haptic = Some((hand, true));
                    } else {
                        self.active_hand = None;
                    }
                }
                None => {
                    self.pressed = false;
                    self.active_hand = None;
                }
            }
        }

        if !self.pressed {
            let keep = self
                .active_hand
                .filter(|&hand| hands[hand].is_some_and(|f| f.ray.point.is_some()));
            self.active_hand = keep.or_else(|| {
                hands
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, hand)| {
                        let hit = (*hand)?;
                        hit.ray.point.map(|_| (idx, hit.distance))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(idx, _)| idx)
            });
            if let Some(hand) = self.active_hand
                && self.released[hand]
                && hands[hand].is_some_and(|f| f.ray.down && f.ray.point.is_some())
            {
                self.pressed = true;
            }
        }

        self.released = hands.map(|hand| hand.is_some_and(|f| !f.ray.down));

        let Some((hand, selected)) = self
            .active_hand
            .and_then(|hand| hands[hand].map(|f| (hand, f)))
        else {
            self.hovering = false;
            self.scroll_accum = 0.0;
            return FloatingSample::default();
        };

        let Some(uv) = selected.ray.point else {
            self.hovering = false;
            self.scroll_accum = 0.0;
            return FloatingSample {
                ray: Some(Ray {
                    point: None,
                    down: self.pressed,
                }),
                scroll: 0.0,
                cursor: None,
                haptic,
            };
        };

        if !self.hovering && haptic.is_none() {
            haptic = Some((hand, false));
        }
        self.hovering = true;

        let mut scroll = 0.0;
        let axis = selected.scroll;
        if axis.abs() > SCROLL_DEADZONE {
            let normalized =
                ((axis.abs() - SCROLL_DEADZONE) / (1.0 - SCROLL_DEADZONE)) * axis.signum();
            self.scroll_accum += normalized * SCROLL_NOTCHES_PER_SEC * dt;
            if self.scroll_accum.abs() >= SCROLL_EMIT_STEP {
                scroll = self.scroll_accum;
                self.scroll_accum = 0.0;
            }
        } else {
            self.scroll_accum = 0.0;
        }

        FloatingSample {
            ray: Some(Ray {
                point: Some(uv),
                down: self.pressed,
            }),
            scroll,
            cursor: Some(CursorTip::from_uv(uv, self.pressed)),
            haptic,
        }
    }
}

#[cfg(windows)]
struct Frame {
    pub size: [u32; 2],
    pub texture: ::windows::Win32::Graphics::Direct3D11::ID3D11Texture2D,
}

#[derive(Clone, Copy, PartialEq)]
struct Fit {
    size: [u32; 2],
    scale: f32,
    x: f32,
    y: f32,
}

impl Fit {
    fn new(size: [u32; 2]) -> Self {
        let [w, h] = size.map(|n| n as f32);
        let scale = (WIDTH as f32 / w).min(HEIGHT as f32 / h);
        Self {
            size,
            scale,
            x: (WIDTH as f32 - w * scale) * 0.5,
            y: (HEIGHT as f32 - h * scale) * 0.5,
        }
    }

    fn point(self, [u, v]: [f32; 2]) -> Option<[f32; 2]> {
        let [w, h] = self.size;
        let x = (u * WIDTH as f32 - self.x) / (w as f32 * self.scale);
        let y = (v * HEIGHT as f32 - self.y) / (h as f32 * self.scale);
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some([x, y])
    }

    #[cfg(any(target_os = "linux", test))]
    fn draw(self, target: &mut Pixmap, rgba: &[u8]) -> Result<(), String> {
        let [w, h] = self.size;
        let source = PixmapRef::from_bytes(rgba, w, h).ok_or("invalid desktop frame")?;
        if self.size == [WIDTH, HEIGHT] {
            target.data_mut().copy_from_slice(source.data());
        } else {
            target.draw_pixmap(
                0,
                0,
                source,
                &PixmapPaint {
                    blend_mode: BlendMode::Source,
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                Transform::from_row(self.scale, 0.0, 0.0, self.scale, self.x, self.y),
                None,
            );
        }
        Ok(())
    }
}

#[cfg(any(target_os = "linux", test))]
fn draw_cursor(canvas: &mut Pixmap, tip: CursorTip) {
    let [x, y] = tip.pixel.map(|v| v as f32);
    let inner = if tip.pressed {
        (9.0, [56, 189, 248, 255])
    } else {
        (7.5, [255, 255, 255, 255])
    };
    for (radius, [r, g, b, a]) in [(11.0, [0, 0, 0, 255]), inner] {
        if let Some(path) = PathBuilder::from_circle(x, y, radius) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(r, g, b, a);
            canvas.fill_path(
                &path,
                &paint,
                Default::default(),
                Transform::identity(),
                None,
            );
        }
    }
}

type PointerEvent = (Option<[f32; 2]>, bool, f32);

#[derive(Default)]
struct Pointer {
    last: Option<[f32; 2]>,
    down: bool,
}

impl Pointer {
    fn sample(&mut self, fit: Fit, ray: Option<Ray>, scroll: f32) -> Option<PointerEvent> {
        let point = ray.and_then(|r| r.point).and_then(|p| fit.point(p));
        let down = ray.is_some_and(|r| r.down);
        // A held trigger entering from another surface must not begin a drag.
        let point = point.filter(|_| !down || self.last.is_some());
        let down = down && point.is_some();
        let scroll = if point.is_some() { scroll } else { 0.0 };
        if self.last == point && self.down == down && scroll == 0.0 {
            return None;
        }
        self.last = point;
        self.down = down;
        Some((point, down, scroll))
    }
}

pub(super) struct Desktop {
    pid: u32,
    retry: Option<Retry>,
    open_started: Option<Instant>,
    last_open_error: Option<String>,
    // Drop capture before the D3D11 renderer, and both before leaving the WinRT apartment.
    mirror: Option<Mirror>,
    #[cfg(windows)]
    renderer: Option<Renderer>,
    #[cfg(windows)]
    idle_since: Option<Instant>,
    #[cfg(windows)]
    _apartment: windows::Apartment,
}

struct Retry {
    at: Instant,
    delay: Duration,
}

struct Mirror {
    window: Window,
    pointer: Pointer,
    #[cfg(target_os = "linux")]
    base_canvas: Pixmap,
    #[cfg(target_os = "linux")]
    present_canvas: Pixmap,
    fit: Option<Fit>,
    last_cursor: Option<CursorTip>,
    next_capture: Instant,
    first_deadline: Instant,
}

impl Desktop {
    pub(super) fn new(pid: u32) -> Result<Self, String> {
        Ok(Self {
            pid,
            retry: None,
            open_started: None,
            last_open_error: None,
            mirror: None,
            #[cfg(windows)]
            renderer: None,
            #[cfg(windows)]
            idle_since: None,
            #[cfg(windows)]
            _apartment: windows::Apartment::enter().map_err(|e| e.to_string())?,
        })
    }

    pub(super) fn present(
        &mut self,
        overlay: &mut Overlay,
        ray: Option<Ray>,
        scroll: f32,
        cursor: Option<CursorTip>,
        now: Instant,
    ) -> Instant {
        if self.mirror.is_none() {
            #[cfg(windows)]
            {
                self.idle_since = None;
            }
            if let Some(retry) = &self.retry
                && now < retry.at
            {
                return retry.at.min(now + RESTORE_RETRY_INTERVAL);
            }
            self.open_started.get_or_insert(now);
            // The desktop restores its window on the next pipe read.
            match self.open(overlay, now) {
                Ok(mirror) => {
                    self.last_open_error = None;
                    self.mirror = Some(mirror);
                }
                Err(error) => {
                    if self.last_open_error.as_deref() != Some(error.as_str()) {
                        eprintln!("Dashboard capture open: {error}");
                        self.last_open_error = Some(error);
                    }
                    return self.retry_later(now);
                }
            }
        }
        let mirror = self.mirror.as_mut().expect("opened mirror");
        let result = mirror.present(
            overlay,
            #[cfg(windows)]
            self.renderer.as_mut().expect("initialized renderer"),
            ray,
            scroll,
            cursor,
            now,
        );
        match result {
            Ok(next) => {
                if mirror.fit.is_some() {
                    self.retry = None;
                    self.open_started = None;
                }
                next
            }
            Err(error) => {
                eprintln!("Dashboard capture: {error}");
                self.mirror = None;
                #[cfg(windows)]
                if self.retry.is_some() {
                    // Drop the warm renderer after repeated failures so device loss recovers.
                    self.renderer = None;
                }
                self.retry_later(now)
            }
        }
    }

    fn retry_later(&mut self, now: Instant) -> Instant {
        let within_restore = self
            .open_started
            .is_some_and(|started| now.saturating_duration_since(started) < RESTORE_GRACE);
        let delay = if within_restore {
            RESTORE_RETRY_INTERVAL
        } else {
            self.retry.as_ref().map_or(RETRY_INTERVAL, |retry| {
                (retry.delay * 2).min(Duration::from_secs(1))
            })
        };
        self.retry = Some(Retry {
            at: now + delay,
            delay,
        });
        now + delay.min(RETRY_INTERVAL)
    }

    pub(super) fn cancel_input(&mut self) {
        if let Some(mirror) = &mut self.mirror
            && let Err(error) = mirror.cancel()
        {
            eprintln!("Dashboard pointer: {error}");
        }
    }

    pub(super) fn stop(&mut self, _now: Instant) {
        self.mirror = None;
        self.retry = None;
        self.open_started = None;
        self.last_open_error = None;
        #[cfg(windows)]
        if let Some(renderer) = &mut self.renderer
            && _now.duration_since(*self.idle_since.get_or_insert(_now)) >= RENDERER_IDLE
        {
            renderer.release_outputs();
        }
    }

    fn open(&mut self, _overlay: &Overlay, now: Instant) -> Result<Mirror, String> {
        #[cfg(windows)]
        let window = {
            let adapter = _overlay.adapter_index()?;
            if self
                .renderer
                .as_ref()
                .is_none_or(|renderer| !renderer.can_reuse(adapter))
            {
                self.renderer = Some(Renderer::open(adapter)?);
            }
            let renderer = self.renderer.as_ref().expect("renderer opened");
            Window::open(self.pid, renderer)?
        };
        #[cfg(target_os = "linux")]
        let window = Window::open(
            self.pid,
            "DangoFBT",
            &format!("_DANGOFBT_POINTER_{}", self.pid),
        )?;
        Ok(Mirror {
            window,
            pointer: Pointer::default(),
            #[cfg(target_os = "linux")]
            base_canvas: Pixmap::new(WIDTH, HEIGHT).ok_or("invalid dashboard size")?,
            #[cfg(target_os = "linux")]
            present_canvas: Pixmap::new(WIDTH, HEIGHT).ok_or("invalid dashboard size")?,
            fit: None,
            last_cursor: None,
            next_capture: now,
            first_deadline: now + FIRST_FRAME_TIMEOUT,
        })
    }
}

impl Mirror {
    fn present(
        &mut self,
        overlay: &mut Overlay,
        #[cfg(windows)] renderer: &mut Renderer,
        ray: Option<Ray>,
        scroll: f32,
        cursor: Option<CursorTip>,
        now: Instant,
    ) -> Result<Instant, String> {
        let mut submitted = false;
        if now >= self.next_capture {
            self.next_capture = now + CAPTURE_INTERVAL;
            #[cfg(windows)]
            let captured = self.window.frame(renderer, cursor)?;
            #[cfg(target_os = "linux")]
            let captured = self.window.frame()?;
            if let Some(frame) = captured {
                let fit = Fit::new(frame.size);
                let resized = self.fit != Some(fit);
                #[cfg(target_os = "linux")]
                {
                    if resized && self.fit.is_some() {
                        self.base_canvas.data_mut().fill(0);
                    }
                    fit.draw(&mut self.base_canvas, frame.rgba)?;
                    self.submit_linux(overlay, cursor)?;
                }
                #[cfg(windows)]
                {
                    overlay.submit(frame.texture, true)?;
                }
                self.last_cursor = cursor;
                submitted = true;
                if resized {
                    self.cancel()?;
                    self.fit = Some(fit);
                    return Ok(now + INPUT_INTERVAL);
                }
            } else {
                #[cfg(windows)]
                if self.fit.is_some() && self.window.awaiting_frame() {
                    // A resized pool needs a new frame even if the window stops repainting.
                    self.fit = None;
                    self.pointer = Pointer::default();
                    self.first_deadline = now + FIRST_FRAME_TIMEOUT;
                }
                if self.fit.is_none() && now >= self.first_deadline {
                    return Err("no desktop frame received".into());
                }
            }
        }
        if !submitted && self.fit.is_some() && self.last_cursor != cursor {
            #[cfg(windows)]
            {
                let texture = renderer.present_base(cursor).map_err(|e| e.to_string())?;
                overlay.submit(texture, true)?;
            }
            #[cfg(target_os = "linux")]
            self.submit_linux(overlay, cursor)?;
            self.last_cursor = cursor;
        }
        if let Some(fit) = self.fit
            && let Some((point, down, wheel)) = self.pointer.sample(fit, ray, scroll)
        {
            self.window.pointer(point, down, wheel)?;
        }
        Ok((now + INPUT_INTERVAL).min(self.next_capture))
    }

    #[cfg(target_os = "linux")]
    fn submit_linux(
        &mut self,
        overlay: &mut Overlay,
        cursor: Option<CursorTip>,
    ) -> Result<(), String> {
        if let Some(tip) = cursor {
            self.present_canvas
                .data_mut()
                .copy_from_slice(self.base_canvas.data());
            draw_cursor(&mut self.present_canvas, tip);
            overlay.submit_rgba(self.present_canvas.data_mut(), true)
        } else {
            overlay.submit_rgba(self.base_canvas.data_mut(), true)
        }
    }

    fn cancel(&mut self) -> Result<(), String> {
        if self.pointer.last.is_some() {
            self.window.pointer(None, false, 0.0)?;
            self.pointer = Pointer::default();
        }
        Ok(())
    }
}

impl Drop for Mirror {
    fn drop(&mut self) {
        let _ = self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_both_letterbox_orientations_and_rejects_margins() {
        let square = Fit::new([430, 430]);
        assert_eq!(square.point([0.5, 0.25]), Some([0.5, 0.25]));
        assert_eq!(square.point([370.0 / 1600.0, 1.0]), Some([0.0, 1.0]));
        assert_eq!(square.point([0.1, 0.5]), None);
        let wide = Fit::new([3200, 860]);
        assert_eq!(wide.point([0.25, 0.75]), Some([0.25, 1.0]));
        assert_eq!(wide.point([0.5, 0.9]), None);
    }

    #[test]
    fn scaled_pixels_and_hit_testing_share_the_same_client_edges() {
        let fit = Fit::new([2, 2]);
        let mut image = Pixmap::new(WIDTH, HEIGHT).unwrap();
        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        fit.draw(&mut image, [red, red, blue, blue].as_flattened())
            .unwrap();
        for (x, y, pixel) in [
            (369, 0, [0; 4]),
            (370, 0, red),
            (1229, 859, blue),
            (1230, 859, [0; 4]),
        ] {
            let offset = (y * WIDTH + x) as usize * 4;
            assert_eq!(&image.data()[offset..offset + 4], &pixel);
            let uv = [
                (x as f32 + 0.5) / WIDTH as f32,
                (y as f32 + 0.5) / HEIGHT as f32,
            ];
            assert_eq!(fit.point(uv).is_some(), pixel[3] != 0);
        }
    }

    #[test]
    fn drag_cancels_once_and_cannot_restart_until_release() {
        let fit = Fit::new([WIDTH, HEIGHT]);
        let mut pointer = Pointer::default();
        let ray = |x, down| {
            Some(Ray {
                point: Some([x, 0.5]),
                down,
            })
        };
        assert_eq!(pointer.sample(fit, ray(0.2, true), 0.0), None);
        pointer.sample(fit, ray(0.2, false), 0.0);
        assert_eq!(
            pointer.sample(fit, ray(0.2, true), 0.0),
            Some((Some([0.2, 0.5]), true, 0.0))
        );
        assert_eq!(
            pointer.sample(fit, ray(0.5, true), 1.0),
            Some((Some([0.5, 0.5]), true, 1.0))
        );
        assert_eq!(pointer.sample(fit, None, 0.0), Some((None, false, 0.0)));
        assert_eq!(pointer.sample(fit, None, 0.0), None);
        assert_eq!(pointer.sample(fit, ray(0.5, true), 0.0), None);
        pointer.sample(fit, ray(0.5, false), 0.0);
        assert_eq!(
            pointer.sample(fit, ray(0.5, false), -1.0),
            Some((Some([0.5, 0.5]), false, -1.0))
        );
    }

    #[test]
    fn floating_input_requires_fresh_press_locks_drag_and_integrates_scroll() {
        let start = Instant::now();
        let mut input = FloatingInput::default();
        let hit = |x, down, scroll, distance| {
            Some(FloatingRay {
                ray: Ray {
                    point: Some([x, 0.5]),
                    down,
                },
                distance,
                scroll,
            })
        };

        // Entering with trigger held does not press, but shows hover cursor and hover haptic.
        let entered = input.sample(Some([None, hit(0.25, true, 0.0, 1.0)]), start);
        assert_eq!(entered.haptic, Some((1, false)));
        assert!(!entered.ray.unwrap().down);
        assert!(!entered.cursor.unwrap().pressed);

        // Release then press clicks and locks drag to right hand even if left hand aims closer.
        let _ = input.sample(
            Some([None, hit(0.25, false, 0.0, 1.0)]),
            start + Duration::from_millis(16),
        );
        let pressed = input.sample(
            Some([hit(0.1, false, 0.0, 0.5), hit(0.25, true, 0.0, 1.0)]),
            start + Duration::from_millis(32),
        );
        assert!(pressed.ray.unwrap().down);
        assert!(pressed.cursor.unwrap().pressed);
        assert_eq!(pressed.ray.unwrap().point, Some([0.25, 0.5]));

        // Dragging keeps right hand locked while left hand hovers closer.
        let dragged = input.sample(
            Some([hit(0.1, false, 0.0, 0.4), hit(0.6, true, 0.0, 1.0)]),
            start + Duration::from_millis(48),
        );
        assert!(dragged.ray.unwrap().down);
        assert_eq!(dragged.ray.unwrap().point, Some([0.6, 0.5]));

        // Releasing completes click with click haptic.
        let released = input.sample(
            Some([None, hit(0.6, false, 0.0, 1.0)]),
            start + Duration::from_millis(64),
        );
        assert!(!released.ray.unwrap().down);
        assert_eq!(released.haptic, Some((1, true)));

        // Stick inside deadzone does not scroll; full tilt integrates smoothly with dt.
        let dead = input.sample(
            Some([None, hit(0.6, false, 0.15, 1.0)]),
            start + Duration::from_millis(114),
        );
        assert_eq!(dead.scroll, 0.0);
        let scrolled = input.sample(
            Some([None, hit(0.6, false, 1.0, 1.0)]),
            start + Duration::from_millis(164),
        );
        assert!(scrolled.scroll >= SCROLL_EMIT_STEP);
    }

    #[test]
    fn cursor_tip_draws_on_pixmap_and_quantizes_coordinates() {
        let tip = CursorTip::from_uv([0.5, 0.5], true);
        assert_eq!(tip.pixel, [WIDTH / 2, HEIGHT / 2]);
        let mut canvas = Pixmap::new(WIDTH, HEIGHT).unwrap();
        draw_cursor(&mut canvas, tip);
        let center = canvas.pixel(WIDTH / 2, HEIGHT / 2).unwrap();
        assert_eq!(center.alpha(), 255);
        assert!(center.blue() > center.red());
    }
}
