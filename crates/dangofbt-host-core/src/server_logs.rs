//! Bounded in-memory server log buffer and file exporter.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_ENTRIES: usize = 2000;
const MAX_SESSION_LOG_FILES: usize = 10;
const LOG_WRITER_QUEUE_CAPACITY: usize = 1024;
const SESSION_LOG_PREFIX: &str = "dangofbt-session-";

/// Severity level for structured host log entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    /// Lowercase wire string matching the UI filter levels.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }

    /// Uppercase tag used in exported plain-text log files.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }

    /// Parses a case-insensitive log level string.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "trace" => Some(Self::Trace),
            "debug" => Some(Self::Debug),
            "info" => Some(Self::Info),
            "warn" | "warning" => Some(Self::Warn),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

/// One structured server log line stored in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: Box<str>,
    pub source: Box<str>,
    pub level: LogLevel,
    pub message: Box<str>,
}

#[derive(Debug)]
struct RingInner {
    next_id: u64,
    capacity: usize,
    entries: VecDeque<LogEntry>,
}

enum LogFileCmd {
    Write(String),
    Flush(mpsc::SyncSender<()>),
    Shutdown,
}

#[derive(Debug)]
struct LogWriter {
    path: PathBuf,
    tx: mpsc::SyncSender<LogFileCmd>,
    dropped: AtomicU64,
    thread: Option<thread::JoinHandle<()>>,
}

impl LogWriter {
    fn spawn(path: PathBuf, file: File) -> Option<Self> {
        let (tx, rx) = mpsc::sync_channel::<LogFileCmd>(LOG_WRITER_QUEUE_CAPACITY);
        let thread = thread::Builder::new()
            .name("dangofbt-log-writer".into())
            .spawn(move || run_writer(file, rx))
            .ok()?;
        Some(Self {
            path,
            tx,
            dropped: AtomicU64::new(0),
            thread: Some(thread),
        })
    }
}

impl Drop for LogWriter {
    fn drop(&mut self) {
        let _ = self.tx.send(LogFileCmd::Shutdown);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn run_writer(file: File, rx: mpsc::Receiver<LogFileCmd>) {
    let mut writer = BufWriter::new(file);
    while let Ok(cmd) = rx.recv() {
        match cmd {
            LogFileCmd::Write(line) => {
                if writeln!(writer, "{line}").is_err() {
                    return;
                }
                loop {
                    match rx.try_recv() {
                        Ok(LogFileCmd::Write(next)) => {
                            if writeln!(writer, "{next}").is_err() {
                                return;
                            }
                        }
                        Ok(LogFileCmd::Flush(ack)) => {
                            if writer.flush().is_err() {
                                return;
                            }
                            let _ = ack.send(());
                        }
                        Ok(LogFileCmd::Shutdown) => {
                            let _ = writer.flush();
                            return;
                        }
                        Err(mpsc::TryRecvError::Empty) => {
                            if writer.flush().is_err() {
                                return;
                            }
                            break;
                        }
                        Err(mpsc::TryRecvError::Disconnected) => {
                            let _ = writer.flush();
                            return;
                        }
                    }
                }
            }
            LogFileCmd::Flush(ack) => {
                if writer.flush().is_err() {
                    return;
                }
                let _ = ack.send(());
            }
            LogFileCmd::Shutdown => {
                let _ = writer.flush();
                return;
            }
        }
    }
    let _ = writer.flush();
}

/// Thread-safe bounded ring buffer capturing server lifecycle and diagnostic logs.
#[derive(Debug)]
pub struct ServerLogBuffer {
    inner: Mutex<RingInner>,
    revision: AtomicU64,
    writer: Option<LogWriter>,
}

impl Default for ServerLogBuffer {
    fn default() -> Self {
        Self::with_capacity(MAX_LOG_ENTRIES)
    }
}

impl ServerLogBuffer {
    /// Creates an empty buffer retaining at most `capacity` recent entries.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            inner: Mutex::new(RingInner {
                next_id: 1,
                capacity,
                entries: VecDeque::with_capacity(capacity.min(256)),
            }),
            revision: AtomicU64::new(0),
            writer: None,
        }
    }

    /// Returns a monotonic counter incremented whenever entries are pushed or cleared.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    /// Creates a log buffer that also streams entries into `<config_dir>/logs/dangofbt-session-<utc>.log`.
    #[must_use]
    pub fn with_log_dir(config_dir: &Path) -> Self {
        let mut buffer = Self::default();
        if let Some((path, file)) = open_session_log_file(config_dir) {
            buffer.writer = LogWriter::spawn(path, file);
        }
        buffer
    }

    /// Returns the active persistent session log file path, if enabled.
    #[must_use]
    pub fn session_log_path(&self) -> Option<PathBuf> {
        self.writer.as_ref().map(|writer| writer.path.clone())
    }

    /// Returns the number of session-file lines dropped because the bounded writer queue was full.
    #[must_use]
    pub fn dropped_file_writes(&self) -> u64 {
        self.writer
            .as_ref()
            .map_or(0, |writer| writer.dropped.load(Ordering::Relaxed))
    }

    /// Waits for all previously queued session-file log writes to flush to disk.
    pub fn flush(&self) {
        let Some(writer) = &self.writer else {
            return;
        };
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if writer.tx.send(LogFileCmd::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv();
        }
    }

    /// Appends a log entry with a monotonic ID and current UTC timestamp.
    pub fn push(&self, level: LogLevel, source: impl Into<Box<str>>, message: impl Into<Box<str>>) {
        let source = source.into();
        let message = message.into();
        {
            let mut inner = self.inner.lock().expect("server log buffer poisoned");
            let timestamp = format_utc_iso_ms(SystemTime::now()).into_boxed_str();
            let id = inner.next_id;
            inner.next_id = inner.next_id.wrapping_add(1).max(1);
            if inner.entries.len() == inner.capacity {
                inner.entries.pop_front();
            }
            if let Some(writer) = &self.writer {
                let line = format!("{timestamp} [{}] ({source}) {message}", level.tag());
                if let Err(mpsc::TrySendError::Full(_)) =
                    writer.tx.try_send(LogFileCmd::Write(line))
                {
                    writer.dropped.fetch_add(1, Ordering::Relaxed);
                }
            }
            inner.entries.push_back(LogEntry {
                id,
                timestamp,
                source,
                level,
                message,
            });
            self.revision.fetch_add(1, Ordering::Release);
        }
    }

    /// Convenience helper for `LogLevel::Debug`.
    pub fn debug(&self, source: impl Into<Box<str>>, message: impl Into<Box<str>>) {
        self.push(LogLevel::Debug, source, message);
    }

    /// Convenience helper for `LogLevel::Info`.
    pub fn info(&self, source: impl Into<Box<str>>, message: impl Into<Box<str>>) {
        self.push(LogLevel::Info, source, message);
    }

    /// Convenience helper for `LogLevel::Warn`.
    pub fn warn(&self, source: impl Into<Box<str>>, message: impl Into<Box<str>>) {
        self.push(LogLevel::Warn, source, message);
    }

    /// Convenience helper for `LogLevel::Error`.
    pub fn error(&self, source: impl Into<Box<str>>, message: impl Into<Box<str>>) {
        self.push(LogLevel::Error, source, message);
    }

    /// Clears all retained in-memory log entries.
    pub fn clear(&self) {
        self.inner
            .lock()
            .expect("server log buffer poisoned")
            .entries
            .clear();
        self.revision.fetch_add(1, Ordering::Release);
    }

    /// Returns all currently retained log entries in chronological order.
    #[must_use]
    pub fn snapshot(&self) -> Vec<LogEntry> {
        self.inner
            .lock()
            .expect("server log buffer poisoned")
            .entries
            .iter()
            .cloned()
            .collect()
    }

    /// Writes entries meeting `min_level` to `<config_dir>/logs/dangofbt-<utc>.log`.
    pub fn export_to_dir(
        &self,
        config_dir: &Path,
        min_level: Option<LogLevel>,
    ) -> io::Result<PathBuf> {
        self.flush();
        let logs_dir = config_dir.join("logs");
        fs::create_dir_all(&logs_dir)?;
        let stamp = format_utc_filename_stamp(SystemTime::now());
        let mut path = logs_dir.join(format!("dangofbt-{stamp}.log"));
        let mut suffix = 1u32;
        while path.exists() {
            path = logs_dir.join(format!("dangofbt-{stamp}-{suffix}.log"));
            suffix += 1;
        }
        let entries = self.snapshot();
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);
        for entry in entries {
            if min_level.is_some_and(|min| entry.level < min) {
                continue;
            }
            writeln!(
                writer,
                "{} [{}] ({}) {}",
                entry.timestamp,
                entry.level.tag(),
                entry.source,
                entry.message
            )?;
        }
        writer.flush()?;
        Ok(path)
    }
}

