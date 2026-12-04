use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};

use slimevr_domain::{
    Bone, BoneSpace, DongleId, HardwareTrackerId, Metres, Revision, Rotation, SensorSpace,
    SkeletonProportions,
};

use crate::PersistentSnapshot;
use crate::codec::{self, Object, ParseError, Value};

mod profile_controls;
pub use profile_controls::{AutoBoneProportionPatch, KeybindConfig};

const GLOBAL_FILE: &str = "global.json";
const DEVICES_FILE: &str = "devices.json";
const UI_PREFERENCES_FILE: &str = "ui_preferences.json";
const LEGACY_FILE: &str = "vrconfig.yml";
const DEFAULT_PROFILE: &str = "default";
const DEFAULT_USER_HEIGHT: f32 = 1.6;
pub(crate) const MIN_USER_HEIGHT: f32 = 0.9;

/// A path-qualified failure to read or commit a configuration document.
#[derive(Debug)]
pub struct ConfigError {
    path: Option<PathBuf>,
    cause: ConfigFailure,
}

#[derive(Debug)]
enum ConfigFailure {
    Io(io::Error),
    Syntax(ParseError),
    Schema(&'static str),
}

impl ConfigError {
    /// Returns the configuration file path associated with this failure, if known.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn schema(message: &'static str) -> Self {
        Self {
            path: None,
            cause: ConfigFailure::Schema(message),
        }
    }

    fn at(mut self, path: &Path) -> Self {
        self.path = Some(path.to_owned());
        self
    }

    fn io(path: &Path, source: io::Error) -> Self {
        Self {
            path: Some(path.to_owned()),
            cause: ConfigFailure::Io(source),
        }
    }

    fn invalid_utf8(&self) -> bool {
        matches!(&self.cause, ConfigFailure::Io(error) if error.kind() == io::ErrorKind::InvalidData)
    }
}

impl From<ParseError> for ConfigError {
    fn from(error: ParseError) -> Self {
        Self {
            path: None,
            cause: ConfigFailure::Syntax(error),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}: ", path.display())?;
        }
        match &self.cause {
            ConfigFailure::Io(error) => error.fmt(f),
            ConfigFailure::Syntax(error) => error.fmt(f),
            ConfigFailure::Schema(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            ConfigFailure::Io(error) => Some(error),
            ConfigFailure::Syntax(error) => Some(error),
            ConfigFailure::Schema(_) => None,
        }
    }
}

/// Reporting preferences shared by all settings and user profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReportingConfig {
    pub consent: String,
    pub consent_version: i32,
    pub user_id: String,
}

impl Default for ErrorReportingConfig {
    fn default() -> Self {
        // An ID is only needed when the host implements error reporting.
        Self {
            consent: "UNDECIDED".to_owned(),
            consent_version: 2,
            user_id: String::new(),
        }
    }
}

/// `global.json`: the two active profile selectors and installation preferences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalConfig {
    version: i32,
    pub selected_settings_profile: String,
    pub selected_user_profile: String,
    pub error_reporting: ErrorReportingConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            selected_settings_profile: DEFAULT_PROFILE.to_owned(),
            selected_user_profile: DEFAULT_PROFILE.to_owned(),
            error_reporting: ErrorReportingConfig::default(),
        }
    }
}

impl GlobalConfig {
    pub const VERSION: i32 = 1;

    pub fn version(&self) -> i32 {
        self.version
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let version = read_version(&mut fields, Self::VERSION)?;
        let mut config = Self {
            version,
            ..Self::default()
        };
        read_string(
            &mut fields,
            "selectedSettingsProfile",
            &mut config.selected_settings_profile,
        )?;
        read_string(
            &mut fields,
            "selectedUserProfile",
            &mut config.selected_user_profile,
        )?;
        if !safe_profile_name(&config.selected_settings_profile) {
            config.selected_settings_profile = DEFAULT_PROFILE.to_owned();
        }
        if !safe_profile_name(&config.selected_user_profile) {
            config.selected_user_profile = DEFAULT_PROFILE.to_owned();
        }
        let mut reporting = take_object(&mut fields, "errorReporting")?;
        read_string(
            &mut reporting,
            "consent",
            &mut config.error_reporting.consent,
        )?;
        if !matches!(
            config.error_reporting.consent.as_str(),
            "UNDECIDED" | "ALLOWED" | "DENIED"
        ) {
            return Err(ConfigError::schema("invalid error reporting consent"));
        }
        read_string(
            &mut reporting,
            "userId",
            &mut config.error_reporting.user_id,
        )?;
        if let Some(value) = reporting.remove("consentVersion") {
            config.error_reporting.consent_version = value
                .as_i32()
                .ok_or_else(|| ConfigError::schema("invalid consentVersion"))?;
        }
        Ok(config)
    }

    pub fn to_json(&self) -> String {
        let mut reporting = object([
            ("consent", self.error_reporting.consent.as_str().into()),
            (
                "consentVersion",
                self.error_reporting.consent_version.into(),
            ),
        ]);
        // The upstream server generates its own installation ID when this field is missing.
        if !self.error_reporting.user_id.is_empty() {
            reporting.insert(
                "userId".to_owned(),
                self.error_reporting.user_id.as_str().into(),
            );
        }
        encode_object(object([
            ("version", self.version.into()),
            (
                "selectedSettingsProfile",
                self.selected_settings_profile.as_str().into(),
            ),
            (
                "selectedUserProfile",
                self.selected_user_profile.as_str().into(),
            ),
            ("errorReporting", Value::Object(reporting)),
        ]))
    }
}

/// A profile's chosen mounting method, also used to track the last reset on a tracker.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MountingMethod {
    #[default]
    Unknown,
    Pose,
    Step,
    Manual,
}

impl MountingMethod {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "UNKNOWN" => Some(Self::Unknown),
            "POSE" => Some(Self::Pose),
            "STEP" => Some(Self::Step),
            "MANUAL" => Some(Self::Manual),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Pose => "POSE",
            Self::Step => "STEP",
            Self::Manual => "MANUAL",
        }
    }
}

/// How a tracker-mounted action (yaw/full/mounting reset) can be triggered.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TrackerActionMethod {
    Tap,
    Button,
    #[default]
    Both,
}

impl TrackerActionMethod {
    fn from_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "TAP" => Self::Tap,
            "BUTTON" => Self::Button,
            _ => Self::Both,
        }
    }

    pub const fn allows_tap(self) -> bool {
        matches!(self, Self::Tap | Self::Both)
    }

    pub const fn allows_button(self) -> bool {
        matches!(self, Self::Button | Self::Both)
    }
}

/// One configured tap/button tracker reset action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerActionEntry {
    pub enabled: bool,
    pub delay_secs: f32,
    pub body_part: Option<Bone>,
    pub method: TrackerActionMethod,
    pub taps: u8,
}

/// Live tracker action (tap/button reset) settings for the active profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerActionConfig {
    pub yaw: TrackerActionEntry,
    pub full: TrackerActionEntry,
    pub mounting: TrackerActionEntry,
    pub taps_trackers_over_threshold: usize,
}

const TAP_BODY_PART_CHOICES: &[&str] = &[
    "NONE",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "LEFT_UPPER_ARM",
    "RIGHT_UPPER_ARM",
    "LEFT_UPPER_LEG",
    "RIGHT_UPPER_LEG",
    "LEFT_LOWER_LEG",
    "RIGHT_LOWER_LEG",
    "LEFT_FOOT",
    "RIGHT_FOOT",
];

const TAP_METHOD_CHOICES: &[&str] = &["BOTH", "TAP", "BUTTON"];

// Keep the on-disk settings fields together. The private tree retains fields that do not
// yet need runtime access as well as new fields written by newer servers.
const SETTINGS_DEFAULTS: &str = r#"{
    "version": 2,
    "mutedVRCWarnings": [],
    "mutedChecklistSteps": [],
    "trackersConfig": {"trackerPort":6969,"globalMagEnabled":false,"timeoutDelay":15.0},
    "hidConfig": {"trackersOverHid":false},
    "boneRoutingConfig": {"automatic":true,"fallbackTracking":true,"manualRoutes":null},
    "driverConfig": {"enabled":true,"sendVelocity":false},
    "trackerActionConfig": {
        "yawResetAction":{"enabled":true,"delay":0.2,"bodyPart":"UPPER_CHEST","method":"BOTH","taps":2},
        "fullResetAction":{"enabled":true,"delay":1.4,"bodyPart":"LEFT_UPPER_LEG","method":"BOTH","taps":3},
        "mountingResetAction":{"enabled":true,"delay":1.0,"bodyPart":"RIGHT_UPPER_LEG","method":"BOTH","taps":3},
        "tapsTrackersOverThreshold":1
    },
    "resetsConfig": {"resetMountingFeet":false,"mountingFootYawDeg":15.0,"armsMountingResetMode":"BACK","yawResetSmoothTime":0.0,"saveMountingReset":false,"resetHmdAttitude":false,"autoLyingYawReset":true,"mountingMethod":"UNKNOWN","stepMountingAlgorithm":"ENHANCED"},
    "keybinds": [
        {"id":"FULL_RESET","binding":"CTRL+ALT+SHIFT+Y","delay":0.0},
        {"id":"YAW_RESET","binding":"CTRL+ALT+SHIFT+U","delay":0.0},
        {"id":"MOUNTING_RESET","binding":"CTRL+ALT+SHIFT+I","delay":0.0},
        {"id":"FEET_MOUNTING_RESET","binding":"CTRL+ALT+SHIFT+P","delay":0.0},
        {"id":"PAUSE_TRACKING","binding":"CTRL+ALT+SHIFT+O","delay":0.0}
    ],
    "skeletonConfig": {
        "toggles":{"floorClip":true,"skatingCorrection":true,"toeSnap":true,"footPlant":true,"mocapMode":false,"useTrackerPositions":true,"enforceConstraints":true,"adaptiveSmoothing":true},
        "ratios":{"smoothingStrength":0.15,"predictionStrength":0.25,"spineCurvature":0.75,"imputeSpineFromUpperToLower":0.5,"interpolateUpperLegsTwistWithLowerLegs":0.85,"skatingCorrectionStrength":0.5},
        "kneeAlignment":{"standingLeftDeg":0.0,"standingRightDeg":0.0,"bentLeftDeg":0.0,"bentRightDeg":0.0},
        "constraintMode":"ANATOMICAL"
    },
    "vrcOscConfig": {"enabled":false,"useManualNetwork":false,"portIn":9001,"portOut":9000,"address":"127.0.0.1"},
    "vmcConfig": {"enabled":false,"portIn":39540,"portOut":39539,"address":"127.0.0.1","mirrorTracking":false,"anchorAtHips":true,"vrmJson":null},
    "stayAlignedConfig": {"enabled":false,"pauseCenteringWhenNotUpright":false}
}"#;

