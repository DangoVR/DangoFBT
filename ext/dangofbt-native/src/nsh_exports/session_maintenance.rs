use std::rc::Rc;

use dangofbt_domain::{Command, CommandReceipt};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::DiscordActivity;
use dangofbt_host::{
    BindingsProviderCommand, BindingsProviderState, ConnectionEventReason, LogLevel,
    external_logs_fingerprint, install_local_crash_hook, list_external_log_files, list_log_files,
    merge_logs_chronologically, read_log_file_full, read_log_file_tail_since,
};
use dangofbt_host_core::RetryState;
use dangofbt_native_core::hooks;
use dangofbt_native_core::runtime_singleton::{
    config_dir, retry_shared_engine_handle, shared_engine_handle, shutdown_runtime,
};
use dangofbt_state::ConfigStore;
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, blocking};
use serde_json::{Map, json};

use crate::engine_bridge::{EngineBridge, OverviewDelta};

use super::DangoFbtEngineSession;
use super::config_backup::{
    ImportOutcome, enter_config_backup_import, export_backup_bytes, export_backup_to_path,
    import_backup_bytes, import_backup_file, inspect_backup_bytes, inspect_backup_file,
    recover_unfinished_import_journals,
};
use super::os_dialogs::{
    discover_app_directory, discover_maintenance_tools_launcher, open_directory_in_os,
    open_file_in_os,
};
use super::ui_state::{CHECKLIST_NAMES, UiCommand, overview_rate, sleep_or_wake};
use super::wire::{WireTrackerKey, overview_json, parse_command, receipt_json, wire_object};

