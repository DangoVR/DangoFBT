//! OSC packets, VRChat tracking output, and OSCQuery discovery without transport I/O.

use crate::DecodeError;

const BUNDLE_PREFIX: &[u8; 8] = b"#bundle\0";

/// An owned OSC argument. The last four variants have no wire payload.
#[derive(Debug, Clone, PartialEq)]
pub enum OscArg {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(String),
    Blob(Vec<u8>),
    Impulse,
    Null,
    True,
    False,
}

impl OscArg {
    const fn tag(&self) -> u8 {
        match self {
            Self::Int(_) => b'i',
            Self::Long(_) => b'h',
            Self::Float(_) => b'f',
            Self::Double(_) => b'd',
            Self::String(_) => b's',
            Self::Blob(_) => b'b',
            Self::Impulse => b'I',
            Self::Null => b'N',
            Self::True => b'T',
            Self::False => b'F',
        }
    }
}

/// One OSC address and its ordered arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct OscMessage {
    pub address: String,
    pub args: Vec<OscArg>,
}

/// A time-tagged sequence of OSC messages and nested bundles.
#[derive(Debug, Clone, PartialEq)]
pub struct OscBundle {
    pub timetag: u64,
    pub contents: Vec<OscPacket>,
}

/// A complete OSC packet, classified by its wire prefix.
#[derive(Debug, Clone, PartialEq)]
pub enum OscPacket {
    Message(OscMessage),
    Bundle(OscBundle),
}

/// Borrowed OSC argument for zero-allocation encoding into a reused output buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OscArgRef<'a> {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(&'a str),
    Blob(&'a [u8]),
    Impulse,
    Null,
    True,
    False,
}

impl OscArgRef<'_> {
    const fn tag(self) -> u8 {
        match self {
            Self::Int(_) => b'i',
            Self::Long(_) => b'h',
            Self::Float(_) => b'f',
            Self::Double(_) => b'd',
            Self::String(_) => b's',
            Self::Blob(_) => b'b',
            Self::Impulse => b'I',
            Self::Null => b'N',
            Self::True => b'T',
            Self::False => b'F',
        }
    }
}

/// Appends one OSC message from borrowed fields directly into `out` without allocating an
/// intermediate [`OscMessage`] tree.
///
/// # Errors
/// Returns an error and leaves `out` unchanged if a blob exceeds the signed 32-bit wire size.
pub fn encode_message_ref(
    address: &str,
    args: &[OscArgRef<'_>],
    out: &mut Vec<u8>,
) -> Result<(), DecodeError> {
    let start = out.len();
    let result = encode_message_ref_inner(address, args, out);
    if result.is_err() {
        out.truncate(start);
    }
    result
}

fn encode_message_ref_inner(
    address: &str,
    args: &[OscArgRef<'_>],
    out: &mut Vec<u8>,
) -> Result<(), DecodeError> {
    write_string(address, out);
    out.push(b',');
    out.extend(args.iter().copied().map(OscArgRef::tag));
    out.push(0);
    write_padding(args.len() + 2, out);
    for &arg in args {
        match arg {
            OscArgRef::Int(value) => out.extend_from_slice(&value.to_be_bytes()),
            OscArgRef::Long(value) => out.extend_from_slice(&value.to_be_bytes()),
            OscArgRef::Float(value) => out.extend_from_slice(&value.to_be_bytes()),
            OscArgRef::Double(value) => out.extend_from_slice(&value.to_be_bytes()),
            OscArgRef::String(value) => write_string(value, out),
            OscArgRef::Blob(value) => {
                let length =
                    i32::try_from(value.len()).map_err(|_| DecodeError("OSC blob too large"))?;
                out.extend_from_slice(&length.to_be_bytes());
                out.extend_from_slice(value);
                write_padding(value.len(), out);
            }
            OscArgRef::Impulse | OscArgRef::Null | OscArgRef::True | OscArgRef::False => {}
        }
    }
    Ok(())
}

/// Streaming writer for OSC bundle elements directly into a reused output buffer.
#[derive(Debug)]
pub struct OscBundleWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl OscBundleWriter<'_> {
    /// Writes one length-prefixed OSC message element into the bundle.
    ///
    /// # Errors
    /// Returns an error if the encoded element exceeds the signed 32-bit wire size.
    pub fn write_message(
        &mut self,
        address: &str,
        args: &[OscArgRef<'_>],
    ) -> Result<(), DecodeError> {
        let length_offset = self.out.len();
        self.out.extend_from_slice(&[0; 4]);
        let start = self.out.len();
        encode_message_ref_inner(address, args, self.out)?;
        let length = i32::try_from(self.out.len() - start)
            .map_err(|_| DecodeError("OSC bundle element too large"))?;
        self.out[length_offset..start].copy_from_slice(&length.to_be_bytes());
        Ok(())
    }
}

/// Encodes an OSC bundle directly into `out` without allocating an intermediate [`OscBundle`].
///
/// # Errors
/// Returns an error and leaves `out` unchanged if any element fails to encode.
pub fn encode_bundle_with<F>(
    timetag: u64,
    out: &mut Vec<u8>,
    write_elements: F,
) -> Result<(), DecodeError>
where
    F: FnOnce(&mut OscBundleWriter<'_>) -> Result<(), DecodeError>,
{
    let start = out.len();
    out.extend_from_slice(BUNDLE_PREFIX);
    out.extend_from_slice(&timetag.to_be_bytes());
    let mut writer = OscBundleWriter { out };
    let result = write_elements(&mut writer);
    if result.is_err() {
        out.truncate(start);
    }
    result
}

/// Appends one packet without aligning or clearing the caller's existing bytes.
///
/// # Errors
/// Returns an error and leaves `out` unchanged if a blob or bundle element exceeds
/// the signed 32-bit wire size.
pub fn encode(packet: &OscPacket, out: &mut Vec<u8>) -> Result<(), DecodeError> {
    let start = out.len();
    let result = encode_packet(packet, out);
    if result.is_err() {
        out.truncate(start);
    }
    result
}

fn encode_packet(packet: &OscPacket, out: &mut Vec<u8>) -> Result<(), DecodeError> {
    match packet {
        OscPacket::Message(message) => {
            write_string(&message.address, out);
            out.push(b',');
            out.extend(message.args.iter().map(OscArg::tag));
            out.push(0);
            write_padding(message.args.len() + 2, out);
            for arg in &message.args {
                match arg {
                    OscArg::Int(value) => out.extend_from_slice(&value.to_be_bytes()),
                    OscArg::Long(value) => out.extend_from_slice(&value.to_be_bytes()),
                    OscArg::Float(value) => out.extend_from_slice(&value.to_be_bytes()),
                    OscArg::Double(value) => out.extend_from_slice(&value.to_be_bytes()),
                    OscArg::String(value) => write_string(value, out),
                    OscArg::Blob(value) => {
                        let length = i32::try_from(value.len())
                            .map_err(|_| DecodeError("OSC blob too large"))?;
                        out.extend_from_slice(&length.to_be_bytes());
                        out.extend_from_slice(value);
                        write_padding(value.len(), out);
                    }
                    OscArg::Impulse | OscArg::Null | OscArg::True | OscArg::False => {}
                }
            }
        }
        OscPacket::Bundle(bundle) => {
            out.extend_from_slice(BUNDLE_PREFIX);
            out.extend_from_slice(&bundle.timetag.to_be_bytes());
            for element in &bundle.contents {
                let length_offset = out.len();
                out.extend_from_slice(&[0; 4]);
                let start = out.len();
                encode_packet(element, out)?;
                let length = i32::try_from(out.len() - start)
                    .map_err(|_| DecodeError("OSC bundle element too large"))?;
                out[length_offset..start].copy_from_slice(&length.to_be_bytes());
            }
        }
    }
    Ok(())
}

const fn padding(length: usize) -> usize {
    (4 - length % 4) % 4
}

fn write_padding(length: usize, out: &mut Vec<u8>) {
    out.resize(out.len() + padding(length), 0);
}

fn write_string(value: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(value.as_bytes());
    out.push(0);
    write_padding(value.len() + 1, out);
}

/// Decodes one message or bundle. A bundle keeps its valid prefix when a trailing element fails.
///
/// # Errors
/// Returns an error for a malformed message or a bundle whose timetag is truncated.
pub fn decode(data: &[u8]) -> Result<OscPacket, DecodeError> {
    if let Some(mut data) = data.strip_prefix(BUNDLE_PREFIX) {
        let timetag = u64::from_be_bytes(read_array(&mut data)?);
        let mut contents = Vec::new();
        while let Ok(bytes) = read_array(&mut data) {
            let size = i32::from_be_bytes(bytes);
            if size <= 0 {
                break;
            }
            let Ok(element) = take(&mut data, size as usize).and_then(decode) else {
                break;
            };
            contents.push(element);
        }
        Ok(OscPacket::Bundle(OscBundle { timetag, contents }))
    } else {
        decode_message(data).map(OscPacket::Message)
    }
}

fn decode_message(mut data: &[u8]) -> Result<OscMessage, DecodeError> {
    let address = String::from_utf8_lossy(read_string(&mut data)?).into_owned();
    let tags = read_string(&mut data)?
        .strip_prefix(b",")
        .unwrap_or_default();
    let mut args = Vec::with_capacity(tags.len());
    for &tag in tags {
        args.push(match tag {
            b'i' => OscArg::Int(i32::from_be_bytes(read_array(&mut data)?)),
            b'h' => OscArg::Long(i64::from_be_bytes(read_array(&mut data)?)),
            b'f' => OscArg::Float(f32::from_be_bytes(read_array(&mut data)?)),
            b'd' => OscArg::Double(f64::from_be_bytes(read_array(&mut data)?)),
            b's' => OscArg::String(String::from_utf8_lossy(read_string(&mut data)?).into_owned()),
            b'b' => {
                let length = usize::try_from(i32::from_be_bytes(read_array(&mut data)?))
                    .map_err(|_| DecodeError("negative OSC blob size"))?;
                let payload = take(&mut data, length)?;
                take(&mut data, padding(length))?;
                OscArg::Blob(payload.to_vec())
            }
            b'I' => OscArg::Impulse,
            b'N' => OscArg::Null,
            b'T' => OscArg::True,
            b'F' => OscArg::False,
            _ => continue, // Unknown tags consume no payload in SlimeVR's OSC codec.
        });
    }
    Ok(OscMessage { address, args })
}

fn read_string<'a>(data: &mut &'a [u8]) -> Result<&'a [u8], DecodeError> {
    let length = data
        .iter()
        .position(|&byte| byte == 0)
        .ok_or(DecodeError("unterminated OSC string"))?;
    let size = length + 1;
    let padded = take(data, size + padding(size))?;
    Ok(&padded[..length])
}

fn take<'a>(data: &mut &'a [u8], size: usize) -> Result<&'a [u8], DecodeError> {
    let (value, tail) = data
        .split_at_checked(size)
        .ok_or(DecodeError("truncated OSC packet"))?;
    *data = tail;
    Ok(value)
}