static DEFAULT_SETTINGS: LazyLock<Object> = LazyLock::new(|| {
    parse_object(SETTINGS_DEFAULTS).expect("the built-in settings schema is JSON")
});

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
    /// Desired VRChat and VMC bridges; disabled outputs own no network resources.
    pub fn osc_bridges(&self) -> [Option<OscBridgeSettings<'_>>; 2] {
        let settings = self.settings();
        let network = |section, mode| {
            let port = |key| {
                settings
                    .field(section, key)
                    .as_i32()
                    .and_then(|n| u16::try_from(n).ok())
                    .filter(|&n| n != 0)
            };
            OscBridgeSettings {
                mode,
                address: settings
                    .field(section, "address")
                    .as_str()
                    .expect("validated OSC address"),
                port_in: port("portIn"),
                port_out: port("portOut"),
            }
        };
        [
            settings.vrchat_osc_enabled().then(|| {
                network(
                    "vrcOscConfig",
                    OscBridgeMode::VrChat {
                        oscquery: !settings.flag("vrcOscConfig", "useManualNetwork"),
                    },
                )
            }),
            settings.flag("vmcConfig", "enabled").then(|| {
                network(
                    "vmcConfig",
                    OscBridgeMode::Vmc {
                        mirror_tracking: settings.flag("vmcConfig", "mirrorTracking"),
                        fixed_hip_height: settings.flag("vmcConfig", "anchorAtHips").then(|| {
                            let p = self.user().skeleton_proportions();
                            p.hip + p.upper_leg + p.lower_leg
                        }),
                    },
                )
            }),
        ]
    }
}

// The UI uses flat keys; paths refer to validated fields in the upstream settings document.
#[derive(Clone, Copy)]
enum UiField {
    Flag,
    InvertedFlag,
    Decimal(f64, f64),
    Integer(i32, i32),
    Address,
    Choice(&'static [&'static str]),
}

const UI_FIELDS: &[(&str, &str, UiField)] = {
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
            Choice(&["enhanced", "classic"]),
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
        ("driverSendVelocity", "driverConfig.sendVelocity", Flag),
        ("vrcEnabled", "vrcOscConfig.enabled", Flag),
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
        ("stayAlignedEnabled", "stayAlignedConfig.enabled", Flag),
        (
            "stayAlignedPauseNotUpright",
            "stayAlignedConfig.pauseCenteringWhenNotUpright",
            Flag,
        ),
    ]
};

/// Settings profile data (`settings/<name>.json`). Accessors expose only runtime settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProfile {
    fields: Object,
}

impl Default for SettingsProfile {
    fn default() -> Self {
        Self {
            fields: DEFAULT_SETTINGS.clone(),
        }
    }
}

impl SettingsProfile {
    pub const VERSION: i32 = 2;

    pub fn version(&self) -> i32 {
        self.fields["version"]
            .as_i32()
            .expect("settings version is an integer")
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let version = read_version(&mut fields, Self::VERSION)?;
        fields.insert("version".to_owned(), version.into());
        merge_defaults(&mut fields, &DEFAULT_SETTINGS)?;
        let settings = Self { fields };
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
        if let Value::Object(routes) = settings.field("boneRoutingConfig", "manualRoutes") {
            for route in routes.values() {
                string_array(route)?;
            }
        } else if settings.field("boneRoutingConfig", "manualRoutes") != &Value::Null {
            return Err(ConfigError::schema("invalid manualRoutes"));
        }
        for keybind in settings.fields["keybinds"]
            .as_array()
            .expect("validated array shape")
        {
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
            .unwrap_or(15.0)
            .clamp(0.0, 30.0)
    }
    pub fn save_mounting_reset(&self) -> bool {
        self.flag("resetsConfig", "saveMountingReset")
    }
    pub fn auto_lying_yaw_reset(&self) -> bool {
        self.flag("resetsConfig", "autoLyingYawReset")
    }
    pub fn stay_aligned_enabled(&self) -> bool {
        self.flag("stayAlignedConfig", "enabled")
    }
    pub fn stay_aligned_pause_centering_when_not_upright(&self) -> bool {
        self.flag("stayAlignedConfig", "pauseCenteringWhenNotUpright")
    }
    pub fn global_mag_enabled(&self) -> bool {
        self.flag("trackersConfig", "globalMagEnabled")
    }
    pub fn trackers_over_hid(&self) -> bool {
        self.flag("hidConfig", "trackersOverHid")
    }
    pub fn set_stay_aligned_enabled(&mut self, enabled: bool) {
        self.set_field("stayAlignedConfig", "enabled", enabled.into());
    }
    pub fn set_stay_aligned_pause_centering_when_not_upright(&mut self, enabled: bool) {
        self.set_field(
            "stayAlignedConfig",
            "pauseCenteringWhenNotUpright",
            enabled.into(),
        );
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
        let entry = |section_key: &str, default_delay: f32, default_taps: u8| {
            let section = self
                .field("trackerActionConfig", section_key)
                .as_object()
                .expect("validated tracker action entry");
            let enabled = section
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(false);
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
        };
        let threshold = self
            .field("trackerActionConfig", "tapsTrackersOverThreshold")
            .as_i32()
            .unwrap_or(1)
            .clamp(1, 20) as usize;
        TrackerActionConfig {
            yaw: entry("yawResetAction", 0.2, 2),
            full: entry("fullResetAction", 1.4, 3),
            mounting: entry("mountingResetAction", 1.0, 3),
            taps_trackers_over_threshold: threshold,
        }
    }

    /// Iterates the UI fields of this profile without serializing the settings document.
    pub fn ui_values(&self) -> impl Iterator<Item = (&'static str, UiSettingValue<'_>)> {
        UI_FIELDS.iter().map(|&(key, path, rule)| {
            let mut parts = path.split('.');
            let mut value = &self.fields[parts.next().expect("settings path")];
            for part in parts {
                value = &value.as_object().expect("settings section")[part];
            }
            let wire = match (rule, value) {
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
            };
            (key, wire)
        })
    }

    fn decimal(value: &Value) -> Option<f64> {
        match value {
            Value::Number(n) => n.parse().ok(),
            _ => None,
        }
    }

    /// Applies one flat UI setting, preserving unrelated and unknown profile fields.
    /// Returns whether the stored value changed.
    pub fn set_ui_value_json(&mut self, key: &str, json: &str) -> Result<bool, ConfigError> {
        let &(_, path, rule) = UI_FIELDS
            .iter()
            .find(|(name, _, _)| *name == key)
            .ok_or_else(|| ConfigError::schema("unknown engine setting"))?;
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
                Self::decimal(&value).is_some_and(|n| (min..=max).contains(&n))
            }
            UiField::Integer(min, max) => {
                // JS has one numeric type; 9000.0 and 9000 select the same port.
                let n = Self::decimal(&value)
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
        let mut parts = path.split('.');
        let mut slot = self
            .fields
            .get_mut(parts.next().expect("settings path"))
            .expect("settings section");
        for part in parts {
            slot = slot
                .as_object_mut()
                .and_then(|o| o.get_mut(part))
                .expect("validated settings field");
        }
        let changed = if matches!(rule, UiField::Decimal(..)) {
            Self::decimal(slot) != Self::decimal(&value)
        } else {
            *slot != value
        };
        if changed {
            *slot = value;
        }
        Ok(changed)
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
            .unwrap_or("ENHANCED")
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

    fn muted_ids(&self, key: &str) -> impl Iterator<Item = &str> {
        self.fields[key]
            .as_array()
            .expect("validated mute list")
            .iter()
            .map(|item| item.as_str().expect("validated mute ID"))
    }

    fn array_mut(&mut self, key: &str) -> &mut Vec<Value> {
        match self.fields.get_mut(key) {
            Some(Value::Array(items)) => items,
            _ => unreachable!("validated settings array"),
        }
    }

    fn set_muted_id(&mut self, key: &str, id: &str, muted: bool) -> bool {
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
                "version" => {}
                "mutedChecklistSteps" | "mutedVRCWarnings" => {
                    if let Value::Array(items) = value {
                        for item in items {
                            if let Some(id) = item.as_str() {
                                self.set_muted_id(key, id, true);
                            }
                        }
                    }
                }
                "keybinds" => {
                    if let Value::Array(imported_keybinds) = value {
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
                "boneRoutingConfig" => {
                    if let Value::Object(src_obj) = value
                        && let Some(Value::Object(dst_obj)) =
                            self.fields.get_mut("boneRoutingConfig")
                    {
                        for (sub_key, sub_val) in src_obj {
                            if sub_key == "manualRoutes" {
                                merge_manual_routes(dst_obj, sub_val);
                            } else {
                                overlay_value(dst_obj, sub_key, sub_val);
                            }
                        }
                    }
                }
                "vmcConfig" => {
                    if let Value::Object(src_obj) = value
                        && let Some(Value::Object(dst_obj)) = self.fields.get_mut("vmcConfig")
                    {
                        for (sub_key, sub_val) in src_obj {
                            if sub_key == "vrmJson" && *sub_val == Value::Null {
                                continue;
                            }
                            overlay_value(dst_obj, sub_key, sub_val);
                        }
                    }
                }
                _ => overlay_value(&mut self.fields, key, value),
            }
        }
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

/// A recorded Stay Aligned pose in a user profile.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct StayAlignedPoseConfig {
    pub recorded: bool,
    pub enabled: bool,
    pub upper_leg_angle_in_deg: f32,
    pub lower_leg_angle_in_deg: f32,
    pub foot_angle_in_deg: f32,
}

/// Height, measurements, and relaxed poses (`user/<name>.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct UserProfile {
    version: i32,
    pub user_height: f32,
    pub proportions: BTreeMap<String, f32>,
    pub stay_aligned_poses: BTreeMap<String, StayAlignedPoseConfig>,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            user_height: DEFAULT_USER_HEIGHT,
            proportions: proportions_at(DEFAULT_USER_HEIGHT),
            stay_aligned_poses: BTreeMap::new(),
        }
    }
}

