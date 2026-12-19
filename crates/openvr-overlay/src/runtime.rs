use std::ffi::{CStr, c_char, c_void};
use std::mem::{offset_of, size_of};
use std::sync::{Mutex, MutexGuard, TryLockError};

use libloading::Library;
#[cfg(windows)]
use windows::{Win32::Graphics::Direct3D11::ID3D11Texture2D, core::Interface};

mod anchor;
#[cfg(windows)]
mod d3d11;
mod dashboard;
mod input;

use super::{Config, DashboardConfig, Geometry, Hit, InputConfig, Matrix, Ray};
use anchor::Anchor;
#[cfg(windows)]
pub use d3d11::create_d3d11_device;
use dashboard::Dashboard;
use input::{Input, TrackedPose};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Application {
    Overlay = 2,
    /// Attach without starting SteamVR or keeping it running.
    Background = 3,
}

const VR_INIT_SHUTTING_DOWN: i32 = 119;
const VR_EVENT_QUIT: u32 = 700;
const HMD: u32 = 0;
const STANDING: i32 = 1;
const INPUT_NONE: i32 = 0;
const IS_PREMULTIPLIED: i32 = 1 << 21;
#[cfg(windows)]
const TEXTURE_DIRECTX: i32 = 0;
#[cfg(windows)]
const COLOR_SPACE_GAMMA: i32 = 1;

// ValveSoftware/openvr v2.12.14, src/openvr_api_public.cpp: exports are cdecl;
// VR_InitInternal returns a uint32_t token, not the flattened header's intptr_t.
type Init = unsafe extern "C" fn(*mut i32, i32) -> u32;
type Shutdown = unsafe extern "C" fn();
type GetInterface = unsafe extern "C" fn(*const c_char, *mut i32) -> *const c_void;

// https://github.com/ValveSoftware/openvr/blob/v2.12.14/headers/openvr_capi.h#L2878
// VR_IVRSystem_FnTable (023) and VR_IVROverlay_FnTable (028, L3082) use stdcall
// on Windows. Each skipped slot is one function pointer, with no C++ vptr.
type Slot = *const c_void;
#[repr(C)]
struct SystemTable {
    _before_dxgi: [Slot; 7],
    dxgi_output_info: unsafe extern "system" fn(*mut i32),
    _before_poses: [Slot; 3],
    poses: unsafe extern "system" fn(i32, f32, *mut TrackedPose, u32),
    _before_role: [Slot; 6],
    controller_role: unsafe extern "system" fn(u32) -> i32,
    _before_poll: [Slot; 10],
    poll_next_event: unsafe extern "system" fn(*mut Event, u32) -> bool,
    _before_available: [Slot; 9],
    input_available: unsafe extern "system" fn() -> bool,
    _before_ack: [Slot; 4],
    acknowledge_quit_exiting: unsafe extern "system" fn(),
}

#[repr(C)]
struct OverlayTable {
    _find: Slot,
    create: unsafe extern "system" fn(*const c_char, *const c_char, *mut u64) -> i32,
    _create_subview: Slot,
    destroy: unsafe extern "system" fn(u64) -> i32,
    _before_flag: [Slot; 7],
    set_flag: unsafe extern "system" fn(u64, i32, bool) -> i32,
    _before_width: [Slot; 10],
    set_width: unsafe extern "system" fn(u64, f32) -> i32,
    _before_absolute: [Slot; 10],
    set_absolute: unsafe extern "system" fn(u64, i32, *const [[f32; 4]; 3]) -> i32,
    _get_absolute: Slot,
    set_relative: unsafe extern "system" fn(u64, u32, *const [[f32; 4]; 3]) -> i32,
    _before_show: [Slot; 7],
    show: unsafe extern "system" fn(u64) -> i32,
    hide: unsafe extern "system" fn(u64) -> i32,
    visible: unsafe extern "system" fn(u64) -> bool,
    _before_poll: [Slot; 2],
    poll_overlay_event: unsafe extern "system" fn(u64, *mut Event, u32) -> bool,
    _get_input: Slot,
    set_input: unsafe extern "system" fn(u64, i32) -> i32,
    _get_mouse_scale: Slot,
    set_mouse_scale: unsafe extern "system" fn(u64, *const [f32; 2]) -> i32,
    _before_texture: [Slot; 7],
    set_texture: unsafe extern "system" fn(u64, *const Texture) -> i32,
    clear_texture: unsafe extern "system" fn(u64) -> i32,
    set_raw: unsafe extern "system" fn(u64, *mut c_void, u32, u32, u32) -> i32,
    set_from_file: unsafe extern "system" fn(u64, *const c_char) -> i32,
    _before_dashboard: [Slot; 3],
    create_dashboard:
        unsafe extern "system" fn(*const c_char, *const c_char, *mut u64, *mut u64) -> i32,
    dashboard_visible: unsafe extern "system" fn() -> bool,
    active_dashboard_overlay: unsafe extern "system" fn(u64) -> bool,
    _before_primary: [Slot; 3],
    primary_device: unsafe extern "system" fn() -> u32,
}

