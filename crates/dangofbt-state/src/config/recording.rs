use std::collections::BTreeMap;
use std::mem;

use bincode::{
    Decode, Encode,
    de::Decoder,
    enc::Encoder,
    error::{DecodeError, EncodeError},
};
use dangofbt_domain::{
    AnkleOffsetMode, BindingOffset, ChestOutputAnchor, EyeHeightSource, FootOutputAnchor,
    GAME_OFFSET_BONES, GameAvatar, GameOffsets, GameProportions, HipOutputAnchor, RecordingAliases,
    valid_game_avatar_id,
};

use super::ui_fields::{UI_FIELDS, UiField, find_ui_field, parse_ui_value, ui_slot_mut};
use super::user::{game_scales, game_shifts};
use super::{
    DevicesConfig, GlobalConfig, SettingsProfile, UserProfile, bone_name, parse_bone,
    proportion_fields,
};
use crate::ChecklistStep;
use crate::codec::{self, Value};

impl Encode for SettingsProfile {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<(), EncodeError> {
        self.to_json().encode(encoder)
    }
}

impl<Context> Decode<Context> for SettingsProfile {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let json = String::decode(decoder)?;
        Self::from_json(&json).map_err(|_| DecodeError::Other("invalid recording settings"))
    }
}

bincode::impl_borrow_decode!(SettingsProfile);

// The v2 profile has four fields. Keep offset metadata in the wire map only: replay
// needs it to distinguish an unchanged edit from one that schedules a save.
const GAME_ENABLED: &str = "gameOffsets.enabled";
const GAME_ARM_PERCENT: &str = "gameOffsets.armPercent";
const GAME_LEG_PERCENT: &str = "gameOffsets.legPercent";
const GAME_TORSO_PERCENT: &str = "gameOffsets.torsoPercent";
const GAME_SHOULDER_PERCENT: &str = "gameOffsets.shoulderPercent";
const GAME_HIP_PERCENT: &str = "gameOffsets.hipPercent";
const GAME_CHEST_SHIFT: &str = "gameOffsets.chestShift";
const AVATAR_PREFIX: &str = "gameAvatars.";
const GAME_ELBOW_SHIFT: &str = "gameOffsets.elbowShift";
const GAME_KNEE_SHIFT: &str = "gameOffsets.kneeShift";
const GAME_ANKLE_HEIGHT: &str = "gameOffsets.ankleHeight";
const GAME_ANKLE_SHIFT: &str = "gameOffsets.ankleShift";
const GAME_PROPORTIONS_ENABLED: &str = "gameOffsets.proportionsEnabled";
const GAME_POINTS_ENABLED: &str = "gameOffsets.pointsEnabled";
const GAME_FOOT_ANCHOR: &str = "gameOffsets.footAnchor";
const GAME_HIP_ANCHOR: &str = "gameOffsets.hipAnchor";
const CUSTOM_HIP_BASE: f32 = 100.0;
const GAME_CHEST_ANCHOR: &str = "gameOffsets.chestAnchor";
const GAME_CHEST_ROTATION: &str = "gameOffsets.chestRotationPercent";
const POINT_FIELDS: usize = 2 * GAME_OFFSET_BONES.len();
const GAME_ANKLE_MODE: &str = "gameOffsets.ankleMode";
const MOUNT_PREFIX: &str = "mountPositions.";
const STANDING_HEIGHT: &str = "height.standing";
const EYE_SOURCE: &str = "height.eyeSource";

fn encode_points<E: Encoder>(
    encoder: &mut E,
    prefix: &str,
    points: &[BindingOffset; GAME_OFFSET_BONES.len()],
) -> Result<(), EncodeError> {
    for (bone, offset) in GAME_OFFSET_BONES.into_iter().zip(points) {
        let name = bone_name(bone);
        (format!("{prefix}.{name}.up"), offset.up.0).encode(encoder)?;
        (format!("{prefix}.{name}.forward"), offset.forward.0).encode(encoder)?;
    }
    Ok(())
}