impl UserProfile {
    pub const VERSION: i32 = 2;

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
        let raw_version = fields.get("version").and_then(Value::as_i32);
        let version = read_version(&mut fields, Self::VERSION)?;
        let user_height = get_float(&fields, "userHeight", DEFAULT_USER_HEIGHT)?;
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
        let mut stay_aligned_poses = BTreeMap::new();
        for (name, value) in take_object(&mut fields, "stayAlignedPoses")? {
            let fields = value
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid relaxed pose"))?;
            stay_aligned_poses.insert(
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
        Ok(Self {
            version,
            user_height,
            proportions,
            stay_aligned_poses,
        })
    }

    pub fn to_json(&self) -> Result<String, ConfigError> {
        let proportions = self
            .proportions
            .iter()
            .map(|(name, &value)| Ok((name.clone(), float(value)?)))
            .collect::<Result<Object, ConfigError>>()?;
        let poses = self
            .stay_aligned_poses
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
            .collect::<Result<Object, ConfigError>>()?;
        Ok(encode_object(object([
            ("version", self.version.into()),
            ("userHeight", float(self.user_height)?),
            ("proportions", Value::Object(proportions)),
            ("stayAlignedPoses", Value::Object(poses)),
        ])))
    }

    /// Merges height, proportions, and Stay Aligned poses onto `self` without wiping existing
    /// entries absent from `imported`.
    pub fn merge_from(&mut self, imported: &UserProfile) {
        if imported.user_height.is_finite() && imported.user_height >= MIN_USER_HEIGHT {
            self.user_height = imported.user_height;
        }
        for (key, &value) in &imported.proportions {
            if value.is_finite() {
                self.proportions.insert(key.clone(), value);
            }
        }
        for (pose, &config) in &imported.stay_aligned_poses {
            self.stay_aligned_poses.insert(pose.clone(), config);
        }
    }
}

fn proportion_fields(p: &mut SkeletonProportions) -> [(&'static str, &mut f32); 17] {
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
            DEFAULT_USER_HEIGHT
        };
        let delta = (0.044 * h).min((ll_old - 0.10).max(0.0));
        props.insert("LOWER_LEG".to_owned(), ll_old - delta);
        props.insert("FOOT_DISTANCE".to_owned(), delta);
    }
}

fn proportions_at(height: f32) -> BTreeMap<String, f32> {
    proportion_fields(&mut SkeletonProportions::for_eye_height(Metres(height)))
        .into_iter()
        .map(|(key, value)| (key.to_owned(), *value))
        .collect()
}

/// Per-tracker preferences shared between profiles. Quaternions are stored in XYZW order.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackerConfig {
    pub body_part: Option<Bone>,
    pub custom_name: Option<String>,
    pub mounting_orientation: [f32; 4],
    pub mounting_reset_orientation: Option<[f32; 4]>,
    pub mag_enabled: Option<bool>,
    pub bone_offsets: BTreeMap<Bone, [f32; 3]>,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        Self {
            body_part: None,
            custom_name: None,
            mounting_orientation: [0.0, 0.0, 0.0, 1.0],
            mounting_reset_orientation: None,
            mag_enabled: None,
            bone_offsets: BTreeMap::new(),
        }
    }
}

/// Durable preferences for one receiver.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DongleConfig {
    pub custom_name: Option<String>,
}

/// `devices.json`: the UDP allowlist and hardware preferences shared by all profiles.
#[derive(Debug, Clone, PartialEq)]
pub struct DevicesConfig {
    version: i32,
    pub allowed_udp_devices: BTreeSet<String>,
    // Strings preserve valid upstream IDs not represented by the live hardware enum.
    pub trackers: BTreeMap<String, TrackerConfig>,
    pub dongles: BTreeMap<String, DongleConfig>,
}

impl Default for DevicesConfig {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            allowed_udp_devices: BTreeSet::new(),
            trackers: BTreeMap::new(),
            dongles: BTreeMap::new(),
        }
    }
}

impl DevicesConfig {
    pub const VERSION: i32 = 2;

    pub fn version(&self) -> i32 {
        self.version
    }

    pub fn tracker(&self, id: &HardwareTrackerId) -> Option<&TrackerConfig> {
        self.trackers.get(&id.to_string())
    }

    pub fn tracker_by_key(&self, key: &str) -> Option<&TrackerConfig> {
        self.trackers.get(key)
    }

    pub fn dongle(&self, id: &DongleId) -> Option<&DongleConfig> {
        self.dongles.get(id.0.as_ref())
    }

    /// Unions `allowed_udp_devices` and merges `trackers` and `dongles` onto `self`,
    /// preserving existing `bone_offsets` and `mounting_reset_orientation` when absent in `imported`.
    pub fn merge_from(&mut self, imported: &DevicesConfig) {
        self.allowed_udp_devices
            .extend(imported.allowed_udp_devices.iter().cloned());
        for (id, imp_tracker) in &imported.trackers {
            match self.trackers.get_mut(id) {
                None => {
                    self.trackers.insert(id.clone(), imp_tracker.clone());
                }
                Some(existing) => {
                    if imp_tracker.body_part.is_some() {
                        existing.body_part = imp_tracker.body_part;
                    }
                    if imp_tracker.custom_name.is_some() {
                        existing.custom_name = imp_tracker.custom_name.clone();
                    }
                    if imp_tracker.mounting_orientation != [0.0, 0.0, 0.0, 1.0] {
                        existing.mounting_orientation = imp_tracker.mounting_orientation;
                    }
                    if imp_tracker.mounting_reset_orientation.is_some() {
                        existing.mounting_reset_orientation =
                            imp_tracker.mounting_reset_orientation;
                    }
                    if imp_tracker.mag_enabled.is_some() {
                        existing.mag_enabled = imp_tracker.mag_enabled;
                    }
                    for (&bone, &offset) in &imp_tracker.bone_offsets {
                        existing.bone_offsets.insert(bone, offset);
                    }
                }
            }
        }
        for (id, imp_dongle) in &imported.dongles {
            match self.dongles.get_mut(id) {
                None => {
                    self.dongles.insert(id.clone(), imp_dongle.clone());
                }
                Some(existing) => {
                    if imp_dongle.custom_name.is_some() {
                        existing.custom_name = imp_dongle.custom_name.clone();
                    }
                }
            }
        }
    }

    pub fn set_assignment(&mut self, id: &HardwareTrackerId, bone: Option<Bone>) {
        let tracker = self.trackers.entry(id.to_string()).or_default();
        if tracker.body_part != bone {
            tracker.body_part = bone;
            tracker.mounting_reset_orientation = None;
        }
    }

    pub fn set_mounting(
        &mut self,
        id: &HardwareTrackerId,
        mounting: Rotation<SensorSpace, BoneSpace>,
    ) {
        let tracker = self.trackers.entry(id.to_string()).or_default();
        tracker.mounting_orientation = mounting.xyzw();
        tracker.mounting_reset_orientation = None;
    }

    pub fn allow_udp_device(&mut self, mac_or_host: &str) -> bool {
        self.allowed_udp_devices
            .insert(mac_or_host.to_ascii_uppercase())
    }

