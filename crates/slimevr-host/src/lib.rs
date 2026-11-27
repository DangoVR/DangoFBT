//! In-process tracking runtime, transport bridges, and headless server.

#![forbid(unsafe_code)]

mod bridges;
mod oscquery_http;
mod runtime;
mod solarxr_ws;
mod udp_server;

pub use runtime::{
    CommandTicket, EngineHandle, HostOptions, IngressError, IngressPort, OverviewSubscription,
    RunningServer, TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate,
    WIFI_DISCOVERY_WINDOW,
};
pub use slimevr_engine::{ACTIVE_TICK, IDLE_TICK, OverviewCadence};
