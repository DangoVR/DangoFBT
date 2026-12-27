//! Sans-I/O wire codec for the SlimeNRF receiver HID console interface (`hid_dev_console`).

use std::fmt;

use crate::DecodeError;

/// Vendor-defined HID Usage Page assigned to `hid_dev_console`.
pub const HID_CONSOLE_USAGE_PAGE: u16 = 0xFF01;
/// Application collection HID Usage assigned to `hid_dev_console`.
pub const HID_CONSOLE_USAGE: u16 = 0x01;
/// Fixed USB HID report length on `hid_dev_console` (unnumbered report ID 0).
pub const HID_CONSOLE_REPORT_SIZE: usize = 64;
/// Fixed header length preceding the payload in every frame.
pub const HID_CONSOLE_HEADER_SIZE: usize = 4;
/// Maximum payload bytes carried in a single 64-byte frame.
pub const HID_CONSOLE_MAX_PAYLOAD: usize = 60;
/// Current HID console wire protocol version in the upper nibble of byte 0.
pub const HID_CONSOLE_PROTO_VERSION: u8 = 1;
/// Default receiver-side subscription lease duration in milliseconds.
pub const HID_CONSOLE_LEASE_MS: u16 = 15_000;

/// Capability bit: receiver forwards live `LOG_*` and `printk` stream.
pub const HID_CONSOLE_CAP_LOG_STREAM: u16 = 1 << 0;
/// Capability bit: receiver supports pre-subscribe boot log replay.
pub const HID_CONSOLE_CAP_BOOT_REPLAY: u16 = 1 << 1;
/// Capability bit: receiver accepts ASCII CLI commands via `CMD_DATA`.
pub const HID_CONSOLE_CAP_CMD_INPUT: u16 = 1 << 2;
/// Capability bit: receiver honors `SUBSCRIBE` log-level filtering.
pub const HID_CONSOLE_CAP_LEVEL_FILTER: u16 = 1 << 3;

/// `CMD_DATA` flag bit marking the final chunk of a CLI line.
pub const CMD_FLAG_EOM: u8 = 1 << 0;
/// `CMD_DATA` flag bit resetting any partial or poisoned RX buffer before this chunk.
pub const CMD_FLAG_RESET: u8 = 1 << 1;

/// `LOG_DATA` flag bit marking bytes replayed from the pre-subscribe boot ring.
pub const LOG_FLAG_BOOT_REPLAY: u8 = 1 << 0;
/// `LOG_DATA` flag bit indicating firmware ring overflow before this chunk.
pub const LOG_FLAG_DROPPED_BEFORE: u8 = 1 << 1;

/// `SUBSCRIBE` flag bit requesting pre-subscribe boot ring replay.
pub const SUB_FLAG_REPLAY_BOOT: u8 = 1 << 0;
/// `SUBSCRIBE` flag bit requesting the receiver console banner after subscribing.
pub const SUB_FLAG_PRINT_BANNER: u8 = 1 << 1;

const CTRL_ACK_LEN: usize = 24;
const CMD_ACK_LEN: usize = 4;
const ERROR_ACK_LEN: usize = 2;
const LOG_VALID_FLAGS: u8 = LOG_FLAG_BOOT_REPLAY | LOG_FLAG_DROPPED_BEFORE;
const SUB_VALID_FLAGS: u8 = SUB_FLAG_REPLAY_BOOT | SUB_FLAG_PRINT_BANNER;

const _: () = assert!(HID_CONSOLE_HEADER_SIZE + HID_CONSOLE_MAX_PAYLOAD == HID_CONSOLE_REPORT_SIZE);

/// Frame type carried in the low nibble of wire byte 0 (`(version << 4) | type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ConsoleFrameType {
    /// Control request (OUT) or acknowledgement (IN): wire byte `0x11`.
    Ctrl = 0x01,
    /// Console CLI ASCII command chunk (OUT): wire byte `0x12`.
    CmdData = 0x02,
    /// Formatted UTF-8 log or `printk` chunk (IN): wire byte `0x13`.
    LogData = 0x03,
}

impl ConsoleFrameType {
    /// Encodes this frame type with [`HID_CONSOLE_PROTO_VERSION`] into wire byte 0.
    #[must_use]
    pub const fn version_type(self) -> u8 {
        (HID_CONSOLE_PROTO_VERSION << 4) | (self as u8)
    }

    /// Parses wire byte 0 (`version_type`), validating protocol version and frame type.
    pub const fn from_version_type(byte: u8) -> Result<Self, DecodeError> {
        if (byte >> 4) != HID_CONSOLE_PROTO_VERSION {
            return Err(DecodeError("unsupported HID console protocol version"));
        }
        match byte & 0x0F {
            0x01 => Ok(Self::Ctrl),
            0x02 => Ok(Self::CmdData),
            0x03 => Ok(Self::LogData),
            _ => Err(DecodeError("unknown HID console frame type")),
        }
    }
}

impl From<ConsoleFrameType> for u8 {
    fn from(value: ConsoleFrameType) -> Self {
        value as Self
    }
}

