//! Portable motion recordings. The file stores sealed inputs, not a sampled animation.

pub mod capture;
mod player;
#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::time::Duration;

use bincode::{Decode, Encode};
use dangofbt_domain::{Command, IngressEvent, MonoTime, RecordingAliases};
use dangofbt_engine::{AsyncOutcome, ReplayBatch, TrackingCore, WorldInput};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};

pub use capture::{CaptureStatus, Observation};
pub use player::TakePlayer;

// The version covers the checkpoint type graph as well as the framing and event schema.
const MAGIC: &[u8; 8] = b"DANGO\x03\r\n";
const TRAILER: &[u8; 8] = b"DANGOEND";
const MAX_UNIX_MS: u64 = 253_402_300_799_999; // 9999-12-31 23:59:59.999 UTC
const HEADER: u8 = 1;
const CHECKPOINT: u8 = 2;
const EVENTS: u8 = 3;
const INDEX: u8 = 4;
const BLOCK_LIMIT: usize = 64 << 20;
const BLOCK_INTERVAL: Duration = Duration::from_millis(500);
const CODEC: bincode::config::Configuration<
    bincode::config::LittleEndian,
    bincode::config::Varint,
    bincode::config::Limit<BLOCK_LIMIT>,
> = bincode::config::standard().with_limit::<BLOCK_LIMIT>();

#[derive(Debug, Encode, Decode)]
struct Header {
    origin: MonoTime,
    recorded_at_ms: u64,
    build: String,
    platform: String,
    active_tick: Duration,
    idle_tick: Duration,
    clip_end: Option<MonoTime>,
}

#[derive(Debug, Encode, Decode)]
pub(crate) struct Record {
    pub batch: ReplayBatch,
    pub observed: Vec<Observation>,
}

/// One indexed event marker in a `.dangofbt_rec` timeline.
#[derive(Debug, Encode, Decode)]
pub struct Marker {
    pub ms: u64,
    pub label: String,
}

#[derive(Debug, Encode, Decode)]
struct Checkpoint {
    at: MonoTime,
    offset: u64,
}

#[derive(Debug, Encode, Decode)]
struct Index {
    checkpoints: Vec<Checkpoint>,
    frames: Vec<u64>,
    events: Vec<Marker>,
    end: MonoTime,
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

fn elapsed_ms(at: MonoTime, origin: MonoTime) -> u64 {
    let ns = at
        .as_duration()
        .saturating_sub(origin.as_duration())
        .as_nanos();
    u64::try_from(ns.div_ceil(1_000_000)).unwrap_or(u64::MAX)
}

impl Index {
    fn new(origin: MonoTime) -> Self {
        Self {
            checkpoints: Vec::new(),
            frames: Vec::new(),
            events: Vec::new(),
            end: origin,
        }
    }

