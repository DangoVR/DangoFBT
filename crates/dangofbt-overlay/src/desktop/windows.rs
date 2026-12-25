pub(super) use openvr_desktop_mirror::windows::Apartment;
use openvr_desktop_mirror::windows::{Capture, Frame as CaptureFrame, Target, Title};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGIDevice3, IDXGISurface};
use windows::core::{Interface, Result as WinResult};

use super::{CursorTip, Fit, Frame, HEIGHT, WIDTH};

/// Four output slots prevent writing over textures SteamVR is still sampling.
const OUTPUT_RING_SLOTS: usize = 4;

struct Output {
    bitmap: ID2D1Bitmap1,
    texture: ID3D11Texture2D,
}

fn bitmap_properties(
    options: D2D1_BITMAP_OPTIONS,
    alpha: D2D1_ALPHA_MODE,
) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: alpha,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        ..Default::default()
    }
}

impl Output {
    fn new(dc: &ID2D1DeviceContext) -> WinResult<Self> {
        let props = bitmap_properties(D2D1_BITMAP_OPTIONS_TARGET, D2D1_ALPHA_MODE_PREMULTIPLIED);
        let size = D2D_SIZE_U {
            width: WIDTH,
            height: HEIGHT,
        };
        // SAFETY: The DXGI-backed target exposes its own D3D11 texture for OpenVR.
        unsafe {
            let bitmap = dc.CreateBitmap(size, None, 0, &props)?;
            let texture = bitmap.GetSurface()?.cast()?;
            Ok(Self { bitmap, texture })
        }
    }
}

struct CaptureContext {
    immediate: ID3D11DeviceContext,
}

impl Drop for CaptureContext {
    fn drop(&mut self) {
        // SAFETY: Only this renderer uses the immediate context. Flush deferred
        // destruction after the D2D context, brushes and outputs have dropped.
        unsafe {
            self.immediate.ClearState();
            self.immediate.Flush();
        }
    }
}

pub(super) struct Renderer {
    adapter: u32,
    compositor: Option<Compositor>,
    immediate: ID3D11DeviceContext,
    device: ID3D11Device,
}

struct Compositor {
    rings: [(f32, ID2D1SolidColorBrush); 2],
    pressed_brush: ID2D1SolidColorBrush,
    outputs: [Output; OUTPUT_RING_SLOTS],
    base: Option<Output>,
    dc: ID2D1DeviceContext,
    // Flush deferred D3D/D2D destruction after all bitmaps and contexts drop.
    context: CaptureContext,
    next: usize,
}

impl Renderer {
    pub(super) fn open(adapter: u32) -> Result<Self, String> {
        let (device, immediate) = openvr_overlay::create_d3d11_device(adapter)?;
        Ok(Self {
            adapter,
            compositor: None,
            immediate,
            device,
        })
    }

    pub(super) fn can_reuse(&self, adapter: u32) -> bool {
        // SAFETY: The renderer owns the device for the entire query.
        self.adapter == adapter && unsafe { self.device.GetDeviceRemovedReason().is_ok() }
    }

    pub(super) fn release_outputs(&mut self) {
        if self.compositor.take().is_some()
            && let Ok(dxgi) = self.device.cast::<IDXGIDevice3>()
        {
            // SAFETY: Dropping the compositor cleared and flushed the idle device's context.
            unsafe { dxgi.Trim() };
        }
    }

    pub(super) fn present_base(&mut self, cursor: Option<CursorTip>) -> WinResult<ID3D11Texture2D> {
        self.compositor
            .as_mut()
            .expect("cursor requires a captured frame")
            .present_base(cursor)
    }
}

impl Compositor {
    fn new(device: &ID3D11Device, immediate: &ID3D11DeviceContext) -> WinResult<Self> {
        let dxgi: IDXGIDevice = device.cast()?;
        let context = CaptureContext {
            immediate: immediate.clone(),
        };
        // SAFETY: Capture and composition share the BGRA device on SteamVR's adapter.
        let dc = unsafe {
            D2D1CreateDevice(&dxgi, None)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?
        };
        let brush = |r, g, b| {
            let color = D2D1_COLOR_F { r, g, b, a: 1.0 };
            // SAFETY: Direct2D copies the color into a solid brush on this context.
            unsafe { dc.CreateSolidColorBrush(&color, None) }
        };
        let outputs = [
            Output::new(&dc)?,
            Output::new(&dc)?,
            Output::new(&dc)?,
            Output::new(&dc)?,
        ];
        let rings = [(11.0, brush(0.0, 0.0, 0.0)?), (7.5, brush(1.0, 1.0, 1.0)?)];
        let pressed_brush = brush(0.22, 0.74, 0.97)?;
        Ok(Self {
            rings,
            pressed_brush,
            outputs,
            base: None,
            dc,
            context,
            next: 0,
        })
    }

