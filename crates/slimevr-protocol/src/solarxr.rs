//! FlatBuffers MessageBundle codecs for SolarXR 77cabf5 and 00c38a6 (SlimeVR v21).

use std::borrow::Cow;

use slimevr_domain::{Bone, BoneState, PoseFrame};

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

    fn u16(self, slot: usize) -> Result<Option<u16>, DecodeError> {
        Ok(self.scalar(slot, 2)?.map(u16::from_le_bytes))
    }

    fn u32(self, slot: usize) -> Result<Option<u32>, DecodeError> {
        Ok(self.scalar(slot, 4)?.map(u32::from_le_bytes))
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
    Vec3([f32; 3]),
    Quat([f32; 4]),
    Ref(usize),
}

use Field::{Absent, Byte, Quat, Ref, Short, Vec3, Word};

impl Field {
    fn layout(self) -> (usize, usize) {
        match self {
            Absent => (0, 1),
            Byte(_) => (1, 1),
            Short(_) => (2, 2),
            Word(_) | Ref(_) => (4, 4),
            Vec3(_) => (12, 4),
            Quat(_) => (16, 4),
        }
    }
}

// End-relative positions are stable while prepending. Store the bytes reversed so
// construction only appends and finishing reverses once, without shifting tables.
struct FbBuilder(Vec<u8>);

impl FbBuilder {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn prepend(&mut self, bytes: &[u8]) {
        self.0.extend(bytes.iter().rev());
    }

    fn align(&mut self, align: usize) {
        self.0.resize(self.0.len().next_multiple_of(align), 0);
    }

    fn offset(&mut self, target: usize) {
        self.prepend(&((self.0.len() + 4 - target) as u32).to_le_bytes());
    }

    fn table<const N: usize>(&mut self, fields: [Field; N]) -> usize {
        self.align(4);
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
        size = size.next_multiple_of(4);
        let pos = self.0.len() + size;
        self.0.resize(pos, 0);
        for (offset, field) in offsets.into_iter().zip(fields) {
            let at = pos - usize::from(offset);
            let mut write = |word: &[u8], at| {
                for (out, &byte) in self.0[at - word.len()..at].iter_mut().rev().zip(word) {
                    *out = byte;
                }
            };
            match field {
                Absent => {}
                Byte(value) => write(&[value], at),
                Short(value) => write(&value.to_le_bytes(), at),
                Word(value) => write(&value.to_le_bytes(), at),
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
        for (out, byte) in self.0[pos - 4..pos]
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
        self.0.len()
    }

    fn byte_vector(&mut self, data: &[u8], string: bool) -> usize {
        let prefix = self.0.len();
        let end = prefix + data.len() + usize::from(string);
        self.0.resize(prefix + end.next_multiple_of(4) - end, 0);
        if string {
            self.0.push(0);
        }
        self.prepend(data);
        self.prepend(&(data.len() as u32).to_le_bytes());
        self.0.len()
    }

    fn finish(mut self, data_feed: &[usize], rpc: &[usize]) -> Vec<u8> {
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
        let root = self.table([data_feed, rpc]);
        self.align(4);
        self.offset(root);
        self.0.reverse();
        self.0
    }
}

/// SolarXR changed its RPC header and feed tables between v21 and the rewrite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WireVersion {
    /// Rewrite schema at 77cabf5.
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

/// Reset progress; the rewrite additionally reports failed commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ResetStatus {
    Started = 0,
    Finished = 1,
    Failed = 3,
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
    AssignTracker {
        tracker_id: u16,
        body_part: u8,
        mounting: Option<[f32; 4]>,
        name: Option<&'a str>,
    },
    Settings,
    ChangeSettings,
    SetPauseTracking(bool),
    ClearMountingReset,
    StartWifiProvisioning {
        ssid: Option<&'a str>,
        password: Option<&'a str>,
        port: Option<&'a str>,
    },
    StopWifiProvisioning,
    StatusSystem,
    TrackingChecklist,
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

/// The supported messages from one incoming bundle.
#[derive(Debug, Default, PartialEq)]
pub struct Requests<'a> {
    pub version: Option<WireVersion>,
    pub rpc: Vec<RpcRequest<'a>>,
    pub feeds: Vec<FeedRequest>,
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
                name: message.string(3)?,
            },
            (WireVersion::Legacy, 6) => Request::Settings,
            (WireVersion::Legacy, 8) => Request::ChangeSettings,
            (WireVersion::Legacy, 40) | (WireVersion::Rewrite, 66) => {
                Request::SetPauseTracking(message.u8(0)? != 0)
            }
            (WireVersion::Legacy, 45) | (WireVersion::Rewrite, 67) => Request::ClearMountingReset,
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
                header.table(1)?.ok_or(INVALID)?.table(0)?;
                FeedRequest::PollDataFeed
            }
            2 => {
                let start = header.table(1)?.ok_or(INVALID)?;
                let configs = start.tables(0)?;
                let count = configs.len();
                if count > usize::from(u8::MAX) + 1 {
                    return Err(INVALID);
                }
                for config in configs {
                    config?;
                }
                if count == 0 {
                    FeedRequest::CloseDataFeed
                } else {
                    FeedRequest::StartDataFeed {
                        count: count as u16,
                    }
                }
            }
            _ => continue,
        };
        requests.feeds.push(feed);
    }
    Ok(requests)
}

