//! Core runtime control plane, admission synchronization, Wi-Fi peer state, and shared state.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use dangofbt_domain::{CommandError, JobId, MonoTime, Revision, TrackerKey};
use dangofbt_engine::{
    Admission, AdmissionRing, BridgeTopologyLog, CalibrationStatusSnapshot, ChecklistSnapshot,
    ConnectionHealthSnapshot, PoseReader, ProfileCatalog, StampedWorldInput, WorldInput,
};
use dangofbt_state::{DevicesConfig, OverviewSnapshot, PersistentSnapshot};

use super::hooks::{HidFirmwareBridge, HidTapBridge};
use super::subscriptions::{
    IMU_TELEMETRY_CAPACITY, IngressError, TELEMETRY_CAPACITY, TRACKER_RADIO_TELEMETRY_CAPACITY,
    TelemetryRing, TelemetrySample, TelemetryTopic, TrackerRadioSample,
};
use super::types::{
    AutoBoneWorkerMsg, CommandTicket, DriverFallbackStatusSnapshot, PendingWifiDevice, Reply,
    WIFI_DISCOVERY_WINDOW,
};
use crate::game_routing::GameRoutingState;
use crate::pose_waker::DesktopIpcWaker;
use crate::recording::capture::{Boundary, CaptureControl, CaptureStatus, Start};
use crate::server_logs::ServerLogBuffer;

/// Bounded admission ring capacity for solver inputs.
pub const ADMISSION_CAPACITY: usize = 1024;
/// Reserved slots in the admission ring for reliable lifecycle and control messages.
pub const CONTROL_RESERVE: usize = 64;

/// Lock-free effective output availability flags for optional pose bridges.
#[derive(Debug, Default)]
pub struct OutputAvailability {
    vrchat_osc_output_active: AtomicBool,
    vmc_output_active: AtomicBool,
}

impl OutputAvailability {
    /// Returns whether VRChat OSC currently has an active output target.
    #[inline]
    #[must_use]
    pub fn vrchat_osc_output_active(&self) -> bool {
        self.vrchat_osc_output_active.load(Ordering::Acquire)
    }

    /// Updates whether VRChat OSC currently has an active output target.
    #[inline]
    pub fn set_vrchat_osc_output_active(&self, active: bool) {
        self.vrchat_osc_output_active
            .store(active, Ordering::Release);
    }

    /// Returns whether VMC currently has an active, error-free output target.
    #[inline]
    #[must_use]
    pub fn vmc_output_active(&self) -> bool {
        self.vmc_output_active.load(Ordering::Acquire)
    }

    /// Updates whether VMC currently has an active, error-free output target.
    #[inline]
    pub fn set_vmc_output_active(&self, active: bool) {
        self.vmc_output_active.store(active, Ordering::Release);
    }
}

/// Last observed address and handshake generation for one connected UDP tracker peer.
#[derive(Debug, Clone)]
pub struct UdpPeerState {
    pub ip: IpAddr,
    pub handshake_seq: u64,
    pub last_seen: Instant,
}

/// Persisted configuration snapshot paired with temporary Wi-Fi device pairing grants.
#[derive(Debug)]
pub struct WifiAccess {
    pub auto_allow_unknown: bool,
    pub persisted: PersistentSnapshot,
    pub until: BTreeMap<String, Instant>,
    pub any_until: Option<Instant>,
}

impl WifiAccess {
    /// Returns whether `id` is permitted to connect over UDP at `now`.
    #[must_use]
    pub fn allows(&self, id: &str, now: Instant) -> bool {
        let devices = self.persisted.devices();
        self.auto_allow_unknown
            || self.any_until.is_some_and(|until| now < until)
            || self.until.get(id).is_some_and(|until| now < *until)
            || devices.allowed_udp_devices.contains(id)
            || devices
                .allowed_udp_devices
                .iter()
                .any(|device| device.eq_ignore_ascii_case(id))
            || devices.trackers.keys().any(|key| {
                key.strip_prefix("udp:")
                    .and_then(|key| key.rsplit_once(':'))
                    .is_some_and(|(device, _)| device.eq_ignore_ascii_case(id))
            })
    }

    /// Opens a temporary pairing grant (capped at [`WIFI_DISCOVERY_WINDOW`]) for one ID or any device.
    pub fn grant(&mut self, id: Option<&str>, duration: Duration) {
        let now = Instant::now();
        let until = now + duration.min(WIFI_DISCOVERY_WINDOW);
        self.until.retain(|_, deadline| now < *deadline);
        if let Some(id) = id {
            self.until.insert(id.to_ascii_uppercase(), until);
        } else {
            self.any_until = Some(until);
        }
    }
}

