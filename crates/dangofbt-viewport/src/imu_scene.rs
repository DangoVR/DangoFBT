//! Tracker model, orientation axes, and world-space telemetry geometry.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_1_SQRT_2 as D, PI, TAU};
use std::sync::LazyLock;

use dangofbt_domain::{Rotation, SensorSpace, WorldSpace};

use crate::ImuModelKind;
use crate::math::{self, Vec3};
use crate::skeleton_scene::LineSegmentVertex;

const AXIS_LENGTH: f32 = 10.0;
const ACCEL_COLOR: [f32; 4] = [1.0, 1.0, 0.0, 1.0];
const MAG_COLOR: [f32; 4] = [0.0, 1.0, 1.0, 1.0];
const GRID_COLOR: [f32; 4] = [0.057_805_43, 0.057_805_43, 0.401_977_78, 0.2];
const GRID_HALF_WIDTH: f32 = 25.0;
const GRID_SPACING: f32 = 5.0;
const GRID_Y: f32 = -3.0;

/// Suggested poses for the six faces and twelve edges of the sensor case.
pub const ACCEL_DIRECTIONS: [[f32; 3]; 18] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [D, D, 0.0],
    [D, -D, 0.0],
    [-D, D, 0.0],
    [-D, -D, 0.0],
    [D, 0.0, D],
    [D, 0.0, -D],
    [-D, 0.0, D],
    [-D, 0.0, -D],
    [0.0, D, D],
    [0.0, D, -D],
    [0.0, -D, D],
    [0.0, -D, -D],
];

/// Sensor-space Fibonacci sphere in magnetometer coverage bit order.
pub static MAG_DIRECTIONS: LazyLock<[[f32; 3]; 32]> = LazyLock::new(|| {
    let golden_angle = PI * (3.0 - 5.0_f32.sqrt());
    std::array::from_fn(|i| {
        let y = 1.0 - (i as f32 + 0.5) / 16.0;
        let radius = (1.0 - y * y).sqrt();
        let (sin, cos) = (i as f32 * golden_angle).sin_cos();
        [radius * cos, y, radius * sin]
    })
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImuCalibrationOverlay<'a> {
    Accel18Poses {
        captured_dirs: &'a [[f32; 3]],
        matched_mask: u32,
        duplicate_pose: bool,
        dwell_progress: f32,
        live_gravity_dir: Option<[f32; 3]>,
    },
    MagSphereTrail {
        covered_mask: u32,
        live_mag_dir: Option<[f32; 3]>,
        trail: &'a VecDeque<[f32; 3]>,
    },
    GyroAxisSpin {
        axis: u8,
        progress_turns: f32,
        target_turns: f32,
        angular_rate_dps: f32,
        spin_axis_dir: Option<[f32; 3]>,
    },
    // Static GPU preview fixtures.
    #[cfg(all(test, feature = "gpu"))]
    Accel18 {
        covered_mask: u32,
        active_index: Option<u8>,
        dwell_progress: f32,
        live_gravity_dir: Option<[f32; 3]>,
    },
    #[cfg(all(test, feature = "gpu"))]
    MagSphere {
        covered_mask: u32,
        live_mag_dir: Option<[f32; 3]>,
    },
    #[cfg(all(test, feature = "gpu"))]
    GyroAxis {
        axis: u8,
        progress_turns: f32,
        target_turns: f32,
        angular_rate_dps: f32,
    },
}

/// Sensor-to-world case orientation and sensor-space acceleration and magnetic field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuTelemetryView<'a> {
    pub rotation_xyzw: [f32; 4],
    pub accel_mps2: [f32; 3],
    pub mag_ut: [f32; 3],
    pub model_kind: ImuModelKind,
    pub show_accel: bool,
    pub show_mag: bool,
    pub calibration_overlay: Option<ImuCalibrationOverlay<'a>>,
}

/// One tracker asset and the world transform applied to its glTF scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuModelInstance {
    /// Path relative to the application asset root.
    pub asset_path: &'static str,
    pub model_matrix: [[f32; 4]; 4],
}

/// Oriented arrow whose head is at `tip`; positions are in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuArrow {
    pub origin: [f32; 3],
    pub tip: [f32; 3],
    pub color: [f32; 4],
}

impl ImuArrow {
    /// Distance from base to tip in the IMU scene's world units.
    #[must_use]
    pub fn length(&self) -> f32 {
        math::length(math::sub(self.tip, self.origin))
    }

    /// World-space base of the solid cone arrowhead (shaft end).
    #[must_use]
    pub fn head_base(&self) -> Vec3 {
        let offset = math::sub(self.tip, self.origin);
        let length = math::length(offset);
        if !length.is_finite() || length <= 1e-5 {
            return self.origin;
        }
        let head_len = (0.24 * length).clamp(0.35, 1.35).min(length * 0.65);
        math::sub(self.tip, math::scale(offset, head_len / length))
    }

