//! Inspection of packaged archives (`.zip`, `.tar.gz`) and staged app
//! directories against the DangoFBT U1/U3 packaging contracts.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufReader, Read as _};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use tar::Archive as TarArchive;
use zip::ZipArchive;

use crate::{CalVer, Error, Platform, validate_build_number, validate_public_key};

/// Relative path of the NSH updater configuration inside a Windows/Linux package.
pub const UPDATER_CONFIG_REL_PATH: &str = "nsh/assets/nsh-updater.json";
/// Relative path of the standalone archive inventory inside a Windows/Linux package.
pub const STANDALONE_INVENTORY_REL_PATH: &str = "nsh/assets/standalone-inventory.json";

/// Schema for `nsh/assets/standalone-inventory.json` (shared with packaging scripts
/// and the runtime installation classifier).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StandaloneInventory {
    /// Must be `1`.
    pub schema_version: u32,
    /// Must be `"standalone"`.
    pub distribution: String,
    /// Platform key (`"windows-x86_64"` or `"linux-x86_64"`).
    pub platform: String,
    /// Application identifier (`"dev.dangovr.dangofbt"`).
    pub app_id: String,
    /// Application CalVer string.
    pub version: String,
    /// Integer build number (`1..=65535`).
    pub build: u64,
    /// Sorted relative POSIX file paths owned by the standalone archive.
    pub files: Vec<String>,
}

/// Options for [`inspect_archive`].
#[derive(Debug, Clone)]
pub struct InspectArchiveOptions {
    /// Path to a `.zip`, `.tar.gz`/`.tgz`, or extracted application directory.
    pub path: PathBuf,
    /// Target desktop platform.
    pub platform: Platform,
    /// Expected `id` in `app.json`, `nsh-updater.json`, and `standalone-inventory.json`.
    pub expected_id: String,
    /// Expected version string.
    pub expected_version: String,
    /// Expected build number (verified against `app.json`, updater config, and inventory).
    pub expected_build: Option<u64>,
    /// Expected Ed25519 public key (base64); implies `nsh-updater.json` must be present.
    pub expected_public_key: Option<String>,
    /// Set for managed package layouts (Setup/deb/rpm/AppImage/Flatpak), where
    /// `standalone-inventory.json` must be absent.
    pub managed: bool,
    /// Require an app-updating `nsh-updater.json` with a source and public key.
    pub require_updater: bool,
    /// Expected top-level directory name (without `.app` on macOS). Defaults to `"DangoFBT"`.
    pub app_name: String,
}

/// Summary produced by [`inspect_archive`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectArchiveReport {
    /// Target platform verified.
    pub platform: Platform,
    /// Top-level directory name inside an archive (`None` for direct directory inspection).
    pub root_name: Option<String>,
    /// Number of regular files inspected under the app root.
    pub file_count: usize,
    /// Verified application identifier.
    pub app_id: String,
    /// Verified application version.
    pub version: String,
    /// Verified application build number.
    pub build: u64,
    /// Whether `nsh-updater.json` was present and verified.
    pub has_updater: bool,
    /// Whether `nsh-updater.json` declared a verified `packages` trust configuration.
    pub has_packages: bool,
    /// Verified package root public keys from `nsh-updater.json` (`packages.roots`), if present.
    pub package_roots: Vec<String>,
    /// Optional NSH runtime version declared in `nsh/app.json` or `nsh-updater.json` (`nshVersion`).
    pub nsh_version: Option<String>,
    /// Optional explicit or metadata-derived host profile declared in `nsh/app.json` or `nsh.lock`.
    pub host_profile: Option<nsh_package::HostProfile>,
    /// Whether `standalone-inventory.json` was present and verified.
    pub has_standalone_inventory: bool,
    /// Verified Ed25519 public key from `nsh-updater.json`, if present.
    pub updater_public_key: Option<String>,
}

impl InspectArchiveReport {
    /// Returns the effective `HostProfile` for this inspected archive, using the
    /// explicit or metadata-derived profile when present and otherwise building
    /// a platform-scoped profile from the inspected runtime version and version.
    #[must_use]
    pub fn resolved_host_profile(&self) -> nsh_package::HostProfile {
        if let Some(profile) = &self.host_profile {
            return profile.clone();
        }
        let runtime = self
            .nsh_version
            .as_deref()
            .unwrap_or(nsh_package::RUNTIME_VERSION);
        let mut profile = nsh_package::HostProfile::new(runtime);
        for module in default_linked_modules(self.platform, &self.version) {
            profile = profile.link(module);
        }
        profile.part("websocket").part("crypto")
    }
}

#[derive(Debug)]
struct EntryMeta {
    size: u64,
    mode: Option<u32>,
    bytes: Option<Vec<u8>>,
}

struct LoadedTree {
    root_name: Option<String>,
    entries: BTreeMap<String, EntryMeta>,
    /// Whether unix permission bits were available from the container (tar/unix dir).
    has_unix_modes: bool,
}

