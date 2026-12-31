//! Deterministic native ABI fingerprinting (`compute-abi-fingerprint`).
//!
//! Hashes every repository input that affects the compiled native shell binary
//! (Rust workspace & `ext/*` crates, Cargo/NSH lockfiles, Rust toolchain,
//! third-party C/C++ headers, Rust-embedded models/images/fonts/i18n catalogs,
//! Windows/Android native packaging resources, and the native-affecting subset
//! of `nsh.json`), while intentionally ignoring pure UI/TSX/JS files, docs,
//! non-embedded images, and internal app self-version bumps across manifests
//! and lockfiles so Fast OTA builds can prove shell ABI equivalence.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::Error;
use crate::inputs::INDEPENDENT_CRATE_DIRS;

/// Domain separation prefix written before all framed entries.
const ABI_DOMAIN: &[u8] = b"dangofbt-native-abi-v1\0";

/// Placeholder substituted for internal app self-version strings when hashing
/// manifests and lockfiles so pure version bumps preserve the ABI fingerprint.
const SELF_VERSION_PLACEHOLDER: &str = "<self-version>";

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

struct NormalizationContext {
    app_version: Option<String>,
    independent_crate_dirs: BTreeSet<String>,
    independent_pkg_names: BTreeSet<String>,
}

#[derive(Debug, Deserialize)]
struct CargoLockDoc {
    #[serde(default)]
    package: Vec<CargoLockPkg>,
}

#[derive(Debug, Deserialize)]
struct CargoLockPkg {
    name: String,
    version: String,
    source: Option<String>,
}

