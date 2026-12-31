use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::json;
use tar::{Builder as TarBuilder, Header as TarHeader};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use dangofbt_release::{
    ApplyDeltaOptions, BuildDeltaOptions, BuildExtensionManifestOptions, BuildManifestOptions,
    CalVer, Channel, CheckInputsOptions, CheckPromotionOptions, ComputeAbiFingerprintOptions,
    DEFAULT_MAX_DELTA_PERCENT, DeltaKind, DeltaOutcome, Error, InspectArchiveOptions, Platform,
    ReleaseTrack, StandaloneInventory, VerifyExtensionFeedOptions, VerifyFeedOptions, apply_delta,
    build_archive_delta, build_delta, build_extension_manifest, build_manifest,
    build_package_delta, check_inputs, check_promotion, cli, compute_abi_fingerprint,
    derive_public_key, inspect_archive, validate_build_number, validate_updater_config,
    verify_extension_feed, verify_feed,
};

static COUNTER: AtomicU64 = AtomicU64::new(1);
const SOURCE_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const RELEASE_PAGE: &str = "https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.0";

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "dangofbt-release-test-{prefix}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn test_keypair(seed_byte: u8) -> (String, String) {
    let secret = B64.encode([seed_byte; 32]);
    let public = derive_public_key(&secret).expect("derive test public key");
    (secret, public)
}

fn write_file(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write test file");
}

fn make_updater_json(
    id: &str,
    version: &str,
    build: u64,
    public_key: &str,
    include_extensions: bool,
    include_packages: bool,
) -> Vec<u8> {
    let pkg_roots = if include_packages {
        vec![public_key]
    } else {
        vec![]
    };
    make_updater_json_with_package_roots(
        id,
        version,
        build,
        public_key,
        include_extensions,
        &pkg_roots,
    )
}

fn make_updater_json_with_package_roots(
    id: &str,
    version: &str,
    build: u64,
    public_key: &str,
    include_extensions: bool,
    package_roots: &[&str],
) -> Vec<u8> {
    let mut obj = serde_json::Map::new();
    obj.insert("id".into(), json!(id));
    obj.insert("name".into(), json!("DangoFBT"));
    obj.insert("version".into(), json!(version));
    obj.insert("build".into(), json!(build));
    obj.insert(
        "url".into(),
        json!("https://updates.dangovr.dev/dangofbt/stable/latest.json"),
    );
    obj.insert(
        "channels".into(),
        json!({ "beta": "https://updates.dangovr.dev/dangofbt/beta/latest.json" }),
    );
    obj.insert("publicKey".into(), json!(public_key));
    if include_extensions {
        obj.insert(
            "extensions".into(),
            json!({ "api": "1.1", "roots": [public_key] }),
        );
    }
    if !package_roots.is_empty() {
        obj.insert(
            "packages".into(),
            json!({ "roots": package_roots, "source": "runtime" }),
        );
    }
    serde_json::to_vec_pretty(&serde_json::Value::Object(obj)).expect("serialize updater json")
}

/// Builds a complete set of relative file contents and unix modes for either
/// Windows or Linux packages.
fn base_package_files(
    platform: Platform,
    id: &str,
    version: &str,
    build: u64,
    public_key: Option<&str>,
    include_inventory: bool,
) -> BTreeMap<String, (Vec<u8>, u32)> {
    let mut files = BTreeMap::<String, (Vec<u8>, u32)>::new();
    let app_json = serde_json::to_vec_pretty(&json!({
        "name": "DangoFBT",
        "id": id,
        "version": version,
        "build": build,
    }))
    .expect("app.json");

    match platform {
        Platform::WindowsX86_64 => {
            files.insert("DangoFBT.exe".into(), (b"MZ-stub".to_vec(), 0o755));
            files.insert("dangofbt_native.dll".into(), (b"DLL-stub".to_vec(), 0o644));
            files.insert(
                "drivers/dangofbt/bin/win64/driver_dangofbt.dll".into(),
                (b"DRV-win".to_vec(), 0o644),
            );
        }
        Platform::LinuxX86_64 => {
            files.insert("DangoFBT".into(), (b"ELF-stub".to_vec(), 0o755));
            files.insert("steamvr-driver.sh".into(), (b"#!/bin/sh\n".to_vec(), 0o755));
            files.insert(
                "drivers/dangofbt/bin/linux64/driver_dangofbt.so".into(),
                (b"DRV-linux".to_vec(), 0o755),
            );
        }
        Platform::MacosAarch64 | Platform::MacosX86_64 => {
            files.insert("Contents/MacOS/DangoFBT".into(), (b"MACHO".to_vec(), 0o755));
            files.insert(
                "Contents/Info.plist".into(),
                (b"<plist></plist>".to_vec(), 0o644),
            );
            files.insert(
                "Contents/Resources/nsh/bundle.nshc".into(),
                (b"NSHC".to_vec(), 0o644),
            );
            files.insert("Contents/Resources/nsh/app.json".into(), (app_json, 0o644));
            if let Some(pk) = public_key {
                files.insert(
                    "Contents/Resources/nsh/assets/nsh-updater.json".into(),
                    (
                        make_updater_json(id, version, build, pk, false, false),
                        0o644,
                    ),
                );
            }
            return files;
        }
    }

    files.insert("nsh/bundle.nshc".into(), (b"NSHC-bundle".to_vec(), 0o644));
    files.insert("nsh/app.json".into(), (app_json, 0o644));

    if let Some(pk) = public_key {
        files.insert(
            "nsh/assets/nsh-updater.json".into(),
            (
                make_updater_json(id, version, build, pk, false, false),
                0o644,
            ),
        );
    }

    // SteamVR overlay, dashboard manifest, input bindings, driver manifest, render models.
    files.insert(
        "overlay.js".into(),
        (b"console.log('overlay');".to_vec(), 0o644),
    );
    files.insert("dango-dashboard.png".into(), (b"PNG-icon".to_vec(), 0o644));
    files.insert(
        "dashboard.vrmanifest".into(),
        (
            serde_json::to_vec(&json!({
                "source": "builtin",
                "applications": [{
                    "app_key": "dev.dangovr.dangofbt.dashboard",
                    "launch_type": "binary",
                    "binary_path_windows": "DangoFBT.exe",
                    "binary_path_linux": "DangoFBT",
                    "is_dashboard_overlay": true,
                    "image_path": "dango-dashboard.png",
                    "action_manifest_path": "input/actions.json",
                }]
            }))
            .expect("dashboard.vrmanifest"),
            0o644,
        ),
    );
    files.insert(
        "input/actions.json".into(),
        (
            serde_json::to_vec(&json!({
                "default_bindings": [
                    { "controller_type": "generic", "binding_url": "generic.json" },
                    { "controller_type": "knuckles", "binding_url": "knuckles.json" }
                ]
            }))
            .expect("actions.json"),
            0o644,
        ),
    );
    files.insert("input/generic.json".into(), (b"{}".to_vec(), 0o644));
    files.insert("input/knuckles.json".into(), (b"{}".to_vec(), 0o644));
    files.insert(
        "drivers/dangofbt/driver.vrdrivermanifest".into(),
        (br#"{"name":"dangofbt"}"#.to_vec(), 0o644),
    );
    for model in ["virtual_tracker", "wifi_tracker", "hid_tracker"] {
        for ext in ["obj", "mtl", "png"] {
            files.insert(
                format!("drivers/dangofbt/resources/rendermodels/{model}/{model}.{ext}"),
                (b"asset-bytes".to_vec(), 0o644),
            );
        }
    }

    if include_inventory {
        let mut all_paths: Vec<String> = files.keys().cloned().collect();
        all_paths.push("nsh/assets/standalone-inventory.json".to_owned());
        all_paths.sort();
        let inv = StandaloneInventory {
            schema_version: 1,
            distribution: "standalone".to_owned(),
            platform: platform.as_str().to_owned(),
            app_id: id.to_owned(),
            version: version.to_owned(),
            build,
            files: all_paths,
        };
        files.insert(
            "nsh/assets/standalone-inventory.json".into(),
            (serde_json::to_vec_pretty(&inv).expect("inventory"), 0o644),
        );
    }

    files
}

fn write_zip(
    path: &Path,
    root: &str,
    files: &BTreeMap<String, (Vec<u8>, u32)>,
    extra_entries: &[(&str, &[u8])],
) {
    let file = File::create(path).expect("create zip");
    let mut writer = ZipWriter::new(file);
    for (rel, (bytes, mode)) in files {
        let opts = SimpleFileOptions::default()
            .system(zip::System::Unix)
            .unix_permissions(*mode);
        writer
            .start_file(format!("{root}/{rel}"), opts)
            .expect("start zip file");
        writer.write_all(bytes).expect("write zip entry");
    }
    for (raw_name, bytes) in extra_entries {
        let opts = SimpleFileOptions::default()
            .system(zip::System::Unix)
            .unix_permissions(0o644);
        writer.start_file(*raw_name, opts).expect("start extra zip");
        writer.write_all(bytes).expect("write extra zip");
    }
    writer.finish().expect("finish zip");
}

fn write_tar_gz(path: &Path, root: &str, files: &BTreeMap<String, (Vec<u8>, u32)>) {
    let file = File::create(path).expect("create tar.gz");
    let enc = GzEncoder::new(file, Compression::default());
    let mut builder = TarBuilder::new(enc);
    for (rel, (bytes, mode)) in files {
        let mut header = TarHeader::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(*mode);
        header.set_cksum();
        builder
            .append_data(&mut header, format!("{root}/{rel}"), bytes.as_slice())
            .expect("append tar entry");
    }
    builder
        .into_inner()
        .expect("finish tar")
        .finish()
        .expect("finish gz");
}

fn write_dir(dir: &Path, files: &BTreeMap<String, (Vec<u8>, u32)>) {
    fs::create_dir_all(dir).expect("create dir");
    for (rel, (bytes, mode)) in files {
        let dest = dir.join(rel);
        write_file(&dest, bytes);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&dest, fs::Permissions::from_mode(*mode)).expect("set file mode");
        }
        #[cfg(not(unix))]
        let _ = mode;
    }
}

fn create_synthetic_repo(
    dir: &Path,
    app_version: &str,
    build: u64,
    independent_version: &str,
    changelog_en: &str,
    changelog_zh: &str,
) {
    write_file(
        &dir.join("nsh.json"),
        serde_json::to_string_pretty(&json!({
            "name": "DangoFBT",
            "id": "dev.dangovr.dangofbt",
            "version": app_version,
            "build": build,
            "dependencies": {
                "dangofbt-native": {
                    "path": "ext/dangofbt-native",
                    "version": format!("={app_version}")
                }
            }
        }))
        .expect("nsh.json")
        .as_bytes(),
    );

    write_file(
        &dir.join("nsh.lock"),
        serde_json::to_string_pretty(&json!({
            "version": 2,
            "packages": [{
                "name": "dangofbt-native",
                "version": app_version,
                "path": "ext/dangofbt-native",
                "module": "dangofbt-native"
            }]
        }))
        .expect("nsh.lock")
        .as_bytes(),
    );

    write_file(
        &dir.join("Cargo.toml"),
        format!(
            r#"[workspace]
resolver = "2"
members = [
    "crates/dangofbt-domain",
    "crates/dangofbt-protocol",
    "crates/dangofbt-openvr-driver",
    "crates/dangofbt-engine",
    "crates/dangofbt-host",
]
exclude = ["ext/dangofbt-native"]

[workspace.package]
version = "{app_version}"
edition = "2024"
"#
        )
        .as_bytes(),
    );

    for ind in [
        "dangofbt-domain",
        "dangofbt-protocol",
        "dangofbt-openvr-driver",
    ] {
        write_file(
            &dir.join(format!("crates/{ind}/Cargo.toml")),
            format!(
                "[package]\nname = \"{ind}\"\nversion = \"{independent_version}\"\nedition.workspace = true\n"
            )
            .as_bytes(),
        );
    }
    for app_crate in ["dangofbt-engine", "dangofbt-host"] {
        write_file(
            &dir.join(format!("crates/{app_crate}/Cargo.toml")),
            format!(
                "[package]\nname = \"{app_crate}\"\nversion.workspace = true\nedition.workspace = true\n"
            )
            .as_bytes(),
        );
    }

    write_file(
        &dir.join("Cargo.lock"),
        format!(
            r#"version = 4

[[package]]
name = "dangofbt-domain"
version = "{independent_version}"

[[package]]
name = "dangofbt-protocol"
version = "{independent_version}"

[[package]]
name = "dangofbt-openvr-driver"
version = "{independent_version}"

[[package]]
name = "dangofbt-engine"
version = "{app_version}"

[[package]]
name = "dangofbt-host"
version = "{app_version}"
"#
        )
        .as_bytes(),
    );

    write_file(
        &dir.join("ext/dangofbt-native/Cargo.toml"),
        format!(
            "[package]\nname = \"dangofbt-native\"\nversion = \"{app_version}\"\nedition = \"2024\"\n"
        )
        .as_bytes(),
    );

    write_file(
        &dir.join("ext/dangofbt-native/Cargo.lock"),
        format!(
            r#"version = 4

[[package]]
name = "dangofbt-native"
version = "{app_version}"

[[package]]
name = "dangofbt-domain"
version = "{independent_version}"

[[package]]
name = "dangofbt-host"
version = "{app_version}"
"#
        )
        .as_bytes(),
    );

    write_file(&dir.join("CHANGELOG.md"), changelog_en.as_bytes());
    write_file(&dir.join("CHANGELOG.zh.md"), changelog_zh.as_bytes());
}

// ============================================================================
// CalVer, Build Number & Progression Tests
// ============================================================================

#[test]
fn calver_unpadded_january_rollover_and_cross_month_beta() {
    let jan_stable = CalVer::parse("27.1.0").expect("unpadded January rollover valid");
    assert_eq!(
        (jan_stable.yy, jan_stable.month, jan_stable.patch),
        (27, 1, 0)
    );
    assert!(!jan_stable.is_beta());

    // Padded month must be rejected.
    assert!(CalVer::parse("27.01.0").is_err());
    assert!(CalVer::parse("27.0.0").is_err());
    assert!(CalVer::parse("27.13.0").is_err());
    assert!(CalVer::parse("2027.1.0").is_err());
    assert!(CalVer::parse("27.1.0+build.1").is_err());
    assert!(CalVer::parse("27.1.0-alpha.1").is_err());
    assert!(CalVer::parse("27.1.0-beta.0").is_err());
    assert!(CalVer::parse("27.1.0-beta.01").is_err());

    // Cross-month beta progression: 26.12.0-beta.2 -> 27.1.0-beta.3 succeeds.
    let dec_beta = CalVer::parse("26.12.0-beta.2").expect("dec beta");
    let jan_beta_ok = CalVer::parse("27.1.0-beta.3").expect("jan beta 3");
    assert!(jan_beta_ok.ensure_newer_than(&dec_beta).is_ok());

    // Resetting beta counter across month boundary must fail.
    let jan_beta_reset = CalVer::parse("27.1.0-beta.1").expect("jan beta 1");
    assert!(jan_beta_reset.ensure_newer_than(&dec_beta).is_err());
    let jan_beta_same = CalVer::parse("27.1.0-beta.2").expect("jan beta 2");
    assert!(jan_beta_same.ensure_newer_than(&dec_beta).is_err());

    // After a stable release, beta counter may reset to 1.
    let dec_stable = CalVer::parse("26.12.0").expect("dec stable");
    assert!(jan_beta_reset.ensure_newer_than(&dec_stable).is_ok());

    // Promoting beta to stable of same core succeeds (SemVer: 26.12.0 > 26.12.0-beta.2).
    assert!(dec_stable.ensure_newer_than(&dec_beta).is_ok());

    // Reused and older versions fail.
    assert!(dec_beta.ensure_newer_than(&dec_beta).is_err());
    assert!(dec_beta.ensure_newer_than(&jan_beta_ok).is_err());

    // Channel policy (including nightly).
    assert_eq!(jan_stable.track, ReleaseTrack::Stable);
    assert_eq!(jan_stable.beta_counter(), None);
    assert_eq!(dec_beta.track, ReleaseTrack::Beta { counter: 2 });
    assert_eq!(dec_beta.beta_counter(), Some(2));
    assert!(dec_beta.ensure_channel_allowed(Channel::Nightly).is_err());
    assert!(dec_beta.ensure_channel_allowed(Channel::Beta).is_ok());
    assert!(dec_beta.ensure_channel_allowed(Channel::Stable).is_err());
    assert!(jan_stable.ensure_channel_allowed(Channel::Stable).is_ok());
    assert!(jan_stable.ensure_channel_allowed(Channel::Beta).is_ok());
    assert!(jan_stable.ensure_channel_allowed(Channel::Nightly).is_err());

    // Build number 16-bit FILEVERSION range.
    assert!(validate_build_number(0).is_err());
    assert_eq!(validate_build_number(1).expect("min build"), 1);
    assert_eq!(validate_build_number(65535).expect("max build"), 65535);
    assert!(validate_build_number(65536).is_err());
}

#[test]
fn main_preview_uses_the_build_independently_of_the_beta_counter() {
    let parse = |s: &str| CalVer::parse(s).unwrap();
    let max = parse("27.1.0-main.65535");
    assert_eq!(max.track, ReleaseTrack::Preview { build: 65535 });
    assert!(max.is_prerelease() && max.is_nightly() && !max.is_beta());
    assert_eq!(max.beta_counter(), None);
    max.ensure_channel_allowed(Channel::Nightly).unwrap();
    assert!(max.ensure_channel_allowed(Channel::Beta).is_err());
    assert!(max.ensure_channel_allowed(Channel::Stable).is_err());
    for invalid in [
        "26.12.0-beta.9+main.21",
        "27.1.0-main.0",
        "27.1.0-main.01",
        "27.1.0-main.65536",
        "27.1.0-main.1.2",
        "27.1.0-main.1+abc",
        "27.1.0-nightly.1",
        "27.1.0-beta.1.nightly.2",
    ] {
        assert!(CalVer::parse(invalid).is_err(), "{invalid}");
    }

    let preview = parse("26.12.0-main.21");
    for previous in ["26.11.0-main.20", "26.12.0-beta.99", "26.12.0-main.20"] {
        preview.ensure_newer_than(&parse(previous)).unwrap();
    }
    for previous in [
        "26.12.0-main.21",
        "26.12.0-main.22",
        "26.11.0-main.21",
        "26.12.0",
        "27.1.0-main.2",
    ] {
        assert!(
            preview.ensure_newer_than(&parse(previous)).is_err(),
            "{previous}"
        );
    }
    parse("26.12.0-beta.1").ensure_newer_than(&preview).unwrap();
    parse("26.12.0").ensure_newer_than(&preview).unwrap();
}

#[test]
fn preview_inputs_and_packages_require_the_build_in_the_suffix() {
    let tmp = TempDir::new("preview");
    let version = "27.1.0-main.21";
    let mut inputs = CheckInputsOptions {
        repo_root: tmp.path().join("repo"),
        channel: Some(Channel::Nightly),
        expected_version: Some(version.into()),
        previous_version: Some("27.1.0-main.20".into()),
        previous_build: Some(20),
        require_notes: false,
        allow_unreleased: false,
        out_notes_dir: None,
    };
    create_synthetic_repo(
        &inputs.repo_root,
        version,
        21,
        "26.12.0",
        "# English",
        "# 中文",
    );
    let report = check_inputs(&inputs).unwrap();
    assert_eq!((report.notes_en, report.notes_zh_hans), (None, None));
    inputs.require_notes = true;
    assert!(check_inputs(&inputs).is_err());
    inputs.require_notes = false;
    create_synthetic_repo(&inputs.repo_root, version, 22, "26.12.0", "", "");
    assert!(check_inputs(&inputs).is_err());
    inputs.previous_version = inputs.expected_version.take();
    inputs.channel = Some(Channel::Beta);
    create_synthetic_repo(&inputs.repo_root, "27.1.0-beta.1", 21, "26.12.0", "", "");
    assert!(check_inputs(&inputs).is_err());
    inputs.previous_build = None;
    assert!(check_inputs(&inputs).is_err());
    create_synthetic_repo(&inputs.repo_root, "27.1.0-beta.1", 22, "26.12.0", "", "");
    assert_eq!(check_inputs(&inputs).unwrap().build, 22);

    let (_, public) = test_keypair(31);
    let id = "dev.dangovr.dangofbt";
    let package = InspectArchiveOptions {
        path: tmp.path().join("preview.zip"),
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: version.into(),
        expected_build: None,
        expected_public_key: None,
        managed: false,
        require_updater: false,
        app_name: "DangoFBT".into(),
    };
    for build in [21, 22] {
        let config = make_updater_json(id, version, build, &public, false, false);
        assert_eq!(
            validate_updater_config(&config, id, version, None, None, true).is_ok(),
            build == 21
        );
        let files = base_package_files(package.platform, id, version, build, None, true);
        write_zip(&package.path, "DangoFBT", &files, &[]);
        assert_eq!(inspect_archive(&package).is_ok(), build == 21);
    }
}

#[test]
fn preview_announcement_range_uses_numeric_semver_order() {
    let id = "dev.dangovr.dangofbt";
    let mut feed: dangofbt_release::AnnouncementFeed = serde_json::from_value(json!({
        "schemaVersion": 1, "id": id,
        "items": [{
            "id": "preview", "category": "update", "channels": ["nightly"],
            "publishedAt": "2026-12-21T16:00:00Z",
            "minVersion": "26.12.0-main.21",
            "maxVersion": "26.12.0-main.100",
            "title": {"en": "Preview"}, "body": {"en": "Release notes"}
        }]
    }))
    .unwrap();
    dangofbt_release::validate_announcement_feed(&feed, id).unwrap();
    feed.items[0].max_version = Some("26.12.0-main.9".into());
    assert!(dangofbt_release::validate_announcement_feed(&feed, id).is_err());
}

// ============================================================================
// U3 check-inputs Tests
// ============================================================================

#[test]
fn check_inputs_accepts_rollover_keeps_independent_crates_and_writes_notes() {
    let tmp = TempDir::new("inputs-ok");
    let repo = tmp.path().join("repo");
    let notes_out = tmp.path().join("notes-out");
    create_synthetic_repo(
        &repo,
        "27.1.0",
        5,
        "26.12.0-beta.2",
        "# Changelog\n\n## [27.1.0] - 2027-01-01\n\n### Added\n- App updater.\n\n[27.1.0]: https://example.com\n",
        "# 更新日志\n\n## [27.1.0] - 2027-01-01\n\n### 新增\n- 应用更新。\n",
    );

    let report = check_inputs(&CheckInputsOptions {
        repo_root: repo,
        channel: Some(Channel::Stable),
        expected_version: Some("27.1.0".into()),
        previous_version: Some("26.12.0-beta.2".into()),
        previous_build: Some(4),
        require_notes: true,
        allow_unreleased: false,
        out_notes_dir: Some(notes_out.clone()),
    })
    .expect("valid release inputs should pass");

    assert_eq!(report.version, "27.1.0");
    assert_eq!(report.build, 5);
    assert_eq!(report.independent_crates.len(), 3);
    assert_eq!(
        fs::read_to_string(notes_out.join("notes.en.md")).expect("en notes"),
        "### Added\n- App updater.\n"
    );
    assert_eq!(
        fs::read_to_string(notes_out.join("notes.zh-Hans.md")).expect("zh notes"),
        "### 新增\n- 应用更新。\n"
    );
}

#[test]
fn check_inputs_rejects_mismatched_versions_workspace_independent_crate_and_missing_notes() {
    let tmp = TempDir::new("inputs-reject");
    let repo = tmp.path().join("repo");
    create_synthetic_repo(
        &repo,
        "26.12.0-beta.3",
        3,
        "26.12.0-beta.2",
        "# Changelog\n\n## [Unreleased]\n\n- Pending item.\n",
        "# 更新日志\n\n## [未发布]\n\n- 待发布。\n",
    );

    // 1. Missing versioned changelog section fails when --require-notes without --allow-unreleased.
    let err = check_inputs(&CheckInputsOptions {
        repo_root: repo.clone(),
        channel: Some(Channel::Beta),
        expected_version: None,
        previous_version: Some("26.12.0-beta.2".into()),
        previous_build: Some(2),
        require_notes: true,
        allow_unreleased: false,
        out_notes_dir: None,
    })
    .expect_err("missing versioned notes must fail");
    assert!(err.to_string().contains("CHANGELOG.md"));

    // 2. Dry-run with --allow-unreleased succeeds.
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Beta),
            expected_version: None,
            previous_version: Some("26.12.0-beta.2".into()),
            previous_build: Some(2),
            require_notes: true,
            allow_unreleased: true,
            out_notes_dir: None,
        })
        .is_ok()
    );

    // 3. Reject beta on stable channel.
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Stable),
            expected_version: None,
            previous_version: None,
            previous_build: None,
            require_notes: false,
            allow_unreleased: true,
            out_notes_dir: None,
        })
        .is_err()
    );

    // 4. Reject reused version and non-increasing build.
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Beta),
            expected_version: None,
            previous_version: Some("26.12.0-beta.3".into()),
            previous_build: None,
            require_notes: false,
            allow_unreleased: true,
            out_notes_dir: None,
        })
        .is_err()
    );
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Beta),
            expected_version: None,
            previous_version: None,
            previous_build: Some(3),
            require_notes: false,
            allow_unreleased: true,
            out_notes_dir: None,
        })
        .is_err()
    );

    // 5. Reject independent crate inheriting workspace version.
    let domain_toml = repo.join("crates/dangofbt-domain/Cargo.toml");
    let orig_domain = fs::read_to_string(&domain_toml).expect("read domain");
    write_file(
        &domain_toml,
        b"[package]\nname = \"dangofbt-domain\"\nversion.workspace = true\n",
    );
    let err = check_inputs(&CheckInputsOptions {
        repo_root: repo.clone(),
        channel: Some(Channel::Beta),
        expected_version: None,
        previous_version: None,
        previous_build: None,
        require_notes: false,
        allow_unreleased: true,
        out_notes_dir: None,
    })
    .expect_err("independent crate using workspace version must fail");
    assert!(err.to_string().contains("version.workspace = true"));
    write_file(&domain_toml, orig_domain.as_bytes());

    // 6. Reject mismatched ext/dangofbt-native/Cargo.toml version.
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.toml"),
        b"[package]\nname = \"dangofbt-native\"\nversion = \"26.12.0-beta.2\"\nedition = \"2024\"\n",
    );
    let err = check_inputs(&CheckInputsOptions {
        repo_root: repo,
        channel: Some(Channel::Beta),
        expected_version: None,
        previous_version: None,
        previous_build: None,
        require_notes: false,
        allow_unreleased: true,
        out_notes_dir: None,
    })
    .expect_err("mismatched native Cargo.toml must fail");
    assert!(err.to_string().contains("dangofbt-native/Cargo.toml"));
}

#[test]
fn check_inputs_validates_multiple_ext_crates_and_rejects_sibling_drift() {
    let tmp = TempDir::new("inputs-multi-ext");
    let repo = tmp.path().join("repo");
    let app_ver = "27.1.0";
    let stale_ver = "26.12.0-beta.2";
    create_synthetic_repo(
        &repo,
        app_ver,
        5,
        stale_ver,
        "## [27.1.0]\n- Release.\n",
        "## [27.1.0]\n- 发布。\n",
    );

    let opts = CheckInputsOptions {
        repo_root: repo.clone(),
        channel: Some(Channel::Stable),
        expected_version: Some(app_ver.into()),
        previous_version: Some(stale_ver.into()),
        previous_build: Some(4),
        require_notes: true,
        allow_unreleased: false,
        out_notes_dir: None,
    };

    let valid_nsh_json = serde_json::to_string_pretty(&json!({
        "name": "DangoFBT",
        "id": "dev.dangovr.dangofbt",
        "version": app_ver,
        "build": 5,
        "dependencies": {
            "dangofbt-native": {
                "path": "ext/dangofbt-native",
                "version": format!("={app_ver}")
            },
            "dangofbt-viewport-nshm": {
                "path": "ext/dangofbt-viewport-nshm",
                "version": format!("={app_ver}")
            },
            "external-nshm": {
                "version": "1.0.0"
            }
        }
    }))
    .expect("nsh.json");
    let valid_nsh_lock = serde_json::to_string_pretty(&json!({
        "version": 2,
        "packages": [
            {
                "name": "dangofbt-native",
                "version": app_ver,
                "path": "ext/dangofbt-native",
                "module": "dangofbt-native"
            },
            {
                "name": "dangofbt-viewport-nshm",
                "version": app_ver,
                "path": "ext/dangofbt-viewport-nshm",
                "module": "dangofbt-viewport-nshm"
            }
        ]
    }))
    .expect("nsh.lock");
    let valid_sibling_cargo = format!(
        "[package]\nname = \"dangofbt-viewport-nshm\"\nversion = \"{app_ver}\"\nedition = \"2024\"\n"
    );
    let valid_sibling_lock = format!(
        r#"version = 4

[[package]]
name = "dangofbt-viewport-nshm"
version = "{app_ver}"

[[package]]
name = "dangofbt-domain"
version = "{stale_ver}"

[[package]]
name = "dangofbt-host"
version = "{app_ver}"
"#
    );
    let valid_native_lock = format!(
        r#"version = 4

[[package]]
name = "dangofbt-native"
version = "{app_ver}"

[[package]]
name = "dangofbt-viewport-nshm"
version = "{app_ver}"

[[package]]
name = "dangofbt-domain"
version = "{stale_ver}"

[[package]]
name = "dangofbt-host"
version = "{app_ver}"
"#
    );

    let valid_native_cargo = format!(
        r#"[package]
name = "dangofbt-native"
version = "{app_ver}"
edition = "2024"

[target.'cfg(target_os = "windows")'.dependencies]
dangofbt-viewport-nshm = {{ path = "../dangofbt-viewport-nshm", optional = true }}
"#
    );

    write_file(&repo.join("nsh.json"), valid_nsh_json.as_bytes());
    write_file(&repo.join("nsh.lock"), valid_nsh_lock.as_bytes());
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.toml"),
        valid_native_cargo.as_bytes(),
    );
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.toml"),
        valid_sibling_cargo.as_bytes(),
    );
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.lock"),
        valid_sibling_lock.as_bytes(),
    );
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.lock"),
        valid_native_lock.as_bytes(),
    );

    check_inputs(&opts).expect("multi-ext repo with aligned versions should pass");

    // 1. Stale sibling version in nsh.json must fail.
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_string_pretty(&json!({
            "name": "DangoFBT",
            "id": "dev.dangovr.dangofbt",
            "version": app_ver,
            "build": 5,
            "dependencies": {
                "dangofbt-native": {
                    "path": "ext/dangofbt-native",
                    "version": format!("={app_ver}")
                },
                "dangofbt-viewport-nshm": {
                    "path": "ext/dangofbt-viewport-nshm",
                    "version": format!("={stale_ver}")
                }
            }
        }))
        .expect("stale nsh.json")
        .as_bytes(),
    );
    let err = check_inputs(&opts).expect_err("stale sibling version in nsh.json must fail");
    assert!(err.to_string().contains("dangofbt-viewport-nshm"));
    write_file(&repo.join("nsh.json"), valid_nsh_json.as_bytes());

    // 2. Stale sibling version in nsh.lock must fail.
    write_file(
        &repo.join("nsh.lock"),
        serde_json::to_string_pretty(&json!({
            "version": 2,
            "packages": [
                {
                    "name": "dangofbt-native",
                    "version": app_ver,
                    "path": "ext/dangofbt-native",
                    "module": "dangofbt-native"
                },
                {
                    "name": "dangofbt-viewport-nshm",
                    "version": stale_ver,
                    "path": "ext/dangofbt-viewport-nshm",
                    "module": "dangofbt-viewport-nshm"
                }
            ]
        }))
        .expect("stale nsh.lock")
        .as_bytes(),
    );
    let err = check_inputs(&opts).expect_err("stale sibling version in nsh.lock must fail");
    assert!(err.to_string().contains("nsh.lock"));
    assert!(err.to_string().contains("dangofbt-viewport-nshm"));
    write_file(&repo.join("nsh.lock"), valid_nsh_lock.as_bytes());

    // 3. Stale sibling Cargo.toml version must fail.
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.toml"),
        format!(
            "[package]\nname = \"dangofbt-viewport-nshm\"\nversion = \"{stale_ver}\"\nedition = \"2024\"\n"
        )
        .as_bytes(),
    );
    let err = check_inputs(&opts).expect_err("stale sibling Cargo.toml must fail");
    assert!(
        err.to_string()
            .contains("ext/dangofbt-viewport-nshm/Cargo.toml")
    );
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.toml"),
        valid_sibling_cargo.as_bytes(),
    );

    // 4. Stale sibling Cargo.lock entry must fail.
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.lock"),
        valid_sibling_lock
            .replacen(app_ver, stale_ver, 1)
            .as_bytes(),
    );
    let err = check_inputs(&opts).expect_err("stale sibling Cargo.lock must fail");
    assert!(err.to_string().contains("dangofbt-viewport-nshm"));
    assert!(err.to_string().contains("Cargo.lock"));
    write_file(
        &repo.join("ext/dangofbt-viewport-nshm/Cargo.lock"),
        valid_sibling_lock.as_bytes(),
    );

    // 5. Stale sibling entry inside ext/dangofbt-native/Cargo.lock must fail.
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.lock"),
        format!(
            r#"version = 4

[[package]]
name = "dangofbt-native"
version = "{app_ver}"

[[package]]
name = "dangofbt-viewport-nshm"
version = "{stale_ver}"

[[package]]
name = "dangofbt-domain"
version = "{stale_ver}"

[[package]]
name = "dangofbt-host"
version = "{app_ver}"
"#
        )
        .as_bytes(),
    );
    let err = check_inputs(&opts)
        .expect_err("stale sibling entry in ext/dangofbt-native/Cargo.lock must fail");
    let msg = err.to_string();
    assert!(msg.contains("dangofbt-native"));
    assert!(msg.contains("Cargo.lock"));
    assert!(msg.contains("dangofbt-viewport-nshm"));
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.lock"),
        valid_native_lock.as_bytes(),
    );

    // 5b. Missing declared sibling entry inside ext/dangofbt-native/Cargo.lock must fail.
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.lock"),
        format!(
            r#"version = 4

[[package]]
name = "dangofbt-native"
version = "{app_ver}"

[[package]]
name = "dangofbt-domain"
version = "{stale_ver}"

[[package]]
name = "dangofbt-host"
version = "{app_ver}"
"#
        )
        .as_bytes(),
    );
    let err = check_inputs(&opts)
        .expect_err("missing declared sibling entry in ext/dangofbt-native/Cargo.lock must fail");
    let msg = err.to_string();
    assert!(msg.contains("dangofbt-native"));
    assert!(msg.contains("Cargo.lock"));
    assert!(msg.contains("dangofbt-viewport-nshm"));
    write_file(
        &repo.join("ext/dangofbt-native/Cargo.lock"),
        valid_native_lock.as_bytes(),
    );

    // 6. dangofbt-native remains required in nsh.json even when another ext/* crate is present.
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_string_pretty(&json!({
            "name": "DangoFBT",
            "id": "dev.dangovr.dangofbt",
            "version": app_ver,
            "build": 5,
            "dependencies": {
                "dangofbt-viewport-nshm": {
                    "path": "ext/dangofbt-viewport-nshm",
                    "version": format!("={app_ver}")
                }
            }
        }))
        .expect("missing native nsh.json")
        .as_bytes(),
    );
    let err = check_inputs(&opts).expect_err("missing dangofbt-native must still fail");
    assert!(err.to_string().contains("dangofbt-native"));
}

