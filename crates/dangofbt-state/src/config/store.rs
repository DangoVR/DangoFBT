use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use dangofbt_domain::Revision;

use crate::PersistentSnapshot;

use super::devices::DevicesConfig;
use super::error::ConfigError;
use super::global::GlobalConfig;
use super::io::{
    atomic_replace, backup_path, read_optional, read_with_backup, save_document, sync_directory,
};
use super::settings::SettingsProfile;
use super::user::UserProfile;

pub(super) const GLOBAL_FILE: &str = "global.json";
const DEVICES_FILE: &str = "devices.json";
const UI_PREFERENCES_FILE: &str = "ui_preferences.json";
const OVERLAY_PREFERENCES_FILE: &str = "overlay.json";
pub(super) const LEGACY_FILE: &str = "vrconfig.yml";
pub(super) const DEFAULT_PROFILE: &str = "default";
const GAME_OFFSETS_DEV_MIGRATION_NOTICE_KEY: &str = "gameOffsetsDevMigrationNotice";

pub(super) fn safe_profile_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0', ':'])
}

/// Single-writer store for the DangoFBT config directory. Callers schedule debounce and flushes.
#[derive(Debug)]
pub struct ConfigStore {
    root: PathBuf,
}

impl ConfigStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            root: if root.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                root
            },
        }
    }

    /// Returns the configuration directory used for profiles and UI preferences.
    pub fn directory(&self) -> &Path {
        &self.root
    }

    /// Reads the UI-owned preferences document, if one has been saved.
    ///
    /// # Errors
    /// Returns an error if the preferences file exists but cannot be read.
    pub fn load_ui_preferences(&self) -> Result<Option<String>, ConfigError> {
        read_optional(&self.root.join(UI_PREFERENCES_FILE))
    }

    /// Atomically replaces the opaque UI preferences document.
    ///
    /// # Errors
    /// Returns an error if the directory cannot be created or the file cannot be saved.
    pub fn save_ui_preferences(&self, json: &[u8]) -> Result<(), ConfigError> {
        self.save_preferences(UI_PREFERENCES_FILE, json)
    }

    /// Reads the headset overlay's preferences independently of desktop settings.
    ///
    /// # Errors
    /// Returns an error if the preferences file exists but cannot be read.
    pub fn load_overlay_preferences(&self) -> Result<Option<String>, ConfigError> {
        read_optional(&self.root.join(OVERLAY_PREFERENCES_FILE))
    }

    /// Atomically replaces the headset overlay's preferences.
    ///
    /// # Errors
    /// Returns an error if the directory cannot be created or the file cannot be saved.
    pub fn save_overlay_preferences(&self, json: &[u8]) -> Result<(), ConfigError> {
        self.save_preferences(OVERLAY_PREFERENCES_FILE, json)
    }

    fn save_preferences(&self, file: &str, json: &[u8]) -> Result<(), ConfigError> {
        fs::create_dir_all(&self.root).map_err(|error| ConfigError::io(&self.root, error))?;
        atomic_replace(&self.root.join(file), json)
    }

    /// Reads the global, active profile, device, and UI documents without changing them.
    ///
    /// # Errors
    /// Returns an error if a document exists but cannot be read.
    pub fn raw_config(&self) -> Result<String, ConfigError> {
        let global_path = self.root.join(GLOBAL_FILE);
        let global = read_optional(&global_path)?;
        let mut output = String::new();
        self.append_raw_document(&mut output, &global_path, global.as_deref());
        if let Some(global) = global
            .as_deref()
            .and_then(|raw| GlobalConfig::from_json(raw).ok())
        {
            for (kind, profile) in [
                ("settings", &global.selected_settings_profile),
                ("user", &global.selected_user_profile),
            ] {
                let path = self.profile_path(kind, profile)?;
                self.append_raw_document(&mut output, &path, read_optional(&path)?.as_deref());
            }
        }
        let devices_path = self.root.join(DEVICES_FILE);
        self.append_raw_document(
            &mut output,
            &devices_path,
            read_optional(&devices_path)?.as_deref(),
        );
        self.append_raw_document(
            &mut output,
            &self.root.join(UI_PREFERENCES_FILE),
            self.load_ui_preferences()?.as_deref(),
        );
        Ok(output)
    }

    fn append_raw_document(&self, output: &mut String, path: &Path, contents: Option<&str>) {
        let name = path
            .strip_prefix(&self.root)
            .expect("config file is inside its directory");
        writeln!(
            output,
            "[{}]\n{}\n",
            name.display(),
            contents.unwrap_or("(not found)").trim_end()
        )
        .expect("writing to a String cannot fail");
    }

    /// Loads the active profiles. With no JSON selector, imports legacy YAML once.
    /// Existing split-profile documents and backups take precedence over legacy data.
    pub fn load(&self) -> Result<PersistentSnapshot, ConfigError> {
        self.ensure_directories()?;
        let global_path = self.root.join(GLOBAL_FILE);
        let stored_global = read_with_backup(&global_path, GlobalConfig::from_json)?;
        let new_global = stored_global.is_none();
        let global = stored_global.unwrap_or_default();
        let settings_path = self.profile_path("settings", &global.selected_settings_profile)?;
        let user_path = self.profile_path("user", &global.selected_user_profile)?;
        let devices_path = self.root.join(DEVICES_FILE);
        let mut settings = read_with_backup(&settings_path, SettingsProfile::from_json)?;
        let loaded_user = read_with_backup(&user_path, UserProfile::from_json_with_raw_version)?;
        let mut user_raw_version = loaded_user.as_ref().map(|(_, v)| *v);
        let mut user = loaded_user.map(|(profile, _)| profile);
        let mut devices = read_with_backup(&devices_path, DevicesConfig::from_json)?;
        let missing = MissingDocuments {
            global: new_global,
            settings: settings.is_none(),
            user: user.is_none(),
            devices: devices.is_none(),
        };
        // Backups repaired by read_with_backup count as an existing selector.
        if missing.global && (missing.settings || missing.user || missing.devices) {
            self.apply_legacy_fallback(&mut settings, &mut user, &mut devices)?;
            if user.is_some() && user_raw_version.is_none() {
                user_raw_version = Some(UserProfile::VERSION);
            }
        }
        let settings = settings.unwrap_or_default();
        let mut user = user.unwrap_or_default();
        let devices = devices.unwrap_or_default();
        persist_missing_defaults(
            missing,
            (&global_path, &global),
            (&settings_path, &settings),
            (&user_path, &user),
            (&devices_path, &devices),
        )?;
        self.migrate_user_profiles_v3(
            &global.selected_user_profile,
            &user_path,
            &mut user,
            user_raw_version,
        )?;
        Ok(PersistentSnapshot::from_profiles(
            Revision(0),
            global,
            settings,
            user,
            devices,
        ))
    }

    fn developer_mode_enabled(&self) -> bool {
        let Ok(Some(raw)) = self.load_ui_preferences() else {
            return false;
        };
        matches!(
            crate::codec::parse_json(&raw),
            Ok(crate::codec::Value::Object(obj))
                if matches!(obj.get("developerMode"), Some(crate::codec::Value::Bool(true)))
        )
    }

    fn mark_game_offsets_dev_migration_notice(&self) -> Result<(), ConfigError> {
        let mut obj = self
            .load_ui_preferences()
            .ok()
            .flatten()
            .and_then(|raw| match crate::codec::parse_json(&raw) {
                Ok(crate::codec::Value::Object(map)) => Some(map),
                _ => None,
            })
            .unwrap_or_default();
        obj.insert(
            GAME_OFFSETS_DEV_MIGRATION_NOTICE_KEY.to_owned(),
            crate::codec::Value::Bool(true),
        );
        let encoded = crate::codec::encode_object(&obj);
        self.save_ui_preferences(encoded.as_bytes())
    }

    fn migrate_user_profiles_v3(
        &self,
        active_name: &str,
        active_path: &Path,
        active_user: &mut UserProfile,
        active_raw_version: Option<i32>,
    ) -> Result<(), ConfigError> {
        let dev_mode = self.developer_mode_enabled();
        let mut cleared_any = false;
        if active_raw_version.is_some_and(|v| v < UserProfile::VERSION) {
            if !dev_mode {
                cleared_any |= active_user.clear_developer_game_offsets();
            }
            let json = active_user
                .to_json()
                .map_err(|error| error.at(active_path))?;
            save_document(active_path, &json, UserProfile::from_json)?;
        }
        let user_dir = self.root.join("user");
        if let Some(stems) = collect_profile_stems(&user_dir)? {
            for stem in stems {
                if stem == active_name {
                    continue;
                }
                let path = user_dir.join(format!("{stem}.json"));
                if let Ok(Some((mut profile, raw_version))) =
                    read_with_backup(&path, UserProfile::from_json_with_raw_version)
                    && raw_version < UserProfile::VERSION
                {
                    if !dev_mode {
                        cleared_any |= profile.clear_developer_game_offsets();
                    }
                    let json = profile.to_json().map_err(|error| error.at(&path))?;
                    save_document(&path, &json, UserProfile::from_json)?;
                }
            }
        }
        if cleared_any {
            self.mark_game_offsets_dev_migration_notice()?;
        }
        Ok(())
    }

    fn apply_legacy_fallback(
        &self,
        settings: &mut Option<SettingsProfile>,
        user: &mut Option<UserProfile>,
        devices: &mut Option<DevicesConfig>,
    ) -> Result<(), ConfigError> {
        let legacy_path = self.root.join(LEGACY_FILE);
        let Some(raw) = read_optional(&legacy_path)? else {
            return Ok(());
        };
        let Some(imported) =
            crate::legacy::migrate(&raw).map_err(|error| error.at(&legacy_path))?
        else {
            return Ok(());
        };
        if settings.is_none() {
            *settings = Some(imported.settings);
        }
        if user.is_none() {
            *user = Some(imported.user);
        }
        if devices.is_none() {
            *devices = Some(imported.devices);
        }
        Ok(())
    }

    /// Saves all active documents, writing the global profile selectors last.
    pub fn save(&self, snapshot: &PersistentSnapshot) -> Result<(), ConfigError> {
        self.ensure_directories()?;
        let global = snapshot.global();
        let settings_path = self.profile_path("settings", &global.selected_settings_profile)?;
        let user_path = self.profile_path("user", &global.selected_user_profile)?;
        let devices_path = self.root.join(DEVICES_FILE);
        let user = snapshot
            .user()
            .to_json()
            .map_err(|error| error.at(&user_path))?;
        let devices = snapshot
            .devices()
            .to_json()
            .map_err(|error| error.at(&devices_path))?;
        save_document(
            &settings_path,
            &snapshot.settings().to_json(),
            SettingsProfile::from_json,
        )?;
        save_document(&user_path, &user, UserProfile::from_json)?;
        save_document(&devices_path, &devices, DevicesConfig::from_json)?;
        self.save_selector(global)
    }

    /// Saves an inactive or active settings profile without changing the selector.
    pub fn save_settings_profile(
        &self,
        name: &str,
        settings: &SettingsProfile,
    ) -> Result<(), ConfigError> {
        let path = self.profile_path("settings", name)?;
        self.ensure_directories()?;
        save_document(&path, &settings.to_json(), SettingsProfile::from_json)
    }

    /// Saves an inactive or active user profile without changing the selector.
    pub fn save_user_profile(&self, name: &str, user: &UserProfile) -> Result<(), ConfigError> {
        let path = self.profile_path("user", name)?;
        self.ensure_directories()?;
        let json = user.to_json().map_err(|error| error.at(&path))?;
        save_document(&path, &json, UserProfile::from_json)
    }

    pub fn list_settings_profiles(&self) -> Vec<String> {
        self.list_profiles("settings")
    }

    pub fn list_user_profiles(&self) -> Vec<String> {
        self.list_profiles("user")
    }

    pub fn load_settings_profiles(&self) -> Result<BTreeMap<String, SettingsProfile>, ConfigError> {
        self.load_profiles("settings", SettingsProfile::from_json)
    }

    pub fn load_user_profiles(&self) -> Result<BTreeMap<String, UserProfile>, ConfigError> {
        self.load_profiles("user", UserProfile::from_json)
    }

    fn load_profiles<T>(
        &self,
        kind: &str,
        parse: fn(&str) -> Result<T, ConfigError>,
    ) -> Result<BTreeMap<String, T>, ConfigError> {
        let dir = self.root.join(kind);
        let Some(stems) = collect_profile_stems(&dir)? else {
            return Ok(BTreeMap::new());
        };
        let mut profiles = BTreeMap::new();
        for stem in stems {
            let path = dir.join(format!("{stem}.json"));
            if let Ok(Some(profile)) = read_with_backup(&path, parse) {
                profiles.insert(stem, profile);
            }
        }
        Ok(profiles)
    }

    fn list_profiles(&self, kind: &str) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(self.root.join(kind)) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "json")
                    && entry.file_type().is_ok_and(|ty| ty.is_file())
                    && let Some(name) = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .filter(|s| safe_profile_name(s))
                {
                    names.push(name.to_owned());
                }
            }
        }
        if names.is_empty() {
            names.push(DEFAULT_PROFILE.to_owned());
        } else {
            names.sort_unstable();
        }
        names
    }

    pub fn create_settings_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.ensure_new_profile("settings", name)?;
        self.save_settings_profile(name, &SettingsProfile::default())
    }

    pub fn create_user_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.ensure_new_profile("user", name)?;
        self.save_user_profile(name, &UserProfile::default())
    }

    pub fn duplicate_settings_profile(
        &self,
        name: &str,
        profile: &SettingsProfile,
    ) -> Result<(), ConfigError> {
        self.ensure_new_profile("settings", name)?;
        self.save_settings_profile(name, profile)
    }

    pub fn duplicate_user_profile(
        &self,
        name: &str,
        profile: &UserProfile,
    ) -> Result<(), ConfigError> {
        self.ensure_new_profile("user", name)?;
        self.save_user_profile(name, profile)
    }

    pub fn rename_settings_profile(
        &self,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_profile: Option<&SettingsProfile>,
    ) -> Result<(), ConfigError> {
        self.rename_profile(
            ProfileCodec {
                kind: "settings",
                parse: SettingsProfile::from_json,
                encode: |profile| Ok(profile.to_json()),
            },
            old_name,
            new_name,
            active_global,
            active_profile.map(SettingsProfile::to_json),
        )
    }

    pub fn rename_user_profile(
        &self,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_profile: Option<&UserProfile>,
    ) -> Result<(), ConfigError> {
        let active_json = active_profile.map(UserProfile::to_json).transpose()?;
        self.rename_profile(
            ProfileCodec {
                kind: "user",
                parse: UserProfile::from_json,
                encode: UserProfile::to_json,
            },
            old_name,
            new_name,
            active_global,
            active_json,
        )
    }

    fn rename_profile<T>(
        &self,
        codec: ProfileCodec<T>,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_json: Option<String>,
    ) -> Result<(), ConfigError> {
        self.ensure_directories()?;
        let old_path = self.profile_path(codec.kind, old_name)?;
        let new_path = self.profile_path(codec.kind, new_name)?;
        if old_name == new_name {
            return Err(ConfigError::schema("profile already exists").at(&new_path));
        }
        self.ensure_new_profile(codec.kind, new_name)?;
        if active_global.is_none() {
            self.ensure_inactive_for_rename(codec.kind, old_name, &old_path)?;
        }
        let json =
            read_rename_payload(&old_path, &new_path, active_json, codec.parse, codec.encode)?;
        save_document(&new_path, &json, codec.parse)?;
        if let Some(global) = active_global {
            self.commit_rename_selector(codec.kind, new_name, &new_path, global)?;
        }
        cleanup_old_profile(&old_path, active_global.is_some())
    }

    fn ensure_inactive_for_rename(
        &self,
        kind: &str,
        old_name: &str,
        old_path: &Path,
    ) -> Result<(), ConfigError> {
        let disk_global = read_with_backup(&self.root.join(GLOBAL_FILE), GlobalConfig::from_json)?
            .unwrap_or_default();
        let active = active_profile_name(&disk_global, kind);
        if matches_profile_name(old_name, active) {
            return Err(ConfigError::schema(
                "cannot rename active profile without active global config",
            )
            .at(old_path));
        }
        Ok(())
    }

    fn commit_rename_selector(
        &self,
        kind: &str,
        new_name: &str,
        new_path: &Path,
        global: &GlobalConfig,
    ) -> Result<(), ConfigError> {
        let mut updated = global.clone();
        if kind == "user" {
            updated.selected_user_profile = new_name.to_owned();
        } else {
            updated.selected_settings_profile = new_name.to_owned();
        }
        if let Err(error) = self.save_selector(&updated) {
            let _ = fs::remove_file(new_path);
            let _ = sync_directory(new_path.parent().expect("profile directory"));
            return Err(error);
        }
        Ok(())
    }

    fn ensure_new_profile(&self, kind: &str, name: &str) -> Result<(), ConfigError> {
        let path = self.profile_path(kind, name)?;
        for candidate in [&path, &backup_path(&path)] {
            if candidate
                .try_exists()
                .map_err(|err| ConfigError::io(candidate, err))?
            {
                return Err(ConfigError::schema("profile already exists").at(&path));
            }
        }
        Ok(())
    }

    pub fn delete_settings_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.delete_profile("settings", name)
    }

    pub fn delete_user_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.delete_profile("user", name)
    }

    fn delete_profile(&self, kind: &str, name: &str) -> Result<(), ConfigError> {
        let path = self.profile_path(kind, name)?;
        let global = read_with_backup(&self.root.join(GLOBAL_FILE), GlobalConfig::from_json)?
            .unwrap_or_default();
        let active = active_profile_name(&global, kind);
        if matches_profile_name(name, active) {
            return Err(ConfigError::schema("cannot delete the active profile").at(&path));
        }
        let mut removed = false;
        for candidate in [&backup_path(&path), &path] {
            match fs::remove_file(candidate) {
                Ok(()) => removed = true,
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => return Err(ConfigError::io(candidate, error)),
            }
        }
        if !removed {
            return Err(missing_profile(&path));
        }
        sync_directory(path.parent().expect("profile directory"))
    }

    /// Flushes the old settings profile and commits the new selector only after the target is loaded.
    pub fn switch_settings_profile(
        &self,
        current: &mut PersistentSnapshot,
        name: &str,
    ) -> Result<(), ConfigError> {
        if name == current.global().selected_settings_profile {
            return Ok(());
        }
        let target = self.profile_path("settings", name)?;
        self.save_settings_profile(
            &current.global().selected_settings_profile,
            current.settings(),
        )?;
        let profile = read_with_backup(&target, SettingsProfile::from_json)?
            .ok_or_else(|| missing_profile(&target))?;
        let mut global = current.global().clone();
        global.selected_settings_profile = name.to_owned();
        self.save_selector(&global)?;
        let profiles = current.profiles_mut();
        profiles.settings = profile;
        profiles.global = global;
        Ok(())
    }

    /// Flushes the old user profile and commits the new selector only after the target is loaded.
    pub fn switch_user_profile(
        &self,
        current: &mut PersistentSnapshot,
        name: &str,
    ) -> Result<(), ConfigError> {
        if name == current.global().selected_user_profile {
            return Ok(());
        }
        let target = self.profile_path("user", name)?;
        self.save_user_profile(&current.global().selected_user_profile, current.user())?;
        let profile = read_with_backup(&target, UserProfile::from_json)?
            .ok_or_else(|| missing_profile(&target))?;
        let mut global = current.global().clone();
        global.selected_user_profile = name.to_owned();
        self.save_selector(&global)?;
        let profiles = current.profiles_mut();
        profiles.user = profile;
        profiles.global = global;
        Ok(())
    }

    fn save_selector(&self, global: &GlobalConfig) -> Result<(), ConfigError> {
        save_document(
            &self.root.join(GLOBAL_FILE),
            &global.to_json(),
            GlobalConfig::from_json,
        )
    }

    fn profile_path(&self, directory: &str, name: &str) -> Result<PathBuf, ConfigError> {
        if !safe_profile_name(name) {
            return Err(ConfigError::schema("invalid profile name"));
        }
        Ok(self.root.join(directory).join(format!("{name}.json")))
    }

    fn ensure_directories(&self) -> Result<(), ConfigError> {
        fs::create_dir_all(&self.root).map_err(|error| ConfigError::io(&self.root, error))?;
        let mut changed = false;
        for dir in ["settings", "user"] {
            let path = self.root.join(dir);
            match fs::create_dir(&path) {
                Ok(()) => changed = true,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => (),
                Err(error) => return Err(ConfigError::io(&path, error)),
            }
        }
        if changed {
            sync_directory(&self.root)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct MissingDocuments {
    global: bool,
    settings: bool,
    user: bool,
    devices: bool,
}

struct ProfileCodec<T> {
    kind: &'static str,
    parse: fn(&str) -> Result<T, ConfigError>,
    encode: fn(&T) -> Result<String, ConfigError>,
}

fn persist_missing_defaults(
    missing: MissingDocuments,
    (global_path, global): (&Path, &GlobalConfig),
    (settings_path, settings): (&Path, &SettingsProfile),
    (user_path, user): (&Path, &UserProfile),
    (devices_path, devices): (&Path, &DevicesConfig),
) -> Result<(), ConfigError> {
    if missing.settings {
        atomic_replace(settings_path, settings.to_json().as_bytes())?;
    }
    if missing.user {
        atomic_replace(user_path, user.to_json()?.as_bytes())?;
    }
    if missing.devices {
        atomic_replace(devices_path, devices.to_json()?.as_bytes())?;
    }
    if missing.global {
        atomic_replace(global_path, global.to_json().as_bytes())?;
    }
    Ok(())
}

fn collect_profile_stems(dir: &Path) -> Result<Option<BTreeSet<String>>, ConfigError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(ConfigError::io(dir, error)),
    };
    let mut stems = BTreeSet::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ty| ty.is_file()) {
            continue;
        }
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        let stem = file_name
            .strip_suffix(".json.bak")
            .or_else(|| file_name.strip_suffix(".json"));
        if let Some(stem) = stem.filter(|name| safe_profile_name(name)) {
            stems.insert(stem.to_owned());
        }
    }
    Ok(Some(stems))
}

