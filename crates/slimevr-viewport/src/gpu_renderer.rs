//! Headless WebGPU rendering and tightly packed RGBA readback for native presenters.

use std::collections::HashMap;
use std::ops::Range;
use std::pin::pin;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

use slimevr_domain::BONE_COUNT;
use wgpu::util::{DeviceExt, StagingBelt};

use crate::assets::{MeshPrimitive, TextureAsset, ViewportAssets, imu_index};
use crate::camera::OrbitCamera;
use crate::frame::{RgbaFrame, ViewportTargetSpec};
use crate::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_shaft_lines_into, imu_view_projection_matrix,
};
use crate::math::{self, Mat4, Vec3};
use crate::shaders::{LINE_SEGMENT_WGSL, RADIAL_GRID_WGSL, RIGID_MESH_WGSL};
use crate::skeleton_scene::{
    LineSegmentVertex, RigidPartInstance, build_skeleton_instances_into, build_skeleton_lines_into,
};
use crate::{ImuModelKind, SkeletonStyle, StagedSkeletonPose};

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const CAMERA_BYTES: usize = 80;
const GRID_BYTES: usize = 8;
const MESH_VERTEX_BYTES: usize = 32;
const MESH_INSTANCE_BYTES: usize = 132;
const LINE_INSTANCE_BYTES: usize = 56;
const MESH_VERTEX_ATTRS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
const MESH_INSTANCE_ATTRS: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4,
    7 => Float32x3, 8 => Float32x3, 9 => Float32x3, 10 => Float32x4, 11 => Float32x4
];
const LINE_INSTANCE_ATTRS: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Winding {
    Ccw,
    Cw,
    DoubleSided,
}

#[derive(Debug)]
struct Primitive {
    indices: Range<u32>,
    base_rgba: [f32; 4],
    material: usize,
    double_sided: bool,
}

#[derive(Debug)]
struct Draw {
    primitive: usize,
    instance: u32,
    winding: Winding,
}

#[derive(Debug)]
struct Geometry {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    primitives: Vec<Primitive>,
    body: HashMap<String, Range<usize>>,
    imu: [Range<usize>; 3],
    fallback: Range<usize>,
    arrow_cone: Range<usize>,
}

