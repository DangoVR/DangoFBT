//! Native Shell desktop shell integrations for DangoFBT.
//!
//! Exports [`DesktopShellSession`] owning Discord Rich Presence, gamepad UI focus navigation
//! polling, and OS shell directory/file openers. Compiles on all targets with desktop-only
//! backends gated out on mobile.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod os_shell;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::Path;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::Mutex;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::{DiscordActivity, DiscordPresenceClient, GamepadPoller};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host_core::brand::{APP_NAME, APP_VERSION};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_native_core::runtime_singleton::{
    active_config_dir, discover_app_directory, discover_maintenance_tools_launcher,
    running_engine_handle,
};
use nsh_core::element::{Instance, JsObject, Registry, class, native_module};

/// Native Shell import specifier for the desktop shell integrations module.
pub const MODULE_SPECIFIER: &str = "dangofbt-desktop-nshm";

/// Registers the `dangofbt-desktop-nshm` exports used by TSX.
#[native_module("dangofbt-desktop-nshm")]
fn native(registry: &mut Registry) {
    registry.class::<DesktopShellSession>();
}

/// Discrete gamepad focus-navigation action emitted by [`DesktopShellSession::poll_gamepad_actions`].
#[derive(Debug, Clone, PartialEq, Eq, JsObject)]
pub struct GamepadNavEvent {
    /// Action identifier (`up`, `down`, `left`, `right`, `confirm`, `back`, `prevSection`, `nextSection`).
    pub action: String,
}

/// Discovered desktop application, configuration, logs, and maintenance tool paths.
#[derive(Debug, Clone, PartialEq, Eq, JsObject)]
pub struct DesktopPathsInfo {
    /// Active configuration directory path.
    pub config_dir: String,
    /// Active logs directory path (`<config_dir>/logs`).
    pub logs_dir: String,
    /// Directory containing the running executable, when resolvable.
    pub app_dir: Option<String>,
    /// Path to the bundled maintenance tools launcher script, when present alongside the app.
    pub maintenance_tools_path: Option<String>,
}

/// Desktop session owning Discord Rich Presence, gamepad navigation polling, and OS shell openers.
#[class]
pub struct DesktopShellSession {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    discord: DiscordPresenceClient,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    gamepad: Mutex<GamepadPoller>,
}

impl std::fmt::Debug for DesktopShellSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopShellSession")
            .finish_non_exhaustive()
    }
}

impl Default for DesktopShellSession {
    fn default() -> Self {
        Self::new()
    }
}

#[class]
impl DesktopShellSession {
    /// Creates a desktop shell session for Discord Rich Presence, gamepad polling, and OS openers.
    pub fn new() -> Self {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let discord = DiscordPresenceClient::default();
            discord.set_log_buffer(running_engine_handle().map(|e| e.log_buffer()));
            Self {
                discord,
                gamepad: Mutex::new(GamepadPoller::new()),
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self {}
        }
    }

