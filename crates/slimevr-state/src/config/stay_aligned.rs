use std::collections::BTreeMap;

use crate::codec::{Object, Value};

use super::error::ConfigError;
use super::json::{float, get_bool, get_float, object};

/// A recorded Stay Aligned pose in a user profile.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct StayAlignedPoseConfig {
    pub recorded: bool,
    pub enabled: bool,
    pub upper_leg_angle_in_deg: f32,
    pub lower_leg_angle_in_deg: f32,
    pub foot_angle_in_deg: f32,
}

pub(super) fn parse_poses(
    raw_poses: Object,
) -> Result<BTreeMap<String, StayAlignedPoseConfig>, ConfigError> {
    let mut poses = BTreeMap::new();
    for (name, value) in raw_poses {
        let fields = value
            .as_object()
            .ok_or_else(|| ConfigError::schema("invalid relaxed pose"))?;
        poses.insert(
            name,
            StayAlignedPoseConfig {
                recorded: get_bool(fields, "recorded", false)?,
                enabled: get_bool(fields, "enabled", false)?,
                upper_leg_angle_in_deg: get_float(fields, "upperLegAngleInDeg", 0.0)?,
                lower_leg_angle_in_deg: get_float(fields, "lowerLegAngleInDeg", 0.0)?,
                foot_angle_in_deg: get_float(fields, "footAngleInDeg", 0.0)?,
            },
        );
    }
    Ok(poses)
}

pub(super) fn encode_poses(
    poses: &BTreeMap<String, StayAlignedPoseConfig>,
) -> Result<Object, ConfigError> {
    poses
        .iter()
        .map(|(name, pose)| {
            Ok((
                name.clone(),
                Value::Object(object([
                    ("recorded", pose.recorded.into()),
                    ("enabled", pose.enabled.into()),
                    ("upperLegAngleInDeg", float(pose.upper_leg_angle_in_deg)?),
                    ("lowerLegAngleInDeg", float(pose.lower_leg_angle_in_deg)?),
                    ("footAngleInDeg", float(pose.foot_angle_in_deg)?),
                ])),
            ))
        })
        .collect()
}
