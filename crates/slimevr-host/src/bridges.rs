use std::collections::{HashMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use slimevr_domain::{
    BONE_COUNT, Bone, BoneRegion, CaptureTime, ChannelIndex, EphemeralOrigin, IngressEvent,
    LiveChannel, Point, PoseFrame, PoseTime, ROUTE_VMC, ROUTE_VRCHAT, RawRotation, RawSample,
    Rotation, SessionId, SkeletonProportions, TrackerHardwareMeta, TrackerIdentity,
    TransportOrigin, Vector, WorldSpace,
};
use slimevr_protocol::bvh::BvhWriter;
use slimevr_protocol::osc::{self, OscArg, OscBundle, OscMessage, OscPacket, vrchat};
use slimevr_protocol::vmc::{
    INIT_REQUEST_ADDRESS, UnityBone, VmcDeviceKind, VmcFrame, VmcMessage, VmcTransform, VrmOffsets,
};
use slimevr_state::{BridgeTopology, OscBridgeMode, ResetFeedbackKind};

use crate::runtime::{Control, DiscoveredOscQueryTarget};
use crate::server_logs::ServerLogBuffer;
use crate::udp_server::transient;
use crate::{EngineHandle, IngressError, IngressPort, TopologyUpdate};

#[cfg(windows)]
pub(super) use crate::windows_ipc::DesktopIpc;
#[cfg(unix)]
pub(super) use desktop_ipc::DesktopIpc;

const BRIDGE_INTERVAL: Duration = Duration::from_millis(16);
const SOURCE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_RECORDING_FRAMES: usize = 256;
pub(super) const MAX_HTTP_REQUEST: usize = 8192;
const REQUEST_DEADLINE: Duration = Duration::from_secs(2);
const TCP_POLL: Duration = Duration::from_millis(4);
const IPC_POLL: Duration = Duration::from_millis(4);
const IPC_IDLE_POLL: Duration = Duration::from_millis(50);
const TCP_IO_TIMEOUT: Duration = Duration::from_millis(20);

pub(super) fn bind_tcp(port: u16, loopback_only: bool) -> io::Result<TcpListener> {
    let host = if loopback_only {
        Ipv4Addr::LOCALHOST
    } else {
        Ipv4Addr::UNSPECIFIED
    };
    let listener = TcpListener::bind((host, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

pub(super) fn serve_tcp(
    listener: TcpListener,
    control: &Control,
    mut poll: impl FnMut() -> bool,
    serve: impl Fn(HttpConnection<'_>) + Sync,
) -> io::Result<()> {
    let stopping = AtomicBool::new(false);
    thread::scope(|scope| {
        let serve = &serve;
        let stopping = &stopping;
        let result = loop {
            if control.is_stopping() || !poll() {
                break Ok(());
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    if stream
                        .set_nonblocking(false)
                        .and_then(|()| stream.set_read_timeout(Some(TCP_IO_TIMEOUT)))
                        .and_then(|()| stream.set_write_timeout(Some(TCP_IO_TIMEOUT)))
                        .and_then(|()| stream.set_nodelay(true))
                        .is_err()
                    {
                        continue;
                    }
                    if let Err(error) = thread::Builder::new().spawn_scoped(scope, move || {
                        serve(HttpConnection {
                            stream: BufReader::new(stream),
                            control,
                            stopping,
                        });
                    }) {
                        break Err(error);
                    }
                }
                Err(error) if transient(&error) => thread::sleep(TCP_POLL),
                Err(error) => break Err(error),
            }
        };
        stopping.store(true, Ordering::Relaxed);
        result
    })
}

pub(super) struct HttpConnection<'a> {
    stream: BufReader<TcpStream>,
    control: &'a Control,
    stopping: &'a AtomicBool,
}

impl HttpConnection<'_> {
    fn check_stopping(&self) -> io::Result<()> {
        if self.control.is_stopping() || self.stopping.load(Ordering::Relaxed) {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "server stopping",
            ));
        }
        Ok(())
    }

    pub(super) fn local_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().local_addr()
    }

    pub(super) fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().peer_addr()
    }

    pub(super) fn read_request<'a>(
        &mut self,
        request: &'a mut [u8; MAX_HTTP_REQUEST],
    ) -> io::Result<&'a str> {
        let deadline = Instant::now() + REQUEST_DEADLINE;
        let mut filled = 0;
        loop {
            self.check_stopping()?;
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "HTTP request timed out",
                ));
            }
            let data = match self.stream.fill_buf() {
                Ok([]) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(data) => data,
                Err(error) if transient(&error) => continue,
                Err(error) => return Err(error),
            };
            let len = data.len().min(request.len() - filled);
            for (i, &byte) in data[..len].iter().enumerate() {
                request[filled] = byte;
                filled += 1;
                if byte == b'\n' && request[..filled].ends_with(b"\r\n\r\n") {
                    self.stream.consume(i + 1);
                    return str::from_utf8(&request[..filled]).map_err(io::Error::other);
                }
            }
            self.stream.consume(len);
            if filled == request.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HTTP header too large",
                ));
            }
        }
    }

    pub(super) fn read_exact(&mut self, mut bytes: &mut [u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            self.check_stopping()?;
            match self.stream.read(bytes) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(len) => bytes = &mut bytes[len..],
                Err(error) if transient(&error) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    pub(super) fn has_incoming(&mut self, timeout: Duration) -> io::Result<bool> {
        self.check_stopping()?;
        if !self.stream.buffer().is_empty() {
            return Ok(true);
        }
        let prev = self.stream.get_ref().read_timeout()?;
        self.stream.get_ref().set_read_timeout(Some(timeout))?;
        let result = match self.stream.fill_buf() {
            Ok([]) => Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(_) => Ok(true),
            Err(error) if transient(&error) => Ok(false),
            Err(error) => Err(error),
        };
        let _ = self.stream.get_ref().set_read_timeout(prev);
        result
    }

    pub(super) fn write_all(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            self.check_stopping()?;
            match self.stream.get_mut().write(bytes) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(len) => bytes = &bytes[len..],
                Err(error) if transient(&error) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

pub(super) fn pose_origin(mode: OscBridgeMode) -> TransportOrigin {
    match mode {
        OscBridgeMode::VrChat { .. } => TransportOrigin::VrChatOsc,
        OscBridgeMode::Vmc { .. } => TransportOrigin::Vmc,
    }
}

pub(super) fn pose_thread_name(mode: OscBridgeMode) -> &'static str {
    match mode {
        OscBridgeMode::VrChat { .. } => "slimevr-vrchat-osc",
        OscBridgeMode::Vmc { .. } => "slimevr-vmc",
    }
}

#[derive(Debug, Clone)]
struct DiscoveredTarget {
    id: String,
    name: String,
    addr: SocketAddr,
    last_seen_ms: u64,
}

#[derive(Debug, Default)]
struct DiscoveredTargetsState {
    auto_mode: bool,
    targets: Vec<DiscoveredTarget>,
    selected_target_id: Option<Box<str>>,
}

#[derive(Debug)]
pub(super) struct VrchatOscSharedState {
    pub(super) listening_port: AtomicU16,
    pub(super) input_error: Mutex<Option<Box<str>>>,
    pub(super) output_target: Mutex<Option<(SocketAddr, bool)>>,
    discovered: Mutex<DiscoveredTargetsState>,
    mdns_available: AtomicBool,
    pub(super) last_input_ms: AtomicU64,
    pub(super) last_tracking_ms: AtomicU64,
    pub(super) last_frame_sent_ms: AtomicU64,
}

impl Default for VrchatOscSharedState {
    fn default() -> Self {
        Self {
            listening_port: AtomicU16::new(0),
            input_error: Mutex::new(None),
            output_target: Mutex::new(None),
            discovered: Mutex::new(DiscoveredTargetsState::default()),
            mdns_available: AtomicBool::new(true),
            last_input_ms: AtomicU64::new(0),
            last_tracking_ms: AtomicU64::new(0),
            last_frame_sent_ms: AtomicU64::new(0),
        }
    }
}

impl VrchatOscSharedState {
    pub(super) fn reset(&self) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = None;
        *self
            .output_target
            .lock()
            .expect("vrc osc target lock poisoned") = None;
        {
            let mut discovered = self
                .discovered
                .lock()
                .expect("vrc osc discovered lock poisoned");
            discovered.auto_mode = false;
            discovered.targets.clear();
            discovered.selected_target_id = None;
        }
        self.mdns_available.store(true, Ordering::Relaxed);
        self.last_input_ms.store(0, Ordering::Relaxed);
        self.last_tracking_ms.store(0, Ordering::Relaxed);
        self.last_frame_sent_ms.store(0, Ordering::Relaxed);
    }

    pub(super) fn set_mdns_available(&self, available: bool) {
        self.mdns_available.store(available, Ordering::Relaxed);
    }

    pub(super) fn mdns_available(&self) -> bool {
        self.mdns_available.load(Ordering::Relaxed)
    }

    pub(super) fn set_started(&self, port_in: u16, output: SocketAddr, auto_source: bool) {
        self.listening_port.store(port_in, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = None;
        *self
            .output_target
            .lock()
            .expect("vrc osc target lock poisoned") = Some((output, auto_source));
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        discovered.auto_mode = auto_source;
        if !auto_source {
            discovered.targets.clear();
            discovered.selected_target_id = None;
        }
    }

    pub(super) fn set_bind_error(&self, err: String) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .output_target
            .lock()
            .expect("vrc osc target lock poisoned") = None;
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = Some(err.into_boxed_str());
    }

    pub(super) fn effective_output(&self) -> Option<(SocketAddr, bool)> {
        let configured = *self
            .output_target
            .lock()
            .expect("vrc osc target lock poisoned");
        let discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        if discovered.auto_mode {
            return discovered
                .selected_target_id
                .as_deref()
                .and_then(|selected_id| {
                    discovered
                        .targets
                        .iter()
                        .find(|target| target.id.eq_ignore_ascii_case(selected_id))
                })
                .map(|target| (target.addr, true));
        }
        configured
    }

    pub(super) fn current_output(&self) -> Option<SocketAddr> {
        self.effective_output().map(|(addr, _)| addr)
    }

    /// Upserts a discovered target and returns `true` when it is newly added.
    pub(super) fn upsert_discovered_target(
        &self,
        id: String,
        name: String,
        addr: SocketAddr,
        now_ms: u64,
    ) -> bool {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let is_new = if let Some(existing) = discovered
            .targets
            .iter_mut()
            .find(|target| target.id.eq_ignore_ascii_case(&id))
        {
            existing.name = name;
            existing.addr = addr;
            existing.last_seen_ms = now_ms;
            false
        } else {
            discovered.targets.push(DiscoveredTarget {
                id,
                name,
                addr,
                last_seen_ms: now_ms,
            });
            discovered
                .targets
                .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
            true
        };
        Self::ensure_valid_selection(&mut discovered);
        is_new
    }

    pub(super) fn remove_discovered_target(&self, id: &str) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let before = discovered.targets.len();
        discovered
            .targets
            .retain(|target| !target.id.eq_ignore_ascii_case(id));
        if discovered.targets.len() != before {
            Self::ensure_valid_selection(&mut discovered);
        }
    }

    pub(super) fn prune_discovered_targets(&self, now_ms: u64, ttl_ms: u64) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let before = discovered.targets.len();
        discovered
            .targets
            .retain(|target| now_ms.saturating_sub(target.last_seen_ms) <= ttl_ms);
        if discovered.targets.len() != before {
            Self::ensure_valid_selection(&mut discovered);
        }
    }

    pub(super) fn select_target(&self, id: &str) -> Result<SocketAddr, String> {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let Some(target) = discovered
            .targets
            .iter()
            .find(|target| target.id.eq_ignore_ascii_case(id))
            .cloned()
        else {
            return Err(format!("unknown OSCQuery target: {id}"));
        };
        discovered.selected_target_id = Some(target.id.into_boxed_str());
        Ok(target.addr)
    }

    pub(super) fn snapshot_discovered_targets(&self) -> Vec<DiscoveredOscQueryTarget> {
        let discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let selected_id = discovered.selected_target_id.as_deref();
        discovered
            .targets
            .iter()
            .map(|target| DiscoveredOscQueryTarget {
                id: target.id.clone(),
                name: target.name.clone(),
                address: target.addr.ip().to_string(),
                port: target.addr.port(),
                selected: selected_id.is_some_and(|sel| target.id.eq_ignore_ascii_case(sel)),
            })
            .collect()
    }

    fn ensure_valid_selection(discovered: &mut DiscoveredTargetsState) {
        let still_exists = discovered.selected_target_id.as_deref().is_some_and(|sel| {
            discovered
                .targets
                .iter()
                .any(|target| target.id.eq_ignore_ascii_case(sel))
        });
        if !still_exists {
            discovered.selected_target_id = discovered
                .targets
                .first()
                .map(|target| target.id.as_str().into());
        }
    }

    #[inline]
    fn stamp_ms(at: CaptureTime) -> u64 {
        (at.0.as_duration().as_millis() as u64).max(1)
    }

    #[inline]
    pub(super) fn record_input(&self, at: CaptureTime) {
        self.last_input_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(super) fn record_tracking(&self, at: CaptureTime) {
        self.last_tracking_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(super) fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) enum VmcVrmStatus {
    #[default]
    None,
    Loaded,
    Error(Box<str>),
}

#[derive(Debug, Default)]
pub(super) struct VmcSharedState {
    pub(super) listening_port: AtomicU16,
    pub(super) input_error: Mutex<Option<Box<str>>>,
    pub(super) output_target: Mutex<Option<SocketAddr>>,
    pub(super) output_error: Mutex<Option<Box<str>>>,
    pub(super) last_input_ms: AtomicU64,
    pub(super) last_frame_sent_ms: AtomicU64,
    pub(super) vrm_status: Mutex<VmcVrmStatus>,
}

impl VmcSharedState {
    pub(super) fn reset(&self) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = None;
        *self
            .output_target
            .lock()
            .expect("vmc output target lock poisoned") = None;
        *self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned") = None;
        self.last_input_ms.store(0, Ordering::Relaxed);
        self.last_frame_sent_ms.store(0, Ordering::Relaxed);
        *self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned") = VmcVrmStatus::None;
    }

    pub(super) fn set_started(&self, port_in: u16, output: SocketAddr) {
        self.listening_port.store(port_in, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = None;
        *self
            .output_target
            .lock()
            .expect("vmc output target lock poisoned") = Some(output);
        *self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned") = None;
    }

    pub(super) fn set_bind_error(&self, err: String) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .output_target
            .lock()
            .expect("vmc output target lock poisoned") = None;
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = Some(err.into_boxed_str());
    }

    #[inline]
    pub(super) fn record_input(&self, at: CaptureTime) {
        self.last_input_ms
            .store(VrchatOscSharedState::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(super) fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(VrchatOscSharedState::stamp_ms(at), Ordering::Relaxed);
    }

    pub(super) fn record_output_error(&self, err: String) {
        *self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned") = Some(err.into_boxed_str());
    }

    pub(super) fn clear_output_error(&self) {
        let mut guard = self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned");
        if guard.is_some() {
            *guard = None;
        }
    }

    pub(super) fn set_vrm_status(&self, status: VmcVrmStatus) {
        *self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned") = status;
    }
}

pub(super) struct PoseBridge {
    protocol: OscBridgeMode,
    socket: UdpSocket,
    output: SocketAddr,
    vrm: Option<Arc<VrmOffsets>>,
}

impl PoseBridge {
    pub(super) fn bind(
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

    pub(super) fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub(super) fn run(
        self,
        engine: &EngineHandle,
        ingress: IngressPort,
        control: &Control,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let (mut topology, mut updates) = engine.subscribe_topology();
        let mut last_sequence = 0;
        let mut last_reset_seq = engine
            .overview_snapshot()
            .last_reset
            .map_or(0, |reset| reset.seq);
        let mut next_send = Instant::now();
        let mut peers = HashMap::new();
        let mut rx = vec![0; 65_536];
        let mut tx = Vec::with_capacity(8192);
        if matches!(self.protocol, OscBridgeMode::Vmc { .. }) {
            let mut req = Vec::with_capacity(32);
            if encode_vmc_init_request(&mut req).is_ok() {
                match self.socket.send_to(&req, self.output) {
                    Ok(_) => engine.clear_vmc_output_error(),
                    Err(error) if transient(&error) => {}
                    Err(error) => engine.record_vmc_output_error(error.to_string()),
                }
            }
        }
        let result = loop {
            if control.is_stopping() || stop.load(Ordering::Relaxed) {
                break Ok(());
            }
            match self.socket.recv_from(&mut rx) {
                Ok((len, address)) => {
                    let at = ingress.now();
                    if let Ok(packet) = osc::decode(&rx[..len]) {
                        let vmc_scale = match self.protocol {
                            OscBridgeMode::VrChat { .. } => {
                                engine.record_vrc_osc_input(at);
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
                        match peer.ingest(at, &packet, &ingress, vmc_scale) {
                            Ok(saw_tracking) => {
                                if saw_tracking
                                    && matches!(self.protocol, OscBridgeMode::VrChat { .. })
                                {
                                    engine.record_vrc_osc_tracking(at);
                                }
                            }
                            Err(_) => break Ok(()),
                        }
                    }
                }
                Err(error)
                    if transient(&error) || error.kind() == io::ErrorKind::ConnectionReset => {}
                Err(error) => break Err(error),
            }
            if Instant::now() < next_send {
                continue;
            }
            next_send = Instant::now() + BRIDGE_INTERVAL;
            let now = ingress.now();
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
            while let Some(update) = updates.poll() {
                topology = match update {
                    TopologyUpdate::Transition(next)
                    | TopologyUpdate::LagResyncRequired { latest: next, .. } => next,
                };
            }
            let active_target = match self.protocol {
                OscBridgeMode::VrChat { oscquery: true } => engine.vrchat_osc_output(),
                _ => Some(self.output),
            };
            if matches!(self.protocol, OscBridgeMode::VrChat { .. })
                && let Some(reset) = engine.overview_snapshot().last_reset
                && reset.seq != last_reset_seq
            {
                last_reset_seq = reset.seq;
                if matches!(reset.kind, ResetFeedbackKind::Full | ResetFeedbackKind::Yaw)
                    && let Some(target) = active_target
                    && let Some(head_rot) = engine.with_latest_pose(|frame| {
                        frame.map(|frame| frame.bones[Bone::Head.index()].rotation)
                    })
                {
                    tx.clear();
                    let msg = vrchat::head_yaw_align(head_rot);
                    if osc::encode(&OscPacket::Message(msg), &mut tx).is_ok() {
                        let _ = self.socket.send_to(&tx, target);
                    }
                }
            }
            // Stage quickly, then encode and send with no pin held by the adapter.
            let Some(frame) = engine.with_latest_pose(|frame| {
                frame
                    .filter(|frame| {
                        frame.sequence != last_sequence
                            && frame.topology_revision == topology.topology_revision
                    })
                    .copied()
            }) else {
                continue;
            };
            last_sequence = frame.sequence;
            let Some(target) = active_target else {
                continue;
            };
            let user_height = match self.protocol {
                OscBridgeMode::Vmc { .. } => engine.persistent_snapshot().user().user_height,
                OscBridgeMode::VrChat { .. } => 0.0,
            };
            tx.clear();
            if let Err(error) = self.encode(&frame, &topology, user_height, &mut tx) {
                break Err(io::Error::other(error));
            }
            if !tx.is_empty() {
                match self.socket.send_to(&tx, target) {
                    Ok(_) => match self.protocol {
                        OscBridgeMode::VrChat { .. } => engine.record_vrc_osc_frame_sent(now),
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
                        break Err(error);
                    }
                }
            }
        };
        for session in peers.values().filter_map(|peer| peer.session) {
            let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
        }
        result
    }

    fn encode(
        &self,
        frame: &PoseFrame,
        topology: &BridgeTopology,
        skeleton_height: f32,
        out: &mut Vec<u8>,
    ) -> Result<(), slimevr_protocol::DecodeError> {
        match self.protocol {
            OscBridgeMode::VrChat { .. } => {
                if let Some(bundle) = vrchat::tracking_bundle(
                    |bone| {
                        let available = match bone.region() {
                            BoneRegion::Toes => {
                                topology.active_routes[bone.index()] & ROUTE_VRCHAT != 0
                            }
                            _ => true,
                        };
                        available.then_some(&frame.bones[bone.index()])
                    },
                    |bone| topology.active_routes[bone.index()] & ROUTE_VRCHAT != 0,
                ) {
                    osc::encode(&OscPacket::Bundle(bundle), out)?;
                }
                Ok(())
            }
            OscBridgeMode::Vmc {
                mirror_tracking,
                fixed_hip_height,
            } => encode_vmc(
                frame,
                topology,
                mirror_tracking,
                fixed_hip_height,
                self.vrm.as_deref(),
                skeleton_height,
                0.0,
                out,
            ),
        }
    }
}

fn encode_vmc_init_request(out: &mut Vec<u8>) -> Result<(), slimevr_protocol::DecodeError> {
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: INIT_REQUEST_ADDRESS.into(),
            args: Vec::new(),
        }),
        out,
    )
}

fn vmc_input_scale(user_height: f32, vrm: Option<&VrmOffsets>) -> f32 {
    let Some(vrm) = vrm else {
        return 1.0;
    };
    let vrm_height = vrm.vrm_height();
    if vrm_height > 0.0 && user_height > 0.0 {
        user_height / vrm_height
    } else {
        1.0
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "VMC encoding takes frame, topology, options, VRM offsets, height, floor, and output buffer"
)]
fn encode_vmc(
    frame: &PoseFrame,
    topology: &BridgeTopology,
    mirror: bool,
    fixed_hip_height: Option<f32>,
    vrm: Option<&VrmOffsets>,
    skeleton_height: f32,
    floor_level: f32,
    out: &mut Vec<u8>,
) -> Result<(), slimevr_protocol::DecodeError> {
    let mut contents = Vec::with_capacity(UnityBone::ALL.len() + 3);
    for (address, value) in [
        (
            "/VMC/Ext/T",
            OscArg::Float(frame.solved_at.0.as_duration().as_secs_f32()),
        ),
        ("/VMC/Ext/OK", OscArg::Int(1)),
    ] {
        contents.push(OscPacket::Message(OscMessage {
            address: address.into(),
            args: vec![value],
        }));
    }
    contents.push(OscPacket::Message(
        VmcMessage::Root {
            name: "root",
            transform: VmcTransform::IDENTITY,
        }
        .to_osc(),
    ));
    let merge_upper_chest = vrm.is_some_and(|offsets| !offsets.has_upper_chest());
    for &bone in UnityBone::ALL {
        if !bone
            .body_parts()
            .iter()
            .any(|part| topology.active_routes[part.index()] & ROUTE_VMC != 0)
        {
            continue;
        }
        let mut transform = vmc_world(frame, bone, mirror, merge_upper_chest);
        if let Some(parent) = bone.parent() {
            let parent = vmc_world(frame, parent, mirror, merge_upper_chest);
            let inverse = parent.rotation.inverse();
            transform.position = if let Some(offsets) = vrm {
                offsets
                    .offset(bone)
                    .map_or(Vector::ZERO, |v| Vector::new(v.0[0], v.0[1], v.0[2]))
            } else {
                inverse.rotate_vector(transform.position - parent.position)
            };
            transform.rotation = inverse * transform.rotation;
        } else if let Some(height) = fixed_hip_height {
            transform.position = vrm
                .and_then(|offsets| offsets.offset(UnityBone::Hips))
                .filter(|v| v.length_sq() > 0.0)
                .map_or_else(
                    || Vector::new(0.0, height, 0.0),
                    |v| Vector::new(v.0[0], v.0[1], v.0[2]),
                );
        } else {
            transform.position = vmc_hip_position(
                frame,
                vrm,
                mirror,
                merge_upper_chest,
                skeleton_height,
                floor_level,
            );
        }
        contents.push(OscPacket::Message(
            VmcMessage::Bone { bone, transform }.to_osc(),
        ));
    }
    osc::encode(
        &OscPacket::Bundle(OscBundle {
            timetag: 1,
            contents,
        }),
        out,
    )
}

fn vmc_world(
    frame: &PoseFrame,
    bone: UnityBone,
    mirror: bool,
    merge_upper_chest: bool,
) -> VmcTransform {
    let mut position = Vector::ZERO;
    let mut rotation = Rotation::IDENTITY;
    let merged: &[Bone] =
        if merge_upper_chest && matches!(bone, UnityBone::Chest | UnityBone::UpperChest) {
            &[Bone::LowerChest, Bone::UpperChest]
        } else {
            bone.body_parts()
        };
    for (index, &part) in merged.iter().enumerate() {
        let part = if mirror {
            part.mirror().unwrap_or(part)
        } else {
            part
        };
        let state = &frame.bones[part.index()];
        let weight = 1.0 / (index + 1) as f32;
        position = position + ((state.head - Point::ORIGIN) - position).scale(weight);
        rotation = rotation.slerp(state.rotation.into_space(), weight);
    }
    if mirror {
        position.0[0] = -position.0[0];
        let [x, y, z, w] = rotation.xyzw();
        rotation =
            Rotation::try_from_xyzw([x, -y, -z, w]).expect("reflection preserves a unit rotation");
    }
    let adjust = match (bone.body_parts()[0], bone.body_parts()[0].region()) {
        (Bone::LeftShoulder | Bone::RightShoulder, _) => 0.0,
        (_, BoneRegion::LeftArm | BoneRegion::LeftHand) => std::f32::consts::FRAC_PI_2,
        (_, BoneRegion::RightArm | BoneRegion::RightHand) => -std::f32::consts::FRAC_PI_2,
        _ => 0.0,
    };
    if adjust != 0.0 {
        rotation = rotation * Rotation::from_axis_angle(Vector::Z, adjust);
    }
    VmcTransform { position, rotation }
}

fn hip_to_head_offset(
    frame: &PoseFrame,
    vrm: Option<&VrmOffsets>,
    mirror: bool,
    merge_upper_chest: bool,
) -> Vector<WorldSpace> {
    const HIP_TO_HEAD: [UnityBone; 5] = [
        UnityBone::Spine,
        UnityBone::Chest,
        UnityBone::UpperChest,
        UnityBone::Neck,
        UnityBone::Head,
    ];
    let mut head_offset = Vector::ZERO;
    let mut parent = UnityBone::Hips;
    for child in HIP_TO_HEAD {
        let parent_world = vmc_world(frame, parent, mirror, merge_upper_chest);
        let local = if let Some(offsets) = vrm {
            offsets
                .offset(child)
                .map_or(Vector::ZERO, |v| Vector::new(v.0[0], v.0[1], v.0[2]))
        } else {
            let child_world = vmc_world(frame, child, mirror, merge_upper_chest);
            parent_world
                .rotation
                .inverse()
                .rotate_vector(child_world.position - parent_world.position)
        };
        head_offset = head_offset + parent_world.rotation.rotate_vector(local);
        parent = child;
    }
    head_offset
}

fn vmc_hip_position(
    frame: &PoseFrame,
    vrm: Option<&VrmOffsets>,
    mirror: bool,
    merge_upper_chest: bool,
    skeleton_height: f32,
    floor_level: f32,
) -> Vector<WorldSpace> {
    let head = vmc_world(frame, UnityBone::Head, mirror, merge_upper_chest).position;
    let rest_height = vrm.map_or(skeleton_height, VrmOffsets::output_rest_height);
    let scale = if skeleton_height > 0.0 && rest_height > 0.0 {
        rest_height / skeleton_height
    } else {
        1.0
    };
    let floor_relative_head = (head - Vector::new(0.0, floor_level, 0.0)).scale(scale);
    let head_offset = hip_to_head_offset(frame, vrm, mirror, merge_upper_chest);
    floor_relative_head - head_offset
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

fn walk_messages(
    packet: &OscPacket,
    visit: &mut impl FnMut(&OscMessage) -> Result<(), IngressError>,
) -> Result<(), IngressError> {
    match packet {
        OscPacket::Message(message) => visit(message),
        OscPacket::Bundle(bundle) => {
            for packet in &bundle.contents {
                walk_messages(packet, visit)?;
            }
            Ok(())
        }
    }
}

type VrChatPose = (
    &'static str,
    Bone,
    Point<WorldSpace>,
    Option<Rotation<WorldSpace, WorldSpace>>,
);

fn vrchat_pose(message: &OscMessage) -> Option<VrChatPose> {
    let (name, bone) = match message.address.as_str() {
        "/tracking/vrsystem/head/pose" | vrchat::HEAD_POSITION_PATH => ("VRChat head", Bone::Head),
        "/tracking/vrsystem/leftwrist/pose" => ("VRChat left wrist", Bone::LeftHand),
        "/tracking/vrsystem/rightwrist/pose" => ("VRChat right wrist", Bone::RightHand),
        _ => return None,
    };
    let [x, y, z, ..] = message.args.as_slice() else {
        return None;
    };
    let position = Point::new(osc_number(x)?, osc_number(y)?, -osc_number(z)?);
    if message.address == vrchat::HEAD_POSITION_PATH {
        return Some((name, bone, position, None));
    }
    let [_, _, _, x, y, z, ..] = message.args.as_slice() else {
        return None;
    };
    let rotation: Rotation<slimevr_domain::UnitySpace, slimevr_domain::UnitySpace> =
        Rotation::from_euler_yxz(
            osc_number(x)?.to_radians(),
            osc_number(y)?.to_radians(),
            osc_number(z)?.to_radians(),
        );
    let [x, y, z, w] = rotation.xyzw();
    let mut rotation = Rotation::try_from_xyzw([-x, -y, z, w]).ok()?;
    if matches!(bone, Bone::LeftHand | Bone::RightHand) {
        let sign = if bone == Bone::LeftHand { -1.0 } else { 1.0 };
        let axis = Vector::new(45.0, 45.0 * sign, 67.5 * sign);
        rotation = rotation * Rotation::from_axis_angle(axis, axis.length().to_radians());
    }
    Some((name, bone, position, Some(rotation)))
}

fn osc_number(arg: &OscArg) -> Option<f32> {
    let number = match *arg {
        OscArg::Float(value) => value,
        OscArg::Double(value) => value as f32,
        OscArg::Int(value) => value as f32,
        OscArg::Long(value) => value as f32,
        _ => return None,
    };
    number.is_finite().then_some(number)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BvhRecordingStatus {
    pub active: bool,
    pub path: Option<PathBuf>,
    pub last_error: Option<String>,
    pub generation: u64,
}

pub(super) struct RecordingSink {
    queue: Arc<RecordingQueue>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    active: bool,
}

pub(super) struct RecordingWorker {
    queue: Arc<RecordingQueue>,
    logs: Arc<ServerLogBuffer>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
}

struct RecordingQueue {
    pending: Mutex<RecordingPending>,
    ready: Condvar,
}

struct RecordingPending {
    frames: VecDeque<PoseFrame>,
    controls: VecDeque<(u64, RecordingControl)>,
    written_to_queue: u64,
    closed: bool,
}

enum RecordingControl {
    Start {
        path: PathBuf,
        proportions: SkeletonProportions,
        reply: SyncSender<io::Result<PathBuf>>,
    },
    Stop,
    Overflow,
}

pub(super) fn recording_queue(
    logs: Arc<ServerLogBuffer>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
) -> (RecordingSink, RecordingWorker) {
    let queue = Arc::new(RecordingQueue {
        pending: Mutex::new(RecordingPending {
            frames: VecDeque::with_capacity(MAX_RECORDING_FRAMES),
            controls: VecDeque::new(),
            written_to_queue: 0,
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (
        RecordingSink {
            queue: Arc::clone(&queue),
            status: Arc::clone(&status),
            active: false,
        },
        RecordingWorker {
            queue,
            logs,
            status,
            on_stopped,
        },
    )
}

impl RecordingSink {
    pub(super) fn start(
        &mut self,
        path: PathBuf,
        proportions: SkeletonProportions,
    ) -> io::Result<PathBuf> {
        let (reply, rx) = mpsc::sync_channel(1);
        self.control(RecordingControl::Start {
            path,
            proportions,
            reply,
        });
        match rx.recv() {
            Ok(Ok(output_path)) => {
                self.active = true;
                Ok(output_path)
            }
            Ok(Err(error)) => {
                self.active = false;
                Err(error)
            }
            Err(_) => {
                self.active = false;
                let msg = "BVH recording worker is not running";
                let mut status = self.status.lock().expect("BVH status lock poisoned");
                status.active = false;
                status.path = None;
                status.last_error = Some(msg.into());
                status.generation += 1;
                Err(io::Error::new(io::ErrorKind::BrokenPipe, msg))
            }
        }
    }

    pub(super) fn stop(&mut self) {
        self.control(RecordingControl::Stop);
        self.active = false;
    }

    fn control(&self, control: RecordingControl) {
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        pending.enqueue_control(control);
        self.queue.ready.notify_one();
    }

    pub(super) fn frame(&mut self, frame: &PoseFrame) {
        if !self.active {
            return;
        }
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        if pending.frames.len() == MAX_RECORDING_FRAMES {
            // Keep the recording's valid prefix rather than silently skipping frames.
            pending.enqueue_control(RecordingControl::Overflow);
            self.active = false;
        } else {
            pending.frames.push_back(*frame);
            pending.written_to_queue += 1;
        }
        self.queue.ready.notify_one();
    }
}

impl Drop for RecordingSink {
    fn drop(&mut self) {
        let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
        pending.closed = true;
        self.queue.ready.notify_one();
    }
}

impl RecordingPending {
    fn enqueue_control(&mut self, control: RecordingControl) {
        self.controls.push_back((self.written_to_queue, control));
    }
}

impl RecordingWorker {
    pub(super) fn run(&self) -> io::Result<()> {
        let mut reader = RecordingFile::new(Arc::clone(&self.status), Arc::clone(&self.on_stopped));
        let mut frames_read = 0;
        loop {
            let mut pending = self.queue.pending.lock().expect("recording lock poisoned");
            while pending.frames.is_empty() && pending.controls.is_empty() && !pending.closed {
                pending = self
                    .queue
                    .ready
                    .wait(pending)
                    .expect("recording lock poisoned");
            }
            if pending
                .controls
                .front()
                .is_some_and(|(after, _)| *after == frames_read)
            {
                let (_, control) = pending
                    .controls
                    .pop_front()
                    .expect("control at the current frame boundary");
                drop(pending);
                reader.apply(control, &self.logs);
            } else if let Some(frame) = pending.frames.pop_front() {
                frames_read += 1;
                drop(pending);
                reader.frame(&frame, &self.logs);
            } else {
                break;
            }
        }
        reader.error = None;
        reader.finish(&self.logs);
        if reader.active_path.take().is_some() {
            let mut status = self.status.lock().expect("BVH status lock poisoned");
            if status.active {
                status.active = false;
                status.generation += 1;
            }
        }
        reader.error.map_or(Ok(()), Err)
    }
}

struct RecordingFile {
    writer: Option<BvhWriter<BufWriter<File>>>,
    active_path: Option<PathBuf>,
    error: Option<io::Error>,
    status: Arc<Mutex<BvhRecordingStatus>>,
    on_stopped: Arc<dyn Fn() + Send + Sync>,
}

impl Default for RecordingFile {
    fn default() -> Self {
        Self::new(
            Arc::new(Mutex::new(BvhRecordingStatus::default())),
            Arc::new(|| {}),
        )
    }
}

fn open_create_new(path: &Path) -> io::Result<Option<File>> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn open_unique_bvh_file(path: &Path) -> io::Result<(PathBuf, File)> {
    let is_dir_hint = path
        .to_str()
        .is_some_and(|raw| raw.ends_with('/') || raw.ends_with('\\'));
    if path.is_dir() || is_dir_hint {
        fs::create_dir_all(path)?;
        let stamp = crate::server_logs::format_utc_filename_stamp(SystemTime::now());
        let base = format!("bvh-recording-{stamp}");
        for suffix in 0u64.. {
            let file_name = if suffix == 0 {
                format!("{base}.bvh")
            } else {
                format!("{base}-{suffix}.bvh")
            };
            let candidate = path.join(file_name);
            if let Some(file) = open_create_new(&candidate)? {
                return Ok((candidate, file));
            }
        }
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "exhausted unique BVH filename attempts",
        ));
    }
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    if let Some(file) = open_create_new(path)? {
        return Ok((path.to_path_buf(), file));
    }
    let parent = path.parent();
    let stem = path
        .file_stem()
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| OsStr::new("recording"));
    let ext = path.extension();
    for suffix in 1u64.. {
        let mut file_name = OsString::from(stem);
        file_name.push(format!("-{suffix}"));
        if let Some(ext) = ext {
            file_name.push(".");
            file_name.push(ext);
        }
        let candidate = match parent {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join(file_name),
            _ => PathBuf::from(file_name),
        };
        if let Some(file) = open_create_new(&candidate)? {
            return Ok((candidate, file));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "exhausted unique BVH filename attempts",
    ))
}

impl RecordingFile {
    fn new(
        status: Arc<Mutex<BvhRecordingStatus>>,
        on_stopped: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            writer: None,
            active_path: None,
            error: None,
            status,
            on_stopped,
        }
    }

    fn mark_stopped_with_error(&self, message: String) {
        {
            let mut status = self.status.lock().expect("BVH status lock poisoned");
            status.active = false;
            status.last_error = Some(message);
            status.generation += 1;
        }
        (self.on_stopped)();
    }

    fn apply(&mut self, control: RecordingControl, logs: &ServerLogBuffer) {
        if matches!(control, RecordingControl::Stop) {
            self.error = None;
        }
        self.finish(logs);
        match control {
            RecordingControl::Start {
                path,
                proportions,
                reply,
            } => {
                self.error = None;
                let opened = open_unique_bvh_file(&path).and_then(|(output_path, file)| {
                    BvhWriter::new(BufWriter::new(file), &proportions)
                        .map(|writer| (output_path, writer))
                });
                match opened {
                    Ok((output_path, writer)) => {
                        logs.info(
                            "bvh",
                            format!("Started BVH recording to {}", output_path.display()),
                        );
                        self.active_path = Some(output_path.clone());
                        self.writer = Some(writer);
                        {
                            let mut status = self.status.lock().expect("BVH status lock poisoned");
                            status.active = true;
                            status.path = Some(output_path.clone());
                            status.last_error = None;
                            status.generation += 1;
                        }
                        let _ = reply.send(Ok(output_path));
                    }
                    Err(error) => {
                        let msg = format!(
                            "Failed to start BVH recording at {}: {error}",
                            path.display()
                        );
                        logs.error("bvh", msg.as_str());
                        {
                            let mut status = self.status.lock().expect("BVH status lock poisoned");
                            status.active = false;
                            status.path = None;
                            status.last_error = Some(msg);
                            status.generation += 1;
                        }
                        let _ = reply.send(Err(error));
                    }
                }
            }
            RecordingControl::Overflow => {
                if self.active_path.take().is_some() {
                    let msg = "BVH writer could not keep up with the solver".to_string();
                    logs.warn(
                        "bvh",
                        "Stopped BVH recording early: writer buffer overflowed",
                    );
                    self.error
                        .get_or_insert_with(|| io::Error::other(msg.clone()));
                    self.mark_stopped_with_error(msg);
                }
            }
            RecordingControl::Stop => {
                if let Some(path) = self.active_path.take() {
                    logs.info("bvh", format!("Stopped BVH recording ({})", path.display()));
                    let mut status = self.status.lock().expect("BVH status lock poisoned");
                    if status.active {
                        status.active = false;
                        status.generation += 1;
                    }
                }
            }
        }
    }

    fn frame(&mut self, frame: &PoseFrame, logs: &ServerLogBuffer) {
        if let Some(writer) = &mut self.writer
            && let Err(error) = writer.write_frame(frame)
        {
            let msg = format!("BVH write failed: {error}");
            logs.error("bvh", msg.as_str());
            self.error.get_or_insert(error);
            self.active_path = None;
            self.finish_inner(logs, false);
            self.mark_stopped_with_error(msg);
        }
    }

    fn finish(&mut self, logs: &ServerLogBuffer) {
        self.finish_inner(logs, true);
    }

    fn finish_inner(&mut self, logs: &ServerLogBuffer, notify_on_err: bool) {
        if let Some(writer) = self.writer.take() {
            let result = writer.finish().and_then(|mut output| {
                output.flush()?;
                match output.get_ref().sync_data() {
                    Ok(()) => Ok(()),
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
                        ) =>
                    {
                        Ok(())
                    }
                    Err(error) => Err(error),
                }
            });
            if let Err(error) = result {
                let msg = format!("BVH finish failed: {error}");
                logs.error("bvh", msg.as_str());
                self.error.get_or_insert(error);
                if notify_on_err {
                    self.active_path = None;
                    self.mark_stopped_with_error(msg);
                }
            } else if notify_on_err {
                self.error = None;
            }
        }
    }
}

/// Resolves the socket path used by SolarXR desktop clients.
pub fn desktop_ipc_socket_path(config_dir: &std::path::Path) -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("SLIMEVR_SOCKET_DIR").filter(|dir| !dir.is_empty()) {
        return std::path::PathBuf::from(dir).join(slimevr_protocol::DESKTOP_IPC_SOCKET_NAME);
    }
    #[cfg(windows)]
    let _ = config_dir;
    #[cfg(windows)]
    let directory = std::env::var_os("TEMP")
        .filter(|dir| !dir.is_empty())
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    #[cfg(target_os = "linux")]
    let directory = {
        let is_pv = std::env::var_os("PRESSURE_VESSEL_RUNTIME").is_some_and(|val| !val.is_empty());
        let pv_dir = is_pv.then(|| {
            std::env::var_os("XDG_DATA_HOME")
                .filter(|dir| !dir.is_empty())
                .map(|dir| std::path::PathBuf::from(dir).join("dev.slimevr.SlimeVR"))
                .or_else(|| {
                    std::env::var_os("HOME")
                        .filter(|dir| !dir.is_empty())
                        .map(|home| {
                            std::path::PathBuf::from(home).join(".local/share/dev.slimevr.SlimeVR")
                        })
                })
        });
        pv_dir
            .flatten()
            .or_else(|| {
                std::env::var_os("XDG_RUNTIME_DIR")
                    .filter(|dir| !dir.is_empty())
                    .map(std::path::PathBuf::from)
            })
            .unwrap_or_else(|| {
                let _ = config_dir;
                std::env::temp_dir()
            })
    };
    #[cfg(all(not(windows), not(target_os = "linux")))]
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| config_dir.to_owned(), std::path::PathBuf::from);
    directory.join(slimevr_protocol::DESKTOP_IPC_SOCKET_NAME)
}