fn utc_parts(now: SystemTime) -> (i64, u32, u32, u32, u32, u32, u32) {
    let duration = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    let total_secs = duration.as_secs() as i64;
    let millis = duration.subsec_millis();
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400) as u32;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (mp + if mp < 10 { 3 } else { -9 }) as u32;
    let year = y + i64::from(month <= 2);
    (year, month, day, hour, minute, second, millis)
}

fn format_utc_iso_ms(now: SystemTime) -> String {
    let (year, month, day, hour, minute, second, millis) = utc_parts(now);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Formats a UTC timestamp suitable for log, BVH, and diagnostic filenames (`YYYYMMDD-HHMMSS`).
#[must_use]
pub fn format_utc_filename_stamp(now: SystemTime) -> String {
    let (year, month, day, hour, minute, second, _) = utc_parts(now);
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}")
}

fn open_session_log_file(config_dir: &Path) -> Option<(PathBuf, File)> {
    let logs_dir = config_dir.join("logs");
    fs::create_dir_all(&logs_dir).ok()?;
    prune_old_session_logs(&logs_dir, MAX_SESSION_LOG_FILES.saturating_sub(1));
    let stamp = format_utc_filename_stamp(SystemTime::now());
    let mut path = logs_dir.join(format!("{SESSION_LOG_PREFIX}{stamp}.log"));
    let mut suffix = 1u32;
    while path.exists() {
        path = logs_dir.join(format!("{SESSION_LOG_PREFIX}{stamp}-{suffix}.log"));
        suffix += 1;
    }
    let file = File::create(&path).ok()?;
    Some((path, file))
}

fn prune_old_session_logs(logs_dir: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return;
    };
    let mut session_files: Vec<(SystemTime, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with(SESSION_LOG_PREFIX) || !name.ends_with(".log") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
        session_files.push((mtime, name.to_owned(), path));
    }
    session_files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    for (_, _, old_path) in session_files.into_iter().skip(keep) {
        let _ = fs::remove_file(old_path);
    }
}

const MAX_EXTERNAL_TAIL_BYTES: u64 = 64 * 1024;
const MAX_VIEWED_LOG_BYTES: u64 = 4 * 1024 * 1024;
const MAX_VIEWED_LOG_LINES: usize = 10_000;
const CRASH_LOG_PREFIX: &str = "dangofbt-crash-";
const MAX_CRASH_LOG_FILES: usize = 10;
const EXPORT_LOG_PREFIX: &str = "dangofbt-export-";

/// Metadata for a saved or external log file visible in the Logs settings page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFileInfo {
    pub id: Box<str>,
    pub name: Box<str>,
    pub source: Box<str>,
    pub size_bytes: u64,
    pub path: PathBuf,
}

