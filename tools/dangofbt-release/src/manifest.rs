//! Signed NSH update manifest generation (`build-manifest`) and offline feed
//! verification (`verify-feed`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use nsh_updater::{Asset, Config, Manifest, NotesFile, open_notes, sign, verify};

use crate::{
    CalVer, Channel, Error, InspectArchiveOptions, Platform, derive_public_key, inspect_archive,
    sha256_file, sha256_hex, validate_build_number, validate_https_url, validate_public_key,
};

const DESKTOP_PLATFORMS: [&str; 5] = [
    "windows-x86_64",
    "windows-x86_64-setup",
    "linux-x86_64",
    "macos-aarch64",
    "macos-x86_64",
];

const MOBILE_LINK_PLATFORMS: [&str; 3] = ["android", "ios", "harmonyos"];

/// Options for [`build_manifest`].
#[derive(Clone)]
pub struct BuildManifestOptions {
    /// Application identifier (e.g. `dev.dangovr.dangofbt`).
    pub id: String,
    /// Release version (`YY.M.PATCH[-beta.N]`).
    pub version: String,
    /// Target channel (`beta` or `stable`).
    pub channel: Channel,
    /// Immutable HTTPS base URL for this version's assets and notes.
    pub base_url: String,
    /// Path to default English release notes Markdown file.
    pub notes_path: PathBuf,
    /// Additional `(locale, file_path)` localized notes pairs.
    pub localized_notes: Vec<(String, PathBuf)>,
    /// Downloadable `(platform, file_path)` release assets.
    pub assets: Vec<(String, PathBuf)>,
    /// External store or download-page `(platform, https_url)` links (mobile/store platforms only).
    pub links: Vec<(String, String)>,
    /// Base64-encoded Ed25519 signing seed (`nsh keygen`'s `.secret`).
    pub secret_key: String,
    /// Expected Ed25519 public key (base64); must match the key derived from `secret_key`.
    pub expected_public_key: String,
    /// Optional successor Ed25519 public key embedded inside the release archives during a planned
    /// key rotation bridge release. Defaults to `expected_public_key`.
    pub embedded_public_key: Option<String>,
    /// Platforms that must be present in the final manifest.
    pub require_platforms: Vec<String>,
    /// Output directory where `latest.json`, `latest.json.sig`, and `notes.<locale>.md` are written.
    pub out_dir: PathBuf,
    /// Optional build number verified during archive inspection.
    pub expected_build: Option<u64>,
    /// Skip inspecting `.zip`/`.tar.gz` archives before signing (defaults to `false`).
    pub skip_archive_inspect: bool,
}

impl fmt::Debug for BuildManifestOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuildManifestOptions")
            .field("id", &self.id)
            .field("version", &self.version)
            .field("channel", &self.channel)
            .field("base_url", &self.base_url)
            .field("notes_path", &self.notes_path)
            .field("localized_notes", &self.localized_notes)
            .field("assets", &self.assets)
            .field("links", &self.links)
            .field("secret_key", &"<redacted>")
            .field("expected_public_key", &self.expected_public_key)
            .field("embedded_public_key", &self.embedded_public_key)
            .field("require_platforms", &self.require_platforms)
            .field("out_dir", &self.out_dir)
            .field("expected_build", &self.expected_build)
            .field("skip_archive_inspect", &self.skip_archive_inspect)
            .finish()
    }
}

/// Summary returned by [`build_manifest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildManifestReport {
    /// Path to the written `latest.json`.
    pub manifest_path: PathBuf,
    /// Path to the written `latest.json.sig`.
    pub signature_path: PathBuf,
    /// Paths to written `notes.<locale>.md` files.
    pub localized_notes_paths: Vec<PathBuf>,
    /// Platform keys included in `latest.json`.
    pub platforms: Vec<String>,
    /// SHA-256 digest of the exact signed `latest.json` bytes.
    pub manifest_sha256: String,
}

