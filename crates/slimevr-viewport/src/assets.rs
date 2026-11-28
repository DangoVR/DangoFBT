//! CPU-side geometry and paint textures for the skeleton and tracker previews.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;

use gltf::mesh::{Mode, Primitive};
use gltf::texture::{MagFilter, MinFilter, WrappingMode};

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
    model_file!("models/tracker.gltf"),
    model_file!("models/extension.gltf"),
    model_file!("models/butterfly_slime.gltf"),
];

pub(crate) fn imu_index(kind: ImuModelKind) -> usize {
    match kind {
        ImuModelKind::OfficialTracker => 0,
        ImuModelKind::Extension => 1,
        ImuModelKind::Butterfly => 2,
    }
}

#[derive(Debug)]
pub(crate) struct Vertex {
    pub(crate) position: Vec3,
    pub(crate) normal: Vec3,
    pub(crate) uv: [f32; 2],
}

#[derive(Debug)]
pub(crate) struct MeshPrimitive {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) base_rgba: [f32; 4],
    pub(crate) texture: Option<usize>,
    pub(crate) double_sided: bool,
}

#[derive(Debug)]
pub(crate) struct TextureAsset {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    pub(crate) linear_min: bool,
    pub(crate) linear_mag: bool,
    pub(crate) wrap: [WrappingMode; 2],
}

