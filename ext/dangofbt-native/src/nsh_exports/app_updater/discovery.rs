use std::cmp::Ordering;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::fs;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::Path;
use std::time::Duration;

use dangofbt_native_core::ui_prefs::default_update_channel_for_version;
use nsh_core::JsonValue;
use nsh_updater::{Asset, Manifest};
use semver::Version;
use serde::Deserialize;
use serde_json::json;
use ureq::Agent;
use ureq::config::AutoHeaderValue;
use ureq::tls::{RootCerts, TlsConfig};

use super::ownership::{DistributionKind, InstallProbe, TargetOs};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::ownership::{UPDATER_CONFIG_ASSET, resources_dir_for_exe_dir};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
const DEFAULT_UPDATER_URL: &str = env!("DANGOFBT_UPDATER_URL");
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const DEFAULT_UPDATER_PUBLIC_KEY: &str = env!("DANGOFBT_UPDATER_PUBLIC_KEY");

const MAX_REDIRECTS: usize = 5;
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_SIGNATURE_BYTES: u64 = 4096;
const MAX_NOTES_BYTES: u64 = 256 * 1024;

pub(in crate::nsh_exports) fn redact_url(url: &str) -> String {
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let Some((scheme, rest)) = without_query.split_once("://") else {
        return without_query.to_owned();
    };
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let path = &rest[authority_end..];
    if let Some((_, host_port)) = authority.rsplit_once('@') {
        format!("{scheme}://<redacted>@{host_port}{path}")
    } else {
        without_query.to_owned()
    }
}

fn authority_of(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if scheme.is_empty() || authority.is_empty() || authority.contains('\\') {
        return None;
    }
    Some((scheme.to_ascii_lowercase(), authority.to_ascii_lowercase()))
}

fn host_of(authority: &str) -> Option<&str> {
    if authority.starts_with('[') {
        let close = authority.find(']')?;
        let inner = &authority[1..close];
        if inner.is_empty() || inner.contains('[') {
            return None;
        }
        let tail = &authority[close + 1..];
        if !tail.is_empty() {
            let port = tail.strip_prefix(':')?;
            if !port.is_empty() && port.parse::<u16>().is_err() {
                return None;
            }
        }
        Some(&authority[..=close])
    } else if let Some((host, port)) = authority.split_once(':') {
        if host.is_empty() || host.contains(['[', ']']) {
            return None;
        }
        if !port.is_empty() && port.parse::<u16>().is_err() {
            return None;
        }
        Some(host)
    } else if authority.contains(['[', ']']) {
        None
    } else {
        Some(authority)
    }
}

fn is_https_url(url: &str) -> bool {
    authority_of(url).is_some_and(|(scheme, _)| scheme == "https")
}

pub(in crate::nsh_exports) fn is_loopback_http_url(url: &str) -> bool {
    let Some((scheme, authority)) = authority_of(url) else {
        return false;
    };
    if scheme != "http" || authority.contains('@') {
        return false;
    }
    host_of(&authority).is_some_and(|host| matches!(host, "127.0.0.1" | "localhost" | "[::1]"))
}

pub(in crate::nsh_exports) fn validate_update_url(
    url: &str,
    allow_loopback_http: bool,
) -> Result<(), String> {
    let safe_display = redact_url(url);
    let (scheme, authority) =
        authority_of(url).ok_or_else(|| format!("invalid update URL: {safe_display:?}"))?;
    if authority.contains('@') {
        return Err(format!(
            "update URL must not carry credentials: {safe_display:?}"
        ));
    }
    let host = host_of(&authority)
        .ok_or_else(|| format!("invalid host in update URL: {safe_display:?}"))?;
    let loopback = allow_loopback_http
        && scheme == "http"
        && matches!(host, "127.0.0.1" | "localhost" | "[::1]");
    if scheme == "https" || loopback {
        Ok(())
    } else {
        Err(format!(
            "update URL must use https:// (got {safe_display:?})"
        ))
    }
}

pub(super) fn derive_feed_origin(updater_url: &str) -> Option<String> {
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
    let origin = format!("{scheme}://{authority}{base_path}");
    validate_update_url(&origin, is_loopback_http_url(&origin)).ok()?;
    Some(origin)
}

