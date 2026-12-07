use std::io::{self, Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::runtime::Control;
use crate::udp_server::transient;
use crate::{EngineHandle, IngressPort};

#[cfg(windows)]
pub(crate) use crate::windows_ipc::DesktopIpc;
#[cfg(unix)]
pub(crate) use desktop_ipc::DesktopIpc;

const IPC_POLL: Duration = Duration::from_millis(4);
const IPC_IDLE_POLL: Duration = Duration::from_millis(50);

/// Resolves the socket path used by SolarXR desktop clients.
pub fn desktop_ipc_socket_path(config_dir: &std::path::Path) -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("SLIMEVR_SOCKET_DIR").filter(|dir| !dir.is_empty()) {
        return std::path::PathBuf::from(dir).join(slimevr_protocol::DESKTOP_IPC_SOCKET_NAME);
    }
    #[cfg(windows)]
    let _ = config_dir;
    #[cfg(windows)]
    let directory = std::env::var_os("TEMP")
        .filter(|dir| !dir.is_empty())
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    #[cfg(target_os = "linux")]
    let directory = {
        let is_pv = std::env::var_os("PRESSURE_VESSEL_RUNTIME").is_some_and(|val| !val.is_empty());
        let pv_dir = is_pv.then(|| {
            std::env::var_os("XDG_DATA_HOME")
                .filter(|dir| !dir.is_empty())
                .map(|dir| std::path::PathBuf::from(dir).join("dev.slimevr.SlimeVR"))
                .or_else(|| {
                    std::env::var_os("HOME")
                        .filter(|dir| !dir.is_empty())
                        .map(|home| {
                            std::path::PathBuf::from(home).join(".local/share/dev.slimevr.SlimeVR")
                        })
                })
        });
        pv_dir
            .flatten()
            .or_else(|| {
                std::env::var_os("XDG_RUNTIME_DIR")
                    .filter(|dir| !dir.is_empty())
                    .map(std::path::PathBuf::from)
            })
            .unwrap_or_else(|| {
                let _ = config_dir;
                std::env::temp_dir()
            })
    };
    #[cfg(all(not(windows), not(target_os = "linux")))]
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| config_dir.to_owned(), std::path::PathBuf::from);
    directory.join(slimevr_protocol::DESKTOP_IPC_SOCKET_NAME)
}

fn sync_keep_output_marker(socket_path: &std::path::Path, keep_output: bool) {
    let marker = socket_path.with_extension("keep_output");
    if keep_output {
        let _ = std::fs::write(&marker, b"1");
    } else {
        let _ = std::fs::remove_file(&marker);
    }
}

