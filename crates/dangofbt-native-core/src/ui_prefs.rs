//! Normalized UI preferences, overlay preferences, and shared calibration formatting helpers.

use dangofbt_domain::Bone;
use dangofbt_engine::AutoBoneRecordingProgressSnapshot;
use dangofbt_host_core::brand::APP_VERSION;
use dangofbt_solver::{AutoBoneFailure, AutoBoneRecordingSubPhase};
use dangofbt_state::ConfigStore;
use serde_json::{Map, Value as JsonValue, json};

use crate::i18n::{I18N_STORE, default_locale, supported_locale};

// Completing or bypassing setup changes where the GUI opens, not tracking configuration.
pub const SETUP_WIZARD_HANDLED: &str = "setupWizardHandled";
pub const UPDATE_CHANNEL: &str = "updateChannel";
pub const INSTALLED_UPDATE_CHANNEL: &str = "installedUpdateChannel";
pub const PENDING_APP_UPDATE: &str = "pendingAppUpdate";
pub const AUTO_CHECK_UPDATES: &str = "autoCheckUpdates";
pub const LAST_UPDATE_CHECK_AT: &str = "lastUpdateCheckAt";

/// Persisted marker recording an in-app update handoff so the next launch preserves the
/// subscribed channel across cascaded releases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingAppUpdate {
    pub version: String,
    pub channel: String,
}

fn parse_update_channel(value: Option<&JsonValue>) -> Option<&'static str> {
    match value.and_then(JsonValue::as_str).map(str::trim) {
        Some("stable") => Some("stable"),
        Some("beta") => Some("beta"),
        Some("nightly") => Some("nightly"),
        _ => None,
    }
}

/// Parses a serialized `pendingAppUpdate` preference marker at the JSON boundary.
#[must_use]
pub fn parse_pending_app_update(value: Option<&JsonValue>) -> Option<PendingAppUpdate> {
    let obj = value?.as_object()?;
    let version = obj.get("version")?.as_str()?.trim();
    if version.is_empty() {
        return None;
    }
    let channel = parse_update_channel(obj.get("channel"))?;
    Some(PendingAppUpdate {
        version: version.to_owned(),
        channel: channel.to_owned(),
    })
}

/// UI preference keys that are always normalized and populated with defaults on load.
pub const DEFAULT_PREFERENCE_KEYS: [&str; 13] = [
    "themeId",
    "locale",
    "fastMode",
    "steamVrOverlay",
    "steamVrTrackerAlerts",
    "steamVrHidTrackerAlerts",
    "steamVrLowBatteryAlerts",
    "steamVrCalibrationGuide",
    SETUP_WIZARD_HANDLED,
    UPDATE_CHANNEL,
    INSTALLED_UPDATE_CHANNEL,
    AUTO_CHECK_UPDATES,
    LAST_UPDATE_CHECK_AT,
];

/// Infers the default update channel (`"nightly"`, `"beta"`, or `"stable"`) from a version string.
#[must_use]
pub fn default_update_channel_for_version(version: &str) -> &'static str {
    if version.contains("-nightly.") {
        "nightly"
    } else if version.contains("-beta.") {
        "beta"
    } else {
        "stable"
    }
}

/// Returns the default update channel for the currently compiled application version.
#[must_use]
pub fn default_update_channel() -> &'static str {
    default_update_channel_for_version(APP_VERSION)
}