pub(super) fn derive_extensions_origin(updater_url: &str) -> Option<String> {
    derive_feed_origin(updater_url).map(|origin| format!("{origin}/extensions"))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn derive_announcements_url(updater_url: &str) -> Option<String> {
    derive_feed_origin(updater_url).map(|origin| format!("{origin}/announcements/latest.json"))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn resolve_announcements_endpoint_from(
    exe_dir: Option<&Path>,
    expected_app_id: &str,
    fallback_updater_url: &str,
    fallback_public_key: &str,
) -> Option<(String, String)> {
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
            return Some((feed_url, public_key));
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
    Some((feed_url, public_key.to_owned()))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(in crate::nsh_exports) fn resolve_current_announcements_endpoint() -> Option<(String, String)> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    resolve_announcements_endpoint_from(
        exe_dir.as_deref(),
        super::APP_ID,
        DEFAULT_UPDATER_URL,
        DEFAULT_UPDATER_PUBLIC_KEY,
    )
}

pub(super) fn resolve_redirect_url(
    base: &str,
    location: &str,
    allow_loopback_http: bool,
) -> Result<String, String> {
    let location = location.trim();
    if location.is_empty() {
        return Err("redirect response contained an empty Location header".into());
    }
    let resolved = if location.split_once("://").is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "+-.".contains(ch))
    }) {
        location.to_owned()
    } else {
        let path_end = base.find(['?', '#']).unwrap_or(base.len());
        let base_no_query = &base[..path_end];
        if location.starts_with("//") {
            let (scheme, _) = base_no_query.split_once("://").ok_or_else(|| {
                format!(
                    "cannot resolve protocol-relative redirect from {:?}",
                    redact_url(base)
                )
            })?;
            format!("{scheme}:{location}")
        } else if location.starts_with('?') {
            format!("{base_no_query}{location}")
        } else if location.starts_with('/') {
            let (scheme, rest) = base_no_query.split_once("://").ok_or_else(|| {
                format!(
                    "cannot resolve root-relative redirect from {:?}",
                    redact_url(base)
                )
            })?;
            let origin_end = rest.find('/').unwrap_or(rest.len());
            format!("{scheme}://{}{location}", &rest[..origin_end])
        } else if let Some((_, rest)) = base_no_query.split_once("://")
            && !rest.contains('/')
        {
            format!("{base_no_query}/{location}")
        } else {
            match base_no_query.rfind('/') {
                Some(slash) => format!("{}{location}", &base_no_query[..=slash]),
                None => location.to_owned(),
            }
        }
    };
    // Never downgrade an HTTPS hop to plain HTTP, even to loopback.
    let next_allow_loopback = allow_loopback_http && !is_https_url(base);
    validate_update_url(&resolved, next_allow_loopback)?;
    Ok(resolved)
}

pub(in crate::nsh_exports) fn build_http_agent(
    global_timeout: Option<Duration>,
    per_read_timeout: Duration,
    identity_encoding: bool,
) -> Agent {
    let tls_config = TlsConfig::builder()
        .root_certs(if cfg!(any(target_os = "android", target_os = "ios")) {
            RootCerts::WebPki
        } else {
            RootCerts::PlatformVerifier
        })
        .build();
    let mut builder = Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(tls_config)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_send_request(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(per_read_timeout))
        .timeout_global(global_timeout)
        .user_agent(format!("DangoFBT/{}", env!("DANGOFBT_APP_VERSION")));
    if identity_encoding {
        builder = builder.accept_encoding(AutoHeaderValue::None);
    }
    builder.build().into()
}

