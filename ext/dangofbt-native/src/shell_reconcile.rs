//! Pre-launch reconciliation for installed desktop shells.
//!
//! When a full desktop installation changes (upgrade, downward channel switch,
//! rollback, or same-build reinstall), removes superseded app-level Fast OTA
//! `.nshpkg` files, syncs already-installed/disabled official bundled
//! extensions if they came from a higher build or stale same-build copy, and
//! clamps `updates/trust/nsh-trust.json` build floors (preserving signed
//! revocations and third-party entries) before `nsh_engine::updates::launch()`
//! inspects `updates/`.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nsh_package::{PublicKey, Revocations, TrustStore};
use serde::{Deserialize, Serialize};

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
use crate::APP_ID;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
use crate::nsh_exports::app_updater::ownership::{TargetOs, resources_dir_for_exe_dir};

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
const COMPILED_VERSION: &str = env!("DANGOFBT_APP_VERSION");
const OFFICIAL_EXTENSION_PREFIX: &str = "dev.dangovr.dangofbt.";
const SHELL_STAMP_FILE: &str = "shell-stamp.json";
const MAX_STAMP_BYTES: u64 = 4096;
const MAX_PACKAGE_BYTES: u64 = 64 * 1024 * 1024;
const TRUST_DIR: &str = "trust";
const TRUST_FILE: &str = "nsh-trust.json";
const TRUST_BACKUP_FILE: &str = "nsh-trust.json.bak";
const LOCK_FILE: &str = "lock";
const PACKAGES_DIR: &str = "packages";
const EXTENSIONS_DIR: &str = "extensions";
const DISABLED_DIR: &str = "extensions-disabled";
const BUNDLED_DIR: &str = "bundled-extensions";
const CURRENT_PKG: &str = "current.nshpkg";
const NEXT_PKG: &str = "next.nshpkg";
const TRYING_PKG: &str = "trying.nshpkg";
const RESTART_LOCK_RETRIES: usize = 20;
const RESTART_LOCK_SLEEP: Duration = Duration::from_millis(10);

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReconcileOutcome {
    NotPackaged,
    Skipped,
    Unchanged,
    LockedByOtherInstance,
    Reconciled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShellStamp {
    app_id: String,
    compiled_version: String,
    updater_version: String,
    build: u64,
    updater_config_len: u64,
    bundle_len: Option<u64>,
    bundle_mtime_secs: Option<i64>,
    bundle_mtime_nanos: Option<u32>,
}

#[derive(Debug)]
struct VerifiedBundledExtension {
    id: String,
    build: u64,
    identity: String,
    raw_bytes: Vec<u8>,
}

/// Reconciles NSH update state against the currently installed desktop shell
/// before `nsh_engine::updates::launch()` runs. Best-effort: never aborts launch.
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
pub(crate) fn reconcile_before_launch(wait_for_restarted_pid: bool) {
    let Some(resources_dir) = current_resources_dir() else {
        return;
    };
    let Some(updates_dir) = current_updates_dir(APP_ID) else {
        return;
    };
    if let Err(err) = reconcile_shell_in(
        &resources_dir,
        &updates_dir,
        APP_ID,
        COMPILED_VERSION,
        wait_for_restarted_pid,
    ) {
        eprintln!("dangofbt: pre-launch shell reconciliation skipped: {err}");
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
fn current_resources_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let text = exe.to_string_lossy();
    let cleaned = match text.strip_suffix(" (deleted)") {
        Some(path) => PathBuf::from(path),
        None => exe,
    };
    let exe_dir = cleaned.parent()?;
    Some(resources_dir_for_exe_dir(TargetOs::current(), exe_dir))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
fn app_dir_name(id: Option<&str>) -> &str {
    id.filter(|id| {
        !id.is_empty() && !id.contains(['/', '\\', ':', '\0']) && *id != "." && *id != ".."
    })
    .unwrap_or("default")
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
fn support_dir_in(os: &str, env: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let env = |name| env(name).filter(|v| !v.as_os_str().is_empty());
    match os {
        "android" => None,
        "macos" | "ios" => env("HOME").map(|home| home.join("Library/Application Support")),
        "windows" => env("APPDATA"),
        _ => env("XDG_DATA_HOME").or_else(|| env("HOME").map(|home| home.join(".local/share"))),
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(windows, feature = "windows-desktop")
))]
fn current_updates_dir(app_id: &str) -> Option<PathBuf> {
    let support = support_dir_in(std::env::consts::OS, |name| {
        std::env::var_os(name).map(PathBuf::from)
    })?;
    Some(support.join(app_dir_name(Some(app_id))).join("updates"))
}

fn system_time_parts(time: SystemTime) -> (i64, u32) {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => (
            i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
            d.subsec_nanos(),
        ),
        Err(err) => {
            let d = err.duration();
            let secs = i64::try_from(d.as_secs()).unwrap_or(i64::MAX);
            if d.subsec_nanos() == 0 {
                (-secs, 0)
            } else {
                (-secs - 1, 1_000_000_000 - d.subsec_nanos())
            }
        }
    }
}

fn read_regular_file(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("{}: {err}", path.display())),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Ok(None);
    }
    if meta.len() > max_bytes {
        return Err(format!(
            "{}: exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let bytes = fs::read(path).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(Some(bytes))
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_dir())
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn remove_regular_file(path: &Path) {
    if let Ok(meta) = fs::symlink_metadata(path)
        && !meta.file_type().is_symlink()
        && meta.file_type().is_file()
    {
        let _ = fs::remove_file(path);
    }
}

fn remove_real_dir(path: &Path) {
    if is_real_dir(path) {
        let _ = fs::remove_dir_all(path);
    }
}

fn write_atomic_file(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if is_symlink(dest) {
        return Err(format!("{}: refusing to overwrite symlink", dest.display()));
    }
    let parent = dest
        .parent()
        .ok_or_else(|| format!("{}: missing parent directory", dest.display()))?;
    if !parent.exists() {
        fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    if !is_real_dir(parent) {
        return Err(format!(
            "{}: parent is not a real directory",
            parent.display()
        ));
    }
    let stem = dest
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{stem}.{}.{seq}.tmp", std::process::id()));
    let write_res = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {err}", tmp.display()));
    }
    if let Err(err) = fs::rename(&tmp, dest) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {err}", dest.display()));
    }
    Ok(())
}

fn compute_shell_stamp(
    resources_dir: &Path,
    expected_app_id: &str,
    compiled_version: &str,
    updater_version: &str,
    shipped_build: u64,
    updater_config_len: u64,
) -> ShellStamp {
    let bundle_meta = ["bundle.nshc", "bundle.js"].into_iter().find_map(|name| {
        let meta = fs::symlink_metadata(resources_dir.join(name)).ok()?;
        (!meta.file_type().is_symlink() && meta.file_type().is_file()).then_some(meta)
    });
    let (bundle_len, bundle_mtime_secs, bundle_mtime_nanos) = match bundle_meta {
        Some(meta) => {
            let mtime = meta.modified().ok().map(system_time_parts);
            (
                Some(meta.len()),
                mtime.map(|(secs, _)| secs),
                mtime.map(|(_, nanos)| nanos),
            )
        }
        None => (None, None, None),
    };
    ShellStamp {
        app_id: expected_app_id.to_owned(),
        compiled_version: compiled_version.to_owned(),
        updater_version: updater_version.to_owned(),
        build: shipped_build,
        updater_config_len,
        bundle_len,
        bundle_mtime_secs,
        bundle_mtime_nanos,
    }
}

fn try_acquire_updates_lock(
    updates_dir: &Path,
    wait_for_restarted_pid: bool,
) -> Result<Option<File>, String> {
    let lock_path = updates_dir.join(LOCK_FILE);
    if is_symlink(&lock_path) {
        return Err(format!("{}: refusing symlink lock", lock_path.display()));
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|err| format!("{}: {err}", lock_path.display()))?;
    let retries = if wait_for_restarted_pid && nsh_core::restart::wait_for_pid().is_some() {
        RESTART_LOCK_RETRIES
    } else {
        0
    };
    for attempt in 0..=retries {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => {
                if attempt < retries {
                    thread::sleep(RESTART_LOCK_SLEEP);
                    continue;
                }
                return Ok(None);
            }
            Err(TryLockError::Error(err)) if err.kind() == ErrorKind::Unsupported => {
                return Ok(Some(file));
            }
            Err(TryLockError::Error(err)) => {
                return Err(format!("{}: {err}", lock_path.display()));
            }
        }
    }
    Ok(None)
}

fn is_stale_app_update_file(name: &str) -> bool {
    matches!(
        name,
        CURRENT_PKG | NEXT_PKG | TRYING_PKG | "next.nshpkg.part"
    ) || (name.starts_with("trying-")
        && (name.ends_with(".nshpkg") || name.ends_with(".nshpkg.part")))
        || (name.starts_with("current-") && name.ends_with(".nshpkg.part"))
        || (name.starts_with("next-")
            && (name.ends_with(".nshpkg.part") || name.ends_with(".nshpkg.part.lock")))
        || (name.starts_with("patch-")
            && (name.ends_with(".nshpatch") || name.ends_with(".nshpatch.part")))
}

fn clean_stale_app_packages(updates_dir: &Path) {
    if let Ok(entries) = fs::read_dir(updates_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name.to_str().is_some_and(is_stale_app_update_file) {
                remove_regular_file(&entry.path());
            }
        }
    }
    remove_real_dir(&updates_dir.join(PACKAGES_DIR));
}

