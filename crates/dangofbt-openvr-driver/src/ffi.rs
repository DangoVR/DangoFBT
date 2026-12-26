//! C ABI boundary between the Rust driver core and the thin C++ `openvr_driver.h` adapter.

#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::ffi::c_int;
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;
use std::sync::Arc;

use dangofbt_domain::Bone;
use dangofbt_protocol::solarxr::FallbackHookStatus;

use crate::core::{DriverHost, DriverPose, FallbackHookSync, FeederDeviceMeta, FeederPoseSample};
use crate::fallback::{ControllerCandidate, os_monotonic_ns};
use crate::math::FullDriverPose;
use crate::runtime::DriverRuntime;

mod render_model;

/// Plain C pose struct mirroring `CDriverPose` in `cpp/driver_ffi.h`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CDriverPose {
    pub pos: [f64; 3],
    pub rot_wxyz: [f64; 4],
    pub vel: [f64; 3],
    pub ang_vel: [f64; 3],
    pub world_from_driver_pos: [f64; 3],
    pub world_from_driver_rot_wxyz: [f64; 4],
    pub pose_time_offset: f64,
    pub tracking_result: i32,
    pub pose_is_valid: u8,
    pub device_is_connected: u8,
    pub will_drift_in_yaw: u8,
    pub should_apply_head_model: u8,
}

impl From<&DriverPose> for CDriverPose {
    fn from(pose: &DriverPose) -> Self {
        Self {
            pos: pose.pos,
            rot_wxyz: pose.rot_wxyz,
            vel: pose.vel,
            ang_vel: pose.ang_vel,
            world_from_driver_pos: pose.world_from_driver_pos,
            world_from_driver_rot_wxyz: pose.world_from_driver_rot_wxyz,
            pose_time_offset: pose.pose_time_offset,
            tracking_result: pose.tracking_result,
            pose_is_valid: u8::from(pose.pose_is_valid),
            device_is_connected: u8::from(pose.device_is_connected),
            will_drift_in_yaw: u8::from(pose.will_drift_in_yaw),
            should_apply_head_model: u8::from(pose.should_apply_head_model),
        }
    }
}

/// Plain C feeder pose sample mirroring `CFeederPoseSample` in `cpp/driver_ffi.h`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CFeederPoseSample {
    pub device_index: u32,
    pub device_class: i32,
    pub tracking_result: i32,
    pub device_is_connected: u8,
    pub pose_is_valid: u8,
    pub has_battery: u8,
    pub is_charging: u8,
    pub battery_percentage: f32,
    pub matrix_3x4: [f32; 12],
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub retrieved_at_ns: u64,
    pub reference_generation: u64,
}

impl Default for CFeederPoseSample {
    fn default() -> Self {
        Self {
            device_index: 0,
            device_class: 0,
            tracking_result: 0,
            device_is_connected: 0,
            pose_is_valid: 0,
            has_battery: 0,
            is_charging: 0,
            battery_percentage: 0.0,
            matrix_3x4: [0.0; 12],
            velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            retrieved_at_ns: 0,
            reference_generation: 0,
        }
    }
}

/// Borrowed device metadata passed synchronously from C++ to Rust.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CFeederDeviceMeta {
    pub device_index: u32,
    pub device_class: i32,
    pub controller_role_hint: i32,
    pub tracking_system: *const c_char,
    pub serial: *const c_char,
    pub model: *const c_char,
    pub manufacturer: *const c_char,
    pub controller_type: *const c_char,
    pub render_model_path: *const c_char,
}

/// Full OpenVR `DriverPose_t` mirror matching `CFullDriverPose` in `cpp/driver_ffi.h`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CFullDriverPose {
    pub pose_time_offset: f64,
    pub world_from_driver_rot_wxyz: [f64; 4],
    pub world_from_driver_pos: [f64; 3],
    pub driver_from_head_rot_wxyz: [f64; 4],
    pub driver_from_head_pos: [f64; 3],
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub acc: [f64; 3],
    pub rot_wxyz: [f64; 4],
    pub ang_vel: [f64; 3],
    pub ang_acc: [f64; 3],
    pub tracking_result: i32,
    pub pose_is_valid: u8,
    pub will_drift_in_yaw: u8,
    pub should_apply_head_model: u8,
    pub device_is_connected: u8,
    pub is_deactivation_synthetic: u8,
}

