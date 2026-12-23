//! VMC UDP pose bridge worker loop and per-peer OSC/VMC ingress session management.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_domain::{
    BONE_COUNT, Bone, CaptureTime, ChannelIndex, EphemeralOrigin, IngressEvent, LiveChannel, Point,
    PoseTime, RawRotation, RawSample, SessionId, TrackerHardwareMeta, TrackerIdentity,
};
use dangofbt_host_core::{CoreHandle, IngressError, IngressPort, TopologyUpdate, transient};
use dangofbt_protocol::osc::{self, OscMessage, OscPacket};
use dangofbt_protocol::vmc::{VmcDeviceKind, VmcFrame, VmcMessage, VmcTransform, VrmOffsets};
use dangofbt_state::BridgeTopology;

use crate::vmc::{VmcSharedState, encode_vmc, encode_vmc_init_request, vmc_input_scale};

/// Worker thread name used when spawning the VMC UDP pose bridge.
pub const VMC_THREAD_NAME: &str = "dangofbt-vmc";

const BRIDGE_INTERVAL: Duration = Duration::from_millis(16);
const SOURCE_TIMEOUT: Duration = Duration::from_secs(5);

/// Pose-encoding options for [`VmcPoseBridge`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VmcPoseConfig {
    /// Mirror left/right limbs and invert X translation in outgoing VMC bones.
    pub mirror_tracking: bool,
    /// Optional fixed hip Y height (metres) used instead of floor-relative head placement.
    pub fixed_hip_height: Option<f32>,
    /// Optional parsed VRM humanoid bone offsets for scaling and local joint translations.
    pub vrm: Option<Arc<VrmOffsets>>,
}

/// Bound VMC UDP socket and encoding configuration ready to run on a worker thread.
#[derive(Debug)]
pub struct VmcPoseBridge {
    socket: UdpSocket,
    output: SocketAddr,
    mirror_tracking: bool,
    fixed_hip_height: Option<f32>,
    vrm: Option<Arc<VrmOffsets>>,
}

impl VmcPoseBridge {
    /// Binds a VMC UDP listener on `input` that transmits solved poses to `output`.
    pub fn bind(input: SocketAddr, output: SocketAddr, config: VmcPoseConfig) -> io::Result<Self> {
        let socket = UdpSocket::bind(input)?;
        socket.set_read_timeout(Some(BRIDGE_INTERVAL))?;
        Ok(Self {
            socket,
            output,
            mirror_tracking: config.mirror_tracking,
            fixed_hip_height: config.fixed_hip_height,
            vrm: config.vrm,
        })
    }

    /// Returns the local UDP socket address bound by this bridge.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Runs the VMC receive/transmit loop until `stop` or server shutdown is signaled.
    pub fn run(
        self,
        core: &CoreHandle,
        state: &VmcSharedState,
        ingress: IngressPort,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let mut peers = HashMap::new();
        let mut rx = vec![0; 65_536];
        let (mut topology, mut updates) = core.subscribe_topology();
        let mut last_pose_seq = 0_u64;
        let mut next_send = Instant::now();
        let mut read_timeout = BRIDGE_INTERVAL;
        let mut tx = Vec::with_capacity(8192);
        self.send_vmc_init_request(state);
        let result = loop {
            if core.control().is_stopping() || stop.load(Ordering::Relaxed) {
                break Ok(());
            }
            match self.poll_incoming(&mut rx, &mut peers, core, state, &ingress) {
                Ok(true) => {}
                Ok(false) => break Ok(()),
                Err(error) => break Err(error),
            }
            // A packet arriving just before the deadline must not postpone output by another 16 ms.
            let now = Instant::now();
            let remaining = next_send.saturating_duration_since(now);
            let timeout = if remaining.is_zero() {
                BRIDGE_INTERVAL
            } else {
                remaining
            };
            if timeout != read_timeout {
                self.socket.set_read_timeout(Some(timeout))?;
                read_timeout = timeout;
            }
            if !remaining.is_zero() {
                continue;
            }
            next_send = now + BRIDGE_INTERVAL;
            let now = ingress.now();
            prune_stale_peers(&mut peers, &ingress, now);
            while let Some(update) = updates.poll() {
                topology = match update {
                    TopologyUpdate::Transition(next)
                    | TopologyUpdate::LagResyncRequired { latest: next, .. } => next,
                };
            }
            if let Err(error) =
                self.send_latest_frame(core, state, &topology, now, &mut last_pose_seq, &mut tx)
            {
                break Err(error);
            }
        };
        for session in peers.values().filter_map(|peer| peer.channels.session) {
            let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
        }
        result
    }

