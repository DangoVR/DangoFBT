//! Receiver RSSI tables have no end marker. Snapshots contain only observations
//! validated so far, not a claim that the scan has finished.

use std::sync::Arc;

use crate::DecodeError;

const MAX_LINE_BYTES: usize = 4096;
const MAX_LOG_BYTES: usize = 256 * 1024;
const TABLE_HEADER: &str = "All channels sorted by RSSI (lower is better):";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    pub channel: u8,
    pub rssi_dbm: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recommendation {
    Unknown,
    None,
    Channel(Sample),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReport {
    /// Logs can cover the full byte range, independent of settable RF channels.
    pub channel_range: (u8, u8),
    pub current_channel: Option<u8>,
    pub recommendation: Recommendation,
    /// Sorted by channel. A recommendation alone is not a measured sample.
    pub samples: Vec<Sample>,
    pub excluded_channels: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ScanSnapshot {
    pub scan_id: u64,
    pub report: Arc<ScanReport>,
}

#[derive(Debug)]
struct ActiveScan {
    sweeps: u32,
    table_seen: bool,
    report: Arc<ScanReport>,
}

#[derive(Debug, Default)]
pub struct ScanDecoder {
    ansi: AnsiFilter,
    scan_id: u64,
    active: Option<ActiveScan>,
    latest_error: Option<DecodeError>,
}

impl ScanDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed a complete console line. Only changed, usable reports are emitted.
    /// Malformed scan data invalidates the current table until a fresh header.
    pub fn feed_line(&mut self, line: &str) -> Option<ScanSnapshot> {
        if line.len() > MAX_LINE_BYTES {
            self.discard_line(line.as_bytes());
            return None;
        }
        let line = self.ansi.filter(line).trim();
        if line.starts_with("RSSI scan (") {
            let Some(header) = header(line) else {
                self.invalidate("Malformed RSSI scan header");
                return None;
            };
            let Some(scan_id) = self.scan_id.checked_add(1) else {
                self.invalidate("RSSI scan identifier exhausted");
                return None;
            };
            self.scan_id = scan_id;
            self.latest_error = None;
            self.active = Some(ActiveScan {
                sweeps: header.sweeps,
                table_seen: false,
                report: Arc::new(ScanReport {
                    channel_range: header.range,
                    current_channel: None,
                    recommendation: Recommendation::Unknown,
                    samples: Vec::new(),
                    excluded_channels: Vec::new(),
                }),
            });
            return None;
        }
        // A rejected second request leaves the first scan running. Radio busy
        // instead belongs to a new attempt that failed before its header.
        if line == "RSSI scan already in progress" && self.active.is_none() {
            self.invalidate("RSSI scan was not admitted");
            return None;
        }
        if matches!(
            line,
            "RSSI scan busy: radio in use"
                | "RSSI scan could not stop radio"
                | "RSSI RADIO/frontend cleanup failed; retaining radio owner"
        ) || line.starts_with("RSSI scan home radio restore failed:")
        {
            self.invalidate("Receiver reported an RSSI scan failure");
            return None;
        }
        let active = self.active.as_mut()?;
        let Some(changed) = active.observe(line) else {
            self.invalidate("Malformed or conflicting RSSI scan data");
            return None;
        };
        (changed && active.usable()).then(|| ScanSnapshot {
            scan_id: self.scan_id,
            report: Arc::clone(&active.report),
        })
    }

    /// Advance escape state across discarded bytes, including partial lines
    /// from a framer that exceeded its byte limit or saw invalid UTF-8.
    pub fn discard_line(&mut self, bytes: &[u8]) {
        self.ansi.discard(bytes);
        self.invalidate("RSSI console line was discarded");
    }

    fn invalidate(&mut self, reason: &'static str) {
        self.active = None;
        self.latest_error = Some(DecodeError(reason));
    }
}

/// Import only the newest scan. A failed or incomplete attempt supersedes older data.
pub fn parse_log(text: &str) -> Result<Arc<ScanReport>, DecodeError> {
    if text.len() > MAX_LOG_BYTES {
        return Err(DecodeError("RSSI log exceeds the 256 KiB import limit"));
    }
    let mut decoder = ScanDecoder::new();
    for line in text.split(['\r', '\n']) {
        decoder.feed_line(line);
    }
    if let Some(error) = decoder.latest_error {
        return Err(error);
    }
    match decoder.active {
        Some(active) if active.usable() => Ok(active.report),
        Some(_) => Err(DecodeError("Latest RSSI scan has no validated result")),
        None => Err(DecodeError("No recognized RSSI scan found in the log")),
    }
}

enum SamplePosition {
    Duplicate,
    Insert(usize),
}

impl ActiveScan {
    fn usable(&self) -> bool {
        self.table_seen
            && (!self.report.samples.is_empty()
                || self.report.recommendation == Recommendation::None)
    }

    fn observe(&mut self, line: &str) -> Option<bool> {
        if let Some(value) = line.strip_prefix("Current channel (effective):") {
            let channel = channel(value.strip_prefix(' ')?)?;
            if let Some(previous) = self.report.current_channel {
                return (previous == channel).then_some(false);
            }
            Arc::make_mut(&mut self.report).current_channel = Some(channel);
            return Some(true);
        }
        if line.starts_with("Recommended:") {
            let recommendation = recommendation(line)?;
            if self.report.recommendation != Recommendation::Unknown {
                return (self.report.recommendation == recommendation).then_some(false);
            }
            match recommendation {
                Recommendation::None if !self.report.samples.is_empty() => return None,
                Recommendation::Channel(sample) => {
                    self.sample_position(sample)?;
                }
                _ => {}
            }
            Arc::make_mut(&mut self.report).recommendation = recommendation;
            return Some(true);
        }
        if line.starts_with("Channel ") && line.contains(" invalid:") {
            let channel = excluded(line, self.sweeps)?;
            if !self.in_range(channel)
                || self
                    .report
                    .samples
                    .binary_search_by_key(&channel, |s| s.channel)
                    .is_ok()
                || matches!(self.report.recommendation, Recommendation::Channel(s) if s.channel == channel)
            {
                return None;
            }
            let Err(index) = self.report.excluded_channels.binary_search(&channel) else {
                return Some(false);
            };
            Arc::make_mut(&mut self.report)
                .excluded_channels
                .insert(index, channel);
            return Some(true);
        }
        if line.starts_with("All channels sorted by RSSI") {
            if line != TABLE_HEADER {
                return None;
            }
            return Some(!std::mem::replace(&mut self.table_seen, true));
        }
        if !self.table_seen || !looks_like_row(line) {
            return Some(false);
        }

        // No snapshot escapes before the entire row succeeds. On error the
        // decoder drops this scan, leaving earlier Arc snapshots unchanged.
        let mut input = line;
        let mut changed = false;
        loop {
            let sample = cell(&mut input)?;
            if let SamplePosition::Insert(index) = self.sample_position(sample)? {
                Arc::make_mut(&mut self.report)
                    .samples
                    .insert(index, sample);
                changed = true;
            }
            let rest = input.trim_start_matches([' ', '\t']);
            if rest.is_empty() || log_suffix(rest) {
                return Some(changed);
            }
            if rest.len() == input.len() {
                return None;
            }
            input = rest;
        }
    }

    fn in_range(&self, channel: u8) -> bool {
        (self.report.channel_range.0..=self.report.channel_range.1).contains(&channel)
    }

    fn sample_position(&self, sample: Sample) -> Option<SamplePosition> {
        if !self.in_range(sample.channel)
            || self
                .report
                .excluded_channels
                .binary_search(&sample.channel)
                .is_ok()
            || self.report.recommendation == Recommendation::None
            || matches!(self.report.recommendation, Recommendation::Channel(s) if s.channel == sample.channel && s != sample)
        {
            return None;
        }
        let position = self
            .report
            .samples
            .binary_search_by_key(&sample.channel, |s| s.channel);
        match position {
            Ok(index) if self.report.samples[index] != sample => None,
            Ok(_) => Some(SamplePosition::Duplicate),
            Err(index) => Some(SamplePosition::Insert(index)),
        }
    }
}

struct Header {
    range: (u8, u8),
    sweeps: u32,
}

fn header(line: &str) -> Option<Header> {
    let mut input = line.strip_prefix("RSSI scan (ESB channels ")?;
    let first = u8::try_from(number(&mut input)?).ok()?;
    take(&mut input, "..")?;
    let last = u8::try_from(number(&mut input)?).ok()?;
    take(&mut input, "): samples/ch/sweep=")?;
    let samples = number(&mut input)?;
    take(&mut input, ", sweeps=")?;
    let sweeps = number(&mut input)?;
    take(&mut input, " (total=")?;
    let total = number(&mut input)?;
    take(&mut input, " samples/ch)")?;
    (input.is_empty()
        && first <= last
        && samples > 0
        && sweeps > 0
        && samples.checked_mul(sweeps) == Some(total))
    .then_some(Header {
        range: (first, last),
        sweeps,
    })
}

fn channel(mut input: &str) -> Option<u8> {
    let channel = u8::try_from(number(&mut input)?).ok()?;
    input.is_empty().then_some(channel)
}

fn recommendation(line: &str) -> Option<Recommendation> {
    if line == "Recommended: none (no valid complete channel measurements)" {
        return Some(Recommendation::None);
    }
    let mut input = line.strip_prefix("Recommended: channel ")?;
    let sample = cell(&mut input)?;
    input.is_empty().then_some(Recommendation::Channel(sample))
}

fn excluded(line: &str, sweeps: u32) -> Option<u8> {
    let mut input = line.strip_prefix("Channel ")?;
    let channel = u8::try_from(number(&mut input)?).ok()?;
    take(&mut input, " invalid: ")?;
    let failed = number(&mut input)?;
    take(&mut input, "/")?;
    let total = number(&mut input)?;
    take(&mut input, " visits failed; excluded")?;
    (input.is_empty() && failed > 0 && failed <= total && total == sweeps).then_some(channel)
}

fn looks_like_row(line: &str) -> bool {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && line[digits..].trim_start().starts_with('(')
}

fn cell(input: &mut &str) -> Option<Sample> {
    let channel = u8::try_from(number(input)?).ok()?;
    let rest = input.trim_start_matches([' ', '\t']);
    if rest.len() == input.len() {
        return None;
    }
    *input = rest;
    take(input, "(-")?;
    *input = input.trim_start_matches([' ', '\t']);
    let magnitude = number(input)?;
    if magnitude > 127 {
        return None;
    }
    take(input, " dBm)")?;
    Some(Sample {
        channel,
        rssi_dbm: -i16::try_from(magnitude).ok()?,
    })
}

fn number(input: &mut &str) -> Option<u32> {
    let digits = input.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let number = input[..digits].parse().ok()?;
    *input = &input[digits..];
    Some(number)
}

fn take(input: &mut &str, prefix: &str) -> Option<()> {
    *input = input.strip_prefix(prefix)?;
    Some(())
}

fn log_suffix(input: &str) -> bool {
    let Some(mut input) = input.strip_prefix('[') else {
        return false;
    };
    // Zephyr's timestamped log grammar, not an arbitrary '[' suffix.
    for separator in [":", ":", ".", ",", "] "] {
        if number(&mut input).is_none() || take(&mut input, separator).is_none() {
            return false;
        }
    }
    let Some(rest) = ["<inf> ", "<dbg> ", "<wrn> ", "<err> "]
        .iter()
        .find_map(|level| input.strip_prefix(level))
    else {
        return false;
    };
    let module = rest
        .bytes()
        .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(*byte, b'_' | b'-' | b'.'))
        .count();
    module > 0 && rest[module..].starts_with(':')
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Text,
    Escape,
    Csi,
    Osc,
    OscEscape,
    ControlString,
    ControlStringEscape,
}

