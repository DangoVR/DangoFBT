//! GTK presentation of the native skeleton and IMU software previews.

#![cfg(target_os = "linux")]

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nsh_platform_linux::{ComponentContext, Components, NativeComponent, gtk4 as gtk};
use serde_json::{Value, json};
use slimevr_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneState, HardwareTrackerId, Point, Rotation, SensorSpace,
    SkeletonProportions, TrackerIdentity, TrackerKey, Vector, WorldSpace,
};
use slimevr_host::{EngineHandle, TelemetrySample, TelemetryTopic};
use slimevr_viewport::camera::OrbitCamera;
use slimevr_viewport::frame::{RgbaFrame, ViewportTargetSpec, render_skeleton_preview_rgba_into};
use slimevr_viewport::gpu_renderer::{GpuViewportRenderer, ReadbackPoll};
use slimevr_viewport::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_lines_into, imu_view_projection_matrix,
};
use slimevr_viewport::skeleton_scene::{
    LineSegmentVertex, RigidPartInstance, build_skeleton_instances_into,
};
use slimevr_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose};

use gtk::glib::{self, ControlFlow, Propagation};
use gtk::prelude::{
    AccessibleExtManual, BoxExt, Cast, EventControllerExt, GestureDragExt, GestureExt,
    GestureSingleExt, ObjectExt, WidgetExt,
};

use crate::runtime_singleton::try_shared_engine_handle;
use crate::viewport_presenter::{Generation, ImuSample, ViewportPresenter, preview_target_spec};

const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const THROTTLED_FRAME_INTERVAL: Duration = Duration::from_millis(33);
const HEIGHT_REFRESH_INTERVAL: Duration = Duration::from_millis(250);
const WHEEL_STEP: f32 = 100.0;
const KEY_STEP: f32 = 12.0;
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;

type Matrix = [[f32; 4]; 4];
type BufferPool = Arc<Mutex<PixelPool>>;

struct PixelPool {
    active: bool,
    slots: [Option<Vec<u8>>; 3],
}

impl PixelPool {
    fn new() -> Self {
        Self {
            active: true,
            slots: std::array::from_fn(|_| Some(Vec::new())),
        }
    }

    fn take_slot(&mut self) -> Option<Vec<u8>> {
        if !self.active {
            return None;
        }
        self.slots.iter_mut().find_map(Option::take)
    }

    fn return_slot(&mut self, bytes: Vec<u8>) {
        if !self.active {
            return;
        }
        if let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(bytes);
        }
    }

    fn deactivate(&mut self) {
        self.active = false;
        for slot in self.slots.iter_mut().flatten() {
            *slot = Vec::new();
        }
    }

    fn reactivate(&mut self) {
        self.active = true;
        for slot in &mut self.slots {
            if slot.is_none() {
                *slot = Some(Vec::new());
            }
        }
    }
}

/// Registers the native GTK software viewport for NSH surfaces.
pub fn register(components: &Components) {
    components.register(
        crate::VIEWPORT_COMPONENT,
        Rc::new(|cx| Box::new(SlimeViewportComponent::new(cx))),
    );
}

struct SlimeViewportComponent {
    root: gtk::ScrolledWindow,
    state: Rc<RefCell<ViewportState>>,
}

impl SlimeViewportComponent {
    fn new(cx: ComponentContext) -> Self {
        // NSH sends wheels to a native scroller before its own enclosing Scroll.
        // The viewport owns zoom, so this wrapper never actually scrolls.
        let root = gtk::ScrolledWindow::new();
        root.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Never);
        root.set_kinetic_scrolling(false);
        root.set_hexpand(true);
        root.set_vexpand(true);
        let viewport = gtk::Box::new(gtk::Orientation::Vertical, 0);
        viewport.set_hexpand(true);
        viewport.set_vexpand(true);
        viewport.set_focusable(true);
        viewport.update_property(&[
            gtk::accessible::Property::Label("3D tracking preview"),
            gtk::accessible::Property::Description(
                "Arrow keys orbit, Shift and arrows pan, plus and minus zoom, Home resets the camera.",
            ),
        ]);
        let picture = gtk::Picture::new();
        picture.set_hexpand(true);
        picture.set_vexpand(true);
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk::ContentFit::Contain);
        picture.set_alternative_text(Some("3D tracking preview"));
        viewport.append(&picture);
        root.set_child(Some(&viewport));
        cx.set_size(240.0, 224.0);

        let state = Rc::new(RefCell::new(ViewportState::new()));
        let weak_state = Rc::downgrade(&state);
        let weak_picture = picture.downgrade();
        let unmap_picture = weak_picture.clone();
        let wake_id = register_gtk_wake(weak_state.clone(), weak_picture.clone(), cx.clone());
        state.borrow_mut().wake_id = Some(wake_id);
        install_input(&viewport, &weak_state);
        {
            let weak_state = weak_state.clone();
            let picture = weak_picture;
            root.connect_map(move |_| {
                let Some(state) = weak_state.upgrade() else {
                    return;
                };
                state.borrow_mut().map();
                if let Some(pic) = picture.upgrade() {
                    present_gtk_frame(&state, &pic, &cx);
                }
                let picture = picture.clone();
                let weak_state = weak_state.clone();
                let cx = cx.clone();
                let mut st = state.borrow_mut();
                if st.timer.is_none() {
                    st.timer = Some(glib::timeout_add_local(FRAME_INTERVAL, move || {
                        let (Some(state), Some(picture)) =
                            (weak_state.upgrade(), picture.upgrade())
                        else {
                            return ControlFlow::Break;
                        };
                        present_gtk_frame(&state, &picture, &cx);
                        ControlFlow::Continue
                    }));
                }
            });
        }
        root.connect_unmap(move |_| {
            if let Some(pic) = unmap_picture.upgrade() {
                pic.set_paintable(None::<&gtk::gdk::Paintable>);
            }
            if let Some(state) = weak_state.upgrade() {
                state.borrow_mut().unmap();
            }
        });
        Self { root, state }
    }
}