/// Deterministically computes a length-framed SHA-256 fingerprint over all
/// native ABI inputs under `opts.repo_root`.
pub fn compute_abi_fingerprint(
    opts: &ComputeAbiFingerprintOptions,
) -> Result<AbiFingerprintReport, Error> {
    let root = &opts.repo_root;
    let mut inputs = BTreeMap::<String, AbiInput>::new();

    // Parse nsh.json first so its app version drives internal self-version normalization.
    let nsh_json_path = root.join("nsh.json");
    let (canonical_nsh_json, app_version) = canonicalize_nsh_json(&nsh_json_path)?;
    inputs.insert(
        "nsh.json".to_owned(),
        AbiInput::CanonicalBytes(canonical_nsh_json),
    );

    let norm = NormalizationContext {
        app_version,
        independent_crate_dirs: INDEPENDENT_CRATE_DIRS
            .iter()
            .map(|dir| (*dir).to_owned())
            .collect(),
        independent_pkg_names: collect_independent_pkg_names(root)?,
    };

    // Required root Cargo.toml (normalized for internal workspace/self-version only).
    let cargo_toml = root.join("Cargo.toml");
    if !cargo_toml.is_file() {
        return Err(Error::Validation(format!(
            "missing required Cargo.toml at {}",
            cargo_toml.display()
        )));
    }
    inputs.insert(
        "Cargo.toml".to_owned(),
        AbiInput::CanonicalBytes(normalize_cargo_toml(&cargo_toml, &norm, false)?),
    );

    // Root lockfiles and toolchain pin (included when present; non-NotFound I/O errors fail).
    collect_optional_cargo_lock(root, "Cargo.lock", &norm, &mut inputs)?;
    collect_optional_file(root, "rust-toolchain.toml", &mut inputs)?;
    collect_optional_nsh_lock(root, "nsh.lock", &norm, &mut inputs)?;

    // Native Rust/C/C++/shader/resource trees under crates/ and ext/.
    for tree_name in ["crates", "ext"] {
        let tree_root = root.join(tree_name);
        match fs::symlink_metadata(&tree_root) {
            Ok(meta) if meta.is_dir() => {
                collect_native_tree(root, &tree_root, 0, &norm, &mut inputs)?;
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

fn collect_independent_pkg_names(repo_root: &Path) -> Result<BTreeSet<String>, Error> {
    let mut names = BTreeSet::new();
    for dir in INDEPENDENT_CRATE_DIRS {
        let path = repo_root.join(dir).join("Cargo.toml");
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => {
                let text = fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?;
                let parsed: toml::Value =
                    toml::from_str(&text).map_err(|e| Error::toml(&path, e))?;
                if let Some(name) = parsed
                    .get("package")
                    .and_then(|p| p.get("name"))
                    .and_then(toml::Value::as_str)
                {
                    names.insert(name.to_owned());
                }
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(Error::io(&path, err)),
        }
    }
    Ok(names)
}

/// Extracts only native-affecting fields from `nsh.json` into deterministic
/// compact JSON, normalizing internal path-dependency self-version strings so
/// pure app version/build bumps never alter the native ABI fingerprint.
fn canonicalize_nsh_json(path: &Path) -> Result<(Vec<u8>, Option<String>), Error> {
    let raw = fs::read(path).map_err(|e| Error::io(path, e))?;
    let parsed: serde_json::Value =
        serde_json::from_slice(&raw).map_err(|e| Error::json(path, e))?;
    let obj = parsed.as_object().ok_or_else(|| {
        Error::Validation(format!(
            "{} must be a top-level JSON object",
            path.display()
        ))
    })?;

    let app_version = obj
        .get("version")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned);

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
            let val = if key == "dependencies" {
                normalize_nsh_dependencies(val, app_version.as_deref())
            } else {
                val.clone()
            };
            canonical.insert(key.to_owned(), val);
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
    insert_subfields(
        obj,
        "extensions",
        &["api", "source", "roots"],
        &mut canonical,
    );
    insert_subfields(obj, "ios", &["entitlements", "infoPlist"], &mut canonical);
    insert_subfields(obj, "macos", &["infoPlist"], &mut canonical);

    let bytes = serde_json::to_vec(&serde_json::Value::Object(canonical))
        .map_err(|e| Error::json(path, e))?;
    Ok((bytes, app_version))
}

fn normalize_nsh_dependencies(
    deps: &serde_json::Value,
    app_version: Option<&str>,
) -> serde_json::Value {
    let Some(app_ver) = app_version else {
        return deps.clone();
    };
    let Some(map) = deps.as_object() else {
        return deps.clone();
    };
    let eq_ver = format!("={app_ver}");
    let mut out = serde_json::Map::new();
    for (name, spec) in map {
        let mut cloned = spec.clone();
        if let Some(spec_obj) = cloned.as_object_mut() {
            let is_path_dep = spec_obj
                .get("path")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|p| !p.trim().is_empty());
            if is_path_dep
                && let Some(ver) = spec_obj.get("version").and_then(serde_json::Value::as_str)
                && (ver == app_ver || ver == eq_ver)
            {
                spec_obj.insert(
                    "version".to_owned(),
                    serde_json::Value::String(SELF_VERSION_PLACEHOLDER.to_owned()),
                );
            }
        }
        out.insert(name.clone(), cloned);
    }
    serde_json::Value::Object(out)
}

fn normalize_nsh_lock(path: &Path, norm: &NormalizationContext) -> Result<Vec<u8>, Error> {
    let raw = fs::read(path).map_err(|e| Error::io(path, e))?;
    let mut parsed: serde_json::Value =
        serde_json::from_slice(&raw).map_err(|e| Error::json(path, e))?;
    if let Some(app_ver) = norm.app_version.as_deref()
        && let Some(packages) = parsed
            .as_object_mut()
            .and_then(|obj| obj.get_mut("packages"))
            .and_then(serde_json::Value::as_array_mut)
    {
        for pkg in packages {
            let Some(pkg_obj) = pkg.as_object_mut() else {
                continue;
            };
            let is_local_path = pkg_obj
                .get("path")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|p| !p.trim().is_empty())
                && !pkg_obj.contains_key("source")
                && !pkg_obj.contains_key("registry")
                && !pkg_obj.contains_key("url");
            if is_local_path
                && pkg_obj.get("version").and_then(serde_json::Value::as_str) == Some(app_ver)
            {
                pkg_obj.insert(
                    "version".to_owned(),
                    serde_json::Value::String(SELF_VERSION_PLACEHOLDER.to_owned()),
                );
            }
        }
    }
    serde_json::to_vec(&parsed).map_err(|e| Error::json(path, e))
}

fn normalize_cargo_toml(
    path: &Path,
    norm: &NormalizationContext,
    is_independent: bool,
) -> Result<Vec<u8>, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let parsed: toml::Value = toml::from_str(&text).map_err(|e| Error::toml(path, e))?;
    let Some(app_ver) = norm.app_version.as_deref() else {
        return Ok(text.into_bytes());
    };
    let eq_ver = format!("={app_ver}");

    let mut out = String::with_capacity(text.len());
    let mut section_path: Vec<String> = Vec::new();

    for line in text.split_inclusive('\n') {
        let (body, ending) = split_line_ending(line);
        let trimmed = body.trim();

        if let Some(header) = parse_toml_section_header(trimmed) {
            section_path = header;
            out.push_str(line);
            continue;
        }

        let replaced = if section_is_self_package(&section_path, is_independent) {
            replace_version_assignment_line(body, app_ver, None)
        } else if section_is_path_dep_subtable(&parsed, &section_path, &norm.independent_pkg_names)
        {
            replace_version_assignment_line(body, app_ver, Some(&eq_ver))
        } else if let Some(dep_table) = lookup_dependency_table(&parsed, &section_path) {
            replace_inline_path_dep_version(
                body,
                dep_table,
                app_ver,
                &eq_ver,
                &norm.independent_pkg_names,
            )
        } else {
            None
        };

        if let Some(updated) = replaced {
            out.push_str(&updated);
            out.push_str(ending);
        } else {
            out.push_str(line);
        }
    }

    Ok(out.into_bytes())
}

