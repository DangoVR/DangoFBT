use std::borrow::Cow;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use slimevr_domain::{
    ActiveStatus, BONE_COUNT, Bone, ChannelIndex, Command, HardwareTrackerId, IngressEvent,
    LiveChannel, Point, PoseTime, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT, RawRotation, RawSample,
    ResetKind, Rotation, RoutingOutput as StateRoutingOutput, SensorSpace, SessionId,
    TrackerHardwareMeta, TrackerIdentity, TrackerStatus, Vector, WorldSpace,
};
use slimevr_protocol::solarxr::{
    self, AddTrackerStatus, BoneMask, BoneRouteData, BoneRoutingSettingsData, DriverIncoming,
    DriverMessage, DriverOutgoing, DriverRequest, FeedRequest, HandshakeStatus, Request, Requests,
    ResetStatus, ResetType, Response, RoutingOutput, RoutingOutputState, RoutingOutputStatusData,
    RpcResponse, TrackerData, WireVersion,
};
use slimevr_state::{
    DRIVER_SUPPORTED_BONES, OVERRIDABLE_BONES, VMC_SUPPORTED_BONES, VRC_OSC_SUPPORTED_BONES,
    required_bones,
};

use crate::{EngineHandle, IngressPort};

const MIN_FEED_INTERVAL: Duration = Duration::from_millis(16);
const MAX_RESET_DELAY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy)]
pub(crate) struct ActiveFeed {
    index: u8,
    interval: Duration,
    next_due: Instant,
}

/// Remembers the schema and active streaming feeds for subsequent bundles.
#[derive(Default)]
pub(crate) struct Session {
    version: WireVersion,
    active_feeds: Vec<ActiveFeed>,
}

impl Session {
    pub(crate) fn handle_bundle(&mut self, payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
        let driver_connected = engine.calibration_status().driver_connected;
        self.handle_bundle_with_driver(payload, engine, driver_connected)
    }

    pub(crate) fn handle_bundle_with_driver(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        driver_connected: bool,
    ) -> Vec<u8> {
        match solarxr::wire_version(payload) {
            Ok(Some(version)) => {
                self.version = version;
                let Ok(requests) = solarxr::decode_requests(payload) else {
                    return Vec::new();
                };
                dispatch(
                    requests,
                    engine,
                    version,
                    driver_connected,
                    Some(&mut self.active_feeds),
                )
            }
            Ok(None) if self.version == WireVersion::Legacy => {
                let Ok(requests) = solarxr::decode_requests(payload) else {
                    return Vec::new();
                };
                dispatch(
                    requests,
                    engine,
                    self.version,
                    driver_connected,
                    Some(&mut self.active_feeds),
                )
            }
            Ok(None) => {
                let Ok(requests) = solarxr::decode_requests(payload) else {
                    return Vec::new();
                };
                let version = requests.version.unwrap_or_default();
                dispatch(
                    requests,
                    engine,
                    version,
                    driver_connected,
                    Some(&mut self.active_feeds),
                )
            }
            Err(_) => Vec::new(),
        }
    }

    pub(crate) fn next_feed_wait(&self, now: Instant) -> Option<Duration> {
        self.active_feeds
            .iter()
            .map(|feed| feed.next_due.saturating_duration_since(now))
            .min()
    }

    pub(crate) fn poll_due_feeds(&mut self, engine: &EngineHandle, now: Instant) -> Vec<u8> {
        let mut due = Vec::new();
        for feed in &mut self.active_feeds {
            if now >= feed.next_due {
                due.push(feed.index);
                feed.next_due = now + feed.interval;
            }
        }
        if due.is_empty() {
            return Vec::new();
        }
        encode_feed_update(self.version, &[], &due, engine)
    }
}

