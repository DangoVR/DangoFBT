use std::fs::{self, File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nsh_updater::{Config, Download, Manifest};
use ureq::Agent;
use ureq::config::AutoHeaderValue;
use ureq::tls::{RootCerts, TlsConfig};

pub(super) const WINDOWS_SETUP_PLATFORM: &str = "windows-x86_64-setup";
const MAX_REDIRECTS: usize = 5;
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_SIGNATURE_BYTES: u64 = 4096;
const MAX_NOTES_BYTES: u64 = 256 * 1024;
const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(60);
const PROGRESS_MIN_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VerifiedWindowsSetupOffer {
    pub(super) offer_id: u64,
    pub(super) channel: String,
    pub(super) app_id: String,
    pub(super) version: String,
    pub(super) notes: Option<String>,
    pub(super) url: String,
    pub(super) sha256: String,
    pub(super) size: u64,
    pub(super) staged_path: Option<PathBuf>,
    pub(super) staged_verified: bool,
}

pub(super) fn is_valid_sha256_hex(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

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
        .root_certs(RootCerts::PlatformVerifier)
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
    let mut response = http_get_with_safe_redirects(agent, url, None, false, allow_loopback_http)?;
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

pub(super) fn check_windows_setup_from_config(
    config_bytes: &[u8],
    expected_app_id: &str,
    expected_running_version: &str,
    channel: &str,
    locale: &str,
) -> Result<Option<VerifiedWindowsSetupOffer>, String> {
    let base_config = Config::parse(config_bytes)
        .map_err(|err| format!("invalid packaged updater configuration: {err}"))?;
    if base_config.id != expected_app_id {
        return Err(format!(
            "packaged updater configuration app id {:?} does not match {:?}",
            base_config.id, expected_app_id
        ));
    }
    if base_config.version != expected_running_version {
        return Err(format!(
            "packaged updater configuration version {:?} does not match running version {:?}",
            base_config.version, expected_running_version
        ));
    }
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
    if !selected_config.has_source() {
        return Err("updater configuration does not declare a feed URL".into());
    }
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
    let manifest_bytes = fetch_bounded_bytes(
        &agent,
        &manifest_url,
        MAX_MANIFEST_BYTES,
        allow_loopback_http,
    )?;
    let signature_bytes = fetch_bounded_bytes(
        &agent,
        &signature_url,
        MAX_SIGNATURE_BYTES,
        allow_loopback_http,
    )?;

    nsh_updater::verify(public_key, &manifest_bytes, &signature_bytes)
        .map_err(|err| format!("update manifest signature verification failed: {err}"))?;

    let raw_manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|err| format!("invalid update manifest JSON: {err}"))?;
    if raw_manifest.id != expected_app_id {
        return Err(format!(
            "update manifest app id {:?} does not match {:?}",
            raw_manifest.id, expected_app_id
        ));
    }

    let Some(available) = selected_config
        .check(
            &manifest_bytes,
            Some(&signature_bytes),
            WINDOWS_SETUP_PLATFORM,
        )
        .map_err(|err| err.to_string())?
    else {
        return Ok(None);
    };

    let size = available
        .size
        .filter(|&bytes| bytes > 0)
        .ok_or_else(|| "update manifest asset is missing required size".to_owned())?;
    let sha256 = available
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|digest| is_valid_sha256_hex(digest))
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| "update manifest asset is missing valid sha256".to_owned())?;
    validate_update_url(&available.url, allow_loopback_http)?;

    let notes = resolve_release_notes(&agent, &available, locale, allow_loopback_http);

    Ok(Some(VerifiedWindowsSetupOffer {
        offer_id: 0,
        channel: effective_channel.to_owned(),
        app_id: expected_app_id.to_owned(),
        version: available.version,
        notes,
        url: available.url,
        sha256,
        size,
        staged_path: None,
        staged_verified: false,
    }))
}

fn resolve_release_notes(
    agent: &Agent,
    available: &nsh_updater::Available,
    locale: &str,
    allow_loopback_http: bool,
) -> Option<String> {
    let trimmed = locale.trim();
    if !trimmed.is_empty()
        && let Some(notes_file) = nsh_updater::notes_for(&available.localized_notes, trimmed)
        && validate_update_url(&notes_file.url, allow_loopback_http).is_ok()
        && let Ok(bytes) =
            fetch_bounded_bytes(agent, &notes_file.url, MAX_NOTES_BYTES, allow_loopback_http)
        && let Ok(localized) = nsh_updater::open_notes(notes_file, bytes)
    {
        return Some(localized);
    }
    available.notes.clone()
}

