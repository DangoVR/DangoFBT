//! Deterministic native ABI fingerprinting (`compute-abi-fingerprint`).
//!
//! Hashes every repository input that affects the compiled native shell binary
//! (Rust workspace & `ext/*` crates, Cargo/NSH lockfiles, Rust toolchain,
//! third-party C/C++ headers, Rust-embedded models/images/fonts/i18n catalogs,
//! Windows/Android native packaging resources, and the native-affecting subset
//! of `nsh.json`), while intentionally ignoring pure UI/TSX/JS files, docs,
//! non-embedded images, and `nsh.json` `version`/`build` bumps so Fast OTA
//! builds can prove shell ABI equivalence.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::Error;

/// Domain separation prefix written before all framed entries.
const ABI_DOMAIN: &[u8] = b"dangofbt-native-abi-v1\0";

/// Directory names skipped at any depth inside `crates/` and `ext/`.
const SKIP_DIRS_ANY_DEPTH: [&str; 5] = ["target", ".nsh", ".git", "node_modules", "dist"];

/// Direct child directory names inside a crate (`crates/<crate>/<dir>` or
/// `ext/<ext>/<dir>`) that do not affect the compiled native app binary.
const SKIP_CRATE_TOP_DIRS: [&str; 4] = ["tests", "benches", "examples", "ui"];

/// Lowercase file extensions excluded from native ABI inputs.
const SKIP_EXTENSIONS: [&str; 11] = [
    "md",
    "tsx",
    "ts",
    "mts",
    "cts",
    "jsx",
    "js",
    "mjs",
    "cjs",
    "ftl",
    "tsbuildinfo",
];

/// Options for [`compute_abi_fingerprint`].
#[derive(Debug, Clone)]
pub struct ComputeAbiFingerprintOptions {
    /// Repository root directory containing `Cargo.toml`, `nsh.json`, `crates/`, and `ext/`.
    pub repo_root: PathBuf,
}

/// Result produced by [`compute_abi_fingerprint`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbiFingerprintReport {
    /// Lowercase 64-character hex SHA-256 digest of all canonical native ABI inputs.
    pub native_abi_sha256: String,
    /// Number of canonical input entries hashed.
    pub file_count: usize,
}

enum AbiInput {
    CanonicalBytes(Vec<u8>),
    File(PathBuf),
}

