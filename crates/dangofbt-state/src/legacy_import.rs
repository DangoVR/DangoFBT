//! Migration and parsing for SlimeVR Classic (`vrconfig.yml`, `modelVersion >= 14`)
//! and SlimeVR Server v22 JSON documents.

use std::collections::BTreeMap;
use std::fmt;

use dangofbt_domain::{Bone, RoutingOutput};

use crate::codec::{self, Object, Value};
use crate::config::{self, MIN_USER_HEIGHT, bone_name, parse_bone};
use crate::{
    ConfigError, DevicesConfig, GlobalConfig, MountingMethod, SettingsProfile, TrackerConfig,
    UserProfile,
};

/// Minimum supported SlimeVR Classic `vrconfig.yml` `modelVersion`.
pub const MIN_CLASSIC_VRCONFIG_VERSION: i32 = 14;

/// Failure to parse or migrate a SlimeVR configuration document.
#[derive(Debug)]
pub enum OfficialImportError {
    Config(ConfigError),
    MissingModelVersion,
    UnsupportedModelVersion(i32),
    InvalidDocument(&'static str),
}

impl fmt::Display for OfficialImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(err) => err.fmt(f),
            Self::MissingModelVersion => {
                f.write_str("vrconfig.yml is missing modelVersion (expected >= 14)")
            }
            Self::UnsupportedModelVersion(version) => write!(
                f,
                "vrconfig.yml modelVersion {version} is older than {MIN_CLASSIC_VRCONFIG_VERSION}; update it in SlimeVR first"
            ),
            Self::InvalidDocument(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for OfficialImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(err) => Some(err),
            _ => None,
        }
    }
}

impl From<ConfigError> for OfficialImportError {
    fn from(value: ConfigError) -> Self {
        Self::Config(value)
    }
}

/// Format of an imported SlimeVR configuration source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficialConfigKind {
    /// SlimeVR Classic `vrconfig.yml` YAML file (`v0.12`–`v0.19+`, `modelVersion >= 14`).
    ClassicVrConfigYaml { model_version: i32 },
    /// SlimeVR v22 split-profile configuration directory.
    RewriteV22Directory,
    /// Single SlimeVR v22 JSON document (`devices.json`, profile `.json`, `global.json`).
    RewriteV22File,
}

impl OfficialConfigKind {
    #[must_use]
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::ClassicVrConfigYaml { .. } => "vrconfig-yml",
            Self::RewriteV22Directory => "v22-dir",
            Self::RewriteV22File => "v22-file",
        }
    }
}

/// Counts and flags summarizing the SlimeVR configuration before or after import.
#[derive(Debug, Clone, PartialEq)]
pub struct OfficialImportSummary {
    pub kind: OfficialConfigKind,
    pub user_height_m: Option<f32>,
    pub standing_height_m: Option<f32>,
    pub custom_bone_count: usize,
    pub assigned_tracker_count: usize,
    pub total_tracker_count: usize,
    pub allowed_udp_count: usize,
    pub settings_profile_names: Vec<String>,
    pub user_profile_names: Vec<String>,
    pub vrc_osc_enabled: bool,
    pub vmc_enabled: bool,
    pub continuous_calibration_enabled: bool,
}

/// Parsed SlimeVR configuration ready to be merged into [`crate::ConfigStore`] and live engine state.
#[derive(Debug, Clone, PartialEq)]
pub struct OfficialConfigBundle {
    pub kind: OfficialConfigKind,
    pub global: Option<GlobalConfig>,
    pub settings_profiles: BTreeMap<String, SettingsProfile>,
    pub user_profiles: BTreeMap<String, UserProfile>,
    pub devices: Option<DevicesConfig>,
    pub summary: OfficialImportSummary,
}

impl OfficialConfigBundle {
    /// Recomputes [`OfficialImportSummary`] after assembling a directory bundle.
    pub fn recompute_summary(&mut self, custom_bone_override: Option<usize>) {
        let active_settings = self
            .global
            .as_ref()
            .and_then(|g| self.settings_profiles.get(&g.selected_settings_profile))
            .or_else(|| self.settings_profiles.get("default"))
            .or_else(|| self.settings_profiles.values().next());
        let active_user = self
            .global
            .as_ref()
            .and_then(|g| self.user_profiles.get(&g.selected_user_profile))
            .or_else(|| self.user_profiles.get("default"))
            .or_else(|| self.user_profiles.values().next());

        let (user_height_m, default_custom_bones) = if let Some(user) = active_user {
            let mut default_user = user.clone();
            default_user.proportions.clear();
            let defaults = default_user.skeleton_proportions();
            let resolved = user.skeleton_proportions();
            let custom = count_custom_proportions(&resolved, &defaults);
            (Some(user.user_height), custom)
        } else {
            (None, 0)
        };

        let (assigned_tracker_count, total_tracker_count, allowed_udp_count) =
            if let Some(devices) = &self.devices {
                let assigned = devices
                    .trackers
                    .values()
                    .filter(|t| t.body_part.is_some())
                    .count();
                (
                    assigned,
                    devices.trackers.len(),
                    devices.allowed_udp_devices.len(),
                )
            } else {
                (0, 0, 0)
            };

        self.summary = OfficialImportSummary {
            kind: self.kind,
            user_height_m,
            standing_height_m: active_user.and_then(|user| user.standing_height),
            custom_bone_count: custom_bone_override.unwrap_or(default_custom_bones),
            assigned_tracker_count,
            total_tracker_count,
            allowed_udp_count,
            settings_profile_names: self.settings_profiles.keys().cloned().collect(),
            user_profile_names: self.user_profiles.keys().cloned().collect(),
            vrc_osc_enabled: active_settings.is_some_and(SettingsProfile::vrchat_osc_enabled),
            vmc_enabled: active_settings.is_some_and(SettingsProfile::vmc_enabled),
            continuous_calibration_enabled: active_settings
                .is_some_and(SettingsProfile::continuous_calibration_enabled),
        };
    }
}

fn count_custom_proportions(
    resolved: &dangofbt_domain::SkeletonProportions,
    defaults: &dangofbt_domain::SkeletonProportions,
) -> usize {
    let pairs = [
        (resolved.neck, defaults.neck),
        (resolved.upper_chest, defaults.upper_chest),
        (resolved.lower_chest, defaults.lower_chest),
        (resolved.upper_waist, defaults.upper_waist),
        (resolved.lower_waist, defaults.lower_waist),
        (resolved.hip, defaults.hip),
        (resolved.hips_width, defaults.hips_width),
        (resolved.upper_leg, defaults.upper_leg),
        (resolved.lower_leg, defaults.lower_leg),
        (resolved.foot_distance, defaults.foot_distance),
        (resolved.foot_length, defaults.foot_length),
        (resolved.foot_shift, defaults.foot_shift),
        (resolved.shoulders_distance, defaults.shoulders_distance),
        (resolved.shoulders_width, defaults.shoulders_width),
        (resolved.upper_arm, defaults.upper_arm),
        (resolved.lower_arm, defaults.lower_arm),
        (resolved.hand, defaults.hand),
    ];
    pairs
        .into_iter()
        .filter(|(a, b)| (a - b).abs() > 1e-4)
        .count()
}

