use std::collections::BTreeMap;
use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use super::{
    AnnouncementsEndpoint, AnnouncementsStore, CACHE_FILE_NAME, QueryContext, STATE_FILE_NAME,
    SimpleSemVer, derive_announcements_url, mark_all_read_with_context, mark_read_with_context,
    parse_rfc3339_unix_time, refresh_with_context, resolve_announcements_endpoint_from,
    resolve_localized_entry, snapshot_with_context, verify_and_parse_feed,
};

const TEST_APP_ID: &str = "dev.dangovr.dangofbt";
// Deterministic Ed25519 test keys (never used for releases).
const TEST_SECRET_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
const TEST_PUBLIC_KEY: &str = "iojj3XQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1w=";
const OTHER_PUBLIC_KEY: &str = "O2onvM62pC1io6jQKm8Nc2UyFXcd4kOmOsBIoYtZ2ik=";

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "dangofbt-announcements-test-{}-{}-{id}",
            std::process::id(),
            tag
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn spawn_http_server(routes: Vec<(String, u16, Vec<u8>)>) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        for _ in 0..routes.len() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf = [0u8; 4096];
            let n = stream.read(&mut req_buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&req_buf[..n]);
            let req_path = req
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let matched = routes
                .iter()
                .find(|(path, _, _)| path == req_path)
                .map(|(_, status, body)| (*status, body.as_slice()));
            let (status, body) = matched.unwrap_or((404, b"not found"));
            let reason = match status {
                200 => "OK",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "Error",
            };
            let header = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body);
            let _ = stream.flush();
        }
    });
    (format!("http://{addr}"), handle)
}

fn sample_feed_json() -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "id": TEST_APP_ID,
        "updatedAt": "2026-12-21T16:00:00Z",
        "items": [
            {
                "id": "old-notice",
                "category": "notice",
                "publishedAt": "2026-12-01T08:00:00Z",
                "pinned": false,
                "channels": [],
                "title": { "en": "Old Notice", "zh-Hans": "旧通知" },
                "body": { "en": "Old body", "zh-Hans": "旧正文" }
            },
            {
                "id": "pinned-event",
                "category": "event",
                "publishedAt": "2026-12-10T12:30:00+08:00",
                "pinned": true,
                "channels": [],
                "title": { "en": "Winter Event", "zh-Hans": "冬季活动" },
                "body": { "en": "Join **now**!", "zh-Hans": "立即加入！" }
            },
            {
                "id": "nightly-only",
                "category": "update",
                "publishedAt": "2026-12-21T15:00:00Z",
                "pinned": false,
                "channels": ["nightly"],
                "minVersion": "26.12.0-nightly.1",
                "maxVersion": "26.12.0-nightly.9",
                "title": { "en": "Nightly Build", "zh-Hans": "每夜构建" },
                "body": { "en": "Nightly details", "zh-Hans": "每夜构建详情" }
            },
            {
                "id": "future-version-only",
                "category": "maintenance",
                "publishedAt": "2026-12-22T00:00:00Z",
                "pinned": false,
                "channels": [],
                "minVersion": "27.0.0",
                "title": { "en": "Future" },
                "body": { "en": "Future body" }
            }
        ]
    })
    .to_string()
}

#[test]
fn derives_announcements_url_from_channel_urls() {
    assert_eq!(
        derive_announcements_url("https://updates.dangovr.dev/dangofbt/stable/latest.json")
            .as_deref(),
        Some("https://updates.dangovr.dev/dangofbt/announcements/latest.json")
    );
    assert_eq!(
        derive_announcements_url("https://updates.dangovr.dev/dangofbt/nightly/latest.json?x=1")
            .as_deref(),
        Some("https://updates.dangovr.dev/dangofbt/announcements/latest.json")
    );
    assert_eq!(
        derive_announcements_url("http://127.0.0.1:8080/beta/latest.json").as_deref(),
        Some("http://127.0.0.1:8080/announcements/latest.json")
    );
    assert_eq!(
        derive_announcements_url("https://updates.dangovr.dev/latest.json"),
        None
    );
    assert_eq!(
        derive_announcements_url("https://updates.dangovr.dev/dangofbt/stable/other.json"),
        None
    );
}