impl NativeComponent for SlimeViewportComponent {
    fn widget(&self) -> gtk::Widget {
        self.root.clone().upcast()
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) {
        let text = value.and_then(Value::as_str);
        let mut state = self.state.borrow_mut();
        let mut preferences = state.presenter.preferences();
        match name {
            "scene" => {
                let scene = if text == Some("imu") {
                    Scene::Imu
                } else {
                    Scene::Skeleton
                };
                if state.scene != scene {
                    state.scene = scene;
                    state.reset_camera();
                }
            }
            "guideMotion" => {
                if state.presenter.set_guide_motion(text) {
                    state.reset_camera();
                }
            }
            "guideView" => {
                if state.presenter.set_guide_view(text) && state.scene == Scene::Skeleton {
                    state.reset_camera();
                }
            }
            "guideRun" => {
                if state.presenter.set_guide_run(value.and_then(Value::as_f64)) {
                    state.dirty = true;
                }
            }
            "guidePlaying" => {
                if state
                    .presenter
                    .set_guide_playing(value.and_then(Value::as_bool).unwrap_or(false))
                {
                    state.dirty = true;
                }
            }
            "preset" | "cameraPreset" => {
                state.set_preset(parse_preset(text).unwrap_or(CameraPreset::DesktopSidebar))
            }
            "style" | "skeletonStyle" | "styleMode" => {
                preferences.skeleton_style = match text {
                    Some("LineSegments" | "lines") => SkeletonStyle::LineSegments,
                    _ => SkeletonStyle::RigidMesh,
                };
                if preferences != state.presenter.preferences() {
                    state.presenter.set_preferences(preferences);
                    state.dirty = true;
                }
            }
            "showMesh" => {
                if let Some(show_mesh) = value.and_then(Value::as_bool) {
                    preferences.skeleton_style = if show_mesh {
                        SkeletonStyle::RigidMesh
                    } else {
                        SkeletonStyle::LineSegments
                    };
                    if preferences != state.presenter.preferences() {
                        state.presenter.set_preferences(preferences);
                        state.dirty = true;
                    }
                }
            }
            "imuModel" => {
                let next_override = match text {
                    Some("Extension") => Some(ImuModelKind::Extension),
                    Some("Butterfly") => Some(ImuModelKind::Butterfly),
                    Some("OfficialTracker") => Some(ImuModelKind::OfficialTracker),
                    _ => None,
                };
                if state.imu_model_override != next_override {
                    state.imu_model_override = next_override;
                    preferences.imu_model = next_override.unwrap_or(state.detected_imu_model);
                    state.presenter.set_preferences(preferences);
                    state.dirty = true;
                }
            }
            "paused" => {
                let paused = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = std::mem::replace(&mut state.paused, paused) != paused;
                if paused {
                    state.frame = RgbaFrame::default();
                    if let Some(gpu) = &mut state.gpu {
                        gpu.release_targets();
                    }
                    state.dirty = true;
                } else if changed {
                    state.dirty = true;
                }
            }
            "throttled" => {
                let throttled = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = std::mem::replace(&mut state.throttled, throttled) != throttled;
                if changed && !throttled {
                    state.dirty = true;
                }
            }
            "trackerKey" => {
                let tracker = text.and_then(parse_tracker_key);
                if tracker != state.tracker {
                    state.tracker = tracker;
                    state.detected_imu_model = ImuModelKind::OfficialTracker;
                    state.imu_cursor = 0;
                    state.imu_sample = None;
                    state.dirty = true;
                }
            }
            _ => {}
        }
    }

    fn command(&mut self, name: &str, args: &Value) {
        let mut state = self.state.borrow_mut();
        match name {
            "resetCamera" => state.reset_camera(),
            "setPreset" => {
                let text = args
                    .as_str()
                    .or_else(|| args.get("preset").and_then(Value::as_str));
                if let Some(preset) = parse_preset(text) {
                    state.set_preset(preset);
                }
            }
            _ => {}
        }
    }
}

impl Drop for SlimeViewportComponent {
    fn drop(&mut self) {
        let mut st = self.state.borrow_mut();
        if let Some(id) = st.wake_id.take() {
            unregister_gtk_wake(id);
        }
        st.unmap();
    }
}

fn parse_preset(value: Option<&str>) -> Option<CameraPreset> {
    Some(match value? {
        "DesktopSidebar" | "sidebar" => CameraPreset::DesktopSidebar,
        "NarrowVrMode" | "vr-mode" => CameraPreset::NarrowVrMode,
        "ManualProportions" | "manual" => CameraPreset::ManualProportions,
        "ScaledProportions" | "scaled" => CameraPreset::ScaledProportions,
        "CompletionDefault" | "default" => CameraPreset::CompletionDefault,
        _ => return None,
    })
}

