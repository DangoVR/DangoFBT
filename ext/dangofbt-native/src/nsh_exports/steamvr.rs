use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use dangofbt_host::steamvr_driver::{
    DriverUpdate, clear_driver_install_request, inspect_steamvr_driver_paths,
    register_bundled_driver_clean, set_steamvr_driver_provider_in, unregister_all_bundled_drivers,
    update_bundled_driver,
};
use dangofbt_host::steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, STEAMVR_WEB_ADDR, SteamVrDriverProvider,
    disable_steamvr_driver_at, select_steamvr_driver_at,
};
use nsh_core::JsonValue;

const DRIVER_OPT_OUT_FILE: &str = "steamvr-driver.disabled";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ManualDriverAction {
    Register,
    SwitchBundled,
    SwitchUpstream,
    Unregister,
}

impl ManualDriverAction {
    const fn provider(self) -> Option<SteamVrDriverProvider> {
        match self {
            Self::Register | Self::SwitchBundled => Some(SteamVrDriverProvider::Bundled),
            Self::SwitchUpstream => Some(SteamVrDriverProvider::Upstream),
            Self::Unregister => None,
        }
    }

    const fn clears_opt_out(self) -> bool {
        matches!(self, Self::Register | Self::SwitchBundled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriverAction {
    Startup,
    Ignore,
    Manual(ManualDriverAction),
}

impl DriverAction {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "startup" => Ok(Self::Startup),
            "ignore" => Ok(Self::Ignore),
            "register" => Ok(Self::Manual(ManualDriverAction::Register)),
            "switch_dango" | "switch_rust" => Ok(Self::Manual(ManualDriverAction::SwitchBundled)),
            "switch_official" => Ok(Self::Manual(ManualDriverAction::SwitchUpstream)),
            "unregister" => Ok(Self::Manual(ManualDriverAction::Unregister)),
            other => Err(format!("unknown SteamVR driver action: {other}")),
        }
    }
}

fn driver_opt_out_path(config_dir: &Path) -> PathBuf {
    config_dir.join(DRIVER_OPT_OUT_FILE)
}

fn is_driver_update_ignored(config_dir: &Path) -> bool {
    driver_opt_out_path(config_dir).exists()
}

fn set_driver_update_ignored(config_dir: &Path, ignored: bool) -> Result<(), String> {
    let path = driver_opt_out_path(config_dir);
    if ignored {
        fs::create_dir_all(config_dir).map_err(|err| format!("{}: {err}", config_dir.display()))?;
        fs::write(&path, b"1").map_err(|err| format!("{}: {err}", path.display()))
    } else {
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("{}: {err}", path.display())),
        }
    }
}

pub(super) fn read_steamvr_settings_driver_state(
    path: &std::path::Path,
    driver_id: &str,
) -> (Option<bool>, bool) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (None, false);
    };
    let Ok(JsonValue::Object(root)) = serde_json::from_str::<JsonValue>(&raw) else {
        return (None, false);
    };
    let target_key = format!("driver_{driver_id}");
    let Some((_, JsonValue::Object(section))) = root
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&target_key))
    else {
        return (None, false);
    };
    let enabled = section.get("enable").and_then(JsonValue::as_bool);
    let blocked = section
        .get("blocked_by_safe_mode")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    (enabled, blocked)
}

fn disable_bundled_drivers() -> Result<(), String> {
    let bundled = disable_steamvr_driver_at(STEAMVR_WEB_ADDR, BUNDLED_DRIVER_ID);
    let legacy = disable_steamvr_driver_at(STEAMVR_WEB_ADDR, LEGACY_BUNDLED_DRIVER_ID);
    bundled.and(legacy)
}

