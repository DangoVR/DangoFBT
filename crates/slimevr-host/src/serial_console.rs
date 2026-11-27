//! USB console discovery, line streaming, and device-specific provisioning commands.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serialport::{SerialPort, SerialPortType};
use slimevr_protocol::serial_ota::{SerialCommand, SerialDeviceKind};

const IO_TIMEOUT: Duration = Duration::from_millis(100);
const MAX_LINES: usize = 500;
// A device that emits binary data or never terminates a line must not grow the reader buffer.
const MAX_LINE_BYTES: usize = 4096;

/// A system port and the console actions supported by its USB identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialPortInfo {
    pub id: String,
    pub label: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub kind: SerialDeviceKind,
    pub commands: Vec<&'static str>,
}

impl SerialPortInfo {
    fn same_device(&self, other: &Self) -> bool {
        self.id == other.id && self.vid == other.vid && self.pid == other.pid
    }
}

/// Current device list, requested and actual port, and the entire retained console tail.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SerialConsoleSnapshot {
    pub ports: Vec<SerialPortInfo>,
    /// `None` means automatic selection, even when a device is open.
    pub selection: Option<String>,
    pub opened_port: Option<SerialPortInfo>,
    pub lines: Vec<(u64, String)>,
}

fn commands(kind: SerialDeviceKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        SerialDeviceKind::EspBridge => &[
            ("get-info", "GET INFO\n"),
            ("reboot", "REBOOT\n"),
            ("wifi-scan", "GET WIFISCAN\n"),
            ("factory-reset", "FRST\n"),
        ],
        SerialDeviceKind::NativeUsbNrf => &[
            ("get-info", "info\n"),
            ("reboot", "reboot\n"),
            ("calibrate", "calibrate\n"),
            ("6-side", "6-side\n"),
            ("pair", "pair\n"),
            ("exit", "exit\n"),
            ("dfu", "dfu\n"),
            ("factory-reset", "clear\n"),
        ],
        SerialDeviceKind::Other => &[("get-info", "info\n"), ("reboot", "reboot\n")],
    }
}

fn encode_command(kind: SerialDeviceKind, command: &str) -> Result<&'static str, String> {
    commands(kind)
        .iter()
        .find_map(|&(name, wire)| (name == command).then_some(wire))
        .ok_or_else(|| format!("unsupported serial command: {command}"))
}

fn describe_port(id: String, usb: Option<(u16, u16, Option<&str>)>) -> SerialPortInfo {
    let (vid, pid, kind, label) = if let Some((vid, pid, product)) = usb {
        let kind = SerialDeviceKind::from_usb_ids(vid, pid);
        let name = product
            .filter(|value| !value.is_empty())
            .unwrap_or(match kind {
                SerialDeviceKind::NativeUsbNrf => "Native nRF USB",
                SerialDeviceKind::EspBridge => "ESP serial bridge",
                SerialDeviceKind::Other => "USB serial port",
            });
        (
            Some(vid),
            Some(pid),
            kind,
            format!("{id} — {name} (VID:{vid:04X} PID:{pid:04X})"),
        )
    } else {
        (None, None, SerialDeviceKind::Other, id.clone())
    };
    SerialPortInfo {
        id,
        label,
        vid,
        pid,
        kind,
        commands: commands(kind).iter().map(|&(name, _)| name).collect(),
    }
}

fn scan_ports() -> serialport::Result<Vec<SerialPortInfo>> {
    let mut ports: Vec<_> = serialport::available_ports()?
        .into_iter()
        .map(|port| match port.port_type {
            SerialPortType::UsbPort(usb) => describe_port(
                port.port_name,
                Some((usb.vid, usb.pid, usb.product.as_deref())),
            ),
            _ => describe_port(port.port_name, None),
        })
        .collect();
    ports.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    Ok(ports)
}

/// Lists serial ports without opening them. Returns an empty list if discovery is unavailable.
pub fn enumerate_serial_ports() -> Vec<SerialPortInfo> {
    scan_ports().unwrap_or_default()
}

#[derive(Debug, PartialEq, Eq)]
enum OpenLines {
    ClearDtrRts,
    AssertDtr,
    Preserve,
}

fn open_lines(kind: SerialDeviceKind, baud: u32) -> Result<OpenLines, &'static str> {
    if baud == 0 {
        return Err("serial baud rate must be nonzero");
    }
    if kind.should_clear_dtr_rts_on_open() {
        Ok(OpenLines::ClearDtrRts)
    } else if baud == 1200 {
        Err("refusing 1200-baud DFU touch on a native or unidentified serial port")
    } else if kind == SerialDeviceKind::NativeUsbNrf {
        Ok(OpenLines::AssertDtr)
    } else {
        Ok(OpenLines::Preserve)
    }
}

