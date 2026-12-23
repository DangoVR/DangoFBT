//! Native Shell SteamVR desktop overlay, calibration guidance, and OpenVR driver integration.
//!
//! Compiles on all targets: Windows and Linux register the live overlay supervisor and SteamVR
//! driver/auto-launch hooks into `dangofbt-native-core`, while other targets compile a minimal
//! availability stub with no SteamVR or overlay dependencies.

#[cfg(target_os = "linux")]
mod flatpak_driver;
#[cfg(any(windows, target_os = "linux"))]
mod guidance;
#[cfg(any(windows, target_os = "linux"))]
mod hooks_impl;
#[cfg(any(windows, target_os = "linux"))]
mod overlay;
#[cfg(any(windows, target_os = "linux"))]
mod steamvr_autolaunch;

use nsh_core::element::{Registry, module, native_module};

/// Native Shell import specifier for the SteamVR desktop overlay and driver module.
pub const MODULE_SPECIFIER: &str = "dangofbt-steamvr-nshm";

/// Native SteamVR availability module exported to TSX.
#[derive(Debug)]
#[module]
pub struct SteamVrNative;

#[module]
impl SteamVrNative {
    /// Returns whether SteamVR desktop overlay and driver integration is built into this host.
    pub fn is_available() -> bool {
        cfg!(any(windows, target_os = "linux"))
    }
}

/// Runs the SteamVR overlay helper mode when `--overlay` was passed on the command line.
///
/// Must run before desktop single-instance forwarding so `--overlay` child processes execute
/// the overlay renderer instead of activating the main desktop window. No-op on platforms
/// without SteamVR support.
pub fn run_overlay_if_requested() {
    #[cfg(any(windows, target_os = "linux"))]
    overlay::run_if_requested();
}

/// Registers SteamVR overlay supervisor and driver/auto-launch hooks into `dangofbt-native-core`.
///
/// Calling this more than once is a safe no-op. No-op on platforms without SteamVR support.
pub fn register_platform_hooks() {
    #[cfg(any(windows, target_os = "linux"))]
    hooks_impl::register();
}

/// Registers the `dangofbt-steamvr-nshm` module and desktop SteamVR platform hooks.
#[native_module("dangofbt-steamvr-nshm")]
fn native(registry: &mut Registry) {
    run_overlay_if_requested();
    register_platform_hooks();
    registry.module::<SteamVrNative>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steamvr_native_reports_target_availability() {
        assert_eq!(MODULE_SPECIFIER, "dangofbt-steamvr-nshm");
        assert_eq!(
            SteamVrNative::is_available(),
            cfg!(any(windows, target_os = "linux"))
        );
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn register_platform_hooks_installs_overlay_and_steamvr_hooks() {
        register_platform_hooks();
        register_platform_hooks();
        assert!(dangofbt_native_core::hooks::overlay_hooks().is_some());
        assert!(dangofbt_native_core::hooks::steamvr_hooks().is_some());
        assert!(dangofbt_native_core::hooks::is_steamvr_autolaunch_supported());
    }
}