pub(super) fn run_desktop_ipc<S: Read + Write>(
    control: &Control,
    engine: &EngineHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<crate::solarxr_rpc::DriverRegistry>,
    mut accept: impl FnMut() -> io::Result<S>,
    mut wait: impl FnMut(&[&S], &[bool], Option<Duration>) -> io::Result<()>,
) -> io::Result<()> {
    use slimevr_protocol::ipc::{self, FrameDecoder};

    let mut clients: Vec<DesktopIpcClient<S>> = Vec::new();
    let mut active_names: Vec<String> = Vec::new();
    let mut want_write: Vec<bool> = Vec::new();
    let mut scratch = [0; 8192];
    while !control.is_stopping() {
        loop {
            match accept() {
                Ok(stream) => {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client connected");
                    let mut driver = crate::solarxr_rpc::DriverPeer::with_registry(
                        driver_ingress.clone(),
                        Arc::clone(&driver_registry),
                    );
                    let mut output = Vec::new();
                    let enabled = engine.persistent_snapshot().settings().driver_enabled();
                    let announce = driver.sync_enabled(enabled);
                    if !announce.is_empty() {
                        let _ = ipc::encode(&announce, &mut output);
                    }
                    clients.push(DesktopIpcClient {
                        stream,
                        decoder: FrameDecoder::new(),
                        session: crate::solarxr_rpc::Session::default(),
                        driver,
                        output,
                        written: 0,
                    });
                }
                Err(error) if transient(&error) => break,
                Err(error) => return Err(error),
            }
        }
        let mut idx = 0;
        while idx < clients.len() {
            let keep = if clients.len() <= 1 {
                clients[idx].exchange(&mut scratch, engine, &[])
            } else {
                active_names.clear();
                active_names.extend(
                    clients
                        .iter()
                        .enumerate()
                        .filter(|&(other_idx, _)| other_idx != idx)
                        .filter_map(|(_, other)| other.driver.driver_name().map(str::to_owned)),
                );
                clients[idx].exchange(&mut scratch, engine, &active_names)
            };
            if keep {
                idx += 1;
            } else {
                let removed = clients.remove(idx);
                if let Some(driver_name) = removed.driver.driver_name() {
                    control.logs().info(
                        "desktop-ipc",
                        format!("Desktop IPC client disconnected ({driver_name})"),
                    );
                    if driver_name == "SteamVR" {
                        control.wake_observer();
                    }
                } else {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client disconnected");
                }
            }
        }
        if control.is_stopping() {
            break;
        }
        let now = Instant::now();
        let has_driver = clients
            .iter()
            .any(|client| client.driver.driver_name().is_some());
        let has_routing_sub = clients
            .iter()
            .any(|client| client.session.has_routing_subscription());
        let next_session_wait = clients
            .iter()
            .filter_map(|client| client.session.next_feed_wait(now))
            .min();
        want_write.clear();
        want_write.extend(
            clients
                .iter()
                .map(|client| client.written < client.output.len()),
        );
        let has_pending_write = want_write.iter().any(|&pending| pending);
        let base_timeout = if has_driver || has_pending_write {
            IPC_POLL
        } else if has_routing_sub {
            Duration::from_millis(25)
        } else {
            IPC_IDLE_POLL
        };
        let timeout = next_session_wait.map_or(base_timeout, |wait| {
            wait.min(base_timeout).max(Duration::from_millis(1))
        });
        let streams: Vec<&S> = clients.iter().map(|client| &client.stream).collect();
        wait(&streams, &want_write, Some(timeout))?;
    }
    Ok(())
}