fn decode_points(
    fields: &mut BTreeMap<String, f32>,
    prefix: &str,
) -> Result<[BindingOffset; GAME_OFFSET_BONES.len()], DecodeError> {
    let mut points = [BindingOffset::default(); GAME_OFFSET_BONES.len()];
    for (bone, offset) in GAME_OFFSET_BONES.into_iter().zip(&mut points) {
        let name = bone_name(bone);
        for (axis, value) in [("up", &mut offset.up.0), ("forward", &mut offset.forward.0)] {
            *value = fields
                .remove(&format!("{prefix}.{name}.{axis}"))
                .ok_or(DecodeError::Other("incomplete recorded game offsets"))?;
        }
    }
    Ok(points)
}

impl Encode for UserProfile {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<(), EncodeError> {
        self.version.encode(encoder)?;
        self.user_height.encode(encoder)?;
        let game = &self.game_offsets;
        let defaults = GameOffsets::default();
        let write_game = *game
            != GameOffsets {
                foot_anchor: game.foot_anchor,
                ..defaults
            };
        let foot_anchor = match game.foot_anchor {
            FootOutputAnchor::Classic => None,
            FootOutputAnchor::Instep => Some((GAME_FOOT_ANCHOR, 1.0_f32)),
            FootOutputAnchor::Ankle => Some((GAME_FOOT_ANCHOR, 2.0_f32)),
        };
        let hip_tag = |anchor: HipOutputAnchor| match anchor.percent() {
            0 => 0.0_f32,
            50 => 1.0,
            100 => 2.0,
            percent => CUSTOM_HIP_BASE + f32::from(percent),
        };
        let chest_tag = |anchor| match anchor {
            ChestOutputAnchor::Upper => 0.0_f32,
            ChestOutputAnchor::Center => 1.0,
            ChestOutputAnchor::Lower => 2.0,
        };
        let ankle_tag = |mode| match mode {
            AnkleOffsetMode::Skeleton => 0.0_f32,
            AnkleOffsetMode::Tracker => 1.0,
        };
        let optional = [
            (game.arm_percent != defaults.arm_percent)
                .then_some((GAME_ARM_PERCENT, f32::from(game.arm_percent))),
            (game.leg_percent != defaults.leg_percent)
                .then_some((GAME_LEG_PERCENT, f32::from(game.leg_percent))),
            (game.torso_percent != defaults.torso_percent)
                .then_some((GAME_TORSO_PERCENT, f32::from(game.torso_percent))),
            (game.shoulder_percent != defaults.shoulder_percent)
                .then_some((GAME_SHOULDER_PERCENT, f32::from(game.shoulder_percent))),
            (game.hip_percent != defaults.hip_percent)
                .then_some((GAME_HIP_PERCENT, f32::from(game.hip_percent))),
            (game.chest_shift.0 != 0.0).then_some((GAME_CHEST_SHIFT, game.chest_shift.0)),
            (game.elbow_shift.0 != 0.0).then_some((GAME_ELBOW_SHIFT, game.elbow_shift.0)),
            (game.knee_shift.0 != 0.0).then_some((GAME_KNEE_SHIFT, game.knee_shift.0)),
            (game.ankle_height.0 != 0.0).then_some((GAME_ANKLE_HEIGHT, game.ankle_height.0)),
            (game.ankle_shift.0 != 0.0).then_some((GAME_ANKLE_SHIFT, game.ankle_shift.0)),
            (game.hip_anchor != defaults.hip_anchor)
                .then_some((GAME_HIP_ANCHOR, hip_tag(game.hip_anchor))),
            (write_game && game.chest_anchor != ChestOutputAnchor::Upper)
                .then_some((GAME_CHEST_ANCHOR, chest_tag(game.chest_anchor))),
            (write_game && game.chest_rotation_percent != 0)
                .then_some((GAME_CHEST_ROTATION, f32::from(game.chest_rotation_percent))),
            (game.ankle_mode != defaults.ankle_mode)
                .then_some((GAME_ANKLE_MODE, ankle_tag(game.ankle_mode))),
            (!game.proportions_enabled).then_some((GAME_PROPORTIONS_ENABLED, 0.0)),
            (!game.points_enabled).then_some((GAME_POINTS_ENABLED, 0.0)),
        ];
        let heights = [
            self.standing_height.map(|h| (STANDING_HEIGHT, h)),
            match self.eye_height_source {
                EyeHeightSource::Unknown => None,
                EyeHeightSource::Estimated => Some((EYE_SOURCE, 1.0_f32)),
                EyeHeightSource::Measured => Some((EYE_SOURCE, 2.0)),
                EyeHeightSource::Manual => Some((EYE_SOURCE, 3.0)),
            },
        ];
        let avatar_tags = |p: &GameProportions| {
            [
                Some(("hipAnchor", hip_tag(p.hip_anchor))),
                Some(("ankleMode", ankle_tag(p.ankle_mode))),
                (p.chest_anchor != ChestOutputAnchor::Upper)
                    .then_some(("chestAnchor", chest_tag(p.chest_anchor))),
                (p.chest_rotation_percent != 0)
                    .then_some(("chestRotationPercent", f32::from(p.chest_rotation_percent))),
            ]
            .into_iter()
            .flatten()
        };
        let metadata = usize::from(write_game) * (1 + POINT_FIELDS)
            + optional.iter().flatten().count()
            + usize::from(foot_anchor.is_some())
            + heights.iter().flatten().count()
            + 3 * self.mount_positions.len()
            + self
                .game_avatars
                .values()
                .map(|avatar| {
                    10 + avatar_tags(&avatar.proportions).count()
                        + POINT_FIELDS * usize::from(avatar.points.is_some())
                })
                .sum::<usize>();
        (self.proportions.len() + metadata).encode(encoder)?;
        for entry in &self.proportions {
            entry.encode(encoder)?;
        }
        for entry in heights.into_iter().flatten() {
            entry.encode(encoder)?;
        }
        for (&bone, &point) in &self.mount_positions {
            if !Self::valid_mount_position(point) {
                return Err(EncodeError::Other("invalid mount position"));
            }
            for (axis, value) in ["x", "y", "z"].into_iter().zip(point) {
                (format!("{MOUNT_PREFIX}{}.{axis}", bone_name(bone)), value).encode(encoder)?;
            }
        }
        if let Some(entry) = foot_anchor {
            entry.encode(encoder)?;
        }
        if write_game {
            if game.avatar_points || !game.is_valid() {
                return Err(EncodeError::Other("invalid game offsets"));
            }
            let enabled = if game.enabled { 1.0_f32 } else { 0.0 };
            (GAME_ENABLED, enabled).encode(encoder)?;
            for entry in optional.into_iter().flatten() {
                entry.encode(encoder)?;
            }
            encode_points(encoder, "gameOffsets", &game.points)?;
        }
        for (id, value) in &self.game_avatars {
            let mut p = value.proportions;
            if !valid_game_avatar_id(id) || !value.is_valid() {
                return Err(EncodeError::Other("invalid game avatar"));
            }
            for (key, _, scale) in game_scales(&mut p) {
                (format!("{AVATAR_PREFIX}{id}.{key}"), f32::from(*scale)).encode(encoder)?;
            }
            for (key, _, shift) in game_shifts(&mut p) {
                (format!("{AVATAR_PREFIX}{id}.{key}"), *shift).encode(encoder)?;
            }
            for (key, tag) in avatar_tags(&p) {
                (format!("{AVATAR_PREFIX}{id}.{key}"), tag).encode(encoder)?;
            }
            if let Some(points) = &value.points {
                encode_points(encoder, &format!("{AVATAR_PREFIX}{id}.points"), points)?;
            }
        }
        self.glove.encode(encoder)
    }
}

