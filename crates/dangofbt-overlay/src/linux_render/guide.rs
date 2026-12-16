use dangofbt_viewport::assets::ViewportAssets;
use dangofbt_viewport::camera::OrbitCamera;
use dangofbt_viewport::frame::{RgbaFrame, ViewportTargetSpec};
use dangofbt_viewport::gpu_renderer::GpuViewportRenderer;
use dangofbt_viewport::guide::GuideMotion;
use pangocairo::cairo::{Format, ImageSurface};

use crate::demonstration::{SIDE, camera, premultiply};

const TARGET: ViewportTargetSpec = ViewportTargetSpec {
    width: SIDE,
    height: SIDE,
    scale_factor: 1.0,
};

pub(super) struct Guide {
    renderer: GpuViewportRenderer,
    camera: OrbitCamera,
    frame: RgbaFrame,
    layer: ImageSurface,
    last: Option<(GuideMotion, f32)>,
}

impl Guide {
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self {
            renderer: GpuViewportRenderer::new_headless(&ViewportAssets::load_bundled()?)?,
            camera: camera(),
            frame: RgbaFrame::default(),
            layer: ImageSurface::create(Format::ARgb32, SIDE as i32, SIDE as i32)
                .map_err(|e| e.to_string())?,
            last: None,
        })
    }

    pub(super) fn image(
        &mut self,
        motion: GuideMotion,
        phase: f32,
    ) -> Result<&ImageSurface, String> {
        if self.last != Some((motion, phase)) {
            self.renderer.render_guide_rgba_into(
                motion,
                phase,
                &self.camera,
                TARGET,
                &mut self.frame,
            )?;
            let mut data = self.layer.data().map_err(|e| e.to_string())?;
            for (dst, &pixel) in data
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(self.frame.pixels.as_chunks::<4>().0)
            {
                *dst = premultiply(pixel);
            }
            self.last = Some((motion, phase));
        }
        Ok(&self.layer)
    }
}
