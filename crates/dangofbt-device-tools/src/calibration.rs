//! Hardware sensor calibration sessions across wireless SlimeNRF HID and direct USB serial.

#![forbid(unsafe_code)]

mod direct;
#[cfg(test)]
mod tests;
mod wireless;

use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host_core::device_mgmt::{
    CalibrationSessionSnapshot as Snapshot, CalibrationStage as Stage, DeviceActionError as Error,
    DeviceOperation, DeviceOperationCoordinator, FrozenTrackerTarget as Target,
    SensorCalibrationKind as Kind, SensorCalibrationProvider,
};
use dangofbt_transport_slimenrf::ReceiverControlRoutes;

use crate::device_mgmt::Radio;
pub use direct::{DirectConsole, DirectTracker};

const EXECUTION: Duration = Duration::from_secs(180);
const STORAGE_TAIL: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(50);

pub struct SlimeNrfCalibrationEngine {
    radio: Arc<dyn Radio>,
    console: Option<Arc<dyn DirectConsole>>,
    quarantine: Mutex<HashSet<Target>>,
    sessions: Mutex<Vec<Session>>,
}

impl fmt::Debug for SlimeNrfCalibrationEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SlimeNrfCalibrationEngine")
            .field("direct_console", &self.console.is_some())
            .finish_non_exhaustive()
    }
}

struct Session {
    state: Arc<Mutex<State>>,
    worker: Option<JoinHandle<()>>,
}

struct State {
    snapshot: Snapshot,
    deadline: Instant,
    done: bool,
    cursor: Option<wireless::Cursor>,
}

impl State {
    fn uncertain(&mut self, reason: impl Into<Box<str>>) {
        if self.terminal() {
            self.snapshot.evidence.details.push(reason.into());
        } else {
            self.snapshot.stage = Stage::Uncertain {
                reason: reason.into(),
            };
        }
        self.done = true;
    }

    fn terminal(&self) -> bool {
        matches!(
            self.snapshot.stage,
            Stage::Applied
                | Stage::AppliedWithStorageWarning
                | Stage::Rejected { .. }
                | Stage::Failed { .. }
        )
    }

    fn applied(&mut self) {
        self.snapshot.evidence.applied = true;
        self.snapshot.stage = if self.snapshot.evidence.storage_warning {
            Stage::AppliedWithStorageWarning
        } else {
            Stage::Applied
        };
    }

    fn record(&mut self, observation: Observation, now: Instant) {
        let terminal = self.terminal();
        match observation {
            Observation::Radio(event) => wireless::observe(self, event),
            Observation::Console(line) => direct::observe(self, &line),
        }
        if matches!(
            self.snapshot.stage,
            Stage::Failed { .. } | Stage::Rejected { .. } | Stage::AppliedWithStorageWarning
        ) {
            self.done = true;
        } else if !terminal && matches!(self.snapshot.stage, Stage::Applied) {
            self.deadline = now + STORAGE_TAIL;
        }
    }

    fn wait_time(&mut self, now: Instant) -> Option<Duration> {
        if self.done {
            return None;
        }
        if now >= self.deadline {
            if self.terminal() {
                self.done = true;
            } else {
                self.uncertain("Calibration observation timed out");
            }
            return None;
        }
        Some(POLL.min(self.deadline - now))
    }
}

impl Session {
    fn stop(&mut self) {
        {
            let mut state = self.state.lock().unwrap();
            if state.wait_time(Instant::now()).is_some() {
                if !state.terminal() {
                    state.snapshot.stage = Stage::ObservingStopped;
                }
                state.done = true;
            }
        }
        if let Some(worker) = self.worker.take() {
            worker.join().expect("calibration observer panicked");
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

enum Input {
    Wireless(wireless::Wireless),
    Direct(direct::Direct),
}

enum Observation {
    Radio(dangofbt_transport_slimenrf::TrackerEvent),
    Console(String),
}

impl SlimeNrfCalibrationEngine {
    #[must_use]
    pub fn new(routes: Arc<ReceiverControlRoutes>) -> Self {
        Self::from_radio(routes)
    }

    pub(crate) fn from_radio(radio: Arc<dyn Radio>) -> Self {
        Self {
            radio,
            console: None,
            quarantine: Mutex::default(),
            sessions: Mutex::default(),
        }
    }

    #[must_use]
    pub fn with_direct_console(mut self, console: Arc<dyn DirectConsole>) -> Self {
        self.console = Some(console);
        self
    }

    fn session(&self, id: u64, stop: bool) -> Result<Snapshot, Error> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = usize::try_from(id)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|index| sessions.get_mut(index))
            .ok_or_else(|| Error::InvalidArgument {
                reason: "Unknown calibration session".into(),
            })?;
        if stop || session.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            session.stop();
        }
        Ok(session.state.lock().unwrap().snapshot.clone())
    }
}

