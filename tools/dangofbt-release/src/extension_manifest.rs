//! Signed NSH extension feed generation (`build-extension-manifest`) and
//! offline extension feed verification (`verify-extension-feed`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use nsh_package::ApiVersion;
use nsh_updater::{
    Config, Extensions, HostProfile, LinkedNshm, Manifest, NotesFile, PackageAsset, PackageSource,
    open_notes, sign, verify,
};

use crate::delta::replace_file;
use crate::manifest::{
    StagingDir, read_non_empty_utf8, validate_locale_tag, validate_package_roots,
    verify_local_file_digest,
};
use crate::{
    Error, derive_public_key, is_valid_sha256_hex, sha256_hex, validate_https_url,
    validate_public_key,
};

const SHA256SUMS_FILENAME: &str = "SHA256SUMS.txt";

/// Options for [`build_extension_manifest`].
#[derive(Clone)]
pub struct BuildExtensionManifestOptions {
    /// Signed extension `.nshpkg` file verified against `extension_roots`.
    pub package: PathBuf,
    /// Optional expected extension ID (defaults to the verified package header ID).
    pub expected_id: Option<String>,
    /// Expected host application identifier (e.g. `dev.dangovr.dangofbt`).
    pub expected_host: String,
    /// Optional host extension API version (`MAJOR.MINOR`, e.g. `2.0`).
    pub expected_api: Option<String>,
    /// Trusted extension `.nshpkg` root public keys (base64, at least one).
    pub extension_roots: Vec<String>,
    /// Base HTTPS URL for this extension's feed root (e.g.
    /// `https://updates.dangovr.dev/dangofbt/extensions/<id>`).
    pub base_url: String,
    /// Optional default English release notes Markdown file.
    pub notes_path: Option<PathBuf>,
    /// Optional additional `(locale, file_path)` localized notes pairs.
    pub localized_notes: Vec<(String, PathBuf)>,
    /// Base64-encoded Ed25519 manifest signing seed (`DANGOFBT_UPDATER_SECRET_KEY`).
    pub secret_key: String,
    /// Expected Ed25519 manifest signing public key (base64).
    pub expected_public_key: String,
    /// Output directory where `latest.json`, `latest.json.sig`,
    /// `v<version>/<id>-<version>.nshpkg`, and `SHA256SUMS.txt` are written.
    pub out_dir: PathBuf,
}

impl fmt::Debug for BuildExtensionManifestOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuildExtensionManifestOptions")
            .field("package", &self.package)
            .field("expected_id", &self.expected_id)
            .field("expected_host", &self.expected_host)
            .field("expected_api", &self.expected_api)
            .field("extension_roots", &self.extension_roots)
            .field("base_url", &self.base_url)
            .field("notes_path", &self.notes_path)
            .field("localized_notes", &self.localized_notes)
            .field("secret_key", &"<redacted>")
            .field("expected_public_key", &self.expected_public_key)
            .field("out_dir", &self.out_dir)
            .finish()
    }
}

/// Summary returned by [`build_extension_manifest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildExtensionManifestReport {
    /// Verified extension identifier.
    pub id: String,
    /// Verified extension version.
    pub version: String,
    /// Verified extension build number.
    pub build: u64,
    /// Verified host application identifier.
    pub host: String,
    /// Verified extension API version (`MAJOR.MINOR`).
    pub api: String,
    /// Path to the written `latest.json`.
    pub manifest_path: PathBuf,
    /// Path to the written `latest.json.sig`.
    pub signature_path: PathBuf,
    /// Path to the staged versioned `.nshpkg`.
    pub package_path: PathBuf,
    /// Path to the written `SHA256SUMS.txt`.
    pub checksums_path: PathBuf,
    /// Paths to written localized notes files.
    pub localized_notes_paths: Vec<PathBuf>,
    /// SHA-256 digest of the exact signed `latest.json` bytes.
    pub manifest_sha256: String,
}

