//! Rust implementation of the Native Shell boundary, independent of the NSH runtime.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport presenters read
//! and stage pose frames in Rust; joint transforms never cross QuickJS.

pub mod engine_bridge;
pub mod i18n;
pub mod nsh_exports;
pub mod viewport_presenter;

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "slimevr-native";
/// Platform component name for the native 3D viewport.
pub const VIEWPORT_COMPONENT: &str = "slimevr.viewport3d";

/// Registers `slimevr-native` modules and classes for NSH Mixed Mode (`import ... from "slimevr-native"`).
#[nsh_core::element::native_module("slimevr-native")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry
        .module::<nsh_exports::NativeI18n>()
        .class::<nsh_exports::SlimeEngineSession>();
}