impl SensorCalibrationProvider for SlimeNrfCalibrationEngine {
    fn start_calibration(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: Target,
        kind: Kind,
    ) -> Result<Snapshot, Error> {
        if let Kind::GyroSensitivity { revolutions, .. } = kind
            && !(1..=100).contains(&revolutions)
        {
            return Err(Error::InvalidArgument {
                reason: "Revolutions must be in 1..=100".into(),
            });
        }
        let operation = match target {
            Target::Wireless { .. } => DeviceOperation::WirelessCalibration,
            Target::DirectSerial { .. } => DeviceOperation::WiredCalibration,
            Target::WifiUdp { .. } => return Err(Error::Unsupported),
        };
        let lease = coordinator.try_acquire_tracker(&target, operation)?;
        let started = Instant::now();
        let (input, cursor, receipt) = if let Target::Wireless { slot, rf_addr, .. } = target {
            let (wireless, previous, written) =
                self.dispatch_wireless(&target, slot, rf_addr, kind)?;
            (Input::Wireless(wireless), previous, written)
        } else {
            (
                Input::Direct(self.dispatch_direct(&target, kind)?),
                None,
                true,
            )
        };
        let mut sessions = self.sessions.lock().unwrap();
        let session_id = sessions.len() as u64 + 1;
        let snapshot = Snapshot {
            session_id,
            target,
            kind,
            stage: if receipt {
                Stage::Dispatched
            } else {
                Stage::Uncertain {
                    reason: "Receiver acknowledgement timed out".into(),
                }
            },
            observing: true,
            evidence: dangofbt_host_core::CalibrationEvidence {
                write_receipt: receipt,
                ..Default::default()
            },
        };
        let state = Arc::new(Mutex::new(State {
            snapshot: snapshot.clone(),
            deadline: started + EXECUTION,
            done: false,
            cursor,
        }));
        let shared = Arc::clone(&state);
        let worker = thread::Builder::new()
            .name("sensor-calibration".into())
            .spawn(move || {
                observe(&shared, input);
                let mut state = shared.lock().expect("calibration state poisoned");
                drop(lease);
                state.snapshot.observing = false;
            })
            .map_err(|error| Error::Transport {
                reason: error.to_string().into(),
            })?;
        sessions.push(Session {
            state,
            worker: Some(worker),
        });
        Ok(snapshot)
    }

    fn calibration_session(&self, session_id: u64) -> Result<Snapshot, Error> {
        self.session(session_id, false)
    }

    fn stop_observation(&self, session_id: u64) -> Result<Snapshot, Error> {
        self.session(session_id, true)
    }
}

fn observe(shared: &Mutex<State>, input: Input) {
    let next_timeout = || shared.lock().unwrap().wait_time(Instant::now());
    while let Some(timeout) = next_timeout() {
        let next = match &input {
            Input::Wireless(wireless) => wireless
                .receive(timeout)
                .map(|event| event.map(Observation::Radio)),
            Input::Direct(direct) => direct
                .receive(timeout)
                .map(|line| line.map(Observation::Console)),
        };
        let mut state = shared.lock().unwrap();
        let now = Instant::now();
        if state.wait_time(now).is_none() {
            break;
        }
        match next {
            Err(error) => state.uncertain(error.to_string()),
            Ok(None) => {}
            Ok(Some(observation)) => state.record(observation, now),
        }
    }
}
