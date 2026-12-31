pub(in crate::nsh_exports) mod discovery;
mod handoff;
pub(in crate::nsh_exports) mod ownership;
#[cfg(test)]
mod tests;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod windows_process;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(in crate::nsh_exports) mod windows_setup;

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
use self::ownership::DistributionKind;
use self::ownership::{classify_installation, probe_current_installation};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use self::windows_setup::{
    VerifiedOffer, download_verified, native_offer, staged_paths, verify_file_with_download,
};
use dangofbt_native_core::hooks;
use dangofbt_native_core::ui_prefs::default_update_channel;

use super::DangoFbtEngineSession;

const APP_ID: &str = env!("DANGOFBT_APP_ID");
const RUNNING_VERSION: &str = env!("DANGOFBT_APP_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InstallRoute {
    Setup,
    Standalone,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl InstallRoute {
    fn extension(self) -> &'static str {
        match self {
            Self::Setup => ".exe",
            Self::Standalone if cfg!(windows) => ".zip",
            Self::Standalone => ".tar.gz",
        }
    }

    fn require_eligible(
        self,
        probe: &ownership::InstallProbe,
    ) -> Result<(ownership::OwnershipAssessment, PathBuf), String> {
        let assessment = classify_installation(probe);
        let eligible = match self {
            Self::Setup => assessment.can_install_windows_setup,
            Self::Standalone => assessment.can_install_standalone,
        };
        if !eligible {
            return Err(format!(
                "cannot install {self:?} update on {}",
                assessment.distribution.as_str()
            ));
        }
        let exe_dir = probe
            .exe_dir
            .clone()
            .ok_or_else(|| "could not determine application install directory".to_owned())?;
        Ok((assessment, exe_dir))
    }
}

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
        "channelUrls": assessment.channel_urls,
        "extensionsOrigin": assessment.extensions_origin,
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
    active_offer: Option<VerifiedOffer>,
    op: ActiveOp,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl UpdaterRuntimeState {
    fn begin_check(&mut self) -> Result<u64, String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("an update check is already in progress".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("cannot check for updates while a download is in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("an update handoff is already pending".into());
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
        result: Result<Option<VerifiedOffer>, String>,
    ) -> Result<Option<VerifiedOffer>, String> {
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

    fn checked_offer(&self, offer_id: u64, route: InstallRoute) -> Result<VerifiedOffer, String> {
        self.active_offer
            .as_ref()
            .filter(|offer| offer_id != 0 && offer.offer_id == offer_id && offer.route == route)
            .cloned()
            .ok_or_else(|| "stale or mismatched update offerId; check for updates again".to_owned())
    }

    fn begin_download(
        &mut self,
        offer_id: u64,
        route: InstallRoute,
    ) -> Result<(u64, VerifiedOffer, Arc<AtomicBool>), String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("cannot download while an update check is in progress".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("an update download is already in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("an update handoff is already pending".into());
            }
        }
        let offer = self.checked_offer(offer_id, route)?;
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
        if matches!(self.op, ActiveOp::Checking { .. }) {
            self.op = ActiveOp::Idle;
        }
        if let ActiveOp::Downloading { cancel, .. } = &self.op {
            cancel.store(true, Ordering::Release);
        }
        self.active_offer = None;
    }

    fn reserve_handoff(
        &mut self,
        offer_id: u64,
        route: InstallRoute,
    ) -> Result<(u64, VerifiedOffer), String> {
        match &self.op {
            ActiveOp::Idle => {}
            ActiveOp::Checking { .. } => {
                return Err("cannot start update handoff while checking for updates".into());
            }
            ActiveOp::Downloading { .. } => {
                return Err("cannot start update handoff while a download is in progress".into());
            }
            ActiveOp::HandoffPending { .. } => {
                return Err("an update handoff is already pending".into());
            }
        }
        let offer = self.checked_offer(offer_id, route)?;
        if offer.staged_path.is_none() {
            return Err("update has not been downloaded and verified".into());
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
fn stage_standalone(
    installation: &nsh_updater::install::Installation,
    staging: &std::path::Path,
    offer: &VerifiedOffer,
) -> Result<nsh_updater::install::Staged, String> {
    let (archive, _) = staged_paths(staging, offer);
    if offer.route != InstallRoute::Standalone || offer.staged_path.as_ref() != Some(&archive) {
        return Err("standalone archive does not match the checked offer".into());
    }
    verify_file_with_download(&archive, &offer.sha256, offer.size)?;
    installation.stage(&archive).map_err(|err| err.to_string())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
enum StagedUpdate {
    Setup(StagedHandoffFiles),
    Standalone(nsh_updater::install::Staged, PathBuf),
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct ArmedHandoff {
    staged: Option<StagedUpdate>,
    committed: bool,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Drop for ArmedHandoff {
    fn drop(&mut self) {
        if !self.committed {
            if let Some(StagedUpdate::Setup(files)) = &self.staged {
                files.cleanup();
            }
            if let Ok(mut state) = UPDATER_STATE.lock() {
                state.rollback_handoff();
            }
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct CheckWorkerGuard(Option<u64>);

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Drop for CheckWorkerGuard {
    fn drop(&mut self) {
        if let Some(generation) = self.0
            && let Ok(mut state) = UPDATER_STATE.lock()
        {
            state.release_check_if_matching(generation);
        }
    }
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
            blockers.firmware_flashing = engine.has_active_firmware_jobs();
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

    pub(super) async fn check_app_update_impl(
        this: Instance<Self>,
        channel: String,
        locale: String,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let config_dir = this.with(|session| session.config.directory().to_path_buf());
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = this;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let generation = UPDATER_STATE
            .lock()
            .map_err(|_| "updater state lock poisoned".to_owned())?
            .begin_check()?;

        blocking(move || {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let mut guard = CheckWorkerGuard(Some(generation));
            let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
            let distribution = classify_installation(&probe).distribution;
            let result = discovery::check(
                &probe,
                distribution,
                std::env::consts::ARCH,
                &channel,
                &locale,
            );
            #[cfg(any(target_os = "android", target_os = "ios"))]
            {
                result.map(|update| discovery::response(update.as_ref()))
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                let mut response = JsonValue::Null;
                let candidate = result.and_then(|update| {
                    response = discovery::response(update.as_ref());
                    let Some(update) = update else {
                        return Ok(None);
                    };
                    let Some(mut offer) = native_offer(&update, APP_ID, distribution)? else {
                        return Ok(None);
                    };
                    if let Some(exe_dir) = &probe.exe_dir
                        && let Ok(staging) = resolve_strict_staging_dir(&config_dir, exe_dir)
                    {
                        let (path, _) = staged_paths(&staging, &offer);
                        if path.is_file()
                            && verify_file_with_download(&path, &offer.sha256, offer.size).is_ok()
                        {
                            offer.staged_path = Some(path);
                        }
                    }
                    Ok(Some(offer))
                });
                let checked = UPDATER_STATE
                    .lock()
                    .map_err(|_| "updater state lock poisoned".to_owned())?
                    .finish_check(generation, candidate)?;
                guard.0 = None;
                if let Some(offer) = checked {
                    let key = match offer.route {
                        InstallRoute::Setup => "setup",
                        InstallRoute::Standalone => "standalone",
                    };
                    response[key] = json!({
                        "offerId": offer.offer_id,
                        "channel": offer.channel,
                        "version": offer.version,
                        "notes": offer.notes,
                        "size": offer.size,
                        "sha256": offer.sha256,
                        "alreadyStaged": offer.staged_path.is_some(),
                    });
                }
                Ok(response)
            }
        })
        .await
        .map_err(|err| err.to_string())?
    }

    pub(super) async fn download_update_impl(
        this: Instance<Self>,
        offer_id: u64,
        on_progress: Callback<JsonValue>,
        route: InstallRoute,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, offer_id, on_progress, route);
            Err("desktop updates are not supported on mobile platforms".into())
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let config_dir = this.with(|session| session.config.directory().to_path_buf());
            let (dl_gen, offer, cancel) = {
                let mut state = UPDATER_STATE
                    .lock()
                    .map_err(|_| "updater state lock poisoned".to_owned())?;
                state.begin_download(offer_id, route)?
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
                        let (_, exe_dir) = route.require_eligible(&probe)?;
                        let staging = resolve_strict_staging_dir(&config_dir, &exe_dir)?;
                        download_verified(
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

    pub(super) async fn install_update_impl(
        this: Instance<Self>,
        offer_id: u64,
        route: InstallRoute,
    ) -> Result<JsonValue, String> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, offer_id, route);
            Err("desktop updates are not supported on mobile platforms".into())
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
                state.reserve_handoff(offer_id, route)?
            };
            let pending_version = offer.version.clone();
            let pending_channel = offer.channel.clone();
            let mut armed = ArmedHandoff {
                staged: None,
                committed: false,
            };

            let mut armed = blocking(move || -> Result<ArmedHandoff, String> {
                let probe = probe_current_installation(APP_ID, RUNNING_VERSION);
                let (assessment, exe_dir) = route.require_eligible(&probe)?;
                armed.staged = Some(match route {
                    InstallRoute::Setup => StagedUpdate::Setup(stage_windows_setup_handoff(
                        &assessment,
                        Some(&exe_dir),
                        &initial_blockers,
                        Some(&offer),
                        &config_dir,
                        std::process::id(),
                    )?),
                    InstallRoute::Standalone => {
                        let installation = probe
                            .updater_config_bytes
                            .as_deref()
                            .and_then(|config| {
                                nsh_updater::install::Installation::current(APP_ID, config)
                            })
                            .ok_or_else(|| {
                                "could not identify the current standalone installation".to_owned()
                            })?;
                        let staging = resolve_strict_staging_dir(&config_dir, &exe_dir)?;
                        StagedUpdate::Standalone(
                            stage_standalone(&installation, &staging, &offer)?,
                            offer.staged_path.expect("verified standalone archive"),
                        )
                    }
                });
                if offer.channel_switch {
                    super::channel_backup::snapshot(&config_dir)?;
                }
                Ok(armed)
            })
            .await
            .map_err(|err| err.to_string())??;

            if this.is_disposed() {
                return Err("session closed before update handoff could start".into());
            }
            if let Some(reason) = this
                .with(|session| session.collect_activity_blockers())
                .blocking_reason()
            {
                return Err(format!("cannot install update while {reason}"));
            }
            UPDATER_STATE
                .lock()
                .map_err(|_| "updater state lock poisoned".to_owned())?
                .commit_handoff(handoff_gen)?;
            this.with_mut(|session| {
                session.set_pending_app_update_impl(Some((&pending_version, &pending_channel)))
            })?;

            let result = blocking(move || -> Result<PathBuf, String> {
                route.require_eligible(&probe_current_installation(APP_ID, RUNNING_VERSION))?;
                let path = match armed.staged.take().expect("staging succeeded") {
                    StagedUpdate::Setup(files) => {
                        if let Err(err) = spawn_detached_helper(
                            &files.helper_copy,
                            &files.spec_path,
                            &files.working_dir,
                        ) {
                            files.cleanup();
                            return Err(err);
                        }
                        files.staged_setup_path
                    }
                    StagedUpdate::Standalone(staged, archive) => {
                        #[cfg(windows)]
                        if hooks::is_steamvr_process_running() {
                            return Err("close SteamVR before replacing a portable copy".into());
                        }
                        nsh_core::restart::remember_program();
                        let program = staged.finish().map_err(|err| err.to_string())?;
                        let _ = std::fs::remove_file(archive);
                        program
                    }
                };
                armed.committed = true;
                drop(armed);
                Ok(path)
            })
            .await
            .map_err(|err| err.to_string())
            .and_then(|result| result);

            match result {
                Ok(path) => Ok(json!({
                    "stagedPath": path.display().to_string(),
                    "targetVersion": pending_version,
                })),
                Err(err) => {
                    if !this.is_disposed() {
                        this.with_mut(|session| session.set_pending_app_update_impl(None))
                            .map_err(|clear| {
                                format!("{err}; could not clear pending update: {clear}")
                            })?;
                    }
                    Err(err)
                }
            }
        }
    }

    pub(super) fn clear_app_update_failure_log_impl(&self) -> Result<(), String> {
        clear_failure_log(self.config.directory())
    }
}
