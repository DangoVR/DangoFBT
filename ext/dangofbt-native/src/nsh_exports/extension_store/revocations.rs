//! Signed extension revocation list (CRL) synchronization for desktop builds.
//!
//! Fetches `<origin>/extensions/revocations.json` derived from the packaged
//! `nsh-updater.json` feed URL, verifies the root-signed [`nsh_package::Revocations`]
//! envelope against `extensions.roots`, and persists it into NSH's shared
//! `updates/trust/nsh-trust.json` store when no extension trial is active.

use std::fs;
use std::io::Read as _;
use std::path::Path;
use std::time::Duration;

use nsh_core::JsonValue;
use nsh_core::runtime::UpdaterHost;
use nsh_package::{PublicKey, Revocations, TrustStore};
use serde_json::json;

use super::super::app_updater::windows_setup::{
    build_http_agent, http_get_with_safe_redirects, is_loopback_http_url, redact_url,
    validate_update_url,
};
use super::desktop::{
    EXTENSIONS, MAX_PACKAGE_BYTES, PACKAGE_FILES, check_package_size, ids_in, lock_store,
    trial_files,
};

/// NSH trust store subdirectory under `updates/`, matching `nsh_engine::updates::TRUST`.
pub(super) const TRUST: &str = "trust";

/// Maximum accepted size of a fetched `revocations.json` document.
const MAX_REVOCATIONS_BYTES: u64 = 256 * 1024;
const DEFAULT_FETCH_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
struct RevocationsTarget {
    url: String,
    roots: Vec<PublicKey>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SyncOutcome {
    Skipped,
    NotFound,
    DeferredTrial,
    Updated {
        sequence: u64,
        revoked_installed_ids: Vec<String>,
    },
    UpToDate {
        sequence: u64,
        revoked_installed_ids: Vec<String>,
    },
}

impl SyncOutcome {
    fn to_json(&self) -> JsonValue {
        match self {
            Self::Skipped => json!({
                "status": "skipped",
                "revokedInstalledIds": [],
            }),
            Self::NotFound => json!({
                "status": "not_found",
                "revokedInstalledIds": [],
            }),
            Self::DeferredTrial => json!({
                "status": "deferred_trial",
                "revokedInstalledIds": [],
            }),
            Self::Updated {
                sequence,
                revoked_installed_ids,
            } => json!({
                "status": "updated",
                "sequence": sequence,
                "revokedInstalledIds": revoked_installed_ids,
            }),
            Self::UpToDate {
                sequence,
                revoked_installed_ids,
            } => json!({
                "status": "up_to_date",
                "sequence": sequence,
                "revokedInstalledIds": revoked_installed_ids,
            }),
        }
    }
}

/// Derives `<scheme>://<authority><base>/extensions/revocations.json` from a
/// channel manifest URL ending in `/<channel>/latest.json`.
fn derive_revocations_url(updater_url: &str) -> Option<String> {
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
        "{scheme}://{authority}{base_path}/extensions/revocations.json"
    ))
}

fn resolve_revocations_target(
    updater: Option<&dyn UpdaterHost>,
    expected_app_id: &str,
) -> Result<Option<RevocationsTarget>, String> {
    let Some(host) = updater else {
        return Ok(None);
    };
    let Some(config_bytes) = host.config() else {
        return Ok(None);
    };
    let config = nsh_updater::Config::parse(&config_bytes).map_err(|err| err.to_string())?;
    if config.id != expected_app_id {
        return Err(format!(
            "updater config app id {:?} does not match {:?}",
            config.id, expected_app_id
        ));
    }
    let raw_roots = config.extension_roots();
    if raw_roots.is_empty() {
        return Ok(None);
    }
    // Only derive a CRL URL from an explicit custom feed URL (`config.url`), never from
    // `config.github` (GitHub Releases has no `/extensions/revocations.json` sibling path).
    let Some(updater_url) = config.url.as_deref() else {
        return Ok(None);
    };
    let Some(url) = derive_revocations_url(updater_url) else {
        return Ok(None);
    };
    let allow_loopback = is_loopback_http_url(&url);
    validate_update_url(&url, allow_loopback)?;

    let mut roots = Vec::with_capacity(raw_roots.len());
    for root in raw_roots {
        let key = PublicKey::from_base64(root)
            .map_err(|err| format!("invalid extension root key: {err}"))?;
        roots.push(key);
    }
    Ok(Some(RevocationsTarget { url, roots }))
}