pub(super) fn run_steamvr_driver_action(config_dir: &Path, action: &str) -> Result<String, String> {
    if action == "startup" {
        if crate::runtime_singleton::env_flag_present("DANGOFBT_DISABLE_IPC", "SLIMEVR_DISABLE_IPC")
        {
            return Ok(String::new());
        }
        #[cfg(target_os = "linux")]
        if let Some(installation) = crate::flatpak_driver::Installation::detect() {
            return Ok(if installation.startup()? {
                "running"
            } else {
                ""
            }
            .into());
        }
    }

    run_steamvr_driver_action_with(
        config_dir,
        action,
        update_bundled_driver,
        clear_driver_install_request,
        apply_manual_driver_action,
    )
}

fn run_steamvr_driver_action_with(
    config_dir: &Path,
    action: &str,
    update_startup: impl FnOnce() -> Result<DriverUpdate, String>,
    clear_pending: impl FnOnce() -> Result<(), String>,
    apply_manual: impl FnOnce(ManualDriverAction) -> Result<String, String>,
) -> Result<String, String> {
    match DriverAction::parse(action)? {
        DriverAction::Startup => {
            if is_driver_update_ignored(config_dir) {
                return Ok(String::new());
            }
            Ok(match update_startup()? {
                DriverUpdate::Ready => "",
                DriverUpdate::SteamVrRunning => "running",
                DriverUpdate::MissingRegistry => "missing",
            }
            .into())
        }
        DriverAction::Ignore => {
            set_driver_update_ignored(config_dir, true)?;
            // Best-effort cleanup of pending setup markers; read-only install dirs (e.g. Program Files) must not fail ignore.
            let _ = clear_pending();
            Ok(String::new())
        }
        DriverAction::Manual(manual) => {
            let message = apply_manual(manual)?;
            if manual.clears_opt_out() {
                set_driver_update_ignored(config_dir, false)?;
            }
            Ok(message)
        }
    }
}