#[repr(C)]
struct Texture {
    handle: *mut c_void,
    kind: i32,
    color_space: i32,
}

#[repr(C)]
#[derive(Default)]
struct Event {
    kind: u32,
    device: u32,
    age: f32,
    data: dashboard::EventData,
}

const _: () = {
    #[cfg(windows)]
    assert!(size_of::<Event>() == 64 && offset_of!(Event, data) == 16);
    #[cfg(target_os = "linux")]
    assert!(size_of::<Event>() == 60 && offset_of!(Event, data) == 12);
    assert!(offset_of!(OverlayTable, set_absolute) == 33 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_raw) == 62 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, poses) == 11 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, controller_role) == 18 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, primary_device) == 73 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, input_available) == 39 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, poll_next_event) == 29 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, acknowledge_quit_exiting) == 44 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_relative) == 35 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_texture) == 60 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, visible) == 45 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, poll_overlay_event) == 48 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_input) == 50 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_mouse_scale) == 52 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_from_file) == 63 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, create_dashboard) == 67 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, dashboard_visible) == 68 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, active_dashboard_overlay) == 69 * size_of::<Slot>());
};

#[cfg(windows)]
type Submitted = ID3D11Texture2D;
#[cfg(target_os = "linux")]
type Submitted = ();

struct Session {
    _library: Library,
    shutdown: Shutdown,
    _owner: MutexGuard<'static, ()>,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: The library outlives this session's single successful initialization.
        unsafe { (self.shutdown)() };
    }
}

pub struct Overlay {
    system: *const SystemTable,
    api: *const OverlayTable,
    input: Option<Input>,
    geometry: Option<Geometry>,
    anchor: Anchor,
    handle: u64,
    shown: bool,
    submitted: Option<Submitted>,
    pixels: [u32; 2],
    bytes: usize,
    #[cfg(windows)]
    uploader: Option<d3d11::Uploader>,
    dashboard: Option<Dashboard>,
    // Last field so all overlay handles and D3D11 textures drop before VR_ShutdownInternal.
    _session: Session,
}

fn check(operation: &str, error: i32) -> Result<(), String> {
    if error == 0 {
        Ok(())
    } else {
        Err(format!(
            "OpenVR {operation} failed (EVROverlayError {error})"
        ))
    }
}

fn clear_submission<T>(submitted: &mut Option<T>, clear: impl FnOnce() -> i32) {
    if submitted.is_some() && clear() == 0 {
        *submitted = None;
    }
}

fn init_error(error: i32) -> String {
    format!("OpenVR VR_InitInternal failed (EVRInitError {error})")
}

fn initialize(application: Application, init: Init) -> Result<bool, String> {
    let mut error = 0;
    // SAFETY: The caller owns the OpenVR client and supplies writable error storage.
    unsafe { init(&mut error, application as i32) };
    match error {
        0 => Ok(true),
        VR_INIT_SHUTTING_DOWN => Ok(false),
        _ => Err(init_error(error)),
    }
}