/// Responses emitted by the host in the RPC section of a bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response<'a> {
    Heartbeat,
    Reset {
        kind: ResetType,
        status: ResetStatus,
        body_parts: &'a [u8],
    },
    StatusSystem,
}

/// An RPC response correlated with the incoming transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RpcResponse<'a> {
    pub reply_to: Option<u32>,
    pub message: Response<'a>,
}

/// Live tracker fields used for building a SolarXR feed. Pose fields are reference-adjusted.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackerData<'a> {
    pub id: u16,
    pub status: u8,
    pub is_imu: bool,
    pub name: Cow<'a, str>,
    pub assigned_bone: Option<Bone>,
    pub tps: u16,
    pub temperature: Option<f32>,
    pub position: Option<[f32; 3]>,
    pub adjusted_rotation: Option<[f32; 4]>,
}

/// Encodes RPC replies and zero or more indexed updates of the same live snapshot.
pub fn encode_responses<'a>(
    version: WireVersion,
    rpc: &[RpcResponse<'_>],
    feed_indices: &[u8],
    trackers: impl IntoIterator<Item = TrackerData<'a>>,
    pose: Option<&PoseFrame>,
) -> Vec<u8> {
    let mut b = FbBuilder::new();
    let rpc: Vec<_> = rpc
        .iter()
        .filter_map(|response| {
            let (kind, table) = match response.message {
                Response::Heartbeat => (2, b.table([])),
                Response::Reset {
                    kind,
                    status,
                    body_parts,
                } => {
                    if version == WireVersion::Legacy && status == ResetStatus::Failed {
                        return None;
                    }
                    let parts = if body_parts.is_empty() {
                        Absent
                    } else {
                        Ref(b.byte_vector(body_parts, false))
                    };
                    (4, b.table([Byte(kind as u8), Byte(status as u8), parts]))
                }
                Response::StatusSystem => {
                    if version != WireVersion::Legacy {
                        return None;
                    }
                    let statuses = b.vector(&[]);
                    (42, b.table([Ref(statuses)]))
                }
            };
            Some(version.header(&mut b, response.reply_to, kind, table, true))
        })
        .collect();
    let mut feeds = Vec::with_capacity(feed_indices.len());
    if !feed_indices.is_empty() {
        let devices: Vec<_> = trackers
            .into_iter()
            .filter_map(|tracker| encode_tracker(&mut b, version, &tracker))
            .collect();
        let devices = Ref(b.vector(&devices));
        let mut bones = [0; slimevr_domain::BONE_COUNT];
        let mut count = 0;
        if let Some(pose) = pose {
            for bone in Bone::ALL {
                if let Some(part) = version.body_part(bone) {
                    bones[count] = encode_bone(&mut b, version, part, &pose.bones[bone.index()]);
                    count += 1;
                }
            }
        }
        let bones = Ref(b.vector(&bones[..count]));
        for &index in feed_indices {
            let update = match version {
                WireVersion::Rewrite => b.table([devices, bones, Byte(index)]),
                WireVersion::Legacy => b.table([devices, Absent, bones, Absent, Byte(index)]),
            };
            feeds.push(b.table([Byte(3), Ref(update)]));
        }
    }
    b.finish(&feeds, &rpc)
}

