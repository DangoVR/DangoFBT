use crate::DecodeError;
use crate::hid::{
    HID_REPORT_SIZE, HidProtocolVersion, SLIMENRF_DIRECT_TRACKER_PID, SLIMENRF_RECEIVER_PID,
    SLIMENRF_VID, SlimeNrfHidRole, classify_slimenrf_hid_device, is_slimenrf_hid_receiver,
};

pub const MAX_FRAME: usize = 1024;
pub const MAX_DATAGRAM: usize = 1150;
const INVALID: DecodeError = DecodeError("invalid HID forwarding frame");

/// Only these devices may cross the HID boundary. Direct trackers also require
/// the user's trackers-over-HID setting on both ends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Descriptor {
    pub vid: u16,
    pub pid: u16,
    pub serial: Option<String>,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
}

impl Descriptor {
    /// Wire-level direct flag derived strictly from VID/PID (`0x1209:0x7692`).
    pub fn direct(&self) -> bool {
        (self.vid, self.pid) == (SLIMENRF_VID, SLIMENRF_DIRECT_TRACKER_PID)
    }

    /// True when this descriptor represents a direct USB tracker (requires the
    /// trackers-over-HID setting) rather than a receiver flashed with `0x7692`.
    pub fn is_direct_tracker(&self) -> bool {
        matches!(
            classify_slimenrf_hid_device(self.vid, self.pid, self.product.as_deref()),
            Some(SlimeNrfHidRole::DirectTracker)
        )
    }

    /// Maps confirmed `0x1209` receivers carrying a non-standard PID
    /// (`0x7691`–`0x7693`) to canonical `0x7690` for `dangofbt-hid/1` wire
    /// compatibility with older hosts that only whitelist `0x7690`, `0x7692`,
    /// and `0x4E76:0xD2xx`.
    #[must_use]
    pub fn normalized_for_wire(&self) -> Self {
        let mut out = self.clone();
        if is_slimenrf_hid_receiver(out.vid, out.pid, out.product.as_deref()) {
            out.pid = SLIMENRF_RECEIVER_PID;
        }
        out
    }

    pub fn supported(&self, direct_enabled: bool) -> bool {
        match classify_slimenrf_hid_device(self.vid, self.pid, self.product.as_deref()) {
            Some(SlimeNrfHidRole::Receiver) => true,
            Some(SlimeNrfHidRole::DirectTracker) => direct_enabled,
            None => false,
        }
    }
}

/// One immutable USB IN report with the relay's monotonic timestamp.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Report {
    pub us: u64,
    bytes: [u8; HID_REPORT_SIZE],
    len: u8,
}

impl Report {
    pub fn new(us: u64, bytes: &[u8]) -> Result<Self, DecodeError> {
        if !(1..=HID_REPORT_SIZE).contains(&bytes.len()) {
            return Err(INVALID);
        }
        let mut report = Self {
            us,
            bytes: [0; HID_REPORT_SIZE],
            len: bytes.len() as u8,
        };
        report.bytes[..bytes.len()].copy_from_slice(bytes);
        Ok(report)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }

    fn put(&self, dst: &mut Vec<u8>) {
        dst.push(self.len);
        dst.extend_from_slice(self.bytes());
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(u8)]
pub enum AuthStatus {
    Ok,
    PendingSas,
    Denied,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(u8)]
pub enum WriteStatus {
    Ok,
    Unsupported,
    IoError,
}

/// One complete reliable frame, without its size prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    Hello {
        name: String,
        proof: Option<[u8; 32]>,
    },
    Result {
        status: AuthStatus,
        name: String,
        proof: Option<[u8; 32]>,
    },
    Confirm(bool),
    Preempt {
        generation: u32,
        reason: u8,
    },
    Link {
        generation: u32,
        loss_permille: u16,
        bursts: u8,
        jitter_us: u32,
        redundancy: u8,
    },
    Attach {
        generation: u32,
        descriptor: Descriptor,
    },
    Detach(u8),
    Mode(HidProtocolVersion),
    Out {
        seq: u32,
        bytes: [u8; HID_REPORT_SIZE],
    },
    Ack {
        seq: u32,
        status: WriteStatus,
    },
    Reliable {
        epoch: u32,
        report: Report,
    },
}

