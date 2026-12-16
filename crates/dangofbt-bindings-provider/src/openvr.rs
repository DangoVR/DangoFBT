//! Runtime OpenVR C API dynamic loader (`libopenvr_api.so` / `openvr_api.dll`).
//!
//! Loads OpenVR dynamically at runtime so `dangofbt-bindings-provider` compiles and tests
//! cleanly on machines without SteamVR installed, while supporting real OpenVR at runtime.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use crate::{ACTION_SET_PATH, APP_KEY, BindingAction, DigitalActionState, OpenVrBackend, VrEvent};

const VR_APPLICATION_BACKGROUND: c_int = 3;
const VR_APPLICATION_UTILITY: c_int = 4;
const VR_INIT_ERROR_NONE: c_int = 0;
const VR_INIT_ERROR_INIT_RETRY: c_int = 115;
const VR_INIT_ERROR_DRIVER_WIRELESS_HMD_NOT_CONNECTED: c_int = 213;
const VR_INPUT_ERROR_NONE: c_int = 0;
const VR_INPUT_ERROR_IPC_ERROR: c_int = 7;
const VR_EVENT_QUIT: u32 = 700;
const INVALID_HANDLE: u64 = 0;

// IVRSystem_023 inserted PollNextEventWithPoseAndOverlays before AcknowledgeQuit_Exiting.
const IVR_SYSTEM_FN_TABLES: [(&[u8], usize); 2] = [
    (b"FnTable:IVRSystem_023\0", 44),
    (b"FnTable:IVRSystem_022\0", 43),
];
const IVR_INPUT_FN_TABLE: &[u8] = b"FnTable:IVRInput_010\0";
const IVR_APPLICATIONS_FN_TABLE: &[u8] = b"FnTable:IVRApplications_007\0";
const VR_APPLICATION_ERROR_NONE: c_int = 0;
const VR_APPLICATION_ERROR_APP_KEY_ALREADY_EXISTS: c_int = 100;
const VR_APPLICATION_ERROR_UNKNOWN_APPLICATION: c_int = 104;
const IVR_APPLICATIONS_ADD_MANIFEST_SLOT: usize = 0;
const IVR_APPLICATIONS_IDENTIFY_SLOT: usize = 11;
const IVR_APPLICATIONS_SET_AUTO_LAUNCH_SLOT: usize = 17;

type VrInitInternalFn = unsafe extern "C" fn(*mut c_int, c_int) -> u32;
type VrShutdownInternalFn = unsafe extern "C" fn();
type VrGetGenericInterfaceFn = unsafe extern "C" fn(*const c_char, *mut c_int) -> *mut c_void;
type VrGetInitErrorSymbolFn = unsafe extern "C" fn(c_int) -> *const c_char;
type AddApplicationManifestFn = unsafe extern "C" fn(*const c_char, bool) -> c_int;
type IdentifyApplicationFn = unsafe extern "C" fn(u32, *const c_char) -> c_int;
type SetApplicationAutoLaunchFn = unsafe extern "C" fn(*const c_char, bool) -> c_int;

