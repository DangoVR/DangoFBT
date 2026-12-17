use std::fs;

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

pub(super) fn run_steamvr_driver_action(action: &str) -> Result<String, String> {
    use SteamVrDriverProvider::{Bundled, Upstream};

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
        return Ok(match update_bundled_driver()? {
            DriverUpdate::Ready => "",
            DriverUpdate::SteamVrRunning => "running",
            DriverUpdate::MissingRegistry => "missing",
        }
        .into());
    }

    let provider = match action {
        "register" | "switch_dango" | "switch_rust" => Some(Bundled),
        "switch_official" => Some(Upstream),
        "unregister" => None,
        other => return Err(format!("unknown SteamVR driver action: {other}")),
    };

    #[cfg(target_os = "linux")]
    if let Some(installation) = crate::flatpak_driver::Installation::detect() {
        match provider {
            Some(target) => {
                if target == Bundled {
                    installation.set_registered(true)?;
                }
                let live = select_steamvr_driver_at(STEAMVR_WEB_ADDR, target);
                if action != "register" {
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

    let registered = if target == Bundled && (action == "register" || paths.bundled_dir.is_some()) {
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
    if action == "register"
        && let Some(dir) = registered
    {
        return Ok(format!("Registered {}", dir.display()));
    }
    match target {
        Bundled => Ok(format!("Switched to {BUNDLED_DRIVER_ID} ({mode})")),
        Upstream => Ok(format!("Switched to SlimeVR ({mode})")),
    }
}
