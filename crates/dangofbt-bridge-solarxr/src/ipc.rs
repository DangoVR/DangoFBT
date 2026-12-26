//! Desktop Unix-domain and Windows `AF_UNIX` IPC server and [`DesktopIpcBridge`] worker.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_domain::TransportOrigin;
use dangofbt_host_core::{
    Control, CoreHandle, EgressBridge, EgressContext, HostResult, IngressPort, transient,
};

use crate::ipc_hid::HidTapLink;
use crate::solarxr_rpc::{DriverPeer, DriverRegistry, PendingReset, Session};

#[cfg(windows)]
pub use crate::windows_ipc::DesktopIpc;
#[cfg(unix)]
pub use desktop_ipc::DesktopIpc;

const IPC_POLL: Duration = Duration::from_millis(4);
const IPC_IDLE_POLL: Duration = Duration::from_millis(50);
const INITIAL_ANNOUNCE_DELAY: Duration = Duration::from_millis(15);
const MAX_QUEUED_OUTPUT: usize = dangofbt_protocol::ipc::DESKTOP_IPC_MAX_FRAME_BYTES * 2;
const MAX_READS_PER_EXCHANGE: usize = 16;

/// Drain timeout after a peer write fails before closing a half-open IPC stream.
#[doc(hidden)]
pub const WRITE_FAILED_DRAIN_TIMEOUT: Duration = Duration::from_millis(250);
/// Maximum time a half-closed client stays open waiting for deferred `SEND` outcomes.
const HALF_CLOSE_SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// Pre-bound desktop IPC listener implementing [`EgressBridge`].
#[derive(Debug)]
pub struct DesktopIpcBridge {
    ipc: DesktopIpc,
    driver_registry: Arc<DriverRegistry>,
}

impl DesktopIpcBridge {
    /// Wraps a pre-bound [`DesktopIpc`] listener and shared [`DriverRegistry`] as an egress bridge.
    #[must_use]
    pub fn new(ipc: DesktopIpc, driver_registry: Arc<DriverRegistry>) -> Self {
        Self {
            ipc,
            driver_registry,
        }
    }
}

impl EgressBridge for DesktopIpcBridge {
    fn name(&self) -> &'static str {
        "dangofbt-ipc"
    }

    fn spawn(
        self: Box<Self>,
        ctx: EgressContext,
    ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
        let Self {
            ipc,
            driver_registry,
        } = *self;
        let control = Arc::clone(ctx.control());
        let core = ctx.core();
        let driver_ingress = ctx.mint_ingress(TransportOrigin::Driver);
        let worker = thread::Builder::new()
            .name("dangofbt-ipc".into())
            .spawn(move || {
                ipc.run(&control, &core, driver_ingress, driver_registry)
                    .map_err(Into::into)
            })?;
        Ok(Some(worker))
    }
}

struct DesktopIpcActiveGuard<'a>(&'a Control);

impl Drop for DesktopIpcActiveGuard<'_> {
    fn drop(&mut self) {
        self.0.set_desktop_ipc_driver_active(false);
    }
}

/// Per-client poll readiness flags shared between the IPC event loop and platform pollers.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PollInterest {
    pub read: bool,
    pub write: bool,
}

impl PollInterest {
    pub(crate) fn retain_ready(&mut self, events: i16, input: i16, output: i16) {
        // Errors and hangups must reach read/write for EOF and half-close handling.
        let exceptional = events & !(input | output) != 0;
        self.read &= exceptional || events & input != 0;
        self.write &= exceptional || events & output != 0;
    }
}

/// Outcome returned after one non-blocking read/write exchange with an IPC client.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeAction {
    Keep,
    CloseGraceful,
    CloseError,
}

#[cfg(target_os = "linux")]
const LINUX_PRESSURE_VESSEL_DATA_DIR: &str = "dev.dangovr.DangoFBT";

#[cfg(target_os = "linux")]
fn is_pressure_vessel_runtime() -> bool {
    std::env::var_os("PRESSURE_VESSEL_RUNTIME").is_some_and(|val| !val.is_empty())
}

