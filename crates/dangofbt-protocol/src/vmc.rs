//! Virtual Motion Capture poses and VRM humanoid bind translations.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use dangofbt_domain::{Bone, BoneRegion, GltfSpace, Rotation, Vector, WorldSpace};

use crate::DecodeError;
use crate::osc::{self, OscArg, OscMessage, OscPacket};

const BONE_ADDRESS: &str = "/VMC/Ext/Bone/Pos";
const ROOT_ADDRESS: &str = "/VMC/Ext/Root/Pos";
/// VMC peer initialization request address sent when an output target is configured.
pub const INIT_REQUEST_ADDRESS: &str = "/VMC/Ext/Req";

macro_rules! unity_bones {
    ($($bone:ident $(< $parent:ident)? => [$($part:ident),+]),+ $(,)?) => {
        /// A humanoid bone name recognized by the DangoFBT VMC bridge.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum UnityBone { $($bone),+ }

        impl UnityBone {
            /// Supported bone names in parent-before-child order, starting at Hips.
            pub const ALL: &'static [Self] = &[$(Self::$bone),+];

            /// The case-sensitive spelling emitted on the wire.
            #[must_use]
            pub const fn serial(self) -> &'static str {
                match self { $(Self::$bone => stringify!($bone)),+ }
            }

            /// Resolves a bone name without requiring the sender to match its case.
            #[must_use]
            pub fn from_serial(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($bone) => Some(Self::$bone),)+
                    _ => Self::ALL.iter().copied().find(|bone| bone.serial().eq_ignore_ascii_case(name)),
                }
            }

            /// SlimeVR bones represented by this Unity joint, in routing order.
            #[must_use]
            pub const fn body_parts(self) -> &'static [Bone] {
                match self { $(Self::$bone => &[$(Bone::$part),+]),+ }
            }

            /// Parent in the Unity rig, which is rooted at the hips, not the head.
            #[must_use]
            pub const fn parent(self) -> Option<Self> {
                match self { $(Self::$bone => unity_bones!(@parent $($parent)?)),+ }
            }
        }
    };
    (@parent $parent:ident) => { Some(Self::$parent) };
    (@parent) => { None };
}

unity_bones! {
    Hips => [Hip],
    Spine < Hips => [UpperWaist, LowerWaist],
    Chest < Spine => [LowerChest],
    UpperChest < Chest => [UpperChest],
    Neck < UpperChest => [Neck],
    Head < Neck => [Head],
    LeftUpperLeg < Hips => [LeftUpperLeg],
    LeftLowerLeg < LeftUpperLeg => [LeftLowerLeg],
    LeftFoot < LeftLowerLeg => [LeftFoot],
    LeftToes < LeftFoot => [LeftBigToe, LeftIndexToe, LeftMiddleToe, LeftRingToe, LeftLittleToe],
    LeftBigToe < LeftFoot => [LeftBigToe],
    LeftIndexToe < LeftFoot => [LeftIndexToe],
    LeftMiddleToe < LeftFoot => [LeftMiddleToe],
    LeftRingToe < LeftFoot => [LeftRingToe],
    LeftLittleToe < LeftFoot => [LeftLittleToe],
    RightUpperLeg < Hips => [RightUpperLeg],
    RightLowerLeg < RightUpperLeg => [RightLowerLeg],
    RightFoot < RightLowerLeg => [RightFoot],
    RightToes < RightFoot => [RightBigToe, RightIndexToe, RightMiddleToe, RightRingToe, RightLittleToe],
    RightBigToe < RightFoot => [RightBigToe],
    RightIndexToe < RightFoot => [RightIndexToe],
    RightMiddleToe < RightFoot => [RightMiddleToe],
    RightRingToe < RightFoot => [RightRingToe],
    RightLittleToe < RightFoot => [RightLittleToe],
    LeftShoulder < UpperChest => [LeftShoulder],
    LeftUpperArm < LeftShoulder => [LeftUpperArm],
    LeftLowerArm < LeftUpperArm => [LeftLowerArm],
    LeftHand < LeftLowerArm => [LeftHand],
    LeftThumbProximal < LeftHand => [LeftThumbMetacarpal],
    LeftThumbIntermediate < LeftThumbProximal => [LeftThumbProximal],
    LeftThumbDistal < LeftThumbIntermediate => [LeftThumbDistal],
    LeftIndexProximal < LeftHand => [LeftIndexProximal],
    LeftIndexIntermediate < LeftIndexProximal => [LeftIndexIntermediate],
    LeftIndexDistal < LeftIndexIntermediate => [LeftIndexDistal],
    LeftMiddleProximal < LeftHand => [LeftMiddleProximal],
    LeftMiddleIntermediate < LeftMiddleProximal => [LeftMiddleIntermediate],
    LeftMiddleDistal < LeftMiddleIntermediate => [LeftMiddleDistal],
    LeftRingProximal < LeftHand => [LeftRingProximal],
    LeftRingIntermediate < LeftRingProximal => [LeftRingIntermediate],
    LeftRingDistal < LeftRingIntermediate => [LeftRingDistal],
    LeftLittleProximal < LeftHand => [LeftLittleProximal],
    LeftLittleIntermediate < LeftLittleProximal => [LeftLittleIntermediate],
    LeftLittleDistal < LeftLittleIntermediate => [LeftLittleDistal],
    RightShoulder < UpperChest => [RightShoulder],
    RightUpperArm < RightShoulder => [RightUpperArm],
    RightLowerArm < RightUpperArm => [RightLowerArm],
    RightHand < RightLowerArm => [RightHand],
    RightThumbProximal < RightHand => [RightThumbMetacarpal],
    RightThumbIntermediate < RightThumbProximal => [RightThumbProximal],
    RightThumbDistal < RightThumbIntermediate => [RightThumbDistal],
    RightIndexProximal < RightHand => [RightIndexProximal],
    RightIndexIntermediate < RightIndexProximal => [RightIndexIntermediate],
    RightIndexDistal < RightIndexIntermediate => [RightIndexDistal],
    RightMiddleProximal < RightHand => [RightMiddleProximal],
    RightMiddleIntermediate < RightMiddleProximal => [RightMiddleIntermediate],
    RightMiddleDistal < RightMiddleIntermediate => [RightMiddleDistal],
    RightRingProximal < RightHand => [RightRingProximal],
    RightRingIntermediate < RightRingProximal => [RightRingIntermediate],
    RightRingDistal < RightRingIntermediate => [RightRingDistal],
    RightLittleProximal < RightHand => [RightLittleProximal],
    RightLittleIntermediate < RightLittleProximal => [RightLittleIntermediate],
    RightLittleDistal < RightLittleIntermediate => [RightLittleDistal],
}

