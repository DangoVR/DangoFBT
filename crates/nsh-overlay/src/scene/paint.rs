use nsh_core::{
    Borders, Color, CornerRadii, Corners, NodeId, Point, Points, ROOT_ID, Size,
    shape::{self, Segment},
};
use nsh_engine::gpu::GpuViews;
use tiny_skia::{
    FillRule, FilterQuality, IntRect, Mask, Paint, PathBuilder, Pattern, Pixmap, PixmapPaint,
    PixmapRef, Rect, SpreadMode, Transform,
};

use super::{Frame, Node, Scene};

impl Scene {
    pub(crate) fn draw(&self, target: &mut Pixmap, scale: f32, gpu: &GpuViews) {
        Painter {
            scene: self,
            scale,
            gpu,
        }
        .draw_node(ROOT_ID, Point::default(), target);
    }
}

struct Painter<'a> {
    scene: &'a Scene,
    scale: f32,
    gpu: &'a GpuViews,
}

impl Painter<'_> {
    fn draw_node(&self, id: NodeId, parent: Point<Points>, target: &mut Pixmap) {
        let Some(node) = self.scene.node(id) else {
            return;
        };
        if !node.shown() {
            return;
        }
        let frame = node.placed(parent);
        let style = &node.style;
        let path = style.clip_path().map(|clip| clip.resolve(frame.size));
        let rounded = style.radii().fit(frame.size);
        let group = node.opacity() < 1.0
            && (!node.children.is_empty()
                || node.text.is_some()
                || self.gpu.has(id)
                || style.borders.is_visible());
        let clip_children = style.overflow_hidden && !node.children.is_empty();
        if path.is_none() && !group && !clip_children {
            self.contents(id, node, frame, target, node.opacity());
            return;
        }

        // A layer clips all descendants, including glyphs, and applies group opacity only once.
        let mut extent = if style.overflow_hidden {
            frame
        } else {
            node.overflow.map_or(frame, |area| area + frame.origin)
        };
        if let Some((bounds, _)) = path {
            extent = extent.intersect(&(bounds + frame.origin));
        }
        let Some(area) = pixels(extent, self.scale, target) else {
            return;
        };
        let Some(mut layer) = Pixmap::new(area.width(), area.height()) else {
            return;
        };
        let origin = Point::new(
            Points(area.x() as f32 / self.scale),
            Points(area.y() as f32 / self.scale),
        );
        let local = frame - origin;
        self.contents(id, node, local, &mut layer, 1.0);
        if clip_children && !rounded.is_zero() {
            mask_layer(&mut layer, local, rounded, self.scale);
        }
        if let Some((bounds, radii)) = path
            && !radii.is_zero()
        {
            mask_layer(&mut layer, bounds + local.origin, radii, self.scale);
        }
        let paint = PixmapPaint {
            opacity: node.opacity(),
            ..Default::default()
        };
        target.draw_pixmap(
            area.x(),
            area.y(),
            layer.as_ref(),
            &paint,
            Transform::identity(),
            None,
        );
    }

    fn contents(&self, id: NodeId, node: &Node, frame: Frame, target: &mut Pixmap, opacity: f32) {
        let scale = self.scale;
        let radii = node.style.radii().fit(frame.size);
        let visible = pixels(frame, scale, target);
        if let Some(clip) = visible {
            let color = node
                .animated
                .background
                .unwrap_or(node.style.background_color);
            if !color.is_transparent() {
                fill(target, frame, radii, scale, &solid(color, opacity));
            }
            if self.gpu.has(id) {
                self.gpu.with_frame(id, |image| {
                    // The pattern includes padding columns. Sample only the live width.
                    let Some(source) =
                        PixmapRef::from_bytes(&image.pixels, image.stride / 4, image.height)
                    else {
                        return;
                    };
                    let transform = Transform::from_row(
                        frame.size.width.0 * scale / image.width as f32,
                        0.0,
                        0.0,
                        frame.size.height.0 * scale / image.height as f32,
                        frame.origin.x.0 * scale,
                        frame.origin.y.0 * scale,
                    );
                    let shader = Pattern::new(
                        source,
                        SpreadMode::Pad,
                        FilterQuality::Nearest,
                        opacity,
                        transform,
                    );
                    fill(
                        target,
                        frame,
                        radii,
                        scale,
                        &Paint {
                            shader,
                            ..Default::default()
                        },
                    );
                });
            }
            if let Some((layout, content)) = &node.text {
                let at = frame.origin + content.origin;
                crate::text::paint(
                    layout,
                    target,
                    [at.x.0 * scale, at.y.0 * scale],
                    clip,
                    opacity,
                );
            }
        }
        for &child in &node.children {
            self.draw_node(child, frame.origin, target);
        }
        let mut borders = node.style.borders;
        if let Some(color) = node.animated.border_color {
            borders.colors = [color; 4];
        }
        if visible.is_some() && borders.is_visible() {
            border(target, frame, radii, scale, borders, opacity);
        }
    }
}