impl From<&FullDriverPose> for CFullDriverPose {
    fn from(pose: &FullDriverPose) -> Self {
        Self {
            pose_time_offset: pose.pose_time_offset,
            world_from_driver_rot_wxyz: pose.world_from_driver_rot_wxyz,
            world_from_driver_pos: pose.world_from_driver_pos,
            driver_from_head_rot_wxyz: pose.driver_from_head_rot_wxyz,
            driver_from_head_pos: pose.driver_from_head_pos,
            pos: pose.pos,
            vel: pose.vel,
            acc: pose.acc,
            rot_wxyz: pose.rot_wxyz,
            ang_vel: pose.ang_vel,
            ang_acc: pose.ang_acc,
            tracking_result: pose.tracking_result,
            pose_is_valid: u8::from(pose.pose_is_valid),
            will_drift_in_yaw: u8::from(pose.will_drift_in_yaw),
            should_apply_head_model: u8::from(pose.should_apply_head_model),
            device_is_connected: u8::from(pose.device_is_connected),
            is_deactivation_synthetic: 0,
        }
    }
}

impl From<CFullDriverPose> for FullDriverPose {
    fn from(pose: CFullDriverPose) -> Self {
        Self {
            pose_time_offset: pose.pose_time_offset,
            world_from_driver_rot_wxyz: pose.world_from_driver_rot_wxyz,
            world_from_driver_pos: pose.world_from_driver_pos,
            driver_from_head_rot_wxyz: pose.driver_from_head_rot_wxyz,
            driver_from_head_pos: pose.driver_from_head_pos,
            pos: pose.pos,
            vel: pose.vel,
            acc: pose.acc,
            rot_wxyz: pose.rot_wxyz,
            ang_vel: pose.ang_vel,
            ang_acc: pose.ang_acc,
            tracking_result: pose.tracking_result,
            pose_is_valid: pose.pose_is_valid != 0,
            will_drift_in_yaw: pose.will_drift_in_yaw != 0,
            should_apply_head_model: pose.should_apply_head_model != 0,
            device_is_connected: pose.device_is_connected != 0,
        }
    }
}

/// Borrowed controller candidate passed synchronously from C++ to Rust.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CControllerCandidate {
    /// `0` = Left, `1` = Right.
    pub side: u8,
    pub connected: u8,
    pub device_index: u32,
    pub serial: *const c_char,
}

/// Callback table provided by `cpp/openvr_adapter.cpp`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CHostCallbacks {
    pub ctx: *mut c_void,
    pub log_fn: extern "C" fn(ctx: *mut c_void, level: u8, msg: *const c_char),
    pub add_virtual_tracker: extern "C" fn(
        ctx: *mut c_void,
        body_part: u8,
        serial: *const c_char,
        tracker_role: *const c_char,
    ) -> u8,
    pub update_virtual_pose:
        extern "C" fn(ctx: *mut c_void, body_part: u8, pose: *const CDriverPose),
    pub update_skeletal_hand: extern "C" fn(
        ctx: *mut c_void,
        side: u8,
        pose: *const CDriverPose,
        bones: *const crate::BoneTransform,
        coverage: u16,
        controller_index: u32,
    ),
    pub update_virtual_battery:
        extern "C" fn(ctx: *mut c_void, body_part: u8, battery_pct: f32, charging: u8),
    pub update_tracker_models: extern "C" fn(ctx: *mut c_void, wifi: u64, hid: u64),
    pub get_raw_poses: extern "C" fn(
        ctx: *mut c_void,
        out_poses: *mut CFeederPoseSample,
        max_count: u32,
        out_universe_id: *mut u64,
        out_has_universe: *mut u8,
    ) -> u32,
    pub get_device_meta: extern "C" fn(
        ctx: *mut c_void,
        device_index: u32,
        cb: extern "C" fn(user_data: *mut c_void, meta: *const CFeederDeviceMeta),
        user_data: *mut c_void,
    ) -> u8,
    pub get_chaperone_sources: extern "C" fn(
        ctx: *mut c_void,
        cb: extern "C" fn(
            user_data: *mut c_void,
            driver_json: *const c_char,
            driver_path: *const c_char,
        ),
        user_data: *mut c_void,
    ),
    pub submit_controller_pose:
        extern "C" fn(ctx: *mut c_void, device_index: u32, pose: *const CFullDriverPose),
    pub sync_fallback_hook: extern "C" fn(
        ctx: *mut c_void,
        arm_hook: u8,
        left_device_index: i32,
        right_device_index: i32,
        suppress_left: u8,
        suppress_right: u8,
        intercept_loss_left: u8,
        intercept_loss_right: u8,
    ) -> u8,
    pub get_controller_candidates: extern "C" fn(
        ctx: *mut c_void,
        cb: extern "C" fn(
            user_data: *mut c_void,
            candidates: *const CControllerCandidate,
            count: u32,
        ),
        user_data: *mut c_void,
    ),
    pub sync_native_hands:
        extern "C" fn(ctx: *mut c_void, configured: u8, left_index: u32, right_index: u32) -> u8,
}