/// Validates raw `nsh-updater.json` bytes against `nsh_updater::Config::parse`
/// and DangoFBT's top-level schema rules (rejecting the nested `"updater"` mistake).
pub fn validate_updater_config(
    bytes: &[u8],
    expected_id: &str,
    expected_version: &str,
    expected_build: Option<u64>,
    expected_public_key: Option<&str>,
    require_app_source: bool,
) -> Result<nsh_updater::Config, Error> {
    let raw_json: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|e| Error::Archive(format!("nsh-updater.json is not valid JSON: {e}")))?;
    let Some(obj) = raw_json.as_object() else {
        return Err(Error::Archive(
            "nsh-updater.json must be a top-level JSON object".into(),
        ));
    };
    if obj.contains_key("updater") {
        return Err(Error::Archive(
            "nsh-updater.json must place updater fields at the top level, not nested under \"updater\"".into(),
        ));
    }

    let config = nsh_updater::Config::parse(bytes)?;

    if config.id != expected_id {
        return Err(Error::Archive(format!(
            "nsh-updater.json id is {:?}, expected {expected_id:?}",
            config.id
        )));
    }
    if config.version != expected_version {
        return Err(Error::Archive(format!(
            "nsh-updater.json version is {:?}, expected {expected_version:?}",
            config.version
        )));
    }
    match config.name.as_deref() {
        Some(n) if !n.trim().is_empty() => {}
        _ => {
            return Err(Error::Archive(
                "nsh-updater.json is missing non-empty \"name\"".into(),
            ));
        }
    }

    let build = config
        .build
        .ok_or_else(|| Error::Archive("nsh-updater.json is missing integer \"build\"".into()))?;
    CalVer::parse(expected_version)?.validate_build(build)?;
    if let Some(expected) = expected_build
        && build != expected
    {
        return Err(Error::Archive(format!(
            "nsh-updater.json build is {build}, expected {expected}"
        )));
    }

    if let Some(expected_pk) = expected_public_key {
        let canonical = validate_public_key(expected_pk)?;
        match config.public_key.as_deref().map(str::trim) {
            Some(actual) if actual == canonical => {}
            Some(actual) => {
                return Err(Error::Archive(format!(
                    "nsh-updater.json publicKey {actual:?} does not match expected {canonical:?}"
                )));
            }
            None => {
                return Err(Error::Archive(
                    "nsh-updater.json is missing required \"publicKey\"".into(),
                ));
            }
        }
    }

    if let Some(packages) = &config.packages {
        if packages.roots.is_empty() {
            return Err(Error::Archive(
                "nsh-updater.json packages.roots must contain at least one root key".into(),
            ));
        }
        let mut seen_roots = BTreeSet::new();
        for root in &packages.roots {
            if root != root.trim() {
                return Err(Error::Archive(
                    "nsh-updater.json packages.roots entry must not contain leading/trailing whitespace"
                        .into(),
                ));
            }
            let canonical = validate_public_key(root).map_err(|e| {
                Error::Archive(format!("nsh-updater.json packages.roots invalid: {e}"))
            })?;
            if !seen_roots.insert(canonical) {
                return Err(Error::Archive(
                    "nsh-updater.json packages.roots contains duplicate root keys".into(),
                ));
            }
        }
        if config.source != Some(nsh_updater::UpdateSource::Runtime) && !config.runtime_packages() {
            return Err(Error::Archive(
                "nsh-updater.json packages with non-empty roots requires \"source\": \"runtime\" (on packages or top-level updater) for Beta/Nightly checkForPackage({ url })"
                    .into(),
            ));
        }
        if require_app_source && packages.allow_http {
            return Err(Error::Archive(
                "nsh-updater.json packages.allowHttp must be false in release archives".into(),
            ));
        }
    }

    if let Some(extensions) = &config.extensions {
        for root in &extensions.roots {
            validate_public_key(root).map_err(|e| {
                Error::Archive(format!("nsh-updater.json extensions.roots invalid: {e}"))
            })?;
        }
    }

    if require_app_source {
        if !config.has_source() {
            return Err(Error::Archive(
                "nsh-updater.json has no app update source (`url` or `github`)".into(),
            ));
        }
        if config.public_key.is_none() {
            return Err(Error::Archive(
                "nsh-updater.json requires \"publicKey\" for app updates".into(),
            ));
        }
        if config.allow_http {
            return Err(Error::Archive(
                "nsh-updater.json allowHttp must be false in release archives".into(),
            ));
        }
    }

    Ok(config)
}

