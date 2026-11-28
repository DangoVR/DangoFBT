use std::borrow::Cow;
use std::collections::HashMap;
use std::time::Instant;

use slimevr_domain::{
    ActiveStatus, Bone, ChannelIndex, Command, HardwareTrackerId, IngressEvent, LiveChannel, Point,
    PoseTime, RawRotation, RawSample, ResetKind, Rotation, SessionId, TrackerHardwareMeta,
    TrackerIdentity, TrackerStatus, Vector, WorldSpace,
};
use slimevr_protocol::solarxr::{
    self, AddTrackerStatus, BoneMask, DriverIncoming, DriverMessage, DriverOutgoing, DriverRequest,
    FeedRequest, HandshakeStatus, Request, Requests, ResetStatus, ResetType, Response, RpcResponse,
    TrackerData, WireVersion,
};

use crate::{EngineHandle, IngressPort};

/// Remembers the schema for subsequent feed-only bundles, whose headers are identical.
#[derive(Default)]
pub(crate) struct Session {
    version: WireVersion,
}

impl Session {
    pub(crate) fn handle_bundle(&mut self, payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
        match solarxr::wire_version(payload) {
            Ok(Some(version)) => {
                self.version = version;
                handle_bundle(payload, engine)
            }
            Ok(None) if self.version == WireVersion::Legacy => {
                let Ok(requests) = solarxr::decode_requests(payload) else {
                    return Vec::new();
                };
                dispatch(requests, engine, self.version)
            }
            Ok(None) => handle_bundle(payload, engine),
            Err(_) => Vec::new(),
        }
    }
}

/// Handles a standalone bundle, using the rewrite schema if it has no RPC header.
pub(crate) fn handle_bundle(payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
    let Ok(requests) = solarxr::decode_requests(payload) else {
        return Vec::new();
    };
    let version = requests.version.unwrap_or_default();
    dispatch(requests, engine, version)
}

