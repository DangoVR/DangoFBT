//! Validation of release version inputs, lockfiles, crate boundaries, and
//! localized changelog sections.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{CalVer, Channel, Error};

/// Independent workspace crates that keep their own release cadence and must
/// not inherit `[workspace.package].version`.
pub const INDEPENDENT_CRATE_DIRS: [&str; 3] = [
    "crates/dangofbt-domain",
    "crates/dangofbt-protocol",
    "crates/dangofbt-openvr-driver",
];

/// Options for [`check_inputs`].
#[derive(Debug, Clone)]
pub struct CheckInputsOptions {
    /// Repository root directory containing `nsh.json`, `Cargo.toml`, and changelogs.
    pub repo_root: PathBuf,
    /// Optional target channel (`nightly`, `beta`, or `stable`).
    pub channel: Option<Channel>,
    /// Optional expected release version string (for example from a tag `v<version>`).
    pub expected_version: Option<String>,
    /// Previous published version for calendar and track progression checks.
    pub previous_version: Option<String>,
    /// Optional previous published integer build number to enforce monotonicity.
    pub previous_build: Option<u64>,
    /// Require non-empty matching release notes in both `CHANGELOG.md` and `CHANGELOG.zh.md`.
    pub require_notes: bool,
    /// Allow falling back to `## [Unreleased]` / `## [未发布]` for dry-run checks.
    pub allow_unreleased: bool,
    /// Optional directory where `notes.en.md` and `notes.zh-Hans.md` are written.
    pub out_notes_dir: Option<PathBuf>,
}

/// Summary produced by [`check_inputs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckInputsReport {
    /// App identifier from `nsh.json`.
    pub id: String,
    /// App display name from `nsh.json`.
    pub name: String,
    /// Validated release version from `nsh.json`.
    pub version: String,
    /// Validated 16-bit Windows-compatible build number from `nsh.json`.
    pub build: u16,
    /// Workspace app crate names verified against the release version.
    pub workspace_app_crates: Vec<String>,
    /// Independent crate `(name, version)` pairs verified not to use workspace inheritance.
    pub independent_crates: Vec<(String, String)>,
    /// Extracted English release notes, if found.
    pub notes_en: Option<String>,
    /// Extracted Simplified Chinese release notes, if found.
    pub notes_zh_hans: Option<String>,
}

#[derive(Debug, Deserialize)]
struct NshManifest {
    id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    build: Option<u64>,
    dependencies: Option<BTreeMap<String, NshDependency>>,
}

