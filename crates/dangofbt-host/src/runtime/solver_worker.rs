use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{
    ActiveStatus, CommandError, JobId, MonoTime, PoseFrame, ProfileEpoch, Revision,
    SkeletonProportions, TrackerCalibrationEvent, TrackerCalibrationKind,
    TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
    TrackerIdentity, TrackerKey, TrackerPowerPhase, TrackerRestDetail, TrackerRestState,
    TrackerStatus,
};
use dangofbt_engine::{
    AsyncOutcome, EngineEffect, EngineSink, OverviewCadence, PosePool, SealedAdvance,
    SessionHandoff, StampedWorldInput, TrackingCore, WorldInput,
};
use dangofbt_solver::{
    AutoBoneFailure, AutoBoneOptions, AutoBoneRecording, AutoBoneResult, run_autobone,
};
use dangofbt_state::{OverviewSnapshot, PersistentSnapshot, ResetFeedbackKind, TrackerSummary};

use super::control::{ADMISSION_CAPACITY, AutoBoneWorkerMsg, Control, EngineShared};
use super::saver::{SaveJob, SaveSender};
use super::subscriptions::{TelemetrySample, TelemetryTopic, TrackerRadioSample};
use super::types::{HostResult, Reply};
use crate::bridges;
use crate::recording::capture::{Boundary, Capture, Observation};
use crate::server_logs::ServerLogBuffer;

pub(super) const SESSION_HANDOFF_FILE: &str = "session_handoff.json";
const TRACKER_RADIO_INTERVAL: Duration = Duration::from_millis(500);
static NEXT_HANDOFF_TEMP: AtomicU64 = AtomicU64::new(1);

#[cfg(windows)]
#[link(name = "winmm")]
#[allow(unsafe_code, reason = "Windows multimedia timer resolution FFI")]
unsafe extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
    fn timeEndPeriod(period: u32) -> u32;
}

#[cfg(windows)]
struct WindowsTimerPeriodGuard(bool);

#[cfg(windows)]
impl WindowsTimerPeriodGuard {
    #[allow(unsafe_code, reason = "request 1 ms Windows timer resolution")]
    fn new() -> Self {
        // SAFETY: timeBeginPeriod accepts a timer period in milliseconds and takes no pointers.
        Self(unsafe { timeBeginPeriod(1) } == 0)
    }
}

#[cfg(windows)]
impl Drop for WindowsTimerPeriodGuard {
    #[allow(unsafe_code, reason = "release the requested Windows timer resolution")]
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: a successful timeBeginPeriod(1) is balanced by this call.
            unsafe { timeEndPeriod(1) };
        }
    }
}

pub(super) fn unix_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn write_session_handoff(config_dir: &Path, handoff: &SessionHandoff, logs: &ServerLogBuffer) {
    if let Err(err) = fs::create_dir_all(config_dir) {
        logs.warn(
            "host",
            format!(
                "Failed to create config dir {} for session handoff: {err}",
                config_dir.display()
            ),
        );
        return;
    }
    let path = config_dir.join(SESSION_HANDOFF_FILE);
    let bytes = handoff.to_json();
    let serial = NEXT_HANDOFF_TEMP.fetch_add(1, Ordering::Relaxed);
    let temp = config_dir.join(format!(
        "{SESSION_HANDOFF_FILE}.tmp-{}-{serial}",
        std::process::id()
    ));
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .and_then(|mut file| {
            file.write_all(bytes.as_bytes())?;
            file.sync_all()
        });
    if let Err(err) = written.and_then(|()| fs::rename(&temp, &path)) {
        logs.warn("host", format!("Failed to write {}: {err}", path.display()));
        let _ = fs::remove_file(&temp);
    }
}

fn remove_session_handoff(config_dir: &Path, logs: &ServerLogBuffer) {
    let path = config_dir.join(SESSION_HANDOFF_FILE);
    if let Err(err) = fs::remove_file(&path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        logs.warn(
            "host",
            format!("Failed to remove {}: {err}", path.display()),
        );
    }
}

pub(super) struct SolverSink {
    pub(super) capture: Capture,
    pub(super) restart_game_pose: bool,
    pub(super) inner: Arc<EngineShared>,
    pub(super) pose: PosePool,
    pub(super) saves: Option<SaveSender>,
    pub(super) forget_wifi: Sender<Box<str>>,
    pub(super) bridge_changed: SyncSender<()>,
    pub(super) bvh: bridges::RecordingSink,
    pub(super) pending_replies: Vec<(NonZeroU64, Reply)>,
}