/// Solver admission ring, recording capture boundary, and worker liveness flags.
#[derive(Debug)]
pub struct AdmissionState {
    pub capture: CaptureControl,
    pub ring: AdmissionRing,
    pub last_stamp: MonoTime,
    pub next_ticket: NonZeroU64,
    pub waiting_capacity: usize,
    pub pending: bool,
    pub solver_running: bool,
    pub saver_running: bool,
}

impl AdmissionState {
    /// Records the latest accepted monotonic timestamp and marks pending solver work.
    pub fn accepted(&mut self, at: MonoTime) {
        self.last_stamp = at;
        self.pending = true;
    }
}

/// Core runtime control plane shared by the solver, config saver, transports, and bridges.
#[derive(Debug)]
pub struct Control {
    epoch: Instant,
    epoch_os_ns: u64,
    stopping: AtomicBool,
    bind_loopback_only: bool,
    udp_port_pinned: bool,
    ui_fast_overview: AtomicUsize,
    fast_subscribers: AtomicUsize,
    next_session: AtomicU64,
    persisted_gen: AtomicU64,
    failed_save_revision: AtomicU64,
    logs: Arc<ServerLogBuffer>,
    admission: Mutex<AdmissionState>,
    wifi_access: Mutex<WifiAccess>,
    udp_peers: Mutex<BTreeMap<Box<str>, UdpPeerState>>,
    pending_wifi: Mutex<BTreeMap<Box<str>, (PendingWifiDevice, Instant)>>,
    ignored_wifi: Mutex<BTreeSet<String>>,
    #[cfg(not(windows))]
    ready: Condvar,
    #[cfg(windows)]
    ready: super::windows_deadline::SolverWake,
    capacity: Condvar,
    stop_mutex: Mutex<()>,
    stop_cvar: Condvar,
    observer_wake_gen: AtomicU64,
    desktop_ipc_waker: Option<DesktopIpcWaker>,
}

impl Control {
    /// Creates a new runtime control plane for a starting server.
    #[must_use]
    pub fn new(
        snapshot: PersistentSnapshot,
        logs: Arc<ServerLogBuffer>,
        auto_allow_unknown_udp: bool,
        bind_loopback_only: bool,
        udp_port_pinned: bool,
        enable_desktop_ipc: bool,
    ) -> Self {
        Self {
            epoch: Instant::now(),
            epoch_os_ns: crate::os_clock::os_monotonic_ns(),
            stopping: AtomicBool::new(false),
            bind_loopback_only,
            udp_port_pinned,
            ui_fast_overview: AtomicUsize::new(0),
            fast_subscribers: AtomicUsize::new(0),
            next_session: AtomicU64::new(1),
            persisted_gen: AtomicU64::new(1),
            failed_save_revision: AtomicU64::new(0),
            logs,
            admission: Mutex::new(AdmissionState {
                capture: CaptureControl::default(),
                ring: AdmissionRing::new(ADMISSION_CAPACITY, CONTROL_RESERVE),
                last_stamp: MonoTime::ZERO,
                next_ticket: NonZeroU64::MIN,
                waiting_capacity: 0,
                pending: false,
                solver_running: true,
                saver_running: true,
            }),
            wifi_access: Mutex::new(WifiAccess {
                auto_allow_unknown: auto_allow_unknown_udp,
                persisted: snapshot,
                until: BTreeMap::new(),
                any_until: None,
            }),
            udp_peers: Mutex::new(BTreeMap::new()),
            pending_wifi: Mutex::new(BTreeMap::new()),
            ignored_wifi: Mutex::new(BTreeSet::new()),
            ready: Default::default(),
            capacity: Condvar::new(),
            stop_mutex: Mutex::new(()),
            stop_cvar: Condvar::new(),
            observer_wake_gen: AtomicU64::new(0),
            desktop_ipc_waker: enable_desktop_ipc
                .then(DesktopIpcWaker::new)
                .and_then(Result::ok),
        }
    }

    /// Returns monotonic elapsed time relative to the server epoch.
    #[must_use]
    pub fn now(&self) -> MonoTime {
        MonoTime::from_elapsed(self.epoch.elapsed())
    }

    /// Returns the OS monotonic nanosecond timestamp captured at server epoch creation.
    #[must_use]
    pub fn epoch_os_ns(&self) -> u64 {
        self.epoch_os_ns
    }

