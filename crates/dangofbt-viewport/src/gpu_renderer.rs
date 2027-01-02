//! WebGPU viewport passes for host encoders and headless RGBA readback.

use std::cell::RefCell;
use std::pin::pin;
use std::sync::{Arc, Condvar, LazyLock, Mutex, OnceLock, Weak};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use wgpu::util::{DeviceExt, StagingBelt, TextureBlitter};

use crate::assets::{TextureAsset, ViewportAssets, Wrap};
use crate::camera::OrbitCamera;
use crate::frame::{RgbaFrame, ViewportMemoryBudget, ViewportRenderPath, ViewportTargetSpec};
use crate::imu_scene::ImuTelemetryView;
use crate::math::Mat4;
use crate::scene_buffers::{
    Floor, Geometry, LINE_BUFFER_BYTES, LINE_INSTANCE_BYTES, MESH_INSTANCE_BYTES,
    MESH_VERTEX_BYTES, SceneBuffers, camera_uniform, imu_floor_bytes,
};
use crate::shaders::{LINE_SEGMENT_WGSL, RADIAL_GRID_WGSL, RIGID_MESH_WGSL};
use crate::{ImuModelKind, SkeletonStyle, StagedSkeletonPose};

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const SCRATCH_ATTACHMENT: wgpu::TextureUsages =
    wgpu::TextureUsages::RENDER_ATTACHMENT.union(wgpu::TextureUsages::TRANSIENT_ATTACHMENT);
const CAMERA_BYTES: usize = 80;
const GRID_BYTES: usize = 8;
const MESH_VERTEX_ATTRS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
const MESH_INSTANCE_ATTRS: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4,
    7 => Float32x3, 8 => Float32x3, 9 => Float32x3, 10 => Float32x4, 11 => Float32x4
];
const LINE_INSTANCE_ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4, 4 => Float32
];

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

type ReadbackSignal = (Mutex<Option<Result<(), wgpu::BufferAsyncError>>>, Condvar);

#[derive(Debug)]
struct PendingReadback {
    generation: u64,
    size: wgpu::Extent3d,
    padded_row: u32,
    buffer: wgpu::Buffer,
    submission: wgpu::SubmissionIndex,
    status: Arc<ReadbackSignal>,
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
                SCRATCH_ATTACHMENT,
            )
            .create_view(&Default::default())
        });
        let depth_view = texture(
            device,
            "viewport depth",
            size,
            sample_count,
            DEPTH_FORMAT,
            SCRATCH_ATTACHMENT,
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
    srgb_resolve: Option<(wgpu::TextureView, wgpu::TextureView)>,
}

impl ViewTarget {
    fn new(shared: &SharedGpuState, size: wgpu::Extent3d, sample_count: u32) -> Self {
        let device = &shared.device;
        // Blend and resolve premultiplied sRGB bytes in UNORM. Sampling the same bytes
        // through an sRGB view cancels the sRGB surface's automatic encoding on blit.
        let srgb_resolve = shared.blitter.as_ref().map(|_| {
            let srgb = shared.scene_format.add_srgb_suffix();
            let color = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("viewport sRGB resolve"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: shared.scene_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[srgb],
            });
            (
                color.create_view(&Default::default()),
                color.create_view(&wgpu::TextureViewDescriptor {
                    format: Some(srgb),
                    ..Default::default()
                }),
            )
        });
        let msaa_color_view = (sample_count > 1).then(|| {
            texture(
                device,
                "viewport shared msaa color",
                size,
                sample_count,
                shared.scene_format,
                SCRATCH_ATTACHMENT,
            )
            .create_view(&Default::default())
        });
        let depth_view = texture(
            device,
            "viewport shared depth",
            size,
            sample_count,
            DEPTH_FORMAT,
            SCRATCH_ATTACHMENT,
        )
        .create_view(&Default::default());
        Self {
            size,
            sample_count,
            msaa_color_view,
            depth_view,
            srgb_resolve,
        }
    }
}

#[derive(Debug)]
struct SharedGpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    host_format: Option<wgpu::TextureFormat>,
    scene_format: wgpu::TextureFormat,
    blitter: Option<TextureBlitter>,
    sample_count: u32,
    pipelines: Pipelines,
    pipelines_1x: OnceLock<Pipelines>,
    camera_layout: wgpu::BindGroupLayout,
    grid_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    geometry: Geometry,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    materials: Vec<wgpu::BindGroup>,
    imu_floor: wgpu::Buffer,
    imu_floor_segments: u32,
}