#[derive(Debug, Default)]
struct AnsiFilter {
    state: State,
    scratch: String,
    pending_c2: bool,
}

impl AnsiFilter {
    fn filter<'a>(&'a mut self, line: &'a str) -> &'a str {
        if std::mem::take(&mut self.pending_c2) {
            self.advance(char::REPLACEMENT_CHARACTER);
        }
        if self.state == State::Text
            && !line
                .bytes()
                .any(|byte| byte == 0xc2 || byte.is_ascii_control())
        {
            return line;
        }
        self.scratch.clear();
        self.scratch.reserve(line.len());
        for character in line.chars() {
            if self.advance(character) {
                // Unknown controls must not splice two numeric tokens together.
                self.scratch
                    .push(if character.is_control() && character != '\t' {
                        ' '
                    } else {
                        character
                    });
            }
        }
        &self.scratch
    }

    fn discard(&mut self, bytes: &[u8]) {
        // Only ASCII and UTF-8 C1 controls affect escape state. A continuation
        // byte such as 0x9c is ST only when preceded by 0xc2, even across calls.
        for &byte in bytes {
            if std::mem::take(&mut self.pending_c2) {
                if (0x80..=0xbf).contains(&byte) {
                    self.advance(char::from(byte));
                    continue;
                }
                self.advance(char::REPLACEMENT_CHARACTER);
            }
            match byte {
                0xc2 => {
                    self.pending_c2 = true;
                    continue;
                }
                0..=0x7f => self.advance(char::from(byte)),
                _ => self.advance(char::REPLACEMENT_CHARACTER),
            };
        }
    }

