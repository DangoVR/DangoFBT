use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{
    CaptureTime, Command, CommandError, GameOffsets, MonoTime, ProfileEpoch, Revision,
};
use dangofbt_engine::{
    Admission, CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionHealthSnapshot,
    ImportedConfigPayload, OverviewCadence, OverviewCoalescer, ProfileCatalog, WorldInput,
};
use dangofbt_state::{
    BridgeTopology, OscBridgeMode, OscBridgeSettings, OverviewSnapshot, PersistentSnapshot,
};

use super::bridge_supervisor::HostOtaObserver;
#[cfg(test)]
use super::control::Control;
use super::control::{CommandTicket, EngineShared, PendingBindingsCommand};
use super::subscriptions::{
    OverviewSubscription, TelemetrySample, TelemetryTopic, TopologySubscription,
};
use super::types::{
    HostResult, PendingWifiDevice, VmcStatusSnapshot, VrchatOscStatusSnapshot,
    VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW,
};
use crate::bridges::{self, BvhRecordingStatus};
use crate::firmware_manager::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
};
use crate::server_logs::{LogEntry, LogLevel, ServerLogBuffer};
use crate::vrc_warnings::{VrcWarningReport, evaluate_vrc_warnings, read_system_vrc_config};

/// Read-only snapshots and command submission, with no hardware injection capability.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    pub(super) inner: Arc<EngineShared>,
}

fn elapsed_since_ms(now_ms: u64, stamp: u64) -> Option<u64> {
    (stamp != 0).then(|| now_ms.saturating_sub(stamp))
}

fn osc_input_state(
    enabled: bool,
    input_error: Option<&str>,
    port: u16,
    last_input_elapsed_ms: Option<u64>,
) -> &'static str {
    if !enabled {
        "idle"
    } else if input_error.is_some() {
        "error"
    } else if port != 0 {
        if last_input_elapsed_ms.is_some() {
            "listening"
        } else {
            "ready"
        }
    } else {
        "idle"
    }
}

impl EngineHandle {
    /// Starts with the next sealed batch. File creation and writes run on the recorder.
    pub fn start_capture(&self, path: PathBuf, build: String) -> Result<(), String> {
        let request = crate::recording::capture::Start::prepare(path, build)
            .map_err(|err| err.to_string())?;
        let control = &self.inner.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || control.is_stopping() {
            return Err(CommandError::ShuttingDown.to_string());
        }
        state.capture.start(request)?;
        control.ready.notify_one();
        Ok(())
    }

    /// Includes the next seal so commands already admitted are never lost.
    pub fn stop_capture(&self) -> Result<(), String> {
        let control = &self.inner.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || control.is_stopping() {
            return Err(CommandError::ShuttingDown.to_string());
        }
        state.capture.stop()?;
        control.ready.notify_one();
        Ok(())
    }

    #[must_use]
    pub fn capture_status(&self) -> crate::recording::CaptureStatus {
        self.inner
            .control
            .admission
            .lock()
            .expect("admission lock poisoned")
            .capture
            .status()
    }

    /// Borrows the latest solved pose without blocking the solver. Stage needed data promptly.
    pub fn with_latest_pose<R>(
        &self,
        f: impl FnOnce(Option<&dangofbt_domain::PoseFrame>) -> R,
    ) -> R {
        let pose = self.inner.pose.pin_latest();
        f(pose.as_deref().filter(|frame| frame.sequence != 0))
    }

    #[must_use]
    pub fn effective_game_offsets(&self, epoch: ProfileEpoch) -> GameOffsets {
        self.inner
            .vrc_osc
            .with_game(|game, _| game.effective().offsets_for(epoch))
    }

    /// Checks the editor's avatar against the one currently driving game outputs.
    #[must_use]
    pub fn is_game_avatar(&self, id: Option<&str>) -> bool {
        self.inner
            .vrc_osc
            .with_game(|game, active| active.filter(|_| game.avatar_info) == id)
    }

    /// Return to general proportions until another avatar change arrives.
    pub fn clear_game_avatar(&self) {
        self.inner.vrc_osc.forget_avatar();
        self.inner.control.wake_desktop_ipc_for_pose();
    }