impl SharedGpuState {
    fn from_adapter(assets: &ViewportAssets, adapter: &wgpu::Adapter) -> Result<Self, String> {
        let info = adapter.get_info();
        let adapter_info = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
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
            label: Some("DangoFBT viewport"),
            required_limits,
            memory_hints: wgpu::MemoryHints::Manual {
                suballocated_device_memory_block_size: (4 * MB)..(16 * MB),
            },
            ..Default::default()
        }))
        .map_err(|error| format!("request viewport device from {adapter_info}: {error}"))?;
        Self::new(assets, device, queue, None)
    }

    fn new(
        assets: &ViewportAssets,
        device: wgpu::Device,
        queue: wgpu::Queue,
        host_format: Option<wgpu::TextureFormat>,
    ) -> Result<Self, String> {
        let scene_format = host_format.map_or(COLOR_FORMAT, |format| format.remove_srgb_suffix());
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let camera_layout = uniform_layout(&device, CAMERA_BYTES);
        let grid_layout = uniform_layout(&device, GRID_BYTES);
        let material_layout = material_layout(&device);
        let blitter = host_format
            .filter(wgpu::TextureFormat::is_srgb)
            .map(|format| TextureBlitter::new(&device, format));
        let make_pipelines = |samples| {
            build_pipelines(
                &device,
                [&camera_layout, &grid_layout, &material_layout],
                scene_format,
                samples,
            )
        };
        let msaa = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipelines = make_pipelines(4);
        let (sample_count, pipelines) = if block_on(msaa.pop()).is_some() {
            (1, make_pipelines(1))
        } else {
            (4, pipelines)
        };
        let (geometry, vertex_bytes, index_bytes) = Geometry::pack(assets);
        let vertices = buffer_with_data(
            &device,
            "viewport vertices",
            wgpu::BufferUsages::VERTEX,
            &vertex_bytes,
        );
        let indices = buffer_with_data(
            &device,
            "viewport indices",
            wgpu::BufferUsages::INDEX,
            &index_bytes,
        );
        drop((vertex_bytes, index_bytes));
        let mut materials = Vec::with_capacity(1 + assets.textures.len());
        materials.push(upload_material(&device, &queue, &material_layout, None));
        materials.extend(
            assets
                .textures
                .iter()
                .map(|asset| upload_material(&device, &queue, &material_layout, Some(asset))),
        );
        let line_bytes = imu_floor_bytes();
        let imu_floor_segments = (line_bytes.len() / LINE_INSTANCE_BYTES) as u32;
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
            host_format,
            scene_format,
            blitter,
            sample_count,
            pipelines,
            pipelines_1x: OnceLock::new(),
            camera_layout,
            grid_layout,
            material_layout,
            geometry,
            vertices,
            indices,
            materials,
            imu_floor,
            imu_floor_segments,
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
                self.scene_format,
                1,
            )
        })
    }
}

fn build_pipelines(
    device: &wgpu::Device,
    [camera_layout, grid_layout, material_layout]: [&wgpu::BindGroupLayout; 3],
    target_format: wgpu::TextureFormat,
    sample_count: u32,
) -> Pipelines {
    let (fs_entry, alpha_blend) = if target_format.is_srgb() {
        ("fs_main", wgpu::BlendState::ALPHA_BLENDING)
    } else {
        (
            "fs_main_srgb_premul",
            wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        )
    };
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
    scene: SceneBuffers,
}

impl GpuViewportRenderer {
    /// Shares immutable scene resources between views on the same host device and format.
    ///
    /// # Errors
    /// Returns an error for unsupported formats, invalid assets, or pipeline setup failures.
    pub fn from_host(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, String> {
        if !matches!(
            format.remove_srgb_suffix(),
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
        ) {
            return Err(format!("unsupported viewport format: {format:?}"));
        }
        // wgpu device IDs are instance-local. NSH lends the same device reference
        // to all views of a surface on its dedicated render thread.
        thread_local! {
            static CACHE: RefCell<Vec<(usize, Weak<SharedGpuState>)>> = const { RefCell::new(Vec::new()) };
        }
        let key = std::ptr::from_ref(device).addr();
        CACHE.with_borrow_mut(|cache| {
            cache.retain(|(_, entry)| entry.strong_count() != 0);
            for (address, entry) in cache.iter() {
                if *address == key
                    && let Some(shared) = entry.upgrade()
                    && shared.host_format == Some(format)
                    && shared.device == *device
                {
                    return Ok(Self::from_shared(shared));
                }
            }
            let shared = Arc::new(SharedGpuState::new(
                &ViewportAssets::load_bundled()?,
                device.clone(),
                queue.clone(),
                Some(format),
            )?);
            cache.push((key, Arc::downgrade(&shared)));
            Ok(Self::from_shared(shared))
        })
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
        let mesh_size = MESH_INSTANCE_BYTES * shared.geometry.mesh_slots;
        let line_size = LINE_BUFFER_BYTES;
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
            scene: SceneBuffers::new(&shared.geometry),
            shared,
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

    /// Releases transient attachments and any in-flight headless readback.
    pub fn release_targets(&mut self) {
        self.clear_pending_readback();
        self.target = None;
        self.view_target = None;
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
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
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
        self.scene.skeleton(
            &self.shared.geometry,
            pose,
            user_height_m,
            style,
            camera.position(),
        );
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
        self.scene.skeleton(
            &self.shared.geometry,
            pose,
            user_height_m,
            style,
            camera.position(),
        );
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.render(projection, target, Floor::Radial([x, z]), frame)
    }

    /// Encodes the calibration mesh on transparent black without the desktop floor.
    ///
    /// # Errors
    /// Returns an error if the output does not match the host format or target size.
    pub fn encode_guide_to_view(
        &mut self,
        motion: crate::guide::GuideMotion,
        phase: f32,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), String> {
        self.encode_guide_frame_to_view(
            crate::guide::GuideFrame::at(motion, phase),
            camera,
            target,
            output,
            encoder,
        )
    }

    /// Encodes a guide demonstration frame with active limb highlights and procedural 3D cues.
    ///
    /// # Errors
    /// Returns an error if the output does not match the host format or target size.
    pub fn encode_guide_frame_to_view(
        &mut self,
        guide: crate::guide::GuideFrame,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), String> {
        if !self.prepare_view(target, output)? {
            return Ok(());
        }
        let pose = guide.motion.sample(guide.phase);
        self.scene.skeleton_with_guide(
            &self.shared.geometry,
            &pose,
            crate::guide::HEIGHT_M,
            SkeletonStyle::RigidMesh,
            camera.position(),
            Some(guide),
        );
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        self.encode_view(projection, target, Floor::None, output, encoder);
        Ok(())
    }

    /// Encodes a skeleton into the host's single-sample output. The host submits and polls.
    ///
    /// # Errors
    /// Returns an error if the output does not match the host format or target size.
    #[allow(
        clippy::too_many_arguments,
        reason = "scene inputs and host frame are borrowed separately"
    )]
    pub fn encode_skeleton_to_view(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        overlays: impl IntoIterator<Item = crate::skeleton_scene::GameOverlay>,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), String> {
        self.encode_skeleton_with_guide_to_view(
            pose,
            user_height_m,
            style,
            None,
            overlays,
            camera,
            target,
            output,
            encoder,
        )
    }

