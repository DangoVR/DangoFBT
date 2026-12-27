use std::sync::mpsc::{Receiver, Sender};

use dangofbt_slimenrf_recording::capture::{format, protocol::crc8};

use super::*;

struct Control {
    serial: &'static str,
    commands: Mutex<Vec<HidCommand>>,
    reject: Option<HidCommand>,
    meta_reply: fn(u8) -> Result<HidCmdStatus, ReceiverControlError>,
    tail: Option<Sender<[u8; 64]>>,
}

impl Control {
    fn new(serial: &'static str) -> Self {
        Self {
            serial,
            commands: Mutex::default(),
            reject: None,
            meta_reply: |_| Ok(HidCmdStatus::Queued),
            tail: None,
        }
    }
}

impl RawCaptureControl for Control {
    fn paired(&self, serial: &str) -> Result<Vec<PairedSlotInfo>, ReceiverControlError> {
        assert_eq!(serial, self.serial);
        Ok(vec![
            PairedSlotInfo {
                slot: 1,
                rf_addr: [1, 2, 3, 4, 5, 0xab],
            },
            PairedSlotInfo {
                slot: 4,
                rf_addr: [2; 6],
            },
        ])
    }

    fn command(
        &self,
        serial: &str,
        command: HidCommand,
    ) -> Result<HidCmdStatus, ReceiverControlError> {
        assert_eq!(serial, self.serial);
        self.commands.lock().unwrap().push(command);
        if self.reject == Some(command) {
            return Ok(HidCmdStatus::Busy);
        }
        if let HidCommand::CollectMeta { tracker, .. } = command {
            return (self.meta_reply)(tracker.get());
        }
        if command == HidCommand::CollectStop
            && let Some(tail) = &self.tail
        {
            tail.send(sample(1, 12)).unwrap();
        }
        Ok(HidCmdStatus::Queued)
    }
}

struct Input {
    serial: String,
    reports: Receiver<[u8; 64]>,
}

impl Input {
    fn new(serial: &str) -> (Sender<[u8; 64]>, Self) {
        let (sender, reports) = mpsc::channel();
        (
            sender,
            Self {
                serial: serial.to_ascii_lowercase(),
                reports,
            },
        )
    }
}

impl RawHidTransport for Input {
    fn serial_number(&self) -> Option<&str> {
        Some(&self.serial)
    }

    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        match self.reports.recv_timeout(timeout) {
            Ok(report) => {
                *buf = report;
                Ok(64)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(0),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::other("USB disconnected")),
        }
    }
}

impl RawCdcTransport for Input {
    fn serial_number(&self) -> Option<&str> {
        Some(&self.serial)
    }

    fn read_chunk(&mut self, buf: &mut [u8], timeout: Duration) -> io::Result<usize> {
        let mut report = [0; 64];
        if self.read_report(&mut report, timeout)? == 0 {
            return Ok(0);
        }
        buf[..3].copy_from_slice(&[0xaa, 0x55, 57]);
        buf[3..60].copy_from_slice(&report[..57]);
        buf[60] = crc8(&buf[2..60]);
        Ok(61)
    }
}