fn normalize_cargo_lock(path: &Path, norm: &NormalizationContext) -> Result<Vec<u8>, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let parsed: CargoLockDoc = toml::from_str(&text).map_err(|e| Error::toml(path, e))?;
    let Some(app_ver) = norm.app_version.as_deref() else {
        return Ok(text.into_bytes());
    };

    let mut blocks = split_cargo_lock_package_blocks(&text);
    if blocks.len() != parsed.package.len() + 1 {
        return Err(Error::Validation(format!(
            "failed to align [[package]] blocks in {}",
            path.display()
        )));
    }

    let normalized_local_names: BTreeSet<&str> = parsed
        .package
        .iter()
        .filter(|pkg| {
            pkg.source.is_none()
                && pkg.version == app_ver
                && !norm.independent_pkg_names.contains(&pkg.name)
        })
        .map(|pkg| pkg.name.as_str())
        .collect();

    if normalized_local_names.is_empty() {
        return Ok(text.into_bytes());
    }

    let mut out = String::with_capacity(text.len());
    out.push_str(&blocks[0]);

    for (block, pkg) in blocks.drain(1..).zip(parsed.package.iter()) {
        let is_self_local = pkg.source.is_none()
            && pkg.version == app_ver
            && !norm.independent_pkg_names.contains(&pkg.name);

        let mut in_deps = false;
        for line in block.split_inclusive('\n') {
            let (body, ending) = split_line_ending(line);
            let trimmed = body.trim();

            if in_deps {
                let updated =
                    replace_qualified_local_dep_entry(body, app_ver, &normalized_local_names);
                out.push_str(updated.as_deref().unwrap_or(body));
                out.push_str(ending);
                if trimmed.contains(']') {
                    in_deps = false;
                }
                continue;
            }

            if trimmed.starts_with("dependencies") && trimmed.contains('[') {
                let updated =
                    replace_qualified_local_dep_entry(body, app_ver, &normalized_local_names);
                out.push_str(updated.as_deref().unwrap_or(body));
                out.push_str(ending);
                if !trimmed.contains(']') {
                    in_deps = true;
                }
                continue;
            }

            if is_self_local
                && let Some(updated) = replace_version_assignment_line(body, app_ver, None)
            {
                out.push_str(&updated);
                out.push_str(ending);
                continue;
            }

            out.push_str(line);
        }
    }

    Ok(out.into_bytes())
}

