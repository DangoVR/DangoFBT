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

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseManifest {
    #[serde(flatten)]
    manifest: Manifest,
    build: Option<u64>,
    commit_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    release_page: Option<String>,
}

impl ReleaseManifest {
    fn validate_identity(&self, version: &CalVer) -> Result<(), Error> {
        match (self.build, self.commit_sha.as_deref()) {
            (None, None) if self.release_page.is_none() && version.preview_build().is_none() => {
                return Ok(());
            }
            (Some(build), Some(sha))
                if sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()) =>
            {
                version.validate_build(build)?;
            }
            _ => {
                return Err(Error::Manifest(
                    "expected build and full 40-digit hexadecimal commitSha".into(),
                ));
            }
        }
        if version.is_nightly() {
            return self.validate_main_page();
        }
        if let Some(page) = &self.release_page {
            let version = &self.manifest.version;
            let expected = format!("https://github.com/DangoVR/DangoFBT/releases/tag/v{version}");
            if page != &expected {
                return Err(Error::Manifest(format!("expected releasePage {expected}")));
            }
        }
        Ok(())
    }

    fn validate_main_page(&self) -> Result<(), Error> {
        let base = self
            .release_page
            .as_deref()
            .and_then(|page| page.strip_suffix("/index.html"))
            .ok_or_else(|| Error::Manifest("main releasePage must end in /index.html".into()))?;
        let host = crate::https_host(base, "releasePage")?.trim_end_matches('.');
        let suffix = format!("/releases/v{}", self.manifest.version);
        if !base.ends_with(&suffix)
            || base.contains(['?', '#', '\\'])
            || host.eq_ignore_ascii_case("github.com")
            || host.to_ascii_lowercase().ends_with(".github.com")
        {
            return Err(Error::Manifest(format!(
                "main releasePage must use the update server at {suffix}/index.html"
            )));
        }
        let mut has_desktop = false;
        for (platform, asset) in &self.manifest.platforms {
            if !is_desktop_platform(platform) {
                continue;
            }
            has_desktop = true;
            if asset.url.rsplit_once('/') != Some((base, url_basename(&asset.url)?)) {
                return Err(Error::Manifest(format!(
                    "main releasePage must share the {platform} asset directory"
                )));
            }
        }
        if !has_desktop {
            return Err(Error::Manifest("main requires a desktop asset".into()));
        }
        Ok(())
    }
}

/// Options for [`build_manifest`].
#[derive(Clone)]
pub struct BuildManifestOptions {
    /// Application identifier (e.g. `dev.dangovr.dangofbt`).
    pub id: String,
    /// Release version (`YY.M.PATCH`, `YY.M.PATCH-beta.N`, or `YY.M.PATCH-main.B`).
    pub version: String,
    /// Target channel (`nightly`, `beta`, or `stable`).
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
    /// Build number shared by the signed manifest and packaged archives.
    pub expected_build: u64,
    /// Full commit of the packaged source checkout.
    pub commit_sha: String,
    /// Optional GitHub tag page for stable or beta. Main defaults to `base_url/index.html`.
    pub release_page: Option<String>,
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
            .field("commit_sha", &self.commit_sha)
            .field("release_page", &self.release_page)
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
    /// Target channel. Only main previews are valid on `nightly`.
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
    pub build: Option<u64>,
    pub commit_sha: Option<String>,
    pub release_page: Option<String>,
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

