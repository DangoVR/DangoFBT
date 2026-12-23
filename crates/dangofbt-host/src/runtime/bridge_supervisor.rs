use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

#[cfg(feature = "bridge-osc")]
use dangofbt_bridge_osc::{
    OSCQUERY_THREAD_NAME, OscQuery, VRCHAT_OSC_ORIGIN, VRCHAT_OSC_THREAD_NAME,
    VrchatOscBridgeConfig, VrchatOscPoseBridge,
};
#[cfg(feature = "bridge-vmc")]
use dangofbt_bridge_vmc::{VMC_THREAD_NAME, VmcPoseBridge, VmcPoseConfig, parse_vrm_offsets};
#[cfg(feature = "bridge-vmc")]
use dangofbt_domain::TransportOrigin;
use dangofbt_host_core::ServerLogBuffer;
#[cfg(feature = "bridge-osc")]
use dangofbt_protocol::osc::vrchat;
#[cfg(feature = "bridge-vmc")]
use dangofbt_protocol::vmc::VrmOffsets;
use dangofbt_state::{OscBridgeMode, OscBridgeSettings, PersistentSnapshot};

use super::handle::EngineHandle;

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
    #[cfg(feature = "bridge-osc")]
    if force_oscquery
        || matches!(
            desired[0].map(|bridge| bridge.mode),
            Some(OscBridgeMode::VrChat { oscquery: true, .. })
        )
    {
        desired[0] = Some(OscBridgeSettings {
            mode: OscBridgeMode::VrChat {
                oscquery: true,
                avatar_info: snapshot.settings().vrchat_avatar_info(),
                tracking: force_oscquery || snapshot.settings().vrchat_osc_enabled(),
            },
            address: "127.0.0.1",
            port_in: Some(0),
            port_out: Some(vrchat::DEFAULT_OUTPUT_PORT),
        });
    }
    #[cfg(not(feature = "bridge-osc"))]
    {
        let _ = force_oscquery;
        desired[0] = None;
    }
    #[cfg(not(feature = "bridge-vmc"))]
    {
        desired[1] = None;
    }
    desired
}

fn mode_thread_name(mode: OscBridgeMode) -> &'static str {
    match mode {
        OscBridgeMode::VrChat { .. } => {
            #[cfg(feature = "bridge-osc")]
            {
                VRCHAT_OSC_THREAD_NAME
            }
            #[cfg(not(feature = "bridge-osc"))]
            {
                "dangofbt-vrchat-osc"
            }
        }
        OscBridgeMode::Vmc { .. } => {
            #[cfg(feature = "bridge-vmc")]
            {
                VMC_THREAD_NAME
            }
            #[cfg(not(feature = "bridge-vmc"))]
            {
                "dangofbt-vmc"
            }
        }
    }
}

