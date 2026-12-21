pub(super) use openvr_desktop_mirror::windows::Apartment;
use openvr_desktop_mirror::windows::{Capture, Frame as CaptureFrame, Target, Title};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};
use windows::core::{Error, Interface, Result as WinResult};

use super::{Fit, Frame, HEIGHT, WIDTH};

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
        // SAFETY: Only this capture uses the immediate context. Flush deferred
        // destruction after the frame pool, D2D context and outputs have dropped.
        unsafe {
            self.immediate.ClearState();
            self.immediate.Flush();
        }
    }
}

pub(super) struct Window {
    capture: Capture,
    dc: ID2D1DeviceContext,
    outputs: [Output; 2],
    context: CaptureContext,
}

impl Window {
    pub(super) fn open(pid: u32, adapter: u32) -> Result<Self, String> {
        Target::parent(pid, "NshWindow", Title::Exact("DangoFBT"))
            .and_then(|target| Self::start(target, adapter))
            .map_err(|e| e.to_string())
    }

    fn start(target: Target, adapter: u32) -> WinResult<Self> {
        let (device, context) = openvr_overlay::create_d3d11_device(adapter)
            .map_err(|error| Error::new(E_FAIL, error))?;
        let dxgi: IDXGIDevice = device.cast()?;
        let context = CaptureContext { immediate: context };
        // SAFETY: Capture and composition share the BGRA device on SteamVR's adapter.
        let dc = unsafe {
            D2D1CreateDevice(&dxgi, None)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?
        };
        let outputs = [Output::new(&dc)?, Output::new(&dc)?];
        Ok(Self {
            capture: Capture::start(target, &device)?,
            dc,
            outputs,
            context,
        })
    }

    pub(super) fn frame(&mut self) -> Result<Option<Frame<'_>>, String> {
        self.read_frame().map_err(|e| e.to_string())
    }

    pub(super) fn awaiting_frame(&self) -> bool {
        self.capture.awaiting_frame()
    }

    pub(super) fn submitted(&mut self) {
        // Never draw over the last texture accepted by SteamVR.
        self.outputs.swap(0, 1);
    }

    fn read_frame(&mut self) -> WinResult<Option<Frame<'_>>> {
        let Some(frame) = self.capture.next_frame()? else {
            return Ok(None);
        };
        let fit = self.draw_frame(&frame)?;
        frame.close()?;
        Ok(Some(Frame {
            size: fit.size,
            texture: &self.outputs[0].texture,
        }))
    }

    fn draw_frame(&self, frame: &CaptureFrame) -> WinResult<Fit> {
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
        let output = &self.outputs[0];
        let dc = &self.dc;
        // SAFETY: The input belongs to the live capture frame. Both bitmaps use the
        // same device, and the draw ends before the frame goes back to the pool.
        unsafe {
            let image = dc.CreateBitmapFromDxgiSurface(&source, Some(&props))?;
            dc.SetTarget(&output.bitmap);
            dc.BeginDraw();
            dc.Clear(None);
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
            self.context.immediate.Flush();
        }
        Ok(fit)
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
    use std::time::{Duration, Instant};

    #[test]
    #[ignore = "set DANGOFBT_DESKTOP_PID to a visible packaged DangoFBT.exe"]
    fn captures_live_dangofbt_client() {
        let pid = std::env::var("DANGOFBT_DESKTOP_PID")
            .unwrap()
            .parse()
            .unwrap();
        let _desktop = super::super::Desktop::new(pid).unwrap();
        for pass in 1..=3 {
            let target = Target::find(pid, "NshWindow", Title::Exact("DangoFBT")).unwrap();
            let path = target.image_path().unwrap().into_string().unwrap();
            assert!(path.to_ascii_lowercase().ends_with("\\dangofbt.exe"));
            let mut window = Window::start(target, 0).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut frames = 0;
            let mut submitted = None;
            while Instant::now() < deadline {
                let start = Instant::now();
                if let Some(frame) = window.frame().unwrap() {
                    let elapsed = start.elapsed();
                    let fit = Fit::new(frame.size);
                    assert_ne!(submitted.as_ref(), Some(frame.texture));
                    submitted = Some(frame.texture.clone());
                    let pixels = readback(&window);
                    window.submitted();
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
            drop(submitted);
            let callback = Arc::downgrade(window.capture.closed());
            let released = watch_d3d_release(&window);
            assert_eq!(
                released.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            );
            drop(window);
            assert_eq!(
                released.recv_timeout(Duration::from_secs(2)),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected),
                "capture {pass} retained its D3D11 device or output textures"
            );
            assert!(
                callback.upgrade().is_none(),
                "capture {pass} retained Closed"
            );
        }
    }

    fn watch_d3d_release(window: &Window) -> std::sync::mpsc::Receiver<()> {
        use windows::Foundation::DeferralCompletedHandler;

        // D3D retains this COM object as private data until the last owner dies.
        // Its captured sender disconnects the receiver without a polling loop.
        let (sender, receiver) = std::sync::mpsc::channel();
        let marker = DeferralCompletedHandler::new(move || {
            let _ = &sender;
            Ok(())
        });
        let key = DeferralCompletedHandler::IID;
        let marker = marker.cast::<windows::core::IUnknown>().unwrap();
        // SAFETY: The device and textures are live and retain their own COM references.
        unsafe {
            let device = window.context.immediate.GetDevice().unwrap();
            device.SetPrivateDataInterface(&key, &marker).unwrap();
            for output in &window.outputs {
                output
                    .texture
                    .SetPrivateDataInterface(&key, &marker)
                    .unwrap();
            }
        }
        receiver
    }

    fn readback(window: &Window) -> tiny_skia::Pixmap {
        let mut pixels = tiny_skia::Pixmap::new(WIDTH, HEIGHT).unwrap();
        let props = bitmap_properties(
            D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            D2D1_ALPHA_MODE_PREMULTIPLIED,
        );
        // SAFETY: The copy matches the output format. Read only mapped rows before Unmap.
        unsafe {
            let output = &window.outputs[0].bitmap;
            let bitmap = window
                .dc
                .CreateBitmap(output.GetPixelSize(), None, 0, &props)
                .unwrap();
            bitmap.CopyFromBitmap(None, output, None).unwrap();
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
