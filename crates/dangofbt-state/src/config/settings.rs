use std::sync::LazyLock;

use crate::codec::{self, Object, Value};

use super::actions::{
    MountingMethod, TrackerActionConfig, TrackerActionEntry, TrackerActionMethod,
};
use super::error::ConfigError;
use super::json::{parse_bone, parse_object, read_version, string_array};

pub const FALLBACK_DEADZONE_MIN_M: f32 = 0.05;
pub const FALLBACK_DEADZONE_MAX_M: f32 = 2.0;
pub const FALLBACK_INTERP_RANGE_MIN_M: f32 = 0.10;
pub const FALLBACK_INTERP_RANGE_MAX_M: f32 = 4.0;
pub const FALLBACK_INTERP_MIN_GAP_M: f32 = 0.05;

/// Validates coupled controller-tracking-fallback distance parameters.
pub fn validate_driver_fallback_range(deadzone_m: f32, range_m: f32) -> Result<(), ConfigError> {
    if !deadzone_m.is_finite()
        || !(FALLBACK_DEADZONE_MIN_M..=FALLBACK_DEADZONE_MAX_M).contains(&deadzone_m)
    {
        return Err(ConfigError::schema(
            "controllerTrackingFallbackPoseDeadzone must be within [0.05, 2.0] meters",
        ));
    }
    if !range_m.is_finite()
        || !(FALLBACK_INTERP_RANGE_MIN_M..=FALLBACK_INTERP_RANGE_MAX_M).contains(&range_m)
    {
        return Err(ConfigError::schema(
            "controllerTrackingFallbackInterpolationRange must be within [0.10, 4.0] meters",
        ));
    }
    if range_m + 1e-6 < deadzone_m + FALLBACK_INTERP_MIN_GAP_M {
        return Err(ConfigError::schema(
            "controllerTrackingFallbackInterpolationRange must exceed poseDeadzone by at least 0.05 meters",
        ));
    }
    Ok(())
}

// Keep the on-disk settings fields together. The private tree retains fields that do not
// yet need runtime access as well as new fields written by newer servers.
const SETTINGS_DEFAULTS: &str = r#"{
    "version": 3,
    "mutedVRCWarnings": ["spineModeOk"],
    "mutedChecklistSteps": [],
    "trackersConfig": {"trackerPort":6969,"globalMagEnabled":false,"timeoutDelay":15.0},
    "hidConfig": {"trackersOverHid":false},
    "boneRoutingConfig": {"automatic":true,"fallbackTracking":true,"manualRoutes":null},
    "driverConfig": {"enabled":true,"trackerOutput":true,"sendVelocity":false,"keepOutputOnExit":false,"controllerTrackingFallback":false,"controllerTrackingFallbackPoseDeadzone":0.2,"controllerTrackingFallbackInterpolation":true,"controllerTrackingFallbackInterpolationRange":0.5},
    "trackerActionConfig": {
        "yawResetAction":{"enabled":true,"delay":1.0,"bodyPart":"UPPER_CHEST","method":"BOTH","taps":2},
        "fullResetAction":{"enabled":false,"delay":1.4,"bodyPart":"LEFT_UPPER_LEG","method":"BOTH","taps":3},
        "mountingResetAction":{"enabled":false,"delay":1.0,"bodyPart":"RIGHT_UPPER_LEG","method":"BOTH","taps":3},
        "tapsTrackersOverThreshold":1
    },
    "resetsConfig": {"resetMountingFeet":false,"mountingFootYawDeg":0.0,"armsMountingResetMode":"BACK","yawResetSmoothTime":0.0,"saveMountingReset":false,"resetHmdAttitude":false,"autoLyingYawReset":true,"mountingMethod":"UNKNOWN","stepMountingAlgorithm":"ENHANCED"},
    "keybinds": [
        {"id":"FULL_RESET","binding":"CTRL+ALT+SHIFT+Y","delay":0.0},
        {"id":"YAW_RESET","binding":"CTRL+ALT+SHIFT+U","delay":0.0},
        {"id":"MOUNTING_RESET","binding":"CTRL+ALT+SHIFT+I","delay":0.0},
        {"id":"FEET_MOUNTING_RESET","binding":"CTRL+ALT+SHIFT+P","delay":0.0},
        {"id":"PAUSE_TRACKING","binding":"CTRL+ALT+SHIFT+O","delay":0.0}
    ],
    "skeletonConfig": {
        "toggles":{"floorClip":true,"skatingCorrection":true,"toeSnap":true,"footPlant":true,"mocapMode":false,"useTrackerPositions":true,"enforceConstraints":true,"adaptiveSmoothing":true},
        "ratios":{"smoothingStrength":0.15,"predictionStrength":0.2,"spineCurvature":0.75,"imputeSpineFromUpperToLower":0.5,"interpolateUpperLegsTwistWithLowerLegs":0.85,"skatingCorrectionStrength":0.5},
        "kneeAlignment":{"separationDeg":0.0,"standingLeftDeg":0.0,"standingRightDeg":0.0,"bentLeftDeg":0.0,"bentRightDeg":0.0},
        "constraintMode":"ANATOMICAL"
    },
    "vrcOscConfig": {"enabled":false,"avatarInfo":true,"useManualNetwork":false,"portIn":9001,"portOut":9000,"address":"127.0.0.1"},
    "vmcConfig": {"enabled":false,"portIn":39540,"portOut":39539,"address":"127.0.0.1","mirrorTracking":false,"anchorAtHips":true,"vrmJson":null},
    "continuousCalibrationConfig": {"enabled":true}
}"#;

