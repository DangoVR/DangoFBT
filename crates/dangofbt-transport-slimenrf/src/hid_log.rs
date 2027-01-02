//! Bounded raw HID report observer and `.hidlog` JSONL v1 recorder.

use std::collections::{HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use dangofbt_host_core::format_utc_filename_stamp;
use dangofbt_protocol::hid::{self, HidProtocolVersion};
use dangofbt_protocol::hid_cmd::{self, AckPayload};
use dangofbt_protocol::hid_console::HID_CONSOLE_USAGE_PAGE;
use serde::Serialize;

const CAPACITY: usize = 4096;
const READER_LEASE_MS: u64 = 30_000;
static NEXT_CONNECTION: AtomicU64 = AtomicU64::new(1);
static NEXT_TEMP: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HidLogDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HidLogInterface {
    Main,
    Raw,
    Console,
}

#[derive(Debug, Serialize)]
struct Source {
    receiver_key: String,
    label: String,
    serial_number: Option<String>,
    path: Vec<u8>,
    interface: HidLogInterface,
    vendor_id: u16,
    product_id: u16,
    usage_page: u16,
    connection_id: u64,
    #[serde(skip)]
    protocol: AtomicU8,
}

#[derive(Debug, Clone)]
pub struct HidLogSource(Arc<Source>);

impl HidLogSource {
    pub fn main(serial: Option<&str>, usb_ids: Option<(u16, u16)>) -> Self {
        Self::new(serial, usb_ids, HidLogInterface::Main, 1)
    }

    pub fn raw(serial: Option<&str>, usb_ids: Option<(u16, u16)>) -> Self {
        Self::new(serial, usb_ids, HidLogInterface::Raw, 0xff00)
    }

    pub fn console(serial: Option<&str>, usb_ids: Option<(u16, u16)>) -> Self {
        Self::new(
            serial,
            usb_ids,
            HidLogInterface::Console,
            HID_CONSOLE_USAGE_PAGE,
        )
    }

    fn new(
        serial: Option<&str>,
        usb_ids: Option<(u16, u16)>,
        interface: HidLogInterface,
        usage_page: u16,
    ) -> Self {
        let connection_id = NEXT_CONNECTION.fetch_add(1, Ordering::Relaxed);
        let (vendor_id, product_id) = usb_ids.unwrap_or_default();
        let receiver_key = serial.map_or_else(|| format!("hid:{connection_id}"), str::to_owned);
        Self(Arc::new(Source {
            label: receiver_key.clone(),
            receiver_key,
            serial_number: serial.map(str::to_owned),
            path: Vec::new(),
            interface,
            vendor_id,
            product_id,
            usage_page,
            connection_id,
            protocol: AtomicU8::new(0),
        }))
    }

    pub fn receiver_serial(&self) -> Option<&str> {
        self.0.serial_number.as_deref()
    }

    pub fn interface(&self) -> HidLogInterface {
        self.0.interface
    }

    pub fn connection_id(&self) -> u64 {
        self.0.connection_id
    }

    /// Legacy slots and v3 packet IDs overlap. Share the negotiated mode across session clones.
    pub fn set_protocol(&self, version: HidProtocolVersion) {
        let mode = match version {
            HidProtocolVersion::DetectingFirstReport => 0,
            HidProtocolVersion::LegacyV2 => 2,
            HidProtocolVersion::V3 => 3,
        };
        self.0.protocol.store(mode, Ordering::Relaxed);
    }

    fn is_v3(&self, bytes: &[u8]) -> bool {
        let protocol = self.0.protocol.load(Ordering::Relaxed);
        #[cfg(feature = "v3")]
        match protocol {
            0 => {
                return !cfg!(feature = "legacy")
                    || !bytes.len().is_multiple_of(16)
                    || hid::is_v3_non_basic_report(bytes);
            }
            // An upgrade is logged before the decoder can change the negotiated mode.
            2 => return hid::v3_basic_dongle_protocol_version(bytes) == Some(3),
            _ => {}
        }
        #[cfg(not(feature = "v3"))]
        let _ = bytes;
        protocol == 3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidLogCategory {
    Pose,
    Info,
    Status,
    Registration,
    Command,
    CommandAck,
    TrackerEvent,
    FirmwareInfo,
    Ota,
    Console,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidLogSummary {
    pub category: HidLogCategory,
    pub tracker_slot: Option<u8>,
}

impl HidLogSummary {
    fn new(category: HidLogCategory, tracker_slot: Option<u8>) -> Self {
        Self {
            category,
            tracker_slot,
        }
    }
}

#[derive(Debug)]
pub struct HidLogEntry {
    pub seq: u64,
    pub elapsed_us: u64,
    pub source: HidLogSource,
    pub direction: HidLogDirection,
    pub bytes: Box<[u8]>,
    pub error: Option<String>,
    pub summaries: Box<[HidLogSummary]>,
}

#[derive(Debug, Clone, Copy)]
pub struct HidLogQuery<'a> {
    pub receiver_serial: Option<&'a str>,
    pub tracker_slot: Option<u8>,
    pub category: Option<HidLogCategory>,
    pub direction: Option<HidLogDirection>,
    pub after_seq: u64,
    pub limit: usize,
}

impl Default for HidLogQuery<'_> {
    fn default() -> Self {
        Self {
            receiver_serial: None,
            tracker_slot: None,
            category: None,
            direction: None,
            after_seq: 0,
            limit: CAPACITY,
        }
    }
}

impl HidLogQuery<'_> {
    fn matches(&self, entry: &HidLogEntry) -> bool {
        self.direction.is_none_or(|d| entry.direction == d)
            && self
                .receiver_serial
                .is_none_or(|s| entry.source.receiver_serial() == Some(s))
            && entry.summaries.iter().any(|summary| {
                self.category.is_none_or(|c| summary.category == c)
                    && self
                        .tracker_slot
                        .is_none_or(|s| summary.tracker_slot == Some(s))
            })
    }
}

fn control(bytes: &[u8]) -> HidLogSummary {
    use HidLogCategory::{Command, CommandAck, FirmwareInfo, Ota, Other, TrackerEvent};
    use hid_cmd::{OP_COLLECT_META, OP_COLLECT_START};
    let (category, slot) = match bytes {
        [
            hid::RCV_HID_TYPE_CMD_ACK,
            0,
            hid::RCV_HID_OP_TRACKER_EVENT | hid::RCV_HID_OP_TRACKER_OBSERVATION,
            _,
            slot,
            ..,
        ] => (TrackerEvent, Some(*slot)),
        [hid::RCV_HID_TYPE_CMD_ACK, ..] => {
            let slot = hid_cmd::decode_ack(bytes)
                .ok()
                .and_then(|ack| match ack.payload {
                    AckPayload::Added(slot) | AckPayload::WomResult { tracker: slot, .. } => {
                        Some(slot.get())
                    }
                    _ => None,
                });
            (CommandAck, slot)
        }
        [hid::RCV_HID_TYPE_CMD, _, op, ..] => {
            let target = match *op {
                0..=0x28 | OP_COLLECT_START | OP_COLLECT_META => bytes.get(4),
                hid::RCV_HID_OP_TRACKER_EVENTS => bytes.get(6),
                _ => None,
            };
            (Command, target.copied())
        }
        [0xf0 | 0xf1, target, ..] => (FirmwareInfo, Some(*target)),
        [0xf2..=0xf7, target, ..] => (Ota, Some(*target)),
        _ => (Other, None),
    };
    HidLogSummary::new(category, slot.filter(|s| *s < hid::RECEIVER_OTA_ID))
}

fn output_summary(source: &HidLogSource, payload: &[u8]) -> HidLogSummary {
    use HidLogCategory::{Command, Other};
    if payload.starts_with(&hid::SLIME_HID_SERVER_HELLO) {
        return HidLogSummary::new(Command, None);
    }
    let mode = source.0.protocol.load(Ordering::Relaxed);
    if mode == 2 || (mode == 0 && matches!(payload.first(), Some(0xf0..=0xf7 | 0xfe))) {
        return control(payload);
    }
    match payload {
        [_, 50 | 206, slot, ..] => HidLogSummary::new(Command, (*slot != 0xff).then_some(*slot)),
        [_, 204 | 207, ..] => HidLogSummary::new(Command, None),
        _ => HidLogSummary::new(Other, None),
    }
}

fn legacy_summary(bytes: &[u8; 16]) -> HidLogSummary {
    use HidLogCategory::{Info, Pose, Registration, Status};
    let category = match bytes[0] {
        0 => Info,
        1 | 2 | 4 | 7 => Pose,
        3 | 5 | 6 => Status,
        255 => Registration,
        _ => return control(bytes),
    };
    HidLogSummary::new(category, Some(bytes[1]))
}

fn v3_summary(packet: hid::Packet<'_>) -> Option<HidLogSummary> {
    use HidLogCategory::{CommandAck, Info, Pose, Registration, Status, TrackerEvent};
    use hid::TrackerData;
    match packet {
        hid::Packet::Dongle { .. } => Some(HidLogSummary::new(Info, None)),
        hid::Packet::DongleEventsAck(_) => Some(HidLogSummary::new(CommandAck, None)),
        hid::Packet::Tracker { slot, data, .. } => {
            let category = match data {
                TrackerData::Motion(_) | TrackerData::LegacyMotion { .. } => Pose,
                TrackerData::DeviceInfo { .. }
                | TrackerData::LegacyInfo { .. }
                | TrackerData::CustomBoardId(_)
                | TrackerData::SensorInfo { .. } => Info,
                TrackerData::LegacyRegister { .. } | TrackerData::TrackerList { .. } => {
                    Registration
                }
                TrackerData::LegacyTrackerEvent(_) | TrackerData::Button { .. } => TrackerEvent,
                TrackerData::Rssi(0) => return None,
                _ => Status,
            };
            Some(HidLogSummary::new(category, Some(slot)))
        }
    }
}

fn summarize(
    source: &HidLogSource,
    direction: HidLogDirection,
    bytes: &[u8],
) -> Box<[HidLogSummary]> {
    use HidLogCategory::{Console, Other, Pose};
    let one = |category, slot| Box::new([HidLogSummary::new(category, slot)]);
    let payload = match bytes {
        [0, payload @ ..] if payload.len() == hid::HID_REPORT_SIZE => payload,
        _ => bytes,
    };
    match source.interface() {
        HidLogInterface::Console => return one(Console, None),
        HidLogInterface::Raw => {
            return match payload {
                [0x10 | 0x12..=0x14, slot, ..] => one(Pose, Some(*slot)),
                _ => one(Other, None),
            };
        }
        HidLogInterface::Main => {}
    }
    if direction == HidLogDirection::Out {
        return Box::new([output_summary(source, payload)]);
    }
    let summaries: Box<[_]> = if source.is_v3(payload) {
        hid::ReportPackets::new(HidProtocolVersion::V3, payload)
            .into_iter()
            .flatten()
            .filter_map(v3_summary)
            .collect()
    } else {
        payload
            .as_chunks::<16>()
            .0
            .iter()
            .filter(|chunk| chunk[0] != 0xf8 && **chunk != [254; 16] && **chunk != [0; 16])
            .map(legacy_summary)
            .collect()
    };
    if summaries.is_empty() {
        one(Other, None)
    } else {
        summaries
    }
}

// The loss count precedes the next report, or the final marker if the queue stayed full.
type Pending = (u64, Option<Arc<HidLogEntry>>);

#[derive(Debug)]
struct Recording {
    sender: SyncSender<Pending>,
    dropped: u64,
    worker: JoinHandle<io::Result<HidLogStats>>,
}

impl Recording {
    fn push(&mut self, entry: &Arc<HidLogEntry>) {
        if self
            .sender
            .try_send((self.dropped, Some(entry.clone())))
            .is_ok()
        {
            self.dropped = 0;
        } else {
            self.dropped += 1;
        }
    }

    fn finish(self) -> io::Result<HidLogStats> {
        let _ = self.sender.send((self.dropped, None));
        drop(self.sender);
        self.worker
            .join()
            .map_err(|_| io::Error::other("HID log writer panicked"))?
    }
}

#[derive(Debug)]
struct State {
    entries: VecDeque<Arc<HidLogEntry>>,
    next_seq: u64,
    recording: Option<Recording>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            next_seq: 1,
            recording: None,
        }
    }
}

