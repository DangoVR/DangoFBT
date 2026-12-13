//! Direct2D presentation of the native skeleton and IMU previews.
//!
//! When running on Direct3D 12 over the same adapter as NSH's Direct3D 11 swapchain,
//! frames resolve directly into shared DXGI BGRA8 textures (`CreateBitmapFromDxgiSurface`)
//! synchronized with a shared GPU fence so zero pixels cross CPU memory.

#![cfg(target_os = "windows")]

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nsh_platform_windows::{
    ComponentContext, Components, NativeComponent, Pointer, PointerKind, Wheel,
};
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
use slimevr_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose, wgpu};
use windows::Win32::Foundation::{
    CloseHandle, GENERIC_ALL, HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Direct2D::{
    Common::{D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT},
    D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap,
    ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext,
};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11Device1, ID3D11Device5, ID3D11DeviceContext4, ID3D11Fence, ID3D11Texture2D,
};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_FENCE_FLAG_SHARED, D3D12_HEAP_FLAG_SHARED, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D,
    D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS,
    D3D12_RESOURCE_STATE_COMMON, D3D12_TEXTURE_LAYOUT_UNKNOWN, ID3D12CommandQueue, ID3D12Device,
    ID3D12Fence, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::{
    Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC},
    IDXGIDevice, IDXGISurface,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, SetCapture};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, GetClassNameW, IsWindow, WM_CAPTURECHANGED, WM_MBUTTONDBLCLK,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_NCDESTROY, WM_RBUTTONDBLCLK, WM_RBUTTONDOWN,
    WM_RBUTTONUP,
};
use windows::core::{BOOL, Interface};
use windows_numerics::Matrix3x2;

use crate::runtime_singleton::try_shared_engine_handle;
use crate::viewport_presenter::{
    DxgiFenceOp, DxgiRingSync, Generation, ImuSample, ViewportPresenter, preview_target_spec,
};

const WATCH_INTERVAL: Duration = Duration::from_millis(33);
const THROTTLED_WATCH_INTERVAL: Duration = Duration::from_millis(33);
const WHEEL_STEP: f32 = 100.0;
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;
const SHARED_SLOTS: usize = 3;

/// Registers the native 3D viewport with NSH's Windows renderer.
pub fn register(components: &Components) {
    components.register(
        crate::VIEWPORT_COMPONENT,
        Rc::new(|cx| Box::new(WinViewportComponent::new(cx))),
    );
}

#[derive(Clone, Copy)]
struct DrawnWatchState {
    scene: Scene,
    guide_playing: Option<bool>,
    standing_height: f32,
    camera_settling: bool,
    skeleton_pose: Option<StagedSkeletonPose>,
    tracker: Option<TrackerKey>,
    imu_sample: Option<ImuSample>,
    detected_imu_model: ImuModelKind,
}

impl Default for DrawnWatchState {
    fn default() -> Self {
        Self {
            scene: Scene::Skeleton,
            guide_playing: None,
            standing_height: STANDING_HEIGHT,
            camera_settling: false,
            skeleton_pose: None,
            tracker: None,
            imu_sample: None,
            detected_imu_model: ImuModelKind::OfficialTracker,
        }
    }
}

struct TickerShared {
    stop: AtomicBool,
    paused: AtomicBool,
    throttled: AtomicBool,
    pending_readback: AtomicBool,
    redraw_in_flight: AtomicBool,
    drawn: Mutex<DrawnWatchState>,
}

impl Default for TickerShared {
    fn default() -> Self {
        Self {
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            throttled: AtomicBool::new(false),
            pending_readback: AtomicBool::new(false),
            redraw_in_flight: AtomicBool::new(false),
            drawn: Mutex::new(DrawnWatchState::default()),
        }
    }
}

fn engine_has_visual_change(engine: &EngineHandle, watch: &DrawnWatchState) -> bool {
    match watch.scene {
        Scene::Skeleton => {
            if watch.camera_settling {
                return true;
            }
            let height = (engine.user_eye_height() / 0.936).clamp(0.5, 2.5);
            if (height - watch.standing_height).abs() > 1e-3 {
                return true;
            }
            crate::viewport_presenter::skeleton_changed(engine, watch.skeleton_pose.as_ref())
        }
        Scene::Imu => {
            let Some(key) = watch.tracker else {
                return false;
            };
            let overview = engine.overview_snapshot();
            let Some(row) = overview.trackers.iter().find(|row| row.key == key) else {
                return false;
            };
            let detected = detect_imu_model(
                row.hardware.as_deref().map(|hw| hw.board_type),
                &row.identity,
            );
            if detected != watch.detected_imu_model {
                return true;
            }
            let rotation = row.rotation_xyzw.or_else(|| {
                row.rotation_deg.map(|euler_deg| {
                    let [x, y, z] = euler_deg.map(f32::to_radians);
                    Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(x, y, z).xyzw()
                })
            });
            let Some(rot) = rotation else {
                return false;
            };
            let candidate = ImuSample {
                rotation_xyzw: rot,
                accel_mps2: row.accel_mps2.unwrap_or([0.0; 3]),
                mag_ut: row.mag_ut,
            };
            !watch
                .imu_sample
                .is_some_and(|prev| prev.visually_matches(candidate))
        }
    }
}

const PAN_BTN_RIGHT: u8 = 1 << 0;
const PAN_BTN_MIDDLE: u8 = 1 << 1;
const MK_RBUTTON_MASK: usize = 0x0002;
const MK_MBUTTON_MASK: usize = 0x0010;
const VIEWPORT_SUBCLASS_ID: usize = 0x534C_5652;

struct WinPanTarget {
    cx: ComponentContext,
    state: Rc<RefCell<WinViewportState>>,
    drawn_rect_px: Cell<Option<RECT>>,
    dpi_scale: Cell<(f32, f32)>,
    view_height: Cell<f32>,
    hovered: Cell<bool>,
    pointer_seen: Cell<bool>,
    alive: Cell<bool>,
}

impl WinPanTarget {
    fn hits_client_px(&self, x: i32, y: i32) -> bool {
        if !self.alive.get() {
            return false;
        }
        if self
            .state
            .try_borrow()
            .is_ok_and(|st| st.paused || st.is_guide())
        {
            return false;
        }
        let Some(rect) = self.drawn_rect_px.get() else {
            return false;
        };
        let inside = x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom;
        if !inside {
            return false;
        }
        // Respect floating NSH overlays (e.g. Reset Camera / height cards) when hover has run.
        !self.pointer_seen.get() || self.hovered.get()
    }

    fn pan_by_px(&self, dx_px: i32, dy_px: i32) {
        if dx_px == 0 && dy_px == 0 {
            return;
        }
        let (sx, sy) = self.dpi_scale.get();
        let dx = dx_px as f32 / sx.max(1.0);
        let dy = dy_px as f32 / sy.max(1.0);
        let height = self.view_height.get();
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.camera.on_pan(dx, dy, height);
            state.camera_settling = false;
            state.dirty = true;
        }
        self.cx.redraw();
    }
}

