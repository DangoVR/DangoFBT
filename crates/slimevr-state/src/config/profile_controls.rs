use slimevr_domain::{Metres, SkeletonProportions};

use super::json::get_float;
use super::user::proportion_fields;
use super::{ConfigError, MIN_USER_HEIGHT, SettingsProfile, StayAlignedPoseConfig, UserProfile};
use crate::codec::Value;

/// Fixed 9-bone proportion patch produced by AutoBone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoBoneProportionPatch {
    pub neck: f32,
    pub upper_chest: f32,
    pub lower_chest: f32,
    pub upper_waist: f32,
    pub lower_waist: f32,
    pub hip: f32,
    pub hips_width: f32,
    pub upper_leg: f32,
    pub lower_leg: f32,
}

/// A settings profile keyboard shortcut. The persisted `delay` is in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct KeybindConfig {
    pub id: String,
    pub binding: String,
    pub delay_secs: f32,
}

impl SettingsProfile {
    pub fn keybinds(&self) -> Vec<KeybindConfig> {
        self.fields["keybinds"]
            .as_array()
            .expect("validated keybind list")
            .iter()
            .map(|item| {
                let fields = item.as_object().expect("validated keybind");
                KeybindConfig {
                    id: fields["id"]
                        .as_str()
                        .expect("validated keybind ID")
                        .to_owned(),
                    binding: fields["binding"]
                        .as_str()
                        .expect("validated binding")
                        .to_owned(),
                    delay_secs: get_float(fields, "delay", 0.0).expect("validated keybind delay"),
                }
            })
            .collect()
    }

    pub fn set_keybind(
        &mut self,
        id: &str,
        binding: &str,
        delay_secs: f32,
    ) -> Result<bool, ConfigError> {
        if !(0.0..=60.0).contains(&delay_secs) {
            return Err(ConfigError::schema(
                "keybind delay must be between 0 and 60 seconds",
            ));
        }
        let fields = self
            .array_mut("keybinds")
            .iter_mut()
            .find_map(|item| {
                let fields = item.as_object_mut().expect("validated keybind");
                (fields["id"].as_str() == Some(id)).then_some(fields)
            })
            .ok_or_else(|| ConfigError::schema("unknown keybind ID"))?;
        let delay_changed = get_float(fields, "delay", 0.0)? != delay_secs;
        let Some(Value::String(stored)) = fields.get_mut("binding") else {
            unreachable!("validated keybind binding")
        };
        let binding_changed = stored.as_str() != binding;
        if binding_changed {
            binding.clone_into(stored);
        }
        if delay_changed {
            let delay = Value::Number(delay_secs.to_string());
            match fields.get_mut("delay") {
                Some(slot) => *slot = delay,
                None => {
                    fields.insert("delay".into(), delay);
                }
            }
        }
        Ok(binding_changed || delay_changed)
    }

    pub fn vmc_vrm_json(&self) -> Option<&str> {
        self.field("vmcConfig", "vrmJson").as_str()
    }

    pub fn set_vmc_vrm_json(&mut self, vrm_json: Option<String>) -> bool {
        let slot = self.field_mut("vmcConfig", "vrmJson");
        if slot.as_str() == vrm_json.as_deref() {
            return false;
        }
        *slot = vrm_json.map_or(Value::Null, Value::String);
        true
    }

    pub fn muted_vrc_warnings(&self) -> Vec<String> {
        self.muted_ids("mutedVRCWarnings")
            .map(str::to_owned)
            .collect()
    }

    pub fn vrc_warning_muted(&self, id: &str) -> bool {
        self.muted_ids("mutedVRCWarnings").any(|item| item == id)
    }

    pub fn set_vrc_warning_muted(&mut self, id: &str, muted: bool) -> bool {
        self.set_muted_id("mutedVRCWarnings", id, muted)
    }
}

impl UserProfile {
    /// Validates the entire batch before changing any measurements. A reset starts
    /// from the defaults at the current eye height; later entries override earlier ones.
    pub fn set_proportions(
        &mut self,
        updates: &[(&str, f32)],
        reset_to_defaults: bool,
    ) -> Result<bool, ConfigError> {
        self.set_proportions_iter(updates.iter().copied(), reset_to_defaults)
    }

    /// Accepts borrowed measurements directly from a command's boxed strings.
    pub fn set_proportions_iter<'a>(
        &mut self,
        updates: impl IntoIterator<Item = (&'a str, f32)>,
        reset_to_defaults: bool,
    ) -> Result<bool, ConfigError> {
        let mut defaults = if reset_to_defaults {
            SkeletonProportions::for_eye_height(Metres(self.user_height))
        } else {
            SkeletonProportions::DEFAULT
        };
        let mut pending = proportion_fields(&mut defaults)
            .map(|(key, default)| (key, reset_to_defaults.then_some(*default)));
        for (key, metres) in updates {
            let (_, slot) = pending
                .iter_mut()
                .find(|(known, _)| *known == key)
                .ok_or_else(|| ConfigError::schema("unknown bone proportion"))?;
            let range = if key == "FOOT_SHIFT" {
                -0.5..=0.5
            } else {
                0.0..=2.5
            };
            if !range.contains(&metres) {
                return Err(ConfigError::schema("bone proportion out of range"));
            }
            *slot = Some(metres);
        }
        let mut changed = false;
        for &(key, desired) in &pending {
            let Some(value) = desired else { continue };
            match self.proportions.get_mut(key) {
                Some(stored) if *stored == value => continue,
                Some(stored) => *stored = value,
                None => {
                    self.proportions.insert(key.to_owned(), value);
                }
            }
            changed = true;
        }
        // A reset replaces the measurements, including any unrecognized keys loaded from disk.
        if reset_to_defaults && self.proportions.len() > pending.len() {
            self.proportions
                .retain(|key, _| pending.iter().any(|(name, _)| key == *name));
            changed = true;
        }
        Ok(changed)
    }