    fn advance(&mut self, character: char) -> bool {
        let visible =
            self.state == State::Text && !matches!(character, '\u{1b}' | '\u{90}'..='\u{9f}');
        self.state = match (self.state, character) {
            (State::Text, '\u{1b}') => State::Escape,
            (State::Text, '\u{9b}') => State::Csi,
            (State::Text, '\u{9d}') => State::Osc,
            (State::Text, '\u{90}' | '\u{98}' | '\u{9e}' | '\u{9f}') => State::ControlString,
            (State::Text, _) => State::Text,
            (State::Escape, '[') => State::Csi,
            (State::Escape, ']') => State::Osc,
            (State::Escape, 'P' | 'X' | '^' | '_') => State::ControlString,
            (State::Escape, '\u{1b}') => State::Escape,
            (State::Escape, _) => State::Text,
            (State::Csi, '\u{1b}') => State::Escape,
            (State::Csi, '\u{40}'..='\u{7e}') => State::Text,
            (State::Csi, _) => State::Csi,
            (State::Osc, '\u{7}' | '\u{9c}') => State::Text,
            (State::Osc, '\u{1b}') => State::OscEscape,
            (State::Osc, _) => State::Osc,
            (State::OscEscape, '\\' | '\u{7}' | '\u{9c}') => State::Text,
            (State::OscEscape, '\u{1b}') => State::OscEscape,
            (State::OscEscape, _) => State::Osc,
            (State::ControlString, '\u{9c}') => State::Text,
            (State::ControlString, '\u{1b}') => State::ControlStringEscape,
            (State::ControlString, _) => State::ControlString,
            (State::ControlStringEscape, '\\' | '\u{9c}') => State::Text,
            (State::ControlStringEscape, '\u{1b}') => State::ControlStringEscape,
            (State::ControlStringEscape, _) => State::ControlString,
        };
        visible
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_LINE_BYTES, MAX_LOG_BYTES, Recommendation, Sample, ScanDecoder, TABLE_HEADER, parse_log,
    };

