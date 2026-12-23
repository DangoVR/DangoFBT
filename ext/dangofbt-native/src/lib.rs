//! Native Shell bindings for the DangoFBT engine and Fluent localization.
//!
//! Overview callbacks carry only low-rate UI state. Native viewport rendering lives in
//! `dangofbt-viewport-nshm`, SteamVR desktop overlay/driver integration lives in
//! `dangofbt-steamvr-nshm`, and shared process-wide runtime state lives in
//! `dangofbt-native-core`.

#[cfg(target_os = "android")]
pub mod android_platform;
pub mod engine_bridge;
#[cfg(any(target_os = "ios", test))]
mod ios_hid;
#[cfg(target_os = "linux")]
mod linux_pointer;
#[cfg(target_os = "linux")]
mod linux_single_instance;
pub mod nsh_exports;
#[cfg(all(windows, feature = "windows-desktop"))]
mod windows_single_instance;

pub use dangofbt_native_core::{i18n, runtime_singleton, viewport_presenter};

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "dangofbt-native";
/// App id matching `nsh.json` `id`, used to locate the NSH extension store.
pub const APP_ID: &str = env!("DANGOFBT_APP_ID");

/// Registers the `dangofbt-native` exports used by TSX.
#[nsh_core::element::native_module("dangofbt-native")]
fn native(registry: &mut nsh_core::element::Registry) {
    #[cfg(target_os = "android")]
    android_platform::register_mobile_hooks();
    #[cfg(target_os = "ios")]
    ios_hid::register_mobile_hooks();
    #[cfg(target_os = "linux")]
    linux_single_instance::enforce_before_launch(APP_ID);
    #[cfg(target_os = "linux")]
    linux_pointer::install();

    registry
        .module::<nsh_exports::NativeI18n>()
        .class::<nsh_exports::DangoFbtEngineSession>();
}

/// Runs the packaged desktop and its overlay entry point on the calling thread.
#[cfg(all(windows, feature = "windows-desktop"))]
#[unsafe(no_mangle)]
pub extern "C" fn dangofbt_main() -> i32 {
    dangofbt_steamvr_nshm::run_overlay_if_requested();
    if windows_single_instance::try_forward(APP_ID) {
        return 0;
    }

    use nsh_base::parts::{Part, core, fields, overlays, select};

    nsh_platform_windows::set_ui_sets(vec![
        nsh_base::registry_of([core as Part, overlays, select, fields]),
        __nsh_native_module(),
        dangofbt_viewport_nshm::registry(),
        dangofbt_steamvr_nshm::registry(),
    ]);
    nsh_platform_windows::set_components(dangofbt_viewport_nshm::register_windows_components);
    i32::from(nsh_windows_app::main() != std::process::ExitCode::SUCCESS)
}