pub(crate) fn run_desktop_ipc<S: Read + Write>(
    socket_path: &std::path::Path,
    control: &Control,
    engine: &EngineHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<crate::solarxr_rpc::DriverRegistry>,
    mut accept: impl FnMut() -> io::Result<S>,
    mut wait: impl FnMut(&[&S], &[bool], Option<Duration>) -> io::Result<()>,
) -> io::Result<()> {
    use slimevr_protocol::ipc::{self, FrameDecoder};

    let mut clients: Vec<DesktopIpcClient<S>> = Vec::new();
    let mut active_names: Vec<String> = Vec::new();
    let mut want_write: Vec<bool> = Vec::new();
    let mut scratch = [0; 8192];
    let mut last_keep_output: Option<bool> = None;
    while !control.is_stopping() {
        let keep_output = engine
            .persistent_snapshot()
            .settings()
            .driver_keep_output_on_exit();
        if last_keep_output != Some(keep_output) {
            sync_keep_output_marker(socket_path, keep_output);
            last_keep_output = Some(keep_output);
        }
        loop {
            match accept() {
                Ok(stream) => {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client connected");
                    let mut driver = crate::solarxr_rpc::DriverPeer::with_registry(
                        driver_ingress.clone(),
                        Arc::clone(&driver_registry),
                    );
                    let mut output = Vec::new();
                    let enabled = engine.persistent_snapshot().settings().driver_enabled();
                    let announce = driver.sync_enabled(enabled);
                    if !announce.is_empty() {
                        let _ = ipc::encode(&announce, &mut output);
                    }
                    clients.push(DesktopIpcClient {
                        stream,
                        decoder: FrameDecoder::new(),
                        session: crate::solarxr_rpc::Session::default(),
                        driver,
                        output,
                        written: 0,
                    });
                }
                Err(error) if transient(&error) => break,
                Err(error) => return Err(error),
            }
        }
        let mut idx = 0;
        while idx < clients.len() {
            let keep = if clients.len() <= 1 {
                clients[idx].exchange(&mut scratch, engine, &[])
            } else {
                active_names.clear();
                active_names.extend(
                    clients
                        .iter()
                        .enumerate()
                        .filter(|&(other_idx, _)| other_idx != idx)
                        .filter_map(|(_, other)| other.driver.driver_name().map(str::to_owned)),
                );
                clients[idx].exchange(&mut scratch, engine, &active_names)
            };
            if keep {
                idx += 1;
            } else {
                let removed = clients.remove(idx);
                if let Some(driver_name) = removed.driver.driver_name() {
                    control.logs().info(
                        "desktop-ipc",
                        format!("Desktop IPC client disconnected ({driver_name})"),
                    );
                    if driver_name == "SteamVR" {
                        control.wake_observer();
                    }
                } else {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client disconnected");
                }
            }
        }
        if control.is_stopping() {
            break;
        }
        let now = Instant::now();
        let has_driver = clients
            .iter()
            .any(|client| client.driver.driver_name().is_some());
        let has_routing_sub = clients
            .iter()
            .any(|client| client.session.has_routing_subscription());
        let next_session_wait = clients
            .iter()
            .filter_map(|client| client.session.next_feed_wait(now))
            .min();
        want_write.clear();
        want_write.extend(
            clients
                .iter()
                .map(|client| client.written < client.output.len()),
        );
        let has_pending_write = want_write.iter().any(|&pending| pending);
        let base_timeout = if has_driver || has_pending_write {
            IPC_POLL
        } else if has_routing_sub {
            Duration::from_millis(25)
        } else {
            IPC_IDLE_POLL
        };
        let timeout = next_session_wait.map_or(base_timeout, |wait| {
            wait.min(base_timeout).max(Duration::from_millis(1))
        });
        let streams: Vec<&S> = clients.iter().map(|client| &client.stream).collect();
        wait(&streams, &want_write, Some(timeout))?;
    }
    Ok(())
}

struct DesktopIpcClient<S> {
    stream: S,
    decoder: slimevr_protocol::ipc::FrameDecoder,
    session: crate::solarxr_rpc::Session,
    driver: crate::solarxr_rpc::DriverPeer,
    output: Vec<u8>,
    written: usize,
}

impl<S: Read + Write> DesktopIpcClient<S> {
    fn exchange(
        &mut self,
        scratch: &mut [u8],
        engine: &EngineHandle,
        other_drivers: &[String],
    ) -> bool {
        use slimevr_protocol::ipc;

        if self.written == self.output.len() {
            self.output.clear();
            self.written = 0;
            match self.stream.read(scratch) {
                Ok(0) => return false,
                Ok(count) => {
                    let mut output_error = false;
                    if self
                        .decoder
                        .push(&scratch[..count], |payload| {
                            let driver_reply =
                                self.driver.handle_incoming(payload, engine, |name| {
                                    other_drivers.iter().any(|other| other == name)
                                });
                            if !driver_reply.is_empty()
                                && ipc::encode(&driver_reply, &mut self.output).is_err()
                            {
                                output_error = true;
                            }
                            let driver_connected = self.driver.driver_name().is_some()
                                || engine.calibration_status().driver_connected;
                            let response = self.session.handle_bundle_with_driver(
                                payload,
                                engine,
                                driver_connected,
                            );
                            if !response.is_empty()
                                && ipc::encode(&response, &mut self.output).is_err()
                            {
                                output_error = true;
                            }
                        })
                        .is_err()
                        || output_error
                    {
                        return false;
                    }
                }
                Err(error) if transient(&error) => {}
                Err(_) => return false,
            }
            let outgoing = self.driver.poll_outgoing(engine);
            if !outgoing.is_empty() && ipc::encode(&outgoing, &mut self.output).is_err() {
                return false;
            }
            let driver_connected =
                self.driver.driver_name().is_some() || engine.calibration_status().driver_connected;
            let due = self
                .session
                .poll_due_with_driver(engine, driver_connected, Instant::now());
            if !due.is_empty() && ipc::encode(&due, &mut self.output).is_err() {
                return false;
            }
        }
        if self.written == self.output.len() {
            return true;
        }
        match self.stream.write(&self.output[self.written..]) {
            Ok(0) => false,
            Ok(count) => {
                self.written += count;
                true
            }
            Err(error) => transient(&error),
        }
    }
}

