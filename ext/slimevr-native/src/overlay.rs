use std::io::{self, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use slimevr_host::steamvr_status::steamvr_process_pid;
use slimevr_host::{EngineHandle, LogLevel, RunningServer};
use slimevr_overlay::{EXPIRES, HEARTBEAT, Prompt, Update};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::{PIPE_NOWAIT, SetNamedPipeHandleState};

use crate::nsh_exports::guidance;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RESULT_DWELL: Duration = Duration::from_secs(5);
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
                while !stopping.load(Ordering::Acquire) {
                    let status = engine.calibration_status();
                    if guidance::active(&status) {
                        follow(&engine, &exe, status.step_attempt_id, &stopping);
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

fn follow(engine: &EngineHandle, exe: &Path, attempt: u64, stop: &AtomicBool) {
    let locale = guidance::locale();
    let mut child: Option<OverlayProcess> = None;
    let mut pid = None;
    let mut probe_at = Instant::now();
    let mut retry_at = probe_at;
    let mut send_at = probe_at;
    let mut finish_at = None;
    let mut last_status = None;
    let mut message = Message::default();
    while !stop.load(Ordering::Acquire) {
        let status = engine.calibration_status();
        let now = Instant::now();
        if status.step_attempt_id != attempt {
            return;
        }
        let active = guidance::active(&status);
        if !active && (child.is_none() || now >= *finish_at.get_or_insert(now + RESULT_DWELL)) {
            return;
        }
        if last_status.as_ref() != Some(&status) {
            let Some(prompt) = guidance::prompt(&status, &locale) else {
                return;
            };
            if message.set(attempt, prompt) {
                send_at = now;
            }
            last_status = Some(status);
        }
        if engine.latest_pose_age().is_none_or(|age| age >= EXPIRES) {
            child = None;
            probe_at = now + HEARTBEAT;
        } else if now >= probe_at {
            let current = steamvr_process_pid();
            if current != pid {
                child = None;
                pid = current;
                retry_at = now;
            }
            probe_at = now + PROCESS_CHECK;
            if active && child.is_none() && pid.is_some() && now >= retry_at {
                match OverlayProcess::spawn(Command::new(exe)) {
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
        if let Some(process) = &mut child
            && now >= send_at
        {
            if let Err(err) = process.send(&message.line) {
                engine.push_log(
                    LogLevel::Warn,
                    "overlay",
                    format!("Guided overlay disconnected: {err}"),
                );
                child = None;
                retry_at = now + RETRY_DELAY;
            }
            send_at = now + HEARTBEAT;
        }
        let wake_at = if child.is_some() {
            send_at.min(probe_at)
        } else {
            probe_at
        };
        let wake_at = finish_at.map_or(wake_at, |end| wake_at.min(end));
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
    fn set(&mut self, attempt: u64, prompt: Prompt) -> bool {
        if self
            .update
            .as_ref()
            .is_some_and(|last| last.prompt == prompt)
        {
            return false;
        }
        let revision = self.update.as_ref().map_or(1, |last| last.revision + 1);
        let update = Update {
            attempt,
            revision,
            prompt,
        };
        self.line.clear();
        serde_json::to_writer(&mut self.line, &update)
            .expect("prompt contains only strings and integers");
        self.line.push(b'\n');
        self.update = Some(update);
        true
    }
}

struct OverlayProcess(Child);

impl OverlayProcess {
    fn spawn(mut command: Command) -> io::Result<Self> {
        let process = Self(
            command
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::piped())
                .spawn()?,
        );
        let stdin = process.0.stdin.as_ref().expect("piped stdin");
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

    fn send(&mut self, line: &[u8]) -> io::Result<()> {
        if let Some(status) = self.0.try_wait()? {
            return Err(io::Error::other(format!("exited with {status}")));
        }
        self.0.stdin.as_mut().expect("piped stdin").write_all(line)
    }

    fn wait_for_exit(&mut self, timeout: Duration) -> io::Result<Option<ExitStatus>> {
        let deadline = Instant::now() + timeout;
        loop {
            let status = self.0.try_wait()?;
            if status.is_some() || Instant::now() >= deadline {
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for OverlayProcess {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let grace = Duration::from_millis(200);
        if !matches!(self.wait_for_exit(grace), Ok(Some(_))) && self.0.kill().is_ok() {
            let _ = self.wait_for_exit(grace);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                "overlay::tests::stalled_reader_cannot_block_overlay_shutdown",
            ])
            .env(STALL, "1");
        let mut child = OverlayProcess::spawn(command).expect("open nonblocking stdin");
        let packet = [b' '; 1024];
        assert!((0..1024).any(|_| child.send(&packet).is_err()));
        assert!(
            child.0.try_wait().expect("check stalled reader").is_none(),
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
                assert_eq!(update.prompt.title, title);
                assert_eq!(update.prompt.detail, "左\n右");
            }
            assert!(lines.next().is_none());
            std::process::exit(42);
        }

        let mut command = Command::new(std::env::current_exe().expect("test executable"));
        command
            .args([
                "--exact",
                "overlay::tests::guided_pipe_delivers_heartbeats_and_retries_until_eof",
            ])
            .env(READER, "1");
        let mut child = OverlayProcess::spawn(command).expect("open nonblocking stdin");
        let mut message = Message::default();
        for title in ["Ready", "Ready", "Retry"] {
            message.set(
                12,
                Prompt {
                    title: title.into(),
                    detail: "左\n右".into(),
                },
            );
            child.send(&message.line).expect("send prompt");
        }
        drop(child.0.stdin.take());
        let status = child
            .wait_for_exit(Duration::from_secs(5))
            .expect("check reader")
            .expect("reader did not receive EOF");
        assert_eq!(status.code(), Some(42));
    }
}