fn read_trust_json(trust_dir: &Path) -> Option<serde_json::Map<String, serde_json::Value>> {
    for file_name in [TRUST_FILE, TRUST_BACKUP_FILE] {
        let Ok(Some(bytes)) = read_regular_file(&trust_dir.join(file_name), 1024 * 1024) else {
            continue;
        };
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(&bytes) {
            return Some(map);
        }
    }
    None
}

fn verify_bundled_extensions(
    resources_dir: &Path,
    updates_dir: &Path,
    expected_app_id: &str,
    extension_roots: &[String],
) -> Vec<VerifiedBundledExtension> {
    if extension_roots.is_empty() {
        return Vec::new();
    }
    let bundled_dir = resources_dir.join("assets").join(BUNDLED_DIR);
    if !is_real_dir(&bundled_dir) {
        return Vec::new();
    }
    let mut trust = TrustStore::new();
    let mut root_count = 0usize;
    for raw_root in extension_roots {
        if let Ok(key) = PublicKey::from_base64(raw_root) {
            trust.add_root(key);
            root_count += 1;
        }
    }
    if root_count == 0 {
        return Vec::new();
    }
    // Enforce stored signed revocations without consulting the old channel's build floor.
    if let Some(trust_map) = read_trust_json(&updates_dir.join(TRUST_DIR))
        && let Some(rev_val) = trust_map.get("revocations")
        && !rev_val.is_null()
        && let Ok(revocations) = serde_json::from_value::<Revocations>(rev_val.clone())
    {
        let _ = trust.update_revocations(revocations);
    }

    let Ok(entries) = fs::read_dir(&bundled_dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("nshpkg"))
        })
        .collect();
    paths.sort();

    let mut verified_list = Vec::new();
    for path in paths {
        let Ok(Some(bytes)) = read_regular_file(&path, MAX_PACKAGE_BYTES) else {
            continue;
        };
        let Ok(verified) = trust.verify(&bytes, "") else {
            continue;
        };
        if !verified.app.id.starts_with(OFFICIAL_EXTENSION_PREFIX) {
            continue;
        }
        if verified
            .extension
            .as_ref()
            .is_none_or(|ext| ext.host != expected_app_id)
        {
            continue;
        }
        let raw_bytes = nsh_package::decompress(&bytes).unwrap_or(bytes);
        verified_list.push(VerifiedBundledExtension {
            id: verified.app.id,
            build: verified.app.build,
            identity: verified.sha256,
            raw_bytes,
        });
    }
    verified_list
}

