use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use std::time::Instant;

use slimevr_domain::{
    ActiveStatus, CommandError, JobId, MonoTime, PoseFrame, ProfileEpoch, SkeletonProportions,
    TrackerIdentity, TrackerKey, TrackerStatus,
};
use slimevr_engine::{
    AsyncOutcome, EngineEffect, EngineSink, OverviewCadence, PosePool, SealedAdvance,
    StampedWorldInput, TrackingCore, WorldInput,
};
use slimevr_solver::{
    AutoBoneFailure, AutoBoneOptions, AutoBoneRecording, AutoBoneResult, run_autobone,
};
use slimevr_state::{OverviewSnapshot, PersistentSnapshot, ResetFeedbackKind, TrackerSummary};

use super::control::{ADMISSION_CAPACITY, AutoBoneWorkerMsg, Control, EngineShared};
use super::saver::{SaveJob, SaveSender};
use super::subscriptions::{TelemetrySample, TelemetryTopic};
use super::types::{HostResult, Reply};
use crate::bridges;
use crate::server_logs::ServerLogBuffer;

pub(super) struct SolverSink {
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
    }

    fn on_bvh_start(
        &mut self,
        path: &Path,
        proportions: SkeletonProportions,
    ) -> Result<(), &'static str> {
        self.bvh
            .start(path.to_path_buf(), proportions)
            .map(|_| ())
            .map_err(|err| {
                self.inner
                    .logs
                    .error("bvh", format!("Failed to start BVH recording: {err}"));
                "failed to open BVH output file"
            })
    }

    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.frame(frame);
    }

    fn on_tracker_imu(&mut self, sample: slimevr_engine::TrackerImuSample) {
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
) -> (MonoTime, bool, bool) {
    let mut state = control.admission.lock().expect("admission lock poisoned");
    while !state.pending
        && (!control.is_stopping() || (saver_drained && state.saver_running))
        && let Some(delay) = wake_at
            .checked_since(control.now())
            .filter(|delay| !delay.is_zero())
    {
        (state, _) = control
            .ready
            .wait_timeout(state, delay)
            .expect("admission lock poisoned");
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
    (horizon, control.is_stopping(), state.saver_running)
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
            *slot = calibration;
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

pub(super) fn run_solver(mut core: TrackingCore, mut sink: SolverSink) -> HostResult<()> {
    let _exit = SolverExit(Arc::clone(&sink.inner));
    let inner = Arc::clone(&sink.inner);
    let control = &inner.control;
    let mut events = Vec::with_capacity(ADMISSION_CAPACITY);
    let mut wake_at = MonoTime::ZERO;
    let mut overview_due = MonoTime::ZERO;
    let mut overview_revision = core.overview_revision();
    let mut last_urgent_revision = core.urgent_overview_revision();
    let mut last_cal_rev = core.calibration_status_revision();
    let mut last_health_rev = core.connection_health_revision();
    let (mut prev_trackers, mut last_reset_seq, mut last_settings_profile, mut last_user_profile) = {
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
        )
    };
    loop {
        let (horizon, stopping, saver_running) =
            seal_solver_batch(&core, control, sink.saves.is_none(), wake_at, &mut events);
        core.advance(
            SealedAdvance {
                horizon,
                events: &events,
            },
            &mut sink,
        );
        sync_solver_snapshots(&core, &inner, &mut last_cal_rev, &mut last_health_rev);
        wake_at = core.next_deadline();
        let urgent = core.urgent_overview_revision();
        if urgent != last_urgent_revision {
            *inner
                .profile_catalog
                .lock()
                .expect("profile catalog lock poisoned") = core.profile_catalog();
        }
        let revision = core.overview_revision();
        if revision != overview_revision {
            let interval = if control.is_fast_overview() {
                OverviewCadence::Fast.interval()
            } else {
                OverviewCadence::Normal.interval()
            };
            // Project immediately on commands, saves, checklist updates, and roster/status
            // transitions, while coalescing high-rate sensor telemetry to the active cadence.
            if horizon >= overview_due || stopping || urgent != last_urgent_revision {
                let (snapshot, checklist) = core.project_overview_and_checklist();
                log_overview_lifecycle(
                    &inner.logs,
                    &mut prev_trackers,
                    &mut last_reset_seq,
                    &mut last_settings_profile,
                    &mut last_user_profile,
                    &snapshot,
                );
                *inner.overview.lock().expect("overview lock poisoned") =
                    (revision, Arc::new(snapshot));
                *inner.checklist.lock().expect("checklist lock poisoned") = checklist;
                overview_revision = revision;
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
                return Ok(());
            }
        }
    }
}