#[test]
fn preview_notices_target_the_subscription_and_running_version_range() {
    let mut raw: serde_json::Value = serde_json::from_str(&sample_feed_json()).unwrap();
    let notice = &mut raw["items"][2];
    notice["minVersion"] = "27.1.0-main.99".into();
    notice["maxVersion"] = "27.1.0-main.101".into();
    let feed = super::validate_feed(serde_json::from_value(raw).unwrap(), TEST_APP_ID).unwrap();
    let visible = |channel, version| {
        let version = SimpleSemVer::parse(version).unwrap();
        super::visible_items_sorted(&feed, channel, Some(&version))
            .iter()
            .any(|item| item.id == "nightly-only")
    };
    assert!(!visible("nightly", "27.1.0-beta.9"));
    assert!(visible("nightly", "27.1.0-main.99"));
    assert!(visible("nightly", "27.1.0-main.100"));
    assert!(!visible("beta", "27.1.0-main.100"));
    assert!(visible("nightly", "27.1.0-main.101"));
    assert!(!visible("nightly", "27.1.0-main.102"));
    assert!(!visible("nightly", "27.1.0-nightly.1"));
}

#[test]
fn semver_ordering_handles_calver_prereleases() {
    let b2 = SimpleSemVer::parse("26.12.0-beta.2").unwrap();
    let n1 = SimpleSemVer::parse("26.12.0-nightly.1").unwrap();
    let n2 = SimpleSemVer::parse("26.12.0-nightly.2").unwrap();
    let n10 = SimpleSemVer::parse("26.12.0-nightly.10").unwrap();
    let stable = SimpleSemVer::parse("26.12.0").unwrap();
    assert!(b2 < n1);
    assert!(n1 < n2);
    assert!(n2 < n10);
    assert!(n10 < stable);

    // Reject malformed SemVer (leading zeros, empty build, overflow, non-ASCII).
    assert!(SimpleSemVer::parse("01.0.0").is_err());
    assert!(SimpleSemVer::parse("1.0.0-beta.01").is_err());
    assert!(SimpleSemVer::parse("1.0.0+").is_err());
    assert!(SimpleSemVer::parse("1.0.0-beta.18446744073709551616").is_err());
    assert!(SimpleSemVer::parse("1.0.１").is_err());
}

#[test]
fn parses_rfc3339_timestamps_with_offsets() {
    let utc = parse_rfc3339_unix_time("2026-12-21T08:00:00Z").unwrap();
    let plus8 = parse_rfc3339_unix_time("2026-12-21T16:00:00+08:00").unwrap();
    let minus5 = parse_rfc3339_unix_time("2026-12-21T03:00:00-05:00").unwrap();
    assert_eq!(utc, plus8);
    assert_eq!(utc, minus5);
    let frac_early = parse_rfc3339_unix_time("2026-12-21T08:00:00.100Z").unwrap();
    let frac_late = parse_rfc3339_unix_time("2026-12-21T08:00:00.900Z").unwrap();
    assert!(frac_late > frac_early);
    assert_eq!(frac_early.1, 100_000_000);
    assert_eq!(frac_late.1, 900_000_000);
    assert!(parse_rfc3339_unix_time("not-a-timestamp").is_none());
    assert!(parse_rfc3339_unix_time("2026-02-30T00:00:00Z").is_none());
    // Non-ASCII digits, signed numeric fields, leap second 60, and surrounding whitespace are rejected.
    assert!(parse_rfc3339_unix_time("2026-12-21T12:34:１Z").is_none());
    assert!(parse_rfc3339_unix_time("2026-+1-21T08:00:00Z").is_none());
    assert!(parse_rfc3339_unix_time("2026-12-21T+8:00:00Z").is_none());
    assert!(parse_rfc3339_unix_time("2026-12-21T08:00:00++1:00").is_none());
    assert!(parse_rfc3339_unix_time("-026-12-21T08:00:00Z").is_none());
    assert!(parse_rfc3339_unix_time("2026-12-21T08:00:60Z").is_none());
    assert!(parse_rfc3339_unix_time(" 2026-12-21T08:00:00Z").is_none());
    assert!(parse_rfc3339_unix_time("2026-12-21T08:00:00Z\u{00a0}").is_none());
    assert!(SimpleSemVer::parse(" 1.2.3").is_err());
    assert!(SimpleSemVer::parse("1.2.3\u{00a0}").is_err());
    assert!(SimpleSemVer::parse("").is_err());
}

