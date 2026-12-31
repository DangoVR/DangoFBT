//! Shared VRChat OSC bridge state, target selection, avatar ingestion, and pose parsing.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use dangofbt_domain::{
    Bone, CaptureTime, Point, ProfileEpoch, Rotation, Vector, WorldSpace, valid_game_avatar_id,
};
use dangofbt_host_core::{
    CoreHandle, DiscoveredOscQueryTarget, GameRoutingState, IngressError, OutputAvailability,
    VrchatOscStatusSnapshot, VrchatOscTrackingDataState, stamp_ms,
};
use dangofbt_protocol::osc::{OscArg, OscMessage, OscPacket, vrchat};
use dangofbt_state::{OscBridgeMode, OscBridgeSettings};

use crate::vrchat_trial::Trial;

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
    fn clear_avatar(&mut self, game_routing: Option<&Mutex<GameRoutingState>>) {
        if self.avatar.id.is_some()
            && let Some(game) = game_routing
        {
            game.lock()
                .expect("game routing lock poisoned")
                .avatar_changed(None);
        }
        self.avatar = AvatarInfo::default();
    }

    fn set_avatar_id(&mut self, id: String, game_routing: Option<&Mutex<GameRoutingState>>) {
        if let Some(game) = game_routing {
            game.lock()
                .expect("game routing lock poisoned")
                .avatar_changed(Some(&id));
        }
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

/// Shared VRChat OSC runtime state coordinating target discovery, avatar info, and status metrics.
#[derive(Debug)]
pub struct VrchatOscSharedState {
    pub binding_trial: Option<(ProfileEpoch, Arc<Trial>)>,
    pub listening_port: AtomicU16,
    pub input_error: Mutex<Option<Box<str>>>,
    oscquery_addr: Mutex<Option<SocketAddr>>,
    force_oscquery: bool,
    discovered: Mutex<DiscoveredTargetsState>,
    game_routing: Option<Arc<Mutex<GameRoutingState>>>,
    output_availability: Option<Arc<OutputAvailability>>,
    mdns_available: AtomicBool,
    avatar_query_pending: AtomicBool,
    pub last_input_ms: AtomicU64,
    pub last_tracking_ms: AtomicU64,
    pub last_frame_sent_ms: AtomicU64,
}

impl Default for VrchatOscSharedState {
    fn default() -> Self {
        Self {
            binding_trial: None,
            listening_port: AtomicU16::new(0),
            input_error: Mutex::new(None),
            oscquery_addr: Mutex::new(None),
            force_oscquery: false,
            discovered: Mutex::new(DiscoveredTargetsState::default()),
            game_routing: None,
            output_availability: None,
            mdns_available: AtomicBool::new(true),
            avatar_query_pending: AtomicBool::new(false),
            last_input_ms: AtomicU64::new(0),
            last_tracking_ms: AtomicU64::new(0),
            last_frame_sent_ms: AtomicU64::new(0),
        }
    }
}

fn elapsed_since_ms(now_ms: u64, stamp: u64) -> Option<u64> {
    (stamp != 0).then(|| now_ms.saturating_sub(stamp))
}

fn osc_input_state(
    enabled: bool,
    input_error: Option<&str>,
    port: u16,
    last_input_elapsed_ms: Option<u64>,
) -> &'static str {
    if !enabled {
        "idle"
    } else if input_error.is_some() {
        "error"
    } else if port != 0 {
        if last_input_elapsed_ms.is_some() {
            "listening"
        } else {
            "ready"
        }
    } else {
        "idle"
    }
}

impl VrchatOscSharedState {
    /// Creates shared VRChat OSC state linked to the core game-routing and output-availability handles.
    #[must_use]
    pub fn with_shared(
        game_routing: Arc<Mutex<GameRoutingState>>,
        output_availability: Arc<OutputAvailability>,
    ) -> Self {
        Self {
            game_routing: Some(game_routing),
            output_availability: Some(output_availability),
            ..Self::default()
        }
    }