    pub fn forget_tracker(&mut self, id: &HardwareTrackerId) -> bool {
        self.trackers.remove(&id.to_string()).is_some()
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let input_version = fields
            .get("version")
            .map(|v| {
                v.as_i32()
                    .ok_or_else(|| ConfigError::schema("invalid version"))
            })
            .transpose()?
            .unwrap_or(0);
        let version = read_version(&mut fields, Self::VERSION)?;
        let mut config = Self {
            version,
            ..Self::default()
        };
        if let Some(value) = fields.remove("allowedUdpDevices") {
            config.allowed_udp_devices.extend(
                string_array(&value)?
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
        }
        let mut explicit_canonical = BTreeSet::new();
        for (name, value) in take_object(&mut fields, "trackers")? {
            let fields = value
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid tracker config"))?;
            let name = if input_version < Self::VERSION {
                prefix_device_v1(name)
            } else {
                name
            };
            let body_part = get_opt(fields, "bodyPart", Value::as_str)?.and_then(parse_bone);
            let mounting_orientation = fields
                .get("mountingOrientation")
                .map(|value| coordinates(value, ["x", "y", "z", "w"]))
                .transpose()?
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let mounting_reset_orientation = match fields.get("mountingResetOrientation") {
                None | Some(Value::Null) => None,
                Some(value) => Some(coordinates(value, ["x", "y", "z", "w"])?),
            };
            let mut bone_offsets = BTreeMap::new();
            if let Some(value) = fields.get("boneOffsets") {
                let fields = value
                    .as_object()
                    .ok_or_else(|| ConfigError::schema("invalid boneOffsets"))?;
                for (bone, value) in fields {
                    if let Some(bone) = parse_bone(bone) {
                        bone_offsets.insert(bone, coordinates(value, ["x", "y", "z"])?);
                    }
                }
            }
            let tracker = TrackerConfig {
                body_part,
                mounting_orientation,
                mounting_reset_orientation,
                bone_offsets,
                custom_name: get_opt(fields, "customName", Value::as_str)?.map(str::to_owned),
                mag_enabled: get_opt(fields, "magEnabled", Value::as_bool)?,
            };
            if let Ok(parsed) = name.parse::<HardwareTrackerId>() {
                let canonical = parsed.to_string();
                let is_explicit = canonical == name;
                if is_explicit {
                    explicit_canonical.insert(canonical.clone());
                    config.trackers.insert(canonical, tracker);
                } else if !explicit_canonical.contains(&canonical) {
                    config.trackers.entry(canonical).or_insert(tracker);
                }
            } else {
                config.trackers.insert(name, tracker);
            }
        }
        for (name, value) in take_object(&mut fields, "dongles")? {
            let fields = value
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid dongle config"))?;
            let custom_name = get_opt(fields, "customName", Value::as_str)?.map(str::to_owned);
            config.dongles.insert(name, DongleConfig { custom_name });
        }
        Ok(config)
    }

    pub fn to_json(&self) -> Result<String, ConfigError> {
        let trackers = self
            .trackers
            .iter()
            .map(|(name, tracker)| {
                let bone_offsets = tracker
                    .bone_offsets
                    .iter()
                    .map(|(&bone, offset)| {
                        Ok((
                            bone_name(bone).to_owned(),
                            vector(["x", "y", "z"], *offset)?,
                        ))
                    })
                    .collect::<Result<Object, ConfigError>>()?;
                let mounting_reset = tracker
                    .mounting_reset_orientation
                    .map(|values| vector(["x", "y", "z", "w"], values))
                    .transpose()?
                    .unwrap_or(Value::Null);
                Ok((
                    name.clone(),
                    Value::Object(object([
                        (
                            "bodyPart",
                            tracker
                                .body_part
                                .map_or(Value::Null, |bone| bone_name(bone).into()),
                        ),
                        (
                            "customName",
                            optional_string(tracker.custom_name.as_deref()),
                        ),
                        (
                            "mountingOrientation",
                            vector(["x", "y", "z", "w"], tracker.mounting_orientation)?,
                        ),
                        ("mountingResetOrientation", mounting_reset),
                        (
                            "magEnabled",
                            tracker.mag_enabled.map_or(Value::Null, Value::from),
                        ),
                        ("boneOffsets", Value::Object(bone_offsets)),
                    ])),
                ))
            })
            .collect::<Result<Object, ConfigError>>()?;
        let dongles = self
            .dongles
            .iter()
            .map(|(name, config)| {
                (
                    name.clone(),
                    Value::Object(object([(
                        "customName",
                        optional_string(config.custom_name.as_deref()),
                    )])),
                )
            })
            .collect();
        Ok(encode_object(object([
            ("version", self.version.into()),
            (
                "allowedUdpDevices",
                Value::Array(
                    self.allowed_udp_devices
                        .iter()
                        .map(|value| value.as_str().into())
                        .collect(),
                ),
            ),
            ("trackers", Value::Object(trackers)),
            ("dongles", Value::Object(dongles)),
        ])))
    }
}

fn prefix_device_v1(id: String) -> String {
    if ["vmc:", "vrcosc:", "udp:", "hid:", "driver:"]
        .into_iter()
        .any(|prefix| id.starts_with(prefix))
    {
        return id;
    }
    if let Some((host, sensor)) = id.rsplit_once(':')
        && (is_mac(host) || is_ipv4_shape(host))
        && (1..=9).contains(&sensor.len())
        && sensor.bytes().all(|value| value.is_ascii_digit())
    {
        let sensor = sensor.trim_start_matches('0');
        return format!(
            "udp:{host}:{}",
            if sensor.is_empty() { "0" } else { sensor }
        );
    }
    if matches!(id.len(), 12 | 16) && is_upper_hex(&id) {
        return format!("hid:{id}");
    }
    format!("driver:{id}")
}

fn is_upper_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'A'..=b'F'))
}

fn is_mac(value: &str) -> bool {
    value.len() == 17
        && value
            .split(':')
            .all(|part| part.len() == 2 && is_upper_hex(part))
}

fn is_ipv4_shape(value: &str) -> bool {
    let mut parts = value.split('.');
    (0..4).all(|_| {
        parts.next().is_some_and(|part| {
            (1..=3).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        })
    }) && parts.next().is_none()
}

// SolarXR BodyPart wire IDs, not the solver's topological index.
const BODY_PART_NAMES: [&str; 62] = [
    "NONE",
    "HEAD",
    "NECK",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "LEFT_UPPER_LEG",
    "RIGHT_UPPER_LEG",
    "LEFT_LOWER_LEG",
    "RIGHT_LOWER_LEG",
    "LEFT_FOOT",
    "RIGHT_FOOT",
    "LEFT_UPPER_ARM",
    "RIGHT_UPPER_ARM",
    "LEFT_LOWER_ARM",
    "RIGHT_LOWER_ARM",
    "LEFT_HAND",
    "RIGHT_HAND",
    "LEFT_SHOULDER",
    "RIGHT_SHOULDER",
    "LEFT_THUMB_METACARPAL",
    "LEFT_THUMB_PROXIMAL",
    "LEFT_THUMB_DISTAL",
    "LEFT_INDEX_PROXIMAL",
    "LEFT_INDEX_INTERMEDIATE",
    "LEFT_INDEX_DISTAL",
    "LEFT_MIDDLE_PROXIMAL",
    "LEFT_MIDDLE_INTERMEDIATE",
    "LEFT_MIDDLE_DISTAL",
    "LEFT_RING_PROXIMAL",
    "LEFT_RING_INTERMEDIATE",
    "LEFT_RING_DISTAL",
    "LEFT_LITTLE_PROXIMAL",
    "LEFT_LITTLE_INTERMEDIATE",
    "LEFT_LITTLE_DISTAL",
    "RIGHT_THUMB_METACARPAL",
    "RIGHT_THUMB_PROXIMAL",
    "RIGHT_THUMB_DISTAL",
    "RIGHT_INDEX_PROXIMAL",
    "RIGHT_INDEX_INTERMEDIATE",
    "RIGHT_INDEX_DISTAL",
    "RIGHT_MIDDLE_PROXIMAL",
    "RIGHT_MIDDLE_INTERMEDIATE",
    "RIGHT_MIDDLE_DISTAL",
    "RIGHT_RING_PROXIMAL",
    "RIGHT_RING_INTERMEDIATE",
    "RIGHT_RING_DISTAL",
    "RIGHT_LITTLE_PROXIMAL",
    "RIGHT_LITTLE_INTERMEDIATE",
    "RIGHT_LITTLE_DISTAL",
    "LEFT_BIG_TOE",
    "LEFT_INDEX_TOE",
    "LEFT_MIDDLE_TOE",
    "LEFT_RING_TOE",
    "LEFT_LITTLE_TOE",
    "RIGHT_BIG_TOE",
    "RIGHT_INDEX_TOE",
    "RIGHT_MIDDLE_TOE",
    "RIGHT_RING_TOE",
    "RIGHT_LITTLE_TOE",
];

pub(crate) fn bone_name(bone: Bone) -> &'static str {
    BODY_PART_NAMES[usize::from(bone.solarxr_body_part_id())]
}

pub(crate) fn parse_bone(name: &str) -> Option<Bone> {
    let index = BODY_PART_NAMES.iter().position(|&value| value == name)?;
    Bone::from_solarxr_body_part_id(u8::try_from(index).ok()?)
}

fn parse_object(raw: &str) -> Result<Object, ConfigError> {
    match codec::parse_json(raw)? {
        Value::Object(fields) => Ok(fields),
        _ => Err(ConfigError::schema("expected a JSON object")),
    }
}