/// Handles a standalone bundle, using the rewrite schema if it has no RPC header.
#[allow(dead_code, reason = "stateless helper retained for bundle unit tests")]
pub(crate) fn handle_bundle(payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
    let Ok(requests) = solarxr::decode_requests(payload) else {
        return Vec::new();
    };
    let version = requests.version.unwrap_or_default();
    let driver_connected = engine.calibration_status().driver_connected;
    dispatch(requests, engine, version, driver_connected, None)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnedBoneRouting {
    automatic: bool,
    route_masks: [u8; BONE_COUNT],
    driver_state: RoutingOutputState,
    vrc_state: RoutingOutputState,
    vmc_state: RoutingOutputState,
}

impl OwnedBoneRouting {
    fn capture(engine: &EngineHandle, driver_connected: bool) -> Self {
        let snapshot = engine.persistent_snapshot();
        let settings = snapshot.settings();
        let driver_enabled = settings.driver_enabled();
        let vrc_enabled = settings.vrchat_osc_enabled();
        let vmc_enabled = settings.vmc_enabled();
        let driver_active = driver_enabled && driver_connected;
        let tracked = engine.calibration_status().tracked_physical_bones;
        let route_masks =
            settings.effective_routes(tracked, driver_active, vrc_enabled, vmc_enabled);
        Self {
            automatic: settings.automatic_routing(),
            route_masks,
            driver_state: if !driver_enabled {
                RoutingOutputState::Inactive
            } else if driver_connected {
                RoutingOutputState::Active
            } else {
                RoutingOutputState::Enabled
            },
            vrc_state: if vrc_enabled {
                RoutingOutputState::Enabled
            } else {
                RoutingOutputState::Inactive
            },
            vmc_state: if vmc_enabled {
                RoutingOutputState::Enabled
            } else {
                RoutingOutputState::Inactive
            },
        }
    }

    fn route_entries(&self) -> Vec<(Bone, Vec<RoutingOutput>)> {
        Bone::ALL
            .into_iter()
            .filter_map(|bone| {
                let mask = self.route_masks[bone.index()];
                if mask == 0 {
                    return None;
                }
                let mut outs = Vec::with_capacity(3);
                if mask & ROUTE_DRIVER != 0 {
                    outs.push(RoutingOutput::Driver);
                }
                if mask & ROUTE_VRCHAT != 0 {
                    outs.push(RoutingOutput::VrcOsc);
                }
                if mask & ROUTE_VMC != 0 {
                    outs.push(RoutingOutput::Vmc);
                }
                Some((bone, outs))
            })
            .collect()
    }

    fn outputs(&self) -> [RoutingOutputStatusData<'static>; 3] {
        [
            RoutingOutputStatusData {
                output: RoutingOutput::Driver,
                accepts_bones: DRIVER_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::Driver),
                conflicting_outputs: &[RoutingOutput::VrcOsc],
                state: self.driver_state,
                overridable_bones: OVERRIDABLE_BONES,
            },
            RoutingOutputStatusData {
                output: RoutingOutput::VrcOsc,
                accepts_bones: VRC_OSC_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::VrChat),
                conflicting_outputs: &[RoutingOutput::Driver],
                state: self.vrc_state,
                overridable_bones: &[],
            },
            RoutingOutputStatusData {
                output: RoutingOutput::Vmc,
                accepts_bones: VMC_SUPPORTED_BONES,
                requires_bones: required_bones(StateRoutingOutput::Vmc),
                conflicting_outputs: &[],
                state: self.vmc_state,
                overridable_bones: &[],
            },
        ]
    }
}

const MIN_VELOCITY_WINDOW: Duration = Duration::from_millis(20);
const MAX_VELOCITY_GAP: Duration = Duration::from_millis(500);
const MAX_DRIVER_ACCEL_MPS2: f32 = 50.0;
const VELOCITY_EMA_ALPHA: f32 = 0.35;
const STATIONARY_SPEED_MPS: f32 = 0.03;
const STATIONARY_ACCEL_MPS2: f32 = 0.12;

#[derive(Debug, Clone, Default)]
struct DriverVelocityTracker {
    anchor: Option<(Instant, [f32; 3])>,
    smoothed: [f32; 3],
}

