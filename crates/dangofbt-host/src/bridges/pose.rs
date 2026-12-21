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
use dangofbt_protocol::osc::{self, OscPacket, vrchat};
use dangofbt_protocol::vmc::{VmcDeviceKind, VmcFrame, VmcMessage, VmcTransform, VrmOffsets};
use dangofbt_state::{BridgeTopology, OscBridgeMode, ResetFeedbackKind};

use super::osc::{VrchatOscSharedState, vrchat_pose, walk_messages};
use super::vmc::{encode_vmc, encode_vmc_init_request, vmc_input_scale};
use crate::runtime::Control;
use crate::udp_server::transient;
use crate::{EngineHandle, IngressError, IngressPort, TopologyUpdate};

const BRIDGE_INTERVAL: Duration = Duration::from_millis(16);
const SOURCE_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) fn pose_origin(mode: OscBridgeMode) -> TransportOrigin {
    match mode {
        OscBridgeMode::VrChat { .. } => TransportOrigin::VrChatOsc,
        OscBridgeMode::Vmc { .. } => TransportOrigin::Vmc,
    }
}

pub(crate) fn pose_thread_name(mode: OscBridgeMode) -> &'static str {
    match mode {
        OscBridgeMode::VrChat { .. } => "dangofbt-vrchat-osc",
        OscBridgeMode::Vmc { .. } => "dangofbt-vmc",
    }
}

pub(crate) struct PoseBridge {
    protocol: OscBridgeMode,
    socket: UdpSocket,
    output: SocketAddr,
    vrm: Option<Arc<VrmOffsets>>,
}

impl PoseBridge {
    pub(crate) fn bind(
        protocol: OscBridgeMode,
        input: SocketAddr,
        output: SocketAddr,
        vrm: Option<Arc<VrmOffsets>>,
    ) -> io::Result<Self> {
        let socket = UdpSocket::bind(input)?;
        socket.set_read_timeout(Some(BRIDGE_INTERVAL))?;
        Ok(Self {
            protocol,
            socket,
            output,
            vrm,
        })
    }

