use std::sync::{Arc, mpsc};
use std::time::Duration;

use dangofbt_domain::{
    TrackerCalibrationEvent as Action, TrackerCalibrationKind as Sensor,
    TrackerCalibrationOutcome as Outcome, TrackerEventSource, TrackerFirmwareEvent,
    TrackerFirmwareEventKind,
};
use dangofbt_host_core::SensorAxis;
use dangofbt_protocol::hid::{HidProtocolVersion, Packet, ReportPackets, TrackerData};
use dangofbt_protocol::hid_cmd::{HidCommand, TrackerCommand};
use dangofbt_transport_slimenrf::TrackerEvent;

use super::{Error, Kind, Radio, SlimeNrfCalibrationEngine, Stage, State, Target};
use crate::device_mgmt::verify_wireless;

pub(super) struct Wireless {
    radio: Arc<dyn Radio>,
    serial: Arc<str>,
    target: Target,
    events: mpsc::Receiver<TrackerEvent>,
}

#[derive(Clone)]
pub(super) struct Cursor {
    serial: Arc<str>,
    boot: u32,
    operation: u16,
    sequence: u16,
}

impl Cursor {
    fn new(serial: Arc<str>, event: TrackerFirmwareEvent, operation: u16) -> Self {
        Self {
            serial,
            boot: event.boot_nonce,
            operation,
            sequence: event.event_seq,
        }
    }

    fn newer(&self, event: TrackerFirmwareEvent) -> bool {
        (1..0x8000).contains(&event.event_seq.wrapping_sub(self.sequence))
    }
}

fn axis_index(axis: SensorAxis) -> u8 {
    match axis {
        SensorAxis::X => 0,
        SensorAxis::Y => 1,
        SensorAxis::Z => 2,
    }
}

pub(super) fn command(kind: Kind) -> TrackerCommand {
    match kind {
        Kind::GyroZro => TrackerCommand::CalibrateZro,
        Kind::Accel18Pose => TrackerCommand::CalibrateAccel,
        Kind::GyroSensitivity { axis, revolutions } => TrackerCommand::SensAuto {
            axis: axis_index(axis),
            revolutions,
        },
        Kind::MagnetometerManual => TrackerCommand::MagCal,
        Kind::TcalHeated => TrackerCommand::TcalHeatStart,
    }
}

fn sensor(kind: Kind) -> Sensor {
    match kind {
        Kind::GyroZro => Sensor::ImuZro,
        Kind::Accel18Pose => Sensor::AccelPoses,
        Kind::GyroSensitivity { .. } => Sensor::GyroSens,
        Kind::MagnetometerManual => Sensor::MagManual,
        Kind::TcalHeated => Sensor::TcalRuntime,
    }
}

impl SlimeNrfCalibrationEngine {
    pub(super) fn dispatch_wireless(
        &self,
        target: &Target,
        slot: u8,
        rf_addr: [u8; 6],
        kind: Kind,
    ) -> Result<(Wireless, Option<Cursor>, bool), Error> {
        let (serial, _) = verify_wireless(self.radio.as_ref(), target)?;
        let events = self.radio.subscribe_tracker_events();
        let mut previous = self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(|session| {
                let state = session.state.lock().unwrap();
                state
                    .cursor
                    .as_ref()
                    .filter(|c| state.snapshot.target == *target && Arc::ptr_eq(&serial, &c.serial))
                    .cloned()
            });
        // Retried ACCEPTED records may outlive the previous observation.
        for raw in events.try_iter().take(64) {
            if raw.slot == slot
                && Arc::ptr_eq(&serial, &raw.serial)
                && raw.rf_addr == Some(rf_addr)
                && let Some(event) = decode(&raw)
                && let TrackerFirmwareEventKind::Calibration { operation_id, .. } = event.kind
                && previous
                    .as_ref()
                    .is_none_or(|c| c.boot != event.boot_nonce || c.newer(event))
            {
                previous = Some(Cursor::new(raw.serial, event, operation_id));
            }
        }
        let (current, destination) = verify_wireless(self.radio.as_ref(), target)?;
        if !Arc::ptr_eq(&serial, &current) {
            return Err(Error::TargetChanged);
        }
        let command = HidCommand::Tracker {
            target: destination,
            command: command(kind),
        };
        let written = match self.radio.send(&serial, command) {
            Ok(_) => true,
            Err(Error::TimedOut) => false,
            Err(error) => return Err(error),
        };
        Ok((
            Wireless {
                radio: Arc::clone(&self.radio),
                serial,
                target: target.clone(),
                events,
            },
            previous,
            written,
        ))
    }
}

