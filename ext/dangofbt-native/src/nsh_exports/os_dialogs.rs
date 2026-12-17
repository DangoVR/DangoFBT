use std::fs;
use std::path::Path;
use std::process::Command as ProcessCommand;

use nsh_core::element::blocking;

fn os_launcher() -> Result<&'static str, String> {
    if cfg!(target_os = "windows") {
        Ok("explorer.exe")
    } else if cfg!(target_os = "macos") {
        Ok("open")
    } else if cfg!(target_os = "linux") {
        Ok("xdg-open")
    } else {
        Err("opening files and folders is not supported on this platform".into())
    }
}

fn launch_path(launcher: &str, path: &Path) -> Result<(), String> {
    let resolved = std::path::absolute(path)
        .map_err(|error| format!("could not resolve {}: {error}", path.display()))?;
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

pub(super) fn open_file_in_os(file: &Path) -> Result<(), String> {
    if !file.is_file() {
        return Err(format!("file not found: {}", file.display()));
    }
    launch_path(os_launcher()?, file)
}

pub(super) fn open_directory_in_os(directory: &Path) -> Result<(), String> {
    let launcher = os_launcher()?;
    fs::create_dir_all(directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    launch_path(launcher, directory)
}

fn recording_directory(path: &Path) -> Result<&Path, String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("invalid recording path: {}", path.display()))?;
    let directory = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    if !directory.is_dir() {
        return Err(format!("directory not found: {}", directory.display()));
    }
    Ok(directory)
}

pub(super) async fn open_recording_directory(path: String) -> Result<(), String> {
    blocking(move || launch_path(os_launcher()?, recording_directory(Path::new(&path))?))
        .await
        .map_err(|err| err.to_string())?
}

pub(super) enum Picker {
    Directory,
    Recording,
}

#[cfg(target_os = "windows")]
pub(super) fn pick_path_in_os(title: &str, picker: Picker) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::{ERROR_CANCELLED, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, HSTRING, w};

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
        return Err(format!("could not initialize COM for path picker: {hr:?}"));
    };
    let _guard = ComGuard(needs_uninit);

    // SAFETY: COM is initialized on this thread; dialog and shell item stay thread-local.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|err| err.to_string())?;
        let mut opts = dialog.GetOptions().map_err(|err| err.to_string())?;
        match picker {
            Picker::Directory => opts |= FOS_PICKFOLDERS,
            Picker::Recording => dialog
                .SetFileTypes(&[COMDLG_FILTERSPEC {
                    pszName: w!("DangoFBT (*.dangofbt_rec)"),
                    pszSpec: w!("*.dangofbt_rec"),
                }])
                .map_err(|err| err.to_string())?,
        }
        dialog
            .SetOptions(opts | FOS_FORCEFILESYSTEM)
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
pub(super) fn pick_path_in_os(title: &str, picker: Picker) -> Result<Option<String>, String> {
    let (zenity, kdialog) = match picker {
        Picker::Directory => ("--directory", vec!["--getexistingdirectory", "."]),
        Picker::Recording => (
            "--file-filter=*.dangofbt_rec",
            vec!["--getopenfilename", ".", "*.dangofbt_rec"],
        ),
    };
    for (bin, args) in [
        ("zenity", vec!["--file-selection", zenity]),
        ("kdialog", kdialog),
    ] {
        match ProcessCommand::new(bin)
            .args(args)
            .args(["--title", title])
            .output()
        {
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
    Err("no supported path picker found (install zenity or kdialog)".into())
}

#[cfg(target_os = "macos")]
pub(super) fn pick_path_in_os(title: &str, picker: Picker) -> Result<Option<String>, String> {
    let escaped = title.replace('\\', "\\\\").replace('"', "\\\"");
    let command = match picker {
        Picker::Directory => "choose folder",
        Picker::Recording => "choose file of type {\"dangofbt_rec\"}",
    };
    let script = if escaped.trim().is_empty() {
        format!("POSIX path of ({command})")
    } else {
        format!("POSIX path of ({command} with prompt \"{escaped}\")")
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
pub(super) fn pick_path_in_os(_title: &str, _picker: Picker) -> Result<Option<String>, String> {
    Err("picking paths is not supported on this platform".into())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_directory_requires_only_the_existing_parent() -> std::io::Result<()> {
        let directory =
            std::env::temp_dir().join(format!("dangofbt recordings {}", std::process::id()));
        let path = directory.join("walk.dangofbt_rec");
        fs::create_dir(&directory)?;
        fs::write(&path, [])?;
        assert_eq!(recording_directory(&path).unwrap(), directory);
        fs::remove_file(&path)?;
        assert_eq!(recording_directory(&path).unwrap(), directory);
        fs::remove_dir(&directory)?;
        assert!(recording_directory(&path).is_err());
        assert!(!directory.try_exists()?);
        Ok(())
    }

    #[test]
    fn recording_directory_uses_current_folder_for_bare_filename() {
        assert_eq!(
            recording_directory(Path::new("walk.dangofbt_rec")).unwrap(),
            Path::new(".")
        );
    }
}
