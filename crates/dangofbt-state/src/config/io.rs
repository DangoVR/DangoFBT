use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::error::ConfigError;

pub(super) fn backup_path(path: &Path) -> PathBuf {
    let mut file = OsString::from(path.as_os_str());
    file.push(".bak");
    file.into()
}

pub(super) fn read_optional(path: &Path) -> Result<Option<String>, ConfigError> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ConfigError::io(path, error)),
    }
}

pub(super) fn read_with_backup<T>(
    path: &Path,
    parse: fn(&str) -> Result<T, ConfigError>,
) -> Result<Option<T>, ConfigError> {
    let failure = match read_optional(path) {
        Ok(Some(raw)) => match parse(&raw) {
            Ok(value) => return Ok(Some(value)),
            Err(error) => Some(error.at(path)),
        },
        Ok(None) => None,
        Err(error) if error.invalid_utf8() => Some(error),
        Err(error) => return Err(error),
    };
    let backup = backup_path(path);
    if let Some(raw) = read_optional(&backup)? {
        let value = parse(&raw).map_err(|error| error.at(&backup))?;
        atomic_replace(path, raw.as_bytes())?;
        return Ok(Some(value));
    }
    failure.map_or(Ok(None), Err)
}

pub(super) fn save_document<T>(
    path: &Path,
    contents: &str,
    parse: fn(&str) -> Result<T, ConfigError>,
) -> Result<(), ConfigError> {
    match read_optional(path) {
        Ok(Some(previous)) => {
            if previous == contents {
                return Ok(());
            }
            if parse(&previous).is_ok() {
                atomic_replace(&backup_path(path), previous.as_bytes())?;
            }
        }
        Ok(None) => (),
        Err(error) if error.invalid_utf8() => (),
        Err(error) => return Err(error),
    }
    atomic_replace(path, contents.as_bytes())
}

/// Replaces a document in an existing directory without exposing a partial write.
pub fn atomic_replace(path: &Path, bytes: &[u8]) -> Result<(), ConfigError> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (temp, mut file) = loop {
        let mut name = path.as_os_str().to_owned();
        let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        name.push(format!(".tmp-{}-{serial}", std::process::id()));
        let temp = PathBuf::from(name);
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(ConfigError::io(&temp, error)),
        }
    };
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written.and_then(|()| fs::rename(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(ConfigError::io(path, error));
    }
    sync_directory(path.parent().expect("configuration paths have a parent"))
}

pub(super) fn sync_directory(path: &Path) -> Result<(), ConfigError> {
    // Directory fsync makes the rename durable on Unix. Windows has no equivalent std handle.
    #[cfg(unix)]
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| ConfigError::io(path, error))?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}