#[derive(Default)]
struct ThreadPanDispatcher {
    targets: Vec<Weak<WinPanTarget>>,
    subclassed_hwnds: Vec<isize>,
    active: Option<(Weak<WinPanTarget>, u8, (i32, i32))>,
}

thread_local! {
    static PAN_DISPATCHER: RefCell<ThreadPanDispatcher> = RefCell::default();
}

fn ensure_thread_windows_subclassed() {
    const NSH_WINDOW_CLASS: [u16; 9] = [
        b'N' as u16,
        b's' as u16,
        b'h' as u16,
        b'W' as u16,
        b'i' as u16,
        b'n' as u16,
        b'd' as u16,
        b'o' as u16,
        b'w' as u16,
    ];
    let mut found: Vec<HWND> = Vec::new();
    unsafe extern "system" fn collect_nsh_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let mut class_buf = [0u16; 32];
        // SAFETY: `class_buf` is a valid stack buffer; `hwnd` comes from `EnumThreadWindows`.
        let len = unsafe { GetClassNameW(hwnd, &mut class_buf) };
        if len == NSH_WINDOW_CLASS.len() as i32
            && class_buf[..NSH_WINDOW_CLASS.len()] == NSH_WINDOW_CLASS
        {
            // SAFETY: `lparam` points to `found` on the current stack frame.
            unsafe { (&mut *(lparam.0 as *mut Vec<HWND>)).push(hwnd) };
        }
        BOOL(1)
    }
    // SAFETY: Enumerates top-level windows on the current UI thread synchronously.
    let _ = unsafe {
        EnumThreadWindows(
            GetCurrentThreadId(),
            Some(collect_nsh_windows),
            LPARAM((&raw mut found) as isize),
        )
    };
    PAN_DISPATCHER.with(|cell| {
        let mut disp = cell.borrow_mut();
        disp.subclassed_hwnds.retain(|&raw| {
            // SAFETY: `IsWindow` safely validates any integer handle value without dereferencing it.
            unsafe { IsWindow(Some(HWND(raw as *mut _))).as_bool() }
        });
        for hwnd in found {
            let key = hwnd.0 as isize;
            if !disp.subclassed_hwnds.contains(&key) {
                // SAFETY: `hwnd` belongs to the current UI thread; `viewport_wnd_subclass`
                // delegates to `DefSubclassProc` and removes itself on `WM_NCDESTROY`.
                if unsafe {
                    SetWindowSubclass(hwnd, Some(viewport_wnd_subclass), VIEWPORT_SUBCLASS_ID, 0)
                }
                .as_bool()
                {
                    disp.subclassed_hwnds.push(key);
                }
            }
        }
    });
}

unsafe extern "system" fn viewport_wnd_subclass(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _ref_data: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        PAN_DISPATCHER.with(|cell| {
            let mut disp = cell.borrow_mut();
            disp.subclassed_hwnds.retain(|&h| h != hwnd.0 as isize);
            disp.active = None;
        });
        // SAFETY: Unregisters this subclass before passing `WM_NCDESTROY` down the chain.
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(viewport_wnd_subclass), VIEWPORT_SUBCLASS_ID);
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
    }

    // Run NSH's own window procedure first so hover tracking and mouse capture stay in sync.
    // SAFETY: Valid subclass chain call on the UI thread.
    let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    let px = (lparam.0 & 0xFFFF) as i16 as i32;
    let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;

    match msg {
        WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => handle_pan_down(hwnd, px, py, PAN_BTN_RIGHT),
        WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => handle_pan_down(hwnd, px, py, PAN_BTN_MIDDLE),
        WM_MOUSEMOVE => handle_pan_move(wparam, px, py),
        WM_RBUTTONUP => handle_pan_up(PAN_BTN_RIGHT),
        WM_MBUTTONUP => handle_pan_up(PAN_BTN_MIDDLE),
        WM_CAPTURECHANGED => {
            PAN_DISPATCHER.with(|cell| cell.borrow_mut().active = None);
        }
        _ => {}
    }
    result
}

fn handle_pan_down(hwnd: HWND, x: i32, y: i32, btn_bit: u8) {
    PAN_DISPATCHER.with(|cell| {
        let mut disp = cell.borrow_mut();
        disp.targets.retain(|w| w.strong_count() > 0);
        if let Some((_, buttons, last_pt)) = &mut disp.active {
            *buttons |= btn_bit;
            *last_pt = (x, y);
            return;
        }
        let hit = disp
            .targets
            .iter()
            .rev()
            .find_map(|weak| weak.upgrade().filter(|t| t.hits_client_px(x, y)));
        if let Some(target) = hit {
            // SAFETY: Ensures `hwnd` holds mouse capture for drags extending outside the window.
            unsafe {
                if GetCapture() != hwnd {
                    let _ = SetCapture(hwnd);
                }
            }
            disp.active = Some((Rc::downgrade(&target), btn_bit, (x, y)));
        }
    });
}

fn handle_pan_move(wparam: WPARAM, x: i32, y: i32) {
    let step = PAN_DISPATCHER.with(|cell| {
        let mut disp = cell.borrow_mut();
        let (weak, mut buttons, last_pt) = disp.active.take()?;
        if (wparam.0 & MK_RBUTTON_MASK) == 0 {
            buttons &= !PAN_BTN_RIGHT;
        }
        if (wparam.0 & MK_MBUTTON_MASK) == 0 {
            buttons &= !PAN_BTN_MIDDLE;
        }
        let target = weak.upgrade().filter(|t| t.alive.get())?;
        if buttons == 0 {
            return None;
        }
        let delta = (x - last_pt.0, y - last_pt.1);
        disp.active = Some((weak, buttons, (x, y)));
        Some((target, delta))
    });
    if let Some((target, (dx, dy))) = step {
        target.pan_by_px(dx, dy);
    }
}

fn handle_pan_up(btn_bit: u8) {
    PAN_DISPATCHER.with(|cell| {
        let mut disp = cell.borrow_mut();
        if let Some((_, buttons, _)) = &mut disp.active {
            *buttons &= !btn_bit;
            if *buttons == 0 {
                disp.active = None;
            }
        }
    });
}

struct WinViewportComponent {
    cx: ComponentContext,
    state: Rc<RefCell<WinViewportState>>,
    ticker: Arc<TickerShared>,
    watcher: Option<std::thread::JoinHandle<()>>,
    drag: Option<(f32, f32)>,
    pan_target: Rc<WinPanTarget>,
}

