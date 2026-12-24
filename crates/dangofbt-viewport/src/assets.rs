//! CPU-side geometry and paint textures for the skeleton and tracker previews.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;

use gltf::mesh::{Mode, Primitive};
pub use gltf::texture::WrappingMode as Wrap;
use gltf::texture::{MagFilter, MinFilter};

use crate::ImuModelKind;
use crate::math::{self, Mat4, Vec3};
use crate::skeleton_scene::BODY_MODEL_PATH;

struct ModelFile {
    path: &'static str,
    bundled: &'static [u8],
}

macro_rules! model_file {
    ($path:literal) => {
        ModelFile {
            path: $path,
            bundled: include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/", $path)),
        }
    };
}

const BODY_FILE: ModelFile = ModelFile {
    path: BODY_MODEL_PATH,
    ..model_file!("models/skeleton/body.glb")
};
const IMU_FILES: [ModelFile; 3] = [
    model_file!("models/wifi_tracker.glb"),
    model_file!("models/virtual_tracker.glb"),
    model_file!("models/hid_tracker.glb"),
];

pub(crate) fn imu_index(kind: ImuModelKind) -> usize {
    match kind {
        ImuModelKind::Wifi => 0,
        ImuModelKind::Generic => 1,
        ImuModelKind::Hid => 2,
    }
}

#[derive(Debug)]
pub(crate) struct Vertex {
    pub(crate) position: Vec3,
    pub(crate) normal: Vec3,
    pub(crate) uv: [f32; 2],
    pub(crate) color: [f32; 3],
}

#[derive(Debug)]
pub(crate) struct MeshPrimitive {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) base_rgba: [f32; 4],
    pub(crate) texture: Option<usize>,
    pub(crate) double_sided: bool,
    pub(crate) accented: bool,
}

#[derive(Debug)]
pub struct TextureAsset {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub linear_min: bool,
    pub linear_mag: bool,
    pub wrap: [Wrap; 2],
}

/// Decoded geometry and materials for the viewport renderers.
#[derive(Debug)]
pub struct ViewportAssets {
    pub(crate) body: HashMap<String, Vec<MeshPrimitive>>,
    pub(crate) fallback: MeshPrimitive,
    pub(crate) arrow_cone: MeshPrimitive,
    pub(crate) imu: [Vec<MeshPrimitive>; 3],
    pub textures: Vec<TextureAsset>,
}

impl ViewportAssets {
    /// Loads the viewport models from the `models/` subdirectory of an application asset root.
    ///
    /// # Errors
    /// Returns the model path and cause when a file cannot be read or decoded.
    pub fn load_from_dir(assets_root: &Path) -> Result<Self, String> {
        Self::load(|file| {
            fs::read(assets_root.join(file.path))
                .map(Cow::Owned)
                .map_err(|error| error.to_string())
        })
    }

    /// Loads the original application models embedded in the native binary.
    ///
    /// # Errors
    /// Returns the path and cause when an embedded model cannot be decoded.
    pub fn load_bundled() -> Result<Self, String> {
        Self::load(|file| Ok(Cow::Borrowed(file.bundled)))
    }

    fn load(
        mut read: impl FnMut(&ModelFile) -> Result<Cow<'static, [u8]>, String>,
    ) -> Result<Self, String> {
        let mut textures = Vec::new();
        let body = load_model(&BODY_FILE, &mut read, &mut textures, |model| {
            let mut body = HashMap::new();
            for node in model.document.nodes() {
                if let (Some(name), Some(mesh)) = (node.name(), node.mesh()) {
                    // RigidPartInstance supplies the live transform in place of the authored pose.
                    let parts = mesh
                        .primitives()
                        .map(|primitive| model.primitive(primitive))
                        .collect::<Result<Vec<_>, _>>()?;
                    body.insert(name.to_owned(), parts);
                }
            }
            Ok(body)
        })?;
        let mut imu = std::array::from_fn(|_| Vec::new());
        for (file, target) in IMU_FILES.iter().zip(&mut imu) {
            *target = load_model(file, &mut read, &mut textures, |model| model.scene_meshes())?;
        }
        Ok(Self {
            body,
            fallback: unit_box(),
            arrow_cone: unit_cone(),
            imu,
            textures,
        })
    }
}

