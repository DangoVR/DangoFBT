//! Release input checks, packaged archive inspection, and signed NSH update
//! manifest generation/verification for DangoFBT.

pub mod announcements;
pub mod archive;
pub mod cli;
pub mod inputs;
pub mod manifest;

use std::fmt;
use std::fs::File;
use std::io::{BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{SigningKey, VerifyingKey};
use sha2::{Digest as _, Sha256};

pub use announcements::{
    ANNOUNCEMENTS_SCHEMA_VERSION, AnnouncementFeed, AnnouncementFeedItem, SignAnnouncementsOptions,
    SignAnnouncementsReport, VerifyAnnouncementsOptions, VerifyAnnouncementsReport,
    sign_announcements, validate_announcement_feed, verify_announcements,
};
pub use archive::{
    InspectArchiveOptions, InspectArchiveReport, StandaloneInventory, inspect_archive,
    validate_updater_config,
};
pub use inputs::{CheckInputsOptions, CheckInputsReport, check_inputs, extract_changelog_section};
pub use manifest::{
    BuildManifestOptions, BuildManifestReport, CheckPromotionOptions, CheckPromotionReport,
    VerifyFeedOptions, VerifyFeedReport, build_manifest, check_promotion, verify_feed,
};

/// Maximum Windows `FILEVERSION` 16-bit component value.
pub const MAX_BUILD_NUMBER: u64 = u16::MAX as u64;

/// Errors returned by release validation, archive inspection, and manifest operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Invalid CLI flag or argument combination.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// Release input or version validation failed.
    #[error("release validation failed: {0}")]
    Validation(String),
    /// Packaged archive inspection failed.
    #[error("archive inspection failed: {0}")]
    Archive(String),
    /// Manifest build or feed verification failed.
    #[error("manifest error: {0}")]
    Manifest(String),
    /// Underlying `nsh-updater` verification or parsing error.
    #[error("nsh-updater error: {0}")]
    Updater(#[from] nsh_updater::Error),
    /// Filesystem I/O error with optional path context.
    #[error("I/O error{}: {source}", path.as_ref().map(|p| format!(" ({})", p.display())).unwrap_or_default())]
    Io {
        /// Path associated with the I/O operation, if any.
        path: Option<PathBuf>,
        /// Underlying OS error.
        #[source]
        source: std::io::Error,
    },
    /// JSON parsing or serialization error with optional path context.
    #[error("JSON error{}: {source}", path.as_ref().map(|p| format!(" ({})", p.display())).unwrap_or_default())]
    Json {
        /// Path associated with the JSON document, if any.
        path: Option<PathBuf>,
        /// Underlying serde JSON error.
        #[source]
        source: serde_json::Error,
    },
    /// TOML parsing error with optional path context.
    #[error("TOML error{}: {source}", path.as_ref().map(|p| format!(" ({})", p.display())).unwrap_or_default())]
    Toml {
        /// Path associated with the TOML document, if any.
        path: Option<PathBuf>,
        /// Underlying TOML parser error.
        #[source]
        source: Box<toml::de::Error>,
    },
    /// ZIP archive error.
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: Some(path.into()),
            source,
        }
    }

    pub(crate) fn json(path: impl Into<PathBuf>, source: serde_json::Error) -> Self {
        Self::Json {
            path: Some(path.into()),
            source,
        }
    }

    pub(crate) fn toml(path: impl Into<PathBuf>, source: toml::de::Error) -> Self {
        Self::Toml {
            path: Some(path.into()),
            source: Box::new(source),
        }
    }
}

/// Release channel targeted by an update feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Continuous development channel (`nightly`); accepts nightly and stable versions (rejects beta).
    Nightly,
    /// Pre-release channel (`beta`); accepts both beta and stable versions.
    Beta,
    /// Production channel (`stable`); accepts only non-prerelease versions.
    Stable,
}