/// Options for [`verify_extension_feed`].
#[derive(Debug, Clone)]
pub struct VerifyExtensionFeedOptions {
    /// Directory containing `latest.json`, `latest.json.sig`, `SHA256SUMS.txt`,
    /// and `v<version>/<id>-<version>.nshpkg`.
    pub feed_dir: PathBuf,
    /// Expected extension identifier.
    pub expected_id: String,
    /// Expected host application identifier.
    pub expected_host: String,
    /// Optional host extension API version (`MAJOR.MINOR`).
    pub expected_api: Option<String>,
    /// Expected Ed25519 manifest public key (base64).
    pub expected_public_key: String,
    /// Trusted extension `.nshpkg` root public keys (base64, at least one).
    pub extension_roots: Vec<String>,
    /// Optional expected extension version string.
    pub expected_version: Option<String>,
}

/// Summary returned by [`verify_extension_feed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyExtensionFeedReport {
    /// Verified extension identifier.
    pub id: String,
    /// Verified extension version.
    pub version: String,
    /// Verified extension build number.
    pub build: u64,
    /// Verified host application identifier.
    pub host: String,
    /// Verified extension API version (`MAJOR.MINOR`).
    pub api: String,
    /// Verified localized notes locales.
    pub localized_locales: Vec<String>,
    /// Number of checksummed files verified in `SHA256SUMS.txt`.
    pub verified_files: usize,
}

