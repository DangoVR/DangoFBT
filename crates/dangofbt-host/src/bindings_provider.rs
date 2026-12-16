//! Lifecycle supervision for the standalone `dangofbt-bindings-provider` companion process.
//!
//! Launches at most one packaged child when desktop IPC and SteamVR integration are enabled
//! and `vrserver` is running, passes `RunningServer::ipc_path()`, stops and reaps the child
//! on SteamVR quit, shutdown, or feature disable, and keeps companion health separate from
//! `driverBindings`.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::server_logs::{LogLevel, ServerLogBuffer};

const LOG_SOURCE: &str = "bindings_provider";
const FAILURE_BACKOFF: Duration = Duration::from_secs(5);
const MAX_AUTO_RETRIES: u32 = 3;
const HEALTHY_RUN_THRESHOLD: Duration = Duration::from_secs(10);
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Executable basename of the standalone bindings provider binary.
#[cfg(windows)]
pub const BINDINGS_PROVIDER_BIN_NAME: &str = "dangofbt-bindings-provider.exe";
/// Executable basename of the standalone bindings provider binary.
#[cfg(not(windows))]
pub const BINDINGS_PROVIDER_BIN_NAME: &str = "dangofbt-bindings-provider";

/// Current lifecycle state of the bindings provider companion process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingsProviderState {
    Disabled,
    Stopped,
    WaitingForSteamVr,
    BinaryMissing,
    Running { pid: u32 },
    Failed { reason: String },
}

/// Manual lifecycle control command for the bindings provider supervisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingsProviderCommand {
    Start,
    Stop,
    Restart,
    Disable,
}

/// Diagnostic health snapshot for the bindings provider, kept separate from `driverBindings`.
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