#[derive(Debug, Clone)]
struct DriverTrackerState {
    channel: LiveChannel,
    hardware_id: Box<str>,
    display_name: Option<Box<str>>,
    manufacturer: Option<Box<str>>,
    intended_role: Option<Bone>,
    rotation_offset: Rotation<WorldSpace, WorldSpace>,
    registered: bool,
    last_velocity: Option<(Instant, [f32; 3])>,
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
                    let Some(session) = self.session.filter(|_| self.driver_name.is_some()) else {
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
                    if let Some(&existing_id) = self.tracker_by_hw.get(hardware_identifier) {
                        if let Some(state) = self.trackers.get_mut(&existing_id) {
                            state.intended_role = intended_role;
                            if !state.registered {
                                state.registered = register_driver_tracker(&self.ingress, state);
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
                    let mut state = DriverTrackerState {
                        channel,
                        hardware_id: hardware_identifier.into(),
                        display_name: display_name.filter(|s| !s.is_empty()).map(Into::into),
                        manufacturer: manufacturer.filter(|s| !s.is_empty()).map(Into::into),
                        intended_role,
                        rotation_offset: controller_rotation_offset(display_name, intended_role),
                        registered: false,
                        last_velocity: None,
                    };
                    state.registered = register_driver_tracker(&self.ingress, &state);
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
                        // DISCONNECTED
                        1 => {
                            if state.registered {
                                let _ = self.ingress.push_lifecycle(IngressEvent::TrackerUnpaired {
                                    channel: state.channel,
                                });
                                state.registered = false;
                            }
                        }
                        // OK
                        2 => {
                            if !state.registered {
                                state.registered = register_driver_tracker(&self.ingress, state);
                            }
                            let _ = self.ingress.push_lifecycle(IngressEvent::OcclusionChanged {
                                channel: state.channel,
                                occluded: false,
                            });
                        }
                        // OCCLUDED / BUSY / ERROR / TIMED_OUT / SLEEPING
                        3..=8 if state.registered => {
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
                    charging,
                } => {
                    if self.driver_name.is_none() || tracker_id == 0 {
                        continue;
                    }
                    let Some(state) = self.trackers.get(&tracker_id).filter(|s| s.registered) else {
                        continue;
                    };
                    let _ = self.ingress.push_lifecycle(IngressEvent::Telemetry {
                        channel: state.channel,
                        captured_at: self.ingress.now(),
                        battery_pct: Some(f32::from(battery_level.min(100)) / 100.0),
                        volts: Some(if charging { 4.3 } else { 3.7 }),
                        temp_c: None,
                        rssi_dbm: None,
                    });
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
                    let Some(state) = self.trackers.get_mut(&tracker_id).filter(|s| s.registered)
                    else {
                        continue;
                    };
                    let captured_at = self.ingress.now();
                    let accel_mps2 = linear_velocity.and_then(|velocity| {
                        let now = Instant::now();
                        let previous = state.last_velocity.replace((now, velocity));
                        previous.and_then(|(prev_at, prev_v)| {
                            let dt = now.duration_since(prev_at).as_secs_f32();
                            if !dt.is_finite() || dt <= 1e-6 {
                                return None;
                            }
                            let dv = [
                                (velocity[0] - prev_v[0]) / dt,
                                (velocity[1] - prev_v[1]) / dt,
                                (velocity[2] - prev_v[2]) / dt,
                            ];
                            // Match upstream remapVelocity(z, y, x).
                            Some(Vector::new(dv[2], dv[1], dv[0]))
                        })
                    });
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

    /// Pushes `SkeletonUpdate` and changed `BoneBatteryUpdate` frames when a driver is active.
    pub(crate) fn poll_outgoing(&mut self, engine: &EngineHandle) -> Vec<u8> {
        let settings = engine.persistent_snapshot();
        let enabled = settings.settings().driver_enabled();
        let state_frame = self.sync_enabled(enabled);
        if !state_frame.is_empty() {
            return state_frame;
        }
        let Some(raw_mask) = self.bone_mask.filter(|_| enabled && self.driver_name.is_some())
        else {
            return Vec::new();
        };
        let mask = if settings.settings().driver_send_velocity() {
            raw_mask
        } else {
            raw_mask.without_velocity()
        };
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
            Some(solarxr::encode_driver_messages(&outgoing))
        });
        frame.unwrap_or_default()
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
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        })
        .is_ok()
}

fn controller_rotation_offset(
    display_name: Option<&str>,
    body_part: Option<Bone>,
) -> Rotation<WorldSpace, WorldSpace> {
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
        Some("Knuckles Left") => rot_xz(26.0, 16.0),
        Some("Knuckles Right") => rot_xz(26.0, -16.0),
        Some("Meta Quest 3 (Left Controller)" | "Oculus Quest3 (Left Controller)") => {
            rot_xz(24.5, 16.0)
        }
        Some("Meta Quest 3 (Right Controller)" | "Oculus Quest3 (Right Controller)") => {
            rot_xz(24.5, -16.0)
        }
        Some("PICO 4 (Left Controller)" | "Pico Phoenix Controller left") => rot_xz(24.5, 8.6),
        Some("PICO 4 (Right Controller)" | "Pico Phoenix Controller right") => rot_xz(24.5, -8.6),
        _ => match body_part {
            Some(Bone::LeftHand) => rot_xz(24.5, 16.0),
            Some(Bone::RightHand) => rot_xz(24.5, -16.0),
            _ => Rotation::IDENTITY,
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
        &[Bone::RightShoulder, Bone::RightUpperArm, Bone::RightLowerArm],
    ),
    (
        Bone::LeftUpperArm,
        &[Bone::LeftUpperArm, Bone::LeftShoulder, Bone::LeftLowerArm],
    ),
    (
        Bone::RightUpperArm,
        &[Bone::RightUpperArm, Bone::RightShoulder, Bone::RightLowerArm],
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

fn dispatch(requests: Requests<'_>, engine: &EngineHandle, version: WireVersion) -> Vec<u8> {
    let mut replies = Vec::with_capacity(requests.rpc.len());
    for request in requests.rpc {
        let message = match request.message {
            Request::Heartbeat => Response::Heartbeat,
            Request::Reset {
                kind, body_parts, ..
            } => {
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
                let _ = engine.submit_command(Command::SetPauseTracking(paused));
                continue;
            }
            Request::ClearMountingReset => {
                let _ = engine.submit_command(Command::Reset(ResetKind::ClearMounting));
                continue;
            }
            Request::StatusSystem => Response::StatusSystem,
            _ => continue,
        };
        replies.push(RpcResponse {
            reply_to: request.tx_id,
            message,
        });
    }
    let mut feeds = Vec::new();
    for request in requests.feeds {
        match request {
            FeedRequest::PollDataFeed => feeds.push(0),
            FeedRequest::StartDataFeed { count } => feeds.extend((0..count).map(|i| i as u8)),
            FeedRequest::CloseDataFeed => {}
        }
    }
    if feeds.is_empty() {
        return if replies.is_empty() {
            Vec::new()
        } else {
            solarxr::encode_responses(version, &replies, &[], [], None)
        };
    }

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
        solarxr::encode_responses(version, &replies, &feeds, trackers, pose)
    })
}
