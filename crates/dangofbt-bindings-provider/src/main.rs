#![cfg_attr(windows, windows_subsystem = "windows")]
//! Standalone SteamVR Input bindings provider binary for DangoFBT.

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;

use dangofbt_bindings_provider::{
    APP_KEY, BindingsRunner, OpenVrBackend, POLL_INTERVAL, StepOutcome,
    ipc::IpcClient,
    materialize_resources,
    openvr::{DynamicOpenVr, configure_application_autolaunch},
};

fn log_info(msg: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "[INFO] {msg}");
    let _ = out.flush();
}

fn log_warn(msg: &str) {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "[WARN] {msg}");
    let _ = err.flush();
}

fn log_error(msg: &str) {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "[ERROR] {msg}");
    let _ = err.flush();
}

#[derive(Debug, PartialEq, Eq)]
enum CliMode {
    RunProvider {
        ipc_path: PathBuf,
        resources_dir: PathBuf,
        openvr_lib: Option<PathBuf>,
    },
    ConfigureAutoLaunch {
        manifest: Option<PathBuf>,
        app_key: String,
        enabled: bool,
        openvr_lib: Option<PathBuf>,
    },
}

fn parse_bool_flag(raw: &str) -> Result<bool, String> {
    match raw {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        other => Err(format!("invalid boolean value for --autolaunch: {other}")),
    }
}

