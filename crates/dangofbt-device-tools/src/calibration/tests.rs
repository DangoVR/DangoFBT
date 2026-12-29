use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use dangofbt_host_core::{
    DeviceOperation, DeviceOperationCoordinator, SensorAxis, SensorCalibrationProvider,
};
use dangofbt_protocol::hid_cmd::{AckPayload, HidCmdAck, HidCmdStatus, HidCommand, ReceiverTarget};
use dangofbt_transport_slimenrf::{
    CommandReply, PairedSlotInfo, ReceiverControlSnapshot, TrackerEvent,
};

use super::{
    DirectConsole, DirectTracker, Error, Kind, Radio, SlimeNrfCalibrationEngine as Engine,
    Snapshot, Stage, State, Target, direct, wireless,
};

const RF: [u8; 6] = [1, 2, 3, 4, 5, 6];
fn target() -> Target {
    Target::Wireless {
        receiver_serial: "rx".into(),
        slot: 1,
        rf_addr: RF,
        persistent_id: "hid:010203040506".into(),
    }
}
fn usb(port_gen: u64) -> Target {
    Target::DirectSerial {
        port_id: "COM2".into(),
        port_gen,
        identity: "usb-1".into(),
    }
}
fn state(kind: Kind) -> State {
    State {
        snapshot: Snapshot {
            session_id: 1,
            target: target(),
            kind,
            stage: Stage::Dispatched,
            observing: true,
            evidence: Default::default(),
        },
        deadline: Instant::now() + super::EXECUTION,
        done: false,
        cursor: None,
    }
}
fn event(seq: u16, action: u8, phase: u8, detail: u8) -> TrackerEvent {
    let [lo, hi] = seq.to_le_bytes();
    TrackerEvent {
        serial: "rx".into(),
        slot: 1,
        rf_addr: Some(RF),
        record: [
            251, 0, 225, action, 1, 42, 0, 0, 0, lo, hi, 3, 0, 1, phase, detail,
        ],
    }
}

#[test]
fn all_dispatches_use_single_slot_and_local_axis() {
    for (kind, opcode, line) in [
        (Kind::GyroZro, 2, "calibrate"),
        (Kind::Accel18Pose, 3, "6-side"),
        (
            Kind::GyroSensitivity {
                axis: SensorAxis::X,
                revolutions: 1,
            },
            0x24,
            "sens auto x 1",
        ),
        (
            Kind::GyroSensitivity {
                axis: SensorAxis::Y,
                revolutions: 4,
            },
            0x24,
            "sens auto y 4",
        ),
        (
            Kind::GyroSensitivity {
                axis: SensorAxis::Z,
                revolutions: 100,
            },
            0x24,
            "sens auto z 100",
        ),
        (Kind::MagnetometerManual, 0x18, "mag cal"),
        (Kind::TcalHeated, 0x27, "tcal heat start"),
    ] {
        assert_eq!(direct::command(kind), line);
        let wire = HidCommand::Tracker {
            target: ReceiverTarget::single(1).unwrap(),
            command: wireless::command(kind),
        }
        .encode(1)
        .unwrap();
        assert_eq!(&wire[2..5], &[opcode, 0, 1]);
        if let Kind::GyroSensitivity { axis, revolutions } = kind {
            assert_eq!(&wire[5..8], &[axis as u8, revolutions as u8, 0]);
        }
    }
}

#[test]
fn delayed_progress_blocks_replayed_acceptance_but_not_a_new_attempt() {
    for action in [3, 0x14] {
        let mut s = state(Kind::GyroZro);
        wireless::observe(&mut s, event(12, action, 16, 0));
        wireless::observe(&mut s, event(10, 1, 1, 0));
        wireless::observe(&mut s, event(12, 0x14, 16, 0));
        assert_eq!(s.snapshot.stage, Stage::Dispatched);
        assert!(!s.snapshot.evidence.tracker_accepted);
        for (seq, action, phase) in [(13, 1, 1), (14, 2, 2), (15, 0x14, 16)] {
            let mut next = event(seq, action, phase, 0);
            next.record[11] = 4;
            wireless::observe(&mut s, next);
        }
        assert_eq!(s.snapshot.stage, Stage::Applied);
        assert!(s.snapshot.evidence.tracker_accepted);
    }
}