// ============================================================================
// U1 Updater Config & Archive Inspection Tests
// ============================================================================

#[test]
fn updater_config_covers_app_only_extensions_only_combined_and_rejects_nested() {
    let (_, pk) = test_keypair(7);

    // App-only.
    let app_only = make_updater_json("dev.dangovr.dangofbt", "27.1.0", 5, &pk, false, false);
    let cfg = validate_updater_config(
        &app_only,
        "dev.dangovr.dangofbt",
        "27.1.0",
        Some(5),
        Some(&pk),
        true,
    )
    .expect("app-only config valid");
    assert!(cfg.has_source());
    assert!(cfg.extensions.is_none());

    // Extensions-only (valid Config::parse without app source, rejected when app source required).
    let ext_only = serde_json::to_vec(&json!({
        "id": "dev.dangovr.dangofbt",
        "name": "DangoFBT",
        "version": "27.1.0",
        "build": 5,
        "extensions": {
            "api": "1.1",
            "roots": [pk]
        }
    }))
    .expect("extensions-only");
    let cfg_ext = validate_updater_config(
        &ext_only,
        "dev.dangovr.dangofbt",
        "27.1.0",
        Some(5),
        None,
        false,
    )
    .expect("extensions-only valid without app source requirement");
    assert!(cfg_ext.extensions.is_some());
    assert!(!cfg_ext.has_source());
    assert!(
        validate_updater_config(
            &ext_only,
            "dev.dangovr.dangofbt",
            "27.1.0",
            Some(5),
            None,
            true,
        )
        .is_err()
    );

    // Combined app + extensions + packages.
    let combined = make_updater_json("dev.dangovr.dangofbt", "27.1.0", 5, &pk, true, true);
    let cfg_comb = validate_updater_config(
        &combined,
        "dev.dangovr.dangofbt",
        "27.1.0",
        Some(5),
        Some(&pk),
        true,
    )
    .expect("combined config valid");
    assert!(cfg_comb.has_source());
    assert!(cfg_comb.extensions.is_some());
    assert!(cfg_comb.packages.is_some());

    // Nested "updater" mistake must be rejected.
    let nested = serde_json::to_vec(&json!({
        "id": "dev.dangovr.dangofbt",
        "name": "DangoFBT",
        "version": "27.1.0",
        "build": 5,
        "updater": {
            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            "publicKey": pk
        }
    }))
    .expect("nested");
    let err = validate_updater_config(
        &nested,
        "dev.dangovr.dangofbt",
        "27.1.0",
        Some(5),
        Some(&pk),
        true,
    )
    .expect_err("nested updater must fail");
    assert!(err.to_string().contains("not nested"));
}

#[test]
fn inspect_archive_validates_windows_zip_linux_tar_and_rejects_u1_defects() {
    let tmp = TempDir::new("inspect");
    let (_, pk) = test_keypair(11);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0-beta.3";
    let build = 6;

    // 1. Valid Windows ZIP.
    let win_files = base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    let win_zip = tmp.path().join("DangoFBT-27.1.0-beta.3-windows-x86_64.zip");
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);
    let report = inspect_archive(&InspectArchiveOptions {
        path: win_zip,
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("valid windows zip");
    assert!(report.has_updater);
    assert!(report.has_standalone_inventory);

    // 2. Reject second ZIP root.
    let bad_root_zip = tmp.path().join("double-root.zip");
    write_zip(
        &bad_root_zip,
        "DangoFBT",
        &win_files,
        &[("SecondRoot/extra.txt", b"oops")],
    );
    let err = inspect_archive(&InspectArchiveOptions {
        path: bad_root_zip,
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect_err("second zip root must fail");
    assert!(err.to_string().contains("SecondRoot"));

    // 3. Reject path traversal in ZIP.
    let traversal_zip = tmp.path().join("traversal.zip");
    write_zip(
        &traversal_zip,
        "DangoFBT",
        &win_files,
        &[("DangoFBT/../escape.txt", b"nope")],
    );
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: traversal_zip,
            platform: Platform::WindowsX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    // 4. Reject missing render model / driver / overlay resource.
    for missing in [
        "drivers/dangofbt/bin/win64/driver_dangofbt.dll",
        "drivers/dangofbt/resources/rendermodels/hid_tracker/hid_tracker.png",
        "overlay.js",
        "input/knuckles.json",
    ] {
        let mut files =
            base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), false);
        files.remove(missing);
        let mut all_paths: Vec<String> = files.keys().cloned().collect();
        all_paths.push("nsh/assets/standalone-inventory.json".into());
        all_paths.sort();
        let inv = StandaloneInventory {
            schema_version: 1,
            distribution: "standalone".into(),
            platform: "windows-x86_64".into(),
            app_id: id.into(),
            version: ver.into(),
            build,
            files: all_paths,
        };
        files.insert(
            "nsh/assets/standalone-inventory.json".into(),
            (serde_json::to_vec(&inv).expect("inv"), 0o644),
        );
        let z = tmp
            .path()
            .join(format!("missing-{}.zip", missing.replace('/', "_")));
        write_zip(&z, "DangoFBT", &files, &[]);
        assert!(
            inspect_archive(&InspectArchiveOptions {
                path: z,
                platform: Platform::WindowsX86_64,
                expected_id: id.into(),
                expected_version: ver.into(),
                expected_build: Some(build),
                expected_public_key: Some(pk.clone()),
                managed: false,
                require_updater: true,
                app_name: "DangoFBT".into(),
            })
            .is_err(),
            "missing {missing} must fail"
        );
    }

    // 5. Reject absent updater config when required.
    let no_upd_files = base_package_files(Platform::WindowsX86_64, id, ver, build, None, true);
    let no_upd_zip = tmp.path().join("no-updater.zip");
    write_zip(&no_upd_zip, "DangoFBT", &no_upd_files, &[]);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: no_upd_zip,
            platform: Platform::WindowsX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: None,
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    // 6. Valid Linux tar.gz + reject non-executable binary.
    let linux_files = base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pk), true);
    let linux_tar = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.3-linux-x86_64.tar.gz");
    write_tar_gz(&linux_tar, "DangoFBT", &linux_files);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: linux_tar,
            platform: Platform::LinuxX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_ok()
    );

    let mut non_exec_linux = linux_files.clone();
    non_exec_linux.get_mut("DangoFBT").expect("bin").1 = 0o644;
    let non_exec_tar = tmp.path().join("non-exec.tar.gz");
    write_tar_gz(&non_exec_tar, "DangoFBT", &non_exec_linux);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: non_exec_tar,
            platform: Platform::LinuxX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    // 7. Managed Linux directory: MUST NOT contain standalone-inventory.json.
    let managed_ok_dir = tmp.path().join("managed-ok");
    let managed_ok_files =
        base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pk), false);
    write_dir(&managed_ok_dir, &managed_ok_files);
    let managed_rep = inspect_archive(&InspectArchiveOptions {
        path: managed_ok_dir,
        platform: Platform::LinuxX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: true,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("managed dir without inventory passes");
    assert!(!managed_rep.has_standalone_inventory);

    let managed_bad_dir = tmp.path().join("managed-bad");
    write_dir(&managed_bad_dir, &linux_files);
    let err = inspect_archive(&InspectArchiveOptions {
        path: managed_bad_dir,
        platform: Platform::LinuxX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk),
        managed: true,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect_err("managed dir carrying standalone inventory must fail");
    assert!(err.to_string().contains("standalone-inventory.json"));
}

// ============================================================================
// U3 build-manifest & verify-feed Round-Trip & Rejection Tests
// ============================================================================

#[test]
fn build_manifest_and_verify_feed_full_round_trip_and_rejections() {
    let tmp = TempDir::new("manifest");
    let (secret_a, pub_a) = test_keypair(21);
    let (_, pub_b) = test_keypair(22);

    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 7;

    let assets_dir = tmp.path().join("assets");
    fs::create_dir_all(&assets_dir).expect("assets dir");

    let win_zip = assets_dir.join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    let win_setup = assets_dir.join(format!("DangoFBT-{ver}-windows-x86_64-setup.exe"));
    let linux_tar = assets_dir.join(format!("DangoFBT-{ver}-linux-x86_64.tar.gz"));

    let win_files = base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pub_a), true);
    let linux_files = base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pub_a), true);
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);
    write_file(&win_setup, b"MZ-inno-setup-installer-bytes");
    write_tar_gz(&linux_tar, "DangoFBT", &linux_files);

    let notes_en = tmp.path().join("notes.en.md");
    let notes_zh = tmp.path().join("notes.zh-Hans.md");
    write_file(&notes_en, b"### Added\n- Verified in-app updates.\n");
    write_file(&notes_zh, "### 新增\n- 应用内签名更新。\n".as_bytes());

    let feed_dir = tmp.path().join("feed");
    let base_url = format!("https://updates.dangovr.dev/dangofbt/releases/v{ver}");

    let options = BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Stable,
        base_url: base_url.clone(),
        notes_path: notes_en.clone(),
        localized_notes: vec![("zh-Hans".into(), notes_zh.clone())],
        assets: vec![
            ("windows-x86_64".into(), win_zip.clone()),
            ("windows-x86_64-setup".into(), win_setup.clone()),
            ("linux-x86_64".into(), linux_tar.clone()),
        ],
        links: vec![(
            "android".into(),
            format!("{base_url}/DangoFBT-{ver}-android.apk"),
        )],
        secret_key: secret_a.clone(),
        expected_public_key: pub_a.clone(),
        embedded_public_key: None,
        require_platforms: vec![
            "windows-x86_64".into(),
            "windows-x86_64-setup".into(),
            "linux-x86_64".into(),
        ],
        out_dir: feed_dir.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: Some(RELEASE_PAGE.into()),
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    };
    for invalid in [
        BuildManifestOptions {
            expected_build: build + 1,
            ..options.clone()
        },
        BuildManifestOptions {
            commit_sha: SOURCE_SHA[..8].into(),
            ..options.clone()
        },
        BuildManifestOptions {
            release_page: Some(format!("{RELEASE_PAGE}-beta.1")),
            ..options.clone()
        },
    ] {
        assert!(build_manifest(&invalid).is_err());
        assert!(!feed_dir.join("latest.json.sig").exists());
    }
    let built = build_manifest(&options).expect("build-manifest round-trip should succeed");

    assert_eq!(
        built.platforms,
        vec![
            "android",
            "linux-x86_64",
            "windows-x86_64",
            "windows-x86_64-setup",
        ]
    );
    assert!(feed_dir.join("notes.zh-Hans.md").is_file());

    // Full verify-feed with local assets check.
    let verify_options = VerifyFeedOptions {
        feed_dir: feed_dir.clone(),
        expected_id: id.into(),
        expected_public_key: pub_a.clone(),
        channel: Channel::Stable,
        assets_dir: Some(assets_dir.clone()),
        require_platforms: vec![
            "windows-x86_64".into(),
            "windows-x86_64-setup".into(),
            "linux-x86_64".into(),
        ],
        expected_version: Some(ver.into()),
        package_roots: vec![],
    };
    let verified = verify_feed(&verify_options).expect("verify-feed with assets should pass");
    assert_eq!(verified.build, Some(build));
    assert_eq!(verified.commit_sha.as_deref(), Some(SOURCE_SHA));
    assert_eq!(verified.release_page.as_deref(), Some(RELEASE_PAGE));
    let beta = verify_feed(&VerifyFeedOptions {
        channel: Channel::Beta,
        ..verify_options.clone()
    })
    .unwrap();
    assert_eq!(beta, verified);
    assert!(
        verify_feed(&VerifyFeedOptions {
            channel: Channel::Nightly,
            ..verify_options.clone()
        })
        .is_err()
    );
    assert!(
        verify_feed(&VerifyFeedOptions {
            expected_id: "dev.dangovr.other".into(),
            ..verify_options.clone()
        })
        .is_err()
    );

    let original = fs::read_to_string(&built.manifest_path).unwrap();
    for modified in [
        original.replace("\"build\": 7", "\"build\": 8"),
        original.replace(SOURCE_SHA, &"f".repeat(40)),
    ] {
        write_file(&built.manifest_path, modified.as_bytes());
        assert!(matches!(
            verify_feed(&verify_options),
            Err(dangofbt_release::Error::Updater(_))
        ));
    }
    write_file(&built.manifest_path, original.as_bytes());
    assert_eq!(verified.verified_local_assets, 3);
    assert_eq!(verified.localized_locales, vec!["zh-Hans"]);

    // Verify wrong public key rejected during verify-feed.
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: feed_dir.clone(),
            expected_id: id.into(),
            expected_public_key: pub_b.clone(),
            channel: Channel::Stable,
            assets_dir: None,
            require_platforms: vec![],
            expected_version: None,
            package_roots: vec![],
        })
        .is_err()
    );

    // Verify tampered localized notes rejected by nsh_updater::open_notes.
    let orig_zh = fs::read(feed_dir.join("notes.zh-Hans.md")).expect("read staged zh");
    write_file(&feed_dir.join("notes.zh-Hans.md"), b"tampered notes\n");
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: feed_dir.clone(),
            expected_id: id.into(),
            expected_public_key: pub_a.clone(),
            channel: Channel::Stable,
            assets_dir: None,
            require_platforms: vec![],
            expected_version: None,
            package_roots: vec![],
        })
        .is_err()
    );
    write_file(&feed_dir.join("notes.zh-Hans.md"), &orig_zh);

    // Verify tampered local setup EXE rejected.
    write_file(&win_setup, b"MZ-corrupted-setup-bytes-1234");
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: feed_dir.clone(),
            expected_id: id.into(),
            expected_public_key: pub_a.clone(),
            channel: Channel::Stable,
            assets_dir: Some(assets_dir.clone()),
            require_platforms: vec![],
            expected_version: None,
            package_roots: vec![],
        })
        .is_err()
    );
    write_file(&win_setup, b"MZ-inno-setup-installer-bytes");

    // Rejection 1: Stable promotion of beta version.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.3".into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), win_setup.clone())],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_a.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("bad-stable-beta"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 2: Signed beta feed cannot pass verify-feed --channel stable.
    let beta_feed_dir = tmp.path().join("beta-feed");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-beta.3".into(),
        channel: Channel::Beta,
        base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-beta.3".into(),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64-setup".into(), win_setup.clone())],
        links: vec![],
        secret_key: secret_a.clone(),
        expected_public_key: pub_a.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64-setup".into()],
        out_dir: beta_feed_dir.clone(),
        expected_build: 15,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("beta manifest builds on beta channel");
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: beta_feed_dir,
            expected_id: id.into(),
            expected_public_key: pub_a.clone(),
            channel: Channel::Stable,
            assets_dir: None,
            require_platforms: vec![],
            expected_version: None,
            package_roots: vec![],
        })
        .is_err()
    );

    // Rejection 3: Mismatched secret key vs --expected-public-key.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), win_setup.clone())],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_b,
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("bad-key"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 4: Missing/empty notes.
    let empty_notes = tmp.path().join("empty.md");
    write_file(&empty_notes, b"   \n\t\n");
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: empty_notes,
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), win_setup.clone())],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_a.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("bad-notes"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 5: Incomplete platform set.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), win_zip.clone())],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_a.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
            out_dir: tmp.path().join("incomplete-platforms"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 6: ZIP lacking its next nsh-updater.json.
    let no_upd_zip = tmp
        .path()
        .join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    let no_upd_files = base_package_files(Platform::WindowsX86_64, id, ver, build, None, true);
    write_zip(&no_upd_zip, "DangoFBT", &no_upd_files, &[]);
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), no_upd_zip)],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_a.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("zip-no-updater"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 7: Setup EXE renamed to ZIP must be rejected.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: base_url.clone(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), win_zip.clone())],
            links: vec![],
            secret_key: secret_a.clone(),
            expected_public_key: pub_a.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("bad-setup-ext"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );

    // Rejection 8: Plain non-loopback HTTP base URL rejected.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: "http://updates.dangovr.dev/dangofbt/releases/v27.1.0".into(),
            notes_path: notes_en,
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), win_setup)],
            links: vec![],
            secret_key: secret_a,
            expected_public_key: pub_a,
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("bad-http"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );
}

#[test]
fn cli_end_to_end_sign_and_verify() {
    let tmp = TempDir::new("cli");
    let (secret, public) = test_keypair(42);
    let key_file = tmp.path().join("release.secret");
    write_file(&key_file, secret.as_bytes());

    let ver = "27.1.0";
    let build = 9;
    let id = "dev.dangovr.dangofbt";
    let assets_dir = tmp.path().join("assets");
    fs::create_dir_all(&assets_dir).expect("assets dir");

    let zip_path = assets_dir.join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    let exe_path = assets_dir.join(format!("DangoFBT-{ver}-windows-x86_64-setup.exe"));
    let win_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&public), true);
    write_zip(&zip_path, "DangoFBT", &win_files, &[]);
    write_file(&exe_path, b"MZ-setup-payload");

    let notes_en = tmp.path().join("en.md");
    let notes_zh = tmp.path().join("zh.md");
    write_file(&notes_en, b"- Initial stable release.\n");
    write_file(&notes_zh, "- 首个正式版。\n".as_bytes());

    let out_dir = tmp.path().join("out");
    let build_args: Vec<String> = [
        "build-manifest",
        "--commit-sha",
        SOURCE_SHA,
        "--release-page",
        RELEASE_PAGE,
        "--id",
        id,
        "--version",
        ver,
        "--channel",
        "stable",
        "--base-url",
        "http://127.0.0.1:8080/dangofbt/releases/v27.1.0",
        "--notes",
        notes_en.to_str().expect("utf8"),
        "--localized-notes",
        &format!("zh-Hans={}", notes_zh.display()),
        "--asset",
        &format!("windows-x86_64={}", zip_path.display()),
        "--asset",
        &format!("windows-x86_64-setup={}", exe_path.display()),
        "--secret-key-file",
        key_file.to_str().expect("utf8"),
        "--expected-public-key",
        &public,
        "--require-platform",
        "windows-x86_64",
        "--require-platform",
        "windows-x86_64-setup",
        "--expected-build",
        "9",
        "--out",
        out_dir.to_str().expect("utf8"),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let out = cli::run(&build_args).expect("cli build-manifest");
    assert!(out.contains("build-manifest ok"));

    let verify_args: Vec<String> = [
        "verify-feed",
        "--feed-dir",
        out_dir.to_str().expect("utf8"),
        "--expected-id",
        id,
        "--expected-public-key",
        &public,
        "--channel",
        "stable",
        "--assets-dir",
        assets_dir.to_str().expect("utf8"),
        "--require-platform",
        "windows-x86_64",
        "--require-platform",
        "windows-x86_64-setup",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let verify_out = cli::run(&verify_args).expect("cli verify-feed");
    assert!(verify_out.contains("local_assets=2"));

    let feed = out_dir.join("latest.json");
    let signed = fs::read(&feed).unwrap();
    let mut legacy: serde_json::Value = serde_json::from_slice(&signed).unwrap();
    let fields = legacy.as_object_mut().unwrap();
    assert_eq!(fields.remove("build"), Some(json!(9)));
    assert_eq!(fields.remove("commitSha"), Some(json!(SOURCE_SHA)));
    assert_eq!(fields.remove("releasePage"), Some(json!(RELEASE_PAGE)));
    let old_manifest: nsh_updater::Manifest = serde_json::from_slice(&signed).unwrap();
    let mut old_bytes = serde_json::to_vec_pretty(&old_manifest).unwrap();
    old_bytes.push(b'\n');
    assert!(signed.len() <= old_bytes.len() + 512);
    let signature = nsh_updater::sign(&secret, &old_bytes).unwrap();
    write_file(&feed, &old_bytes);
    write_file(&out_dir.join("latest.json.sig"), signature.as_bytes());
    cli::run(&verify_args).expect("legacy signed feed");
    let report = verify_feed(&VerifyFeedOptions {
        feed_dir: out_dir,
        expected_id: id.into(),
        expected_public_key: public,
        channel: Channel::Stable,
        assets_dir: None,
        require_platforms: vec![],
        expected_version: Some(ver.into()),
        package_roots: vec![],
    })
    .unwrap();
    assert_eq!(report.build, None);
    assert_eq!(report.commit_sha, None);
    assert_eq!(report.release_page, None);
}

#[test]
fn extra_edge_cases_lockfiles_inventory_macos_tar_traversal_and_redacted_debug() {
    let tmp = TempDir::new("edge");
    let (secret, public) = test_keypair(99);

    // 1. BuildManifestOptions Debug must redact secret_key.
    let opts = BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: "27.1.0".into(),
        channel: Channel::Stable,
        base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0".into(),
        notes_path: tmp.path().join("en.md"),
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec![],
        out_dir: tmp.path().join("out"),
        expected_build: 7,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    };
    let debug_text = format!("{opts:?}");
    assert!(!debug_text.contains(&secret));
    assert!(debug_text.contains("<redacted>"));

    // 2. Reject stale nsh.lock, stale Cargo.lock, and missing `=` in nsh.json dependency.
    let repo = tmp.path().join("repo");
    create_synthetic_repo(
        &repo,
        "27.1.0",
        5,
        "26.12.0-beta.2",
        "## [27.1.0]\n- Release.\n",
        "## [27.1.0]\n- 发布。\n",
    );
    let orig_nsh_lock = fs::read_to_string(repo.join("nsh.lock")).expect("nsh.lock");
    write_file(
        &repo.join("nsh.lock"),
        orig_nsh_lock.replace("27.1.0", "26.12.0-beta.2").as_bytes(),
    );
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Stable),
            expected_version: None,
            previous_version: None,
            previous_build: None,
            require_notes: true,
            allow_unreleased: false,
            out_notes_dir: None,
        })
        .is_err()
    );
    write_file(&repo.join("nsh.lock"), orig_nsh_lock.as_bytes());

    let orig_cargo_lock = fs::read_to_string(repo.join("Cargo.lock")).expect("Cargo.lock");
    write_file(
        &repo.join("Cargo.lock"),
        orig_cargo_lock
            .replacen("27.1.0", "26.12.0-beta.2", 1)
            .as_bytes(),
    );
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo.clone(),
            channel: Some(Channel::Stable),
            expected_version: None,
            previous_version: None,
            previous_build: None,
            require_notes: true,
            allow_unreleased: false,
            out_notes_dir: None,
        })
        .is_err()
    );
    write_file(&repo.join("Cargo.lock"), orig_cargo_lock.as_bytes());

    let orig_nsh_json = fs::read_to_string(repo.join("nsh.json")).expect("nsh.json");
    write_file(
        &repo.join("nsh.json"),
        orig_nsh_json.replace("=27.1.0", "27.1.0").as_bytes(),
    );
    assert!(
        check_inputs(&CheckInputsOptions {
            repo_root: repo,
            channel: Some(Channel::Stable),
            expected_version: None,
            previous_version: None,
            previous_build: None,
            require_notes: true,
            allow_unreleased: false,
            out_notes_dir: None,
        })
        .is_err()
    );

    // 3. Wrong platform key or incomplete file list in standalone-inventory.json must fail.
    let mut win_files = base_package_files(
        Platform::WindowsX86_64,
        "dev.dangovr.dangofbt",
        "27.1.0",
        5,
        Some(&public),
        true,
    );
    let wrong_plat_inv = serde_json::from_slice::<StandaloneInventory>(
        &win_files["nsh/assets/standalone-inventory.json"].0,
    )
    .expect("parse inv");
    let mut bad_plat = wrong_plat_inv.clone();
    bad_plat.platform = "linux-x86_64".into();
    win_files.insert(
        "nsh/assets/standalone-inventory.json".into(),
        (serde_json::to_vec(&bad_plat).expect("ser"), 0o644),
    );
    let bad_plat_zip = tmp.path().join("bad-plat.zip");
    write_zip(&bad_plat_zip, "DangoFBT", &win_files, &[]);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: bad_plat_zip,
            platform: Platform::WindowsX86_64,
            expected_id: "dev.dangovr.dangofbt".into(),
            expected_version: "27.1.0".into(),
            expected_build: Some(5),
            expected_public_key: Some(public.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    let mut incomplete_inv = wrong_plat_inv;
    incomplete_inv.files.retain(|f| f != "overlay.js");
    win_files.insert(
        "nsh/assets/standalone-inventory.json".into(),
        (serde_json::to_vec(&incomplete_inv).expect("ser"), 0o644),
    );
    let bad_cov_zip = tmp.path().join("bad-cov.zip");
    write_zip(&bad_cov_zip, "DangoFBT", &win_files, &[]);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: bad_cov_zip,
            platform: Platform::WindowsX86_64,
            expected_id: "dev.dangovr.dangofbt".into(),
            expected_version: "27.1.0".into(),
            expected_build: Some(5),
            expected_public_key: Some(public.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    // 4. Valid macOS .app archive inspection.
    let mac_files = base_package_files(
        Platform::MacosAarch64,
        "dev.dangovr.dangofbt",
        "27.1.0",
        5,
        Some(&public),
        false,
    );
    let mac_zip = tmp.path().join("DangoFBT-27.1.0-macos-aarch64.zip");
    write_zip(&mac_zip, "DangoFBT.app", &mac_files, &[]);
    let mac_rep = inspect_archive(&InspectArchiveOptions {
        path: mac_zip,
        platform: Platform::MacosAarch64,
        expected_id: "dev.dangovr.dangofbt".into(),
        expected_version: "27.1.0".into(),
        expected_build: Some(5),
        expected_public_key: Some(public.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("valid macos app archive");
    assert_eq!(mac_rep.root_name.as_deref(), Some("DangoFBT.app"));
    assert!(mac_rep.has_updater);

    // 5. Duplicate platform keys in build-manifest (asset + link on android) must fail.
    let notes_en = tmp.path().join("en.md");
    write_file(&notes_en, b"- Notes\n");
    let apk = tmp.path().join("DangoFBT-27.1.0-android.apk");
    write_file(&apk, b"PK-apk");
    assert!(
        build_manifest(&BuildManifestOptions {
            id: "dev.dangovr.dangofbt".into(),
            version: "27.1.0".into(),
            channel: Channel::Stable,
            base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0".into(),
            notes_path: notes_en,
            localized_notes: vec![],
            assets: vec![("android".into(), apk)],
            links: vec![(
                "android".into(),
                "https://updates.dangovr.dev/dangofbt/releases/v27.1.0/DangoFBT-27.1.0-android.apk"
                    .into(),
            )],
            secret_key: secret,
            expected_public_key: public,
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("dup-plat"),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );
}

#[test]
fn unix_app_json_without_build_matches_real_nsh_output() {
    let tmp = TempDir::new("unix-no-build");
    let (_, pk) = test_keypair(51);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 10;

    // `nsh package` omits "build" from the Linux archive's nsh/app.json.
    let mut linux_files =
        base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pk), true);
    let nsh_shaped_app_json = serde_json::to_vec_pretty(&json!({
        "name": "DangoFBT",
        "id": id,
        "version": ver,
        "appearance": "dark",
        "singleInstance": true,
    }))
    .expect("app.json without build");
    linux_files.insert("nsh/app.json".into(), (nsh_shaped_app_json.clone(), 0o644));

    let linux_tar = tmp.path().join("DangoFBT-27.1.0-linux-x86_64.tar.gz");
    write_tar_gz(&linux_tar, "DangoFBT", &linux_files);
    let rep = inspect_archive(&InspectArchiveOptions {
        path: linux_tar,
        platform: Platform::LinuxX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("real NSH Linux app.json without build should pass");
    assert_eq!(rep.build, build);

    // macOS .app ZIP where Contents/Resources/nsh/app.json also omits "build".
    let mut mac_files =
        base_package_files(Platform::MacosAarch64, id, ver, build, Some(&pk), false);
    mac_files.insert(
        "Contents/Resources/nsh/app.json".into(),
        (nsh_shaped_app_json.clone(), 0o644),
    );
    let mac_zip = tmp.path().join("DangoFBT-27.1.0-macos-aarch64.zip");
    write_zip(&mac_zip, "DangoFBT.app", &mac_files, &[]);
    let mac_rep = inspect_archive(&InspectArchiveOptions {
        path: mac_zip,
        platform: Platform::MacosAarch64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("real NSH macOS app.json without build should pass");
    assert_eq!(mac_rep.build, build);

    // Windows ZIP MUST still require integer "build" in nsh/app.json.
    let mut win_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    win_files.insert("nsh/app.json".into(), (nsh_shaped_app_json, 0o644));
    let win_zip = tmp.path().join("win-missing-build.zip");
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: win_zip,
            platform: Platform::WindowsX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );
}

#[test]
fn inspect_archive_rejects_zip_symlinks_and_tar_links_or_special_entries() {
    let tmp = TempDir::new("links");
    let (_, pk) = test_keypair(55);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 11;

    // 1. ZIP containing a Unix symlink entry (mode 0o120777).
    let win_files = base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    let symlink_zip = tmp.path().join("zip-symlink.zip");
    {
        let file = File::create(&symlink_zip).expect("create zip");
        let mut writer = ZipWriter::new(file);
        for (rel, (bytes, mode)) in &win_files {
            writer
                .start_file(
                    format!("DangoFBT/{rel}"),
                    SimpleFileOptions::default().unix_permissions(*mode),
                )
                .expect("zip entry");
            writer.write_all(bytes).expect("write");
        }
        writer
            .add_symlink(
                "DangoFBT/evil-link",
                "/etc/passwd",
                SimpleFileOptions::default(),
            )
            .expect("symlink entry");
        writer.finish().expect("finish zip");
    }
    let err = inspect_archive(&InspectArchiveOptions {
        path: symlink_zip,
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect_err("ZIP symlink must be rejected");
    assert!(err.to_string().contains("symlink"));

    // 2. tar.gz containing a symlink, hardlink, or FIFO.
    let linux_files = base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pk), true);
    for (kind_name, entry_type) in [
        ("symlink", tar::EntryType::Symlink),
        ("hardlink", tar::EntryType::Link),
        ("fifo", tar::EntryType::Fifo),
    ] {
        let tar_path = tmp.path().join(format!("linux-{kind_name}.tar.gz"));
        {
            let file = File::create(&tar_path).expect("create tar.gz");
            let enc = GzEncoder::new(file, Compression::default());
            let mut builder = TarBuilder::new(enc);
            for (rel, (bytes, mode)) in &linux_files {
                let mut h = TarHeader::new_gnu();
                h.set_size(bytes.len() as u64);
                h.set_mode(*mode);
                h.set_cksum();
                builder
                    .append_data(&mut h, format!("DangoFBT/{rel}"), bytes.as_slice())
                    .expect("tar file");
            }
            let mut special = TarHeader::new_gnu();
            special.set_entry_type(entry_type);
            special.set_size(0);
            special.set_mode(0o777);
            if matches!(entry_type, tar::EntryType::Symlink | tar::EntryType::Link) {
                special
                    .set_link_name("DangoFBT/DangoFBT")
                    .expect("link name");
            }
            special.set_cksum();
            builder
                .append_data(&mut special, format!("DangoFBT/bad-{kind_name}"), &[][..])
                .expect("append special");
            builder
                .into_inner()
                .expect("finish tar")
                .finish()
                .expect("finish gz");
        }
        assert!(
            inspect_archive(&InspectArchiveOptions {
                path: tar_path,
                platform: Platform::LinuxX86_64,
                expected_id: id.into(),
                expected_version: ver.into(),
                expected_build: Some(build),
                expected_public_key: Some(pk.clone()),
                managed: false,
                require_updater: true,
                app_name: "DangoFBT".into(),
            })
            .is_err(),
            "tar {kind_name} must be rejected"
        );
    }
}

#[test]
fn desktop_link_and_invalid_desktop_digests_are_rejected() {
    let tmp = TempDir::new("desktop-links");
    let (secret, public) = test_keypair(61);
    let notes_en = tmp.path().join("en.md");
    write_file(&notes_en, b"- Notes\n");

    // 1. build_manifest rejects --link for every desktop platform.
    for desktop in [
        "windows-x86_64",
        "windows-x86_64-setup",
        "linux-x86_64",
        "macos-aarch64",
        "macos-x86_64",
    ] {
        let err = build_manifest(&BuildManifestOptions {
            id: "dev.dangovr.dangofbt".into(),
            version: "27.1.0".into(),
            channel: Channel::Stable,
            base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0".into(),
            notes_path: notes_en.clone(),
            localized_notes: vec![],
            assets: vec![],
            links: vec![(
                desktop.into(),
                "https://updates.dangovr.dev/dangofbt/releases/v27.1.0/file.zip".into(),
            )],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join(format!("link-{desktop}")),
            expected_build: 7,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .expect_err("desktop --link must fail");
        assert!(err.to_string().contains("mobile/store"));
    }

    // 2. verify_feed rejects signed manifests with link-only desktop entry, invalid sha256, or size=0.
    let bad_manifests = [
        (
            "link-only-desktop",
            json!({
                "id": "dev.dangovr.dangofbt",
                "version": "27.1.0",
                "notes": "Release",
                "platforms": {
                    "windows-x86_64": {
                        "url": "https://updates.dangovr.dev/dangofbt/releases/v27.1.0/DangoFBT-27.1.0-windows-x86_64.zip"
                    }
                }
            }),
        ),
        (
            "bad-sha256",
            json!({
                "id": "dev.dangovr.dangofbt",
                "version": "27.1.0",
                "notes": "Release",
                "platforms": {
                    "windows-x86_64": {
                        "url": "https://updates.dangovr.dev/dangofbt/releases/v27.1.0/DangoFBT-27.1.0-windows-x86_64.zip",
                        "sha256": "not-a-64-char-hex-digest",
                        "size": 1024
                    }
                }
            }),
        ),
        (
            "zero-size",
            json!({
                "id": "dev.dangovr.dangofbt",
                "version": "27.1.0",
                "notes": "Release",
                "platforms": {
                    "linux-x86_64": {
                        "url": "https://updates.dangovr.dev/dangofbt/releases/v27.1.0/DangoFBT-27.1.0-linux-x86_64.tar.gz",
                        "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                        "size": 0
                    }
                }
            }),
        ),
    ];

    for (label, doc) in bad_manifests {
        let dir = tmp.path().join(label);
        fs::create_dir_all(&dir).expect("dir");
        let bytes = serde_json::to_vec_pretty(&doc).expect("json");
        let sig = nsh_updater::sign(&secret, &bytes).expect("sign");
        write_file(&dir.join("latest.json"), &bytes);
        write_file(&dir.join("latest.json.sig"), sig.as_bytes());
        assert!(
            verify_feed(&VerifyFeedOptions {
                feed_dir: dir,
                expected_id: "dev.dangovr.dangofbt".into(),
                expected_public_key: public.clone(),
                channel: Channel::Stable,
                assets_dir: None,
                require_platforms: vec![],
                expected_version: None,
                package_roots: vec![],
            })
            .is_err(),
            "verify_feed must reject {label}"
        );
    }
}

#[test]
fn planned_key_rotation_bridge_release_with_embedded_public_key() {
    let tmp = TempDir::new("key-rotation");
    let (old_secret, old_pub) = test_keypair(71);
    let (_, new_pub) = test_keypair(72);
    let (_, third_pub) = test_keypair(73);

    let id = "dev.dangovr.dangofbt";
    let ver = "27.2.0";
    let build = 12;

    // Archive embeds the NEW public key while manifest is signed by the OLD key.
    let win_files = base_package_files(
        Platform::WindowsX86_64,
        id,
        ver,
        build,
        Some(&new_pub),
        true,
    );
    let win_zip = tmp
        .path()
        .join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);
    let notes_en = tmp.path().join("en.md");
    write_file(
        &notes_en,
        b"- Planned signing key rotation bridge release.\n",
    );

    // Succeeds when --embedded-public-key matches the successor key in the archive.
    let out_ok = tmp.path().join("bridge-ok");
    let built = build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Stable,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ver}"),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64".into(), win_zip.clone())],
        links: vec![],
        secret_key: old_secret.clone(),
        expected_public_key: old_pub.clone(),
        embedded_public_key: Some(new_pub),
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: out_ok.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("bridge release should succeed");
    assert_eq!(built.platforms, vec!["windows-x86_64"]);

    // Manifest is verified by the OLD key (trusted by currently installed clients).
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: out_ok,
            expected_id: id.into(),
            expected_public_key: old_pub.clone(),
            channel: Channel::Stable,
            assets_dir: None,
            require_platforms: vec!["windows-x86_64".into()],
            expected_version: Some(ver.into()),
            package_roots: vec![],
        })
        .is_ok()
    );

    // Fails when --embedded-public-key does not match the archive's embedded key.
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Stable,
            base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ver}"),
            notes_path: notes_en,
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), win_zip)],
            links: vec![],
            secret_key: old_secret,
            expected_public_key: old_pub,
            embedded_public_key: Some(third_pub),
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("bridge-bad"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );
}