fn sample(slot: u8, seq: u16) -> [u8; 64] {
    let mut report = [0; 64];
    report[..2].copy_from_slice(&[0x13, slot]);
    report[2..4].copy_from_slice(&seq.to_be_bytes());
    for (at, value) in [(4, 1_f32), (20, 3.), (24, 4.), (32, 0.25), (45, 21.5)] {
        report[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    report[44] = 1;
    report
}

fn slot(id: u8) -> TrackerSlot {
    TrackerSlot::new(id).unwrap()
}
fn meta(id: u8) -> HidCommand {
    HidCommand::CollectMeta {
        tracker: slot(id),
        mask: 0x3f,
        chunk: 255,
    }
}

fn wait_preview(session: &RawCaptureSession, count: u64) -> RawCapturePreview {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let preview = session.preview();
        if preview.sample_count >= count {
            return preview;
        }
        assert!(
            Instant::now() < deadline && preview.error.is_none(),
            "{preview:?}"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn short_hid_capture_previews_before_flush_and_imports_ordered_tail_with_context() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("short.slimecap");
    let leases = DeviceOperationCoordinator::new();
    let serial = "Usb-Single";
    let (tx, input) = Input::new(serial);
    let control = Arc::new(Control {
        tail: Some(tx.clone()),
        ..Control::new(serial)
    });
    let session = RawCaptureSession::start_hid(
        &leases,
        control.clone(),
        serial,
        RawCaptureTarget::Single(slot(1)),
        &path,
        || Ok(input),
    )
    .unwrap();
    assert!(
        leases
            .try_acquire_receiver(serial, DeviceOperation::Pairing)
            .is_err()
    );
    let mut metadata = [0; 64];
    metadata[..2].copy_from_slice(&[0x12, 1]);
    metadata[10..14].copy_from_slice(&250_f32.to_le_bytes());
    tx.send(metadata).unwrap();
    let mut calibration = [0; 64];
    calibration[..3].copy_from_slice(&[0x14, 1, 3]);
    calibration[3..7].copy_from_slice(&0.5_f32.to_le_bytes());
    tx.send(calibration).unwrap();
    calibration[3..7].copy_from_slice(&1_f32.to_le_bytes());
    tx.send(calibration).unwrap();
    tx.send(sample(4, 0)).unwrap();
    for seq in [11, 10, 11] {
        tx.send(sample(1, seq)).unwrap();
    }
    let preview = wait_preview(&session, 3);
    let point = preview.tracks[0].points.back().unwrap();
    assert_eq!(point.raw_accel_mag_g, Some(5.));
    assert_eq!(point.mag_gauss, Some([0.25, 0., 0.]));
    assert_eq!(point.temp_c, Some(21.5));
    assert_eq!(serde_json::to_value(point).unwrap()["rawAccelMagG"], 5.);
    let summary = session.stop().unwrap();
    assert_eq!((summary.sample_count, summary.track_count), (3, 1));
    assert_eq!(summary.path, path);
    assert!(
        leases
            .try_acquire_receiver(serial, DeviceOperation::Pairing)
            .is_ok()
    );
    assert_eq!(
        *control.commands.lock().unwrap(),
        [
            HidCommand::CollectStart(slot(1)),
            meta(1),
            HidCommand::CollectStop
        ]
    );
    let recording = format::load(&path, &AtomicBool::new(false)).unwrap();
    assert_eq!(summary.warnings.len(), 2);
    assert_eq!(recording.warnings, summary.warnings);
    let track = &recording.tracks[0];
    assert_eq!(track.identity.receiver, serial);
    assert_eq!(track.identity.rf_address.as_deref(), Some("0102030405AB"));
    assert_eq!(track.calibration.gyro_bias_dps, Some([0.5, 0., 0.]));
    assert_eq!(track.metadata.raw_tx_hz, Some(250.));
    assert_eq!(
        track.samples.iter().map(|s| s.sequence).collect::<Vec<_>>(),
        [10, 11, 12]
    );
}

#[test]
fn preview_bounds_history_and_never_invents_stale_or_nonfinite_acceleration() {
    let mut track = RawTrackPreview {
        slot: 1,
        rf_address: String::new(),
        sample_count: 0,
        points: VecDeque::new(),
    };
    for n in 0..10_000 {
        track.observe(Sample::default(), f64::from(n) / 1000.);
    }
    assert_eq!(track.points.len(), PREVIEW_POINTS);
    assert!(track.points.front().unwrap().t_sec >= 2.);
    assert_eq!(track.points.back().unwrap().t_sec, 9.999);
    for (fresh, vector) in [(false, [1.; 3]), (true, [f32::NAN; 3])] {
        track.observe(
            Sample {
                acceleration_fresh: fresh,
                acceleration_g: vector,
                ..Sample::default()
            },
            10.,
        );
        assert_eq!(track.points.back().unwrap().raw_accel_mag_g, None);
    }
}

#[test]
fn cdc_batch_drop_stops_once_and_keeps_equal_sequences_on_different_tracks() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("batch.slimecap");
    let serial = "CDC-1";
    let (tx, input) = Input::new(serial);
    let control = Arc::new(Control::new(serial));
    let session = RawCaptureSession::start_cdc(
        &DeviceOperationCoordinator::new(),
        control.clone(),
        serial,
        RawCaptureTarget::AllPaired { rate_hz: 100 },
        &path,
        || Ok(input),
    )
    .unwrap();
    tx.send(sample(4, 3)).unwrap();
    tx.send(sample(1, 3)).unwrap();
    let preview = wait_preview(&session, 2);
    assert!(preview.tracks.iter().all(|track| track.sample_count == 1));
    drop(session);
    assert_eq!(
        *control.commands.lock().unwrap(),
        [
            HidCommand::CollectBatchStart { rate_hz: 100 },
            meta(1),
            meta(4),
            HidCommand::CollectBatchStop
        ]
    );
    let recording = format::load(&path, &AtomicBool::new(false)).unwrap();
    assert!(recording.warnings.is_empty());
    assert_eq!(recording.tracks.len(), 2);
    for track in recording.tracks {
        assert_eq!(track.samples[0].sequence, 3);
    }
}

#[test]
fn batch_warns_for_offline_slot_and_records_the_next_tracker() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("mixed.slimecap");
    let serial = "Usb-mixed";
    let (tx, input) = Input::new(serial);
    let control = Arc::new(Control {
        meta_reply: |slot| {
            Ok(if slot == 1 {
                HidCmdStatus::NotFound
            } else {
                HidCmdStatus::Queued
            })
        },
        ..Control::new(serial)
    });
    let session = RawCaptureSession::start_hid(
        &DeviceOperationCoordinator::new(),
        control.clone(),
        serial,
        RawCaptureTarget::AllPaired { rate_hz: 100 },
        &path,
        || Ok(input),
    )
    .unwrap();
    tx.send(sample(4, 17)).unwrap();
    let preview = wait_preview(&session, 1);
    assert_eq!(preview.warnings.len(), 1);
    assert!(preview.warnings[0].contains("slot 1"));
    assert!(preview.warnings[0].contains("offline"));
    let summary = session.stop().unwrap();
    assert_eq!(summary.warnings, preview.warnings);
    assert_eq!(
        *control.commands.lock().unwrap(),
        [
            HidCommand::CollectBatchStart { rate_hz: 100 },
            meta(1),
            meta(4),
            HidCommand::CollectBatchStop,
        ]
    );
    let recording = format::load(&path, &AtomicBool::new(false)).unwrap();
    assert_eq!(recording.warnings, summary.warnings);
    let online = recording
        .tracks
        .iter()
        .find(|t| t.identity.slot == 4)
        .unwrap();
    assert_eq!(online.samples[0].sequence, 17);
}

#[test]
fn batch_keeps_listening_when_every_metadata_request_reports_offline() {
    let tmp = tempfile::tempdir().unwrap();
    let serial = "Usb-offline";
    let (tx, input) = Input::new(serial);
    let control = Arc::new(Control {
        meta_reply: |_| Ok(HidCmdStatus::NotFound),
        ..Control::new(serial)
    });
    let session = RawCaptureSession::start_hid(
        &DeviceOperationCoordinator::new(),
        control,
        serial,
        RawCaptureTarget::AllPaired { rate_hz: 100 },
        &tmp.path().join("offline.slimecap"),
        || Ok(input),
    )
    .unwrap();
    let preview = session.preview();
    assert_eq!(preview.warnings.len(), 2);
    assert!(preview.warnings[0].contains("slot 1"));
    assert!(preview.warnings[1].contains("slot 4"));
    tx.send(sample(1, 9)).unwrap();
    wait_preview(&session, 1);
    assert_eq!(session.stop().unwrap().sample_count, 1);
}

#[test]
fn single_not_found_and_batch_transport_errors_roll_back_capture() {
    let tmp = tempfile::tempdir().unwrap();
    let serial = "Usb-rollback";
    let batch = RawCaptureTarget::AllPaired { rate_hz: 100 };
    let assert_failure = |target: RawCaptureTarget,
                          meta_reply: fn(u8) -> Result<HidCmdStatus, ReceiverControlError>,
                          message: &str| {
        let control = Arc::new(Control {
            meta_reply,
            ..Control::new(serial)
        });
        let (_tx, input) = Input::new(serial);
        let error = RawCaptureSession::start_hid(
            &DeviceOperationCoordinator::new(),
            control.clone(),
            serial,
            target,
            &tmp.path().join(format!("{message}.slimecap")),
            || Ok(input),
        )
        .unwrap_err();
        assert!(error.contains(message), "{error}");
        let (start, stop) = target.commands();
        assert_eq!(*control.commands.lock().unwrap(), [start, meta(1), stop]);
    };
    assert_failure(
        RawCaptureTarget::Single(slot(1)),
        |_| Ok(HidCmdStatus::NotFound),
        "NotFound",
    );
    assert_failure(
        batch,
        |_| Err(ReceiverControlError::Write(io::ErrorKind::NotFound.into())),
        "write failed",
    );
    assert_failure(batch, |_| Err(ReceiverControlError::Timeout), "timed out");
    assert_failure(
        batch,
        |_| Err(ReceiverControlError::NotConnected),
        "no longer connected",
    );
}

#[test]
fn admission_checks_lease_before_open_and_never_overwrites() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("existing.slimecap");
    std::fs::write(&path, b"keep").unwrap();
    let serial = "Usb-admission";
    let leases = DeviceOperationCoordinator::new();
    let control = Arc::new(Control::new(serial));
    let target = RawCaptureTarget::Single(slot(1));
    let lease = leases
        .try_acquire_receiver(serial, DeviceOperation::WirelessOta)
        .unwrap();
    assert!(
        RawCaptureSession::start_hid(
            &leases,
            control.clone(),
            serial,
            target,
            &path,
            || -> io::Result<Input> { panic!("opened leased device") }
        )
        .is_err()
    );
    drop(lease);
    let (_tx, wrong) = Input::new("wrong");
    assert!(
        RawCaptureSession::start_hid(
            &leases,
            control.clone(),
            serial,
            target,
            &tmp.path().join("other"),
            || Ok(wrong)
        )
        .is_err()
    );
    let (_tx, input) = Input::new(serial);
    assert!(
        RawCaptureSession::start_hid(&leases, control.clone(), serial, target, &path, || Ok(
            input
        ))
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"keep");
    assert!(control.commands.lock().unwrap().is_empty());
}