#[derive(Debug)]
pub struct HidLogBus {
    epoch: Instant,
    epoch_utc: SystemTime,
    // `u64::MAX` keeps capture always active; `0` means idle until a reader or recorder wakes it.
    active_until_ms: AtomicU64,
    reader_lease_ms: u64,
    recording_active: AtomicBool,
    state: Mutex<State>,
    lifecycle: Mutex<()>,
}

impl Default for HidLogBus {
    fn default() -> Self {
        Self::new()
    }
}

impl HidLogBus {
    pub fn new() -> Self {
        Self {
            epoch: Instant::now(),
            epoch_utc: SystemTime::now(),
            active_until_ms: AtomicU64::new(u64::MAX),
            reader_lease_ms: READER_LEASE_MS,
            recording_active: AtomicBool::new(false),
            state: Mutex::default(),
            lifecycle: Mutex::default(),
        }
    }

    /// Starts idle with zero ring allocation until a reader queries or recording starts.
    /// Automatically drains and frees ring capacity after the reader lease expires.
    pub fn new_on_demand() -> Self {
        Self::new_on_demand_with_lease_ms(READER_LEASE_MS)
    }

    fn new_on_demand_with_lease_ms(reader_lease_ms: u64) -> Self {
        Self {
            epoch: Instant::now(),
            epoch_utc: SystemTime::now(),
            active_until_ms: AtomicU64::new(0),
            reader_lease_ms,
            recording_active: AtomicBool::new(false),
            state: Mutex::default(),
            lifecycle: Mutex::default(),
        }
    }