impl Geometry {
    fn upload(device: &wgpu::Device, assets: &ViewportAssets) -> Self {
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
                }
                for &index in &mesh.indices {
                    index_bytes.extend((base_vertex + index).to_le_bytes());
                }
                primitives.push(Primitive {
                    indices: first_index..(first_index + mesh.indices.len() as u32),
                    base_rgba: mesh.base_rgba,
                    material: mesh.texture.map_or(0, |index| index + 1),
                    double_sided: mesh.double_sided,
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
        Self {
            vertices: buffer_with_data(
                device,
                "viewport vertices",
                wgpu::BufferUsages::VERTEX,
                &vertex_bytes,
            ),
            indices: buffer_with_data(
                device,
                "viewport indices",
                wgpu::BufferUsages::INDEX,
                &index_bytes,
            ),
            primitives,
            body,
            imu,
            fallback,
            arrow_cone,
        }
    }
}

#[derive(Debug)]
struct Pipelines {
    mesh: [wgpu::RenderPipeline; 3],
    line: wgpu::RenderPipeline,
    grid: wgpu::RenderPipeline,
}

#[derive(Debug)]
struct RenderTarget {
    size: wgpu::Extent3d,
    sample_count: u32,
    msaa_color_view: Option<wgpu::TextureView>,
    color: wgpu::Texture,
    color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    padded_row: u32,
    readback: wgpu::Buffer,
}

impl RenderTarget {
    fn new(device: &wgpu::Device, size: wgpu::Extent3d, sample_count: u32) -> Result<Self, String> {
        let limits = device.limits();
        if size.width > limits.max_texture_dimension_2d
            || size.height > limits.max_texture_dimension_2d
        {
            return Err("viewport size exceeds GPU texture limits".into());
        }
        let padded_row = (size.width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer_bytes = u64::from(padded_row) * u64::from(size.height);
        if buffer_bytes > limits.max_buffer_size {
            return Err("viewport size exceeds GPU readback buffer limits".into());
        }
        let color = texture(
            device,
            "viewport color",
            size,
            1,
            COLOR_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let color_view = color.create_view(&Default::default());
        let msaa_color_view = (sample_count > 1).then(|| {
            texture(
                device,
                "viewport msaa color",
                size,
                sample_count,
                COLOR_FORMAT,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            )
            .create_view(&Default::default())
        });
        let depth_view = texture(
            device,
            "viewport depth",
            size,
            sample_count,
            DEPTH_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        )
        .create_view(&Default::default());
        let readback = buffer(
            device,
            "viewport readback",
            buffer_bytes,
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
        Ok(Self {
            size,
            sample_count,
            msaa_color_view,
            color,
            color_view,
            depth_view,
            padded_row,
            readback,
        })
    }
}

/// Process-shared GPU device, pipelines, and static mesh/texture assets.
///
/// Initializing adapters, shader modules, and glTF uploads once eliminates UI stutter
/// when mounting or toggling native 3D viewport instances.
#[derive(Debug)]
struct SharedGpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: String,
    sample_count: u32,
    pipelines: Pipelines,
    camera_layout: wgpu::BindGroupLayout,
    grid_layout: wgpu::BindGroupLayout,
    geometry: Geometry,
    materials: Vec<wgpu::BindGroup>,
    imu_floor: wgpu::Buffer,
    imu_floor_segments: u32,
    mesh_slots: usize,
}

static SHARED_GPU: OnceLock<Result<Arc<SharedGpuState>, String>> = OnceLock::new();
static PREWARM_STARTED: OnceLock<()> = OnceLock::new();

/// Warms the shared GPU device, pipelines, and bundled 3D meshes on a background thread.
///
/// Safe to call repeatedly; only the first call spawns the warmup thread.
pub fn prewarm_gpu_background() {
    PREWARM_STARTED.get_or_init(|| {
        let _ = thread::Builder::new()
            .name("slimevr-gpu-prewarm".into())
            .spawn(|| {
                let _ = shared_gpu_state();
            });
    });
}

fn shared_gpu_state() -> Result<Arc<SharedGpuState>, String> {
    SHARED_GPU
        .get_or_init(|| {
            let assets = ViewportAssets::load_bundled()?;
            let adapter = request_adapter()?;
            SharedGpuState::from_adapter(&assets, &adapter).map(Arc::new)
        })
        .clone()
}

impl SharedGpuState {
    fn from_adapter(assets: &ViewportAssets, adapter: &wgpu::Adapter) -> Result<Self, String> {
        let info = adapter.get_info();
        let adapter_info = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let color_msaa4 = adapter
            .get_texture_format_features(COLOR_FORMAT)
            .flags
            .contains(
                wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4
                    | wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE,
            );
        let depth_msaa4 = adapter
            .get_texture_format_features(DEPTH_FORMAT)
            .flags
            .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4);
        let sample_count = if color_msaa4 && depth_msaa4 { 4 } else { 1 };
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("SlimeVR viewport"),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|error| format!("request viewport device from {adapter_info}: {error}"))?;
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let camera_layout = uniform_layout(&device, CAMERA_BYTES);
        let grid_layout = uniform_layout(&device, GRID_BYTES);
        let material_layout = material_layout(&device);
        let mesh_layout = pipeline_layout(&device, &[Some(&camera_layout), Some(&material_layout)]);
        let line_layout = pipeline_layout(&device, &[Some(&camera_layout)]);
        let floor_layout = pipeline_layout(&device, &[Some(&camera_layout), Some(&grid_layout)]);
        let rigid = shader(&device, "rigid mesh", RIGID_MESH_WGSL);
        let line = shader(&device, "line segment", LINE_SEGMENT_WGSL);
        let floor = shader(&device, "radial grid", RADIAL_GRID_WGSL);
        let mesh_inputs = [
            wgpu::VertexBufferLayout {
                array_stride: MESH_VERTEX_BYTES as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &MESH_VERTEX_ATTRS,
            },
            wgpu::VertexBufferLayout {
                array_stride: MESH_INSTANCE_BYTES as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &MESH_INSTANCE_ATTRS,
            },
        ];
        let pipelines = Pipelines {
            mesh: [
                (wgpu::FrontFace::Ccw, Some(wgpu::Face::Back)),
                (wgpu::FrontFace::Cw, Some(wgpu::Face::Back)),
                (wgpu::FrontFace::Ccw, None),
            ]
            .map(|(front_face, cull_mode)| {
                pipeline(
                    &device,
                    "rigid mesh",
                    &rigid,
                    &mesh_layout,
                    &mesh_inputs,
                    wgpu::PrimitiveState {
                        front_face,
                        cull_mode,
                        ..Default::default()
                    },
                    None,
                    sample_count,
                )
            }),
            line: pipeline(
                &device,
                "line segment",
                &line,
                &line_layout,
                &[wgpu::VertexBufferLayout {
                    array_stride: LINE_INSTANCE_BYTES as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &LINE_INSTANCE_ATTRS,
                }],
                Default::default(),
                Some(wgpu::BlendState::ALPHA_BLENDING),
                sample_count,
            ),
            grid: pipeline(
                &device,
                "radial grid",
                &floor,
                &floor_layout,
                &[],
                Default::default(),
                Some(wgpu::BlendState::ALPHA_BLENDING),
                sample_count,
            ),
        };
        let geometry = Geometry::upload(&device, assets);
        let mut materials = Vec::with_capacity(1 + assets.textures.len());
        materials.push(upload_material(&device, &queue, &material_layout, None));
        materials.extend(
            assets
                .textures
                .iter()
                .map(|asset| upload_material(&device, &queue, &material_layout, Some(asset))),
        );
        let mesh_slots = BONE_COUNT * assets.body.values().map(Vec::len).max().unwrap_or(1).max(1);
        let mesh_slots = mesh_slots.max(assets.imu.iter().map(Vec::len).max().unwrap_or_default());
        let mut lines = Vec::with_capacity(2 * BONE_COUNT);
        build_imu_grid_into(&mut lines);
        let imu_floor_segments = (lines.len() / 2) as u32;
        let mut line_bytes = Vec::with_capacity(LINE_INSTANCE_BYTES * lines.len() / 2);
        pack_lines(&mut line_bytes, &lines);
        let imu_floor = buffer_with_data(
            &device,
            "viewport IMU floor",
            wgpu::BufferUsages::VERTEX,
            &line_bytes,
        );
        if let Some(error) = block_on(validation.pop()) {
            return Err(format!("initialize viewport pipelines: {error}"));
        }
        Ok(Self {
            device,
            queue,
            adapter_info,
            sample_count,
            pipelines,
            camera_layout,
            grid_layout,
            geometry,
            materials,
            imu_floor,
            imu_floor_segments,
            mesh_slots,
        })
    }
}

/// Draws viewport scenes on a native GPU adapter without owning a window or surface.
#[derive(Debug)]
pub struct GpuViewportRenderer {
    shared: Arc<SharedGpuState>,
    camera: wgpu::Buffer,
    camera_group: wgpu::BindGroup,
    grid: wgpu::Buffer,
    grid_group: wgpu::BindGroup,
    mesh_instances: wgpu::Buffer,
    line_instances: wgpu::Buffer,
    uploads: StagingBelt,
    target: Option<RenderTarget>,
    readback_status: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>>,
    parts: Vec<RigidPartInstance>,
    lines: Vec<LineSegmentVertex>,
    mesh_bytes: Vec<u8>,
    line_bytes: Vec<u8>,
    uniform_bytes: Vec<u8>,
    draws: Vec<Draw>,
}

impl GpuViewportRenderer {
    /// Creates a lightweight renderer backed by the process-shared GPU device and uploaded meshes.
    ///
    /// # Errors
    /// Returns an error if no native adapter is available or device setup fails.
    pub fn new_shared() -> Result<Self, String> {
        let shared = shared_gpu_state()?;
        Ok(Self::from_shared(shared))
    }