fn split_cargo_lock_package_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    for line in text.split_inclusive('\n') {
        if is_package_array_header(line.trim()) {
            blocks.push(std::mem::take(&mut current));
        }
        current.push_str(line);
    }
    blocks.push(current);
    blocks
}

fn is_package_array_header(trimmed: &str) -> bool {
    let without_comment = trimmed.split('#').next().unwrap_or("").trim();
    without_comment == "[[package]]"
}

fn replace_qualified_local_dep_entry(
    body: &str,
    app_ver: &str,
    normalized_local_names: &BTreeSet<&str>,
) -> Option<String> {
    let mut result: Option<String> = None;
    for quote in ['"', '\''] {
        let mut cursor = 0;
        let source = result.as_deref().unwrap_or(body);
        let mut rebuilt = String::new();
        let mut changed = false;
        while let Some(open_rel) = source[cursor..].find(quote) {
            let open = cursor + open_rel;
            let content_start = open + 1;
            let Some(close_rel) = source[content_start..].find(quote) else {
                break;
            };
            let close = content_start + close_rel;
            let inner = &source[content_start..close];
            if let Some((dep_name, rest)) = inner.split_once(' ')
                && rest == app_ver
                && normalized_local_names.contains(dep_name)
            {
                rebuilt.push_str(&source[cursor..content_start]);
                rebuilt.push_str(dep_name);
                rebuilt.push(' ');
                rebuilt.push_str(SELF_VERSION_PLACEHOLDER);
                rebuilt.push(quote);
                changed = true;
            } else {
                rebuilt.push_str(&source[cursor..=close]);
            }
            cursor = close + 1;
        }
        if changed {
            rebuilt.push_str(&source[cursor..]);
            result = Some(rebuilt);
        }
    }
    result
}

fn split_line_ending(line: &str) -> (&str, &str) {
    if let Some(body) = line.strip_suffix("\r\n") {
        (body, "\r\n")
    } else if let Some(body) = line.strip_suffix('\n') {
        (body, "\n")
    } else {
        (line, "")
    }
}

fn parse_toml_section_header(trimmed: &str) -> Option<Vec<String>> {
    if !trimmed.starts_with('[') {
        return None;
    }
    let is_array = trimmed.starts_with("[[");
    let rest = if is_array {
        &trimmed[2..]
    } else {
        &trimmed[1..]
    };
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut chars = rest.char_indices().peekable();
    let mut closed = false;

    while let Some((idx, ch)) = chars.next() {
        if let Some(q) = in_quote {
            if escaped {
                cur.push(ch);
                escaped = false;
                continue;
            }
            if q == '"' && ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == q {
                in_quote = None;
            } else {
                cur.push(ch);
            }
            continue;
        }
        match ch {
            '"' | '\'' => in_quote = Some(ch),
            '.' => {
                parts.push(cur.trim().to_owned());
                cur.clear();
            }
            ']' => {
                if is_array && !matches!(chars.next(), Some((_, ']'))) {
                    return None;
                }
                let tail = rest[idx + if is_array { 2 } else { 1 }..].trim();
                if !tail.is_empty() && !tail.starts_with('#') {
                    return None;
                }
                parts.push(cur.trim().to_owned());
                closed = true;
                break;
            }
            _ => cur.push(ch),
        }
    }

    if !closed || parts.iter().any(String::is_empty) {
        return None;
    }
    Some(parts)
}

fn section_is_self_package(section: &[String], is_independent: bool) -> bool {
    if section.len() == 2 && section[0] == "workspace" && section[1] == "package" {
        return true;
    }
    !is_independent && section.len() == 1 && section[0] == "package"
}

fn is_dep_table_kind(name: &str) -> bool {
    matches!(
        name,
        "dependencies" | "dev-dependencies" | "build-dependencies"
    )
}

