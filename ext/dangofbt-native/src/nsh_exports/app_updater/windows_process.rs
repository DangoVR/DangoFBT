//! Windows process launch helpers that set `bInheritHandles = FALSE`.
//!
//! Rust's `std::process::Command` passes `bInheritHandles = TRUE` on Windows whenever stdio
//! handles are configured (including `Stdio::null()`). Spawning updater handoff processes with
//! `bInheritHandles = FALSE` guarantees zero sockets or other parent handles leak across app
//! updates.

#[cfg(any(target_os = "windows", test))]
const SHORT_PATH_LIMIT: usize = 248;

#[cfg(any(target_os = "windows", test))]
pub(super) fn strip_short_verbatim_utf16(units: &[u16]) -> Vec<u16> {
    const PREFIX_LOCAL: [u16; 4] = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];
    const PREFIX_UNC_LEN: usize = 8;

    if units.len() > PREFIX_UNC_LEN
        && units[..4] == PREFIX_LOCAL
        && matches!(units[4], 0x55 | 0x75)
        && matches!(units[5], 0x4E | 0x6E)
        && matches!(units[6], 0x43 | 0x63)
        && units[7] == b'\\' as u16
    {
        let rest = &units[PREFIX_UNC_LEN..];
        if rest.len() + 2 < SHORT_PATH_LIMIT {
            let mut out = Vec::with_capacity(rest.len() + 2);
            out.push(b'\\' as u16);
            out.push(b'\\' as u16);
            out.extend_from_slice(rest);
            return out;
        }
        return units.to_vec();
    }

    if units.len() > 5
        && units[..4] == PREFIX_LOCAL
        && units[5] == b':' as u16
        && units.len() - 4 < SHORT_PATH_LIMIT
    {
        return units[4..].to_vec();
    }

    units.to_vec()
}

#[cfg(any(target_os = "windows", test))]
pub(super) fn append_windows_arg_utf16(out: &mut Vec<u16>, arg: &[u16]) -> Result<(), String> {
    if arg.contains(&0) {
        return Err("command argument contains embedded NUL".into());
    }
    let needs_quotes = arg.is_empty()
        || arg
            .iter()
            .any(|&u| u == b' ' as u16 || u == b'\t' as u16 || u == b'"' as u16);
    if !needs_quotes {
        out.extend_from_slice(arg);
        return Ok(());
    }
    out.push(b'"' as u16);
    let mut backslashes = 0usize;
    for &unit in arg {
        if unit == b'\\' as u16 {
            backslashes += 1;
        } else if unit == b'"' as u16 {
            for _ in 0..(backslashes * 2 + 1) {
                out.push(b'\\' as u16);
            }
            backslashes = 0;
            out.push(b'"' as u16);
        } else {
            for _ in 0..backslashes {
                out.push(b'\\' as u16);
            }
            backslashes = 0;
            out.push(unit);
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push(b'\\' as u16);
    }
    out.push(b'"' as u16);
    Ok(())
}

#[cfg(any(target_os = "windows", test))]
pub(super) fn build_windows_command_line_utf16(
    exe: &[u16],
    args: &[&[u16]],
) -> Result<Vec<u16>, String> {
    if exe.is_empty() || exe.contains(&0) || exe.contains(&(b'"' as u16)) {
        return Err("executable path is empty or contains invalid characters".into());
    }
    let clean_exe = strip_short_verbatim_utf16(exe);
    let mut cmd = Vec::with_capacity(clean_exe.len() + 3 + args.len() * 16);
    // `CommandLineToArgvW` treats quoted `argv[0]` literally up to the closing `"`.
    cmd.push(b'"' as u16);
    cmd.extend_from_slice(&clean_exe);
    cmd.push(b'"' as u16);
    for arg in args {
        cmd.push(b' ' as u16);
        append_windows_arg_utf16(&mut cmd, arg)?;
    }
    cmd.push(0);
    Ok(cmd)
}

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt as _;
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{
        CREATE_NO_WINDOW, CreateProcessW, GetExitCodeProcess, INFINITE, PROCESS_CREATION_FLAGS,
        PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
    };
    use windows::core::{PCWSTR, PWSTR};

    use super::{build_windows_command_line_utf16, strip_short_verbatim_utf16};

    struct HandleGuard(HANDLE);

    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: `self.0` is an owned live Win32 handle from `CreateProcessW`.
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    fn encode_wide_path(path: &Path, label: &str) -> Result<Vec<u16>, String> {
        let raw: Vec<u16> = path.as_os_str().encode_wide().collect();
        if raw.is_empty() || raw.contains(&0) {
            return Err(format!("{label} is empty or contains embedded NUL"));
        }
        let mut clean = strip_short_verbatim_utf16(&raw);
        clean.push(0);
        Ok(clean)
    }

    fn spawn_process_no_inherit(
        exe: &Path,
        args: &[&OsStr],
        working_dir: &Path,
        no_window: bool,
    ) -> Result<HandleGuard, String> {
        let exe_wide = encode_wide_path(exe, "executable path")?;
        let cwd_wide = encode_wide_path(working_dir, "working directory")?;
        let encoded_args: Vec<Vec<u16>> =
            args.iter().map(|arg| arg.encode_wide().collect()).collect();
        let arg_slices: Vec<&[u16]> = encoded_args.iter().map(Vec::as_slice).collect();
        let mut cmd_line =
            build_windows_command_line_utf16(&exe_wide[..exe_wide.len() - 1], &arg_slices)?;

        let startup = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut proc_info = PROCESS_INFORMATION::default();
        let creation_flags = if no_window {
            CREATE_NO_WINDOW
        } else {
            PROCESS_CREATION_FLAGS(0)
        };

        // SAFETY: `exe_wide`, `cwd_wide`, and `cmd_line` are live NUL-terminated UTF-16 buffers,
        // `cmd_line` is mutable as required by `CreateProcessW`, and `bInheritHandles` is `false`
        // so zero handles from the current process are inherited by the child.
        unsafe {
            CreateProcessW(
                PCWSTR(exe_wide.as_ptr()),
                Some(PWSTR(cmd_line.as_mut_ptr())),
                None,
                None,
                false,
                creation_flags,
                None,
                PCWSTR(cwd_wide.as_ptr()),
                &startup,
                &mut proc_info,
            )
        }
        .map_err(|err| err.to_string())?;

        let _thread = HandleGuard(proc_info.hThread);
        Ok(HandleGuard(proc_info.hProcess))
    }

    pub(in super::super) fn spawn_detached_no_inherit(
        exe: &Path,
        args: &[&OsStr],
        working_dir: &Path,
        no_window: bool,
    ) -> Result<(), String> {
        let _process = spawn_process_no_inherit(exe, args, working_dir, no_window)?;
        Ok(())
    }

    #[allow(
        dead_code,
        reason = "used by dangofbt-updater-helper; shared module also compiled into dangofbt-native"
    )]
    pub(in super::super) fn run_and_wait_no_inherit(
        exe: &Path,
        args: &[&OsStr],
        working_dir: &Path,
    ) -> Result<i32, String> {
        let process = spawn_process_no_inherit(exe, args, working_dir, false)?;
        // SAFETY: `process.0` is a live process handle owned by `process`.
        let wait = unsafe { WaitForSingleObject(process.0, INFINITE) };
        if wait != WAIT_OBJECT_0 {
            return Err(format!(
                "waiting for child process failed (code {}): {}",
                wait.0,
                std::io::Error::last_os_error()
            ));
        }
        let mut exit_code = 0u32;
        // SAFETY: `process.0` is a live terminated process handle and `exit_code` is writable.
        unsafe { GetExitCodeProcess(process.0, &mut exit_code) }
            .map_err(|err| format!("could not read child exit code: {err}"))?;
        Ok(exit_code as i32)
    }
}

