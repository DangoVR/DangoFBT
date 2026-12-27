//! SlimeNRF HID console (`0xFF01`) session and transport client.

use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_protocol::hid_console::{
    self as codec, ConsoleCmdAck, ConsoleControlAck, ConsoleControlOp, ConsoleControlRequest,
    ConsoleFrameType, ConsoleInFrame, ConsoleLogChunk, ConsoleLogLevel, ConsoleState,
    ConsoleStatus, ConsoleSubscribeFlags,
};

#[cfg(feature = "hid")]
use crate::hid_hardware::{HidConsoleInfo, enumerate_slimenrf_hid_consoles};

/// Reports exclude HIDAPI's synthetic report ID. A timed-out read returns zero.
pub trait HidConsoleTransport: Send + 'static {
    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize>;
    fn write_report(&mut self, buf: &[u8; 64]) -> io::Result<usize>;
    fn serial_number(&self) -> Option<&str>;
}

/// Called on the I/O thread with `true` for output and `false` for input.
pub type HidConsoleTrace = Arc<dyn Fn(bool, &[u8]) + Send + Sync>;

const MAX_LINE_BYTES: usize = 4096;
const MAX_LINES: usize = 2000;
const MAX_COMMAND_BYTES: usize = 127;
const RENEW_INTERVAL: Duration = Duration::from_millis(codec::HID_CONSOLE_LEASE_MS as u64 / 3);
const ACK_TIMEOUT: Duration = Duration::from_secs(1);
const READ_SLICE: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HidConsoleLogLevel {
    #[default]
    All,
    Error,
    Warn,
    Info,
    Debug,
    RawOnly,
}

