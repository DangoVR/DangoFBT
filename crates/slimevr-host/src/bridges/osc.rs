use std::net::SocketAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};

use slimevr_domain::{Bone, CaptureTime, Point, Rotation, Vector, WorldSpace};
use slimevr_protocol::osc::{OscArg, OscMessage, OscPacket, vrchat};

use crate::IngressError;
use crate::runtime::DiscoveredOscQueryTarget;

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
pub(crate) struct VrchatOscSharedState {
    pub(crate) listening_port: AtomicU16,
    pub(crate) input_error: Mutex<Option<Box<str>>>,
    pub(crate) output_target: Mutex<Option<(SocketAddr, bool)>>,
    discovered: Mutex<DiscoveredTargetsState>,
    mdns_available: AtomicBool,
    pub(crate) last_input_ms: AtomicU64,
    pub(crate) last_tracking_ms: AtomicU64,
    pub(crate) last_frame_sent_ms: AtomicU64,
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
    pub(crate) fn reset(&self) {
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

    pub(crate) fn set_bind_error(&self, err: String) {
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

    pub(crate) fn effective_output(&self) -> Option<(SocketAddr, bool)> {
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

    pub(crate) fn current_output(&self) -> Option<SocketAddr> {
        self.effective_output().map(|(addr, _)| addr)
    }

    /// Upserts a discovered target and returns `true` when it is newly added.
    pub(crate) fn upsert_discovered_target(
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
            Self::ensure_valid_selection(&mut discovered);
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
            Self::ensure_valid_selection(&mut discovered);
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
            .cloned()
        else {
            return Err(format!("unknown OSCQuery target: {id}"));
        };
        discovered.selected_target_id = Some(target.id.into_boxed_str());
        Ok(target.addr)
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

pub(super) fn walk_messages(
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

pub(super) type VrChatPose = (
    &'static str,
    Bone,
    Point<WorldSpace>,
    Option<Rotation<WorldSpace, WorldSpace>>,
);

pub(super) fn vrchat_pose(message: &OscMessage) -> Option<VrChatPose> {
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