fn load_model<T>(
    file: &ModelFile,
    read: &mut impl FnMut(&ModelFile) -> Result<Cow<'static, [u8]>, String>,
    textures: &mut Vec<TextureAsset>,
    extract: impl FnOnce(&Model<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let context = |error| format!("{}: {error}", file.path);
    let bytes = read(file).map_err(context)?;
    let gltf::Gltf { document, blob } =
        gltf::Gltf::from_slice(&bytes).map_err(|error| context(error.to_string()))?;
    let data = blob
        .as_deref()
        .ok_or_else(|| context("missing GLB binary chunk".into()))?;
    for buffer in document.buffers() {
        if !matches!(buffer.source(), gltf::buffer::Source::Bin) || data.len() < buffer.length() {
            return Err(context("missing or incomplete embedded GLB buffer".into()));
        }
    }
    let model = Model {
        document,
        data,
        first_texture: textures.len(),
    };
    for texture in model.document.textures() {
        textures.push(model.texture(texture).map_err(context)?);
    }
    extract(&model).map_err(context)
}

struct Model<'a> {
    document: gltf::Document,
    data: &'a [u8],
    first_texture: usize,
}

impl Model<'_> {
    fn primitive(&self, primitive: Primitive<'_>) -> Result<MeshPrimitive, String> {
        if primitive.mode() != Mode::Triangles {
            return Err("viewport meshes must contain triangles".into());
        }
        let material = primitive.material();
        let pbr = material.pbr_metallic_roughness();
        let texture = pbr.base_color_texture();
        let uv_set = texture.as_ref().map_or(0, gltf::texture::Info::tex_coord);
        let reader = primitive.reader(|_| Some(self.data));
        let positions = reader.read_positions().ok_or("missing POSITION data")?;
        let normals = reader.read_normals().ok_or("missing NORMAL data")?;
        let mut uv = reader.read_tex_coords(uv_set).map(|value| value.into_f32());
        let mut colors = reader.read_colors(0).map(|value| value.into_rgb_f32());
        let vertices: Vec<_> = positions
            .zip(normals)
            .map(|(position, normal)| Vertex {
                position,
                normal,
                uv: uv.as_mut().and_then(Iterator::next).unwrap_or_default(),
                color: colors.as_mut().and_then(Iterator::next).unwrap_or([1.0; 3]),
            })
            .collect();
        let indices: Vec<_> = reader.read_indices().map_or_else(
            || (0..vertices.len() as u32).collect(),
            |indices| indices.into_u32().collect(),
        );
        if vertices.is_empty() || indices.is_empty() || !indices.len().is_multiple_of(3) {
            return Err("viewport mesh has no complete triangles".into());
        }
        if indices
            .iter()
            .any(|&index| index as usize >= vertices.len())
        {
            return Err("triangle index is outside the mesh".into());
        }
        Ok(MeshPrimitive {
            vertices,
            indices,
            base_rgba: pbr.base_color_factor(),
            texture: texture.map(|info| self.first_texture + info.texture().index()),
            double_sided: material.double_sided(),
            accented: material.name() == Some("Lacquer"),
        })
    }

    fn scene_meshes(&self) -> Result<Vec<MeshPrimitive>, String> {
        let scene = self
            .document
            .default_scene()
            .or_else(|| self.document.scenes().next())
            .ok_or("missing tracker model scene")?;
        let identity = math::affine(
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        let mut meshes = Vec::new();
        for node in scene.nodes() {
            self.append_node(node, &identity, &mut meshes)?;
        }
        if meshes.is_empty() {
            return Err("tracker model scene has no meshes".into());
        }
        Ok(meshes)
    }

    fn append_node(
        &self,
        node: gltf::Node<'_>,
        parent_matrix: &Mat4,
        meshes: &mut Vec<MeshPrimitive>,
    ) -> Result<(), String> {
        let matrix = node
            .transform()
            .matrix()
            .map(|col| math::mul_vec4(parent_matrix, col));
        if let Some(mesh) = node.mesh() {
            let [x, y, z, _] = matrix.map(|[x, y, z, _]| [x, y, z]);
            let perpendicular = math::cross(y, z);
            let det = math::dot(x, perpendicular);
            if !det.is_finite() || det == 0.0 {
                return Err("singular tracker node transform".into());
            }
            let normals = [perpendicular, math::cross(z, x), math::cross(x, y)]
                .map(|col| math::scale(col, det.recip()));
            for primitive in mesh.primitives() {
                let mut primitive = self.primitive(primitive)?;
                for vertex in &mut primitive.vertices {
                    let [x, y, z] = vertex.position;
                    let [x, y, z, _] = math::mul_vec4(&matrix, [x, y, z, 1.0]);
                    vertex.position = [x, y, z];
                    vertex.normal = math::unit(math::transform_direction(normals, vertex.normal));
                }
                if det < 0.0 {
                    for triangle in primitive.indices.as_chunks_mut::<3>().0 {
                        triangle.swap(1, 2);
                    }
                }
                meshes.push(primitive);
            }
        }
        for child in node.children() {
            self.append_node(child, &matrix, meshes)?;
        }
        Ok(())
    }

    fn texture(&self, texture: gltf::Texture<'_>) -> Result<TextureAsset, String> {
        let gltf::image::Source::View {
            view,
            mime_type: "image/png",
        } = texture.source().source()
        else {
            return Err("viewport textures must be embedded PNG images".into());
        };
        let bytes = self
            .data
            .get(view.offset()..view.offset().saturating_add(view.length()))
            .ok_or("PNG buffer view is outside the glTF buffer")?;
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::ALPHA);
        let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
        let mut rgba = vec![0; reader.output_buffer_size().ok_or("PNG is too large")?];
        let frame = reader
            .next_frame(&mut rgba)
            .map_err(|error| error.to_string())?;
        if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
            return Err("viewport textures must contain RGBA8 pixels".into());
        }
        rgba.truncate(frame.buffer_size());
        let sampler = texture.sampler();
        Ok(TextureAsset {
            width: frame.width,
            height: frame.height,
            rgba,
            linear_min: !matches!(
                sampler.min_filter(),
                Some(
                    MinFilter::Nearest
                        | MinFilter::NearestMipmapNearest
                        | MinFilter::NearestMipmapLinear
                )
            ),
            linear_mag: sampler.mag_filter() != Some(MagFilter::Nearest),
            wrap: [sampler.wrap_s(), sampler.wrap_t()],
        })
    }
}

