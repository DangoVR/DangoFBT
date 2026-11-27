use slimevr_domain::Bone;

use crate::codec::{self, Object, Value};
use crate::config::{self, MIN_USER_HEIGHT, bone_name, parse_bone};
use crate::{
    ConfigError, DevicesConfig, SettingsProfile, StayAlignedPoseConfig, TrackerConfig, UserProfile,
};

const MIN_LEGACY_VERSION: i32 = 14;

#[derive(Debug)]
pub(crate) struct ImportedProfiles {
    pub(crate) settings: SettingsProfile,
    pub(crate) user: UserProfile,
    pub(crate) devices: DevicesConfig,
}

/// Imports just the legacy fields whose semantics survived the server rewrite.
pub(crate) fn migrate(raw: &str) -> Result<Option<ImportedProfiles>, ConfigError> {
    let root = codec::parse_yaml(raw)?;
    if root
        .get("modelVersion")
        .and_then(legacy_int)
        .is_none_or(|version| version < MIN_LEGACY_VERSION)
    {
        return Ok(None);
    }
    Ok(Some(ImportedProfiles {
        settings: settings(&root),
        user: user(&root)?,
        devices: devices(&root),
    }))
}

fn settings(root: &Object) -> SettingsProfile {
    let mut settings = SettingsProfile::default();
    for (old, new) in [
        (
            &["server", "useMagnetometerOnAllTrackers"][..],
            &["trackersConfig", "globalMagEnabled"][..],
        ),
        (
            &["hidConfig", "trackersOverHID"],
            &["hidConfig", "trackersOverHid"],
        ),
        (
            &["resetsConfig", "resetMountingFeet"],
            &["resetsConfig", "resetMountingFeet"],
        ),
        (
            &["resetsConfig", "saveMountingReset"],
            &["resetsConfig", "saveMountingReset"],
        ),
        (
            &["resetsConfig", "resetHmdPitch"],
            &["resetsConfig", "resetHmdAttitude"],
        ),
        (&["vmc", "enabled"], &["vmcConfig", "enabled"]),
        (&["vmc", "mirrorTracking"], &["vmcConfig", "mirrorTracking"]),
        (&["vmc", "anchorHip"], &["vmcConfig", "anchorAtHips"]),
        (
            &["stayAlignedConfig", "enabled"],
            &["stayAlignedConfig", "enabled"],
        ),
        (
            &["skeleton", "toggles", "floorClip"],
            &["skeletonConfig", "toggles", "floorClip"],
        ),
        (
            &["skeleton", "toggles", "skatingCorrection"],
            &["skeletonConfig", "toggles", "skatingCorrection"],
        ),
        (
            &["skeleton", "toggles", "toeSnap"],
            &["skeletonConfig", "toggles", "toeSnap"],
        ),
        (
            &["skeleton", "toggles", "footPlant"],
            &["skeletonConfig", "toggles", "footPlant"],
        ),
        (
            &["skeleton", "toggles", "selfLocalization"],
            &["skeletonConfig", "toggles", "mocapMode"],
        ),
        (
            &["skeleton", "toggles", "enforceConstraints"],
            &["skeletonConfig", "toggles", "enforceConstraints"],
        ),
    ] {
        copy_field(root, &mut settings, old, new, |value| {
            legacy_bool(value).map(Value::from)
        });
    }
    for (old, new) in [
        (
            &["resetsConfig", "yawResetSmoothTime"][..],
            &["resetsConfig", "yawResetSmoothTime"][..],
        ),
        (
            &["skeleton", "values", "kneeTrackerAnkleAveraging"],
            &[
                "skeletonConfig",
                "ratios",
                "interpolateUpperLegsTwistWithLowerLegs",
            ],
        ),
    ] {
        copy_field(root, &mut settings, old, new, float_value);
    }
    for (old, new) in [
        (
            ["tapDetection", "numberTrackersOverThreshold"],
            ["trackerActionConfig", "tapsTrackersOverThreshold"],
        ),
        (["vmc", "portIn"], ["vmcConfig", "portIn"]),
        (["vmc", "portOut"], ["vmcConfig", "portOut"]),
    ] {
        copy_field(root, &mut settings, &old, &new, |value| {
            legacy_int(value).map(Value::from)
        });
    }
    copy_field(
        root,
        &mut settings,
        &["vmc", "address"],
        &["vmcConfig", "address"],
        |value| value.as_str().map(Value::from),
    );
    copy_field(
        root,
        &mut settings,
        &["vmc", "vrmJson"],
        &["vmcConfig", "vrmJson"],
        |value| value.as_str().and_then(trim_vrm).map(Value::from),
    );
    copy_field(
        root,
        &mut settings,
        &["resetsConfig", "mode"],
        &["resetsConfig", "armsMountingResetMode"],
        |value| match value.as_str()? {
            name @ ("BACK" | "FORWARD") => Some(name.into()),
            "TPOSE_UP" | "TPOSE_DOWN" => Some("SIDE".into()),
            _ => None,
        },
    );
    for reset in ["yawReset", "fullReset", "mountingReset"] {
        let action = format!("{reset}Action");
        let destination = |key| ["trackerActionConfig", action.as_str(), key];
        let old = "tapDetection";
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Enabled")],
            &destination("enabled"),
            |value| legacy_bool(value).map(Value::from),
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Delay")],
            &destination("delay"),
            float_value,
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Taps")],
            &destination("taps"),
            |value| legacy_int(value).map(Value::from),
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Tracker")],
            &destination("bodyPart"),
            |value| {
                value
                    .as_str()
                    .and_then(legacy_bone)
                    .map(|bone| bone_name(bone).into())
            },
        );
    }
    settings
}

