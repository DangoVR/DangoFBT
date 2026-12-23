//! SteamVR input runs on its own thread, separate from the tracker driver's handshake.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::time::{Duration, Instant};

use dangofbt_host_core::{Control, CoreHandle, LogLevel, ServerLogBuffer};

#[cfg(any(target_os = "linux", windows))]
pub use dangofbt_bindings_provider::BindingAction;
pub use dangofbt_host_core::{
    BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState, PendingBindingsCommand,
    RetryState,
};
#[cfg(any(target_os = "linux", windows))]
pub use desktop::{BindingsProviderSupervisor, dispatch_action};

/// Shared bindings-provider health, auto-start flag, and pending command mailbox.
///
/// Owned by host services rather than `CoreShared` so protocol-agnostic core state stays
/// free of SteamVR bindings fields.
#[derive(Debug, Clone)]
pub struct BindingsProviderStateHandle {
    health: Arc<RwLock<BindingsProviderHealth>>,
    auto_start: Arc<AtomicBool>,
    cmd: Arc<Mutex<Option<PendingBindingsCommand>>>,
    clear_override: Arc<AtomicBool>,
}

impl BindingsProviderStateHandle {
    /// Creates a new shared state handle seeded with `auto_start`.
    #[must_use]
    pub fn new(auto_start: bool) -> Self {
        Self {
            health: Arc::new(RwLock::new(BindingsProviderHealth::default())),
            auto_start: Arc::new(AtomicBool::new(auto_start)),
            cmd: Arc::new(Mutex::new(None)),
            clear_override: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Assembles a state handle from pre-constructed shared primitives.
    #[must_use]
    pub fn from_parts(
        health: Arc<RwLock<BindingsProviderHealth>>,
        auto_start: Arc<AtomicBool>,
        cmd: Arc<Mutex<Option<PendingBindingsCommand>>>,
        clear_override: Arc<AtomicBool>,
    ) -> Self {
        Self {
            health,
            auto_start,
            cmd,
            clear_override,
        }
    }

    /// Returns the shared health lock.
    #[must_use]
    pub fn health_lock(&self) -> &Arc<RwLock<BindingsProviderHealth>> {
        &self.health
    }

    /// Returns the shared auto-start flag.
    #[must_use]
    pub fn auto_start_flag(&self) -> &Arc<AtomicBool> {
        &self.auto_start
    }

    /// Returns the shared pending command slot.
    #[must_use]
    pub fn pending_command_lock(&self) -> &Arc<Mutex<Option<PendingBindingsCommand>>> {
        &self.cmd
    }

    /// Returns the shared manual-override reset flag.
    #[must_use]
    pub fn clear_override_flag(&self) -> &Arc<AtomicBool> {
        &self.clear_override
    }

    /// Returns SteamVR input health independently of the tracker's `driverBindings` handshake.
    #[must_use]
    pub fn health(&self) -> BindingsProviderHealth {
        self.health
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Returns whether the bindings provider should start automatically when SteamVR runs.
    #[must_use]
    pub fn auto_start(&self) -> bool {
        self.auto_start.load(Ordering::Acquire)
    }

    /// Records the last SteamVR auto-launch failure separately from input polling.
    pub fn report_autolaunch(&self, logs: &ServerLogBuffer, error: Option<&str>) {
        if let Some(error) = error {
            logs.push(
                LogLevel::Error,
                "steamvr",
                format!("SteamVR auto-launch: {error}"),
            );
        }
        if let Ok(mut health) = self.health.write() {
            health.autolaunch_error = error.map(str::to_owned);
        }
    }

    /// Updates the auto-start preference and wakes the observer thread when it changes.
    pub fn set_auto_start(&self, enabled: bool, control: &Control) {
        if self.auto_start.swap(enabled, Ordering::AcqRel) == enabled {
            return;
        }
        if cfg!(any(target_os = "linux", windows)) {
            self.clear_override.store(true, Ordering::Release);
            control.wake_observer();
        }
    }

    /// Queues a manual bindings-provider command without waiting for reconciliation.
    pub fn control(&self, cmd: BindingsProviderCommand, control: &Control) {
        if cmd == BindingsProviderCommand::Disable {
            self.auto_start.store(false, Ordering::Release);
        }
        if !cfg!(any(target_os = "linux", windows)) {
            return;
        }
        if let Ok(mut slot) = self.cmd.lock() {
            *slot = Some(PendingBindingsCommand {
                command: cmd,
                reply: None,
            });
        }
        control.wake_observer();
    }

    /// Queues a manual bindings-provider command and waits up to `timeout` for reconciliation.
    pub fn control_and_wait(
        &self,
        cmd: BindingsProviderCommand,
        timeout: Duration,
        core: &CoreHandle,
    ) -> Result<(), String> {
        if !core.observer_running() {
            return Err("SteamVR shortcut monitor is unavailable".into());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut slot = self
                .cmd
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
        core.control().wake_observer();
        rx.recv_timeout(timeout).map_err(|err| match err {
            mpsc::RecvTimeoutError::Timeout => "SteamVR shortcut command timed out".to_owned(),
            mpsc::RecvTimeoutError::Disconnected => "SteamVR shortcut monitor stopped".to_owned(),
        })
    }

    /// Consumes and returns whether a manual-override reset was requested.
    #[must_use]
    pub fn take_clear_override(&self) -> bool {
        self.clear_override.swap(false, Ordering::AcqRel)
    }

    /// Pops the pending manual command if one is queued and has not expired.
    #[must_use]
    pub fn take_pending_command(&self) -> Option<PendingBindingsCommand> {
        self.cmd
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
            .filter(|pending| !pending.expired())
    }
}

#[cfg(any(target_os = "linux", windows))]
mod desktop {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, RwLock, mpsc};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use dangofbt_bindings_provider::{
        BindingAction, POLL_INTERVAL, connect, materialize_resources,
    };
    use dangofbt_domain::{Bone, Command, ResetKind};
    use dangofbt_host_core::{CoreHandle, LogLevel, ServerLogBuffer, WeakCoreHandle};
    use dangofbt_state::MountingMethod;
    use openvr_actions::StepOutcome;

    use super::{
        BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState,
        BindingsProviderStateHandle, RetryState,
    };

    const LOG_SOURCE: &str = "bindings_provider";
    const FAILURE_BACKOFF: Duration = Duration::from_secs(5);
    const MAX_AUTO_RETRIES: u32 = 3;
    const HEALTHY_RUN_THRESHOLD: Duration = Duration::from_secs(10);
    // Initialization can spend 30 s waiting for a wireless headset, then retry the manifest.
    const CONNECT_TIMEOUT: Duration = Duration::from_secs(40);
    const POLL_TIMEOUT: Duration = Duration::from_secs(5);
    const STOP_GRACE: Duration = Duration::from_millis(250);

    /// Translates one SteamVR controller shortcut action into a runtime engine command.
    pub fn dispatch_action(core: &CoreHandle, action: BindingAction) -> Result<(), String> {
        let command = match action {
            BindingAction::YawReset => Command::Reset(ResetKind::Yaw),
            BindingAction::FullReset => Command::Reset(ResetKind::Full),
            BindingAction::MountingCalibration => {
                let method = core.persistent_snapshot().settings().mounting_method();
                Command::Reset(if method == MountingMethod::Step {
                    ResetKind::MountingStep
                } else {
                    ResetKind::MountingPose { parts: None }
                })
            }
            BindingAction::FeetMountingCalibration => Command::Reset(ResetKind::MountingPose {
                parts: Some(Box::new([Bone::LeftFoot, Bone::RightFoot])),
            }),
            BindingAction::ToggleTracking => {
                Command::SetPauseTracking(!core.overview_snapshot().tracking_paused)
            }
        };
        let ticket = core
            .submit_command(command)
            .map_err(|err| err.to_string())?;
        ticket
            .wait_timeout(Duration::from_millis(500))
            .map_err(|err| format!("No command acknowledgment: {err}"))?
            .map(|_| ())
            .map_err(|err| err.to_string())
    }

    fn run(
        core: WeakCoreHandle,
        health: &RwLock<BindingsProviderHealth>,
        signals: &WorkerSignals,
        #[cfg(windows)] startup: crate::steamvr_status::OpenVrStartup,
    ) -> Result<(), String> {
        // A blocked foreign call must not retain the runtime or any of its locks.
        let Some(resources) = core
            .upgrade()
            .map(|c| c.config_dir().join("bindings-provider"))
        else {
            return Ok(());
        };
        let manifest = materialize_resources(&resources)
            .map_err(|err| format!("Failed to write SteamVR bindings: {err}"))?;
        if signals.cancelled() {
            return Ok(());
        }
        let mut backend = connect(&manifest, &signals.stop)?;
        #[cfg(windows)]
        drop(startup);
        signals.check_progress(Instant::now())?;
        if let Ok(mut guard) = health.write() {
            if signals.cancelled() {
                return Ok(());
            }
            guard.state = BindingsProviderState::Running;
        }
        if let Some(core) = core.upgrade() {
            core.push_log(LogLevel::Info, LOG_SOURCE, "SteamVR input connected");
        }
        while !signals.cancelled() {
            signals.heartbeat();
            backend.service_requests();
            if signals.cancelled() {
                break;
            }
            signals.check_progress(Instant::now())?;
            let outcome = backend.poll_actions(|action| {
                if !signals.cancelled()
                    && signals.check_progress(Instant::now()).is_ok()
                    && let Some(core) = core.upgrade()
                    && let Err(err) = dispatch_action(&core, action)
                {
                    core.push_log(
                        LogLevel::Warn,
                        LOG_SOURCE,
                        format!("{action:?} failed: {err}"),
                    );
                }
            })?;
            if outcome == StepOutcome::Quit {
                break;
            }
            signals.check_progress(Instant::now())?;
            thread::park_timeout(POLL_INTERVAL);
        }
        Ok(())
    }

    #[derive(Debug)]
    struct WorkerSignals {
        stop: AtomicBool,
        started: Instant,
        last_poll_ms: AtomicU64,
    }

    impl WorkerSignals {
        fn cancelled(&self) -> bool {
            self.stop.load(Ordering::Acquire)
        }

        fn heartbeat(&self) {
            self.last_poll_ms
                .store(self.started.elapsed().as_millis() as u64, Ordering::Relaxed);
        }

        fn check_progress(&self, now: Instant) -> Result<(), &'static str> {
            let age = now.saturating_duration_since(self.started);
            match self.last_poll_ms.load(Ordering::Relaxed) {
                u64::MAX if age >= CONNECT_TIMEOUT => Err("OpenVR initialization timed out"),
                ms if age.saturating_sub(Duration::from_millis(ms)) >= POLL_TIMEOUT => {
                    Err("OpenVR input stopped responding")
                }
                _ => Ok(()),
            }
        }
    }

    #[derive(Debug)]
    struct Worker {
        signals: Arc<WorkerSignals>,
        handle: JoinHandle<()>,
        done: mpsc::Receiver<Result<(), String>>,
    }

    impl Worker {
        fn spawn(
            run: impl FnOnce(&WorkerSignals) -> Result<(), String> + Send + 'static,
        ) -> std::io::Result<Self> {
            let signals = Arc::new(WorkerSignals {
                stop: AtomicBool::new(false),
                started: Instant::now(),
                last_poll_ms: AtomicU64::new(u64::MAX),
            });
            let signal = Arc::clone(&signals);
            let (tx, done) = mpsc::sync_channel(1);
            let handle = thread::Builder::new()
                .name("dangofbt-bindings".into())
                .spawn(move || {
                    let result = run(&signal);
                    let _ = tx.send(result);
                })?;
            Ok(Self {
                signals,
                handle,
                done,
            })
        }
    }

    /// Supervises the background SteamVR controller-bindings worker across SteamVR sessions.
    #[derive(Debug)]
    pub struct BindingsProviderSupervisor {
        worker: Option<Worker>,
        state: BindingsProviderStateHandle,
        logs: Arc<ServerLogBuffer>,
        vrserver_pid: Option<u32>,
        manual_override: Option<bool>,
        quit: bool,
        consecutive_failures: u32,
        retry_after: Option<Instant>,
        running_since: Option<Instant>,
    }

    impl BindingsProviderSupervisor {
        /// Creates a supervisor backed by `state` and `logs`.
        #[must_use]
        pub fn new(state: BindingsProviderStateHandle, logs: Arc<ServerLogBuffer>) -> Self {
            Self {
                worker: None,
                state,
                logs,
                vrserver_pid: None,
                manual_override: None,
                quit: false,
                consecutive_failures: 0,
                retry_after: None,
                running_since: None,
            }
        }

        /// Clears session-scoped manual overrides, quit suppression, and failure backoff.
        pub fn clear_manual_override(&mut self) {
            self.manual_override = None;
            self.quit = false;
            self.consecutive_failures = 0;
            self.retry_after = None;
        }

        /// Consumes pending state-handle requests, reconciles the worker, and signals any waiter.
        pub fn poll(&mut self, core: &CoreHandle, driver_enabled: bool, vrserver_pid: Option<u32>) {
            if self.state.take_clear_override() {
                self.clear_manual_override();
            }
            let pending_cmd = self.state.take_pending_command();
            let command = pending_cmd.as_ref().map(|pending| pending.command);
            if command == Some(BindingsProviderCommand::Disable) {
                self.state.auto_start.store(false, Ordering::Release);
            }
            self.reconcile(core, driver_enabled, vrserver_pid, command);
            if let Some((_, tx)) = pending_cmd.and_then(|pending| pending.reply) {
                let _ = tx.try_send(());
            }
        }

        /// Reconciles the background bindings worker against the observed SteamVR session.
        pub fn reconcile(
            &mut self,
            core: &CoreHandle,
            driver_enabled: bool,
            vrserver_pid: Option<u32>,
            command: Option<BindingsProviderCommand>,
        ) {
            self.reconcile_at(
                driver_enabled,
                self.state.auto_start(),
                vrserver_pid,
                command,
                Instant::now(),
                |_pid, health| {
                    #[cfg(windows)]
                    let Some(startup) = crate::steamvr_status::try_openvr_start(_pid)? else {
                        return Ok(None);
                    };
                    let weak = core.weak_handle();
                    Worker::spawn(move |signals| {
                        run(
                            weak,
                            &health,
                            signals,
                            #[cfg(windows)]
                            startup,
                        )
                    })
                    .map(Some)
                },
            );
        }

        fn reconcile_at(
            &mut self,
            enabled: bool,
            auto_start: bool,
            vrserver_pid: Option<u32>,
            command: Option<BindingsProviderCommand>,
            now: Instant,
            start: impl FnOnce(
                u32,
                Arc<RwLock<BindingsProviderHealth>>,
            ) -> std::io::Result<Option<Worker>>,
        ) {
            use BindingsProviderState as State;

            let changed = vrserver_pid != self.vrserver_pid;
            let disabled = !enabled || command == Some(BindingsProviderCommand::Disable);
            if changed || disabled {
                self.vrserver_pid = vrserver_pid;
                self.clear_manual_override();
            }
            if vrserver_pid.is_some() && !disabled {
                match command {
                    Some(BindingsProviderCommand::Start | BindingsProviderCommand::Restart) => {
                        self.clear_manual_override();
                        self.manual_override = Some(true);
                    }
                    Some(BindingsProviderCommand::Stop) => self.manual_override = Some(false),
                    _ => {}
                }
            }
            let active_pid =
                vrserver_pid.filter(|_| !disabled && self.manual_override.unwrap_or(auto_start));
            if (changed
                || active_pid.is_none()
                || command == Some(BindingsProviderCommand::Restart))
                && !self.stop_worker()
            {
                return;
            }
            let Some(pid) = active_pid else {
                self.set_state(if disabled {
                    State::Disabled
                } else if self.manual_override == Some(false) {
                    State::Stopped
                } else if auto_start {
                    State::WaitingForSteamVr
                } else {
                    State::Disabled
                });
                return;
            };

            self.reap(now);
            if self.quit {
                self.set_state(if auto_start {
                    State::WaitingForSteamVr
                } else {
                    State::Disabled
                });
                return;
            }
            if self.worker.is_some()
                || self.consecutive_failures >= MAX_AUTO_RETRIES
                || self.retry_after.is_some_and(|t| now < t)
            {
                return;
            }

            self.set_state(State::WaitingForSteamVr);
            match start(pid, Arc::clone(&self.state.health)) {
                Ok(None) => {}
                Ok(Some(worker)) => {
                    self.worker = Some(worker);
                    if let Ok(mut health) = self.state.health.write() {
                        health.launch_count = health.launch_count.saturating_add(1);
                    }
                    self.logs.info(LOG_SOURCE, "Started SteamVR input worker");
                }
                #[cfg(any(windows, test))]
                Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
                    let reason = format!(
                        "SteamVR controller shortcuts (PID {}) cannot start for vrserver PID {pid}: {err}",
                        std::process::id()
                    );
                    self.consecutive_failures = MAX_AUTO_RETRIES;
                    self.logs.error(LOG_SOURCE, reason.as_str());
                    self.publish_failure(reason);
                }
                Err(err) => {
                    self.failed(now, format!("Failed to start SteamVR input worker: {err}"))
                }
            }
        }

        fn reap(&mut self, now: Instant) {
            let Some(worker) = &self.worker else { return };
            if worker.signals.cancelled() {
                // Keep the slot occupied until OpenVR has actually released its session.
                if self.stop_worker() && self.consecutive_failures > 0 {
                    self.publish_failure("OpenVR input timed out".into());
                }
                return;
            }
            let result = match worker.done.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Err("SteamVR input worker panicked".into())
                }
                Err(mpsc::TryRecvError::Empty) => {
                    if let Err(reason) = worker.signals.check_progress(now) {
                        self.failed(now, reason.into());
                        self.stop_worker();
                    } else if self.consecutive_failures > 0
                        && self
                            .state
                            .health
                            .read()
                            .is_ok_and(|h| h.state == BindingsProviderState::Running)
                        && now.duration_since(*self.running_since.get_or_insert(now))
                            >= HEALTHY_RUN_THRESHOLD
                    {
                        self.consecutive_failures = 0;
                    }
                    return;
                }
            };
            self.worker = None;
            self.running_since = None;
            match result {
                Ok(()) => {
                    self.logs
                        .info(LOG_SOURCE, "SteamVR requested input shutdown");
                    self.quit = true;
                    self.manual_override = None;
                }
                Err(reason) => self.failed(now, reason),
            }
        }

