//! Out-of-directory Windows Inno Setup handoff helper for DangoFBT.
//!
//! Spawned detached from a private staging copy outside the installation directory so
//! Inno Setup can replace application files cleanly once the running app exits.

#[cfg(any(target_os = "android", target_os = "ios"))]
fn main() {}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn main() -> std::process::ExitCode {
    desktop::run_cli()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[path = "../nsh_exports/app_updater/windows_process.rs"]
mod windows_process;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop {
    use std::ffi::OsString;
    use std::fs::{self, File};
    use std::io::{Read as _, Write as _};
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;
    #[cfg(not(target_os = "windows"))]
    use std::process::{Command, Stdio};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use serde::{Deserialize, Serialize};
    use sha2::{Digest as _, Sha256};

    const PARENT_WAIT_TIMEOUT: Duration = Duration::from_secs(60);
    const HASH_CHUNK_BYTES: usize = 64 * 1024;
    const RESTART_REQUIRED_EXIT_CODE: i32 = 3010;

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct HandoffSpec {
        parent_pid: u32,
        install_dir: PathBuf,
        app_id: String,
        target_version: String,
        staged_setup_path: PathBuf,
        expected_sha256: String,
        expected_size: u64,
        log_path: PathBuf,
    }

    fn inno_silent_update_args() -> [&'static str; 8] {
        [
            "/APPUPDATE=1",
            "/SP-",
            "/SILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/NOCLOSEAPPLICATIONS",
            "/NORESTARTAPPLICATIONS",
            "/RESTARTEXITCODE=3010",
        ]
    }

    trait HelperEnv {
        fn wait_for_parent(&self, pid: u32, timeout: Duration) -> Result<(), String>;
        fn query_inno_app_path(&self, app_id: &str) -> Option<String>;
        fn run_setup(
            &self,
            setup_exe: &Path,
            args: &[&str],
            working_dir: &Path,
        ) -> Result<Option<i32>, String>;
        fn launch_app(&self, app_exe: &Path, working_dir: &Path) -> Result<(), String>;
        fn now_utc_iso(&self) -> String;
    }

    #[derive(Debug, Default)]
    struct SystemHelperEnv;

    impl HelperEnv for SystemHelperEnv {
        fn wait_for_parent(&self, pid: u32, timeout: Duration) -> Result<(), String> {
            wait_for_parent_process(pid, timeout)
        }

        fn query_inno_app_path(&self, app_id: &str) -> Option<String> {
            query_hkcu_inno_app_path(app_id)
        }

        fn run_setup(
            &self,
            setup_exe: &Path,
            args: &[&str],
            working_dir: &Path,
        ) -> Result<Option<i32>, String> {
            #[cfg(target_os = "windows")]
            {
                use std::ffi::OsStr;

                let os_args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
                crate::windows_process::run_and_wait_no_inherit(setup_exe, &os_args, working_dir)
                    .map(Some)
                    .map_err(|err| format!("failed to execute {}: {err}", setup_exe.display()))
            }
            #[cfg(not(target_os = "windows"))]
            {
                let status = Command::new(setup_exe)
                    .args(args)
                    .current_dir(working_dir)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|err| format!("failed to execute {}: {err}", setup_exe.display()))?;
                Ok(status.code())
            }
        }

        fn launch_app(&self, app_exe: &Path, working_dir: &Path) -> Result<(), String> {
            #[cfg(target_os = "windows")]
            {
                crate::windows_process::spawn_detached_no_inherit(app_exe, &[], working_dir, false)
                    .map_err(|err| format!("failed to launch {}: {err}", app_exe.display()))
            }
            #[cfg(not(target_os = "windows"))]
            {
                Command::new(app_exe)
                    .current_dir(working_dir)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|err| format!("failed to launch {}: {err}", app_exe.display()))?;
                Ok(())
            }
        }

        fn now_utc_iso(&self) -> String {
            format_utc_iso_secs(SystemTime::now())
        }
    }

    fn format_utc_iso_secs(now: SystemTime) -> String {
        let secs = now
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs());
        let days = (secs / 86_400) as i64;
        let rem = secs % 86_400;
        let hour = rem / 3600;
        let minute = (rem % 3600) / 60;
        let second = rem % 60;
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + i64::from(month <= 2);
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
    }

    #[cfg(target_os = "windows")]
    fn wait_for_parent_process(pid: u32, timeout: Duration) -> Result<(), String> {
        use windows::Win32::Foundation::{
            CloseHandle, ERROR_INVALID_PARAMETER, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
        };
        use windows::Win32::System::Threading::{
            OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
        };
        use windows::core::HRESULT;

        struct HandleGuard(HANDLE);
        impl Drop for HandleGuard {
            fn drop(&mut self) {
                // SAFETY: `self.0` is a valid process handle returned by `OpenProcess`.
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }

        if pid == 0 {
            return Ok(());
        }
        // SAFETY: `OpenProcess` with `PROCESS_SYNCHRONIZE` requests wait-only access to `pid`.
        let handle = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
            Ok(handle) => handle,
            Err(err) if err.code() == HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) => {
                return Ok(());
            }
            Err(err) => {
                return Err(format!("could not observe parent process {pid}: {err}"));
            }
        };
        let _guard = HandleGuard(handle);
        let timeout_ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX - 1);
        // SAFETY: `handle` is live for the duration of `_guard`.
        let wait = unsafe { WaitForSingleObject(handle, timeout_ms) };
        if wait == WAIT_OBJECT_0 {
            Ok(())
        } else if wait == WAIT_TIMEOUT {
            Err(format!(
                "parent process {pid} did not exit within {}s",
                timeout.as_secs()
            ))
        } else {
            Err(format!(
                "waiting for parent process {pid} failed (code {})",
                wait.0
            ))
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn wait_for_parent_process(_pid: u32, _timeout: Duration) -> Result<(), String> {
        Err("Windows Setup handoff helper can only run on Windows".into())
    }

    #[cfg(target_os = "windows")]
    fn query_hkcu_inno_app_path(app_id: &str) -> Option<String> {
        use windows::Win32::Foundation::ERROR_SUCCESS;
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
        use windows::core::{HSTRING, w};

        let subkey = HSTRING::from(format!(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{app_id}_is1"
        ));
        let mut byte_len: u32 = 0;
        // SAFETY: queries required byte length for a REG_SZ value under HKCU without writing data.
        let size_status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &subkey,
                w!("Inno Setup: App Path"),
                RRF_RT_REG_SZ,
                None,
                None,
                Some(&mut byte_len),
            )
        };
        if size_status != ERROR_SUCCESS || byte_len == 0 {
            return None;
        }
        let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
        let mut out_len = (buf.len() * 2) as u32;
        // SAFETY: `buf` is aligned for UTF-16 and `out_len` bounds its writable byte capacity.
        let read_status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &subkey,
                w!("Inno Setup: App Path"),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut out_len),
            )
        };
        if read_status != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&unit| unit == 0).unwrap_or(buf.len());
        let value = String::from_utf16_lossy(&buf[..end]).trim().to_owned();
        (!value.is_empty()).then_some(value)
    }

    #[cfg(not(target_os = "windows"))]
    fn query_hkcu_inno_app_path(_app_id: &str) -> Option<String> {
        None
    }

    fn normalize_windows_path(raw: &str) -> String {
        let trimmed = raw.trim();
        let stripped = if let Some(unc) = trimmed
            .strip_prefix(r"\\?\UNC\")
            .or_else(|| trimmed.strip_prefix(r"\\?\unc\"))
        {
            format!(r"\\{unc}")
        } else if let Some(rest) = trimmed.strip_prefix(r"\\?\") {
            rest.to_owned()
        } else {
            trimmed.to_owned()
        };
        let mut normalized = stripped.replace('/', r"\");
        while normalized.len() > 1 && normalized.ends_with('\\') {
            let bytes = normalized.as_bytes();
            if normalized.len() == 3 && bytes[1] == b':' {
                break;
            }
            normalized.pop();
        }
        normalized
    }

    fn windows_paths_equal(a: &str, b: &str) -> bool {
        let left = normalize_windows_path(a);
        let right = normalize_windows_path(b);
        !left.is_empty() && left.eq_ignore_ascii_case(&right)
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    fn verify_file_sha256_and_size(
        path: &Path,
        expected_sha256: &str,
        expected_size: u64,
    ) -> Result<(), String> {
        let expected_lower = expected_sha256.trim().to_ascii_lowercase();
        if expected_lower.len() != 64
            || !expected_lower.bytes().all(|byte| byte.is_ascii_hexdigit())
            || expected_size == 0
        {
            return Err("handoff spec has invalid expected SHA-256 or size".into());
        }
        let mut file = File::open(path)
            .map_err(|err| format!("could not open staged installer {}: {err}", path.display()))?;
        let mut hasher = Sha256::new();
        let mut total = 0u64;
        let mut buf = [0u8; HASH_CHUNK_BYTES];
        loop {
            let read = file
                .read(&mut buf)
                .map_err(|err| format!("could not read {}: {err}", path.display()))?;
            if read == 0 {
                break;
            }
            total = total.saturating_add(read as u64);
            if total > expected_size {
                return Err(format!(
                    "staged installer size exceeds expected {expected_size} bytes"
                ));
            }
            hasher.update(&buf[..read]);
        }
        if total != expected_size {
            return Err(format!(
                "staged installer size {total} bytes does not match expected {expected_size} bytes"
            ));
        }
        let actual = sha256_hex(&hasher.finalize());
        if actual != expected_lower {
            return Err(format!(
                "staged installer SHA-256 {actual} does not match expected {expected_lower}"
            ));
        }
        Ok(())
    }

    fn read_installed_app_version(install_dir: &Path) -> Result<String, String> {
        let app_json_path = install_dir.join("nsh").join("app.json");
        let raw = fs::read_to_string(&app_json_path)
            .map_err(|err| format!("could not read {}: {err}", app_json_path.display()))?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|err| format!("invalid {}: {err}", app_json_path.display()))?;
        parsed
            .get("version")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .filter(|version| !version.trim().is_empty())
            .ok_or_else(|| {
                format!(
                    "{} is missing a valid version field",
                    app_json_path.display()
                )
            })
    }

    fn write_failure_log(
        log_path: &Path,
        timestamp: &str,
        step: &str,
        target_version: &str,
        exit_code: Option<i32>,
        error: &str,
        guidance: &str,
    ) {
        if let Some(parent) = log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let code_text = exit_code.map_or_else(|| "none".to_owned(), |code| code.to_string());
        let body = format!(
            "timestamp: {timestamp}\nstep: {step}\ntargetVersion: {target_version}\nexitCode: {code_text}\nerror: {error}\nguidance: {guidance}\n"
        );
        if let Ok(mut file) = File::create(log_path) {
            let _ = file.write_all(body.as_bytes());
        }
    }

    fn run_handoff(
        spec: &HandoffSpec,
        spec_path: Option<&Path>,
        env: &dyn HelperEnv,
    ) -> Result<(), String> {
        let fail = |step: &str, exit_code: Option<i32>, error: String, guidance: &str| {
            write_failure_log(
                &spec.log_path,
                &env.now_utc_iso(),
                step,
                &spec.target_version,
                exit_code,
                &error,
                guidance,
            );
            Err(error)
        };

        if let Err(err) = env.wait_for_parent(spec.parent_pid, PARENT_WAIT_TIMEOUT) {
            return fail(
                "wait-parent",
                None,
                err,
                "Close DangoFBT completely and retry the update from Settings -> Updates.",
            );
        }

        if let Err(err) = verify_file_sha256_and_size(
            &spec.staged_setup_path,
            &spec.expected_sha256,
            spec.expected_size,
        ) {
            return fail(
                "verify-staged-setup",
                None,
                err,
                "Download the update again from Settings -> Updates, or run the official installer manually.",
            );
        }

        let Some(inno_path) = env.query_inno_app_path(&spec.app_id) else {
            return fail(
                "verify-install-dir",
                None,
                format!(
                    "HKCU Inno Setup registration for {:?} was not found",
                    spec.app_id
                ),
                "Reinstall DangoFBT using the official Windows Setup installer.",
            );
        };
        if !windows_paths_equal(&inno_path, &spec.install_dir.to_string_lossy()) {
            return fail(
                "verify-install-dir",
                None,
                format!(
                    "registered Inno Setup App Path {:?} does not match target {:?}",
                    inno_path,
                    spec.install_dir.display()
                ),
                "Update the registered installation manually using the official Windows Setup installer.",
            );
        }
        let app_exe = spec.install_dir.join("DangoFBT.exe");
        let drivers_current = spec.install_dir.join("drivers").join("current.txt");
        let standalone_inventory = spec
            .install_dir
            .join("nsh")
            .join("assets")
            .join("standalone-inventory.json");
        if !app_exe.is_file() || !drivers_current.is_file() || standalone_inventory.exists() {
            return fail(
                "verify-install-dir",
                None,
                format!(
                    "target directory {} failed Inno Setup ownership markers",
                    spec.install_dir.display()
                ),
                "Install the update manually using the official Windows Setup installer.",
            );
        }

        let setup_work_dir = spec
            .staged_setup_path
            .parent()
            .unwrap_or_else(|| Path::new("."));
        let args = inno_silent_update_args();
        match env.run_setup(&spec.staged_setup_path, &args, setup_work_dir) {
            Ok(Some(0)) => {}
            Ok(Some(RESTART_REQUIRED_EXIT_CODE)) => {
                return fail(
                    "run-setup",
                    Some(RESTART_REQUIRED_EXIT_CODE),
                    "Windows Setup reported that a system restart is required to finish replacing files (exit code 3010)".into(),
                    "Restart Windows so locked files can finish updating, then launch DangoFBT and check Settings -> Updates.",
                );
            }
            Ok(code) => {
                return fail(
                    "run-setup",
                    code,
                    format!("Windows Setup exited with status {code:?}"),
                    "Close any running DangoFBT or SteamVR processes and retry, or run the official installer manually.",
                );
            }
            Err(err) => {
                return fail(
                    "run-setup",
                    None,
                    err,
                    "Retry the update from Settings -> Updates, or run the official installer manually.",
                );
            }
        }

        match read_installed_app_version(&spec.install_dir) {
            Ok(installed) if installed == spec.target_version => {}
            Ok(installed) => {
                return fail(
                    "verify-installed-version",
                    Some(0),
                    format!(
                        "installed nsh/app.json version {:?} does not match expected target version {:?}",
                        installed, spec.target_version
                    ),
                    "Run the official Windows Setup installer manually to complete the upgrade.",
                );
            }
            Err(err) => {
                return fail(
                    "verify-installed-version",
                    Some(0),
                    err,
                    "Run the official Windows Setup installer manually to verify the installation.",
                );
            }
        }

        let _ = fs::remove_file(&spec.staged_setup_path);
        if let Some(path) = spec_path {
            let _ = fs::remove_file(path);
        }

        if let Err(err) = env.launch_app(&app_exe, &spec.install_dir) {
            return fail(
                "relaunch-app",
                None,
                err,
                "The update succeeded, but DangoFBT could not be relaunched automatically. Start DangoFBT from the Start Menu.",
            );
        }

        Ok(())
    }

    fn parse_spec_arg<I>(args: I) -> Result<PathBuf, String>
    where
        I: IntoIterator<Item = OsString>,
    {
        let mut iter = args.into_iter();
        let _exe = iter.next();
        match (iter.next(), iter.next(), iter.next()) {
            (Some(flag), Some(path), None) if flag == "--spec" && !path.is_empty() => {
                Ok(PathBuf::from(path))
            }
            _ => Err("usage: dangofbt-updater-helper --spec <handoff.json>".into()),
        }
    }

    pub(super) fn run_cli() -> ExitCode {
        let spec_path = match parse_spec_arg(std::env::args_os()) {
            Ok(path) => path,
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::from(2);
            }
        };
        let raw = match fs::read(&spec_path) {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!("could not read handoff spec {}: {err}", spec_path.display());
                return ExitCode::from(1);
            }
        };
        let spec: HandoffSpec = match serde_json::from_slice(&raw) {
            Ok(spec) => spec,
            Err(err) => {
                eprintln!("invalid handoff spec {}: {err}", spec_path.display());
                return ExitCode::from(1);
            }
        };
        let env = SystemHelperEnv;
        match run_handoff(&spec, Some(&spec_path), &env) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("updater handoff failed: {err}");
                ExitCode::from(1)
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicU64, Ordering};

        use super::*;

        struct TempDir(PathBuf);

        impl TempDir {
            fn new() -> Self {
                static NEXT: AtomicU64 = AtomicU64::new(1);
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "dangofbt-updater-helper-test-{}-{id}",
                    std::process::id()
                ));
                fs::create_dir_all(&path).unwrap();
                Self(path)
            }
        }

        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        struct FakeEnv {
            inno_app_path: Option<String>,
            setup_exit: Result<Option<i32>, String>,
            post_setup_version: Option<String>,
            install_dir: PathBuf,
            setup_calls: Mutex<Vec<Vec<String>>>,
            launch_calls: Mutex<Vec<PathBuf>>,
        }

        impl HelperEnv for FakeEnv {
            fn wait_for_parent(&self, _pid: u32, _timeout: Duration) -> Result<(), String> {
                Ok(())
            }

            fn query_inno_app_path(&self, _app_id: &str) -> Option<String> {
                self.inno_app_path.clone()
            }

            fn run_setup(
                &self,
                _setup_exe: &Path,
                args: &[&str],
                _working_dir: &Path,
            ) -> Result<Option<i32>, String> {
                self.setup_calls
                    .lock()
                    .unwrap()
                    .push(args.iter().map(|s| (*s).to_owned()).collect());
                if let Some(version) = &self.post_setup_version {
                    let app_json = self.install_dir.join("nsh").join("app.json");
                    fs::create_dir_all(app_json.parent().unwrap()).unwrap();
                    fs::write(
                        &app_json,
                        format!(r#"{{"id":"dev.dangovr.dangofbt","version":"{version}"}}"#),
                    )
                    .unwrap();
                }
                self.setup_exit.clone()
            }

            fn launch_app(&self, app_exe: &Path, _working_dir: &Path) -> Result<(), String> {
                self.launch_calls
                    .lock()
                    .unwrap()
                    .push(app_exe.to_path_buf());
                Ok(())
            }

            fn now_utc_iso(&self) -> String {
                "2026-12-21T18:00:00Z".into()
            }
        }

        fn make_install_fixture(root: &Path, current_version: &str) -> (PathBuf, PathBuf, PathBuf) {
            let install_dir = root.join("install");
            let staging_dir = root.join("staging");
            fs::create_dir_all(install_dir.join("drivers")).unwrap();
            fs::create_dir_all(install_dir.join("nsh")).unwrap();
            fs::create_dir_all(&staging_dir).unwrap();
            fs::write(install_dir.join("DangoFBT.exe"), b"old-exe").unwrap();
            fs::write(install_dir.join("drivers").join("current.txt"), b"v1").unwrap();
            fs::write(
                install_dir.join("nsh").join("app.json"),
                format!(r#"{{"id":"dev.dangovr.dangofbt","version":"{current_version}"}}"#),
            )
            .unwrap();
            let setup_path = staging_dir.join("DangoFBT-26.12.0-setup.exe");
            let log_path = root.join("updates").join("last-update-error.log");
            (install_dir, setup_path, log_path)
        }

        #[test]
        fn fixed_inno_silent_update_args_match_contract() {
            let args = inno_silent_update_args();
            assert_eq!(
                args,
                [
                    "/APPUPDATE=1",
                    "/SP-",
                    "/SILENT",
                    "/SUPPRESSMSGBOXES",
                    "/NORESTART",
                    "/NOCLOSEAPPLICATIONS",
                    "/NORESTARTAPPLICATIONS",
                    "/RESTARTEXITCODE=3010",
                ]
            );
            for arg in args {
                assert!(!arg.to_ascii_uppercase().contains("TASKS"));
            }
        }

        #[test]
        fn digest_revalidation_failure_writes_diagnostic_log_without_running_setup() {
            let dir = TempDir::new();
            let (install_dir, setup_path, log_path) =
                make_install_fixture(&dir.0, "26.12.0-beta.2");
            let payload = b"corrupted-installer-bytes";
            fs::write(&setup_path, payload).unwrap();
            let wrong_sha = "0".repeat(64);
            let spec = HandoffSpec {
                parent_pid: 42,
                install_dir: install_dir.clone(),
                app_id: "dev.dangovr.dangofbt".into(),
                target_version: "26.12.0".into(),
                staged_setup_path: setup_path,
                expected_sha256: wrong_sha,
                expected_size: payload.len() as u64,
                log_path: log_path.clone(),
            };
            let env = FakeEnv {
                inno_app_path: Some(install_dir.to_string_lossy().into_owned()),
                setup_exit: Ok(Some(0)),
                post_setup_version: Some("26.12.0".into()),
                install_dir,
                setup_calls: Mutex::new(Vec::new()),
                launch_calls: Mutex::new(Vec::new()),
            };

            let err = run_handoff(&spec, None, &env).unwrap_err();
            assert!(err.contains("SHA-256"), "{err}");
            assert!(env.setup_calls.lock().unwrap().is_empty());
            assert!(env.launch_calls.lock().unwrap().is_empty());

            let log = fs::read_to_string(&log_path).unwrap();
            assert!(log.contains("timestamp: 2026-12-21T18:00:00Z"), "{log}");
            assert!(log.contains("step: verify-staged-setup"), "{log}");
            assert!(log.contains("guidance:"), "{log}");
        }

        #[test]
        fn installed_version_mismatch_after_exit_zero_writes_log_without_claiming_success() {
            let dir = TempDir::new();
            let (install_dir, setup_path, log_path) =
                make_install_fixture(&dir.0, "26.12.0-beta.2");
            let payload = b"valid-installer-bytes";
            fs::write(&setup_path, payload).unwrap();
            let sha = sha256_hex(&Sha256::digest(payload));
            let spec = HandoffSpec {
                parent_pid: 42,
                install_dir: install_dir.clone(),
                app_id: "dev.dangovr.dangofbt".into(),
                target_version: "26.12.0".into(),
                staged_setup_path: setup_path.clone(),
                expected_sha256: sha,
                expected_size: payload.len() as u64,
                log_path: log_path.clone(),
            };
            let env = FakeEnv {
                inno_app_path: Some(install_dir.to_string_lossy().into_owned()),
                setup_exit: Ok(Some(0)),
                // Setup exited 0 without updating nsh/app.json to 26.12.0.
                post_setup_version: None,
                install_dir,
                setup_calls: Mutex::new(Vec::new()),
                launch_calls: Mutex::new(Vec::new()),
            };

            let err = run_handoff(&spec, None, &env).unwrap_err();
            assert!(
                err.contains("does not match expected target version"),
                "{err}"
            );
            assert_eq!(env.setup_calls.lock().unwrap().len(), 1);
            assert!(env.launch_calls.lock().unwrap().is_empty());
            assert!(setup_path.is_file());

            let log = fs::read_to_string(&log_path).unwrap();
            assert!(log.contains("step: verify-installed-version"), "{log}");
            assert!(log.contains("exitCode: 0"), "{log}");
            assert!(log.contains("26.12.0-beta.2"), "{log}");
        }

        #[test]
        fn exit_code_3010_writes_restart_guidance_without_relaunching() {
            let dir = TempDir::new();
            let (install_dir, setup_path, log_path) =
                make_install_fixture(&dir.0, "26.12.0-beta.2");
            let payload = b"valid-installer-bytes";
            fs::write(&setup_path, payload).unwrap();
            let sha = sha256_hex(&Sha256::digest(payload));
            let spec = HandoffSpec {
                parent_pid: 42,
                install_dir: install_dir.clone(),
                app_id: "dev.dangovr.dangofbt".into(),
                target_version: "26.12.0".into(),
                staged_setup_path: setup_path,
                expected_sha256: sha,
                expected_size: payload.len() as u64,
                log_path: log_path.clone(),
            };
            let env = FakeEnv {
                inno_app_path: Some(install_dir.to_string_lossy().into_owned()),
                setup_exit: Ok(Some(3010)),
                post_setup_version: Some("26.12.0".into()),
                install_dir,
                setup_calls: Mutex::new(Vec::new()),
                launch_calls: Mutex::new(Vec::new()),
            };

            let err = run_handoff(&spec, None, &env).unwrap_err();
            assert!(err.contains("3010"), "{err}");
            assert!(env.launch_calls.lock().unwrap().is_empty());

            let log = fs::read_to_string(&log_path).unwrap();
            assert!(log.contains("step: run-setup"), "{log}");
            assert!(log.contains("exitCode: 3010"), "{log}");
            assert!(log.contains("Restart Windows"), "{log}");
        }

        #[test]
        fn successful_handoff_verifies_cleans_staging_and_relaunches_once() {
            let dir = TempDir::new();
            let (install_dir, setup_path, log_path) =
                make_install_fixture(&dir.0, "26.12.0-beta.2");
            let payload = b"valid-installer-bytes";
            fs::write(&setup_path, payload).unwrap();
            let spec_path = dir.0.join("staging").join("handoff.json");
            fs::write(&spec_path, b"{}").unwrap();
            let sha = sha256_hex(&Sha256::digest(payload));
            let spec = HandoffSpec {
                parent_pid: 42,
                install_dir: install_dir.clone(),
                app_id: "dev.dangovr.dangofbt".into(),
                target_version: "26.12.0".into(),
                staged_setup_path: setup_path.clone(),
                expected_sha256: sha,
                expected_size: payload.len() as u64,
                log_path: log_path.clone(),
            };
            let env = FakeEnv {
                inno_app_path: Some(install_dir.to_string_lossy().into_owned()),
                setup_exit: Ok(Some(0)),
                post_setup_version: Some("26.12.0".into()),
                install_dir: install_dir.clone(),
                setup_calls: Mutex::new(Vec::new()),
                launch_calls: Mutex::new(Vec::new()),
            };

            run_handoff(&spec, Some(&spec_path), &env).unwrap();
            assert_eq!(env.setup_calls.lock().unwrap().len(), 1);
            assert_eq!(
                env.setup_calls.lock().unwrap()[0],
                inno_silent_update_args()
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                *env.launch_calls.lock().unwrap(),
                vec![install_dir.join("DangoFBT.exe")]
            );
            assert!(!setup_path.exists());
            assert!(!spec_path.exists());
            assert!(!log_path.exists());
        }
    }
}
