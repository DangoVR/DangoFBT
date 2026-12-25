//! Protocol-agnostic runtime handle providing snapshots, commands, and solver hooks.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{
    Command, CommandError, FallbackFrameMeta, GameOffsets, HardwareTrackerId, JobId, MonoTime,
    PoseFrame, ProfileEpoch, Revision, TrackerIdentity, TrackerKey, TransportOrigin,
};
use dangofbt_engine::{
    CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionHealthSnapshot, ImportedConfigPayload,
    OverviewCadence, OverviewCoalescer, ProfileCatalog, WorldInput,
};
use dangofbt_solver::{AutoBoneOptions, AutoBoneRecording};
use dangofbt_state::{BridgeTopology, OverviewSnapshot, PersistentSnapshot};

use super::control::{Control, CoreShared, OutputAvailability};
use super::hooks::{HidFirmwareBridge, OtaDeviceObserver};
use super::subscriptions::{
    IngressPort, OverviewSubscription, TelemetrySample, TelemetryTopic, TopologySubscription,
    TrackerRadioSample,
};
use super::types::{
    AutoBoneWorkerMsg, CommandTicket, DriverFallbackStatusSnapshot, HostResult, PendingWifiDevice,
    Reply,
};
use crate::game_routing::GameRoutingState;
use crate::recording::CaptureStatus;
use crate::recording::capture::Start;
use crate::server_logs::{LogEntry, LogLevel, ServerLogBuffer, export_log_bundle};

/// Weak reference to [`CoreShared`] that avoids pinning the runtime in background workers.
#[derive(Clone, Debug)]
pub struct WeakCoreHandle(Weak<CoreShared>);

impl WeakCoreHandle {
    /// Upgrades the weak reference into a live [`CoreHandle`] if the runtime is still alive.
    #[must_use]
    pub fn upgrade(&self) -> Option<CoreHandle> {
        self.0.upgrade().map(CoreHandle)
    }
}

/// Protocol-agnostic read-only snapshot and command handle backed by [`CoreShared`].
#[derive(Clone, Debug)]
pub struct CoreHandle(pub Arc<CoreShared>);

impl CoreHandle {
    /// Wraps a shared runtime core into a handle.
    #[must_use]
    pub fn new(shared: Arc<CoreShared>) -> Self {
        Self(shared)
    }

    /// Returns a borrow of the underlying [`CoreShared`].
    #[must_use]
    pub fn shared(&self) -> &Arc<CoreShared> {
        &self.0
    }

    /// Downgrades this handle to a [`WeakCoreHandle`] for background threads.
    #[must_use]
    pub fn weak_handle(&self) -> WeakCoreHandle {
        WeakCoreHandle(Arc::downgrade(&self.0))
    }

