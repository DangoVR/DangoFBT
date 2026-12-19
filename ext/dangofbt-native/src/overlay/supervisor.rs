#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod window;

use super::{Action, Click, Panel, Update, app::App};

use std::io::{self, Read, Write};
#[cfg(windows)]
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host::steamvr_status::steamvr_process_pid;
use dangofbt_host::{EngineHandle, LogLevel, RunningServer};
use dangofbt_overlay::{ClientEvent, EXPIRES, HEARTBEAT, STEAMVR_QUIT_EXIT_CODE};
#[cfg(windows)]
use windows::Win32::{
    Foundation::HANDLE,
    System::Pipes::{PIPE_NOWAIT, PeekNamedPipe, SetNamedPipeHandleState},
};

use crate::nsh_exports::guidance::OverlayPreferences;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CLICK_POLL: Duration = Duration::from_millis(40);
const PROCESS_CHECK: Duration = Duration::from_secs(1);
const RETRY_DELAY: Duration = Duration::from_secs(3);

#[derive(Debug)]
pub(crate) struct Supervisor {
    preferences: mpsc::Sender<OverlayPreferences>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Supervisor {
    pub(crate) fn start(server: &RunningServer) -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        if !exe.with_file_name("overlay.js").is_file() {
            return None;
        }
        #[cfg(target_os = "linux")]
        if !exe.with_file_name("libopenvr_api.so").is_file() {
            return None;
        }
        let (preferences, updates) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let engine = server.handle();
        let worker = thread::Builder::new()
            .name("steamvr-overlay".into())
            .spawn(move || {
                if !engine.wake_on_calibration_change(thread::current()) {
                    return;
                }
                supervise(&engine, &exe, &stopping, &updates);
            })
            .ok()?;
        Some(Self {
            preferences,
            stop,
            worker: Some(worker),
        })
    }

    pub(crate) fn update(&self, preferences: OverlayPreferences) {
        if self.preferences.send(preferences).is_ok()
            && let Some(worker) = &self.worker
        {
            worker.thread().unpark();
        }
    }
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SteamSession {
    Process(u32),
    Driver,
}

enum Runtime {
    Offline,
    Active(SteamSession),
    Quitting(SteamSession),
}

impl Runtime {
    fn observe(&mut self, current: Option<SteamSession>) -> bool {
        let previous = match *self {
            Self::Offline => None,
            Self::Active(session) | Self::Quitting(session) => Some(session),
        };
        if current == previous {
            return false;
        }
        *self = current.map_or(Self::Offline, Self::Active);
        true
    }

    fn can_launch(&self, needed: bool) -> bool {
        needed && matches!(self, Self::Active(_))
    }

    fn park_until_needed(&mut self) -> bool {
        if matches!(self, Self::Quitting(_)) {
            // Flatpak must observe the driver disconnect even while the guide is idle.
            return false;
        }
        *self = Self::Offline;
        true
    }