fn put_str(out: &mut Vec<u8>, s: Option<&str>) -> Result<(), DecodeError> {
    if let Some(s) = s {
        if s.len() > 255 || s.chars().any(char::is_control) {
            return Err(INVALID);
        }
        out.extend_from_slice(&(s.len() as u16).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    } else {
        out.extend_from_slice(&u16::MAX.to_le_bytes());
    }
    Ok(())
}

fn put_auth(out: &mut Vec<u8>, name: &str, proof: &Option<[u8; 32]>) -> Result<(), DecodeError> {
    put_str(out, Some(name))?;
    out.push(u8::from(proof.is_some()));
    if let Some(value) = proof {
        out.extend_from_slice(value)
    }
    Ok(())
}

impl Frame {
    /// Includes a u16 count of the following type and payload.
    pub fn encode(&self) -> Result<Vec<u8>, DecodeError> {
        let mut out = Vec::with_capacity(96);
        out.extend_from_slice(&[0, 0]);
        match self {
            Self::Hello { name, proof } => {
                out.extend_from_slice(&[1, 1]);
                put_auth(&mut out, name, proof)?;
            }
            Self::Result {
                status,
                name,
                proof,
            } => {
                out.extend_from_slice(&[2, *status as u8]);
                put_auth(&mut out, name, proof)?;
            }
            Self::Confirm(ok) => out.extend_from_slice(&[3, u8::from(*ok)]),
            Self::Preempt { generation, reason } => {
                out.push(0x12);
                out.extend_from_slice(&generation.to_le_bytes());
                out.push(*reason);
            }
            Self::Link {
                generation,
                loss_permille,
                bursts,
                jitter_us,
                redundancy,
            } => {
                out.push(0x20);
                out.extend_from_slice(&generation.to_le_bytes());
                out.extend_from_slice(&loss_permille.to_le_bytes());
                out.push(*bursts);
                out.extend_from_slice(&jitter_us.to_le_bytes());
                out.push(*redundancy);
            }
            Self::Attach {
                generation,
                descriptor: d,
            } => {
                out.push(0x10);
                out.extend_from_slice(&generation.to_le_bytes());
                out.extend_from_slice(&d.vid.to_le_bytes());
                out.extend_from_slice(&d.pid.to_le_bytes());
                out.push(u8::from(d.direct()));
                for s in [&d.serial, &d.product, &d.manufacturer] {
                    put_str(&mut out, s.as_deref())?;
                }
            }
            Self::Detach(reason) => out.extend_from_slice(&[0x11, *reason]),
            Self::Mode(mode) => out.extend_from_slice(&[
                0x25,
                match mode {
                    HidProtocolVersion::DetectingFirstReport => 0,
                    HidProtocolVersion::LegacyV2 => 1,
                    HidProtocolVersion::V3 => 2,
                },
            ]),
            Self::Out { seq, bytes } => {
                out.push(0x30);
                out.extend_from_slice(&seq.to_le_bytes());
                out.extend_from_slice(bytes);
            }
            Self::Ack { seq, status } => {
                out.push(0x31);
                out.extend_from_slice(&seq.to_le_bytes());
                out.push(*status as u8);
            }
            Self::Reliable { epoch, report } => {
                out.push(0x32);
                out.extend_from_slice(&epoch.to_le_bytes());
                out.extend_from_slice(&report.us.to_le_bytes());
                report.put(&mut out);
            }
        }
        let len = out.len() - 2;
        if len > MAX_FRAME {
            return Err(INVALID);
        }
        out[..2].copy_from_slice(&(len as u16).to_le_bytes());
        Ok(out)
    }

    /// Returns `None` only when a valid prefix needs more stream bytes.
    pub fn decode(src: &[u8]) -> Result<Option<(Self, usize)>, DecodeError> {
        let Some(prefix) = src.first_chunk::<2>() else {
            return Ok(None);
        };
        let len = usize::from(u16::from_le_bytes(*prefix));
        if !(1..=MAX_FRAME).contains(&len) {
            return Err(INVALID);
        }
        let Some(body) = src.get(2..2 + len) else {
            return Ok(None);
        };
        let mut r = Reader(body);
        let frame = match r.byte()? {
            1 if r.byte()? == 1 => Self::Hello {
                name: r.name()?,
                proof: r.proof()?,
            },
            2 => Self::Result {
                status: match r.byte()? {
                    0 => AuthStatus::Ok,
                    1 => AuthStatus::PendingSas,
                    2 => AuthStatus::Denied,
                    _ => return Err(INVALID),
                },
                name: r.name()?,
                proof: r.proof()?,
            },
            3 => Self::Confirm(r.flag()?),
            0x12 => Self::Preempt {
                generation: r.u32()?,
                reason: r.byte()?,
            },
            0x20 => {
                let generation = r.u32()?;
                let loss_permille = r.u16()?;
                let bursts = r.byte()?;
                let jitter_us = r.u32()?;
                let redundancy = r.byte()?;
                if loss_permille > 1000 || redundancy > 2 {
                    return Err(INVALID);
                }
                Self::Link {
                    generation,
                    loss_permille,
                    bursts,
                    jitter_us,
                    redundancy,
                }
            }
            0x10 => {
                let generation = r.u32()?;
                let vid = r.u16()?;
                let pid = r.u16()?;
                let direct = r.flag()?;
                let descriptor = Descriptor {
                    vid,
                    pid,
                    serial: r.string()?,
                    product: r.string()?,
                    manufacturer: r.string()?,
                };
                if generation == 0 || !descriptor.supported(true) || direct != descriptor.direct() {
                    return Err(INVALID);
                }
                Self::Attach {
                    generation,
                    descriptor,
                }
            }
            0x11 => Self::Detach(r.byte()?),
            0x25 => Self::Mode(match r.byte()? {
                0 => HidProtocolVersion::DetectingFirstReport,
                1 => HidProtocolVersion::LegacyV2,
                2 => HidProtocolVersion::V3,
                _ => return Err(INVALID),
            }),
            0x30 => Self::Out {
                seq: r.u32()?,
                bytes: r.array()?,
            },
            0x31 => Self::Ack {
                seq: r.u32()?,
                status: match r.byte()? {
                    0 => WriteStatus::Ok,
                    1 => WriteStatus::Unsupported,
                    2 => WriteStatus::IoError,
                    _ => return Err(INVALID),
                },
            },
            0x32 => {
                let epoch = r.u32()?;
                let us = r.u64()?;
                Self::Reliable {
                    epoch,
                    report: r.report(us)?,
                }
            }
            _ => return Err(INVALID),
        };
        r.finish()?;
        Ok(Some((frame, len + 2)))
    }
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let (data, tail) = self.0.split_at_checked(n).ok_or(INVALID)?;
        self.0 = tail;
        Ok(data)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        self.take(N)?.try_into().map_err(|_| INVALID)
    }
    fn byte(&mut self) -> Result<u8, DecodeError> {
        Ok(self.array::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    fn flag(&mut self) -> Result<bool, DecodeError> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(INVALID),
        }
    }
    fn proof(&mut self) -> Result<Option<[u8; 32]>, DecodeError> {
        self.flag()?.then(|| self.array()).transpose()
    }
    fn string(&mut self) -> Result<Option<String>, DecodeError> {
        let len = self.u16()?;
        if len == u16::MAX {
            return Ok(None);
        }
        if len > 255 {
            return Err(INVALID);
        }
        let text = std::str::from_utf8(self.take(usize::from(len))?).map_err(|_| INVALID)?;
        if text.chars().any(char::is_control) {
            return Err(INVALID);
        }
        Ok(Some(text.to_owned()))
    }
    fn name(&mut self) -> Result<String, DecodeError> {
        self.string()?
            .filter(|s| !s.trim().is_empty())
            .ok_or(INVALID)
    }
    fn report(&mut self, us: u64) -> Result<Report, DecodeError> {
        let len = self.byte()?;
        Report::new(us, self.take(usize::from(len))?)
    }
    fn finish(self) -> Result<(), DecodeError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(INVALID)
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Batch {
    pub epoch: u32,
    pub seq: u32,
    pub reports: Vec<Report>,
}

impl Batch {
    fn put(&self, out: &mut Vec<u8>) -> Result<(), DecodeError> {
        let base = self.reports.first().ok_or(INVALID)?.us;
        if self.reports.len() > 6 {
            return Err(INVALID);
        }
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.extend_from_slice(&base.to_le_bytes());
        out.push(self.reports.len() as u8);
        let mut last = 0;
        for report in &self.reports {
            let delta =
                u16::try_from(report.us.checked_sub(base).ok_or(INVALID)?).map_err(|_| INVALID)?;
            if delta < last {
                return Err(INVALID);
            }
            last = delta;
            out.extend_from_slice(&delta.to_le_bytes());
            report.put(out);
        }
        Ok(())
    }
    fn read(epoch: u32, r: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let seq = r.u32()?;
        let base = r.u64()?;
        let count = r.byte()?;
        if !(1..=6).contains(&count) {
            return Err(INVALID);
        }
        let mut reports = Vec::with_capacity(usize::from(count));
        let mut last = 0;
        for i in 0..count {
            let delta = r.u16()?;
            if (i == 0 && delta != 0) || delta < last {
                return Err(INVALID);
            }
            last = delta;
            reports.push(r.report(base.checked_add(u64::from(delta)).ok_or(INVALID)?)?);
        }
        Ok(Self {
            epoch,
            seq,
            reports,
        })
    }
}

/// Unreliable motion batches and four-timestamp clock probes.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Datagram {
    Motion {
        generation: u32,
        primary: Batch,
        copy: Option<Batch>,
    },
    Ping {
        id: u32,
        t1: u64,
    },
    Pong {
        id: u32,
        t1: u64,
        t2: u64,
        t3: u64,
    },
}