    /// Configures whether OSCQuery is forced on independently of persisted VRChat OSC settings.
    #[must_use]
    pub fn with_force_oscquery(mut self, force_oscquery: bool) -> Self {
        self.force_oscquery = force_oscquery;
        self
    }

    /// Attaches a session-only VRChat binding trial scoped to `epoch`.
    #[must_use]
    pub fn with_binding_trial(mut self, epoch: ProfileEpoch, trial: Arc<Trial>) -> Self {
        self.binding_trial = Some((epoch, trial));
        self
    }

    /// Returns whether OSCQuery was forced on via startup options.
    #[must_use]
    pub fn force_oscquery(&self) -> bool {
        self.force_oscquery
    }

    /// Returns the currently bound local OSCQuery HTTP listener address, if active.
    #[must_use]
    pub fn oscquery_addr(&self) -> Option<SocketAddr> {
        *self
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned")
    }

    /// Updates the bound local OSCQuery HTTP listener address.
    pub fn set_oscquery_addr(&self, addr: Option<SocketAddr>) {
        *self
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned") = addr;
    }

    #[inline]
    fn sync_output_availability(&self, active: bool) {
        if let Some(availability) = &self.output_availability {
            availability.set_vrchat_osc_output_active(active);
        }
    }

    /// Resets bridge runtime state while optionally preserving discovered targets and avatar identity
    /// across a same-network rebind.
    pub fn reset(&self, keep_targets: bool, keep_avatar: bool) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = None;
        *self
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned") = None;
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        if !keep_targets || !keep_avatar {
            discovered.clear_avatar(self.game_routing.as_deref());
        }
        if !keep_targets {
            *discovered = DiscoveredTargetsState::default();
        }
        self.sync_output_availability(discovered.output().is_some());
        self.mdns_available.store(true, Ordering::Relaxed);
        self.last_input_ms.store(0, Ordering::Relaxed);
        self.last_tracking_ms.store(0, Ordering::Relaxed);
        self.last_frame_sent_ms.store(0, Ordering::Relaxed);
    }

    /// Records this host's active IPv4 address for matching local LAN/loopback avatar senders.
    pub fn set_local_ip(&self, ip: Ipv4Addr) {
        self.discovered
            .lock()
            .expect("vrc osc discovered lock poisoned")
            .local_ip = Some(ip);
    }

    /// Updates whether mDNS/Bonjour discovery is currently operational.
    pub fn set_mdns_available(&self, available: bool) {
        self.mdns_available.store(available, Ordering::Relaxed);
    }

    /// Returns whether mDNS/Bonjour discovery is currently operational.
    #[must_use]
    pub fn mdns_available(&self) -> bool {
        self.mdns_available.load(Ordering::Relaxed)
    }

    /// Records a bound VRChat OSC bridge listener and its output mode.
    pub fn set_started(&self, port_in: u16, output: SocketAddr, auto_source: bool) {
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
            discovered.clear_avatar(self.game_routing.as_deref());
        }
        discovered.configured = Some(output);
        discovered.auto_mode = auto_source;
        self.avatar_query_pending
            .store(auto_source, Ordering::Relaxed);
        if !auto_source {
            discovered.targets.clear();
            discovered.selected_target_id = None;
        }
        self.sync_output_availability(discovered.output().is_some());
    }

    /// Clears bridge state and records a bind failure message.
    pub fn set_bind_error(&self, err: String) {
        self.reset(false, false);
        *self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned") = Some(err.into_boxed_str());
    }

    /// Returns the active output address and whether it comes from OSCQuery auto-discovery.
    #[must_use]
    pub fn effective_output(&self) -> Option<(SocketAddr, bool)> {
        let discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        discovered.output().map(|addr| (addr, discovered.auto_mode))
    }

    /// Returns the currently selected OSC output address, if any.
    #[must_use]
    pub fn current_output(&self) -> Option<SocketAddr> {
        self.effective_output().map(|(addr, _)| addr)
    }

    /// Returns the output address to transmit tracker bundles to, suppressing transmission
    /// when OSCQuery was forced on solely for legacy pose ingress.
    #[inline]
    #[must_use]
    pub fn active_output(&self, core: &CoreHandle) -> Option<SocketAddr> {
        // Forced OSCQuery enables legacy pose ingress, not tracker transmission.
        if self.force_oscquery && !core.persistent_snapshot().settings().vrchat_osc_enabled() {
            return None;
        }
        self.current_output()
    }

    /// Returns `(avatar_id, eye_height_m, wrist_distance_m, headset_height_m)` using fresh samples at `now_ms`.
    #[must_use]
    pub fn avatar(&self, now_ms: u64) -> (Option<String>, Option<f32>, Option<f32>, Option<f32>) {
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

    /// Queries the selected OSCQuery endpoint once when an avatar ID recovery lookup is pending.
    pub fn recover_avatar(&self, fetch: impl FnOnce(SocketAddr) -> Option<String>) {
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
            discovered.set_avatar_id(id, self.game_routing.as_deref());
        }
    }

    /// Clears the active avatar and cancels any pending or in-flight OSCQuery avatar lookup.
    pub fn forget_avatar(&self) {
        let mut discovered = self
            .discovered
            .lock()
            .expect("vrc osc discovered lock poisoned");
        self.avatar_query_pending.store(false, Ordering::Relaxed);
        discovered.clear_avatar(self.game_routing.as_deref());
    }

    pub(crate) fn ingest_avatar(&self, source: SocketAddr, packet: &OscPacket, at_ms: u64) {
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
            discovered.clear_avatar(self.game_routing.as_deref());
        }
        if let Some(id) = change
            && (switched_in_bundle || discovered.avatar.id.as_ref() != Some(id))
        {
            discovered.set_avatar_id(id.clone(), self.game_routing.as_deref());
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

    /// Upserts a discovered target and returns `true` when it is newly added.
    pub fn upsert_discovered_target(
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
            discovered.clear_avatar(self.game_routing.as_deref());
        }
        self.sync_output_availability(discovered.output().is_some());
        is_new
    }

    /// Removes one discovered OSCQuery target by instance ID and updates selection.
    pub fn remove_discovered_target(&self, id: &str) {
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
            self.sync_output_availability(discovered.output().is_some());
        }
    }

    /// Removes discovered targets not refreshed within `ttl_ms` of `now_ms`.
    pub fn prune_discovered_targets(&self, now_ms: u64, ttl_ms: u64) {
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
            self.sync_output_availability(discovered.output().is_some());
        }
    }

    /// Selects a discovered OSCQuery target by instance ID, returning its UDP address.
    pub fn select_target(&self, id: &str) -> Result<SocketAddr, String> {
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
            discovered.clear_avatar(self.game_routing.as_deref());
            self.avatar_query_pending.store(true, Ordering::Relaxed);
        }
        self.sync_output_availability(discovered.output().is_some());
        Ok(addr)
    }

    /// Returns a UI-ready snapshot of all currently discovered OSCQuery targets.
    #[must_use]
    pub fn snapshot_discovered_targets(&self) -> Vec<DiscoveredOscQueryTarget> {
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
                discovered.clear_avatar(self.game_routing.as_deref());
            }
            discovered.selected_target_id = discovered
                .targets
                .first()
                .map(|target| target.id.as_str().into());
            discovered.awaiting_rediscovery = discovered.selected_target_id.is_none();
        }
    }

    /// Records the timestamp of the most recently decoded VRChat OSC UDP packet.
    #[inline]
    pub fn record_input(&self, at: CaptureTime) {
        self.last_input_ms.store(stamp_ms(at), Ordering::Relaxed);
    }

    /// Records the timestamp of the most recent incoming VRChat head/wrist tracking pose.
    #[inline]
    pub fn record_tracking(&self, at: CaptureTime) {
        self.last_tracking_ms.store(stamp_ms(at), Ordering::Relaxed);
    }

    /// Records the timestamp of the most recently transmitted VRChat tracker bundle.
    #[inline]
    pub fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(stamp_ms(at), Ordering::Relaxed);
    }

    /// Builds a live VRChat OSC status snapshot for settings UI and checklist consumers.
    #[must_use]
    pub fn status_snapshot(&self, core: &CoreHandle) -> VrchatOscStatusSnapshot {
        const TRACKING_TIMEOUT_MS: u64 = 3_000;
        const PRESENCE_TIMEOUT_MS: u64 = 5_000;

        let persisted = core.persistent_snapshot();
        let settings = persisted.settings();
        let tracking = settings.vrchat_osc_enabled();
        let enabled = self.force_oscquery || tracking || settings.vrchat_avatar_info();
        let use_oscquery = self.force_oscquery
            || matches!(
                persisted.osc_bridges()[0],
                Some(OscBridgeSettings {
                    mode: OscBridgeMode::VrChat { oscquery: true, .. },
                    ..
                })
            );
        let now_ms = (core.now().as_duration().as_millis() as u64).max(1);

        let port = self.listening_port.load(Ordering::Relaxed);
        let input_error = self
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let (avatar_id, avatar_eye_height_m, wrist_distance_m, headset_height_m) =
            if settings.vrchat_avatar_info() {
                self.avatar(now_ms)
            } else {
                (None, None, None, None)
            };
        let target = self.effective_output();
        let discovered_targets = self.snapshot_discovered_targets();
        let oscquery_addr = self.oscquery_addr();

        let last_input_elapsed_ms =
            elapsed_since_ms(now_ms, self.last_input_ms.load(Ordering::Relaxed));
        let last_tracking_elapsed_ms = tracking
            .then(|| self.last_tracking_ms.load(Ordering::Relaxed))
            .and_then(|ms| elapsed_since_ms(now_ms, ms));
        let last_frame_sent_elapsed_ms = tracking
            .then(|| self.last_frame_sent_ms.load(Ordering::Relaxed))
            .and_then(|ms| elapsed_since_ms(now_ms, ms));

        let input_state =
            osc_input_state(enabled, input_error.as_deref(), port, last_input_elapsed_ms);

        let tracking_data_state = if !tracking {
            VrchatOscTrackingDataState::Unknown
        } else if last_tracking_elapsed_ms.is_some_and(|ms| ms <= TRACKING_TIMEOUT_MS) {
            VrchatOscTrackingDataState::Received
        } else if last_input_elapsed_ms.is_some_and(|ms| ms <= PRESENCE_TIMEOUT_MS) {
            VrchatOscTrackingDataState::DisabledInVrchat
        } else {
            VrchatOscTrackingDataState::Unknown
        };

        let (output_state, output_address, output_port, target_source) = match (tracking, target) {
            (true, Some((addr, auto_src))) => (
                "ready",
                Some(addr.ip().to_string()),
                Some(addr.port()),
                if auto_src { "auto" } else { "manual" },
            ),
            _ => ("idle", None, None, "none"),
        };

        let oscquery_state = if !enabled || !use_oscquery {
            "disabled"
        } else if oscquery_addr.is_none() || !self.mdns_available() {
            "error"
        } else if !discovered_targets.is_empty() {
            "found"
        } else {
            "searching"
        };

        VrchatOscStatusSnapshot {
            enabled,
            avatar_id,
            avatar_eye_height_m,
            headset_height_m,
            wrist_distance_m,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            tracking_data_state,
            last_tracking_elapsed_ms,
            output_state,
            output_address,
            output_port,
            target_source,
            last_frame_sent_elapsed_ms,
            oscquery_state,
            oscquery_port: oscquery_addr.map(|a| a.port()),
            discovered_targets,
        }
    }
}

