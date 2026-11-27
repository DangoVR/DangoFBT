//! In-process tracking runtime, transport bridges, and headless server.

#![forbid(unsafe_code)]

mod bridges;
mod runtime;
mod udp_server;

pub use runtime::{
    CommandTicket, EngineHandle, HostOptions, IngressError, IngressPort, OverviewSubscription,
    RunningServer, TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate,
};
pub use slimevr_engine::{ACTIVE_TICK, IDLE_TICK, OverviewCadence};