/// Normalizes one UI preference value according to its schema key.
#[must_use]
pub fn normalized_preference(key: &str, value: JsonValue) -> JsonValue {
    match key {
        "themeId" => match value.as_str().map(str::trim) {
            Some(
                id @ ("dango-dark" | "chocolat-dark" | "sakura-dark" | "matcha-dark" | "oled"
                | "hanami" | "sakura-light" | "matcha-light" | "chocolat-light" | "daikazoku"),
            ) => JsonValue::String(id.to_owned()),
            Some("light" | "trans") => json!("hanami"),
            _ => json!("dango-dark"),
        },
        "locale" => {
            let requested = value.as_str();
            match requested.and_then(|locale| supported_locale(locale, &I18N_STORE.0)) {
                Some(locale) if Some(locale) == requested => value,
                Some(locale) => JsonValue::String(locale.to_owned()),
                None => JsonValue::String(default_locale()),
            }
        }
        "fastMode"
        | "steamVrCalibrationGuide"
        | "steamVrTrackerAlerts"
        | "steamVrLowBatteryAlerts"
        | AUTO_CHECK_UPDATES => JsonValue::Bool(value.as_bool().unwrap_or(true)),
        "steamVrOverlay" | "steamVrHidTrackerAlerts" | SETUP_WIZARD_HANDLED => {
            JsonValue::Bool(value.as_bool().unwrap_or(false))
        }
        UPDATE_CHANNEL | INSTALLED_UPDATE_CHANNEL => JsonValue::String(
            parse_update_channel(Some(&value))
                .unwrap_or_else(default_update_channel)
                .to_owned(),
        ),
        PENDING_APP_UPDATE => match parse_pending_app_update(Some(&value)) {
            Some(pending) => json!({
                "version": pending.version,
                "channel": pending.channel,
            }),
            None => JsonValue::Null,
        },
        LAST_UPDATE_CHECK_AT => {
            // Accept both JSON integers and whole-number floats serialized from JS `Date.now()`.
            const TWO_POW_64: f64 = 18_446_744_073_709_551_616.0;
            let epoch_ms = value
                .as_u64()
                .or_else(|| {
                    value.as_f64().and_then(|n| {
                        (n.is_finite() && n >= 0.0 && n.fract() == 0.0 && n < TWO_POW_64)
                            .then_some(n as u64)
                    })
                })
                .unwrap_or(0);
            JsonValue::from(epoch_ms)
        }
        _ => value,
    }
}

/// Loads persisted UI preferences from `config`, applies defaults and channel migrations for
/// `app_version`, and reports whether the resulting preferences should be persisted back to disk.
#[must_use]
pub fn load_preferences_for_version(
    config: &ConfigStore,
    app_version: &str,
) -> (Map<String, JsonValue>, bool) {
    let parsed = config
        .load_ui_preferences()
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Map<String, JsonValue>>(&raw).ok());
    let had_valid_file = parsed.is_some();
    let mut preferences = parsed.unwrap_or_default();
    let binary_channel = default_update_channel_for_version(app_version);
    let had_pending_entry = preferences.contains_key(PENDING_APP_UPDATE);
    let pending_update = parse_pending_app_update(preferences.remove(PENDING_APP_UPDATE).as_ref());
    let matched_pending = pending_update.filter(|pending| pending.version == app_version);
    let previous_installed = parse_update_channel(preferences.get(INSTALLED_UPDATE_CHANNEL));
    let previous_channel = parse_update_channel(preferences.get(UPDATE_CHANNEL));

    for key in DEFAULT_PREFERENCE_KEYS {
        let value = preferences.remove(key).unwrap_or_default();
        let normalized = if matches!(key, UPDATE_CHANNEL | INSTALLED_UPDATE_CHANNEL) {
            JsonValue::String(
                parse_update_channel(Some(&value))
                    .unwrap_or(binary_channel)
                    .to_owned(),
            )
        } else {
            normalized_preference(key, value)
        };
        preferences.insert(key.to_owned(), normalized);
    }

    let mut should_persist = false;
    if let Some(pending) = matched_pending {
        preferences.insert(
            UPDATE_CHANNEL.to_owned(),
            JsonValue::String(pending.channel),
        );
        preferences.insert(
            INSTALLED_UPDATE_CHANNEL.to_owned(),
            JsonValue::String(binary_channel.to_owned()),
        );
        preferences.insert(LAST_UPDATE_CHECK_AT.to_owned(), JsonValue::from(0u64));
        should_persist = true;
    } else {
        let channel_switched = match previous_installed {
            Some(installed) => installed != binary_channel,
            None => previous_channel.is_some_and(|saved| saved != binary_channel),
        };
        if channel_switched {
            preferences.insert(
                UPDATE_CHANNEL.to_owned(),
                JsonValue::String(binary_channel.to_owned()),
            );
            preferences.insert(LAST_UPDATE_CHECK_AT.to_owned(), JsonValue::from(0u64));
            should_persist = true;
        }
        preferences.insert(
            INSTALLED_UPDATE_CHANNEL.to_owned(),
            JsonValue::String(binary_channel.to_owned()),
        );
        if had_valid_file && (previous_installed != Some(binary_channel) || had_pending_entry) {
            should_persist = true;
        }
    }

    if let Some(sounds) = preferences
        .get_mut("customSounds")
        .and_then(JsonValue::as_object_mut)
        && !sounds.contains_key("chime")
        && let Some(legacy) = sounds.get("mew").cloned()
    {
        sounds.insert("chime".to_owned(), legacy);
    }
    (preferences, should_persist)
}

