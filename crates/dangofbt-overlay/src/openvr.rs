use std::ffi::{CStr, c_char, c_void};
use std::mem::{offset_of, size_of, transmute};
use std::os::windows::ffi::OsStrExt;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{Interface, Owned, PCSTR, PCWSTR};

mod input;

use crate::pointer::{HEADROOM, HEIGHT, Ray, WIDTH};
use dangofbt_overlay::Placement;
use input::{Input, TrackedPose};

const VR_APPLICATION_OVERLAY: i32 = 2;
const VR_EVENT_QUIT: u32 = 700;
const HMD: u32 = 0;
const STANDING: i32 = 1;
const PANEL_WIDTH: f32 = 1.133_333;
const INPUT_NONE: i32 = 0;
const IS_PREMULTIPLIED: i32 = 1 << 21;
const TEXTURE_DIRECTX: i32 = 0;
const COLOR_SPACE_GAMMA: i32 = 1;

// ValveSoftware/openvr v2.12.14, src/openvr_api_public.cpp: exports are cdecl;
// VR_InitInternal returns a uint32_t token, not the flattened header's intptr_t.
type Export = unsafe extern "system" fn() -> isize;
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
    _before_poll: [Slot; 17],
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
    _before_relative: [Slot; 12],
    set_relative: unsafe extern "system" fn(u64, u32, *const [[f32; 4]; 3]) -> i32,
    _before_show: [Slot; 7],
    show: unsafe extern "system" fn(u64) -> i32,
    hide: unsafe extern "system" fn(u64) -> i32,
    visible: unsafe extern "system" fn(u64) -> bool,
    _before_input: [Slot; 4],
    set_input: unsafe extern "system" fn(u64, i32) -> i32,
    _before_texture: [Slot; 9],
    set_texture: unsafe extern "system" fn(u64, *const Texture) -> i32,
    clear_texture: unsafe extern "system" fn(u64) -> i32,
    _before_dashboard: [Slot; 6],
    dashboard_visible: unsafe extern "system" fn() -> bool,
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
    data: [u64; 6],
}

const _: () = {
    assert!(size_of::<Event>() == 64 && offset_of!(Event, data) == 16);
    assert!(offset_of!(SystemTable, poses) == 11 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, input_available) == 39 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, poll_next_event) == 29 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, acknowledge_quit_exiting) == 44 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_relative) == 35 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_texture) == 60 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, visible) == 45 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, dashboard_visible) == 68 * size_of::<Slot>());
};

struct Session {
    _dll: Owned<HMODULE>,
    shutdown: Shutdown,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: A session owns one successful initialization and still holds the DLL.
        unsafe { (self.shutdown)() };
    }
}

#[derive(Clone, Copy)]
struct Geometry {
    width: f32,
    height: f32,
    y: f32,
    z: f32,
}

impl Geometry {
    fn new(centered: bool, placement: Placement) -> Self {
        let placement = placement.bounded();
        let width = PANEL_WIDTH * (f32::from(placement.width_percent) / 100.0);
        // Keep the cue, not the transparent space above it, anchored as the panel scales.
        let center_y = 0.5 * width * HEADROOM as f32 / WIDTH as f32;
        let cue_y = if centered { center_y } else { center_y - 0.30 };
        Self {
            width,
            height: width * HEIGHT as f32 / WIDTH as f32,
            y: cue_y + f32::from(placement.height_cm) / 100.0,
            z: -f32::from(placement.distance_cm) / 100.0,
        }
    }
}

