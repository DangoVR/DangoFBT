//! SteamVR cannot load a driver directly from another Flatpak's `/app` mount.

mod registry;

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use dangofbt_host::steamvr_driver::{SteamVrDriverPathsReport, manifest_driver_name};
use dangofbt_host::steamvr_status::{
    BUNDLED_DRIVER_ID, LEGACY_BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID,
};
use serde_json::{Value, json};

const SOURCE: &str = "/app/bin/drivers/dangofbt";
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

pub(crate) struct Installation {
    files: Vec<PathBuf>,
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
        Some(Self::new(
            &host,
            &home,
            &crate::runtime_singleton::config_dir(),
        ))
    }

    fn new(host: &Path, home: &Path, config: &Path) -> Self {
        let steam = home.join(".var/app/com.valvesoftware.Steam");
        let files = [host.to_owned(), steam.join(".config"), steam.join("config")]
            .into_iter()
            .map(|root| root.join("openvr/openvrpaths.vrpath"))
            .filter(|file| file.is_file())
            .collect();
        Self {
            files,
            opt_out: config.join("steamvr-driver.disabled"),
            source: PathBuf::from(SOURCE),
        }
    }

    pub(crate) fn startup(&self) {
        if !self.opt_out.exists()
            && let Err(error) = self.apply(true)
        {
            eprintln!("SteamVR driver: {error}");
        }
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
        self.apply(register)
    }

    fn apply(&self, register: bool) -> Result<(), String> {
        let mut errors = Vec::new();
        for file in &self.files {
            if let Err(error) = registry::reconcile(file, &self.source, register) {
                errors.push(error);
            }
        }
        let error = (!errors.is_empty()).then(|| errors.join("\n"));
        *LAST_ERROR.lock().expect("SteamVR registration status") = error.clone();
        error.map_or(Ok(()), Err)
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
