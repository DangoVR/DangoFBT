use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crc32fast::Hasher;
use dangofbt_firmware_image::image::MAX_IMAGE_SIZE;
use dangofbt_host_core::FirmwareJobState;

pub(super) const READ_TIMEOUT: Duration = Duration::from_millis(100);
const WRITE_TIMEOUT: Duration = Duration::from_millis(500);
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);
const END: u8 = 0xc0;
const ESC: u8 = 0xdb;
const CREATE: u8 = 1;
const SET_PRN: u8 = 2;
const CRC: u8 = 3;
const EXECUTE: u8 = 4;
const SELECT: u8 = 6;
const MTU: u8 = 7;
const WRITE: u8 = 8;
const PING: u8 = 9;
const COMMAND: u8 = 1;
const DATA: u8 = 2;

#[derive(Debug)]
pub(super) enum Error {
    Io(io::Error),
    Protocol(&'static str),
    Rejected(u8, Option<u8>),
    Timeout,
    Cancelled,
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Serial DFU I/O failed: {error}"),
            Self::Protocol(message) => f.write_str(message),
            Self::Rejected(code, detail) => {
                let reason = match (*code, *detail) {
                    (2, _) => "unsupported opcode",
                    (3, _) => "invalid parameter",
                    (4, _) => "insufficient resources",
                    (5, _) => "invalid object",
                    (7, _) => "unsupported type",
                    (8, _) => "operation not permitted",
                    (10, _) => "operation failed",
                    (11, Some(2)) => "wrong command format",
                    (11, Some(3)) => "unknown command",
                    (11, Some(4)) => "invalid init command",
                    (11, Some(5)) => "firmware version too low",
                    (11, Some(6)) => "hardware version mismatch",
                    (11, Some(7)) => "SoftDevice version mismatch",
                    (11, Some(8)) => "signature missing",
                    (11, Some(9)) => "wrong hash type",
                    (11, Some(10)) => "hash failed",
                    (11, Some(11)) => "wrong signature type",
                    (11, Some(12)) => "verification failed",
                    (11, Some(13)) => "insufficient space",
                    _ => "unknown DFU result",
                };
                write!(f, "Bootloader rejected DFU (0x{code:02x}): {reason}")
            }
            Self::Timeout => f.write_str("Timed out waiting for the DFU bootloader"),
            Self::Cancelled => f.write_str("DFU cancelled"),
        }
    }
}

type Result<T, E = Error> = std::result::Result<T, E>;

pub(super) trait Transport: Read + Write {
    fn timeout(&mut self, timeout: Duration) -> io::Result<()>;
}

impl Transport for Box<dyn serialport::SerialPort> {
    fn timeout(&mut self, timeout: Duration) -> io::Result<()> {
        self.set_timeout(timeout).map_err(io::Error::from)
    }
}

pub(super) struct Session<'a, T> {
    io: T,
    cancel: &'a AtomicBool,
    chunk_size: usize,
    tx: Vec<u8>,
    rx: Vec<u8>,
    escaping: bool,
    input: [u8; 256],
    pending: std::ops::Range<usize>,
}

fn disconnected(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::NotConnected
            | io::ErrorKind::UnexpectedEof
    ) || if cfg!(windows) {
        matches!(error.raw_os_error(), Some(6 | 1167))
    } else {
        matches!(error.raw_os_error(), Some(5 | 19))
    }
}

impl<'a, T: Transport> Session<'a, T> {
    pub(super) fn new(io: T, cancel: &'a AtomicBool) -> Self {
        Self {
            io,
            cancel,
            chunk_size: 8,
            tx: Vec::with_capacity(4096),
            rx: Vec::with_capacity(64),
            escaping: false,
            input: [0; 256],
            pending: 0..0,
        }
    }

