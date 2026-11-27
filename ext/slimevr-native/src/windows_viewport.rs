//! Direct2D presentation of the native skeleton and IMU previews.

#![cfg(target_os = "windows")]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

use nsh_platform_windows::{ComponentContext, Components, NativeComponent, Pointer, PointerKind, Wheel};
use nsh_platform_windows::windows::Win32::Graphics::Direct2D::{
    Common::{D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT},
    D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_INTERPOLATION_MODE_LINEAR,
    ID2D1Bitmap, ID2D1Device, ID2D1DeviceContext,
};
use nsh_platform_windows::windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
use serde_json::{Value, json};
use slimevr_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneState, Point, Rotation, SensorSpace,
    SkeletonProportions, TrackerKey, Vector, WorldSpace,
};
use slimevr_host::{EngineHandle, TelemetrySample, TelemetryTopic};
use slimevr_viewport::assets::ViewportAssets;
use slimevr_viewport::camera::{FOV_Y_DEGREES, OrbitCamera};
use slimevr_viewport::frame::{RgbaFrame, ViewportTargetSpec, render_skeleton_preview_rgba_into};
use slimevr_viewport::gpu_renderer::GpuViewportRenderer;
use slimevr_viewport::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_lines_into, imu_view_projection_matrix,
};
use slimevr_viewport::skeleton_scene::LineSegmentVertex;
use slimevr_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose};

use crate::runtime_singleton::try_shared_engine_handle;
use crate::viewport_presenter::{Generation, ViewportPresenter};

const FRAME_INTERVAL: Duration = Duration::from_millis(25);
const MIN_PREVIEW: f32 = 64.0;
const MAX_PREVIEW: f32 = 640.0;
const WHEEL_STEP: f32 = 100.0;
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;

/// Registers the native 3D viewport with NSH's Windows renderer.
pub fn register(components: &Components) {
    components.register(crate::VIEWPORT_COMPONENT, Rc::new(|cx| Box::new(WinViewportComponent::new(cx))));
}

struct WinViewportComponent {
    cx: ComponentContext,
    state: RefCell<WinViewportState>,
    stop: Arc<AtomicBool>,
    drag: Option<(f32, f32)>,
    view_height: std::cell::Cell<f32>,
}

impl WinViewportComponent {
    fn new(cx: ComponentContext) -> Self {
        cx.set_size(240.0, 224.0);
        let state = RefCell::new(WinViewportState::new());
        let stop = Arc::new(AtomicBool::new(false));
        let ticker_stop = Arc::clone(&stop);
        let ticker_cx = cx.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(FRAME_INTERVAL);
            if ticker_stop.load(Ordering::Relaxed) {
                break;
            }
            ticker_cx.redraw();
        });
        Self { cx, state, stop, drag: None, view_height: std::cell::Cell::new(0.0) }
    }
}

impl Drop for WinViewportComponent {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl NativeComponent for WinViewportComponent {
    fn draw(&self, dc: &ID2D1DeviceContext, (width, height): (f32, f32)) {
        self.view_height.set(height);
        let Some(target) = preview_target(width, height) else { return };
        // SAFETY: NSH supplies the live context on its drawing thread.
        let Ok(device) = (unsafe { dc.GetDevice() }) else { return };
        let backend = {
            let mut state = self.state.borrow_mut();
            if state.bitmap_device.as_ref() != Some(&device) {
                state.bitmap = None;
                state.bitmap_device = Some(device);
            }
            if state.update_frame(target) || state.bitmap.is_none() {
                state.upload_bitmap(dc);
            }
            let Some(bitmap) = &state.bitmap else { return };
            let rect = D2D_RECT_F { left: 0.0, top: 0.0, right: width, bottom: height };
            // SAFETY: The bitmap belongs to this context's device; rect is live for the call.
            unsafe {
                dc.DrawBitmap(bitmap, Some(&rect), 1.0, D2D1_INTERPOLATION_MODE_LINEAR, None, None);
            }
            state.advertise()
        };
        if let Some(backend) = backend {
            self.cx.emit("availability", json!({ "backend": backend }));
        }
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) {
        if self.state.get_mut().set_prop(name, value) {
            self.cx.redraw();
        }
    }

    fn command(&mut self, name: &str, args: &Value) {
        if self.state.get_mut().command(name, args) {
            self.cx.redraw();
        }
    }

    fn hit(&self, _x: f32, _y: f32, _size: (f32, f32)) -> bool {
        true
    }

