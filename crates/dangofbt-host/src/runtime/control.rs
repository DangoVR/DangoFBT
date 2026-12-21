use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use dangofbt_domain::{CommandError, JobId, MonoTime, ProfileEpoch, Revision};
use dangofbt_engine::{
    Admission, AdmissionRing, BridgeTopologyLog, CalibrationStatusSnapshot, ChecklistSnapshot,
    ConnectionHealthSnapshot, PoseReader, ProfileCatalog, WorldInput,
};
use dangofbt_solver::{AutoBoneOptions, AutoBoneRecording};
use dangofbt_state::{OverviewSnapshot, PersistentSnapshot};

use super::subscriptions::{IngressError, TelemetryRing, TelemetryTopic};
use super::types::{PendingWifiDevice, Reply, WIFI_DISCOVERY_WINDOW};
use crate::bridges::{self, BvhRecordingStatus};
use crate::firmware_manager::FirmwareManager;
use crate::server_logs::ServerLogBuffer;

pub(super) const ADMISSION_CAPACITY: usize = 1024;
pub(super) const CONTROL_RESERVE: usize = 64;

#[derive(Debug)]
pub(super) enum AutoBoneWorkerMsg {
    Run {
        job: JobId,
        epoch: ProfileEpoch,
        recording: Box<AutoBoneRecording>,
        options: AutoBoneOptions,
        cancel: Arc<AtomicBool>,
    },
    Shutdown,
}

#[derive(Debug)]
pub(super) struct PendingBindingsCommand {
    pub(super) command: crate::bindings_provider::BindingsProviderCommand,
    pub(super) reply: Option<(Instant, mpsc::SyncSender<()>)>,
}

impl PendingBindingsCommand {
    pub(super) fn expired(&self) -> bool {
        self.reply
            .as_ref()
            .is_some_and(|(deadline, _)| Instant::now() >= *deadline)
    }
}

#[derive(Debug)]
pub(super) struct EngineShared {
    pub(super) config_dir: PathBuf,
    pub(super) control: Arc<Control>,
    pub(super) logs: Arc<ServerLogBuffer>,
    pub(super) pose: PoseReader,
    pub(super) overview: Mutex<(Revision, Arc<OverviewSnapshot>, Revision)>,
    pub(super) checklist: Mutex<ChecklistSnapshot>,
    pub(super) calibration_status: Mutex<CalibrationStatusSnapshot>,
    pub(super) calibration_observer: OnceLock<std::thread::Thread>,
    pub(super) connection_health: Mutex<ConnectionHealthSnapshot>,
    pub(super) profile_catalog: Mutex<ProfileCatalog>,
    pub(super) topology: Mutex<BridgeTopologyLog>,
    pub(super) tickets: Mutex<BTreeMap<NonZeroU64, Sender<Reply>>>,
    pub(super) telemetry: Mutex<BTreeMap<TelemetryTopic, TelemetryRing>>,
    pub(super) force_oscquery: bool,
    pub(super) oscquery_addr: Mutex<Option<SocketAddr>>,
    pub(super) vrc_osc: bridges::VrchatOscSharedState,
    pub(super) vmc: bridges::VmcSharedState,
    pub(super) firmware: FirmwareManager,
    pub(super) hid_firmware: crate::hid_receiver::FirmwareRoutes,
    pub(super) bvh_status: Arc<Mutex<BvhRecordingStatus>>,
    pub(super) bindings_provider_health:
        Arc<std::sync::RwLock<crate::bindings_provider::BindingsProviderHealth>>,
    pub(super) bindings_provider_auto_start: AtomicBool,
    pub(super) bindings_provider_cmd: Mutex<Option<PendingBindingsCommand>>,
    pub(super) bindings_provider_clear_override: AtomicBool,
    pub(super) observer_running: AtomicBool,
    pub(super) steamvr_running: AtomicBool,
    pub(super) steamvr_exit_generation: AtomicU64,
    pub(super) autobone_tx: Mutex<Option<Sender<AutoBoneWorkerMsg>>>,
    pub(super) autobone_active: Mutex<Option<(JobId, Arc<AtomicBool>)>>,
    pub(super) driver_fallback_status: Mutex<super::types::DriverFallbackStatusSnapshot>,
    pub(super) native_hand_missing: Mutex<BTreeMap<u64, u8>>,
}

