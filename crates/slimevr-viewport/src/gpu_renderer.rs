//! Headless WebGPU rendering and tightly packed RGBA readback for native presenters.

use std::collections::HashMap;
use std::ops::Range;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, Weak};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

use slimevr_domain::BONE_COUNT;
use wgpu::util::{DeviceExt, StagingBelt};

use crate::assets::{MeshPrimitive, TextureAsset, ViewportAssets, imu_index};
use crate::camera::OrbitCamera;
use crate::frame::{RgbaFrame, ViewportMemoryBudget, ViewportRenderPath, ViewportTargetSpec};
use crate::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_shaft_lines_into, imu_view_projection_matrix,
};
use crate::math::{self, Mat4, Vec3};
use crate::shaders::{LINE_SEGMENT_WGSL, RADIAL_GRID_WGSL, RIGID_MESH_WGSL};
use crate::skeleton_scene::{
    LineSegmentVertex, MAX_MOUNT_PRIMITIVES, MountPrimitive, RigidPartInstance,
    build_skeleton_instances_into, build_skeleton_lines_into, draw_mounts,
};
use crate::{ImuModelKind, SkeletonStyle, StagedSkeletonPose};

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const BGRA_VIEW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const IDLE_GPU_RELEASE_GRACE: Duration = Duration::from_secs(3);
const CAMERA_BYTES: usize = 80;
const GRID_BYTES: usize = 8;
const MESH_VERTEX_BYTES: usize = 32;
const MESH_INSTANCE_BYTES: usize = 132;
const LINE_INSTANCE_BYTES: usize = 60;
const MESH_VERTEX_ATTRS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
const MESH_INSTANCE_ATTRS: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4,
    7 => Float32x3, 8 => Float32x3, 9 => Float32x3, 10 => Float32x4, 11 => Float32x4
];
const LINE_INSTANCE_ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4, 4 => Float32
];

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
    readback: Option<wgpu::Buffer>,
}

#[derive(Debug)]
struct PendingReadback {
    generation: u64,
    size: wgpu::Extent3d,
    padded_row: u32,
    buffer: wgpu::Buffer,
    status: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>>,
}

/// Outcome of polling an in-flight asynchronous GPU readback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadbackPoll {
    /// No asynchronous readback is currently in flight.
    Idle,
    /// The GPU render or readback map has not completed yet.
    Pending,
    /// Completed pixels were unpacked into the caller's `RgbaFrame`.
    Ready,
    /// The readback belonged to an obsolete surface generation and was discarded.
    DiscardedStale,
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
            readback: Some(readback),
        })
    }

    fn take_or_alloc_readback(&mut self, device: &wgpu::Device) -> wgpu::Buffer {
        self.readback.take().unwrap_or_else(|| {
            let buffer_bytes = u64::from(self.padded_row) * u64::from(self.size.height);
            buffer(
                device,
                "viewport readback",
                buffer_bytes,
                wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            )
        })
    }
}

#[derive(Debug)]
struct ViewTarget {
    size: wgpu::Extent3d,
    sample_count: u32,
    msaa_color_view: Option<wgpu::TextureView>,
    depth_view: wgpu::TextureView,
}

impl ViewTarget {
    fn new(device: &wgpu::Device, size: wgpu::Extent3d, sample_count: u32) -> Result<Self, String> {
        let limits = device.limits();
        if size.width > limits.max_texture_dimension_2d
            || size.height > limits.max_texture_dimension_2d
        {
            return Err("viewport size exceeds GPU texture limits".into());
        }
        let msaa_color_view = (sample_count > 1).then(|| {
            texture(
                device,
                "viewport shared msaa color",
                size,
                sample_count,
                BGRA_VIEW_FORMAT,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            )
            .create_view(&Default::default())
        });
        let depth_view = texture(
            device,
            "viewport shared depth",
            size,
            sample_count,
            DEPTH_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        )
        .create_view(&Default::default());
        Ok(Self {
            size,
            sample_count,
            msaa_color_view,
            depth_view,
        })
    }
}

/// Process-shared GPU device, pipelines, and static mesh/texture assets.
///
/// Initialized on demand when a 3D viewport mounts and released after [`IDLE_GPU_RELEASE_GRACE`]
/// once all active viewport renderers have been dropped.
static NEXT_SHARED_GPU_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
struct SharedGpuState {
    id: u64,
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: String,
    sample_count: u32,
    bgra_sample_count: u32,
    pipelines: Pipelines,
    pipelines_1x: OnceLock<Pipelines>,
    bgra_pipelines: OnceLock<Pipelines>,
    bgra_pipelines_1x: OnceLock<Pipelines>,
    camera_layout: wgpu::BindGroupLayout,
    grid_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    geometry: Geometry,
    materials: Vec<wgpu::BindGroup>,
    imu_floor: wgpu::Buffer,
    imu_floor_segments: u32,
    mesh_slots: usize,
}

#[derive(Default)]
struct GpuPool {
    weak: Weak<SharedGpuState>,
    keepalive: Option<(Arc<SharedGpuState>, Instant)>,
    initializing: bool,
    failed: Option<String>,
    waiters: Vec<Box<dyn FnOnce() + Send>>,
    reaper_running: bool,
}

static GPU_POOL: OnceLock<Mutex<GpuPool>> = OnceLock::new();

fn gpu_pool() -> &'static Mutex<GpuPool> {
    GPU_POOL.get_or_init(Mutex::default)
}

fn build_shared_gpu() -> Result<Arc<SharedGpuState>, String> {
    let assets = ViewportAssets::load_bundled()?;
    let adapter = request_adapter()?;
    SharedGpuState::from_adapter(&assets, &adapter).map(Arc::new)
}

fn ensure_reaper_locked(pool: &mut GpuPool) {
    if pool.reaper_running || pool.keepalive.is_none() {
        return;
    }
    pool.reaper_running = true;
    let _ = thread::Builder::new()
        .name("slimevr-gpu-reaper".into())
        .spawn(|| {
            loop {
                let sleep_for = {
                    let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
                    let Some((arc, deadline)) = &pool.keepalive else {
                        pool.reaper_running = false;
                        break;
                    };
                    if Arc::strong_count(arc) > 1 {
                        pool.keepalive = None;
                        pool.reaper_running = false;
                        break;
                    }
                    let now = Instant::now();
                    if now >= *deadline {
                        let expired = pool.keepalive.take();
                        pool.reaper_running = false;
                        drop(pool);
                        if let Some((shared, _)) = expired {
                            let _ = shared.device.poll(wgpu::PollType::wait_indefinitely());
                            drop(shared);
                        }
                        break;
                    }
                    deadline.saturating_duration_since(now)
                };
                thread::sleep(sleep_for);
            }
        });
}