/// Parses a SlimeVR Classic `vrconfig.yml` or `v22` `.json` file based on filename/content.
pub fn parse_official_config_file(
    file_name: &str,
    raw: &str,
) -> Result<OfficialConfigBundle, OfficialImportError> {
    let lower = file_name.to_ascii_lowercase();
    let trimmed = raw.trim_start_matches('\u{feff}').trim_start();
    if lower.ends_with(".yml")
        || lower.ends_with(".yaml")
        || (!lower.ends_with(".json") && !trimmed.starts_with('{'))
    {
        parse_classic_vrconfig_yaml(raw)
    } else {
        parse_official_json_file(file_name, raw)
    }
}

/// Parses a single SlimeVR v22 JSON document (`global.json`, `devices.json`,
/// `settings/*.json`, `user/*.json`, or an exported `body-proportions.json`).
pub fn parse_official_json_file(
    file_name: &str,
    raw: &str,
) -> Result<OfficialConfigBundle, OfficialImportError> {
    let raw = raw.trim_start_matches('\u{feff}');
    let value = codec::parse_json(raw).map_err(ConfigError::from)?;
    let Some(obj) = value.as_object() else {
        return Err(OfficialImportError::InvalidDocument(
            "expected a JSON object",
        ));
    };
    let stem = profile_stem(file_name);
    let lower_path = file_name.replace('\\', "/").to_ascii_lowercase();
    let lower_name = lower_path.rsplit('/').next().unwrap_or(&lower_path);
    let profile_dir = lower_path.rsplit('/').nth(1);

    let mut bundle = OfficialConfigBundle {
        kind: OfficialConfigKind::RewriteV22File,
        global: None,
        settings_profiles: BTreeMap::new(),
        user_profiles: BTreeMap::new(),
        devices: None,
        summary: OfficialImportSummary {
            kind: OfficialConfigKind::RewriteV22File,
            user_height_m: None,
            standing_height_m: None,
            custom_bone_count: 0,
            assigned_tracker_count: 0,
            total_tracker_count: 0,
            allowed_udp_count: 0,
            settings_profile_names: Vec::new(),
            user_profile_names: Vec::new(),
            vrc_osc_enabled: false,
            vmc_enabled: false,
            continuous_calibration_enabled: false,
        },
    };

    let is_v21_proportions_snippet = obj
        .get("proportions")
        .and_then(Value::as_object)
        .is_some_and(crate::proportions::has_v21_bones)
        && !obj.contains_key("userHeight")
        && !obj.contains_key("stayAlignedPoses")
        && !obj.contains_key("glove")
        && !obj.contains_key("gameOffsets")
        && !obj.contains_key("gameAvatars")
        && !obj.contains_key("mountPositions");

    if lower_name == "global.json"
        || obj.contains_key("selectedSettingsProfile")
        || obj.contains_key("selectedUserProfile")
    {
        bundle.global = Some(GlobalConfig::from_json(raw)?);
    } else if lower_name == "devices.json"
        || obj.contains_key("trackers")
        || obj.contains_key("allowedUdpDevices")
        || obj.contains_key("dongles")
    {
        bundle.devices = Some(DevicesConfig::from_json(raw)?);
    } else if !is_v21_proportions_snippet
        && (obj.contains_key("userHeight")
            || obj.contains_key("proportions")
            || (obj.contains_key("standingHeight")
                && !obj.contains_key("bones")
                && !obj.contains_key("skeletonParts")
                && !obj.contains_key("measurements"))
            || obj.contains_key("stayAlignedPoses")
            || (matches!(profile_dir, Some("user" | "user-profiles"))
                && obj.keys().all(|key| key == "version")))
    {
        bundle
            .user_profiles
            .insert(stem, UserProfile::from_json(raw)?);
    } else if is_v21_proportions_snippet
        || obj.contains_key("measurements")
        || obj.contains_key("skeletonParts")
        || obj.contains_key("bones")
        || obj
            .keys()
            .any(|bone| crate::proportions::is_proportion_bone(bone))
    {
        bundle
            .user_profiles
            .insert(stem, parse_exported_proportions(obj)?);
    } else if obj.contains_key("skeletonConfig")
        || obj.contains_key("trackersConfig")
        || obj.contains_key("resetsConfig")
        || obj.contains_key("trackerActionConfig")
        || obj.contains_key("vrcOscConfig")
        || obj.contains_key("vmcConfig")
        || obj.contains_key("boneRoutingConfig")
        || obj.contains_key("stayAlignedConfig")
        || obj.contains_key("continuousCalibrationConfig")
        || obj.contains_key("driverConfig")
        || obj.contains_key("hidConfig")
        || obj.contains_key("keybinds")
        || obj.contains_key("mutedVRCWarnings")
        || obj.contains_key("mutedChecklistSteps")
        || matches!(profile_dir, Some("settings" | "settings-profiles"))
    {
        bundle
            .settings_profiles
            .insert(stem, SettingsProfile::from_json(raw)?);
    } else {
        return Err(OfficialImportError::InvalidDocument(
            "unrecognized SlimeVR JSON configuration file",
        ));
    }

    bundle.recompute_summary(None);
    Ok(bundle)
}

fn parse_exported_proportions(obj: &Object) -> Result<UserProfile, ConfigError> {
    let eye_height = obj
        .get("eyeHeightMetres")
        .and_then(legacy_float)
        .filter(|h| *h >= MIN_USER_HEIGHT)
        .unwrap_or(config::LEGACY_USER_HEIGHT);
    let mut user = UserProfile::at_eye_height(eye_height);
    let imported = crate::proportions::parse_body_proportions_object(obj, user.user_height)?;
    user.standing_height = imported.standing;
    if let Some((height, source)) = imported.eye {
        user.save_eye_height(height, source)?;
    }
    user.set_proportions_iter(
        imported
            .bones
            .iter()
            .map(|(bone, &value)| (bone.as_str(), value)),
        false,
    )?;
    Ok(user)
}

fn profile_stem(file_name: &str) -> String {
    let base = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
    let stem = base
        .strip_suffix(".json")
        .or_else(|| base.strip_suffix(".JSON"))
        .unwrap_or(base)
        .trim();
    if stem.is_empty()
        || stem == "."
        || stem == ".."
        || stem.eq_ignore_ascii_case("global")
        || stem.eq_ignore_ascii_case("devices")
        || stem.eq_ignore_ascii_case("body-proportions")
        || stem.contains(['/', '\\', '\0', ':'])
    {
        "default".to_owned()
    } else {
        stem.to_owned()
    }
}

/// Parses and migrates a SlimeVR Classic `vrconfig.yml` (`modelVersion >= 14`).
pub fn parse_classic_vrconfig_yaml(raw: &str) -> Result<OfficialConfigBundle, OfficialImportError> {
    let normalized = normalize_multiline_yaml(raw);
    let root = codec::parse_yaml(&normalized).map_err(ConfigError::from)?;
    let Some(version) = root.get("modelVersion").and_then(legacy_int) else {
        return Err(OfficialImportError::MissingModelVersion);
    };
    if version < MIN_CLASSIC_VRCONFIG_VERSION {
        return Err(OfficialImportError::UnsupportedModelVersion(version));
    }

    let settings = migrate_settings(&root);
    let (user, custom_bone_count) = migrate_user(&root)?;
    let devices = migrate_devices(&root);

    let kind = OfficialConfigKind::ClassicVrConfigYaml {
        model_version: version,
    };
    let mut settings_profiles = BTreeMap::new();
    settings_profiles.insert("default".to_owned(), settings);
    let mut user_profiles = BTreeMap::new();
    user_profiles.insert("default".to_owned(), user);

    let mut bundle = OfficialConfigBundle {
        kind,
        global: None,
        settings_profiles,
        user_profiles,
        devices: Some(devices),
        summary: OfficialImportSummary {
            kind,
            user_height_m: None,
            standing_height_m: None,
            custom_bone_count,
            assigned_tracker_count: 0,
            total_tracker_count: 0,
            allowed_udp_count: 0,
            settings_profile_names: Vec::new(),
            user_profile_names: Vec::new(),
            vrc_osc_enabled: false,
            vmc_enabled: false,
            continuous_calibration_enabled: false,
        },
    };
    bundle.recompute_summary(Some(custom_bone_count));
    Ok(bundle)
}

