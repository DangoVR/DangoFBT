//! Painted rigid mesh placement and colored bone segments for all 61 anatomical bones.

use dangofbt_domain::{BONE_COUNT, Bone, Vector};

use crate::camera::{REFERENCE_HEIGHT_M, stature_from_bones};
use crate::math::{self, Vec3};
use crate::{ImuModelKind, StagedSkeletonPose, TrackerMount, case_size_m};

/// Path relative to the application asset root.
pub const BODY_MODEL_PATH: &str = "models/skeleton/body.glb";

/// Diameter of the bone segments in logical pixels.
pub const SKELETON_LINE_WIDTH: f32 = 4.0;

/// Placement of one painted mesh. The model transform consumes node-local vertices,
/// with the glTF node's authored translation, rotation and scale removed.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidPartInstance {
    pub bone: Bone,
    pub mesh_node_name: &'static str,
    pub model_matrix: [[f32; 4]; 4],
    /// Linear RGBA modulation of the glTF base-color texture.
    pub base_rgba: [f32; 4],
    /// Linear RGB modulation of that same texture, with intensity in the fourth component.
    pub emissive_rgba: [f32; 4],
    /// Negative determinant; reverse front-face winding when culling this instance.
    pub mirrored: bool,
}

impl RigidPartInstance {
    /// Inverse-transpose of the model's linear transform for the rigid mesh shader.
    #[must_use]
    pub fn normal_matrix(&self) -> [[f32; 3]; 3] {
        let [x, y, z, _] = self.model_matrix.map(|[x, y, z, _]| [x, y, z]);
        let c0 = math::cross(y, z);
        let inv_det = math::dot(x, c0).recip();
        [c0, math::cross(z, x), math::cross(x, y)].map(|col| math::scale(col, inv_det))
    }
}

/// A world-space line endpoint and its linear RGBA color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSegmentVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// Allocates one rigid instance for each bone in topological order.
#[must_use]
pub fn build_skeleton_instances(
    pose: &StagedSkeletonPose,
    user_height_m: f32,
) -> Vec<RigidPartInstance> {
    let mut output = Vec::with_capacity(BONE_COUNT);
    build_skeleton_instances_into(pose, user_height_m, &mut output);
    output
}

/// Replaces the instance list without allocating if its capacity is at least 61.
/// Nonpositive or nonfinite stature uses the length of the standing bone chain.
pub fn build_skeleton_instances_into(
    pose: &StagedSkeletonPose,
    user_height_m: f32,
    output: &mut Vec<RigidPartInstance>,
) {
    output.clear();
    output.reserve(BONE_COUNT);
    let proportions = Proportions::new(pose, user_height_m);
    for (bone, state) in Bone::ALL.into_iter().zip(&pose.bones) {
        let profile = profile(bone);
        let mirrored = is_right_side(bone);
        let bone_length = state.length.0.max(1e-4);
        let orientation = math::rotation_columns(state.output_orientation.xyzw());
        let span_vec = math::sub(state.tail.0, state.head.0);
        let foot_drop = math::dot(span_vec, orientation[2]).max(0.0);
        let fit_length = if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            let horiz = math::dot(span_vec, math::scale(orientation[1], -1.0));
            if horiz > 1e-4 { horiz } else { bone_length }
        } else {
            bone_length
        };
        let (size, offset) = profile.fit(fit_length, &proportions, mirrored, foot_drop);
        let translation = math::add(state.head.0, math::transform_direction(orientation, offset));
        let mut basis: [Vec3; 3] =
            std::array::from_fn(|axis| math::scale(orientation[axis], size[axis]));
        if let Some(tilt) = profile.tilt {
            basis = tilt.map(|column| math::transform_direction(basis, column));
        }
        output.push(RigidPartInstance {
            bone,
            mesh_node_name: profile.name,
            model_matrix: math::affine(basis, translation),
            base_rgba: [0.89, 0.89, 0.94, 1.0],
            emissive_rgba: [1.0, 1.0, 1.0, 0.2],
            mirrored,
        });
    }
}

/// Allocates a line list as consecutive head/tail pairs in topological order.
#[must_use]
pub fn build_skeleton_lines(pose: &StagedSkeletonPose) -> Vec<LineSegmentVertex> {
    let mut output = Vec::with_capacity(2 * BONE_COUNT);
    build_skeleton_lines_into(pose, &mut output);
    output
}

/// Replaces a line list without allocating if its capacity is at least 122 vertices.
pub fn build_skeleton_lines_into(pose: &StagedSkeletonPose, output: &mut Vec<LineSegmentVertex>) {
    output.clear();
    output.reserve(2 * BONE_COUNT);
    for (points, color) in skeleton_segments(pose) {
        output.extend(points.map(|position| LineSegmentVertex {
            position,
            color: color.linear,
        }));
    }
}

pub(crate) fn skeleton_segments(
    pose: &StagedSkeletonPose,
) -> impl Iterator<Item = ([Vec3; 2], LineColor)> + '_ {
    Bone::ALL
        .into_iter()
        .zip(&pose.bones)
        .map(|(bone, state)| ([state.head.0, state.tail.0], bone_color(bone)))
}

#[derive(Clone, Copy)]
pub(crate) struct LineColor {
    pub(crate) srgb: [u8; 3],
    pub(crate) linear: [f32; 4],
}

pub(crate) const fn color(srgb: [u8; 3], [r, g, b]: [f32; 3]) -> LineColor {
    LineColor {
        srgb,
        linear: [r, g, b, 1.0],
    }
}

#[cfg(feature = "gpu")]
pub(crate) const MAX_MOUNT_PRIMITIVES: usize = 2 * 2 * 3;

pub(crate) enum MountPrimitive {
    Case(ImuModelKind, math::Mat4),
    Stroke([Vec3; 2], f32, LineColor),
}

