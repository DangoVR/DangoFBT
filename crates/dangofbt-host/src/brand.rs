//! Centralized branding metadata derived from `nsh.json` at compile time.
//!
//! Protocol-level compatibility identifiers (such as `SlimeVRRpc`, upstream `"slimevr"`
//! OpenVR driver ID, UDP magic, and official hardware board names) remain fixed elsewhere.

/// Organization / publisher name.
pub const ORG_NAME: &str = "DangoVR";

/// Human-readable application display name from `nsh.json`.
pub const APP_NAME: &str = env!("DANGOFBT_APP_NAME");

/// Reverse-domain application identifier from `nsh.json`.
pub const APP_ID: &str = env!("DANGOFBT_APP_ID");

/// Application version string from `nsh.json`.
pub const APP_VERSION: &str = env!("DANGOFBT_APP_VERSION");

/// SteamVR driver identifier bundled with this application.
pub const BUNDLED_DRIVER_ID: &str = crate::steamvr_status::BUNDLED_DRIVER_ID;

/// Companion SteamVR input bindings provider name.
pub const BINDINGS_PROVIDER_NAME: &str = "dangofbt-bindings-provider";

/// Log filename written by the companion bindings provider.
pub const BINDINGS_PROVIDER_LOG_FILE: &str = "dangofbt-bindings-provider.log";