impl DriverVelocityTracker {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn observe(&mut self, now: Instant, velocity: [f32; 3]) -> Option<Vector<SensorSpace>> {
        if !velocity.iter().all(|axis| axis.is_finite()) {
            return None;
        }
        let Some((prev_at, prev_v)) = self.anchor else {
            self.anchor = Some((now, velocity));
            self.smoothed = [0.0; 3];
            return Some(Vector::ZERO);
        };
        let elapsed = now.saturating_duration_since(prev_at);
        if elapsed < MIN_VELOCITY_WINDOW {
            return Some(Vector::new(
                self.smoothed[0],
                self.smoothed[1],
                self.smoothed[2],
            ));
        }
        if elapsed > MAX_VELOCITY_GAP {
            self.anchor = Some((now, velocity));
            self.smoothed = [0.0; 3];
            return Some(Vector::ZERO);
        }
        let dt = elapsed.as_secs_f32();
        self.anchor = Some((now, velocity));
        // Match upstream remapVelocity(z, y, x).
        let raw = [
            ((velocity[2] - prev_v[2]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
            ((velocity[1] - prev_v[1]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
            ((velocity[0] - prev_v[0]) / dt).clamp(-MAX_DRIVER_ACCEL_MPS2, MAX_DRIVER_ACCEL_MPS2),
        ];
        for (smoothed, sample) in self.smoothed.iter_mut().zip(raw) {
            *smoothed += VELOCITY_EMA_ALPHA * (sample - *smoothed);
        }
        let speed_sq =
            velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2];
        let accel_sq = self.smoothed[0] * self.smoothed[0]
            + self.smoothed[1] * self.smoothed[1]
            + self.smoothed[2] * self.smoothed[2];
        if speed_sq < STATIONARY_SPEED_MPS * STATIONARY_SPEED_MPS
            && accel_sq < STATIONARY_ACCEL_MPS2 * STATIONARY_ACCEL_MPS2
        {
            self.smoothed = [0.0; 3];
        }
        Some(Vector::new(
            self.smoothed[0],
            self.smoothed[1],
            self.smoothed[2],
        ))
    }
}

#[derive(Debug, Clone)]
struct DriverTrackerState {
    channel: LiveChannel,
    hardware_id: Box<str>,
    display_name: Option<Box<str>>,
    manufacturer: Option<Box<str>>,
    intended_role: Option<Bone>,
    intended_bone_offset: Option<[f32; 3]>,
    rotation_offset: Rotation<WorldSpace, WorldSpace>,
    registered: bool,
    pending_battery_level: Option<u8>,
    velocity: DriverVelocityTracker,
}

/// Per-IPC-connection SolarXR `driver_protocol` state (SteamVR / Monado / OpenXR drivers).
pub(crate) struct DriverPeer {
    ingress: IngressPort,
    driver_name: Option<String>,
    bone_mask: Option<BoneMask>,
    session: Option<SessionId>,
    announced_available: bool,
    last_pose_seq: u64,
    next_tracker_id: u16,
    trackers: HashMap<u16, DriverTrackerState>,
    tracker_by_hw: HashMap<Box<str>, u16>,
    last_bone_battery: HashMap<Bone, (u8, bool)>,
    last_routing: Option<OwnedBoneRouting>,
}

impl DriverPeer {
    pub(crate) fn new(ingress: IngressPort) -> Self {
        Self {
            ingress,
            driver_name: None,
            bone_mask: None,
            session: None,
            announced_available: false,
            last_pose_seq: 0,
            next_tracker_id: 1,
            trackers: HashMap::new(),
            tracker_by_hw: HashMap::new(),
            last_bone_battery: HashMap::new(),
            last_routing: None,
        }
    }

    pub(crate) fn driver_name(&self) -> Option<&str> {
        self.driver_name.as_deref()
    }

    /// Emits `HandshakeAvailable` on startup/re-enable or `RejectedDisabled` when disabled.
    pub(crate) fn sync_enabled(&mut self, enabled: bool) -> Vec<u8> {
        if enabled {
            if !self.announced_available && self.driver_name.is_none() {
                self.announced_available = true;
                return solarxr::encode_driver_messages(&[DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::HandshakeAvailable,
                }]);
            }
            return Vec::new();
        }
        self.announced_available = false;
        self.last_routing = None;
        if self.driver_name.take().is_some() {
            self.bone_mask = None;
            self.close_session();
            return solarxr::encode_driver_messages(&[DriverOutgoing {
                reply_to: None,
                message: DriverMessage::HandshakeResponse(HandshakeStatus::RejectedDisabled),
            }]);
        }
        Vec::new()
    }

    /// Processes incoming `MessageBundle.driver_msgs` and returns any replies to frame.
    pub(crate) fn handle_incoming(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        other_driver_names: impl Fn(&str) -> bool,
    ) -> Vec<u8> {
        self.handle_incoming_at(payload, engine, Instant::now(), other_driver_names)
    }

    pub(crate) fn handle_incoming_at(
        &mut self,
        payload: &[u8],
        engine: &EngineHandle,
        now: Instant,
        other_driver_names: impl Fn(&str) -> bool,
    ) -> Vec<u8> {
        let Ok(requests) = solarxr::decode_requests(payload) else {
            return Vec::new();
        };
        if requests.driver.is_empty() {
            return Vec::new();
        }
        let mut replies = Vec::new();
        for DriverIncoming { tx_id, message } in requests.driver {
            match message {
                DriverRequest::HandshakeRequest {
                    driver_name,
                    bone_mask,
                } => {
                    let name = driver_name.trim();
                    let status = if name.is_empty() {
                        HandshakeStatus::RejectedUnnamed
                    } else if !engine.persistent_snapshot().settings().driver_enabled() {
                        HandshakeStatus::RejectedDisabled
                    } else if other_driver_names(name) {
                        self.driver_name = None;
                        self.bone_mask = None;
                        self.close_session();
                        HandshakeStatus::RejectedDuplicate
                    } else {
                        if self.session.is_none() {
                            match self.ingress.open_session() {
                                Ok(session) => self.session = Some(session),
                                Err(_) => {
                                    replies.push(DriverOutgoing {
                                        reply_to: tx_id,
                                        message: DriverMessage::HandshakeResponse(
                                            HandshakeStatus::RejectedDisabled,
                                        ),
                                    });
                                    continue;
                                }
                            }
                        }
                        self.driver_name = Some(name.to_owned());
                        self.bone_mask = bone_mask;
                        self.last_pose_seq = 0;
                        self.last_bone_battery.clear();
                        self.last_routing = None;
                        HandshakeStatus::Accepted
                    };
                    replies.push(DriverOutgoing {
                        reply_to: tx_id,
                        message: DriverMessage::HandshakeResponse(status),
                    });
                }
                DriverRequest::AddTrackerRequest {
                    hardware_identifier,
                    display_name,
                    manufacturer,
                    body_part,
                } => {
                    let hw_trimmed = hardware_identifier.trim();
                    let Some(session) = self.session.filter(|_| {
                        self.driver_name.is_some()
                            && !hw_trimmed.is_empty()
                            && !is_own_virtual_tracker(hw_trimmed, display_name)
                    }) else {
                        replies.push(DriverOutgoing {
                            reply_to: tx_id,
                            message: DriverMessage::AddTrackerResponse {
                                status: AddTrackerStatus::Error,
                                tracker_id: 0,
                            },
                        });
                        continue;
                    };
                    let intended_role = WireVersion::Rewrite.bone(body_part);
                    let (intended_bone_offset, rotation_offset) =
                        driver_tracker_offsets(display_name, intended_role);
                    if let Some(&existing_id) = self.tracker_by_hw.get(hw_trimmed) {
                        if let Some(state) = self.trackers.get_mut(&existing_id) {
                            state.display_name =
                                display_name.filter(|s| !s.is_empty()).map(Into::into);
                            state.manufacturer =
                                manufacturer.filter(|s| !s.is_empty()).map(Into::into);
                            state.intended_role = intended_role;
                            state.intended_bone_offset = intended_bone_offset;
                            state.rotation_offset = rotation_offset;
                            if state.registered {
                                let _ = register_driver_tracker(&self.ingress, state);
                            }
                        }
                        replies.push(DriverOutgoing {
                            reply_to: tx_id,
                            message: DriverMessage::AddTrackerResponse {
                                status: AddTrackerStatus::AlreadyExists,
                                tracker_id: existing_id,
                            },
                        });
                        continue;
                    }
                    let tracker_id = self.next_tracker_id;
                    self.next_tracker_id = self.next_tracker_id.saturating_add(1).max(1);
                    let channel = LiveChannel {
                        session,
                        channel: ChannelIndex(tracker_id),
                    };
                    let state = DriverTrackerState {
                        channel,
                        hardware_id: hw_trimmed.into(),
                        display_name: display_name.filter(|s| !s.is_empty()).map(Into::into),
                        manufacturer: manufacturer.filter(|s| !s.is_empty()).map(Into::into),
                        intended_role,
                        intended_bone_offset,
                        rotation_offset,
                        registered: false,
                        pending_battery_level: None,
                        velocity: DriverVelocityTracker::default(),
                    };
                    self.tracker_by_hw
                        .insert(state.hardware_id.clone(), tracker_id);
                    self.trackers.insert(tracker_id, state);
                    replies.push(DriverOutgoing {
                        reply_to: tx_id,
                        message: DriverMessage::AddTrackerResponse {
                            status: AddTrackerStatus::Created,
                            tracker_id,
                        },
                    });
                }
                DriverRequest::UpdateTrackerStatus { tracker_id, status } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    match status {
                        // NONE / DISCONNECTED
                        0 | 1 => {
                            state.velocity.reset();
                            if state.registered {
                                let _ =
                                    self.ingress.push_lifecycle(IngressEvent::TrackerUnpaired {
                                        channel: state.channel,
                                    });
                                state.registered = false;
                            }
                        }
                        // OK
                        2 => {
                            ensure_driver_tracker_registered(&self.ingress, state);
                            if state.registered {
                                let _ =
                                    self.ingress.push_lifecycle(IngressEvent::OcclusionChanged {
                                        channel: state.channel,
                                        occluded: false,
                                    });
                            }
                        }
                        // OCCLUDED
                        5 => {
                            ensure_driver_tracker_registered(&self.ingress, state);
                            if state.registered {
                                let _ =
                                    self.ingress.push_lifecycle(IngressEvent::OcclusionChanged {
                                        channel: state.channel,
                                        occluded: true,
                                    });
                            }
                        }
                        // BUSY / ERROR / TIMED_OUT / SLEEPING / UPDATE_REQUIRED
                        3 | 4 | 6..=8 if state.registered => {
                            let _ = self.ingress.push_lifecycle(IngressEvent::OcclusionChanged {
                                channel: state.channel,
                                occluded: true,
                            });
                        }
                        _ => {}
                    }
                }
                DriverRequest::UpdateTrackerBattery {
                    tracker_id,
                    battery_level,
                    charging: _,
                } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    let clamped = battery_level.min(100);
                    state.pending_battery_level = Some(clamped);
                    if !state.registered {
                        continue;
                    }
                    push_driver_battery(&self.ingress, state.channel, clamped);
                }
                DriverRequest::UpdateTrackerPosition {
                    tracker_id,
                    rotation,
                    position,
                    linear_velocity,
                    ..
                } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get_mut(&tracker_id) else {
                        continue;
                    };
                    if !state.registered && (rotation.is_some() || position.is_some()) {
                        ensure_driver_tracker_registered(&self.ingress, state);
                    }
                    if !state.registered {
                        continue;
                    }
                    let captured_at = self.ingress.now();
                    let accel_mps2 =
                        linear_velocity.and_then(|velocity| state.velocity.observe(now, velocity));
                    let rot = rotation.and_then(|q| {
                        let base = Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(q).ok()?;
                        let adjusted = base * state.rotation_offset;
                        Some(RawRotation::from_wire_xyzw(adjusted.xyzw()))
                    });
                    let pos = position.map(|p| Point::new(p[0], p[1], p[2]));
                    let _ = self.ingress.try_push_sample(
                        state.channel,
                        RawSample {
                            captured_at,
                            pose_time: PoseTime(captured_at.0),
                            rotation: rot,
                            position: pos,
                            accel_mps2,
                            mag_ut: None,
                        },
                    );
                }
            }
        }
        solarxr::encode_driver_messages(&replies)
    }

    /// Pushes `BoneRoutingSettingsResponse`, `SkeletonUpdate`, and changed `BoneBatteryUpdate` frames when a driver is active.
    pub(crate) fn poll_outgoing(&mut self, engine: &EngineHandle) -> Vec<u8> {
        let settings = engine.persistent_snapshot();
        let enabled = settings.settings().driver_enabled();
        let state_frame = self.sync_enabled(enabled);
        if !state_frame.is_empty() {
            return state_frame;
        }
        let Some(raw_mask) = self
            .bone_mask
            .filter(|_| enabled && self.driver_name.is_some())
        else {
            return Vec::new();
        };
        let routing = OwnedBoneRouting::capture(engine, true);
        let routing_changed = self.last_routing.as_ref() != Some(&routing);
        if routing_changed {
            self.last_routing = Some(routing.clone());
        }
        let mask = if settings.settings().driver_send_velocity() {
            raw_mask
        } else {
            raw_mask.without_velocity()
        };
        let route_entries = routing_changed.then(|| routing.route_entries());
        let route_refs: Vec<BoneRouteData<'_>> = route_entries
            .as_ref()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(bone, outs)| BoneRouteData {
                        bone: *bone,
                        outputs: outs.as_slice(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let outputs = routing.outputs();
        let routing_rpc = routing_changed.then(|| RpcResponse {
            reply_to: None,
            message: Response::BoneRoutingSettings(BoneRoutingSettingsData {
                automatic: routing.automatic,
                routes: &route_refs,
                outputs: &outputs,
            }),
        });
        let mut battery_updates = Vec::new();
        let frame = engine.with_latest_pose(|pose| {
            let pose = pose?;
            if pose.sequence == self.last_pose_seq {
                return None;
            }
            self.last_pose_seq = pose.sequence;
            let overview = engine.overview_snapshot();
            collect_bone_batteries(&overview, &mut self.last_bone_battery, &mut battery_updates);
            let mut outgoing = Vec::with_capacity(1 + battery_updates.len());
            outgoing.push(DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate { pose, mask },
            });
            for &(bone, battery_level, charging) in &battery_updates {
                outgoing.push(DriverOutgoing {
                    reply_to: None,
                    message: DriverMessage::BoneBatteryUpdate {
                        bone,
                        battery_level,
                        charging,
                    },
                });
            }
            Some(if let Some(rpc_msg) = routing_rpc {
                solarxr::encode_driver_bundle(WireVersion::Rewrite, &[rpc_msg], &outgoing)
            } else {
                solarxr::encode_driver_messages(&outgoing)
            })
        });
        if let Some(bytes) = frame {
            return bytes;
        }
        if let Some(rpc_msg) = routing_rpc {
            return solarxr::encode_driver_bundle(WireVersion::Rewrite, &[rpc_msg], &[]);
        }
        Vec::new()
    }

    fn close_session(&mut self) {
        if let Some(session) = self.session.take() {
            let _ = self
                .ingress
                .push_lifecycle(IngressEvent::SessionClosed { session });
        }
        self.trackers.clear();
        self.tracker_by_hw.clear();
        self.last_bone_battery.clear();
    }
}

