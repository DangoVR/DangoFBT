#![cfg_attr(windows, windows_subsystem = "windows")]
//! Standalone SteamVR Input bindings provider binary for SlimeVR-Rust.

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;

use slimevr_bindings_provider::{
    APP_KEY, BindingsRunner, OpenVrBackend, POLL_INTERVAL, StepOutcome, ipc::IpcClient,
    materialize_resources, openvr::DynamicOpenVr,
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

struct CliArgs {
    ipc_path: PathBuf,
    resources_dir: PathBuf,
    openvr_lib: Option<PathBuf>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut ipc_path = env::var_os("SLIMEVR_IPC_PATH").map(PathBuf::from);
    let mut resources_dir = None;
    let mut openvr_lib = None;

    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_string_lossy().as_ref() {
            "--ipc-path" => {
                ipc_path = Some(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--ipc-path requires a value".to_string())?,
                );
            }
            "--resources-dir" => {
                resources_dir = Some(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--resources-dir requires a value".to_string())?,
                );
            }
            "--openvr-lib" => {
                openvr_lib = Some(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "--openvr-lib requires a value".to_string())?,
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let ipc_path = ipc_path.ok_or_else(|| {
        "missing --ipc-path <path> (or SLIMEVR_IPC_PATH environment variable)".to_string()
    })?;
    let resources_dir =
        resources_dir.unwrap_or_else(|| env::temp_dir().join("slimevr-rust-bindings-provider"));

    Ok(CliArgs {
        ipc_path,
        resources_dir,
        openvr_lib,
    })
}

fn configure_app_key_env() {
    // SAFETY: Called once at process startup on the main thread before spawning any threads.
    unsafe {
        env::remove_var("SteamAppId");
        env::set_var("STEAMVR_APPKEY", APP_KEY);
    }
}

fn main() -> ExitCode {
    configure_app_key_env();

    let args = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            log_error(&err);
            return ExitCode::from(2);
        }
    };

    log_info(&format!(
        "Starting bindings provider (app_key={APP_KEY}, ipc={}, resources={})",
        args.ipc_path.display(),
        args.resources_dir.display()
    ));

    let manifest_path = match materialize_resources(&args.resources_dir) {
        Ok(path) => path,
        Err(err) => {
            log_error(&format!("Failed to materialize resources: {err}"));
            return ExitCode::from(1);
        }
    };

    let mut backend = match DynamicOpenVr::connect(args.openvr_lib.as_deref()) {
        Ok(backend) => backend,
        Err(err) => {
            log_error(&err);
            return ExitCode::from(1);
        }
    };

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

    let (transport, initially_connected) = match IpcClient::connect(&args.ipc_path) {
        Ok(client) => {
            log_info(&format!(
                "Connected to SlimeVRRpc IPC ({})",
                args.ipc_path.display()
            ));
            (client, true)
        }
        Err(err) => {
            log_warn(&format!(
                "IPC not yet connected ({err}); will retry during polling"
            ));
            (IpcClient::disconnected(&args.ipc_path), false)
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