#[cfg(target_os = "linux")]
fn linux_desktop_ipc_socket_dir(
    pressure_vessel: bool,
    xdg_data_home: Option<PathBuf>,
    home: Option<PathBuf>,
    xdg_runtime_dir: Option<PathBuf>,
    temp_dir: PathBuf,
) -> PathBuf {
    let pv_dir = pressure_vessel.then(|| {
        xdg_data_home
            .map(|dir| dir.join(LINUX_PRESSURE_VESSEL_DATA_DIR))
            .or_else(|| {
                home.map(|home| {
                    home.join(".local/share")
                        .join(LINUX_PRESSURE_VESSEL_DATA_DIR)
                })
            })
    });
    pv_dir.flatten().or(xdg_runtime_dir).unwrap_or(temp_dir)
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
        let _ = config_dir;
        linux_desktop_ipc_socket_dir(
            is_pressure_vessel_runtime(),
            std::env::var_os("XDG_DATA_HOME")
                .filter(|dir| !dir.is_empty())
                .map(std::path::PathBuf::from),
            std::env::var_os("HOME")
                .filter(|dir| !dir.is_empty())
                .map(std::path::PathBuf::from),
            std::env::var_os("XDG_RUNTIME_DIR")
                .filter(|dir| !dir.is_empty())
                .map(std::path::PathBuf::from),
            std::env::temp_dir(),
        )
    };
    #[cfg(all(not(windows), not(target_os = "linux")))]
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| config_dir.to_owned(), std::path::PathBuf::from);
    directory
}

/// Resolves the primary desktop IPC socket path (`DangoFBTRpc`).
#[must_use]
pub fn desktop_ipc_socket_path(config_dir: &Path) -> PathBuf {
    desktop_ipc_socket_dir(config_dir).join(dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME)
}

/// Resolves the legacy SlimeVR-compatible desktop IPC socket path (`SlimeVRRpc`).
#[must_use]
pub fn desktop_ipc_compat_socket_path(config_dir: &Path) -> PathBuf {
    desktop_ipc_socket_dir(config_dir).join(dangofbt_protocol::SLIMEVR_COMPAT_IPC_SOCKET_NAME)
}

/// Returns `true` when `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT` is set to a non-empty value.
#[must_use]
pub fn is_ipc_compat_disabled() -> bool {
    std::env::var_os("DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT").is_some_and(|val| !val.is_empty())
}

