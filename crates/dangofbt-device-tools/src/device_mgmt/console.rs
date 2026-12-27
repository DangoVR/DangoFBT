use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_host_core::device_mgmt::{
    DeviceActionError, DeviceLeaseGuard, RssiChannelSample, RssiScanSnapshot,
};
use dangofbt_protocol::rssi_scan::{Recommendation, ScanDecoder, ScanReport};
use dangofbt_transport_slimenrf::{
    HidConsoleLineKind, HidConsoleManager, HidConsoleSessionState, HidConsoleSnapshot,
};

use super::Radio;
#[cfg(feature = "serial")]
use crate::serial_console::{
    SerialDeviceKind, SerialPortInfo, SerialReceiverConsole, enumerate_serial_ports, open_port,
    strip_ansi_csi,
};

const SCAN_TIMEOUT: Duration = Duration::from_secs(60);
const TABLE_IDLE: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(50);

#[cfg(feature = "serial")]
type SerialLines = Box<dyn Iterator<Item = io::Result<String>> + Send>;

/// Access to the CDC console associated with a receiver's USB serial.
#[cfg(feature = "serial")]
pub trait ReceiverConsole: Send + Sync {
    /// Checks association without opening or reserving the port.
    fn available(&self, serial: &str) -> bool;

    /// Write once and return fresh, complete lines. Yield `TimedOut` while idle
    /// and end the stream on disconnect. Dropping the iterator releases the port.
    fn send_line(&self, serial: &str, line: &str) -> Result<SerialLines, DeviceActionError>;
}

#[cfg(feature = "serial")]
fn receiver_port(
    route: Option<dangofbt_transport_slimenrf::ReceiverControlSnapshot>,
    enumerate: impl FnOnce() -> Vec<SerialPortInfo>,
) -> Option<SerialPortInfo> {
    let route = route?;
    if route.remote_forwarded || route.is_direct_tracker() {
        return None;
    }
    let mut matches = enumerate()
        .into_iter()
        .filter(|port| !port.id.starts_with("/dev/tty.") && port.matches_receiver(&route.serial));
    let mut port = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    port.kind = SerialDeviceKind::SlimeNrfReceiver;
    Some(port)
}

#[cfg(feature = "serial")]
impl ReceiverConsole for SerialReceiverConsole {
    fn available(&self, serial: &str) -> bool {
        receiver_port(self.0.snapshot(serial), enumerate_serial_ports).is_some()
    }

    fn send_line(&self, serial: &str, line: &str) -> Result<SerialLines, DeviceActionError> {
        let info = receiver_port(self.0.snapshot(serial), enumerate_serial_ports)
            .ok_or(DeviceActionError::NotConnected)?;
        let mut port = open_port(&info, 115_200).map_err(|e| transport(e.into()))?;
        port.clear(serialport::ClearBuffer::Input)
            .map_err(|e| transport(e.into()))?;
        write_command(&mut port, line)?;
        Ok(Box::new(response_lines(port)))
    }
}

#[cfg(feature = "serial")]
fn write_command(port: &mut impl io::Write, line: &str) -> Result<(), DeviceActionError> {
    if line.trim().is_empty() || line.contains(['\0', '\r', '\n']) {
        return Err(DeviceActionError::InvalidArgument {
            reason: "expected a single console command".into(),
        });
    }
    port.write_all(format!("{line}\r\n").as_bytes())
        .map_err(transport)?;
    port.flush().map_err(transport)
}

#[cfg(feature = "serial")]
fn response_lines(port: impl io::Read) -> impl Iterator<Item = io::Result<String>> {
    use std::io::{BufRead, Read};

    const MAX_LINE_BYTES: usize = 4096;
    let mut reader = io::BufReader::new(port);
    let mut bytes = Vec::new();
    std::iter::from_fn(move || {
        let mut input = reader.by_ref().take((MAX_LINE_BYTES - bytes.len()) as u64);
        match input.read_until(b'\n', &mut bytes) {
            Err(e) => Some(Err(e)),
            Ok(_) if bytes.last() == Some(&b'\n') => {
                let text = String::from_utf8_lossy(&bytes);
                let line = strip_ansi_csi(text.trim_end_matches(['\r', '\n'])).into_owned();
                bytes.clear();
                Some(Ok(line))
            }
            Ok(_) if bytes.len() == MAX_LINE_BYTES => Some(Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "receiver console line too long",
            ))),
            Ok(_) => None,
        }
    })
}