fn live_manifest(id: &str, version: &str, build: u64) -> Vec<u8> {
    let mut manifest = json!({
        "id": id, "version": version, "platforms": {},
        "build": build, "commitSha": SOURCE_SHA,
    });
    if version.contains("-main.") {
        let base = format!("https://example.org/releases/v{version}");
        manifest["releasePage"] = json!(format!("{base}/index.html"));
        manifest["platforms"]["windows-x86_64-setup"] = json!({
            "url": format!("{base}/setup.exe"), "size": 5, "sha256": "a".repeat(64)
        });
    }
    serde_json::to_vec(&manifest).unwrap()
}

#[test]
fn signed_previews_require_a_matching_build_and_source_before_promotion() {
    let tmp = TempDir::new("preview-feed");
    let (secret, public) = test_keypair(32);
    let id = "dev.dangovr.dangofbt";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"Preview notes");
    let version = "27.1.0-main.21";
    let setup = tmp.path().join("setup.exe");
    write_file(&setup, b"setup");
    let base = |version: &str| format!("https://example.org/releases/v{version}");
    let mut candidate = BuildManifestOptions {
        id: id.into(),
        version: version.into(),
        channel: Channel::Nightly,
        base_url: format!("{}/", base(version)),
        notes_path: notes,
        localized_notes: vec![],
        assets: vec![("windows-x86_64-setup".into(), setup)],
        links: vec![("android".into(), "https://example.org/test.apk".into())],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["android".into()],
        out_dir: tmp.path().join("candidate"),
        expected_build: 20,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    };
    assert!(build_manifest(&candidate).is_err());
    candidate.expected_build = 21;
    for base_url in [
        base("27.1.0-main.20"),
        "https://example.org/releases".into(),
        format!("https://github.com/DangoVR/DangoFBT/releases/v{version}"),
    ] {
        assert!(
            build_manifest(&BuildManifestOptions {
                base_url,
                ..candidate.clone()
            })
            .is_err()
        );
    }
    let page = "https://example.org/releases/v27.1.0-main.21/index.html";
    let github = format!("https://github.com/DangoVR/DangoFBT/releases/tag/v{version}");
    for release_page in [github.clone(), page.replace("example.org", "other.org")] {
        assert!(
            build_manifest(&BuildManifestOptions {
                release_page: Some(release_page),
                ..candidate.clone()
            })
            .is_err()
        );
    }
    build_manifest(&BuildManifestOptions {
        release_page: Some(page.into()),
        ..candidate.clone()
    })
    .unwrap();
    let built = build_manifest(&candidate).unwrap();
    let verify = VerifyFeedOptions {
        feed_dir: candidate.out_dir.clone(),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: None,
        require_platforms: vec!["android".into()],
        expected_version: Some(version.into()),
        package_roots: vec![],
    };
    let report = verify_feed(&verify).unwrap();
    assert_eq!(report.build, Some(21));
    assert_eq!(report.commit_sha.as_deref(), Some(SOURCE_SHA));
    assert_eq!(report.release_page.as_deref(), Some(page));
    assert!(
        verify_feed(&VerifyFeedOptions {
            channel: Channel::Beta,
            ..verify.clone()
        })
        .is_err()
    );

    let bytes = fs::read(&built.manifest_path).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    for channel in ["nightly", "beta"] {
        manifest["channel"] = json!(channel);
        let body = serde_json::to_vec(&manifest).unwrap();
        write_file(&built.manifest_path, &body);
        write_file(
            &built.signature_path,
            nsh_updater::sign(&secret, &body).unwrap().as_bytes(),
        );
        assert_eq!(verify_feed(&verify).is_ok(), channel == "nightly");
    }
    manifest.as_object_mut().unwrap().remove("channel");
    for wrong_page in [
        json!(github),
        json!(page.replace("example.org", "other.org")),
        json!(page.replace("main.21", "main.22")),
        serde_json::Value::Null,
    ] {
        manifest["releasePage"] = wrong_page;
        let invalid = serde_json::to_vec(&manifest).unwrap();
        write_file(&built.manifest_path, &invalid);
        write_file(
            &built.signature_path,
            nsh_updater::sign(&secret, &invalid).unwrap().as_bytes(),
        );
        assert!(verify_feed(&verify).is_err());
    }
    manifest["releasePage"] = json!(page);
    manifest["build"] = json!(22);
    for with_identity in [true, false] {
        if !with_identity {
            manifest.as_object_mut().unwrap().remove("build");
            manifest.as_object_mut().unwrap().remove("commitSha");
        }
        let invalid = serde_json::to_vec(&manifest).unwrap();
        write_file(&built.manifest_path, &invalid);
        write_file(
            &built.signature_path,
            nsh_updater::sign(&secret, &invalid).unwrap().as_bytes(),
        );
        assert!(verify_feed(&verify).is_err());
    }
    write_file(&built.manifest_path, &bytes);
    assert!(verify_feed(&verify).is_err());

    let live_nightly = tmp.path().join("nightly.json");
    let live_beta = tmp.path().join("beta.json");
    let live = |path: &Path, version: &str, build: u64| {
        let body = live_manifest(id, version, build);
        write_file(path, &body);
        write_file(
            &path.with_added_extension("sig"),
            nsh_updater::sign(&secret, &body).unwrap().as_bytes(),
        );
    };
    let mut promotion = CheckPromotionOptions {
        candidate_feed_dir: candidate.out_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public,
        channel: Channel::Nightly,
        require_platforms: vec!["android".into()],
        candidate_build: None,
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(live_beta.clone()),
        live_beta_build: None,
        live_nightly_manifest: Some(live_nightly.clone()),
        live_nightly_build: None,
        package_roots: vec![],
    };
    live(&live_nightly, "26.12.0-main.20", 20);
    live(&live_beta, "26.12.0-beta.9", 19);
    assert!(check_promotion(&promotion).is_err());
    build_manifest(&candidate).unwrap();
    check_promotion(&promotion).unwrap();
    live(&live_nightly, "27.1.0-main.20", 20);
    check_promotion(&promotion).unwrap();
    let mut old_beta: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    old_beta["version"] = json!("27.1.0-beta.9");
    old_beta.as_object_mut().unwrap().remove("build");
    old_beta.as_object_mut().unwrap().remove("commitSha");
    old_beta.as_object_mut().unwrap().remove("releasePage");
    let old_bytes = serde_json::to_vec(&old_beta).unwrap();
    let beta_dir = tmp.path().join("old-beta");
    let beta_file = beta_dir.join("latest.json");
    write_file(&beta_file, &old_bytes);
    write_file(
        &beta_file.with_added_extension("sig"),
        nsh_updater::sign(&secret, &old_bytes).unwrap().as_bytes(),
    );
    let old = verify_feed(&VerifyFeedOptions {
        channel: Channel::Beta,
        expected_version: Some("27.1.0-beta.9".into()),
        feed_dir: beta_dir.clone(),
        ..verify.clone()
    })
    .unwrap();
    assert_eq!((old.build, old.commit_sha), (None, None));
    let mut first = CheckPromotionOptions {
        live_beta_manifest: Some(beta_file),
        live_nightly_manifest: None,
        channel: Channel::Beta,
        ..promotion.clone()
    };
    build_manifest(&BuildManifestOptions {
        channel: Channel::Beta,
        version: "27.1.0-beta.10".into(),
        ..candidate.clone()
    })
    .unwrap();
    assert!(check_promotion(&first).is_err());
    first.live_beta_build = Some(20);
    check_promotion(&first).unwrap();
    first.live_beta_build = Some(21);
    assert!(check_promotion(&first).is_err());
    first.candidate_feed_dir = beta_dir;
    first.candidate_build = Some(22);
    first.live_beta_manifest = None;
    assert!(check_promotion(&first).is_err());
    build_manifest(&candidate).unwrap();
    live(&live_nightly, version, 21);
    assert!(check_promotion(&promotion).is_err());
    let other_sha = "abcdef0123456789abcdef0123456789abcdef01";
    live(&live_beta, "27.1.0-beta.10", 22);
    candidate.version = "27.1.0-main.22".into();
    candidate.base_url = base(&candidate.version);
    candidate.expected_build = 22;
    // Different source commit cannot reuse live beta's build 22.
    candidate.commit_sha = other_sha.into();
    build_manifest(&candidate).unwrap();
    assert!(check_promotion(&promotion).is_err());
    // Exact same SemVer core and source commit permits paired beta + nightly equal-build promotion.
    candidate.commit_sha = SOURCE_SHA.into();
    build_manifest(&candidate).unwrap();
    check_promotion(&promotion).unwrap();
    candidate.expected_build = 23;
    candidate.version = "27.1.0-main.23".into();
    candidate.base_url = base(&candidate.version);
    build_manifest(&candidate).unwrap();
    check_promotion(&promotion).unwrap();
    live(&live_nightly, &candidate.version, 23);
    candidate.version = "27.1.0-main.24".into();
    candidate.base_url = base(&candidate.version);
    candidate.expected_build = 24;
    build_manifest(&candidate).unwrap();
    check_promotion(&promotion).unwrap();
    live(&live_nightly, "27.1.0-main.23", 22);
    assert!(check_promotion(&promotion).is_err());
    live(&live_nightly, &candidate.version, 24);
    promotion.channel = Channel::Beta;
    candidate.channel = Channel::Beta;
    candidate.version = "27.1.0-beta.10".into();
    candidate.expected_build = 25;
    live(&live_beta, "27.1.0-beta.9", 22);
    build_manifest(&candidate).unwrap();
    check_promotion(&promotion).unwrap();
    live(&live_beta, "27.1.0-beta.10", 22);
    assert!(check_promotion(&promotion).is_err());

    for (channel, next) in [
        (Channel::Beta, "27.1.0-beta.11"),
        (Channel::Stable, "27.1.0"),
    ] {
        promotion.channel = channel;
        candidate.channel = channel;
        candidate.version = next.into();
        candidate.expected_build = 24;
        // Different source commit (or stable channel) must not reuse nightly build 24.
        candidate.commit_sha = other_sha.into();
        build_manifest(&candidate).unwrap();
        assert!(check_promotion(&promotion).is_err());
        candidate.commit_sha = SOURCE_SHA.into();
        if channel == Channel::Stable {
            build_manifest(&candidate).unwrap();
            assert!(check_promotion(&promotion).is_err());
        }
        candidate.expected_build = 25;
        build_manifest(&candidate).unwrap();
        let promoted = check_promotion(&promotion).unwrap();
        assert_eq!(promoted.advance_beta, channel == Channel::Stable);
    }

    let stable = tmp.path().join("stable.json");
    promotion.live_stable_manifest = Some(stable.clone());
    let copy_feed = |path: &Path| {
        fs::copy(&built.manifest_path, path).unwrap();
        fs::copy(&built.signature_path, path.with_added_extension("sig")).unwrap();
    };
    copy_feed(&stable);
    let after_stable = check_promotion(&promotion).unwrap();
    assert!(after_stable.advance_beta);
    copy_feed(&live_beta);
    assert!(!check_promotion(&promotion).unwrap().advance_beta);
    copy_feed(&live_nightly);
    assert!(check_promotion(&promotion).is_err());

    live(&live_nightly, "27.1.1-main.26", 26);
    assert!(!check_promotion(&promotion).unwrap().advance_beta);
    write_file(&candidate.notes_path, b"Changed after first promotion");
    build_manifest(&candidate).unwrap();
    promotion.live_stable_manifest = None;
    promotion.live_nightly_manifest = None;
    assert!(check_promotion(&promotion).is_err());
}

#[test]
fn check_promotion_enforces_monotonicity_and_advances_beta_on_newer_stable() {
    let tmp = TempDir::new("promotion");
    let (secret, public) = test_keypair(81);
    let id = "dev.dangovr.dangofbt";
    let notes_en = tmp.path().join("en.md");
    write_file(&notes_en, b"- Release.\n");
    let setup = tmp.path().join("DangoFBT-27.1.0-windows-x86_64-setup.exe");
    write_file(&setup, b"MZ-setup-payload");

    let cand_dir = tmp.path().join("cand");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0".into(),
        channel: Channel::Stable,
        base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0".into(),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64-setup".into(), setup)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64-setup".into()],
        out_dir: cand_dir.clone(),
        expected_build: 15,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build candidate");

    let live_dir = tmp.path().join("live");
    fs::create_dir(&live_dir).unwrap();
    let live_path = live_dir.join("latest.json");
    let promo = CheckPromotionOptions {
        candidate_feed_dir: cand_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Stable,
        require_platforms: vec![],
        candidate_build: None,
        live_stable_manifest: Some(live_path.clone()),
        live_stable_build: Some(1),
        live_beta_manifest: None,
        live_beta_build: None,
        live_nightly_manifest: None,
        live_nightly_build: None,
        package_roots: vec![],
    };
    for build in [14, 15] {
        let live = serde_json::to_vec(&json!({
            "id": id, "version": "26.12.0", "platforms": {},
            "commitSha": SOURCE_SHA, "build": build
        }))
        .unwrap();
        write_file(&live_path, &live);
        assert!(check_promotion(&promo).is_err());
        let sig = nsh_updater::sign(&secret, &live).unwrap();
        write_file(&live_dir.join("latest.json.sig"), sig.as_bytes());
        assert_eq!(check_promotion(&promo).is_ok(), build < 15);
    }

    let live_stable_old = tmp.path().join("live-stable.json");
    let live_beta_old = tmp.path().join("live-beta-old.json");
    let live_beta_newer = tmp.path().join("live-beta-newer.json");
    write_file(
        &live_stable_old,
        br#"{"id":"dev.dangovr.dangofbt","version":"26.12.0","platforms":{}}"#,
    );
    write_file(
        &live_beta_old,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.1.0-beta.3","platforms":{}}"#,
    );
    write_file(
        &live_beta_newer,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.2.0-beta.1","platforms":{}}"#,
    );

    let main_feed = |core: &str, build: u64| {
        let path = tmp.path().join(format!("live-{core}-main.{build}.json"));
        let bytes = live_manifest(id, &format!("{core}-main.{build}"), build);
        write_file(&path, &bytes);
        write_file(
            &path.with_added_extension("sig"),
            nsh_updater::sign(&secret, &bytes).unwrap().as_bytes(),
        );
        path
    };
    let live_nightly_old = main_feed("27.1.0", 14);
    let live_nightly_newer = main_feed("27.2.0", 14);

    // A stable release advances an older beta on its core.
    let rep = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: cand_dir.clone(),
        candidate_assets_dir: Some(tmp.path().to_path_buf()),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Stable,
        require_platforms: vec!["windows-x86_64-setup".into()],
        candidate_build: Some(15),
        live_stable_manifest: Some(live_stable_old.clone()),
        live_stable_build: Some(10),
        live_beta_manifest: Some(live_beta_old.clone()),
        live_beta_build: Some(14),
        live_nightly_manifest: Some(live_nightly_old.clone()),
        live_nightly_build: Some(14),
        package_roots: vec![],
    })
    .expect("stable newer than live stable, beta, and nightly passes");
    assert!(rep.advance_beta);

    // 2. Stable older than live beta / live nightly does NOT overwrite newer prerelease feeds.
    let rep2 = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: cand_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Stable,
        require_platforms: vec!["windows-x86_64-setup".into()],
        candidate_build: Some(15),
        live_stable_manifest: Some(live_stable_old.clone()),
        live_stable_build: Some(10),
        live_beta_manifest: Some(live_beta_newer),
        live_beta_build: Some(13),
        live_nightly_manifest: Some(live_nightly_newer),
        live_nightly_build: Some(14),
        package_roots: vec![],
    })
    .expect("stable newer than live stable passes without downgrading newer beta/nightly");
    assert!(!rep2.advance_beta);

    // 3. Reject non-increasing build number against live stable.
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Stable,
            require_platforms: vec![],
            candidate_build: None,
            live_stable_manifest: Some(live_stable_old),
            live_stable_build: Some(15),
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err()
    );

    // 4. Reject reusing version already live on stable.
    let live_stable_same = tmp.path().join("live-stable-same.json");
    write_file(
        &live_stable_same,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.1.0","platforms":{}}"#,
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Stable,
            require_platforms: vec![],
            candidate_build: Some(15),
            live_stable_manifest: Some(live_stable_same),
            live_stable_build: Some(15),
            live_beta_manifest: Some(live_beta_old.clone()),
            live_beta_build: Some(14),
            live_nightly_manifest: Some(live_nightly_old.clone()),
            live_nightly_build: Some(14),
            package_roots: vec![],
        })
        .is_err()
    );

    let rep_no_nightly = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: cand_dir,
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Stable,
        require_platforms: vec![],
        candidate_build: Some(15),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(live_beta_old),
        live_beta_build: Some(14),
        live_nightly_manifest: None,
        live_nightly_build: None,
        package_roots: vec![],
    })
    .expect("unpublished nightly stays unpublished");
    assert!(rep_no_nightly.advance_beta);

    // Beta never advances nightly but must exceed its build.
    let beta_cand_dir = tmp.path().join("beta-cand");
    let beta_setup = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.4-windows-x86_64-setup.exe");
    write_file(&beta_setup, b"setup-beta-4");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-beta.4".into(),
        channel: Channel::Beta,
        base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-beta.4".into(),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64-setup".into(), beta_setup)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64-setup".into()],
        out_dir: beta_cand_dir.clone(),
        expected_build: 16,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .unwrap();

    let live_beta_prev = tmp.path().join("live-beta-prev.json");
    write_file(
        &live_beta_prev,
        br#"{"id":"dev.dangovr.dangofbt","version":"26.12.0-beta.3","platforms":{}}"#,
    );
    let live_nightly_older = main_feed("26.12.0", 12);

    let rep_beta_no_nightly = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: beta_cand_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Beta,
        require_platforms: vec![],
        candidate_build: Some(16),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(live_beta_prev.clone()),
        live_beta_build: Some(10),
        live_nightly_manifest: None,
        live_nightly_build: None,
        package_roots: vec![],
    })
    .expect("beta with unpublished nightly leaves nightly unpublished");
    assert!(!rep_beta_no_nightly.advance_beta);

    // Beta never advances a live main preview.
    let rep_beta_no_cascade = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: beta_cand_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Beta,
        require_platforms: vec![],
        candidate_build: Some(16),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(live_beta_prev.clone()),
        live_beta_build: Some(10),
        live_nightly_manifest: Some(live_nightly_older.clone()),
        live_nightly_build: Some(12),
        package_roots: vec![],
    })
    .expect("beta newer than live nightly passes without cascading");
    assert!(!rep_beta_no_cascade.advance_beta);

    // A new beta cannot reuse or regress the global build.
    for (core, nightly_build) in [
        ("26.12.0", 16),
        ("26.12.0", 20),
        ("27.1.0", 18),
        ("27.2.0", 30),
    ] {
        let outcome = check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: beta_cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Beta,
            require_platforms: vec![],
            candidate_build: Some(16),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(live_beta_prev.clone()),
            live_beta_build: Some(10),
            live_nightly_manifest: Some(main_feed(core, nightly_build)),
            live_nightly_build: None,
            package_roots: vec![],
        });
        assert!(outcome.is_err(), "{core}-main.{nightly_build}");
    }

    // 7. Direct Channel::Nightly promotion validates version & build against all three live channels.
    let nightly_cand_dir = tmp.path().join("nightly-cand");
    let nightly_setup = tmp
        .path()
        .join("DangoFBT-27.1.0-main.20-windows-x86_64-setup.exe");
    write_file(&nightly_setup, b"setup-main-20");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-main.20".into(),
        channel: Channel::Nightly,
        base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-main.20".into(),
        notes_path: notes_en,
        localized_notes: vec![],
        assets: vec![("windows-x86_64-setup".into(), nightly_setup)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64-setup".into()],
        out_dir: nightly_cand_dir.clone(),
        expected_build: 20,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .unwrap();

    let live_stable_prev = tmp.path().join("live-stable-prev.json");
    write_file(
        &live_stable_prev,
        br#"{"id":"dev.dangovr.dangofbt","version":"26.12.0","platforms":{}}"#,
    );
    let rep_nightly_ok = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: nightly_cand_dir.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        require_platforms: vec![],
        candidate_build: Some(20),
        live_stable_manifest: Some(live_stable_prev.clone()),
        live_stable_build: Some(10),
        live_beta_manifest: Some(live_beta_prev.clone()),
        live_beta_build: Some(12),
        live_nightly_manifest: Some(main_feed("27.1.0", 19)),
        live_nightly_build: None,
        package_roots: vec![],
    })
    .expect("nightly strictly newer than stable, beta, and nightly passes");
    assert!(!rep_nightly_ok.advance_beta);

    // A stable core cannot be reopened by a preview.
    let live_stable_271 = tmp.path().join("live-stable-271.json");
    write_file(
        &live_stable_271,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.1.0","platforms":{}}"#,
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: nightly_cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: Some(live_stable_271),
            live_stable_build: Some(18),
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err()
    );

    // A new preview cannot move behind the live beta's calendar core.
    let live_beta_272 = tmp.path().join("live-beta-272.json");
    write_file(
        &live_beta_272,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.2.0-beta.1","platforms":{}}"#,
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: nightly_cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(live_beta_272),
            live_beta_build: Some(18),
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err()
    );

    // Nightly rejects equal AND strictly lower build against live nightly,
    // different-core live beta, or live stable.
    for (sb, bb, nb) in [
        (20, 12, 19),
        (21, 12, 19),
        (10, 20, 19),
        (10, 21, 19),
        (10, 12, 20),
        (10, 12, 21),
    ] {
        assert!(
            check_promotion(&CheckPromotionOptions {
                candidate_feed_dir: nightly_cand_dir.clone(),
                candidate_assets_dir: None,
                expected_id: id.into(),
                expected_public_key: public.clone(),
                channel: Channel::Nightly,
                require_platforms: vec![],
                candidate_build: Some(20),
                live_stable_manifest: Some(live_stable_prev.clone()),
                live_stable_build: Some(sb),
                live_beta_manifest: Some(live_beta_prev.clone()),
                live_beta_build: Some(bb),
                live_nightly_manifest: Some(main_feed("27.1.0", nb)),
                live_nightly_build: None,
                package_roots: vec![],
            })
            .is_err(),
            "nightly must reject candidate_build (20) <= live build ({sb}, {bb}, {nb})"
        );
    }

    let live_beta_same_core = tmp.path().join("live-beta-same-core.json");
    write_file(
        &live_beta_same_core,
        br#"{"id":"dev.dangovr.dangofbt","version":"27.1.0-beta.4","platforms":{}}"#,
    );
    for build in [19, 20, 21] {
        let result = check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: nightly_cand_dir.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(live_beta_same_core.clone()),
            live_beta_build: Some(build),
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        });
        assert_eq!(result.is_ok(), build < 20);
    }
}