/// Inspects a `.zip`, `.tar.gz`, or extracted directory against DangoFBT's
/// packaging, updater, standalone inventory, and SteamVR resource requirements.
pub fn inspect_archive(opts: &InspectArchiveOptions) -> Result<InspectArchiveReport, Error> {
    let version = CalVer::parse(&opts.expected_version)?;
    if let Some(build) = opts.expected_build {
        version.validate_build(build)?;
    }
    if let Some(pk) = &opts.expected_public_key {
        validate_public_key(pk)?;
    }
    if opts.expected_id.trim().is_empty() {
        return Err(Error::InvalidArgument(
            "expected-id must not be empty".into(),
        ));
    }
    if opts.app_name.trim().is_empty() {
        return Err(Error::InvalidArgument("app-name must not be empty".into()));
    }

    let expected_root = if opts.platform.is_macos() {
        format!("{}.app", opts.app_name)
    } else {
        opts.app_name.clone()
    };

    let tree = load_tree(&opts.path, &expected_root, opts.platform)?;
    if tree.entries.is_empty() {
        return Err(Error::Archive(format!(
            "{} contains no files under {expected_root}/",
            opts.path.display()
        )));
    }

    let nsh_dir = if opts.platform.is_macos() {
        "Contents/Resources/nsh"
    } else {
        "nsh"
    };
    let app_json_rel = format!("{nsh_dir}/app.json");
    let bundle_rel = format!("{nsh_dir}/bundle.nshc");
    let updater_rel = format!("{nsh_dir}/assets/nsh-updater.json");
    let inventory_rel = format!("{nsh_dir}/assets/standalone-inventory.json");

    // 1. Check required platform binaries and executable permissions.
    match opts.platform {
        Platform::WindowsX86_64 => {
            require_non_empty(&tree, &format!("{}.exe", opts.app_name))?;
            require_non_empty(&tree, "dangofbt_native.dll")?;
            require_non_empty(&tree, &bundle_rel)?;
            require_non_empty(&tree, &app_json_rel)?;
        }
        Platform::LinuxX86_64 => {
            require_executable(&tree, &opts.app_name)?;
            require_non_empty(&tree, &bundle_rel)?;
            require_non_empty(&tree, &app_json_rel)?;
        }
        Platform::MacosAarch64 | Platform::MacosX86_64 => {
            require_executable(&tree, &format!("Contents/MacOS/{}", opts.app_name))?;
            require_non_empty(&tree, "Contents/Info.plist")?;
            require_non_empty(&tree, &bundle_rel)?;
            require_non_empty(&tree, &app_json_rel)?;
        }
    }

    // 2. Validate nsh/app.json.
    let app_json_bytes = entry_bytes(&tree, &app_json_rel)?;
    let app_json: serde_json::Value = serde_json::from_slice(app_json_bytes)
        .map_err(|e| Error::Archive(format!("{app_json_rel} is not valid JSON: {e}")))?;
    let app_obj = app_json
        .as_object()
        .ok_or_else(|| Error::Archive(format!("{app_json_rel} must be a JSON object")))?;

    let app_id = app_obj
        .get("id")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| Error::Archive(format!("{app_json_rel} is missing string \"id\"")))?;
    if app_id != opts.expected_id {
        return Err(Error::Archive(format!(
            "{app_json_rel} id is {app_id:?}, expected {:?}",
            opts.expected_id
        )));
    }
    let app_version = app_obj
        .get("version")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| Error::Archive(format!("{app_json_rel} is missing string \"version\"")))?;
    if app_version != opts.expected_version {
        return Err(Error::Archive(format!(
            "{app_json_rel} version is {app_version:?}, expected {:?}",
            opts.expected_version
        )));
    }
    let app_build = match app_obj.get("build") {
        Some(val) => {
            let b = val.as_u64().ok_or_else(|| {
                Error::Archive(format!("{app_json_rel} \"build\" must be an integer"))
            })?;
            validate_build_number(b)?;
            if let Some(expected_build) = opts.expected_build
                && b != expected_build
            {
                return Err(Error::Archive(format!(
                    "{app_json_rel} build is {b}, expected {expected_build}"
                )));
            }
            Some(b)
        }
        None if opts.platform == Platform::WindowsX86_64 => {
            return Err(Error::Archive(format!(
                "{app_json_rel} is missing integer \"build\""
            )));
        }
        None => None,
    };
    let app_nsh_version = match app_obj.get("nshVersion") {
        Some(val) => {
            let v = val.as_str().map(str::trim).ok_or_else(|| {
                Error::Archive(format!("{app_json_rel} \"nshVersion\" must be a string"))
            })?;
            if !nsh_updater::version_at_least(v, "0.0.0") {
                return Err(Error::Archive(format!(
                    "{app_json_rel} \"nshVersion\" {v:?} is not a valid runtime version"
                )));
            }
            Some(v.to_owned())
        }
        None => None,
    };
    let explicit_host_profile = match app_obj.get("hostProfile") {
        Some(val) => {
            let profile: nsh_package::HostProfile =
                serde_json::from_value(val.clone()).map_err(|e| {
                    Error::Archive(format!("{app_json_rel} \"hostProfile\" is invalid: {e}"))
                })?;
            if !nsh_updater::version_at_least(&profile.runtime, "0.0.0") {
                return Err(Error::Archive(format!(
                    "{app_json_rel} hostProfile.runtime {:?} is not a valid runtime version",
                    profile.runtime
                )));
            }
            for module in &profile.nshm {
                if module.name.trim().is_empty()
                    || !nsh_updater::version_at_least(&module.version, "0.0.0")
                {
                    return Err(Error::Archive(format!(
                        "{app_json_rel} hostProfile.nshm entry {:?}@{:?} is invalid",
                        module.name, module.version
                    )));
                }
            }
            Some(profile)
        }
        None => None,
    };

    // 3. Validate nsh/assets/nsh-updater.json.
    let need_updater = opts.require_updater || opts.expected_public_key.is_some();
    let expected_build_so_far = opts.expected_build.or(app_build);
    let (
        has_updater,
        has_packages,
        package_roots,
        updater_nsh_version,
        updater_build,
        updater_public_key,
    ) = match tree.entries.get(&updater_rel) {
        Some(entry) => {
            let bytes = entry.bytes.as_deref().ok_or_else(|| {
                Error::Archive(format!("failed to read {updater_rel} from archive"))
            })?;
            let config = validate_updater_config(
                bytes,
                &opts.expected_id,
                &opts.expected_version,
                expected_build_so_far,
                opts.expected_public_key.as_deref(),
                need_updater,
            )?;
            let updater_nsh_version = serde_json::from_slice::<serde_json::Value>(bytes)
                .ok()
                .and_then(|v| {
                    v.get("nshVersion")
                        .and_then(serde_json::Value::as_str)
                        .map(|s| s.trim().to_owned())
                })
                .filter(|v| nsh_updater::version_at_least(v, "0.0.0"));
            let roots = config
                .packages
                .as_ref()
                .map(|p| p.roots.clone())
                .unwrap_or_default();
            (
                true,
                !roots.is_empty(),
                roots,
                updater_nsh_version,
                config.build,
                config.public_key,
            )
        }
        None if need_updater => {
            return Err(Error::Archive(format!(
                "missing required updater configuration {updater_rel}"
            )));
        }
        None => (false, false, Vec::new(), None, None, None),
    };
    let nsh_version = app_nsh_version.or(updater_nsh_version);
    let host_profile = match explicit_host_profile {
        Some(profile) => Some(profile),
        None => derive_host_profile_from_metadata(
            app_obj,
            &app_json_rel,
            &tree,
            nsh_dir,
            opts.platform,
            &opts.expected_version,
            nsh_version.as_deref(),
        )?,
    };

    let expected_build_for_inv = expected_build_so_far.or(updater_build);

    // 4. Validate nsh/assets/standalone-inventory.json (mandatory for Windows/Linux
    // standalone archives, strictly forbidden for --managed packages).
    let (has_standalone_inventory, inventory_build) = if opts.managed {
        if tree.entries.contains_key(&inventory_rel) {
            return Err(Error::Archive(format!(
                "managed package must not contain {inventory_rel}"
            )));
        }
        (false, None)
    } else if matches!(
        opts.platform,
        Platform::WindowsX86_64 | Platform::LinuxX86_64
    ) {
        let inv_bytes = entry_bytes(&tree, &inventory_rel)?;
        let inv_build = validate_standalone_inventory(
            inv_bytes,
            &tree,
            opts.platform,
            &opts.expected_id,
            &opts.expected_version,
            expected_build_for_inv,
            &inventory_rel,
        )?;
        (true, Some(inv_build))
    } else if let Some(entry) = tree.entries.get(&inventory_rel) {
        let inv_bytes = entry
            .bytes
            .as_deref()
            .ok_or_else(|| Error::Archive(format!("failed to read {inventory_rel}")))?;
        let inv_build = validate_standalone_inventory(
            inv_bytes,
            &tree,
            opts.platform,
            &opts.expected_id,
            &opts.expected_version,
            expected_build_for_inv,
            &inventory_rel,
        )?;
        (true, Some(inv_build))
    } else {
        (false, None)
    };

    let resolved_build = app_build
        .or(updater_build)
        .or(inventory_build)
        .or(opts.expected_build)
        .ok_or_else(|| {
            Error::Archive(format!(
                "could not determine integer build number from {app_json_rel}, {updater_rel}, or {inventory_rel}"
            ))
        })?;

    if opts.expected_build.is_none() {
        version.validate_build(resolved_build)?;
    }

    // 5. Validate SteamVR overlay, dashboard manifest, input bindings, driver,
    // and render models on Windows and Linux.
    if matches!(
        opts.platform,
        Platform::WindowsX86_64 | Platform::LinuxX86_64
    ) {
        validate_steamvr_resources(&tree, opts.platform, opts.managed)?;
    }

    Ok(InspectArchiveReport {
        platform: opts.platform,
        root_name: tree.root_name,
        file_count: tree.entries.len(),
        app_id: opts.expected_id.clone(),
        version: opts.expected_version.clone(),
        build: resolved_build,
        has_updater,
        has_packages,
        package_roots,
        nsh_version,
        host_profile,
        has_standalone_inventory,
        updater_public_key,
    })
}