#[derive(Default)]
pub(super) struct Consoles {
    hid: Option<Arc<HidConsoleManager>>,
    #[cfg(feature = "slimenrf-hid")]
    opened: Mutex<HashMap<String, Arc<HidConsoleManager>>>,
    #[cfg(feature = "serial")]
    serial: Option<Arc<dyn ReceiverConsole>>,
    sessions: Mutex<HashMap<Arc<str>, Session>>,
}

#[derive(Default)]
struct Session {
    auto: Option<bool>,
    scan: Arc<Mutex<RssiScanSnapshot>>,
}

enum Response {
    Hid {
        manager: Arc<HidConsoleManager>,
        generation: u32,
        cursor: u64,
    },
    #[cfg(feature = "serial")]
    Serial(SerialLines),
}

fn transport(error: io::Error) -> DeviceActionError {
    match error.kind() {
        io::ErrorKind::TimedOut => DeviceActionError::TimedOut,
        io::ErrorKind::NotConnected | io::ErrorKind::BrokenPipe => DeviceActionError::NotConnected,
        io::ErrorKind::NotFound | io::ErrorKind::Unsupported => DeviceActionError::Unsupported,
        _ => DeviceActionError::Transport {
            reason: error.to_string().into(),
        },
    }
}

fn active(manager: &HidConsoleManager, serial: &str) -> Option<HidConsoleSnapshot> {
    manager
        .snapshot(serial)
        .filter(|s| s.state == HidConsoleSessionState::Active)
}

impl Consoles {
    pub(super) fn set_hid(&mut self, manager: Arc<HidConsoleManager>) {
        self.hid = Some(manager);
    }

    #[cfg(feature = "serial")]
    pub(super) fn set_serial(&mut self, console: Arc<dyn ReceiverConsole>) {
        self.serial = Some(console);
    }

    fn existing(&self, serial: &str) -> Option<(Arc<HidConsoleManager>, HidConsoleSnapshot)> {
        if let Some(manager) = &self.hid
            && let Some(snapshot) = active(manager, serial)
        {
            return Some((Arc::clone(manager), snapshot));
        }
        #[cfg(feature = "slimenrf-hid")]
        if let Some(manager) = self.opened.lock().unwrap().get(serial)
            && let Some(snapshot) = active(manager, serial)
        {
            return Some((Arc::clone(manager), snapshot));
        }
        None
    }

    pub(super) fn channels(&self, serial: &str) -> (bool, bool) {
        let hid = if let Some((_, snapshot)) = self.existing(serial) {
            snapshot
                .last_ack
                .is_some_and(|ack| ack.supports_cmd_input())
        } else {
            #[cfg(feature = "slimenrf-hid")]
            {
                dangofbt_transport_slimenrf::enumerate_slimenrf_hid_consoles()
                    .iter()
                    .filter(|info| {
                        info.serial
                            .as_deref()
                            .is_some_and(|s| s.trim().eq_ignore_ascii_case(serial.trim()))
                    })
                    .count()
                    == 1
            }
            #[cfg(not(feature = "slimenrf-hid"))]
            false
        };
        #[cfg(feature = "serial")]
        let cdc = self
            .serial
            .as_ref()
            .is_some_and(|console| console.available(serial));
        #[cfg(not(feature = "serial"))]
        let cdc = false;
        (hid, cdc)
    }

    fn connect(
        &self,
        serial: &str,
    ) -> Result<(Arc<HidConsoleManager>, HidConsoleSnapshot), DeviceActionError> {
        if let Some(session) = self.existing(serial) {
            return Ok(session);
        }
        #[cfg(feature = "slimenrf-hid")]
        {
            let mut manager = HidConsoleManager::new();
            manager.open(serial).map_err(transport)?;
            let snapshot = active(&manager, serial).ok_or(DeviceActionError::NotConnected)?;
            let manager = Arc::new(manager);
            self.opened
                .lock()
                .unwrap()
                .insert(serial.into(), Arc::clone(&manager));
            Ok((manager, snapshot))
        }
        #[cfg(not(feature = "slimenrf-hid"))]
        Err(DeviceActionError::Unsupported)
    }