fn read_array<const N: usize>(data: &mut &[u8]) -> Result<[u8; N], DecodeError> {
    let (value, tail) = data
        .split_first_chunk::<N>()
        .ok_or(DecodeError("truncated OSC packet"))?;
    *data = tail;
    Ok(*value)
}

#[cfg(feature = "osc")]
pub mod vrchat {
    //! VRChat full-body tracking and head yaw alignment messages.

    use dangofbt_domain::{Bone, BoneRegion, BoneState, Point, Rotation, Vector, WorldSpace};

    use super::{OscArg, OscBundle, OscMessage, OscPacket};

    /// Default OSC port on which DangoFBT receives from VRChat.
    pub const DEFAULT_INPUT_PORT: u16 = 9001;
    /// Default OSC port on which VRChat receives from DangoFBT.
    pub const DEFAULT_OUTPUT_PORT: u16 = 9000;
    /// Address for the position of the tracked head.
    pub const HEAD_POSITION_PATH: &str = "/tracking/trackers/head/position";
    /// Address for the explicit head yaw alignment command.
    pub const HEAD_ROTATION_PATH: &str = "/tracking/trackers/head/rotation";

    const TRACKERS: [(Bone, &str, &str); 8] = [
        (
            Bone::Hip,
            "/tracking/trackers/1/position",
            "/tracking/trackers/1/rotation",
        ),
        (
            Bone::LeftFoot,
            "/tracking/trackers/2/position",
            "/tracking/trackers/2/rotation",
        ),
        (
            Bone::RightFoot,
            "/tracking/trackers/3/position",
            "/tracking/trackers/3/rotation",
        ),
        (
            Bone::LeftUpperLeg,
            "/tracking/trackers/4/position",
            "/tracking/trackers/4/rotation",
        ),
        (
            Bone::RightUpperLeg,
            "/tracking/trackers/5/position",
            "/tracking/trackers/5/rotation",
        ),
        (
            Bone::UpperChest,
            "/tracking/trackers/6/position",
            "/tracking/trackers/6/rotation",
        ),
        (
            Bone::LeftUpperArm,
            "/tracking/trackers/7/position",
            "/tracking/trackers/7/rotation",
        ),
        (
            Bone::RightUpperArm,
            "/tracking/trackers/8/position",
            "/tracking/trackers/8/rotation",
        ),
    ];

    /// Number of VRChat tracker slots, excluding head and toes.
    pub const TRACKER_COUNT: usize = TRACKERS.len();

    /// Bones in OSC tracker number order, starting at tracker 1.
    pub fn tracker_bones() -> impl Iterator<Item = Bone> {
        TRACKERS.iter().map(|&(id, ..)| id)
    }

    /// Reports whether a bone can be routed to VRChat's tracker or toe output.
    pub fn supports_bone(bone: Bone) -> bool {
        bone.region() == BoneRegion::Toes || tracker_bones().any(|id| id == bone)
    }

