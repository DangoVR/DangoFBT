use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use dangofbt_state::ConfigStore;
use nsh_core::JsonValue;
use serde::{Deserialize, Serialize};

pub(super) const MAX_VRM_LIBRARY_ENTRIES: usize = 32;
pub(super) static VRM_LIBRARY_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
pub(super) const MAX_CUSTOM_SOUND_BYTES: usize = 5 * 1024 * 1024;
pub(super) const CUSTOM_SOUND_SLOTS: [&str; 7] = [
    "full-reset",
    "yaw-reset",
    "mounting-reset",
    "countdown",
    "tracking-pause",
    "tracking-play",
    "chime",
];

/// Legacy slot name from pre-rebrand configs migrated into `"chime"`.
pub(super) const LEGACY_CHIME_SLOT: &str = "mew";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VrmLibraryEntry {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) added_unix_secs: u64,
}

pub(super) fn is_safe_storage_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub(super) fn is_valid_slot_sound_filename(slot: &str, name: &str) -> bool {
    let matches_prefix = |prefix: &str| -> bool {
        let Some(rest) = name.strip_prefix(prefix) else {
            return false;
        };
        let Some((stem, ext)) = rest.rsplit_once('.') else {
            return false;
        };
        if !matches!(ext, "wav" | "ogg" | "flac" | "mp3") {
            return false;
        }
        stem.is_empty()
            || stem.strip_prefix('-').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            })
    };
    matches_prefix(slot) || (slot == "chime" && matches_prefix(LEGACY_CHIME_SLOT))
}

pub(super) fn vrm_library_dir(config: &ConfigStore) -> PathBuf {
    config.directory().join("vrm_models")
}

pub(super) fn load_vrm_library(config: &ConfigStore) -> Vec<VrmLibraryEntry> {
    let path = vrm_library_dir(config).join("index.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(entries) = serde_json::from_str::<Vec<VrmLibraryEntry>>(&raw) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|entry| is_safe_storage_id(&entry.id) && !entry.name.trim().is_empty())
        .take(MAX_VRM_LIBRARY_ENTRIES)
        .collect()
}

pub(super) fn save_vrm_library(
    config: &ConfigStore,
    entries: &[VrmLibraryEntry],
) -> Result<(), String> {
    let dir = vrm_library_dir(config);
    fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let json = serde_json::to_vec_pretty(entries).map_err(|err| err.to_string())?;
    let path = dir.join("index.json");
    let tmp = dir.join("index.json.tmp");
    fs::write(&tmp, &json).map_err(|err| err.to_string())?;
    fs::rename(&tmp, &path).map_err(|err| err.to_string())
}

pub(super) fn custom_sounds_dir(config: &ConfigStore) -> PathBuf {
    config.directory().join("sounds")
}

pub(super) fn detect_audio_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        Some("wav")
    } else if bytes.starts_with(b"OggS") {
        Some("ogg")
    } else if bytes.starts_with(b"fLaC") {
        Some("flac")
    } else if bytes.starts_with(b"ID3")
        || (bytes.len() >= 4
            && bytes[0] == 0xFF
            && (bytes[1] & 0xE0) == 0xE0
            && ((bytes[1] >> 3) & 0x03) != 0b01
            && ((bytes[1] >> 1) & 0x03) != 0b00
            && (bytes[2] >> 4) != 0x0F
            && ((bytes[2] >> 2) & 0x03) != 0x03)
    {
        Some("mp3")
    } else {
        None
    }
}

pub(super) fn vrm_display_name(vrm_json: &str, saved_name: Option<&str>) -> String {
    if let Some(name) = saved_name.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_owned();
    }
    if let Ok(parsed) = serde_json::from_str::<JsonValue>(vrm_json) {
        if let Some(title) = parsed
            .pointer("/extensions/VRM/meta/title")
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return title.to_owned();
        }
        if let Some(name) = parsed
            .pointer("/extensions/VRMC_vrm/meta/name")
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return name.to_owned();
        }
    }
    "VRM Avatar".to_owned()
}
