use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const DRIVER_NAME: &str = "dangofbt";
const LEGACY_DRIVER_NAME: &str = "slimevr_rust";
const DASHBOARD_DIR_NAME: &str = "dangofbt-dashboard";
const MANIFEST: &str = "driver.vrdrivermanifest";
const OWNER_FILE: &str = ".dangofbt-flatpak";
const LEGACY_OWNER_FILE: &str = ".slimevr-rust-flatpak";
const OWNER: &[u8] = b"dev.dangovr.DangoFBT\n";
const LEGACY_OWNER: &[u8] = b"io.slimevr_rust.SlimeVR\n";
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// Exact files deployed by the Flatpak wrapper (`scripts/package.sh`) into `dangofbt-dashboard/`.
const MANAGED_DASHBOARD_FILES: &[&str] = &[
    "dashboard.vrmanifest",
    "dango-dashboard.png",
    "DangoFBT",
    "input/actions.json",
    "input/generic.json",
    "input/knuckles.json",
    "input/oculus_touch.json",
    "input/vive_controller.json",
];

const MANAGED_DASHBOARD_DIRS: &[&str] = &["input"];

/// Exact driver files deployed by DangoFBT into `<openvr_dir>/dangofbt/`.
const MANAGED_DRIVER_FILES: &[&str] = &[
    MANIFEST,
    "bin/linux64/driver_dangofbt.so",
    "resources/driver.vrresources",
    "resources/icons/glove.svg",
    "resources/icons/tracker_status_error.png",
    "resources/icons/tracker_status_error_2x.png",
    "resources/icons/tracker_status_off.png",
    "resources/icons/tracker_status_off_2x.png",
    "resources/icons/tracker_status_ready.png",
    "resources/icons/tracker_status_ready_2x.png",
    "resources/icons/tracker_status_ready_alert.png",
    "resources/icons/tracker_status_ready_alert_2x.png",
    "resources/icons/tracker_status_ready_low.png",
    "resources/icons/tracker_status_ready_low_2x.png",
    "resources/icons/tracker_status_standby.png",
    "resources/icons/tracker_status_standby_2x.png",
    "resources/icons/tracker_status_standby_alert.png",
    "resources/icons/tracker_status_standby_alert_2x.png",
    "resources/input/dangofbt_hand_profile.json",
    "resources/input/dangofbt_tracker_profile.json",
    "resources/input/vrchat_bindings_dangofbt_hand.json",
    "resources/input/tracker/dangofbt_tracker_chest_profile.json",
    "resources/input/tracker/dangofbt_tracker_handed_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_ankle_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_elbow_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_foot_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_knee_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_shoulder_profile.json",
    "resources/input/tracker/dangofbt_tracker_left_wrist_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_ankle_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_elbow_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_foot_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_knee_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_shoulder_profile.json",
    "resources/input/tracker/dangofbt_tracker_right_wrist_profile.json",
    "resources/input/tracker/dangofbt_tracker_waist_profile.json",
    "resources/localization/localization.json",
    "resources/rendermodels/hid_tracker/hid_tracker.mtl",
    "resources/rendermodels/hid_tracker/hid_tracker.obj",
    "resources/rendermodels/hid_tracker/hid_tracker.png",
    "resources/rendermodels/virtual_tracker/virtual_tracker.mtl",
    "resources/rendermodels/virtual_tracker/virtual_tracker.obj",
    "resources/rendermodels/virtual_tracker/virtual_tracker.png",
    "resources/rendermodels/wifi_tracker/wifi_tracker.mtl",
    "resources/rendermodels/wifi_tracker/wifi_tracker.obj",
    "resources/rendermodels/wifi_tracker/wifi_tracker.png",
    "resources/settings/default.vrsettings",
    "resources/settings/settingsschema.vrsettings",
];

/// Exact legacy driver files deployed into `<openvr_dir>/slimevr_rust/`.
const MANAGED_LEGACY_DRIVER_FILES: &[&str] = &[
    MANIFEST,
    "bin/linux64/driver_slimevr_rust.so",
    "resources/driver.vrresources",
    "resources/icons/glove.svg",
    "resources/icons/tracker_status_error.png",
    "resources/icons/tracker_status_error_2x.png",
    "resources/icons/tracker_status_off.png",
    "resources/icons/tracker_status_off_2x.png",
    "resources/icons/tracker_status_ready.png",
    "resources/icons/tracker_status_ready_2x.png",
    "resources/icons/tracker_status_ready_alert.png",
    "resources/icons/tracker_status_ready_alert_2x.png",
    "resources/icons/tracker_status_ready_low.png",
    "resources/icons/tracker_status_ready_low_2x.png",
    "resources/icons/tracker_status_standby.png",
    "resources/icons/tracker_status_standby_2x.png",
    "resources/icons/tracker_status_standby_alert.png",
    "resources/icons/tracker_status_standby_alert_2x.png",
    "resources/input/slimevr_rust_hand_profile.json",
    "resources/input/slimevr_rust_tracker_profile.json",
    "resources/input/vrchat_bindings_slimevr_rust_hand.json",
    "resources/input/tracker/slimevr_rust_tracker_chest_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_handed_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_ankle_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_elbow_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_foot_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_knee_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_shoulder_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_left_wrist_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_ankle_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_elbow_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_foot_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_knee_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_shoulder_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_right_wrist_profile.json",
    "resources/input/tracker/slimevr_rust_tracker_waist_profile.json",
    "resources/localization/localization.json",
    "resources/rendermodels/hid_tracker/hid_tracker.mtl",
    "resources/rendermodels/hid_tracker/hid_tracker.obj",
    "resources/rendermodels/hid_tracker/hid_tracker.png",
    "resources/rendermodels/virtual_tracker/virtual_tracker.mtl",
    "resources/rendermodels/virtual_tracker/virtual_tracker.obj",
    "resources/rendermodels/virtual_tracker/virtual_tracker.png",
    "resources/rendermodels/wifi_tracker/wifi_tracker.mtl",
    "resources/rendermodels/wifi_tracker/wifi_tracker.obj",
    "resources/rendermodels/wifi_tracker/wifi_tracker.png",
    "resources/settings/default.vrsettings",
    "resources/settings/settingsschema.vrsettings",
];