pub(crate) const MOUNT_OUTLINE_RADIUS: f32 = 2.15;
pub(crate) const INK: LineColor = color([12, 24, 40], [0.003_677, 0.009_134, 0.021_219]);
pub(crate) const CYAN: LineColor = color([74, 231, 255], [0.068_478, 0.799_103, 1.0]);
pub(crate) const YELLOW: LineColor = color([255, 209, 71], [1.0, 0.637_597, 0.063_01]);
const GAME_LIMB: LineColor = color([255, 112, 188], [1.0, 0.162_029, 0.502_886]);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameOverlay {
    Segment([Vec3; 2]),
    Limb([Vec3; 3]),
    Marker(GameMarker),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameMarker {
    pub original: Vec3,
    pub draft: Vec3,
    pub selected: bool,
}

#[cfg(feature = "gpu")]
pub(crate) const GAME_STROKES: usize =
    dangofbt_domain::GAME_OFFSET_BONES.len() * 2 * (RIM_EDGES + 2) + 2 * (4 * 3 + 5 + 4 + 2);

impl GameOverlay {
    pub(crate) fn strokes(
        self,
        camera: &crate::camera::OrbitCamera,
        target: crate::frame::ViewportTargetSpec,
        mut draw: impl FnMut([Vec3; 2], f32, LineColor),
    ) {
        match self {
            Self::Segment(points) => {
                draw(points, 2.75, INK);
                draw(points, 1.5, GAME_LIMB);
            }
            Self::Limb([root, joint, end]) => {
                for (paint, radius) in [(INK, 2.75), (GAME_LIMB, 1.5)] {
                    draw([root, joint], radius, paint);
                    draw([joint, end], radius, paint);
                    draw([joint; 2], radius + 1.5, paint);
                }
            }
            Self::Marker(marker) => marker.strokes(camera, target, draw),
        }
    }
}

impl GameMarker {
    fn strokes(
        self,
        camera: &crate::camera::OrbitCamera,
        target: crate::frame::ViewportTargetSpec,
        mut draw: impl FnMut([Vec3; 2], f32, LineColor),
    ) {
        let view = camera.view_matrix();
        let [x, y, z] = self.original;
        let [ox, oy, oz, _] = math::mul_vec4(&view, [x, y, z, 1.0]);
        let depth = -oz;
        if depth <= 0.0 {
            return;
        }
        let focal = camera.projection_matrix(1.0)[1][1];
        let (ring, dot) = if self.selected {
            (8.0, 4.25)
        } else {
            (5.5, 2.5)
        };
        let radius = ring * target.scale_factor * 2.0 * depth / (target.height as f32 * focal);
        let right = [view[0][0], view[1][0], view[2][0]];
        let up = [view[0][1], view[1][1], view[2][1]];
        let rim = case_rim(right, up, radius, radius, radius).map(|p| math::add(self.original, p));
        // Start at the rim so the physical joint stays visible inside the ring.
        let [x, y, z] = self.draft;
        let [dx, dy, dz, _] = math::mul_vec4(&view, [x, y, z, 1.0]);
        let (u, v) = (dx * depth + ox * dz, dy * depth + oy * dz);
        let length = u.hypot(v);
        if length > radius * dz.abs() {
            let direction = math::add(math::scale(right, u), math::scale(up, v));
            let start = math::add(self.original, math::scale(direction, radius / length));
            draw([start, self.draft], 2.25, INK);
            draw([start, self.draft], 1.0, YELLOW);
        }
        for (paint, width) in [(INK, 2.5), (CYAN, 1.25)] {
            for i in 0..RIM_EDGES {
                draw([rim[i], rim[(i + 1) % RIM_EDGES]], width, paint);
            }
        }
        draw([self.draft; 2], dot + 1.25, INK);
        draw([self.draft; 2], dot, YELLOW);
    }
}

const QUARTER_ARC: [[f32; 2]; 4] = [
    [1.0, 0.0],
    [0.866_025_4, 0.5],
    [0.5, 0.866_025_4],
    [0.0, 1.0],
];
const RIM_EDGES: usize = 4 * QUARTER_ARC.len();

fn case_rim(right: Vec3, up: Vec3, w: f32, h: f32, radius: f32) -> [Vec3; RIM_EDGES] {
    std::array::from_fn(|i| {
        let corner = i / QUARTER_ARC.len();
        let [x, y] = QUARTER_ARC[i % QUARTER_ARC.len()];
        let [x, y] = if corner.is_multiple_of(2) {
            [x, y]
        } else {
            [y, x]
        };
        let dx = w - radius * (1.0 - x);
        let dy = h - radius * (1.0 - y);
        let dx = if matches!(corner, 1 | 2) { -dx } else { dx };
        let dy = if corner >= 2 { -dy } else { dy };
        math::add(math::scale(right, dx), math::scale(up, dy))
    })
}

/// Draw the visible shell in the software preview. The matrix maps local metres to world space.
pub fn draw_tracker_case(
    model: ImuModelKind,
    matrix: [[f32; 4]; 4],
    eye: Vec3,
    mut draw: impl FnMut([Vec3; 3], [u8; 3]),
) {
    use math::{add, cross, dot, scale, sub};
    let [right, up, outward, center] = matrix.map(|[x, y, z, _]| [x, y, z]);
    let [w, h, d] = case_size_m(model).map(|n| n * 0.5);
    let face = crate::case_face_srgb(model);
    let radius = match model {
        ImuModelKind::Wifi => 0.0045,
        ImuModelKind::Generic => 0.0035,
        ImuModelKind::Hid => 0.0025,
    };
    let rim = case_rim(right, up, w, h, radius);
    let depth = scale(outward, d);
    let front = add(center, depth);
    let back = sub(center, depth);
    let show_front = dot(sub(eye, front), outward) > 0.0;
    let show_back = dot(sub(eye, back), outward) < 0.0;
    let lid = if show_front { front } else { back };
    const SHELL: [u8; 3] = [78, 83, 89];
    for i in 0..RIM_EDGES {
        let a = rim[i];
        let b = rim[(i + 1) % RIM_EDGES];
        if show_front || show_back {
            draw(
                [lid, add(lid, a), add(lid, b)],
                if show_front { face } else { SHELL },
            );
        }
        let normal = cross(sub(b, a), outward);
        if dot(normal, sub(eye, add(center, a))) > 0.0 {
            draw([add(front, a), add(front, b), add(back, a)], SHELL);
            draw([add(back, a), add(front, b), add(back, b)], SHELL);
        }
    }
    // Markings sit just above the surface for the depth-tested software rasterizer.
    let mut quad = |mid, x, y, color| {
        let [[a, b], [c, d]] = [sub(mid, y), add(mid, y)].map(|p| [sub(p, x), add(p, x)]);
        draw([a, b, c], color);
        draw([c, b, d], color);
    };
    let top = add(center, scale(up, h + 0.0001));
    if dot(up, sub(eye, top)) > 0.0 {
        quad(
            add(top, scale(depth, 0.45)),
            scale(right, 0.0043),
            scale(outward, 0.0013),
            [23, 26, 30],
        );
    }
    if !show_front {
        return;
    }
    let surface = add(front, scale(outward, 0.0001));
    let point = |x, y| add(surface, add(scale(right, x), scale(up, y)));
    quad(
        point(0.0, 0.0045 - h),
        scale(right, 0.0026),
        scale(up, 0.0006),
        [64, 224, 208],
    );
    match model {
        ImuModelKind::Generic => {}
        ImuModelKind::Hid => {
            for (x, half) in [(-0.004, 0.003), (0.0, 0.0055), (0.004, 0.003)] {
                quad(
                    point(x, 0.0),
                    scale(right, 0.001),
                    scale(up, half),
                    [99, 104, 109],
                );
            }
        }
        ImuModelKind::Wifi => {
            let ink = [244, 246, 248];
            quad(
                point(0.0, -0.0045),
                scale(right, 0.0013),
                scale(up, 0.0013),
                ink,
            );
            for r in [0.005, 0.009] {
                for (sin, cos) in [(-0.54, 0.84), (0.0, 1.0), (0.54, 0.84)] {
                    quad(
                        point(r * sin, r * cos - 0.0045),
                        scale(sub(scale(right, cos), scale(up, sin)), 0.3 * r),
                        scale(add(scale(right, sin), scale(up, cos)), 0.00085),
                        ink,
                    );
                }
            }
        }
    }
}

struct MountPlacement {
    center: Vec3,
    outward: Vec3,
    up: Vec3,
}

fn place_mount(
    pose: &StagedSkeletonPose,
    bone: Bone,
    mount: TrackerMount,
    p: &Proportions,
) -> MountPlacement {
    use Bone::*;
    use math::{add, dot, scale, sub};

    let state = &pose.bones[bone.index()];
    let axes = mount
        .sensor_to_bone
        .map(|basis| math::rotation_columns((state.rotation * basis).xyzw()));
    let measured = mount
        .position
        .map(|[x, y, z]| (state.head + state.rotation.rotate_vector(Vector::new(x, y, z))).0);
    if let (Some(center), Some([_, up, outward])) = (measured, axes) {
        return MountPlacement {
            center,
            outward,
            up,
        };
    }
    let [right, up, back] = math::rotation_columns(state.output_orientation.xyzw());
    let span = sub(state.tail.0, state.head.0);
    let [width, height, depth] = case_size_m(mount.model);
    let at_surface = |contact, normal, fallback_up| {
        // The innermost corner of a tilted case, not its back face center, touches the strap.
        let (up, outward, extent) = match axes {
            Some([x, y, z]) => (
                y,
                z,
                width * dot(x, normal).abs()
                    + height * dot(y, normal).abs()
                    + depth * dot(z, normal).abs(),
            ),
            None => (fallback_up, normal, depth),
        };
        MountPlacement {
            center: measured.unwrap_or_else(|| add(contact, scale(normal, 0.5 * extent))),
            outward,
            up,
        }
    };
    let yaw = || mount.yaw_deg.to_radians().sin_cos();
    if matches!(bone, LeftFoot | RightFoot) {
        // Output +Y points heelward, +Z down. The toe endpoint includes ankle
        // drop; the fitted foot's instep is 49 mm above it at 62% of the span.
        let length = (-dot(span, up)).max(0.0);
        let contact = add(
            add(state.head.0, scale(up, -0.62 * length)),
            scale(back, dot(span, back).max(0.0) - 0.049 * p.stature),
        );
        // Yaw spins the case in the instep plane. At ±180° its top edge faces the heel.
        let (slope, rise) = 35.0_f32.to_radians().sin_cos();
        let normal = sub(scale(up, -slope), scale(back, rise));
        let top = axes.map_or_else(
            || {
                let (sin, cos) = yaw();
                let heelward = sub(scale(up, rise), scale(back, slope));
                sub(scale(right, sin), scale(heelward, cos))
            },
            |[_, y, _]| y,
        );
        return at_surface(contact, normal, top);
    }

    // Project the case normal onto the strap plane. An axial normal has no heading.
    let (sin, cos) = axes
        .and_then(|[_, _, z]| {
            let (s, c) = (-dot(z, right), dot(z, back));
            let length = (s * s + c * c).sqrt();
            (length > 1e-5).then_some((s / length, c / length))
        })
        .unwrap_or_else(yaw);
    let normal = add(scale(right, -sin), scale(back, cos));
    // Cross sections of body.glb at the strap, in the fitted mesh's girth units.
    // The spine lies nearer the back than the sternum or the front of the belt.
    let torso = |side: f32, rear: f32, front: f32| {
        side * sin * sin + (if cos >= 0.0 { rear } else { front }) * cos * cos
    };
    let (fraction, radius) = match bone {
        Head => (0.5, 0.14 * p.stature),
        UpperChest => (0.5, torso(0.15, 0.108, 0.116) * p.shoulders),
        LowerChest => (0.5, torso(0.148, 0.093, 0.145) * p.shoulders),
        UpperWaist => (0.5, torso(0.13, 0.075, 0.142) * p.hips),
        LowerWaist => (0.5, torso(0.118, 0.068, 0.119) * p.hips),
        Hip => (-0.55, torso(0.17, 0.072, 0.134) * p.hips),
        LeftUpperLeg | RightUpperLeg => (0.78, 0.072 * p.hips),
        LeftLowerLeg | RightLowerLeg => {
            // The mesh narrows above the ankle and is centered 8 mm toward the outside.
            let lateral = if bone == LeftLowerLeg { sin } else { -sin };
            (0.75, (0.041 + 0.008 * lateral) * p.hips)
        }
        LeftShoulder | RightShoulder => (0.5, 0.09 * p.stature),
        LeftUpperArm | RightUpperArm => (0.5, 0.044 * p.shoulders),
        _ => (0.5, 0.051 * p.stature),
    };
    let anchor = add(state.head.0, scale(span, fraction));
    at_surface(add(anchor, scale(normal, radius)), normal, up)
}

fn mount_placements(
    pose: &StagedSkeletonPose,
    height: f32,
) -> impl Iterator<Item = (Bone, ImuModelKind, MountPlacement)> {
    let mut proportions = None;
    Bone::ALL
        .into_iter()
        .zip(&pose.mounts)
        .filter_map(move |(bone, mount)| {
            let mount = (*mount)?;
            let p = proportions.get_or_insert_with(|| Proportions::new(pose, height));
            Some((bone, mount.model, place_mount(pose, bone, mount, p)))
        })
}

/// Visits the same world-space case centers used in the desktop preview, in metres.
pub fn mount_centers(
    pose: &StagedSkeletonPose,
    height: f32,
    mut visit: impl FnMut(Bone, [f32; 3]),
) {
    for (bone, _, placement) in mount_placements(pose, height) {
        visit(bone, placement.center);
    }
}

pub(crate) fn draw_mounts(
    pose: &StagedSkeletonPose,
    height: f32,
    eye: Vec3,
    mut draw: impl FnMut(MountPrimitive),
) {
    use MountPrimitive::{Case, Stroke};
    use math::{add, scale, sub};

    for (_, model, placement) in mount_placements(pose, height) {
        let MountPlacement {
            center,
            outward,
            up,
        } = placement;
        let view = sub(eye, center);
        let [_, h, d] = case_size_m(model);
        let height = scale(up, h * 0.5);
        let depth = scale(outward, d * 0.5);
        let matrix = math::affine([math::cross(up, outward), up, outward], center);
        draw(Case(model, matrix));

        // Only the chevron width faces the viewer. Both vectors start on the case.
        let view = scale(view, math::length(view).max(0.001).recip());
        for (offset, direction, length, paint) in
            [(height, up, 0.045, CYAN), (depth, outward, 0.065, YELLOW)]
        {
            let start = add(center, offset);
            let tip = add(start, scale(direction, length));
            let base = sub(tip, scale(direction, 0.019));
            let wing = scale(math::cross(view, direction), 0.0125);
            for (color, radius) in [(INK, MOUNT_OUTLINE_RADIUS), (paint, 1.05)] {
                for from in [start, sub(base, wing), add(base, wing)] {
                    draw(Stroke([from, tip], radius, color));
                }
            }
        }
    }
}

fn bone_color(bone: Bone) -> LineColor {
    use Bone::*;
    // CSS colors as sRGB for the software framebuffer and linear RGB for the GPU.
    match bone {
        Head | LeftFoot | RightFoot => color([255, 215, 0], [1.0, 0.679_542_5, 0.0]),
        Neck => color([192; 3], [0.527_115_1; 3]),
        UpperChest | LeftUpperLeg | RightUpperLeg => color([127, 255, 0], [0.212_230_76, 1.0, 0.0]),
        LowerChest => color([128, 0, 128], [0.215_860_5, 0.0, 0.215_860_5]),
        LowerWaist | LeftLowerArm | RightLowerArm => color([255, 0, 0], [1.0, 0.0, 0.0]),
        Hip => color([255, 165, 0], [1.0, 0.376_262_13, 0.0]),
        LeftLowerLeg | RightLowerLeg => color([0, 128, 128], [0.0, 0.215_860_5, 0.215_860_5]),
        UpperWaist | LeftUpperArm | RightUpperArm => {
            color([205, 92, 92], [0.610_495_57, 0.107_023_105, 0.107_023_105])
        }
        LeftHand | RightHand => color([255, 0, 255], [1.0, 0.0, 1.0]),
        LeftShoulder | RightShoulder => color([0, 255, 255], [0.0, 1.0, 1.0]),
        _ => color([255, 192, 203], [1.0, 0.527_115_1, 0.597_201_76]),
    }
}

fn is_right_side(bone: Bone) -> bool {
    use Bone::*;
    (RightUpperLeg..=RightFoot).contains(&bone)
        || (RightShoulder..=RightHand).contains(&bone)
        || (RightThumbMetacarpal..=RightLittleDistal).contains(&bone)
        || (RightBigToe..=RightLittleToe).contains(&bone)
}

struct Proportions {
    stature: f32,
    shoulders: f32,
    hips: f32,
    hand: f32,
}

impl Proportions {
    fn new(pose: &StagedSkeletonPose, height: f32) -> Self {
        let len = |bone: Bone| pose.bones[bone.index()].length.0;
        let height = positive_or(height, || stature_from_bones(pose));
        let stature = positive_or(height / REFERENCE_HEIGHT_M, || 1.0);
        let hip_spacing = math::length(math::sub(
            pose.bones[Bone::LeftUpperLeg.index()].head.0,
            pose.bones[Bone::RightUpperLeg.index()].head.0,
        ));
        Self {
            stature,
            shoulders: positive_or(
                (len(Bone::LeftShoulder) + len(Bone::RightShoulder)) / 0.338,
                || stature,
            ),
            hips: positive_or(hip_spacing / 0.23, || stature),
            hand: positive_or(len(Bone::LeftHand) / 0.08, || stature),
        }
    }
}

fn positive_or(value: f32, fallback: impl FnOnce() -> f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback()
    }
}

