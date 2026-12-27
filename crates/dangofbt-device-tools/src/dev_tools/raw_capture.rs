use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host_core::device_mgmt::{DeviceOperation, DeviceOperationCoordinator};
use dangofbt_protocol::hid_cmd::{HidCmdStatus, HidCommand, TrackerSlot};
use dangofbt_slimenrf_recording::capture::format::Recorder;
use dangofbt_slimenrf_recording::capture::normalize::Normalizer;
use dangofbt_slimenrf_recording::capture::protocol::{CalibrationUpdate, ParsedReport, parse_hid};
use dangofbt_slimenrf_recording::capture::{Gyro, Sample, TrackIdentity};
use dangofbt_transport_slimenrf::{
    PairedSlotInfo, RawHidReader, RawHidTransport, ReceiverControlError, ReceiverControlRoutes,
};
use serde::Serialize;

use super::cdc::{CdcReader, RawCdcTransport};

const QUEUE_CAPACITY: usize = 2048;
const PREVIEW_POINTS: usize = 240;
const PREVIEW_HZ: f64 = 30.;
const TAIL: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy)]
pub enum RawCaptureTarget {
    Single(TrackerSlot),
    AllPaired { rate_hz: u16 },
}

impl RawCaptureTarget {
    fn commands(self) -> (HidCommand, HidCommand) {
        match self {
            Self::Single(slot) => (HidCommand::CollectStart(slot), HidCommand::CollectStop),
            Self::AllPaired { rate_hz } => (
                HidCommand::CollectBatchStart { rate_hz },
                HidCommand::CollectBatchStop,
            ),
        }
    }
}

pub trait RawCaptureControl: Send + Sync {
    fn paired(&self, serial: &str) -> Result<Vec<PairedSlotInfo>, ReceiverControlError>;
    fn command(
        &self,
        serial: &str,
        command: HidCommand,
    ) -> Result<HidCmdStatus, ReceiverControlError>;
}

impl RawCaptureControl for ReceiverControlRoutes {
    fn paired(&self, serial: &str) -> Result<Vec<PairedSlotInfo>, ReceiverControlError> {
        self.snapshot(serial)
            .map(|snapshot| snapshot.paired_trackers)
            .ok_or(ReceiverControlError::NotConnected)
    }

