//! FlatBuffers MessageBundle codecs for SolarXR 0cc2fc93f and 00c38a6 (SlimeVR v21).

use std::borrow::Cow;

use dangofbt_domain::{Bone, BoneState, FallbackArmAnchor, FallbackChainTier, PoseFrame};

use crate::DecodeError;

const INVALID: DecodeError = DecodeError("invalid SolarXR FlatBuffer");

fn bytes<const N: usize>(buf: &[u8], at: usize) -> Result<[u8; N], DecodeError> {
    buf.get(at..at.checked_add(N).ok_or(INVALID)?)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(INVALID)
}

fn target(buf: &[u8], at: usize) -> Result<usize, DecodeError> {
    let offset = u32::from_le_bytes(bytes(buf, at)?) as usize;
    at.checked_add(offset)
        .filter(|&pos| offset >= 4 && pos < buf.len() && pos.is_multiple_of(4))
        .ok_or(INVALID)
}

#[derive(Debug, Clone, Copy)]
struct Table<'a> {
    buf: &'a [u8],
    pos: usize,
    object: &'a [u8],
    vtable: &'a [u8],
}

impl<'a> Table<'a> {
    fn at(buf: &'a [u8], pos: usize) -> Result<Self, DecodeError> {
        let offset = i32::from_le_bytes(bytes(buf, pos)?);
        let vt = if offset >= 0 {
            pos.checked_sub(offset as usize)
        } else {
            pos.checked_add(offset.unsigned_abs() as usize)
        }
        .filter(|&vt| vt.is_multiple_of(2))
        .ok_or(INVALID)?;
        let vsize = usize::from(u16::from_le_bytes(bytes(buf, vt)?));
        let osize = usize::from(u16::from_le_bytes(bytes(buf, vt + 2)?));
        let vend = vt.checked_add(vsize).ok_or(INVALID)?;
        let oend = pos.checked_add(osize).ok_or(INVALID)?;
        if vsize < 4 || !vsize.is_multiple_of(2) || osize < 4 || (vt < oend && pos < vend) {
            return Err(INVALID);
        }
        Ok(Self {
            buf,
            pos,
            object: buf.get(pos..oend).ok_or(INVALID)?,
            vtable: buf.get(vt..vend).ok_or(INVALID)?,
        })
    }

    fn root(buf: &'a [u8]) -> Result<Self, DecodeError> {
        Self::at(buf, target(buf, 0)?)
    }

    fn field(self, slot: usize, size: usize, align: usize) -> Result<Option<usize>, DecodeError> {
        let at = 4 + 2 * slot;
        if at >= self.vtable.len() {
            return Ok(None);
        }
        let offset = usize::from(u16::from_le_bytes(bytes(self.vtable, at)?));
        if offset == 0 {
            return Ok(None);
        }
        let field = self.pos + offset;
        if offset < 4 || offset + size > self.object.len() || !field.is_multiple_of(align) {
            return Err(INVALID);
        }
        Ok(Some(field))
    }

    fn scalar<const N: usize>(
        self,
        slot: usize,
        align: usize,
    ) -> Result<Option<[u8; N]>, DecodeError> {
        self.field(slot, N, align)?
            .map(|at| bytes(self.buf, at))
            .transpose()
    }

    fn u8(self, slot: usize) -> Result<u8, DecodeError> {
        Ok(self.scalar::<1>(slot, 1)?.unwrap_or_default()[0])
    }

    fn bool_opt(self, slot: usize) -> Result<Option<bool>, DecodeError> {
        Ok(self.scalar::<1>(slot, 1)?.map(|[byte]| byte != 0))
    }

    fn u16(self, slot: usize) -> Result<Option<u16>, DecodeError> {
        Ok(self.scalar(slot, 2)?.map(u16::from_le_bytes))
    }

    fn u32(self, slot: usize) -> Result<Option<u32>, DecodeError> {
        Ok(self.scalar(slot, 4)?.map(u32::from_le_bytes))
    }

    fn u64(self, slot: usize) -> Result<Option<u64>, DecodeError> {
        Ok(self.scalar(slot, 8)?.map(u64::from_le_bytes))
    }

    fn floats<const N: usize>(self, slot: usize) -> Result<Option<[f32; N]>, DecodeError> {
        Ok(self.field(slot, N * 4, 4)?.map(|at| {
            std::array::from_fn(|i| {
                let at = at + i * 4;
                f32::from_le_bytes(
                    self.buf[at..at + 4]
                        .try_into()
                        .expect("checked inline struct"),
                )
            })
        }))
    }

    fn reference(self, slot: usize) -> Result<Option<usize>, DecodeError> {
        self.field(slot, 4, 4)?
            .map(|at| target(self.buf, at))
            .transpose()
    }

    fn table(self, slot: usize) -> Result<Option<Self>, DecodeError> {
        self.reference(slot)?
            .map(|at| Self::at(self.buf, at))
            .transpose()
    }

    fn vector(self, slot: usize, width: usize) -> Result<Option<(usize, &'a [u8])>, DecodeError> {
        let Some(at) = self.reference(slot)? else {
            return Ok(None);
        };
        let count = u32::from_le_bytes(bytes(self.buf, at)?) as usize;
        let start = at + 4;
        let end = count
            .checked_mul(width)
            .and_then(|len| start.checked_add(len))
            .ok_or(INVALID)?;
        Ok(Some((start, self.buf.get(start..end).ok_or(INVALID)?)))
    }

    fn tables(
        self,
        slot: usize,
    ) -> Result<impl ExactSizeIterator<Item = Result<Self, DecodeError>>, DecodeError> {
        let (start, entries) = self.vector(slot, 4)?.unwrap_or_default();
        Ok((0..entries.len() / 4)
            .map(move |i| Self::at(self.buf, target(self.buf, start + 4 * i)?)))
    }

    fn bytes(self, slot: usize) -> Result<&'a [u8], DecodeError> {
        Ok(self.vector(slot, 1)?.unwrap_or_default().1)
    }

    fn string(self, slot: usize) -> Result<Option<&'a str>, DecodeError> {
        self.vector(slot, 1)?
            .map(|(start, text)| {
                if self.buf.get(start + text.len()) != Some(&0) {
                    return Err(INVALID);
                }
                str::from_utf8(text).map_err(|_| INVALID)
            })
            .transpose()
    }
}

#[derive(Clone, Copy)]
enum Field {
    Absent,
    Byte(u8),
    Short(u16),
    Word(u32),
    Quad(u64),
    Vec3([f32; 3]),
    Quat([f32; 4]),
    Ref(usize),
}

use Field::{Absent, Byte, Quad, Quat, Ref, Short, Vec3, Word};

impl Field {
    fn layout(self) -> (usize, usize) {
        match self {
            Absent => (0, 1),
            Byte(_) => (1, 1),
            Short(_) => (2, 2),
            Word(_) | Ref(_) => (4, 4),
            Quad(_) => (8, 8),
            Vec3(_) => (12, 4),
            Quat(_) => (16, 4),
        }
    }
}

// End-relative positions are stable while prepending. Store the bytes reversed so
// construction only appends and finishing reverses once, without shifting tables.
struct FbBuilder {
    buf: Vec<u8>,
    max_align: usize,
}

impl FbBuilder {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            max_align: 4,
        }
    }

    fn prepend(&mut self, bytes: &[u8]) {
        self.buf.extend(bytes.iter().rev());
    }

    fn align(&mut self, align: usize) {
        self.buf.resize(self.buf.len().next_multiple_of(align), 0);
    }

    fn offset(&mut self, target: usize) {
        self.prepend(&((self.buf.len() + 4 - target) as u32).to_le_bytes());
    }

    fn table<const N: usize>(&mut self, fields: [Field; N]) -> usize {
        let mut table_align = 4usize;
        for field in fields {
            table_align = table_align.max(field.layout().1);
        }
        self.max_align = self.max_align.max(table_align);
        self.align(table_align);
        let mut size = 4usize;
        let offsets = fields.map(|field| {
            let (width, align) = field.layout();
            if width == 0 {
                return 0;
            }
            size = size.next_multiple_of(align);
            let at = size;
            size += width;
            at as u16
        });
        size = size.next_multiple_of(table_align);
        let pos = self.buf.len() + size;
        self.buf.resize(pos, 0);
        for (offset, field) in offsets.into_iter().zip(fields) {
            let at = pos - usize::from(offset);
            let mut write = |word: &[u8], at| {
                for (out, &byte) in self.buf[at - word.len()..at].iter_mut().rev().zip(word) {
                    *out = byte;
                }
            };
            match field {
                Absent => {}
                Byte(value) => write(&[value], at),
                Short(value) => write(&value.to_le_bytes(), at),
                Word(value) => write(&value.to_le_bytes(), at),
                Quad(value) => write(&value.to_le_bytes(), at),
                Ref(target) => write(&((at - target) as u32).to_le_bytes(), at),
                Vec3(values) => {
                    for (i, value) in values.into_iter().enumerate() {
                        write(&value.to_le_bytes(), at - 4 * i);
                    }
                }
                Quat(values) => {
                    for (i, value) in values.into_iter().enumerate() {
                        write(&value.to_le_bytes(), at - 4 * i);
                    }
                }
            }
        }
        self.finish_table(pos, size, offsets)
    }

    fn finish_table<const N: usize>(
        &mut self,
        pos: usize,
        size: usize,
        offsets: [u16; N],
    ) -> usize {
        let slots = offsets
            .iter()
            .rposition(|&offset| offset != 0)
            .map_or(0, |i| i + 1);
        let vsize = (4 + 2 * slots) as u16;
        for offset in offsets[..slots].iter().rev() {
            self.prepend(&offset.to_le_bytes());
        }
        self.prepend(&(size as u16).to_le_bytes());
        self.prepend(&vsize.to_le_bytes());
        for (out, byte) in self.buf[pos - 4..pos]
            .iter_mut()
            .rev()
            .zip(i32::from(vsize).to_le_bytes())
        {
            *out = byte;
        }
        pos
    }

    fn vector(&mut self, tables: &[usize]) -> usize {
        self.align(4);
        for &table in tables.iter().rev() {
            self.offset(table);
        }
        self.prepend(&(tables.len() as u32).to_le_bytes());
        self.buf.len()
    }

    fn byte_vector(&mut self, data: &[u8], string: bool) -> usize {
        let prefix = self.buf.len();
        let end = prefix + data.len() + usize::from(string);
        self.buf.resize(prefix + end.next_multiple_of(4) - end, 0);
        if string {
            self.buf.push(0);
        }
        self.prepend(data);
        self.prepend(&(data.len() as u32).to_le_bytes());
        self.buf.len()
    }

    fn finish(self, data_feed: &[usize], rpc: &[usize]) -> Vec<u8> {
        self.finish_bundle(data_feed, rpc, &[])
    }

    fn finish_bundle(mut self, data_feed: &[usize], rpc: &[usize], driver: &[usize]) -> Vec<u8> {
        let data_feed = if data_feed.is_empty() {
            Absent
        } else {
            Ref(self.vector(data_feed))
        };
        let rpc = if rpc.is_empty() {
            Absent
        } else {
            Ref(self.vector(rpc))
        };
        let driver = if driver.is_empty() {
            Absent
        } else {
            Ref(self.vector(driver))
        };
        let root = self.table([data_feed, rpc, driver]);
        // Pad before prepending the 4-byte root offset so the final buffer length
        // is a multiple of `max_align` (4 or 8), keeping every table's forward start
        // aligned to its maximum field alignment.
        let rem = (self.buf.len() + 4) % self.max_align;
        if rem != 0 {
            self.buf.resize(self.buf.len() + (self.max_align - rem), 0);
        }
        self.offset(root);
        self.buf.reverse();
        self.buf
    }
}

/// SolarXR changed its RPC header and feed tables between v21 and the rewrite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WireVersion {
    /// Rewrite schema at 0cc2fc93f.
    #[default]
    Rewrite,
    /// SlimeVR v21 schema at 00c38a6.
    Legacy,
}

impl WireVersion {
    fn header(
        self,
        builder: &mut FbBuilder,
        tx: Option<u32>,
        kind: u8,
        payload: usize,
        reply: bool,
    ) -> usize {
        let tx = tx.map_or(Absent, Word);
        match self {
            Self::Rewrite => {
                let (id, reply_to) = if reply { (Absent, tx) } else { (tx, Absent) };
                builder.table([id, reply_to, Byte(kind), Ref(payload)])
            }
            Self::Legacy => builder.table([tx, Byte(kind), Ref(payload)]),
        }
    }

    /// Interprets a body-part ID according to this peer's skeleton schema.
    pub fn bone(self, body_part: u8) -> Option<Bone> {
        match self {
            Self::Rewrite => Bone::from_solarxr_body_part_id(body_part),
            Self::Legacy => Bone::ALL
                .into_iter()
                .find(|&bone| self.body_part(bone) == Some(body_part)),
        }
    }

    fn body_part(self, bone: Bone) -> Option<u8> {
        if self == Self::Rewrite {
            return Some(bone.solarxr_body_part_id());
        }
        match bone {
            Bone::UpperChest => Some(22),
            Bone::LowerChest => Some(3),
            Bone::UpperWaist => Some(4),
            Bone::LowerWaist => None,
            Bone::LeftLowerArm => Some(14),
            Bone::RightLowerArm => Some(15),
            Bone::LeftUpperArm => Some(16),
            Bone::RightUpperArm => Some(17),
            _ => match bone.solarxr_body_part_id() {
                id @ (1 | 2 | 18..=21) => Some(id),
                id @ 7..=13 => Some(id - 2),
                id @ 22..=51 => Some(id + 3),
                _ => None,
            },
        }
    }
}

/// RPC header generation detected from a bundle, or `None` for a feed-only bundle.
pub fn wire_version(payload: &[u8]) -> Result<Option<WireVersion>, DecodeError> {
    Table::root(payload)?
        .tables(1)?
        .next()
        .transpose()?
        .map(header_version)
        .transpose()
}

fn header_version(header: Table<'_>) -> Result<WireVersion, DecodeError> {
    // The required union value occupies slot 3 in the rewrite and slot 2 in v21.
    Ok(if header.field(3, 4, 4)?.is_some() {
        WireVersion::Rewrite
    } else {
        WireVersion::Legacy
    })
}

/// Reset type shared by the v21 and rewrite wire schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ResetType {
    Yaw = 0,
    Full = 1,
    Mounting = 2,
}

impl ResetType {
    fn decode(value: u8) -> Result<Self, DecodeError> {
        match value {
            0 => Ok(Self::Yaw),
            1 => Ok(Self::Full),
            2 => Ok(Self::Mounting),
            _ => Err(INVALID),
        }
    }
}

/// Reset progress; the rewrite additionally reports canceled and failed commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ResetStatus {
    Started = 0,
    Finished = 1,
    Canceled = 2,
    Failed = 3,
}

/// SolarXR `AutoBoneProcessType` enum (`rpc/autobone.fbs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AutoBoneProcessType {
    None = 0,
    Record = 1,
    Save = 2,
    Process = 3,
}

impl AutoBoneProcessType {
    fn decode(byte: u8) -> Result<Self, DecodeError> {
        match byte {
            0 => Ok(Self::None),
            1 => Ok(Self::Record),
            2 => Ok(Self::Save),
            3 => Ok(Self::Process),
            _ => Err(INVALID),
        }
    }
}

/// One estimated skeleton proportion entry for `AutoBoneEpochResponse` (`rpc/skeleton.fbs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkeletonPartData {
    pub bone: u8,
    pub value: f32,
    pub min_value: f32,
    pub max_value: f32,
}

/// Incoming RPC operations understood by either schema.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Request<'a> {
    Heartbeat,
    Reset {
        kind: ResetType,
        body_parts: &'a [u8],
        delay: Option<f32>,
    },
    CancelReset,
    AssignTracker {
        tracker_id: u16,
        body_part: u8,
        mounting: Option<[f32; 4]>,
        force_manual_mounting: bool,
        name: Option<&'a str>,
        bone_offset: Option<[f32; 3]>,
    },
    ResetTrackerAssignments,
    Settings,
    ChangeSettings,
    SetPauseTracking(bool),
    TrackingPauseState,
    ClearMountingReset,
    StartWifiProvisioning {
        ssid: Option<&'a str>,
        password: Option<&'a str>,
        port: Option<&'a str>,
    },
    StopWifiProvisioning,
    ServerInfos,
    ResetsSettings,
    AddUnknownDevice {
        mac_address: &'a str,
        add: bool,
    },
    ForgetDevice {
        mac_address: &'a str,
    },
    StatusSystem,
    TrackingChecklist,
    BoneRoutingSettings,
    DriverSettings,
    ChangeDriverSettings(ChangeDriverSettingsData),
    StartTelemetry,
    StopTelemetry,
    AutoBoneProcess {
        process_type: AutoBoneProcessType,
    },
    AutoBoneApply,
    AutoBoneStopRecording,
    AutoBoneCancelRecording,
}

/// A decoded request and the peer's optional transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RpcRequest<'a> {
    pub tx_id: Option<u32>,
    pub message: Request<'a>,
}

/// Incoming data-feed actions. An empty StartDataFeed replaces the existing feeds with none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedRequest {
    PollDataFeed,
    StartDataFeed { count: u16 },
    CloseDataFeed,
}

/// Controls which bone fields are serialized in `SkeletonUpdate` driver messages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BoneMask {
    pub body_part: bool,
    pub bone_length: bool,
    pub rotation: bool,
    pub orientation: bool,
    pub head_position: bool,
    pub tail_position: bool,
    pub linear_velocity: bool,
    pub angular_velocity: bool,
}

impl BoneMask {
    /// Mask with all bone fields enabled.
    #[must_use]
    pub const fn all() -> Self {
        Self {
            body_part: true,
            bone_length: true,
            rotation: true,
            orientation: true,
            head_position: true,
            tail_position: true,
            linear_velocity: true,
            angular_velocity: true,
        }
    }

    /// Returns a copy with velocity outputs cleared when velocity export is disabled.
    #[must_use]
    pub const fn without_velocity(self) -> Self {
        Self {
            linear_velocity: false,
            angular_velocity: false,
            ..self
        }
    }
}

/// Controls which tracker fields are serialized in `DataFeedUpdate`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackerDataMask {
    pub info: bool,
    pub status: bool,
    pub rotation: bool,
    pub position: bool,
    pub raw_acceleration: bool,
    pub temp: bool,
    pub linear_acceleration: bool,
    pub rotation_reference_adjusted: bool,
    pub rotation_identity_adjusted: bool,
    pub tps: bool,
    pub raw_magnetic_vector: bool,
}

impl TrackerDataMask {
    /// Mask with all tracker fields enabled.
    #[must_use]
    pub const fn all() -> Self {
        Self {
            info: true,
            status: true,
            rotation: true,
            position: true,
            raw_acceleration: true,
            temp: true,
            linear_acceleration: true,
            rotation_reference_adjusted: true,
            rotation_identity_adjusted: true,
            tps: true,
            raw_magnetic_vector: true,
        }
    }
}

/// Controls which device metadata and tracker measurement fields are serialized in `DataFeedUpdate`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceDataMask {
    pub tracker_data: Option<TrackerDataMask>,
    pub device_data: bool,
}

impl DeviceDataMask {
    /// Mask with device metadata and all tracker fields enabled.
    #[must_use]
    pub const fn all() -> Self {
        Self {
            tracker_data: Some(TrackerDataMask::all()),
            device_data: true,
        }
    }
}

/// Decoded `solarxr_protocol.data_feed.DataFeedConfig`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DataFeedConfig {
    pub minimum_time_since_last: u16,
    pub data_mask: Option<DeviceDataMask>,
    pub bone_mask: Option<BoneMask>,
}

impl DataFeedConfig {
    /// Default full-data config used when a legacy/minimal client omits masks.
    #[must_use]
    pub const fn full(minimum_time_since_last: u16) -> Self {
        Self {
            minimum_time_since_last,
            data_mask: Some(DeviceDataMask::all()),
            bone_mask: Some(BoneMask::all()),
        }
    }
}

/// Handshake outcome for `solarxr_protocol.driver_protocol.HandshakeResponse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandshakeStatus {
    Accepted = 0,
    RejectedUnnamed = 1,
    RejectedDuplicate = 2,
    RejectedDisabled = 3,
}

/// Registration outcome for `solarxr_protocol.driver_protocol.AddTrackerResponse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AddTrackerStatus {
    Created = 0,
    AlreadyExists = 1,
    Error = 2,
}

/// Fixed non-zero namespace identifying DangoFBT negotiated driver extensions (`"DGFB"`).
pub const DANGOFBT_EXTENSION_NAMESPACE: u32 = 0x4447_4642;

/// Fixed non-zero namespace identifying legacy SlimeVR-Rust negotiated driver extensions (`"SLRS"`).
pub const SLIMEVR_RUST_EXTENSION_NAMESPACE: u32 = 0x534C_5253;

/// Negotiated driver extension bit for Controller Tracking Fallback v1.
pub const DRIVER_EXT_FALLBACK_V1: u32 = 1 << 0;

// Bit 1 belonged to pose_time_v1, whose timestamp collides with linear_acceleration.