impl From<HidConsoleLogLevel> for ConsoleLogLevel {
    fn from(level: HidConsoleLogLevel) -> Self {
        match level {
            HidConsoleLogLevel::All => Self::All,
            HidConsoleLogLevel::Error => Self::Error,
            HidConsoleLogLevel::Warn => Self::Warn,
            HidConsoleLogLevel::Info => Self::Info,
            HidConsoleLogLevel::Debug => Self::Debug,
            HidConsoleLogLevel::RawOnly => Self::PrintkOnly,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HidConsoleSessionState {
    Active,
    Stopped,
    Preempted,
    Disconnected(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidConsoleLineKind {
    Log,
    Fragment,
    Truncated,
}

#[derive(Debug, PartialEq, Eq)]
pub struct HidConsoleLine {
    pub id: u64,
    /// Host receipt time in Unix milliseconds, including for replayed lines.
    pub time_ms: u64,
    pub kind: HidConsoleLineKind,
    pub text: String,
    pub boot_replay: bool,
    pub dropped_before: bool,
}

#[derive(Debug, Clone)]
pub struct HidConsoleSnapshot {
    pub state: HidConsoleSessionState,
    pub level: HidConsoleLogLevel,
    pub session_gen: u32,
    pub last_ack: Option<ConsoleControlAck>,
    pub lines: VecDeque<Arc<HidConsoleLine>>,
}

#[derive(Default)]
struct LineAssembler {
    bytes: Vec<u8>,
    next_seq: Option<u8>,
    boot_replay: bool,
    dropped_before: bool,
    after_cr: bool,
    truncated: bool,
}

impl LineAssembler {
    fn push(&mut self, chunk: ConsoleLogChunk, snapshot: &Mutex<HidConsoleSnapshot>) {
        let gap = chunk.dropped_before || self.next_seq.is_some_and(|seq| seq != chunk.seq);
        if gap || chunk.boot_replay != self.boot_replay {
            self.finish(snapshot);
            self.dropped_before = gap;
            self.boot_replay = chunk.boot_replay;
        }
        self.next_seq = Some(chunk.seq.wrapping_add(1));
        for &byte in chunk.payload() {
            let skip_lf = self.after_cr && byte == b'\n';
            self.after_cr = byte == b'\r';
            if skip_lf {
                continue;
            }
            if matches!(byte, b'\r' | b'\n') {
                self.emit(snapshot, HidConsoleLineKind::Log);
            } else if self.bytes.len() < MAX_LINE_BYTES {
                self.bytes.push(byte);
            } else {
                self.truncated = true;
            }
        }
    }

    fn finish(&mut self, snapshot: &Mutex<HidConsoleSnapshot>) {
        if !self.bytes.is_empty() {
            self.emit(snapshot, HidConsoleLineKind::Fragment);
        }
        self.after_cr = false;
        self.next_seq = None;
    }

    fn emit(&mut self, snapshot: &Mutex<HidConsoleSnapshot>, kind: HidConsoleLineKind) {
        let mut text = String::from_utf8_lossy(&self.bytes).into_owned();
        let kind = if self.truncated || text.len() > MAX_LINE_BYTES {
            text.truncate(text.floor_char_boundary(MAX_LINE_BYTES));
            HidConsoleLineKind::Truncated
        } else {
            kind
        };
        self.bytes.clear();
        self.truncated = false;
        let mut snapshot = snapshot.lock().expect("HID console snapshot");
        let lines = &mut snapshot.lines;
        let id = lines.back().map_or(1, |line| line.id + 1);
        if lines.len() == MAX_LINES {
            lines.pop_front();
        }
        lines.push_back(Arc::new(HidConsoleLine {
            id,
            time_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            kind,
            text,
            boot_replay: self.boot_replay,
            dropped_before: std::mem::take(&mut self.dropped_before),
        }));
    }
}

type Reply<T> = mpsc::Sender<io::Result<T>>;

enum Request {
    Command(String, Reply<ConsoleCmdAck>),
    Filter(HidConsoleLogLevel, Reply<()>),
    Stop,
}

#[derive(Debug)]
pub struct HidConsoleSession {
    requests: mpsc::Sender<Request>,
    snapshot: Arc<Mutex<HidConsoleSnapshot>>,
    worker: Option<JoinHandle<io::Result<()>>>,
}

impl HidConsoleSession {
    /// Returns once the worker has queried the receiver and acquired a nonzero lease.
    pub fn start(
        transport: impl HidConsoleTransport,
        level: HidConsoleLogLevel,
        trace: Option<HidConsoleTrace>,
    ) -> io::Result<Self> {
        let snapshot = Arc::new(Mutex::new(HidConsoleSnapshot {
            state: HidConsoleSessionState::Active,
            level,
            session_gen: 0,
            last_ack: None,
            lines: VecDeque::new(),
        }));
        let mut client = ConsoleWorker {
            transport,
            trace,
            snapshot: Arc::clone(&snapshot),
            lines: LineAssembler::default(),
            seq: 0,
            generation: 0,
            preempted: false,
        };
        let (requests, inbox) = mpsc::channel();
        let (ready, result) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("hid-console".into())
            .spawn(move || {
                let lease = match client.open(level) {
                    Ok(lease) => lease,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Ok(());
                    }
                };
                let _ = ready.send(Ok(()));
                let mut result = client.run(inbox, lease);
                if !client.preempted && client.generation != 0 {
                    let request = ConsoleControlRequest::Unsubscribe {
                        session_gen: client.generation,
                    };
                    let release = client.write(&codec::encode_control_request(client.seq, request));
                    result = result.and(release);
                }
                client.lines.finish(&client.snapshot);
                let state = match &result {
                    _ if client.preempted => HidConsoleSessionState::Preempted,
                    Ok(()) => HidConsoleSessionState::Stopped,
                    Err(error) => HidConsoleSessionState::Disconnected(error.to_string()),
                };
                client.snapshot.lock().expect("HID console snapshot").state = state;
                if client.preempted { Ok(()) } else { result }
            })?;
        let session = Self {
            requests,
            snapshot,
            worker: Some(worker),
        };
        result.recv().map_err(|_| closed())??;
        Ok(session)
    }

    fn request<T>(&self, build: impl FnOnce(Reply<T>) -> Request) -> io::Result<T> {
        let (reply, result) = mpsc::channel();
        self.requests.send(build(reply)).map_err(|_| closed())?;
        result.recv().map_err(|_| closed())?
    }

    /// Waits for the receiver's ACK. Its status distinguishes acceptance from e.g. a busy CLI.
    pub fn send_line(&self, line: &str) -> io::Result<ConsoleCmdAck> {
        if line.len() > MAX_COMMAND_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "HID console command exceeds 127 bytes",
            ));
        }
        self.request(|reply| Request::Command(line.to_owned(), reply))
    }

    pub fn set_log_level(&self, level: HidConsoleLogLevel) -> io::Result<()> {
        self.request(|reply| Request::Filter(level, reply))
    }

    pub fn snapshot(&self) -> HidConsoleSnapshot {
        self.snapshot.lock().expect("HID console snapshot").clone()
    }

    pub fn stop(&self) {
        let _ = self.requests.send(Request::Stop);
    }

    pub fn is_finished(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Waits for a stop request, disconnect or preemption to end the worker.
    pub fn join(&mut self) -> io::Result<()> {
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("HID console worker panicked"))??;
        }
        Ok(())
    }
}

impl Drop for HidConsoleSession {
    fn drop(&mut self) {
        self.stop();
        let _ = self.join();
    }
}

fn ack_timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "HID console ACK timed out")
}

fn closed() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "HID console session ended")
}

struct ConsoleWorker<T> {
    transport: T,
    trace: Option<HidConsoleTrace>,
    snapshot: Arc<Mutex<HidConsoleSnapshot>>,
    lines: LineAssembler,
    seq: u8,
    generation: u32,
    preempted: bool,
}

