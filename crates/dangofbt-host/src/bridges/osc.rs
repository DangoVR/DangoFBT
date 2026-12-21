use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use dangofbt_domain::{
    Bone, CaptureTime, Point, ProfileEpoch, Rotation, Vector, WorldSpace, valid_game_avatar_id,
};
use dangofbt_protocol::osc::{OscArg, OscMessage, OscPacket, vrchat};

use super::game::GameRoutingState;
use crate::IngressError;
use crate::runtime::DiscoveredOscQueryTarget;

const HEAD_POSE: &str = "/tracking/vrsystem/head/pose";
const LEFT_WRIST: &str = "/tracking/vrsystem/leftwrist/pose";
const RIGHT_WRIST: &str = "/tracking/vrsystem/rightwrist/pose";

#[derive(Debug)]
struct DiscoveredTarget {
    id: String,
    name: String,
    addr: SocketAddr,
    query: Option<SocketAddr>,
    last_seen_ms: u64,
}

#[derive(Debug, Default)]
struct DiscoveredTargetsState {
    auto_mode: bool,
    configured: Option<SocketAddr>,
    local_ip: Option<Ipv4Addr>,
    targets: Vec<DiscoveredTarget>,
    selected_target_id: Option<Box<str>>,
    awaiting_rediscovery: bool,
    avatar: AvatarInfo,
    game: GameRoutingState,
}

#[derive(Debug, Default)]
struct AvatarInfo {
    lookup_in_flight: bool,
    source: Option<SocketAddr>,
    id: Option<String>,
    eye_height_m: Option<f32>,
    poses: [Option<PoseSample>; 3],
}

#[derive(Debug, Clone, Copy)]
struct PoseSample {
    position: [f32; 3],
    at_ms: u64,
}

impl PoseSample {
    fn parse(args: &[OscArg], at_ms: u64) -> Option<Self> {
        let [
            OscArg::Float(x),
            OscArg::Float(y),
            OscArg::Float(z),
            OscArg::Float(rx),
            OscArg::Float(ry),
            OscArg::Float(rz),
        ] = args
        else {
            return None;
        };
        [x, y, z, rx, ry, rz]
            .iter()
            .all(|v| v.is_finite())
            .then_some(Self {
                position: [*x, *y, *z],
                at_ms,
            })
    }

    fn is_fresh(&self, now_ms: u64) -> bool {
        const MAX_AGE_MS: u64 = 500;
        now_ms.saturating_sub(self.at_ms) <= MAX_AGE_MS
    }

    fn wrist_distance_m((left, right): (Self, Self)) -> Option<f32> {
        const MAX_SKEW_MS: u64 = 100;
        if left.at_ms.abs_diff(right.at_ms) > MAX_SKEW_MS {
            return None;
        }
        let [x, y, z] = left.position;
        let [u, v, w] = right.position;
        let distance = (x - u).hypot(y - v).hypot(z - w);
        distance.is_finite().then_some(distance)
    }
}

impl DiscoveredTargetsState {
    fn clear_avatar(&mut self) {
        if self.avatar.id.is_some() {
            self.game.avatar_changed(None);
        }
        self.avatar = AvatarInfo::default();
    }

    fn set_avatar_id(&mut self, id: String) {
        self.game.avatar_changed(Some(&id));
        self.avatar.id = Some(id);
    }

    fn selected(&self) -> Option<&DiscoveredTarget> {
        let selected = self.selected_target_id.as_deref()?;
        self.targets
            .iter()
            .find(|target| target.id.eq_ignore_ascii_case(selected))
    }

    fn output(&self) -> Option<SocketAddr> {
        if self.auto_mode {
            self.selected().map(|target| target.addr)
        } else {
            self.configured
        }
    }

    fn accepts_avatar(&self, source: SocketAddr) -> bool {
        // A local client may advertise its LAN address but send from loopback.
        let local = self.local_ip.map(IpAddr::V4);
        let same_host = |ip: IpAddr| {
            source.ip() == ip
                || (source.ip().is_loopback() && Some(ip) == local)
                || (ip.is_loopback() && Some(source.ip()) == local)
        };
        let Some(target) = self.output() else {
            // Local UDP can beat the first advertisement, or run without mDNS.
            return self.auto_mode
                && !self.awaiting_rediscovery
                && (source.ip().is_loopback() || Some(source.ip()) == local);
        };
        if !same_host(target.ip()) {
            return false;
        }
        // With multiple clients on this host, only an exact listener port identifies one.
        source.port() == target.port()
            || !self
                .targets
                .iter()
                .any(|other| other.addr.port() != target.port() && same_host(other.addr.ip()))
    }
}

