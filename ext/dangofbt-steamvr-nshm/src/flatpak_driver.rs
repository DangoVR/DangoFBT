//! SteamVR cannot load a driver directly from another Flatpak's `/app` mount.

mod registry;

use std::cell::LazyCell;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use dangofbt_native_core::runtime_singleton::config_dir;
use dangofbt_steamvr::steamvr_driver::{SteamVrDriverPathsReport, manifest_driver_name};
use dangofbt_steamvr::steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID, fetch_steamvr_drivers,
    is_steamvr_process_running,
};
use serde_json::{Value, json};

const SOURCE: &str = "/app/bin/drivers/dangofbt";
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

pub(crate) struct Installation {
    files: Vec<PathBuf>,
    openvr_dirs: Vec<PathBuf>,
    opt_out: PathBuf,
    source: PathBuf,
}

impl Installation {
    pub(crate) fn detect() -> Option<Self> {
        if env::var_os("FLATPAK_ID")? != "dev.dangovr.DangoFBT" {
            return None;
        }
        let home = PathBuf::from(env::var_os("HOME")?);
        let host = env::var_os("HOST_XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        Some(Self::new(&host, &home, &config_dir()))
    }

    fn new(host: &Path, home: &Path, config: &Path) -> Self {
        let steam = home.join(".var/app/com.valvesoftware.Steam");
        let roots = [host.to_owned(), steam.join(".config"), steam.join("config")];
        let mut openvr_dirs = Vec::new();
        for root in &roots {
            let dir = root.join("openvr");
            if !openvr_dirs.contains(&dir) {
                openvr_dirs.push(dir);
            }
        }
        let files = openvr_dirs
            .iter()
            .map(|dir| dir.join("openvrpaths.vrpath"))
            .filter(|file| file.is_file())
            .collect();
        Self {
            files,
            openvr_dirs,
            opt_out: config.join("steamvr-driver.disabled"),
            source: PathBuf::from(SOURCE),
        }
    }

    pub(crate) fn startup(&self) -> Result<bool, String> {
        self.startup_with(|| is_steamvr_process_running() || fetch_steamvr_drivers().is_ok())
    }

    fn startup_with(&self, running: impl FnOnce() -> bool) -> Result<bool, String> {
        if self.files.is_empty() || self.opt_out.exists() {
            return Ok(false);
        }
        let running = LazyCell::new(running);
        self.apply(true, &|| *running)
    }

    pub(crate) fn set_registered(&self, register: bool) -> Result<(), String> {
        if register {
            if self.files.is_empty() {
                return Err("SteamVR has not created openvrpaths.vrpath. Start SteamVR once, then reopen the app.".into());
            }
            if let Err(error) = fs::remove_file(&self.opt_out)
                && error.kind() != ErrorKind::NotFound
            {
                return Err(format!("{}: {error}", self.opt_out.display()));
            }
        } else {
            fs::write(&self.opt_out, b"")
                .map_err(|error| format!("{}: {error}", self.opt_out.display()))?;
        }
        self.apply(register, &|| false).map(|_| ())
    }

    pub(crate) fn unregister_all(&self) -> Result<String, String> {
        self.unregister_all_with(|| is_steamvr_process_running() || fetch_steamvr_drivers().is_ok())
    }

    fn unregister_all_with(&self, running: impl FnOnce() -> bool) -> Result<String, String> {
        if let Some(parent) = self.opt_out.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        fs::write(&self.opt_out, b"")
            .map_err(|error| format!("{}: {error}", self.opt_out.display()))?;

        let steamvr_running = running();
        let mut errors = Vec::new();
        let mut deferred = false;
        let mut removed_dashboard = false;
        let mut removed_driver_dir = false;
        let mut skipped_driver_running = false;
        let mut skipped_dashboard_running = false;
        let mut incomplete_dirs = Vec::new();

        for file in &self.files {
            match registry::reconcile(file, &self.source, false, &|| steamvr_running) {
                Ok(pending) => deferred |= pending,
                Err(error) => errors.push(error),
            }
        }
        for dir in &self.openvr_dirs {
            match registry::cleanup_host_artifacts_in_dir(dir, Some(&self.source), steamvr_running)
            {
                Ok(report) => {
                    removed_dashboard |= report.removed_dashboard;
                    removed_driver_dir |= report.removed_driver_dir;
                    skipped_driver_running |= report.skipped_driver_running;
                    skipped_dashboard_running |= report.skipped_dashboard_running;
                    incomplete_dirs.extend(report.incomplete_dirs);
                }
                Err(error) => errors.push(error),
            }
        }

        let error = (!errors.is_empty()).then(|| errors.join("\n"));
        *LAST_ERROR.lock().expect("SteamVR registration status") = error.clone();
        if let Some(err) = error {
            return Err(err);
        }
        if deferred || skipped_driver_running || skipped_dashboard_running {
            return Err(
                "SteamVR is currently running. Close SteamVR and try again to finish unregistering the driver and removing Flatpak bridge files."
                    .into(),
            );
        }
        if !incomplete_dirs.is_empty() {
            let remaining = incomplete_dirs
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let message = format!(
                "Removed DangoFBT Flatpak files, but preserved unexpected user files remaining in: {remaining}"
            );
            *LAST_ERROR.lock().expect("SteamVR registration status") = Some(message.clone());
            return Err(message);
        }
        let mut parts = Vec::new();
        if removed_driver_dir {
            parts.push("driver");
        }
        if removed_dashboard {
            parts.push("dashboard");
        }
        Ok(if parts.is_empty() {
            String::new()
        } else {
            format!("Cleaned Flatpak host artifacts ({})", parts.join(", "))
        })
    }

    fn apply(&self, register: bool, defer: &dyn Fn() -> bool) -> Result<bool, String> {
        let mut errors = Vec::new();
        let mut deferred = false;
        for file in &self.files {
            match registry::reconcile(file, &self.source, register, defer) {
                Ok(pending) => deferred |= pending,
                Err(error) => errors.push(error),
            }
        }
        let error = (!errors.is_empty()).then(|| errors.join("\n"));
        *LAST_ERROR.lock().expect("SteamVR registration status") = error.clone();
        if deferred {
            return Ok(true);
        }
        error.map_or(Ok(false), Err)
    }

    pub(crate) fn inspect(&self) -> (SteamVrDriverPathsReport, Value) {
        let mut paths = SteamVrDriverPathsReport {
            openvr_paths_file: self.files.first().cloned(),
            bundled_dir: Some(self.source.clone()),
            ..Default::default()
        };
        let mut conflict = false;
        for file in &self.files {
            let Ok(raw) = fs::read(file) else { continue };
            let Ok(doc) = serde_json::from_slice::<Value>(&raw) else {
                continue;
            };
            let Some(drivers) = doc["external_drivers"].as_array() else {
                continue;
            };
            let deployed = file.with_file_name(BUNDLED_DRIVER_ID);
            let mut registered = false;
            let before = paths.official_detected_paths.len();
            for path in drivers.iter().filter_map(Value::as_str).map(Path::new) {
                let name = manifest_driver_name(path);
                if path == deployed && name.as_deref() == Some(BUNDLED_DRIVER_ID) {
                    registered = true;
                    paths.bundled_registered_paths.push(deployed.clone());
                } else if name
                    .as_deref()
                    .or_else(|| path.file_name()?.to_str())
                    .is_some_and(|id| id.eq_ignore_ascii_case(LEGACY_BUNDLED_DRIVER_ID))
                {
                    paths.legacy_bundled_registered_paths.push(path.to_owned());
                } else if name
                    .as_deref()
                    .or_else(|| path.file_name()?.to_str())
                    .is_some_and(|id| id.eq_ignore_ascii_case(UPSTREAM_DRIVER_ID))
                {
                    // Steam library manifests outside the OpenVR directory may be invisible here.
                    paths.official_detected_paths.push(path.to_owned());
                }
            }
            conflict |= registered && paths.official_detected_paths.len() > before;
        }
        (
            paths,
            json!({
                "possibleConflict": conflict,
                "error": LAST_ERROR.lock().expect("SteamVR registration status").as_deref(),
            }),
        )
    }
}