/// Joins YAML multi-line quoted scalars (`"..."` / `'...'` wrapped by Jackson/SnakeYAML) so
/// `codec::parse_yaml` can decode large `vrconfig.yml` files with wrapped `vrmJson` strings.
fn normalize_multiline_yaml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut open_quote: u8 = 0;

    for raw_line in raw.trim_start_matches('\u{feff}').lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if open_quote == 0 {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(line);
            open_quote = unclosed_quote_at_eol(line, 0);
        } else {
            let cont = line.trim_start();
            if open_quote == b'"' && out.ends_with('\\') {
                out.pop();
                out.push_str(cont);
            } else {
                if !out.ends_with(' ') && !cont.is_empty() {
                    out.push(' ');
                }
                out.push_str(cont);
            }
            open_quote = unclosed_quote_at_eol(cont, open_quote);
        }
    }
    out
}

fn unclosed_quote_at_eol(line: &str, mut quote: u8) -> u8 {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if quote == 0 {
            if b == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
                break;
            }
            if matches!(b, b'\'' | b'"')
                && (i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b':' | b'[' | b'{' | b','))
            {
                quote = b;
            }
        } else if quote == b'"' && b == b'\\' {
            if i + 1 == bytes.len() {
                // Backslash at end-of-line escapes the newline in double-quoted YAML scalars.
                return quote;
            }
            i += 1;
        } else if quote == b'\'' && b == b'\'' && bytes.get(i + 1) == Some(&b'\'') {
            i += 1;
        } else if b == quote {
            quote = 0;
        }
        i += 1;
    }
    quote
}

fn migrate_settings(root: &Object) -> SettingsProfile {
    let mut settings = SettingsProfile::default();

    for (old, new) in [
        (
            &["server", "useMagnetometerOnAllTrackers"][..],
            &["trackersConfig", "globalMagEnabled"][..],
        ),
        (
            &["hidConfig", "trackersOverHID"],
            &["hidConfig", "trackersOverHid"],
        ),
        (
            &["resetsConfig", "resetMountingFeet"],
            &["resetsConfig", "resetMountingFeet"],
        ),
        (
            &["resetsConfig", "saveMountingReset"],
            &["resetsConfig", "saveMountingReset"],
        ),
        (
            &["resetsConfig", "resetHmdPitch"],
            &["resetsConfig", "resetHmdAttitude"],
        ),
        (&["vrcOSC", "enabled"], &["vrcOscConfig", "enabled"]),
        (&["vmc", "enabled"], &["vmcConfig", "enabled"]),
        (&["vmc", "mirrorTracking"], &["vmcConfig", "mirrorTracking"]),
        (&["vmc", "anchorHip"], &["vmcConfig", "anchorAtHips"]),
        (
            &["stayAlignedConfig", "enabled"],
            &["continuousCalibrationConfig", "enabled"],
        ),
        (
            &["velocityConfig", "sendDerivedVelocity"],
            &["driverConfig", "sendVelocity"],
        ),
        (
            &["skeleton", "toggles", "floorClip"],
            &["skeletonConfig", "toggles", "floorClip"],
        ),
        (
            &["skeleton", "toggles", "skatingCorrection"],
            &["skeletonConfig", "toggles", "skatingCorrection"],
        ),
        (
            &["skeleton", "toggles", "toeSnap"],
            &["skeletonConfig", "toggles", "toeSnap"],
        ),
        (
            &["skeleton", "toggles", "footPlant"],
            &["skeletonConfig", "toggles", "footPlant"],
        ),
        (
            &["skeleton", "toggles", "selfLocalization"],
            &["skeletonConfig", "toggles", "mocapMode"],
        ),
        (
            &["skeleton", "toggles", "enforceConstraints"],
            &["skeletonConfig", "toggles", "enforceConstraints"],
        ),
    ] {
        copy_field(root, &mut settings, old, new, |value| {
            legacy_bool(value).map(Value::from)
        });
    }

    // Invert Classic `vrcOSC.oscqueryEnabled` -> `vrcOscConfig.useManualNetwork`.
    copy_field(
        root,
        &mut settings,
        &["vrcOSC", "oscqueryEnabled"],
        &["vrcOscConfig", "useManualNetwork"],
        |value| legacy_bool(value).map(|oscquery| Value::from(!oscquery)),
    );

    for (old, new, min, max) in [
        (
            &["resetsConfig", "yawResetSmoothTime"][..],
            &["resetsConfig", "yawResetSmoothTime"][..],
            0.0_f32,
            1.0_f32,
        ),
        (
            &["skeleton", "values", "kneeTrackerAnkleAveraging"],
            &[
                "skeletonConfig",
                "ratios",
                "interpolateUpperLegsTwistWithLowerLegs",
            ],
            0.0,
            1.0,
        ),
    ] {
        copy_field(root, &mut settings, old, new, |value| {
            let n = legacy_float(value)?.clamp(min, max);
            config::float(n).ok()
        });
    }

    for (old, new, min, max) in [
        (
            ["server", "trackerPort"],
            ["trackersConfig", "trackerPort"],
            1,
            65535,
        ),
        (
            ["tapDetection", "numberTrackersOverThreshold"],
            ["trackerActionConfig", "tapsTrackersOverThreshold"],
            1,
            20,
        ),
        (["vrcOSC", "portIn"], ["vrcOscConfig", "portIn"], 1, 65535),
        (["vrcOSC", "portOut"], ["vrcOscConfig", "portOut"], 1, 65535),
        (["vmc", "portIn"], ["vmcConfig", "portIn"], 1, 65535),
        (["vmc", "portOut"], ["vmcConfig", "portOut"], 1, 65535),
    ] {
        copy_field(root, &mut settings, &old, &new, |value| {
            let port = legacy_int(value)?;
            (min..=max).contains(&port).then(|| Value::from(port))
        });
    }

    // Fallback to oscRouter host/ports when vrcOSC wasn't explicitly populated.
    if at(root, &["vrcOSC", "address"]).is_none()
        && at(root, &["oscRouter", "enabled"]).and_then(legacy_bool) == Some(true)
    {
        copy_field(
            root,
            &mut settings,
            &["oscRouter", "address"],
            &["vrcOscConfig", "address"],
            valid_address,
        );
    }
    copy_field(
        root,
        &mut settings,
        &["vrcOSC", "address"],
        &["vrcOscConfig", "address"],
        valid_address,
    );
    copy_field(
        root,
        &mut settings,
        &["vmc", "address"],
        &["vmcConfig", "address"],
        valid_address,
    );
    copy_field(
        root,
        &mut settings,
        &["vmc", "vrmJson"],
        &["vmcConfig", "vrmJson"],
        |value| value.as_str().and_then(trim_vrm).map(Value::from),
    );
    copy_field(
        root,
        &mut settings,
        &["resetsConfig", "mode"],
        &["resetsConfig", "armsMountingResetMode"],
        |value| match value.as_str()?.trim().to_ascii_uppercase().as_str() {
            name @ ("BACK" | "FORWARD") => Some(name.into()),
            "TPOSE_UP" | "TPOSE_DOWN" | "SIDE" => Some("SIDE".into()),
            _ => None,
        },
    );
    if let Some(method) = at(root, &["resetsConfig", "lastMountingMethod"]).and_then(Value::as_str)
    {
        match method.trim().to_ascii_uppercase().as_str() {
            "MANUAL" => settings.set_mounting_method(MountingMethod::Manual),
            "POSE" => settings.set_mounting_method(MountingMethod::Pose),
            "STEP" => settings.set_mounting_method(MountingMethod::Step),
            _ => {}
        }
    }

    for reset in ["yawReset", "fullReset", "mountingReset"] {
        let action = format!("{reset}Action");
        let destination = |key| ["trackerActionConfig", action.as_str(), key];
        let old = "tapDetection";
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Enabled")],
            &destination("enabled"),
            |value| legacy_bool(value).map(Value::from),
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Delay")],
            &destination("delay"),
            |value| config::float(legacy_float(value)?.clamp(0.0, 60.0)).ok(),
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Taps")],
            &destination("taps"),
            |value| legacy_int(value).map(|n| Value::from(n.clamp(2, 10))),
        );
        copy_field(
            root,
            &mut settings,
            &[old, &format!("{reset}Tracker")],
            &destination("bodyPart"),
            |value| {
                value
                    .as_str()
                    .and_then(|s| legacy_bone(&s.trim().to_ascii_uppercase()))
                    .map(|bone| bone_name(bone).into())
            },
        );
    }

    // Muted VRChat warnings
    if let Some(muted) = at(root, &["vrcConfig", "mutedWarnings"]).and_then(Value::as_array) {
        for item in muted.iter().filter_map(Value::as_str) {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                settings.set_vrc_warning_muted(trimmed, true);
            }
        }
    }

    // Keybindings (`keybindings` in Classic VRConfig)
    if let Some(kb_obj) = root.get("keybindings").and_then(Value::as_object) {
        for (id, bind_key, delay_key) in [
            ("FULL_RESET", "fullResetBinding", "fullResetDelay"),
            ("YAW_RESET", "yawResetBinding", "yawResetDelay"),
            (
                "MOUNTING_RESET",
                "mountingResetBinding",
                "mountingResetDelay",
            ),
            (
                "FEET_MOUNTING_RESET",
                "feetMountingResetBinding",
                "feetMountingResetDelay",
            ),
            (
                "PAUSE_TRACKING",
                "pauseTrackingBinding",
                "pauseTrackingDelay",
            ),
        ] {
            let current = settings.keybinds().into_iter().find(|k| k.id == id);
            let Some(current) = current else { continue };
            let binding = kb_obj
                .get(bind_key)
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| !s.is_empty())
                .unwrap_or(current.binding);
            let delay_secs = kb_obj
                .get(delay_key)
                .and_then(legacy_delay_seconds)
                .unwrap_or(current.delay_secs)
                .clamp(0.0, 60.0);
            let _ = settings.set_keybind(id, &binding, delay_secs);
        }
    }

    // SteamVR / VRC OSC bridge tracker role overrides
    migrate_bridge_routes(root, &mut settings);

    settings
}

