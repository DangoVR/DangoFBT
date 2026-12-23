//! Extension traits for pluggable ingress transports and egress pose/protocol bridges.

use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use dangofbt_domain::TransportOrigin;

use super::control::Control;
use super::handle::CoreHandle;
use super::subscriptions::IngressPort;
use super::types::HostResult;
use crate::server_logs::ServerLogBuffer;

/// Runtime context passed to an [`IngressTransport`] when the server spawns workers.
#[derive(Debug, Clone)]
pub struct IngressContext {
    core: CoreHandle,
}

impl IngressContext {
    /// Creates an ingress worker context backed by `core`.
    #[must_use]
    pub fn new(core: CoreHandle) -> Self {
        Self { core }
    }

    /// Returns a read and command handle to the running core.
    #[must_use]
    pub fn core(&self) -> CoreHandle {
        self.core.clone()
    }

    /// Grants an input port tagged with `origin`.
    #[must_use]
    pub fn mint_ingress(&self, origin: TransportOrigin) -> IngressPort {
        self.core.mint_ingress(origin)
    }

    /// Returns `true` once server shutdown has been signaled.
    #[must_use]
    pub fn is_stopping(&self) -> bool {
        self.core.control().is_stopping()
    }

    /// Blocks until server shutdown is signaled or `timeout` elapses.
    ///
    /// Returns `true` if shutdown was signaled.
    #[must_use]
    pub fn wait_stopping(&self, timeout: Duration) -> bool {
        self.core.control().wait_stopping(timeout)
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn logs(&self) -> Arc<ServerLogBuffer> {
        self.core.log_buffer()
    }

    /// Returns the shared runtime control plane.
    #[must_use]
    pub fn control(&self) -> &Arc<Control> {
        self.core.control()
    }
}

/// Pluggable hardware or protocol ingress worker spawned during server startup.
pub trait IngressTransport: Send + 'static {
    /// Human-readable transport identifier used in diagnostics.
    fn name(&self) -> &'static str;

    /// Spawns any worker thread required by this transport.
    ///
    /// Returning `Ok(None)` indicates the transport completed setup without a background thread.
    /// Returning `Err(_)` aborts server startup and drains any already-spawned workers.
    fn spawn(
        self: Box<Self>,
        ctx: IngressContext,
    ) -> HostResult<Option<JoinHandle<HostResult<()>>>>;
}

/// Runtime context passed to an [`EgressBridge`] when the server spawns workers.
#[derive(Debug, Clone)]
pub struct EgressContext {
    core: CoreHandle,
}

impl EgressContext {
    /// Creates an egress worker context backed by `core`.
    #[must_use]
    pub fn new(core: CoreHandle) -> Self {
        Self { core }
    }

    /// Returns a read and command handle to the running core.
    #[must_use]
    pub fn core(&self) -> CoreHandle {
        self.core.clone()
    }

    /// Grants an input port for bidirectional bridges that also feed tracker samples back in.
    #[must_use]
    pub fn mint_ingress(&self, origin: TransportOrigin) -> IngressPort {
        self.core.mint_ingress(origin)
    }

    /// Returns `true` once server shutdown has been signaled.
    #[must_use]
    pub fn is_stopping(&self) -> bool {
        self.core.control().is_stopping()
    }

    /// Blocks until server shutdown is signaled or `timeout` elapses.
    ///
    /// Returns `true` if shutdown was signaled.
    #[must_use]
    pub fn wait_stopping(&self, timeout: Duration) -> bool {
        self.core.control().wait_stopping(timeout)
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn logs(&self) -> Arc<ServerLogBuffer> {
        self.core.log_buffer()
    }

    /// Returns the shared runtime control plane.
    #[must_use]
    pub fn control(&self) -> &Arc<Control> {
        self.core.control()
    }
}

/// Pluggable pose or protocol egress worker spawned during server startup.
pub trait EgressBridge: Send + 'static {
    /// Human-readable bridge identifier used in diagnostics.
    fn name(&self) -> &'static str;

    /// Spawns any worker thread required by this bridge.
    ///
    /// Returning `Ok(None)` indicates the bridge completed setup without a background thread.
    /// Returning `Err(_)` aborts server startup and drains any already-spawned workers.
    fn spawn(self: Box<Self>, ctx: EgressContext)
    -> HostResult<Option<JoinHandle<HostResult<()>>>>;
}
