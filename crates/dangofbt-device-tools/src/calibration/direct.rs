use std::borrow::Cow;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use dangofbt_host_core::{DeviceOperation, DeviceOperationCoordinator, SensorAxis};

use super::{Error, Kind, SlimeNrfCalibrationEngine, Stage, State, Target};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectTracker {
    pub port_id: Box<str>,
    pub port_gen: u64,
    pub identity: Box<str>,
    pub has_mag: bool,
}

pub trait DirectConsole: Send + Sync {
    fn trackers(&self) -> Vec<DirectTracker>;

    /// Lists directly attached USB trackers, surfacing OS serial discovery failures
    /// instead of silently treating them as disconnects.
    ///
    /// # Errors
    /// Returns [`Error::Transport`] when serial port enumeration fails.
    fn try_trackers(&self) -> Result<Vec<DirectTracker>, Error> {
        Ok(self.trackers())
    }

    /// Recheck the USB generation and identity at write time. Return a fresh tap on complete
    /// lines starting at this write, without queued history. Close it on disconnect.
    fn send_line(
        &self,
        tracker: &DirectTracker,
        line: &str,
    ) -> Result<mpsc::Receiver<String>, Error>;
}

pub(super) struct Direct {
    console: Arc<dyn DirectConsole>,
    tracker: DirectTracker,
    lines: mpsc::Receiver<String>,
}

impl Direct {
    pub(super) fn receive(&self, timeout: Duration) -> Result<Option<String>, Error> {
        let next = self.lines.recv_timeout(timeout);
        // Transient enumeration errors must not invalidate an active calibration session.
        if let Ok(live_trackers) = self.console.try_trackers()
            && !live_trackers.iter().any(|live| {
                live.port_id == self.tracker.port_id
                    && live.port_gen == self.tracker.port_gen
                    && live.identity == self.tracker.identity
            })
        {
            return Err(Error::TargetChanged);
        }
        match next {
            Ok(line) => Ok(Some(line)),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(Error::NotConnected),
        }
    }
}

impl SlimeNrfCalibrationEngine {
    fn open_direct(&self, target: &Target, line: &str, needs_mag: bool) -> Result<Direct, Error> {
        let Target::DirectSerial {
            port_id,
            port_gen,
            identity,
        } = target
        else {
            return Err(Error::Unsupported);
        };
        let console = self.console.as_ref().ok_or(Error::Unsupported)?;
        let trackers = console.try_trackers()?;
        let Some(tracker) = trackers
            .iter()
            .find(|tracker| tracker.port_id == *port_id)
            .cloned()
        else {
            if trackers
                .iter()
                .any(|tracker| tracker.identity.eq_ignore_ascii_case(identity))
            {
                return Err(Error::TargetChanged);
            }
            return Err(Error::NotConnected);
        };
        if tracker.port_gen != *port_gen || tracker.identity != *identity {
            return Err(Error::TargetChanged);
        }
        if needs_mag && !tracker.has_mag {
            return Err(Error::Unsupported);
        }
        if self.is_quarantined(target) {
            return Err(Error::BlockedByPolicy {
                reason: "Reconnect USB after an incomplete T-Cal dump".into(),
            });
        }
        let lines = console.send_line(&tracker, line)?;
        Ok(Direct {
            console: Arc::clone(console),
            tracker,
            lines,
        })
    }

    pub(crate) fn send_direct(&self, target: &Target, line: &str) -> Result<(), Error> {
        self.open_direct(target, line, line.starts_with("mag "))
            .map(drop)
    }

    pub(super) fn dispatch_direct(&self, target: &Target, kind: Kind) -> Result<Direct, Error> {
        self.open_direct(target, &command(kind), kind == Kind::MagnetometerManual)
    }

    #[must_use]
    pub fn is_quarantined(&self, target: &Target) -> bool {
        self.quarantine.lock().unwrap().contains(target)
    }

    /// Returns the original dump lines, with LF separators. The protocol has no request
    /// ID, so an incomplete response blocks the port until its generation changes.
    pub fn read_tcal_dump(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: &Target,
    ) -> Result<String, Error> {
        let _lease = coordinator.try_acquire_tracker(target, DeviceOperation::WiredCalibration)?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let result = match self.open_direct(target, "tcal dump", false) {
            Ok(direct) => dump(&direct, deadline),
            Err(Error::Transport { reason }) if is_serial_open_error(target, &reason) => {
                return Err(Error::Transport { reason });
            }
            Err(error @ (Error::TimedOut | Error::Transport { .. })) => Err(error),
            Err(error) => return Err(error),
        };
        if result.is_err() {
            self.quarantine.lock().unwrap().insert(target.clone());
        }
        result
    }
}

