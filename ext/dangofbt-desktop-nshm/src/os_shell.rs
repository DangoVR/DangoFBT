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

pub(crate) fn open_file_in_os(file: &Path) -> Result<(), String> {
    if !file.is_file() {
        return Err(format!("file not found: {}", file.display()));
    }
    launch_path(os_launcher()?, file)
}

pub(crate) fn open_directory_in_os(directory: &Path) -> Result<(), String> {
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

pub(crate) async fn reveal_recording_directory(path: String) -> Result<(), String> {
    blocking(move || launch_path(os_launcher()?, recording_directory(Path::new(&path))?))
        .await
        .map_err(|err| err.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_directory_requires_only_the_existing_parent() -> std::io::Result<()> {
        let directory = std::env::temp_dir().join(format!(
            "dangofbt desktop recordings {}",
            std::process::id()
        ));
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
