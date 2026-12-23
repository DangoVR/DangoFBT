use std::io::{self, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY, ERROR_SEM_TIMEOUT, FILETIME, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Pipes::WaitNamedPipeA;
use windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_DUP_HANDLE, PROCESS_QUERY_LIMITED_INFORMATION,
};

pub(super) fn vrserver_pid() -> Option<u32> {
    // SAFETY: TH32CS_SNAPPROCESS takes no target process or pointers.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return None;
    }
    // SAFETY: The snapshot is newly owned; PROCESSENTRY32W contains only integers.
    let (_snapshot, mut entry) = unsafe {
        (
            OwnedHandle::from_raw_handle(raw as _),
            std::mem::zeroed::<PROCESSENTRY32W>(),
        )
    };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    // SAFETY: The snapshot stays open and entry has the required size.
    let mut ok = unsafe { Process32FirstW(raw, &raw mut entry) };
    while ok != 0 {
        let name = b"vrserver.exe\0";
        if name
            .iter()
            .zip(entry.szExeFile.iter())
            .all(|(&a, &b)| b == u16::from(a) || b == u16::from(a.to_ascii_uppercase()))
        {
            return Some(entry.th32ProcessID);
        }
        // SAFETY: The same initialized entry and live snapshot are reused for each row.
        ok = unsafe { Process32NextW(raw, &raw mut entry) };
    }
    None
}

fn open_server(pid: u32) -> io::Result<OwnedHandle> {
    // vrclient asks for both rights after connecting. Failing then can close SteamVR's listener.
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_DUP_HANDLE;
    // SAFETY: OpenProcess takes scalar inputs and returns a new non-inheritable handle or NULL.
    let handle = unsafe { OpenProcess(rights, 0, pid) };
    if handle == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The non-null handle is uniquely owned by this call.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle as _) })
}

/// Check the calling process's OpenVR access without connecting to SteamVR.
pub fn check_openvr_access(pid: u32) -> io::Result<()> {
    open_server(pid).map(drop)
}

fn server_age(server: &OwnedHandle) -> io::Result<Duration> {
    let mut times = [FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    }; 4];
    let [created, exit, kernel, user] = &mut times;
    // SAFETY: All outputs are distinct writable FILETIMEs and the process handle is live.
    if unsafe { GetProcessTimes(server.as_raw_handle() as _, created, exit, kernel, user) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The exit timestamp is no longer needed and can hold the current time.
    unsafe { GetSystemTimeAsFileTime(exit) };
    let ticks = |t: &FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    Ok(Duration::from_micros(
        ticks(exit).saturating_sub(ticks(created)) / 10,
    ))
}

fn pipe_ready(name: &std::ffi::CStr) -> io::Result<bool> {
    // SAFETY: The name is NUL-terminated. WaitNamedPipe never opens a connection; 0 would block.
    if unsafe { WaitNamedPipeA(name.as_ptr().cast(), 1) } != 0 {
        return Ok(true);
    }
    let err = io::Error::last_os_error();
    match err.raw_os_error().map(|code| code as u32) {
        Some(ERROR_FILE_NOT_FOUND | ERROR_PIPE_BUSY | ERROR_SEM_TIMEOUT) => Ok(false),
        _ => Err(err),
    }
}

static INITIALIZING: AtomicU32 = AtomicU32::new(0);

/// Held until the shortcut worker connects or the overlay reports its first frame.
#[derive(Debug)]
pub struct OpenVrStartup(u32);

impl OpenVrStartup {
    fn reserve(pid: u32) -> Option<Self> {
        INITIALIZING
            .try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active != pid).then_some(pid)
            })
            .ok()
            .map(|_| Self(pid))
    }
}

impl Drop for OpenVrStartup {
    fn drop(&mut self) {
        // A blocked worker from an old session can finish after its replacement starts.
        let _ = INITIALIZING.compare_exchange(self.0, 0, Ordering::Release, Ordering::Relaxed);
    }
}

/// Returns `None` while SteamVR or another DangoFBT client is starting up.
pub fn try_openvr_start(pid: u32) -> io::Result<Option<OpenVrStartup>> {
    let server = open_server(pid)?;
    if server_age(&server)? < Duration::from_secs(3)
        || !pipe_ready(c"\\\\.\\pipe\\SteamVR_Namespace")?
    {
        return Ok(None);
    }
    let mut name = [0; 64];
    write!(&mut name[..], r"\\.\pipe\VR_CompositorPipe_{pid}")?;
    if !pipe_ready(std::ffi::CStr::from_bytes_until_nul(&name).unwrap())? {
        return Ok(None);
    }
    Ok(OpenVrStartup::reserve(pid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_clients_serialize_initialization_but_not_across_steamvr_restarts() {
        let guide = OpenVrStartup::reserve(100).unwrap();
        assert!(OpenVrStartup::reserve(100).is_none());
        drop(guide);
        let shortcuts = OpenVrStartup::reserve(100).unwrap();
        let dashboard = OpenVrStartup::reserve(101).unwrap();
        drop(shortcuts);
        assert!(OpenVrStartup::reserve(101).is_none());
        drop(dashboard);
        assert!(OpenVrStartup::reserve(101).is_some());
    }

    #[test]
    fn access_alone_is_not_a_running_compositor() {
        let pid = std::process::id();
        check_openvr_access(pid).unwrap();
        assert!(try_openvr_start(pid).unwrap().is_none());
        assert_eq!(check_openvr_access(0).unwrap_err().raw_os_error(), Some(87));
    }
}