static DEFAULT_SETTINGS: LazyLock<Object> = LazyLock::new(|| {
    parse_object(SETTINGS_DEFAULTS).expect("the built-in settings schema is JSON")
});

/// Settings profile data (`settings/<name>.json`). Accessors expose only runtime settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProfile {
    pub(super) fields: Object,
}

impl Default for SettingsProfile {
    fn default() -> Self {
        Self {
            fields: DEFAULT_SETTINGS.clone(),
        }
    }
}

impl SettingsProfile {
    pub const VERSION: i32 = 3;

    pub fn version(&self) -> i32 {
        self.fields["version"]
            .as_i32()
            .expect("settings version is an integer")
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let raw_version = fields.get("version").and_then(Value::as_i32);
        let version = read_version(&mut fields, Self::VERSION)?;
        fields.insert("version".to_owned(), version.into());
        migrate_legacy_settings_fields(&mut fields, raw_version);
        merge_defaults(&mut fields, &DEFAULT_SETTINGS)?;
        normalize_loaded_driver_fallback(&mut fields);
        let settings = Self { fields };
        validate_settings(&settings)?;
        Ok(settings)
    }

    pub fn to_json(&self) -> String {
        codec::encode_object(&self.fields)
    }

    pub fn mounting_method(&self) -> MountingMethod {
        self.field("resetsConfig", "mountingMethod")
            .as_str()
            .and_then(MountingMethod::from_name)
            .expect("mounting method is validated")
    }

    pub fn set_mounting_method(&mut self, method: MountingMethod) {
        self.set_field("resetsConfig", "mountingMethod", method.name().into());
    }
    pub fn reset_mounting_feet(&self) -> bool {
        self.flag("resetsConfig", "resetMountingFeet")
    }
    pub fn set_reset_mounting_feet(&mut self, enabled: bool) {
        self.set_field("resetsConfig", "resetMountingFeet", enabled.into());
    }
    pub fn mounting_foot_yaw_deg(&self) -> f32 {
        self.field("resetsConfig", "mountingFootYawDeg")
            .as_f32()
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .clamp(0.0, 30.0)
    }
    pub fn save_mounting_reset(&self) -> bool {
        self.flag("resetsConfig", "saveMountingReset")
    }
    pub fn auto_lying_yaw_reset(&self) -> bool {
        self.flag("resetsConfig", "autoLyingYawReset")
    }
    pub fn continuous_calibration_enabled(&self) -> bool {
        self.flag("continuousCalibrationConfig", "enabled")
    }
    pub fn global_mag_enabled(&self) -> bool {
        self.flag("trackersConfig", "globalMagEnabled")
    }
    pub fn trackers_over_hid(&self) -> bool {
        self.flag("hidConfig", "trackersOverHid")
    }
    pub fn set_continuous_calibration_enabled(&mut self, enabled: bool) {
        self.set_field("continuousCalibrationConfig", "enabled", enabled.into());
    }
    pub fn vrchat_avatar_info(&self) -> bool {
        self.flag("vrcOscConfig", "avatarInfo")
    }
    pub fn vrchat_osc_enabled(&self) -> bool {
        self.flag("vrcOscConfig", "enabled")
    }
    pub fn set_vrchat_osc_enabled(&mut self, enabled: bool) {
        self.set_field("vrcOscConfig", "enabled", enabled.into());
    }