const UNITY_BONE_COUNT: usize = UnityBone::ALL.len();

/// Translation and rotation in SlimeVR axes, expressed in the address's reference frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VmcTransform {
    /// Translation in metres; the frame is parent-local for Bone and world for Root.
    pub position: Vector<WorldSpace>,
    /// Orientation in the same frame as the translation.
    pub rotation: Rotation<WorldSpace, WorldSpace>,
}

impl VmcTransform {
    /// An identity transform with no translation.
    pub const IDENTITY: Self = Self {
        position: Vector::ZERO,
        rotation: Rotation::IDENTITY,
    };

    fn compose(self, local: Self) -> Self {
        Self {
            position: self.position + self.rotation.rotate_vector(local.position),
            rotation: self.rotation * local.rotation,
        }
    }
}

impl Default for VmcTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// VMC address group identifying the source of a tracked pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmcDeviceKind {
    /// Generic `/VMC/Ext/Tracker` address.
    Tracker,
    /// Head-mounted display, `/VMC/Ext/Hmd`.
    Hmd,
    /// Controller, `/VMC/Ext/Con`.
    Con,
    /// Tracked accessory, `/VMC/Ext/Tra`.
    Tra,
}

/// Scale convention declared by a device pose's VMC address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmcDeviceScale {
    /// `/Pos` translations can be rescaled to match avatar proportions.
    Avatar,
    /// `/Pos/Local` translations are device-scale and never avatar-rescaled.
    Device,
}

/// Latest transform and address metadata for one tracked device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VmcDevicePose {
    /// Device address group of the winning pose.
    pub kind: VmcDeviceKind,
    /// Whether to rescale the translation alongside the humanoid.
    pub scale: VmcDeviceScale,
    /// Pose in SlimeVR axes.
    pub transform: VmcTransform,
}

impl VmcDevicePose {
    /// Returns this pose, rescaling position only when the address used avatar scale.
    #[must_use]
    pub fn scaled_transform(self, avatar_scale: f32) -> VmcTransform {
        if self.scale == VmcDeviceScale::Device {
            self.transform
        } else {
            VmcTransform {
                position: self.transform.position.scale(avatar_scale),
                ..self.transform
            }
        }
    }

    const fn address(self) -> &'static str {
        use VmcDeviceKind::{Con, Hmd, Tra, Tracker};
        use VmcDeviceScale::{Avatar, Device};
        match (self.kind, self.scale) {
            (Tracker, Avatar) => "/VMC/Ext/Tracker/Pos",
            (Tracker, Device) => "/VMC/Ext/Tracker/Pos/Local",
            (Hmd, Avatar) => "/VMC/Ext/Hmd/Pos",
            (Hmd, Device) => "/VMC/Ext/Hmd/Pos/Local",
            (Con, Avatar) => "/VMC/Ext/Con/Pos",
            (Con, Device) => "/VMC/Ext/Con/Pos/Local",
            (Tra, Avatar) => "/VMC/Ext/Tra/Pos",
            (Tra, Device) => "/VMC/Ext/Tra/Pos/Local",
        }
    }
}

/// A recognized VMC transform message; names borrow from the decoded OSC packet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VmcMessage<'a> {
    /// A humanoid bone transform relative to its Unity parent.
    Bone {
        /// Recognized Unity bone name.
        bone: UnityBone,
        /// Parent-local translation and rotation.
        transform: VmcTransform,
    },
    /// Avatar root transform, outside the Unity bone hierarchy.
    Root {
        /// Sender's name for the root, normally `root`.
        name: &'a str,
        /// World transform of the avatar root.
        transform: VmcTransform,
    },
    /// Tracked device transform identified by serial rather than by bone.
    Tracker {
        /// Device serial, shared across both scale conventions.
        serial: &'a str,
        /// Device kind, scale and transform.
        pose: VmcDevicePose,
    },
}