fn encode_object(fields: Object) -> String {
    codec::encode_object(&fields)
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Object {
    fields
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

fn take_object(fields: &mut Object, key: &'static str) -> Result<Object, ConfigError> {
    match fields.remove(key) {
        None => Ok(Object::new()),
        Some(Value::Object(fields)) => Ok(fields),
        _ => Err(ConfigError::schema(key)),
    }
}

fn read_version(fields: &mut Object, current: i32) -> Result<i32, ConfigError> {
    match fields.remove("version") {
        None => Ok(current),
        Some(value) => value
            .as_i32()
            .filter(|&version| version >= 0)
            .map(|version| version.max(current))
            .ok_or_else(|| ConfigError::schema("invalid version")),
    }
}

fn read_string(
    fields: &mut Object,
    key: &'static str,
    target: &mut String,
) -> Result<(), ConfigError> {
    match fields.remove(key) {
        None => Ok(()),
        Some(Value::String(value)) => {
            *target = value;
            Ok(())
        }
        _ => Err(ConfigError::schema(key)),
    }
}

fn string_array(value: &Value) -> Result<&[Value], ConfigError> {
    let array = value
        .as_array()
        .ok_or_else(|| ConfigError::schema("expected a string array"))?;
    if array.iter().any(|item| item.as_str().is_none()) {
        return Err(ConfigError::schema("expected a string array item"));
    }
    Ok(array)
}

fn get_float(fields: &Object, key: &'static str, default: f32) -> Result<f32, ConfigError> {
    fields.get(key).map_or(Ok(default), |value| {
        value.as_f32().ok_or_else(|| ConfigError::schema(key))
    })
}

fn get_bool(fields: &Object, key: &'static str, default: bool) -> Result<bool, ConfigError> {
    fields.get(key).map_or(Ok(default), |value| {
        value.as_bool().ok_or_else(|| ConfigError::schema(key))
    })
}

fn get_opt<'a, T>(
    fields: &'a Object,
    key: &'static str,
    from_value: impl FnOnce(&'a Value) -> Option<T>,
) -> Result<Option<T>, ConfigError> {
    match fields.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => from_value(value)
            .map(Some)
            .ok_or_else(|| ConfigError::schema(key)),
    }
}

fn optional_string(value: Option<&str>) -> Value {
    value.map_or(Value::Null, Value::from)
}

pub(crate) fn float(value: f32) -> Result<Value, ConfigError> {
    if !value.is_finite() {
        return Err(ConfigError::schema("non-finite number"));
    }
    Ok(Value::Number(value.to_string()))
}

fn coordinates<const N: usize>(
    value: &Value,
    axes: [&'static str; N],
) -> Result<[f32; N], ConfigError> {
    let fields = value
        .as_object()
        .ok_or_else(|| ConfigError::schema("expected a coordinate object"))?;
    let mut result = [0.0; N];
    for (index, axis) in axes.into_iter().enumerate() {
        result[index] = fields
            .get(axis)
            .and_then(Value::as_f32)
            .ok_or_else(|| ConfigError::schema("invalid coordinate"))?;
    }
    Ok(result)
}

fn vector<const N: usize>(axes: [&str; N], values: [f32; N]) -> Result<Value, ConfigError> {
    axes.into_iter()
        .zip(values)
        .map(|(axis, value)| Ok((axis.to_owned(), float(value)?)))
        .collect::<Result<Object, ConfigError>>()
        .map(Value::Object)
}

fn safe_profile_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0', ':'])
}

/// Single-writer store for the SlimeVR config directory. Callers schedule debounce and flushes.
#[derive(Debug)]
pub struct ConfigStore {
    root: PathBuf,
}

impl ConfigStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            root: if root.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                root
            },
        }
    }

    /// Returns the configuration directory used for profiles and UI preferences.
    pub fn directory(&self) -> &Path {
        &self.root
    }

    /// Reads the UI-owned preferences document, if one has been saved.
    ///
    /// # Errors
    /// Returns an error if the preferences file exists but cannot be read.
    pub fn load_ui_preferences(&self) -> Result<Option<String>, ConfigError> {
        read_optional(&self.root.join(UI_PREFERENCES_FILE))
    }

    /// Atomically replaces the opaque UI preferences document.
    ///
    /// # Errors
    /// Returns an error if the directory cannot be created or the file cannot be saved.
    pub fn save_ui_preferences(&self, json: &[u8]) -> Result<(), ConfigError> {
        fs::create_dir_all(&self.root).map_err(|error| ConfigError::io(&self.root, error))?;
        atomic_replace(&self.root.join(UI_PREFERENCES_FILE), json)
    }

    /// Reads the global, active profile, device, and UI documents without changing them.
    ///
    /// # Errors
    /// Returns an error if a document exists but cannot be read.
    pub fn raw_config(&self) -> Result<String, ConfigError> {
        use std::fmt::Write as _;

        let global_path = self.root.join(GLOBAL_FILE);
        let global = read_optional(&global_path)?;
        let mut output = String::new();
        let mut append = |path: &Path, contents: Option<&str>| {
            let name = path
                .strip_prefix(&self.root)
                .expect("config file is inside its directory");
            writeln!(
                output,
                "[{}]\n{}\n",
                name.display(),
                contents.unwrap_or("(not found)").trim_end()
            )
            .expect("writing to a String cannot fail");
        };
        append(&global_path, global.as_deref());
        if let Some(global) = global
            .as_deref()
            .and_then(|raw| GlobalConfig::from_json(raw).ok())
        {
            for (kind, profile) in [
                ("settings", &global.selected_settings_profile),
                ("user", &global.selected_user_profile),
            ] {
                let path = self.profile_path(kind, profile)?;
                append(&path, read_optional(&path)?.as_deref());
            }
        }
        let devices_path = self.root.join(DEVICES_FILE);
        append(&devices_path, read_optional(&devices_path)?.as_deref());
        append(
            &self.root.join(UI_PREFERENCES_FILE),
            self.load_ui_preferences()?.as_deref(),
        );
        Ok(output)
    }

    /// Loads the active profiles. With no JSON selector, imports legacy YAML once.
    /// Existing split-profile documents and backups take precedence over legacy data.
    pub fn load(&self) -> Result<PersistentSnapshot, ConfigError> {
        self.ensure_directories()?;
        let global_path = self.root.join(GLOBAL_FILE);
        let stored_global = read_with_backup(&global_path, GlobalConfig::from_json)?;
        let new_global = stored_global.is_none();
        let global = stored_global.unwrap_or_default();
        let settings_path = self.profile_path("settings", &global.selected_settings_profile)?;
        let user_path = self.profile_path("user", &global.selected_user_profile)?;
        let devices_path = self.root.join(DEVICES_FILE);
        let mut settings = read_with_backup(&settings_path, SettingsProfile::from_json)?;
        let mut user = read_with_backup(&user_path, UserProfile::from_json)?;
        let mut devices = read_with_backup(&devices_path, DevicesConfig::from_json)?;
        let new_settings = settings.is_none();
        let new_user = user.is_none();
        let new_devices = devices.is_none();
        // Backups repaired by read_with_backup count as an existing selector.
        if new_global && (new_settings || new_user || new_devices) {
            let legacy_path = self.root.join(LEGACY_FILE);
            if let Some(raw) = read_optional(&legacy_path)?
                && let Some(imported) =
                    crate::legacy::migrate(&raw).map_err(|error| error.at(&legacy_path))?
            {
                if settings.is_none() {
                    settings = Some(imported.settings);
                }
                if user.is_none() {
                    user = Some(imported.user);
                }
                if devices.is_none() {
                    devices = Some(imported.devices);
                }
            }
        }
        let settings = settings.unwrap_or_default();
        let user = user.unwrap_or_default();
        let devices = devices.unwrap_or_default();
        if new_settings {
            atomic_replace(&settings_path, settings.to_json().as_bytes())?;
        }
        if new_user {
            atomic_replace(&user_path, user.to_json()?.as_bytes())?;
        }
        if new_devices {
            atomic_replace(&devices_path, devices.to_json()?.as_bytes())?;
        }
        if new_global {
            atomic_replace(&global_path, global.to_json().as_bytes())?;
        }
        Ok(PersistentSnapshot::from_profiles(
            Revision(0),
            global,
            settings,
            user,
            devices,
        ))
    }

    /// Saves all active documents, writing the global profile selectors last.
    pub fn save(&self, snapshot: &PersistentSnapshot) -> Result<(), ConfigError> {
        self.ensure_directories()?;
        let global = snapshot.global();
        let settings_path = self.profile_path("settings", &global.selected_settings_profile)?;
        let user_path = self.profile_path("user", &global.selected_user_profile)?;
        let devices_path = self.root.join(DEVICES_FILE);
        let user = snapshot
            .user()
            .to_json()
            .map_err(|error| error.at(&user_path))?;
        let devices = snapshot
            .devices()
            .to_json()
            .map_err(|error| error.at(&devices_path))?;
        save_document(
            &settings_path,
            &snapshot.settings().to_json(),
            SettingsProfile::from_json,
        )?;
        save_document(&user_path, &user, UserProfile::from_json)?;
        save_document(&devices_path, &devices, DevicesConfig::from_json)?;
        self.save_selector(global)
    }

    /// Saves an inactive or active settings profile without changing the selector.
    pub fn save_settings_profile(
        &self,
        name: &str,
        settings: &SettingsProfile,
    ) -> Result<(), ConfigError> {
        let path = self.profile_path("settings", name)?;
        self.ensure_directories()?;
        save_document(&path, &settings.to_json(), SettingsProfile::from_json)
    }

    /// Saves an inactive or active user profile without changing the selector.
    pub fn save_user_profile(&self, name: &str, user: &UserProfile) -> Result<(), ConfigError> {
        let path = self.profile_path("user", name)?;
        self.ensure_directories()?;
        let json = user.to_json().map_err(|error| error.at(&path))?;
        save_document(&path, &json, UserProfile::from_json)
    }

    pub fn list_settings_profiles(&self) -> Vec<String> {
        self.list_profiles("settings")
    }

    pub fn list_user_profiles(&self) -> Vec<String> {
        self.list_profiles("user")
    }

    pub fn load_settings_profiles(&self) -> Result<BTreeMap<String, SettingsProfile>, ConfigError> {
        self.load_profiles("settings", SettingsProfile::from_json)
    }

    pub fn load_user_profiles(&self) -> Result<BTreeMap<String, UserProfile>, ConfigError> {
        self.load_profiles("user", UserProfile::from_json)
    }

    fn load_profiles<T>(
        &self,
        kind: &str,
        parse: fn(&str) -> Result<T, ConfigError>,
    ) -> Result<BTreeMap<String, T>, ConfigError> {
        let dir = self.root.join(kind);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(error) => return Err(ConfigError::io(&dir, error)),
        };
        let mut stems = BTreeSet::new();
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|ty| ty.is_file()) {
                continue;
            }
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            let stem = file_name
                .strip_suffix(".json.bak")
                .or_else(|| file_name.strip_suffix(".json"));
            if let Some(stem) = stem.filter(|name| safe_profile_name(name)) {
                stems.insert(stem.to_owned());
            }
        }
        let mut profiles = BTreeMap::new();
        for stem in stems {
            let path = dir.join(format!("{stem}.json"));
            if let Ok(Some(profile)) = read_with_backup(&path, parse) {
                profiles.insert(stem, profile);
            }
        }
        Ok(profiles)
    }

    fn list_profiles(&self, kind: &str) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(self.root.join(kind)) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "json")
                    && entry.file_type().is_ok_and(|ty| ty.is_file())
                    && let Some(name) = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .filter(|s| safe_profile_name(s))
                {
                    names.push(name.to_owned());
                }
            }
        }
        if names.is_empty() {
            names.push(DEFAULT_PROFILE.to_owned());
        } else {
            names.sort_unstable();
        }
        names
    }

    pub fn create_settings_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.ensure_new_profile("settings", name)?;
        self.save_settings_profile(name, &SettingsProfile::default())
    }

    pub fn create_user_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.ensure_new_profile("user", name)?;
        self.save_user_profile(name, &UserProfile::default())
    }

    pub fn duplicate_settings_profile(
        &self,
        name: &str,
        profile: &SettingsProfile,
    ) -> Result<(), ConfigError> {
        self.ensure_new_profile("settings", name)?;
        self.save_settings_profile(name, profile)
    }

    pub fn duplicate_user_profile(
        &self,
        name: &str,
        profile: &UserProfile,
    ) -> Result<(), ConfigError> {
        self.ensure_new_profile("user", name)?;
        self.save_user_profile(name, profile)
    }

    pub fn rename_settings_profile(
        &self,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_profile: Option<&SettingsProfile>,
    ) -> Result<(), ConfigError> {
        self.rename_profile(
            "settings",
            old_name,
            new_name,
            active_global,
            active_profile.map(SettingsProfile::to_json),
            SettingsProfile::from_json,
            |profile| Ok(profile.to_json()),
        )
    }

    pub fn rename_user_profile(
        &self,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_profile: Option<&UserProfile>,
    ) -> Result<(), ConfigError> {
        let active_json = active_profile.map(UserProfile::to_json).transpose()?;
        self.rename_profile(
            "user",
            old_name,
            new_name,
            active_global,
            active_json,
            UserProfile::from_json,
            UserProfile::to_json,
        )
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "shared settings/user profile rename implementation"
    )]
    fn rename_profile<T>(
        &self,
        kind: &str,
        old_name: &str,
        new_name: &str,
        active_global: Option<&GlobalConfig>,
        active_json: Option<String>,
        parse: fn(&str) -> Result<T, ConfigError>,
        encode: fn(&T) -> Result<String, ConfigError>,
    ) -> Result<(), ConfigError> {
        self.ensure_directories()?;
        let old_path = self.profile_path(kind, old_name)?;
        let new_path = self.profile_path(kind, new_name)?;
        if old_name == new_name {
            return Err(ConfigError::schema("profile already exists").at(&new_path));
        }
        self.ensure_new_profile(kind, new_name)?;

        let is_user = kind == "user";
        if active_global.is_none() {
            let disk_global =
                read_with_backup(&self.root.join(GLOBAL_FILE), GlobalConfig::from_json)?
                    .unwrap_or_default();
            let active = if is_user {
                &disk_global.selected_user_profile
            } else {
                &disk_global.selected_settings_profile
            };
            if old_name == active || (cfg!(windows) && old_name.eq_ignore_ascii_case(active)) {
                return Err(ConfigError::schema(
                    "cannot rename active profile without active global config",
                )
                .at(&old_path));
            }
        }

        let json = match active_json {
            Some(json) => json,
            None => {
                let loaded = read_with_backup(&old_path, parse)?
                    .ok_or_else(|| missing_profile(&old_path))?;
                encode(&loaded).map_err(|error| error.at(&new_path))?
            }
        };

        save_document(&new_path, &json, parse)?;

        if let Some(global) = active_global {
            let mut updated = global.clone();
            if is_user {
                updated.selected_user_profile = new_name.to_owned();
            } else {
                updated.selected_settings_profile = new_name.to_owned();
            }
            if let Err(error) = self.save_selector(&updated) {
                let _ = fs::remove_file(&new_path);
                let _ = sync_directory(new_path.parent().expect("profile directory"));
                return Err(error);
            }
        }

        for candidate in [&backup_path(&old_path), &old_path] {
            match fs::remove_file(candidate) {
                Ok(()) => (),
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => {
                    if active_global.is_none() {
                        return Err(ConfigError::io(candidate, error));
                    }
                }
            }
        }
        let dir = old_path.parent().expect("profile directory");
        if active_global.is_some() {
            let _ = sync_directory(dir);
            Ok(())
        } else {
            sync_directory(dir)
        }
    }

    fn ensure_new_profile(&self, kind: &str, name: &str) -> Result<(), ConfigError> {
        let path = self.profile_path(kind, name)?;
        for candidate in [&path, &backup_path(&path)] {
            if candidate
                .try_exists()
                .map_err(|err| ConfigError::io(candidate, err))?
            {
                return Err(ConfigError::schema("profile already exists").at(&path));
            }
        }
        Ok(())
    }

    pub fn delete_settings_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.delete_profile("settings", name)
    }

    pub fn delete_user_profile(&self, name: &str) -> Result<(), ConfigError> {
        self.delete_profile("user", name)
    }

    fn delete_profile(&self, kind: &str, name: &str) -> Result<(), ConfigError> {
        let path = self.profile_path(kind, name)?;
        let global = read_with_backup(&self.root.join(GLOBAL_FILE), GlobalConfig::from_json)?
            .unwrap_or_default();
        let active = if kind == "settings" {
            global.selected_settings_profile
        } else {
            global.selected_user_profile
        };
        if name == active || (cfg!(windows) && name.eq_ignore_ascii_case(&active)) {
            return Err(ConfigError::schema("cannot delete the active profile").at(&path));
        }
        let mut removed = false;
        for candidate in [&backup_path(&path), &path] {
            match fs::remove_file(candidate) {
                Ok(()) => removed = true,
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => return Err(ConfigError::io(candidate, error)),
            }
        }
        if !removed {
            return Err(missing_profile(&path));
        }
        sync_directory(path.parent().expect("profile directory"))
    }

    /// Flushes the old settings profile and commits the new selector only after the target is loaded.
    pub fn switch_settings_profile(
        &self,
        current: &mut PersistentSnapshot,
        name: &str,
    ) -> Result<(), ConfigError> {
        if name == current.global().selected_settings_profile {
            return Ok(());
        }
        let target = self.profile_path("settings", name)?;
        self.save_settings_profile(
            &current.global().selected_settings_profile,
            current.settings(),
        )?;
        let profile = read_with_backup(&target, SettingsProfile::from_json)?
            .ok_or_else(|| missing_profile(&target))?;
        let mut global = current.global().clone();
        global.selected_settings_profile = name.to_owned();
        self.save_selector(&global)?;
        let profiles = current.profiles_mut();
        profiles.settings = profile;
        profiles.global = global;
        Ok(())
    }

    /// Flushes the old user profile and commits the new selector only after the target is loaded.
    pub fn switch_user_profile(
        &self,
        current: &mut PersistentSnapshot,
        name: &str,
    ) -> Result<(), ConfigError> {
        if name == current.global().selected_user_profile {
            return Ok(());
        }
        let target = self.profile_path("user", name)?;
        self.save_user_profile(&current.global().selected_user_profile, current.user())?;
        let profile = read_with_backup(&target, UserProfile::from_json)?
            .ok_or_else(|| missing_profile(&target))?;
        let mut global = current.global().clone();
        global.selected_user_profile = name.to_owned();
        self.save_selector(&global)?;
        let profiles = current.profiles_mut();
        profiles.user = profile;
        profiles.global = global;
        Ok(())
    }

    fn save_selector(&self, global: &GlobalConfig) -> Result<(), ConfigError> {
        save_document(
            &self.root.join(GLOBAL_FILE),
            &global.to_json(),
            GlobalConfig::from_json,
        )
    }

    fn profile_path(&self, directory: &str, name: &str) -> Result<PathBuf, ConfigError> {
        if !safe_profile_name(name) {
            return Err(ConfigError::schema("invalid profile name"));
        }
        Ok(self.root.join(directory).join(format!("{name}.json")))
    }

    fn ensure_directories(&self) -> Result<(), ConfigError> {
        fs::create_dir_all(&self.root).map_err(|error| ConfigError::io(&self.root, error))?;
        let mut changed = false;
        for dir in ["settings", "user"] {
            let path = self.root.join(dir);
            match fs::create_dir(&path) {
                Ok(()) => changed = true,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => (),
                Err(error) => return Err(ConfigError::io(&path, error)),
            }
        }
        if changed {
            sync_directory(&self.root)?;
        }
        Ok(())
    }
}

