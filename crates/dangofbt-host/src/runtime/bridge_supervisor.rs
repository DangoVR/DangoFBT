use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_protocol::osc::vrchat;
use dangofbt_protocol::vmc::VrmOffsets;
use dangofbt_state::{OscBridgeMode, OscBridgeSettings, PersistentSnapshot};

use super::control::EngineShared;
use super::handle::EngineHandle;
use super::subscriptions::IngressPort;
use crate::firmware_manager::OtaDeviceObserver;
use crate::server_logs::ServerLogBuffer;
use crate::{bridges, oscquery_http};

pub(super) struct BridgeSupervisor {
    pub(super) engine: EngineHandle,
    pub(super) previous: Option<PersistentSnapshot>,
    pub(super) active: [Option<BridgeWorkers>; 2],
}

fn desired_bridges(
    snapshot: &PersistentSnapshot,
    force_oscquery: bool,
) -> [Option<OscBridgeSettings<'_>>; 2] {
    let mut desired = snapshot.osc_bridges();
    if force_oscquery {
        let mode = OscBridgeMode::VrChat {
            oscquery: true,
            avatar_info: snapshot.settings().vrchat_avatar_info(),
            tracking: true,
        };
        desired[0]
            .get_or_insert(OscBridgeSettings {
                mode,
                address: "127.0.0.1",
                port_in: Some(vrchat::DEFAULT_INPUT_PORT),
                port_out: Some(vrchat::DEFAULT_OUTPUT_PORT),
            })
            .mode = mode;
    }
    desired
}

pub(super) fn parse_vrm_offsets(
    raw: Option<&str>,
    logs: &ServerLogBuffer,
) -> (Option<Arc<VrmOffsets>>, bridges::VmcVrmStatus) {
    let Some(json) = raw.map(str::trim).filter(|json| !json.is_empty()) else {
        return (None, bridges::VmcVrmStatus::None);
    };
    match VrmOffsets::from_json(json) {
        Ok(offsets) => (Some(Arc::new(offsets)), bridges::VmcVrmStatus::Loaded),
        Err(error) => {
            let msg = error.to_string();
            logs.warn(
                "vmc",
                format!("Failed to parse configured VRM avatar JSON: {msg}"),
            );
            (None, bridges::VmcVrmStatus::Error(msg.into_boxed_str()))
        }
    }
}

impl BridgeSupervisor {
    pub(super) fn apply(&mut self, snapshot: PersistentSnapshot) {
        let previous_vrm = self
            .previous
            .as_ref()
            .and_then(|s| s.settings().vmc_vrm_json());
        let next_vrm = snapshot.settings().vmc_vrm_json();
        let vrm_changed = previous_vrm != next_vrm;

        let previous = self.previous.as_ref().map_or([None; 2], |s| {
            desired_bridges(s, self.engine.inner.force_oscquery)
        });
        let next = desired_bridges(&snapshot, self.engine.inner.force_oscquery);
        // Release both old listeners first: a profile switch can swap their ports.
        for index in 0..2 {
            let changed = next[index] != previous[index] || (index == 1 && vrm_changed);
            if changed {
                self.active[index] = None;
                if index == 0 {
                    *self
                        .engine
                        .inner
                        .oscquery_addr
                        .lock()
                        .expect("OSCQuery address lock poisoned") = None;
                    let same_network = previous[0].zip(next[0]).is_some_and(|(old, new)| {
                        old.address == new.address && old.port_in == new.port_in && old.port_out == new.port_out
                            && matches!((old.mode, new.mode), (OscBridgeMode::VrChat { oscquery: a, .. }, OscBridgeMode::VrChat { oscquery: b, .. }) if a == b)
                    });
                    self.engine
                        .inner
                        .vrc_osc
                        .reset(same_network, snapshot.settings().vrchat_avatar_info());
                } else {
                    self.engine.inner.vmc.reset();
                }
            }
        }
        for (index, settings) in next.into_iter().enumerate() {
            let changed = settings != previous[index] || (index == 1 && vrm_changed);
            if changed && let Some(settings) = settings {
                let vrm = if index == 1 {
                    let (offsets, status) = parse_vrm_offsets(next_vrm, &self.engine.inner.logs);
                    self.engine.inner.vmc.set_vrm_status(status);
                    offsets
                } else {
                    None
                };
                match BridgeWorkers::start(&self.engine, settings, vrm) {
                    Ok(workers) => {
                        self.engine.inner.logs.info(
                            bridges::pose_thread_name(settings.mode),
                            format!(
                                "Started bridge ({}:{} in:{:?})",
                                settings.address,
                                settings.port_out.unwrap_or_default(),
                                settings.port_in
                            ),
                        );
                        self.active[index] = Some(workers);
                    }
                    Err(error) => {
                        if index == 0 {
                            self.engine.inner.vrc_osc.set_bind_error(error.to_string());
                        } else {
                            self.engine.inner.vmc.set_bind_error(error.to_string());
                        }
                        self.engine.inner.logs.warn(
                            bridges::pose_thread_name(settings.mode),
                            format!("Bridge unavailable ({settings:?}): {error}"),
                        );
                    }
                }
            }
        }
        self.previous = Some(snapshot);
    }
}