    /// Model and normal matrices placing a unit Y-up cone (`y in [0, 1]`, `r = 1`) at the arrow tip.
    #[must_use]
    pub fn cone_transform(&self) -> Option<(math::Mat4, [Vec3; 3])> {
        let offset = math::sub(self.tip, self.origin);
        let length = math::length(offset);
        if !length.is_finite() || length <= 1e-5 {
            return None;
        }
        let head_len = (0.24 * length).clamp(0.35, 1.35).min(length * 0.65);
        let radius = (0.28 * head_len).max(0.14);
        let dir = math::scale(offset, length.recip());
        let reference = if dir[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = math::unit(math::cross(dir, reference));
        let v = math::cross(dir, u);
        let base = math::sub(self.tip, math::scale(dir, head_len));
        let model = math::affine(
            [
                math::scale(u, radius),
                math::scale(dir, head_len),
                math::scale(v, radius),
            ],
            base,
        );
        let normals = [
            math::scale(u, radius.recip()),
            math::scale(dir, head_len.recip()),
            math::scale(v, radius.recip()),
        ];
        Some((model, normals))
    }

    fn append_lines(&self, lines: &mut Vec<LineSegmentVertex>) {
        let offset = math::sub(self.tip, self.origin);
        let base = math::add(self.origin, math::scale(offset, 0.8));
        let length = math::length(offset);
        let direction = math::scale(offset, length.recip());
        let reference = if direction[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let radius = 0.02 * length;
        let u = math::scale(math::unit(math::cross(direction, reference)), radius);
        let v = math::cross(direction, u);
        let ring = [
            math::add(base, u),
            math::add(base, v),
            math::sub(base, u),
            math::sub(base, v),
        ];
        append_line(lines, self.origin, base, self.color);
        for (&corner, &next) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            append_line(lines, corner, self.tip, self.color);
            append_line(lines, corner, next, self.color);
        }
    }
}

impl ImuTelemetryView<'_> {
    #[cfg(feature = "gpu")]
    #[must_use]
    pub fn floor(&self) -> crate::scene_buffers::Floor {
        use crate::scene_buffers::Floor;
        if self.calibration_overlay.is_some() {
            Floor::None
        } else {
            Floor::Imu
        }
    }

    /// The case axes match the sensor axes: +Y points to USB-C, +Z out of the face.
    #[must_use]
    pub fn model_instance(&self) -> ImuModelInstance {
        const UNITS_PER_METRE: f32 = 90.0;
        let asset_path = match self.model_kind {
            ImuModelKind::Wifi => "models/wifi_tracker.glb",
            ImuModelKind::Generic => "models/virtual_tracker.glb",
            ImuModelKind::Hid => "models/hid_tracker.glb",
        };
        let axes = self.orientation().map(|v| math::scale(v, UNITS_PER_METRE));
        ImuModelInstance {
            asset_path,
            model_matrix: math::affine(axes, [0.0; 3]),
        }
    }

    /// Acceleration arrow starts at the tracker; length is twice the square root of magnitude.
    #[must_use]
    pub fn acceleration_arrow(&self) -> Option<ImuArrow> {
        if !self.show_accel {
            return None;
        }
        let (direction, magnitude) = self.world_direction_magnitude(self.accel_mps2)?;
        Some(ImuArrow {
            origin: [0.0; 3],
            tip: math::scale(direction, 2.0 * magnitude.sqrt()),
            color: ACCEL_COLOR,
        })
    }

    /// Magnetometer arrow is centered on the tracker, pointing along the world-space field.
    #[must_use]
    pub fn magnetometer_arrow(&self) -> Option<ImuArrow> {
        if !self.show_mag {
            return None;
        }
        let (direction, magnitude) = self.world_direction_magnitude(self.mag_ut)?;
        let tip = math::scale(direction, (magnitude / 100.0).sqrt());
        Some(ImuArrow {
            origin: math::scale(tip, -1.0),
            tip,
            color: MAG_COLOR,
        })
    }

    fn orientation(&self) -> [Vec3; 3] {
        let rotation = Rotation::<SensorSpace, WorldSpace>::try_from_xyzw(self.rotation_xyzw)
            .unwrap_or(Rotation::IDENTITY);
        math::rotation_columns(rotation.xyzw())
    }

    fn world_direction_magnitude(&self, sample: Vec3) -> Option<(Vec3, f32)> {
        let magnitude = math::length(sample);
        (magnitude.is_finite() && magnitude > 0.0).then(|| {
            let direction = math::scale(sample, magnitude.recip());
            let world = math::transform_direction(self.orientation(), direction);
            (world, magnitude)
        })
    }
}

/// Builds the tracker axes or calibration guide and visible arrow wireframes.
pub fn build_imu_lines_into(telemetry: &ImuTelemetryView<'_>, lines: &mut Vec<LineSegmentVertex>) {
    build_lines(telemetry, lines, true);
}

/// GPU renderers draw the arrowheads as solid cones.
pub fn build_imu_shaft_lines_into(
    telemetry: &ImuTelemetryView<'_>,
    lines: &mut Vec<LineSegmentVertex>,
) {
    build_lines(telemetry, lines, false);
}

