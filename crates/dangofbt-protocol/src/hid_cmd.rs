//! SlimeNRF receiver commands (HID OUT 254) and individual 16-byte ACKs (IN 251).
//! Sequence zero belongs to unsolicited tracker events, not command replies.

use crate::DecodeError;
use crate::hid::{HID_REPORT_SIZE, RCV_HID_TYPE_CMD, RCV_HID_TYPE_CMD_ACK};

const RECORD_SIZE: usize = 16;
const OP_WOM: u8 = 0x28;

pub const OP_PAIR: u8 = 201;
pub const OP_EXIT_PAIR: u8 = 202;
pub const OP_CLEAR: u8 = 203;
pub const OP_ADD: u8 = 204;
pub const OP_REMOVE: u8 = 205;
pub const OP_LIST: u8 = 206;
pub const OP_CHANNEL_SET: u8 = 207;
pub const OP_CHANNEL_CLEAR: u8 = 208;
pub const OP_RSSI_SCAN: u8 = 209;
pub const OP_INFO: u8 = 210;
pub const OP_UPTIME: u8 = 211;
pub const OP_STATS: u8 = 212;
pub const OP_RESETSTATS: u8 = 213;
pub const OP_COLLECT_START: u8 = 214;
pub const OP_COLLECT_STOP: u8 = 215;
pub const OP_REBOOT: u8 = 216;
pub const OP_DFU: u8 = 217;
pub const OP_TRACKER_CH_ALL: u8 = 218;
pub const OP_TRACKER_CH_CLR: u8 = 219;
pub const OP_NOP: u8 = 220;
pub const OP_COLLECT_BATCH_START: u8 = 221;
pub const OP_COLLECT_BATCH_STOP: u8 = 222;
pub const OP_COLLECT_META: u8 = 223;

/// A zero-based slot in the receiver's 16-entry tracker roster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrackerSlot(u8);

