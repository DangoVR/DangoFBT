//! Deterministic software preview for host surfaces without a GPU renderer.

use crate::StagedSkeletonPose;
use crate::camera::OrbitCamera;
use crate::math::{self, Mat4, Vec3};
use crate::skeleton_scene::{
    MOUNT_OUTLINE_RADIUS, MountPrimitive, SKELETON_LINE_WIDTH, draw_mounts, draw_tracker_case,
    skeleton_segments,
};

/// Physical framebuffer dimensions and the conversion from logical to physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportTargetSpec {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

/// Rendering output path used to estimate per-viewport GPU attachment memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportRenderPath {
    /// Offscreen resolved color + depth + optional MSAA color + row-aligned readback buffer.
    OffscreenReadback,
    /// External/shared swapchain textures (`slots` single-sample color targets) + depth + optional
    /// MSAA color, with no readback staging buffer.
    SharedOutput { slots: u32 },
}

/// Shared memory-budget policy for 3D viewport targets across native presenters and GPU renderers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportMemoryBudget {
    /// Minimum physical pixel extent for either dimension of a preview target.
    pub min_edge_px: f32,
    /// Maximum physical pixel extent for either dimension of a preview target.
    pub max_edge_px: f32,
    /// Maximum physical pixel area for a preview target (~1536 x 1024 by default).
    pub max_area_px: f32,
    /// Nominal GPU attachment + readback byte ceiling per viewport for selecting MSAA sample count.
    pub max_gpu_bytes: u64,
}

impl Default for ViewportMemoryBudget {
    fn default() -> Self {
        Self {
            min_edge_px: 64.0,
            max_edge_px: 2048.0,
            max_area_px: 1_572_864.0,
            max_gpu_bytes: 48 * 1024 * 1024,
        }
    }
}

impl ViewportMemoryBudget {
    const READBACK_ROW_ALIGNMENT: u64 = 256;

    /// Computes physical framebuffer dimensions within edge and pixel-area budgets.
    #[must_use]
    pub fn target_spec(
        &self,
        width: f32,
        height: f32,
        dpi_scale: f32,
    ) -> Option<ViewportTargetSpec> {
        if !width.is_finite()
            || !height.is_finite()
            || !dpi_scale.is_finite()
            || width <= 0.0
            || height <= 0.0
            || dpi_scale <= 0.0
        {
            return None;
        }
        let area_scale = (self.max_area_px / (width * height)).sqrt();
        let max_scale = (self.max_edge_px / width.max(height)).min(area_scale);
        let scale = (self.min_edge_px / width.min(height))
            .max(dpi_scale)
            .min(max_scale);
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        Some(ViewportTargetSpec {
            width: (width * scale).round().max(1.0) as u32,
            height: (height * scale).round().max(1.0) as u32,
            scale_factor: scale,
        })
    }

    /// Estimates nominal GPU attachment and staging bytes for one viewport target.
    #[must_use]
    pub fn nominal_gpu_bytes(
        width: u32,
        height: u32,
        sample_count: u32,
        path: ViewportRenderPath,
    ) -> u64 {
        let pixels = u64::from(width).saturating_mul(u64::from(height));
        let samples = u64::from(sample_count.max(1));
        let depth_bytes = pixels.saturating_mul(4).saturating_mul(samples);
        let msaa_color_bytes = if samples > 1 {
            pixels.saturating_mul(4).saturating_mul(samples)
        } else {
            0
        };
        match path {
            ViewportRenderPath::OffscreenReadback => {
                let resolved_color = pixels.saturating_mul(4);
                let padded_row = u64::from(width)
                    .saturating_mul(4)
                    .next_multiple_of(Self::READBACK_ROW_ALIGNMENT);
                let readback_bytes = padded_row.saturating_mul(u64::from(height));
                msaa_color_bytes
                    .saturating_add(depth_bytes)
                    .saturating_add(resolved_color)
                    .saturating_add(readback_bytes)
            }
            ViewportRenderPath::SharedOutput { slots } => {
                let shared_slots = pixels.saturating_mul(4).saturating_mul(u64::from(slots));
                msaa_color_bytes
                    .saturating_add(depth_bytes)
                    .saturating_add(shared_slots)
            }
        }
    }