    pub fn udp_timeout_delay(&self) -> f32 {
        self.field("trackersConfig", "timeoutDelay")
            .as_f32()
            .expect("validated UDP timeout")
    }

    pub fn yaw_reset_smooth_time(&self) -> f32 {
        self.field("resetsConfig", "yawResetSmoothTime")
            .as_f32()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0)
    }

    pub fn tracker_port(&self) -> u16 {
        self.field("trackersConfig", "trackerPort")
            .as_i32()
            .and_then(|port| u16::try_from(port).ok())
            .filter(|&port| port != 0)
            .unwrap_or(6969)
    }

    pub fn tracker_action_config(&self) -> TrackerActionConfig {
        let threshold = self
            .field("trackerActionConfig", "tapsTrackersOverThreshold")
            .as_i32()
            .unwrap_or(1)
            .clamp(1, 20) as usize;
        TrackerActionConfig {
            yaw: self.tracker_action_entry("yawResetAction", true, 1.0, 2),
            full: self.tracker_action_entry("fullResetAction", false, 1.4, 3),
            mounting: self.tracker_action_entry("mountingResetAction", false, 1.0, 3),
            taps_trackers_over_threshold: threshold,
        }
    }

    fn tracker_action_entry(
        &self,
        section_key: &str,
        default_enabled: bool,
        default_delay: f32,
        default_taps: u8,
    ) -> TrackerActionEntry {
        let section = self
            .field("trackerActionConfig", section_key)
            .as_object()
            .expect("validated tracker action entry");
        let enabled = section
            .get("enabled")
            .and_then(Value::as_bool)
            .unwrap_or(default_enabled);
        let delay_secs = section
            .get("delay")
            .and_then(Value::as_f32)
            .unwrap_or(default_delay)
            .clamp(0.0, 60.0);
        let body_part = section
            .get("bodyPart")
            .and_then(Value::as_str)
            .and_then(parse_bone);
        let method = section
            .get("method")
            .and_then(Value::as_str)
            .map(TrackerActionMethod::from_name)
            .unwrap_or(TrackerActionMethod::Both);
        let taps = section
            .get("taps")
            .and_then(Value::as_i32)
            .map_or(default_taps, |n| n.clamp(2, 10) as u8);
        TrackerActionEntry {
            enabled,
            delay_secs,
            body_part,
            method,
            taps,
        }
    }

    /// Reads a built-in skeleton toggle. `key` must name a toggle in the profile schema.
    pub fn skeleton_toggle(&self, key: &str) -> bool {
        self.field("skeletonConfig", "toggles")
            .as_object()
            .expect("validated toggles")[key]
            .as_bool()
            .expect("validated toggle")
    }

    /// Reads a built-in skeleton ratio. `key` must name a ratio in the profile schema.
    pub fn skeleton_ratio(&self, key: &str) -> f32 {
        self.field("skeletonConfig", "ratios")
            .as_object()
            .expect("validated ratios")[key]
            .as_f32()
            .expect("validated ratio")
    }

    fn knee_alignment_deg(&self, key: &str) -> f32 {
        self.field("skeletonConfig", "kneeAlignment")
            .as_object()
            .and_then(|obj| obj.get(key))
            .and_then(Value::as_f32)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .clamp(-20.0, 20.0)
    }

    pub fn knee_separation_deg(&self) -> f32 {
        self.knee_alignment_deg("separationDeg").clamp(-10.0, 10.0)
    }

    /// Standing lower-leg valgus/varus compensation angles `[left, right]` in degrees.
    pub fn knee_valgus_standing_deg(&self) -> [f32; 2] {
        [
            self.knee_alignment_deg("standingLeftDeg"),
            self.knee_alignment_deg("standingRightDeg"),
        ]
    }

    /// 90°-bent lower-leg valgus/varus compensation angles `[left, right]` in degrees.
    pub fn knee_valgus_bent_deg(&self) -> [f32; 2] {
        [
            self.knee_alignment_deg("bentLeftDeg"),
            self.knee_alignment_deg("bentRightDeg"),
        ]
    }

    pub fn reset_hmd_attitude(&self) -> bool {
        self.flag("resetsConfig", "resetHmdAttitude")
    }

    pub fn arms_mounting_reset_mode(&self) -> &str {
        self.field("resetsConfig", "armsMountingResetMode")
            .as_str()
            .expect("validated arm pose")
    }

    pub fn step_mounting_algorithm(&self) -> &str {
        self.field("resetsConfig", "stepMountingAlgorithm")
            .as_str()
            .expect("validated step mounting algorithm string")
    }

    pub fn constraint_mode(&self) -> &str {
        self.field("skeletonConfig", "constraintMode")
            .as_str()
            .unwrap_or("ANATOMICAL")
    }

    /// Persistent names, including any written by a newer server.
    pub fn muted_checklist_steps(&self) -> Vec<String> {
        self.muted_ids("mutedChecklistSteps")
            .map(str::to_owned)
            .collect()
    }

    pub fn checklist_step_muted(&self, step: &str) -> bool {
        self.muted_ids("mutedChecklistSteps").any(|id| id == step)
    }

    pub fn mute_checklist_step(&mut self, step: &str) {
        self.set_muted_id("mutedChecklistSteps", step, true);
    }

    pub fn unmute_checklist_step(&mut self, step: &str) {
        self.set_muted_id("mutedChecklistSteps", step, false);
    }

    pub(super) fn muted_ids(&self, key: &str) -> impl Iterator<Item = &str> {
        self.fields[key]
            .as_array()
            .expect("validated mute list")
            .iter()
            .map(|item| item.as_str().expect("validated mute ID"))
    }

    pub(super) fn array_mut(&mut self, key: &str) -> &mut Vec<Value> {
        match self.fields.get_mut(key) {
            Some(Value::Array(items)) => items,
            _ => unreachable!("validated settings array"),
        }
    }

    pub(super) fn set_muted_id(&mut self, key: &str, id: &str, muted: bool) -> bool {
        let items = self.array_mut(key);
        if muted {
            if items.iter().any(|item| item.as_str() == Some(id)) {
                return false;
            }
            items.push(id.into());
            true
        } else {
            let len = items.len();
            items.retain(|item| item.as_str() != Some(id));
            items.len() != len
        }
    }

    pub(crate) fn flag(&self, section: &str, key: &str) -> bool {
        self.field(section, key)
            .as_bool()
            .expect("validated settings flag")
    }

    pub(crate) fn field(&self, section: &str, key: &str) -> &Value {
        &self.fields[section]
            .as_object()
            .expect("validated settings section")[key]
    }

    pub(crate) fn field_mut(&mut self, section: &str, key: &str) -> &mut Value {
        self.fields
            .get_mut(section)
            .and_then(Value::as_object_mut)
            .and_then(|fields| fields.get_mut(key))
            .expect("built-in settings field")
    }

    pub(crate) fn set_field(&mut self, section: &str, key: &str, value: Value) {
        *self.field_mut(section, key) = value;
    }

    pub(crate) fn fields_mut(&mut self) -> &mut Object {
        &mut self.fields
    }

    /// Overlays imported settings onto `self`, unioning muted lists, merging `manualRoutes`
    /// and `keybinds`, preserving `vmcConfig.vrmJson` when absent in `imported`, and keeping
    /// unknown keys not present in `imported`.
    pub fn merge_from(&mut self, imported: &SettingsProfile) {
        for (key, value) in &imported.fields {
            match key.as_str() {
                "version" | "stayAlignedConfig" => {}
                "mutedChecklistSteps" | "mutedVRCWarnings" => self.merge_muted_list(key, value),
                "keybinds" => self.merge_keybinds(value),
                "boneRoutingConfig" => merge_bone_routing(&mut self.fields, value),
                "vmcConfig" => merge_vmc_config(&mut self.fields, value),
                _ => overlay_value(&mut self.fields, key, value),
            }
        }
    }

    fn merge_muted_list(&mut self, key: &str, value: &Value) {
        let Value::Array(items) = value else {
            return;
        };
        for item in items {
            if let Some(id) = item.as_str() {
                let normalized = if key == "mutedChecklistSteps" && id == "STAY_ALIGNED_CONFIGURED"
                {
                    "CONTINUOUS_CALIBRATION_CONFIGURED"
                } else {
                    id
                };
                self.set_muted_id(key, normalized, true);
            }
        }
    }

    fn merge_keybinds(&mut self, value: &Value) {
        let Value::Array(imported_keybinds) = value else {
            return;
        };
        let dst = self.array_mut("keybinds");
        for item in imported_keybinds {
            let Some(src_obj) = item.as_object() else {
                continue;
            };
            let Some(id) = src_obj.get("id").and_then(Value::as_str) else {
                continue;
            };
            if let Some(existing) = dst.iter_mut().find_map(|entry| {
                let obj = entry.as_object_mut()?;
                (obj.get("id").and_then(Value::as_str) == Some(id)).then_some(obj)
            }) {
                overlay_object(existing, src_obj);
            } else {
                dst.push(item.clone());
            }
        }
    }
}