#[test]
fn resolves_locale_fallback_chain() {
    let map = BTreeMap::from([
        ("en".to_owned(), "English".to_owned()),
        ("zh-Hans".to_owned(), "简体中文".to_owned()),
        ("zh-Hant".to_owned(), "繁體中文".to_owned()),
        ("ja".to_owned(), "日本語".to_owned()),
    ]);
    assert_eq!(resolve_localized_entry(&map, "zh-Hans"), "简体中文");
    assert_eq!(resolve_localized_entry(&map, "zh_CN"), "简体中文");
    assert_eq!(resolve_localized_entry(&map, "zh-TW"), "繁體中文");
    assert_eq!(resolve_localized_entry(&map, "ja-JP"), "日本語");
    assert_eq!(resolve_localized_entry(&map, "de-DE"), "English");

    // Generic `zh` fallback is preferred over `en` for zh-Hans / zh-Hant / zh-TW.
    let generic_zh = BTreeMap::from([
        ("en".to_owned(), "English".to_owned()),
        ("zh".to_owned(), "通用中文".to_owned()),
    ]);
    assert_eq!(resolve_localized_entry(&generic_zh, "zh-Hans"), "通用中文");
    assert_eq!(resolve_localized_entry(&generic_zh, "zh-Hant"), "通用中文");
    assert_eq!(resolve_localized_entry(&generic_zh, "zh-TW"), "通用中文");
}

#[test]
fn endpoint_resolution_prefers_packaged_config_and_respects_disabled_packaged_config() {
    let dir = TempDir::new("endpoint");
    let pubk = TEST_PUBLIC_KEY.to_owned();
    let exe_dir = if cfg!(target_os = "macos") {
        dir.path.join("DangoFBT.app/Contents/MacOS")
    } else {
        dir.path.join("app")
    };
    fs::create_dir_all(&exe_dir).unwrap();

    // Compile-time fallback constants from nsh.json resolve cleanly.
    let compiled = resolve_announcements_endpoint_from(
        Some(&exe_dir),
        TEST_APP_ID,
        super::DEFAULT_UPDATER_URL,
        super::DEFAULT_UPDATER_PUBLIC_KEY,
    )
    .unwrap();
    assert_eq!(
        compiled.feed_url,
        "https://updates.dangovr.dev/dangofbt/announcements/latest.json"
    );
    assert!(!compiled.public_key.is_empty());

    // Without packaged nsh-updater.json, falls back to compile-time updater URL + public key.
    let fallback = resolve_announcements_endpoint_from(
        Some(&exe_dir),
        TEST_APP_ID,
        "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        &pubk,
    )
    .unwrap();
    assert_eq!(
        fallback.feed_url,
        "https://updates.dangovr.dev/dangofbt/announcements/latest.json"
    );
    assert_eq!(fallback.public_key, pubk);

    // Packaged nsh-updater.json with custom origin takes precedence (always strictly inside dir.path).
    let assets_dir =
        super::resources_dir_for_exe_dir(super::TargetOs::current(), &exe_dir).join("assets");
    fs::create_dir_all(&assets_dir).unwrap();
    let packaged_pub = OTHER_PUBLIC_KEY.to_owned();
    fs::write(
        assets_dir.join("nsh-updater.json"),
        serde_json::json!({
            "id": TEST_APP_ID,
            "name": "DangoFBT",
            "version": "26.12.0-nightly.1",
            "build": 3,
            "url": "https://mirror.example.com/app/stable/latest.json",
            "publicKey": packaged_pub,
        })
        .to_string(),
    )
    .unwrap();
    let packaged = resolve_announcements_endpoint_from(
        Some(&exe_dir),
        TEST_APP_ID,
        "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        &pubk,
    )
    .unwrap();
    assert_eq!(
        packaged.feed_url,
        "https://mirror.example.com/app/announcements/latest.json"
    );
    assert_eq!(packaged.public_key, packaged_pub);

    // Packaged nsh-updater.json missing publicKey disables announcements instead of falling back.
    fs::write(
        assets_dir.join("nsh-updater.json"),
        serde_json::json!({
            "id": TEST_APP_ID,
            "name": "DangoFBT",
            "version": "26.12.0-nightly.1",
            "build": 3,
            "url": "https://mirror.example.com/app/stable/latest.json",
        })
        .to_string(),
    )
    .unwrap();
    assert!(
        resolve_announcements_endpoint_from(
            Some(&exe_dir),
            TEST_APP_ID,
            "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            &pubk,
        )
        .is_none()
    );
}