    /// Updates or disconnects the local Discord Rich Presence IPC activity.
    pub fn sync_discord_presence(&self, enabled: bool, activity: Option<String>) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let engine = running_engine_handle();
            let Some(engine) = engine.filter(|_| enabled) else {
                self.discord.set_activity(None);
                return;
            };
            self.discord.set_log_buffer(Some(engine.log_buffer()));
            self.discord.set_activity(Some(DiscordActivity {
                state_text: activity.unwrap_or_default(),
                large_image_text: format!("{APP_NAME} {APP_VERSION}"),
            }));
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = (enabled, activity);
    }

    /// Polls connected gamepads and returns discrete UI focus navigation events.
    pub fn poll_gamepad_actions(&self) -> Vec<GamepadNavEvent> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let Ok(mut poller) = self.gamepad.lock() else {
                return Vec::new();
            };
            poller
                .poll()
                .into_iter()
                .map(|action| GamepadNavEvent {
                    action: action.as_str().to_owned(),
                })
                .collect()
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Vec::new()
    }

    /// Returns discovered desktop configuration, logs, application, and maintenance tool paths.
    pub fn desktop_paths(&self) -> DesktopPathsInfo {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let config = active_config_dir();
            let logs = config.join("logs");
            DesktopPathsInfo {
                config_dir: config.display().to_string(),
                logs_dir: logs.display().to_string(),
                app_dir: discover_app_directory().map(|p| p.display().to_string()),
                maintenance_tools_path: discover_maintenance_tools_launcher()
                    .map(|p| p.display().to_string()),
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        DesktopPathsInfo {
            config_dir: String::new(),
            logs_dir: String::new(),
            app_dir: None,
            maintenance_tools_path: None,
        }
    }

    /// Returns the directory containing the running executable, when discoverable.
    pub fn discover_app_directory(&self) -> Option<String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            discover_app_directory().map(|p| p.display().to_string())
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        None
    }

    /// Returns the path to the bundled maintenance tools launcher script, when present.
    pub fn discover_maintenance_tools_launcher(&self) -> Option<String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            discover_maintenance_tools_launcher().map(|p| p.display().to_string())
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        None
    }

    /// Creates `path` if missing and opens it in the OS file manager.
    pub fn open_directory(&self, path: String) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            os_shell::open_directory_in_os(Path::new(&path))
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = path;
            Err("opening files and folders is not supported on this platform".into())
        }
    }

    /// Opens an existing file at `path` via the OS shell launcher.
    pub fn open_file(&self, path: String) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            os_shell::open_file_in_os(Path::new(&path))
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = path;
            Err("opening files and folders is not supported on this platform".into())
        }
    }

    /// Opens the active configuration directory in the OS file manager.
    pub fn open_config_directory(&self) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            os_shell::open_directory_in_os(&active_config_dir())
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Err("opening files and folders is not supported on this platform".into())
    }

    /// Opens `<config_dir>/logs` in the OS file manager.
    pub fn open_logs_directory(&self) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            os_shell::open_directory_in_os(&active_config_dir().join("logs"))
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Err("opening files and folders is not supported on this platform".into())
    }

    /// Opens the application installation or portable directory in the OS file manager.
    pub fn open_app_directory(&self) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let dir = discover_app_directory()
                .ok_or_else(|| "could not determine application directory".to_owned())?;
            os_shell::open_directory_in_os(&dir)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Err("opening files and folders is not supported on this platform".into())
    }

    /// Opens the bundled interactive maintenance tools script visibly via the OS shell.
    pub fn open_maintenance_tools(&self) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let launcher = discover_maintenance_tools_launcher().ok_or_else(|| {
                "maintenance tools script not found alongside application".to_owned()
            })?;
            os_shell::open_file_in_os(&launcher)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Err("opening files and folders is not supported on this platform".into())
    }

    /// Opens a recording's containing directory in the OS file manager.
    pub async fn reveal_recording_directory(
        this: Instance<Self>,
        path: String,
    ) -> Result<(), String> {
        let _ = this;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            os_shell::reveal_recording_directory(path).await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = path;
            Err("opening files and folders is not supported on this platform".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_shell_session_reports_paths_and_handles_idle_calls() {
        assert_eq!(MODULE_SPECIFIER, "dangofbt-desktop-nshm");
        let shell = DesktopShellSession::new();
        shell.sync_discord_presence(false, None);
        let _ = shell.poll_gamepad_actions();
        let paths = shell.desktop_paths();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            assert!(!paths.config_dir.is_empty());
            assert!(paths.logs_dir.ends_with("logs"));
            assert_eq!(paths.app_dir, shell.discover_app_directory());
            assert_eq!(
                paths.maintenance_tools_path,
                shell.discover_maintenance_tools_launcher()
            );
        }
        assert!(
            shell
                .open_file("/nonexistent/dangofbt-desktop-nshm-file".into())
                .is_err()
        );
    }
}