    fn stop_helper(&mut self, child: &mut Option<OverlayProcess>) {
        if let Some(mut process) = child.take()
            && process.shutdown().and_then(|status| status.code()) == Some(STEAMVR_QUIT_EXIT_CODE)
            && let Self::Active(session) = *self
        {
            *self = Self::Quitting(session);
        }
    }
}

fn overlay_command(exe: &Path, dashboard: bool) -> Command {
    let mut command = Command::new(exe);
    command.arg(super::PROCESS_ARG);
    if dashboard {
        command
            .args(["--dashboard", "--desktop-pid"])
            .arg(std::process::id().to_string());
    }
    // The shared executable otherwise inherits the shortcut provider's bindings at VR_Init.
    // Keep the dashboard key free until AddApplicationManifest and IdentifyApplication.
    command
        .env_remove("SteamAppId")
        .env("STEAMVR_APPKEY", "dev.dangovr.dangofbt.guided");
    command
}

fn retry_deadline(previous: Option<Instant>, now: Instant, had_child: bool) -> Instant {
    if had_child && previous.is_none_or(|retry| now >= retry + RETRY_DELAY) {
        now
    } else {
        now + RETRY_DELAY
    }
}

fn supervise(
    engine: &EngineHandle,
    exe: &Path,
    stop: &AtomicBool,
    updates: &mpsc::Receiver<OverlayPreferences>,
) {
    let config = dangofbt_state::ConfigStore::new(engine.config_dir());
    let mut preferences = OverlayPreferences::load(&config);
    let mut app = App::new(config);
    app.set_features(preferences.dashboard, preferences.guide);
    let mut child: Option<OverlayProcess> = None;
    let mut message = Message::default();
    let sandboxed = cfg!(target_os = "linux") && std::env::var_os("FLATPAK_ID").is_some();
    let mut runtime = Runtime::Offline;
    let mut probe_at = Instant::now();
    let mut retry_at = None;
    let mut send_at = probe_at;
    let mut refresh_at = probe_at;
    let mut last = None;
    while !stop.load(Ordering::Acquire) {
        let mut changed = false;
        let mut restart = false;
        for next in updates.try_iter() {
            restart |= next.dashboard != preferences.dashboard;
            app.set_features(next.dashboard, next.guide);
            preferences = next;
            changed = true;
        }
        let guide_closed = !restart && !preferences.dashboard && child.is_some() && app.standby();
        let needed = !guide_closed && app.needs_helper(engine);
        if restart || !needed && child.is_some() {
            runtime.stop_helper(&mut child);
            last = None;
            message = Message::default();
            retry_at = None;
            if matches!(runtime, Runtime::Quitting(_)) {
                app.disconnect();
            }
        }
        if !needed && runtime.park_until_needed() {
            retry_at = None;
            if !stop.load(Ordering::Acquire) {
                thread::park();
            }
            probe_at = Instant::now();
            continue;
        }
        let now = Instant::now();
        if now >= probe_at {
            // Flatpak cannot see the host's vrserver in its PID namespace.
            let current = if sandboxed {
                engine
                    .calibration_status()
                    .driver_connected
                    .then_some(SteamSession::Driver)
            } else {
                steamvr_process_pid().map(SteamSession::Process)
            };
            if runtime.observe(current) {
                app.disconnect();
                child = None;
                last = None;
                message = Message::default();
                retry_at = None;
            }
            probe_at = now + PROCESS_CHECK;
        }
        if !runtime.can_launch(needed) {
            thread::park_timeout(probe_at.saturating_duration_since(Instant::now()));
            continue;
        }
        if let Some(retry) = retry_at
            && now < retry
        {
            thread::park_timeout(
                probe_at
                    .min(retry)
                    .saturating_duration_since(Instant::now()),
            );
            continue;
        }
        let result = (|| -> io::Result<()> {
            if child.is_none() {
                let command = overlay_command(exe, preferences.dashboard);
                child = Some(OverlayProcess::spawn(command)?);
                refresh_at = now;
                send_at = now;
            }
            let process = child.as_mut().expect("connected overlay");
            if now >= send_at + (EXPIRES - HEARTBEAT) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            process.receive(|click| {
                if !changed
                    && let Some(previous) = &last
                    && message
                        .update
                        .as_ref()
                        .is_some_and(|u| app.accepts(u, click))
                {
                    app.advance(engine, previous, Some(click), now);
                    changed = true;
                }
            })?;
            if !changed && app.due(now) {
                if !process.partial.is_empty()
                    || stop.load(Ordering::Acquire)
                    || engine.latest_pose_age().is_none_or(|age| age >= EXPIRES)
                {
                    app.disconnect();
                } else {
                    app.advance(engine, &engine.calibration_status(), None, now);
                }
                changed = true;
            }
            if let Some((attempt, panel)) = app.refresh(
                engine,
                &preferences.locale,
                now,
                &mut last,
                changed || now >= refresh_at,
            ) {
                if !preferences.dashboard && app.standby() {
                    return Ok(());
                }
                if message.set(attempt, panel) {
                    send_at = now;
                }
                refresh_at = now
                    + if app.standby() {
                        PROCESS_CHECK
                    } else {
                        Duration::from_millis(200)
                    };
            }
            if now >= send_at {
                process.send(&message.line)?;
                send_at = now + HEARTBEAT;
            }
            Ok(())
        })();
        if let Err(err) = result {
            let had_child = child.is_some();
            runtime.stop_helper(&mut child);
            probe_at = Instant::now();
            if matches!(runtime, Runtime::Quitting(_)) {
                app.disconnect();
                retry_at = None;
            } else {
                engine.push_log(
                    LogLevel::Warn,
                    "overlay",
                    format!("SteamVR overlay disconnected: {err}"),
                );
                app.helper_lost();
                retry_at = Some(retry_deadline(retry_at, probe_at, had_child));
            }
            last = None;
            message = Message::default();
            continue;
        }
        if !preferences.dashboard && app.standby() {
            continue;
        }
        let wake = send_at.min(probe_at).min(refresh_at).min(now + CLICK_POLL);
        if !stop.load(Ordering::Acquire) {
            thread::park_timeout(wake.saturating_duration_since(Instant::now()));
        }
    }
}

#[derive(Default)]
struct Message {
    update: Option<Update>,
    line: Vec<u8>,
}

impl Message {
    fn set(&mut self, attempt: u64, panel: Panel) -> bool {
        if self
            .update
            .as_ref()
            .is_some_and(|last| last.attempt == attempt && last.panel == panel)
        {
            return false;
        }
        let revision = self.update.as_ref().map_or(1, |last| last.revision + 1);
        let update = Update {
            attempt,
            revision,
            panel,
        };
        self.line.clear();
        serde_json::to_writer(&mut self.line, &update)
            .expect("prompt contains only strings and integers");
        self.line.push(b'\n');
        self.update = Some(update);
        true
    }
}

struct OverlayProcess {
    child: Child,
    partial: Vec<u8>,
    window: Option<window::WindowRestore>,
    render_deadline: Instant,
}

impl OverlayProcess {
    fn spawn(mut command: Command) -> io::Result<Self> {
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);
        let process = Self {
            child: command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
            partial: Vec::new(),
            window: None,
            // Allow a cold OpenVR connection before expecting regular render-loop reports.
            render_deadline: Instant::now() + Duration::from_secs(10),
        };
        let stdin = process.child.stdin.as_ref().expect("piped stdin");
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
            use std::os::fd::AsFd;

