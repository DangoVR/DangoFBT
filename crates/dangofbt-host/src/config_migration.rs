//! One-shot, non-destructive migration of legacy `slimevr-rust` configuration directories.

#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Marker file written in the destination config directory after a successful migration.
pub const MIGRATION_MARKER_FILE: &str = ".migrated-from-slimevr-rust";

const INITIALIZED_SENTINELS: [&str; 3] =
    ["global.json", "ui_preferences.json", MIGRATION_MARKER_FILE];

const RECOGNIZED_LEGACY_ENTRIES: [&str; 5] = [
    "global.json",
    "devices.json",
    "ui_preferences.json",
    "settings",
    "user",
];

const EXCLUDED_TOP_LEVEL_ENTRIES: [&str; 3] =
    ["logs", "session-handoff.json", "steamvr-app.vrmanifest"];

/// Outcome reported by [`migrate_legacy_config_dir`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationOutcome {
    /// Target directory already contains initialized config or a migration marker.
    SkippedAlreadyInitialized,
    /// No legacy source directory existed with recognized configuration files.
    SkippedNoLegacySource,
    /// Configuration files were copied non-destructively from `source`.
    Migrated {
        source: PathBuf,
        files_copied: usize,
    },
    /// Copying failed while migrating from `source`.
    Failed { source: PathBuf, error: String },
}

/// Copies legacy `slimevr-rust` configuration files into `target_dir` when `target_dir`
/// has not been initialized yet.
///
/// Scans `legacy_sources` in priority order and migrates from the first existing directory
/// containing at least one recognized config entry (`global.json`, `devices.json`,
/// `ui_preferences.json`, `settings`, or `user`). Transient files (`logs`,
/// `session-handoff.json`, `steamvr-app.vrmanifest`) are excluded and source files are
/// never deleted.
pub fn migrate_legacy_config_dir(
    target_dir: &Path,
    legacy_sources: &[PathBuf],
) -> MigrationOutcome {
    if is_target_initialized(target_dir) {
        return MigrationOutcome::SkippedAlreadyInitialized;
    }

    let Some(source) = legacy_sources
        .iter()
        .find(|candidate| !same_dir(target_dir, candidate) && has_recognized_config(candidate))
    else {
        return MigrationOutcome::SkippedNoLegacySource;
    };

    match copy_legacy_tree(source, target_dir) {
        Ok(files_copied) => {
            let marker_path = target_dir.join(MIGRATION_MARKER_FILE);
            let marker_body = format!("migrated_from={}\n", source.display());
            if let Err(err) = fs::write(&marker_path, marker_body) {
                return MigrationOutcome::Failed {
                    source: source.clone(),
                    error: err.to_string(),
                };
            }
            MigrationOutcome::Migrated {
                source: source.clone(),
                files_copied,
            }
        }
        Err(err) => MigrationOutcome::Failed {
            source: source.clone(),
            error: err.to_string(),
        },
    }
}

fn is_target_initialized(target_dir: &Path) -> bool {
    INITIALIZED_SENTINELS
        .iter()
        .any(|name| target_dir.join(name).exists())
}

