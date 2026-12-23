//! VRChat OSC UDP pose ingress and tracker egress bridge.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneState, CaptureTime, ChannelIndex, EphemeralOrigin,
    IngressEvent, LiveChannel, Point, PoseFrame, PoseTime, ROUTE_VRCHAT, RawRotation, RawSample,
    Rotation, RoutingOutput, SessionId, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
    WorldSpace,
};
use dangofbt_host_core::{
    Control, CoreHandle, GameRouting, IngressError, IngressPort, TopologyUpdate, stamp_ms,
    transient,
};
use dangofbt_protocol::osc::{self, OscPacket, vrchat};
use dangofbt_state::{BridgeTopology, ResetFeedbackKind};

use crate::osc::{VrchatOscSharedState, vrchat_pose, walk_messages};

/// Worker thread name for the VRChat OSC UDP pose bridge.
pub const VRCHAT_OSC_THREAD_NAME: &str = "dangofbt-vrchat-osc";
/// Transport origin tagged on VRChat OSC pose ingress ports.
pub const VRCHAT_OSC_ORIGIN: TransportOrigin = TransportOrigin::VrChatOsc;

const BRIDGE_INTERVAL: Duration = Duration::from_millis(16);
const SOURCE_TIMEOUT: Duration = Duration::from_secs(5);

/// Operating options for a [`VrchatOscPoseBridge`] and its paired [`crate::OscQuery`] listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VrchatOscBridgeConfig {
    pub oscquery: bool,
    pub avatar_info: bool,
    pub tracking: bool,
}

/// Bound VRChat OSC UDP listener and tracker output loop.
#[derive(Debug)]
pub struct VrchatOscPoseBridge {
    config: VrchatOscBridgeConfig,
    socket: UdpSocket,
    output: SocketAddr,
    shared: Arc<VrchatOscSharedState>,
}

impl VrchatOscPoseBridge {
    /// Binds a VRChat OSC UDP socket on `input` with fallback destination `output`.
    pub fn bind(
        config: VrchatOscBridgeConfig,
        input: SocketAddr,
        output: SocketAddr,
        shared: Arc<VrchatOscSharedState>,
    ) -> io::Result<Self> {
        let socket = UdpSocket::bind(input)?;
        socket.set_read_timeout(Some(BRIDGE_INTERVAL))?;
        Ok(Self {
            config,
            socket,
            output,
            shared,
        })
    }

    /// Returns the local UDP address bound by this bridge.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Runs the VRChat OSC receive/send loop until `control` or `stop` signals shutdown.
    pub fn run(
        self,
        core: &CoreHandle,
        ingress: IngressPort,
        control: &Control,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let mut peers = HashMap::new();
        let mut rx = vec![0; 65_536];
        if !self.config.tracking {
            while !control.is_stopping() && !stop.load(Ordering::Relaxed) {
                self.poll_incoming(&mut rx, &mut peers, &ingress)?;
            }
            return Ok(());
        }
        let (mut topology, mut updates) = core.subscribe_topology();
        let mut last_pose = (0, None);
        let mut last_reset_seq = core
            .overview_snapshot()
            .last_reset
            .map_or(0, |reset| reset.seq);
        let mut next_send = Instant::now();
        let mut read_timeout = BRIDGE_INTERVAL;
        let mut tx = Vec::with_capacity(8192);
        let result = loop {
            if control.is_stopping() || stop.load(Ordering::Relaxed) {
                break Ok(());
            }
            match self.poll_incoming(&mut rx, &mut peers, &ingress) {
                Ok(true) => {}
                Ok(false) => break Ok(()),
                Err(error) => break Err(error),
            }
            // A wrist packet just before the deadline must not postpone output by another 16 ms.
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
            let active_target = if self.config.oscquery {
                self.shared.active_output(core)
            } else {
                Some(self.output)
            };
            self.maybe_send_vrchat_reset_align(core, active_target, &mut last_reset_seq, &mut tx);
            if let Err(error) =
                self.send_latest_frame(core, &topology, active_target, now, &mut last_pose, &mut tx)
            {
                break Err(error);
            }
        };
        for session in peers.values().filter_map(|peer| peer.session) {
            let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
        }
        result
    }

