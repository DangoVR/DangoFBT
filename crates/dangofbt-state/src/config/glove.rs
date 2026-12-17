use std::collections::BTreeMap;

use dangofbt_domain::{Bone, BoneRegion, BoneSpace, HardwareTrackerId, Rotation};

use super::error::ConfigError;
use super::json::{bone_name, coordinates, object, parse_bone, vector};
use crate::codec::{Object, Value};

const XYZW: [&str; 4] = ["x", "y", "z", "w"];

#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct GloveConfig {
    pub wrist: HardwareTrackerId,
    pub tracker: HardwareTrackerId,
    pub open: Rotation<BoneSpace, BoneSpace>,
    pub fist: Rotation<BoneSpace, BoneSpace>,
}

pub(super) fn parse(fields: Object) -> Result<BTreeMap<Bone, GloveConfig>, ConfigError> {
    fields
        .into_iter()
        .map(|(name, value)| {
            let bone = parse_bone(&name)
                .filter(|bone| {
                    matches!(bone.region(), BoneRegion::LeftHand | BoneRegion::RightHand)
                        && !matches!(bone, Bone::LeftHand | Bone::RightHand)
                })
                .ok_or_else(|| ConfigError::schema("invalid glove segment"))?;
            let fields = value
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid glove calibration"))?;
            let id = |key: &'static str| {
                fields
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| ConfigError::schema(key))
            };
            let pose = |key: &'static str| {
                let q = coordinates(
                    fields.get(key).ok_or_else(|| ConfigError::schema(key))?,
                    XYZW,
                )?;
                if q.iter().map(|x| x * x).sum::<f32>() <= f32::EPSILON {
                    return Err(ConfigError::schema(key));
                }
                Rotation::try_from_xyzw(q).map_err(|_| ConfigError::schema(key))
            };
            Ok((
                bone,
                GloveConfig {
                    wrist: id("wrist")?,
                    tracker: id("tracker")?,
                    open: pose("open")?,
                    fist: pose("fist")?,
                },
            ))
        })
        .collect()
}

pub(super) fn encode(glove: &BTreeMap<Bone, GloveConfig>) -> Result<Value, ConfigError> {
    glove
        .iter()
        .map(|(&bone, entry)| {
            Ok((
                bone_name(bone).to_owned(),
                Value::Object(object([
                    ("wrist", Value::String(entry.wrist.to_string())),
                    ("tracker", Value::String(entry.tracker.to_string())),
                    ("open", vector(XYZW, entry.open.xyzw())?),
                    ("fist", vector(XYZW, entry.fist.xyzw())?),
                ])),
            ))
        })
        .collect::<Result<Object, _>>()
        .map(Value::Object)
}