/// Options for [`verify_feed`].
#[derive(Debug, Clone)]
pub struct VerifyFeedOptions {
    /// Directory containing `latest.json`, `latest.json.sig`, and any `notes.<locale>.md`.
    pub feed_dir: PathBuf,
    /// Expected `Manifest.id`.
    pub expected_id: String,
    /// Expected Ed25519 public key (base64).
    pub expected_public_key: String,
    /// Target channel (`beta` or `stable`); rejects prereleases on `stable`.
    pub channel: Channel,
    /// Optional local directory containing the referenced release asset files.
    pub assets_dir: Option<PathBuf>,
    /// Optional platform keys required to exist in the feed.
    pub require_platforms: Vec<String>,
    /// Optional expected release version.
    pub expected_version: Option<String>,
}

/// Summary returned by [`verify_feed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyFeedReport {
    /// Verified manifest app ID.
    pub id: String,
    /// Verified manifest version.
    pub version: String,
    /// Verified platform keys.
    pub platforms: Vec<String>,
    /// Verified localized notes locales.
    pub localized_locales: Vec<String>,
    /// Number of local asset files verified by size and SHA-256.
    pub verified_local_assets: usize,
}

/// Builds, signs, writes, and immediately self-verifies an NSH release manifest.
pub fn build_manifest(opts: &BuildManifestOptions) -> Result<BuildManifestReport, Error> {
    if opts.id.trim().is_empty() {
        return Err(Error::Manifest("app id must not be empty".into()));
    }
    let calver = CalVer::parse(&opts.version)?;
    calver.ensure_channel_allowed(opts.channel)?;

    let base_url = opts.base_url.trim().trim_end_matches('/');
    validate_https_url(base_url, "base-url")?;

    let expected_pk = validate_public_key(&opts.expected_public_key)?;
    let archive_expected_pk = match &opts.embedded_public_key {
        Some(pk) => validate_public_key(pk)?,
        None => expected_pk.clone(),
    };
    let derived_pk = derive_public_key(&opts.secret_key)?;
    if derived_pk != expected_pk {
        return Err(Error::Manifest(format!(
            "signing secret key derives public key {derived_pk:?}, which does not match --expected-public-key {expected_pk:?}"
        )));
    }

    let default_notes = read_non_empty_utf8(&opts.notes_path, "default release notes")?;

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
        let filename = format!("notes.{locale}.md");
        let file_bytes = format!("{body}\n").into_bytes();
        let digest = sha256_hex(&file_bytes);
        let url = format!("{base_url}/{filename}");
        validate_https_url(&url, &format!("localizedNotes.{locale}"))?;
        staged_localized.push((locale.clone(), filename, file_bytes, url, digest));
    }

    let mut platforms = BTreeMap::<String, Asset>::new();
    let mut seen_asset_filenames = BTreeSet::new();

    for (platform, path) in &opts.assets {
        validate_platform_key(platform)?;
        if platforms.contains_key(platform) {
            return Err(Error::Manifest(format!(
                "duplicate platform key {platform:?}"
            )));
        }
        let meta = fs::metadata(path).map_err(|e| Error::io(path, e))?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(Error::Manifest(format!(
                "asset for platform {platform:?} is missing or empty: {}",
                path.display()
            )));
        }
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| Error::Manifest(format!("invalid asset filename: {}", path.display())))?
            .to_owned();
        if !seen_asset_filenames.insert(filename.clone()) {
            return Err(Error::Manifest(format!(
                "duplicate asset filename {filename:?} across multiple platforms"
            )));
        }
        validate_platform_asset_extension(platform, &filename)?;

        if !opts.skip_archive_inspect
            && let Ok(archive_platform) = Platform::from_str(platform)
        {
            let lower = filename.to_ascii_lowercase();
            if lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
                inspect_archive(&InspectArchiveOptions {
                    path: path.clone(),
                    platform: archive_platform,
                    expected_id: opts.id.clone(),
                    expected_version: opts.version.clone(),
                    expected_build: opts.expected_build,
                    expected_public_key: Some(archive_expected_pk.clone()),
                    managed: false,
                    require_updater: true,
                    app_name: "DangoFBT".to_owned(),
                })?;
            }
        }

        let (sha256, size) = sha256_file(path)?;
        let url = format!("{base_url}/{filename}");
        validate_https_url(&url, &format!("platforms.{platform}"))?;
        let mut asset = Asset::default();
        asset.url = url;
        asset.sha256 = Some(sha256);
        asset.size = Some(size);
        platforms.insert(platform.clone(), asset);
    }

    for (platform, url) in &opts.links {
        validate_platform_key(platform)?;
        if is_desktop_platform(platform) || !is_mobile_link_platform(platform) {
            return Err(Error::Manifest(format!(
                "--link is restricted to mobile/store platforms ({}), not {platform:?}",
                MOBILE_LINK_PLATFORMS.join(", ")
            )));
        }
        if platforms.contains_key(platform) {
            return Err(Error::Manifest(format!(
                "duplicate platform key {platform:?}"
            )));
        }
        validate_https_url(url, &format!("links.{platform}"))?;
        let mut asset = Asset::default();
        asset.url = url.clone();
        platforms.insert(platform.clone(), asset);
    }

    if platforms.is_empty() {
        return Err(Error::Manifest(
            "manifest must contain at least one platform asset or link".into(),
        ));
    }
    for required in &opts.require_platforms {
        if !platforms.contains_key(required) {
            return Err(Error::Manifest(format!(
                "missing required platform {required:?} in manifest"
            )));
        }
    }

    fs::create_dir_all(&opts.out_dir).map_err(|e| Error::io(&opts.out_dir, e))?;

    let mut localized_notes_map = BTreeMap::new();
    let mut localized_notes_paths = Vec::with_capacity(staged_localized.len());
    for (locale, filename, file_bytes, url, digest) in staged_localized {
        let dest = opts.out_dir.join(&filename);
        fs::write(&dest, &file_bytes).map_err(|e| Error::io(&dest, e))?;
        let mut notes_file = NotesFile::default();
        notes_file.url = url;
        notes_file.sha256 = digest;
        localized_notes_map.insert(locale, notes_file);
        localized_notes_paths.push(dest);
    }

    let mut manifest = Manifest::default();
    manifest.id = opts.id.clone();
    manifest.version = opts.version.clone();
    manifest.notes = Some(default_notes);
    manifest.localized_notes = localized_notes_map;
    manifest.platforms = platforms;

    // Serialize once and sign those exact bytes.
    let mut manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| Error::json(opts.out_dir.join(nsh_updater::MANIFEST), e))?;
    manifest_bytes.push(b'\n');

    let sig = sign(&opts.secret_key, &manifest_bytes)?;
    let sig_bytes = format!("{sig}\n").into_bytes();

    let manifest_path = opts.out_dir.join(nsh_updater::MANIFEST);
    let signature_path = opts.out_dir.join(nsh_updater::SIGNATURE);
    fs::write(&manifest_path, &manifest_bytes).map_err(|e| Error::io(&manifest_path, e))?;
    fs::write(&signature_path, &sig_bytes).map_err(|e| Error::io(&signature_path, e))?;

    // Immediately verify signature, Config::check simulation for every platform, and localized notes.
    let feed_report = verify_feed(&VerifyFeedOptions {
        feed_dir: opts.out_dir.clone(),
        expected_id: opts.id.clone(),
        expected_public_key: expected_pk,
        channel: opts.channel,
        assets_dir: None,
        require_platforms: opts.require_platforms.clone(),
        expected_version: Some(opts.version.clone()),
    })?;

    Ok(BuildManifestReport {
        manifest_path,
        signature_path,
        localized_notes_paths,
        platforms: feed_report.platforms,
        manifest_sha256: sha256_hex(&manifest_bytes),
    })
}