    fn draw_capture(&mut self, frame: &CaptureFrame, with_cursor: bool) -> WinResult<Fit> {
        if with_cursor && self.base.is_none() {
            self.base = Some(Output::new(&self.dc)?);
        }
        let target = self.base.as_ref().unwrap_or(&self.outputs[self.next]);
        let client = &frame.client;
        let region = D2D_RECT_F {
            left: client.region.left as f32,
            top: client.region.top as f32,
            right: client.region.right as f32,
            bottom: client.region.bottom as f32,
        };
        let fit = Fit::new(client.size);
        let dest = D2D_RECT_F {
            left: fit.x,
            top: fit.y,
            right: WIDTH as f32 - fit.x,
            bottom: HEIGHT as f32 - fit.y,
        };
        let source: IDXGISurface = frame.texture()?.cast()?;
        let props = bitmap_properties(D2D1_BITMAP_OPTIONS_NONE, D2D1_ALPHA_MODE_IGNORE);
        let dc = &self.dc;
        // SAFETY: The input belongs to the live capture frame. Both bitmaps use the
        // same device, and drawing finishes before the frame returns to WGC's pool.
        unsafe {
            let image = dc.CreateBitmapFromDxgiSurface(&source, Some(&props))?;
            dc.SetTarget(&target.bitmap);
            dc.BeginDraw();
            dc.Clear(None);
            dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
            dc.DrawBitmap(
                &image,
                Some(&dest),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&region),
                None,
            );
            let result = dc.EndDraw(None, None);
            dc.SetTarget(None::<&ID2D1Image>);
            result?;
        }
        Ok(fit)
    }

    fn present_base(&mut self, cursor: Option<CursorTip>) -> WinResult<ID3D11Texture2D> {
        let output = &self.outputs[self.next];
        let dc = &self.dc;
        // A floated cursor can arrive before WGC produces another desktop frame.
        let base = match &self.base {
            Some(base) => base,
            None => {
                let previous = (self.next + OUTPUT_RING_SLOTS - 1) % OUTPUT_RING_SLOTS;
                let base = Output::new(dc)?;
                // SAFETY: Both bitmaps have the same dimensions, format and device.
                unsafe {
                    base.bitmap
                        .CopyFromBitmap(None, &self.outputs[previous].bitmap, None)?
                };
                self.base.insert(base)
            }
        };
        // SAFETY: Both bitmaps belong to this context and drawing ends before submission.
        unsafe {
            dc.SetTarget(&output.bitmap);
            dc.BeginDraw();
            dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
            dc.DrawBitmap(
                &base.bitmap,
                None,
                1.0,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
                None,
            );
            if let Some(tip) = cursor {
                dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                let mut circle = D2D1_ELLIPSE::default();
                circle.point.X = tip.pixel[0] as f32;
                circle.point.Y = tip.pixel[1] as f32;
                let (outer_radius, outer_brush) = &self.rings[0];
                circle.radiusX = *outer_radius;
                circle.radiusY = *outer_radius;
                dc.FillEllipse(&circle, outer_brush);
                let (inner_radius, default_inner) = &self.rings[1];
                let inner_brush = if tip.pressed {
                    &self.pressed_brush
                } else {
                    default_inner
                };
                circle.radiusX = if tip.pressed {
                    inner_radius + 1.5
                } else {
                    *inner_radius
                };
                circle.radiusY = circle.radiusX;
                dc.FillEllipse(&circle, inner_brush);
            }
            let result = dc.EndDraw(None, None);
            dc.SetTarget(None::<&ID2D1Image>);
            result?;
        }
        Ok(self.submit_output())
    }

    fn submit_output(&mut self) -> ID3D11Texture2D {
        // SAFETY: EndDraw has finished writing this slot before OpenVR reads it.
        unsafe { self.context.immediate.Flush() };
        let slot = self.next;
        self.next = (slot + 1) % self.outputs.len();
        self.outputs[slot].texture.clone()
    }
}

