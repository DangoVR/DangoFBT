//! Signed in-app announcement fetching, Ed25519 verification, local disk caching,
//! and persisted read-state management.

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod tests;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::collections::{BTreeMap, HashSet};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::fs::{self, File, OpenOptions};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::io::{ErrorKind, Read as _, Write as _};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::Path;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::{Arc, Mutex};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nsh_core::JsonValue;
use nsh_core::element::Instance;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use nsh_core::element::blocking;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::DangoFbtEngineSession;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::app_updater::ownership::{TargetOs, UPDATER_CONFIG_ASSET, resources_dir_for_exe_dir};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::app_updater::windows_setup::{
    build_http_agent, fetch_bounded_bytes, http_get_with_safe_redirects, is_loopback_http_url,
    redact_url, validate_update_url,
};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
const APP_ID: &str = env!("DANGOFBT_APP_ID");
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const RUNNING_VERSION: &str = env!("DANGOFBT_APP_VERSION");
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const DEFAULT_UPDATER_URL: &str = env!("DANGOFBT_UPDATER_URL");
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const DEFAULT_UPDATER_PUBLIC_KEY: &str = env!("DANGOFBT_UPDATER_PUBLIC_KEY");

#[cfg(not(any(target_os = "android", target_os = "ios")))]
const ANNOUNCEMENTS_SCHEMA_VERSION: u32 = 1;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_ANNOUNCEMENTS_BYTES: u64 = 256 * 1024;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_SIGNATURE_BYTES: u64 = 4096;
/// Bound for reading `announcements-cache.json` off disk (allows JSON string escaping of 256 KiB payload + sig).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_DISK_CACHE_BYTES: u64 = MAX_ANNOUNCEMENTS_BYTES * 2 + MAX_SIGNATURE_BYTES * 2 + 4096;
/// Bound for reading `announcements-state.json` off disk (500 IDs * 128 B + JSON formatting).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_DISK_STATE_BYTES: u64 = 128 * 1024;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_ANNOUNCEMENTS_ITEMS: usize = 100;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_READ_IDS: usize = 500;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_ITEM_ID_LEN: usize = 128;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_TIMESTAMP_LEN: usize = 64;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const CACHE_FILE_NAME: &str = "announcements-cache.json";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const STATE_FILE_NAME: &str = "announcements-state.json";

#[cfg(not(any(target_os = "android", target_os = "ios")))]
static TMP_FILE_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Default)]
pub(super) struct AnnouncementsStore {
    /// Lock ordering invariant: always acquire `disk_io_lock` BEFORE `inner` when both are needed.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    disk_io_lock: Mutex<()>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    inner: Mutex<AnnouncementsState>,
}

