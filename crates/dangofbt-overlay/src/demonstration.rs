use std::sync::{Arc, Mutex};

use dangofbt_viewport::camera::{GuideView, OrbitCamera};
use dangofbt_viewport::frame::ViewportTargetSpec;
use dangofbt_viewport::gpu_renderer::GpuViewportRenderer;
use dangofbt_viewport::guide::{GuideFrame, GuideMotion};
use nsh_core::element::Registry;
use nsh_gpu::{GpuContext, GpuFrame, GpuRegistry, GpuRenderer, GpuWaker};
use tiny_skia::Pixmap;

use crate::Motion;

#[derive(Default)]
struct State {
    pose: Option<GuideFrame>,
    waker: Option<GpuWaker>,
    error: Option<String>,
    #[cfg(test)]
    renderer: std::sync::Weak<()>,
}

pub(super) fn guide_motion(motion: Motion) -> Option<GuideMotion> {
    Some(match motion {
        Motion::Stand => GuideMotion::Stand,
        Motion::Step => GuideMotion::Step,
        Motion::Bend => GuideMotion::Bend,
        Motion::ReachLeft => GuideMotion::ReachLeft,
        Motion::ReachRight => GuideMotion::ReachRight,
        Motion::Heels => GuideMotion::Heels,
        Motion::Arms => GuideMotion::Arms,
        Motion::Lean => GuideMotion::Lean,
        Motion::MeasureLegFloor => GuideMotion::MeasureLegFloor,
        Motion::MeasureLegKnee => GuideMotion::MeasureLegKnee,
        Motion::MeasureLegHip => GuideMotion::MeasureLegHip,
        Motion::MeasureArms => GuideMotion::MeasureArms,
        Motion::MeasureArmsForward => GuideMotion::MeasureArmsForward,
        Motion::MeasureArmsBent => GuideMotion::MeasureArmsBent,
        Motion::Height(_) => return None,
    })
}

pub(super) struct Guide(Arc<Mutex<State>>);

impl Guide {
    pub(super) fn install(registry: &mut Registry) -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let guide = Self(Arc::clone(&state));
        registry.gpu_renderer("dangofbt/guide", move || Renderer {
            state: Arc::clone(&state),
            gpu: None,
            #[cfg(test)]
            lifetime: Arc::new(()),
        });
        guide
    }

    #[cfg(test)]
    pub(super) fn renderer_lifetime(&self) -> std::sync::Weak<()> {
        self.0.lock().unwrap().renderer.clone()
    }

    /// Updates the requested 3D guide pose. Returns `true` when the displayed 3D
    /// motion changed to a different active motion and needs a fresh GPU frame.
    pub(super) fn set(&self, motion: Option<Motion>, phase: Option<f32>) -> Result<bool, String> {
        let pose = motion.and_then(guide_motion).map(|rig| match phase {
            Some(p) if rig != GuideMotion::Stand => GuideFrame::at(rig, p),
            _ => GuideFrame::keyframe(rig),
        });
        let mut state = self.0.lock().unwrap();
        if let Some(error) = state.error.take() {
            return Err(error);
        }
        let motion_switched =
            pose.is_some() && state.pose.map(|f| f.motion) != pose.map(|f| f.motion);
        if state.pose != pose {
            state.pose = pose;
            if let Some(waker) = state.waker.clone() {
                drop(state);
                waker.wake();
            }
        }
        Ok(motion_switched)
    }
}

struct Renderer {
    state: Arc<Mutex<State>>,
    gpu: Option<(nsh_gpu::wgpu::TextureFormat, GpuViewportRenderer)>,
    #[cfg(test)]
    lifetime: Arc<()>,
}

