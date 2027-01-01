use std::net::{Ipv4Addr, Ipv6Addr, SocketAddrV4};
use std::{ptr, slice};

use windows::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessBasicInformation, ProcessCommandLineInformation,
};
use windows::Win32::Foundation::{
    ERROR_INSUFFICIENT_BUFFER, FILETIME, HANDLE, HLOCAL, HWND, LPARAM, UNICODE_STRING,
    WAIT_OBJECT_0, WAIT_TIMEOUT, WPARAM,
};
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedUdpTable, MIB_UDP6ROW_OWNER_PID, MIB_UDPROW_OWNER_PID, UDP_TABLE_OWNER_PID,
};
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_BASIC_INFORMATION,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::CommandLineToArgvW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, Owned, PCWSTR, PWSTR};

pub(super) fn find_owner(endpoint: SocketAddrV4) -> Option<u32> {
    let pid = udp_owner(endpoint)?;
    let process = open(pid, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    is_server(*process).then_some(pid)
}

pub(super) fn close_owner(endpoint: SocketAddrV4, pid: u32) -> Result<(), String> {
    if udp_owner(endpoint) != Some(pid) {
        return Ok(());
    }
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE;
    let process = match open(pid, rights) {
        Ok(process) => process,
        Err(_) if udp_owner(endpoint) != Some(pid) => return Ok(()),
        Err(err) => return Err(err.to_string()),
    };
    if !is_server(*process) || udp_owner(endpoint) != Some(pid) {
        return Ok(());
    }
    if request_desktop_exit(*process).is_some()
        && (exited(*process, 2000)? || !is_server(*process) || udp_owner(endpoint) != Some(pid))
    {
        return Ok(());
    }
    // SAFETY: The same owned handle identifies the verified server throughout shutdown.
    if let Err(err) = unsafe { TerminateProcess(*process, 0) }
        && !exited(*process, 0)?
    {
        return Err(err.to_string());
    }
    if exited(*process, 2000)? {
        Ok(())
    } else {
        Err("Timed out waiting for SlimeVR Server to exit".into())
    }
}

fn exited(process: HANDLE, millis: u32) -> Result<bool, String> {
    // SAFETY: The caller keeps the process handle open with SYNCHRONIZE access.
    match unsafe { WaitForSingleObject(process, millis) } {
        WAIT_OBJECT_0 => Ok(true),
        WAIT_TIMEOUT => Ok(false),
        _ => Err(std::io::Error::last_os_error().to_string()),
    }
}

fn udp_owner(endpoint: SocketAddrV4) -> Option<u32> {
    let mut table = vec![0u32; 1024];
    for family in [AF_INET, AF_INET6] {
        for attempt in 0..3 {
            let mut bytes = size_of_val(table.as_slice()) as u32;
            // SAFETY: Both OWNER_PID tables are DWORD-aligned; bytes is the writable capacity.
            let status = unsafe {
                GetExtendedUdpTable(
                    Some(table.as_mut_ptr().cast()),
                    &mut bytes,
                    false,
                    family.0.into(),
                    UDP_TABLE_OWNER_PID,
                    0,
                )
            };
            if status == 0 {
                break;
            }
            if status != ERROR_INSUFFICIENT_BUFFER.0 || attempt == 2 {
                return None;
            }
            table.resize((bytes as usize).div_ceil(4), 0);
        }
        let count = table[0] as usize;
        let rows = table[1..].as_ptr();
        let matches = |addr: Ipv4Addr, port: u32| {
            u16::from_be(port as u16) == endpoint.port()
                && (addr.is_unspecified()
                    || endpoint.ip().is_unspecified()
                    || addr == *endpoint.ip())
        };
        if family == AF_INET {
            // SAFETY: The successful IPv4 query wrote count rows after the DWORD count.
            let rows = unsafe { slice::from_raw_parts(rows.cast::<MIB_UDPROW_OWNER_PID>(), count) };
            if let Some(row) = rows.iter().find(|row| {
                matches(
                    Ipv4Addr::from(row.dwLocalAddr.to_ne_bytes()),
                    row.dwLocalPort,
                )
            }) {
                return Some(row.dwOwningPid);
            }
        } else {
            // SAFETY: The successful IPv6 query wrote count rows after the DWORD count.
            let rows =
                unsafe { slice::from_raw_parts(rows.cast::<MIB_UDP6ROW_OWNER_PID>(), count) };
            for row in rows {
                if let Some(addr) = dual_stack_addr(row.ucLocalAddr)
                    && matches(addr, row.dwLocalPort)
                {
                    return Some(row.dwOwningPid);
                }
            }
        }
    }
    None
}

fn dual_stack_addr(bytes: [u8; 16]) -> Option<Ipv4Addr> {
    match Ipv6Addr::from(bytes) {
        Ipv6Addr::UNSPECIFIED => Some(Ipv4Addr::UNSPECIFIED),
        addr => addr.to_ipv4_mapped(),
    }
}

fn open(pid: u32, rights: PROCESS_ACCESS_RIGHTS) -> windows::core::Result<Owned<HANDLE>> {
    // SAFETY: OpenProcess returns a new handle, transferred directly to Owned.
    unsafe { Ok(Owned::new(OpenProcess(rights, false, pid)?)) }
}

fn image(process: HANDLE) -> Option<String> {
    let mut name = vec![0u16; 32768];
    let mut len = name.len() as u32;
    // SAFETY: len is the writable UTF-16 capacity of name.
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut len,
        )
    }
    .ok()?;
    String::from_utf16(&name[..len as usize]).ok()
}

