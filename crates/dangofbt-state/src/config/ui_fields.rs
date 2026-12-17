use crate::PersistentSnapshot;
use crate::codec::{self, Object, Value};

use super::actions::{TAP_BODY_PART_CHOICES, TAP_METHOD_CHOICES};
use super::error::ConfigError;
use super::settings::SettingsProfile;

/// A scalar in the flat desktop settings projection. Text borrows from the
/// profile or from the schema's wire names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiSettingValue<'a> {
    Bool(bool),
    Integer(i32),
    Decimal(f64),
    Text(&'a str),
}

/// Data-plane options for a VRChat or VMC pose bridge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OscBridgeMode {
    VrChat {
        oscquery: bool,
        avatar_info: bool,
        tracking: bool,
    },
    Vmc {
        mirror_tracking: bool,
        fixed_hip_height: Option<f32>,
    },
}

/// The active bridge configuration, borrowed directly from a settings snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OscBridgeSettings<'a> {
    pub mode: OscBridgeMode,
    pub address: &'a str,
    pub port_in: Option<u16>,
    pub port_out: Option<u16>,
}

impl PersistentSnapshot {
    /// VRChat can receive avatar information without tracking.
    pub fn osc_bridges(&self) -> [Option<OscBridgeSettings<'_>>; 2] {
        let settings = self.settings();
        [vrchat_bridge(settings), vmc_bridge(self, settings)]
    }
}

fn bridge_port(settings: &SettingsProfile, section: &str, key: &str) -> Option<u16> {
    settings
        .field(section, key)
        .as_i32()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|&n| n != 0)
}

fn bridge_network<'a>(
    settings: &'a SettingsProfile,
    section: &str,
    mode: OscBridgeMode,
) -> OscBridgeSettings<'a> {
    OscBridgeSettings {
        mode,
        address: settings
            .field(section, "address")
            .as_str()
            .expect("validated OSC address"),
        port_in: bridge_port(settings, section, "portIn"),
        port_out: bridge_port(settings, section, "portOut"),
    }
}

fn vrchat_bridge(settings: &SettingsProfile) -> Option<OscBridgeSettings<'_>> {
    let avatar_info = settings.vrchat_avatar_info();
    let tracking = settings.vrchat_osc_enabled();
    (avatar_info || tracking).then(|| {
        bridge_network(
            settings,
            "vrcOscConfig",
            OscBridgeMode::VrChat {
                oscquery: !settings.flag("vrcOscConfig", "useManualNetwork"),
                avatar_info,
                tracking,
            },
        )
    })
}

fn vmc_bridge<'a>(
    snapshot: &'a PersistentSnapshot,
    settings: &'a SettingsProfile,
) -> Option<OscBridgeSettings<'a>> {
    settings.flag("vmcConfig", "enabled").then(|| {
        bridge_network(
            settings,
            "vmcConfig",
            OscBridgeMode::Vmc {
                mirror_tracking: settings.flag("vmcConfig", "mirrorTracking"),
                fixed_hip_height: settings.flag("vmcConfig", "anchorAtHips").then(|| {
                    let p = snapshot.user().skeleton_proportions();
                    p.hip + p.upper_leg + p.lower_leg
                }),
            },
        )
    })
}

// The UI uses flat keys; paths refer to validated fields in the upstream settings document.
#[derive(Clone, Copy)]
pub(super) enum UiField {
    Flag,
    InvertedFlag,
    Decimal(f64, f64),
    Integer(i32, i32),
    Address,
    Choice(&'static [&'static str]),
}