// OpenVR C API `VREvent_t` (`openvr_capi.h`: `#pragma pack(push, 4)` on Linux/macOS -> 60 bytes;
// default 8-byte union alignment on Windows -> 64 bytes with `data` at offset 16).
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[repr(C, packed(4))]
struct VrEventRaw {
    event_type: u32,
    tracked_device_index: u32,
    event_age_seconds: f32,
    data: [u64; 6],
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[repr(C)]
struct VrEventRaw {
    event_type: u32,
    tracked_device_index: u32,
    event_age_seconds: f32,
    data: [u64; 6],
}

#[repr(C)]
struct VrActiveActionSetRaw {
    action_set: u64,
    restricted_to_device: u64,
    secondary_action_set: u64,
    padding: u32,
    priority: i32,
}

#[repr(C)]
struct InputDigitalActionDataRaw {
    active: bool,
    _pad0: [u8; 7],
    active_origin: u64,
    state: bool,
    changed: bool,
    _pad1: [u8; 2],
    update_time: f32,
}

// `FnTable:IVRInput_010` prefix matching `openvr_capi.h`.
#[repr(C)]
struct VrInputFnTable {
    set_action_manifest_path: unsafe extern "C" fn(*const c_char) -> c_int,
    get_action_set_handle: unsafe extern "C" fn(*const c_char, *mut u64) -> c_int,
    get_action_handle: unsafe extern "C" fn(*const c_char, *mut u64) -> c_int,
    get_input_source_handle: *const c_void,
    update_action_state: unsafe extern "C" fn(*mut VrActiveActionSetRaw, u32, u32) -> c_int,
    get_digital_action_data:
        unsafe extern "C" fn(u64, *mut InputDigitalActionDataRaw, u32, u64) -> c_int,
}

// `PollNextEvent` is at slot 29 in `VR_IVRSystem_FnTable` (`IVRSystem_022` and `IVRSystem_023`).
const IVR_SYSTEM_POLL_NEXT_EVENT_SLOT: usize = 29;
type PollNextEventFn = unsafe extern "C" fn(*mut VrEventRaw, u32) -> bool;
type AcknowledgeQuitFn = unsafe extern "C" fn();

// OpenVR owns one runtime per process. Hold the lock while borrowing its getter or changing its lifetime.
static LIVE_INTERFACE: Mutex<Option<VrGetGenericInterfaceFn>> = Mutex::new(None);

/// Live OpenVR client backed by a dynamically loaded `openvr_api` shared library.
pub struct DynamicOpenVr {
    _session: OpenVrSession,
    poll_next_event: PollNextEventFn,
    acknowledge_quit: AcknowledgeQuitFn,
    input: *const VrInputFnTable,
    action_set: u64,
    action_handles: [u64; 5],
}

impl std::fmt::Debug for DynamicOpenVr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DynamicOpenVr")
            .field("action_set", &self.action_set)
            .field("action_handles", &self.action_handles)
            .finish()
    }
}

struct OpenVrApi {
    _lib: DynamicLibrary,
    init: VrInitInternalFn,
    shutdown: VrShutdownInternalFn,
    get_iface: VrGetGenericInterfaceFn,
    err_sym: Option<VrGetInitErrorSymbolFn>,
}

impl OpenVrApi {
    fn load(lib_path: Option<&Path>) -> Result<Self, String> {
        let lib = DynamicLibrary::open(lib_path)?;
        // SAFETY: Symbol signatures match Valve's `openvr_capi.h` exports.
        let init: VrInitInternalFn = unsafe { lib.symbol(b"VR_InitInternal\0")? };
        // SAFETY: Symbol signature matches `VR_ShutdownInternal` in `openvr_capi.h`.
        let shutdown: VrShutdownInternalFn = unsafe { lib.symbol(b"VR_ShutdownInternal\0")? };
        // SAFETY: Symbol signature matches `VR_GetGenericInterface` in `openvr_capi.h`.
        let get_iface: VrGetGenericInterfaceFn =
            unsafe { lib.symbol(b"VR_GetGenericInterface\0")? };
        // SAFETY: Symbol signature matches `VR_GetVRInitErrorAsSymbol` in `openvr_capi.h`.
        let err_sym: Option<VrGetInitErrorSymbolFn> =
            unsafe { lib.symbol(b"VR_GetVRInitErrorAsSymbol\0").ok() };

        Ok(Self {
            _lib: lib,
            init,
            shutdown,
            get_iface,
            err_sym,
        })
    }

    fn initialize(&self, app_type: c_int) -> c_int {
        let mut err = VR_INIT_ERROR_NONE;
        // SAFETY: `err` is a valid out-pointer and the caller holds the process session lock.
        unsafe { (self.init)(&mut err, app_type) };
        err
    }

