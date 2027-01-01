use std::collections::BTreeMap;

use super::glove::{self, GloveConfig};
use dangofbt_domain::{
    AnkleOffsetMode, BindingOffset, Bone, ChestOutputAnchor, EyeHeightSource, FootOutputAnchor,
    GAME_OFFSET_BONES, GameAvatar, GameOffsets, GameProportions, HipOutputAnchor, Metres,
    SkeletonProportions, normalize_game_avatar_name, valid_game_avatar_id,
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

/// Eye-height-conserving L1 macro proportions derived from [`SkeletonProportions`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacroProportions {
    pub hip_height_metres: f32,
    pub hip_min_metres: f32,
    pub hip_max_metres: f32,
    pub knee_height_metres: f32,
    pub knee_min_metres: f32,
    pub knee_max_metres: f32,
    pub leg_ratio: f32,
    pub knee_ratio: f32,
}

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
    pub game_avatars: BTreeMap<String, GameAvatar>,
    pub game_avatar_names: BTreeMap<String, String>,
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
    pub const VERSION: i32 = 3;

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
            game_avatar_names: BTreeMap::new(),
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
        self.standing_height.unwrap_or_else(|| {
            let skeleton_eye = self.skeleton_proportions().eye_height().0;
            let eye = if skeleton_eye.is_finite() && skeleton_eye > 1e-4 {
                skeleton_eye
            } else {
                self.user_height
            };
            eye / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO
        })
    }

    pub fn is_default_proportions(&self) -> bool {
        let actual = self.skeleton_proportions();
        let expected = SkeletonProportions::for_eye_height(Metres(self.user_height));
        proportions_match(&actual, &expected)
    }

    pub fn macro_proportions(&self) -> MacroProportions {
        macro_bounds(&self.skeleton_proportions())
    }

    pub fn valid_standing_height(height: f32) -> bool {
        (0.97..=2.56).contains(&height)
    }

    /// Scales the active skeleton proportions to match `target_eye`, following the standard
    /// stature curve when the profile currently has default proportions and scaling all 17
    /// measurements proportionally (preserving custom ratios) otherwise.
    pub fn scale_proportions_to_eye_height(
        &mut self,
        target_eye: f32,
    ) -> Result<bool, ConfigError> {
        if !Self::valid_eye_height(target_eye) {
            return Err(ConfigError::schema("invalid eye height"));
        }
        let current = self.skeleton_proportions();
        let current_eye = current.eye_height().0;
        if current_eye.is_finite() && (current_eye - target_eye).abs() <= 1e-5 {
            return Ok(false);
        }
        let mut next =
            if !current_eye.is_finite() || current_eye <= 1e-4 || is_default_shape(&current) {
                SkeletonProportions::for_eye_height(Metres(target_eye))
            } else {
                let k = target_eye / current_eye;
                let mut scaled = current;
                for (name, value) in proportion_fields(&mut scaled) {
                    let (min, max) = proportion_bounds(name);
                    *value = (*value * k).clamp(min, max);
                }
                renormalize_eye_height(&mut scaled, target_eye);
                scaled
            };
        let updates = proportion_fields(&mut next).map(|(key, value)| (key, *value));
        self.set_proportions_iter(updates, false)
    }

    fn materialize_missing_proportions(&mut self) {
        let mut old = SkeletonProportions::for_eye_height(Metres(self.user_height));
        for (key, value) in proportion_fields(&mut old) {
            self.proportions.entry(key.to_owned()).or_insert(*value);
        }
    }

    pub fn set_standing_height(&mut self, height: Option<f32>) -> Result<bool, ConfigError> {
        if height.is_some_and(|h| !Self::valid_standing_height(h)) {
            return Err(ConfigError::schema("invalid standing height"));
        }
        if let Some(h) = height
            && self.eye_height_source == EyeHeightSource::Estimated
        {
            let eye = h * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
            let mut changed = self.scale_proportions_to_eye_height(eye)?;
            if self.user_height != eye {
                self.materialize_missing_proportions();
                self.user_height = eye;
                changed = true;
            }
            if self.standing_height != Some(h) {
                self.standing_height = Some(h);
                changed = true;
            }
            return Ok(changed);
        }
        if self.standing_height == height {
            return Ok(false);
        }
        self.standing_height = height;
        Ok(true)
    }

    pub fn scale_from_standing_height(&mut self, height: f32) -> Result<bool, ConfigError> {
        if !Self::valid_standing_height(height) {
            return Err(ConfigError::schema("invalid standing height"));
        }
        let eye = height * SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
        let mut changed = self.scale_proportions_to_eye_height(eye)?;
        if self.user_height != eye {
            self.materialize_missing_proportions();
            self.user_height = eye;
            changed = true;
        }
        if self.standing_height != Some(height) {
            self.standing_height = Some(height);
            changed = true;
        }
        if self.eye_height_source != EyeHeightSource::Estimated {
            self.eye_height_source = EyeHeightSource::Estimated;
            changed = true;
        }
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
            self.materialize_missing_proportions();
        }
        self.user_height = height;
        self.eye_height_source = source;
        Ok(true)
    }

    /// Saves eye height and source while proportionally scaling the skeleton to match.
    pub fn save_eye_height_and_scale(
        &mut self,
        height: f32,
        source: EyeHeightSource,
    ) -> Result<bool, ConfigError> {
        if !Self::valid_eye_height(height) {
            return Err(ConfigError::schema("invalid eye height"));
        }
        let mut changed = self.scale_proportions_to_eye_height(height)?;
        if self.user_height != height {
            self.materialize_missing_proportions();
            self.user_height = height;
            changed = true;
        }
        if self.eye_height_source != source {
            self.eye_height_source = source;
            changed = true;
        }
        Ok(changed)
    }

    /// Proportionally rescales the active skeleton to the profile's stored eye height without
    /// changing `eye_height_source`.
    pub fn scale_to_current_eye_height(&mut self) -> Result<bool, ConfigError> {
        self.scale_proportions_to_eye_height(self.user_height)
    }

    /// Computes the resolved eye-height-conserving skeleton produced by applying macro
    /// hip/knee height updates without mutating `self`.
    pub fn preview_macro_proportions(
        &self,
        hip_height_metres: Option<f32>,
        knee_height_metres: Option<f32>,
    ) -> Result<SkeletonProportions, ConfigError> {
        if hip_height_metres.is_some_and(|v| !v.is_finite())
            || knee_height_metres.is_some_and(|v| !v.is_finite())
        {
            return Err(ConfigError::schema("invalid macro proportion"));
        }
        let mut p = self.skeleton_proportions();
        if hip_height_metres.is_none() && knee_height_metres.is_none() {
            return Ok(p);
        }
        let f = p.foot_distance;
        let t_old =
            (p.upper_chest + p.lower_chest + p.upper_waist + p.lower_waist + p.hip).max(0.0);
        let l_old = (p.upper_leg + p.lower_leg).max(0.0);
        let available = (t_old + l_old).max(0.0);

        let l_new = if let Some(req_hip) = hip_height_metres {
            let req_l = req_hip - f;
            if (req_l - l_old).abs() <= 1e-6 {
                l_old
            } else {
                let (l_min, l_max) = leg_length_bounds(available, l_old);
                let eff_min = l_min.min(l_old).max(0.0);
                let eff_max = l_max.max(l_old).min(available.min(5.0)).max(eff_min);
                req_l.clamp(eff_min, eff_max)
            }
        } else {
            l_old
        };
        let hip_changed = (l_new - l_old).abs() > 1e-6;
        let t_new = (available - l_new).max(0.0);

        if hip_changed {
            let mut torso = [
                p.upper_chest,
                p.lower_chest,
                p.upper_waist,
                p.lower_waist,
                p.hip,
            ];
            let default_torso = [
                SkeletonProportions::DEFAULT.upper_chest,
                SkeletonProportions::DEFAULT.lower_chest,
                SkeletonProportions::DEFAULT.upper_waist,
                SkeletonProportions::DEFAULT.lower_waist,
                SkeletonProportions::DEFAULT.hip,
            ];
            let base = if t_old > 1e-5 { torso } else { default_torso };
            let base_sum: f64 = base.iter().map(|&v| f64::from(v)).sum();
            let target_t = f64::from(t_new);
            for (slot, &w) in torso.iter_mut().zip(&base) {
                *slot = ((target_t * f64::from(w) / base_sum).clamp(0.0, 2.5)) as f32;
            }
            for _ in 0..5 {
                let sum: f64 = torso.iter().map(|&v| f64::from(v)).sum();
                let diff = target_t - sum;
                if diff.abs() <= 1e-7 {
                    break;
                }
                let weight_sum: f64 = torso
                    .iter()
                    .filter(|&&v| if diff > 0.0 { v < 2.5 - 1e-6 } else { v > 1e-6 })
                    .map(|&v| f64::from(v).max(1e-4))
                    .sum();
                if weight_sum <= 0.0 {
                    break;
                }
                for v in &mut torso {
                    let cur = f64::from(*v);
                    if (diff > 0.0 && cur < 2.5 - 1e-6) || (diff < 0.0 && cur > 1e-6) {
                        *v = (cur + diff * (cur.max(1e-4) / weight_sum)).clamp(0.0, 2.5) as f32;
                    }
                }
            }
            p.upper_chest = torso[0];
            p.lower_chest = torso[1];
            p.upper_waist = torso[2];
            p.lower_waist = torso[3];
            p.hip = torso[4];
        }

        let default_q = SkeletonProportions::DEFAULT.lower_leg
            / (SkeletonProportions::DEFAULT.upper_leg + SkeletonProportions::DEFAULT.lower_leg);
        let q_old = if l_old > 1e-5 {
            (p.lower_leg / l_old).clamp(0.0, 1.0)
        } else {
            default_q
        };
        let (s_min, s_max) = shin_length_bounds(l_new, p.lower_leg);
        let lower_new = if let Some(req_knee) = knee_height_metres {
            let req_s = req_knee - f;
            if !hip_changed && (req_s - p.lower_leg).abs() <= 1e-6 {
                p.lower_leg
            } else if hip_changed {
                req_s.clamp(s_min, s_max)
            } else {
                let eff_min = s_min.min(p.lower_leg).max((l_new - 2.5).max(0.0)).max(0.0);
                let eff_max = s_max.max(p.lower_leg).min(l_new.min(2.5)).max(eff_min);
                req_s.clamp(eff_min, eff_max)
            }
        } else if hip_changed {
            (l_new * q_old).clamp(s_min, s_max)
        } else {
            p.lower_leg
        };
        if hip_changed || (lower_new - p.lower_leg).abs() > 1e-6 {
            let upper_new = (f64::from(l_new) - f64::from(lower_new)).clamp(0.0, 2.5) as f32;
            p.lower_leg = lower_new;
            p.upper_leg = upper_new;
        }
        Ok(p)
    }

    /// Atomically updates Hip Height (legs vs. torso) and/or Knee Height (shin vs. thigh) while
    /// conserving `skeleton_proportions().eye_height()`, `neck`, and `foot_distance`.
    pub fn set_macro_proportions(
        &mut self,
        hip_height_metres: Option<f32>,
        knee_height_metres: Option<f32>,
    ) -> Result<bool, ConfigError> {
        let before = self.skeleton_proportions();
        let p = self.preview_macro_proportions(hip_height_metres, knee_height_metres)?;
        if p == before {
            return Ok(false);
        }
        self.set_proportions_iter(
            [
                ("UPPER_CHEST", p.upper_chest),
                ("LOWER_CHEST", p.lower_chest),
                ("UPPER_WAIST", p.upper_waist),
                ("LOWER_WAIST", p.lower_waist),
                ("HIP", p.hip),
                ("UPPER_LEG", p.upper_leg),
                ("LOWER_LEG", p.lower_leg),
            ],
            false,
        )
    }

    /// Rescales the default measurements for the new eye height.
    pub fn set_user_height(&mut self, height: f32) -> Result<(), ConfigError> {
        if !height.is_finite() || height < MIN_USER_HEIGHT {
            return Err(ConfigError::schema("invalid eye height"));
        }
        self.user_height = height;
        self.standing_height = None;
        self.eye_height_source = EyeHeightSource::Manual;
        self.proportions.extend(proportions_at(height));
        Ok(())
    }

    pub fn valid_mount_position([x, y, z]: [f32; 3]) -> bool {
        x * x + y * y + z * z <= 1.0
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        Self::from_json_with_raw_version(raw).map(|(profile, _)| profile)
    }

    pub(crate) fn from_json_with_raw_version(raw: &str) -> Result<(Self, i32), ConfigError> {
        let mut fields = parse_object(raw)?;
        let raw_version = fields.get("version").and_then(Value::as_i32);
        let legacy_v2_game_offsets = raw_version.is_some_and(|v| v < 3);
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
            let metres = value
                .as_f32()
                .ok_or_else(|| ConfigError::schema("invalid bone proportion"))?;
            if let Some((min, max)) = known_proportion_range(&key)
                && !(min..=max).contains(&metres)
            {
                return Err(ConfigError::schema("bone proportion out of range"));
            }
            explicit.insert(key, metres);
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
            let Value::Object(mut avatar) = value else {
                return Err(ConfigError::schema("invalid game avatar"));
            };
            if !valid_game_avatar_id(&id) {
                return Err(ConfigError::schema("invalid game avatar id"));
            }
            let points = avatar.remove("points").map(parse_game_points).transpose()?;
            let profile = GameAvatar {
                proportions: parse_game_proportions(avatar, true, legacy_v2_game_offsets)?,
                points,
            };
            if !profile.is_valid() {
                return Err(ConfigError::schema("invalid game avatar"));
            }
            game_avatars.insert(id, profile);
        }
        let mut game_avatar_names = BTreeMap::new();
        for (id, value) in take_object(&mut fields, "gameAvatarNames")? {
            if !valid_game_avatar_id(&id) {
                return Err(ConfigError::schema("invalid game avatar id"));
            }
            let raw = value
                .as_str()
                .ok_or_else(|| ConfigError::schema("invalid game avatar name"))?;
            let name = normalize_game_avatar_name(raw)
                .map_err(|_| ConfigError::schema("invalid game avatar name"))?;
            if let Some(name) = name {
                game_avatar_names.insert(id, name);
            }
        }
        let effective_raw_version = raw_version.unwrap_or(Self::VERSION);
        Ok((
            Self {
                version,
                user_height,
                eye_height_source,
                standing_height,
                proportions,
                glove: glove::parse(take_object(&mut fields, "glove")?)?,
                game_offsets: parse_game_offsets(
                    take_object(&mut fields, "gameOffsets")?,
                    legacy_v2_game_offsets,
                )?,
                game_avatars,
                game_avatar_names,
                mount_positions,
            },
            effective_raw_version,
        ))
    }

    /// Resets developer-only game proportion and binding-point overrides (`leg_percent`,
    /// `shoulder_percent`, `hip_percent`, `hip_anchor`, global `points`, and per-avatar `points`).
    ///
    /// Returns `true` if at least one developer-only override held a non-default value.
    pub fn clear_developer_game_offsets(&mut self) -> bool {
        let mut cleared = false;
        let g = &mut self.game_offsets;
        if g.leg_percent != 100 {
            g.leg_percent = 100;
            cleared = true;
        }
        if g.shoulder_percent != 100 {
            g.shoulder_percent = 100;
            cleared = true;
        }
        if g.hip_percent != 100 {
            g.hip_percent = 100;
            cleared = true;
        }
        if g.hip_anchor != HipOutputAnchor::Legs {
            g.hip_anchor = HipOutputAnchor::Legs;
            cleared = true;
        }
        if g.points.iter().any(|p| *p != BindingOffset::default()) {
            g.points = [BindingOffset::default(); GAME_OFFSET_BONES.len()];
            cleared = true;
        }
        g.points_enabled = true;
        for avatar in self.game_avatars.values_mut() {
            let p = &mut avatar.proportions;
            if p.leg_percent != 100 {
                p.leg_percent = 100;
                cleared = true;
            }
            if p.shoulder_percent != 100 {
                p.shoulder_percent = 100;
                cleared = true;
            }
            if p.hip_percent != 100 {
                p.hip_percent = 100;
                cleared = true;
            }
            if p.hip_anchor != HipOutputAnchor::Legs {
                p.hip_anchor = HipOutputAnchor::Legs;
                cleared = true;
            }
            if let Some(points) = avatar.points.take()
                && points.iter().any(|pt| *pt != BindingOffset::default())
            {
                cleared = true;
            }
        }
        cleared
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
            if self.game_offsets.avatar_points || !self.game_offsets.is_valid() {
                return Err(ConfigError::schema("invalid game offsets"));
            }
            let offsets = &self.game_offsets;
            let mut game = encode_game_proportions(offsets.proportions(), false)?;
            game.insert("enabled".to_owned(), offsets.enabled.into());
            game.insert("points".to_owned(), encode_game_points(&offsets.points)?);
            if !offsets.proportions_enabled {
                game.insert("proportionsEnabled".to_owned(), false.into());
            }
            if !offsets.points_enabled {
                game.insert("pointsEnabled".to_owned(), false.into());
            }
            if offsets.foot_anchor != FootOutputAnchor::default() {
                game.insert("footAnchor".to_owned(), offsets.foot_anchor.as_str().into());
            }
            fields.insert("gameOffsets".to_owned(), Value::Object(game));
        }
        if !self.game_avatars.is_empty() {
            let mut avatars = Object::new();
            for (id, value) in &self.game_avatars {
                if !valid_game_avatar_id(id) || !value.is_valid() {
                    return Err(ConfigError::schema("invalid game avatar"));
                }
                let mut avatar = encode_game_proportions(value.proportions, true)?;
                if let Some(points) = &value.points {
                    avatar.insert("points".to_owned(), encode_game_points(points)?);
                }
                avatars.insert(id.clone(), Value::Object(avatar));
            }
            fields.insert("gameAvatars".to_owned(), Value::Object(avatars));
        }
        if !self.game_avatar_names.is_empty() {
            let mut names = Object::new();
            for (id, raw) in &self.game_avatar_names {
                if !valid_game_avatar_id(id) {
                    return Err(ConfigError::schema("invalid game avatar id"));
                }
                let Some(name) = normalize_game_avatar_name(raw)
                    .map_err(|_| ConfigError::schema("invalid game avatar name"))?
                else {
                    return Err(ConfigError::schema("invalid game avatar name"));
                };
                names.insert(id.clone(), Value::String(name));
            }
            fields.insert("gameAvatarNames".to_owned(), Value::Object(names));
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
        if imported.game_offsets != GameOffsets::default()
            && !imported.game_offsets.avatar_points
            && imported.game_offsets.is_valid()
        {
            self.game_offsets = imported.game_offsets;
        }
        for (id, &value) in &imported.game_avatars {
            if valid_game_avatar_id(id) && value.is_valid() {
                self.game_avatars.insert(id.clone(), value);
            }
        }
        for (id, raw) in &imported.game_avatar_names {
            if valid_game_avatar_id(id)
                && let Ok(Some(name)) = normalize_game_avatar_name(raw)
            {
                self.game_avatar_names.insert(id.clone(), name);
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

pub(super) fn game_scales(p: &mut GameProportions) -> [(&'static str, bool, &mut u8); 5] {
    [
        ("armPercent", true, &mut p.arm_percent),
        ("legPercent", true, &mut p.leg_percent),
        ("torsoPercent", false, &mut p.torso_percent),
        ("shoulderPercent", true, &mut p.shoulder_percent),
        ("hipPercent", true, &mut p.hip_percent),
    ]
}

pub(super) fn game_shifts(p: &mut GameProportions) -> [(&'static str, bool, &mut f32); 5] {
    [
        ("elbowShift", true, &mut p.elbow_shift.0),
        ("kneeShift", true, &mut p.knee_shift.0),
        ("ankleHeight", false, &mut p.ankle_height.0),
        ("ankleShift", false, &mut p.ankle_shift.0),
        ("chestShift", true, &mut p.chest_shift.0),
    ]
}

fn parse_game_proportions(
    mut fields: Object,
    complete: bool,
    legacy_v2_defaults: bool,
) -> Result<GameProportions, ConfigError> {
    let mut p = GameProportions::default();
    for (key, required, target) in game_scales(&mut p) {
        if let Some(value) = fields.remove(key) {
            *target = value
                .as_i32()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(|| ConfigError::schema(key))?;
        } else if complete && required {
            return Err(ConfigError::schema(key));
        }
    }
    for (key, required, target) in game_shifts(&mut p) {
        if let Some(value) = fields.remove(key) {
            *target = value.as_f32().ok_or_else(|| ConfigError::schema(key))?;
        } else if complete && required {
            return Err(ConfigError::schema(key));
        }
    }
    if let Some(value) = fields.remove("hipAnchor") {
        p.hip_anchor = value
            .as_str()
            .and_then(HipOutputAnchor::parse)
            .or_else(|| HipOutputAnchor::from_percent(value.as_i32()?.try_into().ok()?))
            .ok_or_else(|| ConfigError::schema("hipAnchor"))?;
    }
    let raw_chest_anchor = fields.remove("chestAnchor");
    let raw_chest_rotation = fields.remove("chestRotationPercent");
    if let Some(value) = &raw_chest_anchor {
        p.chest_anchor = value
            .as_str()
            .and_then(ChestOutputAnchor::parse)
            .ok_or_else(|| ConfigError::schema("chestAnchor"))?;
    } else if legacy_v2_defaults && raw_chest_rotation.is_some() {
        p.chest_anchor = ChestOutputAnchor::Upper;
    }
    if let Some(value) = &raw_chest_rotation {
        p.chest_rotation_percent = value
            .as_i32()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| ConfigError::schema("chestRotationPercent"))?;
    } else if legacy_v2_defaults && raw_chest_anchor.is_some() {
        p.chest_rotation_percent = 0;
    }
    if let Some(value) = fields.remove("ankleMode") {
        p.ankle_mode = value
            .as_str()
            .and_then(AnkleOffsetMode::parse)
            .ok_or_else(|| ConfigError::schema("ankleMode"))?;
    }
    if !fields.is_empty() {
        return Err(ConfigError::schema("invalid game proportions"));
    }
    Ok(p)
}

fn encode_game_proportions(mut p: GameProportions, complete: bool) -> Result<Object, ConfigError> {
    let mut fields = Object::new();
    for (key, _, scale) in game_scales(&mut p) {
        if complete || key == "armPercent" || *scale != 100 {
            fields.insert(key.to_owned(), i32::from(*scale).into());
        }
    }
    for (key, _, shift) in game_shifts(&mut p) {
        if complete || *shift != 0.0 {
            fields.insert(key.to_owned(), float(*shift)?);
        }
    }
    if p.hip_anchor != HipOutputAnchor::default() {
        let canonical = HipOutputAnchor::from_percent(p.hip_anchor.percent())
            .ok_or_else(|| ConfigError::schema("hipAnchor"))?;
        let anchor = match canonical {
            HipOutputAnchor::Custom(percent) => i32::from(percent).into(),
            anchor => anchor.as_str().into(),
        };
        fields.insert("hipAnchor".to_owned(), anchor);
    }
    if p.chest_anchor != ChestOutputAnchor::default() {
        fields.insert("chestAnchor".to_owned(), p.chest_anchor.as_str().into());
    }
    if p.chest_rotation_percent != GameOffsets::DEFAULT_CHEST_ROTATION_PERCENT {
        fields.insert(
            "chestRotationPercent".to_owned(),
            i32::from(p.chest_rotation_percent).into(),
        );
    }
    if p.ankle_mode != AnkleOffsetMode::default() {
        fields.insert("ankleMode".to_owned(), p.ankle_mode.as_str().into());
    }
    Ok(fields)
}

fn parse_game_offsets(
    mut fields: Object,
    legacy_v2_defaults: bool,
) -> Result<GameOffsets, ConfigError> {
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
    if let Some(value) = fields.remove("footAnchor") {
        offsets.foot_anchor = value
            .as_str()
            .and_then(FootOutputAnchor::parse)
            .ok_or_else(|| ConfigError::schema("footAnchor"))?;
    }
    if let Some(value) = fields.remove("points") {
        offsets.points = parse_game_points(value)?;
    }
    offsets = offsets.with_proportions(parse_game_proportions(fields, false, legacy_v2_defaults)?);
    if !offsets.is_valid() {
        return Err(ConfigError::schema("invalid game offsets"));
    }
    Ok(offsets)
}

fn parse_game_points(
    value: Value,
) -> Result<[BindingOffset; GAME_OFFSET_BONES.len()], ConfigError> {
    let Value::Object(mut points) = value else {
        return Err(ConfigError::schema("points"));
    };
    let mut offsets = [BindingOffset::default(); GAME_OFFSET_BONES.len()];
    for (bone, point) in GAME_OFFSET_BONES.into_iter().zip(&mut offsets) {
        if let Some(value) = points.remove(bone_name(bone)) {
            let [up, forward] = coordinates(&value, OFFSET_AXES)?;
            *point = BindingOffset {
                up: Metres(up),
                forward: Metres(forward),
            };
        }
    }
    if !points.is_empty() {
        return Err(ConfigError::schema("invalid game offsets"));
    }
    Ok(offsets)
}

fn encode_game_points(
    offsets: &[BindingOffset; GAME_OFFSET_BONES.len()],
) -> Result<Value, ConfigError> {
    let mut points = Object::new();
    for (bone, &point) in GAME_OFFSET_BONES.into_iter().zip(offsets) {
        if point != BindingOffset::default() {
            points.insert(
                bone_name(bone).to_owned(),
                vector(OFFSET_AXES, [point.up.0, point.forward.0])?,
            );
        }
    }
    Ok(Value::Object(points))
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

fn proportion_bounds(name: &str) -> (f32, f32) {
    match name {
        "FOOT_SHIFT" => (-0.5, 0.5),
        "FOOT_DISTANCE" => (0.0, 0.25),
        _ => (0.0, 2.5),
    }
}

fn proportions_match(a: &SkeletonProportions, b: &SkeletonProportions) -> bool {
    let mut a_copy = *a;
    let mut b_copy = *b;
    proportion_fields(&mut a_copy)
        .into_iter()
        .zip(proportion_fields(&mut b_copy))
        .all(|((_, va), (_, vb))| (*va - *vb).abs() <= 1e-4)
}

fn is_default_shape(p: &SkeletonProportions) -> bool {
    let eye = p.eye_height();
    eye.0.is_finite()
        && eye.0 > 1e-4
        && proportions_match(p, &SkeletonProportions::for_eye_height(eye))
}

fn renormalize_eye_height(p: &mut SkeletonProportions, target_eye: f32) {
    let target = f64::from(target_eye);
    let mut bones: [(&mut f32, f64); 9] = [
        (&mut p.neck, 2.5),
        (&mut p.upper_chest, 2.5),
        (&mut p.lower_chest, 2.5),
        (&mut p.upper_waist, 2.5),
        (&mut p.lower_waist, 2.5),
        (&mut p.hip, 2.5),
        (&mut p.upper_leg, 2.5),
        (&mut p.lower_leg, 2.5),
        (&mut p.foot_distance, 0.25),
    ];
    for _ in 0..9 {
        let sum: f64 = bones.iter().map(|(v, _)| f64::from(**v)).sum();
        let diff = target - sum;
        if diff.abs() <= 1e-6 {
            break;
        }
        let weight_sum: f64 = bones
            .iter()
            .filter(|(v, max)| {
                if diff > 0.0 {
                    f64::from(**v) < *max - 1e-7
                } else {
                    f64::from(**v) > 1e-7
                }
            })
            .map(|(v, _)| f64::from(**v).max(1e-4))
            .sum();
        if weight_sum <= 0.0 {
            break;
        }
        for (v, max) in &mut bones {
            let cur = f64::from(**v);
            let eligible = if diff > 0.0 {
                cur < *max - 1e-7
            } else {
                cur > 1e-7
            };
            if eligible {
                let share = diff * (cur.max(1e-4) / weight_sum);
                **v = (cur + share).clamp(0.0, *max) as f32;
            }
        }
    }
}

fn known_proportion_range(name: &str) -> Option<(f32, f32)> {
    match name {
        "FOOT_SHIFT" => Some((-0.5, 0.5)),
        "NECK" | "UPPER_CHEST" | "LOWER_CHEST" | "UPPER_WAIST" | "LOWER_WAIST" | "HIP"
        | "HIPS_WIDTH" | "UPPER_LEG" | "LOWER_LEG" | "FOOT_DISTANCE" | "FOOT_LENGTH"
        | "SHOULDERS_DISTANCE" | "SHOULDERS_WIDTH" | "UPPER_ARM" | "LOWER_ARM" | "HAND" => {
            Some((0.0, 2.5))
        }
        _ => None,
    }
}

fn leg_length_bounds(available: f32, fallback_leg: f32) -> (f32, f32) {
    if !available.is_finite() || available <= 0.0 {
        return (0.0, 0.0);
    }
    if available <= 0.05 {
        let v = fallback_leg.clamp(0.0, available.min(5.0));
        return (v, v);
    }
    let t_min = (available * 0.28).max(0.15).min(available * 0.45);
    let l_min = (available * 0.35)
        .max(0.25)
        .max((available - 12.5).max(0.0))
        .min(available - t_min)
        .min(5.0);
    let l_max = (available - t_min).min(5.0).max(l_min);
    (l_min, l_max)
}

fn shin_length_bounds(l: f32, fallback_lower: f32) -> (f32, f32) {
    if !l.is_finite() || l <= 0.0 {
        return (0.0, 0.0);
    }
    if l <= 0.05 {
        let v = fallback_lower.clamp(0.0, l.min(2.5));
        return (v, v);
    }
    let min_seg = (l * 0.32).max(0.12).min(l * 0.48);
    let s_min = min_seg.max((l - 2.5).max(0.0)).min(2.5);
    let s_max = (l - min_seg).min(2.5).max(s_min);
    (s_min, s_max)
}

fn macro_bounds(p: &SkeletonProportions) -> MacroProportions {
    let f = p.foot_distance.max(0.0);
    let t = (p.upper_chest + p.lower_chest + p.upper_waist + p.lower_waist + p.hip).max(0.0);
    let l = (p.upper_leg + p.lower_leg).max(0.0);
    let lower = p.lower_leg.max(0.0);
    let available = (t + l).max(0.0);
    let (l_min, l_max) = leg_length_bounds(available, l);
    let (s_min, s_max) = shin_length_bounds(l, lower);
    let hip_height = l + f;
    let knee_height = lower + f;
    MacroProportions {
        hip_height_metres: hip_height,
        hip_min_metres: (l_min + f).min(hip_height),
        hip_max_metres: (l_max + f).max(hip_height),
        knee_height_metres: knee_height,
        knee_min_metres: (s_min + f).min(knee_height),
        knee_max_metres: (s_max + f).max(knee_height),
        leg_ratio: if available > 1e-5 { l / available } else { 0.5 },
        knee_ratio: if l > 1e-5 { lower / l } else { 0.5 },
    }
}
