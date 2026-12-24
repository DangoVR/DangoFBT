//! Articulated rigid mesh placement and colored bone segments for the skeleton preview.

use dangofbt_domain::{BONE_COUNT, Bone, Vector};

use crate::camera::{REFERENCE_HEIGHT_M, stature_from_bones};
use crate::math::{self, Vec3};
use crate::{ImuModelKind, StagedSkeletonPose, TrackerMount, case_size_m};

/// Path relative to the application asset root.
pub const BODY_MODEL_PATH: &str = "models/skeleton/body.glb";

/// Number of rigid body mesh assemblies placed from `body.glb`.
pub const BODY_PART_COUNT: usize = 17;

/// Diameter of the bone segments in logical pixels.
pub const SKELETON_LINE_WIDTH: f32 = 4.0;

/// Placement of one painted mesh. The model transform consumes node-local vertices,
/// with the glTF node's authored translation, rotation and scale removed.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidPartInstance {
    pub bone: Bone,
    pub mesh_node_name: &'static str,
    pub model_matrix: [[f32; 4]; 4],
    /// Linear RGBA modulation of the glTF base-color texture and material factor.
    pub base_rgba: [f32; 4],
    /// Linear RGB modulation of the surface color, with intensity in the fourth component.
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

/// Allocates one rigid instance for each articulated body part in topological order.
#[must_use]
pub fn build_skeleton_instances(
    pose: &StagedSkeletonPose,
    user_height_m: f32,
) -> Vec<RigidPartInstance> {
    let mut output = Vec::with_capacity(BODY_PART_COUNT);
    build_skeleton_instances_into(pose, user_height_m, &mut output);
    output
}

// Reference dimensions from Alba-VR-Stride.glb (`extras.fit.lengths` and node pivots, metres).
// Alba's authored rest frame faces +Z with +Y up and wearer's left along +X.
const ALBA_HEIGHT_M: f32 = 1.976_4;
const ALBA_HIP_SPAN: f32 = 0.210;
const ALBA_SHOULDER_SPAN: f32 = 0.431;
const ALBA_PELVIS_H: f32 = 0.119_142_86;
const ALBA_ABDOMEN_H: f32 = 0.158_857_15;
const ALBA_CHEST_H: f32 = 0.275_5;
const ALBA_TORSO_H: f32 = ALBA_PELVIS_H + ALBA_ABDOMEN_H + ALBA_CHEST_H;
const ALBA_CHEST_SHOULDER_Y: f32 = 0.208;
const ALBA_CHEST_NECK_TO_SHOULDER: f32 = ALBA_CHEST_H - ALBA_CHEST_SHOULDER_Y;
const ALBA_NECK_H: f32 = 0.078_340_83;
const ALBA_NECK_HEAD_Z: f32 = 0.016_208_45;
const ALBA_HEAD_EYE_Y: f32 = 0.036;
const ALBA_UPPER_ARM: f32 = 0.343;
const ALBA_FOREARM: f32 = 0.303;
const ALBA_HAND_SPAN: f32 = 0.089_7;
const ALBA_THIGH: f32 = 0.520;
const ALBA_SHIN: f32 = 0.505;
const ALBA_FOOT_SOLE_Y: f32 = 0.085;
const ALBA_FOOT_BALL_Z: f32 = 0.145;

const BODY_BASE_RGBA: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const BODY_EMISSIVE_RGBA: [f32; 4] = [1.0, 1.0, 1.0, 0.18];