    fn init_error(&self, err: c_int) -> String {
        let symbol = self
            .err_sym
            .and_then(|f| {
                // SAFETY: `VR_GetVRInitErrorAsSymbol` returns a static NUL-terminated string.
                let ptr = unsafe { f(err) };
                if ptr.is_null() {
                    None
                } else {
                    // SAFETY: `ptr` is non-null and points to OpenVR's static NUL-terminated error symbol.
                    Some(
                        unsafe { CStr::from_ptr(ptr) }
                            .to_string_lossy()
                            .into_owned(),
                    )
                }
            })
            .unwrap_or_else(|| format!("code {err}"));
        format!("OpenVR VR_InitInternal failed: {symbol}")
    }
}

struct OpenVrSession {
    api: OpenVrApi,
    published: bool,
}

impl Drop for OpenVrSession {
    fn drop(&mut self) {
        // Utility and startup failure paths already hold the lock.
        let _lock = self.published.then(|| {
            let mut live = LIVE_INTERFACE.lock().unwrap_or_else(|e| e.into_inner());
            *live = None;
            live
        });
        // SAFETY: Each session owns one successful VR_InitInternal and keeps the library loaded.
        unsafe { (self.api.shutdown)() };
    }
}

fn check_stop(stop: &AtomicBool) -> Result<(), String> {
    if stop.load(Ordering::Relaxed) {
        return Err("OpenVR connection cancelled".into());
    }
    Ok(())
}

impl DynamicOpenVr {
    /// Opens a background session and resolves the actions in the materialized input manifest.
    pub fn connect(
        lib_path: Option<&Path>,
        manifest_path: &Path,
        stop: &AtomicBool,
    ) -> Result<Self, String> {
        check_stop(stop)?;
        let api = OpenVrApi::load(lib_path)?;
        let mut retries = 0;
        let mut live = loop {
            let live = LIVE_INTERFACE.lock().unwrap_or_else(|e| e.into_inner());
            check_stop(stop)?;
            if live.is_some() {
                return Err("OpenVR background session already active".into());
            }
            match api.initialize(VR_APPLICATION_BACKGROUND) {
                VR_INIT_ERROR_NONE => break live,
                VR_INIT_ERROR_DRIVER_WIRELESS_HMD_NOT_CONNECTED | VR_INIT_ERROR_INIT_RETRY
                    if retries < 59 =>
                {
                    drop(live);
                    retries += 1;
                    for _ in 0..10 {
                        check_stop(stop)?;
                        thread::sleep(Duration::from_millis(50));
                    }
                }
                err => return Err(api.init_error(err)),
            }
        };
        let get_iface = api.get_iface;
        let mut session = OpenVrSession {
            api,
            published: false,
        };
        check_stop(stop)?;
        let mut iface_err = VR_INIT_ERROR_NONE;
        let mut system = None;
        for (table_name, quit_slot) in IVR_SYSTEM_FN_TABLES {
            iface_err = VR_INIT_ERROR_NONE;
            // SAFETY: `table_name` is NUL-terminated; `iface_err` is a valid out-pointer.
            let candidate =
                unsafe { get_iface(table_name.as_ptr().cast::<c_char>(), &mut iface_err) };
            if !candidate.is_null() && iface_err == VR_INIT_ERROR_NONE {
                system = Some((candidate, quit_slot));
                break;
            }
        }
        let (sys_ptr, quit_slot) = system
            .ok_or_else(|| format!("OpenVR IVRSystem_023/022 unavailable (error {iface_err})"))?;

        // SAFETY: `IVR_INPUT_FN_TABLE` is NUL-terminated; `iface_err` is a valid out-pointer.
        let input_ptr =
            unsafe { get_iface(IVR_INPUT_FN_TABLE.as_ptr().cast::<c_char>(), &mut iface_err) };
        if input_ptr.is_null() || iface_err != VR_INIT_ERROR_NONE {
            return Err(format!(
                "OpenVR IVRInput_010 unavailable (error {iface_err})"
            ));
        }

        // SAFETY: `sys_ptr` points to OpenVR's `VR_IVRSystem_FnTable` array of function pointers.
        let poll_next_event: PollNextEventFn = unsafe {
            let fn_table = sys_ptr.cast::<*const c_void>();
            std::mem::transmute::<*const c_void, PollNextEventFn>(
                *fn_table.add(IVR_SYSTEM_POLL_NEXT_EVENT_SLOT),
            )
        };

        // SAFETY: `quit_slot` belongs to the version of IVRSystem returned above.
        let acknowledge_quit = unsafe {
            std::mem::transmute::<*const c_void, AcknowledgeQuitFn>(
                *sys_ptr.cast::<*const c_void>().add(quit_slot),
            )
        };
        // SteamVR may have launched this process with the desktop auto-launch key.
        Self::register_input_app(
            get_iface,
            &manifest_path.with_file_name("manifest.vrmanifest"),
        )?;
        *live = Some(get_iface);
        session.published = true;
        drop(live);
        let mut client = Self {
            _session: session,
            poll_next_event,
            acknowledge_quit,
            input: input_ptr.cast::<VrInputFnTable>(),
            action_set: INVALID_HANDLE,
            action_handles: [INVALID_HANDLE; 5],
        };
        client.set_action_manifest_path(manifest_path, stop)?;
        client.resolve_handles()?;
        Ok(client)
    }