fn is_server(process: HANDLE) -> bool {
    let Some(image) = image(process) else {
        return false;
    };
    if super::is_server_command(&image, std::iter::empty::<&str>()) {
        return true;
    }
    let mut bytes = 0;
    // SAFETY: A null, zero-length output requests the size of the UNICODE_STRING and text.
    let _ = unsafe {
        NtQueryInformationProcess(
            process,
            ProcessCommandLineInformation,
            ptr::null_mut(),
            0,
            &mut bytes,
        )
    };
    if (bytes as usize) < size_of::<UNICODE_STRING>() {
        return false;
    }
    let mut buffer = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>()) + 1];
    // SAFETY: The buffer is pointer-aligned and includes a spare zero word for termination.
    let status = unsafe {
        NtQueryInformationProcess(
            process,
            ProcessCommandLineInformation,
            buffer.as_mut_ptr().cast(),
            bytes,
            ptr::null_mut(),
        )
    };
    if status.is_err() {
        return false;
    }
    // SAFETY: On success the header points to Length bytes of UTF-16 inside buffer.
    let line = unsafe { &*buffer.as_ptr().cast::<UNICODE_STRING>() };
    if line.Length == 0 {
        return false;
    }
    // SAFETY: The extra zero word covers the terminator even if NT copied only Length bytes.
    let command = unsafe { slice::from_raw_parts(line.Buffer.0, line.Length as usize / 2 + 1) };
    matches_command(&image, command)
}

fn matches_command(image: &str, command: &[u16]) -> bool {
    if command.last() != Some(&0) {
        return false;
    }
    let mut count = 0;
    // SAFETY: command ends in NUL and count is writable.
    let argv = unsafe { CommandLineToArgvW(PCWSTR(command.as_ptr()), &mut count) };
    if argv.is_null() {
        return false;
    }
    // SAFETY: CommandLineToArgvW returns one LocalFree allocation holding count strings.
    let _allocation = unsafe { Owned::new(HLOCAL(argv.cast())) };
    // SAFETY: All argument pointers remain valid until _allocation drops.
    let args = unsafe { slice::from_raw_parts(argv, count as usize) };
    let args = args.iter().skip(1).map(|arg| {
        // SAFETY: Each argv entry points to a NUL-terminated UTF-16 string.
        unsafe { String::from_utf16_lossy(arg.as_wide()) }
    });
    super::is_server_command(image, args)
}

fn request_desktop_exit(server: HANDLE) -> Option<()> {
    let mut info = PROCESS_BASIC_INFORMATION::default();
    // SAFETY: info has the exact layout and size required for ProcessBasicInformation.
    unsafe {
        NtQueryInformationProcess(
            server,
            ProcessBasicInformation,
            ptr::from_mut(&mut info).cast(),
            size_of_val(&info) as u32,
            ptr::null_mut(),
        )
    }
    .ok()
    .ok()?;
    let pid = info.InheritedFromUniqueProcessId as u32;
    let parent = open(pid, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    let path = image(*parent)?;
    if !path
        .rsplit('\\')
        .next()?
        .eq_ignore_ascii_case("slimevr.exe")
        || creation_time(*parent)? > creation_time(server)?
    {
        return None;
    }
    // SAFETY: The callback receives only the verified parent's PID, not a borrowed pointer.
    let _ = unsafe { EnumWindows(Some(close_window), LPARAM(pid as isize)) };
    Some(())
}

fn creation_time(process: HANDLE) -> Option<(u32, u32)> {
    let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: All four FILETIME outputs are distinct and writable.
    unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) }.ok()?;
    Some((created.dwHighDateTime, created.dwLowDateTime))
}

extern "system" fn close_window(hwnd: HWND, parent: LPARAM) -> BOOL {
    let mut pid = 0;
    // SAFETY: EnumWindows supplied hwnd and pid is writable.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == parent.0 as u32 {
        let mut class = [0u16; 64];
        // SAFETY: GetClassNameW receives the writable slice's capacity.
        let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
        if class[..len]
            .iter()
            .copied()
            .eq("Chrome_WidgetWin_1".encode_utf16())
        {
            // SAFETY: WM_CLOSE carries no pointers and targets the verified Electron window.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
    }
    BOOL(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_dual_stack_addresses_exclude_ipv6_only_loopback() {
        let local = Ipv4Addr::LOCALHOST;
        assert_eq!(dual_stack_addr([0; 16]), Some(Ipv4Addr::UNSPECIFIED));
        assert_eq!(
            dual_stack_addr(local.to_ipv6_mapped().octets()),
            Some(local)
        );
        assert_eq!(dual_stack_addr(Ipv6Addr::LOCALHOST.octets()), None);
    }

    #[test]
    fn quoted_java_paths_do_not_turn_application_arguments_into_the_jar() {
        let matches = |line: &str| {
            let command: Vec<_> = line.encode_utf16().chain([0]).collect();
            matches_command("java.exe", &command)
        };
        assert!(matches(
            r#""C:\Program Files\java.exe" -Xmx128M -jar "C:\VR Apps\slimevr.jar" run"#
        ));
        assert!(!matches(
            r#"java.exe -jar other.jar "-jar C:\VR Apps\slimevr.jar""#
        ));
    }
}