    const HEADER: &str =
        "RSSI scan (ESB channels 0..88): samples/ch/sweep=50, sweeps=200 (total=10000 samples/ch)";
    const EMPTY: &str = "Recommended: none (no valid complete channel measurements)";
    const EXCLUDED: &str = "Channel 88 invalid: 1/200 visits failed; excluded";
    const BEST: &str = "Recommended: channel 86 (-69 dBm)";

    fn sample(channel: u8, rssi_dbm: i16) -> Sample {
        Sample { channel, rssi_dbm }
    }

    #[test]
    fn sparse_receiver_table_ignores_interleaved_logs_and_preserves_firmware_choice() {
        let lines = [
            "rssi_scan",
            "RSSI scan started",
            HEADER,
            "Current channel (effective): 84",
            BEST,
            "[00:00:19.017,578] <inf> esb_event: Total TPS: 0",
            "42 (-1 dBm)",
            TABLE_HEADER,
            " 88 (-66 dBm)   84 (-61 dBm)   78 (-47 dBm)   36 (-43 dBm)",
            "RSSI scan already in progress",
            "log message: 42 (-1 dBm)",
            "  8 (-43 dBm)    0 (-42 dBm) [00:00:20.018,035] <inf> esb_event: 42 (-1 dBm)",
        ];
        for separator in ["\n", "\r", "\r\n"] {
            let report = parse_log(&lines.join(separator)).unwrap();
            assert_eq!(report.channel_range, (0, 88));
            assert_eq!(report.current_channel, Some(84));
            assert_eq!(
                report.recommendation,
                Recommendation::Channel(sample(86, -69))
            );
            assert_eq!(
                report.samples,
                [
                    sample(0, -42),
                    sample(8, -43),
                    sample(36, -43),
                    sample(78, -47),
                    sample(84, -61),
                    sample(88, -66),
                ]
            );
        }
    }

