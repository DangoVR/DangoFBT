//! Body-proportion interchange for classic SlimeVR, the rewrite, and native ankle geometry.

use std::borrow::Cow;
use std::collections::BTreeMap;

use dangofbt_domain::{EyeHeightSource, Metres, SkeletonProportions};

use crate::ConfigError;
use crate::codec::{self, Object, Value};
use crate::config::{self, LEGACY_USER_HEIGHT, MIN_USER_HEIGHT};

// SolarXR measurement IDs, not BodyPart IDs. Both upstream export schemas use version 1.
const CURRENT_BONES: [&str; 17] = [
    "NONE",
    "NECK",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "HIPS_WIDTH",
    "UPPER_LEG",
    "LOWER_LEG",
    "FOOT_LENGTH",
    "FOOT_SHIFT",
    "SHOULDERS_DISTANCE",
    "SHOULDERS_WIDTH",
    "UPPER_ARM",
    "LOWER_ARM",
    "HAND",
];
const V21_BONES: [&str; 22] = [
    "NONE",
    "HEAD",
    "NECK",
    "CHEST",
    "CHEST_OFFSET",
    "WAIST",
    "HIP",
    "HIP_OFFSET",
    "HIPS_WIDTH",
    "UPPER_LEG",
    "LOWER_LEG",
    "FOOT_LENGTH",
    "FOOT_SHIFT",
    "SKELETON_OFFSET",
    "SHOULDERS_DISTANCE",
    "SHOULDERS_WIDTH",
    "UPPER_ARM",
    "LOWER_ARM",
    "HAND_Y",
    "HAND_Z",
    "ELBOW_OFFSET",
    "UPPER_CHEST",
];
const V21_OFFSET_BONES: [&str; 7] = [
    "HEAD",
    "CHEST_OFFSET",
    "HIP_OFFSET",
    "SKELETON_OFFSET",
    "ELBOW_OFFSET",
    "HAND_Y",
    "HAND_Z",
];
const V21_ONLY_BONES: [&str; 10] = [
    "HEAD",
    "CHEST",
    "CHEST_OFFSET",
    "WAIST",
    "HIP_OFFSET",
    "SKELETON_OFFSET",
    "HAND_Y",
    "HAND_Z",
    "ELBOW_OFFSET",
    "TORSO",
];
const HEIGHT_BONES: [&str; 8] = [
    "NECK",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "UPPER_LEG",
    "LOWER_LEG",
];

/// Supported body-proportion export schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyProportionsFormat {
    /// Native measurements, including a separate ankle height.
    Current,
    /// SlimeVR Classic v21 measurements and neutral output-tracker offsets.
    LegacyV21,
}

/// Validated native measurement updates and whether the source required conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyProportionsImport {
    pub eye: Option<(f32, EyeHeightSource)>,
    pub standing: Option<f32>,
    pub bones: BTreeMap<String, f32>,
    pub legacy: bool,
}

/// Parses an interchange file into native measurements without replacing absent measurements.
///
/// A complete upstream height chain supplies its own ankle-split height. Partial files use
/// `eye_height`, or the default profile height when it is zero or unavailable.
///
/// # Errors
/// Returns an error for malformed JSON, unknown measurements, invalid values, or unsupported versions.
pub fn parse_body_proportions(
    raw: &str,
    eye_height: f32,
) -> Result<BodyProportionsImport, ConfigError> {
    let value = codec::parse_json(raw.trim_start_matches('\u{feff}'))?;
    let root = value
        .as_object()
        .ok_or_else(|| ConfigError::schema("expected a body proportions object"))?;
    parse_body_proportions_object(root, eye_height)
}