/// Decoded geometry and materials for the headless GPU renderer.
#[derive(Debug)]
pub struct ViewportAssets {
    pub(crate) body: HashMap<String, Vec<MeshPrimitive>>,
    pub(crate) fallback: MeshPrimitive,
    pub(crate) arrow_cone: MeshPrimitive,
    pub(crate) imu: [Vec<MeshPrimitive>; 3],
    pub(crate) textures: Vec<TextureAsset>,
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
    let buffers = document
        .buffers()
        .map(|buffer| {
            let data = match buffer.source() {
                gltf::buffer::Source::Bin => {
                    Cow::Borrowed(blob.as_deref().ok_or("missing GLB binary chunk")?)
                }
                gltf::buffer::Source::Uri(uri) => Cow::Owned(decode_buffer(uri)?),
            };
            if data.len() < buffer.length() {
                return Err("glTF buffer is shorter than byteLength");
            }
            Ok(data)
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| context(error.to_owned()))?;
    let model = Model {
        document,
        buffers,
        first_texture: textures.len(),
    };
    for texture in model.document.textures() {
        textures.push(model.texture(texture).map_err(context)?);
    }
    extract(&model).map_err(context)
}

struct Model<'a> {
    document: gltf::Document,
    buffers: Vec<Cow<'a, [u8]>>,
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
        let reader = primitive.reader(|buffer| self.buffers.get(buffer.index()).map(AsRef::as_ref));
        let positions = reader.read_positions().ok_or("missing POSITION data")?;
        let normals = reader.read_normals().ok_or("missing NORMAL data")?;
        let mut uv = reader.read_tex_coords(uv_set).map(|value| value.into_f32());
        let vertices: Vec<_> = positions
            .zip(normals)
            .map(|(position, normal)| Vertex {
                position,
                normal,
                uv: uv.as_mut().and_then(Iterator::next).unwrap_or_default(),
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
        let bytes = self.buffers[view.buffer().index()]
            .get(view.offset()..view.offset().saturating_add(view.length()))
            .ok_or("PNG buffer view is outside the glTF buffer")?;
        let mut reader = png::Decoder::new(Cursor::new(bytes))
            .read_info()
            .map_err(|error| error.to_string())?;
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

fn decode_buffer(uri: &str) -> Result<Vec<u8>, &'static str> {
    fn digit(byte: u8) -> Result<u8, &'static str> {
        match byte {
            b'A'..=b'Z' => Ok(byte - b'A'),
            b'a'..=b'z' => Ok(byte - b'a' + 26),
            b'0'..=b'9' => Ok(byte - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("invalid base64 digit in glTF buffer"),
        }
    }

    let encoded = uri
        .strip_prefix("data:application/octet-stream;base64,")
        .ok_or("expected an embedded application/octet-stream glTF buffer")?;
    let mut groups = encoded.as_bytes().as_chunks::<4>().0.iter().peekable();
    if !encoded.len().is_multiple_of(4) {
        return Err("invalid base64 length in glTF buffer");
    }
    let mut decoded = Vec::with_capacity(3 * (encoded.len() / 4));
    while let Some(group) = groups.next() {
        let first = digit(group[0])?;
        let second = digit(group[1])?;
        decoded.push((first << 2) | (second >> 4));
        match (group[2], group[3]) {
            (b'=', b'=') if groups.peek().is_none() => {}
            (third, b'=') if groups.peek().is_none() => {
                decoded.push((second << 4) | (digit(third)? >> 2));
            }
            (third, fourth) => {
                let third = digit(third)?;
                decoded.push((second << 4) | (third >> 2));
                decoded.push((third << 6) | digit(fourth)?);
            }
        }
    }
    Ok(decoded)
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
            },
            Vertex {
                position: [0.0, 1.0, 0.0],
                normal: [am.cos() * slope_r, slope_y, am.sin() * slope_r],
                uv: [0.5, 1.0],
            },
            Vertex {
                position: [a1.cos(), 0.0, a1.sin()],
                normal: [a1.cos() * slope_r, slope_y, a1.sin() * slope_r],
                uv: [1.0, 0.0],
            },
        ]);
        indices.extend([base, base + 2, base + 1]);
    }
    let center = vertices.len() as u32;
    vertices.push(Vertex {
        position: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        uv: [0.5, 0.5],
    });
    for i in 0..SEGMENTS {
        let a = std::f32::consts::TAU * (i as f32) / (SEGMENTS as f32);
        vertices.push(Vertex {
            position: [a.cos(), 0.0, a.sin()],
            normal: [0.0, -1.0, 0.0],
            uv: [0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()],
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
    fn body_has_both_painted_sides_for_every_rigid_part() {
        let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let assets = ViewportAssets::load_from_dir(&assets_dir).expect("load application assets");
        for part in build_skeleton_instances(&t_pose(), 1.7) {
            let meshes = &assets.body[part.mesh_node_name];
            assert_eq!(meshes.len(), 2, "{}", part.mesh_node_name);
            assert_eq!(meshes[0].texture, Some(0));
            assert_eq!(meshes[1].texture, Some(1));
            for mesh in meshes {
                bounds(mesh);
            }
        }
        assert_eq!(assets.textures.len(), 2);
        for texture in assets.textures {
            assert_eq!((texture.width, texture.height), (144, 144));
            assert_eq!(texture.rgba.len(), 144 * 144 * 4);
        }
        assert_eq!(bounds(&assets.fallback), [[-0.5; 3], [0.5; 3]]);
    }

    #[test]
    fn bundled_tracker_models_have_scene_space_meshes_and_materials() {
        let assets = ViewportAssets::load_bundled().expect("decode embedded preview assets");
        for kind in [
            ImuModelKind::OfficialTracker,
            ImuModelKind::Extension,
            ImuModelKind::Butterfly,
        ] {
            let meshes = &assets.imu[imu_index(kind)];
            assert_eq!(
                meshes.len(),
                if kind == ImuModelKind::Butterfly {
                    2
                } else {
                    1
                }
            );
            for mesh in meshes {
                let [low, high] = bounds(mesh);
                assert!(
                    low.into_iter().chain(high).all(|value| value.abs() < 0.5),
                    "{kind:?}"
                );
                assert!(mesh.texture.is_none());
                assert_eq!(mesh.base_rgba[3], 1.0);
            }
            assert!(meshes[0].base_rgba[2] > 0.5);
        }
        assert_eq!(
            assets.imu[imu_index(ImuModelKind::Butterfly)][1].base_rgba,
            [0.0, 0.0, 0.0, 1.0]
        );
    }

    #[test]
    fn decodes_each_base64_tail() {
        let prefix = "data:application/octet-stream;base64,";
        for (encoded, expected) in [
            ("/w==", &[255][..]),
            ("/wE=", &[255, 1]),
            ("/wEC", &[255, 1, 2]),
        ] {
            assert_eq!(
                decode_buffer(&format!("{prefix}{encoded}")),
                Ok(expected.to_vec())
            );
        }
        for encoded in ["/w=", "/w==AAAA", "/w=E", "?w=="] {
            assert!(decode_buffer(&format!("{prefix}{encoded}")).is_err());
        }
    }
}
