//! Standalone headless DangoFBT server.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use dangofbt_host::{HostOptions, RunningServer};

static STOP: AtomicBool = AtomicBool::new(false);

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let Some((options, disable_ipc_compat)) = parse_args()? else {
        return Ok(());
    };
    if disable_ipc_compat {
        // SAFETY: Called in single-threaded main() before RunningServer spawns worker threads.
        unsafe {
            std::env::set_var("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT", "1");
        }
    }
    register_shutdown_handler()?;
    let server = RunningServer::start(options)?;
    while !STOP.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(20));
    }
    server.shutdown()
}

fn parse_args() -> io::Result<Option<(HostOptions, bool)>> {
    let mut options = HostOptions::desktop_default(PathBuf::from("config"));
    let mut disable_ipc_compat = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--config-dir") => {
                options.config_dir = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or_else(|| invalid_arg("--config-dir requires a path"))?;
            }
            Some("--udp-port") => {
                options.udp_tracker_port = args
                    .next()
                    .and_then(|port| port.to_str()?.parse().ok())
                    .ok_or_else(|| invalid_arg("--udp-port requires a port between 0 and 65535"))?;
            }
            Some("--ws-port") => {
                let port = args
                    .next()
                    .and_then(|port| port.to_str()?.parse().ok())
                    .ok_or_else(|| invalid_arg("--ws-port requires a port between 0 and 65535"))?;
                options.solarxr_ws_port = Some(port);
            }
            Some("--no-ipc") => options.enable_desktop_ipc = false,
            Some("--no-compat") => {
                options.solarxr_ws_compat_port = None;
                disable_ipc_compat = true;
            }
            Some("--help" | "-h") => {
                println!(
                    "Usage: dangofbt-server [--config-dir PATH] [--udp-port PORT] [--ws-port PORT] [--no-ipc] [--no-compat]"
                );
                return Ok(None);
            }
            _ => {
                return Err(invalid_arg(format!(
                    "unknown option: {}",
                    arg.to_string_lossy()
                )));
            }
        }
    }
    Ok(Some((options, disable_ipc_compat)))
}

fn invalid_arg(message: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(unix)]
fn register_shutdown_handler() -> io::Result<()> {
    use std::ffi::{c_int, c_void};

    unsafe extern "C" {
        fn signal(number: c_int, handler: extern "C" fn(c_int)) -> *mut c_void;
    }
    extern "C" fn request_shutdown(_: c_int) {
        STOP.store(true, Ordering::Relaxed);
    }
    const SIGINT: c_int = 2;
    const SIGTERM: c_int = 15;
    for number in [SIGINT, SIGTERM] {
        // SAFETY: The callback has the signal-handler ABI, is valid for the whole process,
        // and performs only a lock-free AtomicBool store. SIG_ERR is never dereferenced.
        if unsafe { signal(number, request_shutdown) }.addr() == usize::MAX {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(windows)]
fn register_shutdown_handler() -> io::Result<()> {
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
    }
    extern "system" fn request_shutdown(event: u32) -> i32 {
        if event <= 1 {
            STOP.store(true, Ordering::Relaxed);
            1
        } else {
            0
        }
    }
    // SAFETY: The callback matches PHANDLER_ROUTINE, lives for the whole process,
    // and accesses only the static atomic shutdown flag.
    if unsafe { SetConsoleCtrlHandler(request_shutdown, 1) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn register_shutdown_handler() -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "headless shutdown signals are unavailable",
    ))
}