    /// Returns `true` once shutdown has been signaled.
    #[must_use]
    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
    }

    /// Returns a reference to the underlying stopping atomic flag for shared worker loops.
    #[must_use]
    pub fn stopping_flag(&self) -> &AtomicBool {
        &self.stopping
    }

    /// Signals server shutdown and wakes all blocked admission, solver, IPC, and observer waiters.
    pub fn signal_stop(&self) {
        let _state = self.admission.lock().expect("admission lock poisoned");
        let _stop_guard = self.stop_mutex.lock().expect("stop lock poisoned");
        self.stopping.store(true, Ordering::Release);
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.wake_force();
        }
        self.ready.notify_one();
        self.capacity.notify_all();
        self.stop_cvar.notify_all();
    }

    /// Blocks until shutdown is signaled or `timeout` elapses, returning `true` when stopping.
    #[must_use]
    pub fn wait_stopping(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut guard = self.stop_mutex.lock().expect("stop lock poisoned");
        while !self.is_stopping() {
            let Some(remaining) = deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
            else {
                return false;
            };
            (guard, _) = self
                .stop_cvar
                .wait_timeout(guard, remaining)
                .expect("stop lock poisoned");
        }
        true
    }

    /// Wakes the host checklist/environment observer thread immediately.
    pub fn wake_observer(&self) {
        let _guard = self.stop_mutex.lock().expect("stop lock poisoned");
        self.observer_wake_gen.fetch_add(1, Ordering::AcqRel);
        self.stop_cvar.notify_all();
    }

    /// Returns the current observer wake generation counter.
    #[must_use]
    pub fn observer_wake_gen(&self) -> u64 {
        self.observer_wake_gen.load(Ordering::Acquire)
    }

    /// Blocks until shutdown, an observer wake past `last_gen`, or `timeout`; returns `true` if stopping.
    #[must_use]
    pub fn wait_stopping_or_wake(&self, timeout: Duration, last_gen: &mut u64) -> bool {
        let deadline = Instant::now() + timeout;
        let mut guard = self.stop_mutex.lock().expect("stop lock poisoned");
        while !self.is_stopping() {
            let current = self.observer_wake_gen.load(Ordering::Acquire);
            if current != *last_gen {
                *last_gen = current;
                return false;
            }
            let Some(remaining) = deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
            else {
                return false;
            };
            (guard, _) = self
                .stop_cvar
                .wait_timeout(guard, remaining)
                .expect("stop lock poisoned");
        }
        true
    }

    /// Returns the shared server log ring buffer.
    #[must_use]
    pub fn logs(&self) -> &Arc<ServerLogBuffer> {
        &self.logs
    }

    /// Returns the monotonic generation bumped whenever persisted settings or profiles change.
    #[must_use]
    pub fn persisted_gen(&self) -> u64 {
        self.persisted_gen.load(Ordering::Acquire)
    }

    /// Returns the last snapshot revision whose disk save failed, or zero if none failed.
    #[must_use]
    pub fn failed_save_revision(&self) -> Revision {
        Revision(self.failed_save_revision.load(Ordering::Relaxed))
    }

    /// Records the revision of a failed configuration snapshot save.
    pub fn record_failed_save_revision(&self, revision: Revision) {
        self.failed_save_revision
            .store(revision.0, Ordering::Relaxed);
    }

    /// Returns whether network listeners must bind to loopback only.
    #[must_use]
    pub fn bind_loopback_only(&self) -> bool {
        self.bind_loopback_only
    }

    /// Returns whether the UDP tracker port was pinned by CLI/env/test options.
    #[must_use]
    pub fn udp_port_pinned(&self) -> bool {
        self.udp_port_pinned
    }

    /// Returns the desired UDP tracker listener port from persisted settings.
    #[must_use]
    pub fn desired_udp_port(&self) -> u16 {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .tracker_port()
    }

    /// Returns the UDP peer disconnect timeout derived from persisted settings.
    #[must_use]
    pub fn udp_disconnect_after(&self) -> Duration {
        let delay_secs = self
            .wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .udp_timeout_delay();
        let delay =
            Duration::try_from_secs_f32(delay_secs.max(0.0)).unwrap_or(Duration::from_secs(15));
        Duration::from_secs(5).saturating_add(delay)
    }

    /// Returns whether SlimeNRF HID tracker reception is enabled in persisted settings.
    #[must_use]
    pub fn trackers_over_hid(&self) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .trackers_over_hid()
    }

    /// Returns whether any UI lease or subscriber currently requests fast overview cadence.
    #[must_use]
    pub fn is_fast_overview(&self) -> bool {
        self.ui_fast_overview.load(Ordering::Relaxed) > 0
            || self.fast_subscribers.load(Ordering::Relaxed) > 0
    }

    /// Acquires one UI fast-overview lease, waking the solver when transitioning from zero.
    pub fn acquire_ui_fast_overview(&self) {
        let prev = self.ui_fast_overview.fetch_add(1, Ordering::Relaxed);
        if prev == 0 {
            let _guard = self.admission.lock().expect("admission lock poisoned");
            self.ready.notify_one();
        }
    }

    /// Releases one UI fast-overview lease acquired with [`Self::acquire_ui_fast_overview`].
    pub fn release_ui_fast_overview(&self) {
        let _ = self
            .ui_fast_overview
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                Some(count.saturating_sub(1))
            });
    }

    /// Increments the active fast-cadence overview subscriber count.
    pub fn add_fast_subscriber(&self) {
        self.fast_subscribers.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrements the active fast-cadence overview subscriber count.
    pub fn remove_fast_subscriber(&self) {
        self.fast_subscribers.fetch_sub(1, Ordering::Relaxed);
    }

    /// Allocates the next runtime-unique transport session identifier.
    #[must_use]
    pub fn next_session_id(&self) -> NonZeroU64 {
        let id = self.next_session.fetch_add(1, Ordering::Relaxed);
        NonZeroU64::new(id).expect("transport session IDs exhausted")
    }

    /// Clones the latest applied persistent configuration snapshot.
    #[must_use]
    pub fn persistent_snapshot(&self) -> PersistentSnapshot {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .clone()
    }

    /// Returns the active user profile eye height in metres without cloning the full snapshot.
    #[must_use]
    pub fn user_eye_height(&self) -> f32 {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .user()
            .user_height
    }

    /// Returns whether the SteamVR driver output is enabled without cloning the full snapshot.
    #[must_use]
    pub fn driver_enabled(&self) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .driver_enabled()
    }

    /// Reads the persisted device configuration, global magnetometer flag, and persisted generation.
    pub fn with_wifi_devices<R>(&self, f: impl FnOnce(&DevicesConfig, bool, u64) -> R) -> R {
        let guard = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        let persisted_gen = self.persisted_gen.load(Ordering::Acquire);
        f(
            guard.persisted.devices(),
            guard.persisted.settings().global_mag_enabled(),
            persisted_gen,
        )
    }

    /// Returns whether the given UDP device ID is currently allowed to connect.
    #[must_use]
    pub fn wifi_device_allowed(&self, id: &str) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .allows(id, Instant::now())
    }

    /// Records an unapproved Wi-Fi tracker handshake for user approval unless ignored.
    pub fn record_pending_wifi(&self, id: &str, mac: Option<[u8; 6]>, remote: SocketAddr) {
        if self
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .contains(&id.to_ascii_uppercase())
        {
            return;
        }
        let now = Instant::now();
        let mut pending = self
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned");
        pending.retain(|_, (_, seen_at)| {
            now.saturating_duration_since(*seen_at) < WIFI_DISCOVERY_WINDOW
        });
        let is_new = !pending.keys().any(|key| key.eq_ignore_ascii_case(id));
        pending.insert(
            id.into(),
            (
                PendingWifiDevice {
                    id: id.into(),
                    mac,
                    remote,
                },
                now,
            ),
        );
        drop(pending);
        if is_new {
            self.logs.info(
                "udp",
                format!("Discovered unapproved Wi-Fi tracker {id} from {remote}"),
            );
        }
    }

    /// Removes any pending unapproved Wi-Fi discovery entry matching `id`.
    pub fn clear_pending_wifi(&self, id: &str) {
        self.pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    /// Records a UDP tracker handshake and increments its per-device handshake sequence.
    pub fn record_udp_peer_handshake(&self, id: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        if let Some(state) = peers.get_mut(id) {
            state.ip = ip;
            state.handshake_seq = state.handshake_seq.saturating_add(1);
            state.last_seen = now;
        } else {
            peers.insert(
                id.into(),
                UdpPeerState {
                    ip,
                    handshake_seq: 1,
                    last_seen: now,
                },
            );
        }
    }

    /// Refreshes the last-seen timestamp and address for an active UDP tracker peer.
    pub fn touch_udp_peer(&self, id: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        if let Some(state) = peers.get_mut(id) {
            state.ip = ip;
            state.last_seen = now;
        }
    }

    /// Removes a disconnected or forgotten UDP tracker peer from the live table.
    pub fn remove_udp_peer(&self, id: &str) {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    /// Returns the most recently observed IP address for each connected UDP tracker device.
    #[must_use]
    pub fn udp_peer_addrs(&self) -> BTreeMap<Box<str>, IpAddr> {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .iter()
            .map(|(id, state)| (id.clone(), state.ip))
            .collect()
    }

    /// Returns the latest observed handshake sequence for `device_id` (case-insensitive fallback).
    #[must_use]
    pub fn udp_peer_handshake_seq(&self, device_id: &str) -> Option<u64> {
        let peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        peers
            .get(device_id)
            .or_else(|| {
                peers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(device_id))
                    .map(|(_, state)| state)
            })
            .map(|state| state.handshake_seq)
    }

    /// Returns unexpired, still-unapproved Wi-Fi tracker devices awaiting a user decision.
    #[must_use]
    pub fn pending_wifi_devices(&self) -> Vec<PendingWifiDevice> {
        let now = Instant::now();
        let access = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        let mut pending = self
            .pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned");
        pending.retain(|id, (_, seen_at)| {
            now.saturating_duration_since(*seen_at) < WIFI_DISCOVERY_WINDOW
                && !access.allows(id, now)
        });
        pending.values().map(|(device, _)| device.clone()).collect()
    }

    /// Opens a temporary pairing window for one MAC/host or any device (`None`), capped at [`WIFI_DISCOVERY_WINDOW`].
    pub fn allow_wifi_device(
        &self,
        mac_or_any: Option<&str>,
        duration: Duration,
    ) -> Result<(), CommandError> {
        let mut access = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        if self.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        access.grant(mac_or_any, duration);
        drop(access);
        self.unignore_wifi_device(mac_or_any);
        if let Some(id) = mac_or_any {
            self.clear_pending_wifi(id);
        }
        Ok(())
    }

    /// Dismisses an unapproved Wi-Fi device for the remainder of the session.
    pub fn dismiss_wifi_device(&self, id: &str) {
        self.clear_pending_wifi(id);
        self.ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .insert(id.to_ascii_uppercase());
    }

    /// Returns whether `id` is currently dismissed for this session.
    #[must_use]
    pub fn is_wifi_device_ignored(&self, id: &str) -> bool {
        self.ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .contains(&id.to_ascii_uppercase())
    }

    /// Removes any temporary pairing grant for a forgotten Wi-Fi device.
    pub fn forget_wifi_grant(&self, mac_or_host: &str) {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .until
            .retain(|id, _| !id.eq_ignore_ascii_case(mac_or_host));
    }

    fn unignore_wifi_device(&self, id: Option<&str>) {
        let mut ignored = self
            .ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned");
        if let Some(id) = id {
            ignored.remove(&id.to_ascii_uppercase());
        } else {
            ignored.clear();
        }
    }

    /// Enables or disables pose-driven wakes for the desktop IPC loopback self-pipe.
    pub fn set_desktop_ipc_driver_active(&self, active: bool) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.set_active(active);
        }
    }

    /// Wakes the desktop IPC poll loop when an active driver peer is listening for poses.
    pub fn wake_desktop_ipc_for_pose(&self) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.wake_for_pose();
        }
    }

    /// Wakes the desktop IPC poll loop when a raw HID tap subscription receives a report.
    pub fn wake_desktop_ipc_for_hid(&self) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.wake_force();
        }
    }

    /// Returns whether the desktop IPC loop was enabled for this runtime.
    #[must_use]
    pub fn desktop_ipc_enabled(&self) -> bool {
        self.desktop_ipc_waker.is_some()
    }

    /// Drains and rearms the desktop IPC self-pipe after a poll wake.
    pub fn drain_desktop_ipc_wake(&self) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.drain_and_rearm();
        }
    }

    /// Returns the raw Unix file descriptor for the desktop IPC waker socket.
    #[cfg(unix)]
    #[must_use]
    pub fn desktop_ipc_wake_fd(&self) -> Option<std::os::fd::RawFd> {
        self.desktop_ipc_waker.as_ref().map(DesktopIpcWaker::raw_fd)
    }

    /// Returns the raw Windows socket handle for the desktop IPC waker socket.
    #[cfg(windows)]
    #[must_use]
    pub fn desktop_ipc_wake_socket(&self) -> Option<usize> {
        self.desktop_ipc_waker
            .as_ref()
            .map(DesktopIpcWaker::raw_socket)
    }

    /// Admits one [`WorldInput`] into the solver ring, applying backpressure for reliable inputs.
    pub fn admit(&self, mut input: WorldInput, completing_save: bool) -> Result<(), IngressError> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        loop {
            if !state.solver_running || (!completing_save && self.is_stopping()) {
                return Err(IngressError::Closed);
            }
            match state.ring.admit(self.now(), input) {
                Ok(Admission::Accepted(stamp)) => {
                    state.accepted(stamp.at);
                    self.ready.notify_one();
                    return Ok(());
                }
                Ok(Admission::SampleDropped) => return Err(IngressError::QueueFull),
                Err(full) => {
                    input = full.into_input();
                    state.waiting_capacity += 1;
                    state = self.capacity.wait(state).expect("admission lock poisoned");
                    state.waiting_capacity = state.waiting_capacity.saturating_sub(1);
                }
            }
        }
    }

    /// Attempts to admit one [`WorldInput`] without blocking when the ring is full.
    pub fn try_admit(&self, input: WorldInput) -> Result<(), IngressError> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || self.is_stopping() {
            return Err(IngressError::Closed);
        }
        match state.ring.admit(self.now(), input) {
            Ok(Admission::Accepted(stamp)) => {
                state.accepted(stamp.at);
                self.ready.notify_one();
                Ok(())
            }
            Ok(Admission::SampleDropped) | Err(_) => Err(IngressError::QueueFull),
        }
    }

    /// Allocates a command ticket, admits the constructed input, and wakes the solver.
    pub fn submit_command(
        &self,
        tickets: &Mutex<BTreeMap<NonZeroU64, Sender<Reply>>>,
        make_input: impl FnOnce(NonZeroU64) -> WorldInput,
    ) -> Result<CommandTicket, CommandError> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || self.is_stopping() {
            return Err(CommandError::ShuttingDown);
        }
        let ticket_id = state.next_ticket;
        let input = make_input(ticket_id);
        let Ok(Admission::Accepted(stamp)) = state.ring.admit(self.now(), input) else {
            return Err(CommandError::Busy);
        };
        let (sender, reply) = mpsc::channel();
        tickets
            .lock()
            .expect("ticket lock poisoned")
            .insert(ticket_id, sender);
        state.next_ticket = ticket_id
            .checked_add(1)
            .expect("command ticket IDs exhausted");
        state.accepted(stamp.at);
        self.ready.notify_one();
        Ok(CommandTicket::new(reply))
    }

    /// Replaces the cached persisted snapshot, bumps [`Self::persisted_gen`], and prunes newly allowed Wi-Fi peers.
    pub fn update_persisted(&self, snapshot: PersistentSnapshot) {
        let mut access = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        access.persisted = snapshot;
        self.persisted_gen.fetch_add(1, Ordering::Release);
        let now = Instant::now();
        self.pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|id, _| !access.allows(id, now));
        self.ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .retain(|id| !access.allows(id, now));
    }

    /// Marks the solver thread as stopped and wakes any admission callers waiting on capacity.
    pub fn mark_solver_stopped(&self) {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        state.solver_running = false;
        self.capacity.notify_all();
    }

    /// Marks the configuration saver thread as stopped and wakes the solver drain loop.
    pub fn mark_saver_stopped(&self) {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        state.saver_running = false;
        self.ready.notify_one();
    }

    /// Queues a prepared `.dangofbt_rec` capture session and wakes the solver.
    pub fn start_capture(&self, request: Start) -> Result<(), String> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || self.is_stopping() {
            return Err(CommandError::ShuttingDown.to_string());
        }
        state.capture.start(request)?;
        self.ready.notify_one();
        Ok(())
    }

    /// Queues stopping the active `.dangofbt_rec` capture session and wakes the solver.
    pub fn stop_capture(&self) -> Result<(), String> {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        if !state.solver_running || self.is_stopping() {
            return Err(CommandError::ShuttingDown.to_string());
        }
        state.capture.stop()?;
        self.ready.notify_one();
        Ok(())
    }

    /// Returns the current `.dangofbt_rec` capture status snapshot.
    #[must_use]
    pub fn capture_status(&self) -> CaptureStatus {
        self.admission
            .lock()
            .expect("admission lock poisoned")
            .capture
            .status()
    }

    /// Runs `f` against the admission-owned [`CaptureControl`] while holding the admission mutex.
    pub fn capture_control<R>(&self, f: impl FnOnce(&mut CaptureControl) -> R) -> R {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        f(&mut state.capture)
    }

    /// Waits for pending inputs or `wake_at`, seals the next solver batch into `events`, and returns
    /// `(horizon, stopping, saver_running, capture_boundary)`.
    pub fn seal_solver_batch(
        &self,
        saver_drained: bool,
        wake_at: MonoTime,
        snap_timer_horizon: impl FnOnce(MonoTime) -> MonoTime,
        events: &mut Vec<StampedWorldInput>,
    ) -> (MonoTime, bool, bool, Boundary) {
        let mut state = self.admission.lock().expect("admission lock poisoned");
        while !state.pending
            && !state.capture.pending()
            && (!self.is_stopping() || (saver_drained && state.saver_running))
            && let Some(delay) = wake_at
                .checked_since(self.now())
                .filter(|delay| !delay.is_zero())
        {
            #[cfg(windows)]
            {
                state = self.ready.wait(&self.admission, state, delay);
            }
            #[cfg(not(windows))]
            {
                (state, _) = self
                    .ready
                    .wait_timeout(state, delay)
                    .expect("admission lock poisoned");
            }
        }
        let raw_horizon = self.now().max(state.last_stamp);
        let horizon = if state.pending {
            raw_horizon
        } else {
            snap_timer_horizon(raw_horizon).max(state.last_stamp)
        };
        state.ring.seal_into(horizon, events);
        if std::mem::take(&mut state.pending) && state.waiting_capacity > 0 {
            self.capacity.notify_all();
        }
        (
            horizon,
            self.is_stopping(),
            state.saver_running,
            state.capture.seal(),
        )
    }
}