pub(super) struct Window {
    capture: Capture,
}

impl Window {
    pub(super) fn open(pid: u32, renderer: &Renderer) -> Result<Self, String> {
        Target::parent(pid, "NshWindow", Title::Exact("DangoFBT"))
            .and_then(|target| Self::start(target, renderer))
            .map_err(|e| e.to_string())
    }

    fn start(target: Target, renderer: &Renderer) -> WinResult<Self> {
        Ok(Self {
            capture: Capture::start(target, &renderer.device)?,
        })
    }

    pub(super) fn frame(
        &mut self,
        renderer: &mut Renderer,
        cursor: Option<CursorTip>,
    ) -> Result<Option<Frame>, String> {
        self.read_frame(renderer, cursor).map_err(|e| e.to_string())
    }

    pub(super) fn awaiting_frame(&self) -> bool {
        self.capture.awaiting_frame()
    }

    fn read_frame(
        &mut self,
        renderer: &mut Renderer,
        cursor: Option<CursorTip>,
    ) -> WinResult<Option<Frame>> {
        let Some(frame) = self.capture.next_frame()? else {
            return Ok(None);
        };
        let compositor = match &mut renderer.compositor {
            Some(compositor) => compositor,
            None => renderer
                .compositor
                .insert(Compositor::new(&renderer.device, &renderer.immediate)?),
        };
        let fit = compositor.draw_capture(&frame, cursor.is_some())?;
        frame.close()?;
        let texture = if compositor.base.is_some() {
            compositor.present_base(cursor)?
        } else {
            compositor.submit_output()
        };
        Ok(Some(Frame {
            size: fit.size,
            texture,
        }))
    }