#[derive(Debug, Deserialize)]
struct NshDependency {
    path: Option<String>,
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct NshLock {
    packages: Option<Vec<NshLockPackage>>,
}

#[derive(Debug, Deserialize)]
struct NshLockPackage {
    name: String,
    version: String,
}

#[derive(Debug, Deserialize)]
struct CargoLock {
    #[serde(default)]
    package: Vec<CargoLockPackage>,
}

#[derive(Debug, Deserialize)]
struct CargoLockPackage {
    name: String,
    version: String,
    source: Option<String>,
}

/// Validates all repository release inputs, lockfile agreement, independent
/// crate isolation, and changelog notes.
pub fn check_inputs(opts: &CheckInputsOptions) -> Result<CheckInputsReport, Error> {
    let root = &opts.repo_root;

    // 1. Parse and validate nsh.json.
    let nsh_json_path = root.join("nsh.json");
    let nsh_json_bytes = fs::read(&nsh_json_path).map_err(|e| Error::io(&nsh_json_path, e))?;
    let nsh_manifest: NshManifest =
        serde_json::from_slice(&nsh_json_bytes).map_err(|e| Error::json(&nsh_json_path, e))?;

    let id = non_empty_field(nsh_manifest.id, "nsh.json", "id")?;
    let name = non_empty_field(nsh_manifest.name, "nsh.json", "name")?;
    let version = non_empty_field(nsh_manifest.version, "nsh.json", "version")?;
    let calver = CalVer::parse(&version)?;

    if let Some(expected) = &opts.expected_version
        && expected != &version
    {
        return Err(Error::Validation(format!(
            "nsh.json version {version:?} does not match expected version {expected:?}"
        )));
    }
    if let Some(channel) = opts.channel {
        calver.ensure_channel_allowed(channel)?;
    }
    let mut previous_build = opts.previous_build;
    if let Some(prev_str) = &opts.previous_version {
        let prev = CalVer::parse(prev_str)?;
        calver.ensure_newer_than(&prev)?;
        if let Some(build) = prev.preview_build() {
            if let Some(supplied) = previous_build {
                prev.validate_build(supplied)?;
            }
            previous_build = Some(build);
        }
    }

    let raw_build = nsh_manifest
        .build
        .ok_or_else(|| Error::Validation("nsh.json is missing integer \"build\" field".into()))?;
    let build = calver.validate_build(raw_build)?;
    if let Some(prev_build) = previous_build
        && u64::from(build) <= prev_build
    {
        return Err(Error::Validation(format!(
            "nsh.json build {build} is not strictly greater than previous build {prev_build}"
        )));
    }

    let expected_dep_version = format!("={version}");
    let dependencies = nsh_manifest.dependencies.as_ref().ok_or_else(|| {
        Error::Validation("nsh.json is missing dependencies.dangofbt-native".into())
    })?;
    if !dependencies.contains_key("dangofbt-native") {
        return Err(Error::Validation(
            "nsh.json is missing dependencies.dangofbt-native".into(),
        ));
    }

    let mut ext_deps = BTreeMap::<String, String>::new();
    for (dep_name, dep) in dependencies {
        let is_native = dep_name == "dangofbt-native";
        let rel_path = match dep.path.as_deref().map(|p| p.trim_end_matches('/')) {
            Some(path) if path.starts_with("ext/") => path,
            None if is_native => "ext/dangofbt-native",
            Some(path) if is_native => {
                return Err(Error::Validation(format!(
                    "nsh.json dependencies.dangofbt-native.path is {path:?}, expected path under \"ext/\""
                )));
            }
            _ => continue,
        };
        let dep_version = dep.version.as_deref().ok_or_else(|| {
            Error::Validation(format!(
                "nsh.json is missing dependencies.{dep_name}.version"
            ))
        })?;
        if dep_version != expected_dep_version {
            return Err(Error::Validation(format!(
                "nsh.json dependencies.{dep_name}.version is {dep_version:?}, expected {expected_dep_version:?}"
            )));
        }
        ext_deps.insert(dep_name.clone(), rel_path.to_owned());
    }

    // 2. Verify nsh.lock matches every ext/* dependency version.
    let nsh_lock_path = root.join("nsh.lock");
    let nsh_lock_bytes = fs::read(&nsh_lock_path).map_err(|e| Error::io(&nsh_lock_path, e))?;
    let nsh_lock: NshLock =
        serde_json::from_slice(&nsh_lock_bytes).map_err(|e| Error::json(&nsh_lock_path, e))?;
    let lock_packages = nsh_lock.packages.as_deref().unwrap_or(&[]);
    for dep_name in ext_deps.keys() {
        let lock_pkg = lock_packages
            .iter()
            .find(|pkg| pkg.name == *dep_name)
            .ok_or_else(|| Error::Validation(format!("nsh.lock is missing {dep_name} entry")))?;
        if lock_pkg.version != version {
            return Err(Error::Validation(format!(
                "nsh.lock {dep_name} version is {:?}, expected {version:?}",
                lock_pkg.version
            )));
        }
    }

    // 3. Verify root Cargo.toml workspace version and member crate isolation.
    let root_cargo_path = root.join("Cargo.toml");
    let root_cargo = read_toml_value(&root_cargo_path)?;
    let ws_version = root_cargo
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            Error::Validation("Cargo.toml is missing [workspace.package].version".into())
        })?;
    if ws_version != version {
        return Err(Error::Validation(format!(
            "Cargo.toml [workspace.package].version is {ws_version:?}, expected {version:?}"
        )));
    }

    let members: Vec<String> = root_cargo
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| Error::Validation("Cargo.toml is missing [workspace].members".into()))?
        .iter()
        .map(|val| {
            val.as_str().map(str::to_owned).ok_or_else(|| {
                Error::Validation("Cargo.toml [workspace].members contains non-string entry".into())
            })
        })
        .collect::<Result<_, _>>()?;

    let independent_set: BTreeSet<&str> = INDEPENDENT_CRATE_DIRS.into_iter().collect();
    for ind_dir in &INDEPENDENT_CRATE_DIRS {
        if !members.iter().any(|m| m == ind_dir) {
            return Err(Error::Validation(format!(
                "expected independent crate {ind_dir:?} in Cargo.toml [workspace].members"
            )));
        }
    }

    let mut workspace_app_crates = Vec::new();
    let mut independent_crates = Vec::new();
    let mut independent_versions = BTreeMap::new();

    for member in &members {
        let member_toml_path = root.join(member).join("Cargo.toml");
        let member_toml = read_toml_value(&member_toml_path)?;
        let pkg = member_toml.get("package").ok_or_else(|| {
            Error::Validation(format!(
                "{} is missing [package] section",
                member_toml_path.display()
            ))
        })?;
        let pkg_name = pkg
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| {
                Error::Validation(format!(
                    "{} is missing [package].name",
                    member_toml_path.display()
                ))
            })?
            .to_owned();
        let version_val = pkg.get("version").ok_or_else(|| {
            Error::Validation(format!(
                "{} is missing [package].version",
                member_toml_path.display()
            ))
        })?;

        let uses_workspace = version_val
            .as_table()
            .and_then(|tbl| tbl.get("workspace"))
            .and_then(toml::Value::as_bool)
            == Some(true);

        if independent_set.contains(member.as_str()) {
            if uses_workspace {
                return Err(Error::Validation(format!(
                    "independent crate {pkg_name} ({member}/Cargo.toml) must not use `version.workspace = true`"
                )));
            }
            let explicit = version_val.as_str().ok_or_else(|| {
                Error::Validation(format!(
                    "independent crate {pkg_name} ({member}/Cargo.toml) must specify an explicit string version"
                ))
            })?;
            independent_versions.insert(pkg_name.clone(), explicit.to_owned());
            independent_crates.push((pkg_name, explicit.to_owned()));
        } else {
            if !uses_workspace {
                match version_val.as_str() {
                    Some(v) if v == version => {}
                    Some(v) => {
                        return Err(Error::Validation(format!(
                            "workspace crate {pkg_name} ({member}/Cargo.toml) version is {v:?}, expected {version:?}"
                        )));
                    }
                    None => {
                        return Err(Error::Validation(format!(
                            "workspace crate {pkg_name} ({member}/Cargo.toml) has invalid [package].version"
                        )));
                    }
                }
            }
            workspace_app_crates.push(pkg_name);
        }
    }

    // 4. Verify root Cargo.lock entries for workspace app crates and independent crates.
    let root_lock_path = root.join("Cargo.lock");
    let root_lock = read_local_cargo_lock(&root_lock_path)?;
    for crate_name in &workspace_app_crates {
        check_lock_version(&root_lock, &root_lock_path, crate_name, &version)?;
    }
    for (crate_name, ind_ver) in &independent_versions {
        check_lock_version(&root_lock, &root_lock_path, crate_name, ind_ver)?;
    }

    // 5. Verify every ext/* nshm crate's Cargo.toml and Cargo.lock.
    for (dep_name, rel_path) in &ext_deps {
        let ext_cargo_rel = format!("{rel_path}/Cargo.toml");
        let ext_cargo_path = root.join(&ext_cargo_rel);
        let ext_cargo = read_toml_value(&ext_cargo_path)?;
        let ext_version = ext_cargo
            .get("package")
            .and_then(|p| p.get("version"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| {
                Error::Validation(format!("{ext_cargo_rel} is missing [package].version"))
            })?;
        if ext_version != version {
            return Err(Error::Validation(format!(
                "{ext_cargo_rel} version is {ext_version:?}, expected {version:?}"
            )));
        }

        let ext_lock_path = root.join(rel_path).join("Cargo.lock");
        let ext_lock = read_local_cargo_lock(&ext_lock_path)?;
        check_lock_version(&ext_lock, &ext_lock_path, dep_name, &version)?;
        for crate_name in &workspace_app_crates {
            if ext_lock.contains_key(crate_name) {
                check_lock_version(&ext_lock, &ext_lock_path, crate_name, &version)?;
            }
        }
        for (crate_name, ind_ver) in &independent_versions {
            if ext_lock.contains_key(crate_name) {
                check_lock_version(&ext_lock, &ext_lock_path, crate_name, ind_ver)?;
            }
        }
        let declared_siblings = declared_sibling_deps(&ext_cargo, dep_name, &ext_deps);
        for sibling_name in ext_deps.keys() {
            if sibling_name != dep_name
                && (declared_siblings.contains(sibling_name) || ext_lock.contains_key(sibling_name))
            {
                check_lock_version(&ext_lock, &ext_lock_path, sibling_name, &version)?;
            }
        }
    }

    // 6. Extract release notes from CHANGELOG.md and CHANGELOG.zh.md.
    let notes_en = read_changelog_notes(
        &root.join("CHANGELOG.md"),
        &version,
        opts.allow_unreleased,
        &["Unreleased"],
    )?;
    let notes_zh_hans = read_changelog_notes(
        &root.join("CHANGELOG.zh.md"),
        &version,
        opts.allow_unreleased,
        &["未发布", "Unreleased"],
    )?;

    if opts.require_notes {
        if notes_en.is_none() {
            return Err(Error::Validation(format!(
                "missing or empty release notes section `## [{version}]` in CHANGELOG.md"
            )));
        }
        if notes_zh_hans.is_none() {
            return Err(Error::Validation(format!(
                "missing or empty release notes section `## [{version}]` in CHANGELOG.zh.md"
            )));
        }
    }

    if let Some(out_dir) = &opts.out_notes_dir {
        fs::create_dir_all(out_dir).map_err(|e| Error::io(out_dir, e))?;
        if let Some(en) = &notes_en {
            let path = out_dir.join("notes.en.md");
            fs::write(&path, format!("{en}\n")).map_err(|e| Error::io(&path, e))?;
        }
        if let Some(zh) = &notes_zh_hans {
            let path = out_dir.join("notes.zh-Hans.md");
            fs::write(&path, format!("{zh}\n")).map_err(|e| Error::io(&path, e))?;
        }
    }

    Ok(CheckInputsReport {
        id,
        name,
        version,
        build,
        workspace_app_crates,
        independent_crates,
        notes_en,
        notes_zh_hans,
    })
}