impl<'a> VmcMessage<'a> {
    /// Reads a transform, ignoring unsupported addresses, bones, or incomplete arguments.
    #[must_use]
    pub fn from_osc(message: &'a OscMessage) -> Option<Self> {
        let [OscArg::String(name), px, py, pz, qx, qy, qz, qw, ..] = message.args.as_slice() else {
            return None;
        };
        let transform = VmcTransform {
            position: Vector::new(float(px)?, float(py)?, -float(pz)?),
            rotation: Rotation::try_from_xyzw([float(qx)?, float(qy)?, -float(qz)?, -float(qw)?])
                .ok()?,
        };
        match message.address.as_str() {
            BONE_ADDRESS => Some(Self::Bone {
                bone: UnityBone::from_serial(name)?,
                transform,
            }),
            ROOT_ADDRESS => Some(Self::Root { name, transform }),
            address => {
                let (kind, path) = address.strip_prefix("/VMC/Ext/")?.split_once('/')?;
                let kind = match kind {
                    "Tracker" => VmcDeviceKind::Tracker,
                    "Hmd" => VmcDeviceKind::Hmd,
                    "Con" => VmcDeviceKind::Con,
                    "Tra" => VmcDeviceKind::Tra,
                    _ => return None,
                };
                let scale = match path {
                    "Pos" => VmcDeviceScale::Avatar,
                    "Pos/Local" => VmcDeviceScale::Device,
                    _ => return None,
                };
                Some(Self::Tracker {
                    serial: name,
                    pose: VmcDevicePose {
                        kind,
                        scale,
                        transform,
                    },
                })
            }
        }
    }

    /// Converts a transform to an owned OSC message in Unity's wire coordinate system.
    #[must_use]
    pub fn to_osc(self) -> OscMessage {
        let (address, name, transform) = match self {
            Self::Bone { bone, transform } => (BONE_ADDRESS, bone.serial(), transform),
            Self::Root { name, transform } => (ROOT_ADDRESS, name, transform),
            Self::Tracker { serial, pose } => (pose.address(), serial, pose.transform),
        };
        let [px, py, pz] = transform.position.0;
        let [qx, qy, qz, qw] = transform.rotation.xyzw();
        OscMessage {
            address: address.to_owned(),
            // VMC sends the opposite quaternion twin to VRChat OSC after the same Z mirror.
            args: vec![
                OscArg::String(name.to_owned()),
                OscArg::Float(px),
                OscArg::Float(py),
                OscArg::Float(-pz),
                OscArg::Float(qx),
                OscArg::Float(qy),
                OscArg::Float(-qz),
                OscArg::Float(-qw),
            ],
        }
    }

    /// Encodes a standalone transform into the caller's OSC output buffer without allocating an
    /// intermediate `OscMessage`.
    ///
    /// # Errors
    /// Returns an error if the message cannot be represented as OSC.
    pub fn encode(self, out: &mut Vec<u8>) -> Result<(), DecodeError> {
        let (address, args) = self.wire_fields();
        osc::encode_message_ref(address, &args, out)
    }

    fn wire_fields(self) -> (&'static str, [osc::OscArgRef<'a>; 8]) {
        let (address, name, transform) = match self {
            Self::Bone { bone, transform } => (BONE_ADDRESS, bone.serial(), transform),
            Self::Root { name, transform } => (ROOT_ADDRESS, name, transform),
            Self::Tracker { serial, pose } => (pose.address(), serial, pose.transform),
        };
        let [px, py, pz] = transform.position.0;
        let [qx, qy, qz, qw] = transform.rotation.xyzw();
        (
            address,
            [
                osc::OscArgRef::String(name),
                osc::OscArgRef::Float(px),
                osc::OscArgRef::Float(py),
                osc::OscArgRef::Float(-pz),
                osc::OscArgRef::Float(qx),
                osc::OscArgRef::Float(qy),
                osc::OscArgRef::Float(-qz),
                osc::OscArgRef::Float(-qw),
            ],
        )
    }
}

fn float(arg: &OscArg) -> Option<f32> {
    let value = match arg {
        OscArg::Int(value) => *value as f32,
        OscArg::Long(value) => *value as f32,
        OscArg::Float(value) => *value,
        OscArg::Double(value) => *value as f32,
        _ => return None,
    };
    value.is_finite().then_some(value)
}

/// Encodes transforms in the caller's order with the supplied OSC timetag (`1` is immediate),
/// writing directly into `out` without allocating an intermediate `OscBundle`.
///
/// # Errors
/// Returns an error if any message or the containing bundle cannot be represented as OSC.
pub fn encode_bundle<'a>(
    timetag: u64,
    messages: impl IntoIterator<Item = VmcMessage<'a>>,
    out: &mut Vec<u8>,
) -> Result<(), DecodeError> {
    osc::encode_bundle_with(timetag, out, |writer| {
        for message in messages {
            let (address, args) = message.wire_fields();
            writer.write_message(address, &args)?;
        }
        Ok(())
    })
}

/// Accumulates the latest VMC pose for one sender across partial messages and bundles.
#[derive(Debug, Clone, PartialEq)]
pub struct VmcFrame {
    root: VmcTransform,
    bones: [Option<VmcTransform>; UNITY_BONE_COUNT],
    trackers: BTreeMap<String, VmcDevicePose>,
}