fn candidate_external_log_dirs(config_dir: &Path) -> Vec<PathBuf> {
    #[cfg_attr(
        not(any(windows, target_os = "macos", target_os = "linux")),
        allow(
            unused_mut,
            reason = "platform-specific external log directories are only appended on desktop targets"
        )
    )]
    let mut dirs = vec![config_dir.join("logs")];
    #[cfg(windows)]
    if let Some(app_data) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(app_data)
            .join("dev.slimevr.SlimeVR")
            .join("logs");
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(home)
            .join("Library")
            .join("Logs")
            .join("dev.slimevr.SlimeVR");
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    #[cfg(target_os = "linux")]
    {
        for env_key in ["XDG_DATA_HOME", "XDG_STATE_HOME"] {
            if let Some(base) = std::env::var_os(env_key).filter(|v| !v.is_empty()) {
                let p = PathBuf::from(base).join("dev.slimevr.SlimeVR").join("logs");
                if !dirs.contains(&p) {
                    dirs.push(p);
                }
            }
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            let home = PathBuf::from(home);
            for rel in [
                ".local/share/dev.slimevr.SlimeVR/logs",
                ".local/state/dev.slimevr.SlimeVR/logs",
            ] {
                let p = home.join(rel);
                if !dirs.contains(&p) {
                    dirs.push(p);
                }
            }
        }
    }
    dirs
}

const EXTERNAL_LOG_SPECS: [(&str, &str); 4] = [
    ("dangofbt-openvr-driver.log", "openvr_driver"),
    ("slimevr-rust-openvr-driver.log", "openvr_driver"),
    ("slimevr-openvr-driver.log", "openvr_driver"),
    (
        crate::brand::BINDINGS_PROVIDER_LOG_FILE,
        "bindings_provider",
    ),
];

fn list_external_log_files_in_dirs(dirs: &[PathBuf]) -> Vec<LogFileInfo> {
    let mut out = Vec::new();
    let mut seen_paths = Vec::new();
    let mut used_ids = HashSet::new();

    for dir in dirs {
        for (filename, source) in EXTERNAL_LOG_SPECS {
            let path = dir.join(filename);
            if let Ok(meta) = fs::metadata(&path)
                && meta.is_file()
                && !seen_paths.contains(&path)
            {
                seen_paths.push(path.clone());
                let base_id = format!("{source}:{filename}");
                let id = if used_ids.insert(base_id.clone()) {
                    base_id
                } else {
                    let mut suffix = 2u32;
                    loop {
                        let candidate = format!("{base_id}#{suffix}");
                        if used_ids.insert(candidate.clone()) {
                            break candidate;
                        }
                        suffix += 1;
                    }
                };
                out.push(LogFileInfo {
                    id: id.into_boxed_str(),
                    name: filename.into(),
                    source: source.into(),
                    size_bytes: meta.len(),
                    path,
                });
            }
        }
    }
    out
}

/// Lists external OpenVR driver and bindings-provider log files across candidate log directories.
#[must_use]
pub fn list_external_log_files(config_dir: &Path) -> Vec<LogFileInfo> {
    list_external_log_files_in_dirs(&candidate_external_log_dirs(config_dir))
}

/// Builds a lightweight metadata-only fingerprint covering external log files and clear watermarks.
#[must_use]
pub fn external_logs_fingerprint(
    config_dir: &Path,
    cleared_offsets: &BTreeMap<PathBuf, u64>,
) -> String {
    let mut out = String::new();
    let mut idx = 0usize;
    for dir in candidate_external_log_dirs(config_dir) {
        for (filename, _) in EXTERNAL_LOG_SPECS {
            let current_idx = idx;
            idx += 1;
            let path = dir.join(filename);
            let Ok(meta) = fs::metadata(&path) else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let mtime_ns = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            let cleared = cleared_offsets.get(&path).copied().unwrap_or(0);
            let _ = write!(out, "{current_idx}:{}:{mtime_ns}:{cleared};", meta.len());
        }
    }
    out
}

/// Lists exported server log files and external driver/bindings-provider log files.
#[must_use]
pub fn list_log_files(config_dir: &Path) -> Vec<LogFileInfo> {
    let mut out = list_external_log_files(config_dir);
    let seen_paths: Vec<PathBuf> = out.iter().map(|info| info.path.clone()).collect();

    let logs_dir = config_dir.join("logs");
    if let Ok(entries) = fs::read_dir(&logs_dir) {
        let mut server_files: Vec<(SystemTime, LogFileInfo)> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if seen_paths.contains(&path) {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("log") {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
            server_files.push((
                mtime,
                LogFileInfo {
                    id: format!("dangofbt_server:{name}").into_boxed_str(),
                    name: name.into(),
                    source: "dangofbt_server".into(),
                    size_bytes: meta.len(),
                    path,
                },
            ));
        }
        server_files.sort_by_key(|a| std::cmp::Reverse(a.0));
        out.extend(server_files.into_iter().map(|(_, info)| info));
    }

    out
}

/// Reads recent structured log entries from an external or exported log file tail.
pub fn read_log_file_tail(
    path: &Path,
    default_source: &str,
    max_lines: usize,
) -> io::Result<Vec<LogEntry>> {
    read_log_file_tail_since(path, default_source, 0, max_lines)
}

/// Reads structured log entries from a viewed log file, supporting up to 4 MiB / 10,000 lines.
pub fn read_log_file_full(path: &Path, default_source: &str) -> io::Result<Vec<LogEntry>> {
    read_log_file_window(
        path,
        default_source,
        0,
        MAX_VIEWED_LOG_BYTES,
        MAX_VIEWED_LOG_LINES,
    )
}

/// Reads recent structured log entries starting at or after `min_offset` (resetting to `0` if the
/// file was truncated/rotated), using each line's file byte offset as its stable `LogEntry.id`.
pub fn read_log_file_tail_since(
    path: &Path,
    default_source: &str,
    min_offset: u64,
    max_lines: usize,
) -> io::Result<Vec<LogEntry>> {
    read_log_file_window(
        path,
        default_source,
        min_offset,
        MAX_EXTERNAL_TAIL_BYTES,
        max_lines,
    )
}

fn read_log_file_window(
    path: &Path,
    default_source: &str,
    min_offset: u64,
    max_bytes: u64,
    max_lines: usize,
) -> io::Result<Vec<LogEntry>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    let effective_min = if min_offset <= len { min_offset } else { 0 };
    if len <= effective_min || max_lines == 0 {
        return Ok(Vec::new());
    }
    let window_start = len.saturating_sub(max_bytes).max(effective_min);
    // A tail or clear boundary can fall inside a stack trace. Never emit the lookback.
    let read_start = window_start.saturating_sub(MAX_EXTERNAL_TAIL_BYTES);
    let mut buf = Vec::with_capacity((len - read_start) as usize);
    file.seek(SeekFrom::Start(read_start))?;
    file.take(len - read_start).read_to_end(&mut buf)?;

    let mut end = buf.len();
    let mut lines = buf
        .rsplit(|&b| b == b'\n')
        .map(|raw| {
            let start = end - raw.len();
            end = start.saturating_sub(1);
            (start, raw)
        })
        .take_while(|(start, _)| read_start + *start as u64 >= window_start)
        .filter(|(_, raw)| !raw.iter().all(u8::is_ascii_whitespace))
        .take(max_lines)
        .collect::<Vec<_>>();
    lines.reverse();
    let mut entries = Vec::with_capacity(lines.len());
    for (start, raw) in lines {
        let id = read_start + start as u64 + 1;
        let line = String::from_utf8_lossy(raw);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(entry) = parse_log_header(id, default_source, trimmed) {
            entries.push(entry);
            continue;
        }
        let standalone = standalone_log_level(trimmed);
        if standalone.is_none() && !trimmed.starts_with("=== ") {
            let context;
            let previous = if entries.is_empty() {
                context = preceding_log_header(&buf[..start], default_source);
                context.as_ref()
            } else {
                entries.last()
            };
            if let Some(previous) = previous.filter(|entry| !entry.timestamp.is_empty()) {
                entries.push(LogEntry {
                    id,
                    timestamp: previous.timestamp.clone(),
                    level: previous.level,
                    source: previous.source.clone(),
                    message: trimmed.into(),
                });
                continue;
            }
        }
        entries.push(LogEntry {
            id,
            timestamp: Box::from(""),
            source: default_source.into(),
            level: standalone.unwrap_or_else(|| infer_log_level(trimmed)),
            message: trimmed.into(),
        });
    }
    Ok(entries)
}