#[test]
fn inspect_archive_supports_managed_windows_inno_driver_layout() {
    let tmp = TempDir::new("inno-managed");
    let (_, pk) = test_keypair(91);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 14;

    // Transform portable Windows layout into Inno Setup installed layout:
    // no standalone-inventory.json, drivers/current.txt -> drivers/build-abc123/dangofbt/...
    let portable = base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), false);
    let mut inno = BTreeMap::new();
    for (rel, val) in portable {
        if let Some(rest) = rel.strip_prefix("drivers/dangofbt/") {
            inno.insert(format!("drivers/build-abc123/dangofbt/{rest}"), val);
        } else {
            inno.insert(rel, val);
        }
    }
    inno.insert(
        "drivers/current.txt".into(),
        (b"build-abc123\r\n".to_vec(), 0o644),
    );
    inno.insert(
        "dangofbt-updater-helper.exe".into(),
        (b"MZ-helper".to_vec(), 0o755),
    );

    let inno_dir = tmp.path().join("inno-install");
    write_dir(&inno_dir, &inno);

    let rep = inspect_archive(&InspectArchiveOptions {
        path: inno_dir.clone(),
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: true,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("Inno-installed managed Windows dir should pass");
    assert!(!rep.has_standalone_inventory);
    assert!(rep.has_updater);
    assert_eq!(rep.build, build);

    // Must fail if drivers/current.txt points to a missing driver build directory.
    write_file(&inno_dir.join("drivers/current.txt"), b"build-missing\n");
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: inno_dir.clone(),
            platform: Platform::WindowsX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: true,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err()
    );

    // Must fail if drivers/current.txt tries path traversal or omits the `build-` prefix.
    for bad in [
        "../escape\n",
        "foo\n",
        "build-\n",
        "build-abc/def\n",
        "build-a..b\n",
    ] {
        write_file(&inno_dir.join("drivers/current.txt"), bad.as_bytes());
        assert!(
            inspect_archive(&InspectArchiveOptions {
                path: inno_dir.clone(),
                platform: Platform::WindowsX86_64,
                expected_id: id.into(),
                expected_version: ver.into(),
                expected_build: Some(build),
                expected_public_key: Some(pk.clone()),
                managed: true,
                require_updater: true,
                app_name: "DangoFBT".into(),
            })
            .is_err(),
            "invalid current.txt {bad:?} must be rejected"
        );
    }
}

#[test]
fn cli_help_is_only_recognized_as_sole_argument_never_after_value_flags() {
    // Top-level help is also only recognized as the sole argument.
    let top_help = cli::run(&["--help".into()]).expect("sole top-level --help");
    assert!(top_help.contains("USAGE:"));
    assert!(cli::run(&["--help".into(), "extra".into()]).is_err());
    assert!(cli::run(&["-h".into(), "extra".into()]).is_err());

    // Sole subcommand `--help` / `-h` returns usage text.
    let help = cli::run(&["inspect-archive".into(), "--help".into()]).expect("sole --help");
    assert!(help.contains("USAGE:"));
    let short_help = cli::run(&["check-inputs".into(), "-h".into()]).expect("sole -h");
    assert!(short_help.contains("USAGE:"));

    // `--expected-id --help` must NOT silently succeed with help text!
    let err = cli::run(&[
        "inspect-archive".into(),
        "--expected-id".into(),
        "--help".into(),
    ])
    .expect_err("--expected-id --help must not trigger help");
    assert!(err.to_string().contains("missing required option"));

    // Trailing `--help` after other arguments must also be rejected as unknown option.
    let err2 = cli::run(&[
        "verify-feed".into(),
        "--expected-id".into(),
        "dev.dangovr.dangofbt".into(),
        "--help".into(),
    ])
    .expect_err("trailing --help must not bypass validation");
    assert!(err2.to_string().contains("unknown option"));
}

fn write_zip_with_dirs(
    path: &Path,
    root: &str,
    dirs_before: &[&str],
    files: &BTreeMap<String, (Vec<u8>, u32)>,
    dirs_after: &[&str],
    extra_entries: &[(&str, &[u8])],
) {
    let file = File::create(path).expect("create zip");
    let mut writer = ZipWriter::new(file);
    let dir_opts = SimpleFileOptions::default().unix_permissions(0o755);
    for dir in dirs_before {
        writer.add_directory(*dir, dir_opts).expect("add zip dir");
    }
    for (rel, (bytes, mode)) in files {
        let opts = SimpleFileOptions::default().unix_permissions(*mode);
        writer
            .start_file(format!("{root}/{rel}"), opts)
            .expect("start zip file");
        writer.write_all(bytes).expect("write zip file");
    }
    for dir in dirs_after {
        writer.add_directory(*dir, dir_opts).expect("add zip dir");
    }
    for (raw_name, bytes) in extra_entries {
        let opts = SimpleFileOptions::default().unix_permissions(0o644);
        writer.start_file(*raw_name, opts).expect("start extra zip");
        writer.write_all(bytes).expect("write extra zip");
    }
    writer.finish().expect("finish zip");
}

fn write_tar_gz_with_dirs(
    path: &Path,
    root: &str,
    dirs_before: &[(&str, &[u8])],
    files: &BTreeMap<String, (Vec<u8>, u32)>,
    dirs_after: &[(&str, &[u8])],
) {
    let file = File::create(path).expect("create tar.gz");
    let enc = GzEncoder::new(file, Compression::default());
    let mut builder = TarBuilder::new(enc);
    for (dir, payload) in dirs_before {
        let mut header = TarHeader::new_gnu();
        header.set_entry_type(tar::EntryType::Directory);
        header.set_size(payload.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, dir, *payload)
            .expect("append dir entry");
    }
    for (rel, (bytes, mode)) in files {
        let mut header = TarHeader::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(*mode);
        header.set_cksum();
        builder
            .append_data(&mut header, format!("{root}/{rel}"), bytes.as_slice())
            .expect("append file entry");
    }
    for (dir, payload) in dirs_after {
        let mut header = TarHeader::new_gnu();
        header.set_entry_type(tar::EntryType::Directory);
        header.set_size(payload.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, dir, *payload)
            .expect("append dir entry");
    }
    builder
        .into_inner()
        .expect("finish tar")
        .finish()
        .expect("finish gz");
}

#[test]
fn inspect_archive_ignores_nested_directory_entries_in_zip_and_tar_gz() {
    let tmp = TempDir::new("nested-dirs");
    let (_, pk) = test_keypair(93);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 14;

    let inspect = |path: PathBuf, platform: Platform| {
        inspect_archive(&InspectArchiveOptions {
            path,
            platform,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .map_err(|e| e.to_string())
    };

    // 1. Linux .tar.gz with explicit root + nested directory entries (like GNU tar emits).
    let linux_files = base_package_files(Platform::LinuxX86_64, id, ver, build, Some(&pk), true);
    let tar_path = tmp.path().join("DangoFBT.tar.gz");
    write_tar_gz_with_dirs(
        &tar_path,
        "DangoFBT",
        &[
            ("DangoFBT/", &[]),
            ("DangoFBT/drivers/", &[]),
            ("DangoFBT/drivers/dangofbt/", &[]),
            ("DangoFBT/drivers/dangofbt/bin/", &[]),
            ("DangoFBT/drivers/dangofbt/bin/linux64/", &[]),
            ("DangoFBT/input/", &[]),
            ("DangoFBT/nsh/", &[]),
            ("DangoFBT/nsh/assets/", &[]),
        ],
        &linux_files,
        &[],
    );
    let linux_rep = inspect(tar_path, Platform::LinuxX86_64)
        .expect("tar.gz with explicit nested directory entries should pass");
    assert!(linux_rep.has_standalone_inventory);
    assert_eq!(linux_rep.file_count, linux_files.len());

    // 2. Windows .zip with explicit root + nested directory entries.
    let win_files = base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    let zip_path = tmp.path().join("DangoFBT.zip");
    write_zip_with_dirs(
        &zip_path,
        "DangoFBT",
        &[
            "DangoFBT/",
            "DangoFBT/drivers/",
            "DangoFBT/drivers/dangofbt/",
            "DangoFBT/input/",
            "DangoFBT/nsh/",
            "DangoFBT/nsh/assets/",
        ],
        &win_files,
        &[],
        &[],
    );
    let win_rep = inspect(zip_path, Platform::WindowsX86_64)
        .expect("zip with explicit nested directory entries should pass");
    assert!(win_rep.has_standalone_inventory);
    assert_eq!(win_rep.file_count, win_files.len());

    // 3. Directory entries with unexpected root, traversal, or nested Windows drive prefixes fail.
    let bad_root_zip = tmp.path().join("bad-dir-root.zip");
    write_zip_with_dirs(
        &bad_root_zip,
        "DangoFBT",
        &["OtherRoot/sub/"],
        &win_files,
        &[],
        &[],
    );
    let err = inspect(bad_root_zip, Platform::WindowsX86_64)
        .expect_err("directory entry outside expected root must be rejected");
    assert!(
        err.to_string().contains("unexpected top-level entry"),
        "unexpected error: {err}"
    );

    let traversal_zip = tmp.path().join("bad-dir-traversal.zip");
    write_zip_with_dirs(
        &traversal_zip,
        "DangoFBT",
        &["DangoFBT/../escape/"],
        &win_files,
        &[],
        &[],
    );
    let err = inspect(traversal_zip, Platform::WindowsX86_64)
        .expect_err("directory entry with traversal must be rejected");
    assert!(
        err.to_string().contains("path traversal"),
        "unexpected error: {err}"
    );

    let drive_zip = tmp.path().join("bad-dir-drive.zip");
    write_zip_with_dirs(
        &drive_zip,
        "DangoFBT",
        &["DangoFBT/C:/temp/"],
        &win_files,
        &[],
        &[],
    );
    let err = inspect(drive_zip, Platform::WindowsX86_64)
        .expect_err("nested Windows drive prefix directory must be rejected");
    assert!(
        err.to_string().contains("Windows drive prefix"),
        "unexpected error: {err}"
    );

    // 4. Non-empty directory entries are rejected in both ZIP and TAR.
    let nonempty_zip = tmp.path().join("bad-nonempty-dir.zip");
    write_zip_with_dirs(
        &nonempty_zip,
        "DangoFBT",
        &[],
        &win_files,
        &[],
        &[("DangoFBT/bogus/", b"payload")],
    );
    let err = inspect(nonempty_zip, Platform::WindowsX86_64)
        .expect_err("non-empty zip directory entry must be rejected");
    assert!(
        err.to_string().contains("non-empty directory entry"),
        "unexpected error: {err}"
    );

    let nonempty_tar = tmp.path().join("bad-nonempty-dir.tar.gz");
    write_tar_gz_with_dirs(
        &nonempty_tar,
        "DangoFBT",
        &[("DangoFBT/bogus/", b"payload")],
        &linux_files,
        &[],
    );
    let err = inspect(nonempty_tar, Platform::LinuxX86_64)
        .expect_err("non-empty tar directory entry must be rejected");
    assert!(
        err.to_string().contains("non-empty directory entry"),
        "unexpected error: {err}"
    );

    // 5. File/directory path collisions are rejected regardless of entry order in both ZIP and TAR.
    for (label, dirs_before, dirs_after) in [
        ("same-path-after", &[][..], &["DangoFBT/DangoFBT.exe/"][..]),
        ("same-path-before", &["DangoFBT/DangoFBT.exe/"][..], &[][..]),
        (
            "nested-under-file-after",
            &[][..],
            &["DangoFBT/overlay.js/sub/"][..],
        ),
        (
            "nested-under-file-before",
            &["DangoFBT/overlay.js/sub/"][..],
            &[][..],
        ),
        (
            "windows-case-insensitive",
            &[][..],
            &["DangoFBT/OVERLAY.JS/sub/"][..],
        ),
    ] {
        let collision_zip = tmp.path().join(format!("collision-{label}.zip"));
        write_zip_with_dirs(
            &collision_zip,
            "DangoFBT",
            dirs_before,
            &win_files,
            dirs_after,
            &[],
        );
        let err = inspect(collision_zip, Platform::WindowsX86_64)
            .expect_err(&format!("zip collision {label} must be rejected"));
        assert!(
            err.to_string().contains("file/directory path conflict"),
            "{label}: unexpected error: {err}"
        );
    }

    for (label, dirs_before, dirs_after) in [
        (
            "same-path-after",
            &[][..],
            &[("DangoFBT/DangoFBT/", &[][..])][..],
        ),
        (
            "same-path-before",
            &[("DangoFBT/DangoFBT/", &[][..])][..],
            &[][..],
        ),
        (
            "nested-under-file-after",
            &[][..],
            &[("DangoFBT/overlay.js/sub/", &[][..])][..],
        ),
        (
            "nested-under-file-before",
            &[("DangoFBT/overlay.js/sub/", &[][..])][..],
            &[][..],
        ),
    ] {
        let collision_tar = tmp.path().join(format!("collision-{label}.tar.gz"));
        write_tar_gz_with_dirs(
            &collision_tar,
            "DangoFBT",
            dirs_before,
            &linux_files,
            dirs_after,
        );
        let err = inspect(collision_tar, Platform::LinuxX86_64)
            .expect_err(&format!("tar collision {label} must be rejected"));
        assert!(
            err.to_string().contains("file/directory path conflict"),
            "{label}: unexpected error: {err}"
        );
    }

    // 6. Implicit directory collision from regular files only (no explicit directory entries).
    let implicit_zip = tmp.path().join("collision-implicit.zip");
    write_zip_with_dirs(
        &implicit_zip,
        "DangoFBT",
        &[],
        &win_files,
        &[],
        &[("DangoFBT/overlay.js/child.txt", b"conflict")],
    );
    let err = inspect(implicit_zip, Platform::WindowsX86_64)
        .expect_err("implicit file-as-parent collision must be rejected");
    assert!(
        err.to_string().contains("file/directory path conflict"),
        "unexpected error: {err}"
    );
}

#[test]
fn sign_and_verify_announcements_roundtrip_and_tamper_rejection() {
    const APP_ID: &str = "dev.dangovr.dangofbt";
    let tmp = TempDir::new("announcements-sign-verify");
    let input = tmp.path().join("draft.json");
    let out = tmp.path().join("signed");
    let (secret, public) = test_keypair(7);
    let (_other_secret, other_public) = test_keypair(8);
    let secret_file = tmp.path().join("key.secret");
    fs::write(&secret_file, format!("{secret}\n")).unwrap();

    fs::write(
        &input,
        serde_json::json!({
            "schemaVersion": 1,
            "id": APP_ID,
            "updatedAt": "2026-12-21T16:00:00Z",
            "items": [
                {
                    "id": "welcome-2026",
                    "category": "notice",
                    "publishedAt": "2026-12-21T16:00:00Z",
                    "pinned": true,
                    "channels": ["nightly", "beta"],
                    "minVersion": "26.12.0-main.1",
                    "title": { "en": "Welcome", "zh-Hans": "欢迎" },
                    "body": { "en": "Hello **DangoFBT**.", "zh-Hans": "你好 **DangoFBT**。" }
                }
            ]
        })
        .to_string(),
    )
    .unwrap();

    let sign_out = dangofbt_release::cli::run(&[
        "sign-announcements".into(),
        "--input".into(),
        input.display().to_string(),
        "--expected-id".into(),
        APP_ID.into(),
        "--expected-public-key".into(),
        public.clone(),
        "--secret-key-file".into(),
        secret_file.display().to_string(),
        "--out".into(),
        out.display().to_string(),
    ])
    .expect("sign-announcements should succeed");
    assert!(sign_out.contains("items=1"));

    let verify_out = dangofbt_release::cli::run(&[
        "verify-announcements".into(),
        "--feed-dir".into(),
        out.display().to_string(),
        "--expected-id".into(),
        APP_ID.into(),
        "--expected-public-key".into(),
        public.clone(),
    ])
    .expect("verify-announcements should pass");
    assert!(verify_out.contains("items=1"));

    // Wrong public key fails.
    assert!(
        dangofbt_release::cli::run(&[
            "verify-announcements".into(),
            "--feed-dir".into(),
            out.display().to_string(),
            "--expected-id".into(),
            APP_ID.into(),
            "--expected-public-key".into(),
            other_public,
        ])
        .is_err()
    );

    // Tampered manifest fails.
    let manifest_path = out.join("latest.json");
    let orig = fs::read_to_string(&manifest_path).unwrap();
    fs::write(&manifest_path, orig.replace("Welcome", "Tampered")).unwrap();
    assert!(
        dangofbt_release::cli::run(&[
            "verify-announcements".into(),
            "--feed-dir".into(),
            out.display().to_string(),
            "--expected-id".into(),
            APP_ID.into(),
            "--expected-public-key".into(),
            public.clone(),
        ])
        .is_err()
    );

    // Reject inverted version range, overflowing pre-release, leading zeros, and non-ASCII timestamps.
    for bad_item in [
        serde_json::json!({
            "id": "bad-range",
            "category": "notice",
            "publishedAt": "2026-12-21T16:00:00Z",
            "minVersion": "27.0.0",
            "maxVersion": "26.12.0",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-overflow",
            "category": "notice",
            "publishedAt": "2026-12-21T16:00:00Z",
            "minVersion": "1.0.0-beta.18446744073709551616",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-leading-zero",
            "category": "notice",
            "publishedAt": "2026-12-21T16:00:00Z",
            "minVersion": "01.0.0",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-utf8-ts",
            "category": "notice",
            "publishedAt": "2026-12-21T12:34:１Z",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-plus-month",
            "category": "notice",
            "publishedAt": "2026-+1-21T08:00:00Z",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-leap-second",
            "category": "notice",
            "publishedAt": "2026-12-21T08:00:60Z",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-ws-ts",
            "category": "notice",
            "publishedAt": "2026-12-21T08:00:00Z\u{00a0}",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-ws-semver",
            "category": "notice",
            "publishedAt": "2026-12-21T08:00:00Z",
            "minVersion": " 1.0.0",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
        serde_json::json!({
            "id": "bad-empty-min-version",
            "category": "notice",
            "publishedAt": "2026-12-21T08:00:00Z",
            "minVersion": "",
            "title": { "en": "A" },
            "body": { "en": "B" }
        }),
    ] {
        let bad_in = tmp.path().join("bad.json");
        fs::write(
            &bad_in,
            serde_json::json!({
                "schemaVersion": 1,
                "id": APP_ID,
                "items": [bad_item]
            })
            .to_string(),
        )
        .unwrap();
        assert!(
            dangofbt_release::cli::run(&[
                "sign-announcements".into(),
                "--input".into(),
                bad_in.display().to_string(),
                "--expected-id".into(),
                APP_ID.into(),
                "--expected-public-key".into(),
                public.clone(),
                "--secret-key-file".into(),
                secret_file.display().to_string(),
                "--out".into(),
                tmp.path().join("bad-out").display().to_string(),
            ])
            .is_err()
        );
    }

    // Missing `items` field (e.g. typo `"item": [...]`) must fail instead of publishing an empty feed.
    let missing_items_in = tmp.path().join("missing-items.json");
    fs::write(
        &missing_items_in,
        serde_json::json!({
            "schemaVersion": 1,
            "id": APP_ID,
            "item": []
        })
        .to_string(),
    )
    .unwrap();
    assert!(
        dangofbt_release::cli::run(&[
            "sign-announcements".into(),
            "--input".into(),
            missing_items_in.display().to_string(),
            "--expected-id".into(),
            APP_ID.into(),
            "--expected-public-key".into(),
            public.clone(),
            "--secret-key-file".into(),
            secret_file.display().to_string(),
            "--out".into(),
            tmp.path().join("missing-items-out").display().to_string(),
        ])
        .is_err()
    );

    // Refuse to overwrite an existing directory at latest.json or latest.json.sig (preserving its files).
    let dir_conflict = tmp.path().join("dir-conflict");
    let existing_dir = dir_conflict.join("latest.json");
    fs::create_dir_all(&existing_dir).unwrap();
    let sentinel = existing_dir.join("keep.txt");
    fs::write(&sentinel, b"do-not-delete").unwrap();
    assert!(
        dangofbt_release::cli::run(&[
            "sign-announcements".into(),
            "--input".into(),
            input.display().to_string(),
            "--expected-id".into(),
            APP_ID.into(),
            "--expected-public-key".into(),
            public.clone(),
            "--secret-key-file".into(),
            secret_file.display().to_string(),
            "--out".into(),
            dir_conflict.display().to_string(),
        ])
        .is_err()
    );
    assert_eq!(fs::read(&sentinel).unwrap(), b"do-not-delete");

    // Same conflict check for latest.json.sig as a directory while latest.json is a valid file.
    let sig_dir_conflict = tmp.path().join("sig-dir-conflict");
    fs::create_dir_all(sig_dir_conflict.join("latest.json.sig")).unwrap();
    fs::write(sig_dir_conflict.join("latest.json"), b"previous-valid").unwrap();
    assert!(
        dangofbt_release::cli::run(&[
            "sign-announcements".into(),
            "--input".into(),
            input.display().to_string(),
            "--expected-id".into(),
            APP_ID.into(),
            "--expected-public-key".into(),
            public,
            "--secret-key-file".into(),
            secret_file.display().to_string(),
            "--out".into(),
            sig_dir_conflict.display().to_string(),
        ])
        .is_err()
    );
    assert_eq!(
        fs::read(sig_dir_conflict.join("latest.json")).unwrap(),
        b"previous-valid"
    );
}

// ============================================================================
// Phase 5A: ABI Fingerprint, Native Delta, PackageAsset & Fast OTA Tests
// ============================================================================

fn package_root_pubkey(release_seed: u8) -> String {
    let root = nsh_package::SecretKey::from_base64(&B64.encode([release_seed.wrapping_add(1); 32]))
        .expect("root key");
    root.public().to_base64()
}

fn build_test_nshpkg(
    id: &str,
    version: &str,
    build: u64,
    source: &str,
    release_seed: u8,
) -> Vec<u8> {
    build_test_nshpkg_custom(
        id,
        version,
        build,
        source,
        release_seed,
        "0.11.0",
        "27.1.0",
        "websocket",
    )
}

#[allow(clippy::too_many_arguments, reason = "test package builder helper")]
fn build_test_nshpkg_custom(
    id: &str,
    version: &str,
    build: u64,
    source: &str,
    release_seed: u8,
    min_runtime: &str,
    native_req_version: &str,
    part: &str,
) -> Vec<u8> {
    let root = nsh_package::SecretKey::from_base64(&B64.encode([release_seed.wrapping_add(1); 32]))
        .expect("root key");
    let release =
        nsh_package::SecretKey::from_base64(&B64.encode([release_seed; 32])).expect("release key");
    let cert = nsh_package::certify(&root, &release.public(), &["*".into()], 0, u64::MAX);
    let app = nsh_package::App {
        id: id.into(),
        name: "DangoFBT".into(),
        version: version.into(),
        build,
    };
    let contents = nsh_package::Contents::new(app, source)
        .min_runtime(min_runtime)
        .require(
            "dangofbt-native",
            nsh_package::NshmRequirement::new(native_req_version),
        )
        .part(part);
    nsh_package::build(&contents, &release, &cert).expect("build test nshpkg")
}

fn synthetic_js_bundle(lines: u32, tail: &str) -> String {
    let mut out = String::with_capacity((lines as usize) * 48 + tail.len());
    for i in 0..lines {
        use std::fmt::Write as _;
        let _ = writeln!(
            out,
            "export const item_{i} = \"panel-{i}-val-{}\";",
            (i.wrapping_mul(2654435761)) % 9973
        );
    }
    out.push_str(tail);
    out
}

fn pseudo_random_bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut state = seed;
    while out.len() < len {
        // SplitMix64 stream -> incompressible bytes for 65% fuse testing.
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        out.extend_from_slice(&z.to_le_bytes());
    }
    out.truncate(len);
    out
}

#[test]
fn compute_abi_fingerprint_determinism_tsx_invariance_and_native_sensitivity() {
    let tmp = TempDir::new("abi-fp");
    let repo = tmp.path().join("repo");
    create_synthetic_repo(
        &repo,
        "27.1.0-main.21",
        21,
        "26.12.0",
        "## [27.1.0-main.21]\n- Preview.\n",
        "## [27.1.0-main.21]\n- 预览。\n",
    );

    // Add native files, toolchain, rich nsh.json fields, and non-native UI/i18n/docs files.
    write_file(
        &repo.join("rust-toolchain.toml"),
        b"[toolchain]\nchannel = \"1.101.0\"\n",
    );
    let base_nsh_json = json!({
        "name": "DangoFBT",
        "id": "dev.dangovr.dangofbt",
        "version": "27.1.0-main.21",
        "build": 21,
        "appearance": "dark",
        "singleInstance": true,
        "window": {
            "restoreBounds": true
        },
        "icon": {
            "windows": "assets/icons/icon-rounded.png",
            "web": "assets/icons/icon-rounded.png"
        },
        "features": ["websocket", "crypto"],
        "minRuntime": "0.11.0",
        "dependencies": {
            "dangofbt-native": { "path": "ext/dangofbt-native", "version": "=27.1.0-main.21" }
        },
        "android": {
            "targetSdk": 37,
            "minSdk": 26,
            "screenOrientation": "unspecified",
            "usesCleartextTraffic": true,
            "allowBackup": false,
            "extractNativeLibs": true,
            "libraries": ["android/libs/dangofbt-android-glue.jar"],
            "manifestPlaceholders": { "appAuth": "dangofbt" },
            "permissions": ["WAKE_LOCK", "ACCESS_WIFI_STATE"],
            "queries": ["<package android:name=\"com.example.vr\"/>"],
            "application": ["<service android:name=\"dev.dangovr.Service\"/>"],
            "launchScreen": { "background": "#111111" }
        },
        "ios": {
            "entitlements": {
                "com.apple.developer.driverkit.communicates-with-drivers": true
            },
            "infoPlist": {
                "MinimumOSVersion": "16.0",
                "NSBonjourServices": ["_osc._udp"]
            }
        },
        "macos": {
            "infoPlist": {
                "NSLocalNetworkUsageDescription": "Local tracker network access."
            }
        }
    });
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&base_nsh_json)
            .unwrap()
            .as_slice(),
    );
    write_file(
        &repo.join("crates/dangofbt-engine/src/lib.rs"),
        b"pub fn tick() -> u32 { 1 }\n",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/resources/lut.bin"),
        b"LUT-v1",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/README.md"),
        b"# Engine docs\n",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/tests/unit.rs"),
        b"#[test] fn t() {}\n",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/target/debug/out.bin"),
        b"cached-build",
    );
    write_file(
        &repo.join("crates/dangofbt-overlay/ui/App.tsx"),
        b"export default function Overlay() { return null; }\n",
    );
    write_file(
        &repo.join("ext/dangofbt-native/src/lib.rs"),
        b"pub fn export_fn() {}\n",
    );
    write_file(
        &repo.join("ext/dangofbt-native/build.rs"),
        b"fn main() {}\n",
    );
    write_file(
        &repo.join("ext/dangofbt-native/build/shaders.rs"),
        b"pub const SHADER: &str = \"v1\";\n",
    );
    write_file(&repo.join("App.tsx"), b"export default function App() {}\n");
    write_file(
        &repo.join("src/pages/Home.tsx"),
        b"export const Home = () => 1;\n",
    );
    write_file(
        &repo.join("assets/images/dango-mascot-hero.webp"),
        b"UI-ONLY-WEBP-v1",
    );
    // All 8 external compiled/embedded native inputs (Finding 2):
    write_file(
        &repo.join("third_party/openvr/headers/openvr_driver.h"),
        b"#pragma once\n// v1\n",
    );
    write_file(
        &repo.join("assets/models/skeleton/body.glb"),
        b"GLB-BODY-v1",
    );
    write_file(
        &repo.join("assets/images/user-height/touch-floor.webp"),
        b"WEBP-HEIGHT-v1",
    );
    write_file(
        &repo.join("assets/i18n/en/translation.ftl"),
        b"hello = Hello\n",
    );
    write_file(
        &repo.join("assets/fonts/NotoSansSC-UI[wght].woff2"),
        b"WOFF2-v1",
    );
    write_file(
        &repo.join("packaging/windows/DangoFBT.manifest"),
        b"<assembly>v1</assembly>\n",
    );
    write_file(
        &repo.join("packaging/windows/main.rs"),
        b"#![windows_subsystem = \"windows\"]\nfn main() {}\n",
    );
    write_file(
        &repo.join("assets/icons/icon-rounded.png"),
        b"\x89PNG-icon-v1",
    );
    write_file(
        &repo.join("android/libs/dangofbt-android-glue.jar"),
        b"PK-JAR-v1",
    );
    write_file(
        &repo.join("android/java/src/dev/dangovr/dangofbt/android/UsbOtgBridge.java"),
        b"package dev.dangovr.dangofbt.android; class UsbOtgBridge { int v = 1; }\n",
    );

    let opts = ComputeAbiFingerprintOptions {
        repo_root: repo.clone(),
    };
    let baseline = compute_abi_fingerprint(&opts).expect("compute baseline fingerprint");
    assert_eq!(baseline.native_abi_sha256.len(), 64);
    assert!(baseline.file_count >= 21);

    // Determinism & CLI output (plain hex and --json).
    let second = compute_abi_fingerprint(&opts).expect("second fingerprint");
    assert_eq!(baseline, second);

    let cli_hex = cli::run(&[
        "compute-abi-fingerprint".into(),
        "--root".into(),
        repo.display().to_string(),
    ])
    .expect("cli plain hex");
    assert_eq!(cli_hex, baseline.native_abi_sha256);

    let cli_json = cli::run(&[
        "compute-abi-fingerprint".into(),
        "--root".into(),
        repo.display().to_string(),
        "--json".into(),
    ])
    .expect("cli json");
    let parsed_json: serde_json::Value = serde_json::from_str(&cli_json).expect("valid json");
    assert_eq!(
        parsed_json["nativeAbiSha256"].as_str(),
        Some(baseline.native_abi_sha256.as_str())
    );
    assert_eq!(
        parsed_json["fileCount"].as_u64(),
        Some(baseline.file_count as u64)
    );

    // 1. Non-native edits MUST leave nativeAbiSha256 UNCHANGED.
    write_file(
        &repo.join("App.tsx"),
        b"export default function App() { return 'changed'; }\n",
    );
    write_file(
        &repo.join("src/pages/Home.tsx"),
        b"export const Home = () => 42;\n",
    );
    write_file(
        &repo.join("crates/dangofbt-overlay/ui/App.tsx"),
        b"export default function Overlay() { return 2; }\n",
    );
    write_file(
        &repo.join("assets/images/dango-mascot-hero.webp"),
        b"UI-ONLY-WEBP-v2",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/README.md"),
        b"# Updated docs\n",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/tests/unit.rs"),
        b"#[test] fn t2() {}\n",
    );
    write_file(
        &repo.join("crates/dangofbt-engine/target/debug/out.bin"),
        b"different-cache",
    );
    let mut ui_bumped = base_nsh_json.clone();
    ui_bumped["build"] = json!(22);
    ui_bumped["appearance"] = json!("light");
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&ui_bumped).unwrap().as_slice(),
    );
    let after_non_native = compute_abi_fingerprint(&opts).expect("after non-native edits");
    assert_eq!(
        after_non_native, baseline,
        "editing TSX, non-embedded images, docs, target/, tests/, or nsh.json build/appearance must not change nativeAbiSha256"
    );

    // Restore nsh.json before testing native-affecting mutations.
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&base_nsh_json)
            .unwrap()
            .as_slice(),
    );

    // 2. Native-affecting edits (including all compiled/embedded inputs and native nsh.json fields) MUST CHANGE nativeAbiSha256.
    let mutations: [(&str, Vec<u8>); 27] = [
        (
            "crates/dangofbt-engine/src/lib.rs",
            b"pub fn tick() -> u32 { 2 }\n".to_vec(),
        ),
        (
            "crates/dangofbt-engine/resources/lut.bin",
            b"LUT-v2".to_vec(),
        ),
        (
            "ext/dangofbt-native/src/lib.rs",
            b"pub fn export_fn() { /* v2 */ }\n".to_vec(),
        ),
        (
            "ext/dangofbt-native/build/shaders.rs",
            b"pub const SHADER: &str = \"v2\";\n".to_vec(),
        ),
        (
            "Cargo.lock",
            format!(
                "{}\n# lock change\n",
                fs::read_to_string(repo.join("Cargo.lock")).unwrap()
            )
            .into_bytes(),
        ),
        (
            "rust-toolchain.toml",
            b"[toolchain]\nchannel = \"1.102.0\"\n".to_vec(),
        ),
        (
            "third_party/openvr/headers/openvr_driver.h",
            b"#pragma once\n// v2\n".to_vec(),
        ),
        ("assets/models/skeleton/body.glb", b"GLB-BODY-v2".to_vec()),
        (
            "assets/images/user-height/touch-floor.webp",
            b"WEBP-HEIGHT-v2".to_vec(),
        ),
        (
            "assets/i18n/en/translation.ftl",
            b"hello = Updated Translation\n".to_vec(),
        ),
        (
            "assets/fonts/NotoSansSC-UI[wght].woff2",
            b"WOFF2-v2".to_vec(),
        ),
        (
            "packaging/windows/DangoFBT.manifest",
            b"<assembly>v2</assembly>\n".to_vec(),
        ),
        (
            "packaging/windows/main.rs",
            b"#![windows_subsystem = \"windows\"]\nfn main() { std::process::exit(1); }\n".to_vec(),
        ),
        ("assets/icons/icon-rounded.png", b"\x89PNG-icon-v2".to_vec()),
        (
            "android/libs/dangofbt-android-glue.jar",
            b"PK-JAR-v2".to_vec(),
        ),
        (
            "android/java/src/dev/dangovr/dangofbt/android/UsbOtgBridge.java",
            b"package dev.dangovr.dangofbt.android; class UsbOtgBridge { int v = 2; }\n".to_vec(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["name"] = json!("DangoFBT Pro");
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["features"] = json!(["websocket", "crypto", "plot"]);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["dependencies"]["dangofbt-native"]["version"] = json!("=27.1.0-main.22");
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["singleInstance"] = json!(false);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["window"]["restoreBounds"] = json!(false);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["android"]["libraries"] = json!(["android/libs/other.jar"]);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["android"]["permissions"] = json!(["WAKE_LOCK", "POST_NOTIFICATIONS"]);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["android"]["targetSdk"] = json!(36);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["ios"]["entitlements"]["com.apple.developer.extra"] = json!(true);
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["ios"]["infoPlist"]["MinimumOSVersion"] = json!("17.0");
                v
            })
            .unwrap(),
        ),
        (
            "nsh.json",
            serde_json::to_vec_pretty(&{
                let mut v = base_nsh_json.clone();
                v["macos"]["infoPlist"]["NSLocalNetworkUsageDescription"] =
                    json!("Updated macOS description.");
                v
            })
            .unwrap(),
        ),
    ];

    for (rel, mutated) in mutations {
        let path = repo.join(rel);
        let original = fs::read(&path).expect("read original");
        write_file(&path, &mutated);
        let changed = compute_abi_fingerprint(&opts).expect("recompute after native edit");
        assert_ne!(
            changed.native_abi_sha256, baseline.native_abi_sha256,
            "mutating {rel} must change nativeAbiSha256"
        );
        write_file(&path, &original);
    }

    // 3. Real repository root runs cleanly and deterministically.
    let real_repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
        .to_path_buf();
    let real_a = compute_abi_fingerprint(&ComputeAbiFingerprintOptions {
        repo_root: real_repo.clone(),
    })
    .expect("real repo fingerprint");
    let real_b = compute_abi_fingerprint(&ComputeAbiFingerprintOptions {
        repo_root: real_repo,
    })
    .expect("real repo fingerprint repeat");
    assert_eq!(real_a, real_b);
    assert!(real_a.file_count > 100);
}

