//! Portable `.zip` configuration backup export, inspection, and transactional import.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use dangofbt_host::{
    EngineHandle, ImportedConfigPayload, LogLevel, PersistenceLockGuard, format_utc_filename_stamp,
};
use dangofbt_native_core::ui_prefs::load_preferences_and_sync;
use dangofbt_state::{
    ConfigStore, DevicesConfig, GlobalConfig, SettingsProfile, UserProfile, atomic_replace,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::channel_backup::{
    CORE_PROFILE_SUBDIRS, CORE_SETTINGS_TOP_LEVEL_FILES, EXTRA_BACKUP_TOP_LEVEL_FILES,
    is_safe_profile_filename, snapshot,
};
use super::media_storage::{
    CUSTOM_SOUND_SLOTS, LEGACY_CHIME_SLOT, VRM_LIBRARY_LOCK, VrmLibraryEntry, custom_sounds_dir,
    is_safe_storage_id, is_valid_slot_sound_filename, load_vrm_library, vrm_library_dir,
};

pub(super) const BACKUP_SCHEMA_VERSION: u32 = 1;
const BACKUP_MANIFEST_FILE: &str = "backup-manifest.json";
const NSH_STORAGE_FILE: &str = "nsh-storage.json";
const MEDIA_SUBDIRS: &[&str] = &["vrm_models", "sounds"];
const ROLLBACK_JOURNAL_PREFIX: &str = ".dangofbt-import-rollback-";
const ROLLBACK_JOURNAL_META_FILE: &str = "journal.json";
const ROLLBACK_JOURNAL_FILES_DIR: &str = "files";
const ROLLBACK_JOURNAL_VERSION: u32 = 1;

/// Serializes configuration backup export/import with direct UI preference writers and imports.
pub(super) static CONFIG_BACKUP_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
static ACTIVE_CONFIG_IMPORTS: AtomicUsize = AtomicUsize::new(0);

pub(super) struct ActiveConfigImportGuard;

impl Drop for ActiveConfigImportGuard {
    fn drop(&mut self) {
        ACTIVE_CONFIG_IMPORTS.fetch_sub(1, Ordering::Release);
    }
}

pub(super) fn enter_config_backup_import() -> ActiveConfigImportGuard {
    ACTIVE_CONFIG_IMPORTS.fetch_add(1, Ordering::AcqRel);
    ActiveConfigImportGuard
}

pub(super) fn is_config_backup_import_active() -> bool {
    ACTIVE_CONFIG_IMPORTS.load(Ordering::Acquire) > 0
}

const MAX_BACKUP_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ZIP_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_BACKUP_ENTRIES: usize = 2000;
const MAX_MANIFEST_BYTES: u64 = 2 * 1024 * 1024;
const MAX_NSH_STORAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_NSH_STORAGE_KEYS: usize = 2000;
const MAX_CONFIG_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_MARKER_FILE_BYTES: u64 = 4096;

static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy)]
struct BackupLimits {
    max_total_bytes: u64,
    max_zip_bytes: u64,
    max_entries: usize,
    max_manifest_bytes: u64,
    max_nsh_storage_bytes: u64,
    max_nsh_storage_keys: usize,
    max_config_file_bytes: u64,
    max_marker_file_bytes: u64,
}

impl Default for BackupLimits {
    fn default() -> Self {
        Self {
            max_total_bytes: MAX_BACKUP_TOTAL_BYTES,
            max_zip_bytes: MAX_ZIP_ARCHIVE_BYTES,
            max_entries: MAX_BACKUP_ENTRIES,
            max_manifest_bytes: MAX_MANIFEST_BYTES,
            max_nsh_storage_bytes: MAX_NSH_STORAGE_BYTES,
            max_nsh_storage_keys: MAX_NSH_STORAGE_KEYS,
            max_config_file_bytes: MAX_CONFIG_FILE_BYTES,
            max_marker_file_bytes: MAX_MARKER_FILE_BYTES,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct BackupManifest {
    schema_version: u32,
    app_id: String,
    app_version: String,
    created_at_ms: u64,
    include_media: bool,
    files: Vec<String>,
    has_nsh_storage: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BackupPreview {
    pub(super) schema_version: u32,
    pub(super) app_id: String,
    pub(super) app_version: String,
    pub(super) created_at_ms: u64,
    pub(super) file_count: usize,
    pub(super) media_file_count: usize,
    pub(super) has_nsh_storage: bool,
    pub(super) total_bytes: u64,
}

impl BackupPreview {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "schemaVersion": self.schema_version,
            "appId": self.app_id,
            "appVersion": self.app_version,
            "createdAtMs": self.created_at_ms,
            "fileCount": self.file_count,
            "mediaFileCount": self.media_file_count,
            "hasNshStorage": self.has_nsh_storage,
            "totalBytes": self.total_bytes,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ExportSummary {
    pub(super) path: Option<PathBuf>,
    pub(super) file_count: usize,
    pub(super) media_file_count: usize,
    pub(super) has_nsh_storage: bool,
    pub(super) total_bytes: u64,
}

impl ExportSummary {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "path": self.path.as_ref().map(|p| p.display().to_string()),
            "fileCount": self.file_count,
            "mediaFileCount": self.media_file_count,
            "hasNshStorage": self.has_nsh_storage,
            "totalBytes": self.total_bytes,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ImportOutcome {
    pub(super) preview: BackupPreview,
    pub(super) nsh_storage_json: Option<String>,
    pub(super) preferences: Map<String, Value>,
    pub(super) vrm_library: Vec<VrmLibraryEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Manifest,
    NshStorage,
    CoreFile,
    SettingsProfile,
    UserProfile,
    MediaVrm,
    MediaSound,
}

impl EntryKind {
    const fn is_media(self) -> bool {
        matches!(self, Self::MediaVrm | Self::MediaSound)
    }

    const fn is_config_or_media(self) -> bool {
        !matches!(self, Self::Manifest | Self::NshStorage)
    }
}

struct ValidatedFile {
    rel_path: String,
    kind: EntryKind,
    bytes: Vec<u8>,
}

struct ValidatedBackup {
    preview: BackupPreview,
    include_media: bool,
    files: Vec<ValidatedFile>,
    nsh_storage_json: Option<String>,
}

fn now_unix_ms() -> u64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    u64::try_from(millis).unwrap_or(u64::MAX)
}

fn is_safe_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && !segment.contains(['/', '\\', '\0', ':'])
}

fn is_safe_media_subpath(rest: &str) -> bool {
    if rest.is_empty() || rest.starts_with('/') || rest.ends_with('/') {
        return false;
    }
    let mut count = 0usize;
    for segment in rest.split('/') {
        count += 1;
        if count > 16 || !is_safe_segment(segment) || segment.starts_with('.') {
            return false;
        }
        if segment.ends_with(".tmp") || segment.contains(".tmp-") {
            return false;
        }
    }
    count > 0
}

fn is_allowed_top_level_file(name: &str) -> bool {
    CORE_SETTINGS_TOP_LEVEL_FILES.contains(&name) || EXTRA_BACKUP_TOP_LEVEL_FILES.contains(&name)
}

fn is_marker_file(name: &str) -> bool {
    matches!(
        name,
        "steamvr-driver.disabled" | ".migrated-from-slimevr-rust"
    )
}

fn validate_raw_zip_name(raw_name: &str) -> Result<(), String> {
    if raw_name.is_empty() {
        return Err("backup contains an empty entry path".into());
    }
    if raw_name.contains('\0') {
        return Err("backup contains a NUL byte in entry path".into());
    }
    if raw_name.contains('\\') {
        return Err(format!(
            "backup contains disallowed backslash path: {raw_name}"
        ));
    }
    if raw_name.starts_with('/') {
        return Err(format!(
            "backup contains disallowed absolute path: {raw_name}"
        ));
    }
    if raw_name.contains(':') {
        return Err(format!(
            "backup contains disallowed drive or colon path: {raw_name}"
        ));
    }
    let trimmed = raw_name.strip_suffix('/').unwrap_or(raw_name);
    if trimmed.is_empty() {
        return Err(format!("backup contains invalid path: {raw_name}"));
    }
    for segment in trimmed.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(format!(
                "backup contains disallowed path traversal: {raw_name}"
            ));
        }
    }
    Ok(())
}

fn is_allowed_dir_entry(dir_path: &str) -> bool {
    if CORE_PROFILE_SUBDIRS.contains(&dir_path) || MEDIA_SUBDIRS.contains(&dir_path) {
        return true;
    }
    for media_dir in MEDIA_SUBDIRS {
        if let Some(rest) = dir_path.strip_prefix(&format!("{media_dir}/")) {
            return is_safe_media_subpath(rest);
        }
    }
    false
}

fn classify_entry_path(path: &str) -> Result<EntryKind, String> {
    if path == BACKUP_MANIFEST_FILE {
        return Ok(EntryKind::Manifest);
    }
    if path == NSH_STORAGE_FILE {
        return Ok(EntryKind::NshStorage);
    }
    if !path.contains('/') {
        if is_allowed_top_level_file(path) {
            return Ok(EntryKind::CoreFile);
        }
        return Err(format!("backup contains disallowed file path: {path}"));
    }
    if let Some(rest) = path.strip_prefix("settings/") {
        if !rest.contains('/') && is_safe_profile_filename(rest) {
            return Ok(EntryKind::SettingsProfile);
        }
        return Err(format!("backup contains disallowed settings path: {path}"));
    }
    if let Some(rest) = path.strip_prefix("user/") {
        if !rest.contains('/') && is_safe_profile_filename(rest) {
            return Ok(EntryKind::UserProfile);
        }
        return Err(format!(
            "backup contains disallowed user profile path: {path}"
        ));
    }
    if let Some(rest) = path.strip_prefix("vrm_models/") {
        if is_safe_media_subpath(rest) {
            return Ok(EntryKind::MediaVrm);
        }
        return Err(format!("backup contains disallowed media path: {path}"));
    }
    if let Some(rest) = path.strip_prefix("sounds/") {
        if is_safe_media_subpath(rest) {
            return Ok(EntryKind::MediaSound);
        }
        return Err(format!("backup contains disallowed sound path: {path}"));
    }
    Err(format!("backup contains disallowed file path: {path}"))
}

fn register_unique_entry_path(
    path: &str,
    seen_exact: &mut BTreeSet<String>,
    seen_folded: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !seen_exact.insert(path.to_owned()) || !seen_folded.insert(path.to_ascii_lowercase()) {
        return Err(format!("backup contains duplicate entry: {path}"));
    }
    Ok(())
}

fn max_bytes_for_entry(path: &str, kind: EntryKind, remaining: u64, limits: BackupLimits) -> u64 {
    let per_file = match kind {
        EntryKind::Manifest => limits.max_manifest_bytes,
        EntryKind::NshStorage => limits.max_nsh_storage_bytes,
        EntryKind::CoreFile if is_marker_file(path) => limits.max_marker_file_bytes,
        EntryKind::CoreFile | EntryKind::SettingsProfile | EntryKind::UserProfile => {
            limits.max_config_file_bytes
        }
        EntryKind::MediaVrm | EntryKind::MediaSound => limits.max_total_bytes,
    };
    per_file.min(remaining)
}

fn validate_nsh_storage_json(raw: &str, limits: BackupLimits) -> Result<Option<String>, String> {
    if raw.len() as u64 > limits.max_nsh_storage_bytes {
        return Err("NSH storage snapshot exceeds maximum allowed size".into());
    }
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|err| format!("invalid NSH storage snapshot JSON: {err}"))?;
    let Some(map) = parsed.as_object() else {
        return Err("NSH storage snapshot must be a JSON object".into());
    };
    if map.len() > limits.max_nsh_storage_keys {
        return Err(format!(
            "NSH storage snapshot exceeds maximum of {} keys",
            limits.max_nsh_storage_keys
        ));
    }
    let mut normalized = Map::new();
    for (key, value) in map {
        if key.is_empty() || key.len() > 256 || key.contains('\0') {
            return Err(format!("invalid NSH storage key: {key:?}"));
        }
        let Some(text) = value.as_str() else {
            return Err(format!("NSH storage value for '{key}' must be a string"));
        };
        normalized.insert(key.clone(), Value::String(text.to_owned()));
    }
    if normalized.is_empty() {
        return Ok(None);
    }
    let serialized = serde_json::to_string_pretty(&Value::Object(normalized))
        .map_err(|err| format!("failed to serialize NSH storage snapshot: {err}"))?;
    if serialized.len() as u64 > limits.max_nsh_storage_bytes {
        return Err("NSH storage snapshot exceeds maximum allowed size after serialization".into());
    }
    Ok(Some(serialized))
}

fn parse_vrm_index(bytes: &[u8]) -> Result<Vec<VrmLibraryEntry>, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "backup file 'vrm_models/index.json' is not valid UTF-8")?;
    let entries: Vec<VrmLibraryEntry> = serde_json::from_str(text)
        .map_err(|err| format!("invalid vrm_models/index.json in backup: {err}"))?;
    let mut seen_ids = BTreeSet::new();
    for entry in &entries {
        if !is_safe_storage_id(&entry.id) {
            return Err(format!(
                "invalid VRM library entry ID '{}' in backup",
                entry.id
            ));
        }
        if entry.name.trim().is_empty() {
            return Err(format!(
                "VRM library entry '{}' in backup has an empty name",
                entry.id
            ));
        }
        if !seen_ids.insert(entry.id.to_ascii_lowercase()) {
            return Err(format!(
                "duplicate VRM library entry ID '{}' in backup",
                entry.id
            ));
        }
    }
    Ok(entries)
}

