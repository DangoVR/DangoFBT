//! Minimal host-side filesystem and verification primitives for NSH `0.11.1`
//! runtime extensions (`Extensions.install` / `Extensions.uninstall`).
//!
//! NSH owns runtime verification, extraction, trials, hot-upgrade rollback, and
//! uninstallation under `updates/extensions/`. This module provides only the
//! operations NSH does not expose to JS: pre-confirmation package inspection,
//! dropped `.nshpkg` file reading, bundled official `.nshpkg` discovery under
//! `<app_assets>/bundled-extensions/`, disabled `.nshpkg` backup management under
//! `updates/extensions-disabled/<id>.nshpkg`, and signed revocation sync.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod revocations;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop {
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::{ErrorKind, Read, Write};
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
    const NEXT: &str = "next.nshpkg";
    pub(super) const TRYING: &str = "trying.nshpkg";
    pub(super) const CURRENT: &str = "current.nshpkg";
    pub(super) const PACKAGE_FILES: [&str; 2] = [CURRENT, NEXT];

    /// Flat backup directory beside `extensions/` holding `<id>.nshpkg` files for
    /// disabled extensions so NSH does not load them on launch.
    const DISABLED: &str = "extensions-disabled";

    /// Asset subdirectory holding signed official `.nshpkg` files shipped with the app.
    const BUNDLED: &str = "bundled-extensions";

    /// Required extension id prefix for official bundled extensions.
    const OFFICIAL_EXTENSION_PREFIX: &str = "dev.dangovr.dangofbt.";

    /// Upper bound on an extension `.nshpkg` read into memory or verified.
    pub(super) const MAX_PACKAGE_BYTES: u64 = 64 * 1024 * 1024;

    /// Process-wide lock serializing store reads and mutations inside blocking workers.
    /// Never held across `.await` or UI prompts.
    static STORE_LOCK: Mutex<()> = Mutex::new(());

    /// Counter for unique temporary inspection and atomic-write filenames.
    static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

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

    fn is_official_bundled_id(id: &str) -> bool {
        is_safe_plugin_id(id) && id.starts_with(OFFICIAL_EXTENSION_PREFIX)
    }

    fn bundled_extensions_dir_for(exe_dir: &Path, is_macos: bool) -> PathBuf {
        if is_macos && let Some(parent) = exe_dir.parent() {
            let resources = parent.join("Resources");
            for bundle_dir in [
                resources.join("nsh").join("assets").join(BUNDLED),
                resources.join("assets").join(BUNDLED),
            ] {
                if !matches!(
                    fs::symlink_metadata(&bundle_dir),
                    Err(ref err) if err.kind() == ErrorKind::NotFound
                ) {
                    return bundle_dir;
                }
            }
        }
        exe_dir.join("nsh").join("assets").join(BUNDLED)
    }

    fn current_exe_dir() -> Result<PathBuf, String> {
        let exe = std::env::current_exe()
            .map_err(|err| format!("failed to locate current executable: {err}"))?;
        let text = exe.to_string_lossy();
        let cleaned = match text.strip_suffix(" (deleted)") {
            Some(path) => PathBuf::from(path),
            None => exe,
        };
        cleaned
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "current executable has no parent directory".to_owned())
    }

    fn bundled_extensions_dir() -> Result<PathBuf, String> {
        let exe_dir = current_exe_dir()?;
        Ok(bundled_extensions_dir_for(
            &exe_dir,
            cfg!(target_os = "macos"),
        ))
    }

    fn has_nshpkg_extension(path: &Path) -> bool {
        path.extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("nshpkg"))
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

    /// The app's NSH `updates` directory, the parent of `extensions/`.
    fn updates_dir() -> Result<PathBuf, String> {
        let support = support_dir()
            .ok_or_else(|| "this platform has no directory for extension packages".to_owned())?;
        Ok(updates_dir_for(&support, APP_ID))
    }

    /// NSH's verification of one package: of the file it is given, that it is extension
    /// `id`'s and that its build is newer than the third argument's.
    type Verify = Box<dyn Fn(&Path, &str, u64) -> Result<PackageVersion, String> + Send>;

    /// Metadata extracted from a signed `.nshpkg` header for confirmation UI.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct PackageInfo {
        pub id: String,
        pub name: String,
        pub version: String,
        pub build: u64,
        /// The highest known build installed under `updates/extensions/<id>/` or
        /// backed up under `updates/extensions-disabled/` (0 if none).
        pub installed_build: u64,
        /// The host app id and host API version (`2.0`) it was built for.
        pub host: Option<(String, String)>,
        /// Capabilities declared in the package header, if any.
        pub capabilities: Option<JsonValue>,
        /// The id of the root key whose certified release key signed it.
        pub signer: String,
    }

    /// Metadata for one disabled extension backup under `updates/extensions-disabled/<id>.nshpkg`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct DisabledExtension {
        pub id: String,
        pub name: String,
        pub version: String,
        pub build: u64,
        pub api: Option<String>,
        pub signer: String,
    }

    /// Metadata for one verified official bundled extension under
    /// `<app_assets>/bundled-extensions/<id>.nshpkg`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct BundledExtension {
        pub id: String,
        pub name: String,
        pub version: String,
        pub build: u64,
        pub api: Option<String>,
        pub signer: String,
    }

    /// RAII cleanup for a temporary scratch file written during `inspect_package`.
    struct TempPackageFile(PathBuf);

    impl TempPackageFile {
        fn create(bytes: &[u8]) -> Result<Self, String> {
            let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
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

    /// Whether `dir` holds at least one active extension package file.
    fn has_any_package(dir: &Path) -> bool {
        PACKAGE_FILES.iter().any(|name| dir.join(name).is_file())
            || trial_files(dir).next().is_some()
    }

    /// Candidate trial package paths (`trying.nshpkg` and `trying-<sha256>.nshpkg`)
    /// in `dir`, before checking whether each entry is a regular file or symlink.
    fn trial_candidate_paths(dir: &Path) -> impl Iterator<Item = PathBuf> {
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
    }

    /// NSH owns both the launch trial (`trying.nshpkg`) and digest-scoped runtime
    /// trials (`trying-<sha256>.nshpkg`).
    pub(super) fn trial_files(dir: &Path) -> impl Iterator<Item = PathBuf> {
        trial_candidate_paths(dir).filter(|path| path.is_file())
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

    fn reject_symlink(path: &Path) -> Result<(), String> {
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                Err(format!("refusing to access symlink {}", path.display()))
            }
            Ok(_) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("failed to inspect {}: {err}", path.display())),
        }
    }

    fn disabled_package_path(updates: &Path, id: &str) -> PathBuf {
        updates.join(DISABLED).join(format!("{id}.nshpkg"))
    }

    fn disabled_prev_backup_filename(id: &str) -> String {
        format!(".{id}.nshpkg.prev")
    }

    fn disabled_prev_backup_path(updates: &Path, id: &str) -> PathBuf {
        updates
            .join(DISABLED)
            .join(disabled_prev_backup_filename(id))
    }

    /// Rejects an extension id that differs only in ASCII letter case from an
    /// existing extension in `extensions/` or backup (flat or legacy dir) in `extensions-disabled/`.
    fn ensure_no_case_collision(updates: &Path, id: &str) -> Result<(), String> {
        let extensions_dir = updates.join(EXTENSIONS);
        if let Ok(entries) = fs::read_dir(&extensions_dir) {
            for entry in entries {
                let entry = entry
                    .map_err(|err| format!("failed to read {}: {err}", extensions_dir.display()))?;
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
        let disabled_dir = updates.join(DISABLED);
        if let Ok(entries) = fs::read_dir(&disabled_dir) {
            for entry in entries {
                let entry = entry
                    .map_err(|err| format!("failed to read {}: {err}", disabled_dir.display()))?;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if name.starts_with('.') {
                    continue;
                }
                let existing = if let Some(stem) = name.strip_suffix(".nshpkg") {
                    stem
                } else if entry.path().is_dir() && is_safe_plugin_id(&name) {
                    name.as_str()
                } else {
                    continue;
                };
                if existing != id && existing.eq_ignore_ascii_case(id) {
                    return Err(format!(
                        "extension id '{id}' conflicts with existing '{existing}' on case-insensitive filesystems"
                    ));
                }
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

    /// Reads the package header. Callers must still verify packages against the
    /// app's trusted roots before trusting or installing them.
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

    /// Finds the highest-build signed `.nshpkg` belonging to `id` inside `dir`
    /// (covering `trying*.nshpkg`, `current.nshpkg`, and `next.nshpkg`).
    ///
    /// Skips individual unreadable, oversized, or symlink entries with a warning so
    /// another valid `.nshpkg` in the same directory can still be recovered; returns
    /// an error only if no valid package was found and at least one candidate failed.
    fn highest_build_package_in_dir(
        dir: &Path,
        id: &str,
    ) -> Result<Option<(u64, Vec<u8>)>, String> {
        reject_symlink(dir)?;
        let mut best: Option<(u64, Vec<u8>)> = None;
        let mut first_error: Option<String> = None;
        for path in trial_candidate_paths(dir).chain(PACKAGE_FILES.map(|name| dir.join(name))) {
            let meta = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(err) if err.kind() == ErrorKind::NotFound => continue,
                Err(err) => {
                    let msg = format!("failed to inspect {}: {err}", path.display());
                    eprintln!(
                        "warning: skipping extension package {}: {msg}",
                        path.display()
                    );
                    first_error.get_or_insert(msg);
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                let msg = format!("refusing to access symlink {}", path.display());
                eprintln!(
                    "warning: skipping extension package {}: {msg}",
                    path.display()
                );
                first_error.get_or_insert(msg);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            let bytes = match read_package_file(&path) {
                Ok(bytes) => bytes,
                Err(err) => {
                    eprintln!(
                        "warning: skipping extension package {}: {err}",
                        path.display()
                    );
                    first_error.get_or_insert(err);
                    continue;
                }
            };
            let header = match nsh_package::verify_signature(&bytes) {
                Ok(header) => header,
                Err(err) => {
                    eprintln!(
                        "warning: skipping invalid extension package {}: {err}",
                        path.display()
                    );
                    continue;
                }
            };
            if header.app().id != id {
                continue;
            }
            let build = header.app().build;
            if best
                .as_ref()
                .is_none_or(|(best_build, _)| build > *best_build)
            {
                best = Some((build, bytes));
            }
        }
        if let Some(best) = best {
            return Ok(Some(best));
        }
        if let Some(err) = first_error {
            return Err(err);
        }
        Ok(None)
    }

    /// Reads the signed package build of `path` if it is a regular non-symlink file
    /// belonging to `id` (works for both `<id>.nshpkg` and `.<id>.nshpkg.prev`).
    fn package_build_for_id(path: &Path, id: &str) -> Option<u64> {
        let meta = fs::symlink_metadata(path).ok()?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return None;
        }
        let bytes = read_bounded_file(path, MAX_PACKAGE_BYTES).ok()?;
        let header = nsh_package::verify_signature(&bytes).ok()?;
        (header.app().id == id).then_some(header.app().build)
    }

    /// The newest build currently present in `updates/extensions/<id>/` (trial,
    /// current, or staged next), or 0 if no valid package for `id` is installed there.
    fn active_installed_build(dir: &Path, id: &str) -> u64 {
        trial_files(dir)
            .chain(PACKAGE_FILES.map(|name| dir.join(name)))
            .filter_map(|path| fs::read(path).ok())
            .filter_map(|bytes| nsh_package::verify_signature(&bytes).ok())
            .filter(|header| header.app().id == id)
            .map(|header| header.app().build)
            .max()
            .unwrap_or(0)
    }

    /// The build stored in `updates/extensions-disabled/<id>.nshpkg`, if present and valid.
    fn disabled_backup_build(updates: &Path, id: &str) -> Option<u64> {
        let path = disabled_package_path(updates, id);
        package_build_for_id(&path, id)
    }

    /// The highest known build of `id` across both active installs and disabled backups.
    fn known_installed_build(updates: &Path, id: &str) -> u64 {
        active_installed_build(&updates.join(EXTENSIONS).join(id), id)
            .max(disabled_backup_build(updates, id).unwrap_or(0))
    }

    /// Migrates a pre-hot-reload `updates/extensions-disabled/<id>/` directory to the
    /// flat `updates/extensions-disabled/<id>.nshpkg` layout without losing data.
    ///
    /// Locates the highest-build valid `.nshpkg` inside `<id>/` (`trying*.nshpkg`,
    /// `current.nshpkg`, `next.nshpkg`), writes it atomically to `<id>.nshpkg` unless
    /// an equal-or-newer flat backup already exists, and removes `<id>/` only after
    /// the flat backup is safely on disk.
    pub(super) fn migrate_legacy_disabled_dir(updates: &Path, id: &str) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        let disabled_dir = updates.join(DISABLED);
        reject_symlink(&disabled_dir)?;
        let legacy_dir = disabled_dir.join(id);
        match fs::symlink_metadata(&legacy_dir) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to access symlink {}",
                    legacy_dir.display()
                ));
            }
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
            Err(err) => {
                return Err(format!("failed to inspect {}: {err}", legacy_dir.display()));
            }
        }

        let flat_path = disabled_package_path(updates, id);
        reject_symlink(&flat_path)?;
        let flat_build = disabled_backup_build(updates, id);
        let legacy_best = highest_build_package_in_dir(&legacy_dir, id)?;

        if let Some((legacy_build, legacy_bytes)) = legacy_best {
            if !flat_build.is_some_and(|existing| existing >= legacy_build) {
                write_file_atomic(&disabled_dir, &format!("{id}.nshpkg"), &legacy_bytes)?;
            }
            reject_symlink(&legacy_dir)?;
            fs::remove_dir_all(&legacy_dir)
                .map_err(|err| format!("failed to remove {}: {err}", legacy_dir.display()))?;
        } else if flat_build.is_some() {
            reject_symlink(&legacy_dir)?;
            fs::remove_dir_all(&legacy_dir)
                .map_err(|err| format!("failed to remove {}: {err}", legacy_dir.display()))?;
        } else {
            let _ = fs::remove_dir(&legacy_dir);
        }
        Ok(())
    }

    fn read_package_file(path: &Path) -> Result<Vec<u8>, String> {
        read_package_file_with_limit(path, MAX_PACKAGE_BYTES)
    }

    fn read_bounded_file(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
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

    fn read_package_file_with_limit(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
        if path.is_dir() {
            return Err(format!("{} is a folder, not a package", path.display()));
        }
        if !has_nshpkg_extension(path) {
            return Err(format!(
                "{} is not an .nshpkg extension package",
                path.display()
            ));
        }
        read_bounded_file(path, max_bytes)
    }

    /// Verifies `bytes` against the app's extension roots, host API, trust-store
    /// rollback floor, and highest known active or disabled build without touching
    /// `updates/extensions/`.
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
        migrate_legacy_disabled_dir(updates, &info.id)?;
        info.installed_build = known_installed_build(updates, &info.id);
        let scratch = TempPackageFile::create(bytes)?;
        verify(scratch.path(), &info.id, info.installed_build)?;
        Ok(info)
    }

    /// Reads the newest verified active `(build, bytes)` from `updates/extensions/<id>/`
    /// (covering both promoted `current.nshpkg` and live trial `trying*.nshpkg` files),
    /// or `Ok(None)` when no active package remains there.
    fn find_active_package(updates: &Path, id: &str) -> Result<Option<(u64, Vec<u8>)>, String> {
        let extensions_root = updates.join(EXTENSIONS);
        reject_symlink(&extensions_root)?;
        let dir = extensions_root.join(id);
        reject_symlink(&dir)?;
        if !dir.is_dir() {
            return Ok(None);
        }

        highest_build_package_in_dir(&dir, id)
    }

    /// Atomically writes `bytes` to `dir/filename` via a unique sibling `.part` file.
    fn write_file_atomic(dir: &Path, filename: &str, bytes: &[u8]) -> Result<(), String> {
        reject_symlink(dir)?;
        fs::create_dir_all(dir)
            .map_err(|err| format!("failed to create {}: {err}", dir.display()))?;
        let dest = dir.join(filename);
        reject_symlink(&dest)?;
        let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
        let part = dir.join(format!(".{filename}.{}.{seq}.part", std::process::id()));
        let write_result = (|| -> Result<(), String> {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&part)
                .map_err(|err| format!("failed to create {}: {err}", part.display()))?;
            file.write_all(bytes)
                .map_err(|err| format!("failed to write {}: {err}", part.display()))?;
            file.sync_all()
                .map_err(|err| format!("failed to sync {}: {err}", part.display()))?;
            Ok(())
        })();
        if let Err(err) = write_result {
            let _ = fs::remove_file(&part);
            return Err(err);
        }
        if let Err(err) = fs::rename(&part, &dest) {
            let _ = fs::remove_file(&part);
            return Err(format!("failed to save {}: {err}", dest.display()));
        }
        Ok(())
    }

    /// Copies the active `.nshpkg` of `id` into `updates/extensions-disabled/<id>.nshpkg`
    /// atomically so TS can immediately call `Extensions.uninstall(id)` without losing
    /// the package for later re-enable.
    ///
    /// If `updates/extensions-disabled/<id>.nshpkg` already exists, its previous bytes
    /// are preserved atomically in `.<id>.nshpkg.prev` until `finish_disable_backup`
    /// commits (deletes `.prev`) or rolls back (restores `.prev` over `<id>.nshpkg`).
    /// If a `.prev` snapshot already exists from an earlier crash, it is kept intact
    /// while an active package still exists (so rollback still restores the original
    /// backup), or dropped cleanly when no active package remains.
    pub(super) fn backup_for_disable(updates: &Path, id: &str) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        ensure_no_case_collision(updates, id)?;
        migrate_legacy_disabled_dir(updates, id)?;

        let disabled_dir = updates.join(DISABLED);
        let live_path = disabled_package_path(updates, id);
        let prev_name = disabled_prev_backup_filename(id);
        let prev_path = disabled_prev_backup_path(updates, id);
        reject_symlink(&disabled_dir)?;
        reject_symlink(&live_path)?;
        reject_symlink(&prev_path)?;

        let active = find_active_package(updates, id)?;
        if prev_path.is_file() && active.is_none() {
            match fs::remove_file(&prev_path) {
                Ok(()) => {}
                Err(err) if err.kind() == ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(format!("failed to clear {}: {err}", prev_path.display()));
                }
            }
        }
        let Some((_, bytes)) = active else {
            return Err(format!("extension is not installed: {id}"));
        };

        let mut saved_prev = false;
        if !prev_path.is_file() && live_path.is_file() {
            let existing = read_package_file(&live_path)?;
            write_file_atomic(&disabled_dir, &prev_name, &existing)?;
            saved_prev = true;
        }

        if let Err(err) = write_file_atomic(&disabled_dir, &format!("{id}.nshpkg"), &bytes) {
            if saved_prev {
                let _ = fs::remove_file(&prev_path);
            }
            return Err(err);
        }
        Ok(())
    }

    /// Commits or rolls back a pending `backup_for_disable` transaction.
    ///
    /// - `commit == true`: removes any `.<id>.nshpkg.prev` snapshot after uninstall succeeded.
    /// - `commit == false`: if the backed-up package is no longer present under
    ///   `updates/extensions/<id>/` (e.g. NSH cancelled a trial and deleted `trying*.nshpkg`
    ///   before failing directory removal), retains `<id>.nshpkg` so the user's only copy
    ///   survives for recovery. Otherwise restores `.<id>.nshpkg.prev` back to `<id>.nshpkg`
    ///   if one existed, or deletes the newly written `<id>.nshpkg`.
    pub(super) fn finish_disable_backup(
        updates: &Path,
        id: &str,
        commit: bool,
    ) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        let disabled_dir = updates.join(DISABLED);
        let live_path = disabled_package_path(updates, id);
        let prev_path = disabled_prev_backup_path(updates, id);
        reject_symlink(&disabled_dir)?;
        reject_symlink(&live_path)?;
        reject_symlink(&prev_path)?;

        if commit {
            return match fs::remove_file(&prev_path) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
                Err(err) => Err(format!("failed to remove {}: {err}", prev_path.display())),
            };
        }

        let active_build = find_active_package(updates, id)?.map(|(build, _)| build);
        let live_build = disabled_backup_build(updates, id);
        let backed_up_build_still_active = match (active_build, live_build) {
            (Some(active), Some(live)) => active >= live,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if !backed_up_build_still_active && let Some(live) = live_build {
            if prev_path.is_file() {
                let prev_build = package_build_for_id(&prev_path, id);
                if prev_build.is_none_or(|prev| live >= prev) {
                    match fs::remove_file(&prev_path) {
                        Ok(()) => {}
                        Err(err) if err.kind() == ErrorKind::NotFound => {}
                        Err(err) => {
                            return Err(format!("failed to remove {}: {err}", prev_path.display()));
                        }
                    }
                }
            }
            return Ok(());
        }

        if prev_path.is_file() {
            fs::rename(&prev_path, &live_path)
                .map_err(|err| format!("failed to restore {}: {err}", live_path.display()))?;
            return Ok(());
        }

        match fs::remove_file(&live_path) {
            Ok(()) => {
                let _ = fs::remove_dir(&disabled_dir);
                Ok(())
            }
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("failed to remove {}: {err}", live_path.display())),
        }
    }

    fn corrupt_disabled_placeholder(id: &str) -> DisabledExtension {
        DisabledExtension {
            id: id.to_owned(),
            name: id.to_owned(),
            version: String::new(),
            build: 0,
            api: None,
            signer: String::new(),
        }
    }

    /// Lists disabled `.nshpkg` backups stored under `updates/extensions-disabled/`,
    /// migrating any legacy `<id>/` subdirectories to flat `<id>.nshpkg` files first.
    ///
    /// Corrupt, unreadable, mismatched, oversized, or symlinked backups with a valid
    /// safe extension id are preserved as fail-closed placeholder entries (`build: 0`,
    /// `version: ""`) rather than silently dropped, so neither bundled preinstall nor
    /// Tier 1 OTA auto-reinstalls an extension the user disabled.
    pub(super) fn list_disabled(updates: &Path) -> Result<Vec<DisabledExtension>, String> {
        let dir = updates.join(DISABLED);
        reject_symlink(&dir)?;
        let initial_entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(format!("failed to read {}: {err}", dir.display())),
        };
        let mut legacy_ids = Vec::new();
        for entry in initial_entries {
            let entry = entry.map_err(|err| format!("failed to read {}: {err}", dir.display()))?;
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.is_dir() {
                continue;
            }
            if let Ok(name) = entry.file_name().into_string()
                && !name.starts_with('.')
                && !name.ends_with(".nshpkg")
                && is_safe_plugin_id(&name)
            {
                legacy_ids.push(name);
            }
        }
        legacy_ids.sort();
        for id in legacy_ids {
            if let Err(err) = migrate_legacy_disabled_dir(updates, &id) {
                eprintln!("warning: failed to migrate legacy disabled extension '{id}': {err}");
            }
        }

        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(format!("failed to read {}: {err}", dir.display())),
        };
        let mut disabled = BTreeMap::<String, DisabledExtension>::new();
        for entry in entries {
            let entry = entry.map_err(|err| format!("failed to read {}: {err}", dir.display()))?;
            let path = entry.path();
            let Ok(file_name) = entry.file_name().into_string() else {
                continue;
            };
            if file_name.starts_with('.') {
                continue;
            }
            if let Some(file_id) = file_name.strip_suffix(".nshpkg") {
                if !is_safe_plugin_id(file_id) {
                    continue;
                }
                let meta = match fs::symlink_metadata(&path) {
                    Ok(meta) => meta,
                    Err(err) => {
                        eprintln!(
                            "warning: disabled extension backup {} is unreadable ({err}); preserving disabled state",
                            path.display()
                        );
                        disabled
                            .entry(file_id.to_owned())
                            .or_insert_with(|| corrupt_disabled_placeholder(file_id));
                        continue;
                    }
                };
                if meta.file_type().is_symlink() || !meta.is_file() {
                    eprintln!(
                        "warning: disabled extension backup {} is not a regular file; preserving disabled state",
                        path.display()
                    );
                    disabled
                        .entry(file_id.to_owned())
                        .or_insert_with(|| corrupt_disabled_placeholder(file_id));
                    continue;
                }
                let bytes = match read_package_file(&path) {
                    Ok(bytes) => bytes,
                    Err(err) => {
                        eprintln!(
                            "warning: disabled extension backup {} could not be read ({err}); preserving disabled state",
                            path.display()
                        );
                        disabled
                            .entry(file_id.to_owned())
                            .or_insert_with(|| corrupt_disabled_placeholder(file_id));
                        continue;
                    }
                };
                let info = match describe(&bytes) {
                    Ok(info) => info,
                    Err(err) => {
                        eprintln!(
                            "warning: disabled extension backup {} is corrupt ({err}); preserving disabled state",
                            path.display()
                        );
                        disabled
                            .entry(file_id.to_owned())
                            .or_insert_with(|| corrupt_disabled_placeholder(file_id));
                        continue;
                    }
                };
                if info.id != file_id {
                    eprintln!(
                        "warning: disabled extension backup {} header id '{}' does not match filename '{file_id}'; preserving disabled state",
                        path.display(),
                        info.id
                    );
                    disabled
                        .entry(file_id.to_owned())
                        .or_insert_with(|| corrupt_disabled_placeholder(file_id));
                    continue;
                }
                disabled.insert(
                    info.id.clone(),
                    DisabledExtension {
                        id: info.id,
                        name: info.name,
                        version: info.version,
                        build: info.build,
                        api: info.host.map(|(_, api)| api),
                        signer: info.signer,
                    },
                );
                continue;
            }

            if !is_safe_plugin_id(&file_name) {
                continue;
            }
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_dir() || meta.file_type().is_symlink() => {
                    eprintln!(
                        "warning: unmigrated disabled extension backup {}; preserving disabled state",
                        path.display()
                    );
                    disabled
                        .entry(file_name.clone())
                        .or_insert_with(|| corrupt_disabled_placeholder(&file_name));
                }
                Err(err) => {
                    eprintln!(
                        "warning: disabled extension entry {} is unreadable ({err}); preserving disabled state",
                        path.display()
                    );
                    disabled
                        .entry(file_name.clone())
                        .or_insert_with(|| corrupt_disabled_placeholder(&file_name));
                }
                Ok(_) => {}
            }
        }
        Ok(disabled.into_values().collect())
    }

    /// Reads the backed-up `.nshpkg` bytes for a disabled extension so TS can
    /// pass them to `Extensions.install(bytes)`.
    pub(super) fn read_disabled_bytes(updates: &Path, id: &str) -> Result<Vec<u8>, String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        migrate_legacy_disabled_dir(updates, id)?;
        let dir = updates.join(DISABLED);
        reject_symlink(&dir)?;
        let path = disabled_package_path(updates, id);
        reject_symlink(&path)?;
        if !path.exists() {
            return Err(format!("extension is not disabled: {id}"));
        }
        let bytes = read_package_file(&path)?;
        let info = describe(&bytes)?;
        if info.id != id {
            return Err(format!(
                "disabled backup for '{id}' contains package '{}'",
                info.id
            ));
        }
        Ok(bytes)
    }

    /// Removes `updates/extensions-disabled/<id>.nshpkg` (and any legacy `<id>/`
    /// directory or staged `.prev` snapshot) if present (idempotent).
    pub(super) fn remove_disabled(updates: &Path, id: &str) -> Result<(), String> {
        if !is_safe_plugin_id(id) {
            return Err(format!("invalid extension id: {id}"));
        }
        migrate_legacy_disabled_dir(updates, id)?;
        let dir = updates.join(DISABLED);
        reject_symlink(&dir)?;
        let path = disabled_package_path(updates, id);
        let prev_path = disabled_prev_backup_path(updates, id);
        let legacy_dir = dir.join(id);
        reject_symlink(&path)?;
        reject_symlink(&prev_path)?;
        reject_symlink(&legacy_dir)?;

        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => return Err(format!("failed to remove {}: {err}", path.display())),
        }
        match fs::remove_file(&prev_path) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => return Err(format!("failed to remove {}: {err}", prev_path.display())),
        }
        if legacy_dir.is_dir() {
            fs::remove_dir_all(&legacy_dir)
                .map_err(|err| format!("failed to remove {}: {err}", legacy_dir.display()))?;
        }
        let _ = fs::remove_dir(&dir);
        Ok(())
    }

    /// Lists verified official bundled `.nshpkg` files under `bundled_dir`,
    /// sorted ascending by extension id.
    ///
    /// Returns an empty list when `bundled_dir` does not exist. Individual
    /// non-official, symlinked, non-regular, corrupt, mismatched, or unverified
    /// entries are skipped with a warning rather than aborting the listing.
    pub(super) fn list_bundled_extensions_in<V>(
        bundled_dir: &Path,
        verify: V,
    ) -> Result<Vec<BundledExtension>, String>
    where
        V: Fn(&Path, &str, u64) -> Result<PackageVersion, String>,
    {
        reject_symlink(bundled_dir)?;
        let entries = match fs::read_dir(bundled_dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => {
                return Err(format!("failed to read {}: {err}", bundled_dir.display()));
            }
        };

        let mut bundled = Vec::new();
        for entry in entries {
            let entry =
                entry.map_err(|err| format!("failed to read {}: {err}", bundled_dir.display()))?;
            let path = entry.path();
            let Ok(file_name) = entry.file_name().into_string() else {
                continue;
            };
            let Some(stem) = file_name.strip_suffix(".nshpkg") else {
                continue;
            };
            if !is_official_bundled_id(stem) {
                eprintln!(
                    "warning: skipping non-official bundled extension {}",
                    path.display()
                );
                continue;
            }
            let meta = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(err) => {
                    eprintln!(
                        "warning: skipping bundled extension {}: failed to inspect: {err}",
                        path.display()
                    );
                    continue;
                }
            };
            if meta.file_type().is_symlink() || !meta.is_file() {
                eprintln!(
                    "warning: skipping bundled extension {}: not a regular file",
                    path.display()
                );
                continue;
            }
            let bytes = match read_bounded_file(&path, MAX_PACKAGE_BYTES) {
                Ok(bytes) => bytes,
                Err(err) => {
                    eprintln!(
                        "warning: skipping bundled extension {}: {err}",
                        path.display()
                    );
                    continue;
                }
            };
            let info = match describe(&bytes) {
                Ok(info) => info,
                Err(err) => {
                    eprintln!(
                        "warning: skipping bundled extension {}: {err}",
                        path.display()
                    );
                    continue;
                }
            };
            if info.id != stem {
                eprintln!(
                    "warning: skipping bundled extension {}: header id '{}' does not match filename '{stem}'",
                    path.display(),
                    info.id
                );
                continue;
            }
            if !info.host.as_ref().is_some_and(|(host, _)| host == APP_ID) {
                eprintln!(
                    "warning: skipping bundled extension {}: host app id does not match '{APP_ID}'",
                    path.display()
                );
                continue;
            }
            let scratch = match TempPackageFile::create(&bytes) {
                Ok(scratch) => scratch,
                Err(err) => {
                    eprintln!(
                        "warning: skipping bundled extension {}: {err}",
                        path.display()
                    );
                    continue;
                }
            };
            if let Err(err) = verify(scratch.path(), &info.id, 0) {
                eprintln!(
                    "warning: skipping unverified bundled extension {}: {err}",
                    path.display()
                );
                continue;
            }
            bundled.push(BundledExtension {
                id: info.id,
                name: info.name,
                version: info.version,
                build: info.build,
                api: info.host.map(|(_, api)| api),
                signer: info.signer,
            });
        }
        bundled.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(bundled)
    }

    /// Reads the raw `.nshpkg` bytes of an official bundled extension from
    /// `bundled_dir/<id>.nshpkg` after validating the id, file metadata, package
    /// size, header id, and target host app id.
    pub(super) fn read_bundled_extension_bytes_in(
        bundled_dir: &Path,
        id: &str,
    ) -> Result<Vec<u8>, String> {
        if !is_official_bundled_id(id) {
            return Err(format!("invalid bundled extension id: {id}"));
        }
        reject_symlink(bundled_dir)?;
        let path = bundled_dir.join(format!("{id}.nshpkg"));
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Err(format!("bundled extension is not present: {id}"));
            }
            Err(err) => return Err(format!("failed to inspect {}: {err}", path.display())),
        };
        if meta.file_type().is_symlink() {
            return Err(format!("refusing to access symlink {}", path.display()));
        }
        if !meta.is_file() {
            return Err(format!("{} is not a regular package file", path.display()));
        }
        let bytes = read_bounded_file(&path, MAX_PACKAGE_BYTES)?;
        let info = describe(&bytes)?;
        if info.id != id {
            return Err(format!(
                "bundled extension '{id}' contains package '{}'",
                info.id
            ));
        }
        if !info.host.as_ref().is_some_and(|(host, _)| host == APP_ID) {
            return Err(format!(
                "bundled extension '{id}' targets a different host app"
            ));
        }
        Ok(bytes)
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

    fn disabled_list_json(entries: &[DisabledExtension]) -> JsonValue {
        JsonValue::Array(
            entries
                .iter()
                .map(|entry| {
                    json!({
                        "id": entry.id,
                        "name": entry.name,
                        "version": entry.version,
                        "build": entry.build,
                        "api": entry.api,
                        "signer": entry.signer,
                    })
                })
                .collect(),
        )
    }

    fn bundled_list_json(entries: &[BundledExtension]) -> JsonValue {
        JsonValue::Array(
            entries
                .iter()
                .map(|entry| {
                    json!({
                        "id": entry.id,
                        "name": entry.name,
                        "version": entry.version,
                        "build": entry.build,
                        "api": entry.api,
                        "signer": entry.signer,
                    })
                })
                .collect(),
        )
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
        pub(in crate::nsh_exports) async fn list_disabled_extensions_impl()
        -> Result<JsonValue, String> {
            blocking(|| {
                let _guard = lock_store();
                Ok(disabled_list_json(&list_disabled(&updates_dir()?)?))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn backup_extension_for_disable_impl(
            id: String,
        ) -> Result<(), String> {
            blocking(move || {
                let _guard = lock_store();
                backup_for_disable(&updates_dir()?, &id)
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn finish_disable_backup_impl(
            id: String,
            commit: bool,
        ) -> Result<(), String> {
            blocking(move || {
                let _guard = lock_store();
                finish_disable_backup(&updates_dir()?, &id, commit)
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn read_disabled_extension_bytes_impl(
            id: String,
        ) -> Result<Vec<u8>, String> {
            blocking(move || {
                let _guard = lock_store();
                read_disabled_bytes(&updates_dir()?, &id)
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn remove_disabled_extension_impl(
            id: String,
        ) -> Result<(), String> {
            blocking(move || {
                let _guard = lock_store();
                remove_disabled(&updates_dir()?, &id)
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

        pub(in crate::nsh_exports) async fn list_bundled_extensions_impl(
            sys: System,
        ) -> Result<JsonValue, String> {
            let updater = sys.updater.clone();
            blocking(move || {
                let _guard = lock_store();
                let bundled_dir = bundled_extensions_dir()?;
                match fs::symlink_metadata(&bundled_dir) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        return Err(format!(
                            "refusing to access symlink {}",
                            bundled_dir.display()
                        ));
                    }
                    Ok(_) => {}
                    Err(err) if err.kind() == ErrorKind::NotFound => {
                        return Ok(JsonValue::Array(Vec::new()));
                    }
                    Err(err) => {
                        return Err(format!(
                            "failed to inspect {}: {err}",
                            bundled_dir.display()
                        ));
                    }
                }
                let updates = updates_dir()?;
                let verify = build_verifier(updater, updates)?;
                Ok(bundled_list_json(&list_bundled_extensions_in(
                    &bundled_dir,
                    verify,
                )?))
            })
            .await
            .map_err(|err| err.to_string())?
        }

        pub(in crate::nsh_exports) async fn read_bundled_extension_bytes_impl(
            id: String,
        ) -> Result<Vec<u8>, String> {
            blocking(move || {
                let _guard = lock_store();
                let bundled_dir = bundled_extensions_dir()?;
                read_bundled_extension_bytes_in(&bundled_dir, &id)
            })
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
        use std::sync::Arc;
        use std::time::{SystemTime, UNIX_EPOCH};

        use nsh_core::element::System;
        use nsh_core::runtime::{PackageVersion, UpdaterHost, UpdaterSink};
        use nsh_package::{HostProfile, SecretKey, build, certify};
        use serde_json::json;

        use super::{
            BUNDLED, BundledExtension, CURRENT, DISABLED, EXTENSIONS, MAX_PACKAGE_BYTES, NEXT,
            TRYING, backup_for_disable, build_verifier, bundled_extensions_dir_for,
            bundled_list_json, check_package_size, disabled_list_json, disabled_package_path,
            disabled_prev_backup_path, finish_disable_backup, info_json, inspect_package,
            is_official_bundled_id, list_bundled_extensions_in, list_disabled,
            migrate_legacy_disabled_dir, read_bundled_extension_bytes_in, read_disabled_bytes,
            read_package_file, read_package_file_with_limit, remove_disabled, support_dir,
            support_dir_in, updates_dir_for,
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
        }

        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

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
                Self::with_scopes(label, &[format!("{}.*", crate::APP_ID)])
            }

            fn with_scopes(label: &str, scopes: &[String]) -> Self {
                let (root, release, own) = (
                    SecretKey::generate().unwrap(),
                    SecretKey::generate().unwrap(),
                    SecretKey::generate().unwrap(),
                );
                let certificate = certify(&root, &release.public(), scopes, 0, u64::MAX);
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
                            "api": "2.0",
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

            fn package(&self, id: &str, host: &str, api: (u32, u32), build_number: u64) -> Vec<u8> {
                let contents = nsh_package::Contents::new(
                    nsh_package::App {
                        id: id.into(),
                        name: "Tools".into(),
                        version: format!("0.1.{build_number}"),
                        build: build_number,
                    },
                    format!("export default () => () => {{ void {build_number}; }};"),
                )
                .extension(nsh_package::Extension::new(
                    host,
                    nsh_package::ApiVersion::new(api.0, api.1),
                ));
                build(&contents, &self.release, &self.certificate).unwrap()
            }

            fn write_active(&self, id: &str, filename: &str, bytes: &[u8]) -> PathBuf {
                let dir = self.updates().join(EXTENSIONS).join(id);
                fs::create_dir_all(&dir).unwrap();
                let path = dir.join(filename);
                fs::write(&path, bytes).unwrap();
                path
            }
        }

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
        fn verifier_uses_running_app_configuration() {
            let app = App::new("verifier");
            let id = extension_id();
            let file = app.dir.0.join("tools.nshpkg");
            fs::write(&file, app.package(&id, crate::APP_ID, (2, 0), 1)).unwrap();

            let sys = System::default().with_updater(Some(Arc::new(RunningApp::of(&app))));
            let verify = build_verifier(sys.updater.clone(), app.updates()).unwrap();
            assert_eq!(verify(&file, &id, 0).unwrap().build, 1);

            let mut tampered = fs::read(&file).unwrap();
            let at = tampered.len() / 2;
            tampered[at] ^= 1;
            fs::write(&file, tampered).unwrap();
            assert!(verify(&file, &id, 0).is_err());

            assert!(build_verifier(System::default().updater.clone(), app.updates()).is_err());
        }

        #[test]
        fn inspect_reports_verified_metadata_without_touching_updates_dir() {
            let app = App::new("inspect");
            let id = extension_id();
            let bytes = app.package(&id, crate::APP_ID, (2, 0), 2);

            let info = inspect_package(&app.updates(), &bytes, verifier_of(&app)).unwrap();
            assert_eq!(
                info,
                super::PackageInfo {
                    id: id.clone(),
                    name: "Tools".into(),
                    version: "0.1.2".into(),
                    build: 2,
                    installed_build: 0,
                    host: Some((crate::APP_ID.into(), "2.0".into())),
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
                    "api": "2.0",
                    "capabilities": null,
                    "signer": app.root.public().id(),
                })
            );
            assert!(!app.updates().join(EXTENSIONS).exists());
        }

        #[test]
        fn inspect_rejects_tampered_foreign_older_and_case_colliding_packages() {
            let app = App::new("inspect-reject");
            let id = extension_id();
            let updates = app.updates();
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);
            app.write_active(&id, CURRENT, &build2);

            // Same build as active package is rejected.
            let err = inspect_package(&updates, &build2, verifier_of(&app)).unwrap_err();
            assert!(err.contains("not newer"), "{err}");

            // Newer build reports installed_build = 2 and succeeds.
            let build3 = app.package(&id, crate::APP_ID, (2, 0), 3);
            let info = inspect_package(&updates, &build3, verifier_of(&app)).unwrap();
            assert_eq!((info.build, info.installed_build), (3, 2));

            // Case-colliding id is rejected.
            let upper = format!("{}.TOOLS", crate::APP_ID);
            let upper_pkg = app.package(&upper, crate::APP_ID, (2, 0), 1);
            let case_err = inspect_package(&updates, &upper_pkg, verifier_of(&app)).unwrap_err();
            assert!(case_err.contains("case-insensitive"), "{case_err}");

            // Foreign host and tampered bytes are rejected.
            let foreign = app.package(&id, "com.example.other", (2, 0), 4);
            assert!(inspect_package(&updates, &foreign, verifier_of(&app)).is_err());

            let mut tampered = build3;
            let at = tampered.len() / 2;
            tampered[at] ^= 1;
            assert!(inspect_package(&updates, &tampered, verifier_of(&app)).is_err());
        }

        #[test]
        fn read_package_file_enforces_extension_size_and_file_checks() {
            let root = TempDir::new("read-file");
            let folder = root.0.join("folder.nshpkg");
            fs::create_dir_all(&folder).unwrap();
            assert!(read_package_file(&folder).is_err());

            let wrong_ext = root.0.join("notes.txt");
            fs::write(&wrong_ext, b"hello").unwrap();
            assert!(read_package_file(&wrong_ext).is_err());

            let file = root.0.join("big.NSHPKG");
            fs::write(&file, vec![0u8; 64]).unwrap();
            assert!(read_package_file_with_limit(&file, 64).is_ok());
            let err = read_package_file_with_limit(&file, 63).unwrap_err();
            assert!(err.contains("package size limit"), "{err}");

            assert!(check_package_size(MAX_PACKAGE_BYTES, "extension package").is_ok());
            let bytes_err =
                check_package_size(MAX_PACKAGE_BYTES + 1, "extension package").unwrap_err();
            assert!(bytes_err.contains("package size limit"), "{bytes_err}");
        }

        #[test]
        fn backup_list_read_and_remove_disabled_lifecycle_covers_current_and_trial_packages() {
            let app = App::new("disabled-lifecycle");
            let id = extension_id();
            let updates = app.updates();

            assert_eq!(list_disabled(&updates).unwrap(), Vec::new());

            // Active promoted package backs up cleanly.
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);
            app.write_active(&id, CURRENT, &build2);
            backup_for_disable(&updates, &id).unwrap();

            let listed = list_disabled(&updates).unwrap();
            assert_eq!(
                listed,
                vec![super::DisabledExtension {
                    id: id.clone(),
                    name: "Tools".into(),
                    version: "0.1.2".into(),
                    build: 2,
                    api: Some("2.0".into()),
                    signer: app.root.public().id(),
                }]
            );
            assert_eq!(
                disabled_list_json(&listed),
                json!([{
                    "id": id,
                    "name": "Tools",
                    "version": "0.1.2",
                    "build": 2,
                    "api": "2.0",
                    "signer": app.root.public().id(),
                }])
            );
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);

            // Runtime trial upgrade (trying-<sha256>.nshpkg) takes precedence over older current.
            let build3 = app.package(&id, crate::APP_ID, (2, 0), 3);
            app.write_active(&id, &format!("trying-{}.nshpkg", "a".repeat(64)), &build3);
            backup_for_disable(&updates, &id).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build3);
            assert_eq!(list_disabled(&updates).unwrap()[0].build, 3);

            // Case collision against disabled backup is caught during inspect.
            let upper = format!("{}.TOOLS", crate::APP_ID);
            let upper_pkg = app.package(&upper, crate::APP_ID, (2, 0), 1);
            let err = inspect_package(&updates, &upper_pkg, verifier_of(&app)).unwrap_err();
            assert!(err.contains("case-insensitive"), "{err}");

            // Removing deletes backup and is idempotent.
            remove_disabled(&updates, &id).unwrap();
            assert!(!disabled_package_path(&updates, &id).exists());
            assert_eq!(list_disabled(&updates).unwrap(), Vec::new());
            remove_disabled(&updates, &id).unwrap();
        }

        #[test]
        fn disabled_helpers_reject_unsafe_ids_missing_packages_and_mismatched_backups() {
            let app = App::new("disabled-guards");
            let updates = app.updates();

            for bad in [
                "",
                ".",
                "..",
                "../evil",
                "sub/dir",
                "a\\b",
                "dev.example.trailing.",
            ] {
                assert!(backup_for_disable(&updates, bad).is_err(), "{bad:?}");
                assert!(read_disabled_bytes(&updates, bad).is_err(), "{bad:?}");
                assert!(remove_disabled(&updates, bad).is_err(), "{bad:?}");
            }

            let id = extension_id();
            assert!(backup_for_disable(&updates, &id).is_err());
            assert!(read_disabled_bytes(&updates, &id).is_err());

            // A backup file whose signed header id does not match its filename is rejected by
            // `read_disabled_bytes`, while `list_disabled` preserves its id as a fail-closed
            // placeholder so auto-install never revives the disabled extension.
            let other_id = format!("{}.other", crate::APP_ID);
            let other_pkg = app.package(&other_id, crate::APP_ID, (2, 0), 1);
            fs::create_dir_all(updates.join(DISABLED)).unwrap();
            fs::write(disabled_package_path(&updates, &id), &other_pkg).unwrap();
            assert_eq!(
                list_disabled(&updates).unwrap(),
                vec![super::DisabledExtension {
                    id: id.clone(),
                    name: id.clone(),
                    version: String::new(),
                    build: 0,
                    api: None,
                    signer: String::new(),
                }]
            );
            let err = read_disabled_bytes(&updates, &id).unwrap_err();
            assert!(err.contains(&other_id), "{err}");
        }

        #[test]
        fn legacy_disabled_dir_migrates_for_listing_reading_enabling_inspecting_and_uninstalling() {
            let app = App::new("legacy-disabled");
            let id = extension_id();
            let updates = app.updates();

            // 1. Legacy directory with current (2), next (3), and trying (4) migrates highest build (4).
            let legacy_dir = updates.join(DISABLED).join(&id);
            fs::create_dir_all(&legacy_dir).unwrap();
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);
            let build3 = app.package(&id, crate::APP_ID, (2, 0), 3);
            let build4 = app.package(&id, crate::APP_ID, (2, 0), 4);
            fs::write(legacy_dir.join(CURRENT), &build2).unwrap();
            fs::write(legacy_dir.join(NEXT), &build3).unwrap();
            fs::write(legacy_dir.join(TRYING), &build4).unwrap();

            let listed = list_disabled(&updates).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!((listed[0].id.as_str(), listed[0].build), (id.as_str(), 4));
            assert!(!legacy_dir.exists());
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build4);

            // 2. If flat backup already holds an equal or higher build (5), legacy dir (3) does not downgrade it.
            let build5 = app.package(&id, crate::APP_ID, (2, 0), 5);
            fs::write(disabled_package_path(&updates, &id), &build5).unwrap();
            fs::create_dir_all(&legacy_dir).unwrap();
            fs::write(legacy_dir.join(CURRENT), &build3).unwrap();
            migrate_legacy_disabled_dir(&updates, &id).unwrap();
            assert!(!legacy_dir.exists());
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build5);

            // 3. Direct read_disabled_bytes (enable path) migrates an unmigrated legacy dir on demand.
            let second_id = format!("{}.second", crate::APP_ID);
            let second_legacy = updates.join(DISABLED).join(&second_id);
            fs::create_dir_all(&second_legacy).unwrap();
            let second_pkg = app.package(&second_id, crate::APP_ID, (2, 0), 2);
            fs::write(second_legacy.join(NEXT), &second_pkg).unwrap();
            assert_eq!(
                read_disabled_bytes(&updates, &second_id).unwrap(),
                second_pkg
            );
            assert!(!second_legacy.exists());
            assert!(disabled_package_path(&updates, &second_id).is_file());

            // 4. Direct remove_disabled (uninstall path) cleans up an unmigrated legacy dir cleanly.
            let third_id = format!("{}.third", crate::APP_ID);
            let third_legacy = updates.join(DISABLED).join(&third_id);
            fs::create_dir_all(&third_legacy).unwrap();
            let third_pkg = app.package(&third_id, crate::APP_ID, (2, 0), 1);
            fs::write(third_legacy.join(CURRENT), &third_pkg).unwrap();
            remove_disabled(&updates, &third_id).unwrap();
            assert!(!third_legacy.exists());
            assert!(!disabled_package_path(&updates, &third_id).exists());
        }

        #[test]
        fn inspect_rejects_downgrade_over_flat_or_legacy_disabled_backup() {
            let app = App::new("inspect-disabled-floor");
            let id = extension_id();
            let updates = app.updates();

            // Flat disabled backup at build 5 rejects inspecting build 4 or 5, allows build 6.
            let build4 = app.package(&id, crate::APP_ID, (2, 0), 4);
            let build5 = app.package(&id, crate::APP_ID, (2, 0), 5);
            let build6 = app.package(&id, crate::APP_ID, (2, 0), 6);
            fs::create_dir_all(updates.join(DISABLED)).unwrap();
            fs::write(disabled_package_path(&updates, &id), &build5).unwrap();

            let err4 = inspect_package(&updates, &build4, verifier_of(&app)).unwrap_err();
            assert!(err4.contains("not newer"), "{err4}");
            let err5 = inspect_package(&updates, &build5, verifier_of(&app)).unwrap_err();
            assert!(err5.contains("not newer"), "{err5}");
            let info6 = inspect_package(&updates, &build6, verifier_of(&app)).unwrap();
            assert_eq!((info6.build, info6.installed_build), (6, 5));

            // Legacy disabled dir at build 5 also enforces floor and catches case collisions.
            let legacy_id = format!("{}.legacy", crate::APP_ID);
            let legacy_dir = updates.join(DISABLED).join(&legacy_id);
            fs::create_dir_all(&legacy_dir).unwrap();
            let legacy_b4 = app.package(&legacy_id, crate::APP_ID, (2, 0), 4);
            let legacy_b5 = app.package(&legacy_id, crate::APP_ID, (2, 0), 5);
            fs::write(legacy_dir.join(CURRENT), &legacy_b5).unwrap();

            let upper_legacy = format!("{}.LEGACY", crate::APP_ID);
            let upper_pkg = app.package(&upper_legacy, crate::APP_ID, (2, 0), 1);
            let case_err = inspect_package(&updates, &upper_pkg, verifier_of(&app)).unwrap_err();
            assert!(case_err.contains("case-insensitive"), "{case_err}");

            let legacy_err = inspect_package(&updates, &legacy_b4, verifier_of(&app)).unwrap_err();
            assert!(legacy_err.contains("not newer"), "{legacy_err}");
            assert!(!legacy_dir.exists());
            assert!(disabled_package_path(&updates, &legacy_id).is_file());
        }

        #[test]
        fn backup_for_disable_preserves_previous_backup_for_rollback_and_cleans_prev_on_commit() {
            let app = App::new("transactional-disable-backup");
            let id = extension_id();
            let updates = app.updates();

            let build1 = app.package(&id, crate::APP_ID, (2, 0), 1);
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);
            app.write_active(&id, CURRENT, &build2);

            // Case 1: Existing backup (build 1) is preserved in `.prev` and restored on rollback.
            fs::create_dir_all(updates.join(DISABLED)).unwrap();
            fs::write(disabled_package_path(&updates, &id), &build1).unwrap();

            backup_for_disable(&updates, &id).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);
            assert!(disabled_prev_backup_path(&updates, &id).is_file());
            // Listing ignores hidden `.prev` snapshots.
            assert_eq!(list_disabled(&updates).unwrap().len(), 1);

            finish_disable_backup(&updates, &id, false).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build1);
            assert!(!disabled_prev_backup_path(&updates, &id).exists());

            // Case 2: Commit removes `.prev` and leaves build 2 in place.
            backup_for_disable(&updates, &id).unwrap();
            assert!(disabled_prev_backup_path(&updates, &id).is_file());
            finish_disable_backup(&updates, &id, true).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);
            assert!(!disabled_prev_backup_path(&updates, &id).exists());

            // Case 3: Rollback with no prior backup removes the newly created backup.
            remove_disabled(&updates, &id).unwrap();
            backup_for_disable(&updates, &id).unwrap();
            assert!(!disabled_prev_backup_path(&updates, &id).exists());
            finish_disable_backup(&updates, &id, false).unwrap();
            assert!(!disabled_package_path(&updates, &id).exists());
        }

        #[test]
        fn rollback_retains_disabled_backup_when_trial_package_was_already_deleted() {
            let app = App::new("retain-cancelled-trial");
            let id = extension_id();
            let updates = app.updates();

            let build1 = app.package(&id, crate::APP_ID, (2, 0), 1);
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);

            // Sub-case A: Trial extension with no prior disabled backup.
            let trying_path = app.write_active(&id, TRYING, &build2);
            backup_for_disable(&updates, &id).unwrap();
            // Simulate NSH cancelling the trial and deleting `trying.nshpkg` before
            // directory removal fails.
            fs::remove_file(&trying_path).unwrap();
            finish_disable_backup(&updates, &id, false).unwrap();
            assert!(disabled_package_path(&updates, &id).is_file());
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);

            // Sub-case B: Trial upgrade with a prior older backup in `.prev` also retains
            // the newer backup instead of overwriting the user's only copy with build 1.
            fs::write(disabled_package_path(&updates, &id), &build1).unwrap();
            let trying_path = app.write_active(&id, TRYING, &build2);
            backup_for_disable(&updates, &id).unwrap();
            assert!(disabled_prev_backup_path(&updates, &id).is_file());
            fs::remove_file(&trying_path).unwrap();
            finish_disable_backup(&updates, &id, false).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);
            assert!(!disabled_prev_backup_path(&updates, &id).exists());
        }

        #[test]
        fn backup_for_disable_preserves_original_prev_after_crash_and_drops_stale_prev_when_inactive()
         {
            let app = App::new("stale-prev-recovery");
            let id = extension_id();
            let updates = app.updates();

            let build1 = app.package(&id, crate::APP_ID, (2, 0), 1);
            let build2 = app.package(&id, crate::APP_ID, (2, 0), 2);
            app.write_active(&id, CURRENT, &build2);
            fs::create_dir_all(updates.join(DISABLED)).unwrap();
            fs::write(disabled_package_path(&updates, &id), &build1).unwrap();

            // First disable transaction stages build 1 into `.prev` and writes build 2,
            // then crashes before uninstall completes (active build 2 still exists).
            backup_for_disable(&updates, &id).unwrap();
            assert!(disabled_prev_backup_path(&updates, &id).is_file());
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);

            // Retrying disable keeps `.prev` (build 1) untouched rather than overwriting it
            // with the interrupted build 2 in `<id>.nshpkg`, so rollback restores build 1.
            backup_for_disable(&updates, &id).unwrap();
            finish_disable_backup(&updates, &id, false).unwrap();
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build1);
            assert!(!disabled_prev_backup_path(&updates, &id).exists());

            // If a prior crash left `.prev` after uninstall had already removed the active
            // package, starting a new disable drops the stale `.prev` cleanly.
            backup_for_disable(&updates, &id).unwrap();
            assert!(disabled_prev_backup_path(&updates, &id).is_file());
            fs::remove_dir_all(updates.join(EXTENSIONS).join(&id)).unwrap();
            assert!(backup_for_disable(&updates, &id).is_err());
            assert!(!disabled_prev_backup_path(&updates, &id).exists());
            assert_eq!(read_disabled_bytes(&updates, &id).unwrap(), build2);
        }

        #[test]
        fn list_disabled_isolates_corrupt_oversized_and_symlink_legacy_dirs() {
            let app = App::new("list-disabled-isolation");
            let updates = app.updates();
            let disabled_dir = updates.join(DISABLED);
            fs::create_dir_all(&disabled_dir).unwrap();

            // 1. Legacy directory with ONLY an oversized package.
            let oversized_id = format!("{}.bad-oversized", crate::APP_ID);
            let oversized_dir = disabled_dir.join(&oversized_id);
            fs::create_dir_all(&oversized_dir).unwrap();
            fs::File::create(oversized_dir.join(CURRENT))
                .unwrap()
                .set_len(MAX_PACKAGE_BYTES + 1)
                .unwrap();

            // 2. Legacy directory with ONLY corrupt bytes.
            let corrupt_id = format!("{}.bad-corrupt", crate::APP_ID);
            let corrupt_dir = disabled_dir.join(&corrupt_id);
            fs::create_dir_all(&corrupt_dir).unwrap();
            fs::write(corrupt_dir.join(CURRENT), b"not-a-valid-nshpkg").unwrap();

            // 3. Legacy directory with an oversized trial file (and symlink on Unix) beside a
            // valid `current.nshpkg` recovers the valid package.
            let mixed_id = format!("{}.mixed", crate::APP_ID);
            let mixed_dir = disabled_dir.join(&mixed_id);
            fs::create_dir_all(&mixed_dir).unwrap();
            fs::File::create(mixed_dir.join(TRYING))
                .unwrap()
                .set_len(MAX_PACKAGE_BYTES + 1)
                .unwrap();
            let mixed_pkg = app.package(&mixed_id, crate::APP_ID, (2, 0), 2);
            fs::write(mixed_dir.join(CURRENT), &mixed_pkg).unwrap();

            // 4. Valid flat backup and valid legacy directory.
            let good_flat_id = format!("{}.good-flat", crate::APP_ID);
            let good_flat_pkg = app.package(&good_flat_id, crate::APP_ID, (2, 0), 3);
            fs::write(
                disabled_package_path(&updates, &good_flat_id),
                &good_flat_pkg,
            )
            .unwrap();

            let good_legacy_id = format!("{}.good-legacy", crate::APP_ID);
            let good_legacy_dir = disabled_dir.join(&good_legacy_id);
            fs::create_dir_all(&good_legacy_dir).unwrap();
            let good_legacy_pkg = app.package(&good_legacy_id, crate::APP_ID, (2, 0), 4);
            fs::write(good_legacy_dir.join(CURRENT), &good_legacy_pkg).unwrap();

            // 5. On Unix, also include a symlink-only legacy directory and a symlink inside `mixed`.
            #[cfg(unix)]
            let (symlink_id, symlink_dir) = {
                let symlink_id = format!("{}.bad-symlink", crate::APP_ID);
                let dir = disabled_dir.join(&symlink_id);
                fs::create_dir_all(&dir).unwrap();
                std::os::unix::fs::symlink(
                    disabled_package_path(&updates, &good_flat_id),
                    dir.join(CURRENT),
                )
                .unwrap();
                std::os::unix::fs::symlink(
                    disabled_package_path(&updates, &good_flat_id),
                    mixed_dir.join(NEXT),
                )
                .unwrap();
                (symlink_id, dir)
            };

            let listed = list_disabled(&updates).unwrap();
            let expected = vec![
                (corrupt_id.as_str(), 0),
                (oversized_id.as_str(), 0),
                #[cfg(unix)]
                (symlink_id.as_str(), 0),
                (good_flat_id.as_str(), 3),
                (good_legacy_id.as_str(), 4),
                (mixed_id.as_str(), 2),
            ];
            assert_eq!(
                listed
                    .iter()
                    .map(|entry| (entry.id.as_str(), entry.build))
                    .collect::<Vec<_>>(),
                expected
            );
            // Problematic legacy directories are preserved rather than deleted or aborting the listing.
            assert!(oversized_dir.is_dir());
            assert!(corrupt_dir.is_dir());
            #[cfg(unix)]
            assert!(symlink_dir.is_dir());
            // Recoverable legacy directories migrated cleanly.
            assert!(!mixed_dir.exists());
            assert!(!good_legacy_dir.exists());
            assert_eq!(read_disabled_bytes(&updates, &mixed_id).unwrap(), mixed_pkg);
        }

        #[test]
        fn list_disabled_preserves_fail_closed_placeholders_for_corrupt_oversized_mismatched_and_symlink_backups()
         {
            let app = App::new("list-disabled-fail-closed");
            let updates = app.updates();
            let disabled_dir = updates.join(DISABLED);
            fs::create_dir_all(&disabled_dir).unwrap();

            // Valid disabled backup continues to return full metadata.
            let valid_id = format!("{}.valid", crate::APP_ID);
            let valid_pkg = app.package(&valid_id, crate::APP_ID, (2, 0), 5);
            fs::write(disabled_package_path(&updates, &valid_id), &valid_pkg).unwrap();

            // Corrupt flat `.nshpkg`.
            let corrupt_flat_id = format!("{}.corrupt-flat", crate::APP_ID);
            fs::write(
                disabled_package_path(&updates, &corrupt_flat_id),
                b"truncated-or-corrupt",
            )
            .unwrap();

            // Oversized flat `.nshpkg`.
            let oversized_flat_id = format!("{}.oversized-flat", crate::APP_ID);
            fs::File::create(disabled_package_path(&updates, &oversized_flat_id))
                .unwrap()
                .set_len(MAX_PACKAGE_BYTES + 1)
                .unwrap();

            // Non-regular directory named `<id>.nshpkg`.
            let dir_pkg_id = format!("{}.dir-pkg", crate::APP_ID);
            fs::create_dir_all(disabled_package_path(&updates, &dir_pkg_id)).unwrap();

            // Mismatched header id inside `<id>.nshpkg`.
            let mismatched_id = format!("{}.mismatched", crate::APP_ID);
            fs::write(disabled_package_path(&updates, &mismatched_id), &valid_pkg).unwrap();

            // Unrelated regular file and hidden staging snapshot are still ignored.
            fs::write(disabled_dir.join("README.txt"), b"ignore").unwrap();
            fs::write(disabled_prev_backup_path(&updates, &valid_id), &valid_pkg).unwrap();

            #[cfg(unix)]
            let (symlink_flat_id, symlink_legacy_id) = {
                let sym_flat = format!("{}.symlink-flat", crate::APP_ID);
                std::os::unix::fs::symlink(
                    disabled_package_path(&updates, &valid_id),
                    disabled_package_path(&updates, &sym_flat),
                )
                .unwrap();

                let sym_legacy = format!("{}.symlink-legacy", crate::APP_ID);
                let external_dir = app.dir.0.join("external-legacy");
                fs::create_dir_all(&external_dir).unwrap();
                std::os::unix::fs::symlink(&external_dir, disabled_dir.join(&sym_legacy)).unwrap();

                (sym_flat, sym_legacy)
            };

            let listed = list_disabled(&updates).unwrap();
            let by_id: std::collections::BTreeMap<&str, &super::DisabledExtension> = listed
                .iter()
                .map(|entry| (entry.id.as_str(), entry))
                .collect();

            let expected_placeholder = |id: &str| super::DisabledExtension {
                id: id.to_owned(),
                name: id.to_owned(),
                version: String::new(),
                build: 0,
                api: None,
                signer: String::new(),
            };

            assert_eq!(
                by_id.get(valid_id.as_str()).copied(),
                Some(&super::DisabledExtension {
                    id: valid_id.clone(),
                    name: "Tools".into(),
                    version: "0.1.5".into(),
                    build: 5,
                    api: Some("2.0".into()),
                    signer: app.root.public().id(),
                })
            );
            for bad_id in [
                corrupt_flat_id.as_str(),
                oversized_flat_id.as_str(),
                dir_pkg_id.as_str(),
                mismatched_id.as_str(),
            ] {
                assert_eq!(
                    by_id.get(bad_id).copied(),
                    Some(&expected_placeholder(bad_id)),
                    "missing fail-closed placeholder for {bad_id}"
                );
                assert!(read_disabled_bytes(&updates, bad_id).is_err());
            }

            #[cfg(unix)]
            for bad_id in [symlink_flat_id.as_str(), symlink_legacy_id.as_str()] {
                assert_eq!(
                    by_id.get(bad_id).copied(),
                    Some(&expected_placeholder(bad_id)),
                    "missing fail-closed placeholder for {bad_id}"
                );
                assert!(read_disabled_bytes(&updates, bad_id).is_err());
            }

            assert!(!by_id.contains_key("README.txt"));
            let expected_count = if cfg!(unix) { 7 } else { 5 };
            assert_eq!(listed.len(), expected_count);
            assert_eq!(
                disabled_list_json(&[expected_placeholder(&corrupt_flat_id)]),
                json!([{
                    "id": corrupt_flat_id,
                    "name": corrupt_flat_id,
                    "version": "",
                    "build": 0,
                    "api": null,
                    "signer": "",
                }])
            );
        }

        #[test]
        fn bundled_extensions_dir_for_resolves_desktop_and_macos_bundle_paths() {
            let root = TempDir::new("bundled-dir-resolve");
            let exe_dir = root.0.join("DangoFBT.app/Contents/MacOS");
            fs::create_dir_all(&exe_dir).unwrap();

            // Non-macOS always resolves `<exe_dir>/nsh/assets/bundled-extensions`.
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, false),
                exe_dir.join("nsh/assets").join(BUNDLED)
            );

            // macOS falls back to `<exe_dir>/nsh/assets/bundled-extensions` when Resources path is absent.
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, true),
                exe_dir.join("nsh/assets").join(BUNDLED)
            );

            // macOS prefers `<exe_dir>/../Resources/nsh/assets/bundled-extensions` once present.
            let resources_bundled = root
                .0
                .join("DangoFBT.app/Contents/Resources/nsh/assets")
                .join(BUNDLED);
            fs::create_dir_all(&resources_bundled).unwrap();
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, true),
                resources_bundled
            );
        }

        #[test]
        fn bundled_extensions_dir_for_discovers_macos_resources_assets_fallback() {
            let root = TempDir::new("bundled-dir-macos-fallback");
            let exe_dir = root.0.join("DangoFBT.app/Contents/MacOS");
            let resources_assets_bundled = root
                .0
                .join("DangoFBT.app/Contents/Resources/assets")
                .join(BUNDLED);
            fs::create_dir_all(&exe_dir).unwrap();
            fs::create_dir_all(&resources_assets_bundled).unwrap();

            // macOS discovers `Contents/Resources/assets/bundled-extensions` when
            // `Contents/Resources/nsh/assets/bundled-extensions` is absent.
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, true),
                resources_assets_bundled
            );
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, false),
                exe_dir.join("nsh/assets").join(BUNDLED)
            );

            // Preferred `Contents/Resources/nsh/assets/bundled-extensions` wins once present
            // (including as a symlink so downstream symlink rejection still triggers).
            let resources_nsh_bundled = root
                .0
                .join("DangoFBT.app/Contents/Resources/nsh/assets")
                .join(BUNDLED);
            #[cfg(unix)]
            {
                fs::create_dir_all(resources_nsh_bundled.parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(root.0.join("missing-target"), &resources_nsh_bundled)
                    .unwrap();
                assert_eq!(
                    bundled_extensions_dir_for(&exe_dir, true),
                    resources_nsh_bundled
                );
                fs::remove_file(&resources_nsh_bundled).unwrap();
            }

            fs::create_dir_all(&resources_nsh_bundled).unwrap();
            assert_eq!(
                bundled_extensions_dir_for(&exe_dir, true),
                resources_nsh_bundled
            );
        }

        #[test]
        fn list_bundled_extensions_returns_empty_when_dir_is_missing() {
            let app = App::with_scopes("bundled-missing", &["dev.dangovr.dangofbt.*".into()]);
            let missing = app.dir.0.join("no-such-bundled-dir");
            assert_eq!(
                list_bundled_extensions_in(&missing, verifier_of(&app)).unwrap(),
                Vec::new()
            );
        }

        #[test]
        fn list_bundled_extensions_returns_verified_official_packages_sorted_even_when_installed() {
            let app = App::with_scopes("bundled-sorted", &["dev.dangovr.dangofbt.*".into()]);
            let bundled_dir = app.resources.join("assets").join(BUNDLED);
            fs::create_dir_all(&bundled_dir).unwrap();

            let devtools_id = "dev.dangovr.dangofbt.slimenrf.devtools";
            let manager_id = "dev.dangovr.dangofbt.slimenrf";
            let devtools_pkg = app.package(devtools_id, crate::APP_ID, (2, 0), 20);
            let manager_pkg = app.package(manager_id, crate::APP_ID, (2, 0), 20);

            // Write in reverse lexical order and pre-install an equal/newer build to confirm
            // `list_bundled_extensions_in` passes `installed_build = 0` and sorts ascending.
            fs::write(
                bundled_dir.join(format!("{devtools_id}.nshpkg")),
                &devtools_pkg,
            )
            .unwrap();
            fs::write(
                bundled_dir.join(format!("{manager_id}.nshpkg")),
                &manager_pkg,
            )
            .unwrap();
            app.write_active(manager_id, CURRENT, &manager_pkg);

            let listed = list_bundled_extensions_in(&bundled_dir, verifier_of(&app)).unwrap();
            assert_eq!(
                listed,
                vec![
                    BundledExtension {
                        id: manager_id.into(),
                        name: "Tools".into(),
                        version: "0.1.20".into(),
                        build: 20,
                        api: Some("2.0".into()),
                        signer: app.root.public().id(),
                    },
                    BundledExtension {
                        id: devtools_id.into(),
                        name: "Tools".into(),
                        version: "0.1.20".into(),
                        build: 20,
                        api: Some("2.0".into()),
                        signer: app.root.public().id(),
                    },
                ]
            );
            assert_eq!(
                bundled_list_json(&listed),
                json!([
                    {
                        "id": manager_id,
                        "name": "Tools",
                        "version": "0.1.20",
                        "build": 20,
                        "api": "2.0",
                        "signer": app.root.public().id(),
                    },
                    {
                        "id": devtools_id,
                        "name": "Tools",
                        "version": "0.1.20",
                        "build": 20,
                        "api": "2.0",
                        "signer": app.root.public().id(),
                    },
                ])
            );
        }

        #[test]
        fn list_bundled_extensions_skips_invalid_entries_without_failing_valid_ones() {
            let app = App::with_scopes(
                "bundled-filtering",
                &[
                    "dev.dangovr.dangofbt.*".into(),
                    "dev.dangovr.slimenrf".into(),
                    "com.example.thirdparty".into(),
                ],
            );
            let untrusted_app = App::with_scopes(
                "bundled-untrusted",
                &["dev.dangovr.dangofbt.untrusted".into()],
            );
            let bundled_dir = app.resources.join("assets").join(BUNDLED);
            fs::create_dir_all(&bundled_dir).unwrap();

            assert!(is_official_bundled_id("dev.dangovr.dangofbt.slimenrf"));
            assert!(is_official_bundled_id(
                "dev.dangovr.dangofbt.slimenrf.devtools"
            ));
            assert!(!is_official_bundled_id("dev.dangovr.slimenrf"));
            assert!(!is_official_bundled_id("dev.dangovr.slimenrf.devtools"));
            assert!(!is_official_bundled_id("dev.dangovr.dangofbt"));

            // Valid official package that must still be returned.
            let valid_id = "dev.dangovr.dangofbt.slimenrf";
            let valid_pkg = app.package(valid_id, crate::APP_ID, (2, 0), 5);
            fs::write(bundled_dir.join(format!("{valid_id}.nshpkg")), &valid_pkg).unwrap();

            // Non-.nshpkg file.
            fs::write(bundled_dir.join("README.txt"), b"ignore me").unwrap();

            // Legacy `dev.dangovr.*` package without `.dangofbt.` must be rejected even if
            // signed by the app's trusted root.
            let legacy_id = "dev.dangovr.slimenrf";
            let legacy_pkg = app.package(legacy_id, crate::APP_ID, (2, 0), 1);
            let legacy_path = bundled_dir.join(format!("{legacy_id}.nshpkg"));
            fs::write(&legacy_path, &legacy_pkg).unwrap();
            assert!(verifier_of(&app)(&legacy_path, legacy_id, 0).is_ok());

            // Non-`dev.dangovr.dangofbt.*` package (even if signed by the app's trusted root).
            let third_party = app.package("com.example.thirdparty", crate::APP_ID, (2, 0), 1);
            fs::write(
                bundled_dir.join("com.example.thirdparty.nshpkg"),
                &third_party,
            )
            .unwrap();

            // Mismatched stem vs signed header id.
            let other_pkg = app.package("dev.dangovr.dangofbt.other", crate::APP_ID, (2, 0), 1);
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.mismatched.nshpkg"),
                &other_pkg,
            )
            .unwrap();

            // Non-matching host app id.
            let foreign_host = app.package(
                "dev.dangovr.dangofbt.wronghost",
                "com.example.other",
                (2, 0),
                1,
            );
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.wronghost.nshpkg"),
                &foreign_host,
            )
            .unwrap();

            // Signed by an untrusted root (fails verifier).
            let untrusted_pkg =
                untrusted_app.package("dev.dangovr.dangofbt.untrusted", crate::APP_ID, (2, 0), 1);
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.untrusted.nshpkg"),
                &untrusted_pkg,
            )
            .unwrap();

            // Corrupt bytes and non-regular directory with `.nshpkg` suffix.
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.corrupt.nshpkg"),
                b"not-a-package",
            )
            .unwrap();
            fs::create_dir_all(bundled_dir.join("dev.dangovr.dangofbt.folder.nshpkg")).unwrap();

            // Symlinked package file on Unix: valid, trusted package outside `bundled_dir`
            // with matching stem == header id so symlink rejection alone excludes it.
            #[cfg(unix)]
            {
                let symlinked_id = "dev.dangovr.dangofbt.symlinked";
                let symlinked_pkg = app.package(symlinked_id, crate::APP_ID, (2, 0), 3);
                let external_pkg_path = app.dir.0.join(format!("{symlinked_id}.nshpkg"));
                fs::write(&external_pkg_path, &symlinked_pkg).unwrap();
                assert!(verifier_of(&app)(&external_pkg_path, symlinked_id, 0).is_ok());
                std::os::unix::fs::symlink(
                    &external_pkg_path,
                    bundled_dir.join(format!("{symlinked_id}.nshpkg")),
                )
                .unwrap();
            }

            let listed = list_bundled_extensions_in(&bundled_dir, verifier_of(&app)).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].id, valid_id);
            assert_eq!(listed[0].build, 5);

            // When the verifier closure rejects everything, all entries are skipped cleanly.
            let rejected =
                list_bundled_extensions_in(&bundled_dir, |_, _, _| Err("untrusted".into()))
                    .unwrap();
            assert!(rejected.is_empty());

            // A symlinked bundled-extensions directory itself is rejected with an error.
            #[cfg(unix)]
            {
                let linked_dir = app.dir.0.join("linked-bundled-extensions");
                std::os::unix::fs::symlink(&bundled_dir, &linked_dir).unwrap();
                let err = list_bundled_extensions_in(&linked_dir, verifier_of(&app)).unwrap_err();
                assert!(err.contains("symlink"), "{err}");
            }
        }

        #[test]
        fn read_bundled_extension_bytes_validates_id_symlinks_host_and_header() {
            let app = App::with_scopes(
                "bundled-read",
                &[
                    "dev.dangovr.dangofbt.*".into(),
                    "dev.dangovr.slimenrf".into(),
                ],
            );
            let bundled_dir = app.resources.join("assets").join(BUNDLED);
            fs::create_dir_all(&bundled_dir).unwrap();

            let id = "dev.dangovr.dangofbt.slimenrf";
            let bytes = app.package(id, crate::APP_ID, (2, 0), 7);
            fs::write(bundled_dir.join(format!("{id}.nshpkg")), &bytes).unwrap();

            // Write a signed legacy `dev.dangovr.slimenrf.nshpkg` to confirm prefix rejection
            // happens even when the file is present and signed by the trusted root.
            let legacy_bytes = app.package("dev.dangovr.slimenrf", crate::APP_ID, (2, 0), 7);
            fs::write(
                bundled_dir.join("dev.dangovr.slimenrf.nshpkg"),
                &legacy_bytes,
            )
            .unwrap();

            // Happy path returns exact raw bytes.
            assert_eq!(
                read_bundled_extension_bytes_in(&bundled_dir, id).unwrap(),
                bytes
            );

            // Rejects path traversal, invalid ids, legacy `dev.dangovr.*` ids, and non-`dev.dangovr.dangofbt.*` ids.
            for bad in [
                "",
                ".",
                "..",
                "../dev.dangovr.dangofbt.slimenrf",
                "dev.dangovr.dangofbt.slimenrf/../other",
                "dev.dangovr.dangofbt.sub/dir",
                "dev.dangovr.dangofbt.sub\\dir",
                "dev.dangovr.dangofbt",
                "dev.dangovr.dangofbt.",
                "dev.dangovr.dangofbt..slimenrf",
                "dev.dangovr.slimenrf",
                "dev.dangovr.slimenrf.devtools",
                "com.example.tools",
            ] {
                let err = read_bundled_extension_bytes_in(&bundled_dir, bad).unwrap_err();
                assert!(
                    err.starts_with("invalid bundled extension id:"),
                    "{bad:?}: {err}"
                );
            }

            // Missing official package fails cleanly.
            let missing_err =
                read_bundled_extension_bytes_in(&bundled_dir, "dev.dangovr.dangofbt.missing")
                    .unwrap_err();
            assert!(
                missing_err.starts_with("bundled extension is not present:"),
                "{missing_err}"
            );

            // Stem/header id mismatch fails.
            let other_pkg = app.package("dev.dangovr.dangofbt.other", crate::APP_ID, (2, 0), 1);
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.mismatched.nshpkg"),
                &other_pkg,
            )
            .unwrap();
            let mismatch_err =
                read_bundled_extension_bytes_in(&bundled_dir, "dev.dangovr.dangofbt.mismatched")
                    .unwrap_err();
            assert!(
                mismatch_err.contains("dev.dangovr.dangofbt.other"),
                "{mismatch_err}"
            );

            // Wrong host app id fails.
            let foreign_pkg = app.package(
                "dev.dangovr.dangofbt.wronghost",
                "com.example.other",
                (2, 0),
                1,
            );
            fs::write(
                bundled_dir.join("dev.dangovr.dangofbt.wronghost.nshpkg"),
                &foreign_pkg,
            )
            .unwrap();
            let host_err =
                read_bundled_extension_bytes_in(&bundled_dir, "dev.dangovr.dangofbt.wronghost")
                    .unwrap_err();
            assert!(host_err.contains("different host app"), "{host_err}");

            // Non-regular directory named `<id>.nshpkg` fails.
            fs::create_dir_all(bundled_dir.join("dev.dangovr.dangofbt.folder.nshpkg")).unwrap();
            assert!(
                read_bundled_extension_bytes_in(&bundled_dir, "dev.dangovr.dangofbt.folder")
                    .is_err()
            );

            // Symlinked file and symlinked bundled directory both fail on Unix.
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(
                    bundled_dir.join(format!("{id}.nshpkg")),
                    bundled_dir.join("dev.dangovr.dangofbt.symlink.nshpkg"),
                )
                .unwrap();
                let file_err =
                    read_bundled_extension_bytes_in(&bundled_dir, "dev.dangovr.dangofbt.symlink")
                        .unwrap_err();
                assert!(file_err.contains("symlink"), "{file_err}");

                let linked_dir = app.dir.0.join("linked-read-dir");
                std::os::unix::fs::symlink(&bundled_dir, &linked_dir).unwrap();
                let dir_err = read_bundled_extension_bytes_in(&linked_dir, id).unwrap_err();
                assert!(dir_err.contains("symlink"), "{dir_err}");
            }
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
        pub(in crate::nsh_exports) async fn list_disabled_extensions_impl()
        -> Result<JsonValue, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn backup_extension_for_disable_impl(
            _id: String,
        ) -> Result<(), String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn finish_disable_backup_impl(
            _id: String,
            _commit: bool,
        ) -> Result<(), String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn read_disabled_extension_bytes_impl(
            _id: String,
        ) -> Result<Vec<u8>, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn remove_disabled_extension_impl(
            _id: String,
        ) -> Result<(), String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn read_extension_file_impl(
            _path: String,
        ) -> Result<Vec<u8>, String> {
            Err(UNSUPPORTED.to_owned())
        }

        pub(in crate::nsh_exports) async fn list_bundled_extensions_impl(
            _sys: System,
        ) -> Result<JsonValue, String> {
            Ok(JsonValue::Array(Vec::new()))
        }

        pub(in crate::nsh_exports) async fn read_bundled_extension_bytes_impl(
            _id: String,
        ) -> Result<Vec<u8>, String> {
            Err("bundled extensions are unavailable on this platform".to_owned())
        }

        pub(in crate::nsh_exports) async fn inspect_extension_bytes_impl(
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