fn migrate_legacy_settings_fields(fields: &mut Object, raw_version: Option<i32>) {
    if let Some(legacy) = fields.remove("stayAlignedConfig")
        && !fields.contains_key("continuousCalibrationConfig")
    {
        if let Value::Object(mut obj) = legacy {
            let mut migrated = Object::new();
            if let Some(enabled) = obj.remove("enabled") {
                migrated.insert("enabled".to_owned(), enabled);
            }
            fields.insert(
                "continuousCalibrationConfig".to_owned(),
                Value::Object(migrated),
            );
        } else {
            fields.insert("continuousCalibrationConfig".to_owned(), legacy);
        }
    }
    if let Some(Value::Array(items)) = fields.get_mut("mutedChecklistSteps") {
        let mut seen_canonical = false;
        let mut normalized = Vec::with_capacity(items.len());
        for item in items.drain(..) {
            if item.as_str() == Some("STAY_ALIGNED_CONFIGURED")
                || item.as_str() == Some("CONTINUOUS_CALIBRATION_CONFIGURED")
            {
                if !seen_canonical {
                    seen_canonical = true;
                    normalized.push(Value::String(
                        "CONTINUOUS_CALIBRATION_CONFIGURED".to_owned(),
                    ));
                }
            } else {
                normalized.push(item);
            }
        }
        *items = normalized;
    }
    if raw_version.is_some_and(|version| version < 3)
        && let Some(Value::Array(items)) = fields.get_mut("mutedVRCWarnings")
        && !items
            .iter()
            .any(|item| item.as_str() == Some("spineModeOk"))
    {
        items.push(Value::String("spineModeOk".to_owned()));
    }
}

