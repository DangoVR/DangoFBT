use std::collections::VecDeque;

use super::*;

#[derive(Default)]
struct Wire {
    replies: VecDeque<u8>,
    writes: Vec<Vec<u8>>,
    fail_execute: bool,
}

impl Wire {
    fn reply(&mut self, opcode: u8, payload: &[u8]) {
        self.replies.extend([0x60, opcode, 1]);
        for &byte in payload {
            match byte {
                END => self.replies.extend([ESC, 0xdc]),
                ESC => self.replies.extend([ESC, 0xdd]),
                _ => self.replies.push_back(byte),
            }
        }
        self.replies.push_back(END);
    }

    fn select(&mut self, max: u32, prefix: &[u8]) {
        let size = (prefix.len() as u32).to_le_bytes();
        self.reply(
            SELECT,
            &[
                max.to_le_bytes(),
                size,
                crc32fast::hash(prefix).to_le_bytes(),
            ]
            .concat(),
        );
    }

    fn crc(&mut self, offset: u32, crc: u32) {
        self.reply(CRC, &[offset.to_le_bytes(), crc.to_le_bytes()].concat());
    }
}

impl Read for Wire {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.replies.read(&mut buf[..1])
    }
}

impl Write for Wire {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.fail_execute && buf[0] == EXECUTE {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.writes.push(buf.to_vec());
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        panic!("native flush may hang during activation")
    }
}

impl Transport for Wire {
    fn timeout(&mut self, timeout: Duration) -> io::Result<()> {
        assert!(matches!(timeout, READ_TIMEOUT | WRITE_TIMEOUT));
        Ok(())
    }
}

#[test]
fn slip_encodes_and_decodes_fragmented_special_bytes() {
    let mut wire = Wire::default();
    wire.replies
        .extend([0xc0, 0x60, 9, 1, 0xdb, 0xdc, 0xdb, 0xdd, 0xc0]);
    let cancel = AtomicBool::new(false);
    let mut session = Session::new(wire, &cancel);
    assert_eq!(session.request(PING, &[0xc0, 0xdb]).unwrap(), [0xc0, 0xdb]);
    assert_eq!(session.io.writes[0], [9, 0xdb, 0xdc, 0xdb, 0xdd, 0xc0]);
    session.io.replies.extend([0x60, 9, 1, 0xdb, 0xc0]);
    assert!(matches!(
        session.request(PING, &[1]),
        Err(Error::Protocol(_))
    ));
}

#[test]
fn negotiated_mtu_bounds_writes_and_crc32_covers_all_objects() {
    let mut wire = Wire::default();
    wire.reply(PING, &[1]);
    wire.reply(SET_PRN, &[]);
    wire.reply(MTU, &[9, 0]);
    wire.select(512, &[]);
    wire.reply(CREATE, &[]);
    wire.crc(2, crc32fast::hash(&[END, ESC]));
    wire.reply(EXECUTE, &[]);
    wire.select(5, &[]);
    wire.reply(CREATE, &[]);
    wire.crc(5, crc32fast::hash(b"12345"));
    wire.reply(EXECUTE, &[]);
    wire.reply(CREATE, &[]);
    wire.crc(9, 0xcbf4_3926);
    wire.reply(EXECUTE, &[]);
    let cancel = AtomicBool::new(false);
    let mut session = Session::new(wire, &cancel);
    session.connect().unwrap();
    session.init(&[END, ESC]).unwrap();
    let mut offsets = Vec::new();
    assert_eq!(
        session.firmware(b"123456789", |n| offsets.push(n)).unwrap(),
        FirmwareJobState::Complete
    );
    assert_eq!(offsets, [5, 9]);
    let packets = &session.io.writes;
    assert_eq!(packets[0], [9, 1, END]);
    assert_eq!(packets[1], [2, 0, 0, END]);
    assert_eq!(packets[3], [6, 1, END]);
    assert_eq!(packets[8], [6, 2, END]);
    assert_eq!(packets[9], [1, 2, 5, 0, 0, 0, END]);
    assert_eq!(packets[10], [8, b'1', b'2', b'3', END]);
    assert_eq!(packets[11], [8, b'4', b'5', END]);
    assert_eq!(packets[14], [1, 2, 4, 0, 0, 0, END]);
    assert!(session.io.replies.is_empty());
}

#[test]
fn failed_crc_or_offset_and_cancellation_never_execute() {
    for (offset, crc, cancelled) in [
        (9, 0, false),
        (8, 0xcbf4_3926, false),
        (9, 0xcbf4_3926, true),
    ] {
        let mut wire = Wire::default();
        wire.select(32, &[]);
        wire.reply(CREATE, &[]);
        wire.crc(offset, crc);
        let cancel = AtomicBool::new(false);
        let mut session = Session::new(wire, &cancel);
        let error = session
            .firmware(b"123456789", |_| cancel.store(true, Ordering::Release))
            .unwrap_err();
        assert_eq!(matches!(error, Error::Cancelled), cancelled);
        assert_eq!(session.io.writes.last().unwrap(), &[CRC, END]);
    }
}

#[test]
fn resume_rewrites_only_uncommitted_bytes_after_prefix_check() {
    let mut wire = Wire::default();
    wire.select(5, b"12345xx");
    wire.reply(CREATE, &[]);
    wire.crc(5, crc32fast::hash(b"12345"));
    wire.crc(9, 0xcbf4_3926);
    wire.reply(EXECUTE, &[]);
    let cancel = AtomicBool::new(false);
    let mut session = Session::new(wire, &cancel);
    session.firmware(b"123456789", |_| {}).unwrap();
    assert_eq!(session.io.writes[2], [CRC, END]);
    assert_eq!(session.io.writes[3], [WRITE, b'6', b'7', b'8', b'9', END]);

    let mut wire = Wire::default();
    wire.select(5, b"1234x");
    let mut session = Session::new(wire, &cancel);
    assert!(matches!(
        session.firmware(b"123456789", |_| {}),
        Err(Error::Protocol(_))
    ));
    assert_eq!(session.io.writes, [[SELECT, DATA, END]]);
}

#[test]
fn disconnect_only_counts_as_unconfirmed_after_successful_final_execute_write() {
    for fail_execute in [true, false] {
        let mut wire = Wire {
            fail_execute,
            ..Wire::default()
        };
        wire.select(32, b"123456789");
        wire.crc(9, 0xcbf4_3926);
        let cancel = AtomicBool::new(false);
        let mut session = Session::new(wire, &cancel);
        let result = session.firmware(b"123456789", |_| {});
        if fail_execute {
            assert!(matches!(result, Err(Error::Io(_))));
        } else {
            assert_eq!(result.unwrap(), FirmwareJobState::ActivationUnconfirmed);
        }
        assert!(
            !session
                .io
                .writes
                .iter()
                .any(|p| matches!(p[0], CREATE | WRITE))
        );
    }
}