    fn register_input_app(
        get_iface: VrGetGenericInterfaceFn,
        manifest: &Path,
    ) -> Result<(), String> {
        let (add_manifest, identify, _) = application_functions(get_iface)?;
        add_application_manifest(add_manifest, manifest, true)?;
        let key = CString::new(APP_KEY).expect("static application key contains no NULs");
        // SteamVR 2.19 records PID 0 literally instead of resolving it to the calling process.
        // SAFETY: `key` is NUL-terminated and valid for the call.
        let err = unsafe { identify(std::process::id(), key.as_ptr()) };
        if err != VR_APPLICATION_ERROR_NONE {
            return Err(format!("OpenVR IdentifyApplication failed (code {err})"));
        }
        Ok(())
    }
}

/// Updates desktop auto-launch through the live input session or a temporary utility session.
pub fn configure_application_autolaunch(
    lib_path: Option<&Path>,
    manifest_path: Option<&Path>,
    app_key: &str,
    enabled: bool,
) -> Result<(), String> {
    let live = LIVE_INTERFACE.lock().unwrap_or_else(|e| e.into_inner());
    let utility;
    let get_iface = if let Some(get_iface) = *live {
        get_iface
    } else {
        let api = OpenVrApi::load(lib_path)?;
        let err = api.initialize(VR_APPLICATION_UTILITY);
        if err != VR_INIT_ERROR_NONE {
            return Err(api.init_error(err));
        }
        utility = OpenVrSession {
            api,
            published: false,
        };
        utility.api.get_iface
    };
    let (add_manifest, _, set_auto_launch) = application_functions(get_iface)?;
    if let Some(path) = manifest_path.filter(|p| enabled || p.is_file()) {
        add_application_manifest(add_manifest, path, false)?;
    }

    let c_app_key =
        CString::new(app_key).map_err(|_| "application key contains NUL byte".to_string())?;
    // SAFETY: `c_app_key` is NUL-terminated and `set_auto_launch` is slot 17 of `IVRApplications_007`.
    let auto_err = unsafe { set_auto_launch(c_app_key.as_ptr(), enabled) };
    if auto_err != VR_APPLICATION_ERROR_NONE
        && !(!enabled && auto_err == VR_APPLICATION_ERROR_UNKNOWN_APPLICATION)
    {
        return Err(format!(
            "OpenVR SetApplicationAutoLaunch failed (code {auto_err})"
        ));
    }

    Ok(())
}

fn application_functions(
    get_iface: VrGetGenericInterfaceFn,
) -> Result<
    (
        AddApplicationManifestFn,
        IdentifyApplicationFn,
        SetApplicationAutoLaunchFn,
    ),
    String,