    /// Selects the highest supported MSAA sample count that stays within `max_gpu_bytes`.
    #[must_use]
    pub fn sample_count_for(
        &self,
        width: u32,
        height: u32,
        max_supported: u32,
        path: ViewportRenderPath,
    ) -> u32 {
        if max_supported > 1
            && Self::nominal_gpu_bytes(width, height, max_supported, path) <= self.max_gpu_bytes
        {
            max_supported
        } else {
            1
        }
    }
}

/// Row-major, tightly packed sRGB RGBA8 with straight alpha, top row first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Draws the colored wireframe onto transparent pixels without allocating a scene list.
#[must_use]
pub fn render_skeleton_preview_rgba(
    pose: &StagedSkeletonPose,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
) -> RgbaFrame {
    let mut frame = RgbaFrame::default();
    render_skeleton_preview_rgba_into(pose, camera, target, &mut frame);
    frame
}

/// Redraws into a retained frame. Only target growth beyond its capacity allocates.
/// Zero-sized targets render no pixels; unallocatable dimensions produce an empty frame.
/// Overlapping strokes are composited in bone order in this wireframe preview.
pub fn render_skeleton_preview_rgba_into(
    pose: &StagedSkeletonPose,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
) {
    frame.width = 0;
    frame.height = 0;
    let width = target.width as usize;
    let height = target.height as usize;
    let Some(bytes) = width
        .checked_mul(height)
        .and_then(|count| count.checked_mul(4))
    else {
        frame.pixels.clear();
        return;
    };
    if bytes > frame.pixels.capacity()
        && frame
            .pixels
            .try_reserve_exact(bytes - frame.pixels.len())
            .is_err()
    {
        frame.pixels.clear();
        return;
    }
    frame.width = target.width;
    frame.height = target.height;
    frame.pixels.truncate(bytes);
    frame.pixels.fill(0);
    frame.pixels.resize(bytes, 0);
    draw_skeleton_strokes(pose, camera, target, frame, true);
}

/// Composites the same mount glyphs onto a software-rendered solid skeleton.
pub fn overlay_tracker_mounts(
    pose: &StagedSkeletonPose,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
) {
    draw_skeleton_strokes(pose, camera, target, frame, false);
}

fn draw_skeleton_strokes(
    pose: &StagedSkeletonPose,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
    wireframe: bool,
) {
    let width = frame.width as usize;
    let height = frame.height as usize;
    if width == 0 || height == 0 {
        return;
    }
    let scale = if target.scale_factor.is_finite() && target.scale_factor > 0.0 {
        target.scale_factor
    } else {
        1.0
    };
    let radius = 0.5 * SKELETON_LINE_WIDTH * scale;
    let half_viewport = [width as f32 * 0.5, height as f32 * 0.5];
    let view_projection = camera.view_projection_matrix(half_viewport[0] / half_viewport[1]);
    let limits =
        half_viewport.map(|half| 1.0 + (radius.max(MOUNT_OUTLINE_RADIUS * scale) + 0.5) / half);
    let mut raster = Raster {
        pixels: &mut frame.pixels,
        width,
        height,
        radius,
    };
    if wireframe {
        for (points, color) in skeleton_segments(pose) {
            if let Some(endpoints) = project(points, &view_projection, half_viewport, limits) {
                raster.line(endpoints, color.srgb);
            }
        }
    }
    draw_mounts(pose, 0.0, camera.position(), |primitive| match primitive {
        MountPrimitive::Stroke(points, radius, color) => {
            if let Some(endpoints) = project(points, &view_projection, half_viewport, limits) {
                raster.radius = radius * scale;
                raster.line(endpoints, color.srgb);
            }
        }
        MountPrimitive::Case(model, matrix) => {
            draw_tracker_case(model, matrix, camera.position(), |points, color| {
                raster.face(points, &view_projection, half_viewport, color);
            });
        }
    });
}