fn read_rename_payload<T>(
    old_path: &Path,
    new_path: &Path,
    active_json: Option<String>,
    parse: fn(&str) -> Result<T, ConfigError>,
    encode: fn(&T) -> Result<String, ConfigError>,
) -> Result<String, ConfigError> {
    match active_json {
        Some(json) => Ok(json),
        None => {
            let loaded =
                read_with_backup(old_path, parse)?.ok_or_else(|| missing_profile(old_path))?;
            encode(&loaded).map_err(|error| error.at(new_path))
        }
    }
}

fn cleanup_old_profile(old_path: &Path, ignore_errors: bool) -> Result<(), ConfigError> {
    for candidate in [&backup_path(old_path), old_path] {
        match fs::remove_file(candidate) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) if !ignore_errors => return Err(ConfigError::io(candidate, error)),
            Err(_) => (),
        }
    }
    let dir = old_path.parent().expect("profile directory");
    if ignore_errors {
        let _ = sync_directory(dir);
        Ok(())
    } else {
        sync_directory(dir)
    }
}

fn active_profile_name<'a>(global: &'a GlobalConfig, kind: &str) -> &'a str {
    if kind == "user" {
        &global.selected_user_profile
    } else {
        &global.selected_settings_profile
    }
}

fn matches_profile_name(candidate: &str, active: &str) -> bool {
    candidate == active || (cfg!(windows) && candidate.eq_ignore_ascii_case(active))
}

fn missing_profile(path: &Path) -> ConfigError {
    ConfigError::io(
        path,
        io::Error::new(io::ErrorKind::NotFound, "profile does not exist"),
    )
}

#[cfg(test)]
#[test]
fn overlay_placement_survives_independent_desktop_writes() {
    let dir = std::env::temp_dir().join(format!("dangofbt-overlay-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let store = ConfigStore::new(&dir);
    store.save_ui_preferences(br#"{"theme":"dark"}"#).unwrap();
    assert_eq!(store.load_overlay_preferences().unwrap(), None);
    store
        .save_overlay_preferences(br#"{"distance":1.0}"#)
        .unwrap();
    store
        .save_overlay_preferences(br#"{"distance":1.5}"#)
        .unwrap();
    assert_eq!(
        store.load_ui_preferences().unwrap().as_deref(),
        Some(r#"{"theme":"dark"}"#)
    );
    store.save_ui_preferences(br#"{"theme":"light"}"#).unwrap();
    let reopened = ConfigStore::new(&dir);
    assert_eq!(
        reopened.load_overlay_preferences().unwrap().as_deref(),
        Some(r#"{"distance":1.5}"#)
    );
    fs::remove_dir_all(dir).unwrap();
}