struct FfiHost {
    cb: CHostCallbacks,
}

// SAFETY: `CHostCallbacks::ctx` points to the singleton `OpenVrProvider` whose callbacks
// are thread-safe and outlive `DriverRuntime` (joined in `Cleanup()` before unload).
unsafe impl Send for FfiHost {}
// SAFETY: Same as `Send` above; OpenVR adapter synchronizes its internal device map.
unsafe impl Sync for FfiHost {}

unsafe fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: Caller guarantees `ptr` is a valid NUL-terminated C string for this call.
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

impl DriverHost for FfiHost {
    fn add_virtual_tracker(&self, bone: Bone, serial: &str, tracker_role: &str) -> bool {
        let Ok(c_serial) = CString::new(serial) else {
            return false;
        };
        let Ok(c_role) = CString::new(tracker_role) else {
            return false;
        };
        (self.cb.add_virtual_tracker)(
            self.cb.ctx,
            bone.solarxr_body_part_id(),
            c_serial.as_ptr(),
            c_role.as_ptr(),
        ) != 0
    }

    fn update_virtual_pose(&self, bone: Bone, pose: &DriverPose) {
        let c_pose = CDriverPose::from(pose);
        (self.cb.update_virtual_pose)(self.cb.ctx, bone.solarxr_body_part_id(), &c_pose);
    }

    fn update_skeletal_hand(&self, side: usize, frame: Option<&crate::HandFrame>) {
        let pose = frame.map(|f| CDriverPose::from(&f.pose));
        (self.cb.update_skeletal_hand)(
            self.cb.ctx,
            side as u8,
            pose.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
            frame.map_or(std::ptr::null(), |f| f.bones.as_ptr()),
            frame.map_or(0, |f| f.coverage),
            frame.and_then(|f| f.controller_index).unwrap_or(u32::MAX),
        );
    }

    fn update_virtual_battery(&self, bone: Bone, battery_pct: f32, charging: bool) {
        (self.cb.update_virtual_battery)(
            self.cb.ctx,
            bone.solarxr_body_part_id(),
            battery_pct,
            u8::from(charging),
        );
    }

    fn update_tracker_models(&self, models: dangofbt_protocol::solarxr::TrackerModels) {
        (self.cb.update_tracker_models)(self.cb.ctx, models.wifi, models.hid);
    }

    fn get_raw_poses(&self, out: &mut Vec<FeederPoseSample>) -> Option<u64> {
        let mut raw = [CFeederPoseSample::default(); crate::MAX_TRACKED_DEVICES];
        let mut universe_id = 0u64;
        let mut has_universe = 0u8;
        let count = (self.cb.get_raw_poses)(
            self.cb.ctx,
            raw.as_mut_ptr(),
            raw.len() as u32,
            &raw mut universe_id,
            &raw mut has_universe,
        ) as usize;
        let clamped = count.min(raw.len());
        out.clear();
        for sample in &raw[..clamped] {
            out.push(FeederPoseSample {
                device_index: sample.device_index,
                device_class: sample.device_class,
                tracking_result: sample.tracking_result,
                device_is_connected: sample.device_is_connected != 0,
                pose_is_valid: sample.pose_is_valid != 0,
                has_battery: sample.has_battery != 0,
                is_charging: sample.is_charging != 0,
                battery_percentage: sample.battery_percentage,
                matrix_3x4: sample.matrix_3x4,
                velocity: sample.velocity,
                angular_velocity: sample.angular_velocity,
                retrieved_at_ns: sample.retrieved_at_ns,
                reference_generation: sample.reference_generation,
            });
        }
        (has_universe != 0).then_some(universe_id)
    }