struct DesktopIpcClient<S> {
    stream: S,
    decoder: slimevr_protocol::ipc::FrameDecoder,
    session: crate::solarxr_rpc::Session,
    driver: crate::solarxr_rpc::DriverPeer,
    output: Vec<u8>,
    written: usize,
}

impl<S: Read + Write> DesktopIpcClient<S> {
    fn exchange(
        &mut self,
        scratch: &mut [u8],
        engine: &EngineHandle,
        other_drivers: &[String],
    ) -> bool {
        use slimevr_protocol::ipc;

        if self.written == self.output.len() {
            self.output.clear();
            self.written = 0;
            match self.stream.read(scratch) {
                Ok(0) => return false,
                Ok(count) => {
                    let mut output_error = false;
                    if self
                        .decoder
                        .push(&scratch[..count], |payload| {
                            let driver_reply =
                                self.driver.handle_incoming(payload, engine, |name| {
                                    other_drivers.iter().any(|other| other == name)
                                });
                            if !driver_reply.is_empty()
                                && ipc::encode(&driver_reply, &mut self.output).is_err()
                            {
                                output_error = true;
                            }
                            let driver_connected = self.driver.driver_name().is_some()
                                || engine.calibration_status().driver_connected;
                            let response = self.session.handle_bundle_with_driver(
                                payload,
                                engine,
                                driver_connected,
                            );
                            if !response.is_empty()
                                && ipc::encode(&response, &mut self.output).is_err()
                            {
                                output_error = true;
                            }
                        })
                        .is_err()
                        || output_error
                    {
                        return false;
                    }
                }
                Err(error) if transient(&error) => {}
                Err(_) => return false,
            }
            let outgoing = self.driver.poll_outgoing(engine);
            if !outgoing.is_empty() && ipc::encode(&outgoing, &mut self.output).is_err() {
                return false;
            }
            let driver_connected =
                self.driver.driver_name().is_some() || engine.calibration_status().driver_connected;
            let due = self
                .session
                .poll_due_with_driver(engine, driver_connected, Instant::now());
            if !due.is_empty() && ipc::encode(&due, &mut self.output).is_err() {
                return false;
            }
        }
        if self.written == self.output.len() {
            return true;
        }
        match self.stream.write(&self.output[self.written..]) {
            Ok(0) => false,
            Ok(count) => {
                self.written += count;
                true
            }
            Err(error) => transient(&error),
        }
    }
}