fn pixels(frame: Frame, scale: f32, target: &Pixmap) -> Option<IntRect> {
    IntRect::from_ltrb(
        (frame.left().0 * scale).round().max(0.0) as i32,
        (frame.top().0 * scale).round().max(0.0) as i32,
        (frame.right().0 * scale).round().min(target.width() as f32) as i32,
        (frame.bottom().0 * scale)
            .round()
            .min(target.height() as f32) as i32,
    )
}

fn solid(color: Color, opacity: f32) -> Paint<'static> {
    let [r, g, b, a] = color.0.to_be_bytes();
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, (a as f32 * opacity).round() as u8);
    paint
}

fn outline(frame: Frame, radii: CornerRadii, scale: f32) -> PathBuilder {
    let mut path = PathBuilder::new();
    let corners = radii.corners().map(|&r| Size::new(r, r));
    append(&mut path, frame, corners, radii.continuous, scale);
    path
}

fn append(
    path: &mut PathBuilder,
    frame: Frame,
    corners: Corners<Size<Points>>,
    continuous: bool,
    scale: f32,
) {
    shape::rounded_rect(
        frame,
        corners,
        continuous,
        false,
        &mut |segment| match segment {
            Segment::Move(p) => path.move_to(p.x.0 * scale, p.y.0 * scale),
            Segment::Line(p) => path.line_to(p.x.0 * scale, p.y.0 * scale),
            Segment::Cubic([a, b, p]) => path.cubic_to(
                a.x.0 * scale,
                a.y.0 * scale,
                b.x.0 * scale,
                b.y.0 * scale,
                p.x.0 * scale,
                p.y.0 * scale,
            ),
            Segment::Close => path.close(),
        },
    );
}

fn fill(target: &mut Pixmap, frame: Frame, radii: CornerRadii, scale: f32, paint: &Paint<'_>) {
    if radii.is_zero() {
        if let Some(rect) = Rect::from_xywh(
            frame.left().0 * scale,
            frame.top().0 * scale,
            frame.size.width.0 * scale,
            frame.size.height.0 * scale,
        ) {
            target.fill_rect(rect, paint, Transform::identity(), None);
        }
    } else if let Some(path) = outline(frame, radii, scale).finish() {
        target.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn mask_layer(layer: &mut Pixmap, frame: Frame, radii: CornerRadii, scale: f32) {
    if let Some(path) = outline(frame, radii, scale).finish() {
        let mut mask = Mask::new(layer.width(), layer.height()).unwrap();
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
        layer.apply_mask(&mask);
    }
}

fn border(
    target: &mut Pixmap,
    frame: Frame,
    radii: CornerRadii,
    scale: f32,
    borders: Borders,
    opacity: f32,
) {
    let mut path = outline(frame, radii, scale);
    let w = borders.widths;
    let inner = Frame::from_corners(
        frame.origin + Point::new(w.left, w.top),
        frame.bottom_right() - Point::new(w.right, w.bottom),
    );
    if !inner.is_empty() {
        let corner = |r: Points, x: Points, y: Points| {
            Size::new((r - x).max(Points::ZERO), (r - y).max(Points::ZERO))
        };
        let corners = Corners {
            top_left: corner(radii.top_left, w.left, w.top),
            top_right: corner(radii.top_right, w.right, w.top),
            bottom_right: corner(radii.bottom_right, w.right, w.bottom),
            bottom_left: corner(radii.bottom_left, w.left, w.bottom),
        };
        append(&mut path, inner, corners, radii.continuous, scale);
    }
    let Some(path) = path.finish() else { return };
    let color = borders.colors[0];
    if borders.colors.iter().all(|&c| c == color) {
        target.fill_path(
            &path,
            &solid(color, opacity),
            FillRule::EvenOdd,
            Transform::identity(),
            None,
        );
        return;
    }
    let mut mask = Mask::new(target.width(), target.height()).unwrap();
    mask.fill_path(&path, FillRule::EvenOdd, true, Transform::identity());
    let corners = |r: Frame| [r.origin, r.top_right(), r.bottom_right(), r.bottom_left()];
    let outer = corners(frame);
    let inset = corners(inner);
    for (i, color) in borders.colors.into_iter().enumerate() {
        if color.is_transparent() || borders.width(i) <= Points::ZERO {
            continue;
        }
        let next = (i + 1) % 4;
        let mut side = PathBuilder::new();
        side.move_to(outer[i].x.0 * scale, outer[i].y.0 * scale);
        for point in [outer[next], inset[next], inset[i]] {
            side.line_to(point.x.0 * scale, point.y.0 * scale);
        }
        side.close();
        if let Some(side) = side.finish() {
            target.fill_path(
                &side,
                &solid(color, opacity),
                FillRule::Winding,
                Transform::identity(),
                Some(&mask),
            );
        }
    }
}
