use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use dangofbt_host_core::{DeviceOperation, DeviceOperationCoordinator};
use dangofbt_protocol::hid_cmd::HidCommand;
use dangofbt_protocol::hid_console::{ConsoleStatus, LOG_FLAG_BOOT_REPLAY};
use dangofbt_transport_slimenrf::{
    CommandReply, HidConsoleLogLevel, HidConsoleTransport, ReceiverControlSnapshot, TrackerEvent,
};

use super::*;

const SERIAL: &str = "rx17";
const FIRST: &str = "RSSI scan (ESB channels 2..4): samples/ch/sweep=5, sweeps=2 (total=10 samples/ch)\n\
Current channel (effective): 4\n\
Channel 3 invalid: 1/2 visits failed; excluded\n\
Recommended: channel 2 (-85 dBm)\n\
All channels sorted by RSSI (lower is better):\n\
2 (-85 dBm)\n";
const LAST: &str = "4 (-52 dBm)\n";

struct Receiver {
    serial: Arc<str>,
    disconnected: AtomicBool,
}

impl Radio for Receiver {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.snapshot(SERIAL).into_iter().collect()
    }

    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        assert_eq!(serial, SERIAL);
        (!self.disconnected.load(Ordering::Relaxed)).then(|| ReceiverControlSnapshot {
            serial: self.serial.clone(),
            protocol_version: Some(2),
            input_only: false,
            usb_ids: None,
            product: None,
            remote_forwarded: false,
            binary_cmd_supported: None,
            tracker_events_supported: false,
            paired_trackers: Vec::new(),
        })
    }

    fn send(&self, _: &str, _: HidCommand) -> Result<CommandReply, DeviceActionError> {
        panic!("console commands must not be sent over the tracking handle")
    }

    fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent> {
        panic!("RSSI scans use console output")
    }
}

struct Transport {
    input: mpsc::Receiver<[u8; 64]>,
    commands: mpsc::Sender<String>,
    ack: Option<[u8; 64]>,
    status: ConsoleStatus,
    caps: u8,
}

impl HidConsoleTransport for Transport {
    fn serial_number(&self) -> Option<&str> {
        Some(SERIAL)
    }

    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        if let Some(frame) = self
            .ack
            .take()
            .or_else(|| self.input.recv_timeout(timeout).ok())
        {
            *buf = frame;
            Ok(64)
        } else {
            Ok(0)
        }
    }

    fn write_report(&mut self, buf: &[u8; 64]) -> io::Result<usize> {
        let mut ack = [0; 64];
        match buf[0] {
            0x11 => {
                ack[..12].copy_from_slice(&[
                    0x11, buf[1], 0, 24, 0x11, buf[4], 1, 2, self.caps, 0, 127, 0,
                ]);
                ack[12..14].copy_from_slice(&15_000u16.to_le_bytes());
                ack[16] = 1;
            }
            0x12 => {
                let line = std::str::from_utf8(&buf[4..4 + usize::from(buf[3])]).unwrap();
                self.commands.send(line.into()).unwrap();
                ack[..8].copy_from_slice(&[
                    0x11,
                    buf[1],
                    self.status.into(),
                    4,
                    0x12,
                    0,
                    buf[3],
                    0,
                ]);
            }
            _ => panic!("unexpected console frame"),
        }
        self.ack = Some(ack);
        Ok(64)
    }
}

struct Fixture {
    consoles: Consoles,
    manager: Arc<HidConsoleManager>,
    commands: mpsc::Receiver<String>,
    input: mpsc::Sender<[u8; 64]>,
    seq: u8,
    receiver: Arc<Receiver>,
    coordinator: DeviceOperationCoordinator,
}

impl Fixture {
    fn new(status: ConsoleStatus, caps: u8) -> Self {
        let (input, rx) = mpsc::channel();
        let (tx, commands) = mpsc::channel();
        let mut manager = HidConsoleManager::new();
        manager
            .open_transport(
                Transport {
                    input: rx,
                    commands: tx,
                    ack: None,
                    status,
                    caps,
                },
                HidConsoleLogLevel::All,
                None,
            )
            .unwrap();
        let manager = Arc::new(manager);
        let mut consoles = Consoles::default();
        consoles.set_hid(manager.clone());
        Self {
            consoles,
            manager,
            commands,
            input,
            seq: 0,
            receiver: Arc::new(Receiver {
                serial: SERIAL.into(),
                disconnected: AtomicBool::new(false),
            }),
            coordinator: DeviceOperationCoordinator::new(),
        }
    }

    fn log(&mut self, text: &str, flags: u8) {
        for bytes in text.as_bytes().chunks(60) {
            let mut frame = [0; 64];
            frame[..4].copy_from_slice(&[0x13, self.seq, flags, bytes.len() as u8]);
            self.seq += 1;
            frame[4..4 + bytes.len()].copy_from_slice(bytes);
            self.input.send(frame).unwrap();
        }
    }