#[test]
fn verifies_signature_and_rejects_tampered_or_invalid_feeds() {
    let secret = TEST_SECRET_KEY;
    let public = TEST_PUBLIC_KEY;
    let other_pub = OTHER_PUBLIC_KEY;
    let body = sample_feed_json();
    let sig = nsh_updater::sign(secret, body.as_bytes()).unwrap();

    // Valid signature passes.
    let parsed =
        verify_and_parse_feed(public, TEST_APP_ID, body.as_bytes(), sig.as_bytes()).unwrap();
    assert_eq!(parsed.items.len(), 4);

    // Tampered body fails.
    let tampered = body.replace("Winter Event", "Tampered Event");
    assert!(
        verify_and_parse_feed(public, TEST_APP_ID, tampered.as_bytes(), sig.as_bytes()).is_err()
    );

    // Wrong public key fails.
    assert!(
        verify_and_parse_feed(other_pub, TEST_APP_ID, body.as_bytes(), sig.as_bytes()).is_err()
    );

    // Duplicate IDs fail even when signed.
    let dup = serde_json::json!({
        "schemaVersion": 1,
        "id": TEST_APP_ID,
        "items": [
            { "id": "dup", "publishedAt": "2026-12-21T00:00:00Z", "title": { "en": "A" }, "body": { "en": "B" } },
            { "id": "dup", "publishedAt": "2026-12-21T01:00:00Z", "title": { "en": "C" }, "body": { "en": "D" } }
        ]
    })
    .to_string();
    let dup_sig = nsh_updater::sign(secret, dup.as_bytes()).unwrap();
    assert!(
        verify_and_parse_feed(public, TEST_APP_ID, dup.as_bytes(), dup_sig.as_bytes()).is_err()
    );
}

