//! Shared OS monotonic nanosecond clock for same-host IPC timestamp alignment.

/// Returns the current OS monotonic timestamp in nanoseconds (`CLOCK_MONOTONIC` on Unix,
/// `QueryPerformanceCounter` scaled to nanoseconds on Windows).
#[must_use]
#[allow(
    unsafe_code,
    reason = "Reads OS monotonic clock via clock_gettime/QueryPerformanceCounter for cross-process fallback timestamps"
)]
pub(crate) fn os_monotonic_ns() -> u64 {
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Timespec {
            tv_sec: i64,
            tv_nsec: i64,
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        const CLOCK_ID: i32 = 6; // CLOCK_MONOTONIC
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        const CLOCK_ID: i32 = 1; // CLOCK_MONOTONIC

        unsafe extern "C" {
            fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
        }
        let mut ts = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid aligned stack `timespec` struct matching the platform ABI.
        let rc = unsafe { clock_gettime(CLOCK_ID, &raw mut ts) };
        if rc == 0 && ts.tv_sec >= 0 && ts.tv_nsec >= 0 {
            return (ts.tv_sec as u64)
                .saturating_mul(1_000_000_000)
                .saturating_add(ts.tv_nsec as u64);
        }
        0
    }
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn QueryPerformanceCounter(lp_performance_count: *mut i64) -> i32;
            fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
        }
        let mut counter = 0i64;
        let mut freq = 0i64;
        // SAFETY: Both pointers reference valid aligned stack `i64` variables.
        let ok_c = unsafe { QueryPerformanceCounter(&raw mut counter) };
        // SAFETY: Same as above.
        let ok_f = unsafe { QueryPerformanceFrequency(&raw mut freq) };
        if ok_c != 0 && ok_f != 0 && counter >= 0 && freq > 0 {
            return ((counter as u128).saturating_mul(1_000_000_000) / (freq as u128)) as u64;
        }
        0
    }
    #[cfg(not(any(unix, windows)))]
    {
        0
    }
}