impl WinViewportComponent {
    fn new(cx: ComponentContext) -> Self {
        cx.set_size(240.0, 224.0);
        let ticker = Arc::new(TickerShared::default());
        let state = Rc::new(RefCell::new(WinViewportState::new(
            cx.clone(),
            Arc::clone(&ticker),
        )));
        let pan_target = Rc::new(WinPanTarget {
            cx: cx.clone(),
            state: Rc::clone(&state),
            drawn_rect_px: Cell::new(None),
            dpi_scale: Cell::new((1.0, 1.0)),
            view_height: Cell::new(224.0),
            hovered: Cell::new(false),
            pointer_seen: Cell::new(false),
            alive: Cell::new(true),
        });
        PAN_DISPATCHER.with(|cell| {
            let mut disp = cell.borrow_mut();
            disp.targets.retain(|w| w.strong_count() > 0);
            disp.targets.push(Rc::downgrade(&pan_target));
        });
        ensure_thread_windows_subclassed();

        let watch_shared = Arc::clone(&ticker);
        let ticker_cx = cx.clone();
        let watcher = std::thread::Builder::new()
            .name("slimevr-viewport-watch".into())
            .spawn(move || {
                loop {
                    let interval = if watch_shared.throttled.load(Ordering::Relaxed) {
                        THROTTLED_WATCH_INTERVAL
                    } else {
                        WATCH_INTERVAL
                    };
                    std::thread::sleep(interval);
                    if watch_shared.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if watch_shared.redraw_in_flight.load(Ordering::Acquire) {
                        continue;
                    }
                    let changed = if watch_shared.pending_readback.load(Ordering::Acquire) {
                        true
                    } else if watch_shared.paused.load(Ordering::Relaxed) {
                        false
                    } else {
                        let guard = watch_shared.drawn.lock().expect("viewport watch poisoned");
                        match guard.guide_playing {
                            Some(false) => {
                                drop(guard);
                                std::thread::park();
                                continue;
                            }
                            Some(true) => true,
                            None => try_shared_engine_handle()
                                .is_some_and(|engine| engine_has_visual_change(&engine, &guard)),
                        }
                    };
                    if changed && !watch_shared.redraw_in_flight.swap(true, Ordering::AcqRel) {
                        ticker_cx.redraw();
                    }
                }
            })
            .ok();
        Self {
            cx,
            state,
            ticker,
            watcher,
            drag: None,
            pan_target,
        }
    }
}

impl Drop for WinViewportComponent {
    fn drop(&mut self) {
        self.pan_target.alive.set(false);
        self.pan_target.drawn_rect_px.set(None);
        PAN_DISPATCHER.with(|cell| {
            let mut disp = cell.borrow_mut();
            disp.targets
                .retain(|w| w.upgrade().is_some_and(|t| t.alive.get()));
            if disp
                .active
                .as_ref()
                .is_some_and(|(w, _, _)| !w.upgrade().is_some_and(|t| t.alive.get()))
            {
                disp.active = None;
            }
        });
        self.ticker.stop.store(true, Ordering::Relaxed);
        if let Some(watcher) = &self.watcher {
            watcher.thread().unpark();
        }
    }
}

impl NativeComponent for WinViewportComponent {
    fn draw(&self, dc: &ID2D1DeviceContext, (width, height): (f32, f32)) {
        self.ticker.redraw_in_flight.store(false, Ordering::Release);
        self.pan_target.view_height.set(height);
        let (mut dpi_x, mut dpi_y) = (96.0_f32, 96.0_f32);
        // SAFETY: NSH supplies the live context on its drawing thread; both out-pointers are valid.
        unsafe { dc.GetDpi(&mut dpi_x, &mut dpi_y) };
        let dpi_x = if dpi_x.is_finite() && dpi_x >= 96.0 {
            dpi_x
        } else {
            96.0
        };
        let dpi_y = if dpi_y.is_finite() && dpi_y >= 96.0 {
            dpi_y
        } else {
            96.0
        };
        let scale_x = (dpi_x / 96.0).clamp(1.0, 4.0);
        let scale_y = (dpi_y / 96.0).clamp(1.0, 4.0);
        self.pan_target.dpi_scale.set((scale_x, scale_y));

        let mut transform = Matrix3x2::identity();
        // SAFETY: Queries the current DIP-to-window transform on NSH's live Direct2D context.
        unsafe { dc.GetTransform(&mut transform) };
        self.pan_target.drawn_rect_px.set(Some(RECT {
            left: (transform.M31 * scale_x).round() as i32,
            top: (transform.M32 * scale_y).round() as i32,
            right: ((transform.M31 + width * transform.M11) * scale_x).round() as i32,
            bottom: ((transform.M32 + height * transform.M22) * scale_y).round() as i32,
        }));
        ensure_thread_windows_subclassed();

        let dpi_scale = scale_x.max(scale_y);
        let Some(target) = preview_target_spec(width, height, dpi_scale) else {
            self.state.borrow_mut().release_transient_targets();
            return;
        };
        // SAFETY: NSH supplies the live context on its drawing thread.
        let Ok(device) = (unsafe { dc.GetDevice() }) else {
            return;
        };
        let backend = {
            let mut state = self.state.borrow_mut();
            state.draw_into_d2d(dc, &device, (dpi_x, dpi_y), (width, height), target)
        };
        if self.ticker.pending_readback.load(Ordering::Acquire)
            && let Some(watcher) = &self.watcher
        {
            watcher.thread().unpark();
        }
        if let Some(backend) = backend {
            self.cx.emit("availability", json!({ "backend": backend }));
        }
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) {
        if self.state.borrow_mut().set_prop(name, value) {
            if let Some(watcher) = &self.watcher {
                watcher.thread().unpark();
            }
            self.cx.redraw();
        }
    }

    fn command(&mut self, name: &str, args: &Value) {
        if self.state.borrow_mut().command(name, args) {
            self.cx.redraw();
        }
    }

    fn hit(&self, _x: f32, _y: f32, _size: (f32, f32)) -> bool {
        !self.state.borrow().is_guide()
    }

    fn pointer(&mut self, event: &Pointer) -> bool {
        if self.state.borrow().is_guide() {
            return false;
        }
        self.pan_target.pointer_seen.set(true);
        match event.kind {
            PointerKind::Down => {
                self.pan_target.hovered.set(true);
                self.drag = Some((event.x, event.y));
                if event.clicks == 2 {
                    self.state.borrow_mut().reset_camera();
                    self.cx.redraw();
                }
                true
            }
            PointerKind::Move => {
                self.pan_target.hovered.set(true);
                let Some((x, y)) = self.drag.as_mut() else {
                    return false;
                };
                let (dx, dy) = (event.x - *x, event.y - *y);
                (*x, *y) = (event.x, event.y);
                if dx != 0.0 || dy != 0.0 {
                    let height = self.pan_target.view_height.get();
                    let mut state = self.state.borrow_mut();
                    if event.shift {
                        state.camera.on_pan(dx, dy, height);
                        state.camera_settling = false;
                    } else {
                        state.camera.on_orbit(dx, dy, height);
                    }
                    state.dirty = true;
                    drop(state);
                    self.cx.redraw();
                }
                true
            }
            PointerKind::Leave => {
                self.pan_target.hovered.set(false);
                false
            }
            PointerKind::Up | PointerKind::Cancel => self.drag.take().is_some(),
            _ => false,
        }
    }

