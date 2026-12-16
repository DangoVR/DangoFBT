use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

use dangofbt_viewport::frame::ViewportTargetSpec;
use dangofbt_viewport::gpu_renderer::GpuViewportRenderer;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_gpu::{GpuContext, GpuFrame, GpuRenderer, GpuWaker, wgpu};

use crate::viewport_scene::Scene;

#[derive(Default)]
struct Preview {
    scene: Scene,
    target: Option<ViewportTargetSpec>,
}

// One outstanding wake per view. A hidden surface stops sampling as soon as it has
// a changed frame; NSH delivers that wake when the view becomes visible again.
fn watch(preview: Arc<Mutex<Preview>>, waker: GpuWaker) -> mpsc::SyncSender<()> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            loop {
                let interval = {
                    let state = preview.lock().unwrap();
                    let Some(period) = state.target.and_then(|_| state.scene.cadence()) else {
                        break;
                    };
                    period
                };
                match rx.recv_timeout(interval) {
                    Ok(()) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                let mut state = preview.lock().unwrap();
                if let Some(target) = state.target
                    && state.scene.refresh(Instant::now(), target)
                {
                    drop(state);
                    waker.wake();
                    break;
                }
            }
        }
    });
    tx
}

#[derive(Default)]
pub(crate) struct Viewport {
    preview: Arc<Mutex<Preview>>,
    clock: Option<mpsc::SyncSender<()>>,
    renderer: Option<(wgpu::TextureFormat, GpuViewportRenderer)>,
    available: Option<bool>,
}

impl GpuRenderer for Viewport {
    fn prepare(&mut self, cx: &GpuContext<'_>) {
        self.renderer = None;
        self.clock = Some(watch(Arc::clone(&self.preview), cx.waker()));
    }

    fn set_prop(&mut self, name: &str, value: Option<&nsh_core::JsonValue>) {
        if name == "config"
            && let Some(config) = value.and_then(|v| v.as_str())
        {
            self.preview.lock().unwrap().scene.configure(config);
        }
    }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let target = ViewportTargetSpec {
            width: frame.width(),
            height: frame.height(),
            scale_factor: frame.scale(),
        };
        let mut state = self.preview.lock().unwrap();
        let result = encode(&mut self.renderer, &mut state.scene, target, frame);
        let available = result.is_ok();
        state.target = available.then_some(target);
        drop(state);
        if let Some(clock) = &self.clock {
            let _ = clock.try_send(());
        }
        if self.available.replace(available) != Some(available) {
            if let Err(error) = result {
                eprintln!("3D preview: {error}");
            }
            let backend = if available {
                "gpu"
            } else {
                "projected-fallback"
            };
            frame.emit("availability", serde_json::json!({"backend": backend}));
        }
    }
}

fn encode(
    renderer: &mut Option<(wgpu::TextureFormat, GpuViewportRenderer)>,
    scene: &mut Scene,
    target: ViewportTargetSpec,
    frame: &mut GpuFrame<'_>,
) -> Result<(), String> {
    let format = frame.format();
    if renderer.as_ref().is_none_or(|(old, _)| *old != format) {
        let gpu = GpuViewportRenderer::from_host(frame.device(), frame.queue(), format)?;
        *renderer = Some((format, gpu));
    }
    let (_, gpu) = renderer.as_mut().unwrap();
    scene.refresh(Instant::now(), target);
    let output = frame.target().clone();
    if let Some(imu) = scene.imu() {
        gpu.encode_imu_to_view(
            &imu,
            imu.model_kind,
            scene.camera(),
            target,
            &output,
            frame.encoder(),
        )
    } else {
        gpu.encode_skeleton_to_view(
            scene.pose(),
            scene.height(),
            scene.style(),
            scene.camera(),
            target,
            &output,
            frame.encoder(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub(crate) struct SoftwareViewportProps {
    /// Scene settings and cumulative camera input shared with the GPU renderer.
    pub(crate) config: Prop<SharedString>,
}

/// Projects a scene into an RGBA image when the host cannot present a GPU frame.
#[component]
pub(crate) fn SoftwareViewport(props: SoftwareViewportProps) -> impl IntoElement {
    let scene = Arc::new(Mutex::new(Scene::default()));
    let source = signal(ImageSrc::rgba(1, 1, [0; 4]));
    effect(move || {
        let scene = Arc::clone(&scene);
        let mut config = Some(props.config.get());
        // NSH cancels this owner's task on prop changes and unmount. Only one
        // raster is in flight; the UI thread never waits for the pixel buffer.
        spawn(async move {
            loop {
                let settings = config.take();
                let state = Arc::clone(&scene);
                let next = blocking(move || {
                    let mut scene = state.lock().unwrap();
                    if let Some(config) = &settings {
                        scene.configure(config);
                    }
                    let target = scene.software_target()?;
                    let changed = scene.refresh(Instant::now(), target);
                    let frame =
                        (changed || settings.is_some()).then(|| scene.draw_software(target));
                    Some((frame, scene.cadence()))
                })
                .await;
                let Ok(Some((frame, interval))) = next else {
                    break;
                };
                if let Some(frame) = frame {
                    source.set(ImageSrc::rgba(frame.width, frame.height, frame.pixels));
                }
                let Some(period) = interval else { break };
                timer(period).await;
            }
        });
    });
    image(move || source.get())
        .object_fit(ResizeMode::Stretch)
        .w_full()
        .h_full()
}