        if let Ok(archive_platform) = Platform::from_str(platform) {
            let lower = filename.to_ascii_lowercase();
            if lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
                inspect_archive(&InspectArchiveOptions {
                    path: path.clone(),
                    platform: archive_platform,
                    expected_id: opts.id.clone(),
                    expected_version: opts.version.clone(),
                    expected_build: Some(opts.expected_build),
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
    let manifest = ReleaseManifest {
        manifest,
        build: Some(opts.expected_build),
        commit_sha: Some(opts.commit_sha.clone()),
        release_page: opts.release_page.clone().or_else(|| {
            calver
                .is_nightly()
                .then(|| format!("{base_url}/index.html"))
        }),
    };
    manifest.validate_identity(&calver)?;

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
    verify_feed_bytes(opts).map(|(report, _, _)| report)
}

fn verify_feed_bytes(
    opts: &VerifyFeedOptions,
) -> Result<(VerifyFeedReport, CalVer, Vec<u8>), Error> {
    let expected_pk = validate_public_key(&opts.expected_public_key)?;

    let manifest_path = opts.feed_dir.join(nsh_updater::MANIFEST);
    let sig_path = opts.feed_dir.join(nsh_updater::SIGNATURE);
    let manifest_bytes = fs::read(&manifest_path).map_err(|e| Error::io(&manifest_path, e))?;
    let sig_bytes = fs::read(&sig_path).map_err(|e| Error::io(&sig_path, e))?;

    verify(&expected_pk, &manifest_bytes, &sig_bytes)?;

    let release: ReleaseManifest =
        serde_json::from_slice(&manifest_bytes).map_err(|e| Error::json(&manifest_path, e))?;
    let calver = CalVer::parse(&release.manifest.version)?;
    release.validate_identity(&calver)?;
    let manifest = release.manifest;
    if manifest.id != opts.expected_id {
        return Err(Error::Manifest(format!(
            "manifest id {:?} does not match expected {:?}",
            manifest.id, opts.expected_id
        )));
    }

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

    Ok((
        VerifyFeedReport {
            id: manifest.id,
            version: manifest.version,
            build: release.build,
            commit_sha: release.commit_sha,
            release_page: release.release_page,
            platforms: manifest.platforms.keys().cloned().collect(),
            localized_locales,
            verified_local_assets,
        },
        calver,
        manifest_bytes,
    ))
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
    /// Required for a live stable manifest without a signed build.
    pub live_stable_build: Option<u64>,
    /// Optional path to the currently live `latest.json` on `beta` (if published).
    pub live_beta_manifest: Option<PathBuf>,
    /// Required for a live beta manifest without a signed build.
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
    /// Verified feed details.
    pub feed: VerifyFeedReport,
}

/// Validates that a staged candidate may safely promote to `opts.channel`
/// without version/build regression across channels, and reports whether a
/// `stable` promotion should also advance an older live `beta` feed.
pub fn check_promotion(opts: &CheckPromotionOptions) -> Result<CheckPromotionReport, Error> {
    if let Some(build) = opts.candidate_build {
        validate_build_number(build)?;
    }

    let (feed, candidate_ver, candidate_bytes) = verify_feed_bytes(&VerifyFeedOptions {
        feed_dir: opts.candidate_feed_dir.clone(),
        expected_id: opts.expected_id.clone(),
        expected_public_key: opts.expected_public_key.clone(),
        channel: opts.channel,
        assets_dir: opts.candidate_assets_dir.clone(),
        require_platforms: opts.require_platforms.clone(),
        expected_version: None,
    })?;
    let candidate_build = feed
        .build
        .ok_or_else(|| Error::Manifest("promotion requires a signed build and commitSha".into()))?;
    if let Some(expected) = opts.candidate_build
        && candidate_build != expected
    {
        return Err(Error::Manifest(format!(
            "signed build {candidate_build} differs from candidate build {expected}"
        )));
    }

    let mut advance_beta = false;
    let mut resumed = false;
    let mut highest_build = 0;
    for (channel, path, legacy_build) in [
        (
            Channel::Stable,
            &opts.live_stable_manifest,
            opts.live_stable_build,
        ),
        (
            Channel::Beta,
            &opts.live_beta_manifest,
            opts.live_beta_build,
        ),
        (
            Channel::Nightly,
            &opts.live_nightly_manifest,
            opts.live_nightly_build,
        ),
    ] {
        let build = if let Some(path) = path {
            let bytes = fs::read(path).map_err(|e| Error::io(path, e))?;
            let release = read_live(path, &bytes, opts)?;
            // A retry must match the signed assets and notes, not just the version and build.
            if bytes == candidate_bytes {
                candidate_ver.ensure_channel_allowed(channel)?;
                resumed |= channel == opts.channel || opts.channel == Channel::Stable;
                continue;
            }
            let version = CalVer::parse(&release.manifest.version)?;
            version.ensure_channel_allowed(channel)?;
            release.validate_identity(&version)?;
            let build = release.build.or(legacy_build).ok_or_else(|| {
                Error::Manifest(format!(
                    "missing live {channel} build; supply --live-{channel}-build"
                ))
            })?;
            match (opts.channel, channel) {
                (Channel::Stable, Channel::Beta) => {
                    advance_beta = candidate_ver.semver > version.semver && build < candidate_build;
                }
                (Channel::Stable | Channel::Beta, Channel::Nightly) => {}
                _ => candidate_ver.ensure_newer_than(&version)?,
            }
            build
        } else if let Some(build) = legacy_build {
            build
        } else {
            continue;
        };
        validate_build_number(build)?;
        if build == candidate_build || (channel == opts.channel && build > candidate_build) {
            return Err(Error::Manifest(format!(
                "candidate build {candidate_build} must exceed live {channel} build {build}"
            )));
        }
        highest_build = highest_build.max(build);
    }
    if !resumed && candidate_build < highest_build {
        return Err(Error::Manifest(format!(
            "candidate build {candidate_build} is below live build {highest_build}"
        )));
    }

    Ok(CheckPromotionReport {
        version: feed.version.clone(),
        channel: opts.channel,
        advance_beta,
        feed,
    })
}

fn read_live(
    path: &Path,
    bytes: &[u8],
    opts: &CheckPromotionOptions,
) -> Result<ReleaseManifest, Error> {
    let release: ReleaseManifest =
        serde_json::from_slice(bytes).map_err(|e| Error::json(path, e))?;
    let sig_path = path.with_added_extension("sig");
    if release.build.is_some() || sig_path.exists() {
        let sig = fs::read(&sig_path).map_err(|e| Error::io(&sig_path, e))?;
        verify(&opts.expected_public_key, bytes, &sig)?;
    }
    if release.manifest.id != opts.expected_id {
        return Err(Error::Manifest(format!(
            "wrong app id in {}",
            path.display()
        )));
    }
    Ok(release)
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