    fn poll_incoming(
        &self,
        rx: &mut [u8],
        peers: &mut HashMap<SocketAddr, VrchatPeer>,
        ingress: &IngressPort,
    ) -> io::Result<bool> {
        match self.socket.recv_from(rx) {
            Ok((len, address)) => {
                let at = ingress.now();
                if let Ok(packet) = osc::decode(&rx[..len]) {
                    self.shared.record_input(at);
                    if self.config.avatar_info {
                        self.shared.ingest_avatar(address, &packet, stamp_ms(at));
                    }
                    if !self.config.tracking {
                        return Ok(true);
                    }
                    let peer = peers.entry(address).or_insert_with(|| VrchatPeer::new(at));
                    match peer.ingest(at, &packet, ingress) {
                        Ok(saw_tracking) => {
                            if saw_tracking {
                                self.shared.record_tracking(at);
                            }
                        }
                        Err(_) => return Ok(false),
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

    fn maybe_send_vrchat_reset_align(
        &self,
        core: &CoreHandle,
        active_target: Option<SocketAddr>,
        last_reset_seq: &mut u64,
        tx: &mut Vec<u8>,
    ) {
        if let Some(reset) = core.overview_snapshot().last_reset
            && reset.seq != *last_reset_seq
        {
            *last_reset_seq = reset.seq;
            if matches!(reset.kind, ResetFeedbackKind::Full | ResetFeedbackKind::Yaw)
                && let Some(target) = active_target
                && let Some(head_rot) = core.with_latest_pose(|frame| {
                    frame.map(|frame| frame.bones[Bone::Head.index()].rotation)
                })
            {
                tx.clear();
                let msg = vrchat::head_yaw_align(head_rot);
                if osc::encode(&OscPacket::Message(msg), tx).is_ok() {
                    let _ = self.socket.send_to(tx, target);
                }
            }
        }
    }

    fn send_latest_frame(
        &self,
        core: &CoreHandle,
        topology: &BridgeTopology,
        active_target: Option<SocketAddr>,
        now: CaptureTime,
        last_pose: &mut (u64, Option<GameRouting>),
        tx: &mut Vec<u8>,
    ) -> io::Result<()> {
        let Some(target) = active_target else {
            return Ok(());
        };
        // Serialize sampling with driver mapping, but never hold a pose pin during IK or I/O.
        let trial_for = |profile| {
            self.shared
                .binding_trial
                .as_ref()
                .filter(|(epoch, _)| *epoch == profile)
                .map(|(_, trial)| trial)
        };
        let staged = {
            let mut state = core
                .game_routing()
                .lock()
                .expect("game routing lock poisoned");
            let game = state.effective();
            core.with_latest_pose_and_fallback(|entry| {
                let (frame, meta) = entry?;
                if (frame.sequence, Some(game)) == *last_pose
                    || frame.topology_revision != topology.topology_revision
                {
                    return None;
                }
                Some((*frame, game.frame_key(frame, meta)))
            })
            .map(|(mut frame, key)| {
                if trial_for(frame.profile_epoch).is_none() {
                    state.map_frame(
                        &mut frame,
                        &topology.active_routes,
                        RoutingOutput::VrChat,
                        key,
                    );
                }
                (frame, game)
            })
        };
        let Some((frame, game)) = staged else {
            return Ok(());
        };
        *last_pose = (frame.sequence, Some(game));
        tx.clear();
        let trial_sample = if let Some(trial) = trial_for(frame.profile_epoch) {
            let sample = trial.encode(&frame, &topology.active_routes, tx)?;
            Some((trial, sample))
        } else {
            encode_vrchat(
                &frame,
                &topology.active_routes,
                true,
                |_, bone| bone.tail,
                tx,
            )?;
            None
        };
        if !tx.is_empty() {
            match self.socket.send_to(tx, target) {
                Ok(_) => {
                    if let Some((trial, sample)) = trial_sample {
                        trial.sent(sample, core.now_ms(), target);
                    }
                    self.shared.record_frame_sent(now);
                }
                Err(error) if transient(&error) => {}
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

/// Encodes one VRChat OSC tracking bundle into `out` for all bones routed to VRChat.
pub fn encode_vrchat(
    frame: &PoseFrame,
    routes: &[u8; BONE_COUNT],
    send_head_position: bool,
    position_for: impl FnMut(usize, &BoneState) -> Point<WorldSpace>,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    let routed = |bone: Bone| routes[bone.index()] & ROUTE_VRCHAT != 0;
    if let Some(bundle) = vrchat::tracking_bundle(
        |bone| {
            let available = match bone {
                Bone::Neck => send_head_position,
                _ if bone.region() == BoneRegion::Toes => routed(bone),
                _ => true,
            };
            available.then_some(&frame.bones[bone.index()])
        },
        routed,
        position_for,
    ) {
        osc::encode(&OscPacket::Bundle(bundle), out).map_err(io::Error::other)?;
    }
    Ok(())
}

fn prune_stale_peers(
    peers: &mut HashMap<SocketAddr, VrchatPeer>,
    ingress: &IngressPort,
    now: CaptureTime,
) {
    peers.retain(|_, peer| {
        if now
            .0
            .checked_since(peer.last_seen.0)
            .is_some_and(|age| age >= SOURCE_TIMEOUT)
        {
            if let Some(session) = peer.session {
                let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
            }
            false
        } else {
            true
        }
    });
}

struct VrchatPeer {
    last_seen: CaptureTime,
    session: Option<SessionId>,
    names: HashMap<Box<str>, LiveChannel>,
}

impl VrchatPeer {
    fn new(at: CaptureTime) -> Self {
        Self {
            last_seen: at,
            session: None,
            names: HashMap::new(),
        }
    }

    fn ingest(
        &mut self,
        at: CaptureTime,
        packet: &OscPacket,
        ingress: &IngressPort,
    ) -> Result<bool, IngressError> {
        let mut saw_pose = false;
        walk_messages(packet, &mut |message| {
            if let Some((name, bone, position, rotation)) = vrchat_pose(message) {
                saw_pose = true;
                self.sample(ingress, at, name, Some(bone), position, rotation)?;
            }
            Ok(())
        })?;
        Ok(saw_pose)
    }

    fn sample(
        &mut self,
        ingress: &IngressPort,
        at: CaptureTime,
        name: &str,
        role: Option<Bone>,
        position: Point<WorldSpace>,
        rotation: Option<Rotation<WorldSpace, WorldSpace>>,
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
        self.push_pose(ingress, at, channel, position, rotation)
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
                origin: EphemeralOrigin::VrChatOsc,
                name,
            },
            meta: TrackerHardwareMeta {
                intended_role: role,
                intended_bone_offset: (role == Some(Bone::Head)).then_some([0.0, 0.0, 0.1]),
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
        position: Point<WorldSpace>,
        rotation: Option<Rotation<WorldSpace, WorldSpace>>,
    ) -> Result<(), IngressError> {
        self.last_seen = at;
        match ingress.try_push_sample(
            channel,
            RawSample {
                captured_at: at,
                pose_time: PoseTime(at.0),
                rotation: rotation.map(|value| RawRotation::from_wire_xyzw(value.xyzw())),
                position: Some(position),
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
    use dangofbt_domain::Vector;
    use dangofbt_protocol::osc::{self, OscArg, OscPacket, vrchat};

    use super::*;

    #[test]
    fn vrchat_reset_head_yaw_align_encodes_expected_message() {
        let head: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_axis_angle(Vector::<WorldSpace>::Y, std::f32::consts::FRAC_PI_2);
        let msg = vrchat::head_yaw_align(head);
        assert_eq!(msg.address, vrchat::HEAD_ROTATION_PATH);
        assert_eq!(msg.args.len(), 3);
        let mut bytes = Vec::new();
        osc::encode(&OscPacket::Message(msg), &mut bytes).unwrap();
        let OscPacket::Message(decoded) = osc::decode(&bytes).unwrap() else {
            panic!("expected OSC message");
        };
        assert_eq!(decoded.address, "/tracking/trackers/head/rotation");
        match decoded.args.as_slice() {
            [OscArg::Float(x), OscArg::Float(y), OscArg::Float(z)] => {
                assert!(x.abs() < 1e-3);
                assert!((y + 90.0).abs() < 1e-2);
                assert!(z.abs() < 1e-3);
            }
            other => panic!("unexpected args: {other:?}"),
        }
    }
}