fn lookup_dependency_table<'a>(
    parsed: &'a toml::Value,
    section: &[String],
) -> Option<&'a toml::map::Map<String, toml::Value>> {
    match section {
        [kind] if is_dep_table_kind(kind) => parsed.get(kind)?.as_table(),
        [ws, kind] if ws == "workspace" && kind == "dependencies" => {
            parsed.get("workspace")?.get("dependencies")?.as_table()
        }
        [target, spec, kind] if target == "target" && is_dep_table_kind(kind) => {
            parsed.get("target")?.get(spec)?.get(kind)?.as_table()
        }
        _ => None,
    }
}

fn section_is_path_dep_subtable(
    parsed: &toml::Value,
    section: &[String],
    independent_pkgs: &BTreeSet<String>,
) -> bool {
    let (dep_key, table) = match section {
        [kind, key] if is_dep_table_kind(kind) => {
            let Some(tbl) = parsed
                .get(kind)
                .and_then(|v| v.get(key))
                .and_then(toml::Value::as_table)
            else {
                return false;
            };
            (key.as_str(), tbl)
        }
        [ws, kind, key] if ws == "workspace" && kind == "dependencies" => {
            let Some(tbl) = parsed
                .get("workspace")
                .and_then(|v| v.get("dependencies"))
                .and_then(|v| v.get(key))
                .and_then(toml::Value::as_table)
            else {
                return false;
            };
            (key.as_str(), tbl)
        }
        [target, spec, kind, key] if target == "target" && is_dep_table_kind(kind) => {
            let Some(tbl) = parsed
                .get("target")
                .and_then(|v| v.get(spec))
                .and_then(|v| v.get(kind))
                .and_then(|v| v.get(key))
                .and_then(toml::Value::as_table)
            else {
                return false;
            };
            (key.as_str(), tbl)
        }
        _ => return false,
    };

    is_normalizable_path_dep_table(dep_key, table, independent_pkgs)
}

fn is_normalizable_path_dep_table(
    dep_key: &str,
    table: &toml::map::Map<String, toml::Value>,
    independent_pkgs: &BTreeSet<String>,
) -> bool {
    let has_path = table
        .get("path")
        .and_then(toml::Value::as_str)
        .is_some_and(|p| !p.trim().is_empty());
    if !has_path {
        return false;
    }
    let pkg_name = table
        .get("package")
        .and_then(toml::Value::as_str)
        .unwrap_or(dep_key);
    !independent_pkgs.contains(pkg_name)
}

fn replace_version_assignment_line(
    body: &str,
    app_ver: &str,
    eq_ver: Option<&str>,
) -> Option<String> {
    let leading_ws_len = body.len() - body.trim_start().len();
    let rest = &body[leading_ws_len..];
    let after_key = rest.strip_prefix("version")?;
    let after_key_trim = after_key.trim_start();
    if !after_key_trim.starts_with('=') {
        return None;
    }
    let eq_pos = body.len() - after_key_trim.len();
    let after_eq = &body[eq_pos + 1..];
    let ws_after_eq_len = after_eq.len() - after_eq.trim_start().len();
    let val_start = eq_pos + 1 + ws_after_eq_len;
    let quote = body.as_bytes().get(val_start).copied()? as char;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let inner_start = val_start + 1;
    let close_rel = body[inner_start..].find(quote)?;
    let close_pos = inner_start + close_rel;
    let val = &body[inner_start..close_pos];
    let matches = val == app_ver || eq_ver.is_some_and(|eq| val == eq);
    if !matches {
        return None;
    }
    let tail = body[close_pos + 1..].trim();
    if !tail.is_empty() && !tail.starts_with('#') {
        return None;
    }

    let mut out = String::with_capacity(body.len());
    out.push_str(&body[..inner_start]);
    out.push_str(SELF_VERSION_PLACEHOLDER);
    out.push_str(&body[close_pos..]);
    Some(out)
}