fn non_empty_field(value: Option<String>, file: &str, field: &str) -> Result<String, Error> {
    match value {
        Some(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(Error::Validation(format!(
            "{file} is missing non-empty string field {field:?}"
        ))),
    }
}

fn collect_dep_table_siblings(
    table: Option<&toml::Value>,
    self_name: &str,
    ext_deps: &BTreeMap<String, String>,
    out: &mut BTreeSet<String>,
) {
    let Some(entries) = table.and_then(toml::Value::as_table) else {
        return;
    };
    for (key, spec) in entries {
        let pkg_name = spec
            .as_table()
            .and_then(|tbl| tbl.get("package"))
            .and_then(toml::Value::as_str)
            .unwrap_or(key.as_str());
        if pkg_name != self_name && ext_deps.contains_key(pkg_name) {
            out.insert(pkg_name.to_owned());
        }
    }
}

fn declared_sibling_deps(
    cargo_toml: &toml::Value,
    self_name: &str,
    ext_deps: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        collect_dep_table_siblings(cargo_toml.get(section), self_name, ext_deps, &mut found);
    }
    if let Some(targets) = cargo_toml.get("target").and_then(toml::Value::as_table) {
        for target_cfg in targets.values() {
            for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
                collect_dep_table_siblings(
                    target_cfg.get(section),
                    self_name,
                    ext_deps,
                    &mut found,
                );
            }
        }
    }
    found
}