fn parse_tracker_key(value: &str) -> Option<TrackerKey> {
    let (slot, generation) = value.split_once(':')?;
    Some(TrackerKey {
        slot: slot.parse().ok()?,
        generation: generation.parse().ok()?,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Skeleton,
    Imu,
}

type GtkWakeEntry = (
    u64,
    Weak<RefCell<ViewportState>>,
    glib::WeakRef<gtk::Picture>,
    ComponentContext,
);

thread_local! {
    static NEXT_GTK_WAKE_ID: Cell<u64> = const { Cell::new(1) };
    static GTK_WAKES: RefCell<Vec<GtkWakeEntry>> = const { RefCell::new(Vec::new()) };
}

fn register_gtk_wake(
    state: Weak<RefCell<ViewportState>>,
    picture: glib::WeakRef<gtk::Picture>,
    cx: ComponentContext,
) -> u64 {
    let id = NEXT_GTK_WAKE_ID.with(|next| {
        let current = next.get();
        next.set(current + 1);
        current
    });
    GTK_WAKES.with(|wakes| {
        let mut list = wakes.borrow_mut();
        list.retain(|(_, st, _, _)| st.strong_count() > 0);
        list.push((id, state, picture, cx));
    });
    id
}

fn unregister_gtk_wake(id: u64) {
    GTK_WAKES.with(|wakes| {
        wakes
            .borrow_mut()
            .retain(|(entry_id, _, _, _)| *entry_id != id);
    });
}

fn invoke_gtk_wake(id: u64) {
    let target = GTK_WAKES.with(|wakes| {
        wakes
            .borrow()
            .iter()
            .find(|(entry_id, _, _, _)| *entry_id == id)
            .and_then(|(_, st, pic, cx)| Some((st.upgrade()?, pic.upgrade()?, cx.clone())))
    });
    if let Some((state, picture, cx)) = target {
        present_gtk_frame(&state, &picture, &cx);
    }
}

fn present_gtk_frame(
    state: &Rc<RefCell<ViewportState>>,
    picture: &gtk::Picture,
    cx: &ComponentContext,
) {
    if !state.borrow().mapped {
        return;
    }
    let dpi_scale = picture.scale_factor().max(1) as f32;
    let Some(target) =
        preview_target_spec(picture.width() as f32, picture.height() as f32, dpi_scale)
    else {
        return;
    };
    let (texture, advertised_backend) = {
        let mut st = state.borrow_mut();
        let tex = st.tick(target, Instant::now());
        let adv = tex.is_some().then(|| st.advertise()).flatten();
        (tex, adv)
    };
    if let Some(texture) = texture {
        picture.set_paintable(Some(&texture));
        if let Some(backend) = advertised_backend {
            cx.emit("availability", json!({ "backend": backend }));
        }
    }
}

struct ViewportState {
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    camera: OrbitCamera,
    rest: StagedSkeletonPose,
    standing_height: f32,
    last_height_refresh: Option<Instant>,
    scene: Scene,
    mapped: bool,
    paused: bool,
    throttled: bool,
    dirty: bool,
    advertised: bool,
    timer: Option<glib::SourceId>,
    wake_id: Option<u64>,
    last_tick: Option<Instant>,
    tracker: Option<TrackerKey>,
    imu_model_override: Option<ImuModelKind>,
    detected_imu_model: ImuModelKind,
    imu_cursor: u64,
    imu_batch: Vec<TelemetrySample>,
    imu_sample: Option<ImuSample>,
    buffers: BufferPool,
    frame: RgbaFrame,
    scratch: FrameScratch,
    gpu: Option<GpuViewportRenderer>,
    gpu_failed: bool,
    gpu_ready: Arc<std::sync::atomic::AtomicBool>,
}

impl ViewportState {
    fn new() -> Self {
        let mut presenter = ViewportPresenter::default();
        let mut standing_height = STANDING_HEIGHT;
        if let Some(engine) = try_shared_engine_handle() {
            standing_height = (engine.user_eye_height() / 0.936).clamp(0.5, 2.5);
            presenter.seed_from_engine(&engine);
        }
        let mut camera = OrbitCamera::new(presenter.preferences().camera_preset, standing_height);
        if let Some(pose) = presenter.latest_staged_pose() {
            camera.follow_pose(pose, Duration::ZERO);
        }
        Self {
            camera,
            presenter,
            generation: None,
            rest: t_pose(),
            standing_height,
            last_height_refresh: None,
            scene: Scene::Skeleton,
            mapped: false,
            paused: false,
            throttled: false,
            dirty: true,
            advertised: false,
            timer: None,
            wake_id: None,
            last_tick: None,
            tracker: None,
            imu_model_override: None,
            detected_imu_model: ImuModelKind::OfficialTracker,
            imu_cursor: 0,
            imu_batch: Vec::new(),
            imu_sample: None,
            buffers: Arc::new(Mutex::new(PixelPool::new())),
            frame: RgbaFrame::default(),
            scratch: FrameScratch::new(),
            gpu: None,
            gpu_failed: false,
            gpu_ready: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        }
    }

    fn map(&mut self) {
        self.mapped = true;
        self.dirty = true;
        self.buffers
            .lock()
            .expect("viewport pixel pool poisoned")
            .reactivate();
    }

    fn ensure_gpu(&mut self) {
        if !self.mapped || self.gpu.is_some() || self.gpu_failed {
            return;
        }
        if !self
            .gpu_ready
            .swap(false, std::sync::atomic::Ordering::Acquire)
        {
            return;
        }
        let flag = Arc::clone(&self.gpu_ready);
        let wake_id = self.wake_id;
        if let Some(result) = GpuViewportRenderer::try_new_shared_nonblocking(move || {
            flag.store(true, std::sync::atomic::Ordering::Release);
            if let Some(id) = wake_id {
                glib::MainContext::default().invoke(move || {
                    invoke_gtk_wake(id);
                });
            }
        }) {
            self.gpu_ready
                .store(true, std::sync::atomic::Ordering::Release);
            match result {
                Ok(gpu) => {
                    self.gpu = Some(gpu);
                    self.dirty = true;
                }
                Err(_) => {
                    self.gpu_failed = true;
                    self.dirty = true;
                }
            }
        }
    }

    fn advertise(&mut self) -> Option<&'static str> {
        if self.gpu.is_none() && !self.gpu_failed {
            return None;
        }
        if std::mem::replace(&mut self.advertised, true) {
            None
        } else if self.gpu.is_some() {
            Some("gpu")
        } else {
            Some("projected-fallback")
        }
    }

    fn set_preset(&mut self, preset: CameraPreset) {
        let mut preferences = self.presenter.preferences();
        if preferences.camera_preset != preset {
            preferences.camera_preset = preset;
            self.presenter.set_preferences(preferences);
            if self.scene == Scene::Skeleton {
                self.reset_camera();
            }
        }
    }

    fn reset_camera(&mut self) {
        match self.scene {
            Scene::Skeleton if self.presenter.guide_playing().is_some() => {
                self.camera = self.presenter.guide_camera();
                self.standing_height = slimevr_viewport::guide::HEIGHT_M;
            }
            Scene::Skeleton => {
                let preset = self.presenter.preferences().camera_preset;
                if let Some(pose) = self.presenter.latest_staged_pose() {
                    let mut camera = OrbitCamera::new(preset, self.standing_height);
                    camera.follow_pose(pose, Duration::ZERO);
                    self.camera = camera;
                } else {
                    self.camera.reset_to_preset(preset, self.standing_height);
                }
            }
            Scene::Imu => self.camera = imu_camera(),
        }
        self.dirty = true;
    }

    fn unmap(&mut self) {
        self.mapped = false;
        if let Some(timer) = self.timer.take() {
            timer.remove();
        }
        if let Some(id) = self.generation.take() {
            self.presenter.detach_surface(id);
        }
        self.gpu = None;
        self.last_tick = None;
        self.frame = RgbaFrame::default();
        self.buffers
            .lock()
            .expect("viewport pixel pool poisoned")
            .deactivate();
    }

    fn imu_telemetry(&self) -> ImuTelemetryView {
        let sample = self.imu_sample;
        ImuTelemetryView {
            rotation_xyzw: sample.map_or([0.0, 0.0, 0.0, 1.0], |s| s.rotation_xyzw),
            accel_mps2: sample.map_or([0.0; 3], |s| s.accel_mps2),
            mag_ut: sample.and_then(|s| s.mag_ut).unwrap_or([0.0; 3]),
            model_kind: self.imu_model_override.unwrap_or(self.detected_imu_model),
            show_accel: sample.is_some(),
            show_mag: sample.and_then(|s| s.mag_ut).is_some(),
        }
    }

    fn take_texture_from_frame(&mut self) -> Option<gtk::gdk::MemoryTexture> {
        let bytes = std::mem::take(&mut self.frame.pixels);
        if self.frame.width == 0 || self.frame.height == 0 {
            self.buffers
                .lock()
                .expect("viewport pixel pool poisoned")
                .return_slot(bytes);
            return None;
        }
        let pixels = PooledPixels {
            bytes,
            pool: self.buffers.clone(),
        };
        let glib_bytes = glib::Bytes::from_owned(pixels);
        Some(gtk::gdk::MemoryTexture::new(
            self.frame.width as i32,
            self.frame.height as i32,
            gtk::gdk::MemoryFormat::R8g8b8a8,
            &glib_bytes,
            self.frame.width as usize * 4,
        ))
    }

    fn tick(
        &mut self,
        target: ViewportTargetSpec,
        now: Instant,
    ) -> Option<gtk::gdk::MemoryTexture> {
        if self.throttled
            && !self.dirty
            && self
                .last_tick
                .is_some_and(|last| now.duration_since(last) < THROTTLED_FRAME_INTERVAL)
        {
            return None;
        }
        self.ensure_gpu();
        let id = match self.generation {
            Some(id) if self.presenter.target(id) == Some(&target) => id,
            Some(id) => {
                self.dirty = true;
                self.presenter.resize_surface(id, target)?
            }
            None => {
                self.dirty = true;
                self.presenter.attach_surface(target)
            }
        };
        self.generation = Some(id);
        let elapsed = self
            .last_tick
            .replace(now)
            .map_or(FRAME_INTERVAL, |last| now - last);
        if self.presenter.guide_playing().is_some() {
            if !self.paused {
                self.dirty |= self.presenter.refresh_guide(now);
            }
        } else if !self.paused {
            if let Some(engine) = try_shared_engine_handle() {
                if self.scene == Scene::Skeleton
                    && self
                        .last_height_refresh
                        .is_none_or(|last| now.duration_since(last) >= HEIGHT_REFRESH_INTERVAL)
                {
                    self.last_height_refresh = Some(now);
                    let height = (engine.user_eye_height() / 0.936).clamp(0.5, 2.5);
                    if (height - self.standing_height).abs() > 1e-3 {
                        self.standing_height = height;
                        self.dirty = true;
                    }
                }
                self.dirty |= match self.scene {
                    Scene::Skeleton => self.presenter.refresh_from_engine(id, now, &engine),
                    Scene::Imu => self.refresh_imu(&engine),
                };
            }
            if self.scene == Scene::Skeleton {
                let before = self.camera.clone();
                if let Some(pose) = self.presenter.staged_pose(id) {
                    self.camera.follow_pose(pose, elapsed);
                } else {
                    self.camera.set_framing_height(self.standing_height);
                }
                self.dirty |= self.camera != before;
            }
        }
        if self.gpu.is_none() && !self.gpu_failed {
            return None;
        }

        let preferences = self.presenter.preferences();
        if self.gpu.is_some() {
            let mut ready_texture = None;
            if self
                .gpu
                .as_ref()
                .is_some_and(GpuViewportRenderer::has_pending_readback)
            {
                // GTK may retain older textures in the render pipeline. Never overwrite
                // their pixels or allocate a fourth in-flight frame when it falls behind.
                let slot_bytes = self
                    .buffers
                    .lock()
                    .expect("viewport pixel pool poisoned")
                    .take_slot()?;
                self.frame.pixels = slot_bytes;
                let poll = self
                    .gpu
                    .as_mut()
                    .expect("checked gpu")
                    .poll_readback_into(id.raw(), &mut self.frame);
                match poll {
                    Ok(ReadbackPoll::Ready) => {
                        if self.paused
                            && let Some(gpu) = &mut self.gpu
                        {
                            gpu.release_targets();
                        }
                        ready_texture = self.take_texture_from_frame();
                    }
                    Ok(
                        ReadbackPoll::Pending | ReadbackPoll::Idle | ReadbackPoll::DiscardedStale,
                    ) => {
                        let bytes = std::mem::take(&mut self.frame.pixels);
                        self.buffers
                            .lock()
                            .expect("viewport pixel pool poisoned")
                            .return_slot(bytes);
                    }
                    Err(_) => {
                        let bytes = std::mem::take(&mut self.frame.pixels);
                        self.buffers
                            .lock()
                            .expect("viewport pixel pool poisoned")
                            .return_slot(bytes);
                        self.gpu = None;
                        self.gpu_failed = true;
                        self.dirty = true;
                    }
                }
            }
            let imu_telemetry = if self.dirty
                && self.scene == Scene::Imu
                && self
                    .gpu
                    .as_ref()
                    .is_some_and(|gpu| !gpu.has_pending_readback())
            {
                Some(self.imu_telemetry())
            } else {
                None
            };
            if let Some(gpu) = self.gpu.as_mut() {
                if self.dirty && !gpu.has_pending_readback() {
                    let submit = match self.scene {
                        Scene::Skeleton => {
                            let pose = self.presenter.staged_pose(id).unwrap_or(&self.rest);
                            gpu.submit_skeleton_rgba(
                                pose,
                                self.standing_height,
                                preferences.skeleton_style,
                                &self.camera,
                                target,
                                id.raw(),
                            )
                        }
                        Scene::Imu => {
                            let telemetry =
                                imu_telemetry.as_ref().expect("precomputed IMU telemetry");
                            gpu.submit_imu_rgba(
                                telemetry,
                                telemetry.model_kind,
                                &self.camera,
                                target,
                                id.raw(),
                            )
                        }
                    };
                    match submit {
                        Ok(_) => {
                            self.dirty = false;
                            if self.paused && !gpu.has_pending_readback() {
                                gpu.release_targets();
                            }
                        }
                        Err(_) => {
                            self.gpu = None;
                            self.gpu_failed = true;
                        }
                    }
                }
                if self.gpu.is_some() {
                    return ready_texture;
                }
            }
        }

        if !self.dirty {
            return None;
        }
        self.frame.pixels = self
            .buffers
            .lock()
            .expect("viewport pixel pool poisoned")
            .take_slot()?;
        match self.scene {
            Scene::Skeleton => {
                let pose = self.presenter.staged_pose(id).unwrap_or(&self.rest);
                match preferences.skeleton_style {
                    SkeletonStyle::LineSegments => render_skeleton_preview_rgba_into(
                        pose,
                        &self.camera,
                        target,
                        &mut self.frame,
                    ),
                    SkeletonStyle::RigidMesh => {
                        self.scratch
                            .skeleton(pose, &self.camera, target, &mut self.frame)
                    }
                }
            }
            Scene::Imu => {
                let telemetry = self.imu_telemetry();
                self.scratch
                    .imu(&telemetry, &self.camera, target, &mut self.frame);
            }
        }
        let texture = self.take_texture_from_frame()?;
        self.dirty = false;
        Some(texture)
    }

    fn refresh_imu(&mut self, engine: &EngineHandle) -> bool {
        let Some(key) = self.tracker else {
            return false;
        };
        let overview = engine.overview_snapshot();
        if let Some(row) = overview.trackers.iter().find(|row| row.key == key) {
            let detected = detect_imu_model(
                row.hardware.as_deref().map(|hw| hw.board_type),
                &row.identity,
            );
            let model_changed =
                std::mem::replace(&mut self.detected_imu_model, detected) != detected;
            let rotation = row.rotation_xyzw.or_else(|| {
                row.rotation_deg.map(|euler_deg| {
                    let [x, y, z] = euler_deg.map(f32::to_radians);
                    Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(x, y, z).xyzw()
                })
            });
            if let Some(rot) = rotation {
                let next = ImuSample {
                    rotation_xyzw: rot,
                    accel_mps2: row.accel_mps2.unwrap_or([0.0; 3]),
                    mag_ut: row.mag_ut,
                };
                let changed = !self
                    .imu_sample
                    .is_some_and(|prev| prev.visually_matches(next));
                if changed {
                    self.imu_sample = Some(next);
                }
                return changed || model_changed;
            }
            if model_changed {
                return true;
            }
        }
        self.imu_batch.clear();
        engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut self.imu_cursor,
            &mut self.imu_batch,
        );
        let Some(TelemetrySample::Imu {
            accel, euler_deg, ..
        }) = self.imu_batch.last()
        else {
            return false;
        };
        let [x, y, z] = euler_deg.map(f32::to_radians);
        let rotation = Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(x, y, z);
        let next = ImuSample {
            rotation_xyzw: rotation.xyzw(),
            accel_mps2: *accel,
            mag_ut: None,
        };
        let changed = !self
            .imu_sample
            .is_some_and(|prev| prev.visually_matches(next));
        if changed {
            self.imu_sample = Some(next);
        }
        changed
    }
}