pub fn draw_game_overlay(
    overlay: crate::skeleton_scene::GameOverlay,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
) {
    let half = [frame.width as f32 * 0.5, frame.height as f32 * 0.5];
    if half.contains(&0.0) {
        return;
    }
    let matrix = camera.view_projection_matrix(half[0] / half[1]);
    let mut raster = Raster {
        pixels: &mut frame.pixels,
        width: frame.width as usize,
        height: frame.height as usize,
        radius: 0.0,
    };
    overlay.strokes(camera, target, |points, radius, color| {
        raster.radius = radius * target.scale_factor;
        let limits = half.map(|h| 1.0 + (raster.radius + 0.5) / h);
        if let Some(endpoints) = project(points, &matrix, half, limits) {
            raster.line(endpoints, color.srgb);
        }
    });
}

/// Composites procedural 3D guide strokes onto a software-rendered calibration demonstration.
pub fn draw_guide_cues(
    guide: crate::guide::GuideFrame,
    pose: &StagedSkeletonPose,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
) {
    let half = [frame.width as f32 * 0.5, frame.height as f32 * 0.5];
    if half.contains(&0.0) {
        return;
    }
    let matrix = camera.view_projection_matrix(half[0] / half[1]);
    let mut raster = Raster {
        pixels: &mut frame.pixels,
        width: frame.width as usize,
        height: frame.height as usize,
        radius: 0.0,
    };
    crate::guide::emit_cues(guide, pose, |points, radius, color| {
        raster.radius = radius * target.scale_factor;
        let limits = half.map(|h| 1.0 + (raster.radius + 0.5) / h);
        if let Some(endpoints) = project(points, &matrix, half, limits) {
            raster.line(endpoints, color.srgb);
        }
    });
}

fn project(
    points: [Vec3; 2],
    view_projection: &Mat4,
    half_viewport: [f32; 2],
    limits: [f32; 2],
) -> Option<[[f32; 2]; 2]> {
    let [start, end] = points.map(|[x, y, z]| math::mul_vec4(view_projection, [x, y, z, 1.0]));
    if !start.into_iter().chain(end).all(f32::is_finite) {
        return None;
    }
    // Clip the center line before perspective division, retaining thick strokes that cross a side.
    let clip = |[x, y, z, w]: [f32; 4]| {
        let [dx, dy] = [limits[0] * w, limits[1] * w];
        [z, w - z, dx + x, dx - x, dy + y, dy - y]
    };
    let (mut lower, mut upper) = (0.0_f32, 1.0_f32);
    for (a, b) in clip(start).into_iter().zip(clip(end)) {
        if a < 0.0 {
            if b < 0.0 {
                return None;
            }
            lower = lower.max(a / (a - b));
        } else if b < 0.0 {
            upper = upper.min(a / (a - b));
        }
    }
    if lower > upper {
        return None;
    }
    let endpoint = |t: f32| {
        let [x, y, _, w]: [f32; 4] = if t == 0.0 {
            start
        } else if t == 1.0 {
            end
        } else {
            std::array::from_fn(|i| start[i] + (end[i] - start[i]) * t)
        };
        [
            (1.0 + x / w) * half_viewport[0],
            (1.0 - y / w) * half_viewport[1],
        ]
    };
    Some([endpoint(lower), endpoint(upper)])
}

struct Raster<'a> {
    pixels: &'a mut [u8],
    width: usize,
    height: usize,
    radius: f32,
}

