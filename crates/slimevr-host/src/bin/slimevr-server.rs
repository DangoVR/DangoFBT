//! Standalone headless SlimeVR daemon & capture replay CLI (`slimevr-server`).
//! Compiles with zero NSH, QuickJS, or GPU/windowing dependencies.

use std::path::PathBuf;

use slimevr_host::{HostOptions, RunningServer};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config_dir = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("./config"), PathBuf::from);
    let server = RunningServer::start(HostOptions::desktop_default(config_dir))?;
    let _handle = server.handle();
    server.shutdown()
}