#[derive(Clone, Copy)]
enum Girth {
    Stature,
    Shoulders,
    Hips,
    Hand,
    Neck,
}

enum Placement {
    Span {
        girth: Girth,
        ratios: Vec3,
        offset: Vec3,
    },
    Head,
    Foot,
    Finger,
}

struct Profile {
    name: &'static str,
    extent: f32,
    placement: Placement,
    tilt: Option<[Vec3; 3]>,
}

impl Profile {
    fn span(name: &'static str, extent: f32, girth: Girth, ratios: Vec3, offset: Vec3) -> Self {
        Self {
            name,
            extent,
            placement: Placement::Span {
                girth,
                ratios,
                offset,
            },
            tilt: None,
        }
    }

    fn finger(name: &'static str, extent: f32) -> Self {
        Self {
            name,
            extent,
            placement: Placement::Finger,
            tilt: Some(BEND_FINGER),
        }
    }

    fn toe(name: &'static str, extent: f32, depth: f32) -> Self {
        // +Y is back toward the ankle, so the painted cap stays tucked into the foot.
        Self::span(
            name,
            extent,
            Girth::Stature,
            [1.0, 1.5, depth],
            [0.0, 0.5, -0.02],
        )
    }

    fn tilted(mut self, tilt: [Vec3; 3]) -> Self {
        self.tilt = Some(tilt);
        self
    }