#[test]
fn native_archive_delta_roundtrip_corrupt_base_and_size_fuse() {
    let tmp = TempDir::new("archive-delta");
    let (_, pk) = test_keypair(44);
    let id = "dev.dangovr.dangofbt";

    // Build baseline (27.1.0-beta.1) and target (27.1.0-beta.2) with large shared binary payload.
    let shared_bin: Vec<u8> = (0..65_536u32)
        .flat_map(|i| i.wrapping_mul(7919).to_le_bytes())
        .collect();
    let mut updated_bin = shared_bin.clone();
    updated_bin[4096..4112].copy_from_slice(b"PATCHED-BINARY!!");

    // 1. Linux .tar.gz delta + round-trip apply + CLI build-delta / apply-delta.
    let mut linux_base_files = base_package_files(
        Platform::LinuxX86_64,
        id,
        "27.1.0-beta.1",
        10,
        Some(&pk),
        true,
    );
    linux_base_files.insert("DangoFBT".into(), (shared_bin.clone(), 0o755));
    let mut linux_target_files = base_package_files(
        Platform::LinuxX86_64,
        id,
        "27.1.0-beta.2",
        11,
        Some(&pk),
        true,
    );
    linux_target_files.insert("DangoFBT".into(), (updated_bin.clone(), 0o755));
    linux_target_files.insert(
        "nsh/assets/new-banner.txt".into(),
        (b"hello".to_vec(), 0o644),
    );

    let base_tar = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.1-linux-x86_64.tar.gz");
    let target_tar = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.2-linux-x86_64.tar.gz");
    write_tar_gz(&base_tar, "DangoFBT", &linux_base_files);
    write_tar_gz(&target_tar, "DangoFBT", &linux_target_files);

    let delta_out = tmp.path().join("linux.delta");
    let outcome = build_archive_delta(&base_tar, &target_tar, &delta_out, None, 65)
        .expect("build linux archive delta");
    let DeltaOutcome::Created {
        path,
        delta,
        target_size,
    } = outcome
    else {
        panic!("expected delta to be created under 65% fuse");
    };
    assert_eq!(path, delta_out);
    assert_eq!(delta.from, "27.1.0-beta.1");
    assert!(delta.size * 100 <= target_size * 65);
    assert!(delta_out.is_file());

    // Apply delta against archive and reconstruct .tar, checking executable mode on DangoFBT.
    let rebuilt_tar = tmp.path().join("rebuilt-linux.tar");
    let applied = apply_delta(&ApplyDeltaOptions {
        base_path: base_tar.clone(),
        delta_path: delta_out.clone(),
        expected_result: delta.result.clone(),
        expected_base: Some(delta.base.clone()),
        kind: DeltaKind::Auto,
        out_path: Some(rebuilt_tar.clone()),
    })
    .expect("apply linux archive delta");
    assert_eq!(applied.kind, DeltaKind::Archive);
    assert_eq!(applied.base_sha256, delta.base);
    assert_eq!(applied.result_sha256, delta.result);
    assert!(rebuilt_tar.is_file());

    let mut archive_check = tar::Archive::new(File::open(&rebuilt_tar).unwrap());
    let mut saw_exec_bin = false;
    let mut saw_new_asset = false;
    for entry in archive_check.entries().unwrap() {
        let entry = entry.unwrap();
        let path_str = entry.path().unwrap().to_string_lossy().into_owned();
        if path_str == "DangoFBT/DangoFBT" {
            let mode = entry.header().mode().unwrap();
            assert_eq!(mode & 0o111, 0o111, "executable bit must be preserved");
            saw_exec_bin = true;
        }
        if path_str == "DangoFBT/nsh/assets/new-banner.txt" {
            saw_new_asset = true;
        }
    }
    assert!(saw_exec_bin && saw_new_asset);

    // Apply delta against an extracted directory (simulating installed app directory).
    let installed_dir = tmp.path().join("installed-DangoFBT");
    write_dir(&installed_dir, &linux_base_files);
    let cli_verify = cli::run(&[
        "verify-delta".into(),
        "--base".into(),
        installed_dir.display().to_string(),
        "--delta".into(),
        delta_out.display().to_string(),
        "--expected-base".into(),
        delta.base.clone(),
        "--expected-result".into(),
        delta.result.clone(),
    ])
    .expect("cli verify-delta against installed dir");
    assert!(cli_verify.contains("apply-delta ok"));

    // Corrupt baseline or tampered patch or wrong expected_result MUST fail.
    assert!(
        apply_delta(&ApplyDeltaOptions {
            base_path: target_tar.clone(),
            delta_path: delta_out.clone(),
            expected_result: delta.result.clone(),
            expected_base: Some(delta.base.clone()),
            kind: DeltaKind::Archive,
            out_path: None,
        })
        .is_err()
    );
    assert!(
        apply_delta(&ApplyDeltaOptions {
            base_path: target_tar.clone(),
            delta_path: delta_out.clone(),
            expected_result: delta.result.clone(),
            expected_base: None,
            kind: DeltaKind::Archive,
            out_path: None,
        })
        .is_err()
    );
    let bad_patch = tmp.path().join("corrupt.delta");
    let mut corrupt = fs::read(&delta_out).unwrap();
    let mid = corrupt.len() / 2;
    corrupt[mid] ^= 0xff;
    write_file(&bad_patch, &corrupt);
    assert!(
        apply_delta(&ApplyDeltaOptions {
            base_path: base_tar.clone(),
            delta_path: bad_patch,
            expected_result: delta.result.clone(),
            expected_base: Some(delta.base.clone()),
            kind: DeltaKind::Archive,
            out_path: None,
        })
        .is_err()
    );

    // 2. Windows .zip delta + 65% fuse skip when target is completely different incompressible data.
    let mut win_base = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.1",
        10,
        Some(&pk),
        true,
    );
    win_base.insert(
        "DangoFBT.exe".into(),
        (pseudo_random_bytes(1, 131_072), 0o755),
    );
    let mut win_unrelated = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.2",
        11,
        Some(&pk),
        true,
    );
    win_unrelated.insert(
        "DangoFBT.exe".into(),
        (pseudo_random_bytes(2, 131_072), 0o755),
    );
    let win_base_zip = tmp.path().join("win-base.zip");
    let win_target_zip = tmp.path().join("win-target.zip");
    write_zip(&win_base_zip, "DangoFBT", &win_base, &[]);
    write_zip(&win_target_zip, "DangoFBT", &win_unrelated, &[]);

    let skipped_out = tmp.path().join("should-not-exist.delta");
    let fuse_outcome = build_delta(&BuildDeltaOptions {
        base_path: win_base_zip.clone(),
        target_path: win_target_zip,
        out_path: skipped_out.clone(),
        kind: DeltaKind::Auto,
        from_version: None,
        max_delta_percent: DEFAULT_MAX_DELTA_PERCENT,
    })
    .expect("size fuse returns Ok(SkippedTooLarge)");
    match fuse_outcome {
        DeltaOutcome::SkippedTooLarge {
            from,
            delta_size,
            target_size,
            max_delta_percent,
        } => {
            assert_eq!(from, "27.1.0-beta.1");
            assert_eq!(max_delta_percent, 65);
            assert!(delta_size * 100 > target_size * 65);
        }
        DeltaOutcome::Created { .. } => {
            panic!("expected incompressible unrelated target to trigger 65% fuse");
        }
    }
    assert!(
        !skipped_out.exists(),
        "skipped delta must not be written to disk"
    );

    // 3. macOS .app .tar.gz delta auto-detects Contents/Resources/nsh/app.json and round-trips cleanly.
    let mut mac_base = base_package_files(
        Platform::MacosAarch64,
        id,
        "27.1.0-beta.1",
        10,
        Some(&pk),
        false,
    );
    mac_base.insert(
        "Contents/MacOS/DangoFBT".into(),
        (shared_bin.clone(), 0o755),
    );
    let mut mac_target = base_package_files(
        Platform::MacosAarch64,
        id,
        "27.1.0-beta.2",
        11,
        Some(&pk),
        false,
    );
    mac_target.insert("Contents/MacOS/DangoFBT".into(), (updated_bin, 0o755));
    let mac_base_tar = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.1-macos-aarch64.tar.gz");
    let mac_target_tar = tmp
        .path()
        .join("DangoFBT-27.1.0-beta.2-macos-aarch64.tar.gz");
    write_tar_gz(&mac_base_tar, "DangoFBT.app", &mac_base);
    write_tar_gz(&mac_target_tar, "DangoFBT.app", &mac_target);
    let mac_delta_out = tmp.path().join("macos.delta");
    let mac_outcome = build_archive_delta(&mac_base_tar, &mac_target_tar, &mac_delta_out, None, 65)
        .expect("build macos archive delta");
    assert!(matches!(mac_outcome, DeltaOutcome::Created { .. }));

    // 4. Zip Slip traversal inside baseline archive MUST be rejected.
    let evil_zip = tmp.path().join("evil-traversal.zip");
    write_zip(
        &evil_zip,
        "DangoFBT",
        &win_base,
        &[("DangoFBT/../../escape.txt", b"boom")],
    );
    assert!(
        build_archive_delta(
            &evil_zip,
            &win_base_zip,
            &tmp.path().join("x.delta"),
            None,
            65
        )
        .is_err()
    );
}

#[test]
fn package_delta_and_build_manifest_with_package_and_deltas_roundtrip() {
    let tmp = TempDir::new("pkg-manifest-delta");
    let (secret, public) = test_keypair(63);
    let key_file = tmp.path().join("release.secret");
    write_file(&key_file, secret.as_bytes());
    let id = "dev.dangovr.dangofbt";

    // Create v1 (27.1.0-beta.1, build 10) and v2 (27.1.0-beta.2, build 11) archives & .nshpkg files.
    let shared_bin: Vec<u8> = (0..65_536u32)
        .flat_map(|i| i.wrapping_mul(31337).to_le_bytes())
        .collect();
    let mut v2_bin = shared_bin.clone();
    v2_bin[1024..1040].copy_from_slice(b"BETA2-UPDATE-BIN");

    let assets_dir = tmp.path().join("assets");
    fs::create_dir_all(&assets_dir).unwrap();

    let pkg_root_pub = package_root_pubkey(7);
    let mut win_v1_files = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.1",
        10,
        Some(&public),
        true,
    );
    win_v1_files.insert("DangoFBT.exe".into(), (shared_bin.clone(), 0o755));
    win_v1_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(
                id,
                "27.1.0-beta.1",
                10,
                &public,
                false,
                &[pkg_root_pub.as_str()],
            ),
            0o644,
        ),
    );
    let win_v1_zip = tmp.path().join("DangoFBT-27.1.0-beta.1-windows-x86_64.zip");
    write_zip(&win_v1_zip, "DangoFBT", &win_v1_files, &[]);

    let mut win_v2_files = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.2",
        11,
        Some(&public),
        true,
    );
    win_v2_files.insert("DangoFBT.exe".into(), (v2_bin.clone(), 0o755));
    win_v2_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(
                id,
                "27.1.0-beta.2",
                11,
                &public,
                false,
                &[pkg_root_pub.as_str()],
            ),
            0o644,
        ),
    );
    let win_v2_zip = assets_dir.join("DangoFBT-27.1.0-beta.2-windows-x86_64.zip");
    write_zip(&win_v2_zip, "DangoFBT", &win_v2_files, &[]);

    let pkg_v1_bytes =
        build_test_nshpkg(id, "27.1.0-beta.1", 10, &synthetic_js_bundle(4000, ""), 7);
    let pkg_v2_bytes = build_test_nshpkg(
        id,
        "27.1.0-beta.2",
        11,
        &synthetic_js_bundle(4000, "export const patchFlag = true;\n"),
        7,
    );
    let pkg_v1_path = tmp.path().join("DangoFBT-27.1.0-beta.1.nshpkg");
    let pkg_v2_path = assets_dir.join("DangoFBT-27.1.0-beta.2.nshpkg");
    write_file(&pkg_v1_path, &pkg_v1_bytes);
    write_file(&pkg_v2_path, &pkg_v2_bytes);

    // Direct package delta build + apply + fuse check.
    let direct_pkg_delta = tmp.path().join("direct-pkg.delta");
    let pkg_outcome = build_package_delta(&pkg_v1_path, &pkg_v2_path, &direct_pkg_delta, None, 65)
        .expect("build package delta");
    let DeltaOutcome::Created {
        delta: pkg_delta, ..
    } = pkg_outcome
    else {
        panic!("expected package delta to be created");
    };
    assert_eq!(pkg_delta.from, "27.1.0-beta.1");
    let applied_pkg = apply_delta(&ApplyDeltaOptions {
        base_path: pkg_v1_path.clone(),
        delta_path: direct_pkg_delta,
        expected_result: pkg_delta.result.clone(),
        expected_base: Some(pkg_delta.base.clone()),
        kind: DeltaKind::Package,
        out_path: None,
    })
    .expect("apply package delta");
    assert_eq!(applied_pkg.kind, DeltaKind::Package);

    // Package fuse skip on unrelated incompressible source.
    let random_str_a: String = pseudo_random_bytes(10, 48_000)
        .into_iter()
        .map(|b| (b'a' + (b % 26)) as char)
        .collect();
    let random_str_b: String = pseudo_random_bytes(20, 48_000)
        .into_iter()
        .map(|b| (b'a' + (b % 26)) as char)
        .collect();
    let pkg_rand_a = tmp.path().join("rand-a.nshpkg");
    let pkg_rand_b = tmp.path().join("rand-b.nshpkg");
    write_file(
        &pkg_rand_a,
        &build_test_nshpkg(id, "27.1.0-beta.1", 10, &random_str_a, 7),
    );
    write_file(
        &pkg_rand_b,
        &build_test_nshpkg(id, "27.1.0-beta.2", 11, &random_str_b, 7),
    );
    let skipped_pkg_delta = tmp.path().join("skipped-pkg.delta");
    assert!(matches!(
        build_package_delta(&pkg_rand_a, &pkg_rand_b, &skipped_pkg_delta, None, 65).unwrap(),
        DeltaOutcome::SkippedTooLarge { .. }
    ));
    assert!(!skipped_pkg_delta.exists());

    // End-to-end CLI build-manifest --package --previous --previous-package + verify-feed.
    let notes_en = tmp.path().join("notes.en.md");
    write_file(&notes_en, b"- Beta 2 with package and deltas.\n");
    let feed_out = tmp.path().join("feed-beta2");
    let build_out = cli::run(&[
        "build-manifest".into(),
        "--id".into(),
        id.into(),
        "--version".into(),
        "27.1.0-beta.2".into(),
        "--channel".into(),
        "beta".into(),
        "--base-url".into(),
        "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-beta.2".into(),
        "--notes".into(),
        notes_en.display().to_string(),
        "--asset".into(),
        format!("windows-x86_64={}", win_v2_zip.display()),
        "--package".into(),
        pkg_v2_path.display().to_string(),
        "--previous".into(),
        win_v1_zip.display().to_string(),
        "--previous-package".into(),
        pkg_v1_path.display().to_string(),
        "--max-delta-percent".into(),
        "65".into(),
        "--secret-key-file".into(),
        key_file.display().to_string(),
        "--expected-public-key".into(),
        public.clone(),
        "--expected-build".into(),
        "11".into(),
        "--commit-sha".into(),
        SOURCE_SHA.into(),
        "--out".into(),
        feed_out.display().to_string(),
    ])
    .expect("cli build-manifest with package and deltas");
    assert!(build_out.contains("package=true"));
    assert!(build_out.contains("deltas=2"));

    let manifest_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(feed_out.join("latest.json")).unwrap()).unwrap();
    assert_eq!(manifest_doc["package"]["version"], "27.1.0-beta.2");
    assert_eq!(manifest_doc["package"]["build"], 11);
    assert_eq!(manifest_doc["package"]["minRuntime"], "0.11.0");
    assert_eq!(
        manifest_doc["package"]["requires"]["dangofbt-native"]["version"],
        "27.1.0"
    );
    assert!(
        manifest_doc.get("packageCommitSha").is_none(),
        "co-released Shell + Package must omit redundant packageCommitSha"
    );
    assert_eq!(manifest_doc["package"]["parts"], json!(["websocket"]));
    assert_eq!(
        manifest_doc["package"]["deltas"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        manifest_doc["platforms"]["windows-x86_64"]["deltas"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Full verify-feed with --assets-dir extracts real packages.roots from the local Shell zip
    // and verifies zip, .nshpkg (including TrustStore chain), and both .delta files.
    let verified = verify_feed(&VerifyFeedOptions {
        feed_dir: feed_out.clone(),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Beta,
        assets_dir: Some(assets_dir.clone()),
        require_platforms: vec!["windows-x86_64".into()],
        expected_version: Some("27.1.0-beta.2".into()),
        package_roots: vec![],
    })
    .expect("verify-feed with package and deltas");
    assert!(verified.has_package);
    assert_eq!(verified.package_version.as_deref(), Some("27.1.0-beta.2"));
    assert_eq!(verified.package_build, Some(11));
    assert_eq!(verified.delta_count, 2);
    assert_eq!(verified.verified_local_assets, 4);

    let win_delta_file =
        feed_out.join("DangoFBT-27.1.0-beta.2-windows-x86_64-from-27.1.0-beta.1.delta");
    let installed = tmp.path().join("installed");
    write_dir(&installed, &win_v1_files);
    for name in ["unins000.exe", "unins000.dat", "UNINS001.MSG"] {
        write_file(&installed.join(name), b"Inno Setup");
    }
    let delta = &manifest_doc["platforms"]["windows-x86_64"]["deltas"][0];
    let apply = ApplyDeltaOptions {
        base_path: installed.clone(),
        delta_path: win_delta_file.clone(),
        expected_base: Some(delta["base"].as_str().unwrap().into()),
        expected_result: delta["result"].as_str().unwrap().into(),
        kind: DeltaKind::Archive,
        out_path: None,
    };
    let rebuilt = apply_delta(&apply).expect("ignore top-level Inno Setup files");
    assert_eq!(rebuilt.result_sha256, apply.expected_result);
    write_file(&installed.join("nsh/unins000.exe"), b"app file");
    assert!(apply_delta(&apply).is_err());

    // Tampering with a generated .delta file MUST fail verify-feed --assets-dir.
    let orig_delta = fs::read(&win_delta_file).unwrap();
    write_file(&win_delta_file, b"tampered-delta");
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: feed_out.clone(),
            expected_id: id.into(),
            expected_public_key: public,
            channel: Channel::Beta,
            assets_dir: Some(assets_dir),
            require_platforms: vec!["windows-x86_64".into()],
            expected_version: Some("27.1.0-beta.2".into()),
            package_roots: vec![],
        })
        .is_err()
    );
    write_file(&win_delta_file, &orig_delta);
}

#[test]
fn fast_ota_manifest_carries_earlier_shell_and_rejects_cross_origin_or_tampered_urls() {
    let tmp = TempDir::new("fast-ota");
    let (secret, public) = test_keypair(77);
    let pkg_root_pub = package_root_pubkey(9);
    let id = "dev.dangovr.dangofbt";
    let ota_sha = "fedcba9876543210fedcba9876543210fedcba98";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Preview release.\n");

    // Step 1: Build earlier Shell release 27.1.0-main.21 (build 21) with real packages.roots.
    let shell_assets = tmp.path().join("shell-assets");
    let mut win_files = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-main.21",
        21,
        Some(&public),
        true,
    );
    win_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(
                id,
                "27.1.0-main.21",
                21,
                &public,
                false,
                &[pkg_root_pub.as_str()],
            ),
            0o644,
        ),
    );
    let win_zip = shell_assets.join("DangoFBT-27.1.0-main.21-windows-x86_64.zip");
    fs::create_dir_all(&shell_assets).unwrap();
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);
    let pkg_v21 = shell_assets.join("DangoFBT-27.1.0-main.21.nshpkg");
    write_file(
        &pkg_v21,
        &build_test_nshpkg(id, "27.1.0-main.21", 21, &synthetic_js_bundle(3000, ""), 9),
    );

    let shell_feed = tmp.path().join("shell-v21");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-main.21".into(),
        channel: Channel::Nightly,
        base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-main.21".into(),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64".into(), win_zip)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: shell_feed.clone(),
        expected_build: 21,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: Some(pkg_v21.clone()),
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build shell v21");

    let without_roots = VerifyFeedOptions {
        feed_dir: tmp.path().join("without-roots"),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: None,
        require_platforms: vec![],
        expected_version: Some("27.1.0-main.21".into()),
        package_roots: vec![],
    };
    let mut full: serde_json::Value =
        serde_json::from_slice(&fs::read(shell_feed.join("latest.json")).unwrap()).unwrap();
    full.as_object_mut().unwrap().remove("shellCapabilities");
    for pinned in [false, true] {
        if pinned {
            full["channel"] = json!("nightly");
        }
        let body = serde_json::to_vec(&full).unwrap();
        write_file(&without_roots.feed_dir.join("latest.json"), &body);
        write_file(
            &without_roots.feed_dir.join("latest.json.sig"),
            nsh_updater::sign(&secret, &body).unwrap().as_bytes(),
        );
        assert_eq!(verify_feed(&without_roots).is_ok(), !pinned);
    }

    // Step 2: Build Fast OTA release 27.1.0-main.25 (build 25) carrying v21 Shell platforms.
    let ota_assets = tmp.path().join("ota-assets");
    fs::create_dir_all(&ota_assets).unwrap();
    let pkg_v25 = ota_assets.join("DangoFBT-27.1.0-main.25.nshpkg");
    write_file(
        &pkg_v25,
        &build_test_nshpkg(
            id,
            "27.1.0-main.25",
            25,
            &synthetic_js_bundle(3000, "export const ota = 25;\n"),
            9,
        ),
    );

    let ota_feed = tmp.path().join("ota-v25");
    let built_ota = build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-main.25".into(),
        channel: Channel::Nightly,
        base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-main.25".into(),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: ota_feed.clone(),
        expected_build: 25,
        commit_sha: ota_sha.into(),
        release_page: None,
        package: Some(pkg_v25.clone()),
        package_roots: vec![pkg_root_pub.clone()],
        previous_assets: vec![],
        previous_packages: vec![pkg_v21.clone()],
        shell_manifest: Some(shell_feed.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build Fast OTA v25 carrying v21 Shell");
    assert!(built_ota.has_package);
    assert_eq!(built_ota.delta_paths.len(), 1);

    // Effective OTA identity for releasePage, while top-level version/build/commitSha/platforms
    // remain at the carried Shell identity.
    let ota_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(ota_feed.join("latest.json")).unwrap()).unwrap();
    assert_eq!(ota_doc["version"], "27.1.0-main.21");
    assert_eq!(ota_doc["build"], 21);
    assert_eq!(ota_doc["commitSha"], SOURCE_SHA);
    assert_eq!(ota_doc["packageCommitSha"], ota_sha);
    assert_eq!(
        ota_doc["releasePage"],
        "https://updates.example.org/dangofbt/releases/v27.1.0-main.25/index.html"
    );
    assert_eq!(
        ota_doc["platforms"]["windows-x86_64"]["url"],
        "https://updates.example.org/dangofbt/releases/v27.1.0-main.21/DangoFBT-27.1.0-main.21-windows-x86_64.zip"
    );
    assert_eq!(ota_doc["package"]["version"], "27.1.0-main.25");
    assert_eq!(ota_doc["package"]["build"], 25);
    assert!(
        ota_doc["shellCapabilities"]["windows-x86_64"]["packageRoots"].is_array(),
        "Fast OTA manifest must carry signed shellCapabilities"
    );

    // When Fast OTA commit matches Shell commit, packageCommitSha is omitted.
    let same_sha_feed = tmp.path().join("ota-v25-same-sha");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-main.25".into(),
        channel: Channel::Nightly,
        base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-main.25".into(),
        notes_path: notes,
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: same_sha_feed.clone(),
        expected_build: 25,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: Some(pkg_v25),
        package_roots: vec![pkg_root_pub.clone()],
        previous_assets: vec![],
        previous_packages: vec![pkg_v21],
        shell_manifest: Some(shell_feed.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build Fast OTA with matching commitSha");
    let same_sha_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(same_sha_feed.join("latest.json")).unwrap()).unwrap();
    assert!(same_sha_doc.get("packageCommitSha").is_none());

    // Verify Fast OTA feed with ota_assets (ONLY v25 .nshpkg, NOT v21 Shell zip) + explicit real package root.
    let verified = verify_feed(&VerifyFeedOptions {
        feed_dir: ota_feed.clone(),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: Some(ota_assets.clone()),
        require_platforms: vec!["windows-x86_64".into()],
        expected_version: Some("27.1.0-main.25".into()),
        package_roots: vec![pkg_root_pub.clone()],
    })
    .expect("verify Fast OTA feed");
    assert!(verified.has_package);
    assert_eq!(verified.version, "27.1.0-main.21");
    assert_eq!(verified.build, Some(21));
    assert_eq!(verified.package_version.as_deref(), Some("27.1.0-main.25"));
    assert_eq!(verified.package_build, Some(25));
    assert_eq!(verified.package_commit_sha.as_deref(), Some(ota_sha));
    assert_eq!(verified.effective_version(), "27.1.0-main.25");
    assert_eq!(verified.effective_build(), Some(25));
    assert_eq!(verified.delta_count, 1);
    assert_eq!(verified.verified_local_assets, 2); // v25 .nshpkg + v25-from-v21 .delta

    // Verifying local Fast OTA assets using signed shellCapabilities succeeds without
    // repeating --package-root, while supplying a wrong --package-root MUST fail.
    let verified_from_caps = verify_feed(&VerifyFeedOptions {
        feed_dir: ota_feed.clone(),
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: Some(ota_assets.clone()),
        require_platforms: vec!["windows-x86_64".into()],
        expected_version: Some("27.1.0-main.25".into()),
        package_roots: vec![],
    })
    .expect("verify Fast OTA feed via signed shellCapabilities");
    assert_eq!(verified_from_caps.verified_local_assets, 2);

    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: ota_feed.clone(),
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            assets_dir: Some(ota_assets),
            require_platforms: vec!["windows-x86_64".into()],
            expected_version: Some("27.1.0-main.25".into()),
            package_roots: vec![package_root_pubkey(99)],
        })
        .is_err(),
        "wrong explicit --package-root must fail Fast OTA verification"
    );

    // Step 3: Tamper URL tests (re-signed with valid key so manifest URL validation rejects them).
    let valid_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(ota_feed.join("latest.json")).unwrap()).unwrap();
    let check_tampered = |label: &str, mutate: &dyn Fn(&mut serde_json::Value)| {
        let mut doc = valid_doc.clone();
        mutate(&mut doc);
        let dir = tmp.path().join(format!("tamper-{label}"));
        let bytes = serde_json::to_vec_pretty(&doc).unwrap();
        let sig = nsh_updater::sign(&secret, &bytes).unwrap();
        write_file(&dir.join("latest.json"), &bytes);
        write_file(&dir.join("latest.json.sig"), sig.as_bytes());
        assert!(
            verify_feed(&VerifyFeedOptions {
                feed_dir: dir,
                expected_id: id.into(),
                expected_public_key: public.clone(),
                channel: Channel::Nightly,
                assets_dir: None,
                require_platforms: vec![],
                expected_version: Some("27.1.0-main.25".into()),
                package_roots: vec![pkg_root_pub.clone()],
            })
            .is_err(),
            "Fast OTA verify-feed must reject tampered case: {label}"
        );
    };

    check_tampered("wrong-channel", &|doc| {
        doc["channel"] = json!("beta");
    });
    check_tampered("matching-channel", &|doc| {
        doc["channel"] = json!("nightly");
    });
    check_tampered("cross-origin-shell", &|doc| {
        doc["platforms"]["windows-x86_64"]["url"] = json!(
            "https://evil.example.org/dangofbt/releases/v27.1.0-main.21/DangoFBT-27.1.0-main.21-windows-x86_64.zip"
        );
    });
    check_tampered("wrong-prefix-shell", &|doc| {
        doc["platforms"]["windows-x86_64"]["url"] = json!(
            "https://updates.example.org/other/releases/v27.1.0-main.21/DangoFBT-27.1.0-main.21-windows-x86_64.zip"
        );
    });
    check_tampered("mismatched-shell-version-dir", &|doc| {
        doc["platforms"]["windows-x86_64"]["url"] = json!(
            "https://updates.example.org/dangofbt/releases/v27.1.0-main.20/DangoFBT-27.1.0-main.20-windows-x86_64.zip"
        );
    });
    check_tampered("future-shell-version", &|doc| {
        doc["platforms"]["windows-x86_64"]["url"] = json!(
            "https://updates.example.org/dangofbt/releases/v27.1.0-main.26/DangoFBT-27.1.0-main.26-windows-x86_64.zip"
        );
    });
    check_tampered("query-string-shell", &|doc| {
        doc["platforms"]["windows-x86_64"]["url"] = json!(
            "https://updates.example.org/dangofbt/releases/v27.1.0-main.21/DangoFBT-27.1.0-main.21-windows-x86_64.zip?dl=1"
        );
    });
    check_tampered("package-in-earlier-dir", &|doc| {
        doc["package"]["url"] = json!(
            "https://updates.example.org/dangofbt/releases/v27.1.0-main.21/DangoFBT-27.1.0-main.25.nshpkg"
        );
    });
    check_tampered("package-delta-cross-origin", &|doc| {
        doc["package"]["deltas"][0]["url"] = json!(
            "https://evil.example.org/dangofbt/releases/v27.1.0-main.25/DangoFBT-27.1.0-main.25-from-27.1.0-main.21.delta"
        );
    });
    check_tampered("shell-only-earlier-dir-still-rejected", &|doc| {
        doc.as_object_mut().unwrap().remove("package");
    });
    check_tampered("dishonest-bumped-shell-version-with-old-zip", &|doc| {
        doc["version"] = json!("27.1.0-main.25");
        doc["build"] = json!(25);
        doc["releasePage"] =
            json!("https://updates.example.org/dangofbt/releases/v27.1.0-main.25/index.html");
    });
    check_tampered("stale-shell-release-page-on-fast-ota", &|doc| {
        doc["releasePage"] =
            json!("https://updates.example.org/dangofbt/releases/v27.1.0-main.21/index.html");
    });
    check_tampered("missing-shell-capabilities-on-fast-ota", &|doc| {
        doc.as_object_mut().unwrap().remove("shellCapabilities");
    });
}