fn encode_tracker(
    b: &mut FbBuilder,
    version: WireVersion,
    tracker: &TrackerData<'_>,
) -> Option<usize> {
    let part = Byte(
        tracker
            .assigned_bone
            .and_then(|bone| version.body_part(bone))
            .unwrap_or_default(),
    );
    let is_imu = Byte(u8::from(tracker.is_imu));
    let position = tracker.position.map_or(Absent, Vec3);
    let rotation = tracker.adjusted_rotation.map_or(Absent, Quat);
    let temperature = tracker
        .temperature
        .map_or(Absent, |value| Word(value.to_bits()));
    let status = Byte(tracker.status);
    let tps = Short(tracker.tps);
    let device_id;
    let data = match version {
        WireVersion::Rewrite => {
            device_id = Short(tracker.id);
            let name = Ref(b.byte_vector(tracker.name.as_bytes(), true));
            let info = Ref(b.table([is_imu, Absent, part, Absent, Absent, Absent, name]));
            b.table([
                device_id,
                Short(tracker.id),
                info,
                status,
                Absent,
                position,
                Absent,
                temperature,
                Absent,
                rotation,
                Absent,
                tps,
            ])
        }
        WireVersion::Legacy => {
            let id = u8::try_from(tracker.id).ok()?;
            device_id = Byte(id);
            let name = Ref(b.byte_vector(tracker.name.as_bytes(), true));
            let id = Ref(b.table([device_id, Byte(id)]));
            let info = Ref(b.table([Absent, part, Absent, Absent, Byte(1), Absent, is_imu, name]));
            b.table([
                id,
                info,
                status,
                Absent,
                position,
                Absent,
                Absent,
                temperature,
                Absent,
                rotation,
                Absent,
                tps,
            ])
        }
    };
    let trackers = Ref(b.vector(&[data]));
    Some(b.table([device_id, Absent, Absent, Absent, trackers]))
}

fn encode_bone(b: &mut FbBuilder, version: WireVersion, part: u8, state: &BoneState) -> usize {
    let rotation = Quat(state.output_orientation.xyzw());
    let length = Word(state.length.0.to_bits());
    let head = Vec3(state.head.0);
    match version {
        WireVersion::Rewrite => b.table([
            Byte(part),
            length,
            rotation,
            Quat(state.geometric_orientation.xyzw()),
            head,
            Vec3(state.tail.0),
            Vec3(state.linear_velocity.0),
            Vec3(state.angular_velocity.0),
        ]),
        WireVersion::Legacy => b.table([Byte(part), rotation, length, head]),
    }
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
    let (id, info_slot, status_slot, position_slot, imu_slot, part_slot, name_slot) = match version
    {
        WireVersion::Rewrite => (tracker.u16(1)?.unwrap_or_default(), 2, 3, 5, 0, 2, 6),
        WireVersion::Legacy => {
            let id = tracker
                .table(0)?
                .map_or(Ok(0), |id| id.u8(1).map(u16::from))?;
            (id, 1, 2, 4, 6, 1, 7)
        }
    };
    let (is_imu, assigned_bone, name) = match tracker.table(info_slot)? {
        Some(info) => (
            info.u8(imu_slot)? != 0,
            version.bone(info.u8(part_slot)?),
            info.string(name_slot)?.unwrap_or_default(),
        ),
        None => (false, None, ""),
    };
    Ok(TrackerData {
        id,
        is_imu,
        assigned_bone,
        name: Cow::Borrowed(name),
        status: tracker.u8(status_slot)?,
        tps: tracker.u16(11)?.unwrap_or_default(),
        temperature: tracker.floats::<1>(7)?.map(|[temperature]| temperature),
        position: tracker.floats(position_slot)?,
        adjusted_rotation: tracker.floats(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimevr_domain::{MonoTime, Point, PoseTime, ProfileEpoch, Revision, Rotation};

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
    fn feed_structs_have_aligned_vtable_fields_and_real_coordinates() {
        let mut pose = PoseFrame {
            sequence: 1,
            profile_epoch: ProfileEpoch::default(),
            topology_revision: Revision::default(),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState::DEFAULT; slimevr_domain::BONE_COUNT],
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
            assigned_bone: Some(Bone::Head),
            tps: 120,
            temperature: Some(30.0),
            position: Some([0.5, 2.0, -1.0]),
            adjusted_rotation: Some([0.0, 0.0, 0.0, 1.0]),
        };
        for version in [WireVersion::Rewrite, WireVersion::Legacy] {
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
}