fn normalize_loaded_driver_fallback(fields: &mut Object) {
    let Some(Value::Object(driver)) = fields.get_mut("driverConfig") else {
        return;
    };
    let raw_dz = driver
        .get("controllerTrackingFallbackPoseDeadzone")
        .and_then(Value::as_f32)
        .filter(|v| v.is_finite())
        .unwrap_or(0.2);
    let dz = raw_dz.clamp(FALLBACK_DEADZONE_MIN_M, FALLBACK_DEADZONE_MAX_M);
    let raw_range = driver
        .get("controllerTrackingFallbackInterpolationRange")
        .and_then(Value::as_f32)
        .filter(|v| v.is_finite())
        .unwrap_or(0.5);
    let min_range = (dz + FALLBACK_INTERP_MIN_GAP_M).max(FALLBACK_INTERP_RANGE_MIN_M);
    let range = raw_range.clamp(min_range, FALLBACK_INTERP_RANGE_MAX_M);
    if (dz - raw_dz).abs() > 1e-6
        && let Ok(val) = super::float(dz)
    {
        driver.insert("controllerTrackingFallbackPoseDeadzone".to_owned(), val);
    }
    if (range - raw_range).abs() > 1e-6
        && let Ok(val) = super::float(range)
    {
        driver.insert(
            "controllerTrackingFallbackInterpolationRange".to_owned(),
            val,
        );
    }
}

fn validate_settings(settings: &SettingsProfile) -> Result<(), ConfigError> {
    if settings
        .field("resetsConfig", "mountingMethod")
        .as_str()
        .and_then(MountingMethod::from_name)
        .is_none()
    {
        return Err(ConfigError::schema("invalid mountingMethod"));
    }
    for key in ["mutedChecklistSteps", "mutedVRCWarnings"] {
        string_array(&settings.fields[key])?;
    }
    let vrc_model = settings.field("vmcConfig", "vrmJson");
    if !matches!(vrc_model, Value::Null | Value::String(_)) {
        return Err(ConfigError::schema("invalid vrmJson"));
    }
    let dz = settings
        .field("driverConfig", "controllerTrackingFallbackPoseDeadzone")
        .as_f32()
        .ok_or_else(|| ConfigError::schema("invalid controllerTrackingFallbackPoseDeadzone"))?;
    let range = settings
        .field(
            "driverConfig",
            "controllerTrackingFallbackInterpolationRange",
        )
        .as_f32()
        .ok_or_else(|| {
            ConfigError::schema("invalid controllerTrackingFallbackInterpolationRange")
        })?;
    validate_driver_fallback_range(dz, range)?;
    validate_manual_routes(settings.field("boneRoutingConfig", "manualRoutes"))?;
    validate_keybinds(&settings.fields["keybinds"])
}