#[test]
fn inspect_archive_validates_updater_packages_config() {
    let tmp = TempDir::new("updater-packages");
    let (_, pk) = test_keypair(88);
    let (_, root_b) = test_keypair(89);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0";
    let build = 12;

    // 1. Valid archive with `packages` config passes and reports `has_packages = true`.
    let mut win_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    win_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (make_updater_json(id, ver, build, &pk, true, true), 0o644),
    );
    let zip_ok = tmp.path().join("with-packages.zip");
    write_zip(&zip_ok, "DangoFBT", &win_files, &[]);
    let rep = inspect_archive(&InspectArchiveOptions {
        path: zip_ok,
        platform: Platform::WindowsX86_64,
        expected_id: id.into(),
        expected_version: ver.into(),
        expected_build: Some(build),
        expected_public_key: Some(pk.clone()),
        managed: false,
        require_updater: true,
        app_name: "DangoFBT".into(),
    })
    .expect("archive with valid updater.packages should pass");
    assert!(rep.has_updater);
    assert!(rep.has_packages);

    // 2. packages.source="runtime" with allowHttp=false passes release validation; allowHttp=true fails in release.
    let runtime_https = serde_json::to_vec(&json!({
        "id": id,
        "name": "DangoFBT",
        "version": ver,
        "build": build,
        "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        "publicKey": pk,
        "packages": {
            "roots": [root_b],
            "source": "runtime",
            "allowHttp": false
        }
    }))
    .unwrap();
    assert!(validate_updater_config(&runtime_https, id, ver, Some(build), Some(&pk), true).is_ok());

    let runtime_http = serde_json::to_vec(&json!({
        "id": id,
        "name": "DangoFBT",
        "version": ver,
        "build": build,
        "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        "publicKey": pk,
        "packages": {
            "roots": [root_b],
            "source": "runtime",
            "allowHttp": true
        }
    }))
    .unwrap();
    assert!(
        validate_updater_config(&runtime_http, id, ver, Some(build), Some(&pk), true).is_err(),
        "packages.allowHttp=true must be rejected in release inspection"
    );
    assert!(
        validate_updater_config(&runtime_http, id, ver, Some(build), Some(&pk), false).is_ok(),
        "packages.allowHttp=true allowed only for non-release dev inspection"
    );

    // 3. Reject missing source: "runtime" when packages.roots is non-empty, while allowing top-level source: "runtime".
    let missing_source_doc = serde_json::to_vec(&json!({
        "id": id,
        "name": "DangoFBT",
        "version": ver,
        "build": build,
        "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        "publicKey": pk,
        "packages": {
            "roots": [root_b]
        }
    }))
    .unwrap();
    let missing_err =
        validate_updater_config(&missing_source_doc, id, ver, Some(build), Some(&pk), true)
            .expect_err("packages.roots without source: runtime must be rejected");
    assert!(
        missing_err.to_string().contains("\"source\": \"runtime\""),
        "expected clear runtime source error, got: {missing_err}"
    );

    let mut missing_src_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&pk), true);
    missing_src_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (missing_source_doc.clone(), 0o644),
    );
    let missing_src_zip = tmp.path().join("DangoFBT-missing-pkg-source.zip");
    write_zip(&missing_src_zip, "DangoFBT", &missing_src_files, &[]);
    assert!(
        inspect_archive(&InspectArchiveOptions {
            path: missing_src_zip,
            platform: Platform::WindowsX86_64,
            expected_id: id.into(),
            expected_version: ver.into(),
            expected_build: Some(build),
            expected_public_key: Some(pk.clone()),
            managed: false,
            require_updater: true,
            app_name: "DangoFBT".into(),
        })
        .is_err(),
        "inspect_archive must reject archive whose packages lacks source: runtime"
    );

    let top_level_runtime_doc = serde_json::to_vec(&json!({
        "id": id,
        "name": "DangoFBT",
        "version": ver,
        "build": build,
        "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        "source": "runtime",
        "publicKey": pk,
        "packages": {
            "roots": [root_b]
        }
    }))
    .unwrap();
    assert!(
        validate_updater_config(
            &top_level_runtime_doc,
            id,
            ver,
            Some(build),
            Some(&pk),
            true,
        )
        .is_ok(),
        "top-level source: runtime must satisfy packages runtime-source requirement"
    );

    // 4. Reject empty roots, duplicate roots, bad base64, and invalid source.
    for bad_packages in [
        json!({ "roots": [] }),
        json!({ "roots": [root_b] }),
        json!({ "roots": [root_b, root_b], "source": "runtime" }),
        json!({ "roots": ["not-valid-base64"], "source": "runtime" }),
        json!({ "roots": [format!(" {root_b} ")], "source": "runtime" }),
        json!({ "roots": [root_b], "source": "github" }),
        json!({ "roots": [root_b], "allowHttp": true }),
    ] {
        let doc = serde_json::to_vec(&json!({
            "id": id,
            "name": "DangoFBT",
            "version": ver,
            "build": build,
            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            "publicKey": pk,
            "packages": bad_packages
        }))
        .unwrap();
        assert!(
            validate_updater_config(&doc, id, ver, Some(build), Some(&pk), true).is_err(),
            "bad packages config must fail: {bad_packages}"
        );
    }
}

#[test]
fn fast_ota_channel_policy_build_progression_and_promotion_checks() {
    let tmp = TempDir::new("fast-ota-policy");
    let (secret, public) = test_keypair(91);
    let pkg_root = package_root_pubkey(12);
    let id = "dev.dangovr.dangofbt";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Fast OTA policy test.\n");

    let build_shell = |dir_name: &str, ver: &str, build: u64, channel: Channel| -> PathBuf {
        let mut files =
            base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&public), true);
        files.insert(
            "nsh/assets/nsh-updater.json".into(),
            (
                make_updater_json_with_package_roots(
                    id,
                    ver,
                    build,
                    &public,
                    false,
                    &[pkg_root.as_str()],
                ),
                0o644,
            ),
        );
        let zip_path = tmp
            .path()
            .join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
        write_zip(&zip_path, "DangoFBT", &files, &[]);
        let out = tmp.path().join(dir_name);
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), zip_path)],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: out.clone(),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .expect("build shell manifest");
        out.join("latest.json")
    };

    let stable_shell = build_shell("shell-stable", "27.1.0", 10, Channel::Stable);
    let beta_shell = build_shell("shell-beta", "27.1.0-beta.2", 12, Channel::Beta);
    let nightly_shell_old = build_shell("shell-nightly-19", "27.1.0-main.19", 19, Channel::Nightly);
    let nightly_shell = build_shell("shell-nightly-21", "27.1.0-main.21", 21, Channel::Nightly);

    let write_pkg = |ver: &str, build: u64| -> PathBuf {
        let p = tmp.path().join(format!("DangoFBT-{ver}.nshpkg"));
        write_file(
            &p,
            &build_test_nshpkg(id, ver, build, "export const v = 1;\n", 12),
        );
        p
    };

    let try_fast_ota = |out_name: &str, ver: &str, build: u64, channel: Channel, shell: &Path| {
        let pkg = write_pkg(ver, build);
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join(out_name),
            expected_build: build,
            commit_sha: "1111111111111111111111111111111111111111".into(),
            release_page: None,
            package: Some(pkg),
            package_roots: vec![pkg_root.clone()],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: Some(shell.to_path_buf()),
            max_delta_percent: None,
            native_abi_sha256: None,
        })
    };

    // 1. Invalid channel carry-forward MUST be rejected.
    assert!(
        try_fast_ota(
            "bad-beta-into-stable",
            "27.1.1",
            15,
            Channel::Stable,
            &beta_shell
        )
        .is_err(),
        "beta Shell must not be carried into stable Fast OTA"
    );
    assert!(
        try_fast_ota(
            "bad-nightly-into-stable",
            "27.1.1",
            25,
            Channel::Stable,
            &nightly_shell
        )
        .is_err(),
        "nightly Shell must not be carried into stable Fast OTA"
    );
    assert!(
        try_fast_ota(
            "bad-nightly-into-beta",
            "27.1.1-beta.1",
            25,
            Channel::Beta,
            &nightly_shell
        )
        .is_err(),
        "nightly Shell must not be carried into beta Fast OTA"
    );

    // 2. Non-increasing OTA build (package.build <= shell.build) MUST be rejected.
    assert!(
        try_fast_ota(
            "bad-equal-build",
            "27.1.1",
            10,
            Channel::Stable,
            &stable_shell
        )
        .is_err(),
        "package.build == shell.build must be rejected for Fast OTA"
    );
    assert!(
        try_fast_ota(
            "bad-lower-build",
            "27.1.1",
            9,
            Channel::Stable,
            &stable_shell
        )
        .is_err(),
        "package.build < shell.build must be rejected for Fast OTA"
    );

    // 3. Unsigned or tampered --shell-manifest MUST be rejected.
    let unsigned_dir = tmp.path().join("unsigned-shell");
    fs::create_dir_all(&unsigned_dir).unwrap();
    fs::copy(&stable_shell, unsigned_dir.join("latest.json")).unwrap();
    assert!(
        try_fast_ota(
            "bad-unsigned-shell",
            "27.1.1",
            15,
            Channel::Stable,
            &unsigned_dir.join("latest.json"),
        )
        .is_err(),
        "unsigned --shell-manifest missing .sig must be rejected"
    );
    write_file(&unsigned_dir.join("latest.json.sig"), b"not-a-valid-sig");
    assert!(
        try_fast_ota(
            "bad-sig-shell",
            "27.1.1",
            15,
            Channel::Stable,
            &unsigned_dir.join("latest.json"),
        )
        .is_err(),
        "tampered --shell-manifest signature must be rejected"
    );

    // 4. Valid channel carry-forward policies MUST succeed.
    try_fast_ota(
        "ok-stable-into-stable",
        "27.1.1",
        11,
        Channel::Stable,
        &stable_shell,
    )
    .expect("stable Shell into stable Fast OTA");
    try_fast_ota(
        "ok-stable-into-beta",
        "27.1.1-beta.1",
        13,
        Channel::Beta,
        &stable_shell,
    )
    .expect("stable Shell into beta Fast OTA");
    try_fast_ota(
        "ok-stable-into-nightly",
        "27.1.1-main.14",
        14,
        Channel::Nightly,
        &stable_shell,
    )
    .expect("stable Shell into nightly Fast OTA");
    try_fast_ota(
        "ok-beta-into-nightly",
        "27.1.0-main.15",
        15,
        Channel::Nightly,
        &beta_shell,
    )
    .expect("beta Shell into nightly Fast OTA");

    // 5. check_promotion: effective_release_build = max(shell_build, package_build),
    // chained Fast OTA passes, and Shell downgrade is rejected!
    try_fast_ota(
        "ota-25",
        "27.1.0-main.25",
        25,
        Channel::Nightly,
        &nightly_shell,
    )
    .expect("build OTA 25 on Shell 21");
    try_fast_ota(
        "ota-26",
        "27.1.0-main.26",
        26,
        Channel::Nightly,
        &tmp.path().join("ota-25/latest.json"),
    )
    .expect("build chained OTA 26 carrying Shell 21 from live OTA 25");
    try_fast_ota(
        "ota-27-old-shell",
        "27.1.0-main.27",
        27,
        Channel::Nightly,
        &nightly_shell_old,
    )
    .expect("build OTA 27 carrying older Shell 19");

    // Chained Fast OTA (Shell 21, Pkg 26) promoting over live (Shell 21, Pkg 25) -> PASS!
    let promotion = CheckPromotionOptions {
        candidate_feed_dir: tmp.path().join("ota-26"),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        require_platforms: vec!["windows-x86_64".into()],
        candidate_build: Some(26),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: None,
        live_beta_build: None,
        live_nightly_manifest: Some(tmp.path().join("ota-25/latest.json")),
        live_nightly_build: None,
        package_roots: vec![],
    };
    let promo_chained = check_promotion(&promotion)
        .expect("chained Fast OTA with higher package build and equal shell build passes");
    assert_eq!(promo_chained.version, "27.1.0-main.26");

    let pinned = tmp.path().join("pinned");
    let mut live: serde_json::Value =
        serde_json::from_slice(&fs::read(tmp.path().join("ota-25/latest.json")).unwrap()).unwrap();
    live["channel"] = json!("nightly");
    let body = serde_json::to_vec(&live).unwrap();
    write_file(&pinned.join("latest.json"), &body);
    write_file(
        &pinned.join("latest.json.sig"),
        nsh_updater::sign(&secret, &body).unwrap().as_bytes(),
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            live_nightly_manifest: Some(pinned.join("latest.json")),
            ..promotion
        })
        .is_err(),
        "a live Fast OTA feed pinned to nightly cannot be consumed by the runtime package client"
    );

    // Shell downgrade (Shell 19, Pkg 27) promoting over live (Shell 21, Pkg 25) -> REJECTED!
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: tmp.path().join("ota-27-old-shell"),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec!["windows-x86_64".into()],
            candidate_build: Some(27),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: Some(tmp.path().join("ota-25/latest.json")),
            live_nightly_build: None,
            package_roots: vec![pkg_root.clone()],
        })
        .is_err(),
        "Fast OTA carrying an older Shell build (19 < 21) must be rejected as a Shell downgrade"
    );

    // Non-increasing effective build (Pkg 25 vs live Pkg 26) -> REJECTED!
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: tmp.path().join("ota-25"),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public,
            channel: Channel::Nightly,
            require_platforms: vec!["windows-x86_64".into()],
            candidate_build: Some(25),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: Some(tmp.path().join("ota-26/latest.json")),
            live_nightly_build: None,
            package_roots: vec![pkg_root],
        })
        .is_err(),
        "candidate effective build 25 must not promote over live effective build 26"
    );
}

#[test]
fn package_compatibility_rejects_missing_roots_wrong_root_and_incompatible_host() {
    let tmp = TempDir::new("pkg-compat");
    let (secret, public) = test_keypair(93);
    let pkg_root = package_root_pubkey(15);
    let wrong_root = package_root_pubkey(99);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0-beta.2";
    let build = 11;
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Compat checks.\n");

    let pkg_ok = tmp.path().join(format!("DangoFBT-{ver}.nshpkg"));
    write_file(
        &pkg_ok,
        &build_test_nshpkg(id, ver, build, "export const ok = 1;\n", 15),
    );

    // 1. Shell archive WITHOUT packages.roots MUST be rejected when building with --package.
    let no_pkg_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&public), true);
    let no_pkg_zip = tmp
        .path()
        .join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    write_zip(&no_pkg_zip, "DangoFBT", &no_pkg_files, &[]);
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Beta,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), no_pkg_zip.clone())],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("out-no-roots"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_ok.clone()),
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Shell archive without packages.roots must be rejected when --package is given"
    );

    // 2. Shell archive with WRONG packages.roots (does not certify .nshpkg) MUST be rejected.
    let mut wrong_root_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&public), true);
    wrong_root_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(
                id,
                ver,
                build,
                &public,
                false,
                &[wrong_root.as_str()],
            ),
            0o644,
        ),
    );
    let wrong_root_zip = tmp.path().join("wrong-root-windows-x86_64.zip");
    write_zip(&wrong_root_zip, "DangoFBT", &wrong_root_files, &[]);
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Beta,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), wrong_root_zip)],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("out-wrong-root"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_ok.clone()),
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Shell archive trusting wrong root key must reject .nshpkg"
    );

    // 3. Valid Shell archive with matching packages.roots + nshVersion "0.11.0".
    let mut good_files =
        base_package_files(Platform::WindowsX86_64, id, ver, build, Some(&public), true);
    good_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(
                id,
                ver,
                build,
                &public,
                false,
                &[pkg_root.as_str()],
            ),
            0o644,
        ),
    );
    let app_json_with_nsh_ver = serde_json::to_vec_pretty(&json!({
        "name": "DangoFBT",
        "id": id,
        "version": ver,
        "build": build,
        "nshVersion": "0.11.0",
    }))
    .unwrap();
    good_files.insert("nsh/app.json".into(), (app_json_with_nsh_ver, 0o644));
    let good_zip = tmp.path().join("good-windows-x86_64.zip");
    write_zip(&good_zip, "DangoFBT", &good_files, &[]);

    // 4. Incompatible requirements against real host profile MUST be rejected (no fake host echo!):
    //    (a) minRuntime 0.11.1 > Shell archive's nshVersion 0.11.0
    //    (b) requires dangofbt-native 28.0.0 > Shell version 27.1.0-beta.2
    //    (c) requires missing runtime part "plot"
    for (label, min_rt, native_ver, part) in [
        ("newer-runtime", "0.11.1", "27.1.0", "websocket"),
        ("incompatible-nshm", "0.11.0", "28.0.0", "websocket"),
        ("missing-part", "0.11.0", "27.1.0", "plot"),
    ] {
        let bad_pkg = tmp.path().join(format!("bad-{label}.nshpkg"));
        write_file(
            &bad_pkg,
            &build_test_nshpkg_custom(
                id,
                ver,
                build,
                "export const x = 1;\n",
                15,
                min_rt,
                native_ver,
                part,
            ),
        );
        assert!(
            build_manifest(&BuildManifestOptions {
                id: id.into(),
                version: ver.into(),
                channel: Channel::Beta,
                base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
                notes_path: notes.clone(),
                localized_notes: vec![],
                assets: vec![("windows-x86_64".into(), good_zip.clone())],
                links: vec![],
                secret_key: secret.clone(),
                expected_public_key: public.clone(),
                embedded_public_key: None,
                require_platforms: vec!["windows-x86_64".into()],
                out_dir: tmp.path().join(format!("out-{label}")),
                expected_build: build,
                commit_sha: SOURCE_SHA.into(),
                release_page: None,
                package: Some(bad_pkg),
                package_roots: vec![],
                previous_assets: vec![],
                previous_packages: vec![],
                shell_manifest: None,
                max_delta_percent: None,
                native_abi_sha256: None,
            })
            .is_err(),
            "incompatible package requirement must be rejected: {label}"
        );
    }

    // 5. Fast OTA (--shell-manifest) with wrong --package-root MUST fail, AND Fast OTA against
    //    a Shell manifest lacking verified shellCapabilities MUST fail.
    let shell_feed = tmp.path().join("shell-base");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Beta,
        base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64".into(), good_zip)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: shell_feed.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: Some(pkg_ok),
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build valid co-released Shell + Package");

    let pkg_v3 = tmp.path().join("DangoFBT-27.1.0-beta.3.nshpkg");
    write_file(
        &pkg_v3,
        &build_test_nshpkg(id, "27.1.0-beta.3", 12, "export const v = 3;\n", 15),
    );
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.3".into(),
            channel: Channel::Beta,
            base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-beta.3".into(),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("wrong-package-root"),
            expected_build: 12,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_v3.clone()),
            package_roots: vec![wrong_root],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: Some(shell_feed.join("latest.json")),
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Fast OTA must reject wrong --package-root"
    );

    // Shell manifest built without packages.roots omits shellCapabilities and cannot host Fast OTA.
    let no_caps_shell_feed = tmp.path().join("shell-without-caps");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Beta,
        base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![("windows-x86_64".into(), no_pkg_zip)],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into()],
        out_dir: no_caps_shell_feed.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build Shell-only manifest without packages.roots");
    let no_caps_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(no_caps_shell_feed.join("latest.json")).unwrap()).unwrap();
    assert!(
        no_caps_doc.get("shellCapabilities").is_none(),
        "Shell manifest without packages.roots must omit shellCapabilities"
    );
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.3".into(),
            channel: Channel::Beta,
            base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-beta.3".into(),
            notes_path: notes,
            localized_notes: vec![],
            assets: vec![],
            links: vec![],
            secret_key: secret,
            expected_public_key: public,
            embedded_public_key: None,
            require_platforms: vec!["windows-x86_64".into()],
            out_dir: tmp.path().join("fast-ota-no-caps"),
            expected_build: 12,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_v3),
            package_roots: vec![pkg_root],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: Some(no_caps_shell_feed.join("latest.json")),
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Fast OTA against Shell manifest without shellCapabilities must be rejected"
    );
}

#[test]
fn oversized_package_deltas_skip_gracefully_for_both_base_and_target() {
    let tmp = TempDir::new("oversized-pkg-delta");
    let id = "dev.dangovr.dangofbt";

    // Build one normal package and one valid compressed .nshpkg whose raw uncompressed
    // encoding strictly exceeds PACKAGE_PATCH_LIMIT (32 MiB).
    let oversized_len = (nsh_updater::delta::PACKAGE_PATCH_LIMIT as usize) + 1024;
    let oversized_source = "a".repeat(oversized_len);
    let oversized_base = tmp.path().join("oversized-base.nshpkg");
    let oversized_target = tmp.path().join("oversized-target.nshpkg");
    let normal_base = tmp.path().join("normal-base.nshpkg");
    let normal_target = tmp.path().join("normal-target.nshpkg");

    let oversized_v1 = build_test_nshpkg(id, "27.1.0-beta.1", 10, &oversized_source, 17);
    let oversized_v2 = build_test_nshpkg(id, "27.1.0-beta.2", 11, &oversized_source, 17);
    assert!(
        nsh_package::raw_size(&oversized_v1).unwrap() > nsh_updater::delta::PACKAGE_PATCH_LIMIT
    );
    write_file(&oversized_base, &oversized_v1);
    write_file(&oversized_target, &oversized_v2);
    write_file(
        &normal_base,
        &build_test_nshpkg(id, "27.1.0-beta.1", 10, "export const a = 1;\n", 17),
    );
    write_file(
        &normal_target,
        &build_test_nshpkg(id, "27.1.0-beta.2", 11, "export const a = 2;\n", 17),
    );

    // 1. Oversized baseline -> normal target gracefully skips (Ok(SkippedTooLarge)).
    let out_base_big = tmp.path().join("skip-base-big.delta");
    let res_base_big =
        build_package_delta(&oversized_base, &normal_target, &out_base_big, None, 65)
            .expect("oversized baseline must return Ok(SkippedTooLarge), not Err");
    assert!(matches!(res_base_big, DeltaOutcome::SkippedTooLarge { .. }));
    assert!(!out_base_big.exists());

    // 2. Normal baseline -> oversized target gracefully skips (Ok(SkippedTooLarge)).
    let out_target_big = tmp.path().join("skip-target-big.delta");
    let res_target_big =
        build_package_delta(&normal_base, &oversized_target, &out_target_big, None, 65)
            .expect("oversized target must return Ok(SkippedTooLarge), not Err");
    assert!(matches!(
        res_target_big,
        DeltaOutcome::SkippedTooLarge { .. }
    ));
    assert!(!out_target_big.exists());
}

#[test]
fn max_delta_percent_zero_and_over_hundred_rejected_on_both_cli_commands() {
    let tmp = TempDir::new("max-delta-pct-cli");
    let (secret, public) = test_keypair(95);
    let key_file = tmp.path().join("release.secret");
    write_file(&key_file, secret.as_bytes());
    let id = "dev.dangovr.dangofbt";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Notes.\n");
    let setup = tmp.path().join("DangoFBT-27.1.0-windows-x86_64-setup.exe");
    write_file(&setup, b"MZ-setup-payload");

    let pkg_a = tmp.path().join("a.nshpkg");
    let pkg_b = tmp.path().join("b.nshpkg");
    write_file(&pkg_a, &build_test_nshpkg(id, "27.1.0-beta.1", 10, "a", 19));
    write_file(&pkg_b, &build_test_nshpkg(id, "27.1.0-beta.2", 11, "b", 19));

    for bad_pct in ["0", "101"] {
        let delta_err = cli::run(&[
            "build-delta".into(),
            "--base".into(),
            pkg_a.display().to_string(),
            "--target".into(),
            pkg_b.display().to_string(),
            "--out".into(),
            tmp.path()
                .join(format!("out-{bad_pct}.delta"))
                .display()
                .to_string(),
            "--max-delta-percent".into(),
            bad_pct.into(),
        ])
        .expect_err("build-delta must reject invalid --max-delta-percent");
        assert!(
            matches!(delta_err, dangofbt_release::Error::InvalidArgument(_)),
            "build-delta --max-delta-percent {bad_pct} error: {delta_err}"
        );

        let manifest_err = cli::run(&[
            "build-manifest".into(),
            "--id".into(),
            id.into(),
            "--version".into(),
            "27.1.0".into(),
            "--channel".into(),
            "stable".into(),
            "--base-url".into(),
            "https://updates.example.org/dangofbt/releases/v27.1.0".into(),
            "--notes".into(),
            notes.display().to_string(),
            "--asset".into(),
            format!("windows-x86_64-setup={}", setup.display()),
            "--secret-key-file".into(),
            key_file.display().to_string(),
            "--expected-public-key".into(),
            public.clone(),
            "--expected-build".into(),
            "10".into(),
            "--commit-sha".into(),
            SOURCE_SHA.into(),
            "--max-delta-percent".into(),
            bad_pct.into(),
            "--out".into(),
            tmp.path()
                .join(format!("feed-{bad_pct}"))
                .display()
                .to_string(),
        ])
        .expect_err("build-manifest must reject invalid --max-delta-percent");
        assert!(
            matches!(manifest_err, dangofbt_release::Error::InvalidArgument(_)),
            "build-manifest --max-delta-percent {bad_pct} error: {manifest_err}"
        );
    }

    // Omitting --max-delta-percent defaults cleanly to 65.
    let ok = cli::run(&[
        "build-manifest".into(),
        "--id".into(),
        id.into(),
        "--version".into(),
        "27.1.0".into(),
        "--channel".into(),
        "stable".into(),
        "--base-url".into(),
        "https://updates.example.org/dangofbt/releases/v27.1.0".into(),
        "--notes".into(),
        notes.display().to_string(),
        "--asset".into(),
        format!("windows-x86_64-setup={}", setup.display()),
        "--secret-key-file".into(),
        key_file.display().to_string(),
        "--expected-public-key".into(),
        public,
        "--expected-build".into(),
        "10".into(),
        "--commit-sha".into(),
        SOURCE_SHA.into(),
        "--out".into(),
        tmp.path().join("feed-default").display().to_string(),
    ])
    .expect("build-manifest omitting --max-delta-percent must succeed with default 65");
    assert!(ok.contains("build-manifest ok"));
}