pub(crate) fn parse_body_proportions_object(
    root: &Object,
    eye_height: f32,
) -> Result<BodyProportionsImport, ConfigError> {
    let version = export_version(root)?;
    let eye_height = file_eye_height(root, eye_height)?;
    let mut bones = BTreeMap::new();
    let mut v21 = false;
    if let Some(parts) = root.get("skeletonParts") {
        let parts = parts
            .as_array()
            .ok_or_else(|| ConfigError::schema("skeletonParts must be an array"))?;
        v21 = parts.iter().any(|part| {
            part.as_object()
                .and_then(|row| row.get("bone"))
                .is_some_and(|bone| {
                    bone.as_str()
                        .is_some_and(|name| is_v21_only_bone(&normalize_bone_name(name)))
                        || bone.as_i32().is_some_and(|id| id > 16)
                })
        });
        if v21 && version >= 2 {
            return Err(ConfigError::schema(
                "legacy measurements in a current proportions file",
            ));
        }
        // Ambiguous v1 numeric subsets retain the supported rewrite-ID interpretation.
        let numeric_names: &[&str] = if v21 { &V21_BONES } else { &CURRENT_BONES };
        for part in parts {
            let row = part
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid skeletonParts entry"))?;
            let bone = row
                .get("bone")
                .ok_or_else(|| ConfigError::schema("missing skeleton bone"))?;
            if bone
                .as_str()
                .is_some_and(|name| normalize_bone_name(name) == "NONE")
                || bone.as_i32() == Some(0)
            {
                continue;
            }
            let name = if let Some(raw_name) = bone.as_str() {
                let normalized = normalize_bone_name(raw_name);
                if !is_known_bone(&normalized, v21) {
                    return Err(ConfigError::schema("unknown skeleton bone"));
                }
                normalized
            } else {
                let id = bone
                    .as_i32()
                    .and_then(|id| usize::try_from(id).ok())
                    .and_then(|id| numeric_names.get(id).copied())
                    .ok_or_else(|| ConfigError::schema("unknown skeleton bone"))?;
                Cow::Borrowed(id)
            };
            let value = row
                .get("value")
                .ok_or_else(|| ConfigError::schema("missing bone proportion"))?;
            insert_bone(&mut bones, &name, value, v21)?;
        }
    } else if let Some(values) = root.get("bones") {
        let values = values
            .as_object()
            .ok_or_else(|| ConfigError::schema("bones must be an object"))?;
        v21 = parse_bone_map(values, version, &mut bones)?;
    } else if let Some(values) = root.get("proportions") {
        let values = values
            .as_object()
            .ok_or_else(|| ConfigError::schema("proportions must be an object"))?;
        v21 = parse_bone_map(values, version, &mut bones)?;
    } else if let Some(measurements) = root.get("measurements") {
        let measurements = measurements
            .as_array()
            .ok_or_else(|| ConfigError::schema("measurements must be an array"))?;
        for measurement in measurements {
            let row = measurement
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid measurement entry"))?;
            let name = row
                .get("bone")
                .and_then(Value::as_str)
                .ok_or_else(|| ConfigError::schema("missing skeleton bone"))?;
            let value = row
                .get("metres")
                .ok_or_else(|| ConfigError::schema("missing bone proportion"))?;
            insert_bone(&mut bones, &normalize_bone_name(name), value, false)?;
        }
    } else {
        v21 = parse_bone_map(root, version, &mut bones)?;
    }
    if v21 {
        convert_v21_bones(&mut bones);
    }
    if bones.is_empty() {
        return Err(ConfigError::schema("no supported body proportions"));
    }
    let split_ankle =
        version < 2 && bones.contains_key("LOWER_LEG") && !bones.contains_key("FOOT_DISTANCE");
    if split_ankle {
        let height = legacy_eye_height(&bones).unwrap_or(eye_height);
        config::migrate_legacy_foot_distance(&mut bones, height);
        if v21 && let Some(&foot_distance) = bones.get("FOOT_DISTANCE") {
            upgrade_legacy_foot_length(&mut bones, foot_distance, height);
        }
    }
    let source = config::parse_eye_source(root)?;
    Ok(BodyProportionsImport {
        eye: root
            .get("eyeHeightMetres")
            .is_some_and(|value| *value != Value::Null)
            .then_some((eye_height, source)),
        standing: config::parse_standing_height(root)?,
        bones,
        legacy: v21 || split_ankle,
    })
}

fn export_version(root: &Object) -> Result<i32, ConfigError> {
    match root.get("version") {
        None | Some(Value::Null) => Ok(1),
        Some(value) => {
            let parsed = value.as_i32().or_else(|| {
                let n = value.as_f32()?;
                (n.is_finite() && n.fract() == 0.0 && (0.0..=2.0).contains(&n)).then_some(n as i32)
            });
            match parsed {
                Some(0) => Ok(1),
                Some(version @ 1..=2) => Ok(version),
                _ => Err(ConfigError::schema("unsupported body proportions version")),
            }
        }
    }
}

fn file_eye_height(root: &Object, fallback: f32) -> Result<f32, ConfigError> {
    match root.get("eyeHeightMetres") {
        None | Some(Value::Null) => Ok(if fallback.is_finite() && fallback >= MIN_USER_HEIGHT {
            fallback
        } else {
            LEGACY_USER_HEIGHT
        }),
        Some(value) => number(value)
            .filter(|height| *height >= MIN_USER_HEIGHT)
            .ok_or_else(|| ConfigError::schema("invalid eye height")),
    }
}

fn number(value: &Value) -> Option<f32> {
    value
        .as_f32()
        .or_else(|| value.as_str()?.trim().parse().ok())
        .filter(|value| value.is_finite())
}

fn normalize_bone_name(name: &str) -> Cow<'_, str> {
    let trimmed = name.trim();
    if trimmed.bytes().all(|byte| !byte.is_ascii_lowercase()) {
        Cow::Borrowed(trimmed)
    } else {
        Cow::Owned(trimmed.to_ascii_uppercase())
    }
}

pub(crate) fn is_current_bone(name: &str) -> bool {
    CURRENT_BONES.contains(&name) || name == "FOOT_DISTANCE"
}

fn is_v21_only_bone(name: &str) -> bool {
    V21_ONLY_BONES.contains(&name)
}

fn is_known_bone(name: &str, v21: bool) -> bool {
    is_current_bone(name) || (v21 && is_v21_only_bone(name))
}

pub(crate) fn is_proportion_bone(name: &str) -> bool {
    let normalized = normalize_bone_name(name);
    normalized != "NONE" && (is_current_bone(&normalized) || is_v21_only_bone(&normalized))
}

pub(crate) fn has_v21_bones(values: &Object) -> bool {
    values
        .keys()
        .any(|name| is_v21_only_bone(&normalize_bone_name(name)))
}

fn parse_bone_map(
    values: &Object,
    version: i32,
    bones: &mut BTreeMap<String, f32>,
) -> Result<bool, ConfigError> {
    let v21 = has_v21_bones(values);
    if v21 && version >= 2 {
        return Err(ConfigError::schema(
            "legacy measurements in a current proportions file",
        ));
    }
    for (raw_name, value) in values {
        let name = normalize_bone_name(raw_name);
        if name == "NONE" || !is_known_bone(&name, v21) {
            continue;
        }
        insert_bone(bones, &name, value, v21)?;
    }
    Ok(v21)
}