/// Loads persisted UI preferences from `config` for the currently compiled application version,
/// reporting whether channel synchronization updated persisted fields.
#[must_use]
pub fn load_preferences_and_sync(config: &ConfigStore) -> (Map<String, JsonValue>, bool) {
    load_preferences_for_version(config, APP_VERSION)
}

/// Loads persisted UI preferences from `config` and applies defaults and migrations.
#[must_use]
pub fn load_preferences(config: &ConfigStore) -> Map<String, JsonValue> {
    load_preferences_and_sync(config).0
}

/// Normalized SteamVR overlay feature toggles and display locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayPreferences {
    pub dashboard: bool,
    pub tracker_alerts: bool,
    pub hid_tracker_alerts: bool,
    pub low_battery_alerts: bool,
    pub guide: bool,
    pub locale: String,
}

impl OverlayPreferences {
    /// Loads normalized overlay preferences from `config`.
    #[must_use]
    pub fn load(config: &ConfigStore) -> Self {
        Self::from_preferences(&load_preferences(config))
    }

    /// Extracts overlay preferences from a map previously normalized by [`load_preferences`].
    ///
    /// # Panics
    /// Panics if the overlay toggles or locale are missing or have not been normalized.
    #[must_use]
    pub fn from_preferences(values: &Map<String, JsonValue>) -> Self {
        Self {
            dashboard: values["steamVrOverlay"]
                .as_bool()
                .expect("normalized overlay"),
            tracker_alerts: values["steamVrTrackerAlerts"]
                .as_bool()
                .expect("normalized tracker alerts"),
            hid_tracker_alerts: values["steamVrHidTrackerAlerts"]
                .as_bool()
                .expect("normalized HID tracker alerts"),
            low_battery_alerts: values["steamVrLowBatteryAlerts"]
                .as_bool()
                .expect("normalized low battery alerts"),
            guide: values["steamVrCalibrationGuide"]
                .as_bool()
                .expect("normalized guide"),
            locale: values["locale"]
                .as_str()
                .expect("normalized locale")
                .to_owned(),
        }
    }
}

/// Canonical top-to-bottom display order covering every [`Bone`] exactly once.
pub const BONE_DISPLAY_ORDER: [Bone; dangofbt_domain::BONE_COUNT] = [
    Bone::Head,
    Bone::Neck,
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
    Bone::LeftUpperLeg,
    Bone::RightUpperLeg,
    Bone::LeftLowerLeg,
    Bone::RightLowerLeg,
    Bone::LeftFoot,
    Bone::RightFoot,
    Bone::LeftBigToe,
    Bone::LeftIndexToe,
    Bone::LeftMiddleToe,
    Bone::LeftRingToe,
    Bone::LeftLittleToe,
    Bone::RightBigToe,
    Bone::RightIndexToe,
    Bone::RightMiddleToe,
    Bone::RightRingToe,
    Bone::RightLittleToe,
    Bone::LeftShoulder,
    Bone::RightShoulder,
    Bone::LeftUpperArm,
    Bone::RightUpperArm,
    Bone::LeftLowerArm,
    Bone::RightLowerArm,
    Bone::LeftHand,
    Bone::RightHand,
    Bone::LeftThumbMetacarpal,
    Bone::LeftThumbProximal,
    Bone::LeftThumbDistal,
    Bone::LeftIndexProximal,
    Bone::LeftIndexIntermediate,
    Bone::LeftIndexDistal,
    Bone::LeftMiddleProximal,
    Bone::LeftMiddleIntermediate,
    Bone::LeftMiddleDistal,
    Bone::LeftRingProximal,
    Bone::LeftRingIntermediate,
    Bone::LeftRingDistal,
    Bone::LeftLittleProximal,
    Bone::LeftLittleIntermediate,
    Bone::LeftLittleDistal,
    Bone::RightThumbMetacarpal,
    Bone::RightThumbProximal,
    Bone::RightThumbDistal,
    Bone::RightIndexProximal,
    Bone::RightIndexIntermediate,
    Bone::RightIndexDistal,
    Bone::RightMiddleProximal,
    Bone::RightMiddleIntermediate,
    Bone::RightMiddleDistal,
    Bone::RightRingProximal,
    Bone::RightRingIntermediate,
    Bone::RightRingDistal,
    Bone::RightLittleProximal,
    Bone::RightLittleIntermediate,
    Bone::RightLittleDistal,
];

