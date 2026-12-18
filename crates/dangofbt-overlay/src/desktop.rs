use std::time::{Duration, Instant};

use openvr_overlay::{Overlay, Ray};
#[cfg(any(target_os = "linux", test))]
use tiny_skia::{BlendMode, FilterQuality, Pixmap, PixmapPaint, PixmapRef, Transform};

use crate::steamvr::{HEIGHT, WIDTH};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::Window;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::Window;

#[cfg(target_os = "linux")]
const INTERVAL: Duration = Duration::from_micros(33_333);
#[cfg(windows)]
const INTERVAL: Duration = Duration::from_micros(16_667);

struct Frame<'a> {
    pub size: [u32; 2],
    #[cfg(target_os = "linux")]
    pub rgba: &'a [u8],
    #[cfg(windows)]
    pub texture: &'a ::windows::Win32::Graphics::Direct3D11::ID3D11Texture2D,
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
    #[cfg(windows)]
    _apartment: windows::Apartment,
}

pub(super) struct Mirror {
    window: Window,
    pointer: Pointer,
    #[cfg(target_os = "linux")]
    canvas: Pixmap,
    fit: Option<Fit>,
    next: Instant,
    first_deadline: Instant,
}

impl Desktop {
    pub(super) fn new(pid: u32) -> Result<Self, String> {
        Ok(Self {
            pid,
            #[cfg(windows)]
            _apartment: windows::Apartment::enter().map_err(|e| e.to_string())?,
        })
    }

    pub(super) fn open(&self, _overlay: &Overlay) -> Result<Mirror, String> {
        #[cfg(windows)]
        let window = Window::open(self.pid, _overlay.adapter_index()?)?;
        #[cfg(target_os = "linux")]
        let window = Window::open(self.pid)?;
        let now = Instant::now();
        Ok(Mirror {
            window,
            pointer: Pointer::default(),
            #[cfg(target_os = "linux")]
            canvas: Pixmap::new(WIDTH, HEIGHT).ok_or("invalid dashboard size")?,
            fit: None,
            next: now,
            first_deadline: now + Duration::from_secs(1),
        })
    }
}

impl Mirror {
    pub(super) fn showing(&self) -> bool {
        self.fit.is_some()
    }

    pub(super) fn present(
        &mut self,
        overlay: &mut Overlay,
        ray: Option<Ray>,
        scroll: f32,
    ) -> Result<Instant, String> {
        let now = Instant::now();
        if now >= self.next {
            self.next = now + INTERVAL;
            if let Some(frame) = self.window.frame()? {
                let fit = Fit::new(frame.size);
                let resized = self.fit != Some(fit);
                #[cfg(target_os = "linux")]
                {
                    if resized && self.fit.is_some() {
                        self.canvas.data_mut().fill(0);
                    }
                    fit.draw(&mut self.canvas, frame.rgba)?;
                }
                if !overlay.dashboard_visible() || !overlay.dashboard_active() {
                    return Ok(now);
                }
                #[cfg(windows)]
                {
                    overlay.submit(frame.texture.clone(), true)?;
                    self.window.submitted();
                }
                #[cfg(target_os = "linux")]
                overlay.submit_rgba(self.canvas.data_mut(), true)?;
                if resized {
                    self.cancel()?;
                    self.fit = Some(fit);
                    return Ok(self.next);
                }
            } else if self.fit.is_none() && now >= self.first_deadline {
                return Err("no desktop frame received".into());
            }
        }
        if let Some(fit) = self.fit
            && let Some((point, down, wheel)) = self.pointer.sample(fit, ray, scroll)
        {
            self.window.pointer(point, down, wheel)?;
        }
        Ok(self.next)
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
}
