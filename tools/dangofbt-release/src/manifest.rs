//! Signed NSH update manifest generation (`build-manifest`) and offline feed
//! verification (`verify-feed`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_updater::{
    Asset, Config, Delta, HostProfile, LinkedNshm, Manifest, NotesFile, PackageAsset, Packages,
    open_notes, sign, verify,
};

use crate::archive::InspectArchiveReport;
use crate::delta::{
    DEFAULT_MAX_DELTA_PERCENT, DeltaOutcome, build_archive_delta, build_package_delta,
    extract_archive_version, replace_file, validate_max_delta_percent,
};
use crate::{
    CalVer, Channel, Error, InspectArchiveOptions, Platform, ReleaseTrack, derive_public_key,
    inspect_archive, is_valid_lowercase_sha256_hex, is_valid_sha256_hex, sha256_file, sha256_hex,
    url_origin, validate_build_number, validate_https_url, validate_public_key,
};

static STAGE_COUNTER: AtomicU64 = AtomicU64::new(1);

const DESKTOP_PLATFORMS: [&str; 5] = [
    "windows-x86_64",
    "windows-x86_64-setup",
    "linux-x86_64",
    "macos-aarch64",
    "macos-x86_64",
];

const MOBILE_LINK_PLATFORMS: [&str; 3] = ["android", "ios", "harmonyos"];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlatformShellCapability {
    nsh_version: String,
    package_roots: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    linked_modules: Vec<LinkedNshm>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    parts: BTreeSet<String>,
}

impl PlatformShellCapability {
    fn from_host_profile(profile: &HostProfile, package_roots: Vec<String>) -> Self {
        Self {
            nsh_version: profile.runtime.clone(),
            package_roots,
            linked_modules: profile.nshm.clone(),
            parts: profile.parts.clone(),
        }
    }