pub const DRIVER_EXT_TRACKER_MODELS_V1: u32 = 1 << 2;
pub const DRIVER_EXT_FALLBACK_SHORT_OCCLUSION: u32 = 1 << 3;
pub const DRIVER_EXT_SKELETAL_HANDS_V1: u32 = 1 << 4;
/// Same-host retrieval timestamps and reference generations in slots 6 and 7.
pub const DRIVER_EXT_POSE_TIME_V2: u32 = 1 << 5;
pub const DRIVER_EXT_NATIVE_HANDS_V1: u32 = 1 << 6;
const DRIVER_MSG_TRACKER_MODELS: u8 = 242;
const DRIVER_MSG_SKELETAL_HANDS: u8 = 243;
const DRIVER_MSG_NATIVE_HAND_CONFIG: u8 = 244;
const DRIVER_MSG_NATIVE_HAND_STATUS: u8 = 245;

/// Complete assignment snapshot keyed by SolarXR body-part ID. Unset bits use the generic model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackerModels {
    pub wifi: u64,
    pub hid: u64,
}

/// Private high-ID `DriverMessage` kind for Server -> Driver fallback eligibility updates.
pub const DRIVER_MSG_FALLBACK_ELIGIBILITY_UPDATE: u8 = 240;

/// Private high-ID `DriverMessage` kind for Driver -> Server fallback runtime status updates.
pub const DRIVER_MSG_FALLBACK_STATUS_UPDATE: u8 = 241;

/// Trailing capability negotiation fields on `HandshakeRequest` and `HandshakeResponse`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DriverExtensions {
    pub flags: u32,
    pub namespace: u32,
}

impl DriverExtensions {
    pub const NONE: Self = Self {
        flags: 0,
        namespace: 0,
    };

    const fn is_known_namespace(namespace: u32) -> bool {
        namespace == DANGOFBT_EXTENSION_NAMESPACE || namespace == SLIMEVR_RUST_EXTENSION_NAMESPACE
    }

    #[must_use]
    pub const fn dangofbt(flags: u32) -> Self {
        if flags == 0 {
            Self::NONE
        } else {
            Self {
                flags,
                namespace: DANGOFBT_EXTENSION_NAMESPACE,
            }
        }
    }

    #[must_use]
    pub const fn slimevr_rust(flags: u32) -> Self {
        if flags == 0 {
            Self::NONE
        } else {
            Self {
                flags,
                namespace: SLIMEVR_RUST_EXTENSION_NAMESPACE,
            }
        }
    }

    #[must_use]
    pub const fn negotiate(self, other: Self) -> Self {
        let namespaces_compatible = self.namespace != 0
            && (self.namespace == other.namespace
                || (Self::is_known_namespace(self.namespace)
                    && Self::is_known_namespace(other.namespace)));
        if namespaces_compatible {
            let flags = self.flags & other.flags;
            if flags != 0 {
                return Self {
                    flags,
                    namespace: other.namespace,
                };
            }
        }
        Self::NONE
    }

    #[must_use]
    pub const fn has_fallback_v1(self) -> bool {
        Self::is_known_namespace(self.namespace) && (self.flags & DRIVER_EXT_FALLBACK_V1) != 0
    }

    #[must_use]
    pub const fn has_fallback_short_occlusion(self) -> bool {
        self.has_fallback_v1() && (self.flags & DRIVER_EXT_FALLBACK_SHORT_OCCLUSION) != 0
    }

    #[must_use]
    pub const fn has_pose_time_v2(self) -> bool {
        Self::is_known_namespace(self.namespace) && (self.flags & DRIVER_EXT_POSE_TIME_V2) != 0
    }

    #[must_use]
    pub const fn has_tracker_models_v1(self) -> bool {
        Self::is_known_namespace(self.namespace) && (self.flags & DRIVER_EXT_TRACKER_MODELS_V1) != 0
    }

    #[must_use]
    pub const fn has_skeletal_hands_v1(self) -> bool {
        Self::is_known_namespace(self.namespace) && (self.flags & DRIVER_EXT_SKELETAL_HANDS_V1) != 0
    }

    #[must_use]
    pub const fn has_native_hands_v1(self) -> bool {
        self.has_skeletal_hands_v1() && (self.flags & DRIVER_EXT_NATIVE_HANDS_V1) != 0
    }
}

/// Payload for `RpcMessage::DriverSettingsResponse` (Rewrite 115).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverSettingsData {
    pub enabled: bool,
    pub send_velocity: bool,
    pub controller_tracking_fallback: bool,
    pub controller_tracking_fallback_pose_deadzone: f32,
    pub controller_tracking_fallback_interpolation: bool,
    pub controller_tracking_fallback_interpolation_range: f32,
}

/// Decoded fallback fields presence for `RpcMessage::ChangeDriverSettingsRequest` (Rewrite 116).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChangeDriverSettingsFallback {
    /// Slots 2..=5 all physically absent (legacy 2-field client); preserve fallback config.
    Preserve,
    /// Only slot 2 physically present (early #227 toggle-only client).
    ToggleOnly(bool),
    /// Float slots 3 and 5 both physically present (final #227 full snapshot).
    Full {
        enabled: bool,
        pose_deadzone: f32,
        interpolation: bool,
        interpolation_range: f32,
    },
    /// Malformed partial slot combination; must be rejected atomically.
    InvalidPartial,
}

/// Decoded `RpcMessage::ChangeDriverSettingsRequest` (Rewrite 116).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChangeDriverSettingsData {
    pub enabled: bool,
    pub send_velocity: bool,
    pub fallback: ChangeDriverSettingsFallback,
}

/// Trailing synchronization metadata on `SkeletonUpdate` (kind 9) when `EXT_FALLBACK_V1` is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkeletonSyncMeta {
    pub pose_sequence: u64,
    pub calibration_generation: u64,
    pub solved_at_ns: u64,
    pub fallback_revision: u64,
}

/// Authoritative per-hand engine eligibility state for controller tracking fallback.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackAvailability {
    #[default]
    Unknown = 0,
    Ready = 1,
    MissingHandImu = 2,
    MissingArmImu = 3,
    NeedsImuCalibration = 4,
    SourceUnavailable = 5,
    NoPositionalHead = 6,
    DependsOnController = 7,
    Paused = 8,
    ResetInProgress = 9,
}

impl FallbackAvailability {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::Ready,
            2 => Self::MissingHandImu,
            3 => Self::MissingArmImu,
            4 => Self::NeedsImuCalibration,
            5 => Self::SourceUnavailable,
            6 => Self::NoPositionalHead,
            7 => Self::DependsOnController,
            8 => Self::Paused,
            9 => Self::ResetInProgress,
            _ => Self::Unknown,
        }
    }
}

/// Bounded calibration window opened by a committed `Full` reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FallbackCalibrationTicket {
    pub full_generation: u64,
    pub opened_at_ns: u64,
    pub expires_at_ns: u64,
}

/// Per-hand eligibility payload inside `FallbackEligibilityUpdate` (kind 240).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HandFallbackEligibility {
    pub source_epoch: u64,
    pub availability: FallbackAvailability,
    pub calibration_ticket: Option<FallbackCalibrationTicket>,
}

#[must_use]
pub const fn fallback_chain_tier_from_wire(byte: u8) -> FallbackChainTier {
    match byte {
        1 => FallbackChainTier::FullThreeImu,
        2 => FallbackChainTier::TwoImuArm,
        3 => FallbackChainTier::OneImuUpperArm,
        _ => FallbackChainTier::None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReducedHandEligibility {
    pub chain_tier: FallbackChainTier,
    pub availability: FallbackAvailability,
    pub source_epoch: u64,
    pub has_torso_observation: bool,
}

/// Server -> Driver fallback eligibility & effective settings update (kind 240).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallbackEligibilityUpdateData {
    pub revision: u64,
    pub effective_from_pose_sequence: u64,
    pub calibration_generation: u64,
    pub binding_revision: u64,
    pub tracking_paused: bool,
    pub fallback_enabled: bool,
    pub pose_deadzone_m: f32,
    pub interpolation: bool,
    pub interpolation_range_m: f32,
    pub left: HandFallbackEligibility,
    pub right: HandFallbackEligibility,
    pub left_reduced: Option<ReducedHandEligibility>,
    pub right_reduced: Option<ReducedHandEligibility>,
}

/// Driver hook lifecycle state reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHookStatus {
    #[default]
    Disabled = 0,
    WaitingForPeer = 1,
    PeerUnsupported = 2,
    RuntimeUnsupported = 3,
    InstallFailed = 4,
    Active = 5,
}

impl FallbackHookStatus {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::WaitingForPeer,
            2 => Self::PeerUnsupported,
            3 => Self::RuntimeUnsupported,
            4 => Self::InstallFailed,
            5 => Self::Active,
            _ => Self::Disabled,
        }
    }
}

/// Per-hand driver runtime state reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHandState {
    #[default]
    Unavailable = 0,
    Checking = 1,
    NeedsFullReset = 2,
    Pairing = 3,
    Armed = 4,
    Overriding = 5,
    Recovering = 6,
    Suspended = 7,
}

impl FallbackHandState {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::Checking,
            2 => Self::NeedsFullReset,
            3 => Self::Pairing,
            4 => Self::Armed,
            5 => Self::Overriding,
            6 => Self::Recovering,
            7 => Self::Suspended,
            _ => Self::Unavailable,
        }
    }
}

/// Per-hand diagnostic sub-reason reported in `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackHandReason {
    #[default]
    None = 0,
    TrackingLost = 1,
    Stalled = 2,
    Diverged = 3,
    AwaitingNativeMotion = 4,
    NativeModelDisagreement = 5,
    TransformMismatch = 6,
    NoController = 7,
    SpaceUnknown = 8,
    SourceStale = 9,
    BudgetExhausted = 10,
}

impl FallbackHandReason {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::TrackingLost,
            2 => Self::Stalled,
            3 => Self::Diverged,
            4 => Self::AwaitingNativeMotion,
            5 => Self::NativeModelDisagreement,
            6 => Self::TransformMismatch,
            7 => Self::NoController,
            8 => Self::SpaceUnknown,
            9 => Self::SourceStale,
            10 => Self::BudgetExhausted,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FallbackActiveMode {
    #[default]
    None = 0,
    FullThreeImu = 1,
    TwoImuAnchored = 2,
    OneImuHinge = 3,
}

impl FallbackActiveMode {
    #[must_use]
    pub const fn from_wire(byte: u8) -> Self {
        match byte {
            1 => Self::FullThreeImu,
            2 => Self::TwoImuAnchored,
            3 => Self::OneImuHinge,
            _ => Self::None,
        }
    }
}

/// Borrowed per-hand driver runtime status inside `FallbackStatusUpdate` (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HandRuntimeStatus<'a> {
    pub state: FallbackHandState,
    pub reason: FallbackHandReason,
    pub controller_hardware_id: Option<&'a str>,
    pub virtual_hand_suppressed: bool,
    pub divergence_m: Option<f32>,
    pub active_mode: FallbackActiveMode,
}

/// Driver -> Server fallback runtime status report (kind 241).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FallbackStatusUpdateData<'a> {
    pub binding_revision: u64,
    pub applied_revision: u64,
    pub hook_status: FallbackHookStatus,
    pub left: HandRuntimeStatus<'a>,
    pub right: HandRuntimeStatus<'a>,
}

/// Local pose retrieval time, not the device's physical measurement time.
/// Nanoseconds use the shared OS monotonic clock; reference changes break calibration continuity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverPoseMeta {
    pub retrieved_at_ns: u64,
    pub reference_generation: u64,
}

/// Incoming driver-protocol messages sent by a VR runtime driver (e.g. SteamVR).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DriverRequest<'a> {
    HandshakeRequest {
        driver_name: &'a str,
        bone_mask: Option<BoneMask>,
        extensions: DriverExtensions,
    },
    AddTrackerRequest {
        hardware_identifier: &'a str,
        display_name: Option<&'a str>,
        manufacturer: Option<&'a str>,
        body_part: u8,
    },
    UpdateTrackerStatus {
        tracker_id: u16,
        status: u8,
    },
    UpdateTrackerBattery {
        tracker_id: u16,
        battery_level: u8,
        charging: bool,
    },
    UpdateTrackerPosition {
        tracker_id: u16,
        rotation: Option<[f32; 4]>,
        position: Option<[f32; 3]>,
        angular_velocity: Option<[f32; 3]>,
        linear_velocity: Option<[f32; 3]>,
        linear_acceleration: Option<[f32; 3]>,
        sample: Option<DriverPoseMeta>,
    },
    /// Connected controllers without a registered skeleton (bit 0 left, bit 1 right).
    NativeHandStatus {
        missing: u8,
    },
    FallbackStatusUpdate(FallbackStatusUpdateData<'a>),
}

/// A decoded driver-protocol request paired with its optional `tx_id`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverIncoming<'a> {
    pub tx_id: Option<u32>,
    pub message: DriverRequest<'a>,
}

/// Outgoing driver-protocol messages emitted by the server.
#[derive(Debug, Clone, Copy)]
pub enum DriverMessage<'a> {
    HandshakeAvailable,
    HandshakeResponse {
        status: HandshakeStatus,
        extensions: DriverExtensions,
    },
    AddTrackerResponse {
        status: AddTrackerStatus,
        tracker_id: u16,
    },
    SkeletonUpdate {
        /// Absent for controller fallback without virtual tracker output.
        pose: Option<&'a PoseFrame>,
        mask: BoneMask,
        sync: Option<SkeletonSyncMeta>,
        /// Pure-IMU un-leaded FK hand poses (`[LeftHand, RightHand]`) sent in a dedicated
        /// trailing field when `EXT_FALLBACK_V1` is active so main-skeleton `pose` is never
        /// overwritten by FK fallback kinematics.
        fallback_hands: [Option<dangofbt_domain::BoneState>; 2],
        fallback_arms: [Option<&'a FallbackArmAnchor>; 2],
    },
    BoneBatteryUpdate {
        bone: Bone,
        battery_level: u8,
        charging: bool,
    },
    TrackerModels(TrackerModels),
    /// Active skeletal input sides (bit 0 left, bit 1 right). Geometry rides in SkeletonUpdate.
    SkeletalHands {
        sides: u8,
        coverage: [u16; 2],
    },
    /// Routed finger assignments, independent of live measurements (bit 0 left, bit 1 right).
    NativeHandConfig {
        sides: u8,
    },
    FallbackEligibilityUpdate(FallbackEligibilityUpdateData),
}

/// One outgoing `DriverMessageHeader`.
#[derive(Debug, Clone, Copy)]
pub struct DriverOutgoing<'a> {
    pub reply_to: Option<u32>,
    pub message: DriverMessage<'a>,
}

/// A solved bone decoded from a driver `SkeletonUpdate` (kind 9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverBonePose {
    pub bone: Bone,
    pub length: Option<f32>,
    pub rotation: Option<[f32; 4]>,
    pub orientation: Option<[f32; 4]>,
    pub head: Option<[f32; 3]>,
    pub tail: Option<[f32; 3]>,
    pub linear_velocity: Option<[f32; 3]>,
    pub angular_velocity: Option<[f32; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverArmAnchorPose {
    pub side: u8,
    pub anchor: FallbackArmAnchor,
}

/// Decoded outgoing driver-protocol messages (for clients and integration tests).
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedDriverMessage {
    HandshakeAvailable,
    HandshakeResponse {
        status: HandshakeStatus,
        extensions: DriverExtensions,
    },
    AddTrackerResponse {
        status: AddTrackerStatus,
        tracker_id: u16,
    },
    SkeletonUpdate {
        bones: Vec<DriverBonePose>,
        sync: Option<SkeletonSyncMeta>,
        fallback_hands: Vec<DriverBonePose>,
        fallback_arms: Vec<DriverArmAnchorPose>,
    },
    BoneBatteryUpdate {
        bone: Bone,
        battery_level: u8,
        charging: bool,
    },
    TrackerModels(TrackerModels),
    /// Active skeletal input sides (bit 0 left, bit 1 right). Geometry rides in SkeletonUpdate.
    SkeletalHands {
        sides: u8,
        coverage: [u16; 2],
    },
    /// Routed finger assignments, independent of live measurements (bit 0 left, bit 1 right).
    NativeHandConfig {
        sides: u8,
    },
    FallbackEligibilityUpdate(FallbackEligibilityUpdateData),
}

/// One decoded outgoing `DriverMessageHeader`.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedDriverOutgoing {
    pub reply_to: Option<u32>,
    pub message: DecodedDriverMessage,
}

/// The supported messages from one incoming bundle.
#[derive(Debug, Default, PartialEq)]
pub struct Requests<'a> {
    pub version: Option<WireVersion>,
    pub rpc: Vec<RpcRequest<'a>>,
    pub feeds: Vec<FeedRequest>,
    pub feed_intervals_ms: Vec<Vec<u16>>,
    pub feed_configs: Vec<Vec<DataFeedConfig>>,
    pub poll_configs: Vec<DataFeedConfig>,
    pub driver: Vec<DriverIncoming<'a>>,
}

fn decode_bone_mask(mask: Table<'_>) -> Result<BoneMask, DecodeError> {
    Ok(BoneMask {
        body_part: mask.u8(0)? != 0,
        bone_length: mask.u8(1)? != 0,
        rotation: mask.u8(2)? != 0,
        orientation: mask.u8(3)? != 0,
        head_position: mask.u8(4)? != 0,
        tail_position: mask.u8(5)? != 0,
        linear_velocity: mask.u8(6)? != 0,
        angular_velocity: mask.u8(7)? != 0,
    })
}

fn decode_data_feed_config(config: Table<'_>) -> Result<DataFeedConfig, DecodeError> {
    let minimum_time_since_last = config.u16(0)?.unwrap_or(0);
    let data_mask = config
        .table(1)?
        .map(|mask| -> Result<DeviceDataMask, DecodeError> {
            let tracker_data = mask
                .table(0)?
                .map(|tmask| -> Result<TrackerDataMask, DecodeError> {
                    Ok(TrackerDataMask {
                        info: tmask.u8(0)? != 0,
                        status: tmask.u8(1)? != 0,
                        rotation: tmask.u8(2)? != 0,
                        position: tmask.u8(3)? != 0,
                        raw_acceleration: tmask.u8(4)? != 0,
                        temp: tmask.u8(5)? != 0,
                        linear_acceleration: tmask.u8(6)? != 0,
                        rotation_reference_adjusted: tmask.u8(7)? != 0,
                        rotation_identity_adjusted: tmask.u8(8)? != 0,
                        tps: tmask.u8(9)? != 0,
                        raw_magnetic_vector: tmask.u8(10)? != 0,
                    })
                })
                .transpose()?;
            Ok(DeviceDataMask {
                tracker_data,
                device_data: mask.u8(1)? != 0,
            })
        })
        .transpose()?;
    let bone_mask = config.table(2)?.map(decode_bone_mask).transpose()?;
    Ok(DataFeedConfig {
        minimum_time_since_last,
        data_mask,
        bone_mask,
    })
}

