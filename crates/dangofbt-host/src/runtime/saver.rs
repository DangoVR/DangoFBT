use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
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
}

struct SaveQueue {
    state: Mutex<SaveQueueInner>,
    ready: Condvar,
}

pub(super) struct SaveSender(Arc<SaveQueue>);

pub(super) struct SaveReceiver(Arc<SaveQueue>);

pub(super) fn save_queue() -> (SaveSender, SaveReceiver) {
    let queue = Arc::new(SaveQueue {
        state: Mutex::new(SaveQueueInner {
            jobs: VecDeque::new(),
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (SaveSender(Arc::clone(&queue)), SaveReceiver(queue))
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
    unsaved: &mut Vec<(String, String, ConfigError)>,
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
    unsaved.retain(|(settings, user, _)| {
        *settings != global.selected_settings_profile || *user != global.selected_user_profile
    });
    if let Err(failure) = result {
        control.record_failed_save_revision(snapshot.revision());
        control.logs().error(
            "config",
            format!(
                "Failed to save configuration: {}",
                format_config_error(&failure)
            ),
        );
        unsaved.push((
            global.selected_settings_profile.clone(),
            global.selected_user_profile.clone(),
            failure,
        ));
    }
    AsyncOutcome::ConfigSaved {
        durable_revision: snapshot.revision(),
        ok,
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
    error: &mut Option<ConfigError>,
) {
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
        error.get_or_insert(failure);
    }
    let _ = control.admit(WorldInput::ConfigImported { ticket_id, ok }, true);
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
    let mut import_error = None;
    let mut unsaved = Vec::new();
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
                    &mut unsaved,
                );
                let _ = control.admit(WorldInput::AsyncCompleted(outcome), true);
            }
            SaveJob::EditProfile { ticket_id, op } => {
                execute_profile_edit(&store, &control, ticket_id, op);
            }
            SaveJob::ImportConfig {
                ticket_id,
                snapshot,
                extra_settings_profiles,
                extra_user_profiles,
            } => {
                execute_import_config(
                    &store,
                    &control,
                    ticket_id,
                    &snapshot,
                    extra_settings_profiles,
                    extra_user_profiles,
                    &mut import_error,
                );
            }
        }
    }
    import_error
        .or_else(|| unsaved.pop().map(|(_, _, error)| error))
        .map_or(Ok(()), |error| Err(error.into()))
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