impl Overlay {
    /// Owns the process-wide OpenVR client until drop.
    pub fn connect(config: Config<'_>, geometry: Geometry, pinned: bool) -> Result<Self, String> {
        Self::connect_as(Application::Overlay, config, geometry, pinned)?
            .ok_or_else(|| init_error(VR_INIT_SHUTTING_DOWN))
    }

    /// Returns `None` only when SteamVR reports that it is shutting down.
    pub fn connect_as(
        application: Application,
        config: Config<'_>,
        geometry: Geometry,
        pinned: bool,
    ) -> Result<Option<Self>, String> {
        let [width, height] = config.pixels;
        let bytes = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or("OpenVR texture size overflow")?;
        if bytes == 0 || bytes as usize > isize::MAX as usize {
            return Err("invalid OpenVR texture dimensions".into());
        }
        geometry.validate()?;
        // VR_ShutdownInternal invalidates every interface table in the process.
        static OWNER: Mutex<()> = Mutex::new(());
        let owner = match OWNER.try_lock() {
            Ok(owner) => owner,
            Err(TryLockError::Poisoned(error)) => error.into_inner(),
            Err(TryLockError::WouldBlock) => return Err("OpenVR client already in use".into()),
        };
        let path = std::env::current_exe()
            .map_err(|e| format!("locate overlay executable: {e}"))?
            .with_file_name(if cfg!(windows) {
                "openvr_api.dll"
            } else {
                "libopenvr_api.so"
            });
        // SAFETY: Only the packaged OpenVR client is loaded, and Session retains its handle.
        let library =
            unsafe { Library::new(&path) }.map_err(|e| format!("load {}: {e}", path.display()))?;
        // SAFETY: These C exports match openvr_api_public.cpp and live until shutdown.
        let (init, shutdown, interface) = unsafe {
            (
                *library
                    .get::<Init>(c"VR_InitInternal".to_bytes_with_nul())
                    .map_err(|e| e.to_string())?,
                *library
                    .get::<Shutdown>(c"VR_ShutdownInternal".to_bytes_with_nul())
                    .map_err(|e| e.to_string())?,
                *library
                    .get::<GetInterface>(c"VR_GetGenericInterface".to_bytes_with_nul())
                    .map_err(|e| e.to_string())?,
            )
        };
        if !initialize(application, init)? {
            return Ok(None);
        }
        let session = Session {
            _library: library,
            _owner: owner,
            shutdown,
        };
        let table = |version: &CStr| {
            let mut error = 0;
            // SAFETY: OpenVR is initialized; the returned table is valid until shutdown.
            let ptr = unsafe { interface(version.as_ptr(), &mut error) };
            if error != 0 || ptr.is_null() {
                return Err(format!(
                    "OpenVR {version:?} unavailable (EVRInitError {error})"
                ));
            }
            Ok(ptr)
        };
        let system = table(c"FnTable:IVRSystem_023")?.cast::<SystemTable>();
        let api = table(c"FnTable:IVROverlay_028")?.cast::<OverlayTable>();
        if let Some(tab) = &config.dashboard {
            let applications =
                table(c"FnTable:IVRApplications_007")?.cast::<dashboard::Applications>();
            // SAFETY: The applications table belongs to the initialized session.
            unsafe { &*applications }.identify(tab)?;
        }
        let input = config.input.and_then(|actions| {
            table(c"FnTable:IVRInput_010")
                .and_then(|ptr| {
                    // SAFETY: The session owns IVRInput_010 through the last pointer sample.
                    unsafe { Input::connect(ptr.cast(), actions) }
                })
                .inspect_err(|error| eprintln!("OpenVR controller input unavailable: {error}"))
                .ok()
        });
        let mut handle = 0;
        // SAFETY: IVROverlay_028 matches OverlayTable; CreateOverlay borrows both strings.
        check("CreateOverlay", unsafe {
            ((*api).create)(config.key.as_ptr(), config.name.as_ptr(), &mut handle)
        })?;
        let mut overlay = Self {
            _session: session,
            system,
            api,
            input,
            geometry: None,
            anchor: Anchor::default(),
            handle,
            shown: false,
            submitted: None,
            pixels: config.pixels,
            bytes: bytes as usize,
            #[cfg(windows)]
            uploader: None,
            dashboard: None,
        };
        // SAFETY: The overlay owns the handle and session.
        unsafe {
            let api = &*api;
            check("SetOverlayInputMethod", (api.set_input)(handle, INPUT_NONE))?;
            check(
                "SetOverlayFlag",
                (api.set_flag)(handle, IS_PREMULTIPLIED, true),
            )?;
        }
        overlay.apply_geometry(geometry, pinned)?;
        if let Some(tab) = config.dashboard {
            // SAFETY: Both dashboard handles are destroyed before the session shuts down.
            overlay.dashboard = Dashboard::create(unsafe { &*api }, tab, config.pixels)
                .inspect_err(|error| eprintln!("OpenVR dashboard unavailable: {error}"))
                .ok();
        }
        Ok(Some(overlay))
    }