/// Shared protocol-agnostic runtime state backing [`super::handle::CoreHandle`] and [`super::subscriptions::IngressPort`].
#[derive(Debug)]
pub struct CoreShared {
    pub config_dir: PathBuf,
    pub control: Arc<Control>,
    pub logs: Arc<ServerLogBuffer>,
    pub pose: PoseReader,
    pub overview: Mutex<(Revision, Arc<OverviewSnapshot>, Revision)>,
    pub checklist: Mutex<ChecklistSnapshot>,
    pub calibration_status: Mutex<CalibrationStatusSnapshot>,
    pub calibration_observer: OnceLock<std::thread::Thread>,
    pub connection_health: Mutex<ConnectionHealthSnapshot>,
    pub profile_catalog: Mutex<ProfileCatalog>,
    pub topology: Mutex<BridgeTopologyLog>,
    pub tickets: Mutex<BTreeMap<NonZeroU64, Sender<Reply>>>,
    pub telemetry: Mutex<BTreeMap<TelemetryTopic, TelemetryRing>>,
    pub game_routing: Arc<Mutex<GameRoutingState>>,
    pub output_availability: Arc<OutputAvailability>,
    pub observer_running: AtomicBool,
    pub steamvr_running: AtomicBool,
    pub steamvr_exit_generation: AtomicU64,
    pub autobone_tx: Mutex<Option<Sender<AutoBoneWorkerMsg>>>,
    pub autobone_active: Mutex<Option<(JobId, Arc<AtomicBool>)>>,
    pub driver_fallback_status: Mutex<DriverFallbackStatusSnapshot>,
    pub native_hand_missing: Mutex<BTreeMap<u64, u8>>,
    pub hid_firmware_hook: OnceLock<Arc<dyn HidFirmwareBridge>>,
    pub hid_tap_hook: OnceLock<Arc<dyn HidTapBridge>>,
}

