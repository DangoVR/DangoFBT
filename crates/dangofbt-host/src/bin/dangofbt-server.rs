//! Standalone headless DangoFBT server.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use dangofbt_host::{HostOptions, RunningServer};

static STOP: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct RelayOptions {
    target: Option<String>,
    uri: Option<String>,
    name: Option<String>,
}

impl std::fmt::Debug for RelayOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayOptions")
            .field("configured", &self.target.is_some())
            .finish_non_exhaustive()
    }
}

type Arguments = (HostOptions, bool, RelayOptions);

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let Some((options, disable_ipc_compat, relay)) = parse_args()? else {
        return Ok(());
    };
    if disable_ipc_compat {
        // SAFETY: Called in single-threaded main() before RunningServer spawns worker threads.
        unsafe {
            std::env::set_var("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT", "1");
        }
    }
    register_shutdown_handler()?;
    let builder = RunningServer::builder(options);
    #[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
    let builder = if let Some(target) = &relay.target {
        let line;
        let uri = match relay.uri.as_deref() {
            Some("-") => {
                let input = relay_input()?;
                eprintln!("Waiting for HID pairing link on stdin…");
                line = loop {
                    if STOP.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    match input.recv_timeout(Duration::from_millis(50)) {
                        Ok(result) => break result?,
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            return Err(invalid_arg("HID pairing input disconnected").into());
                        }
                    }
                };
                if line.trim().is_empty() {
                    return Err(invalid_arg("missing pairing link on stdin").into());
                }
                Some(line.trim())
            }
            value => value,
        };
        builder.with_hid_relay(
            target,
            uri,
            relay.name.as_deref().unwrap_or("DangoFBT Relay"),
        )?
    } else {
        builder
    };
    let server = builder.start()?;
    #[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
    if relay.target.is_some() {
        let result = monitor_relay(&server.handle().hid_forwarding());
        server.shutdown()?;
        return result.map_err(Into::into);
    }
    #[cfg(not(all(feature = "hid", feature = "transport-hid-forward")))]
    let _ = relay;
    while !STOP.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(20));
    }
    server.shutdown()
}

/// Stdin may be a pipe that stays open without writing anything. Only read
/// one line at a time and let the main thread respond to shutdown signals.
#[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
fn relay_input() -> io::Result<mpsc::Receiver<io::Result<String>>> {
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("hid-relay-input".into())
        .spawn(move || {
            let mut line = String::new();
            let result = io::stdin().read_line(&mut line).map(|_| line);
            let _ = tx.send(result);
        })?;
    Ok(rx)
}