fn preceding_log_header(buf: &[u8], default_source: &str) -> Option<LogEntry> {
    for raw in buf.rsplit(|&b| b == b'\n') {
        let text = String::from_utf8_lossy(raw);
        let line = text.trim();
        if let Some(header) = parse_log_header(0, default_source, line) {
            return Some(header);
        }
        if standalone_log_level(line).is_some() || line.starts_with("=== ") {
            break;
        }
    }
    None
}

fn standalone_log_level(line: &str) -> Option<LogLevel> {
    let (tag, _) = line.strip_prefix('[')?.split_once(']')?;
    LogLevel::parse(tag)
}

fn unique_log_path(logs_dir: &Path, stem: &str) -> PathBuf {
    let base = logs_dir.join(format!("{stem}.log"));
    if !base.exists() {
        return base;
    }
    for suffix in 1..=9999u32 {
        let candidate = logs_dir.join(format!("{stem}-{suffix}.log"));
        if !candidate.exists() {
            return candidate;
        }
    }
    base
}

/// Exports either a specific viewed log file (`file_id`) or the selected log sources (including
/// historical session, crash, and external driver/provider logs) into `<config_dir>/logs/`.
pub fn export_log_bundle(
    config_dir: &Path,
    server_logs: &ServerLogBuffer,
    min_level: Option<LogLevel>,
    source_filter: Option<&str>,
    file_id: Option<&str>,
) -> io::Result<PathBuf> {
    server_logs.flush();
    let logs_dir = config_dir.join("logs");
    fs::create_dir_all(&logs_dir)?;
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let out_path = unique_log_path(&logs_dir, &format!("{EXPORT_LOG_PREFIX}{unix_secs}"));
    let mut out = String::new();

    if let Some(target_id) = file_id.map(str::trim).filter(|s| !s.is_empty()) {
        let files = list_log_files(config_dir);
        let target = files
            .into_iter()
            .find(|f| f.id.as_ref() == target_id)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("log file not found: {target_id}"),
                )
            })?;
        let entries = read_log_file_full(&target.path, &target.source)?;
        out.push_str(&format!("=== {} :: {} ===\n", target.source, target.name));
        for entry in entries {
            if min_level.is_some_and(|min| entry.level < min) {
                continue;
            }
            out.push_str(&format!(
                "{} [{}] ({}) {}\n",
                entry.timestamp,
                entry.level.tag(),
                entry.source,
                entry.message
            ));
        }
        fs::write(&out_path, out)?;
        return Ok(out_path);
    }

    let wanted_source = source_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all");
    let live: Vec<LogEntry> = server_logs
        .snapshot()
        .into_iter()
        .filter(|entry| {
            if min_level.is_some_and(|min| entry.level < min) {
                return false;
            }
            let Some(wanted) = wanted_source else {
                return true;
            };
            let origin = match entry.source.as_ref() {
                "bindings_provider" => "bindings_provider",
                "openvr_driver" => "openvr_driver",
                _ => "dangofbt_server",
            };
            origin == wanted
        })
        .collect();
    if !live.is_empty() {
        let live_label = wanted_source.unwrap_or("dangofbt_server");
        out.push_str(&format!("=== {live_label} :: live ===\n"));
        for entry in live {
            out.push_str(&format!(
                "{} [{}] ({}) {}\n",
                entry.timestamp,
                entry.level.tag(),
                entry.source,
                entry.message
            ));
        }
    }

    for file in list_log_files(config_dir) {
        if file.name.starts_with(EXPORT_LOG_PREFIX) {
            continue;
        }
        if let Some(wanted) = wanted_source
            && file.source.as_ref() != wanted
        {
            continue;
        }
        let Ok(entries) = read_log_file_full(&file.path, &file.source) else {
            continue;
        };
        let mut section = String::new();
        for entry in entries {
            if min_level.is_some_and(|min| entry.level < min) {
                continue;
            }
            section.push_str(&format!(
                "{} [{}] ({}) {}\n",
                entry.timestamp,
                entry.level.tag(),
                entry.source,
                entry.message
            ));
        }
        if !section.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("=== {} :: {} ===\n", file.source, file.name));
            out.push_str(&section);
        }
    }

    fs::write(&out_path, out)?;
    Ok(out_path)
}