/// Reads both RPC and data-feed request vectors, ignoring unrelated union variants.
pub fn decode_requests(payload: &[u8]) -> Result<Requests<'_>, DecodeError> {
    let root = Table::root(payload)?;
    let mut requests = Requests::default();
    for entry in root.tables(1)? {
        let header = entry?;
        let version = header_version(header)?;
        if requests
            .version
            .replace(version)
            .is_some_and(|previous| previous != version)
        {
            return Err(INVALID);
        }
        let (type_slot, value_slot) = match version {
            WireVersion::Rewrite => (2, 3),
            WireVersion::Legacy => (1, 2),
        };
        let kind = header.u8(type_slot)?;
        if kind == 0 {
            continue;
        }
        let Some(message) = header.table(value_slot)? else {
            return Err(INVALID);
        };
        let message = match (version, kind) {
            (_, 1) => Request::Heartbeat,
            (_, 3) => Request::Reset {
                kind: ResetType::decode(message.u8(0)?)?,
                body_parts: message.bytes(1)?,
                delay: message.floats::<1>(2)?.map(|[delay]| delay),
            },
            (_, 5) => Request::AssignTracker {
                tracker_id: match version {
                    WireVersion::Rewrite => message.u16(0)?.unwrap_or_default(),
                    WireVersion::Legacy => message
                        .table(0)?
                        .map_or(Ok(0), |id| id.u8(1).map(u16::from))?,
                },
                body_part: message.u8(1)?,
                mounting: message.floats(2)?,
                force_manual_mounting: version == WireVersion::Rewrite && message.u8(3)? != 0,
                name: message.string(if version == WireVersion::Rewrite {
                    4
                } else {
                    3
                })?,
                bone_offset: match version {
                    WireVersion::Rewrite => message.floats(5)?,
                    WireVersion::Legacy => None,
                },
            },
            (WireVersion::Legacy, 6) => Request::Settings,
            (WireVersion::Rewrite, 6) => Request::ResetTrackerAssignments,
            (WireVersion::Legacy, 8) => Request::ChangeSettings,
            (WireVersion::Rewrite, 23) => Request::ResetsSettings,
            (WireVersion::Legacy, 35) | (WireVersion::Rewrite, 61) => Request::ServerInfos,
            (WireVersion::Legacy, 40) | (WireVersion::Rewrite, 66) => {
                Request::SetPauseTracking(message.u8(0)? != 0)
            }
            (WireVersion::Legacy, 45) | (WireVersion::Rewrite, 67) => Request::ClearMountingReset,
            (WireVersion::Legacy, 52) | (WireVersion::Rewrite, 72) => Request::TrackingPauseState,
            (WireVersion::Rewrite, 76) => Request::AddUnknownDevice {
                mac_address: message.string(0)?.unwrap_or_default(),
                add: message.u8(1)? != 0,
            },
            (WireVersion::Rewrite, 77) => Request::ForgetDevice {
                mac_address: message.string(0)?.unwrap_or_default(),
            },
            (WireVersion::Legacy, 32) | (WireVersion::Rewrite, 55) => {
                Request::StartWifiProvisioning {
                    ssid: message.string(0)?,
                    password: message.string(1)?,
                    port: message.string(2)?,
                }
            }
            (WireVersion::Legacy, 33) | (WireVersion::Rewrite, 56) => Request::StopWifiProvisioning,
            (WireVersion::Legacy, 41) => Request::StatusSystem,
            (WireVersion::Legacy, 73) | (WireVersion::Rewrite, 90) => Request::TrackingChecklist,
            (WireVersion::Rewrite, 111) => Request::BoneRoutingSettings,
            (WireVersion::Rewrite, 114) => Request::DriverSettings,
            (WireVersion::Rewrite, 116) => {
                let s2 = message.bool_opt(2)?;
                let s3 = message.floats::<1>(3)?.map(|[v]| v);
                let s4 = message.bool_opt(4)?;
                let s5 = message.floats::<1>(5)?.map(|[v]| v);
                let fallback = match (s2, s3, s4, s5) {
                    (None, None, None, None) => ChangeDriverSettingsFallback::Preserve,
                    (Some(enabled), None, None, None) => {
                        ChangeDriverSettingsFallback::ToggleOnly(enabled)
                    }
                    (_, Some(pose_deadzone), _, Some(interpolation_range)) => {
                        ChangeDriverSettingsFallback::Full {
                            enabled: s2.unwrap_or(false),
                            pose_deadzone,
                            interpolation: s4.unwrap_or(false),
                            interpolation_range,
                        }
                    }
                    _ => ChangeDriverSettingsFallback::InvalidPartial,
                };
                Request::ChangeDriverSettings(ChangeDriverSettingsData {
                    enabled: message.u8(0)? != 0,
                    send_velocity: message.u8(1)? != 0,
                    fallback,
                })
            }
            (WireVersion::Rewrite, 125) => Request::StartTelemetry,
            (WireVersion::Rewrite, 126) => Request::StopTelemetry,
            (WireVersion::Rewrite, 132) => Request::CancelReset,
            (WireVersion::Rewrite, 44) => Request::AutoBoneProcess {
                process_type: AutoBoneProcessType::decode(message.u8(0)?)?,
            },
            (WireVersion::Rewrite, 68) => Request::AutoBoneApply,
            (WireVersion::Rewrite, 69) => Request::AutoBoneStopRecording,
            (WireVersion::Rewrite, 70) => Request::AutoBoneCancelRecording,
            _ => continue,
        };
        requests.rpc.push(RpcRequest {
            tx_id: header.u32(0)?,
            message,
        });
    }
    for entry in root.tables(0)? {
        let header = entry?;
        let feed = match header.u8(0)? {
            1 => {
                let config = header
                    .table(1)?
                    .ok_or(INVALID)?
                    .table(0)?
                    .map(decode_data_feed_config)
                    .transpose()?
                    .unwrap_or_else(|| DataFeedConfig::full(0));
                requests.poll_configs.push(config);
                FeedRequest::PollDataFeed
            }
            2 => {
                let start = header.table(1)?.ok_or(INVALID)?;
                let configs = start.tables(0)?;
                let count = configs.len();
                if count > usize::from(u8::MAX) + 1 {
                    return Err(INVALID);
                }
                let mut intervals = Vec::with_capacity(count);
                let mut decoded_configs = Vec::with_capacity(count);
                for config in configs {
                    let config = decode_data_feed_config(config?)?;
                    intervals.push(config.minimum_time_since_last);
                    decoded_configs.push(config);
                }
                if count == 0 {
                    FeedRequest::CloseDataFeed
                } else {
                    requests.feed_intervals_ms.push(intervals);
                    requests.feed_configs.push(decoded_configs);
                    FeedRequest::StartDataFeed {
                        count: count as u16,
                    }
                }
            }
            _ => continue,
        };
        requests.feeds.push(feed);
    }
    for entry in root.tables(2)? {
        let header = entry?;
        let kind = header.u8(2)?;
        if kind == 0 {
            continue;
        }
        let Some(table) = header.table(3)? else {
            return Err(INVALID);
        };
        let message = match kind {
            2 => {
                let driver_name = table.string(0)?.ok_or(INVALID)?;
                let bone_mask = table
                    .table(1)?
                    .map(|mask| -> Result<BoneMask, DecodeError> {
                        Ok(BoneMask {
                            body_part: mask.u8(0)? != 0,
                            bone_length: mask.u8(1)? != 0,
                            rotation: mask.u8(2)? != 0,
                            orientation: mask.u8(3)? != 0,
                            head_position: mask.u8(4)? != 0,
                            tail_position: mask.u8(5)? != 0,
                            linear_velocity: mask.u8(6)? != 0,
                            angular_velocity: mask.u8(7)? != 0,
                        })
                    })
                    .transpose()?;
                DriverRequest::HandshakeRequest {
                    driver_name,
                    bone_mask,
                    extensions: DriverExtensions {
                        flags: table.u32(2)?.unwrap_or(0),
                        namespace: table.u32(3)?.unwrap_or(0),
                    },
                }
            }
            4 => DriverRequest::AddTrackerRequest {
                hardware_identifier: table.string(0)?.ok_or(INVALID)?,
                display_name: table.string(1)?,
                manufacturer: table.string(2)?,
                body_part: table.u8(3)?,
            },
            6 => DriverRequest::UpdateTrackerStatus {
                tracker_id: table.u16(0)?.unwrap_or_default(),
                status: table.u8(1)?,
            },
            7 => DriverRequest::UpdateTrackerBattery {
                tracker_id: table.u16(0)?.unwrap_or_default(),
                battery_level: table.u8(1)?,
                charging: table.u8(2)? != 0,
            },
            8 => DriverRequest::UpdateTrackerPosition {
                tracker_id: table.u16(0)?.unwrap_or_default(),
                rotation: table.floats(1)?,
                position: table.floats(2)?,
                angular_velocity: table.floats(3)?,
                linear_velocity: table.floats(4)?,
                linear_acceleration: table.floats(5)?,
                sample: match (table.u64(6)?, table.u64(7)?) {
                    (Some(retrieved_at_ns), Some(reference_generation)) => Some(DriverPoseMeta {
                        retrieved_at_ns,
                        reference_generation,
                    }),
                    (None, None) => None,
                    _ => return Err(INVALID),
                },
            },
            DRIVER_MSG_NATIVE_HAND_STATUS => DriverRequest::NativeHandStatus {
                missing: table.u8(0)? & 3,
            },
            DRIVER_MSG_FALLBACK_STATUS_UPDATE => {
                fn decode_hand<'a>(t: Table<'a>) -> Result<HandRuntimeStatus<'a>, DecodeError> {
                    Ok(HandRuntimeStatus {
                        state: FallbackHandState::from_wire(t.u8(0)?),
                        reason: FallbackHandReason::from_wire(t.u8(1)?),
                        controller_hardware_id: t.string(2)?,
                        virtual_hand_suppressed: t.u8(3)? != 0,
                        divergence_m: t.floats::<1>(4)?.map(|[v]| v),
                        active_mode: FallbackActiveMode::from_wire(t.u8(5)?),
                    })
                }
                DriverRequest::FallbackStatusUpdate(FallbackStatusUpdateData {
                    binding_revision: table.u64(0)?.unwrap_or(0),
                    applied_revision: table.u64(1)?.unwrap_or(0),
                    hook_status: FallbackHookStatus::from_wire(table.u8(2)?),
                    left: table
                        .table(3)?
                        .map(decode_hand)
                        .transpose()?
                        .unwrap_or_default(),
                    right: table
                        .table(4)?
                        .map(decode_hand)
                        .transpose()?
                        .unwrap_or_default(),
                })
            }
            _ => continue,
        };
        requests.driver.push(DriverIncoming {
            tx_id: header.u32(0)?,
            message,
        });
    }
    Ok(requests)
}

/// Routing destination identifiers matching `solarxr_protocol.routing.RoutingOutput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RoutingOutput {
    Driver = 0,
    VrcOsc = 1,
    Vmc = 2,
}

/// Output lifecycle state matching `solarxr_protocol.routing.RoutingOutputState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RoutingOutputState {
    Unsupported = 0,
    Inactive = 1,
    Active = 2,
    Enabled = 3,
}

/// Active routing outputs for one skeleton bone (`BoneRoute`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoneRouteData<'a> {
    pub bone: Bone,
    pub outputs: &'a [RoutingOutput],
}

/// Output capabilities and active status (`RoutingOutputStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutingOutputStatusData<'a> {
    pub output: RoutingOutput,
    pub accepts_bones: &'a [Bone],
    pub requires_bones: &'a [Bone],
    pub conflicting_outputs: &'a [RoutingOutput],
    pub state: RoutingOutputState,
    pub overridable_bones: &'a [Bone],
}

/// Payload for `RpcMessage::BoneRoutingSettingsResponse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoneRoutingSettingsData<'a> {
    pub automatic: bool,
    pub routes: &'a [BoneRouteData<'a>],
    pub outputs: &'a [RoutingOutputStatusData<'a>],
}

/// Responses emitted by the host in the RPC section of a bundle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Response<'a> {
    Heartbeat,
    Reset {
        kind: ResetType,
        status: ResetStatus,
        body_parts: &'a [u8],
    },
    ServerInfos {
        local_ip: Option<&'a str>,
    },
    ResetsSettings {
        reset_mounting_feet: bool,
        arms_mounting_reset_mode: u8,
        yaw_reset_smooth_time: f32,
        save_mounting_reset: bool,
        reset_hmd_attitude: bool,
        mounting_method: u8,
    },
    TrackingChecklist {
        steps: &'a [(u8, bool)],
        ignored_steps: &'a [u8],
    },
    StatusSystem,
    TrackingPauseState {
        paused: bool,
    },
    BoneRoutingSettings(BoneRoutingSettingsData<'a>),
    DriverSettings(DriverSettingsData),
    TelemetryUpdate {
        tracker_count: u16,
        active_trackers: u16,
    },
    AutoBoneProcessStatus {
        process_type: AutoBoneProcessType,
        current: u32,
        total: u32,
        completed: bool,
        success: bool,
        eta: f32,
    },
    AutoBoneEpoch {
        current_epoch: u32,
        total_epochs: u32,
        epoch_error: f32,
        adjusted_skeleton_parts: &'a [SkeletonPartData],
    },
}

/// An RPC response correlated with the incoming transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RpcResponse<'a> {
    pub reply_to: Option<u32>,
    pub message: Response<'a>,
}

/// Live tracker fields used for building a SolarXR feed.
/// Separates device metadata, tracker measurements, and reference-adjusted skeleton output.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackerData<'a> {
    pub id: u16,
    pub status: u8,
    pub is_imu: bool,
    pub name: Cow<'a, str>,
    pub custom_name: Option<Cow<'a, str>>,
    pub assigned_bone: Option<Bone>,
    pub mounting_orientation: Option<[f32; 4]>,
    pub mounting_reset_orientation: Option<[f32; 4]>,
    pub force_manual_mounting: bool,
    pub last_mounting_method: u8,
    pub magnetometer: u8,
    pub bone_offset: Option<[f32; 3]>,
    pub tps: u16,
    pub temperature: Option<f32>,
    pub battery_pct: Option<f32>,
    pub battery_volts: Option<f32>,
    pub raw_rotation: Option<[f32; 4]>,
    pub linear_acceleration: Option<[f32; 3]>,
    pub position: Option<[f32; 3]>,
    pub adjusted_rotation: Option<[f32; 4]>,
}

fn encode_rpc_headers(
    b: &mut FbBuilder,
    version: WireVersion,
    rpc: &[RpcResponse<'_>],
) -> Vec<usize> {
    let encode_bones = |b: &mut FbBuilder, bones: &[Bone]| {
        let bytes: Vec<u8> = bones
            .iter()
            .filter_map(|&bone| version.body_part(bone))
            .collect();
        Ref(b.byte_vector(&bytes, false))
    };
    let encode_outputs = |b: &mut FbBuilder, outputs: &[RoutingOutput]| {
        let bytes: Vec<u8> = outputs.iter().map(|&out| out as u8).collect();
        Ref(b.byte_vector(&bytes, false))
    };

    rpc.iter()
        .filter_map(|response| {
            let (kind, table) = match response.message {
                Response::Heartbeat => (2, b.table([])),
                Response::Reset {
                    kind,
                    status,
                    body_parts,
                } => {
                    if version == WireVersion::Legacy
                        && matches!(status, ResetStatus::Failed | ResetStatus::Canceled)
                    {
                        return None;
                    }
                    let parts = if body_parts.is_empty() {
                        Absent
                    } else {
                        Ref(b.byte_vector(body_parts, false))
                    };
                    (4, b.table([Byte(kind as u8), Byte(status as u8), parts]))
                }
                Response::ServerInfos { local_ip } => {
                    let kind = match version {
                        WireVersion::Rewrite => 62,
                        WireVersion::Legacy => 36,
                    };
                    let ip = local_ip
                        .map(|ip| Ref(b.byte_vector(ip.as_bytes(), true)))
                        .unwrap_or(Absent);
                    (kind, b.table([ip]))
                }
                Response::ResetsSettings {
                    reset_mounting_feet,
                    arms_mounting_reset_mode,
                    yaw_reset_smooth_time,
                    save_mounting_reset,
                    reset_hmd_attitude,
                    mounting_method,
                } => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    (
                        24,
                        b.table([
                            Byte(u8::from(reset_mounting_feet)),
                            Byte(arms_mounting_reset_mode),
                            Word(yaw_reset_smooth_time.to_bits()),
                            Byte(u8::from(save_mounting_reset)),
                            Byte(u8::from(reset_hmd_attitude)),
                            Byte(mounting_method),
                        ]),
                    )
                }
                Response::TrackingChecklist {
                    steps,
                    ignored_steps,
                } => {
                    let kind = match version {
                        WireVersion::Rewrite => 91,
                        WireVersion::Legacy => 74,
                    };
                    let step_tables: Vec<_> = steps
                        .iter()
                        .map(|&(id, valid)| b.table([Byte(id), Byte(u8::from(valid))]))
                        .collect();
                    let steps_ref = Ref(b.vector(&step_tables));
                    let ignored_ref = Ref(b.byte_vector(ignored_steps, false));
                    (kind, b.table([steps_ref, ignored_ref]))
                }
                Response::StatusSystem => {
                    if version != WireVersion::Legacy {
                        return None;
                    }
                    let statuses = b.vector(&[]);
                    (42, b.table([Ref(statuses)]))
                }
                Response::TrackingPauseState { paused } => {
                    let kind = match version {
                        WireVersion::Rewrite => 73,
                        WireVersion::Legacy => 53,
                    };
                    (kind, b.table([Byte(u8::from(paused))]))
                }
                Response::BoneRoutingSettings(data) => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    let route_tables: Vec<_> = data
                        .routes
                        .iter()
                        .filter_map(|route| {
                            let part = version.body_part(route.bone)?;
                            let outs = encode_outputs(b, route.outputs);
                            Some(b.table([Byte(part), outs]))
                        })
                        .collect();
                    let routes_ref = Ref(b.vector(&route_tables));
                    let output_tables: Vec<_> = data
                        .outputs
                        .iter()
                        .map(|status| {
                            let accepts = encode_bones(b, status.accepts_bones);
                            let requires = encode_bones(b, status.requires_bones);
                            let conflicts = encode_outputs(b, status.conflicting_outputs);
                            let overridable = encode_bones(b, status.overridable_bones);
                            b.table([
                                Byte(status.output as u8),
                                accepts,
                                requires,
                                conflicts,
                                Byte(status.state as u8),
                                overridable,
                            ])
                        })
                        .collect();
                    let outputs_ref = Ref(b.vector(&output_tables));
                    (
                        112,
                        b.table([Byte(u8::from(data.automatic)), routes_ref, outputs_ref]),
                    )
                }
                Response::DriverSettings(data) => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    (
                        115,
                        b.table([
                            Byte(u8::from(data.enabled)),
                            Byte(u8::from(data.send_velocity)),
                            Byte(u8::from(data.controller_tracking_fallback)),
                            Word(data.controller_tracking_fallback_pose_deadzone.to_bits()),
                            Byte(u8::from(data.controller_tracking_fallback_interpolation)),
                            Word(
                                data.controller_tracking_fallback_interpolation_range
                                    .to_bits(),
                            ),
                        ]),
                    )
                }
                Response::TelemetryUpdate {
                    tracker_count,
                    active_trackers,
                } => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    (127, b.table([Short(tracker_count), Short(active_trackers)]))
                }
                Response::AutoBoneProcessStatus {
                    process_type,
                    current,
                    total,
                    completed,
                    success,
                    eta,
                } => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    (
                        45,
                        b.table([
                            Byte(process_type as u8),
                            Word(current),
                            Word(total),
                            Byte(u8::from(completed)),
                            Byte(u8::from(success)),
                            Word(eta.to_bits()),
                        ]),
                    )
                }
                Response::AutoBoneEpoch {
                    current_epoch,
                    total_epochs,
                    epoch_error,
                    adjusted_skeleton_parts,
                } => {
                    if version != WireVersion::Rewrite {
                        return None;
                    }
                    let part_tables: Vec<_> = adjusted_skeleton_parts
                        .iter()
                        .map(|part| {
                            b.table([
                                Byte(part.bone),
                                Word(part.value.to_bits()),
                                Word(part.min_value.to_bits()),
                                Word(part.max_value.to_bits()),
                            ])
                        })
                        .collect();
                    let parts_ref = Ref(b.vector(&part_tables));
                    (
                        46,
                        b.table([
                            Word(current_epoch),
                            Word(total_epochs),
                            Word(epoch_error.to_bits()),
                            parts_ref,
                        ]),
                    )
                }
            };
            Some(version.header(b, response.reply_to, kind, table, true))
        })
        .collect()
}

/// Encodes RPC replies and zero or more indexed updates of the same live snapshot.
pub fn encode_responses<'a>(
    version: WireVersion,
    rpc: &[RpcResponse<'_>],
    feed_indices: &[u8],
    trackers: impl IntoIterator<Item = TrackerData<'a>>,
    pose: Option<&PoseFrame>,
) -> Vec<u8> {
    let trackers: Vec<TrackerData<'a>> = trackers.into_iter().collect();
    let specs: Vec<(u8, DataFeedConfig)> = feed_indices
        .iter()
        .map(|&index| (index, DataFeedConfig::full(0)))
        .collect();
    encode_responses_with_configs(version, rpc, &specs, &trackers, pose)
}