#[test]
fn multi_platform_host_profile_nsh_lock_and_fast_ota_shell_capabilities_enforcement() {
    let tmp = TempDir::new("multi-platform-caps");
    let (secret, public) = test_keypair(97);
    let pkg_root = package_root_pubkey(21);
    let wrong_root = package_root_pubkey(22);
    let id = "dev.dangovr.dangofbt";
    let ver = "27.1.0-beta.2";
    let build = 11;
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Multi-platform capability checks.\n");

    let build_custom_nshpkg = |pkg_ver: &str, pkg_build: u64, min_rt: &str, req_mod: &str| {
        let root = nsh_package::SecretKey::from_base64(&B64.encode([22u8; 32])).expect("root");
        let rel = nsh_package::SecretKey::from_base64(&B64.encode([21u8; 32])).expect("release");
        let cert = nsh_package::certify(&root, &rel.public(), &["*".into()], 0, u64::MAX);
        let app = nsh_package::App {
            id: id.into(),
            name: "DangoFBT".into(),
            version: pkg_ver.into(),
            build: pkg_build,
        };
        let contents = nsh_package::Contents::new(app, "export const x = 1;\n")
            .min_runtime(min_rt)
            .require(req_mod, nsh_package::NshmRequirement::new("27.1.0"))
            .part("websocket");
        nsh_package::build(&contents, &rel, &cert).expect("build custom nshpkg")
    };

    // Windows platform (#1): nshVersion 0.11.1, links custom-bridge via nsh.lock, trusts pkg_root.
    let mut win_files = base_package_files(
        Platform::WindowsX86_64,
        id,
        ver,
        build,
        Some(&public),
        false,
    );
    win_files.insert(
        "nsh/app.json".into(),
        (
            serde_json::to_vec_pretty(&json!({
                "name": "DangoFBT",
                "id": id,
                "version": ver,
                "build": build,
                "nshVersion": "0.11.1",
                "features": ["websocket", "crypto"]
            }))
            .unwrap(),
            0o644,
        ),
    );
    win_files.insert(
        "nsh/nsh.lock".into(),
        (
            serde_json::to_vec_pretty(&json!({
                "version": 2,
                "packages": [
                    { "name": "dangofbt-native", "module": "dangofbt-native", "version": ver },
                    { "name": "custom-bridge", "module": "custom-bridge", "version": ver }
                ]
            }))
            .unwrap(),
            0o644,
        ),
    );
    win_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (
            make_updater_json_with_package_roots(id, ver, build, &public, false, &[&pkg_root]),
            0o644,
        ),
    );
    // Add matching standalone-inventory.json covering all files including nsh/nsh.lock.
    let mut inv_paths: Vec<String> = win_files.keys().cloned().collect();
    inv_paths.push("nsh/assets/standalone-inventory.json".into());
    inv_paths.sort();
    win_files.insert(
        "nsh/assets/standalone-inventory.json".into(),
        (
            serde_json::to_vec_pretty(&json!({
                "schemaVersion": 1,
                "distribution": "standalone",
                "platform": "windows-x86_64",
                "appId": id,
                "version": ver,
                "build": build,
                "files": inv_paths,
            }))
            .unwrap(),
            0o644,
        ),
    );
    let win_zip = tmp
        .path()
        .join(format!("DangoFBT-{ver}-windows-x86_64.zip"));
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);

    let make_mac_tar = |name: &str, app_json: serde_json::Value, roots: &[&str]| -> PathBuf {
        let mut mac_files =
            base_package_files(Platform::MacosAarch64, id, ver, build, Some(&public), false);
        mac_files.insert(
            "Contents/Resources/nsh/app.json".into(),
            (serde_json::to_vec_pretty(&app_json).unwrap(), 0o644),
        );
        mac_files.insert(
            "Contents/Resources/nsh/assets/nsh-updater.json".into(),
            (
                make_updater_json_with_package_roots(id, ver, build, &public, false, roots),
                0o644,
            ),
        );
        let p = tmp.path().join(name);
        write_tar_gz(&p, "DangoFBT.app", &mac_files);
        p
    };

    // Case 1: Platform #2 (macOS) has older nshVersion 0.11.0 -> package requiring minRuntime 0.11.1 MUST fail.
    let mac_older_rt = make_mac_tar(
        "DangoFBT-27.1.0-beta.2-macos-aarch64-oldrt.tar.gz",
        json!({
            "name": "DangoFBT",
            "id": id,
            "version": ver,
            "build": build,
            "nshVersion": "0.11.0",
            "dependencies": {
                "dangofbt-native": { "version": "=27.1.0-beta.2" },
                "custom-bridge": { "version": "=27.1.0-beta.2" }
            }
        }),
        &[&pkg_root],
    );
    let pkg_rt_0111 = tmp.path().join("DangoFBT-27.1.0-beta.2-rt0111.nshpkg");
    write_file(
        &pkg_rt_0111,
        &build_custom_nshpkg(ver, build, "0.11.1", "custom-bridge"),
    );
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Beta,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![
                ("windows-x86_64".into(), win_zip.clone()),
                ("macos-aarch64".into(), mac_older_rt.clone()),
            ],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("out-old-rt"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_rt_0111.clone()),
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "platform #2 with older nshVersion must reject minRuntime 0.11.1"
    );

    // Case 2: Platform #2 lacks packages.roots -> co-released --package MUST fail.
    let mac_no_roots = make_mac_tar(
        "DangoFBT-27.1.0-beta.2-macos-aarch64-noroots.tar.gz",
        json!({
            "name": "DangoFBT",
            "id": id,
            "version": ver,
            "build": build,
            "nshVersion": "0.11.1",
            "dependencies": {
                "custom-bridge": { "version": "=27.1.0-beta.2" }
            }
        }),
        &[],
    );
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel: Channel::Beta,
            base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![
                ("windows-x86_64".into(), win_zip.clone()),
                ("macos-aarch64".into(), mac_no_roots),
            ],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("out-mac-no-roots"),
            expected_build: build,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_rt_0111.clone()),
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "platform #2 without packages.roots must reject --package"
    );

    // Case 3: Platform #2 has mismatched package root -> MUST fail both direct AND Fast OTA.
    let mac_wrong_root = make_mac_tar(
        "DangoFBT-27.1.0-beta.2-macos-aarch64-wrongroot.tar.gz",
        json!({
            "name": "DangoFBT",
            "id": id,
            "version": ver,
            "build": build,
            "nshVersion": "0.11.1",
            "dependencies": {
                "custom-bridge": { "version": "=27.1.0-beta.2" }
            }
        }),
        &[&wrong_root],
    );
    let shell_mixed_roots = tmp.path().join("shell-mixed-roots");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Beta,
        base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![
            ("windows-x86_64".into(), win_zip.clone()),
            ("macos-aarch64".into(), mac_wrong_root),
        ],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec![],
        out_dir: shell_mixed_roots.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("Shell-only manifest records both platforms' distinct roots");

    let pkg_v3 = tmp.path().join("DangoFBT-27.1.0-beta.3.nshpkg");
    write_file(
        &pkg_v3,
        &build_custom_nshpkg("27.1.0-beta.3", 12, "0.11.1", "custom-bridge"),
    );
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.3".into(),
            channel: Channel::Beta,
            base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-beta.3".into(),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("ota-mixed-roots"),
            expected_build: 12,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_v3.clone()),
            package_roots: vec![pkg_root.clone()],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: Some(shell_mixed_roots.join("latest.json")),
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Fast OTA must reject when platform #2 recorded mismatched packageRoots"
    );

    // Case 4: Platform #2 omits custom-bridge via targets filter -> Fast OTA requiring custom-bridge MUST fail,
    // while both platforms linking custom-bridge via nsh.lock/app.json SUCCEED!
    let mac_win_only_mod = make_mac_tar(
        "DangoFBT-27.1.0-beta.2-macos-aarch64-winonly.tar.gz",
        json!({
            "name": "DangoFBT",
            "id": id,
            "version": ver,
            "build": build,
            "nshVersion": "0.11.1",
            "dependencies": {
                "dangofbt-native": { "version": "=27.1.0-beta.2" },
                "custom-bridge": { "version": "=27.1.0-beta.2", "targets": ["windows", "linux"] }
            }
        }),
        &[&pkg_root],
    );
    let shell_missing_mod = tmp.path().join("shell-missing-mod");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Beta,
        base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![
            ("windows-x86_64".into(), win_zip.clone()),
            ("macos-aarch64".into(), mac_win_only_mod),
        ],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec![],
        out_dir: shell_missing_mod.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: None,
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("build multi-platform Shell");
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.3".into(),
            channel: Channel::Beta,
            base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-beta.3".into(),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: tmp.path().join("ota-missing-mod"),
            expected_build: 12,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: Some(pkg_v3.clone()),
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: Some(shell_missing_mod.join("latest.json")),
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err(),
        "Fast OTA requiring custom-bridge must fail when macOS platform does not link it"
    );

    // Both platforms compatible (Windows via nsh.lock, macOS via app.json dependencies) -> PASSES!
    let mac_compat = make_mac_tar(
        "DangoFBT-27.1.0-beta.2-macos-aarch64-compat.tar.gz",
        json!({
            "name": "DangoFBT",
            "id": id,
            "version": ver,
            "build": build,
            "nshVersion": "0.11.1",
            "dependencies": {
                "dangofbt-native": { "version": "=27.1.0-beta.2" },
                "custom-bridge": { "version": "=27.1.0-beta.2" }
            }
        }),
        &[&pkg_root],
    );
    let shell_compat = tmp.path().join("shell-compat");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: ver.into(),
        channel: Channel::Beta,
        base_url: format!("https://updates.example.org/dangofbt/releases/v{ver}"),
        notes_path: notes.clone(),
        localized_notes: vec![],
        assets: vec![
            ("windows-x86_64".into(), win_zip),
            ("macos-aarch64".into(), mac_compat),
        ],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec![],
        out_dir: shell_compat.clone(),
        expected_build: build,
        commit_sha: SOURCE_SHA.into(),
        release_page: None,
        package: Some(pkg_rt_0111),
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("both platforms linking custom-bridge via nsh.lock/app.json pass");

    // And Fast OTA carrying shell_compat also passes with beta GitHub releasePage!
    let ota_compat = tmp.path().join("ota-compat");
    build_manifest(&BuildManifestOptions {
        id: id.into(),
        version: "27.1.0-beta.3".into(),
        channel: Channel::Beta,
        base_url: "https://updates.example.org/dangofbt/releases/v27.1.0-beta.3".into(),
        notes_path: notes,
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret,
        expected_public_key: public,
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "macos-aarch64".into()],
        out_dir: ota_compat.clone(),
        expected_build: 12,
        commit_sha: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        release_page: Some(
            "https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.0-beta.3".into(),
        ),
        package: Some(pkg_v3),
        package_roots: vec![],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: Some(shell_compat.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("Fast OTA against compatible multi-platform shell passes");
    let ota_compat_doc: serde_json::Value =
        serde_json::from_slice(&fs::read(ota_compat.join("latest.json")).unwrap()).unwrap();
    assert_eq!(
        ota_compat_doc["releasePage"],
        "https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.0-beta.3"
    );
    assert_eq!(ota_compat_doc["version"], "27.1.0-beta.2");
    assert_eq!(ota_compat_doc["package"]["version"], "27.1.0-beta.3");
}

#[test]
fn check_promotion_permits_paired_same_core_same_commit_beta_and_nightly() {
    let tmp = TempDir::new("paired-beta-nightly");
    let (secret, public) = test_keypair(98);
    let id = "dev.dangovr.dangofbt";
    let sha_a = "1111111111111111111111111111111111111111";
    let sha_b = "2222222222222222222222222222222222222222";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Paired beta + nightly promotion test.\n");

    let build_feed = |dir: &str, ver: &str, build: u64, channel: Channel, sha: &str| -> PathBuf {
        let setup = tmp
            .path()
            .join(format!("DangoFBT-{ver}-windows-x86_64-setup.exe"));
        write_file(&setup, format!("setup-{ver}-{sha}").as_bytes());
        let out = tmp.path().join(dir);
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: ver.into(),
            channel,
            base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ver}"),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64-setup".into(), setup)],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: public.clone(),
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: out.clone(),
            expected_build: build,
            commit_sha: sha.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .expect("build test feed");
        out
    };

    let beta_20_a = build_feed("beta-20-a", "27.1.0-beta.4", 20, Channel::Beta, sha_a);
    let nightly_20_a = build_feed(
        "nightly-20-a",
        "27.1.0-main.20",
        20,
        Channel::Nightly,
        sha_a,
    );
    let nightly_20_b = build_feed(
        "nightly-20-b",
        "27.1.0-main.20",
        20,
        Channel::Nightly,
        sha_b,
    );
    let beta_20_b = build_feed("beta-20-b", "27.1.0-beta.4", 20, Channel::Beta, sha_b);
    let beta_20_prev_same = build_feed("beta-20-prev", "27.1.0-beta.3", 20, Channel::Beta, sha_a);
    let beta_19_a = build_feed("beta-19-a", "27.1.0-beta.3", 19, Channel::Beta, sha_a);
    let nightly_19_a = build_feed(
        "nightly-19-a",
        "27.1.0-main.19",
        19,
        Channel::Nightly,
        sha_a,
    );
    let nightly_20_diff_core = build_feed(
        "nightly-20-diff-core",
        "27.2.0-main.20",
        20,
        Channel::Nightly,
        sha_a,
    );
    let stable_20_a = build_feed("stable-20-a", "27.1.0", 20, Channel::Stable, sha_a);

    // 1. Promote beta first, then paired nightly with exact same core, build 20, and commit sha_a -> PASS.
    check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: nightly_20_a.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        require_platforms: vec![],
        candidate_build: Some(20),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(beta_20_a.join("latest.json")),
        live_beta_build: None,
        live_nightly_manifest: Some(nightly_19_a.join("latest.json")),
        live_nightly_build: None,
        package_roots: vec![],
    })
    .expect("paired nightly after beta with same core and commit must pass");

    // 2. Promote nightly first, then paired beta with exact same core, build 20, and commit sha_a -> PASS.
    check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: beta_20_a.clone(),
        candidate_assets_dir: None,
        expected_id: id.into(),
        expected_public_key: public.clone(),
        channel: Channel::Beta,
        require_platforms: vec![],
        candidate_build: Some(20),
        live_stable_manifest: None,
        live_stable_build: None,
        live_beta_manifest: Some(beta_19_a.join("latest.json")),
        live_beta_build: None,
        live_nightly_manifest: Some(nightly_20_a.join("latest.json")),
        live_nightly_build: None,
        package_roots: vec![],
    })
    .expect("paired beta after nightly with same core and commit must pass");

    // 3. Mismatched commit SHA -> REJECTED in both directions.
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: beta_20_a.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Beta,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: Some(nightly_20_b.join("latest.json")),
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "beta with mismatched commitSha must not share build with nightly"
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: nightly_20_a.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(beta_20_b.join("latest.json")),
            live_beta_build: None,
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "nightly with mismatched commitSha must not share build with beta"
    );

    // 4. Different SemVer core (even with identical commit & build) -> REJECTED.
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: beta_20_a.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Beta,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: Some(nightly_20_diff_core.join("latest.json")),
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "different core beta/nightly must not share equal build"
    );

    // 5. Same-channel equal build (different manifest bytes) -> REJECTED.
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: beta_20_a.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Beta,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(beta_20_prev_same.join("latest.json")),
            live_beta_build: None,
            live_nightly_manifest: None,
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "same-channel equal build on beta must be rejected"
    );
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: nightly_20_a.clone(),
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public.clone(),
            channel: Channel::Nightly,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: None,
            live_beta_build: None,
            live_nightly_manifest: Some(nightly_20_b.join("latest.json")),
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "same-channel equal build on nightly must be rejected"
    );

    // 6. Stable channel equal build -> REJECTED even with same core & commit.
    assert!(
        check_promotion(&CheckPromotionOptions {
            candidate_feed_dir: stable_20_a,
            candidate_assets_dir: None,
            expected_id: id.into(),
            expected_public_key: public,
            channel: Channel::Stable,
            require_platforms: vec![],
            candidate_build: Some(20),
            live_stable_manifest: None,
            live_stable_build: None,
            live_beta_manifest: Some(beta_20_a.join("latest.json")),
            live_beta_build: None,
            live_nightly_manifest: Some(nightly_20_a.join("latest.json")),
            live_nightly_build: None,
            package_roots: vec![],
        })
        .is_err(),
        "stable must strictly exceed live beta/nightly builds"
    );
}

#[test]
fn build_manifest_atomic_staging_leaves_no_partial_files_on_failure() {
    let tmp = TempDir::new("atomic-staging");
    let (secret, public) = test_keypair(99);
    let (_, wrong_public) = test_keypair(100);
    let id = "dev.dangovr.dangofbt";
    let notes = tmp.path().join("notes.md");
    write_file(&notes, b"- Atomic staging test.\n");

    let shared_bin: Vec<u8> = (0..32_768u32)
        .flat_map(|i| i.wrapping_mul(1103515245).to_le_bytes())
        .collect();
    let mut updated_bin = shared_bin.clone();
    updated_bin[512..528].copy_from_slice(b"ATOMIC-STAGE-V2!");

    let mut win_v1 = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.1",
        10,
        Some(&public),
        true,
    );
    win_v1.insert("DangoFBT.exe".into(), (shared_bin.clone(), 0o755));
    let win_v1_zip = tmp.path().join("DangoFBT-27.1.0-beta.1-windows-x86_64.zip");
    write_zip(&win_v1_zip, "DangoFBT", &win_v1, &[]);

    let mut win_v2 = base_package_files(
        Platform::WindowsX86_64,
        id,
        "27.1.0-beta.2",
        11,
        Some(&public),
        true,
    );
    win_v2.insert("DangoFBT.exe".into(), (updated_bin.clone(), 0o755));
    let win_v2_zip = tmp.path().join("DangoFBT-27.1.0-beta.2-windows-x86_64.zip");
    write_zip(&win_v2_zip, "DangoFBT", &win_v2, &[]);

    // 1. Failing due to bad signing key leaves zero files in out_dir.
    let bad_key_out = tmp.path().join("out-bad-key");
    fs::create_dir_all(&bad_key_out).unwrap();
    assert!(
        build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.2".into(),
            channel: Channel::Beta,
            base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-beta.2".into(),
            notes_path: notes.clone(),
            localized_notes: vec![],
            assets: vec![("windows-x86_64".into(), win_v2_zip.clone())],
            links: vec![],
            secret_key: secret.clone(),
            expected_public_key: wrong_public,
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: bad_key_out.clone(),
            expected_build: 11,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![("windows-x86_64".into(), win_v1_zip.clone())],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .is_err()
    );
    assert_eq!(
        fs::read_dir(&bad_key_out).unwrap().count(),
        0,
        "bad key failure must leave zero files or temp dirs in out_dir"
    );

    // 2. Second archive delta failing AFTER first archive delta succeeded inside temp staging
    //    must leave ZERO partial .delta, latest.json, or staging directories in out_dir.
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;

        let mut linux_v2 = base_package_files(
            Platform::LinuxX86_64,
            id,
            "27.1.0-beta.2",
            11,
            Some(&public),
            true,
        );
        linux_v2.insert("DangoFBT".into(), (updated_bin, 0o755));
        let linux_v2_tar = tmp
            .path()
            .join("DangoFBT-27.1.0-beta.2-linux-x86_64.tar.gz");
        write_tar_gz(&linux_v2_tar, "DangoFBT", &linux_v2);

        // Baseline #2 is a directory with valid nsh/app.json (passes upfront planning)
        // plus a non-UTF-8 entry (causes nsh_updater::delta::base to fail after delta #1 succeeds).
        let linux_v1_dir = tmp.path().join("linux-v1-broken-dir");
        let linux_v1_files = base_package_files(
            Platform::LinuxX86_64,
            id,
            "27.1.0-beta.1",
            10,
            Some(&public),
            true,
        );
        write_dir(&linux_v1_dir, &linux_v1_files);
        let non_utf8_file = linux_v1_dir.join(OsStr::from_bytes(b"corrupt-\xff-name"));
        fs::write(&non_utf8_file, b"boom").expect("create non-utf8 file");

        let partial_out = tmp.path().join("out-second-delta-fails");
        fs::create_dir_all(&partial_out).unwrap();
        let err = build_manifest(&BuildManifestOptions {
            id: id.into(),
            version: "27.1.0-beta.2".into(),
            channel: Channel::Beta,
            base_url: "https://updates.dangovr.dev/dangofbt/releases/v27.1.0-beta.2".into(),
            notes_path: notes,
            localized_notes: vec![],
            assets: vec![
                ("windows-x86_64".into(), win_v2_zip),
                ("linux-x86_64".into(), linux_v2_tar),
            ],
            links: vec![],
            secret_key: secret,
            expected_public_key: public,
            embedded_public_key: None,
            require_platforms: vec![],
            out_dir: partial_out.clone(),
            expected_build: 11,
            commit_sha: SOURCE_SHA.into(),
            release_page: None,
            package: None,
            package_roots: vec![],
            previous_assets: vec![
                ("windows-x86_64".into(), win_v1_zip),
                ("linux-x86_64".into(), linux_v1_dir),
            ],
            previous_packages: vec![],
            shell_manifest: None,
            max_delta_percent: None,
            native_abi_sha256: None,
        })
        .expect_err("second delta with non-UTF-8 file must fail");
        assert!(
            err.to_string().contains("UTF-8") || err.to_string().contains("delta"),
            "unexpected second-delta error: {err}"
        );
        let leftover: Vec<_> = fs::read_dir(&partial_out)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(
            leftover.is_empty(),
            "failing second delta must leave ZERO partial deltas, manifests, or staging dirs in out_dir, found: {leftover:?}"
        );
    }
}

#[test]
fn compute_abi_fingerprint_survives_full_self_version_bump_and_detects_real_native_changes() {
    let tmp = TempDir::new("abi-self-version-bump");
    let repo = tmp.path().join("repo");

    let write_versioned_repo = |app_ver: &str,
                                build: u64,
                                ind_ver: &str,
                                serde_ver: &str,
                                external_nsh_dep_ver: &str,
                                rs_body: &str| {
        write_file(
            &repo.join("nsh.json"),
            serde_json::to_vec_pretty(&json!({
                "name": "DangoFBT",
                "id": "dev.dangovr.dangofbt",
                "version": app_ver,
                "build": build,
                "features": ["websocket", "crypto"],
                "dependencies": {
                    "dangofbt-native": { "path": "ext/dangofbt-native", "version": format!("={app_ver}") },
                    "dangofbt-devices-nshm": { "path": "ext/dangofbt-devices-nshm", "version": format!("={app_ver}"), "targets": ["windows", "linux"] },
                    "external-plugin-nshm": { "version": external_nsh_dep_ver }
                }
            }))
            .unwrap()
            .as_slice(),
        );
        write_file(
            &repo.join("nsh.lock"),
            serde_json::to_vec_pretty(&json!({
                "version": 2,
                "packages": [
                    {
                        "name": "dangofbt-devices-nshm",
                        "version": app_ver,
                        "path": "ext/dangofbt-devices-nshm",
                        "module": "dangofbt-devices-nshm"
                    },
                    {
                        "name": "dangofbt-native",
                        "version": app_ver,
                        "path": "ext/dangofbt-native",
                        "module": "dangofbt-native"
                    },
                    {
                        "name": "external-plugin-nshm",
                        "version": external_nsh_dep_ver,
                        "checksum": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                    }
                ]
            }))
            .unwrap()
            .as_slice(),
        );
        write_file(
            &repo.join("Cargo.toml"),
            format!(
                r#"[workspace]
resolver = "2"
members = [
    "crates/dangofbt-domain",
    "crates/dangofbt-protocol",
    "crates/dangofbt-openvr-driver",
    "crates/dangofbt-engine",
    "crates/dangofbt-host",
]
exclude = ["ext/dangofbt-native", "ext/dangofbt-devices-nshm"]

[workspace.package]
version = "{app_ver}"
edition = "2024"

[workspace.dependencies]
serde = "{serde_ver}"
dangofbt-engine = {{ path = "crates/dangofbt-engine", version = "={app_ver}" }}
"#
            )
            .as_bytes(),
        );
        for ind in [
            "dangofbt-domain",
            "dangofbt-protocol",
            "dangofbt-openvr-driver",
        ] {
            write_file(
                &repo.join(format!("crates/{ind}/Cargo.toml")),
                format!(
                    "[package]\nname = \"{ind}\"\nversion = \"{ind_ver}\"\nedition.workspace = true\n"
                )
                .as_bytes(),
            );
        }
        write_file(
            &repo.join("crates/dangofbt-engine/Cargo.toml"),
            b"[package]\nname = \"dangofbt-engine\"\nversion.workspace = true\nedition.workspace = true\n",
        );
        write_file(
            &repo.join("crates/dangofbt-host/Cargo.toml"),
            format!(
                "[package]\nname = \"dangofbt-host\"\nversion = \"{app_ver}\"\nedition.workspace = true\n\n[dependencies]\ndangofbt-engine = {{ path = \"../dangofbt-engine\", version = \"{app_ver}\" }}\nserde = {{ version = \"{serde_ver}\" }}\n"
            )
            .as_bytes(),
        );
        write_file(
            &repo.join("crates/dangofbt-engine/src/lib.rs"),
            rs_body.as_bytes(),
        );
        write_file(
            &repo.join("Cargo.lock"),
            format!(
                r#"version = 4

[[package]]
name = "dangofbt-domain"
version = "{ind_ver}"

[[package]]
name = "dangofbt-protocol"
version = "{ind_ver}"

[[package]]
name = "dangofbt-openvr-driver"
version = "{ind_ver}"

[[package]]
name = "dangofbt-engine"
version = "{app_ver}"
dependencies = [
 "dangofbt-domain",
 "serde",
]

[[package]]
name = "dangofbt-host"
version = "{app_ver}"
dependencies = [
 "dangofbt-engine {app_ver}",
 "serde",
]

[[package]]
name = "serde"
version = "{serde_ver}"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1111111111111111111111111111111111111111111111111111111111111111"
"#
            )
            .as_bytes(),
        );
        for ext in ["dangofbt-native", "dangofbt-devices-nshm"] {
            write_file(
                &repo.join(format!("ext/{ext}/Cargo.toml")),
                format!(
                    r#"[package]
name = "{ext}"
version = "{app_ver}"
edition = "2024"

[dependencies]
dangofbt-engine = {{ path = "../../crates/dangofbt-engine", version = "={app_ver}" }}
serde = "{serde_ver}"
"#
                )
                .as_bytes(),
            );
            write_file(
                &repo.join(format!("ext/{ext}/Cargo.lock")),
                format!(
                    r#"version = 4

[[package]]
name = "{ext}"
version = "{app_ver}"
dependencies = [
 "dangofbt-engine",
 "serde",
]

[[package]]
name = "dangofbt-engine"
version = "{app_ver}"

[[package]]
name = "dangofbt-domain"
version = "{ind_ver}"

[[package]]
name = "serde"
version = "{serde_ver}"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1111111111111111111111111111111111111111111111111111111111111111"
"#
                )
                .as_bytes(),
            );
            write_file(
                &repo.join(format!("ext/{ext}/src/lib.rs")),
                b"pub fn init() {}\n",
            );
        }
    };

    // Start at 26.12.0-beta.9 where independent crates ALSO happen to be at 26.12.0-beta.9
    // (mirroring the real repository state).
    write_versioned_repo(
        "26.12.0-beta.9",
        20,
        "26.12.0-beta.9",
        "1.0.219",
        "0.4.0",
        "pub fn solve() -> u32 { 1 }\n",
    );
    let opts = ComputeAbiFingerprintOptions {
        repo_root: repo.clone(),
    };
    let fp_beta9 = compute_abi_fingerprint(&opts).expect("beta.9 abi fingerprint");

    // Manual Beta bump: 26.12.0-beta.9 -> 26.12.0-beta.10 with ZERO Rust/third-party/independent changes.
    write_versioned_repo(
        "26.12.0-beta.10",
        21,
        "26.12.0-beta.9",
        "1.0.219",
        "0.4.0",
        "pub fn solve() -> u32 { 1 }\n",
    );
    let fp_beta10 = compute_abi_fingerprint(&opts).expect("beta.10 abi fingerprint");
    assert_eq!(
        fp_beta9.native_abi_sha256, fp_beta10.native_abi_sha256,
        "bumping internal app self-version 26.12.0-beta.9 -> 26.12.0-beta.10 across all manifests and lockfiles must preserve nativeAbiSha256"
    );

    // 1. Editing 1 .rs file MUST change nativeAbiSha256.
    write_versioned_repo(
        "26.12.0-beta.10",
        21,
        "26.12.0-beta.9",
        "1.0.219",
        "0.4.0",
        "pub fn solve() -> u32 { 2 }\n",
    );
    let fp_rs_change = compute_abi_fingerprint(&opts).expect("rs edit abi fingerprint");
    assert_ne!(
        fp_rs_change.native_abi_sha256, fp_beta9.native_abi_sha256,
        "editing a Rust source file must change nativeAbiSha256"
    );

    // 2. Editing 1 third-party crates.io dependency version MUST change nativeAbiSha256.
    write_versioned_repo(
        "26.12.0-beta.10",
        21,
        "26.12.0-beta.9",
        "1.0.220",
        "0.4.0",
        "pub fn solve() -> u32 { 1 }\n",
    );
    let fp_dep_change = compute_abi_fingerprint(&opts).expect("third-party dep abi fingerprint");
    assert_ne!(
        fp_dep_change.native_abi_sha256, fp_beta9.native_abi_sha256,
        "updating a third-party dependency version must change nativeAbiSha256"
    );

    // 3. Editing a non-path nsh.json dependency version MUST change nativeAbiSha256.
    write_versioned_repo(
        "26.12.0-beta.10",
        21,
        "26.12.0-beta.9",
        "1.0.219",
        "0.5.0",
        "pub fn solve() -> u32 { 1 }\n",
    );
    let fp_ext_nsh_change =
        compute_abi_fingerprint(&opts).expect("non-path nsh dep abi fingerprint");
    assert_ne!(
        fp_ext_nsh_change.native_abi_sha256, fp_beta9.native_abi_sha256,
        "updating a non-path nsh.json dependency version must change nativeAbiSha256"
    );

    // 4. Bumping an independent crate version MUST change nativeAbiSha256.
    write_versioned_repo(
        "26.12.0-beta.10",
        21,
        "26.12.0-beta.10",
        "1.0.219",
        "0.4.0",
        "pub fn solve() -> u32 { 1 }\n",
    );
    let fp_ind_change = compute_abi_fingerprint(&opts).expect("independent crate abi fingerprint");
    assert_ne!(
        fp_ind_change.native_abi_sha256, fp_beta9.native_abi_sha256,
        "bumping an independent crate version must change nativeAbiSha256"
    );
}