fn open_port(info: &SerialPortInfo, baud: u32) -> serialport::Result<Box<dyn SerialPort>> {
    let lines = open_lines(info.kind, baud)
        .map_err(|err| serialport::Error::new(serialport::ErrorKind::InvalidInput, err))?;
    let open_with_builder = || {
        serialport::new(info.id.as_str(), baud)
            .timeout(IO_TIMEOUT)
            .preserve_dtr_on_open()
            .open()
    };
    #[cfg(not(windows))]
    let mut port = open_with_builder()?;
    #[cfg(windows)]
    let mut port = if lines == OpenLines::ClearDtrRts {
        open_with_builder()?
    } else {
        crate::windows_serial::open_preserving_lines(&info.id, baud, IO_TIMEOUT)?
    };
    match lines {
        OpenLines::ClearDtrRts => {
            port.write_data_terminal_ready(false)?;
            port.write_request_to_send(false)?;
        }
        OpenLines::AssertDtr => port.write_data_terminal_ready(true)?,
        OpenLines::Preserve => (),
    }
    Ok(port)
}

#[derive(Debug, Default)]
struct LineRing {
    next_id: u64,
    entries: VecDeque<(u64, String)>,
}

impl LineRing {
    fn push(&mut self, text: String) {
        if self.entries.len() == MAX_LINES {
            self.entries.pop_front();
        }
        self.entries.push_back((self.next_id, text));
        self.next_id += 1;
    }
}

#[derive(Default)]
struct LineDecoder {
    bytes: Vec<u8>,
    truncated: bool,
    after_cr: bool,
}

impl LineDecoder {
    fn feed(&mut self, bytes: &[u8], ring: &mut LineRing) {
        for &byte in bytes {
            match byte {
                b'\n' if self.after_cr => (),
                b'\r' | b'\n' => self.emit(ring),
                _ if self.bytes.len() < MAX_LINE_BYTES => self.bytes.push(byte),
                _ => self.truncated = true,
            }
            self.after_cr = byte == b'\r';
        }
    }

    fn emit(&mut self, ring: &mut LineRing) {
        let mut text = String::from_utf8_lossy(&self.bytes).into_owned();
        if self.truncated {
            text.push('…');
        }
        ring.push(text);
        self.bytes.clear();
        self.truncated = false;
    }
}

fn read_lines(mut port: impl Read, stop: &AtomicBool, lines: &Mutex<LineRing>) -> io::Result<()> {
    let mut decoder = LineDecoder::default();
    let mut buf = [0; 1024];
    let result = loop {
        if stop.load(Ordering::Relaxed) {
            break Ok(());
        }
        match port.read(&mut buf) {
            Ok(0) => break Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
            Ok(n) => decoder.feed(
                &buf[..n],
                &mut lines.lock().expect("serial line ring poisoned"),
            ),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                        | io::ErrorKind::WouldBlock
                ) =>
            {}
            Err(e) => break Err(e),
        }
    };
    if !decoder.bytes.is_empty() {
        decoder.emit(&mut lines.lock().expect("serial line ring poisoned"));
    }
    result
}

fn spawn_reader(
    input: impl Read + Send + 'static,
    stop: Arc<AtomicBool>,
    lines: Arc<Mutex<LineRing>>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    // A handshake belongs to one device. Retire its predecessor's tail before the
    // new reader or the first snapshot can see it; next_id spans sessions.
    lines
        .lock()
        .expect("serial line ring poisoned")
        .entries
        .clear();
    thread::Builder::new()
        .name("serial-console".into())
        .spawn(move || read_lines(input, &stop, &lines))
}

#[derive(Debug)]
struct OpenPort {
    info: SerialPortInfo,
    writer: Box<dyn SerialPort>,
    stop: Arc<AtomicBool>,
    reader: JoinHandle<io::Result<()>>,
}

impl OpenPort {
    fn open(
        info: &SerialPortInfo,
        baud: u32,
        lines: &Arc<Mutex<LineRing>>,
    ) -> serialport::Result<Self> {
        let writer = open_port(info, baud)?;
        let input = writer.try_clone()?;
        let stop = Arc::new(AtomicBool::new(false));
        let reader = spawn_reader(input, Arc::clone(&stop), Arc::clone(lines))?;
        Ok(Self {
            info: info.clone(),
            writer,
            stop,
            reader,
        })
    }