    fn command(&self, serial: &str, line: &str) -> Result<Response, DeviceActionError> {
        let connection = self.connect(serial).and_then(|(manager, snapshot)| {
            if !snapshot
                .last_ack
                .is_some_and(|ack| ack.supports_cmd_input())
            {
                return Err(DeviceActionError::Unsupported);
            }
            Ok((manager, snapshot))
        });
        // Only fall back before dispatch. A lost ACK does not mean the write failed.
        #[cfg(feature = "serial")]
        if connection.is_err()
            && let Some(console) = &self.serial
            && console.available(serial)
        {
            return console.send_line(serial, line).map(Response::Serial);
        }
        let (manager, snapshot) = connection?;
        let ack = manager.send_line(serial, line).map_err(transport)?;
        if !ack.status.is_ok() || usize::from(ack.line_len) != line.len() {
            return Err(DeviceActionError::Rejected {
                reason: format!(
                    "HID console: {:?}, accepted {} bytes",
                    ack.status, ack.line_len
                )
                .into(),
            });
        }
        Ok(Response::Hid {
            manager,
            generation: snapshot.session_gen,
            cursor: snapshot.lines.back().map_or(0, |line| line.id),
        })
    }

    pub(super) fn send(&self, serial: &str, line: &str) -> Result<(), DeviceActionError> {
        self.command(serial, line).map(drop)
    }

    fn update(&self, serial: &Arc<str>, change: impl FnOnce(&mut Session)) {
        let mut sessions = self.sessions.lock().unwrap();
        if sessions
            .get_key_value(serial)
            .is_some_and(|(key, _)| !Arc::ptr_eq(serial, key))
        {
            sessions.remove(serial);
        }
        change(sessions.entry(Arc::clone(serial)).or_default());
    }

    pub(super) fn snapshot(&self, serial: &Arc<str>) -> (Option<bool>, RssiScanSnapshot) {
        let sessions = self.sessions.lock().unwrap();
        match sessions.get_key_value(serial) {
            Some((key, session)) if Arc::ptr_eq(key, serial) => {
                (session.auto, session.scan.lock().unwrap().clone())
            }
            _ => (None, RssiScanSnapshot::Idle),
        }
    }

    pub(super) fn invalidate_scan_channel(&self, serial: &Arc<str>) {
        let sessions = self.sessions.lock().unwrap();
        if let Some((key, session)) = sessions.get_key_value(serial)
            && Arc::ptr_eq(key, serial)
            && let RssiScanSnapshot::Complete {
                current_channel, ..
            } = &mut *session.scan.lock().unwrap()
        {
            *current_channel = None;
        }
    }

    pub(super) fn set_auto(
        &self,
        serial: &Arc<str>,
        enabled: bool,
    ) -> Result<(), DeviceActionError> {
        self.send(
            serial,
            if enabled {
                "channelauto on"
            } else {
                "channelauto off"
            },
        )?;
        self.update(serial, |session| session.auto = Some(enabled));
        Ok(())
    }

    pub(super) fn start_scan(
        &self,
        radio: Arc<dyn Radio>,
        serial: Arc<str>,
        lease: DeviceLeaseGuard,
    ) -> Result<(), DeviceActionError> {
        let state = Arc::new(Mutex::new(RssiScanSnapshot::Scanning {
            channel_range: None,
            current_channel: None,
            samples: Vec::new(),
            excluded_channels: Vec::new(),
        }));
        self.update(&serial, |session| session.scan = Arc::clone(&state));
        let fail = |err: &DeviceActionError| *state.lock().unwrap() = failed(err);
        let response = self.command(&serial, "rssi_scan").inspect_err(fail)?;
        let output = Arc::clone(&state);
        thread::Builder::new()
            .name("receiver-rssi".into())
            .spawn(move || {
                let result = response.scan(radio.as_ref(), &serial, &output);
                let mut snapshot = output.lock().unwrap();
                *snapshot = result.unwrap_or_else(|err| failed(&err));
                drop(lease);
            })
            .map_err(transport)
            .inspect_err(fail)?;
        Ok(())
    }
}

fn failed(err: &DeviceActionError) -> RssiScanSnapshot {
    RssiScanSnapshot::Failed {
        reason: err.to_string().into(),
    }
}