pub(super) const UI_FIELDS: &[(&str, &str, UiField)] = {
    use UiField::*;
    &[
        (
            "smoothingStrength",
            "skeletonConfig.ratios.smoothingStrength",
            Decimal(0.0, 1.0),
        ),
        (
            "adaptiveSmoothing",
            "skeletonConfig.toggles.adaptiveSmoothing",
            Flag,
        ),
        (
            "predictionStrength",
            "skeletonConfig.ratios.predictionStrength",
            Decimal(0.0, 1.0),
        ),
        (
            "skatingCorrection",
            "skeletonConfig.toggles.skatingCorrection",
            Flag,
        ),
        (
            "skatingCorrectionStrength",
            "skeletonConfig.ratios.skatingCorrectionStrength",
            Decimal(0.05, 1.0),
        ),
        ("floorClip", "skeletonConfig.toggles.floorClip", Flag),
        ("footPlant", "skeletonConfig.toggles.footPlant", Flag),
        ("toeSnap", "skeletonConfig.toggles.toeSnap", Flag),
        (
            "useTrackerPositions",
            "skeletonConfig.toggles.useTrackerPositions",
            Flag,
        ),
        ("mocapMode", "skeletonConfig.toggles.mocapMode", Flag),
        (
            "enforceConstraints",
            "skeletonConfig.toggles.enforceConstraints",
            Flag,
        ),
        (
            "constraintMode",
            "skeletonConfig.constraintMode",
            Choice(&["anatomical", "classic"]),
        ),
        (
            "imputeSpineFromUpperToLower",
            "skeletonConfig.ratios.imputeSpineFromUpperToLower",
            Decimal(0.0, 1.0),
        ),
        (
            "spineCurvature",
            "skeletonConfig.ratios.spineCurvature",
            Decimal(0.0, 1.0),
        ),
        (
            "interpolateUpperLegsTwistWithLowerLegs",
            "skeletonConfig.ratios.interpolateUpperLegsTwistWithLowerLegs",
            Decimal(0.0, 1.0),
        ),
        (
            "kneeSeparationDeg",
            "skeletonConfig.kneeAlignment.separationDeg",
            Decimal(-10.0, 10.0),
        ),
        (
            "kneeValgusStandingLeftDeg",
            "skeletonConfig.kneeAlignment.standingLeftDeg",
            Decimal(-20.0, 20.0),
        ),
        (
            "kneeValgusStandingRightDeg",
            "skeletonConfig.kneeAlignment.standingRightDeg",
            Decimal(-20.0, 20.0),
        ),
        (
            "kneeValgusBentLeftDeg",
            "skeletonConfig.kneeAlignment.bentLeftDeg",
            Decimal(-20.0, 20.0),
        ),
        (
            "kneeValgusBentRightDeg",
            "skeletonConfig.kneeAlignment.bentRightDeg",
            Decimal(-20.0, 20.0),
        ),
        ("magnetometer", "trackersConfig.globalMagEnabled", Flag),
        (
            "disconnectDelaySeconds",
            "trackersConfig.timeoutDelay",
            Decimal(0.0, 3600.0),
        ),
        ("trackersOverUsb", "hidConfig.trackersOverHid", Flag),
        (
            "fullResetDelaySeconds",
            "trackerActionConfig.fullResetAction.delay",
            Decimal(0.0, 60.0),
        ),
        (
            "yawResetDelaySeconds",
            "trackerActionConfig.yawResetAction.delay",
            Decimal(0.0, 60.0),
        ),
        (
            "mountingResetDelaySeconds",
            "trackerActionConfig.mountingResetAction.delay",
            Decimal(0.0, 60.0),
        ),
        (
            "yawResetSmoothSeconds",
            "resetsConfig.yawResetSmoothTime",
            Decimal(0.0, 1.0),
        ),
        (
            "mountingMethod",
            "resetsConfig.mountingMethod",
            Choice(&["pose", "step", "manual", "unknown"]),
        ),
        (
            "stepMountingAlgorithm",
            "resetsConfig.stepMountingAlgorithm",
            Choice(&["enhanced", "quick", "classic"]),
        ),
        (
            "armsMountingResetMode",
            "resetsConfig.armsMountingResetMode",
            Choice(&["back", "forward", "side"]),
        ),
        ("resetMountingFeet", "resetsConfig.resetMountingFeet", Flag),
        (
            "mountingFootYawDeg",
            "resetsConfig.mountingFootYawDeg",
            Decimal(0.0, 30.0),
        ),
        ("resetHmdAttitude", "resetsConfig.resetHmdAttitude", Flag),
        ("saveMountingReset", "resetsConfig.saveMountingReset", Flag),
        ("autoLyingYawReset", "resetsConfig.autoLyingYawReset", Flag),
        (
            "tapYawReset",
            "trackerActionConfig.yawResetAction.enabled",
            Flag,
        ),
        (
            "tapYawResetBodyPart",
            "trackerActionConfig.yawResetAction.bodyPart",
            Choice(TAP_BODY_PART_CHOICES),
        ),
        (
            "tapYawResetMethod",
            "trackerActionConfig.yawResetAction.method",
            Choice(TAP_METHOD_CHOICES),
        ),
        (
            "tapYawResetTaps",
            "trackerActionConfig.yawResetAction.taps",
            Integer(2, 10),
        ),
        (
            "tapFullReset",
            "trackerActionConfig.fullResetAction.enabled",
            Flag,
        ),
        (
            "tapFullResetBodyPart",
            "trackerActionConfig.fullResetAction.bodyPart",
            Choice(TAP_BODY_PART_CHOICES),
        ),
        (
            "tapFullResetMethod",
            "trackerActionConfig.fullResetAction.method",
            Choice(TAP_METHOD_CHOICES),
        ),
        (
            "tapFullResetTaps",
            "trackerActionConfig.fullResetAction.taps",
            Integer(2, 10),
        ),
        (
            "tapMountingReset",
            "trackerActionConfig.mountingResetAction.enabled",
            Flag,
        ),
        (
            "tapMountingResetBodyPart",
            "trackerActionConfig.mountingResetAction.bodyPart",
            Choice(TAP_BODY_PART_CHOICES),
        ),
        (
            "tapMountingResetMethod",
            "trackerActionConfig.mountingResetAction.method",
            Choice(TAP_METHOD_CHOICES),
        ),
        (
            "tapMountingResetTaps",
            "trackerActionConfig.mountingResetAction.taps",
            Integer(2, 10),
        ),
        (
            "tapTrackerThreshold",
            "trackerActionConfig.tapsTrackersOverThreshold",
            Integer(1, 20),
        ),
        ("automaticRouting", "boneRoutingConfig.automatic", Flag),
        (
            "fallbackTracking",
            "boneRoutingConfig.fallbackTracking",
            Flag,
        ),
        ("driverEnabled", "driverConfig.enabled", Flag),
        ("driverTrackerOutput", "driverConfig.trackerOutput", Flag),
        ("driverSendVelocity", "driverConfig.sendVelocity", Flag),
        (
            "driverKeepOutputOnExit",
            "driverConfig.keepOutputOnExit",
            Flag,
        ),
        (
            "driverControllerTrackingFallback",
            "driverConfig.controllerTrackingFallback",
            Flag,
        ),
        (
            "driverControllerTrackingFallbackPoseDeadzone",
            "driverConfig.controllerTrackingFallbackPoseDeadzone",
            Decimal(
                super::settings::FALLBACK_DEADZONE_MIN_M as f64,
                super::settings::FALLBACK_DEADZONE_MAX_M as f64,
            ),
        ),
        (
            "driverControllerTrackingFallbackInterpolation",
            "driverConfig.controllerTrackingFallbackInterpolation",
            Flag,
        ),
        (
            "driverControllerTrackingFallbackInterpolationRange",
            "driverConfig.controllerTrackingFallbackInterpolationRange",
            Decimal(
                super::settings::FALLBACK_INTERP_RANGE_MIN_M as f64,
                super::settings::FALLBACK_INTERP_RANGE_MAX_M as f64,
            ),
        ),
        ("vrcEnabled", "vrcOscConfig.enabled", Flag),
        ("vrcAvatarInfo", "vrcOscConfig.avatarInfo", Flag),
        ("vrcOscQuery", "vrcOscConfig.useManualNetwork", InvertedFlag),
        ("vrcHost", "vrcOscConfig.address", Address),
        ("vrcPortIn", "vrcOscConfig.portIn", Integer(1, 65535)),
        ("vrcPortOut", "vrcOscConfig.portOut", Integer(1, 65535)),
        ("vmcEnabled", "vmcConfig.enabled", Flag),
        ("vmcHost", "vmcConfig.address", Address),
        ("vmcPortIn", "vmcConfig.portIn", Integer(1, 65535)),
        ("vmcPortOut", "vmcConfig.portOut", Integer(1, 65535)),
        ("vmcAnchorHip", "vmcConfig.anchorAtHips", Flag),
        ("vmcMirrorTracking", "vmcConfig.mirrorTracking", Flag),
        (
            "continuousCalibrationEnabled",
            "continuousCalibrationConfig.enabled",
            Flag,
        ),
    ]
};