    pub(crate) fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub(crate) fn run(
        self,
        engine: &EngineHandle,
        ingress: IngressPort,
        control: &Control,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let mut peers = HashMap::new();
        let mut rx = vec![0; 65_536];
        if matches!(
            self.protocol,
            OscBridgeMode::VrChat {
                tracking: false,
                ..
            }
        ) {
            while !control.is_stopping() && !stop.load(Ordering::Relaxed) {
                self.poll_incoming(&mut rx, &mut peers, engine, &ingress)?;
            }
            return Ok(());
        }
        let (mut topology, mut updates) = engine.subscribe_topology();
        let mut last_pose = (0, None);
        let mut last_reset_seq = engine
            .overview_snapshot()
            .last_reset
            .map_or(0, |reset| reset.seq);
        let mut next_send = Instant::now();
        let mut read_timeout = BRIDGE_INTERVAL;
        let mut tx = Vec::with_capacity(8192);
        if matches!(self.protocol, OscBridgeMode::Vmc { .. }) {
            self.send_vmc_init_request(engine);
        }
        let result = loop {
            if control.is_stopping() || stop.load(Ordering::Relaxed) {
                break Ok(());
            }
            match self.poll_incoming(&mut rx, &mut peers, engine, &ingress) {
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
            let active_target = match self.protocol {
                OscBridgeMode::VrChat { oscquery: true, .. } => engine.vrchat_osc_output(),
                _ => Some(self.output),
            };
            self.maybe_send_vrchat_reset_align(engine, active_target, &mut last_reset_seq, &mut tx);
            if let Err(error) = self.send_latest_frame(
                engine,
                &topology,
                active_target,
                now,
                &mut last_pose,
                &mut tx,
            ) {
                break Err(error);
            }
        };
        for session in peers.values().filter_map(|peer| peer.session) {
            let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
        }
        result
    }

    fn send_vmc_init_request(&self, engine: &EngineHandle) {
        let mut req = Vec::with_capacity(32);
        if encode_vmc_init_request(&mut req).is_ok() {
            match self.socket.send_to(&req, self.output) {
                Ok(_) => engine.clear_vmc_output_error(),
                Err(error) if transient(&error) => {}
                Err(error) => engine.record_vmc_output_error(error.to_string()),
            }
        }
    }

    fn poll_incoming(
        &self,
        rx: &mut [u8],
        peers: &mut HashMap<SocketAddr, PosePeer>,
        engine: &EngineHandle,
        ingress: &IngressPort,
    ) -> io::Result<bool> {
        match self.socket.recv_from(rx) {
            Ok((len, address)) => {
                let at = ingress.now();
                if let Ok(packet) = osc::decode(&rx[..len]) {
                    let vmc_scale = match self.protocol {
                        OscBridgeMode::VrChat {
                            avatar_info,
                            tracking,
                            ..
                        } => {
                            engine.record_vrc_osc_input(at);
                            if avatar_info {
                                engine.vrc_osc().ingest_avatar(
                                    address,
                                    &packet,
                                    VrchatOscSharedState::stamp_ms(at),
                                );
                            }
                            if !tracking {
                                return Ok(true);
                            }
                            1.0
                        }
                        OscBridgeMode::Vmc { .. } => {
                            engine.record_vmc_input(at);
                            let user_height = engine.persistent_snapshot().user().user_height;
                            vmc_input_scale(user_height, self.vrm.as_deref())
                        }
                    };
                    let peer = peers
                        .entry(address)
                        .or_insert_with(|| PosePeer::new(self.protocol, at));
                    match peer.ingest(at, &packet, ingress, vmc_scale) {
                        Ok(saw_tracking) => {
                            if saw_tracking && matches!(self.protocol, OscBridgeMode::VrChat { .. })
                            {
                                engine.record_vrc_osc_tracking(at);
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
        engine: &EngineHandle,
        active_target: Option<SocketAddr>,
        last_reset_seq: &mut u64,
        tx: &mut Vec<u8>,
    ) {
        if matches!(self.protocol, OscBridgeMode::VrChat { .. })
            && let Some(reset) = engine.overview_snapshot().last_reset
            && reset.seq != *last_reset_seq
        {
            *last_reset_seq = reset.seq;
            if matches!(reset.kind, ResetFeedbackKind::Full | ResetFeedbackKind::Yaw)
                && let Some(target) = active_target
                && let Some(head_rot) = engine.with_latest_pose(|frame| {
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
        engine: &EngineHandle,
        topology: &BridgeTopology,
        active_target: Option<SocketAddr>,
        now: CaptureTime,
        last_pose: &mut (u64, Option<super::GameRouting>),
        tx: &mut Vec<u8>,
    ) -> io::Result<()> {
        let Some(target) = active_target else {
            return Ok(());
        };
        // Serialize sampling with driver mapping, but never hold a pose pin during IK or I/O.
        let stage = |game: Option<super::GameRouting>| {
            engine.with_latest_pose_and_fallback(|entry| {
                let (frame, meta) = entry?;
                if (frame.sequence, game) == *last_pose
                    || frame.topology_revision != topology.topology_revision
                {
                    return None;
                }
                Some((*frame, game.map(|game| game.frame_key(frame, meta))))
            })
        };
        let trial_for = |profile| {
            engine
                .vrc_osc()
                .binding_trial
                .as_ref()
                .filter(|(epoch, _)| *epoch == profile)
                .map(|(_, trial)| trial)
        };
        let staged = match self.protocol {
            OscBridgeMode::VrChat { .. } => engine.vrc_osc().with_game(|state, _| {
                let game = state.effective();
                let (mut frame, key) = stage(Some(game))?;
                if trial_for(frame.profile_epoch).is_none()
                    && let Some(key) = key
                {
                    state.map_frame(
                        &mut frame,
                        &topology.active_routes,
                        RoutingOutput::VrChat,
                        key,
                    );
                }
                Some((frame, Some(game)))
            }),
            OscBridgeMode::Vmc { .. } => stage(None).map(|(frame, _)| (frame, None)),
        };
        let Some((frame, game)) = staged else {
            return Ok(());
        };
        *last_pose = (frame.sequence, game);
        tx.clear();
        let trial_sample = match self.protocol {
            OscBridgeMode::VrChat { .. } => {
                if let Some(trial) = trial_for(frame.profile_epoch) {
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
                }
            }
            OscBridgeMode::Vmc {
                mirror_tracking,
                fixed_hip_height,
            } => {
                encode_vmc(
                    &frame,
                    topology,
                    mirror_tracking,
                    fixed_hip_height,
                    self.vrm.as_deref(),
                    engine.persistent_snapshot().user().user_height,
                    0.0,
                    tx,
                )
                .map_err(io::Error::other)?;
                None
            }
        };
        if !tx.is_empty() {
            match self.socket.send_to(tx, target) {
                Ok(_) => match self.protocol {
                    OscBridgeMode::VrChat { .. } => {
                        if let Some((trial, sample)) = trial_sample {
                            trial.sent(sample, engine.now_ms(), target);
                        }
                        engine.record_vrc_osc_frame_sent(now);
                    }
                    OscBridgeMode::Vmc { .. } => {
                        engine.record_vmc_frame_sent(now);
                        engine.clear_vmc_output_error();
                    }
                },
                Err(error) if transient(&error) => {}
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                    if matches!(self.protocol, OscBridgeMode::Vmc { .. }) {
                        engine.record_vmc_output_error(error.to_string());
                    }
                }
                Err(error) => {
                    if matches!(self.protocol, OscBridgeMode::Vmc { .. }) {
                        engine.record_vmc_output_error(error.to_string());
                    }
                    return Err(error);
                }
            }
        }
        Ok(())
    }
}

pub(super) fn encode_vrchat(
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
    peers: &mut HashMap<SocketAddr, PosePeer>,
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

struct PosePeer {
    protocol: OscBridgeMode,
    last_seen: CaptureTime,
    session: Option<SessionId>,
    bone_channels: [Option<LiveChannel>; BONE_COUNT],
    names: HashMap<Box<str>, LiveChannel>,
    vmc: Option<VmcFrame>,
}

impl PosePeer {
    fn new(protocol: OscBridgeMode, at: CaptureTime) -> Self {
        Self {
            protocol,
            last_seen: at,
            session: None,
            bone_channels: [None; BONE_COUNT],
            names: HashMap::new(),
            vmc: matches!(protocol, OscBridgeMode::Vmc { .. }).then(VmcFrame::new),
        }
    }

    fn ingest(
        &mut self,
        at: CaptureTime,
        packet: &OscPacket,
        ingress: &IngressPort,
        vmc_scale: f32,
    ) -> Result<bool, IngressError> {
        match self.protocol {
            OscBridgeMode::VrChat { .. } => {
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
            OscBridgeMode::Vmc { .. } => {
                let Some(mut frame) = self.vmc.take() else {
                    return Ok(false);
                };
                // Only accepted transforms keep this sender's session alive.
                let mut touched = false;
                walk_messages(packet, &mut |message| {
                    if let Some(message) = VmcMessage::from_osc(message) {
                        frame.update(message);
                        touched = true;
                    }
                    Ok(())
                })?;
                if touched {
                    for (bone, transform) in frame.world_bones(vmc_scale) {
                        for &part in bone.body_parts() {
                            let channel = self.bone_channel(ingress, part)?;
                            let [x, y, z] = transform.position.0;
                            self.push_pose(
                                ingress,
                                at,
                                channel,
                                Point::new(x, y, z),
                                Some(transform.rotation),
                            )?;
                        }
                    }
                    for (name, device) in frame.trackers() {
                        let role = (device.kind == VmcDeviceKind::Hmd).then_some(Bone::Head);
                        self.vmc_sample(
                            ingress,
                            at,
                            name,
                            role,
                            device.scaled_transform(vmc_scale),
                        )?;
                    }
                }
                self.vmc = Some(frame);
                Ok(touched)
            }
        }
    }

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

    fn vmc_sample(
        &mut self,
        ingress: &IngressPort,
        at: CaptureTime,
        name: &str,
        role: Option<Bone>,
        transform: VmcTransform,
    ) -> Result<(), IngressError> {
        let [x, y, z] = transform.position.0;
        self.sample(
            ingress,
            at,
            name,
            role,
            Point::new(x, y, z),
            Some(transform.rotation),
        )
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
                origin: match self.protocol {
                    OscBridgeMode::VrChat { .. } => EphemeralOrigin::VrChatOsc,
                    OscBridgeMode::Vmc { .. } => EphemeralOrigin::Vmc,
                },
                name,
            },
            meta: TrackerHardwareMeta {
                intended_role: role,
                intended_bone_offset: (matches!(self.protocol, OscBridgeMode::VrChat { .. })
                    && role == Some(Bone::Head))
                .then_some([0.0, 0.0, 0.1]),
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