> {
    let mut iface_err = VR_INIT_ERROR_NONE;
    // SAFETY: `IVR_APPLICATIONS_FN_TABLE` is NUL-terminated and `iface_err` is a valid out-pointer.
    let apps_ptr = unsafe {
        get_iface(
            IVR_APPLICATIONS_FN_TABLE.as_ptr().cast::<c_char>(),
            &mut iface_err,
        )
    };
    if apps_ptr.is_null() || iface_err != VR_INIT_ERROR_NONE {
        return Err(format!(
            "OpenVR IVRApplications_007 unavailable (error {iface_err})"
        ));
    }

    // SAFETY: `apps_ptr` points to OpenVR's `VR_IVRApplications_FnTable` function pointer array
    // (`openvr_capi.h`: slots 0, 11 and 17 add the manifest, identify the process and set auto-launch).
    Ok(unsafe {
        let fn_table = apps_ptr.cast::<*const c_void>();
        (
            std::mem::transmute::<*const c_void, AddApplicationManifestFn>(
                *fn_table.add(IVR_APPLICATIONS_ADD_MANIFEST_SLOT),
            ),
            std::mem::transmute::<*const c_void, IdentifyApplicationFn>(
                *fn_table.add(IVR_APPLICATIONS_IDENTIFY_SLOT),
            ),
            std::mem::transmute::<*const c_void, SetApplicationAutoLaunchFn>(
                *fn_table.add(IVR_APPLICATIONS_SET_AUTO_LAUNCH_SLOT),
            ),
        )
    })
}

fn add_application_manifest(
    add_manifest: AddApplicationManifestFn,
    path: &Path,
    temporary: bool,
) -> Result<(), String> {
    let c_manifest = CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "application manifest path contains NUL byte".to_string())?;
    // SAFETY: `c_manifest` is a NUL-terminated UTF-8 path valid for the duration of the call.
    let err = unsafe { add_manifest(c_manifest.as_ptr(), temporary) };
    match err {
        VR_APPLICATION_ERROR_NONE | VR_APPLICATION_ERROR_APP_KEY_ALREADY_EXISTS => Ok(()),
        _ => Err(format!("OpenVR AddApplicationManifest failed (code {err})")),
    }
}

impl DynamicOpenVr {
    fn set_action_manifest_path(&mut self, path: &Path, stop: &AtomicBool) -> Result<(), String> {
        let c_path = CString::new(path.to_string_lossy().as_bytes())
            .map_err(|_| "action manifest path contains NUL byte".to_string())?;
        let mut err = VR_INPUT_ERROR_IPC_ERROR;
        let mut tries = 0;
        while err == VR_INPUT_ERROR_IPC_ERROR && tries < 30 {
            check_stop(stop)?;
            // SAFETY: `self.input` is a valid `FnTable:IVRInput_010` pointer and `c_path` is NUL-terminated.
            err = unsafe { ((*self.input).set_action_manifest_path)(c_path.as_ptr()) };
            if err == VR_INPUT_ERROR_IPC_ERROR {
                tries += 1;
                thread::sleep(Duration::from_millis(100));
            }
        }
        if err != VR_INPUT_ERROR_NONE {
            return Err(format!("SetActionManifestPath failed (code {err})"));
        }
        Ok(())
    }

    fn resolve_handles(&mut self) -> Result<(), String> {
        let set_c = CString::new(ACTION_SET_PATH).expect("static path has no NUL");
        let mut set_handle = INVALID_HANDLE;
        // SAFETY: `self.input` is valid and `set_handle` is a valid out-pointer.
        let err = unsafe { ((*self.input).get_action_set_handle)(set_c.as_ptr(), &mut set_handle) };
        if err != VR_INPUT_ERROR_NONE || set_handle == INVALID_HANDLE {
            return Err(format!("GetActionSetHandle failed (code {err})"));
        }
        self.action_set = set_handle;

        for (idx, action) in BindingAction::ALL.into_iter().enumerate() {
            let action_c = CString::new(action.path()).expect("static path has no NUL");
            let mut handle = INVALID_HANDLE;
            // SAFETY: `self.input` is valid and `handle` is a valid out-pointer.
            let err = unsafe { ((*self.input).get_action_handle)(action_c.as_ptr(), &mut handle) };
            if err != VR_INPUT_ERROR_NONE || handle == INVALID_HANDLE {
                return Err(format!(
                    "GetActionHandle({}) failed (code {err})",
                    action.path()
                ));
            }
            self.action_handles[idx] = handle;
        }
        Ok(())
    }
}