#[test]
fn requires_fresh_acceptance_and_matching_operation_through_storage_tail() {
    let mut s = state(Kind::GyroZro);
    let mut prior = event(65533, 0x14, 16, 0);
    prior.record[11] = 2;
    wireless::observe(&mut s, prior);
    for (index, value) in [(2, 226), (4, 2), (5, 0), (11, 0), (13, 0x81), (13, 2)] {
        let mut unrelated = event(2, 1, 1, 0);
        unrelated.record[index] = value;
        wireless::observe(&mut s, unrelated);
    }
    assert_eq!(s.snapshot.stage, Stage::Dispatched);
    wireless::observe(&mut s, event(65534, 1, 1, 0));
    assert_eq!(s.snapshot.stage, Stage::Accepted);
    wireless::observe(&mut s, event(65535, 2, 2, 3));
    assert_eq!(
        s.snapshot.stage,
        Stage::Running {
            phase: 2,
            detail: 3
        }
    );
    wireless::observe(&mut s, event(0, 3, 4, 7));
    wireless::observe(&mut s, event(65535, 0x14, 16, 0));
    let mut other = event(1, 0x14, 16, 0);
    other.record[11] = 4;
    wireless::observe(&mut s, other);
    assert_eq!(
        s.snapshot.stage,
        Stage::Running {
            phase: 4,
            detail: 7
        }
    );
    let end = s.deadline - std::time::Duration::from_secs(1);
    s.record(super::Observation::Radio(event(1, 0x14, 16, 0)), end);
    assert_eq!(s.snapshot.stage, Stage::Applied);
    let late = end + std::time::Duration::from_secs(2);
    assert!(s.wait_time(late).is_some());
    s.record(super::Observation::Radio(event(2, 3, 18, 18)), late);
    assert!(s.wait_time(late).is_none());
    assert_eq!(s.snapshot.stage, Stage::AppliedWithStorageWarning);
    assert!(s.snapshot.evidence.applied && s.snapshot.evidence.storage_warning);

    let mut clean = state(Kind::GyroZro);
    let at = Instant::now();
    clean.record(super::Observation::Radio(event(1, 1, 1, 0)), at);
    clean.record(super::Observation::Radio(event(2, 0x14, 16, 0)), at);
    assert_eq!(clean.snapshot.stage, Stage::Applied);
    assert!(
        clean
            .wait_time(at + std::time::Duration::from_secs(2))
            .is_some()
    );
    assert!(
        clean
            .wait_time(at + std::time::Duration::from_secs(3))
            .is_none()
    );
    assert_eq!(clean.snapshot.stage, Stage::Applied);
}

#[test]
fn out_of_order_storage_warning_does_not_drop_delayed_outcome() {
    let at = Instant::now();

    let mut applied_after_warning = state(Kind::GyroZro);
    applied_after_warning.record(super::Observation::Radio(event(1, 1, 1, 0)), at);
    let mut wrong_op_warning = event(3, 3, 18, 18);
    wrong_op_warning.record[11] = 4;
    applied_after_warning.record(super::Observation::Radio(wrong_op_warning), at);
    assert!(!applied_after_warning.snapshot.evidence.storage_warning);
    applied_after_warning.record(super::Observation::Radio(event(3, 3, 18, 18)), at);
    assert!(applied_after_warning.snapshot.evidence.storage_warning);
    assert_eq!(applied_after_warning.snapshot.stage, Stage::Accepted);
    assert!(applied_after_warning.wait_time(at).is_some());
    applied_after_warning.record(super::Observation::Radio(event(2, 0x14, 16, 0)), at);
    assert_eq!(
        applied_after_warning.snapshot.stage,
        Stage::AppliedWithStorageWarning
    );
    assert!(
        applied_after_warning.snapshot.evidence.applied
            && applied_after_warning.snapshot.evidence.storage_warning
    );
    assert_eq!(applied_after_warning.wait_time(at), None);

    let mut failed_after_warning = state(Kind::GyroZro);
    failed_after_warning.record(super::Observation::Radio(event(1, 1, 1, 0)), at);
    failed_after_warning.record(super::Observation::Radio(event(3, 3, 18, 18)), at);
    failed_after_warning.record(super::Observation::Radio(event(2, 0x24, 15, 5)), at);
    assert!(matches!(
        failed_after_warning.snapshot.stage,
        Stage::Failed { .. }
    ));
    assert_eq!(failed_after_warning.wait_time(at), None);

    let mut delayed_warning = state(Kind::GyroZro);
    delayed_warning.record(super::Observation::Radio(event(1, 1, 1, 0)), at);
    delayed_warning.record(super::Observation::Radio(event(3, 0x14, 16, 0)), at);
    assert_eq!(delayed_warning.snapshot.stage, Stage::Applied);
    delayed_warning.record(super::Observation::Radio(event(2, 3, 18, 18)), at);
    assert_eq!(
        delayed_warning.snapshot.stage,
        Stage::AppliedWithStorageWarning
    );
    assert_eq!(delayed_warning.wait_time(at), None);

    let radio = TestRadio::new();
    let engine = Engine::from_radio(radio.clone());
    let coordinator = DeviceOperationCoordinator::new();
    let start = engine
        .start_calibration(&coordinator, target(), Kind::GyroZro)
        .unwrap();
    radio.publish(event(1, 1, 1, 0));
    radio.publish(event(3, 3, 18, 18));
    radio.publish(event(2, 0x14, 16, 0));
    engine.sessions.lock().unwrap()[0]
        .worker
        .take()
        .unwrap()
        .join()
        .unwrap();
    let done = engine.calibration_session(start.session_id).unwrap();
    assert!(!done.observing);
    assert_eq!(done.stage, Stage::AppliedWithStorageWarning);
    assert!(done.evidence.applied && done.evidence.storage_warning);
    assert!(
        coordinator
            .try_acquire_receiver("rx", DeviceOperation::Pairing)
            .is_ok()
    );
}