impl<T: HidConsoleTransport> ConsoleWorker<T> {
    fn write(&mut self, report: &[u8; 64]) -> io::Result<()> {
        if self.transport.write_report(report)? != report.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "short HID console write",
            ));
        }
        if let Some(trace) = &self.trace {
            trace(true, report);
        }
        self.seq = self.seq.wrapping_add(1);
        Ok(())
    }

    fn read(&mut self, timeout: Duration) -> io::Result<Option<ConsoleInFrame>> {
        let mut report = [0; 64];
        let len = self.transport.read_report(&mut report, timeout)?;
        if len == 0 {
            return Ok(None);
        }
        if len != report.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short HID console report",
            ));
        }
        if let Some(trace) = &self.trace {
            trace(false, &report);
        }
        let frame = codec::decode_in_report(&report)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if let ConsoleInFrame::LogData(chunk) = frame {
            if self.generation != 0 {
                self.lines.push(chunk, &self.snapshot);
            }
            return Ok(None);
        }
        Ok(Some(frame))
    }

    fn unsolicited(&mut self, frame: ConsoleInFrame) -> io::Result<()> {
        if let ConsoleInFrame::ControlAck(ack) = frame
            && self.generation != 0
            && ack.session_gen != self.generation
        {
            self.preempted = true;
            return Err(closed());
        }
        Ok(())
    }

    fn wait_for<A>(
        &mut self,
        select: impl Fn(ConsoleInFrame) -> Option<A>,
    ) -> io::Result<Option<A>> {
        let deadline = Instant::now() + ACK_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            if let Some(frame) = self.read(remaining.min(READ_SLICE))? {
                if let Some(ack) = select(frame) {
                    return Ok(Some(ack));
                }
                self.unsolicited(frame)?;
            }
        }
    }

    fn control(&mut self, request: ConsoleControlRequest) -> io::Result<ConsoleControlAck> {
        let seq = self.seq;
        let op = request.op();
        self.write(&codec::encode_control_request(seq, request))?;
        let response = self.wait_for(|frame| match frame {
            ConsoleInFrame::ControlAck(ack) if ack.seq == seq && ack.op == op => Some(Ok(ack)),
            ConsoleInFrame::ErrorAck(ack)
                if ack.seq == seq
                    && ack.echoed_version_type == ConsoleFrameType::Ctrl.version_type()
                    && ack.echoed_op == u8::from(op) =>
            {
                Some(Err(ack.status))
            }
            _ => None,
        })?;
        let status = match response.ok_or_else(ack_timeout)? {
            Ok(ack) => {
                if let ConsoleControlRequest::Renew { session_gen } = request
                    && (ack.session_gen != session_gen || ack.state != ConsoleState::Subscribed)
                {
                    self.preempted = true;
                    return Err(closed());
                }
                if ack.status.is_ok() {
                    return Ok(ack);
                }
                ack.status
            }
            Err(status) => status,
        };
        self.preempted = status == ConsoleStatus::NoEntry;
        Err(io::Error::other(format!("HID console {op:?}: {status:?}")))
    }

    fn open(&mut self, level: HidConsoleLogLevel) -> io::Result<ConsoleControlAck> {
        let caps = self.control(ConsoleControlRequest::Query)?;
        if !caps.supports_log_stream() {
            return Err(io::ErrorKind::Unsupported.into());
        }
        self.subscribe(level, caps)
    }

    fn subscribe(
        &mut self,
        level: HidConsoleLogLevel,
        caps: ConsoleControlAck,
    ) -> io::Result<ConsoleControlAck> {
        if level != HidConsoleLogLevel::All && !caps.supports_level_filter() {
            return Err(io::ErrorKind::Unsupported.into());
        }
        let lease = self.control(ConsoleControlRequest::Subscribe {
            flags: ConsoleSubscribeFlags {
                replay_boot: caps.op == ConsoleControlOp::Query && caps.supports_boot_replay(),
                print_banner: false,
            },
            log_level: level.into(),
        })?;
        if lease.state != ConsoleState::Subscribed || lease.session_gen == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HID console subscription has no active generation",
            ));
        }
        self.lines.finish(&self.snapshot);
        self.generation = lease.session_gen;
        let mut snapshot = self.snapshot.lock().expect("HID console snapshot");
        snapshot.session_gen = lease.session_gen;
        snapshot.last_ack = Some(lease);
        snapshot.level = level;
        Ok(lease)
    }

    fn command(
        &mut self,
        line: &str,
        lease: ConsoleControlAck,
        reply: &Reply<ConsoleCmdAck>,
    ) -> io::Result<()> {
        if !lease.supports_cmd_input() {
            let _ = reply.send(Err(io::ErrorKind::Unsupported.into()));
            return Ok(());
        }
        let start = self.seq;
        let frames =
            match codec::encode_command_frames(start, line, usize::from(lease.max_line_len)) {
                Ok(frames) => frames,
                Err(error) => {
                    let _ = reply.send(Err(io::Error::new(io::ErrorKind::InvalidInput, error)));
                    return Ok(());
                }
            };
        for report in &frames {
            self.write(report)?;
        }
        let last = self.seq.wrapping_sub(1);
        let in_command = |seq: u8| usize::from(seq.wrapping_sub(start)) < frames.len();
        let result = self.wait_for(|frame| match frame {
            ConsoleInFrame::CmdAck(ack)
                if ack.seq == last || (!ack.status.is_ok() && in_command(ack.seq)) =>
            {
                Some(Ok(ack))
            }
            ConsoleInFrame::ErrorAck(ack)
                if in_command(ack.seq)
                    && ack.echoed_version_type == ConsoleFrameType::CmdData.version_type() =>
            {
                Some(Err(ack.status))
            }
            _ => None,
        })?;
        let response = match result {
            Some(Ok(ack)) if ack.status != ConsoleStatus::NoEntry => Ok(ack),
            Some(Ok(_) | Err(ConsoleStatus::NoEntry)) => {
                self.preempted = true;
                return Err(closed());
            }
            Some(Err(status)) => Err(io::Error::other(format!("HID console command: {status:?}"))),
            None => Err(ack_timeout()),
        };
        let _ = reply.send(response);
        Ok(())
    }

    fn run(
        &mut self,
        inbox: mpsc::Receiver<Request>,
        mut lease: ConsoleControlAck,
    ) -> io::Result<()> {
        let mut renew_at = Instant::now() + RENEW_INTERVAL;
        loop {
            let session_gen = lease.session_gen;
            if Instant::now() >= renew_at {
                lease = self.control(ConsoleControlRequest::Renew { session_gen })?;
                self.snapshot.lock().expect("HID console snapshot").last_ack = Some(lease);
                renew_at = Instant::now() + RENEW_INTERVAL;
            }
            match inbox.try_recv() {
                Ok(Request::Stop) | Err(mpsc::TryRecvError::Disconnected) => {
                    return Ok(());
                }
                Ok(Request::Filter(level, reply)) => match self.subscribe(level, lease) {
                    Ok(next) => {
                        lease = next;
                        renew_at = Instant::now() + RENEW_INTERVAL;
                        let _ = reply.send(Ok(()));
                    }
                    Err(error) if error.kind() == io::ErrorKind::Unsupported => {
                        let _ = reply.send(Err(error));
                    }
                    Err(error) => {
                        let _ = reply.send(Err(io::Error::new(error.kind(), error.to_string())));
                        return Err(error);
                    }
                },
                Ok(Request::Command(line, reply)) => {
                    if let Err(error) = self.command(&line, lease, &reply) {
                        let _ = reply.send(Err(io::Error::new(error.kind(), error.to_string())));
                        return Err(error);
                    }
                }
                Err(mpsc::TryRecvError::Empty) => {
                    let remaining = renew_at.saturating_duration_since(Instant::now());
                    if let Some(frame) = self.read(remaining.min(READ_SLICE))? {
                        self.unsolicited(frame)?;
                    }
                }
            }
        }
    }
}