impl OpenVrBackend for DynamicOpenVr {
    fn poll_event(&mut self) -> Option<VrEvent> {
        let mut raw = VrEventRaw {
            event_type: 0,
            tracked_device_index: 0,
            event_age_seconds: 0.0,
            data: [0; 6],
        };
        // SAFETY: `raw` is properly initialized and sized for `PollNextEvent`.
        let has_event =
            unsafe { (self.poll_next_event)(&mut raw, std::mem::size_of::<VrEventRaw>() as u32) };
        if !has_event {
            return None;
        }
        let event_type = raw.event_type;
        if event_type == VR_EVENT_QUIT {
            // SAFETY: IVRSystem is valid until the worker drops this session.
            unsafe { (self.acknowledge_quit)() };
            Some(VrEvent::Quit)
        } else {
            Some(VrEvent::Other(event_type))
        }
    }

    fn update_action_state(&mut self) -> Result<(), String> {
        let mut active = VrActiveActionSetRaw {
            action_set: self.action_set,
            restricted_to_device: INVALID_HANDLE,
            secondary_action_set: INVALID_HANDLE,
            padding: 0,
            priority: 0,
        };
        // SAFETY: `self.input` is valid and `active` is a single-element `VRActiveActionSet_t`.
        let err = unsafe {
            ((*self.input).update_action_state)(
                &mut active,
                std::mem::size_of::<VrActiveActionSetRaw>() as u32,
                1,
            )
        };
        if err != VR_INPUT_ERROR_NONE {
            return Err(format!("UpdateActionState failed (code {err})"));
        }
        Ok(())
    }

    fn digital_action_state(
        &mut self,
        action: BindingAction,
    ) -> Result<DigitalActionState, String> {
        let idx = BindingAction::ALL
            .iter()
            .position(|&a| a == action)
            .ok_or_else(|| "unknown action".to_string())?;
        let handle = self.action_handles[idx];
        let mut data = InputDigitalActionDataRaw {
            active: false,
            _pad0: [0; 7],
            active_origin: 0,
            state: false,
            changed: false,
            _pad1: [0; 2],
            update_time: 0.0,
        };
        // SAFETY: `self.input` is valid and `data` is initialized for `GetDigitalActionData`.
        let err = unsafe {
            ((*self.input).get_digital_action_data)(
                handle,
                &mut data,
                std::mem::size_of::<InputDigitalActionDataRaw>() as u32,
                INVALID_HANDLE,
            )
        };
        if err != VR_INPUT_ERROR_NONE {
            return Err(format!("GetDigitalActionData failed (code {err})"));
        }
        Ok(DigitalActionState {
            active: data.active,
            changed: data.changed,
            state: data.state,
        })
    }
}

struct DynamicLibrary {
    handle: *mut c_void,
}