#[derive(Debug, Clone)]
pub(super) struct UdpPeerState {
    pub(super) ip: IpAddr,
    pub(super) handshake_seq: u64,
    pub(super) last_seen: Instant,
}

#[derive(Debug)]
pub(crate) struct Control {
    pub(super) epoch: Instant,
    pub(super) epoch_os_ns: u64,
    pub(super) stopping: AtomicBool,
    pub(super) bind_loopback_only: bool,
    pub(super) udp_port_pinned: bool,
    pub(super) ui_fast_overview: AtomicUsize,
    pub(super) fast_subscribers: AtomicUsize,
    pub(super) next_session: AtomicU64,
    pub(super) persisted_gen: AtomicU64,
    pub(super) failed_save_revision: AtomicU64,
    pub(super) logs: Arc<ServerLogBuffer>,
    pub(super) admission: Mutex<AdmissionState>,
    pub(super) wifi_access: Mutex<WifiAccess>,
    pub(super) udp_peers: Mutex<BTreeMap<Box<str>, UdpPeerState>>,
    pub(super) pending_wifi: Mutex<BTreeMap<Box<str>, (PendingWifiDevice, Instant)>>,
    pub(super) ignored_wifi: Mutex<BTreeSet<String>>,
    #[cfg(not(windows))]
    pub(super) ready: Condvar,
    #[cfg(windows)]
    pub(super) ready: super::windows_deadline::SolverWake,
    pub(super) capacity: Condvar,
    pub(super) stop_mutex: Mutex<()>,
    pub(super) stop_cvar: Condvar,
    pub(super) observer_wake_gen: AtomicU64,
    pub(super) desktop_ipc_waker: Option<bridges::DesktopIpcWaker>,
}

#[derive(Debug)]
pub(super) struct WifiAccess {
    pub(super) auto_allow_unknown: bool,
    pub(super) persisted: PersistentSnapshot,
    pub(super) until: BTreeMap<String, Instant>,
    pub(super) any_until: Option<Instant>,
}

impl WifiAccess {
    pub(super) fn allows(&self, id: &str, now: Instant) -> bool {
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

    pub(super) fn grant(&mut self, id: Option<&str>, duration: Duration) {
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

#[derive(Debug)]
pub(super) struct AdmissionState {
    pub(super) capture: crate::recording::capture::CaptureControl,
    pub(super) ring: AdmissionRing,
    pub(super) last_stamp: MonoTime,
    pub(super) next_ticket: NonZeroU64,
    pub(super) waiting_capacity: usize,
    pub(super) pending: bool,
    pub(super) solver_running: bool,
    pub(super) saver_running: bool,
}

impl AdmissionState {
    pub(super) fn accepted(&mut self, at: MonoTime) {
        self.last_stamp = at;
        self.pending = true;
    }
}

impl Control {
    pub(crate) fn now(&self) -> MonoTime {
        MonoTime::from_elapsed(self.epoch.elapsed())
    }

    pub(crate) fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
    }

    pub(crate) fn set_desktop_ipc_driver_active(&self, active: bool) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.set_active(active);
        }
    }