fn missing_profile(path: &Path) -> ConfigError {
    ConfigError::io(
        path,
        io::Error::new(io::ErrorKind::NotFound, "profile does not exist"),
    )
}

fn backup_path(path: &Path) -> PathBuf {
    let mut file = OsString::from(path.as_os_str());
    file.push(".bak");
    file.into()
}

fn read_optional(path: &Path) -> Result<Option<String>, ConfigError> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ConfigError::io(path, error)),
    }
}

fn read_with_backup<T>(
    path: &Path,
    parse: fn(&str) -> Result<T, ConfigError>,
) -> Result<Option<T>, ConfigError> {
    let failure = match read_optional(path) {
        Ok(Some(raw)) => match parse(&raw) {
            Ok(value) => return Ok(Some(value)),
            Err(error) => Some(error.at(path)),
        },
        Ok(None) => None,
        Err(error) if error.invalid_utf8() => Some(error),
        Err(error) => return Err(error),
    };
    let backup = backup_path(path);
    if let Some(raw) = read_optional(&backup)? {
        let value = parse(&raw).map_err(|error| error.at(&backup))?;
        atomic_replace(path, raw.as_bytes())?;
        return Ok(Some(value));
    }
    failure.map_or(Ok(None), Err)
}

fn save_document<T>(
    path: &Path,
    contents: &str,
    parse: fn(&str) -> Result<T, ConfigError>,
) -> Result<(), ConfigError> {
    match read_optional(path) {
        Ok(Some(previous)) => {
            if previous == contents {
                return Ok(());
            }
            if parse(&previous).is_ok() {
                atomic_replace(&backup_path(path), previous.as_bytes())?;
            }
        }
        Ok(None) => (),
        Err(error) if error.invalid_utf8() => (),
        Err(error) => return Err(error),
    }
    atomic_replace(path, contents.as_bytes())
}