fn read_toml_value(path: &Path) -> Result<toml::Value, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    toml::from_str(&text).map_err(|e| Error::toml(path, e))
}

fn read_local_cargo_lock(path: &Path) -> Result<BTreeMap<String, Vec<String>>, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let lock: CargoLock = toml::from_str(&text).map_err(|e| Error::toml(path, e))?;
    let mut local = BTreeMap::<String, Vec<String>>::new();
    for pkg in lock.package {
        if pkg.source.is_none() {
            local.entry(pkg.name).or_default().push(pkg.version);
        }
    }
    Ok(local)
}

fn check_lock_version(
    local: &BTreeMap<String, Vec<String>>,
    lock_path: &Path,
    crate_name: &str,
    expected: &str,
) -> Result<(), Error> {
    let Some(versions) = local.get(crate_name) else {
        return Err(Error::Validation(format!(
            "{} is missing local package entry for {crate_name:?}",
            lock_path.display()
        )));
    };
    if versions.len() != 1 || versions[0] != expected {
        return Err(Error::Validation(format!(
            "{} local package {crate_name:?} has version(s) {versions:?}, expected [{expected:?}]",
            lock_path.display()
        )));
    }
    Ok(())
}

fn read_changelog_notes(
    path: &Path,
    version: &str,
    allow_unreleased: bool,
    unreleased_labels: &[&str],
) -> Result<Option<String>, Error> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    Ok(extract_changelog_section(
        &text,
        version,
        allow_unreleased,
        unreleased_labels,
    ))
}

