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
    BuildManifestOptions, CalVer, Channel, CheckInputsOptions, CheckPromotionOptions,
    InspectArchiveOptions, Platform, ReleaseTrack, StandaloneInventory, VerifyFeedOptions,
    build_manifest, check_inputs, check_promotion, cli, derive_public_key, inspect_archive,
    validate_build_number, validate_updater_config, verify_feed,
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
    if include_packages {
        obj.insert("packages".into(), json!({ "roots": [public_key] }));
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
    live(&live_beta, "27.1.0-beta.10", 22);
    candidate.version = "27.1.0-main.22".into();
    candidate.base_url = base(&candidate.version);
    candidate.expected_build = 22;
    build_manifest(&candidate).unwrap();
    assert!(check_promotion(&promotion).is_err());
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
        build_manifest(&candidate).unwrap();
        assert!(check_promotion(&promotion).is_err());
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