    /// Initializes dedicated pipelines and uploads meshes and textures from `assets`.
    ///
    /// # Errors
    /// Returns an error if no native adapter is available or device setup fails.
    pub fn new_headless(assets: &ViewportAssets) -> Result<Self, String> {
        let adapter = request_adapter()?;
        Self::from_adapter(assets, &adapter)
    }

    fn from_adapter(assets: &ViewportAssets, adapter: &wgpu::Adapter) -> Result<Self, String> {
        let shared = Arc::new(SharedGpuState::from_adapter(assets, adapter)?);
        Ok(Self::from_shared(shared))
    }

    fn from_shared(shared: Arc<SharedGpuState>) -> Self {
        let device = &shared.device;
        let camera = buffer(
            device,
            "viewport camera",
            CAMERA_BYTES as u64,
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let camera_group = uniform_group(device, &shared.camera_layout, &camera);
        let grid = buffer(
            device,
            "viewport grid center",
            GRID_BYTES as u64,
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let grid_group = uniform_group(device, &shared.grid_layout, &grid);
        let mesh_size = MESH_INSTANCE_BYTES * shared.mesh_slots;
        let line_size = LINE_INSTANCE_BYTES * BONE_COUNT;
        let mesh_instances = buffer(
            device,
            "viewport mesh instances",
            mesh_size as u64,
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        );
        let line_instances = buffer(
            device,
            "viewport line instances",
            line_size as u64,
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        );
        let upload_chunk =
            mesh_size + line_size + CAMERA_BYTES + GRID_BYTES + 4 * wgpu::MAP_ALIGNMENT as usize;
        let uploads = StagingBelt::new(device.clone(), upload_chunk as u64);
        Self {
            shared,
            camera,
            camera_group,
            grid,
            grid_group,
            mesh_instances,
            line_instances,
            uploads,
            target: None,
            readback_status: Arc::default(),
            parts: Vec::with_capacity(BONE_COUNT),
            lines: Vec::with_capacity(2 * BONE_COUNT),
            mesh_bytes: Vec::with_capacity(mesh_size),
            line_bytes: Vec::with_capacity(line_size),
            uniform_bytes: Vec::with_capacity(CAMERA_BYTES),
            draws: Vec::with_capacity(mesh_size / MESH_INSTANCE_BYTES),
        }
    }

    /// Renders painted rigid parts or colored segments over the skeleton radial floor.
    ///
    /// # Errors
    /// Returns an error if the target cannot be allocated or read back from the device.
    pub fn render_skeleton_rgba_into(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) -> Result<(), String> {
        if !self.prepare(target, frame)? {
            return Ok(());
        }
        match style {
            SkeletonStyle::RigidMesh => {
                build_skeleton_instances_into(pose, user_height_m, &mut self.parts);
                for part in &self.parts {
                    let primitives = self
                        .shared
                        .geometry
                        .body
                        .get(part.mesh_node_name)
                        .unwrap_or(&self.shared.geometry.fallback);
                    append_meshes(
                        &self.shared.geometry,
                        primitives.clone(),
                        &mut self.draws,
                        &mut self.mesh_bytes,
                        MeshPlacement {
                            model: &part.model_matrix,
                            normals: &part.normal_matrix(),
                            tint: part.base_rgba,
                            emissive: part.emissive_rgba,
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
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.render(projection, target, Floor::Radial([x, z]), frame)
    }

    /// Renders the selected tracker model, its local axes, and the enabled telemetry arrows.
    ///
    /// # Errors
    /// Returns an error if the target cannot be allocated or read back from the device.
    pub fn render_imu_rgba_into(
        &mut self,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) -> Result<(), String> {
        if !self.prepare(target, frame)? {
            return Ok(());
        }
        let telemetry = ImuTelemetryView {
            model_kind: model,
            ..*telemetry
        };
        let matrix = telemetry.model_instance().model_matrix;
        let [x, y, z, _] = matrix.map(|[x, y, z, _]| [x, y, z]);
        let inv_scale_sq = math::dot(x, x).recip();
        let normals = [x, y, z].map(|col| math::scale(col, inv_scale_sq));
        append_meshes(
            &self.shared.geometry,
            self.shared.geometry.imu[imu_index(model)].clone(),
            &mut self.draws,
            &mut self.mesh_bytes,
            MeshPlacement {
                model: &matrix,
                normals: &normals,
                tint: [1.0; 4],
                emissive: [0.0; 4],
                winding: Winding::Ccw,
            },
        );
        for arrow in [telemetry.acceleration_arrow(), telemetry.magnetometer_arrow()]
            .into_iter()
            .flatten()
        {
            if let Some((cone_model, cone_normals)) = arrow.cone_transform() {
                append_meshes(
                    &self.shared.geometry,
                    self.shared.geometry.arrow_cone.clone(),
                    &mut self.draws,
                    &mut self.mesh_bytes,
                    MeshPlacement {
                        model: &cone_model,
                        normals: &cone_normals,
                        tint: arrow.color,
                        emissive: [arrow.color[0], arrow.color[1], arrow.color[2], 0.55],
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
        self.render(
            math::view_projection(&lens, camera.view_matrix()),
            target,
            Floor::Imu,
            frame,
        )
    }

    /// Returns the adapter name, backend, and device type for diagnostics.
    #[must_use]
    pub fn adapter_info(&self) -> String {
        self.shared.adapter_info.clone()
    }

    /// Returns the active MSAA sample count (4 when supported by the adapter, otherwise 1).
    #[must_use]
    pub fn sample_count(&self) -> u32 {
        self.shared.sample_count
    }

    fn prepare(&mut self, spec: ViewportTargetSpec, frame: &mut RgbaFrame) -> Result<bool, String> {
        if spec.width == 0 || spec.height == 0 {
            frame.width = spec.width;
            frame.height = spec.height;
            frame.pixels.clear();
            return Ok(false);
        }
        let size = extent(spec.width, spec.height);
        if self
            .target
            .as_ref()
            .is_none_or(|target| target.size != size || target.sample_count != self.shared.sample_count)
        {
            self.target = Some(RenderTarget::new(
                &self.shared.device,
                size,
                self.shared.sample_count,
            )?);
        }
        let bytes = (u64::from(spec.width) * u64::from(spec.height) * 4) as usize;
        if bytes > frame.pixels.capacity() {
            frame
                .pixels
                .try_reserve_exact(bytes - frame.pixels.len())
                .map_err(|error| error.to_string())?;
        }
        self.mesh_bytes.clear();
        self.line_bytes.clear();
        self.draws.clear();
        Ok(true)
    }

    fn render(
        &mut self,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
        frame: &mut RgbaFrame,
    ) -> Result<(), String> {
        let target = self
            .target
            .as_ref()
            .expect("nonempty viewport target was prepared");
        let mut encoder = self
            .shared
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("SlimeVR viewport frame"),
            });
        self.uniform_bytes.clear();
        for column in projection {
            append_floats(&mut self.uniform_bytes, column);
        }
        let scale = if spec.scale_factor.is_finite() && spec.scale_factor > 0.0 {
            spec.scale_factor
        } else {
            1.0
        };
        let line_half_width = match floor {
            Floor::Radial(_) => 2.0,
            Floor::Imu => 0.75,
        };
        append_floats(
            &mut self.uniform_bytes,
            [spec.width as f32, spec.height as f32, scale, line_half_width],
        );
        stage(
            &mut self.uploads,
            &mut encoder,
            &self.camera,
            &self.uniform_bytes,
        );
        if let Floor::Radial(center) = floor {
            self.uniform_bytes.clear();
            append_floats(&mut self.uniform_bytes, center);
            stage(
                &mut self.uploads,
                &mut encoder,
                &self.grid,
                &self.uniform_bytes,
            );
        }
        stage(
            &mut self.uploads,
            &mut encoder,
            &self.mesh_instances,
            &self.mesh_bytes,
        );
        stage(
            &mut self.uploads,
            &mut encoder,
            &self.line_instances,
            &self.line_bytes,
        );
        {
            let (color_view, resolve_target) = match &target.msaa_color_view {
                Some(msaa_view) => (msaa_view, Some(&target.color_view)),
                None => (&target.color_view, None),
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("SlimeVR viewport"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    depth_slice: None,
                    resolve_target,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: if resolve_target.is_some() {
                            wgpu::StoreOp::Discard
                        } else {
                            wgpu::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.camera_group, &[]);
            self.draw_meshes(&mut pass);
            match floor {
                Floor::Radial(_) => {
                    pass.set_pipeline(&self.shared.pipelines.grid);
                    pass.set_bind_group(1, &self.grid_group, &[]);
                    pass.draw(0..6, 0..1);
                }
                Floor::Imu => {
                    pass.set_pipeline(&self.shared.pipelines.line);
                    pass.set_vertex_buffer(0, self.shared.imu_floor.slice(..));
                    pass.draw(0..6, 0..self.shared.imu_floor_segments);
                }
            }
            if !self.line_bytes.is_empty() {
                pass.set_pipeline(&self.shared.pipelines.line);
                pass.set_vertex_buffer(0, self.line_instances.slice(..));
                pass.draw(
                    0..6,
                    0..(self.line_bytes.len() / LINE_INSTANCE_BYTES) as u32,
                );
            }
        }
        encoder.copy_texture_to_buffer(
            target.color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &target.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(target.padded_row),
                    rows_per_image: None,
                },
            },
            target.size,
        );
        self.uploads.finish();
        self.shared.queue.submit([encoder.finish()]);
        self.uploads.recall();
        let slice = target.readback.slice(..);
        let status = Arc::clone(&self.readback_status);
        slice.map_async(wgpu::MapMode::Read, move |result| {
            *status.lock().expect("viewport readback lock poisoned") = Some(result);
        });
        if let Err(error) = self.shared.device.poll(wgpu::PollType::wait_indefinitely()) {
            target.readback.unmap();
            return Err(format!("poll viewport readback: {error}"));
        }
        self.readback_status
            .lock()
            .expect("viewport readback lock poisoned")
            .take()
            .ok_or("viewport readback callback was not delivered")?
            .map_err(|error| format!("map viewport readback: {error}"))?;
        {
            let rgba = slice.get_mapped_range();
            unpack_rows(
                &rgba,
                (target.size.width * 4) as usize,
                target.padded_row as usize,
                &mut frame.pixels,
            );
        }
        target.readback.unmap();
        frame.width = target.size.width;
        frame.height = target.size.height;
        Ok(())
    }

    fn draw_meshes(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.draws.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.shared.geometry.vertices.slice(..));
        pass.set_vertex_buffer(1, self.mesh_instances.slice(..));
        pass.set_index_buffer(self.shared.geometry.indices.slice(..), wgpu::IndexFormat::Uint32);
        let mut winding = None;
        let mut bound_material = None;
        for draw in &self.draws {
            let primitive = &self.shared.geometry.primitives[draw.primitive];
            if winding != Some(draw.winding) {
                pass.set_pipeline(&self.shared.pipelines.mesh[draw.winding as usize]);
                winding = Some(draw.winding);
            }
            if bound_material != Some(primitive.material) {
                pass.set_bind_group(1, &self.shared.materials[primitive.material], &[]);
                bound_material = Some(primitive.material);
            }
            let instance = draw.instance;
            pass.draw_indexed(primitive.indices.clone(), 0, instance..instance + 1);
        }
    }
}

#[derive(Clone, Copy)]
enum Floor {
    Radial([f32; 2]),
    Imu,
}

fn request_adapter() -> Result<wgpu::Adapter, String> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::all();
    let instance = wgpu::Instance::new(descriptor);
    let options = wgpu::RequestAdapterOptions::default();
    let is_unstable_dzn = |adapter: &wgpu::Adapter| {
        let info = adapter.get_info();
        info.driver.eq_ignore_ascii_case("Dozen")
            || info.driver_info.to_ascii_lowercase().contains("dzn")
    };
    if let Ok(adapter) = block_on(instance.request_adapter(&options))
        && !is_unstable_dzn(&adapter)
    {
        return Ok(adapter);
    }
    block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        force_fallback_adapter: true,
        ..options
    }))
    .map_err(|fallback| format!("no conformant viewport GPU adapter: {fallback}"))
}

fn block_on<T>(future: impl Future<Output = T>) -> T {
    struct ThreadWake(thread::Thread);
    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

fn uniform_layout(device: &wgpu::Device, bytes: usize) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(bytes as u64),
            },
            count: None,
        }],
    })
}