    fn pointer(&mut self, event: &Pointer) -> bool {
        match event.kind {
            PointerKind::Down => {
                self.drag = Some((event.x, event.y));
                if event.clicks == 2 {
                    self.state.get_mut().reset_camera();
                    self.cx.redraw();
                }
                true
            }
            PointerKind::Move => {
                let Some((x, y)) = self.drag.as_mut() else { return false };
                let (dx, dy) = (event.x - *x, event.y - *y);
                (*x, *y) = (event.x, event.y);
                if dx != 0.0 || dy != 0.0 {
                    let state = self.state.get_mut();
                    if event.shift {
                        state.camera.on_pan(dx, dy, self.view_height.get());
                    } else {
                        state.camera.on_orbit(dx, dy, self.view_height.get());
                    }
                    state.dirty = true;
                    self.cx.redraw();
                }
                true
            }
            PointerKind::Up | PointerKind::Cancel => self.drag.take().is_some(),
            _ => false,
        }
    }

    fn wheel(&mut self, event: &Wheel) -> bool {
        let delta = if event.precise { event.dy } else { event.notches_y * WHEEL_STEP };
        if delta == 0.0 {
            return false;
        }
        let state = self.state.get_mut();
        state.camera.on_zoom(delta);
        state.dirty = true;
        self.cx.redraw();
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Skeleton,
    Imu,
}

struct WinViewportState {
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    camera: OrbitCamera,
    rest: StagedSkeletonPose,
    scene: Scene,
    paused: bool,
    dirty: bool,
    advertised: bool,
    last_tick: Option<Instant>,
    tracker: Option<TrackerKey>,
    imu_cursor: u64,
    imu_batch: Vec<TelemetrySample>,
    imu_sample: Option<([f32; 4], [f32; 3])>,
    imu_grid: Vec<LineSegmentVertex>,
    imu_lines: Vec<LineSegmentVertex>,
    frame: RgbaFrame,
    gpu: Option<GpuViewportRenderer>,
    bitmap: Option<ID2D1Bitmap>,
    bitmap_device: Option<ID2D1Device>,
    premultiplied: Vec<u8>,
}

impl WinViewportState {
    fn new() -> Self {
        let presenter = ViewportPresenter::default();
        Self {
            camera: OrbitCamera::new(presenter.preferences().camera_preset, STANDING_HEIGHT),
            presenter,
            generation: None,
            rest: t_pose(),
            scene: Scene::Skeleton,
            paused: false,
            dirty: true,
            advertised: false,
            last_tick: None,
            tracker: None,
            imu_cursor: 0,
            imu_batch: Vec::new(),
            imu_sample: None,
            imu_grid: Vec::new(),
            imu_lines: Vec::new(),
            frame: RgbaFrame::default(),
            gpu: ViewportAssets::load_bundled()
                .and_then(|assets| GpuViewportRenderer::new_headless(&assets))
                .ok(),
            bitmap: None,
            bitmap_device: None,
            premultiplied: Vec::new(),
        }
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) -> bool {
        let text = value.and_then(Value::as_str);
        let mut preferences = self.presenter.preferences();
        match name {
            "scene" => {
                let scene = if text == Some("imu") { Scene::Imu } else { Scene::Skeleton };
                if self.scene == scene {
                    return false;
                }
                self.scene = scene;
                self.reset_camera();
                return true;
            }
            "preset" | "cameraPreset" => {
                return self.set_preset(parse_preset(text).unwrap_or(CameraPreset::DesktopSidebar));
            }
            "style" | "skeletonStyle" | "styleMode" => {
                preferences.skeleton_style = match text {
                    Some("LineSegments" | "lines") => SkeletonStyle::LineSegments,
                    _ => SkeletonStyle::RigidMesh,
                };
            }
            "imuModel" => {
                preferences.imu_model = match text {
                    Some("Extension") => ImuModelKind::Extension,
                    Some("Butterfly") => ImuModelKind::Butterfly,
                    _ => ImuModelKind::OfficialTracker,
                };
            }
            "paused" => {
                let paused = value.and_then(Value::as_bool).unwrap_or(false);
                return std::mem::replace(&mut self.paused, paused) != paused;
            }
            "trackerKey" => {
                let tracker = text.and_then(parse_tracker_key);
                if tracker == self.tracker {
                    return false;
                }
                self.tracker = tracker;
                self.imu_cursor = 0;
                self.imu_sample = None;
                self.dirty = true;
                return true;
            }
            _ => return false,
        }
        if preferences == self.presenter.preferences() {
            return false;
        }
        self.presenter.set_preferences(preferences);
        self.dirty = true;
        true
    }