impl SolverSink {
    fn flush_replies(&mut self) {
        if self.pending_replies.is_empty() {
            return;
        }
        let mut tickets = self.inner.tickets.lock().expect("ticket lock poisoned");
        for (ticket_id, result) in self.pending_replies.drain(..) {
            if let Some(sender) = tickets.remove(&ticket_id) {
                let _ = sender.send(result);
            }
        }
    }

    fn sync_persisted(&self, snapshot: PersistentSnapshot) {
        let mut access = self
            .inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        access.persisted = snapshot;
        self.inner
            .control
            .persisted_gen
            .fetch_add(1, Ordering::Release);
        let now = Instant::now();
        self.inner
            .control
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|id, _| !access.allows(id, now));
        self.inner
            .control
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .retain(|id| !access.allows(id, now));
        drop(access);
        let _ = self.bridge_changed.try_send(());
    }

    fn send_save_job(&mut self, ticket_id: NonZeroU64, job: SaveJob) {
        if !self
            .saves
            .as_ref()
            .is_some_and(|saves| saves.send(job).is_ok())
        {
            self.on_effect(EngineEffect::CommandReply {
                ticket_id,
                result: Err(CommandError::ShuttingDown),
            });
        }
    }

    fn forget_wifi_device(&self, mac_or_host: Box<str>) {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .until
            .retain(|id, _| !id.eq_ignore_ascii_case(&mac_or_host));
        let _ = self.forget_wifi.send(mac_or_host);
    }

    fn start_autobone_job(
        &self,
        job: JobId,
        epoch: ProfileEpoch,
        recording: Box<AutoBoneRecording>,
        options: AutoBoneOptions,
    ) {
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut active = self
                .inner
                .autobone_active
                .lock()
                .expect("autobone active lock poisoned");
            if let Some((_, prev_cancel)) = active.take() {
                prev_cancel.store(true, Ordering::Release);
            }
            *active = Some((job, Arc::clone(&cancel)));
        }
        let sent = {
            let tx_guard = self
                .inner
                .autobone_tx
                .lock()
                .expect("autobone tx lock poisoned");
            tx_guard.as_ref().is_some_and(|tx| {
                tx.send(AutoBoneWorkerMsg::Run {
                    job,
                    epoch,
                    recording,
                    options,
                    cancel,
                })
                .is_ok()
            })
        };
        if !sent {
            let _ = self.inner.control.try_admit(WorldInput::AsyncCompleted(
                AsyncOutcome::AutoBoneFinished {
                    job,
                    epoch,
                    result: Err(AutoBoneFailure::WorkerFailed),
                },
            ));
        }
    }

    fn cancel_autobone_job(&self, job: JobId) {
        let active = self
            .inner
            .autobone_active
            .lock()
            .expect("autobone active lock poisoned");
        if let Some((active_job, cancel)) = active.as_ref()
            && *active_job == job
        {
            cancel.store(true, Ordering::Release);
        }
    }
}