    fn arm_reader(&self) {
        let now_ms = self.epoch.elapsed().as_millis() as u64;
        let deadline = now_ms.saturating_add(self.reader_lease_ms).max(1);
        self.active_until_ms.fetch_max(deadline, Ordering::Release);
    }

    /// Ignores oversized reports before assigning a sequence: v1 cannot store more than
    /// a 64-byte payload and one report ID without losing the original framing.
    pub fn record_report(
        &self,
        source: HidLogSource,
        direction: HidLogDirection,
        bytes: &[u8],
        error: Option<&str>,
    ) {
        let until = self.active_until_ms.load(Ordering::Acquire);
        let recording = self.recording_active.load(Ordering::Acquire);
        if until == 0 && !recording {
            return;
        }
        if until != u64::MAX && !recording {
            let now_ms = self.epoch.elapsed().as_millis() as u64;
            if now_ms >= until {
                if self
                    .active_until_ms
                    .compare_exchange(until, 0, Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if state.recording.is_none()
                        && self.active_until_ms.load(Ordering::Acquire) == 0
                    {
                        state.entries.clear();
                        state.entries.shrink_to_fit();
                    }
                }
                return;
            }
        }
        if bytes.len() > hid::HID_REPORT_SIZE + 1 {
            return;
        }
        let summaries = summarize(&source, direction, bytes);
        let bytes = bytes.into();
        let error = error.map(str::to_owned);
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let seq = state.next_seq;
        state.next_seq += 1;
        let entry = Arc::new(HidLogEntry {
            seq,
            elapsed_us: self.epoch.elapsed().as_micros() as u64,
            source,
            direction,
            bytes,
            error,
            summaries,
        });
        if state.entries.len() == CAPACITY {
            state.entries.pop_front();
        }
        if let Some(recording) = &mut state.recording {
            recording.push(&entry);
        }
        state.entries.push_back(entry);
    }