#[test]
fn end_to_end_fetch_filter_sort_cache_and_read_persistence() {
    let secret = TEST_SECRET_KEY;
    let public = TEST_PUBLIC_KEY.to_owned();
    let body = sample_feed_json();
    let sig = nsh_updater::sign(secret, body.as_bytes()).unwrap();

    let (origin, handle) = spawn_http_server(vec![
        (
            "/dangofbt/announcements/latest.json".to_owned(),
            200,
            body.into_bytes(),
        ),
        (
            "/dangofbt/announcements/latest.json.sig".to_owned(),
            200,
            sig.into_bytes(),
        ),
    ]);
    let endpoint = AnnouncementsEndpoint {
        feed_url: format!("{origin}/dangofbt/announcements/latest.json"),
        public_key: public.clone(),
    };
    let dir = TempDir::new("e2e");
    let store = Arc::new(AnnouncementsStore::new());

    // Refresh on nightly channel at version 26.12.0-nightly.1:
    // expects pinned-event first, then nightly-only (newer), then old-notice (older);
    // future-version-only is filtered out.
    let snap = refresh_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "zh-Hans",
            channel: "nightly",
        },
    )
    .unwrap();
    handle.join().unwrap();

    assert_eq!(snap["supported"], true);
    assert_eq!(snap["unreadCount"], 3);
    let items = snap["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["id"], "pinned-event");
    assert_eq!(items[0]["title"], "冬季活动");
    assert_eq!(items[0]["category"], "event");
    assert_eq!(items[0]["pinned"], true);
    assert_eq!(items[1]["id"], "nightly-only");
    assert_eq!(items[1]["title"], "每夜构建");
    assert_eq!(items[2]["id"], "old-notice");

    // Cache file written on disk.
    assert!(dir.path.join(CACHE_FILE_NAME).is_file());

    // Mark one item read and verify count + persistence across a fresh store instance.
    let after_one = mark_read_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
        "pinned-event",
    )
    .unwrap();
    assert_eq!(after_one["unreadCount"], 2);
    assert_eq!(after_one["items"][0]["read"], true);
    assert_eq!(after_one["items"][0]["title"], "Winter Event");
    assert!(dir.path.join(STATE_FILE_NAME).is_file());

    // A brand-new store instance loads verified cache & read state from disk without network.
    let reloaded_store = AnnouncementsStore::new();
    let reloaded = snapshot_with_context(
        &reloaded_store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "zh-Hans",
            channel: "stable",
        },
    )
    .unwrap();
    // On stable channel, `nightly-only` is filtered out, leaving pinned-event (read) + old-notice (unread).
    assert_eq!(reloaded["items"].as_array().unwrap().len(), 2);
    assert_eq!(reloaded["unreadCount"], 1);

    // Mark all read on stable marks only visible items (pinned-event + old-notice), leaving nightly-only unread!
    let after_stable_all = mark_all_read_with_context(
        &reloaded_store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "zh-Hans",
            channel: "stable",
        },
    )
    .unwrap();
    assert_eq!(after_stable_all["unreadCount"], 0);

    let switched_to_nightly = snapshot_with_context(
        &reloaded_store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "zh-Hans",
            channel: "nightly",
        },
    )
    .unwrap();
    assert_eq!(switched_to_nightly["unreadCount"], 1);
    assert_eq!(switched_to_nightly["items"][1]["id"], "nightly-only");
    assert_eq!(switched_to_nightly["items"][1]["read"], false);
}

#[test]
fn http_404_returns_empty_feed_and_tampered_refresh_preserves_verified_cache() {
    let secret = TEST_SECRET_KEY;
    let public = TEST_PUBLIC_KEY.to_owned();
    let dir = TempDir::new("404-and-tamper");
    let store = Arc::new(AnnouncementsStore::new());

    // 1. 404 yields clean empty feed without error.
    let (origin_404, handle_404) = spawn_http_server(vec![(
        "/dangofbt/announcements/latest.json".to_owned(),
        404,
        b"missing".to_vec(),
    )]);
    let ep_404 = AnnouncementsEndpoint {
        feed_url: format!("{origin_404}/dangofbt/announcements/latest.json"),
        public_key: public.clone(),
    };
    let empty_snap = refresh_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_404),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap();
    handle_404.join().unwrap();
    assert_eq!(empty_snap["items"].as_array().unwrap().len(), 0);
    assert_eq!(empty_snap["unreadCount"], 0);

    // 2. Populate valid signed cache.
    let body = sample_feed_json();
    let sig = nsh_updater::sign(secret, body.as_bytes()).unwrap();
    let (origin_ok, handle_ok) = spawn_http_server(vec![
        (
            "/dangofbt/announcements/latest.json".to_owned(),
            200,
            body.clone().into_bytes(),
        ),
        (
            "/dangofbt/announcements/latest.json.sig".to_owned(),
            200,
            sig.clone().into_bytes(),
        ),
    ]);
    let ep_ok = AnnouncementsEndpoint {
        feed_url: format!("{origin_ok}/dangofbt/announcements/latest.json"),
        public_key: public.clone(),
    };
    let ok_snap = refresh_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_ok),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap();
    handle_ok.join().unwrap();
    assert_eq!(ok_snap["items"].as_array().unwrap().len(), 3);

    // 3. Tampered refresh fails AND keeps previous verified cache intact!
    let (origin_bad, handle_bad) = spawn_http_server(vec![
        (
            "/dangofbt/announcements/latest.json".to_owned(),
            200,
            body.replace("Old Notice", "Injected").into_bytes(),
        ),
        (
            "/dangofbt/announcements/latest.json.sig".to_owned(),
            200,
            sig.into_bytes(),
        ),
    ]);
    let ep_bad = AnnouncementsEndpoint {
        feed_url: format!("{origin_bad}/dangofbt/announcements/latest.json"),
        public_key: public.clone(),
    };
    let err = refresh_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_bad),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap_err();
    handle_bad.join().unwrap();
    assert!(err.contains("signature verification failed"));

    let still_cached = snapshot_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_ok),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap();
    assert_eq!(still_cached["items"].as_array().unwrap().len(), 3);
    assert_eq!(still_cached["items"][2]["title"], "Old Notice");

    // 4. Unsigned HTTP 404 after a verified feed exists MUST fail and preserve verified cache!
    let (origin_404_after, handle_404_after) = spawn_http_server(vec![(
        "/dangofbt/announcements/latest.json".to_owned(),
        404,
        b"missing".to_vec(),
    )]);
    let ep_404_after = AnnouncementsEndpoint {
        feed_url: format!("{origin_404_after}/dangofbt/announcements/latest.json"),
        public_key: public.clone(),
    };
    let err_404 = refresh_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_404_after),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap_err();
    handle_404_after.join().unwrap();
    assert!(err_404.contains("HTTP 404"));

    let preserved = snapshot_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&ep_ok),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap();
    assert_eq!(preserved["items"].as_array().unwrap().len(), 3);
    assert_eq!(preserved["items"][2]["title"], "Old Notice");
}