    pub fn place(&mut self, geometry: Geometry, pinned: bool) -> Result<(), String> {
        geometry.validate()?;
        self.apply_geometry(geometry, pinned)
    }

    fn apply_geometry(&mut self, next: Geometry, pinned: bool) -> Result<(), String> {
        if self.geometry.is_none_or(|g| g.width != next.width) {
            // SAFETY: The session owns the handle and IVROverlay table.
            check("SetOverlayWidthInMeters", unsafe {
                ((*self.api).set_width)(self.handle, next.width)
            })?;
            // Picking must reflect a successful resize even if the transform fails.
            if let Some(current) = &mut self.geometry {
                current.width = next.width;
                current.height = next.height;
            }
        }
        let release = self.anchor.pinned() && !pinned;
        if release || self.geometry.is_none_or(|g| g.y != next.y || g.z != next.z) {
            let transform = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, next.y],
                [0.0, 0.0, 1.0, next.z],
            ];
            // SAFETY: The handle is live. The matrix matches HmdMatrix34_t.
            check("SetOverlayTransformTrackedDeviceRelative", unsafe {
                ((*self.api).set_relative)(self.handle, HMD, &transform)
            })?;
            self.anchor.reset();
        }
        self.anchor.set_enabled(pinned);
        self.geometry = Some(next);
        Ok(())
    }

    pub fn has_input(&self) -> bool {
        self.input.is_some()
    }

    /// Refresh actions before sampling rays. Returns true on a fresh menu press.
    pub fn poll_input(&self) -> bool {
        self.input
            .as_ref()
            .is_some_and(|input| input.menu_pressed())
    }

    pub fn pulse(&self, hand: usize, click: bool) {
        if let Some(input) = &self.input {
            input.pulse(hand, click);
        }
    }

    pub fn dashboard_visible(&self) -> bool {
        // SAFETY: The session owns IVROverlay_028.
        unsafe { ((*self.api).dashboard_visible)() }
    }

    /// Selection starts capture before the first texture is visible. A floating tab
    /// can stay visible after the dashboard closes.
    pub fn dashboard_overlay_visible(&self) -> bool {
        self.dashboard.as_ref().is_some_and(|tab| {
            // SAFETY: The session owns the table and the main dashboard handle.
            unsafe {
                let api = &*self.api;
                (api.visible)(tab.main) || (api.active_dashboard_overlay)(tab.main)
            }
        })
    }

    pub fn dashboard_hand(&self) -> Option<usize> {
        // SAFETY: Both interfaces belong to this session. Ignore mouse and gaze input.
        match unsafe { ((*self.system).controller_role)(((*self.api).primary_device)()) } {
            1 => Some(0),
            2 => Some(1),
            _ => None,
        }
    }

    pub fn dashboard_ray(&mut self, open: bool) -> Option<Ray> {
        self.dashboard_input(open).0
    }

    /// Poll once per tick. Positive wheel deltas scroll up at the returned ray.
    pub fn dashboard_input(&mut self, open: bool) -> (Option<Ray>, f32) {
        let Some(tab) = &mut self.dashboard else {
            return (None, 0.0);
        };
        // SAFETY: The table stays live through event polling.
        tab.input(unsafe { &*self.api }, open)
    }

    /// The hit test receives normalized coordinates with the origin at top left.
    pub fn pointers(&mut self, hit: impl Fn([f32; 2]) -> Hit) -> Option<[Option<Ray>; 2]> {
        let input = self.input.as_ref()?;
        let mut head = TrackedPose::default();
        // SAFETY: The session owns both tables. One pose requests only device 0 (HMD).
        unsafe {
            let api = &*self.api;
            let system = &*self.system;
            if !(api.visible)(self.handle)
                || (api.dashboard_visible)()
                || !(system.input_available)()
            {
                self.anchor.cancel_drag();
                return None;
            }
            (system.poses)(STANDING, 0.0, &mut head, 1);
            self.anchor
                .sample(input, &head, self.geometry?, api, self.handle, hit)
        }
    }

    #[cfg(windows)]
    pub fn adapter_index(&self) -> Result<u32, String> {
        let mut index = -1;
        // SAFETY: IVRSystem_023 writes a single signed adapter index, or -1 on error.
        unsafe { ((*self.system).dxgi_output_info)(&mut index) };
        u32::try_from(index).map_err(|_| format!("OpenVR GetDXGIOutputInfo returned {index}"))
    }

    pub fn pixels(&self) -> [u32; 2] {
        self.pixels
    }

    fn validate_rgba(&self, image: &[u8]) -> Result<(), String> {
        if image.len() != self.bytes {
            return Err(format!(
                "expected {} RGBA bytes, got {}",
                self.bytes,
                image.len()
            ));
        }
        Ok(())
    }

    /// Submit a tightly packed premultiplied RGBA8 frame at [`Self::pixels`] resolution.
    pub fn submit_rgba(&mut self, rgba: &mut [u8], dashboard: bool) -> Result<(), String> {
        #[cfg(windows)]
        let rgba = {
            self.validate_rgba(rgba)?;
            let uploader = match &mut self.uploader {
                Some(uploader) => uploader,
                None => {
                    let device = create_d3d11_device(self.adapter_index()?)?;
                    self.uploader
                        .insert(d3d11::Uploader::new(device, self.pixels))
                }
            };
            let tab = self
                .dashboard
                .as_ref()
                .and_then(|tab| tab.submitted.as_ref());
            // SAFETY: The uploader and byte count share the immutable config dimensions.
            unsafe { uploader.upload(rgba, [self.submitted.as_ref(), tab])? }
        };
        self.submit(rgba, dashboard)
    }

    /// Submit premultiplied pixels to the floating panel or dashboard tab. Use a D3D11
    /// texture on the SteamVR adapter on Windows, or tightly packed RGBA8 on Linux.
    pub fn submit(
        &mut self,
        #[cfg(windows)] image: ID3D11Texture2D,
        #[cfg(target_os = "linux")] image: &mut [u8],
        dashboard: bool,
    ) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        self.validate_rgba(image)?;
        let (handle, submitted) = if dashboard {
            let tab = self
                .dashboard
                .as_mut()
                .ok_or("OpenVR dashboard unavailable")?;
            (tab.main, &mut tab.submitted)
        } else {
            (self.handle, &mut self.submitted)
        };
        // SAFETY: The session owns the API and both overlay handles.
        let api = unsafe { &*self.api };
        #[cfg(windows)]
        {
            let texture = Texture {
                handle: image.as_raw(),
                kind: TEXTURE_DIRECTX,
                color_space: COLOR_SPACE_GAMMA,
            };
            // SAFETY: Retain the D3D11 texture until replacement or ClearOverlayTexture.
            check("SetOverlayTexture", unsafe {
                (api.set_texture)(handle, &texture)
            })?;
            *submitted = Some(image);
        }
        #[cfg(target_os = "linux")]
        {
            let [width, height] = self.pixels;
            // SAFETY: SetOverlayRaw reads one tightly packed RGBA image during this call.
            check("SetOverlayRaw", unsafe {
                (api.set_raw)(handle, image.as_mut_ptr().cast(), width, height, 4)
            })?;
            *submitted = Some(());
        }
        if !dashboard && !self.shown {
            // SAFETY: The floating handle has a submitted frame.
            check("ShowOverlay", unsafe { (api.show)(handle) })?;
            self.shown = true;
        }
        Ok(())
    }

    /// Hide the panel without moving its anchor or clearing the dashboard image.
    pub fn hide_panel(&mut self) {
        if self.shown || self.submitted.is_some() {
            self.anchor.cancel_drag();
            // SAFETY: The session owns the panel handle and table.
            unsafe {
                let api = &*self.api;
                if self.shown && (api.hide)(self.handle) == 0 {
                    self.shown = false;
                }
                clear_submission(&mut self.submitted, || (api.clear_texture)(self.handle));
            }
        }
        #[cfg(windows)]
        self.release_idle_uploader();
    }

    /// SteamVR owns the tab's visibility. Release only its main image.
    pub fn clear_dashboard(&mut self) {
        if let Some(tab) = &mut self.dashboard {
            // SAFETY: The session owns the main dashboard handle and table.
            clear_submission(&mut tab.submitted, || unsafe {
                ((*self.api).clear_texture)(tab.main)
            });
        }
        #[cfg(windows)]
        self.release_idle_uploader();
    }

    #[cfg(windows)]
    fn release_idle_uploader(&mut self) {
        if let Some(uploader) = &self.uploader {
            let tab = self
                .dashboard
                .as_ref()
                .and_then(|tab| tab.submitted.as_ref());
            if !uploader.in_use([self.submitted.as_ref(), tab]) {
                self.uploader = None;
            }
        }
    }

    pub fn hide(&mut self) {
        self.hide_panel();
        self.clear_dashboard();
    }

    pub fn quit_requested(&self) -> bool {
        let mut event = Event::default();
        // SAFETY: Event matches this platform's VREvent_t layout.
        unsafe {
            let system = &*self.system;
            while (system.poll_next_event)(&mut event, size_of::<Event>() as u32) {
                if event.kind == VR_EVENT_QUIT {
                    (system.acknowledge_quit_exiting)();
                    return true;
                }
            }
        }
        false
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.hide();
        // SAFETY: Session drops after all handles are destroyed.
        unsafe {
            let api = &*self.api;
            if let Some(tab) = &self.dashboard {
                tab.destroy(api);
            }
            (api.destroy)(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn background_init_distinguishes_shutdown_from_an_absent_server() {
        unsafe extern "C" fn shutting_down(error: *mut i32, application: i32) -> u32 {
            // SAFETY: initialize supplies a writable error slot.
            unsafe { *error = if application == 3 { 119 } else { 0 } };
            0
        }
        unsafe extern "C" fn no_server(error: *mut i32, _: i32) -> u32 {
            // SAFETY: initialize supplies a writable error slot.
            unsafe { *error = 121 };
            0
        }

        assert_eq!(
            initialize(Application::Background, shutting_down),
            Ok(false)
        );
        assert_eq!(initialize(Application::Overlay, shutting_down), Ok(true));
        assert!(initialize(Application::Background, no_server).is_err());
    }

    #[test]
    fn failed_clear_retains_the_texture_only_until_the_next_success() {
        let mut submitted = Some(Rc::new(()));
        let texture = Rc::downgrade(submitted.as_ref().unwrap());
        clear_submission(&mut submitted, || 1);
        assert!(texture.upgrade().is_some());
        clear_submission(&mut submitted, || 0);
        assert!(texture.upgrade().is_none());
        clear_submission(&mut submitted, || panic!("texture already cleared"));
    }
}
