use std::fmt::Write;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use dangofbt_protocol::hid::{self, HidProtocolVersion, Packet, ReportPackets, TrackerData};
use dangofbt_protocol::{hid_cmd, hid_console, hid_ota};
use dangofbt_slimenrf_recording::capture::Gyro;
use dangofbt_slimenrf_recording::capture::protocol::{ParsedReport, parse_hid};
use dangofbt_transport_slimenrf::{
    HidLogBus, HidLogCategory, HidLogDirection, HidLogEntry, HidLogInterface, HidLogQuery,
    HidLogStats,
};
use serde::Serialize;

const PAGE_LIMIT: usize = 256;

/// Route recording commands for a shared bus through one service. Dropping it stops its recording.
#[derive(Debug)]
pub struct HidLogService {
    bus: Arc<HidLogBus>,
    last_seq: AtomicU64,
    recording: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HidLogSnapshot {
    pub entries: Vec<HidLogRow>,
    pub total: u64,
    pub dropped: u64,
    pub recording: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HidLogRow {
    pub seq: u64,
    pub elapsed_us: u64,
    pub receiver_serial: Option<String>,
    pub connection_id: u64,
    pub interface: HidLogInterface,
    pub direction: HidLogDirection,
    pub hex: String,
    pub error: Option<String>,
    pub summaries: Vec<HidLogPacket>,
    pub decoded: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HidLogPacket {
    pub category: &'static str,
    pub tracker_slot: Option<u8>,
}

impl HidLogService {
    pub fn new(bus: Arc<HidLogBus>) -> Self {
        Self {
            bus,
            last_seq: AtomicU64::new(0),
            recording: false,
        }
    }

    pub fn snapshot(&self, query: HidLogQuery<'_>) -> HidLogSnapshot {
        let page = self.bus.query(HidLogQuery {
            limit: query.limit.min(PAGE_LIMIT),
            ..query
        });
        let after_seq = self
            .last_seq
            .load(Ordering::Relaxed)
            .max(page.last().map_or(0, |entry| entry.seq));
        let tail = HidLogQuery {
            after_seq,
            ..Default::default()
        };
        let total = self
            .bus
            .query(tail)
            .last()
            .map_or(after_seq, |entry| entry.seq);
        self.last_seq.fetch_max(total, Ordering::Relaxed);
        let dropped = total.saturating_sub(tail.limit as u64);
        let entries = page
            .iter()
            .map(|entry| HidLogRow::from(entry.as_ref()))
            .collect();
        HidLogSnapshot {
            entries,
            total,
            dropped,
            recording: self.recording,
        }
    }

    pub fn export_recent(&self, path: &Path) -> io::Result<HidLogStats> {
        self.bus.export_recent_to_path(path)
    }

    pub fn start_recording(&mut self, path: &Path) -> io::Result<()> {
        self.bus.start_recording(path)?;
        self.recording = true;
        Ok(())
    }

    pub fn stop_recording(&mut self) -> io::Result<HidLogStats> {
        self.recording = false;
        self.bus.stop_recording()
    }
}

impl Drop for HidLogService {
    fn drop(&mut self) {
        if self.recording {
            let _ = self.stop_recording();
        }
    }
}

impl From<&HidLogEntry> for HidLogRow {
    fn from(entry: &HidLogEntry) -> Self {
        let mut hex = String::with_capacity(entry.bytes.len() * 3);
        for byte in &entry.bytes {
            if !hex.is_empty() {
                hex.push(' ');
            }
            write!(hex, "{byte:02X}").expect("writing to a String cannot fail");
        }
        let summaries = entry
            .summaries
            .iter()
            .map(|packet| HidLogPacket {
                category: match packet.category {
                    HidLogCategory::Pose => "pose",
                    HidLogCategory::Info => "info",
                    HidLogCategory::Status => "status",
                    HidLogCategory::Registration => "registration",
                    HidLogCategory::Command => "command",
                    HidLogCategory::CommandAck => "commandAck",
                    HidLogCategory::TrackerEvent => "trackerEvent",
                    HidLogCategory::FirmwareInfo => "firmwareInfo",
                    HidLogCategory::Ota => "ota",
                    HidLogCategory::Console => "console",
                    HidLogCategory::Other => "other",
                },
                tracker_slot: packet.tracker_slot,
            })
            .collect();
        Self {
            seq: entry.seq,
            elapsed_us: entry.elapsed_us,
            receiver_serial: entry.source.receiver_serial().map(str::to_owned),
            connection_id: entry.source.connection_id(),
            interface: entry.source.interface(),
            direction: entry.direction,
            hex,
            error: entry.error.clone(),
            summaries,
            decoded: decode_report(entry),
        }
    }
}

fn decode_report(entry: &HidLogEntry) -> Vec<String> {
    let bytes = match entry.bytes.as_ref() {
        [0, payload @ ..] if payload.len() == hid::HID_REPORT_SIZE => payload,
        bytes => bytes,
    };
    match (entry.source.interface(), entry.direction) {
        (HidLogInterface::Raw, _) => vec![raw_line(bytes)],
        (HidLogInterface::Console, direction) => vec![console_line(direction, bytes)],
        (HidLogInterface::Main, HidLogDirection::Out) => {
            let category = entry
                .summaries
                .first()
                .map_or(HidLogCategory::Other, |s| s.category);
            vec![output_line(bytes, category)]
        }
        (HidLogInterface::Main, HidLogDirection::In) => input_lines(entry, bytes),
    }
}

fn unknown(bytes: &[u8]) -> String {
    match bytes.first() {
        Some(id) => format!("Unknown or incomplete 0x{id:02X}  len={}", bytes.len()),
        None => "Empty report".into(),
    }
}

fn input_lines(entry: &HidLogEntry, bytes: &[u8]) -> Vec<String> {
    use HidLogCategory::*;
    let (chunks, tail) = bytes.as_chunks::<16>();
    let records = chunks
        .iter()
        .filter(|r| r[0] != 0xf8 && **r != [254; 16] && **r != [0; 16]);
    // The source's negotiated mode can change after capture. Prefer legacy on an exact tie.
    let legacy = records.clone().map(|r| match r[0] {
        0 => (Info, Some(r[1])),
        1 | 2 | 4 | 7 => (Pose, Some(r[1])),
        3 | 5 | 6 => (Status, Some(r[1])),
        255 => (Registration, Some(r[1])),
        hid::RCV_HID_TYPE_CMD_ACK
            if r[1] == 0
                && matches!(
                    r[2],
                    hid::RCV_HID_OP_TRACKER_EVENT | hid::RCV_HID_OP_TRACKER_OBSERVATION
                ) =>
        {
            (TrackerEvent, Some(r[4]))
        }
        hid::RCV_HID_TYPE_CMD_ACK => (CommandAck, None),
        0xf0 | 0xf1 => (FirmwareInfo, None),
        0xf2..=0xf7 => (Ota, None),
        hid::RCV_HID_TYPE_CMD => (Command, None),
        _ => (Other, None),
    });
    let matches_legacy = legacy.eq(entry.summaries.iter().map(|s| {
        let slot = match s.category {
            Info | Pose | Status | Registration | TrackerEvent => s.tracker_slot,
            _ => None,
        };
        (s.category, slot)
    }));
    let mut lines = Vec::with_capacity(entry.summaries.len());
    if !matches_legacy && let Ok(packets) = ReportPackets::new(HidProtocolVersion::V3, bytes) {
        for packet in packets {
            if matches!(
                packet,
                Packet::Tracker {
                    data: TrackerData::Rssi(0),
                    ..
                }
            ) {
                continue;
            }
            lines.push(packet_line(packet, true));
        }
        if !lines.is_empty() {
            return lines;
        }
    }
    lines.extend(records.map(legacy_line));
    if !tail.is_empty() {
        lines.push(unknown(tail));
    } else if lines.is_empty() {
        lines.push(if bytes.is_empty() {
            unknown(bytes)
        } else {
            "Padding".into()
        });
    }
    lines
}

fn legacy_line(record: &[u8; 16]) -> String {
    if let Some(packet) = ReportPackets::new(HidProtocolVersion::LegacyV2, record)
        .ok()
        .and_then(|mut packets| packets.next())
    {
        return packet_line(packet, false);
    }
    match record[0] {
        hid::RCV_HID_TYPE_CMD_ACK => match hid_cmd::decode_ack(record) {
            Ok(ack) => format!(
                "Ack seq={}  op=0x{:02X}  status={:?}  payload={:?}",
                ack.seq, ack.opcode, ack.status, ack.payload
            ),
            Err(_) => format!(
                "Invalid ACK/event  seq={}  op=0x{:02X}",
                record[1], record[2]
            ),
        },
        0xf1 => {
            let mut line = format!("FW Info #{}  chunk={}", record[1], record[2]);
            if record[2] == 0 {
                write!(line, "  fw={}.{}.{}", record[3], record[4], record[5]).unwrap();
            } else if (1..=4).contains(&record[2]) {
                let text = &record[3..if record[2] == 4 { 12 } else { 16 }];
                let board = text.split(|&b| b == 0).next().unwrap();
                if !board.is_empty() {
                    write!(line, "  board={:?}", String::from_utf8_lossy(board)).unwrap();
                }
            }
            line
        }
        0xf4 => {
            let status = hid_ota::OtaStatus::decode(record).unwrap();
            format!(
                "OTA Status #{}  code={:?}  offset={}  ring={}  next_seq={}  targets={}  detail={:?}",
                status.target_id,
                status.code,
                status.bytes_written,
                status.ring_count,
                status.next_seq,
                status.target_count,
                status.begin_detail
            )
        }
        _ => unknown(record),
    }
}

fn packet_line(packet: Packet<'_>, v3: bool) -> String {
    match packet {
        Packet::Dongle { sequence, info } => format!("Dongle seq={sequence}  {info:?}"),
        Packet::DongleEventsAck(ack) => format!(
            "DongleEventsAck seq={}  status={}  version={}  caps=0x{:02X}  lease={} ms  filter={}  active={}  mask=0x{:02X}",
            ack.seq,
            ack.status,
            ack.version,
            ack.capabilities,
            ack.lease_ms,
            ack.filter,
            ack.active,
            ack.kind_mask
        ),
        Packet::Tracker {
            slot,
            sequence,
            data,
        } => {
            let mut line = tracker_line(slot, data);
            if v3 {
                write!(line, "  seq={sequence}").unwrap();
            }
            line
        }
    }
}

fn telemetry_fields(line: &mut String, t: hid::Telemetry) {
    if let Some(level) = t.battery_level {
        write!(line, "  batt={:.0}%", level * 100.0).unwrap();
    }
    if let Some(volts) = t.volts {
        if t.battery_level.is_some() {
            write!(line, " ({volts:.2}V)").unwrap();
        } else {
            write!(line, "  voltage={volts:.2}V").unwrap();
        }
    }
    if let Some(temp) = t.sensor_temp_c {
        write!(line, "  temp={temp}°C").unwrap();
    }
}

fn pose_line(slot: u8, motion: hid::Motion) -> String {
    let mut line = format!("Pose #{slot}");
    if let Some([x, y, z, w]) = motion.rotation_xyzw {
        write!(line, "  q=({x:.2}, {y:.2}, {z:.2}, {w:.2})").unwrap();
    }
    if let Some([x, y, z]) = motion.acceleration {
        write!(line, "  acc=({x:.2}, {y:.2}, {z:.2}) m/s²").unwrap();
    }
    if let Some([x, y, z]) = motion.magnetometer {
        write!(line, "  mag=({x:.2}, {y:.2}, {z:.2})").unwrap();
    }
    if let Some(sensor) = motion.sensor {
        write!(line, "  sensor={sensor}").unwrap();
    }
    line
}

fn tracker_line(slot: u8, data: TrackerData<'_>) -> String {
    match data {
        TrackerData::LegacyInfo {
            tracker,
            sensor,
            telemetry,
        } => {
            let mut line = format!("Info #{slot}");
            let [a, b, c] = tracker.firmware_version;
            if tracker.firmware_version != [0; 3] {
                write!(line, "  fw={a}.{b}.{c}").unwrap();
            }
            telemetry_fields(&mut line, telemetry);
            if sensor.imu_type != 0 {
                write!(line, "  imu={}", sensor.imu_type).unwrap();
            }
            if tracker.board_type != 0 {
                write!(line, "  board={}", tracker.board_type).unwrap();
            }
            line
        }
        TrackerData::LegacyRegister {
            address: [a, b, c, d, e, f],
            bootloader_version,
        } => {
            let mut line =
                format!("Register #{slot}  addr={a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}");
            if let Some([x, y, z]) = bootloader_version {
                write!(line, "  uf2={x}.{y}.{z}").unwrap();
            }
            line
        }
        TrackerData::LegacyMotion {
            motion,
            telemetry,
            action,
        } => {
            let mut line = pose_line(slot, motion);
            if let Some(t) = telemetry {
                telemetry_fields(&mut line, t);
                if let Some(rssi) = t.rssi_dbm {
                    write!(line, "  rssi={rssi} dBm").unwrap();
                }
            }
            if let Some(action) = action {
                write!(
                    line,
                    "  buttons=0x{:02X}  timeout={} ms",
                    action.buttons, action.timeout_ms
                )
                .unwrap();
            }
            line
        }
        TrackerData::LegacyStatus {
            status,
            rssi_dbm,
            received,
            lost,
        } => format!(
            "Status #{slot}  status={status}  rssi={rssi_dbm} dBm  received={received}  lost={lost}"
        ),
        TrackerData::LegacyRuntime { runtime } => {
            if runtime as i64 > 0 {
                format!(
                    "Runtime #{slot}  battery_runtime={:.2} min",
                    runtime as f64 / 60_000_000.0
                )
            } else {
                format!("Runtime #{slot}  battery_runtime=unknown")
            }
        }
        TrackerData::LegacyAction { action, rssi_dbm } => format!(
            "Action #{slot}  buttons=0x{:02X}  timeout={} ms  rssi={rssi_dbm} dBm",
            action.buttons, action.timeout_ms
        ),
        TrackerData::LegacyTrackerEvent(event) => format!(
            "TrackerEvent #{slot}  {:?}  source={:?}  seq={}  boot={}",
            event.kind, event.source, event.event_seq, event.boot_nonce
        ),
        TrackerData::Motion(motion) => pose_line(slot, motion),
        TrackerData::Rssi(rssi) => format!("Rssi #{slot}  rssi={rssi} dBm"),
        TrackerData::DeviceInfo {
            hardware_id,
            protocol,
            board_revision,
            device_type,
            tracker,
            sensor_count,
        } => {
            let [a, b, c] = tracker.firmware_version;
            format!(
                "DeviceInfo #{slot}  id={hardware_id:016X}  fw={a}.{b}.{c}  board={}  rev={board_revision}  mcu={}  protocol={protocol}  type={device_type}  sensors={sensor_count}",
                tracker.board_type, tracker.mcu_type
            )
        }
        TrackerData::CustomBoardId(board) => format!("CustomBoardId #{slot}  board={board:?}"),
        TrackerData::SensorInfo {
            sensor,
            info,
            target_tps,
        } => format!(
            "SensorInfo #{slot}  sensor={sensor}  imu={}  mag={}  state={}  position={}  tps={target_tps}",
            info.imu_type, info.mag_status, info.state, info.default_body_position
        ),
        TrackerData::DeviceState {
            telemetry,
            device_temp_c,
            state,
            runtime_seconds,
        } => {
            let mut line = format!("DeviceState #{slot}  state={state}");
            telemetry_fields(&mut line, telemetry);
            if let Some(temp) = device_temp_c {
                write!(line, "  device_temp={temp}°C").unwrap();
            }
            if let Some(seconds) = runtime_seconds.filter(|&s| s != 0) {
                write!(line, "  battery_runtime={:.2} min", seconds as f64 / 60.0).unwrap();
            }
            line
        }
        TrackerData::Timeout {
            reason,
            milliseconds,
        } => {
            let mut line = format!("Timeout #{slot}  reason={reason}");
            if let Some(ms) = milliseconds {
                write!(line, "  timeout={ms} ms").unwrap();
            }
            line
        }
        TrackerData::Button { id, state } => format!("Button #{slot}  id={id}  state={state}"),
        TrackerData::TrackerList {
            hardware_id,
            sensor_count,
            state,
        } => format!(
            "TrackerList #{slot}  id={hardware_id:016X}  sensors={sensor_count}  state={state}"
        ),
    }
}

fn target(slot: u8) -> impl std::fmt::Display {
    std::fmt::from_fn(move |f| match slot {
        0xff => f.write_str("All"),
        hid::RECEIVER_OTA_ID => f.write_str("Receiver"),
        _ => write!(f, "#{slot}"),
    })
}

fn output_line(bytes: &[u8], category: HidLogCategory) -> String {
    if bytes.starts_with(&hid::SLIME_HID_SERVER_HELLO) {
        return "Server Hello".into();
    }
    match bytes {
        [hid::RCV_HID_TYPE_CMD, seq, op, _, args @ ..] => command_line(*seq, *op, args),
        [seq, 204, _, _, flag, ..] if category == HidLogCategory::Command => {
            format!("HelloDongle seq={seq}  send_all={flag}")
        }
        [seq, 50, slot, ..] if category == HidLogCategory::Command => {
            format!("HelloTracker {}  seq={seq}", target(*slot))
        }
        [seq, 206, slot, ..] if category == HidLogCategory::Command => {
            format!("ClearPairing {}  seq={seq}", target(*slot))
        }
        [seq, 207, ..] if category == HidLogCategory::Command => {
            format!("SendTrackersList seq={seq}")
        }
        [0xf0, slot, ..] => format!("FW_INFO_REQ {}", target(*slot)),
        [0xf2, slot, a, b, c, d, ..] => {
            let size = u32::from_le_bytes([*a, *b, *c, *d]);
            let mut line = format!("OTA_BEGIN {}  len={size}", target(*slot));
            if let Some(header) = bytes.get(..63) {
                let board = header[13..61].split(|&b| b == 0).next().unwrap();
                let offset = u32::from(u16::from_be_bytes([header[61], header[62]])) << 12;
                write!(
                    line,
                    "  offset={offset}  board={:?}",
                    String::from_utf8_lossy(board)
                )
                .unwrap();
            }
            line
        }
        [0xf3, slot, hi, lo, data @ ..] => {
            let seq = u16::from_be_bytes([*hi, *lo]);
            let offset = usize::from(seq) * hid_ota::OTA_DATA_MAX_PAYLOAD;
            format!(
                "OTA_DATA {}  seq={seq}  offset={offset}  len={} (wire)",
                target(*slot),
                data.len()
            )
        }
        [0xf5, slot, ..] => format!("OTA_COMMIT (Verify) {}", target(*slot)),
        [0xf6, slot, ..] => format!("OTA_ACTIVATE {}", target(*slot)),
        [0xf7, slot, ..] => format!("OTA_ABORT {}", target(*slot)),
        _ => unknown(bytes),
    }
}

fn command_line(seq: u8, op: u8, args: &[u8]) -> String {
    use hid_cmd::*;
    let name = match op {
        OP_PAIR => "OP_PAIR",
        OP_EXIT_PAIR => "OP_EXIT_PAIR",
        OP_CLEAR => "OP_CLEAR",
        OP_ADD => "OP_ADD",
        OP_REMOVE => "OP_REMOVE",
        OP_LIST => "OP_LIST",
        OP_CHANNEL_SET => "OP_CHANNEL_SET",
        OP_CHANNEL_CLEAR => "OP_CHANNEL_CLEAR",
        OP_RSSI_SCAN => "OP_RSSI_SCAN",
        OP_INFO => "OP_INFO",
        OP_UPTIME => "OP_UPTIME",
        OP_STATS => "OP_STATS",
        OP_RESETSTATS => "OP_RESETSTATS",
        OP_COLLECT_START => "OP_COLLECT_START",
        OP_COLLECT_STOP => "OP_COLLECT_STOP",
        OP_REBOOT => "OP_REBOOT",
        OP_DFU => "OP_DFU",
        OP_TRACKER_CH_ALL => "OP_TRACKER_CH_ALL",
        OP_TRACKER_CH_CLR => "OP_TRACKER_CH_CLR",
        OP_NOP => "OP_NOP",
        OP_COLLECT_BATCH_START => "OP_COLLECT_BATCH_START",
        OP_COLLECT_BATCH_STOP => "OP_COLLECT_BATCH_STOP",
        OP_COLLECT_META => "OP_COLLECT_META",
        hid::RCV_HID_OP_TRACKER_EVENTS => "OP_TRACKER_EVENTS",
        0x01 => "Shutdown",
        0x02 => "CalibrateZro",
        0x03 => "CalibrateAccel",
        0x04 => "Meow",
        0x05 => "Scan",
        0x06 => "MagClear",
        0x07 => "Reboot",
        0x08 => "Clear",
        0x09 => "DfuUf2",
        0x0c => "SensSet",
        0x0d => "SensReset",
        0x0e => "ResetZro",
        0x0f => "ResetAcc",
        0x10 => "ResetBat",
        0x11 => "Identify",
        0x12 => "ResetTcal",
        0x13 => "TcalAutoOn",
        0x14 => "TcalAutoOff",
        0x15 => "FusionReset",
        0x16 => "TcalBootOn",
        0x17 => "TcalBootOff",
        0x18 => "MagCal",
        0x19 => "MagOn",
        0x1a => "MagOff",
        0x1b => "TcalOn",
        0x1c => "TcalOff",
        0x1d => "TdmaOn",
        0x1e => "TdmaOff",
        0x1f => "TestOn",
        0x20 => "TestOff",
        0x21 => "DfuBleOta",
        0x24 => "SensAuto",
        0x25 => "MagAutoOn",
        0x26 => "MagAutoOff",
        0x27 => "TcalHeatStart",
        0x28 => "Wom",
        _ => "Unknown",
    };
    let mut line = format!("CMD seq={seq}  op=0x{op:02X}  ");
    if op <= 0x28 {
        write!(line, "Tracker({name})").unwrap();
    } else {
        line.push_str(name);
    }
    match (op, args) {
        (OP_PAIR, [count, ..]) => write!(line, "  count={count}").unwrap(),
        (OP_CHANNEL_SET | OP_TRACKER_CH_ALL, [channel, ..]) => {
            write!(line, "  channel={channel}").unwrap()
        }
        (hid::RCV_HID_OP_TRACKER_EVENTS, [_, action, slot, mask, ..]) => write!(
            line,
            "  {}  action={action}  mask=0x{mask:02X}",
            target(*slot)
        )
        .unwrap(),
        (0x28, [slot, lo, hi, ..]) => {
            write!(line, "  {}  ", target(*slot)).unwrap();
            match u16::from_le_bytes([*lo, *hi]) {
                0 => line.push_str("Query"),
                0xffff => line.push_str("Clear"),
                0xfffe => line.push_str("Enter"),
                minutes => write!(line, "SetMinutes({minutes})").unwrap(),
            }
        }
        (0..=0x28 | OP_COLLECT_START | OP_COLLECT_META, [slot, ..]) => {
            write!(line, "  {}", target(*slot)).unwrap()
        }
        _ => {}
    }
    line
}

fn raw_line(bytes: &[u8]) -> String {
    let mut line = match parse_hid(bytes) {
        Ok(ParsedReport::Sample { slot, sample }) => {
            let mut line = match sample.gyro {
                Gyro::RatesDps(rates) => format!("Raw Sample #{slot}  gyro={rates:.2?} °/s"),
                Gyro::IntegratedQuat(q) => format!("Raw Quat #{slot}  q={q:.4?}"),
            };
            write!(
                line,
                "  seq={}  acc={:.3?} g  mag={:.3?} G",
                sample.sequence, sample.acceleration_g, sample.magnetic_gauss
            )
            .unwrap();
            if let Some(temp) = sample.temperature_c {
                write!(line, "  temp={temp:.2}°C").unwrap();
            }
            if let Some(rssi) = sample.rssi {
                write!(line, "  rssi={rssi} dBm").unwrap();
            }
            if let Some(ticks) = sample.receiver_ticks {
                write!(line, "  ticks={ticks}").unwrap();
            }
            return line;
        }
        Ok(ParsedReport::Metadata { slot, metadata: m }) => {
            let mut line = format!("Raw Metadata #{slot}");
            if let Some(imu) = m.imu_id {
                write!(line, "  imu={imu}").unwrap();
            }
            if let Some(mag) = m.mag_id {
                write!(line, "  mag={mag}").unwrap();
            }
            for (name, value, unit) in [
                ("gyro_range", m.gyro_range_dps, "°/s"),
                ("acc_range", m.accel_range_g, "g"),
                ("tx", m.raw_tx_hz, "Hz"),
                ("gyro_chip", m.gyro_chip_hz, "Hz"),
                ("gyro_fusion", m.gyro_fusion_hz, "Hz"),
                ("acc", m.accel_hz, "Hz"),
                ("mag", m.mag_hz, "Hz"),
            ] {
                if let Some(value) = value {
                    write!(line, "  {name}={value} {unit}").unwrap();
                }
            }
            line
        }
        Ok(ParsedReport::Calibration { slot, update }) => {
            format!("Raw Calibration #{slot}  {update:?}")
        }
        Err(error) => return error,
    };
    // Metadata and calibration share the receiver trailer, but parse_hid retains it only for samples.
    let rssi = bytes[52] as i8;
    let ticks = u32::from_be_bytes(bytes[53..57].try_into().unwrap());
    write!(line, "  rssi={rssi} dBm  ticks={ticks}").unwrap();
    line
}

fn console_line(direction: HidLogDirection, bytes: &[u8]) -> String {
    use hid_console::ConsoleInFrame::*;
    if direction == HidLogDirection::In {
        return match hid_console::decode_in_report(bytes) {
            Ok(LogData(log)) => format!(
                "Console LOG seq={}  {:?}",
                log.seq,
                String::from_utf8_lossy(log.payload())
            ),
            Ok(ControlAck(ack)) => format!(
                "Console ACK seq={}  op={:?}  status={:?}  state={:?}  session={}",
                ack.seq, ack.op, ack.status, ack.state, ack.session_gen
            ),
            Ok(CmdAck(ack)) => format!(
                "Console ACK seq={}  CMD  status={:?}  len={}",
                ack.seq, ack.status, ack.line_len
            ),
            Ok(ErrorAck(ack)) => format!(
                "Console ACK seq={}  status={:?}  type=0x{:02X}  op={}",
                ack.seq, ack.status, ack.echoed_version_type, ack.echoed_op
            ),
            Err(error) => format!("Console: {error}"),
        };
    }
    if let [kind, seq, flags, len, rest @ ..] = bytes
        && let Some(payload) = rest.get(..usize::from(*len))
    {
        match (*kind, payload) {
            (0x11, [op, ..]) => {
                let name = match op {
                    0 => "QUERY",
                    1 => "SUBSCRIBE",
                    2 => "KEEPALIVE",
                    3 => "UNSUBSCRIBE",
                    _ => "UNKNOWN",
                };
                return format!("Console {name} seq={seq}  op={op}");
            }
            (0x12, data) => {
                return format!(
                    "Console CMD seq={seq}  flags=0x{flags:02X}  {:?}",
                    String::from_utf8_lossy(data)
                );
            }
            _ => {}
        }
    }
    unknown(bytes)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use dangofbt_transport_slimenrf::{
        HidLogDirection::{In, Out},
        HidLogSource,
    };
    use serde_json::{Value, json};
    use tempfile::tempdir;

    use super::*;

    fn decode_main(version: HidProtocolVersion, bytes: &[u8]) -> Vec<String> {
        let bus = HidLogBus::new();
        let source = HidLogSource::main(None, None);
        source.set_protocol(version);
        bus.record_report(source, In, bytes, None);
        decode_report(&bus.query(HidLogQuery::default())[0])
    }

    #[test]
    fn legacy_bundle_uses_tracking_axes_physical_units_and_display_address_order() {
        let mut bytes = [0; 65];
        let data = &mut bytes[1..];
        data[..16].copy_from_slice(&[1, 3, 0, 0, 0, 0, 0, 0, 255, 127, 128, 0, 0, 255, 64, 0]);
        data[16..32].copy_from_slice(&[0, 2, 85, 155, 130, 7, 0, 0, 9, 0, 0, 0, 1, 2, 3, 59]);
        data[32..40].copy_from_slice(&[255, 4, 0xff, 0xee, 0xdd, 0xcc, 0xbb, 0xaa]);
        data[48..50].copy_from_slice(&[5, 6]);
        data[50..58].copy_from_slice(&90_000_000u64.to_le_bytes());
        assert_eq!(
            decode_main(HidProtocolVersion::LegacyV2, &bytes),
            [
                "Pose #3  q=(-0.71, 0.00, 0.00, 0.71)  acc=(1.00, -2.00, 0.50) m/s²",
                "Info #2  fw=1.2.3  batt=85% (4.00V)  temp=26°C  imu=9  board=7",
                "Register #4  addr=AA:BB:CC:DD:EE:FF",
                "Runtime #6  battery_runtime=1.50 min",
            ]
        );
    }

    #[test]
    fn ack_event_ota_and_firmware_records_stay_in_report_order() {
        let mut report = [0; 64];
        report[..5].copy_from_slice(&[251, 3, hid_cmd::OP_STATS, 0, 1]);
        report[16..22].copy_from_slice(&[251, 0, hid::RCV_HID_OP_TRACKER_OBSERVATION, 7, 4, 1]);
        report[29..31].copy_from_slice(&[0x30, 4]);
        report[32..43].copy_from_slice(&[0xf4, 2, 2, 0, 5, 44, 1, 0, 0, 7, 1]);
        report[48..54].copy_from_slice(&[0xf1, 3, 0, 1, 2, 3]);
        let lines = decode_main(HidProtocolVersion::LegacyV2, &report);
        assert_eq!(
            lines[0],
            "Ack seq=3  op=0xD4  status=Ok  payload=Stats { enabled: true }"
        );
        assert!(lines[1].starts_with("TrackerEvent #4  Power(Wake)  source=Receiver"));
        assert!(lines[2].contains("OTA Status #2  code=Receiving  offset=300  ring=7  next_seq=5"));
        assert_eq!(lines[3], "FW Info #3  chunk=0  fw=1.2.3");
    }

    #[test]
    fn v3_padded_bundle_distinguishes_sequence_from_legacy_type() {
        let mut report = [0; 64];
        report[..9].copy_from_slice(&[1, 10, 3, 128, 0, 0, 0, 0, 0]);
        report[9..18].copy_from_slice(&[2, 8, 3, 41, 3, 20, 4, 1, 2]);
        report[18..22].copy_from_slice(&[0, 8, 0, 0]);
        assert_eq!(
            decode_main(HidProtocolVersion::V3, &report),
            [
                "Pose #3  acc=(1.00, 0.00, 0.00) m/s²  seq=1",
                "Rssi #3  rssi=-41 dBm  seq=2",
                "Button #4  id=1  state=2  seq=3",
            ]
        );
    }

    #[test]
    fn v3_device_state_uses_seconds_even_on_a_legacy_sized_report() {
        let report = [3, 18, 5, 80, 155, 21, 19, 1, 90, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            decode_main(HidProtocolVersion::V3, &report),
            [
                "DeviceState #5  state=1  batt=80% (4.00V)  temp=19°C  device_temp=21°C  battery_runtime=1.50 min  seq=3"
            ]
        );
    }

    #[test]
    fn short_legacy_suffix_does_not_reinterpret_a_complete_record() {
        let mut report = [0; 18];
        report[..3].copy_from_slice(&[3, 9, 7]);
        report[15..].copy_from_slice(&[65, 0xfb, 1]);
        let lines = decode_main(HidProtocolVersion::LegacyV2, &report);
        assert!(lines[0].starts_with("Status #9  status=7  rssi=-65 dBm"));
        assert_eq!(lines[1], "Unknown or incomplete 0xFB  len=2");
        assert_eq!(
            decode_main(HidProtocolVersion::V3, &[1, 20]),
            ["Unknown or incomplete 0x01  len=2"]
        );
    }

    #[test]
    fn captured_category_disambiguates_v3_sequences_and_legacy_control_records() {
        let bus = HidLogBus::new();
        let source = HidLogSource::main(None, None);
        source.set_protocol(HidProtocolVersion::V3);
        let mut native = [0; 65];
        native[1..4].copy_from_slice(&[0xf4, 50, 7]);
        bus.record_report(source.clone(), Out, &native, None);
        native[1] = 0xf3;
        bus.record_report(source.clone(), Out, &native, None);
        source.set_protocol(HidProtocolVersion::LegacyV2);
        bus.record_report(source.clone(), Out, &native, None);
        let mut ack = [0; 16];
        ack[..3].copy_from_slice(&[251, 205, 2]);
        bus.record_report(source, In, &ack, None);
        let entries = bus.query(HidLogQuery::default());
        assert_eq!(decode_report(&entries[0]), ["HelloTracker #7  seq=244"]);
        assert_eq!(decode_report(&entries[1]), ["HelloTracker #7  seq=243"]);
        assert!(decode_report(&entries[2])[0].starts_with("OTA_DATA #50"));
        assert_eq!(
            decode_report(&entries[3]),
            ["Ack seq=205  op=0x02  status=Ok  payload=None"]
        );
    }

    #[test]
    fn wom_values_distinguish_operations_from_timeouts() {
        for (value, label) in [
            (0u16, "Query"),
            (0xffff, "Clear"),
            (0xfffe, "Enter"),
            (300, "SetMinutes(300)"),
        ] {
            let [lo, hi] = value.to_le_bytes();
            assert_eq!(
                command_line(50, 0x28, &[4, lo, hi]),
                format!("CMD seq=50  op=0x28  Tracker(Wom)  #4  {label}")
            );
        }
    }

    #[test]
    fn commands_distinguish_all_trackers_from_a_slot_and_receiver() {
        use hid_cmd::{HidCommand, ReceiverTarget, TrackerCommand};
        let cmd = HidCommand::Tracker {
            target: ReceiverTarget::All,
            command: TrackerCommand::Ping,
        };
        let mut prefixed = [0; 65];
        prefixed[1..].copy_from_slice(&cmd.encode(9).unwrap());
        let bus = HidLogBus::new();
        bus.record_report(HidLogSource::main(None, None), Out, &prefixed, None);
        assert_eq!(
            decode_report(&bus.query(HidLogQuery::default())[0]),
            ["CMD seq=9  op=0x11  Tracker(Identify)  All"]
        );
        assert_eq!(
            output_line(&[254, 4, 0x19, 0, 7], HidLogCategory::Command),
            "CMD seq=4  op=0x19  Tracker(MagOn)  #7"
        );
        assert_eq!(
            output_line(
                &HidCommand::Pair { count: 2 }.encode(1).unwrap(),
                HidLogCategory::Command
            ),
            "CMD seq=1  op=0xC9  OP_PAIR  count=2"
        );
        assert_eq!(
            output_line(&[0xf0, 254], HidLogCategory::FirmwareInfo),
            "FW_INFO_REQ Receiver"
        );
        assert_eq!(
            output_line(&[0xf3, 255, 1, 0, 42, 0], HidLogCategory::Ota),
            "OTA_DATA All  seq=256  offset=15360  len=2 (wire)"
        );
    }

    #[test]
    fn raw_sample_preserves_receiver_ticks_and_wire_units() {
        let mut bytes = [0; 64];
        bytes[..4].copy_from_slice(&[0x10, 4, 1, 2]);
        bytes[4..8].copy_from_slice(&1.5f32.to_le_bytes());
        bytes[48..53].copy_from_slice(&[200, 0, 0, 1, 2]);
        let line = raw_line(&bytes);
        assert!(line.starts_with("Raw Sample #4  gyro=[1.50, 0.00, 0.00] °/s  seq=258"));
        assert!(line.ends_with("rssi=-56 dBm  ticks=258"));
    }

    #[test]
    fn extended_raw_reports_keep_metadata_calibration_and_quaternions_distinct() {
        let mut bytes = [0; 64];
        bytes[..2].copy_from_slice(&[0x12, 5]);
        bytes[10..14].copy_from_slice(&100f32.to_le_bytes());
        bytes[53..57].copy_from_slice(&42u32.to_be_bytes());
        assert_eq!(
            raw_line(&bytes),
            "Raw Metadata #5  imu=0  mag=0  tx=100 Hz  rssi=0 dBm  ticks=42"
        );
        bytes[0] = 0x14;
        bytes[2] = 3;
        bytes[3..7].copy_from_slice(&2f32.to_le_bytes());
        assert!(raw_line(&bytes).starts_with("Raw Calibration #5  Gyro { bias_dps: [2.0,"));
        bytes[0] = 0x13;
        bytes[2..16].fill(0);
        assert_eq!(raw_line(&bytes), "Zero integrated quaternion");
        bytes[16..20].copy_from_slice(&1f32.to_le_bytes());
        let line = raw_line(&bytes);
        assert!(line.starts_with("Raw Quat #5  q=[0.0000, 0.0000, 0.0000, 1.0000]"));
        assert!(line.ends_with("ticks=42"));
    }

    #[test]
    fn console_previews_respect_declared_lengths_and_direction() {
        assert_eq!(
            console_line(Out, &[0x11, 1, 0, 4, 1, 0, 0, 0]),
            "Console SUBSCRIBE seq=1  op=1"
        );
        assert_eq!(
            console_line(Out, &[0x11, 2, 0, 5, 2, 7, 0, 0, 0]),
            "Console KEEPALIVE seq=2  op=2"
        );
        assert_eq!(
            console_line(Out, b"\x12\x03\x01\x04info\0"),
            "Console CMD seq=3  flags=0x01  \"info\""
        );
        assert_eq!(
            console_line(In, b"\x13\x01\0\x03OK\n\0"),
            "Console LOG seq=1  \"OK\\n\""
        );
        assert_eq!(
            console_line(In, &[0x11, 3, 0, 4, 0x12, 0, 4, 0]),
            "Console ACK seq=3  CMD  status=Ok  len=4"
        );
    }

    #[test]
    fn filters_match_one_packet_but_json_keeps_the_whole_report() {
        let bus = Arc::new(HidLogBus::new());
        let service = HidLogService::new(bus.clone());
        let mut bundle = [0; 32];
        bundle[..2].copy_from_slice(&[1, 2]);
        bundle[16..18].copy_from_slice(&[3, 5]);
        for serial in ["A", "B"] {
            let source = HidLogSource::main(Some(serial), None);
            source.set_protocol(HidProtocolVersion::LegacyV2);
            bus.record_report(source, In, &bundle, None);
        }
        let source = HidLogSource::raw(Some("B"), None);
        bus.record_report(source.clone(), Out, &[0x10, 2, 0xaf], Some("disconnected"));
        let query = HidLogQuery {
            receiver_serial: Some("B"),
            tracker_slot: Some(2),
            category: Some(HidLogCategory::Pose),
            direction: Some(In),
            ..Default::default()
        };
        let page = service.snapshot(query);
        assert_eq!((page.total, page.dropped, page.entries.len()), (3, 0, 1));
        let row = &page.entries[0];
        assert_eq!(row.seq, 2);
        assert_eq!(
            json!(row.summaries),
            json!([
                {"category":"pose", "trackerSlot":2},
                {"category":"status", "trackerSlot":5}
            ])
        );
        assert!(
            service
                .snapshot(HidLogQuery {
                    tracker_slot: Some(5),
                    ..query
                })
                .entries
                .is_empty()
        );
        let outgoing = HidLogQuery {
            direction: Some(Out),
            ..query
        };
        let value = serde_json::to_value(service.snapshot(outgoing)).unwrap();
        assert_eq!(
            value["entries"],
            json!([{
                "seq": 3, "elapsedUs": bus.query(outgoing)[0].elapsed_us,
                "receiverSerial": "B", "connectionId": source.connection_id(), "interface": "raw",
                "direction": "out", "hex": "10 02 AF", "error": "disconnected",
                "summaries": [{"category":"pose", "trackerSlot":2}],
                "decoded": ["Raw HID report must be 64 bytes, got 3"]
            }])
        );
    }

    #[test]
    fn pages_are_bounded_and_only_ring_evictions_count_as_dropped() {
        let bus = Arc::new(HidLogBus::new());
        let service = HidLogService::new(bus.clone());
        let source = HidLogSource::console(None, None);
        let capacity = HidLogQuery::default().limit;
        for _ in 0..capacity + 3 {
            bus.record_report(source.clone(), In, &[1], None);
        }
        let page = service.snapshot(HidLogQuery::default());
        assert_eq!((page.total, page.dropped), (capacity as u64 + 3, 3));
        assert_eq!(page.entries.len(), PAGE_LIMIT);
        assert_eq!(page.entries[0].seq, 4);
        let cursor = page.entries.last().unwrap().seq;
        let next = service.snapshot(HidLogQuery {
            after_seq: cursor,
            limit: 1,
            ..Default::default()
        });
        assert_eq!(next.entries.len(), 1);
        assert_eq!(next.entries[0].seq, cursor + 1);
        let empty = service.snapshot(HidLogQuery {
            limit: 0,
            ..Default::default()
        });
        assert!(empty.entries.is_empty());
        assert_eq!((empty.total, empty.dropped), (page.total, 3));
    }

    fn rows(path: &Path) -> Vec<Value> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect()
    }

    #[test]
    fn export_includes_all_recent_reports_and_never_replaces_a_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("recent.hidlog");
        let bus = Arc::new(HidLogBus::new());
        let service = HidLogService::new(bus.clone());
        let source = HidLogSource::console(None, None);
        for _ in 0..=PAGE_LIMIT {
            bus.record_report(source.clone(), In, &[0x41], None);
        }
        let stats = service.export_recent(&path).unwrap();
        assert_eq!(stats.reports, PAGE_LIMIT as u64 + 1);
        let exported = rows(&path);
        assert_eq!(exported[0]["snapshot"], true);
        assert_eq!(exported[2]["data"]["bytes"], json!([65]));
        assert_eq!(exported.last().unwrap()["summary"], json!(stats));
        bus.record_report(source, In, &[0x42], None);
        assert_eq!(
            service.export_recent(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(rows(&path), exported);
    }

    #[test]
    fn unmatched_reports_advance_totals_but_a_future_cursor_does_not() {
        let bus = Arc::new(HidLogBus::new());
        let service = HidLogService::new(bus.clone());
        let query = HidLogQuery {
            after_seq: u64::MAX,
            ..Default::default()
        };
        assert_eq!(service.snapshot(query).total, 0);
        bus.record_report(HidLogSource::console(None, None), In, &[1], None);
        assert_eq!(service.snapshot(query).total, 1);
        bus.record_report(HidLogSource::console(None, None), In, &[2], None);
        let page = service.snapshot(HidLogQuery {
            direction: Some(Out),
            ..Default::default()
        });
        assert!(page.entries.is_empty());
        assert_eq!((page.total, page.dropped), (2, 0));
    }

    #[test]
    fn dropping_the_recording_owner_flushes_and_releases_a_shared_bus() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("owner.hidlog");
        let bus = Arc::new(HidLogBus::new());
        let mut owner = HidLogService::new(bus.clone());
        owner.start_recording(&path).unwrap();
        bus.record_report(HidLogSource::raw(None, None), In, &[1], None);
        drop(owner);
        let log = rows(&path);
        assert_eq!(log.last().unwrap()["summary"]["reports"], 1);
        let mut next = HidLogService::new(bus);
        next.start_recording(&dir.path().join("next.hidlog"))
            .unwrap();
        assert_eq!(next.stop_recording().unwrap().reports, 0);
    }

    #[test]
    fn streaming_records_only_active_interval_and_preserves_state_on_failed_start() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("stream.hidlog");
        let bus = Arc::new(HidLogBus::new());
        let mut service = HidLogService::new(bus.clone());
        let source = HidLogSource::raw(None, None);
        bus.record_report(source.clone(), In, &[1], None);
        service.start_recording(&path).unwrap();
        assert_eq!(
            service
                .start_recording(&dir.path().join("other.hidlog"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(service.snapshot(HidLogQuery::default()).recording);
        bus.record_report(source.clone(), In, &[2], None);
        let stats = service.stop_recording().unwrap();
        bus.record_report(source, In, &[3], None);
        assert!(!service.snapshot(HidLogQuery::default()).recording);
        assert_eq!((stats.reports, stats.dropped), (1, 0));
        assert_eq!(
            service.stop_recording().unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(
            service.start_recording(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(!service.snapshot(HidLogQuery::default()).recording);
        let log = rows(&path);
        assert_eq!(log[0]["snapshot"], false);
        assert_eq!(log[2]["sequence"], 2);
        assert_eq!(log[2]["data"]["bytes"], json!([2]));
        assert_eq!(log[3]["summary"], json!(stats));
    }
}