fn validate_manual_routes(routes: &Value) -> Result<(), ConfigError> {
    if let Value::Object(routes) = routes {
        for route in routes.values() {
            string_array(route)?;
        }
    } else if *routes != Value::Null {
        return Err(ConfigError::schema("invalid manualRoutes"));
    }
    Ok(())
}

fn validate_keybinds(keybinds: &Value) -> Result<(), ConfigError> {
    for keybind in keybinds.as_array().expect("validated array shape") {
        let keybind = keybind
            .as_object()
            .ok_or_else(|| ConfigError::schema("invalid keybind"))?;
        if keybind.get("id").and_then(Value::as_str).is_none()
            || keybind.get("binding").and_then(Value::as_str).is_none()
            || keybind
                .get("delay")
                .is_some_and(|delay| delay.as_f32().is_none())
        {
            return Err(ConfigError::schema("invalid keybind"));
        }
    }
    Ok(())
}

fn merge_bone_routing(fields: &mut Object, value: &Value) {
    let Value::Object(src_obj) = value else {
        return;
    };
    let Some(Value::Object(dst_obj)) = fields.get_mut("boneRoutingConfig") else {
        return;
    };
    for (sub_key, sub_val) in src_obj {
        if sub_key == "manualRoutes" {
            merge_manual_routes(dst_obj, sub_val);
        } else {
            overlay_value(dst_obj, sub_key, sub_val);
        }
    }
}

fn merge_vmc_config(fields: &mut Object, value: &Value) {
    let Value::Object(src_obj) = value else {
        return;
    };
    let Some(Value::Object(dst_obj)) = fields.get_mut("vmcConfig") else {
        return;
    };
    for (sub_key, sub_val) in src_obj {
        if sub_key == "vrmJson" && *sub_val == Value::Null {
            continue;
        }
        overlay_value(dst_obj, sub_key, sub_val);
    }
}

fn overlay_value(dst: &mut Object, key: &str, value: &Value) {
    match (dst.get_mut(key), value) {
        (Some(Value::Object(dst_obj)), Value::Object(src_obj)) => {
            overlay_object(dst_obj, src_obj);
        }
        _ => {
            dst.insert(key.to_owned(), value.clone());
        }
    }
}

fn overlay_object(dst: &mut Object, src: &Object) {
    for (key, value) in src {
        overlay_value(dst, key, value);
    }
}

fn merge_manual_routes(dst_routing: &mut Object, imported_routes: &Value) {
    let Value::Object(src_routes) = imported_routes else {
        return;
    };
    let slot = dst_routing
        .entry("manualRoutes".to_owned())
        .or_insert_with(|| Value::Object(Object::new()));
    if *slot == Value::Null {
        *slot = Value::Object(Object::new());
    }
    let Some(dst_routes) = slot.as_object_mut() else {
        return;
    };
    for (bone, src_outputs) in src_routes {
        let Some(src_arr) = src_outputs.as_array() else {
            continue;
        };
        match dst_routes.get_mut(bone) {
            Some(Value::Array(dst_arr)) => {
                for output in src_arr {
                    if let Some(name) = output.as_str()
                        && !dst_arr
                            .iter()
                            .any(|existing| existing.as_str() == Some(name))
                    {
                        dst_arr.push(Value::String(name.to_owned()));
                    }
                }
            }
            _ => {
                dst_routes.insert(bone.clone(), src_outputs.clone());
            }
        }
    }
}

fn merge_defaults(fields: &mut Object, defaults: &Object) -> Result<(), ConfigError> {
    for (key, default) in defaults {
        match fields.get_mut(key) {
            None => {
                fields.insert(key.clone(), default.clone());
            }
            Some(value) => match (value, default) {
                (Value::Object(value), Value::Object(default)) => merge_defaults(value, default)?,
                (Value::Null, Value::String(_)) if key == "bodyPart" => (),
                (_, Value::Null)
                | (Value::Bool(_), Value::Bool(_))
                | (Value::String(_), Value::String(_))
                | (Value::Array(_), Value::Array(_)) => (),
                (value @ Value::Number(_), Value::Number(format))
                    if if format.contains('.') {
                        value.as_f32().is_some()
                    } else {
                        value.as_i32().is_some()
                    } => {}
                _ => {
                    return Err(ConfigError::schema(
                        "settings field has an invalid type or value",
                    ));
                }
            },
        }
    }
    Ok(())
}