impl TryFrom<u8> for ConsoleFrameType {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x01 => Ok(Self::Ctrl),
            0x02 => Ok(Self::CmdData),
            0x03 => Ok(Self::LogData),
            _ => Err(DecodeError("unknown HID console frame type")),
        }
    }
}

/// Status code carried in `CTRL_ACK` header byte 2 (`flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ConsoleStatus {
    /// Request succeeded (`0`).
    Ok = 0,
    /// Invalid frame, opcode, flag, or command byte (`1`, `EINVAL`).
    InvalidArg = 1,
    /// Command line exceeded receiver line buffer capacity (`2`, `ENOSPC`).
    NoSpace = 2,
    /// Receiver command or RX queue was full (`3`, `EBUSY`).
    Busy = 3,
    /// Lease is inactive or `session_gen` does not match (`4`, `ENOENT`).
    NoEntry = 4,
    /// Unsupported protocol version (`5`, `ENOTSUP`).
    NotSupported = 5,
}

impl ConsoleStatus {
    /// Returns `true` when the status is [`ConsoleStatus::Ok`].
    #[must_use]
    pub const fn is_ok(self) -> bool {
        matches!(self, Self::Ok)
    }
}

impl From<ConsoleStatus> for u8 {
    fn from(value: ConsoleStatus) -> Self {
        value as Self
    }
}

impl TryFrom<u8> for ConsoleStatus {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Ok),
            1 => Ok(Self::InvalidArg),
            2 => Ok(Self::NoSpace),
            3 => Ok(Self::Busy),
            4 => Ok(Self::NoEntry),
            5 => Ok(Self::NotSupported),
            _ => Err(DecodeError("unknown HID console status code")),
        }
    }
}

/// Receiver-side `hid_dev_console` session state machine state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ConsoleState {
    /// USB interface is not configured or detached (`0`).
    Detached = 0,
    /// USB interface is ready with no active log subscriber (`1`).
    Idle = 1,
    /// Active log subscription lease is held (`2`).
    Subscribed = 2,
}

impl From<ConsoleState> for u8 {
    fn from(value: ConsoleState) -> Self {
        value as Self
    }
}

impl TryFrom<u8> for ConsoleState {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Detached),
            1 => Ok(Self::Idle),
            2 => Ok(Self::Subscribed),
            _ => Err(DecodeError("unknown HID console state")),
        }
    }
}

/// Control opcode carried in `CTRL_REQ` payload[0] and echoed in `CTRL_ACK` payload[1].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ConsoleControlOp {
    /// Read-only state and capability snapshot (`0`).
    Query = 0,
    /// Start or replace a log streaming lease (`1`).
    Subscribe = 1,
    /// Refresh an active lease matching `session_gen` (`2`).
    Renew = 2,
    /// End an active lease (`3`).
    Unsubscribe = 3,
}

impl From<ConsoleControlOp> for u8 {
    fn from(value: ConsoleControlOp) -> Self {
        value as Self
    }
}

impl TryFrom<u8> for ConsoleControlOp {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Query),
            1 => Ok(Self::Subscribe),
            2 => Ok(Self::Renew),
            3 => Ok(Self::Unsubscribe),
            _ => Err(DecodeError("unknown HID console control opcode")),
        }
    }
}

/// Log filter threshold sent in `SUBSCRIBE` payload[2].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum ConsoleLogLevel {
    /// Forward all compiled logs and raw `printk` (`0`).
    #[default]
    All = 0,
    /// Forward error logs and raw `printk` (`1`).
    Error = 1,
    /// Forward warning+ logs and raw `printk` (`2`).
    Warn = 2,
    /// Forward info+ logs and raw `printk` (`3`).
    Info = 3,
    /// Forward debug+ logs and raw `printk` (`4`).
    Debug = 4,
    /// Forward raw `printk` only, suppressing structured `LOG_*` (`0xFF`).
    PrintkOnly = 0xFF,
}

impl From<ConsoleLogLevel> for u8 {
    fn from(value: ConsoleLogLevel) -> Self {
        value as Self
    }
}

impl TryFrom<u8> for ConsoleLogLevel {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, DecodeError> {
        match value {
            0 => Ok(Self::All),
            1 => Ok(Self::Error),
            2 => Ok(Self::Warn),
            3 => Ok(Self::Info),
            4 => Ok(Self::Debug),
            0xFF => Ok(Self::PrintkOnly),
            _ => Err(DecodeError("invalid HID console log level")),
        }
    }
}

/// Option bitfield sent in `SUBSCRIBE` payload[1].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ConsoleSubscribeFlags {
    /// Replay buffered pre-subscribe boot logs before live streaming.
    pub replay_boot: bool,
    /// Emit the receiver console banner immediately after subscribing.
    pub print_banner: bool,
}

impl ConsoleSubscribeFlags {
    /// Packs the flags into the wire bitfield.
    #[must_use]
    pub const fn to_bits(self) -> u8 {
        let mut bits = 0;
        if self.replay_boot {
            bits |= SUB_FLAG_REPLAY_BOOT;
        }
        if self.print_banner {
            bits |= SUB_FLAG_PRINT_BANNER;
        }
        bits
    }