    fn close(self) -> io::Result<()> {
        self.stop.store(true, Ordering::Relaxed);
        drop(self.writer);
        self.reader
            .join()
            .map_err(|_| io::Error::other("serial reader panicked"))?
    }
}

/// Discovers system ports passively and owns at most one explicitly started console session.
#[derive(Debug, Default)]
pub struct SerialConsoleManager {
    baud: Option<u32>,
    selection: Option<String>,
    opened: Option<OpenPort>,
    // A manual start or disappearance from enumeration makes a failed port eligible again.
    failed: Vec<SerialPortInfo>,
    scan_error: Option<String>,
    lines: Arc<Mutex<LineRing>>,
}

impl SerialConsoleManager {
    /// Starts observing a specific system port, or the first recognized device in Auto.
    /// Auto remains usable when no device opens; an opening error appears in the console.
    pub fn start(
        &mut self,
        selection: Option<&str>,
        baud: u32,
    ) -> Result<SerialConsoleSnapshot, String> {
        let ports = self.discover();
        let initial = ports.as_ref().ok().and_then(|ports| {
            ports.iter().find(|port| match selection {
                Some(id) => port.id == id,
                None => port.kind != SerialDeviceKind::Other,
            })
        });
        // Reject unsafe settings before disturbing a running session, including idle Auto.
        open_lines(
            initial.map_or(SerialDeviceKind::Other, |port| port.kind),
            baud,
        )?;
        if self.baud != Some(baud) {
            self.close_port();
        }
        self.baud = Some(baud);
        self.selection = selection.map(str::to_owned);
        self.reap();
        self.failed.clear();
        match ports {
            Ok(ports) => {
                let result = self.reconcile(&ports, baud);
                if let Some(id) = selection {
                    result?;
                    if self.opened.is_none() {
                        return Err(format!("serial port {id} is not available"));
                    }
                }
                Ok(self.snapshot(ports))
            }
            Err(err) if selection.is_some() => {
                self.close_port();
                Err(err)
            }
            Err(_) => Ok(self.snapshot(Vec::new())),
        }
    }

    /// Lists ports without opening any until started, then also reconciles hotplug and reader exit.
    pub fn poll(&mut self) -> SerialConsoleSnapshot {
        self.reap();
        match self.discover() {
            Ok(ports) => self.poll_ports(ports),
            Err(_) => self.snapshot(Vec::new()),
        }
    }

    fn poll_ports(&mut self, ports: Vec<SerialPortInfo>) -> SerialConsoleSnapshot {
        if let Some(baud) = self.baud {
            let _ = self.reconcile(&ports, baud);
        }
        self.snapshot(ports)
    }

    fn discover(&mut self) -> Result<Vec<SerialPortInfo>, String> {
        match scan_ports() {
            Ok(ports) => {
                self.scan_error = None;
                Ok(ports)
            }
            Err(err) => {
                let err = format!("cannot enumerate serial ports: {err}");
                if self.scan_error.as_ref() != Some(&err) {
                    self.record(err.clone());
                    self.scan_error = Some(err.clone());
                }
                Err(err)
            }
        }
    }

    fn reconcile(&mut self, ports: &[SerialPortInfo], baud: u32) -> Result<(), String> {
        self.failed
            .retain(|failed| ports.iter().any(|p| p.same_device(failed)));
        let eligible = |port: &SerialPortInfo| match self.selection.as_deref() {
            Some(id) => id == port.id,
            None => port.kind != SerialDeviceKind::Other,
        };
        if let Some(current) = &self.opened
            && eligible(&current.info)
            && ports.iter().any(|p| p.same_device(&current.info))
        {
            return Ok(());
        }
        let next = ports
            .iter()
            .find(|p| eligible(p) && !self.failed.iter().any(|f| p.same_device(f)));
        self.close_port();
        if let Some(next) = next {
            match OpenPort::open(next, baud, &self.lines) {
                Ok(open) => self.opened = Some(open),
                Err(err) => {
                    self.failed.push(next.clone());
                    let message = format!("cannot open {}: {err}", next.id);
                    self.record(message.clone());
                    return Err(message);
                }
            }
        }
        Ok(())
    }

    fn reap(&mut self) {
        if let Some(open) = &self.opened
            && open.reader.is_finished()
        {
            self.failed.push(open.info.clone());
            self.close_port();
        }
    }

