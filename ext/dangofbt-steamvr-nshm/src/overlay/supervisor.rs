#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod window;

use super::{
    Action, Click, Panel, Update, app::App, assistant::MeasurementAssistant, body::BodyCheck,
};

use std::collections::VecDeque;
use std::io::{self, Read, Write};
#[cfg(windows)]
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host::{EngineHandle, LogLevel, RunningServer};
use dangofbt_host_core::brand::OVERLAY_LOG_FILE;
use dangofbt_native_core::ui_prefs::OverlayPreferences;
use dangofbt_overlay::{ClientEvent, EXPIRES, HEARTBEAT, STEAMVR_QUIT_EXIT_CODE, Surface};
use dangofbt_steamvr::steamvr_status::steamvr_process_pid;
#[cfg(windows)]
use dangofbt_steamvr::steamvr_status::{OpenVrStartup, try_openvr_start};
#[cfg(windows)]
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        },
        Pipes::{PIPE_NOWAIT, PeekNamedPipe, SetNamedPipeHandleState},
    },
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CLICK_POLL: Duration = Duration::from_millis(20);
const BODY_INTERVAL: Duration = Duration::from_millis(33);
const PROCESS_CHECK: Duration = Duration::from_secs(1);
const RETRY_DELAY: Duration = Duration::from_secs(3);
const OVERLAY_LOG_MAX_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Supervisor {
    body: Arc<Mutex<BodyCheck>>,
    assistant: Arc<Mutex<MeasurementAssistant>>,
    preferences: Mutex<mpsc::Sender<OverlayPreferences>>,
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
        let body = Arc::new(Mutex::new(BodyCheck::default()));
        let check = Arc::clone(&body);
        let assistant = Arc::new(Mutex::new(MeasurementAssistant::default()));
        let assist = Arc::clone(&assistant);
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let engine = server.handle();
        let worker = thread::Builder::new()
            .name("steamvr-overlay".into())
            .spawn(move || {
                if !engine.wake_on_calibration_change(thread::current()) {
                    return;
                }
                supervise(&engine, &exe, &stopping, &updates, &check, &assist);
            })
            .ok()?;
        Some(Self {
            body,
            assistant,
            preferences: Mutex::new(preferences),
            stop,
            worker: Some(worker),
        })
    }

    pub(crate) fn body_check(
        &self,
        engine: &EngineHandle,
        action: &str,
        options: serde_json::Value,
    ) -> serde_json::Value {
        if matches!(action, "open" | "select") {
            self.assistant.lock().expect("assistant lock").close();
        }
        let result = self
            .body
            .lock()
            .expect("body check lock")
            .request(engine, action, options);
        if action != "read"
            && let Some(worker) = &self.worker
        {
            worker.thread().unpark();
        }
        result
    }

    pub(crate) fn measurement_assistant(
        &self,
        engine: &EngineHandle,
        action: &str,
        options: serde_json::Value,
    ) -> serde_json::Value {
        if action == "open" {
            let _ = self.body.lock().expect("body check lock").request(
                engine,
                "close",
                serde_json::Value::Null,
            );
        }
        let result = self
            .assistant
            .lock()
            .expect("assistant lock")
            .request(engine, action, options);
        if action != "read"
            && let Some(worker) = &self.worker
        {
            worker.thread().unpark();
        }
        result
    }

    pub(crate) fn update(&self, preferences: OverlayPreferences) {
        let sent = self
            .preferences
            .lock()
            .expect("overlay preferences lock")
            .send(preferences)
            .is_ok();
        if sent && let Some(worker) = &self.worker {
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

    fn stop_helper(&mut self, child: &mut Option<OverlayProcess>) -> Option<(u32, i32)> {
        let mut process = child.take()?;
        let code = process.shutdown()?.code()?;
        if code == STEAMVR_QUIT_EXIT_CODE
            && let Self::Active(session) = *self
        {
            *self = Self::Quitting(session);
        }
        Some((process.child.id(), code))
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

fn open_overlay_stderr_log(config_dir: &Path) -> io::Result<std::fs::File> {
    let logs_dir = config_dir.join("logs");
    std::fs::create_dir_all(&logs_dir)?;
    let path = logs_dir.join(OVERLAY_LOG_FILE);
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > OVERLAY_LOG_MAX_BYTES) {
        let _ = std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
}

fn attach_stderr_log(command: &mut Command, config_dir: &Path) {
    if let Ok(file) = open_overlay_stderr_log(config_dir) {
        command.stderr(Stdio::from(file));
    }
}

#[cfg(any(windows, test))]
#[derive(Default)]
struct Startup {
    pid: u32,
    failures: u8,
    retry_at: Option<Instant>,
}

#[cfg(any(windows, test))]
impl Startup {
    const LIMIT: u8 = 3;

    fn settings_changed(&mut self, old: &OverlayPreferences, new: &OverlayPreferences) {
        if old.dashboard != new.dashboard || !new.dashboard && old.guide != new.guide {
            *self = Self::default();
        }
    }

    fn probe<T>(
        &mut self,
        pid: u32,
        now: Instant,
        check: impl FnOnce(u32) -> io::Result<Option<T>>,
    ) -> io::Result<Option<T>> {
        if self.pid != pid {
            *self = Self {
                pid,
                ..Self::default()
            };
        }
        if self.failures >= Self::LIMIT || self.retry_at.is_some_and(|at| now < at) {
            return Ok(None);
        }
        let permit = check(pid)?;
        self.retry_at = permit.is_none().then_some(now + PROCESS_CHECK);
        Ok(permit)
    }

    fn failed(&mut self, now: Instant, err: &io::Error) {
        self.failures = if err.kind() == io::ErrorKind::PermissionDenied {
            Self::LIMIT
        } else {
            self.failures + 1
        };
        self.retry_at = Some(now + RETRY_DELAY);
    }

    fn rendered(&mut self, first: Instant, now: Instant) {
        if now.duration_since(first) >= RETRY_DELAY {
            self.failures = 0;
        }
    }

    #[cfg(windows)]
    fn denied_exit(exit: Option<(u32, i32)>) -> Option<(u32, io::Error)> {
        let (pid, super::OPENVR_ACCESS_DENIED) = exit? else {
            return None;
        };
        Some((pid, io::Error::from_raw_os_error(5)))
    }

    #[cfg(windows)]
    fn log_failure(&mut self, engine: &EngineHandle, dashboard: bool, caller: u32, err: io::Error) {
        self.failed(Instant::now(), &err);
        let role = if dashboard { "dashboard" } else { "guide" };
        let state = if self.failures >= Self::LIMIT {
            "paused"
        } else {
            "disconnected"
        };
        engine.push_log(
            LogLevel::Warn,
            "overlay",
            format!(
                "SteamVR {role} {state}: caller PID {caller}, vrserver PID {}: {err}",
                self.pid
            ),
        );
    }
}

#[cfg(not(windows))]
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
    body: &Mutex<BodyCheck>,
    assistant: &Mutex<MeasurementAssistant>,
) {
    let config = dangofbt_state::ConfigStore::new(engine.config_dir());
    let mut preferences = OverlayPreferences::load(&config);
    let mut app = App::new(config);
    app.set_features(&preferences);
    let mut child: Option<OverlayProcess> = None;
    let mut message = Message::default();
    let sandboxed = cfg!(target_os = "linux") && std::env::var_os("FLATPAK_ID").is_some();
    let mut runtime = Runtime::Offline;
    let mut probe_at = Instant::now();
    #[cfg(not(windows))]
    let mut retry_at = None;
    #[cfg(windows)]
    let mut startup = Startup::default();
    let mut send_at = probe_at;
    let mut refresh_at = probe_at;
    let mut body_at = probe_at;
    let mut checking = false;
    let mut assisting = false;
    let mut last = None;
    while !stop.load(Ordering::Acquire) {
        let mut changed = false;
        let mut restart = false;
        for next in updates.try_iter() {
            #[cfg(windows)]
            startup.settings_changed(&preferences, &next);
            restart |= next.dashboard != preferences.dashboard;
            app.set_features(&next);
            preferences = next;
            changed = true;
        }
        let active = body.lock().expect("body check lock").active();
        if checking != active {
            checking = active;
            changed = true;
            body_at = Instant::now();
        }
        let assist_active = assistant.lock().expect("assistant lock").active_vr();
        if assisting != assist_active {
            assisting = assist_active;
            changed = true;
            body_at = Instant::now();
        }
        let guide_closed = !restart && !preferences.dashboard && child.is_some() && app.standby();
        let needed = checking || assisting || !guide_closed && app.needs_helper(engine);
        if restart || !needed && child.is_some() {
            runtime.stop_helper(&mut child);
            last = None;
            message = Message::default();
            #[cfg(not(windows))]
            retry_at.take();
            if matches!(runtime, Runtime::Quitting(_)) {
                app.disconnect();
            }
        }
        if !needed && runtime.park_until_needed() {
            #[cfg(not(windows))]
            retry_at.take();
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
                #[cfg(not(windows))]
                retry_at.take();
            }
            probe_at = now + PROCESS_CHECK;
        }
        if !runtime.can_launch(needed) {
            if checking {
                body.lock().expect("body check lock").waiting();
            }
            if assisting {
                assistant.lock().expect("assistant lock").waiting();
            }
            thread::park_timeout(probe_at.saturating_duration_since(Instant::now()));
            continue;
        }
        #[cfg(not(windows))]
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
                #[cfg(windows)]
                let permit = {
                    let Runtime::Active(SteamSession::Process(pid)) = runtime else {
                        unreachable!("Windows uses the vrserver process");
                    };
                    let Some(permit) = startup.probe(pid, now, try_openvr_start)? else {
                        thread::park_timeout(probe_at.saturating_duration_since(Instant::now()));
                        return Ok(());
                    };
                    permit
                };
                let mut command = overlay_command(exe, preferences.dashboard);
                attach_stderr_log(&mut command, engine.config_dir());
                let process = OverlayProcess::spawn(command)?;
                #[cfg(windows)]
                let process = process.with_permit(permit);
                child = Some(process);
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
                        .is_some_and(|u| app.accepts_since(u, message.controls_revision, click))
                {
                    app.advance(engine, previous, Some(click), now);
                    changed = true;
                } else if assisting
                    && app.standby()
                    && message.update.as_ref().is_some_and(|u| {
                        click.attempt == 0
                            && (message.controls_revision.min(u.revision)..=u.revision)
                                .contains(&click.revision)
                            && u.panel.offers(click.action)
                    })
                    && assistant.lock().expect("assistant lock").handle_action(
                        engine,
                        click.action,
                        now,
                    )
                {
                    changed = true;
                    body_at = now;
                }
            })?;
            #[cfg(windows)]
            if let Some(first) = process.first_report {
                startup.rendered(first, process.render_deadline - REPORT_TIMEOUT);
            }
            while let Some(ev) = process.body_events.pop_front() {
                if assisting && app.standby() {
                    if let BodyInputEvent::Mark(_) = ev
                        && assistant
                            .lock()
                            .expect("assistant lock")
                            .handle_trigger(engine, now)
                    {
                        changed = true;
                        body_at = now;
                    }
                } else {
                    let mut guard = body.lock().expect("body check lock");
                    match ev {
                        BodyInputEvent::Mark(id) => guard.capture(id, now),
                        BodyInputEvent::Tape { id, held } => guard.tape_trigger(id, held, now),
                    }
                }
            }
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
            app.set_notifications_suppressed(checking || assisting);
            if let Some((attempt, panel)) = app.refresh(
                engine,
                &preferences.locale,
                now,
                &mut last,
                changed || now >= refresh_at,
            ) {
                if !checking && !assisting && !preferences.dashboard && app.standby() {
                    return Ok(());
                }
                let keep_body = checking
                    && panel.surface == Surface::Idle
                    && message
                        .update
                        .as_ref()
                        .is_some_and(|u| u.panel.body.is_some());
                let keep_assistant = assisting && app.standby();
                if !keep_body && !keep_assistant && message.set(attempt, panel) {
                    send_at = now;
                }
                refresh_at = now
                    + if app.standby() {
                        PROCESS_CHECK
                    } else {
                        Duration::from_millis(200)
                    };
            }
            if assisting && !app.standby() {
                assistant.lock().expect("assistant lock").suspend_for_app();
            } else if assisting
                && app.standby()
                && (message.update.is_none()
                    || changed
                    || (process.first_report.is_some() && now >= body_at))
            {
                if process.first_report.is_some() {
                    body_at = now + BODY_INTERVAL;
                }
                if let Some(panel) = assistant.lock().expect("assistant lock").tick_panel(
                    engine,
                    &preferences.locale,
                    app.placement(),
                    now,
                ) {
                    if message.set(0, panel) {
                        send_at = now;
                    }
                } else if message.set(
                    0,
                    Panel {
                        surface: Surface::Idle,
                        ..Panel::default()
                    },
                ) {
                    send_at = now;
                }
            } else if checking && now >= body_at {
                body_at = now + BODY_INTERVAL;
                if process.first_report.is_some() && message.sample_body(engine, body, now) {
                    send_at = now;
                }
            }
            if now >= send_at {
                process.send(&message.line)?;
                send_at = now + HEARTBEAT;
            }
            Ok(())
        })();
        if let Err(err) = result {
            if checking {
                body.lock().expect("body check lock").waiting();
            }
            if assisting {
                assistant.lock().expect("assistant lock").waiting();
            }
            #[cfg(not(windows))]
            let had_child = child.is_some();
            #[cfg(windows)]
            let caller = child
                .as_ref()
                .map_or_else(std::process::id, |p| p.child.id());
            let _exit = runtime.stop_helper(&mut child);
            probe_at = Instant::now();
            if matches!(runtime, Runtime::Quitting(_)) {
                app.disconnect();
                #[cfg(not(windows))]
                retry_at.take();
            } else {
                #[cfg(not(windows))]
                {
                    engine.push_log(
                        LogLevel::Warn,
                        "overlay",
                        format!("SteamVR overlay disconnected: {err}"),
                    );
                    retry_at = Some(retry_deadline(retry_at, probe_at, had_child));
                }
                #[cfg(windows)]
                {
                    let (caller, err) = Startup::denied_exit(_exit).unwrap_or((caller, err));
                    startup.log_failure(engine, preferences.dashboard, caller, err);
                }
                app.helper_lost();
            }
            last = None;
            message = Message::default();
            continue;
        }
        if child.is_none() || !checking && !assisting && !preferences.dashboard && app.standby() {
            continue;
        }
        let poll = if (checking || assisting)
            && child.as_ref().is_some_and(|p| p.first_report.is_some())
        {
            body_at
        } else {
            now + CLICK_POLL
        };
        let wake = send_at.min(probe_at).min(refresh_at).min(poll);
        if !stop.load(Ordering::Acquire) {
            thread::park_timeout(wake.saturating_duration_since(Instant::now()));
        }
    }
}