/// Returns true if a needed repair was deferred before the first write.
pub(super) fn reconcile(
    registry: &Path,
    source: &Path,
    register: bool,
    defer: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let raw = fs::read(registry).map_err(|err| format!("read {}: {err}", registry.display()))?;
    let mut paths: Value = serde_json::from_slice(&raw)
        .map_err(|err| format!("invalid OpenVR paths {}: {err}", registry.display()))?;
    let invalid = || format!("invalid OpenVR paths {}", registry.display());
    let object = paths.as_object_mut().ok_or_else(invalid)?;
    let runtime = object
        .get("runtime")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?;
    if runtime.is_empty()
        || !runtime
            .iter()
            .all(|value| value.as_str().is_some_and(|path| !path.trim().is_empty()))
    {
        return Err(format!(
            "{}: runtime must contain nonempty strings",
            invalid()
        ));
    }
    if !matches!(object.get("external_drivers"), None | Some(Value::Null))
        && !object
            .get("external_drivers")
            .and_then(Value::as_array)
            .is_some_and(|drivers| drivers.iter().all(Value::is_string))
    {
        return Err(format!(
            "{}: external_drivers must be null or a list of strings",
            invalid()
        ));
    }
    let directory = registry
        .parent()
        .ok_or_else(|| format!("no parent for {}", registry.display()))?;
    let destination = directory.join(DRIVER_NAME);
    let legacy_destination = directory.join(LEGACY_DRIVER_NAME);
    let destination_text = destination
        .to_str()
        .ok_or_else(|| format!("driver path is not UTF-8: {}", destination.display()))?;

    if register && synchronize(source, &destination, defer)? {
        return Ok(true);
    }

    let mut changed = false;
    if let Some(Value::Array(drivers)) = object.get_mut("external_drivers") {
        let mut retained = false;
        drivers.retain(|value| {
            let Some(path) = value.as_str() else {
                return true;
            };
            if !is_managed(path, &destination, &legacy_destination) {
                return true;
            }
            if register && Path::new(path) == destination && !retained {
                retained = true;
                return true;
            }
            changed = true;
            false
        });
        if register && !retained {
            drivers.push(Value::String(destination_text.to_owned()));
            changed = true;
        }
    } else if register {
        object.insert(
            "external_drivers".into(),
            Value::Array(vec![Value::String(destination_text.to_owned())]),
        );
        changed = true;
    }
    if changed {
        if defer() {
            return Ok(true);
        }
        let json = serde_json::to_vec_pretty(&paths)
            .map_err(|err| format!("serialize {}: {err}", registry.display()))?;
        let permissions = fs::metadata(registry)
            .map_err(|err| format!("inspect {}: {err}", registry.display()))?
            .permissions();
        atomic_replace(registry, permissions, |file| {
            file.write_all(&json)
                .map_err(|err| format!("write {}: {err}", registry.display()))
        })?;
    }
    if register {
        cleanup_legacy_flatpak_driver_dir(&legacy_destination, defer);
    }
    Ok(false)
}

fn cleanup_legacy_flatpak_driver_dir(legacy_destination: &Path, defer: &dyn Fn() -> bool) {
    let Ok(meta) = fs::symlink_metadata(legacy_destination) else {
        return;
    };
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return;
    }
    let legacy_owner_path = legacy_destination.join(LEGACY_OWNER_FILE);
    if matches!(
        read_regular_optional(&legacy_owner_path),
        Ok(Some(bytes)) if bytes == LEGACY_OWNER
    ) && !defer()
    {
        let _ = cleanup_owned_driver_dir(
            legacy_destination,
            LEGACY_DRIVER_NAME,
            LEGACY_OWNER_FILE,
            LEGACY_OWNER,
            MANAGED_LEGACY_DRIVER_FILES,
            None,
            false,
        );
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct CleanupReport {
    pub(super) removed_dashboard: bool,
    pub(super) removed_driver_dir: bool,
    pub(super) skipped_dashboard_running: bool,
    pub(super) skipped_driver_running: bool,
    pub(super) incomplete_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ManagedDirState {
    AbsentOrSkipped,
    DeferredRunning,
    Removed,
    Incomplete,
}

fn read_regular_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => Ok(None),
        Ok(_) => read_optional(path),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("inspect {}: {err}", path.display())),
    }
}

fn collect_relative_tree(
    source_root: &Path,
    rel_prefix: &Path,
    files: &mut BTreeSet<PathBuf>,
    dirs: &mut BTreeSet<PathBuf>,
) {
    let current = source_root.join(rel_prefix);
    let Ok(meta) = fs::symlink_metadata(&current) else {
        return;
    };
    if meta.file_type().is_symlink() {
        return;
    }
    if meta.is_file() {
        files.insert(rel_prefix.to_path_buf());
        return;
    }
    if !meta.is_dir() {
        return;
    }
    if !rel_prefix.as_os_str().is_empty() {
        dirs.insert(rel_prefix.to_path_buf());
    }
    let Ok(entries) = fs::read_dir(&current) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let child_rel = rel_prefix.join(entry.file_name());
        if file_type.is_dir() {
            collect_relative_tree(source_root, &child_rel, files, dirs);
        } else if file_type.is_file() {
            files.insert(child_rel);
        }
    }
}

fn collect_managed_driver_paths(
    static_files: &[&str],
    driver_source: Option<&Path>,
) -> (BTreeSet<PathBuf>, BTreeSet<PathBuf>) {
    let mut files = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    for rel in static_files {
        files.insert(PathBuf::from(rel));
    }
    if let Some(source) = driver_source
        && fs::symlink_metadata(source)
            .ok()
            .is_some_and(|meta| !meta.file_type().is_symlink() && meta.is_dir())
    {
        for entry in [MANIFEST, "bin", "resources"] {
            collect_relative_tree(source, Path::new(entry), &mut files, &mut dirs);
        }
    }
    (files, dirs)
}

fn collect_managed_dashboard_paths(
    driver_source: Option<&Path>,
) -> (BTreeSet<PathBuf>, BTreeSet<PathBuf>) {
    let mut files: BTreeSet<PathBuf> = MANAGED_DASHBOARD_FILES.iter().map(PathBuf::from).collect();
    let mut dirs: BTreeSet<PathBuf> = MANAGED_DASHBOARD_DIRS.iter().map(PathBuf::from).collect();
    if let Some(bin_dir) = driver_source
        .and_then(Path::parent)
        .and_then(Path::parent)
        .filter(|dir| {
            fs::symlink_metadata(dir.join("dashboard.vrmanifest"))
                .ok()
                .is_some_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
        })
    {
        collect_relative_tree(bin_dir, Path::new("input"), &mut files, &mut dirs);
    }
    (files, dirs)
}

/// Resolves `root/rel` without traversing any symlinked directory component, returning `Some`
/// only when the final path is an existing regular non-symlink file.
fn resolve_regular_managed_file(root: &Path, rel: &Path) -> Result<Option<PathBuf>, String> {
    let mut current = root.to_path_buf();
    let mut components = rel.components().peekable();
    while let Some(component) = components.next() {
        current.push(component.as_os_str());
        let is_last = components.peek().is_none();
        let meta = match fs::symlink_metadata(&current) {
            Ok(meta) => meta,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("inspect {}: {err}", current.display())),
        };
        if meta.file_type().is_symlink() {
            return Ok(None);
        }
        if is_last {
            return Ok(meta.is_file().then_some(current));
        }
        if !meta.is_dir() {
            return Ok(None);
        }
    }
    Ok(None)
}

/// Resolves `root/rel` without traversing any symlinked component, returning `Some` only when
/// every component including the target is a real non-symlink directory.
fn resolve_managed_dir(root: &Path, rel: &Path) -> Result<Option<PathBuf>, String> {
    let mut current = root.to_path_buf();
    for component in rel.components() {
        current.push(component.as_os_str());
        let meta = match fs::symlink_metadata(&current) {
            Ok(meta) => meta,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("inspect {}: {err}", current.display())),
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Ok(None);
        }
    }
    Ok(Some(current))
}

fn dir_is_empty(dir: &Path) -> Result<bool, String> {
    let mut entries = fs::read_dir(dir).map_err(|err| format!("read {}: {err}", dir.display()))?;
    match entries.next() {
        None => Ok(true),
        Some(Ok(_)) => Ok(false),
        Some(Err(err)) => Err(format!("read {}: {err}", dir.display())),
    }
}