#[test]
fn rejected_start_never_stops_another_owner_but_failed_metadata_rolls_back() {
    let tmp = tempfile::tempdir().unwrap();
    let serial = "Usb-reject";
    let leases = DeviceOperationCoordinator::new();
    let start = HidCommand::CollectStart(slot(1));
    for (reject, expected) in [
        (start, vec![start]),
        (meta(1), vec![start, meta(1), HidCommand::CollectStop]),
    ] {
        let control = Arc::new(Control {
            reject: Some(reject),
            ..Control::new(serial)
        });
        let (_tx, input) = Input::new(serial);
        let path = tmp.path().join(format!("{}.slimecap", expected.len()));
        let error = RawCaptureSession::start_hid(
            &leases,
            control.clone(),
            serial,
            RawCaptureTarget::Single(slot(1)),
            &path,
            || Ok(input),
        )
        .unwrap_err();
        assert!(error.contains("Busy"));
        assert_eq!(*control.commands.lock().unwrap(), expected);
        assert!(
            leases
                .try_acquire_receiver(serial, DeviceOperation::Pairing)
                .is_ok()
        );
    }
}

#[test]
fn disconnect_and_rejected_stop_both_finish_the_native_file() {
    let tmp = tempfile::tempdir().unwrap();
    for (i, error) in ["USB disconnected", "Busy"].into_iter().enumerate() {
        let serial = "Usb-stop";
        let path = tmp.path().join(format!("{i}.slimecap"));
        let (tx, input) = Input::new(serial);
        let control = Arc::new(Control {
            reject: (i == 1).then_some(HidCommand::CollectStop),
            ..Control::new(serial)
        });
        let session = RawCaptureSession::start_hid(
            &DeviceOperationCoordinator::new(),
            control.clone(),
            serial,
            RawCaptureTarget::Single(slot(1)),
            &path,
            || Ok(input),
        )
        .unwrap();
        tx.send(sample(1, 6)).unwrap();
        wait_preview(&session, 1);
        if i == 0 {
            drop(tx);
            let deadline = Instant::now() + Duration::from_secs(2);
            while session.preview().error.is_none() {
                assert!(
                    Instant::now() < deadline,
                    "disconnected capture is still running"
                );
                thread::sleep(Duration::from_millis(1));
            }
        }
        assert!(session.stop().unwrap_err().contains(error));
        assert_eq!(
            control.commands.lock().unwrap().last(),
            Some(&HidCommand::CollectStop)
        );
        let recording = format::load(&path, &AtomicBool::new(false)).unwrap();
        assert_eq!(recording.tracks[0].samples[0].sequence, 6);
        assert_eq!(recording.warnings.len(), 1);
        assert!(recording.warnings[0].contains(error));
    }
}