fn validate_file_content(path: &str, kind: EntryKind, bytes: &[u8]) -> Result<(), String> {
    match kind {
        EntryKind::Manifest | EntryKind::NshStorage => Ok(()),
        EntryKind::CoreFile => {
            if is_marker_file(path) {
                return Ok(());
            }
            let text = std::str::from_utf8(bytes)
                .map_err(|_| format!("backup file '{path}' is not valid UTF-8"))?;
            match path {
                "global.json" => {
                    GlobalConfig::from_json(text)
                        .map_err(|err| format!("invalid global.json in backup: {err}"))?;
                }
                "devices.json" => {
                    DevicesConfig::from_json(text)
                        .map_err(|err| format!("invalid devices.json in backup: {err}"))?;
                }
                "ui_preferences.json" => {
                    let parsed: Value = serde_json::from_str(text)
                        .map_err(|err| format!("invalid ui_preferences.json in backup: {err}"))?;
                    if !parsed.is_object() {
                        return Err("ui_preferences.json in backup must be a JSON object".into());
                    }
                }
                "overlay.json" | "recording_history.json" => {
                    serde_json::from_str::<Value>(text)
                        .map_err(|err| format!("invalid {path} in backup: {err}"))?;
                }
                "vrconfig.yml" => {}
                _ => return Err(format!("unexpected core file in backup: {path}")),
            }
            Ok(())
        }
        EntryKind::SettingsProfile => {
            let text = std::str::from_utf8(bytes)
                .map_err(|_| format!("backup file '{path}' is not valid UTF-8"))?;
            SettingsProfile::from_json(text)
                .map_err(|err| format!("invalid settings profile '{path}' in backup: {err}"))?;
            Ok(())
        }
        EntryKind::UserProfile => {
            let text = std::str::from_utf8(bytes)
                .map_err(|_| format!("backup file '{path}' is not valid UTF-8"))?;
            UserProfile::from_json(text)
                .map_err(|err| format!("invalid user profile '{path}' in backup: {err}"))?;
            Ok(())
        }
        EntryKind::MediaVrm => {
            if path == "vrm_models/index.json" {
                let _ = parse_vrm_index(bytes)?;
            } else if path.ends_with(".json") {
                let text = std::str::from_utf8(bytes)
                    .map_err(|_| format!("backup file '{path}' is not valid UTF-8"))?;
                serde_json::from_str::<Value>(text)
                    .map_err(|err| format!("invalid JSON file '{path}' in backup: {err}"))?;
            }
            Ok(())
        }
        EntryKind::MediaSound => {
            if path.ends_with(".json") {
                let text = std::str::from_utf8(bytes)
                    .map_err(|_| format!("backup file '{path}' is not valid UTF-8"))?;
                serde_json::from_str::<Value>(text)
                    .map_err(|err| format!("invalid JSON file '{path}' in backup: {err}"))?;
            }
            Ok(())
        }
    }
}

fn validate_global_profile_references<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<(), String> {
    let mut paths = BTreeSet::new();
    let mut global_bytes: Option<&[u8]> = None;
    for (path, bytes) in files {
        paths.insert(path);
        if path == "global.json" {
            global_bytes = Some(bytes);
        }
    }
    let Some(raw) = global_bytes else {
        return Ok(());
    };
    let text = std::str::from_utf8(raw)
        .map_err(|_| "backup file 'global.json' is not valid UTF-8".to_owned())?;
    let parsed_raw: Value = serde_json::from_str(text)
        .map_err(|err| format!("invalid global.json in backup: {err}"))?;
    if let Some(obj) = parsed_raw.as_object() {
        for key in ["selectedSettingsProfile", "selectedUserProfile"] {
            if let Some(raw_name) = obj.get(key).and_then(Value::as_str)
                && !is_safe_segment(raw_name)
            {
                return Err(format!(
                    "backup global.json contains invalid {key}: {raw_name:?}"
                ));
            }
        }
    }
    let global = GlobalConfig::from_json(text)
        .map_err(|err| format!("invalid global.json in backup: {err}"))?;
    let expected_settings = format!("settings/{}.json", global.selected_settings_profile);
    if !paths.contains(expected_settings.as_str()) {
        return Err(format!(
            "backup global.json selects missing settings profile '{expected_settings}'"
        ));
    }
    let expected_user = format!("user/{}.json", global.selected_user_profile);
    if !paths.contains(expected_user.as_str()) {
        return Err(format!(
            "backup global.json selects missing user profile '{expected_user}'"
        ));
    }
    Ok(())
}

fn validate_vrm_index_consistency<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    include_media: bool,
) -> Result<(), String> {
    if !include_media {
        return Ok(());
    }
    let mut paths = BTreeSet::new();
    let mut index_bytes: Option<&[u8]> = None;
    for (path, bytes) in files {
        paths.insert(path);
        if path == "vrm_models/index.json" {
            index_bytes = Some(bytes);
        }
    }
    let Some(raw) = index_bytes else {
        return Ok(());
    };
    let entries = parse_vrm_index(raw)?;
    for entry in entries {
        let expected = format!("vrm_models/{}.json", entry.id);
        if !paths.contains(expected.as_str()) {
            return Err(format!(
                "backup vrm_models/index.json references missing model file '{expected}'"
            ));
        }
    }
    Ok(())
}

fn read_regular_file_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|err| format!("cannot inspect {}: {err}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!("refusing to read symlink {}", path.display()));
    }
    if !meta.is_file() {
        return Err(format!("expected a regular file at {}", path.display()));
    }
    let file =
        fs::File::open(path).map_err(|err| format!("cannot open {}: {err}", path.display()))?;
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file {} exceeds maximum allowed size ({max_bytes} bytes)",
            path.display(),
        ));
    }
    Ok(buf)
}

fn collect_media_tree(
    root: &Path,
    prefix: &str,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let dir_path = root.join(prefix);
    let meta = match fs::symlink_metadata(&dir_path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(format!("cannot inspect {}: {err}", dir_path.display())),
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Ok(());
    }
    let mut stack = vec![(prefix.to_owned(), dir_path)];
    while let Some((rel_dir, abs_dir)) = stack.pop() {
        let entries = fs::read_dir(&abs_dir)
            .map_err(|err| format!("cannot read {}: {err}", abs_dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|err| format!("cannot read {}: {err}", abs_dir.display()))?;
            let file_type = entry
                .file_type()
                .map_err(|err| format!("cannot inspect {}: {err}", entry.path().display()))?;
            if file_type.is_symlink() {
                continue;
            }
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            if !is_safe_segment(name)
                || name.starts_with('.')
                || name.ends_with(".tmp")
                || name.contains(".tmp-")
            {
                continue;
            }
            let rel = format!("{rel_dir}/{name}");
            if file_type.is_dir() {
                if rel.split('/').count() <= 16 {
                    stack.push((rel, entry.path()));
                }
            } else if file_type.is_file() && classify_entry_path(&rel).is_ok() {
                out.push((rel, entry.path()));
            }
        }
    }
    Ok(())
}

fn collect_export_inventory(
    config_dir: &Path,
    include_media: bool,
) -> Result<Vec<(String, PathBuf)>, String> {
    let mut files = Vec::new();

    for &name in CORE_SETTINGS_TOP_LEVEL_FILES
        .iter()
        .chain(EXTRA_BACKUP_TOP_LEVEL_FILES.iter())
    {
        let path = config_dir.join(name);
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_symlink() && meta.is_file() {
            files.push((name.to_owned(), path));
        }
    }

    for &subdir in CORE_PROFILE_SUBDIRS {
        let dir_path = config_dir.join(subdir);
        let Ok(meta) = fs::symlink_metadata(&dir_path) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        let entries = fs::read_dir(&dir_path)
            .map_err(|err| format!("cannot read {}: {err}", dir_path.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|err| format!("cannot read {}: {err}", dir_path.display()))?;
            let file_type = entry
                .file_type()
                .map_err(|err| format!("cannot inspect {}: {err}", entry.path().display()))?;
            if file_type.is_symlink() || !file_type.is_file() {
                continue;
            }
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            if !is_safe_profile_filename(name) {
                continue;
            }
            files.push((format!("{subdir}/{name}"), entry.path()));
        }
    }

    if include_media {
        for &media_dir in MEDIA_SUBDIRS {
            collect_media_tree(config_dir, media_dir, &mut files)?;
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn export_backup_bytes_with_limits(
    config_dir: &Path,
    include_media: bool,
    nsh_storage_json: Option<&str>,
    engine: Option<&EngineHandle>,
    limits: BackupLimits,
) -> Result<(Vec<u8>, ExportSummary), String> {
    let validated_storage = match nsh_storage_json {
        Some(raw) => validate_nsh_storage_json(raw, limits)?,
        None => None,
    };

    let mut seen_exact = BTreeSet::new();
    let mut seen_folded = BTreeSet::new();
    register_unique_entry_path(BACKUP_MANIFEST_FILE, &mut seen_exact, &mut seen_folded)?;
    if validated_storage.is_some() {
        register_unique_entry_path(NSH_STORAGE_FILE, &mut seen_exact, &mut seen_folded)?;
    }

    let (staged, payload_bytes, media_file_count) = {
        let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _persistence_guard = match engine {
            Some(engine) => Some(
                engine
                    .lock_persistence_for_import()
                    .map_err(|err| err.to_string())?,
            ),
            None => None,
        };
        recover_unfinished_import_journals_locked(config_dir)?;
        let _vrm_guard =
            include_media.then(|| VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner()));
        let inventory = collect_export_inventory(config_dir, include_media)?;
        let reserved_entries = 1 + usize::from(validated_storage.is_some());
        if inventory.len() + reserved_entries > limits.max_entries {
            return Err(format!(
                "backup exceeds maximum allowed entry count ({})",
                limits.max_entries
            ));
        }

        let mut payload_bytes = validated_storage.as_ref().map_or(0u64, |s| s.len() as u64);
        if payload_bytes > limits.max_total_bytes {
            return Err("backup exceeds maximum allowed uncompressed size".into());
        }
        let mut staged: Vec<(String, EntryKind, Vec<u8>)> = Vec::with_capacity(inventory.len());
        let mut media_file_count = 0usize;

        for (rel_path, abs_path) in inventory {
            validate_raw_zip_name(&rel_path)?;
            register_unique_entry_path(&rel_path, &mut seen_exact, &mut seen_folded)?;
            let kind = classify_entry_path(&rel_path)?;
            let remaining = limits.max_total_bytes.saturating_sub(payload_bytes);
            let limit = max_bytes_for_entry(&rel_path, kind, remaining, limits);
            let bytes = read_regular_file_bounded(&abs_path, limit)?;
            validate_file_content(&rel_path, kind, &bytes)?;
            payload_bytes = payload_bytes
                .checked_add(bytes.len() as u64)
                .filter(|&sum| sum <= limits.max_total_bytes)
                .ok_or_else(|| "backup exceeds maximum allowed uncompressed size".to_owned())?;
            if kind.is_media() {
                media_file_count += 1;
            }
            staged.push((rel_path, kind, bytes));
        }
        (staged, payload_bytes, media_file_count)
    };

    if staged.is_empty() && validated_storage.is_none() {
        return Err("backup archive contains no restorable configuration files".into());
    }

    validate_global_profile_references(
        staged
            .iter()
            .map(|(path, _, bytes)| (path.as_str(), bytes.as_slice())),
    )?;
    validate_vrm_index_consistency(
        staged
            .iter()
            .map(|(path, _, bytes)| (path.as_str(), bytes.as_slice())),
        include_media,
    )?;

    let manifest = BackupManifest {
        schema_version: BACKUP_SCHEMA_VERSION,
        app_id: env!("DANGOFBT_APP_ID").to_owned(),
        app_version: env!("DANGOFBT_APP_VERSION").to_owned(),
        created_at_ms: now_unix_ms(),
        include_media,
        files: staged.iter().map(|(path, _, _)| path.clone()).collect(),
        has_nsh_storage: validated_storage.is_some(),
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|err| format!("failed to serialize backup manifest: {err}"))?;
    if manifest_bytes.len() as u64 > limits.max_manifest_bytes {
        return Err("backup-manifest.json exceeds maximum allowed size".into());
    }
    payload_bytes
        .checked_add(manifest_bytes.len() as u64)
        .filter(|&sum| sum <= limits.max_total_bytes)
        .ok_or_else(|| "backup exceeds maximum allowed uncompressed size".to_owned())?;

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        writer
            .start_file(BACKUP_MANIFEST_FILE, options)
            .map_err(|err| format!("failed to write backup manifest header: {err}"))?;
        writer
            .write_all(&manifest_bytes)
            .map_err(|err| format!("failed to write backup manifest: {err}"))?;

        if let Some(storage_json) = &validated_storage {
            writer
                .start_file(NSH_STORAGE_FILE, options)
                .map_err(|err| format!("failed to write NSH storage header: {err}"))?;
            writer
                .write_all(storage_json.as_bytes())
                .map_err(|err| format!("failed to write NSH storage snapshot: {err}"))?;
        }

        for (rel_path, _, bytes) in &staged {
            writer
                .start_file(rel_path, options)
                .map_err(|err| format!("failed to add '{rel_path}' to backup: {err}"))?;
            writer
                .write_all(bytes)
                .map_err(|err| format!("failed to write '{rel_path}' to backup: {err}"))?;
        }

        writer
            .finish()
            .map_err(|err| format!("failed to finalize backup archive: {err}"))?;
    }

    let archive_bytes = cursor.into_inner();
    if archive_bytes.len() as u64 > limits.max_zip_bytes {
        return Err(format!(
            "backup archive exceeds maximum allowed size ({} bytes)",
            limits.max_zip_bytes
        ));
    }

    let summary = ExportSummary {
        path: None,
        file_count: staged.len(),
        media_file_count,
        has_nsh_storage: validated_storage.is_some(),
        total_bytes: payload_bytes,
    };
    Ok((archive_bytes, summary))
}

/// Builds a `.zip` configuration backup archive in memory after flushing pending engine saves.
pub(super) fn export_backup_bytes(
    config_dir: &Path,
    include_media: bool,
    nsh_storage_json: Option<&str>,
    engine: Option<&EngineHandle>,
) -> Result<(Vec<u8>, ExportSummary), String> {
    export_backup_bytes_with_limits(
        config_dir,
        include_media,
        nsh_storage_json,
        engine,
        BackupLimits::default(),
    )
}

fn default_backup_destination(config_dir: &Path) -> PathBuf {
    let stamp = format_utc_filename_stamp(SystemTime::now());
    config_dir
        .join("backups")
        .join(format!("dangofbt-backup-{stamp}.zip"))
}

fn write_file_atomically(destination: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|err| format!("cannot create directory {}: {err}", parent.display()))?;
    if fs::symlink_metadata(destination)
        .ok()
        .is_some_and(|meta| meta.file_type().is_symlink())
    {
        return Err(format!(
            "refusing to overwrite symlink {}",
            destination.display()
        ));
    }
    let (temp_path, mut file) = loop {
        let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".dangofbt-backup-{}-{seq}.tmp", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!(
                    "cannot create temporary backup {}: {err}",
                    candidate.display()
                ));
            }
        }
    };
    let result = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            drop(file);
            fs::rename(&temp_path, destination)
        });
    if let Err(err) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(format!(
            "failed to write backup to {}: {err}",
            destination.display()
        ));
    }
    Ok(())
}

