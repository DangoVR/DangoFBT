//! Lifecycle supervision for the standalone `slimevr-bindings-provider` companion process.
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

use crate::server_logs::{LogLevel, ServerLogBuffer};

const LOG_SOURCE: &str = "bindings_provider";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Executable basename of the standalone bindings provider binary.
#[cfg(windows)]
pub const BINDINGS_PROVIDER_BIN_NAME: &str = "slimevr-bindings-provider.exe";
/// Executable basename of the standalone bindings provider binary.
#[cfg(not(windows))]
pub const BINDINGS_PROVIDER_BIN_NAME: &str = "slimevr-bindings-provider";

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

/// Discovers the packaged `slimevr-bindings-provider` executable from `SLIMEVR_BINDINGS_PROVIDER_BIN`
/// or alongside the current executable.
#[must_use]
pub fn discover_bindings_provider_binary() -> Option<PathBuf> {
    if let Some(override_path) = std::env::var_os("SLIMEVR_BINDINGS_PROVIDER_BIN") {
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

/// Supervises a single `slimevr-bindings-provider` child process.
#[derive(Debug)]
pub struct BindingsProviderSupervisor {
    binary_path: Option<PathBuf>,
    ipc_path: Option<PathBuf>,
    resources_dir: PathBuf,
    child: Option<Child>,
    health: Arc<RwLock<BindingsProviderHealth>>,
    logs: Option<Arc<ServerLogBuffer>>,
    missing_logged: bool,
    manual_override: Option<bool>,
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
            health,
            logs,
            missing_logged: false,
            manual_override: None,
        }
    }

    /// Applies an explicit user lifecycle command to the supervisor.
    pub fn apply_command(&mut self, cmd: BindingsProviderCommand) {
        match cmd {
            BindingsProviderCommand::Start => {
                self.manual_override = Some(true);
            }
            BindingsProviderCommand::Stop => {
                self.manual_override = Some(false);
                self.stop_child();
                self.update_state(BindingsProviderState::Stopped, None);
            }
            BindingsProviderCommand::Restart => {
                self.stop_child();
                self.manual_override = Some(true);
            }
            BindingsProviderCommand::Disable => {
                self.manual_override = None;
                self.stop_child();
                self.update_state(BindingsProviderState::Disabled, None);
            }
        }
    }

    /// Clears any manual start/stop override so the supervisor follows `auto_start`.
    pub fn clear_manual_override(&mut self) {
        self.manual_override = None;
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
        self.reap_if_exited();

        let Some(ipc_path) = self.ipc_path.as_deref() else {
            self.stop_child();
            self.update_state(BindingsProviderState::Disabled, None);
            return;
        };

        if !ipc_driver_enabled {
            self.stop_child();
            self.update_state(BindingsProviderState::Disabled, None);
            return;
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

        if !vrserver_running {
            self.stop_child();
            self.update_state(BindingsProviderState::WaitingForSteamVr, None);
            return;
        }

        if self.child.is_some() {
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
                            "slimevr-bp-stdout",
                            stdout,
                            LogLevel::Info,
                            Arc::clone(logs),
                        );
                    }
                    if let Some(stderr) = child.stderr.take() {
                        spawn_log_reader(
                            "slimevr-bp-stderr",
                            stderr,
                            LogLevel::Error,
                            Arc::clone(logs),
                        );
                    }
                }
                self.child = Some(child);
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

    fn reap_if_exited(&mut self) {
        let Some(child) = self.child.as_mut() else {
            return;
        };
        match child.try_wait() {
            Ok(Some(status)) => {
                self.child = None;
                if status.success() {
                    self.log(LogLevel::Info, "Bindings provider exited normally");
                } else {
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
            Ok(None) => {}
            Err(err) => {
                self.child = None;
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
        let tmp = std::env::temp_dir().join(format!("slimevr-bp-sup-test-{}", std::process::id()));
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
        let tmp = std::env::temp_dir().join(format!("slimevr-bp-sup-unix-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Create a tiny shell script acting as a long-lived companion process.
        let script = tmp.join("fake-bindings-provider.sh");
        std::fs::write(&script, "#!/bin/sh\nsleep 30\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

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