/// One subscription per USB serial. A stopped session remains inspectable until closed or reopened.
#[derive(Debug, Default)]
pub struct HidConsoleManager {
    sessions: HashMap<String, HidConsoleSession>,
}

impl HidConsoleManager {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(feature = "hid")]
    #[must_use]
    pub fn list_available(&self) -> Vec<HidConsoleInfo> {
        enumerate_slimenrf_hid_consoles()
    }

    /// Opens a single unambiguous console with all log levels enabled.
    #[cfg(feature = "hid")]
    pub fn open(&mut self, serial: &str) -> io::Result<()> {
        self.open_with_options(serial, HidConsoleLogLevel::All, None)
    }

    #[cfg(feature = "hid")]
    pub fn open_with_options(
        &mut self,
        serial: &str,
        level: HidConsoleLogLevel,
        trace: Option<HidConsoleTrace>,
    ) -> io::Result<()> {
        let key = self.available_key(Some(serial))?;
        let consoles = self.list_available();
        let info = select_console(&consoles, &key)?;
        let transport = HidApiConsoleTransport::open(info)?;
        let session = HidConsoleSession::start(transport, level, trace)?;
        self.sessions.insert(key, session);
        Ok(())
    }

    /// Registers a transport that already identifies its receiver, without USB discovery.
    pub fn open_transport(
        &mut self,
        transport: impl HidConsoleTransport,
        level: HidConsoleLogLevel,
        trace: Option<HidConsoleTrace>,
    ) -> io::Result<()> {
        let key = self.available_key(transport.serial_number())?;
        let session = HidConsoleSession::start(transport, level, trace)?;
        self.sessions.insert(key, session);
        Ok(())
    }

    fn available_key(&self, serial: Option<&str>) -> io::Result<String> {
        let key = canonical_serial(serial)?;
        if self.sessions.get(&key).is_some_and(|s| !s.is_finished()) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "receiver console is already open",
            ));
        }
        Ok(key)
    }

    fn session(&self, serial: &str) -> Option<&HidConsoleSession> {
        let serial = serial.trim();
        if serial.bytes().any(|b| b.is_ascii_uppercase()) {
            self.sessions.get(&serial.to_ascii_lowercase())
        } else {
            self.sessions.get(serial)
        }
    }

    pub fn send_line(&self, serial: &str, line: &str) -> io::Result<ConsoleCmdAck> {
        self.session(serial).ok_or_else(closed)?.send_line(line)
    }

    pub fn set_log_level(&self, serial: &str, level: HidConsoleLogLevel) -> io::Result<()> {
        self.session(serial)
            .ok_or_else(closed)?
            .set_log_level(level)
    }

    #[must_use]
    pub fn snapshot(&self, serial: &str) -> Option<HidConsoleSnapshot> {
        self.session(serial).map(HidConsoleSession::snapshot)
    }

    pub fn close(&mut self, serial: &str) -> io::Result<()> {
        if let Some(mut session) = self.sessions.remove(&canonical_serial(Some(serial))?) {
            session.stop();
            session.join()?;
        }
        Ok(())
    }

    /// Stops every receiver before waiting for any one of them to release its lease.
    pub fn shutdown(&mut self) -> io::Result<()> {
        for session in self.sessions.values() {
            session.stop();
        }
        let mut result = Ok(());
        for (_, mut session) in self.sessions.drain() {
            result = result.and(session.join());
        }
        result
    }
}