    /// Oldest first, strictly after `after_seq`. Slot and category must match the same packet.
    pub fn query(&self, query: HidLogQuery<'_>) -> Vec<Arc<HidLogEntry>> {
        self.arm_reader();
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let start = state
            .entries
            .partition_point(|entry| entry.seq <= query.after_seq);
        state
            .entries
            .range(start..)
            .filter(|entry| query.matches(entry))
            .take(query.limit)
            .cloned()
            .collect()
    }

    pub fn export_recent_to_path(&self, path: &Path) -> io::Result<HidLogStats> {
        let entries = self.query(HidLogQuery::default());
        let temp = path.with_file_name(format!(
            ".hidlog-{}-{}.tmp",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        let file = File::create_new(&temp)?;
        let result: io::Result<HidLogStats> = (|| {
            let mut writer = LogWriter::new(file, self.epoch_utc, true)?;
            if let Some(first) = entries.first() {
                writer.gap(first.seq - 1)?;
            }
            for entry in entries {
                writer.record(&entry)?;
            }
            let stats = writer.finish()?;
            // Unlike std::fs::rename, hard_link publishes without replacing an existing file.
            // Fall back to direct `create_new` copy on filesystems without hard links (e.g. FAT/exFAT).
            if let Err(err) = fs::hard_link(&temp, path) {
                if err.kind() == io::ErrorKind::Unsupported {
                    let mut dst = File::create_new(path)?;
                    let mut src = File::open(&temp)?;
                    io::copy(&mut src, &mut dst)?;
                    dst.sync_data()?;
                } else {
                    return Err(err);
                }
            }
            Ok(stats)
        })();
        let cleanup = fs::remove_file(temp);
        let stats = result?;
        cleanup?;
        Ok(stats)
    }

    pub fn start_recording(&self, path: &Path) -> io::Result<()> {
        let _lifecycle = self.lifecycle.lock().unwrap_or_else(|e| e.into_inner());
        if self
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .recording
            .is_some()
        {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "HID recording active",
            ));
        }
        let file = File::create_new(path)?;
        let (sender, receiver) = mpsc::sync_channel(CAPACITY);
        let epoch = self.epoch_utc;
        let worker = thread::Builder::new()
            .name("hid-log".into())
            .spawn(move || LogWriter::new(file, epoch, false)?.drain(receiver))
            .inspect_err(|_| {
                let _ = fs::remove_file(path);
            })?;
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.recording = Some(Recording {
            sender,
            dropped: 0,
            worker,
        });
        self.recording_active.store(true, Ordering::Release);
        Ok(())
    }

    pub fn stop_recording(&self) -> io::Result<HidLogStats> {
        let _lifecycle = self.lifecycle.lock().unwrap_or_else(|e| e.into_inner());
        let recording = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let recording = state.recording.take().ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "No active HID recording")
            })?;
            self.recording_active.store(false, Ordering::Release);
            self.arm_reader();
            recording
        };
        recording.finish()
    }
}