/// Builds and atomically writes a `.zip` configuration backup to `destination` (or `<config_dir>/backups/` when `None`).
pub(super) fn export_backup_to_path(
    config_dir: &Path,
    destination: Option<&Path>,
    include_media: bool,
    nsh_storage_json: Option<&str>,
    engine: Option<&EngineHandle>,
) -> Result<ExportSummary, String> {
    let target = match destination {
        Some(path) if !path.as_os_str().is_empty() => path.to_path_buf(),
        _ => default_backup_destination(config_dir),
    };
    let (bytes, mut summary) =
        export_backup_bytes(config_dir, include_media, nsh_storage_json, engine)?;
    write_file_atomically(&target, &bytes)?;
    summary.path = Some(target);
    Ok(summary)
}

fn parse_and_validate_backup_with_limits(
    bytes: &[u8],
    limits: BackupLimits,
) -> Result<ValidatedBackup, String> {
    if bytes.is_empty() {
        return Err("backup archive is empty".into());
    }
    if bytes.len() as u64 > limits.max_zip_bytes {
        return Err(format!(
            "backup archive exceeds maximum allowed size ({} bytes)",
            limits.max_zip_bytes
        ));
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|err| format!("invalid ZIP backup archive: {err}"))?;
    if archive.len() > limits.max_entries {
        return Err(format!(
            "backup archive exceeds maximum of {} entries",
            limits.max_entries
        ));
    }

    let mut seen_exact = BTreeSet::new();
    let mut seen_folded = BTreeSet::new();
    let mut manifest: Option<BackupManifest> = None;
    let mut nsh_storage_json: Option<String> = None;
    let mut files: Vec<ValidatedFile> = Vec::new();
    let mut total_uncompressed: u64 = 0;
    let mut payload_bytes: u64 = 0;
    let mut media_file_count = 0usize;

    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|err| format!("failed reading ZIP entry #{index}: {err}"))?;
        let raw_name = entry
            .name()
            .map_err(|err| format!("invalid ZIP entry name #{index}: {err}"))?
            .into_owned();
        if entry.is_symlink()
            || entry
                .unix_mode()
                .is_some_and(|mode| (mode & 0o170000) == 0o120000)
        {
            return Err(format!("backup archive contains a symlink: {raw_name}"));
        }
        validate_raw_zip_name(&raw_name)?;

        if entry.is_dir() || raw_name.ends_with('/') {
            let dir_path = raw_name.trim_end_matches('/');
            if !is_allowed_dir_entry(dir_path) {
                return Err(format!("backup contains disallowed directory: {raw_name}"));
            }
            continue;
        }

        register_unique_entry_path(&raw_name, &mut seen_exact, &mut seen_folded)?;

        let kind = classify_entry_path(&raw_name)?;
        let remaining = limits.max_total_bytes.saturating_sub(total_uncompressed);
        let limit = max_bytes_for_entry(&raw_name, kind, remaining, limits);

        let mut buf = Vec::new();
        entry
            .take(limit.saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|err| format!("failed to decompress '{raw_name}': {err}"))?;
        if buf.len() as u64 > limit {
            return Err(format!(
                "backup entry '{raw_name}' exceeds maximum allowed uncompressed size"
            ));
        }
        total_uncompressed = total_uncompressed
            .checked_add(buf.len() as u64)
            .filter(|&sum| sum <= limits.max_total_bytes)
            .ok_or_else(|| "backup exceeds maximum allowed uncompressed size".to_owned())?;

        match kind {
            EntryKind::Manifest => {
                let text = std::str::from_utf8(&buf)
                    .map_err(|_| "backup-manifest.json is not valid UTF-8")?;
                let parsed: BackupManifest = serde_json::from_str(text)
                    .map_err(|err| format!("invalid backup-manifest.json: {err}"))?;
                if parsed.schema_version != BACKUP_SCHEMA_VERSION {
                    return Err(format!(
                        "unsupported backup schema version {} (expected {BACKUP_SCHEMA_VERSION})",
                        parsed.schema_version
                    ));
                }
                if parsed.app_id.trim().is_empty() || parsed.app_version.trim().is_empty() {
                    return Err("backup-manifest.json is missing app metadata".into());
                }
                manifest = Some(parsed);
            }
            EntryKind::NshStorage => {
                let text =
                    std::str::from_utf8(&buf).map_err(|_| "nsh-storage.json is not valid UTF-8")?;
                let normalized = validate_nsh_storage_json(text, limits)?;
                if let Some(json_str) = normalized {
                    payload_bytes = payload_bytes.saturating_add(buf.len() as u64);
                    nsh_storage_json = Some(json_str);
                }
            }
            _ => {
                validate_file_content(&raw_name, kind, &buf)?;
                payload_bytes = payload_bytes.saturating_add(buf.len() as u64);
                if kind.is_media() {
                    media_file_count += 1;
                }
                files.push(ValidatedFile {
                    rel_path: raw_name,
                    kind,
                    bytes: buf,
                });
            }
        }
    }

    let manifest =
        manifest.ok_or_else(|| "backup archive is missing backup-manifest.json".to_owned())?;

    if manifest.has_nsh_storage != nsh_storage_json.is_some() {
        return Err("backup-manifest.json does not match nsh-storage.json presence".into());
    }
    if !manifest.include_media && media_file_count > 0 {
        return Err(
            "backup-manifest.json sets includeMedia=false but archive contains media files".into(),
        );
    }

    let mut manifest_files = manifest.files.clone();
    manifest_files.sort();
    let mut actual_files: Vec<String> = files.iter().map(|f| f.rel_path.clone()).collect();
    actual_files.sort();
    if manifest_files != actual_files {
        return Err("backup-manifest.json file list does not match archive contents".into());
    }

    if files.is_empty() && nsh_storage_json.is_none() {
        return Err("backup archive contains no restorable configuration files".into());
    }

    validate_global_profile_references(
        files
            .iter()
            .map(|f| (f.rel_path.as_str(), f.bytes.as_slice())),
    )?;
    validate_vrm_index_consistency(
        files
            .iter()
            .map(|f| (f.rel_path.as_str(), f.bytes.as_slice())),
        manifest.include_media,
    )?;

    let preview = BackupPreview {
        schema_version: manifest.schema_version,
        app_id: manifest.app_id,
        app_version: manifest.app_version,
        created_at_ms: manifest.created_at_ms,
        file_count: files.len(),
        media_file_count,
        has_nsh_storage: nsh_storage_json.is_some(),
        total_bytes: payload_bytes,
    };

    Ok(ValidatedBackup {
        preview,
        include_media: manifest.include_media,
        files,
        nsh_storage_json,
    })
}

fn parse_and_validate_backup(bytes: &[u8]) -> Result<ValidatedBackup, String> {
    parse_and_validate_backup_with_limits(bytes, BackupLimits::default())
}

/// Validates a `.zip` backup in memory and returns preview metadata without writing to disk.
pub(super) fn inspect_backup_bytes(bytes: &[u8]) -> Result<BackupPreview, String> {
    parse_and_validate_backup(bytes).map(|parsed| parsed.preview)
}

/// Validates a `.zip` backup file on disk and returns preview metadata without modifying config.
pub(super) fn inspect_backup_file(path: &Path) -> Result<BackupPreview, String> {
    let bytes = read_regular_file_bounded(path, MAX_ZIP_ARCHIVE_BYTES)?;
    inspect_backup_bytes(&bytes)
}

fn check_safe_destination_path(config_dir: &Path, rel_path: &str) -> Result<(), String> {
    let mut current = config_dir.to_path_buf();
    let parts: Vec<&str> = rel_path.split('/').collect();
    for &dir_segment in &parts[..parts.len() - 1] {
        current.push(dir_segment);
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.is_dir() {
                    return Err(format!(
                        "refusing to write through non-directory or symlink {}",
                        current.display()
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(format!("cannot inspect {}: {err}", current.display())),
        }
    }
    let file_path = current.join(parts[parts.len() - 1]);
    if let Ok(meta) = fs::symlink_metadata(&file_path) {
        if meta.file_type().is_symlink() {
            return Err(format!(
                "refusing to overwrite symlink {}",
                file_path.display()
            ));
        }
        if meta.is_dir() {
            return Err(format!(
                "refusing to overwrite directory {}",
                file_path.display()
            ));
        }
    }
    Ok(())
}

fn is_regular_non_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .ok()
        .is_some_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedRollbackJournal {
    version: u32,
    originals: Vec<String>,
    planned_created_files: Vec<String>,
    planned_created_dirs: Vec<String>,
    committed: bool,
}

fn is_safe_journal_rel_path(rel: &str) -> bool {
    if rel.is_empty()
        || rel.starts_with('/')
        || rel.ends_with('/')
        || rel.contains(['\\', '\0', ':'])
    {
        return false;
    }
    rel.split('/').all(is_safe_segment)
}

fn collect_missing_ancestor_dirs(config_dir: &Path, rel_file: &str, out: &mut BTreeSet<String>) {
    let parts: Vec<&str> = rel_file.split('/').collect();
    if parts.len() <= 1 {
        return;
    }
    let mut current = config_dir.to_path_buf();
    let mut acc = String::new();
    for &segment in &parts[..parts.len() - 1] {
        current.push(segment);
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(segment);
        if matches!(
            fs::symlink_metadata(&current),
            Err(err) if err.kind() == io::ErrorKind::NotFound
        ) {
            out.insert(acc.clone());
        }
    }
}

fn replay_rollback_journal(
    config_dir: &Path,
    journal_dir: &Path,
    meta: &PersistedRollbackJournal,
) -> Result<(), String> {
    if meta.version != ROLLBACK_JOURNAL_VERSION {
        return Err(format!(
            "unsupported rollback journal version {} in {}",
            meta.version,
            journal_dir.display()
        ));
    }
    for rel in meta
        .originals
        .iter()
        .chain(meta.planned_created_files.iter())
        .chain(meta.planned_created_dirs.iter())
    {
        if !is_safe_journal_rel_path(rel) {
            return Err(format!(
                "unsafe path {rel:?} in rollback journal {}",
                journal_dir.display()
            ));
        }
    }

    let original_set: BTreeSet<&str> = meta.originals.iter().map(String::as_str).collect();
    let mut errors = Vec::new();

    for rel in &meta.planned_created_files {
        if original_set.contains(rel.as_str()) {
            continue;
        }
        let target = config_dir.join(rel);
        match fs::symlink_metadata(&target) {
            Ok(m) if !m.file_type().is_symlink() && m.is_file() => {
                if let Err(err) = fs::remove_file(&target) {
                    errors.push(format!("remove {}: {err}", target.display()));
                }
            }
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => errors.push(format!("inspect {}: {err}", target.display())),
        }
    }

    let files_root = journal_dir.join(ROLLBACK_JOURNAL_FILES_DIR);
    for rel in &meta.originals {
        if let Err(err) = check_safe_destination_path(config_dir, rel) {
            errors.push(err);
            continue;
        }
        let src = files_root.join(rel);
        let dst = config_dir.join(rel);
        if let Some(parent) = dst.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            errors.push(format!("recreate {}: {err}", parent.display()));
            continue;
        }
        match fs::read(&src) {
            Ok(bytes) => {
                if let Err(err) = atomic_replace(&dst, &bytes) {
                    errors.push(format!("restore {}: {err}", dst.display()));
                }
            }
            Err(err) => errors.push(format!("read rollback copy {}: {err}", src.display())),
        }
    }

    let mut dirs_deepest_first = meta.planned_created_dirs.clone();
    dirs_deepest_first.sort_by(|a, b| {
        b.split('/')
            .count()
            .cmp(&a.split('/').count())
            .then_with(|| b.cmp(a))
    });
    for rel_dir in dirs_deepest_first {
        let dir = config_dir.join(&rel_dir);
        if fs::symlink_metadata(&dir)
            .ok()
            .is_some_and(|m| !m.file_type().is_symlink() && m.is_dir())
        {
            let _ = fs::remove_dir(&dir);
        }
    }

    if errors.is_empty() {
        // Remove journal.json before deleting files/ so a crash mid-cleanup cannot leave an
        // uncommitted journal pointing at partially deleted rollback copies.
        let _ = fs::remove_file(journal_dir.join(ROLLBACK_JOURNAL_META_FILE));
        let _ = fs::remove_dir_all(journal_dir);
        Ok(())
    } else {
        Err(format!(
            "{} (rollback journal preserved at {})",
            errors.join("; "),
            journal_dir.display()
        ))
    }
}

fn recover_unfinished_import_journals_locked(config_dir: &Path) -> Result<usize, String> {
    let entries = match fs::read_dir(config_dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(err) => return Err(format!("cannot scan {}: {err}", config_dir.display())),
    };
    let mut journal_dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("cannot scan {}: {err}", config_dir.display()))?;
        let file_type = entry
            .file_type()
            .map_err(|err| format!("cannot inspect {}: {err}", entry.path().display()))?;
        if file_type.is_symlink() || !file_type.is_dir() {
            continue;
        }
        let file_name = entry.file_name();
        if let Some(name) = file_name.to_str()
            && name.starts_with(ROLLBACK_JOURNAL_PREFIX)
        {
            journal_dirs.push(entry.path());
        }
    }
    journal_dirs.sort();

    let mut recovered = 0usize;
    for journal_dir in journal_dirs {
        let meta_path = journal_dir.join(ROLLBACK_JOURNAL_META_FILE);
        let raw = match fs::read(&meta_path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                // Crashed before journal.json was persisted (no target files touched) or during
                // final directory cleanup after rollback/commit finished.
                fs::remove_dir_all(&journal_dir).map_err(|rm_err| {
                    format!(
                        "cannot clean up incomplete rollback journal {}: {rm_err}",
                        journal_dir.display()
                    )
                })?;
                recovered += 1;
                continue;
            }
            Err(err) => {
                return Err(format!("cannot read {}: {err}", meta_path.display()));
            }
        };
        let meta: PersistedRollbackJournal = serde_json::from_slice(&raw)
            .map_err(|err| format!("invalid rollback journal {}: {err}", meta_path.display()))?;
        if meta.version != ROLLBACK_JOURNAL_VERSION {
            return Err(format!(
                "unsupported rollback journal version {} in {}",
                meta.version,
                meta_path.display()
            ));
        }
        if meta.committed {
            fs::remove_dir_all(&journal_dir).map_err(|err| {
                format!(
                    "cannot clean up committed rollback journal {}: {err}",
                    journal_dir.display()
                )
            })?;
        } else {
            replay_rollback_journal(config_dir, &journal_dir, &meta)?;
        }
        recovered += 1;
    }
    Ok(recovered)
}