#[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
fn monitor_relay(service: &dangofbt_host::hid_forward::Forwarding) -> io::Result<()> {
    let mut input: Option<mpsc::Receiver<io::Result<String>>> = None;
    let mut pending = String::new();
    let mut previous = None;
    while !STOP.load(Ordering::Relaxed) {
        let status = service.status();
        if status.mode == dangofbt_host::hid_forward::Mode::Off {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                status.error.unwrap_or_else(|| "HID relay stopped".into()),
            ));
        }
        let current = (status.connected, status.devices.len(), status.error);
        if previous.as_ref() != Some(&current) {
            if let Some(error) = &current.2 {
                eprintln!("HID relay error: {error}")
            } else if current.0 {
                eprintln!("HID relay connected, {} USB receiver(s)", current.1)
            } else {
                eprintln!("Connecting HID relay…")
            }
            previous = Some(current);
        }
        if let Some(request) = status.pending.iter().find(|p| !p.confirmed) {
            if pending != request.id {
                pending.clone_from(&request.id);
                // Discard any buffered line from a previous dropped prompt before showing a new code.
                if let Some(rx) = &input
                    && !matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty))
                {
                    input = None;
                }
                eprintln!(
                    "Pairing with {}. Compare {} on both devices. Type the matching code or 'no' to reject.",
                    request.name, request.sas
                );
                if input.is_none() {
                    input = Some(relay_input()?);
                }
            }
            if let Some(rx) = &input {
                match rx.try_recv() {
                    Ok(line) => {
                        input = None;
                        let approved = line?.trim().eq_ignore_ascii_case(&request.sas);
                        if !approved {
                            eprintln!("HID pairing rejected")
                        }
                        let _ = service.confirm(&request.id, approved);
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => {
                        input = None;
                    }
                }
            }
        } else {
            pending.clear();
            if let Some(rx) = &input
                && !matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty))
            {
                input = None;
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

fn parse_args() -> io::Result<Option<Arguments>> {
    parse_args_from(std::env::args_os().skip(1))
}

fn parse_args_from(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> io::Result<Option<Arguments>> {
    let mut options = HostOptions::desktop_default(PathBuf::from("config"));
    let mut disable_ipc_compat = false;
    let mut relay = RelayOptions::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--config-dir") => {
                options.config_dir = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or_else(|| invalid_arg("--config-dir requires a path"))?;
            }
            Some("--udp-port") => {
                let port: u16 = args
                    .next()
                    .and_then(|port| port.to_str()?.parse().ok())
                    .ok_or_else(|| invalid_arg("--udp-port requires a port between 0 and 65535"))?;
                #[cfg(not(feature = "transport-udp"))]
                {
                    let _ = port;
                    return Err(invalid_arg(
                        "--udp-port is unavailable because this build disables the `transport-udp` feature",
                    ));
                }
                #[cfg(feature = "transport-udp")]
                {
                    options.udp_tracker_port = port;
                }
            }
            Some("--ws-port") => {
                let port: u16 = args
                    .next()
                    .and_then(|port| port.to_str()?.parse().ok())
                    .ok_or_else(|| invalid_arg("--ws-port requires a port between 0 and 65535"))?;
                #[cfg(not(feature = "bridge-solarxr-ws"))]
                {
                    let _ = port;
                    return Err(invalid_arg(
                        "--ws-port is unavailable because this build disables the `bridge-solarxr-ws` feature",
                    ));
                }
                #[cfg(feature = "bridge-solarxr-ws")]
                {
                    options.solarxr_ws_port = Some(port);
                }
            }
            Some(flag @ ("--forward-hid" | "--pairing-uri" | "--relay-name")) => {
                if !cfg!(all(feature = "hid", feature = "transport-hid-forward")) {
                    return Err(invalid_arg(
                        "USB forwarding requires the hid,transport-hid-forward features",
                    ));
                }
                let slot = match flag {
                    "--forward-hid" => &mut relay.target,
                    "--pairing-uri" => &mut relay.uri,
                    _ => &mut relay.name,
                };
                if slot.is_some() {
                    return Err(invalid_arg(format!("duplicate {flag}")));
                }
                let value = args
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .filter(|v| !v.trim().is_empty() && !v.starts_with("--"))
                    .ok_or_else(|| invalid_arg(format!("{flag} requires a value")))?;
                *slot = Some(value);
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
                #[cfg(all(feature = "hid", feature = "transport-hid-forward"))]
                println!(
                    "       dangofbt-server [--config-dir PATH] --forward-hid HOST:PORT [--pairing-uri URI|-] [--relay-name NAME]\nUse - to read the private pairing link from stdin. Without a link, confirm matching codes on both devices."
                );
                return Ok(None);
            }
            _ => {
                return Err(invalid_arg("unknown option, see --help"));
            }
        }
    }
    if relay.target.is_none() && (relay.name.is_some() || relay.uri.is_some()) {
        return Err(invalid_arg(
            "--pairing-uri and --relay-name require --forward-hid",
        ));
    }
    Ok(Some((options, disable_ipc_compat, relay)))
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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::parse_args_from;

    #[test]
    fn relay_flags_are_feature_bound_and_do_not_echo_secrets() {
        let parse = |args: Vec<&str>| parse_args_from(args.into_iter().map(OsString::from));
        assert!(parse(vec!["--pairing-uri", "private"]).is_err());
        assert!(parse(vec!["--forward-hid"]).is_err());
        let result = parse(vec![
            "--forward-hid",
            "[::1]:21120",
            "--pairing-uri",
            "private",
            "--relay-name",
            "Kitchen",
        ]);
        assert!(!format!("{result:?}").contains("private"));
        if cfg!(all(feature = "hid", feature = "transport-hid-forward")) {
            let opts = result.unwrap().unwrap().2;
            assert_eq!(opts.name.as_deref(), Some("Kitchen"));
        } else {
            assert!(result.is_err())
        }
    }

    #[test]
    fn explicit_listener_flags_follow_compiled_features() {
        let udp = parse_args_from(["--udp-port", "6969"].into_iter().map(OsString::from));
        #[cfg(feature = "transport-udp")]
        assert_eq!(udp.unwrap().unwrap().0.udp_tracker_port, 6969);
        #[cfg(not(feature = "transport-udp"))]
        assert!(udp.unwrap_err().to_string().contains("transport-udp"));

        let ws = parse_args_from(["--ws-port", "21115"].into_iter().map(OsString::from));
        #[cfg(feature = "bridge-solarxr-ws")]
        assert_eq!(ws.unwrap().unwrap().0.solarxr_ws_port, Some(21115));
        #[cfg(not(feature = "bridge-solarxr-ws"))]
        assert!(ws.unwrap_err().to_string().contains("bridge-solarxr-ws"));
    }
}