fn atomic_replace(path: &Path, bytes: &[u8]) -> Result<(), ConfigError> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (temp, mut file) = loop {
        let mut name = path.as_os_str().to_owned();
        let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        name.push(format!(".tmp-{}-{serial}", std::process::id()));
        let temp = PathBuf::from(name);
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(ConfigError::io(&temp, error)),
        }
    };
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written.and_then(|()| fs::rename(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(ConfigError::io(path, error));
    }
    sync_directory(path.parent().expect("configuration paths have a parent"))
}

fn sync_directory(path: &Path) -> Result<(), ConfigError> {
    // Directory fsync makes the rename durable on Unix. Windows has no equivalent std handle.
    #[cfg(unix)]
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| ConfigError::io(path, error))?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod profile_ops_tests {
    use super::*;
    use std::env;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = env::temp_dir().join(format!(
                "slimevr-state-{label}-{}-{ts}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn duplicate_and_rename_preserve_contents_and_clean_up_old_files() {
        let dir = TempDir::new("dup-rename");
        let store = ConfigStore::new(&dir.0);
        let initial = store.load().unwrap();

        let mut custom_settings = initial.settings().clone();
        custom_settings.set_stay_aligned_enabled(true);
        custom_settings.set_vmc_vrm_json(Some("{\"vrm\":1}".to_owned()));
        custom_settings.set_vrc_warning_muted("shoulderTrackingOk", true);

        store
            .duplicate_settings_profile("dup-settings", &custom_settings)
            .unwrap();
        assert!(
            store
                .duplicate_settings_profile("dup-settings", &custom_settings)
                .is_err()
        );

        // Save twice to generate a .bak file, then rename inactive profile.
        let mut updated_dup = custom_settings.clone();
        updated_dup.set_vrchat_osc_enabled(true);
        store
            .save_settings_profile("dup-settings", &updated_dup)
            .unwrap();
        assert!(dir.0.join("settings/dup-settings.json.bak").exists());

        store
            .rename_settings_profile("dup-settings", "renamed-settings", None, None)
            .unwrap();
        assert!(!dir.0.join("settings/dup-settings.json").exists());
        assert!(!dir.0.join("settings/dup-settings.json.bak").exists());
        assert!(dir.0.join("settings/renamed-settings.json").exists());

        // Rename active user profile and verify global.json updates.
        let mut active_user = initial.user().clone();
        active_user.stay_aligned_poses.insert(
            "STANDING".to_owned(),
            StayAlignedPoseConfig {
                recorded: true,
                enabled: true,
                upper_leg_angle_in_deg: 5.0,
                lower_leg_angle_in_deg: -2.0,
                foot_angle_in_deg: 10.0,
            },
        );
        store
            .rename_user_profile(
                "default",
                "main-user",
                Some(initial.global()),
                Some(&active_user),
            )
            .unwrap();
        assert!(!dir.0.join("user/default.json").exists());
        let reloaded = store.load().unwrap();
        assert_eq!(reloaded.global().selected_user_profile, "main-user");
        assert!(reloaded.user().stay_aligned_poses["STANDING"].recorded);

        // Switching to renamed inactive settings profile loads the preserved fields.
        let mut current = reloaded;
        store
            .switch_settings_profile(&mut current, "renamed-settings")
            .unwrap();
        assert!(current.settings().stay_aligned_enabled());
        assert!(current.settings().vrchat_osc_enabled());
        assert_eq!(current.settings().vmc_vrm_json(), Some("{\"vrm\":1}"));
        assert!(current.settings().vrc_warning_muted("shoulderTrackingOk"));
    }

    #[test]
    fn merge_from_preserves_existing_fields_across_settings_user_and_devices() {
        let mut base_settings = SettingsProfile::from_json(
            r#"{
                "version": 2,
                "mutedChecklistSteps": ["STEP_EXISTING"],
                "mutedVRCWarnings": ["WARN_EXISTING"],
                "boneRoutingConfig": {"automatic": false, "manualRoutes": {"LEFT_HAND": ["DRIVER"]}},
                "keybinds": [
                    {"id": "YAW_RESET", "binding": "CTRL+F8", "delay": 0.5, "extra": "keep"},
                    {"id": "FULL_RESET", "binding": "CTRL+ALT+SHIFT+Y", "delay": 0.0}
                ],
                "vmcConfig": {"enabled": false, "vrmJson": "{\"existing\":true}"},
                "unknownSection": {"keep": 42, "override": 1}
            }"#,
        )
        .unwrap();

        let imported_settings = SettingsProfile::from_json(
            r#"{
                "version": 2,
                "mutedChecklistSteps": ["STEP_NEW", "STEP_EXISTING"],
                "mutedVRCWarnings": ["WARN_NEW"],
                "boneRoutingConfig": {"automatic": true, "manualRoutes": {"LEFT_HAND": ["VRC_OSC"], "RIGHT_HAND": ["DRIVER"]}},
                "keybinds": [{"id": "FULL_RESET", "binding": "F9", "delay": 1.25}],
                "vmcConfig": {"enabled": true, "vrmJson": null},
                "unknownSection": {"override": 99}
            }"#,
        )
        .unwrap();

        base_settings.merge_from(&imported_settings);
        assert!(base_settings.checklist_step_muted("STEP_EXISTING"));
        assert!(base_settings.checklist_step_muted("STEP_NEW"));
        assert!(base_settings.vrc_warning_muted("WARN_EXISTING"));
        assert!(base_settings.vrc_warning_muted("WARN_NEW"));
        assert_eq!(base_settings.vmc_vrm_json(), Some("{\"existing\":true}"));
        assert!(base_settings.vmc_enabled());
        let routes = base_settings.manual_routes();
        assert_eq!(
            routes.get(&Bone::LeftHand).copied(),
            Some(slimevr_domain::ROUTE_DRIVER | slimevr_domain::ROUTE_VRCHAT)
        );
        assert_eq!(
            routes.get(&Bone::RightHand).copied(),
            Some(slimevr_domain::ROUTE_DRIVER)
        );
        let keybinds = base_settings.keybinds();
        let yaw = keybinds.iter().find(|k| k.id == "YAW_RESET").unwrap();
        assert_eq!(yaw.binding, "CTRL+F8");
        let full = keybinds.iter().find(|k| k.id == "FULL_RESET").unwrap();
        assert_eq!(full.binding, "F9");
        assert!((full.delay_secs - 1.25).abs() < 1e-6);
        let encoded = base_settings.to_json();
        assert!(encoded.contains("\"keep\":42"));
        assert!(encoded.contains("\"override\":99"));

        let mut base_user = UserProfile::default();
        base_user.proportions.insert("CUSTOM_PROP".to_owned(), 0.77);
        base_user.stay_aligned_poses.insert(
            "SITTING".to_owned(),
            StayAlignedPoseConfig {
                recorded: true,
                enabled: true,
                upper_leg_angle_in_deg: 90.0,
                lower_leg_angle_in_deg: 0.0,
                foot_angle_in_deg: 0.0,
            },
        );
        let mut imp_user = UserProfile {
            user_height: 1.85,
            proportions: BTreeMap::from([("HIP".to_owned(), 0.14)]),
            ..Default::default()
        };
        imp_user.stay_aligned_poses.insert(
            "STANDING".to_owned(),
            StayAlignedPoseConfig {
                recorded: true,
                enabled: true,
                upper_leg_angle_in_deg: 3.0,
                lower_leg_angle_in_deg: -1.0,
                foot_angle_in_deg: 7.0,
            },
        );
        base_user.merge_from(&imp_user);
        assert!((base_user.user_height - 1.85).abs() < 1e-6);
        assert_eq!(base_user.proportions.get("CUSTOM_PROP"), Some(&0.77));
        assert_eq!(base_user.proportions.get("HIP"), Some(&0.14));
        assert!(base_user.stay_aligned_poses["SITTING"].recorded);
        assert!(base_user.stay_aligned_poses["STANDING"].recorded);

        let mut base_devices = DevicesConfig::default();
        base_devices.allow_udp_device("AA:BB:CC:DD:EE:01");
        base_devices.trackers.insert(
            "hid:112233445566".to_owned(),
            TrackerConfig {
                body_part: Some(Bone::Hip),
                custom_name: Some("My Hip".to_owned()),
                mounting_orientation: [0.0, 0.707, 0.0, 0.707],
                mounting_reset_orientation: Some([0.0, 0.0, 0.0, 1.0]),
                mag_enabled: Some(true),
                bone_offsets: BTreeMap::from([(Bone::Hip, [0.01, 0.02, 0.03])]),
            },
        );
        base_devices.dongles.insert(
            "dongle-1".to_owned(),
            DongleConfig {
                custom_name: Some("Existing Dongle".to_owned()),
            },
        );

        let mut imp_devices = DevicesConfig::default();
        imp_devices.allow_udp_device("AA:BB:CC:DD:EE:02");
        imp_devices.trackers.insert(
            "hid:112233445566".to_owned(),
            TrackerConfig {
                body_part: Some(Bone::UpperChest),
                custom_name: None,
                mounting_orientation: [0.0, 0.0, 0.0, 1.0],
                mounting_reset_orientation: None,
                mag_enabled: None,
                bone_offsets: BTreeMap::new(),
            },
        );
        imp_devices
            .dongles
            .insert("dongle-1".to_owned(), DongleConfig { custom_name: None });
        base_devices.merge_from(&imp_devices);
        assert_eq!(base_devices.allowed_udp_devices.len(), 2);
        let merged_t = base_devices.tracker_by_key("hid:112233445566").unwrap();
        assert_eq!(merged_t.body_part, Some(Bone::UpperChest));
        assert_eq!(merged_t.custom_name.as_deref(), Some("My Hip"));
        assert_eq!(
            merged_t.mounting_reset_orientation,
            Some([0.0, 0.0, 0.0, 1.0])
        );
        assert_eq!(
            merged_t.bone_offsets.get(&Bone::Hip),
            Some(&[0.01, 0.02, 0.03])
        );
        assert_eq!(
            base_devices.dongles["dongle-1"].custom_name.as_deref(),
            Some("Existing Dongle")
        );
    }

    #[test]
    fn active_rename_rolls_back_new_profile_on_selector_failure_and_commits_past_cleanup_error() {
        let dir = TempDir::new("rename-commit");
        let store = ConfigStore::new(&dir.0);
        let initial = store.load().unwrap();

        // Fail save_selector by blocking global.json.bak with a directory.
        fs::create_dir(dir.0.join("global.json.bak")).unwrap();
        assert!(
            store
                .rename_settings_profile(
                    "default",
                    "rolled-back",
                    Some(initial.global()),
                    Some(initial.settings())
                )
                .is_err()
        );
        assert!(!dir.0.join("settings/rolled-back.json").exists());
        assert!(dir.0.join("settings/default.json").exists());
        fs::remove_dir(dir.0.join("global.json.bak")).unwrap();

        // Block old backup removal with a directory; once save_selector succeeds, rename commits.
        fs::create_dir(dir.0.join("settings/default.json.bak")).unwrap();
        store
            .rename_settings_profile(
                "default",
                "committed",
                Some(initial.global()),
                Some(initial.settings()),
            )
            .unwrap();
        assert!(dir.0.join("settings/committed.json").exists());
        assert_eq!(
            store.load().unwrap().global().selected_settings_profile,
            "committed"
        );
        fs::remove_dir(dir.0.join("settings/default.json.bak")).unwrap();
    }

    #[test]
    fn load_profiles_recovers_inactive_backups_orphaned_backups_and_skips_corrupt() {
        let dir = TempDir::new("load-profiles");
        let store = ConfigStore::new(&dir.0);
        let mut settings_a = SettingsProfile::default();
        settings_a.set_stay_aligned_enabled(true);
        store
            .save_settings_profile("damaged-primary", &settings_a)
            .unwrap();
        let valid_json = fs::read_to_string(dir.0.join("settings/damaged-primary.json")).unwrap();
        fs::write(dir.0.join("settings/damaged-primary.json"), "{broken").unwrap();
        fs::write(dir.0.join("settings/damaged-primary.json.bak"), &valid_json).unwrap();

        let mut user_orphan = UserProfile::default();
        user_orphan.set_user_height(1.82).unwrap();
        store.save_user_profile("orphan", &user_orphan).unwrap();
        let orphan_json = fs::read_to_string(dir.0.join("user/orphan.json")).unwrap();
        fs::remove_file(dir.0.join("user/orphan.json")).unwrap();
        fs::write(dir.0.join("user/orphan.json.bak"), &orphan_json).unwrap();

        fs::write(dir.0.join("settings/corrupt.json"), "{nope").unwrap();
        fs::write(dir.0.join("user/corrupt.json"), "{nope").unwrap();

        let loaded_settings = store.load_settings_profiles().unwrap();
        assert_eq!(
            loaded_settings.keys().collect::<Vec<_>>(),
            ["damaged-primary"]
        );
        assert!(loaded_settings["damaged-primary"].stay_aligned_enabled());
        assert!(dir.0.join("settings/damaged-primary.json").exists());

        let loaded_users = store.load_user_profiles().unwrap();
        assert_eq!(loaded_users.keys().collect::<Vec<_>>(), ["orphan"]);
        assert!((loaded_users["orphan"].user_height - 1.82).abs() < 1e-6);
        assert!(dir.0.join("user/orphan.json").exists());
    }

    #[test]
    fn devices_config_canonicalizes_and_prefers_explicit_canonical_in_both_orders() {
        // Case 1: non-canonical ("hid:AA:BB:CC:DD:EE:01") sorts before canonical ("hid:AABBCCDDEE01")
        // because ':' (0x3A) < 'B' (0x42).
        let a_first = DevicesConfig::from_json(
            r#"{
                "version": 2,
                "trackers": {
                    "hid:AA:BB:CC:DD:EE:01": {"customName": "alias"},
                    "hid:AABBCCDDEE01": {"customName": "explicit"}
                }
            }"#,
        )
        .unwrap();
        assert_eq!(a_first.trackers.len(), 1);
        assert_eq!(
            a_first.trackers["hid:AABBCCDDEE01"].custom_name.as_deref(),
            Some("explicit")
        );

        // Case 2: canonical ("hid:AABBCCDDEE01") sorts before non-canonical ("hid:aa:bb:cc:dd:ee:01")
        // because 'A' (0x41) < 'a' (0x61).
        let canonical_first = DevicesConfig::from_json(
            r#"{
                "version": 2,
                "trackers": {
                    "hid:AABBCCDDEE01": {"customName": "explicit"},
                    "hid:aa:bb:cc:dd:ee:01": {"customName": "alias"}
                }
            }"#,
        )
        .unwrap();
        assert_eq!(canonical_first.trackers.len(), 1);
        assert_eq!(
            canonical_first.trackers["hid:AABBCCDDEE01"]
                .custom_name
                .as_deref(),
            Some("explicit")
        );

        // Case 3: non-canonical only is canonicalized; unparseable keys stay verbatim.
        let non_canonical_only = DevicesConfig::from_json(
            r#"{
                "version": 2,
                "trackers": {
                    "hid:aa:bb:cc:dd:ee:02": {"customName": "colon-lower"},
                    "vmc:tracker:abc": {"customName": "ephemeral-like"}
                }
            }"#,
        )
        .unwrap();
        assert_eq!(
            non_canonical_only.trackers["hid:AABBCCDDEE02"]
                .custom_name
                .as_deref(),
            Some("colon-lower")
        );
        assert_eq!(
            non_canonical_only.trackers["vmc:tracker:abc"]
                .custom_name
                .as_deref(),
            Some("ephemeral-like")
        );
    }

    #[test]
    fn settings_profile_exposes_yaw_smooth_time_and_tracker_port() {
        let defaults = SettingsProfile::default();
        assert_eq!(defaults.yaw_reset_smooth_time(), 0.0);
        assert_eq!(defaults.tracker_port(), 6969);
        assert!(defaults.auto_lying_yaw_reset());

        let clamped = SettingsProfile::from_json(
            r#"{
                "version": 2,
                "resetsConfig": {"yawResetSmoothTime": 2.5},
                "trackersConfig": {"trackerPort": 0}
            }"#,
        )
        .unwrap();
        assert_eq!(clamped.yaw_reset_smooth_time(), 1.0);
        assert_eq!(clamped.tracker_port(), 6969);
        assert!(clamped.auto_lying_yaw_reset());

        let valid = SettingsProfile::from_json(
            r#"{
                "version": 2,
                "resetsConfig": {"yawResetSmoothTime": 0.35, "autoLyingYawReset": false},
                "trackersConfig": {"trackerPort": 7777}
            }"#,
        )
        .unwrap();
        assert!((valid.yaw_reset_smooth_time() - 0.35).abs() < 1e-6);
        assert_eq!(valid.tracker_port(), 7777);
        assert!(!valid.auto_lying_yaw_reset());
    }
}
