//! SlimeNRF OTA on the unnumbered HID interface. F1 replies go to `hid::FirmwareInfoAssembler`.
//! The receiver adds the BEGIN CRC8 and negotiates per-packet DATA CRC32 on ESB only.

use crate::DecodeError;
use crate::hid::{Command, HID_REPORT_SIZE, RECEIVER_OTA_ID};
use crate::hid_cmd::TrackerSlot;

pub const OTA_DATA_MAX_PAYLOAD: usize = HID_REPORT_SIZE - 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtaTarget {
    Receiver,
    Tracker(TrackerSlot),
    /// DATA feeds the shared ring; ABORT cancels all participating trackers.
    AllTrackers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtaCommand<'a> {
    QueryInfo,
    /// Send identical image metadata to each tracker before sending any DATA.
    /// MCUboot uses base 0. Receiver bootloader images select their region by
    /// flash base, not by a flag. nRF5 OpenDFU receivers reject self-OTA.
    Begin {
        image_size: u32,
        image_crc32: u32,
        board_target: &'a str,
        flash_base: u32,
    },
    /// Zero-based sequence. Only the final chunk may be shorter than 60 bytes.
    Data {
        seq: u16,
        payload: &'a [u8],
    },
    Verify,
    Activate,
    Abort,
}

impl OtaCommand<'_> {
    /// Encodes one USB payload without a report ID. The board field includes its NUL.
    pub fn encode(self, target: OtaTarget) -> Result<[u8; HID_REPORT_SIZE], DecodeError> {
        let target = match target {
            OtaTarget::Receiver => RECEIVER_OTA_ID,
            OtaTarget::Tracker(slot) => slot.get(),
            OtaTarget::AllTrackers if matches!(self, Self::Data { .. } | Self::Abort) => 0xff,
            OtaTarget::AllTrackers => return Err(DecodeError("OTA command needs a single target")),
        };
        let mut report = [0; HID_REPORT_SIZE];
        report[1] = target;
        report[0] = match self {
            Self::QueryInfo => return Ok(Command::QueryFirmwareInfo { target }.encode()),
            Self::Begin {
                image_size,
                image_crc32,
                board_target,
                flash_base,
            } => {
                let packets = u16::try_from(image_size.div_ceil(OTA_DATA_MAX_PAYLOAD as u32))
                    .map_err(|_| DecodeError("too many OTA image packets"))?;
                if packets == 0 {
                    return Err(DecodeError("empty OTA image"));
                }
                if !(1..48).contains(&board_target.len())
                    || !board_target.bytes().all(|b| b.is_ascii_graphic())
                {
                    return Err(DecodeError("invalid OTA board target"));
                }
                if !flash_base.is_multiple_of(4096) {
                    return Err(DecodeError("unaligned OTA flash base"));
                }
                let page = u16::try_from(flash_base >> 12)
                    .map_err(|_| DecodeError("OTA flash base out of range"))?;
                report[2..6].copy_from_slice(&image_size.to_le_bytes());
                report[6..10].copy_from_slice(&image_crc32.to_le_bytes());
                report[10..12].copy_from_slice(&packets.to_be_bytes());
                report[12] = 1;
                report[13..13 + board_target.len()].copy_from_slice(board_target.as_bytes());
                report[61..63].copy_from_slice(&page.to_be_bytes());
                0xf2
            }
            Self::Data { seq, payload } => {
                if seq == u16::MAX || !(1..=OTA_DATA_MAX_PAYLOAD).contains(&payload.len()) {
                    return Err(DecodeError("invalid OTA data sequence or payload length"));
                }
                report[2..4].copy_from_slice(&seq.to_be_bytes());
                report[4..4 + payload.len()].copy_from_slice(payload);
                0xf3
            }
            Self::Verify => 0xf5,
            Self::Activate => 0xf6,
            Self::Abort => 0xf7,
        };
        Ok(report)
    }
}