impl Drop for DriverPeer {
    fn drop(&mut self) {
        self.close_session();
    }
}

fn is_own_virtual_tracker(hardware_id: &str, display_name: Option<&str>) -> bool {
    hardware_id.starts_with("human://") || display_name == Some("SlimeVR Virtual Tracker")
}

fn push_driver_battery(ingress: &IngressPort, channel: LiveChannel, battery_level: u8) {
    let _ = ingress.push_lifecycle(IngressEvent::Telemetry {
        channel,
        captured_at: ingress.now(),
        battery_pct: Some(f32::from(battery_level) / 100.0),
        // `driver_protocol.UpdateTrackerBattery` carries only percentage + charging flag,
        // never cell voltage; avoid fabricating LiPo voltages on VR headsets/controllers.
        volts: None,
        temp_c: None,
        rssi_dbm: None,
    });
}

fn ensure_driver_tracker_registered(ingress: &IngressPort, state: &mut DriverTrackerState) {
    if state.registered {
        return;
    }
    state.registered = register_driver_tracker(ingress, state);
    if state.registered
        && let Some(level) = state.pending_battery_level
    {
        push_driver_battery(ingress, state.channel, level);
    }
}

fn register_driver_tracker(ingress: &IngressPort, state: &DriverTrackerState) -> bool {
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel: state.channel,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: state.hardware_id.clone(),
            }),
            meta: TrackerHardwareMeta {
                manufacturer: Some(
                    state
                        .manufacturer
                        .clone()
                        .unwrap_or_else(|| "External".into()),
                ),
                model: state.display_name.clone(),
                protocol_version: Some(0),
                intended_role: state.intended_role,
                intended_bone_offset: state.intended_bone_offset,
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        })
        .is_ok()
}

