use std::f64::consts::{FRAC_PI_2, TAU};
use std::path::Path;

use dangofbt_overlay::Panel;
use dangofbt_viewport::guide::GuideMotion;
use pangocairo::cairo::{self, Context, Format, ImageSurface, ImageSurfaceDataOwned, Operator};

use crate::demonstration::{LEFT, TOP, Visual};
use crate::pointer::{Cursor, FOOTER, GUIDE_RIGHT, HEIGHT, WIDTH, controls};

mod guide;
#[cfg(test)]
mod tests;
mod text;

pub(super) use text::register_fonts;

const PRIMARY: u32 = 0x36d9d9;
const INK: u32 = 0xfff9f2;
const BUTTON: u32 = 0x39414a;
const DARK: u32 = 0x10191c;
const STATUS_STRIP: [f32; 4] = [FOOTER[0], 234.0, FOOTER[2], 440.0];

type DrawResult<T> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct Renderer {
    frame: Option<ImageSurfaceDataOwned>,
    guide: Option<guide::Guide>,
}

pub(super) struct Scene {
    base: ImageSurface,
    controls: Vec<text::Label>,
    motion: Option<GuideMotion>,
}

fn surface() -> Result<ImageSurface, cairo::Error> {
    ImageSurface::create(Format::ARgb32, WIDTH as i32, HEIGHT as i32)
}

impl Renderer {
    pub(super) fn new(_adapter: u32) -> Result<Self, String> {
        let frame = surface().map_err(|e| e.to_string())?;
        Ok(Self {
            frame: Some(frame.take_data().map_err(|e| e.to_string())?),
            guide: None,
        })
    }

    pub(super) fn prepare(&mut self, panel: &Panel) -> Result<Scene, String> {
        let scene = Scene::prepare(panel).map_err(|e| format!("prepare VR panel: {e}"))?;
        if scene.motion.is_none() {
            self.guide = None;
        }
        Ok(scene)
    }

    pub(super) fn draw(
        &mut self,
        scene: &Scene,
        _slot: usize,
        pose: f32,
        cursor: Cursor,
    ) -> Result<&mut [u8], String> {
        let model = if let Some(motion) = scene.motion {
            let guide = match &mut self.guide {
                Some(guide) => guide,
                None => self.guide.insert(guide::Guide::new()?),
            };
            Some(guide.image(motion, pose)?)
        } else {
            None
        };
        // SetOverlayRaw copies the pixels before returning, so one surface is enough.
        let target = self
            .frame
            .take()
            .expect("renderer owns its frame")
            .into_inner();
        scene
            .draw(&target, model, cursor)
            .map_err(|e| format!("draw VR panel: {e}"))?;
        Ok(self
            .frame
            .insert(target.take_data().map_err(|e| e.to_string())?)
            .as_mut())
    }
}

impl Scene {
    fn prepare(panel: &Panel) -> DrawResult<Self> {
        let base = surface()?;
        let cr = Context::new(&base)?;
        let mut options = cairo::FontOptions::new()?;
        options.set_antialias(cairo::Antialias::Gray);
        cr.set_font_options(&options);
        text::prompt(&cr, panel)?;
        let motion = match panel.motion.map(Visual::prepare).transpose()? {
            None => None,
            Some(Visual::Pose {
                width,
                height,
                pixels,
            }) => {
                height_image(&cr, width, height, pixels)?;
                None
            }
            Some(Visual::Rig(motion)) => Some(motion),
        };
        if panel.motion.is_some() {
            divider(&cr, GUIDE_RIGHT, 92.0, 628.0)?;
        }
        if let Some(menu) = &panel.menu {
            text::metrics(&cr, menu, &panel.locale)?;
        }
        let mut labels = Vec::with_capacity(panel.buttons.len() + panel.tools.len());
        for (index, (button, rect)) in controls(panel).enumerate() {
            let primary = index == 0 && !panel.buttons.is_empty();
            let style = if index < panel.buttons.len() {
                (44, 16.0)
            } else {
                (34, 10.0)
            };
            let label = text::Label::fit(&cr, &button.label, rect, style, &panel.locale)?;
            rounded(&cr, rect, 22.0);
            color(&cr, if primary { PRIMARY } else { BUTTON }, 1.0);
            cr.fill()?;
            label.draw(&cr, if primary { DARK } else { INK }, false)?;
            labels.push(label);
        }
        if labels.is_empty() && !panel.input_hint.is_empty() {
            text::Label::fit(&cr, &panel.input_hint, FOOTER, (34, 10.0), &panel.locale)?.draw(
                &cr,
                INK,
                panel.placement.bounded().opacity_percent < 100,
            )?;
        }
        cr.status()?;
        Ok(Self {
            base,
            controls: labels,
            motion,
        })
    }

