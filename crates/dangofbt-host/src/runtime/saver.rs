use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use dangofbt_engine::{AsyncOutcome, ProfileEditOp, ProfileIoFailure, SessionHandoff, WorldInput};
use dangofbt_host_core::{Control, HostResult, ServerLogBuffer};
use dangofbt_state::{ConfigError, ConfigStore, PersistentSnapshot, SettingsProfile, UserProfile};

const SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const MAX_SAVE_DELAY: Duration = Duration::from_secs(2);

pub(super) const SESSION_HANDOFF_FILE: &str = "session_handoff.json";
static NEXT_HANDOFF_TEMP: AtomicU64 = AtomicU64::new(1);

pub(super) enum SaveJob {
    Handoff(Option<SessionHandoff>),
    StepRecording(Box<dangofbt_engine::StepRecording>),
    Snapshot(PersistentSnapshot),
    Flush(mpsc::SyncSender<Result<(), String>>),
    Barrier(mpsc::SyncSender<Result<(), String>>),
    EditProfile {
        ticket_id: NonZeroU64,
        op: ProfileEditOp,
    },
    ImportConfig {
        ticket_id: NonZeroU64,
        snapshot: Box<PersistentSnapshot>,
        extra_settings_profiles: BTreeMap<String, SettingsProfile>,
        extra_user_profiles: BTreeMap<String, UserProfile>,
    },
}

struct SaveQueueInner {
    jobs: VecDeque<SaveJob>,
    closed: bool,
    saver_done: bool,
    paused: bool,
    allow_import_config: bool,
    final_error: Option<String>,
}

struct SaveQueue {
    state: Mutex<SaveQueueInner>,
    ready: Condvar,
    done: Condvar,
}

pub(super) struct SaveSender(Arc<SaveQueue>);

pub(super) struct SaveReceiver(Arc<SaveQueue>);

#[derive(Clone)]
pub(super) struct SaveFlusher(Arc<SaveQueue>);

/// RAII guard holding the persistence worker paused after flushing queued writes.
///
/// Dropping this guard always resumes the saver thread so errors or panics cannot deadlock.
pub struct PersistenceLockGuard {
    queue: Option<Arc<SaveQueue>>,
}

impl fmt::Debug for PersistenceLockGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersistenceLockGuard")
            .field("active", &self.queue.is_some())
            .finish()
    }
}

impl Drop for PersistenceLockGuard {
    fn drop(&mut self) {
        if let Some(queue) = self.queue.take() {
            let mut state = queue.state.lock().expect("save queue lock poisoned");
            state.paused = false;
            state.allow_import_config = false;
            queue.ready.notify_all();
        }
    }
}

impl fmt::Debug for SaveFlusher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveFlusher").finish_non_exhaustive()
    }
}

pub(super) fn save_queue() -> (SaveSender, SaveReceiver, SaveFlusher) {
    let queue = Arc::new(SaveQueue {
        state: Mutex::new(SaveQueueInner {
            jobs: VecDeque::new(),
            closed: false,
            saver_done: false,
            paused: false,
            allow_import_config: false,
            final_error: None,
        }),
        ready: Condvar::new(),
        done: Condvar::new(),
    });
    (
        SaveSender(Arc::clone(&queue)),
        SaveReceiver(Arc::clone(&queue)),
        SaveFlusher(queue),
    )
}

