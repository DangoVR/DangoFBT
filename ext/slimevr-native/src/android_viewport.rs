//! Android presentation of the native 3D skeleton and IMU previews.

#![cfg(target_os = "android")]

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nsh_platform_android::jni::{
    JNIEnv, NativeMethod,
    objects::{GlobalRef, JClass, JObject, JValue},
    sys::{jboolean, jfloat, jint, jlong},
};
use nsh_platform_android::{ComponentContext, Components, NativeComponent};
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
use slimevr_viewport::skeleton_scene::LineSegmentVertex;
use slimevr_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose};

use crate::android_platform::load_app_class;
use crate::runtime_singleton::try_shared_engine_handle;
use crate::viewport_presenter::{Generation, ImuSample, ViewportPresenter, preview_target_spec};

const VIEWPORT_VIEW_CLASS: &str = "io.slimevrrust.android.ViewportCanvasView";
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const THROTTLED_FRAME_INTERVAL: Duration = Duration::from_millis(66);
const HEIGHT_REFRESH_INTERVAL: Duration = Duration::from_millis(250);
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;

/// Registers the native Android 3D viewport component with NSH's Android backend.
pub fn register(components: &Components) {
    components.register(
        crate::VIEWPORT_COMPONENT,
        Rc::new(|cx| Box::new(AndroidViewportComponent::new(cx))),
    );
}

static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);
static INSTANCES: Mutex<Option<HashMap<i64, Arc<Mutex<AndroidViewportEntry>>>>> = Mutex::new(None);

fn lookup_instance(handle: i64) -> Option<Arc<Mutex<AndroidViewportEntry>>> {
    INSTANCES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|map| map.get(&handle).cloned())
}

struct AndroidViewportEntry {
    cx: ComponentContext,
    view: GlobalRef,
    state: AndroidViewportState,
}

struct AndroidViewportComponent {
    handle: i64,
    view: GlobalRef,
    entry: Arc<Mutex<AndroidViewportEntry>>,
}

impl AndroidViewportComponent {
    fn new(cx: ComponentContext) -> Self {
        cx.set_size(240.0, 224.0);
        let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
        let view = cx
            .with_env(|env| create_viewport_view(env, cx.android_context().as_obj(), handle))
            .expect("create Android ViewportCanvasView");

        let entry = Arc::new(Mutex::new(AndroidViewportEntry {
            cx,
            view: view.clone(),
            state: AndroidViewportState::new(),
        }));
        INSTANCES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(HashMap::new)
            .insert(handle, Arc::clone(&entry));

        Self {
            handle,
            view,
            entry,
        }
    }

    fn request_tick(&self, env: &mut JNIEnv<'_>) {
        let _ = env.call_method(self.view.as_obj(), "requestImmediateTick", "()V", &[]);
    }
}