fn driver_tracker_offsets(
    display_name: Option<&str>,
    body_part: Option<Bone>,
) -> (Option<[f32; 3]>, Rotation<WorldSpace, WorldSpace>) {
    let rot_xz = |x_deg: f32, z_deg: f32| {
        let rx = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::new(1.0, 0.0, 0.0),
            x_deg.to_radians(),
        );
        let rz = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::new(0.0, 0.0, 1.0),
            z_deg.to_radians(),
        );
        rx * rz
    };
    match display_name {
        Some("Knuckles Left") => (Some([-0.02, 0.07, 0.13]), rot_xz(26.0, 16.0)),
        Some("Knuckles Right") => (Some([0.02, 0.07, 0.13]), rot_xz(26.0, -16.0)),
        Some("Meta Quest 3 (Left Controller)" | "Oculus Quest3 (Left Controller)") => {
            (Some([-0.02, 0.07, 0.13]), rot_xz(24.5, 16.0))
        }
        Some("Meta Quest 3 (Right Controller)" | "Oculus Quest3 (Right Controller)") => {
            (Some([0.02, 0.07, 0.13]), rot_xz(24.5, -16.0))
        }
        Some("PICO 4 (Left Controller)" | "Pico Phoenix Controller left") => {
            (Some([0.01, 0.11, 0.11]), rot_xz(24.5, 8.6))
        }
        Some("PICO 4 (Right Controller)" | "Pico Phoenix Controller right") => {
            (Some([-0.01, 0.11, 0.11]), rot_xz(24.5, -8.6))
        }
        _ => match body_part {
            Some(Bone::Head) => (Some([0.0, 0.0, 0.1]), Rotation::IDENTITY),
            Some(Bone::LeftHand) => (Some([-0.02, 0.07, 0.13]), rot_xz(24.5, 16.0)),
            Some(Bone::RightHand) => (Some([0.02, 0.07, 0.13]), rot_xz(24.5, -16.0)),
            _ => (None, Rotation::IDENTITY),
        },
    }
}