    fn wheel(&mut self, event: &Wheel) -> bool {
        if self.state.borrow().is_guide() {
            return false;
        }
        let delta = if event.precise {
            event.dy
        } else {
            event.notches_y * WHEEL_STEP
        };
        if delta == 0.0 {
            return false;
        }
        let mut state = self.state.borrow_mut();
        state.camera.on_zoom(delta);
        state.dirty = true;
        drop(state);
        self.cx.redraw();
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Skeleton,
    Imu,
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Closes the shared NT kernel handle owned exclusively by this wrapper.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
}

struct SharedDxgiSlot {
    _wgpu_texture: wgpu::Texture,
    wgpu_view: wgpu::TextureView,
    d2d_bitmap: ID2D1Bitmap1,
    _handle: OwnedHandle,
}

fn create_shared_fence(
    raw_d3d12: &ID3D12Device,
    d3d11_5: &ID3D11Device5,
) -> Option<(ID3D12Fence, ID3D11Fence, OwnedHandle)> {
    // SAFETY: Creates a cross-API shared fence starting at 0 on the live D3D12 device.
    let d3d12_fence: ID3D12Fence =
        unsafe { raw_d3d12.CreateFence(0, D3D12_FENCE_FLAG_SHARED) }.ok()?;
    // SAFETY: Exports an NT shared handle for the fence; OwnedHandle closes it on drop.
    let raw_handle =
        unsafe { raw_d3d12.CreateSharedHandle(&d3d12_fence, None, GENERIC_ALL.0, None) }.ok()?;
    let handle = OwnedHandle(raw_handle);
    let mut d3d11_fence: Option<ID3D11Fence> = None;
    // SAFETY: Opens the shared D3D12 fence on NSH's D3D11 device on the same adapter.
    unsafe { d3d11_5.OpenSharedFence(handle.0, &mut d3d11_fence) }.ok()?;
    Some((d3d12_fence, d3d11_fence?, handle))
}

struct SharedDxgiTarget {
    shared_device_id: u64,
    width: u32,
    height: u32,
    dpi: (f32, f32),
    d3d12_queue: ID3D12CommandQueue,
    d3d12_render_ready: ID3D12Fence,
    d3d11_render_ready: ID3D11Fence,
    _render_ready_handle: OwnedHandle,
    d3d12_present_release: ID3D12Fence,
    d3d11_present_release: ID3D11Fence,
    _present_release_handle: OwnedHandle,
    d3d11_ctx4: ID3D11DeviceContext4,
    sync: DxgiRingSync<SHARED_SLOTS>,
    slots: [SharedDxgiSlot; SHARED_SLOTS],
}

impl SharedDxgiTarget {
    fn create(
        dc: &ID2D1DeviceContext,
        d3d11: &ID3D11Device,
        gpu: &GpuViewportRenderer,
        width: u32,
        height: u32,
        dpi: (f32, f32),
    ) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let dxgi_dev: IDXGIDevice = d3d11.cast().ok()?;
        // SAFETY: Queries the DXGI adapter backing NSH's live D3D11 device.
        let d3d11_adapter = unsafe { dxgi_dev.GetAdapter() }.ok()?;
        // SAFETY: Reads the adapter descriptor to compare hardware LUIDs.
        let d3d11_luid = unsafe { d3d11_adapter.GetDesc() }.ok()?.AdapterLuid;

        // SAFETY: Inspects the raw D3D12 device and queue solely to create shared resources/fences.
        let (raw_d3d12, d3d12_queue): (ID3D12Device, ID3D12CommandQueue) = unsafe {
            let dev = gpu
                .device()
                .as_hal::<wgpu::hal::api::Dx12>()
                .map(|hal| hal.raw_device().clone())?;
            let queue = gpu
                .queue()
                .as_hal::<wgpu::hal::api::Dx12>()
                .map(|hal| hal.as_raw().clone())?;
            (dev, queue)
        };
        // SAFETY: Queries the LUID of the live D3D12 device.
        let d3d12_luid = unsafe { raw_d3d12.GetAdapterLuid() };
        if d3d11_luid.LowPart != d3d12_luid.LowPart || d3d11_luid.HighPart != d3d12_luid.HighPart {
            return None;
        }

        let d3d11_5: ID3D11Device5 = d3d11.cast().ok()?;
        let (d3d12_render_ready, d3d11_render_ready, render_ready_handle) =
            create_shared_fence(&raw_d3d12, &d3d11_5)?;
        let (d3d12_present_release, d3d11_present_release, present_release_handle) =
            create_shared_fence(&raw_d3d12, &d3d11_5)?;
        // SAFETY: Obtains the immediate context of NSH's D3D11 device on the UI thread.
        let d3d11_ctx4: ID3D11DeviceContext4 =
            unsafe { d3d11.GetImmediateContext() }.ok()?.cast().ok()?;
        let d3d11_1: ID3D11Device1 = d3d11.cast().ok()?;

        let mut built_slots = Vec::with_capacity(SHARED_SLOTS);
        for _ in 0..SHARED_SLOTS {
            built_slots.push(Self::create_slot(
                dc,
                &d3d11_1,
                gpu.device(),
                &raw_d3d12,
                width,
                height,
                dpi,
            )?);
        }
        let slots: [SharedDxgiSlot; SHARED_SLOTS] = built_slots.try_into().ok()?;

        Some(Self {
            shared_device_id: gpu.shared_device_id(),
            width,
            height,
            dpi,
            d3d12_queue,
            d3d12_render_ready,
            d3d11_render_ready,
            _render_ready_handle: render_ready_handle,
            d3d12_present_release,
            d3d11_present_release,
            _present_release_handle: present_release_handle,
            d3d11_ctx4,
            sync: DxgiRingSync::new(),
            slots,
        })
    }

    fn matches(&self, shared_device_id: u64, width: u32, height: u32, dpi: (f32, f32)) -> bool {
        self.shared_device_id == shared_device_id
            && self.width == width
            && self.height == height
            && (self.dpi.0 - dpi.0).abs() <= 0.5
            && (self.dpi.1 - dpi.1).abs() <= 0.5
    }