/// Deterministically computes a length-framed SHA-256 fingerprint over all
/// native ABI inputs under `opts.repo_root`.
pub fn compute_abi_fingerprint(
    opts: &ComputeAbiFingerprintOptions,
) -> Result<AbiFingerprintReport, Error> {
    let root = &opts.repo_root;
    let mut inputs = BTreeMap::<String, AbiInput>::new();

    // Required root manifests.
    let cargo_toml = root.join("Cargo.toml");
    if !cargo_toml.is_file() {
        return Err(Error::Validation(format!(
            "missing required Cargo.toml at {}",
            cargo_toml.display()
        )));
    }
    inputs.insert("Cargo.toml".to_owned(), AbiInput::File(cargo_toml));

    let nsh_json_path = root.join("nsh.json");
    let canonical_nsh_json = canonicalize_nsh_json(&nsh_json_path)?;
    inputs.insert(
        "nsh.json".to_owned(),
        AbiInput::CanonicalBytes(canonical_nsh_json),
    );

    // Root lockfiles and toolchain pin (included when present; non-NotFound I/O errors fail).
    for optional_root in ["Cargo.lock", "rust-toolchain.toml", "nsh.lock"] {
        collect_optional_file(root, optional_root, &mut inputs)?;
    }

    // Native Rust/C/C++/shader/resource trees under crates/ and ext/.
    for tree_name in ["crates", "ext"] {
        let tree_root = root.join(tree_name);
        match fs::symlink_metadata(&tree_root) {
            Ok(meta) if meta.is_dir() => {
                collect_native_tree(root, &tree_root, 0, &mut inputs)?;
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(Error::io(&tree_root, err)),
        }
    }

    // External native build/packaging files compiled or linked into the native shell:
    // - assets/fonts/NotoSansSC-UI[wght].woff2 (ext/dangofbt-native/build.rs)
    // - packaging/windows/DangoFBT.manifest (scripts/windows-resources.ps1)
    // - packaging/windows/main.rs (Windows native GUI launcher shim)
    // - android/libs/dangofbt-android-glue.jar (scripts/package-android.ps1)
    for external_file in [
        "assets/fonts/NotoSansSC-UI[wght].woff2",
        "packaging/windows/DangoFBT.manifest",
        "packaging/windows/main.rs",
        "android/libs/dangofbt-android-glue.jar",
    ] {
        collect_optional_file(root, external_file, &mut inputs)?;
    }

    // External native trees compiled or embedded into the native shell:
    // - third_party/openvr/headers/** (crates/dangofbt-openvr-driver/build.rs)
    // - assets/models/** (crates/dangofbt-viewport/src/assets.rs)
    // - assets/images/user-height/** (crates/dangofbt-overlay/src/demonstration.rs)
    // - assets/icons/** (native icons embedded in Windows/macOS/Linux/Android/iOS packages)
    // - android/java/** (scripts/package-android.ps1)
    for external_tree in [
        "third_party/openvr/headers",
        "assets/models",
        "assets/images/user-height",
        "assets/icons",
        "android/java",
    ] {
        collect_optional_external_tree(root, external_tree, &mut inputs)?;
    }

    // Embedded i18n catalogs compiled directly into Rust by crates/dangofbt-native-core/build.rs.
    collect_embedded_i18n_catalogs(root, &mut inputs)?;

    let mut hasher = Sha256::new();
    hasher.update(ABI_DOMAIN);

    let mut scratch = Vec::new();
    for (rel_path, source) in &inputs {
        let path_bytes = rel_path.as_bytes();
        hasher.update((path_bytes.len() as u64).to_le_bytes());
        hasher.update(path_bytes);

        match source {
            AbiInput::CanonicalBytes(bytes) => {
                hasher.update((bytes.len() as u64).to_le_bytes());
                hasher.update(bytes);
            }
            AbiInput::File(path) => {
                scratch.clear();
                let mut file = File::open(path).map_err(|e| Error::io(path, e))?;
                file.read_to_end(&mut scratch)
                    .map_err(|e| Error::io(path, e))?;
                hasher.update((scratch.len() as u64).to_le_bytes());
                hasher.update(&scratch);
            }
        }
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }

    Ok(AbiFingerprintReport {
        native_abi_sha256: hex,
        file_count: inputs.len(),
    })
}

/// Extracts only native-affecting fields from `nsh.json` into deterministic
/// compact JSON so pure `version`/`build`/UI metadata changes never alter the
/// native ABI fingerprint.
fn canonicalize_nsh_json(path: &Path) -> Result<Vec<u8>, Error> {
    let raw = fs::read(path).map_err(|e| Error::io(path, e))?;
    let parsed: serde_json::Value =
        serde_json::from_slice(&raw).map_err(|e| Error::json(path, e))?;
    let obj = parsed.as_object().ok_or_else(|| {
        Error::Validation(format!(
            "{} must be a top-level JSON object",
            path.display()
        ))
    })?;

    // `serde_json::Map` is backed by `BTreeMap`, so keys at every nesting level
    // serialize in canonical sorted order.
    let mut canonical = serde_json::Map::new();
    for key in [
        "name",
        "id",
        "dependencies",
        "features",
        "minRuntime",
        "singleInstance",
        "window",
    ] {
        if let Some(val) = obj.get(key) {
            canonical.insert(key.to_owned(), val.clone());
        }
    }
    match obj.get("icon") {
        Some(serde_json::Value::Object(_)) => {
            insert_subfields(
                obj,
                "icon",
                &["ios", "android", "macos", "windows", "linux"],
                &mut canonical,
            );
        }
        Some(val) => {
            canonical.insert("icon".to_owned(), val.clone());
        }
        None => {}
    }
    insert_subfields(
        obj,
        "android",
        &[
            "targetSdk",
            "minSdk",
            "screenOrientation",
            "usesCleartextTraffic",
            "allowBackup",
            "extractNativeLibs",
            "libraries",
            "manifestPlaceholders",
            "permissions",
            "queries",
            "application",
            "launchScreen",
        ],
        &mut canonical,
    );
    insert_subfields(obj, "ios", &["entitlements", "infoPlist"], &mut canonical);
    insert_subfields(obj, "macos", &["infoPlist"], &mut canonical);

    serde_json::to_vec(&serde_json::Value::Object(canonical)).map_err(|e| Error::json(path, e))
}

fn insert_subfields(
    obj: &serde_json::Map<String, serde_json::Value>,
    section: &str,
    fields: &[&str],
    out: &mut serde_json::Map<String, serde_json::Value>,
) {
    let Some(sub) = obj.get(section).and_then(serde_json::Value::as_object) else {
        return;
    };
    for field in fields {
        if let Some(val) = sub.get(*field) {
            out.insert(format!("{section}.{field}"), val.clone());
        }
    }
}

fn collect_optional_file(
    repo_root: &Path,
    rel_posix: &str,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    let path = repo_root.join(rel_posix);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            out.insert(rel_posix.to_owned(), AbiInput::File(path));
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(Error::io(&path, err)),
    }
    Ok(())
}