impl EngineSink for SolverSink {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.pose.publish(frame);
        self.capture
            .observe(|| Some(Observation::Solved(frame.solved_at.0)));
        self.inner.control.wake_desktop_ipc_for_pose();
    }

    fn on_pose_solved_with_fallback(
        &mut self,
        frame: &PoseFrame,
        fallback: &dangofbt_domain::FallbackFrameMeta,
    ) {
        if self.restart_game_pose && !fallback.tracking_paused {
            // A slow output may skip every paused frame. Restart at the first new pose.
            self.inner.vrc_osc.with_game(|game, _| {
                game.invalidate_pose();
                self.pose.publish_with_fallback(frame, fallback);
            });
        } else {
            self.pose.publish_with_fallback(frame, fallback);
        }
        self.restart_game_pose = fallback.tracking_paused;
        self.capture
            .observe(|| Some(Observation::Solved(frame.solved_at.0)));
        self.inner.control.wake_desktop_ipc_for_pose();
    }

    fn on_reset(&mut self, at: MonoTime, kind: ResetFeedbackKind) {
        self.restart_game_pose = true;
        self.capture.observe(|| Some(Observation::reset(at, kind)));
    }

    fn on_bvh_start(
        &mut self,
        path: &Path,
        proportions: SkeletonProportions,
    ) -> Result<(), &'static str> {
        let result = self
            .bvh
            .start(path.to_path_buf(), proportions)
            .map(|_| ())
            .map_err(|err| {
                self.inner
                    .logs
                    .error("bvh", format!("Failed to start BVH recording: {err}"));
                "failed to open BVH output file"
            });
        self.capture
            .observe(|| Some(Observation::BvhStart(result.is_ok())));
        result
    }

    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.frame(frame);
    }

    fn on_tracker_imu(&mut self, sample: dangofbt_engine::TrackerImuSample) {
        let t_ms = sample.captured_at.0.as_duration().as_secs_f64() * 1_000.0;
        self.inner.push_telemetry(
            TelemetryTopic::TrackerImu(sample.key),
            TelemetrySample::Imu {
                t_ms,
                accel: sample.raw_accel_mps2.unwrap_or([0.0; 3]),
                euler_deg: sample
                    .adjusted_rotation_deg
                    .or(sample.raw_rotation_deg)
                    .unwrap_or([0.0; 3]),
                raw_accel: sample.raw_accel_mps2,
                linear_accel: sample.linear_accel_mps2,
                raw_rotation_deg: sample.raw_rotation_deg,
                adjusted_rotation_deg: sample.adjusted_rotation_deg,
            },
        );
    }

    fn on_effect(&mut self, effect: EngineEffect) {
        self.capture.observe(|| Observation::effect(&effect));
        match effect {
            EngineEffect::CommandReply { ticket_id, result } => {
                self.pending_replies.push((ticket_id, result));
            }
            EngineEffect::ScheduleSave { snapshot, .. } => {
                self.sync_persisted(snapshot.clone());
                if let Some(saves) = &self.saves {
                    let _ = saves.send(SaveJob::Snapshot(snapshot));
                }
            }
            EngineEffect::PersistentSynced { snapshot } => {
                self.sync_persisted(*snapshot);
            }
            EngineEffect::EditProfile { ticket_id, op } => {
                self.send_save_job(ticket_id, SaveJob::EditProfile { ticket_id, op });
            }
            EngineEffect::ImportConfig {
                ticket_id,
                snapshot,
                extra_settings_profiles,
                extra_user_profiles,
            } => {
                self.send_save_job(
                    ticket_id,
                    SaveJob::ImportConfig {
                        ticket_id,
                        snapshot,
                        extra_settings_profiles,
                        extra_user_profiles,
                    },
                );
            }
            EngineEffect::WifiDeviceForgotten { mac_or_host } => {
                self.forget_wifi_device(mac_or_host);
            }
            EngineEffect::TopologyChanged(topology) => self
                .inner
                .topology
                .lock()
                .expect("topology lock poisoned")
                .publish(topology),
            EngineEffect::BvhRecordingStarted { .. } => {}
            EngineEffect::BvhRecordingStopped => self.bvh.stop(),
            EngineEffect::TrackerFirmwareEvent { key, event } => {
                let label = {
                    let overview = self.inner.overview.lock().expect("overview lock poisoned");
                    overview
                        .1
                        .trackers
                        .iter()
                        .find(|row| row.key == key)
                        .map_or_else(
                            || format!("Tracker #{}", key.slot + 1),
                            format_tracker_label,
                        )
                };
                log_tracker_firmware_event(&self.inner.logs, &label, event);
            }
            EngineEffect::StartAutoBoneJob {
                job,
                epoch,
                recording,
                options,
            } => {
                self.start_autobone_job(job, epoch, recording, options);
            }
            EngineEffect::CancelAutoBoneJob { job } => {
                self.cancel_autobone_job(job);
            }
            _ => {}
        }
    }
}

struct SolverExit(Arc<EngineShared>);

impl Drop for SolverExit {
    fn drop(&mut self) {
        let control = &self.0.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        state.solver_running = false;
        self.0.tickets.lock().expect("ticket lock poisoned").clear();
        control.capacity.notify_all();
    }
}

fn format_tracker_label(row: &TrackerSummary) -> String {
    match &row.identity {
        TrackerIdentity::Persistent(id) => id.to_string(),
        TrackerIdentity::Ephemeral { name, .. } => name.to_string(),
    }
}

fn calibration_phase_name(phase: u8) -> &'static str {
    match phase {
        0 => "none",
        1 => "identify",
        2 => "wait_still",
        3 => "sensor_retrim",
        4 => "collect",
        5 => "wait_pose",
        6 => "capture_pose",
        7 => "pose_done",
        8 => "retry",
        9 => "wait_rotation",
        10 => "record_rotation",
        11 => "fit",
        12 => "freeze",
        13 => "validate",
        14 => "probation",
        15 => "apply_pending",
        16 => "applied",
        17 => "confirm",
        18 => "storage",
        19 => "coverage",
        _ => "other",
    }
}

