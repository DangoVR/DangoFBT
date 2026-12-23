//! Checks for an already-running desktop instance before NSH's packaged launcher
//! processes `updates/extensions/*/next.nshpkg` or `trying.nshpkg`.
//!
//! In NSH 0.10.1, `nsh-windows-app::main()` calls `nsh_engine::updates::launch`
//! before `nsh-platform-windows` performs single-instance coordination or waits
//! for a restarted predecessor PID. Without this pre-check, a second launch or
//! restart race on Windows could transition or discard pending extension trials
//! before single-instance forwarding happens.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, TRUE, WPARAM};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, ReleaseMutex, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetPropW, GetWindowThreadProcessId, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, WM_COPYDATA,
};
use windows::core::{BOOL, HSTRING, PCWSTR};

const SYNCHRONIZE_ACCESS: u32 = 0x0010_0000;
const COPY_INSTANCE: usize = 0x4E53_4849;
const WAIT_STEPS: u32 = 50;
const WAIT_STEP: Duration = Duration::from_millis(100);
const LAUNCH_GUARD_WAIT_SLICE_MS: u32 = 100;
const LAUNCH_GUARD_WAIT_SLICES: u32 = 300;
const LAUNCH_GUARD_HANDOFF_POLL: Duration = Duration::from_millis(25);
const WAIT_OBJECT_0: u32 = 0x0000_0000;
const WAIT_ABANDONED: u32 = 0x0000_0080;

#[repr(C)]
struct CopyDataStruct {
    dw_data: usize,
    cb_data: u32,
    lp_data: *const c_void,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenMutexW(desired_access: u32, inherit_handle: BOOL, name: PCWSTR) -> HANDLE;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColdStartDecision {
    /// Launch guard is owned and no primary exists: proceed to `nsh_windows_app::main()`.
    ProceedAsPrimary,
    /// A primary instance mutex exists: forward to it.
    ForwardToPrimary,
    /// Could not establish exclusive startup ownership: exit without running `updates::launch()`.
    AbortConcurrentLaunch,
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn mutex_name(app_id: &str) -> String {
    format!("Local\\nsh-app-{}", sanitize_id(app_id))
}

fn launch_guard_mutex_name(app_id: &str) -> String {
    format!("Local\\dangofbt-launch-guard-{}", sanitize_id(app_id))
}

fn property_name(app_id: &str) -> String {
    format!("nsh.app.{}", sanitize_id(app_id))
}

fn mutex_exists(mutex: &HSTRING) -> bool {
    // SAFETY: `OpenMutexW` takes a NUL-terminated UTF-16 name and returns a
    // handle only when the mutex already exists; we close it immediately so we
    // never hold ownership or race with the primary instance.
    unsafe {
        let handle = OpenMutexW(SYNCHRONIZE_ACCESS, BOOL(0), PCWSTR(mutex.as_ptr()));
        if handle.is_invalid() {
            return false;
        }
        let _ = CloseHandle(handle);
        true
    }
}

fn wait_for_restarted_predecessor() {
    let Some(pid) = nsh_core::restart::wait_for_pid() else {
        return;
    };
    let limit = u32::try_from(nsh_core::restart::WAIT_LIMIT.as_millis()).unwrap_or(u32::MAX);
    // SAFETY: `OpenProcess` with `PROCESS_SYNCHRONIZE` waits until `pid` exits
    // (or `WAIT_LIMIT` elapses), and the handle is closed immediately after.
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(process, limit);
            let _ = CloseHandle(process);
        }
    }
}