    fn command(&mut self, name: &str, args: &Value) -> bool {
        match name {
            "resetCamera" => {
                self.reset_camera();
                true
            }
            "setPreset" => {
                let text = args.as_str().or_else(|| args.get("preset").and_then(Value::as_str));
                parse_preset(text).is_some_and(|preset| self.set_preset(preset))
            }
            _ => false,
        }
    }

    fn set_preset(&mut self, preset: CameraPreset) -> bool {
        let mut preferences = self.presenter.preferences();
        if preferences.camera_preset == preset {
            return false;
        }
        preferences.camera_preset = preset;
        self.presenter.set_preferences(preferences);
        if self.scene == Scene::Skeleton {
            self.reset_camera();
        }
        true
    }

    fn reset_camera(&mut self) {
        self.camera = match self.scene {
            Scene::Skeleton => {
                let mut camera = OrbitCamera::new(self.presenter.preferences().camera_preset, STANDING_HEIGHT);
                if let Some(pose) = self.generation.and_then(|id| self.presenter.staged_pose(id)) {
                    camera.follow_pose(pose, FRAME_INTERVAL);
                }
                camera
            }
            Scene::Imu => imu_camera(),
        };
        self.dirty = true;
    }

    fn update_frame(&mut self, target: ViewportTargetSpec) -> bool {
        let id = match self.generation {
            Some(id) if self.presenter.target(id) == Some(&target) => id,
            _ => {
                let id = self.presenter.attach_surface(target);
                self.generation = Some(id);
                self.dirty = true;
                id
            }
        };
        let now = Instant::now();
        let elapsed = self.last_tick.replace(now).map_or(FRAME_INTERVAL, |last| now - last);
        if !self.paused {
            if let Some(engine) = try_shared_engine_handle() {
                self.dirty |= match self.scene {
                    Scene::Skeleton => self.presenter.refresh_from_engine(id, now, &engine),
                    Scene::Imu => self.refresh_imu(&engine),
                };
            }
            if self.scene == Scene::Skeleton && let Some(pose) = self.presenter.staged_pose(id) {
                let before = self.camera.clone();
                self.camera.follow_pose(pose, elapsed);
                self.dirty |= before != self.camera;
            }
        }
        if !self.dirty {
            return false;
        }

        let preferences = self.presenter.preferences();
        match self.scene {
            Scene::Skeleton => {
                let pose = self.presenter.staged_pose(id).unwrap_or(&self.rest);
                if !self.gpu.as_mut().is_some_and(|gpu| {
                    gpu.render_skeleton_rgba_into(
                        pose, STANDING_HEIGHT, preferences.skeleton_style, &self.camera, target, &mut self.frame,
                    ).is_ok()
                }) {
                    self.gpu = None;
                    render_skeleton_preview_rgba_into(pose, &self.camera, target, &mut self.frame);
                }
            }
            Scene::Imu => {
                let (rotation_xyzw, accel_mps2) = self.imu_sample.unwrap_or(([0.0, 0.0, 0.0, 1.0], [0.0; 3]));
                let telemetry = ImuTelemetryView {
                    rotation_xyzw,
                    accel_mps2,
                    mag_ut: [0.0; 3],
                    model_kind: preferences.imu_model,
                    show_accel: self.imu_sample.is_some(),
                    show_mag: false,
                };
                if !self.gpu.as_mut().is_some_and(|gpu| {
                    gpu.render_imu_rgba_into(&telemetry, preferences.imu_model, &self.camera, target, &mut self.frame).is_ok()
                }) {
                    self.gpu = None;
                    render_imu_preview(&telemetry, &self.camera, target, &mut self.frame, &mut self.imu_grid, &mut self.imu_lines);
                }
            }
        }
        self.dirty = self.frame.width == 0 || self.frame.height == 0;
        !self.dirty
    }

    fn refresh_imu(&mut self, engine: &EngineHandle) -> bool {
        let Some(key) = self.tracker else { return false };
        self.imu_batch.clear();
        engine.read_telemetry_ring(&TelemetryTopic::TrackerImu(key), &mut self.imu_cursor, &mut self.imu_batch);
        let Some(TelemetrySample::Imu { accel, euler_deg, .. }) = self.imu_batch.last() else { return false };
        let [x, y, z] = euler_deg.map(f32::to_radians);
        let rotation = Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(x, y, z);
        let sample = Some((rotation.xyzw(), *accel));
        std::mem::replace(&mut self.imu_sample, sample) != sample
    }