pub(in crate::nsh_exports) fn http_get_with_safe_redirects(
    agent: &Agent,
    initial_url: &str,
    range_start: Option<u64>,
    identity_encoding: bool,
    allow_loopback_http: bool,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    validate_update_url(initial_url, allow_loopback_http)?;
    let mut current_url = initial_url.to_owned();
    let mut current_allow_loopback = allow_loopback_http && !is_https_url(&current_url);
    for _ in 0..=MAX_REDIRECTS {
        let mut req = agent.get(&current_url);
        if identity_encoding {
            req = req.header("Accept-Encoding", "identity");
        }
        if let Some(offset) = range_start {
            req = req.header("Range", format!("bytes={offset}-"));
        }
        let response = req.call().map_err(|err| {
            format!(
                "HTTP request failed for {}: {err}",
                redact_url(&current_url)
            )
        })?;
        let status = response.status().as_u16();
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            let location = response
                .headers()
                .get("location")
                .and_then(|val| val.to_str().ok())
                .ok_or_else(|| format!("redirect HTTP {status} missing Location header"))?;
            current_url = resolve_redirect_url(&current_url, location, current_allow_loopback)?;
            current_allow_loopback = current_allow_loopback && !is_https_url(&current_url);
            continue;
        }
        return Ok(response);
    }
    Err(format!(
        "too many redirects fetching {}",
        redact_url(initial_url)
    ))
}

pub(in crate::nsh_exports) fn fetch_bounded_bytes(
    agent: &Agent,
    url: &str,
    max_bytes: u64,
    allow_loopback_http: bool,
) -> Result<Vec<u8>, String> {
    let response = http_get_with_safe_redirects(agent, url, None, false, allow_loopback_http)?;
    read_bounded(response, url, max_bytes)
}