/// Encodes RPC replies and zero or more masked data-feed updates.
pub fn encode_responses_with_configs<'a>(
    version: WireVersion,
    rpc: &[RpcResponse<'_>],
    feeds: &[(u8, DataFeedConfig)],
    trackers: &[TrackerData<'a>],
    pose: Option<&PoseFrame>,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let rpc = encode_rpc_headers(&mut b, version, rpc);
    let mut encoded_feeds = Vec::with_capacity(feeds.len());
    for &(index, config) in feeds {
        let devices = if let Some(device_mask) = config.data_mask
            && (device_mask.device_data || device_mask.tracker_data.is_some())
        {
            let devices: Vec<_> = trackers
                .iter()
                .filter_map(|tracker| encode_tracker(&mut b, version, tracker, device_mask))
                .collect();
            Ref(b.vector(&devices))
        } else {
            Absent
        };
        let bones = if let Some(bone_mask) = config.bone_mask {
            let mut bones = [0; dangofbt_domain::BONE_COUNT];
            let mut count = 0;
            if let Some(pose) = pose {
                for bone in Bone::ALL {
                    if let Some(part) = version.body_part(bone) {
                        bones[count] = match version {
                            WireVersion::Rewrite => encode_masked_bone(
                                &mut b,
                                part,
                                &pose.bones[bone.index()],
                                bone_mask,
                            ),
                            WireVersion::Legacy => {
                                encode_bone(&mut b, version, bone, part, &pose.bones[bone.index()])
                            }
                        };
                        count += 1;
                    }
                }
            }
            Ref(b.vector(&bones[..count]))
        } else {
            Absent
        };
        let update = match version {
            WireVersion::Rewrite => b.table([devices, bones, Byte(index)]),
            WireVersion::Legacy => b.table([devices, Absent, bones, Absent, Byte(index)]),
        };
        encoded_feeds.push(b.table([Byte(3), Ref(update)]));
    }
    b.finish(&encoded_feeds, &rpc)
}

fn encode_tracker(
    b: &mut FbBuilder,
    version: WireVersion,
    tracker: &TrackerData<'_>,
    device_mask: DeviceDataMask,
) -> Option<usize> {
    let part = Byte(
        tracker
            .assigned_bone
            .and_then(|bone| version.body_part(bone))
            .unwrap_or_default(),
    );
    let is_imu = Byte(u8::from(tracker.is_imu));
    let device_id = match version {
        WireVersion::Rewrite => Short(tracker.id),
        WireVersion::Legacy => Byte(u8::try_from(tracker.id).ok()?),
    };
    let custom_name = if device_mask.device_data {
        tracker
            .custom_name
            .as_deref()
            .map(|name| Ref(b.byte_vector(name.as_bytes(), true)))
            .unwrap_or(Absent)
    } else {
        Absent
    };
    let hardware_status = if device_mask.device_data
        && (tracker.battery_pct.is_some() || tracker.battery_volts.is_some())
    {
        let battery_pct = tracker
            .battery_pct
            .map_or(Absent, |pct| Word((pct * 100.0).to_bits()));
        let battery_volts = tracker
            .battery_volts
            .map_or(Absent, |volts| Word(volts.to_bits()));
        Ref(b.table([Absent, Absent, Absent, battery_pct, battery_volts]))
    } else {
        Absent
    };
    let trackers_field = if let Some(tmask) = device_mask.tracker_data {
        let info = if tmask.info {
            let name = Ref(b.byte_vector(tracker.name.as_bytes(), true));
            let custom = tracker
                .custom_name
                .as_deref()
                .map(|c| Ref(b.byte_vector(c.as_bytes(), true)))
                .unwrap_or(Absent);
            match version {
                WireVersion::Rewrite => Ref(b.table([
                    is_imu,
                    Absent,
                    part,
                    Absent,
                    tracker.mounting_orientation.map_or(Absent, Quat),
                    tracker.mounting_reset_orientation.map_or(Absent, Quat),
                    Byte(u8::from(tracker.force_manual_mounting)),
                    name,
                    custom,
                    Byte(tracker.last_mounting_method),
                    Byte(tracker.magnetometer),
                    tracker.bone_offset.map_or(Absent, Vec3),
                ])),
                WireVersion::Legacy => {
                    Ref(b.table([Absent, part, Absent, Absent, Byte(1), Absent, is_imu, name]))
                }
            }
        } else {
            Absent
        };
        let status = if tmask.status {
            Byte(tracker.status)
        } else {
            Absent
        };
        let raw_rotation = if tmask.rotation {
            tracker.raw_rotation.map_or(Absent, Quat)
        } else {
            Absent
        };
        let position = if tmask.position {
            tracker.position.map_or(Absent, Vec3)
        } else {
            Absent
        };
        let temperature = if tmask.temp {
            tracker
                .temperature
                .map_or(Absent, |value| Word(value.to_bits()))
        } else {
            Absent
        };
        let linear_accel = if tmask.linear_acceleration {
            tracker.linear_acceleration.map_or(Absent, Vec3)
        } else {
            Absent
        };
        let rotation_ref_adj = if tmask.rotation_reference_adjusted {
            tracker.adjusted_rotation.map_or(Absent, Quat)
        } else {
            Absent
        };
        let tps = if tmask.tps {
            Short(tracker.tps)
        } else {
            Absent
        };
        let data = match version {
            WireVersion::Rewrite => b.table([
                device_id,
                Short(tracker.id),
                info,
                status,
                raw_rotation,
                position,
                Absent,
                temperature,
                linear_accel,
                rotation_ref_adj,
                Absent,
                tps,
            ]),
            WireVersion::Legacy => {
                let id = u8::try_from(tracker.id).ok()?;
                let id_table = Ref(b.table([Byte(id), Byte(id)]));
                b.table([
                    id_table,
                    info,
                    status,
                    raw_rotation,
                    position,
                    Absent,
                    Absent,
                    temperature,
                    linear_accel,
                    rotation_ref_adj,
                    Absent,
                    tps,
                ])
            }
        };
        Ref(b.vector(&[data]))
    } else {
        Absent
    };
    Some(b.table([
        device_id,
        custom_name,
        Absent,
        hardware_status,
        trackers_field,
    ]))
}

fn encode_bone(
    b: &mut FbBuilder,
    version: WireVersion,
    bone: Bone,
    part: u8,
    state: &BoneState,
) -> usize {
    match version {
        WireVersion::Rewrite => b.table([
            Byte(part),
            Word(state.length.0.to_bits()),
            Quat(state.rotation.xyzw()),
            Quat(state.output_orientation.xyzw()),
            Vec3(state.head.0),
            Vec3(state.tail.0),
            Vec3(state.linear_velocity.0),
            Vec3(state.angular_velocity.0),
        ]),
        WireVersion::Legacy => {
            let (head, length) = if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
                let fwd = state
                    .output_orientation
                    .rotate_vector(dangofbt_domain::Vector::new(0.0, -1.0, 0.0));
                let horiz_len = (state.tail - state.head).dot(fwd).max(0.0);
                let virtual_head = state.tail + fwd.scale(-horiz_len);
                (virtual_head, horiz_len)
            } else {
                (state.head, state.length.0)
            };
            b.table([
                Byte(part),
                Quat(state.output_orientation.xyzw()),
                Word(length.to_bits()),
                Vec3(head.0),
            ])
        }
    }
}

fn encode_masked_bone(b: &mut FbBuilder, part: u8, state: &BoneState, mask: BoneMask) -> usize {
    // All optional fields are four-byte aligned, so we can prepend them without a layout pass.
    b.align(4);
    let start = b.buf.len();
    let mut offsets = [4, 8, 0, 0, 0, 0, 0, 0];
    let mut field = |slot: usize, bytes: &[u8]| {
        b.prepend(bytes);
        offsets[slot] = (b.buf.len() - start) as u16;
    };
    if mask.angular_velocity {
        field(
            7,
            state
                .angular_velocity
                .0
                .map(f32::to_le_bytes)
                .as_flattened(),
        );
    }
    if mask.linear_velocity {
        field(
            6,
            state.linear_velocity.0.map(f32::to_le_bytes).as_flattened(),
        );
    }
    if mask.tail_position {
        field(5, state.tail.0.map(f32::to_le_bytes).as_flattened());
    }
    if mask.head_position {
        field(4, state.head.0.map(f32::to_le_bytes).as_flattened());
    }
    if mask.orientation {
        field(
            3,
            state
                .output_orientation
                .xyzw()
                .map(f32::to_le_bytes)
                .as_flattened(),
        );
    }
    if mask.rotation {
        field(
            2,
            state.rotation.xyzw().map(f32::to_le_bytes).as_flattened(),
        );
    }
    let length = if mask.bone_length {
        state.length.0
    } else {
        0.0
    };
    b.prepend(&length.to_le_bytes());
    b.prepend(&[if mask.body_part { part } else { 0 }, 0, 0, 0]);
    b.buf.extend_from_slice(&[0; 4]);
    let pos = b.buf.len();
    let size = pos - start;
    // Convert the optional fields' end-relative positions to table-relative offsets.
    for offset in &mut offsets[2..] {
        if *offset != 0 {
            *offset = size as u16 - *offset;
        }
    }
    b.finish_table(pos, size, offsets)
}