fn start_async_gpu_init_locked(pool: &mut GpuPool) {
    if pool.initializing {
        return;
    }
    pool.initializing = true;
    let spawned = thread::Builder::new()
        .name("slimevr-gpu-init".into())
        .spawn(|| {
            let result = build_shared_gpu();
            let waiters = {
                let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
                pool.initializing = false;
                match result {
                    Ok(shared) => {
                        pool.failed = None;
                        pool.weak = Arc::downgrade(&shared);
                        pool.keepalive = Some((shared, Instant::now() + IDLE_GPU_RELEASE_GRACE));
                        ensure_reaper_locked(&mut pool);
                    }
                    Err(error) => {
                        pool.failed = Some(error);
                    }
                }
                std::mem::take(&mut pool.waiters)
            };
            for waiter in waiters {
                waiter();
            }
        });
    if let Err(error) = spawned {
        pool.initializing = false;
        pool.failed = Some(format!("spawn viewport GPU init thread: {error}"));
    }
}

/// Starts asynchronous initialization of the shared GPU device on demand.
///
/// Safe to call repeatedly; once all viewport renderers drop, the shared device is released
/// after [`IDLE_GPU_RELEASE_GRACE`].
pub fn prewarm_gpu_background() {
    let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
    if pool.weak.upgrade().is_none() && pool.failed.is_none() {
        start_async_gpu_init_locked(&mut pool);
    }
}

fn shared_gpu_state_blocking() -> Result<Arc<SharedGpuState>, String> {
    {
        let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
        if let Some(shared) = pool.weak.upgrade() {
            pool.keepalive = None;
            return Ok(shared);
        }
        if let Some(error) = &pool.failed {
            return Err(error.clone());
        }
    }
    let created = build_shared_gpu();
    let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
    if let Some(existing) = pool.weak.upgrade() {
        pool.keepalive = None;
        return Ok(existing);
    }
    match created {
        Ok(shared) => {
            pool.failed = None;
            pool.weak = Arc::downgrade(&shared);
            Ok(shared)
        }
        Err(error) => {
            pool.failed = Some(error.clone());
            Err(error)
        }
    }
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
        let bgra_msaa4 = adapter
            .get_texture_format_features(BGRA_VIEW_FORMAT)
            .flags
            .contains(
                wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4
                    | wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE,
            );
        let sample_count = if color_msaa4 && depth_msaa4 { 4 } else { 1 };
        let bgra_sample_count = if bgra_msaa4 && depth_msaa4 { 4 } else { 1 };
        let adapter_limits = adapter.limits();
        // Direct3D 12 preallocates a shader-visible descriptor heap sized to
        // `max_non_sampler_bindings` (default 1,000,000 = ~32-64 MiB VRAM).
        // The viewport binds < 16 textures/uniforms in total.
        let required_limits = wgpu::Limits {
            max_non_sampler_bindings: 4_096.min(adapter_limits.max_non_sampler_bindings),
            ..wgpu::Limits::downlevel_defaults()
        }
        .using_resolution(adapter_limits);
        const MB: u64 = 1024 * 1024;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("SlimeVR viewport"),
            required_limits,
            memory_hints: wgpu::MemoryHints::Manual {
                suballocated_device_memory_block_size: (4 * MB)..(16 * MB),
            },
            ..Default::default()
        }))
        .map_err(|error| format!("request viewport device from {adapter_info}: {error}"))?;
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let camera_layout = uniform_layout(&device, CAMERA_BYTES);
        let grid_layout = uniform_layout(&device, GRID_BYTES);
        let material_layout = material_layout(&device);
        let pipelines = build_pipelines(
            &device,
            [&camera_layout, &grid_layout, &material_layout],
            COLOR_FORMAT,
            "fs_main",
            wgpu::BlendState::ALPHA_BLENDING,
            sample_count,
        );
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
        let bgra_pipelines = OnceLock::new();
        if cfg!(target_os = "windows") {
            let _ = bgra_pipelines.set(build_pipelines(
                &device,
                [&camera_layout, &grid_layout, &material_layout],
                BGRA_VIEW_FORMAT,
                "fs_main_srgb_premul",
                wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
                bgra_sample_count,
            ));
        }
        if let Some(error) = block_on(validation.pop()) {
            return Err(format!("initialize viewport pipelines: {error}"));
        }
        Ok(Self {
            id: NEXT_SHARED_GPU_ID.fetch_add(1, Ordering::Relaxed),
            device,
            queue,
            adapter_info,
            sample_count,
            bgra_sample_count,
            pipelines,
            pipelines_1x: OnceLock::new(),
            bgra_pipelines,
            bgra_pipelines_1x: OnceLock::new(),
            camera_layout,
            grid_layout,
            material_layout,
            geometry,
            materials,
            imu_floor,
            imu_floor_segments,
            mesh_slots,
        })
    }

    fn pipelines_for(&self, sample_count: u32) -> &Pipelines {
        if sample_count == self.sample_count {
            return &self.pipelines;
        }
        self.pipelines_1x.get_or_init(|| {
            build_pipelines(
                &self.device,
                [
                    &self.camera_layout,
                    &self.grid_layout,
                    &self.material_layout,
                ],
                COLOR_FORMAT,
                "fs_main",
                wgpu::BlendState::ALPHA_BLENDING,
                1,
            )
        })
    }

    fn bgra_pipelines_for(&self, sample_count: u32) -> &Pipelines {
        if sample_count == self.bgra_sample_count {
            return self.bgra_pipelines.get_or_init(|| {
                build_pipelines(
                    &self.device,
                    [
                        &self.camera_layout,
                        &self.grid_layout,
                        &self.material_layout,
                    ],
                    BGRA_VIEW_FORMAT,
                    "fs_main_srgb_premul",
                    wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
                    self.bgra_sample_count,
                )
            });
        }
        self.bgra_pipelines_1x.get_or_init(|| {
            build_pipelines(
                &self.device,
                [
                    &self.camera_layout,
                    &self.grid_layout,
                    &self.material_layout,
                ],
                BGRA_VIEW_FORMAT,
                "fs_main_srgb_premul",
                wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
                1,
            )
        })
    }
}