/// Discovers the packaged `dangofbt-bindings-provider` executable from
/// `DANGOFBT_BINDINGS_PROVIDER_BIN` / `SLIMEVR_BINDINGS_PROVIDER_BIN`
/// or alongside the current executable.
#[must_use]
pub fn discover_bindings_provider_binary() -> Option<PathBuf> {
    if let Some(override_path) = std::env::var_os("DANGOFBT_BINDINGS_PROVIDER_BIN")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_BINDINGS_PROVIDER_BIN").filter(|v| !v.is_empty()))
    {
        let path = PathBuf::from(override_path);
        if path.is_file() {
            return Some(path);
        }
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let sibling = exe.parent()?.join(BINDINGS_PROVIDER_BIN_NAME);
    sibling.is_file().then_some(sibling)
}

/// Supervises a single `dangofbt-bindings-provider` child process.
#[derive(Debug)]
pub struct BindingsProviderSupervisor {
    binary_path: Option<PathBuf>,
    ipc_path: Option<PathBuf>,
    resources_dir: PathBuf,
    child: Option<Child>,
    child_vrserver_pid: Option<u32>,
    child_started_at: Option<Instant>,
    health: Arc<RwLock<BindingsProviderHealth>>,
    logs: Option<Arc<ServerLogBuffer>>,
    missing_logged: bool,
    active_vrserver_pid: Option<u32>,
    manual_override: Option<bool>,
    pending_manual_start: bool,
    quit_for_pid: Option<u32>,
    consecutive_failures: u32,
    retry_after: Option<Instant>,
}

impl BindingsProviderSupervisor {
    /// Creates a new supervisor sharing `health` with the host runtime.
    #[must_use]
    pub fn new(
        binary_path: Option<PathBuf>,
        ipc_path: Option<PathBuf>,
        resources_dir: PathBuf,
        health: Arc<RwLock<BindingsProviderHealth>>,
    ) -> Self {
        Self::with_logs(binary_path, ipc_path, resources_dir, health, None)
    }

    /// Creates a new supervisor that also streams companion stdout/stderr and lifecycle events
    /// into `logs` under source `"bindings_provider"`.
    #[must_use]
    pub fn with_logs(
        binary_path: Option<PathBuf>,
        ipc_path: Option<PathBuf>,
        resources_dir: PathBuf,
        health: Arc<RwLock<BindingsProviderHealth>>,
        logs: Option<Arc<ServerLogBuffer>>,
    ) -> Self {
        Self {
            binary_path,
            ipc_path,
            resources_dir,
            child: None,
            child_vrserver_pid: None,
            child_started_at: None,
            health,
            logs,
            missing_logged: false,
            active_vrserver_pid: None,
            manual_override: None,
            pending_manual_start: false,
            quit_for_pid: None,
            consecutive_failures: 0,
            retry_after: None,
        }
    }

    /// Applies an explicit user lifecycle command to the supervisor.
    pub fn apply_command(&mut self, cmd: BindingsProviderCommand) {
        match cmd {
            BindingsProviderCommand::Start => {
                self.quit_for_pid = None;
                self.consecutive_failures = 0;
                self.retry_after = None;
                self.manual_override = None;
                self.clear_last_error();
                self.pending_manual_start = true;
            }
            BindingsProviderCommand::Stop => {
                self.pending_manual_start = false;
                self.stop_child();
                if self.active_vrserver_pid.is_some() {
                    self.manual_override = Some(false);
                    self.update_state(BindingsProviderState::Stopped, None);
                } else {
                    self.manual_override = None;
                }
            }
            BindingsProviderCommand::Restart => {
                self.stop_child();
                self.quit_for_pid = None;
                self.consecutive_failures = 0;
                self.retry_after = None;
                self.manual_override = None;
                self.clear_last_error();
                self.pending_manual_start = true;
            }
            BindingsProviderCommand::Disable => {
                self.stop_child();
                self.pending_manual_start = false;
                self.manual_override = None;
                self.quit_for_pid = None;
                self.consecutive_failures = 0;
                self.retry_after = None;
                self.update_state(BindingsProviderState::Disabled, None);
            }
        }
    }

    /// Clears any manual start/stop override so the supervisor follows `auto_start`.
    pub fn clear_manual_override(&mut self) {
        self.manual_override = None;
        self.pending_manual_start = false;
        self.quit_for_pid = None;
        self.consecutive_failures = 0;
        self.retry_after = None;
    }

    /// Reconciles the child process with the current enablement and `vrserver` state.
    pub fn reconcile(&mut self, enabled: bool, vrserver_running: bool) {
        self.reconcile_with_policy(enabled, true, vrserver_running);
    }

    /// Reconciles the child process with driver enablement, auto-start policy, manual overrides,
    /// and `vrserver` state.
    pub fn reconcile_with_policy(
        &mut self,
        ipc_driver_enabled: bool,
        auto_start: bool,
        vrserver_running: bool,
    ) {
        self.reconcile_with_session(
            ipc_driver_enabled,
            auto_start,
            vrserver_running.then_some(1),
        );
    }

    /// Reconciles the child process with driver enablement, auto-start policy, and the current
    /// `vrserver` process PID.
    pub fn reconcile_with_session(
        &mut self,
        ipc_driver_enabled: bool,
        auto_start: bool,
        vrserver_pid: Option<u32>,
    ) {
        self.reconcile_with_session_at(
            ipc_driver_enabled,
            auto_start,
            vrserver_pid,
            Instant::now(),
        );
    }

    fn reconcile_with_session_at(
        &mut self,
        ipc_driver_enabled: bool,
        auto_start: bool,
        vrserver_pid: Option<u32>,
        now: Instant,
    ) {
        if vrserver_pid != self.active_vrserver_pid {
            if self.child_vrserver_pid.is_some() && self.child_vrserver_pid != vrserver_pid {
                self.stop_child();
            }
            self.active_vrserver_pid = vrserver_pid;
            self.manual_override = None;
            self.quit_for_pid = None;
            self.consecutive_failures = 0;
            self.retry_after = None;
            if vrserver_pid.is_some() {
                self.clear_last_error();
            }
        }

        self.reap_if_exited(auto_start, now);

        let Some(ipc_path) = self.ipc_path.as_deref() else {
            self.stop_child();
            self.pending_manual_start = false;
            self.update_state(BindingsProviderState::Disabled, None);
            return;
        };

        if !ipc_driver_enabled {
            self.stop_child();
            self.pending_manual_start = false;
            self.update_state(BindingsProviderState::Disabled, None);
            return;
        }

        let manual_start = std::mem::take(&mut self.pending_manual_start);

        let Some(vr_pid) = vrserver_pid else {
            self.stop_child();
            self.manual_override = None;
            self.update_state(
                if auto_start {
                    BindingsProviderState::WaitingForSteamVr
                } else {
                    BindingsProviderState::Disabled
                },
                None,
            );
            return;
        };

        if manual_start {
            self.manual_override = Some(true);
        }

        if self.manual_override == Some(false) {
            self.stop_child();
            self.update_state(BindingsProviderState::Stopped, None);
            return;
        }

        if !auto_start && self.manual_override != Some(true) {
            self.stop_child();
            self.update_state(BindingsProviderState::Disabled, None);
            return;
        }

        if self.quit_for_pid == Some(vr_pid) {
            self.update_state(
                if auto_start {
                    BindingsProviderState::WaitingForSteamVr
                } else {
                    BindingsProviderState::Disabled
                },
                None,
            );
            return;
        }

        if self.child.is_some() {
            return;
        }

        if self.consecutive_failures >= MAX_AUTO_RETRIES
            || self.retry_after.is_some_and(|t| now < t)
        {
            return;
        }

        let Some(bin) = self.binary_path.as_deref().filter(|p| p.is_file()) else {
            if !self.missing_logged {
                self.missing_logged = true;
                self.log(
                    LogLevel::Warn,
                    format!("Bindings provider binary not found ({BINDINGS_PROVIDER_BIN_NAME})"),
                );
            }
            self.update_state(BindingsProviderState::BinaryMissing, None);
            return;
        };
        self.missing_logged = false;

        match spawn_companion(bin, ipc_path, &self.resources_dir) {
            Ok(mut child) => {
                let pid = child.id();
                if let Some(logs) = &self.logs {
                    if let Some(stdout) = child.stdout.take() {
                        spawn_log_reader(
                            "dangofbt-bp-stdout",
                            stdout,
                            LogLevel::Info,
                            Arc::clone(logs),
                        );
                    }
                    if let Some(stderr) = child.stderr.take() {
                        spawn_log_reader(
                            "dangofbt-bp-stderr",
                            stderr,
                            LogLevel::Error,
                            Arc::clone(logs),
                        );
                    }
                }
                self.child = Some(child);
                self.child_vrserver_pid = Some(vr_pid);
                self.child_started_at = Some(now);
                if let Ok(mut guard) = self.health.write() {
                    guard.state = BindingsProviderState::Running { pid };
                    guard.launch_count = guard.launch_count.saturating_add(1);
                    guard.last_error = None;
                }
                self.log(
                    LogLevel::Info,
                    format!("Bindings provider started (pid={pid})"),
                );
            }
            Err(err) => {
                self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                self.retry_after = Some(now + FAILURE_BACKOFF);
                let reason = format!("failed to launch bindings provider: {err}");
                self.log(LogLevel::Error, reason.clone());
                self.update_state(
                    BindingsProviderState::Failed {
                        reason: reason.clone(),
                    },
                    Some(reason),
                );
            }
        }
    }

    /// Stops and reaps the child process if running.
    pub fn stop(&mut self) {
        self.stop_child();
        self.update_state(BindingsProviderState::Disabled, None);
    }

    /// Returns a snapshot of the current health.
    #[must_use]
    pub fn health(&self) -> BindingsProviderHealth {
        self.health.read().map(|g| g.clone()).unwrap_or_default()
    }

    fn reap_if_exited(&mut self, auto_start: bool, now: Instant) {
        let Some(child) = self.child.as_mut() else {
            return;
        };
        match child.try_wait() {
            Ok(Some(status)) => {
                self.child = None;
                let exited_vr_pid = self.child_vrserver_pid.take().or(self.active_vrserver_pid);
                self.child_started_at = None;
                if status.success() {
                    self.log(LogLevel::Info, "Bindings provider exited normally");
                    self.quit_for_pid = exited_vr_pid;
                    self.manual_override = None;
                    self.update_state(
                        if auto_start {
                            BindingsProviderState::WaitingForSteamVr
                        } else {
                            BindingsProviderState::Disabled
                        },
                        None,
                    );
                } else {
                    self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                    self.retry_after = Some(now + FAILURE_BACKOFF);
                    let reason = format!("bindings provider exited with {status}");
                    self.log(LogLevel::Warn, reason.clone());
                    self.update_state(
                        BindingsProviderState::Failed {
                            reason: reason.clone(),
                        },
                        Some(reason),
                    );
                }
            }
            Ok(None) => {
                if self
                    .child_started_at
                    .is_some_and(|t| now.duration_since(t) >= HEALTHY_RUN_THRESHOLD)
                {
                    self.consecutive_failures = 0;
                }
            }
            Err(err) => {
                self.child = None;
                self.child_vrserver_pid = None;
                self.child_started_at = None;
                self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                self.retry_after = Some(now + FAILURE_BACKOFF);
                let reason = format!("failed to poll bindings provider: {err}");
                self.log(LogLevel::Warn, reason.clone());
                self.update_state(
                    BindingsProviderState::Failed {
                        reason: reason.clone(),
                    },
                    Some(reason),
                );
            }
        }
    }

    fn stop_child(&mut self) {
        self.child_vrserver_pid = None;
        self.child_started_at = None;
        if let Some(mut child) = self.child.take() {
            let pid = child.id();
            let _ = child.kill();
            let _ = child.wait();
            self.log(
                LogLevel::Info,
                format!("Stopped bindings provider (pid={pid})"),
            );
        }
    }

    fn clear_last_error(&self) {
        if let Ok(mut guard) = self.health.write() {
            guard.last_error = None;
        }
    }

    fn log(&self, level: LogLevel, message: impl Into<Box<str>>) {
        if let Some(logs) = &self.logs {
            logs.push(level, LOG_SOURCE, message);
        }
    }

    fn update_state(&self, state: BindingsProviderState, error: Option<String>) {
        if let Ok(mut guard) = self.health.write() {
            guard.state = state;
            if let Some(err) = error {
                guard.last_error = Some(err);
            }
        }
    }
}

impl Drop for BindingsProviderSupervisor {
    fn drop(&mut self) {
        self.stop_child();
    }
}

fn spawn_companion(bin: &Path, ipc_path: &Path, resources_dir: &Path) -> std::io::Result<Child> {
    let mut cmd = Command::new(bin);
    cmd.arg("--ipc-path")
        .arg(ipc_path)
        .arg("--resources-dir")
        .arg(resources_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
}

fn spawn_log_reader<R: Read + Send + 'static>(
    name: &'static str,
    reader: R,
    default_level: LogLevel,
    logs: Arc<ServerLogBuffer>,
) {
    let _ = thread::Builder::new()
        .name(name.into())
        .spawn(move || forward_log_stream(reader, default_level, &logs));
}

fn forward_log_stream<R: Read>(reader: R, default_level: LogLevel, logs: &ServerLogBuffer) {
    for line in BufReader::new(reader).lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (level, message) = parse_companion_log_line(trimmed, default_level);
        logs.push(level, LOG_SOURCE, message);
    }
}