    #[test]
    fn historical_channel_range_and_padded_magnitudes() {
        let log = format!(
            "RSSI scan (ESB channels 1..255): samples/ch/sweep=1, sweeps=1 (total=1 samples/ch)\n\
             {TABLE_HEADER}\n255 (-127 dBm) 4 (-0 dBm) 1 (- 5 dBm)"
        );
        let report = parse_log(&log).unwrap();
        assert_eq!(
            report.samples,
            [sample(1, -5), sample(4, 0), sample(255, -127)]
        );
        assert_eq!(report.recommendation, Recommendation::Unknown);
        assert!(parse_log(&format!("{log}\n0 (-42 dBm)")).is_err());
    }

    #[test]
    fn duplicate_rows_and_metadata_do_not_republish_or_mutate_snapshots() {
        let mut decoder = ScanDecoder::new();
        decoder.feed_line(HEADER);
        decoder.feed_line(TABLE_HEADER);
        let first = decoder.feed_line("86 (-69 dBm)").unwrap();
        assert!(decoder.feed_line("86 (-69 dBm) 86 (-69 dBm)").is_none());
        assert!(decoder.feed_line(TABLE_HEADER).is_none());
        let next = decoder.feed_line("2 (-22 dBm)").unwrap();
        assert_eq!(next.scan_id, first.scan_id);
        assert_eq!(next.report.samples, [sample(2, -22), sample(86, -69)]);
        assert_eq!(first.report.samples, [sample(86, -69)]);
        for line in [BEST, EXCLUDED, "Current channel (effective): 84"] {
            assert!(decoder.feed_line(line).is_some());
            assert!(decoder.feed_line(line).is_none());
        }
        assert!(decoder.feed_line("4 (-42 dBm) 86 (-68 dBm)").is_none());
        assert!(decoder.feed_line("6 (-22 dBm)").is_none());
        decoder.feed_line(HEADER);
        decoder.feed_line(TABLE_HEADER);
        let fresh = decoder.feed_line("8 (-43 dBm)").unwrap();
        assert_eq!(fresh.scan_id, first.scan_id + 1);
        assert_eq!(fresh.report.samples, [sample(8, -43)]);
        assert_eq!(fresh.report.current_channel, None);
    }

    #[test]
    fn exclusions_and_explicit_empty_result_require_consistent_evidence() {
        let log =
            format!("{HEADER}\n{EXCLUDED}\nChannel 4 invalid: 200/200 visits failed; excluded");
        assert!(parse_log(&format!("{log}\n{EMPTY}")).is_err());
        assert!(parse_log(&format!("{log}\n{TABLE_HEADER}")).is_err());
        let empty = format!("{log}\n{EMPTY}\n{TABLE_HEADER}");
        let report = parse_log(&empty).unwrap();
        assert_eq!(report.recommendation, Recommendation::None);
        assert!(report.samples.is_empty());
        assert_eq!(report.excluded_channels, [4, 88]);
        assert!(parse_log(&format!("{empty}\n2 (-22 dBm)")).is_err());
        assert!(parse_log(&format!("{log}\n{TABLE_HEADER}\n88 (-66 dBm)")).is_err());
        for bad in [
            "Recommended: channel 88 (-66 dBm)",
            "Channel 86 invalid: 0/200 visits failed; excluded",
            "Channel 86 invalid: 201/200 visits failed; excluded",
            "Channel 86 invalid: 1/100 visits failed; excluded",
            "Channel 89 invalid: 1/200 visits failed; excluded",
        ] {
            assert!(parse_log(&format!("{log}\n{bad}\n{TABLE_HEADER}\n2 (-22 dBm)")).is_err());
        }
    }

    #[test]
    fn malformed_or_conflicting_scan_cannot_be_amended() {
        let log =
            format!("{HEADER}\nCurrent channel (effective): 84\n{TABLE_HEADER}\n86 (-69 dBm)");
        for bad in [
            "2 (-22 dBm) 88 (-128 dBm)",
            "89 (-40 dBm)",
            "256 (-40 dBm)",
            "2 (+40 dBm)",
            "2 (-40 dBm",
            "2 (-4\x000 dBm)",
            "2 (-22 dBm) [arbitrary log payload]",
            "2 (-22 dBm) 2 (-23 dBm)",
            "Current channel (effective): 85",
            "Current channel (effective): 256",
            "Recommended: channel 86 (-68 dBm)",
            "Recommended: channel 89 (-69 dBm)",
            "Channel 86 invalid: 1/200 visits failed; excluded",
            "All channels sorted by RSSI: corrupted",
            EMPTY,
        ] {
            assert!(
                parse_log(&format!("{log}\n{bad}\n4 (-22 dBm)")).is_err(),
                "{bad}"
            );
        }
        for bad in [
            "86 (-68 dBm)",
            "Recommended: channel 2 (-22 dBm)",
            "Channel 86 invalid: 1/200 visits failed; excluded",
        ] {
            assert!(
                parse_log(&format!(
                    "{HEADER}\n{BEST}\n{TABLE_HEADER}\n{bad}\n2 (-22 dBm)"
                ))
                .is_err()
            );
        }
    }

