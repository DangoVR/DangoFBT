//! Packed vertex data, instance streams and draw order shared by viewport backends.

use std::collections::HashMap;
use std::ops::Range;

use dangofbt_domain::BONE_COUNT;

use crate::assets::{MeshPrimitive, ViewportAssets, imu_index};
use crate::camera::OrbitCamera;
use crate::frame::ViewportTargetSpec;
use crate::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_shaft_lines_into, imu_view_projection_matrix,
};
use crate::math::{self, Mat4, Vec3};
use crate::skeleton_scene::{
    GAME_STROKES, GameOverlay, LineColor, LineSegmentVertex, MAX_MOUNT_PRIMITIVES, MountPrimitive,
    RigidPartInstance, build_skeleton_instances_into, build_skeleton_lines_into, draw_mounts,
};
use crate::{ImuModelKind, SkeletonStyle, StagedSkeletonPose};

pub const MESH_VERTEX_BYTES: usize = 44;
pub const MESH_INSTANCE_BYTES: usize = 132;
pub const LINE_INSTANCE_BYTES: usize = 60;
pub const LINE_BUFFER_BYTES: usize =
    LINE_INSTANCE_BYTES * (BONE_COUNT * (1 + MAX_MOUNT_PRIMITIVES) + GAME_STROKES);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winding {
    Ccw,
    Cw,
    DoubleSided,
}

#[derive(Debug)]
pub struct Primitive {
    pub indices: Range<u32>,
    base_rgba: [f32; 4],
    /// Zero selects white. Other values are one-based texture indices.
    pub material: usize,
    double_sided: bool,
    accented: bool,
}

#[derive(Debug)]
pub struct Draw {
    pub primitive: usize,
    pub instance: u32,
    pub winding: Winding,
}

#[derive(Debug)]
pub struct Geometry {
    pub mesh_slots: usize,
    pub primitives: Vec<Primitive>,
    body: HashMap<String, Range<usize>>,
    imu: [Range<usize>; 3],
    fallback: Range<usize>,
    arrow_cone: Range<usize>,
}