const DRIVER_BATTERY_CHAINS: &[(Bone, &[Bone])] = &[
    (Bone::UpperChest, &[Bone::UpperChest, Bone::LowerChest]),
    (
        Bone::Hip,
        &[
            Bone::Hip,
            Bone::LowerWaist,
            Bone::UpperWaist,
            Bone::LowerChest,
            Bone::UpperChest,
        ],
    ),
    (Bone::LeftUpperLeg, &[Bone::LeftUpperLeg]),
    (Bone::RightUpperLeg, &[Bone::RightUpperLeg]),
    (Bone::LeftFoot, &[Bone::LeftFoot, Bone::LeftLowerLeg]),
    (Bone::RightFoot, &[Bone::RightFoot, Bone::RightLowerLeg]),
    (
        Bone::LeftShoulder,
        &[Bone::LeftShoulder, Bone::LeftUpperArm, Bone::LeftLowerArm],
    ),
    (
        Bone::RightShoulder,
        &[
            Bone::RightShoulder,
            Bone::RightUpperArm,
            Bone::RightLowerArm,
        ],
    ),
    (
        Bone::LeftUpperArm,
        &[Bone::LeftUpperArm, Bone::LeftShoulder, Bone::LeftLowerArm],
    ),
    (
        Bone::RightUpperArm,
        &[
            Bone::RightUpperArm,
            Bone::RightShoulder,
            Bone::RightLowerArm,
        ],
    ),
    (Bone::LeftHand, &[Bone::LeftHand, Bone::LeftLowerArm]),
    (Bone::RightHand, &[Bone::RightHand, Bone::RightLowerArm]),
];

fn collect_bone_batteries(
    overview: &slimevr_state::OverviewSnapshot,
    cache: &mut HashMap<Bone, (u8, bool)>,
    out: &mut Vec<(Bone, u8, bool)>,
) {
    let mut by_part: HashMap<Bone, (f32, Option<f32>)> = HashMap::new();
    for tracker in &overview.trackers {
        if matches!(
            tracker.identity,
            TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. })
        ) {
            continue;
        }
        let (Some(bone), Some(pct)) = (tracker.assigned_bone, tracker.battery_pct) else {
            continue;
        };
        by_part.entry(bone).or_insert((pct, tracker.battery_volts));
    }
    for &(bone, chain) in DRIVER_BATTERY_CHAINS {
        let Some(&(pct, volts)) = chain.iter().find_map(|part| by_part.get(part)) else {
            continue;
        };
        let level = (pct.clamp(0.0, 1.0) * 100.0).round() as u8;
        let charging = volts.is_some_and(|v| v >= 4.3);
        if cache.insert(bone, (level, charging)) != Some((level, charging)) {
            out.push((bone, level, charging));
        }
    }
}

