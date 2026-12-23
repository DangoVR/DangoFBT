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

pub(super) async fn pick_path_in_os(
    title: String,
    picker: Picker,
) -> Result<Option<String>, String> {
    use nsh_core::file_dialog::FileFilter;
    use nsh_core::prelude::file_dialog;

    let mut dialog = file_dialog();
    if !title.trim().is_empty() {
        dialog = dialog.title(title);
    }
    let picked = match picker {
        Picker::Directory => dialog.open_folder(),
        Picker::Recording => dialog
            .filter(FileFilter::new("DangoFBT", ["dangofbt_rec"]))
            .open_file(),
    }
    .await?;
    Ok(picked.map(|path| path.to_string_lossy().into_owned()))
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