    fn advertise(&mut self) -> Option<&'static str> {
        if std::mem::replace(&mut self.advertised, true) {
            None
        } else if self.gpu.is_some() {
            Some("gpu")
        } else {
            Some("projected-fallback")
        }
    }
}

impl WinViewportState {
    fn upload_bitmap(&mut self, dc: &ID2D1DeviceContext) {
        let RgbaFrame { width, height, pixels } = &self.frame;
        let (width, height) = (*width, *height);
        if width == 0 || height == 0 {
            self.bitmap = None;
            return;
        }
        self.premultiplied.resize(pixels.len(), 0);
        for (src, dst) in pixels.as_chunks::<4>().0.iter().zip(self.premultiplied.as_chunks_mut::<4>().0) {
            let [r, g, b, a] = *src;
            let premultiply = |value| ((u16::from(value) * u16::from(a) + 127) / 255) as u8;
            *dst = [premultiply(r), premultiply(g), premultiply(b), a];
        }
        let size = D2D_SIZE_U { width, height };
        let pitch = width * 4;
        let data = self.premultiplied.as_ptr().cast();
        if let Some(bitmap) = &self.bitmap {
            // SAFETY: The cached bitmap was created on dc's device.
            let old_size = unsafe { bitmap.GetPixelSize() };
            if (old_size.width, old_size.height) == (width, height) {
                // SAFETY: The buffer contains height rows of pitch bytes and lives through the copy.
                if unsafe { bitmap.CopyFromMemory(None, data, pitch) }.is_err() {
                    self.bitmap = None;
                }
                return;
            }
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_R8G8B8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        // SAFETY: The pixels supply the entire requested bitmap, and Direct2D copies them here.
        self.bitmap = unsafe { dc.CreateBitmap(size, Some(data), pitch, &props) }.ok().map(Into::into);
    }
}

fn parse_preset(value: Option<&str>) -> Option<CameraPreset> {
    match value? {
        "DesktopSidebar" | "sidebar" => Some(CameraPreset::DesktopSidebar),
        "NarrowVrMode" | "vr-mode" => Some(CameraPreset::NarrowVrMode),
        "ManualProportions" | "manual" => Some(CameraPreset::ManualProportions),
        "ScaledProportions" | "scaled" => Some(CameraPreset::ScaledProportions),
        "CompletionDefault" | "default" => Some(CameraPreset::CompletionDefault),
        _ => None,
    }
}

fn parse_tracker_key(value: &str) -> Option<TrackerKey> {
    let (slot, generation) = value.split_once(':')?;
    Some(TrackerKey { slot: slot.parse().ok()?, generation: generation.parse().ok()? })
}

fn preview_target(width: f32, height: f32) -> Option<ViewportTargetSpec> {
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let scale = (MIN_PREVIEW / width.min(height)).max(1.0).min(MAX_PREVIEW / width.max(height));
    Some(ViewportTargetSpec {
        width: (width * scale).round().max(1.0) as u32,
        height: (height * scale).round().max(1.0) as u32,
        scale_factor: scale,
    })
}

fn t_pose() -> StagedSkeletonPose {
    let proportions = SkeletonProportions::DEFAULT;
    let mut bones = [BoneState::DEFAULT; BONE_COUNT];
    let left = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
        Vector::new(0.0, 0.0, 1.0), -std::f32::consts::FRAC_PI_2,
    );
    let right = left.inverse();
    let arm_turn = |bone: Bone| match bone.region() {
        BoneRegion::LeftArm | BoneRegion::LeftHand if bone != Bone::LeftShoulder => left,
        BoneRegion::RightArm | BoneRegion::RightHand if bone != Bone::RightShoulder => right,
        _ => Rotation::IDENTITY,
    };
    for bone in Bone::ALL {
        let head = bone.parent().map_or(Point::new(0.0, proportions.eye_height().0, 0.0), |parent| {
            bones[parent.index()].tail + arm_turn(parent).rotate_vector(proportions.head_offset(bone).into_space())
        });
        let direction = arm_turn(bone).rotate_vector(proportions.tail_offset(bone).into_space());
        let orientation = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), direction);
        bones[bone.index()] = BoneState::new(head, head + direction, orientation);
    }
    StagedSkeletonPose { sequence: 0, bones }
}

fn imu_camera() -> OrbitCamera {
    // Move the orbit eye to the IMU's home position [0, 0, 7], facing the origin.
    let mut camera = OrbitCamera::new(CameraPreset::CompletionDefault, 2.0);
    let [x, y, z] = camera.position();
    let [_, target_y, _] = camera.target();
    let distance = x.hypot(z).hypot(y - target_y);
    camera.on_orbit(
        x.atan2(z) / std::f32::consts::TAU,
        -(y - target_y).atan2(x.hypot(z)) / std::f32::consts::TAU,
        1.0,
    );
    let metres_per_pixel = 2.0 * distance * (FOV_Y_DEGREES.to_radians() / 2.0).tan();
    camera.on_pan(0.0, -target_y / metres_per_pixel, 1.0);
    camera.on_pinch(distance / 7.0);
    camera
}