fn copy_field(
    root: &Object,
    settings: &mut SettingsProfile,
    old: &[&str],
    new: &[&str],
    convert: impl FnOnce(&Value) -> Option<Value>,
) {
    let Some(value) = at(root, old).and_then(convert) else {
        return;
    };
    let (key, containers) = new
        .split_last()
        .expect("legacy mapping has a destination key");
    let mut section = settings.fields_mut();
    for name in containers {
        section = section
            .get_mut(*name)
            .and_then(Value::as_object_mut)
            .expect("legacy destination exists in default settings");
    }
    section.insert((*key).to_owned(), value);
}

fn trim_vrm(text: &str) -> Option<String> {
    let Value::Object(mut gltf) = codec::parse_json(text).ok()? else {
        return None;
    };
    gltf.retain(|key, _| matches!(key.as_str(), "extensions" | "extensionsUsed" | "nodes"));
    if let Some(value) = gltf.remove("extensions")
        && let Value::Object(mut extensions) = value
    {
        extensions.retain(|key, _| matches!(key.as_str(), "VRM" | "VRMC_vrm"));
        gltf.insert("extensions".to_owned(), Value::Object(extensions));
    }
    Some(codec::encode_json(&Value::Object(gltf)))
}

fn user(root: &Object) -> Result<UserProfile, ConfigError> {
    let mut user = UserProfile::default();
    let height = at(root, &["skeleton", "hmdHeight"])
        .and_then(legacy_float)
        .unwrap_or_default()
        - at(root, &["skeleton", "floorHeight"])
            .and_then(legacy_float)
            .unwrap_or_default();
    if height.is_finite() && height >= MIN_USER_HEIGHT {
        user.set_user_height(height)?;
    }
    for (pose, key) in [
        ("STANDING", "standingRelaxedPose"),
        ("SITTING", "sittingRelaxedPose"),
        ("FLAT", "flatRelaxedPose"),
    ] {
        let Some(pose_data) = at(root, &["stayAlignedConfig", key]).and_then(Value::as_object)
        else {
            continue;
        };
        if pose_data.get("enabled").and_then(legacy_bool) != Some(true) {
            continue;
        }
        let angle = |name| {
            pose_data
                .get(name)
                .and_then(legacy_float)
                .unwrap_or_default()
        };
        user.stay_aligned_poses.insert(
            pose.to_owned(),
            StayAlignedPoseConfig {
                enabled: true,
                recorded: true,
                upper_leg_angle_in_deg: angle("upperLegAngleInDeg"),
                lower_leg_angle_in_deg: angle("lowerLegAngleInDeg"),
                foot_angle_in_deg: angle("footAngleInDeg"),
            },
        );
    }
    Ok(user)
}

fn devices(root: &Object) -> DevicesConfig {
    let mut devices = DevicesConfig::default();
    if let Some(trackers) = root.get("trackers").and_then(Value::as_object) {
        for (name, row) in trackers {
            let Some((id, row)) = hardware_id(name).zip(row.as_object()) else {
                continue;
            };
            let mounting_orientation = row
                .get("mountingOrientation")
                .and_then(Value::as_object)
                .and_then(|q| {
                    let axis = |name| q.get(name).and_then(legacy_float);
                    Some([axis("x")?, axis("y")?, axis("z")?, axis("w")?])
                })
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let body_part = row
                .get("designation")
                .and_then(Value::as_str)
                .and_then(|name| {
                    legacy_bone(
                        &name
                            .strip_prefix("body:")
                            .unwrap_or(name)
                            .to_ascii_uppercase(),
                    )
                });
            let custom_name = row
                .get("customName")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .map(str::to_owned);
            devices.trackers.insert(
                id,
                TrackerConfig {
                    body_part,
                    custom_name,
                    mounting_orientation,
                    ..TrackerConfig::default()
                },
            );
        }
    }
    if let Some(known) = root.get("knownDevices").and_then(Value::as_array) {
        for mac in known.iter().filter_map(Value::as_str) {
            devices.allow_udp_device(mac);
        }
    }
    devices
}

fn hardware_id(name: &str) -> Option<String> {
    let (id, sensor) = name.rsplit_once('/')?;
    if let Some(mac) = id.strip_prefix("udp://") {
        if mac.len() != 17
            || !mac
                .split(':')
                .all(|chunk| chunk.len() == 2 && chunk.bytes().all(|byte| byte.is_ascii_hexdigit()))
            || !(1..=9).contains(&sensor.len())
            || !sensor.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        let sensor = sensor.parse::<u32>().ok()?;
        return Some(format!("udp:{}:{sensor}", mac.to_ascii_uppercase()));
    }
    (sensor == "0" && id.len() == 12 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| format!("hid:{}", id.to_ascii_uppercase()))
}

fn legacy_bone(name: &str) -> Option<Bone> {
    match name {
        "CHEST" => Some(Bone::UpperChest),
        "WAIST" => Some(Bone::LowerWaist),
        _ => parse_bone(name),
    }
}

fn at<'a>(mut object: &'a Object, path: &[&str]) -> Option<&'a Value> {
    let (&key, containers) = path.split_last()?;
    for &section in containers {
        object = object.get(section)?.as_object()?;
    }
    object.get(key)
}

fn legacy_bool(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| value.as_str()?.parse().ok())
}

fn legacy_int(value: &Value) -> Option<i32> {
    value
        .as_i32()
        .or_else(|| value.as_str()?.parse().ok())
        .or_else(|| value.as_f32().map(|number| number as i32))
}

fn legacy_float(value: &Value) -> Option<f32> {
    value
        .as_f32()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|number| number.is_finite())
}

fn float_value(value: &Value) -> Option<Value> {
    config::float(legacy_float(value)?).ok()
}