/// IEEE CRC32 for BEGIN, over the image without HID headers or final chunk padding.
#[must_use]
pub fn image_crc32(image: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in image {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 == 0 { 0 } else { 0xedb8_8320 };
        }
    }
    !crc
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtaStatusCode {
    Idle,
    Ready,
    Receiving,
    VerifyOk,
    VerifyFail,
    Activating,
    Complete,
    Error,
    BoardMismatch,
    FlashError,
    SizeError,
    SeqError,
    Timeout,
    Unknown(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtaBeginDetail {
    None,
    DirectRequired,
    Busy,
    Unknown(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtaStatus {
    pub target_id: u8,
    pub code: OtaStatusCode,
    pub next_seq: u16,
    pub bytes_written: u32,
    /// HID byte 9 is ring occupancy. ESB's DATA_CRC32 capability is not forwarded.
    pub ring_count: u8,
    pub target_count: u8,
    pub begin_detail: OtaBeginDetail,
    pub reserved: [u8; 4],
}

impl OtaStatus {
    pub fn decode(packet: &[u8]) -> Result<Self, DecodeError> {
        let packet: &[u8; 16] = packet
            .try_into()
            .map_err(|_| DecodeError("invalid OTA status length"))?;
        if packet[0] != 0xf4 {
            return Err(DecodeError("expected OTA status"));
        }
        Ok(Self {
            target_id: packet[1],
            code: match packet[2] {
                0x00 => OtaStatusCode::Idle,
                0x01 => OtaStatusCode::Ready,
                0x02 => OtaStatusCode::Receiving,
                0x03 => OtaStatusCode::VerifyOk,
                0x04 => OtaStatusCode::VerifyFail,
                0x05 => OtaStatusCode::Activating,
                0x06 => OtaStatusCode::Complete,
                0x10 => OtaStatusCode::Error,
                0x11 => OtaStatusCode::BoardMismatch,
                0x12 => OtaStatusCode::FlashError,
                0x13 => OtaStatusCode::SizeError,
                0x14 => OtaStatusCode::SeqError,
                0x15 => OtaStatusCode::Timeout,
                other => OtaStatusCode::Unknown(other),
            },
            next_seq: u16::from_be_bytes([packet[3], packet[4]]),
            bytes_written: u32::from_le_bytes([packet[5], packet[6], packet[7], packet[8]]),
            ring_count: packet[9],
            target_count: packet[10],
            begin_detail: match packet[11] {
                0 => OtaBeginDetail::None,
                1 => OtaBeginDetail::DirectRequired,
                2 => OtaBeginDetail::Busy,
                other => OtaBeginDetail::Unknown(other),
            },
            reserved: [packet[12], packet[13], packet[14], packet[15]],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use OtaTarget::{AllTrackers, Receiver, Tracker};

    fn begin(image_size: u32, board_target: &str, flash_base: u32) -> OtaCommand<'_> {
        OtaCommand::Begin {
            image_size,
            image_crc32: 0xcbf4_3926,
            board_target,
            flash_base,
        }
    }

    #[test]
    fn control_reports_are_addressed_individually_except_abort() {
        let tracker = Tracker(TrackerSlot::new(15).unwrap());
        for (command, opcode) in [
            (OtaCommand::QueryInfo, 0xf0),
            (OtaCommand::Verify, 0xf5),
            (OtaCommand::Activate, 0xf6),
            (OtaCommand::Abort, 0xf7),
        ] {
            for (target, id) in [(Receiver, 0xfe), (tracker, 15), (AllTrackers, 0xff)] {
                if target == AllTrackers && opcode != 0xf7 {
                    assert!(command.encode(target).is_err());
                    continue;
                }
                let mut expected = [0; 64];
                expected[..2].copy_from_slice(&[opcode, id]);
                assert_eq!(command.encode(target).unwrap(), expected);
            }
        }
        assert!(begin(60, "board", 0).encode(AllTrackers).is_err());
    }

    #[test]
    fn begin_has_no_esb_crc_or_bootloader_flag() {
        assert_eq!(image_crc32(b"123456789"), 0xcbf4_3926);
        let mut expected = [0; 64];
        expected[..13].copy_from_slice(&[0xf2, 0xfe, 9, 0, 0, 0, 0x26, 0x39, 0xf4, 0xcb, 0, 1, 1]);
        expected[13..30].copy_from_slice(b"xiao_ble/nrf52840");
        for page in [0, 0x74, 0xf4] {
            expected[62] = page;
            let cmd = begin(9, "xiao_ble/nrf52840", u32::from(page) << 12);
            assert_eq!(cmd.encode(Receiver).unwrap(), expected);
        }
    }

    #[test]
    fn begin_checks_packet_count_board_terminator_and_page_range() {
        let max_size = 60 * u32::from(u16::MAX);
        let tracker = Tracker(TrackerSlot::new(0).unwrap());
        let board = "a".repeat(47);
        let packet = begin(max_size, &board, 0x0fff_f000)
            .encode(tracker)
            .unwrap();
        assert_eq!(&packet[10..13], &[0xff, 0xff, 1]);
        assert_eq!(&packet[13..60], &[b'a'; 47]);
        assert_eq!(&packet[60..], &[0, 0xff, 0xff, 0]);
        let packet = begin(0x010203, "b", 0x0123_4000).encode(tracker).unwrap();
        assert_eq!(&packet[..6], &[0xf2, 0, 3, 2, 1, 0]);
        assert_eq!(&packet[10..12], &[0x04, 0x4d]);
        assert_eq!(&packet[61..], &[0x12, 0x34, 0]);
        for size in [0, max_size + 1, u32::MAX] {
            assert!(begin(size, "b", 0).encode(Receiver).is_err());
        }
        for name in ["", "a\0b", "two words", "é", &"x".repeat(48)] {
            assert!(begin(1, name, 0).encode(Receiver).is_err());
        }
        for base in [1, 0x1001, 0x1000_0000] {
            assert!(begin(1, "b", base).encode(Receiver).is_err());
        }
    }

    #[test]
    fn data_uses_all_sixty_bytes_and_pads_only_the_tail() {
        let full = OtaCommand::Data {
            seq: 0x1234,
            payload: &[0xa5; 60],
        };
        let tracker = Tracker(TrackerSlot::new(3).unwrap());
        for (target, id) in [(Receiver, 0xfe), (tracker, 3), (AllTrackers, 0xff)] {
            let packet = full.encode(target).unwrap();
            assert_eq!(&packet[..4], &[0xf3, id, 0x12, 0x34]);
            assert_eq!(&packet[4..], &[0xa5; 60]);
        }
        let data = |seq, payload| OtaCommand::Data { seq, payload }.encode(Receiver);
        let packet = data(0xfffe, &[0x52]).unwrap();
        assert_eq!(&packet[..5], &[0xf3, 0xfe, 0xff, 0xfe, 0x52]);
        assert_eq!(&packet[5..], &[0; 59]);
        assert!(data(0, &[]).is_err());
        assert!(data(0, &[1; 61]).is_err());
        assert!(data(0xffff, &[1]).is_err());
    }

    #[test]
    fn relay_status_uses_ring_count_not_radio_capabilities() {
        let packet = [
            0xf4, 3, 2, 0x12, 0x34, 0x78, 0x56, 0x34, 0x12, 73, 4, 0, 0, 0, 0, 0,
        ];
        assert_eq!(
            OtaStatus::decode(&packet).unwrap(),
            OtaStatus {
                target_id: 3,
                code: OtaStatusCode::Receiving,
                next_seq: 0x1234,
                bytes_written: 0x1234_5678,
                ring_count: 73,
                target_count: 4,
                begin_detail: OtaBeginDetail::None,
                reserved: [0; 4],
            }
        );
        assert!(OtaStatus::decode(&packet[..15]).is_err());
        assert!(OtaStatus::decode(&[0xf4; 17]).is_err());
        assert!(OtaStatus::decode(&[0xf1; 16]).is_err());
    }

    #[test]
    fn begin_details_are_independent_of_status_and_preserve_unknowns() {
        let mut packet = [0xf4, 0xfe, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0];
        let status = OtaStatus::decode(&packet).unwrap();
        assert_eq!(status.target_id, RECEIVER_OTA_ID);
        assert_eq!(status.code, OtaStatusCode::Error);
        assert_eq!(status.begin_detail, OtaBeginDetail::Busy);
        packet[1] = 7;
        packet[2] = 0;
        packet[11] = 1;
        let status = OtaStatus::decode(&packet).unwrap();
        assert_eq!(status.code, OtaStatusCode::Idle);
        assert_eq!(status.begin_detail, OtaBeginDetail::DirectRequired);
        packet[2] = 0x87;
        packet[11..].copy_from_slice(&[3, 1, 2, 3, 4]);
        let status = OtaStatus::decode(&packet).unwrap();
        assert_eq!(status.code, OtaStatusCode::Unknown(0x87));
        assert_eq!(status.begin_detail, OtaBeginDetail::Unknown(3));
        assert_eq!(status.reserved, [1, 2, 3, 4]);
    }
}
