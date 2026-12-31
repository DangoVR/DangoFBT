use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use dangofbt_state::ConfigStore;
use nsh_core::JsonValue;
use serde_json::json;

use super::handoff::{clear_failure_log, failure_log_path, read_failure_log};
use super::ownership::{
    DistributionKind, InstallProbe, ManagedFormat, ProbeEntry, STANDALONE_INVENTORY_REL, TargetOs,
    UPDATER_CONFIG_REL, classify_installation, probe_directory, scan_entries_strict,
};
use dangofbt_native_core::ui_prefs::{
    AUTO_CHECK_UPDATES, INSTALLED_UPDATE_CHANNEL, LAST_UPDATE_CHECK_AT, PENDING_APP_UPDATE,
    PendingAppUpdate, UPDATE_CHANNEL, default_update_channel_for_version, load_preferences,
    load_preferences_for_version, normalized_preference, parse_pending_app_update,
};

use crate::nsh_exports::DangoFbtEngineSession;

const TEST_PUBLIC_KEY: &str = "iojj3XQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1w=";
const TEST_APP_ID: &str = "dev.dangovr.dangofbt";
const TEST_RUNNING_VERSION: &str = "26.12.0-beta.2";

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "dangofbt-app-updater-test-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample_updater_config_bytes(version: &str, base_url: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "id": TEST_APP_ID,
        "name": "DangoFBT",
        "version": version,
        "build": 2,
        "url": format!("{base_url}/stable/latest.json"),
        "channels": {
            "beta": format!("{base_url}/beta/latest.json"),
            "nightly": format!("{base_url}/nightly/latest.json"),
        },
        "publicKey": TEST_PUBLIC_KEY,
    }))
    .unwrap()
}

fn sample_standalone_inventory_bytes(files: &[&str]) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "schemaVersion": 1,
        "distribution": "standalone",
        "platform": "windows-x86_64",
        "appId": TEST_APP_ID,
        "version": TEST_RUNNING_VERSION,
        "build": 2,
        "files": files,
    }))
    .unwrap()
}

fn base_probe(os: TargetOs) -> InstallProbe {
    InstallProbe {
        os,
        app_id: TEST_APP_ID.into(),
        running_version: TEST_RUNNING_VERSION.into(),
        exe_dir: Some(PathBuf::from(if os == TargetOs::Windows {
            r"C:\Users\Alice\AppData\Local\Programs\DangoFBT"
        } else {
            "/home/alice/DangoFBT"
        })),
        flatpak_id: None,
        appimage: None,
        inno_app_path: None,
        dir_writable: true,
        updater_config_bytes: None,
        standalone_inventory_bytes: None,
        entries: Vec::new(),
        scan_failed: false,
    }
}

// --- Cross-platform ownership, failure log, preferences, and build metadata tests ---

#[test]
fn ownership_classifies_managed_linux_formats() {
    let mut flatpak = base_probe(TargetOs::Linux);
    flatpak.flatpak_id = Some(TEST_APP_ID.into());
    let flatpak_res = classify_installation(&flatpak);
    assert_eq!(flatpak_res.distribution, DistributionKind::Managed);
    assert_eq!(flatpak_res.managed_format, Some(ManagedFormat::Flatpak));
    assert!(!flatpak_res.can_install_standalone);

    let mut appimage = base_probe(TargetOs::Linux);
    appimage.appimage = Some("/home/alice/Applications/DangoFBT.AppImage".into());
    let appimage_res = classify_installation(&appimage);
    assert_eq!(appimage_res.distribution, DistributionKind::Managed);
    assert_eq!(appimage_res.managed_format, Some(ManagedFormat::AppImage));

    for path in ["/usr/lib/dangofbt", "/opt/dangofbt", "/app/bin"] {
        let mut system = base_probe(TargetOs::Linux);
        system.exe_dir = Some(PathBuf::from(path));
        let sys_res = classify_installation(&system);
        assert_eq!(sys_res.distribution, DistributionKind::Managed, "{path}");
        assert_eq!(
            sys_res.managed_format,
            Some(ManagedFormat::System),
            "{path}"
        );
    }
}

#[test]
fn ownership_classifies_mobile_development_unknown_and_scan_failure() {
    for os in [TargetOs::Android, TargetOs::Ios] {
        let assessed = classify_installation(&base_probe(os));
        assert_eq!(assessed.distribution, DistributionKind::Mobile);
        assert!(!assessed.updater_configured);
        assert!(!assessed.can_install_windows_setup);
        assert!(!assessed.can_install_standalone);

        let mut packaged = base_probe(os);
        packaged.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            "https://updates.dangovr.dev/dangofbt",
        ));
        let mobile = classify_installation(&packaged);
        assert!(mobile.updater_configured);
        assert_eq!(mobile.available_channels, ["stable", "beta", "nightly"]);
        assert!(!mobile.can_install_standalone);
        assert!(!mobile.can_install_windows_setup);
        packaged.running_version = "26.12.0".into();
        assert!(!classify_installation(&packaged).updater_configured);
        packaged.updater_config_bytes = Some(b"{}".to_vec());
        assert!(!classify_installation(&packaged).updater_configured);
    }

    let dev = classify_installation(&base_probe(TargetOs::Linux));
    assert_eq!(dev.distribution, DistributionKind::Development);
    assert!(!dev.updater_configured);

    // Packaged config on Windows with neither matching HKCU Inno nor standalone inventory -> unknown.
    let mut unknown = base_probe(TargetOs::Windows);
    unknown.updater_config_bytes = Some(sample_updater_config_bytes(
        TEST_RUNNING_VERSION,
        "https://updates.dangovr.dev/dangofbt",
    ));
    let unknown_res = classify_installation(&unknown);
    assert_eq!(unknown_res.distribution, DistributionKind::Unknown);
    assert!(!unknown_res.can_install_windows_setup);
    assert!(!unknown_res.can_install_standalone);

    // Ambiguous layout with BOTH standalone inventory and installer marker -> unknown.
    let mut ambiguous = base_probe(TargetOs::Windows);
    ambiguous.updater_config_bytes = Some(sample_updater_config_bytes(
        TEST_RUNNING_VERSION,
        "https://updates.dangovr.dev/dangofbt",
    ));
    ambiguous.standalone_inventory_bytes =
        Some(sample_standalone_inventory_bytes(&["DangoFBT.exe"]));
    ambiguous.entries = vec![ProbeEntry::file("drivers/current.txt")];
    assert_eq!(
        classify_installation(&ambiguous).distribution,
        DistributionKind::Unknown
    );

    // A directory scan failure MUST fail closed and disable unattended standalone replacement.
    let files = [
        "DangoFBT",
        "nsh/app.json",
        UPDATER_CONFIG_REL,
        STANDALONE_INVENTORY_REL,
    ];
    let mut failed_scan = base_probe(TargetOs::Linux);
    failed_scan.dir_writable = true;
    failed_scan.updater_config_bytes = Some(sample_updater_config_bytes(
        TEST_RUNNING_VERSION,
        "https://updates.dangovr.dev/dangofbt",
    ));
    failed_scan.standalone_inventory_bytes = Some(sample_standalone_inventory_bytes(&files));
    failed_scan.scan_failed = true;
    let failed_res = classify_installation(&failed_scan);
    assert_eq!(failed_res.distribution, DistributionKind::Unknown);
    assert!(!failed_res.can_install_standalone);
    assert!(!failed_res.can_install_windows_setup);

    // Live scanner returns Err on a missing root directory instead of returning an empty listing.
    let missing_dir = TempDir::new().path().join("nonexistent-dir");
    let inv_vec = files.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(scan_entries_strict(&missing_dir, Some(&inv_vec), false).is_err());

    // Unreadable standalone-inventory.json (e.g. EISDIR) must NOT be treated as absent on an
    // Inno-looking install; it must fail closed to Unknown.
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("drivers")).unwrap();
    fs::write(dir.path().join("drivers").join("current.txt"), b"build-1").unwrap();
    fs::create_dir_all(dir.path().join("nsh").join("assets")).unwrap();
    fs::write(
        dir.path()
            .join("nsh")
            .join("assets")
            .join("nsh-updater.json"),
        sample_updater_config_bytes(TEST_RUNNING_VERSION, "https://updates.dangovr.dev/dangofbt"),
    )
    .unwrap();
    fs::create_dir(
        dir.path()
            .join("nsh")
            .join("assets")
            .join("standalone-inventory.json"),
    )
    .unwrap();
    let probe = probe_directory(
        TargetOs::Windows,
        dir.path(),
        TEST_APP_ID,
        TEST_RUNNING_VERSION,
        None,
        None,
        Some(dir.path().to_string_lossy().into_owned()),
    );
    assert!(probe.scan_failed);
    let assessed = classify_installation(&probe);
    assert_eq!(assessed.distribution, DistributionKind::Unknown);
    assert!(!assessed.can_install_windows_setup);
    assert!(!assessed.can_install_standalone);
}

#[test]
fn failure_log_reads_bounded_and_clears_cleanly() {
    let dir = TempDir::new();
    assert_eq!(read_failure_log(dir.path()), None);
    let path = failure_log_path(dir.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "step: run-setup\nexitCode: 3010\n").unwrap();
    assert_eq!(
        read_failure_log(dir.path()).as_deref(),
        Some("step: run-setup\nexitCode: 3010")
    );

    // Oversized failure log is truncated at the 16 KiB read cap without allocating unboundedly.
    fs::write(&path, vec![b'x'; 32 * 1024]).unwrap();
    let bounded = read_failure_log(dir.path()).unwrap();
    assert_eq!(bounded.len(), 16 * 1024);

    clear_failure_log(dir.path()).unwrap();
    assert_eq!(read_failure_log(dir.path()), None);
    clear_failure_log(dir.path()).unwrap();
}

#[test]
fn update_preferences_normalize_channel_autocheck_and_timestamp() {
    assert_eq!(
        default_update_channel_for_version("27.1.0-main.22"),
        "nightly"
    );
    assert_eq!(default_update_channel_for_version("26.12.0-beta.5"), "beta");
    assert_eq!(default_update_channel_for_version("26.12.0"), "stable");

    assert_eq!(
        parse_pending_app_update(Some(&json!({
            "version": " 26.12.0 ",
            "channel": " beta ",
        }))),
        Some(PendingAppUpdate {
            version: "26.12.0".into(),
            channel: "beta".into(),
        })
    );
    assert_eq!(
        parse_pending_app_update(Some(&json!({ "version": "   ", "channel": "beta" }))),
        None
    );
    assert_eq!(
        parse_pending_app_update(Some(&json!({ "version": "26.12.0", "channel": "canary" }))),
        None
    );
    assert_eq!(
        normalized_preference(
            PENDING_APP_UPDATE,
            json!({ "version": " 26.12.0 ", "channel": "nightly" })
        ),
        json!({ "version": "26.12.0", "channel": "nightly" })
    );
    assert_eq!(
        normalized_preference(PENDING_APP_UPDATE, json!("invalid")),
        JsonValue::Null
    );

    assert_eq!(
        normalized_preference(UPDATE_CHANNEL, json!("stable")),
        json!("stable")
    );
    assert_eq!(
        normalized_preference(UPDATE_CHANNEL, json!("beta")),
        json!("beta")
    );
    assert_eq!(
        normalized_preference(UPDATE_CHANNEL, json!("nightly")),
        json!("nightly")
    );
    assert_eq!(
        normalized_preference(UPDATE_CHANNEL, json!("canary")),
        json!(default_update_channel_for_version(env!(
            "DANGOFBT_APP_VERSION"
        )))
    );
    assert_eq!(
        normalized_preference(UPDATE_CHANNEL, json!(123)),
        json!(default_update_channel_for_version(env!(
            "DANGOFBT_APP_VERSION"
        )))
    );

    assert_eq!(
        normalized_preference(AUTO_CHECK_UPDATES, JsonValue::Null),
        json!(true)
    );
    assert_eq!(
        normalized_preference(AUTO_CHECK_UPDATES, json!(true)),
        json!(true)
    );
    assert_eq!(
        normalized_preference(AUTO_CHECK_UPDATES, json!(false)),
        json!(false)
    );
    assert_eq!(
        normalized_preference(AUTO_CHECK_UPDATES, json!("true")),
        json!(true)
    );

    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, JsonValue::Null),
        json!(0)
    );
    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, json!(1_735_000_000_000u64)),
        json!(1_735_000_000_000u64)
    );
    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, json!(1_735_000_000_000.0_f64)),
        json!(1_735_000_000_000u64)
    );
    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, json!(-42)),
        json!(0)
    );
    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, json!(123.5)),
        json!(0)
    );
    assert_eq!(
        normalized_preference(LAST_UPDATE_CHECK_AT, json!("1735000000000")),
        json!(0)
    );

    let dir = TempDir::new();
    let prefs = load_preferences(&ConfigStore::new(dir.path()));
    assert_eq!(
        prefs[UPDATE_CHANNEL],
        json!(default_update_channel_for_version(env!(
            "DANGOFBT_APP_VERSION"
        )))
    );
    assert_eq!(
        prefs[INSTALLED_UPDATE_CHANNEL],
        json!(default_update_channel_for_version(env!(
            "DANGOFBT_APP_VERSION"
        )))
    );
    assert_eq!(prefs[AUTO_CHECK_UPDATES], json!(true));
    assert_eq!(prefs[LAST_UPDATE_CHECK_AT], json!(0));
}

