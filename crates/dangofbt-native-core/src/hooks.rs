//! Process-wide platform hook registries decoupling `dangofbt-native` from SteamVR,
//! overlay, and mobile runtime implementations.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use dangofbt_host::{EngineHandle, RunningServer};

use crate::ui_prefs::OverlayPreferences;

/// Active SteamVR overlay controller owned by the runtime singleton while the host runs.
pub trait OverlayController: Send + Sync {
    /// Pushes updated dashboard, calibration guide, and locale preferences to the supervisor.
    fn update_preferences(&self, prefs: OverlayPreferences);

    /// Controls a SteamVR skeleton check and returns the current height-comparison snapshot.
    fn body_check(
        &self,
        engine: &EngineHandle,
        action: &str,
        options: serde_json::Value,
    ) -> serde_json::Value;

    /// Controls synchronized SteamVR guidance panel + 3D room markers for quick leg / arm measurement.
    fn measurement_assistant(
        &self,
        engine: &EngineHandle,
        action: &str,
        options: serde_json::Value,
    ) -> serde_json::Value {
        let _ = (engine, action, options);
        serde_json::json!({"state": "unavailable"})
    }
}

/// Overlay supervisor factory registered once by `ext/dangofbt-steamvr-nshm` on Windows/Linux.
pub trait OverlayRuntimeHooks: Send + Sync {
    /// Starts the SteamVR overlay supervisor for `server`, if the bundled helper assets exist.
    fn start_supervisor(&self, server: &RunningServer) -> Option<Box<dyn OverlayController>>;
}

/// SteamVR driver, Flatpak, and auto-launch hooks registered once by `ext/dangofbt-steamvr-nshm`.
pub trait SteamVrPlatformHooks: Send + Sync {
    /// Returns whether SteamVR startup/exit lifecycle integration is supported on this host.
    fn is_autolaunch_supported(&self) -> bool;

    /// Returns whether a SteamVR server process (`vrserver`) is currently running.
    fn is_steamvr_process_running(&self) -> bool;

    /// Reads whether DangoFBT starts with SteamVR, refreshing the manifest path when enabled.
    ///
    /// # Errors
    /// Returns an error string if the SteamVR auto-launch state cannot be read or refreshed.
    fn read_start_with_steamvr(
        &self,
        config_dir: &Path,
        exe_path: &Path,
    ) -> Result<Option<bool>, String>;

    /// Registers or unregisters DangoFBT as a SteamVR startup overlay application.
    ///
    /// # Errors
    /// Returns an error string if the manifest or SteamVR configuration cannot be updated.
    fn sync_start_with_steamvr(
        &self,
        config_dir: &Path,
        exe_path: &Path,
        enabled: bool,
    ) -> Result<(), String>;

    /// Unblocks and enables the active OpenVR driver via SteamVR's local web helper.
    ///
    /// # Errors
    /// Returns an error string if SteamVR's web helper rejects or cannot handle the request.
    fn enable_steamvr_driver(&self) -> Result<(), String>;

    /// Executes a SteamVR OpenVR driver maintenance action (`startup`, `ignore`, `register`,
    /// `unregister`, `switch_dango`, `switch_rust`, `switch_official`).
    ///
    /// # Errors
    /// Returns an error string if the action name is invalid or fails to apply.
    fn steamvr_driver_action(&self, config_dir: &Path, action: &str) -> Result<String, String>;

    /// Produces the `"steamvr"` JSON object for maintenance status reporting.
    fn steamvr_maintenance_json(&self, engine: Option<&EngineHandle>) -> serde_json::Value;
}

/// Lifecycle guard returned by [`MobilePlatformHooks::on_server_started`].
///
/// [`shutdown`](Self::shutdown) runs during [`crate::runtime_singleton::shutdown_runtime`]
/// before `RunningServer::shutdown()` so mobile USB/HID workers and foreground services stop
/// cleanly before engine teardown.
pub trait MobilePlatformGuard: Send + Sync {
    /// Stops mobile runtime services and joins any attached HID/USB workers.
    fn shutdown(self: Box<Self>);
}

/// Android and iOS runtime hooks registered once by `ext/dangofbt-native`.
pub trait MobilePlatformHooks: Send + Sync {
    /// Overrides the default configuration directory when no explicit `DANGOFBT_CONFIG_DIR` /
    /// `SLIMEVR_CONFIG_DIR` environment variable is set.
    fn config_dir_override(&self) -> Option<PathBuf> {
        None
    }

    /// Returns whether the iOS simulator HID fixture is enabled for this launch.
    fn simulated_hid_enabled(&self) -> bool {
        false
    }

    /// Returns the platform's BCP-47 UI locale tag (e.g., Android `LocaleList`).
    fn system_locale_tag(&self) -> Option<String> {
        None
    }

    /// Starts mobile runtime services (Android foreground service + USB OTG supervisor, or
    /// iOS DriverKit / simulator HID worker) once the tracking server is running.
    fn on_server_started(
        &self,
        server: &RunningServer,
        disable_hid: bool,
    ) -> Option<Box<dyn MobilePlatformGuard>> {
        let _ = (server, disable_hid);
        None
    }