/// Recovers any abandoned `.dangofbt-import-rollback-*` journal directories left by an interrupted
/// backup restore: replays uncommitted journals back to pre-import state and cleans up committed ones.
pub(super) fn recover_unfinished_import_journals(config_dir: &Path) -> Result<usize, String> {
    let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    recover_unfinished_import_journals_locked(config_dir)
}

struct RollbackJournal {
    config_dir: PathBuf,
    journal_dir: PathBuf,
    meta: PersistedRollbackJournal,
}

impl RollbackJournal {
    fn begin(
        config_dir: &Path,
        targets: &BTreeSet<String>,
        extra_planned_dirs: &[&str],
    ) -> Result<Self, String> {
        let journal_dir = loop {
            let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let candidate = config_dir.join(format!(
                "{ROLLBACK_JOURNAL_PREFIX}{}-{seq}",
                std::process::id()
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => {
                    return Err(format!(
                        "cannot create rollback journal {}: {err}",
                        candidate.display()
                    ));
                }
            }
        };

        let files_root = journal_dir.join(ROLLBACK_JOURNAL_FILES_DIR);
        if let Err(err) = fs::create_dir(&files_root) {
            let _ = fs::remove_dir_all(&journal_dir);
            return Err(format!(
                "cannot create rollback files directory {}: {err}",
                files_root.display()
            ));
        }

        let mut originals = Vec::new();
        let mut planned_created_files = Vec::new();
        let mut planned_dirs_set = BTreeSet::new();

        for rel in targets {
            collect_missing_ancestor_dirs(config_dir, rel, &mut planned_dirs_set);
            let src = config_dir.join(rel);
            if !is_regular_non_symlink(&src) {
                planned_created_files.push(rel.clone());
                continue;
            }
            let dst = files_root.join(rel);
            let copy_res = dst
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::copy(&src, &dst).map(|_| ()));
            if let Err(err) = copy_res {
                let _ = fs::remove_dir_all(&journal_dir);
                return Err(format!(
                    "cannot capture rollback copy of {}: {err}",
                    src.display()
                ));
            }
            originals.push(rel.clone());
        }

        for &extra_dir in extra_planned_dirs {
            if matches!(
                fs::symlink_metadata(config_dir.join(extra_dir)),
                Err(err) if err.kind() == io::ErrorKind::NotFound
            ) {
                planned_dirs_set.insert(extra_dir.to_owned());
            }
        }

        let mut planned_created_dirs: Vec<String> = planned_dirs_set.into_iter().collect();
        planned_created_dirs.sort_by(|a, b| {
            a.split('/')
                .count()
                .cmp(&b.split('/').count())
                .then_with(|| a.cmp(b))
        });

        let meta = PersistedRollbackJournal {
            version: ROLLBACK_JOURNAL_VERSION,
            originals,
            planned_created_files,
            planned_created_dirs,
            committed: false,
        };
        let meta_bytes = serde_json::to_vec_pretty(&meta).map_err(|err| {
            let _ = fs::remove_dir_all(&journal_dir);
            format!("cannot serialize rollback journal: {err}")
        })?;
        if let Err(err) = atomic_replace(&journal_dir.join(ROLLBACK_JOURNAL_META_FILE), &meta_bytes)
        {
            let _ = fs::remove_dir_all(&journal_dir);
            return Err(format!(
                "cannot persist rollback journal {}: {err}",
                journal_dir.display()
            ));
        }

        Ok(Self {
            config_dir: config_dir.to_path_buf(),
            journal_dir,
            meta,
        })
    }

    fn ensure_destination_parent(&mut self, rel_path: &str) -> Result<PathBuf, String> {
        let mut current = self.config_dir.clone();
        let parts: Vec<&str> = rel_path.split('/').collect();
        for &dir_segment in &parts[..parts.len() - 1] {
            current.push(dir_segment);
            match fs::symlink_metadata(&current) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() || !meta.is_dir() {
                        return Err(format!(
                            "refusing to write through non-directory or symlink {}",
                            current.display()
                        ));
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::NotFound => {
                    fs::create_dir(&current)
                        .map_err(|err| format!("cannot create {}: {err}", current.display()))?;
                }
                Err(err) => {
                    return Err(format!("cannot inspect {}: {err}", current.display()));
                }
            }
        }
        let file_path = current.join(parts[parts.len() - 1]);
        if let Ok(meta) = fs::symlink_metadata(&file_path) {
            if meta.file_type().is_symlink() {
                return Err(format!(
                    "refusing to overwrite symlink {}",
                    file_path.display()
                ));
            }
            if meta.is_dir() {
                return Err(format!(
                    "refusing to overwrite directory {}",
                    file_path.display()
                ));
            }
        }
        Ok(file_path)
    }

    fn rollback(self) -> Result<(), String> {
        replay_rollback_journal(&self.config_dir, &self.journal_dir, &self.meta)
    }

    fn commit(mut self) {
        self.meta.committed = true;
        let meta_path = self.journal_dir.join(ROLLBACK_JOURNAL_META_FILE);
        match serde_json::to_vec_pretty(&self.meta)
            .ok()
            .and_then(|bytes| atomic_replace(&meta_path, &bytes).ok())
        {
            Some(()) => {}
            None => {
                // Ensure a crash before remove_dir_all cannot mistakenly revert a committed import.
                let _ = fs::remove_file(&meta_path);
            }
        }
        let _ = fs::remove_dir_all(&self.journal_dir);
    }
}

fn file_touches_engine_config(file: &ValidatedFile) -> bool {
    matches!(
        file.kind,
        EntryKind::SettingsProfile | EntryKind::UserProfile
    ) || matches!(
        file.rel_path.as_str(),
        "global.json" | "devices.json" | "vrconfig.yml"
    )
}

fn collect_stale_managed_files(
    config_dir: &Path,
    validated: &ValidatedBackup,
    touches_engine_config: bool,
) -> Result<Vec<String>, String> {
    let backup_paths: BTreeSet<&str> = validated
        .files
        .iter()
        .map(|f| f.rel_path.as_str())
        .collect();
    let has_global = backup_paths.contains("global.json");
    let reconcile_top_level = touches_engine_config;
    let reconcile_settings = has_global
        || validated
            .files
            .iter()
            .any(|f| f.kind == EntryKind::SettingsProfile);
    let reconcile_user = has_global
        || validated
            .files
            .iter()
            .any(|f| f.kind == EntryKind::UserProfile);

    let mut stale = BTreeSet::new();

    if reconcile_top_level {
        for &name in CORE_SETTINGS_TOP_LEVEL_FILES
            .iter()
            .chain(EXTRA_BACKUP_TOP_LEVEL_FILES.iter())
        {
            if !backup_paths.contains(name) && is_regular_non_symlink(&config_dir.join(name)) {
                stale.insert(name.to_owned());
            }
        }
        for bak in ["global.json.bak", "devices.json.bak"] {
            if is_regular_non_symlink(&config_dir.join(bak)) {
                stale.insert(bak.to_owned());
            }
        }
    } else {
        for name in ["global.json", "devices.json"] {
            if backup_paths.contains(name) {
                let bak = format!("{name}.bak");
                if is_regular_non_symlink(&config_dir.join(&bak)) {
                    stale.insert(bak);
                }
            }
        }
    }

    for (reconcile, subdir) in [(reconcile_settings, "settings"), (reconcile_user, "user")] {
        let dir_path = config_dir.join(subdir);
        let Ok(meta) = fs::symlink_metadata(&dir_path) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        let entries = fs::read_dir(&dir_path)
            .map_err(|err| format!("cannot read {}: {err}", dir_path.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|err| format!("cannot read {}: {err}", dir_path.display()))?;
            let file_type = entry
                .file_type()
                .map_err(|err| format!("cannot inspect {}: {err}", entry.path().display()))?;
            if file_type.is_symlink() || !file_type.is_file() {
                continue;
            }
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            let rel = format!("{subdir}/{name}");
            if reconcile && is_safe_profile_filename(name) && !backup_paths.contains(rel.as_str()) {
                stale.insert(rel);
            } else if let Some(base) = name.strip_suffix(".bak")
                && is_safe_profile_filename(base)
                && (reconcile || backup_paths.contains(format!("{subdir}/{base}").as_str()))
            {
                stale.insert(rel);
            }
        }
    }

    if validated.include_media {
        let mut media_files = Vec::new();
        for &media_dir in MEDIA_SUBDIRS {
            collect_media_tree(config_dir, media_dir, &mut media_files)?;
        }
        for (rel, _) in media_files {
            if !backup_paths.contains(rel.as_str()) {
                stale.insert(rel);
            }
        }
    }

    Ok(stale.into_iter().collect())
}

fn prune_empty_media_dirs(config_dir: &Path) {
    for &media_dir in MEDIA_SUBDIRS {
        let root = config_dir.join(media_dir);
        let Ok(meta) = fs::symlink_metadata(&root) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        let mut dirs = Vec::new();
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            dirs.push(dir.clone());
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                if let Ok(ft) = entry.file_type()
                    && !ft.is_symlink()
                    && ft.is_dir()
                {
                    stack.push(entry.path());
                }
            }
        }
        for dir in dirs.into_iter().rev() {
            let _ = fs::remove_dir(&dir);
        }
    }
}

fn load_valid_vrm_library_and_contents(
    store: &ConfigStore,
) -> (Vec<VrmLibraryEntry>, BTreeMap<String, String>) {
    let entries = load_vrm_library(store);
    let dir = vrm_library_dir(store);
    let mut valid_entries = Vec::with_capacity(entries.len());
    let mut contents = BTreeMap::new();
    for entry in entries {
        let path = dir.join(format!("{}.json", entry.id));
        if !is_regular_non_symlink(&path) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        contents.insert(entry.id.clone(), raw);
        valid_entries.push(entry);
    }
    (valid_entries, contents)
}