fn detect_imu_model(board_type: Option<u16>, identity: &TrackerIdentity) -> ImuModelKind {
    if matches!(board_type, Some(25 | 26)) {
        return ImuModelKind::Butterfly;
    }
    if matches!(
        identity,
        TrackerIdentity::Persistent(HardwareTrackerId::Udp { sensor_index, .. }) if *sensor_index > 0
    ) {
        return ImuModelKind::Extension;
    }
    ImuModelKind::OfficialTracker
}

struct PooledPixels {
    bytes: Vec<u8>,
    pool: BufferPool,
}

impl AsRef<[u8]> for PooledPixels {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Drop for PooledPixels {
    fn drop(&mut self) {
        let mut pool = self.pool.lock().expect("viewport pixel pool poisoned");
        if pool.active {
            let bytes = std::mem::take(&mut self.bytes);
            pool.return_slot(bytes);
        }
    }
}

fn install_input(root: &gtk::Box, weak_state: &Weak<RefCell<ViewportState>>) {
    for button in [
        gtk::gdk::BUTTON_PRIMARY,
        gtk::gdk::BUTTON_MIDDLE,
        gtk::gdk::BUTTON_SECONDARY,
    ] {
        let drag = gtk::GestureDrag::new();
        drag.set_button(button);
        let previous = Rc::new(Cell::new([0.0; 2]));
        {
            let previous = previous.clone();
            drag.connect_drag_begin(move |gesture, _, _| {
                previous.set([0.0; 2]);
                if let Some(widget) = gesture.widget() {
                    widget.grab_focus();
                }
            });
        }
        let weak_state = weak_state.clone();
        drag.connect_drag_update(move |gesture, x, y| {
            let [px, py] = previous.replace([x, y]);
            let (dx, dy) = ((x - px) as f32, (y - py) as f32);
            if dx == 0.0 && dy == 0.0 {
                return;
            }
            gesture.set_state(gtk::EventSequenceState::Claimed);
            if let (Some(state), Some(widget)) = (weak_state.upgrade(), gesture.widget()) {
                let mut state = state.borrow_mut();
                let height = widget.height() as f32;
                let shift = gesture
                    .current_event_state()
                    .contains(gtk::gdk::ModifierType::SHIFT_MASK);
                if button == gtk::gdk::BUTTON_PRIMARY && !shift {
                    state.camera.on_orbit(dx, dy, height);
                } else {
                    state.camera.on_pan(dx, dy, height);
                }
                state.dirty = true;
            }
        });
        root.add_controller(drag);
    }
    let click = gtk::GestureClick::new();
    click.set_button(gtk::gdk::BUTTON_PRIMARY);
    {
        let weak_state = weak_state.clone();
        click.connect_pressed(move |_, n_press, _, _| {
            if n_press == 2
                && let Some(state) = weak_state.upgrade()
            {
                state.borrow_mut().reset_camera();
            }
        });
    }
    root.add_controller(click);
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    {
        let weak_state = weak_state.clone();
        scroll.connect_scroll(move |controller, _, dy| {
            let Some(state) = weak_state.upgrade() else {
                return Propagation::Proceed;
            };
            if dy == 0.0 {
                return Propagation::Proceed;
            }
            let step = if controller.unit() == gtk::gdk::ScrollUnit::Wheel {
                WHEEL_STEP
            } else {
                1.0
            };
            let mut state = state.borrow_mut();
            state.camera.on_zoom(dy as f32 * step);
            state.dirty = true;
            Propagation::Stop
        });
    }
    root.add_controller(scroll);

    let keys = gtk::EventControllerKey::new();
    let weak_state = weak_state.clone();
    keys.connect_key_pressed(move |controller, key, _, modifiers| {
        use gtk::gdk::{Key, ModifierType};
        let (Some(state), Some(widget)) = (weak_state.upgrade(), controller.widget()) else {
            return Propagation::Proceed;
        };
        if modifiers.intersects(
            ModifierType::CONTROL_MASK | ModifierType::ALT_MASK | ModifierType::SUPER_MASK,
        ) {
            return Propagation::Proceed;
        }
        let mut state = state.borrow_mut();
        let delta = match key {
            Key::Left => [-KEY_STEP, 0.0],
            Key::Right => [KEY_STEP, 0.0],
            Key::Up => [0.0, -KEY_STEP],
            Key::Down => [0.0, KEY_STEP],
            Key::plus | Key::equal | Key::KP_Add => {
                state.camera.on_zoom(-WHEEL_STEP);
                state.dirty = true;
                return Propagation::Stop;
            }
            Key::minus | Key::KP_Subtract => {
                state.camera.on_zoom(WHEEL_STEP);
                state.dirty = true;
                return Propagation::Stop;
            }
            Key::Home => {
                state.reset_camera();
                return Propagation::Stop;
            }
            _ => return Propagation::Proceed,
        };
        if modifiers.contains(ModifierType::SHIFT_MASK) {
            state
                .camera
                .on_pan(delta[0], delta[1], widget.height() as f32);
        } else {
            state
                .camera
                .on_orbit(delta[0], delta[1], widget.height() as f32);
        }
        state.dirty = true;
        Propagation::Stop
    });
    root.add_controller(keys);
}

fn t_pose() -> StagedSkeletonPose {
    let proportions = SkeletonProportions::DEFAULT;
    let mut bones = [BoneState::DEFAULT; BONE_COUNT];
    let left = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
        Vector::new(0.0, 0.0, 1.0),
        -std::f32::consts::FRAC_PI_2,
    );
    let right = left.inverse();
    let arm_turn = |bone: Bone| match bone.region() {
        BoneRegion::LeftArm | BoneRegion::LeftHand if bone != Bone::LeftShoulder => left,
        BoneRegion::RightArm | BoneRegion::RightHand if bone != Bone::RightShoulder => right,
        _ => Rotation::IDENTITY,
    };
    for bone in Bone::ALL {
        let head =
            bone.parent()
                .map_or(Point::new(0.0, proportions.eye_height().0, 0.0), |parent| {
                    bones[parent.index()].tail
                        + arm_turn(parent).rotate_vector(proportions.head_offset(bone).into_space())
                });
        let direction = arm_turn(bone).rotate_vector(proportions.tail_offset(bone).into_space());
        let orientation = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), direction);
        let mut state = BoneState::new(head, head + direction, orientation);
        if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            state.output_orientation = Rotation::from_two_vectors(
                Vector::new(0.0, -1.0, 0.0),
                Vector::new(0.0, 0.0, -1.0),
            );
        }
        bones[bone.index()] = state;
    }
    StagedSkeletonPose {
        sequence: 0,
        bones,
        mounts: [None; BONE_COUNT],
    }
}