fn same_dir(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

fn has_recognized_config(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    RECOGNIZED_LEGACY_ENTRIES
        .iter()
        .any(|entry| dir.join(entry).exists())
}

fn copy_legacy_tree(source_root: &Path, target_root: &Path) -> io::Result<usize> {
    fs::create_dir_all(target_root)?;
    copy_dir_recursive(source_root, target_root, true)
}

fn copy_dir_recursive(src_dir: &Path, dst_dir: &Path, is_root: bool) -> io::Result<usize> {
    let mut copied = 0usize;
    for entry in fs::read_dir(src_dir)? {
        let entry = entry?;
        let file_name = entry.file_name();
        if is_root
            && file_name
                .to_str()
                .is_some_and(|name| EXCLUDED_TOP_LEVEL_ENTRIES.contains(&name))
        {
            continue;
        }
        let file_type = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst_dir.join(&file_name);

        if file_type.is_dir() {
            fs::create_dir_all(&dst_path)?;
            copied += copy_dir_recursive(&src_path, &dst_path, false)?;
        } else if file_type.is_file() && !dst_path.exists() {
            fs::copy(&src_path, &dst_path)?;
            copied += 1;
        }
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "dangofbt-cfg-mig-{tag}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn migrates_config_tree_excludes_transient_files_and_is_idempotent() {
        let root = TempRoot::new("full");
        let legacy = root.0.join("slimevr-rust");
        let target = root.0.join("dangofbt");

        fs::create_dir_all(legacy.join("settings")).unwrap();
        fs::create_dir_all(legacy.join("user")).unwrap();
        fs::create_dir_all(legacy.join("sounds")).unwrap();
        fs::create_dir_all(legacy.join("bvh")).unwrap();
        fs::create_dir_all(legacy.join("logs")).unwrap();

        fs::write(legacy.join("global.json"), r#"{"selected":"default"}"#).unwrap();
        fs::write(legacy.join("devices.json"), r#"{"devices":[]}"#).unwrap();
        fs::write(legacy.join("ui_preferences.json"), r#"{"themeId":"slime"}"#).unwrap();
        fs::write(legacy.join("steamvr-driver.disabled"), b"1").unwrap();
        fs::write(legacy.join("settings").join("default.json"), r#"{"a":1}"#).unwrap();
        fs::write(legacy.join("user").join("me.json"), r#"{"h":1.72}"#).unwrap();
        fs::write(legacy.join("sounds").join("mew.wav"), b"RIFF").unwrap();
        fs::write(legacy.join("bvh").join("clip.bvh"), b"HIERARCHY").unwrap();

        // Excluded transient files
        fs::write(legacy.join("logs").join("slimevr-session-1.log"), b"log").unwrap();
        fs::write(legacy.join("session-handoff.json"), r#"{"stale":true}"#).unwrap();
        fs::write(legacy.join("steamvr-app.vrmanifest"), r#"{"apps":[]}"#).unwrap();

        let outcome = migrate_legacy_config_dir(&target, std::slice::from_ref(&legacy));
        assert_eq!(
            outcome,
            MigrationOutcome::Migrated {
                source: legacy.clone(),
                files_copied: 8,
            }
        );

        // Copied files exist and match
        assert_eq!(
            fs::read_to_string(target.join("global.json")).unwrap(),
            r#"{"selected":"default"}"#
        );
        assert_eq!(
            fs::read_to_string(target.join("devices.json")).unwrap(),
            r#"{"devices":[]}"#
        );
        assert_eq!(
            fs::read_to_string(target.join("ui_preferences.json")).unwrap(),
            r#"{"themeId":"slime"}"#
        );
        assert_eq!(
            fs::read(target.join("steamvr-driver.disabled")).unwrap(),
            b"1"
        );
        assert_eq!(
            fs::read_to_string(target.join("settings").join("default.json")).unwrap(),
            r#"{"a":1}"#
        );
        assert_eq!(
            fs::read_to_string(target.join("user").join("me.json")).unwrap(),
            r#"{"h":1.72}"#
        );
        assert_eq!(
            fs::read(target.join("sounds").join("mew.wav")).unwrap(),
            b"RIFF"
        );
        assert_eq!(
            fs::read(target.join("bvh").join("clip.bvh")).unwrap(),
            b"HIERARCHY"
        );
        assert!(target.join(MIGRATION_MARKER_FILE).is_file());

        // Excluded files were not copied
        assert!(!target.join("logs").exists());
        assert!(!target.join("session-handoff.json").exists());
        assert!(!target.join("steamvr-app.vrmanifest").exists());

        // Legacy source remains intact
        assert!(legacy.join("global.json").is_file());
        assert!(legacy.join("logs").join("slimevr-session-1.log").is_file());

        // Second call is idempotent
        assert_eq!(
            migrate_legacy_config_dir(&target, &[legacy]),
            MigrationOutcome::SkippedAlreadyInitialized
        );
    }

    #[test]
    fn skips_when_target_already_initialized() {
        let root = TempRoot::new("already-init");
        let legacy = root.0.join("slimevr-rust");
        let target = root.0.join("dangofbt");
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(legacy.join("global.json"), r#"{"from":"legacy"}"#).unwrap();
        fs::write(target.join("ui_preferences.json"), r#"{"themeId":"oled"}"#).unwrap();

        assert_eq!(
            migrate_legacy_config_dir(&target, &[legacy]),
            MigrationOutcome::SkippedAlreadyInitialized
        );
        assert!(!target.join("global.json").exists());
        assert!(!target.join(MIGRATION_MARKER_FILE).exists());
    }

    #[test]
    fn skips_empty_or_missing_legacy_sources_and_picks_first_populated() {
        let root = TempRoot::new("empty-and-order");
        let missing = root.0.join("missing");
        let empty = root.0.join("empty");
        let only_logs = root.0.join("only-logs");
        let populated_a = root.0.join("populated-a");
        let populated_b = root.0.join("populated-b");
        let target = root.0.join("dangofbt");

        fs::create_dir_all(&empty).unwrap();
        fs::create_dir_all(only_logs.join("logs")).unwrap();
        fs::write(only_logs.join("logs").join("old.log"), b"x").unwrap();

        assert_eq!(
            migrate_legacy_config_dir(
                &target,
                &[missing.clone(), empty.clone(), only_logs.clone()]
            ),
            MigrationOutcome::SkippedNoLegacySource
        );
        assert!(!target.exists());

        fs::create_dir_all(&populated_a).unwrap();
        fs::create_dir_all(&populated_b).unwrap();
        fs::write(populated_a.join("devices.json"), r#"{"from":"a"}"#).unwrap();
        fs::write(populated_b.join("devices.json"), r#"{"from":"b"}"#).unwrap();

        let outcome = migrate_legacy_config_dir(
            &target,
            &[missing, empty, only_logs, populated_a.clone(), populated_b],
        );
        assert_eq!(
            outcome,
            MigrationOutcome::Migrated {
                source: populated_a,
                files_copied: 1,
            }
        );
        assert_eq!(
            fs::read_to_string(target.join("devices.json")).unwrap(),
            r#"{"from":"a"}"#
        );
    }
}