    fn record(&mut self, record: &Record, origin: MonoTime) {
        self.end = record.batch.horizon;
        // Only a sealed boundary can be sought without changing the original slot decisions.
        let ms = elapsed_ms(self.end, origin);
        for event in &record.batch.events {
            let label = match &event.input {
                WorldInput::Ingress(e) => match e {
                    IngressEvent::Sample { .. }
                    | IngressEvent::Telemetry { .. }
                    | IngressEvent::BatteryRuntime { .. }
                    | IngressEvent::PingRtt { .. }
                    | IngressEvent::PacketLoss { lost: 0, .. } => continue,
                    IngressEvent::TrackerRegistered { channel, meta, .. } => format!(
                        "Tracker {}:{} · {:?} · IMU {}",
                        channel.session.0, channel.channel.0, meta.intended_role, meta.imu_type
                    ),
                    IngressEvent::SessionOpened { session, origin } => {
                        format!("{origin:?} {} connected", session.0)
                    }
                    IngressEvent::SessionClosed { session } => {
                        format!("Session {} disconnected", session.0)
                    }
                    IngressEvent::PacketLoss { channel, lost, .. } => format!(
                        "Tracker {}:{} · lost {lost} packets",
                        channel.session.0, channel.channel.0
                    ),
                    IngressEvent::TrackerStatusUpdated {
                        channel, status, ..
                    } => format!(
                        "Tracker {}:{} · {status:?}",
                        channel.session.0, channel.channel.0
                    ),
                    IngressEvent::TrackerEvent { channel, event, .. } => format!(
                        "Tracker {}:{} · {event:?}",
                        channel.session.0, channel.channel.0
                    ),
                    _ => format!("{e:?}"),
                },
                WorldInput::Command { ticket_id, command } => match command {
                    Command::SetEngineSetting { key, json } => {
                        format!("#{ticket_id} {key} = {json}")
                    }
                    Command::AssignTracker { tracker, bone, .. } => format!(
                        "#{ticket_id} tracker {}:{} → {bone:?}",
                        tracker.slot, tracker.generation
                    ),
                    _ => format!("#{ticket_id} {command:?}"),
                },
                WorldInput::ImportConfig { ticket_id, .. } => {
                    format!("#{ticket_id} Import settings")
                }
                WorldInput::ConfigImported { ticket_id, ok } => {
                    format!("#{ticket_id} Settings imported: {ok}")
                }
                WorldInput::AsyncCompleted(
                    AsyncOutcome::HostChecklistUpdated(_) | AsyncOutcome::AutoBoneProgress { .. },
                ) => continue,
                WorldInput::AsyncCompleted(AsyncOutcome::AutoBoneFinished {
                    job, result, ..
                }) => format!(
                    "AutoBone #{} finished: {}",
                    job.0,
                    if result.is_ok() { "OK" } else { "failed" }
                ),
                WorldInput::AsyncCompleted(outcome) => format!("{outcome:?}"),
            };
            self.events.push(Marker {
                ms,
                label: format!("{} · {:.240}", event.stamp.seq, label),
            });
        }
        for observation in &record.observed {
            if observation.solved_at().is_some() {
                self.frames.push(ms);
            } else {
                self.events.push(Marker {
                    ms,
                    label: observation.label(),
                });
            }
        }
    }
}

fn block(file: &mut File, tag: u8, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() > BLOCK_LIMIT {
        return Err(invalid("Recording block too large"));
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes)?;
    let packed = encoder.finish()?;
    file.write_all(&[tag])?;
    file.write_all(&(packed.len() as u32).to_le_bytes())?;
    file.write_all(&packed)
}

fn encode(file: &mut File, tag: u8, item: &impl Encode) -> io::Result<()> {
    block(
        file,
        tag,
        &bincode::encode_to_vec(item, CODEC).map_err(invalid)?,
    )
}

fn read_block(file: &mut File) -> io::Result<(u8, Vec<u8>)> {
    let mut header = [0; 5];
    file.read_exact(&mut header)?;
    let size = u32::from_le_bytes(header[1..].try_into().unwrap()) as u64;
    if size == 0 || size > (BLOCK_LIMIT * 2) as u64 {
        return Err(invalid("Invalid recording block length"));
    }
    let mut packed = Vec::new();
    file.take(size).read_to_end(&mut packed)?;
    if packed.len() as u64 != size {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let mut raw = Vec::new();
    let mut decoder = ZlibDecoder::new(packed.as_slice());
    decoder
        .by_ref()
        .take(BLOCK_LIMIT as u64 + 1)
        .read_to_end(&mut raw)?;
    if raw.len() > BLOCK_LIMIT || decoder.total_in() != size {
        return Err(invalid("Invalid compressed recording block"));
    }
    Ok((header[0], raw))
}

fn decode<T: Decode<()>>(bytes: &[u8]) -> io::Result<T> {
    let (value, used) = bincode::decode_from_slice(bytes, CODEC).map_err(invalid)?;
    if used != bytes.len() {
        return Err(invalid("Unexpected trailing recording data"));
    }
    Ok(value)
}

fn read<T: Decode<()>>(file: &mut File, expected: u8) -> io::Result<T> {
    let (tag, raw) = read_block(file)?;
    if tag != expected {
        return Err(invalid("Unexpected recording block"));
    }
    decode(&raw)
}

struct TakeWriter {
    file: File,
    origin: MonoTime,
    start: MonoTime,
    data: Vec<u8>,
    index: Index,
    aliases: Option<RecordingAliases>,
}

impl TakeWriter {
    fn new(
        file: File,
        core: Box<TrackingCore>,
        origin: MonoTime,
        build: String,
        recorded_at_ms: u64,
    ) -> io::Result<Self> {
        let header = Header {
            origin,
            recorded_at_ms,
            build,
            platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
            active_tick: dangofbt_engine::ACTIVE_TICK,
            idle_tick: dangofbt_engine::IDLE_TICK,
            clip_end: None,
        };
        Self::begin(file, core, header)
    }

    fn begin(mut file: File, core: Box<TrackingCore>, header: Header) -> io::Result<Self> {
        file.write_all(MAGIC)?;
        encode(&mut file, HEADER, &header)?;
        let origin = header.origin;
        let aliases = header.clip_end.is_none().then(RecordingAliases::default);
        let mut writer = Self {
            file,
            origin,
            start: origin,
            data: Vec::new(),
            index: Index::new(origin),
            aliases,
        };
        writer.checkpoint(core)?;
        Ok(writer)
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.data.is_empty() {
            block(&mut self.file, EVENTS, &self.data)?;
            self.data.clear();
            self.start = self.index.end;
        }
        Ok(())
    }

    fn checkpoint(&mut self, mut core: Box<TrackingCore>) -> io::Result<()> {
        self.flush()?;
        if let Some(aliases) = &mut self.aliases {
            core.redact_recording(aliases);
        }
        self.index.checkpoints.push(Checkpoint {
            at: self.index.end,
            offset: self.file.stream_position()?,
        });
        encode(&mut self.file, CHECKPOINT, &core)
    }

    fn write(&mut self, record: &mut Record) -> io::Result<()> {
        if let Some(aliases) = &mut self.aliases {
            record.batch.redact_recording(aliases);
        }
        self.index.record(record, self.origin);
        bincode::encode_into_std_write(&*record, &mut self.data, CODEC).map_err(invalid)?;
        if self.data.len() >= 256 * 1024
            || self
                .index
                .end
                .checked_since(self.start)
                .is_some_and(|d| d >= BLOCK_INTERVAL)
        {
            self.flush()?;
        }
        Ok(())
    }

    fn finish(mut self) -> io::Result<()> {
        self.flush()?;
        let offset = self.file.stream_position()?;
        encode(&mut self.file, INDEX, &self.index)?;
        self.file.write_all(&offset.to_le_bytes())?;
        self.file.write_all(TRAILER)?;
        self.file.sync_all()
    }
}

fn read_index(file: &mut File, origin: MonoTime) -> io::Result<(Index, bool)> {
    let first = file.stream_position()?;
    let tail = file.seek(SeekFrom::End(-16))?;
    let mut trailer = [0; 16];
    file.read_exact(&mut trailer)?;
    if &trailer[8..] == TRAILER {
        let offset = u64::from_le_bytes(trailer[..8].try_into().unwrap());
        if offset <= first || offset >= tail {
            return Err(invalid("Invalid recording index offset"));
        }
        file.seek(SeekFrom::Start(offset))?;
        let index: Index = read(file, INDEX)?;
        if file.stream_position()? != tail
            || index.end < origin
            || !index.frames.is_sorted()
            || !index.events.is_sorted_by_key(|e| e.ms)
            || index
                .checkpoints
                .first()
                .is_none_or(|cp| cp.at != origin || cp.offset != first)
            || index
                .checkpoints
                .last()
                .is_some_and(|cp| cp.at > index.end || cp.offset >= offset)
            || !index
                .checkpoints
                .windows(2)
                .all(|p| p[0].at <= p[1].at && p[0].offset < p[1].offset)
        {
            return Err(invalid("Invalid recording index"));
        }
        return Ok((index, false));
    }
    // An interruption can lose the unflushed tail, but not earlier complete blocks.
    file.seek(SeekFrom::Start(first))?;
    let mut index = Index::new(origin);
    loop {
        let offset = file.stream_position()?;
        match read_block(file) {
            Ok((CHECKPOINT, _)) => index.checkpoints.push(Checkpoint {
                at: index.end,
                offset,
            }),
            Ok((EVENTS, bytes)) if !index.checkpoints.is_empty() => {
                let mut data = bytes.as_slice();
                while !data.is_empty() {
                    let (record, used) =
                        bincode::decode_from_slice(data, CODEC).map_err(invalid)?;
                    index.record(&record, origin);
                    data = &data[used..];
                }
            }
            Ok((INDEX, _)) => break,
            Ok(_) => return Err(invalid("Invalid block in incomplete recording")),
            Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err),
        }
    }
    if index.checkpoints.is_empty() {
        return Err(invalid("Missing initial recording checkpoint"));
    }
    Ok((index, true))
}