impl TrackerSlot {
    #[must_use]
    pub const fn new(id: u8) -> Option<Self> {
        if id < 16 { Some(Self(id)) } else { None }
    }

    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Only an explicit `All` selects the active-tracker scan (wire ID `0xff`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReceiverTarget {
    Single(TrackerSlot),
    All,
}

impl ReceiverTarget {
    #[must_use]
    pub fn single(id: u8) -> Option<Self> {
        TrackerSlot::new(id).map(Self::Single)
    }
}

/// Physical RF channel 0 through 100. Channel zero is distinct from clearing the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RfChannel(u8);

impl RfChannel {
    #[must_use]
    pub const fn new(channel: u8) -> Option<Self> {
        if channel <= 100 {
            Some(Self(channel))
        } else {
            None
        }
    }

    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Wake-on-motion control. Clearing restores the firmware's default timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WomOperation {
    Query,
    SetMinutes(u16),
    Clear,
    Enter,
}

/// Commands carried by the receiver's ESB PONG flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackerCommand {
    Shutdown,
    CalibrateZro,
    CalibrateAccel,
    Meow,
    Scan,
    MagClear,
    Reboot,
    Clear,
    DfuUf2,
    /// X, Y and Z sensitivity corrections in signed hundredths.
    SensSet([i16; 3]),
    SensReset,
    ResetZro,
    ResetAcc,
    ResetBat,
    Ping,
    ResetTcal,
    TcalAutoOn,
    TcalAutoOff,
    FusionReset,
    TcalBootOn,
    TcalBootOff,
    MagCal,
    MagOn,
    MagOff,
    TcalOn,
    TcalOff,
    TdmaOn,
    TdmaOff,
    /// Zero selects the built-in rate, otherwise 1 through 1000 TPS.
    TestOn {
        tps: u16,
    },
    TestOff,
    DfuBleOta,
    /// Axes X/Y/Z are 0/1/2. Zero revolutions selects the tracker default.
    SensAuto {
        axis: u8,
        revolutions: u16,
    },
    MagAutoOn,
    MagAutoOff,
    TcalHeatStart,
    Wom(WomOperation),
}

impl TrackerCommand {
    fn write_args(self, args: &mut [u8]) -> Result<u8, DecodeError> {
        Ok(match self {
            Self::Shutdown => 0x01,
            Self::CalibrateZro => 0x02,
            Self::CalibrateAccel => 0x03,
            Self::Meow => 0x04,
            Self::Scan => 0x05,
            Self::MagClear => 0x06,
            Self::Reboot => 0x07,
            Self::Clear => 0x08,
            Self::DfuUf2 => 0x09,
            // The receiver rejects PONG channel flags 0x0a/0x0b; use OP_TRACKER_CH_*.
            Self::SensSet(values) => {
                let (axes, _) = args.as_chunks_mut::<2>();
                for (axis, value) in axes.iter_mut().zip(values) {
                    *axis = value.to_le_bytes();
                }
                0x0c
            }
            Self::SensReset => 0x0d,
            Self::ResetZro => 0x0e,
            Self::ResetAcc => 0x0f,
            Self::ResetBat => 0x10,
            Self::Ping => 0x11,
            Self::ResetTcal => 0x12,
            Self::TcalAutoOn => 0x13,
            Self::TcalAutoOff => 0x14,
            Self::FusionReset => 0x15,
            Self::TcalBootOn => 0x16,
            Self::TcalBootOff => 0x17,
            Self::MagCal => 0x18,
            Self::MagOn => 0x19,
            Self::MagOff => 0x1a,
            Self::TcalOn => 0x1b,
            Self::TcalOff => 0x1c,
            Self::TdmaOn => 0x1d,
            Self::TdmaOff => 0x1e,
            Self::TestOn { tps } => {
                if tps > 1000 {
                    return Err(DecodeError("test mode rate exceeds 1000 TPS"));
                }
                args[..2].copy_from_slice(&tps.to_le_bytes());
                0x1f
            }
            Self::TestOff => 0x20,
            Self::DfuBleOta => 0x21,
            Self::SensAuto { axis, revolutions } => {
                if axis > 2 {
                    return Err(DecodeError("invalid sensitivity axis"));
                }
                args[0] = axis;
                args[1..3].copy_from_slice(&revolutions.to_le_bytes());
                0x24
            }
            Self::MagAutoOn => 0x25,
            Self::MagAutoOff => 0x26,
            Self::TcalHeatStart => 0x27,
            Self::Wom(operation) => {
                let value = match operation {
                    WomOperation::Query => 0,
                    WomOperation::SetMinutes(minutes @ 1..=35791) => minutes,
                    WomOperation::SetMinutes(_) => return Err(DecodeError("invalid WOM timeout")),
                    WomOperation::Clear => 0xffff,
                    WomOperation::Enter => 0xfffe,
                };
                args[..2].copy_from_slice(&value.to_le_bytes());
                OP_WOM
            }
        })
    }
}

/// Local receiver operations and targeted tracker commands share one envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidCommand {
    Nop,
    Pair {
        count: u8,
    },
    ExitPair,
    Clear,
    /// Numeric 48-bit device address, as displayed by the receiver's list command.
    Add {
        address: u64,
    },
    /// Removes the last paired device.
    Remove,
    List,
    ChannelSet(RfChannel),
    ChannelClear,
    RssiScan,
    Info,
    Uptime,
    /// Zero toggles detailed statistics instead of starting a timed interval.
    Stats {
        duration_seconds: u32,
    },
    ResetStats,
    CollectStart(TrackerSlot),
    CollectStop,
    Reboot,
    Dfu {
        ota: bool,
    },
    TrackerChannelAll(RfChannel),
    TrackerChannelClear,
    CollectBatchStart {
        rate_hz: u16,
    },
    CollectBatchStop,
    /// Mask bits 0..5 select sections. Chunk 255 requests all chunks.
    CollectMeta {
        tracker: TrackerSlot,
        mask: u8,
        chunk: u8,
    },
    Tracker {
        target: ReceiverTarget,
        command: TrackerCommand,
    },
}