impl Response {
    fn scan(
        mut self,
        radio: &dyn Radio,
        serial: &Arc<str>,
        output: &Mutex<RssiScanSnapshot>,
    ) -> Result<RssiScanSnapshot, DeviceActionError> {
        let deadline = Instant::now() + SCAN_TIMEOUT;
        let mut decoder = ScanDecoder::new();
        let mut last_scan_line: Option<Instant> = None;
        // A new header or malformed row invalidates the decoder's active report.
        let mut pending = std::sync::Weak::<ScanReport>::new();
        while Instant::now() < deadline {
            let live = radio
                .snapshot(serial)
                .ok_or(DeviceActionError::NotConnected)?;
            if !Arc::ptr_eq(serial, &live.serial) {
                return Err(DeviceActionError::TargetChanged);
            }
            let mut observe = |line: &str| {
                // ScanDecoder invalidates these reports without emitting an error event.
                let message = line.trim();
                if matches!(
                    message,
                    "RSSI scan busy: radio in use"
                        | "RSSI scan could not stop radio"
                        | "RSSI RADIO/frontend cleanup failed; retaining radio owner"
                ) || message.starts_with("RSSI scan home radio restore failed:")
                {
                    return Err(DeviceActionError::Rejected {
                        reason: message.into(),
                    });
                }
                if let Some(scan) = decoder.feed_line(line) {
                    let report = &scan.report;
                    // The decoder emits only usable tables, never a recommendation alone.
                    if report.recommendation != Recommendation::Unknown {
                        let (first, last) = report.channel_range;
                        if report.samples.len() + report.excluded_channels.len()
                            == usize::from(last - first) + 1
                        {
                            return Ok(Some(readings(report, true)));
                        }
                        pending = Arc::downgrade(report);
                        last_scan_line = Some(Instant::now());
                    }
                    *output.lock().unwrap() = readings(report, false);
                } else if !message.is_empty()
                    && !message
                        .trim_start_matches(|c: char| c.is_ascii_digit())
                        .trim_start()
                        .starts_with("(-")
                    && let Some(report) = pending.upgrade()
                {
                    return Ok(Some(readings(&report, true)));
                }
                Ok(None)
            };
            match &mut self {
                Self::Hid {
                    manager,
                    generation,
                    cursor,
                } => {
                    let snapshot =
                        active(manager, serial).ok_or(DeviceActionError::NotConnected)?;
                    if snapshot.session_gen != *generation {
                        return Err(DeviceActionError::TargetChanged);
                    }
                    for line in &snapshot.lines {
                        if line.id <= *cursor {
                            continue;
                        }
                        *cursor = line.id;
                        if !line.boot_replay
                            && line.kind == HidConsoleLineKind::Log
                            && let Some(done) = observe(&line.text)?
                        {
                            return Ok(done);
                        }
                    }
                }
                #[cfg(feature = "serial")]
                Self::Serial(lines) => match lines.next() {
                    Some(Ok(line)) => {
                        if let Some(done) = observe(&line)? {
                            return Ok(done);
                        }
                    }
                    Some(Err(e))
                        if matches!(
                            e.kind(),
                            io::ErrorKind::TimedOut
                                | io::ErrorKind::WouldBlock
                                | io::ErrorKind::Interrupted
                        ) => {}
                    Some(Err(e)) => return Err(transport(e)),
                    None => return Err(DeviceActionError::NotConnected),
                },
            }
            // Firmware prints only preferred channels and has no end marker.
            if last_scan_line.is_some_and(|last| last.elapsed() >= TABLE_IDLE)
                && let Some(report) = pending.upgrade()
            {
                return Ok(readings(&report, true));
            }
            if matches!(self, Self::Hid { .. }) {
                thread::sleep(POLL);
            }
        }
        Err(DeviceActionError::TimedOut)
    }
}

fn readings(report: &ScanReport, complete: bool) -> RssiScanSnapshot {
    let channel_range = Some(report.channel_range);
    let current_channel = report.current_channel;
    let excluded_channels = report.excluded_channels.clone();
    let samples: Vec<_> = report
        .samples
        .iter()
        .map(|s| RssiChannelSample {
            channel: s.channel,
            peak_dbm: s.rssi_dbm,
        })
        .collect();
    if !complete {
        return RssiScanSnapshot::Scanning {
            channel_range,
            current_channel,
            samples,
            excluded_channels,
        };
    }
    RssiScanSnapshot::Complete {
        channel_range,
        current_channel,
        samples,
        excluded_channels,
        recommended_channel: match report.recommendation {
            Recommendation::Channel(sample) => Some(sample.channel),
            Recommendation::None | Recommendation::Unknown => None,
        },
    }
}

#[cfg(test)]
mod tests;