fn find_instance_window(property: &HSTRING) -> Option<HWND> {
    struct Search<'a> {
        property: &'a HSTRING,
        found: Option<HWND>,
    }

    unsafe extern "system" fn each(window: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` points to the stack-local `Search` below for the
        // duration of `EnumWindows`.
        let search = unsafe { &mut *(lparam.0 as *mut Search<'_>) };
        // SAFETY: plain property lookup on an enumerated top-level window.
        if !unsafe { GetPropW(window, search.property) }.is_invalid() {
            search.found = Some(window);
            return BOOL(0);
        }
        TRUE
    }

    let mut search = Search {
        property,
        found: None,
    };
    // SAFETY: `each` reads only `search`, which outlives `EnumWindows`.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut search as *mut Search<'_> as isize)) };
    search.found
}

fn send_copy_data(window: HWND, payload: &[u8]) -> bool {
    let Ok(cb_data) = u32::try_from(payload.len()) else {
        return false;
    };
    let copy = CopyDataStruct {
        dw_data: COPY_INSTANCE,
        cb_data,
        lp_data: payload.as_ptr().cast(),
    };
    let mut result = 0usize;
    // SAFETY: `copy` and `payload` remain valid for the synchronous
    // `SendMessageTimeoutW` call, matching `nsh-platform-windows::linking`.
    let sent = unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, Some(&mut pid));
        if pid != 0 {
            let _ = AllowSetForegroundWindow(pid);
        }
        SendMessageTimeoutW(
            window,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&copy as *const CopyDataStruct as isize),
            SMTO_ABORTIFHUNG,
            5000,
            Some(&mut result),
        )
    };
    sent.0 != 0 && result == 1
}

fn configured_single_instance_id(fallback_app_id: &str) -> Option<String> {
    let dir = match std::env::var_os("NSH_APP_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|parent| parent.join("nsh")))
            .unwrap_or_default(),
    };
    let text = std::fs::read_to_string(dir.join("app.json")).ok()?;
    let json = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    if !json
        .get("singleInstance")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let id = json
        .get("id")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or(fallback_app_id);
    Some(id.to_owned())
}

/// Attempts to forward this launch to the primary instance. Returns `true` when
/// this process should exit without entering `nsh_windows_app::main()` — either
/// because the primary accepted the launch, or because the primary mutex still
/// exists and proceeding would risk corrupting its extension store.
fn forward_to_existing(mutex: &HSTRING, property: &HSTRING) -> bool {
    let payload = nsh_core::single_instance::SecondInstance::current()
        .to_json()
        .to_string()
        .into_bytes();

    for step in 0..WAIT_STEPS {
        if let Some(window) = find_instance_window(property) {
            if send_copy_data(window, &payload) {
                return true;
            }
            return mutex_exists(mutex);
        }
        if !mutex_exists(mutex) {
            return false;
        }
        if step + 1 < WAIT_STEPS {
            thread::sleep(WAIT_STEP);
        }
    }
    mutex_exists(mutex)
}

/// Acquires a dedicated startup arbitration mutex on a helper thread so
/// simultaneous cold launches serialize until NSH creates `Local\nsh-app-<id>`,
/// without ever acquiring NSH's own mutex.
///
/// The helper thread retains the launch guard until NSH creates its primary
/// mutex (or until this process exits), preventing slow startups from releasing
/// the guard prematurely while `updates::launch()` is still unpacking extensions.
fn arbitrate_cold_start(app_id: &str) -> ColdStartDecision {
    let guard_name = launch_guard_mutex_name(app_id);
    let primary_name = mutex_name(app_id);
    let (tx, rx) = mpsc::sync_channel::<ColdStartDecision>(1);

    let spawn_result = thread::Builder::new()
        .name("dangofbt-launch-guard".into())
        .spawn(move || {
            let guard_h = HSTRING::from(guard_name);
            let primary_h = HSTRING::from(primary_name);
            // SAFETY: valid NUL-terminated UTF-16 mutex name; ownership is
            // acquired, held, released, and closed strictly on this thread.
            let handle = unsafe { CreateMutexW(None, false, &guard_h) };
            let Ok(handle) = handle else {
                let decision = if mutex_exists(&primary_h) {
                    ColdStartDecision::ForwardToPrimary
                } else {
                    ColdStartDecision::AbortConcurrentLaunch
                };
                let _ = tx.send(decision);
                return;
            };

            let mut owns_mutex = false;
            for _ in 0..LAUNCH_GUARD_WAIT_SLICES {
                // SAFETY: waiting on our own valid mutex handle.
                let wait = unsafe { WaitForSingleObject(handle, LAUNCH_GUARD_WAIT_SLICE_MS) };
                if wait.0 == WAIT_OBJECT_0 || wait.0 == WAIT_ABANDONED {
                    owns_mutex = true;
                    break;
                }
                if mutex_exists(&primary_h) {
                    let _ = tx.send(ColdStartDecision::ForwardToPrimary);
                    // SAFETY: valid handle returned by `CreateMutexW`.
                    let _ = unsafe { CloseHandle(handle) };
                    return;
                }
            }

            if !owns_mutex {
                let decision = if mutex_exists(&primary_h) {
                    ColdStartDecision::ForwardToPrimary
                } else {
                    ColdStartDecision::AbortConcurrentLaunch
                };
                let _ = tx.send(decision);
                // SAFETY: valid handle returned by `CreateMutexW`.
                let _ = unsafe { CloseHandle(handle) };
                return;
            }

            if mutex_exists(&primary_h) {
                let _ = tx.send(ColdStartDecision::ForwardToPrimary);
                // SAFETY: owned by this thread (`WAIT_OBJECT_0` or `WAIT_ABANDONED`).
                let _ = unsafe { ReleaseMutex(handle) };
                // SAFETY: valid handle returned by `CreateMutexW`.
                let _ = unsafe { CloseHandle(handle) };
                return;
            }

            let _ = tx.send(ColdStartDecision::ProceedAsPrimary);
            // Hold the startup guard until NSH establishes `Local\nsh-app-<id>`
            // (or until this process exits, when the kernel releases the mutex).
            while !mutex_exists(&primary_h) {
                thread::sleep(LAUNCH_GUARD_HANDOFF_POLL);
            }
            // SAFETY: owned by this thread (`WAIT_OBJECT_0` or `WAIT_ABANDONED`).
            let _ = unsafe { ReleaseMutex(handle) };
            // SAFETY: valid handle returned by `CreateMutexW`.
            let _ = unsafe { CloseHandle(handle) };
        });

    if spawn_result.is_err() {
        return if mutex_exists(&HSTRING::from(mutex_name(app_id))) {
            ColdStartDecision::ForwardToPrimary
        } else {
            ColdStartDecision::AbortConcurrentLaunch
        };
    }
    rx.recv()
        .unwrap_or(ColdStartDecision::AbortConcurrentLaunch)
}

/// Coordinates startup before `nsh_windows_app::main()` runs `updates::launch()`:
/// - When restarting (`NSH_RESTART_AFTER`), waits for the exiting predecessor
///   first and then routes through the same single-instance arbitration.
/// - Serializes simultaneous cold starts via a dedicated launch guard mutex
///   held until NSH establishes its primary mutex.
/// - Forwards to an already-running instance and returns `true` when this
///   process should exit without running `nsh_windows_app::main()`.
pub(crate) fn try_forward(app_id: &str) -> bool {
    if std::env::args_os().any(|arg| arg == "--overlay") {
        return false;
    }
    if nsh_core::restart::wait_for_pid().is_some() {
        wait_for_restarted_predecessor();
    }
    let Some(effective_id) = configured_single_instance_id(app_id) else {
        return false;
    };
    let mutex = HSTRING::from(mutex_name(&effective_id));
    let property = HSTRING::from(property_name(&effective_id));
    for _ in 0..3 {
        if mutex_exists(&mutex) {
            if forward_to_existing(&mutex, &property) {
                return true;
            }
            // Primary disappeared during forwarding: re-enter launch-guard
            // arbitration so multiple waiting processes cannot race into
            // `updates::launch()` simultaneously.
            continue;
        }
        match arbitrate_cold_start(&effective_id) {
            ColdStartDecision::ProceedAsPrimary => return false,
            ColdStartDecision::ForwardToPrimary => {
                if forward_to_existing(&mutex, &property) {
                    return true;
                }
            }
            ColdStartDecision::AbortConcurrentLaunch => return true,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_object_names_match_nsh_platform_windows_sanitization() {
        assert_eq!(
            mutex_name("dev.dangovr.dangofbt"),
            "Local\\nsh-app-dev.dangovr.dangofbt"
        );
        assert_eq!(
            launch_guard_mutex_name("dev.dangovr.dangofbt"),
            "Local\\dangofbt-launch-guard-dev.dangovr.dangofbt"
        );
        assert_eq!(
            property_name("dev.dangovr.dangofbt"),
            "nsh.app.dev.dangovr.dangofbt"
        );
        assert_eq!(sanitize_id("com/example:app"), "com_example_app");
    }
}