/// Verifies a signed feed directory (`latest.json`, `latest.json.sig`,
/// localized notes hashes, channel policy, `Config::check` simulation, and
/// optional local asset digests).
pub fn verify_feed(opts: &VerifyFeedOptions) -> Result<VerifyFeedReport, Error> {
    let expected_pk = validate_public_key(&opts.expected_public_key)?;

    let manifest_path = opts.feed_dir.join(nsh_updater::MANIFEST);
    let sig_path = opts.feed_dir.join(nsh_updater::SIGNATURE);
    let manifest_bytes = fs::read(&manifest_path).map_err(|e| Error::io(&manifest_path, e))?;
    let sig_bytes = fs::read(&sig_path).map_err(|e| Error::io(&sig_path, e))?;

    verify(&expected_pk, &manifest_bytes, &sig_bytes)?;

    let manifest: Manifest =
        serde_json::from_slice(&manifest_bytes).map_err(|e| Error::json(&manifest_path, e))?;
    if manifest.id != opts.expected_id {
        return Err(Error::Manifest(format!(
            "manifest id {:?} does not match expected {:?}",
            manifest.id, opts.expected_id
        )));
    }

    let calver = CalVer::parse(&manifest.version)?;
    calver.ensure_channel_allowed(opts.channel)?;
    if let Some(expected_ver) = &opts.expected_version
        && &manifest.version != expected_ver
    {
        return Err(Error::Manifest(format!(
            "manifest version {:?} does not match expected {expected_ver:?}",
            manifest.version
        )));
    }

    match manifest.notes.as_deref() {
        Some(text) if !text.trim().is_empty() => {}
        _ => {
            return Err(Error::Manifest(
                "manifest default \"notes\" is missing or empty".into(),
            ));
        }
    }

    if manifest.platforms.is_empty() {
        return Err(Error::Manifest("manifest has no platform entries".into()));
    }
    for required in &opts.require_platforms {
        if !manifest.platforms.contains_key(required) {
            return Err(Error::Manifest(format!(
                "manifest is missing required platform {required:?}"
            )));
        }
    }

    // Simulate a real client Config::check for every included platform.
    let mut sim_config = Config::default();
    sim_config.id = opts.expected_id.clone();
    sim_config.version = "0.0.0".to_owned();
    sim_config.url = Some("https://updates.dangovr.dev/dangofbt/latest.json".to_owned());
    sim_config.public_key = Some(expected_pk);
    sim_config.validate()?;

    let mut verified_local_assets = 0usize;
    for (platform, asset) in &manifest.platforms {
        validate_https_url(&asset.url, &format!("platforms.{platform}.url"))?;
        let available = sim_config
            .check(&manifest_bytes, Some(&sig_bytes), platform)?
            .ok_or_else(|| {
                Error::Manifest(format!(
                    "Config::check simulation did not offer platform {platform:?}"
                ))
            })?;
        if available.version != manifest.version
            || available.url != asset.url
            || available.sha256 != asset.sha256
            || available.size != asset.size
        {
            return Err(Error::Manifest(format!(
                "Config::check result mismatch for platform {platform:?}"
            )));
        }

        match (asset.sha256.as_deref(), asset.size) {
            (Some(expected_sha), Some(expected_size)) => {
                if !is_valid_sha256_hex(expected_sha) {
                    return Err(Error::Manifest(format!(
                        "platform {platform:?} has invalid sha256 digest {expected_sha:?} (expected 64 hex characters)"
                    )));
                }
                if expected_size == 0 {
                    return Err(Error::Manifest(format!(
                        "platform {platform:?} asset size must be > 0"
                    )));
                }
                if let Some(assets_dir) = &opts.assets_dir {
                    let filename = url_basename(&asset.url)?;
                    let asset_path = assets_dir.join(filename);
                    let (actual_sha, actual_size) = sha256_file(&asset_path)?;
                    if actual_size != expected_size {
                        return Err(Error::Manifest(format!(
                            "asset {} size is {actual_size}, manifest says {expected_size}",
                            asset_path.display()
                        )));
                    }
                    if actual_sha != expected_sha.to_ascii_lowercase() {
                        return Err(Error::Manifest(format!(
                            "asset {} SHA-256 is {actual_sha}, manifest says {expected_sha}",
                            asset_path.display()
                        )));
                    }
                    verified_local_assets += 1;
                }
            }
            (None, None) => {
                if is_desktop_platform(platform) || !is_mobile_link_platform(platform) {
                    return Err(Error::Manifest(format!(
                        "desktop platform {platform:?} requires valid 64-hex \"sha256\" and positive \"size\" (link-only entries are restricted to mobile/store platforms)"
                    )));
                }
            }
            _ => {
                return Err(Error::Manifest(format!(
                    "platform {platform:?} asset must specify both \"sha256\" and \"size\", or neither for a mobile/store link"
                )));
            }
        }
    }

    let mut localized_locales = Vec::with_capacity(manifest.localized_notes.len());
    for (locale, notes_file) in &manifest.localized_notes {
        validate_https_url(&notes_file.url, &format!("localizedNotes.{locale}.url"))?;
        let filename = url_basename(&notes_file.url)?;
        let candidate_in_feed = opts.feed_dir.join(filename);
        let notes_path = if candidate_in_feed.is_file() {
            candidate_in_feed
        } else if let Some(assets_dir) = &opts.assets_dir {
            assets_dir.join(filename)
        } else {
            candidate_in_feed
        };
        let bytes = fs::read(&notes_path).map_err(|e| Error::io(&notes_path, e))?;
        let text = open_notes(notes_file, bytes)?;
        if text.trim().is_empty() {
            return Err(Error::Manifest(format!(
                "localized notes file {} is empty",
                notes_path.display()
            )));
        }
        localized_locales.push(locale.clone());
    }

    Ok(VerifyFeedReport {
        id: manifest.id,
        version: manifest.version,
        platforms: manifest.platforms.keys().cloned().collect(),
        localized_locales,
        verified_local_assets,
    })
}