impl SaveFlusher {
    /// Forces any debounced or queued persistence jobs to complete on disk before returning.
    pub(super) fn flush(&self) -> io::Result<()> {
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut state = self.0.state.lock().expect("save queue lock poisoned");
            if state.saver_done {
                return if state.closed {
                    match &state.final_error {
                        Some(err) => Err(io::Error::other(err.clone())),
                        None => Ok(()),
                    }
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "config saver stopped",
                    ))
                };
            }
            if state.closed {
                while !state.saver_done {
                    state = self.0.done.wait(state).expect("save queue lock poisoned");
                }
                return match &state.final_error {
                    Some(err) => Err(io::Error::other(err.clone())),
                    None => Ok(()),
                };
            }
            state.jobs.push_back(SaveJob::Flush(tx));
            self.0.ready.notify_all();
        }
        rx.recv()
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "config saver stopped"))?
            .map_err(io::Error::other)
    }

    /// Flushes queued persistence jobs and pauses the saver thread until the guard drops.
    pub(super) fn lock_persistence(&self) -> io::Result<PersistenceLockGuard> {
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut state = self.0.state.lock().expect("save queue lock poisoned");
            if state.saver_done {
                return if state.closed {
                    match &state.final_error {
                        Some(err) => Err(io::Error::other(err.clone())),
                        None => Ok(PersistenceLockGuard { queue: None }),
                    }
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "config saver stopped",
                    ))
                };
            }
            if state.closed {
                while !state.saver_done {
                    state = self.0.done.wait(state).expect("save queue lock poisoned");
                }
                return match &state.final_error {
                    Some(err) => Err(io::Error::other(err.clone())),
                    None => Ok(PersistenceLockGuard { queue: None }),
                };
            }
            state.jobs.push_back(SaveJob::Barrier(tx));
            self.0.ready.notify_all();
        }
        rx.recv()
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "config saver stopped"))?
            .map_err(io::Error::other)?;
        Ok(PersistenceLockGuard {
            queue: Some(Arc::clone(&self.0)),
        })
    }

    /// Temporarily permits a single `SaveJob::ImportConfig` through an active persistence lock.
    pub(super) fn with_import_config_allowed<R>(
        &self,
        guard: &PersistenceLockGuard,
        run: impl FnOnce() -> R,
    ) -> R {
        let active = guard
            .queue
            .as_ref()
            .is_some_and(|queue| Arc::ptr_eq(queue, &self.0));
        struct Reset<'a>(&'a SaveQueue, bool);
        impl Drop for Reset<'_> {
            fn drop(&mut self) {
                if self.1 {
                    let mut state = self.0.state.lock().expect("save queue lock poisoned");
                    state.allow_import_config = false;
                    self.0.ready.notify_all();
                }
            }
        }
        if active {
            let mut state = self.0.state.lock().expect("save queue lock poisoned");
            state.allow_import_config = true;
            self.0.ready.notify_all();
        }
        let _reset = Reset(&self.0, active);
        run()
    }
}

impl SaveSender {
    pub(super) fn send(&self, job: SaveJob) -> Result<(), ()> {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        if state.closed {
            return Err(());
        }
        if let SaveJob::Snapshot(newer) = job {
            if let Some(SaveJob::Snapshot(older)) = state.jobs.back_mut()
                && newer.global().selected_settings_profile
                    == older.global().selected_settings_profile
                && newer.global().selected_user_profile == older.global().selected_user_profile
            {
                *older = newer;
                self.0.ready.notify_one();
                return Ok(());
            }
            state.jobs.push_back(SaveJob::Snapshot(newer));
        } else {
            state.jobs.push_back(job);
        }
        self.0.ready.notify_one();
        Ok(())
    }
}

impl Drop for SaveSender {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        state.closed = true;
        self.0.ready.notify_all();
    }
}

impl Drop for SaveReceiver {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        state.saver_done = true;
        state.jobs.clear();
        self.0.done.notify_all();
    }
}

impl SaveReceiver {
    fn recv(&self) -> Option<SaveJob> {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        loop {
            if let Some(job) = state.jobs.pop_front() {
                return Some(job);
            }
            if state.closed {
                return None;
            }
            state = self.0.ready.wait(state).expect("save queue lock poisoned");
        }
    }

    fn recv_timeout(&self, timeout: Duration) -> Option<SaveJob> {
        let deadline = Instant::now() + timeout;
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        loop {
            if let Some(job) = state.jobs.pop_front() {
                return Some(job);
            }
            if state.closed {
                return None;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return None;
            }
            let (next, wait_res) = self
                .0
                .ready
                .wait_timeout(state, remaining)
                .expect("save queue lock poisoned");
            state = next;
            if wait_res.timed_out() {
                return state.jobs.pop_front();
            }
        }
    }
    fn set_final_error(&self, error: String) {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        state.final_error = Some(error);
    }