impl Raster<'_> {
    fn face(&mut self, points: [Vec3; 3], matrix: &Mat4, half: [f32; 2], rgb: [u8; 3]) {
        // Clipping a triangle against the near plane leaves at most four vertices.
        let clip = points.map(|[x, y, z]| math::mul_vec4(matrix, [x, y, z, 1.0]));
        let mut polygon = [[0.0; 2]; 4];
        let mut count = 0;
        let mut push = |[x, y, _, w]: [f32; 4]| {
            polygon[count] = [(1.0 + x / w) * half[0], (1.0 - y / w) * half[1]];
            count += 1;
        };
        let mut prev = clip[2];
        for point in clip {
            if (prev[2] < 0.0) != (point[2] < 0.0) {
                let t = prev[2] / (prev[2] - point[2]);
                push(std::array::from_fn(|i| prev[i] + t * (point[i] - prev[i])));
            }
            if point[2] >= 0.0 {
                push(point);
            }
            prev = point;
        }
        if count < 3 {
            return;
        }
        let polygon = &polygon[..count];
        let rows = polygon.iter().map(|p| p[1]);
        let top = rows.clone().fold(f32::INFINITY, f32::min);
        let bottom = rows.fold(f32::NEG_INFINITY, f32::max);
        let bound = |value: f32| (value - 0.5).ceil() as usize;
        for y in bound(top)..bound(bottom).min(self.height) {
            let scan = y as f32 + 0.5;
            let mut left = self.width;
            let mut right = 0;
            let [mut ax, mut ay] = polygon[count - 1];
            for &[bx, by] in polygon {
                if (ay > scan) != (by > scan) {
                    let x = bound(ax + (bx - ax) * (scan - ay) / (by - ay));
                    left = left.min(x);
                    right = right.max(x);
                }
                [ax, ay] = [bx, by];
            }
            for x in left..right.min(self.width) {
                let i = (y * self.width + x) * 4;
                self.pixels[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
    }

    fn line(&mut self, [[ax, ay], [bx, by]]: [[f32; 2]; 2], rgb: [u8; 3]) {
        let outer = self.radius + 0.5;
        let outer_sq = outer * outer;
        let inner_sq = (self.radius - 0.5).max(0.0).powi(2);
        let y_min = (ay.min(by) - outer - 0.5).ceil().max(0.0) as usize;
        let y_max = ((ay.max(by) + outer - 0.5).floor() as usize).min(self.height - 1);
        let dx = bx - ax;
        let dy = by - ay;
        let inv_dy = dy.recip();
        let length_sq = dx * dx + dy * dy;
        let inv_length_sq = if length_sq > 0.0 {
            length_sq.recip()
        } else {
            0.0
        };
        for y in y_min..=y_max {
            let py = y as f32 + 0.5 - ay;
            // Scan just the portion of the stroke within this row's vertical band.
            let (u, v) = if dy == 0.0 {
                (0.0, 1.0)
            } else {
                let u = (py - outer) * inv_dy;
                let v = (py + outer) * inv_dy;
                (u.min(v).max(0.0), u.max(v).min(1.0))
            };
            if u > v {
                continue;
            }
            let (x1, x2) = (ax + u * dx, ax + v * dx);
            let x_min = (x1.min(x2) - outer - 0.5).ceil().max(0.0) as usize;
            let x_max = ((x1.max(x2) + outer - 0.5).floor() as usize).min(self.width - 1);
            if x_min > x_max {
                continue;
            }
            let row = y * self.width * 4;
            let pixels = &mut self.pixels[row + x_min * 4..row + (x_max + 1) * 4];
            for (x, pixel) in (x_min..=x_max).zip(pixels.as_chunks_mut::<4>().0.iter_mut()) {
                let px = x as f32 + 0.5 - ax;
                let t = ((px * dx + py * dy) * inv_length_sq).clamp(0.0, 1.0);
                let (x, y) = (px - t * dx, py - t * dy);
                let distance_sq = x * x + y * y;
                if distance_sq >= outer_sq {
                    continue;
                }
                let alpha = if outer >= 1.0 && distance_sq <= inner_sq {
                    255
                } else {
                    ((outer - distance_sq.sqrt()).clamp(0.0, 1.0) * 255.0).round() as u8
                };
                blend(pixel, rgb, alpha);
            }
        }
    }
}

fn blend(pixel: &mut [u8], rgb: [u8; 3], alpha: u8) {
    if alpha == 0 {
        return;
    }
    if alpha == 255 || pixel[3] == 0 {
        pixel[..3].copy_from_slice(&rgb);
        pixel[3] = alpha;
        return;
    }
    let alpha = u16::from(alpha);
    let back = (u16::from(pixel[3]) * (255 - alpha) + 127) / 255;
    let opacity = alpha + back;
    for (dest, source) in pixel[..3].iter_mut().zip(rgb) {
        *dest =
            ((u16::from(source) * alpha + u16::from(*dest) * back + opacity / 2) / opacity) as u8;
    }
    pixel[3] = opacity as u8;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pose::t_pose;

    #[test]
    fn software_preview_draws_mounts_over_bones_and_clears_removed_trackers() {
        let mut pose = t_pose();
        let camera = OrbitCamera::default();
        let target = ViewportTargetSpec {
            width: 320,
            height: 400,
            scale_factor: 1.0,
        };
        let plain = render_skeleton_preview_rgba(&pose, &camera, target);
        let hip = dangofbt_domain::Bone::Hip.index();
        pose.mounts[hip] = Some(crate::TrackerMount {
            yaw_deg: -90.0,
            sensor_to_bone: None,
            position: None,
            model: crate::ImuModelKind::Hid,
        });
        let mut wire = render_skeleton_preview_rgba(&pose, &camera, target);
        let mut overlay = plain.clone();
        overlay_tracker_mounts(&pose, &camera, target, &mut overlay);
        assert_eq!(wire.pixels, overlay.pixels);
        for color in [[74, 231, 255, 255], [255, 209, 71, 255]] {
            assert!(wire.pixels.as_chunks::<4>().0.contains(&color));
        }
        let mut close = OrbitCamera::default();
        close.on_pinch(3.0);
        let detail = render_skeleton_preview_rgba(&pose, &close, target);
        for color in [[218, 219, 217, 255], [78, 83, 89, 255]] {
            assert!(
                detail.pixels.as_chunks::<4>().0.contains(&color),
                "{color:?}"
            );
        }
        pose.mounts[hip] = None;
        render_skeleton_preview_rgba_into(&pose, &camera, target, &mut wire);
        assert_eq!(wire.pixels, plain.pixels);
    }

    #[test]
    fn software_preview_projects_the_default_and_orbited_t_pose() {
        let pose = t_pose();
        let mut camera = OrbitCamera::default();
        let target = ViewportTargetSpec {
            width: 192,
            height: 256,
            scale_factor: 1.0,
        };
        let home = render_skeleton_preview_rgba(&pose, &camera, target);
        camera.on_orbit(38.0, -14.0, target.height as f32);
        let orbited = render_skeleton_preview_rgba(&pose, &camera, target);
        for frame in [&home, &orbited] {
            assert_eq!(
                frame.pixels.len(),
                (target.width * target.height * 4) as usize
            );
            assert!(
                frame
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|pixel| pixel[3] == 255)
                    .count()
                    > 100
            );
            assert!(
                frame
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] == 0)
            );
        }
        assert_ne!(home, orbited);
        let mut reused = home;
        let buffer = reused.pixels.as_ptr();
        render_skeleton_preview_rgba_into(&pose, &camera, target, &mut reused);
        assert_eq!(reused, orbited);
        assert_eq!(reused.pixels.as_ptr(), buffer);
    }

    #[test]
    fn stroke_has_four_px_diameter_and_round_caps() {
        let mut pixels = [0; 20 * 10 * 4];
        let mut raster = Raster {
            pixels: &mut pixels,
            width: 20,
            height: 10,
            radius: 2.0,
        };
        raster.line([[3.0, 5.0], [17.0, 5.0]], [0, 255, 255]);
        let alpha = |x: usize, y: usize| pixels[(y * 20 + x) * 4 + 3];
        for y in 0..10 {
            assert_eq!(alpha(10, y), if (3..7).contains(&y) { 255 } else { 0 });
        }
        assert!(alpha(1, 4) > 0);
        assert_eq!(alpha(0, 4), 0);
    }

    #[test]
    fn center_line_is_clipped_at_the_near_plane() {
        let view = math::perspective_rh(1.0, 1.0, 0.1, 1000.0);
        let half = [100.0; 2];
        let bounds = [1.0; 2];
        let projected = project([[0.0, 0.0, 1.0], [0.1, 0.0, -1.0]], &view, half, bounds)
            .expect("part of the segment is in front of the near plane");
        assert!((154.99..155.01).contains(&projected[0][0]));
        assert_eq!(projected[1], [110.0, 100.0]);
        assert!(project([[0.0, 0.0, 1.0], [0.1, 0.0, 0.0]], &view, half, bounds).is_none());
    }
}
