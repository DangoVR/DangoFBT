use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use dangofbt_domain::Bone;

use super::{
    ConfigStore, DevicesConfig, DongleConfig, SettingsProfile, TrackerConfig, UserProfile,
};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "dangofbt-state-{label}-{}-{ts}-{n}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn duplicate_and_rename_preserve_contents_and_clean_up_old_files() {
    let dir = TempDir::new("dup-rename");
    let store = ConfigStore::new(&dir.0);
    let initial = store.load().unwrap();

    let mut custom_settings = initial.settings().clone();
    custom_settings.set_continuous_calibration_enabled(false);
    custom_settings.set_vmc_vrm_json(Some("{\"vrm\":1}".to_owned()));
    custom_settings.set_vrc_warning_muted("shoulderTrackingOk", true);

    store
        .duplicate_settings_profile("dup-settings", &custom_settings)
        .unwrap();
    assert!(
        store
            .duplicate_settings_profile("dup-settings", &custom_settings)
            .is_err()
    );

    // Save twice to generate a .bak file, then rename inactive profile.
    let mut updated_dup = custom_settings.clone();
    updated_dup.set_vrchat_osc_enabled(true);
    store
        .save_settings_profile("dup-settings", &updated_dup)
        .unwrap();
    assert!(dir.0.join("settings/dup-settings.json.bak").exists());

    store
        .rename_settings_profile("dup-settings", "renamed-settings", None, None)
        .unwrap();
    assert!(!dir.0.join("settings/dup-settings.json").exists());
    assert!(!dir.0.join("settings/dup-settings.json.bak").exists());
    assert!(dir.0.join("settings/renamed-settings.json").exists());

    // Rename active user profile and verify global.json updates.
    let mut active_user = initial.user().clone();
    active_user
        .save_eye_height(1.61, dangofbt_domain::EyeHeightSource::Measured)
        .unwrap();
    active_user.set_standing_height(Some(1.75)).unwrap();
    active_user.game_offsets.enabled = true;
    active_user.game_offsets.arm_percent = 93;
    active_user.game_offsets.leg_percent = 109;
    active_user.game_offsets.chest_shift.0 = -0.03;
    active_user.game_offsets.shoulder_percent = 102;
    active_user.game_offsets.hip_percent = 84;
    active_user
        .game_avatars
        .insert("avtr_A".into(), Default::default());
    active_user.game_offsets.elbow_shift.0 = 0.015;
    active_user.game_offsets.knee_shift.0 = -0.04;
    active_user.game_offsets.proportions_enabled = false;
    active_user.game_offsets.points[1].forward.0 = -0.025;
    store.duplicate_user_profile("copy", &active_user).unwrap();
    store
        .rename_user_profile(
            "default",
            "main-user",
            Some(initial.global()),
            Some(&active_user),
        )
        .unwrap();
    assert!(!dir.0.join("user/default.json").exists());
    let reloaded = store.load().unwrap();
    assert_eq!(reloaded.global().selected_user_profile, "main-user");
    assert_eq!(reloaded.user().user_height, 1.61);
    assert_eq!(reloaded.user().standing_height, Some(1.75));
    assert_eq!(
        reloaded.user().eye_height_source,
        dangofbt_domain::EyeHeightSource::Measured
    );
    assert_eq!(reloaded.user(), &active_user);
    assert_eq!(store.load_user_profiles().unwrap()["copy"], active_user);

    // Switching to renamed inactive settings profile loads the preserved fields.
    let mut current = reloaded;
    store.create_user_profile("other").unwrap();
    store.switch_user_profile(&mut current, "other").unwrap();
    assert_eq!(current.user().standing_height, None);
    store.switch_user_profile(&mut current, "copy").unwrap();
    assert_eq!(current.user(), &active_user);
    store
        .switch_settings_profile(&mut current, "renamed-settings")
        .unwrap();
    assert!(!current.settings().continuous_calibration_enabled());
    assert!(current.settings().vrchat_osc_enabled());
    assert_eq!(current.settings().vmc_vrm_json(), Some("{\"vrm\":1}"));
    assert!(current.settings().vrc_warning_muted("shoulderTrackingOk"));
}

