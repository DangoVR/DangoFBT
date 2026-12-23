//! VMC shared bridge status, VRM offset parsing, and physical pose encoding.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use dangofbt_domain::{
    Bone, BoneRegion, CaptureTime, MonoTime, Point, PoseFrame, ROUTE_VMC, Rotation, Vector,
    WorldSpace,
};
use dangofbt_host_core::{OutputAvailability, ServerLogBuffer, VmcStatusSnapshot, stamp_ms};
use dangofbt_protocol::DecodeError;
use dangofbt_protocol::osc::{self, OscArg, OscBundle, OscMessage, OscPacket};
use dangofbt_protocol::vmc::{
    INIT_REQUEST_ADDRESS, UnityBone, VmcMessage, VmcTransform, VrmOffsets,
};
use dangofbt_state::BridgeTopology;

/// Parse status of the configured VRM humanoid bone-offset JSON.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum VmcVrmStatus {
    #[default]
    None,
    Loaded,
    Error(Box<str>),
}

/// Parses optional VRM JSON into bone offsets and its status, logging any parse error.
pub fn parse_vrm_offsets(
    raw: Option<&str>,
    logs: &ServerLogBuffer,
) -> (Option<Arc<VrmOffsets>>, VmcVrmStatus) {
    let Some(json) = raw.map(str::trim).filter(|json| !json.is_empty()) else {
        return (None, VmcVrmStatus::None);
    };
    match VrmOffsets::from_json(json) {
        Ok(offsets) => (Some(Arc::new(offsets)), VmcVrmStatus::Loaded),
        Err(error) => {
            let msg = error.to_string();
            logs.warn(
                "vmc",
                format!("Failed to parse configured VRM avatar JSON: {msg}"),
            );
            (None, VmcVrmStatus::Error(msg.into_boxed_str()))
        }
    }
}

#[derive(Debug, Default)]
struct VmcOutputState {
    target: Option<SocketAddr>,
    error: Option<Box<str>>,
}

/// Shared runtime status for the VMC input/output bridge.
#[derive(Debug, Default)]
pub struct VmcSharedState {
    listening_port: AtomicU16,
    input_error: Mutex<Option<Box<str>>>,
    output: Mutex<VmcOutputState>,
    output_availability: Option<Arc<OutputAvailability>>,
    last_input_ms: AtomicU64,
    last_frame_sent_ms: AtomicU64,
    vrm_status: Mutex<VmcVrmStatus>,
}

impl VmcSharedState {
    /// Creates an idle VMC status container with no attached [`OutputAvailability`] handle.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an idle VMC status container synchronized with `output_availability`.
    #[must_use]
    pub fn with_output_availability(output_availability: Arc<OutputAvailability>) -> Self {
        Self {
            output_availability: Some(output_availability),
            ..Self::default()
        }
    }

    #[inline]
    fn sync_output_availability(&self, output: &VmcOutputState) {
        if let Some(availability) = &self.output_availability {
            availability.set_vmc_output_active(output.target.is_some() && output.error.is_none());
        }
    }

    /// Returns the currently bound UDP input port, or `0` when stopped.
    #[inline]
    #[must_use]
    pub fn listening_port(&self) -> u16 {
        self.listening_port.load(Ordering::Relaxed)
    }

    /// Returns the latest input bind error, if any.
    #[must_use]
    pub fn input_error(&self) -> Option<String> {
        self.input_error
            .lock()
            .expect("vmc input error lock poisoned")
            .as_deref()
            .map(str::to_owned)
    }

    /// Returns the monotonic millisecond stamp of the last received VMC packet (`0` if never).
    #[inline]
    #[must_use]
    pub fn last_input_ms(&self) -> u64 {
        self.last_input_ms.load(Ordering::Relaxed)
    }

    /// Returns the monotonic millisecond stamp of the last sent VMC frame (`0` if never).
    #[inline]
    #[must_use]
    pub fn last_frame_sent_ms(&self) -> u64 {
        self.last_frame_sent_ms.load(Ordering::Relaxed)
    }

    /// Returns the current VRM JSON parse status.
    #[must_use]
    pub fn vrm_status(&self) -> VmcVrmStatus {
        self.vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned")
            .clone()
    }

    /// Returns the active output target and last output error, if any.
    #[must_use]
    pub fn output_snapshot(&self) -> (Option<SocketAddr>, Option<String>) {
        let guard = self.output.lock().expect("vmc output lock poisoned");
        (guard.target, guard.error.as_deref().map(str::to_owned))
    }