    fn pause_for_import(
        &self,
        reply: mpsc::SyncSender<Result<(), String>>,
        store: &ConfigStore,
        control: &Control,
        saver_state: &mut SaverState,
    ) {
        let mut state = self.0.state.lock().expect("save queue lock poisoned");
        state.paused = true;
        if reply.send(Ok(())).is_err() {
            state.paused = false;
            return;
        }
        while state.paused {
            if state.allow_import_config
                && let Some(pos) = state
                    .jobs
                    .iter()
                    .position(|job| matches!(job, SaveJob::ImportConfig { .. }))
            {
                let mut deferred_prefix: Vec<SaveJob> = state.jobs.drain(..pos).collect();
                let Some(SaveJob::ImportConfig {
                    ticket_id,
                    snapshot,
                    extra_settings_profiles,
                    extra_user_profiles,
                }) = state.jobs.pop_front()
                else {
                    unreachable!("verified ImportConfig at pos");
                };
                state.allow_import_config = false;
                drop(state);

                let ok = execute_import_config(
                    store,
                    control,
                    ticket_id,
                    &snapshot,
                    extra_settings_profiles,
                    extra_user_profiles,
                    saver_state,
                );

                let mut rejected_edits = Vec::new();
                state = self.0.state.lock().expect("save queue lock poisoned");
                if ok {
                    for job in deferred_prefix.drain(..).rev() {
                        match job {
                            SaveJob::Snapshot(_) => {}
                            SaveJob::EditProfile { ticket_id, .. } => {
                                rejected_edits.push(ticket_id);
                            }
                            other => state.jobs.push_front(other),
                        }
                    }
                } else {
                    for job in deferred_prefix.into_iter().rev() {
                        state.jobs.push_front(job);
                    }
                }
                if !rejected_edits.is_empty() {
                    drop(state);
                    for ticket_id in rejected_edits.into_iter().rev() {
                        let _ = control.admit(
                            WorldInput::AsyncCompleted(AsyncOutcome::ProfileEdited {
                                ticket_id,
                                result: Err(ProfileIoFailure::DiskIo),
                            }),
                            true,
                        );
                    }
                    state = self.0.state.lock().expect("save queue lock poisoned");
                }
                continue;
            }
            state = self.0.ready.wait(state).expect("save queue lock poisoned");
        }
    }
}

struct UnsavedSnapshot {
    snapshot: PersistentSnapshot,
    error: ConfigError,
    can_retry: bool,
}

#[derive(Default)]
struct SaverState {
    unsaved: Vec<UnsavedSnapshot>,
    last_error: Option<String>,
    import_error: Option<ConfigError>,
}

impl SaverState {
    fn refresh_last_error(&mut self) {
        self.last_error = self
            .unsaved
            .last()
            .map(|entry| format_config_error(&entry.error));
    }

    fn mark_unsaved_non_retryable(&mut self) {
        for entry in &mut self.unsaved {
            entry.can_retry = false;
        }
    }
}

struct SaverExit(Arc<Control>);

impl Drop for SaverExit {
    fn drop(&mut self) {
        self.0.mark_saver_stopped();
    }
}

fn format_config_error(err: &ConfigError) -> String {
    use std::error::Error as _;
    let mut detail = err.to_string();
    if let Some(source) = err.source() {
        let source_text = source.to_string();
        if !detail.contains(&source_text) {
            detail.push_str(": ");
            detail.push_str(&source_text);
        }
    }
    if let Some(path) = err.path() {
        let path_str = path.display().to_string();
        if !detail.contains(&path_str) {
            detail = format!("{path_str}: {detail}");
        }
    }
    detail
}

fn classify_profile_io_error(err: &ConfigError) -> ProfileIoFailure {
    use std::error::Error as _;
    if let Some(io_err) = err.source().and_then(|s| s.downcast_ref::<io::Error>()) {
        return match io_err.kind() {
            io::ErrorKind::AlreadyExists => ProfileIoFailure::AlreadyExists,
            io::ErrorKind::NotFound => ProfileIoFailure::NotFound,
            _ => ProfileIoFailure::DiskIo,
        };
    }
    if err.source().is_some() {
        ProfileIoFailure::InvalidDocument
    } else {
        ProfileIoFailure::DiskIo
    }
}