pub(super) struct Overlay {
    _session: Session,
    system: *const SystemTable,
    api: *const OverlayTable,
    input: Option<Input>,
    centered: bool,
    geometry: Option<Geometry>,
    handle: u64,
    submitted: Option<ID3D11Texture2D>,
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

impl Overlay {
    pub(super) fn connect(centered: bool, placement: Placement) -> Result<Self, String> {
        let path = std::env::current_exe()
            .map_err(|e| format!("locate overlay executable: {e}"))?
            .with_file_name("openvr_api.dll");
        let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: NUL-terminated absolute path to the staged DLL; we own the returned reference.
        let dll = unsafe {
            Owned::new(
                LoadLibraryW(PCWSTR(wide.as_ptr()))
                    .map_err(|e| format!("load {}: {e}", path.display()))?,
            )
        };
        let symbol = |name: &CStr| {
            // SAFETY: The module is loaded and name is NUL-terminated.
            unsafe { GetProcAddress(*dll, PCSTR(name.as_ptr().cast())) }
                .ok_or_else(|| format!("openvr_api.dll missing {name:?}"))
        };
        // SAFETY: Each named export has the signature from openvr_api_public.cpp above.
        let (init, shutdown, interface) = unsafe {
            (
                transmute::<Export, Init>(symbol(c"VR_InitInternal")?),
                transmute::<Export, Shutdown>(symbol(c"VR_ShutdownInternal")?),
                transmute::<Export, GetInterface>(symbol(c"VR_GetGenericInterface")?),
            )
        };
        let mut error = 0;
        // SAFETY: This process owns the OpenVR client and supplies writable error storage.
        unsafe { init(&mut error, VR_APPLICATION_OVERLAY) };
        if error != 0 {
            return Err(format!(
                "OpenVR VR_InitInternal failed (EVRInitError {error})"
            ));
        }
        let session = Session {
            _dll: dll,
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
        let input = table(c"FnTable:IVRInput_010")
            .and_then(|ptr| {
                // SAFETY: The session owns IVRInput_010 through the last pointer sample.
                unsafe {
                    Input::connect(
                        ptr.cast(),
                        &path.with_file_name("input").join("actions.json"),
                    )
                }
            })
            .inspect_err(|error| {
                eprintln!("DangoFBT Guided: controller input unavailable: {error}")
            })
            .ok();
        let mut handle = 0;
        // SAFETY: IVROverlay_028 matches OverlayTable; CreateOverlay borrows both strings.
        unsafe {
            check(
                "CreateOverlay",
                ((*api).create)(
                    c"dev.dangofbt.guided".as_ptr(),
                    c"DangoFBT Guided".as_ptr(),
                    &mut handle,
                ),
            )?;
        }
        let mut overlay = Self {
            _session: session,
            system,
            api,
            input,
            centered,
            geometry: None,
            handle,
            submitted: None,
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
        overlay.place(placement)?;
        Ok(overlay)
    }

    pub(super) fn place(&mut self, placement: Placement) -> Result<(), String> {
        let next = Geometry::new(self.centered, placement);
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
        if self.geometry.is_none_or(|g| g.y != next.y || g.z != next.z) {
            let transform = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, next.y],
                [0.0, 0.0, 1.0, next.z],
            ];
            // SAFETY: The overlay owns the handle and session. The matrix matches HmdMatrix34_t.
            check("SetOverlayTransformTrackedDeviceRelative", unsafe {
                ((*self.api).set_relative)(self.handle, HMD, &transform)
            })?;
        }
        self.geometry = Some(next);
        Ok(())
    }

    pub(super) fn has_input(&self) -> bool {
        self.input.is_some()
    }

    pub(super) fn pointers(&self) -> Option<[Option<Ray>; 2]> {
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
                return None;
            }
            (system.poses)(STANDING, 0.0, &mut head, 1);
        }
        input.sample(&head, self.geometry?)
    }

    pub(super) fn adapter_index(&self) -> Result<u32, String> {
        let mut index = -1;
        // SAFETY: IVRSystem_023 writes a single signed adapter index, or -1 on error.
        unsafe { ((*self.system).dxgi_output_info)(&mut index) };
        u32::try_from(index).map_err(|_| format!("OpenVR GetDXGIOutputInfo returned {index}"))
    }

    pub(super) fn submit(&mut self, image: ID3D11Texture2D) -> Result<(), String> {
        let texture = Texture {
            handle: image.as_raw(),
            kind: TEXTURE_DIRECTX,
            color_space: COLOR_SPACE_GAMMA,
        };
        // SAFETY: Keep each submitted texture alive through replacement or ClearOverlayTexture.
        unsafe {
            let api = &*self.api;
            check(
                "SetOverlayTexture",
                (api.set_texture)(self.handle, &texture),
            )?;
            if self.submitted.replace(image).is_none() {
                check("ShowOverlay", (api.show)(self.handle))?;
            }
            Ok(())
        }
    }

    pub(super) fn quit_requested(&self) -> bool {
        let mut event = Event::default();
        // SAFETY: The buffer and byte count match the Windows VREvent_t layout.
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
        // SAFETY: Session drops after this method, so all three calls still have a live table.
        unsafe {
            let api = &*self.api;
            (api.hide)(self.handle);
            (api.clear_texture)(self.handle);
            (api.destroy)(self.handle);
        }
    }
}