fn render_imu_preview(
    telemetry: &ImuTelemetryView,
    camera: &OrbitCamera,
    target: ViewportTargetSpec,
    frame: &mut RgbaFrame,
    grid: &mut Vec<LineSegmentVertex>,
    lines: &mut Vec<LineSegmentVertex>,
) {
    let (width, height) = (target.width as usize, target.height as usize);
    frame.width = target.width;
    frame.height = target.height;
    frame.pixels.truncate(width * height * 4);
    frame.pixels.fill(0);
    frame.pixels.resize(width * height * 4, 0);
    let aspect = target.width as f32 / target.height as f32;
    let fixed = imu_view_projection_matrix(aspect);
    let mut lens = camera.projection_matrix(aspect);
    lens[0][0] = fixed[0][0];
    lens[1][1] = fixed[1][1];
    let view = camera.view_matrix();
    let projection = view.map(|column| transform(&lens, column));
    let mut stroke = |matrix: &_, start: [f32; 3], end: [f32; 3], color: [u8; 4]| {
        let [a, b] = [start, end].map(|[x, y, z]| transform(matrix, [x, y, z, 1.0]));
        let Some([lo, hi]) = clip_line(a, b) else { return };
        let [start, end] = [lo, hi].map(|t| {
            let [x, y, _, w] = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
            [(1.0 + x / w) * (width - 1) as f32 * 0.5,
             (1.0 - y / w) * (height - 1) as f32 * 0.5]
        });
        let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = ((start[0] + t * dx).round() as usize).min(width - 1);
            let y = ((start[1] + t * dy).round() as usize).min(height - 1);
            let offset = (y * width + x) * 4;
            frame.pixels[offset..offset + 4].copy_from_slice(&color);
        }
    };
    if grid.is_empty() {
        build_imu_grid_into(grid);
    }
    for [start, end] in grid.as_chunks::<2>().0 {
        stroke(&projection, start.position, end.position, line_color(start.color));
    }

    // Retain the selected case's proportions and orientation in the wireframe fallback.
    let (low, high, color) = match telemetry.model_kind {
        ImuModelKind::OfficialTracker => ([-0.37, -0.11, -0.26], [0.37, 0.13, 0.23], [154, 32, 255, 255]),
        ImuModelKind::Extension => ([-0.16, -0.045, -0.18], [0.16, 0.043, 0.18], [154, 32, 255, 255]),
        ImuModelKind::Butterfly => ([-0.086, -0.022, -0.137], [0.344, 0.022, 0.137], [217, 1, 231, 255]),
    };
    let model = telemetry.model_instance().model_matrix.map(|column| transform(&projection, column));
    let corners: [[f32; 3]; 8] = std::array::from_fn(|i| {
        std::array::from_fn(|axis| if i & (1 << axis) == 0 { low[axis] } else { high[axis] })
    });
    for (i, &start) in corners.iter().enumerate() {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                stroke(&model, start, corners[i | bit], color);
            }
        }
    }
    build_imu_lines_into(telemetry, lines);
    for [start, end] in lines.as_chunks::<2>().0 {
        stroke(&projection, start.position, end.position, line_color(start.color));
    }
}

fn transform(matrix: &[[f32; 4]; 4], [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| matrix[0][i] * x + matrix[1][i] * y + matrix[2][i] * z + matrix[3][i] * w)
}

fn clip_line(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 2]> {
    let planes = |[x, y, z, w]: [f32; 4]| [w + x, w - x, w + y, w - y, z, w - z];
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for (a, b) in planes(a).into_iter().zip(planes(b)) {
        if a < 0.0 && b < 0.0 { return None; }
        if a < 0.0 { lo = lo.max(a / (a - b)); }
        if b < 0.0 { hi = hi.min(a / (a - b)); }
    }
    (lo <= hi).then_some([lo, hi])
}

fn line_color([r, g, b, a]: [f32; 4]) -> [u8; 4] {
    let [r, g, b] = [r, g, b].map(|linear| {
        let srgb = if linear <= 0.003_130_8 { 12.92 * linear } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
        (255.0 * srgb).round() as u8
    });
    [r, g, b, (255.0 * a).round() as u8]
}