fn coalesce_and_save_snapshot(
    store: &ConfigStore,
    jobs: &SaveReceiver,
    control: &Control,
    mut snapshot: PersistentSnapshot,
    carried: &mut Option<SaveJob>,
    saver_state: &mut SaverState,
) -> AsyncOutcome {
    let cap = Instant::now() + MAX_SAVE_DELAY;
    let mut due = Instant::now() + SAVE_DEBOUNCE;
    while let Some(next) = jobs.recv_timeout(due.saturating_duration_since(Instant::now())) {
        match next {
            SaveJob::Snapshot(newer)
                if newer.global().selected_settings_profile
                    == snapshot.global().selected_settings_profile
                    && newer.global().selected_user_profile
                        == snapshot.global().selected_user_profile
                    && Instant::now() < cap =>
            {
                snapshot = newer;
                due = (Instant::now() + SAVE_DEBOUNCE).min(cap);
            }
            barrier => {
                *carried = Some(barrier);
                break;
            }
        }
    }
    let result = store.save(&snapshot);
    let ok = result.is_ok();
    let global = snapshot.global();
    // A full snapshot supersedes a failed write only for the same pair of profiles.
    saver_state.unsaved.retain(|entry| {
        let prev = entry.snapshot.global();
        prev.selected_settings_profile != global.selected_settings_profile
            || prev.selected_user_profile != global.selected_user_profile
    });
    // Older failed snapshots from other profile pairs must not overwrite a newer selector.
    saver_state.mark_unsaved_non_retryable();
    let revision = snapshot.revision();
    if let Err(failure) = result {
        control.record_failed_save_revision(revision);
        let detail = format_config_error(&failure);
        control
            .logs()
            .error("config", format!("Failed to save configuration: {detail}"));
        saver_state.unsaved.push(UnsavedSnapshot {
            snapshot,
            error: failure,
            can_retry: true,
        });
        saver_state.last_error = Some(detail);
    } else {
        saver_state.refresh_last_error();
    }
    AsyncOutcome::ConfigSaved {
        durable_revision: revision,
        ok,
    }
}

fn retry_unsaved_snapshots(
    store: &ConfigStore,
    control: &Control,
    saver_state: &mut SaverState,
) -> Result<(), String> {
    let pending = std::mem::take(&mut saver_state.unsaved);
    for mut entry in pending {
        if !entry.can_retry {
            saver_state.unsaved.push(entry);
            continue;
        }
        match store.save(&entry.snapshot) {
            Ok(()) => {
                let _ = control.admit(
                    WorldInput::AsyncCompleted(AsyncOutcome::ConfigSaved {
                        durable_revision: entry.snapshot.revision(),
                        ok: true,
                    }),
                    true,
                );
            }
            Err(failure) => {
                control.record_failed_save_revision(entry.snapshot.revision());
                control.logs().error(
                    "config",
                    format!(
                        "Failed to save configuration: {}",
                        format_config_error(&failure)
                    ),
                );
                entry.error = failure;
                saver_state.unsaved.push(entry);
            }
        }
    }
    saver_state.refresh_last_error();
    match saver_state.last_error.as_ref() {
        Some(err) => Err(err.clone()),
        None => Ok(()),
    }
}

fn dispatch_profile_edit<'a>(
    store: &ConfigStore,
    op: &'a ProfileEditOp,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'a str,
    Result<(), ConfigError>,
) {
    match op {
        ProfileEditOp::CreateSettings(name) => (
            "settings",
            "create",
            "Created",
            name.as_ref(),
            store.create_settings_profile(name),
        ),
        ProfileEditOp::CreateUser(name) => (
            "user",
            "create",
            "Created",
            name.as_ref(),
            store.create_user_profile(name),
        ),
        ProfileEditOp::DeleteSettings(name) => (
            "settings",
            "delete",
            "Deleted",
            name.as_ref(),
            store.delete_settings_profile(name),
        ),
        ProfileEditOp::DeleteUser(name) => (
            "user",
            "delete",
            "Deleted",
            name.as_ref(),
            store.delete_user_profile(name),
        ),
        ProfileEditOp::DuplicateSettings { name, profile } => (
            "settings",
            "duplicate",
            "Duplicated",
            name.as_ref(),
            store.duplicate_settings_profile(name, profile),
        ),
        ProfileEditOp::DuplicateUser { name, profile } => (
            "user",
            "duplicate",
            "Duplicated",
            name.as_ref(),
            store.duplicate_user_profile(name, profile),
        ),
        ProfileEditOp::RenameSettings {
            old_name,
            new_name,
            active_global,
            active_profile,
        } => (
            "settings",
            "rename",
            "Renamed",
            new_name.as_ref(),
            store.rename_settings_profile(
                old_name,
                new_name,
                active_global.as_ref(),
                active_profile.as_deref(),
            ),
        ),
        ProfileEditOp::RenameUser {
            old_name,
            new_name,
            active_global,
            active_profile,
        } => (
            "user",
            "rename",
            "Renamed",
            new_name.as_ref(),
            store.rename_user_profile(
                old_name,
                new_name,
                active_global.as_ref(),
                active_profile.as_deref(),
            ),
        ),
    }
}