/// Writes a local crash report into `<config_dir>/logs/dangofbt-crash-<unix_secs>.log` and prunes
/// older crash files beyond `MAX_CRASH_LOG_FILES`.
pub fn write_crash_report(
    config_dir: &Path,
    message: &str,
    location: Option<&str>,
    backtrace: &str,
) -> io::Result<PathBuf> {
    let logs_dir = config_dir.join("logs");
    fs::create_dir_all(&logs_dir)?;
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let path = unique_log_path(&logs_dir, &format!("{CRASH_LOG_PREFIX}{unix_secs}"));
    let mut body = String::new();
    body.push_str(&format!(
        "[ERROR] (crash) {} panic at unix={unix_secs}\n",
        crate::brand::APP_NAME
    ));
    body.push_str(&format!("[ERROR] (crash) message: {message}\n"));
    if let Some(loc) = location {
        body.push_str(&format!("[ERROR] (crash) location: {loc}\n"));
    }
    if !backtrace.trim().is_empty() {
        body.push_str("[ERROR] (crash) backtrace:\n");
        body.push_str(backtrace);
        if !backtrace.ends_with('\n') {
            body.push('\n');
        }
    }
    fs::write(&path, body)?;

    if let Ok(entries) = fs::read_dir(&logs_dir) {
        let mut crash_files: Vec<(SystemTime, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let p = entry.path();
                let name = p.file_name()?.to_str()?;
                if !name.starts_with(CRASH_LOG_PREFIX) || !name.ends_with(".log") {
                    return None;
                }
                let mtime = entry.metadata().ok()?.modified().unwrap_or(UNIX_EPOCH);
                Some((mtime, p))
            })
            .collect();
        if crash_files.len() > MAX_CRASH_LOG_FILES {
            crash_files.sort_by_key(|(mtime, _)| std::cmp::Reverse(*mtime));
            for (_, stale) in crash_files.into_iter().skip(MAX_CRASH_LOG_FILES) {
                let _ = fs::remove_file(stale);
            }
        }
    }
    Ok(path)
}

/// Installs a process-wide panic hook once that writes local crash reports into `<config_dir>/logs/`
/// before chaining to the previous panic hook.
pub fn install_local_crash_hook(config_dir: &Path) {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    let dir = config_dir.to_path_buf();
    INSTALLED.call_once(move || {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_owned()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "panic".to_owned()
            };
            let loc = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
            let bt = std::backtrace::Backtrace::force_capture().to_string();
            let _ = write_crash_report(&dir, &msg, loc.as_deref(), &bt);
            prev(info);
        }));
    });
}

fn parse_log_header(id: u64, default_source: &str, line: &str) -> Option<LogEntry> {
    let (ts, rest) = line.split_once(" [")?;
    let (level, message) = rest.split_once(']')?;
    let timestamp = ts.trim();
    let timestamp = timestamp
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(timestamp);
    parse_log_timestamp_ns(timestamp)?;
    let mut source = default_source;
    let mut message = message.trim_start();
    if let Some(rest) = message.strip_prefix('(')
        && let Some((src, msg)) = rest.split_once(')')
    {
        if default_source == "dangofbt_server" {
            source = src.trim();
        }
        message = msg.trim_start();
    }
    Some(LogEntry {
        id,
        timestamp: timestamp.into(),
        source: source.into(),
        level: LogLevel::parse(level).unwrap_or(LogLevel::Info),
        message: message.into(),
    })
}

fn infer_log_level(trimmed: &str) -> LogLevel {
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("error") {
        LogLevel::Error
    } else if lower.contains("warn") {
        LogLevel::Warn
    } else if lower.contains("debug") {
        LogLevel::Debug
    } else if lower.contains("trace") {
        LogLevel::Trace
    } else {
        LogLevel::Info
    }
}

/// One chronologically merged log entry ready for UI consumption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedLogEntry {
    pub id: Box<str>,
    pub timestamp: Box<str>,
    pub source: Box<str>,
    pub origin: Box<str>,
    pub level: LogLevel,
    pub message: Box<str>,
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

fn parse_ascii_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut val = 0u32;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        val = val.checked_mul(10)?.checked_add(u32::from(b - b'0'))?;
    }
    Some(val)
}

/// Parses an ISO-8601 or space-separated log timestamp into UTC nanoseconds since Unix epoch.
#[must_use]
pub fn parse_log_timestamp_ns(raw: &str) -> Option<i128> {
    let s = raw.trim();
    let bytes = s.as_bytes();
    if bytes.len() < 19
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || (bytes[10] != b'T' && bytes[10] != b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = i64::from(parse_ascii_u32(&bytes[0..4])?);
    let month = parse_ascii_u32(&bytes[5..7])?;
    let day = parse_ascii_u32(&bytes[8..10])?;
    let hour = parse_ascii_u32(&bytes[11..13])?;
    let minute = parse_ascii_u32(&bytes[14..16])?;
    let second = parse_ascii_u32(&bytes[17..19])?;

    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }

    let mut rest = &bytes[19..];
    let mut nanos = 0u32;
    if let Some(&b'.') = rest.first() {
        rest = &rest[1..];
        let frac_len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
        if frac_len == 0 {
            return None;
        }
        let mut scale = 100_000_000u32;
        for &b in &rest[..frac_len.min(9)] {
            nanos += u32::from(b - b'0') * scale;
            scale /= 10;
        }
        rest = &rest[frac_len..];
    }

    let offset_secs: i64 = match rest {
        b"" | b"Z" | b"z" => 0,
        [sign @ (b'+' | b'-'), tz @ ..] => {
            let (tz_h, tz_m) = match tz {
                [h1, h2, m1, m2] => (parse_ascii_u32(&[*h1, *h2])?, parse_ascii_u32(&[*m1, *m2])?),
                [h1, h2, b':', m1, m2] => {
                    (parse_ascii_u32(&[*h1, *h2])?, parse_ascii_u32(&[*m1, *m2])?)
                }
                _ => return None,
            };
            if tz_h > 23 || tz_m > 59 {
                return None;
            }
            let abs_secs = i64::from(tz_h) * 3600 + i64::from(tz_m) * 60;
            if *sign == b'+' { abs_secs } else { -abs_secs }
        }
        _ => return None,
    };

    let days = days_from_civil(year, month, day);
    let local_secs =
        days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second.min(59));
    let utc_secs = local_secs - offset_secs;
    Some(i128::from(utc_secs) * 1_000_000_000 + i128::from(nanos))
}