fn replace_inline_path_dep_version(
    body: &str,
    dep_table: &toml::map::Map<String, toml::Value>,
    app_ver: &str,
    eq_ver: &str,
    independent_pkgs: &BTreeSet<String>,
) -> Option<String> {
    let trimmed = body.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let eq_rel = trimmed.find('=')?;
    let raw_key = trimmed[..eq_rel].trim();
    let dep_key = raw_key
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| {
            raw_key
                .strip_prefix('\'')
                .and_then(|s| s.strip_suffix('\''))
        })
        .unwrap_or(raw_key);

    let entry = dep_table.get(dep_key)?.as_table()?;
    if !is_normalizable_path_dep_table(dep_key, entry, independent_pkgs) {
        return None;
    }
    let ver = entry.get("version").and_then(toml::Value::as_str)?;
    if ver != app_ver && ver != eq_ver {
        return None;
    }

    let brace_open = body.find('{')?;
    let brace_close = body.rfind('}')?;
    if brace_close <= brace_open {
        return None;
    }
    let inner = &body[brace_open + 1..brace_close];
    let updated_inner = replace_inline_table_version_value(inner, ver)?;

    let mut out = String::with_capacity(body.len());
    out.push_str(&body[..brace_open + 1]);
    out.push_str(&updated_inner);
    out.push_str(&body[brace_close..]);
    Some(out)
}

fn replace_inline_table_version_value(inner: &str, expected_ver: &str) -> Option<String> {
    let bytes = inner.as_bytes();
    let mut i = 0;
    let mut in_quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if q == b'"' && b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' {
            in_quote = Some(b);
            i += 1;
            continue;
        }
        let at_key_boundary = i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b',');
        if at_key_boundary && inner[i..].starts_with("version") {
            let after_key_idx = i + "version".len();
            let after_key = &inner[after_key_idx..];
            let ws1 = after_key.len() - after_key.trim_start().len();
            let eq_idx = after_key_idx + ws1;
            if bytes.get(eq_idx) == Some(&b'=') {
                let after_eq = &inner[eq_idx + 1..];
                let ws2 = after_eq.len() - after_eq.trim_start().len();
                let val_start = eq_idx + 1 + ws2;
                if let Some(&q @ (b'"' | b'\'')) = bytes.get(val_start) {
                    let inner_start = val_start + 1;
                    if let Some(close_rel) = inner[inner_start..].find(q as char) {
                        let close_pos = inner_start + close_rel;
                        if &inner[inner_start..close_pos] == expected_ver {
                            let mut out = String::with_capacity(inner.len());
                            out.push_str(&inner[..inner_start]);
                            out.push_str(SELF_VERSION_PLACEHOLDER);
                            out.push_str(&inner[close_pos..]);
                            return Some(out);
                        }
                    }
                }
            }
        }
        i += 1;
    }
    None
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

fn collect_optional_cargo_lock(
    repo_root: &Path,
    rel_posix: &str,
    norm: &NormalizationContext,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    let path = repo_root.join(rel_posix);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            out.insert(
                rel_posix.to_owned(),
                AbiInput::CanonicalBytes(normalize_cargo_lock(&path, norm)?),
            );
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(Error::io(&path, err)),
    }
    Ok(())
}

fn collect_optional_nsh_lock(
    repo_root: &Path,
    rel_posix: &str,
    norm: &NormalizationContext,
    out: &mut BTreeMap<String, AbiInput>,
) -> Result<(), Error> {
    let path = repo_root.join(rel_posix);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            out.insert(
                rel_posix.to_owned(),
                AbiInput::CanonicalBytes(normalize_nsh_lock(&path, norm)?),
            );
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
    norm: &NormalizationContext,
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
            collect_native_tree(repo_root, &path, depth + 1, norm, out)?;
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
            let input = if name_str == "Cargo.toml" {
                let crate_dir = posix.strip_suffix("/Cargo.toml").unwrap_or("");
                let is_independent = norm.independent_crate_dirs.contains(crate_dir);
                AbiInput::CanonicalBytes(normalize_cargo_toml(&path, norm, is_independent)?)
            } else if name_str == "Cargo.lock" {
                AbiInput::CanonicalBytes(normalize_cargo_lock(&path, norm)?)
            } else {
                AbiInput::File(path)
            };
            out.insert(posix, input);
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