impl CoreShared {
    /// Creates a new [`CoreShared`] instance from pre-initialized core subsystems.
    #[allow(
        clippy::too_many_arguments,
        reason = "wires pre-initialized core runtime subsystems into the shared state container"
    )]
    #[must_use]
    pub fn new(
        config_dir: PathBuf,
        control: Arc<Control>,
        logs: Arc<ServerLogBuffer>,
        pose: PoseReader,
        overview: (Revision, Arc<OverviewSnapshot>, Revision),
        checklist: ChecklistSnapshot,
        calibration_status: CalibrationStatusSnapshot,
        connection_health: ConnectionHealthSnapshot,
        profile_catalog: ProfileCatalog,
        topology: BridgeTopologyLog,
        game_routing: Arc<Mutex<GameRoutingState>>,
        output_availability: Arc<OutputAvailability>,
        autobone_tx: Option<Sender<AutoBoneWorkerMsg>>,
    ) -> Self {
        Self {
            config_dir,
            control,
            logs,
            pose,
            overview: Mutex::new(overview),
            checklist: Mutex::new(checklist),
            calibration_status: Mutex::new(calibration_status),
            calibration_observer: OnceLock::new(),
            connection_health: Mutex::new(connection_health),
            profile_catalog: Mutex::new(profile_catalog),
            topology: Mutex::new(topology),
            tickets: Mutex::new(BTreeMap::new()),
            telemetry: Mutex::new(BTreeMap::new()),
            game_routing,
            output_availability,
            observer_running: AtomicBool::new(false),
            steamvr_running: AtomicBool::new(false),
            steamvr_exit_generation: AtomicU64::new(0),
            autobone_tx: Mutex::new(autobone_tx),
            autobone_active: Mutex::new(None),
            driver_fallback_status: Mutex::new(DriverFallbackStatusSnapshot::default()),
            native_hand_missing: Mutex::new(BTreeMap::new()),
            hid_firmware_hook: OnceLock::new(),
            hid_tap_hook: OnceLock::new(),
        }
    }

    /// Appends one telemetry sample to the bounded ring for `topic`.
    pub fn push_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        let capacity = match topic {
            TelemetryTopic::TrackerImu(_) => IMU_TELEMETRY_CAPACITY,
            TelemetryTopic::TrackerRadio(_) => TRACKER_RADIO_TELEMETRY_CAPACITY,
            _ => TELEMETRY_CAPACITY,
        };
        let mut rings = self.telemetry.lock().expect("telemetry lock poisoned");
        let ring = rings.entry(topic).or_insert_with(|| TelemetryRing {
            samples: VecDeque::with_capacity(capacity),
            next: 0,
        });
        if ring.samples.len() == capacity {
            ring.samples.pop_front();
        }
        ring.samples.push_back(sample);
        ring.next += 1;
    }

    /// Appends one 2 Hz radio telemetry sample for tracker `key`.
    pub fn push_tracker_radio(&self, key: TrackerKey, sample: TrackerRadioSample) {
        self.push_telemetry(
            TelemetryTopic::TrackerRadio(key),
            TelemetrySample::TrackerRadio(sample),
        );
    }

    /// Drops retained per-tracker telemetry rings for keys no longer matching `registered`.
    pub fn retain_tracker_telemetry(&self, registered: impl Fn(TrackerKey) -> bool) {
        self.telemetry
            .lock()
            .expect("telemetry lock poisoned")
            .retain(|topic, _| match topic {
                TelemetryTopic::TrackerImu(key) | TelemetryTopic::TrackerRadio(key) => {
                    registered(*key)
                }
                _ => true,
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_engine::AsyncOutcome;

    fn test_control() -> Control {
        Control::new(
            PersistentSnapshot::new(Revision(1)),
            Arc::new(ServerLogBuffer::default()),
            false,
            true,
            true,
            false,
        )
    }

    #[test]
    fn dismiss_wifi_device_ignores_for_session_and_pending_expires() {
        let control = test_control();
        let remote: SocketAddr = "127.0.0.1:12345".parse().unwrap();

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert_eq!(control.pending_wifi_devices().len(), 1);

        control.dismiss_wifi_device("aa:bb:cc:dd:ee:01");
        assert!(control.pending_wifi_devices().is_empty());
        assert!(control.is_wifi_device_ignored("aa:bb:cc:dd:ee:01"));

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert!(control.pending_wifi_devices().is_empty());

        control
            .allow_wifi_device(Some("aa:bb:cc:dd:ee:01"), Duration::from_secs(5))
            .unwrap();
        assert!(!control.is_wifi_device_ignored("AA:BB:CC:DD:EE:01"));

        control.record_pending_wifi("AA:BB:CC:DD:EE:02", None, remote);
        {
            let mut pending = control.pending_wifi.lock().expect("pending lock");
            let entry = pending.get_mut("AA:BB:CC:DD:EE:02").expect("pending entry");
            entry.1 = Instant::now() - WIFI_DISCOVERY_WINDOW - Duration::from_millis(50);
        }
        assert!(control.pending_wifi_devices().is_empty());
    }

    #[test]
    fn try_admit_returns_queue_full_without_blocking() {
        let control = test_control();
        {
            let mut state = control.admission.lock().expect("admission lock poisoned");
            state.ring = AdmissionRing::new(2, 1);
        }
        let dummy = || {
            WorldInput::AsyncCompleted(AsyncOutcome::AutoBoneProgress {
                job: JobId(NonZeroU64::MIN),
                progress: dangofbt_solver::AutoBoneProgress {
                    step: 1,
                    total_steps: 25,
                    slide_rms_m: 0.02,
                },
            })
        };
        assert!(control.try_admit(dummy()).is_ok());
        assert!(control.try_admit(dummy()).is_ok());
        assert_eq!(control.try_admit(dummy()), Err(IngressError::QueueFull));
    }

    #[test]
    fn udp_peer_handshake_seq_tracks_and_matches_case_insensitively() {
        let control = test_control();
        let ip: IpAddr = "192.168.1.42".parse().unwrap();
        assert_eq!(control.udp_peer_handshake_seq("AA:BB:CC:DD:EE:FF"), None);
        control.record_udp_peer_handshake("AA:BB:CC:DD:EE:FF", ip);
        assert_eq!(control.udp_peer_handshake_seq("aa:bb:cc:dd:ee:ff"), Some(1));
        control.record_udp_peer_handshake("AA:BB:CC:DD:EE:FF", ip);
        assert_eq!(control.udp_peer_handshake_seq("AA:BB:CC:DD:EE:FF"), Some(2));
        control.remove_udp_peer("aa:bb:cc:dd:ee:ff");
        assert_eq!(control.udp_peer_handshake_seq("AA:BB:CC:DD:EE:FF"), None);
    }

    #[test]
    fn output_availability_updates_atomically() {
        let availability = OutputAvailability::default();
        assert!(!availability.vrchat_osc_output_active());
        assert!(!availability.vmc_output_active());
        availability.set_vrchat_osc_output_active(true);
        availability.set_vmc_output_active(true);
        assert!(availability.vrchat_osc_output_active());
        assert!(availability.vmc_output_active());
    }
}