impl Channel {
    /// Canonical lowercase name of this channel.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nightly => "nightly",
            Self::Beta => "beta",
            Self::Stable => "stable",
        }
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Channel {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "nightly" => Ok(Self::Nightly),
            "beta" => Ok(Self::Beta),
            "stable" => Ok(Self::Stable),
            other => Err(Error::InvalidArgument(format!(
                "unsupported channel {other:?} (expected \"nightly\", \"beta\", or \"stable\")"
            ))),
        }
    }
}

/// Desktop target platforms supported by [`inspect_archive`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Windows x86_64 portable archive or staged directory.
    WindowsX86_64,
    /// Linux x86_64 standalone archive or managed installation directory.
    LinuxX86_64,
    /// macOS Apple Silicon `.app` archive or bundle.
    MacosAarch64,
    /// macOS Intel `.app` archive or bundle.
    MacosX86_64,
}

impl Platform {
    /// Canonical platform key used in NSH update manifests.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WindowsX86_64 => "windows-x86_64",
            Self::LinuxX86_64 => "linux-x86_64",
            Self::MacosAarch64 => "macos-aarch64",
            Self::MacosX86_64 => "macos-x86_64",
        }
    }

    /// Whether this platform is a macOS `.app` bundle layout.
    #[must_use]
    pub const fn is_macos(self) -> bool {
        matches!(self, Self::MacosAarch64 | Self::MacosX86_64)
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Platform {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "windows-x86_64" => Ok(Self::WindowsX86_64),
            "linux-x86_64" => Ok(Self::LinuxX86_64),
            "macos-aarch64" => Ok(Self::MacosAarch64),
            "macos-x86_64" => Ok(Self::MacosX86_64),
            other => Err(Error::InvalidArgument(format!(
                "unsupported archive platform {other:?} (expected windows-x86_64, linux-x86_64, macos-aarch64, or macos-x86_64)"
            ))),
        }
    }
}

/// Release track encoded in a [`CalVer`] version string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseTrack {
    /// Non-prerelease stable version (`YY.M.PATCH`).
    Stable,
    /// Beta prerelease version (`YY.M.PATCH-beta.<N>`, `N >= 1`).
    Beta {
        /// Continuous beta counter across month boundaries (`>= 1`).
        counter: u64,
    },
    /// Nightly prerelease version (`YY.M.PATCH-nightly.<N>`, `N >= 1`).
    Nightly {
        /// Continuous nightly counter across month boundaries (`>= 1`).
        counter: u64,
    },
}

/// Validated DangoFBT calendar version (`YY.M.PATCH` with optional `-beta.N` or `-nightly.N`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalVer {
    /// Two-digit UTC year (`10..=99`).
    pub yy: u16,
    /// Unpadded UTC month (`1..=12`).
    pub month: u8,
    /// Monthly release counter (`0..=65535`).
    pub patch: u16,
    /// Release track and prerelease counters parsed from the version suffix.
    pub track: ReleaseTrack,
    /// Parsed SemVer value used for NSH precedence comparison.
    pub semver: semver::Version,
    /// Original version string.
    pub raw: String,
}