        fn failed(&mut self, now: Instant, reason: String) {
            self.consecutive_failures += 1;
            self.retry_after = Some(now + FAILURE_BACKOFF);
            self.logs.error(LOG_SOURCE, reason.as_str());
            if self.consecutive_failures == MAX_AUTO_RETRIES {
                self.logs.warn(
                    LOG_SOURCE,
                    "Automatic retries paused until manual retry or SteamVR restart",
                );
            }
            self.publish_failure(reason);
        }

        fn publish_failure(&self, reason: String) {
            let retry = if self.consecutive_failures >= MAX_AUTO_RETRIES {
                RetryState::Paused
            } else {
                RetryState::Backoff
            };
            self.set_state(BindingsProviderState::Failed { reason, retry });
        }

        fn set_state(&self, state: BindingsProviderState) {
            if let Ok(mut health) = self.state.health.write() {
                health.state = state;
            }
        }

        fn stop_worker(&mut self) -> bool {
            self.running_since = None;
            let Some(worker) = &self.worker else {
                return true;
            };
            let stopping = worker.signals.stop.swap(true, Ordering::AcqRel);
            if !stopping {
                worker.handle.thread().unpark();
            }
            let grace = if stopping { Duration::ZERO } else { STOP_GRACE };
            match worker.done.recv_timeout(grace) {
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if !stopping {
                        let reason = "OpenVR did not finish stopping".to_owned();
                        self.logs.error(LOG_SOURCE, reason.as_str());
                        self.set_state(BindingsProviderState::Failed {
                            reason,
                            retry: RetryState::Blocked,
                        });
                    }
                    return false;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.logs.error(LOG_SOURCE, "SteamVR input worker panicked");
                }
                Ok(_) => self.logs.info(LOG_SOURCE, "Stopped SteamVR input worker"),
            }
            self.worker = None;
            true
        }
    }

    impl Drop for BindingsProviderSupervisor {
        fn drop(&mut self) {
            if self.stop_worker() {
                self.set_state(BindingsProviderState::Disabled);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use BindingsProviderCommand::{Disable, Restart, Start, Stop};
        use BindingsProviderState::{Disabled, Failed, Stopped, WaitingForSteamVr};

        fn supervisor() -> BindingsProviderSupervisor {
            BindingsProviderSupervisor::new(
                BindingsProviderStateHandle::new(false),
                Arc::new(ServerLogBuffer::with_capacity(32)),
            )
        }

        fn parked(
            _: u32,
            health: Arc<RwLock<BindingsProviderHealth>>,
        ) -> std::io::Result<Option<Worker>> {
            health.write().unwrap().state = BindingsProviderState::Running;
            Worker::spawn(|signals| {
                while !signals.cancelled() {
                    thread::park();
                }
                Ok(())
            })
            .map(Some)
        }

        fn wait_for_exit(sup: &BindingsProviderSupervisor) {
            let worker = sup.worker.as_ref().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !worker.handle.is_finished() {
                assert!(Instant::now() < deadline, "worker failed to exit");
                thread::yield_now();
            }
        }

        #[test]
        fn access_denied_pauses_shortcuts_until_manual_retry_or_new_vrserver() {
            let mut sup = supervisor();
            let now = Instant::now();
            let denied = |_, _| Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
            sup.reconcile_at(true, true, Some(100), None, now, denied);
            sup.reconcile_at(true, true, Some(100), None, now + FAILURE_BACKOFF, parked);
            assert!(matches!(
                sup.state.health().state,
                Failed {
                    retry: RetryState::Paused,
                    ..
                }
            ));
            assert_eq!(sup.state.health().launch_count, 0);
            assert!(sup.logs.snapshot().iter().any(|entry| {
                entry.level == LogLevel::Error
                    && entry.message.contains("controller shortcuts")
                    && entry
                        .message
                        .contains(&format!("PID {}", std::process::id()))
                    && entry.message.contains("vrserver PID 100")
            }));

            sup.reconcile_at(true, true, Some(100), Some(Start), now, parked);
            assert_eq!(sup.state.health().launch_count, 1);
            sup.reconcile_at(true, true, Some(100), Some(Restart), now, denied);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert_eq!(sup.state.health().launch_count, 2);
            assert_eq!(sup.state.health().state, BindingsProviderState::Running);
        }

        #[test]
        fn shortcuts_wait_for_another_initializer_without_spending_retries() {
            let mut sup = supervisor();
            let now = Instant::now();
            for probe in 0..=MAX_AUTO_RETRIES {
                let command = (probe == 0).then_some(Start);
                sup.reconcile_at(true, false, Some(100), command, now, |pid, _| {
                    assert_eq!(pid, 100);
                    Ok(None)
                });
            }
            assert_eq!(sup.state.health().state, WaitingForSteamVr);
            assert_eq!(sup.state.health().launch_count, 0);
            assert_eq!(sup.consecutive_failures, 0);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            assert_eq!(sup.state.health().launch_count, 1);
            assert_eq!(sup.state.health().state, BindingsProviderState::Running);
        }

        #[test]
        fn worker_follows_steamvr_session_and_driver_enablement() {
            let mut sup = supervisor();
            let health = Arc::clone(sup.state.health_lock());
            let now = Instant::now();
            sup.reconcile_at(true, true, None, None, now, parked);
            assert_eq!(health.read().unwrap().state, WaitingForSteamVr);
            assert!(sup.worker.is_none());

            sup.reconcile_at(true, true, Some(100), None, now, parked);
            let first = Arc::clone(&sup.worker.as_ref().unwrap().signals);
            sup.reconcile_at(true, true, Some(100), None, now, parked);
            assert_eq!(health.read().unwrap().launch_count, 1);
            assert!(!first.cancelled());
            assert_eq!(health.read().unwrap().state, BindingsProviderState::Running);

            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert!(first.cancelled());
            assert_eq!(health.read().unwrap().launch_count, 2);
            sup.reconcile_at(true, true, None, None, now, parked);
            assert!(sup.worker.is_none());
            assert_eq!(health.read().unwrap().state, WaitingForSteamVr);

            sup.reconcile_at(true, true, Some(300), None, now, parked);
            sup.reconcile_at(false, true, Some(300), None, now, parked);
            assert_eq!(health.read().unwrap().state, Disabled);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(300), None, now, parked);
            let last = Arc::clone(&sup.worker.as_ref().unwrap().signals);
            drop(sup);
            assert!(last.cancelled());
            assert_eq!(health.read().unwrap().state, Disabled);
        }

        #[test]
        fn manual_controls_only_affect_the_current_session() {
            let mut sup = supervisor();
            let health = Arc::clone(sup.state.health_lock());
            let now = Instant::now();
            sup.reconcile_at(true, false, None, Some(Start), now, parked);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            assert_eq!(health.read().unwrap().state, Disabled);
            assert!(sup.worker.is_none());

            sup.reconcile_at(true, false, Some(100), Some(Start), now, parked);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            assert_eq!(health.read().unwrap().launch_count, 1);
            sup.reconcile_at(true, false, Some(100), Some(Restart), now, parked);
            assert_eq!(health.read().unwrap().launch_count, 2);
            sup.reconcile_at(true, false, Some(200), None, now, parked);
            assert!(sup.worker.is_none());

            sup.reconcile_at(true, true, Some(200), Some(Stop), now, parked);
            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert_eq!(health.read().unwrap().state, Stopped);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(300), None, now, parked);
            assert_eq!(health.read().unwrap().launch_count, 3);
            sup.reconcile_at(true, false, Some(300), Some(Disable), now, parked);
            assert!(sup.worker.is_none());
            assert_eq!(health.read().unwrap().state, Disabled);
        }

        #[test]
        fn quit_suppresses_respawn_until_manual_start_or_new_session() {
            let mut sup = supervisor();
            let health = Arc::clone(sup.state.health_lock());
            let now = Instant::now();
            for command in [None, Some(Start)] {
                sup.reconcile_at(true, true, Some(100), command, now, |_, _| {
                    Worker::spawn(|_| Ok(())).map(Some)
                });
                wait_for_exit(&sup);
                sup.reconcile_at(true, true, Some(100), None, now, parked);
                sup.reconcile_at(true, true, Some(100), None, now, parked);
                assert!(sup.worker.is_none());
                assert_eq!(health.read().unwrap().state, WaitingForSteamVr);
            }
            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert_eq!(health.read().unwrap().launch_count, 3);
        }

        #[test]
        fn stalled_poll_cannot_spawn_a_second_session_or_dispatch_after_stop() {
            let mut sup = supervisor();
            let (release, blocked) = mpsc::channel();
            let now = Instant::now();
            sup.reconcile_at(true, true, Some(1), None, now, |_, health| {
                health.write().unwrap().state = BindingsProviderState::Running;
                Worker::spawn(move |signals| {
                    blocked.recv().unwrap();
                    assert!(signals.cancelled());
                    Ok(())
                })
                .map(Some)
            });
            let signals = Arc::clone(&sup.worker.as_ref().unwrap().signals);
            signals.heartbeat();
            let timeout = Instant::now() + POLL_TIMEOUT;
            sup.reconcile_at(true, true, Some(1), None, timeout, parked);
            assert!(signals.cancelled());
            assert!(matches!(
                sup.state.health().state,
                Failed {
                    retry: RetryState::Blocked,
                    ..
                }
            ));
            sup.reconcile_at(true, true, Some(1), Some(Restart), timeout, parked);
            sup.reconcile_at(true, true, Some(2), None, timeout, parked);
            assert_eq!(sup.state.health().launch_count, 1);
            release.send(()).unwrap();
            wait_for_exit(&sup);
            sup.reconcile_at(true, true, Some(2), None, timeout, parked);
            assert_eq!(sup.state.health().state, BindingsProviderState::Running);
            assert_eq!(sup.state.health().launch_count, 2);
        }

        #[test]
        fn shutdown_finishes_while_initialization_is_still_blocked() {
            let mut sup = supervisor();
            let health = Arc::clone(sup.state.health_lock());
            let (release, blocked) = mpsc::channel();
            let (finished, shutdown) = mpsc::channel();
            sup.reconcile_at(true, true, Some(1), None, Instant::now(), |_, _| {
                Worker::spawn(move |_| {
                    let _ = blocked.recv();
                    Ok(())
                })
                .map(Some)
            });
            let signals = Arc::clone(&sup.worker.as_ref().unwrap().signals);
            let closer = thread::spawn(move || {
                drop(sup);
                let _ = finished.send(());
            });
            shutdown
                .recv_timeout(Duration::from_secs(2))
                .expect("shutdown blocked on FFI");
            assert!(signals.cancelled());
            assert!(matches!(
                health.read().unwrap().state,
                Failed {
                    retry: RetryState::Blocked,
                    ..
                }
            ));
            release.send(()).unwrap();
            closer.join().unwrap();
        }

        #[test]
        fn init_timeout_and_unwinding_worker_trip_the_breaker_until_new_steamvr() {
            let mut sup = supervisor();
            let mut now = Instant::now();
            sup.reconcile_at(true, true, Some(1), None, now, parked);
            now = Instant::now() + CONNECT_TIMEOUT;
            sup.reconcile_at(true, true, Some(1), None, now, parked);
            assert!(matches!(sup.state.health().state,
                Failed { retry: RetryState::Backoff, ref reason } if reason.contains("initialization")));
            for _ in 1..MAX_AUTO_RETRIES {
                now += FAILURE_BACKOFF;
                sup.reconcile_at(true, true, Some(1), None, now, |_, _| {
                    Worker::spawn(|_| panic!("input thread failed")).map(Some)
                });
                wait_for_exit(&sup);
                sup.reconcile_at(true, true, Some(1), None, now, parked);
            }
            assert!(matches!(sup.state.health().state,
                Failed { retry: RetryState::Paused, ref reason } if reason.contains("panicked")));
            sup.reconcile_at(true, true, Some(1), None, now + FAILURE_BACKOFF, parked);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(2), None, now + FAILURE_BACKOFF, parked);
            assert_eq!(sup.state.health().state, BindingsProviderState::Running);
        }

        #[test]
        fn healthy_session_restores_retry_budget() {
            let mut sup = supervisor();
            let now = Instant::now();
            sup.reconcile_at(true, true, Some(100), None, now, |_, _| {
                Err(std::io::Error::other("cannot start"))
            });
            let retry = now + FAILURE_BACKOFF;
            sup.reconcile_at(true, true, Some(100), None, retry, parked);
            sup.reconcile_at(true, true, Some(100), None, retry, parked);
            assert_eq!(sup.consecutive_failures, 1);
            sup.reconcile_at(
                true,
                true,
                Some(100),
                None,
                retry + HEALTHY_RUN_THRESHOLD,
                parked,
            );
            assert_eq!(sup.consecutive_failures, 0);
        }

        #[test]
        fn failed_initialization_backs_off_and_caps_retries_until_restart() {
            let mut sup = supervisor();
            let health = Arc::clone(sup.state.health_lock());
            let mut now = Instant::now();
            for attempt in 1..=MAX_AUTO_RETRIES {
                sup.reconcile_at(true, true, Some(100), None, now, |_, _| {
                    Worker::spawn(|_| Err("OpenVR unavailable".into())).map(Some)
                });
                wait_for_exit(&sup);
                sup.reconcile_at(true, true, Some(100), None, now, parked);
                assert_eq!(
                    health.read().unwrap().state,
                    Failed {
                        reason: "OpenVR unavailable".into(),
                        retry: if attempt == MAX_AUTO_RETRIES {
                            RetryState::Paused
                        } else {
                            RetryState::Backoff
                        },
                    }
                );
                sup.reconcile_at(
                    true,
                    true,
                    Some(100),
                    None,
                    now + Duration::from_secs(1),
                    parked,
                );
                assert_eq!(health.read().unwrap().launch_count, u64::from(attempt));
                now += FAILURE_BACKOFF;
            }
            sup.reconcile_at(true, true, Some(100), None, now, parked);
            assert!(sup.worker.is_none());
            assert!(
                sup.logs
                    .snapshot()
                    .iter()
                    .any(|entry| entry.source.as_ref() == LOG_SOURCE
                        && entry.level == LogLevel::Error
                        && entry.message.as_ref() == "OpenVR unavailable")
            );
            sup.reconcile_at(true, true, Some(100), Some(Restart), now, parked);
            assert!(sup.worker.is_some());
        }
    }
}