#[test]
fn terminal_stages_release_immediately_except_clean_applied_storage_tail() {
    let now = Instant::now();

    let mut rejected = state(Kind::GyroZro);
    rejected.record(super::Observation::Radio(event(1, 0x25, 0, 1)), now);
    assert!(matches!(rejected.snapshot.stage, Stage::Rejected { .. }));
    assert_eq!(rejected.wait_time(now), None);

    let mut failed = state(Kind::GyroZro);
    failed.record(super::Observation::Radio(event(1, 1, 1, 0)), now);
    failed.record(super::Observation::Radio(event(2, 0x24, 15, 5)), now);
    assert!(matches!(failed.snapshot.stage, Stage::Failed { .. }));
    assert_eq!(failed.wait_time(now), None);

    let mut warned = state(Kind::GyroZro);
    warned.record(super::Observation::Radio(event(1, 1, 1, 0)), now);
    warned.record(super::Observation::Radio(event(2, 0x14, 16, 0)), now);
    warned.record(super::Observation::Radio(event(3, 3, 18, 18)), now);
    assert_eq!(warned.snapshot.stage, Stage::AppliedWithStorageWarning);
    assert_eq!(warned.wait_time(now), None);

    let mut applied = state(Kind::GyroZro);
    applied.record(super::Observation::Radio(event(1, 1, 1, 0)), now);
    applied.record(super::Observation::Radio(event(2, 0x14, 16, 0)), now);
    assert_eq!(applied.snapshot.stage, Stage::Applied);
    assert_eq!(applied.wait_time(now), Some(Duration::from_millis(50)));
    assert_eq!(
        applied.wait_time(now + Duration::from_millis(2999)),
        Some(Duration::from_millis(1))
    );
    assert_eq!(applied.wait_time(now + Duration::from_secs(3)), None);
    assert_eq!(applied.snapshot.stage, Stage::Applied);
}

#[test]
fn rejection_failure_cancellation_and_ambiguous_end_are_not_application() {
    let mut rejected = state(Kind::GyroZro);
    wireless::observe(&mut rejected, event(1, 0x25, 0, 1));
    assert!(matches!(rejected.snapshot.stage, Stage::Rejected { .. }));
    assert!(!rejected.snapshot.evidence.tracker_accepted);
    for action in [0x24, 0x34, 0x14, 0x44] {
        let mut s = state(Kind::GyroZro);
        wireless::observe(&mut s, event(1, 1, 1, 0));
        wireless::observe(&mut s, event(2, action, 15, 5));
        if matches!(action, 0x24 | 0x34) {
            assert!(matches!(s.snapshot.stage, Stage::Failed { .. }));
        } else {
            assert!(matches!(s.snapshot.stage, Stage::Uncertain { .. }));
        }
        assert!(!s.snapshot.evidence.applied);
    }
}

#[test]
fn tracker_restart_or_unexpected_axis_cannot_prove_application() {
    for restart in [false, true] {
        let mut s = state(Kind::GyroSensitivity {
            axis: SensorAxis::Z,
            revolutions: 3,
        });
        let mut start = event(1, 1, 1, 0);
        start.record[13] = 5;
        wireless::observe(&mut s, start);
        let mut next = event(2, 3, 9, 1);
        next.record[13] = 5;
        if restart {
            next.record[5] = 43;
            next.record[15] = 2;
        }
        wireless::observe(&mut s, next);
        assert!(matches!(s.snapshot.stage, Stage::Uncertain { .. }));
        assert!(s.snapshot.evidence.tracker_accepted && !s.snapshot.evidence.applied);
    }
}