    /// Parses the wire bitfield, rejecting unknown flag bits.
    pub const fn from_bits(bits: u8) -> Result<Self, DecodeError> {
        if bits & !SUB_VALID_FLAGS != 0 {
            return Err(DecodeError("unknown HID console subscribe flags"));
        }
        Ok(Self {
            replay_boot: bits & SUB_FLAG_REPLAY_BOOT != 0,
            print_banner: bits & SUB_FLAG_PRINT_BANNER != 0,
        })
    }
}

impl From<ConsoleSubscribeFlags> for u8 {
    fn from(value: ConsoleSubscribeFlags) -> Self {
        value.to_bits()
    }
}

impl TryFrom<u8> for ConsoleSubscribeFlags {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_bits(value)
    }
}

/// Control request sent on `hid_dev_console` OUT (`0x11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleControlRequest {
    /// Read-only state and capability snapshot.
    Query,
    /// Start or replace the active streaming lease.
    Subscribe {
        flags: ConsoleSubscribeFlags,
        log_level: ConsoleLogLevel,
    },
    /// Extend the active lease matching `session_gen`.
    Renew { session_gen: u32 },
    /// End the active lease (`session_gen == 0` unsubscribes unconditionally).
    Unsubscribe { session_gen: u32 },
}

impl ConsoleControlRequest {
    /// Returns the wire opcode corresponding to this request.
    #[must_use]
    pub const fn op(self) -> ConsoleControlOp {
        match self {
            Self::Query => ConsoleControlOp::Query,
            Self::Subscribe { .. } => ConsoleControlOp::Subscribe,
            Self::Renew { .. } => ConsoleControlOp::Renew,
            Self::Unsubscribe { .. } => ConsoleControlOp::Unsubscribe,
        }
    }
}

/// Decoded 24-byte `CTRL_ACK` reply to a valid `CTRL_REQ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsoleControlAck {
    pub seq: u8,
    pub status: ConsoleStatus,
    pub op: ConsoleControlOp,
    pub proto_version: u8,
    pub state: ConsoleState,
    pub caps: u16,
    pub max_line_len: u16,
    pub lease_ms: u16,
    pub boot_buffered_bytes: u16,
    pub session_gen: u32,
    pub tx_dropped_bytes: u32,
    pub uptime_ms: u32,
}

impl ConsoleControlAck {
    #[must_use]
    pub const fn supports_log_stream(&self) -> bool {
        self.caps & HID_CONSOLE_CAP_LOG_STREAM != 0
    }

    #[must_use]
    pub const fn supports_boot_replay(&self) -> bool {
        self.caps & HID_CONSOLE_CAP_BOOT_REPLAY != 0
    }

    #[must_use]
    pub const fn supports_cmd_input(&self) -> bool {
        self.caps & HID_CONSOLE_CAP_CMD_INPUT != 0
    }

    #[must_use]
    pub const fn supports_level_filter(&self) -> bool {
        self.caps & HID_CONSOLE_CAP_LEVEL_FILTER != 0
    }
}

/// Decoded 4-byte `CTRL_ACK` reply to a `CMD_DATA` frame (`EOM` or error).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsoleCmdAck {
    pub seq: u8,
    pub status: ConsoleStatus,
    /// Accepted line length on `Ok`, or buffered length at the point of failure.
    pub line_len: u16,
}

/// Decoded 2-byte `CTRL_ACK` error reply for malformed, unsupported, or overflowing OUT frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsoleErrorAck {
    pub seq: u8,
    pub status: ConsoleStatus,
    /// Echoed byte 0 (`version_type`) of the offending OUT frame.
    pub echoed_version_type: u8,
    /// Echoed byte 4 (control opcode) when available, otherwise `0`.
    pub echoed_op: u8,
}

/// Decoded `LOG_DATA` (`0x13`) IN frame carrying `1..=60` UTF-8 log bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsoleLogChunk {
    pub seq: u8,
    pub boot_replay: bool,
    pub dropped_before: bool,
    bytes: [u8; HID_CONSOLE_MAX_PAYLOAD],
    len: u8,
}

impl ConsoleLogChunk {
    /// Constructs a validated `LOG_DATA` chunk (`1..=60` payload bytes).
    pub fn new(
        seq: u8,
        boot_replay: bool,
        dropped_before: bool,
        payload: &[u8],
    ) -> Result<Self, DecodeError> {
        if payload.is_empty() {
            return Err(DecodeError("HID console log chunk payload is empty"));
        }
        if payload.len() > HID_CONSOLE_MAX_PAYLOAD {
            return Err(DecodeError("HID console log chunk exceeds 60 bytes"));
        }
        let mut bytes = [0u8; HID_CONSOLE_MAX_PAYLOAD];
        bytes[..payload.len()].copy_from_slice(payload);
        Ok(Self {
            seq,
            boot_replay,
            dropped_before,
            bytes,
            len: payload.len() as u8,
        })
    }

    /// Returns the valid payload bytes carried by this log chunk.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }

    /// Returns the payload byte count (`1..=60`).
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len as usize
    }

    /// Returns `true` if the payload is empty (always `false` for valid chunks).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl fmt::Debug for ConsoleLogChunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConsoleLogChunk")
            .field("seq", &self.seq)
            .field("boot_replay", &self.boot_replay)
            .field("dropped_before", &self.dropped_before)
            .field("payload", &self.payload())
            .finish()
    }
}

/// Decoded IN report received from `hid_dev_console`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleInFrame {
    /// 24-byte reply to a valid `CTRL_REQ`.
    ControlAck(ConsoleControlAck),
    /// 4-byte reply to a `CMD_DATA` command or command error.
    CmdAck(ConsoleCmdAck),
    /// 2-byte error reply to a malformed, unsupported, or overflowing OUT frame.
    ErrorAck(ConsoleErrorAck),
    /// Formatted UTF-8 log or `printk` chunk (`LOG_DATA`).
    LogData(ConsoleLogChunk),
}

/// Encodes one `CTRL_REQ` (`0x11`) into a zero-padded 64-byte USB OUT report.
#[must_use]
pub fn encode_control_request(
    seq: u8,
    req: ConsoleControlRequest,
) -> [u8; HID_CONSOLE_REPORT_SIZE] {
    let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
    report[0] = ConsoleFrameType::Ctrl.version_type();
    report[1] = seq;
    report[2] = 0;

    match req {
        ConsoleControlRequest::Query => {
            report[3] = 1;
            report[4] = ConsoleControlOp::Query as u8;
        }
        ConsoleControlRequest::Subscribe { flags, log_level } => {
            report[3] = 4;
            report[4] = ConsoleControlOp::Subscribe as u8;
            report[5] = flags.to_bits();
            report[6] = log_level as u8;
            report[7] = 0;
        }
        ConsoleControlRequest::Renew { session_gen } => {
            report[3] = 5;
            report[4] = ConsoleControlOp::Renew as u8;
            report[5..9].copy_from_slice(&session_gen.to_le_bytes());
        }
        ConsoleControlRequest::Unsubscribe { session_gen } => {
            report[3] = 5;
            report[4] = ConsoleControlOp::Unsubscribe as u8;
            report[5..9].copy_from_slice(&session_gen.to_le_bytes());
        }
    }

    report
}

/// Validates and chunks one CLI line into 64-byte `CMD_DATA` (`0x12`) OUT reports.
///
/// Only printable ASCII (`0x20..=0x7E`) and horizontal tab (`0x09`) are permitted.
/// The first chunk sets [`CMD_FLAG_RESET`] and the final chunk sets [`CMD_FLAG_EOM`].
/// An empty line produces a single zero-length frame with `CMD_FLAG_RESET | CMD_FLAG_EOM`.
pub fn encode_command_frames(
    start_seq: u8,
    line: &str,
    max_line_len: usize,
) -> Result<Vec<[u8; HID_CONSOLE_REPORT_SIZE]>, DecodeError> {
    let bytes = line.as_bytes();
    if bytes.len() > max_line_len {
        return Err(DecodeError(
            "HID console command exceeds maximum line length",
        ));
    }
    if !bytes
        .iter()
        .all(|&b| b == b'\t' || (0x20..=0x7E).contains(&b))
    {
        return Err(DecodeError("HID console command contains disallowed bytes"));
    }

    if bytes.is_empty() {
        let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
        report[0] = ConsoleFrameType::CmdData.version_type();
        report[1] = start_seq;
        report[2] = CMD_FLAG_RESET | CMD_FLAG_EOM;
        report[3] = 0;
        return Ok(vec![report]);
    }

    let chunk_count = bytes.len().div_ceil(HID_CONSOLE_MAX_PAYLOAD);
    let mut frames = Vec::with_capacity(chunk_count);
    let mut seq = start_seq;

    for (index, chunk) in bytes.chunks(HID_CONSOLE_MAX_PAYLOAD).enumerate() {
        let mut flags = 0;
        if index == 0 {
            flags |= CMD_FLAG_RESET;
        }
        if index + 1 == chunk_count {
            flags |= CMD_FLAG_EOM;
        }

        let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
        report[0] = ConsoleFrameType::CmdData.version_type();
        report[1] = seq;
        report[2] = flags;
        report[3] = chunk.len() as u8;
        report[HID_CONSOLE_HEADER_SIZE..HID_CONSOLE_HEADER_SIZE + chunk.len()]
            .copy_from_slice(chunk);
        frames.push(report);
        seq = seq.wrapping_add(1);
    }

    Ok(frames)
}

