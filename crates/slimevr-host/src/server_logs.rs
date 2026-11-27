//! Bounded in-memory server log buffer and file exporter.

use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_ENTRIES: usize = 2000;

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
struct Inner {
    next_id: u64,
    capacity: usize,
    entries: VecDeque<LogEntry>,
}

/// Thread-safe bounded ring buffer capturing server lifecycle and diagnostic logs.
#[derive(Debug)]
pub struct ServerLogBuffer {
    inner: Mutex<Inner>,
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
            inner: Mutex::new(Inner {
                next_id: 1,
                capacity,
                entries: VecDeque::with_capacity(capacity.min(256)),
            }),
        }
    }

    /// Appends a log entry with a monotonic ID and current UTC timestamp.
    pub fn push(
        &self,
        level: LogLevel,
        source: impl Into<Box<str>>,
        message: impl Into<Box<str>>,
    ) {
        let timestamp = format_utc_iso_ms(SystemTime::now()).into_boxed_str();
        let mut inner = self.inner.lock().expect("server log buffer poisoned");
        let id = inner.next_id;
        inner.next_id = inner.next_id.wrapping_add(1).max(1);
        if inner.entries.len() == inner.capacity {
            inner.entries.pop_front();
        }
        inner.entries.push_back(LogEntry {
            id,
            timestamp,
            source: source.into(),
            level,
            message: message.into(),
        });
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

    /// Writes entries meeting `min_level` to `<config_dir>/logs/slimevr-<utc>.log`.
    pub fn export_to_dir(
        &self,
        config_dir: &Path,
        min_level: Option<LogLevel>,
    ) -> io::Result<PathBuf> {
        let logs_dir = config_dir.join("logs");
        fs::create_dir_all(&logs_dir)?;
        let stamp = format_utc_filename_stamp(SystemTime::now());
        let mut path = logs_dir.join(format!("slimevr-{stamp}.log"));
        let mut suffix = 1u32;
        while path.exists() {
            path = logs_dir.join(format!("slimevr-{stamp}-{suffix}.log"));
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

fn format_utc_filename_stamp(now: SystemTime) -> String {
    let (year, month, day, hour, minute, second, _) = utc_parts(now);
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}")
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
            entries.iter().map(|e| (e.id, e.message.as_ref())).collect::<Vec<_>>(),
            vec![(2, "two"), (3, "three"), (4, "four")]
        );
        assert!(entries[0].timestamp.ends_with('Z'));
    }

    #[test]
    fn export_filters_by_minimum_level() {
        let dir = std::env::temp_dir().join(format!(
            "slimevr-log-export-{}",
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
}