#[test]
fn timeout_preserves_dispatch_and_acceptance() {
    let mut s = state(Kind::GyroZro);
    s.snapshot.evidence.write_receipt = true;
    wireless::observe(&mut s, event(1, 1, 0, 0));
    assert_eq!(s.wait_time(s.deadline), None);
    assert!(matches!(s.snapshot.stage, Stage::Uncertain { .. }));
    assert!(s.snapshot.evidence.write_receipt && s.snapshot.evidence.tracker_accepted);
    assert!(!s.snapshot.evidence.applied);
}

struct TestRadio {
    live: Mutex<ReceiverControlSnapshot>,
    tx: Mutex<Option<mpsc::SyncSender<TrackerEvent>>>,
    timeout: Mutex<bool>,
    on_subscribe: Option<fn(&mut ReceiverControlSnapshot)>,
}

impl TestRadio {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            live: Mutex::new(ReceiverControlSnapshot {
                serial: "rx".into(),
                protocol_version: Some(2),
                input_only: false,
                usb_ids: Some((0x1209, 0x7690)),
                product: None,
                remote_forwarded: false,
                binary_cmd_supported: Some(true),
                tracker_events_supported: true,
                paired_trackers: vec![PairedSlotInfo {
                    slot: 1,
                    rf_addr: RF,
                }],
            }),
            tx: Mutex::default(),
            timeout: Mutex::default(),
            on_subscribe: None,
        })
    }
    fn publish(&self, mut raw: TrackerEvent) {
        raw.serial = self.live.lock().unwrap().serial.clone();
        self.tx.lock().unwrap().as_ref().unwrap().send(raw).unwrap();
    }

    fn flush(&self) {
        // The zero-capacity channel accepts another slot's event only after processing prior events.
        let mut unrelated = event(1, 1, 1, 0);
        unrelated.slot = 2;
        self.publish(unrelated);
    }
}

impl Radio for TestRadio {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        vec![self.live.lock().unwrap().clone()]
    }
    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        (serial == "rx").then(|| self.live.lock().unwrap().clone())
    }
    fn send(&self, serial: &str, command: HidCommand) -> Result<CommandReply, Error> {
        assert_eq!(serial, "rx");
        assert!(self.on_subscribe.is_none(), "sent to a replaced target");
        if *self.timeout.lock().unwrap() {
            return Err(Error::TimedOut);
        }
        let opcode = command.encode(1).unwrap()[2];
        Ok(CommandReply {
            terminal: HidCmdAck {
                seq: 1,
                opcode,
                status: HidCmdStatus::Queued,
                payload: AckPayload::None,
            },
            wom_results: vec![],
        })
    }
    fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent> {
        if let Some(change) = self.on_subscribe {
            change(&mut self.live.lock().unwrap());
        }
        let (tx, rx) = mpsc::sync_channel(0);
        *self.tx.lock().unwrap() = Some(tx);
        rx
    }
}

#[test]
fn subscription_slot_swap_or_reconnect_prevents_dispatch() {
    let changes: [fn(&mut ReceiverControlSnapshot); 2] = [
        |live| live.paired_trackers[0].rf_addr = [9; 6],
        |live| live.serial = "rx".into(),
    ];
    for change in changes {
        let mut radio = TestRadio::new();
        Arc::get_mut(&mut radio).unwrap().on_subscribe = Some(change);
        let engine = Engine::from_radio(radio);
        assert_eq!(
            engine.start_calibration(&DeviceOperationCoordinator::new(), target(), Kind::GyroZro),
            Err(Error::TargetChanged)
        );
    }
}

#[test]
fn lost_receiver_ack_does_not_hide_later_tracker_evidence() {
    let radio = TestRadio::new();
    *radio.timeout.lock().unwrap() = true;
    let engine = Engine::from_radio(radio.clone());
    let coordinator = DeviceOperationCoordinator::new();
    let start = engine
        .start_calibration(&coordinator, target(), Kind::GyroZro)
        .unwrap();
    assert!(matches!(start.stage, Stage::Uncertain { .. }));
    assert!(start.observing);
    radio.publish(event(1, 1, 1, 0));
    radio.publish(event(2, 0x14, 16, 0));
    radio.publish(event(3, 3, 18, 18));
    engine.sessions.lock().unwrap()[0]
        .worker
        .take()
        .unwrap()
        .join()
        .unwrap();
    let done = engine.calibration_session(start.session_id).unwrap();
    assert!(!done.observing);
    assert_eq!(done.stage, Stage::AppliedWithStorageWarning);
    assert!(!done.evidence.write_receipt);
    assert!(
        done.evidence.tracker_accepted && done.evidence.applied && done.evidence.storage_warning
    );
    assert!(
        coordinator
            .try_acquire_receiver("rx", DeviceOperation::Pairing)
            .is_ok()
    );
    assert_eq!(engine.stop_observation(start.session_id).unwrap(), done);
}

