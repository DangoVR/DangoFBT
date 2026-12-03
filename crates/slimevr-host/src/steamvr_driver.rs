//! SteamVR OpenVR driver registration and unregistration via Valve's `vrpathreg`.
//!
//! Only manages our distinct bundled driver (`slimevr_rust`) and explicitly refuses to
//! unregister or overwrite an upstream `slimevr` installation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::steamvr_status::{BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID};

/// Discovers the packaged `drivers/slimevr_rust` directory from `SLIMEVR_OPENVR_DRIVER_DIR`
/// or alongside the current executable.
#[must_use]
pub fn discover_bundled_driver_dir() -> Option<PathBuf> {
    if let Some(override_dir) = std::env::var_os("SLIMEVR_OPENVR_DRIVER_DIR") {
        let dir = PathBuf::from(override_dir);
        if dir.join("driver.vrdrivermanifest").is_file() {
            return Some(dir);
        }
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.join("drivers").join(BUNDLED_DRIVER_ID);
    dir.join("driver.vrdrivermanifest").is_file().then_some(dir)
}

/// Returns the platform default path to `openvrpaths.vrpath`.
#[must_use]
pub fn default_openvrpaths_file() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(|dir| PathBuf::from(dir).join("openvr").join("openvrpaths.vrpath"))
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|home| PathBuf::from(home).join(".config"))
            })?;
        Some(base.join("openvr").join("openvrpaths.vrpath"))
    }
}