    pub(crate) fn wake_desktop_ipc_for_pose(&self) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.wake_for_pose();
        }
    }

    pub(crate) fn drain_desktop_ipc_wake(&self) {
        if let Some(waker) = &self.desktop_ipc_waker {
            waker.drain_and_rearm();
        }
    }

    #[cfg(unix)]
    pub(crate) fn desktop_ipc_wake_fd(&self) -> Option<std::os::fd::RawFd> {
        self.desktop_ipc_waker
            .as_ref()
            .map(bridges::DesktopIpcWaker::raw_fd)
    }

    #[cfg(windows)]
    pub(crate) fn desktop_ipc_wake_socket(&self) -> Option<usize> {
        self.desktop_ipc_waker
            .as_ref()
            .map(bridges::DesktopIpcWaker::raw_socket)
    }

    pub(crate) fn is_fast_overview(&self) -> bool {
        self.ui_fast_overview.load(Ordering::Relaxed) > 0
            || self.fast_subscribers.load(Ordering::Relaxed) > 0
    }

    pub(crate) fn persisted_gen(&self) -> u64 {
        self.persisted_gen.load(Ordering::Acquire)
    }

    pub(crate) fn bind_loopback_only(&self) -> bool {
        self.bind_loopback_only
    }

    pub(crate) fn udp_port_pinned(&self) -> bool {
        self.udp_port_pinned
    }

    pub(crate) fn desired_udp_port(&self) -> u16 {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .tracker_port()
    }

    pub(crate) fn udp_disconnect_after(&self) -> Duration {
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

    pub(crate) fn with_wifi_devices<R>(
        &self,
        f: impl FnOnce(&dangofbt_state::DevicesConfig, bool, u64) -> R,
    ) -> R {
        let guard = self.wifi_access.lock().expect("Wi-Fi access lock poisoned");
        let persisted_gen = self.persisted_gen.load(Ordering::Acquire);
        f(
            guard.persisted.devices(),
            guard.persisted.settings().global_mag_enabled(),
            persisted_gen,
        )
    }

    pub(crate) fn logs(&self) -> &Arc<ServerLogBuffer> {
        &self.logs
    }

    pub(crate) fn wifi_device_allowed(&self, id: &str) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .allows(id, Instant::now())
    }

    #[cfg(feature = "hid")]
    pub(crate) fn trackers_over_hid(&self) -> bool {
        self.wifi_access
            .lock()
            .expect("Wi-Fi access lock poisoned")
            .persisted
            .settings()
            .trackers_over_hid()
    }

    pub(crate) fn record_udp_peer_handshake(&self, id: &str, ip: IpAddr) {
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

    pub(crate) fn touch_udp_peer(&self, id: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut peers = self.udp_peers.lock().expect("UDP peer map poisoned");
        if let Some(state) = peers.get_mut(id) {
            state.ip = ip;
            state.last_seen = now;
        }
    }

    pub(crate) fn remove_udp_peer(&self, id: &str) {
        self.udp_peers
            .lock()
            .expect("UDP peer map poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    pub(crate) fn record_pending_wifi(&self, id: &str, mac: Option<[u8; 6]>, remote: SocketAddr) {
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

    pub(crate) fn clear_pending_wifi(&self, id: &str) {
        self.pending_wifi
            .lock()
            .expect("pending Wi-Fi lock poisoned")
            .retain(|key, _| !key.eq_ignore_ascii_case(id));
    }

    pub(super) fn ignore_wifi_device(&self, id: &str) {
        self.clear_pending_wifi(id);
        self.ignored_wifi
            .lock()
            .expect("ignored Wi-Fi lock poisoned")
            .insert(id.to_ascii_uppercase());
    }

    pub(super) fn unignore_wifi_device(&self, id: Option<&str>) {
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

    pub(super) fn stop(&self) {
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

    pub(crate) fn wake_observer(&self) {
        let _guard = self.stop_mutex.lock().expect("stop lock poisoned");
        self.observer_wake_gen.fetch_add(1, Ordering::AcqRel);
        self.stop_cvar.notify_all();
    }

    pub(super) fn wait_stopping_or_wake(&self, timeout: Duration, last_gen: &mut u64) -> bool {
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

    pub(crate) fn wait_stopping(&self, timeout: Duration) -> bool {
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

    pub(super) fn admit(
        &self,
        mut input: WorldInput,
        completing_save: bool,
    ) -> Result<(), IngressError> {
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

    pub(super) fn try_admit(&self, input: WorldInput) -> Result<(), IngressError> {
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
}

/// The result of one accepted command submission.
#[derive(Debug)]
pub struct CommandTicket {
    pub(super) reply: Receiver<Reply>,
}

impl CommandTicket {
    #[cfg(any(test, target_os = "linux", windows))]
    pub(crate) fn wait_timeout(self, timeout: Duration) -> Result<Reply, mpsc::RecvTimeoutError> {
        self.reply.recv_timeout(timeout)
    }

    /// Waits until the solver applies or rejects the command.
    pub fn wait_blocking(self) -> Reply {
        self.reply.recv().unwrap_or(Err(CommandError::ShuttingDown))
    }
}
