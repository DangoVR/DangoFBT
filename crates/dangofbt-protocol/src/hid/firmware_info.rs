use super::{LEGACY_PACKET_SIZE, read_u32};

pub const RECEIVER_OTA_ID: u8 = 0xFE;
const CHUNK_SIZE: usize = LEGACY_PACKET_SIZE - 3;
const UF2: u8 = 1;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FirmwareInfo {
    pub firmware_version: String,
    pub firmware_date: String,
    pub build_time: String,
    pub firmware_size: u32,
    pub bootloader_type: u8,
    pub bootloader_version: Option<[u8; 3]>,
    pub ota_protocol_version: u8,
    pub board_target: String,
    pub flash_base: u32,
}

#[derive(Debug)]
pub struct FirmwareInfoAssembler {
    frame: [u8; 2 + 6 * CHUNK_SIZE],
    received: u8,
}

impl FirmwareInfoAssembler {
    #[must_use]
    pub fn new(target: u8) -> Self {
        let mut frame = [0; 2 + 6 * CHUNK_SIZE];
        frame[..2].copy_from_slice(&[0x22, target]);
        Self { frame, received: 0 }
    }

    pub fn push(&mut self, packet: &[u8]) -> bool {
        if packet.len() == LEGACY_PACKET_SIZE
            && packet[0] == 0xF1
            && packet[1] == self.frame[1]
            && packet[2] < 6
        {
            let bit = 1 << packet[2];
            if self.received & bit == 0 {
                let start = 2 + usize::from(packet[2]) * CHUNK_SIZE;
                self.frame[start..start + CHUNK_SIZE].copy_from_slice(&packet[3..]);
                self.received |= bit;
            }
        }
        self.received == 0b11_1111
    }

    #[must_use]
    pub fn has_base(&self) -> bool {
        self.received & 0b1_1111 == 0b1_1111
    }