impl Wireless {
    pub(super) fn receive(&self, timeout: Duration) -> Result<Option<TrackerEvent>, Error> {
        let next = self.events.recv_timeout(timeout);
        let (current, _) = verify_wireless(self.radio.as_ref(), &self.target)?;
        if !Arc::ptr_eq(&self.serial, &current) {
            return Err(Error::TargetChanged);
        }
        match next {
            Ok(raw) if Arc::ptr_eq(&self.serial, &raw.serial) => Ok(Some(raw)),
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(Error::NotConnected),
        }
    }
}

fn decode(raw: &TrackerEvent) -> Option<TrackerFirmwareEvent> {
    let Packet::Tracker {
        slot,
        data: TrackerData::LegacyTrackerEvent(event),
        ..
    } = ReportPackets::new(HidProtocolVersion::LegacyV2, &raw.record)
        .ok()?
        .next()?
    else {
        return None;
    };
    (raw.slot == slot && event.source == TrackerEventSource::Tracker).then_some(event)
}

pub(super) fn observe(state: &mut State, raw: TrackerEvent) {
    let Target::Wireless { slot, rf_addr, .. } = state.snapshot.target else {
        return;
    };
    if slot != raw.slot {
        return;
    }
    if raw.rf_addr != Some(rf_addr) {
        state.uncertain("Tracker registration changed");
        return;
    }
    let Some(event) = decode(&raw) else { return };
    let TrackerFirmwareEventKind::Calibration {
        kind,
        auto_origin: false,
        event: action,
        outcome,
        operation_id,
        phase,
        detail,
    } = event.kind
    else {
        return;
    };
    if kind != sensor(state.snapshot.kind) {
        return;
    }
    let accepted = state.snapshot.evidence.tracker_accepted;
    let storage_warning =
        phase == 18 && detail == 18 && matches!(action, Action::Begin | Action::Step);
    if let Some(cursor) = &state.cursor {
        if accepted && cursor.boot != event.boot_nonce {
            state.uncertain("Tracker restarted");
            return;
        }
        if cursor.boot == event.boot_nonce {
            let same_operation = cursor.operation == operation_id;
            if accepted && storage_warning {
                if same_operation && (!state.terminal() || state.snapshot.evidence.applied) {
                    state.snapshot.evidence.storage_warning = true;
                    if state.snapshot.evidence.applied {
                        state.applied();
                    }
                }
                return;
            }
            if !cursor.newer(event) || (accepted && !same_operation) {
                return;
            }
            if !accepted && same_operation && matches!(action, Action::Accepted | Action::Rejected)
            {
                return;
            }
        }
    }
    if !accepted {
        if state.terminal() {
            return;
        }
        match (action, outcome) {
            // A repeated ACCEPTED from an operation already stepping or ending is stale.
            (Action::Step, Outcome::None) | (Action::End, _) => {}
            (Action::Accepted, Outcome::None) => {
                state.snapshot.evidence.tracker_accepted = true;
                state.snapshot.stage = Stage::Accepted;
            }
            (Action::Rejected, Outcome::Failed) => {
                state.snapshot.stage = Stage::Rejected {
                    reason: format!(
                        "Tracker rejected calibration (phase {phase}, detail {detail})"
                    )
                    .into(),
                };
            }
            _ => return,
        }
        state.cursor = Some(Cursor::new(raw.serial, event, operation_id));
        return;
    }
    if matches!(phase, 9 | 10)
        && let Kind::GyroSensitivity { axis, .. } = state.snapshot.kind
        && axis_index(axis) != detail
    {
        state.uncertain("Tracker requested another axis");
        return;
    }
    if state.terminal() {
        return;
    }
    match (action, outcome) {
        (Action::Begin | Action::Step, Outcome::None) => {
            state.snapshot.stage = Stage::Running { phase, detail }
        }
        (Action::End, Outcome::Success) if phase == 16 => state.applied(),
        (Action::End, Outcome::Failed | Outcome::Cancelled) => {
            state.snapshot.stage = Stage::Failed {
                reason: format!("Tracker reported {outcome:?} (phase {phase}, detail {detail})")
                    .into(),
            };
        }
        (Action::Rejected, Outcome::Failed) => {
            state.snapshot.stage = Stage::Rejected {
                reason: format!("Tracker rejected calibration (phase {phase}, detail {detail})")
                    .into(),
            };
        }
        (Action::End, _) => {
            state.uncertain("Tracker ended calibration without confirming application")
        }
        _ => return,
    }
    state.cursor = Some(Cursor::new(raw.serial, event, operation_id));
}
