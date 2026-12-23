//! Desktop SteamVR process inspection, OpenVR driver management, and controller bindings supervision.

#![cfg_attr(not(windows), deny(unsafe_code))]

pub mod bindings_provider;
pub mod steamvr_driver;
pub mod steamvr_status;

#[cfg(any(target_os = "linux", windows))]
pub use bindings_provider::{BindingAction, BindingsProviderSupervisor, dispatch_action};
pub use bindings_provider::{
    BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState,
    BindingsProviderStateHandle, PendingBindingsCommand, RetryState,
};
#[cfg(any(target_os = "linux", windows))]
pub use openvr_actions::configure_application_autolaunch;
pub use steamvr_driver::{
    DriverUpdate, SteamVrDriverPathsReport, clear_driver_install_request, default_openvrpaths_file,
    discover_bundled_driver_dir, find_vrpathreg_in, inspect_steamvr_driver_paths,
    inspect_steamvr_driver_paths_in, manifest_driver_name, register_bundled_driver,
    register_bundled_driver_clean, register_driver_with, set_steamvr_driver_provider_in,
    unregister_all_bundled_drivers, unregister_bundled_driver, unregister_driver_with,
    update_bundled_driver,
};
pub use steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, STEAMVR_WEB_ADDR, SteamVrDriverProvider,
    SteamVrDriversReport, SteamVrExitTracker, UPSTREAM_DRIVER_ID, disable_steamvr_driver_at,
    enable_steamvr_driver, enable_steamvr_driver_at, enable_steamvr_driver_auto_at,
    fetch_steamvr_drivers, fetch_steamvr_drivers_at, is_steamvr_process_running, json_escape,
    select_steamvr_driver_at, steamvr_process_pid,
};
#[cfg(windows)]
pub use steamvr_status::{OpenVrStartup, check_openvr_access, try_openvr_start};