fn parse_args_from<I, S>(args: I, env_ipc_path: Option<PathBuf>) -> Result<CliMode, String>
where
    I: IntoIterator<Item = S>,
    S: Into<std::ffi::OsString>,
{
    let mut configure_autolaunch = false;
    let mut ipc_path = env_ipc_path;
    let mut resources_dir = None;
    let mut openvr_lib = None;
    let mut manifest = None;
    let mut app_key = None;
    let mut autolaunch_enabled = None;

    let mut iter = args.into_iter().map(Into::into);
    while let Some(arg) = iter.next() {
        match arg.to_string_lossy().as_ref() {
            "--configure-autolaunch" => {
                configure_autolaunch = true;
            }
            "--ipc-path" => {
                ipc_path = Some(
                    iter.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--ipc-path requires a value".to_string())?,
                );
            }
            "--resources-dir" => {
                resources_dir = Some(
                    iter.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--resources-dir requires a value".to_string())?,
                );
            }
            "--openvr-lib" => {
                openvr_lib = Some(
                    iter.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--openvr-lib requires a value".to_string())?,
                );
            }
            "--manifest" => {
                manifest = Some(
                    iter.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--manifest requires a value".to_string())?,
                );
            }
            "--app-key" => {
                app_key = Some(
                    iter.next()
                        .ok_or_else(|| "--app-key requires a value".to_string())?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            "--autolaunch" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--autolaunch requires a value".to_string())?;
                autolaunch_enabled = Some(parse_bool_flag(&val.to_string_lossy())?);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if configure_autolaunch {
        let app_key = app_key
            .filter(|k| !k.trim().is_empty())
            .ok_or_else(|| "--app-key <key> is required with --configure-autolaunch".to_string())?;
        let enabled = autolaunch_enabled.ok_or_else(|| {
            "--autolaunch <true|false> is required with --configure-autolaunch".to_string()
        })?;
        return Ok(CliMode::ConfigureAutoLaunch {
            manifest,
            app_key,
            enabled,
            openvr_lib,
        });
    }

    let ipc_path = ipc_path.ok_or_else(|| {
        "missing --ipc-path <path> (or DANGOFBT_IPC_PATH / SLIMEVR_IPC_PATH environment variable)"
            .to_string()
    })?;
    let resources_dir =
        resources_dir.unwrap_or_else(|| env::temp_dir().join("dangofbt-bindings-provider"));

    Ok(CliMode::RunProvider {
        ipc_path,
        resources_dir,
        openvr_lib,
    })
}

fn parse_args() -> Result<CliMode, String> {
    let env_ipc_path = env::var_os("DANGOFBT_IPC_PATH")
        .filter(|v| !v.is_empty())
        .or_else(|| env::var_os("SLIMEVR_IPC_PATH").filter(|v| !v.is_empty()))
        .map(PathBuf::from);
    parse_args_from(env::args_os().skip(1), env_ipc_path)
}

fn clear_inherited_app_identity() {
    // A key at VR_Init makes SteamVR reserve it for the executable name and ignore the manifest.
    // SAFETY: Called on the main thread before spawning any threads.
    unsafe {
        env::remove_var("SteamAppId");
        env::remove_var("STEAMVR_APPKEY");
    }
}

fn main() -> ExitCode {
    let mode = match parse_args() {
        Ok(mode) => mode,
        Err(err) => {
            log_error(&err);
            return ExitCode::from(2);
        }
    };

    let (ipc_path, resources_dir, openvr_lib) = match mode {
        CliMode::ConfigureAutoLaunch {
            manifest,
            app_key,
            enabled,
            openvr_lib,
        } => {
            if let Err(err) = configure_application_autolaunch(
                openvr_lib.as_deref(),
                manifest.as_deref(),
                &app_key,
                enabled,
            ) {
                log_error(&err);
                return ExitCode::from(1);
            }
            return ExitCode::SUCCESS;
        }
        CliMode::RunProvider {
            ipc_path,
            resources_dir,
            openvr_lib,
        } => (ipc_path, resources_dir, openvr_lib),
    };

    clear_inherited_app_identity();

    log_info(&format!(
        "Starting bindings provider (app_key={APP_KEY}, ipc={}, resources={})",
        ipc_path.display(),
        resources_dir.display()
    ));

    let manifest_path = match materialize_resources(&resources_dir) {
        Ok(path) => path,
        Err(err) => {
            log_error(&format!("Failed to materialize resources: {err}"));
            return ExitCode::from(1);
        }
    };

    let mut backend = match DynamicOpenVr::connect(openvr_lib.as_deref()) {
        Ok(backend) => backend,
        Err(err) => {
            log_error(&err);
            return ExitCode::from(1);
        }
    };

    let app_manifest = manifest_path.with_file_name("manifest.vrmanifest");
    if let Err(err) = backend.register_input_app(&app_manifest) {
        log_warn(&format!(
            "SteamVR could not identify DangoFBT for controller bindings: {err}"
        ));
    }
    if let Err(err) = backend.set_action_manifest_path(&manifest_path) {
        log_error(&err);
        return ExitCode::from(1);
    }
    if let Err(err) = backend.resolve_handles() {
        log_error(&err);
        return ExitCode::from(1);
    }
    log_info(&format!(
        "OpenVR connected and action manifest loaded ({})",
        manifest_path.display()
    ));

    let (transport, initially_connected) = match IpcClient::connect(&ipc_path) {
        Ok(client) => {
            log_info(&format!(
                "Connected to DangoFBT IPC ({})",
                ipc_path.display()
            ));
            (client, true)
        }
        Err(err) => {
            log_warn(&format!(
                "IPC not yet connected ({err}); will retry during polling"
            ));
            (IpcClient::disconnected(&ipc_path), false)
        }
    };
    let mut runner = BindingsRunner::new(backend, transport);
    if !initially_connected {
        runner.mark_disconnected();
    }

    loop {
        if runner.step() == StepOutcome::Quit {
            log_info("Received OpenVR Quit event; exiting");
            break;
        }
        thread::sleep(POLL_INTERVAL);
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_configure_autolaunch_cli_arguments() {
        let parsed = parse_args_from(
            [
                "--configure-autolaunch",
                "--manifest",
                "/tmp/steamvr-app.vrmanifest",
                "--app-key",
                "dev.dangovr.dangofbt.server",
                "--autolaunch",
                "true",
            ],
            None,
        )
        .unwrap();
        assert_eq!(
            parsed,
            CliMode::ConfigureAutoLaunch {
                manifest: Some(PathBuf::from("/tmp/steamvr-app.vrmanifest")),
                app_key: "dev.dangovr.dangofbt.server".to_owned(),
                enabled: true,
                openvr_lib: None,
            }
        );

        assert!(
            parse_args_from(["--configure-autolaunch", "--autolaunch", "false"], None,).is_err()
        );
    }

    #[test]
    fn parses_provider_cli_arguments() {
        let parsed = parse_args_from(["--ipc-path", "/tmp/DangoFBTRpc"], None).unwrap();
        match parsed {
            CliMode::RunProvider {
                ipc_path,
                resources_dir,
                ..
            } => {
                assert_eq!(ipc_path, PathBuf::from("/tmp/DangoFBTRpc"));
                assert_eq!(
                    resources_dir.file_name().and_then(|n| n.to_str()),
                    Some("dangofbt-bindings-provider")
                );
            }
            CliMode::ConfigureAutoLaunch { .. } => panic!("unexpected configure mode"),
        }
    }
}