fn reconcile_media_preferences(
    store: &ConfigStore,
    preferences: &mut Map<String, Value>,
) -> Result<(bool, Vec<VrmLibraryEntry>), String> {
    let mut changed = false;

    // 1. Reconcile `customSounds` against actual regular files in `<config_dir>/sounds/`.
    let sounds_dir = custom_sounds_dir(store);
    if let Some(sounds_obj) = preferences
        .get_mut("customSounds")
        .and_then(Value::as_object_mut)
    {
        let before_len = sounds_obj.len();
        sounds_obj.retain(|slot, entry| {
            let valid_slot =
                CUSTOM_SOUND_SLOTS.contains(&slot.as_str()) || slot == LEGACY_CHIME_SLOT;
            if !valid_slot {
                return false;
            }
            let Some(stored_file) = entry.get("storedFile").and_then(Value::as_str) else {
                return false;
            };
            is_valid_slot_sound_filename(slot, stored_file)
                && is_regular_non_symlink(&sounds_dir.join(stored_file))
        });
        if sounds_obj.len() != before_len {
            changed = true;
        }
    }

    // 2. Reconcile `vmcAvatarIds` & `vmcAvatarNames` against actual settings profiles and VRM files on disk.
    let (vrm_library, vrm_contents) = load_valid_vrm_library_and_contents(store);
    let settings_profiles = store
        .load_settings_profiles()
        .map_err(|err| err.to_string())?;

    if let Some(ids_obj) = preferences
        .get_mut("vmcAvatarIds")
        .and_then(Value::as_object_mut)
    {
        let before_len = ids_obj.len();
        ids_obj.retain(|profile_name, id_val| {
            let Some(id) = id_val.as_str() else {
                return false;
            };
            let Some(profile) = settings_profiles.get(profile_name) else {
                return false;
            };
            let Some(profile_vrm) = profile.vmc_vrm_json() else {
                return false;
            };
            vrm_contents
                .get(id)
                .is_some_and(|disk_vrm| disk_vrm == profile_vrm)
        });
        if ids_obj.len() != before_len {
            changed = true;
        }
    }

    if let Some(names_obj) = preferences
        .get_mut("vmcAvatarNames")
        .and_then(Value::as_object_mut)
    {
        let before_len = names_obj.len();
        names_obj.retain(|profile_name, name_val| {
            name_val.as_str().is_some_and(|s| !s.trim().is_empty())
                && settings_profiles
                    .get(profile_name)
                    .is_some_and(|profile| profile.vmc_vrm_json().is_some())
        });
        if names_obj.len() != before_len {
            changed = true;
        }
    }

    Ok((changed, vrm_library))
}

fn reload_live_engine_from_disk(
    config_dir: &Path,
    engine: &EngineHandle,
    persistence_guard: Option<&PersistenceLockGuard>,
) -> Result<(), String> {
    let store = ConfigStore::new(config_dir);
    let restored = store.load().map_err(|err| err.to_string())?;
    let mut extra_settings_profiles = store
        .load_settings_profiles()
        .map_err(|err| err.to_string())?;
    extra_settings_profiles.remove(&restored.global().selected_settings_profile);
    let mut extra_user_profiles = store.load_user_profiles().map_err(|err| err.to_string())?;
    extra_user_profiles.remove(&restored.global().selected_user_profile);

    let payload = ImportedConfigPayload {
        global: restored.global().clone(),
        active_settings: restored.settings().clone(),
        active_user: restored.user().clone(),
        devices: restored.devices().clone(),
        extra_settings_profiles,
        extra_user_profiles,
        replace_catalog: true,
    };
    if let Some(guard) = persistence_guard {
        engine
            .import_config_locked(guard, payload)
            .map_err(|err| err.to_string())
    } else {
        engine.import_config(payload).map_err(|err| err.to_string())
    }
}

fn import_backup_bytes_with<W, A>(
    config_dir: &Path,
    bytes: &[u8],
    engine: Option<&EngineHandle>,
    mut write_file: W,
    apply_engine: A,
) -> Result<ImportOutcome, String>
where
    W: FnMut(&str, &Path, &[u8]) -> Result<(), String>,
    A: FnOnce(
        &Path,
        Option<&EngineHandle>,
        Option<&PersistenceLockGuard>,
        bool,
    ) -> Result<(), String>,
{
    let validated = parse_and_validate_backup(bytes)?;

    let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let persistence_guard = match engine {
        Some(engine) => Some(
            engine
                .lock_persistence_for_import()
                .map_err(|err| err.to_string())?,
        ),
        None => None,
    };
    recover_unfinished_import_journals_locked(config_dir)?;

    fs::create_dir_all(config_dir)
        .map_err(|err| format!("cannot create {}: {err}", config_dir.display()))?;

    for file in &validated.files {
        debug_assert!(file.kind.is_config_or_media());
        check_safe_destination_path(config_dir, &file.rel_path)?;
    }

    snapshot(config_dir)?;

    let _vrm_guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let touches_engine_config = validated.files.iter().any(file_touches_engine_config);
    let stale_files = collect_stale_managed_files(config_dir, &validated, touches_engine_config)?;

    let mut journal_targets = BTreeSet::new();
    for file in &validated.files {
        journal_targets.insert(file.rel_path.clone());
        if matches!(
            file.kind,
            EntryKind::SettingsProfile | EntryKind::UserProfile
        ) || matches!(file.rel_path.as_str(), "global.json" | "devices.json")
        {
            journal_targets.insert(format!("{}.bak", file.rel_path));
        }
    }
    for rel in &stale_files {
        journal_targets.insert(rel.clone());
    }
    journal_targets.insert("ui_preferences.json".to_owned());
    if touches_engine_config {
        // ConfigStore::load() and engine reload may create/update default documents & .bak files
        // when global.json or devices.json is absent from a partial backup archive.
        for default_file in [
            "global.json",
            "global.json.bak",
            "devices.json",
            "devices.json.bak",
            "settings/default.json",
            "settings/default.json.bak",
            "user/default.json",
            "user/default.json.bak",
        ] {
            journal_targets.insert(default_file.to_owned());
        }
    } else {
        for bak in ["global.json.bak", "devices.json.bak"] {
            journal_targets.insert(bak.to_owned());
        }
    }
    let extra_planned_dirs: &[&str] = if touches_engine_config {
        CORE_PROFILE_SUBDIRS
    } else {
        &[]
    };

    let mut journal = RollbackJournal::begin(config_dir, &journal_targets, extra_planned_dirs)?;

    let apply_result = (|| -> Result<(Map<String, Value>, Vec<VrmLibraryEntry>), String> {
        // Delete stale managed files before writing so case-only renames on case-insensitive
        // filesystems adopt the backup's exact casing without clobbering newly written files.
        for rel in &stale_files {
            let target = config_dir.join(rel);
            match fs::remove_file(&target) {
                Ok(()) => {}
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(format!(
                        "failed to remove stale {}: {err}",
                        target.display()
                    ));
                }
            }
        }
        if validated.include_media {
            prune_empty_media_dirs(config_dir);
        }

        for file in &validated.files {
            let dest = journal.ensure_destination_parent(&file.rel_path)?;
            write_file(&file.rel_path, &dest, &file.bytes)?;
        }

        let store = ConfigStore::new(config_dir);
        let (mut preferences, should_persist) = load_preferences_and_sync(&store);
        let (media_reconciled, vrm_library) =
            reconcile_media_preferences(&store, &mut preferences)?;
        if should_persist || media_reconciled {
            let json = serde_json::to_vec_pretty(&preferences)
                .map_err(|err| format!("failed to serialize UI preferences: {err}"))?;
            store
                .save_ui_preferences(&json)
                .map_err(|err| err.to_string())?;
        }

        apply_engine(
            config_dir,
            engine,
            persistence_guard.as_ref(),
            touches_engine_config,
        )?;
        if touches_engine_config
            && let Ok(Some(raw)) = store.load_ui_preferences()
            && let Ok(serde_json::Value::Object(ref map)) = serde_json::from_str(&raw)
            && map.get("gameOffsetsDevMigrationNotice") == Some(&serde_json::Value::Bool(true))
        {
            preferences.insert(
                "gameOffsetsDevMigrationNotice".to_owned(),
                serde_json::Value::Bool(true),
            );
        }
        Ok((preferences, vrm_library))
    })();

    match apply_result {
        Ok((preferences, vrm_library)) => {
            journal.commit();
            if touches_engine_config && let Some(engine) = engine {
                engine.push_log(
                    LogLevel::Info,
                    "config-backup",
                    format!(
                        "Restored configuration backup ({} files, {} media files)",
                        validated.preview.file_count, validated.preview.media_file_count,
                    ),
                );
            }
            Ok(ImportOutcome {
                preview: validated.preview,
                nsh_storage_json: validated.nsh_storage_json,
                preferences,
                vrm_library,
            })
        }
        Err(err) => match journal.rollback() {
            Ok(()) => Err(err),
            Err(rollback_err) => Err(format!("{err}; rollback failed: {rollback_err}")),
        },
    }
}

/// Validates a `.zip` backup completely, flushes pending saves, captures a full rollback journal,
/// writes and reconciles all allowlisted files atomically into `config_dir`, reconciles media
/// preferences, and reloads the live engine when attached. Any failure restores pre-import state.
pub(super) fn import_backup_bytes(
    config_dir: &Path,
    bytes: &[u8],
    engine: Option<&EngineHandle>,
) -> Result<ImportOutcome, String> {
    import_backup_bytes_with(
        config_dir,
        bytes,
        engine,
        |_, dest, data| atomic_replace(dest, data).map_err(|err| err.to_string()),
        |dir, engine, guard, touches_engine_config| {
            if touches_engine_config && let Some(engine) = engine {
                reload_live_engine_from_disk(dir, engine, guard)?;
            }
            Ok(())
        },
    )
}