impl Default for VmcFrame {
    fn default() -> Self {
        Self {
            root: VmcTransform::IDENTITY,
            bones: [None; UNITY_BONE_COUNT],
            trackers: BTreeMap::new(),
        }
    }
}

impl VmcFrame {
    /// Starts an empty session with an identity root.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Decodes an OSC packet and updates the entries present in it.
    ///
    /// # Errors
    /// Malformed OSC returns an error without changing the state. Unrecognized or incomplete
    /// VMC messages inside a valid OSC packet are ignored.
    pub fn decode(&mut self, bytes: &[u8]) -> Result<(), DecodeError> {
        self.ingest(&osc::decode(bytes)?);
        Ok(())
    }

    /// Applies an already-decoded packet in OSC bundle order, including child bundles.
    pub fn ingest(&mut self, packet: &OscPacket) {
        match packet {
            OscPacket::Message(message) => {
                if let Some(message) = VmcMessage::from_osc(message) {
                    self.update(message);
                }
            }
            OscPacket::Bundle(bundle) => {
                for packet in &bundle.contents {
                    self.ingest(packet);
                }
            }
        }
    }

    /// Applies one message. Device-scale poses take precedence per serial for the whole session.
    pub fn update(&mut self, message: VmcMessage<'_>) {
        match message {
            VmcMessage::Bone { bone, transform } => self.bones[bone as usize] = Some(transform),
            VmcMessage::Root { transform, .. } => self.root = transform,
            VmcMessage::Tracker { serial, pose } => match self.trackers.get_mut(serial) {
                Some(current) => {
                    if pose.scale == VmcDeviceScale::Device
                        || current.scale == VmcDeviceScale::Avatar
                    {
                        *current = pose;
                    }
                }
                None => {
                    self.trackers.insert(serial.to_owned(), pose);
                }
            },
        }
    }

    /// Most recent avatar root pose, or identity if none was sent.
    #[must_use]
    pub fn root(&self) -> VmcTransform {
        self.root
    }

    /// Most recent parent-local transform for the bone, if it has been observed.
    #[must_use]
    pub fn bone(&self, bone: UnityBone) -> Option<VmcTransform> {
        self.bones[bone as usize]
    }

    /// Tracked devices in serial order, using the winning scale convention for each serial.
    pub fn trackers(&self) -> impl Iterator<Item = (&str, &VmcDevicePose)> {
        self.trackers
            .iter()
            .map(|(serial, pose)| (serial.as_str(), pose))
    }

    /// Resolves received bones to SlimeVR world transforms, treating unobserved ancestors as identity.
    pub fn world_bones(
        &self,
        avatar_scale: f32,
    ) -> impl Iterator<Item = (UnityBone, VmcTransform)> + '_ {
        let mut model = [VmcTransform::IDENTITY; UNITY_BONE_COUNT];
        for &bone in UnityBone::ALL {
            let parent = bone.parent().map(|parent| model[parent as usize]);
            model[bone as usize] = match (parent, self.bone(bone)) {
                (Some(parent), Some(local)) => parent.compose(local),
                (Some(parent), None) => parent,
                (None, local) => local.unwrap_or_default(),
            };
        }

        // Undo Unity's T-pose arm adjustment after chaining the parent-local rotations.
        let left_rest = Rotation::from_axis_angle(Vector::Z, -FRAC_PI_2);
        let right_rest = left_rest.inverse();
        UnityBone::ALL.iter().copied().filter_map(move |bone| {
            self.bone(bone)?;
            let mut transform = self.root.compose(model[bone as usize]);
            let part = bone.body_parts()[0];
            match (part, part.region()) {
                (Bone::LeftShoulder | Bone::RightShoulder, _) => {}
                (_, BoneRegion::LeftArm | BoneRegion::LeftHand) => {
                    transform.rotation = transform.rotation * left_rest
                }
                (_, BoneRegion::RightArm | BoneRegion::RightHand) => {
                    transform.rotation = transform.rotation * right_rest
                }
                _ => {}
            }
            transform.position = transform.position.scale(avatar_scale);
            Some((bone, transform))
        })
    }
}

/// Returns the UTF-8 JSON chunk from a glTF 2.0 binary container, without copying the data.
///
/// # Errors
/// Rejects a truncated container, an invalid header, or a missing or non-UTF-8 first JSON chunk.
pub fn glb_json(glb: &[u8]) -> Result<&str, DecodeError> {
    const HEADER_BYTES: usize = 20;
    let Some((&header, rest)) = glb.split_first_chunk::<HEADER_BYTES>() else {
        return Err(DecodeError("truncated GLB header"));
    };
    let [
        b'g',
        b'l',
        b'T',
        b'F',
        2,
        0,
        0,
        0,
        a,
        b,
        c,
        d,
        e,
        f,
        g,
        h,
        b'J',
        b'S',
        b'O',
        b'N',
    ] = header
    else {
        return Err(DecodeError(
            "expected a glTF 2.0 container with a first JSON chunk",
        ));
    };
    if u32::from_le_bytes([a, b, c, d]) as usize != glb.len() {
        return Err(DecodeError("GLB container length does not match header"));
    }
    let length = u32::from_le_bytes([e, f, g, h]) as usize;
    let json = rest
        .get(..length)
        .ok_or(DecodeError("truncated GLB JSON chunk"))?;
    str::from_utf8(json).map_err(|_| DecodeError("GLB JSON chunk is not UTF-8"))
}