fn migrate_bridge_routes(root: &Object, settings: &mut SettingsProfile) {
    // Check `bridges.steamvr` (or case-insensitive `"steamvr"`)
    if let Some(bridges) = root.get("bridges").and_then(Value::as_object)
        && let Some(steamvr) = bridges
            .iter()
            .find_map(|(k, v)| k.eq_ignore_ascii_case("steamvr").then_some(v))
            .and_then(Value::as_object)
    {
        let auto_toggle = steamvr
            .get("automaticSharedTrackersToggling")
            .and_then(legacy_bool)
            .unwrap_or(true);
        if let Some(trackers) = steamvr.get("trackers").and_then(Value::as_object) {
            // Overridable hands apply even in automatic mode.
            if let Some(hands) = trackers
                .iter()
                .find_map(|(k, v)| k.eq_ignore_ascii_case("hands").then_some(v))
                .and_then(legacy_bool)
                && hands
            {
                settings.set_manual_routing(
                    &[Bone::LeftHand, Bone::RightHand],
                    RoutingOutput::Driver,
                    true,
                );
            }
            for (key, bone) in [
                ("left_hand", Bone::LeftHand),
                ("right_hand", Bone::RightHand),
            ] {
                if let Some(enabled) = trackers
                    .iter()
                    .find_map(|(k, v)| k.eq_ignore_ascii_case(key).then_some(v))
                    .and_then(legacy_bool)
                    && enabled
                {
                    settings.set_manual_routing(&[bone], RoutingOutput::Driver, true);
                }
            }

            if !auto_toggle {
                settings.set_field("boneRoutingConfig", "automatic", Value::Bool(false));
                for (role, bones) in [
                    ("chest", &[Bone::UpperChest][..]),
                    ("waist", &[Bone::Hip][..]),
                    ("knees", &[Bone::LeftUpperLeg, Bone::RightUpperLeg][..]),
                    ("feet", &[Bone::LeftFoot, Bone::RightFoot][..]),
                    ("elbows", &[Bone::LeftUpperArm, Bone::RightUpperArm][..]),
                    ("hands", &[Bone::LeftHand, Bone::RightHand][..]),
                    ("left_knee", &[Bone::LeftUpperLeg][..]),
                    ("right_knee", &[Bone::RightUpperLeg][..]),
                    ("left_foot", &[Bone::LeftFoot][..]),
                    ("right_foot", &[Bone::RightFoot][..]),
                    ("left_elbow", &[Bone::LeftUpperArm][..]),
                    ("right_elbow", &[Bone::RightUpperArm][..]),
                ] {
                    if let Some(enabled) = trackers
                        .iter()
                        .find_map(|(k, v)| k.eq_ignore_ascii_case(role).then_some(v))
                        .and_then(legacy_bool)
                    {
                        settings.set_manual_routing(bones, RoutingOutput::Driver, enabled);
                    }
                }
            }
        }
    }
}