fn calibration_reason_name(detail: u8) -> &'static str {
    match detail {
        0 => "none",
        1 => "busy",
        2 => "unsupported",
        3 => "invalid_argument",
        4 => "sensor_unavailable",
        5 => "motion",
        6 => "sample_timeout",
        7 => "insufficient_samples",
        8 => "pose_timeout",
        9 => "fit_error",
        10 => "invalid_model",
        11 => "quality",
        12 => "no_benefit",
        13 => "environment_only",
        14 => "disabled",
        15 => "replaced",
        16 => "power_down",
        17 => "reset",
        18 => "storage_error",
        19 => "candidate_rejected",
        20 => "no_tcal_coverage",
        21 => "start_timeout",
        22 => "record_timeout",
        23 => "temperature",
        24 => "radial",
        25 => "dip",
        26 => "coverage",
        27 => "expired",
        28 => "invalid_sample",
        29 => "overflow",
        30 => "transport_silence",
        31 => "session_changed",
        32 => "partial",
        _ => "other",
    }
}

fn log_tracker_firmware_event(logs: &ServerLogBuffer, label: &str, event: TrackerFirmwareEvent) {
    let origin_tag = match event.source {
        TrackerEventSource::Tracker => "",
        TrackerEventSource::Receiver => " (receiver)",
    };
    match event.kind {
        TrackerFirmwareEventKind::Power(phase) => {
            let (warn, text) = match phase {
                TrackerPowerPhase::WillWom { forced: true } => (false, "will_wom (forced)"),
                TrackerPowerPhase::WillWom { forced: false } => (false, "will_wom"),
                TrackerPowerPhase::WillShutdown => (false, "will_shutdown"),
                TrackerPowerPhase::Boot => (false, "boot"),
                TrackerPowerPhase::Wake => (false, "wake"),
                TrackerPowerPhase::WillReboot => (false, "will_reboot"),
                TrackerPowerPhase::WomCancelled { forced: true } => {
                    (false, "wom_cancelled (forced)")
                }
                TrackerPowerPhase::WomCancelled { forced: false } => (false, "wom_cancelled"),
                TrackerPowerPhase::WatchdogReset => (true, "watchdog_reset"),
            };
            let msg = format!("Tracker {label} power: {text}{origin_tag}");
            if warn {
                logs.warn("tracker", msg);
            } else {
                logs.info("tracker", msg);
            }
        }
        TrackerFirmwareEventKind::TrackerRest { state, detail } => {
            let state_str = match state {
                TrackerRestState::NotRest => "moving",
                TrackerRestState::Rest => "rest",
                TrackerRestState::Unknown => "unknown",
            };
            let detail_str = match detail {
                TrackerRestDetail::Observed => "observed",
                TrackerRestDetail::Reset => "reset",
                TrackerRestDetail::Suspended => "suspended",
                TrackerRestDetail::NoFreshFrame => "no_fresh_frame",
                TrackerRestDetail::Initializing => "initializing",
            };
            logs.debug(
                "tracker",
                format!("Tracker {label} tracker_rest: {state_str} ({detail_str}){origin_tag}"),
            );
        }
        TrackerFirmwareEventKind::FusionRest { .. } => {}
        TrackerFirmwareEventKind::Calibration {
            kind,
            auto_origin,
            event: cal_event,
            outcome,
            operation_id,
            phase,
            detail,
        } => {
            let kind_str = match kind {
                TrackerCalibrationKind::ImuZro => "imu_zro",
                TrackerCalibrationKind::AccelPoses => "accel_poses",
                TrackerCalibrationKind::MagManual => "mag_manual",
                TrackerCalibrationKind::MagOnline => "mag_online",
                TrackerCalibrationKind::GyroSens => "gyro_sens",
                TrackerCalibrationKind::TcalBoot => "tcal_boot",
                TrackerCalibrationKind::TcalRuntime => "tcal_runtime",
            };
            let event_str = match cal_event {
                TrackerCalibrationEvent::Accepted => "accepted",
                TrackerCalibrationEvent::Begin => "begin",
                TrackerCalibrationEvent::Step => "step",
                TrackerCalibrationEvent::End => "end",
                TrackerCalibrationEvent::Rejected => "rejected",
            };
            let outcome_str = match outcome {
                TrackerCalibrationOutcome::None => "none",
                TrackerCalibrationOutcome::Success => "success",
                TrackerCalibrationOutcome::Failed => "failed",
                TrackerCalibrationOutcome::Cancelled => "cancelled",
                TrackerCalibrationOutcome::Skipped => "skipped",
                TrackerCalibrationOutcome::Unknown => "unknown",
            };
            let trigger = if auto_origin { "auto" } else { "manual" };
            let phase_str = calibration_phase_name(phase);
            let reason_suffix = if detail != 0 {
                format!(" reason={}", calibration_reason_name(detail))
            } else {
                String::new()
            };
            let msg = format!(
                "Tracker {label} calibration: {kind_str} ({trigger}) op={operation_id} {event_str} phase={phase_str} outcome={outcome_str}{reason_suffix}{origin_tag}"
            );
            if cal_event == TrackerCalibrationEvent::Rejected
                || outcome == TrackerCalibrationOutcome::Failed
            {
                logs.warn("tracker", msg);
            } else if cal_event == TrackerCalibrationEvent::Step {
                logs.debug("tracker", msg);
            } else {
                logs.info("tracker", msg);
            }
        }
        TrackerFirmwareEventKind::ButtonClickGroup { count } => {
            logs.info(
                "tracker",
                format!("Tracker {label} button: {count} click(s){origin_tag}"),
            );
        }
    }
}