fn dispatch(
    requests: Requests<'_>,
    engine: &EngineHandle,
    version: WireVersion,
    driver_connected: bool,
    mut active_feeds: Option<&mut Vec<ActiveFeed>>,
) -> Vec<u8> {
    let routing_data = requests
        .rpc
        .iter()
        .any(|request| matches!(request.message, Request::BoneRoutingSettings))
        .then(|| {
            let captured = OwnedBoneRouting::capture(engine, driver_connected);
            let entries = captured.route_entries();
            (captured, entries)
        });
    let route_refs: Vec<BoneRouteData<'_>> = routing_data
        .as_ref()
        .map(|(_, entries)| {
            entries
                .iter()
                .map(|(bone, outs)| BoneRouteData {
                    bone: *bone,
                    outputs: outs.as_slice(),
                })
                .collect()
        })
        .unwrap_or_default();
    let routing_outputs = routing_data
        .as_ref()
        .map(|(captured, _)| captured.outputs());

    let mut replies = Vec::with_capacity(requests.rpc.len());
    for request in requests.rpc {
        let message = match request.message {
            Request::Heartbeat => Response::Heartbeat,
            Request::Reset {
                kind,
                body_parts,
                delay,
            } => {
                if let Some(delay_secs) = delay.filter(|d| d.is_finite() && *d > 0.0) {
                    let wait = Duration::from_secs_f32(delay_secs).min(MAX_RESET_DELAY);
                    std::thread::sleep(wait);
                }
                let command = match kind {
                    ResetType::Yaw => ResetKind::Yaw,
                    ResetType::Full => ResetKind::Full,
                    ResetType::Mounting => {
                        let parts = if body_parts.is_empty() {
                            None
                        } else {
                            let Some(parts) = body_parts
                                .iter()
                                .map(|&body_part| version.bone(body_part))
                                .collect()
                            else {
                                continue;
                            };
                            Some(parts)
                        };
                        ResetKind::MountingPose { parts }
                    }
                };
                let result = engine
                    .submit_command(Command::Reset(command))
                    .and_then(|ticket| ticket.wait_blocking());
                let status = if result.is_ok() {
                    ResetStatus::Finished
                } else if version == WireVersion::Rewrite {
                    ResetStatus::Failed
                } else {
                    continue;
                };
                Response::Reset {
                    kind,
                    status,
                    body_parts,
                }
            }
            Request::SetPauseTracking(paused) => {
                let _ = engine
                    .submit_command(Command::SetPauseTracking(paused))
                    .and_then(|ticket| ticket.wait_blocking());
                continue;
            }
            Request::TrackingPauseState => Response::TrackingPauseState {
                paused: engine.overview_snapshot().tracking_paused,
            },
            Request::ClearMountingReset => {
                let _ = engine.submit_command(Command::Reset(ResetKind::ClearMounting));
                continue;
            }
            Request::StatusSystem => Response::StatusSystem,
            Request::BoneRoutingSettings => {
                let Some((captured, _)) = routing_data.as_ref() else {
                    continue;
                };
                let Some(outputs) = routing_outputs.as_ref() else {
                    continue;
                };
                Response::BoneRoutingSettings(BoneRoutingSettingsData {
                    automatic: captured.automatic,
                    routes: &route_refs,
                    outputs,
                })
            }
            _ => continue,
        };
        replies.push(RpcResponse {
            reply_to: request.tx_id,
            message,
        });
    }
    let mut feeds = Vec::new();
    let mut start_idx = 0usize;
    let now = Instant::now();
    for request in requests.feeds {
        match request {
            FeedRequest::PollDataFeed => feeds.push(0),
            FeedRequest::StartDataFeed { count } => {
                let intervals = requests
                    .feed_intervals_ms
                    .get(start_idx)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                start_idx += 1;
                feeds.extend((0..count).map(|i| i as u8));
                if let Some(active) = active_feeds.as_deref_mut() {
                    active.clear();
                    for i in 0..count {
                        let ms = intervals.get(usize::from(i)).copied().unwrap_or(0);
                        let interval = Duration::from_millis(u64::from(ms)).max(MIN_FEED_INTERVAL);
                        active.push(ActiveFeed {
                            index: i as u8,
                            interval,
                            next_due: now + interval,
                        });
                    }
                }
            }
            FeedRequest::CloseDataFeed => {
                if let Some(active) = active_feeds.as_deref_mut() {
                    active.clear();
                }
            }
        }
    }
    if feeds.is_empty() {
        return if replies.is_empty() {
            Vec::new()
        } else {
            solarxr::encode_responses(version, &replies, &[], [], None)
        };
    }
    encode_feed_update(version, &replies, &feeds, engine)
}