fn migrate_user(root: &Object) -> Result<(UserProfile, usize), ConfigError> {
    let raw_height = at(root, &["skeleton", "hmdHeight"])
        .and_then(legacy_float)
        .unwrap_or_default()
        - at(root, &["skeleton", "floorHeight"])
            .and_then(legacy_float)
            .unwrap_or_default();
    let has_calibrated_height = raw_height.is_finite() && raw_height >= MIN_USER_HEIGHT;
    let mut user = UserProfile::at_eye_height(if has_calibrated_height {
        raw_height
    } else {
        config::LEGACY_USER_HEIGHT
    });

    // SlimeVR Classic can store both layouts. Prefer explicit offsets over values.
    let offsets_map = at(root, &["skeleton", "offsets"]).and_then(Value::as_object);
    let values_map = at(root, &["skeleton", "values"]).and_then(Value::as_object);
    let lookup = |key: &str| -> Option<f32> {
        offsets_map
            .and_then(|m| m.get(key))
            .or_else(|| values_map.and_then(|m| m.get(key)))
            .and_then(legacy_float)
    };

    let mut updates: BTreeMap<&'static str, f32> = BTreeMap::new();
    fn put(updates: &mut BTreeMap<&'static str, f32>, bone: &'static str, metres: f32) {
        if !metres.is_finite() {
            return;
        }
        if bone == "SHOULDERS_DISTANCE" {
            if (-0.5..=2.5).contains(&metres) {
                updates.insert(bone, if metres <= 0.0 { 0.0 } else { metres });
            }
            return;
        }
        let range = if bone == "FOOT_SHIFT" {
            -0.5..=0.5
        } else {
            0.01..=2.5
        };
        if range.contains(&metres) {
            updates.insert(bone, metres);
        }
    }

    if let Some(v) = lookup("neckLength") {
        put(&mut updates, "NECK", v);
    }

    let upper_chest = lookup("upperChestLength");
    let lower_chest = lookup("lowerChestLength");
    let chest_legacy = lookup("chestLength").or_else(|| lookup("chestDistance"));
    match (upper_chest, lower_chest, chest_legacy) {
        (Some(u), Some(l), _) => {
            put(&mut updates, "UPPER_CHEST", u);
            put(&mut updates, "LOWER_CHEST", l);
        }
        (Some(u), None, Some(c)) => {
            put(&mut updates, "UPPER_CHEST", u);
            put(&mut updates, "LOWER_CHEST", c);
        }
        (Some(u), None, None) => put(&mut updates, "UPPER_CHEST", u),
        (None, Some(l), Some(c)) => {
            put(&mut updates, "UPPER_CHEST", c);
            put(&mut updates, "LOWER_CHEST", l);
        }
        (None, Some(l), None) => put(&mut updates, "LOWER_CHEST", l),
        (None, None, Some(total_chest)) => {
            put(&mut updates, "UPPER_CHEST", total_chest * 0.5);
            put(&mut updates, "LOWER_CHEST", total_chest * 0.5);
        }
        (None, None, None) => {}
    }

    let upper_waist = lookup("upperWaistLength");
    let lower_waist = lookup("lowerWaistLength");
    let waist_legacy = lookup("waistLength").or_else(|| lookup("waistDistance"));
    match (upper_waist, lower_waist, waist_legacy) {
        (Some(u), Some(l), _) => {
            put(&mut updates, "UPPER_WAIST", u);
            put(&mut updates, "LOWER_WAIST", l);
        }
        (Some(u), None, Some(w)) => {
            put(&mut updates, "UPPER_WAIST", u);
            put(&mut updates, "LOWER_WAIST", w);
        }
        (Some(u), None, None) => put(&mut updates, "UPPER_WAIST", u),
        (None, Some(l), None) => put(&mut updates, "LOWER_WAIST", l),
        (None, Some(l), Some(w)) => {
            put(&mut updates, "UPPER_WAIST", w);
            put(&mut updates, "LOWER_WAIST", l);
        }
        (None, None, Some(total_waist)) => {
            put(&mut updates, "UPPER_WAIST", total_waist * 0.5);
            put(&mut updates, "LOWER_WAIST", total_waist * 0.5);
        }
        (None, None, None) => {}
    }

    for (legacy_key, target_bone) in [
        ("hipLength", "HIP"),
        ("hipsWidth", "HIPS_WIDTH"),
        ("upperLegLength", "UPPER_LEG"),
        ("lowerLegLength", "LOWER_LEG"),
        ("footLength", "FOOT_LENGTH"),
        ("footShift", "FOOT_SHIFT"),
        ("shouldersDistance", "SHOULDERS_DISTANCE"),
        ("shouldersWidth", "SHOULDERS_WIDTH"),
        ("upperArmLength", "UPPER_ARM"),
        ("lowerArmLength", "LOWER_ARM"),
        ("handLength", "HAND"),
    ] {
        if let Some(v) = lookup(legacy_key) {
            put(&mut updates, target_bone, v);
        }
    }
    if !updates.contains_key("HAND")
        && let Some(hand_y) = lookup("handY").or_else(|| {
            // Ignore untouched Classic controller grip default (0.035) unless customized.
            lookup("handDistanceY").filter(|v| (*v - 0.035).abs() > 1e-4)
        })
    {
        put(&mut updates, "HAND", hand_y.clamp(0.01, 0.30));
    }

    let custom_bone_count = updates.len();
    if !updates.is_empty() {
        let pairs: Vec<(&str, f32)> = updates.into_iter().collect();
        user.set_proportions(&pairs, false)?;
        if !has_calibrated_height {
            let derived = user.skeleton_proportions().eye_height().0;
            if derived.is_finite() && derived >= MIN_USER_HEIGHT {
                user.user_height = derived;
            }
        }
        let mut owned: BTreeMap<String, f32> =
            pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        config::migrate_legacy_foot_distance(&mut owned, user.user_height);
        let foot_distance = owned
            .get("FOOT_DISTANCE")
            .copied()
            .unwrap_or_else(|| user.skeleton_proportions().foot_distance);
        crate::proportions::upgrade_legacy_foot_length(&mut owned, foot_distance, user.user_height);
        let migrated: Vec<(&str, f32)> = owned.iter().map(|(k, &v)| (k.as_str(), v)).collect();
        user.set_proportions(&migrated, false)?;
    }

    Ok((user, custom_bone_count))
}

fn migrate_devices(root: &Object) -> DevicesConfig {
    let mut devices = DevicesConfig::default();
    if let Some(known) = root.get("knownDevices").and_then(Value::as_array) {
        for mac in known.iter().filter_map(Value::as_str) {
            let trimmed = mac.trim();
            if !trimmed.is_empty() {
                devices.allow_udp_device(trimmed);
            }
        }
    }

    if let Some(trackers) = root.get("trackers").and_then(Value::as_object) {
        for (name, row_val) in trackers {
            let Some((id, udp_host)) = parse_legacy_tracker_id(name) else {
                continue;
            };
            let Some(row) = row_val.as_object() else {
                continue;
            };
            if let Some(host) = udp_host {
                devices.allow_udp_device(&host);
            }
            let mounting_orientation = row
                .get("mountingOrientation")
                .or_else(|| row.get("mountingRotation"))
                .and_then(parse_quat_xyzw)
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let mounting_reset_orientation = row
                .get("mountingResetOrientation")
                .and_then(parse_quat_xyzw);
            let body_part =
                row.get("designation")
                    .and_then(Value::as_str)
                    .and_then(|designation| {
                        let clean = designation.trim();
                        let stripped = clean
                            .strip_prefix("body:")
                            .or_else(|| clean.strip_prefix("BODY:"))
                            .unwrap_or(clean);
                        legacy_bone(&stripped.to_ascii_uppercase())
                    });
            let custom_name = row
                .get("customName")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let mag_enabled = row.get("shouldHaveMagEnabled").and_then(legacy_bool);

            devices.trackers.insert(
                id,
                TrackerConfig {
                    body_part,
                    custom_name,
                    mounting_orientation,
                    mounting_fixed: false,
                    mounting_reset_orientation,
                    full_reset_attitude: None,
                    heading_correction: None,
                    joint_axes: Default::default(),
                    mag_enabled,
                    bone_offsets: BTreeMap::new(),
                },
            );
        }
    }

    devices
}

