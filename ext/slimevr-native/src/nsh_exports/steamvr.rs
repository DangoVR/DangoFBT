use std::fs;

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

pub(super) fn write_steamvr_settings_driver_enable(
    path: &std::path::Path,
    driver_id: &str,
    enable: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("could not create {}: {err}", parent.display()))?;
    }
    let mut root = if path.is_file() {
        let raw = fs::read_to_string(path)
            .map_err(|err| format!("could not read {}: {err}", path.display()))?;
        if raw.trim().is_empty() {
            serde_json::Map::new()
        } else {
            match serde_json::from_str::<JsonValue>(&raw)
                .map_err(|err| format!("invalid JSON in {}: {err}", path.display()))?
            {
                JsonValue::Object(map) => map,
                _ => return Err(format!("{} root must be a JSON object", path.display())),
            }
        }
    } else {
        serde_json::Map::new()
    };

    let default_key = format!("driver_{driver_id}");
    let target_key = root
        .keys()
        .find(|k| k.eq_ignore_ascii_case(&default_key))
        .cloned()
        .unwrap_or(default_key);

    let entry = root
        .entry(target_key)
        .or_insert_with(|| JsonValue::Object(serde_json::Map::new()));
    if !entry.is_object() {
        *entry = JsonValue::Object(serde_json::Map::new());
    }
    if let Some(section) = entry.as_object_mut() {
        section.insert("enable".into(), JsonValue::Bool(enable));
        if enable && section.contains_key("blocked_by_safe_mode") {
            section.insert("blocked_by_safe_mode".into(), JsonValue::Bool(false));
        }
    }
    let serialized = serde_json::to_string_pretty(&JsonValue::Object(root))
        .map_err(|err| format!("could not serialize steamvr.vrsettings: {err}"))?;
    fs::write(path, serialized).map_err(|err| format!("could not write {}: {err}", path.display()))
}

pub(super) fn set_steamvr_driver_enabled_any(
    driver_id: &str,
    enable: bool,
    settings_path: Option<&std::path::Path>,
) -> Result<&'static str, String> {
    let http_res = if enable {
        slimevr_host::steamvr_status::enable_steamvr_driver_at(
            slimevr_host::steamvr_status::STEAMVR_WEB_ADDR,
            driver_id,
        )
    } else {
        slimevr_host::steamvr_status::disable_steamvr_driver_at(
            slimevr_host::steamvr_status::STEAMVR_WEB_ADDR,
            driver_id,
        )
    };
    if http_res.is_ok() {
        return Ok("http");
    }
    if let Some(path) = settings_path {
        write_steamvr_settings_driver_enable(path, driver_id, enable)?;
        return Ok("file");
    }
    http_res.map(|()| "http")
}

pub(super) fn run_steamvr_driver_action(action: &str) -> Result<String, String> {
    use slimevr_host::steamvr_driver::{
        inspect_steamvr_driver_paths, register_bundled_driver_clean, unregister_all_bundled_drivers,
    };
    use slimevr_host::steamvr_status::{BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID};

    #[cfg(target_os = "linux")]
    if let Some(installation) = crate::flatpak_driver::Installation::detect() {
        use slimevr_host::steamvr_status::{
            STEAMVR_WEB_ADDR, SteamVrDriverProvider, select_steamvr_driver_at,
        };
        match action {
            "register" | "unregister" => installation.set_registered(action == "register")?,
            "switch_dango" | "switch_rust" | "switch_official" => {
                let provider = if matches!(action, "switch_dango" | "switch_rust") {
                    installation.set_registered(true)?;
                    SteamVrDriverProvider::Bundled
                } else {
                    SteamVrDriverProvider::Upstream
                };
                select_steamvr_driver_at(STEAMVR_WEB_ADDR, provider)?;
            }
            other => return Err(format!("unknown SteamVR driver action: {other}")),
        }
        return Ok(String::new());
    }
    let paths = inspect_steamvr_driver_paths();
    let settings = paths.steamvr_settings_file.as_deref();
    match action {
        "register" => {
            let registered = register_bundled_driver_clean()?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, true, settings);
            if !paths.official_detected_paths.is_empty() {
                let _ = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, false, settings);
            }
            Ok(format!("Registered {}", registered.display()))
        }
        "unregister" => {
            let removed = unregister_all_bundled_drivers()?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, false, settings);
            Ok(format!("Unregistered {} entry(ies)", removed.len()))
        }
        "switch_dango" | "switch_rust" => {
            if paths.bundled_dir.is_some() && paths.bundled_registered_paths.is_empty() {
                let _ = register_bundled_driver_clean()?;
            }
            let mode = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, true, settings)?;
            let _ = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, false, settings);
            Ok(format!(
                "Switched to {} ({mode})",
                slimevr_host::brand::BUNDLED_DRIVER_ID
            ))
        }
        "switch_official" => {
            let mode = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, true, settings)?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, false, settings);
            Ok(format!("Switched to slimevr ({mode})"))
        }
        other => Err(format!("unknown SteamVR driver action: {other}")),
    }
}
