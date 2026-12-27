//! Authenticated HID forwarding across a QUIC connection.
#![forbid(unsafe_code)]
mod auth;
mod device;
mod identity;
mod settings;
pub use settings::{
    Approval, Discovered, Forwarding, LocalAddress, Mode, Peer, RedundancyPolicy,
    RemoteDongleStatus, Status,
};
mod discovery;
mod driver;
mod link;
mod session;
mod streams;

use dangofbt_domain::TransportOrigin;
use dangofbt_host_core::{HostResult, IngressContext, IngressTransport};
use dangofbt_transport_slimenrf::{FirmwareRoutes, HidLogBus, HidTap, ReceiverControlRoutes};
use std::io;
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};

/// Opt-in ingress transport assembled alongside the physical HID watcher.
#[derive(Debug)]
pub struct HidForwardTransport {
    pub service: Arc<Forwarding>,
    pub firmware: Arc<FirmwareRoutes>,
    pub tap: HidTap,
    pub control_routes: Option<Arc<ReceiverControlRoutes>>,
    pub hid_log: Option<Arc<HidLogBus>>,
}

impl IngressTransport for HidForwardTransport {
    fn name(&self) -> &'static str {
        "dangofbt-hid-forward"
    }
    fn spawn(
        self: Box<Self>,
        ctx: IngressContext,
    ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
        let mut state = self.service.lock();
        if state.runtime.is_some() {
            return Err(io::Error::other("HID forwarding already registered").into());
        }
        state.runtime = Some(Runtime {
            ctx,
            service: Arc::downgrade(&self.service),
            firmware: self.firmware,
            tap: self.tap,
            control_routes: self.control_routes,
            hid_log: self.hid_log,
            worker: None,
            running: false,
        });
        if state.enabled() {
            state.start_worker()?;
        }
        Ok(None)
    }
}

type Worker = JoinHandle<HostResult<()>>;

/// The server owns the service even while disabled. Keep just enough context
/// to start it on demand, with no poller, socket or idle thread in Off mode.
struct Runtime {
    ctx: IngressContext,
    service: Weak<Forwarding>,
    firmware: Arc<FirmwareRoutes>,
    tap: HidTap,
    control_routes: Option<Arc<ReceiverControlRoutes>>,
    hid_log: Option<Arc<HidLogBus>>,
    worker: Option<Worker>,
    running: bool,
}

impl settings::State {
    fn enabled(&self) -> bool {
        self.config.mode != Mode::Off || self.status.browsing
    }

    fn start_worker(&mut self) -> io::Result<()> {
        // The builder can configure a relay before it registers the transport.
        let Some(runtime) = &mut self.runtime else {
            return Ok(());
        };
        if runtime.ctx.is_stopping() {
            return Err(io::Error::other("HID forwarding is shutting down"));
        }
        if runtime.running && runtime.worker.as_ref().is_some_and(|w| !w.is_finished()) {
            return Ok(());
        }
        // A retiring worker clears running under the state lock as its last
        // operation. At that point all its USB and discovery workers are gone.
        if let Some(old) = runtime.worker.take() {
            old.join()
                .map_err(|_| io::Error::other("HID forwarding panicked"))?
                .map_err(io::Error::other)?;
        }
        let service = runtime
            .service
            .upgrade()
            .ok_or_else(|| io::Error::other("HID service unavailable"))?;
        let ctx = runtime.ctx.clone();
        let firmware = runtime.firmware.clone();
        let tap = runtime.tap.clone();
        let worker = thread::Builder::new()
            .name("dangofbt-hid-forward".into())
            .spawn(move || {
                loop {
                    let shared = session::Resources {
                        service: service.clone(),
                        ingress: ctx.mint_ingress(TransportOrigin::HidLegacy),
                        firmware: firmware.clone(),
                        tap: tap.clone(),
                        control: ctx.control().clone(),
                    };
                    let result = discovery::with_discovery(shared, ctx.core());
                    let mut state = service.lock();
                    *service.waker.lock().expect("HID waker") = None;
                    // An activation may race with the previous mode's graceful drain.
                    if result.is_ok() && !ctx.is_stopping() && state.enabled() {
                        continue;
                    }
                    if let Err(err) = &result {
                        state.status.error = Some(err.to_string());
                    }
                    state.runtime.as_mut().expect("registered service").running = false;
                    return result.map_err(Into::into);
                }
            })?;
        runtime.worker = Some(worker);
        runtime.running = true;
        Ok(())
    }
}

impl Forwarding {
    /// Called after signaling the host control plane. Rejoin the ordinary
    /// worker drain so a late detach cannot outlive the owning server.
    pub fn take_shutdown_worker(&self) -> Option<JoinHandle<HostResult<()>>> {
        let mut state = self.lock();
        let runtime = state.runtime.as_mut()?;
        if !runtime.ctx.is_stopping() {
            return None;
        }
        self.wake();
        runtime.worker.take()
    }
}