fn parse_quat_xyzw(value: &Value) -> Option<[f32; 4]> {
    let q = value.as_object()?;
    let x = q.get("x").and_then(legacy_float)?;
    let y = q.get("y").and_then(legacy_float)?;
    let z = q.get("z").and_then(legacy_float)?;
    let w = q.get("w").and_then(legacy_float)?;
    let norm_sq = x * x + y * y + z * z + w * w;
    if !norm_sq.is_finite() || norm_sq < 1e-12 {
        return Some([0.0, 0.0, 0.0, 1.0]);
    }
    let inv = 1.0 / norm_sq.sqrt();
    Some([x * inv, y * inv, z * inv, w * inv])
}

fn parse_legacy_tracker_id(name: &str) -> Option<(String, Option<String>)> {
    let trimmed = name.trim();
    if let Some(rest) = trimmed.strip_prefix("udp:")
        && !rest.starts_with("//")
        && let Some((host, sensor_str)) = rest.rsplit_once(':')
        && let Ok(sensor) = sensor_str.parse::<u32>()
        && (is_mac(host) || is_ipv4(host))
    {
        let upper = host.to_ascii_uppercase();
        return Some((format!("udp:{upper}:{sensor}"), Some(upper)));
    }
    if let Some(hex) = trimmed.strip_prefix("hid:")
        && matches!(hex.len(), 12 | 16)
        && hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Some((format!("hid:{}", hex.to_ascii_uppercase()), None));
    }

    let (id, sensor) = trimmed.rsplit_once('/')?;
    if let Some(host) = id.strip_prefix("udp://") {
        if !(is_mac(host) || is_ipv4(host))
            || !(1..=9).contains(&sensor.len())
            || !sensor.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let sensor_idx = sensor.parse::<u32>().ok()?;
        let upper = host.to_ascii_uppercase();
        return Some((format!("udp:{upper}:{sensor_idx}"), Some(upper)));
    }
    if sensor == "0" && matches!(id.len(), 12 | 16) && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some((format!("hid:{}", id.to_ascii_uppercase()), None));
    }
    None
}

fn is_mac(value: &str) -> bool {
    value.len() == 17
        && value
            .split(':')
            .all(|chunk| chunk.len() == 2 && chunk.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn is_ipv4(value: &str) -> bool {
    let mut parts = value.split('.');
    (0..4).all(|_| {
        parts
            .next()
            .is_some_and(|part| (1..=3).contains(&part.len()) && part.parse::<u8>().is_ok())
    }) && parts.next().is_none()
}

fn legacy_bone(name: &str) -> Option<Bone> {
    match name {
        "CHEST" => Some(Bone::UpperChest),
        "WAIST" => Some(Bone::LowerWaist),
        _ => parse_bone(name),
    }
}

fn copy_field(
    root: &Object,
    settings: &mut SettingsProfile,
    old: &[&str],
    new: &[&str],
    convert: impl FnOnce(&Value) -> Option<Value>,
) {
    let Some(value) = at(root, old).and_then(convert) else {
        return;
    };
    let (key, containers) = new
        .split_last()
        .expect("legacy mapping has a destination key");
    let mut section = settings.fields_mut();
    for name in containers {
        section = section
            .get_mut(*name)
            .and_then(Value::as_object_mut)
            .expect("legacy destination exists in default settings");
    }
    section.insert((*key).to_owned(), value);
}

fn trim_vrm(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let Value::Object(mut gltf) = codec::parse_json(trimmed).ok()? else {
        return None;
    };
    gltf.retain(|key, _| matches!(key.as_str(), "extensions" | "extensionsUsed" | "nodes"));
    if let Some(value) = gltf.remove("extensions")
        && let Value::Object(mut extensions) = value
    {
        extensions.retain(|key, _| matches!(key.as_str(), "VRM" | "VRMC_vrm"));
        gltf.insert("extensions".to_owned(), Value::Object(extensions));
    }
    Some(codec::encode_json(&Value::Object(gltf)))
}

fn valid_address(value: &Value) -> Option<Value> {
    let s = value.as_str()?.trim();
    (!s.is_empty() && !s.chars().any(char::is_whitespace)).then(|| Value::from(s))
}

fn at<'a>(mut object: &'a Object, path: &[&str]) -> Option<&'a Value> {
    let (&key, containers) = path.split_last()?;
    for &section in containers {
        object = object.get(section)?.as_object()?;
    }
    object.get(key)
}

fn legacy_bool(value: &Value) -> Option<bool> {
    value
        .as_bool()
        .or_else(|| value.as_str()?.trim().to_ascii_lowercase().parse().ok())
}

fn legacy_int(value: &Value) -> Option<i32> {
    value
        .as_i32()
        .or_else(|| value.as_str()?.trim().parse().ok())
        .or_else(|| value.as_f32().map(|n| n as i32))
}

fn legacy_float(value: &Value) -> Option<f32> {
    value
        .as_f32()
        .or_else(|| value.as_str()?.trim().parse().ok())
        .filter(|n| n.is_finite())
}