// The USB adapter reports SerialConsoleManager open, write and reader failures as Transport.
fn is_serial_open_error(target: &Target, reason: &str) -> bool {
    let Target::DirectSerial { port_id, .. } = target else {
        return false;
    };
    reason.starts_with("cannot enumerate serial ports: ")
        || reason
            .strip_prefix("cannot open ")
            .and_then(|rest| rest.strip_prefix(port_id.as_ref()))
            .is_some_and(|rest| rest.starts_with(": "))
        || matches!(
            reason
                .strip_prefix("serial port ")
                .and_then(|rest| rest.strip_prefix(port_id.as_ref())),
            Some(" is not available" | " is not open")
        )
}

fn dump(direct: &Direct, deadline: Instant) -> Result<String, Error> {
    let mut raw = String::new();
    let mut header = None;
    let mut rows = 0;
    let mut bytes = 0;
    let invalid = || Error::Transport {
        reason: "Invalid or incomplete T-Cal dump".into(),
    };
    loop {
        let timeout = deadline
            .checked_duration_since(Instant::now())
            .ok_or(Error::TimedOut)?;
        let Some(line) = direct.receive(timeout)? else {
            return Err(Error::TimedOut);
        };
        if Instant::now() >= deadline {
            return Err(Error::TimedOut);
        }
        bytes += line.len() + 1;
        if bytes > 256 * 1024 || line.len() > 4096 {
            return Err(invalid());
        }
        let text = line.trim();
        if let Some((count, end)) = header {
            if let Some(total) = text.strip_prefix(end) {
                if total.parse::<usize>() != Ok(count) || rows != count {
                    return Err(invalid());
                }
                raw.push_str(&line);
                raw.push('\n');
                return Ok(raw);
            }
            if text
                .split_once('|')
                .is_some_and(|(index, _)| index.trim().parse::<u16>().is_ok())
            {
                rows += 1;
            }
        } else if matches!(
            text,
            "No T-Cal points" | "No temperature calibration points have been collected."
        ) {
            return Ok(format!("{line}\n"));
        } else {
            let (points, end) = if let Some(n) = text
                .strip_prefix("T-Cal dump (")
                .and_then(|s| s.strip_suffix(" pts):"))
            {
                (n, "Total: ")
            } else if let Some(n) = text
                .strip_prefix("Dumping ")
                .and_then(|s| s.strip_suffix(" collected temperature calibration points:"))
            {
                (n, "End of dump. Total points printed: ")
            } else {
                continue;
            };
            let count = points
                .parse::<usize>()
                .ok()
                .filter(|n| *n <= 512)
                .ok_or_else(invalid)?;
            header = Some((count, end));
        }
        raw.push_str(&line);
        raw.push('\n');
    }
}

fn axis_name(axis: SensorAxis) -> char {
    match axis {
        SensorAxis::X => 'x',
        SensorAxis::Y => 'y',
        SensorAxis::Z => 'z',
    }
}

pub(super) fn command(kind: Kind) -> Cow<'static, str> {
    match kind {
        Kind::GyroZro => "calibrate".into(),
        Kind::Accel18Pose => "6-side".into(),
        Kind::GyroSensitivity { axis, revolutions } => {
            format!("sens auto {} {revolutions}", axis_name(axis)).into()
        }
        Kind::MagnetometerManual => "mag cal".into(),
        Kind::TcalHeated => "tcal heat start".into(),
    }
}

fn payload(line: &str) -> (&str, &str) {
    let mut line = line.trim();
    for (start, end) in [('[', ']'), ('<', '>')] {
        if line.starts_with(start)
            && let Some((_, rest)) = line.split_once(end)
        {
            line = rest.trim_start();
        }
    }
    if let Some((module, text)) = line.split_once(": ")
        && matches!(
            module,
            "cal_imu" | "cal_sens" | "imu_calibration" | "calibration" | "cal_mag" | "tcal_heated"
        )
    {
        (module, text)
    } else {
        ("", line)
    }
}