/// Replaces the instance list without allocating if its capacity is at least `BODY_PART_COUNT`.
/// Nonpositive or nonfinite stature uses the length of the standing bone chain.
pub fn build_skeleton_instances_into(
    pose: &StagedSkeletonPose,
    user_height_m: f32,
    output: &mut Vec<RigidPartInstance>,
) {
    use Bone::*;

    output.clear();
    output.reserve(BODY_PART_COUNT);
    let p = Proportions::new(pose, user_height_m);
    let stature_scale = p.stature * (REFERENCE_HEIGHT_M / ALBA_HEIGHT_M);
    let head_scale = 0.84 * p.stature.sqrt().sqrt();

    let state = |bone: Bone| &pose.bones[bone.index()];
    let orient = |bone: Bone| math::rotation_columns(state(bone).output_orientation.xyzw());

    let hip_spacing = positive_or(
        math::length(math::sub(
            state(LeftUpperLeg).head.0,
            state(RightUpperLeg).head.0,
        )),
        || 0.23 * p.stature,
    );
    let shoulder_spacing = positive_or(
        math::length(math::sub(
            state(LeftUpperArm).head.0,
            state(RightUpperArm).head.0,
        )),
        || 0.35 * p.stature,
    );

    let chest_sx = shoulder_spacing / ALBA_SHOULDER_SPAN;
    let chest_sz = 0.5 * (chest_sx + stature_scale);
    let abdomen_sx = chest_sx * 0.96;
    let abdomen_sz = chest_sz * 0.96;
    let pelvis_sx = 0.45 * chest_sx + 0.55 * (hip_spacing / ALBA_HIP_SPAN);
    let pelvis_sz = stature_scale * 0.96;
    let arm_girth = 0.5 * (chest_sx + stature_scale);
    let leg_girth = stature_scale * 0.96;
    let hand_girth = p.hand * (0.08 / ALBA_HAND_SPAN);

    let torso_len = [UpperChest, LowerChest, UpperWaist, LowerWaist, Hip]
        .into_iter()
        .map(|bone| state(bone).length.0)
        .sum::<f32>();
    let torso_sy = positive_or(torso_len / ALBA_TORSO_H, || stature_scale);

    // 1. Head: skull base sits below the HMD eye point and aligns with the neck pivot.
    let head_orient = orient(Head);
    let head_origin = math::sub(
        math::sub(
            state(Head).head.0,
            math::scale(head_orient[1], ALBA_HEAD_EYE_Y * head_scale),
        ),
        math::scale(head_orient[2], ALBA_NECK_HEAD_Z * head_scale),
    );
    push_alba_part(
        output,
        Head,
        "Head",
        head_orient,
        [head_scale; 3],
        head_origin,
    );

    // 2. Spine landmarks: Pelvis rises from Hip.tail, Chest anchors shoulders/collar on UpperChest,
    //    and Abdomen & Neck bridge the adjacent sockets seamlessly even under spine bend/twist.
    let hip_orient = orient(Hip);
    let pelvis_h = (ALBA_PELVIS_H * torso_sy).max(1e-4);
    let pelvis_sy = pelvis_h / ALBA_PELVIS_H;
    let pelvis_origin = state(Hip).tail.0;
    let pelvis_top = math::add(pelvis_origin, math::scale(hip_orient[1], pelvis_h));

    let chest_orient = orient(UpperChest);
    let shoulder_mid = math::scale(
        math::add(state(LeftUpperArm).head.0, state(RightUpperArm).head.0),
        0.5,
    );
    let shoulder_drop = math::dot(
        math::sub(state(UpperChest).head.0, shoulder_mid),
        chest_orient[1],
    )
    .clamp(0.0, 0.12 * p.stature);
    let chest_sy = (0.65 * torso_sy + 0.35 * stature_scale).max(1e-4);
    let chest_h = ALBA_CHEST_H * chest_sy;
    let collar_lift =
        (ALBA_CHEST_NECK_TO_SHOULDER * chest_sy - shoulder_drop).clamp(0.0, 0.008 * p.stature);
    let chest_top = math::add(
        state(UpperChest).head.0,
        math::scale(chest_orient[1], collar_lift),
    );
    let chest_origin = math::sub(chest_top, math::scale(chest_orient[1], chest_h));

    // Neck bridges from chest collar up to skull base.
    let neck_orient = orient(Neck);
    let neck_girth = stature_scale * 0.94;
    // Compensate for the neck mesh's authored forward lean (+ALBA_NECK_HEAD_Z in Alba +Z -> -Z).
    let neck_target = math::add(
        head_origin,
        math::scale(neck_orient[2], ALBA_NECK_HEAD_Z * neck_girth),
    );
    let neck_span = math::sub(neck_target, chest_top);
    let neck_len = math::length(neck_span);
    let neck_basis = bridge_basis(neck_span, neck_orient);
    let neck_sy = if neck_len > 1e-4 {
        (neck_len / ALBA_NECK_H).clamp(0.4 * stature_scale, 2.0 * stature_scale)
    } else {
        stature_scale
    };
    push_alba_part(
        output,
        Neck,
        "Neck",
        neck_basis,
        [neck_girth, neck_sy, neck_girth],
        chest_top,
    );

    // Chest
    push_alba_part(
        output,
        UpperChest,
        "Chest",
        chest_orient,
        [chest_sx, chest_sy, chest_sz],
        chest_origin,
    );

    // Abdomen bridges from Pelvis top up to Chest base.
    let waist_orient = orient(UpperWaist);
    let abdomen_span = math::sub(chest_origin, pelvis_top);
    let abdomen_len = math::length(abdomen_span);
    let abdomen_basis = bridge_basis(abdomen_span, waist_orient);
    let abdomen_sy = if abdomen_len > 1e-4 {
        (abdomen_len / ALBA_ABDOMEN_H).max(0.2 * stature_scale)
    } else {
        torso_sy
    };
    push_alba_part(
        output,
        UpperWaist,
        "Abdomen",
        abdomen_basis,
        [abdomen_sx, abdomen_sy, abdomen_sz],
        pelvis_top,
    );

    // Pelvis
    push_alba_part(
        output,
        Hip,
        "Pelvis",
        hip_orient,
        [pelvis_sx, pelvis_sy, pelvis_sz],
        pelvis_origin,
    );

    // 3. Limbs (joint pivots at each bone's head, extending along -Y to the distal joint).
    let push_limb = |output: &mut Vec<RigidPartInstance>,
                     bone: Bone,
                     name: &'static str,
                     ref_len: f32,
                     girth: f32| {
        let s = state(bone);
        let len = s.length.0.max(1e-4);
        push_alba_part(
            output,
            bone,
            name,
            orient(bone),
            [girth, len / ref_len, girth],
            s.head.0,
        );
    };

    let push_foot = |output: &mut Vec<RigidPartInstance>, bone: Bone, name: &'static str| {
        let s = state(bone);
        let o = orient(bone);
        let span_vec = math::sub(s.tail.0, s.head.0);
        let bone_length = s.length.0.max(1e-4);
        let foot_drop = math::dot(span_vec, o[2]).max(0.0);
        let horiz = math::dot(span_vec, math::scale(o[1], -1.0));
        let fit_length = if horiz > 1e-4 { horiz } else { bone_length };
        let sz = fit_length / ALBA_FOOT_BALL_Z;
        let sx = sz;
        let sy = if foot_drop > 1e-4 {
            foot_drop / ALBA_FOOT_SOLE_Y
        } else {
            stature_scale
        };
        // Foot output_orientation has +90° X baked in: +X right, +Y heelward, +Z down.
        // Map Alba (+X left, +Y up, +Z toeward) -> (-o[0], -o[2], -o[1]) (det = +1).
        let basis = [
            math::scale(o[0], -sx),
            math::scale(o[2], -sy),
            math::scale(o[1], -sz),
        ];
        output.push(RigidPartInstance {
            bone,
            mesh_node_name: name,
            model_matrix: math::affine(basis, s.head.0),
            base_rgba: BODY_BASE_RGBA,
            emissive_rgba: BODY_EMISSIVE_RGBA,
            mirrored: false,
        });
    };

    push_limb(output, LeftUpperLeg, "ThighL", ALBA_THIGH, leg_girth);
    push_limb(output, LeftLowerLeg, "ShinL", ALBA_SHIN, leg_girth);
    push_foot(output, LeftFoot, "FootL");
    push_limb(output, RightUpperLeg, "ThighR", ALBA_THIGH, leg_girth);
    push_limb(output, RightLowerLeg, "ShinR", ALBA_SHIN, leg_girth);
    push_foot(output, RightFoot, "FootR");

    push_limb(output, LeftUpperArm, "UpperArmL", ALBA_UPPER_ARM, arm_girth);
    push_limb(output, LeftLowerArm, "ForearmL", ALBA_FOREARM, arm_girth);
    push_limb(output, LeftHand, "HandL", ALBA_HAND_SPAN, hand_girth);
    push_limb(
        output,
        RightUpperArm,
        "UpperArmR",
        ALBA_UPPER_ARM,
        arm_girth,
    );
    push_limb(output, RightLowerArm, "ForearmR", ALBA_FOREARM, arm_girth);
    push_limb(output, RightHand, "HandR", ALBA_HAND_SPAN, hand_girth);
}

