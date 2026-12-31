//! Pure serde wire types shared by `dangofbt-native`, `dangofbt-viewport-nshm`,
//! and `dangofbt-steamvr-nshm`.

use dangofbt_domain::{
    AnkleOffsetMode, BindingOffset, Bone, ChestOutputAnchor, GAME_OFFSET_BONES, GameOffsets,
    HipOutputAnchor, Metres,
};
use serde::{Deserialize, Serialize};

// Wire types mirror `src/store/types.ts`, not the persistence or SolarXR encodings.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Bone")]
enum BoneDef {
    Head,
    Neck,
    UpperChest,
    LowerChest,
    UpperWaist,
    LowerWaist,
    Hip,
    LeftUpperLeg,
    LeftLowerLeg,
    LeftFoot,
    RightUpperLeg,
    RightLowerLeg,
    RightFoot,
    LeftShoulder,
    LeftUpperArm,
    LeftLowerArm,
    LeftHand,
    RightShoulder,
    RightUpperArm,
    RightLowerArm,
    RightHand,
    LeftThumbMetacarpal,
    LeftThumbProximal,
    LeftThumbDistal,
    LeftIndexProximal,
    LeftIndexIntermediate,
    LeftIndexDistal,
    LeftMiddleProximal,
    LeftMiddleIntermediate,
    LeftMiddleDistal,
    LeftRingProximal,
    LeftRingIntermediate,
    LeftRingDistal,
    LeftLittleProximal,
    LeftLittleIntermediate,
    LeftLittleDistal,
    RightThumbMetacarpal,
    RightThumbProximal,
    RightThumbDistal,
    RightIndexProximal,
    RightIndexIntermediate,
    RightIndexDistal,
    RightMiddleProximal,
    RightMiddleIntermediate,
    RightMiddleDistal,
    RightRingProximal,
    RightRingIntermediate,
    RightRingDistal,
    RightLittleProximal,
    RightLittleIntermediate,
    RightLittleDistal,
    LeftBigToe,
    LeftIndexToe,
    LeftMiddleToe,
    LeftRingToe,
    LeftLittleToe,
    RightBigToe,
    RightIndexToe,
    RightMiddleToe,
    RightRingToe,
    RightLittleToe,
}

/// Serde wire wrapper around [`Bone`] matching `src/store/types.ts` PascalCase names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WireBone(#[serde(with = "BoneDef")] pub Bone);

/// # Errors
/// Accepts only `legs`, `pelvis`, `waist` or an integer percentage in `0..=100`.
pub fn hip_anchor<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<HipOutputAnchor, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Anchor {
        Preset(String),
        Percent(u8),
    }
    match Anchor::deserialize(deserializer)? {
        Anchor::Preset(name) => HipOutputAnchor::parse(&name),
        Anchor::Percent(percent) => HipOutputAnchor::from_percent(percent),
    }
    .ok_or_else(|| serde::de::Error::custom("invalid hip anchor"))
}

/// # Errors
/// Rejects anything other than `upper`, `center` or `lower`.
pub fn chest_anchor<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<ChestOutputAnchor, D::Error> {
    ChestOutputAnchor::parse(&String::deserialize(deserializer)?)
        .ok_or_else(|| serde::de::Error::custom("invalid chest anchor"))
}

/// # Errors
/// Rejects anything other than `skeleton` or `tracker`.
pub fn ankle_mode<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<AnkleOffsetMode, D::Error> {
    AnkleOffsetMode::parse(&String::deserialize(deserializer)?)
        .ok_or_else(|| serde::de::Error::custom("invalid ankle mode"))
}

/// Deserializes centimetre game binding offsets into domain metres, enforcing [`GameOffsets::LIMIT_CM`].
///
/// # Errors
/// Returns a deserialization error if the array length mismatches or any coordinate exceeds `LIMIT_CM`.
pub fn game_points_cm<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<[BindingOffset; GAME_OFFSET_BONES.len()], D::Error> {
    #[derive(Deserialize)]
    struct OffsetCm {
        up: f32,
        forward: f32,
    }
    let points = <[OffsetCm; GAME_OFFSET_BONES.len()]>::deserialize(deserializer)?;
    let limit = GameOffsets::LIMIT_CM;
    if points.iter().any(|p| {
        !p.up.is_finite() || !p.forward.is_finite() || p.up.abs() > limit || p.forward.abs() > limit
    }) {
        return Err(serde::de::Error::custom("invalid game point offset"));
    }
    Ok(points.map(|point| BindingOffset {
        up: Metres(point.up / 100.0),
        forward: Metres(point.forward / 100.0),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Wrapper {
        #[serde(deserialize_with = "game_points_cm")]
        points: [BindingOffset; GAME_OFFSET_BONES.len()],
    }

    #[test]
    fn wire_bone_round_trips_pascal_case_names() {
        let json = serde_json::to_value(WireBone(Bone::LeftLowerLeg)).unwrap();
        assert_eq!(json, serde_json::json!("LeftLowerLeg"));
        let decoded: WireBone = serde_json::from_value(json).unwrap();
        assert_eq!(decoded.0, Bone::LeftLowerLeg);
    }

    #[test]
    fn hip_percentages_preserve_presets_and_reject_non_integer_inputs() {
        for (percent, preset) in [(0, "legs"), (50, "pelvis"), (100, "waist")] {
            assert_eq!(
                hip_anchor(serde_json::json!(percent)).unwrap(),
                hip_anchor(serde_json::json!(preset)).unwrap()
            );
        }
        assert_eq!(hip_anchor(serde_json::json!(49)).unwrap().percent(), 49);
        for invalid in serde_json::json!([-1, 101, 12.5, "25", "custom"])
            .as_array()
            .unwrap()
        {
            assert!(hip_anchor(invalid).is_err());
        }
    }

    #[test]
    fn game_points_cm_converts_valid_values_and_rejects_out_of_range() {
        let valid: Vec<_> = (0..GAME_OFFSET_BONES.len())
            .map(|i| serde_json::json!({ "up": i as f32, "forward": -1.5 }))
            .collect();
        let parsed: Wrapper = serde_json::from_value(serde_json::json!({ "points": valid }))
            .expect("valid offsets deserialize");
        assert!((parsed.points[1].up.0 - 0.01).abs() < 1e-6);
        assert!((parsed.points[0].forward.0 - (-0.015)).abs() < 1e-6);

        let mut invalid =
            vec![serde_json::json!({ "up": 0.0, "forward": 0.0 }); GAME_OFFSET_BONES.len()];
        invalid[0] = serde_json::json!({ "up": GameOffsets::LIMIT_CM + 1.0, "forward": 0.0 });
        assert!(
            serde_json::from_value::<Wrapper>(serde_json::json!({ "points": invalid })).is_err()
        );
    }
}