    #[must_use]
    pub fn finish(&self) -> Option<FirmwareInfo> {
        let data = &self.frame;
        if !self.has_base() || crc8_ccitt(&data[..65]) != data[65] {
            return None;
        }
        let dt = u32::from_be_bytes([data[5], data[6], data[7], data[8]]);
        let year = 2020 + (dt >> 25);
        let month = (dt >> 21) & 15;
        let day = (dt >> 16) & 31;
        let hour = (dt >> 11) & 31;
        let minute = (dt >> 5) & 63;
        let second = (dt & 31) * 2;
        let days = match month {
            2 if year.is_multiple_of(4) && !year.is_multiple_of(100) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        if !(1..=days).contains(&day) || hour >= 24 || minute >= 60 || second >= 60 {
            return None;
        }
        let target = str::from_utf8(data[15..63].split(|&byte| byte == 0).next()?).ok()?;
        let firmware_size = read_u32(&data[9..13]);
        if target.is_empty() || !target.bytes().all(|b| b.is_ascii_graphic()) || firmware_size == 0
        {
            return None;
        }
        let [major, minor, patch] = [data[2], data[3], data[4]];
        Some(FirmwareInfo {
            firmware_version: format!("{major}.{minor}.{patch}"),
            firmware_date: format!("{year:04}-{month:02}-{day:02}"),
            build_time: format!("{hour:02}:{minute:02}:{second:02}"),
            firmware_size,
            bootloader_type: data[13],
            bootloader_version: if data[13] == UF2 {
                uf2_version(&data[67..71])
            } else {
                None
            },
            ota_protocol_version: data[14],
            board_target: target.to_owned(),
            flash_base: u32::from(u16::from_be_bytes([data[63], data[64]])) << 12,
        })
    }
}

pub(super) fn uf2_version(bytes: &[u8]) -> Option<[u8; 3]> {
    let [0xB1, major, minor, patch] = bytes else {
        return None;
    };
    let version = [*major, *minor, *patch];
    (version != [0; 3]).then_some(version)
}

fn crc8_ccitt(bytes: &[u8]) -> u8 {
    let mut crc = 0_u8;
    for byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 7
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::Command;

    const REPORTS: [[u8; 16]; 6] = [
        *b"\xf1\x03\x00\x01\x04\x09\x08\x5d\xbf\x7d\x45\x23\x05\x00\x01\x01",
        *b"\xf1\x03\x01xiao_ble/nrf5",
        *b"\xf1\x03\x022840\0\0\0\0\0\0\0\0\0",
        *b"\xf1\x03\x03\0\0\0\0\0\0\0\0\0\0\0\0\0",
        *b"\xf1\x03\x04\0\0\0\0\0\0\0\0\0\0\x27\x96\0",
        *b"\xf1\x03\x05\xb1\x00\x0b\x01\0\0\0\0\0\0\0\0\0",
    ];

    #[test]
    fn queries_only_the_selected_device() {
        for target in [3, RECEIVER_OTA_ID] {
            let report = Command::QueryFirmwareInfo { target }.encode();
            assert_eq!(report[..3], [0, 0xF0, target]);
            assert!(report[3..].iter().all(|&b| b == 0));
        }
    }

    #[test]
    fn assembles_out_of_order_without_mixing_targets_or_overwriting_duplicates() {
        let mut assembler = FirmwareInfoAssembler::new(3);
        for index in [5, 4, 0, 3, 1] {
            assert!(!assembler.push(&REPORTS[index]));
        }
        let mut duplicate = REPORTS[0];
        duplicate[4] ^= 1;
        assert!(!assembler.push(&duplicate));
        let mut other = REPORTS[2];
        other[1] = RECEIVER_OTA_ID;
        assert!(!assembler.push(&other));
        assert!(!assembler.push(&REPORTS[2][..15]));
        assert!(!assembler.has_base());
        assert!(assembler.finish().is_none());
        assert!(assembler.push(&REPORTS[2]));
        assert_eq!(
            assembler.finish().unwrap(),
            FirmwareInfo {
                firmware_version: "1.4.9".into(),
                firmware_date: "2024-02-29".into(),
                build_time: "23:59:58".into(),
                firmware_size: 0x52345,
                bootloader_type: 1,
                bootloader_version: Some([0, 11, 1]),
                ota_protocol_version: 1,
                board_target: "xiao_ble/nrf52840".into(),
                flash_base: 0x27000,
            }
        );
    }

    #[test]
    fn old_or_missing_sixth_report_does_not_imply_a_version() {
        let mut assembler = FirmwareInfoAssembler::new(3);
        for packet in &REPORTS[..5] {
            assert!(!assembler.push(packet));
        }
        assert!(assembler.has_base());
        let info = assembler.finish().unwrap();
        assert_eq!(info.bootloader_version, None);
        let mut empty = REPORTS[5];
        empty[3..].fill(0);
        assert!(assembler.push(&empty));
        assert_eq!(assembler.finish(), Some(info));
    }

    #[test]
    fn rejects_damaged_payload_and_relabelled_device() {
        for target in [3, RECEIVER_OTA_ID] {
            let mut assembler = FirmwareInfoAssembler::new(target);
            let mut reports = REPORTS;
            if target == 3 {
                reports[2][3] ^= 1;
            }
            for mut packet in reports {
                packet[1] = target;
                assembler.push(&packet);
            }
            assert!(assembler.finish().is_none());
        }
    }

    #[test]
    fn validates_calendar_and_time_but_preserves_unknown_bootloaders() {
        let mut assembler = FirmwareInfoAssembler::new(3);
        for packet in REPORTS {
            assembler.push(&packet);
        }
        let data = &mut assembler.frame;
        data[13] = 99;
        data[65] = crc8_ccitt(&data[..65]);
        let info = assembler.finish().unwrap();
        assert_eq!(info.bootloader_type, 99);
        assert_eq!(info.bootloader_version, None);
        for (index, invalid) in [(5, 10), (7, 0xc0), (8, 0x7f)] {
            let data = &mut assembler.frame;
            let old = std::mem::replace(&mut data[index], invalid);
            data[65] = crc8_ccitt(&data[..65]);
            assert!(assembler.finish().is_none());
            assembler.frame[index] = old;
        }
    }
}