fn log_overview_lifecycle(
    logs: &ServerLogBuffer,
    prev_trackers: &mut BTreeMap<TrackerKey, TrackerStatus>,
    last_reset_seq: &mut Option<u64>,
    last_settings_profile: &mut Box<str>,
    last_user_profile: &mut Box<str>,
    snapshot: &OverviewSnapshot,
) {
    prev_trackers.retain(|k, _| snapshot.trackers.iter().any(|r| r.key == *k));
    for row in &snapshot.trackers {
        let old = prev_trackers.insert(row.key, row.status);
        match (old, row.status) {
            (
                None
                | Some(
                    TrackerStatus::Disconnected
                    | TrackerStatus::Error
                    | TrackerStatus::Busy
                    | TrackerStatus::Occluded,
                ),
                TrackerStatus::Active(ActiveStatus::Ok),
            ) => {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} active"));
            }
            (
                Some(TrackerStatus::Active(ActiveStatus::Sleeping)),
                TrackerStatus::Active(ActiveStatus::Ok),
            ) => {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} woke up"));
            }
            (Some(old_status), TrackerStatus::Active(ActiveStatus::Sleeping))
                if old_status != TrackerStatus::Active(ActiveStatus::Sleeping) =>
            {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} entered sleep (WOM)"));
            }
            (Some(old_status), TrackerStatus::Active(ActiveStatus::TimedOut))
                if old_status != TrackerStatus::Active(ActiveStatus::TimedOut) =>
            {
                let label = format_tracker_label(row);
                logs.warn("tracker", format!("Tracker {label} timed out"));
            }
            (Some(TrackerStatus::Active(_)), TrackerStatus::Disconnected) => {
                let label = format_tracker_label(row);
                logs.info("tracker", format!("Tracker {label} disconnected"));
            }
            (Some(old_status), TrackerStatus::Error) if old_status != TrackerStatus::Error => {
                let label = format_tracker_label(row);
                logs.warn("tracker", format!("Tracker {label} entered error state"));
            }
            _ => {}
        }
    }

    if let Some(reset) = snapshot.last_reset
        && Some(reset.seq) != *last_reset_seq
    {
        *last_reset_seq = Some(reset.seq);
        let kind_label = match reset.kind {
            ResetFeedbackKind::Full => "full",
            ResetFeedbackKind::Yaw => "yaw",
            ResetFeedbackKind::Mounting => "mounting",
        };
        logs.info("reset", format!("Applied {kind_label} reset"));
    }

    if &snapshot.active_settings_profile != last_settings_profile {
        *last_settings_profile = snapshot.active_settings_profile.clone();
        logs.info(
            "config",
            format!(
                "Switched settings profile to '{}'",
                snapshot.active_settings_profile
            ),
        );
    }
    if &snapshot.active_user_profile != last_user_profile {
        *last_user_profile = snapshot.active_user_profile.clone();
        logs.info(
            "config",
            format!(
                "Switched user profile to '{}'",
                snapshot.active_user_profile
            ),
        );
    }
}

pub(super) fn run_autobone_job_safely(
    work: impl FnOnce() -> Result<AutoBoneResult, AutoBoneFailure>,
) -> Result<Box<AutoBoneResult>, AutoBoneFailure> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
        Ok(Ok(res)) => Ok(Box::new(res)),
        Ok(Err(err)) => Err(err),
        Err(_) => Err(AutoBoneFailure::WorkerFailed),
    }
}