#[cfg(unix)]
mod desktop_ipc {
    use std::fs;
    use std::io;
    use std::os::raw::{c_int, c_short, c_ulong};
    use std::os::unix::fs::FileTypeExt;
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::{desktop_ipc_socket_path, run_desktop_ipc};
    use crate::runtime::Control;
    use crate::{EngineHandle, IngressPort};

    const POLLIN: c_short = 0x0001;
    const POLLOUT: c_short = 0x0004;

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: c_short,
        revents: c_short,
    }

    #[allow(
        unsafe_code,
        reason = "Unix poll(2) FFI declaration for non-blocking desktop IPC"
    )]
    unsafe extern "C" {
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    }

    #[allow(
        unsafe_code,
        reason = "Unix poll(2) wait over live listener and client descriptors"
    )]
    fn wait_ready(
        listener: &UnixListener,
        clients: &[&UnixStream],
        want_write: &[bool],
        timeout: Option<Duration>,
    ) -> io::Result<()> {
        let mut fds = Vec::with_capacity(1 + clients.len());
        fds.push(PollFd {
            fd: listener.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        });
        for (client, &write) in clients.iter().zip(want_write) {
            fds.push(PollFd {
                fd: client.as_raw_fd(),
                events: if write { POLLIN | POLLOUT } else { POLLIN },
                revents: 0,
            });
        }
        let timeout_ms = match timeout {
            None => -1,
            Some(duration) if duration.is_zero() => 0,
            Some(duration) => duration.as_millis().clamp(1, c_int::MAX as u128) as c_int,
        };
        let nfds = c_ulong::try_from(fds.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many IPC clients"))?;
        // SAFETY: listener and each UnixStream in clients own live file descriptors for the
        // duration of this call, and fds points to nfds initialized PollFd entries.
        let rc = unsafe { poll(fds.as_mut_ptr(), nfds, timeout_ms) };
        if rc < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                return Ok(());
            }
            return Err(error);
        }
        Ok(())
    }

    struct SocketPath(PathBuf);

    impl Drop for SocketPath {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    pub(crate) struct DesktopIpc {
        listener: UnixListener,
        path: SocketPath,
    }

    impl DesktopIpc {
        pub(crate) fn bind(directory: &Path) -> io::Result<Self> {
            let path = desktop_ipc_socket_path(directory);
            let listener = match UnixListener::bind(&path) {
                Ok(listener) => listener,
                Err(error)
                    if error.kind() == io::ErrorKind::AddrInUse
                        && fs::symlink_metadata(&path)
                            .is_ok_and(|meta| meta.file_type().is_socket())
                        && UnixStream::connect(&path).is_err_and(|error| {
                            error.kind() == io::ErrorKind::ConnectionRefused
                        }) =>
                {
                    fs::remove_file(&path)?;
                    UnixListener::bind(&path)?
                }
                Err(error) => return Err(error),
            };
            let path = SocketPath(path);
            listener.set_nonblocking(true)?;
            Ok(Self { listener, path })
        }

        pub(crate) fn path(&self) -> &Path {
            &self.path.0
        }

        pub(crate) fn run(
            &self,
            control: &Control,
            engine: &EngineHandle,
            driver_ingress: IngressPort,
            driver_registry: std::sync::Arc<crate::solarxr_rpc::DriverRegistry>,
        ) -> io::Result<()> {
            run_desktop_ipc(
                control,
                engine,
                driver_ingress,
                driver_registry,
                || {
                    let (stream, _) = self.listener.accept()?;
                    stream.set_nonblocking(true)?;
                    Ok(stream)
                },
                |clients, want_write, timeout| {
                    wait_ready(&self.listener, clients, want_write, timeout)
                },
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimevr_domain::{BoneState, MonoTime, ProfileEpoch, Revision};

    #[test]
    fn vmc_mirrors_the_opposite_limb_and_anchors_only_the_root_translation() {
        let mut frame = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        frame.bones[Bone::Hip.index()].head = Point::new(1.0, 2.0, 3.0);
        frame.bones[Bone::LeftUpperLeg.index()].head = Point::new(2.0, 2.0, 3.0);
        frame.bones[Bone::RightUpperLeg.index()].head = Point::new(5.0, 4.0, 3.0);
        let mut topology = BridgeTopology {
            topology_revision: Revision(1),
            active_routes: [0; BONE_COUNT],
            driver_trackers: Box::new([]),
        };
        topology.active_routes[Bone::Hip.index()] = ROUTE_VMC;
        topology.active_routes[Bone::LeftUpperLeg.index()] = ROUTE_VMC;
        for (mirror, anchor, hip, left) in [
            (false, None, [1.0, 2.0, 3.0], [1.0, 0.0, 0.0]),
            (true, None, [-1.0, 2.0, 3.0], [-4.0, 2.0, 0.0]),
            (true, Some(0.91), [0.0, 0.91, 0.0], [-4.0, 2.0, 0.0]),
        ] {
            let mut bytes = Vec::new();
            encode_vmc(
                &frame, &topology, mirror, anchor, None, 1.70, 0.0, &mut bytes,
            )
            .unwrap();
            let mut decoded = VmcFrame::new();
            decoded.decode(&bytes).unwrap();
            assert_eq!(decoded.bone(UnityBone::Hips).unwrap().position.0, hip);
            assert_eq!(
                decoded.bone(UnityBone::LeftUpperLeg).unwrap().position.0,
                left
            );
        }
    }

    #[test]
    fn vmc_and_vrchat_respect_independent_routing_bits_and_vrm_offsets() {
        let mut frame = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        frame.bones[Bone::Hip.index()].head = Point::new(0.0, 1.0, 0.0);
        frame.bones[Bone::LeftUpperLeg.index()].head = Point::new(-0.1, 0.9, 0.0);
        let mut topology = BridgeTopology {
            topology_revision: Revision(1),
            active_routes: [0; BONE_COUNT],
            driver_trackers: Box::new([]),
        };
        // Route Hip only to VRChat and LeftUpperLeg only to VMC.
        topology.active_routes[Bone::Hip.index()] = ROUTE_VRCHAT;
        topology.active_routes[Bone::LeftUpperLeg.index()] = ROUTE_VMC;

        let vrm = VrmOffsets::from_json(
            r#"{
              "nodes": [
                { "translation": [0.0, 0.85, 0.0] },
                { "translation": [-0.09, -0.05, 0.0] }
              ],
              "extensions": {
                "VRM": {
                  "humanoid": {
                    "humanBones": [
                      { "bone": "hips", "node": 0 },
                      { "bone": "leftUpperLeg", "node": 1 }
                    ]
                  }
                }
              }
            }"#,
        )
        .unwrap();
        let mut bytes = Vec::new();
        encode_vmc(
            &frame,
            &topology,
            false,
            Some(0.95),
            Some(&vrm),
            1.70,
            0.0,
            &mut bytes,
        )
        .unwrap();
        let mut decoded = VmcFrame::new();
        decoded.decode(&bytes).unwrap();
        assert!(decoded.bone(UnityBone::Hips).is_none());
        assert_eq!(
            decoded.bone(UnityBone::LeftUpperLeg).unwrap().position.0,
            [-0.09, -0.05, 0.0]
        );
    }

    #[test]
    fn bvh_recording_with_directory_path_creates_timestamped_file() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-bvh-dir-test-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
        let mut file = RecordingFile::new(Arc::clone(&status), Arc::new(|| {}));
        let logs = ServerLogBuffer::default();
        let (reply, rx) = mpsc::sync_channel(1);
        file.apply(
            RecordingControl::Start {
                path: dir.clone(),
                proportions: SkeletonProportions::default(),
                reply,
            },
            &logs,
        );
        let output_path = rx.recv().unwrap().unwrap();
        assert!(file.error.is_none());
        assert!(status.lock().unwrap().active);
        let frame = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        file.frame(&frame, &logs);
        file.finish(&logs);
        assert!(file.error.is_none());

        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0], output_path);
        let name = entries[0].file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("bvh-recording-"));
        assert!(name.ends_with(".bvh"));
        let contents = fs::read_to_string(&entries[0]).unwrap();
        assert!(contents.starts_with("HIERARCHY"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_unique_bvh_file_never_overwrites_existing_files_or_same_second_dir_captures() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-bvh-unique-test-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let explicit = dir.join("capture.bvh");
        let (p0, mut f0) = open_unique_bvh_file(&explicit).unwrap();
        f0.write_all(b"first").unwrap();
        drop(f0);
        let (p1, mut f1) = open_unique_bvh_file(&explicit).unwrap();
        f1.write_all(b"second").unwrap();
        drop(f1);
        let (p2, mut f2) = open_unique_bvh_file(&explicit).unwrap();
        f2.write_all(b"third").unwrap();
        drop(f2);
        assert_eq!(p0, explicit);
        assert_eq!(p1, dir.join("capture-1.bvh"));
        assert_eq!(p2, dir.join("capture-2.bvh"));
        assert_eq!(fs::read(&p0).unwrap(), b"first");
        assert_eq!(fs::read(&p1).unwrap(), b"second");
        assert_eq!(fs::read(&p2).unwrap(), b"third");

        // Same-second directory captures also allocate distinct files.
        let (d0, _) = open_unique_bvh_file(&dir).unwrap();
        let (d1, _) = open_unique_bvh_file(&dir).unwrap();
        assert_ne!(d0, d1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bvh_recording_open_failure_rejects_start_without_marking_active() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-bvh-fail-test-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("not-a-dir");
        fs::write(&blocker, b"file").unwrap();

        let logs = Arc::new(ServerLogBuffer::default());
        let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
        let (mut sink, worker) =
            recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
        let worker_thread = thread::spawn(move || worker.run());

        // Creating a file beneath an existing regular file fails.
        let err = sink
            .start(blocker.join("bad.bvh"), SkeletonProportions::default())
            .unwrap_err();
        assert!(!sink.active);
        let snap = status.lock().unwrap().clone();
        assert!(!snap.active);
        assert!(snap.path.is_none());
        assert!(snap.last_error.is_some());
        assert!(snap.generation >= 1);
        drop(err);

        drop(sink);
        worker_thread.join().unwrap().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bvh_recording_overflow_and_write_error_clear_active_and_invoke_callback() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-bvh-err-test-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let logs = ServerLogBuffer::default();
        let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
        let stopped_calls = Arc::new(AtomicU64::new(0));
        let stopped_cb = {
            let stopped_calls = Arc::clone(&stopped_calls);
            Arc::new(move || {
                stopped_calls.fetch_add(1, Ordering::SeqCst);
            })
        };
        let mut file = RecordingFile::new(Arc::clone(&status), stopped_cb);
        let (reply, rx) = mpsc::sync_channel(1);
        file.apply(
            RecordingControl::Start {
                path: dir.join("overflow.bvh"),
                proportions: SkeletonProportions::default(),
                reply,
            },
            &logs,
        );
        assert!(rx.recv().unwrap().is_ok());
        assert!(status.lock().unwrap().active);

        // Overflow stops recording, sets last_error, and invokes on_stopped.
        file.apply(RecordingControl::Overflow, &logs);
        let snap = status.lock().unwrap().clone();
        assert!(!snap.active);
        assert!(snap.last_error.is_some());
        assert_eq!(stopped_calls.load(Ordering::SeqCst), 1);
        assert!(file.error.is_some());

        // Starting a fresh recording clears RecordingFile::error and previous last_error.
        let (reply, rx) = mpsc::sync_channel(1);
        file.apply(
            RecordingControl::Start {
                path: dir.join("write-err.bvh"),
                proportions: SkeletonProportions::default(),
                reply,
            },
            &logs,
        );
        assert!(rx.recv().unwrap().is_ok());
        assert!(file.error.is_none());
        assert!(status.lock().unwrap().last_error.is_none());

        // Non-monotonic timestamp causes write_frame to error, clearing active and invoking callback.
        let frame2 = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(20))),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let frame1 = PoseFrame {
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(10))),
            ..frame2
        };
        file.frame(&frame2, &logs);
        assert!(file.error.is_none());
        file.frame(&frame1, &logs);
        assert!(file.error.is_some());
        let snap = status.lock().unwrap().clone();
        assert!(!snap.active);
        assert!(snap.last_error.is_some());
        assert_eq!(stopped_calls.load(Ordering::SeqCst), 2);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bvh_recording_overflow_sets_status_error_yet_worker_shutdown_returns_ok() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-bvh-overflow-shutdown-test-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let logs = Arc::new(ServerLogBuffer::default());
        let status = Arc::new(Mutex::new(BvhRecordingStatus::default()));
        let (mut sink, worker) =
            recording_queue(Arc::clone(&logs), Arc::clone(&status), Arc::new(|| {}));
        let worker_thread = thread::spawn(move || worker.run());

        sink.start(dir.join("overflow.bvh"), SkeletonProportions::default())
            .unwrap();
        assert!(status.lock().unwrap().active);

        sink.control(RecordingControl::Overflow);
        sink.active = false;

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let snap = status.lock().unwrap().clone();
            if !snap.active && snap.last_error.is_some() {
                break;
            }
            assert!(Instant::now() < deadline, "timed out waiting for overflow");
            thread::sleep(Duration::from_millis(2));
        }

        drop(sink);
        worker_thread.join().unwrap().unwrap();
        let snap = status.lock().unwrap().clone();
        assert!(!snap.active);
        assert!(snap.last_error.is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn vrchat_osc_shared_state_manages_discovered_targets_and_selection() {
        let state = VrchatOscSharedState::default();
        let fallback: SocketAddr = "127.0.0.1:9000".parse().unwrap();
        state.set_started(9001, fallback, true);
        // Auto mode reports no active target until one is discovered.
        assert_eq!(state.current_output(), None);

        let first: SocketAddr = "127.0.0.1:9010".parse().unwrap();
        let second: SocketAddr = "192.168.1.42:9020".parse().unwrap();
        state.upsert_discovered_target(
            "VRChat-Client-1._osc._udp.local".into(),
            "VRChat-Client-1".into(),
            first,
            100,
        );
        // Auto-selects the first discovered target.
        assert_eq!(state.current_output(), Some(first));

        state.upsert_discovered_target(
            "VRChat-Client-2._osc._udp.local".into(),
            "VRChat-Client-2".into(),
            second,
            200,
        );
        // Keeps the current selection when a second target appears.
        assert_eq!(state.current_output(), Some(first));

        state
            .select_target("VRChat-Client-2._osc._udp.local")
            .unwrap();
        assert_eq!(state.current_output(), Some(second));
        assert!(
            state
                .select_target("VRChat-Client-missing._osc._udp.local")
                .is_err()
        );

        let snap = state.snapshot_discovered_targets();
        assert_eq!(snap.len(), 2);
        assert!(!snap[0].selected);
        assert!(snap[1].selected);

        // Removing the selected target falls back to the remaining target, then None.
        state.remove_discovered_target("VRChat-Client-2._osc._udp.local");
        assert_eq!(state.current_output(), Some(first));
        state.prune_discovered_targets(50_000, 30_000);
        assert!(state.snapshot_discovered_targets().is_empty());
        assert_eq!(state.current_output(), None);

        // Manual mode uses the configured target directly.
        state.set_started(9001, fallback, false);
        assert_eq!(state.current_output(), Some(fallback));
    }

    #[test]
    fn vmc_height_scaling_init_request_and_floor_relative_hip_math() {
        let vrm_json = r#"{
            "nodes": [
                {"translation": [0.0, 0.8, 0.0]},
                {"translation": [0.0, 0.1, 0.0]},
                {"translation": [0.0, 0.15, 0.0]},
                {"translation": [0.0, 0.15, 0.0]},
                {"translation": [0.0, 0.1, 0.0]},
                {"translation": [0.0, 0.1, 0.0]}
            ],
            "extensions": {
                "VRM": {
                    "humanoid": {
                        "humanBones": [
                            {"bone": "hips", "node": 0},
                            {"bone": "spine", "node": 1},
                            {"bone": "chest", "node": 2},
                            {"bone": "upperChest", "node": 3},
                            {"bone": "neck", "node": 4},
                            {"bone": "head", "node": 5}
                        ]
                    }
                }
            }
        }"#;
        let vrm = VrmOffsets::from_json(vrm_json).unwrap();
        assert!((vrm.vrm_height() - 1.3).abs() < 1e-5);
        assert!((vrm.output_rest_height() - 1.4).abs() < 1e-5);

        // Input scale = user_height / vrm_height.
        let scale = vmc_input_scale(1.95, Some(&vrm));
        assert!((scale - 1.5).abs() < 1e-5);

        // Avatar-scale /Pos scales by `scale`; /Pos/Local stays in device scale.
        let mut frame = VmcFrame::new();
        let pos_msg = OscMessage {
            address: "/VMC/Ext/Tra/Pos".into(),
            args: vec![
                OscArg::String("T1".into()),
                OscArg::Float(1.0),
                OscArg::Float(2.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(1.0),
            ],
        };
        let local_msg = OscMessage {
            address: "/VMC/Ext/Tra/Pos/Local".into(),
            args: vec![
                OscArg::String("T2".into()),
                OscArg::Float(1.0),
                OscArg::Float(2.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(0.0),
                OscArg::Float(1.0),
            ],
        };
        frame.update(VmcMessage::from_osc(&pos_msg).unwrap());
        frame.update(VmcMessage::from_osc(&local_msg).unwrap());
        let trackers: HashMap<&str, _> = frame.trackers().collect();
        assert!((trackers["T1"].scaled_transform(scale).position.0[1] - 3.0).abs() < 1e-5);
        assert!((trackers["T2"].scaled_transform(scale).position.0[1] - 2.0).abs() < 1e-5);

        // /VMC/Ext/Req encodes cleanly.
        let mut req_bytes = Vec::new();
        encode_vmc_init_request(&mut req_bytes).unwrap();
        let decoded = osc::decode(&req_bytes).unwrap();
        assert_eq!(
            decoded,
            OscPacket::Message(OscMessage {
                address: INIT_REQUEST_ADDRESS.into(),
                args: Vec::new(),
            })
        );

        // Floor-relative hip calculation when hip anchoring is off.
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: slimevr_domain::ProfileEpoch(1),
            topology_revision: slimevr_domain::Revision(1),
            solved_at: PoseTime(slimevr_domain::MonoTime::from_elapsed(Duration::ZERO)),
            bones: std::array::from_fn(|_| slimevr_domain::BoneState::default()),
            head_position: None,
        };
        pose.bones[Bone::Head.index()].head = Point::new(0.0, 1.8, 0.0);
        pose.bones[Bone::Hip.index()].head = Point::new(0.0, 1.0, 0.0);
        // Without VRM and with floor_level = 0.2: hip y shifts by -0.2 -> 0.8.
        let hip_no_vrm = vmc_hip_position(&pose, None, false, false, 1.6, 0.2);
        assert!((hip_no_vrm.0[1] - 0.8).abs() < 1e-5);
        // With VRM (output_rest_height = 1.4, skeleton_height = 1.6, floor = 0.2):
        // floor_relative_head.y = (1.8 - 0.2) * (1.4 / 1.6) = 1.4; head_offset.y = 0.6 -> hip.y = 0.8.
        let hip_with_vrm = vmc_hip_position(&pose, Some(&vrm), false, false, 1.6, 0.2);
        assert!((hip_with_vrm.0[1] - 0.8).abs() < 1e-5);
    }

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