fn is_extension_staged_file(name: &str) -> bool {
    matches!(name, NEXT_PKG | TRYING_PKG | "next.nshpkg.part")
        || (name.starts_with("trying-")
            && (name.ends_with(".nshpkg") || name.ends_with(".nshpkg.part")))
        || (name.starts_with("current-") && name.ends_with(".nshpkg.part"))
        || (name.starts_with("next-")
            && (name.ends_with(".nshpkg.part") || name.ends_with(".nshpkg.part.lock")))
        || (name.starts_with("patch-")
            && (name.ends_with(".nshpatch") || name.ends_with(".nshpatch.part")))
}

fn is_extension_trial_or_next_pkg(name: &str) -> bool {
    matches!(name, NEXT_PKG | TRYING_PKG)
        || (name.starts_with("trying-") && name.ends_with(".nshpkg"))
}

fn has_any_active_extension_pkg(ext_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(ext_dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        let matches_pkg = name
            .to_str()
            .is_some_and(|n| n == CURRENT_PKG || is_extension_trial_or_next_pkg(n));
        matches_pkg
            && fs::symlink_metadata(entry.path())
                .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.file_type().is_file())
    })
}

fn package_header_build(bytes: &[u8]) -> Option<u64> {
    nsh_package::verify_signature(bytes)
        .ok()
        .map(|header| header.app().build)
}