    fn create_slot(
        dc: &ID2D1DeviceContext,
        d3d11_1: &ID3D11Device1,
        wgpu_device: &wgpu::Device,
        raw_d3d12: &ID3D12Device,
        width: u32,
        height: u32,
        (dpi_x, dpi_y): (f32, f32),
    ) -> Option<SharedDxgiSlot> {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Alignment: 0,
            Width: u64::from(width),
            Height: height,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
                | D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS,
        };
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let mut resource: Option<ID3D12Resource> = None;
        // SAFETY: Commits a shared 2D BGRA8 render-target texture on the live D3D12 device.
        unsafe {
            raw_d3d12.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_SHARED,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut resource,
            )
        }
        .ok()?;
        let resource = resource?;
        // SAFETY: Exports an NT shared handle for the committed texture; closed by OwnedHandle.
        let raw_handle =
            unsafe { raw_d3d12.CreateSharedHandle(&resource, None, GENERIC_ALL.0, None) }.ok()?;
        let handle = OwnedHandle(raw_handle);

        // SAFETY: Opens the shared texture on NSH's D3D11 device and wraps its DXGI surface in D2D.
        let d3d11_tex: ID3D11Texture2D = unsafe { d3d11_1.OpenSharedResource1(handle.0) }.ok()?;
        let surface: IDXGISurface = d3d11_tex.cast().ok()?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi_x,
            dpiY: dpi_y,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        // SAFETY: `surface` belongs to `dc`'s D3D11 device; `props` matches its BGRA8 format.
        let d2d_bitmap = unsafe { dc.CreateBitmapFromDxgiSurface(&surface, Some(&props)) }.ok()?;

        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        // SAFETY: `resource` matches the exact 2D 1-mip 1-sample Bgra8Unorm descriptor below,
        // and every render pass clears the attachment before drawing.
        let wgpu_texture = unsafe {
            let hal_tex = wgpu::hal::dx12::Device::texture_from_raw(
                resource,
                wgpu::TextureFormat::Bgra8Unorm,
                wgpu::TextureDimension::D2,
                size,
                1,
                1,
            );
            wgpu_device.create_texture_from_hal::<wgpu::hal::api::Dx12>(
                hal_tex,
                &wgpu::TextureDescriptor {
                    label: Some("SlimeVR shared DXGI viewport"),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Bgra8Unorm,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                },
                wgpu::TextureUses::UNINITIALIZED,
            )
        };
        let wgpu_view = wgpu_texture.create_view(&Default::default());

        Some(SharedDxgiSlot {
            _wgpu_texture: wgpu_texture,
            wgpu_view,
            d2d_bitmap,
            _handle: handle,
        })
    }

    fn flush_previous_d3d11_read(&mut self) -> bool {
        let Some(DxgiFenceOp::SignalPresentRelease(val)) = self.sync.peek_release() else {
            return true;
        };
        // SAFETY: Signals `present_release` after the previous frame's D2D EndDraw commands on D3D11 immediate context.
        if unsafe { self.d3d11_ctx4.Signal(&self.d3d11_present_release, val) }.is_err() {
            return false;
        }
        self.sync.commit_release();
        true
    }

    fn render_next(
        &mut self,
        render_fn: impl FnOnce(&wgpu::TextureView) -> Result<(), String>,
    ) -> bool {
        let (slot_idx, wait_op) = self.sync.begin_render();
        if let Some(DxgiFenceOp::WaitRelease(wait_val)) = wait_op {
            // SAFETY: Orders D3D12 rendering after D3D11 finished reading this slot via `present_release`.
            if unsafe { self.d3d12_queue.Wait(&self.d3d12_present_release, wait_val) }.is_err() {
                return false;
            }
        }
        if render_fn(&self.slots[slot_idx].wgpu_view).is_err() {
            return false;
        }
        let [
            DxgiFenceOp::SignalRenderReady(ready_val),
            DxgiFenceOp::WaitRenderReady(wait_ready_val),
        ] = self.sync.finish_render(slot_idx)
        else {
            unreachable!();
        };
        // SAFETY: Signals D3D12 completion on `render_ready` and queues a GPU-side wait on D3D11 before D2D EndDraw.
        unsafe { self.d3d12_queue.Signal(&self.d3d12_render_ready, ready_val) }.is_ok()
            && unsafe {
                self.d3d11_ctx4
                    .Wait(&self.d3d11_render_ready, wait_ready_val)
            }
            .is_ok()
    }

    fn current_bitmap(&mut self) -> Option<&ID2D1Bitmap1> {
        let idx = self.sync.mark_presented()?;
        Some(&self.slots[idx].d2d_bitmap)
    }
}

impl Drop for SharedDxgiTarget {
    fn drop(&mut self) {
        let _ = self.flush_previous_d3d11_read();
    }
}

struct WinViewportState {
    cx: ComponentContext,
    ticker: Arc<TickerShared>,
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    camera: OrbitCamera,
    rest: StagedSkeletonPose,
    standing_height: f32,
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
    shared_dxgi: Option<SharedDxgiTarget>,
    shared_dxgi_unavailable: bool,
    gpu: Option<GpuViewportRenderer>,
    gpu_failed: bool,
    gpu_ready: Arc<AtomicBool>,
    d3d11_device: Option<ID3D11Device>,
    bitmap: Option<ID2D1Bitmap>,
    bitmap_device: Option<ID2D1Device>,
    bitmap_dpi: (f32, f32),
}

impl WinViewportState {
    fn new(cx: ComponentContext, ticker: Arc<TickerShared>) -> Self {
        let presenter = ViewportPresenter::default();
        let standing_height = STANDING_HEIGHT;
        let camera = OrbitCamera::new(presenter.preferences().camera_preset, standing_height);
        Self {
            cx,
            ticker,
            camera,
            presenter,
            generation: None,
            rest: t_pose(),
            standing_height,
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
            gpu_ready: Arc::new(AtomicBool::new(true)),
            shared_dxgi: None,
            shared_dxgi_unavailable: false,
            d3d11_device: None,
            bitmap: None,
            bitmap_device: None,
            bitmap_dpi: (96.0, 96.0),
        }
    }

