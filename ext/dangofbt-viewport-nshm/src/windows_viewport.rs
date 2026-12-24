//! Desktop previews use the window's D3D11 device and stay inside NSH's clip stack.

mod d3d;

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

use dangofbt_viewport::frame::ViewportTargetSpec;
use dangofbt_viewport::scene_buffers::{Floor, SceneBuffers};
use nsh_platform_windows::{ComponentContext, NativeComponent};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_PROPERTIES1, D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap1, ID2D1Device,
    ID2D1Device2, ID2D1DeviceContext,
};
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Dxgi::{Common::DXGI_FORMAT_B8G8R8A8_UNORM, IDXGISurface};
use windows::core::Interface;

use crate::gpu_viewport::{Preview, watch};
use crate::viewport_scene::Scene;

pub(super) fn create(cx: ComponentContext) -> Box<dyn NativeComponent> {
    let preview = Arc::new(Mutex::new(Preview::default()));
    let wake = cx.clone();
    Box::new(Viewport {
        cx,
        clock: watch(Arc::clone(&preview), move || wake.redraw()),
        preview,
        gpu: RefCell::new(None),
        available: Cell::new(None),
    })
}

struct Viewport {
    cx: ComponentContext,
    clock: mpsc::SyncSender<()>,
    preview: Arc<Mutex<Preview>>,
    gpu: RefCell<Option<Presenter>>,
    available: Cell<Option<bool>>,
}

impl NativeComponent for Viewport {
    fn set_prop(&mut self, name: &str, value: Option<&serde_json::Value>) {
        if name == "config"
            && let Some(config) = value.and_then(serde_json::Value::as_str)
        {
            let mut state = self.preview.lock().unwrap();
            state.scene.configure(config);
            state.target = None;
        }
    }

    fn draw(&self, dc: &ID2D1DeviceContext, size: (f32, f32)) {
        if size.0 <= 0.0 || size.1 <= 0.0 {
            return;
        }
        let result = self.present(dc, size);
        let available = result.is_ok();
        if self.available.replace(Some(available)) != Some(available) {
            if let Err(error) = result {
                eprintln!("3D preview: {error}");
            }
            let backend = if available {
                "gpu"
            } else {
                "projected-fallback"
            };
            self.cx
                .emit("availability", serde_json::json!({"backend": backend}));
        }
    }
}

impl Viewport {
    fn present(&self, dc: &ID2D1DeviceContext, (width, height): (f32, f32)) -> Result<(), String> {
        let (mut x, mut y) = (0.0, 0.0);
        // SAFETY: NSH lends the current drawing context on its UI thread.
        let device = unsafe {
            dc.GetDpi(&mut x, &mut y);
            dc.GetDevice().map_err(|e| e.to_string())?
        };
        let scale = (x / 96.0).min(4096.0 / width.max(height));
        let target = ViewportTargetSpec {
            width: (width * scale).round().max(1.0) as u32,
            height: (height * scale).round().max(1.0) as u32,
            scale_factor: scale,
        };
        let mut gpu = self.gpu.borrow_mut();
        if gpu.as_ref().is_none_or(|view| view.device != device) {
            *gpu = None;
            *gpu = Some(Presenter::new(device)?);
        }
        let view = gpu.as_mut().unwrap();
        let mut state = self.preview.lock().unwrap();
        let mut interaction = None;
        if state.target != Some(target) || view.bitmap.is_none() {
            state.scene.prepare_draw(Instant::now(), target);
            view.update(dc, &state.scene, target)
                .map_err(|e| e.to_string())?;
            state.target = Some(target);
            interaction = state.scene.interaction_event(target);
            let _ = self.clock.try_send(());
        }
        drop(state);
        if let Some(event) = interaction {
            self.cx.emit("interaction", event);
        }
        let dest = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: width,
            bottom: height,
        };
        // SAFETY: The bitmap wraps the resolved texture of this context's own device.
        unsafe {
            dc.DrawBitmap(
                view.bitmap.as_ref().unwrap(),
                Some(&dest),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
        }
        Ok(())
    }
}

struct Presenter {
    device: ID2D1Device,
    renderer: d3d::Renderer,
    buffers: SceneBuffers,
    bitmap: Option<ID2D1Bitmap1>,
}

impl Presenter {
    fn new(device: ID2D1Device) -> Result<Self, String> {
        // SAFETY: Query interfaces on the live Direct2D device, never a second adapter.
        let d3d: ID3D11Device = unsafe {
            device
                .cast::<ID2D1Device2>()
                .and_then(|d| d.GetDxgiDevice())
                .and_then(|dxgi| dxgi.cast())
                .map_err(|e| e.to_string())?
        };
        let renderer = d3d::Renderer::new(&d3d)?;
        let buffers = SceneBuffers::new(renderer.geometry());
        Ok(Self {
            device,
            renderer,
            buffers,
            bitmap: None,
        })
    }

    fn update(
        &mut self,
        dc: &ID2D1DeviceContext,
        scene: &Scene,
        target: ViewportTargetSpec,
    ) -> windows::core::Result<()> {
        let geometry = self.renderer.geometry();
        let camera = scene.camera();
        let (projection, floor) = if let Some(imu) = scene.imu() {
            let projection = self
                .buffers
                .imu(geometry, &imu, imu.model_kind, camera, target);
            (projection, Floor::Imu)
        } else {
            self.buffers.set_joint_accent(scene.joint_accent());
            self.buffers.skeleton(
                geometry,
                scene.pose(),
                scene.height(),
                scene.style(),
                camera.position(),
            );
            for overlay in scene.game_overlay() {
                self.buffers.game_overlay(overlay, camera, target);
            }
            let [x, _, z] = camera.follow_center();
            (
                camera.view_projection_matrix(target.width as f32 / target.height as f32),
                Floor::Radial([x, z]),
            )
        };
        if let Some(bitmap) = &self.bitmap {
            // SAFETY: This view retains the bitmap until the underlying target is resized.
            let size = unsafe { bitmap.GetPixelSize() };
            if size.width != target.width || size.height != target.height {
                self.bitmap = None;
            }
        }
        let output = self
            .renderer
            .render(target, &self.buffers, projection, floor)?;
        if self.bitmap.is_none() {
            let surface: IDXGISurface = output.cast()?;
            let properties = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            // SAFETY: One mip, one sample, premultiplied BGRA; Direct2D retains the surface.
            self.bitmap =
                Some(unsafe { dc.CreateBitmapFromDxgiSurface(&surface, Some(&properties))? });
        }
        Ok(())
    }
}