fn register_viewport_natives(
    env: &mut JNIEnv<'_>,
    class: &JClass<'_>,
) -> nsh_platform_android::jni::errors::Result<()> {
    static REGISTERED: Once = Once::new();
    let mut err_slot: Option<nsh_platform_android::jni::errors::Error> = None;
    REGISTERED.call_once(|| {
        let methods = [
            NativeMethod {
                name: "nativeOnTick".into(),
                sig: "(JIIF)V".into(),
                fn_ptr: viewport_native_on_tick as *mut std::ffi::c_void,
            },
            NativeMethod {
                name: "nativeOnAttachChanged".into(),
                sig: "(JZ)V".into(),
                fn_ptr: viewport_native_on_attach_changed as *mut std::ffi::c_void,
            },
            NativeMethod {
                name: "nativeOnOrbit".into(),
                sig: "(JFFF)V".into(),
                fn_ptr: viewport_native_on_orbit as *mut std::ffi::c_void,
            },
            NativeMethod {
                name: "nativeOnPan".into(),
                sig: "(JFFF)V".into(),
                fn_ptr: viewport_native_on_pan as *mut std::ffi::c_void,
            },
            NativeMethod {
                name: "nativeOnPinch".into(),
                sig: "(JF)V".into(),
                fn_ptr: viewport_native_on_pinch as *mut std::ffi::c_void,
            },
            NativeMethod {
                name: "nativeOnResetCamera".into(),
                sig: "(J)V".into(),
                fn_ptr: viewport_native_on_reset_camera as *mut std::ffi::c_void,
            },
        ];
        if let Err(err) = env.register_native_methods(class, &methods) {
            err_slot = Some(err);
        }
    });
    match err_slot {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

fn create_viewport_view(
    env: &mut JNIEnv<'_>,
    context: &JObject<'_>,
    handle: i64,
) -> nsh_platform_android::jni::errors::Result<GlobalRef> {
    match load_app_class(env, context, VIEWPORT_VIEW_CLASS).and_then(|class| {
        register_viewport_natives(env, &class)?;
        env.new_object(
            class,
            "(Landroid/content/Context;J)V",
            &[JValue::Object(context), JValue::Long(handle)],
        )
    }) {
        Ok(view) => env.new_global_ref(view),
        Err(err) => {
            log::error!("android viewport: failed to construct {VIEWPORT_VIEW_CLASS}: {err}");
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            let fallback = env.new_object(
                "android/view/View",
                "(Landroid/content/Context;)V",
                &[JValue::Object(context)],
            )?;
            env.new_global_ref(fallback)
        }
    }
}

impl NativeComponent for AndroidViewportComponent {
    fn view(&self) -> &GlobalRef {
        &self.view
    }

    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&Value>) {
        let should_tick = self
            .entry
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .state
            .set_prop(name, value);
        if should_tick {
            self.request_tick(env);
        }
    }

    fn command(&mut self, env: &mut JNIEnv<'_>, name: &str, args: &Value) {
        let should_tick = self
            .entry
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .state
            .command(name, args);
        if should_tick {
            self.request_tick(env);
        }
    }

    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if let Some(map) = INSTANCES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            map.remove(&self.handle);
        }
        let _ = env.call_method(self.view.as_obj(), "detachNative", "()V", &[]);
        self.entry
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .state
            .detach();
    }
}

impl Drop for AndroidViewportComponent {
    fn drop(&mut self) {
        if let Some(map) = INSTANCES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            map.remove(&self.handle);
        }
    }
}

extern "system" fn viewport_native_on_tick(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
    width_px: jint,
    height_px: jint,
    density: jfloat,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let dpi_scale = if density.is_finite() && density > 0.0 {
        density.clamp(1.0, 4.0)
    } else {
        1.0
    };
    let logical_w = width_px.max(0) as f32 / dpi_scale;
    let logical_h = height_px.max(0) as f32 / dpi_scale;
    let Some(target) = preview_target_spec(logical_w, logical_h, dpi_scale) else {
        return;
    };

    let (view_ref, cx, uploaded, advertised) = {
        let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
        if !entry.state.update_frame(target) {
            return;
        }
        let frame_dims = if entry.state.frame.width > 0 && entry.state.frame.height > 0 {
            Some((
                entry.state.frame.width as i32,
                entry.state.frame.height as i32,
                entry.state.frame.pixels.clone(),
            ))
        } else {
            None
        };
        let advertised = frame_dims
            .is_some()
            .then(|| entry.state.advertise())
            .flatten();
        (entry.view.clone(), entry.cx.clone(), frame_dims, advertised)
    };

    if let Some((w, h, pixels)) = uploaded {
        if let Ok(jbytes) = env.byte_array_from_slice(&pixels) {
            let _ = env.call_method(
                view_ref.as_obj(),
                "updateRgbaFrame",
                "([BII)V",
                &[JValue::Object(&jbytes), JValue::Int(w), JValue::Int(h)],
            );
        }
    }
    if let Some(backend) = advertised {
        cx.emit("availability", json!({ "backend": backend }));
    }
}

extern "system" fn viewport_native_on_attach_changed(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
    attached: jboolean,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
    if attached != 0 {
        entry.state.attach();
    } else {
        entry.state.detach();
    }
}

extern "system" fn viewport_native_on_orbit(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
    dx_dp: jfloat,
    dy_dp: jfloat,
    height_dp: jfloat,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
    entry.state.camera.on_orbit(dx_dp, dy_dp, height_dp);
    entry.state.dirty = true;
}

