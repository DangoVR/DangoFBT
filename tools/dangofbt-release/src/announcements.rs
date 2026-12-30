//! Signed in-app announcement feed validation, signing (`sign-announcements`),
//! and offline verification (`verify-announcements`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_updater::{sign, verify};
use serde::{Deserialize, Serialize};

use crate::{Error, derive_public_key, validate_public_key};

/// Supported announcements feed schema version.
pub const ANNOUNCEMENTS_SCHEMA_VERSION: u32 = 1;
/// Maximum serialized byte size of `latest.json` accepted by the desktop client.
pub const MAX_ANNOUNCEMENTS_BYTES: usize = 256 * 1024;
/// Maximum signature file byte size accepted by the desktop client.
pub const MAX_SIGNATURE_BYTES: usize = 4096;
/// Maximum raw input draft file size accepted by `sign-announcements`.
const MAX_INPUT_DRAFT_BYTES: usize = MAX_ANNOUNCEMENTS_BYTES * 2;
/// Maximum number of items allowed in one announcements feed.
pub const MAX_ANNOUNCEMENTS_ITEMS: usize = 100;
const MAX_ITEM_ID_LEN: usize = 128;
const MAX_TIMESTAMP_LEN: usize = 64;

const VALID_CATEGORIES: [&str; 4] = ["event", "notice", "update", "maintenance"];
const VALID_CHANNELS: [&str; 3] = ["stable", "beta", "nightly"];

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Serialized announcement feed document (`announcements/latest.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnnouncementFeed {
    /// Schema version (must equal [`ANNOUNCEMENTS_SCHEMA_VERSION`]).
    pub schema_version: u32,
    /// Application identifier (e.g. `dev.dangovr.dangofbt`).
    pub id: String,
    /// Optional RFC 3339 feed update timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Announcement items (required; use an empty array `[]` to clear announcements intentionally).
    pub items: Vec<AnnouncementFeedItem>,
}

/// Single announcement item in [`AnnouncementFeed`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnnouncementFeedItem {
    /// Stable ASCII identifier (`[A-Za-z0-9._-]`, unique across the feed).
    pub id: String,
    /// Display category (`event`, `notice`, `update`, or `maintenance`).
    pub category: String,
    /// RFC 3339 publication timestamp.
    pub published_at: String,
    /// Whether this item stays pinned above non-pinned items.
    #[serde(default)]
    pub pinned: bool,
    /// Optional channel filter (`stable`, `beta`, `nightly`); empty means all channels.
    #[serde(default)]
    pub channels: Vec<String>,
    /// Optional inclusive minimum SemVer version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_version: Option<String>,
    /// Optional inclusive maximum SemVer version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_version: Option<String>,
    /// BCP 47 locale map for item titles.
    pub title: BTreeMap<String, String>,
    /// BCP 47 locale map for Markdown bodies.
    pub body: BTreeMap<String, String>,
}

/// Options for [`sign_announcements`].
#[derive(Clone)]
pub struct SignAnnouncementsOptions {
    /// Input JSON file containing the announcement feed.
    pub input_path: PathBuf,
    /// Expected application identifier (`id`).
    pub expected_id: String,
    /// Base64-encoded Ed25519 signing seed (`nsh keygen`'s `.secret`).
    pub secret_key: String,
    /// Expected Ed25519 public key (base64); must match the key derived from `secret_key`.
    pub expected_public_key: String,
    /// Output directory where `latest.json` and `latest.json.sig` are written.
    pub out_dir: PathBuf,
}

impl fmt::Debug for SignAnnouncementsOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignAnnouncementsOptions")
            .field("input_path", &self.input_path)
            .field("expected_id", &self.expected_id)
            .field("secret_key", &"<redacted>")
            .field("expected_public_key", &self.expected_public_key)
            .field("out_dir", &self.out_dir)
            .finish()
    }
}

/// Report returned by [`sign_announcements`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignAnnouncementsReport {
    /// Verified application identifier.
    pub id: String,
    /// Number of announcement items in the signed feed.
    pub item_count: usize,
    /// Byte length of the serialized `latest.json`.
    pub manifest_bytes: usize,
    /// Path to written `latest.json`.
    pub manifest_path: PathBuf,
    /// Path to written `latest.json.sig`.
    pub signature_path: PathBuf,
}

/// Options for [`verify_announcements`].
#[derive(Debug, Clone)]
pub struct VerifyAnnouncementsOptions {
    /// Directory containing `latest.json` and `latest.json.sig`.
    pub feed_dir: PathBuf,
    /// Expected application identifier (`id`).
    pub expected_id: String,
    /// Expected Ed25519 public key (base64).
    pub expected_public_key: String,
}

/// Report returned by [`verify_announcements`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyAnnouncementsReport {
    /// Verified application identifier.
    pub id: String,
    /// Number of validated announcement items.
    pub item_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PreIdent {
    Numeric(u64),
    AlphaNum(String),
}

impl Ord for PreIdent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self, other) {
            (Self::Numeric(a), Self::Numeric(b)) => a.cmp(b),
            (Self::Numeric(_), Self::AlphaNum(_)) => Ordering::Less,
            (Self::AlphaNum(_), Self::Numeric(_)) => Ordering::Greater,
            (Self::AlphaNum(a), Self::AlphaNum(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for PreIdent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StrictSemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreIdent>,
}

fn parse_u64_no_leading_zero(part: &str, raw: &str) -> Result<u64, Error> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Validation(format!(
            "invalid SemVer numeric component in {raw:?}"
        )));
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(Error::Validation(format!(
            "SemVer numeric component has leading zero: {raw:?}"
        )));
    }
    part.parse::<u64>()
        .map_err(|_| Error::Validation(format!("SemVer numeric component out of range: {raw:?}")))
}

impl StrictSemVer {
    fn parse(raw: &str) -> Result<Self, Error> {
        if raw.is_empty() || !raw.is_ascii() {
            return Err(Error::Validation(format!(
                "invalid SemVer version: {raw:?}"
            )));
        }
        let (without_build, build_str) = match raw.split_once('+') {
            Some((before, build)) => (before, Some(build)),
            None => (raw, None),
        };
        if let Some(build) = build_str {
            if build.is_empty() {
                return Err(Error::Validation(format!(
                    "empty SemVer build metadata: {raw:?}"
                )));
            }
            for ident in build.split('.') {
                if ident.is_empty()
                    || !ident
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err(Error::Validation(format!(
                        "invalid SemVer build metadata: {raw:?}"
                    )));
                }
            }
        }
        let (core, pre_str) = match without_build.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (without_build, None),
        };
        let mut parts = core.split('.');
        let major = parse_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| Error::Validation(format!("invalid SemVer version: {raw:?}")))?,
            raw,
        )?;
        let minor = parse_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| Error::Validation(format!("invalid SemVer version: {raw:?}")))?,
            raw,
        )?;
        let patch = parse_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| Error::Validation(format!("invalid SemVer version: {raw:?}")))?,
            raw,
        )?;
        if parts.next().is_some() {
            return Err(Error::Validation(format!(
                "invalid SemVer version: {raw:?}"
            )));
        }
        let mut pre = Vec::new();
        if let Some(pre_part) = pre_str {
            if pre_part.is_empty() {
                return Err(Error::Validation(format!(
                    "empty SemVer pre-release: {raw:?}"
                )));
            }
            for ident in pre_part.split('.') {
                if ident.is_empty()
                    || !ident
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err(Error::Validation(format!(
                        "invalid SemVer pre-release identifier: {raw:?}"
                    )));
                }
                if ident.bytes().all(|b| b.is_ascii_digit()) {
                    let num = parse_u64_no_leading_zero(ident, raw)?;
                    pre.push(PreIdent::Numeric(num));
                } else {
                    pre.push(PreIdent::AlphaNum(ident.to_owned()));
                }
            }
        }
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl Ord for StrictSemVer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)) {
            Ordering::Equal => match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            },
            ord => ord,
        }
    }
}

impl PartialOrd for StrictSemVer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn is_valid_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= MAX_ITEM_ID_LEN
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn parse_fixed_ascii_digits(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u32>().ok()
}

fn is_valid_rfc3339(raw: &str) -> bool {
    if !raw.is_ascii() || raw.len() < 20 || raw.len() > MAX_TIMESTAMP_LEN {
        return false;
    }
    let s = raw;
    let b = s.as_bytes();
    if b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't')
        || b[13] != b':'
        || b[16] != b':'
    {
        return false;
    }
    let (Some(year_u32), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (
        parse_fixed_ascii_digits(&s[0..4]),
        parse_fixed_ascii_digits(&s[5..7]),
        parse_fixed_ascii_digits(&s[8..10]),
        parse_fixed_ascii_digits(&s[11..13]),
        parse_fixed_ascii_digits(&s[14..16]),
        parse_fixed_ascii_digits(&s[17..19]),
    ) else {
        return false;
    };
    let year = year_u32 as i32;
    if !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return false;
    }
    let mut rest = &s[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return false;
        }
        rest = &after_dot[digits..];
    }
    if matches!(rest, "Z" | "z") {
        return true;
    }
    if let Some(sign) = rest.as_bytes().first().copied()
        && matches!(sign, b'+' | b'-')
    {
        let tz = &rest[1..];
        if tz.len() == 5
            && tz.as_bytes()[2] == b':'
            && let (Some(oh), Some(om)) = (
                parse_fixed_ascii_digits(&tz[0..2]),
                parse_fixed_ascii_digits(&tz[3..5]),
            )
        {
            return oh <= 23 && om <= 59;
        }
    }
    false
}

fn read_file_bounded(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>, Error> {
    let file = File::open(path).map_err(|source| Error::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1) as u64)
        .read_to_end(&mut buf)
        .map_err(|source| Error::Io {
            path: Some(path.to_path_buf()),
            source,
        })?;
    if buf.len() > max_bytes {
        return Err(Error::Manifest(format!(
            "{label} {} exceeds {max_bytes} bytes",
            path.display()
        )));
    }
    Ok(buf)
}

fn write_temp_file(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    let mut file = opts.open(path).map_err(|source| Error::Io {
        path: Some(path.to_path_buf()),
        source,
    })?;
    if let Err(source) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(Error::Io {
            path: Some(path.to_path_buf()),
            source,
        });
    }
    Ok(())
}

/// Validates and normalizes an [`AnnouncementFeed`] against the desktop client's contract.
pub fn validate_announcement_feed(
    feed: &AnnouncementFeed,
    expected_id: &str,
) -> Result<AnnouncementFeed, Error> {
    if feed.schema_version != ANNOUNCEMENTS_SCHEMA_VERSION {
        return Err(Error::Validation(format!(
            "unsupported announcements schemaVersion {} (expected {ANNOUNCEMENTS_SCHEMA_VERSION})",
            feed.schema_version
        )));
    }
    if feed.id != expected_id {
        return Err(Error::Validation(format!(
            "announcements feed id {:?} does not match expected {:?}",
            feed.id, expected_id
        )));
    }
    if let Some(updated_at) = &feed.updated_at
        && !is_valid_rfc3339(updated_at)
    {
        return Err(Error::Validation(format!(
            "invalid updatedAt RFC 3339 timestamp: {updated_at:?}"
        )));
    }
    if feed.items.len() > MAX_ANNOUNCEMENTS_ITEMS {
        return Err(Error::Validation(format!(
            "announcements feed has {} items (maximum {MAX_ANNOUNCEMENTS_ITEMS})",
            feed.items.len()
        )));
    }

    let mut seen_ids = BTreeSet::new();
    let mut normalized_items = Vec::with_capacity(feed.items.len());
    for item in &feed.items {
        let id = item.id.trim().to_owned();
        if !is_valid_id(&id) {
            return Err(Error::Validation(format!(
                "invalid announcement id {:?} (allowed: 1..={MAX_ITEM_ID_LEN} ASCII [A-Za-z0-9._-])",
                item.id
            )));
        }
        if !seen_ids.insert(id.clone()) {
            return Err(Error::Validation(format!(
                "duplicate announcement id {id:?}"
            )));
        }
        let category = item.category.trim().to_ascii_lowercase();
        if !VALID_CATEGORIES.contains(&category.as_str()) {
            return Err(Error::Validation(format!(
                "invalid category {:?} for announcement {id:?} (expected one of: {})",
                item.category,
                VALID_CATEGORIES.join(", ")
            )));
        }
        if !is_valid_rfc3339(&item.published_at) {
            return Err(Error::Validation(format!(
                "invalid publishedAt RFC 3339 timestamp {:?} for announcement {id:?}",
                item.published_at
            )));
        }
        let published_at = item.published_at.clone();
        let mut channels = Vec::new();
        let mut seen_channels = BTreeSet::new();
        for ch in &item.channels {
            let norm = ch.trim().to_ascii_lowercase();
            if !VALID_CHANNELS.contains(&norm.as_str()) {
                return Err(Error::Validation(format!(
                    "invalid channel {:?} for announcement {id:?} (expected one of: {})",
                    ch,
                    VALID_CHANNELS.join(", ")
                )));
            }
            if seen_channels.insert(norm.clone()) {
                channels.push(norm);
            }
        }
        let parsed_min = item
            .min_version
            .as_deref()
            .map(StrictSemVer::parse)
            .transpose()?;
        let min_version = item.min_version.clone();
        let parsed_max = item
            .max_version
            .as_deref()
            .map(StrictSemVer::parse)
            .transpose()?;
        let max_version = item.max_version.clone();
        if let (Some(min), Some(max)) = (&parsed_min, &parsed_max)
            && min > max
        {
            return Err(Error::Validation(format!(
                "announcement {id:?} has minVersion greater than maxVersion"
            )));
        }

        let title: BTreeMap<String, String> = item
            .title
            .iter()
            .filter_map(|(k, v)| {
                let kt = k.trim();
                let vt = v.trim();
                (!kt.is_empty() && !vt.is_empty()).then_some((kt.to_owned(), vt.to_owned()))
            })
            .collect();
        if title.is_empty() {
            return Err(Error::Validation(format!(
                "announcement {id:?} must provide at least one non-empty localized title"
            )));
        }

        let body: BTreeMap<String, String> = item
            .body
            .iter()
            .filter_map(|(k, v)| {
                let kt = k.trim();
                let vt = v.trim();
                (!kt.is_empty() && !vt.is_empty()).then_some((kt.to_owned(), vt.to_owned()))
            })
            .collect();
        if body.is_empty() {
            return Err(Error::Validation(format!(
                "announcement {id:?} must provide at least one non-empty localized body"
            )));
        }

        normalized_items.push(AnnouncementFeedItem {
            id,
            category,
            published_at,
            pinned: item.pinned,
            channels,
            min_version,
            max_version,
            title,
            body,
        });
    }

    Ok(AnnouncementFeed {
        schema_version: feed.schema_version,
        id: feed.id.clone(),
        updated_at: feed.updated_at.as_ref().map(|s| s.trim().to_owned()),
        items: normalized_items,
    })
}

/// Validates, canonicalizes, signs, and self-verifies an announcements feed into `out_dir`,
/// staging files atomically so a mid-write failure never leaves a mismatched manifest/signature pair.
pub fn sign_announcements(
    options: &SignAnnouncementsOptions,
) -> Result<SignAnnouncementsReport, Error> {
    validate_public_key(&options.expected_public_key)?;
    let derived_pub = derive_public_key(&options.secret_key)?;
    if derived_pub != options.expected_public_key.trim() {
        return Err(Error::Manifest(format!(
            "signing secret key derives public key {derived_pub}, expected {}",
            options.expected_public_key.trim()
        )));
    }

    let raw_bytes = read_file_bounded(
        &options.input_path,
        MAX_INPUT_DRAFT_BYTES,
        "announcements input",
    )?;
    let parsed: AnnouncementFeed =
        serde_json::from_slice(&raw_bytes).map_err(|source| Error::Json {
            path: Some(options.input_path.clone()),
            source,
        })?;
    let validated = validate_announcement_feed(&parsed, &options.expected_id)?;

    let mut serialized = serde_json::to_vec_pretty(&validated)
        .map_err(|source| Error::Json { path: None, source })?;
    serialized.push(b'\n');
    if serialized.len() > MAX_ANNOUNCEMENTS_BYTES {
        return Err(Error::Validation(format!(
            "serialized announcements feed is {} bytes (maximum {MAX_ANNOUNCEMENTS_BYTES})",
            serialized.len()
        )));
    }

    let signature = sign(options.secret_key.trim(), &serialized)?;
    let sig_content = format!("{signature}\n");
    verify(
        options.expected_public_key.trim(),
        &serialized,
        sig_content.as_bytes(),
    )?;

    fs::create_dir_all(&options.out_dir).map_err(|source| Error::Io {
        path: Some(options.out_dir.clone()),
        source,
    })?;
    let manifest_path = options.out_dir.join("latest.json");
    let signature_path = options.out_dir.join("latest.json.sig");

    if manifest_path.is_dir() {
        return Err(Error::Manifest(format!(
            "output manifest path {} is a directory; refusing to overwrite",
            manifest_path.display()
        )));
    }
    if signature_path.is_dir() {
        return Err(Error::Manifest(format!(
            "output signature path {} is a directory; refusing to overwrite",
            signature_path.display()
        )));
    }

    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let stage_dir = options.out_dir.join(format!(".stage-ann-{pid}-{seq}"));
    fs::create_dir(&stage_dir).map_err(|source| Error::Io {
        path: Some(stage_dir.clone()),
        source,
    })?;
    let staged_manifest = stage_dir.join("latest.json");
    let staged_sig = stage_dir.join("latest.json.sig");

    let mut preserve_stage_dir = false;
    let stage_res = (|| -> Result<(), Error> {
        write_temp_file(&staged_manifest, &serialized)?;
        write_temp_file(&staged_sig, sig_content.as_bytes())?;
        // Verify the staged pair on disk before replacing anything in out_dir.
        verify_announcements(&VerifyAnnouncementsOptions {
            feed_dir: stage_dir.clone(),
            expected_id: options.expected_id.clone(),
            expected_public_key: options.expected_public_key.clone(),
        })?;

        let backup_manifest = stage_dir.join("latest.json.bak");
        let had_existing_manifest = manifest_path.is_file();
        if had_existing_manifest {
            fs::rename(&manifest_path, &backup_manifest).map_err(|source| Error::Io {
                path: Some(manifest_path.clone()),
                source,
            })?;
        }
        if let Err(source) = fs::rename(&staged_manifest, &manifest_path) {
            if had_existing_manifest
                && let Err(restore_err) = fs::rename(&backup_manifest, &manifest_path)
            {
                preserve_stage_dir = true;
                return Err(Error::Manifest(format!(
                    "failed installing {} ({source}) and failed restoring backup from {} ({restore_err}); backup preserved",
                    manifest_path.display(),
                    backup_manifest.display()
                )));
            }
            return Err(Error::Io {
                path: Some(manifest_path.clone()),
                source,
            });
        }
        if let Err(source) = fs::rename(&staged_sig, &signature_path) {
            if had_existing_manifest {
                if let Err(restore_err) = fs::rename(&backup_manifest, &manifest_path) {
                    preserve_stage_dir = true;
                    return Err(Error::Manifest(format!(
                        "failed installing {} ({source}) and failed restoring backup from {} ({restore_err}); backup preserved",
                        signature_path.display(),
                        backup_manifest.display()
                    )));
                }
            } else if let Err(rm_err) = fs::remove_file(&manifest_path) {
                preserve_stage_dir = true;
                return Err(Error::Manifest(format!(
                    "failed installing {} ({source}) and failed removing staged {} ({rm_err})",
                    signature_path.display(),
                    manifest_path.display()
                )));
            }
            return Err(Error::Io {
                path: Some(signature_path.clone()),
                source,
            });
        }
        Ok(())
    })();

    if !preserve_stage_dir {
        let _ = fs::remove_dir_all(&stage_dir);
    }
    stage_res?;

    Ok(SignAnnouncementsReport {
        id: validated.id,
        item_count: validated.items.len(),
        manifest_bytes: serialized.len(),
        manifest_path,
        signature_path,
    })
}

/// Verifies `latest.json` + `latest.json.sig` in `feed_dir` against Ed25519 signature and schema.
pub fn verify_announcements(
    options: &VerifyAnnouncementsOptions,
) -> Result<VerifyAnnouncementsReport, Error> {
    validate_public_key(&options.expected_public_key)?;
    let manifest_path = options.feed_dir.join("latest.json");
    let signature_path = options.feed_dir.join("latest.json.sig");

    let manifest_bytes = read_file_bounded(
        &manifest_path,
        MAX_ANNOUNCEMENTS_BYTES,
        "announcements feed",
    )?;
    let sig_bytes = read_file_bounded(
        &signature_path,
        MAX_SIGNATURE_BYTES,
        "announcements signature",
    )?;

    verify(
        options.expected_public_key.trim(),
        &manifest_bytes,
        &sig_bytes,
    )?;

    let parsed: AnnouncementFeed =
        serde_json::from_slice(&manifest_bytes).map_err(|source| Error::Json {
            path: Some(manifest_path),
            source,
        })?;
    let validated = validate_announcement_feed(&parsed, &options.expected_id)?;

    Ok(VerifyAnnouncementsReport {
        id: validated.id,
        item_count: validated.items.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestTempDir(PathBuf);

    impl TestTempDir {
        fn new(label: &str) -> Self {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "dangofbt-release-ann-{label}-{}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestTempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rejects_unknown_fields_including_unsupported_starts_at_and_expires_at() {
        const APP_ID: &str = "dev.dangovr.dangofbt";
        // Deterministic Ed25519 test seed `[1u8; 32]` (never used for releases).
        const TEST_SECRET_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
        const TEST_PUBLIC_KEY: &str = "iojj3XQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1w=";

        let tmp = TestTempDir::new("deny-unknown");
        for (field, draft) in [
            (
                "startsAt",
                serde_json::json!({
                    "schemaVersion": 1,
                    "id": APP_ID,
                    "items": [{
                        "id": "scheduled-1",
                        "category": "notice",
                        "publishedAt": "2026-12-21T16:00:00Z",
                        "startsAt": "2026-12-22T00:00:00Z",
                        "title": { "en": "Scheduled" },
                        "body": { "en": "Body" }
                    }]
                }),
            ),
            (
                "expiresAt",
                serde_json::json!({
                    "schemaVersion": 1,
                    "id": APP_ID,
                    "items": [{
                        "id": "expiring-1",
                        "category": "notice",
                        "publishedAt": "2026-12-21T16:00:00Z",
                        "expiresAt": "2026-12-31T23:59:59Z",
                        "title": { "en": "Expiring" },
                        "body": { "en": "Body" }
                    }]
                }),
            ),
            (
                "unsupportedFeedField",
                serde_json::json!({
                    "schemaVersion": 1,
                    "id": APP_ID,
                    "unsupportedFeedField": true,
                    "items": []
                }),
            ),
        ] {
            let raw = draft.to_string();
            let err = serde_json::from_str::<AnnouncementFeed>(&raw)
                .expect_err("unknown field must fail deserialization");
            assert!(
                err.to_string().contains(field),
                "expected error mentioning {field}, got: {err}"
            );

            let input_path = tmp.0.join(format!("draft-{field}.json"));
            fs::write(&input_path, raw).unwrap();
            let sign_err = sign_announcements(&SignAnnouncementsOptions {
                input_path,
                expected_id: APP_ID.to_owned(),
                secret_key: TEST_SECRET_KEY.to_owned(),
                expected_public_key: TEST_PUBLIC_KEY.to_owned(),
                out_dir: tmp.0.join(format!("out-{field}")),
            })
            .expect_err("sign_announcements must reject unknown draft fields");
            assert!(
                sign_err.to_string().contains(field),
                "expected sign error mentioning {field}, got: {sign_err}"
            );
        }
    }
}