fn uniform_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

fn material_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("viewport material layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                count: None,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                count: None,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            },
        ],
    })
}

fn pipeline_layout(
    device: &wgpu::Device,
    groups: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: groups,
        immediate_size: 0,
    })
}

fn shader(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

fn pipeline(
    device: &wgpu::Device,
    label: &str,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    vertex_buffers: &[wgpu::VertexBufferLayout<'_>],
    primitive: wgpu::PrimitiveState,
    blend: Option<wgpu::BlendState>,
    sample_count: u32,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: vertex_buffers,
        },
        primitive,
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(blend.is_none()),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: COLOR_FORMAT,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn extent(width: u32, height: u32) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::Extent3d,
    sample_count: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn upload_material(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    asset: Option<&TextureAsset>,
) -> wgpu::BindGroup {
    fn filter(linear: bool) -> wgpu::FilterMode {
        if linear {
            wgpu::FilterMode::Linear
        } else {
            wgpu::FilterMode::Nearest
        }
    }
    fn wrap(mode: gltf::texture::WrappingMode) -> wgpu::AddressMode {
        match mode {
            gltf::texture::WrappingMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            gltf::texture::WrappingMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
            gltf::texture::WrappingMode::Repeat => wgpu::AddressMode::Repeat,
        }
    }
    let (size, rgba, sampler) = asset.map_or_else(
        || {
            (
                extent(1, 1),
                &[255; 4][..],
                wgpu::SamplerDescriptor::default(),
            )
        },
        |asset| {
            (
                extent(asset.width, asset.height),
                asset.rgba.as_slice(),
                wgpu::SamplerDescriptor {
                    address_mode_u: wrap(asset.wrap[0]),
                    address_mode_v: wrap(asset.wrap[1]),
                    min_filter: filter(asset.linear_min),
                    mag_filter: filter(asset.linear_mag),
                    ..Default::default()
                },
            )
        },
    );
    let texture = texture(
        device,
        "viewport material",
        size,
        1,
        COLOR_FORMAT,
        wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    queue.write_texture(
        texture.as_image_copy(),
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size.width * 4),
            rows_per_image: None,
        },
        size,
    );
    let sampler = device.create_sampler(&sampler);
    let view = texture.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("viewport material"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

fn buffer(
    device: &wgpu::Device,
    label: &str,
    size: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
    })
}

fn buffer_with_data(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::BufferUsages,
    contents: &[u8],
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents,
        usage,
    })
}