#[test]
fn merge_from_preserves_existing_fields_across_settings_user_and_devices() {
    let mut base_settings = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "mutedChecklistSteps": ["STEP_EXISTING"],
            "mutedVRCWarnings": ["WARN_EXISTING"],
            "boneRoutingConfig": {"automatic": false, "manualRoutes": {"LEFT_HAND": ["DRIVER"]}},
            "keybinds": [
                {"id": "YAW_RESET", "binding": "CTRL+F8", "delay": 0.5, "extra": "keep"},
                {"id": "FULL_RESET", "binding": "CTRL+ALT+SHIFT+Y", "delay": 0.0}
            ],
            "vmcConfig": {"enabled": false, "vrmJson": "{\"existing\":true}"},
            "unknownSection": {"keep": 42, "override": 1}
        }"#,
    )
    .unwrap();

    let imported_settings = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "mutedChecklistSteps": ["STEP_NEW", "STEP_EXISTING"],
            "mutedVRCWarnings": ["WARN_NEW"],
            "boneRoutingConfig": {"automatic": true, "manualRoutes": {"LEFT_HAND": ["VRC_OSC"], "RIGHT_HAND": ["DRIVER"]}},
            "keybinds": [{"id": "FULL_RESET", "binding": "F9", "delay": 1.25}],
            "vmcConfig": {"enabled": true, "vrmJson": null},
            "unknownSection": {"override": 99}
        }"#,
    )
    .unwrap();

    base_settings.merge_from(&imported_settings);
    assert!(base_settings.checklist_step_muted("STEP_EXISTING"));
    assert!(base_settings.checklist_step_muted("STEP_NEW"));
    assert!(base_settings.vrc_warning_muted("WARN_EXISTING"));
    assert!(base_settings.vrc_warning_muted("WARN_NEW"));
    assert_eq!(base_settings.vmc_vrm_json(), Some("{\"existing\":true}"));
    assert!(base_settings.vmc_enabled());
    let routes = base_settings.manual_routes();
    assert_eq!(
        routes.get(&Bone::LeftHand).copied(),
        Some(dangofbt_domain::ROUTE_DRIVER | dangofbt_domain::ROUTE_VRCHAT)
    );
    assert_eq!(
        routes.get(&Bone::RightHand).copied(),
        Some(dangofbt_domain::ROUTE_DRIVER)
    );
    let keybinds = base_settings.keybinds();
    let yaw = keybinds.iter().find(|k| k.id == "YAW_RESET").unwrap();
    assert_eq!(yaw.binding, "CTRL+F8");
    let full = keybinds.iter().find(|k| k.id == "FULL_RESET").unwrap();
    assert_eq!(full.binding, "F9");
    assert!((full.delay_secs - 1.25).abs() < 1e-6);
    let encoded = base_settings.to_json();
    assert!(encoded.contains("\"keep\":42"));
    assert!(encoded.contains("\"override\":99"));

    let mut base_user = UserProfile::default();
    base_user.proportions.insert("CUSTOM_PROP".to_owned(), 0.77);
    let imp_user = UserProfile {
        user_height: 1.85,
        proportions: BTreeMap::from([("HIP".to_owned(), 0.14)]),
        ..Default::default()
    };
    base_user.merge_from(&imp_user);
    assert!((base_user.user_height - 1.85).abs() < 1e-6);
    assert_eq!(base_user.proportions.get("CUSTOM_PROP"), Some(&0.77));
    assert_eq!(base_user.proportions.get("HIP"), Some(&0.14));

    let mut base_devices = DevicesConfig::default();
    base_devices.allow_udp_device("AA:BB:CC:DD:EE:01");
    base_devices.trackers.insert(
        "hid:112233445566".to_owned(),
        TrackerConfig {
            body_part: Some(Bone::Hip),
            custom_name: Some("My Hip".to_owned()),
            mounting_orientation: [0.0, 0.707, 0.0, 0.707],
            mounting_fixed: false,
            mounting_reset_orientation: Some([0.0, 0.0, 0.0, 1.0]),
            full_reset_attitude: None,
            heading_correction: None,
            joint_axes: Default::default(),
            mag_enabled: Some(true),
            bone_offsets: BTreeMap::from([(Bone::Hip, [0.01, 0.02, 0.03])]),
        },
    );
    base_devices.dongles.insert(
        "dongle-1".to_owned(),
        DongleConfig {
            custom_name: Some("Existing Dongle".to_owned()),
        },
    );

    let mut imp_devices = DevicesConfig::default();
    imp_devices.allow_udp_device("AA:BB:CC:DD:EE:02");
    imp_devices.trackers.insert(
        "hid:112233445566".to_owned(),
        TrackerConfig {
            body_part: Some(Bone::UpperChest),
            custom_name: None,
            mounting_orientation: [0.0, 0.0, 0.0, 1.0],
            mounting_fixed: false,
            mounting_reset_orientation: None,
            full_reset_attitude: None,
            heading_correction: None,
            joint_axes: Default::default(),
            mag_enabled: None,
            bone_offsets: BTreeMap::new(),
        },
    );
    imp_devices
        .dongles
        .insert("dongle-1".to_owned(), DongleConfig { custom_name: None });
    base_devices.merge_from(&imp_devices);
    assert_eq!(base_devices.allowed_udp_devices.len(), 2);
    let merged_t = base_devices.tracker_by_key("hid:112233445566").unwrap();
    assert_eq!(merged_t.body_part, Some(Bone::UpperChest));
    assert_eq!(merged_t.custom_name.as_deref(), Some("My Hip"));
    assert_eq!(
        merged_t.mounting_reset_orientation,
        Some([0.0, 0.0, 0.0, 1.0])
    );
    assert_eq!(
        merged_t.bone_offsets.get(&Bone::Hip),
        Some(&[0.01, 0.02, 0.03])
    );
    assert_eq!(
        base_devices.dongles["dongle-1"].custom_name.as_deref(),
        Some("Existing Dongle")
    );
}