fn collect_optional_external_tree(
    repo_root: &Path,
    rel_posix: &str,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    let dir = repo_root.join(rel_posix);
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => collect_external_tree(repo_root, &dir, out),
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(Error::io(&dir, err)),
    }
}

fn collect_external_tree(
    repo_root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    for entry in fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let entry = entry.map_err(|e| Error::io(dir, e))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| Error::io(&path, e))?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            return Err(Error::Validation(format!(
                "non-UTF-8 path in native ABI tree: {}",
                path.display()
            )));
        };

        if file_type.is_dir() {
            if SKIP_DIRS_ANY_DEPTH.contains(&name_str) {
                continue;
            }
            collect_external_tree(repo_root, &path, out)?;
        } else if file_type.is_file() {
            if matches!(name_str, ".DS_Store" | "Thumbs.db") {
                continue;
            }
            let rel = path.strip_prefix(repo_root).map_err(|_| {
                Error::Validation(format!(
                    "path {} escaped repository root {}",
                    path.display(),
                    repo_root.display()
                ))
            })?;
            let posix = relative_posix(rel)?;
            out.insert(posix, AbiInput::File(path));
        }
    }
    Ok(())
}

fn collect_embedded_i18n_catalogs(
    repo_root: &Path,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    let i18n_root = repo_root.join("assets/i18n");
    match fs::symlink_metadata(&i18n_root) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(Error::io(&i18n_root, err)),
    }

    for entry in fs::read_dir(&i18n_root).map_err(|e| Error::io(&i18n_root, e))? {
        let entry = entry.map_err(|e| Error::io(&i18n_root, e))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| Error::io(&path, e))?;
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(locale) = name.to_str() else {
            return Err(Error::Validation(format!(
                "non-UTF-8 locale directory in assets/i18n: {}",
                path.display()
            )));
        };
        let ftl_path = path.join("translation.ftl");
        match fs::symlink_metadata(&ftl_path) {
            Ok(meta) if meta.is_file() => {
                out.insert(
                    format!("assets/i18n/{locale}/translation.ftl"),
                    AbiInput::File(ftl_path),
                );
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(Error::io(&ftl_path, err)),
        }
    }
    Ok(())
}

fn collect_native_tree(
    repo_root: &Path,
    dir: &Path,
    depth: usize,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    for entry in fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let entry = entry.map_err(|e| Error::io(dir, e))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| Error::io(&path, e))?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            return Err(Error::Validation(format!(
                "non-UTF-8 path in native ABI tree: {}",
                path.display()
            )));
        };

        if file_type.is_dir() {
            if SKIP_DIRS_ANY_DEPTH.contains(&name_str) {
                continue;
            }
            // depth 0 = crate directory (e.g. crates/dangofbt-engine),
            // depth 1 = top-level entry inside a crate (e.g. src, resources, tests, ui).
            if depth == 1 && SKIP_CRATE_TOP_DIRS.contains(&name_str) {
                continue;
            }
            collect_native_tree(repo_root, &path, depth + 1, out)?;
        } else if file_type.is_file() {
            if should_skip_file(name_str) {
                continue;
            }
            let rel = path.strip_prefix(repo_root).map_err(|_| {
                Error::Validation(format!(
                    "path {} escaped repository root {}",
                    path.display(),
                    repo_root.display()
                ))
            })?;
            let posix = relative_posix(rel)?;
            out.insert(posix, AbiInput::File(path));
        }
    }
    Ok(())
}

fn should_skip_file(file_name: &str) -> bool {
    if matches!(file_name, ".DS_Store" | "Thumbs.db" | "LICENSE" | "NOTICE")
        || file_name.starts_with("LICENSE-")
        || file_name.starts_with("README")
    {
        return true;
    }
    if let Some((_, ext)) = file_name.rsplit_once('.') {
        let lower = ext.to_ascii_lowercase();
        if SKIP_EXTENSIONS.contains(&lower.as_str()) {
            return true;
        }
    }
    false
}

fn relative_posix(rel: &Path) -> Result<String, Error> {
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            std::path::Component::Normal(seg) => {
                let text = seg.to_str().ok_or_else(|| {
                    Error::Validation(format!(
                        "non-UTF-8 path component in native ABI tree: {}",
                        rel.display()
                    ))
                })?;
                parts.push(text);
            }
            _ => {
                return Err(Error::Validation(format!(
                    "unsafe path component in native ABI tree: {}",
                    rel.display()
                )));
            }
        }
    }
    Ok(parts.join("/"))
}
