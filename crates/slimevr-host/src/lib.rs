//! In-process tracking runtime, transport bridges, and headless server.

#![cfg_attr(not(windows), forbid(unsafe_code))]

mod bridges;
pub mod esp_ota;
#[cfg(feature = "hid")]
pub mod hid_hardware;
pub mod hid_receiver;
mod oscquery_http;
mod runtime;
#[cfg(feature = "serial")]
pub mod serial_console;
mod solarxr_rpc;
mod solarxr_ws;
mod udp_server;
#[cfg(windows)]
mod windows_ipc;
#[cfg(all(windows, feature = "serial"))]
mod windows_serial;

pub use bridges::desktop_ipc_socket_path;
pub use runtime::{
    CommandTicket, EngineHandle, HostOptions, IngressError, IngressPort, OverviewSubscription,
    RunningServer, TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate,
    WIFI_DISCOVERY_WINDOW,
};
pub use slimevr_engine::{ACTIVE_TICK, IDLE_TICK, OverviewCadence};
#[cfg(windows)]
#[doc(hidden)]
pub use windows_ipc::{WinUnixStream, connect_desktop_ipc};