impl<Context> Decode<Context> for UserProfile {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let version = i32::decode(decoder)?;
        let user_height = f32::decode(decoder)?;
        let mut proportions = BTreeMap::<String, f32>::decode(decoder)?;
        let standing_height = proportions.remove(STANDING_HEIGHT);
        if standing_height.is_some_and(|h| !Self::valid_standing_height(h)) {
            return Err(DecodeError::Other("invalid recorded standing height"));
        }
        let eye_height_source = match proportions.remove(EYE_SOURCE) {
            None => EyeHeightSource::Unknown,
            Some(1.0) => EyeHeightSource::Estimated,
            Some(2.0) => EyeHeightSource::Measured,
            Some(3.0) => EyeHeightSource::Manual,
            _ => return Err(DecodeError::Other("invalid recorded eye height source")),
        };
        let mut mount_positions = BTreeMap::new();
        let invalid_mount = || DecodeError::Other("invalid recorded mount position");
        while let Some(suffix) = proportions
            .keys()
            .find_map(|key| key.strip_prefix(MOUNT_PREFIX))
        {
            let (name, _) = suffix.split_once('.').ok_or_else(invalid_mount)?;
            let bone = parse_bone(name).ok_or_else(invalid_mount)?;
            let mut point = [0.0; 3];
            for (axis, value) in ["x", "y", "z"].into_iter().zip(&mut point) {
                *value = proportions
                    .remove(&format!("{MOUNT_PREFIX}{}.{axis}", bone_name(bone)))
                    .ok_or_else(invalid_mount)?;
            }
            if !Self::valid_mount_position(point) {
                return Err(invalid_mount());
            }
            mount_positions.insert(bone, point);
        }
        let mut game_offsets = GameOffsets {
            foot_anchor: FootOutputAnchor::Classic,
            chest_anchor: if version < 3 {
                ChestOutputAnchor::Upper
            } else {
                ChestOutputAnchor::default()
            },
            chest_rotation_percent: if version < 3 {
                0
            } else {
                GameOffsets::DEFAULT_CHEST_ROTATION_PERCENT
            },
            ..GameOffsets::default()
        };
        let invalid = || DecodeError::Other("invalid recorded game offsets");
        let percent = |value: f32| {
            if value.fract() != 0.0 || !(0.0..=255.0).contains(&value) {
                return Err(invalid());
            }
            Ok(value as u8)
        };
        let hip_anchor = |value| match value {
            None | Some(0.0) => Ok(HipOutputAnchor::Legs),
            Some(1.0) => Ok(HipOutputAnchor::Pelvis),
            Some(2.0) => Ok(HipOutputAnchor::Waist),
            Some(tag) if tag > CUSTOM_HIP_BASE && tag < CUSTOM_HIP_BASE + 100.0 => {
                HipOutputAnchor::from_percent(percent(tag - CUSTOM_HIP_BASE)?).ok_or_else(invalid)
            }
            _ => Err(invalid()),
        };
        let chest_anchor = |value| match value {
            None | Some(0.0) => Ok(ChestOutputAnchor::Upper),
            Some(1.0) => Ok(ChestOutputAnchor::Center),
            Some(2.0) => Ok(ChestOutputAnchor::Lower),
            _ => Err(invalid()),
        };
        let ankle_mode = |value| match value {
            None | Some(0.0) => Ok(AnkleOffsetMode::Skeleton),
            Some(1.0) => Ok(AnkleOffsetMode::Tracker),
            _ => Err(invalid()),
        };
        if let Some(value) = proportions.remove(GAME_FOOT_ANCHOR) {
            game_offsets.foot_anchor = match value {
                0.0 => FootOutputAnchor::Classic,
                1.0 => FootOutputAnchor::Instep,
                2.0 => FootOutputAnchor::Ankle,
                _ => return Err(invalid()),
            };
        }
        if let Some(value) = proportions.remove(GAME_ARM_PERCENT) {
            game_offsets.arm_percent = percent(value)?;
        }
        if let Some(enabled) = proportions.remove(GAME_ENABLED) {
            let switch = |value| match value {
                0.0 => Ok(false),
                1.0 => Ok(true),
                _ => Err(invalid()),
            };
            game_offsets.enabled = switch(enabled)?;
            game_offsets.chest_anchor = ChestOutputAnchor::Upper;
            game_offsets.chest_rotation_percent = 0;
            game_offsets.proportions_enabled =
                switch(proportions.remove(GAME_PROPORTIONS_ENABLED).unwrap_or(1.0))?;
            game_offsets.points_enabled =
                switch(proportions.remove(GAME_POINTS_ENABLED).unwrap_or(1.0))?;
            for (key, target) in [
                (GAME_LEG_PERCENT, &mut game_offsets.leg_percent),
                (GAME_TORSO_PERCENT, &mut game_offsets.torso_percent),
                (GAME_SHOULDER_PERCENT, &mut game_offsets.shoulder_percent),
                (GAME_HIP_PERCENT, &mut game_offsets.hip_percent),
                (
                    GAME_CHEST_ROTATION,
                    &mut game_offsets.chest_rotation_percent,
                ),
            ] {
                if let Some(value) = proportions.remove(key) {
                    *target = percent(value)?;
                }
            }
            game_offsets.chest_shift.0 = proportions.remove(GAME_CHEST_SHIFT).unwrap_or_default();
            game_offsets.elbow_shift.0 = proportions.remove(GAME_ELBOW_SHIFT).unwrap_or_default();
            game_offsets.knee_shift.0 = proportions.remove(GAME_KNEE_SHIFT).unwrap_or_default();
            game_offsets.ankle_height.0 = proportions.remove(GAME_ANKLE_HEIGHT).unwrap_or_default();
            game_offsets.ankle_shift.0 = proportions.remove(GAME_ANKLE_SHIFT).unwrap_or_default();
            game_offsets.hip_anchor = hip_anchor(proportions.remove(GAME_HIP_ANCHOR))?;
            game_offsets.chest_anchor = chest_anchor(proportions.remove(GAME_CHEST_ANCHOR))?;
            game_offsets.ankle_mode = ankle_mode(proportions.remove(GAME_ANKLE_MODE))?;
            game_offsets.points = decode_points(&mut proportions, "gameOffsets")?;
        }
        if !game_offsets.is_valid()
            || proportions
                .keys()
                .any(|key| key.starts_with("gameOffsets."))
        {
            return Err(invalid());
        }
        let mut game_avatars = BTreeMap::new();
        while let Some(suffix) = proportions
            .keys()
            .find_map(|key| key.strip_prefix(AVATAR_PREFIX))
        {
            let (id, _) = suffix.split_once('.').ok_or_else(invalid)?;
            if !valid_game_avatar_id(id) {
                return Err(invalid());
            }
            let id = id.to_owned();
            let mut p = GameProportions::PHYSICAL_IDENTITY;
            for (key, required, scale) in game_scales(&mut p) {
                if let Some(value) = proportions.remove(&format!("{AVATAR_PREFIX}{id}.{key}")) {
                    *scale = percent(value)?;
                } else if required {
                    return Err(invalid());
                }
            }
            for (key, required, shift) in game_shifts(&mut p) {
                if let Some(value) = proportions.remove(&format!("{AVATAR_PREFIX}{id}.{key}")) {
                    *shift = value;
                } else if required {
                    return Err(invalid());
                }
            }
            p.hip_anchor =
                hip_anchor(proportions.remove(&format!("{AVATAR_PREFIX}{id}.hipAnchor")))?;
            p.ankle_mode =
                ankle_mode(proportions.remove(&format!("{AVATAR_PREFIX}{id}.ankleMode")))?;
            p.chest_anchor =
                chest_anchor(proportions.remove(&format!("{AVATAR_PREFIX}{id}.chestAnchor")))?;
            if let Some(value) =
                proportions.remove(&format!("{AVATAR_PREFIX}{id}.chestRotationPercent"))
            {
                p.chest_rotation_percent = percent(value)?;
            }
            let points = if proportions.contains_key(&format!("{AVATAR_PREFIX}{id}.points.HIP.up"))
            {
                Some(decode_points(
                    &mut proportions,
                    &format!("{AVATAR_PREFIX}{id}.points"),
                )?)
            } else {
                None
            };
            let avatar = GameAvatar {
                proportions: p,
                points,
            };
            if !avatar.is_valid() {
                return Err(invalid());
            }
            game_avatars.insert(id, avatar);
        }
        Ok(Self {
            version,
            user_height,
            eye_height_source,
            standing_height,
            proportions,
            glove: BTreeMap::decode(decoder)?,
            game_offsets,
            game_avatars,
            game_avatar_names: BTreeMap::new(),
            mount_positions,
        })
    }
}

