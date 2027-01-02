//! NSH modules and classes exported to TSX by `dangofbt-native`.

pub(crate) mod app_updater;
mod channel_backup;
mod config_backup;
mod device_firmware;
mod extension_store;
mod formatters;
mod i18n_glue;
mod media_storage;
pub(crate) mod motion;
mod session_calibration;
mod session_devices;
mod session_maintenance;
mod session_settings;
mod slimevr_conflict;
#[cfg(test)]
mod tests;
mod ui_state;
pub(crate) mod wire;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use dangofbt_domain::Revision;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::serial_console::SerialConsoleManager;
use dangofbt_state::ConfigStore;
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, System, class, module};
use serde_json::Map;

use crate::runtime_singleton::StartupFailure;

use self::media_storage::VrmLibraryEntry;
use self::ui_state::{OverviewListeners, UiState};

/// Fluent `.ftl` localization catalog evaluated in Rust over `assets/i18n/`.
#[derive(Debug)]
#[module]
pub struct NativeI18n;

#[module]
impl NativeI18n {
    /// Lists all discovered locale codes in `assets/i18n/`.
    pub fn locales() -> Vec<String> {
        Self::locales_impl()
    }

    /// Formats a Fluent message or `.attribute` with locale fallback.
    pub fn format(locale: String, key: String, args: Option<JsonValue>) -> String {
        Self::format_impl(&locale, &key, args)
    }

    /// Formats a Fluent message into structured rich-text spans (`Text`, `Bold`, `DocsLink`, `DiscordLink`, `ExternalLink`).
    pub fn format_rich(locale: String, key: String, args: Option<JsonValue>) -> JsonValue {
        Self::format_rich_impl(&locale, &key, args)
    }
}

/// Native session handle bridging TSX to the in-process `dangofbt-host` runtime.
#[class]
pub struct DangoFbtEngineSession {
    pub(super) startup_error: Option<StartupFailure>,
    pub(super) overview: Rc<RefCell<OverviewListeners>>,
    pub(super) ui: Rc<RefCell<UiState>>,
    pub(super) config: ConfigStore,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(super) serial: SerialConsoleManager,
    pub(super) cleared_external_logs: RefCell<BTreeMap<PathBuf, u64>>,
    pub(super) logs_clear_generation: Cell<u64>,
    pub(super) preferences: Map<String, JsonValue>,
    pub(super) vrm_library: Vec<VrmLibraryEntry>,
    pub(super) ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    pub(super) next_listener: u64,
    pub(super) bvh_revision: Option<Revision>,
    motion: motion::MotionSession,
    pub(super) window_visible: bool,
    pub(super) window_focused: bool,
}

impl std::fmt::Debug for DangoFbtEngineSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DangoFbtEngineSession")
            .field("startup_error", &self.startup_error)
            .field("window_visible", &self.window_visible)
            .field("window_focused", &self.window_focused)
            .finish_non_exhaustive()
    }
}

impl Default for DangoFbtEngineSession {
    fn default() -> Self {
        Self::new()
    }
}

#[class]
impl DangoFbtEngineSession {
    /// Starts the shared server if needed and attaches this session to it.
    pub fn new() -> Self {
        Self::new_impl()
    }

    /// Returns structured startup failure details if the in-process server failed to start.
    pub fn startup_error(&self) -> Option<JsonValue> {
        self.startup_error_impl()
    }

    /// Retries starting the in-process server after a startup failure.
    /// Returns `null` on success, or the updated structured failure on error.
    pub fn retry_startup(&mut self) -> Option<JsonValue> {
        self.retry_startup_impl()
    }

    /// Identifies SlimeVR Server only if it owns the failed tracker endpoint.
    pub async fn slime_vr_server_pid(this: Instance<Self>) -> Result<Option<u32>, String> {
        slimevr_conflict::find(this).await
    }

    /// Closes the selected server if it still owns the conflicting port.
    pub async fn close_slime_vr_server(this: Instance<Self>, pid: u32) -> Result<(), String> {
        slimevr_conflict::close(this, pid).await
    }

    /// Returns build metadata (`name`, `appId`, `version`, `build`, `gitSha`, `buildTime`,
    /// `announcementsUrl`, `updaterPublicKey`) embedded at compile time or overridden by
    /// packaged updater configuration.
    pub fn build_info() -> JsonValue {
        Self::build_info_impl()
    }

    /// Drains and shuts down the process-wide DangoFBT server off the UI thread.
    pub async fn shutdown_server() -> Result<(), String> {
        Self::shutdown_server_impl().await
    }

    /// Posts a full baseline followed by low-rate tracker and engine changes.
    pub fn on_overview(
        &mut self,
        #[args(delta)] listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        self.on_overview_impl(listener, cx)
    }

    /// Posts the current UI state and subsequent replacements until stopped.
    pub fn on_ui_state(&mut self, #[args(state)] listener: Callback<JsonValue>) -> Stop {
        self.on_ui_state_impl(listener)
    }

    /// Submits an engine command and resolves with its application receipt.
    ///
    /// # Errors
    /// Rejects when the command is invalid, the engine is detached, or the host rejects it.
    pub async fn dispatch_command(
        this: Instance<Self>,
        command: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::dispatch_command_impl(this, command).await
    }

    /// Enables or disables the faster overview polling cadence.
    pub fn set_fast_mode(&mut self, enabled: bool) {
        self.set_fast_mode_impl(enabled);
    }

    /// Updates whether the host window is visible on screen so minimized or tray-hidden
    /// sessions throttle overview delivery and resume immediately on restore.
    pub fn set_window_visible(&mut self, visible: bool) {
        self.set_window_visible_impl(visible);
    }