impl HidCommand {
    /// Encodes a complete OUT report, without a platform HID report-ID prefix.
    ///
    /// # Errors
    /// Rejects sequence zero, invalid roster addresses, metadata masks, rates,
    /// sensitivity axes and WOM timeouts outside the receiver's command ranges.
    pub fn encode(self, seq: u8) -> Result<[u8; HID_REPORT_SIZE], DecodeError> {
        if seq == 0 {
            return Err(DecodeError(
                "HID command sequence zero is reserved for events",
            ));
        }
        let mut report = [0; HID_REPORT_SIZE];
        report[0] = RCV_HID_TYPE_CMD;
        report[1] = seq;
        let args = &mut report[4..RECORD_SIZE];
        report[2] = match self {
            Self::Nop => OP_NOP,
            Self::Pair { count } => {
                args[0] = count;
                OP_PAIR
            }
            Self::ExitPair => OP_EXIT_PAIR,
            Self::Clear => OP_CLEAR,
            Self::Add { address } => {
                if !(1..0xffff_ffff_ffff).contains(&address) {
                    return Err(DecodeError("invalid 48-bit tracker address"));
                }
                args[..6].copy_from_slice(&address.to_le_bytes()[..6]);
                OP_ADD
            }
            Self::Remove => OP_REMOVE,
            Self::List => OP_LIST,
            Self::ChannelSet(channel) => {
                args[0] = channel.get();
                OP_CHANNEL_SET
            }
            Self::ChannelClear => OP_CHANNEL_CLEAR,
            Self::RssiScan => OP_RSSI_SCAN,
            Self::Info => OP_INFO,
            Self::Uptime => OP_UPTIME,
            Self::Stats { duration_seconds } => {
                args[..4].copy_from_slice(&duration_seconds.to_le_bytes());
                OP_STATS
            }
            Self::ResetStats => OP_RESETSTATS,
            Self::CollectStart(tracker) => {
                args[0] = tracker.get();
                OP_COLLECT_START
            }
            Self::CollectStop => OP_COLLECT_STOP,
            Self::Reboot => OP_REBOOT,
            Self::Dfu { ota } => {
                args[0] = u8::from(ota);
                OP_DFU
            }
            Self::TrackerChannelAll(channel) => {
                args[0] = channel.get();
                OP_TRACKER_CH_ALL
            }
            Self::TrackerChannelClear => OP_TRACKER_CH_CLR,
            Self::CollectBatchStart { rate_hz } => {
                if rate_hz > 255 {
                    return Err(DecodeError("batch collection rate exceeds 255 Hz"));
                }
                args[..2].copy_from_slice(&rate_hz.to_le_bytes());
                OP_COLLECT_BATCH_START
            }
            Self::CollectBatchStop => OP_COLLECT_BATCH_STOP,
            Self::CollectMeta {
                tracker,
                mask,
                chunk,
            } => {
                if !(1..=0x3f).contains(&mask) {
                    return Err(DecodeError("invalid collection metadata mask"));
                }
                args[..3].copy_from_slice(&[tracker.get(), mask, chunk]);
                OP_COLLECT_META
            }
            Self::Tracker { target, command } => {
                args[0] = match target {
                    ReceiverTarget::Single(tracker) => tracker.get(),
                    ReceiverTarget::All => 0xff,
                };
                command.write_args(&mut args[1..])?
            }
        };
        Ok(report)
    }
}

/// A `Started` reply can be followed by more ACKs with the same sequence and opcode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidCmdStatus {
    Ok,
    InvalidArg,
    NoSpace,
    Busy,
    NotFound,
    NotSupported,
    Queued,
    Started,
    Unknown(u8),
}

impl From<u8> for HidCmdStatus {
    fn from(status: u8) -> Self {
        match status {
            0 => Self::Ok,
            1 => Self::InvalidArg,
            2 => Self::NoSpace,
            3 => Self::Busy,
            4 => Self::NotFound,
            5 => Self::NotSupported,
            6 => Self::Queued,
            7 => Self::Started,
            other => Self::Unknown(other),
        }
    }
}