    /// Atomically validates and writes the 9 AutoBone-estimated measurements (plus optional updated
    /// eye height in metres) while preserving the other 7 resolved measurements and any unknown
    /// disk keys verbatim.
    pub fn apply_autobone_proportions(
        &mut self,
        patch: AutoBoneProportionPatch,
        new_eye_height: Option<f32>,
    ) -> Result<bool, ConfigError> {
        let updates = [
            ("NECK", patch.neck),
            ("UPPER_CHEST", patch.upper_chest),
            ("LOWER_CHEST", patch.lower_chest),
            ("UPPER_WAIST", patch.upper_waist),
            ("LOWER_WAIST", patch.lower_waist),
            ("HIP", patch.hip),
            ("HIPS_WIDTH", patch.hips_width),
            ("UPPER_LEG", patch.upper_leg),
            ("LOWER_LEG", patch.lower_leg),
        ];
        for (_, metres) in updates {
            if !metres.is_finite() || !(0.0..=2.5).contains(&metres) {
                return Err(ConfigError::schema("bone proportion out of range"));
            }
        }
        if let Some(eye_height) = new_eye_height
            && (!eye_height.is_finite() || !(MIN_USER_HEIGHT..=2.5).contains(&eye_height))
        {
            return Err(ConfigError::schema("invalid eye height"));
        }

        // Snapshot all 8 non-AutoBone measurements BEFORE updating user_height so height-derived
        // defaults on arms, shoulders, and feet do not shift unexpectedly.
        let before = self.skeleton_proportions();
        let preserved = [
            ("FOOT_DISTANCE", before.foot_distance),
            ("FOOT_LENGTH", before.foot_length),
            ("FOOT_SHIFT", before.foot_shift),
            ("SHOULDERS_DISTANCE", before.shoulders_distance),
            ("SHOULDERS_WIDTH", before.shoulders_width),
            ("UPPER_ARM", before.upper_arm),
            ("LOWER_ARM", before.lower_arm),
            ("HAND", before.hand),
        ];

        let height_changed =
            new_eye_height.is_some_and(|h| (h - self.user_height).abs() > f32::EPSILON);
        let auto_changed = updates
            .iter()
            .any(|&(key, val)| self.proportions.get(key).copied() != Some(val));
        let preserved_changed = height_changed
            && preserved
                .iter()
                .any(|&(key, val)| self.proportions.get(key).copied() != Some(val));

        if !height_changed && !auto_changed && !preserved_changed {
            return Ok(false);
        }

        if height_changed {
            self.user_height = new_eye_height.expect("checked height_changed");
            for (key, val) in preserved {
                self.proportions.insert(key.to_owned(), val);
            }
        }
        for (key, val) in updates {
            self.proportions.insert(key.to_owned(), val);
        }
        Ok(true)
    }

    pub fn set_stay_aligned_pose_enabled(
        &mut self,
        key: &str,
        enabled: bool,
    ) -> Result<bool, ConfigError> {
        let has_default = has_pose_default(key)
            .ok_or_else(|| ConfigError::schema("unknown Stay Aligned pose"))?;
        let pose = self.stay_aligned_poses.get_mut(key);
        let (was_enabled, recorded) = pose
            .as_ref()
            .map_or((has_default, false), |p| (p.enabled, p.recorded));
        if was_enabled == enabled {
            return Ok(false);
        }
        if enabled && !recorded && !has_default {
            return Err(ConfigError::schema("Stay Aligned pose is not recorded"));
        }
        if let Some(pose) = pose {
            pose.enabled = enabled;
        } else {
            self.stay_aligned_poses.insert(
                key.to_owned(),
                StayAlignedPoseConfig {
                    enabled,
                    ..Default::default()
                },
            );
        }
        Ok(true)
    }

    /// Removing the stored pose restores its implicit default (enabled only for kneeling).
    pub fn reset_stay_aligned_pose(&mut self, key: &str) -> bool {
        has_pose_default(key).is_some() && self.stay_aligned_poses.remove(key).is_some()
    }
}

fn has_pose_default(key: &str) -> Option<bool> {
    match key {
        "KNEELING" => Some(true),
        "STANDING" | "SITTING" | "FLAT" => Some(false),
        _ => None,
    }
}
