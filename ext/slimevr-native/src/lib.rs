//! Rust implementation of the Native Shell boundary, independent of the NSH runtime.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport presenters read
//! and stage pose frames in Rust; joint transforms never cross QuickJS.

pub mod engine_bridge;
pub mod i18n;
pub mod viewport_presenter;

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "slimevr-native";
/// Platform component name for the native 3D viewport.
pub const VIEWPORT_COMPONENT: &str = "slimevr.viewport3d";