/// Decodes one IN report received from `hid_dev_console` (`CTRL_ACK` or `LOG_DATA`).
pub fn decode_in_report(report: &[u8]) -> Result<ConsoleInFrame, DecodeError> {
    if report.len() < HID_CONSOLE_HEADER_SIZE {
        return Err(DecodeError("HID console report shorter than header"));
    }
    if report.len() > HID_CONSOLE_REPORT_SIZE {
        return Err(DecodeError("HID console report exceeds 64 bytes"));
    }

    let frame_type = ConsoleFrameType::from_version_type(report[0])?;
    let seq = report[1];
    let flags = report[2];
    let len = usize::from(report[3]);
    if len > HID_CONSOLE_MAX_PAYLOAD {
        return Err(DecodeError("HID console payload length exceeds 60 bytes"));
    }
    if report.len() < HID_CONSOLE_HEADER_SIZE + len {
        return Err(DecodeError(
            "HID console report truncated before payload end",
        ));
    }
    let payload = &report[HID_CONSOLE_HEADER_SIZE..HID_CONSOLE_HEADER_SIZE + len];

    match frame_type {
        ConsoleFrameType::Ctrl => decode_ctrl_ack(seq, flags, payload),
        ConsoleFrameType::LogData => decode_log_data(seq, flags, payload),
        ConsoleFrameType::CmdData => Err(DecodeError(
            "unexpected OUT-only CMD_DATA frame in HID console IN report",
        )),
    }
}

fn decode_ctrl_ack(seq: u8, flags: u8, payload: &[u8]) -> Result<ConsoleInFrame, DecodeError> {
    let status = ConsoleStatus::try_from(flags)?;

    match payload.len() {
        CTRL_ACK_LEN => {
            if payload[0] != ConsoleFrameType::Ctrl.version_type() {
                return Err(DecodeError(
                    "HID console 24-byte CTRL_ACK has unexpected echoed frame type",
                ));
            }
            let op = ConsoleControlOp::try_from(payload[1])?;
            let proto_version = payload[2];
            if proto_version != HID_CONSOLE_PROTO_VERSION {
                return Err(DecodeError(
                    "HID console CTRL_ACK has unsupported protocol version",
                ));
            }
            let state = ConsoleState::try_from(payload[3])?;
            Ok(ConsoleInFrame::ControlAck(ConsoleControlAck {
                seq,
                status,
                op,
                proto_version,
                state,
                caps: u16::from_le_bytes([payload[4], payload[5]]),
                max_line_len: u16::from_le_bytes([payload[6], payload[7]]),
                lease_ms: u16::from_le_bytes([payload[8], payload[9]]),
                boot_buffered_bytes: u16::from_le_bytes([payload[10], payload[11]]),
                session_gen: u32::from_le_bytes([
                    payload[12],
                    payload[13],
                    payload[14],
                    payload[15],
                ]),
                tx_dropped_bytes: u32::from_le_bytes([
                    payload[16],
                    payload[17],
                    payload[18],
                    payload[19],
                ]),
                uptime_ms: u32::from_le_bytes([payload[20], payload[21], payload[22], payload[23]]),
            }))
        }
        CMD_ACK_LEN => {
            if payload[0] != ConsoleFrameType::CmdData.version_type() || payload[1] != 0 {
                return Err(DecodeError("malformed HID console CMD_DATA CTRL_ACK"));
            }
            Ok(ConsoleInFrame::CmdAck(ConsoleCmdAck {
                seq,
                status,
                line_len: u16::from_le_bytes([payload[2], payload[3]]),
            }))
        }
        ERROR_ACK_LEN => {
            if status.is_ok() {
                return Err(DecodeError(
                    "HID console 2-byte error CTRL_ACK cannot carry OK status",
                ));
            }
            Ok(ConsoleInFrame::ErrorAck(ConsoleErrorAck {
                seq,
                status,
                echoed_version_type: payload[0],
                echoed_op: payload[1],
            }))
        }
        _ => Err(DecodeError(
            "unexpected HID console CTRL_ACK payload length",
        )),
    }
}

