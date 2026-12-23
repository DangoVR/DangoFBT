use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const DRIVER_NAME: &str = "dangofbt";
const LEGACY_DRIVER_NAME: &str = "slimevr_rust";
const MANIFEST: &str = "driver.vrdrivermanifest";
const OWNER_FILE: &str = ".dangofbt-flatpak";
const LEGACY_OWNER_FILE: &str = ".slimevr-rust-flatpak";
const OWNER: &[u8] = b"dev.dangovr.DangoFBT\n";
const LEGACY_OWNER: &[u8] = b"io.slimevr_rust.SlimeVR\n";
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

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
        read_optional(&legacy_owner_path),
        Ok(Some(bytes)) if bytes == LEGACY_OWNER
    ) && !defer()
    {
        let _ = fs::remove_dir_all(legacy_destination);
    }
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
}
