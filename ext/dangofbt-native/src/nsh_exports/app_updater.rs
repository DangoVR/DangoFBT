mod handoff;
pub(in crate::nsh_exports) mod ownership;
#[cfg(test)]
mod tests;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod windows_process;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(in crate::nsh_exports) mod windows_setup;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::fs;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::future::poll_fn;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::PathBuf;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::{Arc, Mutex};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::task::{Poll, Waker};

use dangofbt_domain::{ActiveStatus, TrackerStatus};
use dangofbt_host::AutoBonePhase;
use dangofbt_solver::{HeightCalibrationStatus, ResetLifecycle};
use nsh_core::JsonValue;
use nsh_core::element::{Callback, Instance, blocking};
use serde_json::json;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use self::handoff::{
    StagedHandoffFiles, resolve_strict_staging_dir, spawn_detached_helper,
    stage_windows_setup_handoff,
};
use self::handoff::{clear_failure_log, read_failure_log};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use self::ownership::{
    DistributionKind, TargetOs, UPDATER_CONFIG_ASSET, resources_dir_for_exe_dir,
};
use self::ownership::{classify_installation, probe_current_installation};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use self::windows_setup::{
    VerifiedWindowsSetupOffer, check_windows_setup_from_config, download_verified_setup,
    staged_setup_paths, verify_file_with_download,
};
use dangofbt_native_core::hooks;
use dangofbt_native_core::ui_prefs::default_update_channel;

use super::DangoFbtEngineSession;

const APP_ID: &str = env!("DANGOFBT_APP_ID");
const RUNNING_VERSION: &str = env!("DANGOFBT_APP_VERSION");

fn running_build() -> u64 {
    env!("DANGOFBT_APP_BUILD").parse::<u64>().unwrap_or(0)
}

fn build_environment_json(config_dir: &std::path::Path) -> JsonValue {
    let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
    let assessment = classify_installation(&probe);
    let failure_log = read_failure_log(config_dir);
    json!({
        "distribution": assessment.distribution.as_str(),
        "managedFormat": assessment.managed_format.map(|fmt| fmt.as_str()),
        "updaterConfigured": assessment.updater_configured,
        "canInstallWindowsSetup": assessment.can_install_windows_setup,
        "canInstallStandalone": assessment.can_install_standalone,
        "appId": APP_ID,
        "runningVersion": RUNNING_VERSION,
        "runningBuild": running_build(),
        "defaultChannel": default_update_channel(),
        "availableChannels": assessment.available_channels,
        "extraUserEntries": assessment.extra_user_entries,
        "failureLog": failure_log,
    })
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct ActivityBlockers {
    pub(super) bvh_recording: bool,
    pub(super) motion_recording: bool,
    pub(super) calibrating: bool,
    pub(super) firmware_flashing: bool,
    pub(super) steamvr_running: bool,
    pub(super) connected_trackers: u32,
}

impl ActivityBlockers {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(super) fn blocking_reason(&self) -> Option<&'static str> {
        if self.firmware_flashing {
            Some("tracker firmware flashing is in progress")
        } else if self.bvh_recording {
            Some("BVH recording is in progress")
        } else if self.motion_recording {
            Some("motion capture recording is in progress")
        } else if self.calibrating {
            Some("calibration is in progress")
        } else {
            None
        }
    }

    fn to_json(&self) -> JsonValue {
        json!({
            "bvhRecording": self.bvh_recording,
            "motionRecording": self.motion_recording,
            "calibrating": self.calibrating,
            "firmwareFlashing": self.firmware_flashing,
            "steamvrRunning": self.steamvr_running,
            "connectedTrackers": self.connected_trackers,
        })
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Default)]
enum ActiveOp {
    #[default]
    Idle,
    Checking {
        generation: u64,
    },
    Downloading {
        generation: u64,
        offer_id: u64,
        cancel: Arc<AtomicBool>,
    },
    HandoffPending {
        generation: u64,
        committed: bool,
    },
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Default)]
struct UpdaterRuntimeState {
    generation: u64,
    next_offer_id: u64,
    active_offer: Option<VerifiedWindowsSetupOffer>,
    op: ActiveOp,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl UpdaterRuntimeState {
    fn begin_check(&mut self) -> Result<u64, String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("a Windows Setup update check is already in progress".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("cannot check for updates while a download is in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("a Windows Setup update handoff is already pending".into());
            }
        }
        self.generation = self.generation.wrapping_add(1).max(1);
        let generation = self.generation;
        self.op = ActiveOp::Checking { generation };
        Ok(generation)
    }

