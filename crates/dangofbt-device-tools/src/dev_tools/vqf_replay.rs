use dangofbt_slimenrf_recording::{
    capture::{Recording, format},
    replay::{self, GyroCalibration, ReplayOptions, ReplayParams, ReplayResult, analysis, presets},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::Read,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
};

pub const MAX_CHART_POINTS: usize = 2048;
const MAX_YAML_BYTES: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GyroMode {
    None,
    Bias,
    Thermal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VqfSettings {
    pub preset: presets::Preset,
    pub accel: bool,
    pub mag: bool,
    pub gyro_mode: GyroMode,
    pub use_mag: bool,
    pub mode_9d: bool,
    pub raw_rate_hz: Option<f32>,
    pub gyro_rate_hz: Option<f32>,
    pub accel_rate_hz: Option<f32>,
    pub mag_rate_hz: Option<f32>,
}

impl Default for VqfSettings {
    fn default() -> Self {
        Self {
            preset: presets::Preset {
                name: "Firmware baseline".into(),
                params: ReplayParams::default(),
            },
            accel: true,
            mag: true,
            gyro_mode: GyroMode::Thermal,
            use_mag: true,
            mode_9d: false,
            raw_rate_hz: None,
            gyro_rate_hz: None,
            accel_rate_hz: None,
            mag_rate_hz: None,
        }
    }
}

impl VqfSettings {
    fn options(&self) -> ReplayOptions {
        ReplayOptions {
            params: self.preset.params.clone(),
            calibrate_accel: self.accel,
            calibrate_mag: self.mag,
            gyro_calibration: match self.gyro_mode {
                GyroMode::None => GyroCalibration::None,
                GyroMode::Bias => GyroCalibration::Bias,
                GyroMode::Thermal => GyroCalibration::Thermal,
            },
            use_magnetometer: self.use_mag,
            raw_rate_hz: self.raw_rate_hz,
            gyro_rate_hz: self.gyro_rate_hz,
            accel_rate_hz: self.accel_rate_hz,
            mag_rate_hz: self.mag_rate_hz,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VqfTrack<'a> {
    pub receiver: &'a str,
    pub slot: u8,
    pub rf_address: Option<&'a str>,
    pub samples: usize,
    pub raw_rate_hz: Option<f32>,
    pub accel_rate_hz: Option<f32>,
    pub mag_rate_hz: Option<f32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VqfReplaySnapshot<'a> {
    pub generation: u64,
    pub loading: bool,
    pub computing: bool,
    pub progress_permille: usize,
    pub error: Option<&'a str>,
    pub settings: &'a VqfSettings,
    pub tracks: Vec<VqfTrack<'a>>,
    pub active_track: Option<usize>,
    pub frames: usize,
    pub segments: usize,
    pub duration_s: f64,
    pub profile: Option<&'a str>,
    pub warnings: &'a [String],
    pub effective_gyro_mode: Option<GyroMode>,
    pub effective_accel: bool,
    pub effective_mag: bool,
    pub has_9d: bool,
    pub auto_ab_error: Option<String>,
    pub exporting: bool,
    pub export_error: Option<&'a str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VqfChartPoint {
    pub frame: usize,
    pub segment: usize,
    pub time_s: f64,
    pub euler_deg: Option<[f64; 3]>,
    pub bias_deg_s: [f64; 3],
    pub temperature_c: Option<f64>,
    pub magnetic_norm_gauss: Option<f64>,
    pub heading_difference_deg: Option<f64>,
    pub linear_accel_magnitude_g: Option<f64>,
    pub rest: bool,
    pub mag_disturbed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VqfDrift {
    pub a: usize,
    pub b: usize,
    pub duration_s: f64,
    pub continuous: bool,
    pub drift6_deg: Option<f64>,
    pub drift9_deg: Option<f64>,
    pub rate6_deg_min: Option<f64>,
    pub rate9_deg_min: Option<f64>,
}

#[derive(Debug, Default)]
struct Control {
    cancel: AtomicBool,
    progress: AtomicUsize,
}

#[derive(Debug)]
struct Job<T> {
    control: Arc<Control>,
    handle: JoinHandle<Result<T, String>>,
}

impl<T: Send + 'static> Job<T> {
    fn spawn(
        name: &str,
        work: impl FnOnce(&Control) -> Result<T, String> + Send + 'static,
    ) -> Result<Self, String> {
        let control = Arc::<Control>::default();
        let worker = Arc::clone(&control);
        let handle = thread::Builder::new()
            .name(name.into())
            .spawn(move || work(&worker))
            .map_err(|e| e.to_string())?;
        Ok(Self { control, handle })
    }

    fn cancel(&self) {
        self.control.cancel.store(true, Ordering::Relaxed);
    }

    fn join(self) -> Result<T, String> {
        self.handle.join().map_err(|_| "VQF worker panicked")?
    }
}

#[derive(Debug)]
struct Processed {
    result: ReplayResult,
    summary: analysis::AnalysisSummary,
}

#[derive(Debug)]
pub struct VqfReplaySession {
    load: Option<Job<Arc<Recording>>>,
    recording: Option<Arc<Recording>>,
    active: Option<usize>,
    settings: VqfSettings,
    generation: u64,
    compute: Option<(u64, Job<Processed>)>,
    processed: Option<Processed>,
    error: Option<String>,
    export: Option<Job<()>>,
    export_error: Option<String>,
}

impl VqfReplaySession {
    pub fn open(path: &Path) -> Result<Self, String> {
        let path = path.to_owned();
        let load = Job::spawn("vqf-load", move |control| {
            format::load(&path, &control.cancel).map(Arc::new)
        })?;
        Ok(Self {
            load: Some(load),
            recording: None,
            active: None,
            settings: VqfSettings::default(),
            generation: 0,
            compute: None,
            processed: None,
            error: None,
            export: None,
            export_error: None,
        })
    }

    pub fn settings(&self) -> &VqfSettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: VqfSettings) -> Result<(), String> {
        settings.preset.params.validate()?;
        for rate in [
            settings.raw_rate_hz,
            settings.gyro_rate_hz,
            settings.accel_rate_hz,
            settings.mag_rate_hz,
        ]
        .into_iter()
        .flatten()
        {
            if !(0.1..=32_000.).contains(&rate) {
                return Err("Replay rates must be between 0.1 and 32000 Hz".into());
            }
        }
        let raw = settings.raw_rate_hz.or_else(|| {
            self.recording
                .as_ref()?
                .tracks
                .get(self.active?)?
                .metadata
                .raw_tx_hz
        });
        if let (Some(raw), Some(gyro)) = (raw, settings.gyro_rate_hz)
            && (gyro < raw || gyro / raw > 256.)
        {
            return Err("Gyro rate must be between 1 and 256 times the raw rate".into());
        }
        let changed = self.settings.options() != settings.options();
        self.settings = settings;
        if changed && self.active.is_some() {
            self.invalidate();
        }
        Ok(())
    }

    pub fn set_params(&mut self, params: ReplayParams) -> Result<(), String> {
        let mut settings = self.settings.clone();
        settings.preset = presets::Preset {
            name: "Custom".into(),
            params,
        };
        self.set_settings(settings)
    }

    pub fn merge_params(&mut self, yaml_or_json: &str) -> Result<(), String> {
        self.set_params(presets::merge_yaml(
            &self.settings.preset.params,
            yaml_or_json,
        )?)
    }

    pub fn import_yaml(&mut self, path: &Path) -> Result<(), String> {
        let metadata = path.metadata().map_err(|e| e.to_string())?;
        if !metadata.is_file() || metadata.len() > MAX_YAML_BYTES {
            return Err("Expected a regular VQF YAML file of at most 64 KiB".into());
        }
        let mut text = String::new();
        File::open(path)
            .and_then(|f| f.take(MAX_YAML_BYTES + 1).read_to_string(&mut text))
            .map_err(|e| e.to_string())?;
        self.merge_params(&text)
    }

    pub fn export_yaml(&self, path: &Path) -> Result<(), String> {
        super::write_export(
            path,
            presets::to_yaml(&self.settings.preset.params)?.as_bytes(),
        )
    }

    pub fn select_track(&mut self, index: usize) -> Result<(), String> {
        let track = self
            .recording
            .as_ref()
            .and_then(|r| r.tracks.get(index))
            .ok_or("Unknown recording track")?;
        if track.samples.is_empty() {
            return Err("Selected track contains no observations".into());
        }
        if self.active != Some(index) {
            self.active = Some(index);
            self.invalidate();
        }
        Ok(())
    }

    fn invalidate(&mut self) {
        self.generation += 1;
        self.processed = None;
        self.error = None;
        if let Some((_, job)) = &self.compute {
            job.cancel();
        } else {
            self.start_compute();
        }
    }

    fn start_compute(&mut self) {
        let (Some(recording), Some(index)) = (&self.recording, self.active) else {
            return;
        };
        let recording = Arc::clone(recording);
        let options = self.settings.options();
        match Job::spawn("vqf-replay", move |control| {
            let result = replay::process(
                recording,
                index,
                options,
                &control.cancel,
                &control.progress,
            )?;
            let summary = analysis::AnalysisSummary::new(&result, &control.cancel)?;
            Ok(Processed { result, summary })
        }) {
            Ok(job) => self.compute = Some((self.generation, job)),
            Err(error) => self.error = Some(error),
        }
    }

    fn advance(&mut self, wait: bool) {
        if let Some(load) = self.load.take_if(|job| wait || job.handle.is_finished()) {
            match load.join() {
                Ok(recording) => {
                    self.active = recording
                        .tracks
                        .iter()
                        .position(|track| !track.samples.is_empty());
                    self.recording = Some(recording);
                    if self.active.is_some() {
                        self.invalidate();
                    } else {
                        self.error = Some("Recording contains no observations".into());
                    }
                }
                Err(error) => self.error = Some(error),
            }
        }
        while let Some((generation, job)) = self
            .compute
            .take_if(|(_, job)| wait || job.handle.is_finished())
        {
            let result = job.join();
            if generation != self.generation {
                drop(result);
                self.start_compute();
            } else {
                match result {
                    Ok(processed) => self.processed = Some(processed),
                    Err(error) => self.error = Some(error),
                }
            }
        }
    }

    pub fn wait(&mut self) -> Result<(), String> {
        self.advance(true);
        self.ready().map(|_| ())
    }

    fn ready(&self) -> Result<&Processed, String> {
        self.processed.as_ref().ok_or_else(|| {
            self.error
                .clone()
                .unwrap_or_else(|| "Replay is not ready".into())
        })
    }

    /// Poll while loading or computing. Each poll starts the latest pending replay once the previous job has exited.
    pub fn snapshot(&mut self) -> VqfReplaySnapshot<'_> {
        self.advance(false);
        if self
            .export
            .as_ref()
            .is_some_and(|job| job.handle.is_finished())
        {
            self.finish_export();
        }
        let processed = self.processed.as_ref();
        let result = processed.map(|p| &p.result);
        let tracks = self
            .recording
            .iter()
            .flat_map(|r| &r.tracks)
            .map(|track| VqfTrack {
                receiver: &track.identity.receiver,
                slot: track.identity.slot,
                rf_address: track.identity.rf_address.as_deref(),
                samples: track.samples.len(),
                raw_rate_hz: track.metadata.raw_tx_hz,
                accel_rate_hz: track.metadata.accel_hz,
                mag_rate_hz: track.metadata.mag_hz,
            })
            .collect();
        VqfReplaySnapshot {
            generation: self.generation,
            loading: self.load.is_some(),
            computing: self.compute.is_some(),
            progress_permille: self
                .compute
                .as_ref()
                .filter(|(generation, _)| *generation == self.generation)
                .map_or(if processed.is_some() { 1000 } else { 0 }, |(_, job)| {
                    job.control.progress.load(Ordering::Relaxed)
                }),
            error: self.error.as_deref(),
            settings: &self.settings,
            tracks,
            active_track: self.active,
            frames: result.map_or(0, |r| r.frames.len()),
            segments: result.map_or(0, |r| r.segments.len()),
            duration_s: result
                .and_then(|r| r.frames.last())
                .map_or(0., |frame| frame.time_s),
            profile: result.map(|r| r.profile.as_str()),
            warnings: result
                .map(|r| r.warnings.as_slice())
                .or_else(|| self.recording.as_ref().map(|r| r.warnings.as_slice()))
                .unwrap_or_default(),
            effective_gyro_mode: result.map(|r| match r.options.gyro_calibration {
                GyroCalibration::None => GyroMode::None,
                GyroCalibration::Bias => GyroMode::Bias,
                GyroCalibration::Thermal => GyroMode::Thermal,
            }),
            effective_accel: result.is_some_and(|r| r.options.calibrate_accel),
            effective_mag: result.is_some_and(|r| r.options.calibrate_mag),
            has_9d: processed.is_some_and(|p| p.summary.has_9d),
            auto_ab_error: processed
                .and_then(|p| p.summary.auto_references.err())
                .map(|e| e.to_string()),
            exporting: self.export.is_some(),
            export_error: self.export_error.as_deref(),
        }
    }

    pub fn auto_ab(&self) -> Result<VqfDrift, String> {
        let pair = self
            .ready()?
            .summary
            .auto_references
            .map_err(|e| e.to_string())?;
        self.interval(pair.a, pair.b)
    }

    pub fn interval(&self, a: usize, b: usize) -> Result<VqfDrift, String> {
        let result = &self.ready()?.result;
        if a.max(b) >= result.frames.len() {
            return Err("Reference frame outside replay".into());
        }
        let interval = analysis::reference_metrics(result, Some(a), Some(b))
            .interval
            .ok_or("Invalid reference interval")?;
        Ok(VqfDrift {
            a,
            b,
            duration_s: interval.duration_s,
            continuous: interval.continuous,
            drift6_deg: interval.drift6_deg,
            drift9_deg: interval.drift9_deg,
            rate6_deg_min: interval.rate6_deg_min,
            rate9_deg_min: interval.rate9_deg_min,
        })
    }

    pub fn chart(&self, max_points: usize) -> Result<Vec<VqfChartPoint>, String> {
        let frames = &self.ready()?.result.frames;
        let count = max_points.min(MAX_CHART_POINTS).min(frames.len());
        Ok((0..count)
            .map(|i| {
                let index = (i as u64 * (frames.len() - 1) as u64
                    / count.saturating_sub(1).max(1) as u64) as usize;
                let frame = &frames[index];
                let d = analysis::frame_diagnostics(frame);
                VqfChartPoint {
                    frame: index,
                    segment: frame.segment,
                    time_s: frame.time_s,
                    euler_deg: if self.settings.mode_9d {
                        d.euler9_deg
                    } else {
                        Some(d.euler6_deg)
                    },
                    bias_deg_s: d.bias_deg_s,
                    temperature_c: d.temperature_c,
                    magnetic_norm_gauss: d.magnetic_norm_gauss,
                    heading_difference_deg: d.heading_difference_deg,
                    linear_accel_magnitude_g: d.linear_accel_magnitude_g,
                    rest: frame.rest,
                    mag_disturbed: frame.mag_disturbed,
                }
            })
            .collect())
    }

    pub fn export_csv_zip(&mut self, path: &Path) -> Result<(), String> {
        if self.export.is_some() {
            return Err("CSV export already in progress".into());
        }
        let recording = Arc::clone(self.recording.as_ref().ok_or("No recording loaded")?);
        let path = path.to_owned();
        self.export = Some(Job::spawn("vqf-export", move |control| {
            format::export_csv_zip(&recording, &path, &control.cancel)
        })?);
        self.export_error = None;
        Ok(())
    }

    pub fn cancel_export(&self) {
        if let Some(job) = &self.export {
            job.cancel();
        }
    }

    fn finish_export(&mut self) {
        if let Some(job) = self.export.take() {
            self.export_error = job.join().err();
        }
    }

    pub fn wait_export(&mut self) -> Result<(), String> {
        self.finish_export();
        self.export_error.clone().map_or(Ok(()), Err)
    }

    pub fn shutdown(self) {
        drop(self);
    }
}

impl Drop for VqfReplaySession {
    fn drop(&mut self) {
        self.cancel_export();
        if let Some(job) = self.load.take() {
            job.cancel();
            let _ = job.join();
        }
        if let Some((_, job)) = self.compute.take() {
            job.cancel();
            let _ = job.join();
        }
        self.finish_export();
    }
}

#[cfg(test)]
mod tests;
