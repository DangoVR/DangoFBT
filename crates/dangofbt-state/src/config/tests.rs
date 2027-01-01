use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use dangofbt_domain::{
    AnkleOffsetMode, BindingOffset, Bone, ChestOutputAnchor, FootOutputAnchor, GameAvatar,
    GameProportions, HipOutputAnchor, RecordingAliases, Revision,
};

use super::store::{GLOBAL_FILE, LEGACY_FILE};
use super::ui_fields::{UI_FIELDS, UiField};
use super::user::proportions_at;
use super::*;
use crate::codec::{self, Object, Value};
use crate::{ChecklistStep, PersistentSnapshot, TrackingChecklist};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("dangofbt-state-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                Err(error) => panic!("cannot create test directory {}: {error}", path.display()),
            }
        }
    }

    fn join(&self, path: &str) -> PathBuf {
        self.0.join(path)
    }

    fn write(&self, path: &str, body: impl AsRef<[u8]>) {
        fs::write(self.join(path), body).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.join(path)).unwrap()
    }

    fn store(&self) -> ConfigStore {
        ConfigStore::new(&self.0)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn mount_positions_round_trip_by_bone_and_reject_incomplete_or_distant_points() {
    let mut user = UserProfile::from_json(
        r#"{"version":2,"mountPositions":{"LEFT_LOWER_LEG":{"x":0.04,"y":-0.3,"z":0.02}}}"#,
    )
    .unwrap();
    assert_eq!(
        user.mount_positions[&Bone::LeftLowerLeg],
        [0.04, -0.3, 0.02]
    );
    user.mount_positions.insert(Bone::Hip, [0.0, 1.0, 0.0]);
    assert_eq!(
        UserProfile::from_json(&user.to_json().unwrap()).unwrap(),
        user
    );
    for invalid in [
        r#"{"LEFT_LOWER_LEG":{"x":0,"y":0}}"#,
        r#"{"NONE":{"x":0,"y":0,"z":0}}"#,
        r#"{"HIP":{"x":0.8,"y":0.8,"z":0}}"#,
    ] {
        assert!(UserProfile::from_json(&format!(r#"{{"mountPositions":{invalid}}}"#)).is_err());
    }
    user.mount_positions.insert(Bone::Hip, [f32::NAN, 0.0, 0.0]);
    assert!(user.to_json().is_err());
}

#[test]
fn game_offsets_round_trip_disabled_and_reject_invalid_values() {
    let mut user = UserProfile::from_json(
        r#"{"version":2,"gameOffsets":{"enabled":false,"points":{
            "RIGHT_UPPER_ARM":{"up":-0.15,"forward":0.15}
        }}}"#,
    )
    .unwrap();
    assert!(!user.game_offsets.enabled);
    assert!(user.game_avatars.is_empty());
    assert_eq!(user.game_offsets.proportions(), GameProportions::default());
    assert!(user.game_offsets.proportions_enabled);
    assert!(user.game_offsets.points_enabled);
    assert_eq!(user.game_offsets.elbow_shift.0, 0.0);
    assert_eq!(user.game_offsets.knee_shift.0, 0.0);
    let json = user.to_json().unwrap();
    for key in [
        "elbowShift",
        "kneeShift",
        "proportionsEnabled",
        "pointsEnabled",
        "footAnchor",
    ] {
        assert!(!json.contains(key));
    }
    assert_eq!(
        user.game_offsets.foot_anchor,
        dangofbt_domain::FootOutputAnchor::Ankle
    );
    let point = user.game_offsets.points[7];
    assert_eq!((point.up.0, point.forward.0), (-0.15, 0.15));
    user.game_offsets.elbow_shift.0 = 0.1;
    user.game_offsets.knee_shift.0 = -0.1;
    user.game_offsets.proportions_enabled = false;
    user.game_offsets.points_enabled = false;
    for anchor in [
        dangofbt_domain::FootOutputAnchor::Instep,
        dangofbt_domain::FootOutputAnchor::Ankle,
        dangofbt_domain::FootOutputAnchor::Classic,
    ] {
        user.game_offsets.foot_anchor = anchor;
        let encoded = user.to_json().unwrap();
        assert_eq!(
            encoded.contains("\"footAnchor\""),
            anchor != dangofbt_domain::FootOutputAnchor::Ankle
        );
        assert_eq!(UserProfile::from_json(&encoded).unwrap(), user);
    }
    // Non-default footAnchor alone persists even when gameOffsets is disabled and otherwise default.
    for anchor in [
        dangofbt_domain::FootOutputAnchor::Instep,
        dangofbt_domain::FootOutputAnchor::Classic,
    ] {
        let mut only_anchor = UserProfile::default();
        only_anchor.game_offsets.foot_anchor = anchor;
        let encoded = only_anchor.to_json().unwrap();
        assert!(encoded.contains(&format!("\"footAnchor\":\"{}\"", anchor.as_str())));
        assert_eq!(UserProfile::from_json(&encoded).unwrap(), only_anchor);
    }
    assert!(
        !UserProfile::default()
            .to_json()
            .unwrap()
            .contains("gameOffsets")
    );
    assert!(
        !UserProfile::default()
            .to_json()
            .unwrap()
            .contains("gameAvatarNames")
    );
    let mut named = UserProfile::default();
    named
        .game_avatar_names
        .insert("avtr_12345678-90ab-cdef".to_owned(), "Main Cat".to_owned());
    let encoded_names = named.to_json().unwrap();
    assert!(encoded_names.contains("\"gameAvatarNames\""));
    assert_eq!(UserProfile::from_json(&encoded_names).unwrap(), named);
    let mut merged = UserProfile::default();
    merged.merge_from(&named);
    assert_eq!(
        merged.game_avatar_names.get("avtr_12345678-90ab-cdef"),
        Some(&"Main Cat".to_owned())
    );
    let mut redacted = named.clone();
    redacted.redact_recording(&mut Default::default());
    assert!(redacted.game_avatar_names.is_empty());
    assert!(
        UserProfile::from_json(r#"{"version":2,"gameAvatarNames":{"avtr_ok":"bad\nname"}}"#)
            .is_err()
    );
    assert!(UserProfile::from_json(r#"{"version":2,"gameAvatarNames":{"bad id":"Cat"}}"#).is_err());
    for percent in [80, 100, 120] {
        user.game_offsets.arm_percent = percent;
        assert_eq!(
            UserProfile::from_json(&user.to_json().unwrap()).unwrap(),
            user
        );
    }
    user.game_offsets.points[7].forward.0 = 0.151;
    assert!(user.to_json().is_err());
    for invalid in [
        r#"{"enabled":1}"#,
        r#"{"footAnchor":"ball"}"#,
        r#"{"footAnchor":""}"#,
        r#"{"footAnchor":1}"#,
        r#"{"footAnchor":null}"#,
        r#"{"hipAnchor":"ankle"}"#,
        r#"{"hipAnchor":"custom"}"#,
        r#"{"hipAnchor":-1}"#,
        r#"{"hipAnchor":101}"#,
        r#"{"hipAnchor":1.5}"#,
        r#"{"chestAnchor":"waist"}"#,
        r#"{"chestAnchor":1}"#,
        r#"{"chestRotationPercent":-1}"#,
        r#"{"chestRotationPercent":101}"#,
        r#"{"chestRotationPercent":50.5}"#,
        r#"{"ankleMode":"foot"}"#,
        r#"{"ankleMode":null}"#,
        r#"{"armPercent":79}"#,
        r#"{"armPercent":121}"#,
        r#"{"armPercent":99.5}"#,
        r#"{"armPercent":356}"#,
        r#"{"legPercent":74}"#,
        r#"{"legPercent":126}"#,
        r#"{"legPercent":99.5}"#,
        r#"{"torsoPercent":74}"#,
        r#"{"torsoPercent":126}"#,
        r#"{"torsoPercent":99.5}"#,
        r#"{"shoulderPercent":79}"#,
        r#"{"shoulderPercent":121}"#,
        r#"{"hipPercent":79}"#,
        r#"{"hipPercent":121}"#,
        r#"{"chestShift":0.101}"#,
        r#"{"chestShift":-0.101}"#,
        r#"{"elbowShift":0.101}"#,
        r#"{"kneeShift":-0.101}"#,
        r#"{"ankleHeight":0.101}"#,
        r#"{"ankleHeight":-0.101}"#,
        r#"{"ankleShift":0.101}"#,
        r#"{"ankleShift":-0.101}"#,
        r#"{"elbowShift":"0.01"}"#,
        r#"{"kneeShift":null}"#,
        r#"{"ankleHeight":"0.01"}"#,
        r#"{"ankleShift":null}"#,
        r#"{"proportionsEnabled":1}"#,
        r#"{"pointsEnabled":null}"#,
        r#"{"points":{"HIP":{"up":0.151,"forward":0}}}"#,
        r#"{"points":{"HIP":{"up":0,"forward":-0.151}}}"#,
        r#"{"points":{"HIP":{"up":0}}}"#,
        r#"{"points":{"HEAD":{"up":0,"forward":0}}}"#,
    ] {
        assert!(UserProfile::from_json(&format!(r#"{{"gameOffsets":{invalid}}}"#)).is_err());
    }
}

#[test]
fn game_avatars_keep_explicit_neutral_overrides_and_merge_by_id() {
    let raw = r#"{
        "version":2,
        "gameOffsets":{"legPercent":75,"chestShift":-0.1,"shoulderPercent":120,"hipPercent":80},
        "gameAvatars":{"avtr_A":{
            "armPercent":80,"legPercent":125,"shoulderPercent":80,"hipPercent":120,
            "elbowShift":-0.1,"kneeShift":0.1,"chestShift":0.1
        }}
    }"#;
    let mut user = UserProfile::from_json(raw).unwrap();
    let general = user.game_offsets.proportions();
    assert_eq!(general.leg_percent, 75);
    assert_eq!(general.chest_shift.0, -0.1);
    assert_eq!(general.shoulder_percent, 120);
    assert_eq!(general.hip_percent, 80);
    let original = user.game_avatars["avtr_A"];
    assert_eq!(original.points, None);
    let avatar = original.proportions;
    assert_eq!(avatar.chest_anchor, ChestOutputAnchor::Center);
    assert_eq!(avatar.chest_rotation_percent, 50);
    assert_eq!(avatar.arm_percent, 80);
    assert_eq!(avatar.leg_percent, 125);
    assert_eq!(avatar.shoulder_percent, 80);
    assert_eq!(avatar.hip_percent, 120);
    assert_eq!(avatar.elbow_shift.0, -0.1);
    assert_eq!(avatar.knee_shift.0, 0.1);
    assert_eq!(avatar.chest_shift.0, 0.1);
    assert_eq!(avatar.torso_percent, 100);
    assert_eq!(avatar.ankle_height.0, 0.0);
    assert_eq!(avatar.ankle_shift.0, 0.0);
    assert_eq!(general.hip_anchor, HipOutputAnchor::Legs);
    assert_eq!(general.ankle_mode, AnkleOffsetMode::Skeleton);
    assert_eq!(avatar.hip_anchor, HipOutputAnchor::Legs);
    assert_eq!(avatar.ankle_mode, AnkleOffsetMode::Skeleton);
    let mut with_new = avatar;
    with_new.torso_percent = 84;
    with_new.ankle_height.0 = 0.045;
    with_new.ankle_shift.0 = -0.02;
    with_new.hip_anchor = HipOutputAnchor::Waist;
    with_new.ankle_mode = AnkleOffsetMode::Tracker;
    user.game_offsets.hip_anchor = HipOutputAnchor::Pelvis;
    user.game_offsets.ankle_mode = AnkleOffsetMode::Tracker;
    user.game_offsets.torso_percent = 88;
    user.game_offsets.ankle_height.0 = 0.03;
    user.game_offsets.ankle_shift.0 = 0.015;
    with_new.chest_anchor = ChestOutputAnchor::Center;
    with_new.chest_rotation_percent = 100;
    let independent = GameAvatar {
        proportions: with_new,
        points: Some(Default::default()),
    };
    user.game_avatars.insert("avtr_B".into(), independent);
    user.game_offsets.points[0].up.0 = 0.07;
    let mut imported = UserProfile::default();
    imported.game_avatars.insert(
        "avtr_A".into(),
        GameAvatar {
            points: Some(user.game_offsets.points),
            ..Default::default()
        },
    );
    user.merge_from(&imported);
    let encoded = user.to_json().unwrap();
    assert!(encoded.contains(r#""hipAnchor":"waist""#));
    assert!(encoded.contains(r#""hipAnchor":"pelvis""#));
    let restored = UserProfile::from_json(&encoded).unwrap();
    assert_eq!(
        restored.game_offsets.proportions(),
        user.game_offsets.proportions()
    );
    assert_eq!(
        restored.game_avatars["avtr_A"],
        imported.game_avatars["avtr_A"]
    );
    assert_eq!(restored.game_avatars["avtr_B"], independent);
    assert_eq!(restored.game_offsets.points[0].up.0, 0.07);
    imported
        .game_avatars
        .insert("avtr_A".into(), GameAvatar::default());
    user.merge_from(&imported);
    assert_eq!(user.game_avatars["avtr_A"], GameAvatar::default());

    for invalid in [
        raw.replace("avtr_A", "bad/id"),
        raw.replace("125", "126"),
        raw.replace("125", "99.5"),
        raw.replace("\"hipPercent\":120", "\"hipPercent\":121"),
        raw.replace("\"chestShift\":0.1", "\"chestShift\":-0.101"),
        raw.replace(
            "\"chestShift\":0.1",
            "\"chestShift\":0.1,\"torsoPercent\":74",
        ),
        raw.replace(
            "\"chestShift\":0.1",
            "\"chestShift\":0.1,\"ankleHeight\":0.101",
        ),
        raw.replace(
            "\"chestShift\":0.1",
            "\"chestShift\":0.1,\"ankleShift\":-0.101",
        ),
        raw.replace("\"armPercent\":80", r#""armPercent":80,"hipAnchor":"hip""#),
        raw.replace("\"armPercent\":80", r#""armPercent":80,"ankleMode":true"#),
        raw.replace("\"elbowShift\":-0.1,", ""),
        raw.replace("\"armPercent\":80", r#""armPercent":80,"points":null"#),
        raw.replace(
            "\"armPercent\":80",
            r#""armPercent":80,"points":{"HIP":{"up":0.151,"forward":0}}"#,
        ),
        raw.replace(
            "\"armPercent\":80",
            r#""armPercent":80,"chestRotationPercent":101"#,
        ),
        raw.replace("\"armPercent\":80", "\"armPercent\":80,\"enabled\":true"),
    ] {
        assert!(UserProfile::from_json(&invalid).is_err(), "{invalid}");
    }
    user.game_avatars
        .get_mut("avtr_A")
        .unwrap()
        .proportions
        .leg_percent = 74;
    assert!(user.to_json().is_err());
    user.game_avatars.clear();
    user.game_avatars.insert("bad/id".into(), original);
    assert!(user.to_json().is_err());
    assert!(bincode::encode_to_vec(&user, bincode::config::standard()).is_err());
}

#[test]
fn game_avatars_redact_ids_consistently_and_validate_recorded_keys() {
    let mut user = UserProfile::default();
    user.game_offsets.leg_percent = 95;
    user.game_offsets.torso_percent = 86;
    user.game_offsets.ankle_height.0 = 0.04;
    user.game_offsets.ankle_shift.0 = -0.02;
    user.game_offsets.hip_anchor = HipOutputAnchor::Custom(1);
    user.game_offsets.chest_anchor = ChestOutputAnchor::Lower;
    user.game_offsets.chest_rotation_percent = 37;
    user.game_offsets.ankle_mode = AnkleOffsetMode::Tracker;
    user.game_offsets.points[0].up.0 = 0.03;
    user.game_avatars
        .insert("avtr_secret".into(), GameAvatar::default());
    let mut independent = GameAvatar {
        proportions: user.game_offsets.proportions(),
        points: Some(user.game_offsets.points),
    };
    independent.proportions.hip_anchor = HipOutputAnchor::Custom(99);
    user.game_avatars.insert("avtr_other".into(), independent);
    user.game_avatars.insert(
        "avtr_zero".into(),
        GameAvatar {
            points: Some(Default::default()),
            ..Default::default()
        },
    );
    let encoded = user.to_json().unwrap();
    assert!(encoded.contains(r#""hipAnchor":99"#));
    assert!(!encoded.contains("custom"));
    assert_eq!(UserProfile::from_json(&encoded).unwrap(), user);
    let mut aliases = RecordingAliases::default();
    let id = aliases.avatar("avtr_secret");
    user.redact_recording(&mut aliases);
    assert_eq!(user.game_avatars[&id], GameAvatar::default());
    let other = aliases.avatar("avtr_other");
    assert_eq!(user.game_avatars[&other], independent);
    let config = bincode::config::standard();
    let bytes = bincode::encode_to_vec(&user, config).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("avtr_secret"));
    assert!(!String::from_utf8_lossy(&bytes).contains("avtr_other"));
    let (restored, used) = bincode::decode_from_slice::<UserProfile, _>(&bytes, config).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(restored, user);

    type Legacy = (i32, f32, BTreeMap<String, f32>, BTreeMap<Bone, GloveConfig>);
    let (mut legacy, _) = bincode::decode_from_slice::<Legacy, _>(&bytes, config).unwrap();
    // Legacy recordings without the new optional avatar keys decode cleanly with neutral defaults.
    let mut legacy_only = legacy.clone();
    for suffix in [
        "torsoPercent",
        "ankleHeight",
        "ankleShift",
        "hipAnchor",
        "ankleMode",
    ] {
        assert!(
            legacy_only
                .2
                .remove(&format!("gameAvatars.{id}.{suffix}"))
                .is_some()
        );
    }
    let legacy_bytes = bincode::encode_to_vec(&legacy_only, config).unwrap();
    let (decoded_legacy, _) =
        bincode::decode_from_slice::<UserProfile, _>(&legacy_bytes, config).unwrap();
    assert_eq!(decoded_legacy.game_avatars[&id], GameAvatar::default());
    let key = format!("gameAvatars.{id}.legPercent");
    assert_eq!(legacy.2.remove(&key), Some(100.0));
    let reject = |legacy: &Legacy| {
        let bytes = bincode::encode_to_vec(legacy, config).unwrap();
        assert!(bincode::decode_from_slice::<UserProfile, _>(&bytes, config).is_err());
    };
    reject(&legacy);
    for invalid in [74.0, 126.0, 99.5, f32::NAN] {
        legacy.2.insert(key.clone(), invalid);
        reject(&legacy);
    }
    legacy.2.insert(key, 100.0);
    let point_key = format!("gameAvatars.{other}.points.HIP.forward");
    let original = legacy.2.remove(&point_key).unwrap();
    reject(&legacy);
    legacy.2.insert(point_key.clone(), -0.151);
    reject(&legacy);
    legacy.2.insert(point_key, original);
    for (suffix, invalid) in [
        ("hipAnchor", 3.0),
        ("hipAnchor", 101.5),
        ("ankleMode", 0.5),
        ("chestAnchor", 3.0),
        ("chestRotationPercent", -1.0),
        ("chestRotationPercent", 101.0),
    ] {
        let key = format!("gameAvatars.{id}.{suffix}");
        legacy.2.insert(key.clone(), invalid);
        reject(&legacy);
        legacy.2.remove(&key);
    }
    let extra = format!("gameAvatars.{id}.extra");
    legacy.2.insert(extra.clone(), 1.0);
    reject(&legacy);
    legacy.2.remove(&extra);
    legacy.2 = legacy
        .2
        .into_iter()
        .map(|(key, value)| (key.replace(&id, "bad/id"), value))
        .collect();
    reject(&legacy);
}

#[test]
fn game_offsets_keep_the_v2_recording_profile_layout() {
    use dangofbt_domain::FootOutputAnchor;

    let mut user = UserProfile {
        eye_height_source: dangofbt_domain::EyeHeightSource::Unknown,
        ..UserProfile::default()
    };
    let config = bincode::config::standard();
    let legacy = (
        user.version(),
        user.user_height,
        &user.proportions,
        &user.glove,
    );
    // Legacy recordings without gameOffsets.footAnchor must decode as Classic for exact replay.
    let legacy_bytes = bincode::encode_to_vec(legacy, config).unwrap();
    let (restored, used) =
        bincode::decode_from_slice::<UserProfile, _>(&legacy_bytes, config).unwrap();
    assert_eq!(used, legacy_bytes.len());
    assert_eq!(restored.game_offsets.foot_anchor, FootOutputAnchor::Classic);

    // Classic with all other fields default matches the bare legacy v2 wire layout byte-for-byte.
    user.game_offsets.foot_anchor = FootOutputAnchor::Classic;
    assert_eq!(bincode::encode_to_vec(&user, config).unwrap(), legacy_bytes);
    assert_eq!(restored, user);

    // Default Instep and Ankle emit gameOffsets.footAnchor even with no other game offset edits.
    type Legacy = (i32, f32, BTreeMap<String, f32>, BTreeMap<Bone, GloveConfig>);
    for (anchor, expected_tag) in [
        (FootOutputAnchor::Instep, 1.0_f32),
        (FootOutputAnchor::Ankle, 2.0_f32),
    ] {
        user.game_offsets.foot_anchor = anchor;
        let bytes = bincode::encode_to_vec(&user, config).unwrap();
        let ((_, _, measurements, _), used) =
            bincode::decode_from_slice::<Legacy, _>(&bytes, config).unwrap();
        assert_eq!(used, bytes.len());
        assert_eq!(
            measurements.get("gameOffsets.footAnchor"),
            Some(&expected_tag)
        );
        assert!(!measurements.contains_key("gameOffsets.enabled"));
        let (decoded, used) = bincode::decode_from_slice::<UserProfile, _>(&bytes, config).unwrap();
        assert_eq!(used, bytes.len());
        assert_eq!(decoded, user);
    }

    user.game_offsets.foot_anchor = FootOutputAnchor::Instep;
    user.game_offsets.enabled = true;
    user.game_offsets.points[0].up.0 = 0.15;
    user.game_offsets.points[0].forward.0 = -0.15;
    let bytes = bincode::encode_to_vec(&user, config).unwrap();
    let ((_, _, mut measurements, _), used) =
        bincode::decode_from_slice::<Legacy, _>(&bytes, config).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(measurements.get("gameOffsets.footAnchor"), Some(&1.0));
    assert!(!measurements.contains_key("gameOffsets.armPercent"));
    assert!(!measurements.contains_key("gameOffsets.elbowShift"));
    assert!(!measurements.contains_key("gameOffsets.kneeShift"));
    assert!(!measurements.contains_key("gameOffsets.proportionsEnabled"));
    assert!(!measurements.contains_key("gameOffsets.pointsEnabled"));
    for (name, value) in &user.proportions {
        assert_eq!(measurements.get(name), Some(value));
    }
    let (restored, _) = bincode::decode_from_slice::<UserProfile, _>(&bytes, config).unwrap();
    assert_eq!(restored, user);
    assert_eq!(restored.game_offsets.arm_percent, 100);

    // Stripping gameOffsets.footAnchor from an enabled recording decodes as Classic.
    measurements.remove("gameOffsets.footAnchor");
    let stripped = bincode::encode_to_vec(
        (user.version(), user.user_height, &measurements, &user.glove),
        config,
    )
    .unwrap();
    let (legacy_enabled, _) =
        bincode::decode_from_slice::<UserProfile, _>(&stripped, config).unwrap();
    assert_eq!(
        legacy_enabled.game_offsets.foot_anchor,
        FootOutputAnchor::Classic
    );
    assert!(legacy_enabled.game_offsets.enabled);
    assert_eq!(
        legacy_enabled.game_offsets.hip_anchor,
        HipOutputAnchor::Legs
    );
    assert_eq!(
        legacy_enabled.game_offsets.ankle_mode,
        AnkleOffsetMode::Skeleton
    );

    user.game_offsets.foot_anchor = FootOutputAnchor::Ankle;
    user.game_offsets.hip_anchor = HipOutputAnchor::Pelvis;
    user.game_offsets.chest_anchor = ChestOutputAnchor::Center;
    user.game_offsets.chest_rotation_percent = 100;
    user.game_offsets.ankle_mode = AnkleOffsetMode::Tracker;
    user.game_offsets.arm_percent = 115;
    user.game_offsets.leg_percent = 110;
    user.game_offsets.chest_shift.0 = -0.1;
    user.game_offsets.shoulder_percent = 80;
    user.game_offsets.hip_percent = 120;
    user.game_offsets.elbow_shift.0 = -0.03;
    user.game_offsets.knee_shift.0 = 0.02;
    user.game_offsets.proportions_enabled = false;
    user.game_offsets.points_enabled = false;
    user.mount_positions.insert(Bone::Hip, [0.02, -0.08, 0.11]);
    user.mount_positions
        .insert(Bone::RightFoot, [0.0, -0.12, 0.04]);
    let bytes = bincode::encode_to_vec(&user, config).unwrap();
    let (restored, used) = bincode::decode_from_slice::<UserProfile, _>(&bytes, config).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(restored, user);

    let (mut legacy, used) = bincode::decode_from_slice::<Legacy, _>(&bytes, config).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(legacy.2["gameOffsets.footAnchor"], 2.0);
    assert_eq!(legacy.2["gameOffsets.armPercent"], 115.0);
    assert_eq!(legacy.2["gameOffsets.elbowShift"], -0.03);
    assert_eq!(legacy.2["gameOffsets.kneeShift"], 0.02);
    assert_eq!(legacy.2["gameOffsets.proportionsEnabled"], 0.0);
    assert_eq!(legacy.2["gameOffsets.pointsEnabled"], 0.0);
    assert_eq!(legacy.2["mountPositions.RIGHT_FOOT.y"], -0.12);
    let missing = legacy.2.remove("mountPositions.HIP.x").unwrap();
    let incomplete = bincode::encode_to_vec(&legacy, config).unwrap();
    assert!(bincode::decode_from_slice::<UserProfile, _>(&incomplete, config).is_err());
    legacy.2.insert("mountPositions.HIP.x".into(), missing);
    for (key, invalid) in [
        ("gameOffsets.footAnchor", -1.0),
        ("gameOffsets.footAnchor", 0.5),
        ("gameOffsets.footAnchor", 3.0),
        ("gameOffsets.footAnchor", f32::NAN),
        ("gameOffsets.hipAnchor", 1.5),
        ("gameOffsets.chestAnchor", 3.0),
        ("gameOffsets.chestRotationPercent", -1.0),
        ("gameOffsets.chestRotationPercent", 0.5),
        ("gameOffsets.chestRotationPercent", 101.0),
        ("gameOffsets.ankleMode", 2.0),
        ("gameOffsets.armPercent", 79.0),
        ("gameOffsets.armPercent", 121.0),
        ("gameOffsets.armPercent", 99.5),
        ("gameOffsets.armPercent", f32::NAN),
        ("gameOffsets.legPercent", 74.0),
        ("gameOffsets.legPercent", 126.0),
        ("gameOffsets.legPercent", 110.5),
        ("gameOffsets.shoulderPercent", 121.0),
        ("gameOffsets.hipPercent", 79.0),
        ("gameOffsets.chestShift", f32::NAN),
        ("gameOffsets.chestShift", -0.101),
        ("gameOffsets.elbowShift", f32::NAN),
        ("gameOffsets.elbowShift", -0.101),
        ("gameOffsets.kneeShift", 0.101),
        ("gameOffsets.HIP.up", -0.151),
        ("gameOffsets.HIP.forward", 0.151),
        ("gameOffsets.kneeShift", f32::INFINITY),
        ("gameOffsets.proportionsEnabled", 0.5),
        ("gameOffsets.pointsEnabled", 2.0),
    ] {
        let original = legacy.2.insert(key.into(), invalid).unwrap();
        let bytes = bincode::encode_to_vec(&legacy, config).unwrap();
        assert!(bincode::decode_from_slice::<UserProfile, _>(&bytes, config).is_err());
        legacy.2.insert(key.into(), original);
    }
    legacy.2.remove("gameOffsets.enabled");
    let bytes = bincode::encode_to_vec(&legacy, config).unwrap();
    assert!(bincode::decode_from_slice::<UserProfile, _>(&bytes, config).is_err());
}

#[test]
fn tracker_action_defaults_enable_only_yaw_after_one_second() {
    let actions = SettingsProfile::default().tracker_action_config();
    assert!(actions.yaw.enabled);
    assert_eq!(actions.yaw.delay_secs, 1.0);
    assert!(!actions.full.enabled);
    assert!(!actions.mounting.enabled);
}

#[test]
fn tracker_action_defaults_fill_only_missing_profile_fields() {
    let settings = SettingsProfile::from_json(
        r#"{"trackerActionConfig":{
            "yawResetAction":{"enabled":false,"delay":0.2},
            "fullResetAction":{"enabled":true},
            "mountingResetAction":{"enabled":true}
        }}"#,
    )
    .unwrap();
    let actions = settings.tracker_action_config();
    assert!(!actions.yaw.enabled);
    assert_eq!(actions.yaw.delay_secs, 0.2);
    assert!(actions.full.enabled);
    assert_eq!(actions.full.delay_secs, 1.4);
    assert!(actions.mounting.enabled);
    assert_eq!(actions.mounting.delay_secs, 1.0);
}

#[test]
fn recording_keeps_motion_fields_without_free_form_profile_data() {
    let mut settings = SettingsProfile::from_json(r#"{
        "secret": {"login": "secret"},
        "keybinds": [{"id":"YAW_RESET","binding":"secret","delay":1.25,"secret":3}],
        "mutedChecklistSteps": ["secret","TRACKER_ERROR"],
        "mutedVRCWarnings": ["secret"],
        "trackerActionConfig": {"yawResetAction":{"bodyPart":null,"method":"BUTTON"}},
        "resetsConfig": {"stepMountingAlgorithm":"QUICK", "armsMountingResetMode":"secret"},
        "skeletonConfig": {"toggles":{"mocapMode":true,"secret":true},"ratios":{"predictionStrength":0.7134567}},
        "vmcConfig": {"enabled":true,"mirrorTracking":true,"address":"secret","vrmJson":"secret"},
        "boneRoutingConfig": {"manualRoutes":{"LEFT_HAND":["DRIVER","secret"],"secret":["VMC"]}}
    }"#).unwrap();
    let actions = settings.tracker_action_config();
    let routes = settings.manual_routes();
    let prediction = settings.skeleton_ratio("predictionStrength");
    settings.redact_recording(&mut Default::default());
    let config = bincode::config::standard().with_limit::<65536>();
    let bytes = bincode::encode_to_vec(&settings, config).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("secret"));
    let (restored, _) = bincode::decode_from_slice::<SettingsProfile, _>(&bytes, config).unwrap();
    assert_eq!(restored.tracker_action_config(), actions);
    assert_eq!(restored.manual_routes(), routes);
    assert_eq!(
        restored.skeleton_ratio("predictionStrength").to_bits(),
        prediction.to_bits()
    );
    assert_eq!(restored.step_mounting_algorithm(), "QUICK");
    assert!(restored.skeleton_toggle("mocapMode"));
    assert!(restored.checklist_step_muted("TRACKER_ERROR"));
    assert!(restored.flag("vmcConfig", "mirrorTracking"));
    assert!(restored.vmc_vrm_json().is_none());
}

#[test]
fn recording_preserves_glove_and_device_links() {
    let mut user = UserProfile::from_json(
        r#"{
        "version":2, "proportions":{"NECK":0.124,"secret":0.6},
        "glove":{"LEFT_INDEX_INTERMEDIATE":{
            "wrist":"driver:secret","tracker":"udp:secret:1",
            "open":{"x":0,"y":0,"z":0,"w":1},"fist":{"x":1,"y":0,"z":0,"w":0}
        }}
    }"#,
    )
    .unwrap();
    let mut devices = DevicesConfig::default();
    devices.allowed_udp_devices.insert("secret".into());
    for id in ["driver:secret", "udp:secret:1"] {
        devices.trackers.insert(
            id.into(),
            TrackerConfig {
                custom_name: Some("secret".into()),
                heading_correction: Some([0.0, 1.0, 0.0, 0.0]),
                ..Default::default()
            },
        );
    }
    let mut aliases = dangofbt_domain::RecordingAliases::default();
    devices.redact_recording(&mut aliases);
    user.redact_recording(&mut aliases);
    let glove = user.glove.values().next().unwrap();
    for id in [&glove.wrist, &glove.tracker] {
        assert_eq!(
            devices.trackers[&id.to_string()].heading_correction,
            Some([0.0, 1.0, 0.0, 0.0])
        );
    }
    assert_eq!(user.skeleton_proportions().neck, 0.124);
    assert!(!user.to_json().unwrap().contains("secret"));
    assert!(!devices.to_json().unwrap().contains("secret"));
}

#[test]
fn recording_settings_decode_rejects_invalid_or_recursive_documents() {
    let config = bincode::config::standard().with_limit::<65536>();
    let nested = format!(r#"{{"unknown":{}0{}}}"#, "[".repeat(256), "]".repeat(256));
    for json in [nested.as_str(), r#"{"skeletonConfig":{"toggles":false}}"#] {
        let bytes = bincode::encode_to_vec(json, config).unwrap();
        assert!(bincode::decode_from_slice::<SettingsProfile, _>(&bytes, config).is_err());
    }
}

#[test]
fn recording_setting_keeps_choices_but_removes_unknown_or_rejected_payloads() {
    let mut json = Box::from(r#""quick""#);
    assert!(redact_recording_setting("stepMountingAlgorithm", &mut json));
    assert_eq!(&*json, r#""quick""#);
    for (key, value) in [
        ("vmcHost", r#""secret""#),
        ("floorClip", r#"{"secret":1}"#),
        ("secret", "true"),
    ] {
        let mut json = Box::from(value);
        assert_eq!(redact_recording_setting(key, &mut json), key != "secret");
        assert!(!json.contains("secret"));
        assert_eq!(
            SettingsProfile::default()
                .set_ui_value_json(key, &json)
                .is_ok(),
            key == "vmcHost"
        );
    }
}

#[test]
fn desktop_settings_round_trip_preserves_unedited_fields() {
    let mut profile = SettingsProfile::from_json(r#"{"extra":{"keep":1}}"#).unwrap();
    fn ui_fields(profile: &SettingsProfile) -> Object {
        profile
            .ui_values()
            .map(|(key, value)| {
                let value = match value {
                    UiSettingValue::Bool(b) => Value::Bool(b),
                    UiSettingValue::Decimal(n) => Value::Number(n.to_string()),
                    UiSettingValue::Integer(n) => n.into(),
                    UiSettingValue::Text(s) => s.into(),
                };
                (key.to_owned(), value)
            })
            .collect()
    }
    let baseline = ui_fields(&profile);
    assert_eq!(baseline.len(), UI_FIELDS.len());
    assert_eq!(baseline["vrcOscQuery"].as_bool(), Some(true));
    assert_eq!(baseline["vrcAvatarInfo"].as_bool(), Some(true));
    assert_eq!(baseline["driverTrackerOutput"].as_bool(), Some(true));
    assert!(!baseline.contains_key("vrcTrackerDestination"));
    assert_eq!(baseline["stepMountingAlgorithm"].as_str(), Some("enhanced"));
    for &(key, _, rule) in UI_FIELDS {
        let mut value = match rule {
            UiField::Flag | UiField::InvertedFlag => Value::Bool(!baseline[key].as_bool().unwrap()),
            UiField::Decimal(..) => codec::parse_json("0.42").unwrap(),
            UiField::Integer(_, max) => max.into(),
            UiField::Address => "example.org".into(),
            UiField::Choice(names) => (*names.last().unwrap()).into(),
        };
        if key == "mountingMethod" {
            value = "step".into();
        } else if key == "driverControllerTrackingFallbackInterpolationRange" {
            value = codec::parse_json("0.65").unwrap();
        }
        let json = codec::encode_json(&value);
        assert!(profile.set_ui_value_json(key, &json).unwrap(), "{key}");
        assert!(!profile.set_ui_value_json(key, &json).unwrap(), "{key}");
        let loaded = SettingsProfile::from_json(&profile.to_json()).unwrap();
        assert_eq!(ui_fields(&loaded)[key], value, "{key}");
    }
    assert_eq!(profile.mounting_method(), MountingMethod::Step);
    assert!(profile.set_ui_value_json("vrcPortIn", "9000.0").unwrap());
    assert_eq!(profile.field("vrcOscConfig", "portIn").as_i32(), Some(9000));
    assert!(
        profile
            .field("vrcOscConfig", "useManualNetwork")
            .as_bool()
            .unwrap()
    );
    assert_eq!(profile.field("extra", "keep").as_i32(), Some(1));
    let previous = profile.to_json();
    for (key, bad) in [
        ("vmcPortIn", "65536"),
        ("vrcAvatarInfo", "1"),
        ("driverTrackerOutput", r#""true""#),
        ("vrcTrackerDestination", r#""both""#),
        ("vrcTrackerDestination", "false"),
        ("floorClip", "42"),
        ("smoothingStrength", "-1"),
        ("mountingMethod", r#""back""#),
        ("tapTrackerThreshold", "1.5"),
        ("driverControllerTrackingFallbackPoseDeadzone", "0.62"),
        ("driverControllerTrackingFallbackInterpolationRange", "0.45"),
        ("extra", "null"),
    ] {
        assert!(profile.set_ui_value_json(key, bad).is_err());
    }
    assert_eq!(profile.to_json(), previous);

    // Atomic patch can move both deadzone and range together past the old range.
    let changed = profile
        .apply_driver_settings_patch(dangofbt_domain::DriverSettingsPatch {
            controller_tracking_fallback: Some(true),
            controller_tracking_fallback_pose_deadzone: Some(0.80),
            controller_tracking_fallback_interpolation_range: Some(1.20),
            ..Default::default()
        })
        .unwrap();
    assert!(changed);
    assert!((profile.driver_controller_tracking_fallback_pose_deadzone() - 0.80).abs() < 1e-6);
    assert!(
        (profile.driver_controller_tracking_fallback_interpolation_range() - 1.20).abs() < 1e-6
    );

    // Invalid cross-field patch is rejected atomically without mutating enabled/send_velocity.
    let err = profile.apply_driver_settings_patch(dangofbt_domain::DriverSettingsPatch {
        enabled: Some(false),
        controller_tracking_fallback_pose_deadzone: Some(1.0),
        controller_tracking_fallback_interpolation_range: Some(1.02),
        ..Default::default()
    });
    assert!(err.is_err());
    assert!((profile.driver_controller_tracking_fallback_pose_deadzone() - 0.80).abs() < 1e-6);

    // Out-of-range persisted config is deterministically normalized on load.
    let loaded = SettingsProfile::from_json(
        r#"{"version":2,"driverConfig":{"enabled":true,"sendVelocity":false,"controllerTrackingFallback":true,"controllerTrackingFallbackPoseDeadzone":1.5,"controllerTrackingFallbackInterpolation":true,"controllerTrackingFallbackInterpolationRange":0.4}}"#,
    )
    .unwrap();
    assert!((loaded.driver_controller_tracking_fallback_pose_deadzone() - 1.5).abs() < 1e-6);
    assert!((loaded.driver_controller_tracking_fallback_interpolation_range() - 1.55).abs() < 1e-6);
}

#[test]
fn keybind_edits_validate_before_updating_the_selected_object() {
    let mut settings = SettingsProfile::from_json(
        r#"{"keybinds":[{"id":"YAW_RESET","binding":"CTRL+Y","extra":123},{"id":"FULL_RESET","binding":"F","delay":1.25}]}"#,
    )
    .unwrap();
    let original = settings.to_json();
    let binds = settings.keybinds();
    assert_eq!(binds[0].delay_secs, 0.0);
    assert_eq!(binds[1].delay_secs, 1.25);
    assert!(!settings.set_keybind("YAW_RESET", "CTRL+Y", 0.0).unwrap());
    assert!(settings.set_keybind("ABSENT", "X", 1.0).is_err());
    for delay in [-0.1, 60.01, f32::NAN, f32::INFINITY] {
        assert!(settings.set_keybind("YAW_RESET", "X", delay).is_err());
    }
    assert_eq!(settings.to_json(), original);
    assert!(settings.set_keybind("YAW_RESET", "", 60.0).unwrap());
    assert!(!settings.set_keybind("YAW_RESET", "", 60.0).unwrap());
    let loaded = SettingsProfile::from_json(&settings.to_json()).unwrap();
    assert_eq!(
        loaded.keybinds(),
        [
            KeybindConfig {
                id: "YAW_RESET".into(),
                binding: String::new(),
                delay_secs: 60.0,
            },
            binds[1].clone(),
        ]
    );
    let row = loaded.fields["keybinds"].as_array().unwrap()[0]
        .as_object()
        .unwrap();
    assert_eq!(row["extra"].as_i32(), Some(123));
    assert_eq!(row["delay"].as_f32(), Some(60.0));
}

#[test]
fn vrm_text_and_muted_warnings_preserve_upstream_settings_format() {
    let mut settings = SettingsProfile::from_json(
        r#"{"mutedVRCWarnings":["old","old","future"],"mutedChecklistSteps":["old"]}"#,
    )
    .unwrap();
    let avatar = r#"{"name":"avatar \"雪\""}"#;
    assert_eq!(settings.vmc_vrm_json(), None);
    assert!(!settings.set_vmc_vrm_json(None));
    assert!(settings.set_vmc_vrm_json(Some(avatar.into())));
    assert!(!settings.set_vmc_vrm_json(Some(avatar.into())));
    assert!(settings.vrc_warning_muted("old"));
    assert!(!settings.set_vrc_warning_muted("old", true));
    assert!(settings.set_vrc_warning_muted("old", false));
    assert!(!settings.set_vrc_warning_muted("old", false));
    assert!(settings.set_vrc_warning_muted("new", true));
    let mut loaded = SettingsProfile::from_json(&settings.to_json()).unwrap();
    assert_eq!(loaded.vmc_vrm_json(), Some(avatar));
    assert_eq!(loaded.muted_vrc_warnings(), ["future", "new"]);
    assert!(loaded.checklist_step_muted("old"));
    assert!(loaded.set_vmc_vrm_json(None));
    assert_eq!(loaded.field("vmcConfig", "vrmJson"), &Value::Null);
}

#[test]
fn new_user_stature_does_not_rescale_saved_or_legacy_eye_heights() {
    let user = UserProfile::default();
    assert!((user.user_height - 1.5444).abs() < 1e-6);
    assert!((user.skeleton_proportions().eye_height().0 - 1.5444).abs() < 1e-6);
    for (json, height) in [
        (r#"{"version":2,"userHeight":1.65}"#, 1.65),
        (r#"{"userHeight":1.6}"#, 1.6),
        (r#"{"version":1}"#, 1.6),
    ] {
        let saved = UserProfile::from_json(json).unwrap();
        assert_eq!(saved.user_height, height);
        assert_eq!(saved.standing_height, None);
        assert_eq!(
            saved.eye_height_source,
            dangofbt_domain::EyeHeightSource::Unknown
        );
        assert!((saved.skeleton_proportions().eye_height().0 - height).abs() < 1e-6);
    }
}

#[test]
fn heights_round_trip_and_scale_proportionally_without_losing_custom_ratios() {
    use dangofbt_domain::EyeHeightSource;
    let mut user = UserProfile::default();
    user.set_proportions(&[("UPPER_LEG", 0.477)], false)
        .unwrap();
    let bones = user.skeleton_proportions();
    let custom_upper_ratio = bones.upper_leg / bones.eye_height().0;

    // Measured eye height protects proportions when standing height is edited afterwards.
    let mut measured = user.clone();
    measured.proportions.remove("HAND");
    measured
        .save_eye_height(1.61, EyeHeightSource::Measured)
        .unwrap();
    measured.set_standing_height(Some(1.75)).unwrap();
    assert_eq!(measured.skeleton_proportions(), bones);
    assert_eq!(measured.user_height, 1.61);
    assert_eq!(measured.eye_height_source, EyeHeightSource::Measured);
    assert_eq!(measured.standing_height, Some(1.75));
    assert_eq!(
        UserProfile::from_json(&measured.to_json().unwrap()).unwrap(),
        measured
    );
    let cfg = bincode::config::standard();
    let bytes = bincode::encode_to_vec(&measured, cfg).unwrap();
    let (decoded, used) = bincode::decode_from_slice::<UserProfile, _>(&bytes, cfg).unwrap();
    assert_eq!(used, bytes.len());
    assert_eq!(decoded, measured);
    let mut merged = UserProfile::default();
    merged.merge_from(&measured);
    assert_eq!(merged, measured);

    // Explicit scale from standing height switches to Estimated and scales proportionally
    // rather than wiping custom bone ratios.
    measured.scale_from_standing_height(1.75).unwrap();
    assert!((measured.user_height - 1.638).abs() < 1e-6);
    assert_eq!(measured.eye_height_source, EyeHeightSource::Estimated);
    let scaled = measured.skeleton_proportions();
    assert!((scaled.eye_height().0 - 1.638).abs() < 1e-5);
    assert!((scaled.upper_leg / scaled.eye_height().0 - custom_upper_ratio).abs() < 1e-4);

    // Estimated standing height edits follow on every edit, then save_eye_height_and_scale
    // scales proportionally to the measured eye height.
    let mut estimated = user;
    estimated.set_standing_height(Some(1.75)).unwrap();
    assert!((estimated.user_height - 1.638).abs() < 1e-6);
    assert_eq!(estimated.eye_height_source, EyeHeightSource::Estimated);
    assert!((estimated.skeleton_proportions().eye_height().0 - 1.638).abs() < 1e-5);
    estimated.set_standing_height(Some(1.82)).unwrap();
    let eye_182 = 1.82 * dangofbt_domain::SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
    assert!((estimated.user_height - eye_182).abs() < 1e-6);
    assert!((estimated.skeleton_proportions().eye_height().0 - eye_182).abs() < 1e-5);
    estimated
        .save_eye_height_and_scale(1.61, EyeHeightSource::Measured)
        .unwrap();
    let after_measure = estimated.skeleton_proportions();
    assert_eq!(estimated.user_height, 1.61);
    assert_eq!(estimated.eye_height_source, EyeHeightSource::Measured);
    assert!((after_measure.eye_height().0 - 1.61).abs() < 1e-5);
    assert!(
        (after_measure.upper_leg / after_measure.eye_height().0 - custom_upper_ratio).abs() < 1e-4
    );
}

#[test]
fn estimated_standing_height_keeps_default_shape_non_custom() {
    let mut user = UserProfile::default();
    assert!(user.is_default_proportions());
    for standing in [1.75_f32, 1.85, 1.60] {
        assert!(user.set_standing_height(Some(standing)).unwrap());
        let expected_eye =
            standing * dangofbt_domain::SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
        assert!((user.user_height - expected_eye).abs() < 1e-6);
        assert!((user.skeleton_proportions().eye_height().0 - expected_eye).abs() < 1e-5);
        assert!(user.is_default_proportions());
    }
}

#[test]
fn macro_proportions_conserve_eye_height_and_respect_bounds() {
    let mut user = UserProfile::default();
    let before = user.skeleton_proportions();
    let before_eye = before.eye_height().0;
    let before_macro = user.macro_proportions();
    let before_torso = before.upper_chest
        + before.lower_chest
        + before.upper_waist
        + before.lower_waist
        + before.hip;
    let chest_share = before.upper_chest / before_torso;

    // Shift hip height up by 4 cm: eye height, neck, foot_distance, torso shares, and knee ratio hold.
    let target_hip = before_macro.hip_height_metres + 0.04;
    assert!(user.set_macro_proportions(Some(target_hip), None).unwrap());
    let after_hip = user.skeleton_proportions();
    let after_hip_macro = user.macro_proportions();
    assert!((after_hip.eye_height().0 - before_eye).abs() < 1e-5);
    assert_eq!(after_hip.neck, before.neck);
    assert_eq!(after_hip.foot_distance, before.foot_distance);
    assert!((after_hip_macro.hip_height_metres - target_hip).abs() < 1e-5);
    assert!((after_hip_macro.knee_ratio - before_macro.knee_ratio).abs() < 1e-4);
    let after_torso = after_hip.upper_chest
        + after_hip.lower_chest
        + after_hip.upper_waist
        + after_hip.lower_waist
        + after_hip.hip;
    assert!((after_hip.upper_chest / after_torso - chest_share).abs() < 1e-4);

    // Shift knee height down by 3 cm: eye height, total leg length, and all torso segments hold.
    let target_knee = after_hip_macro.knee_height_metres - 0.03;
    assert!(user.set_macro_proportions(None, Some(target_knee)).unwrap());
    let after_knee = user.skeleton_proportions();
    let after_knee_macro = user.macro_proportions();
    assert!((after_knee.eye_height().0 - before_eye).abs() < 1e-5);
    assert!((after_knee_macro.hip_height_metres - target_hip).abs() < 1e-5);
    assert!((after_knee_macro.knee_height_metres - target_knee).abs() < 1e-5);
    assert_eq!(after_knee.upper_chest, after_hip.upper_chest);
    assert_eq!(after_knee.hip, after_hip.hip);

    // Extreme finite inputs clamp safely; non-finite inputs return an error.
    assert!(user.set_macro_proportions(Some(f32::NAN), None).is_err());
    assert!(
        user.set_macro_proportions(None, Some(f32::INFINITY))
            .is_err()
    );
    assert!(user.set_macro_proportions(Some(9.0), Some(0.01)).unwrap());
    let clamped = user.skeleton_proportions();
    assert!((clamped.eye_height().0 - before_eye).abs() < 1e-5);
    assert!(clamped.upper_leg > 0.1 && clamped.lower_leg > 0.1);
}

#[test]
fn malformed_negative_proportions_are_rejected_and_macro_bounds_never_panic() {
    let bad_json =
        r#"{"version":2,"userHeight":1.6,"proportions":{"UPPER_LEG":0.4,"LOWER_LEG":-0.5}}"#;
    assert!(UserProfile::from_json(bad_json).is_err());

    // Even if a struct is manually corrupted with negative leg lengths, macro_proportions never panics.
    let mut manual = UserProfile::default();
    manual.proportions.insert("UPPER_LEG".into(), 0.4);
    manual.proportions.insert("LOWER_LEG".into(), -0.5);
    let m = manual.macro_proportions();
    assert!(m.hip_min_metres.is_finite() && m.knee_min_metres.is_finite());
}

#[test]
fn sparse_profile_scaling_matches_materialized_profile() {
    use dangofbt_domain::EyeHeightSource;
    let mut full = UserProfile::default();
    full.set_proportions(&[("UPPER_LEG", 0.46)], false).unwrap();
    let mut sparse_hand = full.clone();
    sparse_hand.proportions.remove("HAND");
    let mut sparse_leg = full.clone();
    sparse_leg.proportions.remove("LOWER_LEG");

    full.save_eye_height_and_scale(1.80, EyeHeightSource::Manual)
        .unwrap();
    sparse_hand
        .save_eye_height_and_scale(1.80, EyeHeightSource::Manual)
        .unwrap();
    sparse_leg
        .save_eye_height_and_scale(1.80, EyeHeightSource::Manual)
        .unwrap();
    assert_eq!(
        sparse_hand.skeleton_proportions(),
        full.skeleton_proportions()
    );
    assert_eq!(
        sparse_leg.skeleton_proportions(),
        full.skeleton_proportions()
    );
}

#[test]
fn macro_noop_preserves_custom_l3_proportions_outside_nominal_bounds() {
    let mut user = UserProfile::default();
    user.set_proportions(&[("UPPER_LEG", 0.60), ("LOWER_LEG", 0.20)], false)
        .unwrap();
    let before = user.clone();
    let macro_props = user.macro_proportions();
    assert!(
        !user
            .set_macro_proportions(None, Some(macro_props.knee_height_metres))
            .unwrap()
    );
    assert!(
        !user
            .set_macro_proportions(Some(macro_props.hip_height_metres), None)
            .unwrap()
    );
    assert_eq!(user, before);
}

#[test]
fn proportion_batches_are_atomic_and_reset_at_the_profiles_eye_height() {
    let mut user =
        UserProfile::from_json(r#"{"userHeight":1.94,"proportions":{"NECK":0.4,"future":0.82}}"#)
            .unwrap();
    let original = user.clone();
    for bad in [
        ("future", 0.5),
        ("FOOT_SHIFT", -0.51),
        ("FOOT_SHIFT", 0.51),
        ("HAND", -0.01),
        ("HIP", 2.51),
        ("NECK", f32::NAN),
        ("UPPER_ARM", f32::INFINITY),
    ] {
        assert!(user.set_proportions(&[("NECK", 0.3), bad], true).is_err());
        assert_eq!(user, original);
    }
    let edits = [("HAND", 0.0), ("HIP", 2.5), ("FOOT_SHIFT", -0.5)];
    assert!(user.set_proportions(&edits, false).unwrap());
    assert!(!user.set_proportions(&edits, false).unwrap());
    assert!(
        !user
            .set_proportions(&[("HIP", 1.0), ("HIP", 2.5)], false)
            .unwrap()
    );
    assert_eq!(user.proportions["future"], 0.82);
    assert_eq!(user.skeleton_proportions().foot_shift, -0.5);
    assert_eq!(
        UserProfile::from_json(&user.to_json().unwrap()).unwrap(),
        user
    );
    let defaults = proportions_at(1.94);
    assert!(user.set_proportions(&[("FOOT_SHIFT", 0.5)], true).unwrap());
    assert_eq!(user.proportions["NECK"], defaults["NECK"]);
    assert_eq!(user.proportions["FOOT_SHIFT"], 0.5);
    assert!(!user.proportions.contains_key("future"));
    assert!(user.set_proportions(&[], true).unwrap());
    assert_eq!(user.proportions, defaults);
    assert!(!user.set_proportions(&[], true).unwrap());
}

#[test]
fn v1_user_profile_migrates_legacy_lower_leg_once_and_round_trips_foot_distance() {
    let v1_with_lower_leg = r#"{
        "version": 1,
        "userHeight": 1.70,
        "proportions": {
            "LOWER_LEG": 0.49,
            "UPPER_LEG": 0.43
        }
    }"#;
    let migrated = UserProfile::from_json(v1_with_lower_leg).unwrap();
    assert_eq!(migrated.version(), UserProfile::VERSION);
    let expected_delta = 0.044 * 1.70;
    assert!((migrated.proportions["FOOT_DISTANCE"] - expected_delta).abs() < 1e-5);
    assert!((migrated.proportions["LOWER_LEG"] - (0.49 - expected_delta)).abs() < 1e-5);
    assert!(
        (migrated.proportions["LOWER_LEG"] + migrated.proportions["FOOT_DISTANCE"] - 0.49).abs()
            < 1e-6
    );
    let defaults = proportions_at(1.70);
    let expected_eye_height = defaults["NECK"]
        + defaults["UPPER_CHEST"]
        + defaults["LOWER_CHEST"]
        + defaults["UPPER_WAIST"]
        + defaults["LOWER_WAIST"]
        + defaults["HIP"]
        + 0.43
        + 0.49;
    assert!((migrated.skeleton_proportions().eye_height().0 - expected_eye_height).abs() < 1e-5);

    // Loading a migrated v2 profile again must be strictly idempotent.
    let v2_json = migrated.to_json().unwrap();
    let reloaded = UserProfile::from_json(&v2_json).unwrap();
    assert_eq!(reloaded, migrated);

    // Explicit FOOT_DISTANCE round-trips and overrides the default.
    let mut edited = reloaded;
    assert!(
        edited
            .set_proportions(&[("FOOT_DISTANCE", 0.085)], false)
            .unwrap()
    );
    let edited_reloaded = UserProfile::from_json(&edited.to_json().unwrap()).unwrap();
    assert!((edited_reloaded.skeleton_proportions().foot_distance - 0.085).abs() < 1e-6);
}

#[test]
fn profile_catalogue_is_sorted_and_protects_active_documents() {
    let dir = TestDir::new();
    let store = dir.store();
    assert_eq!(store.list_settings_profiles(), ["default"]);
    assert_eq!(store.list_user_profiles(), ["default"]);
    let mut current = store.load().unwrap();
    store.create_settings_profile("later").unwrap();
    store.create_settings_profile("alpha").unwrap();
    store.create_user_profile("alpha").unwrap();
    assert_eq!(
        store.list_settings_profiles(),
        ["alpha", "default", "later"]
    );
    assert_eq!(store.list_user_profiles(), ["alpha", "default"]);
    assert!(store.create_settings_profile("alpha").is_err());
    assert!(store.create_user_profile("../bad").is_err());
    assert!(store.delete_settings_profile("default").is_err());
    store.switch_user_profile(&mut current, "alpha").unwrap();
    assert!(store.delete_user_profile("alpha").is_err());
    let mut changed = SettingsProfile::default();
    changed.set_continuous_calibration_enabled(false);
    store.save_settings_profile("alpha", &changed).unwrap();
    assert!(dir.join("settings/alpha.json.bak").exists());
    store.delete_settings_profile("alpha").unwrap();
    store.delete_user_profile("default").unwrap();
    assert!(!dir.join("settings/alpha.json.bak").exists());
    assert_eq!(store.list_settings_profiles(), ["default", "later"]);
    assert_eq!(store.list_user_profiles(), ["alpha"]);
    assert!(store.delete_settings_profile("missing").is_err());
}

#[test]
fn all_four_versioned_documents_round_trip() {
    let dir = TestDir::new();
    let store = dir.store();
    let mut global = GlobalConfig::from_json(r#"{"selectedSettingsProfile":"Rig 2","selectedUserProfile":"Tall","version":1,"errorReporting":{"userId":"id-123","consent":"DENIED"}}"#).unwrap();
    global.error_reporting.consent_version = 1;
    let mut settings = SettingsProfile::from_json(
        r#"{
        "version":2,"skeletonConfig":{"ratios":{"spineCurvature":0.6}},
        "resetsConfig":{"mountingMethod":"STEP"},"vrcOscConfig":{"portOut":9003},
        "boneRoutingConfig":{"automatic":false,"manualRoutes":{"LEFT_HAND":["DRIVER"]}},
        "keybinds":[{"id":"YAW_RESET","binding":"CTRL+Y"}],
        "serverFutureSetting":{"foo":[null,"雪"]}
    }"#,
    )
    .unwrap();
    TrackingChecklist::mute_persistently(
        &mut settings,
        ChecklistStep::ContinuousCalibrationConfigured,
    );
    let user = UserProfile::from_json(
        r#"{
        "version":1,"userHeight":1.93,"proportions":{"HIP":0.1},
        "stayAlignedPoses":{"FLAT":{"enabled":true,"recorded":true,"footAngleInDeg":-7.5}}
    }"#,
    )
    .unwrap();
    assert_eq!(user.proportions["HIP"], 0.1);
    assert_eq!(user.proportions["NECK"], proportions_at(1.93)["NECK"]);
    assert_eq!(
        user.proportions["LOWER_LEG"],
        proportions_at(1.93)["LOWER_LEG"]
    );
    assert_eq!(
        user.proportions["FOOT_DISTANCE"],
        proportions_at(1.93)["FOOT_DISTANCE"]
    );
    let devices = DevicesConfig::from_json(r#"{
        "version":2,"allowedUdpDevices":["AA:BB:CC:DD:EE:01"],
        "trackers":{"hid:01AA10BB02CC":{"bodyPart":"LEFT_INDEX_INTERMEDIATE","customName":"finger \"left\" 雪",
            "mountingOrientation":{"w":0.7,"x":0.7,"y":0,"z":0},
            "mountingResetOrientation":{"w":1,"x":0,"y":0,"z":0},
            "magEnabled":false,"boneOffsets":{"LEFT_INDEX_INTERMEDIATE":{"x":0.1,"y":-0.2,"z":0}}}},
        "dongles":{"serial-123":{"customName":"Main receiver"}}
    }"#).unwrap();
    let snapshot = PersistentSnapshot::from_profiles(
        Revision(8),
        global.clone(),
        settings.clone(),
        user.clone(),
        devices.clone(),
    );
    store.save(&snapshot).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.global(), &global);
    assert_eq!(loaded.settings(), &settings);
    assert_eq!(loaded.user(), &user);
    assert_eq!(loaded.devices(), &devices);
    assert_eq!(
        [
            loaded.global().version(),
            loaded.settings().version(),
            loaded.user().version(),
            loaded.devices().version()
        ],
        [1, 3, 3, 2]
    );
    assert!(loaded.settings().to_json().contains("serverFutureSetting"));
    for file in [
        "global.json",
        "settings/Rig 2.json",
        "user/Tall.json",
        "devices.json",
    ] {
        assert!(codec::parse_json(&dir.read(file)).is_ok(), "{file}");
        assert!(
            !dir.join(&format!("{file}.bak")).exists(),
            "unchanged document {file} was rewritten"
        );
    }
}

#[test]
fn v1_device_keys_are_preserved_under_their_transport_prefixes() {
    let config = DevicesConfig::from_json(
        r#"{
        "version":1, "trackers": {
            "AA:BB:CC:DD:EE:01:0": {"bodyPart":"HIP"}, "192.168.1.20:1": {"bodyPart":"LEFT_FOOT"},
            "A1B2C3D4E5F6": {}, "0000A1B2C3D4E5F6": {}, "LHR-1A2B3C4D": {},
            "vmc:tracker:abc": {}, "vrcosc:vrsystem:head": {}
        }
    }"#,
    )
    .unwrap();
    assert_eq!(config.version(), 2);
    assert_eq!(
        config
            .trackers
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [
            "driver:LHR-1A2B3C4D",
            "hid:0000A1B2C3D4E5F6",
            "hid:A1B2C3D4E5F6",
            "udp:192.168.1.20:1",
            "udp:AA:BB:CC:DD:EE:01:0",
            "vmc:tracker:abc",
            "vrcosc:vrsystem:head",
        ]
    );
    assert_eq!(
        config.trackers["udp:AA:BB:CC:DD:EE:01:0"].body_part,
        Some(Bone::Hip)
    );
    assert_eq!(
        DevicesConfig::from_json(&config.to_json().unwrap()).unwrap(),
        config
    );
}

#[test]
fn backups_recover_corrupt_json_wrong_schema_and_missing_documents() {
    let dir = TestDir::new();
    let store = dir.store();
    let original = store.load().unwrap();
    let mut updated = original.clone();
    let profiles = updated.profiles_mut();
    profiles.global.error_reporting.consent = "DENIED".into();
    profiles.settings.set_mounting_method(MountingMethod::Pose);
    profiles.user.set_user_height(1.8).unwrap();
    profiles.devices.allow_udp_device("aa:bb:cc:dd:ee:01");
    store.save(&updated).unwrap();
    let documents = [
        "global.json",
        "settings/default.json",
        "user/default.json",
        "devices.json",
    ];
    dir.write(documents[0], b"{ truncated");
    dir.write(
        documents[1],
        br#"{"resetsConfig":{"mountingMethod":false}}"#,
    );
    fs::remove_file(dir.join(documents[2])).unwrap();
    dir.write(documents[3], [0xff, 0xfe]);
    let recovered = store.load().unwrap();
    assert_eq!(recovered.global(), original.global());
    assert_eq!(recovered.settings(), original.settings());
    assert_eq!(recovered.user(), original.user());
    assert_eq!(recovered.devices(), original.devices());
    for document in documents {
        assert_eq!(dir.read(document), dir.read(&format!("{document}.bak")));
    }
    dir.write("global.json", "{");
    dir.write("global.json.bak", "[1, 2");
    assert!(store.load().is_err());
    assert_eq!(dir.read("global.json"), "{");
    assert_eq!(dir.read("global.json.bak"), "[1, 2");
}

#[test]
fn a_failed_selector_commit_flushes_old_settings_but_does_not_activate_target() {
    let dir = TestDir::new();
    let store = dir.store();
    let mut current = store.load().unwrap();
    current
        .profiles_mut()
        .settings
        .set_mounting_method(MountingMethod::Manual);
    let mut target = SettingsProfile::default();
    target.set_mounting_method(MountingMethod::Step);
    store.save_settings_profile("Alternate", &target).unwrap();
    fs::create_dir(dir.join("global.json.bak")).unwrap();
    assert!(
        store
            .switch_settings_profile(&mut current, "Alternate")
            .is_err()
    );
    assert_eq!(current.global().selected_settings_profile, "default");
    assert_eq!(current.settings().mounting_method(), MountingMethod::Manual);
    let on_disk = store.load().unwrap();
    assert_eq!(on_disk.global().selected_settings_profile, "default");
    assert_eq!(on_disk.settings().mounting_method(), MountingMethod::Manual);
    for entry in fs::read_dir(&dir.0).unwrap() {
        assert!(
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".tmp-")
        );
    }
    fs::remove_dir(dir.join("global.json.bak")).unwrap();
    store
        .switch_settings_profile(&mut current, "Alternate")
        .unwrap();
    assert_eq!(current.settings(), &target);
    let loaded = store.load().unwrap();
    assert_eq!(loaded.global().selected_settings_profile, "Alternate");
    assert_eq!(loaded.settings(), &target);
    assert!(
        store
            .switch_settings_profile(&mut current, "Missing")
            .is_err()
    );
    assert_eq!(
        store.load().unwrap().global().selected_settings_profile,
        "Alternate"
    );
}

#[test]
fn user_and_settings_selectors_switch_independently() {
    let dir = TestDir::new();
    let store = dir.store();
    let mut current = store.load().unwrap();
    current.profiles_mut().user.set_user_height(1.7).unwrap();
    let mut target = UserProfile::default();
    target.set_user_height(1.85).unwrap();
    store.save_user_profile("Tall", &target).unwrap();
    store.switch_user_profile(&mut current, "Tall").unwrap();
    assert_eq!(current.user(), &target);
    let loaded = store.load().unwrap();
    assert_eq!(loaded.global().selected_settings_profile, "default");
    assert_eq!(loaded.global().selected_user_profile, "Tall");
    assert_eq!(loaded.user(), &target);
    store.switch_user_profile(&mut current, "default").unwrap();
    assert_eq!(current.user().user_height, 1.7);
    assert!(store.save_user_profile("../outside", &target).is_err());
}

#[cfg(unix)]
#[test]
fn atomic_replace_preserves_open_reader_and_previous_contents() {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::io::Read;

    let dir = TestDir::new();
    let store = dir.store();
    let mut current = store.load().unwrap();
    let prior_text = dir.read("settings/default.json");
    let mut reader = fs::File::open(dir.join("settings/default.json")).unwrap();
    current
        .profiles_mut()
        .settings
        .set_mounting_method(MountingMethod::Pose);
    store.save(&current).unwrap();
    let mut seen_by_reader = String::new();
    reader.read_to_string(&mut seen_by_reader).unwrap();
    assert_eq!(seen_by_reader, prior_text);
    assert_eq!(dir.read("settings/default.json.bak"), prior_text);
    let main = dir.read("settings/default.json");
    assert_ne!(main, prior_text);
    assert_eq!(
        &SettingsProfile::from_json(&main).unwrap(),
        current.settings()
    );
    let names: BTreeSet<_> = fs::read_dir(dir.join("settings"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        names,
        BTreeSet::from([
            OsString::from("default.json"),
            OsString::from("default.json.bak")
        ])
    );
}

const LEGACY_CONFIG: &str = r#"---
server:
  trackerPort: 9999
  useMagnetometerOnAllTrackers: true
hidConfig:
  trackersOverHID: true
skeleton:
  hmdHeight: 1.72
  floorHeight: 0.02
  offsets:
    chestLength: 0.45
  toggles:
    floorClip: false
    selfLocalization: true
    enforceConstraints: false
  values:
    kneeTrackerAnkleAveraging: 0.6
resetsConfig:
  mode: TPOSE_DOWN
  yawResetSmoothTime: 0.5
  resetMountingFeet: true
  saveMountingReset: true
  resetHmdPitch: true
  lastMountingMethod: AUTOMATIC
tapDetection:
  yawResetEnabled: false
  yawResetDelay: 0.4
  yawResetTracker: CHEST
  yawResetTaps: 4
  mountingResetTracker: WAIST
  fullResetTracker: LEFT_UPPER_LEG
  numberTrackersOverThreshold: 2
vmc:
  enabled: true
  portIn: 39541
  portOut: 39538
  address: "192.168.1.20"
  anchorHip: false
  mirrorTracking: true
  vrmJson: '{"nodes":[],"extensions":{"VRMC_vrm":{"specVersion":"1"},"other":{}},"materials":[1]}'
vrcOSC:
  enabled: true
stayAlignedConfig:
  enabled: true
  standingRelaxedPose:
    enabled: true
    upperLegAngleInDeg: 4.5
    lowerLegAngleInDeg: -2.0
    footAngleInDeg: 10.0
  sittingRelaxedPose:
    enabled: false
trackers:
  udp://AA:BB:CC:DD:EE:01/0:
    customName: 'Chest #1'
    designation: body:chest
    mountingOrientation:
      x: 0.0
      "y": 1.0
      z: -0.0
      w: -4.371139E-8
    mountingResetOrientation: {x: 0.0, y: 0.3, z: 0.0, w: 0.95}
  udp://AA:BB:CC:DD:EE:01/1:
    designation: body:waist
  '123456ABCDEF/0':
    designation: body:left_foot
  HMD:
    designation: body:head
knownDevices:
- "AA:BB:CC:DD:EE:01"
- 'aa:bb:cc:dd:ee:02'
modelVersion: "14"
"#;

#[test]
fn vrchat_bridge_separates_avatar_info_from_tracking_in_existing_profiles() {
    let mut profile = SettingsProfile::from_json(
        r#"{"version":2,"vrcOscConfig":{"enabled":true,"useManualNetwork":true},"driverConfig":{"enabled":false}}"#,
    )
    .unwrap();
    assert!(profile.driver_tracker_output());
    assert!(profile.vrchat_avatar_info());
    for (info, tracking) in [(true, true), (false, true), (false, false), (true, false)] {
        profile
            .set_ui_value_json("vrcAvatarInfo", if info { "true" } else { "false" })
            .unwrap();
        profile.set_vrchat_osc_enabled(tracking);
        let snapshot = PersistentSnapshot::from_profiles(
            Revision(1),
            GlobalConfig::default(),
            profile.clone(),
            UserProfile::default(),
            DevicesConfig::default(),
        );
        assert_eq!(
            snapshot.osc_bridges()[0].map(|bridge| bridge.mode),
            (info || tracking).then_some(OscBridgeMode::VrChat {
                oscquery: false,
                avatar_info: info,
                tracking,
            })
        );
    }
}

#[test]
fn legacy_v14_imports_rewrite_fields_once_and_does_not_change_yaml() {
    let dir = TestDir::new();
    dir.write(LEGACY_FILE, LEGACY_CONFIG);
    let store = dir.store();
    let imported = store.load().unwrap();
    let settings = imported.settings();
    assert!(settings.continuous_calibration_enabled());
    assert!(settings.reset_mounting_feet());
    assert!(settings.save_mounting_reset());
    assert!(!settings.vrchat_osc_enabled());
    assert_eq!(settings.mounting_method(), MountingMethod::Unknown);
    assert_eq!(
        settings
            .field("resetsConfig", "armsMountingResetMode")
            .as_str(),
        Some("SIDE")
    );
    assert_eq!(
        settings.field("resetsConfig", "resetHmdAttitude").as_bool(),
        Some(true)
    );
    assert_eq!(
        settings.field("trackersConfig", "trackerPort").as_i32(),
        Some(6969)
    );
    assert_eq!(
        settings
            .field("trackersConfig", "globalMagEnabled")
            .as_bool(),
        Some(true)
    );
    assert_eq!(
        settings.field("hidConfig", "trackersOverHid").as_bool(),
        Some(true)
    );
    assert_eq!(
        settings
            .field("skeletonConfig", "toggles")
            .as_object()
            .unwrap()["mocapMode"],
        Value::Bool(true)
    );
    assert_eq!(
        settings
            .field("skeletonConfig", "ratios")
            .as_object()
            .unwrap()["interpolateUpperLegsTwistWithLowerLegs"]
            .as_f32(),
        Some(0.6)
    );
    assert_eq!(
        settings
            .field("trackerActionConfig", "yawResetAction")
            .as_object()
            .unwrap()["bodyPart"]
            .as_str(),
        Some("UPPER_CHEST")
    );
    assert_eq!(
        settings
            .field("trackerActionConfig", "mountingResetAction")
            .as_object()
            .unwrap()["bodyPart"]
            .as_str(),
        Some("LOWER_WAIST")
    );
    assert_eq!(
        settings.field("vmcConfig", "vrmJson").as_str(),
        Some(r#"{"extensions":{"VRMC_vrm":{"specVersion":"1"}},"nodes":[]}"#)
    );
    let user = imported.user();
    let devices = imported.devices();
    assert!((user.user_height - 1.70).abs() < 1e-6);
    assert_eq!(user.proportions, proportions_at(user.user_height));
    assert_eq!(devices.trackers.len(), 3);
    let chest = &devices.trackers["udp:AA:BB:CC:DD:EE:01:0"];
    assert_eq!(chest.body_part, Some(Bone::UpperChest));
    assert_eq!(chest.custom_name.as_deref(), Some("Chest #1"));
    assert_eq!(chest.mounting_orientation, [0.0, 1.0, -0.0, -4.371_139e-8]);
    assert_eq!(chest.mounting_reset_orientation, None);
    assert_eq!(
        devices.trackers["udp:AA:BB:CC:DD:EE:01:1"].body_part,
        Some(Bone::LowerWaist)
    );
    assert_eq!(
        devices.trackers["hid:123456ABCDEF"].body_part,
        Some(Bone::LeftFoot)
    );
    assert!(devices.allowed_udp_devices.contains("AA:BB:CC:DD:EE:02"));
    assert_eq!(dir.read(LEGACY_FILE), LEGACY_CONFIG);
    dir.write(
        LEGACY_FILE,
        "modelVersion: 16\nstayAlignedConfig:\n  enabled: false\n",
    );
    let second = store.load().unwrap();
    assert_eq!(second.settings(), settings);
    assert_eq!(second.user(), imported.user());
    assert_eq!(second.devices(), imported.devices());
}

#[test]
fn old_yaml_is_ignored_and_existing_split_files_take_precedence() {
    let dir = TestDir::new();
    dir.write(LEGACY_FILE, LEGACY_CONFIG.replace("\"14\"", "13"));
    let first = dir.store().load().unwrap();
    assert_eq!(first.settings(), &SettingsProfile::default());
    assert_eq!(first.devices(), &DevicesConfig::default());

    let partial = TestDir::new();
    let store = partial.store();
    let mut existing = SettingsProfile::default();
    existing.set_mounting_method(MountingMethod::Step);
    store.save_settings_profile("default", &existing).unwrap();
    partial.write(LEGACY_FILE, LEGACY_CONFIG.replace("\"14\"", "15"));
    let imported = store.load().unwrap();
    assert_eq!(imported.settings(), &existing);
    assert_eq!(imported.devices().trackers.len(), 3);
    assert!(partial.join(GLOBAL_FILE).exists());
}

#[test]
fn apply_autobone_proportions_preserves_non_target_measurements_and_unknown_keys() {
    let dir = TestDir::new();
    let store = dir.store();
    let snapshot = store.load().unwrap();
    let mut user = snapshot.user().clone();
    user.save_eye_height(1.61, dangofbt_domain::EyeHeightSource::Measured)
        .unwrap();
    user.set_standing_height(Some(1.75)).unwrap();
    user.proportions.insert("CUSTOM_KEY".to_owned(), 0.321);
    // Simulate a profile whose foot_length came from default height scaling rather than explicit map entry
    user.proportions.remove("FOOT_LENGTH");
    let before = user.skeleton_proportions();

    let patch = AutoBoneProportionPatch {
        neck: 0.11,
        upper_chest: 0.17,
        lower_chest: 0.16,
        upper_waist: 0.11,
        lower_waist: 0.0,
        hip: 0.05,
        hips_width: 0.24,
        upper_leg: 0.44,
        lower_leg: 0.52,
    };
    let expected_eye = 0.11 + 0.17 + 0.16 + 0.11 + 0.0 + 0.05 + 0.44 + 0.52;
    assert!(
        user.apply_autobone_proportions(patch, Some(expected_eye))
            .unwrap()
    );
    // Re-applying exact same patch + height must be a no-op (Ok(false))
    assert!(
        !user
            .apply_autobone_proportions(patch, Some(expected_eye))
            .unwrap()
    );

    // Invalid value leaves profile untouched and returns error
    let bad = AutoBoneProportionPatch {
        upper_leg: f32::NAN,
        ..patch
    };
    assert!(user.apply_autobone_proportions(bad, None).is_err());

    store.save_user_profile("default", &user).unwrap();
    let reloaded = store.load().unwrap();
    let reloaded_user = reloaded.user();
    assert!((reloaded_user.user_height - expected_eye).abs() < 1e-6);
    assert_eq!(reloaded_user.standing_height, None);
    assert_eq!(
        reloaded_user.eye_height_source,
        dangofbt_domain::EyeHeightSource::Estimated
    );
    assert_eq!(reloaded_user.proportions.get("CUSTOM_KEY"), Some(&0.321));
    assert_eq!(reloaded_user.proportions.get("LOWER_WAIST"), Some(&0.0));
    let resolved = reloaded_user.skeleton_proportions();
    assert_eq!(resolved.foot_length, before.foot_length);
    assert_eq!(resolved.foot_shift, before.foot_shift);
    assert_eq!(resolved.shoulders_distance, before.shoulders_distance);
    assert_eq!(resolved.shoulders_width, before.shoulders_width);
    assert_eq!(resolved.upper_arm, before.upper_arm);
    assert_eq!(resolved.lower_arm, before.lower_arm);
    assert_eq!(resolved.hand, before.hand);
}

#[test]
fn knee_alignment_and_mounting_foot_yaw_persist_and_validate_bounds() {
    let saved =
        SettingsProfile::from_json(r#"{"version":2,"resetsConfig":{"mountingFootYawDeg":15.0}}"#)
            .unwrap();
    assert_eq!(saved.mounting_foot_yaw_deg(), 15.0);
    let mut profile =
        SettingsProfile::from_json(r#"{"version":2,"resetsConfig":{"resetMountingFeet":true}}"#)
            .unwrap();
    assert_eq!(profile.knee_separation_deg(), 0.0);
    assert_eq!(profile.knee_valgus_standing_deg(), [0.0, 0.0]);
    assert_eq!(profile.knee_valgus_bent_deg(), [0.0, 0.0]);
    assert_eq!(profile.mounting_foot_yaw_deg(), 0.0);

    assert!(
        profile
            .set_ui_value_json("kneeValgusStandingLeftDeg", "-7.5")
            .unwrap()
    );
    assert!(
        profile
            .set_ui_value_json("kneeValgusBentRightDeg", "12.5")
            .unwrap()
    );
    assert!(
        profile
            .set_ui_value_json("kneeSeparationDeg", "3.5")
            .unwrap()
    );
    assert!(
        profile
            .set_ui_value_json("mountingFootYawDeg", "22.0")
            .unwrap()
    );
    let reloaded = SettingsProfile::from_json(&profile.to_json()).unwrap();
    assert_eq!(reloaded.knee_separation_deg(), 3.5);
    assert_eq!(reloaded.knee_valgus_standing_deg(), [-7.5, 0.0]);
    assert_eq!(reloaded.knee_valgus_bent_deg(), [0.0, 12.5]);
    assert_eq!(reloaded.mounting_foot_yaw_deg(), 22.0);

    for (key, bad) in [
        ("kneeSeparationDeg", "-10.5"),
        ("kneeSeparationDeg", "10.5"),
        ("kneeValgusStandingLeftDeg", "-21.0"),
        ("kneeValgusBentRightDeg", "21.0"),
        ("mountingFootYawDeg", "-1.0"),
        ("mountingFootYawDeg", "31.0"),
    ] {
        assert!(profile.set_ui_value_json(key, bad).is_err(), "{key}={bad}");
    }
}

#[test]
fn fixed_mounting_survives_reload_and_same_role_import_until_reassignment() {
    let hw: dangofbt_domain::HardwareTrackerId = "hid:01AA10BB02CC".parse().unwrap();
    let mut devices = DevicesConfig::default();
    devices.set_assignment(&hw, Some(Bone::Hip));
    devices.set_mounting(&hw, dangofbt_domain::Rotation::IDENTITY, true);
    let mut devices = DevicesConfig::from_json(&devices.to_json().unwrap()).unwrap();
    let mut imported = DevicesConfig::default();
    imported.set_assignment(&hw, Some(Bone::Hip));
    imported.set_mounting(
        &hw,
        dangofbt_domain::Rotation::from_euler_yxz(0.0, 0.8, 0.0),
        false,
    );
    devices.merge_from(&imported);
    let tracker = devices.tracker(&hw).unwrap();
    assert!(tracker.mounting_fixed);
    assert_eq!(tracker.mounting_orientation, [0.0, 0.0, 0.0, 1.0]);
    devices.set_assignment(&hw, Some(Bone::LeftUpperLeg));
    assert!(!devices.tracker(&hw).unwrap().mounting_fixed);
}

#[test]
fn joint_axes_persist_merge_and_clear_on_mounting_or_assignment_change() {
    let hw: dangofbt_domain::HardwareTrackerId = "hid:01AA10BB02CC".parse().unwrap();
    let mut devices = DevicesConfig::default();
    devices.set_assignment(&hw, Some(Bone::LeftLowerLeg));
    let entry = devices.trackers.get_mut(&hw.to_string()).unwrap();
    entry.mounting_reset_orientation = Some([0.0, 0.0, 0.0, 1.0]);
    entry.joint_axes = JointAxesConfig {
        proximal: Some([0.0, 1.0, 0.0]),
        distal: Some([0.95, 0.0, 0.31225]),
    };

    let json = devices.to_json().unwrap();
    assert!(json.contains("\"jointAxes\""));
    let reloaded = DevicesConfig::from_json(&json).unwrap();
    assert_eq!(reloaded, devices);

    // Merging an imported device without joint_axes preserves existing calibrated axes.
    let mut imported = DevicesConfig::default();
    imported.set_assignment(&hw, Some(Bone::LeftLowerLeg));
    let mut merged = reloaded.clone();
    merged.merge_from(&imported);
    assert_eq!(
        merged.tracker(&hw).unwrap().joint_axes,
        reloaded.tracker(&hw).unwrap().joint_axes
    );

    // Changing manual mounting or bone assignment clears joint_axes alongside mounting_reset_orientation.
    let mut cleared_mount = reloaded.clone();
    cleared_mount.set_mounting(&hw, dangofbt_domain::Rotation::IDENTITY, false);
    assert!(cleared_mount.tracker(&hw).unwrap().joint_axes.is_empty());
    assert!(!cleared_mount.to_json().unwrap().contains("\"jointAxes\""));

    let mut cleared_assign = reloaded;
    cleared_assign.set_assignment(&hw, Some(Bone::RightLowerLeg));
    assert!(cleared_assign.tracker(&hw).unwrap().joint_axes.is_empty());
}

#[test]
fn settings_migrates_legacy_stay_aligned_keys_and_aliases_ui_field() {
    let migrated = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "mutedChecklistSteps": ["STAY_ALIGNED_CONFIGURED", "CONTINUOUS_CALIBRATION_CONFIGURED", "FULL_RESET"],
            "stayAlignedConfig": {"enabled": true}
        }"#,
    )
    .unwrap();
    assert!(migrated.continuous_calibration_enabled());
    assert_eq!(
        migrated.muted_checklist_steps(),
        ["CONTINUOUS_CALIBRATION_CONFIGURED", "FULL_RESET"]
    );
    let serialized = migrated.to_json();
    assert!(serialized.contains("\"continuousCalibrationConfig\""));
    assert!(!serialized.contains("\"stayAlignedConfig\""));
    assert!(!serialized.contains("\"STAY_ALIGNED_CONFIGURED\""));

    let migrated_disabled = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "stayAlignedConfig": {"enabled": false}
        }"#,
    )
    .unwrap();
    assert!(!migrated_disabled.continuous_calibration_enabled());
    assert!(
        !migrated_disabled
            .to_json()
            .contains("\"stayAlignedConfig\"")
    );

    // Canonical key takes precedence when both keys are present.
    let canonical_wins = SettingsProfile::from_json(
        r#"{
            "version": 2,
            "stayAlignedConfig": {"enabled": true},
            "continuousCalibrationConfig": {"enabled": false}
        }"#,
    )
    .unwrap();
    assert!(!canonical_wins.continuous_calibration_enabled());
    assert!(!canonical_wins.to_json().contains("\"stayAlignedConfig\""));

    // Defaults enable continuous calibration and leave mutedChecklistSteps empty.
    // Legacy UI field key aliases to continuousCalibrationEnabled.
    let mut profile = SettingsProfile::default();
    assert!(profile.continuous_calibration_enabled());
    assert!(profile.muted_checklist_steps().is_empty());
    assert!(
        profile
            .set_ui_value_json("stayAlignedEnabled", "false")
            .unwrap()
    );
    assert!(!profile.continuous_calibration_enabled());
    assert!(
        profile
            .set_ui_value_json("continuousCalibrationEnabled", "true")
            .unwrap()
    );
    assert!(profile.continuous_calibration_enabled());
}

#[test]
fn spine_mode_vrc_warning_is_muted_by_default_and_migrated_once_from_v2() {
    let mut defaults = SettingsProfile::default();
    assert_eq!(defaults.version(), 3);
    assert!(defaults.vrc_warning_muted("spineModeOk"));
    assert_eq!(defaults.muted_vrc_warnings(), ["spineModeOk"]);

    let v2_empty = SettingsProfile::from_json(r#"{"version":2,"mutedVRCWarnings":[]}"#).unwrap();
    assert_eq!(v2_empty.version(), 3);
    assert_eq!(v2_empty.muted_vrc_warnings(), ["spineModeOk"]);

    let v2_other =
        SettingsProfile::from_json(r#"{"version":2,"mutedVRCWarnings":["userHeightOk"]}"#).unwrap();
    assert_eq!(
        v2_other.muted_vrc_warnings(),
        ["userHeightOk", "spineModeOk"]
    );

    let v2_already =
        SettingsProfile::from_json(r#"{"version":2,"mutedVRCWarnings":["spineModeOk"]}"#).unwrap();
    assert_eq!(v2_already.muted_vrc_warnings(), ["spineModeOk"]);

    // Explicitly unmuting spineModeOk persists on v3 and is not re-added on reload.
    assert!(defaults.set_vrc_warning_muted("spineModeOk", false));
    let reloaded = SettingsProfile::from_json(&defaults.to_json()).unwrap();
    assert_eq!(reloaded.version(), 3);
    assert!(!reloaded.vrc_warning_muted("spineModeOk"));
    assert!(reloaded.muted_vrc_warnings().is_empty());

    // Recording redaction keeps the source mute set without re-injecting defaults.
    let mut redacted = reloaded;
    redacted.redact_recording(&mut Default::default());
    assert!(redacted.muted_vrc_warnings().is_empty());
}

#[test]
fn user_profile_v3_migration_clears_dev_game_offsets_only_when_dev_mode_off() {
    let v2_with_dev_offsets = r#"{
        "version":2,
        "userHeight":1.58,
        "gameOffsets":{
            "enabled":true,
            "torsoPercent":85,
            "armPercent":94,
            "elbowShift":0.02,
            "kneeShift":-0.01,
            "ankleHeight":-0.03,
            "ankleShift":0.02,
            "chestShift":-0.02,
            "footAnchor":"instep",
            "legPercent":112,
            "shoulderPercent":92,
            "hipPercent":88,
            "hipAnchor":"pelvis",
            "pointsEnabled":true,
            "points":{"HIP":{"up":0.04,"forward":-0.02}}
        },
        "gameAvatars":{
            "avtr_1":{
                "armPercent":96,
                "torsoPercent":82,
                "legPercent":115,
                "shoulderPercent":90,
                "hipPercent":108,
                "hipAnchor":"waist",
                "elbowShift":0.0,
                "kneeShift":0.01,
                "chestShift":0.0,
                "points":{"LEFT_FOOT":{"up":0.02,"forward":0.01}}
            }
        }
    }"#;

    // Case 1: developerMode off -> clears dev-only fields on active + secondary profiles,
    // preserves user-facing fields, upgrades to v3, and records migration notice.
    let dir = TestDir::new();
    fs::create_dir_all(dir.join("user")).unwrap();
    dir.write(
        "global.json",
        r#"{"version":1,"selectedSettingsProfile":"Default","selectedUserProfile":"Main"}"#,
    );
    dir.write("user/Main.json", v2_with_dev_offsets);
    dir.write("user/Alt.json", v2_with_dev_offsets);
    dir.write("ui_preferences.json", r#"{"developerMode":false}"#);

    let store = dir.store();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.user().version(), UserProfile::VERSION);
    let g = &loaded.user().game_offsets;
    assert_eq!(g.torso_percent, 85);
    assert_eq!(g.arm_percent, 94);
    assert_eq!(g.ankle_height.0, -0.03);
    assert_eq!(g.ankle_shift.0, 0.02);
    assert_eq!(g.chest_shift.0, -0.02);
    assert_eq!(g.foot_anchor, FootOutputAnchor::Instep);
    assert_eq!(g.chest_anchor, ChestOutputAnchor::Center);
    assert_eq!(g.chest_rotation_percent, 50);
    assert_eq!(g.leg_percent, 100);
    assert_eq!(g.shoulder_percent, 100);
    assert_eq!(g.hip_percent, 100);
    assert_eq!(g.hip_anchor, HipOutputAnchor::Legs);
    assert!(g.points.iter().all(|p| *p == BindingOffset::default()));
    let avtr = loaded.user().game_avatars["avtr_1"];
    assert_eq!(avtr.proportions.torso_percent, 82);
    assert_eq!(avtr.proportions.leg_percent, 100);
    assert_eq!(avtr.proportions.shoulder_percent, 100);
    assert_eq!(avtr.proportions.hip_percent, 100);
    assert_eq!(avtr.proportions.hip_anchor, HipOutputAnchor::Legs);
    assert_eq!(avtr.points, None);

    // Secondary profile was also migrated and cleared on disk.
    let alt = UserProfile::from_json(&dir.read("user/Alt.json")).unwrap();
    assert_eq!(alt.version(), UserProfile::VERSION);
    assert_eq!(alt.game_offsets.leg_percent, 100);
    assert_eq!(alt.game_offsets.torso_percent, 85);

    // Migration notice flag written to ui_preferences.json.
    let prefs = store.load_ui_preferences().unwrap().unwrap();
    assert!(prefs.contains(r#""gameOffsetsDevMigrationNotice":true"#));

    // Dismissing notice and reloading stays clean and does not re-trigger migration.
    store
        .save_ui_preferences(br#"{"developerMode":false,"gameOffsetsDevMigrationNotice":false}"#)
        .unwrap();
    let reloaded = store.load().unwrap();
    assert_eq!(reloaded.user().version(), UserProfile::VERSION);
    let prefs_after = store.load_ui_preferences().unwrap().unwrap();
    assert!(prefs_after.contains(r#""gameOffsetsDevMigrationNotice":false"#));

    // Case 2: developerMode on -> upgrades to v3, preserves dev-only fields, no notice.
    let dir_dev = TestDir::new();
    fs::create_dir_all(dir_dev.join("user")).unwrap();
    dir_dev.write(
        "global.json",
        r#"{"version":1,"selectedSettingsProfile":"Default","selectedUserProfile":"Main"}"#,
    );
    dir_dev.write("user/Main.json", v2_with_dev_offsets);
    dir_dev.write("ui_preferences.json", r#"{"developerMode":true}"#);

    let store_dev = dir_dev.store();
    let loaded_dev = store_dev.load().unwrap();
    assert_eq!(loaded_dev.user().version(), UserProfile::VERSION);
    assert_eq!(loaded_dev.user().game_offsets.leg_percent, 112);
    assert_eq!(loaded_dev.user().game_offsets.shoulder_percent, 92);
    assert_eq!(loaded_dev.user().game_offsets.hip_percent, 88);
    assert_eq!(
        loaded_dev.user().game_offsets.hip_anchor,
        HipOutputAnchor::Pelvis
    );
    assert_eq!(loaded_dev.user().game_offsets.points[0].up.0, 0.04);
    assert!(loaded_dev.user().game_avatars["avtr_1"].points.is_some());
    let prefs_dev = store_dev.load_ui_preferences().unwrap().unwrap();
    assert!(!prefs_dev.contains("gameOffsetsDevMigrationNotice"));

    // Case 3: developerMode off with no dev-only fields -> upgrades to v3, no notice.
    let dir_clean = TestDir::new();
    fs::create_dir_all(dir_clean.join("user")).unwrap();
    dir_clean.write(
        "global.json",
        r#"{"version":1,"selectedSettingsProfile":"Default","selectedUserProfile":"Main"}"#,
    );
    dir_clean.write(
        "user/Main.json",
        r#"{"version":2,"userHeight":1.58,"gameOffsets":{"enabled":true,"torsoPercent":88,"chestAnchor":"upper"}}"#,
    );
    let store_clean = dir_clean.store();
    let loaded_clean = store_clean.load().unwrap();
    assert_eq!(loaded_clean.user().version(), UserProfile::VERSION);
    assert_eq!(loaded_clean.user().game_offsets.torso_percent, 88);
    // Explicit v2 chestAnchor:"upper" with omitted rotation preserves v2's Upper/0.
    assert_eq!(
        loaded_clean.user().game_offsets.chest_anchor,
        ChestOutputAnchor::Upper
    );
    assert_eq!(loaded_clean.user().game_offsets.chest_rotation_percent, 0);
    assert!(store_clean.load_ui_preferences().unwrap().is_none());
}
