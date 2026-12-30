use std::collections::BTreeMap;
use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(any(feature = "bvh", feature = "dev-tools"))]
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::Duration;

#[cfg(feature = "bridge-osc")]
use dangofbt_bridge_osc::{
    VrcWarningReport, VrchatOscSharedState, evaluate_vrc_warnings, read_system_vrc_config,
};
#[cfg(feature = "bridge-vmc")]
use dangofbt_bridge_vmc::VmcSharedState;
#[cfg(feature = "device-ota")]
use dangofbt_device_tools::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
};
use dangofbt_domain::{
    Command, CommandError, GameOffsets, MonoTime, ProfileEpoch, Revision, TrackerKey,
};
use dangofbt_engine::{
    CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionHealthSnapshot, ImportedConfigPayload,
    OverviewCadence, ProfileCatalog,
};
#[cfg(not(feature = "bridge-osc"))]
use dangofbt_host_core::VrchatOscTrackingDataState;
use dangofbt_host_core::{
    BindingsProviderCommand, BindingsProviderHealth, BvhRecordingStatus, CaptureStatus,
    CommandTicket, CoreHandle, DriverFallbackStatusSnapshot, HostResult, LogEntry, LogLevel,
    OverviewSubscription, PendingWifiDevice, ServerLogBuffer, TelemetrySample, TelemetryTopic,
    TopologySubscription, TrackerRadioSample, VmcStatusSnapshot, VrchatOscStatusSnapshot,
};
use dangofbt_state::{BridgeTopology, OverviewSnapshot, PersistentSnapshot};
#[cfg(feature = "steamvr")]
use dangofbt_steamvr::BindingsProviderStateHandle;
#[cfg(feature = "transport-slimenrf-legacy-ext")]
use dangofbt_transport_slimenrf::FirmwareRoutes;
#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
use dangofbt_transport_slimenrf::HidTap;

#[cfg(feature = "device-mgmt")]
use std::sync::{RwLock, RwLockReadGuard};

#[cfg(feature = "device-mgmt")]
use crate::{
    CalibrationSessionSnapshot, DeviceAction, DeviceActionError, DeviceActionOutcome,
    DeviceManagementProvider, DeviceManagementSnapshot, DeviceOperationCoordinator,
    FrozenTrackerTarget, HidConsoleLogLevel, HidConsoleManager, HidConsoleTrace,
    HidConsoleTransport, HidLogDirection, HidLogSource, SensorCalibrationKind,
    SensorCalibrationProvider, SlimeNrfProvider,
};

#[cfg(feature = "device-mgmt")]
#[derive(Debug)]
struct ReceiverServices {
    provider: Option<SlimeNrfProvider>,
    console: Arc<HidConsoleManager>,
}

/// The provider borrows the console registry by Arc, but opening and closing require exclusive access.
#[cfg(feature = "device-mgmt")]
#[derive(Debug, Clone)]
pub(super) struct ManagedSlimeNrf(Arc<RwLock<ReceiverServices>>);

#[cfg(feature = "device-mgmt")]
impl ManagedSlimeNrf {
    pub(super) fn new(provider: SlimeNrfProvider) -> Self {
        let console = Arc::new(HidConsoleManager::new());
        Self(Arc::new(RwLock::new(ReceiverServices {
            provider: Some(provider.with_hid_console(Arc::clone(&console))),
            console,
        })))
    }

    fn with_provider<T>(
        &self,
        run: impl FnOnce(&SlimeNrfProvider) -> Result<T, DeviceActionError>,
    ) -> Result<T, DeviceActionError> {
        let services = self.0.read().expect("receiver services");
        run(services
            .provider
            .as_ref()
            .ok_or(DeviceActionError::NotConnected)?)
    }

    fn edit_console(
        &self,
        edit: impl FnOnce(&mut HidConsoleManager) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut services = self.0.write().expect("receiver services");
        let provider = services
            .provider
            .take()
            .ok_or(io::ErrorKind::NotConnected)?
            .with_hid_console(Arc::default());
        // A background RSSI scan retains the registry until it reads the final response.
        let result = Arc::get_mut(&mut services.console)
            .ok_or_else(|| io::Error::new(io::ErrorKind::WouldBlock, "HID console in use"))
            .and_then(edit);
        services.provider = Some(provider.with_hid_console(Arc::clone(&services.console)));
        result
    }