#[test]
fn tampered_disk_cache_is_discarded_and_read_ids_are_bounded() {
    let (secret, public) = (TEST_SECRET_KEY, TEST_PUBLIC_KEY.to_owned());
    let dir = TempDir::new("tampered-disk");
    let endpoint = AnnouncementsEndpoint {
        feed_url: "https://updates.dangovr.dev/dangofbt/announcements/latest.json".to_owned(),
        public_key: public.clone(),
    };

    // Write a tampered disk cache (signature valid for original, body modified on disk).
    let body = sample_feed_json();
    let sig = nsh_updater::sign(secret, body.as_bytes()).unwrap();
    let tampered_disk = serde_json::json!({
        "schemaVersion": 1,
        "fetchedAtMs": 12345,
        "feedJson": body.replace("Winter Event", "Disk Tampered"),
        "signature": sig,
    });
    fs::write(
        dir.path.join(CACHE_FILE_NAME),
        serde_json::to_vec(&tampered_disk).unwrap(),
    )
    .unwrap();

    let store = AnnouncementsStore::new();
    let snap = snapshot_with_context(
        &store,
        &QueryContext {
            config_dir: &dir.path,
            endpoint: Some(&endpoint),
            expected_app_id: TEST_APP_ID,
            running_version: "26.12.0-nightly.1",
            locale: "en",
            channel: "nightly",
        },
    )
    .unwrap();
    assert_eq!(snap["items"].as_array().unwrap().len(), 0);
    assert_eq!(snap["fetchedAtMs"], 0);

    // Invalid announcement IDs are rejected by mark_read.
    assert!(
        mark_read_with_context(
            &store,
            &QueryContext {
                config_dir: &dir.path,
                endpoint: Some(&endpoint),
                expected_app_id: TEST_APP_ID,
                running_version: "26.12.0-nightly.1",
                locale: "en",
                channel: "nightly",
            },
            "../evil",
        )
        .is_err()
    );

    // Read IDs cap keeps the newest MAX_READ_IDS entries.
    let mut ids = Vec::new();
    for i in 0..520 {
        super::record_read_id(&mut ids, &format!("item-{i}"));
    }
    assert_eq!(ids.len(), super::MAX_READ_IDS);
    assert_eq!(ids.first().map(String::as_str), Some("item-20"));
    assert_eq!(ids.last().map(String::as_str), Some("item-519"));

    // Failed disk persistence for read state must NOT mutate in-memory read_ids.
    let blocked_dir = TempDir::new("blocked-read-state");
    let blocking_file = blocked_dir.path.join("not-a-dir");
    fs::write(&blocking_file, b"file").unwrap();
    let fail_store = AnnouncementsStore::new();
    assert!(
        mark_read_with_context(
            &fail_store,
            &QueryContext {
                config_dir: &blocking_file,
                endpoint: Some(&endpoint),
                expected_app_id: TEST_APP_ID,
                running_version: "26.12.0-nightly.1",
                locale: "en",
                channel: "nightly",
            },
            "pinned-event",
        )
        .is_err()
    );
    assert!(fail_store.inner.lock().unwrap().read_ids.is_empty());

    // Unreadable or corrupt read-state file must NOT be silently overwritten on mark_read.
    let corrupt_dir = TempDir::new("corrupt-read-state");
    let state_path = corrupt_dir.path.join(super::STATE_FILE_NAME);
    fs::write(&state_path, b"{not-valid-json").unwrap();
    let corrupt_store = AnnouncementsStore::new();
    assert!(
        snapshot_with_context(
            &corrupt_store,
            &QueryContext {
                config_dir: &corrupt_dir.path,
                endpoint: Some(&endpoint),
                expected_app_id: TEST_APP_ID,
                running_version: "26.12.0-nightly.1",
                locale: "en",
                channel: "nightly",
            },
        )
        .is_ok()
    );
    assert!(
        mark_read_with_context(
            &corrupt_store,
            &QueryContext {
                config_dir: &corrupt_dir.path,
                endpoint: Some(&endpoint),
                expected_app_id: TEST_APP_ID,
                running_version: "26.12.0-nightly.1",
                locale: "en",
                channel: "nightly",
            },
            "pinned-event",
        )
        .is_err()
    );
    assert_eq!(fs::read(&state_path).unwrap(), b"{not-valid-json");

    // Missing `items`, empty `minVersion`, and fractional timestamps ordering.
    let missing_items_json = r#"{"schemaVersion":1,"id":"dev.dangovr.dangofbt"}"#;
    let missing_items_sig = nsh_updater::sign(secret, missing_items_json.as_bytes()).unwrap();
    assert!(
        super::verify_and_parse_feed(
            &public,
            TEST_APP_ID,
            missing_items_json.as_bytes(),
            missing_items_sig.as_bytes()
        )
        .is_err()
    );

    let empty_min_json = serde_json::json!({
        "schemaVersion": 1,
        "id": TEST_APP_ID,
        "items": [{
            "id": "empty-min",
            "category": "notice",
            "publishedAt": "2026-12-21T08:00:00Z",
            "minVersion": "",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }]
    })
    .to_string();
    let empty_min_sig = nsh_updater::sign(secret, empty_min_json.as_bytes()).unwrap();
    assert!(
        super::verify_and_parse_feed(
            &public,
            TEST_APP_ID,
            empty_min_json.as_bytes(),
            empty_min_sig.as_bytes()
        )
        .is_err()
    );

    let frac_json = serde_json::json!({
        "schemaVersion": 1,
        "id": TEST_APP_ID,
        "items": [
            {
                "id": "older-frac",
                "category": "notice",
                "publishedAt": "2026-12-21T08:00:00.100Z",
                "title": { "en": "Older" },
                "body": { "en": "Body" }
            },
            {
                "id": "newer-frac",
                "category": "notice",
                "publishedAt": "2026-12-21T08:00:00.900Z",
                "title": { "en": "Newer" },
                "body": { "en": "Body" }
            }
        ]
    })
    .to_string();
    let frac_sig = nsh_updater::sign(secret, frac_json.as_bytes()).unwrap();
    let frac_feed = super::verify_and_parse_feed(
        &public,
        TEST_APP_ID,
        frac_json.as_bytes(),
        frac_sig.as_bytes(),
    )
    .unwrap();
    let ordered = super::visible_items_sorted(&frac_feed, "stable", None);
    assert_eq!(ordered[0].id, "newer-frac");
    assert_eq!(ordered[1].id, "older-frac");
}
