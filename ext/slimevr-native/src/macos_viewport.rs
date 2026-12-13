//! AppKit presentation of the native skeleton and IMU previews.

#![cfg(target_os = "macos")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use nsh_platform_macos::objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained, sel,
};
use nsh_platform_macos::objc2_app_kit::{
    NSBitmapFormat, NSBitmapImageRep, NSCalibratedRGBColorSpace, NSEvent, NSEventModifierFlags,
    NSResponder, NSView, NSViewLayerContentsRedrawPolicy,
};
use nsh_platform_macos::objc2_foundation::{
    NSObject, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSTimer,
};
use nsh_platform_macos::{ComponentContext, Components, NativeComponent};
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

use crate::runtime_singleton::try_shared_engine_handle;
use crate::viewport_presenter::{Generation, ImuSample, ViewportPresenter, preview_target_spec};

const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const THROTTLED_FRAME_INTERVAL: Duration = Duration::from_millis(33);
const HEIGHT_REFRESH_INTERVAL: Duration = Duration::from_millis(250);
const WHEEL_STEP: f32 = 100.0;
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;

/// Registers the native 3D viewport with NSH's macOS backend.
pub fn register(components: &Components) {
    components.register(
        crate::VIEWPORT_COMPONENT,
        Rc::new(|cx| Box::new(MacViewportComponent::new(cx))),
    );
}

struct MacViewportComponent {
    view: Retained<ViewportView>,
    timer: Retained<NSTimer>,
}

impl MacViewportComponent {
    fn new(cx: ComponentContext) -> Self {
        let mtm = MainThreadMarker::new().expect("NSH mounts AppKit components on the main thread");
        cx.set_size(240.0, 224.0);
        let view = mtm.alloc::<ViewportView>().set_ivars(ViewportIvars {
            cx,
            state: RefCell::new(MacViewportState::new()),
            drag: Cell::new(None),
            pan_drag: Cell::new(None),
        });
        // SAFETY: Invoke the superclass's designated initializer on the allocated NSView subclass.
        let view: Retained<ViewportView> =
            unsafe { msg_send![super(view), initWithFrame: NSRect::ZERO] };
        view.setWantsLayer(true);
        view.setLayerContentsRedrawPolicy(NSViewLayerContentsRedrawPolicy::DuringViewResize);
        // SAFETY: The target implements slimevrViewportTick:, taking one NSTimer argument.
        // The timer is installed only on the main run loop and invalidated there on drop.
        let timer = unsafe {
            let timer = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
                FRAME_INTERVAL.as_secs_f64(),
                &view,
                sel!(slimevrViewportTick:),
                None,
                true,
            );
            NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
            timer
        };
        Self { view, timer }
    }
}

impl Drop for MacViewportComponent {
    fn drop(&mut self) {
        self.timer.invalidate();
    }
}

impl NativeComponent for MacViewportComponent {
    fn view(&self) -> Retained<NSView> {
        Retained::into_super(self.view.clone())
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) {
        if self.view.ivars().state.borrow_mut().set_prop(name, value) {
            self.view.setNeedsDisplay(true);
        }
    }

    fn command(&mut self, name: &str, args: &Value) {
        if self.view.ivars().state.borrow_mut().command(name, args) {
            self.view.setNeedsDisplay(true);
        }
    }
}