fn insert_bone(
    bones: &mut BTreeMap<String, f32>,
    name: &str,
    value: &Value,
    v21: bool,
) -> Result<(), ConfigError> {
    if !is_known_bone(name, v21) {
        return Err(ConfigError::schema("unknown skeleton bone"));
    }
    if v21 && V21_OFFSET_BONES.contains(&name) && *value == Value::Null {
        return Ok(());
    }
    let value = number(value).ok_or_else(|| ConfigError::schema("invalid bone proportion"))?;
    let value = validate_value(name, value, v21)?;
    if name != "NONE" {
        bones.insert(name.to_owned(), value);
    }
    Ok(())
}

fn validate_value(name: &str, value: f32, v21: bool) -> Result<f32, ConfigError> {
    if name == "FOOT_SHIFT" {
        return (-0.5..=0.5)
            .contains(&value)
            .then_some(value)
            .ok_or_else(|| ConfigError::schema("bone proportion out of range"));
    }
    if v21 && V21_OFFSET_BONES.contains(&name) {
        return (-2.5..=2.5)
            .contains(&value)
            .then_some(value)
            .ok_or_else(|| ConfigError::schema("bone proportion out of range"));
    }
    if v21 && name == "SHOULDERS_DISTANCE" {
        return (-0.5..=2.5)
            .contains(&value)
            .then_some(value)
            .ok_or_else(|| ConfigError::schema("bone proportion out of range"));
    }
    if v21 && (-1e-4..0.0).contains(&value) {
        return Ok(0.0);
    }
    if (0.0..=2.5).contains(&value) {
        Ok(if value == 0.0 { 0.0 } else { value })
    } else {
        Err(ConfigError::schema("bone proportion out of range"))
    }
}

fn convert_v21_bones(bones: &mut BTreeMap<String, f32>) {
    if let Some(shoulders_distance) = bones.get_mut("SHOULDERS_DISTANCE")
        && *shoulders_distance <= 0.0
    {
        *shoulders_distance = 0.0;
    }
    // v21 SkeletonConfigManager.computeNodeOffset: CHEST is below UPPER_CHEST, not a total.
    if let Some(chest) = bones.remove("CHEST") {
        bones.entry("LOWER_CHEST".to_owned()).or_insert(chest);
    }
    if let Some(waist) = bones.remove("WAIST")
        && !bones.contains_key("UPPER_WAIST")
        && !bones.contains_key("LOWER_WAIST")
    {
        bones.insert("UPPER_WAIST".to_owned(), waist * 0.5);
        bones.insert("LOWER_WAIST".to_owned(), waist * 0.5);
    }
    if let Some(torso) = bones.remove("TORSO") {
        let has_chest_or_waist = ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST"]
            .iter()
            .any(|name| bones.contains_key(*name));
        if !has_chest_or_waist {
            let d = SkeletonProportions::DEFAULT;
            if let Some(&hip) = bones.get("HIP") {
                let remaining = (f64::from(torso) - f64::from(hip)).max(0.0);
                let cw_total = f64::from(d.upper_chest)
                    + f64::from(d.lower_chest)
                    + f64::from(d.upper_waist)
                    + f64::from(d.lower_waist);
                for (name, weight) in [
                    ("UPPER_CHEST", d.upper_chest),
                    ("LOWER_CHEST", d.lower_chest),
                    ("UPPER_WAIST", d.upper_waist),
                    ("LOWER_WAIST", d.lower_waist),
                ] {
                    bones.insert(
                        name.to_owned(),
                        (remaining * f64::from(weight) / cw_total) as f32,
                    );
                }
            } else {
                let total = f64::from(d.upper_chest)
                    + f64::from(d.lower_chest)
                    + f64::from(d.upper_waist)
                    + f64::from(d.lower_waist)
                    + f64::from(d.hip);
                for (name, weight) in [
                    ("UPPER_CHEST", d.upper_chest),
                    ("LOWER_CHEST", d.lower_chest),
                    ("UPPER_WAIST", d.upper_waist),
                    ("LOWER_WAIST", d.lower_waist),
                    ("HIP", d.hip),
                ] {
                    bones.insert(
                        name.to_owned(),
                        (f64::from(torso) * f64::from(weight) / total) as f32,
                    );
                }
            }
        }
    }
    let hand_y = bones.remove("HAND_Y");
    let hand_z = bones.remove("HAND_Z");
    if !bones.contains_key("HAND")
        && hand_z == Some(0.0)
        && let Some(hand) = hand_y.filter(|value| *value >= 0.0)
    {
        bones.insert("HAND".to_owned(), if hand == 0.0 { 0.0 } else { hand });
    }
    for name in [
        "HEAD",
        "CHEST_OFFSET",
        "HIP_OFFSET",
        "SKELETON_OFFSET",
        "ELBOW_OFFSET",
    ] {
        bones.remove(name);
    }
}

/// Replaces SlimeVR Classic's legacy `0.05 m` `FOOT_LENGTH` stub with stature-scaled defaults
/// once `LOWER_LEG` has been split into tibia + ankle height (`FOOT_DISTANCE`).
pub(crate) fn upgrade_legacy_foot_length(
    bones: &mut BTreeMap<String, f32>,
    foot_distance: f32,
    height: f32,
) {
    if let Some(foot_length) = bones.get_mut("FOOT_LENGTH")
        && *foot_length <= 0.055
        && *foot_length < foot_distance
    {
        *foot_length = SkeletonProportions::for_eye_height(Metres(height)).foot_length;
    }
}

pub(crate) fn legacy_eye_height(bones: &BTreeMap<String, f32>) -> Option<f32> {
    let height = HEIGHT_BONES
        .iter()
        .map(|name| bones.get(*name).map(|value| f64::from(*value)))
        .sum::<Option<f64>>()? as f32;
    (height.is_finite() && height > 0.0).then_some(height)
}