fn dir_has_entries_other_than(dir: &Path, ignored_name: Option<&str>) -> Result<bool, String> {
    let entries = fs::read_dir(dir).map_err(|err| format!("read {}: {err}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("read {}: {err}", dir.display()))?;
        if let Some(ignored) = ignored_name
            && entry.file_name() == ignored
        {
            continue;
        }
        return Ok(true);
    }
    Ok(false)
}

/// Removes ONLY known managed files inside `root`, prunes ONLY empty managed subdirectories, and
/// removes `trailing_marker` + `root` ONLY when no unexpected user files remain. If unexpected
/// files remain, `trailing_marker` is retained so future Flatpak driver registration can safely
/// re-adopt the directory without failing as unmanaged.
fn remove_managed_artifacts_in_dir(
    root: &Path,
    managed_files: &BTreeSet<PathBuf>,
    managed_dirs: &BTreeSet<PathBuf>,
    trailing_marker: Option<&str>,
) -> Result<ManagedDirState, String> {
    let mut prune_dirs = managed_dirs.clone();
    for rel in managed_files {
        let mut parent = rel.parent();
        while let Some(dir) = parent {
            if dir.as_os_str().is_empty() {
                break;
            }
            prune_dirs.insert(dir.to_path_buf());
            parent = dir.parent();
        }
        if let Some(target) = resolve_regular_managed_file(root, rel)? {
            fs::remove_file(&target)
                .map_err(|err| format!("remove {}: {err}", target.display()))?;
        }
    }

    let mut ordered_dirs: Vec<PathBuf> = prune_dirs.into_iter().collect();
    ordered_dirs.sort_by(|a, b| {
        b.components()
            .count()
            .cmp(&a.components().count())
            .then_with(|| a.cmp(b))
    });
    for rel_dir in ordered_dirs {
        if let Some(abs_dir) = resolve_managed_dir(root, &rel_dir)?
            && dir_is_empty(&abs_dir)?
        {
            fs::remove_dir(&abs_dir)
                .map_err(|err| format!("remove {}: {err}", abs_dir.display()))?;
        }
    }

    if dir_has_entries_other_than(root, trailing_marker)? {
        return Ok(ManagedDirState::Incomplete);
    }

    if let Some(marker) = trailing_marker
        && let Some(target) = resolve_regular_managed_file(root, Path::new(marker))?
    {
        fs::remove_file(&target).map_err(|err| format!("remove {}: {err}", target.display()))?;
    }

    if dir_is_empty(root)? {
        fs::remove_dir(root).map_err(|err| format!("remove {}: {err}", root.display()))?;
        Ok(ManagedDirState::Removed)
    } else {
        Ok(ManagedDirState::Incomplete)
    }
}

fn cleanup_owned_driver_dir(
    dir: &Path,
    expected_driver_name: &str,
    owner_file: &str,
    expected_owner: &[u8],
    static_files: &[&str],
    driver_source: Option<&Path>,
    steamvr_running: bool,
) -> Result<ManagedDirState, String> {
    let meta = match fs::symlink_metadata(dir) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(ManagedDirState::AbsentOrSkipped);
        }
        Err(err) => return Err(format!("inspect {}: {err}", dir.display())),
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Ok(ManagedDirState::AbsentOrSkipped);
    }
    let owner_matches =
        read_regular_optional(&dir.join(owner_file))?.as_deref() == Some(expected_owner);
    if !owner_matches {
        return Ok(ManagedDirState::AbsentOrSkipped);
    }
    if let Some(raw) = read_regular_optional(&dir.join(MANIFEST))?
        && let Ok(value) = serde_json::from_slice::<Value>(&raw)
        && let Some(name) = value.get("name").and_then(Value::as_str)
        && name != expected_driver_name
    {
        return Ok(ManagedDirState::AbsentOrSkipped);
    }
    if steamvr_running {
        return Ok(ManagedDirState::DeferredRunning);
    }
    let (managed_files, managed_dirs) = collect_managed_driver_paths(static_files, driver_source);
    remove_managed_artifacts_in_dir(dir, &managed_files, &managed_dirs, Some(owner_file))
}

fn cleanup_dashboard_dir(
    dashboard: &Path,
    driver_source: Option<&Path>,
    steamvr_running: bool,
) -> Result<ManagedDirState, String> {
    let meta = match fs::symlink_metadata(dashboard) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(ManagedDirState::AbsentOrSkipped);
        }
        Err(err) => return Err(format!("inspect {}: {err}", dashboard.display())),
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Ok(ManagedDirState::AbsentOrSkipped);
    }
    if steamvr_running {
        return Ok(ManagedDirState::DeferredRunning);
    }
    let (managed_files, managed_dirs) = collect_managed_dashboard_paths(driver_source);
    remove_managed_artifacts_in_dir(dashboard, &managed_files, &managed_dirs, None)
}

/// Safely removes only Flatpak-managed host bridge artifacts inside an OpenVR config dir:
/// - `<openvr_dir>/dangofbt-dashboard`: removes only deployed dashboard files and empty dirs,
///   deferred while SteamVR is running.
/// - `<openvr_dir>/dangofbt` (and legacy `slimevr_rust`): removes only deployed driver files,
///   owner marker, and empty dirs when owned by our Flatpak marker and SteamVR is not running.
///
/// Unexpected user files in either directory are preserved untouched and reported in `incomplete_dirs`.
pub(super) fn cleanup_host_artifacts_in_dir(
    openvr_dir: &Path,
    driver_source: Option<&Path>,
    steamvr_running: bool,
) -> Result<CleanupReport, String> {
    let mut report = CleanupReport::default();
    if !openvr_dir
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("openvr"))
    {
        return Ok(report);
    }
    let dir_meta = match fs::symlink_metadata(openvr_dir) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(report),
        Err(err) => return Err(format!("inspect {}: {err}", openvr_dir.display())),
    };
    if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
        return Ok(report);
    }

    let dashboard = openvr_dir.join(DASHBOARD_DIR_NAME);
    match cleanup_dashboard_dir(&dashboard, driver_source, steamvr_running)? {
        ManagedDirState::AbsentOrSkipped => {}
        ManagedDirState::DeferredRunning => report.skipped_dashboard_running = true,
        ManagedDirState::Removed => report.removed_dashboard = true,
        ManagedDirState::Incomplete => report.incomplete_dirs.push(dashboard),
    }

    let current_driver = openvr_dir.join(DRIVER_NAME);
    match cleanup_owned_driver_dir(
        &current_driver,
        DRIVER_NAME,
        OWNER_FILE,
        OWNER,
        MANAGED_DRIVER_FILES,
        driver_source,
        steamvr_running,
    )? {
        ManagedDirState::AbsentOrSkipped => {}
        ManagedDirState::DeferredRunning => report.skipped_driver_running = true,
        ManagedDirState::Removed => report.removed_driver_dir = true,
        ManagedDirState::Incomplete => report.incomplete_dirs.push(current_driver),
    }

    let legacy_driver = openvr_dir.join(LEGACY_DRIVER_NAME);
    match cleanup_owned_driver_dir(
        &legacy_driver,
        LEGACY_DRIVER_NAME,
        LEGACY_OWNER_FILE,
        LEGACY_OWNER,
        MANAGED_LEGACY_DRIVER_FILES,
        None,
        steamvr_running,
    )? {
        ManagedDirState::AbsentOrSkipped => {}
        ManagedDirState::DeferredRunning => report.skipped_driver_running = true,
        ManagedDirState::Removed => report.removed_driver_dir = true,
        ManagedDirState::Incomplete => report.incomplete_dirs.push(legacy_driver),
    }

    Ok(report)
}