pub(super) fn sanitize_filename_part(raw: &str) -> String {
    raw.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

pub(super) fn staged_setup_paths(
    staging_dir: &Path,
    version: &str,
    sha256: &str,
) -> (PathBuf, PathBuf) {
    let prefix: String = sha256.chars().take(12).collect();
    let safe_version = sanitize_filename_part(version);
    let base_name = format!("DangoFBT-{safe_version}-{prefix}-setup.exe");
    let final_path = staging_dir.join(&base_name);
    let part_path = staging_dir.join(format!("{base_name}.part"));
    (final_path, part_path)
}

pub(super) fn verify_file_with_download(
    path: &Path,
    expected_sha256: &str,
    expected_size: u64,
) -> Result<(), String> {
    let mut file =
        File::open(path).map_err(|err| format!("failed to open {}: {err}", path.display()))?;
    let mut verifier = Download::new(expected_sha256, Some(expected_size));
    let mut buf = [0u8; DOWNLOAD_CHUNK_BYTES];
    loop {
        let read = file
            .read(&mut buf)
            .map_err(|err| format!("failed reading {}: {err}", path.display()))?;
        if read == 0 {
            break;
        }
        verifier
            .update(&buf[..read])
            .map_err(|err| err.to_string())?;
    }
    verifier.finish().map_err(|err| err.to_string())
}

fn parse_content_range(header: &str, expected_start: u64, expected_total: u64) -> bool {
    let Some(spec) = header.trim().strip_prefix("bytes ") else {
        return false;
    };
    let Some((range_part, total_part)) = spec.split_once('/') else {
        return false;
    };
    let Some((start_str, end_str)) = range_part.split_once('-') else {
        return false;
    };
    let Ok(start) = start_str.parse::<u64>() else {
        return false;
    };
    let Ok(end) = end_str.parse::<u64>() else {
        return false;
    };
    let Ok(total) = total_part.parse::<u64>() else {
        return false;
    };
    start == expected_start && total == expected_total && end.checked_add(1) == Some(expected_total)
}

fn feed_existing_prefix(
    path: &Path,
    expected_len: u64,
    cancel: &AtomicBool,
    verifier: &mut Download,
) -> Result<(), String> {
    let mut file = File::open(path)
        .map_err(|err| format!("failed opening partial download {}: {err}", path.display()))?;
    let mut remaining = expected_len;
    let mut buf = [0u8; DOWNLOAD_CHUNK_BYTES];
    while remaining > 0 {
        if cancel.load(Ordering::Acquire) {
            return Err("download cancelled".into());
        }
        let to_read = (remaining as usize).min(buf.len());
        let read = file
            .read(&mut buf[..to_read])
            .map_err(|err| format!("failed reading partial download {}: {err}", path.display()))?;
        if read == 0 {
            return Err("partial download truncated while hashing prefix".into());
        }
        verifier
            .update(&buf[..read])
            .map_err(|err| err.to_string())?;
        remaining -= read as u64;
    }
    Ok(())
}

fn replace_file_from_part(part_path: &Path, final_path: &Path) -> Result<(), String> {
    if final_path.exists() {
        let _ = fs::remove_file(final_path);
    }
    fs::rename(part_path, final_path).map_err(|err| {
        format!(
            "failed moving verified installer {} -> {}: {err}",
            part_path.display(),
            final_path.display()
        )
    })
}

fn check_cancelled(cancel: &AtomicBool, part_path: &Path) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        let _ = fs::remove_file(part_path);
        return Err("download cancelled".into());
    }
    Ok(())
}

