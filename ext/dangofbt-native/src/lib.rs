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
#[cfg(any(target_os = "ios", test))]
mod ios_hid;
#[cfg(target_os = "linux")]
mod linux_pointer;
#[cfg(target_os = "linux")]
mod linux_single_instance;
pub mod nsh_exports;
#[cfg(any(windows, target_os = "linux", test))]
mod overlay;
pub mod runtime_singleton;
pub mod steamvr_autolaunch;
pub mod viewport_presenter;
mod viewport_scene;
#[cfg(all(windows, feature = "windows-desktop"))]
mod windows_single_instance;
#[cfg(windows)]
mod windows_viewport;

#[cfg(not(windows))]
use nsh_gpu::GpuRegistry;

/// Native Shell import specifier for the engine and localization modules.
pub const MODULE_SPECIFIER: &str = "dangofbt-native";
/// Platform component name for the native 3D viewport.
pub const VIEWPORT_COMPONENT: &str = "dangofbt.viewport3d";
/// App id matching `nsh.json` `id`, used to locate the NSH extension store.
pub const APP_ID: &str = env!("DANGOFBT_APP_ID");

/// Registers the `dangofbt-native` exports used by TSX.
#[nsh_core::element::native_module("dangofbt-native")]
fn native(registry: &mut nsh_core::element::Registry) {
    // NSH registers native modules before it checks for an existing desktop instance.
    #[cfg(any(windows, target_os = "linux"))]
    overlay::run_if_requested();
    #[cfg(target_os = "linux")]
    linux_single_instance::enforce_before_launch(APP_ID);
    #[cfg(target_os = "linux")]
    linux_pointer::install();

    registry
        .module::<nsh_exports::NativeI18n>()
        .class::<nsh_exports::DangoFbtEngineSession>()
        .register::<gpu_viewport::SoftwareViewport>();
    #[cfg(not(windows))]
    registry.gpu_renderer(VIEWPORT_COMPONENT, gpu_viewport::Viewport::default);
}

#[cfg(windows)]
#[nsh_core::element::native_components(windows)]
fn windows_components(components: &nsh_platform_windows::Components) {
    components.register(
        VIEWPORT_COMPONENT,
        std::rc::Rc::new(windows_viewport::create),
    );
}

/// Runs the packaged desktop and its overlay entry point on the calling thread.
#[cfg(all(windows, feature = "windows-desktop"))]
#[unsafe(no_mangle)]
pub extern "C" fn dangofbt_main() -> i32 {
    overlay::run_if_requested();
    if windows_single_instance::try_forward(APP_ID) {
        return 0;
    }

    use nsh_base::parts::{Part, core, fields, overlays, select};

    nsh_platform_windows::set_ui_sets(vec![
        nsh_base::registry_of([core as Part, overlays, select, fields]),
        __nsh_native_module(),
    ]);
    nsh_platform_windows::set_components(windows_components);
    i32::from(nsh_windows_app::main() != std::process::ExitCode::SUCCESS)
}