fn fetch_revocations(url: &str, timeout: Duration) -> Result<Option<Revocations>, String> {
    let allow_loopback = is_loopback_http_url(url);
    validate_update_url(url, allow_loopback)?;
    let per_read = timeout.min(Duration::from_secs(10));
    let agent = build_http_agent(Some(timeout), per_read, false);
    let mut response = http_get_with_safe_redirects(&agent, url, None, false, allow_loopback)?;
    let status = response.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    if status != 200 {
        return Err(format!("HTTP {status} fetching {}", redact_url(url)));
    }
    let mut body = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_REVOCATIONS_BYTES.saturating_add(1))
        .read_to_end(&mut body)
        .map_err(|err| format!("failed reading revocations from {}: {err}", redact_url(url)))?;
    if body.len() as u64 > MAX_REVOCATIONS_BYTES {
        return Err(format!(
            "revocations list from {} exceeds the {} KiB limit",
            redact_url(url),
            MAX_REVOCATIONS_BYTES / 1024
        ));
    }
    let text = String::from_utf8(body)
        .map_err(|err| format!("revocations list is not valid UTF-8: {err}"))?;
    let list = Revocations::from_json(&text).map_err(|err| err.to_string())?;
    Ok(Some(list))
}

/// Whether any extension under `updates/extensions/` still has a live trial file.
///
/// While an extension trial is active, `nsh-engine` may concurrently read-modify-write
/// `updates/trust/nsh-trust.json` under its private `TRUST_LOCK` upon marking the trial
/// healthy; deferring CRL writes until trials settle avoids clobbering either update.
fn has_active_trials(updates: &Path) -> Result<bool, String> {
    let extensions_dir = updates.join(EXTENSIONS);
    let entries = match fs::read_dir(&extensions_dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(err) => {
            return Err(format!(
                "failed to read {}: {err}",
                extensions_dir.display()
            ));
        }
    };
    for entry in entries {
        let entry =
            entry.map_err(|err| format!("failed to read {}: {err}", extensions_dir.display()))?;
        let path = entry.path();
        if path.is_dir() && trial_files(&path).next().is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Checks active installed extension packages (`current.nshpkg` / `next.nshpkg`)
/// against `trust` and returns sorted IDs whose package or release key is revoked.
fn find_revoked_installed_ids(updates: &Path, trust: &TrustStore) -> Result<Vec<String>, String> {
    let extensions_dir = updates.join(EXTENSIONS);
    let mut revoked = Vec::new();
    for id in ids_in(&extensions_dir)? {
        let dir = extensions_dir.join(&id);
        let mut is_revoked = false;
        for name in PACKAGE_FILES {
            let file = dir.join(name);
            let Ok(meta) = fs::metadata(&file) else {
                continue;
            };
            if !meta.is_file() || check_package_size(meta.len(), name).is_err() {
                continue;
            }
            let Ok(bytes) = fs::read(&file) else {
                continue;
            };
            if bytes.len() as u64 > MAX_PACKAGE_BYTES {
                continue;
            }
            if matches!(
                trust.verify(&bytes, ""),
                Err(nsh_package::Error::Revoked(_))
            ) {
                is_revoked = true;
                break;
            }
        }
        if is_revoked {
            revoked.push(id);
        }
    }
    Ok(revoked)
}

fn apply_revocations_locked(
    updates: &Path,
    roots: &[PublicKey],
    list: Revocations,
) -> Result<SyncOutcome, String> {
    if has_active_trials(updates)? {
        return Ok(SyncOutcome::DeferredTrial);
    }
    let mut trust = TrustStore::open(updates.join(TRUST)).map_err(|err| err.to_string())?;
    for root in roots {
        trust.add_root(*root);
    }
    match trust.update_revocations(list) {
        Ok(sequence) => {
            let revoked_installed_ids = find_revoked_installed_ids(updates, &trust)?;
            Ok(SyncOutcome::Updated {
                sequence,
                revoked_installed_ids,
            })
        }
        Err(nsh_package::Error::StaleRevocations { have, .. }) => {
            let revoked_installed_ids = find_revoked_installed_ids(updates, &trust)?;
            Ok(SyncOutcome::UpToDate {
                sequence: have,
                revoked_installed_ids,
            })
        }
        Err(err) => Err(err.to_string()),
    }
}

fn sync_revocations_with(
    updater: Option<&dyn UpdaterHost>,
    expected_app_id: &str,
    updates: &Path,
    timeout: Duration,
) -> Result<SyncOutcome, String> {
    let Some(target) = resolve_revocations_target(updater, expected_app_id)? else {
        return Ok(SyncOutcome::Skipped);
    };
    // Perform network I/O outside `STORE_LOCK` so store operations never block on HTTP.
    let Some(list) = fetch_revocations(&target.url, timeout)? else {
        return Ok(SyncOutcome::NotFound);
    };
    let _guard = lock_store();
    apply_revocations_locked(updates, &target.roots, list)
}

pub(super) fn sync_extension_revocations_blocking(
    updater: Option<&dyn UpdaterHost>,
    expected_app_id: &str,
    updates: &Path,
) -> Result<JsonValue, String> {
    let outcome = sync_revocations_with(updater, expected_app_id, updates, DEFAULT_FETCH_TIMEOUT)?;
    Ok(outcome.to_json())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use nsh_core::runtime::{PackageVersion, UpdaterHost, UpdaterSink};
    use nsh_engine::Policy;
    use nsh_package::{
        Contents, Extension, HostProfile, SecretKey, build, certify, identity, revoke,
    };
    use serde_json::json;

    use super::{
        MAX_REVOCATIONS_BYTES, SyncOutcome, TRUST, apply_revocations_locked,
        derive_revocations_url, resolve_revocations_target, sync_revocations_with,
    };
    use crate::APP_ID;
    use crate::nsh_exports::extension_store::desktop::{
        CURRENT, EXTENSIONS, TRYING, updates_dir_for,
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "dangofbt-ext-revocations-{}-{label}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct MockUpdaterHost {
        config: Option<Vec<u8>>,
    }

    impl UpdaterHost for MockUpdaterHost {
        fn config(&self) -> Option<Vec<u8>> {
            self.config.clone()
        }

        fn get(&self, _url: &str, _from: u64, _sink: UpdaterSink<'_>) -> Result<(), String> {
            Err("nothing is downloaded in a test".into())
        }

        fn verify_extension(
            &self,
            _file: &Path,
            _dir: &Path,
            _id: &str,
            _roots: &[String],
            _newer_than: u64,
        ) -> Result<PackageVersion, String> {
            Err("verify_extension unused in revocations mock".into())
        }
    }

    fn build_extension(
        id: &str,
        build_number: u64,
        release: &SecretKey,
        cert: &nsh_package::Certificate,
    ) -> Vec<u8> {
        let contents = Contents::new(
            nsh_package::App {
                id: id.into(),
                name: "Test Ext".into(),
                version: format!("0.1.{build_number}"),
                build: build_number,
            },
            format!("export default () => {build_number};"),
        )
        .extension(Extension::new(APP_ID, nsh_package::ApiVersion::new(1, 1)));
        build(&contents, release, cert).unwrap()
    }

    fn spawn_one_shot_http(
        status_line: &str,
        body: Vec<u8>,
    ) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let status = status_line.to_owned();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req_buf = [0u8; 2048];
            let n = stream.read(&mut req_buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&req_buf[..n]).into_owned();
            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
            req
        });
        (format!("http://{addr}/dangofbt/stable/latest.json"), handle)
    }

    #[test]
    fn derive_revocations_url_handles_channels_and_rejects_invalid_shapes() {
        assert_eq!(
            derive_revocations_url("https://updates.dangovr.dev/dangofbt/stable/latest.json"),
            Some("https://updates.dangovr.dev/dangofbt/extensions/revocations.json".into())
        );
        assert_eq!(
            derive_revocations_url("https://updates.dangovr.dev/dangofbt/beta/latest.json?x=1#y"),
            Some("https://updates.dangovr.dev/dangofbt/extensions/revocations.json".into())
        );
        assert_eq!(
            derive_revocations_url("http://127.0.0.1:8080/nightly/latest.json"),
            Some("http://127.0.0.1:8080/extensions/revocations.json".into())
        );
        assert_eq!(
            derive_revocations_url("https://updates.dangovr.dev/latest.json"),
            None
        );
        assert_eq!(
            derive_revocations_url("https://updates.dangovr.dev/dangofbt/stable/other.json"),
            None
        );
    }

    #[test]
    fn resolve_revocations_target_skips_unconfigured_and_github_only_configs() {
        assert_eq!(resolve_revocations_target(None, APP_ID).unwrap(), None);

        let root = SecretKey::generate().unwrap();
        let github_only = MockUpdaterHost {
            config: Some(
                json!({
                    "id": APP_ID,
                    "version": "1.0.0",
                    "github": "DangoVR/DangoFBT",
                    "extensions": { "api": "1.1", "roots": [root.public().to_base64()] }
                })
                .to_string()
                .into_bytes(),
            ),
        };
        assert_eq!(
            resolve_revocations_target(Some(&github_only), APP_ID).unwrap(),
            None
        );

        let updater_pub = SecretKey::generate().unwrap().public().to_base64();
        let no_roots = MockUpdaterHost {
            config: Some(
                json!({
                    "id": APP_ID,
                    "version": "1.0.0",
                    "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
                    "publicKey": updater_pub,
                })
                .to_string()
                .into_bytes(),
            ),
        };
        assert_eq!(
            resolve_revocations_target(Some(&no_roots), APP_ID).unwrap(),
            None
        );

        let plain_remote_http = MockUpdaterHost {
            config: Some(
                json!({
                    "id": APP_ID,
                    "version": "1.0.0",
                    "url": "http://updates.example.com/dangofbt/stable/latest.json",
                    "publicKey": updater_pub,
                    "source": "runtime",
                    "allowHttp": true,
                    "extensions": { "api": "1.1", "roots": [root.public().to_base64()] }
                })
                .to_string()
                .into_bytes(),
            ),
        };
        assert!(resolve_revocations_target(Some(&plain_remote_http), APP_ID).is_err());
    }

    #[test]
    fn revoking_key_and_package_blocks_install_and_strips_installed_extension_on_launch() {
        let temp = TempDir::new("revoke-e2e");
        let data = temp.0.join("data");
        let updates = updates_dir_for(&data, APP_ID);
        let root = SecretKey::generate().unwrap();
        let author_a = SecretKey::generate().unwrap();
        let author_b = SecretKey::generate().unwrap();
        let cert_a = certify(
            &root,
            &author_a.public(),
            &["dev.authora.*".into()],
            0,
            u64::MAX,
        );
        let cert_b = certify(
            &root,
            &author_b.public(),
            &["dev.authorb.*".into()],
            0,
            u64::MAX,
        );

        let ext_a_id = "dev.authora.tool";
        let ext_b1_id = "dev.authorb.bad";
        let ext_b2_id = "dev.authorb.good";
        let pkg_a = build_extension(ext_a_id, 1, &author_a, &cert_a);
        let pkg_b1 = build_extension(ext_b1_id, 1, &author_b, &cert_b);
        let pkg_b2 = build_extension(ext_b2_id, 1, &author_b, &cert_b);
        let pkg_b1_identity = identity(&pkg_b1).unwrap();

        for (id, bytes) in [
            (ext_a_id, &pkg_a),
            (ext_b1_id, &pkg_b1),
            (ext_b2_id, &pkg_b2),
        ] {
            let dir = updates.join(EXTENSIONS).join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(CURRENT), bytes).unwrap();
        }

        // Sequence 1 revokes author A's release key and specifically pkg_b1 (not author B's key).
        let list_v1 = revoke(
            &root,
            1,
            &[author_a.public().id()],
            std::slice::from_ref(&pkg_b1_identity),
        );
        let applied =
            apply_revocations_locked(&updates, &[root.public()], list_v1.clone()).unwrap();
        assert_eq!(
            applied,
            SyncOutcome::Updated {
                sequence: 1,
                revoked_installed_ids: vec![ext_a_id.to_owned(), ext_b1_id.to_owned()],
            }
        );

        // Re-applying same sequence reports UpToDate and does not fail.
        let repeat = apply_revocations_locked(&updates, &[root.public()], list_v1).unwrap();
        assert_eq!(
            repeat,
            SyncOutcome::UpToDate {
                sequence: 1,
                revoked_installed_ids: vec![ext_a_id.to_owned(), ext_b1_id.to_owned()],
            }
        );

        // Untrusted root CRL is rejected without mutating the trust store.
        let stranger = SecretKey::generate().unwrap();
        let bogus = revoke(&stranger, 99, &[], &[]);
        assert!(apply_revocations_locked(&updates, &[root.public()], bogus).is_err());

        // New package signed by revoked author A is rejected by NSH's verifier.
        let updater_pub = SecretKey::generate().unwrap().public().to_base64();
        let config_bytes = json!({
            "id": APP_ID,
            "version": "1.0.0",
            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            "publicKey": updater_pub,
            "extensions": { "api": "1.1", "roots": [root.public().to_base64()] }
        })
        .to_string()
        .into_bytes();
        let pkg_a_v2 = build_extension(ext_a_id, 2, &author_a, &cert_a);
        let staged = temp.0.join("author-a-v2.nshpkg");
        fs::write(&staged, &pkg_a_v2).unwrap();
        let verify_err = nsh_engine::updates::verify_extension_download(
            &staged,
            &updates,
            ext_a_id,
            &config_bytes,
            &Policy::default(),
            &[root.public().to_base64()],
            0,
            &HostProfile::new(nsh_package::RUNTIME_VERSION),
        )
        .unwrap_err();
        assert!(
            verify_err.contains("revoked"),
            "expected revoked error, got: {verify_err}"
        );

        // On next launch, nsh-engine refuses & deletes ext_a and ext_b1, keeping ext_b2 running.
        let resources = temp.0.join("resources");
        fs::create_dir_all(resources.join("assets")).unwrap();
        fs::write(resources.join("assets/nsh-updater.json"), &config_bytes).unwrap();
        let shipped = nsh_engine::Bundle::source("1".into()).with_app_id(Some(APP_ID));
        let launch = nsh_engine::updates::launch(
            shipped,
            &resources,
            Some(&data),
            &HostProfile::new(nsh_package::RUNTIME_VERSION),
        );
        let launched_ids: Vec<&str> = launch
            .extensions()
            .iter()
            .map(|ext| ext.id.as_str())
            .collect();
        assert_eq!(launched_ids, vec![ext_b2_id]);
        assert!(
            !updates
                .join(EXTENSIONS)
                .join(ext_a_id)
                .join(CURRENT)
                .exists()
        );
        assert!(
            !updates
                .join(EXTENSIONS)
                .join(ext_b1_id)
                .join(CURRENT)
                .exists()
        );
        assert!(
            updates
                .join(EXTENSIONS)
                .join(ext_b2_id)
                .join(CURRENT)
                .exists()
        );
    }

    #[test]
    fn active_trial_defers_revocations_write_without_touching_trust_store() {
        let temp = TempDir::new("deferred-trial");
        let updates = temp.0.join("updates");
        let root = SecretKey::generate().unwrap();
        let trial_dir = updates.join(EXTENSIONS).join("dev.pixelteam.demo");
        fs::create_dir_all(&trial_dir).unwrap();
        fs::write(trial_dir.join(TRYING), b"trial-bytes").unwrap();

        let list = revoke(&root, 1, &["d4e6b0c646add230".into()], &[]);
        let outcome = apply_revocations_locked(&updates, &[root.public()], list).unwrap();
        assert_eq!(outcome, SyncOutcome::DeferredTrial);
        assert!(!updates.join(TRUST).exists());
    }

    #[test]
    fn loopback_http_sync_handles_200_404_and_oversized_payloads() {
        let temp = TempDir::new("http-sync");
        let updates = temp.0.join("updates");
        let root = SecretKey::generate().unwrap();
        let author = SecretKey::generate().unwrap();
        let cert = certify(
            &root,
            &author.public(),
            &["dev.pixelteam.*".into()],
            0,
            u64::MAX,
        );
        let ext_id = "dev.pixelteam.tools";
        let pkg = build_extension(ext_id, 1, &author, &cert);
        let ext_dir = updates.join(EXTENSIONS).join(ext_id);
        fs::create_dir_all(&ext_dir).unwrap();
        fs::write(ext_dir.join(CURRENT), &pkg).unwrap();

        let updater_pub = SecretKey::generate().unwrap().public().to_base64();
        let make_host = |url: String| MockUpdaterHost {
            config: Some(
                json!({
                    "id": APP_ID,
                    "version": "1.0.0",
                    "url": url,
                    "publicKey": updater_pub,
                    "source": "runtime",
                    "allowHttp": true,
                    "extensions": { "api": "1.1", "roots": [root.public().to_base64()] }
                })
                .to_string()
                .into_bytes(),
            ),
        };

        // 1. 404 Not Found is treated as a clean no-op.
        let (url_404, server_404) = spawn_one_shot_http("404 Not Found", b"not found".to_vec());
        let host_404 = make_host(url_404);
        let outcome_404 =
            sync_revocations_with(Some(&host_404), APP_ID, &updates, Duration::from_secs(5))
                .unwrap();
        assert_eq!(outcome_404, SyncOutcome::NotFound);
        let req_404 = server_404.join().unwrap();
        assert!(
            req_404.starts_with("GET /dangofbt/extensions/revocations.json "),
            "unexpected request: {req_404}"
        );

        // 2. 200 OK with root-signed CRL updates TrustStore and reports revoked installed ID.
        let list = revoke(&root, 2, &[author.public().id()], &[]);
        let (url_200, server_200) = spawn_one_shot_http("200 OK", list.to_json().into_bytes());
        let host_200 = make_host(url_200);
        let outcome_200 =
            sync_revocations_with(Some(&host_200), APP_ID, &updates, Duration::from_secs(5))
                .unwrap();
        assert_eq!(
            outcome_200,
            SyncOutcome::Updated {
                sequence: 2,
                revoked_installed_ids: vec![ext_id.to_owned()],
            }
        );
        let _ = server_200.join().unwrap();
        assert!(updates.join(TRUST).join("nsh-trust.json").is_file());

        // 3. Oversized payload (> MAX_REVOCATIONS_BYTES) is rejected.
        let (url_big, server_big) =
            spawn_one_shot_http("200 OK", vec![b' '; (MAX_REVOCATIONS_BYTES + 64) as usize]);
        let host_big = make_host(url_big);
        let big_err =
            sync_revocations_with(Some(&host_big), APP_ID, &updates, Duration::from_secs(5))
                .unwrap_err();
        assert!(big_err.contains("limit"), "unexpected err: {big_err}");
        let _ = server_big.join().unwrap();
    }
}
