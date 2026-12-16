use std::fs;
use std::process::Command as ProcessCommand;

pub(super) fn open_file_in_os(file: &std::path::Path) -> Result<(), String> {
    if !file.is_file() {
        return Err(format!("file not found: {}", file.display()));
    }
    let launcher = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "linux") {
        "xdg-open"
    } else {
        return Err("opening files is not supported on this platform".into());
    };
    let resolved = std::path::absolute(file)
        .map_err(|error| format!("could not resolve {}: {error}", file.display()))?;
    let mut child = ProcessCommand::new(launcher)
        .arg(resolved)
        .spawn()
        .map_err(|error| format!("could not launch {launcher}: {error}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub(super) fn discover_app_directory() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
}

pub(super) fn discover_maintenance_tools_launcher() -> Option<std::path::PathBuf> {
    let dir = discover_app_directory()?;
    let primary = format!("{}-Tools.cmd", env!("DANGOFBT_APP_NAME"));
    for name in [
        primary.as_str(),
        "DangoFBT-Tools.cmd",
        "SlimeVR-Rust-Tools.cmd",
    ] {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

pub(super) fn open_directory_in_os(directory: &std::path::Path) -> Result<(), String> {
    let launcher = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "linux") {
        "xdg-open"
    } else {
        return Err("opening folders is not supported on this platform".into());
    };
    fs::create_dir_all(directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    let resolved = std::path::absolute(directory)
        .map_err(|error| format!("could not resolve {}: {error}", directory.display()))?;
    let mut child = ProcessCommand::new(launcher)
        .arg(resolved)
        .spawn()
        .map_err(|error| format!("could not launch {launcher}: {error}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(target_os = "windows")]
pub(super) fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::{ERROR_CANCELLED, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, HSTRING};

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx on this thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    // SAFETY: initializes COM on the current blocking worker thread before creating FileOpenDialog.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let needs_uninit = if hr == S_OK || hr == S_FALSE {
        true
    } else if hr == RPC_E_CHANGED_MODE {
        false
    } else {
        return Err(format!(
            "could not initialize COM for folder picker: {hr:?}"
        ));
    };
    let _guard = ComGuard(needs_uninit);

    // SAFETY: COM is initialized on this thread; dialog and shell item stay thread-local.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|err| err.to_string())?;
        let opts = dialog.GetOptions().map_err(|err| err.to_string())?;
        dialog
            .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
            .map_err(|err| err.to_string())?;
        if !title.trim().is_empty() {
            dialog
                .SetTitle(&HSTRING::from(title))
                .map_err(|err| err.to_string())?;
        }
        match dialog.Show(None) {
            Ok(()) => {}
            Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            Err(err) => return Err(err.to_string()),
        }
        let item = dialog.GetResult().map_err(|err| err.to_string())?;
        let raw_name = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| err.to_string())?;
        let path = raw_name.to_string().map_err(|err| err.to_string());
        CoTaskMemFree(Some(raw_name.0.cast()));
        Ok(Some(path?))
    }
}

#[cfg(target_os = "linux")]
pub(super) fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    let prompt = if title.trim().is_empty() {
        "Select directory"
    } else {
        title
    };
    for (bin, args) in [
        (
            "zenity",
            vec!["--file-selection", "--directory", "--title", prompt],
        ),
        (
            "kdialog",
            vec!["--getexistingdirectory", ".", "--title", prompt],
        ),
    ] {
        match ProcessCommand::new(bin).args(&args).output() {
            Ok(out) if out.status.success() => {
                let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                return Ok((!picked.is_empty()).then_some(picked));
            }
            Ok(out) if out.status.code() == Some(1) => return Ok(None),
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("{bin} exited with status {}", out.status)
                } else {
                    stderr
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("could not launch {bin}: {err}")),
        }
    }
    Err("no supported folder picker found (install zenity or kdialog)".into())
}