fn read_non_empty_utf8(path: &Path, label: &str) -> Result<String, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(Error::Manifest(format!(
            "{label} file {} is empty",
            path.display()
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_locale_tag(locale: &str) -> Result<(), Error> {
    let valid = !locale.is_empty()
        && !locale.starts_with('-')
        && !locale.ends_with('-')
        && !locale.contains("--")
        && locale
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !valid {
        return Err(Error::Manifest(format!(
            "invalid BCP 47 locale tag {locale:?}"
        )));
    }
    Ok(())
}

fn validate_platform_key(platform: &str) -> Result<(), Error> {
    let valid = !platform.is_empty()
        && platform
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    if !valid {
        return Err(Error::Manifest(format!(
            "invalid platform key {platform:?}"
        )));
    }
    Ok(())
}

fn validate_platform_asset_extension(platform: &str, filename: &str) -> Result<(), Error> {
    let lower = filename.to_ascii_lowercase();
    match platform {
        "windows-x86_64" if !lower.ends_with(".zip") => Err(Error::Manifest(format!(
            "platform \"windows-x86_64\" asset {filename:?} must be a .zip archive"
        ))),
        "windows-x86_64-setup" if !lower.ends_with(".exe") => Err(Error::Manifest(format!(
            "platform \"windows-x86_64-setup\" asset {filename:?} must be an .exe installer (never renamed to .zip)"
        ))),
        "linux-x86_64" if !lower.ends_with(".tar.gz") => Err(Error::Manifest(format!(
            "platform \"linux-x86_64\" asset {filename:?} must be a .tar.gz archive"
        ))),
        _ => Ok(()),
    }
}

/// Options for [`check_promotion`].
#[derive(Debug, Clone)]
pub struct CheckPromotionOptions {
    /// Staged candidate feed directory (`latest.json`, `latest.json.sig`, localized notes).
    pub candidate_feed_dir: PathBuf,
    /// Optional local directory holding the candidate asset files.
    pub candidate_assets_dir: Option<PathBuf>,
    /// Expected application identifier.
    pub expected_id: String,
    /// Expected Ed25519 public key (base64).
    pub expected_public_key: String,
    /// Target channel being promoted (`nightly`, `beta`, or `stable`).
    pub channel: Channel,
    /// Required platform keys in the candidate feed.
    pub require_platforms: Vec<String>,
    /// Optional integer build number of the candidate release.
    pub candidate_build: Option<u64>,
    /// Optional path to the currently live `latest.json` on `stable` (if published).
    pub live_stable_manifest: Option<PathBuf>,
    /// Optional live build number currently on `stable`.
    pub live_stable_build: Option<u64>,
    /// Optional path to the currently live `latest.json` on `beta` (if published).
    pub live_beta_manifest: Option<PathBuf>,
    /// Optional live build number currently on `beta`.
    pub live_beta_build: Option<u64>,
    /// Optional path to the currently live `latest.json` on `nightly` (if published).
    pub live_nightly_manifest: Option<PathBuf>,
    /// Optional live build number currently on `nightly`.
    pub live_nightly_build: Option<u64>,
}

/// Summary produced by [`check_promotion`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckPromotionReport {
    /// Verified candidate version.
    pub version: String,
    /// Target channel verified.
    pub channel: Channel,
    /// `true` when promoting `stable` and the live `beta` feed exists with an older SemVer,
    /// meaning the exact same signed `latest.json` + `.sig` pair should also be promoted to `beta`.
    pub advance_beta: bool,
    /// `true` when promoting `stable` or `beta` and the live `nightly` feed exists with an older SemVer,
    /// meaning the exact same signed `latest.json` + `.sig` pair should also be promoted to `nightly`.
    pub advance_nightly: bool,
    /// Verified feed details.
    pub feed: VerifyFeedReport,
}

/// Validates that a staged candidate may safely promote to `opts.channel`
/// without version/build regression across channels, and reports whether a
/// promotion should also advance downstream channels (`beta` / `nightly`).
pub fn check_promotion(opts: &CheckPromotionOptions) -> Result<CheckPromotionReport, Error> {
    if let Some(build) = opts.candidate_build {
        validate_build_number(build)?;
    }

    let feed = verify_feed(&VerifyFeedOptions {
        feed_dir: opts.candidate_feed_dir.clone(),
        expected_id: opts.expected_id.clone(),
        expected_public_key: opts.expected_public_key.clone(),
        channel: opts.channel,
        assets_dir: opts.candidate_assets_dir.clone(),
        require_platforms: opts.require_platforms.clone(),
        expected_version: None,
    })?;
    let candidate_ver = CalVer::parse(&feed.version)?;

    let live_stable_ver = read_live_manifest_version(opts.live_stable_manifest.as_deref())?;
    let live_beta_ver = read_live_manifest_version(opts.live_beta_manifest.as_deref())?;
    let live_nightly_ver = read_live_manifest_version(opts.live_nightly_manifest.as_deref())?;

    match opts.channel {
        Channel::Stable => {
            if let Some(prev_stable) = &live_stable_ver {
                candidate_ver.ensure_newer_than(prev_stable)?;
            }
            if let (Some(cand_build), Some(prev_build)) =
                (opts.candidate_build, opts.live_stable_build)
                && cand_build <= prev_build
            {
                return Err(Error::Manifest(format!(
                    "candidate build {cand_build} is not strictly greater than live stable build {prev_build}"
                )));
            }
            let advance_beta = live_beta_ver
                .as_ref()
                .is_some_and(|beta_ver| candidate_ver.semver > beta_ver.semver);
            if advance_beta
                && let (Some(cand_build), Some(prev_beta_build)) =
                    (opts.candidate_build, opts.live_beta_build)
                && cand_build <= prev_beta_build
            {
                return Err(Error::Manifest(format!(
                    "candidate build {cand_build} is not strictly greater than live beta build {prev_beta_build}"
                )));
            }
            let advance_nightly = match &live_nightly_ver {
                Some(nightly_ver) if candidate_ver.semver > nightly_ver.semver => {
                    candidate_ver.ensure_newer_than(nightly_ver)?;
                    true
                }
                _ => false,
            };
            if advance_nightly
                && let (Some(cand_build), Some(prev_nightly_build)) =
                    (opts.candidate_build, opts.live_nightly_build)
                && cand_build <= prev_nightly_build
            {
                return Err(Error::Manifest(format!(
                    "candidate build {cand_build} is not strictly greater than live nightly build {prev_nightly_build}"
                )));
            }
            Ok(CheckPromotionReport {
                version: feed.version.clone(),
                channel: opts.channel,
                advance_beta,
                advance_nightly,
                feed,
            })
        }
        Channel::Beta => {
            if let Some(prev_beta) = &live_beta_ver {
                candidate_ver.ensure_newer_than(prev_beta)?;
            }
            if let Some(prev_stable) = &live_stable_ver {
                candidate_ver.ensure_newer_than(prev_stable)?;
            }
            if let Some(cand_build) = opts.candidate_build {
                if let Some(prev_beta_build) = opts.live_beta_build
                    && cand_build <= prev_beta_build
                {
                    return Err(Error::Manifest(format!(
                        "candidate build {cand_build} is not strictly greater than live beta build {prev_beta_build}"
                    )));
                }
                if let Some(prev_stable_build) = opts.live_stable_build
                    && cand_build <= prev_stable_build
                {
                    return Err(Error::Manifest(format!(
                        "candidate build {cand_build} is not strictly greater than live stable build {prev_stable_build}"
                    )));
                }
            }
            let advance_nightly = match &live_nightly_ver {
                Some(nightly_ver) if candidate_ver.semver > nightly_ver.semver => {
                    candidate_ver.ensure_newer_than(nightly_ver)?;
                    true
                }
                _ => false,
            };
            if advance_nightly
                && let (Some(cand_build), Some(prev_nightly_build)) =
                    (opts.candidate_build, opts.live_nightly_build)
                && cand_build <= prev_nightly_build
            {
                return Err(Error::Manifest(format!(
                    "candidate build {cand_build} is not strictly greater than live nightly build {prev_nightly_build}"
                )));
            }
            Ok(CheckPromotionReport {
                version: feed.version.clone(),
                channel: opts.channel,
                advance_beta: false,
                advance_nightly,
                feed,
            })
        }
        Channel::Nightly => {
            if let Some(prev_nightly) = &live_nightly_ver {
                candidate_ver.ensure_newer_than(prev_nightly)?;
            }
            if let Some(prev_beta) = &live_beta_ver {
                candidate_ver.ensure_newer_than(prev_beta)?;
            }
            if let Some(prev_stable) = &live_stable_ver {
                candidate_ver.ensure_newer_than(prev_stable)?;
            }
            if let Some(cand_build) = opts.candidate_build {
                if let Some(prev_nightly_build) = opts.live_nightly_build
                    && cand_build <= prev_nightly_build
                {
                    return Err(Error::Manifest(format!(
                        "candidate build {cand_build} is not strictly greater than live nightly build {prev_nightly_build}"
                    )));
                }
                if let Some(prev_beta_build) = opts.live_beta_build {
                    let same_core_paired_prerelease = candidate_ver.is_nightly()
                        && live_beta_ver.as_ref().is_some_and(|beta_ver| {
                            beta_ver.is_beta()
                                && (beta_ver.yy, beta_ver.month, beta_ver.patch)
                                    == (candidate_ver.yy, candidate_ver.month, candidate_ver.patch)
                        });
                    let regressed = if same_core_paired_prerelease {
                        cand_build < prev_beta_build
                    } else {
                        cand_build <= prev_beta_build
                    };
                    if regressed {
                        let cmp = if same_core_paired_prerelease {
                            "less than"
                        } else {
                            "not strictly greater than"
                        };
                        return Err(Error::Manifest(format!(
                            "candidate build {cand_build} is {cmp} live beta build {prev_beta_build}"
                        )));
                    }
                }
                if let Some(prev_stable_build) = opts.live_stable_build
                    && cand_build <= prev_stable_build
                {
                    return Err(Error::Manifest(format!(
                        "candidate build {cand_build} is not strictly greater than live stable build {prev_stable_build}"
                    )));
                }
            }
            Ok(CheckPromotionReport {
                version: feed.version.clone(),
                channel: opts.channel,
                advance_beta: false,
                advance_nightly: false,
                feed,
            })
        }
    }
}

fn read_live_manifest_version(path: Option<&Path>) -> Result<Option<CalVer>, Error> {
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = fs::read(path).map_err(|e| Error::io(path, e))?;
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|e| Error::json(path, e))?;
    Ok(Some(CalVer::parse(&manifest.version)?))
}

fn is_desktop_platform(platform: &str) -> bool {
    DESKTOP_PLATFORMS.contains(&platform)
}

fn is_mobile_link_platform(platform: &str) -> bool {
    MOBILE_LINK_PLATFORMS.contains(&platform)
}

fn is_valid_sha256_hex(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn url_basename(url: &str) -> Result<&str, Error> {
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let name = without_query.rsplit('/').next().unwrap_or("");
    if name.is_empty() || name == "." || name == ".." || name.contains('\\') {
        return Err(Error::Manifest(format!(
            "cannot resolve local filename from URL {url:?}"
        )));
    }
    Ok(name)
}