bincode::impl_borrow_decode!(UserProfile);

impl GlobalConfig {
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        self.selected_settings_profile = aliases.profile(&self.selected_settings_profile);
        self.selected_user_profile = aliases.profile(&self.selected_user_profile);
        self.error_reporting = Default::default();
    }
}

impl UserProfile {
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        self.game_avatars = mem::take(&mut self.game_avatars)
            .into_iter()
            .map(|(id, value)| (aliases.avatar(&id), value))
            .collect();
        self.game_avatar_names.clear();
        let mut proportions = self.skeleton_proportions();
        let fields = proportion_fields(&mut proportions);
        self.proportions
            .retain(|key, _| fields.iter().any(|(name, _)| *name == key.as_str()));
        for glove in self.glove.values_mut() {
            aliases.hardware(&mut glove.wrist);
            aliases.hardware(&mut glove.tracker);
        }
    }
}

impl DevicesConfig {
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        self.allowed_udp_devices = mem::take(&mut self.allowed_udp_devices)
            .into_iter()
            .map(|id| aliases.network(&id))
            .collect();
        self.trackers = mem::take(&mut self.trackers)
            .into_iter()
            .map(|(id, mut tracker)| {
                tracker.custom_name = tracker.custom_name.map(|name| aliases.label(&name));
                (aliases.tracker(&id), tracker)
            })
            .collect();
        self.dongles = mem::take(&mut self.dongles)
            .into_iter()
            .map(|(id, mut dongle)| {
                dongle.custom_name = dongle.custom_name.map(|name| aliases.label(&name));
                (aliases.dongle(&id), dongle)
            })
            .collect();
    }
}