impl AnnouncementsStore {
    pub(super) fn new() -> Self {
        Self::default()
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Default)]
struct AnnouncementsState {
    cache_loaded: bool,
    read_state_loaded: bool,
    refresh_in_flight: bool,
    fetched_at_ms: u64,
    /// True once a cryptographically verified feed has been loaded (from network or disk cache).
    has_verified_feed: bool,
    feed: Option<ValidatedFeed>,
    read_ids: Vec<String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct AnnouncementsEndpoint {
    feed_url: String,
    public_key: String,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAnnouncementFeed {
    schema_version: u32,
    id: String,
    #[serde(default)]
    updated_at: Option<String>,
    items: Vec<RawAnnouncementItem>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAnnouncementItem {
    id: String,
    #[serde(default)]
    category: String,
    published_at: String,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    channels: Vec<String>,
    #[serde(default)]
    min_version: Option<String>,
    #[serde(default)]
    max_version: Option<String>,
    title: BTreeMap<String, String>,
    body: BTreeMap<String, String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidatedFeed {
    items: Vec<ValidatedAnnouncement>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidatedAnnouncement {
    id: String,
    category: &'static str,
    published_at: String,
    published_unix_time: (i64, u32),
    pinned: bool,
    channels: Vec<String>,
    min_version: Option<SimpleSemVer>,
    max_version: Option<SimpleSemVer>,
    title: BTreeMap<String, String>,
    body: BTreeMap<String, String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CachedFeedDisk {
    schema_version: u32,
    fetched_at_ms: u64,
    feed_json: String,
    signature: String,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReadStateDisk {
    schema_version: u32,
    #[serde(default)]
    read_ids: Vec<String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
enum PreIdent {
    Numeric(u64),
    AlphaNum(String),
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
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

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl PartialOrd for PreIdent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct SimpleSemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreIdent>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn parse_semver_u64_no_leading_zero(part: &str, raw: &str) -> Result<u64, String> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("invalid SemVer numeric component in {raw:?}"));
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(format!(
            "SemVer numeric component has leading zero: {raw:?}"
        ));
    }
    part.parse::<u64>()
        .map_err(|_| format!("SemVer numeric component out of range: {raw:?}"))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl SimpleSemVer {
    fn parse(raw: &str) -> Result<Self, String> {
        if raw.is_empty() || !raw.is_ascii() {
            return Err(format!("invalid SemVer version: {raw:?}"));
        }
        let (without_build, build_str) = match raw.split_once('+') {
            Some((before, build)) => (before, Some(build)),
            None => (raw, None),
        };
        if let Some(build) = build_str {
            if build.is_empty() {
                return Err(format!("empty SemVer build metadata: {raw:?}"));
            }
            for ident in build.split('.') {
                if ident.is_empty()
                    || !ident
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err(format!("invalid SemVer build metadata: {raw:?}"));
                }
            }
        }
        let (core, pre_str) = match without_build.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (without_build, None),
        };
        let mut parts = core.split('.');
        let major = parse_semver_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| format!("invalid SemVer version: {raw:?}"))?,
            raw,
        )?;
        let minor = parse_semver_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| format!("invalid SemVer version: {raw:?}"))?,
            raw,
        )?;
        let patch = parse_semver_u64_no_leading_zero(
            parts
                .next()
                .ok_or_else(|| format!("invalid SemVer version: {raw:?}"))?,
            raw,
        )?;
        if parts.next().is_some() {
            return Err(format!("invalid SemVer version: {raw:?}"));
        }
        let mut pre = Vec::new();
        if let Some(pre_part) = pre_str {
            if pre_part.is_empty() {
                return Err(format!("empty SemVer pre-release: {raw:?}"));
            }
            for ident in pre_part.split('.') {
                if ident.is_empty()
                    || !ident
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err(format!("invalid SemVer pre-release identifier: {raw:?}"));
                }
                if ident.bytes().all(|b| b.is_ascii_digit()) {
                    let num = parse_semver_u64_no_leading_zero(ident, raw)?;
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

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Ord for SimpleSemVer {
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

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl PartialOrd for SimpleSemVer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis().min(u64::MAX as u128) as u64)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn is_valid_announcement_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= MAX_ITEM_ID_LEN
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn normalize_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "event" => "event",
        "update" => "update",
        "maintenance" => "maintenance",
        _ => "notice",
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + u64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn parse_fixed_ascii_digits(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u32>().ok()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn parse_rfc3339_unix_time(raw: &str) -> Option<(i64, u32)> {
    if !raw.is_ascii() || raw.len() < 20 || raw.len() > MAX_TIMESTAMP_LEN {
        return None;
    }
    let bytes = raw.as_bytes();
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = parse_fixed_ascii_digits(&raw[0..4])? as i32;
    let month = parse_fixed_ascii_digits(&raw[5..7])?;
    let day = parse_fixed_ascii_digits(&raw[8..10])?;
    let hour = parse_fixed_ascii_digits(&raw[11..13])?;
    let minute = parse_fixed_ascii_digits(&raw[14..16])?;
    let second = parse_fixed_ascii_digits(&raw[17..19])?;
    if !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let mut rest = &raw[19..];
    let mut subsec_nanos: u32 = 0;
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        let mut scale: u32 = 100_000_000;
        for byte in after_dot.as_bytes().iter().take(digits.min(9)) {
            subsec_nanos += u32::from(byte - b'0') * scale;
            scale /= 10;
        }
        rest = &after_dot[digits..];
    }
    let offset_secs: i64 = if matches!(rest, "Z" | "z") {
        0
    } else if let Some(sign) = rest.as_bytes().first().copied()
        && matches!(sign, b'+' | b'-')
    {
        let tz = &rest[1..];
        if tz.len() != 5 || tz.as_bytes()[2] != b':' {
            return None;
        }
        let oh = parse_fixed_ascii_digits(&tz[0..2])?;
        let om = parse_fixed_ascii_digits(&tz[3..5])?;
        if oh > 23 || om > 59 {
            return None;
        }
        let mag = i64::from(oh) * 3600 + i64::from(om) * 60;
        if sign == b'+' { mag } else { -mag }
    } else {
        return None;
    };
    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second);
    Some((secs - offset_secs, subsec_nanos))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn derive_announcements_url(updater_url: &str) -> Option<String> {
    let trimmed = updater_url.trim();
    let without_query = trimmed.split(['?', '#']).next()?;
    let (scheme, rest) = without_query.split_once("://")?;
    let first_slash = rest.find('/')?;
    let authority = &rest[..first_slash];
    let path = &rest[first_slash..];
    if scheme.is_empty() || authority.is_empty() {
        return None;
    }
    let without_manifest = path.strip_suffix("/latest.json")?;
    let channel_slash = without_manifest.rfind('/')?;
    let channel_segment = &without_manifest[channel_slash + 1..];
    if channel_segment.is_empty() {
        return None;
    }
    let base_path = &without_manifest[..channel_slash];
    Some(format!(
        "{scheme}://{authority}{base_path}/announcements/latest.json"
    ))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn resolve_announcements_endpoint_from(
    exe_dir: Option<&Path>,
    expected_app_id: &str,
    fallback_updater_url: &str,
    fallback_public_key: &str,
) -> Option<AnnouncementsEndpoint> {
    if let Some(dir) = exe_dir {
        let config_path = resources_dir_for_exe_dir(TargetOs::current(), dir)
            .join("assets")
            .join(UPDATER_CONFIG_ASSET);
        if config_path.is_file() {
            let bytes = fs::read(&config_path).ok()?;
            let config = nsh_updater::Config::parse(&bytes).ok()?;
            if config.id != expected_app_id || !config.has_source() {
                return None;
            }
            let public_key = config.public_key.as_deref()?.trim().to_owned();
            if public_key.is_empty() {
                return None;
            }
            let feed_url = derive_announcements_url(&config.manifest_url())?;
            let allow_loopback = is_loopback_http_url(&feed_url);
            validate_update_url(&feed_url, allow_loopback).ok()?;
            return Some(AnnouncementsEndpoint {
                feed_url,
                public_key,
            });
        }
    }

    let public_key = fallback_public_key.trim();
    let fallback_url = fallback_updater_url.trim();
    if public_key.is_empty() || fallback_url.is_empty() {
        return None;
    }
    let feed_url = derive_announcements_url(fallback_url)?;
    let allow_loopback = is_loopback_http_url(&feed_url);
    validate_update_url(&feed_url, allow_loopback).ok()?;
    Some(AnnouncementsEndpoint {
        feed_url,
        public_key: public_key.to_owned(),
    })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn resolve_current_endpoint() -> Option<AnnouncementsEndpoint> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    resolve_announcements_endpoint_from(
        exe_dir.as_deref(),
        APP_ID,
        DEFAULT_UPDATER_URL,
        DEFAULT_UPDATER_PUBLIC_KEY,
    )
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn validate_feed(raw: RawAnnouncementFeed, expected_app_id: &str) -> Result<ValidatedFeed, String> {
    if raw.schema_version != ANNOUNCEMENTS_SCHEMA_VERSION {
        return Err(format!(
            "unsupported announcements schemaVersion {}",
            raw.schema_version
        ));
    }
    if raw.id != expected_app_id {
        return Err(format!(
            "announcements feed app id {:?} does not match {:?}",
            raw.id, expected_app_id
        ));
    }
    if let Some(updated_at) = raw.updated_at.as_deref()
        && parse_rfc3339_unix_time(updated_at).is_none()
    {
        return Err(format!("invalid updatedAt timestamp: {updated_at:?}"));
    }
    if raw.items.len() > MAX_ANNOUNCEMENTS_ITEMS {
        return Err(format!(
            "announcements feed exceeds maximum {} items",
            MAX_ANNOUNCEMENTS_ITEMS
        ));
    }
    let mut seen_ids = HashSet::with_capacity(raw.items.len());
    let mut items = Vec::with_capacity(raw.items.len());
    for item in raw.items {
        let id = item.id.trim().to_owned();
        if !is_valid_announcement_id(&id) {
            return Err(format!("invalid announcement id: {:?}", item.id));
        }
        if !seen_ids.insert(id.clone()) {
            return Err(format!("duplicate announcement id: {id:?}"));
        }
        let published_unix_time = parse_rfc3339_unix_time(&item.published_at)
            .ok_or_else(|| format!("invalid publishedAt RFC 3339 timestamp for {id:?}"))?;
        let published_at = item.published_at;
        let min_version = item
            .min_version
            .as_deref()
            .map(SimpleSemVer::parse)
            .transpose()?;
        let max_version = item
            .max_version
            .as_deref()
            .map(SimpleSemVer::parse)
            .transpose()?;
        if let (Some(min), Some(max)) = (&min_version, &max_version)
            && min > max
        {
            return Err(format!(
                "announcement {id:?} has minVersion greater than maxVersion"
            ));
        }
        let title: BTreeMap<String, String> = item
            .title
            .into_iter()
            .filter_map(|(k, v)| {
                let k_trim = k.trim().to_owned();
                let v_trim = v.trim().to_owned();
                (!k_trim.is_empty() && !v_trim.is_empty()).then_some((k_trim, v_trim))
            })
            .collect();
        if title.is_empty() {
            return Err(format!("announcement {id:?} has no localized titles"));
        }
        let body: BTreeMap<String, String> = item
            .body
            .into_iter()
            .filter_map(|(k, v)| {
                let k_trim = k.trim().to_owned();
                let v_trim = v.trim().to_owned();
                (!k_trim.is_empty() && !v_trim.is_empty()).then_some((k_trim, v_trim))
            })
            .collect();
        if body.is_empty() {
            return Err(format!("announcement {id:?} has no localized body"));
        }
        let channels = item
            .channels
            .into_iter()
            .map(|c| c.trim().to_ascii_lowercase())
            .filter(|c| !c.is_empty())
            .collect();
        items.push(ValidatedAnnouncement {
            id,
            category: normalize_category(&item.category),
            published_at,
            published_unix_time,
            pinned: item.pinned,
            channels,
            min_version,
            max_version,
            title,
            body,
        });
    }
    Ok(ValidatedFeed { items })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn verify_and_parse_feed(
    public_key: &str,
    expected_app_id: &str,
    feed_bytes: &[u8],
    sig_bytes: &[u8],
) -> Result<ValidatedFeed, String> {
    if feed_bytes.len() as u64 > MAX_ANNOUNCEMENTS_BYTES {
        return Err(format!(
            "announcements feed exceeds maximum {MAX_ANNOUNCEMENTS_BYTES} bytes"
        ));
    }
    if sig_bytes.len() as u64 > MAX_SIGNATURE_BYTES {
        return Err(format!(
            "announcements signature exceeds maximum {MAX_SIGNATURE_BYTES} bytes"
        ));
    }
    nsh_updater::verify(public_key, feed_bytes, sig_bytes)
        .map_err(|err| format!("announcements signature verification failed: {err}"))?;
    let raw: RawAnnouncementFeed = serde_json::from_slice(feed_bytes)
        .map_err(|err| format!("invalid announcements feed JSON: {err}"))?;
    validate_feed(raw, expected_app_id)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn push_unique_candidate(candidates: &mut Vec<String>, candidate: &str) {
    if !candidate.is_empty() && !candidates.iter().any(|c| c == candidate) {
        candidates.push(candidate.to_owned());
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn resolve_localized_entry(map: &BTreeMap<String, String>, locale: &str) -> String {
    let normalized = locale.trim().replace('_', "-");
    let lower = normalized.to_ascii_lowercase();
    let mut candidates: Vec<String> = Vec::with_capacity(6);
    if !lower.is_empty() {
        push_unique_candidate(&mut candidates, &lower);
        match lower.as_str() {
            "zh" | "zh-cn" | "zh-sg" => push_unique_candidate(&mut candidates, "zh-hans"),
            "zh-tw" | "zh-hk" | "zh-mo" => push_unique_candidate(&mut candidates, "zh-hant"),
            _ => {}
        }
        if let Some((base, _)) = lower.split_once('-') {
            push_unique_candidate(&mut candidates, base);
        }
    }
    push_unique_candidate(&mut candidates, "en");
    push_unique_candidate(&mut candidates, "zh-hans");

    for candidate in &candidates {
        if let Some((_, val)) = map
            .iter()
            .find(|(k, _)| k.replace('_', "-").eq_ignore_ascii_case(candidate))
        {
            return val.clone();
        }
    }
    map.values().next().cloned().unwrap_or_default()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn item_matches_context(
    item: &ValidatedAnnouncement,
    channel: &str,
    running_version: Option<&SimpleSemVer>,
) -> bool {
    if !item.channels.is_empty() {
        let effective = {
            let trimmed = channel.trim();
            if trimmed.is_empty() {
                "stable"
            } else {
                trimmed
            }
        };
        if !item
            .channels
            .iter()
            .any(|c| c.eq_ignore_ascii_case(effective))
        {
            return false;
        }
    }
    if let Some(ver) = running_version {
        if let Some(min) = &item.min_version
            && ver < min
        {
            return false;
        }
        if let Some(max) = &item.max_version
            && ver > max
        {
            return false;
        }
    }
    true
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn visible_items_sorted<'a>(
    feed: &'a ValidatedFeed,
    channel: &str,
    running_version: Option<&SimpleSemVer>,
) -> Vec<&'a ValidatedAnnouncement> {
    let mut indexed: Vec<(usize, &'a ValidatedAnnouncement)> = feed
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item_matches_context(item, channel, running_version))
        .collect();
    indexed.sort_by(|(idx_a, a), (idx_b, b)| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| b.published_unix_time.cmp(&a.published_unix_time))
            .then_with(|| idx_a.cmp(idx_b))
    });
    indexed.into_iter().map(|(_, item)| item).collect()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn build_snapshot_json(
    supported: bool,
    feed: Option<&ValidatedFeed>,
    read_ids: &[String],
    fetched_at_ms: u64,
    locale: &str,
    channel: &str,
    running_version_str: &str,
) -> JsonValue {
    if !supported {
        return json!({
            "supported": false,
            "fetchedAtMs": 0,
            "unreadCount": 0,
            "items": [],
        });
    }
    let running_ver = SimpleSemVer::parse(running_version_str).ok();
    let read_set: HashSet<&str> = read_ids.iter().map(String::as_str).collect();
    let mut items_json = Vec::new();
    let mut unread_count: usize = 0;

    if let Some(valid_feed) = feed {
        for item in visible_items_sorted(valid_feed, channel, running_ver.as_ref()) {
            let is_read = read_set.contains(item.id.as_str());
            if !is_read {
                unread_count += 1;
            }
            items_json.push(json!({
                "id": item.id,
                "category": item.category,
                "publishedAt": item.published_at,
                "pinned": item.pinned,
                "read": is_read,
                "title": resolve_localized_entry(&item.title, locale),
                "body": resolve_localized_entry(&item.body, locale),
            }));
        }
    }

    json!({
        "supported": true,
        "fetchedAtMs": fetched_at_ms,
        "unreadCount": unread_count,
        "items": items_json,
    })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn sanitize_read_ids(raw: Vec<String>) -> Vec<String> {
    let mut deduped: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for id in raw {
        let trimmed = id.trim();
        if is_valid_announcement_id(trimmed) && seen.insert(trimmed.to_owned()) {
            deduped.push(trimmed.to_owned());
        }
    }
    if deduped.len() > MAX_READ_IDS {
        let excess = deduped.len() - MAX_READ_IDS;
        deduped.drain(0..excess);
    }
    deduped
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn record_read_id(read_ids: &mut Vec<String>, id: &str) {
    if let Some(pos) = read_ids.iter().position(|existing| existing == id) {
        read_ids.remove(pos);
    }
    read_ids.push(id.to_owned());
    if read_ids.len() > MAX_READ_IDS {
        let excess = read_ids.len() - MAX_READ_IDS;
        read_ids.drain(0..excess);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read_file_bounded(path: &Path, max_bytes: u64) -> Result<Option<Vec<u8>>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("failed opening {}: {err}", path.display())),
    };
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|err| format!("failed reading {}: {err}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "{} exceeds maximum size of {max_bytes} bytes",
            path.display()
        ));
    }
    Ok(Some(buf))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn write_file_atomic(dir: &Path, filename: &str, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|err| format!("failed to create directory {}: {err}", dir.display()))?;
    let seq = TMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".{filename}.tmp-{}-{seq}", std::process::id());
    let tmp_path = dir.join(tmp_name);
    let target_path = dir.join(filename);

    let mut open_opts = OpenOptions::new();
    open_opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        open_opts.mode(0o600);
    }
    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = open_opts.open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed writing {}: {err}", tmp_path.display()));
    }
    if let Err(err) = fs::rename(&tmp_path, &target_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "failed persisting {}: {err}",
            target_path.display()
        ));
    }
    Ok(())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn load_disk_cache(
    config_dir: &Path,
    public_key: &str,
    expected_app_id: &str,
) -> (Option<ValidatedFeed>, u64) {
    let path = config_dir.join(CACHE_FILE_NAME);
    let Ok(Some(bytes)) = read_file_bounded(&path, MAX_DISK_CACHE_BYTES) else {
        return (None, 0);
    };
    let Ok(disk) = serde_json::from_slice::<CachedFeedDisk>(&bytes) else {
        return (None, 0);
    };
    if disk.schema_version != ANNOUNCEMENTS_SCHEMA_VERSION {
        return (None, 0);
    }
    match verify_and_parse_feed(
        public_key,
        expected_app_id,
        disk.feed_json.as_bytes(),
        disk.signature.as_bytes(),
    ) {
        Ok(feed) => (Some(feed), disk.fetched_at_ms),
        Err(_) => (None, 0),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn load_disk_read_ids(config_dir: &Path) -> Result<Vec<String>, String> {
    let path = config_dir.join(STATE_FILE_NAME);
    let Some(bytes) = read_file_bounded(&path, MAX_DISK_STATE_BYTES)? else {
        return Ok(Vec::new());
    };
    let disk = serde_json::from_slice::<ReadStateDisk>(&bytes)
        .map_err(|err| format!("failed parsing {}: {err}", path.display()))?;
    if disk.schema_version != ANNOUNCEMENTS_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schemaVersion {} in {}",
            disk.schema_version,
            path.display()
        ));
    }
    Ok(sanitize_read_ids(disk.read_ids))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn persist_disk_read_ids(config_dir: &Path, read_ids: &[String]) -> Result<(), String> {
    let payload = ReadStateDisk {
        schema_version: ANNOUNCEMENTS_SCHEMA_VERSION,
        read_ids: read_ids.to_vec(),
    };
    let bytes = serde_json::to_vec_pretty(&payload)
        .map_err(|err| format!("failed serializing announcement read state: {err}"))?;
    write_file_atomic(config_dir, STATE_FILE_NAME, &bytes)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn persist_disk_cache(config_dir: &Path, payload: &CachedFeedDisk) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(payload)
        .map_err(|err| format!("failed serializing announcement cache: {err}"))?;
    write_file_atomic(config_dir, CACHE_FILE_NAME, &bytes)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn ensure_loaded_from_disk(
    store: &AnnouncementsStore,
    config_dir: &Path,
    endpoint: &AnnouncementsEndpoint,
    expected_app_id: &str,
    require_read_state: bool,
) -> Result<(), String> {
    {
        let guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        if guard.cache_loaded && guard.read_state_loaded {
            return Ok(());
        }
    }
    let _io_guard = store
        .disk_io_lock
        .lock()
        .map_err(|_| "announcements io lock poisoned".to_owned())?;
    let (need_cache, need_read_state) = {
        let guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        (!guard.cache_loaded, !guard.read_state_loaded)
    };
    if !need_cache && !need_read_state {
        return Ok(());
    }
    let loaded_cache =
        need_cache.then(|| load_disk_cache(config_dir, &endpoint.public_key, expected_app_id));
    let loaded_read_state = need_read_state.then(|| load_disk_read_ids(config_dir));

    let mut read_state_err: Option<String> = None;
    {
        let mut guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        if let Some((feed, fetched_at_ms)) = loaded_cache
            && !guard.cache_loaded
        {
            if !guard.has_verified_feed && feed.is_some() {
                guard.feed = feed;
                guard.fetched_at_ms = fetched_at_ms;
                guard.has_verified_feed = true;
            }
            guard.cache_loaded = true;
        }
        if let Some(read_res) = loaded_read_state
            && !guard.read_state_loaded
        {
            match read_res {
                Ok(read_ids) => {
                    let mut merged = read_ids;
                    for id in std::mem::take(&mut guard.read_ids) {
                        record_read_id(&mut merged, &id);
                    }
                    guard.read_ids = merged;
                    guard.read_state_loaded = true;
                }
                Err(err) => {
                    // Leave `read_state_loaded = false` so destructive persistence never overwrites
                    // unreadable or transiently locked read-state history with an empty list.
                    read_state_err = Some(err);
                }
            }
        }
    }
    if require_read_state && let Some(err) = read_state_err {
        return Err(err);
    }
    Ok(())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
enum FetchedFeed {
    NotFound {
        fetched_at_ms: u64,
    },
    Verified {
        feed: ValidatedFeed,
        feed_json: String,
        signature: String,
        fetched_at_ms: u64,
    },
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn fetch_signed_feed(
    endpoint: &AnnouncementsEndpoint,
    expected_app_id: &str,
) -> Result<FetchedFeed, String> {
    let allow_loopback = is_loopback_http_url(&endpoint.feed_url);
    validate_update_url(&endpoint.feed_url, allow_loopback)?;
    let sig_url = format!("{}.sig", endpoint.feed_url);
    validate_update_url(&sig_url, allow_loopback)?;

    let agent = build_http_agent(
        Some(Duration::from_secs(30)),
        Duration::from_secs(15),
        false,
    );
    let mut response =
        http_get_with_safe_redirects(&agent, &endpoint.feed_url, None, false, allow_loopback)?;
    let status = response.status().as_u16();
    if status == 404 {
        return Ok(FetchedFeed::NotFound {
            fetched_at_ms: now_unix_ms(),
        });
    }
    if status != 200 {
        return Err(format!(
            "HTTP {status} fetching {}",
            redact_url(&endpoint.feed_url)
        ));
    }
    let feed_bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_ANNOUNCEMENTS_BYTES)
        .read_to_vec()
        .map_err(|err| {
            format!(
                "failed reading announcements feed from {}: {err}",
                redact_url(&endpoint.feed_url)
            )
        })?;
    let sig_bytes = fetch_bounded_bytes(&agent, &sig_url, MAX_SIGNATURE_BYTES, allow_loopback)?;

    let feed = verify_and_parse_feed(
        &endpoint.public_key,
        expected_app_id,
        &feed_bytes,
        &sig_bytes,
    )?;
    let feed_json = String::from_utf8(feed_bytes)
        .map_err(|err| format!("announcements feed is not valid UTF-8: {err}"))?;
    let signature = String::from_utf8(sig_bytes)
        .map_err(|err| format!("announcements signature is not valid UTF-8: {err}"))?;

    Ok(FetchedFeed::Verified {
        feed,
        feed_json,
        signature,
        fetched_at_ms: now_unix_ms(),
    })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct QueryContext<'a> {
    config_dir: &'a Path,
    endpoint: Option<&'a AnnouncementsEndpoint>,
    expected_app_id: &'a str,
    running_version: &'a str,
    locale: &'a str,
    channel: &'a str,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn snapshot_with_context(
    store: &AnnouncementsStore,
    ctx: &QueryContext<'_>,
) -> Result<JsonValue, String> {
    let Some(ep) = ctx.endpoint else {
        return Ok(build_snapshot_json(
            false,
            None,
            &[],
            0,
            ctx.locale,
            ctx.channel,
            ctx.running_version,
        ));
    };
    ensure_loaded_from_disk(store, ctx.config_dir, ep, ctx.expected_app_id, false)?;
    let guard = store
        .inner
        .lock()
        .map_err(|_| "announcements state lock poisoned".to_owned())?;
    Ok(build_snapshot_json(
        true,
        guard.feed.as_ref(),
        &guard.read_ids,
        guard.fetched_at_ms,
        ctx.locale,
        ctx.channel,
        ctx.running_version,
    ))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn refresh_with_context(
    store: &Arc<AnnouncementsStore>,
    ctx: &QueryContext<'_>,
) -> Result<JsonValue, String> {
    let Some(ep) = ctx.endpoint else {
        return Err("announcements feed is not configured for this build".into());
    };
    ensure_loaded_from_disk(store, ctx.config_dir, ep, ctx.expected_app_id, false)?;

    {
        let mut guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        if guard.refresh_in_flight {
            return Err("an announcements refresh is already in progress".into());
        }
        guard.refresh_in_flight = true;
    }

    struct RefreshGuard<'a> {
        store: &'a AnnouncementsStore,
    }
    impl Drop for RefreshGuard<'_> {
        fn drop(&mut self) {
            if let Ok(mut guard) = self.store.inner.lock() {
                guard.refresh_in_flight = false;
            }
        }
    }
    let _refresh_guard = RefreshGuard { store };

    let fetched = fetch_signed_feed(ep, ctx.expected_app_id)?;

    match fetched {
        FetchedFeed::NotFound { fetched_at_ms } => {
            let mut guard = store
                .inner
                .lock()
                .map_err(|_| "announcements state lock poisoned".to_owned())?;
            if guard.has_verified_feed {
                // Never let an unsigned HTTP 404 wipe an already verified signed feed.
                return Err(format!(
                    "HTTP 404 fetching {}; keeping existing verified announcements cache",
                    redact_url(&ep.feed_url)
                ));
            }
            guard.feed = Some(ValidatedFeed { items: Vec::new() });
            guard.fetched_at_ms = fetched_at_ms;
            Ok(build_snapshot_json(
                true,
                guard.feed.as_ref(),
                &guard.read_ids,
                guard.fetched_at_ms,
                ctx.locale,
                ctx.channel,
                ctx.running_version,
            ))
        }
        FetchedFeed::Verified {
            feed,
            feed_json,
            signature,
            fetched_at_ms,
        } => {
            let disk_payload = CachedFeedDisk {
                schema_version: ANNOUNCEMENTS_SCHEMA_VERSION,
                fetched_at_ms,
                feed_json,
                signature,
            };
            {
                let _io_guard = store
                    .disk_io_lock
                    .lock()
                    .map_err(|_| "announcements io lock poisoned".to_owned())?;
                // Disk cache write failure is non-fatal when verification succeeded in memory.
                let _ = persist_disk_cache(ctx.config_dir, &disk_payload);
            }
            let mut guard = store
                .inner
                .lock()
                .map_err(|_| "announcements state lock poisoned".to_owned())?;
            guard.feed = Some(feed);
            guard.fetched_at_ms = fetched_at_ms;
            guard.has_verified_feed = true;
            Ok(build_snapshot_json(
                true,
                guard.feed.as_ref(),
                &guard.read_ids,
                guard.fetched_at_ms,
                ctx.locale,
                ctx.channel,
                ctx.running_version,
            ))
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn mark_read_with_context(
    store: &AnnouncementsStore,
    ctx: &QueryContext<'_>,
    id: &str,
) -> Result<JsonValue, String> {
    let Some(ep) = ctx.endpoint else {
        return Err("announcements feed is not configured for this build".into());
    };
    let trimmed_id = id.trim();
    if !is_valid_announcement_id(trimmed_id) {
        return Err(format!("invalid announcement id: {id:?}"));
    }
    ensure_loaded_from_disk(store, ctx.config_dir, ep, ctx.expected_app_id, true)?;

    let _io_guard = store
        .disk_io_lock
        .lock()
        .map_err(|_| "announcements io lock poisoned".to_owned())?;

    let mut candidate_ids = {
        let guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        guard.read_ids.clone()
    };
    record_read_id(&mut candidate_ids, trimmed_id);

    // Persist to disk BEFORE committing to in-memory state so a failed write never diverges memory from disk.
    persist_disk_read_ids(ctx.config_dir, &candidate_ids)?;

    let mut guard = store
        .inner
        .lock()
        .map_err(|_| "announcements state lock poisoned".to_owned())?;
    guard.read_ids = candidate_ids;
    Ok(build_snapshot_json(
        true,
        guard.feed.as_ref(),
        &guard.read_ids,
        guard.fetched_at_ms,
        ctx.locale,
        ctx.channel,
        ctx.running_version,
    ))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn mark_all_read_with_context(
    store: &AnnouncementsStore,
    ctx: &QueryContext<'_>,
) -> Result<JsonValue, String> {
    let Some(ep) = ctx.endpoint else {
        return Err("announcements feed is not configured for this build".into());
    };
    ensure_loaded_from_disk(store, ctx.config_dir, ep, ctx.expected_app_id, true)?;

    let _io_guard = store
        .disk_io_lock
        .lock()
        .map_err(|_| "announcements io lock poisoned".to_owned())?;

    let running_ver = SimpleSemVer::parse(ctx.running_version).ok();
    let mut candidate_ids = {
        let guard = store
            .inner
            .lock()
            .map_err(|_| "announcements state lock poisoned".to_owned())?;
        let mut ids = guard.read_ids.clone();
        if let Some(feed) = guard.feed.as_ref() {
            for item in visible_items_sorted(feed, ctx.channel, running_ver.as_ref()) {
                record_read_id(&mut ids, &item.id);
            }
        }
        ids
    };

    // Persist to disk BEFORE committing to in-memory state.
    persist_disk_read_ids(ctx.config_dir, &candidate_ids)?;

    let mut guard = store
        .inner
        .lock()
        .map_err(|_| "announcements state lock poisoned".to_owned())?;
    guard.read_ids = std::mem::take(&mut candidate_ids);
    Ok(build_snapshot_json(
        true,
        guard.feed.as_ref(),
        &guard.read_ids,
        guard.fetched_at_ms,
        ctx.locale,
        ctx.channel,
        ctx.running_version,
    ))
}

impl DangoFbtEngineSession {
    pub(super) async fn announcements_snapshot_impl(
        this: Instance<Self>,
        locale: String,
        channel: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, locale, channel);
            Ok(json!({
                "supported": false,
                "fetchedAtMs": 0,
                "unreadCount": 0,
                "items": [],
            }))
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let (store, config_dir) = this.with(|session| {
                (
                    Arc::clone(&session.announcements),
                    session.config.directory().to_path_buf(),
                )
            });
            blocking(move || {
                let endpoint = resolve_current_endpoint();
                let ctx = QueryContext {
                    config_dir: &config_dir,
                    endpoint: endpoint.as_ref(),
                    expected_app_id: APP_ID,
                    running_version: RUNNING_VERSION,
                    locale: &locale,
                    channel: &channel,
                };
                snapshot_with_context(&store, &ctx)
            })
            .await
            .map_err(|err| err.to_string())?
        }
    }

    pub(super) async fn announcements_refresh_impl(
        this: Instance<Self>,
        locale: String,
        channel: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, locale, channel);
            Err("announcements are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let (store, config_dir) = this.with(|session| {
                (
                    Arc::clone(&session.announcements),
                    session.config.directory().to_path_buf(),
                )
            });
            blocking(move || {
                let endpoint = resolve_current_endpoint();
                let ctx = QueryContext {
                    config_dir: &config_dir,
                    endpoint: endpoint.as_ref(),
                    expected_app_id: APP_ID,
                    running_version: RUNNING_VERSION,
                    locale: &locale,
                    channel: &channel,
                };
                refresh_with_context(&store, &ctx)
            })
            .await
            .map_err(|err| err.to_string())?
        }
    }

    pub(super) async fn announcements_mark_read_impl(
        this: Instance<Self>,
        id: String,
        locale: String,
        channel: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, id, locale, channel);
            Err("announcements are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let (store, config_dir) = this.with(|session| {
                (
                    Arc::clone(&session.announcements),
                    session.config.directory().to_path_buf(),
                )
            });
            blocking(move || {
                let endpoint = resolve_current_endpoint();
                let ctx = QueryContext {
                    config_dir: &config_dir,
                    endpoint: endpoint.as_ref(),
                    expected_app_id: APP_ID,
                    running_version: RUNNING_VERSION,
                    locale: &locale,
                    channel: &channel,
                };
                mark_read_with_context(&store, &ctx, &id)
            })
            .await
            .map_err(|err| err.to_string())?
        }
    }

    pub(super) async fn announcements_mark_all_read_impl(
        this: Instance<Self>,
        locale: String,
        channel: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, locale, channel);
            Err("announcements are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let (store, config_dir) = this.with(|session| {
                (
                    Arc::clone(&session.announcements),
                    session.config.directory().to_path_buf(),
                )
            });
            blocking(move || {
                let endpoint = resolve_current_endpoint();
                let ctx = QueryContext {
                    config_dir: &config_dir,
                    endpoint: endpoint.as_ref(),
                    expected_app_id: APP_ID,
                    running_version: RUNNING_VERSION,
                    locale: &locale,
                    channel: &channel,
                };
                mark_all_read_with_context(&store, &ctx)
            })
            .await
            .map_err(|err| err.to_string())?
        }
    }
}
