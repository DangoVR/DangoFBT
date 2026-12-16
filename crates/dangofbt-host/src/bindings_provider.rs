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
    Failed { reason: String },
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
    pub last_error: Option<String>,
}

impl Default for BindingsProviderHealth {
    fn default() -> Self {
        Self {
            state: BindingsProviderState::Disabled,
            launch_count: 0,
            last_error: None,
        }
    }
}

#[cfg(any(target_os = "linux", windows))]
mod desktop {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, RwLock};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use dangofbt_bindings_provider::{
        BindingAction, POLL_INTERVAL, StepOutcome, materialize_resources, openvr::DynamicOpenVr,
        poll_actions,
    };
    use dangofbt_domain::{Bone, Command, ResetKind};
    use dangofbt_state::MountingMethod;

    use super::{BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState};
    use crate::EngineHandle;
    use crate::server_logs::{LogLevel, ServerLogBuffer};

    const LOG_SOURCE: &str = "bindings_provider";
    const FAILURE_BACKOFF: Duration = Duration::from_secs(5);
    const MAX_AUTO_RETRIES: u32 = 3;
    const HEALTHY_RUN_THRESHOLD: Duration = Duration::from_secs(10);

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
        engine: &EngineHandle,
        health: &RwLock<BindingsProviderHealth>,
        stop: &AtomicBool,
    ) -> Result<(), String> {
        let manifest = materialize_resources(&engine.config_dir().join("bindings-provider"))
            .map_err(|err| format!("Failed to write SteamVR bindings: {err}"))?;
        let mut backend = DynamicOpenVr::connect(None, &manifest, stop)?;
        if stop.load(Ordering::Acquire) {
            return Ok(());
        }
        if let Ok(mut guard) = health.write() {
            guard.state = BindingsProviderState::Running;
            guard.last_error = None;
        }
        engine.push_log(LogLevel::Info, LOG_SOURCE, "SteamVR input connected");
        while !stop.load(Ordering::Acquire) {
            let outcome = poll_actions(&mut backend, |action| {
                if !stop.load(Ordering::Acquire)
                    && let Err(err) = dispatch_action(engine, action)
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
            thread::park_timeout(POLL_INTERVAL);
        }
        Ok(())
    }

    struct Worker {
        stop: Arc<AtomicBool>,
        handle: JoinHandle<Result<(), String>>,
    }

    impl Worker {
        fn spawn(
            run: impl FnOnce(&AtomicBool) -> Result<(), String> + Send + 'static,
        ) -> std::io::Result<Self> {
            let stop = Arc::new(AtomicBool::new(false));
            let signal = Arc::clone(&stop);
            let handle = thread::Builder::new()
                .name("dangofbt-bindings".into())
                .spawn(move || run(&signal))?;
            Ok(Self { stop, handle })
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
                |health| {
                    let engine = engine.clone();
                    Worker::spawn(move |stop| run(&engine, &health, stop))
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
            spawn: impl FnOnce(Arc<RwLock<BindingsProviderHealth>>) -> std::io::Result<Worker>,
        ) {
            use BindingsProviderState as State;

            if vrserver_pid != self.vrserver_pid {
                self.stop_worker();
                self.vrserver_pid = vrserver_pid;
                self.clear_manual_override();
                if vrserver_pid.is_some()
                    && let Ok(mut health) = self.health.write()
                {
                    health.last_error = None;
                }
            }
            if !enabled || command == Some(BindingsProviderCommand::Disable) {
                self.stop_worker();
                self.clear_manual_override();
                self.set_state(State::Disabled);
                return;
            }
            let idle = if auto_start {
                State::WaitingForSteamVr
            } else {
                State::Disabled
            };
            if vrserver_pid.is_none() {
                self.set_state(idle);
                return;
            }

            self.reap(now);
            match command {
                Some(BindingsProviderCommand::Start | BindingsProviderCommand::Restart) => {
                    if command == Some(BindingsProviderCommand::Restart) {
                        self.stop_worker();
                    }
                    self.clear_manual_override();
                    self.manual_override = Some(true);
                }
                Some(BindingsProviderCommand::Stop) => self.manual_override = Some(false),
                _ => {}
            }
            if self.quit || !self.manual_override.unwrap_or(auto_start) {
                self.stop_worker();
                self.set_state(if self.manual_override == Some(false) {
                    State::Stopped
                } else {
                    idle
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
            match spawn(Arc::clone(&self.health)) {
                Ok(worker) => {
                    self.worker = Some(worker);
                    if let Ok(mut health) = self.health.write() {
                        health.launch_count = health.launch_count.saturating_add(1);
                    }
                    self.logs.info(LOG_SOURCE, "Started SteamVR input worker");
                }
                Err(err) => {
                    self.failed(now, format!("Failed to start SteamVR input worker: {err}"))
                }
            }
        }

        fn reap(&mut self, now: Instant) {
            let Some(worker) = &self.worker else { return };
            if !worker.handle.is_finished() {
                if self.consecutive_failures > 0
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
            let worker = self.worker.take().expect("finished worker");
            self.running_since = None;
            match worker.handle.join() {
                Ok(Ok(())) => {
                    self.logs
                        .info(LOG_SOURCE, "SteamVR requested input shutdown");
                    self.quit = true;
                    self.manual_override = None;
                }
                Ok(Err(reason)) => self.failed(now, reason),
                Err(_) => self.failed(now, "SteamVR input worker panicked".into()),
            }
        }

        fn failed(&mut self, now: Instant, reason: String) {
            self.consecutive_failures += 1;
            self.retry_after = Some(now + FAILURE_BACKOFF);
            self.logs.error(LOG_SOURCE, reason.as_str());
            self.set_state(BindingsProviderState::Failed { reason });
        }

        fn set_state(&self, state: BindingsProviderState) {
            if let Ok(mut health) = self.health.write() {
                if let BindingsProviderState::Failed { reason } = &state {
                    health.last_error = Some(reason.clone());
                }
                health.state = state;
            }
        }

        fn stop_worker(&mut self) {
            self.running_since = None;
            if let Some(worker) = self.worker.take() {
                worker.stop.store(true, Ordering::Release);
                worker.handle.thread().unpark();
                if worker.handle.join().is_err() {
                    self.logs.error(LOG_SOURCE, "SteamVR input worker panicked");
                }
                self.logs.info(LOG_SOURCE, "Stopped SteamVR input worker");
            }
        }
    }

    impl Drop for BindingsProviderSupervisor {
        fn drop(&mut self) {
            self.stop_worker();
            self.set_state(BindingsProviderState::Disabled);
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

        fn parked(health: Arc<RwLock<BindingsProviderHealth>>) -> std::io::Result<Worker> {
            health.write().unwrap().state = BindingsProviderState::Running;
            Worker::spawn(|stop| {
                while !stop.load(Ordering::Acquire) {
                    thread::park();
                }
                Ok(())
            })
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
        fn worker_follows_steamvr_session_and_driver_enablement() {
            let mut sup = supervisor();
            let health = Arc::clone(&sup.health);
            let now = Instant::now();
            sup.reconcile_at(true, true, None, None, now, parked);
            assert_eq!(health.read().unwrap().state, WaitingForSteamVr);
            assert!(sup.worker.is_none());

            sup.reconcile_at(true, true, Some(100), None, now, parked);
            let first = Arc::clone(&sup.worker.as_ref().unwrap().stop);
            sup.reconcile_at(true, true, Some(100), None, now, parked);
            assert_eq!(health.read().unwrap().launch_count, 1);
            assert!(!first.load(Ordering::Acquire));
            assert_eq!(health.read().unwrap().state, BindingsProviderState::Running);

            sup.reconcile_at(true, true, Some(200), None, now, parked);
            assert!(first.load(Ordering::Acquire));
            assert_eq!(health.read().unwrap().launch_count, 2);
            sup.reconcile_at(true, true, None, None, now, parked);
            assert!(sup.worker.is_none());
            assert_eq!(health.read().unwrap().state, WaitingForSteamVr);

            sup.reconcile_at(true, true, Some(300), None, now, parked);
            sup.reconcile_at(false, true, Some(300), None, now, parked);
            assert_eq!(health.read().unwrap().state, Disabled);
            assert!(sup.worker.is_none());
            sup.reconcile_at(true, true, Some(300), None, now, parked);
            let last = Arc::clone(&sup.worker.as_ref().unwrap().stop);
            drop(sup);
            assert!(last.load(Ordering::Acquire));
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
                sup.reconcile_at(true, true, Some(100), command, now, |_| {
                    Worker::spawn(|_| Ok(()))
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
        fn healthy_session_restores_retry_budget() {
            let mut sup = supervisor();
            let now = Instant::now();
            sup.reconcile_at(true, true, Some(100), None, now, |_| {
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
                sup.reconcile_at(true, true, Some(100), None, now, |_| {
                    Worker::spawn(|_| Err("OpenVR unavailable".into()))
                });
                wait_for_exit(&sup);
                sup.reconcile_at(true, true, Some(100), None, now, parked);
                assert!(matches!(health.read().unwrap().state, Failed { .. }));
                assert_eq!(
                    health.read().unwrap().last_error.as_deref(),
                    Some("OpenVR unavailable")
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