#[cfg(feature = "hid")]
fn select_console<'a>(consoles: &'a [HidConsoleInfo], key: &str) -> io::Result<&'a HidConsoleInfo> {
    let mut matches = consoles.iter().filter(|info| {
        info.serial
            .as_deref()
            .is_some_and(|s| s.trim().eq_ignore_ascii_case(key))
    });
    let info = matches
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "receiver console not found"))?;
    if matches.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "multiple receiver consoles have the same USB serial",
        ));
    }
    Ok(info)
}

pub(super) fn canonical_serial(serial: Option<&str>) -> io::Result<String> {
    serial
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing receiver USB serial"))
}

#[cfg(any(feature = "hid", test))]
pub(super) fn checked_serial(expected: Option<&str>, actual: Option<&str>) -> io::Result<String> {
    let serial = canonical_serial(expected)?;
    if !actual.is_some_and(|s| s.trim().eq_ignore_ascii_case(&serial)) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "receiver USB serial changed since discovery",
        ));
    }
    Ok(serial)
}

#[cfg(feature = "hid")]
pub(super) fn open_checked(
    path: &std::ffi::CStr,
    expected: Option<&str>,
    usage_page: u16,
) -> io::Result<(hidapi::HidDevice, String)> {
    let api = hidapi::HidApi::new().map_err(io::Error::other)?;
    // All three interfaces share the serial, and a replug can reassign their paths.
    if !api.device_list().any(|info| {
        info.path() == path
            && dangofbt_protocol::hid::is_slimenrf_hid_receiver(
                info.vendor_id(),
                info.product_id(),
                info.product_string(),
            )
            && info.usage_page() == usage_page
            && (info.usage() == 1
                || (usage_page == codec::HID_CONSOLE_USAGE_PAGE && info.usage() == 0))
    }) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "receiver HID interface changed since discovery",
        ));
    }
    let device = api.open_path(path).map_err(io::Error::other)?;
    let actual = device
        .get_serial_number_string()
        .map_err(io::Error::other)?;
    let serial = checked_serial(expected, actual.as_deref())?;
    Ok((device, serial))
}

#[cfg(feature = "hid")]
pub(super) fn read_hid_report(
    device: &hidapi::HidDevice,
    buf: &mut [u8; 64],
    timeout: Duration,
) -> io::Result<usize> {
    let mut input = [0; 65];
    let timeout = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
    let len = device
        .read_timeout(&mut input, timeout)
        .map_err(io::Error::other)?;
    let payload = match &input[..len] {
        [0, payload @ ..] if len == input.len() => payload,
        payload if len <= buf.len() => payload,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected HID report ID",
            ));
        }
    };
    buf[..payload.len()].copy_from_slice(payload);
    Ok(payload.len())
}

/// An open `hid_dev_console` handle, independent of the tracking connection.
#[cfg(feature = "hid")]
pub struct HidApiConsoleTransport {
    device: hidapi::HidDevice,
    serial: String,
}

#[cfg(feature = "hid")]
impl std::fmt::Debug for HidApiConsoleTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HidApiConsoleTransport")
            .field("serial", &self.serial)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "hid")]
impl HidApiConsoleTransport {
    /// Fails if the path no longer identifies the selected receiver's console.
    pub fn open(info: &HidConsoleInfo) -> io::Result<Self> {
        let (device, serial) = open_checked(
            &info.path,
            info.serial.as_deref(),
            codec::HID_CONSOLE_USAGE_PAGE,
        )?;
        Ok(Self { device, serial })
    }
}