fn build_lines(
    telemetry: &ImuTelemetryView<'_>,
    lines: &mut Vec<LineSegmentVertex>,
    wire_heads: bool,
) {
    const AXIS_COLORS: [[[f32; 4]; 2]; 3] = [
        [[1.0, 0.0, 0.0, 1.0], [1.0, 0.6, 0.0, 1.0]],
        [[0.0, 1.0, 0.0, 1.0], [0.6, 1.0, 0.0, 1.0]],
        [[0.0, 0.0, 1.0, 1.0], [0.0, 0.6, 1.0, 1.0]],
    ];
    lines.clear();
    let arrows = [
        telemetry.acceleration_arrow(),
        telemetry.magnetometer_arrow(),
    ];
    let arrow_segments = if wire_heads { 9 } else { 1 };
    let segments = if telemetry.calibration_overlay.is_some() {
        MAX_GUIDE_SEGMENTS
    } else {
        3
    };
    lines.reserve(2 * (segments + arrow_segments * arrows.iter().flatten().count()));
    let axes = telemetry.orientation();
    if let Some(overlay) = telemetry.calibration_overlay {
        overlay.append(lines, axes);
    } else {
        for (axis, [start_color, end_color]) in axes.into_iter().zip(AXIS_COLORS) {
            lines.extend([
                LineSegmentVertex {
                    position: [0.0; 3],
                    color: start_color,
                },
                LineSegmentVertex {
                    position: math::scale(axis, AXIS_LENGTH),
                    color: end_color,
                },
            ]);
        }
    }
    for arrow in arrows.iter().flatten() {
        if wire_heads {
            arrow.append_lines(lines);
        } else {
            append_line(lines, arrow.origin, arrow.head_base(), arrow.color);
        }
    }
}

const SPHERE_RADIUS: f32 = 9.0;
const STEPS: usize = 48;
pub const MAX_MAG_TRAIL: usize = 128;
const CAGE_SEGMENTS: usize = 5 * STEPS;
// Accel: cage, suggested diamonds, captured octahedra, live ray and two tip rings.
const MAX_GUIDE_SEGMENTS: usize = CAGE_SEGMENTS + ACCEL_DIRECTIONS.len() * (4 + 12) + 1 + 2 * STEPS;
const TRAIL_START: [f32; 4] = [0.12, 0.65, 0.65, 0.25];
const TRAIL_END: [f32; 4] = [0.45, 0.98, 1.0, 0.95];
static CIRCLE: LazyLock<[[f32; 2]; STEPS]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let (sin, cos) = (TAU * i as f32 / STEPS as f32).sin_cos();
        [cos, sin]
    })
});

fn arc(
    lines: &mut Vec<LineSegmentVertex>,
    center: Vec3,
    [u, v]: [Vec3; 2],
    radius: f32,
    fraction: f32,
    color: [f32; 4],
) {
    let point = |[x, y]: [f32; 2]| {
        let offset = math::add(math::scale(u, radius * x), math::scale(v, radius * y));
        math::add(center, offset)
    };
    let steps = fraction * STEPS as f32;
    let circle = &*CIRCLE;
    let mut previous = point(circle[0]);
    for i in 1..=steps as usize {
        let next = point(circle[i % STEPS]);
        append_line(lines, previous, next, color);
        previous = next;
    }
    if steps.fract() > 0.0 {
        let (sin, cos) = (fraction * TAU).sin_cos();
        append_line(lines, previous, point([cos, sin]), color);
    }
}

fn cage(lines: &mut Vec<LineSegmentVertex>, [x, y, z]: [Vec3; 3]) {
    let color = [0.38, 0.51, 0.67, 0.18];
    for plane in [[x, y], [y, z], [z, x]] {
        arc(lines, [0.0; 3], plane, SPHERE_RADIUS, 1.0, color);
    }
    let offset = D * SPHERE_RADIUS;
    for height in [-offset, offset] {
        arc(lines, math::scale(y, height), [x, z], offset, 1.0, color);
    }
}

fn marker_basis(axes: [Vec3; 3], dir: Vec3) -> [Vec3; 3] {
    let normal = math::unit(math::transform_direction(axes, dir));
    let reference = if dir[1] * dir[1] > 0.81 * math::dot(dir, dir) {
        axes[0]
    } else {
        axes[1]
    };
    let u = math::unit(math::cross(normal, reference));
    [normal, u, math::cross(normal, u)]
}

fn diamond(center: Vec3, u: Vec3, v: Vec3, size: f32) -> [Vec3; 4] {
    let u = math::scale(u, size);
    let v = math::scale(v, size);
    [
        math::add(center, u),
        math::add(center, v),
        math::sub(center, u),
        math::sub(center, v),
    ]
}

fn patch(
    lines: &mut Vec<LineSegmentVertex>,
    axes: [Vec3; 3],
    dir: Vec3,
    size: f32,
    color: [f32; 4],
) {
    let [normal, u, v] = marker_basis(axes, dir);
    let corners = diamond(math::scale(normal, SPHERE_RADIUS), u, v, size);
    for (&corner, &next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        append_line(lines, corner, next, color);
    }
}