pub(super) fn run_autobone_worker(
    rx: Receiver<AutoBoneWorkerMsg>,
    control: Arc<Control>,
) -> HostResult<()> {
    while let Ok(msg) = rx.recv() {
        match msg {
            AutoBoneWorkerMsg::Shutdown => break,
            AutoBoneWorkerMsg::Run {
                job,
                epoch,
                recording,
                options,
                cancel,
            } => {
                let result = run_autobone_job_safely(|| {
                    run_autobone(&recording, options, &cancel, &mut |progress| {
                        let _ = control.try_admit(WorldInput::AsyncCompleted(
                            AsyncOutcome::AutoBoneProgress { job, progress },
                        ));
                    })
                });
                if control
                    .admit(
                        WorldInput::AsyncCompleted(AsyncOutcome::AutoBoneFinished {
                            job,
                            epoch,
                            result,
                        }),
                        false,
                    )
                    .is_err()
                {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn seal_solver_batch(
    core: &TrackingCore,
    control: &Control,
    saver_drained: bool,
    wake_at: MonoTime,
    events: &mut Vec<StampedWorldInput>,
) -> (MonoTime, bool, bool, Boundary) {
    let mut state = control.admission.lock().expect("admission lock poisoned");
    while !state.pending
        && !state.capture.pending()
        && (!control.is_stopping() || (saver_drained && state.saver_running))
        && let Some(delay) = wake_at
            .checked_since(control.now())
            .filter(|delay| !delay.is_zero())
    {
        #[cfg(windows)]
        {
            state = control.ready.wait(&control.admission, state, delay);
        }
        #[cfg(not(windows))]
        {
            (state, _) = control
                .ready
                .wait_timeout(state, delay)
                .expect("admission lock poisoned");
        }
    }
    let raw_horizon = control.now().max(state.last_stamp);
    let horizon = if state.pending {
        raw_horizon
    } else {
        core.snap_timer_horizon(raw_horizon).max(state.last_stamp)
    };
    state.ring.seal_into(horizon, events);
    if std::mem::take(&mut state.pending) && state.waiting_capacity > 0 {
        control.capacity.notify_all();
    }
    (
        horizon,
        control.is_stopping(),
        state.saver_running,
        state.capture.seal(),
    )
}

fn sync_solver_snapshots(
    core: &TrackingCore,
    inner: &EngineShared,
    last_cal_rev: &mut u64,
    last_health_rev: &mut u64,
) {
    let cal_rev = core.calibration_status_revision();
    if cal_rev != *last_cal_rev {
        *last_cal_rev = cal_rev;
        let calibration = core.calibration_status();
        let mut slot = inner
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned");
        if *slot != calibration {
            let previous = std::mem::replace(&mut *slot, calibration);
            let phase = slot.autobone.phase;
            let failure = slot.autobone.failure;
            let job = slot.autobone.job_id;
            let height = slot.height_status;
            drop(slot);
            if previous.autobone.phase != phase {
                if let Some(rec) = previous.autobone.recording {
                    inner.logs.info("calibration", format!(
                        "AutoBone: {:.1}s, {} synced frames, headset travel {:.1} cm, smaller knee range {:.1}°",
                        rec.elapsed_secs, rec.usable_frames, rec.hmd_excursion_m * 100.0, rec.knee_excursion_deg,
                    ));
                }
                if let Some(reason) = failure {
                    inner.logs.warn(
                        "calibration",
                        format!("AutoBone {job:?} failed: {reason:?}"),
                    );
                } else {
                    inner
                        .logs
                        .info("calibration", format!("AutoBone {job:?}: {phase:?}"));
                }
            }
            if height != previous.height_status {
                use dangofbt_solver::HeightCalibrationStatus as Height;
                if height == Height::ErrorTimeout
                    && matches!(
                        previous.height_status,
                        Height::RecordingFloor | Height::WaitingForControllerPitch
                    )
                {
                    inner.logs.warn(
                        "calibration",
                        format!(
                            "Height measurement: {height:?} during {:?}; {}",
                            previous.height_status,
                            core.height_contact_diagnostics()
                        ),
                    );
                } else {
                    inner
                        .logs
                        .info("calibration", format!("Height measurement: {height:?}"));
                }
            }
            if let Some(observer) = inner.calibration_observer.get() {
                observer.unpark();
            }
        }
    }
    let health_rev = core.connection_health_revision();
    if health_rev != *last_health_rev {
        *last_health_rev = health_rev;
        let health = core.connection_health();
        *inner
            .connection_health
            .lock()
            .expect("connection health lock poisoned") = health;
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct RadioPushState {
    connected: bool,
    total_packets_received: u64,
    total_packets_lost: u64,
}

fn push_tracker_radio_samples(
    core: &TrackingCore,
    inner: &EngineShared,
    horizon: MonoTime,
    radio_due: &mut MonoTime,
    radio_states: &mut BTreeMap<TrackerKey, RadioPushState>,
) -> bool {
    let snapshots = core.tracker_radio_snapshots();
    let ts_ms = u64::try_from(horizon.as_duration().as_millis()).unwrap_or(u64::MAX);
    let periodic_due = horizon >= *radio_due;
    let mut any_connected = false;

    radio_states.retain(|&key, _| snapshots.iter().any(|snap| snap.key == key));

    for snap in snapshots {
        let entry = radio_states.entry(snap.key).or_default();
        if snap.connected {
            any_connected = true;
            if periodic_due || !entry.connected {
                inner.push_tracker_radio(
                    snap.key,
                    TrackerRadioSample {
                        timestamp_ms: ts_ms,
                        rssi_dbm: snap.rssi_dbm,
                        loss_pct: snap.loss_pct,
                        total_packets_received: snap.total_packets_received,
                        total_packets_lost: snap.total_packets_lost,
                    },
                );
            }
            entry.connected = true;
            entry.total_packets_received = snap.total_packets_received;
            entry.total_packets_lost = snap.total_packets_lost;
        } else {
            if entry.connected {
                inner.push_tracker_radio(
                    snap.key,
                    TrackerRadioSample {
                        timestamp_ms: ts_ms,
                        rssi_dbm: None,
                        loss_pct: None,
                        total_packets_received: snap.total_packets_received,
                        total_packets_lost: snap.total_packets_lost,
                    },
                );
            }
            entry.connected = false;
            entry.total_packets_received = snap.total_packets_received;
            entry.total_packets_lost = snap.total_packets_lost;
        }
    }

    if periodic_due {
        *radio_due = MonoTime::from_elapsed(horizon.as_duration() + TRACKER_RADIO_INTERVAL);
    }
    any_connected
}

pub(super) fn run_solver(mut core: TrackingCore, mut sink: SolverSink) -> HostResult<()> {
    #[cfg(windows)]
    let _timer_period = WindowsTimerPeriodGuard::new();
    let _exit = SolverExit(Arc::clone(&sink.inner));
    let inner = Arc::clone(&sink.inner);
    let control = &inner.control;
    let mut events = Vec::with_capacity(ADMISSION_CAPACITY);
    let mut wake_at = MonoTime::ZERO;
    let mut overview_due = MonoTime::ZERO;
    let mut radio_due = MonoTime::ZERO;
    let mut radio_states: BTreeMap<TrackerKey, RadioPushState> = BTreeMap::new();
    let mut last_core_revision = core.overview_revision();
    let mut published_revision = last_core_revision;
    let mut last_urgent_revision = core.urgent_overview_revision();
    let mut last_cal_rev = core.calibration_status_revision();
    let mut last_health_rev = core.connection_health_revision();
    let mut last_handoff_rev = core.session_handoff_revision();
    let mut last_profile_generation = control.persisted_gen();
    let mut last_keep_output = core.keep_output_on_exit_enabled();
    let (
        mut prev_trackers,
        mut last_reset_seq,
        mut last_settings_profile,
        mut last_user_profile,
        mut host_checklist_pending,
    ) = {
        let initial = inner.overview.lock().expect("overview lock poisoned");
        let trackers = initial
            .1
            .trackers
            .iter()
            .map(|row| (row.key, row.status))
            .collect::<BTreeMap<_, _>>();
        (
            trackers,
            initial.1.last_reset.map(|r| r.seq),
            initial.1.active_settings_profile.clone(),
            initial.1.active_user_profile.clone(),
            initial.1.checklist_checking,
        )
    };
    loop {
        let (horizon, stopping, saver_running, boundary) =
            seal_solver_batch(&core, control, sink.saves.is_none(), wake_at, &mut events);
        let stop_capture = boundary.stop;
        sink.capture.begin(boundary, &mut core);
        core.advance(
            SealedAdvance {
                horizon,
                events: &events,
            },
            &mut sink,
        );
        let generation = control.persisted_gen();
        if generation != last_profile_generation {
            last_profile_generation = generation;
            let changed = inner
                .vrc_osc
                .with_game(|game, id| game.sync(core.game_offsets(), core.game_avatars(), id));
            if changed {
                control.wake_desktop_ipc_for_pose();
            }
        }
        let checklist_initialized = host_checklist_pending
            && events.iter().any(|ev| {
                matches!(
                    ev.input,
                    WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(_))
                )
            });
        if checklist_initialized {
            host_checklist_pending = false;
        }
        sink.capture.append(horizon, &mut events, stop_capture);
        while let Some(recording) = core.take_step_recording() {
            if !sink.saves.as_ref().is_some_and(|saves| {
                saves
                    .send(SaveJob::StepRecording(Box::new(recording)))
                    .is_ok()
            }) {
                inner
                    .logs
                    .warn("calibration", "Step recording could not be queued");
            }
        }
        sync_solver_snapshots(&core, &inner, &mut last_cal_rev, &mut last_health_rev);
        let keep_output = core.keep_output_on_exit_enabled();
        let handoff_rev = core.session_handoff_revision();
        if !keep_output {
            if last_keep_output {
                remove_session_handoff(&inner.config_dir, &inner.logs);
            }
            last_keep_output = false;
        } else if handoff_rev != last_handoff_rev || !last_keep_output {
            match core.export_session_handoff(unix_now_ms()) {
                Some(handoff) => write_session_handoff(&inner.config_dir, &handoff, &inner.logs),
                None => remove_session_handoff(&inner.config_dir, &inner.logs),
            }
            last_handoff_rev = handoff_rev;
            last_keep_output = true;
        }
        wake_at = core.next_deadline();
        let urgent = core.urgent_overview_revision();
        if horizon >= radio_due || stopping || urgent != last_urgent_revision {
            let any_connected = push_tracker_radio_samples(
                &core,
                &inner,
                horizon,
                &mut radio_due,
                &mut radio_states,
            );
            if any_connected {
                wake_at = wake_at.min(radio_due);
            }
        }
        if urgent != last_urgent_revision {
            *inner
                .profile_catalog
                .lock()
                .expect("profile catalog lock poisoned") = core.profile_catalog();
        }
        let core_revision = core.overview_revision();
        if core_revision != last_core_revision || checklist_initialized {
            let interval = if control.is_fast_overview() {
                OverviewCadence::Fast.interval()
            } else {
                OverviewCadence::Normal.interval()
            };
            // Project immediately on commands, saves, checklist updates, and roster/status
            // transitions, while coalescing high-rate sensor telemetry to the active cadence.
            if horizon >= overview_due
                || stopping
                || urgent != last_urgent_revision
                || checklist_initialized
            {
                let (mut snapshot, checklist) = core.project_overview_and_checklist();
                snapshot.checklist_checking = host_checklist_pending;
                log_overview_lifecycle(
                    &inner.logs,
                    &mut prev_trackers,
                    &mut last_reset_seq,
                    &mut last_settings_profile,
                    &mut last_user_profile,
                    &snapshot,
                );
                if urgent != last_urgent_revision {
                    // The full roster includes offline and non-radio trackers, even when radio snapshots don't.
                    inner.retain_tracker_telemetry(|key| prev_trackers.contains_key(&key));
                }
                published_revision = Revision(published_revision.0.saturating_add(1));
                *inner.overview.lock().expect("overview lock poisoned") =
                    (published_revision, Arc::new(snapshot), urgent);
                *inner.checklist.lock().expect("checklist lock poisoned") = checklist;
                last_core_revision = core_revision;
                last_urgent_revision = urgent;
                overview_due = MonoTime::from_elapsed(horizon.as_duration() + interval);
            } else {
                wake_at = wake_at.min(overview_due);
            }
        }
        // Unblock callers only after overview, checklist, calibration, and profile catalog reflect the step.
        sink.flush_replies();
        if stopping {
            drop(sink.saves.take());
            if !saver_running {
                if core.keep_output_on_exit_enabled() {
                    match core.export_session_handoff(unix_now_ms()) {
                        Some(handoff) => {
                            write_session_handoff(&inner.config_dir, &handoff, &inner.logs);
                        }
                        None => remove_session_handoff(&inner.config_dir, &inner.logs),
                    }
                } else {
                    remove_session_handoff(&inner.config_dir, &inner.logs);
                }
                return Ok(());
            }
        }
    }
}