fn validate_standalone_inventory(
    bytes: &[u8],
    tree: &LoadedTree,
    platform: Platform,
    expected_id: &str,
    expected_version: &str,
    expected_build: Option<u64>,
    inventory_rel: &str,
) -> Result<u64, Error> {
    let inv: StandaloneInventory = serde_json::from_slice(bytes)
        .map_err(|e| Error::Archive(format!("{inventory_rel} is invalid: {e}")))?;

    if inv.schema_version != 1 {
        return Err(Error::Archive(format!(
            "{inventory_rel} schemaVersion is {}, expected 1",
            inv.schema_version
        )));
    }
    if inv.distribution != "standalone" {
        return Err(Error::Archive(format!(
            "{inventory_rel} distribution is {:?}, expected \"standalone\"",
            inv.distribution
        )));
    }
    if inv.platform != platform.as_str() {
        return Err(Error::Archive(format!(
            "{inventory_rel} platform is {:?}, expected {:?}",
            inv.platform,
            platform.as_str()
        )));
    }
    if inv.app_id != expected_id {
        return Err(Error::Archive(format!(
            "{inventory_rel} appId is {:?}, expected {expected_id:?}",
            inv.app_id
        )));
    }
    if inv.version != expected_version {
        return Err(Error::Archive(format!(
            "{inventory_rel} version is {:?}, expected {expected_version:?}",
            inv.version
        )));
    }
    validate_build_number(inv.build)?;
    if let Some(expected) = expected_build
        && inv.build != expected
    {
        return Err(Error::Archive(format!(
            "{inventory_rel} build is {}, expected {expected}",
            inv.build
        )));
    }
    if inv.files.is_empty() {
        return Err(Error::Archive(format!(
            "{inventory_rel} files list must not be empty"
        )));
    }

    let mut inv_set = BTreeSet::new();
    let mut prev: Option<&str> = None;
    for path in &inv.files {
        if path.is_empty()
            || path.starts_with('/')
            || path.contains('\\')
            || path
                .split('/')
                .any(|seg| seg.is_empty() || seg == "." || seg == "..")
        {
            return Err(Error::Archive(format!(
                "{inventory_rel} contains invalid relative POSIX path {path:?}"
            )));
        }
        if let Some(p) = prev {
            if path.as_str() == p {
                return Err(Error::Archive(format!(
                    "{inventory_rel} contains duplicate file entry {path:?}"
                )));
            }
            if path.as_str() < p {
                return Err(Error::Archive(format!(
                    "{inventory_rel} files list is not sorted ({path:?} after {p:?})"
                )));
            }
        }
        prev = Some(path.as_str());
        inv_set.insert(path.as_str());
    }

    if !inv_set.contains(inventory_rel) {
        return Err(Error::Archive(format!(
            "{inventory_rel} must list itself ({inventory_rel:?}) in \"files\""
        )));
    }

    let actual_set: BTreeSet<&str> = tree.entries.keys().map(String::as_str).collect();
    let missing_from_inventory: Vec<&str> = actual_set.difference(&inv_set).copied().collect();
    let missing_from_archive: Vec<&str> = inv_set.difference(&actual_set).copied().collect();

    if !missing_from_inventory.is_empty() {
        return Err(Error::Archive(format!(
            "{inventory_rel} does not cover all archive files; missing: {}",
            missing_from_inventory.join(", ")
        )));
    }
    if !missing_from_archive.is_empty() {
        return Err(Error::Archive(format!(
            "{inventory_rel} lists files absent from archive: {}",
            missing_from_archive.join(", ")
        )));
    }

    Ok(inv.build)
}

