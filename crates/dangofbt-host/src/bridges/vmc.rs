use std::net::SocketAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};

use dangofbt_domain::{
    Bone, BoneRegion, CaptureTime, Point, PoseFrame, ROUTE_VMC, Rotation, Vector, WorldSpace,
};
use dangofbt_protocol::osc::{self, OscArg, OscBundle, OscMessage, OscPacket};
use dangofbt_protocol::vmc::{
    INIT_REQUEST_ADDRESS, UnityBone, VmcMessage, VmcTransform, VrmOffsets,
};
use dangofbt_state::BridgeTopology;

use super::osc::VrchatOscSharedState;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) enum VmcVrmStatus {
    #[default]
    None,
    Loaded,
    Error(Box<str>),
}

#[derive(Debug, Default)]
pub(crate) struct VmcSharedState {
    pub(crate) listening_port: AtomicU16,
    pub(crate) input_error: Mutex<Option<Box<str>>>,
    pub(crate) output_target: Mutex<Option<SocketAddr>>,
    pub(crate) output_error: Mutex<Option<Box<str>>>,
    pub(crate) last_input_ms: AtomicU64,
    pub(crate) last_frame_sent_ms: AtomicU64,
    pub(crate) vrm_status: Mutex<VmcVrmStatus>,
}

impl VmcSharedState {
    pub(crate) fn reset(&self) {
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

    pub(crate) fn set_started(&self, port_in: u16, output: SocketAddr) {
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

    pub(crate) fn set_bind_error(&self, err: String) {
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
    pub(crate) fn record_input(&self, at: CaptureTime) {
        self.last_input_ms
            .store(VrchatOscSharedState::stamp_ms(at), Ordering::Relaxed);
    }

    #[inline]
    pub(crate) fn record_frame_sent(&self, at: CaptureTime) {
        self.last_frame_sent_ms
            .store(VrchatOscSharedState::stamp_ms(at), Ordering::Relaxed);
    }

    pub(crate) fn record_output_error(&self, err: String) {
        *self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned") = Some(err.into_boxed_str());
    }

    pub(crate) fn clear_output_error(&self) {
        let mut guard = self
            .output_error
            .lock()
            .expect("vmc output error lock poisoned");
        if guard.is_some() {
            *guard = None;
        }
    }

    pub(crate) fn set_vrm_status(&self, status: VmcVrmStatus) {
        *self
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned") = status;
    }
}

pub(super) fn encode_vmc_init_request(
    out: &mut Vec<u8>,
) -> Result<(), dangofbt_protocol::DecodeError> {
    osc::encode(
        &OscPacket::Message(OscMessage {
            address: INIT_REQUEST_ADDRESS.into(),
            args: Vec::new(),
        }),
        out,
    )
}

pub(super) fn vmc_input_scale(user_height: f32, vrm: Option<&VrmOffsets>) -> f32 {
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
pub(super) fn encode_vmc(
    frame: &PoseFrame,
    topology: &BridgeTopology,
    mirror: bool,
    fixed_hip_height: Option<f32>,
    vrm: Option<&VrmOffsets>,
    skeleton_height: f32,
    floor_level: f32,
    out: &mut Vec<u8>,
) -> Result<(), dangofbt_protocol::DecodeError> {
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

pub(super) fn vmc_hip_position(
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