#[cfg(unix)]
mod desktop_ipc {
    use std::fs;
    use std::io;
    use std::os::raw::{c_int, c_short, c_ulong};
    use std::os::unix::fs::FileTypeExt;
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::{desktop_ipc_socket_path, run_desktop_ipc};
    use crate::runtime::Control;
    use crate::{EngineHandle, IngressPort};

    const POLLIN: c_short = 0x0001;
    const POLLOUT: c_short = 0x0004;

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: c_short,
        revents: c_short,
    }

    #[allow(
        unsafe_code,
        reason = "Unix poll(2) FFI declaration for non-blocking desktop IPC"
    )]
    unsafe extern "C" {
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    }

    #[allow(
        unsafe_code,
        reason = "Unix poll(2) wait over live listener and client descriptors"
    )]
    fn wait_ready(
        listener: &UnixListener,
        clients: &[&UnixStream],
        want_write: &[bool],
        timeout: Option<Duration>,
    ) -> io::Result<()> {
        let mut fds = Vec::with_capacity(1 + clients.len());
        fds.push(PollFd {
            fd: listener.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        });
        for (client, &write) in clients.iter().zip(want_write) {
            fds.push(PollFd {
                fd: client.as_raw_fd(),
                events: if write { POLLIN | POLLOUT } else { POLLIN },
                revents: 0,
            });
        }
        let timeout_ms = match timeout {
            None => -1,
            Some(duration) if duration.is_zero() => 0,
            Some(duration) => duration.as_millis().clamp(1, c_int::MAX as u128) as c_int,
        };
        let nfds = c_ulong::try_from(fds.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many IPC clients"))?;
        // SAFETY: listener and each UnixStream in clients own live file descriptors for the
        // duration of this call, and fds points to nfds initialized PollFd entries.
        let rc = unsafe { poll(fds.as_mut_ptr(), nfds, timeout_ms) };
        if rc < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                return Ok(());
            }
            return Err(error);
        }
        Ok(())
    }

    struct SocketPath(PathBuf);

    impl Drop for SocketPath {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    pub(crate) struct DesktopIpc {
        listener: UnixListener,
        path: SocketPath,
    }

    impl DesktopIpc {
        pub(crate) fn bind(directory: &Path) -> io::Result<Self> {
            let path = desktop_ipc_socket_path(directory);
            let listener = match UnixListener::bind(&path) {
                Ok(listener) => listener,
                Err(error)
                    if error.kind() == io::ErrorKind::AddrInUse
                        && fs::symlink_metadata(&path)
                            .is_ok_and(|meta| meta.file_type().is_socket())
                        && UnixStream::connect(&path).is_err_and(|error| {
                            error.kind() == io::ErrorKind::ConnectionRefused
                        }) =>
                {
                    fs::remove_file(&path)?;
                    UnixListener::bind(&path)?
                }
                Err(error) => return Err(error),
            };
            let path = SocketPath(path);
            listener.set_nonblocking(true)?;
            Ok(Self { listener, path })
        }

        pub(crate) fn path(&self) -> &Path {
            &self.path.0
        }

        pub(crate) fn run(
            &self,
            control: &Control,
            engine: &EngineHandle,
            driver_ingress: IngressPort,
            driver_registry: std::sync::Arc<crate::solarxr_rpc::DriverRegistry>,
        ) -> io::Result<()> {
            run_desktop_ipc(
                self.path(),
                control,
                engine,
                driver_ingress,
                driver_registry,
                || {
                    let (stream, _) = self.listener.accept()?;
                    stream.set_nonblocking(true)?;
                    Ok(stream)
                },
                |clients, want_write, timeout| {
                    wait_ready(&self.listener, clients, want_write, timeout)
                },
            )
        }
    }
}