#[test]
fn stopping_applied_tail_or_ack_timeout_frees_receiver_for_another_tracker() {
    for timeout in [false, true] {
        let radio = TestRadio::new();
        radio
            .live
            .lock()
            .unwrap()
            .paired_trackers
            .push(PairedSlotInfo {
                slot: 2,
                rf_addr: [9; 6],
            });
        let other = Target::Wireless {
            receiver_serial: "rx".into(),
            slot: 2,
            rf_addr: [9; 6],
            persistent_id: "hid:090909090909".into(),
        };
        *radio.timeout.lock().unwrap() = timeout;
        let engine = Engine::from_radio(radio.clone());
        let coordinator = DeviceOperationCoordinator::new();
        let start = engine
            .start_calibration(&coordinator, target(), Kind::GyroZro)
            .unwrap();
        if !timeout {
            radio.publish(event(1, 1, 1, 0));
            radio.publish(event(2, 0x14, 16, 0));
            radio.flush();
        }
        let active = engine.calibration_session(start.session_id).unwrap();
        assert!(active.observing);
        if timeout {
            assert!(matches!(active.stage, Stage::Uncertain { .. }));
        } else {
            assert_eq!(active.stage, Stage::Applied);
            assert!(active.evidence.applied);
        }
        assert!(matches!(
            engine.start_calibration(&coordinator, other.clone(), Kind::GyroZro),
            Err(Error::Busy { .. })
        ));
        let stopped = engine.stop_observation(start.session_id).unwrap();
        assert!(!stopped.observing);
        assert_eq!(
            stopped.stage,
            if timeout {
                Stage::ObservingStopped
            } else {
                Stage::Applied
            }
        );
        assert_eq!(stopped.evidence, active.evidence);
        *radio.timeout.lock().unwrap() = false;
        let next = engine
            .start_calibration(&coordinator, other, Kind::GyroZro)
            .unwrap();
        assert_eq!(next.stage, Stage::Dispatched);
        assert!(next.observing);
    }
}

#[test]
fn rejection_or_failure_stops_observing_automatically_and_preserves_the_reason() {
    for rejected in [false, true] {
        let radio = TestRadio::new();
        let engine = Engine::from_radio(radio.clone());
        let coordinator = DeviceOperationCoordinator::new();
        let start = engine
            .start_calibration(&coordinator, target(), Kind::GyroZro)
            .unwrap();
        if rejected {
            radio.publish(event(1, 0x25, 0, 1));
        } else {
            radio.publish(event(1, 1, 1, 0));
            radio.publish(event(2, 0x24, 15, 5));
        }
        engine.sessions.lock().unwrap()[0]
            .worker
            .take()
            .unwrap()
            .join()
            .unwrap();
        let end = engine.calibration_session(start.session_id).unwrap();
        assert!(!end.observing);
        assert!(matches!(
            (&end.stage, rejected),
            (Stage::Rejected { .. }, true) | (Stage::Failed { .. }, false)
        ));
        assert!(
            coordinator
                .try_acquire_receiver("rx", DeviceOperation::Pairing)
                .is_ok()
        );
        assert_eq!(engine.stop_observation(start.session_id).unwrap(), end);
    }
}

#[test]
fn natural_execution_and_tail_timeouts_release_the_lease_without_rewriting_outcomes() {
    for applied in [false, true] {
        let radio = TestRadio::new();
        let engine = Engine::from_radio(radio.clone());
        let coordinator = DeviceOperationCoordinator::new();
        let start = engine
            .start_calibration(&coordinator, target(), Kind::GyroZro)
            .unwrap();
        radio.publish(event(1, 1, 1, 0));
        if applied {
            radio.publish(event(2, 0x14, 16, 0));
        }
        radio.flush();
        {
            let mut sessions = engine.sessions.lock().unwrap();
            let session = &mut sessions[0];
            session.state.lock().unwrap().deadline = Instant::now();
            session.worker.take().unwrap().join().unwrap();
        }
        let end = engine.calibration_session(start.session_id).unwrap();
        assert!(!end.observing);
        assert!(end.evidence.tracker_accepted);
        if applied {
            assert_eq!(end.stage, Stage::Applied);
        } else {
            assert!(matches!(end.stage, Stage::Uncertain { .. }));
        }
        assert!(
            coordinator
                .try_acquire_tracker(&target(), DeviceOperation::WirelessCalibration)
                .is_ok()
        );
        assert_eq!(engine.stop_observation(start.session_id).unwrap(), end);
    }
}