fn encode_feed_update(
    version: WireVersion,
    replies: &[RpcResponse<'_>],
    feeds: &[u8],
    engine: &EngineHandle,
) -> Vec<u8> {
    let overview = engine.overview_snapshot();
    engine.with_latest_pose(|pose| {
        let trackers = overview.trackers.iter().filter_map(|tracker| {
            let id = u16::try_from(tracker.key.slot).ok()?;
            let bone = pose
                .zip(tracker.assigned_bone)
                .filter(|_| tracker.status.is_present())
                .map(|(pose, bone)| &pose.bones[bone.index()]);
            Some(TrackerData {
                id,
                status: match tracker.status {
                    TrackerStatus::Active(ActiveStatus::Ok) => 2,
                    TrackerStatus::Active(ActiveStatus::Sleeping)
                        if version == WireVersion::Rewrite =>
                    {
                        7
                    }
                    TrackerStatus::Active(ActiveStatus::Sleeping | ActiveStatus::TimedOut) => 6,
                    TrackerStatus::Occluded => 5,
                    TrackerStatus::Disconnected => 1,
                    TrackerStatus::Busy => 3,
                    TrackerStatus::Error => 4,
                },
                is_imu: matches!(
                    tracker.identity,
                    TrackerIdentity::Persistent(
                        HardwareTrackerId::Udp { .. }
                            | HardwareTrackerId::HidRadio { .. }
                            | HardwareTrackerId::HidRadioV3 { .. }
                    )
                ),
                name: match &tracker.identity {
                    TrackerIdentity::Persistent(id) => Cow::Owned(id.to_string()),
                    TrackerIdentity::Ephemeral { name, .. } => Cow::Borrowed(name.as_ref()),
                },
                assigned_bone: tracker.assigned_bone,
                tps: tracker.tps,
                temperature: tracker.temp_c,
                position: bone.map(|bone| bone.head.0),
                adjusted_rotation: bone.map(|bone| bone.output_orientation.xyzw()),
            })
        });
        solarxr::encode_responses(version, replies, feeds, trackers, pose)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velocity_tracker_rejects_microsecond_ipc_bursts_and_settles_to_zero() {
        let mut tracker = DriverVelocityTracker::default();
        let t0 = Instant::now();

        // Initial packet anchors at zero acceleration.
        assert_eq!(
            tracker.observe(t0, [0.001, -0.002, 0.0005]),
            Some(Vector::ZERO)
        );

        // Queued 414 Hz poses drained from one IPC socket read (`dt = 4..28 µs`) must NOT
        // divide float jitter by microseconds to produce ~74 m/s² spikes.
        for step in 1..=8u64 {
            let jitter = (step as f32) * 0.0004;
            let accel = tracker
                .observe(
                    t0 + Duration::from_micros(step * 4),
                    [0.001 + jitter, -0.002 - jitter, 0.0005 + jitter],
                )
                .unwrap();
            assert_eq!(accel.0, [0.0, 0.0, 0.0]);
        }

        // Stationary 414 Hz updates over 200 ms with ±2 mm/s wireless pose jitter stay at exact 0.
        for tick in 1..=80u64 {
            let sign = if tick % 2 == 0 { 1.0 } else { -1.0 };
            let accel = tracker
                .observe(
                    t0 + Duration::from_micros(tick * 2_400),
                    [0.002 * sign, -0.0015 * sign, 0.002 * sign],
                )
                .unwrap();
            assert_eq!(accel.0, [0.0, 0.0, 0.0]);
        }

        // Real physical acceleration along OpenVR Z (6.0 m/s² -> remapped X) builds smoothly
        // across 25 ms windows and remains bounded.
        let base = t0 + Duration::from_millis(250);
        let _ = tracker.observe(base, [0.0, 0.0, 0.0]);
        let mut latest = [0.0f32; 3];
        for step in 1..=6u32 {
            latest = tracker
                .observe(
                    base + Duration::from_millis(u64::from(step) * 25),
                    [0.0, 0.0, 0.15 * (step as f32)],
                )
                .unwrap()
                .0;
        }
        assert!(
            latest[0] > 3.5 && latest[0] <= 6.0,
            "unexpected remapped X accel: {latest:?}"
        );
        assert!(latest[1].abs() < 1e-5 && latest[2].abs() < 1e-5);
    }

    #[test]
    fn start_and_close_data_feed_schedule_and_clear_periodic_updates() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr_solarxr_feed_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let server = crate::RunningServer::start(crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let mut session = Session::default();

        // Real StartDataFeed bundle (interval = 20ms, 2 feeds) + CloseDataFeed bundle.
        let mut start_only = Vec::new();
        let hex = "04000000b6ffffff0400000002000000300000000c00000008000c0007000800080000000000000204000000deffffff040000000000000008000e000700080008000000000000020c00000000000600080004000600000004000000020000001c0000000c00000000000600060004000600000015000600080006000600000000001400";
        for i in (0..hex.len()).step_by(2) {
            start_only.push(u8::from_str_radix(&hex[i..i + 2], 16).unwrap());
        }
        // First inspect `decode_requests` on a StartDataFeed bundle without the trailing CloseDataFeed.
        let parsed = solarxr::decode_requests(&start_only).unwrap();
        assert_eq!(parsed.feed_intervals_ms, vec![vec![20, 21]]);
        // Dispatching start+close clears active feeds.
        let _ = session.handle_bundle(&start_only, &engine);
        assert!(session.next_feed_wait(Instant::now()).is_none());

        // Manually seed active feeds via dispatch on a StartDataFeed-only request to test polling.
        let requests = solarxr::Requests {
            version: Some(WireVersion::Rewrite),
            rpc: Vec::new(),
            feeds: vec![FeedRequest::StartDataFeed { count: 2 }],
            feed_intervals_ms: vec![vec![25, 50]],
            driver: Vec::new(),
        };
        let initial = dispatch(
            requests,
            &engine,
            WireVersion::Rewrite,
            false,
            Some(&mut session.active_feeds),
        );
        assert!(!initial.is_empty());
        assert!(session.next_feed_wait(Instant::now()).is_some());

        let t_future = Instant::now() + Duration::from_millis(30);
        let due_one = session.poll_due_feeds(&engine, t_future);
        assert!(!due_one.is_empty());
        let t_later = Instant::now() + Duration::from_millis(60);
        let due_two = session.poll_due_feeds(&engine, t_later);
        assert!(!due_two.is_empty());

        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