    /// Encodes a skeleton with optional calibration guide highlights and procedural 3D cues.
    ///
    /// # Errors
    /// Returns an error if the output does not match the host format or target size.
    #[allow(
        clippy::too_many_arguments,
        reason = "scene inputs and host frame are borrowed separately"
    )]
    pub fn encode_skeleton_with_guide_to_view(
        &mut self,
        pose: &StagedSkeletonPose,
        user_height_m: f32,
        style: SkeletonStyle,
        guide: Option<crate::guide::GuideFrame>,
        overlays: impl IntoIterator<Item = crate::skeleton_scene::GameOverlay>,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), String> {
        if !self.prepare_view(target, output)? {
            return Ok(());
        }
        self.scene.skeleton_with_guide(
            &self.shared.geometry,
            pose,
            user_height_m,
            style,
            camera.position(),
            guide,
        );
        for overlay in overlays {
            self.scene.game_overlay(overlay, camera, target);
        }
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        let [x, _, z] = camera.follow_center();
        self.encode_view(projection, target, Floor::Radial([x, z]), output, encoder);
        Ok(())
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
        let projection = self
            .scene
            .imu(&self.shared.geometry, telemetry, model, camera, target);
        self.submit_readback(projection, target, telemetry.floor(), generation)?;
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
        let projection = self
            .scene
            .imu(&self.shared.geometry, telemetry, model, camera, target);
        self.render(projection, target, telemetry.floor(), frame)
    }

    /// Encodes the IMU into the host's single-sample output. The host submits and polls.
    ///
    /// # Errors
    /// Returns an error if the output does not match the host format or target size.
    pub fn encode_imu_to_view(
        &mut self,
        telemetry: &ImuTelemetryView,
        model: ImuModelKind,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), String> {
        if !self.prepare_view(target, output)? {
            return Ok(());
        }
        let projection = self
            .scene
            .imu(&self.shared.geometry, telemetry, model, camera, target);
        self.encode_view(projection, target, telemetry.floor(), output, encoder);
        Ok(())
    }

    /// Returns the adapter name, backend, and device type for diagnostics.
    #[must_use]
    pub fn adapter_info(&self) -> String {
        let info = self.shared.device.adapter_info();
        format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type)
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

    fn clear_pending_readback(&mut self) {
        if let Some(pending) = self.pending_readback.take()
            && pending_is_mapped(&pending)
        {
            pending.buffer.unmap();
        }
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
        if self.shared.host_format.is_some() {
            return Err("RGBA readback requires a headless renderer".into());
        }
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
            self.release_targets();
            self.target = Some(RenderTarget::new(&self.shared.device, size, sample_count)?);
        }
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

    fn prepare_view(
        &mut self,
        spec: ViewportTargetSpec,
        output: &wgpu::TextureView,
    ) -> Result<bool, String> {
        if spec.width == 0 || spec.height == 0 {
            return Ok(false);
        }
        let budget = ViewportMemoryBudget::default();
        let size = extent(spec.width, spec.height);
        let texture = output.texture();
        if Some(texture.format()) != self.shared.host_format
            || texture.size() != size
            || texture.sample_count() != 1
            || !texture
                .usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        {
            return Err("viewport output does not match the host frame".into());
        }
        let sample_count = budget.sample_count_for(
            spec.width,
            spec.height,
            self.shared.sample_count,
            ViewportRenderPath::SharedOutput {
                slots: 3 + u32::from(self.shared.blitter.is_some()),
            },
        );
        if self
            .view_target
            .as_ref()
            .is_none_or(|target| target.size != size || target.sample_count != sample_count)
        {
            self.release_targets();
            self.view_target = Some(ViewTarget::new(&self.shared, size, sample_count));
        }
        Ok(true)
    }

    fn upload_scene_buffers(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
    ) {
        let camera = camera_uniform(projection, spec, floor).map(f32::to_le_bytes);
        stage(
            &mut self.uploads,
            encoder,
            &self.camera,
            camera.as_flattened(),
        );
        if let Floor::Radial(center) = floor {
            stage(
                &mut self.uploads,
                encoder,
                &self.grid,
                center.map(f32::to_le_bytes).as_flattened(),
            );
        }
        stage(
            &mut self.uploads,
            encoder,
            &self.mesh_instances,
            &self.scene.mesh_bytes,
        );
        stage(
            &mut self.uploads,
            encoder,
            &self.line_instances,
            &self.scene.line_bytes,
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
            label: Some("DangoFBT viewport"),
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
        self.draw_meshes(&mut pass, pipelines, color_view.texture().size());
        match floor {
            Floor::None => {}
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
        if !self.scene.line_bytes.is_empty() {
            pass.set_pipeline(&pipelines.line);
            pass.set_vertex_buffer(0, self.line_instances.slice(..));
            pass.draw(
                0..6,
                0..(self.scene.line_bytes.len() / LINE_INSTANCE_BYTES) as u32,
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
                    label: Some("DangoFBT viewport frame"),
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
        self.uploads.finish_and_recall_on_submit(&encoder);
        let submission = self.shared.queue.submit([encoder.finish()]);
        let status: Arc<ReadbackSignal> = Arc::new((Mutex::new(None), Condvar::new()));
        let status_cb = Arc::clone(&status);
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let (lock, ready) = &*status_cb;
                *lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                ready.notify_all();
            });
        let _ = self.shared.device.poll(wgpu::PollType::Poll);
        self.pending_readback = Some(PendingReadback {
            generation,
            size,
            padded_row,
            buffer: readback,
            submission,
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
        let submission = self
            .pending_readback
            .as_ref()
            .expect("pending readback was just submitted")
            .submission
            .clone();
        if let Err(error) = self.shared.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: None,
        }) {
            if let Some(pending) = self.pending_readback.take() {
                self.recycle_readback_buffer(pending, false);
            }
            return Err(format!("poll viewport readback: {error}"));
        }
        let pending = self
            .pending_readback
            .take()
            .expect("pending readback was just submitted");
        let (lock, ready) = &*pending.status;
        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let result = loop {
            if let Some(result) = guard.take() {
                break result;
            }
            let (next, wait) = ready
                .wait_timeout(guard, Duration::from_millis(10))
                .unwrap_or_else(|e| e.into_inner());
            guard = next;
            if guard.is_none() && wait.timed_out() {
                drop(guard);
                if let Err(error) = self.shared.device.poll(wgpu::PollType::Poll) {
                    self.recycle_readback_buffer(pending, false);
                    return Err(format!("poll viewport readback: {error}"));
                }
                guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            }
        };
        drop(guard);
        self.unpack_completed_readback(pending, result, frame)
    }

    fn encode_view(
        &mut self,
        projection: Mat4,
        spec: ViewportTargetSpec,
        floor: Floor,
        output: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        self.upload_scene_buffers(encoder, projection, spec, floor);
        let target = self
            .view_target
            .as_ref()
            .expect("nonempty viewport target was prepared");
        let resolved = target
            .srgb_resolve
            .as_ref()
            .map_or(output, |(view, _)| view);
        let (color_view, resolve_target) = match &target.msaa_color_view {
            Some(msaa_view) => (msaa_view, Some(resolved)),
            None => (resolved, None),
        };
        self.record_pass(
            encoder,
            self.shared.pipelines_for(target.sample_count),
            color_view,
            resolve_target,
            &target.depth_view,
            floor,
        );
        if let (Some(blitter), Some((_, source))) = (&self.shared.blitter, &target.srgb_resolve) {
            blitter.copy(&self.shared.device, encoder, source, output);
        }
        self.uploads.finish_and_recall_on_submit(encoder);
    }

    fn draw_meshes(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        pipelines: &Pipelines,
        size: wgpu::Extent3d,
    ) {
        let scene = &self.scene;
        if scene.draws.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.shared.vertices.slice(..));
        pass.set_vertex_buffer(1, self.mesh_instances.slice(..));
        pass.set_index_buffer(self.shared.indices.slice(..), wgpu::IndexFormat::Uint32);
        let mut winding = None;
        let mut bound_material = None;
        for (i, draw) in scene.draws.iter().enumerate() {
            if scene.first_mount == Some(i) {
                // Keep the calibrated mount visible through the body, behind its direction arrows.
                pass.set_viewport(0.0, 0.0, size.width as f32, size.height as f32, 0.0, 0.01);
            }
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
        if scene.first_mount.is_some_and(|i| i < scene.draws.len()) {
            pass.set_viewport(0.0, 0.0, size.width as f32, size.height as f32, 0.0, 1.0);
        }
    }
}

fn pending_is_mapped(pending: &PendingReadback) -> bool {
    pending
        .status
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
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
    fn wrap(mode: Wrap) -> wgpu::AddressMode {
        match mode {
            Wrap::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            Wrap::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
            Wrap::Repeat => wgpu::AddressMode::Repeat,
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

    fn headless() -> GpuViewportRenderer {
        static GPU: LazyLock<Arc<SharedGpuState>> = LazyLock::new(|| {
            let assets = ViewportAssets::load_bundled().expect("bundled assets");
            GpuViewportRenderer::new_headless(&assets)
                .expect("headless GPU")
                .shared
        });
        GpuViewportRenderer::from_shared(Arc::clone(&GPU))
    }

    fn export_preview(dir: &std::ffi::OsStr, name: &str, frame: &RgbaFrame) {
        let path = std::path::Path::new(dir).join(format!("{name}.png"));
        let file = std::fs::File::create(path).expect("preview output");
        let mut encoder = png::Encoder::new(file, frame.width, frame.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&frame.pixels)
            .unwrap();
    }

    #[test]
    fn tracker_mounts_render_in_both_styles() {
        use dangofbt_domain::Bone::*;

        let export = std::env::var_os("DANGOFBT_MOUNT_PREVIEW_DIR");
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
            let model = match bone {
                UpperChest | LeftUpperLeg | LeftFoot => ImuModelKind::Wifi,
                Hip | RightUpperLeg => ImuModelKind::Generic,
                _ => ImuModelKind::Hid,
            };
            pose.mounts[bone.index()] = Some(crate::TrackerMount {
                yaw_deg: yaw,
                sensor_to_bone: None,
                position: None,
                model,
            });
        }
        let target = ViewportTargetSpec {
            width: 480,
            height: 540,
            scale_factor: 1.0,
        };
        let mut camera = OrbitCamera::default();
        let mut frame = RgbaFrame::default();
        camera.on_pinch(0.9);
        for view in ["home", "reverse", "calibrated", "instep", "lying"] {
            if export.is_none() && matches!(view, "reverse" | "lying") {
                continue;
            }
            if view == "calibrated" {
                use std::f32::consts::{FRAC_PI_2, PI};

                for (bone, roll) in [(UpperChest, PI), (LeftUpperLeg, FRAC_PI_2)] {
                    let mount = pose.mounts[bone.index()].as_mut().unwrap();
                    mount.sensor_to_bone = Some(dangofbt_domain::Rotation::from_euler_yxz(
                        0.0,
                        -mount.yaw_deg.to_radians(),
                        roll,
                    ));
                }
                camera = OrbitCamera::new_guide(crate::camera::GuideView::Front);
                camera.on_pan(0.0, 0.08, 1.0);
                camera.on_orbit(-0.045, -0.015, 1.0);
                camera.on_pinch(1.5);
            }
            if view == "instep" {
                pose.mounts[RightFoot.index()].as_mut().unwrap().yaw_deg = 0.0;
                camera = OrbitCamera::default();
                camera.on_orbit(-0.04, -0.059, 1.0);
                camera.on_pan(0.0, -0.4, 1.0);
                camera.on_orbit(0.0, 0.045, 1.0);
                camera.on_pinch(4.0);
            }
            if view == "lying" {
                use dangofbt_domain::{Rotation, Vector, WorldSpace};
                let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                    Vector::X,
                    std::f32::consts::FRAC_PI_2,
                );
                for state in &mut pose.bones {
                    for point in [&mut state.head, &mut state.tail] {
                        let [x, y, z] = point.0;
                        point.0 = [x, 0.8 - z, y - 0.8];
                    }
                    state.rotation = turn * state.rotation;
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
                if view == "instep" {
                    let mut swapped = pose;
                    swapped.mounts[LeftFoot.index()].as_mut().unwrap().model = ImuModelKind::Hid;
                    let mut other = RgbaFrame::default();
                    renderer
                        .render_skeleton_rgba_into(
                            &swapped, 0.0, style, &camera, target, &mut other,
                        )
                        .unwrap();
                    let changed = pixels
                        .iter()
                        .zip(other.pixels.as_chunks::<4>().0)
                        .filter(|(a, b)| a != b)
                        .count();
                    assert!(
                        changed > 150,
                        "foot model missing in {style:?}: {changed} pixels changed"
                    );
                }
                assert!(
                    pixels.iter().any(|&[r, g, b, a]| {
                        r >= 253 && (207..=211).contains(&g) && (69..=73).contains(&b) && a == 255
                    }),
                    "missing direction in {style:?}"
                );
                if let Some(dir) = &export {
                    export_preview(dir, &format!("{view}-{style:?}"), &frame);
                }
            }
            camera.on_orbit(0.5, 0.0, 1.0);
        }

        pose.mounts.fill(Some(crate::TrackerMount {
            yaw_deg: 45.0,
            sensor_to_bone: None,
            position: None,
            model: ImuModelKind::Generic,
        }));
        let capacity = renderer.scene.line_bytes.capacity();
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
        assert_eq!(renderer.scene.line_bytes.capacity(), capacity);
    }

    #[test]
    fn guide_leaves_the_floor_beside_the_model_transparent() {
        let host = headless();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut renderer =
            GpuViewportRenderer::from_host(host.device(), host.queue(), format).unwrap();
        let camera = OrbitCamera::new_guide(crate::camera::GuideView::ThreeQuarter);
        let target = ViewportTargetSpec {
            width: 192,
            height: 128,
            scale_factor: 2.0,
        };
        let output = texture(
            host.device(),
            "test guide output",
            extent(target.width, target.height),
            1,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let mut encoder = host.device().create_command_encoder(&Default::default());
        renderer
            .encode_guide_to_view(
                crate::guide::GuideMotion::Stand,
                0.0,
                &camera,
                target,
                &output.create_view(&Default::default()),
                &mut encoder,
            )
            .expect("draw guide");
        let frame = read_host_pixels(&host, encoder, &output);
        let pixels = frame.as_chunks::<4>().0;
        assert!(pixels.iter().any(|pixel| pixel[3] == 255));
        for row in pixels.chunks_exact(target.width as usize) {
            assert!(row[..48].iter().all(|pixel| *pixel == [0; 4]));
        }
    }

    #[test]
    fn pipelines_draw_both_scenes_to_unaligned_targets() {
        let export = std::env::var_os("DANGOFBT_MOUNT_PREVIEW_DIR");
        let Ok(adapter) = request_adapter() else {
            assert!(export.is_none(), "preview export requires a GPU adapter");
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
            model_kind: ImuModelKind::Wifi,
            show_accel: true,
            show_mag: true,
            calibration_overlay: None,
        };
        let camera = OrbitCamera::new_imu();
        let mut last_model = Vec::new();
        for model in [ImuModelKind::Wifi, ImuModelKind::Generic, ImuModelKind::Hid] {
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
                    .filter(|p| p[3] == 255 && p[0] > 40 && p[0].abs_diff(p[2]) < 55)
                    .count()
                    > 10,
                "{model:?} case did not draw"
            );
            assert_ne!(frame.pixels, last_model);
            last_model.clone_from(&frame.pixels);
            let detail = ImuTelemetryView {
                show_accel: false,
                show_mag: false,
                ..telemetry
            };
            let target = ViewportTargetSpec {
                width: 320,
                height: 320,
                scale_factor: 1.0,
            };
            renderer
                .render_imu_rgba_into(&detail, model, &camera, target, &mut frame)
                .unwrap();
            let (top, bottom) = frame.pixels.as_chunks::<4>().0.split_at(320 * 160);
            let led = |&[r, g, b, a]: &[u8; 4]| a == 255 && r.saturating_add(55) < g && b > 115;
            assert!(
                bottom.iter().any(led) && !top.iter().any(led),
                "{model:?} LED"
            );
            if let Some(dir) = &export {
                export_preview(dir, &format!("imu-{model:?}"), &frame);
                let mut tilted = camera.clone();
                tilted.on_orbit(-0.055, 0.068, 1.0);
                renderer
                    .render_imu_rgba_into(&detail, model, &tilted, target, &mut frame)
                    .unwrap();
                export_preview(dir, &format!("tilted-{model:?}"), &frame);
            }
            if model == ImuModelKind::Hid {
                let mut oblique = camera.clone();
                oblique.on_orbit(-0.065, 0.11, 1.0);
                // Keep USB (+Y) toward the camera (+Z) and roll around it.
                for (name, rotation_xyzw, face_up) in [
                    ("imu-Hid-face-up", [0.0, 1.0, 1.0, 0.0], true),
                    ("imu-Hid-face-down", [1.0, 0.0, 0.0, 1.0], false),
                ] {
                    let case = ImuTelemetryView {
                        rotation_xyzw,
                        model_kind: model,
                        ..detail
                    };
                    renderer
                        .render_imu_rgba_into(&case, model, &oblique, target, &mut frame)
                        .unwrap();
                    if let Some(dir) = &export {
                        export_preview(dir, name, &frame);
                    }
                    // The LED is opposite USB. Exclude the vertical blue Z axis.
                    let upper = &frame.pixels.as_chunks::<4>().0[..320 * 160];
                    let visible = upper
                        .as_chunks::<320>()
                        .0
                        .iter()
                        .any(|row| row[..156].iter().chain(&row[164..]).any(led));
                    assert_eq!(visible, face_up, "{name} LED");
                }

                use crate::imu_scene::{ImuCalibrationOverlay, MAG_DIRECTIONS};
                let mut guide = OrbitCamera::new_imu();
                guide.on_pinch(7.0 / 20.0);
                guide.on_orbit(-0.085, 0.055, 1.0);
                for (name, overlay) in [
                    (
                        "imu-Hid-accel18",
                        ImuCalibrationOverlay::Accel18 {
                            covered_mask: 0x15585,
                            active_index: Some(4),
                            dwell_progress: 0.63,
                            live_gravity_dir: Some([0.04, 0.03, 1.0]),
                        },
                    ),
                    (
                        "imu-Hid-mag-sphere",
                        ImuCalibrationOverlay::MagSphere {
                            covered_mask: 0x965a_ac53,
                            live_mag_dir: Some(MAG_DIRECTIONS[11]),
                        },
                    ),
                    (
                        "imu-Hid-gyro-axis",
                        ImuCalibrationOverlay::GyroAxis {
                            axis: 2,
                            progress_turns: 1.25,
                            target_turns: 2.0,
                            angular_rate_dps: 81.0,
                        },
                    ),
                ] {
                    let case = ImuTelemetryView {
                        model_kind: model,
                        calibration_overlay: Some(overlay),
                        ..detail
                    };
                    renderer
                        .render_imu_rgba_into(&case, model, &guide, target, &mut frame)
                        .unwrap();
                    if let Some(dir) = &export {
                        export_preview(dir, name, &frame);
                    }
                }
            }
        }
    }

    #[test]
    fn host_views_share_assets_until_the_last_renderer_drops() {
        let assets = ViewportAssets::load_bundled().expect("bundled assets");
        let host = GpuViewportRenderer::new_headless(&assets).expect("headless GPU");
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let make = || GpuViewportRenderer::from_host(host.device(), host.queue(), format).unwrap();
        let mut first = make();
        let mut second = make();
        assert!(Arc::ptr_eq(&first.shared, &second.shared));
        let other = headless();
        let independent =
            GpuViewportRenderer::from_host(other.device(), other.queue(), format).unwrap();
        assert!(!Arc::ptr_eq(&first.shared, &independent.shared));
        let weak = Arc::downgrade(&first.shared);
        let target = ViewportTargetSpec {
            width: 120,
            height: 90,
            scale_factor: 2.0,
        };
        let telemetry = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.382_683_43, 0.0, 0.923_879_5],
            accel_mps2: [0.2, 9.81, -0.3],
            mag_ut: [25.0, -5.0, 18.0],
            model_kind: ImuModelKind::Hid,
            show_accel: true,
            show_mag: true,
            calibration_overlay: None,
        };
        let draw = |renderer: &mut GpuViewportRenderer, target: ViewportTargetSpec| {
            let output = texture(
                host.device(),
                "test IMU output",
                extent(target.width, target.height),
                1,
                format,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            let mut encoder = host.device().create_command_encoder(&Default::default());
            renderer
                .encode_imu_to_view(
                    &telemetry,
                    telemetry.model_kind,
                    &OrbitCamera::default(),
                    target,
                    &output.create_view(&Default::default()),
                    &mut encoder,
                )
                .unwrap();
            assert_eq!(
                renderer.active_sample_count(),
                Some(renderer.sample_count())
            );
            read_host_pixels(&host, encoder, &output)
        };
        let pixels = draw(&mut first, target);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] == 255)
        );
        drop(first);
        let wide = ViewportTargetSpec {
            width: 2560,
            height: 256,
            ..target
        };
        let pixels_wide = draw(&mut second, wide);
        assert!(pixels_wide.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
        assert_eq!(draw(&mut second, target), pixels);
        drop(second);
        assert!(weak.upgrade().is_none());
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
    fn game_markers_show_zero_offsets_and_selection_through_the_torso() {
        use crate::skeleton_scene::{GameMarker, GameOverlay};
        let host = headless();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut renderer =
            GpuViewportRenderer::from_host(host.device(), host.queue(), format).unwrap();
        let target = ViewportTargetSpec {
            width: 168,
            height: 168,
            scale_factor: 1.0,
        };
        let output = texture(
            host.device(),
            "game marker",
            extent(target.width, target.height),
            1,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let pose = t_pose();
        let [x, y, z] = pose.bones[dangofbt_domain::Bone::UpperChest.index()].tail.0;
        let selected = GameMarker {
            original: [x, y, z + 0.1],
            draft: [x, y + 0.08, z + 0.1],
            selected: true,
        };
        let others = (-3..=3).map(|i| {
            let point = [x + i as f32 * 0.05, y - 0.12, z + 0.1];
            GameMarker {
                original: point,
                draft: point,
                selected: false,
            }
        });
        let limb = GameOverlay::Limb([
            [x - 0.1, y + 0.1, z + 0.1],
            [x, y, z + 0.1],
            [x + 0.1, y + 0.1, z + 0.1],
        ]);
        let camera = OrbitCamera::focused(selected.original, [0.0, 0.0, -1.0], 0.42);
        let mut encoder = host.device().create_command_encoder(&Default::default());
        renderer
            .encode_skeleton_to_view(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                std::iter::once(limb).chain(others.chain([selected]).map(GameOverlay::Marker)),
                &camera,
                target,
                &output.create_view(&Default::default()),
                &mut encoder,
            )
            .unwrap();
        let pixels = read_host_pixels(&host, encoder, &output);
        let pixel = |x: usize, y: usize| pixels.as_chunks::<4>().0[y * 168 + x];
        for x in [64, 104] {
            let [r, g, b, _] = pixel(x, 64);
            assert!(r > 230 && g < 150 && b > 165, "missing game limb at {x}");
        }
        let [r, g, b, _] = pixel(91, 84);
        assert!(r < 110 && g > 190 && b > 220, "missing ring");
        for y in [68, 52] {
            let [r, g, b, _] = pixel(84, y);
            assert!(r > 220 && g > 175 && b < 110, "missing connector or dot");
        }
        for x in (24..=144).step_by(20) {
            let [r, g, b, _] = pixel(x, 132);
            assert!(r > 220 && g > 175 && b < 110, "missing dot at {x}");
            let [r, g, b, _] = pixel(x + 5, 132);
            assert!(r < 110 && g > 190 && b > 220, "missing small ring at {x}");
        }
    }

    #[test]
    fn host_formats_preserve_premultiplied_srgb_without_readback_targets() {
        use wgpu::TextureFormat::*;
        let host = headless();
        let target = ViewportTargetSpec {
            width: 80,
            height: 64,
            scale_factor: 1.5,
        };
        let pose = t_pose();
        for (unorm, srgb) in [(Bgra8Unorm, Bgra8UnormSrgb), (Rgba8Unorm, Rgba8UnormSrgb)] {
            let draw = |format| {
                let mut renderer =
                    GpuViewportRenderer::from_host(host.device(), host.queue(), format).unwrap();
                let samples = renderer.sample_count();
                let mut render = |target: ViewportTargetSpec, expected_samples: u32| {
                    let output = texture(
                        host.device(),
                        "test skeleton output",
                        extent(target.width, target.height),
                        1,
                        format,
                        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    );
                    let mut encoder = host.device().create_command_encoder(&Default::default());
                    renderer
                        .encode_skeleton_to_view(
                            &pose,
                            1.7,
                            SkeletonStyle::RigidMesh,
                            None,
                            &OrbitCamera::default(),
                            target,
                            &output.create_view(&Default::default()),
                            &mut encoder,
                        )
                        .unwrap();
                    assert!(!renderer.has_readback_buffer());
                    let view = renderer.view_target.as_ref().unwrap();
                    assert_eq!(view.size, output.size());
                    assert_eq!(view.sample_count, expected_samples);
                    read_host_pixels(&host, encoder, &output)
                };
                let pixels = render(target, samples);
                if unorm == Bgra8Unorm {
                    let large = ViewportTargetSpec {
                        width: 2560,
                        height: 1440,
                        scale_factor: 2.0,
                    };
                    let frame = render(large, 1);
                    let rgba = frame.as_chunks::<4>().0;
                    assert!(
                        rgba.iter().any(|p| p[3] == 255 && p[..3] != [0; 3]),
                        "missing mesh"
                    );
                    assert!(
                        rgba.chunks_exact(large.width as usize)
                            .skip(large.height as usize / 2)
                            .any(|row| row[..row.len() / 3]
                                .iter()
                                .any(|p| (1..255).contains(&p[3]))),
                        "missing floor"
                    );
                    assert_eq!(render(target, samples), pixels);
                }
                pixels
            };
            let pixels = draw(unorm);
            let encoded = draw(srgb);
            assert!(
                pixels
                    .iter()
                    .zip(&encoded)
                    .all(|(&x, &y)| x.abs_diff(y) <= 1)
            );
            let rgba = pixels.as_chunks::<4>().0;
            assert!(rgba.iter().filter(|p| p[3] == 255).count() > 20);
            assert!(rgba.iter().any(|p| (1..255).contains(&p[3])));
            assert!(
                rgba.iter()
                    .all(|p| p[..3].iter().all(|&v| v <= p[3].saturating_add(1)))
            );
        }
    }

    fn read_host_pixels(
        renderer: &GpuViewportRenderer,
        mut encoder: wgpu::CommandEncoder,
        out_tex: &wgpu::Texture,
    ) -> Vec<u8> {
        let target = out_tex.size();
        let padded_row = (target.width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = buffer(
            renderer.device(),
            "verify host output",
            u64::from(padded_row) * u64::from(target.height),
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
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
        let submission = renderer.queue().submit([encoder.finish()]);
        let slice = readback.slice(..);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        renderer
            .device()
            .poll(wgpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: None,
            })
            .expect("poll test readback");
        let result = loop {
            match rx.recv_timeout(Duration::from_millis(10)) {
                Ok(res) => break res,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    renderer
                        .device()
                        .poll(wgpu::PollType::Poll)
                        .expect("poll pending test readback");
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    panic!("test readback callback dropped before delivery");
                }
            }
        };
        result.expect("map test readback");
        let mapped = slice.get_mapped_range().expect("access test readback");
        let mut pixels = Vec::with_capacity((target.width * target.height * 4) as usize);
        for row in mapped.chunks_exact(padded_row as usize) {
            pixels.extend_from_slice(&row[..(target.width * 4) as usize]);
        }
        drop(mapped);
        readback.unmap();
        pixels
    }

    #[test]
    fn visual_match_suppresses_noise_but_detects_bone_motion() {
        let pose = t_pose();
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
    fn release_targets_frees_scratch_attachments_before_resize() {
        let mut shared_a = headless();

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
    fn nonblocking_readback_enforces_single_in_flight_and_discards_stale_generation() {
        let mut renderer = headless();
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
            model_kind: ImuModelKind::Wifi,
            show_accel: true,
            show_mag: true,
            calibration_overlay: None,
        };
        assert!(
            renderer
                .submit_imu_rgba(&telemetry, ImuModelKind::Wifi, &camera, target, 2)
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
                .submit_imu_rgba(&telemetry, ImuModelKind::Hid, &camera, target, 3)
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
        let mut renderer = headless();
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

        let format = wgpu::TextureFormat::Bgra8Unorm;
        let mut hosted =
            GpuViewportRenderer::from_host(renderer.device(), renderer.queue(), format).unwrap();
        let shared_tex = texture(
            renderer.device(),
            "test large host output",
            extent(large.width, large.height),
            1,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        );
        let shared_view = shared_tex.create_view(&Default::default());
        let mut encoder = renderer
            .device()
            .create_command_encoder(&Default::default());
        let mismatched = ViewportTargetSpec {
            height: large.height - 1,
            ..large
        };
        assert!(
            hosted
                .encode_skeleton_to_view(
                    &pose,
                    1.7,
                    SkeletonStyle::RigidMesh,
                    None,
                    &camera,
                    mismatched,
                    &shared_view,
                    &mut encoder,
                )
                .is_err()
        );
        assert_eq!(hosted.active_sample_count(), None);
        hosted
            .encode_skeleton_to_view(
                &pose,
                1.7,
                SkeletonStyle::RigidMesh,
                None,
                &camera,
                large,
                &shared_view,
                &mut encoder,
            )
            .expect("encode large host output at 1x");
        renderer.queue().submit([encoder.finish()]);
        assert_eq!(hosted.active_sample_count(), Some(1));
        assert!(!hosted.has_readback_buffer());
        hosted.release_targets();
        assert_eq!(hosted.active_sample_count(), None);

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
