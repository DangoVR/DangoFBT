//! File and OpenVR-host log sink for the OpenVR tracker driver.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum existing log file size (12 MB) before truncating on driver startup.
const MAX_LOG_BYTES: u64 = 12_000_000;

/// Log level constants shared across the C ABI.
pub const LOG_TRACE: u8 = 0;
pub const LOG_DEBUG: u8 = 1;
pub const LOG_INFO: u8 = 2;
pub const LOG_WARN: u8 = 3;
pub const LOG_ERROR: u8 = 4;

/// Thread-safe driver logger writing to `dangofbt-openvr-driver.log`.
pub struct DriverLogger {
    file: Mutex<Option<File>>,
}

impl std::fmt::Debug for DriverLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DriverLogger").finish_non_exhaustive()
    }
}

impl DriverLogger {
    /// Opens the default driver log file (`<config_dir>/logs/dangofbt-openvr-driver.log`).
    #[must_use]
    pub fn open_default() -> Self {
        let file = default_log_dir().and_then(|dir| {
            fs::create_dir_all(&dir).ok()?;
            open_log_file(&dir.join("dangofbt-openvr-driver.log"), MAX_LOG_BYTES).ok()
        });
        Self {
            file: Mutex::new(file),
        }
    }

    /// Writes a formatted line to the log file.
    pub fn write_line(&self, level: u8, message: &str) {
        let tag = match level {
            LOG_TRACE => "TRACE",
            LOG_DEBUG => "DEBUG",
            LOG_INFO => "INFO",
            LOG_WARN => "WARN",
            _ => "ERROR",
        };
        let ts = format_utc_timestamp(SystemTime::now());
        if let Ok(mut guard) = self.file.lock()
            && let Some(file) = guard.as_mut()
        {
            let _ = writeln!(file, "[{ts}] [{tag}] {message}");
        }
    }
}

fn open_log_file(path: &Path, max_bytes: u64) -> io::Result<File> {
    let existing_size = fs::metadata(path).ok().map(|meta| meta.len());
    if let Some(size) = existing_size
        && size > max_bytes
    {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)?;
        let ts = format_utc_timestamp(SystemTime::now());
        let _ = writeln!(file, "[{ts}] [INFO] Log file truncated (size={size})");
        return Ok(file);
    }
    OpenOptions::new().create(true).append(true).open(path)
}

fn default_log_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("DANGOFBT_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_CONFIG_DIR").filter(|v| !v.is_empty()))
    {
        return Some(PathBuf::from(dir).join("logs"));
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(|dir| PathBuf::from(dir).join("dangofbt").join("logs"))
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|home| PathBuf::from(home).join(".config"))
            })?;
        Some(base.join("dangofbt").join("logs"))
    }
}

fn format_utc_timestamp(now: SystemTime) -> String {
    let dur = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    let total_secs = dur.as_secs();
    let millis = dur.subsec_millis();
    let days = (total_secs / 86_400) as i64;
    let secs_of_day = total_secs % 86_400;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_test_log(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "dangofbt-driver-log-{name}-{}-{nanos}.log",
            std::process::id()
        ))
    }

    #[test]
    fn open_log_file_creates_missing_file_and_appends() {
        let path = unique_test_log("create");
        let _ = fs::remove_file(&path);
        let mut file = open_log_file(&path, 64).unwrap();
        writeln!(file, "first").unwrap();
        drop(file);
        assert_eq!(fs::read_to_string(&path).unwrap(), "first\n");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn open_log_file_preserves_contents_below_and_at_threshold() {
        let path = unique_test_log("threshold");
        fs::write(&path, "12345").unwrap();
        let mut file = open_log_file(&path, 6).unwrap();
        write!(file, "6").unwrap();
        drop(file);
        assert_eq!(fs::read_to_string(&path).unwrap(), "123456");

        let mut file = open_log_file(&path, 6).unwrap();
        write!(file, "7").unwrap();
        drop(file);
        assert_eq!(fs::read_to_string(&path).unwrap(), "1234567");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn open_log_file_truncates_when_larger_than_threshold() {
        let path = unique_test_log("truncate");
        fs::write(&path, "0123456789").unwrap();
        let mut file = open_log_file(&path, 8).unwrap();
        writeln!(file, "after").unwrap();
        drop(file);

        let contents = fs::read_to_string(&path).unwrap();
        assert!(!contents.contains("0123456789"));
        assert!(contents.contains("Log file truncated (size=10)"));
        assert!(contents.ends_with("after\n"));
        let _ = fs::remove_file(&path);
    }
}