fn reconcile_official_extension(updates_dir: &Path, ext: &VerifiedBundledExtension) {
    let ext_dir = updates_dir.join(EXTENSIONS_DIR).join(&ext.id);
    if is_real_dir(&ext_dir) && has_any_active_extension_pkg(&ext_dir) {
        let current_path = ext_dir.join(CURRENT_PKG);
        let current_bytes = read_regular_file(&current_path, MAX_PACKAGE_BYTES)
            .ok()
            .flatten();
        let installed_build = current_bytes.as_deref().and_then(package_header_build);
        let installed_identity = current_bytes
            .as_deref()
            .and_then(|bytes| nsh_package::identity(bytes).ok());

        let needs_replace = match installed_build {
            None => true,
            Some(build) if build > ext.build => true,
            Some(build) if build == ext.build => {
                installed_identity.as_deref() != Some(ext.identity.as_str())
            }
            Some(_) => false,
        };

        if needs_replace {
            if write_atomic_file(&current_path, &ext.raw_bytes).is_ok() {
                if let Ok(entries) = fs::read_dir(&ext_dir) {
                    for entry in entries.flatten() {
                        let name = entry.file_name();
                        if name.to_str().is_some_and(is_extension_staged_file) {
                            remove_regular_file(&entry.path());
                        }
                    }
                }
                remove_real_dir(&ext_dir.join("assets"));
            }
        } else if let Ok(entries) = fs::read_dir(&ext_dir) {
            // Keep lower-build `current.nshpkg` for normal forward upgrade, but remove
            // any stale staged `next`/`trying` package from a higher-build channel.
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_str().is_some_and(is_extension_trial_or_next_pkg)
                    && let Ok(Some(bytes)) = read_regular_file(&entry.path(), MAX_PACKAGE_BYTES)
                    && package_header_build(&bytes).is_some_and(|build| build > ext.build)
                {
                    remove_regular_file(&entry.path());
                }
            }
        }
    }

    let disabled_path = updates_dir
        .join(DISABLED_DIR)
        .join(format!("{}.nshpkg", ext.id));
    if let Ok(Some(disabled_bytes)) = read_regular_file(&disabled_path, MAX_PACKAGE_BYTES) {
        let disabled_build = package_header_build(&disabled_bytes);
        let disabled_identity = nsh_package::identity(&disabled_bytes).ok();
        let needs_disabled_replace = match disabled_build {
            Some(build) if build > ext.build => true,
            Some(build) if build == ext.build => {
                disabled_identity.as_deref() != Some(ext.identity.as_str())
            }
            _ => false,
        };
        if needs_disabled_replace {
            let _ = write_atomic_file(&disabled_path, &ext.raw_bytes);
        }
    }
}

fn clamp_trust_store_floors(
    updates_dir: &Path,
    ceilings: &BTreeMap<String, u64>,
) -> Result<bool, String> {
    if ceilings.is_empty() {
        return Ok(false);
    }
    let trust_dir = updates_dir.join(TRUST_DIR);
    if !is_real_dir(&trust_dir) {
        return Ok(false);
    }
    let Some(mut doc) = read_trust_json(&trust_dir) else {
        return Ok(false);
    };
    let mut changed = false;

    if let Some(builds) = doc
        .get_mut("builds")
        .and_then(serde_json::Value::as_object_mut)
    {
        for (id, &ceiling) in ceilings {
            if let Some(slot) = builds.get_mut(id)
                && slot.as_u64().is_some_and(|build| build > ceiling)
            {
                *slot = serde_json::Value::from(ceiling);
                changed = true;
            }
        }
    }

    if let Some(by_root) = doc
        .get_mut("buildsByRoot")
        .and_then(serde_json::Value::as_object_mut)
    {
        for (id, &ceiling) in ceilings {
            if let Some(root_map) = by_root
                .get_mut(id)
                .and_then(serde_json::Value::as_object_mut)
            {
                for slot in root_map.values_mut() {
                    if slot.as_u64().is_some_and(|build| build > ceiling) {
                        *slot = serde_json::Value::from(ceiling);
                        changed = true;
                    }
                }
            }
        }
    }

    if !changed {
        return Ok(false);
    }
    let encoded = serde_json::to_vec_pretty(&serde_json::Value::Object(doc))
        .map_err(|err| format!("failed to serialize trust state: {err}"))?;
    write_atomic_file(&trust_dir.join(TRUST_FILE), &encoded)?;
    let _ = write_atomic_file(&trust_dir.join(TRUST_BACKUP_FILE), &encoded);
    Ok(true)
}