    /// Builds an immediate bundle from a solved pose and the active numbered tracker routes.
    /// `position_for` receives the zero-based slot once per routed, present tracker.
    /// Head position comes from the neck's tail. The head and toe plugin are independent of the
    /// numbered routes; no bundle is emitted when there are no messages.
    pub fn tracking_bundle<'a>(
        mut bone: impl FnMut(Bone) -> Option<&'a BoneState>,
        mut routed: impl FnMut(Bone) -> bool,
        mut position_for: impl FnMut(usize, &BoneState) -> Point<WorldSpace>,
    ) -> Option<OscBundle> {
        let mut contents = Vec::new();
        for (slot, &(id, position, rotation)) in TRACKERS.iter().enumerate() {
            if routed(id)
                && let Some(state) = bone(id)
            {
                let point = position_for(slot, state);
                contents.push(OscPacket::Message(position_message(position, point)));
                let degrees = state
                    .rotation
                    .into_space::<WorldSpace, WorldSpace>()
                    .to_unity()
                    .to_euler_yxz()
                    .map(f32::to_degrees);
                contents.push(OscPacket::Message(float_message(rotation, degrees)));
            }
        }
        if let Some(neck) = bone(Bone::Neck) {
            contents.push(OscPacket::Message(position_message(
                HEAD_POSITION_PATH,
                neck.tail,
            )));
        }
        append_toes(&mut bone, &mut contents);
        (!contents.is_empty()).then_some(OscBundle {
            timetag: 1,
            contents,
        })
    }

    /// Sends only the negated YXZ yaw (degrees) to VRChat's head rotation address.
    /// When the head is horizontal (supine, prone, or side-lying), uses the longitudinal
    /// `+Y` head axis projected on XZ to avoid YXZ gimbal-lock jumps near ±90° pitch.
    pub fn head_yaw_align<From>(head: Rotation<From, WorldSpace>) -> OscMessage {
        let head: Rotation<WorldSpace, WorldSpace> = head.into_space();
        let head_up = head.rotate_vector(Vector::Y).0;
        let yaw = if head_up[1].abs() < 0.45 && head_up[0].hypot(head_up[2]) >= 0.25 {
            head_up[0].atan2(head_up[2])
        } else {
            head.to_euler_yxz()[1]
        };
        float_message(HEAD_ROTATION_PATH, [0.0, -yaw.to_degrees(), 0.0])
    }

    fn float_message(address: &str, xyz: [f32; 3]) -> OscMessage {
        OscMessage {
            address: address.into(),
            args: xyz.map(OscArg::Float).into(),
        }
    }

    fn position_message(address: &str, position: Point<WorldSpace>) -> OscMessage {
        float_message(address, position.to_unity().0)
    }

    fn append_toes<'a>(
        bone: &mut impl FnMut(Bone) -> Option<&'a BoneState>,
        contents: &mut Vec<OscPacket>,
    ) {
        use Bone::*;
        for (side, foot, toes) in [
            (
                "Left",
                LeftFoot,
                [
                    LeftBigToe,
                    LeftIndexToe,
                    LeftMiddleToe,
                    LeftRingToe,
                    LeftLittleToe,
                ],
            ),
            (
                "Right",
                RightFoot,
                [
                    RightBigToe,
                    RightIndexToe,
                    RightMiddleToe,
                    RightRingToe,
                    RightLittleToe,
                ],
            ),
        ] {
            let Some(foot) = bone(foot) else { continue };
            let foot_inverse = foot.rotation.inverse();
            for (index, id) in toes.into_iter().enumerate() {
                let Some(toe) = bone(id) else { continue };
                let toe_number = index + 1;
                let relative = foot_inverse * toe.rotation;
                let [[_, _, zx], [_, yy, zy], [_, yz, zz]] = relative.to_mat3();
                // ktmath XYZ decomposition; at gimbal lock the Z angle is zero.
                let cos_y = (zy * zy + zz * zz).sqrt();
                let (pitch, yaw) = if cos_y < 1e-7 {
                    (yz.atan2(yy), std::f32::consts::FRAC_PI_2.copysign(zx))
                } else {
                    ((-zy).atan2(zz), zx.atan2(cos_y))
                };
                let pitch = pitch.to_degrees();
                let yaw = yaw.to_degrees();
                let splays_right = (side == "Right") != (index == 0);
                let splayed = if splays_right { yaw > 7.0 } else { yaw < -7.0 };
                let messages = [
                    (
                        format!("/avatar/parameters/TipToes{side}"),
                        flag(pitch < -14.0),
                    ),
                    (
                        format!("/avatar/parameters/ToeBent{side}{toe_number}Bool"),
                        flag(pitch > 15.0),
                    ),
                    (
                        format!("/avatar/parameters/ToeSplay{side}{toe_number}"),
                        flag(splayed),
                    ),
                    (
                        format!("/avatar/parameters/Toe{side}{toe_number}Float"),
                        OscArg::Float((pitch / 90.0).clamp(-1.0, 1.0)),
                    ),
                    (
                        format!("/avatar/parameters/ToeSplay{side}{toe_number}Float"),
                        OscArg::Float((yaw / 90.0).clamp(-1.0, 1.0)),
                    ),
                ];
                contents.extend(messages.into_iter().map(|(address, arg)| {
                    OscPacket::Message(OscMessage {
                        address,
                        args: vec![arg],
                    })
                }));
            }
        }
    }

    const fn flag(value: bool) -> OscArg {
        if value { OscArg::True } else { OscArg::False }
    }
}

#[cfg(feature = "osc")]
pub mod oscquery {
    //! The JSON body of an OSCQuery host-info response.

    use std::fmt::Write;

    /// Request target for host discovery, independent of the OSC address tree.
    pub const HOST_INFO_PATH: &str = "/?HOST_INFO";

    /// OSC transports announced by host info.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub enum Transport {
        Tcp,
        #[default]
        Udp,
    }

    /// OSCQuery's named capability flags.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Extension {
        Access,
        Value,
        Type,
        Range,
        Description,
        Tags,
        ExtendedType,
        Unit,
        Critical,
        Clipmode,
        Overloads,
        Html,
        Listen,
    }

    impl Extension {
        const fn name(self) -> &'static str {
            match self {
                Self::Access => "ACCESS",
                Self::Value => "VALUE",
                Self::Type => "TYPE",
                Self::Range => "RANGE",
                Self::Description => "DESCRIPTION",
                Self::Tags => "TAGS",
                Self::ExtendedType => "EXTENDED_TYPE",
                Self::Unit => "UNIT",
                Self::Critical => "CRITICAL",
                Self::Clipmode => "CLIPMODE",
                Self::Overloads => "OVERLOADS",
                Self::Html => "HTML",
                Self::Listen => "LISTEN",
            }
        }
    }

    /// Metadata reported for `/?HOST_INFO`; absent WebSocket fields are omitted from JSON.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct HostInfo<'a> {
        pub name: &'a str,
        pub osc_ip: &'a str,
        pub osc_port: u16,
        pub osc_transport: Transport,
        pub websocket_ip: Option<&'a str>,
        pub websocket_port: Option<u16>,
        /// Capability flags keyed by extension, in serialization order.
        pub extensions: &'a [(Extension, bool)],
    }

    impl<'a> HostInfo<'a> {
        /// Builds the default UDP announcement including the ACCESS and TYPE capability flags.
        pub const fn new(name: &'a str, osc_ip: &'a str, osc_port: u16) -> Self {
            Self {
                name,
                osc_ip,
                osc_port,
                osc_transport: Transport::Udp,
                websocket_ip: None,
                websocket_port: None,
                extensions: &[(Extension::Access, true), (Extension::Type, true)],
            }
        }

        /// Renders compact JSON using OSCQuery's wire names and defaults.
        pub fn to_json(&self) -> String {
            let mut json = String::with_capacity(124 + self.name.len() + self.osc_ip.len());
            json.push_str("{\"NAME\":");
            write_json_string(self.name, &mut json);
            json.push_str(",\"OSC_IP\":");
            write_json_string(self.osc_ip, &mut json);
            let transport = match self.osc_transport {
                Transport::Tcp => "TCP",
                Transport::Udp => "UDP",
            };
            let _ = write!(
                json,
                ",\"OSC_PORT\":{},\"OSC_TRANSPORT\":\"{transport}\"",
                self.osc_port
            );
            if let Some(ip) = self.websocket_ip {
                json.push_str(",\"WS_IP\":");
                write_json_string(ip, &mut json);
            }
            if let Some(port) = self.websocket_port {
                let _ = write!(json, ",\"WS_PORT\":{port}");
            }
            json.push_str(",\"EXTENSIONS\":{");
            for (index, &(extension, supported)) in self.extensions.iter().enumerate() {
                if index != 0 {
                    json.push(',');
                }
                let _ = write!(json, "\"{}\":{supported}", extension.name());
            }
            json.push_str("}}");
            json
        }
    }

    fn write_json_string(value: &str, json: &mut String) {
        json.push('"');
        for ch in value.chars() {
            match ch {
                '"' => json.push_str("\\\""),
                '\\' => json.push_str("\\\\"),
                '\x08' => json.push_str("\\b"),
                '\x0c' => json.push_str("\\f"),
                '\n' => json.push_str("\\n"),
                '\r' => json.push_str("\\r"),
                '\t' => json.push_str("\\t"),
                '\0'..='\x1f' => {
                    let _ = write!(json, "\\u{:04x}", u32::from(ch));
                }
                _ => json.push(ch),
            }
        }
        json.push('"');
    }
}