#[cfg(target_os = "linux")]
use super::os_dialogs::has_tracker_udev_rules_in;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LEGACY_ANNOUNCEMENTS_STATE_FILE: &str = "announcements-state.json";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LEGACY_ANNOUNCEMENTS_CACHE_FILE: &str = "announcements-cache.json";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_LEGACY_ANNOUNCEMENTS_STATE_BYTES: u64 = 128 * 1024;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_LEGACY_ANNOUNCEMENTS_CACHE_BYTES: u64 = 256 * 1024 * 2 + 4096 * 2 + 4096;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
enum LegacyFileRead {
    Missing,
    Content(String),
    Invalid,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read_legacy_file_bounded(path: &std::path::Path, max_bytes: u64) -> LegacyFileRead {
    use std::io::Read as _;

    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return LegacyFileRead::Missing,
        Err(_) => return LegacyFileRead::Invalid,
    };
    let mut buf = Vec::new();
    if file
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .is_err()
        || buf.len() as u64 > max_bytes
    {
        return LegacyFileRead::Invalid;
    }
    match String::from_utf8(buf) {
        Ok(text) => LegacyFileRead::Content(text),
        Err(_) => LegacyFileRead::Invalid,
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn read_legacy_announcements_in(dir: &std::path::Path) -> JsonValue {
    let state = read_legacy_file_bounded(
        &dir.join(LEGACY_ANNOUNCEMENTS_STATE_FILE),
        MAX_LEGACY_ANNOUNCEMENTS_STATE_BYTES,
    );
    let cache = read_legacy_file_bounded(
        &dir.join(LEGACY_ANNOUNCEMENTS_CACHE_FILE),
        MAX_LEGACY_ANNOUNCEMENTS_CACHE_BYTES,
    );
    if matches!(
        (&state, &cache),
        (LegacyFileRead::Missing, LegacyFileRead::Missing)
    ) {
        return JsonValue::Null;
    }
    let state_json = match state {
        LegacyFileRead::Content(text) => Some(text),
        LegacyFileRead::Missing | LegacyFileRead::Invalid => None,
    };
    let cache_json = match cache {
        LegacyFileRead::Content(text) => Some(text),
        LegacyFileRead::Missing | LegacyFileRead::Invalid => None,
    };
    json!({
        "stateJson": state_json,
        "cacheJson": cache_json,
    })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn retire_legacy_announcements_in(
    dir: &std::path::Path,
    state: bool,
    cache: bool,
) -> Result<(), String> {
    for (enabled, name) in [
        (state, LEGACY_ANNOUNCEMENTS_STATE_FILE),
        (cache, LEGACY_ANNOUNCEMENTS_CACHE_FILE),
    ] {
        if !enabled {
            continue;
        }
        let path = dir.join(name);
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(format!("failed removing {}: {err}", path.display())),
        }
    }
    Ok(())
}

fn parse_min_log_level(min_level: Option<&str>) -> Result<Option<LogLevel>, String> {
    match min_level.map(str::trim).filter(|s| !s.is_empty()) {
        Some(level) => Ok(Some(
            LogLevel::parse(level).ok_or_else(|| format!("unknown log level: {level}"))?,
        )),
        None => Ok(None),
    }
}

fn bindings_provider_maintenance_json(engine: Option<&dangofbt_host::EngineHandle>) -> JsonValue {
    let bp_health = engine
        .map(|e| e.bindings_provider_health())
        .unwrap_or_default();
    let bp_auto_start = engine.is_none_or(|e| e.bindings_provider_auto_start());
    let (state, error, retry) = match bp_health.state {
        BindingsProviderState::Disabled => ("disabled", None, None),
        BindingsProviderState::Stopped => ("stopped", None, None),
        BindingsProviderState::WaitingForSteamVr => ("waiting_for_steamvr", None, None),
        BindingsProviderState::Running => ("running", None, None),
        BindingsProviderState::Failed { reason, retry } => {
            let retry = match retry {
                RetryState::Backoff => "backoff",
                RetryState::Paused => "paused",
                RetryState::Blocked => "blocked",
            };
            ("failed", Some(reason), Some(retry))
        }
    };

    json!({
        "state": state,
        "lastError": error,
        "retry": retry,
        "autoLaunchError": bp_health.autolaunch_error,
        "autoStart": bp_auto_start,
    })
}

fn tools_maintenance_json() -> JsonValue {
    let app_dir = discover_app_directory();
    let tools_launcher = discover_maintenance_tools_launcher();
    json!({
        "appDir": app_dir.map(|p| p.display().to_string()),
        "toolsLauncherFound": tools_launcher.is_some(),
        "toolsLauncherPath": tools_launcher.map(|p| p.display().to_string()),
    })
}

impl DangoFbtEngineSession {
    pub(super) fn new_impl() -> Self {
        let dir = config_dir();
        let _ = recover_unfinished_import_journals(&dir);
        install_local_crash_hook(&dir);
        let (bridge, startup_error) = match shared_engine_handle() {
            Ok(engine) => (EngineBridge::new(engine), None),
            Err(error) => (EngineBridge::detached(), Some(error)),
        };
        Self::with_bridge(bridge, startup_error, ConfigStore::new(dir))
    }

    pub(super) fn startup_error_impl(&self) -> Option<JsonValue> {
        self.startup_error
            .as_ref()
            .and_then(|failure| serde_json::to_value(failure).ok())
    }

    pub(super) fn retry_startup_impl(&mut self) -> Option<JsonValue> {
        let _ = recover_unfinished_import_journals(self.config.directory());
        match retry_shared_engine_handle() {
            Ok(engine) => {
                let mut bridge = EngineBridge::new(engine);
                bridge.set_rate(overview_rate(
                    self.ui.borrow().fast_mode,
                    self.window_visible,
                    self.window_focused,
                ));
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                self.discord
                    .set_log_buffer(bridge.engine().map(|e| e.log_buffer()));
                {
                    let mut overview = self.overview.borrow_mut();
                    overview.bridge = bridge;
                    overview.poll(true);
                }
                self.startup_error = None;
                None
            }
            Err(failure) => {
                let json = serde_json::to_value(&failure).ok();
                self.startup_error = Some(failure);
                json
            }
        }
    }

    pub(super) fn build_info_impl() -> JsonValue {
        let build = env!("DANGOFBT_APP_BUILD").parse::<u64>().unwrap_or(0);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let (announcements_url, updater_public_key) =
            match super::app_updater::discovery::resolve_current_announcements_endpoint() {
                Some((url, key)) => (Some(url), Some(key)),
                None => (None, None),
            };
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let (announcements_url, updater_public_key): (Option<String>, Option<String>) =
            (None, None);
        json!({
            "name": env!("DANGOFBT_APP_NAME"),
            "appId": env!("DANGOFBT_APP_ID"),
            "version": env!("DANGOFBT_APP_VERSION"),
            "build": build,
            "gitSha": env!("DANGOFBT_BUILD_GIT_SHA"),
            "buildTime": env!("DANGOFBT_BUILD_TIME_UTC"),
            "announcementsUrl": announcements_url,
            "updaterPublicKey": updater_public_key,
        })
    }

    pub(super) async fn shutdown_server_impl() -> Result<(), String> {
        blocking(shutdown_runtime)
            .await
            .map_err(|error| error.to_string())?
    }

    pub(super) fn on_overview_impl(
        &mut self,
        listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        if !self.is_attached() {
            let baseline = OverviewDelta {
                initial: true,
                ..Default::default()
            };
            listener.post(overview_json(&baseline));
            return Stop::default();
        }

        let id = self.listener_id();
        self.overview.borrow_mut().subscribe(id, listener);
        self.ensure_overview_poll(cx);
        let overview = Rc::downgrade(&self.overview);
        Stop::new(move || {
            if let Some(overview) = overview.upgrade() {
                overview.borrow_mut().listeners.remove(&id);
            }
        })
    }

    pub(super) fn ensure_overview_poll(&self, cx: CallCx<'_>) {
        let should_spawn = {
            let mut overview = self.overview.borrow_mut();
            if overview.poll_running {
                false
            } else {
                overview.poll_running = true;
                true
            }
        };
        if should_spawn {
            let task_overview = Rc::downgrade(&self.overview);
            cx.start(async move {
                loop {
                    let (interval, wake, seq, save) = {
                        let Some(overview) = task_overview.upgrade() else {
                            break;
                        };
                        let mut overview = overview.borrow_mut();
                        if !overview.has_observers() {
                            overview.poll_running = false;
                            break;
                        }
                        overview.poll(false);
                        let wake = Rc::clone(&overview.poll_wake);
                        let seq = wake.borrow().seq;
                        (
                            overview.interval(),
                            wake,
                            seq,
                            overview.firmware.take_save(),
                        )
                    };
                    if let Some(save) = save
                        && let Err(error) = blocking(save).await
                        && let Some(listeners) = task_overview.upgrade()
                        && let Some(engine) = listeners.borrow().bridge.engine()
                    {
                        engine.push_log(
                            LogLevel::Warn,
                            "hid",
                            format!("Could not save firmware information: {error}"),
                        );
                    }
                    sleep_or_wake(interval, &wake, seq).await;
                }
            });
        }
    }

    pub(super) fn on_ui_state_impl(&mut self, listener: Callback<JsonValue>) -> Stop {
        let id = self.listener_id();
        listener.post(self.ui.borrow().json());
        self.ui_listeners.borrow_mut().insert(id, listener);
        let listeners = Rc::downgrade(&self.ui_listeners);
        Stop::new(move || {
            if let Some(listeners) = listeners.upgrade() {
                listeners.borrow_mut().remove(&id);
            }
        })
    }

    pub(super) async fn dispatch_command_impl(
        this: Instance<Self>,
        command: JsonValue,
    ) -> Result<JsonValue, String> {
        let command = parse_command(command)?;
        let ui_command = UiCommand::from_command(&command);
        let ticket = this.with(|session| {
            if let Some(error) = &session.startup_error {
                return Err(error.message.clone());
            }
            session
                .overview
                .borrow()
                .bridge
                .dispatch_command(command)
                .map_err(|error| error.to_string())
        })?;
        let receipt = blocking(move || ticket.wait_blocking()).await;
        if !this.is_disposed() {
            this.with_mut(|session| {
                session.overview.borrow_mut().poll(true);
            });
        }
        let receipt = receipt
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;
        if !this.is_disposed() {
            this.with_mut(|session| {
                if let (Some(update), CommandReceipt::Applied { accepted_rev }) =
                    (ui_command, receipt)
                {
                    session.apply_ui_command(update, accepted_rev);
                }
            });
        }
        Ok(receipt_json(receipt))
    }

    pub(super) fn get_logs_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        let server_entries = engine.logs();
        let cleared_offsets = self.cleared_external_logs.borrow();
        let mut external_streams = Vec::new();
        for file in list_external_log_files(self.config.directory()) {
            let min_offset = cleared_offsets.get(&file.path).copied().unwrap_or(0);
            if let Ok(lines) = read_log_file_tail_since(&file.path, &file.source, min_offset, 120) {
                external_streams.push((file, lines));
            }
        }
        let merged = merge_logs_chronologically(server_entries, external_streams);
        let entries: Vec<JsonValue> = merged
            .into_iter()
            .map(|entry| {
                wire_object([
                    ("id", entry.id.as_ref().into()),
                    ("timestamp", entry.timestamp.as_ref().into()),
                    ("source", entry.source.as_ref().into()),
                    ("origin", entry.origin.as_ref().into()),
                    ("level", entry.level.as_str().into()),
                    ("message", entry.message.as_ref().into()),
                ])
            })
            .collect();
        JsonValue::Array(entries)
    }

    pub(super) fn get_logs_revision_impl(&self) -> String {
        let server_rev = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map_or(0, |engine| engine.logs_revision());
        let clear_gen = self.logs_clear_generation.get();
        let cleared = self.cleared_external_logs.borrow();
        let ext_fp = external_logs_fingerprint(self.config.directory(), &cleared);
        format!("{server_rev}:{clear_gen}:{ext_fp}")
    }

    pub(super) fn clear_logs_impl(&self) {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.clear_logs();
        }
        let mut cleared = self.cleared_external_logs.borrow_mut();
        for file in list_external_log_files(self.config.directory()) {
            cleared.insert(file.path, file.size_bytes);
        }
        self.logs_clear_generation
            .set(self.logs_clear_generation.get().wrapping_add(1));
    }