fn accel_guide(
    lines: &mut Vec<LineSegmentVertex>,
    axes: [Vec3; 3],
    captured: impl Iterator<Item = Vec3>,
    matched_mask: u32,
    duplicate_pose: bool,
    dwell_progress: f32,
    live_gravity_dir: Option<Vec3>,
) {
    cage(lines, axes);
    for (i, dir) in ACCEL_DIRECTIONS.into_iter().enumerate() {
        let color = if matched_mask & (1 << i) != 0 {
            [0.18, 0.65, 0.44, 0.5]
        } else {
            [0.45, 0.52, 0.62, 0.36]
        };
        patch(lines, axes, dir, 0.32, color);
    }
    let green = [0.18, 0.85, 0.48, 1.0];
    for dir in captured.take(ACCEL_DIRECTIONS.len()) {
        let [normal, u, v] = marker_basis(axes, dir);
        let center = math::scale(normal, SPHERE_RADIUS);
        let corners = diamond(center, u, v, 0.48);
        let pole = math::scale(normal, 0.48);
        for (&corner, &next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            append_line(lines, corner, next, green);
            append_line(lines, corner, math::add(center, pole), green);
            append_line(lines, corner, math::sub(center, pole), green);
        }
    }
    if let Some(dir) = live_gravity_dir.filter(|&d| valid_direction(d)) {
        let [normal, u, v] = marker_basis(axes, dir);
        let tip = math::scale(normal, SPHERE_RADIUS);
        append_line(lines, [0.0; 3], tip, [1.0, 0.85, 0.25, 1.0]);
        if duplicate_pose {
            arc(lines, tip, [u, v], 0.92, 1.0, [1.0, 0.65, 0.12, 0.62]);
        } else if dwell_progress > 0.0 {
            arc(lines, tip, [u, v], 0.82, 1.0, [0.2, 0.9, 1.0, 1.0]);
            arc(
                lines,
                tip,
                [u, v],
                1.06,
                dwell_progress.min(1.0),
                [1.0, 0.65, 0.12, 1.0],
            );
        }
    }
}

fn valid_direction(dir: Vec3) -> bool {
    let length_sq = math::dot(dir, dir);
    length_sq.is_finite() && length_sq > 0.0
}

fn mag_guide(
    lines: &mut Vec<LineSegmentVertex>,
    axes: [Vec3; 3],
    covered_mask: u32,
    live_mag_dir: Option<Vec3>,
    trail: &VecDeque<Vec3>,
) {
    cage(lines, axes);
    for (i, &dir) in MAG_DIRECTIONS.iter().enumerate() {
        let color = if covered_mask & (1 << i) != 0 {
            [0.15, 0.88, 0.72, 1.0]
        } else {
            [0.42, 0.48, 0.58, 0.45]
        };
        patch(lines, axes, dir, 0.56, color);
    }
    let live = live_mag_dir.filter(|&d| valid_direction(d)).map(math::unit);
    if let Some(dir) = live {
        let tip = math::scale(math::transform_direction(axes, dir), SPHERE_RADIUS);
        append_line(lines, [0.0; 3], tip, [0.2, 0.9, 1.0, 1.0]);
    }
    let mut points = trail.iter().skip(trail.len().saturating_sub(MAX_MAG_TRAIL));
    let Some(&first) = points.next() else { return };
    let count = points.len() + usize::from(live.is_some());
    let vertex = |dir, color| LineSegmentVertex {
        position: math::scale(math::transform_direction(axes, dir), SPHERE_RADIUS * 1.015),
        color,
    };
    let mut previous = vertex(first, TRAIL_START);
    for (i, dir) in points.copied().chain(live).enumerate() {
        let t = (i + 1) as f32 / count as f32;
        let color = std::array::from_fn(|j| TRAIL_START[j] * (1.0 - t) + TRAIL_END[j] * t);
        let next = vertex(dir, color);
        lines.extend([previous, next]);
        previous = next;
    }
}

impl ImuCalibrationOverlay<'_> {
    fn append(self, lines: &mut Vec<LineSegmentVertex>, axes: [Vec3; 3]) {
        match self {
            Self::Accel18Poses {
                captured_dirs,
                matched_mask,
                duplicate_pose,
                dwell_progress,
                live_gravity_dir,
            } => accel_guide(
                lines,
                axes,
                captured_dirs.iter().copied(),
                matched_mask,
                duplicate_pose,
                dwell_progress,
                live_gravity_dir,
            ),
            Self::MagSphereTrail {
                covered_mask,
                live_mag_dir,
                trail,
            } => mag_guide(lines, axes, covered_mask, live_mag_dir, trail),
            #[cfg(all(test, feature = "gpu"))]
            Self::Accel18 {
                covered_mask,
                active_index,
                dwell_progress,
                live_gravity_dir,
            } => accel_guide(
                lines,
                axes,
                ACCEL_DIRECTIONS
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, d)| (covered_mask & (1 << i) != 0).then_some(d)),
                covered_mask,
                false,
                if active_index.is_some() {
                    dwell_progress
                } else {
                    0.0
                },
                live_gravity_dir,
            ),
            #[cfg(all(test, feature = "gpu"))]
            Self::MagSphere {
                covered_mask,
                live_mag_dir,
            } => mag_guide(lines, axes, covered_mask, live_mag_dir, &VecDeque::new()),
            #[cfg(all(test, feature = "gpu"))]
            Self::GyroAxis {
                axis,
                progress_turns,
                target_turns,
                angular_rate_dps,
            } => Self::GyroAxisSpin {
                axis,
                progress_turns,
                target_turns,
                angular_rate_dps,
                spin_axis_dir: ACCEL_DIRECTIONS.get(usize::from(axis) * 2).copied(),
            }
            .append(lines, axes),
            Self::GyroAxisSpin {
                axis,
                progress_turns,
                target_turns,
                angular_rate_dps,
                spin_axis_dir,
            } => {
                let axis = usize::from(axis);
                let mut color = match axis {
                    0 => [0.95, 0.35, 0.35, 1.0],
                    1 => [0.25, 0.85, 0.45, 1.0],
                    2 => [0.3, 0.6, 1.0, 1.0],
                    _ => return,
                };
                let [normal, u, v] =
                    if let Some(dir) = spin_axis_dir.filter(|&d| valid_direction(d)) {
                        marker_basis(axes, dir)
                    } else {
                        color[3] = 0.65;
                        [axes[axis], axes[(axis + 1) % 3], axes[(axis + 2) % 3]]
                    };
                let tip = math::scale(normal, AXIS_LENGTH);
                for offset in [[0.0; 3], u, v, math::scale(u, -1.0), math::scale(v, -1.0)] {
                    let delta = math::scale(offset, 0.09);
                    append_line(lines, math::sub(delta, tip), math::add(delta, tip), color);
                }
                let progress = (progress_turns / target_turns.max(1.0)).clamp(0.0, 1.0);
                let [r, g, b, alpha] = color;
                let track = [r, g, b, 0.35 * alpha];
                let bright = [0.5 + r * 0.5, 0.5 + g * 0.5, 0.5 + b * 0.5, alpha];
                arc(lines, [0.0; 3], [u, v], 8.5, 1.0, track);
                arc(lines, [0.0; 3], [u, v], 8.5, progress, bright);
                if progress == 1.0 {
                    for radius in [8.35, 8.65] {
                        arc(lines, [0.0; 3], [u, v], radius, 1.0, track);
                    }
                }
                let sign = if angular_rate_dps < 0.0 { -1.0 } else { 1.0 };
                for radial in [u, v, math::scale(u, -1.0), math::scale(v, -1.0)] {
                    let tangent = math::cross(normal, radial);
                    let offset = math::scale(tangent, sign * 0.7);
                    let point = math::add(math::scale(radial, 8.5), offset);
                    for radius in [8.0, 9.0] {
                        append_line(lines, math::scale(radial, radius), point, color);
                    }
                }
            }
        }
    }
}