    pub(super) fn pointer(
        &mut self,
        point: Option<[f32; 2]>,
        down: bool,
        scroll: f32,
    ) -> Result<(), String> {
        self.capture
            .pointer(point, down, scroll)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
    use std::time::{Duration, Instant};

    use windows::Foundation::DeferralCompletedHandler;

    #[test]
    #[ignore = "set DANGOFBT_DESKTOP_PID to a visible packaged DangoFBT.exe"]
    fn captures_live_dangofbt_client() {
        let pid = std::env::var("DANGOFBT_DESKTOP_PID")
            .unwrap()
            .parse()
            .unwrap();
        let mut desktop = super::super::Desktop::new(pid).unwrap();
        let renderer = desktop.renderer.insert(Renderer::open(0).unwrap());
        let (device_marker, device_released) = release_marker();
        // SAFETY: The device retains its own COM reference to the marker.
        unsafe {
            renderer
                .device
                .SetPrivateDataInterface(&DeferralCompletedHandler::IID, &device_marker)
                .unwrap();
        }
        drop(device_marker);
        for pass in 1..=3 {
            let renderer = desktop.renderer.as_mut().unwrap();
            assert!(renderer.can_reuse(0));
            let target = Target::find(pid, "NshWindow", Title::Exact("DangoFBT")).unwrap();
            let path = target.image_path().unwrap().into_string().unwrap();
            assert!(path.to_ascii_lowercase().ends_with("\\dangofbt.exe"));
            let mut window = Window::start(target, renderer).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut frames = 0;
            let mut submitted: Vec<ID3D11Texture2D> = Vec::new();
            while Instant::now() < deadline {
                let start = Instant::now();
                if let Some(frame) = window.frame(renderer, None).unwrap() {
                    let elapsed = start.elapsed();
                    let fit = Fit::new(frame.size);
                    assert!(!submitted.contains(&frame.texture));
                    let pixels = readback(renderer, &frame.texture);
                    submitted.push(frame.texture);
                    let center = pixels.pixel(WIDTH / 2, HEIGHT / 2).unwrap();
                    assert_eq!(center.alpha(), 255);
                    if fit.x > 1.0 || fit.y > 1.0 {
                        assert_eq!(pixels.pixel(0, 0).unwrap().alpha(), 0);
                    }
                    if pixels
                        .pixels()
                        .iter()
                        .any(|p| p.red().abs_diff(p.blue()) > 24)
                    {
                        eprintln!(
                            "Capture {pass} {:?}, acquire + draw + flush: {elapsed:?}",
                            fit.size
                        );
                        frames += 1;
                        if frames == 2 {
                            if let Some(dir) = std::env::var_os("DANGOFBT_MOUNT_PREVIEW_DIR") {
                                pixels
                                    .save_png(
                                        std::path::PathBuf::from(dir)
                                            .join(format!("dashboard-{pass}.png")),
                                    )
                                    .unwrap();
                            }
                            break;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(16));
            }
            assert_eq!(frames, 2, "no desktop frames on capture {pass}");
            if pass <= 2 {
                assert!(renderer.compositor.as_ref().unwrap().base.is_none());
                let clean = readback(renderer, submitted.last().unwrap());
                let tip = CursorTip::from_uv([0.5, 0.5], true);
                let marked = renderer.present_base(Some(tip)).unwrap();
                assert!(readback(renderer, &marked).data() != clean.data());
                let restored = renderer.present_base(None).unwrap();
                assert!(readback(renderer, &restored).data() == clean.data());
            }
            submitted.clear();
            let callback = Arc::downgrade(window.capture.closed());
            drop(window);
            assert!(
                callback.upgrade().is_none(),
                "capture {pass} retained Closed"
            );
            if pass == 1 {
                let compositor = renderer.compositor.as_ref().unwrap();
                let (marker, outputs_released) = release_marker();
                let base = compositor.base.as_ref().unwrap();
                for output in compositor.outputs.iter().chain([base]) {
                    // SAFETY: Each live texture retains its own COM reference.
                    unsafe {
                        output
                            .texture
                            .SetPrivateDataInterface(&DeferralCompletedHandler::IID, &marker)
                            .unwrap();
                    }
                }
                drop(marker);
                let closed = Instant::now();
                desktop.stop(closed);
                assert_eq!(outputs_released.try_recv(), Err(TryRecvError::Empty));
                desktop.stop(closed + super::super::RENDERER_IDLE);
                assert_eq!(
                    outputs_released.recv_timeout(Duration::from_secs(2)),
                    Err(RecvTimeoutError::Disconnected),
                    "idle compositor retained output textures"
                );
            }
            assert_eq!(device_released.try_recv(), Err(TryRecvError::Empty));
        }
        drop(desktop);
        assert_eq!(
            device_released.recv_timeout(Duration::from_secs(2)),
            Err(RecvTimeoutError::Disconnected),
            "desktop retained its D3D11 device"
        );
    }

    fn release_marker() -> (windows::core::IUnknown, Receiver<()>) {
        // D3D retains this COM object as private data until the last owner dies.
        // Its captured sender disconnects the receiver without a polling loop.
        let (sender, receiver) = std::sync::mpsc::channel();
        let marker = DeferralCompletedHandler::new(move || {
            let _ = &sender;
            Ok(())
        });
        (marker.cast().unwrap(), receiver)
    }

    fn readback(renderer: &Renderer, texture: &ID3D11Texture2D) -> tiny_skia::Pixmap {
        let renderer = renderer.compositor.as_ref().unwrap();
        let mut pixels = tiny_skia::Pixmap::new(WIDTH, HEIGHT).unwrap();
        let props = bitmap_properties(
            D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            D2D1_ALPHA_MODE_PREMULTIPLIED,
        );
        let src_props = bitmap_properties(D2D1_BITMAP_OPTIONS_NONE, D2D1_ALPHA_MODE_PREMULTIPLIED);
        // SAFETY: The copy matches the output format. Read only mapped rows before Unmap.
        unsafe {
            let surface: IDXGISurface = texture.cast().unwrap();
            let src = renderer
                .dc
                .CreateBitmapFromDxgiSurface(&surface, Some(&src_props))
                .unwrap();
            let bitmap = renderer
                .dc
                .CreateBitmap(src.GetPixelSize(), None, 0, &props)
                .unwrap();
            bitmap.CopyFromBitmap(None, &src, None).unwrap();
            let map = bitmap.Map(D2D1_MAP_OPTIONS_READ).unwrap();
            const ROW_BYTES: usize = WIDTH as usize * 4;
            let (rows, _) = pixels.data_mut().as_chunks_mut::<ROW_BYTES>();
            for (y, row) in rows.iter_mut().enumerate() {
                let src = map.bits.add(y * map.pitch as usize);
                row.copy_from_slice(std::slice::from_raw_parts(src, ROW_BYTES));
                for pixel in row.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
            }
            bitmap.Unmap().unwrap();
        }
        pixels
    }
}