fn stage(
    uploads: &mut StagingBelt,
    encoder: &mut wgpu::CommandEncoder,
    buffer: &wgpu::Buffer,
    data: &[u8],
) {
    if let Some(size) = wgpu::BufferSize::new(data.len() as u64) {
        uploads
            .write_buffer(encoder, buffer, 0, size)
            .copy_from_slice(data);
    }
}

fn append_floats<const N: usize>(bytes: &mut Vec<u8>, values: [f32; N]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn pack_lines(bytes: &mut Vec<u8>, lines: &[LineSegmentVertex]) {
    bytes.clear();
    for [start, end] in lines.as_chunks::<2>().0 {
        append_floats(bytes, start.position);
        append_floats(bytes, end.position);
        append_floats(bytes, start.color);
        append_floats(bytes, end.color);
    }
}

struct MeshPlacement<'a> {
    model: &'a Mat4,
    normals: &'a [Vec3; 3],
    tint: [f32; 4],
    emissive: [f32; 4],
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
        // The body's two painted sides usually share one transform and color factor.
        let instance = match last_instance {
            Some((color, instance)) if color == primitive.base_rgba => instance,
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
                    std::array::from_fn::<_, 4, _>(|i| primitive.base_rgba[i] * placement.tint[i]),
                );
                append_floats(bytes, placement.emissive);
                last_instance = Some((primitive.base_rgba, instance));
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

fn unpack_rows(mapped: &[u8], row_bytes: usize, padded_row: usize, pixels: &mut Vec<u8>) {
    // Alpha blending into sRGB stores sRGB-encoded premultiplied linear RGB. Undo the
    // premultiplication in linear space so the presenter can blend the straight RGBA.
    static STRAIGHT: LazyLock<[[u8; 256]; 256]> = LazyLock::new(|| {
        let linear: [f32; 256] = std::array::from_fn(|value| {
            let value = value as f32 / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        std::array::from_fn(|alpha| {
            if alpha == 0 {
                return [0; 256];
            }
            let inv_alpha = 255.0 / alpha as f32;
            linear.map(|value| {
                let value = (value * inv_alpha).min(1.0);
                let srgb = if value <= 0.0031308 {
                    12.92 * value
                } else {
                    1.055 * value.powf(1.0 / 2.4) - 0.055
                };
                (srgb * 255.0).round() as u8
            })
        })
    });
    pixels.clear();
    for row in mapped.chunks_exact(padded_row) {
        let start = pixels.len();
        pixels.extend_from_slice(&row[..row_bytes]);
        for pixel in pixels[start..].as_chunks_mut::<4>().0 {
            let alpha = pixel[3];
            if alpha != 255 {
                let channel = &STRAIGHT[usize::from(alpha)];
                pixel[..3]
                    .iter_mut()
                    .for_each(|value| *value = channel[usize::from(*value)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pose::t_pose;

    #[test]
    fn pipelines_draw_both_scenes_to_unaligned_targets() {
        let Ok(adapter) = request_adapter() else {
            return;
        };
        let assets = ViewportAssets::load_bundled().expect("decode viewport assets");
        let mut renderer = GpuViewportRenderer::from_adapter(&assets, &adapter)
            .expect("compile viewport pipelines");
        let camera = OrbitCamera::default();
        let target = ViewportTargetSpec {
            width: 73,
            height: 101,
            scale_factor: 1.25,
        };
        let pose = t_pose();
        let mut frame = RgbaFrame::default();
        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &camera,
                target,
                &mut frame,
            )
            .expect("draw painted skeleton and grid");
        assert_eq!(
            (frame.width, frame.height, frame.pixels.len()),
            (73, 101, 73 * 101 * 4)
        );
        assert!(
            frame
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] == 255),
            "painted rig did not draw"
        );
        assert!(
            frame
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| matches!(pixel[3], 1..=254)),
            "grid did not draw"
        );
        let painted = frame.pixels.clone();
        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.7,
                SkeletonStyle::LineSegments,
                &camera,
                target,
                &mut frame,
            )
            .expect("draw skeleton line instances");
        assert!(
            frame
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] == 255),
            "bone lines did not draw"
        );
        assert_ne!(frame.pixels, painted);
        let target = ViewportTargetSpec {
            width: 93,
            height: 67,
            ..target
        };
        let telemetry = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [0.0, 9.81, 0.0],
            mag_ut: [40.0, 0.0, 25.0],
            model_kind: ImuModelKind::OfficialTracker,
            show_accel: true,
            show_mag: true,
        };
        let mut last_model = Vec::new();
        for model in [
            ImuModelKind::OfficialTracker,
            ImuModelKind::Extension,
            ImuModelKind::Butterfly,
        ] {
            renderer
                .render_imu_rgba_into(&telemetry, model, &camera, target, &mut frame)
                .expect("draw selected IMU model");
            assert_eq!(
                (frame.width, frame.height, frame.pixels.len()),
                (93, 67, 93 * 67 * 4)
            );
            assert!(
                frame
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] == 255 && p[0] > 25 && p[2] > 70 && p[2] > p[0] && p[0] > p[1])
                    .count()
                    > 10,
                "{model:?} case did not draw"
            );
            assert_ne!(frame.pixels, last_model);
            last_model.clone_from(&frame.pixels);
        }
    }

    #[test]
    fn shared_gpu_renderer_reuses_device_and_renders_with_msaa() {
        let mut first = GpuViewportRenderer::new_shared().expect("shared gpu renderer");
        let mut second = GpuViewportRenderer::new_shared().expect("second shared gpu renderer");
        assert!(matches!(first.sample_count(), 1 | 4));
        assert_eq!(first.sample_count(), second.sample_count());
        assert_eq!(first.adapter_info(), second.adapter_info());
        let target = ViewportTargetSpec {
            width: 120,
            height: 90,
            scale_factor: 2.0,
        };
        let mut frame = RgbaFrame::default();
        let telemetry = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.382_683_43, 0.0, 0.923_879_5],
            accel_mps2: [0.2, 9.81, -0.3],
            mag_ut: [25.0, -5.0, 18.0],
            model_kind: ImuModelKind::Butterfly,
            show_accel: true,
            show_mag: true,
        };
        first
            .render_imu_rgba_into(
                &telemetry,
                ImuModelKind::Butterfly,
                &OrbitCamera::default(),
                target,
                &mut frame,
            )
            .expect("first shared renderer draws imu");
        let first_pixels = frame.pixels.clone();
        second
            .render_imu_rgba_into(
                &telemetry,
                ImuModelKind::Butterfly,
                &OrbitCamera::default(),
                target,
                &mut frame,
            )
            .expect("second shared renderer draws imu");
        assert_eq!(frame.pixels, first_pixels);
    }

    #[test]
    fn readback_unpads_rows_and_restores_straight_srgb() {
        let mapped = [
            188, 0, 0, 128, 11, 12, 13, 14, 23, 42, 89, 255, 21, 22, 23, 24,
        ];
        let mut pixels = Vec::new();
        unpack_rows(&mapped, 4, 8, &mut pixels);
        assert_eq!(pixels, [255, 0, 0, 128, 23, 42, 89, 255]);
    }
}