/// Local node translations for the recognized Unity joints in a VRM 0.x or 1.0 model.
#[derive(Debug, Clone, PartialEq)]
pub struct VrmOffsets {
    offsets: [Option<Vector<GltfSpace>>; UNITY_BONE_COUNT],
}

impl VrmOffsets {
    /// Reads humanoid bind translations from the JSON chunk of a `.vrm` or `.glb` model.
    ///
    /// # Errors
    /// Returns an error for malformed GLB, malformed model JSON or missing humanoid data.
    pub fn from_glb(glb: &[u8]) -> Result<Self, DecodeError> {
        Self::from_json(glb_json(glb)?)
    }

    /// Reads humanoid bind translations from plain glTF JSON or a standalone JSON chunk.
    ///
    /// # Errors
    /// Returns an error for malformed JSON or missing node or humanoid data.
    pub fn from_json(input: &str) -> Result<Self, DecodeError> {
        let mut json = Json { rest: input };
        let mut nodes = None;
        let mut v0 = [None; UNITY_BONE_COUNT];
        let mut v1 = [None; UNITY_BONE_COUNT];
        let mut found = false;
        json.object(|key, json| match key {
            "nodes" => {
                let mut translations = Vec::new();
                json.array(|json| {
                    let mut translation = None;
                    json.object(|key, json| {
                        if key == "translation" {
                            translation = read_translation(json)?;
                            Ok(())
                        } else {
                            json.skip(0)
                        }
                    })?;
                    translations.push(translation);
                    Ok(())
                })?;
                nodes = Some(translations);
                Ok(())
            }
            "extensions" => json.object(|key, json| {
                found |= match key {
                    "VRM" => read_vrm_extension(json, &mut v0, read_vrm0_bones)?,
                    "VRMC_vrm" => read_vrm_extension(json, &mut v1, read_vrm1_bones)?,
                    _ => {
                        json.skip(0)?;
                        false
                    }
                };
                Ok(())
            }),
            _ => json.skip(0),
        })?;
        if json.peek().is_some() {
            return Err(JSON_ERROR);
        }
        if !found {
            return Err(DecodeError("missing VRM humanoid bones"));
        }
        let nodes = nodes.ok_or(DecodeError("missing VRM nodes"))?;
        let offsets = std::array::from_fn(|i| {
            let index = v1[i].or(v0[i])?;
            nodes.get(index).copied().flatten()
        });
        Ok(Self { offsets })
    }

    /// Returns the node's local translation in the model's unmodified glTF axes, if supplied.
    #[must_use]
    pub fn offset(&self, bone: UnityBone) -> Option<Vector<GltfSpace>> {
        self.offsets[bone as usize]
    }

    /// Returns whether the VRM defines a non-zero `UpperChest` bone offset.
    #[must_use]
    pub fn has_upper_chest(&self) -> bool {
        self.offset(UnityBone::UpperChest)
            .is_some_and(|v| v.length_sq() > 0.0)
    }

    /// Floor-to-neck height along the spine chain, used to scale VMC input positions.
    #[must_use]
    pub fn vrm_height(&self) -> f32 {
        const CHAIN: [UnityBone; 5] = [
            UnityBone::Hips,
            UnityBone::Spine,
            UnityBone::Chest,
            UnityBone::UpperChest,
            UnityBone::Neck,
        ];
        CHAIN
            .iter()
            .filter_map(|&bone| self.offset(bone))
            .map(|v| v.0[1])
            .sum()
    }

    /// Floor-to-head height along the VMC output hierarchy, used for floor-relative hip scaling.
    #[must_use]
    pub fn output_rest_height(&self) -> f32 {
        self.vrm_height() + self.offset(UnityBone::Head).map_or(0.0, |v| v.0[1])
    }
}

fn read_translation(json: &mut Json<'_>) -> Result<Option<Vector<GltfSpace>>, DecodeError> {
    if json.literal("null") {
        return Ok(None);
    }
    json.expect(b'[')?;
    let x = json.number()?.parse().map_err(|_| JSON_ERROR)?;
    json.expect(b',')?;
    let y = json.number()?.parse().map_err(|_| JSON_ERROR)?;
    json.expect(b',')?;
    let z = json.number()?.parse().map_err(|_| JSON_ERROR)?;
    json.expect(b']')?;
    Ok(Some(Vector::new(x, y, z)))
}

type NodeIndices = [Option<usize>; UNITY_BONE_COUNT];