/// Payloads are present only on the corresponding command and status combinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AckPayload {
    None,
    Added(TrackerSlot),
    Stats {
        enabled: bool,
    },
    /// With zero errno, value is minutes, zero for clear, or 0xfffe for entry admission.
    WomResult {
        tracker: TrackerSlot,
        value: u16,
        errno: u16,
        token: u16,
    },
    /// `NotFound` can carry partial success or an empty set of eligible trackers.
    WomSummary {
        token: u16,
        success_mask: u32,
        failure_mask: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidCmdAck {
    pub seq: u8,
    pub opcode: u8,
    pub status: HidCmdStatus,
    pub payload: AckPayload,
}

/// Decodes one ACK record, not a whole USB report containing multiple records.
///
/// # Errors
/// Rejects non-ACKs, events, wrong lengths and malformed command-specific payloads.
pub fn decode_ack(packet: &[u8]) -> Result<HidCmdAck, DecodeError> {
    if packet.len() != RECORD_SIZE || packet[0] != RCV_HID_TYPE_CMD_ACK || packet[1] == 0 {
        return Err(DecodeError("expected a 16-byte HID command ACK"));
    }
    let opcode = packet[2];
    let status = HidCmdStatus::from(packet[3]);
    let payload = match (opcode, status, packet[4]) {
        (OP_ADD, HidCmdStatus::Ok, slot) => AckPayload::Added(
            TrackerSlot::new(slot).ok_or(DecodeError("invalid added tracker slot"))?,
        ),
        (OP_STATS, HidCmdStatus::Ok, enabled @ 0..=1) => AckPayload::Stats {
            enabled: enabled != 0,
        },
        (OP_STATS, HidCmdStatus::Ok, _) => return Err(DecodeError("invalid stats flag")),
        (OP_WOM, HidCmdStatus::Started, 1) => AckPayload::WomResult {
            tracker: TrackerSlot::new(packet[5]).ok_or(DecodeError("invalid WOM tracker slot"))?,
            value: u16::from_le_bytes([packet[6], packet[7]]),
            errno: u16::from_le_bytes([packet[8], packet[9]]),
            token: u16::from_le_bytes([packet[10], packet[11]]),
        },
        (OP_WOM, HidCmdStatus::Ok | HidCmdStatus::NotFound, 2) => AckPayload::WomSummary {
            token: u16::from_le_bytes([packet[5], packet[6]]),
            success_mask: u32::from_le_bytes([packet[7], packet[8], packet[9], packet[10]]),
            failure_mask: u32::from_le_bytes([packet[11], packet[12], packet[13], packet[14]]),
        },
        (OP_WOM, HidCmdStatus::Unknown(_), _) => AckPayload::None,
        (OP_WOM, _, 1..) => return Err(DecodeError("invalid WOM ACK kind or status")),
        _ => AckPayload::None,
    };
    Ok(HidCmdAck {
        seq: packet[1],
        opcode,
        status,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_report(command: HidCommand, seq: u8, opcode: u8, args: &[u8]) {
        let mut expected = [0; 64];
        expected[..4].copy_from_slice(&[254, seq, opcode, 0]);
        expected[4..4 + args.len()].copy_from_slice(args);
        assert_eq!(command.encode(seq).unwrap(), expected, "{command:?}");
    }

    #[test]
    fn local_commands_match_receiver_dispatch_and_zero_pad_the_report() {
        use HidCommand::*;
        for (command, opcode) in [
            (ExitPair, 202),
            (Clear, 203),
            (Remove, 205),
            (List, 206),
            (ChannelClear, 208),
            (RssiScan, 209),
            (Info, 210),
            (Uptime, 211),
            (ResetStats, 213),
            (CollectStop, 215),
            (Reboot, 216),
            (TrackerChannelClear, 219),
            (Nop, 220),
            (CollectBatchStop, 222),
        ] {
            check_report(command, 1, opcode, &[]);
        }
        let tracker = TrackerSlot::new(15).unwrap();
        check_report(Pair { count: 3 }, 255, 201, &[3]);
        check_report(
            Add {
                address: 0x1234_5678_9abc,
            },
            7,
            204,
            &[0xbc, 0x9a, 0x78, 0x56, 0x34, 0x12],
        );
        check_report(ChannelSet(RfChannel::new(0).unwrap()), 4, 207, &[0]);
        check_report(ChannelSet(RfChannel::new(71).unwrap()), 4, 207, &[71]);
        check_report(
            Stats {
                duration_seconds: 0x1234_5678,
            },
            1,
            212,
            &[0x78, 0x56, 0x34, 0x12],
        );
        check_report(CollectStart(tracker), 17, 214, &[15]);
        check_report(Dfu { ota: false }, 1, 217, &[0]);
        check_report(Dfu { ota: true }, 2, 217, &[1]);
        check_report(
            TrackerChannelAll(RfChannel::new(100).unwrap()),
            1,
            218,
            &[100],
        );
        check_report(CollectBatchStart { rate_hz: 255 }, 1, 221, &[255, 0]);
        check_report(
            CollectMeta {
                tracker,
                mask: 0x3f,
                chunk: 255,
            },
            1,
            223,
            &[15, 0x3f, 255],
        );
    }

    #[test]
    fn receiver_rejects_reserved_or_out_of_range_arguments() {
        assert!(HidCommand::Nop.encode(0).is_err());
        for address in [0, 0xffff_ffff_ffff, 0x1_0000_0000_0001] {
            assert!(HidCommand::Add { address }.encode(1).is_err());
        }
        for channel in [101, 128, 255] {
            assert!(RfChannel::new(channel).is_none());
        }
        for id in [16, 254, 255] {
            assert!(TrackerSlot::new(id).is_none());
            assert!(ReceiverTarget::single(id).is_none());
        }
        assert!(
            HidCommand::CollectBatchStart { rate_hz: 256 }
                .encode(1)
                .is_err()
        );
        for mask in [0, 0x40, 0x81] {
            let command = HidCommand::CollectMeta {
                tracker: TrackerSlot::new(0).unwrap(),
                mask,
                chunk: 0,
            };
            assert!(command.encode(1).is_err());
        }
    }

    fn all(command: TrackerCommand) -> HidCommand {
        HidCommand::Tracker {
            target: ReceiverTarget::All,
            command,
        }
    }

    #[test]
    fn remote_flags_use_pong_opcodes_and_an_explicit_target() {
        use TrackerCommand::*;
        for (command, opcode) in [
            (Shutdown, 0x01),
            (CalibrateZro, 0x02),
            (CalibrateAccel, 0x03),
            (Meow, 0x04),
            (Scan, 0x05),
            (MagClear, 0x06),
            (Reboot, 0x07),
            (Clear, 0x08),
            (DfuUf2, 0x09),
            (SensReset, 0x0d),
            (ResetZro, 0x0e),
            (ResetAcc, 0x0f),
            (ResetBat, 0x10),
            (Ping, 0x11),
            (ResetTcal, 0x12),
            (TcalAutoOn, 0x13),
            (TcalAutoOff, 0x14),
            (FusionReset, 0x15),
            (TcalBootOn, 0x16),
            (TcalBootOff, 0x17),
            (MagCal, 0x18),
            (MagOn, 0x19),
            (MagOff, 0x1a),
            (TcalOn, 0x1b),
            (TcalOff, 0x1c),
            (TdmaOn, 0x1d),
            (TdmaOff, 0x1e),
            (TestOff, 0x20),
            (DfuBleOta, 0x21),
            (MagAutoOn, 0x25),
            (MagAutoOff, 0x26),
            (TcalHeatStart, 0x27),
        ] {
            check_report(all(command), 77, opcode, &[0xff]);
        }
        let single = HidCommand::Tracker {
            target: ReceiverTarget::single(0).unwrap(),
            command: Ping,
        };
        check_report(single, 2, 0x11, &[0]);
    }

    #[test]
    fn remote_parameters_follow_the_target_in_little_endian() {
        use TrackerCommand::*;
        let command = HidCommand::Tracker {
            target: ReceiverTarget::single(15).unwrap(),
            command: SensSet([-2, 0x1234, i16::MIN]),
        };
        check_report(command, 5, 0x0c, &[15, 0xfe, 0xff, 0x34, 0x12, 0, 0x80]);
        check_report(
            all(SensAuto {
                axis: 2,
                revolutions: 0x1234,
            }),
            9,
            0x24,
            &[255, 2, 0x34, 0x12],
        );
        check_report(all(TestOn { tps: 0 }), 3, 0x1f, &[255, 0, 0]);
        check_report(all(TestOn { tps: 1000 }), 3, 0x1f, &[255, 0xe8, 3]);
        assert!(all(TestOn { tps: 1001 }).encode(3).is_err());
        assert!(
            all(SensAuto {
                axis: 3,
                revolutions: 0
            })
            .encode(3)
            .is_err()
        );
    }

    #[test]
    fn wom_operations_keep_reserved_values_distinct_from_timeouts() {
        use WomOperation::*;
        for (operation, bytes) in [
            (Query, [0, 0]),
            (SetMinutes(1), [1, 0]),
            (SetMinutes(35791), [0xcf, 0x8b]),
            (Clear, [0xff, 0xff]),
            (Enter, [0xfe, 0xff]),
        ] {
            check_report(
                all(TrackerCommand::Wom(operation)),
                8,
                0x28,
                &[255, bytes[0], bytes[1]],
            );
        }
        for minutes in [0, 35792, 0xfffe, 0xffff] {
            assert!(
                all(TrackerCommand::Wom(SetMinutes(minutes)))
                    .encode(8)
                    .is_err()
            );
        }
    }

    #[test]
    fn ack_requires_one_non_event_record_and_preserves_unknown_status() {
        let mut packet = [0; 16];
        packet[..4].copy_from_slice(&[251, 255, 220, 0]);
        for (wire, status) in [
            (0, HidCmdStatus::Ok),
            (1, HidCmdStatus::InvalidArg),
            (2, HidCmdStatus::NoSpace),
            (3, HidCmdStatus::Busy),
            (4, HidCmdStatus::NotFound),
            (5, HidCmdStatus::NotSupported),
            (6, HidCmdStatus::Queued),
            (7, HidCmdStatus::Started),
            (0xac, HidCmdStatus::Unknown(0xac)),
        ] {
            packet[3] = wire;
            let ack = decode_ack(&packet).unwrap();
            assert_eq!((ack.seq, ack.opcode, ack.status), (255, 220, status));
        }
        assert!(decode_ack(&packet[..15]).is_err());
        assert!(decode_ack(&packet.repeat(4)).is_err());
        packet[0] = 254;
        assert!(decode_ack(&packet).is_err());
        for opcode in [225, 226, 220] {
            packet[..3].copy_from_slice(&[251, 0, opcode]);
            assert!(decode_ack(&packet).is_err());
        }
    }

    #[test]
    fn add_and_stats_payloads_are_valid_only_on_success() {
        let mut packet = [0; 16];
        packet[..5].copy_from_slice(&[251, 9, 204, 0, 15]);
        assert_eq!(
            decode_ack(&packet).unwrap().payload,
            AckPayload::Added(TrackerSlot::new(15).unwrap())
        );
        packet[4] = 16;
        assert!(decode_ack(&packet).is_err());
        packet[3] = 2;
        assert_eq!(decode_ack(&packet).unwrap().payload, AckPayload::None);
        for enabled in [0, 1] {
            packet[2..5].copy_from_slice(&[212, 0, enabled]);
            assert_eq!(
                decode_ack(&packet).unwrap().payload,
                AckPayload::Stats {
                    enabled: enabled == 1
                }
            );
        }
        packet[4] = 2;
        assert!(decode_ack(&packet).is_err());
        packet[3] = 5;
        assert_eq!(decode_ack(&packet).unwrap().payload, AckPayload::None);
    }

    #[test]
    fn wom_stream_distinguishes_admission_results_and_partial_failure() {
        let mut packet = [251, 42, 0x28, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(decode_ack(&packet).unwrap().payload, AckPayload::None);
        packet[4..12].copy_from_slice(&[1, 9, 0x34, 0x12, 0, 0, 0xcd, 0xab]);
        assert_eq!(
            decode_ack(&packet).unwrap().payload,
            AckPayload::WomResult {
                tracker: TrackerSlot::new(9).unwrap(),
                value: 0x1234,
                errno: 0,
                token: 0xabcd,
            }
        );
        packet[5..10].copy_from_slice(&[1, 0, 0, 0x6e, 0]);
        assert_eq!(
            decode_ack(&packet).unwrap().payload,
            AckPayload::WomResult {
                tracker: TrackerSlot::new(1).unwrap(),
                value: 0,
                errno: 110,
                token: 0xabcd,
            }
        );
        packet[3..15].copy_from_slice(&[4, 2, 0xcd, 0xab, 0, 2, 0, 0, 2, 0, 0, 0]);
        assert_eq!(
            decode_ack(&packet).unwrap(),
            HidCmdAck {
                seq: 42,
                opcode: 0x28,
                status: HidCmdStatus::NotFound,
                payload: AckPayload::WomSummary {
                    token: 0xabcd,
                    success_mask: 0x200,
                    failure_mask: 2
                },
            }
        );
        packet[3] = 0;
        packet[11] = 0;
        assert!(matches!(
            decode_ack(&packet).unwrap().payload,
            AckPayload::WomSummary {
                failure_mask: 0,
                ..
            }
        ));
    }

    #[test]
    fn wom_rejects_unknown_record_kinds_and_invalid_slots() {
        let mut packet = [251, 1, 0x28, 7, 1, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(decode_ack(&packet).is_err());
        packet[4] = 2;
        assert!(decode_ack(&packet).is_err());
        packet[4] = 3;
        assert!(decode_ack(&packet).is_err());
    }
}