    pub(super) fn shutdown(&self) -> io::Result<()> {
        let mut services = self.0.write().expect("receiver services");
        services.provider.take();
        let console = std::mem::take(&mut services.console);
        drop(services);
        if let Some(mut console) = Arc::into_inner(console) {
            console.shutdown()?;
        }
        Ok(())
    }
}

#[cfg(feature = "device-mgmt")]
impl DeviceManagementProvider for ManagedSlimeNrf {
    fn name(&self) -> &str {
        "slimenrf"
    }

    fn inspect(&self) -> Result<DeviceManagementSnapshot, DeviceActionError> {
        self.with_provider(SlimeNrfProvider::inspect)
    }

    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        action: DeviceAction,
    ) -> Result<DeviceActionOutcome, DeviceActionError> {
        self.with_provider(|provider| provider.execute(coordinator, action))
    }

    fn calibration_provider(&self) -> Option<&dyn SensorCalibrationProvider> {
        Some(self)
    }
}

#[cfg(feature = "device-mgmt")]
impl SensorCalibrationProvider for ManagedSlimeNrf {
    fn start_calibration(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: FrozenTrackerTarget,
        kind: SensorCalibrationKind,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError> {
        self.with_provider(|p| p.calibration().start_calibration(coordinator, target, kind))
    }

    fn calibration_session(
        &self,
        session_id: u64,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError> {
        self.with_provider(|p| p.calibration().calibration_session(session_id))
    }

    fn stop_observation(
        &self,
        session_id: u64,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError> {
        self.with_provider(|p| p.calibration().stop_observation(session_id))
    }
}

#[cfg(feature = "device-mgmt")]
struct ConsoleRead<'a>(RwLockReadGuard<'a, ReceiverServices>);

#[cfg(feature = "device-mgmt")]
impl std::ops::Deref for ConsoleRead<'_> {
    type Target = HidConsoleManager;

    fn deref(&self) -> &Self::Target {
        &self.0.console
    }
}

/// Feature-gated optional host service state attached to [`EngineHandle`].
#[derive(Debug)]
pub(super) struct HostServices {
    pub(super) save_flusher: super::saver::SaveFlusher,
    #[cfg(feature = "transport-hid-forward")]
    pub(super) forwarding: Arc<crate::hid_forward::Forwarding>,
    #[cfg(feature = "bridge-osc")]
    pub(super) vrc_osc: Arc<VrchatOscSharedState>,
    #[cfg(feature = "bridge-vmc")]
    pub(super) vmc: Arc<VmcSharedState>,
    #[cfg(feature = "device-ota")]
    pub(super) firmware: Arc<FirmwareManager>,
    #[cfg(any(
        feature = "device-mgmt",
        feature = "device-uf2",
        feature = "device-opendfu",
        feature = "remote-firmware"
    ))]
    pub(super) unified_firmware: Arc<crate::UnifiedFirmwareHub>,
    #[cfg(feature = "device-mgmt")]
    pub(super) device_management: Arc<crate::DeviceManagementHub>,
    #[cfg(feature = "device-mgmt")]
    pub(super) slimenrf: ManagedSlimeNrf,
    #[cfg(feature = "device-mgmt")]
    pub(super) hid_control: Arc<crate::ReceiverControlRoutes>,
    #[cfg(feature = "device-mgmt")]
    pub(super) hid_log: Arc<crate::HidLogBus>,
    #[cfg(feature = "dev-tools")]
    pub(super) hid_log_service: Mutex<crate::HidLogService>,
    #[cfg(feature = "dev-tools")]
    pub(super) raw_capture: Mutex<Option<crate::RawCaptureSession>>,
    #[cfg(feature = "dev-tools")]
    pub(super) vqf_replay: Mutex<Option<crate::VqfReplaySession>>,
    #[cfg(feature = "transport-slimenrf-legacy-ext")]
    pub(super) hid_firmware: Arc<FirmwareRoutes>,
    #[cfg(any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    ))]
    pub(super) hid_tap: HidTap,
    #[cfg(feature = "bvh")]
    pub(super) bvh_status: Arc<Mutex<BvhRecordingStatus>>,
    #[cfg(feature = "steamvr")]
    pub(super) bindings_provider: BindingsProviderStateHandle,
}

/// Read-only snapshots and command submission, with no hardware injection capability.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    pub(super) core: CoreHandle,
    pub(super) services: Arc<HostServices>,
}