#[derive(Default)]
struct Message {
    update: Option<Update>,
    controls_revision: u64,
    line: Vec<u8>,
}

fn same_controls(a: &Panel, b: &Panel) -> bool {
    a.surface == b.surface
        && a.prompt.title == b.prompt.title
        && a.buttons.len() == b.buttons.len()
        && a.tools.len() == b.tools.len()
        && a.buttons
            .iter()
            .zip(&b.buttons)
            .all(|(x, y)| x.action == y.action)
        && a.tools
            .iter()
            .zip(&b.tools)
            .all(|(x, y)| x.action == y.action)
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
        let same_screen = self
            .update
            .as_ref()
            .is_some_and(|last| last.attempt == attempt && same_controls(&last.panel, &panel));
        let revision = self.update.as_ref().map_or(1, |last| last.revision + 1);
        if !same_screen {
            self.controls_revision = revision;
        }
        let update = Update {
            attempt,
            revision,
            panel,
        };
        self.update = Some(update);
        self.encode();
        true
    }

    fn sample_body(
        &mut self,
        engine: &EngineHandle,
        body: &Mutex<BodyCheck>,
        now: Instant,
    ) -> bool {
        let Some(update) = &mut self.update else {
            return false;
        };
        let busy = update.panel.surface != Surface::Idle;
        let had_body = update.panel.body.is_some();
        let frame = update.panel.body.get_or_insert_default();
        if !body
            .lock()
            .expect("body check lock")
            .fill(engine, busy, now, frame)
        {
            update.panel.body = None;
            if !had_body {
                return false;
            }
        }
        update.revision += 1;
        self.encode();
        true
    }

    fn encode(&mut self) {
        self.line.clear();
        serde_json::to_writer(
            &mut self.line,
            self.update.as_ref().expect("current update"),
        )
        .expect("prompt contains only strings and integers");
        self.line.push(b'\n');
    }
}