fn read_vrm_extension(
    json: &mut Json<'_>,
    bones: &mut NodeIndices,
    read_bones: impl Fn(&mut Json<'_>, &mut NodeIndices) -> Result<(), DecodeError>,
) -> Result<bool, DecodeError> {
    if json.literal("null") {
        return Ok(false);
    }
    let mut found = false;
    json.object(|key, json| {
        if key != "humanoid" {
            return json.skip(0);
        }
        json.object(|key, json| {
            if key == "humanBones" {
                found = true;
                read_bones(json, bones)
            } else {
                json.skip(0)
            }
        })
    })?;
    Ok(found)
}

fn read_vrm0_bones(json: &mut Json<'_>, bones: &mut NodeIndices) -> Result<(), DecodeError> {
    json.array(|json| {
        let mut bone = None;
        let mut node = None;
        json.object(|key, json| {
            match key {
                "bone" => bone = UnityBone::from_serial(&unescape(json.string()?)?),
                "node" => node = Some(json.number()?.parse().map_err(|_| JSON_ERROR)?),
                _ => json.skip(0)?,
            }
            Ok(())
        })?;
        if let (Some(bone), Some(node)) = (bone, node) {
            bones[bone as usize].get_or_insert(node);
        }
        Ok(())
    })
}

fn read_vrm1_bones(json: &mut Json<'_>, bones: &mut NodeIndices) -> Result<(), DecodeError> {
    json.object(|key, json| {
        let Some(bone) = vrm1_bone(key) else {
            return json.skip(0);
        };
        json.object(|key, json| {
            if key == "node" {
                bones[bone as usize] = Some(json.number()?.parse().map_err(|_| JSON_ERROR)?);
                Ok(())
            } else {
                json.skip(0)
            }
        })
    })
}

fn vrm1_bone(name: &str) -> Option<UnityBone> {
    use UnityBone::{
        LeftThumbIntermediate, LeftThumbProximal, RightThumbIntermediate, RightThumbProximal,
    };
    // VRM 1.0 names the first two thumb segments metacarpal/proximal, not proximal/intermediate.
    match UnityBone::from_serial(name) {
        Some(LeftThumbProximal) => Some(LeftThumbIntermediate),
        Some(RightThumbProximal) => Some(RightThumbIntermediate),
        Some(LeftThumbIntermediate | RightThumbIntermediate) => None,
        None if name.eq_ignore_ascii_case("leftThumbMetacarpal") => Some(LeftThumbProximal),
        None if name.eq_ignore_ascii_case("rightThumbMetacarpal") => Some(RightThumbProximal),
        other => other,
    }
}

// Walk only the model fields we need. Meshes, extras and other extensions are skipped in place.
const JSON_ERROR: DecodeError = DecodeError("invalid VRM JSON");

struct Json<'a> {
    rest: &'a str,
}

impl<'a> Json<'a> {
    fn skip_whitespace(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\r', '\n']);
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_whitespace();
        self.rest.as_bytes().first().copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.rest = &self.rest[1..];
            true
        } else {
            false
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), DecodeError> {
        self.take(byte).then_some(()).ok_or(JSON_ERROR)
    }

    fn literal(&mut self, literal: &str) -> bool {
        self.skip_whitespace();
        if let Some(rest) = self.rest.strip_prefix(literal) {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    fn object(
        &mut self,
        mut field: impl FnMut(&str, &mut Self) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        self.object_raw(|raw, json| field(&unescape(raw)?, json))
    }

    fn object_raw(
        &mut self,
        mut field: impl FnMut(&'a str, &mut Self) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        self.expect(b'{')?;
        if self.take(b'}') {
            return Ok(());
        }
        loop {
            let key = self.string()?;
            self.expect(b':')?;
            field(key, self)?;
            if self.take(b'}') {
                return Ok(());
            }
            self.expect(b',')?;
        }
    }

    fn array(
        &mut self,
        mut element: impl FnMut(&mut Self) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        self.expect(b'[')?;
        if self.take(b']') {
            return Ok(());
        }
        loop {
            element(self)?;
            if self.take(b']') {
                return Ok(());
            }
            self.expect(b',')?;
        }
    }

    fn string(&mut self) -> Result<&'a str, DecodeError> {
        self.expect(b'"')?;
        let mut bytes = self.rest.bytes().enumerate();
        while let Some((i, byte)) = bytes.next() {
            match byte {
                b'"' => {
                    let text = &self.rest[..i];
                    self.rest = &self.rest[i + 1..];
                    return Ok(text);
                }
                b'\\' => match bytes.next() {
                    Some((_, b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't')) => {}
                    Some((_, b'u')) => {
                        for _ in 0..4 {
                            if !bytes.next().is_some_and(|(_, hex)| hex.is_ascii_hexdigit()) {
                                return Err(JSON_ERROR);
                            }
                        }
                    }
                    _ => return Err(JSON_ERROR),
                },
                0..=31 => return Err(JSON_ERROR),
                _ => {}
            }
        }
        Err(JSON_ERROR)
    }

    fn number(&mut self) -> Result<&'a str, DecodeError> {
        fn digits(input: &str) -> Result<&str, DecodeError> {
            let rest = input.trim_start_matches(|c: char| c.is_ascii_digit());
            (rest.len() < input.len()).then_some(rest).ok_or(JSON_ERROR)
        }

        self.skip_whitespace();
        let unsigned = self.rest.strip_prefix('-').unwrap_or(self.rest);
        let mut rest = match unsigned.strip_prefix('0') {
            Some(rest) => rest,
            None => digits(unsigned)?,
        };
        if let Some(fraction) = rest.strip_prefix('.') {
            rest = digits(fraction)?;
        }
        if let Some(exponent) = rest.strip_prefix(['e', 'E']) {
            rest = digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent))?;
        }
        let number = &self.rest[..self.rest.len() - rest.len()];
        self.rest = rest;
        Ok(number)
    }