fn is_managed(path: &str, destination: &Path, legacy_destination: &Path) -> bool {
    let path = Path::new(path);
    path == destination
        || path == legacy_destination
        || path == Path::new("/app/bin/drivers/dangofbt")
        || path == Path::new("/app/bin/drivers/slimevr_rust")
        || (path.is_absolute()
            && path.ends_with("files/bin/drivers/dangofbt")
            && path
                .components()
                .any(|component| component.as_os_str() == "dev.dangovr.DangoFBT"))
        || (path.is_absolute()
            && path.ends_with("files/bin/drivers/slimevr_rust")
            && path
                .components()
                .any(|component| component.as_os_str() == "io.slimevr_rust.SlimeVR"))
}

fn synchronize(
    source: &Path,
    destination: &Path,
    defer: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let manifest = source.join(MANIFEST);
    let raw = fs::read(&manifest).map_err(|err| format!("read {}: {err}", manifest.display()))?;
    let value: Value = serde_json::from_slice(&raw)
        .map_err(|err| format!("invalid driver manifest {}: {err}", manifest.display()))?;
    if value.get("name").and_then(Value::as_str) != Some(DRIVER_NAME) {
        return Err(format!(
            "refusing non-{DRIVER_NAME} driver manifest {}",
            manifest.display()
        ));
    }
    for name in ["bin", "resources"] {
        let path = source.join(name);
        if !fs::metadata(&path)
            .map_err(|err| format!("inspect {}: {err}", path.display()))?
            .is_dir()
        {
            return Err(format!("driver directory required: {}", path.display()));
        }
    }
    let library = source.join("bin/linux64/driver_dangofbt.so");
    if !fs::metadata(&library)
        .map_err(|err| format!("inspect {}: {err}", library.display()))?
        .is_file()
    {
        return Err(format!("driver library required: {}", library.display()));
    }
    validate_destination(destination)?;
    let owner_path = destination.join(OWNER_FILE);
    if read_optional(&owner_path)?.as_deref() != Some(OWNER) {
        if defer() {
            return Ok(true);
        }
        fs::create_dir_all(destination)
            .map_err(|err| format!("create {}: {err}", destination.display()))?;
        let permissions = fs::metadata(&manifest)
            .map_err(|err| format!("inspect {}: {err}", manifest.display()))?
            .permissions();
        atomic_replace(&owner_path, permissions, |file| {
            file.write_all(OWNER)
                .map_err(|err| format!("write {}: {err}", owner_path.display()))
        })?;
    }
    for name in [MANIFEST, "bin", "resources"] {
        if synchronize_tree(&source.join(name), &destination.join(name), defer)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn validate_destination(destination: &Path) -> Result<(), String> {
    match fs::metadata(destination) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return Err(format!(
                "driver directory required: {}",
                destination.display()
            ));
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(format!("inspect {}: {err}", destination.display())),
    }
    let manifest = destination.join(MANIFEST);
    let raw = read_optional(&manifest)?;
    if let Some(value) = raw
        .as_deref()
        .and_then(|raw| serde_json::from_slice::<Value>(raw).ok())
        && let Some(name) = value.get("name").and_then(Value::as_str)
    {
        if name == DRIVER_NAME {
            return Ok(());
        }
        return Err(format!(
            "refusing to replace driver {name} at {}",
            manifest.display()
        ));
    }
    // The marker permits repair after our manifest is lost or damaged.
    if read_optional(&destination.join(OWNER_FILE))?.as_deref() == Some(OWNER) {
        return Ok(());
    }
    if raw.is_none()
        && fs::read_dir(destination)
            .map_err(|err| format!("read {}: {err}", destination.display()))?
            .next()
            .is_none()
    {
        return Ok(());
    }
    Err(format!(
        "refusing to replace an unmanaged driver at {}",
        destination.display()
    ))
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(raw) => Ok(Some(raw)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("read {}: {err}", path.display())),
    }
}