    fn finish_check(
        &mut self,
        check_gen: u64,
        result: Result<Option<VerifiedWindowsSetupOffer>, String>,
    ) -> Result<Option<VerifiedWindowsSetupOffer>, String> {
        if matches!(self.op, ActiveOp::Checking { generation } if generation == check_gen) {
            self.op = ActiveOp::Idle;
        }
        if self.generation != check_gen {
            return Err("update check was superseded by a settings change".into());
        }
        match result {
            Ok(Some(mut offer)) => {
                self.next_offer_id = self.next_offer_id.wrapping_add(1).max(1);
                offer.offer_id = self.next_offer_id;
                self.active_offer = Some(offer.clone());
                Ok(Some(offer))
            }
            Ok(None) => {
                self.active_offer = None;
                Ok(None)
            }
            Err(err) => {
                self.active_offer = None;
                Err(err)
            }
        }
    }

    fn release_check_if_matching(&mut self, check_gen: u64) {
        if matches!(self.op, ActiveOp::Checking { generation } if generation == check_gen) {
            self.op = ActiveOp::Idle;
        }
    }

    fn begin_download(
        &mut self,
        offer_id: u64,
    ) -> Result<(u64, VerifiedWindowsSetupOffer, Arc<AtomicBool>), String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("cannot download while an update check is in progress".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("a Windows Setup update download is already in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("a Windows Setup update handoff is already pending".into());
            }
        }
        let offer = self
            .active_offer
            .as_ref()
            .filter(|active| offer_id != 0 && active.offer_id == offer_id)
            .cloned()
            .ok_or_else(|| {
                "stale or unknown Windows Setup offerId; check for updates again".to_owned()
            })?;
        let cancel = Arc::new(AtomicBool::new(false));
        let generation = self.generation;
        self.op = ActiveOp::Downloading {
            generation,
            offer_id,
            cancel: Arc::clone(&cancel),
        };
        Ok((generation, offer, cancel))
    }

    fn finish_download(&mut self, dl_gen: u64, offer_id: u64, result: &Result<PathBuf, String>) {
        if matches!(
            self.op,
            ActiveOp::Downloading {
                generation,
                offer_id: active_id,
                ..
            } if generation == dl_gen && active_id == offer_id
        ) {
            self.op = ActiveOp::Idle;
        }
        if let Ok(staged_path) = result
            && self.generation == dl_gen
            && let Some(active) = self.active_offer.as_mut()
            && active.offer_id == offer_id
        {
            active.staged_path = Some(staged_path.clone());
            active.staged_verified = true;
        }
    }

    fn cancel_download(&self) {
        if let ActiveOp::Downloading { cancel, .. } = &self.op {
            cancel.store(true, Ordering::Release);
        }
    }

    fn invalidate_offer(&mut self) {
        if matches!(
            self.op,
            ActiveOp::HandoffPending {
                committed: true,
                ..
            }
        ) {
            return;
        }
        self.generation = self.generation.wrapping_add(1).max(1);
        if let ActiveOp::Downloading { cancel, .. } = &self.op {
            cancel.store(true, Ordering::Release);
        }
        self.active_offer = None;
    }

    fn reserve_handoff(
        &mut self,
        offer_id: u64,
    ) -> Result<(u64, VerifiedWindowsSetupOffer), String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("cannot start update handoff while checking for updates".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("cannot start update handoff while a download is in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("a Windows Setup update handoff is already pending".into());
            }
        }
        let offer = self
            .active_offer
            .as_ref()
            .filter(|active| offer_id != 0 && active.offer_id == offer_id)
            .cloned()
            .ok_or_else(|| {
                "stale or unknown Windows Setup offerId; check for updates again".to_owned()
            })?;
        if !offer.staged_verified || offer.staged_path.is_none() {
            return Err("Windows Setup update has not been downloaded and verified".into());
        }
        let generation = self.generation;
        self.op = ActiveOp::HandoffPending {
            generation,
            committed: false,
        };
        Ok((generation, offer))
    }

    fn commit_handoff(&mut self, handoff_gen: u64) -> Result<(), String> {
        match &mut self.op {
            ActiveOp::HandoffPending {
                generation,
                committed,
            } if *generation == handoff_gen && self.generation == handoff_gen => {
                *committed = true;
                Ok(())
            }
            ActiveOp::HandoffPending { .. } => {
                Err("update handoff was superseded by a settings change".into())
            }
            _ => Err("update handoff reservation is no longer active".into()),
        }
    }

    fn rollback_handoff(&mut self) {
        if matches!(self.op, ActiveOp::HandoffPending { .. }) {
            self.op = ActiveOp::Idle;
        }
    }

    #[cfg(test)]
    fn is_idle(&self) -> bool {
        matches!(self.op, ActiveOp::Idle)
    }

    #[cfg(test)]
    fn is_handoff_pending(&self) -> bool {
        matches!(self.op, ActiveOp::HandoffPending { .. })
    }

    #[cfg(test)]
    fn has_active_offer(&self) -> bool {
        self.active_offer.is_some()
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
static UPDATER_STATE: Mutex<UpdaterRuntimeState> = Mutex::new(UpdaterRuntimeState {
    generation: 0,
    next_offer_id: 0,
    active_offer: None,
    op: ActiveOp::Idle,
});

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Default)]
struct DownloadMailbox {
    progress: Option<(u64, u64)>,
    done: Option<Result<PathBuf, String>>,
    waker: Option<Waker>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl DownloadMailbox {
    fn push_progress(&mut self, received: u64, total: u64) {
        self.progress = Some((received, total));
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }

    fn finish(&mut self, result: Result<PathBuf, String>) {
        self.done = Some(result);
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }
}

fn is_height_calibrating(status: HeightCalibrationStatus) -> bool {
    matches!(
        status,
        HeightCalibrationStatus::RecordingFloor
            | HeightCalibrationStatus::WaitingForControllerPitch
            | HeightCalibrationStatus::WaitingForRise
            | HeightCalibrationStatus::WaitingForForwardLook
            | HeightCalibrationStatus::RecordingHeight
    )
}

fn is_tracker_connected(status: TrackerStatus) -> bool {
    matches!(
        status,
        TrackerStatus::Active(ActiveStatus::Ok) | TrackerStatus::Occluded | TrackerStatus::Busy
    )
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn require_windows_setup_eligible(
    probe: &ownership::InstallProbe,
) -> Result<(ownership::OwnershipAssessment, PathBuf), String> {
    let assessment = classify_installation(probe);
    if assessment.distribution != DistributionKind::WindowsInstalled
        || !assessment.can_install_windows_setup
    {
        return Err(format!(
            "Windows Setup updates require a configured windows-installed copy (found {})",
            assessment.distribution.as_str()
        ));
    }
    let exe_dir = probe
        .exe_dir
        .clone()
        .ok_or_else(|| "could not determine application install directory".to_owned())?;
    Ok((assessment, exe_dir))
}

impl DangoFbtEngineSession {
    fn collect_activity_blockers(&self) -> ActivityBlockers {
        let ui = self.ui.borrow();
        let mut blockers = ActivityBlockers {
            bvh_recording: ui.bvh_recording,
            steamvr_running: ui.steamvr_running,
            ..ActivityBlockers::default()
        };
        drop(ui);

        let overview = self.overview.borrow();
        if let Some(engine) = overview.bridge.engine() {
            blockers.bvh_recording |= engine.bvh_status().active;
            blockers.motion_recording = matches!(
                engine.capture_status().phase,
                "starting" | "recording" | "saving"
            );
            let cal = engine.calibration_status();
            blockers.calibrating = is_height_calibrating(cal.height_status)
                || cal.step_mounting_lifecycle == ResetLifecycle::Running
                || matches!(
                    cal.autobone.phase,
                    AutoBonePhase::Recording | AutoBonePhase::Processing
                );
            blockers.firmware_flashing = engine
                .firmware()
                .jobs()
                .iter()
                .any(|job| job.stage.is_active());
            blockers.steamvr_running |= engine.is_steamvr_running() || cal.driver_connected;
            let snap = engine.overview_snapshot();
            blockers.connected_trackers = snap
                .trackers
                .iter()
                .filter(|row| is_tracker_connected(row.status))
                .count()
                .min(u32::MAX as usize) as u32;
        }
        blockers
    }

    pub(super) fn app_update_environment_impl(&self) -> JsonValue {
        build_environment_json(self.config.directory())
    }

    pub(super) async fn app_update_environment_async_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        let config_dir = this.with(|session| session.config.directory().to_path_buf());
        blocking(move || build_environment_json(&config_dir))
            .await
            .map_err(|err| err.to_string())
    }

    pub(super) fn app_update_activity_blockers_impl(&self) -> JsonValue {
        self.collect_activity_blockers().to_json()
    }

    pub(super) async fn app_update_activity_blockers_fresh_async_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        let fresh_steamvr_running = blocking(hooks::is_steamvr_process_running)
            .await
            .map_err(|err| err.to_string())?;
        if this.is_disposed() {
            return Err("session closed before activity blocker check finished".to_owned());
        }
        let mut blockers = this.with(|session| session.collect_activity_blockers());
        blockers.steamvr_running |= fresh_steamvr_running;
        Ok(blockers.to_json())
    }