fn decode_log_data(seq: u8, flags: u8, payload: &[u8]) -> Result<ConsoleInFrame, DecodeError> {
    if flags & !LOG_VALID_FLAGS != 0 {
        return Err(DecodeError("unknown HID console LOG_DATA flags"));
    }
    let chunk = ConsoleLogChunk::new(
        seq,
        flags & LOG_FLAG_BOOT_REPLAY != 0,
        flags & LOG_FLAG_DROPPED_BEFORE != 0,
        payload,
    )?;
    Ok(ConsoleInFrame::LogData(chunk))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_control_requests_with_exact_wire_bytes() {
        let query = encode_control_request(0x07, ConsoleControlRequest::Query);
        assert_eq!(&query[..5], &[0x11, 0x07, 0x00, 0x01, 0x00]);
        assert!(query[5..].iter().all(|&b| b == 0));

        let sub = encode_control_request(
            0x2A,
            ConsoleControlRequest::Subscribe {
                flags: ConsoleSubscribeFlags {
                    replay_boot: true,
                    print_banner: true,
                },
                log_level: ConsoleLogLevel::Warn,
            },
        );
        assert_eq!(&sub[..8], &[0x11, 0x2A, 0x00, 0x04, 0x01, 0x03, 0x02, 0x00]);
        assert!(sub[8..].iter().all(|&b| b == 0));

        let sub_printk = encode_control_request(
            0x2B,
            ConsoleControlRequest::Subscribe {
                flags: ConsoleSubscribeFlags::default(),
                log_level: ConsoleLogLevel::PrintkOnly,
            },
        );
        assert_eq!(
            &sub_printk[..8],
            &[0x11, 0x2B, 0x00, 0x04, 0x01, 0x00, 0xFF, 0x00]
        );
        assert!(sub_printk[8..].iter().all(|&b| b == 0));

        let renew = encode_control_request(
            0xFE,
            ConsoleControlRequest::Renew {
                session_gen: 0x1122_3344,
            },
        );
        assert_eq!(
            &renew[..9],
            &[0x11, 0xFE, 0x00, 0x05, 0x02, 0x44, 0x33, 0x22, 0x11]
        );
        assert!(renew[9..].iter().all(|&b| b == 0));

        let unsub = encode_control_request(
            0xFF,
            ConsoleControlRequest::Unsubscribe {
                session_gen: 0xAABB_CCDD,
            },
        );
        assert_eq!(
            &unsub[..9],
            &[0x11, 0xFF, 0x00, 0x05, 0x03, 0xDD, 0xCC, 0xBB, 0xAA]
        );
        assert!(unsub[9..].iter().all(|&b| b == 0));
    }

    #[test]
    fn encodes_empty_single_and_multi_chunk_commands() {
        let empty = encode_command_frames(0x10, "", 127).unwrap();
        assert_eq!(empty.len(), 1);
        assert_eq!(
            &empty[0][..4],
            &[0x12, 0x10, CMD_FLAG_RESET | CMD_FLAG_EOM, 0]
        );
        assert!(empty[0][4..].iter().all(|&b| b == 0));

        let short = encode_command_frames(0x20, "info\t~ ", 127).unwrap();
        assert_eq!(short.len(), 1);
        assert_eq!(
            &short[0][..4],
            &[0x12, 0x20, CMD_FLAG_RESET | CMD_FLAG_EOM, 7]
        );
        assert_eq!(&short[0][4..11], b"info\t~ ");
        assert!(short[0][11..].iter().all(|&b| b == 0));

        let exact_one = "A".repeat(HID_CONSOLE_MAX_PAYLOAD);
        let one_frames = encode_command_frames(0x30, &exact_one, 127).unwrap();
        assert_eq!(one_frames.len(), 1);
        assert_eq!(
            &one_frames[0][..4],
            &[0x12, 0x30, CMD_FLAG_RESET | CMD_FLAG_EOM, 60]
        );
        assert_eq!(&one_frames[0][4..64], exact_one.as_bytes());

        let long_line = format!("{}{}{}", "a".repeat(60), "b".repeat(60), "c");
        let multi = encode_command_frames(0xFF, &long_line, 127).unwrap();
        assert_eq!(multi.len(), 3);
        assert_eq!(&multi[0][..4], &[0x12, 0xFF, CMD_FLAG_RESET, 60]);
        assert_eq!(&multi[0][4..64], &[b'a'; 60]);
        assert_eq!(&multi[1][..4], &[0x12, 0x00, 0x00, 60]);
        assert_eq!(&multi[1][4..64], &[b'b'; 60]);
        assert_eq!(&multi[2][..4], &[0x12, 0x01, CMD_FLAG_EOM, 1]);
        assert_eq!(multi[2][4], b'c');
        assert!(multi[2][5..].iter().all(|&b| b == 0));
    }

    #[test]
    fn rejects_disallowed_command_bytes_and_excess_length() {
        for bad in [
            "info\n", "info\r", "a\0b", "bad\x1f", "del\x7f", "utf8-é", "中文",
        ] {
            assert!(
                encode_command_frames(0, bad, 127).is_err(),
                "expected rejection for {bad:?}"
            );
        }

        assert!(encode_command_frames(0, "12345", 4).is_err());
        assert!(encode_command_frames(0, "1234", 4).is_ok());
        assert!(encode_command_frames(0, "", 0).is_ok());
        assert!(encode_command_frames(0, "a", 0).is_err());
    }

    #[test]
    fn decodes_control_ack_24_byte_reply() {
        let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
        report[0] = 0x11;
        report[1] = 0x42;
        report[2] = ConsoleStatus::Ok as u8;
        report[3] = 24;
        report[4] = 0x11;
        report[5] = ConsoleControlOp::Subscribe as u8;
        report[6] = HID_CONSOLE_PROTO_VERSION;
        report[7] = ConsoleState::Subscribed as u8;
        report[8..10].copy_from_slice(&0x000Fu16.to_le_bytes());
        report[10..12].copy_from_slice(&127u16.to_le_bytes());
        report[12..14].copy_from_slice(&HID_CONSOLE_LEASE_MS.to_le_bytes());
        report[14..16].copy_from_slice(&512u16.to_le_bytes());
        report[16..20].copy_from_slice(&0x0102_0304u32.to_le_bytes());
        report[20..24].copy_from_slice(&0x0000_0088u32.to_le_bytes());
        report[24..28].copy_from_slice(&0x0012_3456u32.to_le_bytes());

        let decoded = decode_in_report(&report).unwrap();
        let ConsoleInFrame::ControlAck(ack) = decoded else {
            panic!("expected ControlAck, got {decoded:?}");
        };
        assert_eq!(
            ack,
            ConsoleControlAck {
                seq: 0x42,
                status: ConsoleStatus::Ok,
                op: ConsoleControlOp::Subscribe,
                proto_version: 1,
                state: ConsoleState::Subscribed,
                caps: 0x000F,
                max_line_len: 127,
                lease_ms: 15_000,
                boot_buffered_bytes: 512,
                session_gen: 0x0102_0304,
                tx_dropped_bytes: 0x88,
                uptime_ms: 0x0012_3456,
            }
        );
        assert!(ack.supports_log_stream());
        assert!(ack.supports_boot_replay());
        assert!(ack.supports_cmd_input());
        assert!(ack.supports_level_filter());
    }

    #[test]
    fn decodes_non_ok_control_ack_24_byte_replies() {
        for (seq, status, op) in [
            (0x43, ConsoleStatus::NoEntry, ConsoleControlOp::Renew),
            (0x44, ConsoleStatus::InvalidArg, ConsoleControlOp::Subscribe),
        ] {
            let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
            report[0] = 0x11;
            report[1] = seq;
            report[2] = status as u8;
            report[3] = 24;
            report[4] = 0x11;
            report[5] = op as u8;
            report[6] = HID_CONSOLE_PROTO_VERSION;
            report[7] = ConsoleState::Idle as u8;
            report[8..10].copy_from_slice(&0x000Fu16.to_le_bytes());
            report[10..12].copy_from_slice(&127u16.to_le_bytes());
            report[12..14].copy_from_slice(&HID_CONSOLE_LEASE_MS.to_le_bytes());
            report[14..16].copy_from_slice(&64u16.to_le_bytes());
            report[16..20].copy_from_slice(&0u32.to_le_bytes());
            report[20..24].copy_from_slice(&12u32.to_le_bytes());
            report[24..28].copy_from_slice(&9876u32.to_le_bytes());

            assert_eq!(
                decode_in_report(&report).unwrap(),
                ConsoleInFrame::ControlAck(ConsoleControlAck {
                    seq,
                    status,
                    op,
                    proto_version: 1,
                    state: ConsoleState::Idle,
                    caps: 0x000F,
                    max_line_len: 127,
                    lease_ms: 15_000,
                    boot_buffered_bytes: 64,
                    session_gen: 0,
                    tx_dropped_bytes: 12,
                    uptime_ms: 9876,
                })
            );
            assert!(!status.is_ok());
        }
    }

    #[test]
    fn decodes_cmd_ack_and_malformed_error_ack() {
        let mut cmd_ack = [0u8; HID_CONSOLE_REPORT_SIZE];
        cmd_ack[0] = 0x11;
        cmd_ack[1] = 0x09;
        cmd_ack[2] = ConsoleStatus::NoSpace as u8;
        cmd_ack[3] = 4;
        cmd_ack[4] = 0x12;
        cmd_ack[5] = 0;
        cmd_ack[6..8].copy_from_slice(&127u16.to_le_bytes());

        assert_eq!(
            decode_in_report(&cmd_ack).unwrap(),
            ConsoleInFrame::CmdAck(ConsoleCmdAck {
                seq: 0x09,
                status: ConsoleStatus::NoSpace,
                line_len: 127,
            })
        );

        let mut err_ack = [0u8; HID_CONSOLE_REPORT_SIZE];
        err_ack[0] = 0x11;
        err_ack[1] = 0x55;
        err_ack[2] = ConsoleStatus::NotSupported as u8;
        err_ack[3] = 2;
        err_ack[4] = 0x21;
        err_ack[5] = 0x00;

        assert_eq!(
            decode_in_report(&err_ack).unwrap(),
            ConsoleInFrame::ErrorAck(ConsoleErrorAck {
                seq: 0x55,
                status: ConsoleStatus::NotSupported,
                echoed_version_type: 0x21,
                echoed_op: 0x00,
            })
        );

        let mut err_ack_with_op = [0u8; HID_CONSOLE_REPORT_SIZE];
        err_ack_with_op[0] = 0x11;
        err_ack_with_op[1] = 0x56;
        err_ack_with_op[2] = ConsoleStatus::InvalidArg as u8;
        err_ack_with_op[3] = 2;
        err_ack_with_op[4] = 0x11;
        err_ack_with_op[5] = 0x09;

        assert_eq!(
            decode_in_report(&err_ack_with_op).unwrap(),
            ConsoleInFrame::ErrorAck(ConsoleErrorAck {
                seq: 0x56,
                status: ConsoleStatus::InvalidArg,
                echoed_version_type: 0x11,
                echoed_op: 0x09,
            })
        );
    }

    #[test]
    fn decodes_log_data_with_flags_and_payload() {
        let mut report = [0u8; HID_CONSOLE_REPORT_SIZE];
        let text = b"[00:00:01.000] boot ok\r\n";
        report[0] = 0x13;
        report[1] = 0x7F;
        report[2] = LOG_FLAG_BOOT_REPLAY | LOG_FLAG_DROPPED_BEFORE;
        report[3] = text.len() as u8;
        report[4..4 + text.len()].copy_from_slice(text);

        let ConsoleInFrame::LogData(chunk) = decode_in_report(&report).unwrap() else {
            panic!("expected LogData");
        };
        assert_eq!(chunk.seq, 0x7F);
        assert!(chunk.boot_replay);
        assert!(chunk.dropped_before);
        assert_eq!(chunk.len(), text.len());
        assert!(!chunk.is_empty());
        assert_eq!(chunk.payload(), text);

        let compact = &report[..4 + text.len()];
        assert_eq!(
            decode_in_report(compact).unwrap(),
            ConsoleInFrame::LogData(chunk)
        );
    }

    #[test]
    fn rejects_malformed_in_reports() {
        assert!(decode_in_report(&[0x11, 0, 0]).is_err());
        assert!(decode_in_report(&[0u8; HID_CONSOLE_REPORT_SIZE + 1]).is_err());

        let mut bad_ver = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_ver[0] = 0x21;
        assert!(decode_in_report(&bad_ver).is_err());

        let mut bad_type = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_type[0] = 0x14;
        assert!(decode_in_report(&bad_type).is_err());

        let mut out_only = [0u8; HID_CONSOLE_REPORT_SIZE];
        out_only[0] = 0x12;
        out_only[3] = 1;
        assert!(decode_in_report(&out_only).is_err());

        let mut over_len = [0u8; HID_CONSOLE_REPORT_SIZE];
        over_len[0] = 0x13;
        over_len[3] = 61;
        assert!(decode_in_report(&over_len).is_err());
        assert!(decode_in_report(&[0x13, 0, 0, 5, b'a', b'b']).is_err());

        let mut empty_log = [0u8; HID_CONSOLE_REPORT_SIZE];
        empty_log[0] = 0x13;
        assert!(decode_in_report(&empty_log).is_err());

        let mut bad_log_flags = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_log_flags[0] = 0x13;
        bad_log_flags[2] = 0x04;
        bad_log_flags[3] = 1;
        bad_log_flags[4] = b'x';
        assert!(decode_in_report(&bad_log_flags).is_err());

        let mut bad_status = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_status[0] = 0x11;
        bad_status[2] = 6;
        bad_status[3] = 2;
        assert!(decode_in_report(&bad_status).is_err());

        let mut ok_error_ack = [0u8; HID_CONSOLE_REPORT_SIZE];
        ok_error_ack[0] = 0x11;
        ok_error_ack[2] = ConsoleStatus::Ok as u8;
        ok_error_ack[3] = 2;
        assert!(decode_in_report(&ok_error_ack).is_err());

        let mut bad_cmd_ack = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_cmd_ack[0] = 0x11;
        bad_cmd_ack[3] = 4;
        bad_cmd_ack[4] = 0x12;
        bad_cmd_ack[5] = 1;
        assert!(decode_in_report(&bad_cmd_ack).is_err());

        let mut bad_ctrl_len = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_ctrl_len[0] = 0x11;
        bad_ctrl_len[3] = 8;
        assert!(decode_in_report(&bad_ctrl_len).is_err());

        let mut bad_ctrl_ver = [0u8; HID_CONSOLE_REPORT_SIZE];
        bad_ctrl_ver[0] = 0x11;
        bad_ctrl_ver[3] = 24;
        bad_ctrl_ver[4] = 0x11;
        bad_ctrl_ver[5] = 0;
        bad_ctrl_ver[6] = 2;
        bad_ctrl_ver[7] = 1;
        assert!(decode_in_report(&bad_ctrl_ver).is_err());
    }

    #[test]
    fn validates_enum_and_bitfield_conversions() {
        assert_eq!(ConsoleFrameType::Ctrl.version_type(), 0x11);
        assert_eq!(ConsoleFrameType::CmdData.version_type(), 0x12);
        assert_eq!(ConsoleFrameType::LogData.version_type(), 0x13);
        assert_eq!(
            ConsoleFrameType::from_version_type(0x13).unwrap(),
            ConsoleFrameType::LogData
        );

        for raw in 0..=5u8 {
            let status = ConsoleStatus::try_from(raw).unwrap();
            assert_eq!(u8::from(status), raw);
        }
        assert!(ConsoleStatus::try_from(6).is_err());

        for raw in 0..=2u8 {
            let state = ConsoleState::try_from(raw).unwrap();
            assert_eq!(u8::from(state), raw);
        }
        assert!(ConsoleState::try_from(3).is_err());

        for raw in 0..=3u8 {
            let op = ConsoleControlOp::try_from(raw).unwrap();
            assert_eq!(u8::from(op), raw);
        }
        assert!(ConsoleControlOp::try_from(4).is_err());

        for raw in [0u8, 1, 2, 3, 4, 0xFF] {
            let level = ConsoleLogLevel::try_from(raw).unwrap();
            assert_eq!(u8::from(level), raw);
        }
        assert!(ConsoleLogLevel::try_from(5).is_err());
        assert!(ConsoleLogLevel::try_from(0xFE).is_err());

        for bits in 0..=3u8 {
            let flags = ConsoleSubscribeFlags::try_from(bits).unwrap();
            assert_eq!(u8::from(flags), bits);
        }
        assert!(ConsoleSubscribeFlags::try_from(0x04).is_err());
        assert!(ConsoleSubscribeFlags::try_from(0x80).is_err());
    }
}