    /// `None`, a game settings change, or switching avatar or profile restores saved offsets.
    pub fn preview_game_offsets(
        &self,
        epoch: ProfileEpoch,
        offsets: Option<GameOffsets>,
    ) -> Result<(), String> {
        let changed = self
            .inner
            .vrc_osc
            .with_game(|game, _| game.preview(epoch, offsets))
            .map_err(|error| error.to_string())?;
        if changed {
            self.inner.control.wake_desktop_ipc_for_pose();
        }
        Ok(())
    }

    /// Borrows the latest solved pose and its atomic fallback metadata from the same pool slot.
    pub fn with_latest_pose_and_fallback<R>(
        &self,
        f: impl FnOnce(
            Option<(
                &dangofbt_domain::PoseFrame,
                &dangofbt_domain::FallbackFrameMeta,
            )>,
        ) -> R,
    ) -> R {
        let pin = self.inner.pose.pin_latest();
        match pin.as_ref() {
            Some(pin) if pin.pose().sequence != 0 => f(Some((pin.pose(), pin.fallback()))),
            _ => f(None),
        }
    }

    /// Converts an engine `MonoTime` into the host's shared OS monotonic nanosecond clock domain.
    #[must_use]
    pub fn mono_to_os_ns(&self, mono: MonoTime) -> u64 {
        let offset_ns = mono.as_duration().as_nanos().min(u128::from(u64::MAX)) as u64;
        self.inner.control.epoch_os_ns.saturating_add(offset_ns)
    }

    /// Controller skeletons needing reconnection: bit 0 is left, bit 1 is right.
    #[must_use]
    pub fn native_hand_missing(&self) -> u8 {
        self.inner
            .native_hand_missing
            .lock()
            .expect("native hand status lock poisoned")
            .values()
            .fold(0, |mask, &missing| mask | missing)
    }

    pub(crate) fn update_native_hand_missing(&self, peer_id: u64, missing: u8) {
        let mut peers = self
            .inner
            .native_hand_missing
            .lock()
            .expect("native hand status lock poisoned");
        if missing == 0 {
            peers.remove(&peer_id);
        } else {
            peers.insert(peer_id, missing);
        }
    }

    /// Returns the latest low-frequency controller tracking fallback runtime status snapshot.
    #[must_use]
    pub fn driver_fallback_status(&self) -> super::types::DriverFallbackStatusSnapshot {
        self.inner
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned")
            .clone()
    }

    pub(crate) fn update_driver_fallback_status(
        &self,
        snapshot: super::types::DriverFallbackStatusSnapshot,
    ) {
        let mut guard = self
            .inner
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned");
        *guard = snapshot;
    }

    pub(crate) fn clear_driver_fallback_status(&self, peer_id: u64) {
        let mut guard = self
            .inner
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned");
        if guard.peer_id == Some(peer_id) {
            *guard = super::types::DriverFallbackStatusSnapshot::default();
        }
    }

    /// Returns the most recently published overview snapshot.
    #[must_use]
    pub fn latest_overview(&self) -> OverviewSnapshot {
        let snapshot = self.overview().1;
        (*snapshot).clone()
    }

    /// Shares immutable tracker and receiver rows, including their latest hardware reports.
    #[must_use]
    pub fn overview_snapshot(&self) -> Arc<OverviewSnapshot> {
        self.overview().1
    }

    /// Returns both the overview revision watermark and shared snapshot without cloning rows.
    #[must_use]
    pub fn overview_with_revision(&self) -> (Revision, Arc<OverviewSnapshot>) {
        self.overview()
    }