fn imu_camera() -> OrbitCamera {
    OrbitCamera::new_imu()
}

struct FrameScratch {
    depth: Vec<f32>,
    parts: Vec<RigidPartInstance>,
    imu_lines: Vec<LineSegmentVertex>,
    imu_grid: Vec<LineSegmentVertex>,
}

impl FrameScratch {
    fn new() -> Self {
        Self {
            depth: Vec::new(),
            parts: Vec::with_capacity(BONE_COUNT),
            imu_lines: Vec::with_capacity(42),
            imu_grid: Vec::new(),
        }
    }

    fn skeleton(
        &mut self,
        pose: &StagedSkeletonPose,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) {
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        build_skeleton_instances_into(pose, 0.0, &mut self.parts);
        let mut raster = Raster::clear(target, frame, &mut self.depth);
        for part in &self.parts {
            let [low, high] =
                part_bounds(part.bone).map(|corner| corner.map(|mm| f32::from(mm) * 0.001));
            let [x, _, z] = low;
            let [u, _, v] = high;
            let contour = bevel(x, u, z, v);
            let model_to_clip = compose(&projection, &part.model_matrix);
            let [r, g, b, _] = part.base_rgba;
            let color = [r, g, b].map(|value| srgb(value).round() as u8);
            raster.prism(&model_to_clip, &contour, [low[1], high[1]], color);
        }
        slimevr_viewport::frame::overlay_tracker_mounts(pose, camera, target, frame);
    }