pub(super) fn download_verified_setup(
    offer: &VerifiedWindowsSetupOffer,
    staging_dir: &Path,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    if !is_valid_sha256_hex(&offer.sha256) || offer.size == 0 {
        return Err("verified offer is missing valid size or sha256".into());
    }
    let allow_loopback_http = is_loopback_http_url(&offer.url);
    validate_update_url(&offer.url, allow_loopback_http)?;

    fs::create_dir_all(staging_dir).map_err(|err| {
        format!(
            "could not create update staging directory {}: {err}",
            staging_dir.display()
        )
    })?;

    let (final_path, part_path) = staged_setup_paths(staging_dir, &offer.version, &offer.sha256);

    check_cancelled(cancel, &part_path)?;

    if final_path.is_file() {
        if verify_file_with_download(&final_path, &offer.sha256, offer.size).is_ok() {
            check_cancelled(cancel, &part_path)?;
            on_progress(offer.size, offer.size);
            return Ok(final_path);
        }
        let _ = fs::remove_file(&final_path);
    }

    check_cancelled(cancel, &part_path)?;

    let mut existing_len = fs::metadata(&part_path).ok().map_or(0, |meta| meta.len());
    if existing_len == offer.size {
        if verify_file_with_download(&part_path, &offer.sha256, offer.size).is_ok() {
            check_cancelled(cancel, &part_path)?;
            replace_file_from_part(&part_path, &final_path)?;
            on_progress(offer.size, offer.size);
            return Ok(final_path);
        }
        let _ = fs::remove_file(&part_path);
        existing_len = 0;
    } else if existing_len > offer.size {
        let _ = fs::remove_file(&part_path);
        existing_len = 0;
    }

    check_cancelled(cancel, &part_path)?;

    let agent = build_http_agent(None, Duration::from_secs(30), true);
    let open_res = open_download_response(
        &agent,
        &offer.url,
        &part_path,
        existing_len,
        offer.size,
        allow_loopback_http,
        cancel,
    );
    check_cancelled(cancel, &part_path)?;
    let (response, resumed_from) = open_res?;

    let mut verifier = Download::new(&offer.sha256, Some(offer.size));
    let mut part_file = if resumed_from > 0 {
        if let Err(err) = feed_existing_prefix(&part_path, resumed_from, cancel, &mut verifier) {
            if cancel.load(Ordering::Acquire) {
                let _ = fs::remove_file(&part_path);
                return Err("download cancelled".into());
            }
            return Err(err);
        }
        check_cancelled(cancel, &part_path)?;
        OpenOptions::new()
            .append(true)
            .open(&part_path)
            .map_err(|err| format!("failed opening {} for resume: {err}", part_path.display()))?
    } else {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&part_path)
            .map_err(|err| format!("failed creating {}: {err}", part_path.display()))?
    };

    let mut received = resumed_from;
    let mut last_emitted_at = Instant::now();
    let mut last_emitted_bytes = 0u64;
    let mut emitted_once = false;
    if resumed_from > 0 {
        on_progress(received, offer.size);
        last_emitted_bytes = received;
        emitted_once = true;
    }

    let mut reader = response.into_body().into_reader();
    let mut buf = [0u8; DOWNLOAD_CHUNK_BYTES];
    loop {
        if cancel.load(Ordering::Acquire) {
            drop(part_file);
            let _ = fs::remove_file(&part_path);
            return Err("download cancelled".into());
        }
        let read = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(count) => count,
            Err(err) => {
                let _ = part_file.flush();
                drop(part_file);
                check_cancelled(cancel, &part_path)?;
                return Err(format!("update download interrupted: {err}"));
            }
        };
        if cancel.load(Ordering::Acquire) {
            drop(part_file);
            let _ = fs::remove_file(&part_path);
            return Err("download cancelled".into());
        }
        match verifier.update(&buf[..read]) {
            Ok(total_so_far) => received = total_so_far,
            Err(err) => {
                drop(part_file);
                let _ = fs::remove_file(&part_path);
                return Err(format!("update download verification failed: {err}"));
            }
        }
        if let Err(err) = part_file.write_all(&buf[..read]) {
            let _ = part_file.flush();
            drop(part_file);
            check_cancelled(cancel, &part_path)?;
            return Err(format!(
                "failed writing staged update {}: {err}",
                part_path.display()
            ));
        }

        let should_emit = !emitted_once
            || received == offer.size
            || last_emitted_at.elapsed() >= PROGRESS_INTERVAL
            || received.saturating_sub(last_emitted_bytes) >= PROGRESS_MIN_BYTES;
        if should_emit {
            on_progress(received, offer.size);
            last_emitted_at = Instant::now();
            last_emitted_bytes = received;
            emitted_once = true;
        }
    }

    part_file
        .flush()
        .map_err(|err| format!("failed flushing {}: {err}", part_path.display()))?;
    drop(part_file);

    check_cancelled(cancel, &part_path)?;

    if let Err(err) = verifier.finish() {
        if received < offer.size {
            return Err(format!("update download incomplete: {err}"));
        }
        let _ = fs::remove_file(&part_path);
        return Err(format!("update download verification failed: {err}"));
    }

    check_cancelled(cancel, &part_path)?;
    replace_file_from_part(&part_path, &final_path)?;
    if !emitted_once || last_emitted_bytes != offer.size {
        on_progress(offer.size, offer.size);
    }
    Ok(final_path)
}

fn open_download_response(
    agent: &Agent,
    url: &str,
    part_path: &Path,
    existing_len: u64,
    expected_size: u64,
    allow_loopback_http: bool,
    cancel: &AtomicBool,
) -> Result<(ureq::http::Response<ureq::Body>, u64), String> {
    if existing_len > 0 {
        let response = http_get_with_safe_redirects(
            agent,
            url,
            Some(existing_len),
            true,
            allow_loopback_http,
        )?;
        check_cancelled(cancel, part_path)?;
        let status = response.status().as_u16();
        if status == 206 {
            let valid_range = response
                .headers()
                .get("content-range")
                .and_then(|val| val.to_str().ok())
                .is_some_and(|header| parse_content_range(header, existing_len, expected_size));
            if valid_range {
                return Ok((response, existing_len));
            }
            drop(response);
            let _ = fs::remove_file(part_path);
        } else if status == 200 {
            return Ok((response, 0));
        } else if status == 416 {
            drop(response);
            let _ = fs::remove_file(part_path);
        } else {
            return Err(format!("update download failed with HTTP {status}"));
        }
    }

    check_cancelled(cancel, part_path)?;
    let response = http_get_with_safe_redirects(agent, url, None, true, allow_loopback_http)?;
    check_cancelled(cancel, part_path)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(format!("update download failed with HTTP {status}"));
    }
    Ok((response, 0))
}