    fn close_port(&mut self) {
        if let Some(open) = self.opened.take()
            && let Err(err) = open.close()
        {
            self.record(format!("serial reader stopped: {err}"));
        }
    }

    fn record(&self, message: String) {
        self.lines
            .lock()
            .expect("serial line ring poisoned")
            .push(message);
    }

    fn snapshot(&self, ports: Vec<SerialPortInfo>) -> SerialConsoleSnapshot {
        SerialConsoleSnapshot {
            ports,
            selection: self.selection.clone(),
            opened_port: self.opened.as_ref().map(|open| open.info.clone()),
            lines: self
                .lines
                .lock()
                .expect("serial line ring poisoned")
                .entries
                .iter()
                .cloned()
                .collect(),
        }
    }

    fn opened(&mut self, id: &str) -> Result<&mut OpenPort, String> {
        self.reap();
        self.opened
            .as_mut()
            .filter(|open| open.info.id == id)
            .ok_or_else(|| format!("serial port {id} is not open"))
    }

    /// Sends an advertised command only to the specified currently open port.
    pub fn send_command(&mut self, port_id: &str, command: &str) -> Result<(), String> {
        let open = self.opened(port_id)?;
        let wire = encode_command(open.info.kind, command)?;
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))
    }

    /// Sends escaped credentials to an ESP provisioning console without echoing the command.
    pub fn set_wifi(&mut self, port_id: &str, ssid: &str, password: &str) -> Result<(), String> {
        let open = self.opened(port_id)?;
        if open.info.kind != SerialDeviceKind::EspBridge {
            return Err("Wi-Fi provisioning requires an ESP serial bridge".into());
        }
        let wire = SerialCommand::SetWifi { ssid, password }
            .encode()
            .map_err(|e| e.to_string())?;
        open.writer
            .write_all(wire.as_bytes())
            .map_err(|e| format!("writing to {port_id}: {e}"))
    }

    /// Returns to passive discovery, joins the timed reader, and releases both serial handles.
    pub fn stop(&mut self) {
        self.baud = None;
        self.selection = None;
        self.close_port();
        self.failed.clear();
        self.scan_error = None;
        self.lines
            .lock()
            .expect("serial line ring poisoned")
            .entries
            .clear();
    }
}

impl Drop for SerialConsoleManager {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SerialDeviceKind::{EspBridge, NativeUsbNrf, Other};

    #[test]
    fn usb_identity_controls_advertised_commands_and_labels() {
        let nrf = describe_port("COM5".into(), Some((0x1209, 0x7690, Some("Receiver"))));
        assert_eq!(nrf.kind, NativeUsbNrf);
        assert_eq!(nrf.label, "COM5 — Receiver (VID:1209 PID:7690)");
        assert_eq!((nrf.vid, nrf.pid), (Some(0x1209), Some(0x7690)));
        assert!(nrf.commands.contains(&"dfu"));
        let esp = describe_port("COM6".into(), Some((0x10c4, 0xea60, None)));
        assert_eq!(esp.kind, EspBridge);
        assert!(esp.commands.contains(&"wifi-scan"));
        for unknown in [None, Some((0x1209, 0x7691, None))] {
            let port = describe_port("COM1".into(), unknown);
            assert_eq!(port.kind, Other);
            assert_eq!(port.commands, ["get-info", "reboot"]);
        }
    }

    #[test]
    fn firmware_actions_are_device_specific() {
        for (kind, command, expected) in [
            (EspBridge, "get-info", "GET INFO\n"),
            (EspBridge, "reboot", "REBOOT\n"),
            (EspBridge, "factory-reset", "FRST\n"),
            (EspBridge, "wifi-scan", "GET WIFISCAN\n"),
            (NativeUsbNrf, "get-info", "info\n"),
            (NativeUsbNrf, "reboot", "reboot\n"),
            (NativeUsbNrf, "factory-reset", "clear\n"),
            (NativeUsbNrf, "calibrate", "calibrate\n"),
            (NativeUsbNrf, "6-side", "6-side\n"),
            (NativeUsbNrf, "pair", "pair\n"),
            (NativeUsbNrf, "exit", "exit\n"),
            (NativeUsbNrf, "dfu", "dfu\n"),
        ] {
            assert_eq!(encode_command(kind, command).unwrap(), expected);
        }
        for (kind, command) in [
            (Other, "factory-reset"),
            (EspBridge, "dfu"),
            (NativeUsbNrf, "wifi-scan"),
        ] {
            assert!(encode_command(kind, command).is_err());
        }
    }

