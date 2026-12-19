//! Tracker model, orientation axes, and world-space telemetry geometry.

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

/// Sensor-to-world case orientation and sensor-space acceleration and magnetic field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuTelemetryView {
    pub rotation_xyzw: [f32; 4],
    pub accel_mps2: [f32; 3],
    pub mag_ut: [f32; 3],
    pub model_kind: ImuModelKind,
    pub show_accel: bool,
    pub show_mag: bool,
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

impl ImuTelemetryView {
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

/// Builds the tracker-local XYZ axes and visible world-space arrow wireframes.
/// The caller can retain up to 42 vertices to build subsequent frames without allocating.
pub fn build_imu_lines_into(telemetry: &ImuTelemetryView, lines: &mut Vec<LineSegmentVertex>) {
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
    lines.reserve(6 + 18 * arrows.iter().flatten().count());
    for (axis, [start_color, end_color]) in telemetry.orientation().into_iter().zip(AXIS_COLORS) {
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
    for arrow in arrows.iter().flatten() {
        arrow.append_lines(lines);
    }
}

/// Builds the tracker-local XYZ axes and arrow shafts for the GPU renderer (which draws solid 3D cone heads).
pub fn build_imu_shaft_lines_into(
    telemetry: &ImuTelemetryView,
    lines: &mut Vec<LineSegmentVertex>,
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
    lines.reserve(6 + 2 * arrows.iter().flatten().count());
    for (axis, [start_color, end_color]) in telemetry.orientation().into_iter().zip(AXIS_COLORS) {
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
    for arrow in arrows.iter().flatten() {
        append_line(lines, arrow.origin, arrow.head_base(), arrow.color);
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

    fn sample() -> ImuTelemetryView {
        ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [3.0, 4.0, 0.0],
            mag_ut: [-300.0, 0.0, 400.0],
            model_kind: ImuModelKind::Wifi,
            show_accel: true,
            show_mag: true,
        }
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