#[cfg(feature = "osc")]
pub mod mdns {
    //! DNS-SD queries and mDNS service announcements for OSCQuery discovery.

    use std::net::Ipv4Addr;

    use crate::DecodeError;

    /// IPv4 mDNS multicast group.
    pub const MULTICAST_ADDRESS: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
    /// Standard mDNS port.
    pub const PORT: u16 = 5353;
    /// Default TTL in seconds for service PTR, TXT and SRV records.
    pub const SERVICE_TTL: u32 = 75 * 60;
    /// Default TTL in seconds for the host's IPv4 A record.
    pub const HOST_TTL: u32 = 2 * 60;
    /// Fully qualified DNS-SD name for OSCQuery HTTP discovery.
    pub const OSC_QUERY_SERVICE: &str = "_oscjson._tcp.local";
    /// Fully qualified DNS-SD name for UDP OSC discovery.
    pub const OSC_UDP_SERVICE: &str = "_osc._udp.local";

    const RESPONSE: u16 = 0x8000;
    const AUTHORITATIVE_RESPONSE: u16 = RESPONSE | 0x0400;
    const CLASS_IN: u16 = 1;
    const HEADER_SIZE: usize = 12;

    /// Supported DNS question and record types.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u16)]
    pub enum RecordType {
        A = 1,
        Ptr = 12,
        Txt = 16,
        Srv = 33,
        Any = 255,
    }

    impl RecordType {
        const fn from_code(code: u16) -> Option<Self> {
            match code {
                1 => Some(Self::A),
                12 => Some(Self::Ptr),
                16 => Some(Self::Txt),
                33 => Some(Self::Srv),
                255 => Some(Self::Any),
                _ => None,
            }
        }
    }