fn synchronize_tree(
    source: &Path,
    destination: &Path,
    defer: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let metadata =
        fs::metadata(source).map_err(|err| format!("inspect {}: {err}", source.display()))?;
    if metadata.is_dir() {
        if !destination.is_dir() {
            if defer() {
                return Ok(true);
            }
            fs::create_dir_all(destination)
                .map_err(|err| format!("create {}: {err}", destination.display()))?;
        }
        for entry in
            fs::read_dir(source).map_err(|err| format!("read {}: {err}", source.display()))?
        {
            let entry = entry.map_err(|err| format!("read {}: {err}", source.display()))?;
            if synchronize_tree(&entry.path(), &destination.join(entry.file_name()), defer)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if !metadata.is_file() {
        return Err(format!("driver file required: {}", source.display()));
    }
    let mut input =
        File::open(source).map_err(|err| format!("read {}: {err}", source.display()))?;
    match File::open(destination) {
        Ok(mut current) => {
            let current_metadata = current
                .metadata()
                .map_err(|err| format!("inspect {}: {err}", destination.display()))?;
            if !current_metadata.is_file() {
                return Err(format!("driver file required: {}", destination.display()));
            }
            if current_metadata.len() == metadata.len()
                && files_equal(&mut input, &mut current).map_err(|err| {
                    format!(
                        "compare {} and {}: {err}",
                        source.display(),
                        destination.display()
                    )
                })?
            {
                return Ok(false);
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("read {}: {err}", destination.display())),
    }
    if defer() {
        return Ok(true);
    }
    input
        .rewind()
        .map_err(|err| format!("seek {}: {err}", source.display()))?;
    atomic_replace(destination, metadata.permissions(), |file| {
        io::copy(&mut input, file).map(|_| ()).map_err(|err| {
            format!(
                "copy {} to {}: {err}",
                source.display(),
                destination.display()
            )
        })
    })?;
    Ok(false)
}

fn files_equal(left: &mut File, right: &mut File) -> io::Result<bool> {
    let mut left_buffer = [0; 8192];
    let mut right_buffer = [0; 8192];
    loop {
        let count = left.read(&mut left_buffer)?;
        if count == 0 {
            return Ok(true);
        }
        right.read_exact(&mut right_buffer[..count])?;
        if left_buffer[..count] != right_buffer[..count] {
            return Ok(false);
        }
    }
}

fn atomic_replace(
    path: &Path,
    permissions: Permissions,
    write: impl FnOnce(&mut File) -> Result<(), String>,
) -> Result<(), String> {
    let temporary_path = path.with_file_name(format!(
        ".dangofbt-{}-{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary_path)
        .map_err(|err| {
            format!(
                "create {} for {}: {err}",
                temporary_path.display(),
                path.display()
            )
        })?;
    let temporary = TemporaryFile(temporary_path);
    write(&mut file)?;
    file.set_permissions(permissions)
        .map_err(|err| format!("set permissions for {}: {err}", path.display()))?;
    file.sync_all()
        .map_err(|err| format!("sync {}: {err}", path.display()))?;
    drop(file);
    // Renaming leaves SteamVR's loaded .so inode intact until it unloads the driver.
    fs::rename(&temporary.0, path).map_err(|err| {
        format!(
            "replace {} from {}: {err}",
            path.display(),
            temporary.0.display()
        )
    })
}

struct TemporaryFile(PathBuf);

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;

    static INSTALLATION_TEST_LOCK: Mutex<()> = Mutex::new(());

    struct Fixture {
        root: PathBuf,
        registry: PathBuf,
        source: PathBuf,
        destination: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "dangofbt-flatpak-registry-{}-{}",
                std::process::id(),
                NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&root).unwrap();
            let source = root.join("package/dangofbt");
            fs::create_dir_all(source.join("bin/linux64")).unwrap();
            fs::create_dir_all(source.join("resources/input")).unwrap();
            fs::create_dir_all(source.join("resources/icons")).unwrap();
            fs::write(
                source.join(MANIFEST),
                br#"{"name":"dangofbt","alwaysActivate":true}"#,
            )
            .unwrap();
            fs::write(
                source.join("bin/linux64/driver_dangofbt.so"),
                b"old driver image",
            )
            .unwrap();
            fs::write(
                source.join("resources/input/profile.json"),
                b"input profile",
            )
            .unwrap();
            fs::write(source.join("resources/icons/tracker.png"), b"tracker icon").unwrap();
            let directory = root.join("config/openvr");
            fs::create_dir_all(&directory).unwrap();
            let fixture = Self {
                registry: directory.join("openvrpaths.vrpath"),
                destination: directory.join(DRIVER_NAME),
                root,
                source,
            };
            fixture.write_registry(json!({
                "jsonid": "vrpathreg",
                "version": 1,
                "runtime": ["/home/test/Steam/steamapps/common/SteamVR"],
                "config": ["/home/test/Steam/config"],
                "external_drivers": ["/opt/slimevr", "/opt/another-driver"],
                "untouched": {"setting": true},
            }));
            fixture
        }

        fn write_registry(&self, value: Value) {
            fs::write(&self.registry, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
        }

        fn read_registry(&self) -> Value {
            serde_json::from_slice(&fs::read(&self.registry).unwrap()).unwrap()
        }

        fn register(&self) {
            reconcile(&self.registry, &self.source, true, &|| false).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn discovers_both_steam_installations_and_remembers_unregister() {
        use super::super::Installation;
        let _guard = INSTALLATION_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let fx = Fixture::new();
        let host = fx.root.join("config");
        let steam = fx
            .root
            .join(".var/app/com.valvesoftware.Steam/.config/openvr");
        fs::create_dir_all(&steam).unwrap();
        let other = steam.join("openvrpaths.vrpath");
        fs::write(&other, b"invalid").unwrap();
        let discover = || {
            let mut app = Installation::new(&host, &fx.root, &fx.root);
            app.source.clone_from(&fx.source);
            app
        };
        let app = discover();
        assert!(app.startup_with(|| false).is_err());
        let (paths, status) = app.inspect();
        assert_eq!(
            paths.bundled_registered_paths,
            std::slice::from_ref(&fx.destination)
        );
        assert_eq!(status["possibleConflict"], true);
        assert!(
            status["error"]
                .as_str()
                .unwrap()
                .contains(other.to_str().unwrap())
        );
        assert_eq!(fs::read(&other).unwrap(), b"invalid");
        fs::write(&other, br#"{"runtime":["/steam"]}"#).unwrap();
        assert!(discover().startup_with(|| true).unwrap());
        assert!(!steam.join(DRIVER_NAME).exists());
        assert_eq!(fs::read(&other).unwrap(), br#"{"runtime":["/steam"]}"#);
        assert!(!discover().startup_with(|| false).unwrap());
        assert_eq!(app.inspect().0.bundled_registered_paths.len(), 2);
        assert!(
            !discover()
                .startup_with(|| panic!("already current"))
                .unwrap()
        );

        let library = "bin/linux64/driver_dangofbt.so";
        fs::write(fx.source.join(library), b"new driver image").unwrap();
        assert!(discover().startup_with(|| true).unwrap());
        for dir in [&fx.destination, &steam.join(DRIVER_NAME)] {
            assert_eq!(fs::read(dir.join(library)).unwrap(), b"old driver image");
        }
        assert!(!discover().startup_with(|| false).unwrap());
        for dir in [&fx.destination, &steam.join(DRIVER_NAME)] {
            assert_eq!(fs::read(dir.join(library)).unwrap(), b"new driver image");
        }
        app.set_registered(false).unwrap();
        assert!(!discover().startup_with(|| panic!("opted out")).unwrap());
        let (paths, status) = app.inspect();
        assert!(paths.bundled_registered_paths.is_empty());
        assert_eq!(status["possibleConflict"], false);
        assert_eq!(
            paths.official_detected_paths,
            [PathBuf::from("/opt/slimevr")]
        );
        app.set_registered(true).unwrap();
        fs::remove_file(steam.join(DRIVER_NAME).join(MANIFEST)).unwrap();
        assert!(!discover().startup_with(|| false).unwrap());
        assert_eq!(app.inspect().0.bundled_registered_paths.len(), 2);
    }

    #[test]
    fn defers_registry_only_and_missing_file_repairs_while_running() {
        let fx = Fixture::new();
        let original = fs::read(&fx.registry).unwrap();
        fx.register();
        let defer = || reconcile(&fx.registry, &fx.source, true, &|| true).unwrap();

        fs::write(&fx.registry, &original).unwrap();
        assert!(defer());
        assert_eq!(fs::read(&fx.registry).unwrap(), original);
        fx.register();

        let owner = fx.destination.join(OWNER_FILE);
        fs::remove_file(&owner).unwrap();
        assert!(defer());
        assert!(!owner.exists());
        fx.register();

        let icons = fx.destination.join("resources/icons");
        fs::remove_dir_all(&icons).unwrap();
        assert!(defer());
        assert!(!icons.exists());
        fx.register();
        assert!(!defer());
    }

    #[test]
    fn registers_full_driver_beside_registry_and_preserves_other_settings() {
        let fixture = Fixture::new();
        let original = fixture.read_registry();
        fixture.register();
        let mut expected = original;
        expected["external_drivers"]
            .as_array_mut()
            .unwrap()
            .push(json!(fixture.destination));
        assert_eq!(fixture.read_registry(), expected);
        for name in [
            MANIFEST,
            "bin/linux64/driver_dangofbt.so",
            "resources/input/profile.json",
            "resources/icons/tracker.png",
        ] {
            assert_eq!(
                fs::read(fixture.destination.join(name)).unwrap(),
                fs::read(fixture.source.join(name)).unwrap(),
                "packaged file {name}",
            );
        }
        let registry_before = fs::read(&fixture.registry).unwrap();
        fixture.register();
        assert_eq!(fs::read(&fixture.registry).unwrap(), registry_before);
    }

    #[test]
    fn accepts_absent_or_null_external_drivers_without_changing_other_fields() {
        for absent in [false, true] {
            let fixture = Fixture::new();
            let mut value = fixture.read_registry();
            if absent {
                value.as_object_mut().unwrap().remove("external_drivers");
            } else {
                value["external_drivers"] = Value::Null;
            }
            fixture.write_registry(value.clone());
            reconcile(&fixture.registry, &fixture.source, false, &|| false).unwrap();
            assert_eq!(fixture.read_registry(), value);
            fixture.register();
            value["external_drivers"] = json!([fixture.destination]);
            assert_eq!(fixture.read_registry(), value);
        }
    }

    #[test]
    fn replaces_only_our_legacy_flatpak_registrations_and_removes_duplicates() {
        let fixture = Fixture::new();
        let preserved = json!([
            "/opt/slimevr",
            "/opt/manual/slimevr_rust",
            "/var/lib/flatpak/app/io.other.SlimeVR/x86_64/stable/id/files/bin/drivers/slimevr_rust",
            "/opt/io.slimevr_rust.SlimeVR/drivers/slimevr_rust",
        ]);
        let mut value = fixture.read_registry();
        let mut drivers = preserved.as_array().unwrap().clone();
        drivers.extend([
            json!(fixture.destination),
            json!(fixture.destination),
            json!("/app/bin/drivers/dangofbt"),
            json!("/app/bin/drivers/slimevr_rust"),
            json!("/var/lib/flatpak/app/dev.dangovr.DangoFBT/x86_64/stable/xyz/files/bin/drivers/dangofbt"),
            json!("/var/lib/flatpak/app/io.slimevr_rust.SlimeVR/x86_64/stable/abc/files/bin/drivers/slimevr_rust"),
            json!("/home/test/.local/share/flatpak/app/io.slimevr_rust.SlimeVR/x86_64/stable/def/files/bin/drivers/slimevr_rust"),
        ]);
        value["external_drivers"] = Value::Array(drivers);
        fixture.write_registry(value);
        fixture.register();
        let mut expected = preserved.as_array().unwrap().clone();
        expected.push(json!(fixture.destination));
        assert_eq!(fixture.read_registry()["external_drivers"], json!(expected));
        fixture.register();
        assert_eq!(fixture.read_registry()["external_drivers"], json!(expected));
    }

    #[test]
    fn unregisters_without_source_and_leaves_driver_data_and_other_registrations() {
        let fixture = Fixture::new();
        fixture.register();
        let mut value = fixture.read_registry();
        value["external_drivers"]
            .as_array_mut()
            .unwrap()
            .push(json!("/app/bin/drivers/slimevr_rust"));
        fixture.write_registry(value);
        fs::remove_dir_all(&fixture.source).unwrap();
        fs::write(fixture.destination.join("user-data"), b"keep me").unwrap();
        reconcile(&fixture.registry, &fixture.source, false, &|| false).unwrap();
        assert_eq!(
            fixture.read_registry()["external_drivers"],
            json!(["/opt/slimevr", "/opt/another-driver"]),
        );
        assert_eq!(
            fs::read(fixture.destination.join("user-data")).unwrap(),
            b"keep me"
        );
        assert_eq!(
            fs::read(fixture.destination.join("bin/linux64/driver_dangofbt.so")).unwrap(),
            b"old driver image",
        );
    }

    #[test]
    fn rejects_invalid_registries_without_touching_the_file_or_driver_directory() {
        let invalid = [
            "not json",
            "[]",
            "null",
            "{}",
            r#"{"runtime":[]}"#,
            r#"{"runtime":[""]}"#,
            r#"{"runtime":["  "]}"#,
            r#"{"runtime":"/steamvr"}"#,
            r#"{"runtime":["/steamvr",42]}"#,
            r#"{"runtime":["/steamvr"],"external_drivers":{}}"#,
            r#"{"runtime":["/steamvr"],"external_drivers":"/other"}"#,
            r#"{"runtime":["/steamvr"],"external_drivers":["/other",null]}"#,
        ];
        for raw in invalid {
            let fixture = Fixture::new();
            fs::write(&fixture.registry, raw).unwrap();
            for register in [true, false] {
                let error =
                    reconcile(&fixture.registry, &fixture.source, register, &|| false).unwrap_err();
                assert!(
                    error.contains(fixture.registry.to_str().unwrap()),
                    "{error}"
                );
                assert_eq!(
                    fs::read(&fixture.registry).unwrap(),
                    raw.as_bytes(),
                    "{raw}"
                );
                assert!(!fixture.destination.exists(), "{raw}");
            }
        }
    }

    #[test]
    fn refuses_foreign_or_unidentified_existing_driver_directories() {
        for manifest in [
            Some(br#"{"name":"slimevr"}"#.as_slice()),
            Some(b"broken"),
            None,
        ] {
            let fixture = Fixture::new();
            fs::create_dir(&fixture.destination).unwrap();
            fs::write(fixture.destination.join("user-data"), b"keep me").unwrap();
            if let Some(raw) = manifest {
                fs::write(fixture.destination.join(MANIFEST), raw).unwrap();
            }
            let original = fs::read(&fixture.registry).unwrap();
            let error = reconcile(&fixture.registry, &fixture.source, true, &|| false).unwrap_err();
            assert!(
                error.contains(fixture.destination.to_str().unwrap()),
                "{error}"
            );
            assert_eq!(fs::read(&fixture.registry).unwrap(), original);
            assert_eq!(
                fs::read(fixture.destination.join("user-data")).unwrap(),
                b"keep me"
            );
            assert!(!fixture.destination.join(OWNER_FILE).exists());
        }
    }

    #[test]
    fn adopts_existing_own_manifest_but_marker_does_not_authorize_a_foreign_driver() {
        let fixture = Fixture::new();
        fs::create_dir(&fixture.destination).unwrap();
        fs::copy(
            fixture.source.join(MANIFEST),
            fixture.destination.join(MANIFEST),
        )
        .unwrap();
        fs::write(fixture.destination.join("user-data"), b"keep me").unwrap();
        fixture.register();
        assert_eq!(
            fs::read(fixture.destination.join("user-data")).unwrap(),
            b"keep me"
        );
        fs::write(
            fixture.destination.join(MANIFEST),
            br#"{"name":"another_driver"}"#,
        )
        .unwrap();
        let error = reconcile(&fixture.registry, &fixture.source, true, &|| false).unwrap_err();
        assert!(error.contains("another_driver"), "{error}");
        assert_eq!(
            fs::read(fixture.destination.join(MANIFEST)).unwrap(),
            br#"{"name":"another_driver"}"#,
        );
    }

    #[test]
    fn validates_packaged_identity_and_library_before_registering() {
        for foreign in [true, false] {
            let fixture = Fixture::new();
            let path = if foreign {
                let path = fixture.source.join(MANIFEST);
                fs::write(&path, br#"{"name":"slimevr"}"#).unwrap();
                path
            } else {
                let path = fixture.source.join("bin/linux64/driver_dangofbt.so");
                fs::remove_file(&path).unwrap();
                path
            };
            let original = fs::read(&fixture.registry).unwrap();
            let error = reconcile(&fixture.registry, &fixture.source, true, &|| false).unwrap_err();
            assert!(error.contains(path.to_str().unwrap()), "{error}");
            assert_eq!(fs::read(&fixture.registry).unwrap(), original);
            assert!(!fixture.destination.exists());
        }
    }

    #[test]
    fn copy_errors_name_the_path_and_do_not_add_a_registration() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.destination.join("bin/linux64/driver_dangofbt.so")).unwrap();
        fs::copy(
            fixture.source.join(MANIFEST),
            fixture.destination.join(MANIFEST),
        )
        .unwrap();
        let original = fs::read(&fixture.registry).unwrap();
        let error = reconcile(&fixture.registry, &fixture.source, true, &|| false).unwrap_err();
        assert!(
            error.contains(
                fixture
                    .destination
                    .join("bin/linux64/driver_dangofbt.so")
                    .to_str()
                    .unwrap()
            ),
            "{error}",
        );
        assert_eq!(fs::read(&fixture.registry).unwrap(), original);
    }

    #[cfg(unix)]
    #[test]
    fn repairs_missing_and_changed_files_without_rewriting_unchanged_or_open_inodes() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        let fixture = Fixture::new();
        let library_name = "bin/linux64/driver_dangofbt.so";
        fs::set_permissions(
            fixture.source.join(library_name),
            Permissions::from_mode(0o755),
        )
        .unwrap();
        fixture.register();
        let library = fixture.destination.join(library_name);
        let unchanged = fixture.destination.join("resources/input/profile.json");
        let library_inode = fs::metadata(&library).unwrap().ino();
        let unchanged_inode = fs::metadata(&unchanged).unwrap().ino();
        let registry_inode = fs::metadata(&fixture.registry).unwrap().ino();
        fixture.register();
        assert_eq!(fs::metadata(&library).unwrap().ino(), library_inode);
        assert_eq!(
            fs::metadata(&fixture.registry).unwrap().ino(),
            registry_inode
        );
        let mut loaded_driver = File::open(&library).unwrap();
        fs::write(fixture.source.join(library_name), b"new driver image").unwrap();
        fs::remove_file(fixture.destination.join(MANIFEST)).unwrap();
        fs::remove_file(fixture.destination.join("resources/icons/tracker.png")).unwrap();
        fs::write(
            fixture.destination.join("resources/custom-file"),
            b"keep me",
        )
        .unwrap();
        fixture.register();
        let mut old = Vec::new();
        loaded_driver.read_to_end(&mut old).unwrap();
        assert_eq!(old, b"old driver image");
        assert_eq!(fs::read(&library).unwrap(), b"new driver image");
        assert_ne!(fs::metadata(&library).unwrap().ino(), library_inode);
        assert_eq!(
            fs::metadata(&library).unwrap().permissions().mode() & 0o777,
            0o755
        );
        assert_eq!(fs::metadata(&unchanged).unwrap().ino(), unchanged_inode);
        assert_eq!(
            fs::metadata(&fixture.registry).unwrap().ino(),
            registry_inode
        );
        assert_eq!(
            fs::read(fixture.destination.join(MANIFEST)).unwrap(),
            fs::read(fixture.source.join(MANIFEST)).unwrap(),
        );
        assert_eq!(
            fs::read(fixture.destination.join("resources/icons/tracker.png")).unwrap(),
            b"tracker icon",
        );
        assert_eq!(
            fs::read(fixture.destination.join("resources/custom-file")).unwrap(),
            b"keep me"
        );
        fs::write(fixture.destination.join(MANIFEST), b"damaged manifest").unwrap();
        fixture.register();
        assert_eq!(
            fs::read(fixture.destination.join(MANIFEST)).unwrap(),
            fs::read(fixture.source.join(MANIFEST)).unwrap(),
        );
    }

    #[test]
    fn migrates_legacy_flatpak_slimevr_rust_driver_and_respects_owner_marker() {
        // 1. Legacy Flatpak-owned `slimevr_rust` directory is unregistered and removed on register,
        //    while the SlimeVR driver at `/opt/slimevr` is left untouched.
        let fixture = Fixture::new();
        let legacy_dir = fixture.registry.parent().unwrap().join(LEGACY_DRIVER_NAME);
        fs::create_dir_all(&legacy_dir).unwrap();
        fs::write(legacy_dir.join(LEGACY_OWNER_FILE), LEGACY_OWNER).unwrap();
        fs::write(legacy_dir.join(MANIFEST), br#"{"name":"slimevr_rust"}"#).unwrap();
        let mut value = fixture.read_registry();
        value["external_drivers"]
            .as_array_mut()
            .unwrap()
            .push(json!(legacy_dir));
        fixture.write_registry(value);

        fixture.register();
        assert_eq!(
            fixture.read_registry()["external_drivers"],
            json!(["/opt/slimevr", "/opt/another-driver", fixture.destination]),
        );
        assert!(
            !legacy_dir.exists(),
            "Flatpak-owned legacy slimevr_rust dir should be removed after migration"
        );

        // 2. Unowned `slimevr_rust` directory without `.slimevr-rust-flatpak` must NOT be deleted.
        let unowned = Fixture::new();
        let unowned_legacy_dir = unowned.registry.parent().unwrap().join(LEGACY_DRIVER_NAME);
        fs::create_dir_all(&unowned_legacy_dir).unwrap();
        fs::write(unowned_legacy_dir.join("keep.txt"), b"manual").unwrap();
        let mut value = unowned.read_registry();
        value["external_drivers"]
            .as_array_mut()
            .unwrap()
            .push(json!(unowned_legacy_dir));
        unowned.write_registry(value);

        unowned.register();
        assert_eq!(
            unowned.read_registry()["external_drivers"],
            json!(["/opt/slimevr", "/opt/another-driver", unowned.destination]),
        );
        assert_eq!(
            fs::read(unowned_legacy_dir.join("keep.txt")).unwrap(),
            b"manual",
            "legacy slimevr_rust dir without owner marker must remain untouched on disk"
        );
    }

    #[test]
    fn cleanup_host_artifacts_defers_both_dashboard_and_driver_while_running_and_removes_when_stopped()
     {
        let fx = Fixture::new();
        fx.register();
        let openvr_dir = fx.registry.parent().unwrap();
        let dashboard = openvr_dir.join(DASHBOARD_DIR_NAME);
        let unrelated = openvr_dir.join("slimevr");
        fs::create_dir_all(dashboard.join("input")).unwrap();
        fs::write(dashboard.join("dashboard.vrmanifest"), b"{}").unwrap();
        fs::write(dashboard.join("dango-dashboard.png"), b"png").unwrap();
        fs::write(dashboard.join("DangoFBT"), b"#!/bin/sh\n").unwrap();
        fs::write(dashboard.join("input/actions.json"), b"{}").unwrap();
        fs::create_dir_all(&unrelated).unwrap();
        fs::write(unrelated.join("keep.txt"), b"official").unwrap();

        // While SteamVR is running, BOTH dashboard and owned driver dir are deferred untouched!
        let while_running =
            cleanup_host_artifacts_in_dir(openvr_dir, Some(&fx.source), true).unwrap();
        assert_eq!(
            while_running,
            CleanupReport {
                removed_dashboard: false,
                removed_driver_dir: false,
                skipped_dashboard_running: true,
                skipped_driver_running: true,
                incomplete_dirs: Vec::new(),
            }
        );
        assert!(dashboard.join("dashboard.vrmanifest").is_file());
        assert!(dashboard.join("input/actions.json").is_file());
        assert!(
            fx.destination
                .join("bin/linux64/driver_dangofbt.so")
                .is_file()
        );
        assert!(unrelated.join("keep.txt").is_file());

        // Once SteamVR is closed, both managed trees are removed cleanly.
        let while_stopped =
            cleanup_host_artifacts_in_dir(openvr_dir, Some(&fx.source), false).unwrap();
        assert_eq!(
            while_stopped,
            CleanupReport {
                removed_dashboard: true,
                removed_driver_dir: true,
                skipped_dashboard_running: false,
                skipped_driver_running: false,
                incomplete_dirs: Vec::new(),
            }
        );
        assert!(!dashboard.exists());
        assert!(!fx.destination.exists());
        assert_eq!(fs::read(unrelated.join("keep.txt")).unwrap(), b"official");
    }

    #[test]
    fn cleanup_host_artifacts_preserves_user_files_in_adopted_driver_and_dashboard_dirs() {
        use super::super::Installation;
        let _guard = INSTALLATION_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let fx = Fixture::new();
        let host = fx.root.join("config");
        let openvr_dir = fx.registry.parent().unwrap();

        // Pre-populate an adopted driver directory with user files both at root and under resources/.
        fs::create_dir_all(fx.destination.join("resources")).unwrap();
        fs::copy(fx.source.join(MANIFEST), fx.destination.join(MANIFEST)).unwrap();
        fs::write(fx.destination.join("user-notes.txt"), b"keep driver note").unwrap();
        fs::write(
            fx.destination.join("resources/custom-skin.png"),
            b"keep custom skin",
        )
        .unwrap();

        let mut app = Installation::new(&host, &fx.root, &fx.root);
        app.source.clone_from(&fx.source);
        app.set_registered(true).unwrap();

        // Populate dangofbt-dashboard/ with both deployed managed files and user files.
        let dashboard = openvr_dir.join(DASHBOARD_DIR_NAME);
        fs::create_dir_all(dashboard.join("input")).unwrap();
        fs::write(dashboard.join("dashboard.vrmanifest"), b"{}").unwrap();
        fs::write(dashboard.join("dango-dashboard.png"), b"png").unwrap();
        fs::write(dashboard.join("DangoFBT"), b"#!/bin/sh\n").unwrap();
        fs::write(dashboard.join("input/actions.json"), b"{}").unwrap();
        fs::write(dashboard.join("input/user-binding.json"), b"keep binding").unwrap();
        fs::write(dashboard.join("custom-notes.txt"), b"keep dashboard note").unwrap();

        let err = app.unregister_all_with(|| false).unwrap_err();
        assert!(
            err.contains(&dashboard.display().to_string())
                && err.contains(&fx.destination.display().to_string()),
            "expected incomplete cleanup error listing both dirs, got: {err}"
        );

        // OpenVR registry was still unregistered cleanly.
        assert!(app.inspect().0.bundled_registered_paths.is_empty());

        // All managed driver files & empty managed subdirs (bin/) were removed, while the
        // owner marker is retained so future re-registration can safely re-adopt the directory.
        assert!(!fx.destination.join(MANIFEST).exists());
        assert_eq!(fs::read(fx.destination.join(OWNER_FILE)).unwrap(), OWNER);
        assert!(!fx.destination.join("bin").exists());
        assert!(!fx.destination.join("resources/input").exists());
        assert!(!fx.destination.join("resources/icons").exists());
        // User files inside adopted driver dir were preserved byte-for-byte.
        assert_eq!(
            fs::read(fx.destination.join("user-notes.txt")).unwrap(),
            b"keep driver note"
        );
        assert_eq!(
            fs::read(fx.destination.join("resources/custom-skin.png")).unwrap(),
            b"keep custom skin"
        );

        // Re-registration succeeds immediately after incomplete cleanup and preserves user files.
        app.set_registered(true).unwrap();
        assert_eq!(
            app.inspect().0.bundled_registered_paths,
            std::slice::from_ref(&fx.destination)
        );
        assert!(fx.destination.join(MANIFEST).is_file());
        assert!(
            fx.destination
                .join("bin/linux64/driver_dangofbt.so")
                .is_file()
        );
        assert_eq!(
            fs::read(fx.destination.join("user-notes.txt")).unwrap(),
            b"keep driver note"
        );
        assert_eq!(
            fs::read(fx.destination.join("resources/custom-skin.png")).unwrap(),
            b"keep custom skin"
        );

        // All managed dashboard files were removed, while user files were preserved untouched.
        assert!(!dashboard.join("dashboard.vrmanifest").exists());
        assert!(!dashboard.join("dango-dashboard.png").exists());
        assert!(!dashboard.join("DangoFBT").exists());
        assert!(!dashboard.join("input/actions.json").exists());
        assert_eq!(
            fs::read(dashboard.join("input/user-binding.json")).unwrap(),
            b"keep binding"
        );
        assert_eq!(
            fs::read(dashboard.join("custom-notes.txt")).unwrap(),
            b"keep dashboard note"
        );
    }

    #[test]
    fn cleanup_host_artifacts_refuses_unowned_foreign_non_openvr_and_symlinks() {
        let fx = Fixture::new();
        let openvr_dir = fx.registry.parent().unwrap();

        // 1. Unowned `dangofbt/` without `.dangofbt-flatpak` must never be deleted.
        fs::create_dir_all(&fx.destination).unwrap();
        fs::write(fx.destination.join("manual.txt"), b"manual").unwrap();
        let report = cleanup_host_artifacts_in_dir(openvr_dir, Some(&fx.source), false).unwrap();
        assert_eq!(report, CleanupReport::default());
        assert_eq!(
            fs::read(fx.destination.join("manual.txt")).unwrap(),
            b"manual"
        );

        // 2. Owner marker paired with a foreign driver manifest must never be deleted.
        fs::write(fx.destination.join(OWNER_FILE), OWNER).unwrap();
        fs::write(
            fx.destination.join(MANIFEST),
            br#"{"name":"another_driver"}"#,
        )
        .unwrap();
        let report = cleanup_host_artifacts_in_dir(openvr_dir, Some(&fx.source), false).unwrap();
        assert_eq!(report, CleanupReport::default());
        assert!(fx.destination.join("manual.txt").is_file());

        // 3. Directories not named `openvr` are ignored.
        let non_openvr = fx.root.join("other");
        fs::create_dir_all(non_openvr.join(DASHBOARD_DIR_NAME)).unwrap();
        let report = cleanup_host_artifacts_in_dir(&non_openvr, Some(&fx.source), false).unwrap();
        assert_eq!(report, CleanupReport::default());
        assert!(non_openvr.join(DASHBOARD_DIR_NAME).is_dir());

        // 4. Symlinked dashboard or driver dirs are never removed or followed.
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let secret = fx.root.join("user-files");
            fs::create_dir_all(&secret).unwrap();
            fs::write(secret.join("data.txt"), b"keep").unwrap();
            symlink(&secret, openvr_dir.join(DASHBOARD_DIR_NAME)).unwrap();
            let report =
                cleanup_host_artifacts_in_dir(openvr_dir, Some(&fx.source), false).unwrap();
            assert!(!report.removed_dashboard);
            assert!(secret.join("data.txt").is_file());
        }
    }

    #[test]
    fn installation_unregister_all_unregisters_cleans_artifacts_and_defers_when_running() {
        use super::super::Installation;
        let _guard = INSTALLATION_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let fx = Fixture::new();
        let host = fx.root.join("config");
        let openvr_dir = fx.registry.parent().unwrap();
        let dashboard = openvr_dir.join(DASHBOARD_DIR_NAME);
        fs::create_dir_all(dashboard.join("input")).unwrap();
        fs::write(dashboard.join("dashboard.vrmanifest"), b"{}").unwrap();
        fs::write(dashboard.join("input/actions.json"), b"{}").unwrap();

        let mut app = Installation::new(&host, &fx.root, &fx.root);
        app.source.clone_from(&fx.source);
        app.set_registered(true).unwrap();
        assert!(fx.destination.is_dir());

        // While SteamVR is running, unregister_all reports an error and keeps BOTH driver & dashboard intact.
        let err = app.unregister_all_with(|| true).unwrap_err();
        assert!(err.contains("SteamVR"), "{err}");
        assert!(fx.destination.is_dir());
        assert!(dashboard.join("dashboard.vrmanifest").is_file());
        assert!(dashboard.join("input/actions.json").is_file());
        assert!(fx.root.join("steamvr-driver.disabled").is_file());

        // When SteamVR is stopped, unregister_all removes registry entry, dashboard, and driver dir.
        app.unregister_all_with(|| false).unwrap();
        assert!(app.inspect().0.bundled_registered_paths.is_empty());
        assert!(!dashboard.exists());
        assert!(!fx.destination.exists());
    }
}