#[cfg(test)]
mod state_handle_tests {
    use super::*;
    use dangofbt_domain::Revision;
    use dangofbt_state::PersistentSnapshot;

    #[test]
    fn state_handle_tracks_autolaunch_override_and_command_expiry() {
        let logs = Arc::new(ServerLogBuffer::with_capacity(16));
        let control = Control::new(
            PersistentSnapshot::new(Revision(1)),
            Arc::clone(&logs),
            false,
            true,
            true,
            false,
        );
        let state = BindingsProviderStateHandle::new(true);
        assert!(state.auto_start());

        state.report_autolaunch(&logs, Some("OpenVR timed out"));
        assert_eq!(
            state.health().autolaunch_error.as_deref(),
            Some("OpenVR timed out")
        );
        assert!(
            logs.snapshot()
                .iter()
                .any(|entry| entry.source.as_ref() == "steamvr"
                    && entry.message.contains("OpenVR timed out"))
        );
        state.report_autolaunch(&logs, None);
        assert!(state.health().autolaunch_error.is_none());

        state.set_auto_start(true, &control);
        assert!(!state.take_clear_override());
        state.set_auto_start(false, &control);
        assert!(!state.auto_start());
        assert_eq!(
            state.take_clear_override(),
            cfg!(any(target_os = "linux", windows))
        );

        state.set_auto_start(true, &control);
        let _ = state.take_clear_override();
        state.control(BindingsProviderCommand::Disable, &control);
        assert!(!state.auto_start());
        let popped = state.take_pending_command().map(|pending| pending.command);
        assert_eq!(
            popped,
            cfg!(any(target_os = "linux", windows)).then_some(BindingsProviderCommand::Disable)
        );

        let (tx, _rx) = mpsc::sync_channel(1);
        *state.pending_command_lock().lock().unwrap() = Some(PendingBindingsCommand {
            command: BindingsProviderCommand::Restart,
            reply: Some((Instant::now(), tx)),
        });
        assert!(state.take_pending_command().is_none());
    }
}