    fn get_device_meta(&self, device_index: u32) -> Option<FeederDeviceMeta> {
        extern "C" fn receive_meta(user_data: *mut c_void, meta: *const CFeederDeviceMeta) {
            if user_data.is_null() || meta.is_null() {
                return;
            }
            // SAFETY: `user_data` points to `Option<FeederDeviceMeta>` on the caller stack
            // and `meta` is valid for the duration of this synchronous callback.
            let slot = unsafe { &mut *user_data.cast::<Option<FeederDeviceMeta>>() };
            // SAFETY: `meta` is non-null and initialized by `get_device_meta`.
            let m = unsafe { &*meta };
            // SAFETY: All C string pointers in `m` are valid NUL-terminated or null.
            let converted = unsafe {
                FeederDeviceMeta {
                    device_index: m.device_index,
                    device_class: m.device_class,
                    controller_role_hint: m.controller_role_hint,
                    tracking_system: cstr_to_string(m.tracking_system),
                    serial: cstr_to_string(m.serial),
                    model: cstr_to_string(m.model),
                    manufacturer: cstr_to_string(m.manufacturer),
                    controller_type: cstr_to_string(m.controller_type),
                    device_from_hand: if m.render_model_path.is_null() {
                        None
                    } else {
                        CStr::from_ptr(m.render_model_path)
                            .to_str()
                            .ok()
                            .and_then(render_model::load)
                    },
                }
            };
            *slot = Some(converted);
        }

        let mut out: Option<FeederDeviceMeta> = None;
        let ok = (self.cb.get_device_meta)(
            self.cb.ctx,
            device_index,
            receive_meta,
            (&raw mut out).cast::<c_void>(),
        );
        if ok != 0 { out } else { None }
    }

    fn get_chaperone_sources(&self) -> (Option<String>, Option<PathBuf>) {
        extern "C" fn receive_chap(
            user_data: *mut c_void,
            driver_json: *const c_char,
            driver_path: *const c_char,
        ) {
            if user_data.is_null() {
                return;
            }
            // SAFETY: `user_data` points to `(Option<String>, Option<PathBuf>)` on the stack.
            let slot = unsafe { &mut *user_data.cast::<(Option<String>, Option<PathBuf>)>() };
            // SAFETY: C string pointers are valid NUL-terminated or null for this callback.
            let json = unsafe { cstr_to_string(driver_json) };
            // SAFETY: Same as above.
            let path = unsafe { cstr_to_string(driver_path) };
            if !json.is_empty() {
                slot.0 = Some(json);
            }
            if !path.is_empty() {
                slot.1 = Some(PathBuf::from(path));
            }
        }

        let mut out: (Option<String>, Option<PathBuf>) = (None, None);
        (self.cb.get_chaperone_sources)(self.cb.ctx, receive_chap, (&raw mut out).cast::<c_void>());
        out
    }

    fn log(&self, level: u8, message: &str) {
        if let Ok(c_msg) = CString::new(message) {
            (self.cb.log_fn)(self.cb.ctx, level, c_msg.as_ptr());
        }
    }

    fn submit_controller_pose(&self, device_index: u32, pose: &FullDriverPose) {
        let c_pose = CFullDriverPose::from(pose);
        (self.cb.submit_controller_pose)(self.cb.ctx, device_index, &c_pose);
    }

    fn sync_native_hands(&self, configured: u8, controllers: [Option<u32>; 2]) -> u8 {
        let [left, right] = controllers.map(|index| index.unwrap_or(u32::MAX));
        (self.cb.sync_native_hands)(self.cb.ctx, configured, left, right)
    }