    fn to_host_profile(&self) -> HostProfile {
        let mut profile = HostProfile::new(&self.nsh_version);
        for module in &self.linked_modules {
            profile = profile.link(module.clone());
        }
        for part in &self.parts {
            profile = profile.part(part);
        }
        profile
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseManifest {
    #[serde(flatten)]
    manifest: Manifest,
    build: Option<u64>,
    commit_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    package_commit_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    release_page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_abi_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shell_capabilities: Option<BTreeMap<String, PlatformShellCapability>>,
}

pub(crate) struct StagingDir {
    out_dir: PathBuf,
    path: PathBuf,
    created_out_dir: bool,
    published: bool,
}

impl StagingDir {
    pub(crate) fn new(out_dir: &Path) -> Result<Self, Error> {
        let out_dir_existed = out_dir.exists();
        fs::create_dir_all(out_dir).map_err(|e| Error::io(out_dir, e))?;
        let seq = STAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = out_dir.join(format!(".dangofbt-stage-{}-{seq}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|e| Error::io(&path, e))?;
        Ok(Self {
            out_dir: out_dir.to_path_buf(),
            path,
            created_out_dir: !out_dir_existed,
            published: false,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn mark_published(&mut self) {
        self.published = true;
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
        if !self.published && self.created_out_dir {
            let _ = fs::remove_dir(&self.out_dir);
        }
    }
}

fn is_valid_commit_sha(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

impl ReleaseManifest {
    fn validate_source(&self, channel: Channel) -> Result<(), Error> {
        if let Some(name) = &self.manifest.channel {
            if self.manifest.package.is_some() {
                return Err(Error::Manifest(format!(
                    "manifest channel {name:?} must be omitted for runtime package feeds"
                )));
            }
            if channel == Channel::Stable || name != channel.as_str() {
                return Err(Error::Manifest(format!(
                    "manifest channel {name:?} does not match the {channel} source"
                )));
            }
        }
        Ok(())
    }

    /// Returns `true` when this manifest carries an earlier Shell (`manifest.version`)
    /// alongside a newer Fast OTA `package`.
    fn is_fast_ota(&self) -> bool {
        self.manifest
            .package
            .as_ref()
            .is_some_and(|pkg| pkg.version != self.manifest.version)
    }

    /// Returns the effective release version (`package.version` when `package` is
    /// present, otherwise `manifest.version`).
    fn effective_release_version(&self) -> &str {
        self.manifest
            .package
            .as_ref()
            .map_or(self.manifest.version.as_str(), |pkg| pkg.version.as_str())
    }

    /// Returns the effective release build (`max(shell_build, package.build)`).
    fn effective_release_build(&self, legacy_build: Option<u64>) -> Option<u64> {
        let shell_build = self.build.or(legacy_build)?;
        Some(match &self.manifest.package {
            Some(pkg) => shell_build.max(pkg.build),
            None => shell_build,
        })
    }

    /// Returns the effective source commit SHA (`packageCommitSha` when present,
    /// otherwise `commitSha`).
    fn effective_commit_sha(&self) -> Option<&str> {
        self.package_commit_sha
            .as_deref()
            .or(self.commit_sha.as_deref())
    }

    fn validate_shell_capabilities(&self) -> Result<(), Error> {
        if let Some(caps) = &self.shell_capabilities {
            if caps.is_empty() {
                return Err(Error::Manifest(
                    "shellCapabilities must not be empty when present".into(),
                ));
            }
            for (platform, cap) in caps {
                if Platform::from_str(platform).is_err() {
                    return Err(Error::Manifest(format!(
                        "shellCapabilities contains unsupported desktop archive platform {platform:?}"
                    )));
                }
                if !self.manifest.platforms.contains_key(platform) {
                    return Err(Error::Manifest(format!(
                        "shellCapabilities platform {platform:?} is not present in manifest.platforms"
                    )));
                }
                if !nsh_updater::version_at_least(&cap.nsh_version, "0.0.0") {
                    return Err(Error::Manifest(format!(
                        "shellCapabilities.{platform}.nshVersion {:?} is not a valid runtime version",
                        cap.nsh_version
                    )));
                }
                if cap.package_roots.is_empty() {
                    return Err(Error::Manifest(format!(
                        "shellCapabilities.{platform}.packageRoots must not be empty"
                    )));
                }
                validate_package_roots(&cap.package_roots).map_err(|e| {
                    Error::Manifest(format!("shellCapabilities.{platform}.packageRoots: {e}"))
                })?;
                for module in &cap.linked_modules {
                    if module.name.trim().is_empty()
                        || !nsh_updater::version_at_least(&module.version, "0.0.0")
                    {
                        return Err(Error::Manifest(format!(
                            "shellCapabilities.{platform}.linkedModules entry {:?}@{:?} is invalid",
                            module.name, module.version
                        )));
                    }
                }
            }
            for platform in self.manifest.platforms.keys() {
                if Platform::from_str(platform).is_ok() && !caps.contains_key(platform) {
                    return Err(Error::Manifest(format!(
                        "shellCapabilities is missing desktop archive platform {platform:?}"
                    )));
                }
            }
        } else if self.is_fast_ota() {
            return Err(Error::Manifest(
                "Fast OTA manifest must declare verified shellCapabilities".into(),
            ));
        }
        Ok(())
    }

    fn validate_identity(&self, shell_ver: &CalVer) -> Result<(), Error> {
        let shell_build = match (self.build, self.commit_sha.as_deref()) {
            (None, None)
                if self.release_page.is_none()
                    && self.manifest.package.is_none()
                    && self.package_commit_sha.is_none()
                    && self.native_abi_sha256.is_none()
                    && self.shell_capabilities.is_none()
                    && shell_ver.preview_build().is_none() =>
            {
                return Ok(());
            }
            (Some(build), Some(sha)) if is_valid_commit_sha(sha) => {
                shell_ver.validate_build(build)?;
                build
            }
            _ => {
                return Err(Error::Manifest(
                    "expected build and full 40-digit hexadecimal commitSha".into(),
                ));
            }
        };
        if let Some(pkg_sha) = self.package_commit_sha.as_deref() {
            if self.manifest.package.is_none() {
                return Err(Error::Manifest(
                    "packageCommitSha is only valid when manifest.package is present".into(),
                ));
            }
            if !is_valid_commit_sha(pkg_sha) {
                return Err(Error::Manifest(
                    "packageCommitSha must be a full 40-digit hexadecimal SHA".into(),
                ));
            }
        }
        if let Some(abi) = self.native_abi_sha256.as_deref()
            && !is_valid_lowercase_sha256_hex(abi)
        {
            return Err(Error::Manifest(format!(
                "nativeAbiSha256 {abi:?} must be a lowercase 64-character hexadecimal SHA-256 digest"
            )));
        }
        self.validate_shell_capabilities()?;
        if self.manifest.package.is_some() {
            self.validate_package_and_urls(shell_ver, shell_build)?;
        }
        let effective_ver = if self.is_fast_ota() {
            CalVer::parse(self.effective_release_version())?
        } else {
            shell_ver.clone()
        };
        if effective_ver.is_nightly() {
            return self.validate_main_page(&effective_ver);
        }
        if let Some(page) = &self.release_page {
            let version = &effective_ver.raw;
            let expected = format!("https://github.com/DangoVR/DangoFBT/releases/tag/v{version}");
            if page != &expected {
                return Err(Error::Manifest(format!("expected releasePage {expected}")));
            }
        }
        Ok(())
    }

    fn validate_package_and_urls(&self, shell_ver: &CalVer, shell_build: u64) -> Result<(), Error> {
        let Some(pkg) = &self.manifest.package else {
            return Ok(());
        };
        let pkg_ver = CalVer::parse(&pkg.version)?;
        pkg_ver.validate_build(pkg.build)?;

        let fast_ota = pkg.version != self.manifest.version;
        if fast_ota {
            pkg_ver.ensure_newer_than(shell_ver).map_err(|_| {
                Error::Manifest(format!(
                    "package.version {:?} must be strictly newer than carried shell version {:?}",
                    pkg.version, self.manifest.version
                ))
            })?;
            if pkg.build <= shell_build {
                return Err(Error::Manifest(format!(
                    "Fast OTA package.build {} must strictly exceed carried shell build {shell_build}",
                    pkg.build
                )));
            }
        } else {
            if pkg.build != shell_build {
                return Err(Error::Manifest(format!(
                    "package.build {} does not match signed build {shell_build}",
                    pkg.build
                )));
            }
            if self.package_commit_sha.is_some() {
                return Err(Error::Manifest(
                    "packageCommitSha must be omitted when package.version matches manifest.version"
                        .into(),
                ));
            }
        }

        let (pkg_dir, pkg_name) = url_parent_dir(&pkg.url, "package.url")?;
        if !pkg_name.to_ascii_lowercase().ends_with(".nshpkg") {
            return Err(Error::Manifest(format!(
                "package.url filename {pkg_name:?} must end with .nshpkg"
            )));
        }
        if pkg_ver.is_nightly() {
            let host = crate::https_host(pkg_dir, "package.url")?.trim_end_matches('.');
            let suffix = format!("/releases/v{}", pkg.version);
            if !pkg_dir.ends_with(&suffix)
                || host.eq_ignore_ascii_case("github.com")
                || host.to_ascii_lowercase().ends_with(".github.com")
            {
                return Err(Error::Manifest(format!(
                    "nightly package.url must use the update server at {suffix}/"
                )));
            }
        }
        if !is_valid_sha256_hex(&pkg.sha256) {
            return Err(Error::Manifest(format!(
                "package.sha256 {:?} is not a valid 64-hex SHA-256 digest",
                pkg.sha256
            )));
        }
        if !pkg.size.is_some_and(|s| s > 0) {
            return Err(Error::Manifest(
                "package.size must be a positive integer".into(),
            ));
        }
        if !nsh_updater::version_at_least(&pkg.min_runtime, "0.0.0") {
            return Err(Error::Manifest(format!(
                "package.minRuntime {:?} is not a valid MAJOR.MINOR.PATCH version",
                pkg.min_runtime
            )));
        }
        let pkg_origin = url_origin(&pkg.url, "package.url")?;
        let mut seen_pkg_bases = BTreeSet::new();
        for (idx, delta) in pkg.deltas.iter().enumerate() {
            let label = format!("package.deltas[{idx}]");
            validate_delta_entry(delta, &label)?;
            let (delta_dir, _) = url_parent_dir(&delta.url, &format!("{label}.url"))?;
            if delta_dir != pkg_dir {
                return Err(Error::Manifest(format!(
                    "{label}.url must share the package release directory {pkg_dir:?}"
                )));
            }
            if !seen_pkg_bases.insert(delta.base.to_ascii_lowercase()) {
                return Err(Error::Manifest(format!(
                    "duplicate package delta base {:?}",
                    delta.base
                )));
            }
        }

        let pkg_version_suffix = format!("/v{}", pkg.version);
        let releases_root = pkg_dir
            .strip_suffix(&pkg_version_suffix)
            .filter(|root| root.ends_with("/releases") || root.ends_with("/releases/download"));

        let expected_shell_dir = if fast_ota {
            let root = releases_root.ok_or_else(|| {
                Error::Manifest(format!(
                    "Fast OTA package.url directory {pkg_dir:?} must end with /releases/v{} or /releases/download/v{}",
                    pkg.version, pkg.version
                ))
            })?;
            format!("{root}/v{}", self.manifest.version)
        } else {
            pkg_dir.to_owned()
        };

        for (platform, asset) in &self.manifest.platforms {
            if !is_desktop_platform(platform) {
                continue;
            }
            let asset_label = format!("platforms.{platform}.url");
            let (asset_dir, _) = url_parent_dir(&asset.url, &asset_label)?;
            let asset_origin = url_origin(&asset.url, &asset_label)?;
            if asset_origin != pkg_origin {
                return Err(Error::Manifest(format!(
                    "platforms.{platform}.url origin {asset_origin:?} does not match package origin {pkg_origin:?}"
                )));
            }
            if asset_dir != expected_shell_dir {
                return Err(Error::Manifest(format!(
                    "platforms.{platform}.url directory {asset_dir:?} must match shell release directory {expected_shell_dir:?}"
                )));
            }
            for (idx, delta) in asset.deltas.iter().enumerate() {
                let label = format!("platforms.{platform}.deltas[{idx}]");
                validate_delta_entry(delta, &label)?;
                let (delta_dir, _) = url_parent_dir(&delta.url, &format!("{label}.url"))?;
                if delta_dir != asset_dir {
                    return Err(Error::Manifest(format!(
                        "{label}.url must share the {platform} asset directory {asset_dir:?}"
                    )));
                }
            }
        }
        for (locale, notes_file) in &self.manifest.localized_notes {
            let (notes_dir, _) =
                url_parent_dir(&notes_file.url, &format!("localizedNotes.{locale}.url"))?;
            if notes_dir != pkg_dir {
                return Err(Error::Manifest(format!(
                    "localizedNotes.{locale}.url directory {notes_dir:?} must match package release directory {pkg_dir:?}"
                )));
            }
        }
        Ok(())
    }

    fn validate_main_page(&self, effective_ver: &CalVer) -> Result<(), Error> {
        let base = self
            .release_page
            .as_deref()
            .and_then(|page| page.strip_suffix("/index.html"))
            .ok_or_else(|| Error::Manifest("main releasePage must end in /index.html".into()))?;
        let host = crate::https_host(base, "releasePage")?.trim_end_matches('.');
        let suffix = format!("/releases/v{}", effective_ver.raw);
        if !base.ends_with(&suffix)
            || base.contains(['?', '#', '\\'])
            || host.eq_ignore_ascii_case("github.com")
            || host.to_ascii_lowercase().ends_with(".github.com")
        {
            return Err(Error::Manifest(format!(
                "main releasePage must use the update server at {suffix}/index.html"
            )));
        }
        let expected_shell_dir = if self.is_fast_ota() {
            let releases_root = base
                .strip_suffix(&format!("/v{}", effective_ver.raw))
                .ok_or_else(|| {
                    Error::Manifest("main releasePage missing effective version suffix".into())
                })?;
            format!("{releases_root}/v{}", self.manifest.version)
        } else {
            base.to_owned()
        };
        let mut has_desktop = false;
        for (platform, asset) in &self.manifest.platforms {
            if !is_desktop_platform(platform) {
                continue;
            }
            has_desktop = true;
            if asset.url.rsplit_once('/')
                != Some((expected_shell_dir.as_str(), url_basename(&asset.url)?))
            {
                return Err(Error::Manifest(format!(
                    "main releasePage must share the {platform} asset directory"
                )));
            }
            for (idx, delta) in asset.deltas.iter().enumerate() {
                let label = format!("platforms.{platform}.deltas[{idx}]");
                validate_delta_entry(delta, &label)?;
                let (delta_dir, _) = url_parent_dir(&delta.url, &format!("{label}.url"))?;
                if delta_dir != expected_shell_dir.as_str() {
                    return Err(Error::Manifest(format!(
                        "main releasePage must share the {label} directory"
                    )));
                }
            }
        }
        for (locale, notes_file) in &self.manifest.localized_notes {
            let (notes_dir, _) =
                url_parent_dir(&notes_file.url, &format!("localizedNotes.{locale}.url"))?;
            if notes_dir != base {
                return Err(Error::Manifest(format!(
                    "main releasePage must share the localizedNotes.{locale} directory"
                )));
            }
        }
        if let Some(pkg) = &self.manifest.package {
            let (pkg_dir, _) = url_parent_dir(&pkg.url, "package.url")?;
            if pkg_dir != base {
                return Err(Error::Manifest(format!(
                    "main releasePage must share the package release directory {pkg_dir:?}"
                )));
            }
            return Ok(());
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
    /// Optional signed `.nshpkg` code package to attach as `Manifest.package`.
    pub package: Option<PathBuf>,
    /// Optional explicit trusted `.nshpkg` root public keys (base64). Required when
    /// attaching `--package` without local desktop Shell archives (e.g. Fast OTA with
    /// `--shell-manifest`).
    pub package_roots: Vec<String>,
    /// Optional previous desktop `(platform, archive_path)` pairs used to generate native deltas.
    pub previous_assets: Vec<(String, PathBuf)>,
    /// Optional previous `.nshpkg` packages used to generate native package deltas.
    pub previous_packages: Vec<PathBuf>,
    /// Optional earlier signed Shell `latest.json` (with sibling `.sig`) whose version,
    /// build, and compatible `platforms` entries are carried forward in a Fast OTA release.
    pub shell_manifest: Option<PathBuf>,
    /// Maximum allowed delta size as a percentage of the full target file (`1..=100`;
    /// `None` defaults to 65).
    pub max_delta_percent: Option<u8>,
    /// Optional lowercase 64-character hex native ABI SHA-256 fingerprint bound into
    /// the signed `latest.json` Shell manifest (`nativeAbiSha256`).
    pub native_abi_sha256: Option<String>,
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
            .field("package", &self.package)
            .field("package_roots", &self.package_roots)
            .field("previous_assets", &self.previous_assets)
            .field("previous_packages", &self.previous_packages)
            .field("shell_manifest", &self.shell_manifest)
            .field("max_delta_percent", &self.max_delta_percent)
            .field("native_abi_sha256", &self.native_abi_sha256)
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
    /// Paths to written `.delta` patch files.
    pub delta_paths: Vec<PathBuf>,
    /// Deltas skipped by the size fuse (formatted as `<target>:<from>`).
    pub skipped_deltas: Vec<String>,
    /// Platform keys included in `latest.json`.
    pub platforms: Vec<String>,
    /// Whether `Manifest.package` was included.
    pub has_package: bool,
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
    /// Optional expected effective release version (`package.version` on Fast OTA,
    /// otherwise `manifest.version`).
    pub expected_version: Option<String>,
    /// Optional trusted `.nshpkg` root public keys (base64) used to verify `package`
    /// trust chains and run `Config::check_package` without fabricating roots.
    pub package_roots: Vec<String>,
}

/// Summary returned by [`verify_feed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyFeedReport {
    /// Verified manifest app ID.
    pub id: String,
    /// Verified Shell / top-level `Manifest.version`.
    pub version: String,
    /// Verified Shell / top-level signed build number.
    pub build: Option<u64>,
    /// Verified Shell / top-level signed commit SHA.
    pub commit_sha: Option<String>,
    /// Verified Fast OTA package commit SHA when it differs from `commit_sha`.
    pub package_commit_sha: Option<String>,
    /// Verified release page URL.
    pub release_page: Option<String>,
    /// Verified signed native ABI SHA-256 fingerprint bound into `latest.json`, if present.
    pub native_abi_sha256: Option<String>,
    /// Verified platform keys.
    pub platforms: Vec<String>,
    /// Verified localized notes locales.
    pub localized_locales: Vec<String>,
    /// Whether the manifest contains a verified `package` (`.nshpkg`) entry.
    pub has_package: bool,
    /// Verified package version string, if `package` is present.
    pub package_version: Option<String>,
    /// Verified package build number, if `package` is present.
    pub package_build: Option<u64>,
    /// Total number of verified delta entries across all platforms and `package`.
    pub delta_count: usize,
    /// Number of local asset files verified by size and SHA-256.
    pub verified_local_assets: usize,
}

impl VerifyFeedReport {
    /// Returns the effective release version (`package_version` when present, else `version`).
    #[must_use]
    pub fn effective_version(&self) -> &str {
        self.package_version
            .as_deref()
            .unwrap_or(self.version.as_str())
    }

    /// Returns the effective release build (`max(build, package_build)`).
    #[must_use]
    pub fn effective_build(&self) -> Option<u64> {
        let shell_build = self.build?;
        Some(match self.package_build {
            Some(pkg_build) => shell_build.max(pkg_build),
            None => shell_build,
        })
    }

    /// Returns the effective source commit SHA (`package_commit_sha` when present,
    /// otherwise `commit_sha`).
    #[must_use]
    pub fn effective_commit_sha(&self) -> Option<&str> {
        self.package_commit_sha
            .as_deref()
            .or(self.commit_sha.as_deref())
    }
}

struct CarriedShell {
    version: String,
    build: u64,
    commit_sha: String,
    native_abi_sha256: Option<String>,
    capabilities: BTreeMap<String, PlatformShellCapability>,
}

/// Builds, signs, writes, and immediately self-verifies an NSH release manifest.
pub fn build_manifest(opts: &BuildManifestOptions) -> Result<BuildManifestReport, Error> {
    if opts.id.trim().is_empty() {
        return Err(Error::Manifest("app id must not be empty".into()));
    }
    let calver = CalVer::parse(&opts.version)?;
    calver.ensure_channel_allowed(opts.channel)?;

    let max_delta_percent = opts.max_delta_percent.unwrap_or(DEFAULT_MAX_DELTA_PERCENT);
    validate_max_delta_percent(max_delta_percent)?;

    let requested_native_abi_sha256 = match &opts.native_abi_sha256 {
        Some(raw) => {
            if !is_valid_lowercase_sha256_hex(raw) {
                return Err(Error::Manifest(format!(
                    "--native-abi-sha256 {raw:?} must be a lowercase 64-character hexadecimal SHA-256 digest"
                )));
            }
            Some(raw.clone())
        }
        None => None,
    };

    if !opts.previous_packages.is_empty() && opts.package.is_none() {
        return Err(Error::InvalidArgument(
            "--previous-package requires --package".into(),
        ));
    }
    if !opts.package_roots.is_empty() && opts.package.is_none() {
        return Err(Error::InvalidArgument(
            "--package-root requires --package".into(),
        ));
    }
    if opts.shell_manifest.is_some() {
        if opts.package.is_none() {
            return Err(Error::InvalidArgument(
                "--shell-manifest is only valid for Fast OTA releases with --package".into(),
            ));
        }
        if !opts.assets.is_empty() || !opts.previous_assets.is_empty() {
            return Err(Error::InvalidArgument(
                "--shell-manifest carries earlier Shell archives and cannot be combined with --asset or --previous"
                    .into(),
            ));
        }
    }
    let explicit_package_roots = validate_package_roots(&opts.package_roots)?;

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

    let mut seen_output_filenames: BTreeSet<String> = [
        nsh_updater::MANIFEST,
        nsh_updater::SIGNATURE,
        "metadata.json",
        "SHA256SUMS.txt",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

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
        seen_output_filenames.insert(filename.clone());
        let file_bytes = format!("{body}\n").into_bytes();
        let digest = sha256_hex(&file_bytes);
        let url = format!("{base_url}/{filename}");
        validate_https_url(&url, &format!("localizedNotes.{locale}"))?;
        staged_localized.push((locale.clone(), filename, file_bytes, url, digest));
    }

    let mut platforms = BTreeMap::<String, Asset>::new();
    let mut asset_sources = BTreeMap::<String, (PathBuf, String)>::new();
    let mut inspected_archives = Vec::<(String, InspectArchiveReport)>::new();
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
        if !seen_asset_filenames.insert(filename.clone())
            || !seen_output_filenames.insert(filename.clone())
        {
            return Err(Error::Manifest(format!(
                "duplicate or reserved asset filename {filename:?}"
            )));
        }
        validate_platform_asset_extension(platform, &filename)?;

        if let Ok(archive_platform) = Platform::from_str(platform) {
            let lower = filename.to_ascii_lowercase();
            if lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
                let report = inspect_archive(&InspectArchiveOptions {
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
                inspected_archives.push((platform.clone(), report));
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
        asset_sources.insert(platform.clone(), (path.clone(), filename));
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

    let mut carried_shell: Option<CarriedShell> = None;
    if let Some(shell_path) = &opts.shell_manifest {
        let shell_bytes = fs::read(shell_path).map_err(|e| Error::io(shell_path, e))?;
        let shell_sig_path = shell_path.with_added_extension("sig");
        let shell_sig = fs::read(&shell_sig_path).map_err(|e| Error::io(&shell_sig_path, e))?;
        verify(&expected_pk, &shell_bytes, &shell_sig)?;

        let shell: ReleaseManifest =
            serde_json::from_slice(&shell_bytes).map_err(|e| Error::json(shell_path, e))?;
        if shell.manifest.id != opts.id {
            return Err(Error::Manifest(format!(
                "shell manifest id {:?} does not match {:?}",
                shell.manifest.id, opts.id
            )));
        }
        shell.validate_source(opts.channel)?;
        let shell_ver = CalVer::parse(&shell.manifest.version)?;
        shell.validate_identity(&shell_ver)?;
        ensure_shell_allowed_for_channel(&shell_ver, opts.channel)?;

        let shell_build = shell.build.ok_or_else(|| {
            Error::Manifest(format!(
                "shell manifest {} is missing signed \"build\"",
                shell_path.display()
            ))
        })?;
        let shell_commit_sha = shell.commit_sha.ok_or_else(|| {
            Error::Manifest(format!(
                "shell manifest {} is missing signed \"commitSha\"",
                shell_path.display()
            ))
        })?;
        calver.ensure_newer_than(&shell_ver)?;
        if opts.expected_build <= shell_build {
            return Err(Error::Manifest(format!(
                "Fast OTA build {} must strictly exceed carried shell build {shell_build}",
                opts.expected_build
            )));
        }
        let shell_caps = shell.shell_capabilities.ok_or_else(|| {
            Error::Manifest(format!(
                "shell manifest {} does not declare verified shellCapabilities (packages.roots and per-platform host profiles) and cannot host Fast OTA updates",
                shell_path.display()
            ))
        })?;
        if shell.manifest.platforms.is_empty() {
            return Err(Error::Manifest(format!(
                "shell manifest {} has no platforms to carry forward",
                shell_path.display()
            )));
        }
        for (platform, asset) in shell.manifest.platforms {
            validate_platform_key(&platform)?;
            if platforms.contains_key(&platform) {
                return Err(Error::Manifest(format!(
                    "duplicate platform key {platform:?} across current inputs and --shell-manifest"
                )));
            }
            validate_https_url(&asset.url, &format!("shell.platforms.{platform}.url"))?;
            platforms.insert(platform, asset);
        }
        carried_shell = Some(CarriedShell {
            version: shell.manifest.version,
            build: shell_build,
            commit_sha: shell_commit_sha,
            native_abi_sha256: shell.native_abi_sha256,
            capabilities: shell_caps,
        });
    }

    let shell_capabilities: Option<BTreeMap<String, PlatformShellCapability>> =
        if let Some(shell) = &carried_shell {
            Some(shell.capabilities.clone())
        } else if !inspected_archives.is_empty()
            && inspected_archives
                .iter()
                .all(|(_, rep)| rep.has_packages && !rep.package_roots.is_empty())
        {
            let mut caps = BTreeMap::new();
            for (platform, rep) in &inspected_archives {
                caps.insert(
                    platform.clone(),
                    PlatformShellCapability::from_host_profile(
                        &rep.resolved_host_profile(),
                        rep.package_roots.clone(),
                    ),
                );
            }
            let covers_all_desktop = platforms
                .keys()
                .filter(|p| Platform::from_str(p).is_ok())
                .all(|p| caps.contains_key(p));
            covers_all_desktop.then_some(caps)
        } else {
            None
        };

    let mut package_info: Option<(PathBuf, String, PackageAsset)> = None;
    if let Some(pkg_path) = &opts.package {
        let filename = pkg_path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| {
                Error::Manifest(format!("invalid package filename: {}", pkg_path.display()))
            })?
            .to_owned();
        if !filename.to_ascii_lowercase().ends_with(".nshpkg") {
            return Err(Error::Manifest(format!(
                "--package file {filename:?} must end with .nshpkg"
            )));
        }
        if !seen_output_filenames.insert(filename.clone()) {
            return Err(Error::Manifest(format!(
                "duplicate or reserved package filename {filename:?}"
            )));
        }
        let pkg_bytes = fs::read(pkg_path).map_err(|e| Error::io(pkg_path, e))?;
        if pkg_bytes.is_empty() {
            return Err(Error::Manifest(format!(
                "package file {} is empty",
                pkg_path.display()
            )));
        }
        let header = nsh_package::verify_signature(&pkg_bytes)?;
        if header.extension().is_some() {
            return Err(Error::Manifest(format!(
                "package {} is an extension package, not an app package",
                pkg_path.display()
            )));
        }
        if header.app().id != opts.id {
            return Err(Error::Manifest(format!(
                "package app id {:?} does not match expected {:?}",
                header.app().id,
                opts.id
            )));
        }
        if header.app().version != opts.version {
            return Err(Error::Manifest(format!(
                "package version {:?} does not match expected {:?}",
                header.app().version,
                opts.version
            )));
        }
        if header.app().build != opts.expected_build {
            return Err(Error::Manifest(format!(
                "package build {} does not match expected {}",
                header.app().build,
                opts.expected_build
            )));
        }

        let reqs = header.requirements();
        if !inspected_archives.is_empty() {
            for (platform, rep) in &inspected_archives {
                if !rep.has_packages || rep.package_roots.is_empty() {
                    return Err(Error::Manifest(format!(
                        "Shell archive for platform {platform:?} lacks packages.roots in nsh-updater.json and cannot verify --package updates"
                    )));
                }
                verify_package_against_roots(&pkg_bytes, &rep.package_roots, &opts.id).map_err(
                    |e| {
                        Error::Manifest(format!(
                            "Shell archive for platform {platform:?} packages.roots cannot verify package: {e}"
                        ))
                    },
                )?;
                let host = rep.resolved_host_profile();
                host.check(&reqs).map_err(|why| {
                    Error::Manifest(format!(
                        "package requirements incompatible with shell host profile for platform {platform:?}: {why}"
                    ))
                })?;
            }
            if !explicit_package_roots.is_empty() {
                verify_package_against_roots(&pkg_bytes, &explicit_package_roots, &opts.id)?;
            }
        } else if let Some(shell) = &carried_shell {
            for (platform, cap) in &shell.capabilities {
                verify_package_against_roots(&pkg_bytes, &cap.package_roots, &opts.id).map_err(
                    |e| {
                        Error::Manifest(format!(
                            "carried shell platform {platform:?} packageRoots cannot verify package: {e}"
                        ))
                    },
                )?;
                let host = cap.to_host_profile();
                host.check(&reqs).map_err(|why| {
                    Error::Manifest(format!(
                        "package requirements incompatible with carried shell host profile for platform {platform:?}: {why}"
                    ))
                })?;
            }
            if !explicit_package_roots.is_empty() {
                verify_package_against_roots(&pkg_bytes, &explicit_package_roots, &opts.id)?;
            }
        } else {
            if explicit_package_roots.is_empty() {
                return Err(Error::InvalidArgument(
                    "building a --package manifest without local desktop Shell archives requires at least one --package-root <base64>"
                        .into(),
                ));
            }
            verify_package_against_roots(&pkg_bytes, &explicit_package_roots, &opts.id)?;
            let host = fallback_shell_host_profile(&opts.version, &platforms);
            host.check(&reqs).map_err(|why| {
                Error::Manifest(format!(
                    "package requirements incompatible with target shell host profile: {why}"
                ))
            })?;
        }

        let pkg_url = format!("{base_url}/{filename}");
        validate_https_url(&pkg_url, "package.url")?;
        let mut pkg_asset = PackageAsset::default();
        pkg_asset.version = header.app().version.clone();
        pkg_asset.build = header.app().build;
        pkg_asset.url = pkg_url;
        pkg_asset.sha256 = sha256_hex(&pkg_bytes);
        pkg_asset.size = Some(pkg_bytes.len() as u64);
        pkg_asset.min_runtime = header.min_runtime().to_owned();
        pkg_asset.requires = reqs.requires;
        pkg_asset.parts = reqs.parts;
        package_info = Some((pkg_path.clone(), filename, pkg_asset));
    }

    if platforms.is_empty() && package_info.is_none() {
        return Err(Error::Manifest(
            "manifest must contain at least one platform asset, link, or --package".into(),
        ));
    }
    for required in &opts.require_platforms {
        if !platforms.contains_key(required) {
            return Err(Error::Manifest(format!(
                "missing required platform {required:?} in manifest"
            )));
        }
    }

    // Validate all `--previous` archive inputs before creating output files.
    let mut planned_archive_deltas = Vec::with_capacity(opts.previous_assets.len());
    let mut seen_platform_from = BTreeSet::new();
    for (platform, prev_path) in &opts.previous_assets {
        let _ = Platform::from_str(platform).map_err(|_| {
            Error::Manifest(format!(
                "--previous platform {platform:?} must be a desktop archive platform"
            ))
        })?;
        let Some((target_path, target_filename)) = asset_sources.get(platform) else {
            return Err(Error::Manifest(format!(
                "--previous {platform} has no matching current --asset for {platform:?}"
            )));
        };
        let from_ver = extract_archive_version(prev_path)?;
        let prev_calver = CalVer::parse(&from_ver)?;
        calver.ensure_newer_than(&prev_calver)?;
        if !seen_platform_from.insert((platform.clone(), from_ver.clone())) {
            return Err(Error::Manifest(format!(
                "duplicate --previous baseline version {from_ver:?} for platform {platform:?}"
            )));
        }
        let delta_filename = format!(
            "{}-from-{from_ver}.delta",
            strip_archive_ext(target_filename)
        );
        if !seen_output_filenames.insert(delta_filename.clone()) {
            return Err(Error::Manifest(format!(
                "delta output filename collision for {delta_filename:?}"
            )));
        }
        planned_archive_deltas.push((
            platform.clone(),
            prev_path.clone(),
            target_path.clone(),
            from_ver,
            delta_filename,
        ));
    }

    // Validate all `--previous-package` inputs before creating output files.
    let mut planned_package_deltas = Vec::with_capacity(opts.previous_packages.len());
    if let Some((target_pkg_path, target_pkg_filename, _)) = &package_info {
        let mut seen_pkg_bases = BTreeSet::new();
        for prev_pkg_path in &opts.previous_packages {
            let prev_bytes = fs::read(prev_pkg_path).map_err(|e| Error::io(prev_pkg_path, e))?;
            let prev_header = nsh_package::verify_signature(&prev_bytes)?;
            if prev_header.extension().is_some() {
                return Err(Error::Manifest(format!(
                    "--previous-package {} is an extension package, not an app package",
                    prev_pkg_path.display()
                )));
            }
            if prev_header.app().id != opts.id {
                return Err(Error::Manifest(format!(
                    "--previous-package {} app id {:?} does not match {:?}",
                    prev_pkg_path.display(),
                    prev_header.app().id,
                    opts.id
                )));
            }
            if prev_header.app().build >= opts.expected_build {
                return Err(Error::Manifest(format!(
                    "--previous-package {} build {} must be older than current build {}",
                    prev_pkg_path.display(),
                    prev_header.app().build,
                    opts.expected_build
                )));
            }
            let base_id = nsh_updater::delta::package_identity(&prev_bytes)?;
            if !seen_pkg_bases.insert(base_id) {
                return Err(Error::Manifest(format!(
                    "duplicate --previous-package baseline identity for {}",
                    prev_pkg_path.display()
                )));
            }
            let from_ver = prev_header.app().version.clone();
            let stem = strip_nshpkg_ext(target_pkg_filename);
            let mut delta_filename = format!("{stem}-from-{from_ver}.delta");
            if !seen_output_filenames.insert(delta_filename.clone()) {
                delta_filename =
                    format!("{stem}-from-{from_ver}-b{}.delta", prev_header.app().build);
                if !seen_output_filenames.insert(delta_filename.clone()) {
                    return Err(Error::Manifest(format!(
                        "package delta output filename collision for {delta_filename:?}"
                    )));
                }
            }
            planned_package_deltas.push((
                prev_pkg_path.clone(),
                target_pkg_path.clone(),
                from_ver,
                delta_filename,
            ));
        }
    }

    // Resolve Shell identity vs Package identity (identical unless Fast OTA carries an earlier Shell).
    let resolved_release_page = opts.release_page.clone().or_else(|| {
        calver
            .is_nightly()
            .then(|| format!("{base_url}/index.html"))
    });
    let (
        manifest_version,
        manifest_build,
        manifest_commit_sha,
        package_commit_sha,
        manifest_native_abi_sha256,
    ) = if let Some(shell) = carried_shell {
        let carried_abi = match (shell.native_abi_sha256, requested_native_abi_sha256) {
            (Some(shell_abi), Some(expected_abi)) => {
                if shell_abi != expected_abi {
                    return Err(Error::Manifest(format!(
                        "--native-abi-sha256 {expected_abi:?} does not match carried shell signed nativeAbiSha256 {shell_abi:?}"
                    )));
                }
                Some(shell_abi)
            }
            (None, Some(_)) => {
                return Err(Error::Manifest(
                    "carried shell manifest is missing signed \"nativeAbiSha256\"; cannot verify --native-abi-sha256"
                        .into(),
                ));
            }
            (shell_abi, None) => shell_abi,
        };
        let pkg_commit = (opts.commit_sha != shell.commit_sha).then(|| opts.commit_sha.clone());
        (
            shell.version,
            shell.build,
            shell.commit_sha,
            pkg_commit,
            carried_abi,
        )
    } else {
        (
            opts.version.clone(),
            opts.expected_build,
            opts.commit_sha.clone(),
            None,
            requested_native_abi_sha256,
        )
    };
    let manifest_calver = CalVer::parse(&manifest_version)?;

    // Validate release identity & URL layout before creating output artifacts on disk.
    {
        let mut preview_localized = BTreeMap::new();
        for (locale, _, _, url, digest) in &staged_localized {
            let mut notes_file = NotesFile::default();
            notes_file.url = url.clone();
            notes_file.sha256 = digest.clone();
            preview_localized.insert(locale.clone(), notes_file);
        }
        let mut preview_manifest = Manifest::default();
        preview_manifest.id = opts.id.clone();
        preview_manifest.version = manifest_version.clone();
        preview_manifest.localized_notes = preview_localized;
        preview_manifest.platforms = platforms.clone();
        preview_manifest.package = package_info.as_ref().map(|(_, _, pkg)| pkg.clone());
        let preview_release = ReleaseManifest {
            manifest: preview_manifest,
            build: Some(manifest_build),
            commit_sha: Some(manifest_commit_sha.clone()),
            package_commit_sha: package_commit_sha.clone(),
            release_page: resolved_release_page.clone(),
            native_abi_sha256: manifest_native_abi_sha256.clone(),
            shell_capabilities: shell_capabilities.clone(),
        };
        preview_release.validate_identity(&manifest_calver)?;
    }

    // Stage all generated artifacts inside a temporary directory under `--out-dir`
    // and publish into `--out-dir` only after `verify_feed` passes.
    let mut stage = StagingDir::new(&opts.out_dir)?;
    let mut staged_filenames = Vec::<String>::new();
    let mut delta_paths = Vec::new();
    let mut skipped_deltas = Vec::new();

    for (platform, prev_path, target_path, from_ver, delta_filename) in planned_archive_deltas {
        let staged_delta = stage.path().join(&delta_filename);
        match build_archive_delta(
            &prev_path,
            &target_path,
            &staged_delta,
            Some(&from_ver),
            max_delta_percent,
        )? {
            DeltaOutcome::Created { mut delta, .. } => {
                delta.url = format!("{base_url}/{delta_filename}");
                validate_https_url(&delta.url, &format!("platforms.{platform}.deltas"))?;
                if let Some(asset) = platforms.get_mut(&platform) {
                    asset.deltas.push(delta);
                }
                delta_paths.push(opts.out_dir.join(&delta_filename));
                staged_filenames.push(delta_filename);
            }
            DeltaOutcome::SkippedTooLarge { from, .. } => {
                skipped_deltas.push(format!("{platform}:{from}"));
            }
        }
    }

    let mut package_asset = package_info.map(|(_, _, pkg)| pkg);
    if let Some(pkg) = package_asset.as_mut() {
        for (prev_pkg_path, target_pkg_path, from_ver, delta_filename) in planned_package_deltas {
            let staged_delta = stage.path().join(&delta_filename);
            match build_package_delta(
                &prev_pkg_path,
                &target_pkg_path,
                &staged_delta,
                Some(&from_ver),
                max_delta_percent,
            )? {
                DeltaOutcome::Created { mut delta, .. } => {
                    delta.url = format!("{base_url}/{delta_filename}");
                    validate_https_url(&delta.url, "package.deltas")?;
                    pkg.deltas.push(delta);
                    delta_paths.push(opts.out_dir.join(&delta_filename));
                    staged_filenames.push(delta_filename);
                }
                DeltaOutcome::SkippedTooLarge { from, .. } => {
                    skipped_deltas.push(format!("package:{from}"));
                }
            }
        }
    }

    let mut localized_notes_map = BTreeMap::new();
    let mut localized_notes_paths = Vec::with_capacity(staged_localized.len());
    for (locale, filename, file_bytes, url, digest) in staged_localized {
        let staged_dest = stage.path().join(&filename);
        fs::write(&staged_dest, &file_bytes).map_err(|e| Error::io(&staged_dest, e))?;
        let mut notes_file = NotesFile::default();
        notes_file.url = url;
        notes_file.sha256 = digest;
        localized_notes_map.insert(locale, notes_file);
        localized_notes_paths.push(opts.out_dir.join(&filename));
        staged_filenames.push(filename);
    }

    let has_package = package_asset.is_some();
    let mut manifest = Manifest::default();
    manifest.id = opts.id.clone();
    manifest.version = manifest_version;
    manifest.notes = Some(default_notes);
    manifest.localized_notes = localized_notes_map;
    manifest.platforms = platforms;
    manifest.package = package_asset;
    let manifest = ReleaseManifest {
        manifest,
        build: Some(manifest_build),
        commit_sha: Some(manifest_commit_sha),
        package_commit_sha,
        release_page: resolved_release_page,
        native_abi_sha256: manifest_native_abi_sha256,
        shell_capabilities,
    };
    manifest.validate_identity(&manifest_calver)?;

    // Serialize once and sign those exact bytes.
    let staged_manifest_path = stage.path().join(nsh_updater::MANIFEST);
    let staged_signature_path = stage.path().join(nsh_updater::SIGNATURE);
    let mut manifest_bytes =
        serde_json::to_vec_pretty(&manifest).map_err(|e| Error::json(&staged_manifest_path, e))?;
    manifest_bytes.push(b'\n');

    let sig = sign(&opts.secret_key, &manifest_bytes)?;
    let sig_bytes = format!("{sig}\n").into_bytes();

    fs::write(&staged_manifest_path, &manifest_bytes)
        .map_err(|e| Error::io(&staged_manifest_path, e))?;
    fs::write(&staged_signature_path, &sig_bytes)
        .map_err(|e| Error::io(&staged_signature_path, e))?;

    // Immediately verify signature, Config::check / Config::check_package simulation, and notes
    // inside the temporary staging directory before publishing anything to `--out-dir`.
    let (feed_report, _, _, _) = verify_feed_bytes(&VerifyFeedOptions {
        feed_dir: stage.path().to_path_buf(),
        expected_id: opts.id.clone(),
        expected_public_key: expected_pk,
        channel: opts.channel,
        assets_dir: None,
        require_platforms: opts.require_platforms.clone(),
        expected_version: Some(opts.version.clone()),
        package_roots: explicit_package_roots,
    })?;

    // Publish auxiliary artifacts first, then `latest.json` and `latest.json.sig`.
    for filename in &staged_filenames {
        replace_file(&stage.path().join(filename), &opts.out_dir.join(filename))?;
    }
    let manifest_path = opts.out_dir.join(nsh_updater::MANIFEST);
    let signature_path = opts.out_dir.join(nsh_updater::SIGNATURE);
    replace_file(&staged_manifest_path, &manifest_path)?;
    replace_file(&staged_signature_path, &signature_path)?;
    stage.mark_published();

    Ok(BuildManifestReport {
        manifest_path,
        signature_path,
        localized_notes_paths,
        delta_paths,
        skipped_deltas,
        platforms: feed_report.platforms,
        has_package,
        manifest_sha256: sha256_hex(&manifest_bytes),
    })
}

/// Verifies a signed feed directory (`latest.json`, `latest.json.sig`,
/// localized notes hashes, channel policy, `Config::check` simulation, and
/// optional local asset digests).
pub fn verify_feed(opts: &VerifyFeedOptions) -> Result<VerifyFeedReport, Error> {
    verify_feed_bytes(opts).map(|(report, _, _, _)| report)
}

fn verify_feed_bytes(
    opts: &VerifyFeedOptions,
) -> Result<(VerifyFeedReport, CalVer, CalVer, Vec<u8>), Error> {
    let expected_pk = validate_public_key(&opts.expected_public_key)?;
    let explicit_package_roots = validate_package_roots(&opts.package_roots)?;

    let manifest_path = opts.feed_dir.join(nsh_updater::MANIFEST);
    let sig_path = opts.feed_dir.join(nsh_updater::SIGNATURE);
    let manifest_bytes = fs::read(&manifest_path).map_err(|e| Error::io(&manifest_path, e))?;
    let sig_bytes = fs::read(&sig_path).map_err(|e| Error::io(&sig_path, e))?;

    verify(&expected_pk, &manifest_bytes, &sig_bytes)?;

    let release: ReleaseManifest =
        serde_json::from_slice(&manifest_bytes).map_err(|e| Error::json(&manifest_path, e))?;
    release.validate_source(opts.channel)?;
    let shell_calver = CalVer::parse(&release.manifest.version)?;
    release.validate_identity(&shell_calver)?;
    let effective_calver = CalVer::parse(release.effective_release_version())?;
    let is_fast_ota = release.is_fast_ota();
    let manifest = release.manifest;
    if manifest.id != opts.expected_id {
        return Err(Error::Manifest(format!(
            "manifest id {:?} does not match expected {:?}",
            manifest.id, opts.expected_id
        )));
    }

    effective_calver.ensure_channel_allowed(opts.channel)?;
    if is_fast_ota {
        ensure_shell_allowed_for_channel(&shell_calver, opts.channel)?;
    }
    if let Some(expected_ver) = &opts.expected_version
        && &effective_calver.raw != expected_ver
    {
        return Err(Error::Manifest(format!(
            "manifest effective version {:?} does not match expected {expected_ver:?}",
            effective_calver.raw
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

    if manifest.platforms.is_empty() && manifest.package.is_none() {
        return Err(Error::Manifest(
            "manifest has no platform entries or package".into(),
        ));
    }
    for required in &opts.require_platforms {
        if !manifest.platforms.contains_key(required) {
            return Err(Error::Manifest(format!(
                "manifest is missing required platform {required:?}"
            )));
        }
    }

    // Simulate a real client Config::check for Shell updates (never fabricate packages.roots).
    let mut sim_config = Config::default();
    sim_config.id = opts.expected_id.clone();
    sim_config.version = "0.0.0".to_owned();
    sim_config.public_key = Some(expected_pk);
    let url = format!(
        "https://updates.dangovr.dev/dangofbt/{}/latest.json",
        opts.channel
    );
    if opts.channel == Channel::Stable {
        sim_config.url = Some(url);
    } else {
        let name = opts.channel.as_str();
        sim_config.channels.insert(name.to_owned(), url);
        sim_config = sim_config.channel(name)?;
    }
    sim_config.validate()?;

    let mut at_shell_config = sim_config.clone();
    at_shell_config.version = manifest.version.clone();

    let pkg_dir_owned = manifest
        .package
        .as_ref()
        .map(|pkg| url_parent_dir(&pkg.url, "package.url").map(|(dir, _)| dir.to_owned()))
        .transpose()?;

    let mut verified_local_assets = 0usize;
    let mut delta_count = 0usize;
    let mut inspected_local_archives = BTreeMap::<String, InspectArchiveReport>::new();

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
        if at_shell_config
            .check(&manifest_bytes, Some(&sig_bytes), platform)?
            .is_some()
        {
            return Err(Error::Manifest(format!(
                "Config::check unexpectedly offered platform {platform:?} to a client already on shell version {:?}",
                manifest.version
            )));
        }

        let is_current_release_asset = match &pkg_dir_owned {
            Some(pkg_dir) => {
                let (asset_dir, _) =
                    url_parent_dir(&asset.url, &format!("platforms.{platform}.url"))?;
                asset_dir == pkg_dir.as_str()
            }
            None => true,
        };

        let mut seen_from = BTreeSet::new();
        let asset_dir = if asset.deltas.is_empty() {
            None
        } else {
            Some(url_parent_dir(&asset.url, &format!("platforms.{platform}.url"))?.0)
        };
        for (idx, delta) in asset.deltas.iter().enumerate() {
            let label = format!("platforms.{platform}.deltas[{idx}]");
            validate_delta_entry(delta, &label)?;
            if !seen_from.insert(delta.from.as_str()) {
                return Err(Error::Manifest(format!(
                    "platform {platform:?} has duplicate delta from version {:?}",
                    delta.from
                )));
            }
            if let Some(dir) = asset_dir {
                let (delta_dir, _) = url_parent_dir(&delta.url, &format!("{label}.url"))?;
                if delta_dir != dir {
                    return Err(Error::Manifest(format!(
                        "{label}.url must share the {platform} asset directory {dir:?}"
                    )));
                }
            }
            if semver::Version::parse(&delta.from).is_ok() {
                let mut delta_sim = sim_config.clone();
                delta_sim.version = delta.from.clone();
                let offered = delta_sim
                    .check(&manifest_bytes, Some(&sig_bytes), platform)?
                    .ok_or_else(|| {
                        Error::Manifest(format!(
                            "Config::check from {:?} did not offer platform {platform:?}",
                            delta.from
                        ))
                    })?;
                if offered.delta.as_ref() != Some(delta) {
                    return Err(Error::Manifest(format!(
                        "Config::check from {:?} delta mismatch for platform {platform:?}",
                        delta.from
                    )));
                }
            }
            if let Some(assets_dir) = &opts.assets_dir
                && is_current_release_asset
            {
                let filename = url_basename(&delta.url)?;
                let delta_path = resolve_local_file(&opts.feed_dir, Some(assets_dir), filename);
                verify_local_file_digest(&delta_path, &delta.sha256, delta.size)?;
                verified_local_assets += 1;
            }
            delta_count += 1;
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
                    if is_current_release_asset || asset_path.is_file() {
                        verify_local_file_digest(&asset_path, expected_sha, expected_size)?;
                        verified_local_assets += 1;
                        if let Ok(archive_platform) = Platform::from_str(platform) {
                            let lower = filename.to_ascii_lowercase();
                            if lower.ends_with(".zip")
                                || lower.ends_with(".tar.gz")
                                || lower.ends_with(".tgz")
                            {
                                let actual_ver = extract_archive_version(&asset_path)?;
                                if actual_ver != manifest.version {
                                    return Err(Error::Manifest(format!(
                                        "local Shell archive {} has nsh/app.json version {actual_ver:?}, which does not match manifest version {:?}",
                                        asset_path.display(),
                                        manifest.version
                                    )));
                                }
                                if manifest.package.is_some()
                                    || release.shell_capabilities.is_some()
                                {
                                    let rep = inspect_archive(&InspectArchiveOptions {
                                        path: asset_path.clone(),
                                        platform: archive_platform,
                                        expected_id: opts.expected_id.clone(),
                                        expected_version: manifest.version.clone(),
                                        expected_build: release.build,
                                        expected_public_key: None,
                                        managed: false,
                                        require_updater: true,
                                        app_name: "DangoFBT".to_owned(),
                                    })?;
                                    if !rep.has_packages || rep.package_roots.is_empty() {
                                        return Err(Error::Manifest(format!(
                                            "local Shell archive {} lacks packages.roots in nsh-updater.json",
                                            asset_path.display()
                                        )));
                                    }
                                    if let Some(caps) = &release.shell_capabilities {
                                        let actual_cap = PlatformShellCapability::from_host_profile(
                                            &rep.resolved_host_profile(),
                                            rep.package_roots.clone(),
                                        );
                                        match caps.get(platform) {
                                            Some(declared) if declared == &actual_cap => {}
                                            Some(_) => {
                                                return Err(Error::Manifest(format!(
                                                    "local Shell archive {} capabilities do not match signed shellCapabilities.{platform}",
                                                    asset_path.display()
                                                )));
                                            }
                                            None => {
                                                return Err(Error::Manifest(format!(
                                                    "signed shellCapabilities is missing inspected local platform {platform:?}"
                                                )));
                                            }
                                        }
                                    }
                                    inspected_local_archives.insert(platform.clone(), rep);
                                }
                            }
                        }
                    }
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

    let (has_package, package_version, package_build) = if let Some(pkg) = &manifest.package {
        let pkg_reqs = pkg.requirements();
        let shell_build = release.build.unwrap_or(0);
        let offer_build = if is_fast_ota {
            shell_build
        } else {
            shell_build.saturating_sub(1)
        };

        let mut platform_checks: Vec<(String, Vec<String>, HostProfile)> = Vec::new();
        if let Some(caps) = &release.shell_capabilities {
            for (platform, cap) in caps {
                platform_checks.push((
                    platform.clone(),
                    cap.package_roots.clone(),
                    cap.to_host_profile(),
                ));
            }
        } else if !inspected_local_archives.is_empty() {
            for (platform, rep) in &inspected_local_archives {
                platform_checks.push((
                    platform.clone(),
                    rep.package_roots.clone(),
                    rep.resolved_host_profile(),
                ));
            }
        }

        if platform_checks.is_empty() {
            let fallback_host = fallback_shell_host_profile(&manifest.version, &manifest.platforms);
            fallback_host.check(&pkg_reqs).map_err(|why| {
                Error::Manifest(format!(
                    "package requirements incompatible with target shell host profile: {why}"
                ))
            })?;
            if !explicit_package_roots.is_empty() {
                simulate_check_package(
                    &sim_config,
                    opts.channel,
                    &explicit_package_roots,
                    &manifest_bytes,
                    &sig_bytes,
                    offer_build,
                    pkg,
                    &fallback_host,
                    "explicit --package-root",
                )?;
            } else if opts.assets_dir.is_some() {
                return Err(Error::Manifest(
                    "verifying a feed with local package assets requires signed shellCapabilities, --package-root, or a local Shell archive with packages.roots"
                        .into(),
                ));
            }
        } else {
            for (platform, roots, host) in &platform_checks {
                host.check(&pkg_reqs).map_err(|why| {
                    Error::Manifest(format!(
                        "package requirements incompatible with shell host profile for platform {platform:?}: {why}"
                    ))
                })?;
                simulate_check_package(
                    &sim_config,
                    opts.channel,
                    roots,
                    &manifest_bytes,
                    &sig_bytes,
                    offer_build,
                    pkg,
                    host,
                    platform,
                )?;
            }
            if !explicit_package_roots.is_empty() {
                for (platform, _, host) in &platform_checks {
                    simulate_check_package(
                        &sim_config,
                        opts.channel,
                        &explicit_package_roots,
                        &manifest_bytes,
                        &sig_bytes,
                        offer_build,
                        pkg,
                        host,
                        platform,
                    )?;
                }
            }
        }

        if let Some(assets_dir) = &opts.assets_dir {
            let pkg_filename = url_basename(&pkg.url)?;
            let pkg_path = resolve_local_file(assets_dir, Some(&opts.feed_dir), pkg_filename);
            let pkg_size = pkg
                .size
                .ok_or_else(|| Error::Manifest("package.size is required".into()))?;
            verify_local_file_digest(&pkg_path, &pkg.sha256, pkg_size)?;
            let pkg_bytes = fs::read(&pkg_path).map_err(|e| Error::io(&pkg_path, e))?;

            let mut verified_pkg: Option<nsh_package::VerifiedPackage> = None;
            for (platform, roots, _) in &platform_checks {
                let verified =
                    verify_package_against_roots(&pkg_bytes, roots, &manifest.id).map_err(|e| {
                        Error::Manifest(format!(
                            "local package {} failed root verification for platform {platform:?}: {e}",
                            pkg_path.display()
                        ))
                    })?;
                if verified_pkg.is_none() {
                    verified_pkg = Some(verified);
                }
            }
            if !explicit_package_roots.is_empty() {
                let verified = verify_package_against_roots(
                    &pkg_bytes,
                    &explicit_package_roots,
                    &manifest.id,
                )?;
                if verified_pkg.is_none() {
                    verified_pkg = Some(verified);
                }
            }
            let verified_pkg = verified_pkg.ok_or_else(|| {
                Error::Manifest(
                    "verifying a feed with local package assets requires signed shellCapabilities, --package-root, or a local Shell archive with packages.roots"
                        .into(),
                )
            })?;
            if verified_pkg.app.version != pkg.version || verified_pkg.app.build != pkg.build {
                return Err(Error::Manifest(format!(
                    "local package {} header ({} build {}) does not match manifest package ({} build {})",
                    pkg_path.display(),
                    verified_pkg.app.version,
                    verified_pkg.app.build,
                    pkg.version,
                    pkg.build
                )));
            }
            if verified_pkg.requirements != pkg_reqs {
                return Err(Error::Manifest(format!(
                    "local package {} requirements do not match manifest package entry",
                    pkg_path.display()
                )));
            }
            verified_local_assets += 1;

            for delta in &pkg.deltas {
                let delta_filename = url_basename(&delta.url)?;
                let delta_path =
                    resolve_local_file(&opts.feed_dir, Some(assets_dir), delta_filename);
                verify_local_file_digest(&delta_path, &delta.sha256, delta.size)?;
                verified_local_assets += 1;
            }
        }
        delta_count += pkg.deltas.len();
        (true, Some(pkg.version.clone()), Some(pkg.build))
    } else {
        (false, None, None)
    };

    let mut localized_locales = Vec::with_capacity(manifest.localized_notes.len());
    for (locale, notes_file) in &manifest.localized_notes {
        validate_https_url(&notes_file.url, &format!("localizedNotes.{locale}.url"))?;
        let filename = url_basename(&notes_file.url)?;
        let notes_path = resolve_local_file(&opts.feed_dir, opts.assets_dir.as_deref(), filename);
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
            package_commit_sha: release.package_commit_sha,
            release_page: release.release_page,
            native_abi_sha256: release.native_abi_sha256,
            platforms: manifest.platforms.keys().cloned().collect(),
            localized_locales,
            has_package,
            package_version,
            package_build,
            delta_count,
            verified_local_assets,
        },
        shell_calver,
        effective_calver,
        manifest_bytes,
    ))
}

pub(crate) fn read_non_empty_utf8(path: &Path, label: &str) -> Result<String, Error> {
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

pub(crate) fn validate_locale_tag(locale: &str) -> Result<(), Error> {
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
    /// Optional trusted `.nshpkg` root public keys (base64) forwarded to candidate feed verification.
    pub package_roots: Vec<String>,
}

/// Summary produced by [`check_promotion`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckPromotionReport {
    /// Verified effective candidate release version (`package.version` on Fast OTA,
    /// otherwise `manifest.version`).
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

    let (feed, candidate_shell_ver, candidate_effective_ver, candidate_bytes) =
        verify_feed_bytes(&VerifyFeedOptions {
            feed_dir: opts.candidate_feed_dir.clone(),
            expected_id: opts.expected_id.clone(),
            expected_public_key: opts.expected_public_key.clone(),
            channel: opts.channel,
            assets_dir: opts.candidate_assets_dir.clone(),
            require_platforms: opts.require_platforms.clone(),
            expected_version: None,
            package_roots: opts.package_roots.clone(),
        })?;
    let candidate_shell_build = feed
        .build
        .ok_or_else(|| Error::Manifest("promotion requires a signed build and commitSha".into()))?;
    let candidate_effective_build = feed
        .effective_build()
        .ok_or_else(|| Error::Manifest("promotion requires a signed build and commitSha".into()))?;
    let candidate_effective_sha = feed
        .effective_commit_sha()
        .ok_or_else(|| Error::Manifest("promotion requires a signed build and commitSha".into()))?;
    let candidate_is_fast_ota = feed
        .package_version
        .as_deref()
        .is_some_and(|pv| pv != feed.version.as_str());
    if let Some(expected) = opts.candidate_build
        && candidate_effective_build != expected
    {
        return Err(Error::Manifest(format!(
            "signed effective build {candidate_effective_build} differs from candidate build {expected}"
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
        let (live_effective_build, paired_equal_build) = if let Some(path) = path {
            let bytes = fs::read(path).map_err(|e| Error::io(path, e))?;
            let release = read_live(path, &bytes, opts)?;
            release.validate_source(channel)?;
            // A retry must match the signed assets and notes, not just the version and build.
            if bytes == candidate_bytes {
                candidate_effective_ver.ensure_channel_allowed(channel)?;
                if candidate_is_fast_ota {
                    ensure_shell_allowed_for_channel(&candidate_shell_ver, channel)?;
                }
                resumed |= channel == opts.channel || opts.channel == Channel::Stable;
                continue;
            }
            let live_shell_ver = CalVer::parse(&release.manifest.version)?;
            release.validate_identity(&live_shell_ver)?;
            let live_effective_ver = CalVer::parse(release.effective_release_version())?;
            live_effective_ver.ensure_channel_allowed(channel)?;
            if release.is_fast_ota() {
                ensure_shell_allowed_for_channel(&live_shell_ver, channel)?;
            }
            let live_shell_build = release.build.or(legacy_build).ok_or_else(|| {
                Error::Manifest(format!(
                    "missing live {channel} build; supply --live-{channel}-build"
                ))
            })?;
            let live_effective_build =
                release
                    .effective_release_build(legacy_build)
                    .ok_or_else(|| {
                        Error::Manifest(format!(
                            "missing live {channel} build; supply --live-{channel}-build"
                        ))
                    })?;
            if channel == opts.channel
                || (opts.channel == Channel::Beta && channel == Channel::Stable)
            {
                if candidate_shell_build < live_shell_build {
                    return Err(Error::Manifest(format!(
                        "candidate shell build {candidate_shell_build} downgrades live {channel} shell build {live_shell_build}"
                    )));
                }
                if candidate_shell_ver.semver < live_shell_ver.semver {
                    return Err(Error::Manifest(format!(
                        "candidate shell version {} downgrades live {channel} shell version {}",
                        candidate_shell_ver.raw, live_shell_ver.raw
                    )));
                }
            }
            match (opts.channel, channel) {
                (Channel::Stable, Channel::Beta) => {
                    advance_beta = candidate_effective_ver.semver > live_effective_ver.semver
                        && live_effective_build < candidate_effective_build
                        && candidate_shell_ver.semver >= live_shell_ver.semver
                        && candidate_shell_build >= live_shell_build;
                }
                (Channel::Stable | Channel::Beta, Channel::Nightly) => {}
                _ => candidate_effective_ver.ensure_newer_than(&live_effective_ver)?,
            }
            let same_core = (
                candidate_effective_ver.yy,
                candidate_effective_ver.month,
                candidate_effective_ver.patch,
            ) == (
                live_effective_ver.yy,
                live_effective_ver.month,
                live_effective_ver.patch,
            );
            let paired_equal_build = same_core
                && live_effective_build == candidate_effective_build
                && release.effective_commit_sha() == Some(candidate_effective_sha)
                && ((opts.channel == Channel::Beta
                    && channel == Channel::Nightly
                    && candidate_effective_ver.is_beta()
                    && live_effective_ver.is_nightly())
                    || (opts.channel == Channel::Nightly
                        && channel == Channel::Beta
                        && candidate_effective_ver.is_nightly()
                        && live_effective_ver.is_beta()));
            (live_effective_build, paired_equal_build)
        } else if let Some(build) = legacy_build {
            (build, false)
        } else {
            continue;
        };
        validate_build_number(live_effective_build)?;
        if (live_effective_build == candidate_effective_build && !paired_equal_build)
            || (channel == opts.channel && live_effective_build > candidate_effective_build)
        {
            return Err(Error::Manifest(format!(
                "candidate build {candidate_effective_build} must exceed live {channel} build {live_effective_build}"
            )));
        }
        highest_build = highest_build.max(live_effective_build);
    }
    if !resumed && candidate_effective_build < highest_build {
        return Err(Error::Manifest(format!(
            "candidate build {candidate_effective_build} is below live build {highest_build}"
        )));
    }

    Ok(CheckPromotionReport {
        version: feed.effective_version().to_owned(),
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

fn url_parent_dir<'a>(url: &'a str, label: &str) -> Result<(&'a str, &'a str), Error> {
    validate_https_url(url, label)?;
    if url.contains(['?', '#', '\\']) {
        return Err(Error::Manifest(format!(
            "{label}: {url:?} must not contain query parameters, fragments, or backslashes"
        )));
    }
    let Some((_, rest)) = url.split_once("://") else {
        return Err(Error::Manifest(format!(
            "{label}: {url:?} is not a valid URL"
        )));
    };
    let Some((_, path)) = rest.split_once('/') else {
        return Err(Error::Manifest(format!(
            "{label}: {url:?} is missing a file path"
        )));
    };
    if path
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(Error::Manifest(format!(
            "{label}: {url:?} contains invalid or traversal path segments"
        )));
    }
    let name = url_basename(url)?;
    let (dir, _) = url.rsplit_once('/').ok_or_else(|| {
        Error::Manifest(format!("{label}: {url:?} is missing a parent directory"))
    })?;
    Ok((dir, name))
}

fn validate_delta_entry(delta: &Delta, label: &str) -> Result<(), Error> {
    if delta.from.trim().is_empty() {
        return Err(Error::Manifest(format!("{label}.from must not be empty")));
    }
    if !is_valid_sha256_hex(&delta.base) {
        return Err(Error::Manifest(format!(
            "{label}.base {:?} is not a valid 64-hex SHA-256 digest",
            delta.base
        )));
    }
    if !is_valid_sha256_hex(&delta.sha256) {
        return Err(Error::Manifest(format!(
            "{label}.sha256 {:?} is not a valid 64-hex SHA-256 digest",
            delta.sha256
        )));
    }
    if !is_valid_sha256_hex(&delta.result) {
        return Err(Error::Manifest(format!(
            "{label}.result {:?} is not a valid 64-hex SHA-256 digest",
            delta.result
        )));
    }
    if delta.size == 0 {
        return Err(Error::Manifest(format!("{label}.size must be > 0")));
    }
    let (_, name) = url_parent_dir(&delta.url, &format!("{label}.url"))?;
    if !name.to_ascii_lowercase().ends_with(".delta") {
        return Err(Error::Manifest(format!(
            "{label}.url filename {name:?} must end with .delta"
        )));
    }
    Ok(())
}

fn resolve_local_file(primary_dir: &Path, fallback_dir: Option<&Path>, filename: &str) -> PathBuf {
    let primary = primary_dir.join(filename);
    if primary.is_file() {
        return primary;
    }
    if let Some(fallback) = fallback_dir {
        let secondary = fallback.join(filename);
        if secondary.is_file() {
            return secondary;
        }
    }
    primary
}

pub(crate) fn verify_local_file_digest(
    path: &Path,
    expected_sha: &str,
    expected_size: u64,
) -> Result<(), Error> {
    let (actual_sha, actual_size) = sha256_file(path)?;
    if actual_size != expected_size {
        return Err(Error::Manifest(format!(
            "asset {} size is {actual_size}, manifest says {expected_size}",
            path.display()
        )));
    }
    if actual_sha != expected_sha.to_ascii_lowercase() {
        return Err(Error::Manifest(format!(
            "asset {} SHA-256 is {actual_sha}, manifest says {expected_sha}",
            path.display()
        )));
    }
    Ok(())
}

fn strip_archive_ext(filename: &str) -> &str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") {
        &filename[..filename.len() - 7]
    } else if lower.ends_with(".tgz") || lower.ends_with(".zip") {
        &filename[..filename.len() - 4]
    } else {
        filename
    }
}

fn ensure_shell_allowed_for_channel(shell_ver: &CalVer, channel: Channel) -> Result<(), Error> {
    match (channel, shell_ver.track) {
        (Channel::Stable, ReleaseTrack::Stable)
        | (Channel::Beta, ReleaseTrack::Stable | ReleaseTrack::Beta { .. })
        | (
            Channel::Nightly,
            ReleaseTrack::Stable | ReleaseTrack::Beta { .. } | ReleaseTrack::Preview { .. },
        ) => Ok(()),
        (Channel::Stable, _) => Err(Error::Manifest(format!(
            "cannot carry prerelease shell {} into a stable Fast OTA manifest",
            shell_ver.raw
        ))),
        (Channel::Beta, ReleaseTrack::Preview { .. }) => Err(Error::Manifest(format!(
            "cannot carry nightly preview shell {} into a beta Fast OTA manifest",
            shell_ver.raw
        ))),
    }
}

pub(crate) fn validate_package_roots(roots: &[String]) -> Result<Vec<String>, Error> {
    let mut validated = Vec::with_capacity(roots.len());
    let mut seen = BTreeSet::new();
    for root in roots {
        let canonical = validate_public_key(root)?;
        if !seen.insert(canonical.clone()) {
            return Err(Error::InvalidArgument(format!(
                "duplicate --package-root entry {canonical:?}"
            )));
        }
        validated.push(canonical);
    }
    Ok(validated)
}

fn verify_package_against_roots(
    pkg_bytes: &[u8],
    roots: &[String],
    expected_id: &str,
) -> Result<nsh_package::VerifiedPackage, Error> {
    if roots.is_empty() {
        return Err(Error::Manifest(
            "cannot verify .nshpkg without at least one trusted package root key".into(),
        ));
    }
    let mut store = nsh_package::TrustStore::new();
    for root in roots {
        let pk = nsh_package::PublicKey::from_base64(root)?;
        store.add_root(pk);
    }
    let verified = store.verify(pkg_bytes, "")?;
    if verified.extension.is_some() {
        return Err(Error::Manifest(
            "expected an app .nshpkg, got an extension package".into(),
        ));
    }
    if verified.app.id != expected_id {
        return Err(Error::Manifest(format!(
            "verified package app id {:?} does not match expected {expected_id:?}",
            verified.app.id
        )));
    }
    Ok(verified)
}

#[allow(
    clippy::too_many_arguments,
    reason = "package simulation helper takes verified feed context and host profile"
)]
fn simulate_check_package(
    base_config: &Config,
    channel: Channel,
    roots: &[String],
    manifest_bytes: &[u8],
    sig_bytes: &[u8],
    offer_build: u64,
    pkg: &PackageAsset,
    host: &HostProfile,
    label: &str,
) -> Result<(), Error> {
    let mut pkg_sim_config = base_config.clone();
    let mut pkgs = Packages::default();
    pkgs.source = Some(nsh_updater::PackageSource::Runtime);
    pkgs.roots = roots.to_vec();
    pkg_sim_config.packages = Some(pkgs);
    if channel != Channel::Stable {
        pkg_sim_config = pkg_sim_config.package_feed(&base_config.manifest_url())?;
    }
    pkg_sim_config.validate()?;

    let offered = pkg_sim_config
        .check_package(manifest_bytes, Some(sig_bytes), offer_build, host)?
        .ok_or_else(|| {
            Error::Manifest(format!(
                "Config::check_package simulation for {label} at build {offer_build} did not offer package"
            ))
        })?;
    if offered.version != pkg.version
        || offered.build != pkg.build
        || offered.url != pkg.url
        || offered.sha256 != pkg.sha256
        || offered.size != pkg.size
        || offered.deltas != pkg.deltas
    {
        return Err(Error::Manifest(format!(
            "Config::check_package simulation result mismatch for {label}"
        )));
    }
    if pkg_sim_config
        .check_package(manifest_bytes, Some(sig_bytes), pkg.build, host)?
        .is_some()
    {
        return Err(Error::Manifest(format!(
            "Config::check_package unexpectedly offered package at the same build for {label}"
        )));
    }
    Ok(())
}

fn fallback_shell_host_profile(
    shell_version: &str,
    platforms: &BTreeMap<String, Asset>,
) -> HostProfile {
    let mut profile = HostProfile::new(nsh_package::RUNTIME_VERSION)
        .link(LinkedNshm::new("dangofbt-native", shell_version))
        .link(LinkedNshm::new("dangofbt-viewport-nshm", shell_version))
        .link(LinkedNshm::new("dangofbt-devices-nshm", shell_version))
        .part("websocket")
        .part("crypto");
    let has_mobile_platform = platforms.keys().any(|p| is_mobile_link_platform(p));
    if !has_mobile_platform {
        profile = profile
            .link(LinkedNshm::new("dangofbt-devtools-nshm", shell_version))
            .link(LinkedNshm::new("dangofbt-desktop-nshm", shell_version));
    }
    let has_non_steamvr_platform = platforms
        .keys()
        .any(|p| p.starts_with("macos-") || is_mobile_link_platform(p));
    if !has_non_steamvr_platform {
        profile = profile.link(LinkedNshm::new("dangofbt-steamvr-nshm", shell_version));
    }
    profile
}

fn strip_nshpkg_ext(filename: &str) -> &str {
    if filename.to_ascii_lowercase().ends_with(".nshpkg") {
        &filename[..filename.len() - 7]
    } else {
        filename
    }
}
