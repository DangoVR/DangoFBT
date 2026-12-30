use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn snapshot(config: &Path) -> Result<(), String> {
    let backups = config.join("channel-backups");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros();
    let name = format!("{stamp}-{}", env!("DANGOFBT_APP_VERSION"));
    let staging = backups.join(format!(".{name}.partial"));
    let error = |err: io::Error| format!("Cannot back up settings to {}: {err}", backups.display());
    fs::create_dir_all(&backups).map_err(error)?;
    fs::create_dir(&staging).map_err(error)?;
    if let Err(err) =
        copy_documents(config, &staging).and_then(|()| fs::rename(&staging, backups.join(name)))
    {
        let _ = fs::remove_dir_all(staging);
        return Err(error(err));
    }
    Ok(())
}

fn copy_documents(config: &Path, staging: &Path) -> io::Result<()> {
    for dir in ["", "settings", "user"] {
        let entries = match fs::read_dir(config.join(dir)) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            result => result?,
        };
        let destination = staging.join(dir);
        if !dir.is_empty() {
            fs::create_dir(&destination)?;
        }
        for entry in entries {
            let entry = entry?;
            let file = entry.file_name();
            let Some(name) = file.to_str() else { continue };
            let document = name.strip_suffix(".bak").unwrap_or(name);
            let include = if dir.is_empty() {
                matches!(
                    document,
                    "global.json"
                        | "devices.json"
                        | "ui_preferences.json"
                        | "overlay.json"
                        | "vrconfig.yml"
                )
            } else {
                document.ends_with(".json")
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
