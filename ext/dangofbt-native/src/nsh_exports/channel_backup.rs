use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Core JSON/YAML settings documents backed up during channel switches and config backups.
pub(super) const CORE_SETTINGS_TOP_LEVEL_FILES: &[&str] = &[
    "global.json",
    "devices.json",
    "ui_preferences.json",
    "overlay.json",
    "vrconfig.yml",
];

/// Additional top-level user state files included in portable config backups (`.zip`).
pub(super) const EXTRA_BACKUP_TOP_LEVEL_FILES: &[&str] = &[
    "recording_history.json",
    "steamvr-driver.disabled",
    ".migrated-from-slimevr-rust",
];

/// Subdirectories holding named `*.json` profile documents.
pub(super) const CORE_PROFILE_SUBDIRS: &[&str] = &["settings", "user"];

/// Validates a single profile filename (e.g. `default.json` or `.work.json`) matching
/// `dangofbt_state::ConfigStore` profile naming rules while excluding backup and temp artifacts.
pub(super) fn is_safe_profile_filename(name: &str) -> bool {
    if name.ends_with(".bak") || name.ends_with(".part") || name.ends_with(".tmp") {
        return false;
    }
    let Some(stem) = name.strip_suffix(".json") else {
        return false;
    };
    !stem.is_empty() && stem != "." && stem != ".." && !stem.contains(['/', '\\', '\0', ':'])
}

static SNAPSHOT_SEQ: AtomicU64 = AtomicU64::new(0);

pub(super) fn snapshot(config: &Path) -> Result<(), String> {
    let backups = config.join("channel-backups");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros();
    let error = |err: io::Error| format!("Cannot back up settings to {}: {err}", backups.display());
    fs::create_dir_all(&backups).map_err(error)?;
    let (name, staging) = loop {
        let seq = SNAPSHOT_SEQ.fetch_add(1, Ordering::Relaxed);
        let name = if seq == 0 {
            format!("{stamp}-{}", env!("DANGOFBT_APP_VERSION"))
        } else {
            format!("{stamp}-{seq}-{}", env!("DANGOFBT_APP_VERSION"))
        };
        let staging = backups.join(format!(".{name}.partial"));
        match fs::create_dir(&staging) {
            Ok(()) => break (name, staging),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(error(err)),
        }
    };
    if let Err(err) =
        copy_documents(config, &staging).and_then(|()| fs::rename(&staging, backups.join(name)))
    {
        let _ = fs::remove_dir_all(staging);
        return Err(error(err));
    }
    Ok(())
}

fn copy_documents(config: &Path, staging: &Path) -> io::Result<()> {
    for dir in std::iter::once("").chain(CORE_PROFILE_SUBDIRS.iter().copied()) {
        let source_dir = config.join(dir);
        if !dir.is_empty()
            && fs::symlink_metadata(&source_dir)
                .ok()
                .is_some_and(|meta| meta.file_type().is_symlink())
        {
            continue;
        }
        let entries = match fs::read_dir(&source_dir) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            result => result?,
        };
        let destination = staging.join(dir);
        if !dir.is_empty() {
            fs::create_dir(&destination)?;
        }
        for entry in entries {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if !file_type.is_file() {
                continue;
            }
            let file = entry.file_name();
            let Some(name) = file.to_str() else { continue };
            let document = name.strip_suffix(".bak").unwrap_or(name);
            let include = if dir.is_empty() {
                CORE_SETTINGS_TOP_LEVEL_FILES.contains(&document)
            } else {
                is_safe_profile_filename(document)
            };
            if include {
                fs::copy(entry.path(), destination.join(file))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nsh_exports::tests::TestConfigDir;

    #[test]
    fn channel_switch_keeps_inactive_profiles_and_recovery_copies() {
        let dir = TestConfigDir::new();
        fs::create_dir(dir.0.join("settings")).unwrap();
        fs::create_dir(dir.0.join("user")).unwrap();
        let files = [
            "global.json",
            "ui_preferences.json",
            "devices.json",
            "overlay.json",
            "settings/VR.json",
            "user/备用.json.bak",
        ];
        for file in files {
            fs::write(dir.0.join(file), file).unwrap();
        }
        fs::write(dir.0.join("recording_history.json"), "not a setting").unwrap();
        snapshot(&dir.0).unwrap();
        let saved = fs::read_dir(dir.0.join("channel-backups"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        for file in files {
            fs::write(dir.0.join(file), "changed").unwrap();
            assert_eq!(fs::read_to_string(saved.join(file)).unwrap(), file);
        }
        assert!(!saved.join("recording_history.json").exists());
    }

    #[test]
    fn failed_backup_never_publishes_partial_settings() {
        let dir = TestConfigDir::new();
        fs::write(dir.0.join("global.json"), "{}").unwrap();
        fs::write(dir.0.join("settings"), "not a directory").unwrap();
        assert!(snapshot(&dir.0).is_err());
        assert!(
            fs::read_dir(dir.0.join("channel-backups"))
                .unwrap()
                .next()
                .is_none()
        );
        assert_eq!(fs::read_to_string(dir.0.join("global.json")).unwrap(), "{}");
    }
}