#[test]
fn active_rename_rolls_back_new_profile_on_selector_failure_and_commits_past_cleanup_error() {
    let dir = TempDir::new("rename-commit");
    let store = ConfigStore::new(&dir.0);
    let initial = store.load().unwrap();

    // Fail save_selector by blocking global.json.bak with a directory.
    fs::create_dir(dir.0.join("global.json.bak")).unwrap();
    assert!(
        store
            .rename_settings_profile(
                "default",
                "rolled-back",
                Some(initial.global()),
                Some(initial.settings())
            )
            .is_err()
    );
    assert!(!dir.0.join("settings/rolled-back.json").exists());
    assert!(dir.0.join("settings/default.json").exists());
    fs::remove_dir(dir.0.join("global.json.bak")).unwrap();

    // Block old backup removal with a directory; once save_selector succeeds, rename commits.
    fs::create_dir(dir.0.join("settings/default.json.bak")).unwrap();
    store
        .rename_settings_profile(
            "default",
            "committed",
            Some(initial.global()),
            Some(initial.settings()),
        )
        .unwrap();
    assert!(dir.0.join("settings/committed.json").exists());
    assert_eq!(
        store.load().unwrap().global().selected_settings_profile,
        "committed"
    );
    fs::remove_dir(dir.0.join("settings/default.json.bak")).unwrap();
}

#[test]
fn load_profiles_recovers_inactive_backups_orphaned_backups_and_skips_corrupt() {
    let dir = TempDir::new("load-profiles");
    let store = ConfigStore::new(&dir.0);
    let mut settings_a = SettingsProfile::default();
    settings_a.set_continuous_calibration_enabled(false);
    store
        .save_settings_profile("damaged-primary", &settings_a)
        .unwrap();
    let valid_json = fs::read_to_string(dir.0.join("settings/damaged-primary.json")).unwrap();
    fs::write(dir.0.join("settings/damaged-primary.json"), "{broken").unwrap();
    fs::write(dir.0.join("settings/damaged-primary.json.bak"), &valid_json).unwrap();

    let mut user_orphan = UserProfile::default();
    user_orphan.set_user_height(1.82).unwrap();
    store.save_user_profile("orphan", &user_orphan).unwrap();
    let orphan_json = fs::read_to_string(dir.0.join("user/orphan.json")).unwrap();
    fs::remove_file(dir.0.join("user/orphan.json")).unwrap();
    fs::write(dir.0.join("user/orphan.json.bak"), &orphan_json).unwrap();

    fs::write(dir.0.join("settings/corrupt.json"), "{nope").unwrap();
    fs::write(dir.0.join("user/corrupt.json"), "{nope").unwrap();

    let loaded_settings = store.load_settings_profiles().unwrap();
    assert_eq!(
        loaded_settings.keys().collect::<Vec<_>>(),
        ["damaged-primary"]
    );
    assert!(!loaded_settings["damaged-primary"].continuous_calibration_enabled());
    assert!(dir.0.join("settings/damaged-primary.json").exists());

    let loaded_users = store.load_user_profiles().unwrap();
    assert_eq!(loaded_users.keys().collect::<Vec<_>>(), ["orphan"]);
    assert!((loaded_users["orphan"].user_height - 1.82).abs() < 1e-6);
    assert!(dir.0.join("user/orphan.json").exists());
}