    /// Projects the live VMC bridge status into a UI-facing snapshot.
    #[must_use]
    pub fn status_snapshot(&self, enabled: bool, now: MonoTime) -> VmcStatusSnapshot {
        let now_ms = stamp_ms(CaptureTime(now));
        let port = self.listening_port();
        let input_error = self.input_error();
        let (output_target, output_error) = self.output_snapshot();
        let last_input_elapsed_ms = elapsed_since_ms(now_ms, self.last_input_ms());
        let last_frame_sent_elapsed_ms = elapsed_since_ms(now_ms, self.last_frame_sent_ms());

        let input_state =
            vmc_input_state(enabled, input_error.as_deref(), port, last_input_elapsed_ms);

        let (output_state, output_address, output_port) = if !enabled {
            ("idle", None, None)
        } else if output_error.is_some() {
            (
                "error",
                output_target.map(|addr| addr.ip().to_string()),
                output_target.map(|addr| addr.port()),
            )
        } else if let Some(addr) = output_target {
            ("ready", Some(addr.ip().to_string()), Some(addr.port()))
        } else {
            ("idle", None, None)
        };

        let (vrm_state, vrm_error) = match &*self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned")
        {
            VmcVrmStatus::None => ("none", None),
            VmcVrmStatus::Loaded => ("loaded", None),
            VmcVrmStatus::Error(err) => ("error", Some(err.to_string())),
        };

        VmcStatusSnapshot {
            enabled,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            output_state,
            output_address,
            output_port,
            output_error,
            last_frame_sent_elapsed_ms,
            vrm_state,
            vrm_error,
        }
    }

    /// Resets all listener, output, timing, and VRM status fields to idle.
    pub fn reset(&self) {
        self.listening_port.store(0, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = None;
        {
            let mut output = self.output.lock().expect("vmc output lock poisoned");
            output.target = None;
            output.error = None;
            self.sync_output_availability(&output);
        }
        self.last_input_ms.store(0, Ordering::Relaxed);
        self.last_frame_sent_ms.store(0, Ordering::Relaxed);
        *self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned") = VmcVrmStatus::None;
    }

    /// Records that the VMC bridge bound `port_in` and began targeting `target`.
    pub fn set_started(&self, port_in: u16, target: SocketAddr) {
        self.listening_port.store(port_in, Ordering::Relaxed);
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = None;
        let mut output = self.output.lock().expect("vmc output lock poisoned");
        output.target = Some(target);
        output.error = None;
        self.sync_output_availability(&output);
    }

    /// Records a UDP bind or destination resolution error and marks output inactive.
    pub fn set_bind_error(&self, err: String) {
        self.listening_port.store(0, Ordering::Relaxed);
        {
            let mut output = self.output.lock().expect("vmc output lock poisoned");
            output.target = None;
            self.sync_output_availability(&output);
        }
        *self
            .input_error
            .lock()
            .expect("vmc input error lock poisoned") = Some(err.into_boxed_str());
    }

    /// Records arrival of a decoded OSC packet on the VMC listener.
    #[inline]
    pub fn record_input(&self, at: CaptureTime) {
        self.last_input_ms.store(stamp_ms(at), Ordering::Relaxed);
    }

    /// Records successful transmission of an outgoing VMC pose bundle.
    #[inline]
    pub fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(stamp_ms(at), Ordering::Relaxed);
    }

    /// Records an outgoing UDP send error and marks VMC output inactive.
    pub fn record_output_error(&self, err: String) {
        let mut output = self.output.lock().expect("vmc output lock poisoned");
        output.error = Some(err.into_boxed_str());
        self.sync_output_availability(&output);
    }

    /// Clears any recorded outgoing UDP send error and restores output availability.
    pub fn clear_output_error(&self) {
        let mut output = self.output.lock().expect("vmc output lock poisoned");
        if output.error.is_some() {
            output.error = None;
            self.sync_output_availability(&output);
        }
    }

    /// Updates the VRM JSON parse status.
    pub fn set_vrm_status(&self, status: VmcVrmStatus) {
        *self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned") = status;
    }
}

fn elapsed_since_ms(now_ms: u64, stamp: u64) -> Option<u64> {
    (stamp != 0).then(|| now_ms.saturating_sub(stamp))
}

fn vmc_input_state(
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

pub(crate) fn encode_vmc_init_request(out: &mut Vec<u8>) -> Result<(), DecodeError> {
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: INIT_REQUEST_ADDRESS.into(),
            args: Vec::new(),
        }),
        out,
    )
}