            let stdout = process.child.stdout.as_ref().expect("piped stdout");
            for pipe in [stdin.as_fd(), stdout.as_fd()] {
                fcntl_setfl(pipe, fcntl_getfl(pipe)? | OFlags::NONBLOCK)?;
            }
        }
        #[cfg(windows)]
        // SAFETY: the child owns this writable pipe handle throughout the call.
        unsafe {
            SetNamedPipeHandleState(
                HANDLE(stdin.as_raw_handle()),
                Some(&PIPE_NOWAIT),
                None,
                None,
            )
        }
        .map_err(io::Error::other)?;
        Ok(process)
    }

    fn receive(&mut self, mut dispatch: impl FnMut(Click)) -> io::Result<()> {
        if let Some(status) = self.child.try_wait()? {
            return Err(io::Error::other(format!("exited with {status}")));
        }
        let stdout = self.child.stdout.as_mut().expect("piped stdout");
        let mut dashboard_open = self.window.is_some();
        let mut input = [0; 512];
        loop {
            let len = input.len();
            #[cfg(windows)]
            let len = {
                let mut available = 0;
                // SAFETY: stdout owns the handle and available lives through the call.
                unsafe {
                    PeekNamedPipe(
                        HANDLE(stdout.as_raw_handle()),
                        None,
                        0,
                        None,
                        Some(&mut available),
                        None,
                    )
                }
                .map_err(io::Error::other)?;
                if available == 0 {
                    break;
                }
                len.min(available as usize)
            };
            let read = match stdout.read(&mut input[..len]) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => n,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => return Err(err),
            };
            for &byte in &input[..read] {
                if byte == b'\n' {
                    match serde_json::from_slice::<ClientEvent<Action>>(&self.partial) {
                        Ok(ClientEvent::Click(click)) => dispatch(click),
                        Ok(ClientEvent::Dashboard {
                            dashboard_open: open,
                        }) => {
                            self.render_deadline = Instant::now() + Duration::from_secs(4);
                            dashboard_open = open;
                        }
                        Err(_) => {}
                    }
                    self.partial.clear();
                } else if self.partial.len() < input.len() {
                    self.partial.push(byte);
                } else {
                    return Err(io::ErrorKind::InvalidData.into());
                }
            }
        }
        if Instant::now() >= self.render_deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "SteamVR overlay render loop stopped responding",
            ));
        }
        // Coalesce rapid switches and keep the original state across capture retries.
        if dashboard_open != self.window.is_some() {
            self.window = dashboard_open.then(window::WindowRestore::open);
        }
        Ok(())
    }

    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        self.child
            .stdin
            .as_mut()
            .expect("piped stdin")
            .write_all(line)
    }

    fn wait_for_exit(&mut self, timeout: Duration) -> io::Result<Option<ExitStatus>> {
        let deadline = Instant::now() + timeout;
        loop {
            let status = self.child.try_wait()?;
            if status.is_some() || Instant::now() >= deadline {
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn shutdown(&mut self) -> Option<ExitStatus> {
        drop(self.child.stdin.take()?);
        let grace = Duration::from_millis(200);
        if let Ok(Some(status)) = self.wait_for_exit(grace) {
            return Some(status);
        }
        self.child.kill().ok()?;
        self.wait_for_exit(grace).ok().flatten()
    }
}

impl Drop for OverlayProcess {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_overlay::Prompt;

    #[test]
    fn steamvr_quit_blocks_relaunch_until_a_new_session() {
        const EXIT: &str = "DANGOFBT_TEST_OVERLAY_EXIT";
        if let Ok(code) = std::env::var(EXIT) {
            std::process::exit(code.parse().unwrap());
        }
        let exit = |runtime: &mut Runtime, code: i32| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    "overlay::supervisor::tests::steamvr_quit_blocks_relaunch_until_a_new_session",
                ])
                .env(EXIT, code.to_string());
            let mut process = OverlayProcess::spawn(command).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while process.receive(|_| {}).is_ok() {
                assert!(Instant::now() < deadline, "helper did not exit");
                thread::sleep(Duration::from_millis(10));
            }
            runtime.stop_helper(&mut Some(process));
        };

        let mut runtime = Runtime::Offline;
        for session in [SteamSession::Process(10), SteamSession::Driver] {
            runtime.observe(Some(session));
            assert!(runtime.can_launch(true));
            for code in [0, 42] {
                exit(&mut runtime, code);
                assert!(runtime.can_launch(true));
            }
            exit(&mut runtime, STEAMVR_QUIT_EXIT_CODE);
            for needed in [true, true, false, true] {
                runtime.stop_helper(&mut None);
                if !needed {
                    assert!(!runtime.park_until_needed());
                }
                runtime.observe(Some(session));
                assert!(!runtime.can_launch(needed));
            }
            match session {
                SteamSession::Process(_) => {
                    runtime.observe(Some(SteamSession::Process(11)));
                }
                SteamSession::Driver => {
                    runtime.observe(None);
                    assert!(!runtime.can_launch(true));
                    runtime.observe(Some(SteamSession::Driver));
                }
            }
            assert!(!runtime.can_launch(false));
            assert!(runtime.can_launch(true));
        }
    }

    #[test]
    fn isolated_exit_restarts_immediately_but_crash_loops_and_spawn_errors_wait() {
        let now = Instant::now();
        let first = retry_deadline(None, now, true);
        assert_eq!(first, now);
        let crash = first + HEARTBEAT;
        let retry = retry_deadline(Some(first), crash, true);
        assert_eq!(retry, crash + Duration::from_secs(3));
        let next = retry + HEARTBEAT;
        let later = retry_deadline(Some(retry), next, true);
        assert_eq!(later, next + Duration::from_secs(3));
        let stable = later + Duration::from_secs(10);
        assert_eq!(retry_deadline(Some(later), stable, true), stable);
        assert_eq!(
            retry_deadline(None, now, false),
            now + Duration::from_secs(3)
        );
    }

    #[test]
    fn guide_and_dashboard_start_with_an_isolated_steamvr_identity() {
        use std::ffi::OsStr;

        let exe = std::env::current_exe().unwrap();
        let pid = std::process::id().to_string();
        for dashboard in [false, true] {
            let command = overlay_command(&exe, dashboard);
            let args = ["--overlay", "--dashboard", "--desktop-pid", &pid];
            let expected = if dashboard { &args[..] } else { &args[..1] };
            assert!(command.get_args().eq(expected.iter().map(OsStr::new)));
            assert!(command.get_envs().any(|(key, value)| {
                key == "STEAMVR_APPKEY" && value == Some(OsStr::new("dev.dangovr.dangofbt.guided"))
            }));
            assert!(
                command
                    .get_envs()
                    .any(|(key, value)| key == "SteamAppId" && value.is_none())
            );
        }
    }

    #[test]
    fn stalled_reader_cannot_block_overlay_shutdown() {
        const STALL: &str = "DANGOFBT_TEST_GUIDED_STALL";
        if std::env::var_os(STALL).is_some() {
            thread::sleep(Duration::from_secs(3));
            return;
        }
        let mut command = Command::new(std::env::current_exe().expect("test executable"));
        command
            .args([
                "--exact",
                "overlay::supervisor::tests::stalled_reader_cannot_block_overlay_shutdown",
            ])
            .env(STALL, "1");
        let mut child = OverlayProcess::spawn(command).expect("open nonblocking stdin");
        #[cfg(windows)]
        {
            let packet = [b' '; 1024];
            assert!((0..1024).any(|_| child.send(&packet).is_err()));
        }
        #[cfg(target_os = "linux")]
        {
            // Larger than a fresh pipe so the first write only transfers part of the frame.
            let frame = vec![b' '; 2 * 1024 * 1024];
            assert_eq!(
                child.send(&frame).unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
        }
        assert!(
            child
                .child
                .try_wait()
                .expect("check stalled reader")
                .is_none(),
            "write blocked until the reader quit"
        );
    }

    #[test]
    fn guided_pipe_delivers_heartbeats_and_retries_until_eof() {
        const READER: &str = "DANGOFBT_TEST_GUIDED_READER";
        if std::env::var_os(READER).is_some() {
            let mut lines = io::stdin().lines();
            for (revision, title) in [(1, "Ready"), (1, "Ready"), (2, "Retry")] {
                let line = lines.next().expect("missing prompt").expect("read prompt");
                let update: Update = serde_json::from_str(&line).expect("decode prompt");
                assert_eq!(update.attempt, 12);
                assert_eq!(update.revision, revision);
                assert_eq!(update.panel.prompt.title, title);
                assert_eq!(update.panel.prompt.detail, "左\n右");
                if revision == 2 {
                    let event = Click {
                        attempt: 12,
                        revision,
                        action: Action::Retry,
                    };
                    let mut output = io::stdout().lock();
                    writeln!(output).unwrap();
                    writeln!(output, "{{\"dashboard_open\":false}}").unwrap();
                    let line = serde_json::to_vec(&event).unwrap();
                    output.write_all(&line[..4]).unwrap();
                    output.flush().unwrap();
                    assert_eq!(lines.next().unwrap().unwrap(), "continue");
                    output.write_all(&line[4..]).unwrap();
                    writeln!(output).unwrap();
                    output.flush().unwrap();
                }
            }
            assert!(lines.next().is_none());
            std::process::exit(42);
        }

        let mut command = Command::new(std::env::current_exe().expect("test executable"));
        command
            .args([
                "--exact",
                "overlay::supervisor::tests::guided_pipe_delivers_heartbeats_and_retries_until_eof",
            ])
            .env(READER, "1");
        let mut child = OverlayProcess::spawn(command).expect("open nonblocking stdin");
        let mut message = Message::default();
        for title in ["Ready", "Ready", "Retry"] {
            message.set(
                12,
                Panel {
                    prompt: Prompt {
                        title: title.into(),
                        detail: "左\n右".into(),
                    },
                    ..Panel::default()
                },
            );
            child.send(&message.line).expect("send prompt");
        }
        let initial_deadline = child.render_deadline;
        let deadline = Instant::now() + Duration::from_secs(5);
        while !child.partial.starts_with(b"{") {
            child.receive(|_| panic!("premature event")).unwrap();
            assert!(Instant::now() < deadline, "missing first half of click");
            thread::sleep(Duration::from_millis(10));
        }
        assert!(child.render_deadline < initial_deadline);
        child.send(b"continue\n").unwrap();
        loop {
            let mut event = None;
            child.receive(|e| event = Some(e)).unwrap();
            if let Some(click) = event {
                assert_eq!(
                    click,
                    Click {
                        attempt: 12,
                        revision: 2,
                        action: Action::Retry
                    }
                );
                break;
            }
            assert!(Instant::now() < deadline, "missing click");
            thread::sleep(Duration::from_millis(10));
        }
        child.render_deadline = Instant::now();
        let err = child.receive(|_| panic!("duplicate action")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        drop(child.child.stdin.take());
        let status = child
            .wait_for_exit(Duration::from_secs(5))
            .expect("check reader")
            .expect("reader did not receive EOF");
        assert_eq!(status.code(), Some(42));
        let err = child.receive(|_| {}).unwrap_err();
        assert!(err.to_string().contains(&status.to_string()));
    }
}