    fn sync_fallback_hook(&self, sync: FallbackHookSync) -> FallbackHookStatus {
        let left = sync.managed_indices[0].map_or(-1i32, |v| v as i32);
        let right = sync.managed_indices[1].map_or(-1i32, |v| v as i32);
        let raw = (self.cb.sync_fallback_hook)(
            self.cb.ctx,
            u8::from(sync.arm_hook),
            left,
            right,
            u8::from(sync.suppress_native[0]),
            u8::from(sync.suppress_native[1]),
            u8::from(sync.intercept_loss[0]),
            u8::from(sync.intercept_loss[1]),
        );
        FallbackHookStatus::from_wire(raw)
    }

    fn get_controller_candidates(&self) -> Vec<ControllerCandidate> {
        extern "C" fn receive_candidates(
            user_data: *mut c_void,
            candidates: *const CControllerCandidate,
            count: u32,
        ) {
            if user_data.is_null() || candidates.is_null() || count == 0 {
                return;
            }
            // SAFETY: `user_data` points to `Vec<ControllerCandidate>` on the caller stack.
            let out = unsafe { &mut *user_data.cast::<Vec<ControllerCandidate>>() };
            let n = (count as usize).min(2);
            // SAFETY: Caller guarantees `candidates` points to `count` valid elements for this call.
            let slice = unsafe { std::slice::from_raw_parts(candidates, n) };
            for c in slice {
                // SAFETY: `c.serial` is a valid NUL-terminated C string or null.
                let serial = unsafe { cstr_to_string(c.serial) };
                if !serial.is_empty() && c.side < 2 {
                    out.push(ControllerCandidate {
                        side: usize::from(c.side),
                        device_index: c.device_index,
                        serial,
                        connected: c.connected != 0,
                    });
                }
            }
        }

        let mut out = Vec::new();
        (self.cb.get_controller_candidates)(
            self.cb.ctx,
            receive_candidates,
            (&raw mut out).cast::<c_void>(),
        );
        out
    }
}

/// Initializes the Rust driver runtime from C++ `OpenVrProvider::Init`.
///
/// # Safety
/// `callbacks` must be a valid, non-null pointer to an initialized [`CHostCallbacks`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_init(
    callbacks: *const CHostCallbacks,
) -> *mut DriverRuntime {
    if callbacks.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: Caller guarantees `callbacks` is valid and non-null.
    let cb = unsafe { *callbacks };
    let host: Arc<dyn DriverHost> = Arc::new(FfiHost { cb });
    Box::into_raw(Box::new(DriverRuntime::start(host, None)))
}

/// Stops all worker threads and frees the Rust driver runtime.
///
/// # Safety
/// `runtime` must be null or a pointer previously returned by [`dangofbt_driver_init`] that
/// has not yet been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_cleanup(runtime: *mut DriverRuntime) {
    if runtime.is_null() {
        return;
    }
    // SAFETY: Caller transfers ownership of `runtime` back to Rust for final cleanup.
    let mut boxed = unsafe { Box::from_raw(runtime) };
    boxed.cleanup();
}

/// Nonblocking `RunFrame` hook called from `IServerTrackedDeviceProvider::RunFrame`.
///
/// # Safety
/// `runtime` must be null or a valid pointer from [`dangofbt_driver_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_run_frame(runtime: *mut DriverRuntime, hmd_ready: u8) {
    if runtime.is_null() {
        return;
    }
    // SAFETY: `runtime` is valid for the duration of the driver session.
    unsafe { &*runtime }.run_frame(hmd_ready != 0);
}

/// Notifies Rust that a virtual tracker was activated by SteamVR.
///
/// # Safety
/// `runtime` must be null or a valid pointer from [`dangofbt_driver_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_on_device_activated(
    runtime: *mut DriverRuntime,
    body_part: u8,
) {
    if runtime.is_null() {
        return;
    }
    if let Some(bone) = Bone::from_solarxr_body_part_id(body_part) {
        // SAFETY: `runtime` is valid for the duration of the driver session.
        unsafe { &*runtime }.on_device_activated(bone);
    }
}

