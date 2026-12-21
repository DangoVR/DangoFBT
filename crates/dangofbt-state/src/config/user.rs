use std::collections::BTreeMap;

use super::glove::{self, GloveConfig};
use dangofbt_domain::{
    BindingOffset, Bone, EyeHeightSource, GAME_OFFSET_BONES, GameOffsets, GameProportions, Metres,
    SkeletonProportions, valid_game_avatar_id,
};

use super::error::ConfigError;
use super::json::{
    bone_name, coordinates, encode_object, float, get_float, object, parse_bone, parse_object,
    read_version, take_object, vector,
};
use crate::codec::{Object, Value};

const OFFSET_AXES: [&str; 2] = ["up", "forward"];

const DEFAULT_USER_HEIGHT: f32 = 1.65 * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
pub(crate) const LEGACY_USER_HEIGHT: f32 = 1.6;
pub(crate) const MIN_USER_HEIGHT: f32 = 0.9;

/// Height and measurements (`user/<name>.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct UserProfile {
    pub(super) version: i32,
    pub user_height: f32,
    pub eye_height_source: EyeHeightSource,
    pub standing_height: Option<f32>,
    pub proportions: BTreeMap<String, f32>,
    pub glove: BTreeMap<Bone, GloveConfig>,
    pub game_offsets: GameOffsets,
    pub game_avatars: BTreeMap<String, GameProportions>,
    /// Measured case centers in metres from each bone's head, in its local axes.
    pub mount_positions: BTreeMap<Bone, [f32; 3]>,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            eye_height_source: EyeHeightSource::Estimated,
            ..Self::at_eye_height(DEFAULT_USER_HEIGHT)
        }
    }
}

impl UserProfile {
    pub const VERSION: i32 = 2;