impl Geometry {
    /// Returns draw metadata followed by vertex and little-endian u32 index buffers.
    #[must_use]
    pub fn pack(assets: &ViewportAssets) -> (Self, Vec<u8>, Vec<u8>) {
        let mut vertex_bytes = Vec::new();
        let mut index_bytes = Vec::new();
        let mut primitives = Vec::new();
        let mut append = |meshes: &[MeshPrimitive]| {
            let start = primitives.len();
            for mesh in meshes {
                let base_vertex = (vertex_bytes.len() / MESH_VERTEX_BYTES) as u32;
                let first_index = (index_bytes.len() / size_of::<u32>()) as u32;
                for vertex in &mesh.vertices {
                    append_floats(&mut vertex_bytes, vertex.position);
                    append_floats(&mut vertex_bytes, vertex.normal);
                    append_floats(&mut vertex_bytes, vertex.uv);
                    append_floats(&mut vertex_bytes, vertex.color);
                }
                for &index in &mesh.indices {
                    index_bytes.extend((base_vertex + index).to_le_bytes());
                }
                primitives.push(Primitive {
                    indices: first_index..(first_index + mesh.indices.len() as u32),
                    base_rgba: mesh.base_rgba,
                    material: mesh.texture.map_or(0, |index| index + 1),
                    double_sided: mesh.double_sided,
                    accented: mesh.accented,
                });
            }
            start..primitives.len()
        };
        let fallback = append(std::slice::from_ref(&assets.fallback));
        let arrow_cone = append(std::slice::from_ref(&assets.arrow_cone));
        let body = assets
            .body
            .iter()
            .map(|(key, meshes)| (key.clone(), append(meshes)))
            .collect();
        let imu = std::array::from_fn(|index| append(&assets.imu[index]));
        let body_slots = assets.body.values().map(Vec::len).max().unwrap_or(1).max(1);
        let tracker_slots = assets.imu.iter().map(Vec::len).max().unwrap_or_default();
        let geometry = Self {
            mesh_slots: BONE_COUNT * (body_slots + tracker_slots),
            primitives,
            body,
            imu,
            fallback,
            arrow_cone,
        };
        (geometry, vertex_bytes, index_bytes)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Floor {
    None,
    Radial([f32; 2]),
    Imu,
}

#[must_use]
pub fn camera_uniform(projection: Mat4, spec: ViewportTargetSpec, floor: Floor) -> [f32; 20] {
    let scale = if spec.scale_factor.is_finite() && spec.scale_factor > 0.0 {
        spec.scale_factor
    } else {
        1.0
    };
    let line_half_width = match floor {
        Floor::None => 0.0,
        Floor::Radial(_) => 2.0,
        Floor::Imu => 0.75,
    };
    let mut uniform = [0.0; 20];
    uniform[..16].copy_from_slice(projection.as_flattened());
    uniform[16..].copy_from_slice(&[
        spec.width as f32,
        spec.height as f32,
        scale,
        line_half_width,
    ]);
    uniform
}

#[must_use]
pub fn imu_floor_bytes() -> Vec<u8> {
    let mut lines = Vec::with_capacity(2 * BONE_COUNT);
    build_imu_grid_into(&mut lines);
    let mut line_bytes = Vec::with_capacity(LINE_INSTANCE_BYTES * lines.len() / 2);
    pack_lines(&mut line_bytes, &lines);
    line_bytes
}

#[derive(Debug)]
pub struct SceneBuffers {
    pub draws: Vec<Draw>,
    pub mesh_bytes: Vec<u8>,
    pub line_bytes: Vec<u8>,
    /// Draw index where the depth range narrows to keep mounts visible through the body.
    pub first_mount: Option<usize>,
    joint_accent: [f32; 3],
    parts: Vec<RigidPartInstance>,
    lines: Vec<LineSegmentVertex>,
}

impl Default for SceneBuffers {
    fn default() -> Self {
        Self {
            draws: Vec::new(),
            mesh_bytes: Vec::new(),
            line_bytes: Vec::new(),
            first_mount: None,
            joint_accent: crate::srgb_to_linear_rgb(crate::DEFAULT_JOINT_ACCENT_SRGB),
            parts: Vec::new(),
            lines: Vec::new(),
        }
    }
}

impl SceneBuffers {
    #[must_use]
    pub fn new(geometry: &Geometry) -> Self {
        Self {
            parts: Vec::with_capacity(BONE_COUNT),
            lines: Vec::with_capacity(2 * BONE_COUNT),
            mesh_bytes: Vec::with_capacity(geometry.mesh_slots * MESH_INSTANCE_BYTES),
            line_bytes: Vec::with_capacity(LINE_BUFFER_BYTES),
            draws: Vec::with_capacity(geometry.mesh_slots),
            first_mount: None,
            joint_accent: crate::srgb_to_linear_rgb(crate::DEFAULT_JOINT_ACCENT_SRGB),
        }
    }

    /// Sets the linear RGB color applied to accented joint primitives in `skeleton()`.
    pub fn set_joint_accent(&mut self, linear_rgb: [f32; 3]) {
        self.joint_accent = linear_rgb;
    }

    fn clear(&mut self) {
        self.mesh_bytes.clear();
        self.line_bytes.clear();
        self.draws.clear();
        self.first_mount = None;
    }

    pub fn skeleton(
        &mut self,
        geometry: &Geometry,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        eye: Vec3,
    ) {
        self.clear();
        match style {
            SkeletonStyle::RigidMesh => {
                build_skeleton_instances_into(pose, user_height_m, &mut self.parts);
                for part in &self.parts {
                    let primitives = geometry
                        .body
                        .get(part.mesh_node_name)
                        .unwrap_or(&geometry.fallback);
                    append_meshes(
                        geometry,
                        primitives.clone(),
                        &mut self.draws,
                        &mut self.mesh_bytes,
                        MeshPlacement {
                            model: &part.model_matrix,
                            normals: &part.normal_matrix(),
                            tint: part.base_rgba,
                            emissive: part.emissive_rgba,
                            accent: Some(self.joint_accent),
                            winding: if part.mirrored {
                                Winding::Cw
                            } else {
                                Winding::Ccw
                            },
                        },
                    );
                }
            }
            SkeletonStyle::LineSegments => {
                build_skeleton_lines_into(pose, &mut self.lines);
                pack_lines(&mut self.line_bytes, &self.lines);
            }
        }
        self.first_mount = Some(self.draws.len());
        draw_mounts(pose, user_height_m, eye, |primitive| match primitive {
            MountPrimitive::Case(kind, matrix) => self.append_tracker(geometry, kind, &matrix),
            MountPrimitive::Stroke(points, radius, color) => self.stroke(points, radius, color),
        });
    }

    pub fn game_overlay(
        &mut self,
        overlay: GameOverlay,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
    ) {
        overlay.strokes(camera, target, |points, radius, color| {
            self.stroke(points, radius, color);
        });
    }

    fn stroke(&mut self, [start, end]: [Vec3; 2], radius: f32, color: LineColor) {
        append_floats(&mut self.line_bytes, start);
        append_floats(&mut self.line_bytes, end);
        append_floats(&mut self.line_bytes, color.linear);
        append_floats(&mut self.line_bytes, color.linear);
        append_floats(&mut self.line_bytes, [radius]);
    }

    fn append_tracker(&mut self, geometry: &Geometry, model: ImuModelKind, matrix: &Mat4) {
        let [x, y, z, _] = matrix.map(|[x, y, z, _]| [x, y, z]);
        let inv_scale_sq = math::dot(x, x).recip();
        let normals = [x, y, z].map(|col| math::scale(col, inv_scale_sq));
        append_meshes(
            geometry,
            geometry.imu[imu_index(model)].clone(),
            &mut self.draws,
            &mut self.mesh_bytes,
            MeshPlacement {
                model: matrix,
                normals: &normals,
                tint: [1.0; 4],
                emissive: [0.0; 4],
                accent: None,
                winding: Winding::Ccw,
            },
        );
    }

    pub fn imu(
        &mut self,
        geometry: &Geometry,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
    ) -> Mat4 {
        self.clear();
        let telemetry = ImuTelemetryView {
            model_kind: model,
            ..*telemetry
        };
        let matrix = telemetry.model_instance().model_matrix;
        self.append_tracker(geometry, model, &matrix);
        for arrow in [
            telemetry.acceleration_arrow(),
            telemetry.magnetometer_arrow(),
        ]
        .into_iter()
        .flatten()
        {
            if let Some((cone_model, cone_normals)) = arrow.cone_transform() {
                append_meshes(
                    geometry,
                    geometry.arrow_cone.clone(),
                    &mut self.draws,
                    &mut self.mesh_bytes,
                    MeshPlacement {
                        model: &cone_model,
                        normals: &cone_normals,
                        tint: arrow.color,
                        emissive: [arrow.color[0], arrow.color[1], arrow.color[2], 0.55],
                        accent: None,
                        winding: Winding::Ccw,
                    },
                );
            }
        }
        build_imu_shaft_lines_into(&telemetry, &mut self.lines);
        pack_lines(&mut self.line_bytes, &self.lines);
        let aspect = target.width as f32 / target.height as f32;
        let mut lens = camera.projection_matrix(aspect);
        let imu_lens = imu_view_projection_matrix(aspect);
        lens[0][0] = imu_lens[0][0];
        lens[1][1] = imu_lens[1][1];
        math::view_projection(&lens, camera.view_matrix())
    }
}

fn append_floats<const N: usize>(bytes: &mut Vec<u8>, values: [f32; N]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn pack_lines(bytes: &mut Vec<u8>, lines: &[LineSegmentVertex]) {
    for [start, end] in lines.as_chunks::<2>().0 {
        append_floats(bytes, start.position);
        append_floats(bytes, end.position);
        append_floats(bytes, start.color);
        append_floats(bytes, end.color);
        append_floats(bytes, [0.0]);
    }
}

struct MeshPlacement<'a> {
    model: &'a Mat4,
    normals: &'a [Vec3; 3],
    tint: [f32; 4],
    emissive: [f32; 4],
    accent: Option<[f32; 3]>,
    winding: Winding,
}

fn append_meshes(
    geometry: &Geometry,
    primitives: Range<usize>,
    draws: &mut Vec<Draw>,
    bytes: &mut Vec<u8>,
    placement: MeshPlacement<'_>,
) {
    let mut last_instance = None;
    for index in primitives {
        let primitive = &geometry.primitives[index];
        let base_rgba = match placement.accent {
            Some([r, g, b]) if primitive.accented => [r, g, b, primitive.base_rgba[3]],
            _ => primitive.base_rgba,
        };
        // Primitives sharing one transform and resolved material color reuse an instance slot.
        let instance = match last_instance {
            Some((color, instance)) if color == base_rgba => instance,
            _ => {
                let instance = (bytes.len() / MESH_INSTANCE_BYTES) as u32;
                for &column in placement.model {
                    append_floats(bytes, column);
                }
                for &column in placement.normals {
                    append_floats(bytes, column);
                }
                append_floats(
                    bytes,
                    std::array::from_fn::<_, 4, _>(|i| base_rgba[i] * placement.tint[i]),
                );
                append_floats(
                    bytes,
                    [
                        base_rgba[0] * placement.emissive[0],
                        base_rgba[1] * placement.emissive[1],
                        base_rgba[2] * placement.emissive[2],
                        placement.emissive[3],
                    ],
                );
                last_instance = Some((base_rgba, instance));
                instance
            }
        };
        draws.push(Draw {
            primitive: index,
            instance,
            winding: if primitive.double_sided {
                Winding::DoubleSided
            } else {
                placement.winding
            },
        });
    }
}