    fn imu(
        &mut self,
        telemetry: &ImuTelemetryView,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) {
        let aspect = target.width as f32 / target.height as f32;
        let mut lens = camera.projection_matrix(aspect);
        let fixed = imu_view_projection_matrix(aspect);
        lens[0][0] = fixed[0][0];
        lens[1][1] = fixed[1][1];
        let projection = compose(&lens, &camera.view_matrix());
        if self.imu_grid.is_empty() {
            build_imu_grid_into(&mut self.imu_grid);
        }
        build_imu_lines_into(telemetry, &mut self.imu_lines);
        let mut raster = Raster::clear(target, frame, &mut self.depth);
        raster.lines(&projection, &self.imu_grid);
        let model_to_clip = compose(&projection, &telemetry.model_instance().model_matrix);
        let (contour, thickness, color) = imu_case(telemetry.model_kind);
        raster.prism(&model_to_clip, &contour, thickness, color);
        raster.lines(&projection, &self.imu_lines);
    }
}

// Asset-local bounds in millimetres. The projected preview uses bevelled silhouettes
// in the same rigid transforms as the painted body model.
fn part_bounds(bone: Bone) -> [[i16; 3]; 2] {
    use Bone::*;
    match bone {
        Head => [[-80, -96, -135], [80, 139, 92]],
        Neck => [[-42, -98, -50], [42, 55, 47]],
        UpperChest => [[-163, -157, -150], [163, 70, 122]],
        LowerChest => [[-157, -147, -158], [157, 54, 98]],
        UpperWaist => [[-134, -103, -149], [134, 92, 79]],
        LowerWaist => [[-120, -104, -124], [120, 136, 74]],
        Hip => [[-183, -40, -152], [183, 157, 105]],
        LeftShoulder | RightShoulder => [[-90, -178, -97], [33, -64, 66]],
        LeftUpperArm | RightUpperArm => [[-60, -256, -53], [61, 52, 53]],
        LeftLowerArm | RightLowerArm => [[-44, -256, -55], [37, 15, 50]],
        LeftHand | RightHand => [[-24, -71, -40], [29, 22, 40]],
        LeftUpperLeg | RightUpperLeg => [[-95, -413, -115], [95, 77, 108]],
        LeftLowerLeg | RightLowerLeg => [[-70, -404, -68], [71, 52, 73]],
        LeftFoot | RightFoot => [[-53, -145, -19], [50, 46, 100]],
        LeftBigToe | RightBigToe => [[-13, -39, -22], [12, 11, 9]],
        LeftIndexToe | RightIndexToe => [[-11, -27, -20], [11, 15, 9]],
        LeftMiddleToe | RightMiddleToe => [[-11, -24, -16], [10, 11, 10]],
        LeftRingToe | RightRingToe => [[-10, -21, -11], [10, 8, 9]],
        LeftLittleToe | RightLittleToe => [[-9, -13, -11], [9, 8, 8]],
        LeftThumbMetacarpal | RightThumbMetacarpal => [[-14, -29, -15], [16, 22, 16]],
        LeftThumbProximal | RightThumbProximal => [[-10, -16, -11], [11, 6, 10]],
        LeftThumbDistal | RightThumbDistal => [[-9, -18, -10], [10, 13, 10]],
        LeftIndexProximal | RightIndexProximal | LeftRingProximal | RightRingProximal => {
            [[-9, -32, -9], [10, 5, 9]]
        }
        LeftMiddleProximal | RightMiddleProximal => [[-9, -36, -10], [10, 8, 8]],
        LeftLittleProximal | RightLittleProximal => [[-9, -27, -9], [10, 4, 9]],
        LeftMiddleIntermediate | RightMiddleIntermediate => [[-9, -21, -9], [9, 5, 9]],
        LeftLittleIntermediate | RightLittleIntermediate => [[-9, -15, -9], [9, 6, 9]],
        _ => [[-9, -18, -9], [9, 6, 9]],
    }
}