#[test]
fn build_and_verify_extension_manifest_round_trip_and_security_guards() {
    let tmp = TempDir::new("ext-manifest");
    let (manifest_secret, manifest_public) = test_keypair(61);
    let ext_root_sk =
        nsh_package::SecretKey::from_base64(&B64.encode([71u8; 32])).expect("ext root sk");
    let ext_root_pk = ext_root_sk.public().to_base64();
    let other_root_pk = nsh_package::SecretKey::from_base64(&B64.encode([79u8; 32]))
        .expect("other root sk")
        .public()
        .to_base64();
    let ext_rel_sk =
        nsh_package::SecretKey::from_base64(&B64.encode([72u8; 32])).expect("ext rel sk");
    let ext_cert = nsh_package::certify(
        &ext_root_sk,
        &ext_rel_sk.public(),
        &["dev.dangovr.dangofbt.*".into()],
        0,
        u64::MAX,
    );

    let ext_id = "dev.dangovr.dangofbt.slimenrf";
    let ext_ver = "26.12.0-beta.10";
    let host_id = "dev.dangovr.dangofbt";
    let ext_app = nsh_package::App {
        id: ext_id.into(),
        name: "SlimeNRF Manager".into(),
        version: ext_ver.into(),
        build: 21,
    };
    let ext_contents = nsh_package::Contents::new(ext_app, "export default function init() {}\n")
        .extension(nsh_package::Extension::new(
            host_id,
            nsh_package::ApiVersion::new(2, 0),
        ))
        .require(
            "dangofbt-devices-nshm",
            nsh_package::NshmRequirement::new("26.12.0-beta.9"),
        )
        .part("websocket");
    let ext_pkg_bytes =
        nsh_package::build(&ext_contents, &ext_rel_sk, &ext_cert).expect("build ext nshpkg");
    let ext_pkg_path = tmp.path().join(format!("{ext_id}.nshpkg"));
    write_file(&ext_pkg_path, &ext_pkg_bytes);

    let notes_en = tmp.path().join("notes.en.md");
    let notes_zh = tmp.path().join("notes.zh-Hans.md");
    write_file(&notes_en, b"- SlimeNRF Manager update.\n");
    write_file(&notes_zh, "- SlimeNRF 管理器更新。\n".as_bytes());

    let out_dir = tmp.path().join("staging/extensions").join(ext_id);
    let base_url = format!("https://updates.dangovr.dev/dangofbt/extensions/{ext_id}");

    let report = build_extension_manifest(&BuildExtensionManifestOptions {
        package: ext_pkg_path.clone(),
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk.clone()],
        base_url: base_url.clone(),
        notes_path: Some(notes_en.clone()),
        localized_notes: vec![("zh-Hans".into(), notes_zh.clone())],
        secret_key: manifest_secret.clone(),
        expected_public_key: manifest_public.clone(),
        out_dir: out_dir.clone(),
    })
    .expect("build signed extension manifest");

    assert_eq!(report.id, ext_id);
    assert_eq!(report.version, ext_ver);
    assert_eq!(report.build, 21);
    assert_eq!(report.host, host_id);
    assert_eq!(report.api, "2.0");
    assert!(report.manifest_path.is_file());
    assert!(report.signature_path.is_file());
    assert!(report.package_path.is_file());
    assert!(report.checksums_path.is_file());
    assert_eq!(
        report.package_path,
        out_dir.join(format!("v{ext_ver}/{ext_id}-{ext_ver}.nshpkg"))
    );

    let manifest_json: serde_json::Value =
        serde_json::from_slice(&fs::read(&report.manifest_path).unwrap()).unwrap();
    assert_eq!(manifest_json["id"], ext_id);
    assert_eq!(manifest_json["version"], ext_ver);
    assert_eq!(manifest_json["platforms"], json!({}));
    assert_eq!(manifest_json["package"]["build"], 21);
    assert_eq!(
        manifest_json["package"]["url"],
        format!("{base_url}/v{ext_ver}/{ext_id}-{ext_ver}.nshpkg")
    );
    assert_eq!(
        manifest_json["package"]["requires"]["dangofbt-devices-nshm"]["version"],
        "26.12.0-beta.9"
    );
    assert_eq!(manifest_json["package"]["parts"], json!(["websocket"]));

    // Offline verification succeeds via both library API and CLI.
    let verified = verify_extension_feed(&VerifyExtensionFeedOptions {
        feed_dir: out_dir.clone(),
        expected_id: ext_id.into(),
        expected_host: host_id.into(),
        expected_api: Some("2.1".into()),
        expected_public_key: manifest_public.clone(),
        extension_roots: vec![ext_root_pk.clone()],
        expected_version: Some(ext_ver.into()),
    })
    .expect("verify extension feed");
    assert_eq!(verified.id, ext_id);
    assert_eq!(verified.verified_files, 4);
    assert_eq!(verified.localized_locales, vec!["zh-Hans".to_owned()]);

    let secret_file = tmp.path().join("manifest.secret");
    write_file(&secret_file, manifest_secret.as_bytes());
    let cli_out = tmp.path().join("cli-ext-out");
    let build_msg = cli::run(&[
        "build-extension-manifest".into(),
        "--package".into(),
        ext_pkg_path.display().to_string(),
        "--expected-id".into(),
        ext_id.into(),
        "--expected-host".into(),
        host_id.into(),
        "--expected-api".into(),
        "2.0".into(),
        "--extension-root".into(),
        ext_root_pk.clone(),
        "--base-url".into(),
        base_url.clone(),
        "--notes".into(),
        notes_en.display().to_string(),
        "--secret-key-file".into(),
        secret_file.display().to_string(),
        "--expected-public-key".into(),
        manifest_public.clone(),
        "--out".into(),
        cli_out.display().to_string(),
    ])
    .expect("cli build-extension-manifest");
    assert!(build_msg.contains("build-extension-manifest ok:"));

    let verify_msg = cli::run(&[
        "verify-extension-feed".into(),
        "--feed-dir".into(),
        cli_out.display().to_string(),
        "--expected-id".into(),
        ext_id.into(),
        "--expected-host".into(),
        host_id.into(),
        "--expected-api".into(),
        "2.0".into(),
        "--expected-public-key".into(),
        manifest_public.clone(),
        "--extension-root".into(),
        ext_root_pk.clone(),
    ])
    .expect("cli verify-extension-feed");
    assert!(verify_msg.contains("verify-extension-feed ok:"));

    // Guard checks: reject untrusted extension root, wrong host, incompatible API major, and app packages.
    assert!(
        build_extension_manifest(&BuildExtensionManifestOptions {
            package: ext_pkg_path.clone(),
            expected_id: Some(ext_id.into()),
            expected_host: host_id.into(),
            expected_api: Some("2.0".into()),
            extension_roots: vec![other_root_pk],
            base_url: base_url.clone(),
            notes_path: Some(notes_en.clone()),
            localized_notes: vec![],
            secret_key: manifest_secret.clone(),
            expected_public_key: manifest_public.clone(),
            out_dir: tmp.path().join("bad-root"),
        })
        .is_err(),
        "unrelated extension root must fail verification"
    );
    assert!(
        build_extension_manifest(&BuildExtensionManifestOptions {
            package: ext_pkg_path.clone(),
            expected_id: Some(ext_id.into()),
            expected_host: "dev.other.host".into(),
            expected_api: Some("2.0".into()),
            extension_roots: vec![ext_root_pk.clone()],
            base_url: base_url.clone(),
            notes_path: Some(notes_en.clone()),
            localized_notes: vec![],
            secret_key: manifest_secret.clone(),
            expected_public_key: manifest_public.clone(),
            out_dir: tmp.path().join("bad-host"),
        })
        .is_err(),
        "mismatched host app id must fail"
    );
    assert!(
        build_extension_manifest(&BuildExtensionManifestOptions {
            package: ext_pkg_path.clone(),
            expected_id: Some(ext_id.into()),
            expected_host: host_id.into(),
            expected_api: Some("1.9".into()),
            extension_roots: vec![ext_root_pk.clone()],
            base_url: base_url.clone(),
            notes_path: Some(notes_en.clone()),
            localized_notes: vec![],
            secret_key: manifest_secret.clone(),
            expected_public_key: manifest_public.clone(),
            out_dir: tmp.path().join("bad-api"),
        })
        .is_err(),
        "incompatible host API major must fail"
    );

    let app_pkg_bytes = build_test_nshpkg(host_id, ext_ver, 21, "export default 1;\n", 71);
    let app_pkg_path = tmp.path().join("app.nshpkg");
    write_file(&app_pkg_path, &app_pkg_bytes);
    assert!(
        build_extension_manifest(&BuildExtensionManifestOptions {
            package: app_pkg_path,
            expected_id: None,
            expected_host: host_id.into(),
            expected_api: Some("2.0".into()),
            extension_roots: vec![package_root_pubkey(71)],
            base_url,
            notes_path: Some(notes_en),
            localized_notes: vec![],
            secret_key: manifest_secret,
            expected_public_key: manifest_public.clone(),
            out_dir: tmp.path().join("bad-app-pkg"),
        })
        .is_err(),
        "app .nshpkg must be rejected by build-extension-manifest"
    );

    // Tampering SHA256SUMS.txt must fail verify_extension_feed.
    let mut sums = fs::read_to_string(&report.checksums_path).unwrap();
    sums.push_str("0000000000000000000000000000000000000000000000000000000000000000  extra.bin\n");
    write_file(&report.checksums_path, sums.as_bytes());
    assert!(
        verify_extension_feed(&VerifyExtensionFeedOptions {
            feed_dir: out_dir,
            expected_id: ext_id.into(),
            expected_host: host_id.into(),
            expected_api: Some("2.0".into()),
            expected_public_key: manifest_public,
            extension_roots: vec![ext_root_pk],
            expected_version: Some(ext_ver.into()),
        })
        .is_err(),
        "tampered SHA256SUMS.txt must fail verify_extension_feed"
    );
}

#[test]
fn compute_abi_fingerprint_tracks_extensions_api_source_and_roots() {
    let tmp = TempDir::new("abi-extensions-fields");
    let repo = tmp.path().join("repo");
    create_synthetic_repo(
        &repo,
        "27.1.0-main.30",
        30,
        "26.12.0",
        "## [27.1.0-main.30]\n- Preview.\n",
        "## [27.1.0-main.30]\n- 预览。\n",
    );

    let base_nsh = json!({
        "name": "DangoFBT",
        "id": "dev.dangovr.dangofbt",
        "version": "27.1.0-main.30",
        "build": 30,
        "features": ["websocket", "crypto"],
        "extensions": {
            "api": "2.0",
            "source": "runtime",
            "roots": ["Ywmm8ejPay1Z2RWUalddeI2eU1Dd1HjmQHb16OOTh1A="]
        },
        "dependencies": {
            "dangofbt-native": { "path": "ext/dangofbt-native", "version": "=27.1.0-main.30" }
        }
    });
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&base_nsh).unwrap().as_slice(),
    );

    let opts = ComputeAbiFingerprintOptions {
        repo_root: repo.clone(),
    };
    let baseline = compute_abi_fingerprint(&opts).expect("baseline abi fingerprint");

    // 1. Changing extensions.api (2.0 -> 3.0) MUST change nativeAbiSha256.
    let mut api_changed = base_nsh.clone();
    api_changed["extensions"]["api"] = json!("3.0");
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&api_changed).unwrap().as_slice(),
    );
    let fp_api = compute_abi_fingerprint(&opts).expect("api changed fingerprint");
    assert_ne!(
        fp_api.native_abi_sha256, baseline.native_abi_sha256,
        "changing extensions.api must change nativeAbiSha256"
    );

    // 2. Changing extensions.source MUST change nativeAbiSha256.
    let mut source_changed = base_nsh.clone();
    source_changed["extensions"]["source"] = json!("bundled");
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&source_changed)
            .unwrap()
            .as_slice(),
    );
    let fp_source = compute_abi_fingerprint(&opts).expect("source changed fingerprint");
    assert_ne!(
        fp_source.native_abi_sha256, baseline.native_abi_sha256,
        "changing extensions.source must change nativeAbiSha256"
    );

    // 3. Rotating extensions.roots MUST change nativeAbiSha256.
    let mut roots_changed = base_nsh.clone();
    roots_changed["extensions"]["roots"] = json!(["t+aWwfi6JU1wT4sRdQTRZwT4Mw4dA+CpKuc0gUAEJk0="]);
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&roots_changed)
            .unwrap()
            .as_slice(),
    );
    let fp_roots = compute_abi_fingerprint(&opts).expect("roots changed fingerprint");
    assert_ne!(
        fp_roots.native_abi_sha256, baseline.native_abi_sha256,
        "rotating extensions.roots must change nativeAbiSha256"
    );

    // 4. Removing extensions altogether MUST also change nativeAbiSha256.
    let mut no_ext = base_nsh;
    no_ext.as_object_mut().unwrap().remove("extensions");
    write_file(
        &repo.join("nsh.json"),
        serde_json::to_vec_pretty(&no_ext).unwrap().as_slice(),
    );
    let fp_no_ext = compute_abi_fingerprint(&opts).expect("no extensions fingerprint");
    assert_ne!(
        fp_no_ext.native_abi_sha256, baseline.native_abi_sha256,
        "removing extensions config must change nativeAbiSha256"
    );
}

#[test]
fn build_manifest_binds_signed_native_abi_sha256_and_enforces_fast_ota_match() {
    let tmp = TempDir::new("signed-native-abi");
    let (secret, public) = test_keypair(81);
    let pkg_root_pk = package_root_pubkey(82);
    let abi_a = "a".repeat(64);
    let abi_b = "b".repeat(64);

    let shell_ver = "27.2.0-main.40";
    let ota_ver_1 = "27.2.0-main.41";
    let ota_ver_2 = "27.2.0-main.42";
    let shell_sha = "1".repeat(40);
    let ota_sha_1 = "2".repeat(40);
    let ota_sha_2 = "3".repeat(40);

    let win_zip = tmp
        .path()
        .join(format!("DangoFBT-{shell_ver}-windows-x86_64.zip"));
    let linux_tar = tmp
        .path()
        .join(format!("DangoFBT-{shell_ver}-linux-x86_64.tar.gz"));
    let updater_with_roots = make_updater_json_with_package_roots(
        "dev.dangovr.dangofbt",
        shell_ver,
        40,
        &public,
        false,
        &[pkg_root_pk.as_str()],
    );
    let mut win_files = base_package_files(
        Platform::WindowsX86_64,
        "dev.dangovr.dangofbt",
        shell_ver,
        40,
        Some(&public),
        true,
    );
    win_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (updater_with_roots.clone(), 0o644),
    );
    write_zip(&win_zip, "DangoFBT", &win_files, &[]);

    let mut linux_files = base_package_files(
        Platform::LinuxX86_64,
        "dev.dangovr.dangofbt",
        shell_ver,
        40,
        Some(&public),
        true,
    );
    linux_files.insert(
        "nsh/assets/nsh-updater.json".into(),
        (updater_with_roots, 0o644),
    );
    write_tar_gz(&linux_tar, "DangoFBT", &linux_files);

    let notes_en = tmp.path().join("notes.en.md");
    write_file(&notes_en, b"- Signed ABI release.\n");

    let shell_pkg = tmp.path().join(format!("DangoFBT-{shell_ver}.nshpkg"));
    write_file(
        &shell_pkg,
        &build_test_nshpkg(
            "dev.dangovr.dangofbt",
            shell_ver,
            40,
            &synthetic_js_bundle(10, "export default 1;\n"),
            82,
        ),
    );
    let ota_pkg_1 = tmp.path().join(format!("DangoFBT-{ota_ver_1}.nshpkg"));
    write_file(
        &ota_pkg_1,
        &build_test_nshpkg(
            "dev.dangovr.dangofbt",
            ota_ver_1,
            41,
            &synthetic_js_bundle(10, "export default 2;\n"),
            82,
        ),
    );
    let ota_pkg_2 = tmp.path().join(format!("DangoFBT-{ota_ver_2}.nshpkg"));
    write_file(
        &ota_pkg_2,
        &build_test_nshpkg(
            "dev.dangovr.dangofbt",
            ota_ver_2,
            42,
            &synthetic_js_bundle(10, "export default 3;\n"),
            82,
        ),
    );

    // Invalid (uppercase or short) --native-abi-sha256 must be rejected.
    for bad_abi in [
        "A".repeat(64),
        "a".repeat(63),
        format!("{}g", "a".repeat(63)),
    ] {
        assert!(
            build_manifest(&BuildManifestOptions {
                id: "dev.dangovr.dangofbt".into(),
                version: shell_ver.into(),
                channel: Channel::Nightly,
                base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{shell_ver}"),
                notes_path: notes_en.clone(),
                localized_notes: vec![],
                assets: vec![
                    ("windows-x86_64".into(), win_zip.clone()),
                    ("linux-x86_64".into(), linux_tar.clone()),
                ],
                links: vec![],
                secret_key: secret.clone(),
                expected_public_key: public.clone(),
                embedded_public_key: None,
                require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
                out_dir: tmp.path().join("bad-abi-out"),
                expected_build: 40,
                commit_sha: shell_sha.clone(),
                release_page: None,
                package: Some(shell_pkg.clone()),
                package_roots: vec![pkg_root_pk.clone()],
                previous_assets: vec![],
                previous_packages: vec![],
                shell_manifest: None,
                max_delta_percent: None,
                native_abi_sha256: Some(bad_abi.clone()),
            })
            .is_err(),
            "invalid native_abi_sha256 {bad_abi:?} must be rejected"
        );
    }

    // 1. Full Shell manifest built via CLI with --native-abi-sha256 binds nativeAbiSha256 into signed latest.json.
    let secret_file = tmp.path().join("updater.secret");
    write_file(&secret_file, secret.as_bytes());
    let shell_out = tmp.path().join("shell-feed");
    cli::run(&[
        "build-manifest".into(),
        "--id".into(),
        "dev.dangovr.dangofbt".into(),
        "--version".into(),
        shell_ver.into(),
        "--channel".into(),
        "nightly".into(),
        "--base-url".into(),
        format!("https://updates.dangovr.dev/dangofbt/releases/v{shell_ver}"),
        "--notes".into(),
        notes_en.display().to_string(),
        "--asset".into(),
        format!("windows-x86_64={}", win_zip.display()),
        "--asset".into(),
        format!("linux-x86_64={}", linux_tar.display()),
        "--package".into(),
        shell_pkg.display().to_string(),
        "--package-root".into(),
        pkg_root_pk.clone(),
        "--secret-key-file".into(),
        secret_file.display().to_string(),
        "--expected-public-key".into(),
        public.clone(),
        "--require-platform".into(),
        "windows-x86_64".into(),
        "--require-platform".into(),
        "linux-x86_64".into(),
        "--expected-build".into(),
        "40".into(),
        "--commit-sha".into(),
        shell_sha.clone(),
        "--native-abi-sha256".into(),
        abi_a.clone(),
        "--out".into(),
        shell_out.display().to_string(),
    ])
    .expect("cli build-manifest with --native-abi-sha256");

    let shell_json: serde_json::Value =
        serde_json::from_slice(&fs::read(shell_out.join("latest.json")).unwrap()).unwrap();
    assert_eq!(shell_json["nativeAbiSha256"], abi_a);

    let verified_shell = verify_feed(&VerifyFeedOptions {
        feed_dir: shell_out.clone(),
        expected_id: "dev.dangovr.dangofbt".into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        expected_version: Some(shell_ver.into()),
        package_roots: vec![pkg_root_pk.clone()],
    })
    .expect("verify shell feed with signed nativeAbiSha256");
    assert_eq!(
        verified_shell.native_abi_sha256.as_deref(),
        Some(abi_a.as_str())
    );

    // 2. Fast OTA (--shell-manifest) automatically carries forward signed nativeAbiSha256 even when omitted.
    let ota_out_1 = tmp.path().join("ota-feed-1");
    build_manifest(&BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: ota_ver_1.into(),
        channel: Channel::Nightly,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ota_ver_1}"),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        out_dir: ota_out_1.clone(),
        expected_build: 41,
        commit_sha: ota_sha_1,
        release_page: None,
        package: Some(ota_pkg_1.clone()),
        package_roots: vec![pkg_root_pk.clone()],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: Some(shell_out.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("fast ota auto-carries signed nativeAbiSha256");

    let ota_json_1: serde_json::Value =
        serde_json::from_slice(&fs::read(ota_out_1.join("latest.json")).unwrap()).unwrap();
    assert_eq!(ota_json_1["nativeAbiSha256"], abi_a);

    // 3. Chained Fast OTA with matching --native-abi-sha256 succeeds and preserves signed nativeAbiSha256.
    let ota_out_2 = tmp.path().join("ota-feed-2");
    build_manifest(&BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: ota_ver_2.into(),
        channel: Channel::Nightly,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ota_ver_2}"),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        out_dir: ota_out_2.clone(),
        expected_build: 42,
        commit_sha: ota_sha_2.clone(),
        release_page: None,
        package: Some(ota_pkg_2.clone()),
        package_roots: vec![pkg_root_pk.clone()],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: Some(ota_out_1.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: Some(abi_a.clone()),
    })
    .expect("chained fast ota with matching nativeAbiSha256");

    let verified_ota_2 = verify_feed(&VerifyFeedOptions {
        feed_dir: ota_out_2.clone(),
        expected_id: "dev.dangovr.dangofbt".into(),
        expected_public_key: public.clone(),
        channel: Channel::Nightly,
        assets_dir: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        expected_version: Some(ota_ver_2.into()),
        package_roots: vec![pkg_root_pk.clone()],
    })
    .expect("verify chained fast ota");
    assert_eq!(
        verified_ota_2.native_abi_sha256.as_deref(),
        Some(abi_a.as_str())
    );

    // 4. Fast OTA with mismatched --native-abi-sha256 MUST fail fast!
    let mismatch_err = build_manifest(&BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: ota_ver_2.into(),
        channel: Channel::Nightly,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ota_ver_2}"),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        out_dir: tmp.path().join("ota-mismatch"),
        expected_build: 42,
        commit_sha: ota_sha_2.clone(),
        release_page: None,
        package: Some(ota_pkg_2.clone()),
        package_roots: vec![pkg_root_pk.clone()],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: Some(shell_out.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: Some(abi_b.clone()),
    })
    .expect_err("mismatched --native-abi-sha256 against carried shell must fail");
    assert!(
        mismatch_err.to_string().contains("nativeAbiSha256"),
        "unexpected error: {mismatch_err}"
    );

    // 5. Fast OTA with --native-abi-sha256 against a Shell manifest lacking nativeAbiSha256 MUST fail fast!
    let legacy_shell_out = tmp.path().join("legacy-shell");
    build_manifest(&BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: shell_ver.into(),
        channel: Channel::Nightly,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{shell_ver}"),
        notes_path: notes_en.clone(),
        localized_notes: vec![],
        assets: vec![
            ("windows-x86_64".into(), win_zip),
            ("linux-x86_64".into(), linux_tar),
        ],
        links: vec![],
        secret_key: secret.clone(),
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        out_dir: legacy_shell_out.clone(),
        expected_build: 40,
        commit_sha: shell_sha,
        release_page: None,
        package: Some(shell_pkg),
        package_roots: vec![pkg_root_pk.clone()],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: None,
        max_delta_percent: None,
        native_abi_sha256: None,
    })
    .expect("legacy shell without nativeAbiSha256");

    let missing_err = build_manifest(&BuildManifestOptions {
        id: "dev.dangovr.dangofbt".into(),
        version: ota_ver_2.into(),
        channel: Channel::Nightly,
        base_url: format!("https://updates.dangovr.dev/dangofbt/releases/v{ota_ver_2}"),
        notes_path: notes_en,
        localized_notes: vec![],
        assets: vec![],
        links: vec![],
        secret_key: secret,
        expected_public_key: public.clone(),
        embedded_public_key: None,
        require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
        out_dir: tmp.path().join("ota-missing-shell-abi"),
        expected_build: 42,
        commit_sha: ota_sha_2,
        release_page: None,
        package: Some(ota_pkg_2),
        package_roots: vec![pkg_root_pk.clone()],
        previous_assets: vec![],
        previous_packages: vec![],
        shell_manifest: Some(legacy_shell_out.join("latest.json")),
        max_delta_percent: None,
        native_abi_sha256: Some(abi_a),
    })
    .expect_err(
        "carried shell missing signed nativeAbiSha256 must fail when --native-abi-sha256 is set",
    );
    assert!(
        missing_err.to_string().contains("nativeAbiSha256"),
        "unexpected error: {missing_err}"
    );

    // 6. Tampering nativeAbiSha256 in latest.json breaks Ed25519 signature verification!
    let mut tampered = fs::read_to_string(ota_out_2.join("latest.json")).unwrap();
    tampered = tampered.replace(&"a".repeat(64), &abi_b);
    write_file(&ota_out_2.join("latest.json"), tampered.as_bytes());
    assert!(
        verify_feed(&VerifyFeedOptions {
            feed_dir: ota_out_2,
            expected_id: "dev.dangovr.dangofbt".into(),
            expected_public_key: public,
            channel: Channel::Nightly,
            assets_dir: None,
            require_platforms: vec!["windows-x86_64".into(), "linux-x86_64".into()],
            expected_version: Some(ota_ver_2.into()),
            package_roots: vec![pkg_root_pk],
        })
        .is_err(),
        "tampering nativeAbiSha256 must fail Ed25519 signature verification"
    );
}

#[test]
fn extension_manifest_optional_notes_and_immutable_version_files() {
    let tmp = TempDir::new("ext-immutable-notes");
    let (manifest_secret, manifest_public) = test_keypair(91);
    let ext_root_sk =
        nsh_package::SecretKey::from_base64(&B64.encode([92u8; 32])).expect("ext root sk");
    let ext_root_pk = ext_root_sk.public().to_base64();
    let ext_rel_sk =
        nsh_package::SecretKey::from_base64(&B64.encode([93u8; 32])).expect("ext rel sk");
    let ext_cert = nsh_package::certify(
        &ext_root_sk,
        &ext_rel_sk.public(),
        &["dev.dangovr.dangofbt.*".into()],
        0,
        u64::MAX,
    );

    let ext_id = "dev.dangovr.dangofbt.slimenrf";
    let ext_ver = "26.12.0-beta.11";
    let host_id = "dev.dangovr.dangofbt";
    let make_ext_pkg = |js_body: &str, build: u64| {
        let app = nsh_package::App {
            id: ext_id.into(),
            name: "SlimeNRF Manager".into(),
            version: ext_ver.into(),
            build,
        };
        let contents = nsh_package::Contents::new(app, js_body)
            .extension(nsh_package::Extension::new(
                host_id,
                nsh_package::ApiVersion::new(2, 0),
            ))
            .part("websocket");
        nsh_package::build(&contents, &ext_rel_sk, &ext_cert).expect("build ext nshpkg")
    };

    let pkg_v1 = tmp.path().join("ext-v1.nshpkg");
    let pkg_v1_bytes = make_ext_pkg("export default function init() { return 1; }\n", 22);
    write_file(&pkg_v1, &pkg_v1_bytes);

    let pkg_v1_mutated = tmp.path().join("ext-v1-mutated.nshpkg");
    let pkg_v1_mutated_bytes = make_ext_pkg("export default function init() { return 2; }\n", 22);
    write_file(&pkg_v1_mutated, &pkg_v1_mutated_bytes);

    let base_url = format!("https://updates.dangovr.dev/dangofbt/extensions/{ext_id}");

    // 1. Omitting --notes and --localized-notes produces deterministic version-tied inline note and zero notes.*.md files.
    let no_notes_dir = tmp.path().join("ext-no-notes");
    let report = build_extension_manifest(&BuildExtensionManifestOptions {
        package: pkg_v1.clone(),
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk.clone()],
        base_url: base_url.clone(),
        notes_path: None,
        localized_notes: vec![],
        secret_key: manifest_secret.clone(),
        expected_public_key: manifest_public.clone(),
        out_dir: no_notes_dir.clone(),
    })
    .expect("build extension manifest without notes");
    assert!(report.localized_notes_paths.is_empty());

    let manifest_json: serde_json::Value =
        serde_json::from_slice(&fs::read(&report.manifest_path).unwrap()).unwrap();
    assert_eq!(
        manifest_json["notes"],
        format!("Official DangoFBT extension {ext_id} v{ext_ver}")
    );
    assert!(
        manifest_json.get("localizedNotes").is_none()
            || manifest_json["localizedNotes"] == json!({})
    );

    let version_entries: Vec<String> = fs::read_dir(no_notes_dir.join(format!("v{ext_ver}")))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(version_entries, vec![format!("{ext_id}-{ext_ver}.nshpkg")]);

    let verified = verify_extension_feed(&VerifyExtensionFeedOptions {
        feed_dir: no_notes_dir.clone(),
        expected_id: ext_id.into(),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        expected_public_key: manifest_public.clone(),
        extension_roots: vec![ext_root_pk.clone()],
        expected_version: Some(ext_ver.into()),
    })
    .expect("verify extension feed without notes");
    assert_eq!(verified.verified_files, 3);
    assert!(verified.localized_locales.is_empty());

    // 2. Identical rerun succeeds idempotently (including with localized notes).
    let with_notes_dir = tmp.path().join("ext-with-notes");
    let notes_zh_a = tmp.path().join("notes.zh-Hans.a.md");
    let notes_zh_b = tmp.path().join("notes.zh-Hans.b.md");
    write_file(&notes_zh_a, "- 初次说明。\n".as_bytes());
    write_file(&notes_zh_b, "- 被篡改的说明。\n".as_bytes());

    let first = build_extension_manifest(&BuildExtensionManifestOptions {
        package: pkg_v1.clone(),
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk.clone()],
        base_url: base_url.clone(),
        notes_path: None,
        localized_notes: vec![("zh-Hans".into(), notes_zh_a.clone())],
        secret_key: manifest_secret.clone(),
        expected_public_key: manifest_public.clone(),
        out_dir: with_notes_dir.clone(),
    })
    .expect("initial extension build");

    let rerun = build_extension_manifest(&BuildExtensionManifestOptions {
        package: pkg_v1.clone(),
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk.clone()],
        base_url: base_url.clone(),
        notes_path: None,
        localized_notes: vec![("zh-Hans".into(), notes_zh_a.clone())],
        secret_key: manifest_secret.clone(),
        expected_public_key: manifest_public.clone(),
        out_dir: with_notes_dir.clone(),
    })
    .expect("idempotent identical rerun must succeed");
    assert_eq!(rerun.manifest_sha256, first.manifest_sha256);

    // 3. Same version with changed package bytes MUST return Error::Validation and preserve original file.
    let err_pkg = build_extension_manifest(&BuildExtensionManifestOptions {
        package: pkg_v1_mutated,
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk.clone()],
        base_url: base_url.clone(),
        notes_path: None,
        localized_notes: vec![("zh-Hans".into(), notes_zh_a)],
        secret_key: manifest_secret.clone(),
        expected_public_key: manifest_public.clone(),
        out_dir: with_notes_dir.clone(),
    })
    .expect_err("overwriting immutable .nshpkg with different bytes must fail");
    assert!(
        matches!(err_pkg, Error::Validation(_)),
        "expected Error::Validation, got: {err_pkg:?}"
    );
    assert_eq!(fs::read(&first.package_path).unwrap(), pkg_v1_bytes);

    // 4. Same version with changed localized notes bytes MUST return Error::Validation and preserve original notes.
    let err_notes = build_extension_manifest(&BuildExtensionManifestOptions {
        package: pkg_v1,
        expected_id: Some(ext_id.into()),
        expected_host: host_id.into(),
        expected_api: Some("2.0".into()),
        extension_roots: vec![ext_root_pk],
        base_url,
        notes_path: None,
        localized_notes: vec![("zh-Hans".into(), notes_zh_b)],
        secret_key: manifest_secret,
        expected_public_key: manifest_public,
        out_dir: with_notes_dir.clone(),
    })
    .expect_err("overwriting immutable notes.zh-Hans.md with different bytes must fail");
    assert!(
        matches!(err_notes, Error::Validation(_)),
        "expected Error::Validation, got: {err_notes:?}"
    );
    assert_eq!(
        fs::read(with_notes_dir.join(format!("v{ext_ver}/notes.zh-Hans.md"))).unwrap(),
        "- 初次说明。\n".as_bytes()
    );
}