pub(super) fn observe(state: &mut State, line: &str) {
    let (module, text) = payload(line);
    let kind = state.snapshot.kind;
    let accepted = state.snapshot.evidence.tracker_accepted;
    let storage = match (kind, module) {
        (Kind::GyroSensitivity { .. }, "cal_sens") => {
            text.strip_prefix("Sensitivity calibration applied in RAM; persistence failed: ")
        }
        (Kind::GyroZro | Kind::Accel18Pose, "imu_calibration") => {
            text.strip_prefix("Calibration applied in RAM; persistence failed: ")
        }
        _ => None,
    };
    if accepted
        && (!state.terminal() || state.snapshot.evidence.applied)
        && storage.is_some_and(|code| code.parse::<i32>().is_ok_and(|n| n < 0))
    {
        state.snapshot.evidence.storage_warning = true;
        state.applied();
        return;
    }
    if state.terminal() {
        return;
    }
    if matches!(
        text,
        "Command unavailable in this firmware"
            | "Sensor calibration is already running"
            | "Accel cal unavailable"
    ) || text.starts_with("Error: Calibration request rejected: ")
        || text.starts_with("Cal rejected: ")
        || (kind == Kind::MagnetometerManual && text.starts_with("Mag cal rejected ("))
        || (kind == Kind::TcalHeated && text.starts_with("Heated T-Cal start failed ("))
    {
        state.snapshot.stage = Stage::Rejected {
            reason: text.into(),
        };
        return;
    }
    let start = match kind {
        Kind::GyroZro => matches!(
            text,
            "Calibrating main gyroscope zero rate offset"
                | "Calibrating main accelerometer and gyroscope zero rate offset"
        ),
        Kind::Accel18Pose => matches!(
            text,
            "Calibrating main accelerometer (18 orientations)"
                | "Starting accelerometer calibration (Target: 18 orientations)"
        ),
        Kind::MagnetometerManual => matches!(
            text,
            "Mag cal requested"
                | "Magnetometer calibration requested"
                | "Magnetometer calibration started (rotate tracker in all orientations)"
        ),
        Kind::TcalHeated => text.starts_with("Heated T-Cal: active=yes state="),
        Kind::GyroSensitivity { axis, revolutions } => {
            let axis = axis_name(axis).to_ascii_uppercase();
            (text.starts_with("Sens auto ")
                && text.starts_with(&format!("Sens auto {axis} ({revolutions} rev):")))
                || (text.starts_with("Gyro sensitivity auto-calibration started on ")
                    && text
                        == format!(
                            "Gyro sensitivity auto-calibration started on {axis} axis ({revolutions} rev)."
                        ))
        }
    };
    if start && !accepted {
        state.snapshot.evidence.tracker_accepted = true;
        state.snapshot.stage = Stage::Accepted;
        return;
    }
    if !accepted {
        return;
    }
    let phase = match (kind, text) {
        (Kind::GyroZro | Kind::Accel18Pose, "Rest the device on a stable surface")
        | (Kind::GyroSensitivity { .. }, "Sensitivity calibration: hold still") => 2,
        (Kind::GyroZro, "Running BMI270 component retrimming") => 3,
        (Kind::GyroZro, "Reading data")
        | (
            Kind::MagnetometerManual,
            "Magnetometer calibration started (rotate tracker in all orientations)",
        ) => 4,
        (Kind::Accel18Pose, "Calculating calibration matrix...") => 11,
        (Kind::GyroZro, "Calibration queued for next sensor frame")
        | (Kind::Accel18Pose, "Accelerometer calibration queued for next sensor frame") => 15,
        (Kind::GyroZro | Kind::Accel18Pose, failure)
            if failure == "Previous calibration unchanged"
                || failure.ends_with("; previous calibration unchanged")
                || failure == "Insufficient poses for calibration, discarding data" =>
        {
            state.snapshot.stage = Stage::Failed {
                reason: text.into(),
            };
            return;
        }
        (Kind::GyroSensitivity { axis, .. }, cue)
            if cue.starts_with("Sensitivity calibration: spin the tracker about the ") =>
        {
            if cue
                != format!(
                    "Sensitivity calibration: spin the tracker about the {} axis now",
                    axis_name(axis).to_ascii_uppercase()
                )
            {
                state.uncertain("Tracker requested another axis");
                return;
            }
            9
        }
        (Kind::GyroSensitivity { .. }, "Sensitivity calibration: recording") => 10,
        (Kind::GyroSensitivity { .. }, failure)
            if failure.starts_with("Gyro sensitivity auto-calibration failed: ") =>
        {
            state.snapshot.stage = Stage::Failed {
                reason: text.into(),
            };
            return;
        }
        (Kind::GyroSensitivity { .. }, rejection)
            if rejection.starts_with("Gyro sensitivity auto-calibration rejected: ") =>
        {
            state.snapshot.stage = Stage::Rejected {
                reason: text.into(),
            };
            return;
        }
        (Kind::GyroSensitivity { axis, .. }, result)
            if result.starts_with("Gyro sensitivity auto-calibration applied: axis ") =>
        {
            let axis = axis_name(axis).to_ascii_uppercase();
            if result
                .strip_prefix(&format!(
                    "Gyro sensitivity auto-calibration applied: axis {axis}, scale "
                ))
                .and_then(|s| s.split_once(", equivalent sens diff over "))
                .is_some_and(|(scale, _)| scale.parse::<f32>().is_ok_and(f32::is_finite))
            {
                state.applied();
            } else {
                state.uncertain("Unexpected sensitivity result");
            }
            return;
        }
        (
            Kind::TcalHeated,
            "Heated T-Cal model applied in RAM; warm persistence pending (coverage, not accuracy proof)",
        ) if module == "tcal_heated" => {
            state.applied();
            return;
        }
        (Kind::MagnetometerManual, "Finished calibration") if module == "cal_mag" => {
            state.applied();
            return;
        }
        _ => return,
    };
    state.snapshot.stage = Stage::Running { phase, detail: 0 };
}
