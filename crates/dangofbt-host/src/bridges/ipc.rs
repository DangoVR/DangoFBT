use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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
const INITIAL_ANNOUNCE_DELAY: Duration = Duration::from_millis(15);
const MAX_QUEUED_OUTPUT: usize = dangofbt_protocol::ipc::DESKTOP_IPC_MAX_FRAME_BYTES * 2;
const MAX_READS_PER_EXCHANGE: usize = 16;
const WRITE_FAILED_DRAIN_TIMEOUT: Duration = Duration::from_millis(250);

#[derive(Debug)]
pub(crate) struct DesktopIpcWaker {
    socket: UdpSocket,
    active: AtomicBool,
    pending: AtomicBool,
}

impl DesktopIpcWaker {
    pub(crate) fn new() -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        socket.connect(socket.local_addr()?)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            active: AtomicBool::new(false),
            pending: AtomicBool::new(false),
        })
    }

    pub(crate) fn set_active(&self, active: bool) {
        self.active.store(active, Ordering::Relaxed);
    }

    pub(crate) fn wake_for_pose(&self) {
        if self.active.load(Ordering::Relaxed) {
            self.wake_force();
        }
    }

    pub(crate) fn wake_force(&self) {
        if !self.pending.swap(true, Ordering::AcqRel) {
            let _ = self.socket.send(&[1]);
        }
    }

    pub(crate) fn drain_and_rearm(&self) {
        let mut buf = [0; 1];
        while self.socket.recv(&mut buf).is_ok() {}
        self.pending.store(false, Ordering::SeqCst);
    }

    #[cfg(unix)]
    pub(crate) fn raw_fd(&self) -> std::os::fd::RawFd {
        use std::os::fd::AsRawFd;
        self.socket.as_raw_fd()
    }

    #[cfg(windows)]
    pub(crate) fn raw_socket(&self) -> usize {
        use std::os::windows::io::AsRawSocket;
        self.socket.as_raw_socket() as usize
    }
}

struct DesktopIpcActiveGuard<'a>(&'a Control);