    #[test]
    fn only_esp_clears_lines_or_allows_1200_baud() {
        assert_eq!(open_lines(EspBridge, 1200), Ok(OpenLines::ClearDtrRts));
        assert_eq!(open_lines(NativeUsbNrf, 115200), Ok(OpenLines::AssertDtr));
        assert_eq!(open_lines(Other, 115200), Ok(OpenLines::Preserve));
        for kind in [Other, NativeUsbNrf] {
            assert!(open_lines(kind, 1200).is_err());
        }
        assert!(open_lines(EspBridge, 0).is_err());
    }

    #[test]
    fn line_decoder_handles_chunk_boundaries_and_bounded_partial_lines() {
        let mut decoder = LineDecoder::default();
        let mut ring = LineRing::default();
        decoder.feed(b"one\r", &mut ring);
        decoder.feed(b"\ntw", &mut ring);
        decoder.feed(b"o\n\n", &mut ring);
        assert_eq!(
            ring.entries
                .iter()
                .map(|(_, s)| s.as_str())
                .collect::<Vec<_>>(),
            ["one", "two", ""]
        );
        decoder.feed(&[b'x'; MAX_LINE_BYTES + 17], &mut ring);
        assert_eq!(decoder.bytes.len(), MAX_LINE_BYTES);
        decoder.feed(b"\rnext\r", &mut ring);
        assert!(ring.entries[3].1.ends_with('…'));
        assert_eq!(ring.entries[4].1, "next");
    }

    #[test]
    fn polling_snapshots_retains_the_last_500_lines_and_their_ids() {
        let manager = SerialConsoleManager::default();
        for i in 0..MAX_LINES + 7 {
            manager.record(i.to_string());
        }
        let snapshot = manager.snapshot(Vec::new());
        assert_eq!(snapshot.lines.len(), MAX_LINES);
        assert_eq!(snapshot.lines[0], (7, "7".into()));
        assert_eq!(snapshot.lines.last().unwrap(), &(506, "506".into()));
        assert_eq!(manager.snapshot(Vec::new()), snapshot);
    }

    #[test]
    fn stopped_poll_lists_provisioning_choices_without_attempting_to_open_them() {
        let mut manager = SerialConsoleManager::default();
        let ports = vec![
            describe_port("A".into(), Some((0x1209, 0x7690, None))),
            describe_port("B".into(), Some((0x10c4, 0xea60, None))),
        ];
        let snapshot = manager.poll_ports(ports);
        assert_eq!(snapshot.ports[0].kind, NativeUsbNrf);
        assert_eq!(snapshot.ports[1].kind, EspBridge);
        assert!(snapshot.selection.is_none() && snapshot.opened_port.is_none());
        assert!(snapshot.lines.is_empty() && manager.failed.is_empty());
    }

    #[test]
    fn new_reader_replaces_previous_device_tail_without_reusing_ids() {
        let lines = Arc::new(Mutex::new(LineRing::default()));
        lines
            .lock()
            .unwrap()
            .push("previous device acknowledged Wi-Fi".into());
        let reader = spawn_reader(
            &b"new device ready\n"[..],
            Arc::new(AtomicBool::new(false)),
            Arc::clone(&lines),
        )
        .unwrap();
        assert_eq!(
            reader.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        let ring = lines.lock().unwrap();
        assert_eq!(ring.entries.len(), 1);
        assert_eq!(ring.entries[0], (1, "new device ready".into()));
    }

    #[test]
    fn auto_skips_unidentified_ports_and_suppresses_failures_until_unplug() {
        let mut manager = SerialConsoleManager::default();
        let ports = [
            describe_port("A".into(), None),
            describe_port("B".into(), Some((0x1209, 0x7690, None))),
        ];
        manager.reconcile(&ports[..1], 115200).unwrap();
        assert!(manager.opened.is_none());
        // The forbidden baud fails before system I/O. It also exercises the open-error lifecycle.
        assert!(manager.reconcile(&ports, 1200).is_err());
        manager.reconcile(&ports, 1200).unwrap();
        assert_eq!(manager.snapshot(Vec::new()).lines.len(), 1);
        manager.reconcile(&ports[..1], 1200).unwrap();
        assert!(manager.reconcile(&ports, 1200).is_err());
        manager.selection = Some("A".into());
        assert!(manager.reconcile(&ports, 1200).is_err());
        assert!(manager.send_command("B", "dfu").is_err());
        assert!(manager.set_wifi("A", "network", "password").is_err());
    }
}