    fn fit(&self, length: f32, p: &Proportions, mirrored: bool, foot_drop: f32) -> (Vec3, Vec3) {
        let side = if mirrored { -1.0 } else { 1.0 };
        let (mut size, offset) = match self.placement {
            Placement::Span {
                girth,
                ratios: [width, span, depth],
                offset: [x, y, z],
            } => {
                let girth = match girth {
                    Girth::Stature => p.stature,
                    Girth::Shoulders => p.shoulders,
                    Girth::Hips => p.hips,
                    Girth::Hand => p.hand,
                    Girth::Neck => p.stature.powf(0.6),
                };
                (
                    [width * girth, span * length / self.extent, depth * girth],
                    [side * x * length, y * length, z * length],
                )
            }
            Placement::Head => {
                // A zero-length head still has a skull; only its girth follows stature.
                let size = p.stature.sqrt().sqrt();
                ([size, 1.04 * size, size], [0.0, 0.03 * size, 0.0])
            }
            Placement::Foot => {
                let foot = length / 0.13;
                (
                    [0.91 * foot, 1.12 * foot, 1.1 * p.stature],
                    [0.0, -0.1 * length, foot_drop - 0.1 * p.stature],
                )
            }
            Placement::Finger => (
                [p.hand, length / self.extent, p.hand],
                [-0.003 * p.stature * side, -0.008 * p.stature * side, 0.0],
            ),
        };
        size[0] *= side;
        (size, offset)
    }
}