#[test]
fn load_preferences_preserves_saved_subscriptions() {
    let dir = TempDir::new();
    let config = ConfigStore::new(dir.path());

    let manual_override = serde_json::to_vec(&json!({
        "updateChannel": "nightly",
        "installedUpdateChannel": "beta",
        "lastUpdateCheckAt": 1_735_000_000_111u64,
    }))
    .unwrap();
    config.save_ui_preferences(&manual_override).unwrap();
    let (preserved, should_persist) = load_preferences_for_version(&config, "26.12.0-beta.4");
    assert!(!should_persist);
    assert_eq!(preserved[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(preserved[INSTALLED_UPDATE_CHANNEL], json!("beta"));
    assert_eq!(preserved[LAST_UPDATE_CHECK_AT], json!(1_735_000_000_111u64));

    let tracked_nightly = serde_json::to_vec(&json!({
        "updateChannel": "nightly",
        "installedUpdateChannel": "nightly",
        "lastUpdateCheckAt": 1_735_000_000_222u64,
    }))
    .unwrap();
    config.save_ui_preferences(&tracked_nightly).unwrap();
    let (preview, should_persist) = load_preferences_for_version(&config, "27.1.0-main.21");
    assert!(!should_persist);
    assert_eq!(preview[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(preview[INSTALLED_UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(preview[LAST_UPDATE_CHECK_AT], json!(1_735_000_000_222u64));
    let (switched, should_persist) = load_preferences_for_version(&config, "26.12.0-beta.3");
    assert!(should_persist);
    assert_eq!(switched[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(switched[INSTALLED_UPDATE_CHANNEL], json!("beta"));
    assert_eq!(switched[LAST_UPDATE_CHECK_AT], json!(0));

    let (switched_stable, should_persist_stable) = load_preferences_for_version(&config, "26.12.0");
    assert!(should_persist_stable);
    assert_eq!(switched_stable[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(switched_stable[INSTALLED_UPDATE_CHANNEL], json!("stable"));
    assert_eq!(switched_stable[LAST_UPDATE_CHECK_AT], json!(0));

    let corrupted_dir = TempDir::new();
    let corrupted_config = ConfigStore::new(corrupted_dir.path());
    fs::write(corrupted_dir.path().join("ui_preferences.json"), "{broken").unwrap();
    let (fallback, should_persist) =
        load_preferences_for_version(&corrupted_config, "26.12.0-beta.3");
    assert!(!should_persist);
    assert_eq!(fallback[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(fallback[INSTALLED_UPDATE_CHANNEL], json!("beta"));
}

#[test]
fn load_preferences_preserves_subscribed_channel_across_cascaded_in_app_updates() {
    // Beta user on 26.12.0-beta.5 updating in-app to cascaded stable 26.12.0 keeps beta.
    let beta_dir = TempDir::new();
    let beta_config = ConfigStore::new(beta_dir.path());
    let (mut beta_prefs, should_persist) =
        load_preferences_for_version(&beta_config, "26.12.0-beta.5");
    assert!(!should_persist);
    assert_eq!(beta_prefs[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(beta_prefs[INSTALLED_UPDATE_CHANNEL], json!("beta"));
    beta_prefs.insert(LAST_UPDATE_CHECK_AT.to_owned(), json!(1_735_000_000_100u64));
    beta_prefs.insert(
        PENDING_APP_UPDATE.to_owned(),
        json!({
            "version": "26.12.0",
            "channel": "beta",
        }),
    );
    beta_config
        .save_ui_preferences(&serde_json::to_vec(&beta_prefs).unwrap())
        .unwrap();

    let (beta_first_launch, should_persist) = load_preferences_for_version(&beta_config, "26.12.0");
    assert!(should_persist);
    assert_eq!(beta_first_launch[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(beta_first_launch[INSTALLED_UPDATE_CHANNEL], json!("stable"));
    assert_eq!(beta_first_launch[LAST_UPDATE_CHECK_AT], json!(0));
    assert!(!beta_first_launch.contains_key(PENDING_APP_UPDATE));

    beta_prefs.insert(UPDATE_CHANNEL.into(), json!("nightly"));
    beta_config
        .save_ui_preferences(&serde_json::to_vec(&beta_prefs).unwrap())
        .unwrap();
    let (changed, _) = load_preferences_for_version(&beta_config, "26.12.0");
    assert_eq!(changed[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(changed[INSTALLED_UPDATE_CHANNEL], json!("stable"));
    assert!(!changed.contains_key(PENDING_APP_UPDATE));

    // Subsequent normal restart on 26.12.0 stays on beta without rewriting preferences.
    beta_config
        .save_ui_preferences(&serde_json::to_vec(&beta_first_launch).unwrap())
        .unwrap();
    let (beta_second_launch, should_persist) =
        load_preferences_for_version(&beta_config, "26.12.0");
    assert!(!should_persist);
    assert_eq!(beta_second_launch[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(
        beta_second_launch[INSTALLED_UPDATE_CHANNEL],
        json!("stable")
    );
    assert!(!beta_second_launch.contains_key(PENDING_APP_UPDATE));

    let nightly_dir = TempDir::new();
    let nightly_config = ConfigStore::new(nightly_dir.path());
    let (mut nightly_prefs, should_persist) =
        load_preferences_for_version(&nightly_config, "26.12.0-main.13");
    assert!(!should_persist);
    assert_eq!(nightly_prefs[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(nightly_prefs[INSTALLED_UPDATE_CHANNEL], json!("nightly"));
    nightly_prefs.insert(LAST_UPDATE_CHECK_AT.to_owned(), json!(1_735_000_000_300u64));
    nightly_prefs.insert(
        PENDING_APP_UPDATE.to_owned(),
        json!({
            "version": "26.12.0",
            "channel": "nightly",
        }),
    );
    nightly_config
        .save_ui_preferences(&serde_json::to_vec(&nightly_prefs).unwrap())
        .unwrap();

    let (nightly_first_launch, should_persist) =
        load_preferences_for_version(&nightly_config, "26.12.0");
    assert!(should_persist);
    assert_eq!(nightly_first_launch[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(
        nightly_first_launch[INSTALLED_UPDATE_CHANNEL],
        json!("stable")
    );
    assert_eq!(nightly_first_launch[LAST_UPDATE_CHECK_AT], json!(0));
    assert!(!nightly_first_launch.contains_key(PENDING_APP_UPDATE));

    // Subsequent normal restart on 26.12.0 stays on nightly without rewriting preferences.
    nightly_config
        .save_ui_preferences(&serde_json::to_vec(&nightly_first_launch).unwrap())
        .unwrap();
    let (nightly_second_launch, should_persist) =
        load_preferences_for_version(&nightly_config, "26.12.0");
    assert!(!should_persist);
    assert_eq!(nightly_second_launch[UPDATE_CHANNEL], json!("nightly"));
    assert_eq!(
        nightly_second_launch[INSTALLED_UPDATE_CHANNEL],
        json!("stable")
    );
    assert!(!nightly_second_launch.contains_key(PENDING_APP_UPDATE));
}

#[test]
fn load_preferences_ignores_and_strips_mismatched_or_corrupted_pending_app_update() {
    let dir = TempDir::new();
    let config = ConfigStore::new(dir.path());

    // Aborted update to 26.12.0 relaunched on 26.12.0-beta.5 strips marker and keeps timestamp.
    let aborted = serde_json::to_vec(&json!({
        "updateChannel": "beta",
        "installedUpdateChannel": "beta",
        "lastUpdateCheckAt": 1_735_000_000_444u64,
        "pendingAppUpdate": {
            "version": "26.12.0",
            "channel": "beta",
        },
    }))
    .unwrap();
    config.save_ui_preferences(&aborted).unwrap();
    let (relaunched, should_persist) = load_preferences_for_version(&config, "26.12.0-beta.5");
    assert!(should_persist);
    assert_eq!(relaunched[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(relaunched[INSTALLED_UPDATE_CHANNEL], json!("beta"));
    assert_eq!(
        relaunched[LAST_UPDATE_CHECK_AT],
        json!(1_735_000_000_444u64)
    );
    assert!(!relaunched.contains_key(PENDING_APP_UPDATE));

    // Manual downgrade to 26.12.0-beta.4 with stale marker targeting 26.12.0 strips marker.
    config.save_ui_preferences(&aborted).unwrap();
    let (downgraded, should_persist) = load_preferences_for_version(&config, "26.12.0-beta.4");
    assert!(should_persist);
    assert_eq!(downgraded[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(downgraded[INSTALLED_UPDATE_CHANNEL], json!("beta"));
    assert!(!downgraded.contains_key(PENDING_APP_UPDATE));

    // A different stable install does not fulfill the pending update or change the subscription.
    config.save_ui_preferences(&aborted).unwrap();
    let (manual_stable, should_persist) = load_preferences_for_version(&config, "26.12.1");
    assert!(should_persist);
    assert_eq!(manual_stable[UPDATE_CHANNEL], json!("beta"));
    assert_eq!(manual_stable[INSTALLED_UPDATE_CHANNEL], json!("stable"));
    assert_eq!(manual_stable[LAST_UPDATE_CHECK_AT], json!(0));
    assert!(!manual_stable.contains_key(PENDING_APP_UPDATE));

    // Corrupted pendingAppUpdate values are stripped cleanly without breaking other preferences.
    for malformed in [
        json!("broken"),
        JsonValue::Null,
        json!({ "version": "", "channel": "beta" }),
        json!({ "version": "26.12.0", "channel": "unknown" }),
    ] {
        let raw = serde_json::to_vec(&json!({
            "themeId": "hanami",
            "updateChannel": "beta",
            "installedUpdateChannel": "beta",
            "lastUpdateCheckAt": 1_735_000_000_555u64,
            "pendingAppUpdate": malformed,
        }))
        .unwrap();
        config.save_ui_preferences(&raw).unwrap();
        let (cleaned, should_persist) = load_preferences_for_version(&config, "26.12.0-beta.5");
        assert!(should_persist);
        assert_eq!(cleaned["themeId"], json!("hanami"));
        assert_eq!(cleaned[UPDATE_CHANNEL], json!("beta"));
        assert_eq!(cleaned[INSTALLED_UPDATE_CHANNEL], json!("beta"));
        assert_eq!(cleaned[LAST_UPDATE_CHECK_AT], json!(1_735_000_000_555u64));
        assert!(!cleaned.contains_key(PENDING_APP_UPDATE));
    }
}

#[test]
fn build_info_includes_numeric_build_from_nsh_json() {
    let info = DangoFbtEngineSession::build_info();
    assert_eq!(info["name"], env!("DANGOFBT_APP_NAME"));
    assert_eq!(info["appId"], env!("DANGOFBT_APP_ID"));
    assert_eq!(info["version"], env!("DANGOFBT_APP_VERSION"));
    assert_eq!(
        info["build"].as_u64(),
        Some(env!("DANGOFBT_APP_BUILD").parse::<u64>().unwrap())
    );
    assert!(info["build"].as_u64().unwrap() >= 1);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        assert_eq!(
            info["announcementsUrl"].as_str(),
            Some("https://updates.dangovr.dev/dangofbt/announcements/latest.json")
        );
        assert!(
            !info["updaterPublicKey"]
                .as_str()
                .unwrap_or_default()
                .is_empty()
        );
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop_tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::{Read as _, Write as _};
    use std::net::{TcpListener, TcpStream};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use nsh_core::JsonValue;
    use serde_json::json;

    use super::{
        TEST_APP_ID, TEST_PUBLIC_KEY, TEST_RUNNING_VERSION, TempDir, base_probe,
        sample_standalone_inventory_bytes, sample_updater_config_bytes,
    };
    use crate::nsh_exports::app_updater::discovery::{
        self, redact_url, resolve_redirect_url, validate_update_url,
    };
    use crate::nsh_exports::app_updater::handoff::{
        HandoffSpec, failure_log_path, is_same_or_inside_path, prepare_windows_setup_handoff_with,
        resolve_strict_staging_dir_with_fallback,
    };
    use crate::nsh_exports::app_updater::ownership::{
        DistributionKind, OwnershipAssessment, ProbeEntry, STANDALONE_INVENTORY_REL, TargetOs,
        UPDATER_CONFIG_REL, classify_installation,
    };
    use crate::nsh_exports::app_updater::windows_setup::{
        VerifiedOffer, download_verified, native_offer, staged_paths,
    };
    use crate::nsh_exports::app_updater::{ActivityBlockers, InstallRoute, UpdaterRuntimeState};

    // Deterministic Ed25519 secret seed `[1u8; 32]` matching `TEST_PUBLIC_KEY`.
    const TEST_SECRET_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

    // --- Desktop ownership classifier tests ---

    #[test]
    fn ownership_classifies_windows_installed_even_when_dir_is_writable() {
        let mut probe = base_probe(TargetOs::Windows);
        probe.exe_dir = Some(PathBuf::from(
            r"\\?\c:\Users\Alice\AppData\Local\Programs\DangoFBT\",
        ));
        probe.inno_app_path = Some(r"C:\Users\Alice\AppData\Local\Programs\DangoFBT".into());
        probe.dir_writable = true;
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            "https://updates.dangovr.dev/dangofbt",
        ));
        probe.entries = vec![
            ProbeEntry::file("DangoFBT.exe"),
            ProbeEntry::file("drivers/current.txt"),
            ProbeEntry::file("unins000.exe"),
            ProbeEntry::file(UPDATER_CONFIG_REL),
        ];

        let assessed = classify_installation(&probe);
        assert_eq!(assessed.distribution, DistributionKind::WindowsInstalled);
        assert_eq!(assessed.managed_format, None);
        assert!(assessed.updater_configured);
        assert!(assessed.can_install_windows_setup);
        assert!(!assessed.can_install_standalone);
        assert_eq!(
            assessed.available_channels,
            vec!["stable", "beta", "nightly"]
        );
        assert_eq!(
            assessed.channel_urls,
            BTreeMap::from([
                (
                    "beta".to_owned(),
                    "https://updates.dangovr.dev/dangofbt/beta/latest.json".to_owned(),
                ),
                (
                    "nightly".to_owned(),
                    "https://updates.dangovr.dev/dangofbt/nightly/latest.json".to_owned(),
                ),
                (
                    "stable".to_owned(),
                    "https://updates.dangovr.dev/dangofbt/stable/latest.json".to_owned(),
                ),
            ])
        );
        assert_eq!(
            assessed.extensions_origin.as_deref(),
            Some("https://updates.dangovr.dev/dangofbt/extensions")
        );
        assert!(assessed.extra_user_entries.is_empty());

        // Stale config version mismatch disables automated installs.
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            "26.11.0",
            "https://updates.dangovr.dev/dangofbt",
        ));
        let stale = classify_installation(&probe);
        assert_eq!(stale.distribution, DistributionKind::WindowsInstalled);
        assert!(!stale.updater_configured);
        assert!(!stale.can_install_windows_setup);
        assert!(stale.channel_urls.is_empty());
        assert_eq!(stale.extensions_origin, None);
    }

    #[test]
    fn ownership_classifies_clean_standalone_and_ignores_transient_updater_leftovers() {
        let files = [
            "DangoFBT.exe",
            "nsh/app.json",
            UPDATER_CONFIG_REL,
            STANDALONE_INVENTORY_REL,
        ];
        let mut probe = base_probe(TargetOs::Windows);
        probe.exe_dir = Some(PathBuf::from(r"D:\Portable\DangoFBT"));
        probe.dir_writable = true;
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            "https://updates.dangovr.dev/dangofbt",
        ));
        probe.standalone_inventory_bytes = Some(sample_standalone_inventory_bytes(&files));
        probe.entries = vec![
            ProbeEntry::file("DangoFBT.exe"),
            ProbeEntry::dir("nsh"),
            ProbeEntry::dir("nsh/assets"),
            ProbeEntry::file("nsh/app.json"),
            ProbeEntry::file(UPDATER_CONFIG_REL),
            ProbeEntry::file(STANDALONE_INVENTORY_REL),
            ProbeEntry::file(".nsh-updater-old-1234"),
            ProbeEntry::dir(".nsh-updater-staged-1234.1-DangoFBT"),
        ];

        let assessed = classify_installation(&probe);
        assert_eq!(assessed.distribution, DistributionKind::Standalone);
        assert!(assessed.updater_configured);
        assert!(!assessed.can_install_windows_setup);
        assert!(assessed.can_install_standalone);
        assert!(assessed.extra_user_entries.is_empty());
    }

    #[test]
    fn ownership_classifies_standalone_mixed_and_lists_extra_user_entries() {
        let files = [
            "DangoFBT.exe",
            "nsh/app.json",
            UPDATER_CONFIG_REL,
            STANDALONE_INVENTORY_REL,
        ];
        let mut probe = base_probe(TargetOs::Linux);
        probe.dir_writable = true;
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            "https://updates.dangovr.dev/dangofbt",
        ));
        probe.standalone_inventory_bytes = Some(sample_standalone_inventory_bytes(&files));
        probe.entries = vec![
            ProbeEntry::file("DangoFBT.exe"),
            ProbeEntry::dir("nsh"),
            ProbeEntry::dir("nsh/assets"),
            ProbeEntry::file("nsh/app.json"),
            ProbeEntry::file(UPDATER_CONFIG_REL),
            ProbeEntry::file(STANDALONE_INVENTORY_REL),
            ProbeEntry::file("notes.txt"),
            ProbeEntry::dir("custom-avatars"),
            ProbeEntry::file("custom-avatars/avatar.vrm"),
            ProbeEntry::file("nsh/extra.txt"),
        ];

        let assessed = classify_installation(&probe);
        assert_eq!(assessed.distribution, DistributionKind::StandaloneMixed);
        assert!(!assessed.can_install_standalone);
        assert!(!assessed.can_install_windows_setup);
        assert_eq!(
            assessed.extra_user_entries,
            vec!["custom-avatars/", "notes.txt", "nsh/extra.txt"]
        );
    }

    #[test]
    fn ownership_classifies_standalone_readonly() {
        let files = [
            "DangoFBT",
            "nsh/app.json",
            UPDATER_CONFIG_REL,
            STANDALONE_INVENTORY_REL,
        ];
        let mut probe = base_probe(TargetOs::Linux);
        probe.dir_writable = false;
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            "https://updates.dangovr.dev/dangofbt",
        ));
        probe.standalone_inventory_bytes = Some(sample_standalone_inventory_bytes(&files));
        probe.entries = vec![
            ProbeEntry::file("DangoFBT"),
            ProbeEntry::dir("nsh"),
            ProbeEntry::dir("nsh/assets"),
            ProbeEntry::file("nsh/app.json"),
            ProbeEntry::file(UPDATER_CONFIG_REL),
            ProbeEntry::file(STANDALONE_INVENTORY_REL),
        ];

        let assessed = classify_installation(&probe);
        assert_eq!(assessed.distribution, DistributionKind::StandaloneReadonly);
        assert!(!assessed.can_install_standalone);
        assert!(assessed.extra_user_entries.is_empty());
    }

    // --- Local loopback HTTP test server ---

    #[derive(Clone)]
    enum RouteBehavior {
        Static {
            status: u16,
            headers: Vec<(String, String)>,
            body: Vec<u8>,
        },
        DelayedStatic {
            delay: Duration,
            body: Vec<u8>,
        },
        TruncatedTcpDrop {
            declared_len: usize,
            body: Vec<u8>,
        },
        RangeAware {
            body: Vec<u8>,
            honors_range: bool,
            drop_first_request_at: Option<usize>,
            request_count: Arc<AtomicU64>,
        },
        SlowTrickle {
            body: Vec<u8>,
            chunk_size: usize,
            delay: Duration,
        },
    }

    struct MockHttpServer {
        base_url: String,
        seen_ranges: Arc<Mutex<Vec<Option<String>>>>,
        shutdown: Arc<AtomicBool>,
        addr: std::net::SocketAddr,
        thread: Option<thread::JoinHandle<()>>,
    }

    impl MockHttpServer {
        fn start(routes: BTreeMap<String, RouteBehavior>) -> Self {
            Self::start_on(TcpListener::bind("127.0.0.1:0").unwrap(), routes)
        }

        fn start_on(listener: TcpListener, routes: BTreeMap<String, RouteBehavior>) -> Self {
            let addr = listener.local_addr().unwrap();
            let shutdown = Arc::new(AtomicBool::new(false));
            let seen_ranges = Arc::new(Mutex::new(Vec::new()));
            let routes = Arc::new(routes);

            let shutdown_bg = Arc::clone(&shutdown);
            let seen_bg = Arc::clone(&seen_ranges);
            let thread = thread::spawn(move || {
                for stream in listener.incoming() {
                    if shutdown_bg.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(stream) = stream else {
                        continue;
                    };
                    let routes = Arc::clone(&routes);
                    let seen = Arc::clone(&seen_bg);
                    thread::spawn(move || handle_mock_connection(stream, &routes, &seen));
                }
            });

            Self {
                base_url: format!("http://{addr}"),
                seen_ranges,
                shutdown,
                addr,
                thread: Some(thread),
            }
        }

        fn base_url(&self) -> &str {
            &self.base_url
        }

        fn seen_ranges(&self) -> Vec<Option<String>> {
            self.seen_ranges.lock().unwrap().clone()
        }
    }

    impl Drop for MockHttpServer {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::Release);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.thread.take() {
                let _ = handle.join();
            }
        }
    }

    fn read_http_request(stream: &mut TcpStream) -> Option<(String, Option<String>)> {
        let mut raw = Vec::new();
        let mut buf = [0u8; 1024];
        loop {
            let n = stream.read(&mut buf).ok()?;
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            if raw.windows(4).any(|w| w == b"\r\n\r\n") || raw.len() > 16 * 1024 {
                break;
            }
        }
        let text = String::from_utf8_lossy(&raw);
        let mut lines = text.split("\r\n");
        let req_line = lines.next()?;
        let path = req_line.split_whitespace().nth(1)?.to_owned();
        let mut range_header = None;
        for line in lines {
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("range")
            {
                range_header = Some(value.trim().to_owned());
            }
        }
        Some((path, range_header))
    }

    fn handle_mock_connection(
        mut stream: TcpStream,
        routes: &BTreeMap<String, RouteBehavior>,
        seen_ranges: &Mutex<Vec<Option<String>>>,
    ) {
        let Some((path, range)) = read_http_request(&mut stream) else {
            return;
        };
        let Some(route) = routes.get(&path) else {
            let _ = stream.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        };

        match route {
            RouteBehavior::Static {
                status,
                headers,
                body,
            } => {
                let mut head = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n",
                    body.len()
                );
                for (k, v) in headers {
                    head.push_str(&format!("{k}: {v}\r\n"));
                }
                head.push_str("\r\n");
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
            }
            RouteBehavior::DelayedStatic { delay, body } => {
                thread::sleep(*delay);
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
            }
            RouteBehavior::TruncatedTcpDrop { declared_len, body } => {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {declared_len}\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
                let _ = stream.flush();
            }
            RouteBehavior::RangeAware {
                body,
                honors_range,
                drop_first_request_at,
                request_count,
            } => {
                seen_ranges.lock().unwrap().push(range.clone());
                let call_num = request_count.fetch_add(1, Ordering::AcqRel);
                if call_num == 0
                    && let Some(cut) = drop_first_request_at
                {
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(&body[..(*cut).min(body.len())]);
                    let _ = stream.flush();
                    return;
                }
                if *honors_range
                    && let Some(range_val) = range.as_deref()
                    && let Some(start_str) = range_val
                        .strip_prefix("bytes=")
                        .and_then(|rest| rest.strip_suffix('-'))
                    && let Ok(start) = start_str.parse::<usize>()
                    && start < body.len()
                {
                    let slice = &body[start..];
                    let end = body.len() - 1;
                    let head = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len(),
                        slice.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(slice);
                    return;
                }
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
            }
            RouteBehavior::SlowTrickle {
                body,
                chunk_size,
                delay,
            } => {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                if stream.write_all(head.as_bytes()).is_err() {
                    return;
                }
                for chunk in body.chunks(*chunk_size) {
                    if stream.write_all(chunk).is_err() {
                        return;
                    }
                    let _ = stream.flush();
                    thread::sleep(*delay);
                }
            }
        }
    }

    fn static_ok(body: Vec<u8>) -> RouteBehavior {
        RouteBehavior::Static {
            status: 200,
            headers: Vec::new(),
            body,
        }
    }

    fn signed_manifest_routes(
        prefix: &str,
        manifest_json: &JsonValue,
        routes: &mut BTreeMap<String, RouteBehavior>,
    ) {
        let manifest_bytes = serde_json::to_vec(manifest_json).unwrap();
        let sig = nsh_updater::sign(TEST_SECRET_KEY, &manifest_bytes).unwrap();
        routes.insert(format!("{prefix}/latest.json"), static_ok(manifest_bytes));
        routes.insert(
            format!("{prefix}/latest.json.sig"),
            static_ok(sig.into_bytes()),
        );
    }

    fn check_setup(
        config: &[u8],
        app_id: &str,
        version: &str,
        channel: &str,
        locale: &str,
    ) -> Result<Option<VerifiedOffer>, String> {
        let mut probe = base_probe(TargetOs::Windows);
        probe.app_id = app_id.into();
        probe.running_version = version.into();
        probe.updater_config_bytes = Some(config.to_vec());
        let update = discovery::check(
            &probe,
            DistributionKind::WindowsInstalled,
            "x86_64",
            channel,
            locale,
        )?;
        match update {
            Some(update) => native_offer(&update, app_id, DistributionKind::WindowsInstalled),
            None => Ok(None),
        }
    }

    #[test]
    fn discovery_distinguishes_unpublished_from_signed_releases_without_an_asset() {
        let mut routes = BTreeMap::new();
        let notes = "更新说明";
        let sha = "abcdef0123456789abcdef0123456789abcdef01";
        let page = "https://github.com/DangoVR/DangoFBT/releases/tag/v26.12.0";
        let manifest = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0",
            "build": 65535,
            "commitSha": sha,
            "releasePage": page,
            "localizedNotes": {
                "zh-Hans": {"url": "notes.md", "sha256": nsh_updater::sha256(notes.as_bytes())}
            },
            "platforms": {
                "android": {"url": "universal.apk"},
                "android-aarch64": {"url": "arm.apk"},
                "linux-x86_64": {"url": "portable.tar.gz"},
                "macos-aarch64": {"url": "app.dmg"},
                "windows-x86_64": {"url": "portable.zip"}
            }
        });
        signed_manifest_routes("/beta", &manifest, &mut routes);
        let note_requests = Arc::new(AtomicU64::new(0));
        routes.insert(
            "/beta/notes.md".into(),
            RouteBehavior::RangeAware {
                body: notes.as_bytes().to_vec(),
                honors_range: false,
                drop_first_request_at: None,
                request_count: Arc::clone(&note_requests),
            },
        );
        signed_manifest_routes("/nightly", &manifest, &mut routes);
        let server = MockHttpServer::start(routes);
        let mut probe = base_probe(TargetOs::Ios);
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            server.base_url(),
        ));
        let check = |probe: &super::InstallProbe, distribution, arch: &str, channel: &str| {
            discovery::check(probe, distribution, arch, channel, "zh-Hans")
                .map(|update| discovery::response(update.as_ref()))
        };
        let mobile = DistributionKind::Mobile;
        assert_eq!(
            check(&probe, mobile, "aarch64", "stable").unwrap(),
            json!({"status": "unpublished"})
        );
        assert!(check(&probe, mobile, "aarch64", "nightly").is_err());
        let release = check(&probe, mobile, "aarch64", "beta").unwrap();
        assert_eq!(release["status"], "newer");
        assert_eq!(release["channel"], "beta");
        assert_eq!(release["version"], "26.12.0");
        assert_eq!(release["build"], 65535);
        assert_eq!(release["commitSha"], sha);
        assert_eq!(release["releasePage"], page);
        assert_eq!(release["notes"], notes);
        assert!(release["assetUrl"].is_null());
        assert_eq!(note_requests.load(Ordering::Acquire), 1);
        let mut current = probe.clone();
        current.running_version = "26.12.0".into();
        current.updater_config_bytes =
            Some(sample_updater_config_bytes("26.12.0", server.base_url()));
        let installed = check(&current, mobile, "aarch64", "beta").unwrap();
        assert_eq!(installed["status"], "current");
        assert_eq!(note_requests.load(Ordering::Acquire), 1);
        for (os, distribution, arch, asset) in [
            (TargetOs::Android, mobile, "x86_64", "universal.apk"),
            (TargetOs::Android, mobile, "aarch64", "arm.apk"),
            (
                TargetOs::MacOs,
                DistributionKind::Unknown,
                "aarch64",
                "app.dmg",
            ),
            (
                TargetOs::Windows,
                DistributionKind::Standalone,
                "x86_64",
                "portable.zip",
            ),
            (
                TargetOs::Linux,
                DistributionKind::Standalone,
                "x86_64",
                "portable.tar.gz",
            ),
        ] {
            probe.os = os;
            let result = check(&probe, distribution, arch, "beta").unwrap();
            assert_eq!(
                result["assetUrl"],
                format!("{}/beta/{asset}", server.base_url())
            );
        }
        probe.os = TargetOs::Linux;
        let managed = check(&probe, DistributionKind::Managed, "x86_64", "beta").unwrap();
        assert!(managed["assetUrl"].is_null());
        let arm = check(&probe, DistributionKind::Standalone, "aarch64", "beta").unwrap();
        assert!(arm["assetUrl"].is_null());
    }

    #[test]
    fn discovery_rejects_identity_changed_after_signing() {
        let mut routes = BTreeMap::new();
        let mut manifest = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0",
            "build": 21,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01"
        });
        signed_manifest_routes("/beta", &manifest, &mut routes);
        manifest["build"] = json!(22);
        routes.insert(
            "/beta/latest.json".into(),
            static_ok(serde_json::to_vec(&manifest).unwrap()),
        );
        let server = MockHttpServer::start(routes);
        let mut probe = base_probe(TargetOs::Android);
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            server.base_url(),
        ));
        assert!(
            discovery::check(&probe, DistributionKind::Mobile, "aarch64", "beta", "en").is_err()
        );
    }

    #[test]
    fn windows_setup_check_resolves_verified_offer_and_localized_notes() {
        let zh_notes = "中文更新说明：修复校准稳定性";
        let zh_hash = nsh_updater::sha256(zh_notes.as_bytes());
        let payload = b"setup-installer-binary-v26-12-0";
        let payload_sha = nsh_updater::sha256(payload);

        let mut routes = BTreeMap::new();
        let manifest = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0",
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "notes": "English default notes",
            "localizedNotes": {
                "zh-Hans": { "url": "notes.zh-Hans.md", "sha256": zh_hash },
            },
            "platforms": {
                "windows-x86_64": {
                    "url": "portable.zip", "sha256": nsh_updater::sha256(b"zip"), "size": 3,
                    "deltas": [{
                        "from": TEST_RUNNING_VERSION, "base": nsh_updater::sha256(b"base"),
                        "url": "portable.delta", "sha256": nsh_updater::sha256(b"patch"),
                        "size": 5, "result": nsh_updater::sha256(b"tree"),
                    }],
                },
                "windows-x86_64-setup": {
                    "url": "DangoFBT-26.12.0-windows-x86_64-setup.exe",
                    "sha256": payload_sha,
                    "size": payload.len(),
                },
            },
        });
        signed_manifest_routes("/stable", &manifest, &mut routes);
        routes.insert(
            "/stable/notes.zh-Hans.md".into(),
            static_ok(zh_notes.as_bytes().to_vec()),
        );
        routes.insert(
            "/stable/DangoFBT-26.12.0-windows-x86_64-setup.exe".into(),
            static_ok(payload.to_vec()),
        );
        let server = MockHttpServer::start(routes);
        let config = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());

        let offer = check_setup(
            &config,
            TEST_APP_ID,
            TEST_RUNNING_VERSION,
            "stable",
            "zh-Hans-CN",
        )
        .unwrap()
        .expect("expected newer stable offer");
        assert_eq!(offer.version, "26.12.0");
        assert_eq!(offer.channel, "stable");
        assert_eq!(offer.notes.as_deref(), Some(zh_notes));
        assert_eq!(offer.size, payload.len() as u64);
        assert_eq!(offer.sha256, payload_sha);
        let staging = TempDir::new();
        let path = download_verified(
            &offer,
            staging.path(),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(fs::read(path).unwrap(), payload);
    }

    #[test]
    fn windows_setup_check_rejects_mismatched_config_version_or_id() {
        let config = sample_updater_config_bytes("26.11.0", "https://updates.dangovr.dev/dangofbt");
        let err =
            check_setup(&config, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").unwrap_err();
        assert!(err.contains("running version"), "{err}");

        let bad_id_config = serde_json::to_vec(&json!({
            "id": "com.other.app",
            "version": TEST_RUNNING_VERSION,
            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            "publicKey": TEST_PUBLIC_KEY,
        }))
        .unwrap();
        let err = check_setup(
            &bad_id_config,
            TEST_APP_ID,
            TEST_RUNNING_VERSION,
            "stable",
            "en",
        )
        .unwrap_err();
        assert!(err.contains("app id"), "{err}");
    }

    #[test]
    fn windows_setup_check_falls_back_to_default_notes_on_localized_hash_mismatch() {
        let expected_hash = nsh_updater::sha256(b"real-notes");
        let payload = b"setup-payload";
        let payload_sha = nsh_updater::sha256(payload);

        let mut routes = BTreeMap::new();
        let manifest = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0",
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "notes": "Default fallback notes",
            "localizedNotes": {
                "zh-Hans": { "url": "notes.zh-Hans.md", "sha256": expected_hash },
            },
            "platforms": {
                "windows-x86_64-setup": {
                    "url": "setup.exe",
                    "sha256": payload_sha,
                    "size": payload.len(),
                },
            },
        });
        signed_manifest_routes("/stable", &manifest, &mut routes);
        routes.insert(
            "/stable/notes.zh-Hans.md".into(),
            static_ok(b"tampered-notes".to_vec()),
        );
        let server = MockHttpServer::start(routes);
        let config = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());

        let offer = check_setup(
            &config,
            TEST_APP_ID,
            TEST_RUNNING_VERSION,
            "stable",
            "zh-Hans",
        )
        .unwrap()
        .expect("check should succeed with fallback notes");
        assert_eq!(offer.notes.as_deref(), Some("Default fallback notes"));
    }

    #[test]
    fn signed_manifest_matches_packaged_identity_and_selected_source() {
        let mut routes = BTreeMap::new();
        let mut manifest = json!({
            "id": "dev.dangovr.original",
            "channel": "beta",
            "version": "26.12.0",
            "platforms": {}
        });
        signed_manifest_routes("/beta", &manifest, &mut routes);
        signed_manifest_routes("/stable", &manifest, &mut routes);
        let server = MockHttpServer::start(routes);
        let mut probe = base_probe(TargetOs::Windows);
        let mut config: JsonValue = serde_json::from_slice(&sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            server.base_url(),
        ))
        .unwrap();
        config["manifestId"] = manifest["id"].clone();
        probe.updater_config_bytes = Some(serde_json::to_vec(&config).unwrap());
        let check = |probe: &super::InstallProbe, channel: &str| {
            discovery::check(
                probe,
                DistributionKind::WindowsInstalled,
                "x86_64",
                channel,
                "en",
            )
        };
        assert_eq!(check(&probe, "beta").unwrap().unwrap().version, "26.12.0");
        assert!(check(&probe, "stable").unwrap_err().contains("channel"));

        manifest["id"] = json!("dev.dangovr.renamed");
        manifest["replaces"] = json!([TEST_APP_ID]);
        let mut routes = BTreeMap::new();
        signed_manifest_routes("/beta", &manifest, &mut routes);
        let server = MockHttpServer::start(routes);
        probe.updater_config_bytes = Some(sample_updater_config_bytes(
            TEST_RUNNING_VERSION,
            server.base_url(),
        ));
        assert_eq!(check(&probe, "beta").unwrap().unwrap().version, "26.12.0");
    }

    #[test]
    fn windows_setup_check_rejects_bad_or_missing_signature_and_foreign_app_id() {
        let payload_sha = nsh_updater::sha256(b"abc");
        let valid_manifest = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0",
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "platforms": {
                "windows-x86_64-setup": { "url": "setup.exe", "sha256": payload_sha, "size": 3 },
            },
        });

        // 1. Bad signature.
        let mut bad_sig_routes = BTreeMap::new();
        bad_sig_routes.insert(
            "/stable/latest.json".into(),
            static_ok(serde_json::to_vec(&valid_manifest).unwrap()),
        );
        bad_sig_routes.insert(
            "/stable/latest.json.sig".into(),
            static_ok(b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==".to_vec()),
        );
        let server = MockHttpServer::start(bad_sig_routes);
        let cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        assert!(check_setup(&cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").is_err());

        // 2. Missing signature (404).
        let mut missing_sig_routes = BTreeMap::new();
        missing_sig_routes.insert(
            "/stable/latest.json".into(),
            static_ok(serde_json::to_vec(&valid_manifest).unwrap()),
        );
        let server = MockHttpServer::start(missing_sig_routes);
        let cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        assert!(check_setup(&cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").is_err());

        // 3. Validly signed manifest for a foreign app ID must be rejected.
        let mut foreign_routes = BTreeMap::new();
        let foreign_manifest = json!({
            "id": "com.other.app",
            "version": "26.12.0",
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "platforms": {
                "windows-x86_64-setup": { "url": "setup.exe", "sha256": payload_sha, "size": 3 },
            },
        });
        signed_manifest_routes("/stable", &foreign_manifest, &mut foreign_routes);
        let server = MockHttpServer::start(foreign_routes);
        let cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        let err = check_setup(&cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").unwrap_err();
        assert!(err.contains("app id"), "{err}");
    }

    #[test]
    fn windows_setup_check_handles_version_ordering_beta_to_stable_and_missing_platform() {
        let payload_sha = nsh_updater::sha256(b"payload");
        let mut routes = BTreeMap::new();
        signed_manifest_routes(
            "/stable",
            &json!({
                "id": TEST_APP_ID,
                "version": "26.12.0",
                "build": 65535,
                "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
                "platforms": {
                    "windows-x86_64-setup": { "url": "setup.exe", "sha256": payload_sha, "size": 7 },
                },
            }),
            &mut routes,
        );
        signed_manifest_routes(
            "/beta",
            &json!({
                "id": TEST_APP_ID,
                "version": "27.1.0-beta.1",
                "build": 65535,
                "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
                "platforms": {
                    "windows-x86_64": { "url": "portable.zip", "sha256": payload_sha, "size": 7 },
                },
            }),
            &mut routes,
        );
        let server = MockHttpServer::start(routes);

        // Equal version returns None.
        let eq_cfg = sample_updater_config_bytes("26.12.0", server.base_url());
        assert!(
            check_setup(&eq_cfg, TEST_APP_ID, "26.12.0", "stable", "en")
                .unwrap()
                .is_none()
        );

        // Newer running version (older manifest) returns None.
        let newer_cfg = sample_updater_config_bytes("27.1.0", server.base_url());
        assert!(
            check_setup(&newer_cfg, TEST_APP_ID, "27.1.0", "stable", "en")
                .unwrap()
                .is_none()
        );

        // Beta-to-stable: 26.12.0-beta.2 -> stable 26.12.0 offers 26.12.0.
        let beta_cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        let offered = check_setup(&beta_cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en")
            .unwrap()
            .expect("beta should upgrade to same-series stable");
        assert_eq!(offered.version, "26.12.0");

        let newer_beta_cfg = sample_updater_config_bytes("27.1.0-beta.1", server.base_url());
        let switch = check_setup(
            &newer_beta_cfg,
            TEST_APP_ID,
            "27.1.0-beta.1",
            "stable",
            "en",
        )
        .unwrap()
        .unwrap();
        assert!(switch.channel_switch);
        assert_eq!(switch.version, "26.12.0");

        // Missing `windows-x86_64-setup` platform (only ZIP present) returns None.
        assert!(
            check_setup(&eq_cfg, TEST_APP_ID, "26.12.0", "beta", "en")
                .unwrap()
                .is_none()
        );

        // Undeclared channel rejected.
        assert!(check_setup(&eq_cfg, TEST_APP_ID, "26.12.0", "canary", "en").is_err());
    }

    #[test]
    fn discovery_requires_main_page_at_the_configured_feed_root() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let path = "releases/v27.1.0-main.65535/index.html";
        let page = format!("{base}/dangofbt/{path}");
        let mut routes = BTreeMap::new();
        let mut manifest = json!({
            "id": TEST_APP_ID,
            "version": "27.1.0-main.65535",
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "releasePage": page,
            "platforms": {"android": {"url": "app.apk"}}
        });
        signed_manifest_routes("/dangofbt/nightly", &manifest, &mut routes);
        let mut invalid_pages = [
            ("missing", JsonValue::Null),
            (
                "foreign",
                json!(format!("https://example.org/foreign/{path}")),
            ),
            ("root", json!(page)),
            (
                "version",
                json!(format!("{base}/version/releases/v27.1.0-main.1/index.html")),
            ),
            ("query", json!(format!("{base}/query/{path}?download"))),
            (
                "github",
                json!("https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.0-main.65535"),
            ),
        ];
        for (prefix, invalid) in &mut invalid_pages {
            manifest["releasePage"] = invalid.take();
            signed_manifest_routes(&format!("/{prefix}/nightly"), &manifest, &mut routes);
        }
        manifest["version"] = json!("27.1.0-beta.1");
        manifest["releasePage"] = json!(page);
        signed_manifest_routes("/dangofbt/beta", &manifest, &mut routes);
        let server = MockHttpServer::start_on(listener, routes);
        let check = |prefix: &str, channel: &str, os, distribution| {
            let mut probe = base_probe(os);
            probe.updater_config_bytes = Some(sample_updater_config_bytes(
                TEST_RUNNING_VERSION,
                &format!("{}/{prefix}", server.base_url()),
            ));
            discovery::check(&probe, distribution, "aarch64", channel, "en")
                .map(|update| discovery::response(update.as_ref()))
        };
        for (os, distribution) in [
            (TargetOs::Android, DistributionKind::Mobile),
            (TargetOs::Linux, DistributionKind::Managed),
        ] {
            let update = check("dangofbt", "nightly", os, distribution).unwrap();
            assert_eq!(update["releasePage"], page);
            assert_eq!(update["assetUrl"].is_null(), os == TargetOs::Linux);
        }
        let mobile =
            |prefix, channel| check(prefix, channel, TargetOs::Android, DistributionKind::Mobile);
        for (prefix, _) in invalid_pages {
            assert!(mobile(prefix, "nightly").is_err(), "{prefix}");
        }
        assert!(mobile("dangofbt", "beta").is_err());
    }

    #[test]
    fn standalone_only_uses_native_archives_for_channel_switches() {
        let mut routes = BTreeMap::new();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let mut release = json!({
            "id": TEST_APP_ID,
            "version": "26.12.0-main.65535",
            "releasePage": format!("{origin}/releases/v26.12.0-main.65535/index.html"),
            "build": 65535,
            "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
            "platforms": {
                "linux-x86_64": { "url": "portable.tar.gz", "sha256": nsh_updater::sha256(b"linux"), "size": 5 },
                "windows-x86_64": { "url": "portable.zip", "sha256": nsh_updater::sha256(b"windows"), "size": 7 },
            },
        });
        signed_manifest_routes("/nightly", &release, &mut routes);
        release["version"] = json!("26.12.0");
        release["releasePage"] = json!("https://github.com/DangoVR/DangoFBT/releases/tag/v26.12.0");
        signed_manifest_routes("/stable", &release, &mut routes);
        signed_manifest_routes("/beta", &release, &mut routes);
        let server = MockHttpServer::start_on(listener, routes);
        let check = |running: &str, channel: &str| {
            let mut probe = base_probe(if cfg!(windows) {
                TargetOs::Windows
            } else {
                TargetOs::Linux
            });
            probe.running_version = running.into();
            probe.updater_config_bytes =
                Some(sample_updater_config_bytes(running, server.base_url()));
            discovery::check(
                &probe,
                DistributionKind::Standalone,
                "x86_64",
                channel,
                "en",
            )
            .unwrap()
            .unwrap()
        };
        let offer = |update: &discovery::Update| {
            native_offer(update, TEST_APP_ID, DistributionKind::Standalone)
        };
        let main = check("26.12.0-main.1", "nightly");
        assert_eq!(main.status, discovery::Status::Newer);
        assert!(offer(&main).unwrap().is_none());
        let preview = offer(&check(TEST_RUNNING_VERSION, "nightly"))
            .unwrap()
            .unwrap();
        assert_eq!(preview.route, InstallRoute::Standalone);
        assert!(preview.channel_switch);
        assert!(preview.url.ends_with(if cfg!(windows) {
            "portable.zip"
        } else {
            "portable.tar.gz"
        }));
        let mut switch = check("27.1.0-beta.1", "stable");
        assert!(offer(&switch).unwrap().unwrap().channel_switch);
        assert!(
            native_offer(&switch, TEST_APP_ID, DistributionKind::StandaloneMixed)
                .unwrap()
                .is_none()
        );
        switch.asset.as_mut().unwrap().url = "https://example.org/setup.exe".into();
        assert!(offer(&switch).is_err());
        assert!(
            offer(&check(TEST_RUNNING_VERSION, "beta"))
                .unwrap()
                .is_none()
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn standalone_cancel_tamper_rollback_and_full_replacement() {
        use crate::nsh_exports::app_updater::stage_standalone;
        use std::os::unix::fs::PermissionsExt as _;

        let dir = TempDir::new();
        let root = dir.path().join("installed");
        let exe = root.join("DangoFBT");
        fs::create_dir(&root).unwrap();
        fs::write(&exe, b"old").unwrap();
        let installation = nsh_updater::install::Installation::directory(&root, &exe).unwrap();
        let new = dir.path().join("new");
        fs::create_dir(&new).unwrap();
        fs::write(new.join("DangoFBT"), b"replacement").unwrap();
        fs::set_permissions(new.join("DangoFBT"), fs::Permissions::from_mode(0o755)).unwrap();
        let archive = std::process::Command::new("tar")
            .current_dir(dir.path())
            .args(["-czf", "-", "new"])
            .output()
            .unwrap();
        assert!(archive.status.success());
        let payload = archive.stdout;
        let size = payload.len() as u64;
        let sha256 = nsh_updater::sha256(&payload);
        let server =
            MockHttpServer::start(BTreeMap::from([("/app.tar.gz".into(), static_ok(payload))]));
        let offer = VerifiedOffer {
            route: InstallRoute::Standalone,
            channel_switch: true,
            offer_id: 0,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: format!("{}/app.tar.gz", server.base_url()),
            sha256,
            size,
            staged_path: None,
        };
        let mut state = UpdaterRuntimeState::default();
        let generation = state.begin_check().unwrap();
        let id = state
            .finish_check(generation, Ok(Some(offer)))
            .unwrap()
            .unwrap()
            .offer_id;
        let route = InstallRoute::Standalone;
        let (generation, offer, cancel) = state.begin_download(id, route).unwrap();
        let staging = dir.path().join("staging");
        let result = download_verified(&offer, &staging, &cancel, &mut |_, _| {
            state.cancel_download()
        });
        assert!(result.is_err());
        state.finish_download(generation, id, &result);
        assert!(!staged_paths(&staging, &offer).1.exists());
        assert!(state.reserve_handoff(id, route).is_err());

        let (generation, offer, cancel) = state.begin_download(id, route).unwrap();
        let mut progress = None;
        let result = download_verified(&offer, &staging, &cancel, &mut |rx, size| {
            progress = Some((rx, size))
        });
        state.finish_download(generation, id, &result);
        assert_eq!(progress, Some((offer.size, offer.size)));
        assert!(result.unwrap().to_string_lossy().ends_with(".tar.gz"));
        assert!(state.reserve_handoff(id, InstallRoute::Setup).is_err());
        let (_, offer) = state.reserve_handoff(id, route).unwrap();
        let mut mismatched = offer.clone();
        mismatched.size += 1;
        assert!(stage_standalone(&installation, &staging, &mismatched).is_err());
        mismatched.size = offer.size;
        let last = mismatched.sha256.pop().unwrap();
        mismatched.sha256.push(if last == '0' { '1' } else { '0' });
        assert!(stage_standalone(&installation, &staging, &mismatched).is_err());
        let staged = stage_standalone(&installation, &staging, &offer).unwrap();
        drop(staged);
        state.rollback_handoff();
        assert_eq!(fs::read(&exe).unwrap(), b"old");

        let (generation, offer) = state.reserve_handoff(id, route).unwrap();
        let staged = stage_standalone(&installation, &staging, &offer).unwrap();
        state.commit_handoff(generation).unwrap();
        assert_eq!(staged.finish().unwrap(), exe);
        assert_eq!(fs::read(&exe).unwrap(), b"replacement");
    }

    #[test]
    fn windows_setup_check_rejects_missing_size_or_sha256() {
        let payload_sha = nsh_updater::sha256(b"payload");

        let mut no_size_routes = BTreeMap::new();
        signed_manifest_routes(
            "/stable",
            &json!({
                "id": TEST_APP_ID,
                "version": "26.12.0",
                "build": 65535,
                "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
                "platforms": {
                    "windows-x86_64-setup": { "url": "setup.exe", "sha256": payload_sha },
                },
            }),
            &mut no_size_routes,
        );
        let server = MockHttpServer::start(no_size_routes);
        let cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        let err = check_setup(&cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").unwrap_err();
        assert!(err.contains("size"), "{err}");

        let mut no_sha_routes = BTreeMap::new();
        signed_manifest_routes(
            "/stable",
            &json!({
                "id": TEST_APP_ID,
                "version": "26.12.0",
                "build": 65535,
                "commitSha": "abcdef0123456789abcdef0123456789abcdef01",
                "platforms": {
                    "windows-x86_64-setup": { "url": "setup.exe", "size": 7 },
                },
            }),
            &mut no_sha_routes,
        );
        let server = MockHttpServer::start(no_sha_routes);
        let cfg = sample_updater_config_bytes(TEST_RUNNING_VERSION, server.base_url());
        let err = check_setup(&cfg, TEST_APP_ID, TEST_RUNNING_VERSION, "stable", "en").unwrap_err();
        assert!(err.contains("sha256"), "{err}");
    }

    #[test]
    fn windows_setup_download_rejects_truncated_and_tampered_transfers() {
        let payload: Vec<u8> = (0..4096).map(|i| (i % 251) as u8).collect();
        let payload_sha = nsh_updater::sha256(&payload);

        let mut trunc_routes = BTreeMap::new();
        trunc_routes.insert(
            "/setup.exe".into(),
            RouteBehavior::TruncatedTcpDrop {
                declared_len: payload.len(),
                body: payload[..1024].to_vec(),
            },
        );
        let server = MockHttpServer::start(trunc_routes);
        let dir = TempDir::new();
        let offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 1,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: format!("{}/setup.exe", server.base_url()),
            sha256: payload_sha,
            size: payload.len() as u64,
            staged_path: None,
        };
        let cancel = AtomicBool::new(false);
        assert!(download_verified(&offer, dir.path(), &cancel, &mut |_, _| {}).is_err());
        let (final_path, part_path) = staged_paths(dir.path(), &offer);
        assert!(!final_path.exists());
        assert!(part_path.is_file());

        let mut tampered = payload;
        tampered[2048] ^= 0xff;
        let mut tamper_routes = BTreeMap::new();
        tamper_routes.insert("/setup.exe".into(), static_ok(tampered));
        let server = MockHttpServer::start(tamper_routes);
        let dir2 = TempDir::new();
        let offer2 = VerifiedOffer {
            url: format!("{}/setup.exe", server.base_url()),
            ..offer
        };
        let err = download_verified(&offer2, dir2.path(), &cancel, &mut |_, _| {}).unwrap_err();
        assert!(
            err.contains("SHA-256") || err.contains("verification"),
            "{err}"
        );
        let (final2, part2) = staged_paths(dir2.path(), &offer2);
        assert!(!final2.exists());
        assert!(!part2.exists());
    }

    #[test]
    fn windows_setup_download_cancellation_deletes_partial_file_during_stream_and_connect() {
        // 1. Cancel mid-stream.
        let payload = vec![0x5a; 32 * 1024];
        let payload_sha = nsh_updater::sha256(&payload);
        let mut routes = BTreeMap::new();
        routes.insert(
            "/setup.exe".into(),
            RouteBehavior::SlowTrickle {
                body: payload.clone(),
                chunk_size: 4096,
                delay: Duration::from_millis(25),
            },
        );
        let server = MockHttpServer::start(routes);
        let dir = TempDir::new();
        let offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 1,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: format!("{}/setup.exe", server.base_url()),
            sha256: payload_sha.clone(),
            size: payload.len() as u64,
            staged_path: None,
        };

        let cancel = AtomicBool::new(false);
        let err = download_verified(&offer, dir.path(), &cancel, &mut |received, _| {
            if received > 0 {
                cancel.store(true, Ordering::Release);
            }
        })
        .unwrap_err();
        assert!(err.contains("cancelled"), "{err}");
        let (final_path, part_path) = staged_paths(dir.path(), &offer);
        assert!(!final_path.exists());
        assert!(!part_path.exists());

        // 2. Cancel during HTTP header negotiation also removes pre-existing `.part` file.
        let mut delayed_routes = BTreeMap::new();
        delayed_routes.insert(
            "/setup.exe".into(),
            RouteBehavior::DelayedStatic {
                delay: Duration::from_millis(120),
                body: payload,
            },
        );
        let delayed_server = MockHttpServer::start(delayed_routes);
        let dir2 = TempDir::new();
        let offer2 = VerifiedOffer {
            url: format!("{}/setup.exe", delayed_server.base_url()),
            ..offer
        };
        let (_, part2) = staged_paths(dir2.path(), &offer2);
        fs::write(&part2, b"partial-bytes").unwrap();
        let cancel2 = Arc::new(AtomicBool::new(false));
        let cancel_trigger = Arc::clone(&cancel2);
        let flipper = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            cancel_trigger.store(true, Ordering::Release);
        });
        let err2 = download_verified(&offer2, dir2.path(), &cancel2, &mut |_, _| {}).unwrap_err();
        flipper.join().unwrap();
        assert!(err2.contains("cancelled"), "{err2}");
        assert!(!part2.exists());
    }

    #[test]
    fn windows_setup_download_resumes_via_http_range_206_and_falls_back_on_200() {
        let payload: Vec<u8> = (0..16_384).map(|i| ((i * 7) % 256) as u8).collect();
        let payload_sha = nsh_updater::sha256(&payload);

        let mut routes_206 = BTreeMap::new();
        routes_206.insert(
            "/setup.exe".into(),
            RouteBehavior::RangeAware {
                body: payload.clone(),
                honors_range: true,
                drop_first_request_at: Some(6000),
                request_count: Arc::new(AtomicU64::new(0)),
            },
        );
        let server = MockHttpServer::start(routes_206);
        let dir = TempDir::new();
        let offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 1,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: format!("{}/setup.exe", server.base_url()),
            sha256: payload_sha,
            size: payload.len() as u64,
            staged_path: None,
        };
        let cancel = AtomicBool::new(false);
        assert!(download_verified(&offer, dir.path(), &cancel, &mut |_, _| {}).is_err());

        let mut progress_events = Vec::new();
        let staged = download_verified(&offer, dir.path(), &cancel, &mut |rx, total| {
            progress_events.push((rx, total));
        })
        .unwrap();
        assert_eq!(fs::read(&staged).unwrap(), payload);
        assert_eq!(
            server.seen_ranges(),
            vec![None, Some("bytes=6000-".to_owned())]
        );
        assert_eq!(progress_events.last().copied(), Some((16_384, 16_384)));

        let mut routes_200 = BTreeMap::new();
        routes_200.insert(
            "/setup.exe".into(),
            RouteBehavior::RangeAware {
                body: payload.clone(),
                honors_range: false,
                drop_first_request_at: Some(5000),
                request_count: Arc::new(AtomicU64::new(0)),
            },
        );
        let server2 = MockHttpServer::start(routes_200);
        let dir2 = TempDir::new();
        let offer2 = VerifiedOffer {
            url: format!("{}/setup.exe", server2.base_url()),
            ..offer
        };
        assert!(download_verified(&offer2, dir2.path(), &cancel, &mut |_, _| {}).is_err());
        let staged2 = download_verified(&offer2, dir2.path(), &cancel, &mut |_, _| {}).unwrap();
        assert_eq!(fs::read(&staged2).unwrap(), payload);
        assert_eq!(
            server2.seen_ranges(),
            vec![None, Some("bytes=5000-".to_owned())]
        );
    }

    #[test]
    fn windows_setup_url_and_redirect_security_rejects_https_to_http_downgrades_and_redacts() {
        // Any HTTPS -> HTTP redirect is rejected, including loopback.
        assert!(
            resolve_redirect_url(
                "https://updates.dangovr.dev/setup.exe",
                "http://127.0.0.1:8080/setup.exe",
                true,
            )
            .is_err()
        );
        assert!(
            resolve_redirect_url(
                "https://updates.dangovr.dev/setup.exe",
                "http://localhost/setup.exe",
                true,
            )
            .is_err()
        );
        assert!(validate_update_url("http://127.0.0.1:8080/setup.exe", false).is_err());
        assert!(validate_update_url("http://127.0.0.1:8080/setup.exe", true).is_ok());

        // Query-only relative redirects preserve the original file path.
        assert_eq!(
            resolve_redirect_url(
                "https://updates.dangovr.dev/dangofbt/announcements/latest.json",
                "?token=abc",
                false,
            )
            .unwrap(),
            "https://updates.dangovr.dev/dangofbt/announcements/latest.json?token=abc"
        );

        // Redaction strips userinfo, query strings, and fragments.
        assert_eq!(
            redact_url("https://alice:topsecret@updates.dangovr.dev/a/b?token=abc123#frag"),
            "https://<redacted>@updates.dangovr.dev/a/b"
        );
        let cred_err = validate_update_url(
            "https://alice:topsecret@updates.dangovr.dev/latest.json?sig=secret123",
            false,
        )
        .unwrap_err();
        assert!(!cred_err.contains("topsecret"), "{cred_err}");
        assert!(!cred_err.contains("secret123"), "{cred_err}");

        // Live loopback redirect to safe loopback target succeeds; non-loopback HTTP rejected.
        let payload = b"redirected-setup-installer-bytes";
        let payload_sha = nsh_updater::sha256(payload);
        let mut routes = BTreeMap::new();
        routes.insert(
            "/safe-redirect".into(),
            RouteBehavior::Static {
                status: 302,
                headers: vec![("Location".into(), "/final/setup.exe".into())],
                body: Vec::new(),
            },
        );
        routes.insert("/final/setup.exe".into(), static_ok(payload.to_vec()));
        routes.insert(
            "/unsafe-redirect".into(),
            RouteBehavior::Static {
                status: 302,
                headers: vec![(
                    "Location".into(),
                    "http://example.com/setup.exe?secret=1".into(),
                )],
                body: Vec::new(),
            },
        );
        let server = MockHttpServer::start(routes);
        let dir = TempDir::new();
        let cancel = AtomicBool::new(false);

        let safe_offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 1,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: format!("{}/safe-redirect", server.base_url()),
            sha256: payload_sha,
            size: payload.len() as u64,
            staged_path: None,
        };
        let staged = download_verified(&safe_offer, dir.path(), &cancel, &mut |_, _| {}).unwrap();
        assert_eq!(fs::read(&staged).unwrap(), payload);

        let dir2 = TempDir::new();
        let unsafe_offer = VerifiedOffer {
            url: format!("{}/unsafe-redirect", server.base_url()),
            ..safe_offer
        };
        let err =
            download_verified(&unsafe_offer, dir2.path(), &cancel, &mut |_, _| {}).unwrap_err();
        assert!(err.contains("https://"), "{err}");
        assert!(!err.contains("secret=1"), "{err}");
    }

    // --- State serialization, offerId validation, invalidation & handoff tests ---

    #[test]
    fn updater_state_serializes_ops_requires_offer_id_and_prevents_duplicate_handoff() {
        let mut state = UpdaterRuntimeState::default();
        let sample_offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 0,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: "https://updates.dangovr.dev/setup.exe".into(),
            sha256: "a".repeat(64),
            size: 100,
            staged_path: None,
        };

        // Concurrent checks are serialized.
        let gen1 = state.begin_check().unwrap();
        assert!(state.begin_check().is_err());
        let offer1 = state
            .finish_check(gen1, Ok(Some(sample_offer.clone())))
            .unwrap()
            .unwrap();
        assert_eq!(offer1.offer_id, 1);
        assert!(state.is_idle());

        // Stale or wrong offerId is rejected for download and handoff.
        assert!(state.begin_download(0, InstallRoute::Setup).is_err());
        assert!(state.begin_download(999, InstallRoute::Setup).is_err());
        assert!(
            state
                .begin_download(offer1.offer_id, InstallRoute::Standalone)
                .is_err()
        );
        assert!(
            state
                .reserve_handoff(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );

        // Active download blocks concurrent checks, downloads, and handoffs until worker finishes.
        let (dl_gen, _, cancel) = state
            .begin_download(offer1.offer_id, InstallRoute::Setup)
            .unwrap();
        assert!(state.begin_check().is_err());
        assert!(
            state
                .begin_download(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );
        assert!(
            state
                .reserve_handoff(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );
        state.cancel_download();
        assert!(cancel.load(Ordering::Acquire));
        // Still exclusive until worker calls `finish_download`.
        assert!(
            state
                .begin_download(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );
        state.finish_download(
            dl_gen,
            offer1.offer_id,
            &Ok(PathBuf::from("/tmp/setup.exe")),
        );
        assert!(state.is_idle());

        // Reserving handoff prevents duplicate handoffs, checks, and downloads.
        assert!(
            state
                .reserve_handoff(offer1.offer_id, InstallRoute::Standalone)
                .is_err()
        );
        let (handoff_gen, reserved) = state
            .reserve_handoff(offer1.offer_id, InstallRoute::Setup)
            .unwrap();
        assert_eq!(reserved.offer_id, offer1.offer_id);
        assert!(state.is_handoff_pending());
        assert!(
            state
                .reserve_handoff(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );
        assert!(state.begin_check().is_err());
        assert!(
            state
                .begin_download(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );

        // Channel invalidation during uncommitted handoff staging keeps exclusivity intact,
        // clears the superseded offer, and rejects commit_handoff right before spawn.
        state.invalidate_offer();
        assert!(state.is_handoff_pending());
        assert!(!state.has_active_offer());
        assert!(state.begin_check().is_err());
        assert!(state.commit_handoff(handoff_gen).is_err());
        state.rollback_handoff();
        assert!(state.is_idle());
        // Superseded offer cannot be reused after rollback.
        assert!(
            state
                .reserve_handoff(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );
        assert!(
            state
                .begin_download(offer1.offer_id, InstallRoute::Setup)
                .is_err()
        );

        // Committed handoff cannot be invalidated once helper spawn is committed.
        let gen_commit = state.begin_check().unwrap();
        let offer_commit = state
            .finish_check(gen_commit, Ok(Some(sample_offer.clone())))
            .unwrap()
            .unwrap();
        let (dl_commit_gen, _, _) = state
            .begin_download(offer_commit.offer_id, InstallRoute::Setup)
            .unwrap();
        state.finish_download(
            dl_commit_gen,
            offer_commit.offer_id,
            &Ok(PathBuf::from("/tmp/setup.exe")),
        );
        let (commit_gen, _) = state
            .reserve_handoff(offer_commit.offer_id, InstallRoute::Setup)
            .unwrap();
        state.commit_handoff(commit_gen).unwrap();
        state.invalidate_offer();
        assert!(state.is_handoff_pending());
        state.rollback_handoff();
        assert!(state.is_idle());

        // Channel switch / invalidation during in-flight check discards stale result.
        let gen2 = state.begin_check().unwrap();
        state.invalidate_offer();
        assert!(!state.has_active_offer());
        let gen3 = state.begin_check().unwrap();
        let stale_res = state.finish_check(gen2, Ok(Some(sample_offer.clone())));
        assert!(stale_res.is_err());
        assert!(!state.has_active_offer());
        assert!(!state.is_idle());

        // Failed check clears any previously cached offer.
        let offer3 = state
            .finish_check(gen3, Ok(Some(sample_offer)))
            .unwrap()
            .unwrap();
        assert!(state.has_active_offer());
        assert_eq!(offer3.offer_id, 3);
        let gen4 = state.begin_check().unwrap();
        assert!(
            state
                .finish_check(gen4, Err("network error".into()))
                .is_err()
        );
        assert!(!state.has_active_offer());
    }

    #[test]
    fn strict_staging_dir_handles_case_insensitivity_and_rejects_overlap() {
        assert!(is_same_or_inside_path(
            Path::new(r"c:\users\alice\DangoFBT\updates\staging"),
            Path::new(r"C:\Users\Alice\DangoFBT"),
            true,
        ));
        assert!(!is_same_or_inside_path(
            Path::new(r"C:\Users\Alice\DangoFBT-Staging"),
            Path::new(r"C:\Users\Alice\DangoFBT"),
            true,
        ));

        let dir = TempDir::new();
        let install_dir = dir.path().join("install");
        let nested_cfg = install_dir.join("portable-cfg");
        let external_tmp = dir.path().join("tmp");
        fs::create_dir_all(&nested_cfg).unwrap();
        fs::create_dir_all(&external_tmp).unwrap();

        // Config dir inside install dir falls back to external temp root.
        let chosen = resolve_strict_staging_dir_with_fallback(
            &nested_cfg,
            &install_dir,
            &external_tmp,
            false,
        )
        .unwrap();
        assert!(chosen.starts_with(fs::canonicalize(&external_tmp).unwrap()));

        // When BOTH config dir and fallback root are inside install dir, reject strictly.
        let nested_tmp = install_dir.join("tmp");
        fs::create_dir_all(&nested_tmp).unwrap();
        assert!(
            resolve_strict_staging_dir_with_fallback(&nested_cfg, &install_dir, &nested_tmp, false)
                .is_err()
        );

        // Broken symlinks fail canonicalization strictly for both preferred and fallback roots.
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;

            let broken_pref_cfg = dir.path().join("broken-pref-cfg");
            fs::create_dir_all(broken_pref_cfg.join("updates")).unwrap();
            symlink(
                dir.path().join("dangling-target"),
                broken_pref_cfg.join("updates").join("staging"),
            )
            .unwrap();
            assert!(
                resolve_strict_staging_dir_with_fallback(
                    &broken_pref_cfg,
                    &install_dir,
                    &external_tmp,
                    false,
                )
                .is_err()
            );

            let broken_fallback = dir.path().join("broken-fallback");
            fs::create_dir_all(broken_fallback.join("dangofbt-updates")).unwrap();
            symlink(
                dir.path().join("dangling-target-2"),
                broken_fallback.join("dangofbt-updates").join("staging"),
            )
            .unwrap();
            assert!(
                resolve_strict_staging_dir_with_fallback(
                    &nested_cfg,
                    &install_dir,
                    &broken_fallback,
                    false,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn prepare_handoff_enforces_ownership_blockers_vr_session_digest_and_out_of_dir_staging() {
        let dir = TempDir::new();
        let install_dir = dir.path().join("install");
        let config_dir = dir.path().join("config");
        fs::create_dir_all(&install_dir).unwrap();
        fs::create_dir_all(&config_dir).unwrap();

        let helper_name = if cfg!(target_os = "windows") {
            "dangofbt-updater-helper.exe"
        } else {
            "dangofbt-updater-helper"
        };
        fs::write(install_dir.join(helper_name), b"helper-binary").unwrap();

        let payload = b"verified-installer-payload";
        let sha = nsh_updater::sha256(payload);
        let staged_setup = config_dir.join("updates").join("staging").join("setup.exe");
        fs::create_dir_all(staged_setup.parent().unwrap()).unwrap();
        fs::write(&staged_setup, payload).unwrap();

        let windows_installed = OwnershipAssessment {
            distribution: DistributionKind::WindowsInstalled,
            managed_format: None,
            updater_configured: true,
            can_install_windows_setup: true,
            can_install_standalone: false,
            available_channels: vec!["stable".into()],
            channel_urls: BTreeMap::new(),
            extensions_origin: None,
            extra_user_entries: Vec::new(),
        };
        let offer = VerifiedOffer {
            route: InstallRoute::Setup,
            channel_switch: false,
            offer_id: 1,
            channel: "stable".into(),
            app_id: TEST_APP_ID.into(),
            version: "26.12.0".into(),
            notes: None,
            url: "https://updates.dangovr.dev/setup.exe".into(),
            sha256: sha,
            size: payload.len() as u64,
            staged_path: Some(staged_setup.clone()),
        };

        // Unconfigured windows-installed (e.g. stale nsh-updater.json) must refuse handoff.
        let unconfigured = OwnershipAssessment {
            updater_configured: false,
            can_install_windows_setup: false,
            ..windows_installed.clone()
        };
        assert!(
            prepare_windows_setup_handoff_with(
                &unconfigured,
                Some(&install_dir),
                &ActivityBlockers::default(),
                Some(&offer),
                &config_dir,
                999,
                |_, _, _| Ok(()),
            )
            .is_err()
        );

        // Active recording, calibration, and firmware flashing must refuse handoff.
        for blocker in [
            ActivityBlockers {
                bvh_recording: true,
                ..ActivityBlockers::default()
            },
            ActivityBlockers {
                motion_recording: true,
                ..ActivityBlockers::default()
            },
            ActivityBlockers {
                calibrating: true,
                ..ActivityBlockers::default()
            },
            ActivityBlockers {
                firmware_flashing: true,
                ..ActivityBlockers::default()
            },
        ] {
            let err = prepare_windows_setup_handoff_with(
                &windows_installed,
                Some(&install_dir),
                &blocker,
                Some(&offer),
                &config_dir,
                999,
                |_, _, _| Ok(()),
            )
            .unwrap_err();
            assert!(err.contains("cannot install update while"), "{err}");
        }

        // Running SteamVR does not block Windows Setup handoff because `/APPUPDATE=1` installs
        // drivers into a versioned folder and defers OpenVR driver registration until SteamVR closes.
        let mut spawned: Option<(PathBuf, PathBuf, PathBuf)> = None;
        let prepared = prepare_windows_setup_handoff_with(
            &windows_installed,
            Some(&install_dir),
            &ActivityBlockers {
                steamvr_running: true,
                connected_trackers: 6,
                ..ActivityBlockers::default()
            },
            Some(&offer),
            &config_dir,
            999,
            |helper, spec, cwd| {
                spawned = Some((helper.to_path_buf(), spec.to_path_buf(), cwd.to_path_buf()));
                Ok(())
            },
        )
        .unwrap();
        let canonical_setup = fs::canonicalize(&staged_setup).unwrap();
        let canonical_install = fs::canonicalize(&install_dir).unwrap();
        assert_eq!(prepared.staged_path, canonical_setup);
        assert_eq!(prepared.target_version, "26.12.0");

        let (copied_helper, spec_path, cwd) = spawned.expect("helper must be spawned");
        assert!(!copied_helper.starts_with(&canonical_install));
        assert!(!cwd.starts_with(&canonical_install));
        assert!(copied_helper.is_file());

        let spec: HandoffSpec = serde_json::from_slice(&fs::read(&spec_path).unwrap()).unwrap();
        assert_eq!(spec.parent_pid, 999);
        assert_eq!(spec.install_dir, canonical_install);
        assert_eq!(spec.target_version, "26.12.0");
        assert_eq!(spec.staged_setup_path, canonical_setup);
        assert_eq!(spec.expected_size, payload.len() as u64);
        assert_eq!(spec.log_path, failure_log_path(&config_dir));
    }

    #[test]
    fn switching_update_channel_preference_invalidates_cached_offer() {
        use dangofbt_state::ConfigStore;

        use crate::engine_bridge::EngineBridge;
        use crate::nsh_exports::DangoFbtEngineSession;
        use crate::nsh_exports::app_updater::UPDATER_STATE;
        use crate::runtime_singleton::StartupFailure;

        let dir = TempDir::new();
        let mut session = DangoFbtEngineSession::with_bridge(
            EngineBridge::detached(),
            Some(StartupFailure {
                stage: "test".into(),
                endpoint: String::new(),
                addr_in_use: false,
                message: "detached".into(),
            }),
            ConfigStore::new(dir.path()),
        );
        {
            let mut state = UPDATER_STATE.lock().unwrap();
            let gen_id = state.begin_check().unwrap();
            state
                .finish_check(
                    gen_id,
                    Ok(Some(VerifiedOffer {
                        route: InstallRoute::Setup,
                        channel_switch: false,
                        offer_id: 0,
                        channel: "beta".into(),
                        app_id: TEST_APP_ID.into(),
                        version: "27.1.0-beta.1".into(),
                        notes: None,
                        url: "https://updates.dangovr.dev/setup.exe".into(),
                        sha256: "b".repeat(64),
                        size: 64,
                        staged_path: None,
                    })),
                )
                .unwrap();
            assert!(state.has_active_offer());
        }

        session
            .set_preference("updateChannel".into(), json!("stable"))
            .unwrap();
        assert!(!UPDATER_STATE.lock().unwrap().has_active_offer());
    }

    #[test]
    fn set_preference_removes_pending_app_update_on_null_and_channel_change() {
        use dangofbt_native_core::ui_prefs::{PENDING_APP_UPDATE, UPDATE_CHANNEL};
        use dangofbt_state::ConfigStore;
        use serde_json::Map;

        use crate::engine_bridge::EngineBridge;
        use crate::nsh_exports::DangoFbtEngineSession;
        use crate::runtime_singleton::StartupFailure;

        let dir = TempDir::new();
        let config = ConfigStore::new(dir.path());
        let mut session = DangoFbtEngineSession::with_bridge(
            EngineBridge::detached(),
            Some(StartupFailure {
                stage: "test".into(),
                endpoint: String::new(),
                addr_in_use: false,
                message: "detached".into(),
            }),
            ConfigStore::new(dir.path()),
        );

        let stored = session
            .set_preference(
                PENDING_APP_UPDATE.into(),
                json!({ "version": " 26.12.0 ", "channel": "beta" }),
            )
            .unwrap();
        assert_eq!(
            stored[PENDING_APP_UPDATE],
            json!({ "version": "26.12.0", "channel": "beta" })
        );

        let cleared = session
            .set_preference(PENDING_APP_UPDATE.into(), JsonValue::Null)
            .unwrap();
        assert!(cleared.get(PENDING_APP_UPDATE).is_none());
        let on_disk: Map<String, JsonValue> =
            serde_json::from_str(&config.load_ui_preferences().unwrap().unwrap()).unwrap();
        assert!(!on_disk.contains_key(PENDING_APP_UPDATE));

        session
            .set_pending_app_update_impl(Some(("26.12.0", "beta")))
            .unwrap();
        assert_eq!(
            session.get_preferences()[PENDING_APP_UPDATE],
            json!({ "version": "26.12.0", "channel": "beta" })
        );

        let after_channel_change = session
            .set_preference(UPDATE_CHANNEL.into(), json!("stable"))
            .unwrap();
        assert_eq!(after_channel_change[UPDATE_CHANNEL], json!("stable"));
        assert!(after_channel_change.get(PENDING_APP_UPDATE).is_none());
        let on_disk: Map<String, JsonValue> =
            serde_json::from_str(&config.load_ui_preferences().unwrap().unwrap()).unwrap();
        assert!(!on_disk.contains_key(PENDING_APP_UPDATE));
    }

    #[test]
    fn announcements_endpoint_derivation_and_packaged_config_override() {
        use crate::nsh_exports::app_updater::discovery::{
            derive_announcements_url, derive_extensions_origin, resolve_announcements_endpoint_from,
        };
        use crate::nsh_exports::app_updater::ownership::resources_dir_for_exe_dir;

        assert_eq!(
            derive_announcements_url("https://updates.dangovr.dev/dangofbt/stable/latest.json")
                .as_deref(),
            Some("https://updates.dangovr.dev/dangofbt/announcements/latest.json")
        );
        assert_eq!(
            derive_extensions_origin("https://updates.dangovr.dev/dangofbt/stable/latest.json")
                .as_deref(),
            Some("https://updates.dangovr.dev/dangofbt/extensions")
        );
        assert_eq!(
            derive_extensions_origin("http://127.0.0.1:8080/beta/latest.json").as_deref(),
            Some("http://127.0.0.1:8080/extensions")
        );
        assert_eq!(
            derive_extensions_origin("http://insecure.example/dangofbt/stable/latest.json"),
            None
        );
        assert_eq!(
            derive_extensions_origin(
                "https://user:pass@updates.dangovr.dev/dangofbt/stable/latest.json"
            ),
            None
        );
        assert_eq!(
            derive_announcements_url(
                "https://updates.dangovr.dev/dangofbt/nightly/latest.json?x=1"
            )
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

        let dir = TempDir::new();
        let exe_dir = if cfg!(target_os = "macos") {
            dir.path().join("DangoFBT.app/Contents/MacOS")
        } else {
            dir.path().join("app")
        };
        fs::create_dir_all(&exe_dir).unwrap();

        let fallback = resolve_announcements_endpoint_from(
            Some(&exe_dir),
            TEST_APP_ID,
            "https://updates.dangovr.dev/dangofbt/stable/latest.json",
            TEST_PUBLIC_KEY,
        )
        .unwrap();
        assert_eq!(
            fallback,
            (
                "https://updates.dangovr.dev/dangofbt/announcements/latest.json".to_owned(),
                TEST_PUBLIC_KEY.to_owned()
            )
        );

        let assets_dir = resources_dir_for_exe_dir(TargetOs::current(), &exe_dir).join("assets");
        fs::create_dir_all(&assets_dir).unwrap();
        let packaged_pub = "O2onvM62pC1io6jQKm8Nc2UyFXcd4kOmOsBIoYtZ2ik=";
        fs::write(
            assets_dir.join("nsh-updater.json"),
            json!({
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
            TEST_PUBLIC_KEY,
        )
        .unwrap();
        assert_eq!(
            packaged,
            (
                "https://mirror.example.com/app/announcements/latest.json".to_owned(),
                packaged_pub.to_owned()
            )
        );

        // Missing publicKey in packaged nsh-updater.json disables announcements instead of falling back.
        fs::write(
            assets_dir.join("nsh-updater.json"),
            json!({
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
                TEST_PUBLIC_KEY,
            )
            .is_none()
        );
    }

    #[test]
    fn reset_settings_gui_removes_only_legacy_announcement_read_state() {
        use dangofbt_state::ConfigStore;

        use crate::engine_bridge::EngineBridge;
        use crate::nsh_exports::DangoFbtEngineSession;
        use crate::runtime_singleton::StartupFailure;

        let dir = TempDir::new();
        let state_file = dir.path().join("announcements-state.json");
        let cache_file = dir.path().join("announcements-cache.json");
        let cache_bytes = br#"{"schemaVersion":1,"items":[]}"#;
        fs::write(&state_file, br#"{"schemaVersion":1,"readIds":["a"]}"#).unwrap();
        fs::write(&cache_file, cache_bytes).unwrap();

        let mut session = DangoFbtEngineSession::with_bridge(
            EngineBridge::detached(),
            Some(StartupFailure {
                stage: "test".into(),
                endpoint: String::new(),
                addr_in_use: false,
                message: "detached".into(),
            }),
            ConfigStore::new(dir.path()),
        );
        session.reset_settings("gui".into()).unwrap();
        assert!(!state_file.exists());
        assert!(cache_file.exists());
        assert_eq!(fs::read(&cache_file).unwrap(), cache_bytes);
    }

    #[test]
    fn legacy_announcements_read_and_retire_helpers_preserve_bounds_and_selectivity() {
        use dangofbt_state::ConfigStore;

        use crate::engine_bridge::EngineBridge;
        use crate::nsh_exports::DangoFbtEngineSession;
        use crate::runtime_singleton::StartupFailure;

        let dir = TempDir::new();
        let session = DangoFbtEngineSession::with_bridge(
            EngineBridge::detached(),
            Some(StartupFailure {
                stage: "test".into(),
                endpoint: String::new(),
                addr_in_use: false,
                message: "detached".into(),
            }),
            ConfigStore::new(dir.path()),
        );

        // Absent files return null without error.
        assert_eq!(session.read_legacy_announcements(), JsonValue::Null);

        let state_file = dir.path().join("announcements-state.json");
        let cache_file = dir.path().join("announcements-cache.json");
        let state_raw = r#"{"schemaVersion":1,"readIds":["a","b"]}"#;
        let cache_raw = r#"{"schemaVersion":1,"fetchedAtMs":42,"feedJson":"{}","signature":"sig"}"#;
        fs::write(&state_file, state_raw).unwrap();
        fs::write(&cache_file, cache_raw).unwrap();

        let read = session.read_legacy_announcements();
        assert_eq!(read["stateJson"].as_str(), Some(state_raw));
        assert_eq!(read["cacheJson"].as_str(), Some(cache_raw));

        // Selective retirement deletes only the requested file.
        session.retire_legacy_announcements(true, false).unwrap();
        assert!(!state_file.exists());
        assert!(cache_file.exists());
        let after_state_retire = session.read_legacy_announcements();
        assert!(after_state_retire["stateJson"].is_null());
        assert_eq!(after_state_retire["cacheJson"].as_str(), Some(cache_raw));

        // Oversize / invalid UTF-8 files are safely rejected without failing the sibling read.
        fs::write(&state_file, vec![b'x'; 200 * 1024]).unwrap();
        fs::write(&cache_file, [0xff, 0xfe, 0xfd]).unwrap();
        let invalid = session.read_legacy_announcements();
        assert!(invalid.is_object());
        assert!(invalid["stateJson"].is_null());
        assert!(invalid["cacheJson"].is_null());

        // Retiring both removes both files and stays idempotent when already missing.
        session.retire_legacy_announcements(true, true).unwrap();
        assert!(!state_file.exists());
        assert!(!cache_file.exists());
        session.retire_legacy_announcements(true, true).unwrap();
        assert_eq!(session.read_legacy_announcements(), JsonValue::Null);
    }
}