    /// Parameters of a published DNS-SD service. Names are fully qualified, with or without a trailing dot.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Service {
        pub service_type: String,
        pub instance: String,
        pub host: String,
        pub address: Ipv4Addr,
        pub port: u16,
        /// TXT entries in the requested wire order.
        pub txt: Vec<(String, String)>,
    }

    impl Service {
        /// Emits a service PTR answer with TXT, SRV, and A in the additional section.
        ///
        /// # Errors
        /// Returns an error for an oversized DNS label, TXT entry, or resource record.
        pub fn announcement(&self) -> Result<Vec<u8>, DecodeError> {
            self.response(SERVICE_TTL)
        }

        /// Emits a goodbye with zero TTL for all four records.
        ///
        /// # Errors
        /// Returns an error for an oversized DNS label, TXT entry, or resource record.
        pub fn goodbye(&self) -> Result<Vec<u8>, DecodeError> {
            self.response(0)
        }

        /// Emits a service response with a custom service TTL in seconds; the host retains its own TTL.
        ///
        /// # Errors
        /// Returns an error for an oversized DNS label, TXT entry, or resource record.
        pub fn response(&self, ttl: u32) -> Result<Vec<u8>, DecodeError> {
            let mut out = header(AUTHORITATIVE_RESPONSE, 0, 1, 3);
            write_record(&self.service_type, RecordType::Ptr, ttl, &mut out, |out| {
                write_name(&self.instance, out)
            })?;
            write_record(&self.instance, RecordType::Txt, ttl, &mut out, |out| {
                for (key, value) in &self.txt {
                    let length = u8::try_from(key.len() + 1 + value.len())
                        .map_err(|_| DecodeError("mDNS TXT entry too large"))?;
                    out.push(length);
                    out.extend_from_slice(key.as_bytes());
                    out.push(b'=');
                    out.extend_from_slice(value.as_bytes());
                }
                Ok(())
            })?;
            write_record(&self.instance, RecordType::Srv, ttl, &mut out, |out| {
                out.extend_from_slice(&[0; 4]); // priority and weight
                out.extend_from_slice(&self.port.to_be_bytes());
                write_name(&self.host, out)
            })?;
            self.write_address(if ttl == 0 { 0 } else { HOST_TTL }, &mut out)?;
            Ok(out)
        }

        /// Emits the host A record as the sole answer.
        ///
        /// # Errors
        /// Returns an error for an oversized DNS label.
        pub fn host_response(&self) -> Result<Vec<u8>, DecodeError> {
            let mut out = header(AUTHORITATIVE_RESPONSE, 0, 1, 0);
            self.write_address(HOST_TTL, &mut out)?;
            Ok(out)
        }

        fn write_address(&self, ttl: u32, out: &mut Vec<u8>) -> Result<(), DecodeError> {
            write_record(&self.host, RecordType::A, ttl, out, |out| {
                out.extend_from_slice(&self.address.octets());
                Ok(())
            })
        }
    }

    /// A question; `record_type` is absent for types DangoFBT does not answer.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Question {
        pub name: String,
        pub record_type: Option<RecordType>,
    }

    /// The supported resource record payloads. Unhandled types are not returned by the decoder.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum RecordData {
        Ptr { target: String },
        Srv { port: u16, host: String },
        Txt { entries: Vec<(String, String)> },
        A { address: Ipv4Addr },
    }

    /// One record from any response section. TTL zero indicates a goodbye.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Record {
        pub name: String,
        pub ttl: u32,
        pub data: RecordData,
    }

    /// Emits one IN question with no other records.
    ///
    /// # Errors
    /// Returns an error for an oversized DNS label.
    pub fn encode_query(name: &str, record_type: RecordType) -> Result<Vec<u8>, DecodeError> {
        let mut out = header(0, 1, 0, 0);
        write_name(name, &mut out)?;
        out.extend_from_slice(&(record_type as u16).to_be_bytes());
        out.extend_from_slice(&CLASS_IN.to_be_bytes());
        Ok(out)
    }

    fn header(flags: u16, questions: u16, answers: u16, additional: u16) -> Vec<u8> {
        [0, flags, questions, answers, 0, additional]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect()
    }

    fn write_name(name: &str, out: &mut Vec<u8>) -> Result<(), DecodeError> {
        for label in name.split('.').filter(|label| !label.is_empty()) {
            if label.len() > 63 {
                return Err(DecodeError("mDNS label too large"));
            }
            out.push(label.len() as u8);
            out.extend_from_slice(label.as_bytes());
        }
        out.push(0);
        Ok(())
    }

    fn write_record(
        name: &str,
        record_type: RecordType,
        ttl: u32,
        out: &mut Vec<u8>,
        payload: impl FnOnce(&mut Vec<u8>) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        write_name(name, out)?;
        out.extend_from_slice(&(record_type as u16).to_be_bytes());
        out.extend_from_slice(&CLASS_IN.to_be_bytes());
        out.extend_from_slice(&ttl.to_be_bytes());
        let size_offset = out.len();
        out.extend_from_slice(&[0; 2]);
        let start = out.len();
        payload(out)?;
        let size =
            u16::try_from(out.len() - start).map_err(|_| DecodeError("mDNS record too large"))?;
        out[size_offset..start].copy_from_slice(&size.to_be_bytes());
        Ok(())
    }

    /// Reads questions from a query. Responses and datagrams shorter than a header give no questions.
    ///
    /// # Errors
    /// Returns an error when a parsed question or its name is malformed.
    pub fn decode_questions(packet: &[u8]) -> Result<Vec<Question>, DecodeError> {
        if packet.len() < HEADER_SIZE || u16_at(packet, 2) & RESPONSE != 0 {
            return Ok(Vec::new());
        }
        let mut offset = HEADER_SIZE;
        (0..u16_at(packet, 4))
            .map(|_| {
                let (name, end) = decode_name(packet, offset)?;
                let header = bytes_at(packet, end, 4)?;
                offset = end + 4;
                let record_type = RecordType::from_code(u16_at(header, 0));
                Ok(Question { name, record_type })
            })
            .collect()
    }

    /// Reads PTR, SRV, TXT, and IPv4 A records from all three response sections.
    /// Queries and datagrams shorter than a header give no records.
    ///
    /// # Errors
    /// Returns an error for truncated records and malformed compressed names or TXT data.
    pub fn decode_records(packet: &[u8]) -> Result<Vec<Record>, DecodeError> {
        if packet.len() < HEADER_SIZE || u16_at(packet, 2) & RESPONSE == 0 {
            return Ok(Vec::new());
        }
        let mut offset = HEADER_SIZE;
        for _ in 0..u16_at(packet, 4) {
            let end = read_name(packet, offset, None)?;
            bytes_at(packet, end, 4)?;
            offset = end + 4;
        }
        let count = usize::from(u16_at(packet, 6))
            + usize::from(u16_at(packet, 8))
            + usize::from(u16_at(packet, 10));
        let mut records = Vec::new();
        for _ in 0..count {
            let (name, end) = decode_name(packet, offset)?;
            let header = bytes_at(packet, end, 10)?;
            let record_type = RecordType::from_code(u16_at(header, 0));
            let ttl = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
            let length = usize::from(u16_at(header, 8));
            let start = end + 10;
            let payload = bytes_at(packet, start, length)?;
            offset = start + length;
            let data = match record_type {
                Some(RecordType::Ptr) => RecordData::Ptr {
                    target: decode_record_name(packet, start, offset)?,
                },
                Some(RecordType::Srv) if payload.len() >= 6 => RecordData::Srv {
                    port: u16_at(payload, 4),
                    host: decode_record_name(packet, start + 6, offset)?,
                },
                Some(RecordType::Srv) => return Err(DecodeError("truncated mDNS SRV record")),
                Some(RecordType::Txt) => RecordData::Txt {
                    entries: decode_txt(payload)?,
                },
                Some(RecordType::A) => {
                    let Ok(octets) = <[u8; 4]>::try_from(payload) else {
                        continue;
                    };
                    RecordData::A {
                        address: Ipv4Addr::from(octets),
                    }
                }
                _ => continue,
            };
            records.push(Record { name, ttl, data });
        }
        Ok(records)
    }

    fn decode_txt(mut data: &[u8]) -> Result<Vec<(String, String)>, DecodeError> {
        let mut entries: Vec<(String, String)> = Vec::new();
        while let Some((&length, tail)) = data.split_first() {
            let (entry, rest) = tail
                .split_at_checked(usize::from(length))
                .ok_or(DecodeError("truncated mDNS TXT entry"))?;
            data = rest;
            if entry.is_empty() {
                continue;
            }
            let entry = String::from_utf8_lossy(entry);
            let (key, value) = entry.split_once('=').unwrap_or((&entry, ""));
            if let Some((_, previous)) = entries.iter_mut().find(|(name, _)| name == key) {
                value.clone_into(previous);
            } else {
                entries.push((key.into(), value.into()));
            }
        }
        Ok(entries)
    }

    fn decode_record_name(
        packet: &[u8],
        start: usize,
        limit: usize,
    ) -> Result<String, DecodeError> {
        let (name, end) = decode_name(packet, start)?;
        if end > limit {
            return Err(DecodeError("mDNS name exceeds record length"));
        }
        Ok(name)
    }

    fn decode_name(packet: &[u8], start: usize) -> Result<(String, usize), DecodeError> {
        let mut name = String::new();
        let end = read_name(packet, start, Some(&mut name))?;
        Ok((name, end))
    }

    fn read_name(
        packet: &[u8],
        start: usize,
        mut name: Option<&mut String>,
    ) -> Result<usize, DecodeError> {
        let mut offset = start;
        let mut end = None;
        let mut jumps = 0;
        loop {
            let &length = packet
                .get(offset)
                .ok_or(DecodeError("truncated mDNS name"))?;
            if length == 0 {
                return Ok(end.unwrap_or(offset + 1));
            }
            if length & 0xc0 == 0xc0 {
                let bytes = bytes_at(packet, offset, 2)?;
                end.get_or_insert(offset + 2);
                jumps += 1;
                if jumps > 16 {
                    return Err(DecodeError("mDNS name pointer loop"));
                }
                offset = usize::from(u16_at(bytes, 0) & 0x3fff);
            } else {
                let label = bytes_at(packet, offset + 1, usize::from(length))?;
                if let Some(name) = name.as_deref_mut() {
                    if !name.is_empty() {
                        name.push('.');
                    }
                    name.push_str(&String::from_utf8_lossy(label));
                }
                offset += 1 + label.len();
            }
        }
    }

    fn bytes_at(packet: &[u8], offset: usize, length: usize) -> Result<&[u8], DecodeError> {
        packet
            .get(offset..offset + length)
            .ok_or(DecodeError("truncated mDNS packet"))
    }

    fn u16_at(bytes: &[u8], offset: usize) -> u16 {
        u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "osc")]
    use dangofbt_domain::{
        BindingOffset, Bone, BoneSpace, BoneState, Metres, Point, Rotation, Vector, WorldSpace,
    };
    #[cfg(feature = "osc")]
    use std::net::Ipv4Addr;

    #[test]
    fn osc_all_argument_types_match_big_endian_wire_golden() {
        let bytes = b"/a\0\0,ihfdsbINTF\0\xff\xff\xff\xfe\x01\x02\x03\x04\x05\x06\x07\x08\
                      \x3f\xc0\0\0\xc0\x02\0\0\0\0\0\0\xc3\xa9!\0\0\0\0\x05\x11\x22\x33\x44\x55\0\0\0";
        let packet = OscPacket::Message(OscMessage {
            address: "/a".into(),
            args: vec![
                OscArg::Int(-2),
                OscArg::Long(0x0102_0304_0506_0708),
                OscArg::Float(1.5),
                OscArg::Double(-2.25),
                OscArg::String("é!".into()),
                OscArg::Blob(vec![0x11, 0x22, 0x33, 0x44, 0x55]),
                OscArg::Impulse,
                OscArg::Null,
                OscArg::True,
                OscArg::False,
            ],
        });
        assert_eq!(decode(bytes).unwrap(), packet);
        let mut out = vec![0xa5];
        encode(&packet, &mut out).unwrap();
        assert_eq!(out[0], 0xa5);
        assert_eq!(&out[1..], bytes);
    }

    #[test]
    fn osc_nested_bundle_matches_wire_golden() {
        let bytes = b"#bundle\0\x80\0\0\0\0\0\0\x01\0\0\0\x08/a\0\0,T\0\0\
                      \0\0\0\x1c#bundle\0\0\0\0\0\0\0\0\x02\0\0\0\x08/b\0\0,N\0\0";
        let packet = OscPacket::Bundle(OscBundle {
            timetag: 0x8000_0000_0000_0001,
            contents: vec![
                OscPacket::Message(OscMessage {
                    address: "/a".into(),
                    args: vec![OscArg::True],
                }),
                OscPacket::Bundle(OscBundle {
                    timetag: 2,
                    contents: vec![OscPacket::Message(OscMessage {
                        address: "/b".into(),
                        args: vec![OscArg::Null],
                    })],
                }),
            ],
        });
        let mut out = Vec::new();
        encode(&packet, &mut out).unwrap();
        assert_eq!(out.as_slice(), &bytes[..]);
        assert_eq!(decode(bytes).unwrap(), packet);
    }

    #[test]
    fn osc_bundle_keeps_valid_children_until_first_malformed_element() {
        let prefix = b"#bundle\0\0\0\0\0\0\0\0\x01\0\0\0\x08/a\0\0,T\0\0";
        let expected = OscPacket::Bundle(OscBundle {
            timetag: 1,
            contents: vec![OscPacket::Message(OscMessage {
                address: "/a".into(),
                args: vec![OscArg::True],
            })],
        });
        for tail in [
            &b"\0\0\x01"[..],
            b"\0\0\0\x08/a\0",
            b"\0\0\0\0\0\0\0\x08/b\0\0,T\0\0",
            b"\xff\xff\xff\xff\0\0\0\x08/b\0\0,T\0\0",
            b"\0\0\0\x08/x\0\0,i\0\0\0\0\0\x08/b\0\0,T\0\0",
        ] {
            let mut bytes = prefix.to_vec();
            bytes.extend_from_slice(tail);
            assert_eq!(decode(&bytes).unwrap(), expected, "tail {tail:?}");
        }
        let nested_tail = b"#bundle\0\0\0\0\0\0\0\0\x01\0\0\0\x11\
                            #bundle\0\0\0\0\0\0\0\0\x02!\0\0\0\x08/a\0\0,T\0\0";
        let OscPacket::Bundle(bundle) = decode(nested_tail).unwrap() else {
            panic!("expected bundle")
        };
        assert_eq!(bundle.contents.len(), 2);
        assert_eq!(
            bundle.contents[0],
            OscPacket::Bundle(OscBundle {
                timetag: 2,
                contents: vec![]
            })
        );
    }

    #[test]
    fn osc_message_ignores_unknown_tags_and_excess_but_requires_payload_and_padding() {
        for (bytes, args) in [
            (&b"/a\0\0zz\0\0\xff"[..], vec![]),
            (b"/a\0\x01,?i\0\0\0\0\x07extra", vec![OscArg::Int(7)]),
        ] {
            assert_eq!(
                decode(bytes).unwrap(),
                OscPacket::Message(OscMessage {
                    address: "/a".into(),
                    args
                })
            );
        }
        for bytes in [
            &b"#bundle\0"[..],
            b"/a",
            b"/a\0\0",
            b"/a\0\0,i\0\0",
            b"/a\0\0,b\0\0\xff\xff\xff\xff",
            b"/a\0\0,b\0\0\0\0\0\x01\x7f",
        ] {
            assert!(decode(bytes).is_err(), "malformed OSC {bytes:?}");
        }
    }

    #[cfg(feature = "osc")]
    fn message(packet: &OscPacket) -> &OscMessage {
        let OscPacket::Message(message) = packet else {
            panic!("expected message")
        };
        message
    }

    #[cfg(feature = "osc")]
    fn assert_float_args(message: &OscMessage, expected: &[f32]) {
        assert_eq!(message.args.len(), expected.len());
        for (arg, &want) in message.args.iter().zip(expected) {
            let OscArg::Float(got) = arg else {
                panic!("expected OSC float, got {arg:?}")
            };
            assert!(
                (got - want).abs() < 1e-4,
                "{}: {got} != {want}",
                message.address
            );
        }
    }

    #[cfg(feature = "osc")]
    #[test]
    fn vrchat_tracking_and_head_yaw_match_coordinate_goldens() {
        let pose = BoneState::new(Point::ORIGIN, Point::new(1.0, 2.0, 3.0), Rotation::IDENTITY)
            .with_rotation(Rotation::from_euler_yxz(
                30_f32.to_radians(),
                40_f32.to_radians(),
                (-20_f32).to_radians(),
            ));
        let neck = BoneState::new(Point::ORIGIN, Point::new(4.0, 5.0, 6.0), Rotation::IDENTITY);
        let numbered_bones = [
            Bone::Hip,
            Bone::LeftFoot,
            Bone::RightFoot,
            Bone::LeftUpperLeg,
            Bone::RightUpperLeg,
            Bone::UpperChest,
            Bone::LeftUpperArm,
            Bone::RightUpperArm,
        ];
        let bundle = vrchat::tracking_bundle(
            |bone| {
                if bone == Bone::Neck {
                    Some(&neck)
                } else {
                    numbered_bones.contains(&bone).then_some(&pose)
                }
            },
            |bone| bone != Bone::Neck,
            |_, state| BindingOffset::default().position(state),
        )
        .unwrap();
        let bundle = decoded_tracking(bundle);
        assert_eq!(bundle.timetag, 1);
        assert_eq!(bundle.contents.len(), 17);
        for (index, pair) in bundle.contents[..16].as_chunks::<2>().0.iter().enumerate() {
            let position = message(&pair[0]);
            let rotation = message(&pair[1]);
            assert_eq!(
                position.address,
                format!("/tracking/trackers/{}/position", index + 1)
            );
            assert_eq!(
                rotation.address,
                format!("/tracking/trackers/{}/rotation", index + 1)
            );
            assert_float_args(position, &[1.0, 2.0, -3.0]);
            assert_float_args(rotation, &[-30.0, -40.0, -20.0]);
            let only = vrchat::tracking_bundle(
                |_| Some(&pose),
                |bone| bone == numbered_bones[index],
                |_, state| state.tail,
            )
            .unwrap();
            assert_eq!(message(&only.contents[0]).address, position.address);
        }
        let head = message(&bundle.contents[16]);
        assert_eq!(head.address, "/tracking/trackers/head/position");
        assert_float_args(head, &[4.0, 5.0, -6.0]);
        let align = vrchat::head_yaw_align(pose.rotation);
        assert_eq!(align.address, "/tracking/trackers/head/rotation");
        assert_float_args(&align, &[0.0, -40.0, 0.0]);
        assert_eq!(
            (vrchat::DEFAULT_INPUT_PORT, vrchat::DEFAULT_OUTPUT_PORT),
            (9001, 9000)
        );
        assert!(vrchat::tracking_bundle(|_| None, |_| true, |_, _| unreachable!()).is_none());
    }

    #[cfg(feature = "osc")]
    fn decoded_tracking(bundle: OscBundle) -> OscBundle {
        let mut bytes = Vec::new();
        encode(&OscPacket::Bundle(bundle), &mut bytes).unwrap();
        let OscPacket::Bundle(decoded) = decode(&bytes).unwrap() else {
            panic!("expected tracker bundle")
        };
        decoded
    }

    #[cfg(feature = "osc")]
    #[test]
    fn vrchat_offsets_turn_with_all_numbered_trackers_before_unity_conversion() {
        let turned = BoneState::new(
            Point::ORIGIN,
            Point::new(1.0, 2.0, 3.0),
            Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2),
        );
        let bone = |id| vrchat::tracker_bones().any(|b| b == id).then_some(&turned);
        let original =
            decoded_tracking(vrchat::tracking_bundle(bone, |_| true, |_, s| s.tail).unwrap());
        let shifted = vrchat::tracking_bundle(
            bone,
            |_| true,
            |slot, state| {
                let cm = (slot + 1) as f32 * 0.01;
                BindingOffset {
                    up: Metres(cm),
                    forward: Metres(-cm),
                }
                .position(state)
            },
        )
        .unwrap();
        let shifted = decoded_tracking(shifted);
        assert_eq!(shifted.contents.len(), 2 * vrchat::TRACKER_COUNT);
        for slot in 0..vrchat::TRACKER_COUNT {
            let index = 2 * slot;
            let cm = (slot + 1) as f32 * 0.01;
            let position = message(&shifted.contents[index]);
            assert_eq!(position.address, message(&original.contents[index]).address);
            assert_float_args(position, &[1.0 + cm, 2.0 + cm, -3.0]);
            assert_eq!(shifted.contents[index + 1], original.contents[index + 1]);
        }
    }

    #[cfg(feature = "osc")]
    #[test]
    fn vrchat_knee_binding_leaves_foot_head_toes_and_rotations_unchanged() {
        let seated = BoneState::new(
            Point::new(0.0, 0.5, 0.0),
            Point::new(0.0, 0.5, -0.4),
            Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2),
        );
        let foot = BoneState::new(
            Point::ORIGIN,
            Point::new(0.0, 0.0, -0.5),
            Rotation::IDENTITY,
        );
        let bone = |id| match id {
            Bone::LeftUpperLeg | Bone::RightUpperLeg | Bone::Neck | Bone::LeftBigToe => {
                Some(&seated)
            }
            Bone::LeftFoot => Some(&foot),
            _ => None,
        };
        let routed = |id| matches!(id, Bone::LeftFoot | Bone::RightFoot | Bone::LeftUpperLeg);
        let original = vrchat::tracking_bundle(bone, routed, |_, s| s.tail).unwrap();
        let expected = decoded_tracking(original);
        let mut slots = Vec::new();
        let shifted = vrchat::tracking_bundle(bone, routed, |slot, state| {
            slots.push(slot);
            let mut offset = BindingOffset::default();
            if slot == 3 {
                offset.up = Metres(0.04);
            }
            offset.position(state)
        })
        .unwrap();
        assert_eq!(slots, [1, 3]);
        let shifted = decoded_tracking(shifted);
        let knee = message(&shifted.contents[2]);
        assert_eq!(knee.address, "/tracking/trackers/4/position");
        assert_float_args(knee, &[0.0, 0.5, 0.36]);
        assert_eq!(shifted.timetag, expected.timetag);
        assert_eq!(shifted.contents[..2], expected.contents[..2]);
        assert_eq!(shifted.contents[3..], expected.contents[3..]);
    }

    #[cfg(feature = "osc")]
    #[test]
    fn vrchat_toe_extension_uses_foot_relative_angles_and_big_toe_splay_sign() {
        let rest_foot_orient =
            Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(90_f32.to_radians(), 0.0, 0.0);
        let foot = BoneState::new(Point::ORIGIN, Point::ORIGIN, Rotation::IDENTITY)
            .with_output_orientation(rest_foot_orient);
        let toe = foot
            .with_rotation(Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(
                0.0,
                45_f32.to_radians(),
                0.0,
            ))
            .with_output_orientation(
                Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(0.0, 45_f32.to_radians(), 0.0)
                    * rest_foot_orient.into_space(),
            );
        let bundle = vrchat::tracking_bundle(
            |bone| match bone {
                Bone::LeftFoot => Some(&foot),
                Bone::LeftBigToe => Some(&toe),
                _ => None,
            },
            |_| false,
            |_, _| unreachable!(),
        )
        .unwrap();
        let expected = [
            ("/avatar/parameters/TipToesLeft", OscArg::False),
            ("/avatar/parameters/ToeBentLeft1Bool", OscArg::False),
            ("/avatar/parameters/ToeSplayLeft1", OscArg::True),
            ("/avatar/parameters/ToeLeft1Float", OscArg::Float(0.0)),
            ("/avatar/parameters/ToeSplayLeft1Float", OscArg::Float(0.5)),
        ];
        assert_eq!(bundle.contents.len(), expected.len());
        for (packet, (path, arg)) in bundle.contents.iter().zip(expected) {
            let actual = message(packet);
            assert_eq!(actual.address, path);
            if let OscArg::Float(value) = arg {
                assert_float_args(actual, &[value]);
            } else {
                assert_eq!(actual.args, [arg]);
            }
        }
    }

    #[cfg(feature = "osc")]
    #[test]
    fn oscquery_host_info_json_matches_defaults_and_escaped_optional_fields() {
        let info = oscquery::HostInfo::new("DangoFBT", "127.0.0.1", 9001);
        assert_eq!(oscquery::HOST_INFO_PATH, "/?HOST_INFO");
        assert_eq!(
            info.to_json(),
            r#"{"NAME":"DangoFBT","OSC_IP":"127.0.0.1","OSC_PORT":9001,"OSC_TRANSPORT":"UDP","EXTENSIONS":{"ACCESS":true,"TYPE":true}}"#
        );
        let info = oscquery::HostInfo {
            name: "Dango\"\\FBT\n\u{1}é",
            osc_transport: oscquery::Transport::Tcp,
            websocket_ip: Some("::1"),
            websocket_port: Some(1234),
            extensions: &[(oscquery::Extension::Listen, false)],
            ..info
        };
        assert_eq!(
            info.to_json(),
            r#"{"NAME":"Dango\"\\FBT\n\u0001é","OSC_IP":"127.0.0.1","OSC_PORT":9001,"OSC_TRANSPORT":"TCP","WS_IP":"::1","WS_PORT":1234,"EXTENSIONS":{"LISTEN":false}}"#
        );
    }

    #[cfg(feature = "osc")]
    #[test]
    fn mdns_announcement_and_host_response_match_uncompressed_wire_goldens() {
        let service = mdns::Service {
            service_type: "_oscjson._tcp.local".into(),
            instance: "S._oscjson._tcp.local".into(),
            host: "S.local".into(),
            port: 9001,
            address: Ipv4Addr::new(192, 0, 2, 7),
            txt: vec![("txtvers".into(), "1".into())],
        };
        let announcement = b"\0\0\x84\0\0\0\0\x01\0\0\0\x03\
            \x08_oscjson\x04_tcp\x05local\0\0\x0c\0\x01\0\0\x11\x94\0\x17\x01S\x08_oscjson\x04_tcp\x05local\0\
            \x01S\x08_oscjson\x04_tcp\x05local\0\0\x10\0\x01\0\0\x11\x94\0\x0a\x09txtvers=1\
            \x01S\x08_oscjson\x04_tcp\x05local\0\0\x21\0\x01\0\0\x11\x94\0\x0f\0\0\0\0\x23\x29\x01S\x05local\0\
            \x01S\x05local\0\0\x01\0\x01\0\0\0\x78\0\x04\xc0\0\x02\x07";
        let host = b"\0\0\x84\0\0\0\0\x01\0\0\0\0\x01S\x05local\0\0\x01\0\x01\0\0\0\x78\0\x04\xc0\0\x02\x07";
        let goodbye = b"\0\0\x84\0\0\0\0\x01\0\0\0\x03\
            \x08_oscjson\x04_tcp\x05local\0\0\x0c\0\x01\0\0\0\0\0\x17\x01S\x08_oscjson\x04_tcp\x05local\0\
            \x01S\x08_oscjson\x04_tcp\x05local\0\0\x10\0\x01\0\0\0\0\0\x0a\x09txtvers=1\
            \x01S\x08_oscjson\x04_tcp\x05local\0\0\x21\0\x01\0\0\0\0\0\x0f\0\0\0\0\x23\x29\x01S\x05local\0\
            \x01S\x05local\0\0\x01\0\x01\0\0\0\0\0\x04\xc0\0\x02\x07";
        assert_eq!(
            service.announcement().unwrap().as_slice(),
            &announcement[..]
        );
        assert_eq!(service.host_response().unwrap().as_slice(), &host[..]);
        assert_eq!(service.goodbye().unwrap().as_slice(), &goodbye[..]);
        assert_eq!(
            mdns::decode_records(goodbye)
                .unwrap()
                .iter()
                .map(|record| record.ttl)
                .collect::<Vec<_>>(),
            [0; 4]
        );
    }

    #[cfg(feature = "osc")]
    #[test]
    fn mdns_compressed_questions_and_resource_names_match_wire_goldens() {
        use mdns::{Question, Record, RecordData, RecordType};
        let query = b"\0\0\0\0\0\x01\0\0\0\0\0\0\x08_oscjson\x04_tcp\x05local\0\0\x0c\0\x01";
        let compressed = b"\0\0\0\0\0\x02\0\0\0\0\0\0\x08_oscjson\x04_tcp\x05local\0\0\x0c\0\x01\
                            \x04_osc\x04_udp\xc0\x1a\0\xff\x80\x01";
        assert_eq!(
            mdns::encode_query("_oscjson._tcp.local.", RecordType::Ptr)
                .unwrap()
                .as_slice(),
            &query[..],
        );
        assert_eq!(
            mdns::decode_questions(compressed).unwrap(),
            [
                Question {
                    name: "_oscjson._tcp.local".into(),
                    record_type: Some(RecordType::Ptr)
                },
                Question {
                    name: "_osc._udp.local".into(),
                    record_type: Some(RecordType::Any)
                },
            ]
        );
        let response =
            b"\0\0\x84\0\0\x01\0\x01\0\x01\0\x03\x08_oscjson\x04_tcp\x05local\0\0\x0c\0\x01\
            \xc0\x0c\0\x0c\0\x01\0\0\x11\x94\0\x04\x01S\xc0\x0c\
            \xc0\x31\0\x21\x80\x01\0\0\x11\x94\0\x0a\0\0\0\0\x23\x29\x01S\xc0\x1a\
            \xc0\x31\0\x10\0\x01\0\0\x11\x94\0\x07\x01k\x03k=v\0\
            \xc0\x47\0\x1c\0\x01\0\0\0\x78\0\x10\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\
            \xc0\x47\0\x01\0\x01\0\0\0\x78\0\x04\xc0\0\x02\x07";
        assert_eq!(
            mdns::decode_records(response).unwrap(),
            [
                Record {
                    name: "_oscjson._tcp.local".into(),
                    ttl: 4500,
                    data: RecordData::Ptr {
                        target: "S._oscjson._tcp.local".into()
                    }
                },
                Record {
                    name: "S._oscjson._tcp.local".into(),
                    ttl: 4500,
                    data: RecordData::Srv {
                        port: 9001,
                        host: "S.local".into()
                    }
                },
                Record {
                    name: "S._oscjson._tcp.local".into(),
                    ttl: 4500,
                    data: RecordData::Txt {
                        entries: vec![("k".into(), "v".into())]
                    }
                },
                Record {
                    name: "S.local".into(),
                    ttl: 120,
                    data: RecordData::A {
                        address: Ipv4Addr::new(192, 0, 2, 7)
                    }
                },
            ]
        );
        assert!(mdns::decode_questions(response).unwrap().is_empty());
        assert!(mdns::decode_records(query).unwrap().is_empty());
        assert!(mdns::decode_records(&response[..response.len() - 1]).is_err());
        let cycle = b"\0\0\0\0\0\x01\0\0\0\0\0\0\xc0\x0c\0\x0c\0\x01";
        assert!(mdns::decode_questions(cycle).is_err());
    }

    #[cfg(feature = "osc")]
    #[test]
    fn vrchat_head_yaw_align_avoids_gimbal_lock_when_lying_horizontally() {
        use std::f32::consts::{FRAC_PI_2, PI};
        let bed_yaw = 65.0_f32.to_radians();
        for roll in [0.0, FRAC_PI_2, -FRAC_PI_2, PI, 0.35] {
            let head = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(FRAC_PI_2, bed_yaw, 0.0)
                * Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, roll, 0.0);
            let msg = vrchat::head_yaw_align(head);
            match &msg.args[1] {
                OscArg::Float(deg) => assert!((*deg + 65.0).abs() < 1e-3, "roll={roll}: {deg}"),
                other => panic!("unexpected arg {other:?}"),
            }
        }
        // Standing pose keeps standard YXZ yaw extraction.
        let upright = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.2, bed_yaw, 0.1);
        let msg = vrchat::head_yaw_align(upright);
        match &msg.args[1] {
            OscArg::Float(deg) => assert!((*deg + 65.0).abs() < 1e-3, "upright: {deg}"),
            other => panic!("unexpected arg {other:?}"),
        }
    }
}