fn execute_profile_edit(
    store: &ConfigStore,
    control: &Control,
    ticket_id: NonZeroU64,
    op: ProfileEditOp,
) {
    let (kind, action, past_action, name, result) = dispatch_profile_edit(store, &op);
    let io_result = match &result {
        Ok(()) => {
            control
                .logs()
                .info("config", format!("{past_action} {kind} profile '{name}'"));
            Ok(())
        }
        Err(err) => {
            control.logs().warn(
                "config",
                format!(
                    "Failed to {action} {kind} profile '{name}': {}",
                    format_config_error(err)
                ),
            );
            Err(classify_profile_io_error(err))
        }
    };
    let _ = control.admit(
        WorldInput::AsyncCompleted(AsyncOutcome::ProfileEdited {
            ticket_id,
            result: io_result,
        }),
        true,
    );
}

fn execute_import_config(
    store: &ConfigStore,
    control: &Control,
    ticket_id: NonZeroU64,
    snapshot: &PersistentSnapshot,
    extra_settings_profiles: BTreeMap<String, SettingsProfile>,
    extra_user_profiles: BTreeMap<String, UserProfile>,
    saver_state: &mut SaverState,
) -> bool {
    let mut import_result = Ok(());
    for (name, profile) in extra_settings_profiles {
        if let Err(err) = store.save_settings_profile(&name, &profile) {
            import_result = Err(err);
            break;
        }
    }
    if import_result.is_ok() {
        for (name, profile) in extra_user_profiles {
            if let Err(err) = store.save_user_profile(&name, &profile) {
                import_result = Err(err);
                break;
            }
        }
    }
    if import_result.is_ok() {
        import_result = store.save(snapshot);
    }
    let ok = import_result.is_ok();
    if let Err(failure) = import_result {
        control.logs().error(
            "config",
            format!("Failed to persist imported configuration: {failure}"),
        );
        saver_state.import_error.get_or_insert(failure);
    } else {
        let global = snapshot.global();
        saver_state.unsaved.retain(|entry| {
            let prev = entry.snapshot.global();
            prev.selected_settings_profile != global.selected_settings_profile
                || prev.selected_user_profile != global.selected_user_profile
        });
        saver_state.mark_unsaved_non_retryable();
        saver_state.refresh_last_error();
    }
    let _ = control.admit(WorldInput::ConfigImported { ticket_id, ok }, true);
    ok
}

pub(super) fn save_handoff(
    config_dir: &Path,
    handoff: Option<SessionHandoff>,
    logs: &ServerLogBuffer,
) {
    let path = config_dir.join(SESSION_HANDOFF_FILE);
    let Some(handoff) = handoff else {
        if let Err(err) = fs::remove_file(&path)
            && err.kind() != io::ErrorKind::NotFound
        {
            logs.warn(
                "host",
                format!("Failed to remove {}: {err}", path.display()),
            );
        }
        return;
    };
    if let Err(err) = fs::create_dir_all(config_dir) {
        logs.warn(
            "host",
            format!(
                "Failed to create config dir {} for session handoff: {err}",
                config_dir.display()
            ),
        );
        return;
    }
    let bytes = handoff.to_json();
    let serial = NEXT_HANDOFF_TEMP.fetch_add(1, Ordering::Relaxed);
    let temp = config_dir.join(format!(
        "{SESSION_HANDOFF_FILE}.tmp-{}-{serial}",
        std::process::id()
    ));
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .and_then(|mut file| {
            file.write_all(bytes.as_bytes())?;
            file.sync_all()
        });
    if let Err(err) = written.and_then(|()| fs::rename(&temp, &path)) {
        logs.warn("host", format!("Failed to write {}: {err}", path.display()));
        let _ = fs::remove_file(&temp);
    }
}