fn validate_steamvr_resources(
    tree: &LoadedTree,
    platform: Platform,
    managed: bool,
) -> Result<(), Error> {
    require_non_empty(tree, "overlay.js")?;

    let manifest_bytes = entry_bytes(tree, "dashboard.vrmanifest")?;
    let manifest_json: serde_json::Value = serde_json::from_slice(manifest_bytes)
        .map_err(|e| Error::Archive(format!("dashboard.vrmanifest is not valid JSON: {e}")))?;
    let app = manifest_json
        .get("applications")
        .and_then(serde_json::Value::as_array)
        .and_then(|arr| arr.first())
        .ok_or_else(|| Error::Archive("dashboard.vrmanifest is missing applications[0]".into()))?;

    let binary_key = match platform {
        Platform::WindowsX86_64 => "binary_path_windows",
        Platform::LinuxX86_64 => "binary_path_linux",
        _ => return Ok(()),
    };
    let binary_path = app
        .get(binary_key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::Archive(format!(
                "dashboard.vrmanifest applications[0] is missing {binary_key:?}"
            ))
        })?;
    if platform == Platform::LinuxX86_64 {
        require_executable(tree, binary_path)?;
    } else {
        require_non_empty(tree, binary_path)?;
    }

    let image_path = app
        .get("image_path")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::Archive("dashboard.vrmanifest applications[0] is missing \"image_path\"".into())
        })?;
    require_non_empty(tree, image_path)?;

    let action_manifest_path = app
        .get("action_manifest_path")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::Archive(
                "dashboard.vrmanifest applications[0] is missing \"action_manifest_path\"".into(),
            )
        })?;
    let actions_bytes = entry_bytes(tree, action_manifest_path)?;
    let actions_json: serde_json::Value = serde_json::from_slice(actions_bytes)
        .map_err(|e| Error::Archive(format!("{action_manifest_path} is not valid JSON: {e}")))?;
    let bindings = actions_json
        .get("default_bindings")
        .and_then(serde_json::Value::as_array)
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| {
            Error::Archive(format!(
                "{action_manifest_path} is missing non-empty \"default_bindings\""
            ))
        })?;
    let actions_parent = action_manifest_path
        .rsplit_once('/')
        .map(|(dir, _)| dir)
        .unwrap_or("");
    for binding in bindings {
        let binding_url = binding
            .get("binding_url")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Archive(format!(
                    "{action_manifest_path} default_bindings entry is missing \"binding_url\""
                ))
            })?;
        let binding_rel = if actions_parent.is_empty() {
            binding_url.to_owned()
        } else {
            format!("{actions_parent}/{binding_url}")
        };
        require_non_empty(tree, &binding_rel)?;
    }

    let driver_root = if platform == Platform::WindowsX86_64 && managed {
        let current_bytes = entry_bytes(tree, "drivers/current.txt")?;
        let current_text = std::str::from_utf8(current_bytes)
            .map_err(|_| Error::Archive("drivers/current.txt is not valid UTF-8".into()))?
            .trim();
        let Some(suffix) = current_text.strip_prefix("build-") else {
            return Err(Error::Archive(format!(
                "drivers/current.txt must start with \"build-\", got {current_text:?}"
            )));
        };
        // Intentionally stricter than runtime discovery: packaged driver builds always carry a hash suffix.
        if suffix.is_empty()
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(Error::Archive(format!(
                "drivers/current.txt contains invalid driver build identifier {current_text:?}"
            )));
        }
        format!("drivers/{current_text}/dangofbt")
    } else {
        "drivers/dangofbt".to_owned()
    };

    let driver_manifest_rel = format!("{driver_root}/driver.vrdrivermanifest");
    let driver_manifest_bytes = entry_bytes(tree, &driver_manifest_rel)?;
    let _: serde_json::Value = serde_json::from_slice(driver_manifest_bytes)
        .map_err(|e| Error::Archive(format!("{driver_manifest_rel} is not valid JSON: {e}")))?;

    match platform {
        Platform::WindowsX86_64 => {
            require_non_empty(
                tree,
                &format!("{driver_root}/bin/win64/driver_dangofbt.dll"),
            )?;
        }
        Platform::LinuxX86_64 => {
            require_executable(
                tree,
                &format!("{driver_root}/bin/linux64/driver_dangofbt.so"),
            )?;
            if tree.entries.contains_key("steamvr-driver.sh") {
                require_executable(tree, "steamvr-driver.sh")?;
            }
        }
        _ => {}
    }

    for model in ["virtual_tracker", "wifi_tracker", "hid_tracker"] {
        for ext in ["obj", "mtl", "png"] {
            let rel = format!("{driver_root}/resources/rendermodels/{model}/{model}.{ext}");
            require_non_empty(tree, &rel)?;
        }
    }

    Ok(())
}

fn require_non_empty(tree: &LoadedTree, rel: &str) -> Result<(), Error> {
    let Some(entry) = tree.entries.get(rel) else {
        return Err(Error::Archive(format!("missing required file {rel:?}")));
    };
    if entry.size == 0 {
        return Err(Error::Archive(format!(
            "required file {rel:?} is empty (0 bytes)"
        )));
    }
    Ok(())
}

fn require_executable(tree: &LoadedTree, rel: &str) -> Result<(), Error> {
    require_non_empty(tree, rel)?;
    if tree.has_unix_modes {
        let mode = tree.entries.get(rel).and_then(|e| e.mode).unwrap_or(0);
        if mode & 0o111 == 0 {
            return Err(Error::Archive(format!(
                "required executable {rel:?} lacks executable permission bits (mode 0o{mode:o})"
            )));
        }
    }
    Ok(())
}

fn entry_bytes<'a>(tree: &'a LoadedTree, rel: &str) -> Result<&'a [u8], Error> {
    let Some(entry) = tree.entries.get(rel) else {
        return Err(Error::Archive(format!("missing required file {rel:?}")));
    };
    if entry.size == 0 {
        return Err(Error::Archive(format!(
            "required file {rel:?} is empty (0 bytes)"
        )));
    }
    entry.bytes.as_deref().ok_or_else(|| {
        Error::Archive(format!(
            "content for {rel:?} was not loaded during archive scan"
        ))
    })
}

fn needs_content(rel: &str, platform: Platform) -> bool {
    let nsh = if platform.is_macos() {
        "Contents/Resources/nsh"
    } else {
        "nsh"
    };
    rel == format!("{nsh}/app.json")
        || rel == format!("{nsh}/nsh.lock")
        || rel == "nsh.lock"
        || rel == format!("{nsh}/assets/nsh-updater.json")
        || rel == format!("{nsh}/assets/standalone-inventory.json")
        || rel == "dashboard.vrmanifest"
        || rel == "drivers/current.txt"
        || (rel.starts_with("drivers/") && rel.ends_with("/driver.vrdrivermanifest"))
        || (rel.starts_with("input/") && rel.ends_with(".json"))
}

fn platform_target_os(platform: Platform) -> &'static str {
    match platform {
        Platform::WindowsX86_64 => "windows",
        Platform::LinuxX86_64 => "linux",
        Platform::MacosAarch64 | Platform::MacosX86_64 => "macos",
    }
}

fn default_linked_modules(platform: Platform, version: &str) -> Vec<nsh_package::LinkedNshm> {
    let mut modules = vec![
        nsh_package::LinkedNshm::new("dangofbt-native", version),
        nsh_package::LinkedNshm::new("dangofbt-viewport-nshm", version),
        nsh_package::LinkedNshm::new("dangofbt-devices-nshm", version),
        nsh_package::LinkedNshm::new("dangofbt-devtools-nshm", version),
        nsh_package::LinkedNshm::new("dangofbt-desktop-nshm", version),
    ];
    if !platform.is_macos() {
        modules.push(nsh_package::LinkedNshm::new(
            "dangofbt-steamvr-nshm",
            version,
        ));
    }
    modules
}