fn encode_driver_headers(b: &mut FbBuilder, messages: &[DriverOutgoing<'_>]) -> Vec<usize> {
    messages
        .iter()
        .filter_map(|entry| {
            let (kind, table) = match entry.message {
                DriverMessage::HandshakeAvailable => (1u8, b.table([])),
                DriverMessage::HandshakeResponse { status, extensions } => {
                    let table = if extensions.flags == 0 && extensions.namespace == 0 {
                        b.table([Byte(status as u8)])
                    } else {
                        b.table([
                            Byte(status as u8),
                            Word(extensions.flags),
                            Word(extensions.namespace),
                        ])
                    };
                    (3u8, table)
                }
                DriverMessage::AddTrackerResponse { status, tracker_id } => {
                    (5u8, b.table([Byte(status as u8), Short(tracker_id)]))
                }
                DriverMessage::SkeletonUpdate {
                    pose,
                    mask,
                    sync,
                    fallback_hands,
                    fallback_arms,
                } => {
                    let mut bones = [0usize; dangofbt_domain::BONE_COUNT];
                    let mut count = 0;
                    if let Some(pose) = pose {
                        for bone in Bone::ALL {
                            if let Some(part) = WireVersion::Rewrite.body_part(bone) {
                                bones[count] =
                                    encode_masked_bone(b, part, &pose.bones[bone.index()], mask);
                                count += 1;
                            }
                        }
                    }
                    let bones = Ref(b.vector(&bones[..count]));
                    let table = if let Some(sync) = sync {
                        let mut fb_bones = [0usize; 2];
                        let mut fb_count = 0;
                        for (side, hand_bone) in
                            [(0usize, Bone::LeftHand), (1usize, Bone::RightHand)]
                        {
                            if let Some(state) = fallback_hands[side]
                                && let Some(part) = WireVersion::Rewrite.body_part(hand_bone)
                            {
                                fb_bones[fb_count] = encode_masked_bone(b, part, &state, mask);
                                fb_count += 1;
                            }
                        }
                        let fb_field = if fb_count > 0 {
                            Ref(b.vector(&fb_bones[..fb_count]))
                        } else {
                            Absent
                        };
                        let mut arms = [0; 2];
                        let mut arm_count = 0;
                        for (side, anchor) in fallback_arms.iter().enumerate() {
                            let Some(arm) = *anchor else { continue };
                            arms[arm_count] = b.table([
                                Byte(side as u8),
                                Vec3(arm.shoulder_pos),
                                Vec3(arm.elbow_pos),
                                Vec3(arm.wrist_pos),
                                Quat(arm.upper_arm_rot_xyzw),
                                Quat(arm.lower_arm_rot_xyzw),
                                Word(arm.upper_arm_length_m.to_bits()),
                                Word(arm.lower_arm_length_m.to_bits()),
                                Byte(arm.direct_obs_mask),
                                Short(arm.max_arm_obs_age_ms),
                            ]);
                            arm_count += 1;
                        }
                        let arm_field = if arm_count > 0 {
                            Ref(b.vector(&arms[..arm_count]))
                        } else {
                            Absent
                        };
                        b.table([
                            bones,
                            Quad(sync.pose_sequence),
                            Quad(sync.calibration_generation),
                            Quad(sync.solved_at_ns),
                            Quad(sync.fallback_revision),
                            fb_field,
                            arm_field,
                        ])
                    } else {
                        b.table([bones])
                    };
                    (9u8, table)
                }
                DriverMessage::BoneBatteryUpdate {
                    bone,
                    battery_level,
                    charging,
                } => {
                    let part = WireVersion::Rewrite.body_part(bone)?;
                    (
                        10u8,
                        b.table([Byte(part), Byte(battery_level), Byte(u8::from(charging))]),
                    )
                }
                DriverMessage::TrackerModels(models) => (
                    DRIVER_MSG_TRACKER_MODELS,
                    b.table([Quad(models.wifi), Quad(models.hid)]),
                ),
                DriverMessage::SkeletalHands { sides, coverage } => (
                    DRIVER_MSG_SKELETAL_HANDS,
                    b.table([Byte(sides), Short(coverage[0]), Short(coverage[1])]),
                ),
                DriverMessage::NativeHandConfig { sides } => {
                    (DRIVER_MSG_NATIVE_HAND_CONFIG, b.table([Byte(sides)]))
                }
                DriverMessage::FallbackEligibilityUpdate(data) => {
                    let encode_hand = |b: &mut FbBuilder, hand: HandFallbackEligibility| {
                        let (has_ticket, full_gen, opened, expires) =
                            if let Some(ticket) = hand.calibration_ticket {
                                (
                                    Byte(1),
                                    Quad(ticket.full_generation),
                                    Quad(ticket.opened_at_ns),
                                    Quad(ticket.expires_at_ns),
                                )
                            } else {
                                (Byte(0), Absent, Absent, Absent)
                            };
                        Ref(b.table([
                            Quad(hand.source_epoch),
                            Byte(hand.availability as u8),
                            has_ticket,
                            full_gen,
                            opened,
                            expires,
                        ]))
                    };
                    let left = encode_hand(b, data.left);
                    let right = encode_hand(b, data.right);
                    let [left_reduced, right_reduced] = [data.left_reduced, data.right_reduced]
                        .map(|hand| {
                            hand.map_or(Absent, |r| {
                                Ref(b.table([
                                    Byte(r.chain_tier as u8),
                                    Byte(r.availability as u8),
                                    Quad(r.source_epoch),
                                    Byte(u8::from(r.has_torso_observation)),
                                ]))
                            })
                        });
                    (
                        DRIVER_MSG_FALLBACK_ELIGIBILITY_UPDATE,
                        b.table([
                            Quad(data.revision),
                            Quad(data.effective_from_pose_sequence),
                            Quad(data.calibration_generation),
                            Quad(data.binding_revision),
                            Byte(u8::from(data.tracking_paused)),
                            Byte(u8::from(data.fallback_enabled)),
                            Word(data.pose_deadzone_m.to_bits()),
                            Byte(u8::from(data.interpolation)),
                            Word(data.interpolation_range_m.to_bits()),
                            left,
                            right,
                            left_reduced,
                            right_reduced,
                        ]),
                    )
                }
            };
            let reply_to = entry.reply_to.map_or(Absent, Word);
            Some(b.table([Absent, reply_to, Byte(kind), Ref(table)]))
        })
        .collect()
}

/// Encodes one or more server-to-driver messages inside `MessageBundle.driver_msgs`.
#[must_use]
pub fn encode_driver_messages(messages: &[DriverOutgoing<'_>]) -> Vec<u8> {
    if messages.is_empty() {
        return Vec::new();
    }
    let mut b = FbBuilder::new();
    let headers = encode_driver_headers(&mut b, messages);
    b.finish_bundle(&[], &[], &headers)
}

/// Encodes server RPC messages and server-to-driver messages in a single `MessageBundle`.
#[must_use]
pub fn encode_driver_bundle(
    version: WireVersion,
    rpc: &[RpcResponse<'_>],
    driver: &[DriverOutgoing<'_>],
) -> Vec<u8> {
    if rpc.is_empty() && driver.is_empty() {
        return Vec::new();
    }
    let mut b = FbBuilder::new();
    let rpc_headers = encode_rpc_headers(&mut b, version, rpc);
    let driver_headers = encode_driver_headers(&mut b, driver);
    b.finish_bundle(&[], &rpc_headers, &driver_headers)
}

/// Decoded `RpcMessage::BoneRoutingSettingsResponse` payload for tests and inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedBoneRouting {
    pub reply_to: Option<u32>,
    pub automatic: bool,
    pub routes: Vec<(Bone, Vec<RoutingOutput>)>,
    pub output_states: Vec<(RoutingOutput, RoutingOutputState)>,
}

/// Encodes a client `RpcMessage::BoneRoutingSettingsRequest` bundle.
#[must_use]
pub fn encode_bone_routing_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 111, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::DriverSettingsRequest` (Rewrite 114) bundle.
#[must_use]
pub fn encode_driver_settings_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 114, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::ChangeDriverSettingsRequest` (Rewrite 116) full snapshot bundle.
#[must_use]
pub fn encode_change_driver_settings_request(
    tx_id: Option<u32>,
    data: DriverSettingsData,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([
        Byte(u8::from(data.enabled)),
        Byte(u8::from(data.send_velocity)),
        Byte(u8::from(data.controller_tracking_fallback)),
        Word(data.controller_tracking_fallback_pose_deadzone.to_bits()),
        Byte(u8::from(data.controller_tracking_fallback_interpolation)),
        Word(
            data.controller_tracking_fallback_interpolation_range
                .to_bits(),
        ),
    ]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 116, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a legacy 2-field `RpcMessage::ChangeDriverSettingsRequest` (Rewrite 116) bundle.
#[must_use]
pub fn encode_legacy_change_driver_settings_request(
    tx_id: Option<u32>,
    enabled: bool,
    send_velocity: bool,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([Byte(u8::from(enabled)), Byte(u8::from(send_velocity))]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 116, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::ResetRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_reset_request(
    tx_id: Option<u32>,
    kind: ResetType,
    body_parts: &[Bone],
    delay: Option<f32>,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let parts = if body_parts.is_empty() {
        Absent
    } else {
        let encoded: Vec<u8> = body_parts
            .iter()
            .filter_map(|&bone| WireVersion::Rewrite.body_part(bone))
            .collect();
        if encoded.is_empty() {
            Absent
        } else {
            Ref(b.byte_vector(&encoded, false))
        }
    };
    let delay_field = delay.map_or(Absent, |secs| Word(secs.to_bits()));
    let table = b.table([Byte(kind as u8), parts, delay_field]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 3, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::CancelResetRequest` bundle (Rewrite schema).
#[must_use]
pub fn encode_cancel_reset_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 132, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::ResetRequest(MOUNTING)` scoped to `[LEFT_FOOT, RIGHT_FOOT]`.
#[must_use]
pub fn encode_feet_mounting_reset_request(tx_id: Option<u32>) -> Vec<u8> {
    encode_reset_request(
        tx_id,
        ResetType::Mounting,
        &[Bone::LeftFoot, Bone::RightFoot],
        None,
    )
}

/// Encodes a client `RpcMessage::SetPauseTrackingRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_set_pause_tracking_request(tx_id: Option<u32>, paused: bool) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([Byte(u8::from(paused))]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 66, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::TrackingPauseStateRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_tracking_pause_state_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 72, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::AutoBoneProcessRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_autobone_process_request(
    tx_id: Option<u32>,
    process_type: AutoBoneProcessType,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([Byte(process_type as u8)]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 44, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::AutoBoneApplyRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_autobone_apply_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 68, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::AutoBoneStopRecordingRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_autobone_stop_recording_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 69, table, false);
    b.finish(&[], &[hdr])
}

/// Encodes a client `RpcMessage::AutoBoneCancelRecordingRequest` bundle (rewrite schema).
#[must_use]
pub fn encode_autobone_cancel_recording_request(tx_id: Option<u32>) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let table = b.table([]);
    let hdr = WireVersion::Rewrite.header(&mut b, tx_id, 70, table, false);
    b.finish(&[], &[hdr])
}

/// Decoded outgoing AutoBone RPC responses for clients and integration tests.
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedAutoBoneResponse {
    ProcessStatus {
        process_type: AutoBoneProcessType,
        current: u32,
        total: u32,
        completed: bool,
        success: bool,
        eta: f32,
    },
    Epoch {
        current_epoch: u32,
        total_epochs: u32,
        epoch_error: f32,
        adjusted_skeleton_parts: Vec<SkeletonPartData>,
    },
}

/// Decodes all `AutoBoneProcessStatusResponse` and `AutoBoneEpochResponse` entries from a rewrite bundle.
pub fn decode_autobone_responses(
    payload: &[u8],
) -> Result<Vec<(Option<u32>, DecodedAutoBoneResponse)>, DecodeError> {
    let root = Table::root(payload)?;
    let mut out = Vec::new();
    for entry in root.tables(1)? {
        let header = entry?;
        if header_version(header)? != WireVersion::Rewrite {
            continue;
        }
        let kind = header.u8(2)?;
        let Some(table) = header.table(3)? else {
            continue;
        };
        let reply_to = header.u32(1)?;
        match kind {
            45 => {
                let process_type = AutoBoneProcessType::decode(table.u8(0)?)?;
                let current = table.u32(1)?.unwrap_or(0);
                let total = table.u32(2)?.unwrap_or(0);
                let completed = table.u8(3)? != 0;
                let success = table.u8(4)? != 0;
                let eta = table.floats::<1>(5)?.map_or(0.0, |[v]| v);
                out.push((
                    reply_to,
                    DecodedAutoBoneResponse::ProcessStatus {
                        process_type,
                        current,
                        total,
                        completed,
                        success,
                        eta,
                    },
                ));
            }
            46 => {
                let current_epoch = table.u32(0)?.unwrap_or(0);
                let total_epochs = table.u32(1)?.unwrap_or(0);
                let epoch_error = table.floats::<1>(2)?.map_or(0.0, |[v]| v);
                let mut parts = Vec::new();
                for part_entry in table.tables(3)? {
                    let part = part_entry?;
                    parts.push(SkeletonPartData {
                        bone: part.u8(0)?,
                        value: part.floats::<1>(1)?.map_or(0.0, |[v]| v),
                        min_value: part.floats::<1>(2)?.map_or(0.0, |[v]| v),
                        max_value: part.floats::<1>(3)?.map_or(0.0, |[v]| v),
                    });
                }
                out.push((
                    reply_to,
                    DecodedAutoBoneResponse::Epoch {
                        current_epoch,
                        total_epochs,
                        epoch_error,
                        adjusted_skeleton_parts: parts,
                    },
                ));
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Decodes all `RpcMessage::BoneRoutingSettingsResponse` entries from a rewrite `MessageBundle`.
pub fn decode_bone_routing_responses(
    payload: &[u8],
) -> Result<Vec<DecodedBoneRouting>, DecodeError> {
    let decode_output = |byte: u8| match byte {
        0 => Ok(RoutingOutput::Driver),
        1 => Ok(RoutingOutput::VrcOsc),
        2 => Ok(RoutingOutput::Vmc),
        _ => Err(INVALID),
    };
    let decode_state = |byte: u8| match byte {
        0 => Ok(RoutingOutputState::Unsupported),
        1 => Ok(RoutingOutputState::Inactive),
        2 => Ok(RoutingOutputState::Active),
        3 => Ok(RoutingOutputState::Enabled),
        _ => Err(INVALID),
    };

    let root = Table::root(payload)?;
    let mut out = Vec::new();
    for header in root.tables(1)? {
        let header = header?;
        if header.u8(2)? != 112 {
            continue;
        }
        let Some(body) = header.table(3)? else {
            return Err(INVALID);
        };
        let mut routes = Vec::new();
        for route in body.tables(1)? {
            let route = route?;
            let Some(bone) = WireVersion::Rewrite.bone(route.u8(0)?) else {
                continue;
            };
            let mut outputs = Vec::new();
            for &byte in route.bytes(1)? {
                outputs.push(decode_output(byte)?);
            }
            routes.push((bone, outputs));
        }
        let mut output_states = Vec::new();
        for status in body.tables(2)? {
            let status = status?;
            output_states.push((decode_output(status.u8(0)?)?, decode_state(status.u8(4)?)?));
        }
        out.push(DecodedBoneRouting {
            reply_to: header.u32(1)?,
            automatic: body.u8(0)? != 0,
            routes,
            output_states,
        });
    }
    Ok(out)
}

/// Decodes all `RpcMessage::DriverSettingsResponse` (Rewrite 115) entries from a rewrite bundle.
pub fn decode_driver_settings_responses(
    payload: &[u8],
) -> Result<Vec<(Option<u32>, DriverSettingsData)>, DecodeError> {
    let root = Table::root(payload)?;
    let mut out = Vec::new();
    for header in root.tables(1)? {
        let header = header?;
        if header.u8(2)? != 115 {
            continue;
        }
        let Some(body) = header.table(3)? else {
            return Err(INVALID);
        };
        out.push((
            header.u32(1)?,
            DriverSettingsData {
                enabled: body.u8(0)? != 0,
                send_velocity: body.u8(1)? != 0,
                controller_tracking_fallback: body.u8(2)? != 0,
                controller_tracking_fallback_pose_deadzone: body
                    .floats::<1>(3)?
                    .map_or(0.0, |[v]| v),
                controller_tracking_fallback_interpolation: body.u8(4)? != 0,
                controller_tracking_fallback_interpolation_range: body
                    .floats::<1>(5)?
                    .map_or(0.0, |[v]| v),
            },
        ));
    }
    Ok(out)
}

/// Encodes client-to-server `driver_msgs` (useful for tests and driver simulators).
#[must_use]
pub fn encode_driver_requests(messages: &[DriverIncoming<'_>]) -> Vec<u8> {
    if messages.is_empty() {
        return Vec::new();
    }
    let mut b = FbBuilder::new();
    let headers: Vec<_> = messages
        .iter()
        .map(|entry| {
            let (kind, table) = match entry.message {
                DriverRequest::HandshakeRequest {
                    driver_name,
                    bone_mask,
                    extensions,
                } => {
                    let name = Ref(b.byte_vector(driver_name.as_bytes(), true));
                    let mask = bone_mask.map_or(Absent, |m| {
                        Ref(b.table([
                            Byte(u8::from(m.body_part)),
                            Byte(u8::from(m.bone_length)),
                            Byte(u8::from(m.rotation)),
                            Byte(u8::from(m.orientation)),
                            Byte(u8::from(m.head_position)),
                            Byte(u8::from(m.tail_position)),
                            Byte(u8::from(m.linear_velocity)),
                            Byte(u8::from(m.angular_velocity)),
                        ]))
                    });
                    let table = if extensions.flags == 0 && extensions.namespace == 0 {
                        b.table([name, mask])
                    } else {
                        b.table([
                            name,
                            mask,
                            Word(extensions.flags),
                            Word(extensions.namespace),
                        ])
                    };
                    (2u8, table)
                }
                DriverRequest::AddTrackerRequest {
                    hardware_identifier,
                    display_name,
                    manufacturer,
                    body_part,
                } => {
                    let hw = Ref(b.byte_vector(hardware_identifier.as_bytes(), true));
                    let display =
                        display_name.map_or(Absent, |s| Ref(b.byte_vector(s.as_bytes(), true)));
                    let mfr =
                        manufacturer.map_or(Absent, |s| Ref(b.byte_vector(s.as_bytes(), true)));
                    (4u8, b.table([hw, display, mfr, Byte(body_part)]))
                }
                DriverRequest::UpdateTrackerStatus { tracker_id, status } => {
                    (6u8, b.table([Short(tracker_id), Byte(status)]))
                }
                DriverRequest::UpdateTrackerBattery {
                    tracker_id,
                    battery_level,
                    charging,
                } => (
                    7u8,
                    b.table([
                        Short(tracker_id),
                        Byte(battery_level),
                        Byte(u8::from(charging)),
                    ]),
                ),
                DriverRequest::UpdateTrackerPosition {
                    tracker_id,
                    rotation,
                    position,
                    angular_velocity,
                    linear_velocity,
                    linear_acceleration,
                    sample,
                } => (
                    8u8,
                    b.table([
                        Short(tracker_id),
                        rotation.map_or(Absent, Quat),
                        position.map_or(Absent, Vec3),
                        angular_velocity.map_or(Absent, Vec3),
                        linear_velocity.map_or(Absent, Vec3),
                        linear_acceleration.map_or(Absent, Vec3),
                        sample.map_or(Absent, |s| Quad(s.retrieved_at_ns)),
                        sample.map_or(Absent, |s| Quad(s.reference_generation)),
                    ]),
                ),
                DriverRequest::NativeHandStatus { missing } => {
                    (DRIVER_MSG_NATIVE_HAND_STATUS, b.table([Byte(missing)]))
                }
                DriverRequest::FallbackStatusUpdate(data) => {
                    let encode_hand = |b: &mut FbBuilder, hand: HandRuntimeStatus<'_>| {
                        let hw = hand
                            .controller_hardware_id
                            .map_or(Absent, |s| Ref(b.byte_vector(s.as_bytes(), true)));
                        let div = hand.divergence_m.map_or(Absent, |v| Word(v.to_bits()));
                        Ref(b.table([
                            Byte(hand.state as u8),
                            Byte(hand.reason as u8),
                            hw,
                            Byte(u8::from(hand.virtual_hand_suppressed)),
                            div,
                            match hand.active_mode {
                                FallbackActiveMode::None => Absent,
                                mode => Byte(mode as u8),
                            },
                        ]))
                    };
                    let left = encode_hand(&mut b, data.left);
                    let right = encode_hand(&mut b, data.right);
                    (
                        DRIVER_MSG_FALLBACK_STATUS_UPDATE,
                        b.table([
                            Quad(data.binding_revision),
                            Quad(data.applied_revision),
                            Byte(data.hook_status as u8),
                            left,
                            right,
                        ]),
                    )
                }
            };
            let tx_id = entry.tx_id.map_or(Absent, Word);
            b.table([tx_id, Absent, Byte(kind), Ref(table)])
        })
        .collect();
    b.finish_bundle(&[], &[], &headers)
}

/// Decodes server-to-driver messages from `MessageBundle.driver_msgs`.
pub fn decode_driver_messages(payload: &[u8]) -> Result<Vec<DecodedDriverOutgoing>, DecodeError> {
    let root = Table::root(payload)?;
    let mut out = Vec::new();
    for entry in root.tables(2)? {
        let header = entry?;
        let kind = header.u8(2)?;
        if kind == 0 {
            continue;
        }
        let Some(table) = header.table(3)? else {
            return Err(INVALID);
        };
        let message = match kind {
            1 => DecodedDriverMessage::HandshakeAvailable,
            3 => {
                let status = match table.u8(0)? {
                    0 => HandshakeStatus::Accepted,
                    1 => HandshakeStatus::RejectedUnnamed,
                    2 => HandshakeStatus::RejectedDuplicate,
                    3 => HandshakeStatus::RejectedDisabled,
                    _ => return Err(INVALID),
                };
                DecodedDriverMessage::HandshakeResponse {
                    status,
                    extensions: DriverExtensions {
                        flags: table.u32(1)?.unwrap_or(0),
                        namespace: table.u32(2)?.unwrap_or(0),
                    },
                }
            }
            5 => {
                let status = match table.u8(0)? {
                    0 => AddTrackerStatus::Created,
                    1 => AddTrackerStatus::AlreadyExists,
                    2 => AddTrackerStatus::Error,
                    _ => return Err(INVALID),
                };
                DecodedDriverMessage::AddTrackerResponse {
                    status,
                    tracker_id: table.u16(1)?.unwrap_or_default(),
                }
            }
            9 => {
                let mut bones = Vec::new();
                for bone_entry in table.tables(0)? {
                    let bone = bone_entry?;
                    if let Some(part) = WireVersion::Rewrite.bone(bone.u8(0)?) {
                        bones.push(DriverBonePose {
                            bone: part,
                            length: bone.floats::<1>(1)?.map(|[len]| len),
                            rotation: bone.floats(2)?,
                            orientation: bone.floats(3)?,
                            head: bone.floats(4)?,
                            tail: bone.floats(5)?,
                            linear_velocity: bone.floats(6)?,
                            angular_velocity: bone.floats(7)?,
                        });
                    }
                }
                let sync = match (table.u64(1)?, table.u64(2)?, table.u64(3)?, table.u64(4)?) {
                    (
                        Some(pose_sequence),
                        Some(calibration_generation),
                        Some(solved_at_ns),
                        Some(fallback_revision),
                    ) => Some(SkeletonSyncMeta {
                        pose_sequence,
                        calibration_generation,
                        solved_at_ns,
                        fallback_revision,
                    }),
                    (None, None, None, None) => None,
                    _ => return Err(INVALID),
                };
                let mut fallback_hands = Vec::new();
                for bone_entry in table.tables(5)? {
                    let bone = bone_entry?;
                    if let Some(part) = WireVersion::Rewrite.bone(bone.u8(0)?) {
                        fallback_hands.push(DriverBonePose {
                            bone: part,
                            length: bone.floats::<1>(1)?.map(|[len]| len),
                            rotation: bone.floats(2)?,
                            orientation: bone.floats(3)?,
                            head: bone.floats(4)?,
                            tail: bone.floats(5)?,
                            linear_velocity: bone.floats(6)?,
                            angular_velocity: bone.floats(7)?,
                        });
                    }
                }
                let mut fallback_arms = Vec::new();
                for entry in table.tables(6)? {
                    let arm = entry?;
                    let side = arm.u8(0)?;
                    if side > 1 {
                        continue;
                    }
                    let (
                        Some(shoulder_pos),
                        Some(elbow_pos),
                        Some(wrist_pos),
                        Some(upper_arm_rot_xyzw),
                        Some(lower_arm_rot_xyzw),
                    ) = (
                        arm.floats(1)?,
                        arm.floats(2)?,
                        arm.floats(3)?,
                        arm.floats(4)?,
                        arm.floats(5)?,
                    )
                    else {
                        continue;
                    };
                    fallback_arms.push(DriverArmAnchorPose {
                        side,
                        anchor: FallbackArmAnchor {
                            shoulder_pos,
                            elbow_pos,
                            wrist_pos,
                            upper_arm_rot_xyzw,
                            lower_arm_rot_xyzw,
                            upper_arm_length_m: arm.floats::<1>(6)?.map_or(0.0, |[v]| v),
                            lower_arm_length_m: arm.floats::<1>(7)?.map_or(0.0, |[v]| v),
                            direct_obs_mask: arm.u8(8)?,
                            max_arm_obs_age_ms: arm.u16(9)?.unwrap_or_default(),
                        },
                    });
                }
                DecodedDriverMessage::SkeletonUpdate {
                    bones,
                    sync,
                    fallback_hands,
                    fallback_arms,
                }
            }
            10 => {
                let Some(bone) = WireVersion::Rewrite.bone(table.u8(0)?) else {
                    continue;
                };
                DecodedDriverMessage::BoneBatteryUpdate {
                    bone,
                    battery_level: table.u8(1)?,
                    charging: table.u8(2)? != 0,
                }
            }
            DRIVER_MSG_TRACKER_MODELS => DecodedDriverMessage::TrackerModels(TrackerModels {
                wifi: table.u64(0)?.unwrap_or_default(),
                hid: table.u64(1)?.unwrap_or_default(),
            }),
            DRIVER_MSG_SKELETAL_HANDS => DecodedDriverMessage::SkeletalHands {
                sides: table.u8(0)?,
                coverage: [
                    table.u16(1)?.unwrap_or_default(),
                    table.u16(2)?.unwrap_or_default(),
                ],
            },
            DRIVER_MSG_NATIVE_HAND_CONFIG => DecodedDriverMessage::NativeHandConfig {
                sides: table.u8(0)? & 3,
            },
            DRIVER_MSG_FALLBACK_ELIGIBILITY_UPDATE => {
                let decode_hand = |t: Table<'_>| -> Result<HandFallbackEligibility, DecodeError> {
                    let has_ticket = t.u8(2)? != 0;
                    let calibration_ticket = if has_ticket {
                        Some(FallbackCalibrationTicket {
                            full_generation: t.u64(3)?.ok_or(INVALID)?,
                            opened_at_ns: t.u64(4)?.ok_or(INVALID)?,
                            expires_at_ns: t.u64(5)?.ok_or(INVALID)?,
                        })
                    } else {
                        None
                    };
                    Ok(HandFallbackEligibility {
                        source_epoch: t.u64(0)?.unwrap_or(0),
                        availability: FallbackAvailability::from_wire(t.u8(1)?),
                        calibration_ticket,
                    })
                };
                let decode_reduced = |t: Table<'_>| -> Result<ReducedHandEligibility, DecodeError> {
                    Ok(ReducedHandEligibility {
                        chain_tier: fallback_chain_tier_from_wire(t.u8(0)?),
                        availability: FallbackAvailability::from_wire(t.u8(1)?),
                        source_epoch: t.u64(2)?.unwrap_or_default(),
                        has_torso_observation: t.u8(3)? != 0,
                    })
                };
                DecodedDriverMessage::FallbackEligibilityUpdate(FallbackEligibilityUpdateData {
                    revision: table.u64(0)?.unwrap_or(0),
                    effective_from_pose_sequence: table.u64(1)?.unwrap_or(0),
                    calibration_generation: table.u64(2)?.unwrap_or(0),
                    binding_revision: table.u64(3)?.unwrap_or(0),
                    tracking_paused: table.u8(4)? != 0,
                    fallback_enabled: table.u8(5)? != 0,
                    pose_deadzone_m: table.floats::<1>(6)?.map_or(0.0, |[v]| v),
                    interpolation: table.u8(7)? != 0,
                    interpolation_range_m: table.floats::<1>(8)?.map_or(0.0, |[v]| v),
                    left: table
                        .table(9)?
                        .map(decode_hand)
                        .transpose()?
                        .unwrap_or_default(),
                    right: table
                        .table(10)?
                        .map(decode_hand)
                        .transpose()?
                        .unwrap_or_default(),
                    left_reduced: table.table(11)?.map(decode_reduced).transpose()?,
                    right_reduced: table.table(12)?.map(decode_reduced).transpose()?,
                })
            }
            _ => continue,
        };
        out.push(DecodedDriverOutgoing {
            reply_to: header.u32(1)?,
            message,
        });
    }
    Ok(out)
}

/// A solved bone reconstructed from a SolarXR feed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeedBone {
    pub bone: Bone,
    pub length: Option<f32>,
    pub rotation: Option<[f32; 4]>,
    pub head: Option<[f32; 3]>,
    pub tail: Option<[f32; 3]>,
}

/// One incoming snapshot in a response bundle.
#[derive(Debug, PartialEq)]
pub struct FeedUpdate<'a> {
    pub index: u8,
    pub trackers: Vec<TrackerData<'a>>,
    pub bones: Vec<FeedBone>,
}

/// The recognized RPC replies and snapshots in one response bundle.
#[derive(Debug, Default, PartialEq)]
pub struct Responses<'a> {
    pub rpc: Vec<RpcResponse<'a>>,
    pub feeds: Vec<FeedUpdate<'a>>,
}

/// Decodes supported replies and feed fields, using the negotiated schema for feeds.
pub fn decode_responses(
    payload: &[u8],
    version: WireVersion,
) -> Result<Responses<'_>, DecodeError> {
    let root = Table::root(payload)?;
    let mut responses = Responses::default();
    for entry in root.tables(1)? {
        let header = entry?;
        if header_version(header)? != version {
            return Err(INVALID);
        }
        let (reply_slot, type_slot, value_slot) = if version == WireVersion::Rewrite {
            (1, 2, 3)
        } else {
            (0, 1, 2)
        };
        let kind = header.u8(type_slot)?;
        let message = match kind {
            2 => {
                header.table(value_slot)?.ok_or(INVALID)?;
                Response::Heartbeat
            }
            4 => {
                let table = header.table(value_slot)?.ok_or(INVALID)?;
                let status = match table.u8(1)? {
                    0 => ResetStatus::Started,
                    1 => ResetStatus::Finished,
                    3 if version == WireVersion::Rewrite => ResetStatus::Failed,
                    _ => continue,
                };
                Response::Reset {
                    kind: ResetType::decode(table.u8(0)?)?,
                    status,
                    body_parts: table.bytes(2)?,
                }
            }
            42 if version == WireVersion::Legacy => {
                header.table(value_slot)?.ok_or(INVALID)?;
                Response::StatusSystem
            }
            73 if version == WireVersion::Rewrite => {
                let table = header.table(value_slot)?.ok_or(INVALID)?;
                Response::TrackingPauseState {
                    paused: table.u8(0)? != 0,
                }
            }
            115 if version == WireVersion::Rewrite => {
                let table = header.table(value_slot)?.ok_or(INVALID)?;
                Response::DriverSettings(DriverSettingsData {
                    enabled: table.u8(0)? != 0,
                    send_velocity: table.u8(1)? != 0,
                    controller_tracking_fallback: table.u8(2)? != 0,
                    controller_tracking_fallback_pose_deadzone: table
                        .floats::<1>(3)?
                        .map_or(0.0, |[v]| v),
                    controller_tracking_fallback_interpolation: table.u8(4)? != 0,
                    controller_tracking_fallback_interpolation_range: table
                        .floats::<1>(5)?
                        .map_or(0.0, |[v]| v),
                })
            }
            _ => continue,
        };
        responses.rpc.push(RpcResponse {
            reply_to: header.u32(reply_slot)?,
            message,
        });
    }
    for entry in root.tables(0)? {
        let header = entry?;
        if header.u8(0)? == 3 {
            responses
                .feeds
                .push(decode_feed(header.table(1)?.ok_or(INVALID)?, version)?);
        }
    }
    Ok(responses)
}

fn decode_feed(update: Table<'_>, version: WireVersion) -> Result<FeedUpdate<'_>, DecodeError> {
    let (bone_slot, index_slot, length_slot, rotation_slot, head_slot) = match version {
        WireVersion::Rewrite => (1, 2, 1, 2, 4),
        WireVersion::Legacy => (2, 4, 2, 1, 3),
    };
    let mut feed = FeedUpdate {
        index: update.u8(index_slot)?,
        trackers: Vec::new(),
        bones: Vec::new(),
    };
    for device in update.tables(0)? {
        for tracker in device?.tables(4)? {
            feed.trackers.push(decode_tracker(tracker?, version)?);
        }
    }
    for part in update.tables(bone_slot)? {
        let part = part?;
        if let Some(bone) = version.bone(part.u8(0)?) {
            feed.bones.push(FeedBone {
                bone,
                length: part.floats::<1>(length_slot)?.map(|[length]| length),
                rotation: part.floats(rotation_slot)?,
                head: part.floats(head_slot)?,
                tail: if version == WireVersion::Rewrite {
                    part.floats(5)?
                } else {
                    None
                },
            });
        }
    }
    Ok(feed)
}

fn decode_tracker(
    tracker: Table<'_>,
    version: WireVersion,
) -> Result<TrackerData<'_>, DecodeError> {
    let (id, info_slot, status_slot, position_slot, imu_slot, part_slot) = match version {
        WireVersion::Rewrite => (tracker.u16(1)?.unwrap_or_default(), 2, 3, 5, 0, 2),
        WireVersion::Legacy => {
            let id = tracker
                .table(0)?
                .map_or(Ok(0), |id| id.u8(1).map(u16::from))?;
            (id, 1, 2, 4, 6, 1)
        }
    };
    let info = tracker.table(info_slot)?;
    let rewrite = info.filter(|_| version == WireVersion::Rewrite);
    let (is_imu, assigned_bone, name) = match info {
        Some(info) => (
            info.u8(imu_slot)? != 0,
            version.bone(info.u8(part_slot)?),
            info.string(7)?.unwrap_or_default(),
        ),
        None => (false, None, ""),
    };
    Ok(TrackerData {
        id,
        is_imu,
        assigned_bone,
        name: Cow::Borrowed(name),
        custom_name: rewrite
            .map_or(Ok(None), |i| i.string(8))?
            .map(Cow::Borrowed),
        mounting_orientation: rewrite.map_or(Ok(None), |i| i.floats(4))?,
        mounting_reset_orientation: rewrite.map_or(Ok(None), |i| i.floats(5))?,
        force_manual_mounting: rewrite.map_or(Ok(0), |i| i.u8(6))? != 0,
        last_mounting_method: rewrite.map_or(Ok(0), |i| i.u8(9))?,
        magnetometer: rewrite.map_or(Ok(0), |i| i.u8(10))?,
        bone_offset: rewrite.map_or(Ok(None), |i| i.floats(11))?,
        status: tracker.u8(status_slot)?,
        tps: tracker.u16(11)?.unwrap_or_default(),
        temperature: tracker.floats::<1>(7)?.map(|[temperature]| temperature),
        battery_pct: None,
        battery_volts: None,
        raw_rotation: tracker.floats(if version == WireVersion::Rewrite {
            4
        } else {
            3
        })?,
        linear_acceleration: tracker.floats(8)?,
        position: tracker.floats(position_slot)?,
        adjusted_rotation: tracker.floats(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{MonoTime, Point, PoseTime, ProfileEpoch, Revision, Rotation};

    // Produced with Google's FlatBufferBuilder, using the pinned schemas above.
    const HEARTBEAT_REWRITE: &str = "0c0000000800080000000400080000000400000001000000100000000c001000040000000b000c000c0000001100000000000001080000000400040004000000";
    const HEARTBEAT_LEGACY: &str = "0c00000008000800000004000800000004000000010000001000000000000a00100004000b000c000a0000001100000000000001080000000400040004000000";
    const RESET_YAW: &str = "0c0000000800080000000400080000000400000001000000100000000c001000040000000b000c000c0000002a00000000000003080000000400040004000000";
    const RESET_FULL: &str = "0c0000000800080000000400080000000400000001000000100000000c001200040000000b000c000c0000002a000000000000030c00000000000600080007000600000000000001";

    fn unhex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn heartbeat_handles_both_header_layouts_and_correlates_transaction() {
        for (wire, golden) in [
            (WireVersion::Rewrite, HEARTBEAT_REWRITE),
            (WireVersion::Legacy, HEARTBEAT_LEGACY),
        ] {
            let payload = unhex(golden);
            let requests = decode_requests(&payload).unwrap();
            assert_eq!(requests.version, Some(wire));
            assert_eq!(
                requests.rpc,
                [RpcRequest {
                    tx_id: Some(17),
                    message: Request::Heartbeat
                }]
            );
            let expected = [RpcResponse {
                reply_to: Some(17),
                message: Response::Heartbeat,
            }];
            let response = encode_responses(wire, &expected, &[], [], None);
            assert_eq!(decode_responses(&response, wire).unwrap().rpc, expected);
            let header = Table::root(&response)
                .unwrap()
                .tables(1)
                .unwrap()
                .next()
                .unwrap()
                .unwrap();
            if wire == WireVersion::Rewrite {
                assert_eq!(header.u32(0).unwrap(), None);
                assert_eq!(header.u32(1).unwrap(), Some(17));
                assert_eq!(header.u8(2).unwrap(), 2);
            } else {
                assert_eq!(header.u32(0).unwrap(), Some(17));
                assert_eq!(header.u8(1).unwrap(), 2);
            }
            for end in 0..payload.len() {
                assert!(
                    decode_requests(&payload[..end]).is_err(),
                    "truncated at {end}"
                );
            }
        }
    }

    #[test]
    fn reset_reads_omitted_yaw_and_preserves_all_reset_types() {
        let full = unhex(RESET_FULL);
        let mut mounting = full.clone();
        *mounting.last_mut().unwrap() = 2;
        for (payload, kind) in [
            (unhex(RESET_YAW), ResetType::Yaw),
            (full, ResetType::Full),
            (mounting, ResetType::Mounting),
        ] {
            let requests = decode_requests(&payload).unwrap();
            assert_eq!(
                requests.rpc,
                [RpcRequest {
                    tx_id: Some(42),
                    message: Request::Reset {
                        kind,
                        body_parts: &[],
                        delay: None
                    }
                }]
            );
            for version in [WireVersion::Rewrite, WireVersion::Legacy] {
                let replies = [
                    RpcResponse {
                        reply_to: Some(42),
                        message: Response::Reset {
                            kind,
                            status: ResetStatus::Started,
                            body_parts: &[1],
                        },
                    },
                    RpcResponse {
                        reply_to: Some(42),
                        message: Response::Reset {
                            kind,
                            status: ResetStatus::Finished,
                            body_parts: &[1],
                        },
                    },
                ];
                let response = encode_responses(version, &replies, &[], [], None);
                assert_eq!(decode_responses(&response, version).unwrap().rpc, replies);
            }
        }
    }

    #[test]
    fn tracker_update_separates_rewrite_force_and_offset_from_legacy_name() {
        for (version, flag) in [
            (WireVersion::Rewrite, Byte(1)),
            (WireVersion::Rewrite, Absent),
            (WireVersion::Legacy, Absent),
        ] {
            let mut b = FbBuilder::new();
            let name = Ref(b.byte_vector(b"Foot", true));
            let rotation = [0.0, 1.0, 0.0, 0.0];
            let offset = [0.1, 0.2, 0.3];
            let table = match version {
                WireVersion::Rewrite => {
                    b.table([Short(8), Byte(4), Quat(rotation), flag, name, Vec3(offset)])
                }
                WireVersion::Legacy => {
                    let id = b.table([Byte(1), Byte(8)]);
                    b.table([Ref(id), Byte(4), Quat(rotation), name])
                }
            };
            let header = version.header(&mut b, Some(1), 5, table, false);
            let bytes = b.finish(&[], &[header]);
            assert_eq!(
                decode_requests(&bytes).unwrap().rpc[0].message,
                Request::AssignTracker {
                    tracker_id: 8,
                    body_part: 4,
                    mounting: Some(rotation),
                    force_manual_mounting: matches!(flag, Byte(1)),
                    name: Some("Foot"),
                    bone_offset: (version == WireVersion::Rewrite).then_some(offset),
                }
            );
        }
    }

    #[test]
    fn feed_structs_have_aligned_vtable_fields_and_real_coordinates() {
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::Head.index()] = BoneState::new(
            Point::new(0.5, 2.0, -1.0),
            Point::new(0.5, 1.75, -1.0),
            Rotation::IDENTITY,
        );
        let tracker = TrackerData {
            id: 14,
            status: 2,
            is_imu: true,
            name: "Tracker".into(),
            custom_name: None,
            assigned_bone: Some(Bone::Head),
            mounting_orientation: None,
            mounting_reset_orientation: None,
            force_manual_mounting: false,
            last_mounting_method: 0,
            magnetometer: 0,
            bone_offset: None,
            tps: 120,
            temperature: Some(30.0),
            battery_pct: None,
            battery_volts: None,
            raw_rotation: None,
            linear_acceleration: None,
            position: Some([0.5, 2.0, -1.0]),
            adjusted_rotation: Some([0.0, 0.0, 0.0, 1.0]),
        };
        for version in [WireVersion::Rewrite, WireVersion::Legacy] {
            let mut tracker = tracker.clone();
            if version == WireVersion::Rewrite {
                tracker.custom_name = Some("Headset".into());
                tracker.mounting_orientation = Some([0.0, 1.0, 0.0, 0.0]);
                tracker.mounting_reset_orientation = Some([0.0, 0.0, 0.0, 1.0]);
                tracker.force_manual_mounting = true;
                tracker.last_mounting_method = 1;
                tracker.magnetometer = 2;
                tracker.bone_offset = Some([0.0, 0.0, 0.1]);
            }
            let payload = encode_responses(version, &[], &[7], [tracker.clone()], Some(&pose));
            let root = Table::root(&payload).unwrap();
            let header = root.tables(0).unwrap().next().unwrap().unwrap();
            assert_eq!(header.u8(0).unwrap(), 3);
            let update = header.table(1).unwrap().unwrap();
            let head = update
                .tables(if version == WireVersion::Rewrite {
                    1
                } else {
                    2
                })
                .unwrap()
                .next()
                .unwrap()
                .unwrap();
            assert_eq!(head.u8(0).unwrap(), 1);
            if version == WireVersion::Rewrite {
                let device = update.tables(0).unwrap().next().unwrap().unwrap();
                let data = device.tables(4).unwrap().next().unwrap().unwrap();
                let info = data.table(2).unwrap().unwrap();
                assert_eq!(info.u8(6).unwrap(), 1);
                assert_eq!(info.string(7).unwrap(), Some("Tracker"));
                assert_eq!(info.string(8).unwrap(), Some("Headset"));
                assert_eq!(info.u8(9).unwrap(), 1);
                assert_eq!(info.u8(10).unwrap(), 2);
                assert_eq!(info.floats::<3>(11).unwrap(), tracker.bone_offset);
            }
            let (rotation_slot, position_slot) = if version == WireVersion::Rewrite {
                (2, 4)
            } else {
                (1, 3)
            };
            let rotation_at = head.field(rotation_slot, 16, 4).unwrap().unwrap();
            let position_at = head.field(position_slot, 12, 4).unwrap().unwrap();
            assert_eq!(rotation_at % 4, 0);
            assert_eq!(position_at % 4, 0);
            assert_eq!(
                &payload[position_at..position_at + 12],
                &[0, 0, 0, 63, 0, 0, 0, 64, 0, 0, 128, 191]
            );
            let reply = decode_responses(&payload, version).unwrap();
            assert_eq!(reply.feeds[0].index, 7);
            assert_eq!(
                reply.feeds[0].trackers.as_slice(),
                std::slice::from_ref(&tracker)
            );
            assert_eq!(reply.feeds[0].bones[0].length, Some(0.25));
            assert_eq!(reply.feeds[0].bones[0].rotation, tracker.adjusted_rotation);
            assert_eq!(reply.feeds[0].bones[0].head, tracker.position);
        }
    }

    #[test]
    fn reads_shared_forward_vtables_and_empty_start_closes_feeds() {
        // The reference builder deduplicates vtables, so several offsets point forward.
        let heartbeats = unhex(
            "0c00000008000800000004000800000004000000020000002800000004000000ecffffff000000010200000004000000e0ffffff0c0010000800000007000c000c0000000000000101000000080000000400040004000000",
        );
        let rpc = decode_requests(&heartbeats).unwrap().rpc;
        assert_eq!(
            rpc.iter().map(|request| request.tx_id).collect::<Vec<_>>(),
            [Some(1), Some(2)]
        );

        let start_stop = unhex(
            "04000000b6ffffff0400000002000000300000000c00000008000c0007000800080000000000000204000000deffffff040000000000000008000e000700080008000000000000020c00000000000600080004000600000004000000020000001c0000000c00000000000600060004000600000015000600080006000600000000001400",
        );
        assert_eq!(
            decode_requests(&start_stop).unwrap().feeds,
            [
                FeedRequest::StartDataFeed { count: 2 },
                FeedRequest::CloseDataFeed
            ],
        );
    }

    #[test]
    fn skeletal_hands_keep_legacy_sides_and_optional_measurements() {
        let mut b = FbBuilder::new();
        let legacy = b.table([Byte(2)]);
        let header = b.table([Absent, Absent, Byte(DRIVER_MSG_SKELETAL_HANDS), Ref(legacy)]);
        let bytes = b.finish_bundle(&[], &[], &[header]);
        assert_eq!(
            decode_driver_messages(&bytes).unwrap()[0].message,
            DecodedDriverMessage::SkeletalHands {
                sides: 2,
                coverage: [0; 2]
            }
        );

        let coverage = [u16::MAX, 0x4010];
        let bytes = encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletalHands { sides: 3, coverage },
        }]);
        assert_eq!(
            decode_driver_messages(&bytes).unwrap()[0].message,
            DecodedDriverMessage::SkeletalHands { sides: 3, coverage }
        );
    }

    #[test]
    fn driver_protocol_requests_and_responses_round_trip() {
        let mask = BoneMask {
            body_part: true,
            bone_length: true,
            rotation: true,
            orientation: false,
            head_position: true,
            tail_position: true,
            linear_velocity: true,
            angular_velocity: false,
        };
        let incoming = [
            DriverIncoming {
                tx_id: Some(7),
                message: DriverRequest::HandshakeRequest {
                    driver_name: "SteamVR",
                    bone_mask: Some(mask),
                    extensions: DriverExtensions::NONE,
                },
            },
            DriverIncoming {
                tx_id: Some(8),
                message: DriverRequest::AddTrackerRequest {
                    hardware_identifier: "LHR-1234",
                    display_name: Some("Meta Quest 3 (Left Controller)"),
                    manufacturer: Some("Meta"),
                    body_part: 18,
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerStatus {
                    tracker_id: 1,
                    status: 2,
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerBattery {
                    tracker_id: 1,
                    battery_level: 85,
                    charging: true,
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerPosition {
                    tracker_id: 1,
                    rotation: Some([0.0, 0.0, 0.0, 1.0]),
                    position: Some([0.1, 1.6, -0.2]),
                    angular_velocity: None,
                    linear_velocity: Some([1.0, 2.0, 3.0]),
                    linear_acceleration: None,
                    sample: None,
                },
            },
        ];
        let encoded_req = encode_driver_requests(&incoming);
        let decoded_req = decode_requests(&encoded_req).unwrap();
        assert_eq!(decoded_req.driver, incoming);

        let mut pose = PoseFrame {
            sequence: 3,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::Hip.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.75, 0.0),
            Rotation::IDENTITY,
        );
        let outgoing = [
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::HandshakeAvailable,
            },
            DriverOutgoing {
                reply_to: Some(7),
                message: DriverMessage::HandshakeResponse {
                    status: HandshakeStatus::Accepted,
                    extensions: DriverExtensions::NONE,
                },
            },
            DriverOutgoing {
                reply_to: Some(8),
                message: DriverMessage::AddTrackerResponse {
                    status: AddTrackerStatus::Created,
                    tracker_id: 1,
                },
            },
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate {
                    pose: Some(&pose),
                    mask,
                    sync: None,
                    fallback_hands: [None; 2],
                    fallback_arms: [None; 2],
                },
            },
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::BoneBatteryUpdate {
                    bone: Bone::Hip,
                    battery_level: 85,
                    charging: true,
                },
            },
        ];
        let encoded_resp = encode_driver_messages(&outgoing);
        let decoded_resp = decode_driver_messages(&encoded_resp).unwrap();
        assert_eq!(decoded_resp.len(), 5);
        assert_eq!(
            decoded_resp[0],
            DecodedDriverOutgoing {
                reply_to: None,
                message: DecodedDriverMessage::HandshakeAvailable,
            }
        );
        assert_eq!(
            decoded_resp[1],
            DecodedDriverOutgoing {
                reply_to: Some(7),
                message: DecodedDriverMessage::HandshakeResponse {
                    status: HandshakeStatus::Accepted,
                    extensions: DriverExtensions::NONE,
                },
            }
        );
        assert_eq!(
            decoded_resp[2],
            DecodedDriverOutgoing {
                reply_to: Some(8),
                message: DecodedDriverMessage::AddTrackerResponse {
                    status: AddTrackerStatus::Created,
                    tracker_id: 1,
                },
            }
        );
        match &decoded_resp[3].message {
            DecodedDriverMessage::SkeletonUpdate {
                bones,
                sync,
                fallback_hands,
                fallback_arms,
            } => {
                assert!(fallback_arms.is_empty());
                assert_eq!(*sync, None);
                assert!(fallback_hands.is_empty());
                let hip = bones.iter().find(|b| b.bone == Bone::Hip).unwrap();
                assert_eq!(hip.head, Some([0.0, 1.0, 0.0]));
                assert_eq!(hip.tail, Some([0.0, 0.75, 0.0]));
                assert_eq!(hip.length, Some(0.25));
            }
            other => panic!("expected SkeletonUpdate, got {other:?}"),
        }
        assert_eq!(
            decoded_resp[4],
            DecodedDriverOutgoing {
                reply_to: None,
                message: DecodedDriverMessage::BoneBatteryUpdate {
                    bone: Bone::Hip,
                    battery_level: 85,
                    charging: true,
                },
            }
        );
    }

    #[test]
    fn driver_protocol_cpp_flatbuffer_wire_layout_decodes_exact_slots() {
        // Hand-assembled FlatBuffer matching flatc / C++ FlatBufferBuilder output from
        // `driver_slimevr`: reversed object field packing, `tx_id = 0` present in vtable
        // (`uint32 = null`), default-elided scalars (`charging = false` omitted from vtable),
        // and inline `Quat` (x,y,z,w) + `Vec3f` (x,y,z) structs on `UpdateTrackerPosition`.
        struct RawFb(Vec<u8>);
        impl RawFb {
            fn align(&mut self, align: usize) {
                while !self.0.len().is_multiple_of(align) {
                    self.0.push(0);
                }
            }
            fn push_bytes(&mut self, data: &[u8]) {
                self.0.extend_from_slice(data);
            }
            fn push_u16(&mut self, v: u16) {
                self.push_bytes(&v.to_le_bytes());
            }
            fn push_i32(&mut self, v: i32) {
                self.push_bytes(&v.to_le_bytes());
            }
            fn push_u32(&mut self, v: u32) {
                self.push_bytes(&v.to_le_bytes());
            }
            fn push_f32(&mut self, v: f32) {
                self.push_bytes(&v.to_le_bytes());
            }
        }

        let write_str = |fb: &mut RawFb, s: &str| -> usize {
            fb.align(4);
            let at = fb.0.len();
            fb.push_u32(s.len() as u32);
            fb.push_bytes(s.as_bytes());
            fb.0.push(0);
            fb.align(4);
            at
        };

        // Headers precede their union targets for forward uoffsets:
        // C++ packs the inline acceleration first, immediately after the vtable offset.
        let mut wire = RawFb(vec![0; 4]);
        let vt_b = wire.0.len();
        for v in [10u16, 8, 0, 0, 4] {
            wire.push_u16(v);
        }
        wire.align(4);
        let root_pos = wire.0.len();
        wire.push_i32((root_pos - vt_b) as i32);
        let vec_ref_at = wire.0.len();
        wire.push_u32(0);

        let vt1 = wire.0.len();
        for v in [12u16, 16, 4, 0, 8, 12] {
            wire.push_u16(v);
        }
        let vt2 = wire.0.len();
        for v in [12u16, 12, 0, 0, 4, 8] {
            wire.push_u16(v);
        }
        let vt3 = wire.0.len();
        for v in [12u16, 20, 8, 12, 16, 4] {
            wire.push_u16(v);
        }
        let vt4 = wire.0.len();
        for v in [8u16, 8, 4, 6] {
            wire.push_u16(v);
        }
        wire.align(4);

        let vec_pos = wire.0.len();
        wire.push_u32(3);
        let elem0 = wire.0.len();
        wire.push_u32(0);
        let elem1 = wire.0.len();
        wire.push_u32(0);
        let elem2 = wire.0.len();
        wire.push_u32(0);

        // Header 0: tx_id = Some(0), kind = 4 (AddTrackerRequest)
        let h0 = wire.0.len();
        wire.push_i32((h0 - vt1) as i32);
        wire.push_u32(0); // tx_id = 0!
        wire.0.extend_from_slice(&[4, 0, 0, 0]);
        let h0_msg = wire.0.len();
        wire.push_u32(0);

        // Header 1: tx_id = None, kind = 7 (UpdateTrackerBattery)
        let h1 = wire.0.len();
        wire.push_i32((h1 - vt2) as i32);
        wire.0.extend_from_slice(&[7, 0, 0, 0]);
        let h1_msg = wire.0.len();
        wire.push_u32(0);

        // Header 2: tx_id = None, kind = 8 (UpdateTrackerPosition)
        let h2 = wire.0.len();
        wire.push_i32((h2 - vt2) as i32);
        wire.0.extend_from_slice(&[8, 0, 0, 0]);
        let h2_msg = wire.0.len();
        wire.push_u32(0);

        // Payloads
        let p0 = wire.0.len();
        wire.push_i32((p0 - vt3) as i32);
        wire.0.extend_from_slice(&[1, 0, 0, 0]);
        let p0_hw = wire.0.len();
        wire.push_u32(0);
        let p0_name = wire.0.len();
        wire.push_u32(0);
        let p0_mfr = wire.0.len();
        wire.push_u32(0);
        let ws_hw = write_str(&mut wire, "1PASH5D1P17365");
        let ws_name = write_str(&mut wire, "Meta Quest 3");
        let ws_mfr = write_str(&mut wire, "Oculus");

        let p1 = wire.0.len();
        wire.push_i32((p1 - vt4) as i32);
        wire.push_u16(3);
        wire.0.extend_from_slice(&[97, 0]);

        let p2 = wire.0.len();
        let p2_soffset = wire.0.len();
        wire.push_i32(0);
        for f in [
            4.0f32, 5.0, -6.0, 0.01, -0.02, 0.03, -0.5, 0.25, 1.5, 1.25, 1.62, -0.45, 0.1, -0.2,
            0.3, 0.9,
        ] {
            wire.push_f32(f);
        }
        wire.push_u16(3);
        wire.push_u16(0);
        // Place `vt5` after `p2` (`soffset < 0`) to exercise C++ FlatBufferBuilder vtable order too.
        let vt5 = wire.0.len();
        for v in [16u16, 72, 68, 52, 40, 28, 16, 4] {
            wire.push_u16(v);
        }
        wire.align(4);
        wire.0[p2_soffset..p2_soffset + 4].copy_from_slice(&(-((vt5 - p2) as i32)).to_le_bytes());

        let patch = |buf: &mut [u8], at: usize, to: usize| {
            buf[at..at + 4].copy_from_slice(&((to - at) as u32).to_le_bytes());
        };
        patch(&mut wire.0, 0, root_pos);
        patch(&mut wire.0, vec_ref_at, vec_pos);
        patch(&mut wire.0, elem0, h0);
        patch(&mut wire.0, elem1, h1);
        patch(&mut wire.0, elem2, h2);
        patch(&mut wire.0, h0_msg, p0);
        patch(&mut wire.0, h1_msg, p1);
        patch(&mut wire.0, h2_msg, p2);
        patch(&mut wire.0, p0_hw, ws_hw);
        patch(&mut wire.0, p0_name, ws_name);
        patch(&mut wire.0, p0_mfr, ws_mfr);

        let decoded = decode_requests(&wire.0).unwrap();
        assert_eq!(
            decoded.driver,
            [
                DriverIncoming {
                    tx_id: Some(0),
                    message: DriverRequest::AddTrackerRequest {
                        hardware_identifier: "1PASH5D1P17365",
                        display_name: Some("Meta Quest 3"),
                        manufacturer: Some("Oculus"),
                        body_part: 1,
                    },
                },
                DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::UpdateTrackerBattery {
                        tracker_id: 3,
                        battery_level: 97,
                        charging: false,
                    },
                },
                DriverIncoming {
                    tx_id: None,
                    message: DriverRequest::UpdateTrackerPosition {
                        tracker_id: 3,
                        rotation: Some([0.1, -0.2, 0.3, 0.9]),
                        position: Some([1.25, 1.62, -0.45]),
                        angular_velocity: Some([-0.5, 0.25, 1.5]),
                        linear_velocity: Some([0.01, -0.02, 0.03]),
                        linear_acceleration: Some([4.0, 5.0, -6.0]),
                        sample: None,
                    },
                },
            ]
        );
    }

    #[test]
    fn encodes_bone_routing_settings_response_and_decodes_request() {
        // Minimal MessageBundle with RpcMessageHeader(tx_id = 7, type = 111 BoneRoutingSettingsRequest).
        let mut req_builder = FbBuilder::new();
        let req_table = req_builder.table([]);
        let req_hdr = WireVersion::Rewrite.header(&mut req_builder, Some(7), 111, req_table, false);
        let req_bytes = req_builder.finish(&[], &[req_hdr]);
        let decoded = decode_requests(&req_bytes).unwrap();
        assert_eq!(
            decoded.rpc,
            [RpcRequest {
                tx_id: Some(7),
                message: Request::BoneRoutingSettings,
            }]
        );

        let routes = [BoneRouteData {
            bone: Bone::Hip,
            outputs: &[RoutingOutput::Driver, RoutingOutput::Vmc],
        }];
        let outputs = [RoutingOutputStatusData {
            output: RoutingOutput::Driver,
            accepts_bones: &[Bone::Hip, Bone::UpperChest],
            requires_bones: &[],
            conflicting_outputs: &[RoutingOutput::VrcOsc],
            state: RoutingOutputState::Active,
            overridable_bones: &[Bone::LeftHand, Bone::RightHand],
        }];
        let bundle = encode_driver_bundle(
            WireVersion::Rewrite,
            &[RpcResponse {
                reply_to: Some(7),
                message: Response::BoneRoutingSettings(BoneRoutingSettingsData {
                    automatic: true,
                    routes: &routes,
                    outputs: &outputs,
                }),
            }],
            &[DriverOutgoing {
                reply_to: None,
                message: DriverMessage::HandshakeAvailable,
            }],
        );
        let root = Table::root(&bundle).unwrap();
        let rpcs: Vec<_> = root
            .tables(1)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(rpcs.len(), 1);
        assert_eq!(rpcs[0].u32(1).unwrap(), Some(7)); // reply_to
        assert_eq!(rpcs[0].u8(2).unwrap(), 112); // BoneRoutingSettingsResponse
        let body = rpcs[0].table(3).unwrap().unwrap();
        assert_eq!(body.u8(0).unwrap(), 1); // automatic
        let decoded_routes: Vec<_> = body
            .tables(1)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(decoded_routes.len(), 1);
        assert_eq!(
            decoded_routes[0].u8(0).unwrap(),
            Bone::Hip.solarxr_body_part_id()
        );
        assert_eq!(decoded_routes[0].bytes(1).unwrap(), [0, 2]);
        let decoded_outputs: Vec<_> = body
            .tables(2)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(decoded_outputs.len(), 1);
        assert_eq!(decoded_outputs[0].u8(0).unwrap(), 0); // Driver
        assert_eq!(
            decoded_outputs[0].bytes(1).unwrap(),
            [
                Bone::Hip.solarxr_body_part_id(),
                Bone::UpperChest.solarxr_body_part_id()
            ]
        );
        assert!(decoded_outputs[0].bytes(2).unwrap().is_empty());
        assert_eq!(decoded_outputs[0].bytes(3).unwrap(), [1]); // VrcOsc conflict
        assert_eq!(decoded_outputs[0].u8(4).unwrap(), 2); // Active
        assert_eq!(
            decoded_outputs[0].bytes(5).unwrap(),
            [
                Bone::LeftHand.solarxr_body_part_id(),
                Bone::RightHand.solarxr_body_part_id()
            ]
        );
        let driver_msgs: Vec<_> = root
            .tables(2)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(driver_msgs.len(), 1);
        assert_eq!(driver_msgs[0].u8(2).unwrap(), 1); // HandshakeAvailable
    }

    #[test]
    fn driver_bone_pose_preserves_distinct_orientation_and_optional_velocities() {
        let mut pose = PoseFrame {
            sequence: 0,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        let hip_idx = Bone::Hip.index();
        pose.bones[hip_idx].length = dangofbt_domain::Metres(0.24);
        pose.bones[hip_idx].rotation =
            Rotation::try_from_xyzw([0.0, 0.70710677, 0.0, 0.70710677]).unwrap();
        pose.bones[hip_idx].output_orientation =
            Rotation::try_from_xyzw([0.5, 0.5, 0.5, 0.5]).unwrap();
        pose.bones[hip_idx].geometric_orientation =
            Rotation::try_from_xyzw([0.0, 0.0, 0.70710677, 0.70710677]).unwrap();
        pose.bones[hip_idx].head = Point::new(0.1, 0.9, -0.2);
        pose.bones[hip_idx].tail = Point::new(0.1, 0.7, -0.2);
        pose.bones[hip_idx].linear_velocity = dangofbt_domain::Vector::new(1.2, -0.4, 0.8);
        pose.bones[hip_idx].angular_velocity = dangofbt_domain::Vector::new(-0.3, 2.5, 0.1);

        let full_mask = BoneMask {
            body_part: true,
            bone_length: true,
            rotation: true,
            orientation: true,
            head_position: true,
            tail_position: true,
            linear_velocity: true,
            angular_velocity: true,
        };
        let encoded_full = encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletonUpdate {
                pose: Some(&pose),
                mask: full_mask,
                sync: None,
                fallback_hands: [None; 2],
                fallback_arms: [None; 2],
            },
        }]);
        let decoded_full = decode_driver_messages(&encoded_full).unwrap();
        let DecodedDriverMessage::SkeletonUpdate { bones, .. } = &decoded_full[0].message else {
            panic!("expected SkeletonUpdate");
        };
        let hip = bones.iter().find(|b| b.bone == Bone::Hip).unwrap();
        assert_eq!(hip.length, Some(0.24));
        assert_eq!(hip.rotation, Some(pose.bones[hip_idx].rotation.xyzw()));
        assert_eq!(
            hip.orientation,
            Some(pose.bones[hip_idx].output_orientation.xyzw())
        );
        assert_ne!(hip.rotation, hip.orientation);
        assert_eq!(hip.head, Some([0.1, 0.9, -0.2]));
        assert_eq!(hip.tail, Some([0.1, 0.7, -0.2]));
        assert_eq!(hip.linear_velocity, Some([1.2, -0.4, 0.8]));
        assert_eq!(hip.angular_velocity, Some([-0.3, 2.5, 0.1]));

        let no_vel_mask = BoneMask {
            linear_velocity: false,
            angular_velocity: false,
            ..full_mask
        };
        let encoded_no_vel = encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletonUpdate {
                pose: Some(&pose),
                mask: no_vel_mask,
                sync: None,
                fallback_hands: [None; 2],
                fallback_arms: [None; 2],
            },
        }]);
        let decoded_no_vel = decode_driver_messages(&encoded_no_vel).unwrap();
        let DecodedDriverMessage::SkeletonUpdate {
            bones: bones_no_vel,
            ..
        } = &decoded_no_vel[0].message
        else {
            panic!("expected SkeletonUpdate");
        };
        let hip_no_vel = bones_no_vel.iter().find(|b| b.bone == Bone::Hip).unwrap();
        assert_eq!(hip_no_vel.rotation, hip.rotation);
        assert_eq!(hip_no_vel.orientation, hip.orientation);
        assert_eq!(hip_no_vel.linear_velocity, None);
        assert_eq!(hip_no_vel.angular_velocity, None);

        let sparse = encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletonUpdate {
                pose: Some(&pose),
                mask: BoneMask {
                    body_part: true,
                    orientation: true,
                    tail_position: true,
                    linear_velocity: true,
                    ..BoneMask::default()
                },
                sync: None,
                fallback_hands: [None; 2],
                fallback_arms: [None; 2],
            },
        }]);
        let sparse = decode_driver_messages(&sparse).unwrap();
        let DecodedDriverMessage::SkeletonUpdate { bones, .. } = &sparse[0].message else {
            panic!("expected SkeletonUpdate");
        };
        let sparse_hip = bones.iter().find(|b| b.bone == Bone::Hip).unwrap();
        assert_eq!(sparse_hip.rotation, None);
        assert_eq!(sparse_hip.orientation, hip.orientation);
        assert_eq!(sparse_hip.head, None);
        assert_eq!(sparse_hip.tail, hip.tail);
        assert_eq!(sparse_hip.linear_velocity, hip.linear_velocity);
        assert_eq!(sparse_hip.angular_velocity, None);
    }

    #[test]
    fn client_rpc_encoders_roundtrip_and_match_schema() {
        let yaw = encode_reset_request(Some(42), ResetType::Yaw, &[], None);
        let decoded_yaw = decode_requests(&yaw).unwrap();
        assert_eq!(decoded_yaw.version, Some(WireVersion::Rewrite));
        assert_eq!(
            decoded_yaw.rpc,
            [RpcRequest {
                tx_id: Some(42),
                message: Request::Reset {
                    kind: ResetType::Yaw,
                    body_parts: &[],
                    delay: None,
                },
            }]
        );
        // Cross-check against upstream-generated RESET_YAW golden fixture.
        let golden_yaw_bytes = unhex(RESET_YAW);
        let golden_yaw = decode_requests(&golden_yaw_bytes).unwrap();
        assert_eq!(decoded_yaw.rpc, golden_yaw.rpc);

        let full = encode_reset_request(Some(42), ResetType::Full, &[], None);
        let decoded_full = decode_requests(&full).unwrap();
        let golden_full_bytes = unhex(RESET_FULL);
        let golden_full = decode_requests(&golden_full_bytes).unwrap();
        assert_eq!(decoded_full.rpc, golden_full.rpc);

        let mounting = encode_reset_request(None, ResetType::Mounting, &[], Some(0.0));
        let decoded_mounting = decode_requests(&mounting).unwrap();
        assert_eq!(
            decoded_mounting.rpc,
            [RpcRequest {
                tx_id: None,
                message: Request::Reset {
                    kind: ResetType::Mounting,
                    body_parts: &[],
                    delay: Some(0.0),
                },
            }]
        );

        let feet = encode_feet_mounting_reset_request(Some(9));
        let decoded_feet = decode_requests(&feet).unwrap();
        assert_eq!(
            decoded_feet.rpc,
            [RpcRequest {
                tx_id: Some(9),
                message: Request::Reset {
                    kind: ResetType::Mounting,
                    body_parts: &[
                        Bone::LeftFoot.solarxr_body_part_id(),
                        Bone::RightFoot.solarxr_body_part_id(),
                    ],
                    delay: None,
                },
            }]
        );

        let pause_true = encode_set_pause_tracking_request(Some(11), true);
        assert_eq!(
            decode_requests(&pause_true).unwrap().rpc,
            [RpcRequest {
                tx_id: Some(11),
                message: Request::SetPauseTracking(true),
            }]
        );

        let pause_query = encode_tracking_pause_state_request(Some(12));
        assert_eq!(
            decode_requests(&pause_query).unwrap().rpc,
            [RpcRequest {
                tx_id: Some(12),
                message: Request::TrackingPauseState,
            }]
        );

        let pause_resp = encode_responses(
            WireVersion::Rewrite,
            &[RpcResponse {
                reply_to: Some(12),
                message: Response::TrackingPauseState { paused: true },
            }],
            &[],
            [],
            None,
        );
        assert_eq!(
            decode_responses(&pause_resp, WireVersion::Rewrite)
                .unwrap()
                .rpc,
            [RpcResponse {
                reply_to: Some(12),
                message: Response::TrackingPauseState { paused: true },
            }]
        );
    }

    #[test]
    fn rest_foot_encodes_orientation_for_legacy_and_segment_rotation_for_rewrite() {
        // Bone-aligned foot rest orientation rotates -Y down to -Z forward (+90 deg about +X).
        let foot_offset =
            Rotation::from_axis_angle(dangofbt_domain::Vector::X, std::f32::consts::FRAC_PI_2);
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::LeftFoot.index()] = BoneState {
            head: Point::new(0.0, 0.1, 0.0),
            tail: Point::new(0.0, 0.1, -0.15),
            length: dangofbt_domain::Metres(0.15),
            rotation: Rotation::IDENTITY,
            geometric_orientation: foot_offset,
            output_orientation: foot_offset,
            linear_velocity: dangofbt_domain::Vector::ZERO,
            angular_velocity: dangofbt_domain::Vector::ZERO,
        };

        let legacy_payload = encode_responses(WireVersion::Legacy, &[], &[1], [], Some(&pose));
        let legacy_reply = decode_responses(&legacy_payload, WireVersion::Legacy).unwrap();
        let legacy_foot = legacy_reply.feeds[0]
            .bones
            .iter()
            .find(|b| b.bone == Bone::LeftFoot)
            .unwrap();
        assert_eq!(legacy_foot.rotation, Some(foot_offset.xyzw()));
        let legacy_quat =
            Rotation::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>::try_from_xyzw(
                legacy_foot.rotation.unwrap(),
            )
            .unwrap();
        let legacy_dir = legacy_quat.rotate_vector(dangofbt_domain::Vector::new(0.0, -1.0, 0.0));
        assert!(
            (legacy_dir - dangofbt_domain::Vector::new(0.0, 0.0, -1.0)).length() < 1e-5,
            "legacy_dir={legacy_dir:?}"
        );

        let rewrite_payload = encode_responses(WireVersion::Rewrite, &[], &[1], [], Some(&pose));
        let rewrite_reply = decode_responses(&rewrite_payload, WireVersion::Rewrite).unwrap();
        let rewrite_foot = rewrite_reply.feeds[0]
            .bones
            .iter()
            .find(|b| b.bone == Bone::LeftFoot)
            .unwrap();
        assert_eq!(
            rewrite_foot.rotation,
            Some(
                Rotation::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>::IDENTITY
                    .xyzw()
            )
        );

        let root = Table::root(&rewrite_payload).unwrap();
        let header = root.tables(0).unwrap().next().unwrap().unwrap();
        let update = header.table(1).unwrap().unwrap();
        let rewrite_bone = update
            .tables(1)
            .unwrap()
            .map(Result::unwrap)
            .find(|t| t.u8(0).ok() == Some(WireVersion::Rewrite.body_part(Bone::LeftFoot).unwrap()))
            .unwrap();
        let rewrite_orient = rewrite_bone.floats::<4>(3).unwrap().unwrap();
        assert_eq!(rewrite_orient, foot_offset.xyzw());
        let rewrite_quat =
            Rotation::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>::try_from_xyzw(
                rewrite_orient,
            )
            .unwrap();
        let rewrite_dir = rewrite_quat.rotate_vector(dangofbt_domain::Vector::new(0.0, -1.0, 0.0));
        assert!(
            (rewrite_dir - dangofbt_domain::Vector::new(0.0, 0.0, -1.0)).length() < 1e-5,
            "rewrite_dir={rewrite_dir:?}"
        );
    }

    #[test]
    fn legacy_foot_encoding_preserves_floor_tail_endpoint_from_ankle_pivot() {
        let foot_orient =
            Rotation::from_axis_angle(dangofbt_domain::Vector::X, std::f32::consts::FRAC_PI_2);
        let tail_off = dangofbt_domain::Vector::new(0.0, -0.07, -0.115);
        let head = Point::new(0.0, 0.07, 0.0);
        let tail = Point::new(0.0, 0.0, -0.115);
        let mut pose = PoseFrame {
            sequence: 2,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::LeftFoot.index()] = BoneState {
            head,
            tail,
            length: dangofbt_domain::Metres(tail_off.length()),
            rotation: Rotation::IDENTITY,
            geometric_orientation: Rotation::from_two_vectors(
                dangofbt_domain::Vector::new(0.0, -1.0, 0.0),
                tail_off,
            ),
            output_orientation: foot_orient,
            linear_velocity: dangofbt_domain::Vector::ZERO,
            angular_velocity: dangofbt_domain::Vector::ZERO,
        };

        let legacy_payload = encode_responses(WireVersion::Legacy, &[], &[1], [], Some(&pose));
        let legacy_reply = decode_responses(&legacy_payload, WireVersion::Legacy).unwrap();
        let legacy_foot = legacy_reply.feeds[0]
            .bones
            .iter()
            .find(|b| b.bone == Bone::LeftFoot)
            .unwrap();
        let leg_h = legacy_foot.head.unwrap();
        let leg_head = Point::new(leg_h[0], leg_h[1], leg_h[2]);
        let leg_rot =
            Rotation::<dangofbt_domain::BoneSpace, dangofbt_domain::WorldSpace>::try_from_xyzw(
                legacy_foot.rotation.unwrap(),
            )
            .unwrap();
        let leg_len = legacy_foot.length.unwrap();
        let leg_tail =
            leg_head + leg_rot.rotate_vector(dangofbt_domain::Vector::new(0.0, -leg_len, 0.0));
        assert!(
            leg_tail.distance(tail) < 1e-5,
            "legacy reconstructed tail {leg_tail:?} != {tail:?}"
        );

        let rewrite_payload = encode_responses(WireVersion::Rewrite, &[], &[1], [], Some(&pose));
        let rewrite_reply = decode_responses(&rewrite_payload, WireVersion::Rewrite).unwrap();
        let rewrite_foot = rewrite_reply.feeds[0]
            .bones
            .iter()
            .find(|b| b.bone == Bone::LeftFoot)
            .unwrap();
        assert_eq!(rewrite_foot.head, Some(head.0));
        assert_eq!(rewrite_foot.tail, Some(tail.0));
    }

    #[test]
    fn autobone_rpc_requests_and_responses_roundtrip() {
        let req_record = encode_autobone_process_request(Some(11), AutoBoneProcessType::Record);
        let decoded = decode_requests(&req_record).unwrap();
        assert_eq!(decoded.version, Some(WireVersion::Rewrite));
        assert_eq!(decoded.rpc.len(), 1);
        assert_eq!(decoded.rpc[0].tx_id, Some(11));
        assert_eq!(
            decoded.rpc[0].message,
            Request::AutoBoneProcess {
                process_type: AutoBoneProcessType::Record,
            }
        );

        let req_apply = encode_autobone_apply_request(Some(12));
        assert_eq!(
            decode_requests(&req_apply).unwrap().rpc[0].message,
            Request::AutoBoneApply
        );
        let req_stop = encode_autobone_stop_recording_request(Some(13));
        assert_eq!(
            decode_requests(&req_stop).unwrap().rpc[0].message,
            Request::AutoBoneStopRecording
        );
        let req_cancel = encode_autobone_cancel_recording_request(Some(14));
        assert_eq!(
            decode_requests(&req_cancel).unwrap().rpc[0].message,
            Request::AutoBoneCancelRecording
        );

        let parts = [
            SkeletonPartData {
                bone: 8,
                value: 0.42,
                min_value: 0.0,
                max_value: 0.0,
            },
            SkeletonPartData {
                bone: 9,
                value: 0.43,
                min_value: 0.0,
                max_value: 0.0,
            },
        ];
        let payload = encode_responses(
            WireVersion::Rewrite,
            &[
                RpcResponse {
                    reply_to: Some(21),
                    message: Response::AutoBoneProcessStatus {
                        process_type: AutoBoneProcessType::Record,
                        current: 35,
                        total: 100,
                        completed: false,
                        success: true,
                        eta: 6.5,
                    },
                },
                RpcResponse {
                    reply_to: None,
                    message: Response::AutoBoneEpoch {
                        current_epoch: 1,
                        total_epochs: 1,
                        epoch_error: 0.012,
                        adjusted_skeleton_parts: &parts,
                    },
                },
            ],
            &[],
            [],
            None,
        );
        let responses = decode_autobone_responses(&payload).unwrap();
        assert_eq!(responses.len(), 2);
        assert_eq!(
            responses[0],
            (
                Some(21),
                DecodedAutoBoneResponse::ProcessStatus {
                    process_type: AutoBoneProcessType::Record,
                    current: 35,
                    total: 100,
                    completed: false,
                    success: true,
                    eta: 6.5,
                }
            )
        );
        assert_eq!(
            responses[1],
            (
                None,
                DecodedAutoBoneResponse::Epoch {
                    current_epoch: 1,
                    total_epochs: 1,
                    epoch_error: 0.012,
                    adjusted_skeleton_parts: parts.to_vec(),
                }
            )
        );
    }

    #[test]
    fn driver_settings_rpc_114_115_116_presence_and_alignment() {
        let req = encode_driver_settings_request(Some(9));
        let decoded_req = decode_requests(&req).unwrap();
        assert_eq!(decoded_req.version, Some(WireVersion::Rewrite));
        assert_eq!(
            decoded_req.rpc,
            vec![RpcRequest {
                tx_id: Some(9),
                message: Request::DriverSettings,
            }]
        );

        let full = DriverSettingsData {
            enabled: true,
            send_velocity: true,
            controller_tracking_fallback: true,
            controller_tracking_fallback_pose_deadzone: 0.25,
            controller_tracking_fallback_interpolation: true,
            controller_tracking_fallback_interpolation_range: 0.65,
        };
        let resp = encode_responses(
            WireVersion::Rewrite,
            &[RpcResponse {
                reply_to: Some(9),
                message: Response::DriverSettings(full),
            }],
            &[],
            [],
            None,
        );
        let decoded_resp = decode_responses(&resp, WireVersion::Rewrite).unwrap();
        assert_eq!(
            decoded_resp.rpc,
            vec![RpcResponse {
                reply_to: Some(9),
                message: Response::DriverSettings(full),
            }]
        );
        assert_eq!(
            decode_driver_settings_responses(&resp).unwrap(),
            vec![(Some(9), full)]
        );

        let change_full = encode_change_driver_settings_request(Some(10), full);
        let decoded_full = decode_requests(&change_full).unwrap();
        assert_eq!(
            decoded_full.rpc,
            vec![RpcRequest {
                tx_id: Some(10),
                message: Request::ChangeDriverSettings(ChangeDriverSettingsData {
                    enabled: true,
                    send_velocity: true,
                    fallback: ChangeDriverSettingsFallback::Full {
                        enabled: true,
                        pose_deadzone: 0.25,
                        interpolation: true,
                        interpolation_range: 0.65,
                    },
                }),
            }]
        );

        let change_legacy = encode_legacy_change_driver_settings_request(Some(11), true, false);
        let decoded_legacy = decode_requests(&change_legacy).unwrap();
        assert_eq!(
            decoded_legacy.rpc,
            vec![RpcRequest {
                tx_id: Some(11),
                message: Request::ChangeDriverSettings(ChangeDriverSettingsData {
                    enabled: true,
                    send_velocity: false,
                    fallback: ChangeDriverSettingsFallback::Preserve,
                }),
            }]
        );

        // 6-slot snapshot where default-false bools (slots 2 and 4) are omitted,
        // while float slots 3 and 5 are physically present.
        let mut b = FbBuilder::new();
        let table = b.table([
            Byte(1),
            Byte(0),
            Absent,
            Word(0.20_f32.to_bits()),
            Absent,
            Word(0.50_f32.to_bits()),
        ]);
        let hdr = WireVersion::Rewrite.header(&mut b, Some(12), 116, table, false);
        let omitted_false_buf = b.finish(&[], &[hdr]);
        let decoded_omitted = decode_requests(&omitted_false_buf).unwrap();
        assert_eq!(
            decoded_omitted.rpc,
            vec![RpcRequest {
                tx_id: Some(12),
                message: Request::ChangeDriverSettings(ChangeDriverSettingsData {
                    enabled: true,
                    send_velocity: false,
                    fallback: ChangeDriverSettingsFallback::Full {
                        enabled: false,
                        pose_deadzone: 0.20,
                        interpolation: false,
                        interpolation_range: 0.50,
                    },
                }),
            }]
        );

        // Malformed partial (slot 3 present, slot 5 absent) -> InvalidPartial.
        let mut b = FbBuilder::new();
        let table = b.table([Byte(1), Byte(1), Byte(1), Word(0.20_f32.to_bits())]);
        let hdr = WireVersion::Rewrite.header(&mut b, Some(13), 116, table, false);
        let partial_buf = b.finish(&[], &[hdr]);
        let decoded_partial = decode_requests(&partial_buf).unwrap();
        assert_eq!(
            decoded_partial.rpc,
            vec![RpcRequest {
                tx_id: Some(13),
                message: Request::ChangeDriverSettings(ChangeDriverSettingsData {
                    enabled: true,
                    send_velocity: true,
                    fallback: ChangeDriverSettingsFallback::InvalidPartial,
                }),
            }]
        );
    }

    #[test]
    fn driver_pose_time_extension_keeps_legacy_fields_and_eight_byte_alignment() {
        let ext = DriverExtensions::dangofbt(DRIVER_EXT_POSE_TIME_V2);
        assert!(ext.has_pose_time_v2());
        let v1 = DriverExtensions::dangofbt(1 << 1);
        assert_eq!(ext.negotiate(v1), DriverExtensions::NONE);
        assert_eq!(
            ext.negotiate(DriverExtensions::NONE),
            DriverExtensions::NONE
        );
        let meta = DriverPoseMeta {
            retrieved_at_ns: 0x0123_4567_89AB_CDEF,
            reference_generation: 0xFEDC_BA98_7654_3210,
        };
        let accel = Some([0.25, -1.5, 3.0]);
        for (linear_acceleration, sample) in [
            (None, None),
            (accel, None),
            (None, Some(meta)),
            (accel, Some(meta)),
        ] {
            let incoming = [DriverIncoming {
                tx_id: None,
                message: DriverRequest::UpdateTrackerPosition {
                    tracker_id: 7,
                    rotation: Some([0.0, 0.0, 0.0, 1.0]),
                    position: Some([0.1, 1.7, -0.2]),
                    angular_velocity: None,
                    linear_velocity: Some([0.0, 0.0, 0.5]),
                    linear_acceleration,
                    sample,
                },
            }];
            let encoded = encode_driver_requests(&incoming);
            assert_eq!(decode_requests(&encoded).unwrap().driver, incoming);
            let table = driver_payload(&encoded, 0);
            assert_eq!(table.u16(0).unwrap(), Some(7));
            assert_eq!(table.floats::<3>(2).unwrap(), Some([0.1, 1.7, -0.2]));
            assert_eq!(table.floats::<3>(5).unwrap(), linear_acceleration);
            assert_eq!(table.u64(6).unwrap(), sample.map(|s| s.retrieved_at_ns));
            assert_eq!(
                table.u64(7).unwrap(),
                sample.map(|s| s.reference_generation)
            );
            if sample.is_some() {
                for slot in [6, 7] {
                    assert!(table.field(slot, 8, 8).unwrap().unwrap().is_multiple_of(8));
                }
            }
        }
    }

    #[test]
    fn driver_pose_time_rejects_either_half_of_the_pair() {
        for slot in [6, 7] {
            let mut b = FbBuilder::new();
            let mut fields = [Absent; 8];
            fields[0] = Short(1);
            fields[slot] = Quad(42);
            let pose = b.table(fields);
            let header = b.table([Absent, Absent, Byte(8), Ref(pose)]);
            assert!(decode_requests(&b.finish_bundle(&[], &[], &[header])).is_err());
        }
    }

    fn driver_payload(buf: &[u8], index: usize) -> Table<'_> {
        let header = Table::root(buf)
            .unwrap()
            .tables(2)
            .unwrap()
            .nth(index)
            .unwrap()
            .unwrap();
        header.table(3).unwrap().unwrap()
    }

    #[test]
    fn short_occlusion_requires_fallback_v1_and_roundtrips_status() {
        let v1 = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
        let short = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_SHORT_OCCLUSION);
        let both = DriverExtensions::slimevr_rust(v1.flags | short.flags);
        assert!(both.negotiate(both).has_fallback_short_occlusion());
        assert_eq!(both.negotiate(v1), v1);
        assert!(!v1.has_fallback_short_occlusion());
        assert!(!both.negotiate(short).has_fallback_short_occlusion());

        let requests = [
            DriverIncoming {
                tx_id: Some(1),
                message: DriverRequest::HandshakeRequest {
                    driver_name: "SteamVR",
                    bone_mask: None,
                    extensions: both,
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::FallbackStatusUpdate(FallbackStatusUpdateData {
                    left: HandRuntimeStatus {
                        active_mode: FallbackActiveMode::TwoImuAnchored,
                        reason: FallbackHandReason::BudgetExhausted,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            },
        ];
        let bytes = encode_driver_requests(&requests);
        assert_eq!(decode_requests(&bytes).unwrap().driver, requests);
        let left = driver_payload(&bytes, 1).table(3).unwrap().unwrap();
        assert_eq!(left.u8(1).unwrap(), 10);
        assert_eq!(left.u8(5).unwrap(), 2);
    }

    #[test]
    fn short_occlusion_roundtrips_arm_anchors_and_reduced_epochs() {
        let arm = FallbackArmAnchor {
            shoulder_pos: [0.2, 1.5, 0.0],
            elbow_pos: [0.2, 1.2, 0.0],
            wrist_pos: [0.2, 1.2, -0.25],
            upper_arm_rot_xyzw: [0.0, 0.0, 0.0, 1.0],
            lower_arm_rot_xyzw: [0.5, -0.5, 0.5, 0.5],
            upper_arm_length_m: 0.3,
            lower_arm_length_m: 0.25,
            direct_obs_mask: 0x13,
            max_arm_obs_age_ms: 301,
        };
        let sync = SkeletonSyncMeta {
            pose_sequence: 42,
            calibration_generation: 7,
            solved_at_ns: 987_654_321_123,
            fallback_revision: 11,
        };
        let eligibility = FallbackEligibilityUpdateData {
            revision: 11,
            effective_from_pose_sequence: 42,
            calibration_generation: 7,
            binding_revision: 5,
            tracking_paused: false,
            fallback_enabled: true,
            pose_deadzone_m: 0.2,
            interpolation: true,
            interpolation_range_m: 0.5,
            left: HandFallbackEligibility::default(),
            right: HandFallbackEligibility::default(),
            left_reduced: Some(ReducedHandEligibility {
                chain_tier: FallbackChainTier::OneImuUpperArm,
                availability: FallbackAvailability::MissingArmImu,
                source_epoch: 0x0123_4567_89AB_CDEF,
                has_torso_observation: false,
            }),
            right_reduced: Some(ReducedHandEligibility {
                chain_tier: FallbackChainTier::TwoImuArm,
                availability: FallbackAvailability::Ready,
                source_epoch: 0xFEDC_BA98_7654_3210,
                has_torso_observation: true,
            }),
        };
        let bytes = encode_driver_messages(&[
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate {
                    pose: None,
                    mask: BoneMask::all(),
                    sync: Some(sync),
                    fallback_hands: [None; 2],
                    fallback_arms: [None, Some(&arm)],
                },
            },
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::FallbackEligibilityUpdate(eligibility),
            },
        ]);
        assert_eq!(bytes.len() % 8, 0);
        let skeleton = driver_payload(&bytes, 0);
        assert_eq!(skeleton.tables(6).unwrap().len(), 1);
        for slot in 1..=4 {
            assert!(
                skeleton
                    .field(slot, 8, 8)
                    .unwrap()
                    .unwrap()
                    .is_multiple_of(8)
            );
        }
        for slot in [11, 12] {
            let hand = driver_payload(&bytes, 1).table(slot).unwrap().unwrap();
            assert!(hand.field(2, 8, 8).unwrap().unwrap().is_multiple_of(8));
        }
        let decoded = decode_driver_messages(&bytes).unwrap();
        assert_eq!(
            decoded[0].message,
            DecodedDriverMessage::SkeletonUpdate {
                bones: vec![],
                sync: Some(sync),
                fallback_hands: vec![],
                fallback_arms: vec![DriverArmAnchorPose {
                    side: 1,
                    anchor: arm
                }],
            }
        );
        assert_eq!(
            decoded[1].message,
            DecodedDriverMessage::FallbackEligibilityUpdate(eligibility)
        );
    }

    #[test]
    fn ext_fallback_v1_u64_eight_byte_alignment_and_roundtrip() {
        let ext = DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1);
        assert!(ext.has_fallback_v1());
        assert_eq!(ext.negotiate(ext), ext);
        assert_eq!(
            ext.negotiate(DriverExtensions::NONE),
            DriverExtensions::NONE
        );

        let reqs = [
            DriverIncoming {
                tx_id: Some(1),
                message: DriverRequest::HandshakeRequest {
                    driver_name: "SteamVR",
                    bone_mask: Some(BoneMask::all()),
                    extensions: ext,
                },
            },
            DriverIncoming {
                tx_id: None,
                message: DriverRequest::FallbackStatusUpdate(FallbackStatusUpdateData {
                    binding_revision: 0x0123_4567_89AB_CDEF,
                    applied_revision: 0xFEDC_BA98_7654_3210,
                    hook_status: FallbackHookStatus::Active,
                    left: HandRuntimeStatus {
                        state: FallbackHandState::Overriding,
                        reason: FallbackHandReason::Diverged,
                        controller_hardware_id: Some("LHR-LEFT-01"),
                        virtual_hand_suppressed: true,
                        divergence_m: Some(0.31),
                        active_mode: FallbackActiveMode::None,
                    },
                    right: HandRuntimeStatus {
                        state: FallbackHandState::Armed,
                        reason: FallbackHandReason::None,
                        controller_hardware_id: Some("LHR-RIGHT-02"),
                        virtual_hand_suppressed: true,
                        divergence_m: None,
                        active_mode: FallbackActiveMode::None,
                    },
                }),
            },
        ];
        let req_bytes = encode_driver_requests(&reqs);
        assert_eq!(req_bytes.len() % 8, 0, "u64 buffer must be 8-byte aligned");
        let decoded_reqs = decode_requests(&req_bytes).unwrap();
        assert_eq!(decoded_reqs.driver, reqs);
        let left = driver_payload(&req_bytes, 1).table(3).unwrap().unwrap();
        assert_eq!(left.vtable.len(), 4 + 2 * 5);
        assert_eq!(left.field(5, 1, 1).unwrap(), None);

        let mut pose = PoseFrame {
            sequence: 42,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; dangofbt_domain::BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::LeftHand.index()] = BoneState::new(
            Point::new(-0.2, 1.0, -0.3),
            Point::new(-0.2, 0.9, -0.3),
            Rotation::IDENTITY,
        );
        let sync = SkeletonSyncMeta {
            pose_sequence: 42,
            calibration_generation: 7,
            solved_at_ns: 987_654_321_123,
            fallback_revision: 11,
        };
        let elig = FallbackEligibilityUpdateData {
            revision: 11,
            effective_from_pose_sequence: 42,
            calibration_generation: 7,
            binding_revision: 5,
            tracking_paused: false,
            fallback_enabled: true,
            pose_deadzone_m: 0.2,
            interpolation: true,
            interpolation_range_m: 0.5,
            left: HandFallbackEligibility {
                source_epoch: 3,
                availability: FallbackAvailability::Ready,
                calibration_ticket: Some(FallbackCalibrationTicket {
                    full_generation: 7,
                    opened_at_ns: 100_000_000,
                    expires_at_ns: 3_100_000_000,
                }),
            },
            right: HandFallbackEligibility {
                source_epoch: 2,
                availability: FallbackAvailability::MissingHandImu,
                calibration_ticket: None,
            },
            left_reduced: None,
            right_reduced: None,
        };
        let out = [
            DriverOutgoing {
                reply_to: Some(1),
                message: DriverMessage::HandshakeResponse {
                    status: HandshakeStatus::Accepted,
                    extensions: ext,
                },
            },
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::FallbackEligibilityUpdate(elig),
            },
            DriverOutgoing {
                reply_to: None,
                message: DriverMessage::SkeletonUpdate {
                    pose: Some(&pose),
                    mask: BoneMask::all(),
                    sync: Some(sync),
                    fallback_hands: [Some(pose.bones[Bone::LeftHand.index()]), None],
                    fallback_arms: [None; 2],
                },
            },
        ];
        let out_bytes = encode_driver_messages(&out);
        assert_eq!(out_bytes.len() % 8, 0, "u64 buffer must be 8-byte aligned");
        assert_eq!(driver_payload(&out_bytes, 1).vtable.len(), 4 + 2 * 11);
        let skeleton = driver_payload(&out_bytes, 2);
        assert_eq!(skeleton.vtable.len(), 4 + 2 * 6);
        assert_eq!(skeleton.field(6, 4, 4).unwrap(), None);
        for slot in 1..=4 {
            assert!(
                skeleton
                    .field(slot, 8, 8)
                    .unwrap()
                    .unwrap()
                    .is_multiple_of(8)
            );
        }
        let decoded_out = decode_driver_messages(&out_bytes).unwrap();
        assert_eq!(decoded_out.len(), 3);
        assert_eq!(
            decoded_out[0].message,
            DecodedDriverMessage::HandshakeResponse {
                status: HandshakeStatus::Accepted,
                extensions: ext,
            }
        );
        assert_eq!(
            decoded_out[1].message,
            DecodedDriverMessage::FallbackEligibilityUpdate(elig)
        );
        match &decoded_out[2].message {
            DecodedDriverMessage::SkeletonUpdate {
                bones,
                sync: decoded_sync,
                fallback_hands,
                fallback_arms,
            } => {
                assert!(fallback_arms.is_empty());
                assert_eq!(*decoded_sync, Some(sync));
                assert!(bones.iter().any(|b| b.bone == Bone::LeftHand));
                assert_eq!(fallback_hands.len(), 1);
                assert_eq!(fallback_hands[0].bone, Bone::LeftHand);
            }
            other => panic!("expected SkeletonUpdate, got {other:?}"),
        }

        let fallback_only = encode_driver_messages(&[DriverOutgoing {
            reply_to: None,
            message: DriverMessage::SkeletonUpdate {
                pose: None,
                mask: BoneMask::all(),
                sync: Some(sync),
                fallback_hands: [Some(pose.bones[Bone::LeftHand.index()]), None],
                fallback_arms: [None; 2],
            },
        }]);
        let decoded = decode_driver_messages(&fallback_only).unwrap();
        assert!(
            matches!(&decoded[0].message, DecodedDriverMessage::SkeletonUpdate { bones, sync: Some(meta), fallback_hands, .. }
            if bones.is_empty() && *meta == sync && fallback_hands[0].bone == Bone::LeftHand)
        );
    }

    #[test]
    fn driver_extensions_cross_negotiate_dangofbt_and_slimevr_rust_namespaces() {
        let all_flags = DRIVER_EXT_FALLBACK_V1
            | DRIVER_EXT_FALLBACK_SHORT_OCCLUSION
            | DRIVER_EXT_POSE_TIME_V2
            | DRIVER_EXT_TRACKER_MODELS_V1
            | DRIVER_EXT_SKELETAL_HANDS_V1
            | DRIVER_EXT_NATIVE_HANDS_V1;
        let dgfb = DriverExtensions::dangofbt(all_flags);
        let slrs_subset =
            DriverExtensions::slimevr_rust(DRIVER_EXT_FALLBACK_V1 | DRIVER_EXT_POSE_TIME_V2);

        assert_eq!(dgfb.namespace, DANGOFBT_EXTENSION_NAMESPACE);
        assert_eq!(slrs_subset.namespace, SLIMEVR_RUST_EXTENSION_NAMESPACE);
        assert!(dgfb.has_fallback_v1());
        assert!(dgfb.has_fallback_short_occlusion());
        assert!(dgfb.has_pose_time_v2());
        assert!(dgfb.has_tracker_models_v1());
        assert!(dgfb.has_skeletal_hands_v1());
        assert!(dgfb.has_native_hands_v1());
        assert!(!DriverExtensions::dangofbt(DRIVER_EXT_NATIVE_HANDS_V1).has_native_hands_v1());
        assert!(slrs_subset.has_fallback_v1());
        assert!(slrs_subset.has_pose_time_v2());
        assert!(!slrs_subset.has_tracker_models_v1());

        // New host (DGFB) negotiating with legacy driver (SLRS) replies with peer's SLRS namespace.
        let host_to_legacy = dgfb.negotiate(slrs_subset);
        assert_eq!(host_to_legacy, slrs_subset);
        assert!(host_to_legacy.has_fallback_v1());
        assert!(host_to_legacy.has_pose_time_v2());
        assert!(!host_to_legacy.has_tracker_models_v1());
        assert!(!host_to_legacy.has_skeletal_hands_v1());
        assert!(!host_to_legacy.has_native_hands_v1());

        // Legacy host (SLRS) negotiating with new driver (DGFB) replies with peer's DGFB namespace.
        let legacy_to_new = slrs_subset.negotiate(dgfb);
        assert_eq!(
            legacy_to_new,
            DriverExtensions::dangofbt(DRIVER_EXT_FALLBACK_V1 | DRIVER_EXT_POSE_TIME_V2)
        );
        assert!(legacy_to_new.has_fallback_v1());
        assert!(legacy_to_new.has_pose_time_v2());

        // Same-namespace DGFB <-> DGFB keeps DGFB.
        assert_eq!(dgfb.negotiate(dgfb), dgfb);

        // Unknown namespace never cross-negotiates with DGFB or SLRS.
        let unknown = DriverExtensions {
            flags: DRIVER_EXT_FALLBACK_V1,
            namespace: 0x554E_4B4E,
        };
        assert_eq!(dgfb.negotiate(unknown), DriverExtensions::NONE);
        assert_eq!(slrs_subset.negotiate(unknown), DriverExtensions::NONE);
        assert!(!unknown.has_fallback_v1());
        assert!(!unknown.has_pose_time_v2());
        assert!(!unknown.has_tracker_models_v1());

        // Zero flags produce NONE.
        assert_eq!(DriverExtensions::dangofbt(0), DriverExtensions::NONE);
    }
}