/// Reads a `.zip` backup file from disk and applies it via [`import_backup_bytes`].
pub(super) fn import_backup_file(
    config_dir: &Path,
    path: &Path,
    engine: Option<&EngineHandle>,
) -> Result<ImportOutcome, String> {
    let bytes = read_regular_file_bounded(path, MAX_ZIP_ARCHIVE_BYTES)?;
    import_backup_bytes(config_dir, &bytes, engine)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nsh_exports::tests::TestConfigDir;
    use dangofbt_domain::Command;
    use dangofbt_host::{HostOptions, RunningServer};

    fn build_custom_zip(entries: &[(&str, &[u8], Option<u32>)]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            for &(name, data, unix_mode) in entries {
                let mut opts =
                    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
                if let Some(mode) = unix_mode {
                    opts = opts.unix_permissions(mode);
                }
                writer.start_file(name, opts).unwrap();
                writer.write_all(data).unwrap();
            }
            writer.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn valid_manifest_with_media(
        files: &[&str],
        include_media: bool,
        has_nsh_storage: bool,
    ) -> Vec<u8> {
        serde_json::to_vec_pretty(&BackupManifest {
            schema_version: BACKUP_SCHEMA_VERSION,
            app_id: env!("DANGOFBT_APP_ID").to_owned(),
            app_version: env!("DANGOFBT_APP_VERSION").to_owned(),
            created_at_ms: 1_735_592_000_000,
            include_media,
            files: files.iter().map(|s| (*s).to_owned()).collect(),
            has_nsh_storage,
        })
        .unwrap()
    }

    fn valid_manifest(files: &[&str], has_nsh_storage: bool) -> Vec<u8> {
        valid_manifest_with_media(files, false, has_nsh_storage)
    }

    fn seed_rich_config_dir(dir: &Path) {
        let store = ConfigStore::new(dir);
        let snap = store.load().unwrap();
        store.save(&snap).unwrap();
        store.create_settings_profile("VR").unwrap();
        store.create_user_profile("Guest").unwrap();
        store
            .save_ui_preferences(br#"{"themeId":"sakura-light","locale":"ja"}"#)
            .unwrap();
        store
            .save_overlay_preferences(br#"{"distance":1.25}"#)
            .unwrap();
        fs::write(dir.join("vrconfig.yml"), "version: 15\n").unwrap();
        fs::write(dir.join("recording_history.json"), "[]").unwrap();
        fs::write(dir.join("steamvr-driver.disabled"), "1").unwrap();
        fs::write(dir.join(".migrated-from-slimevr-rust"), "1").unwrap();

        // Media
        fs::create_dir_all(dir.join("vrm_models")).unwrap();
        fs::write(
            dir.join("vrm_models/index.json"),
            r#"[{"id":"vrm_1","name":"Dango","addedUnixSecs":1700000000}]"#,
        )
        .unwrap();
        fs::write(dir.join("vrm_models/vrm_1.json"), r#"{"nodes":[]}"#).unwrap();
        fs::create_dir_all(dir.join("sounds")).unwrap();
        fs::write(dir.join("sounds/chime-123.wav"), b"RIFF0000WAVEfmt ").unwrap();

        // Must ALWAYS be excluded
        fs::create_dir_all(dir.join("logs")).unwrap();
        fs::write(dir.join("logs/server.log"), "noisy log").unwrap();
        fs::create_dir_all(dir.join("updates")).unwrap();
        fs::write(dir.join("updates/pending.nshpkg"), "binary").unwrap();
        fs::create_dir_all(dir.join("channel-backups/old")).unwrap();
        fs::write(dir.join("channel-backups/old/global.json"), "{}").unwrap();
        fs::create_dir_all(dir.join("bindings-provider")).unwrap();
        fs::write(dir.join("bindings-provider/state.json"), "{}").unwrap();
        fs::create_dir_all(dir.join("backups")).unwrap();
        fs::write(dir.join("backups/old.zip"), "PK").unwrap();
        fs::write(dir.join("session_handoff.json"), r#"{"version":1}"#).unwrap();
        fs::write(dir.join("announcements-cache.json"), "{}").unwrap();
        fs::write(dir.join("announcements-state.json"), "{}").unwrap();
        fs::write(dir.join("steamvr-app.vrmanifest"), "{}").unwrap();
        fs::write(dir.join("settings/default.json.bak"), "{}").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = dir.join("outside-secret.txt");
            fs::write(&outside, "secret").unwrap();
            let _ = symlink(&outside, dir.join("sounds/link.wav"));
            let _ = symlink(&outside, dir.join("settings/linked.json"));
        }
    }

    #[test]
    fn round_trip_without_media_excludes_transient_dirs_and_preserves_nsh_storage() {
        let src = TestConfigDir::new();
        seed_rich_config_dir(&src.0);

        let storage_in =
            r#"{"dangofbt.announcements.readIds":"{\"schemaVersion\":1,\"readIds\":[\"a1\"]}"}"#;
        let (bytes, summary) = export_backup_bytes(&src.0, false, Some(storage_in), None).unwrap();
        assert_eq!(summary.media_file_count, 0);
        assert!(summary.has_nsh_storage);

        let preview = inspect_backup_bytes(&bytes).unwrap();
        assert_eq!(preview.schema_version, BACKUP_SCHEMA_VERSION);
        assert_eq!(preview.media_file_count, 0);
        assert!(preview.has_nsh_storage);
        assert_eq!(preview.file_count, summary.file_count);

        // Verify excluded paths are absent from the ZIP.
        let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let names: BTreeSet<String> = (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
            .collect();
        for expected in [
            "backup-manifest.json",
            "nsh-storage.json",
            "global.json",
            "devices.json",
            "ui_preferences.json",
            "overlay.json",
            "vrconfig.yml",
            "recording_history.json",
            "steamvr-driver.disabled",
            ".migrated-from-slimevr-rust",
            "settings/default.json",
            "settings/VR.json",
            "user/default.json",
            "user/Guest.json",
        ] {
            assert!(names.contains(expected), "missing {expected} in {names:?}");
        }
        for forbidden in [
            "logs/server.log",
            "updates/pending.nshpkg",
            "channel-backups/old/global.json",
            "bindings-provider/state.json",
            "backups/old.zip",
            "session_handoff.json",
            "announcements-cache.json",
            "announcements-state.json",
            "steamvr-app.vrmanifest",
            "settings/default.json.bak",
            "settings/linked.json",
            "vrm_models/index.json",
            "sounds/chime-123.wav",
            "sounds/link.wav",
        ] {
            assert!(
                !names.contains(forbidden),
                "unexpectedly included {forbidden}"
            );
        }

        // Import into a pre-populated target and confirm pre-import safety snapshot + restored data.
        let dst = TestConfigDir::new();
        let dst_store = ConfigStore::new(&dst.0);
        let original = dst_store.load().unwrap();
        dst_store.save(&original).unwrap();
        dst_store
            .save_ui_preferences(br#"{"themeId":"dango-dark","locale":"en"}"#)
            .unwrap();
        // Existing destination media must stay untouched when include_media == false.
        fs::create_dir_all(dst.0.join("vrm_models")).unwrap();
        fs::write(
            dst.0.join("vrm_models/index.json"),
            r#"[{"id":"keep_vrm","name":"Keep","addedUnixSecs":1}]"#,
        )
        .unwrap();
        fs::write(dst.0.join("vrm_models/keep_vrm.json"), r#"{"nodes":[]}"#).unwrap();
        fs::create_dir_all(dst.0.join("sounds")).unwrap();
        fs::write(dst.0.join("sounds/chime-999.wav"), b"RIFF0000WAVEfmt ").unwrap();

        let outcome = import_backup_bytes(&dst.0, &bytes, None).unwrap();
        assert_eq!(outcome.preview.file_count, preview.file_count);
        assert!(outcome.nsh_storage_json.is_some());
        let restored_storage: Value =
            serde_json::from_str(outcome.nsh_storage_json.as_deref().unwrap()).unwrap();
        assert!(restored_storage["dangofbt.announcements.readIds"].is_string());

        // Restored normalized preferences match source.
        assert_eq!(outcome.preferences["themeId"], json!("sakura-light"));
        assert_eq!(outcome.preferences["locale"], json!("ja"));
        let disk_prefs: Value =
            serde_json::from_str(&fs::read_to_string(dst.0.join("ui_preferences.json")).unwrap())
                .unwrap();
        assert_eq!(disk_prefs["themeId"], json!("sakura-light"));
        assert_eq!(disk_prefs["locale"], json!("ja"));

        assert!(dst.0.join("settings/VR.json").is_file());
        assert!(dst.0.join("user/Guest.json").is_file());
        assert!(dst.0.join("steamvr-driver.disabled").is_file());
        assert!(dst.0.join(".migrated-from-slimevr-rust").is_file());

        // Destination media preserved untouched because include_media == false.
        assert!(dst.0.join("vrm_models/keep_vrm.json").is_file());
        assert_eq!(
            fs::read(dst.0.join("sounds/chime-999.wav")).unwrap(),
            b"RIFF0000WAVEfmt "
        );
        assert_eq!(outcome.vrm_library.len(), 1);
        assert_eq!(outcome.vrm_library[0].id, "keep_vrm");

        // Automatic pre-import safety snapshot preserved previous preferences!
        let snapshot_dir = fs::read_dir(dst.0.join("channel-backups"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read_to_string(snapshot_dir.join("ui_preferences.json")).unwrap(),
            r#"{"themeId":"dango-dark","locale":"en"}"#
        );
    }

    #[test]
    fn round_trip_with_media_reconciles_stale_media_and_profiles_and_writes_atomically() {
        let src = TestConfigDir::new();
        seed_rich_config_dir(&src.0);

        let export_path = src.0.join("exports/my-backup.zip");
        let summary = export_backup_to_path(&src.0, Some(&export_path), true, None, None).unwrap();
        assert_eq!(summary.path.as_deref(), Some(export_path.as_path()));
        assert_eq!(summary.media_file_count, 3);
        assert!(!summary.has_nsh_storage);
        assert!(export_path.is_file());

        // No temporary files left behind.
        let export_entries: Vec<_> = fs::read_dir(export_path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(export_entries, vec!["my-backup.zip"]);

        // Default destination writes to <config_dir>/backups/.
        let default_summary = export_backup_to_path(&src.0, None, false, None, None).unwrap();
        let saved = default_summary.path.unwrap();
        assert!(saved.starts_with(src.0.join("backups")));
        assert!(saved.is_file());

        let preview = inspect_backup_file(&export_path).unwrap();
        assert_eq!(preview.media_file_count, 3);

        // Pre-populate destination with stale profiles and stale media that are NOT in the backup.
        let dst = TestConfigDir::new();
        let dst_store = ConfigStore::new(&dst.0);
        dst_store.load().unwrap();
        dst_store.create_settings_profile("StaleSettings").unwrap();
        dst_store.create_user_profile("StaleUser").unwrap();
        fs::create_dir_all(dst.0.join("vrm_models")).unwrap();
        fs::write(dst.0.join("vrm_models/stale_vrm.json"), r#"{"nodes":[]}"#).unwrap();
        fs::create_dir_all(dst.0.join("sounds")).unwrap();
        fs::write(dst.0.join("sounds/stale.wav"), b"RIFF0000WAVEfmt ").unwrap();

        let outcome = import_backup_file(&dst.0, &export_path, None).unwrap();
        assert_eq!(outcome.preview.media_file_count, 3);
        assert_eq!(
            fs::read(dst.0.join("sounds/chime-123.wav")).unwrap(),
            b"RIFF0000WAVEfmt "
        );
        assert!(dst.0.join("vrm_models/index.json").is_file());
        assert!(dst.0.join("vrm_models/vrm_1.json").is_file());
        assert!(!dst.0.join("sounds/link.wav").exists());
        // Stale destination-only profiles and media were removed cleanly.
        assert!(!dst.0.join("settings/StaleSettings.json").exists());
        assert!(!dst.0.join("user/StaleUser.json").exists());
        assert!(!dst.0.join("vrm_models/stale_vrm.json").exists());
        assert!(!dst.0.join("sounds/stale.wav").exists());
    }

    #[test]
    fn mid_import_write_failure_and_engine_apply_failure_roll_back_every_file_byte_for_byte() {
        let src = TestConfigDir::new();
        seed_rich_config_dir(&src.0);
        let (backup_bytes, _) = export_backup_bytes(&src.0, true, None, None).unwrap();

        for fail_mode in ["mid_write", "engine_apply"] {
            let dst = TestConfigDir::new();
            let dst_store = ConfigStore::new(&dst.0);
            let snap = dst_store.load().unwrap();
            dst_store.save(&snap).unwrap();
            dst_store.create_settings_profile("OriginalOnly").unwrap();
            dst_store.create_user_profile("OriginalUser").unwrap();
            dst_store
                .save_ui_preferences(br#"{"themeId":"oled","locale":"en"}"#)
                .unwrap();
            fs::write(dst.0.join("recording_history.json"), r#"[{"id":"orig"}]"#).unwrap();
            fs::write(dst.0.join("steamvr-driver.disabled"), b"orig-disabled").unwrap();
            fs::write(dst.0.join(".migrated-from-slimevr-rust"), b"orig-migrated").unwrap();
            fs::create_dir_all(dst.0.join("vrm_models")).unwrap();
            fs::write(
                dst.0.join("vrm_models/index.json"),
                r#"[{"id":"orig_vrm","name":"Original","addedUnixSecs":42}]"#,
            )
            .unwrap();
            fs::write(
                dst.0.join("vrm_models/orig_vrm.json"),
                br#"{"nodes":[{"orig":true}]}"#,
            )
            .unwrap();
            fs::create_dir_all(dst.0.join("sounds")).unwrap();
            fs::write(dst.0.join("sounds/orig-1.wav"), b"ORIGINAL_WAV_BYTES").unwrap();

            let tracked_originals = [
                "global.json",
                "devices.json",
                "ui_preferences.json",
                "recording_history.json",
                "steamvr-driver.disabled",
                ".migrated-from-slimevr-rust",
                "settings/default.json",
                "settings/OriginalOnly.json",
                "user/default.json",
                "user/OriginalUser.json",
                "vrm_models/index.json",
                "vrm_models/orig_vrm.json",
                "sounds/orig-1.wav",
            ];
            let before: BTreeMap<&str, Vec<u8>> = tracked_originals
                .iter()
                .map(|&rel| (rel, fs::read(dst.0.join(rel)).unwrap()))
                .collect();

            let mut write_count = 0usize;
            let err = import_backup_bytes_with(
                &dst.0,
                &backup_bytes,
                None,
                |_, dest, data| {
                    write_count += 1;
                    if fail_mode == "mid_write" && write_count == 4 {
                        return Err("simulated disk full mid-import".into());
                    }
                    atomic_replace(dest, data).map_err(|e| e.to_string())
                },
                |_, _, _, _| {
                    if fail_mode == "engine_apply" {
                        return Err("simulated engine reload failure".into());
                    }
                    Ok(())
                },
            )
            .unwrap_err();
            assert!(
                err.contains("simulated"),
                "mode={fail_mode}: unexpected error: {err}"
            );

            // Every original file (including deleted profiles, media, and markers) matches byte-for-byte!
            for (rel, expected) in &before {
                assert_eq!(
                    fs::read(dst.0.join(rel)).unwrap(),
                    *expected,
                    "mode={fail_mode}: file {rel} was not restored byte-for-byte"
                );
            }
            // Newly introduced files from the backup must not linger after rollback.
            for added in [
                "settings/VR.json",
                "user/Guest.json",
                "overlay.json",
                "vrconfig.yml",
                "vrm_models/vrm_1.json",
                "sounds/chime-123.wav",
            ] {
                assert!(
                    !dst.0.join(added).exists(),
                    "mode={fail_mode}: newly created {added} was not rolled back"
                );
            }
            // Rollback journal temp directory must be cleaned up.
            for entry in fs::read_dir(&dst.0).unwrap() {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                assert!(
                    !name.starts_with(".dangofbt-import-rollback-"),
                    "mode={fail_mode}: leftover rollback journal {name}"
                );
            }
        }
    }

    #[test]
    fn live_server_flushes_debounced_edits_before_export_and_replaces_profile_catalog_on_import() {
        let src_dir = TestConfigDir::new();
        let src_server = RunningServer::start(HostOptions {
            config_dir: src_dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let src_engine = src_server.handle();

        // Create a profile and submit a debounced eye height change, then export IMMEDIATELY.
        src_engine
            .submit(Command::CreateProfile {
                user: false,
                name: "BackupOnly".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        src_engine
            .submit(Command::SetUserEyeHeight {
                eye_height_metres: 1.83,
                epoch: src_engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        let (backup_bytes, _) =
            export_backup_bytes(&src_dir.0, false, None, Some(&src_engine)).unwrap();
        src_server.shutdown().unwrap();

        // Start a second server with a destination-only profile and a pending debounced change.
        let dst_dir = TestConfigDir::new();
        let dst_server = RunningServer::start(HostOptions {
            config_dir: dst_dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let dst_engine = dst_server.handle();
        dst_engine
            .submit(Command::CreateProfile {
                user: false,
                name: "StaleLiveProfile".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        dst_engine
            .submit(Command::SetUserEyeHeight {
                eye_height_metres: 1.55,
                epoch: dst_engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        assert!(
            dst_engine
                .profile_catalog()
                .settings
                .iter()
                .any(|name| name == "StaleLiveProfile")
        );

        // Import immediately while the 1.55 m edit would otherwise still be debounced.
        import_backup_bytes(&dst_dir.0, &backup_bytes, Some(&dst_engine)).unwrap();

        // Live engine reflects the exported 1.83 m eye height and exact replaced catalog!
        assert!((dst_engine.user_eye_height() - 1.83).abs() < 1e-4);
        assert_eq!(
            dst_engine.profile_catalog().settings,
            vec!["BackupOnly".to_owned(), "default".to_owned()]
        );
        assert!(!dst_dir.0.join("settings/StaleLiveProfile.json").exists());

        dst_server.shutdown().unwrap();
        let reloaded = ConfigStore::new(&dst_dir.0).load().unwrap();
        assert!((reloaded.user().user_height - 1.83).abs() < 1e-4);
    }

    #[test]
    fn round_trips_valid_dot_prefixed_profiles_and_rejects_dot_and_temp_names() {
        let src = TestConfigDir::new();
        let store = ConfigStore::new(&src.0);
        let snap = store.load().unwrap();
        store.save(&snap).unwrap();
        store.create_settings_profile(".work").unwrap();
        store.create_user_profile(".work").unwrap();
        // Stray temp/backup/invalid files must be ignored during export.
        fs::write(src.0.join("settings/.work.json.bak"), "{}").unwrap();
        fs::write(src.0.join("settings/.work.json.part"), "{}").unwrap();
        fs::write(src.0.join("settings/.work.json.tmp"), "{}").unwrap();
        fs::write(src.0.join("settings/..json"), "{}").unwrap();
        fs::write(src.0.join("settings/...json"), "{}").unwrap();

        let (bytes, _) = export_backup_bytes(&src.0, false, None, None).unwrap();
        let preview = inspect_backup_bytes(&bytes).unwrap();
        assert!(preview.file_count >= 4);

        let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let names: BTreeSet<String> = (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
            .collect();
        assert!(names.contains("settings/.work.json"));
        assert!(names.contains("user/.work.json"));
        assert!(!names.contains("settings/.work.json.bak"));
        assert!(!names.contains("settings/.work.json.part"));
        assert!(!names.contains("settings/.work.json.tmp"));
        assert!(!names.contains("settings/..json"));
        assert!(!names.contains("settings/...json"));

        let dst = TestConfigDir::new();
        import_backup_bytes(&dst.0, &bytes, None).unwrap();
        assert!(dst.0.join("settings/.work.json").is_file());
        assert!(dst.0.join("user/.work.json").is_file());
        let dst_store = ConfigStore::new(&dst.0);
        assert!(
            dst_store
                .list_settings_profiles()
                .contains(&".work".to_owned())
        );
        assert!(dst_store.list_user_profiles().contains(&".work".to_owned()));

        // Explicitly invalid profile entries in crafted ZIPs are still rejected.
        for bad in [
            "settings/.json",
            "settings/..json",
            "settings/...json",
            "settings/.work.json.bak",
            "settings/.work.json.part",
            "settings/.work.json.tmp",
            "user/..json",
            "user/...json",
        ] {
            let manifest = valid_manifest(&[bad], false);
            let bad_zip =
                build_custom_zip(&[(BACKUP_MANIFEST_FILE, &manifest, None), (bad, b"{}", None)]);
            assert!(
                inspect_backup_bytes(&bad_zip).is_err(),
                "expected inspect to reject {bad}"
            );
        }
    }

    #[test]
    fn validates_vrm_index_consistency_and_reconciles_dangling_media_preferences() {
        // 1. Archive with vrm_models/index.json referencing a missing model file is rejected on
        //    inspect, import, AND export.
        let missing_vrm_manifest =
            valid_manifest_with_media(&["vrm_models/index.json"], true, false);
        let missing_vrm_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &missing_vrm_manifest, None),
            (
                "vrm_models/index.json",
                br#"[{"id":"vrm_missing","name":"Ghost","addedUnixSecs":1}]"#,
                None,
            ),
        ]);
        let err = inspect_backup_bytes(&missing_vrm_zip).unwrap_err();
        assert!(err.contains("vrm_models/vrm_missing.json"), "{err}");

        let broken_src = TestConfigDir::new();
        let broken_store = ConfigStore::new(&broken_src.0);
        broken_store.load().unwrap();
        fs::create_dir_all(broken_src.0.join("vrm_models")).unwrap();
        fs::write(
            broken_src.0.join("vrm_models/index.json"),
            r#"[{"id":"vrm_missing","name":"Ghost","addedUnixSecs":1}]"#,
        )
        .unwrap();
        let err = export_backup_bytes(&broken_src.0, true, None, None).unwrap_err();
        assert!(err.contains("vrm_models/vrm_missing.json"), "{err}");

        // 2. Archive claiming includeMedia=false yet containing media files is rejected.
        let bad_flag_manifest = valid_manifest_with_media(&["sounds/chime-1.wav"], false, false);
        let bad_flag_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &bad_flag_manifest, None),
            ("sounds/chime-1.wav", b"RIFF0000WAVEfmt ", None),
        ]);
        assert!(inspect_backup_bytes(&bad_flag_zip).is_err());

        // 3. Importing with include_media == false prunes dangling customSounds & vmcAvatarIds
        //    while preserving entries backed by files present on destination disk.
        let src = TestConfigDir::new();
        let src_store = ConfigStore::new(&src.0);
        let snap = src_store.load().unwrap();
        let vrm_json = r#"{"nodes":[],"extensions":{"VRM":{"meta":{"title":"Dango"}}}}"#;
        let mut settings = snap.settings().clone();
        settings.set_vmc_vrm_json(Some(vrm_json.to_owned()));
        src_store
            .save_settings_profile("default", &settings)
            .unwrap();
        src_store
            .save_ui_preferences(
                serde_json::to_vec_pretty(&json!({
                    "themeId": "dango-dark",
                    "locale": "en",
                    "customSounds": {
                        "full-reset": { "fileName": "missing.wav", "storedFile": "full-reset-111.wav" },
                        "chime": { "fileName": "kept.wav", "storedFile": "chime-222.wav" }
                    },
                    "vmcAvatarIds": {
                        "default": "vrm_missing",
                        "deletedProfile": "vrm_kept"
                    },
                    "vmcAvatarNames": {
                        "default": "Dango",
                        "deletedProfile": "Deleted"
                    }
                }))
                .unwrap()
                .as_slice(),
            )
            .unwrap();

        let (bytes, _) = export_backup_bytes(&src.0, false, None, None).unwrap();

        let dst = TestConfigDir::new();
        fs::create_dir_all(dst.0.join("sounds")).unwrap();
        fs::write(dst.0.join("sounds/chime-222.wav"), b"RIFF0000WAVEfmt ").unwrap();

        let outcome = import_backup_bytes(&dst.0, &bytes, None).unwrap();
        let sounds = outcome.preferences["customSounds"].as_object().unwrap();
        assert!(!sounds.contains_key("full-reset"));
        assert!(sounds.contains_key("chime"));

        let avatar_ids = outcome.preferences["vmcAvatarIds"].as_object().unwrap();
        assert!(avatar_ids.is_empty());

        let avatar_names = outcome.preferences["vmcAvatarNames"].as_object().unwrap();
        assert_eq!(avatar_names.get("default"), Some(&json!("Dango")));
        assert!(!avatar_names.contains_key("deletedProfile"));

        // Reconciled preferences were persisted to disk too.
        let disk_prefs: Value =
            serde_json::from_str(&fs::read_to_string(dst.0.join("ui_preferences.json")).unwrap())
                .unwrap();
        assert!(disk_prefs["customSounds"].get("full-reset").is_none());
        assert!(disk_prefs["customSounds"].get("chime").is_some());
        assert!(disk_prefs["vmcAvatarIds"].as_object().unwrap().is_empty());
    }

    #[test]
    fn export_and_import_share_size_budgets_serialized_storage_limit_and_case_collision_checks() {
        // 1. Compact NSH storage under the limit whose pretty-printed JSON exceeds it is rejected.
        let compact = r#"{"a":"1","b":"2","c":"3","d":"4"}"#;
        let pretty_len =
            serde_json::to_string_pretty(&serde_json::from_str::<Value>(compact).unwrap())
                .unwrap()
                .len() as u64;
        assert!(pretty_len > compact.len() as u64);
        let tight_storage_limits = BackupLimits {
            max_nsh_storage_bytes: compact.len() as u64,
            ..BackupLimits::default()
        };
        let src = TestConfigDir::new();
        let store = ConfigStore::new(&src.0);
        store.load().unwrap();
        let err = export_backup_bytes_with_limits(
            &src.0,
            false,
            Some(compact),
            None,
            tight_storage_limits,
        )
        .unwrap_err();
        assert!(err.contains("after serialization"), "{err}");

        // 2. Uncompressed budget counts backup-manifest.json on export just like import.
        let (normal_zip, summary) =
            export_backup_bytes_with_limits(&src.0, false, None, None, BackupLimits::default())
                .unwrap();
        let tight_total_limits = BackupLimits {
            max_total_bytes: summary.total_bytes,
            ..BackupLimits::default()
        };
        let err = export_backup_bytes_with_limits(&src.0, false, None, None, tight_total_limits)
            .unwrap_err();
        assert!(err.contains("uncompressed"), "{err}");
        assert!(parse_and_validate_backup_with_limits(&normal_zip, tight_total_limits).is_err());

        // 3. Final ZIP byte cap is enforced on export too.
        let tight_zip_limits = BackupLimits {
            max_zip_bytes: (normal_zip.len() as u64).saturating_sub(16),
            ..BackupLimits::default()
        };
        let err = export_backup_bytes_with_limits(&src.0, false, None, None, tight_zip_limits)
            .unwrap_err();
        assert!(err.contains("archive exceeds"), "{err}");

        // 4. Case-insensitive filename collisions are rejected on export on case-sensitive FS.
        #[cfg(target_os = "linux")]
        {
            let collision_dir = TestConfigDir::new();
            let cstore = ConfigStore::new(&collision_dir.0);
            cstore.load().unwrap();
            cstore.create_settings_profile("VR").unwrap();
            cstore.create_settings_profile("vr").unwrap();
            let err = export_backup_bytes(&collision_dir.0, false, None, None).unwrap_err();
            assert!(err.contains("duplicate"), "{err}");
        }
    }

    #[test]
    fn rejects_zip_slip_disallowed_paths_duplicates_and_symlinks_without_mutating_disk() {
        let target = TestConfigDir::new();
        fs::write(
            target.0.join("ui_preferences.json"),
            r#"{"themeId":"keep"}"#,
        )
        .unwrap();

        let bad_paths = [
            "../evil.json",
            "settings/../global.json",
            "/etc/passwd",
            r"C:\evil.json",
            r"settings\default.json",
            "logs/server.log",
            "updates/evil.nshpkg",
            "channel-backups/a/global.json",
            "bindings-provider/config.json",
            "session_handoff.json",
            "announcements-cache.json",
            "announcements-state.json",
            "steamvr-app.vrmanifest",
            "random.txt",
            "settings/nested/sub.json",
        ];
        for bad in bad_paths {
            let manifest = valid_manifest(&[bad], false);
            let bytes =
                build_custom_zip(&[(BACKUP_MANIFEST_FILE, &manifest, None), (bad, b"{}", None)]);
            assert!(
                inspect_backup_bytes(&bytes).is_err(),
                "expected inspect to reject {bad}"
            );
            assert!(
                import_backup_bytes(&target.0, &bytes, None).is_err(),
                "expected import to reject {bad}"
            );
        }

        // Duplicate entries (exact and case collision).
        let manifest = valid_manifest(&["global.json"], false);
        let dup_bytes = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &manifest, None),
            ("global.json", b"{}", None),
            ("GLOBAL.json", b"{}", None),
        ]);
        assert!(inspect_backup_bytes(&dup_bytes).is_err());

        // Symlink entry inside ZIP.
        let mut symlink_cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut symlink_cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            writer.start_file(BACKUP_MANIFEST_FILE, opts).unwrap();
            writer.write_all(&manifest).unwrap();
            writer
                .add_symlink("global.json", "/etc/passwd", opts)
                .unwrap();
            writer.finish().unwrap();
        }
        let err = inspect_backup_bytes(&symlink_cursor.into_inner()).unwrap_err();
        assert!(err.contains("symlink"), "unexpected error: {err}");

        // Disk remained completely untouched and no safety snapshot was created.
        assert_eq!(
            fs::read_to_string(target.0.join("ui_preferences.json")).unwrap(),
            r#"{"themeId":"keep"}"#
        );
        assert!(!target.0.join("channel-backups").exists());
    }

    #[test]
    fn rejects_invalid_json_manifest_mismatch_and_decompression_bombs() {
        // Invalid JSON for global.json.
        let manifest = valid_manifest(&["global.json"], false);
        let bad_json = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &manifest, None),
            ("global.json", b"{not valid json", None),
        ]);
        assert!(inspect_backup_bytes(&bad_json).is_err());

        // Invalid settings profile JSON and unsafe VRM library entry ID.
        let bad_profile_manifest = valid_manifest(&["settings/broken.json"], false);
        let bad_profile = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &bad_profile_manifest, None),
            ("settings/broken.json", b"{\"not_a_profile\": [}", None),
        ]);
        assert!(inspect_backup_bytes(&bad_profile).is_err());

        let bad_vrm_manifest = valid_manifest_with_media(&["vrm_models/index.json"], true, false);
        let bad_vrm = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &bad_vrm_manifest, None),
            (
                "vrm_models/index.json",
                br#"[{"id":"../escape","name":"Bad","addedUnixSecs":1}]"#,
                None,
            ),
        ]);
        assert!(inspect_backup_bytes(&bad_vrm).is_err());

        // Refuses to overwrite a symlinked file in destination config dir.
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let target = TestConfigDir::new();
            let outside = target.0.join("outside.json");
            fs::write(&outside, "untouched").unwrap();
            symlink(&outside, target.0.join("ui_preferences.json")).unwrap();
            let valid_prefs_manifest = valid_manifest(&["ui_preferences.json"], false);
            let valid_prefs = build_custom_zip(&[
                (BACKUP_MANIFEST_FILE, &valid_prefs_manifest, None),
                ("ui_preferences.json", br#"{"locale":"en"}"#, None),
            ]);
            let err = import_backup_bytes(&target.0, &valid_prefs, None).unwrap_err();
            assert!(err.contains("symlink"), "unexpected error: {err}");
            assert_eq!(fs::read_to_string(&outside).unwrap(), "untouched");
        }

        // Invalid NSH storage (non-string value).
        let storage_manifest = valid_manifest(&[], true);
        let bad_storage = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &storage_manifest, None),
            (NSH_STORAGE_FILE, br#"{"k":123}"#, None),
        ]);
        assert!(inspect_backup_bytes(&bad_storage).is_err());

        // Unsupported schema version.
        let future_manifest = serde_json::to_vec(&BackupManifest {
            schema_version: 99,
            app_id: env!("DANGOFBT_APP_ID").to_owned(),
            app_version: "99.0.0".to_owned(),
            created_at_ms: 1,
            include_media: false,
            files: vec!["ui_preferences.json".into()],
            has_nsh_storage: false,
        })
        .unwrap();
        let future_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &future_manifest, None),
            ("ui_preferences.json", b"{}", None),
        ]);
        assert!(inspect_backup_bytes(&future_zip).is_err());

        // Manifest file list mismatch.
        let mismatch_manifest = valid_manifest(&["ui_preferences.json", "overlay.json"], false);
        let mismatch_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &mismatch_manifest, None),
            ("ui_preferences.json", b"{}", None),
        ]);
        assert!(inspect_backup_bytes(&mismatch_zip).is_err());

        // Decompression bomb: >16 MiB compressed zeroes in a JSON config file.
        let bomb_payload = vec![b' '; (MAX_CONFIG_FILE_BYTES as usize) + 1024];
        let bomb_manifest = valid_manifest(&["ui_preferences.json"], false);
        let bomb_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &bomb_manifest, None),
            ("ui_preferences.json", &bomb_payload, None),
        ]);
        assert!(
            bomb_zip.len() < 1024 * 1024,
            "zeroes should deflate tightly"
        );
        let err = inspect_backup_bytes(&bomb_zip).unwrap_err();
        assert!(err.contains("maximum allowed"), "unexpected error: {err}");

        // Too many entries (> MAX_BACKUP_ENTRIES).
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            for i in 0..=MAX_BACKUP_ENTRIES {
                writer.start_file(format!("sounds/s{i}.wav"), opts).unwrap();
                writer.write_all(b"a").unwrap();
            }
            writer.finish().unwrap();
        }
        let err = inspect_backup_bytes(&cursor.into_inner()).unwrap_err();
        assert!(err.contains("entries"), "unexpected error: {err}");
    }

    #[test]
    fn recovers_abandoned_uncommitted_and_committed_import_journals() {
        // 1. Uncommitted journal (simulating a process crash mid-import): restores originals
        //    byte-for-byte, removes newly created files & empty dirs, and removes the journal dir.
        let crash_dir = TestConfigDir::new();
        let store = ConfigStore::new(&crash_dir.0);
        let snap = store.load().unwrap();
        store.save(&snap).unwrap();
        store
            .save_ui_preferences(br#"{"themeId":"oled","locale":"en"}"#)
            .unwrap();
        fs::write(
            crash_dir.0.join("settings/Original.json"),
            b"ORIGINAL_PROFILE",
        )
        .unwrap();

        let original_global = fs::read(crash_dir.0.join("global.json")).unwrap();
        let original_prefs = fs::read(crash_dir.0.join("ui_preferences.json")).unwrap();

        let targets = BTreeSet::from([
            "global.json".to_owned(),
            "ui_preferences.json".to_owned(),
            "settings/Original.json".to_owned(),
            "settings/NewFromBackup.json".to_owned(),
            "vrm_models/new_model.json".to_owned(),
        ]);
        let journal = RollbackJournal::begin(&crash_dir.0, &targets, &[]).unwrap();
        let journal_dir = journal.journal_dir.clone();
        // Simulate process crash after partial mutations without calling commit() or rollback().
        std::mem::forget(journal);

        fs::write(crash_dir.0.join("global.json"), b"PARTIAL_CORRUPTED").unwrap();
        fs::remove_file(crash_dir.0.join("settings/Original.json")).unwrap();
        fs::write(
            crash_dir.0.join("settings/NewFromBackup.json"),
            b"NEW_PROFILE",
        )
        .unwrap();
        fs::create_dir_all(crash_dir.0.join("vrm_models")).unwrap();
        fs::write(crash_dir.0.join("vrm_models/new_model.json"), b"{}").unwrap();

        let recovered = recover_unfinished_import_journals(&crash_dir.0).unwrap();
        assert_eq!(recovered, 1);
        assert!(!journal_dir.exists(), "journal dir should be cleaned up");
        assert_eq!(
            fs::read(crash_dir.0.join("global.json")).unwrap(),
            original_global
        );
        assert_eq!(
            fs::read(crash_dir.0.join("ui_preferences.json")).unwrap(),
            original_prefs
        );
        assert_eq!(
            fs::read(crash_dir.0.join("settings/Original.json")).unwrap(),
            b"ORIGINAL_PROFILE"
        );
        assert!(!crash_dir.0.join("settings/NewFromBackup.json").exists());
        assert!(!crash_dir.0.join("vrm_models/new_model.json").exists());
        assert!(!crash_dir.0.join("vrm_models").exists());

        // 2. Committed-but-uncleaned journal (crash after reload succeeded before dir cleanup):
        //    removes the journal dir WITHOUT reverting the committed restored files.
        let committed_dir = TestConfigDir::new();
        fs::write(committed_dir.0.join("ui_preferences.json"), b"OLD_PREFS").unwrap();
        let committed_targets = BTreeSet::from(["ui_preferences.json".to_owned()]);
        let mut committed_journal =
            RollbackJournal::begin(&committed_dir.0, &committed_targets, &[]).unwrap();
        let committed_journal_dir = committed_journal.journal_dir.clone();
        fs::write(
            committed_dir.0.join("ui_preferences.json"),
            b"COMMITTED_NEW_PREFS",
        )
        .unwrap();
        committed_journal.meta.committed = true;
        atomic_replace(
            &committed_journal_dir.join(ROLLBACK_JOURNAL_META_FILE),
            &serde_json::to_vec_pretty(&committed_journal.meta).unwrap(),
        )
        .unwrap();
        std::mem::forget(committed_journal);

        let cleaned = recover_unfinished_import_journals(&committed_dir.0).unwrap();
        assert_eq!(cleaned, 1);
        assert!(!committed_journal_dir.exists());
        assert_eq!(
            fs::read(committed_dir.0.join("ui_preferences.json")).unwrap(),
            b"COMMITTED_NEW_PREFS"
        );
    }

    #[test]
    fn rejects_global_json_selecting_missing_profile_and_journals_defaults_when_global_absent() {
        let valid_settings = SettingsProfile::default().to_json();
        let valid_user = UserProfile::default().to_json().unwrap();

        // 1. global.json selects a missing settings profile -> rejected by inspect & import.
        let mut missing_settings_global = GlobalConfig::default();
        missing_settings_global.selected_settings_profile = "GhostSettings".into();
        let missing_settings_manifest =
            valid_manifest(&["global.json", "user/default.json"], false);
        let missing_settings_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &missing_settings_manifest, None),
            (
                "global.json",
                missing_settings_global.to_json().as_bytes(),
                None,
            ),
            ("user/default.json", valid_user.as_bytes(), None),
        ]);
        let err = inspect_backup_bytes(&missing_settings_zip).unwrap_err();
        assert!(err.contains("settings/GhostSettings.json"), "{err}");

        let target = TestConfigDir::new();
        fs::write(
            target.0.join("ui_preferences.json"),
            r#"{"themeId":"keep"}"#,
        )
        .unwrap();
        let err = import_backup_bytes(&target.0, &missing_settings_zip, None).unwrap_err();
        assert!(err.contains("settings/GhostSettings.json"), "{err}");
        assert_eq!(
            fs::read_to_string(target.0.join("ui_preferences.json")).unwrap(),
            r#"{"themeId":"keep"}"#
        );

        // 2. global.json selects a missing user profile -> rejected by inspect & import.
        let mut missing_user_global = GlobalConfig::default();
        missing_user_global.selected_user_profile = "GhostUser".into();
        let missing_user_manifest =
            valid_manifest(&["global.json", "settings/default.json"], false);
        let missing_user_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &missing_user_manifest, None),
            (
                "global.json",
                missing_user_global.to_json().as_bytes(),
                None,
            ),
            ("settings/default.json", valid_settings.as_bytes(), None),
        ]);
        let err = inspect_backup_bytes(&missing_user_zip).unwrap_err();
        assert!(err.contains("user/GhostUser.json"), "{err}");

        // 3. Partial archive without global.json (devices.json only): ConfigStore::load() creates
        //    default global/settings/user files during reload; rollback removes all of them!
        let devices_only_manifest = valid_manifest(&["devices.json"], false);
        let devices_only_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &devices_only_manifest, None),
            (
                "devices.json",
                DevicesConfig::default().to_json().unwrap().as_bytes(),
                None,
            ),
        ]);
        let partial_target = TestConfigDir::new();
        let err = import_backup_bytes_with(
            &partial_target.0,
            &devices_only_zip,
            None,
            |_, dest, data| atomic_replace(dest, data).map_err(|e| e.to_string()),
            |dir, _, _, _| {
                // Simulate ConfigStore::load() populating missing default files before reload fails.
                ConfigStore::new(dir).load().unwrap();
                Err("simulated reload failure after default creation".into())
            },
        )
        .unwrap_err();
        assert!(err.contains("simulated reload failure"), "{err}");
        for generated in [
            "global.json",
            "devices.json",
            "settings/default.json",
            "user/default.json",
            "settings",
            "user",
        ] {
            assert!(
                !partial_target.0.join(generated).exists(),
                "expected rollback to clean up default {generated}"
            );
        }
    }

    #[test]
    fn round_trips_profile_names_containing_tmp_hyphen_and_ignores_real_temp_files() {
        let src = TestConfigDir::new();
        let store = ConfigStore::new(&src.0);
        let snap = store.load().unwrap();
        store.save(&snap).unwrap();
        store.create_settings_profile("work.tmp-1").unwrap();
        store.create_user_profile("work.tmp-1").unwrap();
        // Real temp files written by atomic_replace end with `.json.tmp-<pid>-<seq>`.
        fs::write(src.0.join("settings/work.json.tmp-1234-1"), "{}").unwrap();
        fs::write(src.0.join("user/work.json.tmp-1234-1"), "{}").unwrap();

        let (bytes, _) = export_backup_bytes(&src.0, false, None, None).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let names: BTreeSet<String> = (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
            .collect();
        assert!(names.contains("settings/work.tmp-1.json"));
        assert!(names.contains("user/work.tmp-1.json"));
        assert!(!names.contains("settings/work.json.tmp-1234-1"));
        assert!(!names.contains("user/work.json.tmp-1234-1"));

        let dst = TestConfigDir::new();
        import_backup_bytes(&dst.0, &bytes, None).unwrap();
        assert!(dst.0.join("settings/work.tmp-1.json").is_file());
        assert!(dst.0.join("user/work.tmp-1.json").is_file());
        let dst_store = ConfigStore::new(&dst.0);
        assert!(
            dst_store
                .list_settings_profiles()
                .contains(&"work.tmp-1".to_owned())
        );
        assert!(
            dst_store
                .list_user_profiles()
                .contains(&"work.tmp-1".to_owned())
        );

        let bad_tmp_manifest = valid_manifest(&["settings/work.json.tmp-1234-1"], false);
        let bad_tmp_zip = build_custom_zip(&[
            (BACKUP_MANIFEST_FILE, &bad_tmp_manifest, None),
            ("settings/work.json.tmp-1234-1", b"{}", None),
        ]);
        assert!(inspect_backup_bytes(&bad_tmp_zip).is_err());
    }
}
