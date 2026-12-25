//! SolarXR RPC, driver protocol, WebSocket, and desktop IPC bridges for DangoFBT.

#![cfg_attr(not(windows), deny(unsafe_code))]

#[cfg(feature = "ipc")]
pub mod ipc;
#[cfg(feature = "ipc")]
mod ipc_hid;
pub mod solarxr_rpc;
#[cfg(feature = "ws")]
pub mod solarxr_ws;
#[cfg(all(windows, feature = "ipc"))]
pub mod windows_ipc;

#[cfg(feature = "ipc")]
pub use ipc::{
    DesktopIpc, DesktopIpcBridge, desktop_ipc_compat_socket_path, desktop_ipc_socket_path,
    has_explicit_socket_dir_env, is_ipc_compat_disabled,
};
pub use solarxr_rpc::{
    DriverPeer, DriverRegistry, PendingReset, Session, capture_driver_settings, encode_feed_update,
    handle_bundle,
};
#[cfg(feature = "ws")]
pub use solarxr_ws::SolarXrWsBridge;
#[cfg(all(windows, feature = "ipc"))]
pub use windows_ipc::{WinUnixStream, connect_desktop_ipc};