#[derive(Debug)]
pub(crate) struct VrchatOscSharedState {
    pub(crate) binding_trial: Option<(ProfileEpoch, Arc<super::vrchat_trial::Trial>)>,
    pub(crate) listening_port: AtomicU16,
    pub(crate) input_error: Mutex<Option<Box<str>>>,
    discovered: Mutex<DiscoveredTargetsState>,
    mdns_available: AtomicBool,
    avatar_query_pending: AtomicBool,
    pub(crate) last_input_ms: AtomicU64,
    pub(crate) last_tracking_ms: AtomicU64,
    pub(crate) last_frame_sent_ms: AtomicU64,
}

impl Default for VrchatOscSharedState {
    fn default() -> Self {
        Self {
            binding_trial: None,
            listening_port: AtomicU16::new(0),
            input_error: Mutex::new(None),
            discovered: Mutex::new(DiscoveredTargetsState::default()),
            mdns_available: AtomicBool::new(true),
            avatar_query_pending: AtomicBool::new(false),
            last_input_ms: AtomicU64::new(0),
            last_tracking_ms: AtomicU64::new(0),
            last_frame_sent_ms: AtomicU64::new(0),
        }
    }
}

impl VrchatOscSharedState {
    pub(crate) fn with_game<R>(
        &self,
        f: impl FnOnce(&mut GameRoutingState, Option<&str>) -> R,
    ) -> R {
        let mut state = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let DiscoveredTargetsState { game, avatar, .. } = &mut *state;
        f(game, avatar.id.as_deref())
    }