impl SettingsProfile {
    /// Iterates the UI fields of this profile without serializing the settings document.
    pub fn ui_values(&self) -> impl Iterator<Item = (&'static str, UiSettingValue<'_>)> {
        UI_FIELDS
            .iter()
            .map(|&(key, path, rule)| (key, read_ui_field(&self.fields, path, rule)))
    }

    /// Applies one flat UI setting, preserving unrelated and unknown profile fields.
    /// Returns whether the stored value changed.
    pub fn set_ui_value_json(&mut self, key: &str, json: &str) -> Result<bool, ConfigError> {
        if key == "vrcTrackerDestination" {
            let driver = match codec::parse_json(json)?.as_str() {
                Some("driver") => true,
                Some("vrchat") => false,
                _ => return Err(ConfigError::schema("unknown tracker destination")),
            };
            let changed = self.driver_tracker_output() != driver
                || self.vrchat_osc_enabled() == driver
                || (driver && !self.driver_enabled());
            if changed {
                if driver {
                    self.set_field("driverConfig", "enabled", true.into());
                }
                self.set_field("driverConfig", "trackerOutput", driver.into());
                self.set_vrchat_osc_enabled(!driver);
            }
            return Ok(changed);
        }
        let (path, rule) = find_ui_field(key)?;
        let value = parse_ui_value(rule, json)?;
        if key == "driverControllerTrackingFallbackPoseDeadzone" {
            let dz = decimal_value(&value)
                .ok_or_else(|| ConfigError::schema("invalid poseDeadzone"))?
                as f32;
            let range = self.driver_controller_tracking_fallback_interpolation_range();
            super::settings::validate_driver_fallback_range(dz, range)?;
        } else if key == "driverControllerTrackingFallbackInterpolationRange" {
            let dz = self.driver_controller_tracking_fallback_pose_deadzone();
            let range = decimal_value(&value)
                .ok_or_else(|| ConfigError::schema("invalid interpolationRange"))?
                as f32;
            super::settings::validate_driver_fallback_range(dz, range)?;
        }
        let slot = ui_slot_mut(&mut self.fields, path);
        let changed = if matches!(rule, UiField::Decimal(..)) {
            decimal_value(slot) != decimal_value(&value)
        } else {
            *slot != value
        };
        if changed {
            *slot = value;
        }
        Ok(changed)
    }
}