/// Builds the fixed 50×50 floor, including the diagonals of its 10×10 triangulated grid.
/// This geometry does not depend on tracker telemetry and can be retained unchanged.
pub fn build_imu_grid_into(lines: &mut Vec<LineSegmentVertex>) {
    lines.clear();
    lines.reserve(82);
    for i in -5..=5 {
        let offset = i as f32 * GRID_SPACING;
        append_line(
            lines,
            [offset, GRID_Y, -GRID_HALF_WIDTH],
            [offset, GRID_Y, GRID_HALF_WIDTH],
            GRID_COLOR,
        );
        append_line(
            lines,
            [-GRID_HALF_WIDTH, GRID_Y, offset],
            [GRID_HALF_WIDTH, GRID_Y, offset],
            GRID_COLOR,
        );
    }
    // Merge adjacent collinear diagonals, but leave a line for every triangle edge.
    for i in -9..=9 {
        let offset = i as f32 * GRID_SPACING;
        let lo = (offset - GRID_HALF_WIDTH).max(-GRID_HALF_WIDTH);
        let hi = (offset + GRID_HALF_WIDTH).min(GRID_HALF_WIDTH);
        append_line(
            lines,
            [lo, GRID_Y, offset - lo],
            [hi, GRID_Y, offset - hi],
            GRID_COLOR,
        );
    }
}

fn append_line(lines: &mut Vec<LineSegmentVertex>, start: Vec3, end: Vec3, color: [f32; 4]) {
    lines.extend([start, end].map(|position| LineSegmentVertex { position, color }));
}