    fn command(
        &self,
        serial: &str,
        command: HidCommand,
    ) -> Result<HidCmdStatus, ReceiverControlError> {
        self.send_command(serial, command, Duration::from_secs(2))
            .map(|reply| reply.terminal.status)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawPreviewPoint {
    pub t_sec: f64,
    pub gyro: Gyro,
    pub accel_g: Option<[f32; 3]>,
    pub mag_gauss: Option<[f32; 3]>,
    pub raw_accel_mag_g: Option<f64>,
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawTrackPreview {
    pub slot: u8,
    pub rf_address: String,
    pub sample_count: u64,
    pub points: VecDeque<RawPreviewPoint>,
}

impl RawTrackPreview {
    fn observe(&mut self, sample: Sample, t_sec: f64) {
        self.sample_count += 1;
        if let Some(last) = self.points.back()
            && (last.t_sec * PREVIEW_HZ).floor() == (t_sec * PREVIEW_HZ).floor()
        {
            self.points.pop_back();
        }
        if self.points.len() == PREVIEW_POINTS {
            self.points.pop_front();
        }
        let accel_g = sample
            .acceleration_fresh
            .then_some(sample.acceleration_g)
            .filter(|v| v.iter().all(|x| x.is_finite()));
        self.points.push_back(RawPreviewPoint {
            t_sec,
            gyro: sample.gyro,
            accel_g,
            mag_gauss: sample.new_mag.then_some(sample.magnetic_gauss),
            raw_accel_mag_g: accel_g.map(|v| {
                v.into_iter()
                    .map(|x| f64::from(x).powi(2))
                    .sum::<f64>()
                    .sqrt()
            }),
            temp_c: sample.temperature_c,
        });
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCapturePreview {
    /// Received observations, before reordering and retransmission filtering.
    pub sample_count: u64,
    pub tracks: Vec<RawTrackPreview>,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCaptureSummary {
    pub path: PathBuf,
    pub sample_count: u64,
    pub track_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Default)]
struct Live {
    preview: Mutex<RawCapturePreview>,
    stop: AtomicBool,
    dropped: AtomicU64,
}

type Report = Result<ParsedReport, String>;

struct Feed {
    live: Arc<Live>,
    sender: mpsc::SyncSender<(Duration, Report)>,
    start: Instant,
}

impl Feed {
    fn send(&self, report: Report) {
        // Never stall USB reads on a file sync.
        if self
            .sender
            .try_send((self.start.elapsed(), report))
            .is_err()
        {
            self.live.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

enum Reader {
    Hid(RawHidReader),
    Cdc(CdcReader),
}

fn check_serial(serial: &str, actual: Option<&str>) -> Result<(), String> {
    if actual.is_some_and(|value| value.trim().eq_ignore_ascii_case(serial.trim())) {
        Ok(())
    } else {
        Err("Raw transport does not match the selected receiver serial".into())
    }
}

#[derive(Debug)]
pub struct RawCaptureSession {
    live: Arc<Live>,
    worker: Option<JoinHandle<Result<RawCaptureSummary, String>>>,
}

impl RawCaptureSession {
    pub fn start_hid<T: RawHidTransport + Send + 'static>(
        coordinator: &DeviceOperationCoordinator,
        control: Arc<dyn RawCaptureControl>,
        serial: &str,
        target: RawCaptureTarget,
        path: &Path,
        open: impl FnOnce() -> io::Result<T>,
    ) -> Result<Self, String> {
        Self::start(coordinator, control, serial, target, path, |feed| {
            let transport = open().map_err(|e| e.to_string())?;
            check_serial(serial, transport.serial_number())?;
            RawHidReader::start(transport, move |data| feed.send(parse_hid(data)))
                .map(Reader::Hid)
                .map_err(|e| e.to_string())
        })
    }

    pub fn start_cdc<T: RawCdcTransport + Send + 'static>(
        coordinator: &DeviceOperationCoordinator,
        control: Arc<dyn RawCaptureControl>,
        serial: &str,
        target: RawCaptureTarget,
        path: &Path,
        open: impl FnOnce() -> io::Result<T>,
    ) -> Result<Self, String> {
        Self::start(coordinator, control, serial, target, path, |feed| {
            let transport = open().map_err(|e| e.to_string())?;
            check_serial(serial, transport.serial_number())?;
            CdcReader::start(transport, move |report| feed.send(report))
                .map(Reader::Cdc)
                .map_err(|e| e.to_string())
        })
    }

    fn start(
        coordinator: &DeviceOperationCoordinator,
        control: Arc<dyn RawCaptureControl>,
        serial: &str,
        target: RawCaptureTarget,
        path: &Path,
        open: impl FnOnce(Feed) -> Result<Reader, String>,
    ) -> Result<Self, String> {
        if serial.trim().is_empty() {
            return Err("Missing receiver USB serial".into());
        }
        let (start, stop) = target.commands();
        start.encode(1).map_err(|e| e.to_string())?;
        let lease = coordinator
            .try_acquire_receiver(serial, DeviceOperation::RawCapture)
            .map_err(|e| e.to_string())?;
        let mut paired = control.paired(serial).map_err(|e| e.to_string())?;
        if let RawCaptureTarget::Single(slot) = target {
            paired.retain(|entry| entry.slot == slot.get());
        }
        if paired.is_empty() {
            return Err("No paired tracker matches the capture target".into());
        }
        let live = Arc::new(Live::default());
        let (sender, reports) = mpsc::sync_channel(QUEUE_CAPACITY);
        let reader = open(Feed {
            live: Arc::clone(&live),
            sender,
            start: Instant::now(),
        })?;
        let sink = Sink::create(path, serial, paired, Arc::clone(&live))?;
        let worker_live = Arc::clone(&live);
        let serial = serial.to_owned();
        let (ready, started) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("dangofbt-raw-capture".into())
            .spawn(move || {
                let _lease = lease;
                let result = sink.run(&*control, &serial, (start, stop), ready, reader, reports);
                if let Err(error) = &result {
                    worker_live.preview.lock().unwrap().error = Some(error.clone());
                }
                result
            })
            .map_err(|e| e.to_string())?;
        let session = Self {
            live,
            worker: Some(worker),
        };
        if started.recv().is_err() {
            return Err(session
                .stop()
                .err()
                .unwrap_or_else(|| "Capture ended before startup".into()));
        }
        Ok(session)
    }

    #[must_use]
    pub fn preview(&self) -> RawCapturePreview {
        self.live.preview.lock().unwrap().clone()
    }

    pub fn stop(mut self) -> Result<RawCaptureSummary, String> {
        self.live.stop.store(true, Ordering::Relaxed);
        self.worker
            .take()
            .unwrap()
            .join()
            .map_err(|_| "Raw capture worker panicked")?
    }
}

impl Drop for RawCaptureSession {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.live.stop.store(true, Ordering::Relaxed);
            let _ = worker.join();
        }
    }
}

struct Track {
    identity: TrackIdentity,
    slot: TrackerSlot,
    preview_index: usize,
    normalizer: Normalizer,
    context: BTreeMap<(u8, u8), ParsedReport>,
    thermal_count: Option<u16>,
}

impl Track {
    fn write(&mut self, recorder: &mut Recorder, sample: Option<Sample>) -> Result<(), String> {
        let mut result = Ok(());
        let mut emit = |sample| {
            if result.is_ok() {
                result = recorder.record(
                    &self.identity,
                    &ParsedReport::Sample {
                        slot: self.identity.slot,
                        sample,
                    },
                );
            }
        };
        if let Some(sample) = sample {
            self.normalizer.push(sample, emit);
        } else {
            self.normalizer.finish(&mut emit);
        }
        result
    }
}

struct Sink {
    recorder: Recorder,
    tracks: BTreeMap<u8, Track>,
    live: Arc<Live>,
}

impl Sink {
    fn create(
        path: &Path,
        serial: &str,
        paired: Vec<PairedSlotInfo>,
        live: Arc<Live>,
    ) -> Result<Self, String> {
        let mut tracks = BTreeMap::new();
        let mut recorder = Recorder::create(path, serial)?;
        for entry in paired {
            let slot = TrackerSlot::new(entry.slot).ok_or("Invalid paired tracker slot")?;
            let [a, b, c, d, e, f] = entry.rf_addr;
            let rf_address = format!("{a:02X}{b:02X}{c:02X}{d:02X}{e:02X}{f:02X}");
            let identity = TrackIdentity {
                receiver: serial.into(),
                slot: entry.slot,
                rf_address: Some(rf_address.clone()),
            };
            recorder.register_track(identity.clone())?;
            let preview_index = tracks.len();
            live.preview.lock().unwrap().tracks.push(RawTrackPreview {
                slot: entry.slot,
                rf_address,
                sample_count: 0,
                points: VecDeque::new(),
            });
            tracks.insert(
                entry.slot,
                Track {
                    identity,
                    slot,
                    preview_index,
                    normalizer: Normalizer::default(),
                    context: BTreeMap::new(),
                    thermal_count: None,
                },
            );
        }
        Ok(Self {
            recorder,
            tracks,
            live,
        })
    }

    fn warn(&mut self, message: String) -> Result<(), String> {
        {
            let preview = self.live.preview.lock().unwrap();
            if preview.warnings.len() >= 64 || preview.warnings.contains(&message) {
                return Ok(());
            }
        }
        self.recorder.warning(&message)?;
        self.live.preview.lock().unwrap().warnings.push(message);
        Ok(())
    }

    fn accept(&mut self, (time, report): (Duration, Report)) -> Result<(), String> {
        let report = match report {
            Ok(report) => report,
            Err(message) => return self.warn(message),
        };
        let slot = report.slot();
        let Some(track) = self.tracks.get_mut(&slot) else {
            return self.warn(format!("Ignored raw data from unselected slot {slot}"));
        };
        let recorder = &mut self.recorder;
        let key = match &report {
            ParsedReport::Sample { sample, .. } => {
                // Preview on arrival: a short run may fit entirely in the reorder window.
                {
                    let mut preview = self.live.preview.lock().unwrap();
                    preview.sample_count += 1;
                    preview.tracks[track.preview_index].observe(*sample, time.as_secs_f64());
                }
                return track.write(recorder, Some(*sample));
            }
            ParsedReport::Metadata { .. } => (0, 0),
            ParsedReport::Calibration { update, .. } => {
                // Import clears the thermal table when its declared size changes.
                if let CalibrationUpdate::Thermal { declared_count, .. }
                | CalibrationUpdate::ThermalChunk { declared_count, .. } = update
                    && track.thermal_count.get_or_insert(*declared_count) != declared_count
                {
                    return self.warn(format!(
                        "Ignored changed thermal table size for slot {slot}"
                    ));
                }
                match update {
                    CalibrationUpdate::Accel(_) => (1, 0),
                    CalibrationUpdate::Mag(_) => (2, 0),
                    CalibrationUpdate::Gyro { .. } => (3, 0),
                    CalibrationUpdate::Thermal { .. } => (4, 0),
                    CalibrationUpdate::ThermalChunk { index, .. } => (5, *index),
                }
            }
        };
        if let Some(previous) = track.context.get(&key) {
            if previous != &report {
                return self.warn(format!(
                    "Ignored changed capture metadata for slot {slot}, section {}",
                    key.0
                ));
            }
            return Ok(());
        }
        recorder.record(&track.identity, &report)?;
        track.context.insert(key, report);
        Ok(())
    }

    fn run(
        mut self,
        control: &dyn RawCaptureControl,
        serial: &str,
        (start, stop): (HidCommand, HidCommand),
        ready: mpsc::Sender<()>,
        mut reader: Reader,
        reports: mpsc::Receiver<(Duration, Report)>,
    ) -> Result<RawCaptureSummary, String> {
        let check = |cmd, reply| match reply {
            Ok(HidCmdStatus::Ok | HidCmdStatus::Queued) => Ok(()),
            Ok(status) => Err(format!("{cmd:?} rejected: {status:?}")),
            Err(error) => Err(format!("{cmd:?}: {error}")),
        };
        let reply = control.command(serial, start);
        // A lost reply may mean START already took effect. A Busy rejection does not.
        let timed_out = matches!(reply, Err(ReceiverControlError::Timeout));
        let mut result = check(start, reply);
        let must_stop = timed_out || result.is_ok();
        if result.is_ok() {
            let slots: Vec<_> = self.tracks.values().map(|track| track.slot).collect();
            result = slots.into_iter().try_for_each(|tracker| {
                let meta = HidCommand::CollectMeta {
                    tracker,
                    mask: 0x3f,
                    chunk: u8::MAX,
                };
                match control.command(serial, meta) {
                    Ok(HidCmdStatus::NotFound)
                        if matches!(start, HidCommand::CollectBatchStart { .. }) =>
                    {
                        self.warn(format!(
                            "Tracker in slot {} was offline during metadata collection",
                            tracker.get()
                        ))?;
                    }
                    reply => check(meta, reply)?,
                }
                // All paired trackers stream while the control route waits for each reply.
                for report in reports.try_iter().take(QUEUE_CAPACITY) {
                    self.accept(report)?;
                }
                Ok(())
            });
        }
        if result.is_ok() {
            let _ = ready.send(());
            while !self.live.stop.load(Ordering::Relaxed) {
                match reports.recv_timeout(Duration::from_millis(20)) {
                    Ok(report) => {
                        result = self.accept(report);
                        if result.is_err() {
                            break;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
            }
        }
        let stopped = if must_stop {
            let stopped = check(stop, control.command(serial, stop));
            thread::sleep(TAIL);
            stopped
        } else {
            Ok(())
        };
        let joined = match &mut reader {
            Reader::Hid(r) => r.join(),
            Reader::Cdc(r) => r.join(),
        };
        for report in reports.try_iter() {
            if result.is_ok() {
                result = self.accept(report);
            }
        }
        let dropped = self.live.dropped.load(Ordering::Relaxed);
        if dropped > 0 {
            result = result.and(self.warn(format!(
                "Raw capture queue overflow: lost {dropped} reports"
            )));
        }
        for error in [stopped, joined.map_err(|e| e.to_string())]
            .into_iter()
            .filter_map(Result::err)
        {
            result = Err(match result {
                Ok(()) => error,
                Err(previous) => format!("{previous}; {error}"),
            });
        }
        if let Err(error) = &result {
            let _ = self.warn(error.clone());
        }
        for track in self.tracks.values_mut() {
            result = result.and(track.write(&mut self.recorder, None));
        }
        let summary = self.recorder.finish()?;
        result?;
        Ok(RawCaptureSummary {
            path: summary.path,
            sample_count: summary.samples,
            track_count: self.tracks.len(),
            warnings: self.live.preview.lock().unwrap().warnings.clone(),
        })
    }
}

#[cfg(test)]
mod tests;