fn read_ui_field<'a>(fields: &'a Object, path: &str, rule: UiField) -> UiSettingValue<'a> {
    let mut parts = path.split('.');
    let mut value = &fields[parts.next().expect("settings path")];
    for part in parts {
        value = &value.as_object().expect("settings section")[part];
    }
    match (rule, value) {
        (UiField::InvertedFlag, Value::Bool(b)) => UiSettingValue::Bool(!b),
        (UiField::Flag, Value::Bool(b)) => UiSettingValue::Bool(*b),
        (UiField::Integer(..), Value::Number(n)) => {
            UiSettingValue::Integer(n.parse().expect("validated integer"))
        }
        (UiField::Decimal(..), Value::Number(n)) => {
            UiSettingValue::Decimal(n.parse().expect("validated decimal"))
        }
        (UiField::Address, Value::String(address)) => UiSettingValue::Text(address),
        (UiField::Choice(names), Value::String(stored)) => UiSettingValue::Text(
            names
                .iter()
                .copied()
                .find(|name| name.eq_ignore_ascii_case(stored))
                .unwrap_or(stored),
        ),
        _ => unreachable!("settings schema and UI field types agree"),
    }
}

pub(super) fn find_ui_field(key: &str) -> Result<(&'static str, UiField), ConfigError> {
    let canonical = if key == "stayAlignedEnabled" {
        "continuousCalibrationEnabled"
    } else {
        key
    };
    UI_FIELDS
        .iter()
        .find(|(name, _, _)| *name == canonical)
        .map(|&(_, path, rule)| (path, rule))
        .ok_or_else(|| ConfigError::schema("unknown engine setting"))
}

fn decimal_value(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.parse().ok(),
        _ => None,
    }
}

pub(super) fn parse_ui_value(rule: UiField, json: &str) -> Result<Value, ConfigError> {
    let mut value = codec::parse_json(json)?;
    let valid = match rule {
        UiField::Flag => value.as_bool().is_some(),
        UiField::InvertedFlag => {
            value = Value::Bool(
                !value
                    .as_bool()
                    .ok_or_else(|| ConfigError::schema("expected boolean"))?,
            );
            true
        }
        UiField::Decimal(min, max) => {
            decimal_value(&value).is_some_and(|n| (min..=max).contains(&n))
        }
        UiField::Integer(min, max) => {
            // JS has one numeric type; 9000.0 and 9000 select the same port.
            let n = decimal_value(&value)
                .filter(|n| n.fract() == 0.0 && (f64::from(min)..=f64::from(max)).contains(n))
                .ok_or_else(|| ConfigError::schema("expected integer in setting range"))?;
            value = (n as i32).into();
            true
        }
        UiField::Address => value
            .as_str()
            .is_some_and(|host| !host.is_empty() && !host.chars().any(char::is_whitespace)),
        UiField::Choice(names) => {
            let name = value
                .as_str()
                .filter(|name| names.contains(name))
                .ok_or_else(|| ConfigError::schema("unknown setting choice"))?;
            value = Value::String(name.to_ascii_uppercase());
            true
        }
    };
    if !valid {
        return Err(ConfigError::schema("invalid setting type or value"));
    }
    Ok(value)
}

pub(super) fn ui_slot_mut<'a>(fields: &'a mut Object, path: &str) -> &'a mut Value {
    let mut parts = path.split('.');
    let mut slot = fields
        .get_mut(parts.next().expect("settings path"))
        .expect("settings section");
    for part in parts {
        slot = slot
            .as_object_mut()
            .and_then(|o| o.get_mut(part))
            .expect("validated settings field");
    }
    slot
}
