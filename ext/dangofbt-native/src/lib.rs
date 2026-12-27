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
use nsh_core::element::{AssetFile, AssetKind};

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

    #[cfg(not(all(windows, feature = "windows-desktop")))]
    {
        const NOTO_SOURCE: Option<&'static str> =
            if cfg!(any(test, debug_assertions)) || nsh_core::element::DECLARATIONS {
                Some(env!("DANGOFBT_NOTO_WOFF2"))
            } else {
                None
            };
        registry.assets(&[AssetFile {
            uri: "asset:/assets/fonts/NotoSansSC-UI[wght].woff2",
            source: NOTO_SOURCE,
            kind: AssetKind::Font,
        }]);
    }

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

    let mut registry = __nsh_native_module();
    registry.assets(&[AssetFile {
        uri: "asset:/assets/fonts/NotoSansSC-UI[wght].ttf",
        source: None,
        kind: AssetKind::Font,
    }]);
    nsh_platform_windows::set_ui_sets(vec![
        nsh_base::registry_of([core as Part, overlays, select, fields]),
        registry,
        dangofbt_viewport_nshm::registry(),
        dangofbt_steamvr_nshm::registry(),
    ]);
    nsh_platform_windows::set_components(dangofbt_viewport_nshm::register_windows_components);
    i32::from(nsh_windows_app::main() != std::process::ExitCode::SUCCESS)
}

#[test]
fn bundled_noto_family_matches_theme() {
    let font = std::fs::read(env!("DANGOFBT_NOTO_WOFF2")).expect("read bundled Noto Sans SC");
    assert_eq!(
        nsh_core::font_family(&font).ok().as_deref(),
        Some("Noto Sans SC UI")
    );
}