fn push_alba_part(
    output: &mut Vec<RigidPartInstance>,
    bone: Bone,
    name: &'static str,
    orient: [Vec3; 3],
    scale: Vec3,
    translation: Vec3,
) {
    // Rotate Alba's +Z-forward / +X-left local frame by 180° around +Y into DangoFBT's
    // -Z-forward / -X-left bone frame (det = +1, preserving CCW triangle winding).
    let basis = [
        math::scale(orient[0], -scale[0]),
        math::scale(orient[1], scale[1]),
        math::scale(orient[2], -scale[2]),
    ];
    output.push(RigidPartInstance {
        bone,
        mesh_node_name: name,
        model_matrix: math::affine(basis, translation),
        base_rgba: BODY_BASE_RGBA,
        emissive_rgba: BODY_EMISSIVE_RGBA,
        mirrored: false,
    });
}

fn bridge_basis(span: Vec3, fallback: [Vec3; 3]) -> [Vec3; 3] {
    let len = math::length(span);
    if len <= 1e-4 {
        return fallback;
    }
    let y = math::scale(span, len.recip());
    let back_proj = math::sub(fallback[2], math::scale(y, math::dot(fallback[2], y)));
    let back_len = math::length(back_proj);
    if back_len > 1e-4 {
        let z = math::scale(back_proj, back_len.recip());
        let x = math::cross(y, z);
        [x, y, z]
    } else {
        let right_proj = math::sub(fallback[0], math::scale(y, math::dot(fallback[0], y)));
        let right_len = math::length(right_proj);
        if right_len > 1e-4 {
            let x = math::scale(right_proj, right_len.recip());
            let z = math::cross(x, y);
            [x, y, z]
        } else {
            fallback
        }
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

const fn color(srgb: [u8; 3], [r, g, b]: [f32; 3]) -> LineColor {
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
const INK: LineColor = color([12, 24, 40], [0.003_677, 0.009_134, 0.021_219]);
const CYAN: LineColor = color([74, 231, 255], [0.068_478, 0.799_103, 1.0]);
const YELLOW: LineColor = color([255, 209, 71], [1.0, 0.637_597, 0.063_01]);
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
            (length > 1e-5).then(|| (s / length, c / length))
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
        assert_eq!(instances.len(), BODY_PART_COUNT);
        assert!(instances.iter().all(|part| !part.mirrored));
        for part in &instances {
            let bone = part.bone;
            assert!(part.model_matrix.iter().flatten().all(|n| n.is_finite()));
            let [x, y, z, _] = part.model_matrix.map(|[x, y, z, _]| [x, y, z]);
            let det = math::dot(x, math::cross(y, z));
            assert!(det > 1e-4, "degenerate or inverted transform for {bone:?}");
            let [nx, ny, nz] = part.normal_matrix();
            assert_near(math::dot(nx, x), 1.0);
            assert_near(math::dot(nx, z), 0.0);
            assert_near(math::dot(ny, y), 1.0);
            assert_near(math::dot(nz, z), 1.0);
        }
        let left = instances
            .iter()
            .find(|part| part.bone == Bone::LeftFoot)
            .unwrap();
        let right = instances
            .iter()
            .find(|part| part.bone == Bone::RightFoot)
            .unwrap();
        assert_eq!(left.mesh_node_name, "FootL");
        assert_eq!(right.mesh_node_name, "FootR");
    }

    #[test]
    fn zero_length_head_scales_by_stature_and_faces_forward() {
        let pose = t_pose();
        let meshes = build_skeleton_instances(&pose, REFERENCE_HEIGHT_M * 2.0);
        let head = &meshes[0];
        let size = 0.84 * 2.0_f32.powf(0.25);
        assert_eq!(head.bone, Bone::Head);
        assert_eq!(pose.bones[Bone::Head.index()].length.0, 0.0);
        // Alba +X (left) maps to world -X and Alba +Z (forward) maps to world -Z.
        assert_near(head.model_matrix[0][0], -size);
        assert_near(head.model_matrix[1][1], size);
        assert_near(head.model_matrix[2][2], -size);
        assert_near(
            head.model_matrix[3][1],
            pose.bones[Bone::Head.index()].head.0[1] - ALBA_HEAD_EYE_Y * size,
        );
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

        let flat_foot = build_skeleton_instances(&flat_pose, REFERENCE_HEIGHT_M)
            .into_iter()
            .find(|part| part.bone == Bone::LeftFoot)
            .unwrap();
        let ankle_foot = build_skeleton_instances(&ankle_pose, REFERENCE_HEIGHT_M)
            .into_iter()
            .find(|part| part.bone == Bone::LeftFoot)
            .unwrap();

        // Foot width (local X -> world -X) and forward length (local Z -> world -Z) must match
        // the horizontal foot span rather than the 17%-longer diagonal.
        assert_near(ankle_foot.model_matrix[0][0], flat_foot.model_matrix[0][0]);
        assert_near(ankle_foot.model_matrix[2][2], flat_foot.model_matrix[2][2]);
        // The sole at local y = -ALBA_FOOT_SOLE_Y touches world y = ankle_y - 0.07.
        let sole = mul_vec4(&ankle_foot.model_matrix, [0.0, -ALBA_FOOT_SOLE_Y, 0.0, 1.0]);
        assert_near(head[1] - sole[1], 0.07);
    }
}