    fn send_vmc_init_request(&self, state: &VmcSharedState) {
        let mut req = Vec::with_capacity(32);
        if encode_vmc_init_request(&mut req).is_ok() {
            match self.socket.send_to(&req, self.output) {
                Ok(_) => state.clear_output_error(),
                Err(error) if transient(&error) => {}
                Err(error) => state.record_output_error(error.to_string()),
            }
        }
    }

    fn poll_incoming(
        &self,
        rx: &mut [u8],
        peers: &mut HashMap<SocketAddr, VmcPeer>,
        core: &CoreHandle,
        state: &VmcSharedState,
        ingress: &IngressPort,
    ) -> io::Result<bool> {
        match self.socket.recv_from(rx) {
            Ok((len, address)) => {
                let at = ingress.now();
                if let Ok(packet) = osc::decode(&rx[..len]) {
                    state.record_input(at);
                    let vmc_scale = self.vrm.as_deref().map_or(1.0, |vrm| {
                        vmc_input_scale(core.user_eye_height(), Some(vrm))
                    });
                    let peer = peers.entry(address).or_insert_with(|| VmcPeer::new(at));
                    if peer.ingest(at, &packet, ingress, vmc_scale).is_err() {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Err(error) if transient(&error) || error.kind() == io::ErrorKind::ConnectionReset => {
                Ok(true)
            }
            Err(error) => Err(error),
        }
    }

    fn send_latest_frame(
        &self,
        core: &CoreHandle,
        state: &VmcSharedState,
        topology: &BridgeTopology,
        now: CaptureTime,
        last_pose_seq: &mut u64,
        tx: &mut Vec<u8>,
    ) -> io::Result<()> {
        // Never hold a pose pin during encoding or I/O.
        let Some(frame) = core.with_latest_pose(|frame| {
            let frame = frame?;
            if frame.sequence == *last_pose_seq
                || frame.topology_revision != topology.topology_revision
            {
                return None;
            }
            Some(*frame)
        }) else {
            return Ok(());
        };
        *last_pose_seq = frame.sequence;
        tx.clear();
        encode_vmc(
            &frame,
            topology,
            self.mirror_tracking,
            self.fixed_hip_height,
            self.vrm.as_deref(),
            core.user_eye_height(),
            0.0,
            tx,
        )
        .map_err(io::Error::other)?;
        if !tx.is_empty() {
            match self.socket.send_to(tx, self.output) {
                Ok(_) => {
                    state.record_frame_sent(now);
                    state.clear_output_error();
                }
                Err(error) if transient(&error) => {}
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                    state.record_output_error(error.to_string());
                }
                Err(error) => {
                    state.record_output_error(error.to_string());
                    return Err(error);
                }
            }
        }
        Ok(())
    }
}

fn visit_messages<'a>(packet: &'a OscPacket, visit: &mut impl FnMut(&'a OscMessage)) {
    match packet {
        OscPacket::Message(message) => visit(message),
        OscPacket::Bundle(bundle) => {
            for element in &bundle.contents {
                visit_messages(element, visit);
            }
        }
    }
}

fn prune_stale_peers(
    peers: &mut HashMap<SocketAddr, VmcPeer>,
    ingress: &IngressPort,
    now: CaptureTime,
) {
    peers.retain(|_, peer| {
        if now
            .0
            .checked_since(peer.channels.last_seen.0)
            .is_some_and(|age| age >= SOURCE_TIMEOUT)
        {
            if let Some(session) = peer.channels.session {
                let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
            }
            false
        } else {
            true
        }
    });
}

struct VmcPeer {
    frame: VmcFrame,
    channels: VmcPeerChannels,
}

struct VmcPeerChannels {
    last_seen: CaptureTime,
    session: Option<SessionId>,
    bone_channels: [Option<LiveChannel>; BONE_COUNT],
    names: HashMap<Box<str>, LiveChannel>,
}

impl VmcPeer {
    fn new(at: CaptureTime) -> Self {
        Self {
            frame: VmcFrame::new(),
            channels: VmcPeerChannels {
                last_seen: at,
                session: None,
                bone_channels: [None; BONE_COUNT],
                names: HashMap::new(),
            },
        }
    }

    fn ingest(
        &mut self,
        at: CaptureTime,
        packet: &OscPacket,
        ingress: &IngressPort,
        vmc_scale: f32,
    ) -> Result<(), IngressError> {
        // Only accepted transforms keep this sender's session alive.
        let mut touched = false;
        visit_messages(packet, &mut |message| {
            if let Some(message) = VmcMessage::from_osc(message) {
                self.frame.update(message);
                touched = true;
            }
        });
        if touched {
            for (bone, transform) in self.frame.world_bones(vmc_scale) {
                for &part in bone.body_parts() {
                    let channel = self.channels.bone_channel(ingress, part)?;
                    self.channels.push_pose(ingress, at, channel, transform)?;
                }
            }
            for (name, device) in self.frame.trackers() {
                let role = (device.kind == VmcDeviceKind::Hmd).then_some(Bone::Head);
                self.channels.push_tracker(
                    ingress,
                    at,
                    name,
                    role,
                    device.scaled_transform(vmc_scale),
                )?;
            }
        }
        Ok(())
    }
}

impl VmcPeerChannels {
    fn bone_channel(
        &mut self,
        ingress: &IngressPort,
        bone: Bone,
    ) -> Result<LiveChannel, IngressError> {
        if let Some(channel) = self.bone_channels[bone.index()] {
            return Ok(channel);
        }
        let channel = self.register_channel(
            ingress,
            bone.index() as u16,
            format!("{bone:?}").into(),
            Some(bone),
        )?;
        self.bone_channels[bone.index()] = Some(channel);
        Ok(channel)
    }

    fn push_tracker(
        &mut self,
        ingress: &IngressPort,
        at: CaptureTime,
        name: &str,
        role: Option<Bone>,
        transform: VmcTransform,
    ) -> Result<(), IngressError> {
        let channel = if let Some(&channel) = self.names.get(name) {
            channel
        } else {
            let Ok(index) = u16::try_from(BONE_COUNT + self.names.len()) else {
                return Ok(());
            };
            let channel = self.register_channel(ingress, index, name.into(), role)?;
            self.names.insert(name.into(), channel);
            channel
        };
        self.push_pose(ingress, at, channel, transform)
    }

    fn register_channel(
        &mut self,
        ingress: &IngressPort,
        index: u16,
        name: Box<str>,
        role: Option<Bone>,
    ) -> Result<LiveChannel, IngressError> {
        let session = if let Some(session) = self.session {
            session
        } else {
            let session = ingress.open_session()?;
            self.session = Some(session);
            session
        };
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(index),
        };
        ingress.push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::Vmc,
                name,
            },
            meta: TrackerHardwareMeta {
                intended_role: role,
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        })?;
        Ok(channel)
    }

    fn push_pose(
        &mut self,
        ingress: &IngressPort,
        at: CaptureTime,
        channel: LiveChannel,
        transform: VmcTransform,
    ) -> Result<(), IngressError> {
        self.last_seen = at;
        let [x, y, z] = transform.position.0;
        match ingress.try_push_sample(
            channel,
            RawSample {
                captured_at: at,
                pose_time: PoseTime(at.0),
                rotation: Some(RawRotation::from_wire_xyzw(transform.rotation.xyzw())),
                position: Some(Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        ) {
            Err(IngressError::QueueFull) => Ok(()),
            result => result,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use dangofbt_protocol::osc::OscBundle;

    use super::*;

    #[test]
    fn visit_messages_traverses_standalone_and_nested_bundles_in_order() {
        let msg = |addr: &str| {
            OscPacket::Message(OscMessage {
                address: addr.into(),
                args: Vec::new(),
            })
        };
        let mut standalone = Vec::new();
        let req = msg("/VMC/Ext/Req");
        visit_messages(&req, &mut |m| {
            standalone.push(m.address.as_str());
        });
        assert_eq!(standalone, vec!["/VMC/Ext/Req"]);

        let nested = OscPacket::Bundle(OscBundle {
            timetag: 1,
            contents: vec![
                msg("/VMC/Ext/Root/Pos"),
                OscPacket::Bundle(OscBundle {
                    timetag: 1,
                    contents: vec![msg("/VMC/Ext/Bone/Pos"), msg("/VMC/Ext/Tra/Pos")],
                }),
                msg("/VMC/Ext/OK"),
            ],
        });
        let mut visited = Vec::new();
        visit_messages(&nested, &mut |m| visited.push(m.address.as_str()));
        assert_eq!(
            visited,
            vec![
                "/VMC/Ext/Root/Pos",
                "/VMC/Ext/Bone/Pos",
                "/VMC/Ext/Tra/Pos",
                "/VMC/Ext/OK",
            ]
        );
    }

    #[test]
    fn bind_uses_ephemeral_loopback_port() {
        let input: SocketAddr = (Ipv4Addr::LOCALHOST, 0).into();
        let output: SocketAddr = (Ipv4Addr::LOCALHOST, 39539).into();
        let bridge = VmcPoseBridge::bind(input, output, VmcPoseConfig::default()).unwrap();
        let bound = bridge.local_addr().unwrap();
        assert_eq!(bound.ip(), Ipv4Addr::LOCALHOST);
        assert_ne!(bound.port(), 0);
    }
}
