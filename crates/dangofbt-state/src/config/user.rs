use std::collections::BTreeMap;

use super::glove::{self, GloveConfig};
use dangofbt_domain::{Bone, Metres, SkeletonProportions};

use super::error::ConfigError;
use super::json::{
    encode_object, float, get_float, object, parse_object, read_version, take_object,
};

const DEFAULT_USER_HEIGHT: f32 = 1.65 * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
pub(crate) const LEGACY_USER_HEIGHT: f32 = 1.6;
pub(crate) const MIN_USER_HEIGHT: f32 = 0.9;

/// Height and measurements (`user/<name>.json`).
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct UserProfile {
    pub(super) version: i32,
    pub user_height: f32,
    pub proportions: BTreeMap<String, f32>,
    pub glove: BTreeMap<Bone, GloveConfig>,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self::at_eye_height(DEFAULT_USER_HEIGHT)
    }
}

impl UserProfile {
    pub const VERSION: i32 = 2;

    pub(crate) fn at_eye_height(user_height: f32) -> Self {
        Self {
            version: Self::VERSION,
            user_height,
            proportions: proportions_at(user_height),
            glove: BTreeMap::new(),
        }
    }

    pub fn version(&self) -> i32 {
        self.version
    }

    /// Resolves height-scaled skeleton geometry with all configured measurement overrides.
    pub fn skeleton_proportions(&self) -> SkeletonProportions {
        let mut proportions = SkeletonProportions::for_eye_height(Metres(self.user_height));
        for (name, value) in proportion_fields(&mut proportions) {
            if let Some(&configured) = self.proportions.get(name) {
                *value = configured;
            }
        }
        proportions
    }

    /// Rescales the default measurements for the new eye height.
    pub fn set_user_height(&mut self, height: f32) -> Result<(), ConfigError> {
        if !height.is_finite() || height < MIN_USER_HEIGHT {
            return Err(ConfigError::schema("invalid eye height"));
        }
        self.user_height = height;
        self.proportions.extend(proportions_at(height));
        Ok(())
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let raw_version = fields.get("version").and_then(crate::codec::Value::as_i32);
        let version = read_version(&mut fields, Self::VERSION)?;
        let user_height = get_float(&fields, "userHeight", LEGACY_USER_HEIGHT)?;
        let mut proportions = proportions_at(user_height);
        let mut explicit = BTreeMap::new();
        for (key, value) in take_object(&mut fields, "proportions")? {
            explicit.insert(
                key,
                value
                    .as_f32()
                    .ok_or_else(|| ConfigError::schema("invalid bone proportion"))?,
            );
        }
        if raw_version.unwrap_or(1) < 2 {
            migrate_legacy_foot_distance(&mut explicit, user_height);
        }
        proportions.extend(explicit);
        Ok(Self {
            version,
            user_height,
            proportions,
            glove: glove::parse(take_object(&mut fields, "glove")?)?,
        })
    }

    pub fn to_json(&self) -> Result<String, ConfigError> {
        let proportions = self
            .proportions
            .iter()
            .map(|(name, &value)| Ok((name.clone(), float(value)?)))
            .collect::<Result<crate::codec::Object, ConfigError>>()?;
        let mut fields = object([
            ("version", self.version.into()),
            ("userHeight", float(self.user_height)?),
            ("proportions", crate::codec::Value::Object(proportions)),
        ]);
        if !self.glove.is_empty() {
            fields.insert("glove".to_owned(), glove::encode(&self.glove)?);
        }
        Ok(encode_object(fields))
    }

    /// Merges height and proportions onto `self` without wiping existing entries absent from
    /// `imported`.
    pub fn merge_from(&mut self, imported: &UserProfile) {
        if imported.user_height.is_finite() && imported.user_height >= MIN_USER_HEIGHT {
            self.user_height = imported.user_height;
        }
        self.glove.extend(
            imported
                .glove
                .iter()
                .map(|(&bone, config)| (bone, config.clone())),
        );
        for (key, &value) in &imported.proportions {
            if value.is_finite() {
                self.proportions.insert(key.clone(), value);
            }
        }
    }
}

pub(crate) fn proportion_fields(p: &mut SkeletonProportions) -> [(&'static str, &mut f32); 17] {
    [
        ("NECK", &mut p.neck),
        ("UPPER_CHEST", &mut p.upper_chest),
        ("LOWER_CHEST", &mut p.lower_chest),
        ("UPPER_WAIST", &mut p.upper_waist),
        ("LOWER_WAIST", &mut p.lower_waist),
        ("HIP", &mut p.hip),
        ("HIPS_WIDTH", &mut p.hips_width),
        ("UPPER_LEG", &mut p.upper_leg),
        ("LOWER_LEG", &mut p.lower_leg),
        ("FOOT_DISTANCE", &mut p.foot_distance),
        ("FOOT_LENGTH", &mut p.foot_length),
        ("FOOT_SHIFT", &mut p.foot_shift),
        ("SHOULDERS_DISTANCE", &mut p.shoulders_distance),
        ("SHOULDERS_WIDTH", &mut p.shoulders_width),
        ("UPPER_ARM", &mut p.upper_arm),
        ("LOWER_ARM", &mut p.lower_arm),
        ("HAND", &mut p.hand),
    ]
}

/// Splits legacy knee-to-floor `LOWER_LEG` into tibia (`LOWER_LEG`) + ankle height (`FOOT_DISTANCE`)
/// while preserving `lower_leg + foot_distance` and `eye_height()` exactly.
pub(crate) fn migrate_legacy_foot_distance(props: &mut BTreeMap<String, f32>, user_height: f32) {
    if !props.contains_key("FOOT_DISTANCE")
        && let Some(&ll_old) = props.get("LOWER_LEG")
    {
        let h = if user_height.is_finite() && user_height > 0.0 {
            user_height
        } else {
            LEGACY_USER_HEIGHT
        };
        let delta = (0.044 * h).min((ll_old - 0.10).max(0.0));
        props.insert("LOWER_LEG".to_owned(), ll_old - delta);
        props.insert("FOOT_DISTANCE".to_owned(), delta);
    }
}

pub(super) fn proportions_at(height: f32) -> BTreeMap<String, f32> {
    proportion_fields(&mut SkeletonProportions::for_eye_height(Metres(height)))
        .into_iter()
        .map(|(key, value)| (key.to_owned(), *value))
        .collect()
}