impl DynamicLibrary {
    fn open(path: Option<&Path>) -> Result<Self, String> {
        #[cfg(unix)]
        {
            const RTLD_NOW: c_int = 2;
            const DEFAULT_LIB: &str = "libopenvr_api.so";
            unsafe extern "C" {
                fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
            }
            let adjacent = path
                .is_none()
                .then(|| {
                    std::env::current_exe()
                        .ok()
                        .and_then(|exe| exe.parent().map(|dir| dir.join(DEFAULT_LIB)))
                        .filter(|candidate| candidate.is_file())
                })
                .flatten();
            let resolved = path.or(adjacent.as_deref());
            let name = match resolved {
                Some(p) => CString::new(p.to_string_lossy().as_bytes())
                    .map_err(|_| "library path contains NUL".to_string())?,
                None => CString::new(DEFAULT_LIB).expect("static string"),
            };
            // SAFETY: `name` is NUL-terminated.
            let handle = unsafe { dlopen(name.as_ptr(), RTLD_NOW) };
            if handle.is_null() {
                return Err(format!(
                    "failed to load OpenVR library {}",
                    name.to_string_lossy()
                ));
            }
            Ok(Self { handle })
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            const DEFAULT_LIB: &str = "openvr_api.dll";
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn LoadLibraryW(name: *const u16) -> *mut c_void;
            }
            let adjacent = path
                .is_none()
                .then(|| {
                    std::env::current_exe()
                        .ok()
                        .and_then(|exe| exe.parent().map(|dir| dir.join(DEFAULT_LIB)))
                        .filter(|candidate| candidate.is_file())
                })
                .flatten();
            let resolved = path.or(adjacent.as_deref());
            let wide: Vec<u16> = match resolved {
                Some(p) => p.as_os_str().encode_wide().chain(Some(0)).collect(),
                None => std::ffi::OsStr::new(DEFAULT_LIB)
                    .encode_wide()
                    .chain(Some(0))
                    .collect(),
            };
            // SAFETY: `wide` is NUL-terminated UTF-16.
            let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
            if handle.is_null() {
                return Err("failed to load openvr_api.dll".to_string());
            }
            Ok(Self { handle })
        }
    }

    unsafe fn symbol<T: Copy>(&self, name_nul: &[u8]) -> Result<T, String> {
        #[cfg(unix)]
        let ptr = {
            unsafe extern "C" {
                fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
            }
            // SAFETY: `self.handle` is a valid `dlopen` handle and `name_nul` is NUL-terminated.
            unsafe { dlsym(self.handle, name_nul.as_ptr().cast::<c_char>()) }
        };
        #[cfg(windows)]
        let ptr = {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
            }
            // SAFETY: `self.handle` is a valid module handle and `name_nul` is NUL-terminated.
            unsafe { GetProcAddress(self.handle, name_nul.as_ptr().cast::<c_char>()) }
        };
        if ptr.is_null() {
            let sym = CStr::from_bytes_with_nul(name_nul)
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|_| "<invalid>".to_string());
            return Err(format!("missing OpenVR symbol {sym}"));
        }
        // SAFETY: Caller guarantees `T` matches the exported C function pointer signature.
        Ok(unsafe { std::mem::transmute_copy(&ptr) })
    }
}

impl Drop for DynamicLibrary {
    fn drop(&mut self) {
        if self.handle.is_null() {
            return;
        }
        #[cfg(unix)]
        {
            unsafe extern "C" {
                fn dlclose(handle: *mut c_void) -> c_int;
            }
            // SAFETY: `self.handle` was returned by `dlopen`.
            unsafe {
                dlclose(self.handle);
            }
        }
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn FreeLibrary(module: *mut c_void) -> c_int;
            }
            // SAFETY: `self.handle` was returned by `LoadLibraryW`.
            unsafe {
                FreeLibrary(self.handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_connection_does_not_load_openvr() {
        let err = DynamicOpenVr::connect(
            Some(Path::new("missing-openvr-library")),
            Path::new("action_manifest.json"),
            &AtomicBool::new(true),
        )
        .unwrap_err();
        assert!(err.contains("cancelled"));
    }

    #[test]
    fn openvr_retry_error_codes_and_abi_match_openvr_headers() {
        assert_eq!(VR_INPUT_ERROR_IPC_ERROR, 7);
        assert_eq!(VR_INIT_ERROR_INIT_RETRY, 115);
        assert_eq!(IVR_SYSTEM_POLL_NEXT_EVENT_SLOT, 29);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            assert_eq!(std::mem::size_of::<VrEventRaw>(), 60);
            assert_eq!(std::mem::offset_of!(VrEventRaw, data), 12);
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            assert_eq!(std::mem::size_of::<VrEventRaw>(), 64);
            assert_eq!(std::mem::offset_of!(VrEventRaw, data), 16);
        }
    }
}
