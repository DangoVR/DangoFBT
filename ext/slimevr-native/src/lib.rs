//! Rust implementation of the Native Shell boundary, independent of the NSH runtime.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport presenters read
//! and stage pose frames in Rust; joint transforms never cross QuickJS.

#[cfg(target_os = "android")]
pub mod android_platform;
#[cfg(target_os = "android")]
pub mod android_viewport;
pub mod engine_bridge;
#[cfg(target_os = "linux")]
mod flatpak_driver;
pub mod i18n;
#[cfg(target_os = "linux")]
pub mod linux_viewport;
#[cfg(target_os = "macos")]
pub mod macos_viewport;
pub mod nsh_exports;
pub mod runtime_singleton;
pub mod steamvr_autolaunch;
pub mod viewport_presenter;
#[cfg(target_os = "windows")]
pub mod windows_viewport;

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

/// Registers the Linux GTK4 `"slimevr.viewport3d"` native component.
#[cfg(target_os = "linux")]
#[nsh_core::element::native_components(linux)]
fn linux_components(components: &nsh_platform_linux::Components) {
    linux_viewport::register(components);
}

/// Registers the Windows Direct2D `"slimevr.viewport3d"` native component.
#[cfg(target_os = "windows")]
#[nsh_core::element::native_components(windows)]
fn windows_components(components: &nsh_platform_windows::Components) {
    windows_viewport::register(components);
}

/// Registers the macOS AppKit `"slimevr.viewport3d"` native component.
#[cfg(target_os = "macos")]
#[nsh_core::element::native_components(macos)]
fn macos_components(components: &nsh_platform_macos::Components) {
    macos_viewport::register(components);
}

/// Registers the Android `"slimevr.viewport3d"` native component.
#[cfg(target_os = "android")]
#[nsh_core::element::native_components(android)]
fn android_components(components: &nsh_platform_android::Components) {
    android_viewport::register(components);
}