fn parse_companion_log_line(line: &str, default_level: LogLevel) -> (LogLevel, &str) {
    for (prefix, level) in [
        ("[TRACE]", LogLevel::Trace),
        ("[DEBUG]", LogLevel::Debug),
        ("[INFO]", LogLevel::Info),
        ("[WARN]", LogLevel::Warn),
        ("[WARNING]", LogLevel::Warn),
        ("[ERROR]", LogLevel::Error),
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return (level, rest.trim());
        }
    }
    (default_level, line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supervisor_tracks_disabled_waiting_missing_and_no_duplicates() {
        let health = Arc::new(RwLock::new(BindingsProviderHealth::default()));
        let tmp = std::env::temp_dir().join(format!("dangofbt-bp-sup-test-{}", std::process::id()));
        let ipc = tmp.join("SlimeVRRpc");

        // Missing binary reports BinaryMissing without crashing or panicking.
        let mut sup = BindingsProviderSupervisor::new(
            Some(tmp.join("nonexistent-bin")),
            Some(ipc.clone()),
            tmp.join("res"),
            Arc::clone(&health),
        );
        sup.reconcile(false, false);
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);

        sup.reconcile(true, false);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);

        sup.reconcile(true, true);
        assert_eq!(sup.health().state, BindingsProviderState::BinaryMissing);
        assert_eq!(sup.health().launch_count, 0);

        // No IPC path keeps it Disabled even when SteamVR is running.
        let mut sup_no_ipc = BindingsProviderSupervisor::new(
            Some(tmp.join("nonexistent-bin")),
            None,
            tmp.join("res"),
            Arc::clone(&health),
        );
        sup_no_ipc.reconcile(true, true);
        assert_eq!(sup_no_ipc.health().state, BindingsProviderState::Disabled);
    }

    #[cfg(unix)]
    #[test]
    fn supervisor_launches_once_reaps_on_steamvr_quit_and_restarts_cleanly() {
        let health = Arc::new(RwLock::new(BindingsProviderHealth::default()));
        let tmp = std::env::temp_dir().join(format!("dangofbt-bp-sup-unix-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Create a tiny shell script acting as a long-lived companion process.
        let script = write_unix_script(&tmp, "fake-bindings-provider.sh", "#!/bin/sh\nsleep 30\n");

        let mut sup = BindingsProviderSupervisor::new(
            Some(script),
            Some(tmp.join("SlimeVRRpc")),
            tmp.join("res"),
            Arc::clone(&health),
        );

        // Launch when enabled + vrserver running.
        sup.reconcile(true, true);
        let first_pid = match sup.health().state {
            BindingsProviderState::Running { pid } => pid,
            other => panic!("expected Running, got {other:?}"),
        };
        assert_eq!(sup.health().launch_count, 1);

        // Second reconcile must NOT spawn a duplicate.
        sup.reconcile(true, true);
        assert_eq!(
            sup.health().state,
            BindingsProviderState::Running { pid: first_pid }
        );
        assert_eq!(sup.health().launch_count, 1);

        // SteamVR quits -> stop & reap.
        sup.reconcile(true, false);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);

        // SteamVR restarts -> launches a fresh single instance.
        sup.reconcile(true, true);
        assert!(matches!(
            sup.health().state,
            BindingsProviderState::Running { .. }
        ));
        assert_eq!(sup.health().launch_count, 2);

        // Disable -> stop & reap.
        sup.reconcile(false, true);
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    fn write_unix_script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        // Write via a child shell so no thread in this test process ever holds a write fd
        // across another test's fork(), preventing transient ETXTBSY failures.
        let status = Command::new("/bin/sh")
            .arg("-c")
            .arg("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"")
            .arg("sh")
            .arg(body)
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success(), "failed to write unix test script");
        path
    }

    #[cfg(unix)]
    fn wait_for_child_exit(sup: &mut BindingsProviderSupervisor) {
        for _ in 0..50 {
            if let Some(child) = sup.child.as_mut()
                && child.try_wait().unwrap().is_some()
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("fake child did not exit in time");
    }

    #[cfg(unix)]
    #[test]
    fn clean_exit_suppresses_respawn_until_new_steamvr_session_or_manual_start() {
        let health = Arc::new(RwLock::new(BindingsProviderHealth::default()));
        let tmp = std::env::temp_dir().join(format!("dangofbt-bp-quit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let script = write_unix_script(&tmp, "exit-zero.sh", "#!/bin/sh\nexit 0\n");

        let mut sup = BindingsProviderSupervisor::new(
            Some(script),
            Some(tmp.join("SlimeVRRpc")),
            tmp.join("res"),
            Arc::clone(&health),
        );

        // Session 100 launches once, then exits cleanly (simulating VREvent_Quit).
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().launch_count, 1);
        wait_for_child_exit(&mut sup);

        // Reconcile while vrserver PID 100 is still shutting down -> must NOT respawn.
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);
        assert_eq!(sup.health().launch_count, 1);

        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().launch_count, 1);

        // Explicit Start clears suppression even within the same SteamVR PID.
        sup.apply_command(BindingsProviderCommand::Start);
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().launch_count, 2);
        wait_for_child_exit(&mut sup);
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);

        // SteamVR restarts directly with a new PID (200) -> launches automatically.
        sup.reconcile_with_session(true, true, Some(200));
        assert_eq!(sup.health().launch_count, 3);
        wait_for_child_exit(&mut sup);

        // SteamVR exits (None) and starts again (300) -> launches automatically.
        sup.reconcile_with_session(true, true, Some(200));
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);
        sup.reconcile_with_session(true, true, None);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);
        sup.reconcile_with_session(true, true, Some(300));
        assert_eq!(sup.health().launch_count, 4);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn manual_overrides_are_session_scoped_and_never_trap_when_steamvr_closed() {
        let health = Arc::new(RwLock::new(BindingsProviderHealth::default()));
        let tmp = std::env::temp_dir().join(format!("dangofbt-bp-scope-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let script = write_unix_script(&tmp, "sleep.sh", "#!/bin/sh\nsleep 30\n");

        let mut sup = BindingsProviderSupervisor::new(
            Some(script),
            Some(tmp.join("SlimeVRRpc")),
            tmp.join("res"),
            Arc::clone(&health),
        );

        // Stop/Start/Restart while SteamVR is closed never spawns and never sticks in Stopped.
        sup.apply_command(BindingsProviderCommand::Stop);
        sup.reconcile_with_session(true, true, None);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);
        assert_eq!(sup.health().launch_count, 0);

        sup.apply_command(BindingsProviderCommand::Start);
        sup.reconcile_with_session(true, true, None);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);
        assert_eq!(sup.health().launch_count, 0);

        sup.apply_command(BindingsProviderCommand::Restart);
        sup.reconcile_with_session(true, false, None);
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);
        assert_eq!(sup.health().launch_count, 0);

        // Session 100 auto-starts, manual Stop keeps it Stopped within session 100.
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().launch_count, 1);
        sup.apply_command(BindingsProviderCommand::Stop);
        sup.reconcile_with_session(true, true, Some(100));
        assert_eq!(sup.health().state, BindingsProviderState::Stopped);

        // Session 200 clears the session-100 Stop override and auto-starts again.
        sup.reconcile_with_session(true, true, Some(200));
        assert!(matches!(
            sup.health().state,
            BindingsProviderState::Running { .. }
        ));
        assert_eq!(sup.health().launch_count, 2);

        // SteamVR quits -> WaitingForSteamVr.
        sup.reconcile_with_session(true, true, None);
        assert_eq!(sup.health().state, BindingsProviderState::WaitingForSteamVr);

        // When auto_start is false, manual Start runs only for session 300.
        sup.reconcile_with_session(true, false, Some(300));
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);
        sup.apply_command(BindingsProviderCommand::Start);
        sup.reconcile_with_session(true, false, Some(300));
        assert!(matches!(
            sup.health().state,
            BindingsProviderState::Running { .. }
        ));
        assert_eq!(sup.health().launch_count, 3);

        // SteamVR exits -> Disabled; next session (400) does NOT auto-start.
        sup.reconcile_with_session(true, false, None);
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);
        sup.reconcile_with_session(true, false, Some(400));
        assert_eq!(sup.health().state, BindingsProviderState::Disabled);
        assert_eq!(sup.health().launch_count, 3);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn nonzero_exits_back_off_and_cap_retries_until_reset() {
        let health = Arc::new(RwLock::new(BindingsProviderHealth::default()));
        let tmp = std::env::temp_dir().join(format!("dangofbt-bp-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let script = write_unix_script(&tmp, "fail.sh", "#!/bin/sh\nexit 1\n");

        let mut sup = BindingsProviderSupervisor::new(
            Some(script),
            Some(tmp.join("SlimeVRRpc")),
            tmp.join("res"),
            Arc::clone(&health),
        );

        let t0 = Instant::now();
        sup.reconcile_with_session_at(true, true, Some(100), t0);
        assert_eq!(sup.health().launch_count, 1);
        wait_for_child_exit(&mut sup);

        // Reaping failure sets Failed + backoff; immediate reconcile does not respawn.
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(1));
        assert!(matches!(
            sup.health().state,
            BindingsProviderState::Failed { .. }
        ));
        assert_eq!(sup.health().launch_count, 1);

        // After backoff elapses, retries up to MAX_AUTO_RETRIES (3).
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(6));
        assert_eq!(sup.health().launch_count, 2);
        wait_for_child_exit(&mut sup);
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(7));
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(12));
        assert_eq!(sup.health().launch_count, 3);
        wait_for_child_exit(&mut sup);
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(13));
        assert!(matches!(
            sup.health().state,
            BindingsProviderState::Failed { .. }
        ));

        // Even well past backoff, capped at MAX_AUTO_RETRIES until manual Restart or new session.
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(30));
        assert_eq!(sup.health().launch_count, 3);

        sup.apply_command(BindingsProviderCommand::Restart);
        sup.reconcile_with_session_at(true, true, Some(100), t0 + Duration::from_secs(31));
        assert_eq!(sup.health().launch_count, 4);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn companion_log_stream_parses_prefixes_and_pushes_under_bindings_provider_source() {
        let logs = ServerLogBuffer::with_capacity(16);
        let stdout_data = b"[INFO] OpenVR connected\nplain stdout line\n\n";
        let stderr_data = b"[WARN] IPC retry pending\n[ERROR] fatal error\nplain stderr line\n";
        forward_log_stream(&stdout_data[..], LogLevel::Info, &logs);
        forward_log_stream(&stderr_data[..], LogLevel::Error, &logs);

        let entries = logs.snapshot();
        assert_eq!(entries.len(), 5);
        assert!(
            entries
                .iter()
                .all(|e| e.source.as_ref() == "bindings_provider")
        );
        assert_eq!(entries[0].level, LogLevel::Info);
        assert_eq!(entries[0].message.as_ref(), "OpenVR connected");
        assert_eq!(entries[1].level, LogLevel::Info);
        assert_eq!(entries[1].message.as_ref(), "plain stdout line");
        assert_eq!(entries[2].level, LogLevel::Warn);
        assert_eq!(entries[2].message.as_ref(), "IPC retry pending");
        assert_eq!(entries[3].level, LogLevel::Error);
        assert_eq!(entries[3].message.as_ref(), "fatal error");
        assert_eq!(entries[4].level, LogLevel::Error);
        assert_eq!(entries[4].message.as_ref(), "plain stderr line");
    }
}
