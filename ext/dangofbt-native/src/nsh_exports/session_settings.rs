use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use dangofbt_domain::{
    AnkleOffsetMode, BindingOffset, Bone, ChestOutputAnchor, Command, CommandReceipt,
    DriverSettingsPatch, FallbackChainTier, FallbackHandAvailability, FootOutputAnchor,
    GAME_OFFSET_BONES, GameAvatar, GameOffsets, GameProportions, HipOutputAnchor, Metres,
    ProfileEpoch, Revision,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::serial_console::SerialConsoleManager;
use dangofbt_host::{
    LogLevel, discover_official_configs, import_official_config_from_path,
    import_official_config_from_str,
};
use dangofbt_native_core::runtime_singleton::{
    StartupFailure, config_dir, try_shared_engine_handle, update_overlay_preferences,
};
use dangofbt_native_core::ui_prefs::{
    DEFAULT_PREFERENCE_KEYS, OverlayPreferences, PENDING_APP_UPDATE, UPDATE_CHANNEL,
    load_preferences_and_sync, normalized_preference,
};
use dangofbt_protocol::solarxr::{
    FallbackActiveMode, FallbackHandReason, FallbackHandState, FallbackHookStatus,
};
use dangofbt_protocol::vmc::{VrmOffsets, glb_json};
use dangofbt_state::{ConfigStore, PersistentSnapshot, UiSettingValue};
use nsh_core::JsonValue;
use nsh_core::element::{Instance, blocking};
use serde_json::{Map, json};

use crate::engine_bridge::EngineBridge;

use super::DangoFbtEngineSession;
use super::config_backup::{
    CONFIG_BACKUP_LOCK, is_config_backup_import_active, recover_unfinished_import_journals,
};
use super::formatters::{
    discovered_official_json, include_active, official_import_mode, official_import_result_json,
    parse_routing_output, profile_is_user, routing_cell_str, vrc_warning_json,
};
use super::media_storage::{
    CUSTOM_SOUND_SLOTS, LEGACY_CHIME_SLOT, MAX_CUSTOM_SOUND_BYTES, MAX_VRM_LIBRARY_ENTRIES,
    VRM_LIBRARY_LOCK, VrmLibraryEntry, custom_sounds_dir, detect_audio_extension,
    is_safe_storage_id, is_valid_slot_sound_filename, load_vrm_library, save_vrm_library,
    vrm_display_name, vrm_library_dir,
};
use super::ui_state::{
    ACTIVE_OVERVIEW, CHECKLIST_NAMES, OverviewListeners, UiCommand, UiState, configured_sentry_dsn,
    notify_active_overview, overview_rate,
};
use super::wire::{WireBone, wire_object};

fn default_game_percent() -> u8 {
    100
}

fn default_chest_rotation_percent() -> u8 {
    GameOffsets::DEFAULT_CHEST_ROTATION_PERCENT
}

fn game_proportions_json(p: GameProportions) -> JsonValue {
    let mut value = json!({
        "armPercent": p.arm_percent,
        "legPercent": p.leg_percent,
        "torsoPercent": p.torso_percent,
        "shoulderPercent": p.shoulder_percent,
        "hipPercent": p.hip_percent,
        "chestAnchor": p.chest_anchor.as_str(),
        "chestRotationPercent": p.chest_rotation_percent,
        "ankleMode": p.ankle_mode.as_str(),
        "elbowShiftCm": p.elbow_shift.0 * 100.0,
        "kneeShiftCm": p.knee_shift.0 * 100.0,
        "ankleHeightCm": p.ankle_height.0 * 100.0,
        "ankleShiftCm": p.ankle_shift.0 * 100.0,
        "chestShiftCm": p.chest_shift.0 * 100.0,
    });
    value["hipAnchor"] = match p.hip_anchor {
        HipOutputAnchor::Custom(percent) => percent.into(),
        preset => preset.as_str().into(),
    };
    value
}

fn game_points_json(points: &[BindingOffset; GAME_OFFSET_BONES.len()]) -> JsonValue {
    let limit = GameOffsets::LIMIT_CM;
    let point_cm = |m: Metres| (m.0 * 100.0).clamp(-limit, limit);
    JsonValue::Array(
        points
            .iter()
            .map(|point| {
                json!({
                    "up": point_cm(point.up),
                    "forward": point_cm(point.forward),
                })
            })
            .collect(),
    )
}

fn game_avatar_json(avatar: &GameAvatar) -> JsonValue {
    let mut value = game_proportions_json(avatar.proportions);
    if let Some(points) = &avatar.points {
        value["points"] = game_points_json(points);
    }
    value
}

impl DangoFbtEngineSession {
    pub(super) fn with_bridge(
        mut bridge: EngineBridge,
        startup_error: Option<StartupFailure>,
        config: ConfigStore,
    ) -> Self {
        let _ = recover_unfinished_import_journals(config.directory());
        let preferences = {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let (preferences, should_persist_prefs) = load_preferences_and_sync(&config);
            if should_persist_prefs && let Ok(json) = serde_json::to_vec_pretty(&preferences) {
                let _ = config.save_ui_preferences(&json);
            }
            preferences
        };
        let vrm_library = {
            let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            load_vrm_library(&config)
        };
        let ui = Rc::new(RefCell::new(UiState::from_preferences(&preferences)));
        let ui_listeners = Rc::default();
        bridge.set_rate(overview_rate(ui.borrow().fast_mode, true, true));
        let overview = Rc::new(RefCell::new(OverviewListeners::new(
            bridge,
            &config,
            Rc::clone(&ui),
            Rc::clone(&ui_listeners),
        )));
        ACTIVE_OVERVIEW.with(|slot| {
            *slot.borrow_mut() = Rc::downgrade(&overview);
        });
        Self {
            startup_error,
            overview,
            ui,
            config,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            serial: SerialConsoleManager::default(),
            cleared_external_logs: RefCell::default(),
            logs_clear_generation: Cell::new(0),
            preferences,
            vrm_library,
            ui_listeners,
            next_listener: 0,
            bvh_revision: None,
            motion: Default::default(),
            window_visible: true,
            window_focused: true,
        }
    }

    pub(super) fn config_snapshot(&self) -> Result<PersistentSnapshot, String> {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            Ok(engine.persistent_snapshot())
        } else {
            self.config.load().map_err(|err| err.to_string())
        }
    }

    pub(super) fn run_command(&self, command: Command) -> Result<(), String> {
        let ticket = self
            .overview
            .borrow()
            .bridge
            .dispatch_command(command)
            .map_err(|err| err.to_string())?;
        ticket
            .wait_blocking()
            .map(|_| ())
            .map_err(|err| err.to_string())
    }

    pub(super) fn run_command_checked(&self, command: Command) -> Result<CommandReceipt, String> {
        let ticket = self
            .overview
            .borrow()
            .bridge
            .dispatch_command(command)
            .map_err(|err| err.to_string())?;
        ticket.wait_blocking().map_err(|err| err.to_string())
    }

    pub(super) fn check_current_epoch(&self, epoch: u64) -> Result<(), String> {
        if let Some(engine) = self.overview.borrow().bridge.engine()
            && engine.overview_snapshot().profile_epoch.0 != epoch
        {
            return Err("stale profile epoch".into());
        }
        Ok(())
    }

    pub(super) fn listener_id(&mut self) -> u64 {
        let id = self.next_listener;
        self.next_listener += 1;
        id
    }

    pub(super) fn post_ui_state(&self) {
        let ui = self.ui.borrow();
        super::ui_state::broadcast_ui_state(&ui, &self.ui_listeners);
    }

    pub(super) fn apply_ui_command(&mut self, update: UiCommand, revision: Revision) {
        let UiCommand::BvhRecording(value) = update;
        let changed = {
            let mut ui = self.ui.borrow_mut();
            // Blocking ticket waits may complete on the UI thread in a different order.
            if self.bvh_revision.is_none_or(|last| revision > last) {
                self.bvh_revision = Some(revision);
                let mut diff = ui.bvh_recording != value;
                ui.bvh_recording = value;
                if value && ui.bvh_error.take().is_some() {
                    diff = true;
                }
                diff
            } else {
                false
            }
        };
        if changed {
            self.post_ui_state();
        }
    }

    pub(super) fn set_fast_mode_impl(&mut self, enabled: bool) {
        let changed = {
            let mut ui = self.ui.borrow_mut();
            if ui.fast_mode == enabled {
                false
            } else {
                ui.fast_mode = enabled;
                true
            }
        };
        if changed {
            let mut overview = self.overview.borrow_mut();
            overview.bridge.set_rate(overview_rate(
                enabled,
                self.window_visible,
                self.window_focused,
            ));
            overview.wake_poll();
            drop(overview);
            self.post_ui_state();
        }
    }

    pub(super) fn set_window_visible_impl(&mut self, visible: bool) {
        if self.window_visible != visible {
            self.window_visible = visible;
            let fast_mode = self.ui.borrow().fast_mode;
            let rate = overview_rate(fast_mode, visible, self.window_focused);
            let mut overview = self.overview.borrow_mut();
            overview.bridge.set_rate(rate);
            if visible {
                overview.poll(true);
            }
            overview.wake_poll();
        }
    }

    pub(super) fn set_window_focused_impl(&mut self, focused: bool) {
        if self.window_focused != focused {
            self.window_focused = focused;
            let fast_mode = self.ui.borrow().fast_mode;
            let rate = overview_rate(fast_mode, self.window_visible, focused);
            let mut overview = self.overview.borrow_mut();
            overview.bridge.set_rate(rate);
            overview.wake_poll();
        }
    }

    pub(super) fn set_theme_id_impl(&mut self, theme_id: String) {
        let normalized = normalized_preference("themeId", JsonValue::String(theme_id))
            .as_str()
            .expect("normalized theme")
            .to_owned();
        let changed = {
            let mut ui = self.ui.borrow_mut();
            if ui.theme_id == normalized {
                false
            } else {
                ui.theme_id = normalized;
                true
            }
        };
        if changed {
            self.post_ui_state();
        }
    }

    pub(super) fn set_locale_impl(&mut self, locale: String) {
        let changed = {
            let mut ui = self.ui.borrow_mut();
            if ui.locale == locale {
                false
            } else {
                ui.locale = locale;
                true
            }
        };
        if changed {
            self.post_ui_state();
        }
    }

    pub(super) fn get_preferences_impl(&self) -> JsonValue {
        JsonValue::Object(self.preferences.clone())
    }

    pub(super) fn set_preference_impl(
        &mut self,
        key: String,
        value: JsonValue,
    ) -> Result<JsonValue, String> {
        if is_config_backup_import_active() {
            return Err("configuration backup restore is in progress".into());
        }
        let value = normalized_preference(&key, value);
        let previous = if key == PENDING_APP_UPDATE && value.is_null() {
            self.preferences.remove(PENDING_APP_UPDATE)
        } else {
            self.preferences.insert(key.clone(), value)
        };
        let previous_pending = (key == UPDATE_CHANNEL)
            .then(|| self.preferences.remove(PENDING_APP_UPDATE))
            .flatten();
        let json = serde_json::to_vec_pretty(&self.preferences)
            .expect("UI preferences contain only JSON values");
        let save_result = {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            self.config.save_ui_preferences(&json)
        };
        if let Err(error) = save_result {
            if let Some(previous) = previous {
                self.preferences.insert(key, previous);
            } else {
                self.preferences.remove(&key);
            }
            if let Some(previous_pending) = previous_pending {
                self.preferences
                    .insert(PENDING_APP_UPDATE.to_owned(), previous_pending);
            }
            return Err(error.to_string());
        }
        self.apply_preferences(Some(&key));
        self.post_ui_state();
        Ok(self.get_preferences_impl())
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(super) fn set_pending_app_update_impl(
        &mut self,
        pending: Option<(&str, &str)>,
    ) -> Result<(), String> {
        let value = match pending {
            Some((version, channel)) => json!({
                "version": version,
                "channel": channel,
            }),
            None => JsonValue::Null,
        };
        self.set_preference_impl(PENDING_APP_UPDATE.to_owned(), value)
            .map(|_| ())
    }

    pub(super) fn apply_preferences(&mut self, changed_key: Option<&str>) {
        if matches!(changed_key, None | Some(UPDATE_CHANNEL)) {
            self.invalidate_windows_setup_offer_impl();
        }
        if matches!(
            changed_key,
            None | Some(
                "locale"
                    | "steamVrOverlay"
                    | "steamVrTrackerAlerts"
                    | "steamVrHidTrackerAlerts"
                    | "steamVrLowBatteryAlerts"
                    | "steamVrCalibrationGuide"
            )
        ) {
            update_overlay_preferences(OverlayPreferences::from_preferences(&self.preferences));
        }
        let theme = self.preferences["themeId"]
            .as_str()
            .expect("normalized theme");
        let locale = self.preferences["locale"]
            .as_str()
            .expect("normalized locale");
        let fast_mode = self.preferences["fastMode"]
            .as_bool()
            .expect("normalized fast mode");
        let fast_changed = {
            let mut ui = self.ui.borrow_mut();
            if ui.theme_id != theme {
                ui.theme_id = theme.to_owned();
            }
            if ui.locale != locale {
                ui.locale = locale.to_owned();
            }
            if ui.fast_mode != fast_mode {
                ui.fast_mode = fast_mode;
                true
            } else {
                false
            }
        };
        if fast_changed {
            let mut overview = self.overview.borrow_mut();
            overview.bridge.set_rate(overview_rate(
                fast_mode,
                self.window_visible,
                self.window_focused,
            ));
            overview.wake_poll();
        }
    }

    fn engine_profile_lists(&self) -> (Vec<String>, Vec<String>) {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            let catalog = engine.profile_catalog();
            (catalog.settings, catalog.user)
        } else {
            (
                self.config.list_settings_profiles(),
                self.config.list_user_profiles(),
            )
        }
    }

    fn engine_settings_values(snapshot: &PersistentSnapshot) -> Map<String, JsonValue> {
        let mut values = snapshot
            .settings()
            .ui_values()
            .map(|(key, value)| {
                let json = match value {
                    UiSettingValue::Bool(b) => JsonValue::Bool(b),
                    UiSettingValue::Integer(n) => n.into(),
                    UiSettingValue::Decimal(n) => n.into(),
                    UiSettingValue::Text(s) => s.into(),
                };
                (key.to_owned(), json)
            })
            .collect::<Map<_, _>>();
        values.insert(
            "errorReportingConsent".to_owned(),
            JsonValue::Bool(snapshot.global().error_reporting.consent == "ALLOWED"),
        );
        values
    }

    fn engine_shortcuts_json(snapshot: &PersistentSnapshot) -> Vec<JsonValue> {
        snapshot
            .settings()
            .keybinds()
            .into_iter()
            .map(|kb| {
                let keys: Vec<String> = kb
                    .binding
                    .split('+')
                    .map(|part| part.trim().to_ascii_uppercase())
                    .filter(|part| !part.is_empty())
                    .collect();
                let delay_ms = (kb.delay_secs.max(0.0) * 1000.0).round() as u32;
                wire_object([
                    ("id", kb.id.into()),
                    ("keys", keys.into()),
                    ("delayMs", delay_ms.into()),
                ])
            })
            .collect()
    }

    fn engine_routing_json(
        snapshot: &PersistentSnapshot,
        tracked_bones: u64,
        driver_connected: bool,
    ) -> Map<String, JsonValue> {
        let profile = snapshot.settings();
        let matrix = profile.routing_matrix(
            tracked_bones,
            driver_connected && profile.driver_enabled(),
            profile.vrchat_osc_enabled(),
            profile.vmc_enabled(),
        );
        let mut routing = Map::with_capacity(Bone::ALL.len());
        for bone in Bone::ALL {
            let cells = matrix[bone.index()];
            let bone_key = serde_json::to_value(WireBone(bone))
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_else(|| format!("{bone:?}"));
            routing.insert(
                bone_key,
                wire_object([
                    ("driver", routing_cell_str(cells[0]).into()),
                    ("vrchat", routing_cell_str(cells[1]).into()),
                    ("vmc", routing_cell_str(cells[2]).into()),
                ]),
            );
        }
        routing
    }

    fn engine_vmc_avatars_summary(
        &self,
        snapshot: &PersistentSnapshot,
    ) -> (Option<String>, Vec<JsonValue>) {
        let profile = snapshot.settings();
        let active_settings = snapshot.global().selected_settings_profile.as_str();
        let saved_vmc_name = self
            .preferences
            .get("vmcAvatarNames")
            .and_then(JsonValue::as_object)
            .and_then(|map| map.get(active_settings))
            .and_then(JsonValue::as_str);
        let active_vmc_id = profile.vmc_vrm_json().and_then(|_| {
            self.preferences
                .get("vmcAvatarIds")
                .and_then(JsonValue::as_object)
                .and_then(|map| map.get(active_settings))
                .and_then(JsonValue::as_str)
        });
        let vmc_avatar = profile
            .vmc_vrm_json()
            .map(|raw| vrm_display_name(raw, saved_vmc_name));
        let vmc_avatars: Vec<JsonValue> = self
            .vrm_library
            .iter()
            .map(|entry| {
                json!({
                    "id": entry.id,
                    "name": entry.name,
                    "active": active_vmc_id == Some(entry.id.as_str()),
                })
            })
            .collect();
        (vmc_avatar, vmc_avatars)
    }

    fn engine_osc_live_status(&self) -> (JsonValue, JsonValue) {
        self.overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| {
                let s = engine.vrchat_osc_status();
                let targets: Vec<JsonValue> = s
                    .discovered_targets
                    .iter()
                    .map(|target| {
                        json!({
                            "id": target.id,
                            "name": target.name,
                            "address": target.address,
                            "port": target.port,
                            "selected": target.selected,
                        })
                    })
                    .collect();
                let vrc = json!({
                    "enabled": s.enabled,
                    "avatarId": s.avatar_id,
                    "avatarEyeHeightM": s.avatar_eye_height_m,
                    "headsetHeightM": s.headset_height_m,
                    "wristDistanceM": s.wrist_distance_m,
                    "inputState": s.input_state,
                    "inputPort": s.input_port,
                    "inputError": s.input_error,
                    "lastInputElapsedMs": s.last_input_elapsed_ms,
                    "trackingDataState": s.tracking_data_state.as_str(),
                    "lastTrackingElapsedMs": s.last_tracking_elapsed_ms,
                    "outputState": s.output_state,
                    "outputAddress": s.output_address,
                    "outputPort": s.output_port,
                    "targetSource": s.target_source,
                    "lastFrameSentElapsedMs": s.last_frame_sent_elapsed_ms,
                    "oscqueryState": s.oscquery_state,
                    "oscqueryPort": s.oscquery_port,
                    "discoveredTargets": targets,
                });
                let v = engine.vmc_status();
                let vmc = json!({
                    "enabled": v.enabled,
                    "inputState": v.input_state,
                    "inputPort": v.input_port,
                    "inputError": v.input_error,
                    "lastInputElapsedMs": v.last_input_elapsed_ms,
                    "outputState": v.output_state,
                    "outputAddress": v.output_address,
                    "outputPort": v.output_port,
                    "outputError": v.output_error,
                    "lastFrameSentElapsedMs": v.last_frame_sent_elapsed_ms,
                    "vrmState": v.vrm_state,
                    "vrmError": v.vrm_error,
                });
                (vrc, vmc)
            })
            .unwrap_or((JsonValue::Null, JsonValue::Null))
    }

    fn engine_driver_fallback_status(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Null;
        };
        Self::driver_fallback_json(engine.driver_fallback_status(), || {
            engine.with_latest_pose_and_fallback(|opt| {
                opt.map(|(_, fb)| {
                    [
                        (
                            fb.left.availability,
                            fb.left_reduced.chain_tier,
                            fb.left_reduced.availability,
                        ),
                        (
                            fb.right.availability,
                            fb.right_reduced.chain_tier,
                            fb.right_reduced.availability,
                        ),
                    ]
                })
                .unwrap_or_default()
            })
        })
    }

    fn driver_fallback_json(
        mut status: dangofbt_host::DriverFallbackStatusSnapshot,
        raw_availability: impl FnOnce() -> [(
            FallbackHandAvailability,
            FallbackChainTier,
            FallbackHandAvailability,
        ); 2],
    ) -> JsonValue {
        if !status.negotiated {
            for (hand, raw) in [&mut status.left, &mut status.right]
                .into_iter()
                .zip(raw_availability())
            {
                (
                    hand.availability,
                    hand.reduced_chain_tier,
                    hand.reduced_availability,
                ) = raw;
            }
        }

        let hook_str = match status.hook_status {
            FallbackHookStatus::Disabled => "disabled",
            FallbackHookStatus::WaitingForPeer => "waiting_for_peer",
            FallbackHookStatus::PeerUnsupported => "peer_unsupported",
            FallbackHookStatus::RuntimeUnsupported => "runtime_unsupported",
            FallbackHookStatus::InstallFailed => "install_failed",
            FallbackHookStatus::Active => "active",
        };
        let avail_str = |a: FallbackHandAvailability| match a {
            FallbackHandAvailability::Unknown => "unknown",
            FallbackHandAvailability::Ready => "ready",
            FallbackHandAvailability::MissingHandImu => "missing_hand_imu",
            FallbackHandAvailability::MissingArmImu => "missing_arm_imu",
            FallbackHandAvailability::NeedsImuCalibration => "needs_imu_calibration",
            FallbackHandAvailability::SourceUnavailable => "source_unavailable",
            FallbackHandAvailability::NoPositionalHead => "no_positional_head",
            FallbackHandAvailability::DependsOnController => "depends_on_controller",
            FallbackHandAvailability::Paused => "paused",
            FallbackHandAvailability::ResetInProgress => "reset_in_progress",
        };
        let state_str = |s: FallbackHandState| match s {
            FallbackHandState::Unavailable => "unavailable",
            FallbackHandState::Checking => "checking",
            FallbackHandState::NeedsFullReset => "needs_full_reset",
            FallbackHandState::Pairing => "pairing",
            FallbackHandState::Armed => "armed",
            FallbackHandState::Overriding => "overriding",
            FallbackHandState::Recovering => "recovering",
            FallbackHandState::Suspended => "suspended",
        };
        let reason_str = |r: FallbackHandReason| match r {
            FallbackHandReason::None => "none",
            FallbackHandReason::TrackingLost => "tracking_lost",
            FallbackHandReason::Stalled => "stalled",
            FallbackHandReason::Diverged => "diverged",
            FallbackHandReason::AwaitingNativeMotion => "awaiting_native_motion",
            FallbackHandReason::NativeModelDisagreement => "native_model_disagreement",
            FallbackHandReason::TransformMismatch => "transform_mismatch",
            FallbackHandReason::NoController => "no_controller",
            FallbackHandReason::SpaceUnknown => "space_unknown",
            FallbackHandReason::SourceStale => "source_stale",
            FallbackHandReason::BudgetExhausted => "budget_exhausted",
        };
        let format_hand = |hand: &dangofbt_host::DriverFallbackHandStatus| {
            let mode = match hand.active_mode {
                FallbackActiveMode::None => "none",
                FallbackActiveMode::FullThreeImu => "full_three_imu",
                FallbackActiveMode::TwoImuAnchored => "two_imu_anchored",
                FallbackActiveMode::OneImuHinge => "one_imu_hinge",
            };
            let tier = match hand.reduced_chain_tier {
                FallbackChainTier::None => "none",
                FallbackChainTier::FullThreeImu => "full_three_imu",
                FallbackChainTier::TwoImuArm => "two_imu_arm",
                FallbackChainTier::OneImuUpperArm => "one_imu_upper_arm",
            };
            json!({
                "availability": avail_str(hand.availability),
                "activeMode": mode,
                "reducedChainTier": tier,
                "reducedAvailability": avail_str(hand.reduced_availability),
                "state": state_str(hand.state),
                "reason": reason_str(hand.reason),
                "controllerHardwareId": hand.controller_hardware_id,
                "virtualHandSuppressed": hand.virtual_hand_suppressed,
                "skeletalHandActive": hand.skeletal_hand_active,
                "divergenceM": hand.divergence_m,
            })
        };

        json!({
            "negotiated": status.negotiated,
            "hookStatus": hook_str,
            "left": format_hand(&status.left),
            "right": format_hand(&status.right),
        })
    }

    pub(super) fn get_engine_settings_impl(&self) -> JsonValue {
        let (mut settings, mut user) = self.engine_profile_lists();
        let sentry_configured = configured_sentry_dsn().is_some();
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => {
                return json!({
                    "values": {}, "profiles": { "settings": settings, "user": user },
                    "mutedChecklist": [], "shortcuts": [], "routing": null,
                    "driverBindings": "unavailable", "driverFallbackStatus": null,
                    "vmcAvatar": null, "vmcAvatars": [],
                    "vrcOscStatus": null, "vmcStatus": null,
                    "errorReportingConfigured": sentry_configured, "error": error,
                });
            }
        };
        include_active(&mut settings, &snapshot.global().selected_settings_profile);
        include_active(&mut user, &snapshot.global().selected_user_profile);
        let profile = snapshot.settings();
        let values = Self::engine_settings_values(&snapshot);
        let muted = CHECKLIST_NAMES
            .iter()
            .enumerate()
            .filter_map(|(index, name)| profile.checklist_step_muted(name).then_some(index + 1))
            .collect::<Vec<_>>();
        let shortcuts = Self::engine_shortcuts_json(&snapshot);
        let (tracked_bones, driver_connected) = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| {
                let cal = engine.calibration_status();
                (cal.routing_bones, cal.driver_connected)
            })
            .unwrap_or((0, false));
        let routing = Self::engine_routing_json(&snapshot, tracked_bones, driver_connected);
        let driver_bindings = if !self.is_attached() {
            "unavailable"
        } else if !profile.driver_enabled() {
            "disabled"
        } else if driver_connected {
            "connected"
        } else {
            "waiting"
        };
        let (vmc_avatar, vmc_avatars) = self.engine_vmc_avatars_summary(&snapshot);
        let (vrc_osc_status, vmc_status) = self.engine_osc_live_status();
        let driver_fallback_status = self.engine_driver_fallback_status();
        let offsets = snapshot.user().game_offsets;
        let mut game_offsets = game_proportions_json(offsets.proportions());
        game_offsets["enabled"] = offsets.enabled.into();
        game_offsets["proportionsEnabled"] = offsets.proportions_enabled.into();
        game_offsets["pointsEnabled"] = offsets.points_enabled.into();
        game_offsets["footAnchor"] = offsets.foot_anchor.as_str().into();
        game_offsets["points"] = game_points_json(&offsets.points);
        let mut avatars = Map::new();
        if let Some(id) = vrc_osc_status["avatarId"].as_str()
            && let Some(avatar) = snapshot.user().game_avatars.get(id)
        {
            avatars.insert(id.to_owned(), game_avatar_json(avatar));
        }
        let avatar_names: Map<String, JsonValue> = snapshot
            .user()
            .game_avatar_names
            .iter()
            .map(|(id, name)| (id.clone(), JsonValue::String(name.clone())))
            .collect();
        wire_object([
            ("gameOffsets", game_offsets),
            ("gameAvatars", JsonValue::Object(avatars)),
            ("gameAvatarNames", JsonValue::Object(avatar_names)),
            (
                "gameOffsetLimits",
                json!({
                    "cm": GameOffsets::LIMIT_CM,
                    "shiftCm": GameOffsets::SHIFT_LIMIT_CM,
                    "armMin": GameOffsets::MIN_ARM_PERCENT,
                    "armMax": GameOffsets::MAX_ARM_PERCENT,
                    "legMin": GameOffsets::MIN_LEG_PERCENT,
                    "legMax": GameOffsets::MAX_LEG_PERCENT,
                    "torsoMin": GameOffsets::MIN_TORSO_PERCENT,
                    "torsoMax": GameOffsets::MAX_TORSO_PERCENT,
                }),
            ),
            ("values", JsonValue::Object(values)),
            (
                "profiles",
                wire_object([("settings", settings.into()), ("user", user.into())]),
            ),
            ("mutedChecklist", muted.into()),
            ("shortcuts", JsonValue::Array(shortcuts)),
            ("routing", JsonValue::Object(routing)),
            (
                "manualTrackerOverlap",
                profile.manual_tracker_overlap().into(),
            ),
            ("driverBindings", driver_bindings.into()),
            ("driverFallbackStatus", driver_fallback_status),
            ("vmcAvatar", vmc_avatar.into()),
            ("vmcAvatars", JsonValue::Array(vmc_avatars)),
            ("vrcOscStatus", vrc_osc_status),
            ("vmcStatus", vmc_status),
            (
                "errorReportingConfigured",
                JsonValue::Bool(sentry_configured),
            ),
        ])
    }

    pub(super) fn set_keybind_impl(
        &mut self,
        id: String,
        keys: Vec<String>,
        delay_ms: u32,
    ) -> Result<JsonValue, String> {
        let binding = keys
            .into_iter()
            .map(|token| token.trim().to_ascii_uppercase())
            .filter(|token| !token.is_empty())
            .collect::<Vec<_>>()
            .join("+");
        self.run_command(Command::SetKeybind {
            id: id.into_boxed_str(),
            binding: binding.into_boxed_str(),
            delay_secs: delay_ms as f32 / 1000.0,
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn set_bone_routing_impl(
        &mut self,
        bones: Vec<String>,
        output: String,
        enabled: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let output = parse_routing_output(&output)?;
        let mut parsed = Vec::with_capacity(bones.len());
        for bone in bones {
            let wire: WireBone = serde_json::from_value(JsonValue::String(bone.clone()))
                .map_err(|_| format!("unknown bone: {bone}"))?;
            parsed.push(wire.0);
        }
        self.run_command(Command::SetBoneRouting {
            bones: parsed.into_boxed_slice(),
            output,
            enabled,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn list_game_avatars_impl(&self, epoch: u64) -> Result<JsonValue, String> {
        self.check_current_epoch(epoch)?;
        let snapshot = self.config_snapshot()?;
        Ok(JsonValue::Object(
            snapshot
                .user()
                .game_avatars
                .iter()
                .map(|(id, avatar)| (id.clone(), game_avatar_json(avatar)))
                .collect(),
        ))
    }

    pub(super) fn clear_game_avatar_impl(&mut self, epoch: u64) -> Result<JsonValue, String> {
        self.check_current_epoch(epoch)?;
        self.overview
            .borrow()
            .bridge
            .engine()
            .ok_or("tracking server unavailable")?
            .clear_game_avatar();
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn set_game_avatar_name_impl(
        &mut self,
        avatar_id: String,
        name: Option<String>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetGameAvatarName {
            avatar_id,
            name,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_engine_settings_impl())
    }

    fn parse_game_offsets(
        &self,
        value: JsonValue,
    ) -> Result<(GameOffsets, Option<String>, bool), String> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Edit {
            enabled: bool,
            arm_percent: u8,
            leg_percent: u8,
            #[serde(default = "default_game_percent")]
            torso_percent: u8,
            shoulder_percent: u8,
            hip_percent: u8,
            #[serde(default, deserialize_with = "super::wire::hip_anchor")]
            hip_anchor: HipOutputAnchor,
            #[serde(default, deserialize_with = "super::wire::chest_anchor")]
            chest_anchor: ChestOutputAnchor,
            #[serde(default = "default_chest_rotation_percent")]
            chest_rotation_percent: u8,
            #[serde(default, deserialize_with = "super::wire::ankle_mode")]
            ankle_mode: AnkleOffsetMode,
            chest_shift_cm: f32,
            elbow_shift_cm: f32,
            knee_shift_cm: f32,
            #[serde(default)]
            ankle_height_cm: f32,
            #[serde(default)]
            ankle_shift_cm: f32,
            current_avatar_id: Option<String>,
            avatar_id: Option<String>,
            #[serde(default)]
            remove_avatar: bool,
            #[serde(default)]
            avatar_points: bool,
            proportions_enabled: bool,
            points_enabled: bool,
            #[serde(default)]
            foot_anchor: Option<String>,
            #[serde(deserialize_with = "super::wire::game_points_cm")]
            points: [BindingOffset; GAME_OFFSET_BONES.len()],
        }
        let edit: Edit = serde_json::from_value(value).map_err(|error| error.to_string())?;
        let foot_anchor = match edit.foot_anchor.as_deref() {
            None => FootOutputAnchor::default(),
            Some(raw) => {
                FootOutputAnchor::parse(raw).ok_or_else(|| "invalid foot anchor".to_owned())?
            }
        };
        if edit.remove_avatar && edit.avatar_id.is_none() {
            return Err("missing avatar ID".into());
        }
        let targets_other = edit.avatar_id.is_some() && edit.avatar_id != edit.current_avatar_id;
        if (targets_other && !edit.remove_avatar)
            || !self
                .overview
                .borrow()
                .bridge
                .engine()
                .ok_or("tracking server unavailable")?
                .is_game_avatar(edit.current_avatar_id.as_deref())
        {
            return Err("The active avatar changed.".into());
        }
        let offsets = GameOffsets {
            enabled: edit.enabled,
            arm_percent: edit.arm_percent,
            leg_percent: edit.leg_percent,
            torso_percent: edit.torso_percent,
            shoulder_percent: edit.shoulder_percent,
            hip_percent: edit.hip_percent,
            hip_anchor: edit.hip_anchor,
            chest_anchor: edit.chest_anchor,
            chest_rotation_percent: edit.chest_rotation_percent,
            ankle_mode: edit.ankle_mode,
            chest_shift: Metres(edit.chest_shift_cm / 100.0),
            elbow_shift: Metres(edit.elbow_shift_cm / 100.0),
            knee_shift: Metres(edit.knee_shift_cm / 100.0),
            ankle_height: Metres(edit.ankle_height_cm / 100.0),
            ankle_shift: Metres(edit.ankle_shift_cm / 100.0),
            proportions_enabled: edit.proportions_enabled,
            points_enabled: edit.points_enabled,
            foot_anchor,
            points: edit.points,
            avatar_points: edit.avatar_points,
        };
        Ok((offsets, edit.avatar_id, edit.remove_avatar))
    }

    pub(super) fn preview_game_offsets_impl(
        &self,
        value: JsonValue,
        epoch: u64,
    ) -> Result<(), String> {
        let offsets = if value.is_null() {
            None
        } else {
            let (mut offsets, _, remove) = self.parse_game_offsets(value)?;
            if remove {
                return Err("cannot preview avatar deletion".into());
            }
            offsets.avatar_points = false;
            Some(offsets)
        };
        self.overview
            .borrow()
            .bridge
            .engine()
            .ok_or("tracking server unavailable")?
            .preview_game_offsets(ProfileEpoch(epoch), offsets)
    }

    pub(super) fn set_game_offsets_impl(
        &mut self,
        value: JsonValue,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let epoch = ProfileEpoch(epoch);
        let (offsets, avatar_id, remove) = self.parse_game_offsets(value)?;
        self.run_command(match avatar_id {
            Some(avatar_id) => Command::SetAvatarGameOffsets {
                avatar_id,
                offsets: if remove {
                    self.config_snapshot()?.user().game_offsets
                } else {
                    offsets
                },
                remove,
                epoch,
            },
            None if offsets.avatar_points => return Err("missing avatar ID".into()),
            None => Command::SetGameOffsets { offsets, epoch },
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn set_driver_fallback_settings_impl(
        &mut self,
        patch_json: JsonValue,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let Some(obj) = patch_json.as_object() else {
            return Err("driver fallback patch must be an object".into());
        };
        let opt_bool = |key: &str| -> Result<Option<bool>, String> {
            match obj.get(key) {
                None | Some(JsonValue::Null) => Ok(None),
                Some(JsonValue::Bool(v)) => Ok(Some(*v)),
                Some(_) => Err(format!("invalid boolean for {key}")),
            }
        };
        let opt_f32 = |key: &str| -> Result<Option<f32>, String> {
            match obj.get(key) {
                None | Some(JsonValue::Null) => Ok(None),
                Some(v) => v
                    .as_f64()
                    .filter(|n| n.is_finite())
                    .map(|n| Some(n as f32))
                    .ok_or_else(|| format!("invalid number for {key}")),
            }
        };
        let patch = DriverSettingsPatch {
            controller_tracking_fallback: opt_bool("enabled")?,
            controller_tracking_fallback_pose_deadzone: opt_f32("poseDeadzone")?,
            controller_tracking_fallback_interpolation: opt_bool("interpolation")?,
            controller_tracking_fallback_interpolation_range: opt_f32("interpolationRange")?,
            ..DriverSettingsPatch::default()
        };
        self.run_command(Command::UpdateDriverSettings {
            epoch: Some(ProfileEpoch(epoch)),
            patch,
        })?;
        Ok(self.get_engine_settings_impl())
    }

    fn log_vmc(&self, level: LogLevel, message: impl Into<Box<str>>) {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.push_log(level, "vmc", message);
        }
    }

    pub(super) fn add_vmc_avatar_glb_impl(
        &mut self,
        name: String,
        bytes: Vec<u8>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let label = if name.trim().is_empty() {
            "<unnamed>"
        } else {
            name.trim()
        };
        match self.add_vmc_avatar_glb_inner(&name, &bytes, epoch) {
            Ok((settings, display_name)) => {
                self.log_vmc(
                    LogLevel::Info,
                    format!("Loaded VRM avatar '{display_name}' from '{label}'"),
                );
                Ok(settings)
            }
            Err(err) => {
                self.log_vmc(
                    LogLevel::Warn,
                    format!("Failed to load VRM avatar '{label}': {err}"),
                );
                Err(err)
            }
        }
    }

    fn parse_vrm_payload(bytes: &[u8]) -> Result<&str, String> {
        if bytes.is_empty() {
            return Err("selected VRM/GLB file is empty".into());
        }
        let json_str = if bytes.starts_with(b"glTF") {
            glb_json(bytes).map_err(|err| err.to_string())?
        } else {
            std::str::from_utf8(bytes).map_err(|_| {
                "avatar file must be a valid .vrm/.glb binary or glTF JSON".to_owned()
            })?
        };
        VrmOffsets::from_json(json_str)
            .map_err(|err| format!("invalid VRM humanoid data: {err}"))?;
        Ok(json_str)
    }

    fn ensure_vrm_library_entry(
        &mut self,
        display_name: &str,
        json_str: &str,
    ) -> Result<(String, bool), String> {
        let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut library = load_vrm_library(&self.config);
        let existing_id = library.iter().find_map(|entry| {
            if entry.name != display_name {
                return None;
            }
            let path = vrm_library_dir(&self.config).join(format!("{}.json", entry.id));
            fs::read_to_string(path)
                .ok()
                .filter(|stored| stored == json_str)
                .map(|_| entry.id.clone())
        });
        if let Some(id) = existing_id {
            self.vrm_library = library;
            return Ok((id, false));
        }
        if library.len() >= MAX_VRM_LIBRARY_ENTRIES {
            return Err(format!(
                "saved VRM library limit ({MAX_VRM_LIBRARY_ENTRIES}) reached; remove an unused model first"
            ));
        }
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let mut suffix = 0_u32;
        let id = loop {
            let candidate = format!("vrm_{now_secs}_{suffix}");
            if !library.iter().any(|e| e.id == candidate) {
                break candidate;
            }
            suffix += 1;
        };
        let dir = vrm_library_dir(&self.config);
        fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
        let model_tmp = dir.join(format!("{id}.json.tmp"));
        let model_path = dir.join(format!("{id}.json"));
        fs::write(&model_tmp, json_str.as_bytes()).map_err(|err| err.to_string())?;
        if let Err(err) = fs::rename(&model_tmp, &model_path) {
            let _ = fs::remove_file(&model_tmp);
            return Err(err.to_string());
        }
        library.push(VrmLibraryEntry {
            id: id.clone(),
            name: display_name.to_owned(),
            added_unix_secs: now_secs,
        });
        if let Err(err) = save_vrm_library(&self.config, &library) {
            let _ = fs::remove_file(&model_path);
            return Err(err);
        }
        self.vrm_library = library;
        Ok((id, true))
    }

    fn apply_vrm_avatar_with_rollback(
        &mut self,
        entry_id: &str,
        display_name: &str,
        json_str: &str,
        created_new: bool,
        epoch: u64,
    ) -> Result<(), String> {
        let prev_vrm_json = self
            .config_snapshot()
            .ok()
            .and_then(|snap| snap.settings().vmc_vrm_json().map(str::to_owned));
        if let Err(err) = self.run_command_checked(Command::SetVmcVrmJson {
            vrm_json: Some(json_str.into()),
            epoch: ProfileEpoch(epoch),
        }) {
            if created_new {
                self.rollback_new_vrm_entry(entry_id);
            }
            return Err(err);
        }

        if let Err(err) = self.set_active_vmc_avatar_prefs(Some((entry_id, display_name))) {
            let _ = self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: prev_vrm_json.map(Into::into),
                epoch: ProfileEpoch(epoch),
            });
            if created_new {
                self.rollback_new_vrm_entry(entry_id);
            }
            return Err(err);
        }
        Ok(())
    }

    fn add_vmc_avatar_glb_inner(
        &mut self,
        name: &str,
        bytes: &[u8],
        epoch: u64,
    ) -> Result<(JsonValue, String), String> {
        let json_str = Self::parse_vrm_payload(bytes)?;
        self.check_current_epoch(epoch)?;
        let display_name = vrm_display_name(json_str, (!name.trim().is_empty()).then_some(name));
        let (entry_id, created_new) = self.ensure_vrm_library_entry(&display_name, json_str)?;
        self.apply_vrm_avatar_with_rollback(
            &entry_id,
            &display_name,
            json_str,
            created_new,
            epoch,
        )?;
        Ok((self.get_engine_settings_impl(), display_name))
    }

    pub(super) fn select_vmc_avatar_impl(
        &mut self,
        id: String,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        match self.select_vmc_avatar_inner(&id, epoch) {
            Ok((settings, name)) => {
                self.log_vmc(
                    LogLevel::Info,
                    format!("Selected VRM avatar '{name}' ({id})"),
                );
                Ok(settings)
            }
            Err(err) => {
                self.log_vmc(
                    LogLevel::Warn,
                    format!("Failed to select VRM avatar '{id}': {err}"),
                );
                Err(err)
            }
        }
    }

    fn select_vmc_avatar_inner(
        &mut self,
        id: &str,
        epoch: u64,
    ) -> Result<(JsonValue, String), String> {
        if !is_safe_storage_id(id) {
            return Err("invalid VRM model ID".into());
        }
        let (entry, json_str) = {
            let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let library = load_vrm_library(&self.config);
            let Some(entry) = library.iter().find(|e| e.id == id).cloned() else {
                return Err("saved VRM model not found".into());
            };
            self.vrm_library = library;
            let path = vrm_library_dir(&self.config).join(format!("{id}.json"));
            let json_str = fs::read_to_string(&path)
                .map_err(|err| format!("failed to read saved VRM model: {err}"))?;
            (entry, json_str)
        };
        VrmOffsets::from_json(&json_str)
            .map_err(|err| format!("saved VRM model is invalid: {err}"))?;
        let prev_vrm_json = self
            .config_snapshot()
            .ok()
            .and_then(|snap| snap.settings().vmc_vrm_json().map(str::to_owned));
        self.run_command_checked(Command::SetVmcVrmJson {
            vrm_json: Some(json_str.into()),
            epoch: ProfileEpoch(epoch),
        })?;
        if let Err(err) = self.set_active_vmc_avatar_prefs(Some((&entry.id, &entry.name))) {
            let _ = self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: prev_vrm_json.map(Into::into),
                epoch: ProfileEpoch(epoch),
            });
            return Err(err);
        }
        Ok((self.get_engine_settings_impl(), entry.name))
    }

    pub(super) fn remove_vmc_avatar_impl(
        &mut self,
        id: String,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        match self.remove_vmc_avatar_inner(&id, epoch) {
            Ok(settings) => {
                self.log_vmc(LogLevel::Info, format!("Removed VRM avatar '{id}'"));
                Ok(settings)
            }
            Err(err) => {
                self.log_vmc(
                    LogLevel::Warn,
                    format!("Failed to remove VRM avatar '{id}': {err}"),
                );
                Err(err)
            }
        }
    }

    fn remove_vmc_avatar_inner(&mut self, id: &str, epoch: u64) -> Result<JsonValue, String> {
        if !is_safe_storage_id(id) {
            return Err("invalid VRM model ID".into());
        }
        self.check_current_epoch(epoch)?;
        {
            let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let library = load_vrm_library(&self.config);
            if !library.iter().any(|e| e.id == id) {
                return Err("saved VRM model not found".into());
            }
            self.vrm_library = library;
        }
        let active_in_current = self
            .config_snapshot()
            .ok()
            .and_then(|snap| {
                let profile_name = snap.global().selected_settings_profile.as_str();
                self.preferences
                    .get("vmcAvatarIds")
                    .and_then(JsonValue::as_object)
                    .and_then(|map| map.get(profile_name))
                    .and_then(JsonValue::as_str)
                    .map(|active| active == id)
            })
            .unwrap_or(false);
        if active_in_current {
            self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: None,
                epoch: ProfileEpoch(epoch),
            })?;
            self.set_active_vmc_avatar_prefs(None)?;
        }
        {
            let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let mut next_library = load_vrm_library(&self.config);
            if let Some(pos) = next_library.iter().position(|e| e.id == id) {
                next_library.remove(pos);
                save_vrm_library(&self.config, &next_library)?;
            }
            self.vrm_library = next_library;
            let _ = fs::remove_file(vrm_library_dir(&self.config).join(format!("{id}.json")));
        }
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn clear_vmc_avatar_impl(&mut self, epoch: u64) -> Result<JsonValue, String> {
        let result = (|| -> Result<JsonValue, String> {
            self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: None,
                epoch: ProfileEpoch(epoch),
            })?;
            self.set_active_vmc_avatar_prefs(None)?;
            Ok(self.get_engine_settings_impl())
        })();
        match &result {
            Ok(_) => self.log_vmc(LogLevel::Info, "Cleared active VRM avatar"),
            Err(err) => self.log_vmc(LogLevel::Warn, format!("Failed to clear VRM avatar: {err}")),
        }
        result
    }

    fn rollback_new_vrm_entry(&mut self, id: &str) {
        let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut library = load_vrm_library(&self.config);
        if let Some(pos) = library.iter().position(|e| e.id == id) {
            library.remove(pos);
            let _ = save_vrm_library(&self.config, &library);
        }
        self.vrm_library = library;
        let _ = fs::remove_file(vrm_library_dir(&self.config).join(format!("{id}.json")));
    }

    fn save_vmc_avatar_pref_maps(
        &mut self,
        names: Map<String, JsonValue>,
        ids: Map<String, JsonValue>,
    ) -> Result<(), String> {
        if is_config_backup_import_active() {
            return Err("configuration backup restore is in progress".into());
        }
        let prev_names = self
            .preferences
            .insert("vmcAvatarNames".into(), JsonValue::Object(names));
        let prev_ids = self
            .preferences
            .insert("vmcAvatarIds".into(), JsonValue::Object(ids));
        let json = serde_json::to_vec_pretty(&self.preferences)
            .expect("UI preferences contain only JSON values");
        let save_result = {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            self.config.save_ui_preferences(&json)
        };
        if let Err(error) = save_result {
            if let Some(prev) = prev_names {
                self.preferences.insert("vmcAvatarNames".into(), prev);
            } else {
                self.preferences.remove("vmcAvatarNames");
            }
            if let Some(prev) = prev_ids {
                self.preferences.insert("vmcAvatarIds".into(), prev);
            } else {
                self.preferences.remove("vmcAvatarIds");
            }
            return Err(error.to_string());
        }
        Ok(())
    }

    fn copy_vmc_avatar_prefs(
        &mut self,
        from_profile: &str,
        to_profile: &str,
        remove_source: bool,
    ) -> Result<(), String> {
        let mut names = self
            .preferences
            .get("vmcAvatarNames")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let mut ids = self
            .preferences
            .get("vmcAvatarIds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let copied_name = if remove_source {
            names.remove(from_profile)
        } else {
            names.get(from_profile).cloned()
        };
        let copied_id = if remove_source {
            ids.remove(from_profile)
        } else {
            ids.get(from_profile).cloned()
        };
        match copied_name {
            Some(v) => {
                names.insert(to_profile.to_owned(), v);
            }
            None => {
                names.remove(to_profile);
            }
        }
        match copied_id {
            Some(v) => {
                ids.insert(to_profile.to_owned(), v);
            }
            None => {
                ids.remove(to_profile);
            }
        }
        self.save_vmc_avatar_pref_maps(names, ids)
    }

    fn remove_vmc_avatar_prefs_for(&mut self, profile: &str) -> Result<(), String> {
        let mut names = self
            .preferences
            .get("vmcAvatarNames")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let mut ids = self
            .preferences
            .get("vmcAvatarIds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let changed = names.remove(profile).is_some() | ids.remove(profile).is_some();
        if changed {
            self.save_vmc_avatar_pref_maps(names, ids)?;
        }
        Ok(())
    }

    fn set_active_vmc_avatar_prefs(&mut self, active: Option<(&str, &str)>) -> Result<(), String> {
        let snapshot = self.config_snapshot()?;
        let profile_name = snapshot.global().selected_settings_profile.clone();
        let mut names = self
            .preferences
            .get("vmcAvatarNames")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let mut ids = self
            .preferences
            .get("vmcAvatarIds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        match active {
            Some((id, name)) => {
                names.insert(profile_name.clone(), JsonValue::String(name.to_owned()));
                ids.insert(profile_name, JsonValue::String(id.to_owned()));
            }
            None => {
                names.remove(&profile_name);
                ids.remove(&profile_name);
            }
        }
        self.save_vmc_avatar_pref_maps(names, ids)
    }

    pub(super) fn set_custom_sound_impl(
        &mut self,
        slot: String,
        file_name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        if !CUSTOM_SOUND_SLOTS.contains(&slot.as_str()) {
            return Err(format!("unknown sound slot: {slot}"));
        }
        if bytes.is_empty() {
            return Err("selected audio file is empty".into());
        }
        if bytes.len() > MAX_CUSTOM_SOUND_BYTES {
            return Err("selected audio file exceeds 5 MB limit".into());
        }
        let ext = detect_audio_extension(&bytes).ok_or_else(|| {
            "unsupported audio format (expected WAV, OGG, FLAC, or MP3)".to_owned()
        })?;
        let display = PathBuf::from(file_name.trim())
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(slot.as_str())
            .to_owned();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let stored_file = format!("{slot}-{stamp}.{ext}");
        let dir = custom_sounds_dir(&self.config);
        fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
        let tmp_path = dir.join(format!(".{stored_file}.tmp"));
        let final_path = dir.join(&stored_file);
        fs::write(&tmp_path, &bytes).map_err(|err| err.to_string())?;
        if let Err(err) = fs::rename(&tmp_path, &final_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(err.to_string());
        }

        let prev_file = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object)
            .and_then(|map| map.get(&slot))
            .and_then(|entry| entry.get("storedFile"))
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let prev_legacy_file = if slot == "chime" {
            self.preferences
                .get("customSounds")
                .and_then(JsonValue::as_object)
                .and_then(|map| map.get(LEGACY_CHIME_SLOT))
                .and_then(|entry| entry.get("storedFile"))
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
        } else {
            None
        };

        let mut sounds = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        if slot == "chime" {
            sounds.remove(LEGACY_CHIME_SLOT);
        }
        sounds.insert(
            slot.clone(),
            json!({
                "fileName": display,
                "storedFile": stored_file,
            }),
        );
        let result = self.set_preference_impl("customSounds".into(), JsonValue::Object(sounds));
        if result.is_err() {
            let _ = fs::remove_file(&final_path);
            return result;
        }
        if let Some(prev) = prev_file
            && prev != stored_file
            && is_valid_slot_sound_filename(&slot, &prev)
        {
            let _ = fs::remove_file(dir.join(prev));
        }
        if let Some(prev_legacy) = prev_legacy_file
            && prev_legacy != stored_file
            && is_valid_slot_sound_filename(LEGACY_CHIME_SLOT, &prev_legacy)
        {
            let _ = fs::remove_file(dir.join(prev_legacy));
        }
        result
    }

    pub(super) fn clear_custom_sound_impl(&mut self, slot: String) -> Result<JsonValue, String> {
        if !CUSTOM_SOUND_SLOTS.contains(&slot.as_str()) {
            return Err(format!("unknown sound slot: {slot}"));
        }
        let mut sounds = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        let prev_file = sounds.remove(&slot).and_then(|prev| {
            prev.get("storedFile")
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
        });
        let prev_legacy_file = if slot == "chime" {
            sounds.remove(LEGACY_CHIME_SLOT).and_then(|prev| {
                prev.get("storedFile")
                    .and_then(JsonValue::as_str)
                    .map(str::to_owned)
            })
        } else {
            None
        };
        let result = self.set_preference_impl("customSounds".into(), JsonValue::Object(sounds));
        if result.is_ok() {
            if let Some(stored_file) = prev_file
                && is_valid_slot_sound_filename(&slot, &stored_file)
            {
                let _ = fs::remove_file(custom_sounds_dir(&self.config).join(stored_file));
            }
            if let Some(stored_file) = prev_legacy_file
                && is_valid_slot_sound_filename(LEGACY_CHIME_SLOT, &stored_file)
            {
                let _ = fs::remove_file(custom_sounds_dir(&self.config).join(stored_file));
            }
        }
        result
    }

    pub(super) fn read_custom_sound_impl(&self, slot: String) -> Result<Option<Vec<u8>>, String> {
        if !CUSTOM_SOUND_SLOTS.contains(&slot.as_str()) {
            return Err(format!("unknown sound slot: {slot}"));
        }
        let sounds = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object);
        let dir = custom_sounds_dir(&self.config);
        let try_slot = |candidate_slot: &str| -> Result<Option<Vec<u8>>, String> {
            let Some(stored_file) = sounds
                .and_then(|map| map.get(candidate_slot))
                .and_then(|entry| entry.get("storedFile"))
                .and_then(JsonValue::as_str)
            else {
                return Ok(None);
            };
            if !is_valid_slot_sound_filename(candidate_slot, stored_file) {
                return Ok(None);
            }
            match fs::read(dir.join(stored_file)) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(err) => Err(err.to_string()),
            }
        };
        if let Some(bytes) = try_slot(&slot)? {
            return Ok(Some(bytes));
        }
        if slot == "chime" {
            return try_slot(LEGACY_CHIME_SLOT);
        }
        Ok(None)
    }

    pub(super) fn get_vrc_warnings_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Null;
        };
        match engine.vrc_warnings() {
            Some(reports) => JsonValue::Array(reports.iter().map(vrc_warning_json).collect()),
            None => JsonValue::Null,
        }
    }

    pub(super) fn set_vrc_warning_muted_impl(
        &mut self,
        id: String,
        muted: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetVrcWarningMuted {
            id: id.into_boxed_str(),
            muted,
        })?;
        Ok(self.get_vrc_warnings_impl())
    }

    pub(super) fn select_vrc_osc_target_impl(
        &self,
        target_id: String,
    ) -> Result<JsonValue, String> {
        {
            let overview = self.overview.borrow();
            let engine = overview.bridge.engine().ok_or("engine not attached")?;
            engine.select_vrchat_osc_target(&target_id)?;
        }
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn set_engine_setting_impl(
        &mut self,
        key: String,
        value: JsonValue,
    ) -> Result<JsonValue, String> {
        if key == "errorReportingConsent" {
            let allowed = value
                .as_bool()
                .ok_or_else(|| "errorReportingConsent must be a boolean".to_owned())?;
            self.run_command(Command::SetErrorReportingConsent { allowed })?;
            return Ok(self.get_engine_settings_impl());
        }
        self.run_command(Command::SetEngineSetting {
            key: key.into_boxed_str(),
            json: value.to_string().into_boxed_str(),
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn create_profile_impl(
        &mut self,
        kind: String,
        name: String,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::CreateProfile {
            user: profile_is_user(&kind)?,
            name: name.into_boxed_str(),
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn duplicate_profile_impl(
        &mut self,
        kind: String,
        source: String,
        name: String,
    ) -> Result<JsonValue, String> {
        let user = profile_is_user(&kind)?;
        self.run_command(Command::DuplicateProfile {
            user,
            source: source.clone().into_boxed_str(),
            name: name.clone().into_boxed_str(),
        })?;
        if !user {
            self.copy_vmc_avatar_prefs(&source, &name, false)?;
        }
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn rename_profile_impl(
        &mut self,
        kind: String,
        old_name: String,
        new_name: String,
    ) -> Result<JsonValue, String> {
        let user = profile_is_user(&kind)?;
        self.run_command(Command::RenameProfile {
            user,
            old_name: old_name.clone().into_boxed_str(),
            new_name: new_name.clone().into_boxed_str(),
        })?;
        if !user {
            self.copy_vmc_avatar_prefs(&old_name, &new_name, true)?;
        }
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn delete_profile_impl(
        &mut self,
        kind: String,
        name: String,
    ) -> Result<JsonValue, String> {
        let user = profile_is_user(&kind)?;
        self.run_command(Command::DeleteProfile {
            user,
            name: name.clone().into_boxed_str(),
        })?;
        if !user {
            let _ = self.remove_vmc_avatar_prefs_for(&name);
        }
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn set_checklist_muted_impl(
        &mut self,
        step: u32,
        muted: bool,
    ) -> Result<JsonValue, String> {
        let name = step
            .checked_sub(1)
            .and_then(|i| CHECKLIST_NAMES.get(i as usize))
            .ok_or_else(|| format!("unknown checklist step: {step}"))?;
        self.run_command(Command::SetChecklistMuted {
            step: (*name).into(),
            muted,
        })?;
        Ok(self.get_engine_settings_impl())
    }

    pub(super) fn reset_settings_impl(&mut self, scope: String) -> Result<JsonValue, String> {
        if !matches!(scope.as_str(), "gui" | "server" | "all") {
            return Err(format!("unsupported reset scope: {scope}"));
        }
        if is_config_backup_import_active() {
            return Err("configuration backup restore is in progress".into());
        }
        if matches!(scope.as_str(), "server" | "all") {
            self.run_command(Command::ResetSettings)?;
        }
        if matches!(scope.as_str(), "gui" | "all") {
            let mut next = Map::new();
            for key in DEFAULT_PREFERENCE_KEYS {
                let value = normalized_preference(key, JsonValue::Null);
                next.insert(key.to_owned(), value);
            }
            let json =
                serde_json::to_vec_pretty(&next).expect("UI preferences contain only JSON values");
            {
                let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                self.config
                    .save_ui_preferences(&json)
                    .map_err(|err| err.to_string())?;
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                {
                    let _ = super::session_maintenance::retire_legacy_announcements_in(
                        self.config.directory(),
                        true,
                        false,
                    );
                }
            }
            self.preferences = next;
            self.apply_preferences(None);
            self.post_ui_state();
        }
        Ok(json!({
            "preferences": JsonValue::Object(self.preferences.clone()),
            "engine": self.get_engine_settings_impl(),
        }))
    }

    pub(super) async fn discover_official_configs_impl(
        this: Instance<Self>,
    ) -> Result<JsonValue, String> {
        let own_dir = this.with(|session| session.config.directory().to_path_buf());
        let found = blocking(move || discover_official_configs(Some(&own_dir)))
            .await
            .map_err(|err| err.to_string())?;
        Ok(JsonValue::Array(
            found.into_iter().map(discovered_official_json).collect(),
        ))
    }

    pub(super) async fn import_official_config_path_impl(
        this: Instance<Self>,
        path: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        let mode = official_import_mode(create_new_profile, profile_name);
        let result = blocking(move || {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let store = ConfigStore::new(dir);
            import_official_config_from_path(
                std::path::Path::new(&path),
                &store,
                engine.as_ref(),
                mode,
            )
        })
        .await
        .map_err(|err| err.to_string())??;
        if !this.is_disposed() {
            this.with_mut(|session| session.overview.borrow_mut().poll(true));
        }
        Ok(official_import_result_json(result))
    }

    pub(super) async fn import_official_config_content_impl(
        this: Instance<Self>,
        file_name: String,
        raw: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        let (dir, engine) = this.with(|session| {
            (
                session.config.directory().to_path_buf(),
                session.overview.borrow().bridge.engine().cloned(),
            )
        });
        let mode = official_import_mode(create_new_profile, profile_name);
        let result = blocking(move || {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let store = ConfigStore::new(dir);
            import_official_config_from_str(&file_name, &raw, &store, engine.as_ref(), mode)
        })
        .await
        .map_err(|err| err.to_string())??;
        if !this.is_disposed() {
            this.with_mut(|session| session.overview.borrow_mut().poll(true));
        }
        Ok(official_import_result_json(result))
    }

    pub(super) async fn discover_official_configs_auto_impl() -> Result<JsonValue, String> {
        let own_dir = config_dir();
        let found = blocking(move || discover_official_configs(Some(&own_dir)))
            .await
            .map_err(|err| err.to_string())?;
        Ok(JsonValue::Array(
            found.into_iter().map(discovered_official_json).collect(),
        ))
    }

    pub(super) async fn import_official_config_from_path_auto_impl(
        path: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        let engine = try_shared_engine_handle();
        let dir = engine
            .as_ref()
            .map_or_else(config_dir, |handle| handle.config_dir().to_path_buf());
        let mode = official_import_mode(create_new_profile, profile_name);
        let result = blocking(move || {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let store = ConfigStore::new(dir);
            import_official_config_from_path(
                std::path::Path::new(&path),
                &store,
                engine.as_ref(),
                mode,
            )
        })
        .await
        .map_err(|err| err.to_string())??;
        notify_active_overview();
        Ok(official_import_result_json(result))
    }

    pub(super) async fn import_official_config_from_content_auto_impl(
        file_name: String,
        raw: String,
        create_new_profile: bool,
        profile_name: Option<String>,
    ) -> Result<JsonValue, String> {
        let engine = try_shared_engine_handle();
        let dir = engine
            .as_ref()
            .map_or_else(config_dir, |handle| handle.config_dir().to_path_buf());
        let mode = official_import_mode(create_new_profile, profile_name);
        let result = blocking(move || {
            let _backup_guard = CONFIG_BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let store = ConfigStore::new(dir);
            import_official_config_from_str(&file_name, &raw, &store, engine.as_ref(), mode)
        })
        .await
        .map_err(|err| err.to_string())??;
        notify_active_overview();
        Ok(official_import_result_json(result))
    }

    pub(super) fn read_raw_config_impl(&self) -> Result<String, String> {
        self.config.raw_config().map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiated_fallback_preserves_controller_dependency_over_raw_readiness() {
        let mut status = dangofbt_host::DriverFallbackStatusSnapshot {
            negotiated: true,
            ..Default::default()
        };
        status.left.availability = FallbackHandAvailability::DependsOnController;
        status.left.reduced_availability = FallbackHandAvailability::DependsOnController;
        let json = DangoFbtEngineSession::driver_fallback_json(status, || {
            panic!("negotiated status must not read raw readiness")
        });
        assert_eq!(json["left"]["availability"], "depends_on_controller");
        assert_eq!(json["left"]["reducedAvailability"], "depends_on_controller");

        let offline = DangoFbtEngineSession::driver_fallback_json(Default::default(), || {
            [
                (
                    FallbackHandAvailability::MissingHandImu,
                    FallbackChainTier::TwoImuArm,
                    FallbackHandAvailability::Ready,
                ),
                (
                    FallbackHandAvailability::NoPositionalHead,
                    FallbackChainTier::None,
                    FallbackHandAvailability::NoPositionalHead,
                ),
            ]
        });
        assert_eq!(offline["left"]["availability"], "missing_hand_imu");
        assert_eq!(offline["left"]["reducedChainTier"], "two_imu_arm");
        assert_eq!(offline["left"]["reducedAvailability"], "ready");
        assert_eq!(offline["right"]["availability"], "no_positional_head");
    }

    #[test]
    fn fallback_reports_anchored_mode_and_budget_exhaustion() {
        let mut status = dangofbt_host::DriverFallbackStatusSnapshot {
            negotiated: true,
            ..Default::default()
        };
        status.left.active_mode = FallbackActiveMode::TwoImuAnchored;
        status.left.skeletal_hand_active = true;
        status.right.reason = FallbackHandReason::BudgetExhausted;
        let json = DangoFbtEngineSession::driver_fallback_json(status, Default::default);
        assert_eq!(json["left"]["activeMode"], "two_imu_anchored");
        assert_eq!(json["left"]["skeletalHandActive"], true);
        assert_eq!(json["right"]["skeletalHandActive"], false);
        assert_eq!(json["right"]["reason"], "budget_exhausted");
    }
}