pub(crate) fn vmc_input_scale(user_height: f32, vrm: Option<&VrmOffsets>) -> f32 {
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
pub(crate) fn encode_vmc(
    frame: &PoseFrame,
    topology: &BridgeTopology,
    mirror: bool,
    fixed_hip_height: Option<f32>,
    vrm: Option<&VrmOffsets>,
    skeleton_height: f32,
    floor_level: f32,
    out: &mut Vec<u8>,
) -> Result<(), DecodeError> {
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::net::Ipv4Addr;
    use std::time::Duration;

    use dangofbt_domain::{BONE_COUNT, BoneState, PoseTime, ProfileEpoch, ROUTE_VRCHAT, Revision};
    use dangofbt_host_core::LogLevel;
    use dangofbt_protocol::vmc::VmcFrame;

    use super::*;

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
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::ZERO)),
            bones: std::array::from_fn(|_| BoneState::default()),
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
    fn parse_vrm_offsets_handles_empty_valid_and_invalid_json() {
        let logs = ServerLogBuffer::default();
        let (none_offsets, none_status) = parse_vrm_offsets(None, &logs);
        assert!(none_offsets.is_none());
        assert_eq!(none_status, VmcVrmStatus::None);

        let (blank_offsets, blank_status) = parse_vrm_offsets(Some("  \n\t "), &logs);
        assert!(blank_offsets.is_none());
        assert_eq!(blank_status, VmcVrmStatus::None);
        assert!(logs.snapshot().is_empty());

        let valid_json = r#"{
            "nodes": [{"translation": [0.0, 0.85, 0.0]}],
            "extensions": {"VRM": {"humanoid": {"humanBones": [{"bone": "hips", "node": 0}]}}}
        }"#;
        let (loaded_offsets, loaded_status) = parse_vrm_offsets(Some(valid_json), &logs);
        assert!(loaded_offsets.is_some());
        assert_eq!(loaded_status, VmcVrmStatus::Loaded);
        assert!(logs.snapshot().is_empty());

        let (bad_offsets, bad_status) = parse_vrm_offsets(Some("{invalid"), &logs);
        assert!(bad_offsets.is_none());
        assert!(matches!(bad_status, VmcVrmStatus::Error(_)));
        let entries = logs.snapshot();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].level, LogLevel::Warn);
        assert_eq!(&*entries[0].source, "vmc");
    }

    #[test]
    fn shared_state_transitions_sync_output_availability_and_status_snapshot() {
        let availability = Arc::new(OutputAvailability::default());
        let state = VmcSharedState::with_output_availability(Arc::clone(&availability));
        let t1 = MonoTime::from_elapsed(Duration::from_millis(100));
        let t2 = MonoTime::from_elapsed(Duration::from_millis(150));

        assert!(!availability.vmc_output_active());
        let idle = state.status_snapshot(false, t1);
        assert_eq!(idle.input_state, "idle");
        assert_eq!(idle.output_state, "idle");
        assert_eq!(idle.vrm_state, "none");

        let target: SocketAddr = (Ipv4Addr::LOCALHOST, 39539).into();
        state.set_started(39540, target);
        state.set_vrm_status(VmcVrmStatus::Loaded);
        assert!(availability.vmc_output_active());

        let ready = state.status_snapshot(true, t1);
        assert_eq!(ready.input_state, "ready");
        assert_eq!(ready.input_port, Some(39540));
        assert_eq!(ready.output_state, "ready");
        assert_eq!(ready.output_port, Some(39539));
        assert_eq!(ready.vrm_state, "loaded");

        state.record_input(CaptureTime(t1));
        state.record_frame_sent(CaptureTime(t1));
        let listening = state.status_snapshot(true, t2);
        assert_eq!(listening.input_state, "listening");
        assert_eq!(listening.last_input_elapsed_ms, Some(50));
        assert_eq!(listening.last_frame_sent_elapsed_ms, Some(50));

        state.record_output_error("connection refused".into());
        assert!(!availability.vmc_output_active());
        let err = state.status_snapshot(true, t2);
        assert_eq!(err.output_state, "error");
        assert_eq!(err.output_error.as_deref(), Some("connection refused"));

        state.clear_output_error();
        assert!(availability.vmc_output_active());
        assert_eq!(state.status_snapshot(true, t2).output_state, "ready");

        state.set_bind_error("addr in use".into());
        assert!(!availability.vmc_output_active());
        let bind_err = state.status_snapshot(true, t2);
        assert_eq!(bind_err.input_state, "error");
        assert_eq!(bind_err.input_port, None);
        assert_eq!(bind_err.input_error.as_deref(), Some("addr in use"));

        state.reset();
        assert!(!availability.vmc_output_active());
        assert_eq!(state.listening_port(), 0);
        assert_eq!(state.vrm_status(), VmcVrmStatus::None);
    }
}