#[test]
fn receiver_ack_is_not_acceptance_and_stop_releases_both_leases() {
    let radio = TestRadio::new();
    let engine = Engine::from_radio(radio.clone());
    let coordinator = DeviceOperationCoordinator::new();
    let start = engine
        .start_calibration(&coordinator, target(), Kind::GyroZro)
        .unwrap();
    assert!(start.observing);
    assert!(start.evidence.write_receipt && !start.evidence.tracker_accepted);
    let receiver = || coordinator.try_acquire_receiver("rx", DeviceOperation::Pairing);
    let tracker =
        || coordinator.try_acquire_device(target().device_id(), DeviceOperation::DeviceAction);
    assert!(receiver().is_err() && tracker().is_err());
    radio.publish(event(1, 1, 1, 0));
    radio.flush();
    let accepted = engine.calibration_session(start.session_id).unwrap();
    assert!(accepted.observing);
    assert_eq!(accepted.stage, Stage::Accepted);
    radio.publish(event(2, 2, 2, 0));
    radio.flush();
    let running = engine.calibration_session(start.session_id).unwrap();
    assert!(running.observing);
    assert!(matches!(running.stage, Stage::Running { .. }));
    let stopped = engine.stop_observation(start.session_id).unwrap();
    assert_eq!(stopped.stage, Stage::ObservingStopped);
    assert!(!stopped.observing);
    assert!(stopped.evidence.tracker_accepted && !stopped.evidence.applied);
    assert!(receiver().is_ok() && tracker().is_ok());
    let next = engine
        .start_calibration(&coordinator, target(), Kind::GyroZro)
        .unwrap();
    radio.publish(event(1, 1, 1, 0));
    radio.publish(event(2, 0x14, 16, 0));
    assert!(
        !engine
            .stop_observation(next.session_id)
            .unwrap()
            .evidence
            .tracker_accepted
    );
    assert_eq!(
        engine.calibration_session(start.session_id).unwrap(),
        stopped
    );
}

#[test]
fn rf_swap_and_same_serial_reconnect_invalidate_observation() {
    for reconnect in [true, false] {
        let radio = TestRadio::new();
        let engine = Engine::from_radio(radio.clone());
        let coordinator = DeviceOperationCoordinator::new();
        let start = engine
            .start_calibration(&coordinator, target(), Kind::GyroZro)
            .unwrap();
        radio.publish(event(1, 1, 1, 0));
        radio.publish(event(2, 2, 2, 0));
        {
            let mut live = radio.live.lock().unwrap();
            if reconnect {
                live.serial = "rx".into();
            } else {
                live.paired_trackers[0].rf_addr = [9; 6];
            }
        }
        engine.sessions.lock().unwrap()[0]
            .worker
            .take()
            .unwrap()
            .join()
            .unwrap();
        let end = engine.calibration_session(start.session_id).unwrap();
        assert!(matches!(end.stage, Stage::Uncertain { .. }));
        assert!(!end.observing);
        assert!(end.evidence.tracker_accepted && !end.evidence.applied);
        assert!(
            coordinator
                .try_acquire_tracker(&target(), DeviceOperation::WirelessCalibration)
                .is_ok()
        );
        if !reconnect {
            assert_eq!(
                engine.start_calibration(&coordinator, target(), Kind::GyroZro),
                Err(Error::TargetChanged)
            );
        }
    }
}

#[test]
fn invalid_sensitivity_never_dispatches_on_either_transport() {
    let engine = Engine::from_radio(TestRadio::new());
    for revolutions in [0, 101] {
        for route in [target(), usb(1)] {
            assert!(matches!(
                engine.start_calibration(
                    &DeviceOperationCoordinator::new(),
                    route,
                    Kind::GyroSensitivity {
                        axis: SensorAxis::Z,
                        revolutions
                    }
                ),
                Err(Error::InvalidArgument { .. })
            ));
        }
    }
}