impl SettingsProfile {
    pub fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        let mut source = mem::take(self);
        for &(_, path, rule) in UI_FIELDS {
            let value = ui_slot_mut(&mut source.fields, path);
            let dest = ui_slot_mut(&mut self.fields, path);
            match rule {
                UiField::Address => *dest = "redacted".into(),
                UiField::Integer(1, 65535) => *dest = 0.into(),
                UiField::Choice(_) if path.ends_with(".bodyPart") => {
                    *dest = if value.as_str().and_then(parse_bone).is_some()
                        || value.as_str() == Some("NONE")
                    {
                        mem::replace(value, Value::Null)
                    } else {
                        Value::Null
                    };
                }
                UiField::Choice(choices)
                    if !value.as_str().is_some_and(|s| {
                        choices.iter().any(|choice| s.eq_ignore_ascii_case(choice))
                    }) => {}
                _ => mem::swap(dest, value),
            }
        }

        let routes = source.field_mut("boneRoutingConfig", "manualRoutes");
        if let Value::Object(entries) = routes {
            entries.retain(|name, outputs| {
                if let Value::Array(names) = outputs {
                    names
                        .retain(|name| matches!(name.as_str(), Some("DRIVER" | "VRC_OSC" | "VMC")));
                }
                parse_bone(name).is_some()
            });
            mem::swap(self.field_mut("boneRoutingConfig", "manualRoutes"), routes);
        }