    pub(crate) fn reset(&self, keep_targets: bool, keep_avatar: bool) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = None;
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        if !keep_targets || !keep_avatar {
            discovered.clear_avatar();
        }
        if !keep_targets {
            *discovered = DiscoveredTargetsState {
                game: std::mem::take(&mut discovered.game),
                ..Default::default()
            };
        }
        self.mdns_available.store(true, Ordering::Relaxed);
        self.last_input_ms.store(0, Ordering::Relaxed);
        self.last_tracking_ms.store(0, Ordering::Relaxed);
        self.last_frame_sent_ms.store(0, Ordering::Relaxed);
    }

    pub(crate) fn set_local_ip(&self, ip: Ipv4Addr) {
        self.discovered
            .lock()
            .expect("vrc osc discovered lock poisoned")
            .local_ip = Some(ip);
    }

    pub(crate) fn set_mdns_available(&self, available: bool) {
        self.mdns_available.store(available, Ordering::Relaxed);
    }

    pub(crate) fn mdns_available(&self) -> bool {
        self.mdns_available.load(Ordering::Relaxed)
    }

    pub(crate) fn set_started(&self, port_in: u16, output: SocketAddr, auto_source: bool) {
        self.listening_port.store(port_in, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = None;
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        if discovered.configured != Some(output) || discovered.auto_mode != auto_source {
            discovered.clear_avatar();
        }
        discovered.configured = Some(output);
        discovered.auto_mode = auto_source;
        self.avatar_query_pending
            .store(auto_source, Ordering::Relaxed);
        if !auto_source {
            discovered.targets.clear();
            discovered.selected_target_id = None;
        }
    }

    pub(crate) fn set_bind_error(&self, err: String) {
        self.reset(false, false);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = Some(err.into_boxed_str());
    }

    pub(crate) fn effective_output(&self) -> Option<(SocketAddr, bool)> {
        let discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        discovered.output().map(|addr| (addr, discovered.auto_mode))
    }

    pub(crate) fn avatar(
        &self,
        now_ms: u64,
    ) -> (Option<String>, Option<f32>, Option<f32>, Option<f32>) {
        let discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let avatar = &discovered.avatar;
        let [head, left, right] = avatar
            .poses
            .map(|pose| pose.filter(|sample| sample.is_fresh(now_ms)));
        (
            avatar.id.clone(),
            avatar.eye_height_m,
            left.zip(right).and_then(PoseSample::wrist_distance_m),
            head.map(|sample| sample.position[1]),
        )
    }

    pub(crate) fn recover_avatar(&self, fetch: impl FnOnce(SocketAddr) -> Option<String>) {
        if !self.avatar_query_pending.load(Ordering::Relaxed) {
            return;
        }
        let query = {
            let mut discovered = self
                .discovered
                .lock()
                .expect("vrc osc discovered lock poisoned");
            if !self.avatar_query_pending.swap(false, Ordering::Relaxed)
                || discovered.avatar.id.is_some()
            {
                return;
            }
            let Some(query) = discovered.selected().and_then(|target| target.query) else {
                return;
            };
            discovered.avatar.lookup_in_flight = true;
            query
        };
        let id = fetch(query);
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        // Clearing or changing clients invalidates even an already running HTTP request.
        if std::mem::take(&mut discovered.avatar.lookup_in_flight)
            && discovered.avatar.id.is_none()
            && let Some(id) = id.filter(|id| valid_game_avatar_id(id))
        {
            discovered.set_avatar_id(id);
        }
    }

    pub(crate) fn forget_avatar(&self) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        self.avatar_query_pending.store(false, Ordering::Relaxed);
        discovered.clear_avatar();
    }

    pub(super) fn ingest_avatar(&self, source: SocketAddr, packet: &OscPacket, at_ms: u64) {
        // A single bundle may put eye height before the corresponding avatar ID.
        let mut change = None;
        let mut switched_in_bundle = false;
        let mut height = None;
        let mut poses = [None; 3];
        let _ = walk_messages(packet, &mut |message| {
            match (message.address.as_str(), message.args.as_slice()) {
                ("/avatar/change", [OscArg::String(id)]) if valid_game_avatar_id(id) => {
                    if change.replace(id).is_some_and(|previous| previous != id) {
                        switched_in_bundle = true;
                        height = None;
                    }
                    poses = [None; 3];
                }
                ("/avatar/eyeheight", [OscArg::Float(value)])
                    if value.is_finite() && *value > 0.0 =>
                {
                    height = Some(*value)
                }
                (path, args) => {
                    let slot = match path {
                        HEAD_POSE => &mut poses[0],
                        LEFT_WRIST => &mut poses[1],
                        RIGHT_WRIST => &mut poses[2],
                        _ => return Ok(()),
                    };
                    *slot = PoseSample::parse(args, at_ms).or(*slot);
                }
            }
            Ok(())
        });
        if change.is_none() && height.is_none() && poses.iter().all(Option::is_none) {
            return;
        }
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        if !discovered.accepts_avatar(source) {
            return;
        }
        if discovered.avatar.source.is_some_and(|old| old != source) {
            discovered.clear_avatar();
        }
        if let Some(id) = change
            && (switched_in_bundle || discovered.avatar.id.as_ref() != Some(id))
        {
            discovered.set_avatar_id(id.clone());
            discovered.avatar.eye_height_m = None;
            discovered.avatar.poses = [None; 3];
        }
        let avatar = &mut discovered.avatar;
        avatar.source = Some(source);
        if height.is_some() {
            avatar.eye_height_m = height;
        }
        for (slot, pose) in avatar.poses.iter_mut().zip(poses) {
            if pose.is_some() {
                *slot = pose;
            }
        }
    }

    pub(crate) fn current_output(&self) -> Option<SocketAddr> {
        self.effective_output().map(|(addr, _)| addr)
    }

    /// Upserts a discovered target and returns `true` when it is newly added.
    pub(crate) fn upsert_discovered_target(
        &self,
        id: String,
        name: String,
        addr: SocketAddr,
        query: Option<SocketAddr>,
        now_ms: u64,
    ) -> bool {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let previous_output = discovered.output();
        let previous_query = discovered.selected().and_then(|target| target.query);
        let incoming = DiscoveredTarget {
            id,
            name,
            addr,
            query,
            last_seen_ms: now_ms,
        };
        let is_new = if let Some(index) = discovered.targets.iter().position(|target| {
            target.id.eq_ignore_ascii_case(&incoming.id)
                || target.name.eq_ignore_ascii_case(&incoming.name)
        }) {
            // VRChat advertises one client as both _osc._udp and _oscjson._tcp.
            let existing = &discovered.targets[index];
            let same_service = existing.id.eq_ignore_ascii_case(&incoming.id);
            if !same_service
                && (existing.addr.ip().is_loopback(), existing.query.is_some())
                    >= (addr.ip().is_loopback(), query.is_some())
            {
                return false;
            }
            if !same_service
                && discovered.selected_target_id.as_deref() == Some(existing.id.as_str())
            {
                discovered.selected_target_id = Some(incoming.id.as_str().into());
            }
            discovered.targets[index] = incoming;
            false
        } else {
            discovered.targets.push(incoming);
            discovered
                .targets
                .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
            true
        };
        self.ensure_valid_selection(&mut discovered);
        let query_changed = previous_query != discovered.selected().and_then(|target| target.query);
        let output_changed = previous_output != discovered.output();
        let source_lost = discovered
            .avatar
            .source
            .is_some_and(|source| !discovered.accepts_avatar(source));
        if query_changed || output_changed || source_lost {
            self.avatar_query_pending.store(true, Ordering::Relaxed);
        }
        if previous_query.is_some() && query_changed
            || previous_output.is_some() && output_changed
            || source_lost
        {
            discovered.clear_avatar();
        }
        is_new
    }

    pub(crate) fn remove_discovered_target(&self, id: &str) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let before = discovered.targets.len();
        discovered
            .targets
            .retain(|target| !target.id.eq_ignore_ascii_case(id));
        if discovered.targets.len() != before {
            self.ensure_valid_selection(&mut discovered);
        }
    }

    pub(crate) fn prune_discovered_targets(&self, now_ms: u64, ttl_ms: u64) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let before = discovered.targets.len();
        discovered
            .targets
            .retain(|target| now_ms.saturating_sub(target.last_seen_ms) <= ttl_ms);
        if discovered.targets.len() != before {
            self.ensure_valid_selection(&mut discovered);
        }
    }

    pub(crate) fn select_target(&self, id: &str) -> Result<SocketAddr, String> {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        let Some(target) = discovered
            .targets
            .iter()
            .find(|target| target.id.eq_ignore_ascii_case(id))
        else {
            return Err(format!("unknown OSCQuery target: {id}"));
        };
        let addr = target.addr;
        if discovered.selected_target_id.as_deref() != Some(target.id.as_str()) {
            discovered.selected_target_id = Some(target.id.as_str().into());
            discovered.clear_avatar();
            self.avatar_query_pending.store(true, Ordering::Relaxed);
        }
        Ok(addr)
    }

    pub(crate) fn snapshot_discovered_targets(&self) -> Vec<DiscoveredOscQueryTarget> {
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

    fn ensure_valid_selection(&self, discovered: &mut DiscoveredTargetsState) {
        if discovered.selected().is_none() {
            self.avatar_query_pending.store(true, Ordering::Relaxed);
            if discovered.selected_target_id.is_some() {
                discovered.clear_avatar();
            }
            discovered.selected_target_id = discovered
                .targets
                .first()
                .map(|target| target.id.as_str().into());
            discovered.awaiting_rediscovery = discovered.selected_target_id.is_none();
        }
    }

    #[inline]
    pub(super) fn stamp_ms(at: CaptureTime) -> u64 {
        (at.0.as_duration().as_millis() as u64).max(1)
    }

    #[inline]
    pub(crate) fn record_input(&self, at: CaptureTime) {
        self.last_input_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(crate) fn record_tracking(&self, at: CaptureTime) {
        self.last_tracking_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(crate) fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(Self::stamp_ms(at), Ordering::Relaxed);
    }
}

pub(super) fn walk_messages<'a>(
    packet: &'a OscPacket,
    visit: &mut impl FnMut(&'a OscMessage) -> Result<(), IngressError>,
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

pub(super) type VrChatPose = (
    &'static str,
    Bone,
    Point<WorldSpace>,
    Option<Rotation<WorldSpace, WorldSpace>>,
);

pub(super) fn vrchat_pose(message: &OscMessage) -> Option<VrChatPose> {
    let (name, bone) = match message.address.as_str() {
        HEAD_POSE | vrchat::HEAD_POSITION_PATH => ("VRChat head", Bone::Head),
        LEFT_WRIST => ("VRChat left wrist", Bone::LeftHand),
        RIGHT_WRIST => ("VRChat right wrist", Bone::RightHand),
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
    let rotation: Rotation<dangofbt_domain::UnitySpace, dangofbt_domain::UnitySpace> =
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