fn derive_host_profile_from_metadata(
    app_obj: &serde_json::Map<String, serde_json::Value>,
    app_json_rel: &str,
    tree: &LoadedTree,
    nsh_dir: &str,
    platform: Platform,
    expected_version: &str,
    nsh_version: Option<&str>,
) -> Result<Option<nsh_package::HostProfile>, Error> {
    let lock_rel_nsh = format!("{nsh_dir}/nsh.lock");
    let lock_entry = tree
        .entries
        .get(&lock_rel_nsh)
        .map(|e| (lock_rel_nsh.as_str(), e))
        .or_else(|| tree.entries.get("nsh.lock").map(|e| ("nsh.lock", e)));

    let has_module_metadata = app_obj.contains_key("nshm")
        || app_obj.contains_key("linkedModules")
        || app_obj.contains_key("dependencies")
        || lock_entry.is_some();
    let has_parts_metadata = app_obj.contains_key("features") || app_obj.contains_key("parts");

    if !has_module_metadata && !has_parts_metadata {
        return Ok(None);
    }

    let runtime = nsh_version.unwrap_or(nsh_package::RUNTIME_VERSION);
    let mut profile = nsh_package::HostProfile::new(runtime);

    let modules =
        if let Some(raw_nshm) = app_obj.get("nshm").or_else(|| app_obj.get("linkedModules")) {
            parse_linked_modules_array(raw_nshm, app_json_rel)?
        } else if let Some(deps) = app_obj.get("dependencies") {
            parse_dependencies_modules(deps, app_json_rel, platform, expected_version)?
        } else if let Some((lock_rel, entry)) = lock_entry {
            let bytes = entry
                .bytes
                .as_deref()
                .ok_or_else(|| Error::Archive(format!("failed to read {lock_rel} from archive")))?;
            parse_nsh_lock_modules(bytes, lock_rel, platform)?
        } else {
            default_linked_modules(platform, expected_version)
        };
    for module in modules {
        profile = profile.link(module);
    }

    if let Some(raw_parts) = app_obj.get("features").or_else(|| app_obj.get("parts")) {
        let arr = raw_parts.as_array().ok_or_else(|| {
            Error::Archive(format!(
                "{app_json_rel} \"features\"/\"parts\" must be an array of strings"
            ))
        })?;
        for item in arr {
            let part = item.as_str().map(str::trim).ok_or_else(|| {
                Error::Archive(format!(
                    "{app_json_rel} \"features\"/\"parts\" entries must be strings"
                ))
            })?;
            if part.is_empty() {
                return Err(Error::Archive(format!(
                    "{app_json_rel} \"features\"/\"parts\" must not contain empty strings"
                )));
            }
            profile = profile.part(part);
        }
    } else {
        profile = profile.part("websocket").part("crypto");
    }

    Ok(Some(profile))
}

fn parse_linked_modules_array(
    val: &serde_json::Value,
    label: &str,
) -> Result<Vec<nsh_package::LinkedNshm>, Error> {
    let modules: Vec<nsh_package::LinkedNshm> = serde_json::from_value(val.clone())
        .map_err(|e| Error::Archive(format!("{label} linked modules list is invalid: {e}")))?;
    for module in &modules {
        if module.name.trim().is_empty() || !nsh_updater::version_at_least(&module.version, "0.0.0")
        {
            return Err(Error::Archive(format!(
                "{label} linked module {:?}@{:?} is invalid",
                module.name, module.version
            )));
        }
    }
    Ok(modules)
}

fn target_matches_platform(
    targets: Option<&serde_json::Value>,
    platform: Platform,
    label: &str,
) -> Result<bool, Error> {
    let Some(targets_val) = targets else {
        return Ok(true);
    };
    let arr = targets_val
        .as_array()
        .ok_or_else(|| Error::Archive(format!("{label} \"targets\" must be an array")))?;
    let target_os = platform_target_os(platform);
    for item in arr {
        let target = item.as_str().ok_or_else(|| {
            Error::Archive(format!("{label} \"targets\" entries must be strings"))
        })?;
        if target == target_os || target == platform.as_str() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn strip_version_req_prefix(raw: &str) -> &str {
    raw.trim()
        .trim_start_matches(['=', '^', '~', '>', '<'])
        .trim()
}

fn parse_dependencies_modules(
    deps: &serde_json::Value,
    label: &str,
    platform: Platform,
    default_version: &str,
) -> Result<Vec<nsh_package::LinkedNshm>, Error> {
    let obj = deps
        .as_object()
        .ok_or_else(|| Error::Archive(format!("{label} \"dependencies\" must be a JSON object")))?;
    let mut modules = Vec::new();
    for (name, spec) in obj {
        if name.trim().is_empty() {
            return Err(Error::Archive(format!(
                "{label} \"dependencies\" contains empty module name"
            )));
        }
        let ver = match spec {
            serde_json::Value::String(s) => strip_version_req_prefix(s).to_owned(),
            serde_json::Value::Object(map) => {
                if !target_matches_platform(map.get("targets"), platform, label)? {
                    continue;
                }
                match map.get("version") {
                    Some(v) => {
                        let s = v.as_str().ok_or_else(|| {
                            Error::Archive(format!(
                                "{label} dependencies.{name}.version must be a string"
                            ))
                        })?;
                        strip_version_req_prefix(s).to_owned()
                    }
                    None => default_version.to_owned(),
                }
            }
            _ => {
                return Err(Error::Archive(format!(
                    "{label} dependencies.{name} must be a version string or object"
                )));
            }
        };
        if !nsh_updater::version_at_least(&ver, "0.0.0") {
            return Err(Error::Archive(format!(
                "{label} dependencies.{name} version {ver:?} is invalid"
            )));
        }
        modules.push(nsh_package::LinkedNshm::new(name, ver));
    }
    Ok(modules)
}

fn parse_nsh_lock_modules(
    bytes: &[u8],
    label: &str,
    platform: Platform,
) -> Result<Vec<nsh_package::LinkedNshm>, Error> {
    let parsed: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|e| Error::Archive(format!("{label} is not valid JSON: {e}")))?;
    let packages = parsed
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| Error::Archive(format!("{label} is missing \"packages\" array")))?;
    let mut modules = Vec::new();
    for entry in packages {
        let obj = entry.as_object().ok_or_else(|| {
            Error::Archive(format!("{label} \"packages\" entries must be objects"))
        })?;
        if !target_matches_platform(obj.get("targets"), platform, label)? {
            continue;
        }
        let name = obj
            .get("module")
            .or_else(|| obj.get("name"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                Error::Archive(format!(
                    "{label} package entry is missing non-empty \"module\" or \"name\""
                ))
            })?;
        let version = obj
            .get("version")
            .and_then(serde_json::Value::as_str)
            .map(strip_version_req_prefix)
            .filter(|v| nsh_updater::version_at_least(v, "0.0.0"))
            .ok_or_else(|| {
                Error::Archive(format!(
                    "{label} package {name:?} is missing valid \"version\""
                ))
            })?;
        modules.push(nsh_package::LinkedNshm::new(name, version));
    }
    Ok(modules)
}