impl Drop for DesktopIpcActiveGuard<'_> {
    fn drop(&mut self) {
        self.0.set_desktop_ipc_driver_active(false);
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PollInterest {
    pub(crate) read: bool,
    pub(crate) write: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExchangeAction {
    Keep,
    CloseGraceful,
    CloseError,
}

fn desktop_ipc_socket_dir(config_dir: &std::path::Path) -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("DANGOFBT_SOCKET_DIR")
        .filter(|dir| !dir.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_SOCKET_DIR").filter(|dir| !dir.is_empty()))
    {
        return std::path::PathBuf::from(dir);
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
    directory
}

/// Resolves the primary desktop IPC socket path (`DangoFBTRpc`).
pub fn desktop_ipc_socket_path(config_dir: &std::path::Path) -> std::path::PathBuf {
    desktop_ipc_socket_dir(config_dir).join(dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME)
}

/// Resolves the legacy SlimeVR-compatible desktop IPC socket path (`SlimeVRRpc`).
pub fn desktop_ipc_compat_socket_path(config_dir: &std::path::Path) -> std::path::PathBuf {
    desktop_ipc_socket_dir(config_dir).join(dangofbt_protocol::SLIMEVR_COMPAT_IPC_SOCKET_NAME)
}

pub(crate) fn is_ipc_compat_disabled() -> bool {
    std::env::var_os("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT").is_some_and(|val| !val.is_empty())
}

#[cfg(any(windows, target_os = "linux"))]
pub(crate) fn has_explicit_socket_dir_env() -> bool {
    std::env::var_os("DANGOFBT_SOCKET_DIR").is_some_and(|dir| !dir.is_empty())
        || std::env::var_os("SLIMEVR_SOCKET_DIR").is_some_and(|dir| !dir.is_empty())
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
    socket_paths: &[&std::path::Path],
    control: &Control,
    engine: &EngineHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<crate::solarxr_rpc::DriverRegistry>,
    mut accept: impl FnMut() -> io::Result<S>,
    mut wait: impl FnMut(&[&S], &[PollInterest], Option<Duration>) -> io::Result<()>,
) -> io::Result<()> {
    use dangofbt_protocol::ipc::FrameDecoder;

    let _active_guard = DesktopIpcActiveGuard(control);

    let mut clients: Vec<DesktopIpcClient<S>> = Vec::new();
    let mut active_names: Vec<String> = Vec::new();
    let mut interests: Vec<PollInterest> = Vec::new();
    let mut detached_reset: Option<crate::solarxr_rpc::PendingReset> = None;
    let mut scratch = [0; 8192];
    let mut last_keep_output: Option<bool> = None;
    let mut driver_active = false;
    while !control.is_stopping() {
        control.drain_desktop_ipc_wake();
        let keep_output = engine
            .persistent_snapshot()
            .settings()
            .driver_keep_output_on_exit();
        if last_keep_output != Some(keep_output) {
            for path in socket_paths {
                sync_keep_output_marker(path, keep_output);
            }
            last_keep_output = Some(keep_output);
        }
        loop {
            match accept() {
                Ok(stream) => {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client connected");
                    let driver = crate::solarxr_rpc::DriverPeer::with_registry_and_extensions(
                        driver_ingress.clone(),
                        Arc::clone(&driver_registry),
                        true,
                    );
                    clients.push(DesktopIpcClient {
                        stream,
                        decoder: FrameDecoder::new(),
                        session: crate::solarxr_rpc::Session::default(),
                        driver,
                        output: Vec::new(),
                        written: 0,
                        read_eof: false,
                        write_failed_at: None,
                        initial_announce_at: Some(Instant::now() + INITIAL_ANNOUNCE_DELAY),
                    });
                }
                Err(error) if transient(&error) => break,
                Err(error) => return Err(error),
            }
        }
        let mut idx = 0;
        while idx < clients.len() {
            let action = if clients.len() <= 1 {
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
            if clients[idx].session.take_reset_activity() {
                detached_reset = None;
            }
            if action == ExchangeAction::Keep {
                idx += 1;
            } else {
                let mut removed = clients.remove(idx);
                if action == ExchangeAction::CloseGraceful
                    && let Some(pending) = removed.session.take_pending_reset()
                {
                    detached_reset = Some(pending);
                }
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
        if detached_reset
            .as_ref()
            .is_some_and(|pending| now >= pending.due_at())
            && let Some(pending) = detached_reset.take()
        {
            pending.execute(engine);
        }
        let has_driver = clients
            .iter()
            .any(|client| client.driver.driver_name().is_some());
        if has_driver != driver_active {
            control.set_desktop_ipc_driver_active(has_driver);
            driver_active = has_driver;
            // Recheck poses published before the first driver became active.
            if has_driver {
                continue;
            }
        }
        let has_routing_sub = clients
            .iter()
            .any(|client| client.session.has_routing_subscription());
        let next_session_wait = clients
            .iter()
            .filter_map(|client| {
                let feed_wait = client
                    .write_failed_at
                    .is_none()
                    .then(|| client.session.next_feed_wait(now))
                    .flatten();
                let drain_wait = client.write_failed_at.map(|failed_at| {
                    WRITE_FAILED_DRAIN_TIMEOUT
                        .saturating_sub(now.saturating_duration_since(failed_at))
                });
                let announce_wait = client
                    .initial_announce_at
                    .map(|at| at.saturating_duration_since(now));
                [feed_wait, drain_wait, announce_wait]
                    .into_iter()
                    .flatten()
                    .min()
            })
            .chain(
                detached_reset
                    .as_ref()
                    .map(|pending| pending.due_at().saturating_duration_since(now)),
            )
            .min();
        interests.clear();
        interests.extend(clients.iter().map(DesktopIpcClient::poll_interest));
        let has_pending_write = interests.iter().any(|interest| interest.write);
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
        wait(&streams, &interests, Some(timeout))?;
    }
    Ok(())
}

struct DesktopIpcClient<S> {
    stream: S,
    decoder: dangofbt_protocol::ipc::FrameDecoder,
    session: crate::solarxr_rpc::Session,
    driver: crate::solarxr_rpc::DriverPeer,
    output: Vec<u8>,
    written: usize,
    read_eof: bool,
    write_failed_at: Option<Instant>,
    initial_announce_at: Option<Instant>,
}

impl<S> DesktopIpcClient<S> {
    fn pending_output(&self) -> usize {
        self.output.len().saturating_sub(self.written)
    }

    fn mark_write_failed(&mut self, now: Instant) {
        self.write_failed_at.get_or_insert(now);
        self.output.clear();
        self.written = 0;
    }

    fn poll_interest(&self) -> PollInterest {
        PollInterest {
            read: !self.read_eof
                && (self.write_failed_at.is_some() || self.pending_output() < MAX_QUEUED_OUTPUT),
            write: self.write_failed_at.is_none() && self.written < self.output.len(),
        }
    }
}

impl<S: Read + Write> DesktopIpcClient<S> {
    fn exchange(
        &mut self,
        scratch: &mut [u8],
        engine: &EngineHandle,
        other_drivers: &[String],
    ) -> ExchangeAction {
        use dangofbt_protocol::ipc;

        let now = Instant::now();
        if self.written == self.output.len() {
            self.output.clear();
            self.written = 0;
        } else if self.written > 0 && self.written.saturating_mul(2) >= self.output.len() {
            self.output.drain(..self.written);
            self.written = 0;
        }

        // Read and dispatch incoming frames before writing outbound data so a short-lived client
        // that writes a request and closes immediately is never dropped on a write error before
        // its request is read.
        if !self.read_eof {
            let mut reads = 0;
            while reads < MAX_READS_PER_EXCHANGE
                && (self.write_failed_at.is_some() || self.pending_output() < MAX_QUEUED_OUTPUT)
            {
                reads += 1;
                match self.stream.read(scratch) {
                    Ok(0) => {
                        self.read_eof = true;
                        break;
                    }
                    Ok(count) => {
                        let mut output_error = false;
                        let write_open = self.write_failed_at.is_none();
                        if self
                            .decoder
                            .push(&scratch[..count], |payload| {
                                let driver_reply =
                                    self.driver.handle_incoming(payload, engine, |name| {
                                        other_drivers.iter().any(|other| other == name)
                                    });
                                if write_open
                                    && !driver_reply.is_empty()
                                    && ipc::encode(&driver_reply, &mut self.output).is_err()
                                {
                                    output_error = true;
                                }
                                let driver_connected = self.driver.driver_name().is_some()
                                    || engine.calibration_status().driver_connected;
                                self.session.set_allow_fallback_settings(
                                    self.driver.exposes_fallback_settings(),
                                );
                                let response = self.session.handle_bundle_with_driver(
                                    payload,
                                    engine,
                                    driver_connected,
                                );
                                if write_open
                                    && !response.is_empty()
                                    && ipc::encode(&response, &mut self.output).is_err()
                                {
                                    output_error = true;
                                }
                            })
                            .is_err()
                            || output_error
                        {
                            return ExchangeAction::CloseError;
                        }
                    }
                    Err(error) if transient(&error) => break,
                    Err(_) => {
                        self.read_eof = true;
                        self.mark_write_failed(now);
                        break;
                    }
                }
            }
        }

        let announce_ready = self.initial_announce_at.is_none_or(|at| now >= at);
        if announce_ready {
            self.initial_announce_at = None;
        }
        if announce_ready
            && !self.read_eof
            && self.write_failed_at.is_none()
            && self.written == self.output.len()
        {
            let outgoing = self.driver.poll_outgoing(engine);
            if !outgoing.is_empty() && ipc::encode(&outgoing, &mut self.output).is_err() {
                return ExchangeAction::CloseError;
            }
            let driver_connected =
                self.driver.driver_name().is_some() || engine.calibration_status().driver_connected;
            self.session
                .set_allow_fallback_settings(self.driver.exposes_fallback_settings());
            let due = self
                .session
                .poll_due_with_driver(engine, driver_connected, now);
            if !due.is_empty() && ipc::encode(&due, &mut self.output).is_err() {
                return ExchangeAction::CloseError;
            }
        }

        if self.write_failed_at.is_none() && self.written < self.output.len() {
            match self.stream.write(&self.output[self.written..]) {
                Ok(0) => self.mark_write_failed(now),
                Ok(count) => {
                    self.written += count;
                    if self.written == self.output.len() {
                        self.output.clear();
                        self.written = 0;
                    }
                }
                Err(error) if transient(&error) => {}
                Err(_) => self.mark_write_failed(now),
            }
        }

        if self.read_eof && (self.write_failed_at.is_some() || self.written == self.output.len()) {
            return ExchangeAction::CloseGraceful;
        }
        if let Some(failed_at) = self.write_failed_at
            && now.saturating_duration_since(failed_at) >= WRITE_FAILED_DRAIN_TIMEOUT
        {
            return ExchangeAction::CloseGraceful;
        }
        ExchangeAction::Keep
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

    use super::{
        PollInterest, desktop_ipc_compat_socket_path, desktop_ipc_socket_path,
        is_ipc_compat_disabled, run_desktop_ipc,
    };
    use crate::runtime::Control;
    use crate::udp_server::transient;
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
        listeners: &[&UnixListener],
        clients: &[&UnixStream],
        interests: &[PollInterest],
        wake_fd: Option<std::os::fd::RawFd>,
        timeout: Option<Duration>,
    ) -> io::Result<()> {
        let mut fds =
            Vec::with_capacity(listeners.len() + clients.len() + usize::from(wake_fd.is_some()));
        for listener in listeners {
            fds.push(PollFd {
                fd: listener.as_raw_fd(),
                events: POLLIN,
                revents: 0,
            });
        }
        if let Some(fd) = wake_fd {
            fds.push(PollFd {
                fd,
                events: POLLIN,
                revents: 0,
            });
        }
        for (client, interest) in clients.iter().zip(interests) {
            let mut events = 0;
            if interest.read {
                events |= POLLIN;
            }
            if interest.write {
                events |= POLLOUT;
            }
            fds.push(PollFd {
                fd: client.as_raw_fd(),
                events,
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
        // SAFETY: all descriptors remain live during poll, and fds has nfds initialized entries.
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

    struct BoundUnixListener {
        listener: UnixListener,
        path: SocketPath,
    }

    fn bind_unix_listener(path: PathBuf) -> io::Result<BoundUnixListener> {
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(error)
                if error.kind() == io::ErrorKind::AddrInUse
                    && fs::symlink_metadata(&path)
                        .is_ok_and(|meta| meta.file_type().is_socket())
                    && UnixStream::connect(&path)
                        .is_err_and(|error| error.kind() == io::ErrorKind::ConnectionRefused) =>
            {
                fs::remove_file(&path)?;
                UnixListener::bind(&path)?
            }
            Err(error) => return Err(error),
        };
        let path = SocketPath(path);
        listener.set_nonblocking(true)?;
        Ok(BoundUnixListener { listener, path })
    }

    pub(crate) struct DesktopIpc {
        primary: BoundUnixListener,
        compat: Option<BoundUnixListener>,
        compat_error: Option<String>,
        #[cfg(target_os = "linux")]
        abstract_listener: Option<io::Result<UnixListener>>,
    }

    impl DesktopIpc {
        pub(crate) fn bind(directory: &Path) -> io::Result<Self> {
            let primary_path = desktop_ipc_socket_path(directory);
            let compat_path = desktop_ipc_compat_socket_path(directory);
            Self::bind_paths(
                primary_path,
                (!is_ipc_compat_disabled()).then_some(compat_path),
                #[cfg(target_os = "linux")]
                if super::has_explicit_socket_dir_env() {
                    None
                } else {
                    dangofbt_protocol::ipc::abstract_socket_addr(
                        rustix::process::geteuid().as_raw(),
                    )
                    .ok()
                },
            )
        }

        pub(crate) fn bind_paths(
            primary_path: PathBuf,
            compat_path: Option<PathBuf>,
            #[cfg(target_os = "linux")] abstract_addr: Option<std::os::unix::net::SocketAddr>,
        ) -> io::Result<Self> {
            let primary = bind_unix_listener(primary_path)?;
            let (compat, compat_error) = match compat_path {
                Some(path) if path != primary.path.0 => match bind_unix_listener(path) {
                    Ok(bound) => (Some(bound), None),
                    Err(error) => (None, Some(error.to_string())),
                },
                _ => (None, None),
            };
            Ok(Self {
                primary,
                compat,
                compat_error,
                #[cfg(target_os = "linux")]
                abstract_listener: abstract_addr.map(|addr| {
                    let listener = UnixListener::bind_addr(&addr)?;
                    listener.set_nonblocking(true)?;
                    Ok(listener)
                }),
            })
        }

        pub(crate) fn path(&self) -> &Path {
            &self.primary.path.0
        }

        pub(crate) fn compat_path(&self) -> Option<&Path> {
            self.compat.as_ref().map(|bound| bound.path.0.as_path())
        }

        pub(crate) fn compat_error(&self) -> Option<&str> {
            self.compat_error.as_deref()
        }

        fn accept(&self) -> io::Result<UnixStream> {
            match self.primary.listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(true)?;
                    return Ok(stream);
                }
                Err(error) if !transient(&error) => return Err(error),
                Err(_) => {}
            }
            if let Some(compat) = &self.compat
                && let Ok((stream, _)) = compat.listener.accept()
            {
                stream.set_nonblocking(true)?;
                return Ok(stream);
            }
            #[cfg(target_os = "linux")]
            if let Some(Ok(listener)) = &self.abstract_listener {
                while let Ok((stream, _)) = listener.accept() {
                    // Abstract sockets have no filesystem permissions.
                    if rustix::net::sockopt::socket_peercred(&stream)
                        .is_ok_and(|cred| cred.uid == rustix::process::geteuid())
                    {
                        stream.set_nonblocking(true)?;
                        return Ok(stream);
                    }
                }
            }
            Err(io::ErrorKind::WouldBlock.into())
        }

        pub(crate) fn run(
            &self,
            control: &Control,
            engine: &EngineHandle,
            driver_ingress: IngressPort,
            driver_registry: std::sync::Arc<crate::solarxr_rpc::DriverRegistry>,
        ) -> io::Result<()> {
            let mut socket_paths = Vec::with_capacity(2);
            socket_paths.push(self.primary.path.0.as_path());
            let mut listeners = Vec::with_capacity(3);
            listeners.push(&self.primary.listener);
            #[cfg(target_os = "linux")]
            if let Some(result) = &self.abstract_listener {
                match result {
                    Ok(listener) => listeners.push(listener),
                    Err(err) => control.logs().info(
                        "desktop-ipc",
                        format!("Abstract socket unavailable ({err}); using file sockets"),
                    ),
                }
            }
            if let Some(compat) = &self.compat {
                socket_paths.push(compat.path.0.as_path());
                listeners.push(&compat.listener);
            }
            run_desktop_ipc(
                &socket_paths,
                control,
                engine,
                driver_ingress,
                driver_registry,
                || self.accept(),
                |clients, interests, timeout| {
                    wait_ready(
                        &listeners,
                        clients,
                        interests,
                        control.desktop_ipc_wake_fd(),
                        timeout,
                    )
                },
            )
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::bridges::DesktopIpcWaker;
        use std::sync::mpsc;
        use std::time::{SystemTime, UNIX_EPOCH};

        #[cfg(target_os = "linux")]
        #[test]
        fn abstract_ipc_accepts_data_and_a_name_conflict_preserves_file_sockets() {
            use std::io::{Read, Write};
            use std::os::linux::net::SocketAddrExt;
            use std::os::unix::net::SocketAddr;

            let dir = std::env::temp_dir().join(format!("dango-ipc-{}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            let addr =
                SocketAddr::from_abstract_name(format!("dango-host-test-{}", std::process::id()))
                    .unwrap();
            let ipc =
                DesktopIpc::bind_paths(dir.join("primary"), None, Some(addr.clone())).unwrap();
            let mut client = UnixStream::connect_addr(&addr).unwrap();
            client.write_all(b"\x07\0\0\0abc").unwrap();
            let mut stream = ipc.accept().unwrap();
            let mut data = [0; 7];
            stream.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"\x07\0\0\0abc");

            let files =
                DesktopIpc::bind_paths(dir.join("other"), Some(dir.join("compat")), Some(addr))
                    .unwrap();
            assert!(matches!(files.abstract_listener, Some(Err(_))));
            for path in [files.path(), files.compat_path().unwrap()] {
                let mut client = UnixStream::connect(path).unwrap();
                client.write_all(b"file").unwrap();
                files.accept().unwrap().read_exact(&mut data[..4]).unwrap();
                assert_eq!(&data[..4], b"file");
            }
            drop(files);
            drop(ipc);
            fs::remove_dir(dir).unwrap();
        }

        #[test]
        fn pose_wakes_a_blocked_ipc_poll() {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = SocketPath(
                std::env::temp_dir().join(format!("svr-ipc-wake-{}-{nanos}", std::process::id())),
            );
            let listener = UnixListener::bind(&path.0).unwrap();
            let waker = DesktopIpcWaker::new().unwrap();
            waker.set_active(true);
            std::thread::scope(|scope| {
                let (ready_tx, ready_rx) = mpsc::channel();
                let (done_tx, done_rx) = mpsc::channel();
                let listener = &listener;
                let poll_waker = &waker;
                scope.spawn(move || {
                    ready_tx.send(()).unwrap();
                    let result = wait_ready(
                        &[listener],
                        &[],
                        &[],
                        Some(poll_waker.raw_fd()),
                        Some(Duration::from_secs(5)),
                    );
                    let _ = done_tx.send(result);
                });
                ready_rx.recv().unwrap();
                waker.wake_for_pose();
                done_rx
                    .recv_timeout(Duration::from_secs(2))
                    .expect("pose should wake IPC before its poll timeout")
                    .unwrap();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_protocol::ipc;
    use dangofbt_protocol::solarxr::{self, ResetType};
    use dangofbt_state::ResetFeedbackKind;
    use std::collections::VecDeque;
    use std::time::SystemTime;

    struct ScriptedStream {
        reads: VecDeque<io::Result<Vec<u8>>>,
        writes: VecDeque<io::Result<usize>>,
        written_bytes: Vec<u8>,
    }

    impl Read for ScriptedStream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            match self.reads.pop_front() {
                Some(Ok(chunk)) => {
                    let len = chunk.len().min(buf.len());
                    buf[..len].copy_from_slice(&chunk[..len]);
                    if len < chunk.len() {
                        self.reads.push_front(Ok(chunk[len..].to_vec()));
                    }
                    Ok(len)
                }
                Some(Err(err)) => Err(err),
                None => Ok(0),
            }
        }
    }

    impl Write for ScriptedStream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            match self.writes.pop_front() {
                Some(Ok(count)) => {
                    let count = count.min(buf.len());
                    self.written_bytes.extend_from_slice(&buf[..count]);
                    Ok(count)
                }
                Some(Err(err)) => Err(err),
                None => {
                    self.written_bytes.extend_from_slice(buf);
                    Ok(buf.len())
                }
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn test_server(tag: &str) -> (std::path::PathBuf, crate::RunningServer) {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "dangofbt_ipc_unit_{tag}_{}_{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let options = crate::HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        };
        let server = crate::RunningServer::start(options).unwrap();
        (dir, server)
    }

    #[test]
    fn pose_wakes_coalesce_until_rearmed_and_stop_wakes_when_inactive() {
        let waker = DesktopIpcWaker::new().unwrap();
        let mut buf = [0; 1];
        // A nonblocking loopback send can complete before the datagram arrives.
        let expect_wake = || {
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match waker.socket.recv(&mut [0; 1]) {
                    Ok(1) => break,
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    result => panic!("expected one wake byte, got {result:?}"),
                }
            }
        };
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        waker.set_active(true);
        waker.wake_for_pose();
        waker.wake_for_pose();
        expect_wake();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        waker.drain_and_rearm();
        waker.wake_for_pose();
        expect_wake();
        waker.drain_and_rearm();
        waker.set_active(false);
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        waker.wake_force();
        expect_wake();
    }

    #[test]
    fn write_failure_keeps_draining_pending_incoming_reset_until_eof() {
        let (dir, server) = test_server("drain_after_epipe");
        let engine = server.handle();
        let before = engine.latest_overview().last_reset.map_or(0, |r| r.seq);

        let mut reset_frame = Vec::new();
        ipc::encode(
            &solarxr::encode_reset_request(Some(1), ResetType::Full, &[], None),
            &mut reset_frame,
        )
        .unwrap();

        let mut driver = crate::solarxr_rpc::DriverPeer::with_registry(
            server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
            Arc::new(crate::solarxr_rpc::DriverRegistry::default()),
        );
        let mut initial_output = Vec::new();
        ipc::encode(&driver.sync_enabled(true), &mut initial_output).unwrap();
        assert!(!initial_output.is_empty());

        // Turn 1: read returns WouldBlock while write(HandshakeAvailable) hits BrokenPipe.
        // Turn 2: buffered ResetRequest arrives, followed by EOF.
        let mut client = DesktopIpcClient {
            stream: ScriptedStream {
                reads: VecDeque::from([
                    Err(io::Error::from(io::ErrorKind::WouldBlock)),
                    Ok(reset_frame),
                    Ok(Vec::new()),
                ]),
                writes: VecDeque::from([Err(io::Error::from(io::ErrorKind::BrokenPipe))]),
                written_bytes: Vec::new(),
            },
            decoder: ipc::FrameDecoder::new(),
            session: crate::solarxr_rpc::Session::default(),
            driver,
            output: initial_output,
            written: 0,
            read_eof: false,
            write_failed_at: None,
            initial_announce_at: None,
        };
        let mut scratch = [0u8; 8192];

        assert_eq!(
            client.exchange(&mut scratch, &engine, &[]),
            ExchangeAction::Keep
        );
        assert!(client.write_failed_at.is_some());
        assert!(client.output.is_empty());
        assert!(client.poll_interest().read);
        assert!(!client.poll_interest().write);

        assert_eq!(
            client.exchange(&mut scratch, &engine, &[]),
            ExchangeAction::CloseGraceful
        );
        let after = engine.latest_overview().last_reset.expect("reset executed");
        assert!(after.seq > before);
        assert_eq!(after.kind, ResetFeedbackKind::Full);

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn half_close_flushes_reply_before_closing_and_half_open_write_failure_expires() {
        let (dir, server) = test_server("half_close");
        let engine = server.handle();

        // 1. Client sends a Heartbeat then half-closes its write side (EOF).
        // Server must flush the pending Heartbeat response across a transient WouldBlock.
        let mut req_frame = Vec::new();
        ipc::encode(
            &solarxr::encode_bone_routing_request(Some(7)),
            &mut req_frame,
        )
        .unwrap();
        let mut client = DesktopIpcClient {
            stream: ScriptedStream {
                reads: VecDeque::from([Ok(req_frame), Ok(Vec::new())]),
                writes: VecDeque::from([Err(io::Error::from(io::ErrorKind::WouldBlock))]),
                written_bytes: Vec::new(),
            },
            decoder: ipc::FrameDecoder::new(),
            session: crate::solarxr_rpc::Session::default(),
            driver: crate::solarxr_rpc::DriverPeer::with_registry(
                server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
                Arc::new(crate::solarxr_rpc::DriverRegistry::default()),
            ),
            output: Vec::new(),
            written: 0,
            read_eof: false,
            write_failed_at: None,
            initial_announce_at: None,
        };
        let mut scratch = [0u8; 8192];

        assert_eq!(
            client.exchange(&mut scratch, &engine, &[]),
            ExchangeAction::Keep
        );
        assert!(client.read_eof);
        assert!(!client.poll_interest().read);
        assert!(client.poll_interest().write);

        assert_eq!(
            client.exchange(&mut scratch, &engine, &[]),
            ExchangeAction::CloseGraceful
        );
        assert!(
            !client.stream.written_bytes.is_empty(),
            "half-closed client must receive its reply before disconnect"
        );

        // 2. Peer whose write side broke but read side never sends EOF must expire cleanly.
        let mut zombie = DesktopIpcClient {
            stream: ScriptedStream {
                reads: VecDeque::from([Err(io::Error::from(io::ErrorKind::WouldBlock))]),
                writes: VecDeque::new(),
                written_bytes: Vec::new(),
            },
            decoder: ipc::FrameDecoder::new(),
            session: crate::solarxr_rpc::Session::default(),
            driver: crate::solarxr_rpc::DriverPeer::with_registry(
                server.mint_ingress(dangofbt_domain::TransportOrigin::Driver),
                Arc::new(crate::solarxr_rpc::DriverRegistry::default()),
            ),
            output: Vec::new(),
            written: 0,
            read_eof: false,
            write_failed_at: Some(Instant::now() - WRITE_FAILED_DRAIN_TIMEOUT),
            initial_announce_at: None,
        };
        assert_eq!(
            zombie.exchange(&mut scratch, &engine, &[]),
            ExchangeAction::CloseGraceful
        );

        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