#[test]
fn direct_application_requires_matching_start_and_not_just_a_queued_candidate() {
    let mut s = state(Kind::GyroZro);
    direct::observe(
        &mut s,
        "imu_calibration: Calibration applied in RAM; persistence failed: -1",
    );
    assert_eq!(s.snapshot.stage, Stage::Dispatched);
    direct::observe(
        &mut s,
        "[00:01] <inf> cal_imu: Calibrating main gyroscope zero rate offset",
    );
    direct::observe(&mut s, "cal_imu: Calibration queued for next sensor frame");
    assert_eq!(
        s.snapshot.stage,
        Stage::Running {
            phase: 15,
            detail: 0
        }
    );
    assert!(!s.snapshot.evidence.applied);
    direct::observe(
        &mut s,
        "imu_calibration: Calibration applied in RAM; persistence failed: -5",
    );
    assert_eq!(s.snapshot.stage, Stage::AppliedWithStorageWarning);
    let mut s = state(Kind::GyroSensitivity {
        axis: SensorAxis::X,
        revolutions: 5,
    });
    direct::observe(
        &mut s,
        "Gyro sensitivity auto-calibration started on Y axis (5 rev).",
    );
    assert!(!s.snapshot.evidence.tracker_accepted);
    direct::observe(
        &mut s,
        "Gyro sensitivity auto-calibration started on X axis (5 rev).",
    );
    direct::observe(
        &mut s,
        "Gyro sensitivity auto-calibration applied: axis X, scale 1.00321, equivalent sens diff over 3 rev: 3.467 deg, off-axis 0.01.",
    );
    assert_eq!(s.snapshot.stage, Stage::Applied);
    direct::observe(
        &mut s,
        "cal_sens: Sensitivity calibration applied in RAM; persistence failed: -1",
    );
    assert_eq!(s.snapshot.stage, Stage::AppliedWithStorageWarning);
}

#[derive(Default)]
struct Console {
    generation: Mutex<u64>,
    has_mag: Mutex<bool>,
    response: Mutex<Vec<String>>,
    writes: Mutex<Vec<String>>,
    pending: Mutex<Option<mpsc::Sender<String>>>,
    open_error: Mutex<Option<Error>>,
    write_error: Mutex<Option<Error>>,
}
impl DirectConsole for Console {
    fn trackers(&self) -> Vec<DirectTracker> {
        vec![DirectTracker {
            port_id: "COM2".into(),
            port_gen: *self.generation.lock().unwrap(),
            identity: "usb-1".into(),
            has_mag: *self.has_mag.lock().unwrap(),
        }]
    }
    fn send_line(&self, _: &DirectTracker, line: &str) -> Result<mpsc::Receiver<String>, Error> {
        if let Some(error) = self.open_error.lock().unwrap().take() {
            return Err(error);
        }
        self.writes.lock().unwrap().push(line.to_owned());
        if let Some(error) = self.write_error.lock().unwrap().take() {
            return Err(error);
        }
        let (tx, rx) = mpsc::channel();
        if line == "tcal dump" {
            for line in self.response.lock().unwrap().drain(..) {
                tx.send(line).unwrap();
            }
        } else {
            *self.pending.lock().unwrap() = Some(tx);
        }
        Ok(rx)
    }
}

#[test]
fn live_usb_observation_survives_magnetometer_detection_but_not_reconnect() {
    let console = Arc::new(Console::default());
    let engine = Engine::from_radio(TestRadio::new()).with_direct_console(console.clone());
    let input = engine.dispatch_direct(&usb(0), Kind::GyroZro).unwrap();
    let tx = console.pending.lock().unwrap().take().unwrap();
    *console.has_mag.lock().unwrap() = true;
    tx.send("Reading data".into()).unwrap();
    assert_eq!(
        input.receive(super::POLL).unwrap().as_deref(),
        Some("Reading data")
    );
    *console.generation.lock().unwrap() = 1;
    tx.send("Reading data".into()).unwrap();
    assert_eq!(input.receive(super::POLL), Err(Error::TargetChanged));
}

#[test]
fn direct_drop_releases_lease_and_stale_generation_cannot_write() {
    let console = Arc::new(Console::default());
    let engine = Engine::from_radio(TestRadio::new()).with_direct_console(console.clone());
    let coordinator = DeviceOperationCoordinator::new();
    assert_eq!(
        engine.send_direct(&usb(2), "reboot"),
        Err(Error::TargetChanged)
    );
    assert_eq!(
        engine.start_calibration(&coordinator, usb(0), Kind::MagnetometerManual),
        Err(Error::Unsupported)
    );
    engine
        .start_calibration(&coordinator, usb(0), Kind::Accel18Pose)
        .unwrap();
    assert_eq!(
        engine.read_tcal_dump(&coordinator, &usb(0)),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration
        })
    );
    assert_eq!(console.writes.lock().unwrap().as_slice(), &["6-side"]);
    drop(engine);
    assert!(
        coordinator
            .try_acquire_tracker(&usb(0), DeviceOperation::DeviceAction)
            .is_ok()
    );
}

