use super::ReplayParams;
use std::{ffi::c_void, ptr::NonNull};

// SAFETY: Signatures match vendor/vqf/replay_bridge.c; replay_filter stays opaque.
unsafe extern "C" {
    fn slime_vqf_create(params: *const f32, gyr_dt: f32, acc_dt: f32, mag_dt: f32) -> *mut c_void;
    fn slime_vqf_destroy(filter: *mut c_void);
    fn slime_vqf_reset(filter: *mut c_void);
    fn slime_vqf_gyr(filter: *mut c_void, gyro: *const f32);
    fn slime_vqf_acc(filter: *mut c_void, accel: *const f32);
    fn slime_vqf_mag(filter: *mut c_void, mag: *const f32, dt: f32);
    fn slime_vqf_state(filter: *mut c_void, output: *mut f32);
}

/// One exclusively owned C filter. Construct and use on the replay worker;
/// neither the pointer nor C's compiler-dependent structs cross the safe API.
pub(super) struct Filter(NonNull<c_void>);
impl Filter {
    pub(super) fn new(
        p: &ReplayParams,
        gyro_dt: f32,
        accel_dt: f32,
        mag_dt: f32,
    ) -> Result<Self, String> {
        let params = p.values();
        // SAFETY: replay_bridge.c copies all 25 floats before returning a fresh allocation or null.
        NonNull::new(unsafe { slime_vqf_create(params.as_ptr(), gyro_dt, accel_dt, mag_dt) })
            .map(Self)
            .ok_or_else(|| "Unable to allocate firmware VQF state".to_owned())
    }
    pub(super) fn reset(&mut self) {
        // SAFETY: &mut self grants reset exclusive access to the live filter until it returns.
        unsafe { slime_vqf_reset(self.0.as_ptr()) }
    }
    pub(super) fn gyro(&mut self, v: [f32; 3]) {
        // SAFETY: The bridge uses the exclusive filter and reads three floats without retaining v.
        unsafe { slime_vqf_gyr(self.0.as_ptr(), v.as_ptr()) }
    }
    pub(super) fn accel(&mut self, v: [f32; 3]) {
        // SAFETY: The bridge uses the exclusive filter and reads three floats without retaining v.
        unsafe { slime_vqf_acc(self.0.as_ptr(), v.as_ptr()) }
    }
    pub(super) fn mag(&mut self, v: [f32; 3], dt: f32) {
        // SAFETY: The bridge uses the exclusive filter and reads three floats without retaining v.
        unsafe { slime_vqf_mag(self.0.as_ptr(), v.as_ptr(), dt) }
    }
    pub(super) fn state(&mut self) -> [f32; 22] {
        let mut result = [0.; 22];
        // SAFETY: The bridge reads the exclusive filter and writes 22 floats into result, even on error.
        unsafe { slime_vqf_state(self.0.as_ptr(), result.as_mut_ptr()) };
        result
    }
}
impl Drop for Filter {
    fn drop(&mut self) {
        // SAFETY: Filter uniquely owns the allocation from slime_vqf_create. Only Drop frees it.
        unsafe { slime_vqf_destroy(self.0.as_ptr()) }
    }
}