fn reconcile_shell_in(
    resources_dir: &Path,
    updates_dir: &Path,
    expected_app_id: &str,
    compiled_version: &str,
    wait_for_restarted_pid: bool,
) -> Result<ReconcileOutcome, String> {
    let updater_path = resources_dir.join("assets").join(nsh_updater::CONFIG_ASSET);
    let Some(config_bytes) = read_regular_file(&updater_path, 1024 * 1024)? else {
        return Ok(ReconcileOutcome::NotPackaged);
    };
    let config = nsh_updater::Config::parse(&config_bytes).map_err(|err| err.to_string())?;
    if config.id != expected_app_id {
        return Ok(ReconcileOutcome::Skipped);
    }
    let shipped_build = config.build.unwrap_or(1);
    let current_stamp = compute_shell_stamp(
        resources_dir,
        expected_app_id,
        compiled_version,
        &config.version,
        shipped_build,
        config_bytes.len() as u64,
    );

    let stamp_path = updates_dir.join(SHELL_STAMP_FILE);
    if let Ok(Some(raw_stamp)) = read_regular_file(&stamp_path, MAX_STAMP_BYTES)
        && let Ok(existing) = serde_json::from_slice::<ShellStamp>(&raw_stamp)
        && existing == current_stamp
    {
        return Ok(ReconcileOutcome::Unchanged);
    }

    if is_symlink(updates_dir) {
        return Err(format!(
            "{}: refusing symlink updates directory",
            updates_dir.display()
        ));
    }
    if !updates_dir.exists() {
        fs::create_dir_all(updates_dir)
            .map_err(|err| format!("{}: {err}", updates_dir.display()))?;
    }
    if !is_real_dir(updates_dir) {
        return Err(format!(
            "{}: updates path is not a real directory",
            updates_dir.display()
        ));
    }

    let Some(_lock) = try_acquire_updates_lock(updates_dir, wait_for_restarted_pid)? else {
        return Ok(ReconcileOutcome::LockedByOtherInstance);
    };

    clean_stale_app_packages(updates_dir);

    let bundled = verify_bundled_extensions(
        resources_dir,
        updates_dir,
        expected_app_id,
        config.extension_roots(),
    );
    let mut ceilings = BTreeMap::new();
    ceilings.insert(expected_app_id.to_owned(), shipped_build);
    for ext in &bundled {
        reconcile_official_extension(updates_dir, ext);
        ceilings.insert(ext.id.clone(), ext.build);
    }
    clamp_trust_store_floors(updates_dir, &ceilings)?;

    let encoded_stamp = serde_json::to_vec_pretty(&current_stamp)
        .map_err(|err| format!("failed to serialize shell stamp: {err}"))?;
    write_atomic_file(&stamp_path, &encoded_stamp)?;

    Ok(ReconcileOutcome::Reconciled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_package::{ApiVersion, App, Contents, Extension, SecretKey, build, certify, revoke};

    const TEST_APP_ID: &str = "dev.dangovr.dangofbt";
    const TEST_EXT_MANAGER: &str = "dev.dangovr.dangofbt.slimenrf";
    const TEST_EXT_DEVTOOLS: &str = "dev.dangovr.dangofbt.slimenrf.devtools";
    const TEST_EXT_THIRDPARTY: &str = "com.thirdparty.foo";

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "dangofbt-shell-reconcile-{label}-{}-{seq}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct SigningKeys {
        pkg_root: SecretKey,
        pkg_release: SecretKey,
        pkg_cert: nsh_package::Certificate,
        ext_root: SecretKey,
        ext_release: SecretKey,
        ext_cert: nsh_package::Certificate,
    }

    impl SigningKeys {
        fn new() -> Self {
            let pkg_root = SecretKey::generate().unwrap();
            let pkg_release = SecretKey::generate().unwrap();
            let pkg_cert = certify(
                &pkg_root,
                &pkg_release.public(),
                &[TEST_APP_ID.to_owned()],
                0,
                u64::MAX,
            );
            let ext_root = SecretKey::generate().unwrap();
            let ext_release = SecretKey::generate().unwrap();
            let ext_cert = certify(
                &ext_root,
                &ext_release.public(),
                &["*".to_owned()],
                0,
                u64::MAX,
            );
            Self {
                pkg_root,
                pkg_release,
                pkg_cert,
                ext_root,
                ext_release,
                ext_cert,
            }
        }

        fn app_package(&self, version: &str, build_num: u64) -> Vec<u8> {
            let contents = Contents::new(
                App {
                    id: TEST_APP_ID.to_owned(),
                    name: "DangoFBT".to_owned(),
                    version: version.to_owned(),
                    build: build_num,
                },
                format!("globalThis.appBuild = {build_num};"),
            );
            build(&contents, &self.pkg_release, &self.pkg_cert).unwrap()
        }

        fn extension_package(
            &self,
            id: &str,
            version: &str,
            build_num: u64,
            body: &str,
        ) -> Vec<u8> {
            let contents = Contents::new(
                App {
                    id: id.to_owned(),
                    name: id.to_owned(),
                    version: version.to_owned(),
                    build: build_num,
                },
                body.to_owned(),
            )
            .extension(Extension::new(TEST_APP_ID, ApiVersion::new(2, 0)))
            // Add compressible asset so format-2 package is compressed on disk.
            .asset("data.txt", b"compressible-extension-asset ".repeat(128));
            build(&contents, &self.ext_release, &self.ext_cert).unwrap()
        }
    }

    fn write_shell_resources(
        resources_dir: &Path,
        keys: &SigningKeys,
        version: &str,
        build_num: u64,
        bundle_bytes: &[u8],
    ) {
        let assets = resources_dir.join("assets");
        fs::create_dir_all(&assets).unwrap();
        let updater_json = serde_json::json!({
            "id": TEST_APP_ID,
            "name": "DangoFBT",
            "version": version,
            "build": build_num,
            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            "publicKey": keys.pkg_root.public().to_base64(),
            "packages": {
                "roots": [keys.pkg_root.public().to_base64()],
                "source": "runtime"
            },
            "extensions": {
                "api": "2.0",
                "source": "runtime",
                "roots": [keys.ext_root.public().to_base64()]
            }
        });
        fs::write(
            assets.join(nsh_updater::CONFIG_ASSET),
            serde_json::to_vec_pretty(&updater_json).unwrap(),
        )
        .unwrap();
        fs::write(resources_dir.join("bundle.nshc"), bundle_bytes).unwrap();
    }

    #[test]
    fn unpackaged_dev_directory_is_a_noop() {
        let dir = TempDir::new("dev");
        let resources = dir.0.join("nsh");
        let updates = dir.0.join("updates");
        fs::create_dir_all(&resources).unwrap();
        fs::create_dir_all(&updates).unwrap();
        fs::write(updates.join(CURRENT_PKG), b"keep-me").unwrap();

        let outcome =
            reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0", false).unwrap();
        assert_eq!(outcome, ReconcileOutcome::NotPackaged);
        assert!(updates.join(CURRENT_PKG).is_file());
        assert!(!updates.join(SHELL_STAMP_FILE).exists());
    }

    #[test]
    fn unchanged_shell_preserves_fast_ota_packages_across_restarts() {
        let dir = TempDir::new("fast-ota");
        let keys = SigningKeys::new();
        let resources = dir.0.join("nsh");
        let updates = dir.0.join("updates");
        write_shell_resources(&resources, &keys, "27.1.0", 28, b"shell-bundle-28");

        // Pre-existing stale Fast OTA artifacts from an older shell install are cleaned on first launch.
        fs::create_dir_all(updates.join(PACKAGES_DIR).join("old")).unwrap();
        fs::write(updates.join(PACKAGES_DIR).join("old/a.txt"), b"x").unwrap();
        fs::write(
            updates.join(CURRENT_PKG),
            keys.app_package("27.1.0-main.35", 35),
        )
        .unwrap();
        fs::write(updates.join(NEXT_PKG), b"stale-next").unwrap();
        fs::write(updates.join("trying-123.nshpkg"), b"stale-trial").unwrap();
        fs::write(updates.join("next-abc.nshpkg.part"), b"stale-part").unwrap();
        fs::write(updates.join("patch-abc.nshpatch"), b"stale-patch").unwrap();

        let first = reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0", false).unwrap();
        assert_eq!(first, ReconcileOutcome::Reconciled);
        assert!(!updates.join(CURRENT_PKG).exists());
        assert!(!updates.join(NEXT_PKG).exists());
        assert!(!updates.join("trying-123.nshpkg").exists());
        assert!(!updates.join("next-abc.nshpkg.part").exists());
        assert!(!updates.join("patch-abc.nshpatch").exists());
        assert!(!updates.join(PACKAGES_DIR).exists());
        assert!(updates.join(SHELL_STAMP_FILE).is_file());

        // Fast OTA downloads build 29 on the same unchanged shell and restarts.
        let ota_29 = keys.app_package("27.1.1", 29);
        fs::write(updates.join(CURRENT_PKG), &ota_29).unwrap();
        fs::write(updates.join(NEXT_PKG), keys.app_package("27.1.2", 30)).unwrap();

        let second =
            reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0", false).unwrap();
        assert_eq!(second, ReconcileOutcome::Unchanged);
        assert_eq!(fs::read(updates.join(CURRENT_PKG)).unwrap(), ota_29);
        assert!(updates.join(NEXT_PKG).is_file());
    }

    #[test]
    fn downward_channel_switch_cleans_ota_syncs_official_extensions_and_clamps_trust_floors() {
        let dir = TempDir::new("downgrade");
        let keys = SigningKeys::new();
        let resources = dir.0.join("nsh");
        let updates = dir.0.join("updates");

        // Start on Main build 35 with Fast OTA, active SlimeNRF Manager, disabled third-party,
        // uninstalled DevTools, and a signed revocation list in TrustStore.
        let app_35 = keys.app_package("27.1.0-main.35", 35);
        let mgr_35 = keys.extension_package(TEST_EXT_MANAGER, "27.1.0-main.35", 35, "mgr35");
        let tp_99 = keys.extension_package(TEST_EXT_THIRDPARTY, "9.9.0", 99, "tp99");
        let revoked_release = SecretKey::generate().unwrap();
        let revoked_cert = certify(
            &keys.pkg_root,
            &revoked_release.public(),
            &[TEST_APP_ID.to_owned()],
            0,
            u64::MAX,
        );
        let revoked_list = revoke(&keys.pkg_root, 7, &[revoked_release.public().id()], &[]);

        let mut trust = TrustStore::open(updates.join(TRUST_DIR)).unwrap();
        trust.add_root(keys.pkg_root.public());
        trust.add_root(keys.ext_root.public());
        trust.update_revocations(revoked_list).unwrap();
        let v_app_35 = trust.verify(&app_35, "").unwrap();
        trust.accept(&v_app_35).unwrap();
        let v_mgr_35 = trust.verify(&mgr_35, "").unwrap();
        trust.accept(&v_mgr_35).unwrap();
        let v_tp_99 = trust.verify(&tp_99, "").unwrap();
        trust.accept(&v_tp_99).unwrap();

        fs::write(updates.join(CURRENT_PKG), &app_35).unwrap();
        let mgr_dir = updates.join(EXTENSIONS_DIR).join(TEST_EXT_MANAGER);
        fs::create_dir_all(mgr_dir.join("assets").join("old")).unwrap();
        fs::write(
            mgr_dir.join(CURRENT_PKG),
            nsh_package::decompress(&mgr_35).unwrap(),
        )
        .unwrap();
        fs::write(mgr_dir.join(NEXT_PKG), b"stale-ext-next").unwrap();
        let tp_dir = updates.join(EXTENSIONS_DIR).join(TEST_EXT_THIRDPARTY);
        fs::create_dir_all(&tp_dir).unwrap();
        fs::write(tp_dir.join(CURRENT_PKG), &tp_99).unwrap();

        // User had disabled SlimeNRF Manager backup too (simulate another official disabled backup).
        let disabled_dir = updates.join(DISABLED_DIR);
        fs::create_dir_all(&disabled_dir).unwrap();
        let dev_35 = keys.extension_package(TEST_EXT_DEVTOOLS, "27.1.0-main.35", 35, "dev35");
        fs::write(
            disabled_dir.join(format!("{TEST_EXT_DEVTOOLS}.nshpkg")),
            &dev_35,
        )
        .unwrap();

        // Switch shell to Stable build 28 bundling build 28 official extensions.
        write_shell_resources(&resources, &keys, "27.1.0", 28, b"stable-bundle-28");
        let bundled_dir = resources.join("assets").join(BUNDLED_DIR);
        fs::create_dir_all(&bundled_dir).unwrap();
        let mgr_28 = keys.extension_package(TEST_EXT_MANAGER, "27.1.0", 28, "mgr28-stable");
        let dev_28 = keys.extension_package(TEST_EXT_DEVTOOLS, "27.1.0", 28, "dev28-stable");
        fs::write(
            bundled_dir.join(format!("{TEST_EXT_MANAGER}.nshpkg")),
            &mgr_28,
        )
        .unwrap();
        fs::write(
            bundled_dir.join(format!("{TEST_EXT_DEVTOOLS}.nshpkg")),
            &dev_28,
        )
        .unwrap();

        let outcome =
            reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0", false).unwrap();
        assert_eq!(outcome, ReconcileOutcome::Reconciled);

        // Stale Main Fast OTA app package is gone.
        assert!(!updates.join(CURRENT_PKG).exists());

        // Installed SlimeNRF Manager was downgraded to Stable build 28 raw encoding;
        // stale next.nshpkg and old extracted assets were removed.
        let installed_mgr = fs::read(mgr_dir.join(CURRENT_PKG)).unwrap();
        assert_eq!(package_header_build(&installed_mgr), Some(28));
        assert_eq!(
            nsh_package::identity(&installed_mgr).unwrap(),
            nsh_package::identity(&mgr_28).unwrap()
        );
        assert!(!mgr_dir.join(NEXT_PKG).exists());
        assert!(!mgr_dir.join("assets").exists());

        // Disabled DevTools stayed disabled (not created under updates/extensions/) and its
        // backup was updated to Stable build 28 so re-enabling works cleanly.
        assert!(
            !updates
                .join(EXTENSIONS_DIR)
                .join(TEST_EXT_DEVTOOLS)
                .exists()
        );
        let disabled_dev =
            fs::read(disabled_dir.join(format!("{TEST_EXT_DEVTOOLS}.nshpkg"))).unwrap();
        assert_eq!(package_header_build(&disabled_dev), Some(28));

        // Third-party extension and its trust floor were untouched.
        assert_eq!(fs::read(tp_dir.join(CURRENT_PKG)).unwrap(), tp_99);

        // TrustStore floors were clamped to 28 for app and bundled official extensions,
        // while preserving revocations and third-party floor 99.
        let mut reloaded = TrustStore::open(updates.join(TRUST_DIR)).unwrap();
        reloaded.add_root(keys.pkg_root.public());
        reloaded.add_root(keys.ext_root.public());
        assert_eq!(reloaded.accepted_build(TEST_APP_ID), Some(28));
        assert_eq!(reloaded.accepted_build(TEST_EXT_MANAGER), Some(28));
        assert_eq!(reloaded.accepted_build(TEST_EXT_THIRDPARTY), Some(99));

        // Future Stable Fast OTA build 29 and Stable extension build 28 verify cleanly!
        let app_29 = keys.app_package("27.1.1", 29);
        assert!(reloaded.verify(&app_29, "").is_ok());
        assert!(reloaded.verify(&mgr_28, "").is_ok());

        // Build 27 rollback is still rejected, and revoked release key is still rejected!
        let app_27 = keys.app_package("27.0.9", 27);
        assert!(matches!(
            reloaded.verify(&app_27, ""),
            Err(nsh_package::Error::Rollback {
                build: 27,
                accepted: 28,
                ..
            })
        ));
        let revoked_pkg = build(
            &Contents::new(
                App {
                    id: TEST_APP_ID.to_owned(),
                    name: "DangoFBT".to_owned(),
                    version: "27.1.2".to_owned(),
                    build: 30,
                },
                "revoked",
            ),
            &revoked_release,
            &revoked_cert,
        )
        .unwrap();
        assert!(matches!(
            reloaded.verify(&revoked_pkg, ""),
            Err(nsh_package::Error::Revoked(_))
        ));
    }

    #[test]
    fn same_build_shell_rebuild_refreshes_changed_official_bundled_extension() {
        let dir = TempDir::new("same-build");
        let keys = SigningKeys::new();
        let resources = dir.0.join("nsh");
        let updates = dir.0.join("updates");

        // Initial build 26 shell + extension v1.
        write_shell_resources(&resources, &keys, "27.1.0-beta.10", 26, b"bundle-v1");
        let bundled_dir = resources.join("assets").join(BUNDLED_DIR);
        fs::create_dir_all(&bundled_dir).unwrap();
        let mgr_v1 = keys.extension_package(TEST_EXT_MANAGER, "27.1.0-beta.10", 26, "v1-code");
        fs::write(
            bundled_dir.join(format!("{TEST_EXT_MANAGER}.nshpkg")),
            &mgr_v1,
        )
        .unwrap();
        let mgr_dir = updates.join(EXTENSIONS_DIR).join(TEST_EXT_MANAGER);
        fs::create_dir_all(&mgr_dir).unwrap();
        fs::write(
            mgr_dir.join(CURRENT_PKG),
            nsh_package::decompress(&mgr_v1).unwrap(),
        )
        .unwrap();

        assert_eq!(
            reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0-beta.10", false).unwrap(),
            ReconcileOutcome::Reconciled
        );

        // Rebuild local installer with same build 26 but updated bundle.nshc and updated extension code.
        write_shell_resources(
            &resources,
            &keys,
            "27.1.0-beta.10",
            26,
            b"bundle-v2-longer-content",
        );
        let mgr_v2 = keys.extension_package(TEST_EXT_MANAGER, "27.1.0-beta.10", 26, "v2-updated");
        fs::write(
            bundled_dir.join(format!("{TEST_EXT_MANAGER}.nshpkg")),
            &mgr_v2,
        )
        .unwrap();

        assert_eq!(
            reconcile_shell_in(&resources, &updates, TEST_APP_ID, "27.1.0-beta.10", false).unwrap(),
            ReconcileOutcome::Reconciled
        );
        let installed = fs::read(mgr_dir.join(CURRENT_PKG)).unwrap();
        assert_eq!(
            nsh_package::identity(&installed).unwrap(),
            nsh_package::identity(&mgr_v2).unwrap()
        );
    }
}