extern "system" fn viewport_native_on_pan(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
    dx_dp: jfloat,
    dy_dp: jfloat,
    height_dp: jfloat,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
    entry.state.camera.on_pan(dx_dp, dy_dp, height_dp);
    entry.state.camera_settling = false;
    entry.state.dirty = true;
}

extern "system" fn viewport_native_on_pinch(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
    span_ratio: jfloat,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
    entry.state.camera.on_pinch(span_ratio);
    entry.state.dirty = true;
}

extern "system" fn viewport_native_on_reset_camera(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    handle: jlong,
) {
    let Some(entry_arc) = lookup_instance(handle) else {
        return;
    };
    let mut entry = entry_arc.lock().unwrap_or_else(|e| e.into_inner());
    entry.state.reset_camera();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Skeleton,
    Imu,
}

struct AndroidViewportState {
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    camera: OrbitCamera,
    rest: StagedSkeletonPose,
    standing_height: f32,
    last_height_refresh: Option<Instant>,
    scene: Scene,
    attached: bool,
    paused: bool,
    throttled: bool,
    dirty: bool,
    camera_settling: bool,
    advertised: bool,
    last_tick: Option<Instant>,
    tracker: Option<TrackerKey>,
    imu_model_override: Option<ImuModelKind>,
    detected_imu_model: ImuModelKind,
    imu_cursor: u64,
    imu_batch: Vec<TelemetrySample>,
    imu_sample: Option<ImuSample>,
    imu_grid: Vec<LineSegmentVertex>,
    imu_lines: Vec<LineSegmentVertex>,
    frame: RgbaFrame,
    gpu: Option<GpuViewportRenderer>,
    gpu_failed: bool,
    gpu_ready: Arc<AtomicBool>,
}