fn imu_case(kind: ImuModelKind) -> ([[f32; 2]; 8], [f32; 2], [u8; 3]) {
    match kind {
        ImuModelKind::OfficialTracker => (
            bevel(-0.37, 0.37, -0.26, 0.23),
            [-0.11, 0.13],
            [154, 32, 255],
        ),
        ImuModelKind::Extension => (
            bevel(-0.16, 0.16, -0.18, 0.18),
            [-0.045, 0.043],
            [154, 32, 255],
        ),
        ImuModelKind::Butterfly => (
            bevel(-0.086, 0.344, -0.137, 0.137),
            [-0.022, 0.022],
            [217, 1, 231],
        ),
    }
}

fn bevel(x0: f32, x1: f32, z0: f32, z1: f32) -> [[f32; 2]; 8] {
    let b = (x1 - x0).min(z1 - z0) * 0.24;
    [
        [x0 + b, z0],
        [x1 - b, z0],
        [x1, z0 + b],
        [x1, z1 - b],
        [x1 - b, z1],
        [x0 + b, z1],
        [x0, z1 - b],
        [x0, z0 + b],
    ]
}

struct Raster<'a> {
    pixels: &'a mut [[u8; 4]],
    depth: &'a mut [f32],
    width: usize,
    height: usize,
}

impl<'a> Raster<'a> {
    fn clear(
        target: ViewportTargetSpec,
        frame: &'a mut RgbaFrame,
        depth: &'a mut Vec<f32>,
    ) -> Self {
        frame.width = target.width;
        frame.height = target.height;
        let (width, height) = (target.width as usize, target.height as usize);
        let count = width * height;
        frame.pixels.resize(count * 4, 0);
        frame.pixels.fill(0);
        depth.resize(count, f32::INFINITY);
        depth.fill(f32::INFINITY);
        Self {
            pixels: frame.pixels.as_chunks_mut().0,
            depth,
            width,
            height,
        }
    }

    fn prism(
        &mut self,
        model_to_clip: &Matrix,
        contour: &[[f32; 2]; 8],
        [bottom, top]: [f32; 2],
        color: [u8; 3],
    ) {
        let [lower, upper] =
            [bottom, top].map(|y| contour.map(|[x, z]| transform(model_to_clip, [x, y, z, 1.0])));
        let underside = shade(color, 0.82);
        for i in 1..7 {
            self.triangle([lower[0], lower[i], lower[i + 1]], underside);
            self.triangle([upper[0], upper[i], upper[i + 1]], color);
        }
        const SIDE_SHADE: [f32; 8] = [0.93, 0.82, 0.73, 0.68, 0.71, 0.76, 0.82, 0.97];
        for (i, light) in SIDE_SHADE.into_iter().enumerate() {
            let j = (i + 1) % 8;
            let shaded = shade(color, light);
            self.triangle([lower[i], upper[j], lower[j]], shaded);
            self.triangle([lower[i], upper[i], upper[j]], shaded);
        }
    }

    fn triangle(&mut self, vertices: [[f32; 4]; 3], color: [u8; 3]) {
        // Clip only against the near plane here. Bounding boxes and the depth
        // test handle the four viewport sides and the far plane.
        let mut clipped = [[0.0; 4]; 4];
        let mut count = 0;
        for (a, b) in vertices
            .into_iter()
            .zip(vertices.into_iter().cycle().skip(1))
        {
            if a[2] >= 0.0 {
                clipped[count] = a;
                count += 1;
            }
            if (a[2] >= 0.0) != (b[2] >= 0.0) {
                clipped[count] = mix(a, b, a[2] / (a[2] - b[2]));
                count += 1;
            }
        }
        if count >= 3 {
            let [a, b, c, d] = clipped;
            let [a, b, c] = [a, b, c].map(|p| self.project(p));
            self.fill_triangle([a, b, c], color);
            if count == 4 {
                self.fill_triangle([a, c, self.project(d)], color);
            }
        }
    }

    fn project(&self, [x, y, z, w]: [f32; 4]) -> [f32; 3] {
        let inv = w.recip();
        [
            (1.0 + x * inv) * self.width as f32 * 0.5,
            (1.0 - y * inv) * self.height as f32 * 0.5,
            z * inv,
        ]
    }

    fn fill_triangle(&mut self, [a, b, c]: [[f32; 3]; 3], [r, g, b_color]: [u8; 3]) {
        let area = edge(a, b, c[0], c[1]);
        if !area.is_finite() || area.abs() < 0.25 {
            return;
        }
        let left = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let right = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(self.width);
        let top = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let bottom = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(self.height);
        let inv_area = area.recip();
        let dw = [
            (b[1] - c[1]) * inv_area,
            (c[1] - a[1]) * inv_area,
            (a[1] - b[1]) * inv_area,
        ];
        let x = left as f32 + 0.5;
        for y in top..bottom {
            let py = y as f32 + 0.5;
            let [mut u, mut v, mut w] =
                [edge(b, c, x, py), edge(c, a, x, py), edge(a, b, x, py)].map(|e| e * inv_area);
            for px in left..right {
                if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                    let z = u * a[2] + v * b[2] + w * c[2];
                    let index = y * self.width + px;
                    if z <= 1.0 && z < self.depth[index] {
                        self.depth[index] = z;
                        self.pixels[index] = [r, g, b_color, 255];
                    }
                }
                u += dw[0];
                v += dw[1];
                w += dw[2];
            }
        }
    }

    fn lines(&mut self, matrix: &Matrix, lines: &[LineSegmentVertex]) {
        for [start, end] in lines.as_chunks::<2>().0 {
            let [a, b] = [start, end].map(|vertex| {
                let [x, y, z] = vertex.position;
                transform(matrix, [x, y, z, 1.0])
            });
            let Some([lo, hi]) = visible_segment(a, b) else {
                continue;
            };
            let [start_px, end_px] = [lo, hi].map(|t| self.project(mix(a, b, t)));
            let [dx, dy, dz] = std::array::from_fn(|i| end_px[i] - start_px[i]);
            let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
            let dt = 1.0 / steps as f32;
            let convert = |[r, g, b, a]: [f32; 4]| [srgb(r), srgb(g), srgb(b), a * 255.0];
            let [first, last] = [lo, hi].map(|t| convert(mix(start.color, end.color, t)));
            for step in 0..=steps {
                let t = step as f32 * dt;
                let x = (start_px[0] + t * dx) as usize;
                let y = (start_px[1] + t * dy) as usize;
                if x < self.width && y < self.height {
                    let z = start_px[2] + t * dz;
                    let index = y * self.width + x;
                    if z <= self.depth[index] {
                        self.pixels[index] =
                            mix(first, last, t).map(|channel| channel.round() as u8);
                    }
                }
            }
        }
    }
}