#[cfg(target_os = "windows")]
#[allow(
    unused_imports,
    reason = "each crate using this shared module calls a subset of the spawn helpers"
)]
pub(super) use win32::{run_and_wait_no_inherit, spawn_detached_no_inherit};

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    fn from_utf16_nul(units: &[u16]) -> String {
        assert_eq!(units.last(), Some(&0));
        String::from_utf16(&units[..units.len() - 1]).unwrap()
    }

    #[test]
    fn windows_command_line_quoting_handles_spaces_quotes_and_trailing_backslashes() {
        let exe = utf16(r"\\?\C:\Program Files\DangoFBT\dangofbt-updater-helper.exe");
        let a1 = utf16("--spec");
        let a2 = utf16(r"C:\Users\A B\handoff dir\");
        let a3 = utf16(r#"a\"b"#);
        let a4 = utf16("");
        let a5 = utf16("/APPUPDATE=1");

        let cmd = build_windows_command_line_utf16(&exe, &[&a1, &a2, &a3, &a4, &a5]).unwrap();
        assert_eq!(
            from_utf16_nul(&cmd),
            r#""C:\Program Files\DangoFBT\dangofbt-updater-helper.exe" --spec "C:\Users\A B\handoff dir\\" "a\\\"b" "" /APPUPDATE=1"#
        );
    }

    #[test]
    fn strip_short_verbatim_preserves_long_paths_and_converts_unc() {
        assert_eq!(
            String::from_utf16(&strip_short_verbatim_utf16(&utf16(
                r"\\?\UNC\server\share\dir"
            )))
            .unwrap(),
            r"\\server\share\dir"
        );
        let long = format!(r"\\?\C:\{}", "a".repeat(260));
        assert_eq!(
            String::from_utf16(&strip_short_verbatim_utf16(&utf16(&long))).unwrap(),
            long
        );
    }

    #[test]
    fn windows_command_line_rejects_embedded_nul_and_exe_quote() {
        assert!(build_windows_command_line_utf16(&utf16("bad\"exe"), &[]).is_err());
        assert!(build_windows_command_line_utf16(&utf16("ok.exe"), &[&[b'a' as u16, 0]]).is_err());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn child_hold_for_no_inherit_spawn_test() {
        let Ok(parent_pid) = std::env::var("DANGOFBT_NOINH_PARENT_PID") else {
            return;
        };
        if parent_pid == std::process::id().to_string() {
            return;
        }
        let Ok(ready_path) = std::env::var("DANGOFBT_NOINH_READY") else {
            return;
        };
        let stop_path = std::env::var("DANGOFBT_NOINH_STOP").unwrap();
        std::fs::write(&ready_path, b"ready").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !std::path::Path::new(&stop_path).exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            std::path::Path::new(&stop_path).exists(),
            "child timed out waiting for parent stop signal"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn spawn_no_inherit_blocks_explicitly_inheritable_handles() {
        use std::ffi::OsStr;
        use std::io::Read as _;
        use std::net::{TcpListener, TcpStream};
        use std::os::windows::io::AsRawSocket as _;
        use std::path::PathBuf;
        use std::sync::Mutex;
        use std::time::{Duration, Instant};

        use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};

        struct TempDir(PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        struct EnvGuard;
        impl Drop for EnvGuard {
            fn drop(&mut self) {
                // SAFETY: called while holding `ENV_LOCK` during scoped test cleanup.
                unsafe {
                    std::env::remove_var("DANGOFBT_NOINH_PARENT_PID");
                    std::env::remove_var("DANGOFBT_NOINH_READY");
                    std::env::remove_var("DANGOFBT_NOINH_STOP");
                }
            }
        }

        struct ChildJoinGuard {
            stop_path: PathBuf,
            handle: Option<std::thread::JoinHandle<Result<i32, String>>>,
        }
        impl Drop for ChildJoinGuard {
            fn drop(&mut self) {
                let _ = std::fs::write(&self.stop_path, b"stop");
                if let Some(handle) = self.handle.take() {
                    let _ = handle.join();
                }
            }
        }

        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _env_guard = ENV_LOCK.lock().unwrap();

        let dir = std::env::temp_dir().join(format!(
            "dangofbt-noinh-proc-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = TempDir(dir);
        let ready_path = dir.0.join("ready.txt");
        let stop_path = dir.0.join("stop.txt");

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(addr).unwrap();
        let (server, _) = listener.accept().unwrap();

        // Force the server socket handle inheritable to prove `bInheritHandles = false` blocks it.
        // SAFETY: `server` owns a live socket handle for the duration of this call.
        unsafe {
            SetHandleInformation(
                HANDLE(server.as_raw_socket() as *mut core::ffi::c_void),
                HANDLE_FLAG_INHERIT.0,
                HANDLE_FLAG_INHERIT,
            )
        }
        .expect("mark test socket inheritable");

        let exe = std::fs::canonicalize(std::env::current_exe().unwrap()).unwrap();
        let canon_dir = std::fs::canonicalize(&dir.0).unwrap();

        // SAFETY: serialized by `ENV_LOCK` and cleaned up on unwind by `_env_cleanup`.
        unsafe {
            std::env::set_var("DANGOFBT_NOINH_PARENT_PID", std::process::id().to_string());
            std::env::set_var("DANGOFBT_NOINH_READY", &ready_path);
            std::env::set_var("DANGOFBT_NOINH_STOP", &stop_path);
        }
        let _env_cleanup = EnvGuard;

        let mod_path = module_path!().split_once("::").map_or("", |(_, rest)| rest);
        let test_name = format!("{mod_path}::child_hold_for_no_inherit_spawn_test");
        let worker_exe = exe.clone();
        let worker_dir = canon_dir.clone();
        let mut child_guard = ChildJoinGuard {
            stop_path: stop_path.clone(),
            handle: Some(std::thread::spawn(move || {
                run_and_wait_no_inherit(
                    &worker_exe,
                    &[OsStr::new("--exact"), OsStr::new(&test_name)],
                    &worker_dir,
                )
            })),
        };

        let deadline = Instant::now() + Duration::from_secs(5);
        while !ready_path.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(ready_path.exists(), "child process did not signal ready");

        drop(server);
        drop(listener);

        client
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let mut buf = [0u8; 8];
        let n = client
            .read(&mut buf)
            .expect("client must see EOF immediately when child did not inherit socket");
        assert_eq!(n, 0, "expected immediate EOF");

        std::fs::write(&stop_path, b"stop").unwrap();
        let exit_code = child_guard
            .handle
            .take()
            .unwrap()
            .join()
            .unwrap()
            .expect("wait for child");
        assert_eq!(exit_code, 0);
    }
}