pub(crate) fn walk_messages<'a>(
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

pub(crate) type VrChatPose = (
    &'static str,
    Bone,
    Point<WorldSpace>,
    Option<Rotation<WorldSpace, WorldSpace>>,
);

pub(crate) fn vrchat_pose(message: &OscMessage) -> Option<VrChatPose> {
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use dangofbt_domain::{GameAvatar, GameOffsets, Metres};
    use dangofbt_protocol::osc;

    use super::*;

    #[test]
    fn vrchat_avatar_rejects_malformed_messages_and_separates_sources() {
        let state = VrchatOscSharedState::default();
        let first = "127.0.0.1:9010".parse().unwrap();
        let second = "127.0.0.1:9020".parse().unwrap();
        state.set_started(9001, first, true);
        let send = |source, path: &str, args| {
            state.ingest_avatar(
                source,
                &OscPacket::Message(OscMessage {
                    address: path.into(),
                    args,
                }),
                1,
            )
        };
        let id = || vec![OscArg::String("avtr_A".into())];
        send(first, "/avatar/change", id());
        send(first, "/avatar/eyeheight", vec![OscArg::Float(1.5)]);
        for arg in [
            OscArg::Float(0.0),
            OscArg::Float(-1.0),
            OscArg::Float(f32::NAN),
            OscArg::Float(f32::INFINITY),
            OscArg::String("2".into()),
            OscArg::Int(2),
        ] {
            send(second, "/avatar/eyeheight", vec![arg]);
        }
        for args in [
            vec![],
            vec![OscArg::String(" ".into())],
            vec![OscArg::String("".into())],
            vec![OscArg::Int(1)],
            vec![OscArg::String("avtr_B".into()), OscArg::Int(1)],
        ] {
            send(second, "/avatar/change", args);
        }
        assert_eq!(
            state.avatar(1),
            (Some("avtr_A".into()), Some(1.5), None, None)
        );
        send(second, "/avatar/eyeheight", vec![OscArg::Float(1.7)]);
        assert_eq!(state.avatar(1), (None, Some(1.7), None, None));
        state.upsert_discovered_target("one".into(), "Client A".into(), first, None, 100);
        state.upsert_discovered_target("two".into(), "Client B".into(), second, None, 100);
        assert_eq!(state.avatar(1), (None, None, None, None));
        send(first, "/avatar/change", id());
        send(second, "/avatar/eyeheight", vec![OscArg::Float(1.8)]);
        assert_eq!(state.avatar(1), (Some("avtr_A".into()), None, None, None));
        state.select_target("two").unwrap();
        assert_eq!(state.avatar(1), (None, None, None, None));
        send(second, "/avatar/change", id());
        state.remove_discovered_target("two");
        assert_eq!(state.avatar(1), (None, None, None, None));
        state.set_local_ip("192.168.1.2".parse().unwrap());
        state.upsert_discovered_target(
            "one".into(),
            "Client A".into(),
            "192.168.1.2:9010".parse().unwrap(),
            None,
            110,
        );
        send(first, "/avatar/change", id());
        assert_eq!(state.avatar(1), (Some("avtr_A".into()), None, None, None));
        state.upsert_discovered_target(
            "one".into(),
            "Client A".into(),
            "192.168.1.3:9010".parse().unwrap(),
            None,
            120,
        );
        send(first, "/avatar/change", id());
        assert_eq!(state.avatar(1), (None, None, None, None));
        state.set_started(9001, first, false);
        send("192.168.1.3:9000".parse().unwrap(), "/avatar/change", id());
        assert_eq!(state.avatar(1), (None, None, None, None));
        assert_eq!(state.current_output(), Some(first));
    }

    #[test]
    fn vrchat_headset_height_is_signed_and_expires_independently_of_eye_and_wrists() {
        let state = VrchatOscSharedState::default();
        let source = "127.0.0.1:9010".parse().unwrap();
        state.set_started(9001, source, false);
        let send = |path: &str, args, at| {
            state.ingest_avatar(
                source,
                &OscPacket::Message(OscMessage {
                    address: path.into(),
                    args,
                }),
                at,
            );
        };
        let head = "/tracking/vrsystem/head/pose";
        let pose = |y| [0.5, y, -0.5, 1.0, 2.0, 3.0].map(OscArg::Float).to_vec();
        send("/avatar/eyeheight", vec![OscArg::Float(1.5)], 1);
        send("/tracking/trackers/head/position", pose(1.8), 1);
        assert_eq!(state.avatar(1), (None, Some(1.5), None, None));
        send(head, pose(0.0), 2);
        assert_eq!(state.avatar(2).3, Some(0.0));
        send(head, pose(-0.25), 3);
        send("/tracking/vrsystem/leftwrist/pose", pose(0.0), 200);
        send("/tracking/vrsystem/rightwrist/pose", pose(0.5), 200);
        for args in [
            vec![OscArg::Float(0.0); 5],
            vec![OscArg::Float(0.0); 7],
            vec![OscArg::Int(0); 6],
            pose(f32::INFINITY),
        ] {
            send(head, args, 400);
        }
        for i in 0..6 {
            let mut args = pose(1.7);
            args[i] = OscArg::Float(f32::NAN);
            send(head, args, 400);
        }
        assert_eq!(state.avatar(503), (None, Some(1.5), Some(0.5), Some(-0.25)));
        assert_eq!(state.avatar(504), (None, Some(1.5), Some(0.5), None));
        send(head, pose(1.7), 600);
        assert_eq!(state.avatar(701), (None, Some(1.5), None, Some(1.7)));
    }

    #[test]
    fn vrchat_wrist_distance_requires_fresh_synchronized_poses_from_one_avatar() {
        let state = VrchatOscSharedState::default();
        let first = "127.0.0.1:9010".parse().unwrap();
        let second = "127.0.0.1:9020".parse().unwrap();
        state.set_started(9001, first, true);
        let send = |source, path: &str, args, at| {
            state.ingest_avatar(
                source,
                &OscPacket::Message(OscMessage {
                    address: path.into(),
                    args,
                }),
                at,
            );
        };
        let left = "/tracking/vrsystem/leftwrist/pose";
        let right = "/tracking/vrsystem/rightwrist/pose";
        let pose = || vec![OscArg::Float(0.0); 6];
        let distance = |now| state.avatar(now).2;
        send(first, left, pose(), 1);
        for args in [
            vec![OscArg::Float(0.0); 5],
            vec![OscArg::Float(0.0); 7],
            vec![OscArg::Int(0); 6],
        ] {
            send(first, right, args, 2);
            assert_eq!(distance(2), None);
        }
        for i in 0..6 {
            let mut args = pose();
            args[i] = OscArg::Float(f32::NAN);
            send(first, right, args, 2);
            assert_eq!(distance(2), None);
        }
        send(second, right, pose(), 3);
        assert_eq!(distance(3), None);
        send(second, left, pose(), 104);
        assert_eq!(distance(104), None);
        send(second, right, pose(), 204);
        assert_eq!(distance(604), Some(0.0));
        assert_eq!(distance(605), None);
        send(second, left, pose(), 606);
        send(
            second,
            "/avatar/change",
            vec![OscArg::String("avtr_A".into())],
            607,
        );
        send(second, right, pose(), 608);
        assert_eq!(distance(608), None);
        send(second, left, pose(), 609);
        assert_eq!(distance(609), Some(0.0));
        let message = |path: &str, args| {
            OscPacket::Message(OscMessage {
                address: path.into(),
                args,
            })
        };
        state.ingest_avatar(
            second,
            &OscPacket::Bundle(osc::OscBundle {
                timetag: 1,
                contents: vec![
                    message(left, pose()),
                    message("/avatar/change", vec![OscArg::String("avtr_B".into())]),
                    message(right, pose()),
                ],
            }),
            610,
        );
        assert_eq!(distance(610), None);
        state.reset(true, false);
        send(second, left, pose(), 610);
        assert_eq!(distance(610), None);
        state.upsert_discovered_target("one".into(), "Client A".into(), first, None, 611);
        state.upsert_discovered_target("two".into(), "Client B".into(), second, None, 611);
        send(second, left, pose(), 612);
        send(second, right, pose(), 612);
        send(second, "/tracking/vrsystem/head/pose", pose(), 612);
        assert_eq!(distance(612), None);
        assert_eq!(state.avatar(612).3, None);
    }

    #[test]
    fn vrchat_avatar_lookup_follows_selection_and_never_overwrites_a_live_event() {
        let state = VrchatOscSharedState::default();
        let local = "127.0.0.1:9000".parse().unwrap();
        let query = "127.0.0.1:64455".parse().unwrap();
        let other = "192.168.1.10:9000".parse().unwrap();
        let other_query = "192.168.1.10:8080".parse().unwrap();
        state.set_started(53742, local, true);
        let announce = || {
            state.upsert_discovered_target("a".into(), "A".into(), local, Some(query), 1);
            state.upsert_discovered_target("b".into(), "B".into(), other, Some(other_query), 1);
        };
        announce();
        state.recover_avatar(|addr| {
            assert_eq!(addr, query);
            None
        });
        announce();
        state.recover_avatar(|_| panic!("unsupported endpoint queried again"));
        state.select_target("b").unwrap();
        state.recover_avatar(|addr| {
            assert_eq!(addr, other_query);
            state.select_target("a").unwrap();
            Some("avtr_wrong".into())
        });
        assert_eq!(state.avatar(1).0, None);
        state.recover_avatar(|_| Some("avtr_current".into()));
        let send = |path: &str, arg| {
            state.ingest_avatar(
                "127.0.0.1:55000".parse().unwrap(),
                &OscPacket::Message(OscMessage {
                    address: path.into(),
                    args: vec![arg],
                }),
                1,
            );
        };
        send("/avatar/eyeheight", OscArg::Float(1.6));
        assert_eq!(
            state.avatar(1),
            (Some("avtr_current".into()), Some(1.6), None, None)
        );
        state.select_target("b").unwrap();
        state.select_target("a").unwrap();
        state.recover_avatar(|_| {
            send("/avatar/change", OscArg::String("avtr_live".into()));
            Some("avtr_stale".into())
        });
        assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_live"));
    }

    #[test]
    fn vrchat_ambiguous_senders_cannot_select_another_clients_proportions() {
        let state = VrchatOscSharedState::default();
        let first = "192.168.1.2:9000".parse().unwrap();
        let second = "127.0.0.1:9002".parse().unwrap();
        let sender = "127.0.0.1:54321".parse().unwrap();
        state.set_started(9001, first, true);
        state.set_local_ip("192.168.1.2".parse().unwrap());
        let send = |source, id: &str| {
            state.ingest_avatar(
                source,
                &OscPacket::Message(OscMessage {
                    address: "/avatar/change".into(),
                    args: vec![OscArg::String(id.into())],
                }),
                1,
            );
        };
        send("192.168.1.7:9000".parse().unwrap(), "avtr_remote");
        assert_eq!(state.avatar(1).0, None);
        send(sender, "avtr_a");
        state.upsert_discovered_target("a".into(), "A".into(), first, None, 10);
        assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_a"));
        state.upsert_discovered_target("b".into(), "B".into(), second, None, 20);
        send(sender, "avtr_unknown");
        assert_eq!(state.avatar(1).0, None);
        send(first, "avtr_a");
        send(second, "avtr_b");
        send(sender, "avtr_unknown");
        assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_a"));
        state.prune_discovered_targets(100, 30);
        send(sender, "avtr_late");
        assert_eq!(state.avatar(1).0, None);
        state.upsert_discovered_target("b".into(), "B".into(), second, None, 101);
        send(sender, "avtr_b");
        assert_eq!(state.avatar(1).0.as_deref(), Some("avtr_b"));
    }

    #[test]
    fn vrchat_clear_ignores_pending_and_in_flight_lookups() {
        let state = VrchatOscSharedState::default();
        let addr = "127.0.0.1:9000".parse().unwrap();
        state.set_started(9001, addr, true);
        for port in [9100, 9101] {
            let query = SocketAddr::from(([127, 0, 0, 1], port));
            state.upsert_discovered_target("a".into(), "A".into(), addr, Some(query), 1);
            if port == 9100 {
                state.forget_avatar();
                state.recover_avatar(|_| panic!("cleared before lookup"));
            } else {
                state.recover_avatar(|_| {
                    state.forget_avatar();
                    Some("avtr_old".into())
                });
            }
            assert_eq!(state.avatar(1).0, None);
        }
    }

    #[test]
    fn vrchat_restart_on_same_udp_port_replaces_the_previous_avatar() {
        let state = VrchatOscSharedState::default();
        let udp = "127.0.0.1:9000".parse().unwrap();
        state.set_started(9001, udp, true);
        for (port, id) in [(64455, "avtr_first"), (64456, "avtr_second")] {
            let query = SocketAddr::from(([127, 0, 0, 1], port));
            state.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 1);
            assert_eq!(state.avatar(1).0, None);
            state.recover_avatar(|addr| {
                assert_eq!(addr, query);
                Some(id.into())
            });
            assert_eq!(state.avatar(1).0.as_deref(), Some(id));
        }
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
            None,
            100,
        );
        // Auto-selects the first discovered target.
        assert_eq!(state.current_output(), Some(first));

        state.upsert_discovered_target(
            "VRChat-Client-2._osc._udp.local".into(),
            "VRChat-Client-2".into(),
            second,
            None,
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
    fn recovered_avatar_uses_the_active_profile_and_target_loss_drops_overrides() {
        let game_routing = Arc::new(Mutex::new(GameRoutingState::default()));
        let output_availability = Arc::new(OutputAvailability::default());
        let osc = VrchatOscSharedState::with_shared(
            Arc::clone(&game_routing),
            Arc::clone(&output_availability),
        );
        let saved_epoch = ProfileEpoch(3);
        let mut saved_offsets = GameOffsets {
            enabled: true,
            arm_percent: 110,
            ..Default::default()
        };
        saved_offsets.points[6].forward = Metres(0.04);
        let mut avatars = BTreeMap::from([("avtr_A".to_owned(), GameAvatar::default())]);
        let sync = |epoch, avatars: &BTreeMap<String, GameAvatar>| {
            game_routing
                .lock()
                .unwrap()
                .sync((epoch, saved_offsets), (avatars, true));
        };
        let effective = |epoch| game_routing.lock().unwrap().effective().offsets_for(epoch);
        let udp = "127.0.0.1:9000".parse().unwrap();
        let query = "127.0.0.1:9010".parse().unwrap();
        osc.set_started(9001, udp, true);
        assert!(!output_availability.vrchat_osc_output_active());
        sync(saved_epoch, &avatars);
        osc.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 1);
        assert!(output_availability.vrchat_osc_output_active());
        osc.recover_avatar(|_| Some("avtr_A".into()));
        assert_eq!(effective(saved_epoch).arm_percent, 100);
        assert_eq!(effective(saved_epoch).points, saved_offsets.points);
        let draft = GameOffsets {
            arm_percent: 85,
            ..saved_offsets
        };
        game_routing
            .lock()
            .unwrap()
            .preview(saved_epoch, Some(draft))
            .unwrap();
        sync(saved_epoch, &avatars);
        assert_eq!(effective(saved_epoch), draft);
        let mut points = saved_offsets.points;
        points[6].forward = Metres(-0.03);
        avatars.get_mut("avtr_A").unwrap().points = Some(points);
        sync(saved_epoch, &avatars);
        assert_eq!(effective(saved_epoch).points, points);
        avatars.get_mut("avtr_A").unwrap().proportions.arm_percent = 115;
        let next = ProfileEpoch(saved_epoch.0 + 1);
        sync(next, &avatars);
        assert_eq!(effective(next).arm_percent, 115);
        game_routing
            .lock()
            .unwrap()
            .preview(next, Some(draft))
            .unwrap();
        osc.prune_discovered_targets(100, 50);
        assert!(!output_availability.vrchat_osc_output_active());
        assert_eq!(effective(next), saved_offsets);
        osc.upsert_discovered_target("a".into(), "A".into(), udp, Some(query), 101);
        assert!(output_availability.vrchat_osc_output_active());
        osc.recover_avatar(|_| Some("avtr_A".into()));
        assert_eq!(effective(next).arm_percent, 115);
        assert_eq!(effective(next).points, points);
        osc.reset(false, false);
        assert!(!output_availability.vrchat_osc_output_active());
        assert_eq!(effective(next), saved_offsets);
    }
}