fn unit_cone() -> MeshPrimitive {
    const SEGMENTS: usize = 16;
    let mut vertices = Vec::with_capacity(SEGMENTS * 3 + SEGMENTS + 1);
    let mut indices = Vec::with_capacity(SEGMENTS * 6);
    let slope_y = 0.5_f32;
    let slope_r = (1.0 - slope_y * slope_y).sqrt();
    for i in 0..SEGMENTS {
        let a0 = std::f32::consts::TAU * (i as f32) / (SEGMENTS as f32);
        let a1 = std::f32::consts::TAU * ((i + 1) as f32) / (SEGMENTS as f32);
        let am = 0.5 * (a0 + a1);
        let base = vertices.len() as u32;
        vertices.extend([
            Vertex {
                position: [a0.cos(), 0.0, a0.sin()],
                normal: [a0.cos() * slope_r, slope_y, a0.sin() * slope_r],
                uv: [0.0, 0.0],
                color: [1.0; 3],
            },
            Vertex {
                position: [0.0, 1.0, 0.0],
                normal: [am.cos() * slope_r, slope_y, am.sin() * slope_r],
                uv: [0.5, 1.0],
                color: [1.0; 3],
            },
            Vertex {
                position: [a1.cos(), 0.0, a1.sin()],
                normal: [a1.cos() * slope_r, slope_y, a1.sin() * slope_r],
                uv: [1.0, 0.0],
                color: [1.0; 3],
            },
        ]);
        indices.extend([base, base + 2, base + 1]);
    }
    let center = vertices.len() as u32;
    vertices.push(Vertex {
        position: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        uv: [0.5, 0.5],
        color: [1.0; 3],
    });
    for i in 0..SEGMENTS {
        let a = std::f32::consts::TAU * (i as f32) / (SEGMENTS as f32);
        vertices.push(Vertex {
            position: [a.cos(), 0.0, a.sin()],
            normal: [0.0, -1.0, 0.0],
            uv: [0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()],
            color: [1.0; 3],
        });
    }
    for i in 0..SEGMENTS {
        let cur = center + 1 + i as u32;
        let next = center + 1 + ((i + 1) % SEGMENTS) as u32;
        indices.extend([center, cur, next]);
    }
    MeshPrimitive {
        vertices,
        indices,
        base_rgba: [1.0; 4],
        texture: None,
        double_sided: false,
        accented: false,
    }
}