#[cfg(feature = "hid")]
impl HidConsoleTransport for HidApiConsoleTransport {
    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        read_hid_report(&self.device, buf, timeout)
    }

    fn write_report(&mut self, buf: &[u8; 64]) -> io::Result<usize> {
        let mut report = [0; 65];
        report[1..].copy_from_slice(buf);
        if self.device.write(&report).map_err(io::Error::other)? != report.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "incomplete HID console output report",
            ));
        }
        Ok(buf.len())
    }

    fn serial_number(&self) -> Option<&str> {
        Some(&self.serial)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mock {
        serial: Option<&'static str>,
        writes: Arc<Mutex<Vec<[u8; 64]>>>,
        queued: VecDeque<[u8; 64]>,
        on_subscribe: Vec<[u8; 64]>,
        logs: Vec<[u8; 64]>,
        generation: u32,
        limit: u16,
        caps: u16,
        command_len: u16,
        skip_ack: bool,
        fail_command: bool,
        renewal: Option<(ConsoleStatus, u32, mpsc::Sender<Instant>)>,
    }

    fn log(seq: u8, flags: u8, bytes: &[u8]) -> [u8; 64] {
        let mut frame = [0; 64];
        frame[..4].copy_from_slice(&[0x13, seq, flags, bytes.len() as u8]);
        frame[4..4 + bytes.len()].copy_from_slice(bytes);
        frame
    }

    impl Mock {
        fn new(serial: &'static str) -> Self {
            Self {
                serial: Some(serial),
                writes: Arc::default(),
                queued: VecDeque::new(),
                on_subscribe: Vec::new(),
                logs: Vec::new(),
                generation: 0,
                limit: 127,
                caps: 15,
                command_len: 0,
                skip_ack: false,
                fail_command: false,
                renewal: None,
            }
        }

        fn control(&mut self, seq: u8, opcode: u8) {
            let op = ConsoleControlOp::try_from(opcode).unwrap();
            let mut status = ConsoleStatus::Ok;
            match op {
                ConsoleControlOp::Subscribe => self.generation += 1,
                ConsoleControlOp::Renew => {
                    if let Some((response, generation, sent)) = self.renewal.take() {
                        status = response;
                        self.generation = generation;
                        sent.send(Instant::now()).unwrap();
                    }
                }
                ConsoleControlOp::Unsubscribe => self.generation = 0,
                ConsoleControlOp::Query => {}
            }
            let state = if self.generation == 0 { 1 } else { 2 };
            let mut ack = [0; 64];
            ack[..8].copy_from_slice(&[0x11, seq, status.into(), 24, 0x11, opcode, 1, state]);
            ack[8..10].copy_from_slice(&self.caps.to_le_bytes());
            ack[10..12].copy_from_slice(&self.limit.to_le_bytes());
            ack[12..14].copy_from_slice(&15_000u16.to_le_bytes());
            ack[16..20].copy_from_slice(&self.generation.to_le_bytes());
            if op == ConsoleControlOp::Query {
                let mut wrong_op = ack;
                wrong_op[5] = ConsoleControlOp::Renew.into();
                wrong_op[8] = 0;
                self.queued.push_back(wrong_op);
            }
            self.queued.push_back(ack);
            if op == ConsoleControlOp::Subscribe {
                self.queued.extend(self.on_subscribe.drain(..));
            }
        }
    }

    impl HidConsoleTransport for Mock {
        fn serial_number(&self) -> Option<&str> {
            self.serial
        }

        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            if let Some(frame) = self.queued.pop_front() {
                *buf = frame;
                return Ok(64);
            }
            thread::sleep(timeout);
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8; 64]) -> io::Result<usize> {
            self.writes.lock().unwrap().push(*buf);
            match buf[0] {
                0x11 => self.control(buf[1], buf[4]),
                0x12 => {
                    if self.fail_command {
                        return Err(io::ErrorKind::BrokenPipe.into());
                    }
                    if buf[2] & codec::CMD_FLAG_RESET != 0 {
                        self.command_len = 0;
                    }
                    self.command_len += u16::from(buf[3]);
                    if buf[2] & codec::CMD_FLAG_EOM != 0 && !std::mem::take(&mut self.skip_ack) {
                        let mut ack = [0; 64];
                        ack[..6].copy_from_slice(&[0x11, buf[1].wrapping_add(1), 0, 4, 0x12, 0]);
                        self.queued.push_back(ack);
                        self.queued.extend(self.logs.drain(..));
                        ack[1] = buf[1];
                        ack[6..8].copy_from_slice(&self.command_len.to_le_bytes());
                        self.queued.push_back(ack);
                    }
                }
                _ => panic!("unknown console OUT frame"),
            }
            Ok(64)
        }
    }

    #[cfg(feature = "hid")]
    #[test]
    fn console_discovery_does_not_guess_between_duplicate_serials() {
        let mut info = HidConsoleInfo {
            serial: Some(" Rx17 ".into()),
            product: None,
            vid: 0x1209,
            pid: 0x7690,
            interface_number: 2,
            path: c"one".into(),
        };
        let mut consoles = vec![info.clone()];
        assert_eq!(
            select_console(&consoles, "rx17").unwrap().path.as_c_str(),
            c"one"
        );
        info.serial = Some("RX17".into());
        info.path = c"two".into();
        consoles.push(info);
        assert_eq!(
            select_console(&consoles, "rx17").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn manager_routes_by_serial_and_stops_receivers_independently() {
        let mut manager = HidConsoleManager::new();
        let first = Mock::new(" A1 ");
        let second = Mock::new("B2");
        let first_writes = Arc::clone(&first.writes);
        let second_writes = Arc::clone(&second.writes);
        manager
            .open_transport(first, HidConsoleLogLevel::Info, None)
            .unwrap();
        manager
            .open_transport(second, HidConsoleLogLevel::All, None)
            .unwrap();
        let duplicate = Mock::new("a1");
        let attempts = Arc::clone(&duplicate.writes);
        assert_eq!(
            manager
                .open_transport(duplicate, HidConsoleLogLevel::Warn, None)
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(attempts.lock().unwrap().is_empty());
        assert_eq!(
            manager.send_line("a1", &"t".repeat(127)).unwrap().line_len,
            127
        );
        manager
            .set_log_level(" b2 ", HidConsoleLogLevel::Debug)
            .unwrap();
        assert_eq!(
            manager.snapshot("A1").unwrap().level,
            HidConsoleLogLevel::Info
        );
        manager.close("a1").unwrap();
        assert!(manager.snapshot("A1").is_none());
        assert_eq!(
            manager.send_line("a1", "info").unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
        assert_eq!(manager.send_line("B2", "info").unwrap().line_len, 4);
        manager.shutdown().unwrap();
        assert!(manager.snapshot("b2").is_none());
        assert_eq!(
            &first_writes.lock().unwrap().last().unwrap()[4..9],
            &[3, 1, 0, 0, 0]
        );
        assert_eq!(
            &second_writes.lock().unwrap().last().unwrap()[4..9],
            &[3, 2, 0, 0, 0]
        );
    }

    #[test]
    fn renews_after_replay_and_accepts_a_multiframe_command_on_the_same_lease() {
        let mut mock = Mock::new("RX");
        mock.on_subscribe = vec![
            log(0, codec::LOG_FLAG_BOOT_REPLAY, b"boot\n"),
            log(1, 0, b"live\n"),
        ];
        let (tx, rx) = mpsc::channel();
        mock.renewal = Some((ConsoleStatus::Ok, 1, tx));
        let writes = Arc::clone(&mock.writes);
        let start = Instant::now();
        let mut session = HidConsoleSession::start(mock, HidConsoleLogLevel::Warn, None).unwrap();
        let renewed = rx.recv_timeout(Duration::from_secs(7)).unwrap();
        assert!(renewed.duration_since(start) >= Duration::from_secs(5));
        let lines = session.snapshot().lines;
        assert_eq!(lines[0].text, "boot");
        assert!(lines[0].boot_replay);
        assert_eq!(lines[1].text, "live");
        assert!(!lines[1].boot_replay);
        assert_eq!(session.send_line(&"x".repeat(61)).unwrap().line_len, 61);
        assert_eq!(
            session.snapshot().last_ack.unwrap().op,
            ConsoleControlOp::Renew
        );
        session.stop();
        session.join().unwrap();
        let writes = writes.lock().unwrap();
        assert_eq!(&writes[2][4..9], &[2, 1, 0, 0, 0]);
        assert_eq!(&writes[3][2..4], &[codec::CMD_FLAG_RESET, 60]);
        assert_eq!(&writes[4][2..4], &[codec::CMD_FLAG_EOM, 1]);
        assert_eq!(&writes[5][4..9], &[3, 1, 0, 0, 0]);
    }

    #[test]
    fn commands_interleave_replay_and_live_lines_and_trace_wire_reports() {
        let mut mock = Mock::new("RX");
        mock.limit = 256;
        mock.logs = vec![
            log(0, codec::LOG_FLAG_BOOT_REPLAY, b"boot \xe4"),
            log(1, codec::LOG_FLAG_BOOT_REPLAY, b"\xb8\xad\r"),
            log(2, codec::LOG_FLAG_BOOT_REPLAY, b"\ntail"),
            log(3, 0, b"live"),
            log(4, codec::LOG_FLAG_DROPPED_BEFORE, b"after\nnext\n"),
        ];
        let writes = Arc::clone(&mock.writes);
        let (traced, frames) = mpsc::channel();
        let trace: HidConsoleTrace = Arc::new(move |out, bytes| {
            traced.send((out, bytes.to_vec())).unwrap();
        });
        let mut session =
            HidConsoleSession::start(mock, HidConsoleLogLevel::Info, Some(trace)).unwrap();
        let command = format!("{}\tend", "x".repeat(60));
        assert_eq!(session.send_line(&command).unwrap().line_len, 64);
        let lines = session.snapshot().lines;
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0].text, "boot 中");
        assert!(lines[0].boot_replay);
        assert_eq!(lines[1].text, "tail");
        assert_eq!(lines[1].kind, HidConsoleLineKind::Fragment);
        assert_eq!(lines[2].text, "live");
        assert!(!lines[2].boot_replay);
        assert_eq!(lines[3].text, "after");
        assert!(lines[3].dropped_before);
        assert!(!lines[4].dropped_before);
        for line in ["\n", "\r", "\0", "\x7f", "中", &"a".repeat(128)] {
            assert_eq!(
                session.send_line(line).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
        session.stop();
        session.join().unwrap();
        assert_eq!(session.snapshot().state, HidConsoleSessionState::Stopped);
        let writes = writes.lock().unwrap();
        assert_eq!(writes.len(), 5);
        assert_eq!(&writes[0][3..5], &[1, 0]);
        assert_eq!(&writes[1][3..8], &[4, 1, 1, 3, 0]);
        assert_eq!(&writes[2][2..4], &[codec::CMD_FLAG_RESET, 60]);
        assert_eq!(&writes[3][2..8], b"\x01\x04\tend");
        assert_eq!(&writes[4][4..9], &[3, 1, 0, 0, 0]);
        let traces: Vec<_> = frames.try_iter().collect();
        assert!(traces.iter().all(|(_, frame)| frame.len() == 64));
        assert!(traces.iter().any(|(out, frame)| !out && frame[0] == 0x13));
        assert!(
            traces
                .iter()
                .filter(|(out, _)| *out)
                .map(|(_, frame)| frame.as_slice())
                .eq(writes.iter().map(|report| report.as_slice()))
        );
    }

    #[test]
    fn filter_changes_generation_and_drop_releases_only_the_new_lease() {
        let mut mock = Mock::new("RX");
        mock.limit = 3;
        mock.caps &= !codec::HID_CONSOLE_CAP_BOOT_REPLAY;
        let writes = Arc::clone(&mock.writes);
        let session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        assert_eq!(
            session.send_line("four").unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        session.set_log_level(HidConsoleLogLevel::RawOnly).unwrap();
        let snapshot = session.snapshot();
        assert_eq!(snapshot.session_gen, 2);
        assert_eq!(snapshot.level, HidConsoleLogLevel::RawOnly);
        drop(session);
        let writes = writes.lock().unwrap();
        assert_eq!(writes.len(), 4);
        assert_eq!(writes[1][5], 0);
        assert_eq!(&writes[2][4..7], &[1, 0, 255]);
        assert_eq!(&writes[3][4..9], &[3, 2, 0, 0, 0]);
    }

    fn preempt(status: ConsoleStatus, generation: u32) {
        let mut mock = Mock::new("RX");
        let writes = Arc::clone(&mock.writes);
        let (tx, rx) = mpsc::channel();
        mock.renewal = Some((status, generation, tx));
        let start = Instant::now();
        let mut session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        let renewal = rx.recv_timeout(Duration::from_secs(7)).unwrap();
        assert!(renewal.duration_since(start) >= Duration::from_secs(5));
        session.stop();
        session.join().unwrap();
        assert_eq!(session.snapshot().state, HidConsoleSessionState::Preempted);
        assert!(session.is_finished());
        assert!(session.send_line("help").is_err());
        let writes = writes.lock().unwrap();
        assert_eq!(writes.len(), 3);
        assert_eq!(&writes[2][4..9], &[2, 1, 0, 0, 0]);
    }

    #[test]
    fn renewal_no_entry_ends_the_session() {
        preempt(ConsoleStatus::NoEntry, 1);
    }

    #[test]
    fn renewal_cannot_adopt_a_different_generation() {
        preempt(ConsoleStatus::Ok, 2);
    }

    #[test]
    fn unsolicited_subscription_during_command_preempts_without_unsubscribe() {
        let mut mock = Mock::new("RX");
        let writes = Arc::clone(&mock.writes);
        let mut foreign = [0; 64];
        foreign[..8].copy_from_slice(&[0x11, 99, 0, 24, 0x11, 1, 1, 2]);
        foreign[16] = 2;
        mock.logs.push(foreign);
        let mut session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        assert!(session.send_line("help").is_err());
        session.stop();
        session.join().unwrap();
        assert_eq!(session.snapshot().state, HidConsoleSessionState::Preempted);
        assert_eq!(writes.lock().unwrap().len(), 3);
    }

    #[test]
    fn command_io_failure_disconnects_and_releases_our_generation() {
        let mut mock = Mock::new("RX");
        mock.fail_command = true;
        let writes = Arc::clone(&mock.writes);
        let mut session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        assert_eq!(
            session.send_line("help").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        session.stop();
        assert_eq!(
            session.join().unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert!(matches!(
            session.snapshot().state,
            HidConsoleSessionState::Disconnected(_)
        ));
        assert_eq!(&writes.lock().unwrap()[3][4..9], &[3, 1, 0, 0, 0]);
    }

    #[test]
    fn missing_command_ack_times_out_without_reusing_the_sequence() {
        let mut mock = Mock::new("RX");
        mock.skip_ack = true;
        let session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        assert_eq!(
            session.send_line("help").unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        assert_eq!(session.send_line("ok").unwrap().line_len, 2);
    }

    #[test]
    fn bounds_partial_utf8_lines_and_evicts_the_oldest_entries() {
        let mut mock = Mock::new("RX");
        let mut bytes = "a".repeat(MAX_LINE_BYTES - 1);
        bytes.push_str("中\npart");
        for (seq, data) in bytes.as_bytes().chunks(60).enumerate() {
            mock.logs.push(log(seq as u8, 0, data));
        }
        mock.logs.push(log(100, 0, b"lost\n"));
        let session = HidConsoleSession::start(mock, HidConsoleLogLevel::All, None).unwrap();
        session.send_line("help").unwrap();
        let lines = session.snapshot().lines;
        assert_eq!(lines[0].kind, HidConsoleLineKind::Truncated);
        assert!(lines[0].text.len() <= MAX_LINE_BYTES);
        assert_eq!(lines[1].text, "part");
        assert_eq!(lines[2].text, "lost");
        assert!(lines[2].dropped_before);

        let mut assembler = LineAssembler::default();
        for seq in 0..MAX_LINES {
            let chunk = ConsoleLogChunk::new(seq as u8, false, false, b"new\n").unwrap();
            assembler.push(chunk, &session.snapshot);
        }
        let lines = session.snapshot().lines;
        assert_eq!(lines.len(), MAX_LINES);
        assert_eq!(lines[0].id, 4);
        assert_eq!(lines[MAX_LINES - 1].id, MAX_LINES as u64 + 3);
    }
}