    fn skip(&mut self, depth: usize) -> Result<(), DecodeError> {
        if depth == 128 {
            return Err(DecodeError("VRM JSON is nested too deeply"));
        }
        match self.peek() {
            Some(b'{') => self.object_raw(|_, json| json.skip(depth + 1)),
            Some(b'[') => self.array(|json| json.skip(depth + 1)),
            Some(b'"') => self.string().map(|_| ()),
            Some(b'-' | b'0'..=b'9') => self.number().map(|_| ()),
            _ if self.literal("true") || self.literal("false") || self.literal("null") => Ok(()),
            _ => Err(JSON_ERROR),
        }
    }
}

fn unescape(raw: &str) -> Result<Cow<'_, str>, DecodeError> {
    let Some((prefix, mut escape)) = raw.split_once('\\') else {
        return Ok(Cow::Borrowed(raw));
    };
    let mut output = String::with_capacity(raw.len());
    output.push_str(prefix);
    loop {
        let (code, mut tail) = escape.split_at(1);
        let ch = match code {
            "\"" => '"',
            "\\" => '\\',
            "/" => '/',
            "b" => '\u{08}',
            "f" => '\u{0c}',
            "n" => '\n',
            "r" => '\r',
            "t" => '\t',
            "u" => {
                let (hex, rest) = tail.split_at(4);
                let first = u32::from_str_radix(hex, 16).map_err(|_| JSON_ERROR)?;
                tail = rest;
                let codepoint = if (0xd800..=0xdbff).contains(&first) {
                    let low = tail.strip_prefix("\\u").ok_or(JSON_ERROR)?;
                    let (hex, rest) = low.split_at(4);
                    let second = u32::from_str_radix(hex, 16).map_err(|_| JSON_ERROR)?;
                    if !(0xdc00..=0xdfff).contains(&second) {
                        return Err(JSON_ERROR);
                    }
                    tail = rest;
                    0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                } else {
                    first
                };
                char::from_u32(codepoint).ok_or(JSON_ERROR)?
            }
            _ => return Err(JSON_ERROR),
        };
        output.push(ch);
        if let Some((text, next)) = tail.split_once('\\') {
            output.push_str(text);
            escape = next;
        } else {
            output.push_str(tail);
            return Ok(Cow::Owned(output));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osc::OscBundle;

    const HIPS_WIRE: &[u8] = b"/VMC/Ext/Bone/Pos\0\0\0,sfffffff\0\0\0Hips\0\0\0\0\
        \x3f\x80\0\0\xc0\0\0\0\xc0\x40\0\0\x3f\0\0\0\x3f\0\0\0\x3f\0\0\0\xbf\0\0\0";
    const VRM0: &str = r#"{
        "extensions":{"VRM":{"humanoid":{"humanBones":[
            {"node":0,"bone":"hIpS","useDefaultValues":true},
            {"bone":"Spine","node":2},
            {"bone":"LeftThumbProximal","node":1},
            {"bone":"Head","node":8}
        ]}}},
        "nodes":[{"translation":[0,1.25,-0.5]}, {"translation":[1e-2,0,0]}, {"scale":[1,1,1]}]
    }"#;
    const VRM1: &str = r#"{
        "extras":{"nodes":[{"translation":[99,99,99]}],"note":"{\"extensions\": true}","flag":null},
        "nodes":[{"translation":[0,1.2e0,0]}, {"translation":[-0.25,0,0]}, {"translation":[-0.125,0,0]}, {}],
        "extensions":{"KHR_materials_unlit":{}, "VRMC_\u0076rm":{"specVersion":"1.0",
            "meta":{"name":"\uD83D\uDC08"}, "humanoid":{"humanBones":{
                "h\u0069ps":{"node":0}, "leftThumbMetacarpal":{"node":1},
                "leftThumbProximal":{"node":2}, "neck":{"node":3}
            }}}}
    }"#;

    #[test]
    fn golden_bone_bytes_and_partial_nested_bundle() {
        let hips = VmcTransform {
            position: Vector::new(1.0, -2.0, 3.0),
            rotation: Rotation::try_from_xyzw([0.5, 0.5, -0.5, 0.5]).unwrap(),
        };
        let mut bytes = Vec::new();
        VmcMessage::Bone {
            bone: UnityBone::Hips,
            transform: hips,
        }
        .encode(&mut bytes)
        .unwrap();
        assert_eq!(bytes, HIPS_WIRE);

        let mut frame = VmcFrame::new();
        frame.decode(HIPS_WIRE).unwrap();
        let root = VmcTransform {
            position: Vector::new(4.0, 1.0, -2.0),
            ..VmcTransform::IDENTITY
        };
        let bundle = OscPacket::Bundle(OscBundle {
            timetag: 1,
            contents: vec![
                OscPacket::Message(
                    VmcMessage::Root {
                        name: "root",
                        transform: root,
                    }
                    .to_osc(),
                ),
                OscPacket::Bundle(OscBundle {
                    timetag: 1,
                    contents: vec![
                        OscPacket::Message(OscMessage {
                            address: BONE_ADDRESS.to_owned(),
                            args: vec![
                                OscArg::String("sPiNe".to_owned()),
                                OscArg::Int(0),
                                OscArg::Long(1),
                                OscArg::Double(-2.0),
                                OscArg::Float(0.0),
                                OscArg::Int(0),
                                OscArg::Int(0),
                                OscArg::Float(-1.0),
                            ],
                        }),
                        OscPacket::Message(OscMessage {
                            address: BONE_ADDRESS.to_owned(),
                            args: vec![OscArg::String("Hips".to_owned())],
                        }),
                    ],
                }),
            ],
        });
        let mut next = Vec::new();
        osc::encode(&bundle, &mut next).unwrap();
        frame.decode(&next).unwrap();
        assert_eq!(frame.root(), root);
        assert_eq!(frame.bone(UnityBone::Hips), Some(hips));
        assert_eq!(
            frame.bone(UnityBone::Spine).unwrap().position.0,
            [0.0, 1.0, 2.0]
        );
        assert_eq!(frame.bone(UnityBone::Head), None);
        let world: Vec<_> = frame.world_bones(2.0).collect();
        assert_eq!(world[0].1.position.0, [10.0, -2.0, 2.0]);
        assert_eq!(world[1].1.position.0, [12.0, -6.0, 2.0]);
    }

    #[test]
    fn local_pose_wins_by_serial_in_either_order_and_across_packets() {
        use VmcDeviceKind::{Con, Hmd, Tra, Tracker};
        use VmcDeviceScale::{Avatar, Device};
        let tracker = |serial, kind, scale, x| VmcMessage::Tracker {
            serial,
            pose: VmcDevicePose {
                kind,
                scale,
                transform: VmcTransform {
                    position: Vector::new(x, 0.0, 0.0),
                    ..VmcTransform::IDENTITY
                },
            },
        };
        let mut first = Vec::new();
        encode_bundle(
            1,
            [
                tracker("A", Tra, Device, 1.0),
                tracker("B", Hmd, Avatar, 2.0),
                tracker("A", Tracker, Avatar, 9.0),
                tracker("B", Con, Device, 3.0),
                tracker("C", Hmd, Avatar, 4.0),
                tracker("D", Tracker, Avatar, 5.0),
            ],
            &mut first,
        )
        .unwrap();
        let mut frame = VmcFrame::new();
        frame.decode(&first).unwrap();
        let mut second = Vec::new();
        tracker("B", Con, Avatar, 99.0).encode(&mut second).unwrap();
        frame.decode(&second).unwrap();
        let poses: Vec<_> = frame
            .trackers()
            .map(|(serial, pose)| {
                (
                    serial,
                    pose.kind,
                    pose.scale,
                    pose.scaled_transform(2.0).position.0[0],
                )
            })
            .collect();
        assert_eq!(
            poses,
            [
                ("A", Tra, Device, 1.0),
                ("B", Con, Device, 3.0),
                ("C", Hmd, Avatar, 8.0),
                ("D", Tracker, Avatar, 10.0)
            ]
        );
    }

    #[test]
    fn reads_vrm0_humanoid_array_and_missing_node_translations() {
        let offsets = VrmOffsets::from_json(VRM0).unwrap();
        let get = |bone| offsets.offset(bone).map(|offset| offset.0);
        assert_eq!(get(UnityBone::Hips), Some([0.0, 1.25, -0.5]));
        assert_eq!(get(UnityBone::LeftThumbProximal), Some([0.01, 0.0, 0.0]));
        assert_eq!(get(UnityBone::Spine), None);
        assert_eq!(get(UnityBone::Head), None);
    }

    #[test]
    fn reads_vrm1_humanoid_object_from_only_the_glb_json_chunk() {
        let mut json = VRM1.as_bytes().to_vec();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut glb = b"glTF\x02\0\0\0".to_vec();
        glb.extend_from_slice(&(32 + json.len() as u32).to_le_bytes());
        glb.extend_from_slice(&(json.len() as u32).to_le_bytes());
        glb.extend_from_slice(b"JSON");
        glb.extend_from_slice(&json);
        glb.extend_from_slice(b"\x04\0\0\0BIN\0\xff\xfe\xff\xfe");
        assert_eq!(glb_json(&glb).unwrap().as_bytes(), json);
        let offsets = VrmOffsets::from_glb(&glb).unwrap();
        let get = |bone| offsets.offset(bone).map(|offset| offset.0);
        assert_eq!(get(UnityBone::Hips), Some([0.0, 1.2, 0.0]));
        assert_eq!(get(UnityBone::LeftThumbProximal), Some([-0.25, 0.0, 0.0]));
        assert_eq!(
            get(UnityBone::LeftThumbIntermediate),
            Some([-0.125, 0.0, 0.0])
        );
        assert_eq!(get(UnityBone::Neck), None);
        assert!(VrmOffsets::from_glb(&glb[..glb.len() - 1]).is_err());
        glb[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(VrmOffsets::from_glb(&glb).is_err());
        assert!(
            VrmOffsets::from_json(
                r#"{"nodes":[],"extras":{"extensions":{"VRM":{"humanoid":{"humanBones":[]}}}}}"#
            )
            .is_err()
        );
    }
}