fn read_bounded(
    mut response: ureq::http::Response<ureq::Body>,
    url: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, String> {
    let status = response.status().as_u16();
    if status != 200 {
        return Err(format!("HTTP {status} fetching {}", redact_url(url)));
    }
    response
        .body_mut()
        .with_config()
        .limit(max_bytes)
        .read_to_vec()
        .map_err(|err| {
            format!(
                "failed reading response body from {}: {err}",
                redact_url(url)
            )
        })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignedRelease {
    #[serde(flatten)]
    manifest: Manifest,
    build: u64,
    commit_sha: String,
    release_page: Option<String>,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Status {
    Newer,
    Switch,
    Current,
    Older,
}

#[derive(Debug)]
pub(super) struct Update {
    pub(super) status: Status,
    pub(super) channel: String,
    pub(super) version: String,
    pub(super) notes: Option<String>,
    pub(super) asset: Option<Asset>,
    build: u64,
    commit_sha: String,
    release_page: Option<String>,
}

pub(super) fn response(update: Option<&Update>) -> JsonValue {
    let Some(update) = update else {
        return json!({"status": "unpublished"});
    };
    json!({
        "status": update.status,
        "channel": update.channel,
        "version": update.version,
        "notes": update.notes,
        "build": update.build,
        "commitSha": update.commit_sha,
        "releasePage": update.release_page,
        "assetUrl": update.asset.as_ref().map(|asset| &asset.url),
    })
}

impl SignedRelease {
    fn classify(
        &self,
        running_version: &str,
        running_build: u64,
        os: TargetOs,
        channel: &str,
    ) -> Result<Status, String> {
        let version = Version::parse(&self.manifest.version)
            .map_err(|err| format!("invalid update version: {err}"))?;
        let current = Version::parse(running_version).map_err(|err| err.to_string())?;
        if self.commit_sha.len() != 40
            || !self.commit_sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("invalid update commitSha".into());
        }
        if !matches!(self.build, 1..=65535)
            || !version.build.is_empty()
            || !(10..=99).contains(&version.major)
            || !(1..=12).contains(&version.minor)
            || version.patch > u64::from(u16::MAX)
        {
            return Err("invalid release version or build".into());
        }
        let target = match (channel, version.pre.split_once('.')) {
            ("stable" | "beta", None) if version.pre.is_empty() => "stable",
            ("nightly", Some(("main", n))) if n.parse::<u64>() == Ok(self.build) => "nightly",
            ("beta", Some(("beta", n))) if n.parse::<u64>().is_ok_and(|n| n > 0) => "beta",
            _ => return Err("invalid update prerelease for channel or build".into()),
        };
        let installed = default_update_channel_for_version(running_version);
        let order = version.cmp_precedence(&current);
        if order == Ordering::Equal {
            return Ok(Status::Current);
        }
        if self.build < running_build && os == TargetOs::Android {
            return Ok(Status::Older);
        }
        if channel != installed && target != installed {
            return Ok(Status::Switch);
        }
        if self.build > running_build && order == Ordering::Greater {
            Ok(Status::Newer)
        } else {
            Ok(Status::Older)
        }
    }
}

fn take_asset(
    manifest: &mut Manifest,
    os: TargetOs,
    arch: &str,
    distribution: DistributionKind,
) -> Option<Asset> {
    let platforms = &mut manifest.platforms;
    match (os, distribution) {
        (_, DistributionKind::Managed) => None,
        (TargetOs::Windows, DistributionKind::WindowsInstalled) => {
            platforms.remove(&format!("windows-{arch}-setup"))
        }
        (TargetOs::Windows, _) => platforms.remove(&format!("windows-{arch}")),
        (TargetOs::Linux, _) => platforms.remove(&format!("linux-{arch}")),
        (TargetOs::MacOs, _) => platforms.remove(&format!("macos-{arch}")),
        (TargetOs::Android, _) => platforms
            .remove(&format!("android-{arch}"))
            .or_else(|| platforms.remove("android")),
        (TargetOs::Ios, _) => platforms.remove("ios"),
        (TargetOs::Other, _) => None,
    }
}

pub(super) fn check(
    probe: &InstallProbe,
    distribution: DistributionKind,
    arch: &str,
    channel: &str,
    locale: &str,
) -> Result<Option<Update>, String> {
    let base_config = probe.updater_config()?;
    let trimmed_channel = channel.trim();
    let effective_channel = if trimmed_channel.is_empty() {
        "stable"
    } else {
        trimmed_channel
    };
    let selected_config = if effective_channel == "stable" {
        base_config
    } else {
        base_config
            .channel(effective_channel)
            .map_err(|err| err.to_string())?
    };
    let public_key = selected_config
        .public_key
        .as_deref()
        .ok_or_else(|| "updater configuration is missing publicKey".to_owned())?;
    let manifest_url = selected_config.manifest_url();
    let allow_loopback_http = is_loopback_http_url(&manifest_url);
    validate_update_url(&manifest_url, allow_loopback_http)?;
    let signature_url = selected_config
        .signature_url()
        .ok_or_else(|| "updater configuration cannot resolve signature URL".to_owned())?;
    validate_update_url(&signature_url, allow_loopback_http)?;

    let agent = build_http_agent(
        Some(Duration::from_secs(60)),
        Duration::from_secs(30),
        false,
    );
    let response =
        http_get_with_safe_redirects(&agent, &manifest_url, None, false, allow_loopback_http)?;
    if response.status() == 404 {
        return Ok(None);
    }
    let manifest_bytes = read_bounded(response, &manifest_url, MAX_MANIFEST_BYTES)?;
    let signature_bytes = fetch_bounded_bytes(
        &agent,
        &signature_url,
        MAX_SIGNATURE_BYTES,
        allow_loopback_http,
    )?;

    nsh_updater::verify(public_key, &manifest_bytes, &signature_bytes)
        .map_err(|err| format!("update manifest signature verification failed: {err}"))?;

    let mut release: SignedRelease = serde_json::from_slice(&manifest_bytes)
        .map_err(|err| format!("invalid update manifest JSON: {err}"))?;
    if release.manifest.id != probe.app_id {
        return Err(format!(
            "update manifest app id {:?} does not match {:?}",
            release.manifest.id, probe.app_id
        ));
    }
    let status = release.classify(
        &probe.running_version,
        super::running_build(),
        probe.os,
        effective_channel,
    )?;
    let version = &release.manifest.version;
    if effective_channel == "nightly" {
        let origin = manifest_url
            .strip_suffix("/nightly/latest.json")
            .filter(|base| !base.contains(['?', '#']))
            .ok_or("invalid Main update feed URL")?;
        let expected = format!("{origin}/releases/v{version}/index.html");
        if release.release_page.as_deref() != Some(expected.as_str()) {
            return Err("releasePage does not match Main update origin and version".into());
        }
    } else if let Some(page) = &release.release_page
        && page != &format!("https://github.com/DangoVR/DangoFBT/releases/tag/v{version}")
    {
        return Err("releasePage does not match update version".into());
    }
    let manifest = &mut release.manifest;
    let mut asset = take_asset(manifest, probe.os, arch, distribution);
    if let Some(asset) = &mut asset {
        asset.url = resolve_redirect_url(&manifest_url, &asset.url, allow_loopback_http)?;
    }
    let mut notes = manifest.notes.take();
    if status != Status::Current
        && let Some(file) = nsh_updater::notes_for(&manifest.localized_notes, locale.trim())
        && let Ok(url) = resolve_redirect_url(&manifest_url, &file.url, allow_loopback_http)
        && let Ok(bytes) = fetch_bounded_bytes(&agent, &url, MAX_NOTES_BYTES, allow_loopback_http)
        && let Ok(localized) = nsh_updater::open_notes(file, bytes)
    {
        notes = Some(localized);
    }
    Ok(Some(Update {
        status,
        channel: effective_channel.to_owned(),
        version: std::mem::take(&mut manifest.version),
        notes,
        asset,
        build: release.build,
        commit_sha: release.commit_sha,
        release_page: release.release_page,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "abcdef0123456789abcdef0123456789abcdef01";

    fn signed(version: &str, build: u64) -> SignedRelease {
        serde_json::from_value(json!({
            "id": "dev.dangovr.dangofbt",
            "version": version,
            "build": build,
            "commitSha": SHA,
        }))
        .unwrap()
    }

    #[test]
    fn switching_binary_channels_ignores_precedence() {
        for (running, target, channel) in [
            ("26.12.0-beta.9", "26.12.0-main.21", "nightly"),
            ("26.12.0-main.20", "26.12.0-beta.9", "beta"),
            ("26.12.0", "26.12.0-beta.9", "beta"),
            ("26.12.0-beta.9", "26.12.0", "stable"),
        ] {
            let status = signed(target, 21)
                .classify(running, 20, TargetOs::Windows, channel)
                .unwrap();
            assert_eq!(json!(status), "switch", "{running} to {target}");
        }
        let beta = signed("26.12.0-beta.9", 19);
        for (os, expected) in [
            (TargetOs::Linux, Status::Switch),
            (TargetOs::Android, Status::Older),
        ] {
            assert_eq!(
                beta.classify("26.12.0-main.20", 20, os, "beta").unwrap(),
                expected
            );
        }
    }

    #[test]
    fn main_requires_both_higher_version_and_signed_build() {
        for (running, target, build, expected) in [
            ("26.12.0-main.20", "26.12.0-main.21", 21, Status::Newer),
            ("27.1.0-main.20", "26.12.0-main.21", 21, Status::Older),
            ("26.12.0-main.20", "27.1.0-main.19", 19, Status::Older),
            ("26.12.0-main.20", "26.12.0-main.20", 20, Status::Current),
        ] {
            assert_eq!(
                signed(target, build)
                    .classify(running, 20, TargetOs::Linux, "nightly")
                    .unwrap(),
                expected,
                "{running} to {target}"
            );
        }
    }

    #[test]
    fn mirrored_stable_does_not_switch_or_roll_back_stable() {
        let release = signed("26.12.0", 20);
        for (running, build, expected) in [
            ("26.12.0", 20, Status::Current),
            ("27.1.0", 19, Status::Older),
            ("26.11.0", 21, Status::Older),
            ("26.11.0", 19, Status::Newer),
            ("26.12.0-beta.9", 19, Status::Newer),
            ("26.12.0-beta.9", 21, Status::Older),
        ] {
            assert_eq!(
                release
                    .classify(running, build, TargetOs::Linux, "beta")
                    .unwrap(),
                expected
            );
        }
    }

    #[test]
    fn preview_requires_signed_build_matching_the_version_and_full_commit() {
        let classify = |release: &SignedRelease| {
            release.classify("26.12.0-beta.9", 20, TargetOs::Linux, "nightly")
        };
        for (target, build) in [
            ("26.12.0-main.21", 22),
            ("26.12.0-main.0", 0),
            ("26.12.0-main.65536", 65536),
            ("26.12.0-main.21+other", 21),
            ("26.12.0", 21),
            ("26.12.0-beta.9", 21),
        ] {
            assert!(classify(&signed(target, build)).is_err());
        }
        let mut release = signed("26.12.0-main.21", 21);
        release.commit_sha = SHA[..10].into();
        assert!(classify(&release).is_err());
    }
}