    /// Returns whether Android's local-network permission is currently granted.
    fn local_network_granted(&self) -> bool {
        true
    }

    /// Returns whether the app is currently exempt from Android battery optimizations.
    fn battery_optimization_ignored(&self) -> bool {
        true
    }

    /// Returns whether the Android foreground tracking service is currently running.
    fn foreground_service_running(&self) -> bool {
        true
    }

    /// Requests Android battery optimization exemption on the platform main thread.
    ///
    /// # Errors
    /// Returns an error string when the Android Activity or JNI call fails.
    fn request_battery_optimization_on_main_thread(&self) -> Result<(), String> {
        Ok(())
    }

    /// Updates Android keep-screen-on (`Some(enabled)`) or requests local network permission
    /// (`None`) on the platform main thread.
    ///
    /// # Errors
    /// Returns an error string when the Android Activity or JNI call fails.
    fn forwarding_window_on_main_thread(&self, keep_awake: Option<bool>) -> Result<(), String> {
        let _ = keep_awake;
        Ok(())
    }
}

static OVERLAY_HOOKS: OnceLock<Arc<dyn OverlayRuntimeHooks>> = OnceLock::new();
static STEAMVR_HOOKS: OnceLock<Arc<dyn SteamVrPlatformHooks>> = OnceLock::new();
static MOBILE_HOOKS: OnceLock<Arc<dyn MobilePlatformHooks>> = OnceLock::new();

/// Registers the process-wide SteamVR overlay supervisor hooks.
/// Returns `true` if installed, or `false` if hooks were already registered.
pub fn register_overlay_hooks(hooks: Arc<dyn OverlayRuntimeHooks>) -> bool {
    OVERLAY_HOOKS.set(hooks).is_ok()
}

/// Returns the registered SteamVR overlay hooks, if any.
#[must_use]
pub fn overlay_hooks() -> Option<&'static Arc<dyn OverlayRuntimeHooks>> {
    OVERLAY_HOOKS.get()
}

/// Registers the process-wide SteamVR platform maintenance and auto-launch hooks.
/// Returns `true` if installed, or `false` if hooks were already registered.
pub fn register_steamvr_hooks(hooks: Arc<dyn SteamVrPlatformHooks>) -> bool {
    STEAMVR_HOOKS.set(hooks).is_ok()
}

/// Returns the registered SteamVR platform hooks, if any.
#[must_use]
pub fn steamvr_hooks() -> Option<&'static Arc<dyn SteamVrPlatformHooks>> {
    STEAMVR_HOOKS.get()
}

/// Registers the process-wide mobile platform hooks (Android/iOS).
/// Returns `true` if installed, or `false` if hooks were already registered.
pub fn register_mobile_hooks(hooks: Arc<dyn MobilePlatformHooks>) -> bool {
    MOBILE_HOOKS.set(hooks).is_ok()
}

/// Returns the registered mobile platform hooks, if any.
#[must_use]
pub fn mobile_hooks() -> Option<&'static Arc<dyn MobilePlatformHooks>> {
    MOBILE_HOOKS.get()
}

/// Returns whether SteamVR startup/exit lifecycle integration is supported on this host.
#[must_use]
pub fn is_steamvr_autolaunch_supported() -> bool {
    steamvr_hooks().is_some_and(|hooks| hooks.is_autolaunch_supported())
}

/// Returns whether a SteamVR server process (`vrserver`) is currently running.
#[must_use]
pub fn is_steamvr_process_running() -> bool {
    steamvr_hooks().is_some_and(|hooks| hooks.is_steamvr_process_running())
}

/// Reads effective SteamVR auto-launch state, returning `Ok(None)` when unsupported.
///
/// # Errors
/// Returns an error string if the SteamVR auto-launch configuration cannot be read or migrated.
pub fn read_start_with_steamvr(config_dir: &Path, exe_path: &Path) -> Result<Option<bool>, String> {
    match steamvr_hooks() {
        Some(hooks) => hooks.read_start_with_steamvr(config_dir, exe_path),
        None => Ok(None),
    }
}

/// Registers or unregisters DangoFBT as a SteamVR startup overlay application.
///
/// # Errors
/// Returns an error string when unsupported or when SteamVR configuration cannot be updated.
pub fn sync_start_with_steamvr(
    config_dir: &Path,
    exe_path: &Path,
    enabled: bool,
) -> Result<(), String> {
    match steamvr_hooks() {
        Some(hooks) => hooks.sync_start_with_steamvr(config_dir, exe_path, enabled),
        None => Err("SteamVR auto-launch is not supported on this platform".to_owned()),
    }
}

/// Unblocks and enables the active OpenVR driver via SteamVR's local web helper.
///
/// # Errors
/// Returns an error string when unsupported or when SteamVR rejects the request.
pub fn enable_steamvr_driver() -> Result<(), String> {
    match steamvr_hooks() {
        Some(hooks) => hooks.enable_steamvr_driver(),
        None => Err("SteamVR driver management is not supported on this platform".to_owned()),
    }
}