    fn scan(&self) -> Result<(), DeviceActionError> {
        self.consoles.start_scan(
            self.receiver.clone(),
            self.receiver.serial.clone(),
            self.coordinator
                .try_acquire_receiver(SERIAL, DeviceOperation::RssiScan)?,
        )
    }

    fn state(&self) -> RssiScanSnapshot {
        self.consoles.snapshot(&self.receiver.serial).1
    }

    fn pairing(&self) -> Result<DeviceLeaseGuard, DeviceActionError> {
        self.coordinator
            .try_acquire_receiver(SERIAL, DeviceOperation::Pairing)
    }
}

fn until(done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !done() {
        assert!(
            Instant::now() < deadline,
            "console worker did not publish the expected state"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn live_scan_ignores_history_and_replay_and_holds_lease_through_last_channel() {
    let mut f = Fixture::new(ConsoleStatus::Ok, 15);
    let old = format!("{FIRST}{LAST}");
    f.log(&old, 0);
    until(|| {
        f.manager
            .snapshot(SERIAL)
            .unwrap()
            .lines
            .back()
            .is_some_and(|line| line.text == LAST.trim())
    });
    f.scan().unwrap();
    assert_eq!(f.commands.try_recv().unwrap(), "rssi_scan");
    f.log(&old, LOG_FLAG_BOOT_REPLAY);
    f.log(FIRST, 0);
    let first = RssiChannelSample {
        channel: 2,
        peak_dbm: -85,
    };
    let partial = RssiScanSnapshot::Scanning {
        channel_range: Some((2, 4)),
        current_channel: Some(4),
        samples: vec![first],
        excluded_channels: vec![3],
    };
    until(|| f.state() == partial);
    assert_eq!(
        f.pairing().unwrap_err(),
        DeviceActionError::Busy {
            operation: DeviceOperation::RssiScan
        }
    );
    f.log(LAST, 0);
    until(|| matches!(f.state(), RssiScanSnapshot::Complete { .. }));
    assert_eq!(
        f.state(),
        RssiScanSnapshot::Complete {
            channel_range: Some((2, 4)),
            current_channel: Some(4),
            samples: vec![
                first,
                RssiChannelSample {
                    channel: 4,
                    peak_dbm: -52
                }
            ],
            excluded_channels: vec![3],
            recommended_channel: Some(2)
        }
    );
    drop(f.pairing().unwrap());
    assert_eq!(
        f.consoles.snapshot(&Arc::from(SERIAL)).1,
        RssiScanSnapshot::Idle
    );
}

#[test]
fn preferred_channels_finish_without_a_footer() {
    let mut f = Fixture::new(ConsoleStatus::Ok, 15);
    f.scan().unwrap();
    let started = Instant::now();
    f.log(
        "RSSI scan (ESB channels 0..88): samples/ch/sweep=5, sweeps=2 (total=10 samples/ch)\n\
Current channel (effective): 84\n\
Recommended: channel 86 (-95 dBm)\n\n\
All channels sorted by RSSI (lower is better):\n",
        0,
    );
    let channels = [
        86, 2, 52, 72, 74, 76, 78, 82, 84, 0, 88, 50, 24, 48, 70, 68, 46, 44, 20, 54, 56, 28, 30,
        6, 8, 10, 12, 14, 16, 18, 32, 34, 36, 38, 40, 42, 58, 60, 62, 64, 66,
    ];
    for (i, row) in channels.chunks(8).enumerate() {
        let cells = row
            .iter()
            .map(|ch| format!("{ch:3} (-{} dBm)", 95 - i))
            .collect::<Vec<_>>();
        f.log(&format!("{}\n\n", cells.join("  ")), 0);
        thread::sleep(Duration::from_millis(20));
    }
    until(|| matches!(f.state(), RssiScanSnapshot::Complete { .. }));
    assert!(started.elapsed() < Duration::from_secs(1));
    let RssiScanSnapshot::Complete {
        samples,
        recommended_channel,
        ..
    } = f.state()
    else {
        unreachable!()
    };
    assert_eq!(recommended_channel, Some(86));
    assert_eq!(samples.len(), 41);
    assert!(samples.iter().any(|s| s.channel == 66 && s.peak_dbm == -90));
    drop(f.pairing().unwrap());
}

#[test]
fn unrelated_log_finishes_partial_table_before_idle_timeout() {
    let mut f = Fixture::new(ConsoleStatus::Ok, 15);
    f.scan().unwrap();
    f.log(FIRST, 0);
    f.log("\n[00:00:19.017,578] <inf> esb_event: Total TPS: 0\n", 0);
    f.log(LAST, 0);
    until(|| matches!(f.state(), RssiScanSnapshot::Complete { .. }));
    assert!(matches!(
        f.state(),
        RssiScanSnapshot::Complete {
            samples,
            recommended_channel: Some(2),
            ..
        } if samples.len() == 1 && samples[0].channel == 2
    ));
}

#[test]
fn radio_disconnect_and_rejected_commands_release_scan_lease() {
    let f = Fixture::new(ConsoleStatus::Ok, 15);
    f.scan().unwrap();
    f.receiver.disconnected.store(true, Ordering::Relaxed);
    until(|| matches!(f.state(), RssiScanSnapshot::Failed { .. }));
    drop(f.pairing().unwrap());

    let busy = Fixture::new(ConsoleStatus::Busy, 15);
    assert!(matches!(
        busy.scan(),
        Err(DeviceActionError::Rejected { .. })
    ));
    assert!(matches!(busy.state(), RssiScanSnapshot::Failed { .. }));
    drop(busy.pairing().unwrap());
    assert!(matches!(
        busy.consoles.set_auto(&busy.receiver.serial, true),
        Err(DeviceActionError::Rejected { .. })
    ));
    assert_eq!(busy.consoles.snapshot(&busy.receiver.serial).0, None);
}

#[test]
fn firmware_failure_releases_radio_and_next_scan_can_exclude_every_channel() {
    let mut f = Fixture::new(ConsoleStatus::Ok, 15);
    f.scan().unwrap();
    f.log("RSSI scan busy: radio in use\n", 0);
    until(|| matches!(f.state(), RssiScanSnapshot::Failed { .. }));
    f.scan().unwrap();
    f.log(
        "RSSI scan (ESB channels 8..8): samples/ch/sweep=1, sweeps=1 (total=1 samples/ch)\n\
Channel 8 invalid: 1/1 visits failed; excluded\n\
Recommended: none (no valid complete channel measurements)\n\
All channels sorted by RSSI (lower is better):\n",
        0,
    );
    until(|| matches!(f.state(), RssiScanSnapshot::Complete { .. }));
    assert_eq!(
        f.state(),
        RssiScanSnapshot::Complete {
            channel_range: Some((8, 8)),
            current_channel: None,
            samples: vec![],
            excluded_channels: vec![8],
            recommended_channel: None
        }
    );
}

#[test]
fn auto_channel_is_scoped_to_a_receiver_connection() {
    let f = Fixture::new(ConsoleStatus::Ok, 15);
    let serial = &f.receiver.serial;
    f.consoles.set_auto(serial, true).unwrap();
    assert_eq!(f.commands.try_recv().unwrap(), "channelauto on");
    assert_eq!(f.consoles.snapshot(serial).0, Some(true));
    let next = Arc::from(SERIAL);
    assert_eq!(f.consoles.snapshot(&next).0, None);
    f.consoles.set_auto(&next, false).unwrap();
    assert_eq!(f.commands.try_recv().unwrap(), "channelauto off");
    assert_eq!(f.consoles.snapshot(&next).0, Some(false));
}

#[cfg(feature = "serial")]
#[test]
fn cdc_only_receives_commands_if_hid_cannot_write() {
    struct Cdc(mpsc::Sender<String>);
    impl ReceiverConsole for Cdc {
        fn available(&self, serial: &str) -> bool {
            serial == SERIAL
        }
        fn send_line(&self, serial: &str, line: &str) -> Result<SerialLines, DeviceActionError> {
            assert_eq!(serial, SERIAL);
            self.0.send(line.into()).unwrap();
            Ok(Box::new(response_lines(io::Cursor::new(format!(
                "{FIRST}{LAST}"
            )))))
        }
    }
    let (tx, sent) = mpsc::channel();
    let cdc = Arc::new(Cdc(tx));
    let mut f = Fixture::new(ConsoleStatus::Ok, 15);
    f.consoles.set_serial(cdc.clone());
    assert_eq!(f.consoles.channels(SERIAL), (true, true));
    f.consoles.send(SERIAL, "info").unwrap();
    assert_eq!(f.commands.try_recv().unwrap(), "info");
    let mut busy = Fixture::new(ConsoleStatus::Busy, 15);
    busy.consoles.set_serial(cdc.clone());
    assert!(matches!(
        busy.consoles.send(SERIAL, "info"),
        Err(DeviceActionError::Rejected { .. })
    ));
    assert!(sent.try_recv().is_err());
    let mut read_only = Fixture::new(ConsoleStatus::Ok, 1);
    read_only.consoles.set_serial(cdc);
    assert_eq!(read_only.consoles.channels(SERIAL), (false, true));
    read_only.consoles.send(SERIAL, "info").unwrap();
    assert_eq!(sent.try_recv().unwrap(), "info");
    read_only.scan().unwrap();
    assert_eq!(sent.try_recv().unwrap(), "rssi_scan");
    until(|| {
        matches!(
            read_only.state(),
            RssiScanSnapshot::Complete {
                recommended_channel: Some(2),
                ..
            }
        )
    });
    drop(read_only.pairing().unwrap());
}

#[cfg(feature = "serial")]
#[test]
fn cdc_requires_one_callout_port_for_a_live_local_receiver() {
    let mut route = Receiver {
        serial: SERIAL.into(),
        disconnected: AtomicBool::new(false),
    }
    .snapshot(SERIAL)
    .unwrap();
    let port = |id: &str, serial: &str, pid| SerialPortInfo {
        id: id.into(),
        label: id.into(),
        vid: Some(0x1209),
        pid: Some(pid),
        serial_number: Some(serial.into()),
        product: None,
        kind: SerialDeviceKind::Other,
        commands: vec![],
    };
    let ports = || {
        vec![
            port("/dev/tty.usbmodem1", SERIAL, 0x7691),
            port("/dev/cu.usbmodem1", "RX17", 0x7691),
            port("/dev/cu.usbmodem2", "rx18", 0x7693),
        ]
    };
    let selected = receiver_port(Some(route.clone()), ports).unwrap();
    assert_eq!(selected.id, "/dev/cu.usbmodem1");
    assert_eq!(selected.kind, SerialDeviceKind::SlimeNrfReceiver);
    assert!(
        receiver_port(Some(route.clone()), || {
            let mut duplicate = ports();
            duplicate.push(port("/dev/cu.usbmodem3", SERIAL, 0x7693));
            duplicate
        })
        .is_none()
    );
    assert!(receiver_port(None, ports).is_none());
    route.remote_forwarded = true;
    assert!(receiver_port(Some(route.clone()), ports).is_none());
    route.remote_forwarded = false;
    route.usb_ids = Some((0x1209, 0x7692));
    assert!(receiver_port(Some(route), ports).is_none());
}

#[cfg(feature = "serial")]
#[test]
fn cdc_writes_one_command_and_never_replays_a_failed_flush() {
    #[derive(Default)]
    struct Writer(Vec<u8>);
    impl io::Write for Writer {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.extend_from_slice(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    let mut port = Writer::default();
    assert_eq!(
        write_command(&mut port, "rssi_scan"),
        Err(DeviceActionError::NotConnected)
    );
    assert!(matches!(
        write_command(&mut port, "info\nreboot"),
        Err(DeviceActionError::InvalidArgument { .. })
    ));
    assert_eq!(port.0, b"rssi_scan\r\n");
}

#[cfg(feature = "serial")]
#[test]
fn cdc_keeps_fragments_across_timeouts_and_discards_an_incomplete_tail() {
    struct Input(u8);
    impl io::Read for Input {
        fn read(&mut self, mut buf: &mut [u8]) -> io::Result<usize> {
            use io::Write;
            self.0 += 1;
            match self.0 {
                1 => buf.write(b"\x1b[32mRSSI sc"),
                2 => Err(io::ErrorKind::TimedOut.into()),
                3 => buf.write(b"an\x1b[0m\r\n2 (-85 dBm)\npartial"),
                _ => Ok(0),
            }
        }
    }
    let mut lines = response_lines(Input(0));
    assert_eq!(
        lines.next().unwrap().unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    assert_eq!(lines.next().unwrap().unwrap(), "RSSI scan");
    assert_eq!(lines.next().unwrap().unwrap(), "2 (-85 dBm)");
    assert!(lines.next().is_none());
}

#[test]
fn channel_mutation_clears_completed_scan_current_channel_but_keeps_samples() {
    let consoles = Consoles::default();
    let serial: Arc<str> = Arc::from(SERIAL);
    consoles.update(&serial, |session| {
        *session.scan.lock().unwrap() = RssiScanSnapshot::Complete {
            channel_range: Some((2, 80)),
            current_channel: Some(35),
            samples: vec![dangofbt_host_core::RssiChannelSample {
                channel: 12,
                peak_dbm: -88,
            }],
            excluded_channels: vec![7],
            recommended_channel: Some(12),
        };
    });

    let reconnected: Arc<str> = Arc::from(SERIAL);
    consoles.invalidate_scan_channel(&reconnected);
    assert!(matches!(
        consoles.snapshot(&serial).1,
        RssiScanSnapshot::Complete {
            current_channel: Some(35),
            ..
        }
    ));

    consoles.invalidate_scan_channel(&serial);
    assert_eq!(
        consoles.snapshot(&serial).1,
        RssiScanSnapshot::Complete {
            channel_range: Some((2, 80)),
            current_channel: None,
            samples: vec![dangofbt_host_core::RssiChannelSample {
                channel: 12,
                peak_dbm: -88,
            }],
            excluded_channels: vec![7],
            recommended_channel: Some(12),
        }
    );
}