    pub(super) fn get_connection_health_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Null;
        };
        let (snapshot, now_mono, now_unix_ms) = engine.connection_health_with_clock();
        let session_duration_ms = now_mono
            .checked_since(snapshot.session_started_at)
            .map_or(0_u64, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let tracker_health: Vec<JsonValue> = snapshot
            .tracker_health
            .iter()
            .map(|entry| {
                json!({
                    "key": { "slot": entry.key.slot, "generation": entry.key.generation.get() },
                    "isFrozen": entry.is_frozen,
                    "dropCount": entry.drop_count,
                })
            })
            .collect();
        let events: Vec<JsonValue> = snapshot
            .events
            .iter()
            .map(|event| {
                let elapsed_ms = now_mono
                    .checked_since(event.at)
                    .map_or(0_u64, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
                let unix_ms = now_unix_ms.saturating_sub(elapsed_ms);
                let reason = match event.reason {
                    ConnectionEventReason::Disconnected => "disconnected",
                    ConnectionEventReason::TimedOut => "timed_out",
                    ConnectionEventReason::Error => "error",
                    ConnectionEventReason::Occluded => "occluded",
                    ConnectionEventReason::Frozen => "frozen",
                    ConnectionEventReason::Reconnected => "reconnected",
                };
                json!({
                    "seq": event.seq,
                    "trackerName": event.tracker_name.as_ref(),
                    "key": { "slot": event.key.slot, "generation": event.key.generation.get() },
                    "reason": reason,
                    "unixMs": unix_ms,
                    "elapsedMs": elapsed_ms,
                })
            })
            .collect();
        wire_object([
            ("revision", snapshot.revision.into()),
            ("sessionDurationMs", session_duration_ms.into()),
            ("trackerHealth", JsonValue::Array(tracker_health)),
            ("events", JsonValue::Array(events)),
        ])
    }

    pub(super) fn clear_connection_events_impl(&self) -> Result<(), String> {
        self.run_command(Command::ClearConnectionEvents)
    }

    pub(super) fn list_log_files_impl(&self) -> JsonValue {
        JsonValue::Array(
            list_log_files(self.config.directory())
                .into_iter()
                .map(|file| {
                    wire_object([
                        ("id", file.id.as_ref().into()),
                        ("name", file.name.as_ref().into()),
                        ("source", file.source.as_ref().into()),
                        ("sizeBytes", file.size_bytes.into()),
                    ])
                })
                .collect(),
        )
    }

    pub(super) fn read_log_file_impl(&self, file_id: String) -> Result<JsonValue, String> {
        let files = list_log_files(self.config.directory());
        let target = files
            .into_iter()
            .find(|f| f.id.as_ref() == file_id)
            .ok_or_else(|| format!("log file not found: {file_id}"))?;
        let lines =
            read_log_file_full(&target.path, &target.source).map_err(|err| err.to_string())?;
        Ok(JsonValue::Array(
            lines
                .into_iter()
                .map(|entry| {
                    wire_object([
                        ("id", format!("{file_id}:{}", entry.id).into()),
                        ("timestamp", entry.timestamp.as_ref().into()),
                        ("source", entry.source.as_ref().into()),
                        ("origin", target.source.as_ref().into()),
                        ("level", entry.level.as_str().into()),
                        ("message", entry.message.as_ref().into()),
                    ])
                })
                .collect(),
        ))
    }

    pub(super) fn open_logs_directory_impl(&self) -> Result<(), String> {
        let logs_dir = self.config.directory().join("logs");
        open_directory_in_os(&logs_dir)
    }

    pub(super) fn export_logs_impl(&self, min_level: Option<String>) -> Result<String, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let parsed = parse_min_log_level(min_level.as_deref())?;
        let path = engine.export_logs(parsed).map_err(|err| err.to_string())?;
        Ok(path.display().to_string())
    }

    pub(super) fn export_logs_filtered_impl(
        &self,
        min_level: Option<String>,
        source_filter: Option<String>,
        file_id: Option<String>,
    ) -> Result<String, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let parsed = parse_min_log_level(min_level.as_deref())?;
        let path = engine
            .export_logs_filtered(parsed, source_filter.as_deref(), file_id.as_deref())
            .map_err(|err| err.to_string())?;
        Ok(path.display().to_string())
    }

    pub(super) fn get_checklist_details_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Null;
        };
        let snap = engine.checklist_snapshot();
        let mut affected = Map::new();
        for (step, keys) in snap.affected_trackers.iter() {
            if let Some(id) = CHECKLIST_NAMES
                .iter()
                .position(|&name| name == step.name())
                .map(|idx| idx + 1)
            {
                let serialized: Vec<JsonValue> = keys
                    .iter()
                    .map(|k| {
                        serde_json::to_value(WireTrackerKey(*k))
                            .expect("tracker key serializes to JSON")
                    })
                    .collect();
                affected.insert(id.to_string(), JsonValue::Array(serialized));
            }
        }
        let adapters: Vec<JsonValue> = snap
            .public_adapters
            .iter()
            .map(|name| JsonValue::String(name.to_string()))
            .collect();
        json!({
            "enabledBits": snap.enabled_bits,
            "pendingBits": snap.pending_bits,
            "publicAdapters": adapters,
            "affectedTrackers": affected,
            "steamVr": {
                "driverConnected": snap.steamvr_driver_connected,
                "driverInstalled": snap.steamvr_driver_installed,
                "driverBlockedBySafeMode": snap.steamvr_driver_blocked,
                "driverEnabled": snap.steamvr_driver_enabled_in_steamvr,
            },
            "standableInstalled": snap.standable_installed,
        })
    }

    pub(super) async fn enable_steamvr_driver_impl(this: Instance<Self>) -> Result<(), String> {
        let _ = &this;
        blocking(hooks::enable_steamvr_driver)
            .await
            .map_err(|err| err.to_string())?
    }

    pub(super) async fn maintenance_status_impl(this: Instance<Self>) -> Result<JsonValue, String> {
        let engine = this.with(|session| session.overview.borrow().bridge.engine().cloned());
        blocking(move || {
            let platform = if cfg!(target_os = "windows") {
                "windows"
            } else if cfg!(target_os = "macos") {
                "macos"
            } else if cfg!(target_os = "android") {
                "android"
            } else if cfg!(target_os = "ios") {
                "ios"
            } else {
                "linux"
            };
            json!({
                "platform": platform,
                "steamvr": hooks::steamvr_maintenance_json(engine.as_ref()),
                "bindingsProvider": bindings_provider_maintenance_json(engine.as_ref()),
                "tools": tools_maintenance_json(),
            })
        })
        .await
        .map_err(|err| err.to_string())
    }

    pub(super) async fn steamvr_driver_action_impl(
        this: Instance<Self>,
        action: String,
    ) -> Result<String, String> {
        let dir = this.with(|session| session.config.directory().to_path_buf());
        blocking(move || hooks::steamvr_driver_action(&dir, &action))
            .await
            .map_err(|err| err.to_string())?
    }

    pub(super) fn set_bindings_provider_auto_start_impl(
        &self,
        enabled: bool,
    ) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview
            .bridge
            .engine()
            .ok_or_else(|| "engine not attached".to_owned())?;
        engine.set_bindings_provider_auto_start(enabled);
        Ok(())
    }

    pub(super) fn steamvr_lifecycle_supported_impl(&self) -> bool {
        hooks::is_steamvr_autolaunch_supported()
    }

    pub(super) async fn read_start_with_steamvr_impl(
        this: Instance<Self>,
    ) -> Result<Option<bool>, String> {
        let dir = this.with(|session| session.config.directory().to_path_buf());
        blocking(move || {
            let exe = std::env::current_exe()
                .map_err(|err| format!("could not resolve current executable path: {err}"))?;
            hooks::read_start_with_steamvr(&dir, &exe)
        })
        .await
        .map_err(|err| err.to_string())?
    }

    pub(super) async fn sync_start_with_steamvr_impl(
        this: Instance<Self>,
        enabled: bool,
    ) -> Result<(), String> {
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        let result = blocking(move || {
            let exe = std::env::current_exe()
                .map_err(|err| format!("could not resolve current executable path: {err}"))?;
            hooks::sync_start_with_steamvr(&dir, &exe, enabled)
        })
        .await
        .map_err(|err| err.to_string())?;
        if let Some(engine) = engine {
            engine.report_steamvr_autolaunch(result.as_ref().err().map(String::as_str));
        }
        result
    }

    pub(super) async fn bindings_provider_action_impl(
        this: Instance<Self>,
        action: String,
    ) -> Result<(), String> {
        let cmd = match action.as_str() {
            "start" => BindingsProviderCommand::Start,
            "stop" => BindingsProviderCommand::Stop,
            "restart" => BindingsProviderCommand::Restart,
            "disable" => BindingsProviderCommand::Disable,
            other => return Err(format!("unknown bindings provider action: {other}")),
        };
        let engine = this
            .with(|session| session.overview.borrow().bridge.engine().cloned())
            .ok_or_else(|| "engine not attached".to_owned())?;
        blocking(move || {
            engine
                .control_bindings_provider_and_wait(cmd, std::time::Duration::from_secs(2))
                .inspect_err(|error| {
                    engine.push_log(LogLevel::Error, "bindings_provider", error.as_str())
                })
        })
        .await
        .map_err(|err| err.to_string())?
    }

    pub(super) fn open_app_directory_impl(&self) -> Result<(), String> {
        let dir = discover_app_directory()
            .ok_or_else(|| "could not determine application directory".to_owned())?;
        open_directory_in_os(&dir)
    }

    pub(super) fn open_maintenance_tools_impl(&self) -> Result<(), String> {
        let launcher = discover_maintenance_tools_launcher()
            .ok_or_else(|| "maintenance tools script not found alongside application".to_owned())?;
        open_file_in_os(&launcher)
    }

    pub(super) async fn export_config_backup_bytes_impl(
        this: Instance<Self>,
        include_media: bool,
        nsh_storage_json: Option<String>,
    ) -> Result<Vec<u8>, String> {
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        blocking(move || {
            export_backup_bytes(
                &dir,
                include_media,
                nsh_storage_json.as_deref(),
                engine.as_ref(),
            )
        })
        .await
        .map_err(|err| err.to_string())?
        .map(|(bytes, _)| bytes)
    }

    pub(super) async fn export_config_backup_to_path_impl(
        this: Instance<Self>,
        path: Option<String>,
        include_media: bool,
        nsh_storage_json: Option<String>,
    ) -> Result<JsonValue, String> {
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        blocking(move || {
            let dest = path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(std::path::Path::new);
            export_backup_to_path(
                &dir,
                dest,
                include_media,
                nsh_storage_json.as_deref(),
                engine.as_ref(),
            )
            .map(|summary| summary.to_json())
        })
        .await
        .map_err(|err| err.to_string())?
    }

    pub(super) async fn inspect_config_backup_bytes_impl(
        this: Instance<Self>,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        let _ = this;
        blocking(move || inspect_backup_bytes(&bytes).map(|preview| preview.to_json()))
            .await
            .map_err(|err| err.to_string())?
    }

    pub(super) async fn inspect_config_backup_file_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        let _ = this;
        blocking(move || {
            inspect_backup_file(std::path::Path::new(&path)).map(|preview| preview.to_json())
        })
        .await
        .map_err(|err| err.to_string())?
    }

    fn finish_config_backup_import(this: &Instance<Self>, outcome: ImportOutcome) -> JsonValue {
        let mut response = outcome.preview.to_json();
        if let Some(obj) = response.as_object_mut() {
            obj.insert(
                "nshStorageJson".to_owned(),
                outcome
                    .nsh_storage_json
                    .map_or(JsonValue::Null, JsonValue::String),
            );
            if !this.is_disposed() {
                let (preferences, engine) = this.with_mut(|session| {
                    session.preferences = outcome.preferences;
                    session.vrm_library = outcome.vrm_library;
                    session.apply_preferences(None);
                    session.post_ui_state();
                    session.overview.borrow_mut().poll(true);
                    (
                        session.get_preferences_impl(),
                        session.get_engine_settings_impl(),
                    )
                });
                obj.insert("preferences".to_owned(), preferences);
                obj.insert("engine".to_owned(), engine);
            }
        }
        response
    }

    pub(super) async fn import_config_backup_bytes_impl(
        this: Instance<Self>,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        let _active_import = enter_config_backup_import();
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        let outcome = blocking(move || import_backup_bytes(&dir, &bytes, engine.as_ref()))
            .await
            .map_err(|err| err.to_string())??;
        Ok(Self::finish_config_backup_import(&this, outcome))
    }

    pub(super) async fn import_config_backup_file_impl(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        let _active_import = enter_config_backup_import();
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        let outcome = blocking(move || {
            import_backup_file(&dir, std::path::Path::new(&path), engine.as_ref())
        })
        .await
        .map_err(|err| err.to_string())??;
        Ok(Self::finish_config_backup_import(&this, outcome))
    }

    pub(super) fn sync_discord_presence_impl(&self, enabled: bool, activity: Option<String>) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            if !enabled || !self.is_attached() {
                self.discord.set_activity(None);
                return;
            }
            let logs = self
                .overview
                .borrow()
                .bridge
                .engine()
                .map(|e| e.log_buffer());
            self.discord.set_log_buffer(logs);
            let text = activity.unwrap_or_default();
            self.discord.set_activity(Some(DiscordActivity {
                state_text: text,
                large_image_text: format!(
                    "{} {}",
                    env!("DANGOFBT_APP_NAME"),
                    env!("DANGOFBT_APP_VERSION")
                ),
            }));
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = (enabled, activity);
    }

    pub(super) fn poll_gamepad_actions_impl(&self) -> Vec<String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let Ok(mut poller) = self.gamepad.lock() else {
                return Vec::new();
            };
            poller
                .poll()
                .into_iter()
                .map(|action| action.as_str().to_owned())
                .collect()
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Vec::new()
    }

    pub(super) fn check_linux_udev_rules_impl(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            has_tracker_udev_rules_in(&[
                std::path::Path::new("/etc/udev/rules.d"),
                std::path::Path::new("/usr/lib/udev/rules.d"),
            ])
        }
        #[cfg(not(target_os = "linux"))]
        {
            true
        }
    }

    pub(super) fn read_legacy_announcements_impl(&self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            read_legacy_announcements_in(self.config.directory())
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            JsonValue::Null
        }
    }

    pub(super) fn retire_legacy_announcements_impl(
        &self,
        state: bool,
        cache: bool,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            retire_legacy_announcements_in(self.config.directory(), state, cache)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (state, cache);
            Ok(())
        }
    }
}