impl CalVer {
    /// Parses and validates a DangoFBT CalVer string
    /// (`YY.M.PATCH`, `YY.M.PATCH-beta.N`, or `YY.M.PATCH-nightly.N`).
    pub fn parse(raw: &str) -> Result<Self, Error> {
        if raw.is_empty() {
            return Err(Error::Validation("version must not be empty".into()));
        }
        if raw.contains('+') {
            return Err(Error::Validation(format!(
                "version {raw:?} must not contain SemVer build metadata (+...)"
            )));
        }

        let (core, pre) = match raw.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (raw, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(Error::Validation(format!(
                "version {raw:?} must match YY.M.PATCH[-beta.N | -nightly.N]"
            )));
        }

        let (yy_str, month_str, patch_str) = (parts[0], parts[1], parts[2]);
        if yy_str.len() != 2
            || !yy_str.bytes().all(|b| b.is_ascii_digit())
            || yy_str.starts_with('0')
        {
            return Err(Error::Validation(format!(
                "version {raw:?} has invalid two-digit UTC year {yy_str:?}"
            )));
        }
        let yy: u16 = yy_str
            .parse()
            .map_err(|_| Error::Validation(format!("version {raw:?} has invalid year")))?;

        if month_str.is_empty()
            || !month_str.bytes().all(|b| b.is_ascii_digit())
            || month_str.starts_with('0')
        {
            return Err(Error::Validation(format!(
                "version {raw:?} must use an unpadded UTC month 1..=12, got {month_str:?}"
            )));
        }
        let month: u8 = month_str
            .parse()
            .map_err(|_| Error::Validation(format!("version {raw:?} has invalid month")))?;
        if !(1..=12).contains(&month) {
            return Err(Error::Validation(format!(
                "version {raw:?} month must be in 1..=12, got {month}"
            )));
        }

        if patch_str.is_empty()
            || !patch_str.bytes().all(|b| b.is_ascii_digit())
            || (patch_str.len() > 1 && patch_str.starts_with('0'))
        {
            return Err(Error::Validation(format!(
                "version {raw:?} has invalid patch component {patch_str:?}"
            )));
        }
        let patch: u16 = patch_str.parse().map_err(|_| {
            Error::Validation(format!(
                "version {raw:?} patch exceeds Windows 16-bit FILEVERSION range (0..={MAX_BUILD_NUMBER})"
            ))
        })?;

        let track = match pre {
            None => ReleaseTrack::Stable,
            Some(prerelease) => {
                let segs: Vec<&str> = prerelease.split('.').collect();
                match segs.as_slice() {
                    ["beta", n_str] => ReleaseTrack::Beta {
                        counter: parse_unpadded_positive_u64(raw, "beta counter", n_str)?,
                    },
                    ["nightly", n_str] => ReleaseTrack::Nightly {
                        counter: parse_unpadded_positive_u64(raw, "nightly counter", n_str)?,
                    },
                    _ => {
                        return Err(Error::Validation(format!(
                            "version {raw:?} prerelease must be `-beta.N` or `-nightly.N`, got {prerelease:?}"
                        )));
                    }
                }
            }
        };

        let semver = semver::Version::parse(raw)
            .map_err(|e| Error::Validation(format!("version {raw:?} is not valid SemVer: {e}")))?;

        Ok(Self {
            yy,
            month,
            patch,
            track,
            semver,
            raw: raw.to_owned(),
        })
    }

    /// Returns `true` when this version is on the `beta` track (`-beta.N`).
    #[must_use]
    pub const fn is_beta(&self) -> bool {
        matches!(self.track, ReleaseTrack::Beta { .. })
    }

    /// Returns `true` when this version is on the `nightly` track (`-nightly.N`).
    #[must_use]
    pub const fn is_nightly(&self) -> bool {
        matches!(self.track, ReleaseTrack::Nightly { .. })
    }

    /// Returns `true` when this version has any prerelease suffix (`-beta.N` or `-nightly.N`).
    #[must_use]
    pub const fn is_prerelease(&self) -> bool {
        !matches!(self.track, ReleaseTrack::Stable)
    }

    /// Returns the beta counter `N` when this version is on the `beta` track (`-beta.N`).
    #[must_use]
    pub const fn beta_counter(&self) -> Option<u64> {
        match self.track {
            ReleaseTrack::Beta { counter } => Some(counter),
            ReleaseTrack::Stable | ReleaseTrack::Nightly { .. } => None,
        }
    }

    /// Returns the nightly counter `N` when this version is on the `nightly` track (`-nightly.N`).
    #[must_use]
    pub const fn nightly_counter(&self) -> Option<u64> {
        match self.track {
            ReleaseTrack::Nightly { counter } => Some(counter),
            ReleaseTrack::Stable | ReleaseTrack::Beta { .. } => None,
        }
    }