impl GpuRenderer for Renderer {
    fn prepare(&mut self, cx: &GpuContext<'_>) {
        self.gpu = None;
        let mut state = self.state.lock().unwrap();
        state.waker = Some(cx.waker());
        #[cfg(test)]
        {
            state.renderer = Arc::downgrade(&self.lifetime);
        }
    }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let pose = self.state.lock().unwrap().pose;
        match pose {
            Some(guide) => {
                if let Err(error) = self.encode(frame, guide) {
                    self.state.lock().unwrap().error = Some(error);
                }
            }
            None => {
                let output = frame.target().clone();
                let _pass =
                    frame
                        .encoder()
                        .begin_render_pass(&nsh_gpu::wgpu::RenderPassDescriptor {
                            label: Some("dangofbt-guide-clear"),
                            color_attachments: &[Some(nsh_gpu::wgpu::RenderPassColorAttachment {
                                view: &output,
                                depth_slice: None,
                                resolve_target: None,
                                ops: nsh_gpu::wgpu::Operations {
                                    load: nsh_gpu::wgpu::LoadOp::Clear(
                                        nsh_gpu::wgpu::Color::TRANSPARENT,
                                    ),
                                    store: nsh_gpu::wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                            multiview_mask: None,
                        });
            }
        }
    }
}

impl Renderer {
    fn encode(&mut self, frame: &mut GpuFrame<'_>, guide: GuideFrame) -> Result<(), String> {
        // Shared DX12 targets are BGRA. A fallback on a different adapter can switch to RGBA.
        let format = frame.format();
        if self
            .gpu
            .as_ref()
            .is_none_or(|(previous, _)| *previous != format)
        {
            let gpu = GpuViewportRenderer::from_host(frame.device(), frame.queue(), format)?;
            self.gpu = Some((format, gpu));
        }
        let (_, gpu) = self.gpu.as_mut().unwrap();
        let target = ViewportTargetSpec {
            width: frame.width(),
            height: frame.height(),
            scale_factor: frame.scale(),
        };
        let camera = OrbitCamera::new_guide_for_motion(GuideView::ThreeQuarter, Some(guide.motion));
        let output = frame.target().clone();
        gpu.encode_guide_frame_to_view(guide, &camera, target, &output, frame.encoder())
    }
}

pub(super) fn image(uri: &str) -> Result<Pixmap, String> {
    let bytes: &[u8] = match uri {
        "asset:/height/TouchFloor" => {
            include_bytes!("../../../assets/images/user-height/touch-floor.webp")
        }
        "asset:/height/PointDown" => {
            include_bytes!("../../../assets/images/user-height/controller-ok.webp")
        }
        "asset:/height/StandTall" => {
            include_bytes!("../../../assets/images/user-height/stand-still.webp")
        }
        "asset:/height/LookForward" => {
            include_bytes!("../../../assets/images/user-height/look-forward-ok.webp")
        }
        _ => return Err(format!("unknown height illustration: {uri}")),
    };
    let mut decoder =
        image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let (width, height) = decoder.dimensions();
    let mut pixmap =
        Pixmap::new(width, height).ok_or_else(|| format!("invalid illustration size: {uri}"))?;
    decoder
        .read_image(pixmap.data_mut())
        .map_err(|e| e.to_string())?;
    for [r, g, b, a] in pixmap.data_mut().as_chunks_mut::<4>().0 {
        let scale = |c: u8| ((u16::from(c) * u16::from(*a) + 127) / 255) as u8;
        *r = scale(*r);
        *g = scale(*g);
        *b = scale(*b);
    }
    Ok(pixmap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_illustrations_show_distinct_premultiplied_poses() {
        let mut previous = None;
        for pose in ["TouchFloor", "PointDown", "StandTall", "LookForward"] {
            let pixmap = image(&format!("asset:/height/{pose}")).unwrap();
            let pixels = pixmap.data().as_chunks::<4>().0;
            assert!(
                pixels.iter().filter(|p| p[3] == 255).count() > 1000,
                "missing {pose}"
            );
            assert!(pixels.iter().all(|p| p[..3].iter().all(|&c| c <= p[3])));
            assert!(
                previous.as_ref().map(Pixmap::data) != Some(pixmap.data()),
                "{pose} repeated the previous illustration"
            );
            previous = Some(pixmap);
        }
    }
}
