//! Native Shell bindings for the engine and 3D scenes.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport presenters read
//! and stage pose frames in Rust; joint transforms never cross QuickJS.

#[cfg(target_os = "android")]
pub mod android_platform;
pub mod engine_bridge;
#[cfg(target_os = "linux")]
mod flatpak_driver;
mod gpu_viewport;
pub mod i18n;
pub mod nsh_exports;
#[cfg(windows)]
mod overlay;
pub mod runtime_singleton;
pub mod steamvr_autolaunch;
pub mod viewport_presenter;
mod viewport_scene;

use nsh_gpu::GpuRegistry;

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "slimevr-native";
/// Platform component name for the native 3D viewport.
pub const VIEWPORT_COMPONENT: &str = "slimevr.viewport3d";

/// Registers `slimevr-native` modules and classes for NSH Mixed Mode (`import ... from "slimevr-native"`).
#[nsh_core::element::native_module("slimevr-native")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry
        .module::<nsh_exports::NativeI18n>()
        .class::<nsh_exports::SlimeEngineSession>()
        .register::<gpu_viewport::SoftwareViewport>()
        .gpu_renderer(VIEWPORT_COMPONENT, gpu_viewport::Viewport::default);
}