    #[test]
    fn latest_attempt_supersedes_old_measurements_even_on_failure() {
        let log = format!("{HEADER}\n{BEST}\n{TABLE_HEADER}\n86 (-69 dBm)");
        for suffix in [
            HEADER,
            "RSSI scan (ESB channels 88..0): samples/ch/sweep=50, sweeps=200 (total=10000 samples/ch)",
            "RSSI scan (ESB channels 0..88): samples/ch/sweep=50, sweeps=200 (total=42 samples/ch)",
            "RSSI scan (ESB channels 0..88): samples/ch/sweep=0, sweeps=200 (total=0 samples/ch)",
            "RSSI scan (ESB channels 0..88): samples/ch/sweep=2147483648, sweeps=2 (total=0 samples/ch)",
            "RSSI scan busy: radio in use",
            "RSSI scan could not stop radio",
            "RSSI RADIO/frontend cleanup failed; retaining radio owner",
            "RSSI scan home radio restore failed: -5",
        ] {
            assert!(
                parse_log(&format!("{log}\n{suffix}\n{TABLE_HEADER}")).is_err(),
                "{suffix}"
            );
        }
        let newest = parse_log(&format!("{log}\n{HEADER}\n{TABLE_HEADER}\n2 (- 5 dBm)")).unwrap();
        assert_eq!(newest.samples, [sample(2, -5)]);
        assert_eq!(newest.recommendation, Recommendation::Unknown);
    }

    #[test]
    fn ansi_control_strings_hide_rows_and_headers_across_lines() {
        let log = format!(
            "\x1b[32m{HEADER}\x1b[0m\n{TABLE_HEADER}\n\
             \x1b]title\n{HEADER}\n88 (-1 dBm)\n\x1b\\\x1bPignored\n10 (-1 dBm)\n\
             \x1b\\\u{9d}hidden\n2 (-1 dBm)\n\u{9c}\x1b[3\n2m86 (-69 dBm)\u{9b}0m"
        );
        assert_eq!(parse_log(&log).unwrap().samples, [sample(86, -69)]);
    }

    #[test]
    fn byte_limits_are_inclusive_and_overflow_invalidates_the_table() {
        let log = format!("{HEADER}\n{TABLE_HEADER}\n2 (-22 dBm)\n");
        let mut full = log.clone();
        full.push_str(&"\n".repeat(MAX_LOG_BYTES - log.len()));
        assert!(parse_log(&full).is_ok());
        full.push('\n');
        assert!(parse_log(&full).is_err());
        let padded = format!("{log}{}", "x".repeat(MAX_LINE_BYTES));
        assert!(parse_log(&padded).is_ok());
        assert!(parse_log(&format!("{padded}x\n4 (-22 dBm)")).is_err());
    }

    #[test]
    fn discarded_utf8_must_not_open_or_close_spurious_control_strings() {
        let mut decoder = ScanDecoder::new();
        decoder.feed_line(&format!("\x1b]{}М", "x".repeat(MAX_LINE_BYTES)));
        decoder.feed_line(HEADER);
        decoder.feed_line(TABLE_HEADER);
        assert!(decoder.feed_line("88 (-1 dBm)").is_none());
        decoder.discard_line(b"\xc2");
        decoder.discard_line(b"\x9c");
        decoder.discard_line(b"\xff\xd0");
        decoder.discard_line(b"\x9d");
        decoder.feed_line(HEADER);
        decoder.feed_line(TABLE_HEADER);
        assert_eq!(decoder.feed_line("2 (-22 dBm)").unwrap().scan_id, 1);
        decoder.discard_line(b"\xff");
        assert!(decoder.feed_line("4 (-22 dBm)").is_none());
    }
}