#[test]
fn dump_open_failure_allows_another_command_without_reconnect() {
    for error in [
        Error::Busy {
            operation: DeviceOperation::DeviceAction,
        },
        Error::NotConnected,
        Error::Transport {
            reason: "cannot open COM2: Access is denied. (os error 5)".into(),
        },
        Error::Transport {
            reason: "cannot enumerate serial ports: permission denied".into(),
        },
        Error::Transport {
            reason: "serial port COM2 is not available".into(),
        },
        Error::Transport {
            reason: "serial port COM2 is not open".into(),
        },
    ] {
        let console = Arc::new(Console::default());
        let engine = Engine::from_radio(TestRadio::new()).with_direct_console(console.clone());
        *console.open_error.lock().unwrap() = Some(error.clone());
        assert_eq!(
            engine.read_tcal_dump(&DeviceOperationCoordinator::new(), &usb(0)),
            Err(error)
        );
        engine.send_direct(&usb(0), "reboot").unwrap();
        assert_eq!(console.writes.lock().unwrap().as_slice(), &["reboot"]);
    }
}

#[test]
fn dump_write_or_ambiguous_failure_blocks_another_command() {
    for reason in [
        "writing to COM2: Access is denied. (os error 5)",
        "Resource temporarily unavailable",
        "cannot open COM20: busy",
    ] {
        let console = Arc::new(Console::default());
        let engine = Engine::from_radio(TestRadio::new()).with_direct_console(console.clone());
        let error = Error::Transport {
            reason: reason.into(),
        };
        *console.write_error.lock().unwrap() = Some(error.clone());
        assert_eq!(
            engine.read_tcal_dump(&DeviceOperationCoordinator::new(), &usb(0)),
            Err(error)
        );
        assert!(matches!(
            engine.send_direct(&usb(0), "reboot"),
            Err(Error::BlockedByPolicy { .. })
        ));
        assert_eq!(console.writes.lock().unwrap().as_slice(), &["tcal dump"]);
    }
}

#[test]
fn incomplete_dump_quarantines_all_writes_until_reconnect() {
    let console = Arc::new(Console::default());
    let engine = Engine::from_radio(TestRadio::new()).with_direct_console(console.clone());
    let coordinator = DeviceOperationCoordinator::new();
    console
        .response
        .lock()
        .unwrap()
        .push("T-Cal dump (1 pts):".into());
    assert_eq!(
        engine.read_tcal_dump(&coordinator, &usb(0)),
        Err(Error::NotConnected)
    );
    assert!(engine.is_quarantined(&usb(0)));
    assert!(matches!(
        engine.send_direct(&usb(0), "reboot"),
        Err(Error::BlockedByPolicy { .. })
    ));
    assert!(matches!(
        engine.start_calibration(&coordinator, usb(0), Kind::GyroZro),
        Err(Error::BlockedByPolicy { .. })
    ));
    assert_eq!(console.writes.lock().unwrap().as_slice(), &["tcal dump"]);
    *console.generation.lock().unwrap() = 1;
    for dump in [
        "No T-Cal points\n",
        "T-Cal dump (1 pts):\n7 | 1 | 2 | 3 | 4\nTotal: 1\n",
        "Dumping 1 collected temperature calibration points:\n0 | 1 | 2 | 3 | 4\nEnd of dump. Total points printed: 1\n",
    ] {
        *console.response.lock().unwrap() = dump.lines().map(String::from).collect();
        assert_eq!(engine.read_tcal_dump(&coordinator, &usb(1)).unwrap(), dump);
    }
    console.response.lock().unwrap().push("x".repeat(4097));
    assert!(engine.read_tcal_dump(&coordinator, &usb(1)).is_err());
    assert!(engine.is_quarantined(&usb(1)));
    *console.generation.lock().unwrap() = 2;
    *console.write_error.lock().unwrap() = Some(Error::TimedOut);
    assert_eq!(
        engine.read_tcal_dump(&coordinator, &usb(2)),
        Err(Error::TimedOut)
    );
    assert!(engine.is_quarantined(&usb(2)));
}
