use std::fs::{self, File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nsh_updater::Download;
use ureq::Agent;

use super::discovery::{
    Status, Update, build_http_agent, http_get_with_safe_redirects, is_loopback_http_url,
    validate_update_url,
};
use super::{DistributionKind, InstallRoute};

const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(60);
const PROGRESS_MIN_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VerifiedOffer {
    pub(super) route: InstallRoute,
    pub(super) channel_switch: bool,
    pub(super) offer_id: u64,
    pub(super) channel: String,
    pub(super) app_id: String,
    pub(super) version: String,
    pub(super) notes: Option<String>,
    pub(super) url: String,
    pub(super) sha256: String,
    pub(super) size: u64,
    pub(super) staged_path: Option<PathBuf>,
}

pub(super) fn is_valid_sha256_hex(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(super) fn native_offer(
    update: &Update,
    app_id: &str,
    distribution: DistributionKind,
) -> Result<Option<VerifiedOffer>, String> {
    if !matches!(update.status, Status::Newer | Status::Switch) {
        return Ok(None);
    }
    let channel_switch = update.status == Status::Switch;
    let route = match distribution {
        DistributionKind::WindowsInstalled => InstallRoute::Setup,
        DistributionKind::Standalone if channel_switch => InstallRoute::Standalone,
        _ => return Ok(None),
    };
    let Some(available) = &update.asset else {
        return Ok(None);
    };
    let path = available.url.split(['?', '#']).next().unwrap_or_default();
    if !path.ends_with(route.extension()) {
        return Err(format!("expected a {} update asset", route.extension()));
    }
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

    Ok(Some(VerifiedOffer {
        route,
        channel_switch,
        offer_id: 0,
        channel: update.channel.clone(),
        app_id: app_id.to_owned(),
        version: update.version.clone(),
        notes: update.notes.clone(),
        url: available.url.clone(),
        sha256,
        size,
        staged_path: None,
    }))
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

pub(super) fn staged_paths(staging_dir: &Path, offer: &VerifiedOffer) -> (PathBuf, PathBuf) {
    let prefix: String = offer.sha256.chars().take(12).collect();
    let safe_version = sanitize_filename_part(&offer.version);
    let suffix = match offer.route {
        InstallRoute::Setup => "-setup.exe",
        InstallRoute::Standalone => offer.route.extension(),
    };
    let base_name = format!("DangoFBT-{safe_version}-{prefix}{suffix}");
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

pub(super) fn download_verified(
    offer: &VerifiedOffer,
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

    let (final_path, part_path) = staged_paths(staging_dir, offer);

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