/// Locates SteamVR's `vrpathreg` executable from an `openvrpaths.vrpath` file.
#[must_use]
pub fn find_vrpathreg_in(openvrpaths_path: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(openvrpaths_path).ok()?;
    for runtime_dir in extract_json_string_array(&text, "runtime") {
        let base = PathBuf::from(runtime_dir);
        #[cfg(windows)]
        let candidates = [
            base.join("bin").join("win64").join("vrpathreg.exe"),
            base.join("bin").join("win32").join("vrpathreg.exe"),
        ];
        #[cfg(not(windows))]
        let candidates = [base.join("bin").join("linux64").join("vrpathreg")];
        for candidate in candidates {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Reads the `"name"` field from `<driver_dir>/driver.vrdrivermanifest`.
#[must_use]
pub fn manifest_driver_name(driver_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(driver_dir.join("driver.vrdrivermanifest")).ok()?;
    extract_json_string_field(&text, "name")
}

/// Registers `driver_dir` with SteamVR using `vrpathreg adddriver`.
///
/// Refuses to register any directory whose `driver.vrdrivermanifest` `"name"` is not
/// [`BUNDLED_DRIVER_ID`].
pub fn register_driver_with(vrpathreg: &Path, driver_dir: &Path) -> Result<(), String> {
    let name = manifest_driver_name(driver_dir).ok_or_else(|| {
        format!(
            "missing driver.vrdrivermanifest in {}",
            driver_dir.display()
        )
    })?;
    if name != BUNDLED_DRIVER_ID {
        return Err(format!(
            "refusing to register unexpected driver \"{name}\" (expected \"{BUNDLED_DRIVER_ID}\")"
        ));
    }
    let canonical = driver_dir
        .canonicalize()
        .unwrap_or_else(|_| driver_dir.to_path_buf());
    run_vrpathreg(vrpathreg, "adddriver", &canonical)
}

/// Unregisters `driver_dir` from SteamVR using `vrpathreg removedriver`.
///
/// Only unregisters our own [`BUNDLED_DRIVER_ID`] entry and explicitly refuses upstream
/// [`UPSTREAM_DRIVER_ID`] directories.
pub fn unregister_driver_with(vrpathreg: &Path, driver_dir: &Path) -> Result<(), String> {
    if let Some(name) = manifest_driver_name(driver_dir) {
        if name != BUNDLED_DRIVER_ID {
            return Err(format!(
                "refusing to unregister driver \"{name}\" (only \"{BUNDLED_DRIVER_ID}\" is managed)"
            ));
        }
    } else {
        let dir_name = driver_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if dir_name == UPSTREAM_DRIVER_ID || dir_name != BUNDLED_DRIVER_ID {
            return Err(format!(
                "refusing to unregister directory \"{}\" without matching {BUNDLED_DRIVER_ID} manifest",
                driver_dir.display()
            ));
        }
    }
    let canonical = driver_dir
        .canonicalize()
        .unwrap_or_else(|_| driver_dir.to_path_buf());
    run_vrpathreg(vrpathreg, "removedriver", &canonical)
}

/// Summary of OpenVR driver paths discovered from `openvrpaths.vrpath` and the local bundle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SteamVrDriverPathsReport {
    pub openvr_paths_file: Option<PathBuf>,
    pub steamvr_config_dir: Option<PathBuf>,
    pub steamvr_settings_file: Option<PathBuf>,
    pub bundled_dir: Option<PathBuf>,
    pub bundled_registered_paths: Vec<PathBuf>,
    pub official_detected_paths: Vec<PathBuf>,
}

/// Inspects `openvrpaths.vrpath` and the local bundle for registered `slimevr_rust` and official
/// `slimevr` OpenVR drivers, without requiring SteamVR to be running.
#[must_use]
pub fn inspect_steamvr_driver_paths() -> SteamVrDriverPathsReport {
    let vrpaths = default_openvrpaths_file();
    let bundled = discover_bundled_driver_dir();
    inspect_steamvr_driver_paths_in(vrpaths.as_deref(), bundled.as_deref())
}

/// Inspects explicit `openvrpaths.vrpath` and bundled driver paths (exposed for deterministic tests).
#[must_use]
pub fn inspect_steamvr_driver_paths_in(
    openvrpaths: Option<&Path>,
    bundled_dir: Option<&Path>,
) -> SteamVrDriverPathsReport {
    let mut report = SteamVrDriverPathsReport {
        openvr_paths_file: openvrpaths.filter(|p| p.is_file()).map(Path::to_path_buf),
        steamvr_config_dir: None,
        steamvr_settings_file: None,
        bundled_dir: bundled_dir
            .filter(|d| d.join("driver.vrdrivermanifest").is_file())
            .map(Path::to_path_buf),
        bundled_registered_paths: Vec::new(),
        official_detected_paths: Vec::new(),
    };
    let Some(vrpaths_file) = report.openvr_paths_file.as_deref() else {
        return report;
    };
    let Ok(text) = fs::read_to_string(vrpaths_file) else {
        return report;
    };
    let config_dirs = extract_json_string_array(&text, "config");
    report.steamvr_config_dir = config_dirs
        .iter()
        .map(PathBuf::from)
        .find(|dir| {
            dir.join("steamvr.vrsettings").is_file() || dir.join("appconfig.json").is_file()
        })
        .or_else(|| config_dirs.first().map(PathBuf::from));
    report.steamvr_settings_file = report
        .steamvr_config_dir
        .as_ref()
        .map(|dir| dir.join("steamvr.vrsettings"));

    for entry in extract_json_string_array(&text, "external_drivers") {
        let path = PathBuf::from(&entry);
        match manifest_driver_name(&path) {
            Some(name) if name == BUNDLED_DRIVER_ID => {
                report.bundled_registered_paths.push(path);
            }
            Some(name) if name.eq_ignore_ascii_case(UPSTREAM_DRIVER_ID) => {
                report.official_detected_paths.push(path);
            }
            None if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|leaf| leaf == BUNDLED_DRIVER_ID) =>
            {
                report.bundled_registered_paths.push(path);
            }
            _ => {}
        }
    }

    for runtime_dir in extract_json_string_array(&text, "runtime") {
        let builtin = PathBuf::from(runtime_dir)
            .join("drivers")
            .join(UPSTREAM_DRIVER_ID);
        if builtin.join("driver.vrdrivermanifest").is_file() {
            report.official_detected_paths.push(builtin);
        }
    }
    report
}

/// Registers the discovered bundled `slimevr_rust` driver after removing any stale `slimevr_rust`
/// registrations pointing to other paths (never touching upstream `slimevr`).
pub fn register_bundled_driver_clean() -> Result<PathBuf, String> {
    let driver_dir = discover_bundled_driver_dir()
        .ok_or_else(|| "bundled slimevr_rust OpenVR driver directory not found".to_owned())?;
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    let vrpathreg = find_vrpathreg_in(&vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    let canonical = driver_dir
        .canonicalize()
        .unwrap_or_else(|_| driver_dir.clone());
    let report = inspect_steamvr_driver_paths_in(Some(&vrpaths), Some(&driver_dir));
    for existing in report.bundled_registered_paths {
        let existing_canon = existing.canonicalize().unwrap_or_else(|_| existing.clone());
        if existing_canon != canonical {
            let _ = unregister_driver_with(&vrpathreg, &existing);
        }
    }
    register_driver_with(&vrpathreg, &driver_dir)?;
    Ok(canonical)
}

/// Unregisters all registered `slimevr_rust` driver entries from SteamVR (never touching upstream `slimevr`).
pub fn unregister_all_bundled_drivers() -> Result<Vec<PathBuf>, String> {
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    let vrpathreg = find_vrpathreg_in(&vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    let bundled = discover_bundled_driver_dir();
    let report = inspect_steamvr_driver_paths_in(Some(&vrpaths), bundled.as_deref());
    let mut removed = Vec::new();
    for existing in report.bundled_registered_paths {
        unregister_driver_with(&vrpathreg, &existing)?;
        removed.push(existing);
    }
    if let Some(dir) = bundled
        && !removed.iter().any(|p| p == &dir)
    {
        unregister_driver_with(&vrpathreg, &dir)?;
        removed.push(dir);
    }
    Ok(removed)
}

/// Registers the discovered bundled `slimevr_rust` driver with the local SteamVR runtime.
pub fn register_bundled_driver() -> Result<(), String> {
    let driver_dir = discover_bundled_driver_dir()
        .ok_or_else(|| "bundled slimevr_rust OpenVR driver directory not found".to_owned())?;
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    let vrpathreg = find_vrpathreg_in(&vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    register_driver_with(&vrpathreg, &driver_dir)
}

/// Unregisters the discovered bundled `slimevr_rust` driver from the local SteamVR runtime.
pub fn unregister_bundled_driver() -> Result<(), String> {
    let driver_dir = discover_bundled_driver_dir()
        .ok_or_else(|| "bundled slimevr_rust OpenVR driver directory not found".to_owned())?;
    let vrpaths = default_openvrpaths_file()
        .ok_or_else(|| "could not determine openvrpaths.vrpath location".to_owned())?;
    let vrpathreg = find_vrpathreg_in(&vrpaths)
        .ok_or_else(|| format!("SteamVR vrpathreg not found via {}", vrpaths.display()))?;
    unregister_driver_with(&vrpathreg, &driver_dir)
}

fn run_vrpathreg(vrpathreg: &Path, subcmd: &str, driver_dir: &Path) -> Result<(), String> {
    let output = Command::new(vrpathreg)
        .arg(subcmd)
        .arg(driver_dir)
        .output()
        .map_err(|err| format!("failed to run {}: {err}", vrpathreg.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "vrpathreg {subcmd} exited with {}: {} {}",
            output.status,
            stdout.trim(),
            stderr.trim()
        ));
    }
    Ok(())
}

fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    parse_json_string(after_colon).map(|(s, _)| s)
}

fn extract_json_string_array(json: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let Some(idx) = json.find(&needle) else {
        return Vec::new();
    };
    let rest = &json[idx + needle.len()..];
    let Some(colon) = rest.find(':') else {
        return Vec::new();
    };
    let mut cur = rest[colon + 1..].trim_start();
    if !cur.starts_with('[') {
        return Vec::new();
    }
    cur = &cur[1..];
    let mut out = Vec::new();
    loop {
        cur = cur.trim_start();
        if cur.starts_with(']') || cur.is_empty() {
            break;
        }
        if let Some((s, next)) = parse_json_string(cur) {
            out.push(s);
            cur = next.trim_start();
            if let Some(stripped) = cur.strip_prefix(',') {
                cur = stripped;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    out
}

fn parse_json_string(input: &str) -> Option<(String, &str)> {
    let bytes = input.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    let mut pos = 1;
    let mut out = String::new();
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => return Some((out, &input[pos + 1..])),
            b'\\' => {
                pos += 1;
                let esc = *bytes.get(pos)?;
                pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    _ => return None,
                }
            }
            _ => {
                let ch = input[pos..].chars().next()?;
                pos += ch.len_utf8();
                out.push(ch);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_register_or_unregister_upstream_slimevr_driver() {
        let tmp =
            std::env::temp_dir().join(format!("slimevr-driver-reg-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let upstream_dir = tmp.join("slimevr");
        fs::create_dir_all(&upstream_dir).unwrap();
        fs::write(
            upstream_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr", "alwaysActivate": true}"#,
        )
        .unwrap();

        let fake_vrpathreg = tmp.join("vrpathreg");
        assert!(register_driver_with(&fake_vrpathreg, &upstream_dir).is_err());
        assert!(unregister_driver_with(&fake_vrpathreg, &upstream_dir).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn discovers_vrpathreg_and_registers_and_unregisters_slimevr_rust() {
        use std::os::unix::fs::PermissionsExt;

        let tmp =
            std::env::temp_dir().join(format!("slimevr-driver-reg-unix-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let runtime_bin = tmp.join("steamvr").join("bin").join("linux64");
        fs::create_dir_all(&runtime_bin).unwrap();
        let vrpathreg = runtime_bin.join("vrpathreg");
        let log_file = tmp.join("vrpathreg.log");
        fs::write(
            &vrpathreg,
            format!("#!/bin/sh\necho \"$@\" >> \"{}\"\n", log_file.display()),
        )
        .unwrap();
        fs::set_permissions(&vrpathreg, fs::Permissions::from_mode(0o755)).unwrap();

        let vrpaths = tmp.join("openvrpaths.vrpath");
        fs::write(
            &vrpaths,
            format!(r#"{{"runtime": ["{}"]}}"#, tmp.join("steamvr").display()),
        )
        .unwrap();
        assert_eq!(find_vrpathreg_in(&vrpaths), Some(vrpathreg.clone()));

        let driver_dir = tmp.join("drivers").join("slimevr_rust");
        fs::create_dir_all(&driver_dir).unwrap();
        fs::write(
            driver_dir.join("driver.vrdrivermanifest"),
            r#"{"name": "slimevr_rust", "alwaysActivate": true}"#,
        )
        .unwrap();

        register_driver_with(&vrpathreg, &driver_dir).unwrap();
        unregister_driver_with(&vrpathreg, &driver_dir).unwrap();

        let recorded = fs::read_to_string(&log_file).unwrap();
        assert!(recorded.contains("adddriver"));
        assert!(recorded.contains("removedriver"));
        assert!(recorded.contains("slimevr_rust"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