    fn ensure_gpu(&mut self) {
        if self.gpu.is_some() || self.gpu_failed {
            return;
        }
        if !self.gpu_ready.swap(false, Ordering::Acquire) {
            return;
        }
        let flag = Arc::clone(&self.gpu_ready);
        let ready_cx = self.cx.clone();
        if let Some(result) = GpuViewportRenderer::try_new_shared_nonblocking(move || {
            flag.store(true, Ordering::Release);
            ready_cx.redraw();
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

    fn release_transient_targets(&mut self) {
        self.shared_dxgi = None;
        self.bitmap = None;
        self.frame = RgbaFrame::default();
        self.ticker.pending_readback.store(false, Ordering::Release);
        if let Some(gpu) = &mut self.gpu {
            gpu.release_targets();
        }
        self.dirty = true;
    }

    fn is_guide(&self) -> bool {
        self.scene == Scene::Skeleton && self.presenter.guide_playing().is_some()
    }

    fn set_prop(&mut self, name: &str, value: Option<&Value>) -> bool {
        let text = value.and_then(Value::as_str);
        let mut preferences = self.presenter.preferences();
        match name {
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
                self.sync_watch_state();
                return true;
            }
            "guideMotion" => {
                if !self.presenter.set_guide_motion(text) {
                    return false;
                }
                self.standing_height = STANDING_HEIGHT;
                self.reset_camera();
                self.sync_watch_state();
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
                if !self
                    .presenter
                    .set_guide_playing(value.and_then(Value::as_bool).unwrap_or(false))
                {
                    return false;
                }
                self.dirty = true;
                self.sync_watch_state();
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
                self.ticker.paused.store(paused, Ordering::Relaxed);
                if paused {
                    self.camera_settling = false;
                    self.release_transient_targets();
                    self.sync_watch_state();
                } else if changed {
                    self.dirty = true;
                }
                return changed && !paused;
            }
            "throttled" => {
                let throttled = value.and_then(Value::as_bool).unwrap_or(false);
                let changed = std::mem::replace(&mut self.throttled, throttled) != throttled;
                self.ticker.throttled.store(throttled, Ordering::Relaxed);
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
                self.sync_watch_state();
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
            Scene::Skeleton if self.is_guide() => {
                self.standing_height = slimevr_viewport::guide::HEIGHT_M;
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

    fn sync_watch_state(&self) {
        self.ticker.pending_readback.store(
            self.gpu
                .as_ref()
                .is_some_and(GpuViewportRenderer::has_pending_readback),
            Ordering::Release,
        );
        let mut guard = self.ticker.drawn.lock().expect("viewport watch poisoned");
        *guard = DrawnWatchState {
            scene: self.scene,
            guide_playing: match self.scene {
                Scene::Skeleton => self.presenter.guide_playing(),
                Scene::Imu => None,
            },
            standing_height: self.standing_height,
            camera_settling: self.camera_settling,
            skeleton_pose: if self.is_guide() {
                None
            } else {
                self.generation
                    .and_then(|id| self.presenter.staged_pose(id).copied())
            },
            tracker: self.tracker,
            imu_sample: self.imu_sample,
            detected_imu_model: self.detected_imu_model,
        };
    }

    fn refresh_scene_state(&mut self, target: ViewportTargetSpec) -> Generation {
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
        self.camera_settling = false;
        if self.is_guide() {
            if !self.paused {
                self.dirty |= self.presenter.refresh_guide(now);
            }
            return id;
        }
        let last_tick = self.last_tick.replace(now);
        let elapsed = last_tick.map_or(WATCH_INTERVAL, |last| now - last);
        if !self.paused || (last_tick.is_none() && self.scene == Scene::Skeleton) {
            if let Some(engine) = try_shared_engine_handle() {
                if self.scene == Scene::Skeleton {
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
                    self.dirty |= before != self.camera;
                }
            }
        }
        id
    }

    fn resolve_d3d11_device(&mut self, dc: &ID2D1DeviceContext) -> Option<ID3D11Device> {
        if let Some(cached) = &self.d3d11_device {
            return Some(cached.clone());
        }
        // SAFETY: Queries the active Direct2D target image on the UI drawing thread.
        let target_img = unsafe { dc.GetTarget() }.ok()?;
        let target_bmp: ID2D1Bitmap1 = target_img.cast().ok()?;
        // SAFETY: Queries the DXGI surface and owning D3D11 device of NSH's swapchain bitmap.
        let surface = unsafe { target_bmp.GetSurface() }.ok()?;
        // SAFETY: Obtains the ID3D11Device interface from its DXGI surface.
        let d3d11: ID3D11Device = unsafe { surface.GetDevice() }.ok()?;
        self.d3d11_device = Some(d3d11.clone());
        Some(d3d11)
    }

    fn draw_into_d2d(
        &mut self,
        dc: &ID2D1DeviceContext,
        d2d_device: &ID2D1Device,
        (dpi_x, dpi_y): (f32, f32),
        (view_w, view_h): (f32, f32),
        target: ViewportTargetSpec,
    ) -> Option<&'static str> {
        if self.bitmap_device.as_ref() != Some(d2d_device) {
            self.bitmap = None;
            self.shared_dxgi = None;
            self.shared_dxgi_unavailable = false;
            self.d3d11_device = None;
            self.bitmap_device = Some(d2d_device.clone());
            self.bitmap_dpi = (dpi_x, dpi_y);
            self.dirty = true;
        } else if (self.bitmap_dpi.0 - dpi_x).abs() > 0.5 || (self.bitmap_dpi.1 - dpi_y).abs() > 0.5
        {
            self.bitmap = None;
            self.shared_dxgi = None;
            self.bitmap_dpi = (dpi_x, dpi_y);
            self.dirty = true;
        }

        if let Some(shared) = &mut self.shared_dxgi
            && !shared.flush_previous_d3d11_read()
        {
            self.shared_dxgi = None;
            self.shared_dxgi_unavailable = true;
            self.dirty = true;
        }

        self.ensure_gpu();
        let was_settling = self.camera_settling;
        let id = self.refresh_scene_state(target);
        if !self.dirty && was_settling != self.camera_settling {
            self.sync_watch_state();
        }
        let rect = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: view_w,
            bottom: view_h,
        };

        // Fast zero-copy path: D3D12 wgpu renders directly into a shared DXGI surface drawn by D2D.
        if !self.shared_dxgi_unavailable
            && let Some(gpu_device_id) =
                self.gpu.as_ref().map(GpuViewportRenderer::shared_device_id)
        {
            let needs_recreate = !self.shared_dxgi.as_ref().is_some_and(|s| {
                s.matches(gpu_device_id, target.width, target.height, (dpi_x, dpi_y))
            });
            if needs_recreate {
                self.shared_dxgi = None;
                if let (Some(d3d11), Some(gpu)) = (self.resolve_d3d11_device(dc), self.gpu.as_ref())
                {
                    if let Some(created) = SharedDxgiTarget::create(
                        dc,
                        &d3d11,
                        gpu,
                        target.width,
                        target.height,
                        (dpi_x, dpi_y),
                    ) {
                        self.shared_dxgi = Some(created);
                        self.dirty = true;
                    } else {
                        self.shared_dxgi_unavailable = true;
                    }
                }
            }

            if self.shared_dxgi.is_some() {
                let mut shared_ok = true;
                if self.dirty
                    || self
                        .shared_dxgi
                        .as_ref()
                        .is_some_and(|s| s.sync.shown_slot().is_none())
                {
                    let preferences = self.presenter.preferences();
                    let scene = self.scene;
                    let standing_height = self.standing_height;
                    let camera = self.camera.clone();
                    let pose = self.presenter.staged_pose(id).copied().unwrap_or(self.rest);
                    let sample = self.imu_sample;
                    let model_kind = self.imu_model_override.unwrap_or(self.detected_imu_model);
                    let (Some(shared), Some(gpu)) = (&mut self.shared_dxgi, &mut self.gpu) else {
                        unreachable!()
                    };
                    shared_ok = shared.render_next(|out_view| match scene {
                        Scene::Skeleton => gpu.render_skeleton_to_bgra_view(
                            &pose,
                            standing_height,
                            preferences.skeleton_style,
                            &camera,
                            target,
                            out_view,
                        ),
                        Scene::Imu => {
                            let telemetry = ImuTelemetryView {
                                rotation_xyzw: sample
                                    .map_or([0.0, 0.0, 0.0, 1.0], |s| s.rotation_xyzw),
                                accel_mps2: sample.map_or([0.0; 3], |s| s.accel_mps2),
                                mag_ut: sample.and_then(|s| s.mag_ut).unwrap_or([0.0; 3]),
                                model_kind,
                                show_accel: sample.is_some(),
                                show_mag: sample.and_then(|s| s.mag_ut).is_some(),
                            };
                            gpu.render_imu_to_bgra_view(
                                &telemetry, model_kind, &camera, target, out_view,
                            )
                        }
                    });
                    if shared_ok {
                        if self.paused
                            && let Some(gpu) = &mut self.gpu
                        {
                            gpu.release_targets();
                        }
                        self.dirty = false;
                        self.frame.pixels = Vec::new();
                        self.bitmap = None;
                        self.sync_watch_state();
                    } else {
                        self.shared_dxgi = None;
                        self.shared_dxgi_unavailable = true;
                        self.dirty = true;
                    }
                }
                if shared_ok
                    && let Some(shared) = &mut self.shared_dxgi
                    && let Some(bitmap) = shared.current_bitmap()
                {
                    let base: &ID2D1Bitmap = bitmap;
                    // SAFETY: `bitmap` wraps a shared DXGI surface on `dc`'s device; `rect` is live.
                    unsafe {
                        dc.DrawBitmap(
                            base,
                            Some(&rect),
                            1.0,
                            D2D1_INTERPOLATION_MODE_LINEAR,
                            None,
                            None,
                        );
                    }
                    return self.advertise();
                }
            }
        }

        // While cold async GPU initialization is in flight, leave the clean parent card background
        // visible rather than flashing a 1-frame CPU wireframe skeleton before `body.glb` renders.
        if self.gpu.is_none() && !self.gpu_failed {
            return None;
        }

        // Fallback path (on non-DX12 / WARP wgpu readback adapters, or if GPU init genuinely failed).
        if self.fallback_step(id, target) {
            self.upload_bitmap_in_place(dc, dpi_x, dpi_y);
            self.sync_watch_state();
        } else {
            self.ticker.pending_readback.store(
                self.gpu
                    .as_ref()
                    .is_some_and(GpuViewportRenderer::has_pending_readback),
                Ordering::Release,
            );
        }
        let bitmap = self.bitmap.as_ref()?;
        // SAFETY: The bitmap belongs to this context's device; `rect` is live for the call.
        unsafe {
            dc.DrawBitmap(
                bitmap,
                Some(&rect),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
        }
        self.advertise()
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

    fn fallback_step(&mut self, id: Generation, target: ViewportTargetSpec) -> bool {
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
                        self.shared_dxgi = None;
                        self.gpu = None;
                        self.gpu_failed = true;
                        self.dirty = true;
                    }
                }
            }
            let imu_telemetry = if self.scene == Scene::Imu
                && (self.dirty || (self.bitmap.is_none() && !has_new_frame))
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
                let needs_submit = self.dirty || (self.bitmap.is_none() && !has_new_frame);
                if needs_submit && !gpu.has_pending_readback() {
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
                            self.shared_dxgi = None;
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

        if !(self.dirty || self.bitmap.is_none()) {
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
                return sample_changed || model_changed;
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

    fn advertise(&mut self) -> Option<&'static str> {
        if self.gpu.is_none() && !self.gpu_failed {
            // Defer advertising until async GPU initialization settles.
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

    fn upload_bitmap_in_place(&mut self, dc: &ID2D1DeviceContext, dpi_x: f32, dpi_y: f32) {
        let RgbaFrame {
            width,
            height,
            pixels,
        } = &mut self.frame;
        let (width, height) = (*width, *height);
        if width == 0 || height == 0 {
            self.bitmap = None;
            return;
        }
        for px in pixels.as_chunks_mut::<4>().0 {
            let a = px[3];
            if a != 255 {
                let premultiply = |value| ((u16::from(value) * u16::from(a) + 127) / 255) as u8;
                px[0] = premultiply(px[0]);
                px[1] = premultiply(px[1]);
                px[2] = premultiply(px[2]);
            }
        }
        let size = D2D_SIZE_U { width, height };
        let pitch = width * 4;
        let data = pixels.as_ptr().cast();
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
            dpiX: dpi_x,
            dpiY: dpi_y,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        // SAFETY: The pixels supply the entire requested bitmap, and Direct2D copies them here.
        self.bitmap = unsafe { dc.CreateBitmap(size, Some(data), pitch, &props) }
            .ok()
            .map(Into::into);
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

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct2D::{
        D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_DEBUG_LEVEL_NONE,
        D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1CreateFactory, ID2D1Factory1,
    };
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
    use windows::Win32::Graphics::Direct3D11::{
        D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_CPU_ACCESS_READ,
        D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
        D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
        D3D11CreateDevice, ID3D11DeviceContext,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

    #[test]
    fn shared_dxgi_target_renders_dx12_into_d2d1_bitmap_with_shared_fence() {
        let mut d3d11_opt: Option<ID3D11Device> = None;
        let mut d3d11_ctx_opt: Option<ID3D11DeviceContext> = None;
        // SAFETY: Valid local output pointers and standard BGRA hardware flags matching NSH.
        let hr = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut d3d11_opt),
                None,
                Some(&mut d3d11_ctx_opt),
            )
        };
        if hr.is_err() {
            return;
        }
        let d3d11 = d3d11_opt.unwrap();
        let d3d11_ctx = d3d11_ctx_opt.unwrap();
        let options = D2D1_FACTORY_OPTIONS {
            debugLevel: D2D1_DEBUG_LEVEL_NONE,
        };
        // SAFETY: Valid single-threaded D2D1 factory creation.
        let factory: ID2D1Factory1 = unsafe {
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, Some(&options)).unwrap()
        };
        let dxgi_dev: IDXGIDevice = d3d11.cast().unwrap();
        // SAFETY: Creating D2D1 device & context over the live DXGI device.
        let d2d_dev = unsafe { factory.CreateDevice(&dxgi_dev).unwrap() };
        // SAFETY: `d2d_dev` is a live D2D1 device created above on this thread.
        let dc = unsafe {
            d2d_dev
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .unwrap()
        };

        // Create a 256x256 D3D11 render target for Direct2D plus a CPU staging texture to verify pixels.
        let rt_desc = D3D11_TEXTURE2D_DESC {
            Width: 256,
            Height: 256,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut rt_tex_opt: Option<ID3D11Texture2D> = None;
        // SAFETY: Valid texture descriptor on live D3D11 device.
        unsafe {
            d3d11
                .CreateTexture2D(&rt_desc, None, Some(&mut rt_tex_opt))
                .unwrap()
        };
        let rt_tex = rt_tex_opt.unwrap();
        let rt_surface: IDXGISurface = rt_tex.cast().unwrap();
        let rt_props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        // SAFETY: Valid target surface on matching DXGI device.
        let rt_bitmap = unsafe {
            dc.CreateBitmapFromDxgiSurface(&rt_surface, Some(&rt_props))
                .unwrap()
        };
        // SAFETY: Sets `rt_bitmap` as active D2D1 render target.
        unsafe { dc.SetTarget(&rt_bitmap) };

        let Ok(mut gpu) = GpuViewportRenderer::new_shared() else {
            return;
        };
        let mut shared = SharedDxgiTarget::create(&dc, &d3d11, &gpu, 256, 256, (96.0, 96.0))
            .expect("DX12<->D3D11 SharedDxgiTarget should initialize on matching hardware adapter");

        let pose = t_pose();
        let cam = OrbitCamera::default();
        let imu_cam = imu_camera();
        let imu_scene = ImuTelemetryView {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [0.0, 9.81, 0.0],
            mag_ut: [20.0, 0.0, 10.0],
            model_kind: ImuModelKind::OfficialTracker,
            show_accel: true,
            show_mag: true,
        };
        let target = ViewportTargetSpec {
            width: 256,
            height: 256,
            scale_factor: 1.0,
        };

        // Exercise 4 consecutive frames to wrap across all 3 ring slots + bidirectional fences,
        // rendering IMU on frame 0 and 61-bone mesh skeleton on frames 1..=3.
        for frame_idx in 0..4 {
            assert!(shared.flush_previous_d3d11_read());
            let rendered = shared.render_next(|view| {
                if frame_idx == 0 {
                    gpu.render_imu_to_bgra_view(
                        &imu_scene,
                        ImuModelKind::OfficialTracker,
                        &imu_cam,
                        target,
                        view,
                    )
                } else {
                    gpu.render_skeleton_to_bgra_view(
                        &pose,
                        1.72,
                        SkeletonStyle::RigidMesh,
                        &cam,
                        target,
                        view,
                    )
                }
            });
            assert!(rendered, "frame {frame_idx} render_next failed");

            let bitmap: ID2D1Bitmap = shared.current_bitmap().unwrap().clone().into();
            let rect = D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: 256.0,
                bottom: 256.0,
            };
            // SAFETY: Valid BeginDraw / Clear / DrawBitmap / EndDraw sequence on `dc`.
            unsafe {
                dc.BeginDraw();
                dc.Clear(None);
                dc.DrawBitmap(
                    &bitmap,
                    Some(&rect),
                    1.0,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    None,
                    None,
                );
                dc.EndDraw(None, None).unwrap();
            }
        }
        assert!(shared.flush_previous_d3d11_read());

        // Verify device-recreation detection across distinct wgpu::Device instances so idle
        // GPU pool release + re-acquisition never passes stale TextureViews to a new Device.
        assert!(shared.matches(gpu.shared_device_id(), 256, 256, (96.0, 96.0)));
        let assets = slimevr_viewport::assets::ViewportAssets::load_bundled().unwrap();
        let mut gpu_recreated = GpuViewportRenderer::new_headless(&assets)
            .expect("second independent GPU device should initialize");
        assert!(
            !shared.matches(gpu_recreated.shared_device_id(), 256, 256, (96.0, 96.0)),
            "SharedDxgiTarget must reject a recreated wgpu::Device with a different identity"
        );
        drop(shared);
        let mut recreated_shared =
            SharedDxgiTarget::create(&dc, &d3d11, &gpu_recreated, 256, 256, (96.0, 96.0))
                .expect("SharedDxgiTarget should recreate cleanly on the new wgpu::Device");
        assert!(recreated_shared.render_next(|view| {
            gpu_recreated.render_skeleton_to_bgra_view(
                &pose,
                1.72,
                SkeletonStyle::RigidMesh,
                &cam,
                target,
                view,
            )
        }));
        gpu_recreated.release_targets();

        // Also verify re-creating at a resized 320x240 dimension succeeds cleanly.
        let _resized = SharedDxgiTarget::create(&dc, &d3d11, &gpu, 320, 240, (96.0, 96.0))
            .expect("resized SharedDxgiTarget creation failed");

        // Read back the 256x256 D3D11 target texture and prove non-zero pixels were composited!
        let staging_desc = D3D11_TEXTURE2D_DESC {
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..rt_desc
        };
        let mut staging_opt: Option<ID3D11Texture2D> = None;
        // SAFETY: Valid staging texture creation, resource copy, and CPU map/unmap.
        let lit_pixels = unsafe {
            d3d11
                .CreateTexture2D(&staging_desc, None, Some(&mut staging_opt))
                .unwrap();
            let staging = staging_opt.unwrap();
            d3d11_ctx.CopyResource(&staging, &rt_tex);
            d3d11_ctx.Flush();
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            d3d11_ctx
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            let mut count = 0usize;
            for y in 0..256usize {
                let row = std::slice::from_raw_parts(
                    (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                    256 * 4,
                );
                for px in row.as_chunks::<4>().0 {
                    if px[0] > 0 || px[1] > 0 || px[2] > 0 || px[3] > 0 {
                        count += 1;
                    }
                }
            }
            d3d11_ctx.Unmap(&staging, 0);
            count
        };
        assert!(
            lit_pixels > 500,
            "expected >500 lit pixels composited via zero-copy DX12->D3D11->D2D1, got {lit_pixels}"
        );
    }

    #[test]
    fn watch_state_clears_camera_settling_when_pose_remains_stationary() {
        use slimevr_host::{HostOptions, RunningServer};
        let temp = std::env::temp_dir().join(format!("slimevr-win-watch-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp);
        let server = RunningServer::start(HostOptions {
            config_dir: temp.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let height = (engine.persistent_snapshot().user().user_height / 0.936).clamp(0.5, 2.5);
        let pose = engine.with_latest_pose(|f| f.map(StagedSkeletonPose::from_pose_frame));
        let settling = DrawnWatchState {
            scene: Scene::Skeleton,
            standing_height: height,
            camera_settling: true,
            skeleton_pose: pose,
            ..DrawnWatchState::default()
        };
        assert!(engine_has_visual_change(&engine, &settling));
        let settled = DrawnWatchState {
            camera_settling: false,
            ..settling
        };
        assert!(!engine_has_visual_change(&engine, &settled));
        let mut stale = settled;
        let pose = stale.skeleton_pose.get_or_insert_with(t_pose);
        pose.mounts[Bone::Hip.index()] = Some(90.0);
        assert!(engine_has_visual_change(&engine, &stale));
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&temp);
    }
}