struct ViewportIvars {
    cx: ComponentContext,
    state: RefCell<MacViewportState>,
    drag: Cell<Option<NSPoint>>,
    pan_drag: Cell<Option<NSPoint>>,
}

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = ViewportIvars]
    #[name = "SlimeVRViewportView"]
    struct ViewportView;

    impl ViewportView {
        #[unsafe(method(slimevrViewportTick:))]
        fn tick(&self, _timer: &NSTimer) {
            let visible = !self.isHiddenOrHasHiddenAncestor()
                && self.window().is_some_and(|window| window.isVisible());
            if !visible {
                self.ivars().state.borrow_mut().release_transient_targets();
                return;
            }
            if self.ivars().state.borrow_mut().poll_needs_display() {
                self.setNeedsDisplay(true);
            }
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty_rect: NSRect) {
            let bounds = self.bounds();
            let dpi_scale = self
                .window()
                .map_or(1.0_f32, |window| window.backingScaleFactor() as f32);
            let dpi_scale = if dpi_scale.is_finite() && dpi_scale > 0.0 {
                dpi_scale.clamp(1.0, 4.0)
            } else {
                1.0
            };
            let Some(target) = preview_target_spec(bounds.size.width as f32, bounds.size.height as f32, dpi_scale) else { return };
            let backend = {
                let mut state = self.ivars().state.borrow_mut();
                if state.update_frame(target) {
                    state.upload_bitmap();
                }
                if !state.bitmap.as_ref().is_some_and(|bitmap| bitmap.drawInRect(bounds)) {
                    return;
                }
                state.advertise()
            };
            if let Some(backend) = backend {
                self.ivars().cx.emit("availability", json!({ "backend": backend }));
            }
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            self.ivars().drag.set(Some(self.convertPoint_fromView(event.locationInWindow(), None)));
            if event.clickCount() == 2 {
                self.ivars().state.borrow_mut().reset_camera();
                self.setNeedsDisplay(true);
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            let Some(previous) = self.ivars().drag.replace(Some(point)) else { return };
            let (dx, dy) = ((point.x - previous.x) as f32, (previous.y - point.y) as f32);
            let height = self.bounds().size.height as f32;
            {
                let mut state = self.ivars().state.borrow_mut();
                if event.modifierFlags().contains(NSEventModifierFlags::Shift) {
                    state.camera.on_pan(dx, dy, height);
                    state.camera_settling = false;
                } else {
                    state.camera.on_orbit(dx, dy, height);
                }
                state.dirty = true;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _event: &NSEvent) {
            self.ivars().drag.set(None);
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            self.ivars()
                .pan_drag
                .set(Some(self.convertPoint_fromView(event.locationInWindow(), None)));
        }

        #[unsafe(method(rightMouseDragged:))]
        fn right_mouse_dragged(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            let Some(previous) = self.ivars().pan_drag.replace(Some(point)) else { return };
            let (dx, dy) = ((point.x - previous.x) as f32, (previous.y - point.y) as f32);
            if dx == 0.0 && dy == 0.0 {
                return;
            }
            let height = self.bounds().size.height as f32;
            {
                let mut state = self.ivars().state.borrow_mut();
                state.camera.on_pan(dx, dy, height);
                state.camera_settling = false;
                state.dirty = true;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, _event: &NSEvent) {
            self.ivars().pan_drag.set(None);
        }

        #[unsafe(method(otherMouseDown:))]
        fn other_mouse_down(&self, event: &NSEvent) {
            self.ivars()
                .pan_drag
                .set(Some(self.convertPoint_fromView(event.locationInWindow(), None)));
        }

        #[unsafe(method(otherMouseDragged:))]
        fn other_mouse_dragged(&self, event: &NSEvent) {
            let point = self.convertPoint_fromView(event.locationInWindow(), None);
            let Some(previous) = self.ivars().pan_drag.replace(Some(point)) else { return };
            let (dx, dy) = ((point.x - previous.x) as f32, (previous.y - point.y) as f32);
            if dx == 0.0 && dy == 0.0 {
                return;
            }
            let height = self.bounds().size.height as f32;
            {
                let mut state = self.ivars().state.borrow_mut();
                state.camera.on_pan(dx, dy, height);
                state.camera_settling = false;
                state.dirty = true;
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(otherMouseUp:))]
        fn other_mouse_up(&self, _event: &NSEvent) {
            self.ivars().pan_drag.set(None);
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            let step = if event.hasPreciseScrollingDeltas() { 1.0 } else { WHEEL_STEP };
            let delta = -event.scrollingDeltaY() as f32 * step;
            if delta == 0.0 {
                // SAFETY: Forward the unhandled event to NSView's standard responder method.
                unsafe { msg_send![super(self), scrollWheel: event] }
            } else {
                {
                    let mut state = self.ivars().state.borrow_mut();
                    state.camera.on_zoom(delta);
                    state.dirty = true;
                }
                self.setNeedsDisplay(true);
            }
        }
    }
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Skeleton,
    Imu,
}

struct MacViewportState {
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    camera: OrbitCamera,
    rest: StagedSkeletonPose,
    standing_height: f32,
    last_height_refresh: Option<Instant>,
    scene: Scene,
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
    gpu_ready: std::sync::Arc<std::sync::atomic::AtomicBool>,
    bitmap: Option<Retained<NSBitmapImageRep>>,
}

impl MacViewportState {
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
            gpu_ready: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
            bitmap: None,
        }
    }

    fn ensure_gpu(&mut self) {
        if self.gpu.is_some() || self.gpu_failed {
            return;
        }
        if !self
            .gpu_ready
            .swap(false, std::sync::atomic::Ordering::Acquire)
        {
            return;
        }
        let flag = std::sync::Arc::clone(&self.gpu_ready);
        if let Some(result) = GpuViewportRenderer::try_new_shared_nonblocking(move || {
            flag.store(true, std::sync::atomic::Ordering::Release);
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

    fn poll_needs_display(&mut self) -> bool {
        self.ensure_gpu();
        if self
            .gpu
            .as_ref()
            .is_some_and(GpuViewportRenderer::has_pending_readback)
        {
            return true;
        }
        if self.paused {
            return self.dirty;
        }
        if self.dirty || self.camera_settling {
            return true;
        }
        if let Some(playing) = self.presenter.guide_playing() {
            return playing;
        }
        let Some(engine) = try_shared_engine_handle() else {
            return false;
        };
        match self.scene {
            Scene::Skeleton => {
                let height = (engine.user_eye_height() / 0.936).clamp(0.5, 2.5);
                if (height - self.standing_height).abs() > 1e-3 {
                    return true;
                }
                let prev = self
                    .generation
                    .and_then(|id| self.presenter.staged_pose(id));
                crate::viewport_presenter::skeleton_changed(&engine, prev)
            }
            Scene::Imu => self.refresh_imu(&engine),
        }
    }

    fn release_transient_targets(&mut self) {
        self.bitmap = None;
        self.frame = RgbaFrame::default();
        if let Some(gpu) = &mut self.gpu {
            gpu.release_targets();
        }
        self.dirty = true;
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
                return self.set_preset(parse_preset(text).unwrap_or(CameraPreset::DesktopSidebar));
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
                    self.release_transient_targets();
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
            Scene::Imu => {
                self.camera = imu_camera();
            }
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

impl MacViewportState {
    fn upload_bitmap(&mut self) {
        let RgbaFrame {
            width,
            height,
            pixels,
        } = &self.frame;
        let (width, height) = (*width as isize, *height as isize);
        if width == 0 || height == 0 {
            self.bitmap = None;
            return;
        }
        if !self
            .bitmap
            .as_ref()
            .is_some_and(|bitmap| (bitmap.pixelsWide(), bitmap.pixelsHigh()) == (width, height))
        {
            // SAFETY: Null planes ask AppKit to own the storage. The dimensions and strides
            // describe a tightly packed straight RGBA8 bitmap.
            self.bitmap = unsafe {
                NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
                    NSBitmapImageRep::alloc(), std::ptr::null_mut(), width, height,
                    8, 4, true, false, NSCalibratedRGBColorSpace, NSBitmapFormat::AlphaNonpremultiplied,
                    width * 4, 32,
                )
            };
        }
        if let Some(bitmap) = &self.bitmap {
            let dest = bitmap.bitmapData();
            if dest.is_null() {
                self.bitmap = None;
                return;
            }
            // SAFETY: The bitmap owns a separate, writable buffer of exactly these dimensions,
            // and it is updated and drawn only on the main thread.
            unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), dest, pixels.len()) };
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

fn imu_camera() -> OrbitCamera {
    OrbitCamera::new_imu()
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

    // Retain the selected case's proportions and orientation in the wireframe fallback.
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