const REPORT_TIMEOUT: Duration = Duration::from_secs(4);

enum BodyInputEvent {
    Mark(u64),
    Tape { id: u64, held: bool },
}

#[cfg(windows)]
struct ChildJob(HANDLE);

#[cfg(windows)]
impl ChildJob {
    fn bind(child: &Child) -> Option<Self> {
        // SAFETY: Creates an anonymous Job Object with `KILL_ON_JOB_CLOSE` and assigns
        // `child` to it so the overlay helper cannot outlive the parent desktop process.
        unsafe {
            let job = CreateJobObjectW(None, None).ok()?;
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let info_size =
                u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                    .expect("job info size fits u32");
            if SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                info_size,
            )
            .is_err()
                || AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())).is_err()
            {
                let _ = CloseHandle(job);
                return None;
            }
            Some(Self(job))
        }
    }
}

#[cfg(windows)]
impl Drop for ChildJob {
    fn drop(&mut self) {
        // SAFETY: `self.0` is an owned Job Object handle created by `CreateJobObjectW`.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

struct OverlayProcess {
    child: Child,
    #[cfg(windows)]
    _job: Option<ChildJob>,
    body_events: VecDeque<BodyInputEvent>,
    partial: Vec<u8>,
    window: Option<window::WindowRestore>,
    render_deadline: Instant,
    #[cfg(windows)]
    permit: Option<OpenVrStartup>,
    first_report: Option<Instant>,
}

impl OverlayProcess {
    fn spawn(mut command: Command) -> io::Result<Self> {
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        #[cfg(windows)]
        let _job = ChildJob::bind(&child);
        let process = Self {
            child,
            #[cfg(windows)]
            _job,
            partial: Vec::new(),
            body_events: VecDeque::new(),
            window: None,
            // Allow a cold OpenVR connection before expecting regular render-loop reports.
            render_deadline: Instant::now() + Duration::from_secs(10),
            #[cfg(windows)]
            permit: None,
            first_report: None,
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

    #[cfg(windows)]
    fn with_permit(mut self, permit: OpenVrStartup) -> Self {
        self.permit = Some(permit);
        self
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
                        Ok(ClientEvent::BodyMark { body_mark }) => {
                            self.body_events.push_back(BodyInputEvent::Mark(body_mark));
                        }
                        Ok(ClientEvent::BodyTape { body_tape, held }) => {
                            self.body_events.push_back(BodyInputEvent::Tape {
                                id: body_tape,
                                held,
                            });
                        }
                        Ok(ClientEvent::Dashboard {
                            dashboard_open: open,
                        }) => {
                            let now = Instant::now();
                            self.render_deadline = now + REPORT_TIMEOUT;
                            self.first_report.get_or_insert(now);
                            #[cfg(windows)]
                            drop(self.permit.take());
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
            let pid = process.child.id();
            let result = runtime.stop_helper(&mut Some(process));
            assert_eq!(result, Some((pid, code)));
            result
        };

        let mut runtime = Runtime::Offline;
        for session in [SteamSession::Process(10), SteamSession::Driver] {
            runtime.observe(Some(session));
            assert!(runtime.can_launch(true));
            for code in [0, 42] {
                exit(&mut runtime, code);
                assert!(runtime.can_launch(true));
            }
            #[cfg(windows)]
            {
                let denied = exit(&mut runtime, super::super::OPENVR_ACCESS_DENIED);
                let (_, err) = Startup::denied_exit(denied).unwrap();
                assert_eq!(err.raw_os_error(), Some(5));
                let mut startup = Startup::default();
                let now = Instant::now();
                startup.probe(10, now, |pid| Ok(Some(pid))).unwrap();
                startup.failed(now, &err);
                let later = now + Duration::from_secs(60);
                assert_eq!(startup.probe(10, later, |pid| Ok(Some(pid))).unwrap(), None);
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
    fn only_a_new_server_or_disabling_the_affected_feature_clears_denial() {
        let preferences = |dashboard, guide| OverlayPreferences {
            dashboard,
            guide,
            tracker_alerts: true,
            hid_tracker_alerts: false,
            low_battery_alerts: true,
            locale: "en".into(),
        };
        let now = Instant::now();
        let later = now + Duration::from_secs(60);
        for (dashboard, guide) in [(true, false), (true, true), (false, true)] {
            let mut startup = Startup::default();
            let enabled = preferences(dashboard, guide);
            let disabled = preferences(false, false);
            let err = startup
                .probe::<()>(10, now, |_| Err(io::ErrorKind::PermissionDenied.into()))
                .unwrap_err();
            startup.failed(now, &err);
            startup.settings_changed(&enabled, &enabled);
            if dashboard {
                startup.settings_changed(&enabled, &preferences(true, !guide));
            }
            assert_eq!(startup.probe(10, later, |pid| Ok(Some(pid))).unwrap(), None);
            startup.settings_changed(&enabled, &disabled);
            startup.settings_changed(&disabled, &enabled);
            let ready = |pid| Ok(Some(pid));
            assert_eq!(startup.probe(10, later, ready).unwrap(), Some(10));
            startup.failed(later, &err);
            assert_eq!(startup.probe(11, later, ready).unwrap(), Some(11));
        }
    }

    #[test]
    fn idle_guide_parks_without_clearing_the_active_guides_failure_budget() {
        let mut startup = Startup::default();
        let mut runtime = Runtime::Offline;
        let session = SteamSession::Process(10);
        let mut now = Instant::now();
        for _ in 0..3 {
            runtime.observe(Some(session));
            assert!(runtime.can_launch(true));
            assert_eq!(
                startup.probe(10, now, |pid| Ok(Some(pid))).unwrap(),
                Some(10)
            );
            startup.failed(now, &io::ErrorKind::TimedOut.into());
            assert!(!runtime.can_launch(false));
            assert!(runtime.park_until_needed());
            now += RETRY_DELAY;
        }
        runtime.observe(Some(session));
        assert!(runtime.can_launch(true));
        assert_eq!(startup.probe(10, now, |pid| Ok(Some(pid))).unwrap(), None);
    }

    #[test]
    fn waiting_does_not_consume_attempts_and_one_render_cannot_hide_a_crash_loop() {
        let mut startup = Startup::default();
        let mut now = Instant::now();
        let ready = |pid| Ok(Some(pid));
        for _ in 0..5 {
            assert_eq!(startup.probe::<()>(10, now, |_| Ok(None)).unwrap(), None);
            assert_eq!(startup.probe(10, now, ready).unwrap(), None);
            now += PROCESS_CHECK;
        }
        for _ in 0..3 {
            assert_eq!(startup.probe(10, now, ready).unwrap(), Some(10));
            startup.rendered(now, now);
            startup.failed(now, &io::ErrorKind::BrokenPipe.into());
            assert_eq!(startup.probe(10, now + HEARTBEAT, ready).unwrap(), None);
            now += RETRY_DELAY;
        }
        assert_eq!(startup.probe(10, now, ready).unwrap(), None);
        assert_eq!(startup.probe(11, now, ready).unwrap(), Some(11));
        for _ in 0..4 {
            startup.rendered(now, now + Duration::from_secs(5));
            now += Duration::from_secs(5);
            startup.failed(now, &io::ErrorKind::TimedOut.into());
            now += RETRY_DELAY;
            assert_eq!(startup.probe(11, now, ready).unwrap(), Some(11));
        }
    }

    #[test]
    #[cfg(not(windows))]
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
        assert!(child.first_report.is_some());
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

    #[test]
    fn overlay_stderr_is_captured_to_log_file_and_truncated_when_oversized() {
        const STDERR_LINE: &str = "DANGOFBT_TEST_OVERLAY_STDERR";
        if let Ok(line) = std::env::var(STDERR_LINE) {
            // Write to fd 2 directly; libtest captures eprintln! in-process unless --nocapture is set.
            writeln!(io::stderr(), "{line}").expect("write stderr");
            return;
        }
        let config_dir = std::env::temp_dir().join(format!(
            "dangofbt-overlay-stderr-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let log_path = config_dir.join("logs").join(OVERLAY_LOG_FILE);

        let run_child = |message: &str| {
            let mut command = Command::new(std::env::current_exe().expect("test executable"));
            command
                .args([
                    "--exact",
                    "overlay::supervisor::tests::overlay_stderr_is_captured_to_log_file_and_truncated_when_oversized",
                ])
                .env(STDERR_LINE, message);
            attach_stderr_log(&mut command, &config_dir);
            let mut process = OverlayProcess::spawn(command).expect("spawn stderr helper");
            let status = process
                .wait_for_exit(Duration::from_secs(5))
                .expect("wait stderr helper")
                .expect("stderr helper did not exit");
            assert!(status.success());
        };

        run_child("Dashboard capture open: window handle unavailable");
        let content = std::fs::read_to_string(&log_path).expect("read overlay log");
        assert!(content.contains("Dashboard capture open: window handle unavailable"));

        std::fs::write(&log_path, vec![b'x'; OVERLAY_LOG_MAX_BYTES as usize + 64]).unwrap();
        run_child("fresh after truncate");
        let truncated = std::fs::read_to_string(&log_path).expect("read truncated overlay log");
        assert!(truncated.contains("fresh after truncate"));
        assert!((truncated.len() as u64) < OVERLAY_LOG_MAX_BYTES);

        let _ = std::fs::remove_dir_all(&config_dir);
    }
}