fn unit_box() -> MeshPrimitive {
    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (axis, sign) in (0..3).flat_map(|axis| [(axis, 1.0), (axis, -1.0)]) {
        let start = vertices.len() as u32;
        let mut normal = [0.0; 3];
        normal[axis] = sign;
        for [u, v] in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
            let mut position = [0.0; 3];
            position[axis] = 0.5 * sign;
            position[(axis + 1) % 3] = (u - 0.5) * sign;
            position[(axis + 2) % 3] = v - 0.5;
            vertices.push(Vertex {
                position,
                normal,
                uv: [u, v],
                color: [1.0; 3],
            });
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|index| start + index));
    }
    MeshPrimitive {
        vertices,
        indices,
        base_rgba: [1.0; 4],
        texture: None,
        double_sided: false,
        accented: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skeleton_scene::build_skeleton_instances;
    use crate::test_pose::t_pose;

    fn bounds(mesh: &MeshPrimitive) -> [Vec3; 2] {
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        let mut bounds = [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]];
        for vertex in &mesh.vertices {
            assert!(
                vertex
                    .position
                    .iter()
                    .chain(&vertex.normal)
                    .chain(&vertex.uv)
                    .chain(&vertex.color)
                    .all(|x| x.is_finite())
            );
            for (axis, x) in vertex.position.into_iter().enumerate() {
                bounds[0][axis] = bounds[0][axis].min(x);
                bounds[1][axis] = bounds[1][axis].max(x);
            }
        }
        assert!((0..3).all(|axis| bounds[0][axis] < bounds[1][axis]));
        bounds
    }

    #[test]
    fn body_provides_shaded_primitives_for_every_rigid_part() {
        let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let assets = ViewportAssets::load_from_dir(&assets_dir).expect("load application assets");
        let parts = build_skeleton_instances(&t_pose(), 1.7);
        assert_eq!(parts.len(), assets.body.len());
        let mut saw_ao_variation = false;
        let mut accented_count = 0usize;
        for part in parts {
            let meshes = &assets.body[part.mesh_node_name];
            assert!(!meshes.is_empty(), "{}", part.mesh_node_name);
            for mesh in meshes {
                bounds(mesh);
                if mesh.accented {
                    accented_count += 1;
                }
                if mesh
                    .vertices
                    .iter()
                    .any(|v| v.color[0] < 0.9 && v.color[0] > 0.0)
                {
                    saw_ao_variation = true;
                }
            }
        }
        assert!(saw_ao_variation, "expected baked vertex AO in body.glb");
        assert!(accented_count >= 10, "expected accented Lacquer joints");
        assert_eq!(bounds(&assets.fallback), [[-0.5; 3], [0.5; 3]]);
    }

    #[test]
    fn bundled_tracker_models_have_scene_space_meshes_and_materials() {
        let assets = ViewportAssets::load_bundled().expect("decode embedded preview assets");
        for kind in [ImuModelKind::Wifi, ImuModelKind::Generic, ImuModelKind::Hid] {
            let [mesh] = assets.imu[imu_index(kind)].as_slice() else {
                panic!("expected one shell for {kind:?}");
            };
            let [width, height, depth] = crate::case_size_m(kind);
            let half = [width, height, depth].map(|x| x * 0.5);
            let [low, high] = bounds(mesh);
            for i in 0..3 {
                math::assert_near(low[i], -half[i]);
                math::assert_near(high[i], half[i]);
            }
            let texture = &assets.textures[mesh.texture.expect("shell texture")];
            let pixel = |u: f32, v: f32| {
                let x = (u * texture.width as f32) as usize;
                let y = (v * texture.height as f32) as usize;
                let start = 4 * (y * texture.width as usize + x);
                &texture.rgba[start..start + 4]
            };
            let [r, g, b] = crate::case_face_srgb(kind);
            assert_eq!(pixel(0.15, 0.25), [r, g, b, 255]);
            let mut bottom = 0.0_f32;
            for vertex in &mesh.vertices {
                let [u, v] = vertex.uv;
                if vertex.normal[2] == 1.0 {
                    let [x, y, _] = vertex.position;
                    math::assert_near(x, (u - 0.375) * width / 0.72);
                    math::assert_near(y, (0.5 - v) * height / 0.96);
                    bottom = bottom.max(v);
                } else if vertex.normal[2] == -1.0 && vertex.position[2] == low[2] {
                    assert!(u > 244.0 / 256.0 && v < 0.25);
                    assert_eq!(pixel(u, v), [78, 83, 89, 255]);
                }
            }
            let light_v = 0.5 + 0.96 * (0.5 - 0.0045 / height);
            assert!(bottom > light_v);
            assert_eq!(pixel(0.375, light_v), [64, 224, 208, 255]);
            let symbol = match kind {
                ImuModelKind::Wifi => [244, 246, 248, 255],
                ImuModelKind::Generic => [r, g, b, 255],
                ImuModelKind::Hid => [99, 104, 109, 255],
            };
            assert_eq!(pixel(0.375, 0.5 + 0.96 * 0.0045 / height), symbol);
        }
    }
}