/// Encodes native measurements in the selected interchange schema.
///
/// Current files preserve the independent ankle height. V21 files preserve vertical reach,
/// merge the two waist segments, and reset unrepresentable head/grip/tracker offsets to zero.
///
/// # Errors
/// Returns an error when the current measurements, eye height, or JSON document are invalid.
pub fn export_body_proportions(
    raw_current: &str,
    format: BodyProportionsFormat,
) -> Result<String, ConfigError> {
    let value = codec::parse_json(raw_current.trim_start_matches('\u{feff}'))?;
    let Value::Object(mut root) = value else {
        return Err(ConfigError::schema("expected a body proportions object"));
    };
    export_version(&root)?;
    let height = file_eye_height(&root, 0.0)?;
    // This API receives native tibia lengths, including callers without an envelope version.
    root.insert("version".to_owned(), 2.into());
    let imported = parse_body_proportions_object(&root, height)?;
    let mut p = SkeletonProportions::for_eye_height(Metres(height));
    for (name, value) in config::proportion_fields(&mut p) {
        if let Some(&imported) = imported.bones.get(name) {
            *value = imported;
        }
    }
    let mut output = Object::new();
    if format == BodyProportionsFormat::Current || root.contains_key("eyeHeightSource") {
        output.insert("eyeHeightMetres".to_owned(), config::float(height)?);
        config::write_heights(
            &mut output,
            imported.standing,
            imported
                .eye
                .map_or(EyeHeightSource::Unknown, |(_, source)| source),
        )?;
    }
    match format {
        BodyProportionsFormat::Current => {
            let bones = config::proportion_fields(&mut p)
                .into_iter()
                .map(|(name, value)| {
                    validate_value(name, *value, false)?;
                    Ok((name.to_owned(), config::float(*value)?))
                })
                .collect::<Result<Object, ConfigError>>()?;
            output.insert("version".to_owned(), 2.into());
            output.insert("bones".to_owned(), Value::Object(bones));
        }
        BodyProportionsFormat::LegacyV21 => {
            let parts = [
                ("HEAD", 0.0),
                ("NECK", p.neck),
                ("UPPER_CHEST", p.upper_chest),
                ("CHEST", p.lower_chest),
                ("CHEST_OFFSET", 0.0),
                ("WAIST", p.upper_waist + p.lower_waist),
                ("HIP", p.hip),
                ("HIP_OFFSET", 0.0),
                ("HIPS_WIDTH", p.hips_width),
                ("UPPER_LEG", p.upper_leg),
                ("LOWER_LEG", p.lower_leg + p.foot_distance),
                ("FOOT_LENGTH", p.foot_length),
                ("FOOT_SHIFT", p.foot_shift),
                ("SKELETON_OFFSET", 0.0),
                ("SHOULDERS_DISTANCE", p.shoulders_distance),
                ("SHOULDERS_WIDTH", p.shoulders_width),
                ("UPPER_ARM", p.upper_arm),
                ("LOWER_ARM", p.lower_arm),
                ("HAND_Y", p.hand),
                ("HAND_Z", 0.0),
                ("ELBOW_OFFSET", 0.0),
            ]
            .into_iter()
            .map(|(name, value)| {
                validate_value(name, value, true)?;
                Ok(Value::Object(
                    [
                        ("bone".to_owned(), name.into()),
                        ("value".to_owned(), config::float(value)?),
                    ]
                    .into_iter()
                    .collect(),
                ))
            })
            .collect::<Result<Vec<_>, ConfigError>>()?;
            output.insert("version".to_owned(), 1.into());
            output.insert("skeletonParts".to_owned(), Value::Array(parts));
        }
    }
    Ok(codec::encode_object(&output))
}

#[cfg(test)]
mod tests {
    use dangofbt_domain::Bone;

    use super::*;
    use crate::UserProfile;

    const V21_SAMPLE: &str = include_str!("../tests/fixtures/body-proportions-v21.json");