    /// Rejects publishing an incompatible prerelease version to `channel`.
    pub fn ensure_channel_allowed(&self, channel: Channel) -> Result<(), Error> {
        match (channel, self.track) {
            (Channel::Stable, ReleaseTrack::Beta { .. } | ReleaseTrack::Nightly { .. }) => {
                Err(Error::Validation(format!(
                    "cannot publish prerelease version {} to the stable channel",
                    self.raw
                )))
            }
            (Channel::Beta, ReleaseTrack::Nightly { .. }) => Err(Error::Validation(format!(
                "cannot publish nightly version {} to the beta channel",
                self.raw
            ))),
            (Channel::Nightly, ReleaseTrack::Beta { .. }) => Err(Error::Validation(format!(
                "cannot publish beta version {} to the nightly channel",
                self.raw
            ))),
            (Channel::Stable, ReleaseTrack::Stable)
            | (Channel::Beta, ReleaseTrack::Stable | ReleaseTrack::Beta { .. })
            | (Channel::Nightly, ReleaseTrack::Stable | ReleaseTrack::Nightly { .. }) => Ok(()),
        }
    }

    /// Verifies that `self` strictly advances beyond `previous` under SemVer
    /// precedence and preserves continuous beta/nightly counters across month
    /// boundaries.
    pub fn ensure_newer_than(&self, previous: &Self) -> Result<(), Error> {
        if self.semver <= previous.semver {
            return Err(Error::Validation(format!(
                "version {} is not strictly newer than previous version {}",
                self.raw, previous.raw
            )));
        }
        match (previous.track, self.track) {
            (ReleaseTrack::Beta { counter: prev_b }, ReleaseTrack::Beta { counter: cur_b })
                if cur_b <= prev_b =>
            {
                return Err(Error::Validation(format!(
                    "beta counter in {} must continue increasing past {} (beta.{cur_b} <= beta.{prev_b})",
                    self.raw, previous.raw
                )));
            }
            (
                ReleaseTrack::Nightly { counter: prev_n },
                ReleaseTrack::Nightly { counter: cur_n },
            ) if cur_n <= prev_n => {
                return Err(Error::Validation(format!(
                    "nightly counter in {} must continue increasing past {} (nightly.{cur_n} <= nightly.{prev_n})",
                    self.raw, previous.raw
                )));
            }
            (ReleaseTrack::Stable, _)
            | (_, ReleaseTrack::Stable)
            | (ReleaseTrack::Beta { .. }, ReleaseTrack::Beta { .. })
            | (ReleaseTrack::Nightly { .. }, ReleaseTrack::Nightly { .. })
            | (ReleaseTrack::Beta { .. }, ReleaseTrack::Nightly { .. })
            | (ReleaseTrack::Nightly { .. }, ReleaseTrack::Beta { .. }) => {}
        }
        Ok(())
    }
}

fn parse_unpadded_positive_u64(raw_ver: &str, label: &str, digits: &str) -> Result<u64, Error> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.starts_with('0') {
        return Err(Error::Validation(format!(
            "version {raw_ver:?} {label} must be a positive unpadded integer, got {digits:?}"
        )));
    }
    let n: u64 = digits
        .parse()
        .map_err(|_| Error::Validation(format!("version {raw_ver:?} has invalid {label}")))?;
    if n == 0 {
        return Err(Error::Validation(format!(
            "version {raw_ver:?} {label} must be >= 1"
        )));
    }
    Ok(n)
}

/// Validates that a build number fits Windows' 16-bit `FILEVERSION` component (`1..=65535`).
pub fn validate_build_number(build: u64) -> Result<u16, Error> {
    if build == 0 || build > MAX_BUILD_NUMBER {
        return Err(Error::Validation(format!(
            "build number must be in 1..={MAX_BUILD_NUMBER}, got {build}"
        )));
    }
    u16::try_from(build).map_err(|_| {
        Error::Validation(format!(
            "build number must be in 1..={MAX_BUILD_NUMBER}, got {build}"
        ))
    })
}