impl Drop for HidLogBus {
    fn drop(&mut self) {
        if let Some(recording) = self
            .state
            .get_mut()
            .unwrap_or_else(|e| e.into_inner())
            .recording
            .take()
        {
            let _ = recording.finish();
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct HidLogStats {
    pub records: u64,
    pub reports: u64,
    pub bytes: u64,
    pub dropped: u64,
    pub sources: u64,
}

fn utc(time: SystemTime) -> String {
    let stamp = format_utc_filename_stamp(time);
    let micros = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_micros();
    format!(
        "{}-{}-{}T{}:{}:{}.{micros:06}Z",
        &stamp[..4],
        &stamp[4..6],
        &stamp[6..8],
        &stamp[9..11],
        &stamp[11..13],
        &stamp[13..]
    )
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Row<'a> {
    Header {
        format: &'static str,
        schema_version: u32,
        app_version: &'static str,
        created_utc: String,
        monotonic_epoch_utc: String,
        timing_unit: &'static str,
        snapshot: bool,
    },
    Source {
        source: &'a Source,
    },
    Record {
        sequence: u64,
        elapsed_us: u64,
        connection_id: u64,
        data: Report<'a>,
    },
    Gap {
        count: u64,
    },
    End {
        summary: HidLogStats,
    },
}

#[derive(Serialize)]
struct Report<'a> {
    kind: &'static str,
    direction: HidLogDirection,
    bytes: &'a [u8],
    length: usize,
    framing: &'static str,
    transferred: Option<usize>,
    error: Option<&'a str>,
}

struct LogWriter {
    output: BufWriter<File>,
    sources: HashSet<u64>,
    stats: HidLogStats,
}

impl LogWriter {
    fn new(file: File, epoch: SystemTime, snapshot: bool) -> io::Result<Self> {
        let mut writer = Self {
            output: BufWriter::new(file),
            sources: HashSet::new(),
            stats: HidLogStats::default(),
        };
        writer.row(Row::Header {
            format: "slimenrf-hidlog",
            schema_version: 1,
            app_version: env!("CARGO_PKG_VERSION"),
            created_utc: utc(SystemTime::now()),
            monotonic_epoch_utc: utc(epoch),
            timing_unit: "microseconds",
            snapshot,
        })?;
        if !snapshot {
            writer.output.flush()?;
        }
        Ok(writer)
    }

    fn row(&mut self, row: Row<'_>) -> io::Result<()> {
        serde_json::to_writer(&mut self.output, &row)?;
        self.output.write_all(b"\n")
    }

    fn record(&mut self, entry: &HidLogEntry) -> io::Result<()> {
        let connection_id = entry.source.connection_id();
        if self.sources.insert(connection_id) {
            self.row(Row::Source {
                source: &entry.source.0,
            })?;
            self.stats.sources += 1;
        }
        // v1 stores native writes, including the unnumbered report ID even for payload-only callers.
        let mut native = [0; hid::HID_REPORT_SIZE + 1];
        let mut bytes = entry.bytes.as_ref();
        if entry.direction == HidLogDirection::Out && bytes.len() == hid::HID_REPORT_SIZE {
            native[1..].copy_from_slice(bytes);
            bytes = &native;
        }
        self.row(Row::Record {
            sequence: entry.seq,
            elapsed_us: entry.elapsed_us,
            connection_id,
            data: Report {
                kind: "report",
                direction: entry.direction,
                bytes,
                length: bytes.len(),
                framing: match entry.direction {
                    HidLogDirection::In => "native_input",
                    HidLogDirection::Out => "report_id_prefix",
                },
                transferred: entry.error.is_none().then_some(bytes.len()),
                error: entry.error.as_deref(),
            },
        })?;
        self.stats.records += 1;
        self.stats.reports += 1;
        self.stats.bytes += bytes.len() as u64;
        Ok(())
    }

    fn gap(&mut self, count: u64) -> io::Result<()> {
        if count > 0 {
            self.row(Row::Gap { count })?;
            self.stats.dropped += count;
        }
        Ok(())
    }

    fn drain(mut self, receiver: mpsc::Receiver<Pending>) -> io::Result<HidLogStats> {
        for (count, entry) in receiver {
            self.gap(count)?;
            let Some(entry) = entry else { break };
            self.record(&entry)?;
        }
        self.finish()
    }

    fn finish(mut self) -> io::Result<HidLogStats> {
        self.row(Row::End {
            summary: self.stats,
        })?;
        self.output.flush()?;
        self.output.get_ref().sync_data()?;
        Ok(self.stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use HidLogCategory::{
        Command, CommandAck, Console, FirmwareInfo, Info, Ota, Pose, Registration, Status,
        TrackerEvent,
    };
    use HidLogDirection::{In, Out};
    use serde_json::{Value, json};
    use std::path::PathBuf;

    fn destination() -> PathBuf {
        std::env::temp_dir().join(format!(
            "dangofbt-test-{}-{}.hidlog",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn rows(path: &Path) -> Vec<Value> {
        let contents = fs::read_to_string(path).unwrap();
        fs::remove_file(path).unwrap();
        contents
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn ring_evicts_oldest_and_pages_forward() {
        let bus = HidLogBus::new();
        let source = HidLogSource::console(None, None);
        for _ in 0..4100 {
            bus.record_report(source.clone(), In, &[0; 64], None);
        }
        let entries = bus.query(HidLogQuery::default());
        assert_eq!(entries.len(), 4096);
        assert_eq!(entries[0].seq, 5);
        assert_eq!(entries.last().unwrap().seq, 4100);
        let page = bus.query(HidLogQuery {
            after_seq: 4097,
            limit: 2,
            ..Default::default()
        });
        assert_eq!((page[0].seq, page[1].seq, page.len()), (4098, 4099, 2));
        assert_eq!(page[0].summaries[0].category, Console);
        let path = destination();
        let stats = bus.export_recent_to_path(&path).unwrap();
        assert_eq!((stats.records, stats.dropped), (4096, 4));
        let log = rows(&path);
        assert_eq!(log[1], json!({"type": "gap", "count": 4}));
        assert_eq!(log[3]["sequence"], 5);
        assert_eq!(log.last().unwrap()["summary"]["dropped"], 4);
    }

    #[test]
    fn oversized_reports_are_rejected_without_truncation_or_phantom_usb_ids() {
        let bus = HidLogBus::new();
        let source = HidLogSource::raw(None, None);
        bus.record_report(source.clone(), In, &[1; 66], None);
        bus.record_report(source, Out, &[0; 65], None);
        let entries = bus.query(HidLogQuery::default());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].seq, 1);
        assert_eq!(entries[0].bytes.as_ref(), [0; 65]);
        let path = destination();
        let stats = bus.export_recent_to_path(&path).unwrap();
        assert_eq!((stats.reports, stats.bytes), (1, 65));
        let log = rows(&path);
        assert_eq!(log[1]["source"]["vendor_id"], 0);
        assert_eq!(log[1]["source"]["product_id"], 0);
    }

    #[test]
    fn negotiated_mode_and_direction_disambiguate_control_bytes() {
        let source = HidLogSource::main(None, None);
        source.set_protocol(HidProtocolVersion::V3);
        let mut native = [0; 65];
        native[1..4].copy_from_slice(&[0xf4, 50, 7]);
        assert_eq!(
            summarize(&source, Out, &native)[0],
            HidLogSummary::new(Command, Some(7))
        );
        source.set_protocol(HidProtocolVersion::LegacyV2);
        assert_eq!(summarize(&source, Out, &native)[0].category, Ota);
        #[cfg(feature = "v3")]
        {
            let mut basic = [0xaa; 64];
            basic[..17].copy_from_slice(&[0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3]);
            assert_eq!(
                summarize(&source, In, &basic)[0],
                HidLogSummary::new(Info, None)
            );
        }
        let mut unknown = [0; 16];
        unknown[..3].copy_from_slice(&[0x42, 50, 7]);
        for bytes in [unknown, [254; 16]] {
            assert_eq!(
                summarize(&source, In, &bytes)[0],
                HidLogSummary::new(HidLogCategory::Other, None)
            );
        }
    }

    #[test]
    fn filter_requires_slot_and_category_on_one_record_in_a_bundle() {
        let bus = HidLogBus::new();
        let a = HidLogSource::main(Some("A"), None);
        let b = HidLogSource::main(Some("B"), None);
        a.set_protocol(HidProtocolVersion::LegacyV2);
        b.set_protocol(HidProtocolVersion::LegacyV2);
        let mut input = [0; 64];
        input[..2].copy_from_slice(&[1, 2]);
        input[16..18].copy_from_slice(&[3, 5]);
        input[32..34].copy_from_slice(&[255, 6]);
        input[48..50].copy_from_slice(&[0, 7]);
        bus.record_report(a.clone(), In, &input, None);
        bus.record_report(b, In, &input, None);
        bus.record_report(a, Out, &[0xfe, 1, 0x11, 0, 5], None);
        let query = HidLogQuery {
            receiver_serial: Some("A"),
            direction: Some(In),
            tracker_slot: Some(5),
            ..Default::default()
        };
        let entries = bus.query(query);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].seq, 1);
        assert_eq!(entries[0].bytes.as_ref(), input);
        assert!(
            bus.query(HidLogQuery {
                category: Some(Pose),
                ..query
            })
            .is_empty()
        );
        for (category, slot) in [(Pose, 2), (Status, 5), (Registration, 6), (Info, 7)] {
            let matches = bus.query(HidLogQuery {
                category: Some(category),
                tracker_slot: Some(slot),
                ..query
            });
            assert_eq!(matches.len(), 1);
        }
    }

    #[test]
    fn control_envelopes_distinguish_ack_event_and_firmware() {
        let source = HidLogSource::main(None, None);
        source.set_protocol(HidProtocolVersion::LegacyV2);
        let mut bytes = [0; 64];
        bytes[..3].copy_from_slice(&[251, 1, 220]);
        bytes[16..21].copy_from_slice(&[251, 0, 225, 1, 9]);
        bytes[32..34].copy_from_slice(&[0xf1, 4]);
        bytes[48..50].copy_from_slice(&[0xf7, 0xfe]);
        assert_eq!(
            summarize(&source, In, &bytes).as_ref(),
            [
                HidLogSummary::new(CommandAck, None),
                HidLogSummary::new(TrackerEvent, Some(9)),
                HidLogSummary::new(FirmwareInfo, Some(4)),
                HidLogSummary::new(Ota, None),
            ]
        );
        let mut command = [0; 65];
        command[1..6].copy_from_slice(&[254, 3, 0x11, 0, 5]);
        for payload in [&command[..], &command[1..]] {
            assert_eq!(
                summarize(&source, Out, payload)[0],
                HidLogSummary::new(Command, Some(5))
            );
        }
    }

    #[cfg(feature = "v3")]
    #[test]
    fn negotiated_v3_does_not_read_sequence_as_legacy_type() {
        let source = HidLogSource::main(None, None);
        source.clone().set_protocol(HidProtocolVersion::V3);
        let mut bytes = [0; 64];
        bytes[..3].copy_from_slice(&[3, 9, 2]);
        bytes[11..15].copy_from_slice(&[4, 8, 5, 42]);
        assert_eq!(
            summarize(&source, In, &bytes).as_ref(),
            [
                HidLogSummary::new(Pose, Some(2)),
                HidLogSummary::new(Status, Some(5)),
            ]
        );
    }

    #[test]
    fn snapshot_is_no_clobber_and_uses_native_v1_framing() {
        let bus = HidLogBus::default();
        let path = destination();
        let source = HidLogSource::main(Some("RX"), Some((0x1209, 0x7692)));
        let mut output = [0; 65];
        output[1..4].copy_from_slice(&[254, 3, 220]);
        bus.record_report(source.clone(), In, &[7; 64], None);
        bus.record_report(source.clone(), Out, &output, Some("write failed"));
        bus.record_report(source.clone(), Out, &output[1..], None);
        let stats = bus.export_recent_to_path(&path).unwrap();
        bus.record_report(source.clone(), In, &[1; 64], None);
        assert_eq!(
            bus.export_recent_to_path(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let log = rows(&path);
        assert_eq!(log.len(), 6);
        assert_eq!(log[0]["type"], "header");
        assert_eq!(log[0]["format"], "slimenrf-hidlog");
        assert_eq!(log[0]["schema_version"], 1);
        assert_eq!(log[0]["timing_unit"], "microseconds");
        assert_eq!(log[0]["snapshot"], true);
        assert_eq!(log[0]["monotonic_epoch_utc"], utc(bus.epoch_utc));
        assert_eq!(utc(UNIX_EPOCH), "1970-01-01T00:00:00.000000Z");
        assert_eq!(log[1]["type"], "source");
        assert_eq!(log[1]["source"]["serial_number"], "RX");
        assert_eq!(log[1]["source"]["interface"], "main");
        assert_eq!(log[1]["source"]["product_id"], 0x7692);
        assert_eq!(log[1]["source"]["connection_id"], source.connection_id());
        assert_eq!(log[2]["connection_id"], source.connection_id());
        assert_eq!(log[2]["type"], "record");
        assert_eq!(log[2]["data"]["framing"], "native_input");
        assert_eq!(log[2]["data"]["direction"], "in");
        assert_eq!(log[2]["data"]["transferred"], 64);
        assert_eq!(
            log[3]["data"],
            json!({
                "kind": "report", "direction": "out", "bytes": &output[..], "length": 65,
                "framing": "report_id_prefix", "transferred": null, "error": "write failed"
            })
        );
        assert_eq!(log[4]["data"]["bytes"], json!(&output[..]));
        assert_eq!(log[4]["data"]["transferred"], 65);
        assert_eq!(
            log[5],
            json!({"type": "end", "summary": {
                "records": 3, "reports": 3, "bytes": 194, "dropped": 0, "sources": 1
            }})
        );
        assert_eq!(log[5]["summary"], json!(stats));
    }

    #[test]
    fn stop_drains_only_the_recording_window_and_joins_before_return() {
        let bus = HidLogBus::new();
        let path = destination();
        let raw = HidLogSource::raw(Some("A"), None);
        let console = HidLogSource::console(Some("A"), None);
        bus.record_report(raw.clone(), In, &[0; 64], None);
        bus.start_recording(&path).unwrap();
        assert!(bus.start_recording(&path).is_err());
        for _ in 0..32 {
            bus.record_report(raw.clone(), In, &[0x10; 64], None);
            bus.record_report(console.clone(), Out, &[0; 65], None);
        }
        let stats = bus.stop_recording().unwrap();
        bus.record_report(raw, In, &[0; 64], None);
        assert_eq!(stats.sources, 2);
        assert_eq!(stats.reports, 64);
        assert_eq!(stats.dropped, 0);
        let log = rows(&path);
        assert_eq!(log[0]["snapshot"], false);
        let records: Vec<_> = log.iter().filter(|row| row["type"] == "record").collect();
        assert_eq!(records.len(), 64);
        for (i, entry) in records.iter().enumerate() {
            assert_eq!(entry["sequence"], i + 2);
            assert!(entry["elapsed_us"].is_u64());
        }
        assert_eq!(
            log.last().unwrap(),
            &json!({"type": "end", "summary": stats})
        );
        assert!(bus.stop_recording().is_err());
        bus.start_recording(&path).unwrap();
        drop(bus);
        assert_eq!(rows(&path)[1]["summary"]["records"], 0);
    }

    #[test]
    fn full_queue_reports_trailing_losses_before_end() {
        let path = destination();
        let bus = HidLogBus::new();
        bus.record_report(HidLogSource::raw(None, None), In, &[1; 64], None);
        let entry = &bus.query(HidLogQuery::default())[0];
        let writer = LogWriter::new(File::create_new(&path).unwrap(), UNIX_EPOCH, false).unwrap();
        let (sender, receiver) = mpsc::sync_channel(1);
        let (release, gate) = mpsc::channel();
        let worker = thread::spawn(move || {
            gate.recv().unwrap();
            writer.drain(receiver)
        });
        let mut recording = Recording {
            sender,
            dropped: 0,
            worker,
        };
        for _ in 0..4 {
            recording.push(entry);
        }
        release.send(()).unwrap();
        let stats = recording.finish().unwrap();
        assert_eq!((stats.reports, stats.dropped), (1, 3));
        let log = rows(&path);
        assert_eq!(log[3], json!({"type": "gap", "count": 3}));
        assert_eq!(log[4]["summary"]["dropped"], 3);
    }

    #[test]
    fn on_demand_bus_skips_reports_until_queried_and_drains_after_lease() {
        let bus = HidLogBus::new_on_demand_with_lease_ms(20);
        let source = HidLogSource::console(Some("RX"), None);
        for _ in 0..8 {
            bus.record_report(source.clone(), In, &[0; 64], None);
        }
        assert_eq!(bus.state.lock().unwrap().entries.capacity(), 0);
        assert!(bus.query(HidLogQuery::default()).is_empty());

        bus.record_report(source.clone(), In, &[1; 64], None);
        let first = bus.query(HidLogQuery::default());
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].seq, 1);

        thread::sleep(std::time::Duration::from_millis(35));
        bus.record_report(source.clone(), In, &[2; 64], None);
        {
            let state = bus.state.lock().unwrap();
            assert!(state.entries.is_empty());
            assert_eq!(state.entries.capacity(), 0);
        }

        // Re-arming resumes with strictly increasing sequence numbers.
        assert!(bus.query(HidLogQuery::default()).is_empty());
        bus.record_report(source, In, &[3; 64], None);
        let resumed = bus.query(HidLogQuery::default());
        assert_eq!(resumed.len(), 1);
        assert_eq!(resumed[0].seq, 2);
    }

    #[test]
    fn on_demand_bus_captures_during_recording_without_prior_query() {
        let bus = HidLogBus::new_on_demand_with_lease_ms(20);
        let path = destination();
        let source = HidLogSource::raw(Some("RX"), None);
        bus.record_report(source.clone(), In, &[0x10; 64], None);
        bus.start_recording(&path).unwrap();
        bus.record_report(source.clone(), In, &[0x10; 64], None);
        let stats = bus.stop_recording().unwrap();
        assert_eq!(stats.reports, 1);
        let entries = bus.query(HidLogQuery::default());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].seq, 1);
        let _ = rows(&path);
    }
}