#[cfg(target_os = "macos")]
pub(super) fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    let escaped = title.replace('\\', "\\\\").replace('"', "\\\"");
    let script = if escaped.trim().is_empty() {
        "POSIX path of (choose folder)".to_owned()
    } else {
        format!("POSIX path of (choose folder with prompt \"{escaped}\")")
    };
    let out = ProcessCommand::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|err| format!("could not launch osascript: {err}"))?;
    if out.status.success() {
        let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return Ok((!picked.is_empty()).then_some(picked));
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("-128") {
        return Ok(None);
    }
    Err(stderr.trim().to_owned())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub(super) fn pick_directory_in_os(_title: &str) -> Result<Option<String>, String> {
    Err("picking folders is not supported on this platform".into())
}

#[cfg(target_os = "windows")]
pub(super) fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    extension: &str,
) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::{ERROR_CANCELLED, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FileSaveDialog, IFileSaveDialog,
        SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, HSTRING};

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx on this thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    // SAFETY: initializes COM on the current blocking worker thread before creating FileSaveDialog.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let needs_uninit = if hr == S_OK || hr == S_FALSE {
        true
    } else if hr == RPC_E_CHANGED_MODE {
        false
    } else {
        return Err(format!(
            "could not initialize COM for save file picker: {hr:?}"
        ));
    };
    let _guard = ComGuard(needs_uninit);

    // SAFETY: COM is initialized on this thread; dialog and shell item stay thread-local.
    unsafe {
        let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|err| err.to_string())?;
        let opts = dialog.GetOptions().map_err(|err| err.to_string())?;
        dialog
            .SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT)
            .map_err(|err| err.to_string())?;
        if !title.trim().is_empty() {
            dialog
                .SetTitle(&HSTRING::from(title))
                .map_err(|err| err.to_string())?;
        }
        if !default_name.trim().is_empty() {
            dialog
                .SetFileName(&HSTRING::from(default_name))
                .map_err(|err| err.to_string())?;
        }
        if !extension.trim().is_empty() {
            let ext = extension.trim().trim_start_matches('.');
            dialog
                .SetDefaultExtension(&HSTRING::from(ext))
                .map_err(|err| err.to_string())?;
        }
        match dialog.Show(None) {
            Ok(()) => {}
            Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            Err(err) => return Err(err.to_string()),
        }
        let item = dialog.GetResult().map_err(|err| err.to_string())?;
        let raw_name = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| err.to_string())?;
        let path = raw_name.to_string().map_err(|err| err.to_string());
        CoTaskMemFree(Some(raw_name.0.cast()));
        Ok(Some(path?))
    }
}

#[cfg(target_os = "linux")]
pub(super) fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    extension: &str,
) -> Result<Option<String>, String> {
    let prompt = if title.trim().is_empty() {
        "Save file"
    } else {
        title
    };
    let ext = extension.trim().trim_start_matches('.');
    let pattern = if ext.is_empty() {
        "*".to_owned()
    } else {
        format!("*.{ext}")
    };
    let mut zenity_args = vec![
        "--file-selection".to_owned(),
        "--save".to_owned(),
        "--confirm-overwrite".to_owned(),
        "--title".to_owned(),
        prompt.to_owned(),
    ];
    if !default_name.trim().is_empty() {
        zenity_args.push("--filename".to_owned());
        zenity_args.push(default_name.to_owned());
    }
    if !ext.is_empty() {
        zenity_args.push("--file-filter".to_owned());
        zenity_args.push(pattern.clone());
    }
    let kdialog_default = if default_name.trim().is_empty() {
        ".".to_owned()
    } else {
        default_name.to_owned()
    };
    let kdialog_args = vec![
        "--getsavefilename".to_owned(),
        kdialog_default,
        pattern,
        "--title".to_owned(),
        prompt.to_owned(),
    ];
    for (bin, args) in [("zenity", zenity_args), ("kdialog", kdialog_args)] {
        match ProcessCommand::new(bin).args(&args).output() {
            Ok(out) if out.status.success() => {
                let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                return Ok((!picked.is_empty()).then_some(picked));
            }
            Ok(out) if out.status.code() == Some(1) => return Ok(None),
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("{bin} exited with status {}", out.status)
                } else {
                    stderr
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("could not launch {bin}: {err}")),
        }
    }
    Err("no supported save dialog found (install zenity or kdialog)".into())
}

#[cfg(target_os = "macos")]
pub(super) fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    _extension: &str,
) -> Result<Option<String>, String> {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut parts = vec!["choose file name".to_owned()];
    if !title.trim().is_empty() {
        parts.push(format!("with prompt \"{}\"", esc(title)));
    }
    if !default_name.trim().is_empty() {
        parts.push(format!("default name \"{}\"", esc(default_name)));
    }
    let script = format!("POSIX path of ({})", parts.join(" "));
    let out = ProcessCommand::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|err| format!("could not launch osascript: {err}"))?;
    if out.status.success() {
        let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return Ok((!picked.is_empty()).then_some(picked));
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("-128") {
        return Ok(None);
    }
    Err(stderr.trim().to_owned())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub(super) fn pick_save_file_in_os(
    _title: &str,
    _default_name: &str,
    _extension: &str,
) -> Result<Option<String>, String> {
    Err("save file picker is not supported on this platform".into())
}

#[cfg_attr(
    not(target_os = "linux"),
    allow(dead_code, reason = "used on Linux and in unit tests")
)]
pub(super) fn has_tracker_udev_rules_in(dirs: &[&std::path::Path]) -> bool {
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let lower = name.to_string_lossy().to_ascii_lowercase();
            if (lower.contains("dangofbt")
                || lower.contains("dangovr")
                || lower.contains("slimevr")
                || lower.contains("slimenrf"))
                && lower.ends_with(".rules")
            {
                return true;
            }
        }
    }
    false
}