    /// Returns the active configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.0.config_dir
    }

    /// Returns the shared runtime control plane.
    #[must_use]
    pub fn control(&self) -> &Arc<Control> {
        &self.0.control
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn log_buffer(&self) -> Arc<ServerLogBuffer> {
        Arc::clone(&self.0.logs)
    }

    /// Returns retained server log entries in chronological order.
    #[must_use]
    pub fn logs(&self) -> Vec<LogEntry> {
        self.0.logs.snapshot()
    }

    /// Returns a monotonic revision counter for the server log ring buffer.
    #[must_use]
    pub fn logs_revision(&self) -> u64 {
        self.0.logs.revision()
    }

    /// Clears retained in-memory server log entries.
    pub fn clear_logs(&self) {
        self.0.logs.clear();
    }

    /// Records a structured log entry in the shared server buffer.
    pub fn push_log(
        &self,
        level: LogLevel,
        source: impl Into<Box<str>>,
        message: impl Into<Box<str>>,
    ) {
        self.0.logs.push(level, source, message);
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/`.
    pub fn export_logs(&self, min_level: Option<LogLevel>) -> io::Result<PathBuf> {
        let path = self.0.logs.export_to_dir(&self.0.config_dir, min_level)?;
        self.0
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Exports either a specific viewed log file or selected log sources into `<config_dir>/logs/`.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<LogLevel>,
        source_filter: Option<&str>,
        file_id: Option<&str>,
    ) -> io::Result<PathBuf> {
        let path = export_log_bundle(
            &self.0.config_dir,
            &self.0.logs,
            min_level,
            source_filter,
            file_id,
        )?;
        self.0
            .logs
            .info("logs", format!("Exported logs to {}", path.display()));
        Ok(path)
    }

    /// Returns monotonic elapsed time relative to the server epoch.
    #[must_use]
    pub fn now(&self) -> MonoTime {
        self.0.control.now()
    }

    /// Returns the host's current monotonic clock in milliseconds, matching `TelemetrySample::Imu::t_ms`.
    #[must_use]
    pub fn now_ms(&self) -> f64 {
        self.0.control.now().as_duration().as_secs_f64() * 1_000.0
    }

    /// Converts an engine [`MonoTime`] into the host's shared OS monotonic nanosecond clock domain.
    #[must_use]
    pub fn mono_to_os_ns(&self, mono: MonoTime) -> u64 {
        let offset_ns = mono.as_duration().as_nanos().min(u128::from(u64::MAX)) as u64;
        self.0.control.epoch_os_ns().saturating_add(offset_ns)
    }

    /// Returns this host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    #[must_use]
    pub fn local_ip(&self) -> Option<IpAddr> {
        if self.0.control.bind_loopback_only() {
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

    /// Starts `.dangofbt_rec` capture with the next sealed batch.
    pub fn start_capture(&self, path: PathBuf, build: String) -> Result<(), String> {
        let request = Start::prepare(path, build).map_err(|err| err.to_string())?;
        self.0.control.start_capture(request)
    }

    /// Stops `.dangofbt_rec` capture after the next sealed batch.
    pub fn stop_capture(&self) -> Result<(), String> {
        self.0.control.stop_capture()
    }

    /// Returns the current `.dangofbt_rec` capture status.
    #[must_use]
    pub fn capture_status(&self) -> CaptureStatus {
        self.0.control.capture_status()
    }

    /// Borrows the latest solved pose without blocking the solver. Stage needed data promptly.
    pub fn with_latest_pose<R>(&self, f: impl FnOnce(Option<&PoseFrame>) -> R) -> R {
        let pose = self.0.pose.pin_latest();
        f(pose.as_deref().filter(|frame| frame.sequence != 0))
    }

    /// Borrows the latest solved pose and its atomic fallback metadata from the same pool slot.
    pub fn with_latest_pose_and_fallback<R>(
        &self,
        f: impl FnOnce(Option<(&PoseFrame, &FallbackFrameMeta)>) -> R,
    ) -> R {
        let pin = self.0.pose.pin_latest();
        match pin.as_ref() {
            Some(pin) if pin.pose().sequence != 0 => f(Some((pin.pose(), pin.fallback()))),
            _ => f(None),
        }
    }

    /// Age of the last solve, even when the calibration phase hasn't changed.
    #[must_use]
    pub fn latest_pose_age(&self) -> Option<Duration> {
        let solved_at = self.with_latest_pose(|pose| pose.map(|frame| frame.solved_at.0))?;
        Some(
            self.0
                .control
                .now()
                .checked_since(solved_at)
                .unwrap_or_default(),
        )
    }

    /// Shares immutable tracker and receiver rows, including their latest hardware reports.
    #[must_use]
    pub fn overview_snapshot(&self) -> Arc<OverviewSnapshot> {
        self.overview_with_revision().1
    }

    /// Returns the most recently published overview snapshot by cloning it.
    #[must_use]
    pub fn latest_overview(&self) -> OverviewSnapshot {
        (*self.overview_snapshot()).clone()
    }

    /// Returns both the overview revision watermark and shared snapshot without cloning rows.
    #[must_use]
    pub fn overview_with_revision(&self) -> (Revision, Arc<OverviewSnapshot>) {
        let overview = self.0.overview.lock().expect("overview lock poisoned");
        (overview.0, Arc::clone(&overview.1))
    }

    /// Returns `(published_rev, snapshot, urgent_rev)` where `urgent_rev` excludes telemetry-only updates.
    #[must_use]
    pub fn driver_overview(&self) -> (Revision, Arc<OverviewSnapshot>, Revision) {
        let guard = self.0.overview.lock().expect("overview lock poisoned");
        (guard.0, Arc::clone(&guard.1), guard.2)
    }

    /// Acquires one fast-overview projection lease for the UI.
    pub fn acquire_ui_fast_overview(&self) {
        self.0.control.acquire_ui_fast_overview();
    }

    /// Releases one fast-overview projection lease acquired with [`Self::acquire_ui_fast_overview`].
    pub fn release_ui_fast_overview(&self) {
        self.0.control.release_ui_fast_overview();
    }

    /// Starts a subscriber-relative stream with the next poll delivering a full baseline.
    #[must_use]
    pub fn subscribe_overview(&self, cadence: OverviewCadence) -> OverviewSubscription {
        let fast_registered = cadence == OverviewCadence::Fast;
        if fast_registered {
            self.0.control.add_fast_subscriber();
        }
        OverviewSubscription {
            core: self.clone(),
            coalescer: OverviewCoalescer::new(cadence),
            fast_registered,
        }
    }

    /// Takes an atomic baseline and starts reading topology transitions strictly after it.
    #[must_use]
    pub fn subscribe_topology(&self) -> (BridgeTopology, TopologySubscription) {
        let topology = self.0.topology.lock().expect("topology lock poisoned");
        let (initial, cursor) = topology.subscribe();
        (
            initial.clone(),
            TopologySubscription {
                core: self.clone(),
                cursor,
            },
        )
    }

    /// Returns the latest rich checklist evaluation details.
    #[must_use]
    pub fn checklist_snapshot(&self) -> ChecklistSnapshot {
        self.0
            .checklist
            .lock()
            .expect("checklist lock poisoned")
            .clone()
    }

    /// Returns the latest calibration jobs and tracked physical bone mask.
    #[must_use]
    pub fn calibration_status(&self) -> CalibrationStatusSnapshot {
        self.0
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .clone()
    }

    /// Physical and fallback bones eligible for automatic output routing.
    #[must_use]
    pub fn routing_bones(&self) -> u64 {
        self.0
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .routing_bones
    }

    /// Lets background listeners detect an external step reset without cloning AutoBone results.
    #[must_use]
    pub fn step_attempt_id(&self) -> u64 {
        self.0
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned")
            .step_attempt_id
    }

    /// Registers one observer thread for this server's lifetime to be unparked on calibration changes.
    #[must_use]
    pub fn register_calibration_observer(&self, thread: std::thread::Thread) -> bool {
        self.0.calibration_observer.set(thread).is_ok()
    }

    /// Alias for [`Self::register_calibration_observer`].
    #[must_use]
    pub fn wake_on_calibration_change(&self, thread: std::thread::Thread) -> bool {
        self.register_calibration_observer(thread)
    }

    /// Returns the cached connection health snapshot.
    #[must_use]
    pub fn connection_health(&self) -> ConnectionHealthSnapshot {
        self.0
            .connection_health
            .lock()
            .expect("connection health lock poisoned")
            .clone()
    }

    /// Returns the cached connection health snapshot alongside the current monotonic and Unix clocks.
    #[must_use]
    pub fn connection_health_with_clock(&self) -> (ConnectionHealthSnapshot, MonoTime, u64) {
        let snapshot = self.connection_health();
        let now_mono = self.0.control.now();
        let now_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        (snapshot, now_mono, now_unix_ms)
    }

    /// Returns the sorted settings and user profile catalog known to the engine.
    #[must_use]
    pub fn profile_catalog(&self) -> ProfileCatalog {
        self.0
            .profile_catalog
            .lock()
            .expect("profile catalog lock poisoned")
            .clone()
    }

    /// Returns the latest applied configuration, without waiting for the debounced disk write.
    #[must_use]
    pub fn persistent_snapshot(&self) -> PersistentSnapshot {
        self.0.control.persistent_snapshot()
    }

    /// Returns the monotonic generation counter bumped whenever persisted settings or profiles change.
    #[must_use]
    pub fn persisted_generation(&self) -> u64 {
        self.0.control.persisted_gen()
    }

    /// Returns the last failed snapshot save revision, or zero if none failed.
    #[must_use]
    pub fn failed_save_revision(&self) -> Revision {
        self.0.control.failed_save_revision()
    }

    /// Returns the active user profile's eye height in metres without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn user_eye_height(&self) -> f32 {
        self.0.control.user_eye_height()
    }

    /// Returns whether the SteamVR driver output is enabled without cloning [`PersistentSnapshot`].
    #[must_use]
    pub fn driver_enabled(&self) -> bool {
        self.0.control.driver_enabled()
    }

    /// Queues a command without waiting for application or disk persistence.
    pub fn submit_command(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.0
            .control
            .submit_command(&self.0.tickets, |ticket_id| WorldInput::Command {
                ticket_id,
                command,
            })
    }

    /// Alias for [`Self::submit_command`].
    pub fn submit(&self, command: Command) -> Result<CommandTicket, CommandError> {
        self.submit_command(command)
    }

    /// Atomically applies an imported configuration bundle to the running engine and disk store.
    pub fn import_config(&self, payload: ImportedConfigPayload) -> HostResult<()> {
        let ticket = self
            .0
            .control
            .submit_command(&self.0.tickets, |ticket_id| WorldInput::ImportConfig {
                ticket_id,
                payload: Box::new(payload),
            })?;
        ticket.wait_blocking().map(|_| ()).map_err(Into::into)
    }

    /// Reads retained 2 Hz radio telemetry samples for `key` starting at `cursor`.
    pub fn read_tracker_radio(
        &self,
        key: TrackerKey,
        cursor: &mut u64,
        out: &mut Vec<TrackerRadioSample>,
    ) -> u32 {
        let rings = self.0.telemetry.lock().expect("telemetry lock poisoned");
        let Some(ring) = rings.get(&TelemetryTopic::TrackerRadio(key)) else {
            return 0;
        };
        let oldest = ring.next - ring.samples.len() as u64;
        let skipped = oldest.saturating_sub(*cursor);
        if *cursor < ring.next {
            let start = cursor.saturating_sub(oldest) as usize;
            for item in ring.samples.range(start..) {
                if let TelemetrySample::TrackerRadio(sample) = item {
                    out.push(*sample);
                }
            }
            *cursor = ring.next;
        }
        u32::try_from(skipped).unwrap_or(u32::MAX)
    }

    /// Appends retained samples for `topic`, advances `cursor`, and returns the number overwritten.
    pub fn read_telemetry_ring(
        &self,
        topic: &TelemetryTopic,
        cursor: &mut u64,
        out: &mut Vec<TelemetrySample>,
    ) -> u32 {
        let rings = self.0.telemetry.lock().expect("telemetry lock poisoned");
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

    /// Appends one telemetry sample to the bounded ring for `topic`.
    pub fn push_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        self.0.push_telemetry(topic, sample);
    }

    /// Appends one 2 Hz radio telemetry sample for tracker `key`.
    pub fn push_tracker_radio(&self, key: TrackerKey, sample: TrackerRadioSample) {
        self.0.push_tracker_radio(key, sample);
    }

    /// Drops retained per-tracker telemetry rings for keys no longer matching `registered`.
    pub fn retain_tracker_telemetry(&self, registered: impl Fn(TrackerKey) -> bool) {
        self.0.retain_tracker_telemetry(registered);
    }

    /// Returns the shared game-routing mutex.
    #[inline]
    #[must_use]
    pub fn game_routing(&self) -> &Mutex<GameRoutingState> {
        &self.0.game_routing
    }

    /// Clones the shared game-routing handle for bridge initialization.
    #[inline]
    #[must_use]
    pub fn game_routing_arc(&self) -> Arc<Mutex<GameRoutingState>> {
        Arc::clone(&self.0.game_routing)
    }

    /// Returns the lock-free output availability flags.
    #[inline]
    #[must_use]
    pub fn output_availability(&self) -> &OutputAvailability {
        &self.0.output_availability
    }

    /// Clones the lock-free output availability handle for bridge initialization.
    #[inline]
    #[must_use]
    pub fn output_availability_arc(&self) -> Arc<OutputAvailability> {
        Arc::clone(&self.0.output_availability)
    }

    /// Returns the effective game offsets for `epoch`.
    #[must_use]
    pub fn effective_game_offsets(&self, epoch: ProfileEpoch) -> GameOffsets {
        self.0
            .game_routing
            .lock()
            .expect("game routing lock poisoned")
            .effective()
            .offsets_for(epoch)
    }

    /// Checks the editor's avatar against the one currently driving game outputs.
    #[must_use]
    pub fn is_game_avatar(&self, id: Option<&str>) -> bool {
        self.0
            .game_routing
            .lock()
            .expect("game routing lock poisoned")
            .is_game_avatar(id)
    }

    /// Clears the active game avatar selection in [`GameRoutingState`] and wakes desktop IPC.
    pub fn clear_game_avatar(&self) {
        self.0
            .game_routing
            .lock()
            .expect("game routing lock poisoned")
            .avatar_changed(None);
        self.0.control.wake_desktop_ipc_for_pose();
    }

    /// Sets or clears a live preview draft for `epoch`, waking desktop IPC when output changes.
    pub fn preview_game_offsets(
        &self,
        epoch: ProfileEpoch,
        offsets: Option<GameOffsets>,
    ) -> Result<(), String> {
        let changed = self
            .0
            .game_routing
            .lock()
            .expect("game routing lock poisoned")
            .preview(epoch, offsets)
            .map_err(|error| error.to_string())?;
        if changed {
            self.0.control.wake_desktop_ipc_for_pose();
        }
        Ok(())
    }

    /// Returns the latest low-frequency controller tracking fallback runtime status snapshot.
    #[must_use]
    pub fn driver_fallback_status(&self) -> DriverFallbackStatusSnapshot {
        self.0
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned")
            .clone()
    }

    /// Replaces the low-frequency controller tracking fallback runtime status snapshot.
    pub fn update_driver_fallback_status(&self, snapshot: DriverFallbackStatusSnapshot) {
        *self
            .0
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned") = snapshot;
    }

    /// Clears the fallback runtime status if it belongs to `peer_id`.
    pub fn clear_driver_fallback_status(&self, peer_id: u64) {
        let mut guard = self
            .0
            .driver_fallback_status
            .lock()
            .expect("driver fallback status lock poisoned");
        if guard.peer_id == Some(peer_id) {
            *guard = DriverFallbackStatusSnapshot::default();
        }
    }

    /// Records the missing native-hand bitmask for one driver peer (`0` clears the peer).
    pub fn update_native_hand_missing(&self, peer_id: u64, missing: u8) {
        let mut peers = self
            .0
            .native_hand_missing
            .lock()
            .expect("native hand status lock poisoned");
        if missing == 0 {
            peers.remove(&peer_id);
        } else {
            peers.insert(peer_id, missing);
        }
    }

    /// Controller skeletons needing reconnection: bit 0 is left, bit 1 is right.
    #[must_use]
    pub fn native_hand_missing_mask(&self) -> u8 {
        self.0
            .native_hand_missing
            .lock()
            .expect("native hand status lock poisoned")
            .values()
            .fold(0, |mask, &missing| mask | missing)
    }

    /// Alias for [`Self::native_hand_missing_mask`].
    #[must_use]
    pub fn native_hand_missing(&self) -> u8 {
        self.native_hand_missing_mask()
    }

    /// Opens a temporary pairing window for one MAC/host or any device (`None`).
    pub fn allow_wifi_device(
        &self,
        mac_or_any: Option<&str>,
        duration: Duration,
    ) -> Result<(), CommandError> {
        self.0.control.allow_wifi_device(mac_or_any, duration)
    }

    /// Dismisses a pending unapproved Wi-Fi tracker for the remainder of the session.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.0.control.dismiss_wifi_device(id);
    }

    /// Returns the most recently observed IP address for each connected UDP tracker device.
    #[must_use]
    pub fn udp_peer_addrs(&self) -> BTreeMap<Box<str>, IpAddr> {
        self.0.control.udp_peer_addrs()
    }

    /// Returns the latest observed UDP handshake sequence for `device_id`.
    #[must_use]
    pub fn udp_peer_handshake_seq(&self, device_id: &str) -> Option<u64> {
        self.0.control.udp_peer_handshake_seq(device_id)
    }

    /// Returns unapproved Wi-Fi tracker devices awaiting a user decision.
    #[must_use]
    pub fn pending_wifi_devices(&self) -> Vec<PendingWifiDevice> {
        self.0.control.pending_wifi_devices()
    }

    /// Returns whether the host checklist observer currently detects SteamVR running.
    #[must_use]
    pub fn is_steamvr_running(&self) -> bool {
        self.0.steamvr_running.load(Ordering::Acquire)
    }

    /// Updates whether the host checklist observer currently detects SteamVR running.
    pub fn set_steamvr_running(&self, running: bool) {
        self.0.steamvr_running.store(running, Ordering::Release);
    }

    /// Returns the monotonic counter incremented each time a SteamVR exit is confirmed.
    #[must_use]
    pub fn steamvr_exit_generation(&self) -> u64 {
        self.0.steamvr_exit_generation.load(Ordering::Acquire)
    }

    /// Increments the SteamVR exit generation counter and returns the new value.
    pub fn bump_steamvr_exit_generation(&self) -> u64 {
        self.0
            .steamvr_exit_generation
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1)
    }

    /// Returns whether the host environment/shortcut observer loop is running.
    #[must_use]
    pub fn observer_running(&self) -> bool {
        self.0.observer_running.load(Ordering::Acquire)
    }

    /// Sets whether the host environment/shortcut observer loop is running.
    pub fn set_observer_running(&self, running: bool) {
        self.0.observer_running.store(running, Ordering::Release);
    }

    /// Grants an input port tagged with `origin`.
    #[must_use]
    pub fn mint_ingress(&self, origin: TransportOrigin) -> IngressPort {
        IngressPort::new(Arc::clone(&self.0), origin)
    }

    /// Registers the process-wide SlimeNRF HID firmware query hook once.
    pub fn set_hid_firmware_hook(
        &self,
        hook: Arc<dyn HidFirmwareBridge>,
    ) -> Result<(), Arc<dyn HidFirmwareBridge>> {
        self.0.hid_firmware_hook.set(hook)
    }

    /// Returns the registered SlimeNRF HID firmware query hook, if installed.
    #[must_use]
    pub fn hid_firmware_hook(&self) -> Option<Arc<dyn HidFirmwareBridge>> {
        self.0.hid_firmware_hook.get().cloned()
    }

    /// Returns whether `serial` has a live SlimeNRF v2 receiver firmware query route.
    #[must_use]
    pub fn supports_hid_firmware(&self, serial: &str) -> bool {
        self.0
            .hid_firmware_hook
            .get()
            .is_some_and(|hook| hook.supports(serial))
    }

    /// Queries firmware metadata for a SlimeNRF v2 receiver or paired tracker.
    #[must_use]
    pub fn query_hid_firmware(
        &self,
        serial: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<dangofbt_protocol::FirmwareInfo>> {
        self.0
            .hid_firmware_hook
            .get()
            .and_then(|hook| hook.query(serial, tracker))
    }

    /// Registers the process-wide raw HID tap hook once.
    pub fn set_hid_tap_hook(
        &self,
        hook: Arc<dyn super::hooks::HidTapBridge>,
    ) -> Result<(), Arc<dyn super::hooks::HidTapBridge>> {
        self.0.hid_tap_hook.set(hook)
    }

    /// Returns the registered raw HID tap hook, if installed.
    #[must_use]
    pub fn hid_tap_hook(&self) -> Option<Arc<dyn super::hooks::HidTapBridge>> {
        self.0.hid_tap_hook.get().cloned()
    }

    /// Delivers accumulated command replies to waiting [`CommandTicket`] callers.
    pub fn flush_command_replies(&self, pending: &mut Vec<(NonZeroU64, Reply)>) {
        if pending.is_empty() {
            return;
        }
        let mut tickets = self.0.tickets.lock().expect("ticket lock poisoned");
        for (ticket_id, result) in pending.drain(..) {
            if let Some(sender) = tickets.remove(&ticket_id) {
                let _ = sender.send(result);
            }
        }
    }

    /// Publishes one topology transition to subscribed output bridges.
    pub fn publish_topology(&self, topology: BridgeTopology) {
        self.0
            .topology
            .lock()
            .expect("topology lock poisoned")
            .publish(topology);
    }

    /// Publishes a projected overview and checklist pair atomically with revision watermarks.
    pub fn publish_overview_and_checklist(
        &self,
        published_revision: Revision,
        snapshot: Arc<OverviewSnapshot>,
        urgent: Revision,
        checklist: ChecklistSnapshot,
    ) {
        *self.0.overview.lock().expect("overview lock poisoned") =
            (published_revision, snapshot, urgent);
        *self.0.checklist.lock().expect("checklist lock poisoned") = checklist;
    }

    /// Replaces the cached profile catalog snapshot.
    pub fn update_profile_catalog(&self, catalog: ProfileCatalog) {
        *self
            .0
            .profile_catalog
            .lock()
            .expect("profile catalog lock poisoned") = catalog;
    }

    /// Replaces calibration status if changed, unparking any registered observer and returning the previous snapshot.
    pub fn update_calibration_status(
        &self,
        next: CalibrationStatusSnapshot,
    ) -> Option<CalibrationStatusSnapshot> {
        let mut slot = self
            .0
            .calibration_status
            .lock()
            .expect("calibration status lock poisoned");
        if *slot == next {
            return None;
        }
        let previous = std::mem::replace(&mut *slot, next);
        drop(slot);
        if let Some(observer) = self.0.calibration_observer.get() {
            observer.unpark();
        }
        Some(previous)
    }

    /// Replaces the cached connection health snapshot.
    pub fn update_connection_health(&self, next: ConnectionHealthSnapshot) {
        *self
            .0
            .connection_health
            .lock()
            .expect("connection health lock poisoned") = next;
    }

    /// Marks the solver stopped and drops all remaining pending command tickets.
    pub fn mark_solver_stopped(&self) {
        self.0.control.mark_solver_stopped();
        self.0.tickets.lock().expect("ticket lock poisoned").clear();
    }

    /// Installs or clears the background AutoBone worker command channel.
    pub fn set_autobone_tx(&self, tx: Option<Sender<AutoBoneWorkerMsg>>) {
        *self
            .0
            .autobone_tx
            .lock()
            .expect("autobone tx lock poisoned") = tx;
    }

    /// Cancels any active AutoBone job and dispatches a new job to the AutoBone worker.
    /// Returns `false` if no worker channel is available.
    #[must_use]
    pub fn autobone_start_job(
        &self,
        job: JobId,
        epoch: ProfileEpoch,
        recording: Box<AutoBoneRecording>,
        options: AutoBoneOptions,
    ) -> bool {
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut active = self
                .0
                .autobone_active
                .lock()
                .expect("autobone active lock poisoned");
            if let Some((_, prev_cancel)) = active.take() {
                prev_cancel.store(true, Ordering::Release);
            }
            *active = Some((job, Arc::clone(&cancel)));
        }
        let tx_guard = self
            .0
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
    }

    /// Signals cancellation for `job` if it is currently the active AutoBone job.
    pub fn autobone_cancel_job(&self, job: JobId) {
        let active = self
            .0
            .autobone_active
            .lock()
            .expect("autobone active lock poisoned");
        if let Some((active_job, cancel)) = active.as_ref()
            && *active_job == job
        {
            cancel.store(true, Ordering::Release);
        }
    }

    /// Cancels any active AutoBone job and instructs the AutoBone worker thread to shut down.
    pub fn autobone_shutdown(&self) {
        if let Some((_, cancel)) = self
            .0
            .autobone_active
            .lock()
            .expect("autobone active lock poisoned")
            .take()
        {
            cancel.store(true, Ordering::Release);
        }
        if let Some(tx) = self
            .0
            .autobone_tx
            .lock()
            .expect("autobone tx lock poisoned")
            .take()
        {
            let _ = tx.send(AutoBoneWorkerMsg::Shutdown);
        }
    }
}

impl OtaDeviceObserver for CoreHandle {
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64> {
        self.udp_peer_handshake_seq(device_id)
    }

    fn device_online(&self, device_id: &str) -> bool {
        let overview = self.0.overview.lock().expect("overview lock poisoned");
        overview.1.trackers.iter().any(|row| {
            row.status.is_present()
                && matches!(
                    &row.identity,
                    TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                        device_mac_or_host,
                        ..
                    }) if device_mac_or_host.eq_ignore_ascii_case(device_id)
                )
        })
    }
}
