use slimevr_domain::Bone;

use crate::codec::{self, Object, Value};

use super::error::ConfigError;

// SolarXR BodyPart wire IDs, not the solver's topological index.
const BODY_PART_NAMES: [&str; 62] = [
    "NONE",
    "HEAD",
    "NECK",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "LEFT_UPPER_LEG",
    "RIGHT_UPPER_LEG",
    "LEFT_LOWER_LEG",
    "RIGHT_LOWER_LEG",
    "LEFT_FOOT",
    "RIGHT_FOOT",
    "LEFT_UPPER_ARM",
    "RIGHT_UPPER_ARM",
    "LEFT_LOWER_ARM",
    "RIGHT_LOWER_ARM",
    "LEFT_HAND",
    "RIGHT_HAND",
    "LEFT_SHOULDER",
    "RIGHT_SHOULDER",
    "LEFT_THUMB_METACARPAL",
    "LEFT_THUMB_PROXIMAL",
    "LEFT_THUMB_DISTAL",
    "LEFT_INDEX_PROXIMAL",
    "LEFT_INDEX_INTERMEDIATE",
    "LEFT_INDEX_DISTAL",
    "LEFT_MIDDLE_PROXIMAL",
    "LEFT_MIDDLE_INTERMEDIATE",
    "LEFT_MIDDLE_DISTAL",
    "LEFT_RING_PROXIMAL",
    "LEFT_RING_INTERMEDIATE",
    "LEFT_RING_DISTAL",
    "LEFT_LITTLE_PROXIMAL",
    "LEFT_LITTLE_INTERMEDIATE",
    "LEFT_LITTLE_DISTAL",
    "RIGHT_THUMB_METACARPAL",
    "RIGHT_THUMB_PROXIMAL",
    "RIGHT_THUMB_DISTAL",
    "RIGHT_INDEX_PROXIMAL",
    "RIGHT_INDEX_INTERMEDIATE",
    "RIGHT_INDEX_DISTAL",
    "RIGHT_MIDDLE_PROXIMAL",
    "RIGHT_MIDDLE_INTERMEDIATE",
    "RIGHT_MIDDLE_DISTAL",
    "RIGHT_RING_PROXIMAL",
    "RIGHT_RING_INTERMEDIATE",
    "RIGHT_RING_DISTAL",
    "RIGHT_LITTLE_PROXIMAL",
    "RIGHT_LITTLE_INTERMEDIATE",
    "RIGHT_LITTLE_DISTAL",
    "LEFT_BIG_TOE",
    "LEFT_INDEX_TOE",
    "LEFT_MIDDLE_TOE",
    "LEFT_RING_TOE",
    "LEFT_LITTLE_TOE",
    "RIGHT_BIG_TOE",
    "RIGHT_INDEX_TOE",
    "RIGHT_MIDDLE_TOE",
    "RIGHT_RING_TOE",
    "RIGHT_LITTLE_TOE",
];

pub(crate) fn bone_name(bone: Bone) -> &'static str {
    BODY_PART_NAMES[usize::from(bone.solarxr_body_part_id())]
}

pub(crate) fn parse_bone(name: &str) -> Option<Bone> {
    let index = BODY_PART_NAMES.iter().position(|&value| value == name)?;
    Bone::from_solarxr_body_part_id(u8::try_from(index).ok()?)
}

pub(super) fn parse_object(raw: &str) -> Result<Object, ConfigError> {
    match codec::parse_json(raw)? {
        Value::Object(fields) => Ok(fields),
        _ => Err(ConfigError::schema("expected a JSON object")),
    }
}

pub(super) fn encode_object(fields: Object) -> String {
    codec::encode_object(&fields)
}

pub(super) fn object<const N: usize>(fields: [(&str, Value); N]) -> Object {
    fields
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

pub(super) fn take_object(fields: &mut Object, key: &'static str) -> Result<Object, ConfigError> {
    match fields.remove(key) {
        None => Ok(Object::new()),
        Some(Value::Object(fields)) => Ok(fields),
        _ => Err(ConfigError::schema(key)),
    }
}

pub(super) fn read_version(fields: &mut Object, current: i32) -> Result<i32, ConfigError> {
    match fields.remove("version") {
        None => Ok(current),
        Some(value) => value
            .as_i32()
            .filter(|&version| version >= 0)
            .map(|version| version.max(current))
            .ok_or_else(|| ConfigError::schema("invalid version")),
    }
}

pub(super) fn read_string(
    fields: &mut Object,
    key: &'static str,
    target: &mut String,
) -> Result<(), ConfigError> {
    match fields.remove(key) {
        None => Ok(()),
        Some(Value::String(value)) => {
            *target = value;
            Ok(())
        }
        _ => Err(ConfigError::schema(key)),
    }
}

pub(super) fn string_array(value: &Value) -> Result<&[Value], ConfigError> {
    let array = value
        .as_array()
        .ok_or_else(|| ConfigError::schema("expected a string array"))?;
    if array.iter().any(|item| item.as_str().is_none()) {
        return Err(ConfigError::schema("expected a string array item"));
    }
    Ok(array)
}

pub(super) fn get_float(
    fields: &Object,
    key: &'static str,
    default: f32,
) -> Result<f32, ConfigError> {
    fields.get(key).map_or(Ok(default), |value| {
        value.as_f32().ok_or_else(|| ConfigError::schema(key))
    })
}

pub(super) fn get_bool(
    fields: &Object,
    key: &'static str,
    default: bool,
) -> Result<bool, ConfigError> {
    fields.get(key).map_or(Ok(default), |value| {
        value.as_bool().ok_or_else(|| ConfigError::schema(key))
    })
}

pub(super) fn get_opt<'a, T>(
    fields: &'a Object,
    key: &'static str,
    from_value: impl FnOnce(&'a Value) -> Option<T>,
) -> Result<Option<T>, ConfigError> {
    match fields.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => from_value(value)
            .map(Some)
            .ok_or_else(|| ConfigError::schema(key)),
    }
}

pub(super) fn optional_string(value: Option<&str>) -> Value {
    value.map_or(Value::Null, Value::from)
}

pub(crate) fn float(value: f32) -> Result<Value, ConfigError> {
    if !value.is_finite() {
        return Err(ConfigError::schema("non-finite number"));
    }
    Ok(Value::Number(value.to_string()))
}

pub(super) fn coordinates<const N: usize>(
    value: &Value,
    axes: [&'static str; N],
) -> Result<[f32; N], ConfigError> {
    let fields = value
        .as_object()
        .ok_or_else(|| ConfigError::schema("expected a coordinate object"))?;
    let mut result = [0.0; N];
    for (index, axis) in axes.into_iter().enumerate() {
        result[index] = fields
            .get(axis)
            .and_then(Value::as_f32)
            .ok_or_else(|| ConfigError::schema("invalid coordinate"))?;
    }
    Ok(result)
}

pub(super) fn vector<const N: usize>(
    axes: [&str; N],
    values: [f32; N],
) -> Result<Value, ConfigError> {
    axes.into_iter()
        .zip(values)
        .map(|(axis, value)| Ok((axis.to_owned(), float(value)?)))
        .collect::<Result<Object, ConfigError>>()
        .map(Value::Object)
}