#[cfg(all(feature = "device-mgmt", feature = "hid"))]
fn selected_console<'a>(
    consoles: &'a [crate::HidConsoleInfo],
    serial: &str,
) -> io::Result<&'a crate::HidConsoleInfo> {
    let serial = serial.trim();
    if serial.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing receiver USB serial",
        ));
    }
    let mut matches = consoles.iter().filter(|info| {
        info.serial
            .as_deref()
            .is_some_and(|s| s.trim().eq_ignore_ascii_case(serial))
    });
    let info = matches
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "receiver console not found"))?;
    if matches.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "multiple receiver consoles have the same USB serial",
        ));
    }
    Ok(info)
}

impl EngineHandle {
    /// Per-machine forwarding is kept out of the recorded engine and profiles.
    #[cfg(feature = "transport-hid-forward")]
    pub fn hid_forwarding(&self) -> Arc<crate::hid_forward::Forwarding> {
        Arc::clone(&self.services.forwarding)
    }

    /// Raw HID forwarding registry for the HID receivers this host has open.
    #[cfg(any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    ))]
    #[must_use]
    pub fn hid_tap(&self) -> HidTap {
        self.services.hid_tap.clone()
    }

    /// The same receiver routes used by device commands, calibration and ESB updates.
    /// With host HID disabled, pass these to `HidReceiverLoop::with_control_routes` to opt in.
    #[cfg(feature = "device-mgmt")]
    #[must_use]
    pub fn hid_control_routes(&self) -> Arc<crate::ReceiverControlRoutes> {
        Arc::clone(&self.services.hid_control)
    }

    #[cfg(feature = "device-mgmt")]
    #[must_use]
    pub fn hid_log_bus(&self) -> Arc<crate::HidLogBus> {
        Arc::clone(&self.services.hid_log)
    }