#[test]
fn devices_config_canonicalizes_and_prefers_explicit_canonical_in_both_orders() {
    // Case 1: non-canonical ("hid:AA:BB:CC:DD:EE:01") sorts before canonical ("hid:AABBCCDDEE01")
    // because ':' (0x3A) < 'B' (0x42).
    let a_first = DevicesConfig::from_json(
        r#"{
            "version": 2,
            "trackers": {
                "hid:AA:BB:CC:DD:EE:01": {"customName": "alias"},
                "hid:AABBCCDDEE01": {"customName": "explicit"}
            }
        }"#,
    )
    .unwrap();
    assert_eq!(a_first.trackers.len(), 1);
    assert_eq!(
        a_first.trackers["hid:AABBCCDDEE01"].custom_name.as_deref(),
        Some("explicit")
    );

    // Case 2: canonical ("hid:AABBCCDDEE01") sorts before non-canonical ("hid:aa:bb:cc:dd:ee:01")
    // because 'A' (0x41) < 'a' (0x61).
    let canonical_first = DevicesConfig::from_json(
        r#"{
            "version": 2,
            "trackers": {
                "hid:AABBCCDDEE01": {"customName": "explicit"},
                "hid:aa:bb:cc:dd:ee:01": {"customName": "alias"}
            }
        }"#,
    )
    .unwrap();
    assert_eq!(canonical_first.trackers.len(), 1);
    assert_eq!(
        canonical_first.trackers["hid:AABBCCDDEE01"]
            .custom_name
            .as_deref(),
        Some("explicit")
    );

    // Case 3: non-canonical only is canonicalized; unparseable keys stay verbatim.
    let non_canonical_only = DevicesConfig::from_json(
        r#"{
            "version": 2,
            "trackers": {
                "hid:aa:bb:cc:dd:ee:02": {"customName": "colon-lower"},
                "vmc:tracker:abc": {"customName": "ephemeral-like"}
            }
        }"#,
    )
    .unwrap();
    assert_eq!(
        non_canonical_only.trackers["hid:AABBCCDDEE02"]
            .custom_name
            .as_deref(),
        Some("colon-lower")
    );
    assert_eq!(
        non_canonical_only.trackers["vmc:tracker:abc"]
            .custom_name
            .as_deref(),
        Some("ephemeral-like")
    );
}

#[test]
fn settings_profile_exposes_yaw_smooth_time_and_tracker_port() {
    let defaults = SettingsProfile::default();
    assert_eq!(defaults.yaw_reset_smooth_time(), 0.0);
    assert_eq!(defaults.tracker_port(), 6969);
    assert!(defaults.auto_lying_yaw_reset());

    let clamped = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "resetsConfig": {"yawResetSmoothTime": 2.5},
            "trackersConfig": {"trackerPort": 0}
        }"#,
    )
    .unwrap();
    assert_eq!(clamped.yaw_reset_smooth_time(), 1.0);
    assert_eq!(clamped.tracker_port(), 6969);
    assert!(clamped.auto_lying_yaw_reset());

    let valid = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "resetsConfig": {"yawResetSmoothTime": 0.35, "autoLyingYawReset": false},
            "trackersConfig": {"trackerPort": 7777}
        }"#,
    )
    .unwrap();
    assert!((valid.yaw_reset_smooth_time() - 0.35).abs() < 1e-6);
    assert_eq!(valid.tracker_port(), 7777);
    assert!(!valid.auto_lying_yaw_reset());
}