fn legacy_delay_seconds(value: &Value) -> Option<f32> {
    // Classic KeybindingsConfig stores every delay in milliseconds, including values below 60.
    Some((legacy_float(value)? / 1000.0).clamp(0.0, 60.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RICH_VRCONFIG_YAML: &str = r#"---
modelVersion: "15"
server:
  trackerPort: 6969
  useMagnetometerOnAllTrackers: true
vrcOSC:
  enabled: true
  oscqueryEnabled: false
  portIn: 9001
  portOut: 9000
  address: "192.168.1.55"
vmc:
  enabled: true
  portIn: 39541
  portOut: 39538
  address: "127.0.0.1"
  anchorHip: false
  mirrorTracking: true
  vrmJson: '{"asset":{"version":"2.0"},"materials":[{"name":"mat"}],"extensionsUsed":["VRMC_vrm"],"extensions":{"VRMC_vrm":{"specVersion":"1.0"},"KHR_unlit":{}},"nodes":[{"translation":[0,1,0]}]}'
skeleton:
  hmdHeight: 1.74
  floorHeight: 0.04
  toggles:
    floorClip: false
    skatingCorrection: true
    toeSnap: false
    footPlant: true
    selfLocalization: true
    enforceConstraints: false
  values:
    kneeTrackerAnkleAveraging: 0.62
  offsets:
    neckLength: 0.11
    upperChestLength: 0.18
    chestLength: 0.16
    waistLength: 0.22
    hipLength: 0.05
    hipsWidth: 0.25
    upperLegLength: 0.43
    lowerLegLength: 0.49
    footLength: 0.12
    footShift: -0.03
    shouldersDistance: 0.06
    shouldersWidth: 0.37
    upperArmLength: 0.30
    lowerArmLength: 0.27
    handY: 0.08
resetsConfig:
  resetMountingFeet: true
  mode: "TPOSE_UP"
  yawResetSmoothTime: 0.35
  saveMountingReset: true
  resetHmdPitch: true
  lastMountingMethod: "MANUAL"
tapDetection:
  yawResetEnabled: false
  yawResetDelay: 0.4
  yawResetTracker: "CHEST"
  yawResetTaps: 4
  fullResetEnabled: true
  fullResetDelay: 1.8
  fullResetTracker: "LEFT_UPPER_LEG"
  fullResetTaps: 3
  mountingResetEnabled: true
  mountingResetDelay: 1.2
  mountingResetTracker: "WAIST"
  mountingResetTaps: 5
  numberTrackersOverThreshold: 2
stayAlignedConfig:
  enabled: true
  standingRelaxedPose:
    enabled: true
    upperLegAngleInDeg: 4.5
    lowerLegAngleInDeg: -2.0
    footAngleInDeg: 10.0
  sittingRelaxedPose:
    enabled: true
    upperLegAngleInDeg: 2.0
    lowerLegAngleInDeg: 1.5
    footAngleInDeg: 8.0
  flatRelaxedPose:
    enabled: false
    upperLegAngleInDeg: 0.0
    lowerLegAngleInDeg: 0.0
    footAngleInDeg: 0.0
hidConfig:
  trackersOverHID: true
velocityConfig:
  sendDerivedVelocity: true
bridges:
  steamvr:
    automaticSharedTrackersToggling: true
    trackers:
      hands: true
keybindings:
  fullResetBinding: "ctrl+shift+y"
  fullResetDelay: 1500
  yawResetBinding: "ctrl+shift+u"
  yawResetDelay: 500
trackers:
  udp://AA:BB:CC:DD:EE:01/0:
    customName: "Chest Tracker"
    designation: "body:chest"
    mountingOrientation:
      x: 0.0
      "y": 1.0
      z: 0.0
      w: 0.0
    mountingResetOrientation:
      x: 0.0
      "y": 0.0
      z: 0.0
      w: 1.0
    shouldHaveMagEnabled: true
  udp://aa:bb:cc:dd:ee:01/1:
    designation: "body:waist"
    mountingRotation:
      x: 0.0
      "y": 0.7071068
      z: 0.0
      w: 0.7071068
  "123456ABCDEF/0":
    customName: "Left Foot"
    designation: "body:left_foot"
  HMD:
    designation: "body:head"
knownDevices:
- "AA:BB:CC:DD:EE:01"
- "aa:bb:cc:dd:ee:02"
"#;

    #[test]
    fn migrates_classic_vrconfig_body_proportions_trackers_poses_osc_vmc_and_keybinds() {
        let bundle = parse_classic_vrconfig_yaml(RICH_VRCONFIG_YAML).expect("migrate vrconfig.yml");
        assert_eq!(
            bundle.kind,
            OfficialConfigKind::ClassicVrConfigYaml { model_version: 15 }
        );
        assert_eq!(bundle.summary.custom_bone_count, 16);
        assert_eq!(bundle.summary.assigned_tracker_count, 3);
        assert_eq!(bundle.summary.total_tracker_count, 3);
        assert_eq!(bundle.summary.allowed_udp_count, 2);
        assert!(bundle.summary.vrc_osc_enabled);
        assert!(bundle.summary.vmc_enabled);
        assert!(bundle.summary.continuous_calibration_enabled);

        let user = &bundle.user_profiles["default"];
        assert!((user.user_height - 1.70).abs() < 1e-4);
        let p = user.skeleton_proportions();
        assert!((p.neck - 0.11).abs() < 1e-4);
        assert!((p.upper_chest - 0.18).abs() < 1e-4);
        assert!((p.lower_chest - 0.16).abs() < 1e-4);
        assert!((p.upper_waist - 0.11).abs() < 1e-4);
        assert!((p.lower_waist - 0.11).abs() < 1e-4);
        assert!((p.hip - 0.05).abs() < 1e-4);
        assert!((p.hips_width - 0.25).abs() < 1e-4);
        assert!((p.upper_leg - 0.43).abs() < 1e-4);
        assert!((p.lower_leg + p.foot_distance - 0.49).abs() < 1e-4);
        assert!((p.foot_distance - 0.044 * 1.70).abs() < 1e-4);
        assert!((p.foot_length - 0.12).abs() < 1e-4);
        assert!((p.foot_shift - (-0.03)).abs() < 1e-4);
        assert!((p.shoulders_distance - 0.06).abs() < 1e-4);
        assert!((p.shoulders_width - 0.37).abs() < 1e-4);
        assert!((p.upper_arm - 0.30).abs() < 1e-4);
        assert!((p.lower_arm - 0.27).abs() < 1e-4);
        assert!((p.hand - 0.08).abs() < 1e-4);

        let settings = &bundle.settings_profiles["default"];
        assert!(settings.vrchat_osc_enabled());
        assert!(settings.vmc_enabled());
        assert!(settings.continuous_calibration_enabled());
        assert!(settings.driver_send_velocity());
        assert_eq!(settings.mounting_method(), MountingMethod::Manual);
        assert!(!settings.skeleton_toggle("floorClip"));
        assert!(settings.skeleton_toggle("mocapMode"));
        assert!(!settings.skeleton_toggle("enforceConstraints"));
        assert!(
            (settings.skeleton_ratio("interpolateUpperLegsTwistWithLowerLegs") - 0.62).abs() < 1e-4
        );
        assert_eq!(settings.arms_mounting_reset_mode(), "SIDE");
        assert_eq!(
            settings.vmc_vrm_json(),
            Some(
                r#"{"extensions":{"VRMC_vrm":{"specVersion":"1.0"}},"extensionsUsed":["VRMC_vrm"],"nodes":[{"translation":[0,1,0]}]}"#
            )
        );
        let kbs = settings.keybinds();
        let full_kb = kbs.iter().find(|k| k.id == "FULL_RESET").unwrap();
        assert_eq!(full_kb.binding, "CTRL+SHIFT+Y");
        assert!((full_kb.delay_secs - 1.5).abs() < 1e-4);

        // SteamVR hands override
        let routes = settings.manual_routes();
        assert_eq!(
            routes.get(&Bone::LeftHand).copied().unwrap_or(0) & RoutingOutput::Driver.bit(),
            RoutingOutput::Driver.bit()
        );

        let devices = bundle.devices.as_ref().unwrap();
        let chest = &devices.trackers["udp:AA:BB:CC:DD:EE:01:0"];
        assert_eq!(chest.body_part, Some(Bone::UpperChest));
        assert_eq!(chest.custom_name.as_deref(), Some("Chest Tracker"));
        assert_eq!(chest.mounting_orientation, [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(chest.mag_enabled, Some(true));
        let waist = &devices.trackers["udp:AA:BB:CC:DD:EE:01:1"];
        assert_eq!(waist.body_part, Some(Bone::LowerWaist));
        assert!((waist.mounting_orientation[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        let foot = &devices.trackers["hid:123456ABCDEF"];
        assert_eq!(foot.body_part, Some(Bone::LeftFoot));
        assert_eq!(foot.custom_name.as_deref(), Some("Left Foot"));
    }

    #[test]
    fn rejects_vrconfig_older_than_v14_and_handles_multiline_quoted_yaml() {
        assert!(
            parse_classic_vrconfig_yaml(&RICH_VRCONFIG_YAML.replace("\"15\"", "\"13\"")).is_err()
        );
        let wrapped_yaml = "---\nmodelVersion: 15\nvmc:\n  enabled: true\n  vrmJson: \"{\\\"nodes\\\":\\n    [{\\\"translation\\\":[0,1,0]}]}\"\n";
        let bundle = parse_classic_vrconfig_yaml(wrapped_yaml).expect("wrapped YAML string");
        assert_eq!(
            bundle.settings_profiles["default"].vmc_vrm_json(),
            Some(r#"{"nodes":[{"translation":[0,1,0]}]}"#)
        );
    }

    #[test]
    fn imports_classic_v14_and_v21_delays_as_milliseconds() {
        for version in [14, 15] {
            let raw = format!(
                "modelVersion: {version}\nkeybindings:\n  fullResetBinding: CTRL+Y\n  fullResetDelay: 50\n  yawResetDelay: 500\n"
            );
            let bundle = parse_classic_vrconfig_yaml(&raw).unwrap();
            let bindings = bundle.settings_profiles["default"].keybinds();
            let full = bindings
                .iter()
                .find(|binding| binding.id == "FULL_RESET")
                .unwrap();
            assert_eq!(full.binding, "CTRL+Y");
            assert!((full.delay_secs - 0.05).abs() < 1e-6);
            let yaw = bindings
                .iter()
                .find(|binding| binding.id == "YAW_RESET")
                .unwrap();
            assert!((yaw.delay_secs - 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn imports_bom_json_and_partial_profiles_using_official_paths() {
        let bundle = parse_official_json_file(
            r"C:\SlimeVR\settings\vrchat.JSON",
            "\u{feff}{\"version\":2,\"driverConfig\":{\"enabled\":false}}",
        )
        .unwrap();
        assert!(!bundle.settings_profiles["vrchat"].driver_enabled());
        assert_eq!(
            parse_official_json_file("settings/default.json", "{}")
                .unwrap()
                .settings_profiles["default"],
            SettingsProfile::default(),
        );
        assert_eq!(
            parse_official_json_file("user/default.json", "{}")
                .unwrap()
                .user_profiles["default"],
            UserProfile::at_eye_height(1.6),
        );
        assert!(parse_official_json_file("unrelated.json", "{}").is_err());
        let exported = parse_official_json_file(
            "user/body-proportions.json",
            r#"{"version":2,"eyeHeightMetres":1.65,"bones":{"NECK":0.12}}"#,
        )
        .unwrap();
        assert!((exported.user_profiles["default"].proportions["NECK"] - 0.12).abs() < 1e-6);
        assert!(
            parse_official_json_file(
                r"C:\SlimeVR\global.json",
                "\u{feff}{\"selectedUserProfile\":\"tall\"}",
            )
            .unwrap()
            .global
            .is_some()
        );
    }

    #[test]
    fn imports_upstream_skeleton_parts_and_bones_proportions_formats() {
        let upstream_strings = r#"{
            "version": 1,
            "skeletonParts": [
                { "bone": "NECK", "value": 0.11 },
                { "bone": "UPPER_LEG", "value": 0.43 },
                { "bone": "LOWER_LEG", "value": 0.41 }
            ]
        }"#;
        let bundle = parse_official_json_file("body-proportions.json", upstream_strings)
            .expect("upstream string skeletonParts");
        let user = &bundle.user_profiles["default"];
        assert!((user.proportions["NECK"] - 0.11).abs() < 1e-4);
        assert!((user.proportions["UPPER_LEG"] - 0.43).abs() < 1e-4);
        let migrated_ll = user.proportions["LOWER_LEG"];
        let migrated_fd = user.proportions["FOOT_DISTANCE"];
        assert!(migrated_fd > 0.0);
        assert!((migrated_ll + migrated_fd - 0.41).abs() < 1e-4);

        let upstream_ids = r#"{
            "version": 1,
            "skeletonParts": [
                { "bone": 1, "value": 0.12 },
                { "bone": 8, "value": 0.44 },
                { "bone": 16, "value": 0.19 }
            ]
        }"#;
        let bundle = parse_official_json_file("body-proportions.json", upstream_ids)
            .expect("upstream numeric skeletonParts");
        let user = &bundle.user_profiles["default"];
        assert!((user.proportions["NECK"] - 0.12).abs() < 1e-4);
        assert!((user.proportions["UPPER_LEG"] - 0.44).abs() < 1e-4);
        assert!((user.proportions["HAND"] - 0.19).abs() < 1e-4);

        let rust_bones = r#"{
            "version": 1,
            "eyeHeightMetres": 1.65,
            "bones": {
                "HIP": 0.05,
                "UPPER_ARM": 0.28
            }
        }"#;
        let bundle = parse_official_json_file("body-proportions.json", rust_bones)
            .expect("rust bones export");
        let user = &bundle.user_profiles["default"];
        assert!((user.user_height - 1.65).abs() < 1e-4);
        assert!((user.proportions["HIP"] - 0.05).abs() < 1e-4);
        assert!((user.proportions["UPPER_ARM"] - 0.28).abs() < 1e-4);
    }

    #[test]
    fn vrconfig_clamps_negative_shoulders_distance_and_upgrades_foot_length_stub() {
        let yaml = r#"---
modelVersion: 15
skeleton:
  hmdHeight: 1.74
  floorHeight: 0.04
  offsets:
    lowerLegLength: 0.49
    footLength: 0.05
    shouldersDistance: -0.04
"#;
        let bundle = parse_classic_vrconfig_yaml(yaml).expect("migrate v21 vrconfig");
        let p = bundle.user_profiles["default"].skeleton_proportions();
        let expected_foot =
            dangofbt_domain::SkeletonProportions::for_eye_height(dangofbt_domain::Metres(1.70))
                .foot_length;
        assert!((p.shoulders_distance - 0.0).abs() < 1e-6);
        assert!((p.foot_distance - 0.044 * 1.70).abs() < 1e-4);
        assert!((p.foot_length - expected_foot).abs() < 1e-6);

        let custom_yaml = yaml.replace("footLength: 0.05", "footLength: 0.12");
        let custom_bundle = parse_classic_vrconfig_yaml(&custom_yaml).expect("custom footLength");
        assert!(
            (custom_bundle.user_profiles["default"]
                .skeleton_proportions()
                .foot_length
                - 0.12)
                .abs()
                < 1e-6
        );

        let v21_props_snippet =
            r#"{"proportions":{"CHEST":0.13,"WAIST":0.22,"SHOULDERS_DISTANCE":-0.05}}"#;
        let snippet_bundle =
            parse_official_json_file("v21-snippet.json", v21_props_snippet).expect("v21 snippet");
        let snippet_user = &snippet_bundle.user_profiles["v21-snippet"];
        assert!((snippet_user.proportions["LOWER_CHEST"] - 0.13).abs() < 1e-6);
        assert!((snippet_user.proportions["UPPER_WAIST"] - 0.11).abs() < 1e-6);
        assert!((snippet_user.proportions["LOWER_WAIST"] - 0.11).abs() < 1e-6);
        assert!((snippet_user.proportions["SHOULDERS_DISTANCE"] - 0.0).abs() < 1e-6);

        let flat_v21 = r#"{"TORSO":0.596}"#;
        let flat_bundle = parse_official_json_file("flat-v21.json", flat_v21).expect("flat v21");
        let flat_user = &flat_bundle.user_profiles["flat-v21"];
        assert!(
            (flat_user.proportions["UPPER_CHEST"]
                - dangofbt_domain::SkeletonProportions::DEFAULT.upper_chest)
                .abs()
                < 1e-6
        );
    }
}