/// Executes a SteamVR OpenVR driver maintenance action.
///
/// When no SteamVR hooks are registered (macOS/Android/iOS), `"startup"` and `"ignore"`
/// succeed as no-ops while manual driver actions return an unsupported error.
///
/// # Errors
/// Returns an error string if the action is unsupported, invalid, or fails to apply.
pub fn steamvr_driver_action(config_dir: &Path, action: &str) -> Result<String, String> {
    match steamvr_hooks() {
        Some(hooks) => hooks.steamvr_driver_action(config_dir, action),
        None => match action {
            "startup" | "ignore" => Ok(String::new()),
            _ => Err("SteamVR driver management is not supported on this platform".to_owned()),
        },
    }
}

/// Produces the `"steamvr"` JSON object for maintenance status reporting, falling back to an
/// unavailable/disconnected snapshot when no SteamVR hooks are registered.
#[must_use]
pub fn steamvr_maintenance_json(engine: Option<&EngineHandle>) -> serde_json::Value {
    match steamvr_hooks() {
        Some(hooks) => hooks.steamvr_maintenance_json(engine),
        None => default_steamvr_maintenance_json(engine),
    }
}

/// Default `"steamvr"` maintenance JSON returned on platforms without SteamVR support.
#[must_use]
pub fn default_steamvr_maintenance_json(engine: Option<&EngineHandle>) -> serde_json::Value {
    let driver_connected = engine.is_some_and(|e| e.calibration_status().driver_connected);
    serde_json::json!({
        "running": false,
        "flatpak": serde_json::Value::Null,
        "openvrFound": false,
        "bundledDirFound": false,
        "bundledRegistered": false,
        "bundledPaths": [],
        "bundledEnabled": serde_json::Value::Null,
        "bundledBlocked": false,
        "officialDetected": false,
        "officialPaths": [],
        "officialEnabled": serde_json::Value::Null,
        "officialBlocked": false,
        "driverConnected": driver_connected,
        "conflictBothEnabled": false,
    })
}

/// Returns the mobile platform's configuration directory override, if registered.
#[must_use]
pub fn mobile_config_dir_override() -> Option<PathBuf> {
    mobile_hooks().and_then(|hooks| hooks.config_dir_override())
}

/// Returns whether the mobile platform's simulated HID fixture is active.
#[must_use]
pub fn simulated_hid_enabled() -> bool {
    mobile_hooks().is_some_and(|hooks| hooks.simulated_hid_enabled())
}

/// Returns the mobile platform's system BCP-47 locale tag, if registered.
#[must_use]
pub fn mobile_system_locale_tag() -> Option<String> {
    mobile_hooks().and_then(|hooks| hooks.system_locale_tag())
}

/// Returns `(local_network_granted, battery_optimization_ignored, foreground_service_running)`
/// for remote HID receiver forwarding status reporting.
#[must_use]
pub fn android_forwarding_permissions() -> (bool, bool, bool) {
    match mobile_hooks() {
        Some(hooks) => (
            hooks.local_network_granted(),
            hooks.battery_optimization_ignored(),
            hooks.foreground_service_running(),
        ),
        None if cfg!(target_os = "android") => (false, false, false),
        None => (true, true, true),
    }
}

/// Invokes the registered mobile hook to request Android battery optimization exemption.
/// Must be called on the Android main thread.
///
/// # Errors
/// Returns an error string if the platform request fails.
pub fn request_battery_optimization_on_main_thread() -> Result<(), String> {
    match mobile_hooks() {
        Some(hooks) => hooks.request_battery_optimization_on_main_thread(),
        None => Ok(()),
    }
}

/// Invokes the registered mobile hook to update Android keep-screen-on or request local network
/// permission. Must be called on the Android main thread.
///
/// # Errors
/// Returns an error string if the platform request fails.
pub fn forwarding_window_on_main_thread(keep_awake: Option<bool>) -> Result<(), String> {
    match mobile_hooks() {
        Some(hooks) => hooks.forwarding_window_on_main_thread(keep_awake),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unregistered_steamvr_fallbacks_match_non_steamvr_platforms() {
        assert!(!is_steamvr_autolaunch_supported());
        assert!(!is_steamvr_process_running());
        assert_eq!(
            read_start_with_steamvr(Path::new("/tmp"), Path::new("/tmp/app")),
            Ok(None)
        );
        assert!(sync_start_with_steamvr(Path::new("/tmp"), Path::new("/tmp/app"), true).is_err());
        assert!(enable_steamvr_driver().is_err());
        assert_eq!(
            steamvr_driver_action(Path::new("/tmp"), "startup"),
            Ok(String::new())
        );
        assert_eq!(
            steamvr_driver_action(Path::new("/tmp"), "ignore"),
            Ok(String::new())
        );
        assert!(steamvr_driver_action(Path::new("/tmp"), "register").is_err());

        let status = steamvr_maintenance_json(None);
        assert_eq!(status["running"], false);
        assert!(status["flatpak"].is_null());
        assert_eq!(status["bundledRegistered"], false);
        assert_eq!(status["driverConnected"], false);
        assert_eq!(status["conflictBothEnabled"], false);
    }
}