/// Notifies Rust that a virtual tracker was deactivated by SteamVR.
///
/// # Safety
/// `runtime` must be null or a valid pointer from [`dangofbt_driver_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_on_device_deactivated(
    runtime: *mut DriverRuntime,
    body_part: u8,
) {
    if runtime.is_null() {
        return;
    }
    if let Some(bone) = Bone::from_solarxr_body_part_id(body_part) {
        // SAFETY: `runtime` is valid for the duration of the driver session.
        unsafe { &*runtime }.on_device_deactivated(bone);
    }
}

/// Captures a pre-hook native controller pose from the C++ vtable hook into the Rust mailbox.
///
/// # Safety
/// `runtime` must be null or a valid pointer from [`dangofbt_driver_init`]; `pose` must be valid
/// and non-null for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_hook_native_pose(
    runtime: *mut DriverRuntime,
    device_index: u32,
    pose: *const CFullDriverPose,
) {
    if runtime.is_null() || pose.is_null() {
        return;
    }
    let rx_ns = os_monotonic_ns();
    // SAFETY: Caller guarantees `pose` is valid and non-null.
    let raw = unsafe { *pose };
    // SAFETY: The pose hook borrows the runtime under the mailbox lifetime lock.
    unsafe { &*runtime }.push_native_controller_pose_tagged(
        device_index,
        raw.into(),
        rx_ns,
        raw.is_deactivation_synthetic != 0,
    );
}