#[derive(Default)]
pub(super) struct BridgeWorkers {
    stop: Arc<AtomicBool>,
    logs: Option<Arc<ServerLogBuffer>>,
    pose: Option<JoinHandle<()>>,
    query: Option<JoinHandle<()>>,
}

impl BridgeWorkers {
    fn start(
        engine: &EngineHandle,
        settings: OscBridgeSettings<'_>,
        vrm: Option<Arc<VrmOffsets>>,
    ) -> io::Result<Self> {
        let mode = settings.mode;
        let (Some(port_in), Some(port_out)) = (settings.port_in, settings.port_out) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid OSC port",
            ));
        };
        let mut addresses = (settings.address, port_out).to_socket_addrs()?;
        let first = addresses
            .next()
            .ok_or_else(|| io::Error::other("OSC destination did not resolve"))?;
        // Prefer IPv4 for dual-stack hostnames, as the conventional OSC listeners use IPv4.
        let output = if first.is_ipv6() {
            addresses.find(SocketAddr::is_ipv4).unwrap_or(first)
        } else {
            first
        };
        let loopback = engine.inner.control.bind_loopback_only;
        let input = if output.is_ipv4() {
            let host = if loopback {
                Ipv4Addr::LOCALHOST
            } else {
                Ipv4Addr::UNSPECIFIED
            };
            (host, port_in).into()
        } else {
            let host = if loopback {
                Ipv6Addr::LOCALHOST
            } else {
                Ipv6Addr::UNSPECIFIED
            };
            (host, port_in).into()
        };
        let bridge = bridges::PoseBridge::bind(mode, input, output, vrm)?;
        let bound_in = bridge.local_addr()?.port();
        let http = if let OscBridgeMode::VrChat {
            oscquery,
            avatar_info,
            tracking,
        } = mode
        {
            let http = oscquery_http::OscQuery::bind(
                bound_in,
                loopback,
                oscquery,
                &engine.inner.logs,
                avatar_info,
                tracking,
            )?;
            engine.inner.vrc_osc.set_started(bound_in, output, oscquery);
            engine
                .inner
                .vrc_osc
                .set_mdns_available(http.mdns_available());
            Some(http)
        } else {
            engine.inner.vmc.set_started(bound_in, output);
            None
        };
        let mut group = Self {
            stop: Arc::new(AtomicBool::new(false)),
            logs: Some(Arc::clone(&engine.inner.logs)),
            pose: None,
            query: None,
        };
        let handle = engine.clone();
        let ingress = IngressPort {
            inner: Arc::clone(&engine.inner),
            origin: bridges::pose_origin(mode),
        };
        let logs = Arc::clone(&engine.inner.logs);
        group.pose = Some(
            group.spawn(bridges::pose_thread_name(mode), logs, move |stop| {
                bridge.run(&handle, ingress, &handle.inner.control, stop)
            })?,
        );
        if let Some(http) = http {
            let address = http.local_addr()?;
            let handle = engine.clone();
            let logs = Arc::clone(&engine.inner.logs);
            group.query = Some(group.spawn("dangofbt-oscquery", logs, move |stop| {
                http.run(&handle, &handle.inner.control, stop)
            })?);
            *engine
                .inner
                .oscquery_addr
                .lock()
                .expect("OSCQuery address lock poisoned") = Some(address);
        }
        Ok(group)
    }

    fn spawn(
        &self,
        name: &'static str,
        logs: Arc<ServerLogBuffer>,
        work: impl FnOnce(&AtomicBool) -> io::Result<()> + Send + 'static,
    ) -> io::Result<JoinHandle<()>> {
        let stop = Arc::clone(&self.stop);
        thread::Builder::new().name(name.into()).spawn(move || {
            if let Err(error) = work(&stop) {
                logs.warn(name, format!("Bridge worker stopped: {error}"));
            }
        })
    }
}

impl Drop for BridgeWorkers {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for worker in [self.pose.take(), self.query.take()].into_iter().flatten() {
            if worker.join().is_err() {
                if let Some(logs) = &self.logs {
                    logs.error("osc", "OSC bridge worker panicked");
                } else {
                    eprintln!("OSC bridge worker panicked");
                }
            }
        }
    }
}

pub(super) struct HostOtaObserver {
    pub(super) shared: Arc<EngineShared>,
}

impl OtaDeviceObserver for HostOtaObserver {
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64> {
        let peers = self
            .shared
            .control
            .udp_peers
            .lock()
            .expect("UDP peer map poisoned");
        peers
            .get(device_id)
            .or_else(|| {
                peers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(device_id))
                    .map(|(_, state)| state)
            })
            .map(|state| state.handshake_seq)
    }

    fn device_online(&self, device_id: &str) -> bool {
        let overview = self.shared.overview.lock().expect("overview lock poisoned");
        overview.1.trackers.iter().any(|row| {
            row.status.is_present()
                && matches!(
                    &row.identity,
                    TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                        device_mac_or_host,
                        ..
                    }) if device_mac_or_host.eq_ignore_ascii_case(device_id)
                )
        })
    }
}