    fn send(&mut self, opcode: u8, bytes: &[u8]) -> Result<()> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        self.tx.clear();
        self.tx.push(opcode);
        for &byte in bytes {
            match byte {
                END => self.tx.extend([ESC, 0xdc]),
                ESC => self.tx.extend([ESC, 0xdd]),
                _ => self.tx.push(byte),
            }
        }
        self.tx.push(END);
        self.io.timeout(WRITE_TIMEOUT)?;
        // A partial write must not be replayed. Native flush can hang across reboot.
        self.io.write_all(&self.tx)?;
        Ok(())
    }

    fn response(&mut self, opcode: u8, timeout: Duration, activating: bool) -> Result<&[u8]> {
        self.io.timeout(READ_TIMEOUT)?;
        let deadline = Instant::now() + timeout;
        loop {
            if !activating && self.cancel.load(Ordering::Acquire) {
                return Err(Error::Cancelled);
            }
            if Instant::now() >= deadline {
                return Err(Error::Timeout);
            }
            let Some(index) = self.pending.next() else {
                match self.io.read(&mut self.input) {
                    Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into()),
                    Ok(count) => self.pending = 0..count,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::TimedOut
                                | io::ErrorKind::WouldBlock
                                | io::ErrorKind::Interrupted
                        ) => {}
                    Err(error) => return Err(error.into()),
                }
                continue;
            };
            let byte = self.input[index];
            if self.escaping {
                self.escaping = false;
                self.rx.push(match byte {
                    0xdc => END,
                    0xdd => ESC,
                    _ => return Err(Error::Protocol("Malformed DFU SLIP escape")),
                });
            } else if byte == ESC {
                self.escaping = true;
            } else if byte == END {
                if self.rx.is_empty() {
                    continue;
                }
                let [0x60, op, code, payload @ ..] = &self.rx[..] else {
                    return Err(Error::Protocol("Malformed DFU response"));
                };
                if *op != opcode {
                    if *op == PING {
                        self.rx.clear();
                        continue;
                    }
                    return Err(Error::Protocol("Unexpected DFU response opcode"));
                }
                if *code != 1 {
                    return Err(Error::Rejected(*code, payload.first().copied()));
                }
                return Ok(&self.rx[3..]);
            } else {
                self.rx.push(byte);
            }
            if self.rx.len() > 4096 {
                return Err(Error::Protocol("Oversized DFU SLIP response"));
            }
        }
    }

    fn request(&mut self, opcode: u8, bytes: &[u8]) -> Result<&[u8]> {
        self.send(opcode, bytes)?;
        self.rx.clear();
        self.response(opcode, RESPONSE_TIMEOUT, false)
    }

    pub(super) fn connect(&mut self) -> Result<()> {
        let deadline = Instant::now() + RESPONSE_TIMEOUT;
        let mut id = 0u8;
        loop {
            id = id.wrapping_add(1);
            self.send(PING, &[id])?;
            match self.response(PING, Duration::from_secs(1), false) {
                Ok(reply) if reply == [id] => break,
                Ok(_) => self.rx.clear(),
                Err(Error::Timeout) => (),
                Err(error) => return Err(error),
            }
            if Instant::now() >= deadline {
                return Err(Error::Timeout);
            }
        }
        self.request(SET_PRN, &[0, 0])?;
        let [lo, hi] = self.request(MTU, &[])? else {
            return Err(Error::Protocol("Malformed DFU MTU response"));
        };
        let mtu = u16::from_le_bytes([*lo, *hi]) as usize;
        if !(5..=4096).contains(&mtu) {
            return Err(Error::Protocol("Invalid DFU serial MTU"));
        }
        self.chunk_size = (mtu - 1) / 2 - 1;
        Ok(())
    }

    fn select(&mut self, kind: u8) -> Result<(usize, usize, u32)> {
        let reply = self.request(SELECT, &[kind])?;
        let ([max, offset, crc], []) = reply.as_chunks::<4>() else {
            return Err(Error::Protocol("Malformed DFU object selection"));
        };
        let size = u32::from_le_bytes(*max) as usize;
        if !(1..=MAX_IMAGE_SIZE).contains(&size) {
            return Err(Error::Protocol("Invalid DFU object size"));
        }
        Ok((
            size,
            u32::from_le_bytes(*offset) as usize,
            u32::from_le_bytes(*crc),
        ))
    }

    fn create(&mut self, kind: u8, size: usize) -> Result<()> {
        let mut payload = [0; 5];
        payload[0] = kind;
        payload[1..].copy_from_slice(&(size as u32).to_le_bytes());
        self.request(CREATE, &payload)?;
        Ok(())
    }

    fn checksum(&mut self, offset: usize, crc: &Hasher) -> Result<()> {
        let reply = self.request(CRC, &[])?;
        let ([position, checksum], []) = reply.as_chunks::<4>() else {
            return Err(Error::Protocol("Malformed DFU checksum response"));
        };
        if u32::from_le_bytes(*position) as usize != offset
            || u32::from_le_bytes(*checksum) != crc.clone().finalize()
        {
            return Err(Error::Protocol(
                "DFU checksum or offset mismatch; activation stopped",
            ));
        }
        Ok(())
    }

    fn stream(&mut self, bytes: &[u8], offset: usize, crc: &mut Hasher) -> Result<()> {
        for chunk in bytes.chunks(self.chunk_size) {
            self.send(WRITE, chunk)?;
            crc.update(chunk);
        }
        self.checksum(offset + bytes.len(), crc)
    }

    fn execute(&mut self, final_object: bool, resumed: bool) -> Result<FirmwareJobState> {
        self.send(EXECUTE, &[])?;
        self.rx.clear();
        match self.response(EXECUTE, RESPONSE_TIMEOUT, final_object) {
            Ok(_) => Ok(FirmwareJobState::Complete),
            // Only a CRC-verified boundary can have been executed by an earlier session.
            Err(Error::Rejected(8, _)) if resumed => Ok(FirmwareJobState::Complete),
            Err(Error::Io(error)) if final_object && disconnected(&error) => {
                Ok(FirmwareJobState::ActivationUnconfirmed)
            }
            Err(Error::Timeout) if final_object => Ok(FirmwareJobState::ActivationUnconfirmed),
            Err(error) => Err(error),
        }
    }

    pub(super) fn init(&mut self, init: &[u8]) -> Result<()> {
        let (max, mut offset, crc) = self.select(COMMAND)?;
        if init.len() > max {
            return Err(Error::Protocol("DFU init packet exceeds command capacity"));
        }
        let mut hasher = Hasher::new();
        if offset <= init.len() {
            hasher.update(&init[..offset]);
        }
        if offset > init.len() || hasher.clone().finalize() != crc {
            hasher.reset();
            offset = 0;
        }
        if offset == 0 {
            self.create(COMMAND, init.len())?;
        }
        self.stream(&init[offset..], offset, &mut hasher)?;
        self.execute(false, offset == init.len())?;
        Ok(())
    }

    pub(super) fn firmware(
        &mut self,
        bytes: &[u8],
        mut progress: impl FnMut(usize),
    ) -> Result<FirmwareJobState> {
        let (max, mut offset, crc) = self.select(DATA)?;
        if offset > bytes.len() {
            return Err(Error::Protocol("DFU resume offset exceeds image size"));
        }
        let mut hasher = Hasher::new();
        let boundary = offset - offset % max;
        hasher.update(&bytes[..boundary]);
        let prefix = hasher.clone();
        hasher.update(&bytes[boundary..offset]);
        let valid = hasher.clone().finalize() == crc;
        if !valid {
            if offset == boundary {
                return Err(Error::Protocol(
                    "Committed DFU data does not match the image",
                ));
            }
            // CREATE discards the unfinished object. Verify the remaining prefix before writing.
            offset = boundary;
            self.create(DATA, (bytes.len() - offset).min(max))?;
            self.checksum(offset, &prefix)?;
            hasher = prefix;
        }
        let mut resumed = valid && offset != 0 && (offset == boundary || offset == bytes.len());
        let mut create = valid && offset == 0;
        loop {
            let end = if resumed {
                offset
            } else {
                (offset - offset % max + max).min(bytes.len())
            };
            if create {
                self.create(DATA, end - offset)?;
            }
            self.stream(&bytes[offset..end], offset, &mut hasher)?;
            progress(end);
            let outcome = self.execute(end == bytes.len(), resumed)?;
            if end == bytes.len() {
                return Ok(outcome);
            }
            offset = end;
            create = true;
            resumed = false;
        }
    }
}

#[cfg(test)]
mod tests;