fn load_tree(path: &Path, expected_root: &str, platform: Platform) -> Result<LoadedTree, Error> {
    let meta = fs::metadata(path).map_err(|e| Error::io(path, e))?;
    if meta.is_dir() {
        return load_directory(path, platform);
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if name.ends_with(".zip") {
        load_zip(path, expected_root, platform)
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        load_tar_gz(path, expected_root, platform)
    } else {
        Err(Error::Archive(format!(
            "unsupported archive format for {} (expected directory, .zip, or .tar.gz)",
            path.display()
        )))
    }
}

fn load_directory(root: &Path, platform: Platform) -> Result<LoadedTree, Error> {
    let mut entries = BTreeMap::new();
    collect_dir_entries(root, root, platform, &mut entries)?;
    Ok(LoadedTree {
        root_name: None,
        entries,
        has_unix_modes: cfg!(unix),
    })
}

fn collect_dir_entries(
    base: &Path,
    dir: &Path,
    platform: Platform,
    entries: &mut BTreeMap<String, EntryMeta>,
) -> Result<(), Error> {
    for item in fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let item = item.map_err(|e| Error::io(dir, e))?;
        let path = item.path();
        let file_type = item.file_type().map_err(|e| Error::io(&path, e))?;
        if file_type.is_dir() {
            collect_dir_entries(base, &path, platform, entries)?;
        } else if file_type.is_file() {
            let rel_path = path
                .strip_prefix(base)
                .map_err(|_| Error::Archive(format!("path escaped base: {}", path.display())))?;
            let rel = path_to_posix(rel_path)?;
            let meta = item.metadata().map_err(|e| Error::io(&path, e))?;
            let mode = unix_mode_from_metadata(&meta);
            let bytes = if needs_content(&rel, platform) {
                Some(fs::read(&path).map_err(|e| Error::io(&path, e))?)
            } else {
                None
            };
            entries.insert(
                rel,
                EntryMeta {
                    size: meta.len(),
                    mode,
                    bytes,
                },
            );
        }
    }
    Ok(())
}

#[cfg(unix)]
fn unix_mode_from_metadata(meta: &fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt as _;
    Some(meta.permissions().mode())
}

#[cfg(not(unix))]
fn unix_mode_from_metadata(_meta: &fs::Metadata) -> Option<u32> {
    None
}

fn path_to_posix(rel: &Path) -> Result<String, Error> {
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            std::path::Component::Normal(seg) => {
                let text = seg.to_str().ok_or_else(|| {
                    Error::Archive(format!("non-UTF-8 path in directory: {}", rel.display()))
                })?;
                parts.push(text);
            }
            _ => {
                return Err(Error::Archive(format!(
                    "unsafe path component in directory: {}",
                    rel.display()
                )));
            }
        }
    }
    Ok(parts.join("/"))
}

fn load_zip(path: &Path, expected_root: &str, platform: Platform) -> Result<LoadedTree, Error> {
    let file = File::open(path).map_err(|e| Error::io(path, e))?;
    let mut archive = ZipArchive::new(BufReader::new(file))?;
    let mut entries = BTreeMap::new();
    let mut explicit_dirs = BTreeSet::new();
    let mut seen_roots = BTreeSet::new();
    let mut saw_unix_mode = false;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        let raw_name = entry.name()?.into_owned();
        let mode = entry.unix_mode();
        if entry.is_symlink() || mode.is_some_and(|m| (m & 0o170000) == 0o120000) {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden symlink entry {raw_name:?}",
                path.display()
            )));
        }
        if let Some(m) = mode {
            let ftype = m & 0o170000;
            if ftype != 0 && ftype != 0o100000 && ftype != 0o040000 {
                return Err(Error::Archive(format!(
                    "archive {} contains forbidden special file entry {raw_name:?} (mode 0o{m:o})",
                    path.display()
                )));
            }
        }
        let is_dir = entry.is_dir()
            || raw_name.ends_with('/')
            || raw_name.ends_with('\\')
            || mode.is_some_and(|m| (m & 0o170000) == 0o040000);
        if is_dir && entry.size() > 0 {
            return Err(Error::Archive(format!(
                "archive {} contains non-empty directory entry {raw_name:?} ({} bytes)",
                path.display(),
                entry.size()
            )));
        }
        let Some((root_seg, rel_opt)) = normalize_archive_entry_path(&raw_name, is_dir)? else {
            continue;
        };
        seen_roots.insert(root_seg.clone());
        if root_seg != expected_root {
            return Err(Error::Archive(format!(
                "archive {} contains unexpected top-level entry {root_seg:?} (expected single root {expected_root:?})",
                path.display()
            )));
        }
        let Some(rel) = rel_opt else {
            continue;
        };
        if is_dir {
            explicit_dirs.insert(rel);
            continue;
        }
        if entries.contains_key(&rel) {
            return Err(Error::Archive(format!(
                "archive {} contains duplicate file entry {rel:?}",
                path.display()
            )));
        }
        if mode.is_some() {
            saw_unix_mode = true;
        }
        let bytes = if needs_content(&rel, platform) {
            let mut buf = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));
            entry
                .read_to_end(&mut buf)
                .map_err(|e| Error::io(path, e))?;
            Some(buf)
        } else {
            None
        };
        entries.insert(
            rel,
            EntryMeta {
                size: entry.size(),
                mode,
                bytes,
            },
        );
    }

    if seen_roots.len() != 1 || !seen_roots.contains(expected_root) {
        return Err(Error::Archive(format!(
            "archive {} must contain exactly one top-level directory {expected_root:?}, found {:?}",
            path.display(),
            seen_roots
        )));
    }
    check_file_dir_conflicts(path, platform, &entries, &explicit_dirs)?;

    Ok(LoadedTree {
        root_name: Some(expected_root.to_owned()),
        entries,
        has_unix_modes: saw_unix_mode && platform != Platform::WindowsX86_64,
    })
}