pub(super) fn run_saver(
    store: ConfigStore,
    jobs: SaveReceiver,
    control: Arc<Control>,
) -> HostResult<()> {
    let _exit = SaverExit(Arc::clone(&control));
    let mut saver_state = SaverState::default();
    let mut carried = None;
    while let Some(job) = carried.take().or_else(|| jobs.recv()) {
        match job {
            SaveJob::Handoff(handoff) => save_handoff(store.directory(), handoff, control.logs()),
            SaveJob::StepRecording(recording) => {
                crate::step_recording::save(store.directory(), &recording, control.logs());
            }
            SaveJob::Snapshot(snapshot) => {
                let outcome = coalesce_and_save_snapshot(
                    &store,
                    &jobs,
                    &control,
                    snapshot,
                    &mut carried,
                    &mut saver_state,
                );
                let _ = control.admit(WorldInput::AsyncCompleted(outcome), true);
            }
            SaveJob::Flush(reply) => {
                let result = retry_unsaved_snapshots(&store, &control, &mut saver_state);
                let _ = reply.send(result);
            }
            SaveJob::Barrier(reply) => {
                if let Err(err) = retry_unsaved_snapshots(&store, &control, &mut saver_state) {
                    let _ = reply.send(Err(err));
                    continue;
                }
                jobs.pause_for_import(reply, &store, &control, &mut saver_state);
            }
            SaveJob::EditProfile { ticket_id, op } => {
                saver_state.mark_unsaved_non_retryable();
                execute_profile_edit(&store, &control, ticket_id, op);
            }
            SaveJob::ImportConfig {
                ticket_id,
                snapshot,
                extra_settings_profiles,
                extra_user_profiles,
            } => {
                let _ = execute_import_config(
                    &store,
                    &control,
                    ticket_id,
                    &snapshot,
                    extra_settings_profiles,
                    extra_user_profiles,
                    &mut saver_state,
                );
            }
        }
    }
    let final_err = saver_state
        .import_error
        .or_else(|| saver_state.unsaved.pop().map(|entry| entry.error));
    if let Some(ref error) = final_err {
        jobs.set_final_error(format_config_error(error));
    }
    final_err.map_or(Ok(()), |error| Err(error.into()))
}