/// Builds, signs, stages, and self-verifies an NSH extension update feed
/// (`latest.json`, `latest.json.sig`, `v<version>/<id>-<version>.nshpkg`, and
/// `SHA256SUMS.txt`).
pub fn build_extension_manifest(
    opts: &BuildExtensionManifestOptions,
) -> Result<BuildExtensionManifestReport, Error> {
    if opts.expected_host.trim().is_empty() {
        return Err(Error::Manifest("expected-host must not be empty".into()));
    }
    let validated_roots = validate_extension_roots(&opts.extension_roots)?;
    let expected_api = opts
        .expected_api
        .as_deref()
        .map(parse_api_version)
        .transpose()?;

    let base_url = opts.base_url.trim().trim_end_matches('/');
    validate_https_url(base_url, "base-url")?;
    if base_url.contains(['?', '#', '\\']) {
        return Err(Error::Manifest(format!(
            "base-url {base_url:?} must not contain query parameters, fragments, or backslashes"
        )));
    }

    let expected_pk = validate_public_key(&opts.expected_public_key)?;
    let derived_pk = derive_public_key(&opts.secret_key)?;
    if derived_pk != expected_pk {
        return Err(Error::Manifest(format!(
            "signing secret key derives public key {derived_pk:?}, which does not match --expected-public-key {expected_pk:?}"
        )));
    }

    let pkg_bytes = fs::read(&opts.package).map_err(|e| Error::io(&opts.package, e))?;
    if pkg_bytes.is_empty() {
        return Err(Error::Manifest(format!(
            "extension package {} is empty",
            opts.package.display()
        )));
    }
    let (verified_pkg, verified_ext) = verify_extension_package_against_roots(
        &pkg_bytes,
        &validated_roots,
        opts.expected_id.as_deref(),
        &opts.expected_host,
        expected_api,
    )?;

    let ext_id = &verified_pkg.app.id;
    let ext_version = &verified_pkg.app.version;
    let ext_build = verified_pkg.app.build;
    validate_safe_path_token(ext_id, "extension id")?;
    validate_safe_path_token(ext_version, "extension version")?;
    if ext_build == 0 {
        return Err(Error::Manifest(
            "extension package build number must be >= 1".into(),
        ));
    }

    let default_notes = match &opts.notes_path {
        Some(path) => read_non_empty_utf8(path, "extension release notes")?,
        None => format!("Official DangoFBT extension {ext_id} v{ext_version}"),
    };

    let version_dir = format!("v{ext_version}");
    let pkg_filename = format!("{ext_id}-{ext_version}.nshpkg");
    let pkg_rel = format!("{version_dir}/{pkg_filename}");
    let pkg_url = format!("{base_url}/{pkg_rel}");
    validate_https_url(&pkg_url, "package.url")?;

    let mut seen_locales = BTreeSet::new();
    let mut staged_localized = Vec::with_capacity(opts.localized_notes.len());
    for (locale, path) in &opts.localized_notes {
        validate_locale_tag(locale)?;
        let lower = locale.to_ascii_lowercase();
        if !seen_locales.insert(lower) {
            return Err(Error::Manifest(format!(
                "duplicate localized notes locale {locale:?}"
            )));
        }
        let body = read_non_empty_utf8(path, &format!("localized notes ({locale})"))?;
        let rel = format!("{version_dir}/notes.{locale}.md");
        let file_bytes = format!("{body}\n").into_bytes();
        let digest = sha256_hex(&file_bytes);
        let url = format!("{base_url}/{rel}");
        validate_https_url(&url, &format!("localizedNotes.{locale}.url"))?;
        staged_localized.push((locale.clone(), rel, file_bytes, url, digest));
    }

    let mut stage = StagingDir::new(&opts.out_dir)?;
    let staged_version_dir = stage.path().join(&version_dir);
    fs::create_dir_all(&staged_version_dir).map_err(|e| Error::io(&staged_version_dir, e))?;

    let staged_pkg_path = stage.path().join(&pkg_rel);
    fs::write(&staged_pkg_path, &pkg_bytes).map_err(|e| Error::io(&staged_pkg_path, e))?;

    let mut localized_notes_map = BTreeMap::new();
    let mut localized_notes_paths = Vec::with_capacity(staged_localized.len());
    let mut staged_files = BTreeMap::<String, Vec<u8>>::new();
    staged_files.insert(pkg_rel.clone(), pkg_bytes.clone());

    for (locale, rel, file_bytes, url, digest) in staged_localized {
        let staged_dest = stage.path().join(&rel);
        fs::write(&staged_dest, &file_bytes).map_err(|e| Error::io(&staged_dest, e))?;
        let mut notes_file = NotesFile::default();
        notes_file.url = url;
        notes_file.sha256 = digest;
        localized_notes_map.insert(locale, notes_file);
        localized_notes_paths.push(opts.out_dir.join(&rel));
        staged_files.insert(rel, file_bytes);
    }

    let header = nsh_package::verify_signature(&pkg_bytes)?;
    let mut pkg_asset = PackageAsset::default();
    pkg_asset.version = ext_version.clone();
    pkg_asset.build = ext_build;
    pkg_asset.url = pkg_url;
    pkg_asset.sha256 = sha256_hex(&pkg_bytes);
    pkg_asset.size = Some(pkg_bytes.len() as u64);
    pkg_asset.min_runtime = verified_pkg
        .requirements
        .min_runtime
        .clone()
        .unwrap_or_else(|| header.min_runtime().to_owned());
    pkg_asset.requires = verified_pkg.requirements.requires.clone();
    pkg_asset.parts = verified_pkg.requirements.parts.clone();

    let mut manifest = Manifest::default();
    manifest.id = ext_id.clone();
    manifest.version = ext_version.clone();
    manifest.notes = Some(default_notes);
    manifest.localized_notes = localized_notes_map;
    manifest.platforms = BTreeMap::new();
    manifest.package = Some(pkg_asset);

    let staged_manifest_path = stage.path().join(nsh_updater::MANIFEST);
    let staged_sig_path = stage.path().join(nsh_updater::SIGNATURE);
    let mut manifest_bytes =
        serde_json::to_vec_pretty(&manifest).map_err(|e| Error::json(&staged_manifest_path, e))?;
    manifest_bytes.push(b'\n');

    let sig = sign(&opts.secret_key, &manifest_bytes)?;
    let sig_bytes = format!("{sig}\n").into_bytes();

    fs::write(&staged_manifest_path, &manifest_bytes)
        .map_err(|e| Error::io(&staged_manifest_path, e))?;
    fs::write(&staged_sig_path, &sig_bytes).map_err(|e| Error::io(&staged_sig_path, e))?;

    staged_files.insert(nsh_updater::MANIFEST.to_owned(), manifest_bytes.clone());
    staged_files.insert(nsh_updater::SIGNATURE.to_owned(), sig_bytes);

    let mut sums_text = String::new();
    for (rel, bytes) in &staged_files {
        let digest = sha256_hex(bytes);
        sums_text.push_str(&format!("{digest}  {rel}\n"));
    }
    let staged_sums_path = stage.path().join(SHA256SUMS_FILENAME);
    fs::write(&staged_sums_path, sums_text.as_bytes())
        .map_err(|e| Error::io(&staged_sums_path, e))?;

    // Immediately verify the staged extension feed before publishing anything into `out_dir`.
    verify_extension_feed(&VerifyExtensionFeedOptions {
        feed_dir: stage.path().to_path_buf(),
        expected_id: ext_id.clone(),
        expected_host: opts.expected_host.clone(),
        expected_api: opts.expected_api.clone(),
        expected_public_key: expected_pk,
        extension_roots: validated_roots,
        expected_version: Some(ext_version.clone()),
    })?;

    // Refuse to overwrite existing immutable versioned files (v<version>/*) with different bytes,
    // while allowing idempotent reruns when bytes are identical.
    let version_prefix = format!("{version_dir}/");
    let mut identical_versioned = BTreeSet::new();
    for (rel, new_bytes) in &staged_files {
        if !rel.starts_with(&version_prefix) {
            continue;
        }
        let dest = opts.out_dir.join(rel);
        match fs::symlink_metadata(&dest) {
            Ok(meta) if !meta.is_file() => {
                return Err(Error::Validation(format!(
                    "refusing to overwrite non-regular immutable versioned path {}",
                    dest.display()
                )));
            }
            Ok(_) => {
                let existing = fs::read(&dest).map_err(|e| Error::io(&dest, e))?;
                if existing != *new_bytes {
                    return Err(Error::Validation(format!(
                        "refusing to overwrite immutable versioned file {} with different bytes; bump the extension version instead",
                        dest.display()
                    )));
                }
                identical_versioned.insert(rel.clone());
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(Error::io(&dest, err)),
        }
    }

    // Publish versioned files first, then latest.json, latest.json.sig, and SHA256SUMS.txt.
    let out_version_dir = opts.out_dir.join(&version_dir);
    fs::create_dir_all(&out_version_dir).map_err(|e| Error::io(&out_version_dir, e))?;
    for rel in staged_files.keys() {
        if rel == nsh_updater::MANIFEST
            || rel == nsh_updater::SIGNATURE
            || identical_versioned.contains(rel)
        {
            continue;
        }
        replace_file(&stage.path().join(rel), &opts.out_dir.join(rel))?;
    }
    let manifest_path = opts.out_dir.join(nsh_updater::MANIFEST);
    let signature_path = opts.out_dir.join(nsh_updater::SIGNATURE);
    let checksums_path = opts.out_dir.join(SHA256SUMS_FILENAME);
    replace_file(&staged_manifest_path, &manifest_path)?;
    replace_file(&staged_sig_path, &signature_path)?;
    replace_file(&staged_sums_path, &checksums_path)?;
    stage.mark_published();

    Ok(BuildExtensionManifestReport {
        id: ext_id.clone(),
        version: ext_version.clone(),
        build: ext_build,
        host: verified_ext.host,
        api: verified_ext.api.to_string(),
        manifest_path,
        signature_path,
        package_path: opts.out_dir.join(&pkg_rel),
        checksums_path,
        localized_notes_paths,
        manifest_sha256: sha256_hex(&manifest_bytes),
    })
}

/// Verifies a staged extension feed directory (`latest.json`, `latest.json.sig`,
/// `v<version>/<id>-<version>.nshpkg`, localized notes, `SHA256SUMS.txt`,
/// `TrustStore` signature chain, and `Config::check_extension` simulation).
pub fn verify_extension_feed(
    opts: &VerifyExtensionFeedOptions,
) -> Result<VerifyExtensionFeedReport, Error> {
    if opts.expected_id.trim().is_empty() {
        return Err(Error::Manifest("expected-id must not be empty".into()));
    }
    if opts.expected_host.trim().is_empty() {
        return Err(Error::Manifest("expected-host must not be empty".into()));
    }
    let expected_pk = validate_public_key(&opts.expected_public_key)?;
    let validated_roots = validate_extension_roots(&opts.extension_roots)?;
    let expected_api = opts
        .expected_api
        .as_deref()
        .map(parse_api_version)
        .transpose()?;

    let manifest_path = opts.feed_dir.join(nsh_updater::MANIFEST);
    let sig_path = opts.feed_dir.join(nsh_updater::SIGNATURE);
    let manifest_bytes = fs::read(&manifest_path).map_err(|e| Error::io(&manifest_path, e))?;
    let sig_bytes = fs::read(&sig_path).map_err(|e| Error::io(&sig_path, e))?;

    verify(&expected_pk, &manifest_bytes, &sig_bytes)?;

    let manifest: Manifest =
        serde_json::from_slice(&manifest_bytes).map_err(|e| Error::json(&manifest_path, e))?;
    if manifest.id != opts.expected_id {
        return Err(Error::Manifest(format!(
            "extension manifest id {:?} does not match expected {:?}",
            manifest.id, opts.expected_id
        )));
    }
    if !manifest.platforms.is_empty() {
        return Err(Error::Manifest(
            "extension manifest must have an empty \"platforms\" map".into(),
        ));
    }
    let pkg = manifest.package.as_ref().ok_or_else(|| {
        Error::Manifest("extension manifest is missing required \"package\" entry".into())
    })?;
    if pkg.version != manifest.version {
        return Err(Error::Manifest(format!(
            "extension manifest version {:?} does not match package.version {:?}",
            manifest.version, pkg.version
        )));
    }
    if let Some(expected_ver) = &opts.expected_version
        && expected_ver != &manifest.version
    {
        return Err(Error::Manifest(format!(
            "extension manifest version {:?} does not match expected {expected_ver:?}",
            manifest.version
        )));
    }
    validate_safe_path_token(&manifest.id, "extension id")?;
    validate_safe_path_token(&manifest.version, "extension version")?;
    if pkg.build == 0 {
        return Err(Error::Manifest(
            "extension package.build must be >= 1".into(),
        ));
    }
    if !is_valid_sha256_hex(&pkg.sha256) {
        return Err(Error::Manifest(format!(
            "extension package.sha256 {:?} is not a valid 64-hex digest",
            pkg.sha256
        )));
    }
    let expected_size = pkg.size.filter(|&s| s > 0).ok_or_else(|| {
        Error::Manifest("extension package.size must be a positive integer".into())
    })?;
    if !nsh_updater::version_at_least(&pkg.min_runtime, "0.0.0") {
        return Err(Error::Manifest(format!(
            "extension package.minRuntime {:?} is not a valid runtime version",
            pkg.min_runtime
        )));
    }

    validate_https_url(&pkg.url, "package.url")?;
    let expected_pkg_rel = format!("v{}/{}-{}.nshpkg", pkg.version, manifest.id, pkg.version);
    let feed_base_url = pkg
        .url
        .strip_suffix(&format!("/{expected_pkg_rel}"))
        .ok_or_else(|| {
            Error::Manifest(format!(
                "extension package.url {:?} must end with \"/{expected_pkg_rel}\"",
                pkg.url
            ))
        })?;
    let manifest_feed_url = format!("{feed_base_url}/{}", nsh_updater::MANIFEST);
    validate_https_url(&manifest_feed_url, "extension feed URL")?;

    let pkg_path = opts.feed_dir.join(&expected_pkg_rel);
    verify_local_file_digest(&pkg_path, &pkg.sha256, expected_size)?;
    let pkg_bytes = fs::read(&pkg_path).map_err(|e| Error::io(&pkg_path, e))?;

    let (verified_pkg, verified_ext) = verify_extension_package_against_roots(
        &pkg_bytes,
        &validated_roots,
        Some(&opts.expected_id),
        &opts.expected_host,
        expected_api,
    )?;
    if verified_pkg.app.version != pkg.version || verified_pkg.app.build != pkg.build {
        return Err(Error::Manifest(format!(
            "local extension package {} header ({} build {}) does not match manifest ({} build {})",
            pkg_path.display(),
            verified_pkg.app.version,
            verified_pkg.app.build,
            pkg.version,
            pkg.build
        )));
    }
    if verified_pkg.requirements != pkg.requirements() {
        return Err(Error::Manifest(format!(
            "local extension package {} requirements do not match manifest package entry",
            pkg_path.display()
        )));
    }

    // Simulate a real NSH client Config::extension_feed + Config::check_extension.
    let mut sim_config = Config::default();
    sim_config.id = opts.expected_host.clone();
    sim_config.version = "0.0.0".to_owned();
    sim_config.public_key = Some(expected_pk);
    let mut ext_cfg = Extensions::default();
    ext_cfg.api = expected_api.unwrap_or(verified_ext.api);
    ext_cfg.roots = validated_roots;
    ext_cfg.source = Some(PackageSource::Runtime);
    sim_config.extensions = Some(ext_cfg);
    sim_config.validate()?;

    let feed = sim_config.extension_feed(&manifest_feed_url)?;
    let sim_host = host_profile_for_requirements(&verified_pkg.requirements);
    let offered = feed
        .check_extension(
            &manifest.id,
            &manifest_bytes,
            Some(&sig_bytes),
            pkg.build.saturating_sub(1),
            &sim_host,
        )?
        .ok_or_else(|| {
            Error::Manifest(format!(
                "Config::check_extension simulation did not offer extension {:?} build {}",
                manifest.id, pkg.build
            ))
        })?;
    if offered.version != pkg.version
        || offered.build != pkg.build
        || offered.url != pkg.url
        || offered.sha256 != pkg.sha256
        || offered.size != pkg.size
    {
        return Err(Error::Manifest(format!(
            "Config::check_extension result mismatch for extension {:?}",
            manifest.id
        )));
    }
    if feed
        .check_extension(
            &manifest.id,
            &manifest_bytes,
            Some(&sig_bytes),
            pkg.build,
            &sim_host,
        )?
        .is_some()
    {
        return Err(Error::Manifest(format!(
            "Config::check_extension unexpectedly offered extension {:?} at the same build {}",
            manifest.id, pkg.build
        )));
    }

    let mut expected_checksummed = BTreeSet::new();
    expected_checksummed.insert(nsh_updater::MANIFEST.to_owned());
    expected_checksummed.insert(nsh_updater::SIGNATURE.to_owned());
    expected_checksummed.insert(expected_pkg_rel);

    let mut localized_locales = Vec::with_capacity(manifest.localized_notes.len());
    for (locale, notes_file) in &manifest.localized_notes {
        validate_locale_tag(locale)?;
        validate_https_url(&notes_file.url, &format!("localizedNotes.{locale}.url"))?;
        let rel = format!("v{}/notes.{locale}.md", pkg.version);
        let expected_url = format!("{feed_base_url}/{rel}");
        if notes_file.url != expected_url {
            return Err(Error::Manifest(format!(
                "localizedNotes.{locale}.url {:?} does not match expected {expected_url:?}",
                notes_file.url
            )));
        }
        let notes_path = opts.feed_dir.join(&rel);
        let bytes = fs::read(&notes_path).map_err(|e| Error::io(&notes_path, e))?;
        let text = open_notes(notes_file, bytes)?;
        if text.trim().is_empty() {
            return Err(Error::Manifest(format!(
                "localized notes file {} is empty",
                notes_path.display()
            )));
        }
        expected_checksummed.insert(rel);
        localized_locales.push(locale.clone());
    }

    let sums_path = opts.feed_dir.join(SHA256SUMS_FILENAME);
    let sums_text = fs::read_to_string(&sums_path).map_err(|e| Error::io(&sums_path, e))?;
    let mut actual_sums = BTreeMap::<String, String>::new();
    for line in sums_text.lines() {
        let Some((digest, rel)) = line.split_once("  ") else {
            return Err(Error::Manifest(format!(
                "malformed SHA256SUMS.txt line in {}: {line:?}",
                sums_path.display()
            )));
        };
        if !is_valid_sha256_hex(digest) {
            return Err(Error::Manifest(format!(
                "invalid SHA-256 digest in {}: {digest:?}",
                sums_path.display()
            )));
        }
        if actual_sums
            .insert(rel.to_owned(), digest.to_ascii_lowercase())
            .is_some()
        {
            return Err(Error::Manifest(format!(
                "duplicate SHA256SUMS.txt entry {rel:?} in {}",
                sums_path.display()
            )));
        }
    }

    let actual_keys: BTreeSet<String> = actual_sums.keys().cloned().collect();
    if actual_keys != expected_checksummed {
        return Err(Error::Manifest(format!(
            "SHA256SUMS.txt entries {actual_keys:?} differ from expected extension feed files {expected_checksummed:?}"
        )));
    }
    for (rel, expected_sha) in &actual_sums {
        let file_path = opts.feed_dir.join(rel);
        let meta = fs::metadata(&file_path).map_err(|e| Error::io(&file_path, e))?;
        verify_local_file_digest(&file_path, expected_sha, meta.len())?;
    }

    Ok(VerifyExtensionFeedReport {
        id: manifest.id,
        version: manifest.version,
        build: pkg.build,
        host: verified_ext.host,
        api: verified_ext.api.to_string(),
        localized_locales,
        verified_files: actual_sums.len(),
    })
}

fn validate_extension_roots(roots: &[String]) -> Result<Vec<String>, Error> {
    if roots.is_empty() {
        return Err(Error::InvalidArgument(
            "at least one --extension-root <base64> is required".into(),
        ));
    }
    validate_package_roots(roots)
}

fn parse_api_version(raw: &str) -> Result<ApiVersion, Error> {
    ApiVersion::from_str(raw.trim())
        .map_err(|e| Error::InvalidArgument(format!("--expected-api: {e}")))
}

fn validate_safe_path_token(value: &str, label: &str) -> Result<(), Error> {
    let ok = !value.is_empty()
        && value != "."
        && value != ".."
        && !value.contains("..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'));
    if !ok {
        return Err(Error::Manifest(format!(
            "unsafe {label} {value:?} for extension feed paths"
        )));
    }
    Ok(())
}

fn verify_extension_package_against_roots(
    pkg_bytes: &[u8],
    roots: &[String],
    expected_id: Option<&str>,
    expected_host: &str,
    expected_api: Option<ApiVersion>,
) -> Result<(nsh_package::VerifiedPackage, nsh_package::Extension), Error> {
    let mut store = nsh_package::TrustStore::new();
    for root in roots {
        let pk = nsh_package::PublicKey::from_base64(root)?;
        store.add_root(pk);
    }
    let verified = store.verify(pkg_bytes, "")?;
    let Some(ext) = verified.extension.clone() else {
        return Err(Error::Manifest(
            "expected an extension .nshpkg (with extension metadata), got an app package".into(),
        ));
    };
    if let Some(id) = expected_id
        && verified.app.id != id
    {
        return Err(Error::Manifest(format!(
            "verified extension package id {:?} does not match expected {id:?}",
            verified.app.id
        )));
    }
    if ext.host != expected_host {
        return Err(Error::Manifest(format!(
            "verified extension host {:?} does not match expected host {expected_host:?}",
            ext.host
        )));
    }
    if let Some(host_api) = expected_api
        && !host_api.accepts(ext.api)
    {
        return Err(Error::Manifest(format!(
            "verified extension API {} is incompatible with host API {host_api}",
            ext.api
        )));
    }
    Ok((verified, ext))
}

fn host_profile_for_requirements(reqs: &nsh_package::Requirements) -> HostProfile {
    let runtime = match reqs.min_runtime.as_deref() {
        Some(min) if !nsh_updater::version_at_least(nsh_package::RUNTIME_VERSION, min) => min,
        _ => nsh_package::RUNTIME_VERSION,
    };
    let mut host = HostProfile::new(runtime);
    for (name, req) in &reqs.requires {
        host = host.link(LinkedNshm::new(name, &req.version));
    }
    for part in &reqs.parts {
        host = host.part(part);
    }
    host
}