    fn draw(
        &self,
        target: &ImageSurface,
        model: Option<&ImageSurface>,
        cursor: Cursor,
    ) -> Result<(), cairo::Error> {
        let cr = Context::new(target)?;
        cr.set_operator(Operator::Source);
        cr.set_source_surface(&self.base, 0.0, 0.0)?;
        cr.paint()?;
        cr.set_operator(Operator::Over);
        if let Some(model) = model {
            cr.set_source_surface(model, f64::from(LEFT), f64::from(TOP))?;
            cr.paint()?;
        }
        if let Some(label) = cursor.hover.and_then(|index| self.controls.get(index)) {
            let [x, y, right, bottom] = label.rect;
            color(&cr, INK, 1.0);
            rounded(&cr, [x - 7.0, y - 7.0, right + 7.0, bottom + 7.0], 28.0);
            cr.set_line_width(5.0);
            cr.stroke()?;
            if cursor.pressed {
                rounded(&cr, label.rect, 22.0);
                cr.fill()?;
                label.draw(&cr, DARK, false)?;
            }
        }
        for [x, y] in cursor.points.into_iter().flatten() {
            cr.new_sub_path();
            cr.arc(f64::from(x), f64::from(y), 12.0, 0.0, TAU);
            color(&cr, INK, 1.0);
            cr.fill_preserve()?;
            color(&cr, DARK, 1.0);
            cr.set_line_width(4.0);
            cr.stroke()?;
        }
        cr.status()
    }
}

// Cairo stores ARGB32 as BGRA on SteamVR's little-endian Linux targets. Swap
// the sources instead of shuffling every pixel before each SetOverlayRaw.
fn color(cr: &Context, rgb: u32, alpha: f64) {
    let [_, r, g, b] = rgb.to_be_bytes();
    cr.set_source_rgba(
        f64::from(b) / 255.0,
        f64::from(g) / 255.0,
        f64::from(r) / 255.0,
        alpha,
    );
}

fn rounded(cr: &Context, rect: [f32; 4], radius: f64) {
    let [left, top, right, bottom] = rect.map(f64::from);
    cr.new_sub_path();
    for (x, y, quarter) in [
        (right - radius, top + radius, -1.0),
        (right - radius, bottom - radius, 0.0),
        (left + radius, bottom - radius, 1.0),
        (left + radius, top + radius, 2.0),
    ] {
        cr.arc(
            x,
            y,
            radius,
            quarter * FRAC_PI_2,
            (quarter + 1.0) * FRAC_PI_2,
        );
    }
    cr.close_path();
}

fn divider(cr: &Context, x: f32, top: f32, bottom: f32) -> Result<(), cairo::Error> {
    cr.rectangle(
        f64::from(x - 1.0),
        f64::from(top),
        2.0,
        f64::from(bottom - top),
    );
    color(cr, INK, 0.18);
    cr.fill()
}

fn height_image(cr: &Context, width: u32, height: u32, rgba: Vec<u8>) -> DrawResult<()> {
    let image = ImageSurface::create_for_data(
        rgba,
        Format::ARgb32,
        width as i32,
        height as i32,
        (4 * width) as i32,
    )?;
    let scale = (f64::from(GUIDE_RIGHT - 84.0) / f64::from(width)).min(640.0 / f64::from(height));
    cr.save()?;
    cr.translate(f64::from(12.0 + GUIDE_RIGHT) * 0.5, 360.0);
    cr.scale(scale, scale);
    cr.set_source_surface(&image, -0.5 * f64::from(width), -0.5 * f64::from(height))?;
    cr.paint()?;
    cr.restore()?;
    Ok(())
}

pub(super) fn save_preview(image: &mut [u8], path: &Path) -> Result<(), String> {
    for [r, g, b, a] in image.as_chunks_mut::<4>().0 {
        if *a != 0 && *a != 255 {
            for channel in [r, g, b] {
                *channel = ((u16::from(*channel) * 255 + u16::from(*a) / 2) / u16::from(*a)) as u8;
            }
        }
    }
    let file =
        std::fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(file, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(image).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())
}