/// Validates that `url` uses HTTPS (or loopback HTTP for local tests) without
/// embedded credentials or backslashes.
pub fn validate_https_url(url: &str, label: &str) -> Result<(), Error> {
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(Error::Validation(format!(
            "{label}: {url:?} is not an https:// URL"
        )));
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if scheme.is_empty() || authority.is_empty() || authority.contains('\\') {
        return Err(Error::Validation(format!(
            "{label}: {url:?} has an invalid URL authority"
        )));
    }
    if authority.contains('@') {
        return Err(Error::Validation(format!(
            "{label}: {url:?} must not contain credentials"
        )));
    }
    let scheme_lower = scheme.to_ascii_lowercase();
    let authority_lower = authority.to_ascii_lowercase();
    let host = extract_host(&authority_lower).ok_or_else(|| {
        Error::Validation(format!("{label}: {url:?} has an invalid host or port"))
    })?;
    let loopback = scheme_lower == "http" && matches!(host, "127.0.0.1" | "localhost" | "[::1]");
    if scheme_lower == "https" || loopback {
        Ok(())
    } else {
        Err(Error::Validation(format!(
            "{label}: {url:?} must use https:// (plain http:// is allowed only for loopback tests)"
        )))
    }
}

fn extract_host(authority: &str) -> Option<&str> {
    let (host, port) = if authority.starts_with('[') {
        let close = authority.find(']')?;
        let inner = &authority[1..close];
        if inner.is_empty() || inner.contains('[') {
            return None;
        }
        let host = &authority[..=close];
        let tail = &authority[close + 1..];
        if tail.is_empty() {
            (host, None)
        } else {
            (host, Some(tail.strip_prefix(':')?))
        }
    } else if let Some((host, port)) = authority.split_once(':') {
        if host.is_empty() || host.contains(['[', ']']) {
            return None;
        }
        (host, Some(port))
    } else {
        if authority.contains(['[', ']']) {
            return None;
        }
        (authority, None)
    };
    match port {
        None | Some("") => Some(host),
        Some(digits)
            if digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u16>().is_ok() =>
        {
            Some(host)
        }
        Some(_) => None,
    }
}

/// Decodes a base64-encoded 32-byte Ed25519 key material buffer.
pub(crate) fn decode_ed25519_key32(text: &str, label: &str) -> Result<[u8; 32], Error> {
    B64.decode(text.trim())
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| Error::Validation(format!("{label}: expected 32 bytes of standard base64")))
}

/// Validates a base64-encoded Ed25519 public key and returns its trimmed form.
pub fn validate_public_key(public_b64: &str) -> Result<String, Error> {
    let trimmed = public_b64.trim();
    let bytes = decode_ed25519_key32(trimmed, "publicKey")?;
    VerifyingKey::from_bytes(&bytes)
        .map_err(|e| Error::Validation(format!("publicKey is not a valid Ed25519 key: {e}")))?;
    Ok(trimmed.to_owned())
}

/// Derives the canonical base64-encoded Ed25519 public key from a base64 secret seed.
pub fn derive_public_key(secret_b64: &str) -> Result<String, Error> {
    let seed = decode_ed25519_key32(secret_b64, "secret key")?;
    let signing = SigningKey::from_bytes(&seed);
    Ok(B64.encode(signing.verifying_key().to_bytes()))
}

/// Computes the lowercase hex SHA-256 digest and exact byte size of `path`.
pub fn sha256_file(path: &Path) -> Result<(String, u64), Error> {
    let file = File::open(path).map_err(|e| Error::io(path, e))?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let read = reader.read(&mut buf).map_err(|e| Error::io(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
        total = total
            .checked_add(read as u64)
            .ok_or_else(|| Error::Manifest(format!("file size overflow for {}", path.display())))?;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok((hex, total))
}

/// Computes the lowercase hex SHA-256 digest of an in-memory byte slice.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    nsh_updater::sha256(bytes)
}