fn apply_manual_driver_action(action: ManualDriverAction) -> Result<String, String> {
    use SteamVrDriverProvider::{Bundled, Upstream};

    let provider = action.provider();

    #[cfg(target_os = "linux")]
    if let Some(installation) = crate::flatpak_driver::Installation::detect() {
        match provider {
            Some(target) => {
                if target == Bundled {
                    installation.set_registered(true)?;
                }
                let live = select_steamvr_driver_at(STEAMVR_WEB_ADDR, target);
                if action != ManualDriverAction::Register {
                    live?;
                }
            }
            None => {
                installation.set_registered(false)?;
                let _ = disable_bundled_drivers();
            }
        }
        return Ok(String::new());
    }

    let paths = inspect_steamvr_driver_paths();
    let settings = paths.steamvr_settings_file.as_deref();
    let Some(target) = provider else {
        let removed = unregister_all_bundled_drivers()?;
        let live = disable_bundled_drivers();
        if let Some(path) = settings {
            set_steamvr_driver_provider_in(path, None)?;
        } else {
            live?;
        }
        clear_driver_install_request()?;
        return Ok(format!("Unregistered {} entry(ies)", removed.len()));
    };

    let registered = if target == Bundled
        && (action == ManualDriverAction::Register || paths.bundled_dir.is_some())
    {
        Some(register_bundled_driver_clean()?)
    } else {
        if let Some(path) = settings {
            set_steamvr_driver_provider_in(path, provider)?;
        }
        None
    };
    let mode = match select_steamvr_driver_at(STEAMVR_WEB_ADDR, target) {
        Ok(()) => "http",
        Err(_) if settings.is_some() => "file",
        Err(error) => return Err(error),
    };
    clear_driver_install_request()?;
    if action == ManualDriverAction::Register
        && let Some(dir) = registered
    {
        return Ok(format!("Registered {}", dir.display()));
    }
    match target {
        Bundled => Ok(format!("Switched to {BUNDLED_DRIVER_ID} ({mode})")),
        Upstream => Ok(format!("Switched to SlimeVR ({mode})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "dangofbt-steamvr-{name}-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn ignore_persists_opt_out_suppresses_startup_and_tolerates_read_only_install_dir() {
        let temp = TempDir::new("ignore-suppresses-startup");
        let clear_called = Cell::new(false);
        let startup_called = Cell::new(false);

        let ignored = run_steamvr_driver_action_with(
            temp.path(),
            "ignore",
            || unreachable!("ignore must not call startup updater"),
            || {
                clear_called.set(true);
                Err("permission denied".into())
            },
            |_| unreachable!("ignore must not call manual action"),
        );

        assert_eq!(ignored, Ok(String::new()));
        assert!(clear_called.get());
        assert!(driver_opt_out_path(temp.path()).is_file());

        let startup = run_steamvr_driver_action_with(
            temp.path(),
            "startup",
            || {
                startup_called.set(true);
                Ok(DriverUpdate::MissingRegistry)
            },
            || Ok(()),
            |_| unreachable!("startup must not call manual action"),
        );

        assert_eq!(startup, Ok(String::new()));
        assert!(!startup_called.get());
    }

    #[test]
    fn register_and_switch_bundled_clear_opt_out_and_restore_startup_checks() {
        let temp = TempDir::new("register-clears-opt-out");
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "ignore",
                || Ok(DriverUpdate::Ready),
                || Ok(()),
                |_| Ok(String::new()),
            ),
            Ok(String::new())
        );

        // Failed manual registration keeps opt-out intact.
        let failed = run_steamvr_driver_action_with(
            temp.path(),
            "register",
            || Ok(DriverUpdate::Ready),
            || Ok(()),
            |action| {
                assert_eq!(action, ManualDriverAction::Register);
                Err("SteamVR not found".into())
            },
        );
        assert_eq!(failed, Err("SteamVR not found".into()));
        assert!(driver_opt_out_path(temp.path()).is_file());

        // Unregister and switch_official leave opt-out untouched.
        for kept in ["unregister", "switch_official"] {
            assert_eq!(
                run_steamvr_driver_action_with(
                    temp.path(),
                    kept,
                    || Ok(DriverUpdate::Ready),
                    || Ok(()),
                    |_| Ok("ok".into()),
                ),
                Ok("ok".into())
            );
            assert!(driver_opt_out_path(temp.path()).is_file());
        }

        // Successful register removes opt-out and restores startup detection.
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "register",
                || Ok(DriverUpdate::Ready),
                || Ok(()),
                |action| {
                    assert_eq!(action, ManualDriverAction::Register);
                    Ok("Registered /drivers/dangofbt".into())
                },
            ),
            Ok("Registered /drivers/dangofbt".into())
        );
        assert!(!driver_opt_out_path(temp.path()).exists());
        assert_eq!(
            run_steamvr_driver_action_with(
                temp.path(),
                "startup",
                || Ok(DriverUpdate::MissingRegistry),
                || Ok(()),
                |_| Ok(String::new()),
            ),
            Ok("missing".into())
        );

        // Switching to the bundled driver also clears opt-out.
        for switch_action in ["switch_dango", "switch_rust"] {
            set_driver_update_ignored(temp.path(), true).unwrap();
            assert_eq!(
                run_steamvr_driver_action_with(
                    temp.path(),
                    switch_action,
                    || Ok(DriverUpdate::Ready),
                    || Ok(()),
                    |action| {
                        assert_eq!(action, ManualDriverAction::SwitchBundled);
                        Ok("Switched".into())
                    },
                ),
                Ok("Switched".into())
            );
            assert!(!driver_opt_out_path(temp.path()).exists());
        }
    }

    #[test]
    fn unknown_action_returns_error() {
        let temp = TempDir::new("unknown-action");
        let err = run_steamvr_driver_action_with(
            temp.path(),
            "bogus",
            || Ok(DriverUpdate::Ready),
            || Ok(()),
            |_| Ok(String::new()),
        )
        .unwrap_err();
        assert_eq!(err, "unknown SteamVR driver action: bogus");
    }
}
