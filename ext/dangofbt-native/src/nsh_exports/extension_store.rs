//! DangoFBT stages verified extensions in `next.nshpkg` for the next launch.
//! Disabled packages live outside `updates/extensions/`. Keep the running
//! session's assets and trials in place until NSH has finished with them.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod revocations;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop {
    use std::fs;
    use std::io::{ErrorKind, Read};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{SystemTime, UNIX_EPOCH};

    use nsh_core::JsonValue;
    use nsh_core::element::{System, blocking};
    use nsh_core::runtime::{PackageVersion, UpdaterHost};
    use serde_json::json;

    use super::super::DangoFbtEngineSession;
    use super::revocations;
    use crate::APP_ID;

    /// Directory and package filenames matching `nsh_engine::updates` (asserted equal in tests).
    pub(super) const EXTENSIONS: &str = "extensions";
    const ASSETS: &str = "assets";
    const NEXT: &str = "next.nshpkg";
    pub(super) const TRYING: &str = "trying.nshpkg";
    pub(super) const CURRENT: &str = "current.nshpkg";
    pub(super) const PACKAGE_FILES: [&str; 2] = [CURRENT, NEXT];

    /// Beside `extensions`, where the launcher does not look.
    const DISABLED: &str = "extensions-disabled";
    /// Where a package from a file is written before it takes the place of the one
    /// waiting (`next.nshpkg`).
    const PART: &str = "next.nshpkg.part";
    /// Backup of an existing `next.nshpkg` while a disabled-extension upgrade is enabling.
    const BACKUP: &str = "next.nshpkg.bak";

    /// Upper bound on an extension `.nshpkg` read into memory or verified.
    pub(super) const MAX_PACKAGE_BYTES: u64 = 64 * 1024 * 1024;

    /// Process-wide lock serializing store reads and mutations inside blocking workers.
    /// Never held across `.await` or UI prompts.
    static STORE_LOCK: Mutex<()> = Mutex::new(());

    /// Counter for unique temporary inspection file names.
    static INSPECT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn is_safe_plugin_id(id: &str) -> bool {
        !id.is_empty()
            && id != "."
            && id.len() <= 128
            && !id.contains("..")
            && !id.ends_with('.')
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }

    /// Mirrors `nsh_engine::app_directory::app_dir_name` without depending on `nsh-engine` at runtime.
    fn app_dir_name(id: Option<&str>) -> &str {
        id.filter(|id| {
            !id.is_empty() && !id.contains(['/', '\\', ':', '\0']) && *id != "." && *id != ".."
        })
        .unwrap_or("default")
    }

    /// Mirrors `nsh_engine::storage::support_dir_in`.
    fn support_dir_in(os: &str, env: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
        let env = |name| env(name).filter(|v| !v.as_os_str().is_empty());
        match os {
            "android" => None,
            "macos" | "ios" => env("HOME").map(|home| home.join("Library/Application Support")),
            "windows" => env("APPDATA"),
            _ => env("XDG_DATA_HOME").or_else(|| env("HOME").map(|home| home.join(".local/share"))),
        }
    }

    fn support_dir() -> Option<PathBuf> {
        support_dir_in(std::env::consts::OS, |name| {
            std::env::var_os(name).map(PathBuf::from)
        })
    }

    pub(super) fn updates_dir_for(support_dir: &Path, app_id: &str) -> PathBuf {
        support_dir.join(app_dir_name(Some(app_id))).join("updates")
    }

    /// The app's NSH `updates` directory, the parent of `extensions/`. NSH derives
    /// it from the system's data directory and the app's id, not from the
    /// `nsh.json` `dataDir` of the app's storage.
    fn updates_dir() -> Result<PathBuf, String> {
        let support = support_dir()
            .ok_or_else(|| "this platform has no directory for extension packages".to_owned())?;
        Ok(updates_dir_for(&support, APP_ID))
    }

    /// NSH's verification of one package: of the file it is given, that it is extension
    /// `id`'s and that its build is newer than the third argument's.
    type Verify = Box<dyn Fn(&Path, &str, u64) -> Result<PackageVersion, String> + Send>;

    /// One extension package of the app's store.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct StoredExtension {
        pub id: String,
        pub disabled: bool,
        pub pending_build: Option<u64>,
    }

    /// What a package says of itself, to show before it is installed.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct PackageInfo {
        pub id: String,
        pub name: String,
        pub version: String,
        pub build: u64,
        /// The build the launcher runs now; the package's is newer.
        pub installed_build: u64,
        /// The app it is an extension of, and the host API it was built for (`1.0`).
        pub host: Option<(String, String)>,
        /// What it declares it may reach, when it declares anything.
        pub capabilities: Option<JsonValue>,
        /// The id of the root key whose certified release key signed it.
        pub signer: String,
    }

    /// RAII cleanup for a temporary scratch file written during `inspect_package`.
    struct TempPackageFile(PathBuf);

    impl TempPackageFile {
        fn create(bytes: &[u8]) -> Result<Self, String> {
            let seq = INSPECT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let guard = Self(std::env::temp_dir().join(format!(
                "dangofbt-ext-inspect-{}-{seq}-{nanos}.nshpkg",
                std::process::id(),
            )));
            fs::write(&guard.0, bytes)
                .map_err(|err| format!("failed to write {}: {err}", guard.0.display()))?;
            Ok(guard)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempPackageFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    /// Whether `dir` holds at least one actual extension package file.
    ///
    /// NSH's launcher removes a failed `trying.nshpkg` and cleans `assets/`
    /// without deleting the enclosing `updates/extensions/<id>/` folder.
    /// Treating empty leftover folders as installed entries would show ghost
    /// rows or drop a real disabled package when enabling.
    fn has_any_package(dir: &Path) -> bool {
        PACKAGE_FILES.iter().any(|name| dir.join(name).is_file())
            || trial_files(dir).next().is_some()
    }

    /// NSH owns both the launch trial and each digest-scoped runtime trial.
    pub(super) fn trial_files(dir: &Path) -> impl Iterator<Item = PathBuf> {
        fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| {
                entry.file_name().to_str().is_some_and(|name| {
                    name == TRYING || (name.starts_with("trying-") && name.ends_with(".nshpkg"))
                })
            })
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
    }

    fn require_finished_trials(dir: &Path, id: &str) -> Result<(), String> {
        if trial_files(dir).next().is_some() {
            return Err(format!(
                "extension {id} is still on trial; wait a few seconds and try again"
            ));
        }
        Ok(())
    }

    /// The extension ids that hold at least one package under `dir`, sorted.
    pub(super) fn ids_in(dir: &Path) -> Result<Vec<String>, String> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(format!("failed to read {}: {err}", dir.display())),
        };
        let mut ids = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|err| format!("failed to read {}: {err}", dir.display()))?;
            let path = entry.path();
            if !path.is_dir() || !has_any_package(&path) {
                continue;
            }
            if let Ok(id) = entry.file_name().into_string()
                && is_safe_plugin_id(&id)
            {
                ids.push(id);
            }
        }
        ids.sort();
        Ok(ids)
    }

    /// Rejects an extension id that differs only in ASCII letter case from an
    /// existing directory in either `extensions/` or `extensions-disabled/`.
    /// Windows and default macOS filesystems alias case-only variants while NSH
    /// compares package ids case-sensitively.
    fn ensure_no_case_collision(updates: &Path, id: &str) -> Result<(), String> {
        for sub in [EXTENSIONS, DISABLED] {
            let parent = updates.join(sub);
            let entries = match fs::read_dir(&parent) {
                Ok(entries) => entries,
                Err(err) if err.kind() == ErrorKind::NotFound => continue,
                Err(err) => return Err(format!("failed to read {}: {err}", parent.display())),
            };
            for entry in entries {
                let entry =
                    entry.map_err(|err| format!("failed to read {}: {err}", parent.display()))?;
                if let Ok(existing) = entry.file_name().into_string()
                    && existing != id
                    && existing.eq_ignore_ascii_case(id)
                {
                    return Err(format!(
                        "extension id '{id}' conflicts with existing '{existing}' on case-insensitive filesystems"
                    ));
                }
            }
        }
        Ok(())
    }

    /// The build staged in `next.nshpkg` waiting to run at the next launch.
    ///
    /// Deliberately excludes `trying.nshpkg` (which belongs to the current
    /// session's active trial) so callers can unambiguously distinguish a newly
    /// staged package (including reinstalling a failed build) from a live trial.
    fn pending_build(dir: &Path) -> Option<u64> {
        let bytes = fs::read(dir.join(NEXT)).ok()?;
        let header = nsh_package::verify_signature(&bytes).ok()?;
        Some(header.app().build)
    }

    /// The extensions of the store at `updates`, by id. One installed again while
    /// it was disabled counts as enabled: the launcher runs what it finds.
    pub(super) fn list(updates: &Path) -> Result<Vec<StoredExtension>, String> {
        let extensions_dir = updates.join(EXTENSIONS);
        let disabled_dir = updates.join(DISABLED);
        let mut stored: Vec<StoredExtension> = ids_in(&extensions_dir)?
            .into_iter()
            .map(|id| StoredExtension {
                pending_build: pending_build(&extensions_dir.join(&id)),
                id,
                disabled: false,
            })
            .collect();
        for id in ids_in(&disabled_dir)? {
            if !stored.iter().any(|entry| entry.id == id) {
                stored.push(StoredExtension {
                    pending_build: pending_build(&disabled_dir.join(&id)),
                    id,
                    disabled: true,
                });
            }
        }
        Ok(stored)
    }

    fn reject_symlink(path: &Path) -> Result<(), String> {
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                Err(format!("refusing to modify the link {}", path.display()))
            }
            Ok(_) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("failed to inspect {}: {err}", path.display())),
        }
    }

    /// Deletes `dir` unless it is a link: the directory is NSH's own, never a way
    /// to reach files elsewhere.
    fn remove_tree(dir: &Path) -> Result<(), String> {
        reject_symlink(dir)?;
        fs::remove_dir_all(dir).map_err(|err| format!("failed to remove {}: {err}", dir.display()))
    }

    fn remove_package_files_in(dir: &Path) -> Result<(), String> {
        reject_symlink(dir)?;
        for name in PACKAGE_FILES.into_iter().chain([PART, BACKUP]) {
            let file = dir.join(name);
            if file.exists() {
                fs::remove_file(&file)
                    .map_err(|err| format!("failed to remove {}: {err}", file.display()))?;
            }
        }
        Ok(())
    }

    /// Moves package files between `extensions/<id>` and `extensions-disabled/<id>`
    /// while leaving any extracted `extensions/<id>/assets/` directory intact for
    /// the current session so lazily loaded images keep working until restart.
    /// On the next launch, NSH cleans `assets/` automatically when no package remains.
    fn move_package_files(
        from: &Path,
        to: &Path,
        preserve_from_assets: bool,
    ) -> Result<(), String> {
        reject_symlink(from)?;
        reject_symlink(to)?;
        fs::create_dir_all(to)
            .map_err(|err| format!("failed to create {}: {err}", to.display()))?;
        remove_package_files_in(to)?;

        let mut moved: Vec<&'static str> = Vec::new();
        for name in PACKAGE_FILES {
            let src = from.join(name);
            if src.is_file() {
                let dst = to.join(name);
                if let Err(err) = fs::rename(&src, &dst) {
                    for prev in moved {
                        let _ = fs::rename(to.join(prev), from.join(prev));
                    }
                    return Err(format!("failed to move {}: {err}", src.display()));
                }
                moved.push(name);
            }
        }
        // Package files are now committed in `to`; transient/empty source cleanup
        // is best-effort so a cleanup hiccup cannot fail an already-committed
        // enable/disable or leave rollback state inconsistent.
        for name in [PART, BACKUP] {
            let file = from.join(name);
            if file.exists() {
                let _ = fs::remove_file(file);
            }
        }
        if preserve_from_assets && from.join(ASSETS).exists() {
            // Leave `assets/` in place for the running session.
        } else {
            let _ = remove_tree(from);
        }
        Ok(())
    }

    /// Moves the extension's package files between `extensions/` and the directory
    /// beside it. An extension installed again while it was disabled is enabled:
    /// the new download replaces the copy set aside.
    pub(super) fn set_disabled(updates: &Path, id: &str, disable: bool) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        let installed = updates.join(EXTENSIONS).join(id);
        let disabled = updates.join(DISABLED).join(id);
        require_finished_trials(&installed, id)?;
        let (from, to) = if disable {
            (&installed, &disabled)
        } else {
            (&disabled, &installed)
        };
        if !has_any_package(from) {
            let state = if disable { "installed" } else { "disabled" };
            return Err(format!("extension is not {state}: {id}"));
        }
        if has_any_package(to) {
            // Both directories hold packages: keep the enabled copy and drop the
            // older set-aside copy.
            let dropped = if disable { to } else { from };
            remove_tree(dropped)?;
            if !disable {
                return Ok(());
            }
        } else if to.exists() && (disable || !to.join(ASSETS).exists()) {
            // Clean up an empty leftover directory at `to` (for example after NSH
            // deleted a failed `trying.nshpkg`) while preserving live `assets/`
            // under `extensions/<id>` when re-enabling.
            remove_tree(to)?;
        }
        move_package_files(from, to, disable)
    }

    /// Deletes the extension's package files (enabled and disabled). Preserves
    /// any extracted `extensions/<id>/assets/` directory for the running session
    /// so active UI stays intact until restart; the next launch cleans `assets/`.
    pub(super) fn uninstall(updates: &Path, id: &str) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        let installed = updates.join(EXTENSIONS).join(id);
        require_finished_trials(&installed, id)?;
        let disabled = updates.join(DISABLED).join(id);
        let installed_empty_leftover =
            installed.exists() && !has_any_package(&installed) && !installed.join(ASSETS).exists();
        if !has_any_package(&installed)
            && !has_any_package(&disabled)
            && !installed_empty_leftover
            && !disabled.exists()
        {
            return Err(format!("extension is not installed: {id}"));
        }
        if disabled.exists() {
            remove_tree(&disabled)?;
        }
        if installed.exists() {
            remove_package_files_in(&installed)?;
            if !installed.join(ASSETS).exists() {
                remove_tree(&installed)?;
            }
        }
        Ok(())
    }

    pub(super) fn check_package_size(len: u64, label: &str) -> Result<(), String> {
        if len > MAX_PACKAGE_BYTES {
            return Err(format!(
                "{label} exceeds the {} MiB package size limit",
                MAX_PACKAGE_BYTES / (1024 * 1024)
            ));
        }
        Ok(())
    }

    /// Reads the package's header. Nothing in it is believed before NSH has
    /// verified the package against the app's roots.
    fn describe(bytes: &[u8]) -> Result<PackageInfo, String> {
        check_package_size(bytes.len() as u64, "extension package")?;
        let header = nsh_package::verify_signature(bytes)
            .map_err(|err| format!("not a signed NSH package: {err}"))?;
        let app = header.app();
        let json = serde_json::to_value(&header).map_err(|err| err.to_string())?;
        let host = header.extension().map(|extension| {
            (
                extension.host.clone(),
                format!("{}.{}", extension.api.major, extension.api.minor),
            )
        });
        Ok(PackageInfo {
            id: app.id.clone(),
            name: app.name.clone(),
            version: app.version.clone(),
            build: app.build,
            installed_build: 0,
            host,
            capabilities: json
                .get("capabilities")
                .filter(|value| !value.is_null())
                .cloned(),
            signer: json
                .pointer("/certificate/signer")
                .and_then(JsonValue::as_str)
                .unwrap_or_default()
                .to_owned(),
        })
    }

    /// The newest build present in `dir`: on trial, installed, or already staged
    /// for the next start; 0 when it has none.
    fn installed_build(dir: &Path) -> u64 {
        trial_files(dir)
            .chain(PACKAGE_FILES.map(|name| dir.join(name)))
            .filter_map(|path| fs::read(path).ok())
            .filter_map(|bytes| nsh_package::verify_signature(&bytes).ok())
            .map(|header| header.app().build)
            .max()
            .unwrap_or(0)
    }

    /// The newest build of `id` anywhere in the store (enabled or disabled).
    fn store_installed_build(updates: &Path, id: &str) -> u64 {
        let enabled = updates.join(EXTENSIONS).join(id);
        let disabled = updates.join(DISABLED).join(id);
        installed_build(&enabled).max(installed_build(&disabled))
    }

    fn read_package_file(path: &Path) -> Result<Vec<u8>, String> {
        read_package_file_with_limit(path, MAX_PACKAGE_BYTES)
    }

    fn read_package_file_with_limit(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
        if path.is_dir() {
            return Err(format!("{} is a folder, not a package", path.display()));
        }
        let file = fs::File::open(path)
            .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
        let meta = file
            .metadata()
            .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
        if meta.is_dir() {
            return Err(format!("{} is a folder, not a package", path.display()));
        }
        if meta.len() > max_bytes {
            return Err(format!(
                "{} exceeds the {} MiB package size limit",
                path.display(),
                max_bytes / (1024 * 1024)
            ));
        }
        let mut bytes = Vec::with_capacity(meta.len().min(max_bytes) as usize);
        file.take(max_bytes.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
        if bytes.len() as u64 > max_bytes {
            return Err(format!(
                "{} exceeds the {} MiB package size limit",
                path.display(),
                max_bytes / (1024 * 1024)
            ));
        }
        Ok(bytes)
    }

    fn cleanup_empty_install_dirs(updates: &Path, installed: &Path, created_installed: bool) {
        if created_installed {
            let _ = fs::remove_dir(installed);
            let _ = fs::remove_dir(updates.join(EXTENSIONS));
        }
    }

    /// Verifies `bytes` as the next start will run it: an extension of this app,
    /// signed by a release key one of the app's extension roots certifies, for an
    /// API the app offers, and newer than what is installed. `verify` is NSH's own
    /// (`UpdaterHost::verify_extension`), run on a scratch temp file. Never touches
    /// `updates/extensions/<id>/`.
    pub(super) fn inspect_package<V>(
        updates: &Path,
        bytes: &[u8],
        verify: V,
    ) -> Result<PackageInfo, String>
    where
        V: Fn(&Path, &str, u64) -> Result<PackageVersion, String>,
    {
        let mut info = describe(bytes)?;
        if !is_safe_plugin_id(&info.id) {
            return Err(format!("invalid extension id: {}", info.id));
        }
        ensure_no_case_collision(updates, &info.id)?;
        info.installed_build = store_installed_build(updates, &info.id);
        let scratch = TempPackageFile::create(bytes)?;
        verify(scratch.path(), &info.id, info.installed_build)?;
        Ok(info)
    }

    /// Makes the verified package bytes the one the launcher tries at the next
    /// start: it runs on trial, and stays once it proves it runs. The package is
    /// verified and replaces `next.nshpkg` in its current directory first; a
    /// disabled extension is enabled only after `next.nshpkg` is in place, so any
    /// failure keeps the old package and its disabled state intact.
    pub(super) fn install_package<V>(
        updates: &Path,
        bytes: &[u8],
        verify: V,
    ) -> Result<(PackageInfo, Vec<StoredExtension>), String>
    where
        V: Fn(&Path, &str, u64) -> Result<PackageVersion, String>,
    {
        let mut info = describe(bytes)?;
        if !is_safe_plugin_id(&info.id) {
            return Err(format!("invalid extension id: {}", info.id));
        }
        ensure_no_case_collision(updates, &info.id)?;
        let installed = updates.join(EXTENSIONS).join(&info.id);
        let disabled = updates.join(DISABLED).join(&info.id);
        let installed_has_pkg = has_any_package(&installed);
        let disabled_has_pkg = has_any_package(&disabled);
        let stage_in_disabled = disabled_has_pkg && !installed_has_pkg;
        info.installed_build = store_installed_build(updates, &info.id);

        let installed_existed = installed.exists();
        let stage_dir = if stage_in_disabled {
            &disabled
        } else {
            fs::create_dir_all(&installed)
                .map_err(|err| format!("failed to create {}: {err}", installed.display()))?;
            &installed
        };
        let created_installed = !stage_in_disabled && !installed_existed;
        let part = stage_dir.join(PART);
        if let Err(err) = fs::write(&part, bytes) {
            let _ = fs::remove_file(&part);
            cleanup_empty_install_dirs(updates, &installed, created_installed);
            return Err(format!("failed to write {}: {err}", part.display()));
        }
        if let Err(err) = verify(&part, &info.id, info.installed_build) {
            let _ = fs::remove_file(&part);
            cleanup_empty_install_dirs(updates, &installed, created_installed);
            return Err(err);
        }

        let next = stage_dir.join(NEXT);
        let backup = stage_dir.join(BACKUP);
        let backed_up_next = if stage_in_disabled && next.is_file() {
            fs::rename(&next, &backup).map_err(|err| {
                let _ = fs::remove_file(&part);
                format!("failed to back up {}: {err}", next.display())
            })?;
            true
        } else {
            false
        };
        if let Err(err) = fs::rename(&part, &next) {
            let _ = fs::remove_file(&part);
            if backed_up_next {
                let _ = fs::rename(&backup, &next);
            }
            cleanup_empty_install_dirs(updates, &installed, created_installed);
            return Err(format!("failed to save {}: {err}", next.display()));
        }

        if stage_in_disabled {
            if let Err(err) = set_disabled(updates, &info.id, false) {
                // Roll back the staged `next.nshpkg` so the disabled extension
                // stays intact and retrying the same build is not blocked.
                if backed_up_next {
                    let _ = fs::rename(&backup, &next);
                } else {
                    let _ = fs::remove_file(&next);
                }
                return Err(err);
            }
        } else if disabled.exists() {
            remove_tree(&disabled)?;
        }
        Ok((info, list(updates)?))
    }

    fn store_json(stored: &[StoredExtension]) -> JsonValue {
        JsonValue::Array(
            stored
                .iter()
                .map(|entry| {
                    let mut map = serde_json::Map::new();
                    map.insert("id".to_owned(), json!(entry.id));
                    map.insert("disabled".to_owned(), json!(entry.disabled));
                    if let Some(build) = entry.pending_build {
                        map.insert("pendingBuild".to_owned(), json!(build));
                    }
                    JsonValue::Object(map)
                })
                .collect(),
        )
    }

    fn info_json(info: &PackageInfo) -> JsonValue {
        json!({
            "id": info.id,
            "name": info.name,
            "version": info.version,
            "build": info.build,
            "installedBuild": info.installed_build,
            "host": info.host.as_ref().map(|(host, _)| host),
            "api": info.host.as_ref().map(|(_, api)| api),
            "capabilities": info.capabilities,
            "signer": info.signer,
        })
    }

    pub(super) fn lock_store() -> std::sync::MutexGuard<'static, ()> {
        STORE_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Builds NSH's own extension verifier from an owned `UpdaterHost` so it can
    /// execute on a background blocking worker without borrowing `System`.
    fn build_verifier(
        host: Option<Arc<dyn UpdaterHost>>,
        updates: PathBuf,
    ) -> Result<Verify, String> {
        let host = host.ok_or("this build runs no extension packages")?;
        let config = host
            .config()
            .ok_or("the app has no extension configuration")?;
        let config = nsh_updater::Config::parse(&config).map_err(|err| err.to_string())?;
        let roots: Vec<String> = config.extension_roots().to_vec();
        if roots.is_empty() {
            return Err("the app trusts no extension signer".into());
        }
        Ok(Box::new(move |file, id, newer_than| {
            host.verify_extension(file, &updates, id, &roots, newer_than)
        }))
    }

    impl DangoFbtEngineSession {
        pub(in crate::nsh_exports) async fn list_extension_store_impl() -> Result<JsonValue, String>
        {
            blocking(|| {
                let _guard = lock_store();
                Ok(store_json(&list(&updates_dir()?)?))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn set_extension_disabled_impl(
            id: String,
            disable: bool,
        ) -> Result<JsonValue, String> {
            blocking(move || {
                let _guard = lock_store();
                let updates = updates_dir()?;
                set_disabled(&updates, &id, disable)?;
                Ok(store_json(&list(&updates)?))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn uninstall_extension_impl(
            id: String,
        ) -> Result<JsonValue, String> {
            blocking(move || {
                let _guard = lock_store();
                let updates = updates_dir()?;
                uninstall(&updates, &id)?;
                Ok(store_json(&list(&updates)?))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn read_extension_file_impl(
            path: String,
        ) -> Result<Vec<u8>, String> {
            blocking(move || read_package_file(Path::new(&path)))
                .await
                .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn inspect_extension_bytes_impl(
            bytes: Vec<u8>,
            sys: System,
        ) -> Result<JsonValue, String> {
            let updater = sys.updater.clone();
            blocking(move || {
                let _guard = lock_store();
                let updates = updates_dir()?;
                let verify = build_verifier(updater, updates.clone())?;
                let info = inspect_package(&updates, &bytes, verify)?;
                Ok(info_json(&info))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn install_extension_bytes_impl(
            bytes: Vec<u8>,
            sys: System,
        ) -> Result<JsonValue, String> {
            let updater = sys.updater.clone();
            blocking(move || {
                let _guard = lock_store();
                let updates = updates_dir()?;
                let verify = build_verifier(updater, updates.clone())?;
                let (_, stored) = install_package(&updates, &bytes, verify)?;
                Ok(store_json(&stored))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn sync_extension_revocations_impl(
            sys: System,
        ) -> Result<JsonValue, String> {
            let updater = sys.updater.clone();
            blocking(move || {
                let updates = updates_dir()?;
                revocations::sync_extension_revocations_blocking(
                    updater.as_deref(),
                    APP_ID,
                    &updates,
                )
            })
            .await
            .map_err(|err| err.to_string())?
        }
    }

    #[cfg(test)]
    mod tests {
        use std::fs;
        use std::path::{Path, PathBuf};
        use std::sync::{Arc, Barrier};
        use std::thread;
        use std::time::{SystemTime, UNIX_EPOCH};

        use nsh_core::JsonValue;
        use nsh_core::element::System;
        use nsh_core::runtime::{PackageVersion, UpdaterHost, UpdaterSink};
        use nsh_package::{HostProfile, SecretKey, build, certify};
        use serde_json::json;

        use super::{
            CURRENT, DISABLED, EXTENSIONS, MAX_PACKAGE_BYTES, NEXT, PART, StoredExtension, TRYING,
            build_verifier, check_package_size, info_json, inspect_package, install_package, list,
            lock_store, read_package_file, set_disabled, support_dir, support_dir_in, uninstall,
            updates_dir_for,
        };

        struct TempDir(PathBuf);

        impl TempDir {
            fn new(label: &str) -> Self {
                let dir = std::env::temp_dir().join(format!(
                    "dangofbt-extension-store-{}-{label}-{}",
                    std::process::id(),
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos()
                ));
                let _ = fs::remove_dir_all(&dir);
                fs::create_dir_all(&dir).unwrap();
                Self(dir)
            }

            /// Writes an installed extension: `updates/extensions/<id>/current.nshpkg`.
            fn install(&self, id: &str) -> PathBuf {
                let dir = self.0.join(EXTENSIONS).join(id);
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join(CURRENT), id).unwrap();
                dir
            }

            fn disabled_dir(&self, id: &str) -> PathBuf {
                self.0.join(DISABLED).join(id)
            }
        }

        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        fn entry(id: &str, disabled: bool) -> StoredExtension {
            StoredExtension {
                id: id.to_owned(),
                disabled,
                pending_build: None,
            }
        }

        fn pending_entry(id: &str, disabled: bool, build: u64) -> StoredExtension {
            StoredExtension {
                id: id.to_owned(),
                disabled,
                pending_build: Some(build),
            }
        }

        #[test]
        fn constants_and_paths_match_nsh_engine_exactly() {
            assert_eq!(EXTENSIONS, nsh_engine::updates::EXTENSIONS);
            assert_eq!(NEXT, nsh_engine::updates::NEXT);
            assert_eq!(TRYING, nsh_engine::updates::TRYING);
            assert_eq!(CURRENT, nsh_engine::updates::CURRENT);
            assert_eq!(support_dir(), nsh_engine::support_dir());

            let support = Path::new("/data");
            assert_eq!(
                updates_dir_for(support, crate::APP_ID),
                nsh_engine::updates::updates_dir(support, crate::APP_ID)
            );
            assert_eq!(
                support_dir_in("windows", |k| (k == "APPDATA")
                    .then(|| PathBuf::from("C:/AppData"))),
                Some(PathBuf::from("C:/AppData"))
            );
            assert_eq!(
                support_dir_in("macos", |k| (k == "HOME")
                    .then(|| PathBuf::from("/Users/a"))),
                Some(PathBuf::from("/Users/a/Library/Application Support"))
            );
            assert_eq!(
                support_dir_in("linux", |k| (k == "XDG_DATA_HOME")
                    .then(|| PathBuf::from("/xdg"))),
                Some(PathBuf::from("/xdg"))
            );
            assert_eq!(
                support_dir_in("linux", |k| match k {
                    "XDG_DATA_HOME" => Some(PathBuf::new()),
                    "HOME" => Some(PathBuf::from("/home/u")),
                    _ => None,
                }),
                Some(PathBuf::from("/home/u/.local/share"))
            );
            assert_eq!(
                support_dir_in("android", |_| Some(PathBuf::from("/x"))),
                None
            );
        }

        #[test]
        fn a_store_without_extensions_lists_empty() {
            let root = TempDir::new("empty");
            assert_eq!(list(&root.0).unwrap(), Vec::new());
        }

        #[test]
        fn empty_leftover_enabled_dir_is_hidden_and_does_not_discard_disabled_package() {
            let root = TempDir::new("ghost-dir");
            let enabled = root.install("dev.example.tools");
            set_disabled(&root.0, "dev.example.tools", true).unwrap();
            // Simulate NSH removing a failed `trying.nshpkg` while leaving the folder behind.
            fs::create_dir_all(&enabled).unwrap();

            assert_eq!(
                list(&root.0).unwrap(),
                vec![entry("dev.example.tools", true)]
            );

            // Re-enabling must clean up the empty leftover directory and restore the real package.
            set_disabled(&root.0, "dev.example.tools", false).unwrap();
            assert_eq!(
                fs::read(enabled.join(CURRENT)).unwrap(),
                b"dev.example.tools"
            );
            assert!(!root.disabled_dir("dev.example.tools").exists());
            assert_eq!(
                list(&root.0).unwrap(),
                vec![entry("dev.example.tools", false)]
            );
        }

        #[test]
        fn empty_enabled_dir_without_disabled_copy_lists_empty_and_can_be_uninstalled() {
            let root = TempDir::new("ghost-only");
            let empty = root.0.join(EXTENSIONS).join("dev.example.ghost");
            fs::create_dir_all(&empty).unwrap();

            assert_eq!(list(&root.0).unwrap(), Vec::new());
            assert!(set_disabled(&root.0, "dev.example.ghost", true).is_err());
            uninstall(&root.0, "dev.example.ghost").unwrap();
            assert!(!empty.exists());
        }

        #[test]
        fn disabling_moves_the_package_beside_the_store_and_enabling_moves_it_back() {
            let root = TempDir::new("disable");
            let dir = root.install("dev.example.tools");
            root.install("dev.example.other");

            set_disabled(&root.0, "dev.example.tools", true).unwrap();
            assert!(!dir.exists(), "nothing stays for the launcher to run");
            assert_eq!(
                fs::read(root.disabled_dir("dev.example.tools").join(CURRENT)).unwrap(),
                b"dev.example.tools",
                "the package is kept as it was"
            );
            assert_eq!(
                list(&root.0).unwrap(),
                vec![
                    entry("dev.example.other", false),
                    entry("dev.example.tools", true),
                ]
            );

            set_disabled(&root.0, "dev.example.tools", false).unwrap();
            assert!(dir.is_dir());
            assert!(!root.disabled_dir("dev.example.tools").exists());
            assert_eq!(
                list(&root.0).unwrap(),
                vec![
                    entry("dev.example.other", false),
                    entry("dev.example.tools", false),
                ]
            );
        }

        #[test]
        fn enabling_an_extension_installed_again_keeps_the_new_download() {
            let root = TempDir::new("enabled-again");
            let installed = root.install("dev.example.tools");
            set_disabled(&root.0, "dev.example.tools", true).unwrap();
            fs::create_dir_all(&installed).unwrap();
            fs::write(installed.join(NEXT), b"newer build").unwrap();

            set_disabled(&root.0, "dev.example.tools", false).unwrap();
            assert_eq!(fs::read(installed.join(NEXT)).unwrap(), b"newer build");
            assert!(!installed.join(CURRENT).exists());
            assert!(!root.disabled_dir("dev.example.tools").exists());
            assert_eq!(
                list(&root.0).unwrap(),
                vec![entry("dev.example.tools", false)]
            );
        }

        #[test]
        fn disabling_an_extension_installed_again_replaces_the_copy_set_aside() {
            let root = TempDir::new("disabled-again");
            let installed = root.install("dev.example.tools");
            set_disabled(&root.0, "dev.example.tools", true).unwrap();
            fs::create_dir_all(&installed).unwrap();
            fs::write(installed.join(NEXT), b"newer build").unwrap();

            set_disabled(&root.0, "dev.example.tools", true).unwrap();
            let set_aside = root.disabled_dir("dev.example.tools");
            assert!(!installed.exists());
            assert_eq!(fs::read(set_aside.join(NEXT)).unwrap(), b"newer build");
            assert!(!set_aside.join(CURRENT).exists());
        }

        #[test]
        fn uninstall_deletes_the_enabled_and_the_disabled_directory() {
            let root = TempDir::new("uninstall");
            let enabled = root.install("dev.example.enabled");
            let disabled = root.install("dev.example.disabled");
            set_disabled(&root.0, "dev.example.disabled", true).unwrap();

            uninstall(&root.0, "dev.example.enabled").unwrap();
            uninstall(&root.0, "dev.example.disabled").unwrap();
            assert!(!enabled.exists());
            assert!(!disabled.exists());
            assert_eq!(list(&root.0).unwrap(), Vec::new());
        }

        #[test]
        fn unknown_and_unsafe_ids_including_trailing_dot_are_refused() {
            let root = TempDir::new("refused");
            let dir = root.install("dev.example.tools");

            assert!(set_disabled(&root.0, "dev.example.missing", true).is_err());
            assert!(set_disabled(&root.0, "dev.example.tools", false).is_err());
            assert!(uninstall(&root.0, "dev.example.missing").is_err());
            for id in [
                "",
                ".",
                "..",
                "../dev.example.tools",
                "sub/dir",
                "a\\b",
                "dev.example.trailing.",
            ] {
                assert!(set_disabled(&root.0, id, true).is_err(), "{id:?}");
                assert!(uninstall(&root.0, id).is_err(), "{id:?}");
            }
            assert_eq!(fs::read(dir.join(CURRENT)).unwrap(), b"dev.example.tools");
            assert_eq!(
                list(&root.0).unwrap(),
                vec![entry("dev.example.tools", false)]
            );
        }

        #[test]
        fn the_store_crosses_the_bridge_as_id_and_disabled_flag() {
            let root = TempDir::new("json");
            root.install("dev.example.tools");
            set_disabled(&root.0, "dev.example.tools", true).unwrap();

            let stored = super::store_json(&list(&root.0).unwrap());
            assert_eq!(
                stored,
                JsonValue::Array(vec![json!({
                    "id": "dev.example.tools",
                    "disabled": true,
                })])
            );
        }

        #[test]
        fn disabling_and_uninstalling_are_refused_while_trial_is_active_on_disk() {
            let root = TempDir::new("active-trial-guard");
            let dir = root.install("dev.example.tools");
            fs::write(dir.join(TRYING), b"on trial").unwrap();

            let disable_err = set_disabled(&root.0, "dev.example.tools", true).unwrap_err();
            assert!(disable_err.contains("trial"), "{disable_err}");
            let uninstall_err = uninstall(&root.0, "dev.example.tools").unwrap_err();
            assert!(uninstall_err.contains("trial"), "{uninstall_err}");
            assert!(dir.join(TRYING).is_file());
        }

        #[test]
        fn runtime_trial_counts_as_installed_until_nsh_finishes_it() {
            let app = App::new("runtime-trial");
            let id = extension_id();
            let updates = app.updates();
            let dir = updates.join(EXTENSIONS).join(&id);
            fs::create_dir_all(&dir).unwrap();
            let bytes = app.package(&id, crate::APP_ID, (1, 0), 3);
            let trial = dir.join(format!("trying-{}.nshpkg", "a".repeat(64)));
            fs::write(&trial, &bytes).unwrap();

            assert_eq!(list(&updates).unwrap(), [entry(&id, false)]);
            assert_eq!(super::installed_build(&dir), 3);
            assert!(set_disabled(&updates, &id, true).is_err());
            assert!(uninstall(&updates, &id).is_err());
            assert_eq!(fs::read(&trial).unwrap(), bytes);

            fs::rename(trial, dir.join(CURRENT)).unwrap();
            set_disabled(&updates, &id, true).unwrap();
            assert_eq!(list(&updates).unwrap(), [entry(&id, true)]);
        }

        /// The app as `nsh package` writes it and as its engine gives it to
        /// `nsh/updater`: a root its extensions must be signed under, and NSH's
        /// verification of a package with that configuration.
        struct App {
            dir: TempDir,
            resources: PathBuf,
            data: PathBuf,
            root: SecretKey,
            release: SecretKey,
            certificate: nsh_package::Certificate,
        }

        impl App {
            fn new(label: &str) -> Self {
                let (root, release, own) = (
                    SecretKey::generate().unwrap(),
                    SecretKey::generate().unwrap(),
                    SecretKey::generate().unwrap(),
                );
                let certificate = certify(
                    &root,
                    &release.public(),
                    &[format!("{}.*", crate::APP_ID)],
                    0,
                    u64::MAX,
                );
                let dir = TempDir::new(label);
                let resources = dir.0.join("nsh");
                let data = dir.0.join("data");
                fs::create_dir_all(resources.join("assets")).unwrap();
                fs::write(
                    resources.join("assets/nsh-updater.json"),
                    json!({
                        "id": crate::APP_ID, "version": "1.0.0", "github": "o/r", "build": 1,
                        "packages": { "roots": [own.public().to_base64()] },
                        "extensions": {
                            "api": "1.0",
                            "roots": [root.public().to_base64()],
                        },
                    })
                    .to_string(),
                )
                .unwrap();
                Self {
                    dir,
                    resources,
                    data,
                    root,
                    release,
                    certificate,
                }
            }

            fn updates(&self) -> PathBuf {
                updates_dir_for(&self.data, crate::APP_ID)
            }

            /// Build `build` of the extension `id` of `host` for host API `api`.
            fn package(&self, id: &str, host: &str, api: (u32, u32), build_number: u64) -> Vec<u8> {
                let contents = nsh_package::Contents::new(
                    nsh_package::App {
                        id: id.into(),
                        name: "Tools".into(),
                        version: format!("0.1.{build_number}"),
                        build: build_number,
                    },
                    format!("export default () => {build_number};"),
                )
                .extension(nsh_package::Extension::new(
                    host,
                    nsh_package::ApiVersion::new(api.0, api.1),
                ));
                build(&contents, &self.release, &self.certificate).unwrap()
            }

            /// Launches the app as its launcher does and returns the full `Launch`.
            fn launch(&self) -> nsh_engine::updates::Launch {
                let shipped =
                    nsh_engine::Bundle::source("1".into()).with_app_id(Some(crate::APP_ID));
                let host = HostProfile::new(nsh_package::RUNTIME_VERSION);
                nsh_engine::updates::launch(shipped, &self.resources, Some(&self.data), &host)
            }

            fn launched_ids(&self) -> Vec<String> {
                self.launch()
                    .extensions()
                    .iter()
                    .map(|extension| extension.id.clone())
                    .collect()
            }

            /// Launches and invokes NSH's real `ExtensionTrial::healthy()`, committing
            /// the trust receipt and promoting `trying.nshpkg` to `current.nshpkg`.
            fn launch_and_accept_trial(&self, id: &str) {
                let launch = self.launch();
                let ext = launch
                    .extensions()
                    .iter()
                    .find(|ext| ext.id == id)
                    .expect("expected extension to launch");
                ext.trial
                    .as_ref()
                    .expect("expected active trial handle")
                    .healthy();
            }

            /// The files of the extension's directory, sorted.
            fn files_of(&self, id: &str) -> Vec<String> {
                let Ok(entries) = fs::read_dir(self.updates().join(EXTENSIONS).join(id)) else {
                    return Vec::new();
                };
                let mut names: Vec<String> = entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                names
            }
        }

        /// The running app as its engine hands it to native code: the updater NSH
        /// verifies packages with.
        struct RunningApp {
            config: Vec<u8>,
            roots: Vec<String>,
            updates: PathBuf,
        }

        impl RunningApp {
            fn of(app: &App) -> Self {
                let config = fs::read(app.resources.join("assets/nsh-updater.json")).unwrap();
                let roots = nsh_updater::Config::parse(&config)
                    .unwrap()
                    .extension_roots()
                    .to_vec();
                Self {
                    config,
                    roots,
                    updates: app.updates(),
                }
            }
        }

        impl UpdaterHost for RunningApp {
            fn config(&self) -> Option<Vec<u8>> {
                Some(self.config.clone())
            }

            fn get(&self, _url: &str, _from: u64, _sink: UpdaterSink<'_>) -> Result<(), String> {
                Err("nothing is downloaded in a test".into())
            }

            fn verify_extension(
                &self,
                file: &Path,
                updates: &Path,
                id: &str,
                roots: &[String],
                newer_than: u64,
            ) -> Result<PackageVersion, String> {
                let app = nsh_engine::updates::verify_extension_download(
                    file,
                    updates,
                    id,
                    &self.config,
                    &nsh_engine::Policy::default(),
                    roots,
                    newer_than,
                    &HostProfile::new(nsh_package::RUNTIME_VERSION),
                )?;
                let mut verified = PackageVersion::default();
                verified.version = app.version;
                verified.build = app.build;
                Ok(verified)
            }
        }

        fn system_of(app: &App) -> System {
            System::default().with_updater(Some(Arc::new(RunningApp::of(app))))
        }

        fn extension_id() -> String {
            format!("{}.tools", crate::APP_ID)
        }

        fn verifier_of(
            app: &App,
        ) -> impl Fn(&Path, &str, u64) -> Result<PackageVersion, String> + '_ {
            let running = RunningApp::of(app);
            move |file, id, newer_than| {
                running.verify_extension(file, &running.updates, id, &running.roots, newer_than)
            }
        }

        fn inspect_file(app: &App, path: &Path) -> Result<super::PackageInfo, String> {
            let bytes = read_package_file(path)?;
            inspect_bytes(app, &bytes)
        }

        fn install_file(
            app: &App,
            path: &Path,
        ) -> Result<(super::PackageInfo, Vec<StoredExtension>), String> {
            let bytes = read_package_file(path)?;
            install_bytes(app, &bytes)
        }

        fn inspect_bytes(app: &App, bytes: &[u8]) -> Result<super::PackageInfo, String> {
            inspect_package(&app.updates(), bytes, verifier_of(app))
        }

        fn install_bytes(
            app: &App,
            bytes: &[u8],
        ) -> Result<(super::PackageInfo, Vec<StoredExtension>), String> {
            install_package(&app.updates(), bytes, verifier_of(app))
        }

        #[test]
        fn the_verifier_is_nsh_s_own_check_with_the_running_app_s_configuration() {
            let app = App::new("verifier");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 1)).unwrap();

            let (sys, updates) = (system_of(&app), app.updates());
            let verify = build_verifier(sys.updater.clone(), updates).unwrap();
            assert_eq!(verify(&file, &id, 0).unwrap().build, 1);

            let mut tampered = fs::read(&file).unwrap();
            let at = tampered.len() / 2;
            tampered[at] ^= 1;
            fs::write(&file, tampered).unwrap();
            assert!(verify(&file, &id, 0).is_err());

            // A development run has no updater: nothing can be verified.
            assert!(build_verifier(System::default().updater.clone(), app.updates()).is_err());
        }

        #[test]
        fn inspecting_a_package_reports_what_nsh_verified_without_touching_updates_dir() {
            let app = App::new("inspect");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();

            let info = inspect_file(&app, &file).unwrap();
            assert_eq!(
                info,
                super::PackageInfo {
                    id: id.clone(),
                    name: "Tools".into(),
                    version: "0.1.2".into(),
                    build: 2,
                    installed_build: 0,
                    host: Some((crate::APP_ID.into(), "1.0".into())),
                    capabilities: None,
                    signer: app.root.public().id(),
                }
            );
            assert_eq!(
                info_json(&info),
                json!({
                    "id": id,
                    "name": "Tools",
                    "version": "0.1.2",
                    "build": 2,
                    "installedBuild": 0,
                    "host": crate::APP_ID,
                    "api": "1.0",
                    "capabilities": null,
                    "signer": app.root.public().id(),
                })
            );
            assert!(
                !app.updates().join(EXTENSIONS).exists(),
                "inspect must never create updates/extensions/"
            );
            assert_eq!(list(&app.updates()).unwrap(), Vec::new());
        }

        #[test]
        fn second_desktop_launch_leaves_pending_and_running_extensions_alone() {
            let app = App::new("second-launch");
            fs::write(app.resources.join("app.json"), r#"{"singleInstance":true}"#).unwrap();
            let pending = extension_id();
            let running = format!("{}.running", crate::APP_ID);
            for id in [&pending, &running] {
                install_bytes(&app, &app.package(id, crate::APP_ID, (1, 0), 2)).unwrap();
            }
            let dir = app.updates().join(EXTENSIONS).join(&running);
            fs::rename(dir.join(NEXT), dir.join(TRYING)).unwrap();
            let primary = fs::File::create(app.updates().join("lock")).unwrap();
            primary.lock().unwrap();

            assert!(app.launched_ids().is_empty());
            assert_eq!(app.files_of(&pending), [NEXT]);
            assert_eq!(app.files_of(&running), [TRYING]);

            drop(primary);
            app.launch_and_accept_trial(&pending);
            assert_eq!(app.files_of(&pending), [CURRENT]);
            assert!(!dir.join(TRYING).exists());
        }

        #[test]
        fn real_trial_healthy_and_failed_callbacks_keep_store_consistent() {
            let app = App::new("real-trial");
            let id = extension_id();
            let updates = app.updates();

            // Install build 2 and launch -> trial active on disk.
            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            let launch1 = app.launch();
            let ext1 = launch1
                .extensions()
                .iter()
                .find(|e| e.id == id)
                .expect("build 2 launched");
            assert!(updates.join(EXTENSIONS).join(&id).join(TRYING).is_file());

            // Disable/uninstall refused while trial is active.
            assert!(set_disabled(&updates, &id, true).is_err());
            assert!(uninstall(&updates, &id).is_err());

            // Real trial healthy commits trust receipt & promotes trying -> current.
            ext1.trial.as_ref().unwrap().healthy();
            assert_eq!(app.files_of(&id), vec![CURRENT]);

            // Now disabling and re-enabling works cleanly.
            set_disabled(&updates, &id, true).unwrap();
            assert_eq!(app.launched_ids(), Vec::<String>::new());
            set_disabled(&updates, &id, false).unwrap();
            assert_eq!(app.launched_ids(), std::slice::from_ref(&id));

            // Install build 3 -> launch -> real trial failure removes trying, keeping build 2.
            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();
            let launch2 = app.launch();
            let ext2 = launch2
                .extensions()
                .iter()
                .find(|e| e.id == id)
                .expect("build 3 launched");
            let err = nsh_engine::AppError::new(nsh_engine::AppErrorKind::Uncaught, "bad upgrade");
            ext2.trial.as_ref().unwrap().failed(&err);
            assert!(!updates.join(EXTENSIONS).join(&id).join(TRYING).exists());
            assert!(updates.join(EXTENSIONS).join(&id).join(CURRENT).is_file());
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, false)]);

            // Fresh extension whose first trial fails leaves an empty folder -> hidden from list.
            let id2 = format!("{}.flaky", crate::APP_ID);
            install_bytes(&app, &app.package(&id2, crate::APP_ID, (1, 0), 1)).unwrap();
            let launch3 = app.launch();
            let ext3 = launch3
                .extensions()
                .iter()
                .find(|e| e.id == id2)
                .expect("flaky launched");
            ext3.trial.as_ref().unwrap().failed(&err);
            assert!(!updates.join(EXTENSIONS).join(&id2).join(TRYING).exists());
            assert_eq!(
                list(&updates).unwrap(),
                vec![entry(&id, false)],
                "failed first trial leaves no ghost entry"
            );
        }

        #[test]
        fn upgrading_disabled_extension_with_empty_ghost_enabled_dir_preserves_current_package() {
            let app = App::new("ghost-upgrade");
            let id = extension_id();
            let updates = app.updates();

            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            app.launch_and_accept_trial(&id);
            set_disabled(&updates, &id, true).unwrap();

            // Leave an empty ghost folder under `extensions/<id>`.
            let enabled = updates.join(EXTENSIONS).join(&id);
            fs::create_dir_all(&enabled).unwrap();

            // Upgrade while disabled: must preserve current.nshpkg and stage next.nshpkg.
            let (_, stored) =
                install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();
            assert_eq!(stored, vec![pending_entry(&id, false, 3)]);
            assert!(!updates.join(DISABLED).join(&id).exists());
            assert_eq!(app.files_of(&id), vec![CURRENT, NEXT]);
        }

        #[test]
        fn case_insensitive_id_collision_is_refused() {
            let app = App::new("case-collision");
            let id = extension_id();
            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 1)).unwrap();

            let upper_id = format!("{}.TOOLS", crate::APP_ID);
            let pkg = app.package(&upper_id, crate::APP_ID, (1, 0), 1);
            let err = inspect_bytes(&app, &pkg).unwrap_err();
            assert!(err.contains("case-insensitive"), "{err}");
            let err = install_bytes(&app, &pkg).unwrap_err();
            assert!(err.contains("case-insensitive"), "{err}");
        }

        #[test]
        fn installing_leaves_the_package_where_the_launcher_tries_it_next_start() {
            let app = App::new("install");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();

            let (info, stored) = install_file(&app, &file).unwrap();
            assert_eq!((info.id.as_str(), info.build), (id.as_str(), 2));
            assert_eq!(stored, vec![pending_entry(&id, false, 2)]);
            assert_eq!(app.files_of(&id), vec![NEXT]);

            assert_eq!(app.launched_ids(), std::slice::from_ref(&id));
            assert!(
                app.updates()
                    .join(EXTENSIONS)
                    .join(&id)
                    .join(TRYING)
                    .exists(),
                "a new extension runs on trial"
            );
        }

        #[test]
        fn a_newer_package_replaces_the_one_waiting() {
            let app = App::new("newer");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            let updates = app.updates();
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            install_file(&app, &file).unwrap();
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();

            let (info, _) = install_file(&app, &file).unwrap();
            assert_eq!(info.build, 3);
            assert_eq!(app.files_of(&id), vec![NEXT]);
            assert_eq!(
                fs::read(updates.join(EXTENSIONS).join(&id).join(NEXT))
                    .unwrap()
                    .len(),
                app.package(&id, crate::APP_ID, (1, 0), 3).len()
            );
        }

        #[test]
        fn a_build_not_newer_than_the_running_one_is_refused_and_changes_nothing() {
            let app = App::new("not-newer");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            install_file(&app, &file).unwrap();
            app.launch_and_accept_trial(&id);

            let error = install_file(&app, &file).unwrap_err();
            assert!(error.contains("not newer"), "{error}");
            assert_eq!(app.files_of(&id), vec![CURRENT]);

            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();
            let info = inspect_file(&app, &file).unwrap();
            assert_eq!((info.build, info.installed_build), (3, 2));
        }

        #[test]
        fn a_tampered_or_foreign_package_is_refused_and_nothing_is_written() {
            let app = App::new("refused-package");
            let id = extension_id();
            let updates = app.updates();
            let file = app.dir.0.join("tools.nshpkg");

            let mut tampered = app.package(&id, crate::APP_ID, (1, 0), 2);
            let at = tampered.len() / 2;
            tampered[at] ^= 1;
            fs::write(&file, &tampered).unwrap();
            assert!(install_file(&app, &file).is_err());

            fs::write(&file, app.package(&id, "com.example.other", (1, 0), 2)).unwrap();
            assert!(install_file(&app, &file).is_err());

            let (stranger, root) = (
                SecretKey::generate().unwrap(),
                SecretKey::generate().unwrap(),
            );
            let certificate = certify(
                &root,
                &stranger.public(),
                std::slice::from_ref(&id),
                0,
                u64::MAX,
            );
            let contents = nsh_package::Contents::new(
                nsh_package::App {
                    id: id.clone(),
                    name: "Tools".into(),
                    version: "0.1.2".into(),
                    build: 2,
                },
                "export default () => 2;",
            )
            .extension(nsh_package::Extension::new(
                crate::APP_ID,
                nsh_package::ApiVersion::new(1, 0),
            ));
            fs::write(&file, build(&contents, &stranger, &certificate).unwrap()).unwrap();
            assert!(install_file(&app, &file).is_err());

            assert!(list(&updates).unwrap().is_empty());
            assert!(!updates.join(EXTENSIONS).exists());
        }

        #[test]
        fn a_folder_or_a_missing_file_is_not_a_package() {
            let app = App::new("not-a-package");
            let updates = app.updates();
            let folder = app.dir.0.join("folder");
            fs::create_dir_all(&folder).unwrap();

            for path in [
                folder,
                app.dir.0.join("missing.nshpkg"),
                app.dir.0.join("notes.txt"),
            ] {
                assert!(inspect_file(&app, &path).is_err());
            }
            assert!(!updates.join(EXTENSIONS).exists());
        }

        #[test]
        fn a_picked_package_installs_from_its_bytes_and_leaves_no_scratch_file() {
            let app = App::new("bytes");
            let id = extension_id();
            let package = app.package(&id, crate::APP_ID, (1, 0), 2);

            let info = inspect_bytes(&app, &package).unwrap();
            assert_eq!(info.build, 2);
            assert_eq!(
                app.files_of(&id),
                Vec::<String>::new(),
                "inspecting keeps nothing"
            );

            let (info, stored) = install_bytes(&app, &package).unwrap();
            assert_eq!(info.build, 2);
            assert_eq!(stored, vec![pending_entry(&id, false, 2)]);
            assert_eq!(app.files_of(&id), vec![NEXT]);
            assert_eq!(app.launched_ids(), std::slice::from_ref(&id));
        }

        #[test]
        fn installing_enables_a_disabled_extension() {
            let app = App::new("enable-on-install");
            let id = extension_id();
            let updates = app.updates();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            install_file(&app, &file).unwrap();
            app.launch_and_accept_trial(&id);
            set_disabled(&updates, &id, true).unwrap();

            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();
            let (_, stored) = install_file(&app, &file).unwrap();
            assert_eq!(stored, vec![pending_entry(&id, false, 3)]);
            assert!(!updates.join(DISABLED).join(&id).exists());
            assert_eq!(app.files_of(&id), vec![CURRENT, NEXT]);
            assert_eq!(app.launched_ids(), std::slice::from_ref(&id));

            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            assert!(install_file(&app, &file).is_err());
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, false)]);
        }

        #[test]
        fn refused_install_leaves_a_disabled_extension_disabled() {
            let app = App::new("refused-keeps-disabled");
            let id = extension_id();
            let updates = app.updates();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            install_file(&app, &file).unwrap();
            app.launch_and_accept_trial(&id);
            set_disabled(&updates, &id, true).unwrap();

            assert!(install_file(&app, &file).is_err());
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, true)]);
            assert!(updates.join(DISABLED).join(&id).is_dir());
        }

        #[test]
        fn older_build_cannot_overwrite_a_staged_next_package() {
            let app = App::new("next-build-guard");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            let build3 = app.package(&id, crate::APP_ID, (1, 0), 3);
            fs::write(&file, &build3).unwrap();
            install_file(&app, &file).unwrap();

            let build2 = app.package(&id, crate::APP_ID, (1, 0), 2);
            fs::write(&file, &build2).unwrap();
            assert!(install_file(&app, &file).is_err());

            let next = app.updates().join(EXTENSIONS).join(&id).join(NEXT);
            assert_eq!(fs::read(next).unwrap(), build3);
        }

        #[test]
        fn upgrading_with_both_enabled_and_disabled_dirs_keeps_verified_package_and_cleans_disabled()
         {
            let app = App::new("dual-dirs-upgrade");
            let id = extension_id();
            let updates = app.updates();
            let build2 = app.package(&id, crate::APP_ID, (1, 0), 2);
            install_bytes(&app, &build2).unwrap();
            app.launch_and_accept_trial(&id);
            set_disabled(&updates, &id, true).unwrap();

            let installed = updates.join(EXTENSIONS).join(&id);
            fs::create_dir_all(&installed).unwrap();
            fs::write(installed.join(CURRENT), &build2).unwrap();

            let build3 = app.package(&id, crate::APP_ID, (1, 0), 3);
            let (_, stored) = install_bytes(&app, &build3).unwrap();
            assert_eq!(stored, vec![pending_entry(&id, false, 3)]);
            assert!(!updates.join(DISABLED).join(&id).exists());
            assert_eq!(app.files_of(&id), vec![CURRENT, NEXT]);
            assert_eq!(fs::read(installed.join(NEXT)).unwrap(), build3);
        }

        #[test]
        fn failed_upgrade_of_disabled_extension_preserves_disabled_state_and_existing_packages() {
            let app = App::new("disabled-upgrade-failure");
            let id = extension_id();
            let updates = app.updates();
            let build2 = app.package(&id, crate::APP_ID, (1, 0), 2);
            install_bytes(&app, &build2).unwrap();
            app.launch_and_accept_trial(&id);
            set_disabled(&updates, &id, true).unwrap();

            let build3 = app.package(&id, crate::APP_ID, (1, 0), 3);
            let err = install_package(&updates, &build3, |_, _, _| {
                Err("simulated verify error".into())
            })
            .unwrap_err();
            assert_eq!(err, "simulated verify error");
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, true)]);
            assert!(updates.join(DISABLED).join(&id).join(CURRENT).exists());
            assert!(!updates.join(DISABLED).join(&id).join(PART).exists());
            assert!(!updates.join(EXTENSIONS).join(&id).exists());
        }

        #[test]
        fn concurrent_serialized_installs_and_disable_never_downgrade_or_lose_packages() {
            let app = App::new("concurrent-lock");
            let id = extension_id();
            let updates = app.updates();
            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 1)).unwrap();
            app.launch_and_accept_trial(&id);

            let build2 = app.package(&id, crate::APP_ID, (1, 0), 2);
            let build3 = app.package(&id, crate::APP_ID, (1, 0), 3);
            let updater: Arc<dyn UpdaterHost> = Arc::new(RunningApp::of(&app));
            let barrier = Arc::new(Barrier::new(3));

            let t1 = {
                let updates = updates.clone();
                let updater = Arc::clone(&updater);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    let _guard = lock_store();
                    let verify = build_verifier(Some(updater), updates.clone()).unwrap();
                    install_package(&updates, &build3, verify)
                })
            };
            let t2 = {
                let updates = updates.clone();
                let updater = Arc::clone(&updater);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    let _guard = lock_store();
                    let verify = build_verifier(Some(updater), updates.clone()).unwrap();
                    install_package(&updates, &build2, verify)
                })
            };
            let t3 = {
                let updates = updates.clone();
                let id = id.clone();
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    let _guard = lock_store();
                    let _ = set_disabled(&updates, &id, true);
                })
            };

            let r1 = t1.join().unwrap();
            let r2 = t2.join().unwrap();
            t3.join().unwrap();
            // Build 3 is always newest and must succeed; if build 3 ran first, build 2 must fail.
            assert!(r1.is_ok(), "build 3 must succeed: {r1:?}");
            let stored = list(&updates).unwrap();
            assert_eq!(stored.len(), 1);
            assert_eq!(stored[0].id, id);
            assert_eq!(
                stored[0].pending_build,
                Some(3),
                "build 2 must never overwrite build 3 ({r2:?})"
            );
        }

        #[test]
        fn read_package_file_and_byte_size_check_reject_oversized_inputs() {
            let root = TempDir::new("oversized");
            let file = root.0.join("big.nshpkg");
            fs::write(&file, vec![0u8; 64]).unwrap();
            assert!(super::read_package_file_with_limit(&file, 64).is_ok());
            let err = super::read_package_file_with_limit(&file, 63).unwrap_err();
            assert!(err.contains("package size limit"), "unexpected err: {err}");

            assert!(check_package_size(MAX_PACKAGE_BYTES, "extension package").is_ok());
            let bytes_err =
                check_package_size(MAX_PACKAGE_BYTES + 1, "extension package").unwrap_err();
            assert!(bytes_err.contains("package size limit"), "{bytes_err}");
        }

        #[test]
        fn pending_build_tracks_staged_next_only_not_active_trial() {
            let app = App::new("pending-next-only");
            let id = extension_id();
            let updates = app.updates();

            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 2)).unwrap();
            assert_eq!(list(&updates).unwrap(), vec![pending_entry(&id, false, 2)]);

            // Once launched, `next.nshpkg` becomes `trying.nshpkg`; no newer next is staged yet.
            let _launch = app.launch();
            assert!(updates.join(EXTENSIONS).join(&id).join(TRYING).is_file());
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, false)]);

            // Staging build 3 while build 2 is on trial sets `pending_build` to Some(3).
            install_bytes(&app, &app.package(&id, crate::APP_ID, (1, 0), 3)).unwrap();
            assert_eq!(list(&updates).unwrap(), vec![pending_entry(&id, false, 3)]);
        }

        #[test]
        fn disabling_and_uninstalling_preserve_active_assets_until_next_launch_cleans_them() {
            let app = App::new("preserve-assets");
            let id = extension_id();
            let updates = app.updates();

            let contents = nsh_package::Contents::new(
                nsh_package::App {
                    id: id.clone(),
                    name: "Tools".into(),
                    version: "0.1.2".into(),
                    build: 2,
                },
                "export default () => 2;",
            )
            .extension(nsh_package::Extension::new(
                crate::APP_ID,
                nsh_package::ApiVersion::new(1, 0),
            ))
            .asset("logo.txt", b"asset-bytes".to_vec());
            let pkg = build(&contents, &app.release, &app.certificate).unwrap();

            install_bytes(&app, &pkg).unwrap();
            let launch = app.launch();
            let ext = launch
                .extensions()
                .iter()
                .find(|e| e.id == id)
                .expect("extension launched");
            let assets_dir = ext.assets.clone().expect("assets unpacked");
            let asset_file = assets_dir.join("ext").join(&id).join("logo.txt");
            assert_eq!(fs::read(&asset_file).unwrap(), b"asset-bytes");
            ext.trial.as_ref().unwrap().healthy();

            // Disabling moves the package files out while keeping extracted assets readable.
            set_disabled(&updates, &id, true).unwrap();
            assert_eq!(fs::read(&asset_file).unwrap(), b"asset-bytes");
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, true)]);

            // Re-enabling moves the package files back without disturbing extracted assets.
            set_disabled(&updates, &id, false).unwrap();
            assert_eq!(fs::read(&asset_file).unwrap(), b"asset-bytes");
            assert_eq!(list(&updates).unwrap(), vec![entry(&id, false)]);

            // Uninstalling removes packages, hides from store, keeps assets readable until restart.
            uninstall(&updates, &id).unwrap();
            assert_eq!(list(&updates).unwrap(), Vec::new());
            assert_eq!(fs::read(&asset_file).unwrap(), b"asset-bytes");
            // Calling uninstall a second time reports not installed.
            assert!(uninstall(&updates, &id).is_err());

            // Next launch sees no packages and NSH cleans `assets/` automatically.
            assert_eq!(app.launched_ids(), Vec::<String>::new());
            assert!(!asset_file.exists());
        }
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
mod mobile {
    use nsh_core::JsonValue;
    use nsh_core::element::System;

    use super::super::DangoFbtEngineSession;

    const UNSUPPORTED: &str = "this platform does not support extension packages";

    impl DangoFbtEngineSession {
        pub(in crate::nsh_exports) async fn list_extension_store_impl() -> Result<JsonValue, String>
        {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn set_extension_disabled_impl(
            _id: String,
            _disable: bool,
        ) -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn uninstall_extension_impl(
            _id: String,
        ) -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn read_extension_file_impl(
            _path: String,
        ) -> Result<Vec<u8>, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn inspect_extension_bytes_impl(
            _bytes: Vec<u8>,
            _sys: System,
        ) -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn install_extension_bytes_impl(
            _bytes: Vec<u8>,
            _sys: System,
        ) -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn sync_extension_revocations_impl(
            _sys: System,
        ) -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }
    }
}