fn load_tar_gz(path: &Path, expected_root: &str, platform: Platform) -> Result<LoadedTree, Error> {
    let file = File::open(path).map_err(|e| Error::io(path, e))?;
    let mut archive = TarArchive::new(GzDecoder::new(BufReader::new(file)));
    let mut entries = BTreeMap::new();
    let mut explicit_dirs = BTreeSet::new();
    let mut seen_roots = BTreeSet::new();

    for entry_res in archive.entries().map_err(|e| Error::io(path, e))? {
        let mut entry = entry_res.map_err(|e| Error::io(path, e))?;
        let entry_type = entry.header().entry_type();
        let raw_path = entry
            .path()
            .map_err(|e| Error::io(path, e))?
            .to_str()
            .ok_or_else(|| Error::Archive(format!("non-UTF-8 entry in {}", path.display())))?
            .to_owned();
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden link entry {raw_path:?}",
                path.display()
            )));
        }
        if !entry_type.is_file() && !entry_type.is_dir() {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden special entry {raw_path:?} ({entry_type:?})",
                path.display()
            )));
        }
        let is_dir = entry_type.is_dir();
        if is_dir && entry.size() != 0 {
            return Err(Error::Archive(format!(
                "archive {} contains non-empty directory entry {raw_path:?} ({} bytes)",
                path.display(),
                entry.size()
            )));
        }
        let Some((root_seg, rel_opt)) = normalize_archive_entry_path(&raw_path, is_dir)? else {
            continue;
        };
        seen_roots.insert(root_seg.clone());
        if root_seg != expected_root {
            return Err(Error::Archive(format!(
                "archive {} contains unexpected top-level entry {root_seg:?} (expected single root {expected_root:?})",
                path.display()
            )));
        }
        let Some(rel) = rel_opt else {
            continue;
        };
        if is_dir {
            explicit_dirs.insert(rel);
            continue;
        }
        if entries.contains_key(&rel) {
            return Err(Error::Archive(format!(
                "archive {} contains duplicate file entry {rel:?}",
                path.display()
            )));
        }
        let size = entry.size();
        let mode = entry.header().mode().ok();
        let bytes = if needs_content(&rel, platform) {
            let mut buf = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
            entry
                .read_to_end(&mut buf)
                .map_err(|e| Error::io(path, e))?;
            Some(buf)
        } else {
            None
        };
        entries.insert(rel, EntryMeta { size, mode, bytes });
    }

    if seen_roots.len() != 1 || !seen_roots.contains(expected_root) {
        return Err(Error::Archive(format!(
            "archive {} must contain exactly one top-level directory {expected_root:?}, found {:?}",
            path.display(),
            seen_roots
        )));
    }
    check_file_dir_conflicts(path, platform, &entries, &explicit_dirs)?;

    Ok(LoadedTree {
        root_name: Some(expected_root.to_owned()),
        entries,
        has_unix_modes: true,
    })
}

fn check_file_dir_conflicts(
    path: &Path,
    platform: Platform,
    entries: &BTreeMap<String, EntryMeta>,
    explicit_dirs: &BTreeSet<String>,
) -> Result<(), Error> {
    let case_insensitive = matches!(
        platform,
        Platform::WindowsX86_64 | Platform::MacosAarch64 | Platform::MacosX86_64
    );
    let norm = |s: &str| {
        if case_insensitive {
            s.to_lowercase()
        } else {
            s.to_owned()
        }
    };

    let mut seen_files: BTreeSet<String> = BTreeSet::new();
    let mut dir_paths: BTreeSet<String> = BTreeSet::new();
    for dir in explicit_dirs {
        dir_paths.insert(norm(dir));
        let mut cur = dir.as_str();
        while let Some((parent, _)) = cur.rsplit_once('/') {
            dir_paths.insert(norm(parent));
            cur = parent;
        }
    }
    for file in entries.keys() {
        let key = norm(file);
        if !seen_files.insert(key) {
            return Err(Error::Archive(format!(
                "archive {} has case-insensitive duplicate file path at {file:?}",
                path.display()
            )));
        }
        let mut cur = file.as_str();
        while let Some((parent, _)) = cur.rsplit_once('/') {
            dir_paths.insert(norm(parent));
            cur = parent;
        }
    }
    for file in entries.keys() {
        if dir_paths.contains(&norm(file)) {
            return Err(Error::Archive(format!(
                "archive {} has file/directory path conflict at {file:?}",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Normalizes an archive entry path, rejects absolute paths, Windows drive
/// prefixes, and `..` traversal, and splits off the top-level directory name.
/// Returns `Ok(None)` only for a benign `.` directory marker.
pub(crate) fn normalize_archive_entry_path(
    raw: &str,
    is_dir: bool,
) -> Result<Option<(String, Option<String>)>, Error> {
    if raw.is_empty() {
        return Err(Error::Archive("archive contains empty entry name".into()));
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(Error::Archive(format!(
            "archive entry {raw:?} uses an absolute path"
        )));
    }
    let normalized = raw.replace('\\', "/");

    let trimmed = normalized.trim_end_matches('/');
    let mut parts = Vec::new();
    for seg in trimmed.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                return Err(Error::Archive(format!(
                    "archive entry {raw:?} contains path traversal (..)"
                )));
            }
            other
                if other.len() >= 2
                    && other.as_bytes()[0].is_ascii_alphabetic()
                    && other.as_bytes()[1] == b':' =>
            {
                return Err(Error::Archive(format!(
                    "archive entry {raw:?} contains a Windows drive prefix"
                )));
            }
            other => parts.push(other),
        }
    }

    if parts.is_empty() {
        if is_dir {
            return Ok(None);
        }
        return Err(Error::Archive(format!(
            "archive entry {raw:?} resolves to an empty path"
        )));
    }

    let root = parts[0].to_owned();
    if parts.len() == 1 {
        if is_dir {
            return Ok(Some((root, None)));
        }
        return Err(Error::Archive(format!(
            "archive contains top-level file {raw:?} outside the application directory"
        )));
    }

    Ok(Some((root, Some(parts[1..].join("/")))))
}