/// Extracts the trimmed Markdown body under `## [<version>]` from a Keep a
/// Changelog document. When `allow_unreleased` is `true` and the versioned
/// heading is absent, falls back to the first matching heading in
/// `unreleased_labels`.
#[must_use]
pub fn extract_changelog_section(
    markdown: &str,
    version: &str,
    allow_unreleased: bool,
    unreleased_labels: &[&str],
) -> Option<String> {
    if let Some(body) = extract_exact_heading(markdown, version) {
        return Some(body);
    }
    if allow_unreleased {
        for label in unreleased_labels {
            if let Some(body) = extract_exact_heading(markdown, label) {
                return Some(body);
            }
        }
    }
    None
}

fn extract_exact_heading(markdown: &str, label: &str) -> Option<String> {
    let mut collecting = false;
    let mut lines = Vec::new();
    for raw_line in markdown.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some(heading_label) = parse_h2_bracket_label(line) {
            if collecting {
                break;
            }
            if heading_label == label {
                collecting = true;
            }
            continue;
        }
        if collecting {
            if line.starts_with("## ") || is_reference_link_definition(line) {
                break;
            }
            lines.push(line);
        }
    }
    if !collecting {
        return None;
    }
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn parse_h2_bracket_label(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("## ")?.trim_start();
    let rest = rest.strip_prefix('[')?;
    let end = rest.find(']')?;
    let label = &rest[..end];
    if label.is_empty() {
        return None;
    }
    let after = rest[end + 1..].trim_start();
    if after.is_empty()
        || after.starts_with('-')
        || after.starts_with('(')
        || after.starts_with('—')
        || after.starts_with('–')
    {
        Some(label)
    } else {
        None
    }
}

fn is_reference_link_definition(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('[') else {
        return false;
    };
    let Some((label, after)) = rest.split_once("]:") else {
        return false;
    };
    !label.is_empty() && after.trim_start().starts_with("http")
}
