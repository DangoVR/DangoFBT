//! Body-proportion interchange for classic SlimeVR, the rewrite, and native ankle geometry.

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
const V21_ONLY_BONES: [&str; 9] = [
    "HEAD",
    "CHEST",
    "CHEST_OFFSET",
    "WAIST",
    "HIP_OFFSET",
    "SKELETON_OFFSET",
    "HAND_Y",
    "HAND_Z",
    "ELBOW_OFFSET",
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
                        .is_some_and(|name| V21_ONLY_BONES.contains(&name))
                        || bone.as_i32().is_some_and(|id| id > 16)
                })
        });
        if v21 && version >= 2 {
            return Err(ConfigError::schema(
                "legacy measurements in a current proportions file",
            ));
        }
        // Ambiguous v1 numeric subsets retain the supported rewrite-ID interpretation.
        let names: &[&str] = if v21 { &V21_BONES } else { &CURRENT_BONES };
        for part in parts {
            let row = part
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid skeletonParts entry"))?;
            let bone = row
                .get("bone")
                .ok_or_else(|| ConfigError::schema("missing skeleton bone"))?;
            if bone.as_str() == Some("NONE") || bone.as_i32() == Some(0) {
                continue;
            }
            let name = bone.as_str().or_else(|| {
                usize::try_from(bone.as_i32()?)
                    .ok()
                    .and_then(|id| names.get(id).copied())
            });
            let name = name
                .filter(|name| names.contains(name) || *name == "FOOT_DISTANCE")
                .ok_or_else(|| ConfigError::schema("unknown skeleton bone"))?;
            let value = row
                .get("value")
                .ok_or_else(|| ConfigError::schema("missing bone proportion"))?;
            insert_bone(&mut bones, name, value, v21)?;
        }
    } else if let Some(values) = root.get("bones") {
        let values = values
            .as_object()
            .ok_or_else(|| ConfigError::schema("bones must be an object"))?;
        for (name, value) in values {
            if is_current_bone(name) {
                insert_bone(&mut bones, name, value, false)?;
            }
        }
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
            insert_bone(&mut bones, name, value, false)?;
        }
    } else {
        for (name, value) in root {
            if is_current_bone(name) {
                insert_bone(&mut bones, name, value, false)?;
            }
        }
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
    }
    let source = config::parse_eye_source(root)?;
    Ok(BodyProportionsImport {
        eye: root
            .contains_key("eyeHeightMetres")
            .then_some((eye_height, source)),
        standing: config::parse_standing_height(root)?,
        bones,
        legacy: v21 || split_ankle,
    })
}

fn export_version(root: &Object) -> Result<i32, ConfigError> {
    root.get("version").map_or(Ok(1), |value| {
        value
            .as_i32()
            .filter(|version| (1..=2).contains(version))
            .ok_or_else(|| ConfigError::schema("unsupported body proportions version"))
    })
}

fn file_eye_height(root: &Object, fallback: f32) -> Result<f32, ConfigError> {
    root.get("eyeHeightMetres").map_or_else(
        || {
            Ok(if fallback.is_finite() && fallback >= MIN_USER_HEIGHT {
                fallback
            } else {
                LEGACY_USER_HEIGHT
            })
        },
        |value| {
            number(value)
                .filter(|height| *height >= MIN_USER_HEIGHT)
                .ok_or_else(|| ConfigError::schema("invalid eye height"))
        },
    )
}

fn number(value: &Value) -> Option<f32> {
    value
        .as_f32()
        .or_else(|| value.as_str()?.trim().parse().ok())
        .filter(|value| value.is_finite())
}

pub(crate) fn is_current_bone(name: &str) -> bool {
    CURRENT_BONES.contains(&name) || name == "FOOT_DISTANCE"
}

fn insert_bone(
    bones: &mut BTreeMap<String, f32>,
    name: &str,
    value: &Value,
    v21: bool,
) -> Result<(), ConfigError> {
    let names: &[&str] = if v21 { &V21_BONES } else { &CURRENT_BONES };
    if !names.contains(&name) && name != "FOOT_DISTANCE" {
        return Err(ConfigError::schema("unknown skeleton bone"));
    }
    let value = number(value).ok_or_else(|| ConfigError::schema("invalid bone proportion"))?;
    validate_value(name, value, v21)?;
    if name != "NONE" {
        bones.insert(name.to_owned(), value);
    }
    Ok(())
}

fn validate_value(name: &str, value: f32, v21: bool) -> Result<(), ConfigError> {
    let range = if name == "FOOT_SHIFT" {
        -0.5..=0.5
    } else if v21 && V21_ONLY_BONES.contains(&name) && name != "CHEST" && name != "WAIST" {
        -2.5..=2.5
    } else {
        0.0..=2.5
    };
    if !range.contains(&value) {
        return Err(ConfigError::schema("bone proportion out of range"));
    }
    Ok(())
}

fn convert_v21_bones(bones: &mut BTreeMap<String, f32>) {
    // v21 SkeletonConfigManager.computeNodeOffset: CHEST is below UPPER_CHEST, not a total.
    if let Some(chest) = bones.remove("CHEST") {
        bones.insert("LOWER_CHEST".to_owned(), chest);
    }
    if let Some(waist) = bones.remove("WAIST") {
        bones.insert("UPPER_WAIST".to_owned(), waist * 0.5);
        bones.insert("LOWER_WAIST".to_owned(), waist * 0.5);
    }
    let hand_y = bones.remove("HAND_Y");
    let hand_z = bones.remove("HAND_Z");
    if hand_z == Some(0.0)
        && let Some(hand) = hand_y.filter(|value| *value >= 0.0)
    {
        bones.insert("HAND".to_owned(), hand);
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
}