fn build_pipelines(
    device: &wgpu::Device,
    [camera_layout, grid_layout, material_layout]: [&wgpu::BindGroupLayout; 3],
    target_format: wgpu::TextureFormat,
    fs_entry: &str,
    alpha_blend: wgpu::BlendState,
    sample_count: u32,
) -> Pipelines {
    let mesh_layout = pipeline_layout(device, &[Some(camera_layout), Some(material_layout)]);
    let line_layout = pipeline_layout(device, &[Some(camera_layout)]);
    let floor_layout = pipeline_layout(device, &[Some(camera_layout), Some(grid_layout)]);
    let rigid = shader(device, "rigid mesh", RIGID_MESH_WGSL);
    let line = shader(device, "line segment", LINE_SEGMENT_WGSL);
    let floor = shader(device, "radial grid", RADIAL_GRID_WGSL);
    let mesh_inputs = [
        Some(wgpu::VertexBufferLayout {
            array_stride: MESH_VERTEX_BYTES as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &MESH_VERTEX_ATTRS,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: MESH_INSTANCE_BYTES as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &MESH_INSTANCE_ATTRS,
        }),
    ];
    Pipelines {
        mesh: [
            (wgpu::FrontFace::Ccw, Some(wgpu::Face::Back)),
            (wgpu::FrontFace::Cw, Some(wgpu::Face::Back)),
            (wgpu::FrontFace::Ccw, None),
        ]
        .map(|(front_face, cull_mode)| {
            pipeline(
                device,
                "rigid mesh",
                &rigid,
                fs_entry,
                target_format,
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
            device,
            "line segment",
            &line,
            fs_entry,
            target_format,
            &line_layout,
            &[Some(wgpu::VertexBufferLayout {
                array_stride: LINE_INSTANCE_BYTES as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &LINE_INSTANCE_ATTRS,
            })],
            Default::default(),
            Some(alpha_blend),
            sample_count,
        ),
        grid: pipeline(
            device,
            "radial grid",
            &floor,
            fs_entry,
            target_format,
            &floor_layout,
            &[],
            Default::default(),
            Some(alpha_blend),
            sample_count,
        ),
    }
}

/// Draws viewport scenes on a native GPU adapter without owning a window or surface.
#[derive(Debug)]
pub struct GpuViewportRenderer {
    shared: Arc<SharedGpuState>,
    from_pool: bool,
    camera: wgpu::Buffer,
    camera_group: wgpu::BindGroup,
    grid: wgpu::Buffer,
    grid_group: wgpu::BindGroup,
    mesh_instances: wgpu::Buffer,
    line_instances: wgpu::Buffer,
    uploads: StagingBelt,
    target: Option<RenderTarget>,
    view_target: Option<ViewTarget>,
    pending_readback: Option<PendingReadback>,
    parts: Vec<RigidPartInstance>,
    lines: Vec<LineSegmentVertex>,
    mesh_bytes: Vec<u8>,
    line_bytes: Vec<u8>,
    uniform_bytes: Vec<u8>,
    draws: Vec<Draw>,
}

impl Drop for GpuViewportRenderer {
    fn drop(&mut self) {
        if !self.from_pool {
            return;
        }
        let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
        // Keep a 3-second grace reference when the last renderer drops so back-to-back
        // onboarding step transitions reuse the warm device, while closing the preview
        // releases all GPU/VRAM allocations once idle.
        let keepalive_ref = usize::from(
            pool.keepalive
                .as_ref()
                .is_some_and(|(ka, _)| Arc::ptr_eq(ka, &self.shared)),
        );
        if Arc::strong_count(&self.shared) <= 1 + keepalive_ref {
            pool.keepalive = Some((
                Arc::clone(&self.shared),
                Instant::now() + IDLE_GPU_RELEASE_GRACE,
            ));
            ensure_reaper_locked(&mut pool);
        }
    }
}

impl GpuViewportRenderer {
    /// Creates a lightweight renderer backed by the process-shared GPU device and uploaded meshes.
    ///
    /// # Errors
    /// Returns an error if no native adapter is available or device setup fails.
    pub fn new_shared() -> Result<Self, String> {
        let shared = shared_gpu_state_blocking()?;
        Ok(Self::from_shared(shared, true))
    }

    /// Acquires a shared GPU renderer without blocking the UI thread.
    ///
    /// Returns `Some(Ok(renderer))` immediately when the shared device is warm, `Some(Err(..))`
    /// if GPU initialization permanently failed, or `None` while initializing asynchronously on
    /// a background thread (invoking `on_ready` once finished).
    pub fn try_new_shared_nonblocking(
        on_ready: impl FnOnce() + Send + 'static,
    ) -> Option<Result<Self, String>> {
        let mut pool = gpu_pool().lock().expect("viewport GPU pool poisoned");
        if let Some(shared) = pool.weak.upgrade() {
            pool.keepalive = None;
            drop(pool);
            return Some(Ok(Self::from_shared(shared, true)));
        }
        if let Some(error) = &pool.failed {
            return Some(Err(error.clone()));
        }
        pool.waiters.push(Box::new(on_ready));
        start_async_gpu_init_locked(&mut pool);
        None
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
        Ok(Self::from_shared(shared, false))
    }

    fn from_shared(shared: Arc<SharedGpuState>, from_pool: bool) -> Self {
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
        let line_size = LINE_INSTANCE_BYTES * BONE_COUNT * (1 + MAX_MOUNT_PRIMITIVES);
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
            from_pool,
            camera,
            camera_group,
            grid,
            grid_group,
            mesh_instances,
            line_instances,
            uploads,
            target: None,
            view_target: None,
            pending_readback: None,
            parts: Vec::with_capacity(BONE_COUNT),
            lines: Vec::with_capacity(2 * BONE_COUNT),
            mesh_bytes: Vec::with_capacity(mesh_size),
            line_bytes: Vec::with_capacity(line_size),
            uniform_bytes: Vec::with_capacity(CAMERA_BYTES),
            draws: Vec::with_capacity(mesh_size / MESH_INSTANCE_BYTES),
        }
    }

    /// Underlying `wgpu::Device` for zero-copy native surface interop.
    #[must_use]
    pub fn device(&self) -> &wgpu::Device {
        &self.shared.device
    }

    /// Underlying `wgpu::Queue` for zero-copy native surface interop.
    #[must_use]
    pub fn queue(&self) -> &wgpu::Queue {
        &self.shared.queue
    }

    /// Monotonic identity of the underlying shared GPU state, used by interop surfaces to detect
    /// when [`SharedGpuState`] was released and recreated on a new `wgpu::Device` without risking
    /// heap allocator ABA address reuse.
    #[must_use]
    pub fn shared_device_id(&self) -> u64 {
        self.shared.id
    }

    /// Drops transient per-viewport MSAA, depth, resolve, and readback GPU allocations and polls
    /// `wgpu` non-blockingly to reclaim completed blocks while keeping pipelines live.
    pub fn release_targets(&mut self) {
        let had_pending = self.clear_pending_readback();
        let had_targets =
            self.target.take().is_some() | self.view_target.take().is_some() | had_pending;
        if had_targets {
            let _ = self.shared.device.poll(wgpu::PollType::Poll);
        }
    }

    /// Returns whether an asynchronous GPU readback is currently in flight.
    #[must_use]
    pub fn has_pending_readback(&self) -> bool {
        self.pending_readback.is_some()
    }

    /// Non-blockingly polls any in-flight GPU readback and unpacks its RGBA pixels into `frame`
    /// when complete. Readbacks whose generation no longer matches `expected_generation` are
    /// discarded without touching `frame`.
    ///
    /// # Errors
    /// Returns an error if polling the device, mapping the readback buffer, or growing `frame`
    /// fails.
    pub fn poll_readback_into(
        &mut self,
        expected_generation: u64,
        frame: &mut RgbaFrame,
    ) -> Result<ReadbackPoll, String> {
        let Some(pending) = self.pending_readback.as_ref() else {
            return Ok(ReadbackPoll::Idle);
        };
        if let Err(error) = self.shared.device.poll(wgpu::PollType::Poll) {
            if let Some(pending) = self.pending_readback.take() {
                self.recycle_readback_buffer(pending, false);
            }
            return Err(format!("poll viewport readback: {error}"));
        }
        if pending.generation != expected_generation {
            let pending = self.pending_readback.take().expect("checked pending");
            let mapped = pending_is_mapped(&pending);
            self.recycle_readback_buffer(pending, mapped);
            return Ok(ReadbackPoll::DiscardedStale);
        }
        let status = pending
            .status
            .lock()
            .expect("viewport readback lock poisoned")
            .take();
        let Some(result) = status else {
            return Ok(ReadbackPoll::Pending);
        };
        let pending = self.pending_readback.take().expect("checked pending");
        self.unpack_completed_readback(pending, result, frame)?;
        Ok(ReadbackPoll::Ready)
    }

    /// Submits a skeleton render and asynchronous readback without blocking on GPU completion.
    ///
    /// Returns `Ok(false)` if a readback is already in flight or if `target` has zero area.
    ///
    /// # Errors
    /// Returns an error if target resources cannot be allocated.
    pub fn submit_skeleton_rgba(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        generation: u64,
    ) -> Result<bool, String> {
        if self.pending_readback.is_some() || !self.prepare_offscreen(target)? {
            return Ok(false);
        }
        self.encode_skeleton_scene(pose, user_height_m, style, camera.position());
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.submit_readback(projection, target, Floor::Radial([x, z]), generation)?;
        Ok(true)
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
        self.clear_pending_readback();
        if !self.prepare(target, frame)? {
            return Ok(());
        }
        self.encode_skeleton_scene(pose, user_height_m, style, camera.position());
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.render(projection, target, Floor::Radial([x, z]), frame)
    }

    /// Renders skeleton scene directly into a `Bgra8Unorm` texture view with premultiplied sRGB
    /// output, avoiding all GPU-to-CPU readback and CPU pixel conversions.
    ///
    /// # Errors
    /// Returns an error if auxiliary MSAA/depth attachments cannot be created.
    pub fn render_skeleton_to_bgra_view(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        color_output: &wgpu::TextureView,
    ) -> Result<(), String> {
        if !self.prepare_view(target)? {
            return Ok(());
        }
        self.encode_skeleton_scene(pose, user_height_m, style, camera.position());
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.render_to_bgra_view(projection, target, Floor::Radial([x, z]), color_output)
    }

    fn encode_skeleton_scene(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        eye: Vec3,
    ) {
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
        draw_mounts(pose, user_height_m, eye, |primitive, color| {
            let (start, end, end_color, radius) = match primitive {
                MountPrimitive::Stroke([a, b], radius) => (a, b, color.linear, radius),
                MountPrimitive::Triangle([a, b, [x, y, z]]) => (a, b, [x, y, z, 0.0], -1.0),
            };
            append_floats(&mut self.line_bytes, start);
            append_floats(&mut self.line_bytes, end);
            append_floats(&mut self.line_bytes, color.linear);
            append_floats(&mut self.line_bytes, end_color);
            append_floats(&mut self.line_bytes, [radius]);
        });
    }

    /// Submits an IMU render and asynchronous readback without blocking on GPU completion.
    ///
    /// Returns `Ok(false)` if a readback is already in flight or if `target` has zero area.
    ///
    /// # Errors
    /// Returns an error if target resources cannot be allocated.
    pub fn submit_imu_rgba(
        &mut self,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        generation: u64,
    ) -> Result<bool, String> {
        if self.pending_readback.is_some() || !self.prepare_offscreen(target)? {
            return Ok(false);
        }
        let projection = self.encode_imu_scene(telemetry, model, camera, target);
        self.submit_readback(projection, target, Floor::Imu, generation)?;
        Ok(true)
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
        self.clear_pending_readback();
        if !self.prepare(target, frame)? {
            return Ok(());
        }
        let projection = self.encode_imu_scene(telemetry, model, camera, target);
        self.render(projection, target, Floor::Imu, frame)
    }

    /// Renders the IMU scene directly into a `Bgra8Unorm` texture view with premultiplied sRGB
    /// output, avoiding all GPU-to-CPU readback and CPU pixel conversions.
    ///
    /// # Errors
    /// Returns an error if auxiliary MSAA/depth attachments cannot be created.
    pub fn render_imu_to_bgra_view(
        &mut self,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        color_output: &wgpu::TextureView,
    ) -> Result<(), String> {
        if !self.prepare_view(target)? {
            return Ok(());
        }
        let projection = self.encode_imu_scene(telemetry, model, camera, target);
        self.render_to_bgra_view(projection, target, Floor::Imu, color_output)
    }

    fn encode_imu_scene(
        &mut self,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
    ) -> Mat4 {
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
        for arrow in [
            telemetry.acceleration_arrow(),
            telemetry.magnetometer_arrow(),
        ]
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
        math::view_projection(&lens, camera.view_matrix())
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

    /// Returns the MSAA sample count currently allocated for the active offscreen or shared target.
    #[must_use]
    pub fn active_sample_count(&self) -> Option<u32> {
        self.target
            .as_ref()
            .map(|target| target.sample_count)
            .or_else(|| self.view_target.as_ref().map(|target| target.sample_count))
    }

    /// Returns whether a GPU-to-CPU readback staging buffer is currently allocated or in flight.
    #[must_use]
    pub fn has_readback_buffer(&self) -> bool {
        self.pending_readback.is_some()
            || self
                .target
                .as_ref()
                .is_some_and(|target| target.readback.is_some())
    }

    fn clear_pending_readback(&mut self) -> bool {
        let Some(pending) = self.pending_readback.take() else {
            return false;
        };
        if pending_is_mapped(&pending) {
            pending.buffer.unmap();
        }
        drop(pending);
        true
    }

    fn recycle_readback_buffer(&mut self, pending: PendingReadback, mapped: bool) {
        if mapped {
            pending.buffer.unmap();
            if let Some(target) = self.target.as_mut()
                && target.size == pending.size
                && target.readback.is_none()
            {
                target.readback = Some(pending.buffer);
            }
        }
    }

    fn unpack_completed_readback(
        &mut self,
        pending: PendingReadback,
        result: Result<(), wgpu::BufferAsyncError>,
        frame: &mut RgbaFrame,
    ) -> Result<(), String> {
        if let Err(error) = result {
            self.recycle_readback_buffer(pending, false);
            return Err(format!("map viewport readback: {error}"));
        }
        let bytes = (u64::from(pending.size.width) * u64::from(pending.size.height) * 4) as usize;
        if bytes > frame.pixels.capacity()
            && let Err(error) = frame.pixels.try_reserve_exact(bytes - frame.pixels.len())
        {
            self.recycle_readback_buffer(pending, true);
            return Err(error.to_string());
        }
        {
            let rgba = match pending.buffer.slice(..).get_mapped_range() {
                Ok(view) => view,
                Err(error) => {
                    self.recycle_readback_buffer(pending, true);
                    return Err(format!("access viewport readback: {error}"));
                }
            };
            unpack_rows(
                &rgba,
                (pending.size.width * 4) as usize,
                pending.padded_row as usize,
                &mut frame.pixels,
            );
        }
        frame.width = pending.size.width;
        frame.height = pending.size.height;
        self.recycle_readback_buffer(pending, true);
        Ok(())
    }

    fn prepare_offscreen(&mut self, spec: ViewportTargetSpec) -> Result<bool, String> {
        if spec.width == 0 || spec.height == 0 {
            return Ok(false);
        }
        self.view_target = None;
        let size = extent(spec.width, spec.height);
        let sample_count = ViewportMemoryBudget::default().sample_count_for(
            spec.width,
            spec.height,
            self.shared.sample_count,
            ViewportRenderPath::OffscreenReadback,
        );
        if self
            .target
            .as_ref()
            .is_none_or(|target| target.size != size || target.sample_count != sample_count)
        {
            self.clear_pending_readback();
            self.target = Some(RenderTarget::new(&self.shared.device, size, sample_count)?);
        }
        self.mesh_bytes.clear();
        self.line_bytes.clear();
        self.draws.clear();
        Ok(true)
    }

    fn prepare(&mut self, spec: ViewportTargetSpec, frame: &mut RgbaFrame) -> Result<bool, String> {
        if !self.prepare_offscreen(spec)? {
            frame.width = spec.width;
            frame.height = spec.height;
            frame.pixels.clear();
            return Ok(false);
        }
        let bytes = (u64::from(spec.width) * u64::from(spec.height) * 4) as usize;
        if bytes > frame.pixels.capacity() {
            frame
                .pixels
                .try_reserve_exact(bytes - frame.pixels.len())
                .map_err(|error| error.to_string())?;
        }
        Ok(true)
    }

    fn prepare_view(&mut self, spec: ViewportTargetSpec) -> Result<bool, String> {
        if spec.width == 0 || spec.height == 0 {
            return Ok(false);
        }
        self.clear_pending_readback();
        self.target = None;
        let size = extent(spec.width, spec.height);
        let sample_count = ViewportMemoryBudget::default().sample_count_for(
            spec.width,
            spec.height,
            self.shared.bgra_sample_count,
            ViewportRenderPath::SharedOutput { slots: 3 },
        );
        if self
            .view_target
            .as_ref()
            .is_none_or(|target| target.size != size || target.sample_count != sample_count)
        {
            self.view_target = Some(ViewTarget::new(&self.shared.device, size, sample_count)?);
        }
        self.mesh_bytes.clear();
        self.line_bytes.clear();
        self.draws.clear();
        Ok(true)
    }

    fn upload_scene_buffers(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
    ) {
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
            [
                spec.width as f32,
                spec.height as f32,
                scale,
                line_half_width,
            ],
        );
        stage(
            &mut self.uploads,
            encoder,
            &self.camera,
            &self.uniform_bytes,
        );
        if let Floor::Radial(center) = floor {
            self.uniform_bytes.clear();
            append_floats(&mut self.uniform_bytes, center);
            stage(&mut self.uploads, encoder, &self.grid, &self.uniform_bytes);
        }
        stage(
            &mut self.uploads,
            encoder,
            &self.mesh_instances,
            &self.mesh_bytes,
        );
        stage(
            &mut self.uploads,
            encoder,
            &self.line_instances,
            &self.line_bytes,
        );
    }

    fn record_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &Pipelines,
        color_view: &wgpu::TextureView,
        resolve_target: Option<&wgpu::TextureView>,
        depth_view: &wgpu::TextureView,
        floor: Floor,
    ) {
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
                view: depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.camera_group, &[]);
        self.draw_meshes(&mut pass, pipelines);
        match floor {
            Floor::Radial(_) => {
                pass.set_pipeline(&pipelines.grid);
                pass.set_bind_group(1, &self.grid_group, &[]);
                pass.draw(0..6, 0..1);
            }
            Floor::Imu => {
                pass.set_pipeline(&pipelines.line);
                pass.set_vertex_buffer(0, self.shared.imu_floor.slice(..));
                pass.draw(0..6, 0..self.shared.imu_floor_segments);
            }
        }
        if !self.line_bytes.is_empty() {
            pass.set_pipeline(&pipelines.line);
            pass.set_vertex_buffer(0, self.line_instances.slice(..));
            pass.draw(
                0..6,
                0..(self.line_bytes.len() / LINE_INSTANCE_BYTES) as u32,
            );
        }
    }

    fn submit_readback(
        &mut self,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
        generation: u64,
    ) -> Result<(), String> {
        let mut encoder =
            self.shared
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("SlimeVR viewport frame"),
                });
        self.upload_scene_buffers(&mut encoder, projection, spec, floor);
        let (readback, size, padded_row) = {
            let target = self
                .target
                .as_mut()
                .expect("nonempty viewport target was prepared");
            (
                target.take_or_alloc_readback(&self.shared.device),
                target.size,
                target.padded_row,
            )
        };
        let target = self
            .target
            .as_ref()
            .expect("nonempty viewport target was prepared");
        let (color_view, resolve_target) = match &target.msaa_color_view {
            Some(msaa_view) => (msaa_view, Some(&target.color_view)),
            None => (&target.color_view, None),
        };
        self.record_pass(
            &mut encoder,
            self.shared.pipelines_for(target.sample_count),
            color_view,
            resolve_target,
            &target.depth_view,
            floor,
        );
        encoder.copy_texture_to_buffer(
            target.color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.uploads.finish();
        self.shared.queue.submit([encoder.finish()]);
        self.uploads.recall();
        let status: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> = Arc::default();
        let status_cb = Arc::clone(&status);
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                *status_cb.lock().expect("viewport readback lock poisoned") = Some(result);
            });
        let _ = self.shared.device.poll(wgpu::PollType::Poll);
        self.pending_readback = Some(PendingReadback {
            generation,
            size,
            padded_row,
            buffer: readback,
            status,
        });
        Ok(())
    }

    fn render(
        &mut self,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
        frame: &mut RgbaFrame,
    ) -> Result<(), String> {
        self.submit_readback(projection, spec, floor, 0)?;
        if let Err(error) = self.shared.device.poll(wgpu::PollType::wait_indefinitely()) {
            if let Some(pending) = self.pending_readback.take() {
                self.recycle_readback_buffer(pending, false);
            }
            return Err(format!("poll viewport readback: {error}"));
        }
        let pending = self
            .pending_readback
            .take()
            .expect("pending readback was just submitted");
        let result = pending
            .status
            .lock()
            .expect("viewport readback lock poisoned")
            .take()
            .ok_or("viewport readback callback was not delivered")?;
        self.unpack_completed_readback(pending, result, frame)
    }

    fn render_to_bgra_view(
        &mut self,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
        color_output: &wgpu::TextureView,
    ) -> Result<(), String> {
        let mut encoder =
            self.shared
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("SlimeVR viewport shared frame"),
                });
        self.upload_scene_buffers(&mut encoder, projection, spec, floor);
        let target = self
            .view_target
            .as_ref()
            .expect("nonempty shared viewport target was prepared");
        let pipelines = self.shared.bgra_pipelines_for(target.sample_count);
        let (color_view, resolve_target) = match &target.msaa_color_view {
            Some(msaa_view) => (msaa_view, Some(color_output)),
            None => (color_output, None),
        };
        self.record_pass(
            &mut encoder,
            pipelines,
            color_view,
            resolve_target,
            &target.depth_view,
            floor,
        );
        self.uploads.finish();
        self.shared.queue.submit([encoder.finish()]);
        self.uploads.recall();
        let _ = self.shared.device.poll(wgpu::PollType::Poll);
        Ok(())
    }

    fn draw_meshes(&self, pass: &mut wgpu::RenderPass<'_>, pipelines: &Pipelines) {
        if self.draws.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.shared.geometry.vertices.slice(..));
        pass.set_vertex_buffer(1, self.mesh_instances.slice(..));
        pass.set_index_buffer(
            self.shared.geometry.indices.slice(..),
            wgpu::IndexFormat::Uint32,
        );
        let mut winding = None;
        let mut bound_material = None;
        for draw in &self.draws {
            let primitive = &self.shared.geometry.primitives[draw.primitive];
            if winding != Some(draw.winding) {
                pass.set_pipeline(&pipelines.mesh[draw.winding as usize]);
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

fn pending_is_mapped(pending: &PendingReadback) -> bool {
    pending
        .status
        .lock()
        .expect("viewport readback lock poisoned")
        .as_ref()
        .is_some_and(Result::is_ok)
}

fn request_adapter() -> Result<wgpu::Adapter, String> {
    let options = wgpu::RequestAdapterOptions::default();
    let is_unstable_dzn = |adapter: &wgpu::Adapter| {
        let info = adapter.get_info();
        info.driver.eq_ignore_ascii_case("Dozen")
            || info.driver_info.to_ascii_lowercase().contains("dzn")
    };
    // On Windows, prefer Direct3D 12 alone first so wgpu does not load Vulkan ICDs
    // alongside NSH's Direct3D 11 device and so DX12 <-> D3D11 shared textures match.
    let candidates: &[wgpu::Backends] = if let Some(env_backends) = wgpu::Backends::from_env() {
        return request_from_backends(&[env_backends], &options, is_unstable_dzn);
    } else if cfg!(target_os = "windows") {
        &[wgpu::Backends::DX12, wgpu::Backends::all()]
    } else {
        &[wgpu::Backends::all()]
    };
    request_from_backends(candidates, &options, is_unstable_dzn)
}

fn request_from_backends(
    candidates: &[wgpu::Backends],
    options: &wgpu::RequestAdapterOptions<'_, '_>,
    is_unstable_dzn: impl Fn(&wgpu::Adapter) -> bool,
) -> Result<wgpu::Adapter, String> {
    let mut last_error = String::from("no GPU backends configured");
    for (index, &backends) in candidates.iter().enumerate() {
        let is_last = index + 1 == candidates.len();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::empty().with_env(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        match block_on(instance.request_adapter(options)) {
            Ok(adapter) if !is_unstable_dzn(&adapter) => {
                // On Windows pass 0 (DX12 only), skip software WARP so hardware Vulkan/GL
                // still gets a chance before falling back to software.
                if is_last
                    || !cfg!(target_os = "windows")
                    || adapter.get_info().device_type != wgpu::DeviceType::Cpu
                {
                    return Ok(adapter);
                }
            }
            Ok(_) => {}
            Err(err) => {
                last_error = err.to_string();
            }
        }
        if is_last {
            return block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                force_fallback_adapter: true,
                ..*options
            }))
            .map_err(|fallback| format!("no conformant viewport GPU adapter: {fallback}"));
        }
    }
    Err(format!("no conformant viewport GPU adapter: {last_error}"))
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

#[allow(clippy::too_many_arguments, reason = "internal pipeline factory")]
fn pipeline(
    device: &wgpu::Device,
    label: &str,
    shader: &wgpu::ShaderModule,
    fs_entry: &str,
    target_format: wgpu::TextureFormat,
    layout: &wgpu::PipelineLayout,
    vertex_buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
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
            entry_point: Some(fs_entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: target_format,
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
        append_floats(bytes, [0.0]);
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
    fn tracker_mounts_render_in_both_styles() {
        use slimevr_domain::Bone::*;

        let export = std::env::var_os("SLIMEVR_MOUNT_PREVIEW_DIR");
        let Ok(adapter) = request_adapter() else {
            assert!(export.is_none(), "preview export requires a GPU adapter");
            return;
        };
        let assets = ViewportAssets::load_bundled().expect("decode viewport assets");
        let mut renderer = GpuViewportRenderer::from_adapter(&assets, &adapter).expect("renderer");
        let mut pose = crate::guide::GuideMotion::Stand.sample(0.0);
        for (bone, yaw) in [
            (UpperChest, 180.0),
            (Hip, 0.0),
            (LeftUpperArm, 90.0),
            (RightUpperArm, -90.0),
            (LeftUpperLeg, 120.0),
            (RightUpperLeg, -120.0),
            (LeftLowerLeg, 90.0),
            (RightLowerLeg, -90.0),
            (LeftFoot, 180.0),
            (RightFoot, 180.0),
        ] {
            pose.mounts[bone.index()] = Some(yaw);
        }
        let target = ViewportTargetSpec {
            width: 480,
            height: 540,
            scale_factor: 1.0,
        };
        let mut camera = OrbitCamera::default();
        let mut frame = RgbaFrame::default();
        camera.on_pinch(0.9);
        for view in ["home", "reverse", "instep", "lying"] {
            if export.is_none() && matches!(view, "reverse" | "lying") {
                continue;
            }
            if view == "instep" {
                pose.mounts[RightFoot.index()] = Some(0.0);
                camera = OrbitCamera::default();
                camera.on_orbit(-0.04, -0.059, 1.0);
                camera.on_pan(0.0, -0.4, 1.0);
                camera.on_orbit(0.0, 0.045, 1.0);
                camera.on_pinch(4.0);
            }
            if view == "lying" {
                use slimevr_domain::{Rotation, Vector, WorldSpace};
                let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                    Vector::X,
                    std::f32::consts::FRAC_PI_2,
                );
                for state in &mut pose.bones {
                    for point in [&mut state.head, &mut state.tail] {
                        let [x, y, z] = point.0;
                        point.0 = [x, 0.8 - z, y - 0.8];
                    }
                    state.output_orientation = turn * state.output_orientation;
                }
                camera = OrbitCamera::default();
                camera.on_pinch(0.9);
                camera.on_orbit(0.08, 0.01, 1.0);
            }
            for style in [SkeletonStyle::RigidMesh, SkeletonStyle::LineSegments] {
                renderer
                    .render_skeleton_rgba_into(&pose, 0.0, style, &camera, target, &mut frame)
                    .expect("draw mounted trackers");
                let pixels = frame.pixels.as_chunks::<4>().0;
                assert!(
                    pixels.iter().any(|&[r, g, b, a]| {
                        (72..=76).contains(&r) && (229..=233).contains(&g) && b >= 253 && a == 255
                    }),
                    "missing device up arrow in {style:?}"
                );
                let has_face = |face: [u8; 4]| {
                    pixels
                        .iter()
                        .any(|pixel| pixel.iter().zip(face).all(|(&a, b)| a.abs_diff(b) <= 2))
                };
                assert!(
                    has_face([232, 240, 248, 255]),
                    "missing lid in {view} {style:?}"
                );
                // At full-body scale both outlines can blend into the thin side wall.
                if view == "instep" {
                    assert!(
                        has_face([97, 123, 155, 255]),
                        "missing side wall in {style:?}"
                    );
                }
                assert!(
                    pixels.iter().any(|&[r, g, b, a]| {
                        r >= 253 && (207..=211).contains(&g) && (69..=73).contains(&b) && a == 255
                    }),
                    "missing direction in {style:?}"
                );
                if let Some(dir) = &export {
                    let path = std::path::Path::new(dir).join(format!("{view}-{style:?}.png"));
                    let file = std::fs::File::create(path).expect("preview output");
                    let mut encoder = png::Encoder::new(file, frame.width, frame.height);
                    encoder.set_color(png::ColorType::Rgba);
                    encoder
                        .write_header()
                        .unwrap()
                        .write_image_data(&frame.pixels)
                        .unwrap();
                }
            }
            camera.on_orbit(0.5, 0.0, 1.0);
        }

        pose.mounts.fill(Some(45.0));
        let capacity = renderer.line_bytes.capacity();
        renderer
            .render_skeleton_rgba_into(
                &pose,
                0.0,
                SkeletonStyle::LineSegments,
                &camera,
                target,
                &mut frame,
            )
            .expect("draw all bones with mounts");
        assert_eq!(renderer.line_bytes.capacity(), capacity);
    }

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

    #[test]
    fn bgra_view_pipeline_renders_premultiplied_skeleton_and_imu_without_readback_target() {
        let mut renderer = GpuViewportRenderer::new_shared().expect("shared gpu renderer");
        let target = ViewportTargetSpec {
            width: 80,
            height: 64,
            scale_factor: 1.5,
        };
        let out_tex = texture(
            renderer.device(),
            "test bgra output",
            extent(target.width, target.height),
            1,
            BGRA_VIEW_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let out_view = out_tex.create_view(&Default::default());
        let pose = t_pose();
        renderer
            .render_skeleton_to_bgra_view(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &OrbitCamera::default(),
                target,
                &out_view,
            )
            .expect("render skeleton to bgra view");
        assert!(
            renderer.target.is_none(),
            "readback target must not be allocated"
        );

        let padded_row = (target.width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = buffer(
            renderer.device(),
            "test bgra verify",
            u64::from(padded_row) * u64::from(target.height),
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
        let mut encoder = renderer
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: None,
                },
            },
            extent(target.width, target.height),
        );
        renderer.queue().submit([encoder.finish()]);
        let slice = readback.slice(..);
        let status: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> = Arc::default();
        let status_cb = Arc::clone(&status);
        slice.map_async(wgpu::MapMode::Read, move |res| {
            *status_cb.lock().unwrap() = Some(res);
        });
        renderer
            .device()
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll test readback");
        status
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .expect("map test readback");
        let mapped = slice.get_mapped_range().expect("access test readback");
        let mut opaque_count = 0;
        let mut premul_valid = true;
        for row in mapped.chunks_exact(padded_row as usize) {
            for &[b, g, r, a] in row[..(target.width * 4) as usize].as_chunks::<4>().0 {
                if a == 255 {
                    opaque_count += 1;
                }
                // Premultiplied invariant: each channel <= alpha + 1 rounding ulp.
                if b > a.saturating_add(1) || g > a.saturating_add(1) || r > a.saturating_add(1) {
                    premul_valid = false;
                }
            }
        }
        drop(mapped);
        readback.unmap();
        assert!(
            opaque_count > 20,
            "expected opaque painted mesh pixels in bgra view"
        );
        assert!(
            premul_valid,
            "expected premultiplied BGRA channels <= alpha"
        );

        // Verify pose visual diff suppresses sub-pixel noise and detects real bone motion.
        let mut noisy = pose;
        noisy.sequence += 100;
        noisy.bones[0].head.0[1] += 1e-5;
        assert!(pose.visually_matches(&noisy));
        let mut moved = pose;
        moved.sequence += 101;
        moved.bones[0].head.0[1] += 0.01;
        assert!(!pose.visually_matches(&moved));
    }

    #[test]
    fn release_targets_frees_scratch_attachments_and_tracks_device_identity() {
        let mut shared_a = GpuViewportRenderer::new_shared().expect("shared gpu a");
        let shared_b = GpuViewportRenderer::new_shared().expect("shared gpu b");
        assert_eq!(shared_a.shared_device_id(), shared_b.shared_device_id());

        let assets = ViewportAssets::load_bundled().expect("bundled assets");
        let separate = GpuViewportRenderer::new_headless(&assets).expect("headless gpu");
        assert_ne!(shared_a.shared_device_id(), separate.shared_device_id());

        let pose = t_pose();
        let mut frame = RgbaFrame::default();
        shared_a
            .render_skeleton_rgba_into(
                &pose,
                1.72,
                SkeletonStyle::RigidMesh,
                &OrbitCamera::default(),
                ViewportTargetSpec {
                    width: 96,
                    height: 96,
                    scale_factor: 1.0,
                },
                &mut frame,
            )
            .expect("initial render");
        assert!(shared_a.target.is_some());

        shared_a.release_targets();
        assert!(shared_a.target.is_none());
        assert!(shared_a.view_target.is_none());

        // Resizing while paused must still render on the GPU cleanly after scratch release.
        shared_a
            .render_skeleton_rgba_into(
                &pose,
                1.72,
                SkeletonStyle::RigidMesh,
                &OrbitCamera::default(),
                ViewportTargetSpec {
                    width: 128,
                    height: 96,
                    scale_factor: 1.0,
                },
                &mut frame,
            )
            .expect("resized render after release_targets");
        assert_eq!((frame.width, frame.height), (128, 96));
    }

    #[test]
    fn warm_pool_acquires_nonblocking_on_first_frame_and_retains_grace_window() {
        let warm = GpuViewportRenderer::new_shared().expect("initial shared gpu");
        let warm_id = warm.shared_device_id();
        drop(warm);

        // Within the 3s grace window (e.g. Home -> Body Proportions tab switch),
        // try_new_shared_nonblocking must succeed synchronously on Frame 1 with zero async wait.
        let callback_fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cb_flag = Arc::clone(&callback_fired);
        let immediate = GpuViewportRenderer::try_new_shared_nonblocking(move || {
            cb_flag.store(true, Ordering::SeqCst);
        });
        let mut renderer = immediate
            .expect("warm GpuPool must return Some immediately without spawning async init")
            .expect("warm GpuPool renderer must be Ok");
        assert!(!callback_fired.load(Ordering::SeqCst));
        assert_eq!(renderer.shared_device_id(), warm_id);

        let pose = t_pose();
        let mut frame = RgbaFrame::default();
        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.72,
                SkeletonStyle::RigidMesh,
                &OrbitCamera::new(crate::CameraPreset::ScaledProportions, 1.72),
                ViewportTargetSpec {
                    width: 96,
                    height: 96,
                    scale_factor: 1.0,
                },
                &mut frame,
            )
            .expect("first frame renders shaded RigidMesh directly");
        assert_eq!((frame.width, frame.height), (96, 96));
    }

    #[test]
    fn nonblocking_readback_enforces_single_in_flight_and_discards_stale_generation() {
        let mut renderer = GpuViewportRenderer::new_shared().expect("shared gpu renderer");
        let target = ViewportTargetSpec {
            width: 84,
            height: 72,
            scale_factor: 1.0,
        };
        let pose = t_pose();
        let camera = OrbitCamera::default();
        let mut frame = RgbaFrame::default();

        assert_eq!(
            renderer
                .poll_readback_into(1, &mut frame)
                .expect("idle poll"),
            ReadbackPoll::Idle
        );
        assert!(
            renderer
                .submit_skeleton_rgba(&pose, 1.7, SkeletonStyle::RigidMesh, &camera, target, 1,)
                .expect("submit gen 1")
        );
        assert!(renderer.has_pending_readback());
        assert!(
            !renderer
                .submit_skeleton_rgba(&pose, 1.7, SkeletonStyle::RigidMesh, &camera, target, 1,)
                .expect("reject duplicate in-flight submit"),
            "second submit must return Ok(false) while readback is in flight"
        );

        let mut poll = ReadbackPoll::Pending;
        for _ in 0..200 {
            poll = renderer
                .poll_readback_into(1, &mut frame)
                .expect("poll gen 1");
            if poll != ReadbackPoll::Pending {
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(poll, ReadbackPoll::Ready);
        assert!(!renderer.has_pending_readback());
        assert_eq!(
            (frame.width, frame.height, frame.pixels.len()),
            (84, 72, 84 * 72 * 4)
        );
        let skeleton_pixels = frame.pixels.clone();

        // Submit generation 2, then poll as generation 3 so stale result is discarded without
        // mutating `frame`, and generation 3 can immediately submit.
        let telemetry = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [0.0, 9.81, 0.0],
            mag_ut: [25.0, 0.0, 15.0],
            model_kind: ImuModelKind::OfficialTracker,
            show_accel: true,
            show_mag: true,
        };
        assert!(
            renderer
                .submit_imu_rgba(
                    &telemetry,
                    ImuModelKind::OfficialTracker,
                    &camera,
                    target,
                    2
                )
                .expect("submit gen 2")
        );
        assert_eq!(
            renderer
                .poll_readback_into(3, &mut frame)
                .expect("discard stale gen 2"),
            ReadbackPoll::DiscardedStale
        );
        assert!(!renderer.has_pending_readback());
        assert_eq!(frame.pixels, skeleton_pixels);

        assert!(
            renderer
                .submit_imu_rgba(&telemetry, ImuModelKind::Butterfly, &camera, target, 3)
                .expect("submit gen 3 after stale discard")
        );
        let mut poll = ReadbackPoll::Pending;
        for _ in 0..200 {
            poll = renderer
                .poll_readback_into(3, &mut frame)
                .expect("poll gen 3");
            if poll != ReadbackPoll::Pending {
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(poll, ReadbackPoll::Ready);
        assert_ne!(frame.pixels, skeleton_pixels);

        // `release_targets()` must cancel any pending readback cleanly.
        assert!(
            renderer
                .submit_skeleton_rgba(&pose, 1.7, SkeletonStyle::LineSegments, &camera, target, 4)
                .expect("submit gen 4")
        );
        assert!(renderer.has_pending_readback());
        renderer.release_targets();
        assert!(!renderer.has_pending_readback());
        assert_eq!(
            renderer
                .poll_readback_into(4, &mut frame)
                .expect("idle after release_targets"),
            ReadbackPoll::Idle
        );
    }

    #[test]
    fn memory_budget_adapts_msaa_skips_readback_on_shared_view_and_resumes_cleanly() {
        let mut renderer = GpuViewportRenderer::new_shared().expect("shared GPU renderer");
        let pose = t_pose();
        let camera = OrbitCamera::new(crate::CameraPreset::DesktopSidebar, 1.7);

        // Small offscreen target uses adapter MSAA (4x when supported) and allocates readback.
        let small = ViewportTargetSpec {
            width: 128,
            height: 128,
            scale_factor: 1.0,
        };
        let mut frame = RgbaFrame::default();
        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &camera,
                small,
                &mut frame,
            )
            .expect("render small offscreen");
        assert_eq!(
            renderer.active_sample_count(),
            Some(renderer.sample_count())
        );
        assert!(renderer.has_readback_buffer());
        let baseline_pixels = frame.pixels.clone();

        // Large offscreen target (>48 MiB at 4x) adapts down to 1x MSAA to stay within budget.
        let large = ViewportTargetSpec {
            width: 1536,
            height: 1024,
            scale_factor: 2.0,
        };
        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &camera,
                large,
                &mut frame,
            )
            .expect("render large offscreen at 1x");
        assert_eq!(renderer.active_sample_count(), Some(1));
        assert!(renderer.has_readback_buffer());

        // Shared BGRA view path must not allocate any readback staging buffer, and also adapts MSAA.
        let shared_tex = renderer.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("test shared bgra"),
            size: wgpu::Extent3d {
                width: large.width,
                height: large.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: BGRA_VIEW_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let shared_view = shared_tex.create_view(&Default::default());
        renderer
            .render_skeleton_to_bgra_view(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &camera,
                large,
                &shared_view,
            )
            .expect("render large shared bgra view at 1x");
        assert_eq!(renderer.active_sample_count(), Some(1));
        assert!(!renderer.has_readback_buffer());

        // Suspend (`release_targets`) drops all targets and readback buffers; resume recreates cleanly.
        renderer.release_targets();
        assert_eq!(renderer.active_sample_count(), None);
        assert!(!renderer.has_readback_buffer());

        renderer
            .render_skeleton_rgba_into(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                &camera,
                small,
                &mut frame,
            )
            .expect("resume render after release_targets");
        assert_eq!(
            renderer.active_sample_count(),
            Some(renderer.sample_count())
        );
        assert_eq!(frame.pixels, baseline_pixels);
    }
}