const fn around_x(sin: f32, cos: f32) -> [Vec3; 3] {
    [[1.0, 0.0, 0.0], [0.0, cos, sin], [0.0, -sin, cos]]
}

const TILT_SHOULDER: [Vec3; 3] = around_x(-0.275_637_36, 0.961_261_7); // -16°
const TILT_FOOT: [Vec3; 3] = around_x(-0.669_130_6, 0.743_144_8); // -42°
const TILT_HAND: [Vec3; 3] = [
    // Three Euler XYZ (5°, 180°, -5°)
    [-0.996_194_7, -0.086_824_09, -0.007_596_123_5],
    [-0.087_155_74, 0.992_403_86, 0.086_824_09],
    [0.0, 0.087_155_74, -0.996_194_7],
];
const BEND_FINGER: [Vec3; 3] = [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]];

fn profile(bone: Bone) -> Profile {
    use Bone::*;
    use Girth::{Hand, Hips, Shoulders, Stature};

    // Extents are abs(min.y) of each node's local POSITION accessor in body.glb.
    // The tilt maps asset axes to bone axes before the latter are scaled.
    let span =
        |name, extent, girth, ratios, y| Profile::span(name, extent, girth, ratios, [0.0, y, 0.0]);
    match bone {
        Head => Profile {
            name: "head",
            extent: 0.095_952_75,
            placement: Placement::Head,
            tilt: None,
        },
        Neck => span("neck", 0.098_428_01, Girth::Neck, [1.0; 3], -0.1),
        UpperChest => span(
            "upper_chest",
            0.157_484_89,
            Shoulders,
            [0.95, 1.0, 0.95],
            -0.25,
        ),
        LowerChest => span(
            "lower_chest",
            0.146_686_67,
            Shoulders,
            [0.95, 1.0, 0.95],
            -0.07,
        ),
        UpperWaist => span("upper_waist", 0.102_982_52, Hips, [1.0, 1.05, 1.0], 0.02),
        LowerWaist => span("lower_waist", 0.103_702_13, Hips, [1.0; 3], -0.48),
        Hip => span("hip", 0.040_340_602, Hips, [0.98, 0.95, 1.0], -2.6),
        LeftUpperLeg | RightUpperLeg => span("upper_leg", 0.413_397_55, Hips, [1.0; 3], -0.1),
        LeftLowerLeg | RightLowerLeg => {
            span("lower_leg", 0.404_465_44, Hips, [1.0, 0.78, 1.0], -0.08)
        }
        LeftFoot | RightFoot => Profile {
            name: "foot",
            extent: 0.145_185_34,
            placement: Placement::Foot,
            tilt: Some(TILT_FOOT),
        },
        LeftShoulder | RightShoulder => Profile::span(
            "shoulder",
            0.177_508_06,
            Stature,
            [1.0; 3],
            [0.05, -0.33, 0.0],
        )
        .tilted(TILT_SHOULDER),
        LeftUpperArm | RightUpperArm => span(
            "upper_arm",
            0.255_912_9,
            Shoulders,
            [0.87, 1.0, 0.87],
            -0.07,
        ),
        LeftLowerArm | RightLowerArm => span(
            "lower_arm",
            0.255_912_87,
            Shoulders,
            [0.89, 1.0, 0.89],
            -0.03,
        ),
        LeftHand | RightHand => span("hand", 0.071_467_75, Hand, [1.0; 3], -0.1).tilted(TILT_HAND),
        LeftThumbMetacarpal | RightThumbMetacarpal => {
            Profile::finger("thumb_metacarpal", 0.029_053_558)
        }
        LeftThumbProximal | RightThumbProximal => Profile::finger("thumb_proximal", 0.016_202_24),
        LeftThumbDistal | RightThumbDistal => Profile::finger("thumb_distal", 0.018_041_603),
        LeftIndexProximal | RightIndexProximal => Profile::finger("index_proximal", 0.031_693_764),
        LeftIndexIntermediate | RightIndexIntermediate => {
            Profile::finger("index_intermediate", 0.017_938_737)
        }
        LeftIndexDistal | RightIndexDistal => Profile::finger("index_distal", 0.018_019_33),
        LeftMiddleProximal | RightMiddleProximal => {
            Profile::finger("middle_proximal", 0.036_221_57)
        }
        LeftMiddleIntermediate | RightMiddleIntermediate => {
            Profile::finger("middle_intermediate", 0.020_501_379)
        }
        LeftMiddleDistal | RightMiddleDistal => Profile::finger("middle_distal", 0.018_019_33),
        LeftRingProximal | RightRingProximal => Profile::finger("ring_proximal", 0.031_693_883),
        LeftRingIntermediate | RightRingIntermediate => {
            Profile::finger("ring_intermediate", 0.017_938_737)
        }
        LeftRingDistal | RightRingDistal => Profile::finger("ring_distal", 0.018_019_33),
        LeftLittleProximal | RightLittleProximal => {
            Profile::finger("little_proximal", 0.027_166_136)
        }
        LeftLittleIntermediate | RightLittleIntermediate => {
            Profile::finger("little_intermediate", 0.015_376_035)
        }
        LeftLittleDistal | RightLittleDistal => Profile::finger("little_distal", 0.018_019_33),
        LeftBigToe | RightBigToe => Profile::toe("big_toe", 0.038_978_882, 1.1),
        LeftIndexToe | RightIndexToe => Profile::toe("index_toe", 0.026_887_044, 1.0),
        LeftMiddleToe | RightMiddleToe => Profile::toe("middle_toe", 0.024_393_998, 1.0),
        LeftRingToe | RightRingToe => Profile::toe("ring_toe", 0.021_137, 1.0),
        LeftLittleToe | RightLittleToe => Profile::toe("little_toe", 0.013_035_346, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{assert_near, mul_vec4};
    use crate::test_pose::t_pose;

    fn hid(yaw_deg: f32) -> TrackerMount {
        TrackerMount {
            yaw_deg,
            sensor_to_bone: None,
            position: None,
            model: ImuModelKind::Hid,
        }
    }

    #[test]
    fn room_and_desktop_use_the_rotated_measurement_instead_of_the_strap_fraction() {
        use dangofbt_domain::Rotation;
        use std::f32::consts::FRAC_PI_2;

        let mut pose = t_pose();
        let bone = Bone::LeftLowerLeg;
        let i = bone.index();
        let head = pose.bones[i].head.0;
        let mut mount = hid(0.0);
        mount.sensor_to_bone = Some(Rotation::from_axis_angle(Vector::Z, FRAC_PI_2));
        pose.mounts[i] = Some(mount);
        let center = |pose: &StagedSkeletonPose| {
            let mut centers = Vec::new();
            mount_centers(pose, REFERENCE_HEIGHT_M, |bone, point| {
                centers.push((bone, point));
            });
            assert_eq!(centers.len(), 1);
            assert_eq!(centers[0].0, bone);
            centers[0].1
        };
        let relative = |pose: &StagedSkeletonPose| math::sub(center(pose), head);
        let estimate = relative(&pose);
        assert_near(estimate[1], -0.30);
        assert_near(estimate[2], 0.046);

        mount.position = Some([0.02, -0.17, 0.06]);
        pose.mounts[i] = Some(mount);
        pose.bones[i].length.0 = 0.52;
        pose.bones[i].tail.0[1] = head[1] - 0.52;
        pose.bones[i].rotation = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        let expected = [0.06, -0.17, -0.02];
        assert_near(math::length(math::sub(relative(&pose), expected)), 0.0);

        let mut desktop = None;
        draw_mounts(&pose, REFERENCE_HEIGHT_M, [0.0; 3], |primitive| {
            if let MountPrimitive::Case(_, matrix) = primitive {
                desktop = Some(matrix);
            }
        });
        let matrix = desktop.unwrap();
        let [x, y, z, _] = matrix[3];
        assert_eq!([x, y, z], center(&pose));
        assert_near(matrix[1][2], 1.0);
        assert_near(matrix[2][0], 1.0);
    }

    #[test]
    fn measured_foot_uses_bone_axes_even_before_case_orientation_is_available() {
        use dangofbt_domain::Rotation;
        use std::f32::consts::FRAC_PI_2;

        let mut pose = t_pose();
        let i = Bone::LeftFoot.index();
        pose.mounts[i] = Some(TrackerMount {
            position: Some([0.01, 0.04, -0.08]),
            ..hid(180.0)
        });
        let before = pose;
        pose.bones[i].rotation = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        assert!(!before.visually_matches_bones(&pose.bones));
        let mut center = None;
        mount_centers(&pose, 0.0, |_, point| center = Some(point));
        let offset = math::sub(center.unwrap(), pose.bones[i].head.0);
        assert_near(math::length(math::sub(offset, [-0.08, 0.04, -0.01])), 0.0);
    }

    #[test]
    fn arrows_start_at_the_port_edge_and_front_of_each_case() {
        use math::{add, dot, scale, sub};
        let mut pose = t_pose();
        let bone = Bone::LeftFoot;
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        for model in [ImuModelKind::Wifi, ImuModelKind::Generic, ImuModelKind::Hid] {
            let mount = TrackerMount {
                model,
                ..hid(135.0)
            };
            pose.mounts[bone.index()] = Some(mount);
            let case = place_mount(&pose, bone, mount, &p);
            let [_, h, d] = case_size_m(model);
            let mut arrows = Vec::new();
            draw_mounts(
                &pose,
                REFERENCE_HEIGHT_M,
                add(case.center, case.outward),
                |primitive| match primitive {
                    MountPrimitive::Case(kind, matrix) => {
                        assert_eq!(kind, model);
                        assert_eq!(
                            matrix,
                            math::affine(
                                [math::cross(case.up, case.outward), case.up, case.outward],
                                case.center
                            )
                        );
                    }
                    MountPrimitive::Stroke(points, _, color) if color.srgb != [12, 24, 40] => {
                        arrows.push(points)
                    }
                    _ => {}
                },
            );
            for ([base, tip], dir, span) in [(arrows[0], case.up, h), (arrows[3], case.outward, d)]
            {
                assert_near(
                    math::length(sub(base, add(case.center, scale(dir, span * 0.5)))),
                    0.0,
                );
                assert_near(dot(math::unit(sub(tip, base)), dir), 1.0);
            }
        }
    }

    #[test]
    fn mount_heading_tracks_the_bone_in_the_wearers_frame() {
        use Bone::*;
        let mut pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        for (bone, yaw, expected) in [
            (Hip, 0.0, [0.0, 0.0, 1.0]),
            (Hip, 90.0, [-1.0, 0.0, 0.0]),
            (Hip, -90.0, [1.0, 0.0, 0.0]),
            (Hip, 180.0, [0.0, 0.0, -1.0]),
            (LeftUpperArm, 90.0, [0.0, 1.0, 0.0]),
            (RightLowerArm, -90.0, [0.0, 1.0, 0.0]),
        ] {
            let placement = place_mount(&pose, bone, hid(yaw), &p);
            assert_near(math::dot(placement.outward, expected), 1.0);
            let state = pose.bones[bone.index()];
            let mid = math::scale(math::add(state.head.0, state.tail.0), 0.5);
            let offset = math::sub(placement.center, mid);
            assert!(math::dot(offset, expected) > 0.04);
            assert_near(math::dot(placement.outward, placement.up), 0.0);
        }

        let arm = LeftUpperArm.index();
        let before = pose;
        pose.mounts[arm] = Some(hid(90.0));
        assert!(!before.visually_matches(&pose));
        pose.bones[arm] = pose.bones[LeftUpperLeg.index()];
        let lowered = place_mount(&pose, LeftUpperArm, hid(90.0), &p);
        assert_near(lowered.outward[0], -1.0);
        let contact = lowered.center[0] + 0.005;
        assert_near(contact, pose.bones[arm].head.0[0] - 0.044);
    }

    #[test]
    fn inverting_a_calibrated_case_flips_its_top_without_moving_the_strap() {
        use dangofbt_domain::Rotation;
        use std::f32::consts::PI;

        let mut pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        let bone = Bone::UpperChest;
        let mut mount = hid(180.0);
        mount.sensor_to_bone = Some(Rotation::from_euler_yxz(0.0, PI, 0.0));
        pose.mounts[bone.index()] = Some(mount);
        let before = pose;
        let upright = place_mount(&pose, bone, mount, &p);
        mount.sensor_to_bone = Some(Rotation::from_euler_yxz(0.0, PI, PI));
        pose.mounts[bone.index()] = Some(mount);
        assert!(!before.visually_matches(&pose));
        let inverted = place_mount(&pose, bone, mount, &p);
        assert_near(upright.up[1], 1.0);
        assert_near(inverted.up[1], -1.0);
        assert_near(inverted.outward[2], -1.0);
        assert_near(
            math::length(math::sub(inverted.center, upright.center)),
            0.0,
        );
    }

    #[test]
    fn tilted_sideways_case_clears_the_sternum_at_its_inner_edge() {
        use dangofbt_domain::Rotation;
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

        let pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        let bone = Bone::UpperChest;
        let mut mount = hid(0.0);
        mount.sensor_to_bone = Some(Rotation::from_euler_yxz(FRAC_PI_6, PI, FRAC_PI_2));
        let case = place_mount(&pose, bone, mount, &p);
        assert_near(case.up[0], 1.0);
        assert_near(case.outward[1], -0.5);
        assert_near(case.outward[2], -FRAC_PI_6.cos());
        let state = pose.bones[bone.index()];
        let mid = math::scale(math::add(state.head.0, state.tail.0), 0.5);
        let offset = math::sub(case.center, mid);
        assert_near(offset[0], 0.0);
        assert_near(offset[1], 0.0);
        let clearance = 0.014 * 0.5 + 0.005 * FRAC_PI_6.cos();
        assert_near(-offset[2] - clearance, 0.116 * p.shoulders);
    }

    #[test]
    fn calibrated_foot_follows_segment_rotation_without_the_mesh_quarter_turn() {
        use dangofbt_domain::{Rotation, Vector, WorldSpace};
        use std::f32::consts::FRAC_PI_2;

        let mut pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        let bone = Bone::LeftFoot;
        let mut mount = hid(180.0);
        let instep = place_mount(&pose, bone, mount, &p);
        mount.sensor_to_bone = Some(Rotation::from_axis_angle(Vector::X, -FRAC_PI_2));
        pose.mounts[bone.index()] = Some(mount);
        let standing = place_mount(&pose, bone, mount, &p);
        assert_near(standing.up[2], -1.0);
        assert_near(standing.outward[1], 1.0);
        let shift = math::sub(standing.center, instep.center);
        assert_near(math::dot(math::unit(shift), instep.outward), 1.0);

        let before = pose;
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, FRAC_PI_2);
        let state = &mut pose.bones[bone.index()];
        state.rotation = turn * state.rotation;
        assert!(!before.visually_matches_bones(&pose.bones));
        let state = &mut pose.bones[bone.index()];
        state.output_orientation = turn * state.output_orientation;
        state.head = turn.rotate_point(state.head);
        state.tail = turn.rotate_point(state.tail);
        let turned = place_mount(&pose, bone, mount, &p);
        assert_near(turned.up[0], -1.0);
        assert_near(turned.outward[1], 1.0);
        let [x, y, z] = standing.center;
        assert_near(math::length(math::sub(turned.center, [z, y, -x])), 0.0);
    }

    #[test]
    fn straps_follow_the_sternum_belt_and_distal_thigh() {
        use Bone::*;
        let pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        let chest = place_mount(&pose, UpperChest, hid(180.0), &p);
        let belt = place_mount(&pose, Hip, hid(0.0), &p);
        assert!((-0.13..-0.12).contains(&chest.center[2]));
        assert!((0.075..0.09).contains(&belt.center[2]));
        assert!(belt.center[1] > pose.bones[Hip.index()].head.0[1]);
        for (bone, yaw) in [(LeftUpperLeg, 120.0), (RightUpperLeg, -120.0)] {
            let thigh = place_mount(&pose, bone, hid(yaw), &p);
            let state = pose.bones[bone.index()];
            let fraction = (state.head.0[1] - thigh.center[1]) / state.length.0;
            assert!((0.75..=0.80).contains(&fraction));
            assert_near(thigh.outward[2], -0.5);
            assert!(thigh.outward[0] * state.head.0[0] > 0.0);
        }
    }

    #[test]
    fn shin_straps_sit_above_both_ankles_on_the_tapered_mesh() {
        use Bone::*;
        let pose = t_pose();
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        for (bone, yaw) in [(LeftLowerLeg, 90.0), (RightLowerLeg, -90.0)] {
            let shin = pose.bones[bone.index()];
            let strap = place_mount(&pose, bone, hid(yaw), &p);
            let above_ankle = strap.center[1] - shin.tail.0[1];
            assert!((0.09..0.11).contains(&above_ankle));
            let contact = math::sub(strap.center, math::scale(strap.outward, 0.005));
            let outside = contact[0].abs() - shin.tail.0[0].abs();
            assert!((0.047..0.051).contains(&outside));
        }
    }

    #[test]
    fn foot_case_touches_the_instep_and_rolls_with_the_wearer() {
        use math::{dot, scale, sub};
        let mut pose = t_pose();
        let bone = Bone::LeftFoot;
        let p = Proportions::new(&pose, REFERENCE_HEIGHT_M);
        pose.bones[bone.index()].tail.0[1] -= 0.08;
        let standing = place_mount(&pose, bone, hid(180.0), &p);
        let contact = sub(standing.center, scale(standing.outward, 0.005));
        let toe = pose.bones[bone.index()].tail.0;
        assert_near(contact[1] - toe[1], 0.049);
        assert_near(contact[2] - toe[2], 0.0494);
        assert!(standing.up[1] > 0.5 && standing.up[2] > 0.8);
        assert!(standing.outward[1] > 0.8 && standing.outward[2] < -0.5);
        assert_near(dot(standing.up, standing.outward), 0.0);
        for yaw in [0.0_f32, 90.0, -90.0, 135.0] {
            let spun = place_mount(&pose, bone, hid(yaw), &p);
            assert_eq!(spun.center, standing.center);
            assert_eq!(spun.outward, standing.outward);
            assert_near(dot(spun.up, standing.outward), 0.0);
            assert_near(dot(spun.up, standing.up), -yaw.to_radians().cos());
            assert_near(spun.up[0], yaw.to_radians().sin());
        }
        let roll = |[x, y, z]: Vec3| [x, -z, y];
        let state = &mut pose.bones[bone.index()];
        state.head.0 = roll(state.head.0);
        state.tail.0 = roll(state.tail.0);
        state.output_orientation =
            dangofbt_domain::Rotation::try_from_xyzw([1.0, 0.0, 0.0, 0.0]).unwrap();
        let lying = place_mount(&pose, bone, hid(180.0), &p);
        assert_near(dot(lying.outward, roll(standing.outward)), 1.0);
        assert_near(dot(lying.up, roll(standing.up)), 1.0);
        assert_near(math::length(sub(lying.center, roll(standing.center))), 0.0);
    }

    #[test]
    fn t_pose_meshes_are_finite_with_correct_winding() {
        let pose = t_pose();
        let instances = build_skeleton_instances(&pose, REFERENCE_HEIGHT_M);
        assert_eq!(instances.len(), BONE_COUNT);
        assert_eq!(instances.iter().filter(|part| part.mirrored).count(), 27);
        for (part, bone) in instances.iter().zip(Bone::ALL) {
            assert_eq!(part.bone, bone);
            assert!(part.model_matrix.iter().flatten().all(|n| n.is_finite()));
            let [x, y, z, _] = part.model_matrix.map(|[x, y, z, _]| [x, y, z]);
            let det = math::dot(x, math::cross(y, z));
            assert!(det.abs() > 1e-4, "degenerate transform for {bone:?}");
            assert_eq!(det < 0.0, part.mirrored, "incorrect winding for {bone:?}");
            let [nx, ny, nz] = part.normal_matrix();
            assert_near(math::dot(nx, x), 1.0);
            assert_near(math::dot(nx, z), 0.0);
            assert_near(math::dot(ny, y), 1.0);
            assert_near(math::dot(nz, z), 1.0);
        }
        let (left, right) = (
            &instances[Bone::LeftFoot.index()],
            &instances[Bone::RightFoot.index()],
        );
        assert_eq!(left.mesh_node_name, "foot");
        assert_eq!(left.mesh_node_name, right.mesh_node_name);
    }

    #[test]
    fn zero_length_head_scales_by_stature_and_toes_tuck_into_foot() {
        let pose = t_pose();
        let meshes = build_skeleton_instances(&pose, REFERENCE_HEIGHT_M * 2.0);
        let head = &meshes[Bone::Head.index()];
        let size = 2.0_f32.powf(0.25);
        assert_eq!(pose.bones[Bone::Head.index()].length.0, 0.0);
        assert_near(head.model_matrix[0][0], size);
        assert_near(head.model_matrix[1][1], 1.04 * size);
        assert_near(
            head.model_matrix[3][1],
            pose.bones[Bone::Head.index()].head.0[1] + 0.03 * size,
        );
        for toe in [Bone::LeftBigToe, Bone::RightBigToe] {
            let state = &pose.bones[toe.index()];
            let mesh = &meshes[toe.index()];
            let tip = mul_vec4(&mesh.model_matrix, [0.0, -0.038_978_882, 0.0, 1.0]);
            let sole_offset = math::transform_direction(
                math::rotation_columns(state.output_orientation.xyzw()),
                [0.0, 0.0, -0.02 * state.length.0],
            );
            for (computed, expected) in tip.into_iter().zip(math::add(state.tail.0, sole_offset)) {
                assert_near(computed, expected);
            }
        }
    }

    #[test]
    fn mesh_and_line_builders_keep_caller_allocations() {
        let mut pose = t_pose();
        let mut meshes = Vec::with_capacity(BONE_COUNT);
        let mut lines = Vec::with_capacity(2 * BONE_COUNT);
        let (mesh_ptr, line_ptr) = (meshes.as_ptr(), lines.as_ptr());
        for _ in 0..3 {
            pose.bones[Bone::Head.index()].head.0[0] += 1.0;
            build_skeleton_instances_into(&pose, REFERENCE_HEIGHT_M, &mut meshes);
            build_skeleton_lines_into(&pose, &mut lines);
            assert_eq!(meshes.as_ptr(), mesh_ptr);
            assert_eq!(lines.as_ptr(), line_ptr);
            assert_eq!(lines[0].position, pose.bones[Bone::Head.index()].head.0);
            assert_eq!(meshes[0].model_matrix[3][0], lines[0].position[0]);
        }
        assert_eq!(lines.len(), 2 * BONE_COUNT);
        let lines = build_skeleton_lines(&pose);
        for ([start, end], state) in lines.as_chunks::<2>().0.iter().zip(&pose.bones) {
            assert_eq!(start.position, state.head.0);
            assert_eq!(end.position, state.tail.0);
            assert_eq!(start.color, end.color);
        }
        assert_eq!(
            lines[2 * Bone::LeftShoulder.index()].color,
            [0.0, 1.0, 1.0, 1.0]
        );
        assert_eq!(
            lines[2 * Bone::RightBigToe.index()].color,
            [1.0, 0.527_115_1, 0.597_201_76, 1.0]
        );
    }

    #[test]
    fn foot_mesh_width_scales_from_horizontal_length_not_ankle_drop() {
        let mut flat_pose = t_pose();
        let foot_idx = Bone::LeftFoot.index();
        let head = flat_pose.bones[foot_idx].head.0;
        flat_pose.bones[foot_idx].tail.0 = [head[0], head[1], head[2] - 0.115];
        flat_pose.bones[foot_idx].length = dangofbt_domain::Metres(0.115);

        let mut ankle_pose = flat_pose;
        ankle_pose.bones[foot_idx].tail.0 = [head[0], head[1] - 0.07, head[2] - 0.115];
        ankle_pose.bones[foot_idx].length = dangofbt_domain::Metres(0.07_f32.hypot(0.115));

        let flat_foot = &build_skeleton_instances(&flat_pose, REFERENCE_HEIGHT_M)[foot_idx];
        let ankle_foot = &build_skeleton_instances(&ankle_pose, REFERENCE_HEIGHT_M)[foot_idx];

        // Foot mesh X width and Y span must match the horizontal length, not the 17%-longer diagonal.
        assert_near(ankle_foot.model_matrix[0][0], flat_foot.model_matrix[0][0]);
        assert_near(ankle_foot.model_matrix[1][2], flat_foot.model_matrix[1][2]);
        // Vertical position shifts downward by foot_drop (0.07 m along world -Y).
        assert_near(
            flat_foot.model_matrix[3][1] - ankle_foot.model_matrix[3][1],
            0.07,
        );
    }
}