/// Merges in-memory server logs and external log streams into strictly monotonic ascending order.
#[must_use]
pub fn merge_logs_chronologically(
    server_entries: Vec<LogEntry>,
    external_streams: Vec<(LogFileInfo, Vec<LogEntry>)>,
) -> Vec<MergedLogEntry> {
    let total = server_entries.len()
        + external_streams
            .iter()
            .map(|(_, lines)| lines.len())
            .sum::<usize>();
    let mut keyed: Vec<(i128, usize, usize, MergedLogEntry)> = Vec::with_capacity(total);

    let mut last_server_ts: Option<i128> = None;
    for (seq, entry) in server_entries.into_iter().enumerate() {
        let sort_ts = match parse_log_timestamp_ns(&entry.timestamp) {
            Some(ts) => {
                last_server_ts = Some(ts);
                ts
            }
            None => last_server_ts.unwrap_or(i128::MIN),
        };
        let origin: Box<str> = match entry.source.as_ref() {
            "bindings_provider" => "bindings_provider".into(),
            "openvr_driver" => "openvr_driver".into(),
            _ => "dangofbt_server".into(),
        };
        keyed.push((
            sort_ts,
            0,
            seq,
            MergedLogEntry {
                id: entry.id.to_string().into_boxed_str(),
                timestamp: entry.timestamp,
                source: entry.source,
                origin,
                level: entry.level,
                message: entry.message,
            },
        ));
    }

    for (stream_idx, (file, lines)) in external_streams.into_iter().enumerate() {
        let stream_order = stream_idx + 1;
        let mut last_ext_ts: Option<i128> = None;
        for (seq, line) in lines.into_iter().enumerate() {
            let sort_ts = match parse_log_timestamp_ns(&line.timestamp) {
                Some(ts) => {
                    last_ext_ts = Some(ts);
                    ts
                }
                None => last_ext_ts.unwrap_or(i128::MIN),
            };
            keyed.push((
                sort_ts,
                stream_order,
                seq,
                MergedLogEntry {
                    id: format!("ext:{}:{}", file.id, line.id).into_boxed_str(),
                    timestamp: line.timestamp,
                    source: line.source,
                    origin: file.source.clone(),
                    level: line.level,
                    message: line.message,
                },
            ));
        }
    }

    keyed.sort_by_key(|a| (a.0, a.1, a.2));
    keyed.into_iter().map(|(_, _, _, entry)| entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn ring_buffer_evicts_oldest_entries_and_keeps_monotonic_ids() {
        let logs = ServerLogBuffer::with_capacity(3);
        logs.push(LogLevel::Trace, "src", "one");
        logs.push(LogLevel::Info, "src", "two");
        logs.push(LogLevel::Warn, "src", "three");
        logs.push(LogLevel::Error, "src", "four");
        let entries = logs.snapshot();
        assert_eq!(entries.len(), 3);
        assert_eq!(
            entries
                .iter()
                .map(|e| (e.id, e.message.as_ref()))
                .collect::<Vec<_>>(),
            vec![(2, "two"), (3, "three"), (4, "four")]
        );
        assert!(entries[0].timestamp.ends_with('Z'));
    }

    #[test]
    fn export_filters_by_minimum_level() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-log-export-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let logs = ServerLogBuffer::with_capacity(10);
        logs.push(LogLevel::Debug, "udp", "debug msg");
        logs.push(LogLevel::Info, "runtime", "info msg");
        logs.push(LogLevel::Warn, "osc", "warn msg");
        logs.push(LogLevel::Error, "config", "error msg");

        let path = logs.export_to_dir(&dir, Some(LogLevel::Warn)).unwrap();
        let body = fs::read_to_string(&path).unwrap();
        assert!(!body.contains("debug msg"));
        assert!(!body.contains("info msg"));
        assert!(body.contains("[WARN] (osc) warn msg"));
        assert!(body.contains("[ERROR] (config) error msg"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn formats_known_epoch_timestamp() {
        let ts = UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
        assert_eq!(format_utc_iso_ms(ts), "2023-11-14T22:13:20.123Z");
        assert_eq!(LogLevel::parse("WARN"), Some(LogLevel::Warn));
        assert_eq!(LogLevel::parse("unknown"), None);
    }

    #[test]
    fn clear_and_external_driver_log_files_list_and_parse_tail() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-log-files-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let logs_dir = dir.join("logs");
        fs::create_dir_all(&logs_dir).unwrap();

        let logs = ServerLogBuffer::with_capacity(8);
        logs.info("runtime", "hello");
        assert_eq!(logs.snapshot().len(), 1);
        logs.clear();
        assert!(logs.snapshot().is_empty());

        logs.warn("udp", "exported warning");
        let _exported = logs.export_to_dir(&dir, None).unwrap();

        // Write a >64 KiB OpenVR driver log using upstream's real bracketed driver format.
        let driver_log = logs_dir.join("slimevr-openvr-driver.log");
        let mut big = "padding line to force >64KiB seek\n".repeat(2200);
        big.push_str("[2026-10-15 23:09:49.011753034+0000] [WARN] retrying socket\n");
        big.push_str("[2026-11-28 10:00:00] [ERROR] ipc pipe disconnected\n");
        fs::write(&driver_log, big.as_bytes()).unwrap();

        let listed = list_log_files(&dir);
        assert!(listed.iter().any(|f| f.source.as_ref() == "openvr_driver"));
        assert!(
            listed
                .iter()
                .any(|f| f.source.as_ref() == "dangofbt_server")
        );

        let tail = read_log_file_tail(&driver_log, "openvr_driver", 50).unwrap();
        let prev = &tail[tail.len() - 2];
        assert_eq!(
            prev.timestamp.as_ref(),
            "2026-10-15 23:09:49.011753034+0000"
        );
        assert_eq!(prev.level, LogLevel::Warn);
        assert_eq!(prev.message.as_ref(), "retrying socket");
        let last = tail.last().expect("tail has final error line");
        assert_eq!(last.timestamp.as_ref(), "2026-11-28 10:00:00");
        assert_eq!(last.level, LogLevel::Error);
        assert_eq!(last.source.as_ref(), "openvr_driver");
        assert_eq!(last.message.as_ref(), "ipc pipe disconnected");

        let cleared_offset = fs::metadata(&driver_log).unwrap().len();
        assert!(
            read_log_file_tail_since(&driver_log, "openvr_driver", cleared_offset, 50)
                .unwrap()
                .is_empty()
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn multiline_driver_tail_keeps_metadata_across_line_byte_and_clear_boundaries() {
        let path = std::env::temp_dir().join(format!("dangofbt-stack-{}.log", std::process::id()));
        let header = "[2026-10-15 23:09:49.011753034+0000] [ERROR] disconnect\r\n";
        let trace = "  at driver [slot 2]\r\ncaused by: timeout\r\n";
        let rest = "[2026-10-15 23:09:50] [DEBUG] connected\n[WARN] unrelated error\n";
        fs::write(&path, format!("{header}{trace}{rest}")).unwrap();
        let offset = header.len() as u64;
        let full = read_log_file_full(&path, "openvr_driver").unwrap();
        assert_eq!(full[1].id, offset + 1);
        assert_eq!(full[1].message.as_ref(), "at driver [slot 2]");
        for entry in &full[1..=2] {
            assert_eq!(entry.timestamp, full[0].timestamp);
            assert_eq!(entry.level, LogLevel::Error);
            assert_eq!(entry.source.as_ref(), "openvr_driver");
        }
        assert_eq!(full[3].level, LogLevel::Debug);
        assert_eq!(full[3].timestamp.as_ref(), "2026-10-15 23:09:50");
        assert_eq!(full[4].level, LogLevel::Warn);
        assert!(full[4].timestamp.is_empty());
        let since = read_log_file_tail_since(&path, "openvr_driver", offset, 10).unwrap();
        assert_eq!(since, full[1..]);
        let tail = read_log_file_tail(&path, "openvr_driver", 3).unwrap();
        assert_eq!(tail, full[2..]);
        let bytes = (trace.len() + rest.len() - 2) as u64;
        let window = read_log_file_window(&path, "openvr_driver", 0, bytes, 10).unwrap();
        assert_eq!(window, full[2..]);

        fs::write(
            &path,
            "2026-10-15T23:09:49Z [WARN] (ipc) close\n   at read\n",
        )
        .unwrap();
        let tail = read_log_file_tail(&path, "dangofbt_server", 1).unwrap();
        assert_eq!(tail[0].source.as_ref(), "ipc");
        assert_eq!(tail[0].level, LogLevel::Warn);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn with_log_dir_persists_entries_and_prunes_old_session_files() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-session-logs-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let logs_dir = dir.join("logs");
        fs::create_dir_all(&logs_dir).unwrap();
        for idx in 0..12u64 {
            let old = logs_dir.join(format!("{SESSION_LOG_PREFIX}20260101-{idx:06}.log"));
            fs::write(old, b"old\n").unwrap();
        }

        let logs = ServerLogBuffer::with_log_dir(&dir);
        let session_path = logs.session_log_path().expect("session log created");
        logs.info("runtime", "session started");
        logs.warn("hid", "sample warning");
        logs.flush();

        let body = fs::read_to_string(&session_path).unwrap();
        assert!(body.contains("[INFO] (runtime) session started"));
        assert!(body.contains("[WARN] (hid) sample warning"));

        let listed = list_log_files(&dir);
        let session_count = listed
            .iter()
            .filter(|f| f.name.starts_with(SESSION_LOG_PREFIX))
            .count();
        assert_eq!(session_count, MAX_SESSION_LOG_FILES);

        logs.info("runtime", "flushed on drop");
        drop(logs);
        let body_after_drop = fs::read_to_string(&session_path).unwrap();
        assert!(body_after_drop.contains("[INFO] (runtime) flushed on drop"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_reader_bundle_export_and_crash_report_work_end_to_end() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-log-bundle-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let logs_dir = dir.join("logs");
        fs::create_dir_all(&logs_dir).unwrap();

        // Write > 500 lines to verify full-file reading is not capped at 500.
        let big_file = logs_dir.join("slimevr-session-big.log");
        let mut big_content = String::new();
        for i in 0..750 {
            big_content.push_str(&format!("2026-01-01T00:00:00Z [INFO] (core) line {i}\n"));
        }
        fs::write(&big_file, &big_content).unwrap();
        let read_all = read_log_file_full(&big_file, "dangofbt_server").unwrap();
        assert_eq!(read_all.len(), 750);

        // Write a crash report and verify it is listed and rotated.
        let crash_path =
            write_crash_report(&dir, "boom", Some("src/main.rs:42:5"), "frame 0\n").unwrap();
        let crash_body = fs::read_to_string(&crash_path).unwrap();
        assert!(crash_body.contains("message: boom"));
        assert!(crash_body.contains("location: src/main.rs:42:5"));
        assert!(crash_body.contains("frame 0"));
        assert!(list_log_files(&dir).iter().any(|f| f.path == crash_path));

        // Export viewed file specifically.
        let ring = ServerLogBuffer::with_log_dir(&dir);
        ring.info("runtime", "live line");
        let viewed_export = export_log_bundle(
            &dir,
            &ring,
            None,
            None,
            Some("dangofbt_server:slimevr-session-big.log"),
        )
        .unwrap();
        let viewed_body = fs::read_to_string(&viewed_export).unwrap();
        assert!(viewed_body.contains("=== dangofbt_server :: slimevr-session-big.log ==="));
        assert!(viewed_body.contains("line 749"));
        assert!(!viewed_body.contains("live line"));

        // Export all server logs (includes live + historical + crash, skips prior export).
        let all_export =
            export_log_bundle(&dir, &ring, None, Some("dangofbt_server"), None).unwrap();
        let all_body = fs::read_to_string(&all_export).unwrap();
        assert!(all_body.contains("=== dangofbt_server :: live ==="));
        assert!(all_body.contains("live line"));
        assert!(all_body.contains("message: boom"));
        assert!(!all_body.contains(viewed_export.file_name().unwrap().to_str().unwrap()));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_mixed_log_timestamps_and_merges_chronologically() {
        let known = UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
        let iso = format_utc_iso_ms(known);
        assert_eq!(
            parse_log_timestamp_ns(&iso),
            Some(1_700_000_000_123_000_000)
        );
        assert_eq!(
            parse_log_timestamp_ns("2026-10-15 23:09:49.011753034+0000"),
            Some(parse_log_timestamp_ns("2026-10-15T23:09:49Z").unwrap() + 11_753_034)
        );
        assert_eq!(
            parse_log_timestamp_ns("2026-10-16 07:09:49.011753034+08:00"),
            parse_log_timestamp_ns("2026-10-15 23:09:49.011753034+0000")
        );
        assert_eq!(
            parse_log_timestamp_ns("2026-10-15 18:09:49-0500"),
            parse_log_timestamp_ns("2026-10-15 23:09:49Z")
        );
        assert_eq!(parse_log_timestamp_ns("not-a-timestamp"), None);

        let server = vec![
            LogEntry {
                id: 1,
                timestamp: "2026-11-28T12:00:02.000Z".into(),
                source: "runtime".into(),
                level: LogLevel::Info,
                message: "server middle".into(),
            },
            LogEntry {
                id: 2,
                timestamp: "".into(),
                source: "runtime".into(),
                level: LogLevel::Info,
                message: "server continuation".into(),
            },
            LogEntry {
                id: 3,
                timestamp: "2026-11-28T12:00:05.000Z".into(),
                source: "bindings_provider".into(),
                level: LogLevel::Info,
                message: "server late".into(),
            },
        ];
        let driver_rust = LogFileInfo {
            id: "openvr_driver:slimevr-rust-openvr-driver.log".into(),
            name: "slimevr-rust-openvr-driver.log".into(),
            source: "openvr_driver".into(),
            size_bytes: 100,
            path: PathBuf::from("rust-driver.log"),
        };
        let driver_legacy = LogFileInfo {
            id: "openvr_driver:slimevr-openvr-driver.log".into(),
            name: "slimevr-openvr-driver.log".into(),
            source: "openvr_driver".into(),
            size_bytes: 100,
            path: PathBuf::from("legacy-driver.log"),
        };
        let merged = merge_logs_chronologically(
            server,
            vec![
                (
                    driver_rust,
                    vec![
                        LogEntry {
                            id: 1,
                            timestamp: "2026-11-28 12:00:01.000Z".into(),
                            source: "openvr_driver".into(),
                            level: LogLevel::Info,
                            message: "rust driver early".into(),
                        },
                        LogEntry {
                            id: 2,
                            timestamp: "2026-11-28 12:00:04.000000000+0000".into(),
                            source: "openvr_driver".into(),
                            level: LogLevel::Warn,
                            message: "rust driver mid-late".into(),
                        },
                    ],
                ),
                (
                    driver_legacy,
                    vec![LogEntry {
                        id: 1,
                        timestamp: "2026-11-28 12:00:03.500+00:00".into(),
                        source: "openvr_driver".into(),
                        level: LogLevel::Error,
                        message: "legacy driver middle".into(),
                    }],
                ),
            ],
        );

        let messages: Vec<&str> = merged.iter().map(|e| e.message.as_ref()).collect();
        assert_eq!(
            messages,
            vec![
                "rust driver early",
                "server middle",
                "server continuation",
                "legacy driver middle",
                "rust driver mid-late",
                "server late",
            ]
        );
        let ids: HashSet<&str> = merged.iter().map(|e| e.id.as_ref()).collect();
        assert_eq!(ids.len(), merged.len());
    }

    #[test]
    fn buffer_revision_and_external_file_id_dedup_work() {
        let logs = ServerLogBuffer::with_capacity(4);
        assert_eq!(logs.revision(), 0);
        logs.info("runtime", "one");
        assert_eq!(logs.revision(), 1);
        logs.warn("runtime", "two");
        assert_eq!(logs.revision(), 2);
        logs.clear();
        assert_eq!(logs.revision(), 3);

        let root = std::env::temp_dir().join(format!(
            "dangofbt-ext-dedup-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let dir_a = root.join("a");
        let dir_b = root.join("b");
        fs::create_dir_all(&dir_a).unwrap();
        fs::create_dir_all(&dir_b).unwrap();
        fs::write(dir_a.join("slimevr-openvr-driver.log"), b"a\n").unwrap();
        fs::write(dir_b.join("slimevr-openvr-driver.log"), b"b\n").unwrap();

        let listed = list_external_log_files_in_dirs(&[dir_a, dir_b]);
        assert_eq!(listed.len(), 2);
        assert_eq!(
            listed[0].id.as_ref(),
            "openvr_driver:slimevr-openvr-driver.log"
        );
        assert_eq!(
            listed[1].id.as_ref(),
            "openvr_driver:slimevr-openvr-driver.log#2"
        );

        let _ = fs::remove_dir_all(&root);
    }
}