        let steps = source.array_mut("mutedChecklistSteps");
        steps.retain(|s| {
            ChecklistStep::ALL
                .iter()
                .any(|step| s.as_str() == Some(step.name()))
        });
        mem::swap(self.array_mut("mutedChecklistSteps"), steps);
        let muted = self.array_mut("mutedVRCWarnings");
        muted.clear();
        for warning in source.muted_ids("mutedVRCWarnings") {
            muted.push(aliases.label(warning).into());
        }
        let bindings = source.array_mut("keybinds");
        let defaults = self.array_mut("keybinds");
        for binding in bindings.iter_mut() {
            let fields = binding.as_object_mut().expect("validated keybind");
            fields.retain(|name, _| matches!(name.as_str(), "id" | "binding" | "delay"));
            for name in ["id", "binding"] {
                if let Some(Value::String(text)) = fields.get_mut(name) {
                    if name == "id"
                        && defaults.iter().any(|default| {
                            default
                                .as_object()
                                .and_then(|obj| obj.get("id"))
                                .and_then(Value::as_str)
                                == Some(text.as_str())
                        })
                    {
                        continue;
                    }
                    *text = aliases.label(text);
                }
            }
        }
        mem::swap(defaults, bindings);
    }
}

/// Returns false when the command key itself is not part of the engine schema.
pub fn redact_recording_setting(key: &str, json: &mut Box<str>) -> bool {
    if key == "vrcTrackerDestination" {
        if !matches!(
            codec::parse_json(json)
                .ok()
                .as_ref()
                .and_then(Value::as_str),
            Some("driver" | "vrchat")
        ) {
            *json = "null".into();
        }
        return true;
    }
    let Ok((_, rule)) = find_ui_field(key) else {
        *json = "null".into();
        return false;
    };
    if parse_ui_value(rule, json).is_err() {
        *json = "null".into();
    } else {
        match rule {
            UiField::Address => *json = r#""redacted""#.into(),
            UiField::Integer(1, 65535) => *json = "1".into(),
            _ => {}
        }
    }
    true
}