impl BridgeSupervisor {
    pub(super) fn apply(&mut self, snapshot: PersistentSnapshot) {
        #[cfg(feature = "bridge-osc")]
        let force_oscquery = self.engine.services.vrc_osc.force_oscquery();
        #[cfg(not(feature = "bridge-osc"))]
        let force_oscquery = false;

        let previous_vrm = self
            .previous
            .as_ref()
            .and_then(|s| s.settings().vmc_vrm_json());
        let next_vrm = snapshot.settings().vmc_vrm_json();
        let vrm_changed = previous_vrm != next_vrm;

        let previous = self
            .previous
            .as_ref()
            .map_or([None; 2], |s| desired_bridges(s, force_oscquery));
        let next = desired_bridges(&snapshot, force_oscquery);
        // Release both old listeners first: a profile switch can swap their ports.
        for index in 0..2 {
            let changed = next[index] != previous[index] || (index == 1 && vrm_changed);
            if changed {
                self.active[index] = None;
                if index == 0 {
                    #[cfg(feature = "bridge-osc")]
                    {
                        self.engine.services.vrc_osc.set_oscquery_addr(None);
                        let same_network = previous[0].zip(next[0]).is_some_and(|(old, new)| {
                            old.address == new.address
                                && old.port_in == new.port_in
                                && old.port_out == new.port_out
                                && matches!(
                                    (old.mode, new.mode),
                                    (
                                        OscBridgeMode::VrChat { oscquery: a, .. },
                                        OscBridgeMode::VrChat { oscquery: b, .. }
                                    ) if a == b
                                )
                        });
                        self.engine
                            .services
                            .vrc_osc
                            .reset(same_network, snapshot.settings().vrchat_avatar_info());
                    }
                } else {
                    #[cfg(feature = "bridge-vmc")]
                    self.engine.services.vmc.reset();
                }
            }
        }
        for (index, settings) in next.into_iter().enumerate() {
            let changed = settings != previous[index] || (index == 1 && vrm_changed);
            if changed && let Some(settings) = settings {
                #[cfg(feature = "bridge-vmc")]
                let vrm = if index == 1 {
                    let logs = self.engine.core.log_buffer();
                    let (offsets, status) = parse_vrm_offsets(next_vrm, &logs);
                    self.engine.services.vmc.set_vrm_status(status);
                    offsets
                } else {
                    None
                };
                match BridgeWorkers::start(
                    &self.engine,
                    settings,
                    #[cfg(feature = "bridge-vmc")]
                    vrm,
                ) {
                    Ok(workers) => self.active[index] = Some(workers),
                    Err(error) => {
                        if index == 0 {
                            #[cfg(feature = "bridge-osc")]
                            self.engine
                                .services
                                .vrc_osc
                                .set_bind_error(error.to_string());
                        } else {
                            #[cfg(feature = "bridge-vmc")]
                            self.engine.services.vmc.set_bind_error(error.to_string());
                        }
                        self.engine.core.log_buffer().warn(
                            mode_thread_name(settings.mode),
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
        #[cfg(feature = "bridge-vmc")] vrm: Option<Arc<VrmOffsets>>,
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
        let loopback = engine.core.control().bind_loopback_only();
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

        let logs = engine.core.log_buffer();
        let mut group = Self {
            stop: Arc::new(AtomicBool::new(false)),
            logs: Some(Arc::clone(&logs)),
            pose: None,
            query: None,
        };

        match mode {
            OscBridgeMode::VrChat {
                oscquery,
                avatar_info,
                tracking,
            } => {
                #[cfg(feature = "bridge-osc")]
                {
                    let config = VrchatOscBridgeConfig {
                        oscquery,
                        avatar_info,
                        tracking,
                    };
                    let shared = Arc::clone(&engine.services.vrc_osc);
                    let bridge =
                        VrchatOscPoseBridge::bind(config, input, output, Arc::clone(&shared))?;
                    let bound_in = bridge.local_addr()?.port();
                    let http =
                        OscQuery::bind(bound_in, loopback, config, &logs, Arc::clone(&shared))?;
                    shared.set_started(bound_in, output, oscquery);
                    shared.set_mdns_available(http.mdns_available());
                    let core = engine.core.clone();
                    let ingress = core.mint_ingress(VRCHAT_OSC_ORIGIN);
                    group.pose = Some(group.spawn(
                        VRCHAT_OSC_THREAD_NAME,
                        Arc::clone(&logs),
                        move |stop| bridge.run(&core, ingress, core.control(), stop),
                    )?);
                    let address = http.local_addr()?;
                    let core = engine.core.clone();
                    group.query = Some(group.spawn(
                        OSCQUERY_THREAD_NAME,
                        Arc::clone(&logs),
                        move |stop| http.run(&core, core.control(), stop),
                    )?);
                    shared.set_oscquery_addr(Some(address));
                    logs.info(
                        VRCHAT_OSC_THREAD_NAME,
                        if oscquery {
                            format!("Started bridge (OSCQuery in:{bound_in})")
                        } else {
                            format!("Started bridge ({output} in:{bound_in})")
                        },
                    );
                    Ok(group)
                }
                #[cfg(not(feature = "bridge-osc"))]
                {
                    let _ = (oscquery, avatar_info, tracking, &mut group);
                    Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "VRChat OSC bridge is disabled",
                    ))
                }
            }
            OscBridgeMode::Vmc {
                mirror_tracking,
                fixed_hip_height,
            } => {
                #[cfg(feature = "bridge-vmc")]
                {
                    let config = VmcPoseConfig {
                        mirror_tracking,
                        fixed_hip_height,
                        vrm,
                    };
                    let bridge = VmcPoseBridge::bind(input, output, config)?;
                    let bound_in = bridge.local_addr()?.port();
                    let state = Arc::clone(&engine.services.vmc);
                    state.set_started(bound_in, output);
                    let core = engine.core.clone();
                    let ingress = core.mint_ingress(TransportOrigin::Vmc);
                    group.pose = Some(group.spawn(
                        VMC_THREAD_NAME,
                        Arc::clone(&logs),
                        move |stop| bridge.run(&core, &state, ingress, stop),
                    )?);
                    logs.info(
                        VMC_THREAD_NAME,
                        format!("Started bridge ({output} in:{bound_in})"),
                    );
                    Ok(group)
                }
                #[cfg(not(feature = "bridge-vmc"))]
                {
                    let _ = (mirror_tracking, fixed_hip_height, &mut group);
                    Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "VMC bridge is disabled",
                    ))
                }
            }
        }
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