    fn close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }

    #[test]
    fn proportions_sample_preserves_segments_and_eye_height_without_grip_projection() {
        let imported = parse_body_proportions(V21_SAMPLE, 1.9).unwrap();
        assert!(imported.legacy);
        let b = &imported.bones;
        close(b["NECK"], 0.08);
        close(b["UPPER_CHEST"], 0.08);
        close(b["LOWER_CHEST"], 0.13);
        close(b["UPPER_WAIST"], 0.1175);
        close(b["LOWER_WAIST"], 0.1175);
        close(b["LOWER_LEG"], 0.37186);
        close(b["FOOT_DISTANCE"], 0.06314);
        close(b["LOWER_LEG"] + b["FOOT_DISTANCE"], 0.435);
        close(
            b["FOOT_LENGTH"],
            SkeletonProportions::for_eye_height(Metres(1.435)).foot_length,
        );
        assert!(!b.contains_key("HAND"));
        assert!(!b.contains_key("HEAD"));
        let mut user = UserProfile::default();
        let default_hand = user.skeleton_proportions().hand;
        user.set_proportions_iter(b.iter().map(|(name, &value)| (name.as_str(), value)), false)
            .unwrap();
        close(user.skeleton_proportions().eye_height().0, 1.435);
        close(user.skeleton_proportions().hand, default_hand);
        let bundle = crate::parse_official_json_file("body-proportions.json", V21_SAMPLE).unwrap();
        let settings_import = &bundle.user_profiles["default"];
        for (name, &value) in b {
            close(settings_import.proportions[name], value);
        }
    }

    #[test]
    fn proportions_numeric_schemas_follow_identifying_fields_and_keep_v1_rewrite_fallback() {
        let legacy = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":2,"value":0.12},
                {"bone":3,"value":0.19},
                {"bone":8,"value":0.24},
                {"bone":9,"value":0.45},
                {"bone":10,"value":0.42},
                {"bone":17,"value":0.27},
                {"bone":21,"value":0.08}
            ]}"#,
            1.7,
        )
        .unwrap();
        assert!(legacy.legacy);
        close(legacy.bones["NECK"], 0.12);
        close(legacy.bones["LOWER_CHEST"], 0.19);
        close(legacy.bones["HIPS_WIDTH"], 0.24);
        close(legacy.bones["UPPER_LEG"], 0.45);
        close(legacy.bones["LOWER_LEG"], 0.3452);
        close(legacy.bones["FOOT_DISTANCE"], 0.0748);
        close(legacy.bones["LOWER_ARM"], 0.27);
        close(legacy.bones["UPPER_CHEST"], 0.08);
        let current = parse_body_proportions(r#"{"version":1,"skeletonParts":[{"bone":1,"value":0.12},{"bone":8,"value":0.44},{"bone":16,"value":0.19}]}"#, 0.0).unwrap();
        close(current.bones["NECK"], 0.12);
        close(current.bones["UPPER_LEG"], 0.44);
        close(current.bones["HAND"], 0.19);
        let old_partial = parse_body_proportions(r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":2,"value":0.12},{"bone":3,"value":0.19}]}"#, 0.0).unwrap();
        close(old_partial.bones["NECK"], 0.12);
        close(old_partial.bones["LOWER_CHEST"], 0.19);
        assert!(!old_partial.bones.contains_key("UPPER_CHEST"));
        let new_strings = parse_body_proportions(r#"{"version":1,"skeletonParts":[{"bone":"LOWER_CHEST","value":0.2},{"bone":"LOWER_LEG","value":0.4}]}"#, 1.7).unwrap();
        close(new_strings.bones["LOWER_CHEST"], 0.2);
        close(
            new_strings.bones["LOWER_LEG"] + new_strings.bones["FOOT_DISTANCE"],
            0.4,
        );
        let new_numeric = parse_body_proportions(
            r#"{"version":2,"skeletonParts":[{"bone":3,"value":0.2},{"bone":9,"value":0.4}]}"#,
            0.0,
        )
        .unwrap();
        close(new_numeric.bones["LOWER_CHEST"], 0.2);
        close(new_numeric.bones["LOWER_LEG"], 0.4);
        assert!(!new_numeric.legacy);
    }

    #[test]
    fn proportions_none_sentinels_skip_missing_and_invalid_values() {
        for raw in [
            r#"{"skeletonParts":[{"bone":"NONE"},{"bone":0,"value":null},{"bone":"NECK","value":0.12}]}"#,
            r#"{"version":2,"skeletonParts":[{"bone":"NONE","value":"ignored"},{"bone":0},{"bone":"NECK","value":0.12}]}"#,
            r#"{"skeletonParts":[{"bone":"NONE","value":false},{"bone":0},{"bone":"HEAD","value":0.1},{"bone":"NECK","value":0.12}]}"#,
        ] {
            let imported = parse_body_proportions(raw, 0.0).unwrap();
            assert_eq!(imported.bones, BTreeMap::from([("NECK".to_owned(), 0.12)]));
        }
    }

    #[test]
    fn proportions_explicit_ankle_and_current_exports_are_idempotent() {
        for raw in [
            r#"{"version":1,"bones":{"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08}}"#,
            r#"{"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08}"#,
            r#"{"eyeHeightMetres":1.7,"measurements":[{"bone":"LOWER_LEG","metres":0.4},{"bone":"FOOT_DISTANCE","metres":0.08}]}"#,
        ] {
            let imported = parse_body_proportions(raw, 0.0).unwrap();
            close(imported.bones["LOWER_LEG"], 0.4);
            close(imported.bones["FOOT_DISTANCE"], 0.08);
            assert!(!imported.legacy);
        }
        for raw in [
            r#"{"version":1,"bones":{"UPPER_LEG":0.48,"UNKNOWN":1}}"#,
            r#"{"UPPER_LEG":0.48,"UNKNOWN":null}"#,
        ] {
            let imported = parse_body_proportions(raw, 0.0).unwrap();
            close(imported.bones["UPPER_LEG"], 0.48);
            assert!(!imported.bones.contains_key("UNKNOWN"));
            let official = crate::parse_official_json_file("flat-proportions.json", raw).unwrap();
            close(
                official.user_profiles["flat-proportions"].proportions["UPPER_LEG"],
                0.48,
            );
        }
        let mut encoded = export_body_proportions(
            r#"{"bones":{"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08,"HAND":0.09}}"#,
            BodyProportionsFormat::Current,
        )
        .unwrap();
        let initial = parse_body_proportions(&encoded, 0.0).unwrap();
        assert!(!initial.legacy);
        for _ in 0..3 {
            encoded = export_body_proportions(&encoded, BodyProportionsFormat::Current).unwrap();
            assert_eq!(parse_body_proportions(&encoded, 0.0).unwrap(), initial);
        }
        close(initial.bones["LOWER_LEG"], 0.4);
        close(initial.bones["FOOT_DISTANCE"], 0.08);
    }

    #[test]
    fn exported_heights_preserve_measurement_source_and_independent_stature() {
        let raw = r#"{"eyeHeightMetres":1.61,"standingHeight":1.75,"eyeHeightSource":"manual","bones":{"UPPER_LEG":0.477}}"#;
        for format in [
            BodyProportionsFormat::Current,
            BodyProportionsFormat::LegacyV21,
        ] {
            let json = export_body_proportions(raw, format).unwrap();
            let imported = parse_body_proportions(&json, 1.8).unwrap();
            assert_eq!(imported.eye, Some((1.61, EyeHeightSource::Manual)));
            assert_eq!(imported.standing, Some(1.75));
            close(imported.bones["UPPER_LEG"], 0.477);
            let bundle = crate::parse_official_json_file("wearer.json", &json).unwrap();
            let user = &bundle.user_profiles["wearer"];
            assert_eq!(user.standing_height, Some(1.75));
            assert_eq!(user.user_height, 1.61);
            assert_eq!(user.eye_height_source, EyeHeightSource::Manual);
        }
    }

    #[test]
    fn proportions_v21_export_preserves_representable_geometry_and_neutralizes_offsets() {
        let raw = r#"{"eyeHeightMetres":1.7,"bones":{"UPPER_CHEST":0.08,"LOWER_CHEST":0.13,"UPPER_WAIST":0.1,"LOWER_WAIST":0.14,"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08,"HAND":0.09}}"#;
        let current = export_body_proportions(raw, BodyProportionsFormat::Current).unwrap();
        let before = parse_body_proportions(&current, 0.0).unwrap();
        let exported = export_body_proportions(raw, BodyProportionsFormat::LegacyV21).unwrap();
        let after = parse_body_proportions(&exported, 0.0).unwrap();
        close(after.bones["UPPER_CHEST"], 0.08);
        close(after.bones["LOWER_CHEST"], 0.13);
        close(
            after.bones["UPPER_WAIST"] + after.bones["LOWER_WAIST"],
            0.24,
        );
        close(
            after.bones["LOWER_LEG"] + after.bones["FOOT_DISTANCE"],
            0.48,
        );
        close(
            legacy_eye_height(&after.bones).unwrap() + after.bones["FOOT_DISTANCE"],
            legacy_eye_height(&before.bones).unwrap() + before.bones["FOOT_DISTANCE"],
        );
        let mut props = SkeletonProportions::for_eye_height(Metres(1.7));
        props.hand = after.bones["HAND"];
        assert_eq!(props.tail_offset(Bone::LeftHand).0, [0.0, -0.09, 0.0]);
        let output = codec::parse_json(&exported).unwrap();
        for part in output.as_object().unwrap()["skeletonParts"]
            .as_array()
            .unwrap()
        {
            let row = part.as_object().unwrap();
            if [
                "HEAD",
                "HAND_Z",
                "CHEST_OFFSET",
                "HIP_OFFSET",
                "SKELETON_OFFSET",
                "ELBOW_OFFSET",
            ]
            .contains(&row["bone"].as_str().unwrap())
            {
                close(row["value"].as_f32().unwrap(), 0.0);
            }
        }
    }

    #[test]
    fn proportions_invalid_documents_values_and_ids_remain_errors() {
        for raw in [
            "not json",
            "[]",
            "{}",
            r#"{"version":3,"bones":{"NECK":0.1}}"#,
            r#"{"version":"1","bones":{"NECK":0.1}}"#,
            r#"{"bones":[]}"#,
            r#"{"proportions":[]}"#,
            r#"{"skeletonParts":{}}"#,
            r#"{"skeletonParts":[null]}"#,
            r#"{"skeletonParts":[{"bone":"HEAD","value":"NaN"},{"bone":"NECK","value":0.1}]}"#,
            r#"{"skeletonParts":[{"bone":"NOT_A_BONE","value":0.1}]}"#,
            r#"{"skeletonParts":[{"bone":99,"value":0.1}]}"#,
            r#"{"skeletonParts":[{"bone":1.5,"value":0.1}]}"#,
            r#"{"skeletonParts":[{"bone":"NECK"}]}"#,
            r#"{"bones":{"NECK":-0.1}}"#,
            r#"{"bones":{"FOOT_SHIFT":0.6}}"#,
            r#"{"bones":{"NECK":"Infinity"}}"#,
            r#"{"bones":{"NECK":1e50}}"#,
            r#"{"eyeHeightMetres":0,"bones":{"NECK":0.1}}"#,
            r#"{"version":2,"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"NECK","value":0.1}]}"#,
        ] {
            assert!(parse_body_proportions(raw, 0.0).is_err(), "accepted {raw}");
        }
    }

    #[test]
    fn proportions_v21_clamps_negative_shoulders_distance_and_tiny_float_noise() {
        let imported = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"NECK","value":-1.49e-8},
                {"bone":"CHEST","value":-5e-5},
                {"bone":"HIP","value":-1e-4},
                {"bone":"FOOT_SHIFT","value":-0.05},
                {"bone":"SHOULDERS_DISTANCE","value":-0.04}
            ]}"#,
            1.7,
        )
        .unwrap();
        assert!(imported.legacy);
        close(imported.bones["NECK"], 0.0);
        close(imported.bones["LOWER_CHEST"], 0.0);
        close(imported.bones["HIP"], 0.0);
        close(imported.bones["FOOT_SHIFT"], -0.05);
        close(imported.bones["SHOULDERS_DISTANCE"], 0.0);
        assert!(imported.bones["SHOULDERS_DISTANCE"].is_sign_positive());
        assert!(imported.bones["NECK"].is_sign_positive());

        let at_limit = parse_body_proportions(
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"SHOULDERS_DISTANCE","value":-0.5}]}"#,
            1.7,
        )
        .unwrap();
        close(at_limit.bones["SHOULDERS_DISTANCE"], 0.0);

        for rejected in [
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"SHOULDERS_DISTANCE","value":-0.51}]}"#,
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"NECK","value":-0.001}]}"#,
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"WAIST","value":-0.1}]}"#,
            r#"{"bones":{"SHOULDERS_DISTANCE":-0.04}}"#,
            r#"{"bones":{"NECK":-5e-5}}"#,
        ] {
            assert!(
                parse_body_proportions(rejected, 1.7).is_err(),
                "accepted {rejected}"
            );
        }
    }

    #[test]
    fn proportions_version_field_tolerates_null_zero_and_integer_floats() {
        for raw in [
            r#"{"version":null,"bones":{"LOWER_LEG":0.4}}"#,
            r#"{"version":0,"bones":{"LOWER_LEG":0.4}}"#,
            r#"{"version":0.0,"bones":{"LOWER_LEG":0.4}}"#,
            r#"{"version":1.0,"bones":{"LOWER_LEG":0.4}}"#,
        ] {
            let imported = parse_body_proportions(raw, 1.7).unwrap();
            assert!(imported.legacy, "expected v1 split for {raw}");
            close(imported.bones["FOOT_DISTANCE"], 0.044 * 1.7);
            close(
                imported.bones["LOWER_LEG"] + imported.bones["FOOT_DISTANCE"],
                0.4,
            );
        }

        let v2_float =
            parse_body_proportions(r#"{"version":2.0,"bones":{"LOWER_LEG":0.4}}"#, 1.7).unwrap();
        assert!(!v2_float.legacy);
        close(v2_float.bones["LOWER_LEG"], 0.4);
        assert!(!v2_float.bones.contains_key("FOOT_DISTANCE"));

        for rejected in [
            r#"{"version":1.5,"bones":{"NECK":0.1}}"#,
            r#"{"version":3.0,"bones":{"NECK":0.1}}"#,
            r#"{"version":-1,"bones":{"NECK":0.1}}"#,
            r#"{"version":true,"bones":{"NECK":0.1}}"#,
            r#"{"version":2.0,"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"NECK","value":0.1}]}"#,
        ] {
            assert!(
                parse_body_proportions(rejected, 1.7).is_err(),
                "accepted {rejected}"
            );
        }
    }

    #[test]
    fn proportions_v21_mixed_bones_torso_and_null_offsets() {
        let mixed = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":null},
                {"bone":"CHEST_OFFSET","value":null},
                {"bone":"HIP_OFFSET","value":null},
                {"bone":"SKELETON_OFFSET","value":null},
                {"bone":"ELBOW_OFFSET","value":null},
                {"bone":"HAND_Y","value":null},
                {"bone":"HAND_Z","value":null},
                {"bone":" lower_chest ","value":0.14},
                {"bone":"upper_waist","value":0.11},
                {"bone":"LOWER_WAIST","value":0.12},
                {"bone":"hand","value":0.085},
                {"bone":"LOWER_LEG","value":0.39},
                {"bone":"foot_distance","value":0.075}
            ]}"#,
            1.7,
        )
        .unwrap();
        assert!(mixed.legacy);
        close(mixed.bones["LOWER_CHEST"], 0.14);
        close(mixed.bones["UPPER_WAIST"], 0.11);
        close(mixed.bones["LOWER_WAIST"], 0.12);
        close(mixed.bones["HAND"], 0.085);
        close(mixed.bones["LOWER_LEG"], 0.39);
        close(mixed.bones["FOOT_DISTANCE"], 0.075);
        assert!(!mixed.bones.contains_key("HEAD"));

        let explicit_wins = parse_body_proportions(
            r#"{"skeletonParts":[
                {"bone":"CHEST","value":0.20},
                {"bone":"LOWER_CHEST","value":0.14},
                {"bone":"WAIST","value":0.30},
                {"bone":"UPPER_WAIST","value":0.11},
                {"bone":"LOWER_WAIST","value":0.12},
                {"bone":"HAND_Y","value":0.05},
                {"bone":"HAND_Z","value":0.0},
                {"bone":"HAND","value":0.09}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(explicit_wins.bones["LOWER_CHEST"], 0.14);
        close(explicit_wins.bones["UPPER_WAIST"], 0.11);
        close(explicit_wins.bones["LOWER_WAIST"], 0.12);
        close(explicit_wins.bones["HAND"], 0.09);

        let torso_only = parse_body_proportions(
            r#"{"skeletonParts":[{"bone":"TORSO","value":0.596},{"bone":"NECK","value":0.1}]}"#,
            1.7,
        )
        .unwrap();
        assert!(torso_only.legacy);
        let d = SkeletonProportions::DEFAULT;
        close(torso_only.bones["UPPER_CHEST"], d.upper_chest);
        close(torso_only.bones["LOWER_CHEST"], d.lower_chest);
        close(torso_only.bones["UPPER_WAIST"], d.upper_waist);
        close(torso_only.bones["LOWER_WAIST"], d.lower_waist);
        close(torso_only.bones["HIP"], d.hip);
        assert!(!torso_only.bones.contains_key("TORSO"));

        let torso_with_hip = parse_body_proportions(
            r#"{"skeletonParts":[{"bone":"torso","value":0.56},{"bone":"HIP","value":0.04}]}"#,
            1.7,
        )
        .unwrap();
        close(torso_with_hip.bones["HIP"], 0.04);
        let torso_sum = torso_with_hip.bones["UPPER_CHEST"]
            + torso_with_hip.bones["LOWER_CHEST"]
            + torso_with_hip.bones["UPPER_WAIST"]
            + torso_with_hip.bones["LOWER_WAIST"]
            + torso_with_hip.bones["HIP"];
        close(torso_sum, 0.56);

        let torso_dropped = parse_body_proportions(
            r#"{"skeletonParts":[
                {"bone":"TORSO","value":0.80},
                {"bone":"CHEST","value":0.13},
                {"bone":"WAIST","value":0.22}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(torso_dropped.bones["LOWER_CHEST"], 0.13);
        close(torso_dropped.bones["UPPER_WAIST"], 0.11);
        close(torso_dropped.bones["LOWER_WAIST"], 0.11);
        assert!(!torso_dropped.bones.contains_key("UPPER_CHEST"));
        assert!(!torso_dropped.bones.contains_key("HIP"));
        assert!(!torso_dropped.bones.contains_key("TORSO"));

        for rejected in [
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"NECK","value":null}]}"#,
            r#"{"skeletonParts":[{"bone":"HEAD","value":null}]}"#,
            r#"{"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"NOT_A_BONE","value":0.1}]}"#,
        ] {
            assert!(
                parse_body_proportions(rejected, 1.7).is_err(),
                "accepted {rejected}"
            );
        }
    }

    #[test]
    fn proportions_v21_keys_in_bones_proportions_and_flat_objects() {
        for raw in [
            r#"{"version":1,"bones":{"HEAD":null,"CHEST":0.13,"WAIST":0.22,"SHOULDERS_DISTANCE":-0.03,"HAND_Y":0.08,"HAND_Z":0}}"#,
            r#"{"version":null,"proportions":{"HEAD":null,"CHEST":0.13,"WAIST":0.22,"SHOULDERS_DISTANCE":-0.03,"HAND_Y":0.08,"HAND_Z":0}}"#,
            r#"{"HEAD":null,"CHEST":0.13,"WAIST":0.22,"SHOULDERS_DISTANCE":-0.03,"HAND_Y":0.08,"HAND_Z":0}"#,
        ] {
            let imported = parse_body_proportions(raw, 1.7).unwrap();
            assert!(imported.legacy, "expected legacy for {raw}");
            close(imported.bones["LOWER_CHEST"], 0.13);
            close(imported.bones["UPPER_WAIST"], 0.11);
            close(imported.bones["LOWER_WAIST"], 0.11);
            close(imported.bones["SHOULDERS_DISTANCE"], 0.0);
            close(imported.bones["HAND"], 0.08);
            assert!(!imported.bones.contains_key("HEAD"));
            assert!(!imported.bones.contains_key("CHEST"));
            assert!(!imported.bones.contains_key("WAIST"));
        }

        let current_proportions = parse_body_proportions(
            r#"{"version":2,"proportions":{"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08}}"#,
            1.7,
        )
        .unwrap();
        assert!(!current_proportions.legacy);
        close(current_proportions.bones["LOWER_LEG"], 0.4);
        close(current_proportions.bones["FOOT_DISTANCE"], 0.08);

        for rejected in [
            r#"{"version":2,"bones":{"CHEST":0.13,"NECK":0.1}}"#,
            r#"{"version":2,"proportions":{"WAIST":0.22,"NECK":0.1}}"#,
            r#"{"version":2,"TORSO":0.56}"#,
        ] {
            assert!(
                parse_body_proportions(rejected, 1.7).is_err(),
                "accepted {rejected}"
            );
        }
    }

    #[test]
    fn proportions_v21_foot_length_stub_guard_upgrades_default_and_preserves_custom() {
        let upgraded = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"LOWER_LEG","value":0.45},
                {"bone":"FOOT_LENGTH","value":0.05}
            ]}"#,
            1.7,
        )
        .unwrap();
        assert!(upgraded.legacy);
        close(upgraded.bones["FOOT_DISTANCE"], 0.044 * 1.7);
        close(
            upgraded.bones["FOOT_LENGTH"],
            SkeletonProportions::for_eye_height(Metres(1.7)).foot_length,
        );

        let custom_long = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"LOWER_LEG","value":0.45},
                {"bone":"FOOT_LENGTH","value":0.12}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(custom_long.bones["FOOT_LENGTH"], 0.12);

        let custom_short = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"LOWER_LEG","value":0.45},
                {"bone":"FOOT_LENGTH","value":0.06}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(custom_short.bones["FOOT_LENGTH"], 0.06);

        let not_steeper_than_ankle = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"LOWER_LEG","value":0.12},
                {"bone":"FOOT_LENGTH","value":0.05}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(not_steeper_than_ankle.bones["FOOT_DISTANCE"], 0.02);
        close(not_steeper_than_ankle.bones["FOOT_LENGTH"], 0.05);

        let explicit_ankle = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[
                {"bone":"HEAD","value":0.1},
                {"bone":"LOWER_LEG","value":0.38},
                {"bone":"FOOT_DISTANCE","value":0.075},
                {"bone":"FOOT_LENGTH","value":0.05}
            ]}"#,
            1.7,
        )
        .unwrap();
        close(explicit_ankle.bones["FOOT_LENGTH"], 0.05);

        let non_v21 = parse_body_proportions(
            r#"{"version":1,"bones":{"LOWER_LEG":0.45,"FOOT_LENGTH":0.05}}"#,
            1.7,
        )
        .unwrap();
        close(non_v21.bones["FOOT_LENGTH"], 0.05);

        let absent_foot_length = parse_body_proportions(
            r#"{"version":1,"skeletonParts":[{"bone":"HEAD","value":0.1},{"bone":"LOWER_LEG","value":0.45}]}"#,
            1.7,
        )
        .unwrap();
        assert!(!absent_foot_length.bones.contains_key("FOOT_LENGTH"));
    }
}