    /// Borrow for a snapshot or command; release before opening, closing or stopping the server.
    #[cfg(feature = "device-mgmt")]
    pub fn hid_console_manager(&self) -> impl std::ops::Deref<Target = HidConsoleManager> + '_ {
        ConsoleRead(self.services.slimenrf.0.read().expect("receiver services"))
    }

    #[cfg(feature = "device-mgmt")]
    fn console_trace(&self, source: HidLogSource) -> HidConsoleTrace {
        let bus = self.hid_log_bus();
        Arc::new(move |out, bytes| {
            let direction = if out {
                HidLogDirection::Out
            } else {
                HidLogDirection::In
            };
            bus.record_report(source.clone(), direction, bytes, None);
        })
    }

    /// Opens a physical USB console by serial, including its handshake in the host HID log.
    #[cfg(all(feature = "device-mgmt", feature = "hid"))]
    pub fn open_hid_console(&self, serial: &str, level: HidConsoleLogLevel) -> io::Result<()> {
        self.services.slimenrf.edit_console(|manager| {
            if manager
                .snapshot(serial)
                .is_some_and(|s| s.state == crate::HidConsoleSessionState::Active)
            {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "receiver console is already open",
                ));
            }
            let consoles = manager.list_available();
            let info = selected_console(&consoles, serial)?;
            let transport = crate::HidApiConsoleTransport::open(info)?;
            let trace = self.console_trace(HidLogSource::console(
                info.serial.as_deref(),
                Some((info.vid, info.pid)),
            ));
            manager.open_transport(transport, level, Some(trace))
        })
    }

    #[cfg(feature = "device-mgmt")]
    pub fn open_hid_console_transport(
        &self,
        transport: impl HidConsoleTransport,
        level: HidConsoleLogLevel,
    ) -> io::Result<()> {
        self.services.slimenrf.edit_console(|manager| {
            let trace = self.console_trace(HidLogSource::console(transport.serial_number(), None));
            manager.open_transport(transport, level, Some(trace))
        })
    }

    #[cfg(feature = "device-mgmt")]
    pub fn close_hid_console(&self, serial: &str) -> io::Result<()> {
        self.services
            .slimenrf
            .edit_console(|manager| manager.close(serial))
    }

    #[cfg(feature = "device-mgmt")]
    #[must_use]
    pub fn device_management(&self) -> &crate::DeviceManagementHub {
        &self.services.device_management
    }

    #[cfg(feature = "dev-tools")]
    pub fn hid_log_service(&self) -> &Mutex<crate::HidLogService> {
        &self.services.hid_log_service
    }

    /// Use the device management coordinator when starting a capture.
    #[cfg(feature = "dev-tools")]
    pub fn raw_capture(&self) -> &Mutex<Option<crate::RawCaptureSession>> {
        &self.services.raw_capture
    }

    #[cfg(feature = "dev-tools")]
    pub fn vqf_replay(&self) -> &Mutex<Option<crate::VqfReplaySession>> {
        &self.services.vqf_replay
    }

    /// Returns the underlying protocol-agnostic [`CoreHandle`].
    #[inline]
    #[must_use]
    pub fn core(&self) -> &CoreHandle {
        &self.core
    }

    /// Starts with the next sealed batch. File creation and writes run on the recorder.
    pub fn start_capture(&self, path: PathBuf, build: String) -> Result<(), String> {
        self.core.start_capture(path, build)
    }

    /// Includes the next seal so commands already admitted are never lost.
    pub fn stop_capture(&self) -> Result<(), String> {
        self.core.stop_capture()
    }

    #[must_use]
    pub fn capture_status(&self) -> CaptureStatus {
        self.core.capture_status()
    }

    /// Borrows the latest solved pose without blocking the solver. Stage needed data promptly.
    pub fn with_latest_pose<R>(
        &self,
        f: impl FnOnce(Option<&dangofbt_domain::PoseFrame>) -> R,
    ) -> R {
        self.core.with_latest_pose(f)
    }

    #[must_use]
    pub fn effective_game_offsets(&self, epoch: ProfileEpoch) -> GameOffsets {
        self.core.effective_game_offsets(epoch)
    }

    /// Checks the editor's avatar against the one currently driving game outputs.
    #[must_use]
    pub fn is_game_avatar(&self, id: Option<&str>) -> bool {
        self.core.is_game_avatar(id)
    }

    /// Return to general proportions until another avatar change arrives.
    pub fn clear_game_avatar(&self) {
        #[cfg(feature = "bridge-osc")]
        {
            self.services.vrc_osc.forget_avatar();
            self.core.control().wake_desktop_ipc_for_pose();
        }
        #[cfg(not(feature = "bridge-osc"))]
        {
            self.core.clear_game_avatar();
        }
    }

    /// `None`, a game settings change, or switching avatar or profile restores saved offsets.
    pub fn preview_game_offsets(
        &self,
        epoch: ProfileEpoch,
        offsets: Option<GameOffsets>,
    ) -> Result<(), String> {
        self.core.preview_game_offsets(epoch, offsets)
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
        self.core.with_latest_pose_and_fallback(f)
    }

    /// Converts an engine `MonoTime` into the host's shared OS monotonic nanosecond clock domain.
    #[must_use]
    pub fn mono_to_os_ns(&self, mono: MonoTime) -> u64 {
        self.core.mono_to_os_ns(mono)
    }

    /// Controller skeletons needing reconnection: bit 0 is left, bit 1 is right.
    #[must_use]
    pub fn native_hand_missing(&self) -> u8 {
        self.core.native_hand_missing()
    }

    /// Returns the latest low-frequency controller tracking fallback runtime status snapshot.
    #[must_use]
    pub fn driver_fallback_status(&self) -> DriverFallbackStatusSnapshot {
        self.core.driver_fallback_status()
    }

    /// Returns the most recently published overview snapshot.
    #[must_use]
    pub fn latest_overview(&self) -> OverviewSnapshot {
        self.core.latest_overview()
    }

    /// Shares immutable tracker and receiver rows, including their latest hardware reports.
    #[must_use]
    pub fn overview_snapshot(&self) -> Arc<OverviewSnapshot> {
        self.core.overview_snapshot()
    }

    /// Returns both the overview revision watermark and shared snapshot without cloning rows.
    #[must_use]
    pub fn overview_with_revision(&self) -> (Revision, Arc<OverviewSnapshot>) {
        self.core.overview_with_revision()
    }

    /// Acquires one fast-overview projection lease for the UI.
    pub fn acquire_ui_fast_overview(&self) {
        self.core.acquire_ui_fast_overview();
    }

    /// Releases one fast-overview projection lease acquired with [`Self::acquire_ui_fast_overview`].
    pub fn release_ui_fast_overview(&self) {
        self.core.release_ui_fast_overview();
    }

    /// Returns the latest rich checklist evaluation details.
    #[must_use]
    pub fn checklist_snapshot(&self) -> ChecklistSnapshot {
        self.core.checklist_snapshot()
    }

    /// Returns live VRChat OSC input, tracking-data, output, and OSCQuery status.
    #[must_use]
    pub fn vrchat_osc_status(&self) -> VrchatOscStatusSnapshot {
        #[cfg(feature = "bridge-osc")]
        {
            self.services.vrc_osc.status_snapshot(&self.core)
        }
        #[cfg(not(feature = "bridge-osc"))]
        {
            VrchatOscStatusSnapshot {
                enabled: false,
                avatar_id: None,
                avatar_eye_height_m: None,
                headset_height_m: None,
                wrist_distance_m: None,
                input_state: "idle",
                input_port: None,
                input_error: None,
                last_input_elapsed_ms: None,
                tracking_data_state: VrchatOscTrackingDataState::Unknown,
                last_tracking_elapsed_ms: None,
                output_state: "idle",
                output_address: None,
                output_port: None,
                target_source: "none",
                last_frame_sent_elapsed_ms: None,
                oscquery_state: "disabled",
                oscquery_port: None,
                discovered_targets: Vec::new(),
            }
        }
    }

    /// Selects an active discovered VRChat OSCQuery target by instance ID.
    pub fn select_vrchat_osc_target(&self, target_id: &str) -> Result<(), String> {
        #[cfg(feature = "bridge-osc")]
        {
            let addr = self.services.vrc_osc.select_target(target_id)?;
            self.core.log_buffer().info(
                "oscquery",
                format!("Selected VRChat OSC target '{target_id}' ({addr})"),
            );
            Ok(())
        }
        #[cfg(not(feature = "bridge-osc"))]
        {
            let _ = target_id;
            Err("VRChat OSC bridge is not enabled in this build".into())
        }
    }

    /// Returns live VMC input, output, and VRM avatar offset status.
    #[must_use]
    pub fn vmc_status(&self) -> VmcStatusSnapshot {
        #[cfg(feature = "bridge-vmc")]
        {
            let enabled = self.core.persistent_snapshot().settings().vmc_enabled();
            self.services.vmc.status_snapshot(enabled, self.core.now())
        }
        #[cfg(not(feature = "bridge-vmc"))]
        {
            VmcStatusSnapshot {
                enabled: false,
                input_state: "idle",
                input_port: None,
                input_error: None,
                last_input_elapsed_ms: None,
                output_state: "idle",
                output_address: None,
                output_port: None,
                output_error: None,
                last_frame_sent_elapsed_ms: None,
                vrm_state: "none",
                vrm_error: None,
            }
        }
    }

    /// Clears retained in-memory server log entries.
    pub fn clear_logs(&self) {
        self.core.clear_logs();
    }

    /// Returns the latest applied configuration, without waiting for the debounced disk write.
    #[must_use]
    pub fn persistent_snapshot(&self) -> PersistentSnapshot {
        self.core.persistent_snapshot()
    }

    /// Last failed snapshot revision, or zero if none failed. A later durable revision takes precedence.
    #[must_use]
    pub fn failed_save_revision(&self) -> Revision {
        self.core.failed_save_revision()
    }

    /// Returns the active user profile's eye height in metres without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn user_eye_height(&self) -> f32 {
        self.core.user_eye_height()
    }

    /// Returns whether the SteamVR driver output is enabled in the active settings profile
    /// without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn driver_enabled(&self) -> bool {
        self.core.driver_enabled()
    }

    /// Returns SteamVR input health independently of the tracker's `driverBindings` handshake.
    #[must_use]
    pub fn bindings_provider_health(&self) -> BindingsProviderHealth {
        #[cfg(feature = "steamvr")]
        {
            self.services.bindings_provider.health()
        }
        #[cfg(not(feature = "steamvr"))]
        {
            BindingsProviderHealth::default()
        }
    }

    #[must_use]
    pub fn bindings_provider_auto_start(&self) -> bool {
        #[cfg(feature = "steamvr")]
        {
            self.services.bindings_provider.auto_start()
        }
        #[cfg(not(feature = "steamvr"))]
        {
            false
        }
    }

    /// Records the last startup-setting failure separately from input polling.
    pub fn report_steamvr_autolaunch(&self, error: Option<&str>) {
        #[cfg(feature = "steamvr")]
        {
            self.services
                .bindings_provider
                .report_autolaunch(&self.core.log_buffer(), error);
        }
        #[cfg(not(feature = "steamvr"))]
        {
            if let Some(error) = error {
                self.push_log(
                    LogLevel::Error,
                    "steamvr",
                    format!("SteamVR auto-launch: {error}"),
                );
            }
        }
    }

    pub fn set_bindings_provider_auto_start(&self, enabled: bool) {
        #[cfg(feature = "steamvr")]
        {
            self.services
                .bindings_provider
                .set_auto_start(enabled, self.core.control());
        }
        #[cfg(not(feature = "steamvr"))]
        {
            let _ = enabled;
        }
    }

    pub fn control_bindings_provider(&self, cmd: BindingsProviderCommand) {
        #[cfg(feature = "steamvr")]
        {
            self.services
                .bindings_provider
                .control(cmd, self.core.control());
        }
        #[cfg(not(feature = "steamvr"))]
        {
            let _ = cmd;
        }
    }

    /// Sends a manual bindings provider command and waits up to `timeout` for the observer
    /// thread to apply and reconcile it.
    pub fn control_bindings_provider_and_wait(
        &self,
        cmd: BindingsProviderCommand,
        timeout: Duration,
    ) -> Result<(), String> {
        #[cfg(feature = "steamvr")]
        {
            self.services
                .bindings_provider
                .control_and_wait(cmd, timeout, &self.core)
        }
        #[cfg(not(feature = "steamvr"))]
        {
            let _ = (cmd, timeout);
            Err("SteamVR shortcut monitor is unavailable".into())
        }
    }

    #[must_use]
    pub fn is_steamvr_running(&self) -> bool {
        self.core.is_steamvr_running()
    }

    #[must_use]
    pub fn steamvr_exit_generation(&self) -> u64 {
        self.core.steamvr_exit_generation()
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit_command(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.core.submit_command(command)
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.core.submit(command)
    }

    /// Opens a temporary pairing window for one MAC or legacy host, or any device with `None`.
    pub fn allow_wifi_device(
        &self,
        mac_or_any: Option<&str>,
        duration: Duration,
    ) -> Result<(), CommandError> {
        self.core.allow_wifi_device(mac_or_any, duration)
    }

    /// Lets background listeners detect an external reset without cloning AutoBone results.
    #[must_use]
    pub fn step_attempt_id(&self) -> u64 {
        self.core.step_attempt_id()
    }

    /// Registers one observer for this server's lifetime. Read the snapshot after
    /// registration and after each wake, since consecutive changes may coalesce.
    #[must_use]
    pub fn wake_on_calibration_change(&self, thread: std::thread::Thread) -> bool {
        self.core.wake_on_calibration_change(thread)
    }

    /// Age of the last solve, even when the calibration phase hasn't changed.
    #[must_use]
    pub fn latest_pose_age(&self) -> Option<Duration> {
        self.core.latest_pose_age()
    }

    /// Returns the latest calibration jobs and tracked physical bone mask.
    #[must_use]
    pub fn calibration_status(&self) -> CalibrationStatusSnapshot {
        self.core.calibration_status()
    }

    /// Returns the cached connection health snapshot alongside the current monotonic and Unix clocks.
    #[must_use]
    pub fn connection_health_with_clock(&self) -> (ConnectionHealthSnapshot, MonoTime, u64) {
        self.core.connection_health_with_clock()
    }

    /// Returns retained server log entries in chronological order.
    #[must_use]
    pub fn logs(&self) -> Vec<LogEntry> {
        self.core.logs()
    }

    /// Returns a monotonic revision counter for the server log ring buffer.
    #[must_use]
    pub fn logs_revision(&self) -> u64 {
        self.core.logs_revision()
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn log_buffer(&self) -> Arc<ServerLogBuffer> {
        self.core.log_buffer()
    }

    /// Records a structured log entry in the shared server buffer.
    pub fn push_log(
        &self,
        level: LogLevel,
        source: impl Into<Box<str>>,
        message: impl Into<Box<str>>,
    ) {
        self.core.push_log(level, source, message);
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/`.
    pub fn export_logs(&self, min_level: Option<LogLevel>) -> io::Result<PathBuf> {
        self.core.export_logs(min_level)
    }

    /// Exports either a specific viewed log file or selected log sources (including historical and
    /// external driver/provider logs) into `<config_dir>/logs/`.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<LogLevel>,
        source_filter: Option<&str>,
        file_id: Option<&str>,
    ) -> io::Result<PathBuf> {
        self.core
            .export_logs_filtered(min_level, source_filter, file_id)
    }

    /// Evaluates VRChat IK settings against the active profile and tracked bones.
    /// Returns `None` when VRChat is not installed or unsupported on this platform.
    #[cfg(feature = "bridge-osc")]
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
        self.core.udp_peer_addrs()
    }

    /// Returns the current BVH recording status and any open/write/overflow error.
    #[must_use]
    pub fn bvh_status(&self) -> BvhRecordingStatus {
        #[cfg(feature = "bvh")]
        {
            self.services
                .bvh_status
                .lock()
                .expect("BVH status lock poisoned")
                .clone()
        }
        #[cfg(not(feature = "bvh"))]
        {
            BvhRecordingStatus::default()
        }
    }

    /// Atomically applies an imported configuration bundle to the running engine and disk store.
    pub fn import_config(&self, payload: ImportedConfigPayload) -> HostResult<()> {
        self.core.import_config(payload)
    }

    /// Flushes any debounced or queued configuration writes to disk before returning.
    pub fn flush_persistence(&self) -> HostResult<()> {
        self.services.save_flusher.flush().map_err(Into::into)
    }

    /// Flushes pending saves and pauses the persistence worker until the returned guard drops.
    ///
    /// While the guard is held, debounced snapshots and profile edits will not touch disk.
    /// Call [`Self::import_config_locked`] to reload the live engine before releasing the guard.
    pub fn lock_persistence_for_import(&self) -> HostResult<super::saver::PersistenceLockGuard> {
        self.services
            .save_flusher
            .lock_persistence()
            .map_err(Into::into)
    }

    /// Atomically applies an imported configuration bundle while the persistence worker is
    /// held paused by `guard`, discarding superseded pre-import debounced snapshots on success.
    pub fn import_config_locked(
        &self,
        guard: &super::saver::PersistenceLockGuard,
        payload: ImportedConfigPayload,
    ) -> HostResult<()> {
        self.services
            .save_flusher
            .with_import_config_allowed(guard, || self.core.import_config(payload))
    }

    /// Returns this host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    #[must_use]
    pub fn local_ip(&self) -> Option<IpAddr> {
        self.core.local_ip()
    }

    /// Returns unapproved Wi-Fi tracker devices awaiting a user decision.
    #[must_use]
    pub fn pending_wifi_devices(&self) -> Vec<PendingWifiDevice> {
        self.core.pending_wifi_devices()
    }

    /// Dismisses a pending unapproved Wi-Fi tracker for the remainder of the session.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.core.dismiss_wifi_device(id);
    }

    /// Returns the sorted settings and user profile catalog known to the engine.
    #[must_use]
    pub fn profile_catalog(&self) -> ProfileCatalog {
        self.core.profile_catalog()
    }

    /// Whether this USB serial has a live SlimeNRF v2 receiver session.
    #[must_use]
    pub fn supports_hid_firmware(&self, dongle: &str) -> bool {
        self.core.supports_hid_firmware(dongle)
    }

    /// Queries the receiver itself or a paired tracker (slot and display-order address).
    /// Missing or full routes return `None`; errors and timeouts disconnect the reply.
    #[must_use]
    pub fn query_hid_firmware(
        &self,
        dongle: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<dangofbt_protocol::FirmwareInfo>> {
        self.core.query_hid_firmware(dongle, tracker)
    }

    /// Returns the shared firmware staging and OTA upload manager.
    #[cfg(feature = "device-ota")]
    #[must_use]
    pub fn firmware(&self) -> &FirmwareManager {
        &self.services.firmware
    }

    #[cfg(any(
        feature = "device-mgmt",
        feature = "device-uf2",
        feature = "device-opendfu",
        feature = "remote-firmware"
    ))]
    #[must_use]
    pub fn unified_firmware(&self) -> &crate::UnifiedFirmwareHub {
        &self.services.unified_firmware
    }

    /// Includes direct ArduinoOTA uploads as well as batches queued through the hub.
    #[cfg(feature = "device-ota")]
    #[must_use]
    pub fn has_active_firmware_jobs(&self) -> bool {
        #[cfg(any(
            feature = "device-mgmt",
            feature = "device-uf2",
            feature = "device-opendfu",
            feature = "remote-firmware"
        ))]
        {
            self.unified_firmware().has_active_jobs()
        }
        #[cfg(not(any(
            feature = "device-mgmt",
            feature = "device-uf2",
            feature = "device-opendfu",
            feature = "remote-firmware"
        )))]
        {
            self.firmware()
                .jobs()
                .iter()
                .any(|job| job.stage.is_active())
        }
    }

    /// Discovers OTA-eligible UDP trackers and ESP serial ports.
    #[cfg(feature = "device-ota")]
    #[must_use]
    pub fn firmware_targets(&self) -> Vec<FirmwareTargetInfo> {
        let overview = self.overview_snapshot();
        let peers = self.udp_peer_addrs();
        self.services.firmware.discover_targets(&overview, &peers)
    }

    /// Queues ArduinoOTA uploads for one or more targets using a staged artifact.
    #[cfg(feature = "device-ota")]
    pub fn enqueue_firmware_ota(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(self.core.clone());
        let logs = self.core.log_buffer();
        self.services.firmware.enqueue_ota(
            targets,
            artifact_id,
            version,
            &overview,
            &logs,
            observer,
        )
    }

    /// Retries a failed OTA upload job.
    #[cfg(feature = "device-ota")]
    pub fn retry_firmware_job(&self, job_id: &str) -> Result<Vec<FirmwareJobSnapshot>, String> {
        let overview = self.overview_snapshot();
        let observer = Arc::new(self.core.clone());
        let logs = self.core.log_buffer();
        self.services
            .firmware
            .retry(job_id, &overview, &logs, observer)
    }

    /// Returns the active configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        self.core.config_dir()
    }

    /// Starts a subscriber-relative stream with the next poll delivering a full baseline.
    #[must_use]
    pub fn subscribe_overview(&self, cadence: OverviewCadence) -> OverviewSubscription {
        self.core.subscribe_overview(cadence)
    }

    /// Takes an atomic baseline and starts reading topology transitions strictly after it.
    #[must_use]
    pub fn subscribe_topology(&self) -> (BridgeTopology, TopologySubscription) {
        self.core.subscribe_topology()
    }

    /// Returns the host's current monotonic clock in milliseconds, matching `TelemetrySample::Imu::t_ms`.
    #[must_use]
    pub fn now_ms(&self) -> f64 {
        self.core.now_ms()
    }

    /// Appends retained samples, advances the cursor, and returns the number overwritten.
    pub fn read_telemetry_ring(
        &self,
        topic: &TelemetryTopic,
        cursor: &mut u64,
        out: &mut Vec<TelemetrySample>,
    ) -> u32 {
        self.core.read_telemetry_ring(topic, cursor, out)
    }

    /// Reads retained 2 Hz radio telemetry samples for `key` starting at `cursor`.
    pub fn read_tracker_radio(
        &self,
        key: TrackerKey,
        cursor: &mut u64,
        out: &mut Vec<TrackerRadioSample>,
    ) -> u32 {
        self.core.read_tracker_radio(key, cursor, out)
    }

    #[cfg(test)]
    #[cfg(feature = "bridge-osc")]
    pub(crate) fn vrc_osc(&self) -> &VrchatOscSharedState {
        &self.services.vrc_osc
    }

    #[cfg(test)]
    #[cfg(feature = "bridge-osc")]
    pub(crate) fn record_vrc_osc_input(&self, at: dangofbt_domain::CaptureTime) {
        self.services.vrc_osc.record_input(at);
    }

    #[cfg(test)]
    #[cfg(feature = "bridge-vmc")]
    pub(crate) fn record_vmc_output_error(&self, err: String) {
        self.services.vmc.record_output_error(err);
    }

    #[cfg(test)]
    #[cfg(feature = "bridge-vmc")]
    pub(crate) fn clear_vmc_output_error(&self) {
        self.services.vmc.clear_output_error();
    }
}

#[cfg(all(test, feature = "device-mgmt", feature = "hid"))]
#[test]
fn console_selection_uses_the_selected_interfaces_usb_identity() {
    let info = |serial: &str, vid, pid| crate::HidConsoleInfo {
        serial: Some(serial.into()),
        product: None,
        vid,
        pid,
        interface_number: 1,
        path: std::ffi::CString::new(serial).unwrap(),
    };
    let mut consoles = vec![info("rx0", 0x1209, 0x7692), info("Rx1", 0x4e76, 0xd201)];
    let selected = selected_console(&consoles, " rx1 ").unwrap();
    assert_eq!((selected.vid, selected.pid), (0x4e76, 0xd201));
    consoles.push(info("RX1", 0x1209, 0x7693));
    assert_eq!(
        selected_console(&consoles, "rx1").unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
}