/// Copies the latest staged pose for `body_part` into `out_pose`.
///
/// # Safety
/// `runtime` must be null or valid; `out_pose` must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangofbt_driver_get_pose(
    runtime: *mut DriverRuntime,
    body_part: u8,
    out_pose: *mut CDriverPose,
) {
    if out_pose.is_null() {
        return;
    }
    let pose = if runtime.is_null() {
        DriverPose::default()
    } else if let Some(bone) = Bone::from_solarxr_body_part_id(body_part) {
        // SAFETY: `runtime` is valid for the duration of the driver session.
        unsafe { &*runtime }.get_staged_pose(bone)
    } else {
        DriverPose::default()
    };
    // SAFETY: `out_pose` is non-null and properly aligned for `CDriverPose`.
    unsafe {
        *out_pose = CDriverPose::from(&pose);
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
unsafe extern "C" {
    fn adapter_hmd_driver_factory(
        interface_name: *const c_char,
        return_code: *mut c_int,
    ) -> *mut c_void;
    #[cfg(test)]
    fn adapter_test_feeder_slot_deactivation() -> c_int;
    #[cfg(test)]
    fn adapter_test_virtual_battery_commit_order() -> c_int;
    #[cfg(test)]
    fn adapter_test_native_hands_reentrancy_and_drain() -> c_int;
    #[cfg(test)]
    fn adapter_test_hand_ranges(bones: *const crate::BoneTransform) -> c_int;
    #[cfg(test)]
    fn adapter_test_mixed_hands() -> c_int;
    #[cfg(all(test, target_arch = "x86_64"))]
    fn adapter_test_native_hook_lifecycle() -> c_int;
    #[cfg(test)]
    fn adapter_test_render_model(part: u8, wifi: u64, hid: u64) -> *const c_char;
}

/// OpenVR driver entry point exported from `driver_dangofbt.{so,dll}`.
///
/// # Safety
/// Called by SteamVR's `vrserver` with a NUL-terminated `interface_name` and optional
/// writable `return_code` pointer.
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn HmdDriverFactory(
    interface_name: *const c_char,
    return_code: *mut c_int,
) -> *mut c_void {
    // SAFETY: Forwards SteamVR's factory arguments directly to the C++ OpenVR adapter.
    unsafe { adapter_hmd_driver_factory(interface_name, return_code) }
}

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
mod tests {
    use super::{
        adapter_test_feeder_slot_deactivation, adapter_test_native_hands_reentrancy_and_drain,
        adapter_test_virtual_battery_commit_order,
    };

    #[test]
    fn skeletal_hand_wxyz_and_aux_bones_reach_both_openvr_motion_ranges() {
        let mut bones: crate::HandSkeleton = [crate::BoneTransform {
            position: [0.0, 0.0, 0.0, 1.0],
            orientation: [1.0, 0.0, 0.0, 0.0],
        }; 31];
        bones[30].position[2] = 0.125;
        bones[30].orientation = [0.8, 0.0, 0.6, 0.0];
        // SAFETY: The adapter reads exactly 31 repr(C) transforms during this call.
        let ranges = unsafe { super::adapter_test_hand_ranges(bones.as_ptr()) };
        assert_eq!(ranges, 3);
    }

    #[test]
    fn mixed_hands_restore_the_controllers_own_skeleton() {
        // SAFETY: The test uses an isolated input device and has no external pointers.
        assert_eq!(unsafe { super::adapter_test_mixed_hands() }, 1);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn native_hooks_follow_confirmed_hands_and_restore_owned_slots() {
        // SAFETY: The probe uses local callback tables and no live SteamVR interfaces.
        assert_eq!(unsafe { super::adapter_test_native_hook_lifecycle() }, 0);
    }

    #[test]
    fn tracker_models_resolve_to_textured_triangles() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/resources");
        for (part, expected) in [
            (7, "wifi_tracker"),
            (8, "hid_tracker"),
            (9, "virtual_tracker"),
        ] {
            // SAFETY: The adapter returns static, NUL-terminated OpenVR property strings.
            let model = unsafe {
                std::ffi::CStr::from_ptr(super::adapter_test_render_model(part, 1 << 7, 1 << 8))
            };
            let relative = model.to_str().unwrap().strip_prefix("{dangofbt}/").unwrap();
            let dir = root.join(relative);
            assert_eq!(dir.file_name().unwrap(), expected);
            let path = dir.join(expected);
            let obj = std::fs::read_to_string(path.with_extension("obj")).unwrap();
            let mtl = std::fs::read_to_string(path.with_extension("mtl")).unwrap();
            assert!(obj.contains(&format!("mtllib {expected}.mtl")));
            assert!(mtl.contains(&format!("map_Kd {expected}.png")));
            let png = std::fs::read(path.with_extension("png")).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            let mut counts = [0usize; 3];
            let mut faces = 0;
            for line in obj.lines() {
                let mut fields = line.split_whitespace();
                match fields.next() {
                    Some("v") => counts[0] += 1,
                    Some("vt") => counts[1] += 1,
                    Some("vn") => counts[2] += 1,
                    Some("f") => {
                        for _ in 0..3 {
                            let mut indices = fields.next().unwrap().split('/');
                            for max in counts {
                                let i = indices.next().unwrap().parse::<usize>().unwrap();
                                assert!((1..=max).contains(&i));
                            }
                            assert!(indices.next().is_none());
                        }
                        assert!(fields.next().is_none());
                        faces += 1;
                    }
                    _ => {}
                }
            }
            assert!(faces > 0);
        }
    }

    #[test]
    fn cpp_feeder_slot_cache_emits_disconnect_sample_after_deactivation_event() {
        // SAFETY: Pure self-contained stack test in `openvr_adapter.cpp` taking no arguments.
        let rc = unsafe { adapter_test_feeder_slot_deactivation() };
        assert_eq!(
            rc, 0,
            "C++ FeederSlotPropCache deactivation regression check failed at step {rc}"
        );
    }

    #[test]
    fn cpp_virtual_battery_only_commits_cache_after_property_writes_succeed() {
        // SAFETY: Pure self-contained stack test in `openvr_adapter.cpp` taking no arguments.
        let rc = unsafe { adapter_test_virtual_battery_commit_order() };
        assert_eq!(
            rc, 0,
            "C++ VirtualTrackerDevice battery commit order regression check failed at step {rc}"
        );
    }

    #[test]
    fn cpp_native_hands_never_holds_lock_across_submit_and_bounds_drains() {
        // SAFETY: Pure self-contained test in `openvr_adapter.cpp` using isolated test state.
        let rc = unsafe { adapter_test_native_hands_reentrancy_and_drain() };
        assert_eq!(
            rc, 0,
            "C++ NativeHands reentrancy/drain regression check failed at step {rc}"
        );
    }
}