    pub(crate) fn at_eye_height(user_height: f32) -> Self {
        Self {
            version: Self::VERSION,
            user_height,
            eye_height_source: EyeHeightSource::Unknown,
            standing_height: None,
            proportions: proportions_at(user_height),
            glove: BTreeMap::new(),
            game_offsets: GameOffsets::default(),
            game_avatars: BTreeMap::new(),
            mount_positions: BTreeMap::new(),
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

    pub fn standing_height_or_estimate(&self) -> f32 {
        self.standing_height
            .unwrap_or_else(|| self.user_height / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO)
    }

    pub fn valid_standing_height(height: f32) -> bool {
        (0.97..=2.56).contains(&height)
    }

    pub fn set_standing_height(&mut self, height: Option<f32>) -> Result<bool, ConfigError> {
        if height.is_some_and(|h| !Self::valid_standing_height(h)) {
            return Err(ConfigError::schema("invalid standing height"));
        }
        if self.standing_height == height {
            return Ok(false);
        }
        if let Some(h) = height
            && self.standing_height.is_none()
            && self.eye_height_source == EyeHeightSource::Estimated
            && self.user_height == DEFAULT_USER_HEIGHT
        {
            self.save_eye_height(
                h * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO,
                EyeHeightSource::Estimated,
            )?;
        }
        self.standing_height = height;
        Ok(true)
    }

    pub fn scale_from_standing_height(&mut self, height: f32) -> Result<bool, ConfigError> {
        let mut changed = self.set_standing_height(Some(height))?;
        let eye = height * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
        if self.eye_height_source == EyeHeightSource::Estimated {
            changed |= self.user_height != eye;
            self.user_height = eye;
        }
        let mut defaults = SkeletonProportions::for_eye_height(Metres(eye));
        changed |= self.set_proportions_iter(
            proportion_fields(&mut defaults)
                .into_iter()
                .map(|(key, value)| (key, *value)),
            false,
        )?;
        Ok(changed)
    }

    pub fn valid_eye_height(height: f32) -> bool {
        (MIN_USER_HEIGHT..=2.5).contains(&height)
    }

    pub fn save_eye_height(
        &mut self,
        height: f32,
        source: EyeHeightSource,
    ) -> Result<bool, ConfigError> {
        if !Self::valid_eye_height(height) {
            return Err(ConfigError::schema("invalid eye height"));
        }
        if self.user_height == height && self.eye_height_source == source {
            return Ok(false);
        }
        if self.user_height != height {
            // Sparse profiles resolve omitted lengths from the prior eye height.
            let mut old = SkeletonProportions::for_eye_height(Metres(self.user_height));
            for (key, value) in proportion_fields(&mut old) {
                if !self.proportions.contains_key(key) {
                    self.proportions.insert(key.to_owned(), *value);
                }
            }
        }
        self.user_height = height;
        self.eye_height_source = source;
        Ok(true)
    }

    /// Rescales the default measurements for the new eye height.
    pub fn set_user_height(&mut self, height: f32) -> Result<(), ConfigError> {
        if !height.is_finite() || height < MIN_USER_HEIGHT {
            return Err(ConfigError::schema("invalid eye height"));
        }
        self.user_height = height;
        self.eye_height_source = EyeHeightSource::Manual;
        self.proportions.extend(proportions_at(height));
        Ok(())
    }

    pub fn valid_mount_position([x, y, z]: [f32; 3]) -> bool {
        x * x + y * y + z * z <= 1.0
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let raw_version = fields.get("version").and_then(Value::as_i32);
        let version = read_version(&mut fields, Self::VERSION)?;
        let standing_height = parse_standing_height(&fields)?;
        let seed = standing_height.filter(|_| !fields.contains_key("userHeight"));
        let (user_height, eye_height_source) = if let Some(height) = seed {
            (
                height * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO,
                EyeHeightSource::Estimated,
            )
        } else {
            (
                get_float(&fields, "userHeight", LEGACY_USER_HEIGHT)?,
                parse_eye_source(&fields)?,
            )
        };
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
        let mut mount_positions = BTreeMap::new();
        for (name, value) in take_object(&mut fields, "mountPositions")? {
            let bone =
                parse_bone(&name).ok_or_else(|| ConfigError::schema("invalid mount bone"))?;
            let point = coordinates(&value, ["x", "y", "z"])?;
            if !Self::valid_mount_position(point) {
                return Err(ConfigError::schema("invalid mount position"));
            }
            mount_positions.insert(bone, point);
        }
        let mut game_avatars = BTreeMap::new();
        for (id, value) in take_object(&mut fields, "gameAvatars")? {
            let Value::Object(avatar) = value else {
                return Err(ConfigError::schema("invalid game avatar"));
            };
            if !valid_game_avatar_id(&id) {
                return Err(ConfigError::schema("invalid game avatar id"));
            }
            game_avatars.insert(id, parse_game_proportions(avatar, true)?);
        }
        Ok(Self {
            version,
            user_height,
            eye_height_source,
            standing_height,
            proportions,
            glove: glove::parse(take_object(&mut fields, "glove")?)?,
            game_offsets: parse_game_offsets(take_object(&mut fields, "gameOffsets")?)?,
            game_avatars,
            mount_positions,
        })
    }

    pub fn to_json(&self) -> Result<String, ConfigError> {
        let proportions = self
            .proportions
            .iter()
            .map(|(name, &value)| Ok((name.clone(), float(value)?)))
            .collect::<Result<Object, ConfigError>>()?;
        let mut fields = object([
            ("version", self.version.into()),
            ("userHeight", float(self.user_height)?),
            ("proportions", Value::Object(proportions)),
        ]);
        write_heights(&mut fields, self.standing_height, self.eye_height_source)?;
        if !self.glove.is_empty() {
            fields.insert("glove".to_owned(), glove::encode(&self.glove)?);
        }
        if !self.mount_positions.is_empty() {
            let mut points = Object::new();
            for (&bone, &point) in &self.mount_positions {
                if !Self::valid_mount_position(point) {
                    return Err(ConfigError::schema("invalid mount position"));
                }
                points.insert(bone_name(bone).to_owned(), vector(["x", "y", "z"], point)?);
            }
            fields.insert("mountPositions".to_owned(), Value::Object(points));
        }
        if self.game_offsets != GameOffsets::default() {
            if !self.game_offsets.is_valid() {
                return Err(ConfigError::schema("invalid game offsets"));
            }
            let mut points = Object::new();
            for (bone, point) in GAME_OFFSET_BONES.into_iter().zip(self.game_offsets.points) {
                if point != BindingOffset::default() {
                    points.insert(
                        bone_name(bone).to_owned(),
                        vector(OFFSET_AXES, [point.up.0, point.forward.0])?,
                    );
                }
            }
            let offsets = &self.game_offsets;
            let mut game = encode_game_proportions(offsets.proportions(), false)?;
            game.insert("enabled".to_owned(), offsets.enabled.into());
            game.insert("points".to_owned(), Value::Object(points));
            if !offsets.proportions_enabled {
                game.insert("proportionsEnabled".to_owned(), false.into());
            }
            if !offsets.points_enabled {
                game.insert("pointsEnabled".to_owned(), false.into());
            }
            fields.insert("gameOffsets".to_owned(), Value::Object(game));
        }
        if !self.game_avatars.is_empty() {
            let mut avatars = Object::new();
            for (id, &value) in &self.game_avatars {
                if !valid_game_avatar_id(id) || !value.is_valid() {
                    return Err(ConfigError::schema("invalid game avatar"));
                }
                let avatar = encode_game_proportions(value, true)?;
                avatars.insert(id.clone(), Value::Object(avatar));
            }
            fields.insert("gameAvatars".to_owned(), Value::Object(avatars));
        }
        Ok(encode_object(fields))
    }

    /// Merges height and proportions onto `self` without wiping existing entries absent from
    /// `imported`.
    pub fn merge_from(&mut self, imported: &UserProfile) {
        if imported.user_height.is_finite() && imported.user_height >= MIN_USER_HEIGHT {
            self.user_height = imported.user_height;
            self.eye_height_source = imported.eye_height_source;
        }
        if imported.standing_height.is_some() {
            self.standing_height = imported.standing_height;
        }
        if imported.game_offsets != GameOffsets::default() && imported.game_offsets.is_valid() {
            self.game_offsets = imported.game_offsets;
        }
        for (id, &value) in &imported.game_avatars {
            if valid_game_avatar_id(id) && value.is_valid() {
                self.game_avatars.insert(id.clone(), value);
            }
        }
        self.mount_positions.extend(&imported.mount_positions);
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

pub(crate) fn parse_standing_height(fields: &Object) -> Result<Option<f32>, ConfigError> {
    match fields.get("standingHeight") {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_f32()
            .filter(|h| UserProfile::valid_standing_height(*h))
            .map(Some)
            .ok_or_else(|| ConfigError::schema("invalid standing height")),
    }
}

pub(crate) fn parse_eye_source(fields: &Object) -> Result<EyeHeightSource, ConfigError> {
    match fields.get("eyeHeightSource").map(Value::as_str) {
        None | Some(Some("unknown")) => Ok(EyeHeightSource::Unknown),
        Some(Some("estimated")) => Ok(EyeHeightSource::Estimated),
        Some(Some("measured")) => Ok(EyeHeightSource::Measured),
        Some(Some("manual")) => Ok(EyeHeightSource::Manual),
        _ => Err(ConfigError::schema("invalid eye height source")),
    }
}

pub(crate) fn write_heights(
    fields: &mut Object,
    standing: Option<f32>,
    source: EyeHeightSource,
) -> Result<(), ConfigError> {
    if let Some(height) = standing {
        if !UserProfile::valid_standing_height(height) {
            return Err(ConfigError::schema("invalid standing height"));
        }
        fields.insert("standingHeight".to_owned(), float(height)?);
    }
    fields.insert("eyeHeightSource".to_owned(), source.as_str().into());
    Ok(())
}

pub(super) fn game_scales(p: &mut GameProportions) -> [(&'static str, &mut u8); 4] {
    [
        ("armPercent", &mut p.arm_percent),
        ("legPercent", &mut p.leg_percent),
        ("shoulderPercent", &mut p.shoulder_percent),
        ("hipPercent", &mut p.hip_percent),
    ]
}

pub(super) fn game_shifts(p: &mut GameProportions) -> [(&'static str, &mut f32); 3] {
    [
        ("elbowShift", &mut p.elbow_shift.0),
        ("kneeShift", &mut p.knee_shift.0),
        ("chestShift", &mut p.chest_shift.0),
    ]
}

fn parse_game_proportions(
    mut fields: Object,
    complete: bool,
) -> Result<GameProportions, ConfigError> {
    let mut p = GameProportions::default();
    for (key, target) in game_scales(&mut p) {
        if let Some(value) = fields.remove(key) {
            *target = value
                .as_i32()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(|| ConfigError::schema(key))?;
        } else if complete {
            return Err(ConfigError::schema(key));
        }
    }
    for (key, target) in game_shifts(&mut p) {
        if let Some(value) = fields.remove(key) {
            *target = value.as_f32().ok_or_else(|| ConfigError::schema(key))?;
        } else if complete {
            return Err(ConfigError::schema(key));
        }
    }
    if !fields.is_empty() || !p.is_valid() {
        return Err(ConfigError::schema("invalid game proportions"));
    }
    Ok(p)
}

fn encode_game_proportions(mut p: GameProportions, complete: bool) -> Result<Object, ConfigError> {
    let mut fields = Object::new();
    for (key, scale) in game_scales(&mut p) {
        if complete || key == "armPercent" || *scale != 100 {
            fields.insert(key.to_owned(), i32::from(*scale).into());
        }
    }
    for (key, shift) in game_shifts(&mut p) {
        if complete || *shift != 0.0 {
            fields.insert(key.to_owned(), float(*shift)?);
        }
    }
    Ok(fields)
}

fn parse_game_offsets(mut fields: Object) -> Result<GameOffsets, ConfigError> {
    let mut offsets = GameOffsets::default();
    for (key, target) in [
        ("enabled", &mut offsets.enabled),
        ("proportionsEnabled", &mut offsets.proportions_enabled),
        ("pointsEnabled", &mut offsets.points_enabled),
    ] {
        if let Some(value) = fields.remove(key) {
            *target = value.as_bool().ok_or_else(|| ConfigError::schema(key))?;
        }
    }
    let mut points = take_object(&mut fields, "points")?;
    offsets = offsets.with_proportions(parse_game_proportions(fields, false)?);
    for (bone, point) in GAME_OFFSET_BONES.into_iter().zip(&mut offsets.points) {
        if let Some(value) = points.remove(bone_name(bone)) {
            let [up, forward] = coordinates(&value, OFFSET_AXES)?;
            *point = BindingOffset {
                up: Metres(up),
                forward: Metres(forward),
            };
        }
    }
    if !points.is_empty() || !offsets.is_valid() {
        return Err(ConfigError::schema("invalid game offsets"));
    }
    Ok(offsets)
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