/// Column-major clip transform for the fixed IMU camera (60° FOV, eye at `[0, 0, 7]`).
#[must_use]
pub fn imu_view_projection_matrix(aspect: f32) -> [[f32; 4]; 4] {
    let projection = math::perspective_rh(3.0_f32.sqrt(), aspect, 0.1, 1000.0);
    math::view_projection(&projection, math::view_rh([0.0, 0.0, 7.0], [0.0; 3]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::assert_near;

    fn sample() -> ImuTelemetryView<'static> {
        ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [3.0, 4.0, 0.0],
            mag_ut: [-300.0, 0.0, 400.0],
            model_kind: ImuModelKind::Wifi,
            show_accel: true,
            show_mag: true,
            calibration_overlay: None,
        }
    }

    fn guide(overlay: ImuCalibrationOverlay<'_>) -> ImuTelemetryView<'_> {
        ImuTelemetryView {
            show_accel: false,
            show_mag: false,
            calibration_overlay: Some(overlay),
            ..sample()
        }
    }

    fn accel(dwell_progress: f32) -> ImuCalibrationOverlay<'static> {
        ImuCalibrationOverlay::Accel18Poses {
            captured_dirs: &ACCEL_DIRECTIONS,
            matched_mask: 1 << 17,
            duplicate_pose: false,
            dwell_progress,
            live_gravity_dir: Some([2.0, 0.0, 0.0]),
        }
    }

    fn mag(trail: &VecDeque<Vec3>) -> ImuCalibrationOverlay<'_> {
        ImuCalibrationOverlay::MagSphereTrail {
            covered_mask: 1 << 31,
            live_mag_dir: Some([0.0, 0.0, -1.0]),
            trail,
        }
    }

    fn gyro(axis: u8, progress_turns: f32, spin: Option<Vec3>) -> ImuCalibrationOverlay<'static> {
        ImuCalibrationOverlay::GyroAxisSpin {
            axis,
            progress_turns,
            target_turns: 2.0,
            angular_rate_dps: 90.0,
            spin_axis_dir: spin,
        }
    }

    #[test]
    fn full_guides_fit_the_line_buffer() {
        let trail = (0..MAX_MAG_TRAIL)
            .map(|i| MAG_DIRECTIONS[i % MAG_DIRECTIONS.len()])
            .collect();
        let mut lines = Vec::new();
        for (overlay, segments) in [
            (accel(1.0), MAX_GUIDE_SEGMENTS),
            (mag(&trail), CAGE_SEGMENTS + 32 * 4 + 1 + MAX_MAG_TRAIL),
            (gyro(1, 2.0, Some([0.0, 0.0, 1.0])), 5 + 4 * STEPS + 8),
        ] {
            let mut view = guide(overlay);
            build_imu_shaft_lines_into(&view, &mut lines);
            assert_eq!(lines.len(), 2 * segments);
            assert!(segments <= MAX_GUIDE_SEGMENTS);
            view.show_accel = true;
            view.show_mag = true;
            build_imu_shaft_lines_into(&view, &mut lines);
            assert_eq!(lines.len(), 2 * (segments + 2));
            #[cfg(feature = "gpu")]
            {
                use crate::scene_buffers::{LINE_BUFFER_BYTES, LINE_INSTANCE_BYTES};
                assert!(lines.len() / 2 * LINE_INSTANCE_BYTES <= LINE_BUFFER_BYTES);
            }
        }
    }

    #[test]
    fn software_and_gpu_guides_rotate_every_endpoint_with_the_case() {
        let mut software = Vec::new();
        let mut gpu = Vec::new();
        let trail = VecDeque::from([MAG_DIRECTIONS[2], MAG_DIRECTIONS[6]]);
        for overlay in [
            accel(1.0),
            mag(&trail),
            gyro(0, 0.51, Some([0.0, 1.0, 0.0])),
            gyro(1, 1.0, Some([1.0, -2.0, 3.0])),
            gyro(2, 2.0, None),
        ] {
            let mut telemetry = guide(overlay);
            build_imu_lines_into(&telemetry, &mut software);
            assert!(!software.is_empty());
            telemetry.rotation_xyzw = [0.5; 4];
            build_imu_shaft_lines_into(&telemetry, &mut gpu);
            assert_eq!(software.len(), gpu.len());
            for (local, world) in software.iter().zip(&gpu) {
                let [x, y, z] = local.position;
                assert_near(math::length(math::sub(world.position, [z, x, y])), 0.0);
                assert_eq!(world.color, local.color);
                assert!(world.color.iter().all(|c| c.is_finite()));
            }
            build_imu_lines_into(&telemetry, &mut software);
            assert_eq!(software, gpu);
        }
    }

    #[test]
    fn coverage_bits_color_the_corresponding_sensor_directions() {
        let mut lines = Vec::new();
        let trail = VecDeque::new();
        for (overlay, dirs, visited, pending, ray, tip) in [
            (
                accel(0.5),
                ACCEL_DIRECTIONS.as_slice(),
                [0.18, 0.65, 0.44, 0.5],
                [0.45, 0.52, 0.62, 0.36],
                [1.0, 0.85, 0.25, 1.0],
                [9.0, 0.0, 0.0],
            ),
            (
                mag(&trail),
                MAG_DIRECTIONS.as_slice(),
                [0.15, 0.88, 0.72, 1.0],
                [0.42, 0.48, 0.58, 0.45],
                [0.2, 0.9, 1.0, 1.0],
                [0.0, 0.0, -9.0],
            ),
        ] {
            build_imu_lines_into(&guide(overlay), &mut lines);
            for (i, &dir) in dirs.iter().enumerate() {
                assert_near(math::length(dir), 1.0);
                let center = math::scale(dir, 9.0);
                let expected = if i + 1 == dirs.len() {
                    visited
                } else {
                    pending
                };
                let mut nearby = lines.iter().filter(|vertex| {
                    math::length(math::sub(vertex.position, center)) < 0.6
                        && (vertex.color == visited || vertex.color == pending)
                });
                assert_eq!(nearby.next().unwrap().color, expected);
                assert!(nearby.all(|vertex| vertex.color == expected));
            }
            assert!(lines.as_chunks::<2>().0.iter().any(|[start, end]| {
                start.position == [0.0; 3] && end.position == tip && end.color == ray
            }));
        }
    }

    #[test]
    fn arbitrary_pose_and_hold_cues_are_centered_on_sensor_samples() {
        let captured = [math::unit([1.0, 1.0, 1.0])];
        let mut lines = Vec::new();
        for duplicate_pose in [false, true] {
            let live = if duplicate_pose {
                captured[0]
            } else {
                math::unit([-2.0, 3.0, 4.0])
            };
            let view = guide(ImuCalibrationOverlay::Accel18Poses {
                captured_dirs: &captured,
                matched_mask: 0,
                duplicate_pose,
                dwell_progress: 0.5,
                live_gravity_dir: Some(live),
            });
            build_imu_lines_into(&view, &mut lines);
            let center = math::scale(captured[0], SPHERE_RADIUS);
            let tip = math::scale(live, SPHERE_RADIUS);
            let count = |color, origin, radius| {
                lines.iter().filter(|v| v.color == color).fold(0, |n, v| {
                    assert_near(math::length(math::sub(v.position, origin)), radius);
                    n + 1
                })
            };
            assert_eq!(count([0.18, 0.85, 0.48, 1.0], center, 0.48), 24);
            let dwell = if duplicate_pose { 0 } else { STEPS };
            assert_eq!(count([0.2, 0.9, 1.0, 1.0], tip, 0.82), 2 * dwell);
            assert_eq!(count([1.0, 0.65, 0.12, 1.0], tip, 1.06), dwell);
            assert_eq!(
                count([1.0, 0.65, 0.12, 0.62], tip, 0.92),
                2 * (STEPS - dwell)
            );
        }
    }

    #[test]
    fn gyro_lock_uses_the_physical_axis_but_keeps_the_selected_color() {
        let mut lines = Vec::new();
        build_imu_lines_into(&guide(gyro(0, 0.0, None)), &mut lines);
        assert_eq!(lines[1].position, [AXIS_LENGTH, 0.0, 0.0]);
        let idle = lines[1].color;
        for dir in [[0.0, 1.0, 0.0], [0.0, -2.0, 3.0]] {
            build_imu_lines_into(&guide(gyro(0, 1.5, Some(dir))), &mut lines);
            let normal = math::unit(dir);
            assert_eq!(lines[1].color, [0.95, 0.35, 0.35, 1.0]);
            assert!(idle[3] < lines[1].color[3]);
            assert_near(math::dot(lines[1].position, normal), AXIS_LENGTH);
            for v in &lines[10..] {
                assert_near(math::dot(v.position, normal), 0.0);
                assert!((7.99..=9.01).contains(&math::length(v.position)));
            }
        }
    }

    #[test]
    fn magnetic_trail_connects_oldest_to_live_with_continuous_fade() {
        let mut trail = VecDeque::from(ACCEL_DIRECTIONS);
        trail.pop_front();
        trail.push_back(MAG_DIRECTIONS[11]);
        let mut lines = Vec::new();
        build_imu_lines_into(&guide(mag(&trail)), &mut lines);
        let path = &lines[lines.len() - 2 * trail.len()..];
        let radius = SPHERE_RADIUS * 1.015;
        assert_eq!(path[0].color, TRAIL_START);
        assert_eq!(path.last().unwrap().color, TRAIL_END);
        assert_eq!(path.last().unwrap().position, [0.0, 0.0, -radius]);
        for (i, [a, b]) in path.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!(a.position, math::scale(trail[i], radius));
            assert!(a.color.iter().zip(b.color).all(|(&from, to)| from < to));
            if i > 0 {
                assert_eq!(a, &path[2 * i - 1]);
            }
        }
    }

    #[cfg(feature = "gpu")]
    #[test]
    fn live_guides_render_pose_trail_and_axis_changes() {
        use crate::assets::ViewportAssets;
        use crate::camera::OrbitCamera;
        use crate::frame::{RgbaFrame, ViewportTargetSpec};
        use crate::gpu_renderer::GpuViewportRenderer;

        let assets = ViewportAssets::load_bundled().unwrap();
        let mut renderer = GpuViewportRenderer::new_headless(&assets).unwrap();
        let target = ViewportTargetSpec {
            width: 480,
            height: 480,
            scale_factor: 1.0,
        };
        let mut camera = OrbitCamera::new_imu();
        camera.on_pinch(7.0 / 20.0);
        camera.on_orbit(-0.085, 0.055, 1.0);
        let captured = [
            math::unit([1.0, 1.0, 1.0]),
            math::unit([-1.0, 1.0, 1.0]),
            math::unit([0.1, -0.9, 0.6]),
            math::unit([0.8, -0.3, 0.2]),
        ];
        let poses = |complete| ImuCalibrationOverlay::Accel18Poses {
            captured_dirs: if complete { &captured } else { &[] },
            matched_mask: 0,
            duplicate_pose: false,
            dwell_progress: 0.63,
            live_gravity_dir: Some([-0.25, -0.18, 1.0]),
        };
        let trail = (0..80)
            .map(|i| {
                let angle = i as f32 * 0.14;
                let (sin, cos) = angle.sin_cos();
                math::unit([cos, angle * 0.16 - 0.9, sin])
            })
            .collect();
        let empty = VecDeque::new();
        let magnetic = |trail| ImuCalibrationOverlay::MagSphereTrail {
            covered_mask: 0x965a_ac53,
            live_mag_dir: Some(math::unit([0.2, 0.89, -1.0])),
            trail,
        };
        let export = std::env::var_os("DANGOFBT_MOUNT_PREVIEW_DIR");
        let mut baseline = RgbaFrame::default();
        let mut frame = RgbaFrame::default();
        for (name, before, after) in [
            ("accel18", poses(false), poses(true)),
            ("mag-sphere", magnetic(&empty), magnetic(&trail)),
            (
                "gyro-axis",
                gyro(0, 1.25, None),
                gyro(0, 1.25, Some([0.0, 0.4, 0.9])),
            ),
        ] {
            for (overlay, output) in [(before, &mut baseline), (after, &mut frame)] {
                let mut view = guide(overlay);
                view.model_kind = ImuModelKind::Hid;
                renderer
                    .render_imu_rgba_into(&view, view.model_kind, &camera, target, output)
                    .unwrap();
            }
            assert!(baseline.pixels != frame.pixels, "{name}");
            if let Some(dir) = &export {
                let path = std::path::Path::new(dir).join(format!("imu-Hid-live-{name}.png"));
                let file = std::fs::File::create(path).unwrap();
                let mut png = png::Encoder::new(file, frame.width, frame.height);
                png.set_color(png::ColorType::Rgba);
                png.write_header()
                    .unwrap()
                    .write_image_data(&frame.pixels)
                    .unwrap();
            }
        }
    }

    #[test]
    fn dwell_and_turn_arcs_follow_progress_and_stop_at_one_revolution() {
        let mut lines = Vec::new();
        for (overlay, color, fraction, endpoint) in [
            (accel(0.25), [1.0, 0.65, 0.12, 1.0], 0.25, [9.0, -1.06, 0.0]),
            (
                gyro(2, 1.0, None),
                [0.65, 0.8, 1.0, 0.65],
                0.5,
                [-8.5, 0.0, 0.0],
            ),
            (
                gyro(2, 3.0, None),
                [0.65, 0.8, 1.0, 0.65],
                1.0,
                [8.5, 0.0, 0.0],
            ),
        ] {
            build_imu_lines_into(&guide(overlay), &mut lines);
            let mut arc = lines.iter().filter(|v| v.color == color);
            assert_eq!(arc.clone().count(), (fraction * STEPS as f32) as usize * 2);
            let last = arc.next_back().unwrap().position;
            assert_near(math::length(math::sub(last, endpoint)), 0.0);
        }
        build_imu_lines_into(&guide(gyro(2, -0.5, None)), &mut lines);
        assert!(!lines.iter().any(|v| v.color == [0.65, 0.8, 1.0, 0.65]));
    }

    #[test]
    fn arrows_use_sqrt_magnitude_and_center_magnetometer() {
        let telemetry = sample();
        let accel = telemetry
            .acceleration_arrow()
            .expect("visible acceleration");
        let mag = telemetry
            .magnetometer_arrow()
            .expect("visible magnetic field");
        assert_near(accel.length(), 2.0 * 5.0_f32.sqrt());
        assert_near(mag.length(), 2.0 * 5.0_f32.sqrt());
        assert_eq!(accel.origin, [0.0; 3]);
        assert_eq!(math::add(mag.origin, mag.tip), [0.0; 3]);
        assert_near(accel.tip[0] / accel.tip[1], 0.75);
        assert_near(mag.tip[0] / mag.tip[2], -0.75);
    }

    #[test]
    fn tilted_and_inverted_cases_keep_gravity_and_field_in_world_space() {
        for (rotation_xyzw, up, north) in [
            ([-1.0, 0.0, 0.0, 2.0], [0.0, 0.6, 0.8], [0.0, -0.8, 0.6]),
            ([0.0, 1.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            ([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ] {
            let telemetry = ImuTelemetryView {
                rotation_xyzw,
                accel_mps2: math::scale(up, 9.81),
                mag_ut: math::scale(north, 100.0),
                ..sample()
            };
            let accel = telemetry.acceleration_arrow().unwrap();
            let mag = telemetry.magnetometer_arrow().unwrap();
            assert_eq!(accel.origin, [0.0; 3]);
            let expected = [0.0, 2.0 * 9.81_f32.sqrt(), 0.0];
            assert_near(math::length(math::sub(accel.tip, expected)), 0.0);
            assert_near(math::length(math::sub(mag.tip, [0.0, 0.0, 1.0])), 0.0);
            assert_eq!(math::add(mag.origin, mag.tip), [0.0; 3]);
        }
    }

    #[test]
    fn assets_axes_arrows_and_grid_match_imu_scene() {
        let mut telemetry = sample();
        let scale = telemetry.model_instance().model_matrix[0][0];
        for (kind, asset) in [
            (ImuModelKind::Wifi, "models/wifi_tracker.glb"),
            (ImuModelKind::Generic, "models/virtual_tracker.glb"),
            (ImuModelKind::Hid, "models/hid_tracker.glb"),
        ] {
            telemetry.model_kind = kind;
            let model = telemetry.model_instance();
            assert_eq!(model.asset_path, asset);
            assert_eq!(model.model_matrix[0], [scale, 0.0, 0.0, 0.0]);
            assert_eq!(model.model_matrix[1], [0.0, scale, 0.0, 0.0]);
            assert_eq!(model.model_matrix[2], [0.0, 0.0, scale, 0.0]);
            let [_, height, depth] = crate::case_size_m(kind);
            let fraction = 3.0_f32.sqrt() * height * scale / (14.0 - depth * scale);
            assert!((0.35..0.7).contains(&fraction), "{kind:?}: {fraction}");
        }
        telemetry.rotation_xyzw = [0.0, 0.0, 1.0, 1.0];
        let mut lines = Vec::new();
        build_imu_lines_into(&telemetry, &mut lines);
        assert_eq!(lines.len(), 42);
        assert_near(lines[1].position[0], 0.0);
        assert_near(lines[1].position[1], 10.0);
        assert_near(telemetry.model_instance().model_matrix[0][1] / scale, 1.0);
        assert_eq!(lines[7].color, ACCEL_COLOR);
        telemetry.show_accel = false;
        telemetry.mag_ut = [0.0; 3];
        build_imu_lines_into(&telemetry, &mut lines);
        assert_eq!(lines.len(), 6);
        build_imu_grid_into(&mut lines);
        assert_eq!(lines.len(), 82);
        assert!(
            lines
                .iter()
                .all(|v| v.position[1] == -3.0 && v.color[3] == 0.2)
        );
    }
}
