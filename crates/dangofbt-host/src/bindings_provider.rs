//! SteamVR input runs on its own thread, separate from the tracker driver's handshake.

#[cfg(any(target_os = "linux", windows))]
pub(crate) use desktop::BindingsProviderSupervisor;
#[cfg(all(test, any(target_os = "linux", windows)))]
pub(crate) use desktop::dispatch_action;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingsProviderState {
    Disabled,
    Stopped,
    WaitingForSteamVr,
    Running,
    Failed { reason: String, retry: RetryState },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryState {
    Backoff,
    Paused,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingsProviderCommand {
    Start,
    Stop,
    Restart,
    Disable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingsProviderHealth {
    pub state: BindingsProviderState,
    pub launch_count: u64,
    pub autolaunch_error: Option<String>,
}

impl Default for BindingsProviderHealth {
    fn default() -> Self {
        Self {
            state: BindingsProviderState::Disabled,
            launch_count: 0,
            autolaunch_error: None,
        }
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
    use dangofbt_state::MountingMethod;
    use openvr_actions::StepOutcome;

    use super::{
        BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState, RetryState,
    };
    use crate::EngineHandle;
    use crate::server_logs::{LogLevel, ServerLogBuffer};

    const LOG_SOURCE: &str = "bindings_provider";
    const FAILURE_BACKOFF: Duration = Duration::from_secs(5);
    const MAX_AUTO_RETRIES: u32 = 3;
    const HEALTHY_RUN_THRESHOLD: Duration = Duration::from_secs(10);
    // Initialization can spend 30 s waiting for a wireless headset, then retry the manifest.
    const CONNECT_TIMEOUT: Duration = Duration::from_secs(40);
    const POLL_TIMEOUT: Duration = Duration::from_secs(5);
    const STOP_GRACE: Duration = Duration::from_millis(250);

    pub(crate) fn dispatch_action(
        engine: &EngineHandle,
        action: BindingAction,
    ) -> Result<(), String> {
        let command = match action {
            BindingAction::YawReset => Command::Reset(ResetKind::Yaw),
            BindingAction::FullReset => Command::Reset(ResetKind::Full),
            BindingAction::MountingCalibration => {
                let method = engine.persistent_snapshot().settings().mounting_method();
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
                Command::SetPauseTracking(!engine.overview_snapshot().tracking_paused)
            }
        };
        let ticket = engine
            .submit_command(command)
            .map_err(|err| err.to_string())?;
        ticket
            .wait_timeout(Duration::from_millis(500))
            .map_err(|err| format!("No command acknowledgment: {err}"))?
            .map(|_| ())
            .map_err(|err| err.to_string())
    }

    fn run(
        engine: impl Fn() -> Option<EngineHandle>,
        health: &RwLock<BindingsProviderHealth>,
        signals: &WorkerSignals,
        #[cfg(windows)] startup: crate::steamvr_status::OpenVrStartup,
    ) -> Result<(), String> {
        // A blocked foreign call must not retain the runtime or any of its locks.
        let Some(resources) = engine().map(|e| e.config_dir().join("bindings-provider")) else {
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
        if let Some(engine) = engine() {
            engine.push_log(LogLevel::Info, LOG_SOURCE, "SteamVR input connected");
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
                    && let Some(engine) = engine()
                    && let Err(err) = dispatch_action(&engine, action)
                {
                    engine.push_log(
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

    pub(crate) struct BindingsProviderSupervisor {
        worker: Option<Worker>,
        health: Arc<RwLock<BindingsProviderHealth>>,
        logs: Arc<ServerLogBuffer>,
        vrserver_pid: Option<u32>,
        manual_override: Option<bool>,
        quit: bool,
        consecutive_failures: u32,
        retry_after: Option<Instant>,
        running_since: Option<Instant>,
    }

    impl BindingsProviderSupervisor {
        pub(crate) fn new(
            health: Arc<RwLock<BindingsProviderHealth>>,
            logs: Arc<ServerLogBuffer>,
        ) -> Self {
            Self {
                worker: None,
                health,
                logs,
                vrserver_pid: None,
                manual_override: None,
                quit: false,
                consecutive_failures: 0,
                retry_after: None,
                running_since: None,
            }
        }

        pub(crate) fn clear_manual_override(&mut self) {
            self.manual_override = None;
            self.quit = false;
            self.consecutive_failures = 0;
            self.retry_after = None;
        }

        pub(crate) fn reconcile(
            &mut self,
            engine: &EngineHandle,
            driver_enabled: bool,
            vrserver_pid: Option<u32>,
            command: Option<BindingsProviderCommand>,
        ) {
            self.reconcile_at(
                driver_enabled,
                engine.bindings_provider_auto_start(),
                vrserver_pid,
                command,
                Instant::now(),
                |_pid, health| {
                    #[cfg(windows)]
                    let Some(startup) = crate::steamvr_status::try_openvr_start(_pid)? else {
                        return Ok(None);
                    };
                    let engine = engine.weak_handle();
                    Worker::spawn(move |signals| {
                        run(
                            engine,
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
            match start(pid, Arc::clone(&self.health)) {
                Ok(None) => {}
                Ok(Some(worker)) => {
                    self.worker = Some(worker);
                    if let Ok(mut health) = self.health.write() {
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
            if let Ok(mut health) = self.health.write() {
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
                Arc::default(),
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
                sup.health.read().unwrap().state,
                Failed {
                    retry: RetryState::Paused,
                    ..
                }
            ));
            assert_eq!(sup.health.read().unwrap().launch_count, 0);
            assert!(sup.logs.snapshot().iter().any(|entry| {
                entry.level == LogLevel::Error
                    && entry.message.contains("controller shortcuts")
                    && entry
                        .message
                        .contains(&format!("PID {}", std::process::id()))
                    && entry.message.contains("vrserver PID 100")
            }));

            sup.reconcile_at(true, true, Some(100), Some(Start), now, parked);
            assert_eq!(sup.health.read().unwrap().launch_count, 1);
            sup.reconcile_at(true, true, Some(100), Some(Restart), now, denied);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert_eq!(sup.health.read().unwrap().launch_count, 2);
            assert_eq!(
                sup.health.read().unwrap().state,
                BindingsProviderState::Running
            );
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
            assert_eq!(sup.health.read().unwrap().state, WaitingForSteamVr);
            assert_eq!(sup.health.read().unwrap().launch_count, 0);
            assert_eq!(sup.consecutive_failures, 0);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            sup.reconcile_at(true, false, Some(100), None, now, parked);
            assert_eq!(sup.health.read().unwrap().launch_count, 1);
            assert_eq!(
                sup.health.read().unwrap().state,
                BindingsProviderState::Running
            );
        }

        #[test]
        fn worker_follows_steamvr_session_and_driver_enablement() {
            let mut sup = supervisor();
            let health = Arc::clone(&sup.health);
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
            let health = Arc::clone(&sup.health);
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
            let health = Arc::clone(&sup.health);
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
                sup.health.read().unwrap().state,
                Failed {
                    retry: RetryState::Blocked,
                    ..
                }
            ));
            sup.reconcile_at(true, true, Some(1), Some(Restart), timeout, parked);
            sup.reconcile_at(true, true, Some(2), None, timeout, parked);
            assert_eq!(sup.health.read().unwrap().launch_count, 1);
            release.send(()).unwrap();
            wait_for_exit(&sup);
            sup.reconcile_at(true, true, Some(2), None, timeout, parked);
            assert_eq!(
                sup.health.read().unwrap().state,
                BindingsProviderState::Running
            );
            assert_eq!(sup.health.read().unwrap().launch_count, 2);
        }

        #[test]
        fn shutdown_finishes_while_initialization_is_still_blocked() {
            let mut sup = supervisor();
            let health = Arc::clone(&sup.health);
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
            assert!(matches!(sup.health.read().unwrap().state,
                Failed { retry: RetryState::Backoff, ref reason } if reason.contains("initialization")));
            for _ in 1..MAX_AUTO_RETRIES {
                now += FAILURE_BACKOFF;
                sup.reconcile_at(true, true, Some(1), None, now, |_, _| {
                    Worker::spawn(|_| panic!("input thread failed")).map(Some)
                });
                wait_for_exit(&sup);
                sup.reconcile_at(true, true, Some(1), None, now, parked);
            }
            assert!(matches!(sup.health.read().unwrap().state,
                Failed { retry: RetryState::Paused, ref reason } if reason.contains("panicked")));
            sup.reconcile_at(true, true, Some(1), None, now + FAILURE_BACKOFF, parked);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(2), None, now + FAILURE_BACKOFF, parked);
            assert_eq!(
                sup.health.read().unwrap().state,
                BindingsProviderState::Running
            );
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
            let health = Arc::clone(&sup.health);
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