    /// Acquires one fast-overview projection lease for the UI.
    pub fn acquire_ui_fast_overview(&self) {
        let prev = self
            .inner
            .control
            .ui_fast_overview
            .fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let _guard = self
                .inner
                .control
                .admission
                .lock()
                .expect("admission lock poisoned");
            self.inner.control.ready.notify_one();
        }
    }

    /// Releases one fast-overview projection lease acquired with [`Self::acquire_ui_fast_overview`].
    pub fn release_ui_fast_overview(&self) {
        let _ = self.inner.control.ui_fast_overview.try_update(
            Ordering::Relaxed,
            Ordering::Relaxed,
            |count| Some(count.saturating_sub(1)),
        );
    }

    /// Returns the latest rich checklist evaluation details.
    #[must_use]
    pub fn checklist_snapshot(&self) -> ChecklistSnapshot {
        self.inner
            .checklist
            .lock()
            .expect("checklist lock poisoned")
            .clone()
    }

    /// Returns live VRChat OSC input, tracking-data, output, and OSCQuery status.
    #[must_use]
    pub fn vrchat_osc_status(&self) -> VrchatOscStatusSnapshot {
        const TRACKING_TIMEOUT_MS: u64 = 3_000;
        const PRESENCE_TIMEOUT_MS: u64 = 5_000;

        let persisted = self.persistent_snapshot();
        let settings = persisted.settings();
        let tracking = settings.vrchat_osc_enabled();
        let enabled = self.inner.force_oscquery || tracking || settings.vrchat_avatar_info();
        let use_oscquery = self.inner.force_oscquery
            || matches!(
                persisted.osc_bridges()[0],
                Some(OscBridgeSettings {
                    mode: OscBridgeMode::VrChat { oscquery: true, .. },
                    ..
                })
            );
        let now_ms = (self.inner.control.now().as_duration().as_millis() as u64).max(1);

        let port = self.inner.vrc_osc.listening_port.load(Ordering::Relaxed);
        let input_error = self
            .inner
            .vrc_osc
            .input_error
            .lock()
            .expect("vrc osc error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let (avatar_id, avatar_eye_height_m, wrist_distance_m, headset_height_m) =
            if settings.vrchat_avatar_info() {
                self.inner.vrc_osc.avatar(now_ms)
            } else {
                (None, None, None, None)
            };
        let target = self.inner.vrc_osc.effective_output();
        let discovered_targets = self.inner.vrc_osc.snapshot_discovered_targets();
        let oscquery_addr = *self
            .inner
            .oscquery_addr
            .lock()
            .expect("OSCQuery address lock poisoned");

        let last_input_elapsed_ms = elapsed_since_ms(
            now_ms,
            self.inner.vrc_osc.last_input_ms.load(Ordering::Relaxed),
        );
        let last_tracking_elapsed_ms = tracking
            .then(|| self.inner.vrc_osc.last_tracking_ms.load(Ordering::Relaxed))
            .and_then(|ms| elapsed_since_ms(now_ms, ms));
        let last_frame_sent_elapsed_ms = tracking
            .then(|| {
                self.inner
                    .vrc_osc
                    .last_frame_sent_ms
                    .load(Ordering::Relaxed)
            })
            .and_then(|ms| elapsed_since_ms(now_ms, ms));

        let input_state =
            osc_input_state(enabled, input_error.as_deref(), port, last_input_elapsed_ms);

        let tracking_data_state = if !tracking {
            VrchatOscTrackingDataState::Unknown
        } else if last_tracking_elapsed_ms.is_some_and(|ms| ms <= TRACKING_TIMEOUT_MS) {
            VrchatOscTrackingDataState::Received
        } else if last_input_elapsed_ms.is_some_and(|ms| ms <= PRESENCE_TIMEOUT_MS) {
            VrchatOscTrackingDataState::DisabledInVrchat
        } else {
            VrchatOscTrackingDataState::Unknown
        };

        let (output_state, output_address, output_port, target_source) = match (tracking, target) {
            (true, Some((addr, auto_src))) => (
                "ready",
                Some(addr.ip().to_string()),
                Some(addr.port()),
                if auto_src { "auto" } else { "manual" },
            ),
            _ => ("idle", None, None, "none"),
        };

        let oscquery_state = if !enabled || !use_oscquery {
            "disabled"
        } else if oscquery_addr.is_none() || !self.inner.vrc_osc.mdns_available() {
            "error"
        } else if !discovered_targets.is_empty() {
            "found"
        } else {
            "searching"
        };

        VrchatOscStatusSnapshot {
            enabled,
            avatar_id,
            avatar_eye_height_m,
            headset_height_m,
            wrist_distance_m,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            tracking_data_state,
            last_tracking_elapsed_ms,
            output_state,
            output_address,
            output_port,
            target_source,
            last_frame_sent_elapsed_ms,
            oscquery_state,
            oscquery_port: oscquery_addr.map(|a| a.port()),
            discovered_targets,
        }
    }

    /// Selects an active discovered VRChat OSCQuery target by instance ID.
    pub fn select_vrchat_osc_target(&self, target_id: &str) -> Result<(), String> {
        let addr = self.inner.vrc_osc.select_target(target_id)?;
        self.inner.logs.info(
            "oscquery",
            format!("Selected VRChat OSC target '{target_id}' ({addr})"),
        );
        Ok(())
    }

    /// Returns live VMC input, output, and VRM avatar offset status.
    #[must_use]
    pub fn vmc_status(&self) -> VmcStatusSnapshot {
        let persisted = self.persistent_snapshot();
        let enabled = persisted.settings().vmc_enabled();
        let now_ms = (self.inner.control.now().as_duration().as_millis() as u64).max(1);

        let port = self.inner.vmc.listening_port.load(Ordering::Relaxed);
        let input_error = self
            .inner
            .vmc
            .input_error
            .lock()
            .expect("vmc input error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let output_target = *self
            .inner
            .vmc
            .output_target
            .lock()
            .expect("vmc output target lock poisoned");
        let output_error = self
            .inner
            .vmc
            .output_error
            .lock()
            .expect("vmc output error lock poisoned")
            .as_deref()
            .map(str::to_owned);
        let last_input_elapsed_ms =
            elapsed_since_ms(now_ms, self.inner.vmc.last_input_ms.load(Ordering::Relaxed));
        let last_frame_sent_elapsed_ms = elapsed_since_ms(
            now_ms,
            self.inner.vmc.last_frame_sent_ms.load(Ordering::Relaxed),
        );

        let input_state =
            osc_input_state(enabled, input_error.as_deref(), port, last_input_elapsed_ms);

        let (output_state, output_address, output_port) = if !enabled {
            ("idle", None, None)
        } else if output_error.is_some() {
            (
                "error",
                output_target.map(|addr| addr.ip().to_string()),
                output_target.map(|addr| addr.port()),
            )
        } else if let Some(addr) = output_target {
            ("ready", Some(addr.ip().to_string()), Some(addr.port()))
        } else {
            ("idle", None, None)
        };

        let (vrm_state, vrm_error) = match &*self
            .inner
            .vmc
            .vrm_status
            .lock()
            .expect("vmc vrm status lock poisoned")
        {
            bridges::VmcVrmStatus::None => ("none", None),
            bridges::VmcVrmStatus::Loaded => ("loaded", None),
            bridges::VmcVrmStatus::Error(err) => ("error", Some(err.to_string())),
        };

        VmcStatusSnapshot {
            enabled,
            input_state,
            input_port: (port != 0).then_some(port),
            input_error,
            last_input_elapsed_ms,
            output_state,
            output_address,
            output_port,
            output_error,
            last_frame_sent_elapsed_ms,
            vrm_state,
            vrm_error,
        }
    }

    #[inline]
    pub(crate) fn vrc_osc(&self) -> &bridges::VrchatOscSharedState {
        &self.inner.vrc_osc
    }

    #[inline]
    pub(crate) fn vrchat_osc_output(&self) -> Option<SocketAddr> {
        // Forced OSCQuery enables legacy pose ingress, not tracker transmission.
        if self.inner.force_oscquery && !self.persistent_snapshot().settings().vrchat_osc_enabled()
        {
            return None;
        }
        self.inner.vrc_osc.current_output()
    }

    #[inline]
    pub(crate) fn record_vrc_osc_input(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_input(at);
    }

    #[inline]
    pub(crate) fn record_vrc_osc_tracking(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_tracking(at);
    }

    #[inline]
    pub(crate) fn record_vrc_osc_frame_sent(&self, at: CaptureTime) {
        self.inner.vrc_osc.record_frame_sent(at);
    }

    #[inline]
    pub(crate) fn record_vmc_input(&self, at: CaptureTime) {
        self.inner.vmc.record_input(at);
    }

    #[inline]
    pub(crate) fn record_vmc_frame_sent(&self, at: CaptureTime) {
        self.inner.vmc.record_frame_sent(at);
    }

    #[inline]
    pub(crate) fn record_vmc_output_error(&self, err: String) {
        self.inner.vmc.record_output_error(err);
    }

    #[inline]
    pub(crate) fn clear_vmc_output_error(&self) {
        self.inner.vmc.clear_output_error();
    }

    /// Clears retained in-memory server log entries.
    pub fn clear_logs(&self) {
        self.inner.logs.clear();
    }

    #[cfg(test)]
    pub(crate) fn control(&self) -> &Arc<Control> {
        &self.inner.control
    }

    /// Returns the latest applied configuration, without waiting for the debounced disk write.
    #[must_use]
    pub fn persistent_snapshot(&self) -> PersistentSnapshot {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .clone()
    }

    /// Last failed snapshot revision, or zero if none failed. A later durable revision takes precedence.
    #[must_use]
    pub fn failed_save_revision(&self) -> Revision {
        Revision(
            self.inner
                .control
                .failed_save_revision
                .load(Ordering::Relaxed),
        )
    }

    /// Returns the active user profile's eye height in metres without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn user_eye_height(&self) -> f32 {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .user()
            .user_height
    }

    /// Returns whether the SteamVR driver output is enabled in the active settings profile
    /// without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn driver_enabled(&self) -> bool {
        self.inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .driver_enabled()
    }

    /// Returns the monotonic generation counter bumped whenever persisted settings or profiles change.
    #[must_use]
    pub(crate) fn persisted_generation(&self) -> u64 {
        self.inner.control.persisted_gen.load(Ordering::Acquire)
    }

    /// The last revision excludes telemetry-only updates, even in fast overview mode.
    pub(crate) fn driver_overview(&self) -> (Revision, Arc<OverviewSnapshot>, Revision) {
        let guard = self.inner.overview.lock().expect("overview lock poisoned");
        (guard.0, Arc::clone(&guard.1), guard.2)
    }

    /// Returns SteamVR input health independently of the tracker's `driverBindings` handshake.
    #[must_use]
    pub fn bindings_provider_health(&self) -> crate::bindings_provider::BindingsProviderHealth {
        self.inner
            .bindings_provider_health
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn bindings_provider_auto_start(&self) -> bool {
        self.inner
            .bindings_provider_auto_start
            .load(Ordering::Acquire)
    }

    #[cfg(any(target_os = "linux", windows))]
    pub(crate) fn weak_handle(&self) -> impl Fn() -> Option<Self> + Send + 'static + use<> {
        let weak = Arc::downgrade(&self.inner);
        move || weak.upgrade().map(|inner| Self { inner })
    }

    /// Records the last startup-setting failure separately from input polling.
    pub fn report_steamvr_autolaunch(&self, error: Option<&str>) {
        if let Some(error) = error {
            self.push_log(
                LogLevel::Error,
                "steamvr",
                format!("SteamVR auto-launch: {error}"),
            );
        }
        if let Ok(mut health) = self.inner.bindings_provider_health.write() {
            health.autolaunch_error = error.map(str::to_owned);
        }
    }

    pub fn set_bindings_provider_auto_start(&self, enabled: bool) {
        if self
            .inner
            .bindings_provider_auto_start
            .swap(enabled, Ordering::AcqRel)
            == enabled
        {
            return;
        }
        if cfg!(any(target_os = "linux", windows)) {
            self.inner
                .bindings_provider_clear_override
                .store(true, Ordering::Release);
            self.inner.control.wake_observer();
        }
    }

    pub fn control_bindings_provider(
        &self,
        cmd: crate::bindings_provider::BindingsProviderCommand,
    ) {
        if cmd == crate::bindings_provider::BindingsProviderCommand::Disable {
            self.inner
                .bindings_provider_auto_start
                .store(false, Ordering::Release);
        }
        if !cfg!(any(target_os = "linux", windows)) {
            return;
        }
        if let Ok(mut slot) = self.inner.bindings_provider_cmd.lock() {
            *slot = Some(PendingBindingsCommand {
                command: cmd,
                reply: None,
            });
        }
        self.inner.control.wake_observer();
    }

    /// Sends a manual bindings provider command and waits up to `timeout` for the observer
    /// thread to apply and reconcile it.
    pub fn control_bindings_provider_and_wait(
        &self,
        cmd: crate::bindings_provider::BindingsProviderCommand,
        timeout: Duration,
    ) -> Result<(), String> {
        if !self.inner.observer_running.load(Ordering::Acquire) {
            return Err("SteamVR shortcut monitor is unavailable".into());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut slot = self
                .inner
                .bindings_provider_cmd
                .lock()
                .map_err(|_| "SteamVR shortcut monitor is unavailable")?;
            if let Some(pending) = slot.as_ref().filter(|pending| !pending.expired()) {
                return Err(format!(
                    "SteamVR shortcut command {:?} is already pending",
                    pending.command
                ));
            }
            *slot = Some(PendingBindingsCommand {
                command: cmd,
                reply: Some((Instant::now() + timeout, tx)),
            });
        }
        self.inner.control.wake_observer();
        rx.recv_timeout(timeout).map_err(|err| match err {
            mpsc::RecvTimeoutError::Timeout => "SteamVR shortcut command timed out".to_owned(),
            mpsc::RecvTimeoutError::Disconnected => "SteamVR shortcut monitor stopped".to_owned(),
        })
    }

    #[must_use]
    pub fn is_steamvr_running(&self) -> bool {
        self.inner.steamvr_running.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn steamvr_exit_generation(&self) -> u64 {
        self.inner.steamvr_exit_generation.load(Ordering::Acquire)
    }

    fn overview(&self) -> (Revision, Arc<OverviewSnapshot>) {
        let overview = self.inner.overview.lock().expect("overview lock poisoned");
        (overview.0, Arc::clone(&overview.1))
    }

    fn admit_ticketed(
        &self,
        make_input: impl FnOnce(NonZeroU64) -> WorldInput,
    ) -> Result<CommandTicket, CommandError> {
        let control = &self.inner.control;
        let mut state = control.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || control.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        let ticket_id = state.next_ticket;
        let input = make_input(ticket_id);
        let Ok(Admission::Accepted(stamp)) = state.ring.admit(control.now(), input) else {
            return Err(CommandError::Busy);
        };
        let (sender, reply) = mpsc::channel();
        self.inner
            .tickets
            .lock()
            .expect("ticket lock poisoned")
            .insert(ticket_id, sender);
        state.next_ticket = ticket_id
            .checked_add(1)
            .expect("command ticket IDs exhausted");
        state.accepted(stamp.at);
        control.ready.notify_one();
        Ok(CommandTicket { reply })
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit_command(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.admit_ticketed(|ticket_id| WorldInput::Command { ticket_id, command })
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.submit_command(command)
    }

    /// Opens a temporary pairing window for one MAC or legacy host, or any device with `None`.
    ///
    /// The window is capped at [`WIFI_DISCOVERY_WINDOW`]. This does not change the
    /// durable allowlist; use [`Command::AllowWifiDevice`] for a persistent approval.
    ///
    /// # Errors
    /// Returns [`CommandError::ShuttingDown`] if the server has stopped accepting work.
    pub fn allow_wifi_device(
        &self,
        mac_or_any: Option<&str>,
        duration: Duration,
    ) -> Result<(), CommandError> {
        let control = &self.inner.control;
        let mut access = control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        if control.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        access.grant(mac_or_any, duration);
        drop(access);
        control.unignore_wifi_device(mac_or_any);
        if let Some(id) = mac_or_any {
            control.clear_pending_wifi(id);
        }
        Ok(())
    }

    /// Lets background listeners detect an external reset without cloning AutoBone results.
    #[must_use]
    pub fn step_attempt_id(&self) -> u64 {
        self.inner
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .step_attempt_id
    }

    /// Registers one observer for this server's lifetime. Read the snapshot after
    /// registration and after each wake, since consecutive changes may coalesce.
    #[must_use]
    pub fn wake_on_calibration_change(&self, thread: std::thread::Thread) -> bool {
        self.inner.calibration_observer.set(thread).is_ok()
    }

    /// Age of the last solve, even when the calibration phase hasn't changed.
    #[must_use]
    pub fn latest_pose_age(&self) -> Option<Duration> {
        let solved_at = self.with_latest_pose(|pose| pose.map(|frame| frame.solved_at.0))?;
        Some(
            self.inner
                .control
                .now()
                .checked_since(solved_at)
                .unwrap_or_default(),
        )
    }

    /// Returns the latest calibration jobs and tracked physical bone mask.
    #[must_use]
    pub fn calibration_status(&self) -> CalibrationStatusSnapshot {
        self.inner
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .clone()
    }

    /// Returns the cached connection health snapshot alongside the current monotonic and Unix clocks.
    #[must_use]
    pub fn connection_health_with_clock(&self) -> (ConnectionHealthSnapshot, MonoTime, u64) {
        let snapshot = self
            .inner
            .connection_health
            .lock()
            .expect("connection health lock poisoned")
            .clone();
        let now_mono = self.inner.control.now();
        let now_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        (snapshot, now_mono, now_unix_ms)
    }

    /// Returns retained server log entries in chronological order.
    #[must_use]
    pub fn logs(&self) -> Vec<LogEntry> {
        self.inner.logs.snapshot()
    }

    /// Returns a monotonic revision counter for the server log ring buffer.
    #[must_use]
    pub fn logs_revision(&self) -> u64 {
        self.inner.logs.revision()
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn log_buffer(&self) -> Arc<ServerLogBuffer> {
        Arc::clone(&self.inner.logs)
    }

    /// Records a structured log entry in the shared server buffer.
    pub fn push_log(
        &self,
        level: LogLevel,
        source: impl Into<Box<str>>,
        message: impl Into<Box<str>>,
    ) {
        self.inner.logs.push(level, source, message);
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/`.
    pub fn export_logs(&self, min_level: Option<LogLevel>) -> io::Result<PathBuf> {
        let path = self
            .inner
            .logs
            .export_to_dir(&self.inner.config_dir, min_level)?;
        self.inner
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Exports either a specific viewed log file or selected log sources (including historical and
    /// external driver/provider logs) into `<config_dir>/logs/`.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<LogLevel>,
        source_filter: Option<&str>,
        file_id: Option<&str>,
    ) -> io::Result<PathBuf> {
        let path = crate::server_logs::export_log_bundle(
            &self.inner.config_dir,
            &self.inner.logs,
            min_level,
            source_filter,
            file_id,
        )?;
        self.inner
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Evaluates VRChat IK settings against the active profile and tracked bones.
    /// Returns `None` when VRChat is not installed or unsupported on this platform.
    #[must_use]
    pub fn vrc_warnings(&self) -> Option<Vec<VrcWarningReport>> {
        let values = read_system_vrc_config()?;
        let snapshot = self.persistent_snapshot();
        let overview = self.overview_snapshot();
        // Include all assigned trackers (SteamVR/VRChat/VMC controllers + physical trackers)
        // to match upstream `vrchat/module.kt`.
        let assigned_bones_mask = overview
            .trackers
            .iter()
            .filter(|row| row.status.is_present())
            .filter_map(|row| row.assigned_bone)
            .fold(0u64, |mask, bone| mask | (1u64 << bone.index()));
        let muted = snapshot.settings().muted_vrc_warnings();
        Some(evaluate_vrc_warnings(
            &values,
            snapshot.user(),
            assigned_bones_mask,
            &muted,
        ))
    }

    /// Returns the most recently observed IP address for each connected UDP tracker device.
    #[must_use]
    pub fn udp_peer_addrs(&self) -> BTreeMap<Box<str>, IpAddr> {
        self.inner
            .control
            .udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .iter()
            .map(|(id, state)| (id.clone(), state.ip))
            .collect()
    }

    /// Returns the current BVH recording status and any open/write/overflow error.
    #[must_use]
    pub fn bvh_status(&self) -> BvhRecordingStatus {
        self.inner
            .bvh_status
            .lock()
            .expect("BVH status lock poisoned")
            .clone()
    }

    /// Atomically applies an imported configuration bundle to the running engine and disk store.
    pub fn import_config(&self, payload: ImportedConfigPayload) -> HostResult<()> {
        let ticket = self.admit_ticketed(|ticket_id| WorldInput::ImportConfig {
            ticket_id,
            payload: Box::new(payload),
        })?;
        ticket.wait_blocking().map(|_| ()).map_err(Into::into)
    }

    /// Returns this host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    #[must_use]
    pub fn local_ip(&self) -> Option<IpAddr> {
        if self.inner.control.bind_loopback_only {
            return None;
        }
        let probe = |dest: &str| -> Option<IpAddr> {
            let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
            socket.connect(dest).ok()?;
            let ip = socket.local_addr().ok()?.ip();
            (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
        };
        probe("1.1.1.1:80").or_else(|| probe("10.255.255.255:1"))
    }

    /// Returns unapproved Wi-Fi tracker devices awaiting a user decision.
    #[must_use]
    pub fn pending_wifi_devices(&self) -> Vec<PendingWifiDevice> {
        let now = Instant::now();
        let access = self
            .inner
            .control
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned");
        let mut pending = self
            .inner
            .control
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned");
        pending.retain(|id, (_, seen_at)| {
            now.saturating_duration_since(*seen_at) < WIFI_DISCOVERY_WINDOW
                && !access.allows(id, now)
        });
        pending.values().map(|(device, _)| device.clone()).collect()
    }

    /// Dismisses a pending unapproved Wi-Fi tracker for the remainder of the session.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.inner.control.ignore_wifi_device(id);
    }

    /// Returns the sorted settings and user profile catalog known to the engine.
    #[must_use]
    pub fn profile_catalog(&self) -> ProfileCatalog {
        self.inner
            .profile_catalog
            .lock()
            .expect("profile catalog lock poisoned")
            .clone()
    }

    /// Whether this USB serial has a live SlimeNRF v2 receiver session.
    #[must_use]
    pub fn supports_hid_firmware(&self, dongle: &str) -> bool {
        self.inner.hid_firmware.supports(dongle)
    }

    /// Queries the receiver itself or a paired tracker (slot and display-order address).
    /// Missing or full routes return `None`; errors and timeouts disconnect the reply.
    #[must_use]
    pub fn query_hid_firmware(
        &self,
        dongle: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<dangofbt_protocol::hid::FirmwareInfo>> {
        self.inner.hid_firmware.query(dongle, tracker)
    }

    /// Returns the shared firmware staging and OTA upload manager.
    #[must_use]
    pub fn firmware(&self) -> &FirmwareManager {
        &self.inner.firmware
    }

    /// Discovers OTA-eligible UDP trackers and ESP serial ports.
    #[must_use]
    pub fn firmware_targets(&self) -> Vec<FirmwareTargetInfo> {
        let overview = self.overview_snapshot();
        let peers = self.udp_peer_addrs();
        self.inner.firmware.discover_targets(&overview, &peers)
    }

    /// Queues ArduinoOTA uploads for one or more targets using a staged artifact.
    pub fn enqueue_firmware_ota(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(HostOtaObserver {
            shared: Arc::clone(&self.inner),
        });
        self.inner.firmware.enqueue_ota(
            targets,
            artifact_id,
            version,
            &overview,
            &self.inner.logs,
            observer,
        )
    }

    /// Retries a failed OTA upload job.
    pub fn retry_firmware_job(&self, job_id: &str) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(HostOtaObserver {
            shared: Arc::clone(&self.inner),
        });
        self.inner
            .firmware
            .retry(job_id, &overview, &self.inner.logs, observer)
    }

    /// Returns the active configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.inner.config_dir
    }

    /// Starts a subscriber-relative stream with the next poll delivering a full baseline.
    #[must_use]
    pub fn subscribe_overview(&self, cadence: OverviewCadence) -> OverviewSubscription {
        let fast_registered = cadence == OverviewCadence::Fast;
        if fast_registered {
            self.inner
                .control
                .fast_subscribers
                .fetch_add(1, Ordering::Relaxed);
        }
        OverviewSubscription {
            engine: self.clone(),
            coalescer: OverviewCoalescer::new(cadence),
            fast_registered,
        }
    }

    /// Takes an atomic baseline and starts reading topology transitions strictly after it.
    #[must_use]
    pub fn subscribe_topology(&self) -> (BridgeTopology, TopologySubscription) {
        let topology = self.inner.topology.lock().expect("topology lock poisoned");
        let (initial, cursor) = topology.subscribe();
        (
            initial.clone(),
            TopologySubscription {
                engine: self.clone(),
                cursor,
            },
        )
    }

    /// Returns the host's current monotonic clock in milliseconds, matching `TelemetrySample::Imu::t_ms`.
    #[must_use]
    pub fn now_ms(&self) -> f64 {
        self.inner.control.now().as_duration().as_secs_f64() * 1_000.0
    }

    /// Appends retained samples, advances the cursor, and returns the number overwritten.
    pub fn read_telemetry_ring(
        &self,
        topic: &TelemetryTopic,
        cursor: &mut u64,
        out: &mut Vec<TelemetrySample>,
    ) -> u32 {
        let rings = self
            .inner
            .telemetry
            .lock()
            .expect("telemetry lock poisoned");
        let Some(ring) = rings.get(topic) else {
            return 0;
        };
        let oldest = ring.next - ring.samples.len() as u64;
        let skipped = oldest.saturating_sub(*cursor);
        if *cursor < ring.next {
            let start = cursor.saturating_sub(oldest) as usize;
            out.extend(ring.samples.range(start..).cloned());
            *cursor = ring.next;
        }
        u32::try_from(skipped).unwrap_or(u32::MAX)
    }
}