    pub(super) fn invalidate_windows_setup_offer_impl(&self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Ok(mut state) = UPDATER_STATE.lock() {
            state.invalidate_offer();
        }
    }

    pub(super) async fn check_windows_setup_update_impl(
        this: Instance<Self>,
        channel: String,
        locale: String,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, channel, locale);
            Err("Windows Setup updates are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let config_dir = this.with(|session| session.config.directory().to_path_buf());
            let check_gen = {
                let mut state = UPDATER_STATE
                    .lock()
                    .map_err(|_| "updater state lock poisoned".to_owned())?;
                state.begin_check()?
            };

            let checked = blocking(
                move || -> Result<Option<VerifiedWindowsSetupOffer>, String> {
                    struct CheckWorkerGuard {
                        generation: u64,
                        disarmed: bool,
                    }
                    impl Drop for CheckWorkerGuard {
                        fn drop(&mut self) {
                            if !self.disarmed
                                && let Ok(mut state) = UPDATER_STATE.lock()
                            {
                                state.release_check_if_matching(self.generation);
                            }
                        }
                    }
                    let mut worker_guard = CheckWorkerGuard {
                        generation: check_gen,
                        disarmed: false,
                    };

                    let result = (|| -> Result<Option<VerifiedWindowsSetupOffer>, String> {
                        let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
                        let (_, exe_dir) = require_windows_setup_eligible(&probe)?;
                        let config_path = resources_dir_for_exe_dir(TargetOs::current(), &exe_dir)
                            .join("assets")
                            .join(UPDATER_CONFIG_ASSET);
                        let config_bytes = fs::read(&config_path).map_err(|err| {
                            format!(
                                "could not read updater configuration {}: {err}",
                                config_path.display()
                            )
                        })?;
                        let mut offer = check_windows_setup_from_config(
                            &config_bytes,
                            APP_ID,
                            RUNNING_VERSION,
                            &channel,
                            &locale,
                        )?;
                        if let Some(ref mut verified) = offer
                            && let Ok(staging) = resolve_strict_staging_dir(&config_dir, &exe_dir)
                        {
                            let (final_path, _) =
                                staged_setup_paths(&staging, &verified.version, &verified.sha256);
                            if final_path.is_file()
                                && verify_file_with_download(
                                    &final_path,
                                    &verified.sha256,
                                    verified.size,
                                )
                                .is_ok()
                            {
                                verified.staged_path = Some(final_path);
                                verified.staged_verified = true;
                            }
                        }
                        Ok(offer)
                    })();

                    let mut state = UPDATER_STATE
                        .lock()
                        .map_err(|_| "updater state lock poisoned".to_owned())?;
                    worker_guard.disarmed = true;
                    state.finish_check(check_gen, result)
                },
            )
            .await
            .map_err(|err| err.to_string())??;

            let Some(offer) = checked else {
                return Ok(JsonValue::Null);
            };
            Ok(json!({
                "offerId": offer.offer_id,
                "channel": offer.channel,
                "version": offer.version,
                "notes": offer.notes,
                "size": offer.size,
                "sha256": offer.sha256,
                "alreadyStaged": offer.staged_verified,
            }))
        }
    }

    pub(super) async fn download_windows_setup_update_impl(
        this: Instance<Self>,
        offer_id: u64,
        on_progress: Callback<JsonValue>,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, offer_id, on_progress);
            Err("Windows Setup updates are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let config_dir = this.with(|session| session.config.directory().to_path_buf());
            let (dl_gen, offer, cancel) = {
                let mut state = UPDATER_STATE
                    .lock()
                    .map_err(|_| "updater state lock poisoned".to_owned())?;
                state.begin_download(offer_id)?
            };

            // Dropping the JS future signals cancellation only; the worker thread owns releasing
            // `ActiveOp::Downloading` once file I/O and `.part` cleanup have completed.
            struct CancelOnDrop {
                cancel: Arc<AtomicBool>,
                disarmed: bool,
            }
            impl Drop for CancelOnDrop {
                fn drop(&mut self) {
                    if !self.disarmed {
                        self.cancel.store(true, Ordering::Release);
                    }
                }
            }
            let mut cancel_guard = CancelOnDrop {
                cancel: Arc::clone(&cancel),
                disarmed: false,
            };

            let mailbox = Arc::new(Mutex::new(DownloadMailbox::default()));
            let worker_mailbox = Arc::clone(&mailbox);
            let worker_offer = offer.clone();
            let worker_cancel = Arc::clone(&cancel);

            let spawn_result = std::thread::Builder::new()
                .name("app-updater-download".into())
                .spawn(move || {
                    struct DownloadWorkerGuard {
                        generation: u64,
                        offer_id: u64,
                        mailbox: Arc<Mutex<DownloadMailbox>>,
                        disarmed: bool,
                    }
                    impl Drop for DownloadWorkerGuard {
                        fn drop(&mut self) {
                            if !self.disarmed {
                                let err = Err("download worker terminated unexpectedly".into());
                                if let Ok(mut state) = UPDATER_STATE.lock() {
                                    state.finish_download(self.generation, self.offer_id, &err);
                                }
                                if let Ok(mut box_guard) = self.mailbox.lock() {
                                    box_guard.finish(err);
                                }
                            }
                        }
                    }

                    let mut worker_guard = DownloadWorkerGuard {
                        generation: dl_gen,
                        offer_id,
                        mailbox: Arc::clone(&worker_mailbox),
                        disarmed: false,
                    };

                    let result = (|| -> Result<PathBuf, String> {
                        let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
                        let (_, exe_dir) = require_windows_setup_eligible(&probe)?;
                        let staging = resolve_strict_staging_dir(&config_dir, &exe_dir)?;
                        download_verified_setup(
                            &worker_offer,
                            &staging,
                            &worker_cancel,
                            &mut |received, total| {
                                if let Ok(mut box_guard) = worker_mailbox.lock() {
                                    box_guard.push_progress(received, total);
                                }
                            },
                        )
                    })();

                    if let Ok(mut state) = UPDATER_STATE.lock() {
                        state.finish_download(dl_gen, offer_id, &result);
                    }
                    worker_guard.disarmed = true;
                    if let Ok(mut box_guard) = worker_mailbox.lock() {
                        box_guard.finish(result);
                    }
                });

            if let Err(err) = spawn_result {
                cancel_guard.disarmed = true;
                if let Ok(mut state) = UPDATER_STATE.lock() {
                    let failure: Result<PathBuf, String> = Err("spawn failed".into());
                    state.finish_download(dl_gen, offer_id, &failure);
                }
                return Err(format!("could not start download worker: {err}"));
            }

            let download_result = loop {
                enum Step {
                    Progress(u64, u64),
                    Done(Result<PathBuf, String>),
                }

                let step = poll_fn(|cx| {
                    let Ok(mut guard) = mailbox.lock() else {
                        return Poll::Ready(Step::Done(Err(
                            "download progress state poisoned".into()
                        )));
                    };
                    if let Some((received, total)) = guard.progress.take() {
                        return Poll::Ready(Step::Progress(received, total));
                    }
                    if let Some(done) = guard.done.take() {
                        return Poll::Ready(Step::Done(done));
                    }
                    guard.waker = Some(cx.waker().clone());
                    Poll::Pending
                })
                .await;

                match step {
                    Step::Progress(received, total) => {
                        on_progress.post(json!({
                            "received": received,
                            "total": total,
                        }));
                    }
                    Step::Done(result) => break result,
                }
            };

            cancel_guard.disarmed = true;
            let staged_path = download_result?;
            Ok(json!({
                "offerId": offer.offer_id,
                "version": offer.version,
                "stagedPath": staged_path.display().to_string(),
                "size": offer.size,
                "sha256": offer.sha256,
            }))
        }
    }

    pub(super) fn cancel_windows_setup_download_impl(&self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Ok(state) = UPDATER_STATE.lock() {
            state.cancel_download();
        }
    }

    pub(super) async fn prepare_windows_setup_handoff_impl(
        this: Instance<Self>,
        offer_id: u64,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, offer_id);
            Err("Windows Setup handoff is not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let (config_dir, initial_blockers) = this.with(|session| {
                (
                    session.config.directory().to_path_buf(),
                    session.collect_activity_blockers(),
                )
            });
            if let Some(reason) = initial_blockers.blocking_reason() {
                return Err(format!("cannot install update while {reason}"));
            }

            let (handoff_gen, offer) = {
                let mut state = UPDATER_STATE
                    .lock()
                    .map_err(|_| "updater state lock poisoned".to_owned())?;
                state.reserve_handoff(offer_id)?
            };
            let pending_version = offer.version.clone();
            let pending_channel = offer.channel.clone();

            // If this future is dropped while staging runs in `blocking`, mark aborted so the
            // blocking closure cleans up and releases `HandoffPending` once I/O finishes.
            let aborted = Arc::new(AtomicBool::new(false));
            struct AbortFlagGuard {
                flag: Arc<AtomicBool>,
                disarmed: bool,
            }
            impl Drop for AbortFlagGuard {
                fn drop(&mut self) {
                    if !self.disarmed {
                        self.flag.store(true, Ordering::Release);
                    }
                }
            }
            let mut abort_guard = AbortFlagGuard {
                flag: Arc::clone(&aborted),
                disarmed: false,
            };

            struct ArmedStagedHandoff {
                files: Option<StagedHandoffFiles>,
                committed: bool,
            }
            impl Drop for ArmedStagedHandoff {
                fn drop(&mut self) {
                    if !self.committed {
                        if let Some(files) = self.files.take() {
                            files.cleanup();
                        }
                        if let Ok(mut state) = UPDATER_STATE.lock() {
                            state.rollback_handoff();
                        }
                    }
                }
            }

            let worker_aborted = Arc::clone(&aborted);
            let parent_pid = std::process::id();
            let staged_res = blocking(move || -> Result<ArmedStagedHandoff, String> {
                let mut armed = ArmedStagedHandoff {
                    files: None,
                    committed: false,
                };
                let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
                let (assessment, exe_dir) = require_windows_setup_eligible(&probe)?;
                let staged = stage_windows_setup_handoff(
                    &assessment,
                    Some(&exe_dir),
                    &initial_blockers,
                    Some(&offer),
                    &config_dir,
                    parent_pid,
                )?;
                armed.files = Some(staged);
                if worker_aborted.load(Ordering::Acquire) {
                    return Err("update handoff cancelled".into());
                }
                Ok(armed)
            })
            .await
            .map_err(|err| {
                if let Ok(mut state) = UPDATER_STATE.lock() {
                    state.rollback_handoff();
                }
                err.to_string()
            })?;

            let mut armed = staged_res?;

            // Re-check live session activity blockers and handoff generation right before spawning.
            let final_check = if this.is_disposed() {
                Err("session closed before update handoff could start".to_owned())
            } else {
                let live_blockers = this.with(|session| session.collect_activity_blockers());
                if let Some(reason) = live_blockers.blocking_reason() {
                    Err(format!("cannot install update while {reason}"))
                } else {
                    let mut state = UPDATER_STATE
                        .lock()
                        .map_err(|_| "updater state lock poisoned".to_owned())?;
                    state.commit_handoff(handoff_gen)
                }
            };
            if let Err(err) = final_check {
                abort_guard.disarmed = true;
                drop(armed);
                return Err(err);
            }

            this.with_mut(|session| {
                let _ =
                    session.set_pending_app_update_impl(Some((&pending_version, &pending_channel)));
            });

            // Spawn the helper in `blocking`; once spawned, `HandoffPending` stays set permanently.
            abort_guard.disarmed = true;
            let spawn_res = match blocking(move || -> Result<(PathBuf, String), String> {
                let files = armed
                    .files
                    .as_ref()
                    .ok_or_else(|| "staged handoff files missing".to_owned())?;
                spawn_detached_helper(&files.helper_copy, &files.spec_path, &files.working_dir)?;
                armed.committed = true;
                let files = armed
                    .files
                    .take()
                    .ok_or_else(|| "staged handoff files missing".to_owned())?;
                Ok((files.staged_setup_path, files.target_version))
            })
            .await
            .map_err(|err| err.to_string())
            .and_then(|res| res)
            {
                Ok(res) => res,
                Err(err) => {
                    if !this.is_disposed() {
                        this.with_mut(|session| {
                            let _ = session.set_pending_app_update_impl(None);
                        });
                    }
                    return Err(err);
                }
            };

            Ok(json!({
                "stagedPath": spawn_res.0.display().to_string(),
                "targetVersion": spawn_res.1,
            }))
        }
    }

    pub(super) fn clear_app_update_failure_log_impl(&self) -> Result<(), String> {
        clear_failure_log(self.config.directory())
    }
}