impl AndroidViewportState {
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
            attached: false,
            paused: false,
            throttled: false,
            dirty: true,
            camera_settling: false,
            advertised: false,
            last_tick: None,
            tracker: None,
            imu_model_override: None,
            detected_imu_model: ImuModelKind::OfficialTracker,
            imu_cursor: 0,
            imu_batch: Vec::new(),
            imu_sample: None,
            imu_grid: Vec::new(),
            imu_lines: Vec::new(),
            frame: RgbaFrame::default(),
            gpu: None,
            gpu_failed: false,
            gpu_ready: Arc::new(AtomicBool::new(true)),
        }
    }

    fn attach(&mut self) {
        self.attached = true;
        self.dirty = true;
    }

    fn detach(&mut self) {
        self.attached = false;
        if let Some(id) = self.generation.take() {
            self.presenter.detach_surface(id);
        }
        self.gpu = None;
        self.last_tick = None;
        self.frame = RgbaFrame::default();
        self.camera_settling = false;
    }

    fn ensure_gpu(&mut self) {
        if !self.attached || self.gpu.is_some() || self.gpu_failed {
            return;
        }
        if !self.gpu_ready.swap(false, Ordering::Acquire) {
            return;
        }
        let flag = Arc::clone(&self.gpu_ready);
        if let Some(result) = GpuViewportRenderer::try_new_shared_nonblocking(move || {
            flag.store(true, Ordering::Release);
        }) {
            self.gpu_ready.store(true, Ordering::Release);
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

    fn set_prop(&mut self, name: &str, value: Option<&Value>) -> bool {
        let text = value.and_then(Value::as_str);
        let mut preferences = self.presenter.preferences();
        match name {
            "guideMotion" => {
                if !self.presenter.set_guide_motion(text) {
                    return false;
                }
                self.reset_camera();
                return true;
            }
            "guideView" => {
                if !self.presenter.set_guide_view(text) || self.scene != Scene::Skeleton {
                    return false;
                }
                self.reset_camera();
                return true;
            }
            "guideRun" => {
                let changed = self.presenter.set_guide_run(value.and_then(Value::as_f64));
                self.dirty |= changed;
                return changed;
            }
            "guidePlaying" => {
                let playing = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = self.presenter.set_guide_playing(playing);
                self.dirty |= changed;
                return changed;
            }
            "scene" => {
                let scene = if text == Some("imu") {
                    Scene::Imu
                } else {
                    Scene::Skeleton
                };
                if self.scene == scene {
                    return false;
                }
                self.scene = scene;
                self.reset_camera();
                return true;
            }
            "preset" | "cameraPreset" => {
                return self.set_preset(parse_preset(text).unwrap_or(CameraPreset::NarrowVrMode));
            }
            "style" | "skeletonStyle" | "styleMode" => {
                preferences.skeleton_style = match text {
                    Some("LineSegments" | "lines") => SkeletonStyle::LineSegments,
                    _ => SkeletonStyle::RigidMesh,
                };
            }
            "showMesh" => {
                if let Some(show_mesh) = value.and_then(Value::as_bool) {
                    preferences.skeleton_style = if show_mesh {
                        SkeletonStyle::RigidMesh
                    } else {
                        SkeletonStyle::LineSegments
                    };
                }
            }
            "imuModel" => {
                let next_override = match text {
                    Some("Extension") => Some(ImuModelKind::Extension),
                    Some("Butterfly") => Some(ImuModelKind::Butterfly),
                    Some("OfficialTracker") => Some(ImuModelKind::OfficialTracker),
                    _ => None,
                };
                if self.imu_model_override == next_override {
                    return false;
                }
                self.imu_model_override = next_override;
                preferences.imu_model = next_override.unwrap_or(self.detected_imu_model);
                self.presenter.set_preferences(preferences);
                self.dirty = true;
                return true;
            }
            "paused" => {
                let paused = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = std::mem::replace(&mut self.paused, paused) != paused;
                if paused {
                    self.camera_settling = false;
                    self.frame = RgbaFrame::default();
                    if let Some(gpu) = &mut self.gpu {
                        gpu.release_targets();
                    }
                    self.dirty = true;
                } else if changed {
                    self.dirty = true;
                }
                return changed && !paused;
            }
            "throttled" => {
                let throttled = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = std::mem::replace(&mut self.throttled, throttled) != throttled;
                if changed && !throttled {
                    self.dirty = true;
                    return true;
                }
                return false;
            }
            "trackerKey" => {
                let tracker = text.and_then(parse_tracker_key);
                if tracker == self.tracker {
                    return false;
                }
                self.tracker = tracker;
                self.detected_imu_model = ImuModelKind::OfficialTracker;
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
                let text = args
                    .as_str()
                    .or_else(|| args.get("preset").and_then(Value::as_str));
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
        match self.scene {
            Scene::Skeleton if self.presenter.guide_playing().is_some() => {
                self.camera = self.presenter.guide_camera();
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
            Scene::Imu => self.camera = OrbitCamera::new_imu(),
        }
        self.camera_settling = false;
        self.dirty = true;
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

    fn update_frame(&mut self, target: ViewportTargetSpec) -> bool {
        if !self.attached {
            return false;
        }
        let now = Instant::now();
        if self.throttled
            && !self.dirty
            && self
                .last_tick
                .is_some_and(|last| now.duration_since(last) < THROTTLED_FRAME_INTERVAL)
        {
            return false;
        }
        self.ensure_gpu();
        let id = match self.generation {
            Some(id) if self.presenter.target(id) == Some(&target) => id,
            _ => {
                let id = self.presenter.attach_surface(target);
                self.generation = Some(id);
                self.dirty = true;
                id
            }
        };
        let elapsed = self
            .last_tick
            .replace(now)
            .map_or(FRAME_INTERVAL, |last| now - last);
        let guide = self.presenter.guide_playing();
        if let Some(playing) = guide {
            if !self.paused && (playing || self.dirty) {
                self.dirty |= self.presenter.refresh_guide(now);
            } else if !self.dirty
                && !self
                    .gpu
                    .as_ref()
                    .is_some_and(GpuViewportRenderer::has_pending_readback)
            {
                return false;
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
                if let Some(pose) = self.presenter.staged_pose(id) {
                    let before = self.camera.clone();
                    self.camera.follow_pose(pose, elapsed);
                    let moved = before != self.camera;
                    self.camera_settling = moved;
                    self.dirty |= moved;
                } else {
                    let before = self.camera.clone();
                    self.camera.set_framing_height(self.standing_height);
                    self.camera_settling = false;
                    self.dirty |= before != self.camera;
                }
            } else {
                self.camera_settling = false;
            }
        } else {
            self.camera_settling = false;
        }

        if self.gpu.is_none() && !self.gpu_failed {
            return false;
        }

        let preferences = self.presenter.preferences();
        if self.gpu.is_some() {
            let mut has_new_frame = false;
            if let Some(gpu) = self.gpu.as_mut() {
                match gpu.poll_readback_into(id.raw(), &mut self.frame) {
                    Ok(ReadbackPoll::Ready) => {
                        if self.paused {
                            gpu.release_targets();
                        }
                        has_new_frame = self.frame.width != 0 && self.frame.height != 0;
                    }
                    Ok(
                        ReadbackPoll::Pending | ReadbackPoll::Idle | ReadbackPoll::DiscardedStale,
                    ) => {}
                    Err(_) => {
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
                                if guide.is_some() {
                                    slimevr_viewport::guide::HEIGHT_M
                                } else {
                                    self.standing_height
                                },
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
                    return has_new_frame;
                }
            }
        }

        if !self.dirty {
            return false;
        }
        match self.scene {
            Scene::Skeleton => {
                let pose = self.presenter.staged_pose(id).unwrap_or(&self.rest);
                render_skeleton_preview_rgba_into(pose, &self.camera, target, &mut self.frame);
            }
            Scene::Imu => {
                let telemetry = self.imu_telemetry();
                render_imu_preview(
                    &telemetry,
                    &self.camera,
                    target,
                    &mut self.frame,
                    &mut self.imu_grid,
                    &mut self.imu_lines,
                );
            }
        }
        self.dirty = self.frame.width == 0 || self.frame.height == 0;
        !self.dirty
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
                let sample_changed = !self
                    .imu_sample
                    .is_some_and(|prev| prev.visually_matches(next));
                if sample_changed {
                    self.imu_sample = Some(next);
                }
                if sample_changed || model_changed {
                    self.dirty = true;
                }
                return sample_changed || model_changed;
            }
            if model_changed {
                self.dirty = true;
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
            self.dirty = true;
        }
        changed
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
    Some(TrackerKey {
        slot: slot.parse().ok()?,
        generation: generation.parse().ok()?,
    })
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
        bones[bone.index()] = BoneState::new(head, head + direction, orientation);
    }
    StagedSkeletonPose {
        sequence: 0,
        bones,
        mounts: [None; BONE_COUNT],
    }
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
        let Some([lo, hi]) = clip_line(a, b) else {
            return;
        };
        let [start, end] = [lo, hi].map(|t| {
            let [x, y, _, w] = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
            [
                (1.0 + x / w) * (width - 1) as f32 * 0.5,
                (1.0 - y / w) * (height - 1) as f32 * 0.5,
            ]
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
        stroke(
            &projection,
            start.position,
            end.position,
            line_color(start.color),
        );
    }
    let (low, high, color) = match telemetry.model_kind {
        ImuModelKind::OfficialTracker => (
            [-0.37, -0.11, -0.26],
            [0.37, 0.13, 0.23],
            [154, 32, 255, 255],
        ),
        ImuModelKind::Extension => (
            [-0.16, -0.045, -0.18],
            [0.16, 0.043, 0.18],
            [154, 32, 255, 255],
        ),
        ImuModelKind::Butterfly => (
            [-0.086, -0.022, -0.137],
            [0.344, 0.022, 0.137],
            [217, 1, 231, 255],
        ),
    };
    let model = telemetry
        .model_instance()
        .model_matrix
        .map(|column| transform(&projection, column));
    let corners: [[f32; 3]; 8] = std::array::from_fn(|i| {
        std::array::from_fn(|axis| {
            if i & (1 << axis) == 0 {
                low[axis]
            } else {
                high[axis]
            }
        })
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
        stroke(
            &projection,
            start.position,
            end.position,
            line_color(start.color),
        );
    }
}

fn transform(matrix: &[[f32; 4]; 4], [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| {
        matrix[0][i] * x + matrix[1][i] * y + matrix[2][i] * z + matrix[3][i] * w
    })
}

fn clip_line(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 2]> {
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

fn line_color([r, g, b, a]: [f32; 4]) -> [u8; 4] {
    let [r, g, b] = [r, g, b].map(|linear| {
        let srgb = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (255.0 * srgb).round() as u8
    });
    [r, g, b, (255.0 * a).round() as u8]
}