#[cfg(test)]
#[test]
fn failed_save_reports_latest_snapshot_revision() {
    use crate::runtime::RunningServer;
    use dangofbt_domain::{Command, Revision};
    use dangofbt_host_core::HostOptions;
    use std::fs;

    let dir = std::env::temp_dir().join(format!("dangofbt-save-failure-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();
    assert_eq!(engine.failed_save_revision(), Revision(0));

    let selector = dir.join("global.json");
    fs::remove_file(&selector).unwrap();
    fs::create_dir(selector).unwrap();
    for eye_height_metres in [1.64, 1.72] {
        engine
            .submit(Command::SetUserEyeHeight {
                eye_height_metres,
                epoch: engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
    }
    let result = server.shutdown();
    fs::remove_dir_all(dir).unwrap();
    assert!(result.is_err());
    let target = engine.persistent_snapshot().revision();
    assert!(target > Revision(0));
    assert_eq!(engine.failed_save_revision(), target);
    assert!(engine.latest_overview().durable_revision < target);
}

#[cfg(test)]
#[test]
fn flush_persistence_commits_debounced_snapshot_immediately() {
    use crate::runtime::RunningServer;
    use dangofbt_domain::Command;
    use dangofbt_host_core::HostOptions;
    use std::fs;
    use std::time::{Duration, Instant};

    let dir =
        std::env::temp_dir().join(format!("dangofbt-flush-persistence-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();

    let started = Instant::now();
    engine
        .submit(Command::SetUserEyeHeight {
            eye_height_metres: 1.77,
            epoch: engine.latest_overview().profile_epoch,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    engine.flush_persistence().unwrap();
    assert!(
        started.elapsed() < Duration::from_millis(450),
        "flush_persistence should bypass the 500 ms save debounce"
    );

    let reloaded = ConfigStore::new(&dir).load().unwrap();
    assert!(
        (reloaded.user().user_height - 1.77).abs() < 1e-4,
        "expected flushed eye height 1.77 on disk, got {}",
        reloaded.user().user_height
    );

    server.shutdown().unwrap();
    // Outlived handle stays safe after shutdown drains the saver.
    engine.flush_persistence().unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn flush_persistence_reports_write_failure_and_clears_after_superseding_save() {
    use crate::runtime::RunningServer;
    use dangofbt_domain::Command;
    use dangofbt_host_core::HostOptions;
    use std::fs;

    let dir = std::env::temp_dir().join(format!(
        "dangofbt-flush-failure-recovery-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();

    // Block global.json writes by replacing it with a directory.
    let selector = dir.join("global.json");
    fs::remove_file(&selector).unwrap();
    fs::create_dir(&selector).unwrap();

    engine
        .submit(Command::SetUserEyeHeight {
            eye_height_metres: 1.66,
            epoch: engine.latest_overview().profile_epoch,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    // Persistence failure must propagate from flush_persistence and lock_persistence_for_import.
    assert!(
        engine.flush_persistence().is_err(),
        "flush_persistence must return Err when disk persistence fails"
    );
    assert!(
        engine.lock_persistence_for_import().is_err(),
        "lock_persistence_for_import must fail while persistence has unresolved errors"
    );

    // Clear the blocker and submit a superseding edit; flush_persistence must recover cleanly.
    fs::remove_dir(&selector).unwrap();
    engine
        .submit(Command::SetUserEyeHeight {
            eye_height_metres: 1.84,
            epoch: engine.latest_overview().profile_epoch,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    engine.flush_persistence().unwrap();

    let reloaded = ConfigStore::new(&dir).load().unwrap();
    assert!((reloaded.user().user_height - 1.84).abs() < 1e-4);

    server.shutdown().unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn persistence_lock_pauses_debounced_writes_until_drop_and_allows_locked_import() {
    use crate::runtime::RunningServer;
    use dangofbt_domain::Command;
    use dangofbt_engine::ImportedConfigPayload;
    use dangofbt_host_core::HostOptions;
    use std::fs;
    use std::thread;
    use std::time::Duration;

    let dir =
        std::env::temp_dir().join(format!("dangofbt-persistence-lock-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    let engine = server.handle();

    let initial_height = ConfigStore::new(&dir).load().unwrap().user().user_height;
    let guard = engine.lock_persistence_for_import().unwrap();

    // Submit a racing edit while the persistence worker is paused past its 500 ms debounce.
    engine
        .submit(Command::SetUserEyeHeight {
            eye_height_metres: 1.94,
            epoch: engine.latest_overview().profile_epoch,
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    thread::sleep(Duration::from_millis(650));

    // Disk must NOT have been mutated by the paused saver thread.
    let on_disk_while_locked = ConfigStore::new(&dir).load().unwrap();
    assert!(
        (on_disk_while_locked.user().user_height - initial_height).abs() < 1e-4
            && (on_disk_while_locked.user().user_height - 1.94).abs() > 0.1,
        "paused saver unexpectedly mutated disk height from {initial_height} to {}",
        on_disk_while_locked.user().user_height
    );

    // Reloading through import_config_locked supersedes the pre-import snapshot without deadlock.
    let mut restored_user = UserProfile::default();
    restored_user.set_user_height(1.89).unwrap();
    let snap = engine.persistent_snapshot();
    engine
        .import_config_locked(
            &guard,
            ImportedConfigPayload {
                global: snap.global().clone(),
                active_settings: snap.settings().clone(),
                active_user: restored_user,
                devices: snap.devices().clone(),
                extra_settings_profiles: BTreeMap::new(),
                extra_user_profiles: BTreeMap::new(),
                replace_catalog: true,
            },
        )
        .unwrap();

    drop(guard);
    engine.flush_persistence().unwrap();

    assert!((engine.user_eye_height() - 1.89).abs() < 1e-4);
    let final_disk = ConfigStore::new(&dir).load().unwrap();
    assert!((final_disk.user().user_height - 1.89).abs() < 1e-4);

    server.shutdown().unwrap();
    fs::remove_dir_all(dir).unwrap();
}
