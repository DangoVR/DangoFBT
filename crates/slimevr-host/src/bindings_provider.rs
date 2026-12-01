//! Lifecycle supervision for the standalone `slimevr-bindings-provider` companion process.
//!
//! Launches at most one packaged child when desktop IPC and SteamVR integration are enabled
//! and `vrserver` is running, passes `RunningServer::ipc_path()`, stops and reaps the child
//! on SteamVR quit, shutdown, or feature disable, and keeps companion health separate from
//! `driverBindings`.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, RwLock};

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
    WaitingForSteamVr,
    BinaryMissing,
    Running { pid: u32 },
    Failed { reason: String },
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
        Self {
            binary_path,
            ipc_path,
            resources_dir,
            child: None,
            health,
        }
    }

    /// Reconciles the child process with the current enablement and `vrserver` state.
    pub fn reconcile(&mut self, enabled: bool, vrserver_running: bool) {
        self.reap_if_exited();

        let Some(ipc_path) = self.ipc_path.as_deref() else {
            self.stop_child();
            self.update_state(BindingsProviderState::Disabled, None);
            return;
        };

        if !enabled {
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
            self.update_state(BindingsProviderState::BinaryMissing, None);
            return;
        };

        match spawn_companion(bin, ipc_path, &self.resources_dir) {
            Ok(child) => {
                let pid = child.id();
                self.child = Some(child);
                if let Ok(mut guard) = self.health.write() {
                    guard.state = BindingsProviderState::Running { pid };
                    guard.launch_count = guard.launch_count.saturating_add(1);
                    guard.last_error = None;
                }
            }
            Err(err) => {
                let reason = format!("failed to launch bindings provider: {err}");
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
                if !status.success() {
                    let reason = format!("bindings provider exited with {status}");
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
            let _ = child.kill();
            let _ = child.wait();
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
    Command::new(bin)
        .arg("--ipc-path")
        .arg(ipc_path)
        .arg("--resources-dir")
        .arg(resources_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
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
}
