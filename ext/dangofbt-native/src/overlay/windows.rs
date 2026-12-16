use super::{actions, display};

use std::io::{self, Read, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host::steamvr_status::steamvr_process_pid;
use dangofbt_host::{EngineHandle, LogLevel, RunningServer};
use dangofbt_overlay::{Click, EXPIRES, HEARTBEAT, Panel, Update};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::{PIPE_NOWAIT, PeekNamedPipe, SetNamedPipeHandleState};

use crate::nsh_exports::guidance;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CLICK_POLL: Duration = Duration::from_millis(40);
const PROCESS_CHECK: Duration = Duration::from_secs(1);
const RETRY_DELAY: Duration = Duration::from_secs(3);

#[derive(Debug)]
pub(crate) struct Supervisor {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Supervisor {
    pub(crate) fn start(server: &RunningServer) -> Option<Self> {
        let exe = std::env::current_exe()
            .ok()?
            .with_file_name("dangofbt-overlay.exe");
        if !exe.is_file() {
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let engine = server.handle();
        let worker = thread::Builder::new()
            .name("guided-overlay".into())
            .spawn(move || {
                if !engine.wake_on_calibration_change(thread::current()) {
                    return;
                }
                let mut followed = None;
                while !stopping.load(Ordering::Acquire) {
                    let status = engine.calibration_status();
                    if let Some(run) = guidance::Measurement::starting(&status) {
                        follow(&engine, &exe, status.step_attempt_id, Some(run), &stopping);
                    } else if guidance::active(&status) && followed != Some(status.step_attempt_id)
                    {
                        followed = Some(status.step_attempt_id);
                        follow(&engine, &exe, status.step_attempt_id, None, &stopping);
                    } else if !stopping.load(Ordering::Acquire) {
                        thread::park();
                    }
                }
            })
            .ok()?;
        Some(Self {
            stop,
            worker: Some(worker),
        })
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

fn follow(
    engine: &EngineHandle,
    exe: &Path,
    attempt: u64,
    measurement: Option<guidance::Measurement>,
    stop: &AtomicBool,
) {
    let mut locale = guidance::locale();
    let mut display = display::Display::load(dangofbt_state::ConfigStore::new(
        crate::runtime_singleton::config_dir(),
    ));
    let mut was_active = true;
    let mut child: Option<OverlayProcess> = None;
    let mut pid = None;
    let mut probe_at = Instant::now();
    let mut retry_at = probe_at;
    let mut send_at = probe_at;
    let mut session = actions::Session::new(engine, attempt);
    session.measurement = measurement;
    let mut last_status = None;
    let mut message = Message::default();
    while !stop.load(Ordering::Acquire) {
        let status = engine.calibration_status();
        let now = Instant::now();
        let Some(screen) = session.view(engine, &status, now) else {
            return;
        };
        let active = match measurement {
            Some(run) => run.running(&status),
            None => guidance::active(&status),
        };
        if was_active && !active {
            display.close();
        }
        was_active = active;
        if !active && child.is_none() {
            return;
        }
        if engine.latest_pose_age().is_none_or(|age| age >= EXPIRES)
            || (child.is_some() && now >= send_at + (EXPIRES - HEARTBEAT))
        {
            child = None;
            if !active {
                return;
            }
            probe_at = now + HEARTBEAT;
        } else if now >= probe_at {
            if guidance::LOCALE_CHANGED.swap(false, Ordering::AcqRel) {
                locale = guidance::locale();
                last_status = None;
            }
            let current = steamvr_process_pid();
            if current != pid {
                child = None;
                pid = current;
                retry_at = now;
            }
            probe_at = now + PROCESS_CHECK;
            if active && child.is_none() && pid.is_some() && now >= retry_at {
                let mut command = Command::new(exe);
                if measurement.is_some() {
                    command.arg("--centered");
                }
                match OverlayProcess::spawn(command) {
                    Ok(process) => {
                        child = Some(process);
                        send_at = now;
                        // Startup may outlast a cue. Read the current snapshot before sending.
                        continue;
                    }
                    Err(err) => {
                        engine.push_log(
                            LogLevel::Warn,
                            "overlay",
                            format!("Cannot start Guided overlay: {err}"),
                        );
                        retry_at = now + RETRY_DELAY;
                    }
                }
            }
        }
        let wake_at = if let Some(process) = &mut child {
            let advertised = message.update.as_ref().map_or(0, |u| u.revision);
            if last_status
                .as_ref()
                .is_none_or(|(last, view)| last != &status || *view != screen)
            {
                let Some(panel) = guidance::panel(&status, &locale, screen) else {
                    return;
                };
                let allow_settings = panel.offers(dangofbt_overlay::Action::Exit);
                let mut panel =
                    display.panel(panel, allow_settings, |key| guidance::text(&locale, key));
                panel.locale.clone_from(&locale);
                if message.set(attempt, panel) {
                    send_at = now;
                }
                last_status = Some((status, screen));
            }
            let update = message.update.as_ref().expect("current panel");
            let exchange = process
                .receive(|click| click.revision <= advertised && session.accepts(update, click))
                .and_then(|click| {
                    if now >= send_at {
                        process.send(&message.line)?;
                        send_at = now + HEARTBEAT;
                    }
                    Ok(click)
                });
            match exchange {
                Ok(click) if click.is_some() || session.due(now) => {
                    if stop.load(Ordering::Acquire)
                        || !process.partial.is_empty() && session.due(now)
                    {
                        return;
                    }
                    if click.is_some_and(|click| display.handle(click.action)) {
                        session.interact(now);
                        last_status = None;
                        continue;
                    }
                    let (current, _) = last_status.as_ref().expect("current snapshot");
                    if !session.advance(engine, current, click, now) {
                        return;
                    }
                    continue;
                }
                Ok(_) => {}
                Err(err) => {
                    engine.push_log(
                        LogLevel::Warn,
                        "overlay",
                        format!("Guided overlay disconnected: {err}"),
                    );
                    child = None;
                    retry_at = now + RETRY_DELAY;
                    continue;
                }
            }
            send_at.min(probe_at).min(now + CLICK_POLL)
        } else {
            probe_at
        };
        if !stop.load(Ordering::Acquire) {
            thread::park_timeout(wake_at.saturating_duration_since(Instant::now()));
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
        if self.update.as_ref().is_some_and(|last| last.panel == panel) {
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
}

impl OverlayProcess {
    fn spawn(mut command: Command) -> io::Result<Self> {
        let process = Self {
            child: command
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
            partial: Vec::new(),
        };
        let stdin = process.child.stdin.as_ref().expect("piped stdin");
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

    fn receive(&mut self, accepts: impl Fn(Click) -> bool) -> io::Result<Option<Click>> {
        let stdout = self.child.stdout.as_mut().expect("piped stdout");
        let mut input = [0; 512];
        let mut click = None;
        loop {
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
            let len = input.len().min(available as usize);
            let read = stdout.read(&mut input[..len])?;
            if read == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            for &byte in &input[..read] {
                if byte == b'\n' {
                    if let Ok(event) = serde_json::from_slice(&self.partial)
                        && accepts(event)
                    {
                        click = Some(event);
                    }
                    self.partial.clear();
                } else if self.partial.len() < input.len() {
                    self.partial.push(byte);
                } else {
                    return Err(io::ErrorKind::InvalidData.into());
                }
            }
        }
        if let Some(status) = self.child.try_wait()? {
            return Err(io::Error::other(format!("exited with {status}")));
        }
        Ok(click)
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
}

impl Drop for OverlayProcess {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let grace = Duration::from_millis(200);
        if !matches!(self.wait_for_exit(grace), Ok(Some(_))) && self.child.kill().is_ok() {
            let _ = self.wait_for_exit(grace);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_overlay::{Action, Prompt};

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
                "overlay::windows::tests::stalled_reader_cannot_block_overlay_shutdown",
            ])
            .env(STALL, "1");
        let mut child = OverlayProcess::spawn(command).expect("open nonblocking stdin");
        let packet = [b' '; 1024];
        assert!((0..1024).any(|_| child.send(&packet).is_err()));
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
                "overlay::windows::tests::guided_pipe_delivers_heartbeats_and_retries_until_eof",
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
        let deadline = Instant::now() + Duration::from_secs(5);
        while !child.partial.starts_with(b"{") {
            assert!(child.receive(|_| true).unwrap().is_none());
            assert!(Instant::now() < deadline, "missing first half of click");
            thread::sleep(Duration::from_millis(10));
        }
        child.send(b"continue\n").unwrap();
        loop {
            if let Some(click) = child.receive(|_| true).unwrap() {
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
        drop(child.child.stdin.take());
        let status = child
            .wait_for_exit(Duration::from_secs(5))
            .expect("check reader")
            .expect("reader did not receive EOF");
        assert_eq!(status.code(), Some(42));
        assert!(child.receive(|_| true).is_err());
    }
}