    /// Updates whether the host window has foreground focus so visible-but-unfocused
    /// sessions keep updating tracker values while capping debug fast mode to 30 Hz.
    pub fn set_window_focused(&mut self, focused: bool) {
        self.set_window_focused_impl(focused);
    }

    /// Selects the theme reported to the UI.
    pub fn set_theme_id(&mut self, theme_id: String) {
        self.set_theme_id_impl(theme_id);
    }

    /// Selects the locale reported to the UI.
    pub fn set_locale(&mut self, locale: String) {
        self.set_locale_impl(locale);
    }

    /// Updates the ongoing Android foreground-service notification content and connected tracker count.
    #[allow(
        unused_variables,
        reason = "foreground notification updates are Android-only"
    )]
    pub fn update_android_notification(
        &self,
        connected_count: u32,
        title: String,
        body: String,
        exit_label: String,
        relaying: Option<bool>,
    ) {
        #[cfg(target_os = "android")]
        crate::android_platform::update_foreground_notification(
            connected_count,
            relaying.unwrap_or(false),
            &title,
            &body,
            &exit_label,
        );
    }

    /// Controls a SteamVR skeleton check and reads the current height comparison.
    pub fn body_check(&self, action: String, options: JsonValue) -> JsonValue {
        crate::runtime_singleton::body_check(&action, options)
    }

    /// Controls SteamVR guidance and room-space markers for quick leg and arm measurement assistants.
    pub fn measurement_assistant(&self, action: String, options: JsonValue) -> JsonValue {
        crate::runtime_singleton::measurement_assistant(&action, options)
    }

    /// Returns the saved UI preferences with launch and display defaults applied.
    pub fn get_preferences(&self) -> JsonValue {
        self.get_preferences_impl()
    }

    /// Saves a UI preference and returns the updated preferences.
    ///
    /// # Errors
    /// Throws if the preferences cannot be written to the configuration directory.
    pub fn set_preference(&mut self, key: String, value: JsonValue) -> Result<JsonValue, String> {
        self.set_preference_impl(key, value)
    }

    /// Returns active engine settings, profiles, keybinds, routing matrix, VMC avatar, and checklist mutes.
    pub fn get_engine_settings(&self) -> JsonValue {
        self.get_engine_settings_impl()
    }

    /// Updates a persisted global keybind chord and trigger delay.
    pub fn set_keybind(
        &mut self,
        id: String,
        keys: Vec<String>,
        delay_ms: u32,
    ) -> Result<JsonValue, String> {
        self.set_keybind_impl(id, keys, delay_ms)
    }

    /// Updates manual bone routing for one output at the caller's captured profile epoch.
    pub fn set_bone_routing(
        &mut self,
        bones: Vec<String>,
        output: String,
        enabled: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_bone_routing_impl(bones, output, enabled, epoch)
    }

    /// Temporarily routes game points with the editor's values. Null restores the profile.
    pub fn preview_game_offsets(&self, offsets: JsonValue, epoch: u64) -> Result<(), String> {
        self.preview_game_offsets_impl(offsets, epoch)
    }

    /// Replaces the active wearer's game offsets in centimetres.
    pub fn set_game_offsets(
        &mut self,
        offsets: JsonValue,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_game_offsets_impl(offsets, epoch)
    }

    /// Lists saved proportions for this wearer's avatars.
    pub fn list_game_avatars(&self, epoch: u64) -> Result<JsonValue, String> {
        self.list_game_avatars_impl(epoch)
    }

    /// Switches to general proportions without deleting the saved avatar.
    pub fn clear_game_avatar(&mut self, epoch: u64) -> Result<JsonValue, String> {
        self.clear_game_avatar_impl(epoch)
    }

    /// Sets or clears a user-assigned display remark for a game avatar ID.
    pub fn set_game_avatar_name(
        &mut self,
        avatar_id: String,
        name: Option<String>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_game_avatar_name_impl(avatar_id, name, epoch)
    }

    /// Atomically updates coupled controller tracking fallback settings at the caller's profile epoch.
    pub fn set_driver_fallback_settings(
        &mut self,
        patch: JsonValue,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_driver_fallback_settings_impl(patch, epoch)
    }

    /// Validates a `.vrm`/`.glb` (or JSON) avatar file, saves it to the model library,
    /// and selects it in the active settings profile.
    pub fn set_vmc_avatar_glb(
        &mut self,
        name: String,
        bytes: Vec<u8>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.add_vmc_avatar_glb(name, bytes, epoch)
    }

    /// Validates a `.vrm`/`.glb` (or JSON) avatar file, saves it to the model library,
    /// and selects it in the active settings profile.
    pub fn add_vmc_avatar_glb(
        &mut self,
        name: String,
        bytes: Vec<u8>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.add_vmc_avatar_glb_impl(name, bytes, epoch)
    }

    /// Selects a previously saved VRM model from the saved library for the active settings profile.
    pub fn select_vmc_avatar(&mut self, id: String, epoch: u64) -> Result<JsonValue, String> {
        self.select_vmc_avatar_impl(id, epoch)
    }

    /// Removes a VRM model from the saved library. If active in the current profile, clears it there too.
    pub fn remove_vmc_avatar(&mut self, id: String, epoch: u64) -> Result<JsonValue, String> {
        self.remove_vmc_avatar_impl(id, epoch)
    }

    /// Clears the active settings profile's VMC avatar geometry.
    pub fn clear_vmc_avatar(&mut self, epoch: u64) -> Result<JsonValue, String> {
        self.clear_vmc_avatar_impl(epoch)
    }

    /// Validates and saves a custom audio file for a feedback sound slot.
    pub fn set_custom_sound(
        &mut self,
        slot: String,
        file_name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        self.set_custom_sound_impl(slot, file_name, bytes)
    }

    /// Removes any custom audio override for a feedback sound slot.
    pub fn clear_custom_sound(&mut self, slot: String) -> Result<JsonValue, String> {
        self.clear_custom_sound_impl(slot)
    }

    /// Reads the stored custom audio bytes for a feedback sound slot, or returns `null`.
    pub fn read_custom_sound(&self, slot: String) -> Result<Option<Vec<u8>>, String> {
        self.read_custom_sound_impl(slot)
    }

    /// Evaluates VRChat IK configuration warnings on supported desktop platforms, or returns null.
    pub fn get_vrc_warnings(&self) -> JsonValue {
        self.get_vrc_warnings_impl()
    }

    /// Mutes or unmutes a VRChat configuration warning and returns the updated report.
    pub fn set_vrc_warning_muted(&mut self, id: String, muted: bool) -> Result<JsonValue, String> {
        self.set_vrc_warning_muted_impl(id, muted)
    }

    /// Returns the bounded in-memory server log history merged chronologically with recent external driver logs.
    pub fn get_logs(&self) -> JsonValue {
        self.get_logs_impl()
    }

    /// Returns a lightweight metadata-only revision token for live server and external logs.
    pub fn get_logs_revision(&self) -> String {
        self.get_logs_revision_impl()
    }

    /// Clears the in-memory server log ring buffer and hides pre-existing external driver log lines.
    pub fn clear_logs(&self) {
        self.clear_logs_impl();
    }

    /// Returns per-tracker connection health metrics and the bounded session event log.
    pub fn get_connection_health(&self) -> JsonValue {
        self.get_connection_health_impl()
    }

    /// Clears the recorded session connection event log while retaining active tracker drop counts.
    pub fn clear_connection_events(&self) -> Result<(), String> {
        self.clear_connection_events_impl()
    }

    /// Lists exported server log files and external OpenVR driver / bindings-provider log files.
    pub fn list_log_files(&self) -> JsonValue {
        self.list_log_files_impl()
    }

    /// Reads structured entries from a listed log file (up to 4 MiB / 10,000 lines).
    pub fn read_log_file(&self, file_id: String) -> Result<JsonValue, String> {
        self.read_log_file_impl(file_id)
    }

    /// Returns rich tracking checklist evaluation details (enabled bits, public networks, SteamVR/Standable, affected trackers).
    pub fn get_checklist_details(&self) -> JsonValue {
        self.get_checklist_details_impl()
    }

    /// Unblocks and enables the selected OpenVR driver via SteamVR's local web helper.
    pub async fn enable_steamvr_driver(this: Instance<Self>) -> Result<(), String> {
        Self::enable_steamvr_driver_impl(this).await
    }

    /// Returns a live maintenance snapshot for SteamVR drivers, bindings provider, and tools.
    pub async fn maintenance_status(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::maintenance_status_impl(this).await
    }

    /// Executes a SteamVR OpenVR driver maintenance action (`register`, `unregister`,
    /// `switch_rust`, `switch_official`) natively in Rust without spawning PowerShell.
    pub async fn steamvr_driver_action(
        this: Instance<Self>,
        action: String,
    ) -> Result<String, String> {
        Self::steamvr_driver_action_impl(this, action).await
    }

    /// Sets whether the bindings provider automatically starts alongside SteamVR.
    pub fn set_bindings_provider_auto_start(&self, enabled: bool) -> Result<(), String> {
        self.set_bindings_provider_auto_start_impl(enabled)
    }

    /// Returns whether SteamVR startup/exit lifecycle integration is supported on this host OS.
    pub fn steamvr_lifecycle_supported(&self) -> bool {
        self.steamvr_lifecycle_supported_impl()
    }

    /// Checks whether DangoFBT starts with SteamVR and refreshes its manifest path.
    pub async fn read_start_with_steamvr(this: Instance<Self>) -> Result<Option<bool>, String> {
        Self::read_start_with_steamvr_impl(this).await
    }

    /// Registers or unregisters DangoFBT as a SteamVR startup overlay application.
    pub async fn sync_start_with_steamvr(
        this: Instance<Self>,
        enabled: bool,
    ) -> Result<(), String> {
        Self::sync_start_with_steamvr_impl(this, enabled).await
    }

    /// Sends a manual lifecycle command (`start`, `stop`, `restart`, `disable`) to the bindings provider.
    pub async fn bindings_provider_action(
        this: Instance<Self>,
        action: String,
    ) -> Result<(), String> {
        Self::bindings_provider_action_impl(this, action).await
    }

    /// Exports a portable `.zip` configuration backup in memory (works across desktop and mobile).
    pub async fn export_config_backup_bytes(
        this: Instance<Self>,
        include_media: bool,
        nsh_storage_json: Option<String>,
    ) -> Result<Vec<u8>, String> {
        Self::export_config_backup_bytes_impl(this, include_media, nsh_storage_json).await
    }

    /// Exports a portable `.zip` configuration backup atomically to `path` (or `<config_dir>/backups/` when `null`).
    pub async fn export_config_backup_to_path(
        this: Instance<Self>,
        path: Option<String>,
        include_media: bool,
        nsh_storage_json: Option<String>,
    ) -> Result<JsonValue, String> {
        Self::export_config_backup_to_path_impl(this, path, include_media, nsh_storage_json).await
    }

    /// Validates a `.zip` configuration backup from bytes and returns preview metadata for confirmation.
    pub async fn inspect_config_backup_bytes(
        this: Instance<Self>,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        Self::inspect_config_backup_bytes_impl(this, bytes).await
    }

    /// Validates a `.zip` configuration backup file on disk and returns preview metadata for confirmation.
    pub async fn inspect_config_backup_file(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        Self::inspect_config_backup_file_impl(this, path).await
    }

    /// Transactionally restores a `.zip` configuration backup from bytes after taking a safety snapshot.
    pub async fn import_config_backup_bytes(
        this: Instance<Self>,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        Self::import_config_backup_bytes_impl(this, bytes).await
    }

    /// Transactionally restores a `.zip` configuration backup file from disk after taking a safety snapshot.
    pub async fn import_config_backup_file(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        Self::import_config_backup_file_impl(this, path).await
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/` and returns the file path.
    pub fn export_logs(&self, min_level: Option<String>) -> Result<String, String> {
        self.export_logs_impl(min_level)
    }

    /// Exports either a specific viewed log file or selected log sources (including historical and
    /// external driver/provider logs) into `<config_dir>/logs/` and returns the resulting path.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<String>,
        source_filter: Option<String>,
        file_id: Option<String>,
    ) -> Result<String, String> {
        self.export_logs_filtered_impl(min_level, source_filter, file_id)
    }

    /// Returns Continuous Calibration enabled/bypassed state and per-tracker heading telemetry.
    pub fn get_continuous_calibration_state(&self) -> JsonValue {
        self.get_continuous_calibration_state_impl()
    }

    /// Enables or disables tap/button setup mode for Assign Trackers.
    pub fn set_tap_setup_mode(&mut self, enabled: bool) -> Result<(), String> {
        self.set_tap_setup_mode_impl(enabled)
    }

    /// Returns the latest tap/button setup-mode trigger `{ seq, key }` or `null`.
    pub fn poll_tap_setup(&self) -> JsonValue {
        self.poll_tap_setup_impl()
    }

    /// Toggles Continuous Calibration globally and returns the updated state.
    pub fn set_continuous_calibration_enabled(
        &mut self,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.set_continuous_calibration_enabled_impl(enabled)
    }

    /// Temporarily bypasses Continuous Calibration adjustments without clearing learned state.
    pub fn set_continuous_calibration_bypass(
        &mut self,
        bypassed: bool,
    ) -> Result<JsonValue, String> {
        self.set_continuous_calibration_bypass_impl(bypassed)
    }

    /// Returns user eye/standing height, bone proportion measurements, and calibration job status.
    pub fn get_user_proportions(&self) -> JsonValue {
        self.get_user_proportions_impl()
    }

    /// Saves standing or eye height without changing the wearer's bone lengths.
    pub fn save_height(
        &mut self,
        kind: String,
        metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.save_height_impl(&kind, metres, epoch)
    }

    /// Imports the profile measurements and lengths from a body proportions file.
    pub fn import_proportions(
        &mut self,
        json_body: String,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.import_proportions_impl(&json_body, epoch)
    }

    /// Recalculates bone lengths from the confirmed standing height in metres.
    pub fn set_user_height(
        &mut self,
        standing_height_metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_user_height_impl(standing_height_metres, epoch)
    }

    /// Applies one or more proportion edits (or resets defaults) atomically at the active profile epoch.
    pub fn set_bone_proportions(
        &mut self,
        updates: JsonValue,
        reset_to_defaults: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_bone_proportions_impl(updates, reset_to_defaults, epoch)
    }

    /// Atomically updates eye-height-conserving hip height and/or knee height at the active profile epoch.
    pub fn set_macro_proportions(
        &mut self,
        hip_height_metres: Option<f64>,
        knee_height_metres: Option<f64>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.set_macro_proportions_impl(hip_height_metres, knee_height_metres, epoch)
    }

    /// Samples one live raw controller height and yaw-invariant local gravity vector for quick leg measurement.
    pub fn sample_controller_height(
        &self,
        preferred_side: Option<String>,
        reference_gravity: Option<JsonValue>,
    ) -> Result<JsonValue, String> {
        self.sample_controller_height_impl(preferred_side.as_deref(), reference_gravity)
    }

    /// Validates and evaluates Floor -> Knee -> Hip controller captures into eye-height-conserving hip/knee heights.
    pub fn evaluate_quick_leg_measure(
        &self,
        floor: JsonValue,
        knee: JsonValue,
        hip: JsonValue,
    ) -> Result<JsonValue, String> {
        self.evaluate_quick_leg_measure_impl(floor, knee, hip)
    }

    /// Read-only live inspection of T-pose arm reach, symmetry, and level readiness from active controllers.
    pub fn inspect_arm_length(&self) -> Result<JsonValue, String> {
        self.inspect_arm_length_impl()
    }

    /// Evaluates 1..N captured single-arm reach samples into median upper/lower arm lengths for preview.
    pub fn evaluate_arm_length_measure(&self, samples: JsonValue) -> Result<JsonValue, String> {
        self.evaluate_arm_length_measure_impl(samples)
    }

    /// Cancels an active VR height calibration session.
    pub fn cancel_height_calibration(&mut self) -> Result<JsonValue, String> {
        self.cancel_height_calibration_impl()
    }

    /// Cancels an active Step Mounting calibration session.
    pub fn cancel_step_mounting(&mut self) -> Result<JsonValue, String> {
        self.cancel_step_mounting_impl()
    }

    /// Starts an AutoBone recording session at the active profile epoch.
    pub fn start_autobone_recording(
        &mut self,
        preserve_user_height: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.start_autobone_recording_impl(preserve_user_height, epoch)
    }

    /// Finishes movement capture early and begins AutoBone optimization after a neutral hold.
    pub fn finish_autobone_recording(&mut self, job_id: u64) -> Result<JsonValue, String> {
        self.finish_autobone_recording_impl(job_id)
    }

    /// Cancels or dismisses an AutoBone recording, worker job, result, or error state.
    pub fn cancel_autobone(&mut self, job_id: u64) -> Result<JsonValue, String> {
        self.cancel_autobone_impl(job_id)
    }

    /// Atomically applies ready AutoBone proportion estimates at the active profile epoch.
    pub fn apply_autobone(&mut self, job_id: u64, epoch: u64) -> Result<JsonValue, String> {
        self.apply_autobone_impl(job_id, epoch)
    }

    /// Converts legacy or current body proportions into current skeleton measurements.
    pub fn parse_proportions(json_body: String, eye_height: f32) -> Result<JsonValue, String> {
        let imported = dangofbt_state::parse_body_proportions(&json_body, eye_height)
            .map_err(|error| error.to_string())?;
        Ok(serde_json::json!({
            "bones": imported.bones,
            "legacy": imported.legacy,
        }))
    }

    /// Saves current or v21 body proportions JSON to the selected file.
    pub fn export_proportions(
        &self,
        json_body: String,
        path: String,
        format: String,
    ) -> Result<String, String> {
        self.export_proportions_impl(json_body, path, format)
    }

    /// Returns discovered unapproved Wi-Fi trackers waiting for an explicit decision.
    pub fn get_pending_wifi_devices(&self) -> JsonValue {
        self.get_pending_wifi_devices_impl()
    }

    /// Accepts (`"accept"`) or dismisses (`"ignore"`) a pending Wi-Fi tracker.
    pub fn decide_wifi_device(
        &mut self,
        id: String,
        decision: String,
    ) -> Result<JsonValue, String> {
        self.decide_wifi_device_impl(id, decision)
    }

    /// Discovers OTA-eligible Wi-Fi trackers and USB ESP serial targets.
    pub fn firmware_targets(&self) -> JsonValue {
        self.firmware_targets_impl()
    }

    /// Returns all active, completed, and failed firmware OTA jobs.
    pub fn firmware_jobs(&self) -> JsonValue {
        self.firmware_jobs_impl()
    }

    /// Stages a local `.bin` firmware image in memory for ESP OTA uploads.
    pub fn firmware_stage_local_image(
        &self,
        name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        self.firmware_stage_local_image_impl(name, bytes)
    }

    /// Enqueues ArduinoOTA uploads for one or more targets using a staged artifact ID.
    pub fn firmware_enqueue_ota(
        &self,
        targets: JsonValue,
        artifact_id: String,
        version: String,
    ) -> Result<JsonValue, String> {
        self.firmware_enqueue_ota_impl(targets, artifact_id, version)
    }

    /// Retries a failed OTA upload job.
    pub fn firmware_retry(&self, job_id: String) -> Result<JsonValue, String> {
        self.firmware_retry_impl(job_id)
    }

    /// Selects an OSCQuery-discovered VRChat OSC target and returns refreshed engine settings.
    pub fn select_vrc_osc_target(&self, target_id: String) -> Result<JsonValue, String> {
        self.select_vrc_osc_target_impl(target_id)
    }

    /// Controls capture and replay, including the local file history and operation markers.
    pub fn motion_session(
        &mut self,
        action: String,
        path: String,
        value: f64,
        end: f64,
    ) -> JsonValue {
        self.motion.request(
            &self.config,
            self.overview.borrow().bridge.engine(),
            &action,
            path,
            value,
            end,
        )
    }

    /// Applies a setting to the active engine profile (or global consent) and schedules persistence.
    pub fn set_engine_setting(
        &mut self,
        key: String,
        value: JsonValue,
    ) -> Result<JsonValue, String> {
        self.set_engine_setting_impl(key, value)
    }

    /// Adds a default settings or user profile without activating it.
    pub fn create_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        self.create_profile_impl(kind, name)
    }

    /// Duplicates an existing settings or user profile without activating it.
    pub fn duplicate_profile(
        &mut self,
        kind: String,
        source: String,
        name: String,
    ) -> Result<JsonValue, String> {
        self.duplicate_profile_impl(kind, source, name)
    }

    /// Renames a settings or user profile in place without changing active selection.
    pub fn rename_profile(
        &mut self,
        kind: String,
        old_name: String,
        new_name: String,
    ) -> Result<JsonValue, String> {
        self.rename_profile_impl(kind, old_name, new_name)
    }

    /// Removes an inactive profile and its backup.
    pub fn delete_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        self.delete_profile_impl(kind, name)
    }

    /// Changes the selected settings profile's persistent mute for a SolarXR checklist step.
    pub fn set_checklist_muted(&mut self, step: u32, muted: bool) -> Result<JsonValue, String> {
        self.set_checklist_muted_impl(step, muted)
    }

    /// Resets GUI preferences, engine tracking settings, or both to defaults.
    ///
    /// # Errors
    /// Throws if `scope` is unrecognized, saving fails, or the engine command fails.
    pub fn reset_settings(&mut self, scope: String) -> Result<JsonValue, String> {
        self.reset_settings_impl(scope)
    }

    /// Opens a serial console. Null selects the first recognized USB device.
    pub fn serial_start(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        self.serial_start_impl(selection, baud)
    }

    /// Reopens a serial console after an external tool (such as Wi-Fi provisioning) finishes.
    pub fn serial_resume_after_tool(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        self.serial_resume_after_tool_impl(selection, baud)
    }

    /// Returns current port availability and the viewed port's bounded line history.
    pub fn serial_poll(&mut self) -> JsonValue {
        self.serial_poll_impl()
    }

    /// Reconciles serial hotplug/reconnect state without serializing the full line array.
    pub fn serial_poll_status(&mut self) -> JsonValue {
        self.serial_poll_status_impl()
    }

    /// Switches the viewed port history without opening a serial handle.
    pub fn serial_inspect(&mut self, port: Option<String>) -> JsonValue {
        self.serial_inspect_impl(port)
    }

    /// Sends a supported console command to the named open port.
    pub fn serial_send_command(&mut self, port: String, command: String) -> Result<(), String> {
        self.serial_send_command_impl(port, command)
    }

    /// Sends a raw custom command line to the named open port.
    pub fn serial_send_raw_command(&mut self, port: String, command: String) -> Result<(), String> {
        self.serial_send_raw_command_impl(port, command)
    }

    /// Disconnects the currently open serial port while preserving retained per-port log lines.
    pub fn serial_disconnect(&mut self) -> JsonValue {
        self.serial_disconnect_impl()
    }

    /// Closes the active serial port on page leave while keeping selection, viewed port, and logs.
    pub fn serial_close_session(&mut self) -> JsonValue {
        self.serial_close_session_impl()
    }

    /// Temporarily releases the active serial port while another tool uses serial hardware.
    pub fn serial_pause_for_tool(&mut self) -> JsonValue {
        self.serial_pause_for_tool_impl()
    }

    /// Exports plain-text serial console output to `<config_dir>/logs/serial-logs-<secs>.txt`.
    pub fn serial_export_logs(&self, content: String) -> Result<String, String> {
        self.serial_export_logs_impl(content)
    }

    /// Provisions Wi-Fi credentials on the selected ESP bridge.
    pub fn serial_set_wifi(
        &mut self,
        port: String,
        ssid: String,
        password: String,
    ) -> Result<(), String> {
        self.serial_set_wifi_impl(port, ssid, password)
    }

    /// Clears retained serial console output for the specified (or active/viewed) port.
    pub fn serial_clear(&mut self, port: Option<String>) {
        self.serial_clear_impl(port);
    }

    /// Closes the serial port and stops its reader while preserving per-port log histories.
    pub fn serial_stop(&mut self) {
        self.serial_stop_impl();
    }

    /// Scans standard OS locations for SlimeVR (`vrconfig.yml` and `v22` JSON) installations.
    pub async fn discover_official_configs(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::discover_official_configs_impl(this).await
    }

    /// Imports a SlimeVR file or `v22` directory into this session's store and live engine.
    pub async fn import_official_config_path(
        this: Instance<Self>,
        path: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        Self::import_official_config_path_impl(this, path, create_new_profile, profile_name).await
    }

    /// Imports raw SlimeVR configuration text (`vrconfig.yml` or `.json`) into this session.
    pub async fn import_official_config_content(
        this: Instance<Self>,
        file_name: String,
        raw: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        Self::import_official_config_content_impl(
            this,
            file_name,
            raw,
            create_new_profile,
            profile_name,
        )
        .await
    }

    /// Static helper scanning standard OS locations for SlimeVR configurations.
    pub async fn discover_official_configs_auto() -> Result<JsonValue, String> {
        Self::discover_official_configs_auto_impl().await
    }

    /// Static helper importing a SlimeVR path into the shared runtime and config directory.
    pub async fn import_official_config_from_path_auto(
        path: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        Self::import_official_config_from_path_auto_impl(path, create_new_profile, profile_name)
            .await
    }

    /// Static helper importing raw SlimeVR config text into the shared runtime and config directory.
    pub async fn import_official_config_from_content_auto(
        file_name: String,
        raw: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        Self::import_official_config_from_content_auto_impl(
            file_name,
            raw,
            create_new_profile,
            profile_name,
        )
        .await
    }

    /// Temporarily admits a Wi-Fi tracker, or any new tracker when no MAC is given.
    pub fn allow_wifi_discovery(
        &self,
        mac_or_any: Option<String>,
        duration_secs: u32,
    ) -> Result<(), String> {
        self.allow_wifi_discovery_impl(mac_or_any, duration_secs)
    }

    /// Sets the durable receiver label. Null or an empty name restores its hardware name.
    pub fn rename_dongle(&mut self, dongle_id: String, name: Option<String>) -> Result<(), String> {
        self.rename_dongle_impl(dongle_id, name)
    }

    /// Sets the durable tracker label. Null or a blank name restores its hardware name.
    pub fn rename_tracker(
        &mut self,
        persistent_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        self.rename_tracker_impl(persistent_id, name)
    }

    /// Returns the host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    pub fn get_local_ip(&self) -> Option<String> {
        self.get_local_ip_impl()
    }

    /// Reads decimated, source-timestamped IMU diagnostic samples for one tracker since `cursor`.
    pub fn read_tracker_imu(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
        min_interval_ms: f64,
    ) -> JsonValue {
        self.read_tracker_imu_impl(slot, generation, cursor, min_interval_ms)
    }

    /// Reads 2 Hz radio RSSI/packet-loss history samples for one tracker since `cursor`.
    pub fn read_tracker_radio(&self, slot: u32, generation: u64, cursor: f64) -> JsonValue {
        self.read_tracker_radio_impl(slot, generation, cursor)
    }

    /// Returns persistent preferences and the latest hardware reports, including unsaved devices.
    pub fn get_device_metadata(&self) -> JsonValue {
        self.get_device_metadata_impl()
    }

    /// Requests one SlimeNRF report. Manual refresh bypasses the cached result.
    pub fn request_device_firmware(&self, kind: String, id: String, force: bool) {
        self.request_device_firmware_impl(&kind, id, force);
    }

    /// Sets a persistent tracker-specific magnetometer preference.
    pub fn set_tracker_magnetometer(
        &mut self,
        persistent_id: String,
        enabled: bool,
    ) -> Result<(), String> {
        self.set_tracker_magnetometer_impl(persistent_id, enabled)
    }

    /// Sets a per-bone tracker position offset (in meters) and updates live pose solving.
    #[allow(
        clippy::too_many_arguments,
        reason = "NSH FFI export uses flat scalar parameters"
    )]
    pub fn set_tracker_bone_offset(
        &mut self,
        slot: u32,
        generation: u32,
        epoch: u32,
        bone: String,
        x: f64,
        y: f64,
        z: f64,
    ) -> Result<(), String> {
        self.set_tracker_bone_offset_impl(slot, generation, epoch, bone, x, y, z)
    }

    /// Forgets a Wi-Fi tracker device, including all of its sensors and saved approval.
    pub fn forget_wifi_device(&mut self, mac_or_host: String) -> Result<(), String> {
        self.forget_wifi_device_impl(mac_or_host)
    }

    /// Lists disabled extension backups stored under `updates/extensions-disabled/`:
    /// `{ id, name, version, build, api, signer }` for each valid `.nshpkg` backup.
    ///
    /// # Errors
    /// Throws where the platform has no directory for extension packages, or it cannot be read.
    pub async fn list_disabled_extensions(this: Instance<Self>) -> Result<JsonValue, String> {
        let _ = this;
        Self::list_disabled_extensions_impl().await
    }

    /// Copies an active extension's `.nshpkg` into `updates/extensions-disabled/<id>.nshpkg`
    /// atomically so the caller can immediately uninstall it via `Extensions.uninstall(id)`
    /// while preserving it for restart-free re-enable. Any pre-existing backup is preserved
    /// in a hidden `.prev` snapshot until `finish_disable_backup` commits or rolls back.
    ///
    /// # Errors
    /// Throws for an invalid id, when the extension is not installed on disk,
    /// or when the backup cannot be written atomically.
    pub async fn backup_extension_for_disable(
        this: Instance<Self>,
        id: String,
    ) -> Result<(), String> {
        let _ = this;
        Self::backup_extension_for_disable_impl(id).await
    }

    /// Commits (`commit = true`) or rolls back (`commit = false`) a pending
    /// `backup_extension_for_disable` transaction after `Extensions.uninstall(id)` settles.
    ///
    /// # Errors
    /// Throws for an invalid id or when the staged snapshot cannot be restored or cleaned up.
    pub async fn finish_disable_backup(
        this: Instance<Self>,
        id: String,
        commit: bool,
    ) -> Result<(), String> {
        let _ = this;
        Self::finish_disable_backup_impl(id, commit).await
    }

    /// Reads the raw `.nshpkg` bytes of a disabled extension backup for restart-free
    /// re-enable via `Extensions.install(bytes)`.
    ///
    /// # Errors
    /// Throws for an invalid id, when no disabled backup exists, or when the backup is invalid.
    pub async fn read_disabled_extension_bytes(
        this: Instance<Self>,
        id: String,
    ) -> Result<Vec<u8>, String> {
        let _ = this;
        Self::read_disabled_extension_bytes_impl(id).await
    }

    /// Deletes a disabled extension backup under `updates/extensions-disabled/<id>.nshpkg`
    /// if present (idempotent).
    ///
    /// # Errors
    /// Throws for an invalid id or when the backup file cannot be removed.
    pub async fn remove_disabled_extension(this: Instance<Self>, id: String) -> Result<(), String> {
        let _ = this;
        Self::remove_disabled_extension_impl(id).await
    }

    /// Reads the raw bytes of a dropped `.nshpkg` extension package file at `path` so
    /// the caller can inspect and install the exact same bytes without re-reading disk.
    ///
    /// # Errors
    /// Throws when `path` is a folder, not an `.nshpkg` file, exceeds the size limit,
    /// or cannot be read.
    pub async fn read_extension_file(
        this: Instance<Self>,
        path: String,
    ) -> Result<Vec<u8>, String> {
        let _ = this;
        Self::read_extension_file_impl(path).await
    }

    /// Lists verified official bundled `.nshpkg` files shipped under
    /// `<app_assets>/bundled-extensions/`: `{ id, name, version, build, api, signer }`
    /// for each valid package, or `[]` when no bundled directory exists or on mobile.
    ///
    /// # Errors
    /// Throws if the bundled extensions directory is a symlink, cannot be read,
    /// or trust-root verification cannot be initialized.
    pub async fn list_bundled_extensions(
        this: Instance<Self>,
        sys: System,
    ) -> Result<JsonValue, String> {
        let _ = this;
        Self::list_bundled_extensions_impl(sys).await
    }

    /// Reads the raw `.nshpkg` bytes of an official bundled extension under
    /// `<app_assets>/bundled-extensions/<id>.nshpkg` for `Extensions.install(bytes)`.
    ///
    /// # Errors
    /// Throws for an invalid or non-official id, when the bundled package is missing,
    /// symlinked, oversized, or fails header validation, or on unsupported platforms.
    pub async fn read_bundled_extension_bytes(
        this: Instance<Self>,
        id: String,
    ) -> Result<Vec<u8>, String> {
        let _ = this;
        Self::read_bundled_extension_bytes_impl(id).await
    }

    /// Verifies the bytes of an extension package without installing it so the UI can
    /// show signed metadata before confirmation. Answers with `id`, `name`, `version`,
    /// `build`, `installedBuild`, `host`, `api`, `capabilities` and `signer`.
    ///
    /// # Errors
    /// Throws when the bytes are not a signed extension of this app that the
    /// app's roots certify, or when its build is not newer than the highest active
    /// or disabled build.
    pub async fn inspect_extension_bytes(
        this: Instance<Self>,
        bytes: Vec<u8>,
        sys: System,
    ) -> Result<JsonValue, String> {
        let _ = this;
        Self::inspect_extension_bytes_impl(bytes, sys).await
    }

    /// Fetches and verifies the root-signed extension revocation list (CRL) from the
    /// configured update origin and persists it into NSH's trust store when no extension
    /// trial is active. Answers with `{ status, sequence?, revokedInstalledIds }`.
    ///
    /// # Errors
    /// Throws when the platform does not support extensions, the fetched CRL fails
    /// signature or format verification, or the network or trust store read fails.
    pub async fn sync_extension_revocations(
        this: Instance<Self>,
        sys: System,
    ) -> Result<JsonValue, String> {
        let _ = this;
        Self::sync_extension_revocations_impl(sys).await
    }

    /// Reads the global, active profile, device, and UI configuration as text.
    ///
    /// # Errors
    /// Throws if a saved configuration document cannot be read.
    pub fn read_raw_config(&self) -> Result<String, String> {
        self.read_raw_config_impl()
    }

    /// Returns `true` on non-Linux platforms, or on Linux when tracker udev rules are installed.
    pub fn check_linux_udev_rules(&self) -> bool {
        self.check_linux_udev_rules_impl()
    }

    /// Classifies the running installation ownership, packaged updater configuration,
    /// available channels, extra portable user entries, and any previous handoff failure log.
    pub fn app_update_environment(&self) -> JsonValue {
        self.app_update_environment_impl()
    }

    /// Asynchronously classifies the running installation ownership and failure log off the UI thread
    /// so startup and pre-install rechecks never block rendering or tracking.
    pub async fn app_update_environment_async(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::app_update_environment_async_impl(this).await
    }

    /// Reports live activity blockers (`bvhRecording`, `motionRecording`, `calibrating`,
    /// `firmwareFlashing`, `steamvrRunning`, `connectedTrackers`) before an update restart.
    pub fn app_update_activity_blockers(&self) -> JsonValue {
        self.app_update_activity_blockers_impl()
    }

    /// Asynchronously probes the live SteamVR process off the UI thread and merges it with
    /// session activity blockers before replacing a Windows Portable directory.
    pub async fn app_update_activity_blockers_fresh_async(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        Self::app_update_activity_blockers_fresh_async_impl(this).await
    }

    /// Checks a packaged channel and returns its signed release, localized notes and matching asset.
    pub async fn check_app_update(
        this: Instance<Self>,
        channel: String,
        locale: String,
    ) -> Result<JsonValue, String> {
        Self::check_app_update_impl(this, channel, locale).await
    }

    /// Downloads and verifies the checked Windows Setup installer identified by `offer_id`
    /// into a private staging directory outside the installation path, emitting throttled
    /// `{ received, total }` progress callbacks on the engine thread.
    pub async fn download_windows_setup_update(
        this: Instance<Self>,
        offer_id: u64,
        #[args(progress)] on_progress: Callback<JsonValue>,
    ) -> Result<JsonValue, String> {
        Self::download_update_impl(
            this,
            offer_id,
            on_progress,
            app_updater::InstallRoute::Setup,
        )
        .await
    }

    /// Downloads and verifies the full archive for a portable channel switch.
    pub async fn download_standalone_update(
        this: Instance<Self>,
        offer_id: u64,
        #[args(progress)] on_progress: Callback<JsonValue>,
    ) -> Result<JsonValue, String> {
        Self::download_update_impl(
            this,
            offer_id,
            on_progress,
            app_updater::InstallRoute::Standalone,
        )
        .await
    }

    /// Backs up settings and replaces the portable installation. Restart after success.
    pub async fn install_standalone_update(
        this: Instance<Self>,
        offer_id: u64,
    ) -> Result<JsonValue, String> {
        Self::install_update_impl(this, offer_id, app_updater::InstallRoute::Standalone).await
    }

    /// Cancels either native desktop download and removes its partial file.
    pub fn cancel_windows_setup_download(&self) {
        self.cancel_windows_setup_download_impl();
    }

    /// Invalidates the cached desktop update offer and cancels an active download
    /// (for example when switching update channels).
    pub fn invalidate_windows_setup_offer(&self) {
        self.invalidate_windows_setup_offer_impl();
    }

    /// Re-verifies Windows installation ownership, activity blockers, and the staged installer
    /// digest for `offer_id` off the UI thread, then spawns the out-of-directory updater helper
    /// waiting for this process to exit.
    pub async fn prepare_windows_setup_handoff(
        this: Instance<Self>,
        offer_id: u64,
    ) -> Result<JsonValue, String> {
        Self::install_update_impl(this, offer_id, app_updater::InstallRoute::Setup).await
    }

    /// Removes the persisted Windows update handoff diagnostic log if present.
    pub fn clear_app_update_failure_log(&self) -> Result<(), String> {
        self.clear_app_update_failure_log_impl()
    }

    /// Reads legacy on-disk announcements files (`announcements-state.json` and
    /// `announcements-cache.json`) for one-time migration into NSH `Storage`.
    /// Returns `null` when neither file exists.
    pub fn read_legacy_announcements(&self) -> JsonValue {
        self.read_legacy_announcements_impl()
    }

    /// Removes legacy on-disk announcements files (`announcements-state.json` and/or
    /// `announcements-cache.json`) after NSH `Storage` persistence succeeds.
    ///
    /// # Errors
    /// Throws if an existing legacy file cannot be removed.
    pub fn retire_legacy_announcements(&self, state: bool, cache: bool) -> Result<(), String> {
        self.retire_legacy_announcements_impl(state, cache)
    }

    /// Whether startup succeeded and this session can submit commands.
    #[getter]
    pub fn is_attached(&self) -> bool {
        self.startup_error.is_none()
    }
}