/// Returns `true` when `DANGOFBT_SOCKET_DIR` or `SLIMEVR_SOCKET_DIR` explicitly overrides the socket directory.
#[must_use]
pub fn has_explicit_socket_dir_env() -> bool {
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
    socket_paths: &[&Path],
    control: &Control,
    engine: &CoreHandle,
    driver_ingress: IngressPort,
    driver_registry: Arc<DriverRegistry>,
    mut accept: impl FnMut() -> io::Result<S>,
    mut wait: impl FnMut(&[&S], &mut [PollInterest], Option<Duration>) -> io::Result<(bool, bool)>,
) -> io::Result<()> {
    let _active_guard = DesktopIpcActiveGuard(control);

    let mut clients: Vec<DesktopIpcClient<S>> = Vec::new();
    let mut active_names: Vec<String> = Vec::new();
    let mut interests: Vec<PollInterest> = Vec::new();
    let mut detached_reset: Option<PendingReset> = None;
    let mut scratch = [0; 8192];
    let mut last_keep_output: Option<bool> = None;
    let mut driver_active = false;
    let mut accept_ready = true;
    while !control.is_stopping() {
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
        while accept_ready {
            match accept() {
                Ok(stream) => {
                    control
                        .logs()
                        .info("desktop-ipc", "Desktop IPC client connected");
                    let driver = DriverPeer::with_registry_and_extensions(
                        driver_ingress.clone(),
                        Arc::clone(&driver_registry),
                        true,
                    );
                    clients.push(DesktopIpcClient::accepted(stream, driver));
                }
                Err(error) if transient(&error) => accept_ready = false,
                Err(error) => return Err(error),
            }
        }
        let mut idx = 0;
        let mut ready = interests.drain(..);
        while idx < clients.len() {
            let io = ready.next().unwrap_or_else(|| clients[idx].poll_interest());
            let action = if clients.len() <= 1 || !io.read {
                clients[idx].exchange(&mut scratch, engine, &[], io)
            } else {
                active_names.clear();
                active_names.extend(
                    clients
                        .iter()
                        .enumerate()
                        .filter(|&(other_idx, _)| other_idx != idx)
                        .filter_map(|(_, other)| other.driver.driver_name().map(str::to_owned)),
                );
                clients[idx].exchange(&mut scratch, engine, &active_names, io)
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
        drop(ready);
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
                let feed_wait = if client.can_poll_outgoing() {
                    client.session.next_feed_wait(now)
                } else {
                    None
                };
                let drain_wait = client.write_failed_at.map(|failed_at| {
                    WRITE_FAILED_DRAIN_TIMEOUT
                        .saturating_sub(now.saturating_duration_since(failed_at))
                });
                let half_close_wait = client.half_close_since.map(|since| {
                    HALF_CLOSE_SEND_TIMEOUT.saturating_sub(now.saturating_duration_since(since))
                });
                let announce_wait = client
                    .initial_announce_at
                    .map(|at| at.saturating_duration_since(now));
                [feed_wait, drain_wait, half_close_wait, announce_wait]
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
        interests.extend(clients.iter().map(DesktopIpcClient::poll_interest));
        let has_pending_write = interests.iter().any(|interest| interest.write);
        let has_more_hid_reports = clients
            .iter()
            .any(DesktopIpcClient::has_pending_hid_reports);
        let base_timeout = if has_driver || has_pending_write {
            IPC_POLL
        } else if has_routing_sub {
            Duration::from_millis(25)
        } else {
            IPC_IDLE_POLL
        };
        let timeout = if has_more_hid_reports {
            Duration::ZERO
        } else {
            next_session_wait.map_or(base_timeout, |wait| {
                wait.min(base_timeout).max(Duration::from_millis(1))
            })
        };
        let (incoming, wake) = match clients.as_slice() {
            [client] => wait(&[&client.stream], &mut interests, Some(timeout))?,
            _ => {
                let streams: Vec<&S> = clients.iter().map(|client| &client.stream).collect();
                wait(&streams, &mut interests, Some(timeout))?
            }
        };
        accept_ready = incoming;
        if wake {
            control.drain_desktop_ipc_wake();
        }
    }
    Ok(())
}

/// Framed per-connection IPC state machine exposed for host integration tests.
#[doc(hidden)]
#[derive(Debug)]
pub struct DesktopIpcClient<S> {
    stream: S,
    decoder: dangofbt_protocol::ipc::FrameDecoder,
    session: Session,
    driver: DriverPeer,
    output: Vec<u8>,
    written: usize,
    read_eof: bool,
    write_failed_at: Option<Instant>,
    half_close_since: Option<Instant>,
    initial_announce_at: Option<Instant>,
    hid: HidTapLink,
}

impl<S> DesktopIpcClient<S> {
    /// Creates a client state machine with immediate outgoing announcements for tests.
    #[doc(hidden)]
    #[must_use]
    pub fn new(stream: S, driver: DriverPeer) -> Self {
        Self {
            stream,
            decoder: dangofbt_protocol::ipc::FrameDecoder::new(),
            session: Session::default(),
            driver,
            output: Vec::new(),
            written: 0,
            read_eof: false,
            write_failed_at: None,
            half_close_since: None,
            initial_announce_at: None,
            hid: HidTapLink::new(),
        }
    }

    fn accepted(stream: S, driver: DriverPeer) -> Self {
        let mut client = Self::new(stream, driver);
        client.initial_announce_at = Some(Instant::now() + INITIAL_ANNOUNCE_DELAY);
        client
    }

    /// Replaces the queued outbound bytes for scripted stream tests.
    #[doc(hidden)]
    pub fn set_output(&mut self, output: Vec<u8>) {
        self.output = output;
        self.written = 0;
    }

    /// Sets the recorded write-failure timestamp for drain-timeout tests.
    #[doc(hidden)]
    pub fn set_write_failed_at(&mut self, failed_at: Option<Instant>) {
        self.write_failed_at = failed_at;
    }

    /// Borrows the underlying byte stream.
    #[doc(hidden)]
    #[must_use]
    pub fn stream(&self) -> &S {
        &self.stream
    }

    /// Returns the number of queued outbound bytes waiting to be written.
    #[doc(hidden)]
    #[must_use]
    pub fn pending_output(&self) -> usize {
        self.output.len().saturating_sub(self.written)
    }

    /// Returns `true` after the peer closed its write half.
    #[doc(hidden)]
    #[must_use]
    pub fn is_read_eof(&self) -> bool {
        self.read_eof
    }

    /// Returns `true` after a non-transient write error put the client into drain mode.
    #[doc(hidden)]
    #[must_use]
    pub fn has_write_failed(&self) -> bool {
        self.write_failed_at.is_some()
    }

    fn can_poll_outgoing(&self) -> bool {
        !self.read_eof && self.write_failed_at.is_none() && self.pending_output() == 0
    }

    /// Returns `true` when buffered HID reports or closing frames await the next flush turn.
    #[doc(hidden)]
    #[must_use]
    pub fn has_pending_hid_reports(&self) -> bool {
        self.can_poll_outgoing() && self.hid.has_pending_reports()
    }

    fn mark_write_failed(&mut self, now: Instant) {
        self.write_failed_at.get_or_insert(now);
        self.output.clear();
        self.written = 0;
        self.hid.forget();
    }

    /// Computes read/write poll interest for the next readiness wait.
    #[doc(hidden)]
    #[must_use]
    pub fn poll_interest(&self) -> PollInterest {
        PollInterest {
            read: !self.read_eof
                && (self.write_failed_at.is_some() || self.pending_output() < MAX_QUEUED_OUTPUT),
            write: self.write_failed_at.is_none() && self.written < self.output.len(),
        }
    }
}

impl<S: Read + Write> DesktopIpcClient<S> {
    fn write_pending(&mut self, now: Instant) {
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

    /// Performs one non-blocking read, dispatch, and outbound flush turn.
    #[doc(hidden)]
    pub fn exchange(
        &mut self,
        scratch: &mut [u8],
        engine: &CoreHandle,
        other_drivers: &[String],
        ready: PollInterest,
    ) -> ExchangeAction {
        use dangofbt_protocol::ipc;

        let now = Instant::now();
        let can_write = ready.write || self.pending_output() == 0;
        self.hid.refresh(engine);
        if self.written > 0 && self.written.saturating_mul(2) >= self.output.len() {
            self.output.drain(..self.written);
            self.written = 0;
        }
        // Snapshot prior unsent backlog before reading requests so synchronous
        // replies in this turn do not suppress waiting HID reports.
        let had_backlog = self.written < self.output.len();

        // Read and dispatch incoming frames before writing outbound data so a short-lived client
        // that writes a request and closes immediately is never dropped on a write error before
        // its request is read.
        if ready.read && !self.read_eof {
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
                                // HID forwarding shares the stream; its frames
                                // never reach the driver session.
                                if dangofbt_protocol::ipc_hid::is_frame(payload) {
                                    if write_open {
                                        self.hid.handle(payload, &mut self.output);
                                    }
                                    return;
                                }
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

        match self.write_failed_at {
            // Answers could no longer reach this client.
            Some(_) => self.hid.forget(),
            // A half-closed client still reads closing subscription frames and
            // pending `SENT` answers before the stream closes, bounded so a
            // dead peer cannot keep a deferred write slot alive indefinitely.
            None if self.read_eof => {
                self.hid.close_subscriptions(&mut self.output);
                if self.hid.has_pending_sends() && self.pending_output() < MAX_QUEUED_OUTPUT {
                    self.hid.flush_sends(&mut self.output);
                }
                if self.hid.has_pending_sends() {
                    let since = *self.half_close_since.get_or_insert(now);
                    if now.saturating_duration_since(since) >= HALF_CLOSE_SEND_TIMEOUT {
                        self.hid.forget();
                    }
                } else {
                    self.half_close_since = None;
                }
            }
            None if self.hid.has_work() && self.pending_output() < MAX_QUEUED_OUTPUT => {
                self.hid.flush_sends(&mut self.output);
                // Pause additional input reports while the client still has
                // unsent backlog so SolarXR pose pushes and resets keep moving.
                if !had_backlog && self.pending_output() < MAX_QUEUED_OUTPUT {
                    self.hid.flush_reports(&mut self.output);
                }
            }
            None => {}
        }

        let announce_ready = self.initial_announce_at.is_none_or(|at| now >= at);
        if announce_ready {
            self.initial_announce_at = None;
        }
        // A reply or a completed partial write must not consume the wake for a newer pose.
        if can_write && self.pending_output() != 0 {
            self.write_pending(now);
        }
        if announce_ready && self.can_poll_outgoing() {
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
            if !self.output.is_empty() {
                self.write_pending(now);
            }
        }

        if self.read_eof
            && (self.write_failed_at.is_some()
                || (!self.hid.has_pending_sends() && self.written == self.output.len()))
        {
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
    use std::sync::Arc;
    use std::time::Duration;

    use dangofbt_host_core::{Control, CoreHandle, IngressPort, transient};

    use super::{
        PollInterest, desktop_ipc_compat_socket_path, desktop_ipc_socket_path,
        is_ipc_compat_disabled, run_desktop_ipc,
    };
    use crate::solarxr_rpc::DriverRegistry;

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
        interests: &mut [PollInterest],
        wake_fd: Option<std::os::fd::RawFd>,
        timeout: Option<Duration>,
    ) -> io::Result<(bool, bool)> {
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
        for (client, interest) in clients.iter().zip(interests.iter()) {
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
                return Ok((false, false));
            }
            return Err(error);
        }
        let (listeners, rest) = fds.split_at(listeners.len());
        let (wake, clients) = rest.split_at(usize::from(wake_fd.is_some()));
        for (interest, fd) in interests.iter_mut().zip(clients) {
            interest.retain_ready(fd.revents, POLLIN, POLLOUT);
        }
        Ok((
            listeners.iter().any(|fd| fd.revents != 0),
            rc == 0 || wake.iter().any(|fd| fd.revents != 0),
        ))
    }

    #[derive(Debug)]
    struct SocketPath(PathBuf);

    impl Drop for SocketPath {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[derive(Debug)]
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

    /// Bound Unix-domain (and Linux abstract-namespace) desktop IPC listeners.
    #[derive(Debug)]
    pub struct DesktopIpc {
        primary: BoundUnixListener,
        compat: Option<BoundUnixListener>,
        compat_error: Option<String>,
        #[cfg(target_os = "linux")]
        abstract_listener: Option<io::Result<UnixListener>>,
        #[cfg(target_os = "linux")]
        compat_abstract_listener: Option<io::Result<UnixListener>>,
    }

    impl DesktopIpc {
        /// Binds the primary `DangoFBTRpc` socket and, unless disabled, the `SlimeVRRpc` compatibility socket.
        pub fn bind(directory: &Path) -> io::Result<Self> {
            let primary_path = desktop_ipc_socket_path(directory);
            #[cfg(target_os = "linux")]
            if !super::has_explicit_socket_dir_env()
                && super::is_pressure_vessel_runtime()
                && let Some(parent) = primary_path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            let compat_path = desktop_ipc_compat_socket_path(directory);
            let compat_enabled = !is_ipc_compat_disabled();
            Self::bind_paths(
                primary_path,
                compat_enabled.then_some(compat_path),
                #[cfg(target_os = "linux")]
                if super::has_explicit_socket_dir_env() {
                    None
                } else {
                    dangofbt_protocol::ipc::abstract_socket_addr(
                        rustix::process::geteuid().as_raw(),
                    )
                    .ok()
                },
                #[cfg(target_os = "linux")]
                if super::has_explicit_socket_dir_env() || !compat_enabled {
                    None
                } else {
                    dangofbt_protocol::ipc::compat_abstract_socket_addr().ok()
                },
            )
        }

        fn bind_paths(
            primary_path: PathBuf,
            compat_path: Option<PathBuf>,
            #[cfg(target_os = "linux")] abstract_addr: Option<std::os::unix::net::SocketAddr>,
            #[cfg(target_os = "linux")] compat_abstract_addr: Option<
                std::os::unix::net::SocketAddr,
            >,
        ) -> io::Result<Self> {
            let primary = bind_unix_listener(primary_path)?;
            let (compat, compat_error) = match compat_path {
                Some(path) if path != primary.path.0 => match bind_unix_listener(path) {
                    Ok(bound) => (Some(bound), None),
                    Err(error) => (None, Some(error.to_string())),
                },
                _ => (None, None),
            };
            #[cfg(target_os = "linux")]
            let bind_abstract = |addr: std::os::unix::net::SocketAddr| -> io::Result<UnixListener> {
                let listener = UnixListener::bind_addr(&addr)?;
                listener.set_nonblocking(true)?;
                Ok(listener)
            };
            Ok(Self {
                primary,
                compat,
                compat_error,
                #[cfg(target_os = "linux")]
                abstract_listener: abstract_addr.map(bind_abstract),
                #[cfg(target_os = "linux")]
                compat_abstract_listener: compat_abstract_addr.map(bind_abstract),
            })
        }

        /// Returns the bound filesystem path of the primary IPC socket.
        #[must_use]
        pub fn path(&self) -> &Path {
            &self.primary.path.0
        }

        /// Returns the bound filesystem path of the SlimeVR compatibility socket, if active.
        #[must_use]
        pub fn compat_path(&self) -> Option<&Path> {
            self.compat.as_ref().map(|bound| bound.path.0.as_path())
        }

        /// Returns the bind error message if the SlimeVR compatibility socket could not be opened.
        #[must_use]
        pub fn compat_error(&self) -> Option<&str> {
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
            for listener in [&self.abstract_listener, &self.compat_abstract_listener]
                .into_iter()
                .flatten()
                .filter_map(|result| result.as_ref().ok())
            {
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

        /// Runs the desktop IPC accept and exchange loop until `control` signals shutdown.
        pub fn run(
            &self,
            control: &Control,
            engine: &CoreHandle,
            driver_ingress: IngressPort,
            driver_registry: Arc<DriverRegistry>,
        ) -> io::Result<()> {
            let mut socket_paths = Vec::with_capacity(2);
            socket_paths.push(self.primary.path.0.as_path());
            let mut listeners = Vec::with_capacity(4);
            listeners.push(&self.primary.listener);
            #[cfg(target_os = "linux")]
            for (label, result) in [
                ("Primary abstract socket", &self.abstract_listener),
                (
                    "Compatibility abstract socket @SlimeVRRpc",
                    &self.compat_abstract_listener,
                ),
            ] {
                if let Some(result) = result {
                    match result {
                        Ok(listener) => listeners.push(listener),
                        Err(err) => control.logs().info(
                            "desktop-ipc",
                            format!("{label} unavailable ({err}); continuing without it"),
                        ),
                    }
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
        use dangofbt_host_core::DesktopIpcWaker;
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
            let compat_addr = SocketAddr::from_abstract_name(format!(
                "dango-host-compat-test-{}",
                std::process::id()
            ))
            .unwrap();
            let ipc = DesktopIpc::bind_paths(
                dir.join("primary"),
                None,
                Some(addr.clone()),
                Some(compat_addr.clone()),
            )
            .unwrap();
            let mut client = UnixStream::connect_addr(&addr).unwrap();
            client.write_all(b"\x07\0\0\0abc").unwrap();
            let mut stream = ipc.accept().unwrap();
            let mut data = [0; 7];
            stream.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"\x07\0\0\0abc");

            let mut compat_client = UnixStream::connect_addr(&compat_addr).unwrap();
            let compat_listener = ipc
                .compat_abstract_listener
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert_eq!(
                wait_ready(
                    &[&ipc.primary.listener, compat_listener],
                    &[],
                    &mut [],
                    None,
                    Some(Duration::from_secs(1)),
                )
                .unwrap(),
                (true, false)
            );
            compat_client.write_all(b"\x07\0\0\0def").unwrap();
            let mut compat_stream = ipc.accept().unwrap();
            compat_stream.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"\x07\0\0\0def");

            let files = DesktopIpc::bind_paths(
                dir.join("other"),
                Some(dir.join("compat")),
                Some(addr.clone()),
                Some(compat_addr.clone()),
            )
            .unwrap();
            assert!(matches!(files.abstract_listener, Some(Err(_))));
            assert!(matches!(files.compat_abstract_listener, Some(Err(_))));
            for path in [files.path(), files.compat_path().unwrap()] {
                let mut client = UnixStream::connect(path).unwrap();
                client.write_all(b"file").unwrap();
                files.accept().unwrap().read_exact(&mut data[..4]).unwrap();
                assert_eq!(&data[..4], b"file");
            }
            drop(files);

            // Single-side conflict: primary occupied -> compat abstract still accepts connections.
            let free_compat = SocketAddr::from_abstract_name(format!(
                "dango-host-free-compat-{}",
                std::process::id()
            ))
            .unwrap();
            let compat_only = DesktopIpc::bind_paths(
                dir.join("p-conflict"),
                None,
                Some(addr),
                Some(free_compat.clone()),
            )
            .unwrap();
            assert!(matches!(compat_only.abstract_listener, Some(Err(_))));
            assert!(matches!(compat_only.compat_abstract_listener, Some(Ok(_))));
            let mut client = UnixStream::connect_addr(&free_compat).unwrap();
            client.write_all(b"cmpt").unwrap();
            compat_only
                .accept()
                .unwrap()
                .read_exact(&mut data[..4])
                .unwrap();
            assert_eq!(&data[..4], b"cmpt");
            drop(compat_only);

            // Single-side conflict: compat occupied -> primary abstract still accepts connections.
            let free_primary = SocketAddr::from_abstract_name(format!(
                "dango-host-free-primary-{}",
                std::process::id()
            ))
            .unwrap();
            let primary_only = DesktopIpc::bind_paths(
                dir.join("c-conflict"),
                None,
                Some(free_primary.clone()),
                Some(compat_addr),
            )
            .unwrap();
            assert!(matches!(primary_only.abstract_listener, Some(Ok(_))));
            assert!(matches!(
                primary_only.compat_abstract_listener,
                Some(Err(_))
            ));
            let mut client = UnixStream::connect_addr(&free_primary).unwrap();
            client.write_all(b"prim").unwrap();
            primary_only
                .accept()
                .unwrap()
                .read_exact(&mut data[..4])
                .unwrap();
            assert_eq!(&data[..4], b"prim");
            drop(primary_only);
            drop(ipc);
            fs::remove_dir(dir).unwrap();
        }

        #[test]
        fn readiness_is_per_client_even_without_a_wake_socket() {
            use std::io::Write;

            let (idle, _idle_peer) = UnixStream::pair().unwrap();
            let (active, mut sender) = UnixStream::pair().unwrap();
            sender.write_all(&[1]).unwrap();
            let mut interests = [
                PollInterest {
                    read: true,
                    write: true,
                },
                PollInterest {
                    read: true,
                    write: false,
                },
            ];
            let ready = wait_ready(
                &[],
                &[&idle, &active],
                &mut interests,
                None,
                Some(Duration::ZERO),
            )
            .unwrap();
            assert_eq!(ready, (false, false));
            assert!(!interests[0].read && interests[0].write);
            assert!(interests[1].read && !interests[1].write);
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
                        &mut [],
                        Some(poll_waker.raw_fd()),
                        Some(Duration::from_secs(5)),
                    );
                    let _ = done_tx.send(result);
                });
                ready_rx.recv().unwrap();
                waker.wake_for_pose();
                let ready = done_rx
                    .recv_timeout(Duration::from_secs(2))
                    .expect("pose should wake IPC before its poll timeout")
                    .unwrap();
                assert_eq!(ready, (false, true));
            });
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::path::PathBuf;

    use super::{desktop_ipc_socket_path, linux_desktop_ipc_socket_dir};

    #[test]
    fn linux_socket_path_falls_back_to_temp_dir_when_env_unset() {
        let config_dir = std::path::Path::new("/nonexistent/config");
        if std::env::var_os("DANGOFBT_SOCKET_DIR").is_none()
            && std::env::var_os("SLIMEVR_SOCKET_DIR").is_none()
            && std::env::var_os("PRESSURE_VESSEL_RUNTIME").is_none()
            && std::env::var_os("XDG_RUNTIME_DIR").is_none()
        {
            let resolved = desktop_ipc_socket_path(config_dir);
            assert_eq!(
                resolved,
                std::env::temp_dir().join(dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME)
            );
        }
    }

    #[test]
    fn linux_pressure_vessel_uses_dangofbt_data_dir() {
        assert_eq!(
            linux_desktop_ipc_socket_dir(
                true,
                Some(PathBuf::from("/xdg/data")),
                Some(PathBuf::from("/home/user")),
                Some(PathBuf::from("/run/user/1000")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/xdg/data/dev.dangovr.DangoFBT")
        );
        assert_eq!(
            linux_desktop_ipc_socket_dir(
                true,
                None,
                Some(PathBuf::from("/home/user")),
                Some(PathBuf::from("/run/user/1000")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/home/user/.local/share/dev.dangovr.DangoFBT")
        );
        assert_eq!(
            linux_desktop_ipc_socket_dir(
                false,
                Some(PathBuf::from("/xdg/data")),
                Some(PathBuf::from("/home/user")),
                Some(PathBuf::from("/run/user/1000")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/run/user/1000")
        );
    }
}