const _: () = {
    let mut seen = 0u64;
    let mut i = 0;
    while i < BONE_DISPLAY_ORDER.len() {
        let bit = 1u64 << BONE_DISPLAY_ORDER[i].index();
        assert!(seen & bit == 0);
        seen |= bit;
        i += 1;
    }
    assert!(seen == (1u64 << dangofbt_domain::BONE_COUNT) - 1);
};

/// Wire and Fluent key suffix for an [`AutoBoneFailure`] reason.
#[must_use]
pub const fn autobone_failure_str(failure: AutoBoneFailure) -> &'static str {
    match failure {
        AutoBoneFailure::WorkerUnavailable => "WorkerUnavailable",
        AutoBoneFailure::MissingTrackers => "MissingTrackers",
        AutoBoneFailure::InterruptedByReset => "InterruptedByReset",
        AutoBoneFailure::InterruptedByPause => "InterruptedByPause",
        AutoBoneFailure::InterruptedByConfigChange => "InterruptedByConfigChange",
        AutoBoneFailure::SourceChanged => "SourceChanged",
        AutoBoneFailure::HmdTrackingUnstable => "HmdTrackingUnstable",
        AutoBoneFailure::InsufficientData => "InsufficientData",
        AutoBoneFailure::InsufficientMovement => "InsufficientMovement",
        AutoBoneFailure::HighResidual => "HighResidual",
        AutoBoneFailure::FkRegression => "FkRegression",
        AutoBoneFailure::InfeasibleBounds => "InfeasibleBounds",
        AutoBoneFailure::NumericalFailure => "NumericalFailure",
        AutoBoneFailure::Cancelled => "Cancelled",
        AutoBoneFailure::WorkerFailed => "WorkerFailed",
    }
}

/// Computes the active AutoBone recording cue name and remaining whole seconds for `rec`.
#[must_use]
pub fn recording_cue(rec: &AutoBoneRecordingProgressSnapshot) -> (&'static str, u32) {
    use AutoBoneRecordingSubPhase::{EndNeutral, Moving, StartNeutral};
    let elapsed = rec.elapsed_secs;
    let (cue, until) = match rec.sub_phase {
        StartNeutral => ("startNeutral", 4.0),
        EndNeutral => ("endNeutral", rec.total_secs),
        Moving if elapsed < 12.0 => ("knees", 12.0),
        Moving if elapsed < 18.0 => ("left", 18.0),
        Moving if elapsed < 24.0 => ("right", 24.0),
        Moving if elapsed < 32.0 => {
            let needs_depth = rec.hmd_excursion_m < 0.16
                || rec.knee_excursion_deg < 22.0
                || rec.torso_pitch_excursion_deg < 20.0;
            (if needs_depth { "lower" } else { "repeat" }, 32.0)
        }
        Moving => ("return", rec.total_secs - 4.0),
    };
    (cue, (until - elapsed).ceil().max(1.0) as u32)
}