impl Datagram {
    pub fn encode(&self) -> Result<Vec<u8>, DecodeError> {
        let mut out = Vec::with_capacity(128);
        match self {
            Self::Motion {
                generation,
                primary,
                copy,
            } => {
                out.push(1);
                out.extend_from_slice(&generation.to_le_bytes());
                out.extend_from_slice(&primary.epoch.to_le_bytes());
                out.push(u8::from(copy.is_some()));
                primary.put(&mut out)?;
                if let Some(b) = copy {
                    out.extend_from_slice(&b.epoch.to_le_bytes());
                    b.put(&mut out)?
                }
            }
            Self::Ping { id, t1 } => {
                out.push(2);
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&t1.to_le_bytes());
            }
            Self::Pong { id, t1, t2, t3 } => {
                out.push(3);
                out.extend_from_slice(&id.to_le_bytes());
                for t in [t1, t2, t3] {
                    out.extend_from_slice(&t.to_le_bytes());
                }
            }
        }
        Ok(out)
    }
    pub fn decode(src: &[u8]) -> Result<Self, DecodeError> {
        if src.len() > MAX_DATAGRAM {
            return Err(INVALID);
        }
        let mut r = Reader(src);
        let packet = match r.byte()? {
            1 => {
                let generation = r.u32()?;
                let epoch = r.u32()?;
                let has_copy = r.flag()?;
                let primary = Batch::read(epoch, &mut r)?;
                let copy = if has_copy {
                    let copy = Batch::read(r.u32()?, &mut r)?;
                    if !matches!(primary.seq.wrapping_sub(copy.seq), 1 | 2) || copy.epoch > epoch {
                        return Err(INVALID);
                    }
                    Some(copy)
                } else {
                    None
                };
                Self::Motion {
                    generation,
                    primary,
                    copy,
                }
            }
            2 => Self::Ping {
                id: r.u32()?,
                t1: r.u64()?,
            },
            3 => Self::Pong {
                id: r.u32()?,
                t1: r.u64()?,
                t2: r.u64()?,
                t3: r.u64()?,
            },
            _ => return Err(INVALID),
        };
        r.finish()?;
        Ok(packet)
    }
}
