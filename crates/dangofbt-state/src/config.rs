mod actions;
mod devices;
mod error;
mod global;
mod glove;
mod io;
mod json;
mod profile_controls;
mod recording;
mod settings;
mod store;
mod ui_fields;
mod user;

#[cfg(test)]
mod profile_ops_tests;
#[cfg(test)]
mod tests;

pub use actions::{MountingMethod, TrackerActionConfig, TrackerActionEntry, TrackerActionMethod};
pub use devices::{DevicesConfig, DongleConfig, JointAxesConfig, TrackerConfig};
pub use error::ConfigError;
pub use global::{ErrorReportingConfig, GlobalConfig};
pub use glove::GloveConfig;
pub use io::atomic_replace;
pub use profile_controls::{AutoBoneProportionPatch, KeybindConfig};
pub use recording::redact_recording_setting;
pub use settings::{
    FALLBACK_DEADZONE_MAX_M, FALLBACK_DEADZONE_MIN_M, FALLBACK_INTERP_MIN_GAP_M,
    FALLBACK_INTERP_RANGE_MAX_M, FALLBACK_INTERP_RANGE_MIN_M, SettingsProfile,
    validate_driver_fallback_range,
};
pub use store::ConfigStore;
pub use ui_fields::{OscBridgeMode, OscBridgeSettings, UiSettingValue};
pub use user::{MacroProportions, UserProfile};

pub(crate) use json::{bone_name, float, parse_bone};
pub(crate) use user::{
    LEGACY_USER_HEIGHT, MIN_USER_HEIGHT, migrate_legacy_foot_distance, parse_eye_source,
    parse_standing_height, proportion_fields, write_heights,
};