fn visible_segment(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 2]> {
    let planes = |[x, y, z, w]: [f32; 4]| [w + x, w - x, w + y, w - y, z, w - z];
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for (a, b) in planes(a).into_iter().zip(planes(b)) {
        if a < 0.0 && b < 0.0 {
            return None;
        }
        if a < 0.0 {
            lo = lo.max(a / (a - b));
        }
        if b < 0.0 {
            hi = hi.min(a / (a - b));
        }
    }
    (lo <= hi).then_some([lo, hi])
}

fn edge(a: [f32; 3], b: [f32; 3], x: f32, y: f32) -> f32 {
    (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
}

fn transform(matrix: &Matrix, [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| {
        matrix[0][i] * x + matrix[1][i] * y + matrix[2][i] * z + matrix[3][i] * w
    })
}

fn compose(a: &Matrix, b: &Matrix) -> Matrix {
    b.map(|column| transform(a, column))
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn srgb(linear: f32) -> f32 {
    let srgb = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    srgb * 255.0
}

fn shade(color: [u8; 3], light: f32) -> [u8; 3] {
    color.map(|value| (f32::from(value) * light).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_resolution_preserves_aspect_within_the_budget() {
        assert!(preview_target_spec(0.0, 500.0, 1.0).is_none());
        let wide = preview_target_spec(1280.0, 720.0, 2.0).unwrap();
        assert_eq!((wide.width, wide.height), (1672, 941));
        let hidpi = preview_target_spec(400.0, 300.0, 2.0).unwrap();
        assert_eq!(
            (hidpi.width, hidpi.height, hidpi.scale_factor),
            (800, 600, 2.0)
        );
        let small = preview_target_spec(24.0, 32.0, 1.0).unwrap();
        assert_eq!((small.width, small.height), (64, 85));
        assert_eq!(preview_target_spec(1.0, 3200.0, 1.0).unwrap().height, 2048);
    }

    #[test]
    fn t_pose_has_both_arms_extended_and_feet_on_the_floor() {
        let pose = t_pose();
        let left = pose.bones[Bone::LeftHand.index()];
        let right = pose.bones[Bone::RightHand.index()];
        assert!(left.tail.0[0] < -0.75 && right.tail.0[0] > 0.75);
        assert!((left.tail.0[1] - right.tail.0[1]).abs() < 1e-5);
        assert!(pose.bones[Bone::LeftFoot.index()].tail.0[1].abs() < 1e-5);
        assert!(
            (pose.bones[Bone::LeftFoot.index()].head.0[1]
                - SkeletonProportions::DEFAULT.foot_distance)
                .abs()
                < 1e-5
        );
    }

    #[test]
    fn draws_distinct_skeleton_styles_and_imu_cases() {
        let target = preview_target_spec(192.0, 192.0, 1.0).unwrap();
        let mut frame = RgbaFrame::default();
        let mut scratch = FrameScratch::new();
        let camera = OrbitCamera::default();
        let pose = t_pose();
        render_skeleton_preview_rgba_into(&pose, &camera, target, &mut frame);
        let lines = frame.pixels.clone();
        scratch.skeleton(&pose, &camera, target, &mut frame);
        assert_ne!(frame.pixels, lines);
        assert!(frame.pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));

        let camera = imu_camera();
        let mut telemetry = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [0.0; 3],
            mag_ut: [0.0; 3],
            model_kind: ImuModelKind::OfficialTracker,
            show_accel: false,
            show_mag: false,
        };
        scratch.imu(&telemetry, &camera, target, &mut frame);
        let official = frame.pixels.clone();
        telemetry.model_kind = ImuModelKind::Extension;
        scratch.imu(&telemetry, &camera, target, &mut frame);
        assert_ne!(frame.pixels, official);
        let extension = frame.pixels.clone();
        telemetry.model_kind = ImuModelKind::Butterfly;
        scratch.imu(&telemetry, &camera, target, &mut frame);
        assert_ne!(frame.pixels, extension);
        assert_ne!(frame.pixels, official);
    }

    #[test]
    fn suppresses_cpu_fallback_flash_while_gpu_init_is_pending() {
        let target = preview_target_spec(128.0, 128.0, 1.0).unwrap();
        let mut state = ViewportState::new();
        state.map();
        // Simulate cold background GPU init still in flight (`gpu: None`, `gpu_failed: false`, `gpu_ready: false`).
        state
            .gpu_ready
            .store(false, std::sync::atomic::Ordering::Release);
        assert!(
            state.tick(target, Instant::now()).is_none(),
            "must not emit CPU fallback texture while async GPU init is still pending"
        );
        assert!(state.dirty, "dirty flag must stay set until GPU arrives");
        assert!(state.advertise().is_none());

        // Only when GPU init genuinely fails may software fallback render.
        state.gpu_failed = true;
        assert!(
            state.tick(target, Instant::now()).is_some(),
            "software fallback must render once gpu_failed is true"
        );
        assert_eq!(state.advertise(), Some("projected-fallback"));
    }

    #[test]
    fn unmap_deactivates_pixel_pool_and_blocks_late_gpu_recreation() {
        let target = preview_target_spec(128.0, 128.0, 1.0).unwrap();
        let mut state = ViewportState::new();
        state.map();
        state.gpu_failed = true;
        let retained_texture = state
            .tick(target, Instant::now())
            .expect("fallback texture");
        assert!(state.mapped);

        // Put a non-empty idle buffer into the pool and simulate unmap while GTK holds a texture.
        state.buffers.lock().unwrap().return_slot(vec![1u8; 4096]);
        state.unmap();
        assert!(!state.mapped);
        assert_eq!(state.frame.pixels.capacity(), 0);
        {
            let pool = state.buffers.lock().unwrap();
            assert!(!pool.active);
            for slot in pool.slots.iter().flatten() {
                assert_eq!(slot.capacity(), 0);
            }
        }

        // Dropping the retained texture after unmap must not restore capacity to the pool.
        drop(retained_texture);
        {
            let pool = state.buffers.lock().unwrap();
            for slot in pool.slots.iter().flatten() {
                assert_eq!(slot.capacity(), 0);
            }
        }

        // Late async GPU wake after unmap must not recreate a renderer.
        state.gpu_failed = false;
        state.ensure_gpu();
        assert!(state.gpu.is_none());
    }
}
